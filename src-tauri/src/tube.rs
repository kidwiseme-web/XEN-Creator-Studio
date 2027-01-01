//! Tube: search and browse YouTube with the free YouTube Data API v3,
//! play results in YouTube's own IFrame player, and send any link to the
//! normal download preview. No server of ours sits in the middle.

use crate::assistant::{self, AssistantView};
use crate::{admin, engine};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager, State};

const API_BASE: &str = "https://www.googleapis.com/youtube/v3";
const TUBE_KEY_NAME: &str = "tube-youtube-api-key";
const PAGE_SIZE: u32 = 12;
pub(crate) const SEARCH_DAILY_LIMIT: u32 = 100;
pub(crate) const GENERAL_DAILY_LIMIT: u32 = 10_000;
const REGION_CODE: &str = "US";
const MAX_QUERY_CHARS: usize = 200;
const QUOTA_FILE: &str = "quota.json";
const GOOGLE_CONSOLE_URL: &str = "https://console.cloud.google.com/apis/library/youtube.googleapis.com";

// ---------------------------------------------------------------------------
// Tabs: fixed YouTube category ids and honest search fallbacks.
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct TubeTab {
    id: &'static str,
    label: &'static str,
    kind: &'static str,
    category_id: Option<&'static str>,
    query: Option<&'static str>,
    duration: Option<&'static str>,
    note: &'static str,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TubeTabView {
    id: &'static str,
    label: &'static str,
    kind: &'static str,
    category_id: Option<&'static str>,
    query: Option<&'static str>,
    duration: Option<&'static str>,
    note: &'static str,
}

impl TubeTab {
    fn view(&self) -> TubeTabView {
        TubeTabView {
            id: self.id,
            label: self.label,
            kind: self.kind,
            category_id: self.category_id,
            query: self.query,
            duration: self.duration,
            note: self.note,
        }
    }
}

fn tabs() -> Vec<TubeTab> {
    vec![
        TubeTab {
            id: "music",
            label: "Music",
            kind: "popular",
            category_id: Some("10"),
            query: None,
            duration: None,
            note: "YouTube most popular in Music (videoCategoryId 10).",
        },
        TubeTab {
            id: "videos",
            label: "Videos",
            kind: "popular",
            category_id: Some("22"),
            query: None,
            duration: None,
            note: "YouTube most popular in People & Blogs (videoCategoryId 22).",
        },
        TubeTab {
            id: "gaming",
            label: "Gaming",
            kind: "popular",
            category_id: Some("20"),
            query: None,
            duration: None,
            note: "YouTube most popular in Gaming (videoCategoryId 20).",
        },
        TubeTab {
            id: "news",
            label: "News",
            kind: "popular",
            category_id: Some("25"),
            query: None,
            duration: None,
            note: "YouTube most popular in News & Politics (videoCategoryId 25).",
        },
        TubeTab {
            id: "sports",
            label: "Sports",
            kind: "popular",
            category_id: Some("17"),
            query: None,
            duration: None,
            note: "YouTube most popular in Sports (videoCategoryId 17).",
        },
        TubeTab {
            id: "podcasts",
            label: "Podcasts",
            kind: "search",
            category_id: None,
            query: Some("podcast"),
            duration: Some("long"),
            note: "Long videos from YouTube search for \"podcast\". YouTube has no most-popular podcast category, so this tab uses search.",
        },
        TubeTab {
            id: "learning",
            label: "Learning",
            kind: "popular",
            category_id: Some("27"),
            query: None,
            duration: None,
            note: "YouTube most popular in Education (videoCategoryId 27).",
        },
        TubeTab {
            id: "shorts",
            label: "Shorts",
            kind: "search",
            category_id: None,
            query: Some("#shorts"),
            duration: Some("short"),
            note: "Videos under 4 minutes from YouTube search for \"#shorts\". YouTube has no Shorts category in the Data API, so this tab uses search.",
        },
        TubeTab {
            id: "movies",
            label: "Movies",
            kind: "popular",
            category_id: Some("30"),
            query: None,
            duration: None,
            note: "YouTube most popular in Movies (videoCategoryId 30).",
        },
    ]
}

