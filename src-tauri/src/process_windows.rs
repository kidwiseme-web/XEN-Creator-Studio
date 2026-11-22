use std::{
    env,
    ffi::{c_void, OsStr, OsString},
    fs::File,
    io,
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::ExitStatusExt,
    },
    path::Path,
    process::ExitStatus,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::{
        DuplicateHandle, DUPLICATE_SAME_ACCESS, HANDLE, WAIT_FAILED, WAIT_OBJECT_0, WAIT_TIMEOUT,
    },
    System::{
        Pipes::CreatePipe,
        Threading::{
            CreateProcessW, DeleteProcThreadAttributeList, GetCurrentProcess, GetExitCodeProcess,
            InitializeProcThreadAttributeList, UpdateProcThreadAttribute, WaitForSingleObject,
            CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT, EXTENDED_STARTUPINFO_PRESENT, INFINITE,
            LPPROC_THREAD_ATTRIBUTE_LIST, PROCESS_INFORMATION, PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
            PROC_THREAD_ATTRIBUTE_JOB_LIST, STARTF_USESTDHANDLES, STARTUPINFOEXW,
        },
    },
};

struct Attributes(Vec<usize>);

impl Attributes {
    fn new(count: u32) -> io::Result<Self> {
        let mut bytes = 0;
        // Windows sizes the opaque attribute list on the first call.
        unsafe { InitializeProcThreadAttributeList(null_mut(), count, 0, &mut bytes) };
        if bytes == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut words = vec![0; bytes.div_ceil(size_of::<usize>())];
        if unsafe {
            InitializeProcThreadAttributeList(words.as_mut_ptr().cast(), count, 0, &mut bytes)
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(words))
    }

    fn ptr(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.0.as_mut_ptr().cast()
    }

