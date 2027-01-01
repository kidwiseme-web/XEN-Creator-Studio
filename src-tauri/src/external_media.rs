use crate::{admin, asset_library, assistant};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::AppHandle;

pub(crate) const PROVIDERS: [&str; 6] = ["pixabay", "pexels", "giphy", "freesound", "openverse", "wikimedia"];
pub(crate) const EXTERNAL_IMPORT: &str = "external_import";
const PAGE_SIZE: u32 = 20;
const MAX_QUERY: usize = 100;
const USER_AGENT: &str = "XENCreatorStudio/0.12 (Windows desktop app; local media search)";

static SESSION: OnceLock<Mutex<BTreeMap<String, u64>>> = OnceLock::new();

fn session_map() -> &'static Mutex<BTreeMap<String, u64>> {
    SESSION.get_or_init(|| Mutex::new(BTreeMap::new()))
}

fn count_request(provider: &str) {
    if let Ok(mut map) = session_map().lock() {
        *map.entry(provider.to_string()).or_insert(0) += 1;
    }
}

fn session_counts() -> BTreeMap<String, u64> {
    session_map().lock().map(|map| map.clone()).unwrap_or_default()
}

fn key_name(provider: &str) -> String {
    format!("external-key-{provider}")
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|value| value.as_millis() as u64).unwrap_or(0)
}

fn valid_provider(provider: &str) -> Result<String, String> {
    let clean = provider.trim().to_lowercase();
    if PROVIDERS.contains(&clean.as_str()) {
        Ok(clean)
    } else {
        Err(format!("Unknown outside media provider \"{provider}\". Choose pixabay, pexels, giphy, freesound, openverse or wikimedia."))
    }
}

fn provider_label(provider: &str) -> &'static str {
    match provider {
        "pixabay" => "Pixabay",
        "pexels" => "Pexels",
        "giphy" => "Giphy",
        "freesound" => "Freesound",
        "openverse" => "Openverse",
        "wikimedia" => "Wikimedia Commons",
        _ => "Outside provider",
    }
}

fn needs_key(provider: &str) -> bool {
    matches!(provider, "pixabay" | "pexels" | "giphy" | "freesound")
}

fn key_optional(provider: &str) -> bool {
    provider == "openverse"
}

fn no_key_works(provider: &str) -> bool {
    matches!(provider, "openverse" | "wikimedia")
}

fn signup_url(provider: &str) -> &'static str {
    match provider {
        "pixabay" => "https://pixabay.com/api/docs/",
        "pexels" => "https://www.pexels.com/api/",
        "giphy" => "https://developers.giphy.com/dashboard/",
        "freesound" => "https://freesound.org/apiv2/apply/",
        "openverse" => "https://api.openverse.org/",
        "wikimedia" => "https://commons.wikimedia.org/wiki/Commons:API",
        _ => "https://example.com/",
    }
}

fn limits(provider: &str) -> &'static str {
    match provider {
        "pixabay" => "Pixabay API: up to 100 requests per minute. Wait a minute after a 429 reply.",
        "pexels" => "Pexels API: 200 requests per hour and 20,000 per month on the standard key.",
        "giphy" => "Giphy API: free beta keys have a small hourly limit. Wait if Giphy returns 429, or use a production key.",
        "freesound" => "Freesound API: 60 requests per minute and 2,000 per day. Previews download without OAuth2; original files need OAuth2.",
        "openverse" => "Openverse anonymous: about 20 requests per minute burst and 200 per day. Add an optional token for higher limits.",
        "wikimedia" => "Wikimedia Commons API: no key. Be gentle with requests; search can reply busy at peak times.",
        _ => "",
    }
}

fn kinds_for(provider: &str) -> Vec<String> {
    match provider {
        "pixabay" | "pexels" => vec!["image".into(), "video".into()],
        "giphy" => vec!["image".into()],
        "freesound" => vec!["audio".into()],
        "openverse" => vec!["image".into(), "audio".into()],
        "wikimedia" => vec!["image".into(), "audio".into(), "video".into()],
        _ => Vec::new(),
    }
}

fn provider_status(provider: &str, key_saved: bool) -> (String, String) {
    let label = provider_label(provider);
    if no_key_works(provider) && provider == "wikimedia" {
        return (
            "No key needed. Search uses the open Wikimedia Commons API.".into(),
            "Type a search and choose Search.".into(),
        );
    }
    if provider == "openverse" {
        return if key_saved {
            ("Optional Openverse token saved (hidden). Higher limits apply.".into(), "Type a search and choose Search.".into())
        } else {
            ("No token saved. Anonymous search works with lower limits.".into(), "Type a search and choose Search. Add a token in Settings if you need higher limits.".into())
        };
    }
    if key_saved {
        ("Key saved (hidden).".into(), "Type a search and choose Search.".into())
    } else {
        (
            format!("No {label} API key saved. Next step: add a free {label} key in Settings. Openverse and Wikimedia Commons work without a key."),
            "Add a key in Settings to search this provider. The other providers keep working.".into(),
        )
    }
}