// ---------------------------------------------------------------------------
// Quota accounting with midnight Pacific reset (pure Rust, no chrono).
// ---------------------------------------------------------------------------

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct QuotaLedger {
    day: String,
    searches: u32,
    units: u32,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct QuotaView {
    day: String,
    search_used: u32,
    search_limit: u32,
    search_remaining: u32,
    units_used: u32,
    units_limit: u32,
    units_remaining: u32,
    resets_in_seconds: u64,
}

impl QuotaLedger {
    fn refresh(&mut self, now: u64) {
        let (day, _) = pacific_day(now);
        if self.day != day {
            self.day = day;
            self.searches = 0;
            self.units = 0;
        }
    }

    pub(crate) fn charge_search(&mut self, now: u64) -> Result<(), String> {
        self.refresh(now);
        if self.searches >= SEARCH_DAILY_LIMIT {
            return Err(quota_error());
        }
        self.searches += 1;
        Ok(())
    }

    pub(crate) fn charge_units(&mut self, now: u64, units: u32) -> Result<(), String> {
        self.refresh(now);
        if self.units.saturating_add(units) > GENERAL_DAILY_LIMIT {
            return Err(quota_error());
        }
        self.units += units;
        Ok(())
    }

    fn view(&self, now: u64) -> QuotaView {
        let (day, resets_in) = pacific_day(now);
        let searches = if self.day == day { self.searches } else { 0 };
        let units = if self.day == day { self.units } else { 0 };
        QuotaView {
            day,
            search_used: searches,
            search_limit: SEARCH_DAILY_LIMIT,
            search_remaining: SEARCH_DAILY_LIMIT.saturating_sub(searches),
            units_used: units,
            units_limit: GENERAL_DAILY_LIMIT,
            units_remaining: GENERAL_DAILY_LIMIT.saturating_sub(units),
            resets_in_seconds: resets_in,
        }
    }
}

fn quota_error() -> String {
    "Today's YouTube quota is used up. Next step: wait until midnight Pacific for the reset, or paste a video link below (pasting a link uses no key or quota).".into()
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (month as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (y + if m <= 2 { 1 } else { 0 }, m as u32, d as u32)
}

/// Day of week with Sunday = 0 for a count of days since 1970-01-01 (Thursday).
fn weekday_sunday0(days: i64) -> i64 {
    (days + 4).rem_euclid(7)
}

/// Days since epoch for the nth Sunday (1-based) of a month.
fn nth_sunday(year: i64, month: u32, n: i64) -> i64 {
    let first = days_from_civil(year, month, 1);
    let first_sunday = 1 + (7 - weekday_sunday0(first)) % 7;
    first + (first_sunday - 1) + (n - 1) * 7
}

/// US Pacific daylight time: second Sunday in March 10:00 UTC to first Sunday
/// in November 09:00 UTC.
fn pacific_is_dst(now: u64) -> bool {
    let days = (now / 86_400) as i64;
    let (year, _, _) = civil_from_days(days);
    let start = (nth_sunday(year, 3, 2) * 86_400 + 10 * 3600) as u64;
    let end = (nth_sunday(year, 11, 1) * 86_400 + 9 * 3600) as u64;
    now >= start && now < end
}

/// Returns (Pacific civil date YYYY-MM-DD, seconds until next midnight Pacific).
fn pacific_day(now: u64) -> (String, u64) {
    let offset: i64 = if pacific_is_dst(now) { -7 * 3600 } else { -8 * 3600 };
    let local = now as i64 + offset;
    let days = local.div_euclid(86_400);
    let into_day = local.rem_euclid(86_400) as u64;
    let (year, month, day) = civil_from_days(days);
    (
        format!("{year:04}-{month:02}-{day:02}"),
        86_400 - into_day,
    )
}

// ---------------------------------------------------------------------------
// Query building and API helpers.
// ---------------------------------------------------------------------------

fn search_params(
    query: &str,
    duration: Option<&str>,
    page_token: Option<&str>,
) -> Vec<(&'static str, String)> {
    let mut params: Vec<(&'static str, String)> = vec![
        ("part", "snippet".into()),
        ("type", "video".into()),
        ("maxResults", PAGE_SIZE.to_string()),
        ("q", query.trim().to_string()),
        ("regionCode", REGION_CODE.into()),
        ("hl", "en".into()),
    ];
    if let Some(duration) = duration {
        params.push(("videoDuration", duration.to_string()));
    }
    if let Some(token) = page_token.filter(|t| !t.is_empty()) {
        params.push(("pageToken", token.to_string()));
    }
    params
}

fn details_params(ids: &[String]) -> Vec<(&'static str, String)> {
    vec![
        ("part", "snippet,contentDetails,statistics,status".into()),
        ("id", ids.join(",")),
    ]
}

fn popular_params(category_id: &str, page_token: Option<&str>) -> Vec<(&'static str, String)> {
    let mut params: Vec<(&'static str, String)> = vec![
        ("part", "snippet,contentDetails,statistics,status".into()),
        ("chart", "mostPopular".into()),
        ("maxResults", PAGE_SIZE.to_string()),
        ("regionCode", REGION_CODE.into()),
        ("hl", "en".into()),
        ("videoCategoryId", category_id.to_string()),
    ];
    if let Some(token) = page_token.filter(|t| !t.is_empty()) {
        params.push(("pageToken", token.to_string()));
    }
    params
}

fn normalize_query(query: &str) -> Result<String, String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Err("Type something in the search box first. Next step: enter a word or phrase, then press Search.".into());
    }
    if trimmed.chars().count() > MAX_QUERY_CHARS {
        return Err(format!(
            "That search is too long (the limit is {MAX_QUERY_CHARS} characters). Next step: shorten it, then press Search."
        ));
    }
    Ok(trimmed.to_string())
}

fn require_key(key: Option<&str>) -> Result<String, String> {
    match key.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => Ok(value.to_string()),
        None => Err("Add a YouTube Data API key in Settings to search or browse categories. Next step: open Settings, paste a free YouTube Data API v3 key, then try again. You can still paste a video link below with no key.".into()),
    }
}

fn validate_key(raw: &str) -> Result<String, String> {
    let key = raw.trim();
    if key.is_empty() {
        return Err("Enter a YouTube Data API key first. Next step: copy the key from Google Cloud and paste it into the box.".into());
    }
    if key.len() > 256 || key.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("That does not look like a YouTube Data API key. Next step: copy the whole key from Google Cloud and paste it again.".into());
    }
    Ok(key.to_string())
}

fn redact_key(text: &str, key: &str) -> String {
    if key.len() >= 4 && !text.is_empty() {
        text.replace(key, "[hidden]")
    } else {
        text.to_string()
    }
}

fn network_error() -> String {
    "XEN could not reach YouTube. Next step: check your internet connection, then try again, or paste a video link below.".into()
}

fn api_error_message(status: u16, body: &str, key: &str) -> String {
    let parsed: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let error = &parsed["error"];
    let reason = error["errors"]
        .as_array()
        .and_then(|items| items.first())
        .and_then(|item| item["reason"].as_str())
        .unwrap_or("");
    let message = error["message"].as_str().unwrap_or("");
    let lower = message.to_ascii_lowercase();
    match reason {
        "quotaExceeded" | "dailyLimitExceeded" | "rateLimitExceeded" | "searchQueriesExceeded" => {
            return quota_error();
        }
        "keyInvalid" | "keyExpired" | "apiKeyInvalid" => {
            return "YouTube rejected the API key. Next step: open Settings and replace the YouTube Data API key, then try again.".into();
        }
        "accessNotConfigured" | "ipRefererBlocked" | "forbidden" => {
            return "YouTube refused this request. Next step: in Google Cloud, check that YouTube Data API v3 is enabled for this key, then try again.".into();
        }
        "videoChartNotFound" => {
            return "YouTube does not offer that most-popular chart right now. Next step: try another tab or use search.".into();
        }
        "videoNotFound" => {
            return "YouTube could not find that video. Next step: check the link or try another result.".into();
        }
        _ => {}
    }
    if status == 429 {
        return quota_error();
    }
    if lower.contains("api key not valid") || lower.contains("api key expired") {
        return "YouTube rejected the API key. Next step: open Settings and replace the YouTube Data API key, then try again.".into();
    }
    if status == 404 {
        return "YouTube could not find that video. Next step: check the link or try another result.".into();
    }
    let safe_message: String = redact_key(message, key)
        .trim()
        .chars()
        .take(160)
        .collect();
    if safe_message.is_empty() {
        format!("YouTube returned an error (HTTP {status}). Next step: try again in a moment, or paste a video link below.")
    } else {
        format!("YouTube returned an error (HTTP {status}): {safe_message}. Next step: try again in a moment, or paste a video link below.")
    }
}

