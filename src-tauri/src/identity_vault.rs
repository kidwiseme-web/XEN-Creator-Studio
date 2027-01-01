use super::provider::Error;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    ptr,
};
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    },
    Storage::FileSystem::{FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT},
};

const MAX_CREDENTIAL: usize = 24 * 1024;

pub(super) struct Vault {
    path: PathBuf,
    entropy: [u8; 32],
}

impl Vault {
    pub(super) fn new(root: &Path, origin: &str) -> Result<Self, Error> {
        ordinary_directory(root)?;
        let root = dunce::canonicalize(root).map_err(|_| Error::Storage)?;
        let mut hash = Sha256::new();
        hash.update(b"XEN identity refresh v1\0");
        hash.update(root.to_string_lossy().to_lowercase().as_bytes());
        hash.update(b"\0");
        hash.update(origin.as_bytes());
        Ok(Self { path: root.join("refresh.dpapi"), entropy: hash.finalize().into() })
    }

    pub(super) fn load(&self) -> Result<Option<String>, Error> {
        let mut file = match fs::OpenOptions::new().read(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT).open(&self.path)
        {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(Error::Storage),
        };
        let metadata = file.metadata().map_err(|_| Error::Storage)?;
        if !metadata.is_file() || redirected(&metadata) || metadata.len() > MAX_CREDENTIAL as u64 {
            return Err(Error::Storage);
        }
        let mut encrypted = Vec::new();
        (&mut file).take((MAX_CREDENTIAL + 1) as u64).read_to_end(&mut encrypted)
            .map_err(|_| Error::Storage)?;
        if encrypted.is_empty() || encrypted.len() > MAX_CREDENTIAL {
            return Err(Error::Storage);
        }
        let plain = protect(&encrypted, &self.entropy, false)?;
        let token = String::from_utf8(plain).map_err(|_| Error::Storage)?;
        if token.is_empty() || token.len() > 4096 {
            return Err(Error::Storage);
        }
        Ok(Some(token))
    }

    pub(super) fn exists(&self) -> bool {
        fs::symlink_metadata(&self.path).is_ok()
    }

    pub(super) fn save(&self, token: &str) -> Result<(), Error> {
        self.check_target()?;
        let data = protect(token.as_bytes(), &self.entropy, true)?;
        let mut pending = tempfile::NamedTempFile::new_in(self.path.parent().ok_or(Error::Storage)?)
            .map_err(|_| Error::Storage)?;
        pending.write_all(&data).and_then(|_| pending.as_file().sync_all())
            .map_err(|_| Error::Storage)?;
        pending.persist(&self.path).map_err(|_| Error::Storage)?;
        Ok(())
    }

    pub(super) fn clear(&self) -> Result<(), Error> {
        self.check_target()?;
        match fs::remove_file(&self.path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(Error::Storage),
        }
    }

    fn check_target(&self) -> Result<(), Error> {
        ordinary_directory(self.path.parent().ok_or(Error::Storage)?)?;
        match fs::symlink_metadata(&self.path) {
            Ok(metadata) if metadata.is_file() && !redirected(&metadata) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            _ => Err(Error::Storage),
        }
    }
}

pub(super) fn ordinary_directory(path: &Path) -> Result<(), Error> {
    let meta = fs::symlink_metadata(path).map_err(|_| Error::Storage)?;
    if meta.is_dir() && !redirected(&meta) { Ok(()) } else { Err(Error::Storage) }
}

pub(super) fn read_configuration(path: &Path) -> Result<Option<Vec<u8>>, Error> {
    let Some(root) = path.parent() else { return Err(Error::Storage) };
    match fs::symlink_metadata(root) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        _ => ordinary_directory(root)?,
    }
    let file: File = match fs::OpenOptions::new().read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT).open(path)
    {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(Error::Storage),
    };
    let meta = file.metadata().map_err(|_| Error::Storage)?;
    if !meta.is_file() || redirected(&meta) || meta.len() > 2048 {
        return Err(Error::Setup);
    }
    let mut result = Vec::new();
    file.take(2049).read_to_end(&mut result).map_err(|_| Error::Storage)?;
    if result.len() > 2048 { Err(Error::Setup) } else { Ok(Some(result)) }
}

fn redirected(meta: &fs::Metadata) -> bool {
    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

fn blob(bytes: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB { cbData: bytes.len() as u32, pbData: bytes.as_ptr().cast_mut() }
}

fn protect(data: &[u8], entropy: &[u8], encrypt: bool) -> Result<Vec<u8>, Error> {
    let input = blob(data);
    let entropy = blob(entropy);
    let mut output = CRYPT_INTEGER_BLOB { cbData: 0, pbData: ptr::null_mut() };
    let success = unsafe {
        if encrypt {
            CryptProtectData(&input, ptr::null(), &entropy, ptr::null(), ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut output)
        } else {
            CryptUnprotectData(&input, ptr::null_mut(), &entropy, ptr::null(), ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut output)
        }
    };
    if success == 0 || output.pbData.is_null() {
        return Err(Error::Storage);
    }
    let output_bytes = unsafe { std::slice::from_raw_parts_mut(output.pbData, output.cbData as usize) };
    let result = output_bytes.to_vec();
    for byte in output_bytes {
        unsafe { ptr::write_volatile(byte, 0) };
    }
    unsafe { LocalFree(output.pbData.cast()) };
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpapi_is_bound_to_this_profile_and_provider() {
        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        let vault = Vault::new(first.path(), "https://first.supabase.co/").unwrap();
        let token = "synthetic-refresh-receipt";
        vault.save(token).unwrap();
        let sealed = fs::read(&vault.path).unwrap();
        assert!(!sealed.windows(token.len()).any(|part| part == token.as_bytes()));
        assert_eq!(vault.load().unwrap().as_deref(), Some(token));
        let different_origin = Vault::new(first.path(), "https://second.supabase.co/").unwrap();
        assert!(matches!(different_origin.load(), Err(Error::Storage)));
        let different_profile = Vault::new(second.path(), "https://first.supabase.co/").unwrap();
        fs::copy(&vault.path, &different_profile.path).unwrap();
        assert!(matches!(different_profile.load(), Err(Error::Storage)));
        vault.clear().unwrap();
        assert_eq!(vault.load().unwrap(), None);
    }
}