fn task_summary(err: &str) -> String {
    if err.to_lowercase().contains("key") || err.to_lowercase().contains("token") || err.to_lowercase().contains("unauthorized") {
        "The provider rejected the key or no key is saved. Next step: open Settings and save a valid key, or use Openverse or Wikimedia Commons without a key.".into()
    } else if err.to_lowercase().contains("429") || err.to_lowercase().contains("rate limit") {
        "The provider rate limit was reached. Next step: wait a minute and try again.".into()
    } else {
        err.to_string()
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExternalProviderView {
    pub id: String,
    pub name: String,
    pub needs_key: bool,
    pub key_optional: bool,
    pub key_saved: bool,
    pub no_key_works: bool,
    pub ready: bool,
    pub status: String,
    pub action_hint: String,
    pub signup_url: String,
    pub limits: String,
    pub kinds: Vec<String>,
    pub requests_this_session: u64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExternalMediaView {
    pub providers: Vec<ExternalProviderView>,
    pub total_requests: u64,
    pub attribution_note: String,
}

fn build_view(app: &AppHandle) -> ExternalMediaView {
    let counts = session_counts();
    let providers = PROVIDERS
        .iter()
        .map(|id| {
            let saved = assistant::app_secret_get(app, &key_name(id)).is_some();
            let (status, hint) = provider_status(id, saved);
            ExternalProviderView {
                id: id.to_string(),
                name: provider_label(id).to_string(),
                needs_key: needs_key(id),
                key_optional: key_optional(id),
                key_saved: saved,
                no_key_works: no_key_works(id),
                ready: no_key_works(id) || saved,
                status,
                action_hint: hint,
                signup_url: signup_url(id).to_string(),
                limits: limits(id).to_string(),
                kinds: kinds_for(id),
                requests_this_session: counts.get(*id).copied().unwrap_or(0),
            }
        })
        .collect();
    let total_requests = counts.values().sum();
    ExternalMediaView {
        providers,
        total_requests,
        attribution_note: "Every downloaded item keeps its provider, author, licence name, licence URL, source page URL and a plain licence note. If a provider gives no licence, XEN stores Unknown and does not treat the file as free.".into(),
    }
}

#[tauri::command]
pub(crate) fn external_media_view(app: AppHandle) -> Result<ExternalMediaView, String> {
    Ok(build_view(&app))
}

#[tauri::command]
pub(crate) fn external_save_key(app: AppHandle, provider: String, key: String) -> Result<ExternalMediaView, String> {
    let provider = valid_provider(&provider)?;
    let key = key.trim();
    if key.is_empty() {
        return Err("Paste a key first. Next step: copy the key from the provider site, paste it into the box, then choose Save key.".into());
    }
    if key.len() > 512 || key.chars().any(|c| c.is_control()) {
        return Err("That key does not look valid. Next step: paste only the key text from the provider site.".into());
    }
    assistant::app_secret_set(&app, &key_name(&provider), Some(key))?;
    let _ = admin::audit(&app, "external-media", "external key saved", &format!("Saved key for {}", provider_label(&provider)));
    Ok(build_view(&app))
}

#[tauri::command]
pub(crate) fn external_clear_key(app: AppHandle, provider: String) -> Result<ExternalMediaView, String> {
    let provider = valid_provider(&provider)?;
    assistant::app_secret_set(&app, &key_name(&provider), None)?;
    let _ = admin::audit(&app, "external-media", "external key removed", &format!("Removed key for {}", provider_label(&provider)));
    Ok(build_view(&app))
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct ExternalResult {
    pub result_id: String,
    pub provider: String,
    pub provider_name: String,
    pub kind: String,
    pub title: String,
    pub author: String,
    pub license_name: String,
    pub license_url: String,
    pub source_url: String,
    pub license_note: String,
    pub attribution: String,
    pub thumbnail_url: String,
    pub download_url: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub duration_ms: Option<u64>,
    pub bytes: Option<u64>,
    pub mime: Option<String>,
    pub description: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExternalPage {
    pub provider: String,
    pub provider_name: String,
    pub query: String,
    pub kind: String,
    pub page: u32,
    pub page_size: u32,
    pub total: Option<u64>,
    pub has_next: bool,
    pub results: Vec<ExternalResult>,
    pub requests_this_session: u64,
    pub total_requests: u64,
    pub latency_ms: u64,
    pub key_saved: bool,
    pub no_key_works: bool,
    pub attribution_note: String,
    pub giphy_attribution: bool,
}

fn normalize_query(query: &str) -> Result<String, String> {
    let clean = query.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.is_empty() {
        return Err("Type search words first. Next step: enter a word like rain or sunrise.".into());
    }
    if clean.chars().count() > MAX_QUERY {
        return Err(format!("Search words are too long. Next step: keep the search under {MAX_QUERY} characters."));
    }
    if clean.chars().any(|c| c.is_control()) {
        return Err("Search words contain invalid characters. Next step: type plain words.".into());
    }
    Ok(clean)
}

fn normalize_kind(provider: &str, kind: &str) -> Result<String, String> {
    let raw = kind.trim().to_lowercase();
    let kind = match raw.as_str() {
        "" => match provider {
            "freesound" | "openverse" | "wikimedia" => "image",
            "giphy" => "image",
            _ => "image",
        },
        "photo" | "photos" | "picture" | "pictures" | "gif" | "gifs" | "image" => "image",
        "music" | "sound" | "sounds" | "sfx" | "audio" | "song" | "track" => "audio",
        "clip" | "clips" | "video" | "videos" => "video",
        _ => return Err(format!("Unknown media kind \"{kind}\". Choose image, audio or video.")),
    };
    let kind = if provider == "freesound" && raw.is_empty() { "audio" } else { kind };
    match (provider, kind) {
        ("pixabay" | "pexels", "audio") => Err(format!("{}'s official API provides images and videos, not audio. Next step: choose Freesound or Openverse for audio.", provider_label(provider))),
        ("giphy", "audio" | "video") => Err("Giphy provides GIF images only. Next step: choose image for Giphy, or choose another provider for audio or video.".into()),
        ("freesound", "image" | "video") => Err("Freesound provides audio only. Next step: choose audio, or choose another provider for images or video.".into()),
        ("pixabay" | "pexels", "image" | "video") => Ok(kind.to_string()),
        ("giphy", "image") => Ok("image".into()),
        ("freesound", "audio") => Ok("audio".into()),
        ("openverse", "image" | "audio") => Ok(kind.to_string()),
        ("wikimedia", "image" | "audio" | "video") => Ok(kind.to_string()),
        _ => Err(format!("{} does not support {kind}. Next step: pick a supported media kind.", provider_label(provider))),
    }
}

fn encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.as_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*byte as char),
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

fn base64_none() {}

fn client(timeout: u64) -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(timeout))
        .redirect(reqwest::redirect::Policy::limited(5))
        .build()
        .map_err(|_| "XEN could not prepare the web request. Next step: try again.".to_string())
}

struct HttpReply {
    status: u16,
    retry_after: Option<String>,
    body: String,
    final_url: String,
}

fn http_get(provider: &str, url: &str, header: Option<(&str, &str)>, timeout: u64) -> Result<HttpReply, String> {
    let label = provider_label(provider);
    let client = client(timeout)?;
    count_request(provider);
    let mut request = client.get(url).header("User-Agent", USER_AGENT).header("Accept", "application/json, */*");
    if let Some((name, value)) = header {
        request = request.header(name, value);
    }
    let mut response = request.send().map_err(|_| format!("Could not reach {label}. Next step: check the internet connection and try again."))?;
    let status = response.status().as_u16();
    let retry_after = response.headers().get("retry-after").and_then(|value| value.to_str().ok()).map(|value| value.to_string());
    let final_url = response.url().to_string();
    let mut body = String::new();
    let mut limited = response.by_ref().take(8 * 1024 * 1024 + 1);
    limited.read_to_string(&mut body).map_err(|_| format!("{label} returned a reply XEN could not read. Next step: try again."))?;
    if body.len() > 8 * 1024 * 1024 {
        return Err(format!("{label} returned a reply that was too large. Next step: try a narrower search."));
    }
    Ok(HttpReply { status, retry_after, body, final_url })
}

fn status_error(provider: &str, status: u16, retry_after: Option<&str>) -> String {
    let label = provider_label(provider);
    match status {
        401 | 403 => format!("{label} rejected the API key or it is missing. Next step: open Settings, save a valid {label} key, then try again."),
        429 => match retry_after {
            Some(value) if !value.trim().is_empty() => format!("{label} rate limit reached (HTTP 429). Next step: wait {value} seconds, then try again."),
            _ => format!("{label} rate limit reached (HTTP 429). Next step: wait a minute, then try again."),
        },
        400 if provider == "pixabay" => "Pixabay rejected the request or the API key is missing. Next step: check the Pixabay key in Settings, then try again.".into(),
        404 => format!("{label} could not find that item. Next step: search again and pick another result."),
        500..=599 => format!("{label} is busy or unavailable right now (HTTP {status}). Next step: try again in a moment."),
        _ => format!("{label} returned HTTP {status}. Next step: check the search words and try again."),
    }
}

fn parse_json(provider: &str, reply: &HttpReply) -> Result<Value, String> {
    if reply.status >= 400 {
        return Err(status_error(provider, reply.status, reply.retry_after.as_deref()));
    }
    serde_json::from_str(&reply.body).map_err(|_| format!("{} returned a reply XEN could not read. Next step: try again.", provider_label(provider)))
}

fn clean_text(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ").trim().to_string()
}

fn strip_html(input: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    clean_text(&out.replace("&amp;", "&").replace("&quot;", "\"").replace("&#039;", "'").replace("&lt;", "<").replace("&gt;", ">"))
}

fn str_field(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or("").trim().to_string()
}

fn u64_field(value: &Value, key: &str) -> Option<u64> {
    let raw = value.get(key)?;
    raw.as_u64().or_else(|| raw.as_f64().map(|v| v.max(0.0) as u64)).or_else(|| raw.as_str().and_then(|s| s.parse().ok()))
}

fn u32_field(value: &Value, key: &str) -> Option<u32> {
    u64_field(value, key).map(|v| v.min(u32::MAX as u64) as u32)
}

fn license_from_url(url: &str) -> String {
    let lower = url.to_lowercase();
    if lower.contains("publicdomain/zero") || lower.contains("cc0") {
        "CC0 1.0".into()
    } else if lower.contains("publicdomain/mark") {
        "Public Domain Mark 1.0".into()
    } else if lower.contains("licenses/by-nc-nd/") {
        "CC BY-NC-ND".into()
    } else if lower.contains("licenses/by-nc-sa/") {
        "CC BY-NC-SA".into()
    } else if lower.contains("licenses/by-nc/") {
        "CC BY-NC".into()
    } else if lower.contains("licenses/by-nd/") {
        "CC BY-ND".into()
    } else if lower.contains("licenses/by-sa/") {
        "CC BY-SA".into()
    } else if lower.contains("licenses/by/") {
        "CC BY".into()
    } else if lower.is_empty() {
        "Unknown".into()
    } else {
        url.to_string()
    }
}

fn license_with_version(name: &str, version: &str) -> String {
    if name == "Unknown" || name.starts_with("http") {
        name.to_string()
    } else if version.trim().is_empty() {
        name.to_string()
    } else {
        format!("{name} {version}")
    }
}

fn openverse_license(result: &Value) -> (String, String, String, String) {
    let slug = str_field(result, "license").to_lowercase();
    let version = str_field(result, "license_version");
    let url = str_field(result, "license_url");
    if slug.is_empty() || url.is_empty() {
        return ("Unknown".into(), url, "Openverse did not provide a licence for this result. Treat it as unknown and check the source page before use.".into(), String::new());
    }
    let base = match slug.as_str() {
        "pdm" => "Public Domain Mark",
        "cc0" => "CC0",
        "by" => "CC BY",
        "by-sa" => "CC BY-SA",
        "by-nc" => "CC BY-NC",
        "by-nc-sa" => "CC BY-NC-SA",
        "by-nd" => "CC BY-ND",
        "by-nc-nd" => "CC BY-NC-ND",
        other => other,
    };
    let name = license_with_version(base, &version);
    let note = format!("Openverse lists this as {name}. Licence URL: {url}. Check the licence terms before use; some licences need credit or limit commercial use.");
    let attribution = str_field(result, "attribution");
    (name, url, note, attribution)
}

fn freesound_result(result: &Value) -> ExternalResult {
    let id = result.get("id").map(|v| v.to_string().trim_matches('"').to_string()).unwrap_or_default();
    let username = str_field(result, "username");
    let name = str_field(result, "name");
    let license_raw = str_field(result, "license");
    let (license_name, note) = if license_raw.is_empty() {
        ("Unknown".into(), "Freesound did not provide a licence in the search result. Treat it as unknown and check the sound page before use.".into())
    } else {
        let name = license_from_url(&license_raw);
        let note = format!("Freesound lists licence {name} ({license_raw}). Check the licence terms before use; some licences need credit or limit commercial use.");
        (name, note)
    };
    let previews = result.get("previews").cloned().unwrap_or(Value::Null);
    let download = ["preview-hq-mp3", "preview-mp3", "preview-hq-ogg", "preview-lq-mp3"]
        .iter()
        .find_map(|key| previews.get(*key).and_then(Value::as_str).filter(|v| !v.is_empty()).map(str::to_string))
        .unwrap_or_default();
    let thumbnail = result.get("images").and_then(|images| images.get("waveform_m").or_else(|| images.get("waveform_l"))).and_then(Value::as_str).unwrap_or("").to_string();
    let duration_ms = result.get("duration").and_then(Value::as_f64).map(|sec| (sec.max(0.0) * 1000.0).round() as u64);
    ExternalResult {
        result_id: id.clone(),
        provider: "freesound".into(),
        provider_name: "Freesound".into(),
        kind: "audio".into(),
        title: if name.is_empty() { format!("Freesound sound {id}") } else { name },
        author: if username.is_empty() { "Unknown".into() } else { username.clone() },
        license_name: license_name.clone(),
        license_url: license_raw,
        source_url: format!("https://freesound.org/people/{}/sounds/{id}/", encode(&username)),
        license_note: note,
        attribution: format!("Sound by {username} on Freesound. Licence: {license_name}."),
        thumbnail_url: thumbnail,
        download_url: download,
        width: None,
        height: None,
        duration_ms,
        bytes: u64_field(result, "filesize"),
        mime: Some("audio/mpeg".into()),
        description: clean_text(&str_field(result, "description")).chars().take(300).collect(),
    }
}

fn search_pixabay(app: &AppHandle, key: &str, query: &str, kind: &str, page: u32) -> Result<(Vec<ExternalResult>, Option<u64>, bool), String> {
    let endpoint = if kind == "video" { "videos" } else { "" };
    let url = format!("https://pixabay.com/api/{endpoint}?key={}&q={}&page={page}&per_page={PAGE_SIZE}&safesearch=true", encode(key), encode(query));
    let reply = http_get("pixabay", &url, None, 20)?;
    let value = parse_json("pixabay", &reply)?;
    let hits = value.get("hits").and_then(Value::as_array).cloned().unwrap_or_default();
    let total = u64_field(&value, "totalHits");
    let mut results = Vec::new();
    for hit in hits {
        let id = hit.get("id").map(|v| v.to_string().trim_matches('"').to_string()).unwrap_or_default();
        let page_url = str_field(&hit, "pageURL");
        let tags = str_field(&hit, "tags");
        let author = str_field(&hit, "user");
        let title = tags.split(',').next().map(str::trim).filter(|v| !v.is_empty()).map(|v| {
            let mut chars = v.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => v.to_string(),
            }
        }).unwrap_or_else(|| format!("Pixabay {} {id}", if kind == "video" { "video" } else { "image" }));
        if kind == "video" {
            let videos = hit.get("videos").cloned().unwrap_or(Value::Null);
            let chosen = ["large", "medium", "small", "tiny"]
                .iter()
                .filter_map(|size| videos.get(*size))
                .find(|entry| entry.get("url").and_then(Value::as_str).is_some_and(|v| !v.is_empty()));
            let Some(entry) = chosen else { continue };
            let download = str_field(entry, "url");
            let thumbnail = ["large", "medium", "small", "tiny"]
                .iter()
                .filter_map(|size| videos.get(*size))
                .find_map(|item| item.get("thumbnail").and_then(Value::as_str).filter(|v| !v.is_empty()).map(str::to_string))
                .unwrap_or_default();
            let duration_sec = u64_field(&hit, "duration").unwrap_or(0);
            results.push(ExternalResult {
                result_id: id.clone(),
                provider: "pixabay".into(),
                provider_name: "Pixabay".into(),
                kind: "video".into(),
                title,
                author: if author.is_empty() { "Unknown".into() } else { author.clone() },
                license_name: "Pixabay Content License".into(),
                license_url: "https://pixabay.com/service/license-summary/".into(),
                source_url: page_url,
                license_note: "Pixabay Content License: free to use, credit not required, do not sell unaltered copies. Check the Pixabay licence before use.".into(),
                attribution: format!("Video by {author} on Pixabay. Licence: Pixabay Content License."),
                thumbnail_url: thumbnail,
                download_url: download,
                width: u32_field(entry, "width"),
                height: u32_field(entry, "height"),
                duration_ms: if duration_sec > 0 { Some(duration_sec * 1000) } else { None },
                bytes: u64_field(entry, "size"),
                mime: Some("video/mp4".into()),
                description: tags,
            });
        } else {
            let download = str_field(&hit, "largeImageURL");
            let download = if download.is_empty() { str_field(&hit, "webformatURL") } else { download };
            let thumbnail = str_field(&hit, "previewURL");
            results.push(ExternalResult {
                result_id: id.clone(),
                provider: "pixabay".into(),
                provider_name: "Pixabay".into(),
                kind: "image".into(),
                title,
                author: if author.is_empty() { "Unknown".into() } else { author.clone() },
                license_name: "Pixabay Content License".into(),
                license_url: "https://pixabay.com/service/license-summary/".into(),
                source_url: page_url,
                license_note: "Pixabay Content License: free to use, credit not required, do not sell unaltered copies. Check the Pixabay licence before use.".into(),
                attribution: format!("Image by {author} on Pixabay. Licence: Pixabay Content License."),
                thumbnail_url: if thumbnail.is_empty() { str_field(&hit, "webformatURL") } else { thumbnail },
                download_url: download,
                width: u32_field(&hit, "imageWidth"),
                height: u32_field(&hit, "imageHeight"),
                duration_ms: None,
                bytes: None,
                mime: Some("image/jpeg".into()),
                description: tags,
            });
        }
    }
    let has_next = total.is_some_and(|t| (page as u64) * (PAGE_SIZE as u64) < t);
    Ok((results, total, has_next))
}

fn search_pexels(key: &str, query: &str, kind: &str, page: u32) -> Result<(Vec<ExternalResult>, Option<u64>, bool), String> {
    let url = if kind == "video" {
        format!("https://api.pexels.com/videos/search?query={}&page={page}&per_page={PAGE_SIZE}", encode(query))
    } else {
        format!("https://api.pexels.com/v1/search?query={}&page={page}&per_page={PAGE_SIZE}", encode(query))
    };
    let reply = http_get("pexels", &url, Some(("Authorization", key)), 20)?;
    let value = parse_json("pexels", &reply)?;
    let total = u64_field(&value, "total_results");
    let mut results = Vec::new();
    if kind == "video" {
        for item in value.get("videos").and_then(Value::as_array).cloned().unwrap_or_default() {
            let id = item.get("id").map(|v| v.to_string().trim_matches('"').to_string()).unwrap_or_default();
            let author = item.get("user").map(|u| str_field(u, "name")).unwrap_or_default();
            let page_url = str_field(&item, "url");
            let thumbnail = str_field(&item, "image");
            let files = item.get("video_files").and_then(Value::as_array).cloned().unwrap_or_default();
            let mut candidates: Vec<Value> = files.into_iter().filter(|file| {
                str_field(file, "link").starts_with("https://") && str_field(file, "file_type").starts_with("video/mp4")
            }).collect();
            candidates.sort_by_key(|file| {
                let width = u32_field(file, "width").unwrap_or(0);
                (u32::from(width < 720), u32::from(width > 1920), width)
            });
            let Some(file) = candidates.first() else { continue };
            let title = str_field(&item, "title");
            let title = if !title.is_empty() { title } else {
                page_url.trim_end_matches('/').rsplit('/').next().unwrap_or("").rsplit_once('-').map(|(slug, _)| slug.replace('-', " ")).filter(|s| !s.is_empty()).unwrap_or_else(|| format!("Pexels video {id}"))
            };
            let duration = u64_field(&item, "duration").unwrap_or(0);
            results.push(ExternalResult {
                result_id: id.clone(),
                provider: "pexels".into(),
                provider_name: "Pexels".into(),
                kind: "video".into(),
                title,
                author: if author.is_empty() { "Unknown".into() } else { author.clone() },
                license_name: "Pexels License".into(),
                license_url: "https://www.pexels.com/license/".into(),
                source_url: page_url,
                license_note: "Pexels License: free to use, credit not required, do not sell unaltered copies or imply endorsement. Check the Pexels licence before use.".into(),
                attribution: format!("Video by {author} on Pexels. Licence: Pexels License."),
                thumbnail_url: thumbnail,
                download_url: str_field(file, "link"),
                width: u32_field(file, "width").or_else(|| u32_field(&item, "width")),
                height: u32_field(file, "height").or_else(|| u32_field(&item, "height")),
                duration_ms: if duration > 0 { Some(duration * 1000) } else { None },
                bytes: None,
                mime: Some("video/mp4".into()),
                description: str_field(&item, "alt"),
            });
        }
    } else {
        for item in value.get("photos").and_then(Value::as_array).cloned().unwrap_or_default() {
            let id = item.get("id").map(|v| v.to_string().trim_matches('"').to_string()).unwrap_or_default();
            let src = item.get("src").cloned().unwrap_or(Value::Null);
            let download = [src.get("original"), src.get("large2x"), src.get("large")]
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .find(|v| !v.is_empty())
                .unwrap_or("")
                .to_string();
            let thumbnail = [src.get("medium"), src.get("large"), src.get("small")]
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .find(|v| !v.is_empty())
                .unwrap_or("")
                .to_string();
            let author = str_field(&item, "photographer");
            let alt = str_field(&item, "alt");
            let title = if alt.is_empty() { format!("Pexels photo {id}") } else { alt.chars().take(80).collect() };
            results.push(ExternalResult {
                result_id: id.clone(),
                provider: "pexels".into(),
                provider_name: "Pexels".into(),
                kind: "image".into(),
                title,
                author: if author.is_empty() { "Unknown".into() } else { author.clone() },
                license_name: "Pexels License".into(),
                license_url: "https://www.pexels.com/license/".into(),
                source_url: str_field(&item, "url"),
                license_note: "Pexels License: free to use, credit not required, do not sell unaltered copies or imply endorsement. Check the Pexels licence before use.".into(),
                attribution: format!("Photo by {author} on Pexels. Licence: Pexels License."),
                thumbnail_url: thumbnail,
                download_url: download,
                width: u32_field(&item, "width"),
                height: u32_field(&item, "height"),
                duration_ms: None,
                bytes: None,
                mime: Some("image/jpeg".into()),
                description: alt,
            });
        }
    }
    let has_next = total.is_some_and(|t| (page as u64) * (PAGE_SIZE as u64) < t);
    Ok((results, total, has_next))
}

fn search_giphy(key: &str, query: &str, page: u32) -> Result<(Vec<ExternalResult>, Option<u64>, bool), String> {
    let offset = (page.saturating_sub(1)) * PAGE_SIZE;
    let url = format!("https://api.giphy.com/v1/gifs/search?api_key={}&q={}&limit={PAGE_SIZE}&offset={offset}&rating=g", encode(key), encode(query));
    let reply = http_get("giphy", &url, None, 20)?;
    let value = parse_json("giphy", &reply)?;
    if let Some(meta) = value.get("meta") {
        let status = meta.get("status").and_then(Value::as_u64).unwrap_or(200);
        if status == 401 || status == 403 {
            return Err(status_error("giphy", status as u16, None));
        }
        if status == 429 {
            return Err(status_error("giphy", 429, None));
        }
    }
    let total = value.get("pagination").and_then(|p| u64_field(p, "total_count"));
    let mut results = Vec::new();
    for item in value.get("data").and_then(Value::as_array).cloned().unwrap_or_default() {
        let id = str_field(&item, "id");
        let images = item.get("images").cloned().unwrap_or(Value::Null);
        let original = images.get("original").cloned().unwrap_or(Value::Null);
        let download = str_field(&original, "url");
        let fixed = images.get("fixed_height").cloned().unwrap_or(Value::Null);
        let thumbnail = if str_field(&fixed, "url").is_empty() { download.clone() } else { str_field(&fixed, "url") };
        let user = item.get("user").cloned().unwrap_or(Value::Null);
        let author = [str_field(&user, "display_name"), str_field(&user, "username")].into_iter().find(|v| !v.is_empty()).unwrap_or_else(|| "Unknown".into());
        let title = str_field(&item, "title");
        let title = if title.is_empty() { format!("Giphy GIF {id}") } else { title };
        let source = [str_field(&item, "url"), str_field(&item, "bitly_url"), format!("https://giphy.com/gifs/{id}")].into_iter().find(|v| !v.is_empty()).unwrap_or_default();
        results.push(ExternalResult {
            result_id: id.clone(),
            provider: "giphy".into(),
            provider_name: "Giphy".into(),
            kind: "image".into(),
            title,
            author: author.clone(),
            license_name: "Unknown".into(),
            license_url: String::new(),
            source_url: source,
            license_note: "Giphy does not provide a licence for this GIF. XEN stores the licence as Unknown and does not treat it as free. Check the source page before use.".into(),
            attribution: format!("GIF by {author} on GIPHY. Powered by GIPHY."),
            thumbnail_url: thumbnail,
            download_url: download,
            width: u32_field(&original, "width").or_else(|| u32_field(&fixed, "width")),
            height: u32_field(&original, "height").or_else(|| u32_field(&fixed, "height")),
            duration_ms: None,
            bytes: u64_field(&original, "size"),
            mime: Some("image/gif".into()),
            description: "Animated GIF from Giphy. Licence unknown.".into(),
        });
    }
    let has_next = total.is_some_and(|t| (offset as u64) + (results.len() as u64) < t);
    Ok((results, total, has_next))
}

fn search_freesound(key: &str, query: &str, page: u32) -> Result<(Vec<ExternalResult>, Option<u64>, bool), String> {
    let fields = "id,name,username,duration,license,description,tags,previews,filesize,images";
    let url = format!("https://freesound.org/apiv2/search/?query={}&page={page}&page_size={PAGE_SIZE}&fields={fields}", encode(query));
    let reply = http_get("freesound", &url, Some(("Authorization", &format!("Token {key}"))), 20)?;
    let value = parse_json("freesound", &reply)?;
    let total = u64_field(&value, "count");
    let mut results = Vec::new();
    for item in value.get("results").and_then(Value::as_array).cloned().unwrap_or_default() {
        let result = freesound_result(&item);
        if !result.download_url.is_empty() {
            results.push(result);
        }
    }
    let has_next = value.get("next").is_some_and(|next| !next.is_null());
    Ok((results, total, has_next))
}

fn search_openverse(app: &AppHandle, query: &str, kind: &str, page: u32) -> Result<(Vec<ExternalResult>, Option<u64>, bool), String> {
    let endpoint = if kind == "audio" { "audio" } else { "images" };
    let url = format!("https://api.openverse.org/v1/{endpoint}/?q={}&page={page}&page_size={PAGE_SIZE}", encode(query));
    let token = assistant::app_secret_get(app, &key_name("openverse"));
    let bearer = token.as_deref().map(|value| format!("Bearer {value}"));
    let reply = http_get("openverse", &url, bearer.as_deref().map(|value| ("Authorization", value)), 25)?;
    let value = parse_json("openverse", &reply)?;
    let total = u64_field(&value, "result_count");
    let page_count = u64_field(&value, "page_count").unwrap_or(0);
    let mut results = Vec::new();
    for item in value.get("results").and_then(Value::as_array).cloned().unwrap_or_default() {
        let id = str_field(&item, "id");
        let title = str_field(&item, "title");
        let creator = str_field(&item, "creator");
        let (license_name, license_url, license_note, attribution) = openverse_license(&item);
        let download = str_field(&item, "url");
        let thumbnail = [str_field(&item, "thumbnail"), str_field(&item, "waveform")].into_iter().find(|v| !v.is_empty()).unwrap_or_default();
        let filetype = str_field(&item, "filetype").to_lowercase();
        let source_url = str_field(&item, "foreign_landing_url");
        let item_kind = if endpoint == "audio" { "audio" } else { "image" };
        let mime = match filetype.as_str() {
            "mp3" => "audio/mpeg",
            "wav" => "audio/wav",
            "ogg" => "audio/ogg",
            "flac" => "audio/flac",
            "jpg" | "jpeg" => "image/jpeg",
            "png" => "image/png",
            "gif" => "image/gif",
            "webp" => "image/webp",
            "svg" => "image/svg+xml",
            _ if item_kind == "audio" => "audio/mpeg",
            _ => "image/jpeg",
        };
        let title = if title.is_empty() { format!("Openverse {item_kind} {id}") } else { title };
        let author = if creator.is_empty() { "Unknown".into() } else { creator.clone() };
        results.push(ExternalResult {
            result_id: id.clone(),
            provider: "openverse".into(),
            provider_name: "Openverse".into(),
            kind: item_kind.into(),
            title,
            author: author.clone(),
            license_name: license_name.clone(),
            license_url,
            source_url: source_url.clone(),
            license_note,
            attribution: if attribution.is_empty() { format!("{item_kind} by {author} via Openverse. Licence: {license_name}.") } else { attribution },
            thumbnail_url: thumbnail,
            download_url: download,
            width: u32_field(&item, "width"),
            height: u32_field(&item, "height"),
            duration_ms: if item_kind == "audio" { u64_field(&item, "duration") } else { None },
            bytes: u64_field(&item, "filesize"),
            mime: Some(mime.into()),
            description: format!("From {}. Provider: {}. Licence: {}.", str_field(&item, "source"), str_field(&item, "provider"), license_name),
        });
    }
    let has_next = page_count > 0 && (page as u64) < page_count;
    Ok((results, total, has_next))
}

fn search_wikimedia(query: &str, kind: &str, page: u32) -> Result<(Vec<ExternalResult>, Option<u64>, bool), String> {
    let filter = match kind {
        "audio" => "audio",
        "video" => "video",
        _ => "bitmap",
    };
    let offset = (page.saturating_sub(1)) * PAGE_SIZE;
    let url = format!(
        "https://commons.wikimedia.org/w/api.php?action=query&format=json&generator=search&gsrsearch={}&gsrnamespace=6&gsrlimit={PAGE_SIZE}&gsroffset={offset}&prop=imageinfo&iiprop=url%7Cextmetadata%7Csize%7Cmime&iiurlwidth=480",
        encode(&format!("{query} filetype:{filter}"))
    );
    let mut reply = http_get("wikimedia", &url, None, 20)?;
    let mut value = parse_json("wikimedia", &reply)?;
    if value.pointer("/error/code").is_some() && value.pointer("/error/code").and_then(Value::as_str) == Some("cirrussearch-too-busy-error") {
        std::thread::sleep(Duration::from_millis(650));
        reply = http_get("wikimedia", &url, None, 20)?;
        value = parse_json("wikimedia", &reply)?;
    }
    if let Some(code) = value.pointer("/error/code").and_then(Value::as_str) {
        if code == "cirrussearch-too-busy-error" {
            return Err("Wikimedia Commons search is busy right now. Next step: try again in a moment or use another provider.".into());
        }
        let info = value.pointer("/error/info").and_then(Value::as_str).unwrap_or(code);
        return Err(format!("Wikimedia Commons returned an error: {info}. Next step: try again or use another provider."));
    }
    let mut pages: Vec<Value> = value.get("query").and_then(|q| q.get("pages")).and_then(Value::as_object).map(|map| map.values().cloned().collect()).unwrap_or_default();
    pages.sort_by_key(|p| u64_field(p, "index").unwrap_or(u64::MAX));
    let continue_offset = value.pointer("/continue/gsroffset").and_then(Value::as_u64);
    let mut results = Vec::new();
    for page_value in pages {
        let title = str_field(&page_value, "title");
        let Some(info) = page_value.get("imageinfo").and_then(|v| v.as_array()).and_then(|a| a.first()) else { continue };
        let mime = str_field(info, "mime");
        let item_kind = if mime.starts_with("audio/") { "audio" } else if mime.starts_with("video/") { "video" } else if mime.starts_with("image/") { "image" } else { continue };
        if item_kind != kind {
            continue;
        }
        let download = str_field(info, "url");
        let thumb = str_field(info, "thumburl");
        let source_url = str_field(info, "descriptionurl");
        let metadata = info.get("extmetadata").cloned().unwrap_or(Value::Null);
        let meta = |key: &str| metadata.get(key).and_then(|entry| entry.get("value")).and_then(Value::as_str).unwrap_or("").to_string();
        let license_name_raw = strip_html(&meta("LicenseShortName"));
        let license_url = strip_html(&meta("LicenseUrl"));
        let author_raw = strip_html(&meta("Artist"));
        let author = if author_raw.is_empty() { strip_html(&meta("Credit")) } else { author_raw };
        let author = if author.is_empty() { "Unknown".into() } else { author };
        let attribution_required = strip_html(&meta("AttributionRequired"));
        let (license_name, license_note) = if license_name_raw.is_empty() {
            ("Unknown".into(), "Wikimedia Commons did not list a licence for this file. Treat it as unknown and check the file page before use.".into())
        } else {
            let note = format!("Wikimedia Commons lists licence {license_name_raw}. Attribution required: {}. Check the file page for the full terms.", if attribution_required.is_empty() { "not stated" } else { attribution_required.as_str() });
            (license_name_raw.clone(), note)
        };
        let clean_title = title.trim_start_matches("File:").to_string();
        let description = clean_text(&strip_html(&meta("ImageDescription"))).chars().take(300).collect::<String>();
        let width = u32_field(info, "width");
        let height = u32_field(info, "height");
        let duration_ms = info.get("duration").and_then(Value::as_f64).map(|sec| (sec.max(0.0) * 1000.0).round() as u64);
        results.push(ExternalResult {
            result_id: title.clone(),
            provider: "wikimedia".into(),
            provider_name: "Wikimedia Commons".into(),
            kind: item_kind.into(),
            title: if clean_title.is_empty() { "Wikimedia Commons file".into() } else { clean_title },
            author: author.clone(),
            license_name: license_name.clone(),
            license_url,
            source_url: source_url.clone(),
            license_note: license_note.clone(),
            attribution: format!("{title} by {author}, via Wikimedia Commons. Licence: {license_name}. Source: {source_url}"),
            thumbnail_url: if thumb.is_empty() { download.clone() } else { thumb },
            download_url: download,
            width,
            height,
            duration_ms,
            bytes: u64_field(info, "size"),
            mime: if mime.is_empty() { None } else { Some(mime) },
            description,
        });
    }
    let has_next = continue_offset.is_some();
    let total = value.pointer("/query/searchinfo/totalhits").and_then(Value::as_u64);
    Ok((results, total, has_next))
}

pub(crate) fn search(app: &AppHandle, provider: &str, query: &str, kind: &str, page: u32) -> Result<ExternalPage, String> {
    let provider = valid_provider(provider)?;
    let query = normalize_query(query)?;
    let kind = normalize_kind(&provider, kind)?;
    let page = page.clamp(1, 100);
    let key = assistant::app_secret_get(app, &key_name(&provider));
    if needs_key(&provider) && key.as_deref().map(str::trim).unwrap_or("").is_empty() {
        return Err(format!(
            "{} needs an API key. Next step: open Settings, add a free {} API key, then try again. Openverse and Wikimedia Commons work without a key. {}",
            provider_label(&provider),
            provider_label(&provider),
            limits(&provider)
        ));
    }
    let started = Instant::now();
    let (results, total, has_next) = match provider.as_str() {
        "pixabay" => search_pixabay(app, key.as_deref().unwrap_or(""), &query, &kind, page)?,
        "pexels" => search_pexels(key.as_deref().unwrap_or(""), &query, &kind, page)?,
        "giphy" => search_giphy(key.as_deref().unwrap_or(""), &query, page)?,
        "freesound" => search_freesound(key.as_deref().unwrap_or(""), &query, page)?,
        "openverse" => search_openverse(app, &query, &kind, page)?,
        "wikimedia" => search_wikimedia(&query, &kind, page)?,
        _ => return Err("Unknown outside media provider.".into()),
    };
    let counts = session_counts();
    let requests_this_session = counts.get(&provider).copied().unwrap_or(0);
    let total_requests = counts.values().sum();
    let _ = admin::audit(app, "external-media", "external search", &format!("{} search kind={} results={} page={}", provider_label(&provider), kind, results.len(), page));
    Ok(ExternalPage {
        provider: provider.clone(),
        provider_name: provider_label(&provider).to_string(),
        query,
        kind: kind.clone(),
        page,
        page_size: PAGE_SIZE,
        total,
        has_next,
        results,
        requests_this_session,
        total_requests,
        latency_ms: started.elapsed().as_millis() as u64,
        key_saved: key.is_some(),
        no_key_works: no_key_works(&provider),
        attribution_note: "Check each item's licence and author before you publish. XEN saves the provider's licence text with every downloaded file.".into(),
        giphy_attribution: provider == "giphy",
    })
}

#[tauri::command]
pub(crate) fn external_search(app: AppHandle, provider: String, query: String, kind: Option<String>, page: Option<u32>) -> Result<ExternalPage, String> {
    search(&app, &provider, &query, kind.as_deref().unwrap_or(""), page.unwrap_or(1))
}

fn safe_url(url: &str) -> Result<(), String> {
    let clean = url.trim();
    let lower = clean.to_lowercase();
    if !lower.starts_with("https://") {
        return Err("The download link is not a secure https link, so XEN did not download it.".into());
    }
    let host = lower.trim_start_matches("https://").split('/').next().unwrap_or("").split('@').next_back().unwrap_or("");
    let host = host.split(':').next().unwrap_or("");
    if host.is_empty() || host == "localhost" || host.ends_with(".local") || host == "::1"
        || host.starts_with("127.") || host.starts_with("10.") || host.starts_with("192.168.") || host.starts_with("169.254.")
    {
        return Err("The download link points to a local or private address, so XEN did not download it.".into());
    }
    Ok(())
}

fn extension_for(mime: &str, url: &str) -> String {
    let mime = mime.split(';').next().unwrap_or("").trim().to_lowercase();
    let from_mime = match mime.as_str() {
        "image/jpeg" | "image/jpg" => "jpg",
        "image/png" => "png",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "audio/mpeg" | "audio/mp3" => "mp3",
        "audio/wav" | "audio/x-wav" => "wav",
        "audio/ogg" => "ogg",
        "audio/flac" => "flac",
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        "video/quicktime" => "mov",
        _ => "",
    };
    if !from_mime.is_empty() {
        return from_mime.into();
    }
    let path = url.split('?').next().unwrap_or(url);
    let ext = Path::new(path).extension().and_then(|v| v.to_str()).unwrap_or("").to_lowercase();
    if matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "gif" | "webp" | "mp3" | "wav" | "ogg" | "flac" | "mp4" | "webm" | "mov") {
        if ext == "jpeg" { "jpg".into() } else { ext }
    } else {
        "bin".into()
    }
}

