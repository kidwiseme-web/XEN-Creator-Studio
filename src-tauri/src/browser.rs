//! Minimal Chromium automation for the assistant's Facebook Reels workflow.
//! It talks to a Chromium-based browser over the DevTools Protocol (CDP) on loopback.

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    io::{ErrorKind, Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use url::Url;
use uuid::Uuid;

pub(crate) const FACEBOOK_ORIGIN: &str = "https://www.facebook.com";

pub(crate) fn facebook_origin() -> String {
    if let Ok(value) = std::env::var("XEN_FACEBOOK_TEST_ORIGIN") {
        let trimmed = value.trim().trim_end_matches('/').to_string();
        if trimmed.starts_with("http://127.0.0.1:") || trimmed.starts_with("http://localhost:") {
            return trimmed;
        }
    }
    FACEBOOK_ORIGIN.into()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FacebookCookie {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    pub secure: bool,
    pub http_only: bool,
    pub expires: u64,
}

/// Reads a Netscape cookies.txt file and returns only Facebook cookies.
pub(crate) fn parse_facebook_cookies(text: &str) -> Vec<FacebookCookie> {
    let mut out = Vec::new();
    for raw_line in text.lines() {
        let (line, http_only) = match raw_line.strip_prefix("#HttpOnly_") {
            Some(rest) => (rest, true),
            None => (raw_line, false),
        };
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 7 {
            continue;
        }
        let domain = parts[0].trim();
        let lower = domain.trim_start_matches('.').to_ascii_lowercase();
        if !(lower == "facebook.com" || lower.ends_with(".facebook.com")) {
            continue;
        }
        let name = parts[5].trim();
        let value = parts[6].trim();
        if name.is_empty() || value.is_empty() {
            continue;
        }
        let secure = parts[3].trim().eq_ignore_ascii_case("true");
        let expires = parts[4].trim().parse::<u64>().unwrap_or(0);
        out.push(FacebookCookie {
            name: name.to_string(),
            value: value.to_string(),
            domain: domain.to_string(),
            path: if parts[2].trim().is_empty() { "/".into() } else { parts[2].trim().to_string() },
            secure,
            http_only,
            expires,
        });
        if out.len() >= 512 {
            break;
        }
    }
    out
}

pub(crate) fn read_facebook_cookies(path: Option<&Path>) -> Result<Vec<FacebookCookie>, String> {
    let Some(path) = path else { return Ok(Vec::new()); };
    let text = fs::read_to_string(path)
        .map_err(|_| "The Facebook cookies file could not be read. Choose it again in Settings.".to_string())?;
    Ok(parse_facebook_cookies(&text))
}

/// Builds the Reels composer URL for a Page link or returns the default composer URL.
pub(crate) fn facebook_reels_url(origin: &str, page: Option<&str>, create_page: bool) -> Result<String, String> {
    let origin = origin.trim_end_matches('/');
    if create_page {
        return Ok(format!("{origin}/pages/create"));
    }
    let Some(input) = page.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(format!("{origin}/reels/create"));
    };
    let confirm_url = !origin.eq_ignore_ascii_case(FACEBOOK_ORIGIN);
    if input.starts_with("http://") || input.starts_with("https://") {
        let mut url = Url::parse(input).map_err(|_| "Enter a complete Facebook Page link.".to_string())?;
        if !url.username().is_empty() || url.password().is_some() || url.fragment().is_some() {
            return Err("Use a clean Facebook Page link.".into());
        }
        if confirm_url {
            if !input.starts_with(origin) {
                return Err("Use a Page link from the connected Facebook page.".into());
            }
        } else {
            let checked = crate::post_destination_url("facebook", Some(input))?;
            url = Url::parse(&checked).map_err(|_| "Enter a complete Facebook Page link.".to_string())?;
        }
        let path = url.path().trim_end_matches('/').to_string();
        if path.ends_with("/reels/create") {
            return Ok(format!("{origin}{path}"));
        }
        if path == "/profile.php" {
            let id = url.query_pairs().find(|(key, _)| key == "id").map(|(_, value)| value.into_owned()).unwrap_or_default();
            if !id.is_empty() && id.chars().all(|ch| ch.is_ascii_digit()) {
                return Ok(format!("{origin}/profile.php?id={id}"));
            }
            return Ok(format!("{origin}/profile.php"));
        }
        let base = if path.is_empty() { "" } else { path.as_str() };
        return Ok(format!("{origin}{base}/reels/create"));
    }
    Ok(format!("{origin}/reels/create"))
}

#[cfg(windows)]
fn find_chromium() -> Option<PathBuf> {
    if let Ok(value) = std::env::var("XEN_CHROMIUM_PATH") {
        let path = PathBuf::from(value.trim());
        if path.is_file() {
            return Some(path);
        }
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(program_files) = std::env::var("ProgramFiles") {
        candidates.push(PathBuf::from(&program_files).join("Google/Chrome/Application/chrome.exe"));
        candidates.push(PathBuf::from(&program_files).join("Chromium/Application/chrome.exe"));
        candidates.push(PathBuf::from(&program_files).join("Microsoft/Edge/Application/msedge.exe"));
    }
    if let Ok(program_files_x86) = std::env::var("ProgramFiles(x86)") {
        candidates.push(PathBuf::from(&program_files_x86).join("Google/Chrome/Application/chrome.exe"));
        candidates.push(PathBuf::from(&program_files_x86).join("Microsoft/Edge/Application/msedge.exe"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(&local).join("Google/Chrome/Application/chrome.exe"));
        candidates.push(PathBuf::from(&local).join("Chromium/Application/chrome.exe"));
    }
    candidates.into_iter().find(|path| path.is_file())
}

#[cfg(not(windows))]
fn find_chromium() -> Option<PathBuf> {
    let _ = std::env::var("XEN_CHROMIUM_PATH");
    None
}

struct Cdp {
    stream: TcpStream,
    buffer: Vec<u8>,
    next_id: u64,
}

struct WsFrame {
    opcode: u8,
    payload: Vec<u8>,
    fin: bool,
}

impl Cdp {
    fn connect(ws_url: &str) -> Result<Self, String> {
        let url = Url::parse(ws_url).map_err(|_| "Chromium sent an invalid debug address.".to_string())?;
        if url.scheme() != "ws" {
            return Err("Chromium debug address must use ws://.".into());
        }
        let host = url.host_str().unwrap_or("127.0.0.1").to_string();
        let port = url.port().unwrap_or(80);
        let mut stream = TcpStream::connect((host.as_str(), port))
            .map_err(|error| format!("Chromium debug port could not be reached. {error}"))?;
        let _ = stream.set_nodelay(true);
        let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
        let mut key_bytes = [0u8; 16];
        key_bytes.copy_from_slice(&Uuid::new_v4().as_bytes()[..16]);
        let key = BASE64.encode(key_bytes);
        let path = if url.path().is_empty() { "/" } else { url.path() };
        let request = format!(
            "GET {path} HTTP/1.1\r\nHost: {host}:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
        );
        stream.write_all(request.as_bytes()).map_err(|error| format!("Chromium debug handshake failed. {error}"))?;
        let mut raw = Vec::new();
        let mut temp = [0u8; 4096];
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if raw.windows(4).any(|window| window == b"\r\n\r\n") {
                break;
            }
            if Instant::now() > deadline {
                return Err("Chromium debug handshake timed out.".into());
            }
            match stream.read(&mut temp) {
                Ok(0) => return Err("Chromium closed the debug connection during handshake.".into()),
                Ok(count) => raw.extend_from_slice(&temp[..count]),
                Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => continue,
                Err(error) => return Err(format!("Chromium debug handshake failed. {error}")),
            }
        }
        let split = raw.windows(4).position(|window| window == b"\r\n\r\n").map(|index| index + 4).unwrap_or(raw.len());
        let head = String::from_utf8_lossy(&raw[..split]);
        if !head.starts_with("HTTP/1.1 101") && !head.starts_with("HTTP/1.0 101") {
            return Err("Chromium refused the debug connection.".into());
        }
        let remainder = raw[split..].to_vec();
        Ok(Self { stream, buffer: remainder, next_id: 1 })
    }

    fn write_frame(&mut self, opcode: u8, payload: &[u8]) -> Result<(), String> {
        let mask = Uuid::new_v4().as_bytes()[..4].to_vec();
        let mut frame = Vec::with_capacity(payload.len() + 14);
        frame.push(0x80 | (opcode & 0x0f));
        let len = payload.len();
        if len < 126 {
            frame.push(0x80 | len as u8);
        } else if len <= 65535 {
            frame.push(0x80 | 126);
            frame.extend_from_slice(&(len as u16).to_be_bytes());
        } else {
            frame.push(0x80 | 127);
            frame.extend_from_slice(&(len as u64).to_be_bytes());
        }
        frame.extend_from_slice(&mask);
        for (index, byte) in payload.iter().enumerate() {
            frame.push(byte ^ mask[index % 4]);
        }
        self.stream.write_all(&frame).map_err(|error| format!("Chromium debug write failed. {error}"))
    }

    fn parse_frame(&mut self) -> Option<WsFrame> {
        if self.buffer.len() < 2 {
            return None;
        }
        let first = self.buffer[0];
        let second = self.buffer[1];
        let fin = first & 0x80 != 0;
        let opcode = first & 0x0f;
        let masked = second & 0x80 != 0;
        let mut len = (second & 0x7f) as usize;
        let mut offset = 2usize;
        if len == 126 {
            if self.buffer.len() < 4 {
                return None;
            }
            len = u16::from_be_bytes([self.buffer[2], self.buffer[3]]) as usize;
            offset = 4;
        } else if len == 127 {
            if self.buffer.len() < 10 {
                return None;
            }
            let mut size = [0u8; 8];
            size.copy_from_slice(&self.buffer[2..10]);
            len = u64::from_be_bytes(size) as usize;
            offset = 10;
        }
        if len > 32 * 1024 * 1024 {
            return None;
        }
        let mask_offset = offset;
        if masked {
            offset += 4;
        }
        if self.buffer.len() < offset + len {
            return None;
        }
        let mask = if masked {
            Some(self.buffer[mask_offset..mask_offset + 4].to_vec())
        } else {
            None
        };
        let mut payload = self.buffer[offset..offset + len].to_vec();
        if let Some(mask) = mask {
            for (index, byte) in payload.iter_mut().enumerate() {
                *byte ^= mask[index % 4];
            }
        }
        self.buffer.drain(..offset + len);
        Some(WsFrame { opcode, payload, fin })
    }

    fn read_message(&mut self, deadline: Instant) -> Result<Vec<u8>, String> {
        let mut message = Vec::new();
        loop {
            if let Some(frame) = self.parse_frame() {
                match frame.opcode {
                    0x1 | 0x2 => {
                        message = frame.payload;
                        if frame.fin {
                            return Ok(message);
                        }
                    }
                    0x0 => {
                        message.extend_from_slice(&frame.payload);
                        if frame.fin {
                            return Ok(message);
                        }
                    }
                    0x8 => return Err("Chromium closed the debug connection.".into()),
                    0x9 => {
                        self.write_frame(0xA, &frame.payload)?;
                    }
                    0xA => {}
                    _ => {}
                }
                continue;
            }
            if Instant::now() > deadline {
                return Err("Chromium did not answer in time.".into());
            }
            let mut temp = [0u8; 8192];
            match self.stream.read(&mut temp) {
                Ok(0) => return Err("Chromium closed the debug connection.".into()),
                Ok(count) => self.buffer.extend_from_slice(&temp[..count]),
                Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => continue,
                Err(error) => return Err(format!("Chromium debug read failed. {error}")),
            }
        }
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next_id;
        self.next_id += 1;
        let payload = serde_json::to_string(&json!({ "id": id, "method": method, "params": params }))
            .map_err(|_| "The browser request could not be encoded.".to_string())?;
        self.write_frame(0x1, payload.as_bytes())?;
        let deadline = Instant::now() + Duration::from_secs(45);
        loop {
            let raw = self.read_message(deadline)?;
            let value: Value = match serde_json::from_slice(&raw) {
                Ok(value) => value,
                Err(_) => continue,
            };
            if value.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if let Some(error) = value.get("error") {
                let message = error.get("message").and_then(Value::as_str).unwrap_or("Chromium returned an error.");
                return Err(format!("Chromium browser step failed: {message}"));
            }
            return Ok(value.get("result").cloned().unwrap_or(Value::Null));
        }
    }
}

pub(crate) struct ChromiumSession {
    child: Child,
    cdp: Cdp,
    pub origin: String,
}

impl ChromiumSession {
    pub(crate) fn launch(profile_dir: &Path) -> Result<Self, String> {
        let exe = find_chromium().ok_or(
            "Chromium, Google Chrome or Microsoft Edge was not found. Install one, then try again.",
        )?;
        fs::create_dir_all(profile_dir).map_err(|_| "XEN could not create the browser profile folder.".to_string())?;
        let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|_| "XEN could not open a local browser debug port.".to_string())?;
        let port = listener.local_addr().map_err(|_| "XEN could not read the browser debug port.".to_string())?.port();
        drop(listener);
        let mut command = Command::new(&exe);
        command
            .arg(format!("--remote-debugging-port={port}"))
            .arg("--remote-allow-origins=*")
            .arg(format!("--user-data-dir={}", profile_dir.to_string_lossy()))
            .arg("--no-first-run")
            .arg("--no-default-browser-check")
            .arg("--disable-background-networking")
            .arg("--disable-component-update")
            .arg("--disable-sync")
            .arg("--window-size=1280,900")
            .arg("about:blank")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if std::env::var("XEN_CHROMIUM_HEADLESS").ok().as_deref() == Some("1") {
            command.arg("--headless=new").arg("--disable-gpu").arg("--hide-scrollbars");
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        let child = command.spawn().map_err(|error| format!("Chromium could not start. {error}"))?;
        let client = reqwest::blocking::Client::builder()
            .no_proxy()
            .timeout(Duration::from_millis(900))
            .build()
            .map_err(|_| "The browser debug client could not start.".to_string())?;
        let deadline = Instant::now() + Duration::from_secs(20);
        let mut ws_url: Option<String> = None;
        while Instant::now() < deadline {
            if let Ok(response) = client.get(format!("http://127.0.0.1:{port}/json/list")).send() {
                if let Ok(text) = response.text() {
                    if let Ok(value) = serde_json::from_str::<Value>(&text) {
                    if let Some(items) = value.as_array() {
                        let page = items
                            .iter()
                            .find(|item| item.get("type").and_then(Value::as_str) == Some("page") && item.get("webSocketDebuggerUrl").and_then(Value::as_str).is_some())
                            .or_else(|| items.iter().find(|item| item.get("webSocketDebuggerUrl").and_then(Value::as_str).is_some()));
                        if let Some(url) = page.and_then(|item| item.get("webSocketDebuggerUrl")).and_then(Value::as_str) {
                            ws_url = Some(url.to_string());
                            break;
                        }
                    }
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        let ws_url = ws_url.ok_or("Chromium opened no page for automation.".to_string())?;
        let cdp = Cdp::connect(&ws_url)?;
        Ok(Self { child, cdp, origin: facebook_origin() })
    }

    pub(crate) fn evaluate(&mut self, script: &str) -> Result<Value, String> {
        let result = self.cdp.call(
            "Runtime.evaluate",
            json!({ "expression": script, "returnByValue": true, "awaitPromise": true, "userGesture": true }),
        )?;
        if let Some(details) = result.get("exceptionDetails") {
            let text = details
                .get("exception")
                .and_then(|value| value.get("description"))
                .and_then(Value::as_str)
                .or_else(|| details.get("text").and_then(Value::as_str))
                .unwrap_or("The page script failed.");
            return Err(format!("Facebook page error: {text}"));
        }
        Ok(result.pointer("/result/value").cloned().unwrap_or(Value::Null))
    }

    pub(crate) fn navigate(&mut self, url: &str) -> Result<(), String> {
        let result = self.cdp.call("Page.navigate", json!({ "url": url }))?;
        if let Some(error) = result.get("errorText").and_then(Value::as_str) {
            if !error.is_empty() {
                return Err(format!("Chromium could not open {url}. {error}"));
            }
        }
        let deadline = Instant::now() + Duration::from_secs(25);
        while Instant::now() < deadline {
            if let Ok(state) = self.evaluate("document.readyState") {
                if state.as_str() == Some("complete") {
                    return Ok(());
                }
            }
            std::thread::sleep(Duration::from_millis(150));
        }
        Err(format!("The page {url} did not finish loading."))
    }

    pub(crate) fn inject_facebook_cookies(&mut self, cookies: &[FacebookCookie]) -> Result<usize, String> {
        if cookies.is_empty() {
            return Ok(0);
        }
        self.cdp.call("Network.enable", json!({}))?;
        let mut count = 0usize;
        let test_origin = if self.origin != FACEBOOK_ORIGIN { Url::parse(&self.origin).ok() } else { None };
        for cookie in cookies {
            let mut params = json!({
                "name": cookie.name,
                "value": cookie.value,
                "domain": cookie.domain,
                "path": cookie.path,
                "secure": cookie.secure,
                "httpOnly": cookie.http_only,
            });
            if cookie.expires > 0 {
                params["expires"] = json!(cookie.expires);
            }
            self.cdp.call("Network.setCookie", params)?;
            count += 1;
            if let Some(origin) = &test_origin {
                if let Some(host) = origin.host_str() {
                    let mut local = json!({
                        "name": cookie.name,
                        "value": cookie.value,
                        "domain": host,
                        "path": "/",
                        "secure": false,
                        "httpOnly": cookie.http_only,
                    });
                    if cookie.expires > 0 {
                        local["expires"] = json!(cookie.expires);
                    }
                    let _ = self.cdp.call("Network.setCookie", local);
                }
            }
        }
        Ok(count)
    }

    fn login_state(&mut self) -> Result<String, String> {
        let value = self.evaluate(
            r#"(() => {
const visible = el => { const r = el.getBoundingClientRect(); const s = getComputedStyle(el); return r.width > 0 && r.height > 0 && s.visibility !== 'hidden' && s.display !== 'none'; };
const login = [...document.querySelectorAll('input[name="email"], input[name="pass"]')].some(visible);
if (login) return 'signedOut';
if (document.querySelector('input[type="file"]')) return 'signedIn';
const text = (document.body?.innerText || '').toLowerCase();
if (document.readyState === 'complete' && /log in|create new account|forgotten password/.test(text)) return 'signedOut';
if (document.readyState === 'complete' && /create reel|reels/.test(text)) return 'signedIn';
return 'loading';
})()"#,
        )?;
        Ok(value.as_str().unwrap_or("loading").to_string())
    }

    fn wait_login_state(&mut self, timeout: Duration) -> Result<String, String> {
        let deadline = Instant::now() + timeout;
        loop {
            if let Ok(state) = self.login_state() {
                if state != "loading" {
                    return Ok(state);
                }
            }
            if Instant::now() > deadline {
                return Err("Facebook did not finish loading in Chromium.".into());
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    pub(crate) fn open_with_session(&mut self, cookies: &[FacebookCookie]) -> Result<usize, String> {
        let imported = self.inject_facebook_cookies(cookies)?;
        self.cdp.call("Page.enable", json!({}))?;
        self.cdp.call("DOM.enable", json!({}))?;
        self.navigate(&format!("{}/reels/create", self.origin))?;
        let state = self.wait_login_state(Duration::from_secs(20))?;
        if state != "signedIn" {
            return Err("Facebook is not signed in. Choose a cookies.txt file from a signed-in Facebook session in Settings, then try again.".into());
        }
        Ok(imported)
    }

    fn wait_file_input(&mut self, timeout: Duration) -> Result<(), String> {
        let deadline = Instant::now() + timeout;
        loop {
            if let Ok(state) = self.login_state() {
                if state == "signedOut" {
                    return Err("Facebook is not signed in. Choose fresh cookies in Settings, then try again.".into());
                }
            }
            if self.evaluate("!!document.querySelector('input[type=\"file\"]')")?.as_bool() == Some(true) {
                return Ok(());
            }
            if Instant::now() > deadline {
                return Err("Facebook did not show the reel upload field.".into());
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    pub(crate) fn prepare_page(&mut self, page: Option<&str>, create_page: bool) -> Result<String, String> {
        let page = page.map(str::trim).filter(|value| !value.is_empty());
        if create_page {
            let name = page.ok_or("Enter the name of the new Facebook Page first.")?;
            if name.starts_with("http://") || name.starts_with("https://") {
                return Err("For a new Page, enter its name, not a link.".into());
            }
            self.navigate(&format!("{}/pages/create", self.origin))?;
            let script = format!(
                r#"(() => {{
const text = {name};
const visible = el => {{ const r = el.getBoundingClientRect(); const s = getComputedStyle(el); return r.width > 0 && r.height > 0 && s.visibility !== 'hidden' && s.display !== 'none'; }};
const inputs = [...document.querySelectorAll('input[type="text"], input:not([type])')].filter(visible);
const field = inputs.find(el => /name|title/i.test((el.name || '') + ' ' + (el.id || '') + ' ' + (el.placeholder || '') + ' ' + (el.getAttribute('aria-label') || ''))) || inputs[0];
if (!field) return 'no-field';
const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
setter.call(field, text);
field.dispatchEvent(new Event('input', {{ bubbles: true }}));
field.dispatchEvent(new Event('change', {{ bubbles: true }}));
const buttons = [...document.querySelectorAll('button, [role="button"], input[type="submit"]')].filter(visible);
const button = buttons.find(el => /^(create page|create)$/i.test((el.innerText || el.textContent || el.getAttribute('aria-label') || '').trim())) || buttons.find(el => /create page/i.test((el.innerText || el.textContent || el.getAttribute('aria-label') || '')));
if (!button) return 'no-button';
button.click();
return 'clicked';
}})()"#,
                name = serde_json::to_string(name).map_err(|_| "The Page name is invalid.".to_string())?
            );
            let clicked = self.evaluate(&script)?;
            if clicked.as_str() != Some("clicked") {
                return Err("Facebook did not show the Page creation form.".into());
            }
            let deadline = Instant::now() + Duration::from_secs(20);
            let mut left_form = false;
            while Instant::now() < deadline {
                let url = self.evaluate("location.href")?.as_str().unwrap_or("").to_string();
                if !url.contains("/pages/create") {
                    left_form = true;
                    break;
                }
                if self.evaluate("!!document.querySelector('input[type=\"file\"]')")?.as_bool() == Some(true) {
                    left_form = true;
                    break;
                }
                std::thread::sleep(Duration::from_millis(250));
            }
            if !left_form {
                return Err("Facebook did not finish creating the Page. Finish it in the browser and try again.".into());
            }
            if !self.evaluate("!!document.querySelector('input[type=\"file\"]')")?.as_bool().unwrap_or(false) {
                self.navigate(&format!("{}/reels/create", self.origin))?;
            }
            self.wait_file_input(Duration::from_secs(20))?;
            return Ok(format!("Created Page \"{name}\" and opened its Reels composer."));
        }
        if let Some(page) = page {
            if page.starts_with("http://") || page.starts_with("https://") {
                let target = facebook_reels_url(&self.origin, Some(page), false)?;
                self.navigate(&target)?;
                let state = self.wait_login_state(Duration::from_secs(20))?;
                if state != "signedIn" {
                    return Err("Facebook is not signed in. Choose fresh cookies in Settings, then try again.".into());
                }
                self.wait_file_input(Duration::from_secs(20))?;
                return Ok(format!("Picked Page from {target}."));
            }
            self.wait_file_input(Duration::from_secs(20))?;
            let script = format!(
                r#"(() => {{
const name = {name};
const visible = el => {{ const r = el.getBoundingClientRect(); const s = getComputedStyle(el); return r.width > 0 && r.height > 0 && s.visibility !== 'hidden' && s.display !== 'none'; }};
const items = [...document.querySelectorAll('button, [role="button"], a')].filter(visible);
const target = items.find(el => (el.getAttribute('aria-label') || '').toLowerCase() === name.toLowerCase() || (el.innerText || el.textContent || '').trim().toLowerCase() === name.toLowerCase());
if (!target) return false;
target.click();
return true;
}})()"#,
                name = serde_json::to_string(page).map_err(|_| "The Page name is invalid.".to_string())?
            );
            if self.evaluate(&script)?.as_bool().unwrap_or(false) {
                std::thread::sleep(Duration::from_millis(1200));
                self.wait_file_input(Duration::from_secs(20))?;
                return Ok(format!("Picked Page \"{page}\"."));
            }
            return Err(format!("Could not find Page \"{page}\" in Facebook. Use its Page link or create a new Page."));
        }
        self.wait_file_input(Duration::from_secs(20))?;
        Ok("Using the current Facebook Page or profile.".into())
    }

    pub(crate) fn upload_reel(&mut self, video: &Path) -> Result<(), String> {
        self.wait_file_input(Duration::from_secs(20))?;
        let doc = self.cdp.call("DOM.getDocument", json!({ "depth": 2 }))?;
        let root_id = doc.get("root").and_then(|root| root.get("nodeId")).and_then(Value::as_u64)
            .ok_or("Facebook did not show the reel upload field.")?;
        let node = self.cdp.call("DOM.querySelector", json!({ "nodeId": root_id, "selector": "input[type=\"file\"]" }))?;
        let node_id = node.get("nodeId").and_then(Value::as_u64).unwrap_or(0);
        if node_id == 0 {
            return Err("Facebook did not show the reel upload field.".into());
        }
        self.cdp.call("DOM.setFileInputFiles", json!({ "nodeId": node_id, "files": [video.to_string_lossy()] }))?;
        std::thread::sleep(Duration::from_millis(350));
        let deadline = Instant::now() + Duration::from_secs(180);
        loop {
            let ready = self.evaluate(
                r#"(() => {
const visible = el => { const r = el.getBoundingClientRect(); const s = getComputedStyle(el); return r.width > 0 && r.height > 0 && s.visibility !== 'hidden' && s.display !== 'none'; };
if (document.querySelector('[data-uploading="true"]') || document.querySelector('[role="progressbar"]')) return false;
const text = (document.body?.innerText || '').toLowerCase();
if (/uploading|processing video|preparing video/.test(text)) return false;
const items = [...document.querySelectorAll('button, [role="button"], input[type="submit"]')].filter(visible);
const button = items.find(el => /^(post|publish|share|post reel|publish reel|post video|publish video)$/i.test(((el.getAttribute('aria-label') || '') + ' ' + (el.innerText || el.textContent || '')).trim()) || /post reel|publish reel/i.test(el.getAttribute('aria-label') || ''));
if (!button) return false;
return !button.disabled && button.getAttribute('aria-disabled') !== 'true';
})()"#,
            )?;
            if ready.as_bool() == Some(true) {
                return Ok(());
            }
            if Instant::now() > deadline {
                return Err("Facebook did not finish preparing the reel upload.".into());
            }
            std::thread::sleep(Duration::from_millis(400));
        }
    }

    pub(crate) fn fill_caption(&mut self, caption: &str) -> Result<(), String> {
        let script = format!(
            r#"(() => {{
const text = {text};
const visible = el => {{ const r = el.getBoundingClientRect(); const s = getComputedStyle(el); return r.width > 0 && r.height > 0 && s.visibility !== 'hidden' && s.display !== 'none'; }};
const fields = [...document.querySelectorAll('div[contenteditable="true"], textarea')].filter(visible);
if (!fields.length) return false;
const field = fields.find(el => /caption|say something|write|description|reel/i.test((el.getAttribute('aria-label') || '') + ' ' + (el.getAttribute('placeholder') || '') + ' ' + (el.getAttribute('data-testid') || ''))) || fields[fields.length - 1];
field.focus();
if (field.tagName === 'TEXTAREA') {{
  const setter = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set;
  setter.call(field, text);
  field.dispatchEvent(new Event('input', {{ bubbles: true }}));
  field.dispatchEvent(new Event('change', {{ bubbles: true }}));
}} else {{
  const range = document.createRange();
  range.selectNodeContents(field);
  const selection = window.getSelection();
  selection.removeAllRanges();
  selection.addRange(range);
  let inserted = false;
  try {{ inserted = document.execCommand('insertText', false, text); }} catch (_) {{ inserted = false; }}
  const current = (field.innerText || field.textContent || '').trim();
  if (!inserted || (text.trim().length > 4 && current.length < Math.min(4, text.trim().length))) {{
    field.textContent = text;
    field.dispatchEvent(new InputEvent('input', {{ bubbles: true, inputType: 'insertText', data: text }}));
  }}
}}
return true;
}})()"#,
            text = serde_json::to_string(caption).map_err(|_| "The caption is invalid.".to_string())?
        );
        if self.evaluate(&script)?.as_bool() != Some(true) {
            return Err("Facebook did not show the caption field.".into());
        }
        Ok(())
    }

    pub(crate) fn publish_ready(&mut self) -> Result<(), String> {
        let value = self.evaluate(
            r#"(() => {
const visible = el => { const r = el.getBoundingClientRect(); const s = getComputedStyle(el); return r.width > 0 && r.height > 0 && s.visibility !== 'hidden' && s.display !== 'none'; };
const items = [...document.querySelectorAll('button, [role="button"], input[type="submit"]')].filter(visible);
const button = items.find(el => /^(post|publish|share|post reel|publish reel|post video|publish video)$/i.test(((el.getAttribute('aria-label') || '') + ' ' + (el.innerText || el.textContent || '')).trim()) || /post reel|publish reel/i.test(el.getAttribute('aria-label') || ''));
return !!button && !button.disabled && button.getAttribute('aria-disabled') !== 'true';
})()"#,
        )?;
        if value.as_bool() != Some(true) {
            return Err("The Facebook Post button is not ready.".into());
        }
        Ok(())
    }

    pub(crate) fn publish(&mut self) -> Result<(), String> {
        let clicked = self.evaluate(
            r#"(() => {
const visible = el => { const r = el.getBoundingClientRect(); const s = getComputedStyle(el); return r.width > 0 && r.height > 0 && s.visibility !== 'hidden' && s.display !== 'none'; };
const items = [...document.querySelectorAll('button, [role="button"], input[type="submit"]')].filter(visible);
const matches = items.filter(el => /^(post|publish|share|post reel|publish reel|post video|publish video)$/i.test(((el.getAttribute('aria-label') || '') + ' ' + (el.innerText || el.textContent || '')).trim()) || /post reel|publish reel/i.test(el.getAttribute('aria-label') || ''));
const enabled = matches.filter(el => !el.disabled && el.getAttribute('aria-disabled') !== 'true');
if (!enabled.length) return false;
const button = enabled.find(el => el.closest('[role="dialog"]')) || enabled[enabled.length - 1];
button.click();
return true;
})()"#,
        )?;
        if clicked.as_bool() != Some(true) {
            return Err("Facebook did not show a ready Post button.".into());
        }
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            if let Ok(value) = self.evaluate(
                r#"(() => {
if (document.querySelector('[data-published="true"]')) return true;
const text = (document.body?.innerText || '').toLowerCase();
return /your reel (is now|was) (shared|posted|published)|reel shared|posted successfully|published successfully|your post is (now )?(live|published)/.test(text);
})()"#,
            ) {
                if value.as_bool() == Some(true) {
                    return Ok(());
                }
            }
            if Instant::now() > deadline {
                return Err("Facebook did not confirm that the reel was published.".into());
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    }
}