fn api_get(
    client: &Client,
    endpoint: &str,
    params: &[(&'static str, String)],
    key: &str,
) -> Result<(Value, u64), String> {
    let started = Instant::now();
    let mut url = url::Url::parse(&format!("{API_BASE}/{endpoint}"))
        .map_err(|_| "XEN could not prepare the YouTube request. Next step: try again.".to_string())?;
    {
        let mut pairs = url.query_pairs_mut();
        for (name, value) in params {
            pairs.append_pair(name, value);
        }
        pairs.append_pair("key", key);
    }
    let response = client
        .get(url)
        .header(reqwest::header::ACCEPT, "application/json")
        .send()
        .map_err(|_| network_error())?;
    let status = response.status().as_u16();
    let bytes = response.bytes().map_err(|_| network_error())?;
    let elapsed = started.elapsed().as_millis() as u64;
    if bytes.len() > 4 * 1024 * 1024 {
        return Err("YouTube sent an answer that is too large for XEN to read. Next step: try again, or paste a video link below.".into());
    }
    let text = String::from_utf8_lossy(&bytes);
    if status != 200 {
        return Err(api_error_message(status, &text, key));
    }
    let value: Value = serde_json::from_str(&text)
        .map_err(|_| "YouTube returned an unexpected answer. Next step: try again in a moment.".to_string())?;
    Ok((value, elapsed))
}

fn client() -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|_| "XEN could not prepare the YouTube request. Next step: try again.".to_string())
}