fn mime_for_extension(ext: &str) -> &'static str {
    match ext {
        "jpg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "flac" => "audio/flac",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        _ => "application/octet-stream",
    }
}

fn slug(text: &str, fallback: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
        if out.len() >= 44 { break; }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() { fallback.to_string() } else { trimmed }
}

fn asset_id_for(provider: &str, result_id: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(provider.as_bytes());
    hasher.update(b":");
    hasher.update(result_id.as_bytes());
    let digest = format!("{:x}", hasher.finalize());
    format!("ext-{provider}-{}", &digest[..16])
}

pub(crate) struct ImportedExternal {
    pub asset: asset_library::Asset,
    pub result: ExternalResult,
    pub created: bool,
    pub path: String,
}

pub(crate) fn download_result(app: &AppHandle, result: &ExternalResult) -> Result<ImportedExternal, String> {
    let provider = valid_provider(&result.provider)?;
    if result.provider != provider {
        return Err("The provider does not match the search result.".into());
    }
    let kind = normalize_kind(&provider, &result.kind)?;
    if result.title.trim().is_empty() || result.result_id.trim().is_empty() {
        return Err("The search result is missing its title or id, so XEN did not download it.".into());
    }
    if result.download_url.trim().is_empty() {
        return Err(format!("{} did not provide a download link for this result. Next step: pick another result.", provider_label(&provider)));
    }
    safe_url(&result.download_url)?;
    let asset_id = asset_id_for(&provider, &result.result_id);
    if let Some(existing) = asset_library::find_external_asset(app, &asset_id)? {
        let path = asset_library::asset_path(app, &existing)?.to_string_lossy().to_string();
        return Ok(ImportedExternal { asset: existing, result: result.clone(), created: false, path });
    }
    let label = provider_label(&provider);
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(180))
        .redirect(reqwest::redirect::Policy::limited(5))
        .build()
        .map_err(|_| "XEN could not prepare the download. Next step: try again.".to_string())?;
    count_request(&provider);
    let mut response = client
        .get(&result.download_url)
        .header("User-Agent", USER_AGENT)
        .header("Accept", "*/*")
        .send()
        .map_err(|_| format!("Could not download from {label}. Next step: check the internet connection and try again."))?;
    let status = response.status().as_u16();
    if status >= 400 {
        let retry_after = response.headers().get("retry-after").and_then(|v| v.to_str().ok()).map(|v| v.to_string());
        return Err(status_error(&provider, status, retry_after.as_deref()));
    }
    let content_type = response.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let content_length = response.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok());
    let limit: u64 = match kind.as_str() {
        "video" => 200 * 1024 * 1024,
        "audio" => 80 * 1024 * 1024,
        _ => 40 * 1024 * 1024,
    };
    if content_length.is_some_and(|size| size > limit) {
        return Err(format!("This file is larger than {} MB, so XEN did not download it. Next step: pick a smaller result.", limit / (1024 * 1024)));
    }
    let dir = asset_library::external_files_dir(app)?;
    fs::create_dir_all(&dir).map_err(|_| "XEN could not create the downloaded asset folder. Next step: check disk space and folder access.")?;
    let mime_hint = content_type.split(';').next().unwrap_or("").trim().to_lowercase();
    let ext = extension_for(if mime_hint.is_empty() { result.mime.as_deref().unwrap_or("") } else { &mime_hint }, &result.download_url);
    if ext == "bin" {
        return Err(format!("{label} returned a file type XEN does not recognise, so it was not added to the library."));
    }
    let file_name = format!("{asset_id}.{ext}");
    let temp = dir.join(format!(".{asset_id}.part"));
    let destination = dir.join(&file_name);
    let mut file = File::create(&temp).map_err(|_| "XEN could not save the download. Next step: check disk space and folder access.")?;
    let copied = {
        let mut limited = response.by_ref().take(limit + 1);
        std::io::copy(&mut limited, &mut file).map_err(|_| "The download stopped before it finished. Next step: try again.")?
    };
    let _ = file.flush();
    if copied > limit {
        let _ = fs::remove_file(&temp);
        return Err(format!("This file is larger than {} MB, so XEN stopped the download. Next step: pick a smaller result.", limit / (1024 * 1024)));
    }
    if copied == 0 {
        let _ = fs::remove_file(&temp);
        return Err(format!("{label} returned an empty file, so XEN did not add it to the library."));
    }
    let mut hasher = Sha256::new();
    {
        let mut read_file = File::open(&temp).map_err(|_| "XEN could not verify the download. Next step: try again.")?;
        let mut buffer = [0u8; 64 * 1024];
        loop {
            let read = read_file.read(&mut buffer).map_err(|_| "XEN could not verify the download. Next step: try again.")?;
            if read == 0 { break; }
            hasher.update(&buffer[..read]);
        }
    }
    let sha256 = format!("{:x}", hasher.finalize());
    if destination.exists() {
        let _ = fs::remove_file(&destination);
    }
    fs::rename(&temp, &destination).map_err(|_| "XEN could not finish saving the download. Next step: try again.")?;
    let mime = if mime_hint.starts_with("image/") || mime_hint.starts_with("audio/") || mime_hint.starts_with("video/") {
        mime_hint
    } else {
        mime_for_extension(&ext).to_string()
    };
    let path = destination.to_string_lossy().to_string();
    let mut description = if result.description.trim().is_empty() { format!("Downloaded from {}.", provider_label(&provider)) } else { result.description.clone() };
    if result.license_name.eq_ignore_ascii_case("unknown") {
        description.push_str(" Licence unknown.");
    }
    let asset = asset_library::Asset {
        id: asset_id.clone(),
        title: result.title.clone(),
        category: "external".into(),
        kind: kind.clone(),
        file: Some(format!("files/{file_name}")),
        mime: Some(mime),
        width: result.width,
        height: result.height,
        duration_ms: result.duration_ms,
        channels: None,
        bytes: copied,
        sha256,
        tags: vec![
            provider.clone(), provider_label(&provider).to_lowercase(), kind.clone(), "external".into(), "outside".into(),
            result.author.to_lowercase(), result.license_name.to_lowercase(),
        ],
        description,
        tool_target: None,
        license: result.license_name.clone(),
        source: format!("{} · {}", provider_label(&provider), if result.author.is_empty() { "Unknown author" } else { result.author.as_str() }),
        provider: provider.clone(),
        author: if result.author.is_empty() { "Unknown".into() } else { result.author.clone() },
        license_url: result.license_url.clone(),
        source_url: result.source_url.clone(),
        license_note: result.license_note.clone(),
        attribution: result.attribution.clone(),
        external: true,
        provider_id: result.result_id.clone(),
        fetched_at: now_ms(),
    };
    asset_library::save_external_asset(app, &asset)?;
    let _ = admin::audit(app, "external-media", "external download", &format!("Downloaded {} from {} ({})", asset.title, provider_label(&provider), asset.license));
    Ok(ImportedExternal { asset, result: result.clone(), created: true, path })
}