    fn set<T>(&mut self, key: u32, value: &T) -> io::Result<()> {
        if unsafe {
            UpdateProcThreadAttribute(
                self.ptr(),
                0,
                key as usize,
                (value as *const T).cast::<c_void>(),
                size_of::<T>(),
                null_mut(),
                null(),
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

impl Drop for Attributes {
    fn drop(&mut self) {
        unsafe { DeleteProcThreadAttributeList(self.ptr()) };
    }
}

pub(super) struct Child(OwnedHandle);

impl Child {
    #[cfg(any(test, all(debug_assertions, feature = "studio-appcontainer")))]
    pub(super) fn id(&self) -> u32 {
        unsafe {
            windows_sys::Win32::System::Threading::GetProcessId(self.0.as_raw_handle().cast())
        }
    }
    pub(super) fn try_wait(&self) -> io::Result<Option<ExitStatus>> {
        match unsafe { WaitForSingleObject(self.0.as_raw_handle().cast(), 0) } {
            WAIT_OBJECT_0 => {
                let mut code = 0;
                if unsafe { GetExitCodeProcess(self.0.as_raw_handle().cast(), &mut code) } == 0 {
                    return Err(io::Error::last_os_error());
                }
                Ok(Some(ExitStatus::from_raw(code)))
            }
            WAIT_TIMEOUT => Ok(None),
            WAIT_FAILED => Err(io::Error::last_os_error()),
            value => Err(io::Error::other(format!(
                "Unexpected process wait status {value}"
            ))),
        }
    }

    pub(super) fn wait(&self) {
        unsafe { WaitForSingleObject(self.0.as_raw_handle().cast(), INFINITE) };
    }
}

pub(super) fn spawn(
    exe: &Path,
    args: &[String],
    work: &Path,
    job: HANDLE,
    isolation: Option<windows_sys::Win32::Security::PSID>,
) -> io::Result<(Child, File, File)> {
    if !exe.is_absolute() || !work.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Tool and working paths must be absolute",
        ));
    }
    let application = wide(exe.as_os_str())?;
    let current_dir = wide(work.as_os_str())?;
    let mut command = command_line(exe.as_os_str(), args)?;
    let mut environment = environment(work, isolation.is_some())?;
    let stdin = inheritable(File::open("NUL")?.as_raw_handle().cast())?;
    let (stdout, stdout_write) = output_pipe()?;
    let (stderr, stderr_write) = output_pipe()?;

    // Attribute inputs and handles stay alive through CreateProcessW and attribute destruction.
    let jobs = [job];
    let handles = [
        stdin.as_raw_handle().cast::<c_void>(),
        stdout_write.as_raw_handle().cast::<c_void>(),
        stderr_write.as_raw_handle().cast::<c_void>(),
    ];
    let extra = if isolation.is_some() { 2 } else { 0 };
    let mut attrs = Attributes::new(2 + extra)?;
    attrs.set(PROC_THREAD_ATTRIBUTE_JOB_LIST, &jobs)?;
    attrs.set(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &handles)?;
    #[cfg(any(test, all(debug_assertions, feature = "studio-appcontainer")))]
    let capabilities = isolation.map(|sid| windows_sys::Win32::Security::SECURITY_CAPABILITIES {
        AppContainerSid: sid,
        ..Default::default()
    });
    #[cfg(any(test, all(debug_assertions, feature = "studio-appcontainer")))]
    let no_child =
        windows_sys::Win32::System::WindowsProgramming::PROCESS_CREATION_CHILD_PROCESS_RESTRICTED;
    #[cfg(any(test, all(debug_assertions, feature = "studio-appcontainer")))]
    if let Some(capabilities) = &capabilities {
        use windows_sys::Win32::System::Threading::{
            PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY, PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES,
        };
        attrs.set(PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, capabilities)?;
        attrs.set(PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY, &no_child)?;
    }

    let mut startup = STARTUPINFOEXW::default();
    startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
    startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    startup.StartupInfo.hStdInput = handles[0];
    startup.StartupInfo.hStdOutput = handles[1];
    startup.StartupInfo.hStdError = handles[2];
    startup.lpAttributeList = attrs.ptr();

    let window_flag = if isolation.is_some() {
        // The AppContainer console process uses only its brokered standard handles.
        windows_sys::Win32::System::Threading::DETACHED_PROCESS
    } else {
        CREATE_NO_WINDOW
    };
    let mut process = PROCESS_INFORMATION::default();
    let ok = unsafe {
        CreateProcessW(
            application.as_ptr(),
            command.as_mut_ptr(),
            null(),
            null(),
            1,
            window_flag | CREATE_UNICODE_ENVIRONMENT | EXTENDED_STARTUPINFO_PRESENT,
            environment.as_mut_ptr().cast(),
            current_dir.as_ptr(),
            &startup.StartupInfo,
            &mut process,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    // CreateProcessW returns owned handles independently of the attribute data.
    drop(unsafe { OwnedHandle::from_raw_handle(process.hThread.cast()) });
    let child = unsafe { OwnedHandle::from_raw_handle(process.hProcess.cast()) };
    Ok((Child(child), stdout, stderr))
}

fn output_pipe() -> io::Result<(File, OwnedHandle)> {
    let (mut read, mut write) = (null_mut(), null_mut());
    if unsafe { CreatePipe(&mut read, &mut write, null(), 0) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let read = unsafe { File::from_raw_handle(read.cast()) };
    let write = unsafe { OwnedHandle::from_raw_handle(write.cast()) };
    let write = inheritable(write.as_raw_handle().cast())?;
    Ok((read, write))
}

fn inheritable(handle: HANDLE) -> io::Result<OwnedHandle> {
    let process = unsafe { GetCurrentProcess() };
    let mut duplicate = null_mut();
    if unsafe {
        DuplicateHandle(
            process,
            handle,
            process,
            &mut duplicate,
            0,
            1,
            DUPLICATE_SAME_ACCESS,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { OwnedHandle::from_raw_handle(duplicate.cast()) })
}

fn environment(work: &Path, isolated: bool) -> io::Result<Vec<u16>> {
    let system_root = env::var_os("SystemRoot")
        .filter(|root| Path::new(root).is_absolute())
        .ok_or_else(|| io::Error::other("Could not identify the Windows system folder"))?;
    let mut path = Path::new(&system_root).join("System32").into_os_string();
    path.push(";");
    path.push(&system_root);
    let work = work.as_os_str().to_owned();
    let mut values = vec![
        ("DENO_DIR", Path::new(&work).join("deno").into_os_string()),
        ("DENO_NO_PROMPT", OsString::from("1")),
        ("DENO_NO_UPDATE_CHECK", OsString::from("1")),
        ("PATH", path),
        ("SystemRoot", system_root),
        ("TEMP", work.clone()),
        ("TMP", work),
    ];
    if isolated {
        // Windows uses these profile variables to establish the AppContainer environment.
        for key in [
            "APPDATA",
            "LOCALAPPDATA",
            "USERPROFILE",
            "SystemDrive",
            "HOMEDRIVE",
            "HOMEPATH",
            "ProgramData",
        ] {
            if let Some(value) = env::var_os(key) {
                values.push((key, value));
            }
        }
    }
    values.sort_unstable_by_key(|(key, _)| key.to_ascii_uppercase());
    let mut block = Vec::new();
    for (key, value) in values {
        let mut pair = OsString::from(key);
        pair.push("=");
        pair.push(value);
        block.extend(wide(&pair)?);
    }
    block.push(0);
    Ok(block)
}

fn wide(text: &OsStr) -> io::Result<Vec<u16>> {
    let mut units: Vec<_> = text.encode_wide().collect();
    if units.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "An argument contains a NUL character",
        ));
    }
    units.push(0);
    Ok(units)
}

fn command_line(exe: &OsStr, args: &[String]) -> io::Result<Vec<u16>> {
    const QUOTE: u16 = b'"' as u16;
    const SLASH: u16 = b'\\' as u16;
    const SPACE: u16 = b' ' as u16;

    let mut result = vec![QUOTE];
    let app = wide(exe)?;
    result.extend_from_slice(&app[..app.len() - 1]);
    result.push(QUOTE);
    // The executable name cannot contain quotes on Windows. For subsequent
    // args use the MS C runtime rules for backslashes before an embedded quote.
    for arg in args {
        let units = wide(OsStr::new(arg))?;
        result.extend([SPACE, QUOTE]);
        let mut slashes = 0;
        for &unit in &units[..units.len() - 1] {
            if unit == SLASH {
                slashes += 1;
                continue;
            }
            let emitted = if unit == QUOTE {
                2 * slashes + 1
            } else {
                slashes
            };
            result.extend(std::iter::repeat_n(SLASH, emitted));
            result.push(unit);
            slashes = 0;
        }
        result.extend(std::iter::repeat_n(SLASH, 2 * slashes));
        result.push(QUOTE);
    }
    result.push(0);
    Ok(result)
}