impl Drop for ChromiumSession {
    fn drop(&mut self) {
        let _ = self.cdp.call("Browser.close", json!({}));
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub(crate) fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|value| value.as_millis() as u64).unwrap_or(0)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BrowserStep {
    pub key: String,
    pub label: String,
    pub status: String,
    pub detail: String,
    pub at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct BrowserState {
    pub state: String,
    pub pending_confirmation: bool,
    pub page: String,
    pub reel_index: usize,
    pub reel_count: usize,
    pub current_video: String,
    pub caption: String,
    pub hashtags: String,
    pub steps: Vec<BrowserStep>,
    pub message: String,
}

impl Default for BrowserState {
    fn default() -> Self {
        Self {
            state: "idle".into(),
            pending_confirmation: false,
            page: String::new(),
            reel_index: 0,
            reel_count: 0,
            current_video: String::new(),
            caption: String::new(),
            hashtags: String::new(),
            steps: Vec::new(),
            message: "No Facebook browser post has started.".into(),
        }
    }
}

impl BrowserState {
    pub(crate) fn step(&mut self, key: &str, label: &str, status: &str, detail: &str) {
        if let Some(existing) = self.steps.iter_mut().find(|step| step.key == key) {
            existing.label = label.to_string();
            existing.status = status.to_string();
            existing.detail = detail.to_string();
            existing.at = now_ms();
        } else {
            self.steps.push(BrowserStep {
                key: key.to_string(),
                label: label.to_string(),
                status: status.to_string(),
                detail: detail.to_string(),
                at: now_ms(),
            });
        }
        self.steps.truncate(80);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_facebook_cookies_and_skips_other_sites() {
        let text = "# Netscape HTTP Cookie File\n#HttpOnly_.facebook.com\tTRUE\t/\tTRUE\t4102444800\txs\tabc123\n.facebook.com\tTRUE\t/\tFALSE\t0\tc_user\t10001\n.example.com\tTRUE\t/\tFALSE\t0\tsid\tbad\n";
        let cookies = parse_facebook_cookies(text);
        assert_eq!(cookies.len(), 2);
        assert_eq!(cookies[0].name, "xs");
        assert!(cookies[0].http_only);
        assert_eq!(cookies[0].expires, 4102444800);
        assert_eq!(cookies[1].name, "c_user");
        assert_eq!(cookies[1].domain, ".facebook.com");
    }

    #[test]
    fn builds_reels_urls_for_page_links() {
        let origin = "https://www.facebook.com";
        assert_eq!(facebook_reels_url(origin, None, false).unwrap(), "https://www.facebook.com/reels/create");
        assert_eq!(facebook_reels_url(origin, Some("https://www.facebook.com/ZooPage"), false).unwrap(), "https://www.facebook.com/ZooPage/reels/create");
        assert_eq!(facebook_reels_url(origin, Some("https://www.facebook.com/ZooPage/reels/create"), false).unwrap(), "https://www.facebook.com/ZooPage/reels/create");
        assert_eq!(facebook_reels_url(origin, Some("https://www.facebook.com/profile.php?id=123"), false).unwrap(), "https://www.facebook.com/profile.php?id=123");
        assert_eq!(facebook_reels_url(origin, Some("Zoo Page"), true).unwrap(), "https://www.facebook.com/pages/create");
        assert!(facebook_reels_url(origin, Some("https://evil.example/ZooPage"), false).is_err());
    }

    #[test]
    fn browser_state_tracks_steps_by_key() {
        let mut state = BrowserState::default();
        state.step("open", "Open Chromium", "running", "Starting browser.");
        state.step("open", "Open Chromium", "done", "Opened Chromium.");
        assert_eq!(state.steps.len(), 1);
        assert_eq!(state.steps[0].status, "done");
        assert_eq!(state.steps[0].detail, "Opened Chromium.");
    }
}