fn parse_inputs(inputs: &BTreeMap<String, String>) -> Result<(String, String, String, String, u32, usize), String> {
    let provider = valid_provider(inputs.get("provider").map(String::as_str).unwrap_or(""))?;
    let query = normalize_query(inputs.get("query").map(String::as_str).unwrap_or(""))?;
    let kind = normalize_kind(&provider, inputs.get("kind").map(String::as_str).unwrap_or(""))?;
    let role_raw = inputs.get("role").map(|v| v.trim().to_lowercase()).unwrap_or_else(|| "none".into());
    let role = match role_raw.as_str() {
        "" | "none" | "library" | "download" => "none",
        "music" | "sfx" | "overlay" | "logo" | "title_background" | "background" | "clip" | "project" => role_raw.as_str(),
        other => return Err(format!("Unknown role \"{other}\". Choose none, music, sfx, overlay, logo, title_background, background or clip.")),
    };
    let page = inputs.get("page").and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(1).clamp(1, 100);
    let index = inputs.get("resultIndex").or_else(|| inputs.get("result_index")).and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(1).clamp(1, 20);
    Ok((provider, query, kind, role.to_string(), page, index))
}

fn role_preview(role: &str, kind: &str, title: &str) -> Result<(String, String), String> {
    if role == "none" { return Ok((String::new(), String::new())); }
    let action = match role {
        "music" => "asset_send_music",
        "sfx" => "asset_send_sfx",
        "overlay" => "asset_send_overlay",
        "logo" => "asset_send_logo",
        "title_background" => "asset_send_title_background",
        "background" => "asset_send_background",
        "clip" => "asset_send_clip",
        "project" => "asset_add_to_project",
        other => return Err(format!("Unknown role \"{other}\".")),
    };
    let compatible = match action {
        "asset_send_music" | "asset_send_sfx" => kind == "audio",
        "asset_send_overlay" | "asset_send_logo" | "asset_send_title_background" => kind == "image",
        "asset_send_background" | "asset_send_clip" => kind == "video",
        "asset_add_to_project" => matches!(kind, "audio" | "image" | "video"),
        _ => false,
    };
    if !compatible {
        return Err(format!("Role {role} needs a {kind} asset, so XEN cannot apply it to this result. Next step: choose a compatible role or none."));
    }
    let text = match role {
        "music" => format!("Use {title} as music in Studio"),
        "sfx" => format!("Use {title} as SFX in Studio"),
        "overlay" => format!("Add {title} as an overlay in Studio"),
        "logo" => format!("Set {title} as the Studio logo"),
        "title_background" => format!("Use {title} as a title background in Studio"),
        "background" => format!("Insert {title} as the background clip in Studio"),
        "clip" => format!("Append {title} as a clip in Studio"),
        "project" => format!("Add {title} to the Studio project"),
        _ => String::new(),
    };
    Ok((action.to_string(), text))
}