// ---------------------------------------------------------------------------
// Video parsing, embeddability and duration helpers.
// ---------------------------------------------------------------------------

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TubeVideo {
    id: String,
    title: String,
    channel: String,
    views: Option<u64>,
    published_at: String,
    duration_seconds: u32,
    thumbnail: String,
    url: String,
    embeddable: bool,
    watch_disabled_reason: Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TubeQuotaUsed {
    search_calls: u32,
    units: u32,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TubePage {
    videos: Vec<TubeVideo>,
    next_page_token: Option<String>,
    prev_page_token: Option<String>,
    mode: String,
    query: Option<String>,
    tab: Option<String>,
    note: String,
    quota: QuotaView,
    latency_ms: u64,
    search_latency_ms: Option<u64>,
    details_latency_ms: Option<u64>,
    quota_used: TubeQuotaUsed,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TubeLink {
    url: String,
    video_id: Option<String>,
    title: String,
    thumbnail: Option<String>,
    duration: Option<f64>,
    platform: String,
    can_watch: bool,
    note: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TubeView {
    key_saved: bool,
    tabs: Vec<TubeTabView>,
    quota: QuotaView,
    console_url: &'static str,
    ytdlp_available: bool,
    ytdlp_version: String,
    ytdlp_status: String,
}

fn parse_iso_duration(raw: &str) -> u32 {
    let Some(rest) = raw.strip_prefix('P') else { return 0 };
    let mut seconds: u64 = 0;
    let mut number: u64 = 0;
    let mut in_time = false;
    for ch in rest.chars() {
        match ch {
            'T' => {
                in_time = true;
                number = 0;
            }
            '0'..='9' => {
                number = number.saturating_mul(10).saturating_add(ch as u64 - '0' as u64);
            }
            'D' => {
                seconds = seconds.saturating_add(number.saturating_mul(86_400));
                number = 0;
            }
            'H' if in_time => {
                seconds = seconds.saturating_add(number.saturating_mul(3600));
                number = 0;
            }
            'M' if in_time => {
                seconds = seconds.saturating_add(number.saturating_mul(60));
                number = 0;
            }
            'S' if in_time => {
                seconds = seconds.saturating_add(number);
                number = 0;
            }
            _ => return 0,
        }
    }
    u32::try_from(seconds).unwrap_or(u32::MAX)
}

/// Decide whether the built-in YouTube player may offer playback.
/// A video that cannot be embedded is still shown and can still be downloaded.
fn watch_state(
    details_present: bool,
    embeddable: Option<bool>,
    privacy: Option<&str>,
) -> (bool, Option<String>) {
    if !details_present {
        return (
            false,
            Some("YouTube did not return video details, so watching is disabled. You can still send it to download.".into()),
        );
    }
    if let Some(privacy) = privacy {
        if privacy != "public" {
            let reason = if privacy == "private" {
                "This video is private, so it cannot play inside XEN. You can still send it to download."
            } else {
                "This video is not public, so it cannot play inside XEN. You can still send it to download."
            };
            return (false, Some(reason.into()));
        }
    }
    match embeddable {
        Some(true) => (true, None),
        Some(false) => (
            false,
            Some("The video owner does not allow playback on other sites. You can still send it to download.".into()),
        ),
        None => (
            false,
            Some("YouTube did not say whether this video can play inside XEN, so watching is disabled. You can still send it to download.".into()),
        ),
    }
}

fn thumbnail_url(snippet: &Value, video_id: &str) -> String {
    for size in ["high", "medium", "default", "standard"] {
        if let Some(url) = snippet["thumbnails"][size]["url"].as_str() {
            if !url.is_empty() {
                return url.to_string();
            }
        }
    }
    format!("https://i.ytimg.com/vi/{video_id}/hqdefault.jpg")
}

fn video_from_item(
    item: &Value,
    fallback_snippet: Option<&Value>,
    status_present: bool,
) -> Option<TubeVideo> {
    let id = item["id"].as_str()?.to_string();
    if id.is_empty() {
        return None;
    }
    let snippet = if item["snippet"].is_object() {
        &item["snippet"]
    } else {
        fallback_snippet?
    };
    let title = snippet["title"].as_str().unwrap_or("Untitled video").to_string();
    let channel = snippet["channelTitle"].as_str().unwrap_or("Unknown channel").to_string();
    let published_at = snippet["publishedAt"].as_str().unwrap_or("").to_string();
    let views = item["statistics"]["viewCount"]
        .as_str()
        .and_then(|raw| raw.parse::<u64>().ok());
    let duration_seconds = item["contentDetails"]["duration"]
        .as_str()
        .map(parse_iso_duration)
        .unwrap_or(0);
    let status = &item["status"];
    let embeddable_raw = status["embeddable"].as_bool();
    let privacy = status["privacyStatus"].as_str();
    let (embeddable, watch_disabled_reason) =
        watch_state(status_present, embeddable_raw, privacy);
    Some(TubeVideo {
        url: format!("https://www.youtube.com/watch?v={id}"),
        thumbnail: thumbnail_url(snippet, &id),
        id,
        title,
        channel,
        views,
        published_at,
        duration_seconds,
        embeddable,
        watch_disabled_reason,
    })
}

fn search_video_ids(value: &Value) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    if let Some(items) = value["items"].as_array() {
        for item in items {
            if let Some(id) = item["id"]["videoId"].as_str() {
                if !id.is_empty() && !ids.iter().any(|seen| seen == id) {
                    ids.push(id.to_string());
                }
            }
        }
    }
    ids
}

fn merge_search_results(search: &Value, details: &Value) -> Vec<TubeVideo> {
    let mut detail_map: Vec<(String, &Value)> = Vec::new();
    if let Some(items) = details["items"].as_array() {
        for item in items {
            if let Some(id) = item["id"].as_str() {
                detail_map.push((id.to_string(), item));
            }
        }
    }
    let mut videos = Vec::new();
    if let Some(items) = search["items"].as_array() {
        for item in items {
            let Some(id) = item["id"]["videoId"].as_str() else { continue };
            if id.is_empty() || videos.iter().any(|video: &TubeVideo| video.id == id) {
                continue;
            }
            let found = detail_map
                .iter()
                .find(|(detail_id, _)| detail_id == id)
                .map(|(_, detail)| *detail);
            let snippet = &item["snippet"];
            let video = match found {
                Some(detail) => video_from_item(detail, Some(snippet), detail["status"].is_object()),
                None => video_from_item(
                    &serde_json::json!({
                        "id": id,
                        "snippet": snippet,
                    }),
                    Some(snippet),
                    false,
                ),
            };
            if let Some(video) = video {
                videos.push(video);
            }
        }
    }
    videos
}

fn chart_videos(value: &Value) -> Vec<TubeVideo> {
    let mut videos = Vec::new();
    if let Some(items) = value["items"].as_array() {
        for item in items {
            if let Some(video) = video_from_item(item, None, item["status"].is_object()) {
                if !videos.iter().any(|seen: &TubeVideo| seen.id == video.id) {
                    videos.push(video);
                }
            }
        }
    }
    videos
}

fn token_from(value: &Value, name: &str) -> Option<String> {
    value[name]
        .as_str()
        .filter(|token| !token.is_empty())
        .map(str::to_string)
}

// ---------------------------------------------------------------------------
// Ledger storage and API pages.
// ---------------------------------------------------------------------------

fn tube_root(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_local_data_dir()
        .map(|path| path.join("tube-v1"))
        .map_err(|_| "XEN could not find its local data folder. Next step: restart XEN.".into())
}

fn load_ledger(root: &Path, now: u64) -> QuotaLedger {
    let mut ledger = fs::read(root.join(QUOTA_FILE))
        .ok()
        .filter(|bytes| bytes.len() <= 65_536)
        .and_then(|bytes| serde_json::from_slice::<QuotaLedger>(&bytes).ok())
        .unwrap_or_default();
    ledger.refresh(now);
    ledger
}

fn save_ledger(root: &Path, ledger: &QuotaLedger) -> Result<(), String> {
    fs::create_dir_all(root)
        .map_err(|_| "XEN could not save the Tube quota count. Next step: check that the local app folder is writable, then try again.".to_string())?;
    let bytes = serde_json::to_vec_pretty(ledger)
        .map_err(|_| "XEN could not save the Tube quota count. Next step: try again.".to_string())?;
    fs::write(root.join(QUOTA_FILE), bytes)
        .map_err(|_| "XEN could not save the Tube quota count. Next step: check that the local app folder is writable, then try again.".to_string())
}

fn build_tube_view(key: Option<&str>, ledger: &QuotaLedger, now: u64, ytdlp: Option<&crate::tooling::ToolView>) -> TubeView {
    let (ytdlp_available, ytdlp_version, ytdlp_status) = match ytdlp {
        Some(tool) if tool.found => (
            true,
            tool.version.clone(),
            format!(
                "URL import is available with yt-dlp {}. Path: {} ({}).",
                tool.version, tool.path, tool.source
            ),
        ),
        Some(tool) => (
            false,
            String::new(),
            format!("URL import is not available. {} {}", tool.status, tool.fix),
        ),
        None => (false, String::new(), "URL import availability was not checked.".into()),
    };
    TubeView {
        key_saved: key.is_some_and(|value| !value.trim().is_empty()),
        tabs: tabs().iter().map(TubeTab::view).collect(),
        quota: ledger.view(now),
        console_url: GOOGLE_CONSOLE_URL,
        ytdlp_available,
        ytdlp_version,
        ytdlp_status,
    }
}

#[allow(clippy::too_many_arguments)]
fn run_search(
    root: &Path,
    key: &str,
    query: &str,
    duration: Option<&str>,
    page_token: Option<&str>,
    note: String,
    mode: &str,
    tab: Option<String>,
    now: u64,
) -> Result<TubePage, String> {
    let query = normalize_query(query)?;
    let key = require_key(Some(key))?;
    let client = client()?;

    let mut ledger = load_ledger(root, now);
    ledger.charge_search(now)?;
    save_ledger(root, &ledger)?;

    let params = search_params(&query, duration, page_token);
    let (search_value, search_ms) = api_get(&client, "search", &params, &key)?;
    let ids = search_video_ids(&search_value);

    let mut details_value = Value::Null;
    let mut units_used = 0u32;
    let mut details_ms = 0u64;
    if !ids.is_empty() {
        let mut ledger = load_ledger(root, now);
        ledger.charge_units(now, 1)?;
        save_ledger(root, &ledger)?;
        let params = details_params(&ids);
        let (value, ms) = api_get(&client, "videos", &params, &key)?;
        details_value = value;
        details_ms = ms;
        units_used = 1;
    }

    let videos = merge_search_results(&search_value, &details_value);
    let ledger = load_ledger(root, now);
    Ok(TubePage {
        videos,
        next_page_token: token_from(&search_value, "nextPageToken"),
        prev_page_token: token_from(&search_value, "prevPageToken"),
        mode: mode.to_string(),
        query: Some(query),
        tab,
        note,
        quota: ledger.view(now),
        latency_ms: search_ms + details_ms,
        search_latency_ms: Some(search_ms),
        details_latency_ms: if units_used > 0 { Some(details_ms) } else { None },
        quota_used: TubeQuotaUsed {
            search_calls: 1,
            units: units_used,
        },
    })
}

fn run_category(
    root: &Path,
    key: &str,
    tab_id: &str,
    page_token: Option<&str>,
    now: u64,
) -> Result<TubePage, String> {
    let key = require_key(Some(key))?;
    let tab = tabs()
        .into_iter()
        .find(|tab| tab.id == tab_id)
        .ok_or_else(|| "Unknown Tube tab. Next step: pick one of the category tabs above.".to_string())?;
    if tab.kind == "search" {
        return run_search(
            root,
            &key,
            tab.query.unwrap_or(""),
            tab.duration,
            page_token,
            tab.note.to_string(),
            "search-tab",
            Some(tab.id.to_string()),
            now,
        );
    }
    let category_id = tab
        .category_id
        .ok_or_else(|| "That Tube tab has no category. Next step: try another tab.".to_string())?;
    let client = client()?;
    let mut ledger = load_ledger(root, now);
    ledger.charge_units(now, 1)?;
    save_ledger(root, &ledger)?;
    let params = popular_params(category_id, page_token);
    let (value, ms) = api_get(&client, "videos", &params, &key)?;
    let videos = chart_videos(&value);
    let ledger = load_ledger(root, now);
    Ok(TubePage {
        videos,
        next_page_token: token_from(&value, "nextPageToken"),
        prev_page_token: token_from(&value, "prevPageToken"),
        mode: "popular".into(),
        query: None,
        tab: Some(tab.id.to_string()),
        note: tab.note.to_string(),
        quota: ledger.view(now),
        latency_ms: ms,
        search_latency_ms: None,
        details_latency_ms: None,
        quota_used: TubeQuotaUsed {
            search_calls: 0,
            units: 1,
        },
    })
}

// ---------------------------------------------------------------------------
// Pasted link helpers and link resolution.
// ---------------------------------------------------------------------------

fn parse_video_id(url: &str) -> Option<String> {
    let trimmed = url.trim();
    let parsed = url::Url::parse(trimmed).ok()?;
    let scheme = parsed.scheme();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let host = parsed.host_str()?.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let valid_id = |value: &str| -> Option<String> {
        if value.len() == 11
            && value
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            Some(value.to_string())
        } else {
            None
        }
    };
    match host {
        "youtu.be" => {
            let id = parsed.path().trim_matches('/').split('/').next()?;
            return valid_id(id);
        }
        "youtube.com" | "youtube-nocookie.com" | "m.youtube.com" | "music.youtube.com" => {}
        _ => return None,
    }
    let segments: Vec<&str> = parsed.path().split('/').filter(|part| !part.is_empty()).collect();
    match segments.first().copied() {
        Some("watch") => parsed
            .query_pairs()
            .find(|(name, _)| name == "v")
            .and_then(|(_, value)| valid_id(&value)),
        Some("shorts") | Some("embed") | Some("live") | Some("v") => {
            segments.get(1).and_then(|value| valid_id(value))
        }
        _ => None,
    }
}

fn link_error_plain(raw: &str) -> String {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("private video") || lower.contains("this video is private") {
        return "This video is private, so it cannot be played or downloaded. Next step: check that you have the right link, or try another public video.".into();
    }
    if lower.contains("age") && (lower.contains("confirm") || lower.contains("restricted") || lower.contains("sign in")) {
        return "This video is age-restricted, so YouTube will not resolve it here without a signed-in account. Next step: try another video, or add a cookies file in Settings for download.".into();
    }
    if lower.contains("network") || lower.contains("timed out") || lower.contains("timeout") || lower.contains("connection") || lower.contains("unreachable") || lower.contains("resolve host") {
        return "XEN could not reach YouTube to resolve this link. Next step: check your internet connection, then try again.".into();
    }
    let trimmed = raw.trim();
    if trimmed.to_ascii_lowercase().contains("next step") {
        trimmed.to_string()
    } else {
        format!("XEN could not resolve that link: {trimmed}. Next step: check the link and your internet connection, then try again.")
    }
}

fn resolve_link_impl(url: &str, cookies: Option<PathBuf>) -> Result<TubeLink, String> {
    let url = url.trim();
    if url.is_empty() {
        return Err("Paste a link first. Next step: copy a YouTube video address, paste it in the box, then press Resolve link.".into());
    }
    engine::validate_url(url)?;
    let video_id = parse_video_id(url);
    let tools = engine::Tools::detect()?.with_cookies(cookies);
    let cancel = AtomicBool::new(false);
    let media = engine::analyze(&tools, url, &cancel).map_err(|error| link_error_plain(&error))?;
    let note = if video_id.is_some() {
        "Playback uses the YouTube player. Nothing is downloaded by watching this video.".to_string()
    } else {
        "This link is not a YouTube video link, so the YouTube player cannot play it. You can still send it to download.".to_string()
    };
    let thumbnail = media.thumbnail.clone().or_else(|| {
        video_id
            .as_ref()
            .map(|id| format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg"))
    });
    Ok(TubeLink {
        url: url.to_string(),
        video_id: video_id.clone(),
        title: media.title,
        thumbnail,
        duration: media.duration,
        platform: media.platform,
        can_watch: video_id.is_some(),
        note,
    })
}

// ---------------------------------------------------------------------------
// Tauri commands.
// ---------------------------------------------------------------------------

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn join_error() -> String {
    "Tube stopped while waiting for YouTube. Next step: try again.".into()
}

#[tauri::command]
pub(crate) fn tube_view(app: AppHandle) -> Result<TubeView, String> {
    let root = tube_root(&app)?;
    let now = now_secs();
    let ledger = load_ledger(&root, now);
    let key = assistant::app_secret_get(&app, TUBE_KEY_NAME);
    let snapshot = crate::tooling::refresh(&app).ok();
    let ytdlp = snapshot.as_ref().and_then(|snapshot| snapshot.tool("yt-dlp"));
    Ok(build_tube_view(key.as_deref(), &ledger, now, ytdlp))
}

#[tauri::command]
pub(crate) fn tube_save_key(app: AppHandle, key: String) -> Result<TubeView, String> {
    let key = validate_key(&key)?;
    assistant::app_secret_set(&app, TUBE_KEY_NAME, Some(&key))?;
    admin::audit(
        &app,
        "Tube",
        "tube key saved",
        "YouTube Data API key saved in Windows DPAPI storage (hidden).",
    );
    tube_view(app)
}

#[tauri::command]
pub(crate) fn tube_clear_key(app: AppHandle) -> Result<TubeView, String> {
    assistant::app_secret_set(&app, TUBE_KEY_NAME, None)?;
    admin::audit(
        &app,
        "Tube",
        "tube key removed",
        "YouTube Data API key removed from Windows DPAPI storage.",
    );
    tube_view(app)
}

#[tauri::command]
pub(crate) async fn tube_search(
    app: AppHandle,
    query: String,
    page_token: Option<String>,
) -> Result<TubePage, String> {
    let key = assistant::app_secret_get(&app, TUBE_KEY_NAME);
    let root = tube_root(&app)?;
    let query_label: String = query.trim().chars().take(80).collect();
    let page = tauri::async_runtime::spawn_blocking(move || {
        let key = require_key(key.as_deref())?;
        let now = now_secs();
        run_search(
            &root,
            &key,
            &query,
            None,
            page_token.as_deref(),
            "Videos from YouTube search.".into(),
            "search",
            None,
            now,
        )
    })
    .await
    .map_err(|error| format!("{}{error}", join_error()))??;
    admin::audit(
        &app,
        "Tube",
        "tube search",
        &format!(
            "Search \"{}\": {} results, {} ms, 1 search call + {} quota unit(s).",
            query_label,
            page.videos.len(),
            page.latency_ms,
            page.quota_used.units
        ),
    );
    Ok(page)
}

#[tauri::command]
pub(crate) async fn tube_category(
    app: AppHandle,
    tab_id: String,
    page_token: Option<String>,
) -> Result<TubePage, String> {
    let key = assistant::app_secret_get(&app, TUBE_KEY_NAME);
    let root = tube_root(&app)?;
    let tab_label = tabs()
        .into_iter()
        .find(|tab| tab.id == tab_id)
        .map(|tab| tab.label)
        .unwrap_or("Unknown");
    let page = tauri::async_runtime::spawn_blocking(move || {
        let key = require_key(key.as_deref())?;
        let now = now_secs();
        run_category(&root, &key, &tab_id, page_token.as_deref(), now)
    })
    .await
    .map_err(|error| format!("{}{error}", join_error()))??;
    admin::audit(
        &app,
        "Tube",
        "tube category",
        &format!(
            "Category {tab_label}: {} results, {} ms, {} search call(s) + {} quota unit(s).",
            page.videos.len(),
            page.latency_ms,
            page.quota_used.search_calls,
            page.quota_used.units
        ),
    );
    Ok(page)
}

#[tauri::command]
pub(crate) async fn tube_resolve_link(
    app: AppHandle,
    url: String,
    state: State<'_, crate::AppState>,
) -> Result<TubeLink, String> {
    let cookies = state.cookies();
    let link = tauri::async_runtime::spawn_blocking(move || resolve_link_impl(&url, cookies))
        .await
        .map_err(|error| format!("{}{error}", join_error()))??;
    admin::audit(
        &app,
        "Tube",
        "tube link resolved",
        &format!(
            "Pasted link resolved: \"{}\" ({}).",
            link.title.chars().take(100).collect::<String>(),
            link.platform
        ),
    );
    Ok(link)
}

#[tauri::command]
pub(crate) fn tube_send_to_download(
    app: AppHandle,
    url: String,
    title: Option<String>,
) -> Result<AssistantView, String> {
    let view = assistant::preview_tube_download(&app, &url, title.as_deref())?;
    admin::audit(
        &app,
        "Tube",
        "tube download preview",
        &format!(
            "Tube sent a link to the normal download preview: {}.",
            url.chars().take(160).collect::<String>()
        ),
    );
    Ok(view)
}

// ---------------------------------------------------------------------------
// Tests: query building, quota accounting, tab mapping, embeddability, no-key.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn tab_mapping_has_all_nine_categories_in_order() {
        let labels: Vec<&str> = tabs().iter().map(|tab| tab.label).collect();
        assert_eq!(
            labels,
            vec!["Music", "Videos", "Gaming", "News", "Sports", "Podcasts", "Learning", "Shorts", "Movies"]
        );
        let music = tabs().into_iter().find(|tab| tab.id == "music").unwrap();
        assert_eq!(music.kind, "popular");
        assert_eq!(music.category_id, Some("10"));
        let movies = tabs().into_iter().find(|tab| tab.id == "movies").unwrap();
        assert_eq!(movies.kind, "popular");
        assert_eq!(movies.category_id, Some("30"));
        let learning = tabs().into_iter().find(|tab| tab.id == "learning").unwrap();
        assert_eq!(learning.category_id, Some("27"));
        let shorts = tabs().into_iter().find(|tab| tab.id == "shorts").unwrap();
        assert_eq!(shorts.kind, "search");
        assert_eq!(shorts.query, Some("#shorts"));
        assert_eq!(shorts.duration, Some("short"));
        let podcasts = tabs().into_iter().find(|tab| tab.id == "podcasts").unwrap();
        assert_eq!(podcasts.kind, "search");
        assert_eq!(podcasts.query, Some("podcast"));
        assert_eq!(podcasts.duration, Some("long"));
    }

    #[test]
    fn search_query_building_is_trimmed_and_includes_paging_and_duration() {
        let params = search_params("  lofi beats ", Some("short"), Some("NEXT_PAGE"));
        let get = |name: &str| {
            params
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.as_str())
        };
        assert_eq!(get("part"), Some("snippet"));
        assert_eq!(get("type"), Some("video"));
        assert_eq!(get("q"), Some("lofi beats"));
        assert_eq!(get("maxResults"), Some("12"));
        assert_eq!(get("regionCode"), Some("US"));
        assert_eq!(get("hl"), Some("en"));
        assert_eq!(get("videoDuration"), Some("short"));
        assert_eq!(get("pageToken"), Some("NEXT_PAGE"));
        assert!(params.iter().all(|(key, _)| *key != "key"));
        let plain = search_params("jazz", None, None);
        assert!(plain.iter().all(|(key, _)| *key != "videoDuration"));
        assert!(plain.iter().all(|(key, _)| *key != "pageToken"));
    }

    #[test]
    fn popular_query_building_uses_chart_and_category() {
        let params = popular_params("10", Some("TOKEN2"));
        let get = |name: &str| {
            params
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.as_str())
        };
        assert_eq!(get("chart"), Some("mostPopular"));
        assert_eq!(get("videoCategoryId"), Some("10"));
        assert_eq!(get("maxResults"), Some("12"));
        assert_eq!(get("regionCode"), Some("US"));
        assert_eq!(get("pageToken"), Some("TOKEN2"));
        let part = get("part").unwrap();
        assert!(part.contains("snippet"));
        assert!(part.contains("statistics"));
        assert!(part.contains("contentDetails"));
        assert!(part.contains("status"));
        let no_token = popular_params("20", None);
        assert!(no_token.iter().all(|(key, _)| *key != "pageToken"));
    }

    #[test]
    fn details_query_builds_id_list_and_query_limits() {
        let ids = vec!["abc12345678".to_string(), "xyz98765432".to_string()];
        let params = details_params(&ids);
        let get = |name: &str| {
            params
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.as_str())
        };
        assert_eq!(get("id"), Some("abc12345678,xyz98765432"));
        assert!(get("part").unwrap().contains("status"));
        assert!(normalize_query("  hello  ").unwrap() == "hello");
        let err = normalize_query("   ").unwrap_err();
        assert!(err.contains("Next step"));
        let long = "a".repeat(MAX_QUERY_CHARS + 1);
        assert!(normalize_query(&long).unwrap_err().contains("too long"));
    }

    #[test]
    fn quota_search_bucket_is_100_and_units_are_10000_per_pacific_day() {
        let now = 1_800_000_000; // well inside a Pacific day
        let mut ledger = QuotaLedger::default();
        ledger.charge_search(now).unwrap();
        assert_eq!(ledger.searches, 1);
        assert_eq!(ledger.units, 0);
        ledger.charge_units(now, 1).unwrap();
        assert_eq!(ledger.units, 1);
        let view = ledger.view(now);
        assert_eq!(view.search_remaining, 99);
        assert_eq!(view.units_remaining, 9_999);
        assert_eq!(view.search_limit, 100);
        assert_eq!(view.units_limit, 10_000);

        for _ in 0..99 {
            ledger.charge_search(now).unwrap();
        }
        let err = ledger.charge_search(now).unwrap_err();
        assert!(err.contains("quota is used up"));
        assert!(err.contains("Next step"));

        ledger.charge_units(now, 9_998).unwrap();
        assert_eq!(ledger.units, 9_999);
        ledger.charge_units(now, 1).unwrap();
        assert_eq!(ledger.units, 10_000);
        assert!(ledger.charge_units(now, 1).unwrap_err().contains("quota is used up"));

        // The next Pacific day resets both buckets.
        let next_day = now + 86_400;
        ledger.charge_search(next_day).unwrap();
        assert_eq!(ledger.searches, 1);
        assert_eq!(ledger.units, 0);
    }

    #[test]
    fn quota_resets_at_midnight_pacific_across_standard_and_daylight_time() {
        // 2027-01-01 07:59:59 UTC is 2026-12-31 23:59:59 PST.
        let (day, reset) = pacific_day(1_798_790_399);
        assert_eq!(day, "2026-12-31");
        assert_eq!(reset, 1);
        // 2027-01-01 08:00:00 UTC is 2027-01-01 00:00:00 PST.
        let (day, reset) = pacific_day(1_798_790_400);
        assert_eq!(day, "2027-01-01");
        assert_eq!(reset, 86_400);
        // 2027-07-01 06:59:59 UTC is 2027-06-30 23:59:59 PDT.
        let (day, reset) = pacific_day(1_814_425_199);
        assert_eq!(day, "2027-06-30");
        assert_eq!(reset, 1);
        // 2027-07-01 07:00:00 UTC is 2027-07-01 00:00:00 PDT.
        let (day, reset) = pacific_day(1_814_425_200);
        assert_eq!(day, "2027-07-01");
        assert_eq!(reset, 86_400);
        // 2027 DST starts 2027-03-14 10:00 UTC and ends 2027-11-07 09:00 UTC.
        assert!(!pacific_is_dst(1_805_018_399)); // 2027-03-14 09:59:59 UTC
        assert!(pacific_is_dst(1_805_018_400)); // 2027-03-14 10:00:00 UTC
        assert!(pacific_is_dst(1_825_577_999)); // 2027-11-07 08:59:59 UTC
        assert!(!pacific_is_dst(1_825_578_000)); // 2027-11-07 09:00:00 UTC
    }

    #[test]
    fn no_key_view_has_tabs_quota_and_plain_setup_path() {
        let ledger = QuotaLedger::default();
        let now = 1_800_000_000;
        let view = build_tube_view(None, &ledger, now, None);
        assert!(!view.key_saved);
        assert_eq!(view.tabs.len(), 9);
        assert_eq!(view.quota.search_remaining, 100);
        assert_eq!(view.quota.units_remaining, 10_000);
        assert_eq!(view.console_url, GOOGLE_CONSOLE_URL);
        let blank = build_tube_view(Some("   "), &ledger, now, None);
        assert!(!blank.key_saved);
        let err = require_key(None).unwrap_err();
        assert!(err.contains("Add a YouTube Data API key in Settings"));
        assert!(err.contains("Next step"));
        assert!(err.contains("paste a video link"));
        assert!(require_key(Some("AIza-example")).is_ok());
        assert!(validate_key("  ").unwrap_err().contains("Next step"));
        assert!(validate_key("AIza bad key").unwrap_err().contains("Next step"));
        assert_eq!(validate_key("  AIza-good-key  ").unwrap(), "AIza-good-key");
    }

    #[test]
    fn embeddability_marks_cards_disabled_but_still_present() {
        assert_eq!(
            watch_state(true, Some(true), Some("public")),
            (true, None)
        );
        let (watch, reason) = watch_state(true, Some(false), Some("public"));
        assert!(!watch);
        assert!(reason.unwrap().contains("does not allow playback"));
        let (watch, reason) = watch_state(true, Some(true), Some("private"));
        assert!(!watch);
        assert!(reason.unwrap().contains("private"));
        let (watch, reason) = watch_state(true, None, Some("public"));
        assert!(!watch);
        assert!(reason.unwrap().contains("watching is disabled"));
        let (watch, reason) = watch_state(false, None, None);
        assert!(!watch);
        assert!(reason.unwrap().contains("still send it to download"));

        let search = json!({
            "items": [
                {"id": {"videoId": "aaaaaaaaaaa"}, "snippet": {"title": "Playable", "channelTitle": "Chan A", "publishedAt": "2026-01-01T00:00:00Z", "thumbnails": {"high": {"url": "https://i.ytimg.com/vi/aaaaaaaaaaa/hqdefault.jpg"}}}},
                {"id": {"videoId": "bbbbbbbbbbb"}, "snippet": {"title": "No embed", "channelTitle": "Chan B", "publishedAt": "2026-01-02T00:00:00Z", "thumbnails": {"medium": {"url": "https://i.ytimg.com/vi/bbbbbbbbbbb/mqdefault.jpg"}}}},
                {"id": {"videoId": "ccccccccccc"}, "snippet": {"title": "No details", "channelTitle": "Chan C", "publishedAt": "2026-01-03T00:00:00Z", "thumbnails": {}}}
            ]
        });
        let details = json!({
            "items": [
                {"id": "aaaaaaaaaaa", "snippet": {"title": "Playable", "channelTitle": "Chan A", "publishedAt": "2026-01-01T00:00:00Z", "thumbnails": {"high": {"url": "https://i.ytimg.com/vi/aaaaaaaaaaa/hqdefault.jpg"}}}, "contentDetails": {"duration": "PT1H2M3S"}, "statistics": {"viewCount": "1234567"}, "status": {"embeddable": true, "privacyStatus": "public"}},
                {"id": "bbbbbbbbbbb", "snippet": {"title": "No embed", "channelTitle": "Chan B", "publishedAt": "2026-01-02T00:00:00Z", "thumbnails": {"medium": {"url": "https://i.ytimg.com/vi/bbbbbbbbbbb/mqdefault.jpg"}}}, "contentDetails": {"duration": "PT45S"}, "statistics": {"viewCount": "99"}, "status": {"embeddable": false, "privacyStatus": "public"}}
            ]
        });
        let videos = merge_search_results(&search, &details);
        assert_eq!(videos.len(), 3);
        assert_eq!(videos[0].title, "Playable");
        assert!(videos[0].embeddable);
        assert_eq!(videos[0].duration_seconds, 3723);
        assert_eq!(videos[0].views, Some(1_234_567));
        assert_eq!(videos[0].url, "https://www.youtube.com/watch?v=aaaaaaaaaaa");
        assert!(!videos[1].embeddable);
        assert!(videos[1].watch_disabled_reason.as_deref().unwrap().contains("does not allow playback"));
        assert_eq!(videos[1].duration_seconds, 45);
        assert_eq!(videos[2].title, "No details");
        assert!(!videos[2].embeddable);
        assert!(videos[2].watch_disabled_reason.is_some());
        assert_eq!(videos[2].thumbnail, "https://i.ytimg.com/vi/ccccccccccc/hqdefault.jpg");
    }

    #[test]
    fn iso_duration_and_video_id_parsing() {
        assert_eq!(parse_iso_duration("PT1H2M3S"), 3723);
        assert_eq!(parse_iso_duration("PT45S"), 45);
        assert_eq!(parse_iso_duration("PT2M"), 120);
        assert_eq!(parse_iso_duration("P1DT2H"), 93_600);
        assert_eq!(parse_iso_duration("garbage"), 0);

        assert_eq!(parse_video_id("https://www.youtube.com/watch?v=dQw4w9WgXcQ").as_deref(), Some("dQw4w9WgXcQ"));
        assert_eq!(parse_video_id("https://youtu.be/dQw4w9WgXcQ?t=10").as_deref(), Some("dQw4w9WgXcQ"));
        assert_eq!(parse_video_id("https://www.youtube.com/shorts/dQw4w9WgXcQ").as_deref(), Some("dQw4w9WgXcQ"));
        assert_eq!(parse_video_id("https://www.youtube.com/embed/dQw4w9WgXcQ").as_deref(), Some("dQw4w9WgXcQ"));
        assert_eq!(parse_video_id("https://m.youtube.com/watch?v=dQw4w9WgXcQ").as_deref(), Some("dQw4w9WgXcQ"));
        assert!(parse_video_id("https://example.com/watch?v=dQw4w9WgXcQ").is_none());
        assert!(parse_video_id("https://www.youtube.com/watch?v=short").is_none());
    }

    #[test]
    fn api_errors_are_plain_with_next_step_and_never_echo_the_key() {
        let key = "AIzaSECRETKEY1234567890";
        let quota = api_error_message(403, r#"{"error":{"code":403,"errors":[{"reason":"quotaExceeded"}],"message":"Quota"}}"#, key);
        assert!(quota.contains("quota is used up"));
        assert!(quota.contains("Next step"));
        assert!(!quota.contains(key));
        let rejected = api_error_message(400, r#"{"error":{"code":400,"errors":[{"reason":"keyInvalid"}],"message":"API key not valid"}}"#, key);
        assert!(rejected.contains("rejected the API key"));
        assert!(!rejected.contains(key));
        let leaky = api_error_message(500, &format!(r#"{{"error":{{"code":500,"message":"Upstream problem with {} in URL"}}}}"#, key), key);
        assert!(leaky.contains("Next step"));
        assert!(!leaky.contains(key));
        assert!(leaky.contains("[hidden]"));
        let network = network_error();
        assert!(network.contains("could not reach YouTube"));
        assert!(network.contains("Next step"));
        assert!(api_error_message(404, r#"{"error":{"reason":"videoNotFound"}}"#, key).contains("could not find that video"));
        assert!(api_error_message(404, r#"{"error":{"errors":[{"reason":"videoChartNotFound"}]}}"#, key).contains("most-popular chart"));
        assert!(api_error_message(403, r#"{"error":{"errors":[{"reason":"accessNotConfigured"}]}}"#, key).contains("enabled for this key"));
    }
}