pub(crate) fn import_from_inputs(app: &AppHandle, inputs: &BTreeMap<String, String>) -> Result<(ImportedExternal, String, String), String> {
    let (provider, query, kind, role, page, index) = parse_inputs(inputs)?;
    let page_data = search(app, &provider, &query, &kind, page)?;
    let Some(result) = page_data.results.get(index.saturating_sub(1)).cloned() else {
        let warning = if page_data.results.is_empty() {
            format!("No results from {} for \"{query}\". Next step: try different search words or another page.", provider_label(&provider))
        } else {
            format!("Only {} result(s) on this page from {}. Next step: use a smaller result number or another page.", page_data.results.len(), provider_label(&provider))
        };
        return Err(warning);
    };
    if result.download_url.trim().is_empty() {
        return Err(format!("{} returned a result without a download link. Next step: pick another result.", provider_label(&provider)));
    }
    let (role_action, role_text) = role_preview(&role, &result.kind, &result.title)?;
    let imported = download_result(app, &result)?;
    Ok((imported, role_action, role_text))
}

pub(crate) fn preview_import(app: &AppHandle, inputs: &BTreeMap<String, String>) -> Result<crate::studio_actions::ActionPreview, String> {
    let title = "Bring in outside media";
    let preview = |summary: String, inputs: Vec<String>, warning: String| crate::studio_actions::ActionPreview {
        preview_id: String::new(),
        action: EXTERNAL_IMPORT.into(),
        title: title.into(),
        summary,
        inputs,
        output_folder: "Asset Library · external".into(),
        outputs: Vec::new(),
        output_count: 1,
        files_note: "1 file. Downloads one result into the Asset Library with its licence and author.".into(),
        estimate: "Downloads 1 file. Existing library items are reused; nothing is overwritten.".into(),
        undoable: true,
        undo_note: "Undo removes the downloaded asset from the Asset Library and any Studio change this job made.".into(),
        warning,
        preview_url: None,
        project_state: crate::studio_actions::ProjectState::default(),
    };
    let (provider, query, kind, role, page, index) = match parse_inputs(inputs) {
        Ok(parsed) => parsed,
        Err(error) => return Ok(preview(format!("{title} cannot run yet: {error}"), Vec::new(), error)),
    };
    let page_data = match search(app, &provider, &query, &kind, page) {
        Ok(page_data) => page_data,
        Err(error) => return Ok(preview(format!("{title} cannot run yet: {error}"), vec![provider_label(&provider).to_string(), query], error)),
    };
    let Some(result) = page_data.results.get(index.saturating_sub(1)).cloned() else {
        let warning = if page_data.results.is_empty() {
            format!("No results from {} for \"{query}\". Next step: try different search words or another page.", provider_label(&provider))
        } else {
            format!("Only {} result(s) on this page from {}. Next step: use a smaller result number or another page.", page_data.results.len(), provider_label(&provider))
        };
        return Ok(preview(format!("{title} cannot run yet: {warning}"), vec![provider_label(&provider).to_string(), query], warning));
    };
    if result.download_url.trim().is_empty() {
        let warning = format!("{} returned a result without a download link. Next step: pick another result.", provider_label(&provider));
        return Ok(preview(format!("{title} cannot run yet: {warning}"), vec![provider_label(&provider).to_string(), query], warning));
    }
    let (role_action, role_text) = match role_preview(&role, &result.kind, &result.title) {
        Ok((action, text)) => (action, text),
        Err(error) => return Ok(preview(format!("{title} cannot run yet: {error}"), vec![provider_label(&provider).to_string(), result.title.clone()], error)),
    };
    let license_line = if result.license_name.eq_ignore_ascii_case("unknown") {
        "Licence: Unknown. This provider did not give a licence, so treat it as unknown, not free.".to_string()
    } else {
        format!("Licence: {}. {}", result.license_name, if result.license_url.is_empty() { String::new() } else { format!("Licence URL: {}.", result.license_url) })
    };
    let action_line = if role_action.is_empty() { String::new() } else { format!(" {}", role_text) };
    let summary = format!("Download {} ({}) by {} from {} into the Asset Library.{} {} Note: {}", result.title, result.kind, result.author, provider_label(&provider), action_line, license_line, result.license_note);
    let mut details = vec![
        format!("Provider: {}", provider_label(&provider)),
        format!("Search: {query}"),
        format!("Result: {}", result.title),
        format!("Author: {}", result.author),
        format!("Licence: {}", result.license_name),
    ];
    if !result.license_url.is_empty() { details.push(format!("Licence URL: {}", result.license_url)); }
    if !result.source_url.is_empty() { details.push(format!("Source page: {}", result.source_url)); }
    if let Some(width) = result.width { details.push(format!("Size: {} x {} px", width, result.height.unwrap_or(0))); }
    if let Some(bytes) = result.bytes { details.push(format!("File size: {} bytes", bytes)); }
    if let Some(ms) = result.duration_ms { details.push(format!("Length: {:.1} s", ms as f64 / 1000.0)); }
    if !role_action.is_empty() { details.push(format!("Studio role: {} ({role_action})", role)); }
    let mut out = preview(summary, details, String::new());
    out.outputs = vec![format!("{} · {}", result.title, result.download_url)];
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn providers_are_known_and_key_rules_match() {
        assert_eq!(valid_provider(" Pexels ").unwrap(), "pexels");
        assert!(valid_provider("shutterstock").is_err());
        assert!(needs_key("pixabay") && needs_key("pexels") && needs_key("giphy") && needs_key("freesound"));
        assert!(!needs_key("openverse") && !needs_key("wikimedia"));
        assert!(no_key_works("openverse") && no_key_works("wikimedia"));
        assert!(!no_key_works("freesound"));
        assert_eq!(PROVIDERS.len(), 6);
    }

    #[test]
    fn unsupported_kinds_give_plain_next_steps() {
        let audio = normalize_kind("pixabay", "audio").unwrap_err();
        assert!(audio.contains("not audio") && audio.contains("Freesound or Openverse"));
        assert!(normalize_kind("giphy", "video").unwrap_err().contains("GIF images only"));
        assert!(normalize_kind("freesound", "image").unwrap_err().contains("audio only"));
        assert_eq!(normalize_kind("openverse", "music").unwrap(), "audio");
        assert_eq!(normalize_kind("wikimedia", "clip").unwrap(), "video");
        assert_eq!(normalize_kind("giphy", "gif").unwrap(), "image");
    }

    #[test]
    fn licences_are_never_invented() {
        let none = serde_json::json!({"license": "", "license_url": ""});
        let (name, url, note, _) = openverse_license(&none);
        assert_eq!(name, "Unknown");
        assert!(url.is_empty());
        assert!(note.contains("unknown") && note.contains("Treat it as unknown"));
        let by = serde_json::json!({"license": "by-sa", "license_version": "4.0", "license_url": "https://creativecommons.org/licenses/by-sa/4.0/"});
        let (name, _, note, _) = openverse_license(&by);
        assert_eq!(name, "CC BY-SA 4.0");
        assert!(note.contains("creativecommons.org"));
        assert_eq!(license_from_url("https://creativecommons.org/publicdomain/zero/1.0/"), "CC0 1.0");
        assert_eq!(license_from_url(""), "Unknown");
        let giphy = serde_json::json!({"id": "abc", "title": "Test", "url": "https://giphy.com/gifs/abc", "user": {"display_name": "Jo"}, "images": {"original": {"url": "https://media.giphy.com/abc.gif", "width": "200", "height": "150"}, "fixed_height": {"url": "https://media.giphy.com/abc-200.gif"}}});
        let page = serde_json::json!({"data": [giphy], "pagination": {"total_count": 1}, "meta": {"status": 200}});
        assert!(page["data"][0]["title"] == "Test");
    }

    #[test]
    fn asset_ids_and_extensions_are_stable_and_safe() {
        let first = asset_id_for("openverse", "abc-123");
        let second = asset_id_for("openverse", "abc-123");
        assert_eq!(first, second);
        assert!(first.starts_with("ext-openverse-"));
        assert_ne!(first, asset_id_for("wikimedia", "abc-123"));
        assert_eq!(extension_for("audio/mpeg", "https://example.com/preview.mp3"), "mp3");
        assert_eq!(extension_for("", "https://example.com/photo.JPEG?x=1"), "jpg");
        assert_eq!(extension_for("application/octet-stream", "https://example.com/file.exe"), "bin");
        assert!(safe_url("https://cdn.example.com/a.jpg").is_ok());
        assert!(safe_url("http://cdn.example.com/a.jpg").is_err());
        assert!(safe_url("https://127.0.0.1/a.jpg").is_err());
        assert!(safe_url("https://localhost/a.jpg").is_err());
        assert!(normalize_query("  rain   drops ").unwrap() == "rain drops");
        assert!(normalize_query("   ").is_err());
    }

    #[test]
    fn preview_whitespace_and_slugs_are_plain() {
        assert_eq!(slug("Sunrise Over the Bay!", "fallback"), "sunrise-over-the-bay");
        assert_eq!(slug("!!!", "fallback"), "fallback");
        assert_eq!(strip_html("<b>Jane &amp; Co</b>"), "Jane & Co");
        assert_eq!(license_with_version("CC BY", "4.0"), "CC BY 4.0");
        assert_eq!(license_with_version("Unknown", "4.0"), "Unknown");
    }
}
