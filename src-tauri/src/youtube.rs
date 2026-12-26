use crate::discover_ranker::{DiscoverOptions, DiscoverRanker, RelatedRawHit, TagSample};
use crate::perflog::PerfLogger;
use crate::proxy::ProxyState;
use crate::search_ranker::{CleanAudioReason, RawSearchHit, SearchRanker};
use crate::ytdlp::{PlaylistExtraction, TrackItem};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tokio::sync::Notify;
use url::Url;

const INNERTUBE_BROWSE_URL: &str = "https://www.youtube.com/youtubei/v1/browse?prettyPrint=false";
const INNERTUBE_SEARCH_URL: &str = "https://www.youtube.com/youtubei/v1/search?prettyPrint=false";
const INNERTUBE_NEXT_URL: &str = "https://www.youtube.com/youtubei/v1/next?prettyPrint=false";
const INNERTUBE_PLAYER_URL: &str = "https://www.youtube.com/youtubei/v1/player?prettyPrint=false";
const TAG_HTTP_TIMEOUT: Duration = Duration::from_secs(5);
const DISCOVER_HTTP_TIMEOUT: Duration = Duration::from_secs(5);
const INNERTUBE_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const SEARCH_CACHE_CAPACITY: usize = 15;
const SEARCH_CACHE_TTL: Duration = Duration::from_secs(10 * 60);
const SEARCH_HTTP_TIMEOUT: Duration = Duration::from_secs(12);

#[derive(Debug, Clone, Serialize)]
pub struct SearchResultItem {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub duration: Option<f64>,
    pub source: String,
    pub target: String,
    pub is_official_audio: bool,
    pub is_live: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct CleanAudioResolution {
    pub item: SearchResultItem,
    pub upgraded: bool,
    pub keep_original_mix_seed: bool,
    pub rejected_karaoke: bool,
    pub reason: String,
}

#[derive(Debug, Clone)]
struct SearchCacheEntry {
    items: Vec<SearchResultItem>,
    created_at: Instant,
    last_used: Instant,
}

pub struct SearchCache {
    entries: Mutex<HashMap<String, SearchCacheEntry>>,
}

impl SearchCache {
    pub fn new() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
        }
    }

    pub fn get(&self, normalized_key: &str) -> Option<Vec<SearchResultItem>> {
        let mut map = self.entries.lock().ok()?;
        let now = Instant::now();
        if let Some(entry) = map.get_mut(normalized_key) {
            if now.duration_since(entry.created_at) <= SEARCH_CACHE_TTL {
                entry.last_used = now;
                return Some(entry.items.clone());
            }
            map.remove(normalized_key);
        }
        None
    }

    pub fn insert(&self, normalized_key: String, items: Vec<SearchResultItem>) {
        let Ok(mut map) = self.entries.lock() else {
            return;
        };
        let now = Instant::now();
        map.insert(
            normalized_key,
            SearchCacheEntry {
                items,
                created_at: now,
                last_used: now,
            },
        );
        while map.len() > SEARCH_CACHE_CAPACITY {
            if let Some(oldest_key) = map
                .iter()
                .min_by_key(|(_, v)| v.last_used)
                .map(|(k, _)| k.clone())
            {
                map.remove(&oldest_key);
            } else {
                break;
            }
        }
    }
}

pub struct SearchCancellation {
    generation: AtomicU64,
    notify: Notify,
}

impl SearchCancellation {
    pub fn new() -> Self {
        Self {
            generation: AtomicU64::new(0),
            notify: Notify::new(),
        }
    }

    pub fn next_ticket(&self) -> u64 {
        let gen = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        self.notify.notify_waiters();
        gen
    }

    pub fn cancel_all(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.notify.notify_waiters();
    }

    pub fn is_stale(&self, ticket: u64) -> bool {
        self.generation.load(Ordering::SeqCst) != ticket
    }

    pub async fn wait_cancelled(&self, ticket: u64) {
        loop {
            let notified = self.notify.notified();
            if self.is_stale(ticket) {
                return;
            }
            notified.await;
            if self.is_stale(ticket) {
                return;
            }
        }
    }
}

fn web_browse_context() -> Value {
    json!({
        "clientName": "WEB",
        "clientVersion": "2.20260101.00.00",
        "hl": "es",
        "gl": "ES"
    })
}

pub fn parse_youtube_playlist_id(raw_url: &str) -> Option<String> {
    let url = Url::parse(raw_url.trim()).ok()?;
    if url.scheme() != "https" {
        return None;
    }
    let host = url.host_str()?.to_ascii_lowercase();
    let is_yt = matches!(
        host.as_str(),
        "youtube.com" | "www.youtube.com" | "m.youtube.com" | "music.youtube.com"
    );
    if !is_yt {
        return None;
    }

    let (_, list_id) = url.query_pairs().find(|(k, _)| k == "list")?;
    let lid = list_id.trim();
    if is_valid_id(lid, 64)
        && (lid.starts_with("PL")
            || lid.starts_with("OLAK")
            || lid.starts_with("UU")
            || lid.starts_with("FL"))
    {
        Some(lid.to_string())
    } else {
        None
    }
}

fn is_valid_id(s: &str, max_len: usize) -> bool {
    !s.is_empty()
        && s.len() <= max_len
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Fast public YouTube playlist listing (~200-350 ms) without launching yt-dlp.
/// Falls back to yt-dlp for Mixes/Radios or non-YouTube URLs.
pub async fn fast_browse_playlist(
    raw_url: &str,
    proxy: &ProxyState,
    perf: &PerfLogger,
) -> Option<PlaylistExtraction> {
    let list_id = parse_youtube_playlist_id(raw_url)?;
    let t0 = Instant::now();
    let endpoint = Url::parse(INNERTUBE_BROWSE_URL).ok()?;
    if proxy.verify_host_public(&endpoint).await.is_err() {
        return None;
    }

    let body = json!({
        "browseId": format!("VL{}", list_id),
        "context": {
            "client": web_browse_context()
        }
    });
    let body_bytes = serde_json::to_vec(&body).ok()?;

    let resp = proxy
        .http_client()
        .post(INNERTUBE_BROWSE_URL)
        .header("User-Agent", INNERTUBE_UA)
        .header("Content-Type", "application/json")
        .header("Origin", "https://www.youtube.com")
        .body(body_bytes)
        .send()
        .await
        .ok()?;

    if !resp.status().is_success() {
        return None;
    }

    let resp_bytes = resp.bytes().await.ok()?;
    let json: Value = serde_json::from_slice(&resp_bytes).ok()?;
    let playlist_title = json
        .pointer("/metadata/playlistMetadataRenderer/title")
        .or_else(|| json.pointer("/header/playlistHeaderRenderer/title/simpleText"))
        .and_then(|v| v.as_str())
        .unwrap_or("Playlist de YouTube")
        .trim()
        .to_string();

    let mut tracks = Vec::new();
    let mut seen_ids = HashSet::new();
    collect_playlist_renderers(&json, &mut tracks, &mut seen_ids);

    perf.log(
        "yt.native.playlist",
        &format!(
            "list={} tracks={} ms={}",
            list_id,
            tracks.len(),
            t0.elapsed().as_millis()
        ),
    );

    if tracks.is_empty() {
        return None;
    }

    Some(PlaylistExtraction {
        playlist_title,
        tracks,
        pre_resolved_candidates: vec![],
    })
}

fn collect_playlist_renderers(val: &Value, out: &mut Vec<TrackItem>, seen: &mut HashSet<String>) {
    match val {
        Value::Object(map) => {
            if let Some(renderer) = map.get("playlistVideoRenderer").and_then(|v| v.as_object()) {
                if let Some(vid) = renderer.get("videoId").and_then(|v| v.as_str()) {
                    if is_valid_id(vid, 16) && seen.insert(vid.to_string()) {
                        let title = extract_yt_text(renderer.get("title"))
                            .unwrap_or_else(|| format!("Video {}", vid));
                        if title != "[Deleted video]" && title != "[Private video]" {
                            let artist = extract_yt_text(renderer.get("shortBylineText"))
                                .unwrap_or_else(|| "YouTube".to_string());
                            let duration = renderer
                                .get("lengthSeconds")
                                .and_then(|v| v.as_str())
                                .and_then(|s| s.parse::<f64>().ok());

                            out.push(TrackItem {
                                id: vid.to_string(),
                                title,
                                artist,
                                duration,
                                bitrate: None,
                                unavailable: false,
                                source: "remote".to_string(),
                                target: format!("https://www.youtube.com/watch?v={}", vid),
                            });
                        }
                    }
                }
            }
            for v in map.values() {
                collect_playlist_renderers(v, out, seen);
            }
        }
        Value::Array(arr) => {
            for item in arr {
                collect_playlist_renderers(item, out, seen);
            }
        }
        _ => {}
    }
}

fn extract_yt_text(v: Option<&Value>) -> Option<String> {
    let val = v?;
    if let Some(s) = val.get("simpleText").and_then(|x| x.as_str()) {
        let trimmed = s.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    if let Some(runs) = val.get("runs").and_then(|x| x.as_array()) {
        let joined: String = runs
            .iter()
            .filter_map(|r| r.get("text").and_then(|t| t.as_str()))
            .collect();
        let trimmed = joined.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    None
}

pub fn sanitize_search_query(raw: &str) -> Result<String, String> {
    let cleaned: String = raw
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let truncated: String = collapsed.chars().take(120).collect();
    let trimmed = truncated.trim();
    if trimmed.chars().count() < 2 {
        return Err("Escribe al menos 2 caracteres para buscar.".to_string());
    }
    Ok(trimmed.to_string())
}

pub fn normalize_cache_key(query: &str) -> String {
    query
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub fn has_explicit_search_modifier(query: &str) -> bool {
    const MODIFIERS: &[&str] = &[
        "lyrics",
        "lyric",
        "letra",
        "letras",
        "podcast",
        "live",
        "directo",
        "concierto",
        "concert",
        "remix",
        "cover",
        "acoustic",
        "acustico",
        "acústico",
        "instrumental",
        "karaoke",
        "audio",
        "sped",
        "slowed",
        "nightcore",
        "entrevista",
        "interview",
        "audiobook",
        "audiolibro",
    ];
    query
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .any(|w| {
            let lower = w.to_lowercase();
            MODIFIERS.contains(&lower.as_str())
        })
}

fn parse_duration_text(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let parts: Vec<&str> = trimmed.split(':').collect();
    if parts.len() < 2 || parts.len() > 3 {
        return None;
    }
    let mut total: u64 = 0;
    for part in parts {
        let n = part.trim().parse::<u64>().ok()?;
        total = total.checked_mul(60)?.checked_add(n)?;
    }
    if total == 0 {
        return None;
    }
    Some(total as f64)
}

/// Parses localized YouTube view count strings ("45 M de visualizaciones", "1.2M views",
/// "340 K vistas", "12,345 views", "850 views") into an approximate integer count.
pub fn parse_view_count_text(raw: &str) -> Option<u64> {
    let lower = raw.trim().to_lowercase();
    if lower.is_empty() {
        return None;
    }
    let mut num_buf = String::new();
    let mut after_num = "";
    let mut started = false;
    for (idx, ch) in lower.char_indices() {
        if ch.is_ascii_digit() {
            started = true;
            num_buf.push(ch);
        } else if started && matches!(ch, '.' | ',' | '\u{00a0}') {
            num_buf.push(ch);
        } else if started {
            after_num = &lower[idx..];
            break;
        }
    }
    if num_buf.is_empty() {
        return None;
    }

    let suffix_word = after_num
        .trim_start()
        .split(|c: char| !c.is_alphanumeric())
        .next()
        .unwrap_or("");

    let multiplier: f64 = match suffix_word {
        "b" | "bn" | "mm" => 1_000_000_000.0,
        "m" | "mln" | "mio" => 1_000_000.0,
        "k" | "mil" | "tsd" => 1_000.0,
        _ => 1.0,
    };

    let cleaned = num_buf.replace('\u{00a0}', "");
    let value: f64 = if multiplier > 1.0 {
        cleaned.replace(',', ".").parse::<f64>().ok()?
    } else {
        let digits_only: String = cleaned.chars().filter(|c| c.is_ascii_digit()).collect();
        digits_only.parse::<f64>().ok()?
    };

    let result = (value * multiplier).round();
    if result.is_finite() && result >= 0.0 {
        Some(result as u64)
    } else {
        None
    }
}

fn is_noise_bracket_tag(inner: &str) -> bool {
    let norm: String = inner
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c.is_whitespace() {
                c
            } else {
                ' '
            }
        })
        .collect();
    let words: Vec<&str> = norm.split_whitespace().collect();
    if words.is_empty() {
        return true;
    }
    // Never strip meaningful musical descriptors
    const KEEP_WORDS: &[&str] = &[
        "feat",
        "ft",
        "featuring",
        "remix",
        "live",
        "directo",
        "acoustic",
        "acustico",
        "acústico",
        "cover",
        "instrumental",
        "remaster",
        "remastered",
        "version",
        "versión",
        "edit",
        "extended",
        "unplugged",
        "session",
        "sessions",
        "mtv",
        "tiny",
        "desk",
        "slowed",
        "sped",
        "reverb",
        "mix",
        "demo",
        "orchestral",
        "piano",
        "guitar",
        "karaoke",
    ];
    if words.iter().any(|w| KEEP_WORDS.contains(w)) {
        return false;
    }

    const NOISE_WORDS: &[&str] = &[
        "lyrics",
        "lyric",
        "letra",
        "letras",
        "official",
        "oficial",
        "audio",
        "video",
        "hd",
        "hq",
        "4k",
        "sub",
        "subs",
        "espanol",
        "español",
        "spanish",
        "english",
        "ingles",
        "inglés",
        "traducida",
        "traduccion",
        "traducción",
        "al",
        "en",
        "con",
        "y",
        "with",
        "on",
        "screen",
        "visualizer",
        "visualiser",
        "music",
        "mv",
        "cc",
        "full",
        "song",
        "cancion",
        "canción",
    ];
    let has_core_noise = words.iter().any(|w| {
        matches!(
            *w,
            "lyrics" | "lyric" | "letra" | "letras" | "audio" | "visualizer" | "visualiser"
        )
    });
    has_core_noise && words.iter().all(|w| NOISE_WORDS.contains(w))
}

/// Removes noisy "(Lyrics)", "[Official Lyric Video]", "(Letra)", "| Lyrics", etc.
/// from music titles while keeping "(Live)", "(Acoustic)", "(feat. ...)", etc.
pub fn clean_music_title(raw: &str) -> String {
    let original = raw.trim();
    if original.is_empty() {
        return String::new();
    }

    let chars: Vec<char> = original.chars().collect();
    let mut out = String::with_capacity(original.len());
    let mut i = 0usize;

    while i < chars.len() {
        let ch = chars[i];
        let close = match ch {
            '(' => Some(')'),
            '[' => Some(']'),
            '【' => Some('】'),
            '「' => Some('」'),
            _ => None,
        };
        if let Some(close_ch) = close {
            if let Some(rel_end) = chars[i + 1..].iter().position(|&c| c == close_ch) {
                let end = i + 1 + rel_end;
                let inner: String = chars[i + 1..end].iter().collect();
                if is_noise_bracket_tag(&inner) {
                    i = end + 1;
                    continue;
                }
            }
        }
        out.push(ch);
        i += 1;
    }

    // Strip trailing separator + lyric/audio noise (e.g. " | Lyrics", " - Official Lyric Video", " // Letra")
    let mut current = out.split_whitespace().collect::<Vec<_>>().join(" ");
    for _ in 0..3 {
        let mut stripped = false;
        for sep in [" | ", " // ", " / ", " - ", " — ", " – ", " • ", " · "] {
            if let Some(pos) = current.rfind(sep) {
                let tail = current[pos + sep.len()..].trim();
                if is_noise_bracket_tag(tail) {
                    current = current[..pos].trim().to_string();
                    stripped = true;
                    break;
                }
            }
        }
        if !stripped {
            break;
        }
    }

    // Strip bare trailing "lyrics" / "letra" when directly appended at the end
    for suffix in [
        " official lyric video",
        " lyric video",
        " official audio",
        " audio oficial",
        " lyrics",
        " letra",
    ] {
        let lower = current.to_lowercase();
        if lower.ends_with(suffix) && current.len() > suffix.len() + 2 {
            let cut = current.len() - suffix.len();
            if current.is_char_boundary(cut) {
                current = current[..cut].trim().to_string();
            }
        }
    }

    let final_clean = current
        .trim_end_matches(|c: char| matches!(c, '-' | '—' | '–' | '|' | '/' | ':' | '•' | '·'))
        .trim()
        .to_string();

    if final_clean.is_empty() {
        original.to_string()
    } else {
        final_clean
    }
}

pub fn is_topic_channel_name(channel: &str) -> bool {
    let lower = channel.trim().to_lowercase();
    lower.ends_with(" - topic") || lower.ends_with(" - tema")
}

pub fn strip_topic_suffix(channel: &str) -> &str {
    let trimmed = channel.trim();
    for suffix in [" - Topic", " - topic", " - Tema", " - tema"] {
        if let Some(prefix) = trimmed.strip_suffix(suffix) {
            return prefix.trim();
        }
    }
    trimmed
}

pub fn is_official_audio_title(title: &str) -> bool {
    let lower = title.to_lowercase();
    let has_video_clip = lower.contains("official video")
        || lower.contains("music video")
        || lower.contains("video oficial")
        || lower.contains("videoclip")
        || lower.contains("official mv")
        || lower.contains("live at")
        || lower.contains("en vivo");
    if has_video_clip {
        return false;
    }
    lower.contains("official audio")
        || lower.contains("audio oficial")
        || lower.contains("(audio)")
        || lower.contains("[audio]")
        || lower.contains("official visualizer")
}

fn collect_search_renderers(
    val: &Value,
    out: &mut Vec<RawSearchHit>,
    seen: &mut HashSet<String>,
    cap: usize,
) {
    if out.len() >= cap {
        return;
    }
    match val {
        Value::Object(map) => {
            if let Some(renderer) = map.get("videoRenderer").and_then(|v| v.as_object()) {
                if let Some(vid) = renderer.get("videoId").and_then(|v| v.as_str()) {
                    if is_valid_id(vid, 16) && seen.insert(vid.to_string()) {
                        let title = extract_yt_text(renderer.get("title")).unwrap_or_default();
                        if !title.is_empty()
                            && title != "[Deleted video]"
                            && title != "[Private video]"
                        {
                            let channel = extract_yt_text(renderer.get("ownerText"))
                                .or_else(|| extract_yt_text(renderer.get("longBylineText")))
                                .or_else(|| extract_yt_text(renderer.get("shortBylineText")))
                                .unwrap_or_else(|| "YouTube".to_string());

                            let duration = extract_yt_text(renderer.get("lengthText"))
                                .and_then(|txt| parse_duration_text(&txt));

                            let view_count = extract_yt_text(renderer.get("viewCountText"))
                                .or_else(|| extract_yt_text(renderer.get("shortViewCountText")))
                                .and_then(|txt| parse_view_count_text(&txt));

                            let has_live_badge = renderer
                                .get("badges")
                                .and_then(|v| v.as_array())
                                .map(|arr| {
                                    arr.iter().any(|b| {
                                        let style = b
                                            .pointer("/metadataBadgeRenderer/style")
                                            .and_then(|s| s.as_str())
                                            .unwrap_or("");
                                        let label = b
                                            .pointer("/metadataBadgeRenderer/label")
                                            .and_then(|s| s.as_str())
                                            .unwrap_or("")
                                            .to_uppercase();
                                        style.contains("LIVE")
                                            || label == "LIVE"
                                            || label == "EN DIRECTO"
                                            || label == "EN VIVO"
                                    })
                                })
                                .unwrap_or(false);
                            let is_live = duration.is_none() && has_live_badge;

                            let is_verified_artist = renderer
                                .get("ownerBadges")
                                .and_then(|v| v.as_array())
                                .map(|arr| {
                                    arr.iter().any(|b| {
                                        let style = b
                                            .pointer("/metadataBadgeRenderer/style")
                                            .and_then(|s| s.as_str())
                                            .unwrap_or("");
                                        let icon = b
                                            .pointer("/metadataBadgeRenderer/icon/iconType")
                                            .and_then(|s| s.as_str())
                                            .unwrap_or("");
                                        style == "BADGE_STYLE_TYPE_VERIFIED_ARTIST"
                                            || icon == "OFFICIAL_ARTIST_BADGE"
                                    })
                                })
                                .unwrap_or(false);

                            let is_topic_channel = is_topic_channel_name(&channel);

                            out.push(RawSearchHit {
                                id: vid.to_string(),
                                title,
                                channel,
                                duration,
                                view_count,
                                is_live,
                                is_topic_channel,
                                is_verified_artist,
                            });
                            if out.len() >= cap {
                                return;
                            }
                        }
                    }
                }
            }
            for v in map.values() {
                collect_search_renderers(v, out, seen, cap);
                if out.len() >= cap {
                    return;
                }
            }
        }
        Value::Array(arr) => {
            for item in arr {
                collect_search_renderers(item, out, seen, cap);
                if out.len() >= cap {
                    return;
                }
            }
        }
        _ => {}
    }
}

async fn innertube_search_once(
    query: &str,
    cap: usize,
    proxy: &ProxyState,
) -> Option<Vec<RawSearchHit>> {
    // "EgIQAQ==" is YouTube's video-only search filter token (skips channels/shelves/playlists)
    let body = json!({
        "query": query,
        "params": "EgIQAQ==",
        "context": {
            "client": web_browse_context()
        }
    });
    let body_bytes = serde_json::to_vec(&body).ok()?;

    let resp = tokio::time::timeout(
        SEARCH_HTTP_TIMEOUT,
        proxy
            .http_client()
            .post(INNERTUBE_SEARCH_URL)
            .header("User-Agent", INNERTUBE_UA)
            .header("Content-Type", "application/json")
            .header("Origin", "https://www.youtube.com")
            .body(body_bytes)
            .send(),
    )
    .await
    .ok()?
    .ok()?;

    if !resp.status().is_success() {
        return None;
    }

    let resp_bytes = tokio::time::timeout(SEARCH_HTTP_TIMEOUT, resp.bytes())
        .await
        .ok()?
        .ok()?;
    let json: Value = serde_json::from_slice(&resp_bytes).ok()?;

    let mut hits = Vec::with_capacity(cap);
    let mut seen = HashSet::new();
    collect_search_renderers(&json, &mut hits, &mut seen, cap);
    Some(hits)
}

/// Fast native YouTube search (~300-450 ms) running curated music queries in parallel via InnerTube,
/// delegating ranking and composition to `SearchRanker`.
pub async fn fast_search_youtube(
    clean_query: &str,
    proxy: &ProxyState,
    perf: &PerfLogger,
) -> Option<Vec<SearchResultItem>> {
    let t0 = Instant::now();
    let endpoint = Url::parse(INNERTUBE_SEARCH_URL).ok()?;
    if proxy.verify_host_public(&endpoint).await.is_err() {
        return None;
    }

    let explicit_mod = has_explicit_search_modifier(clean_query);

    let items = if explicit_mod {
        let raw_hits = innertube_search_once(clean_query, 10, proxy).await?;
        SearchRanker::compose_direct(&raw_hits, 6)
    } else {
        let q_audio = format!("{} official audio", clean_query);
        let q_lyrics = format!("{} lyrics", clean_query);
        let q_letra = format!("{} letra", clean_query);

        let (audio_res, lyrics_res, letra_res, raw_res) = tokio::join!(
            innertube_search_once(&q_audio, 6, proxy),
            innertube_search_once(&q_lyrics, 6, proxy),
            innertube_search_once(&q_letra, 6, proxy),
            innertube_search_once(clean_query, 6, proxy),
        );

        let audio_hits = audio_res.unwrap_or_default();
        let lyrics_hits = lyrics_res.unwrap_or_default();
        let letra_hits = letra_res.unwrap_or_default();
        let raw_hits = raw_res.unwrap_or_default();

        if audio_hits.is_empty()
            && lyrics_hits.is_empty()
            && letra_hits.is_empty()
            && raw_hits.is_empty()
        {
            return None;
        }

        SearchRanker::compose_curated(&audio_hits, &lyrics_hits, &letra_hits, &raw_hits)
    };

    perf.log(
        "yt.native.search",
        &format!(
            "mode={} results={} official={} ms={}",
            if explicit_mod { "direct" } else { "curated" },
            items.len(),
            items.iter().any(|i| i.is_official_audio),
            t0.elapsed().as_millis()
        ),
    );

    if items.is_empty() {
        None
    } else {
        Some(items)
    }
}

fn collect_next_renderers(
    val: &Value,
    mix_hits: &mut Vec<RelatedRawHit>,
    sidebar_hits: &mut Vec<RelatedRawHit>,
) {
    match val {
        Value::Object(map) => {
            if let Some(renderer) = map
                .get("playlistPanelVideoRenderer")
                .and_then(|v| v.as_object())
            {
                if let Some(vid) = renderer.get("videoId").and_then(|v| v.as_str()) {
                    if is_valid_id(vid, 16) {
                        let title = extract_yt_text(renderer.get("title")).unwrap_or_default();
                        if !title.is_empty()
                            && title != "[Deleted video]"
                            && title != "[Private video]"
                        {
                            let channel = extract_yt_text(renderer.get("shortBylineText"))
                                .or_else(|| extract_yt_text(renderer.get("longBylineText")))
                                .unwrap_or_else(|| "YouTube".to_string());
                            let duration = extract_yt_text(renderer.get("lengthText"))
                                .and_then(|t| parse_duration_text(&t));
                            let is_live = duration.is_none()
                                && renderer
                                    .get("badges")
                                    .and_then(|v| v.as_array())
                                    .map(|arr| {
                                        arr.iter().any(|b| {
                                            b.pointer("/metadataBadgeRenderer/style")
                                                .and_then(|s| s.as_str())
                                                .unwrap_or("")
                                                .contains("LIVE")
                                        })
                                    })
                                    .unwrap_or(false);
                            let is_topic_channel = is_topic_channel_name(&channel);
                            let rank = mix_hits.len();
                            mix_hits.push(RelatedRawHit {
                                id: vid.to_string(),
                                title,
                                channel,
                                duration,
                                is_live,
                                is_topic_channel,
                                is_verified_artist: false,
                                view_count: None,
                                from_mix: true,
                                from_sidebar: false,
                                from_anchor_mix: false,
                                from_tag_search: false,
                                mix_rank: rank,
                            });
                        }
                    }
                }
            }

            if let Some(renderer) = map.get("compactVideoRenderer").and_then(|v| v.as_object()) {
                if let Some(vid) = renderer.get("videoId").and_then(|v| v.as_str()) {
                    if is_valid_id(vid, 16) {
                        let title = extract_yt_text(renderer.get("title")).unwrap_or_default();
                        if !title.is_empty()
                            && title != "[Deleted video]"
                            && title != "[Private video]"
                        {
                            let channel = extract_yt_text(renderer.get("longBylineText"))
                                .or_else(|| extract_yt_text(renderer.get("shortBylineText")))
                                .unwrap_or_else(|| "YouTube".to_string());
                            let duration = extract_yt_text(renderer.get("lengthText"))
                                .and_then(|t| parse_duration_text(&t));
                            let view_count = extract_yt_text(renderer.get("viewCountText"))
                                .or_else(|| extract_yt_text(renderer.get("shortViewCountText")))
                                .and_then(|t| parse_view_count_text(&t));
                            let is_verified_artist = renderer
                                .get("ownerBadges")
                                .and_then(|v| v.as_array())
                                .map(|arr| {
                                    arr.iter().any(|b| {
                                        let style = b
                                            .pointer("/metadataBadgeRenderer/style")
                                            .and_then(|s| s.as_str())
                                            .unwrap_or("");
                                        let icon = b
                                            .pointer("/metadataBadgeRenderer/icon/iconType")
                                            .and_then(|s| s.as_str())
                                            .unwrap_or("");
                                        style == "BADGE_STYLE_TYPE_VERIFIED_ARTIST"
                                            || icon == "OFFICIAL_ARTIST_BADGE"
                                    })
                                })
                                .unwrap_or(false);
                            let is_live = duration.is_none()
                                && renderer
                                    .get("badges")
                                    .and_then(|v| v.as_array())
                                    .map(|arr| {
                                        arr.iter().any(|b| {
                                            b.pointer("/metadataBadgeRenderer/style")
                                                .and_then(|s| s.as_str())
                                                .unwrap_or("")
                                                .contains("LIVE")
                                        })
                                    })
                                    .unwrap_or(false);
                            let is_topic_channel = is_topic_channel_name(&channel);
                            sidebar_hits.push(RelatedRawHit {
                                id: vid.to_string(),
                                title,
                                channel,
                                duration,
                                is_live,
                                is_topic_channel,
                                is_verified_artist,
                                view_count,
                                from_mix: false,
                                from_sidebar: true,
                                from_anchor_mix: false,
                                from_tag_search: false,
                                mix_rank: 999,
                            });
                        }
                    }
                }
            }

            for v in map.values() {
                collect_next_renderers(v, mix_hits, sidebar_hits);
            }
        }
        Value::Array(arr) => {
            for item in arr {
                collect_next_renderers(item, mix_hits, sidebar_hits);
            }
        }
        _ => {}
    }
}

async fn fetch_next_once(
    video_id: &str,
    mark_as_anchor: bool,
    proxy: &ProxyState,
) -> Option<(Vec<RelatedRawHit>, Vec<RelatedRawHit>)> {
    let body = json!({
        "videoId": video_id,
        "playlistId": format!("RD{}", video_id),
        "context": {
            "client": web_browse_context()
        }
    });
    let body_bytes = serde_json::to_vec(&body).ok()?;

    let resp = tokio::time::timeout(
        DISCOVER_HTTP_TIMEOUT,
        proxy
            .http_client()
            .post(INNERTUBE_NEXT_URL)
            .header("User-Agent", INNERTUBE_UA)
            .header("Content-Type", "application/json")
            .header("Origin", "https://www.youtube.com")
            .body(body_bytes)
            .send(),
    )
    .await
    .ok()?
    .ok()?;

    if !resp.status().is_success() {
        return None;
    }

    let resp_bytes = tokio::time::timeout(DISCOVER_HTTP_TIMEOUT, resp.bytes())
        .await
        .ok()?
        .ok()?;
    let json: Value = serde_json::from_slice(&resp_bytes).ok()?;

    let mut mix_hits = Vec::new();
    let mut sidebar_hits = Vec::new();
    collect_next_renderers(&json, &mut mix_hits, &mut sidebar_hits);
    if mark_as_anchor {
        for h in &mut mix_hits {
            h.from_anchor_mix = true;
        }
    }
    Some((mix_hits, sidebar_hits))
}

async fn fetch_player_tag_sample(video_id: &str, proxy: &ProxyState) -> Option<TagSample> {
    let body = json!({
        "videoId": video_id,
        "context": {
            "client": web_browse_context()
        }
    });
    let body_bytes = serde_json::to_vec(&body).ok()?;

    let resp = tokio::time::timeout(
        TAG_HTTP_TIMEOUT,
        proxy
            .http_client()
            .post(INNERTUBE_PLAYER_URL)
            .header("User-Agent", INNERTUBE_UA)
            .header("Content-Type", "application/json")
            .header("Origin", "https://www.youtube.com")
            .body(body_bytes)
            .send(),
    )
    .await
    .ok()?
    .ok()?;

    if !resp.status().is_success() {
        return None;
    }

    let resp_bytes = tokio::time::timeout(TAG_HTTP_TIMEOUT, resp.bytes())
        .await
        .ok()?
        .ok()?;
    let json: Value = serde_json::from_slice(&resp_bytes).ok()?;
    let details = json.get("videoDetails")?.as_object()?;
    let channel = details
        .get("author")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut keywords: Vec<String> = details
        .get("keywords")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.as_str().map(|s| s.to_string()))
                .take(40)
                .collect()
        })
        .unwrap_or_default();

    // Also harvest `#hashtags` from `shortDescription` (many modern uploads use hashtags instead of keywords)
    if let Some(desc) = details.get("shortDescription").and_then(|v| v.as_str()) {
        for word in desc.split_whitespace() {
            if let Some(tag) = word.strip_prefix('#') {
                let clean = tag.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != '_');
                if clean.chars().count() >= 2 && clean.chars().count() <= 24 {
                    keywords.push(clean.to_string());
                }
            }
        }
    }

    Some(TagSample { channel, keywords })
}

/// Extracts statistical consensus ("mode") genre/era/region tags for a selected seed track
/// in the background (~250-450 ms) by inspecting the seed + up to 4 sibling uploads via InnerTube.
pub async fn extract_seed_consensus_tags(
    seed_video_id: &str,
    seed_title: &str,
    seed_artist: &str,
    proxy: &ProxyState,
    perf: &PerfLogger,
) -> Vec<String> {
    let seed_id = seed_video_id.trim();
    if !is_valid_id(seed_id, 16) {
        return Vec::new();
    }

    let t0 = Instant::now();
    let Ok(player_url) = Url::parse(INNERTUBE_PLAYER_URL) else {
        return Vec::new();
    };
    let Ok(search_url) = Url::parse(INNERTUBE_SEARCH_URL) else {
        return Vec::new();
    };
    if proxy.verify_host_public(&player_url).await.is_err()
        || proxy.verify_host_public(&search_url).await.is_err()
    {
        return Vec::new();
    }

    // Build clean disambiguated search query from the user's chosen track.
    // Avoid prepending random fan uploader channel names (e.g. "Kend Ronal") when the title
    // already carries artist + track (e.g. "Music Book by Tatsuro Yamashita" or "Artist - Song").
    let is_topic = is_topic_channel_name(seed_artist);
    let clean_artist = strip_topic_suffix(seed_artist).trim();
    let clean_title = clean_music_title(seed_title);
    let title_lower = clean_title.to_lowercase();
    let title_has_artist_sep = title_lower.contains(" - ")
        || title_lower.contains(" — ")
        || title_lower.contains(" – ")
        || title_lower.contains(" by ")
        || title_lower.contains('「')
        || title_lower.contains('【');

    let query = if !clean_artist.is_empty()
        && clean_artist.to_lowercase() != "youtube"
        && !title_lower.contains(&clean_artist.to_lowercase())
        && (is_topic || !title_has_artist_sep)
    {
        format!("{} {}", clean_artist, clean_title)
    } else {
        clean_title.clone()
    };

    let mut candidate_ids: Vec<String> = vec![seed_id.to_string()];
    let mut seen: HashSet<String> = HashSet::new();
    seen.insert(seed_id.to_string());

    // Run sibling search AND seed Mix (`RD<seed>`) in parallel so even zero-tag fan uploads
    // inherit consensus genre/era tags from their immediate Mix neighborhood!
    let (search_res, next_res) = tokio::join!(
        async {
            if query.chars().count() >= 3 {
                innertube_search_once(&query, 6, proxy).await
            } else {
                None
            }
        },
        fetch_next_once(seed_id, false, proxy)
    );

    if let Some(mut hits) = search_res {
        // Prefer non-Topic uploads first because user uploads carry much richer genre/era tags
        hits.sort_by_key(|h| h.is_topic_channel);
        for h in hits {
            if candidate_ids.len() >= 4 {
                break;
            }
            if !h.is_live && seen.insert(h.id.clone()) {
                candidate_ids.push(h.id);
            }
        }
    }
    if let Some((mut mix_hits, _)) = next_res {
        mix_hits.sort_by_key(|h| h.is_topic_channel);
        for h in mix_hits {
            if candidate_ids.len() >= 7 {
                break;
            }
            if !h.is_live && seen.insert(h.id.clone()) {
                candidate_ids.push(h.id);
            }
        }
    }

    let mut join_set = tokio::task::JoinSet::new();
    for vid in candidate_ids {
        let p = proxy.clone();
        join_set.spawn(async move { fetch_player_tag_sample(&vid, &p).await });
    }

    let mut samples: Vec<TagSample> = Vec::new();
    while let Some(res) = join_set.join_next().await {
        if let Ok(Some(sample)) = res {
            samples.push(sample);
        }
    }

    let tags = DiscoverRanker::extract_consensus_tags(seed_title, seed_artist, &samples, 5);
    perf.log(
        "yt.native.discover_tags",
        &format!(
            "seed={} samples={} tags={} ms={}",
            seed_id,
            samples.len(),
            tags.join(","),
            t0.elapsed().as_millis()
        ),
    );
    tags
}

fn build_clean_track_query(raw_title: &str, raw_artist: &str) -> String {
    let is_topic = is_topic_channel_name(raw_artist);
    let clean_artist = strip_topic_suffix(raw_artist).trim();
    let clean_title = clean_music_title(raw_title);
    let title_lower = clean_title.to_lowercase();
    let title_has_artist_sep = title_lower.contains(" - ")
        || title_lower.contains(" — ")
        || title_lower.contains(" – ")
        || title_lower.contains(" by ")
        || title_lower.contains('「')
        || title_lower.contains('【');

    let base = if !clean_artist.is_empty()
        && clean_artist.to_lowercase() != "youtube"
        && !title_lower.contains(&clean_artist.to_lowercase())
        && (is_topic || !title_has_artist_sep)
    {
        format!("{} {}", clean_artist, clean_title)
    } else {
        clean_title
    };

    base.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(100)
        .collect()
}

fn looks_spanish_music_query(query: &str) -> bool {
    let lower = query.to_lowercase();
    if lower
        .chars()
        .any(|c| matches!(c, 'á' | 'é' | 'í' | 'ó' | 'ú' | 'ñ' | '¿' | '¡'))
    {
        return true;
    }
    const ES_WORDS: &[&str] = &[
        "amor", "corazon", "vida", "noche", "siempre", "contigo", "quiero", "eres", "como",
        "para", "cuando", "todo", "nada", "besos", "cancion", "solo", "sin", "por", "del",
        "los", "las", "una", "conmigo", "alma", "cielo", "tiempo", "ojos", "sueno",
    ];
    lower
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| ES_WORDS.contains(&w))
}

fn sample_has_karaoke_metadata(sample: &TagSample) -> bool {
    const KARAOKE_MARKERS: &[&str] = &[
        "karaoke",
        "backing track",
        "no vocals",
        "no vocal",
        "minus one",
        "off vocal",
        "sing along",
        "instrumental version",
        "karafun",
        "sing king",
    ];
    let ch_low = sample.channel.to_lowercase();
    if KARAOKE_MARKERS.iter().any(|m| ch_low.contains(m)) {
        return true;
    }
    sample.keywords.iter().any(|kw| {
        let low = kw.to_lowercase();
        KARAOKE_MARKERS.iter().any(|m| low.contains(m))
    })
}

/// Paced background lookup that upgrades a Discover-recommended video (commonly an Official Music
/// Video with long intros/outros) into a clean audio version:
///   1) Official `- Topic` / `Official Audio` (stops after 1 call if found!)
///   2) Duration-modal & views-ranked clean `lyrics`/`letra` upload (after a gentle 150ms pause)
///   3) Safe fallback to the original track if no verified clean upgrade exists.
pub async fn resolve_clean_audio_version(
    video_id: &str,
    title: &str,
    artist: &str,
    duration: Option<f64>,
    is_official_audio: bool,
    proxy: &ProxyState,
    perf: &PerfLogger,
) -> Option<CleanAudioResolution> {
    let orig_id = video_id.trim();
    if !is_valid_id(orig_id, 16) {
        return None;
    }
    if is_official_audio || is_topic_channel_name(artist) || is_official_audio_title(title) {
        return None;
    }

    let query = build_clean_track_query(title, artist);
    if query.chars().count() < 3 {
        return None;
    }

    let Ok(search_url) = Url::parse(INNERTUBE_SEARCH_URL) else {
        return None;
    };
    if proxy.verify_host_public(&search_url).await.is_err() {
        return None;
    }

    let t0 = Instant::now();
    let original = RawSearchHit {
        id: orig_id.to_string(),
        title: title.to_string(),
        channel: artist.to_string(),
        duration,
        view_count: None,
        is_live: false,
        is_topic_channel: false,
        is_verified_artist: false,
    };

    // Step 1: Search `"<query> audio"` first — if a verified `- Topic` / Official Audio exists,
    // we upgrade immediately in a single HTTP request!
    let audio_query = format!("{} audio", query);
    let audio_hits = innertube_search_once(&audio_query, 6, proxy)
        .await
        .unwrap_or_default();

    if let Some(choice) = SearchRanker::pick_official_audio_fast(&original, &audio_hits) {
        perf.log(
            "yt.native.discover_clean",
            &format!(
                "orig={} new={} reason=official_audio_fast ms={}",
                orig_id,
                choice.item.id,
                t0.elapsed().as_millis()
            ),
        );
        return Some(CleanAudioResolution {
            item: choice.item,
            upgraded: true,
            keep_original_mix_seed: false,
            rejected_karaoke: false,
            reason: "official_audio".to_string(),
        });
    }

    // Gentle pacing pause before the second InnerTube query so background upgrades never burst
    tokio::time::sleep(Duration::from_millis(150)).await;

    let lyric_suffix = if looks_spanish_music_query(&query) {
        "letra"
    } else {
        "lyrics"
    };
    let lyrics_query = format!("{} {}", query, lyric_suffix);
    let lyrics_hits = innertube_search_once(&lyrics_query, 6, proxy)
        .await
        .unwrap_or_default();

    if let Some(mut choice) =
        SearchRanker::pick_clean_audio_replacement(&original, &audio_hits, &lyrics_hits)
    {
        let keep_mix_seed = choice.reason == CleanAudioReason::LyricsClean;
        if keep_mix_seed {
            // Preserve the clean artist name from the original official recommendation rather than
            // replacing it with a random lyrics uploader channel name.
            let orig_artist_clean = strip_topic_suffix(artist).trim();
            if !orig_artist_clean.is_empty() && orig_artist_clean.to_lowercase() != "youtube" {
                choice.item.artist = orig_artist_clean.to_string();
            }
        }
        let reason_str = match choice.reason {
            CleanAudioReason::OfficialAudio => "official_audio",
            CleanAudioReason::LyricsClean => "lyrics_clean",
        };
        perf.log(
            "yt.native.discover_clean",
            &format!(
                "orig={} new={} reason={} ms={}",
                orig_id,
                choice.item.id,
                reason_str,
                t0.elapsed().as_millis()
            ),
        );
        return Some(CleanAudioResolution {
            item: choice.item,
            upgraded: true,
            keep_original_mix_seed: keep_mix_seed,
            rejected_karaoke: false,
            reason: reason_str.to_string(),
        });
    }

    // Metadata safety net: if we are keeping a non-Topic upload as-is, inspect its YouTube
    // videoDetails keywords to catch disguised karaoke tracks whose title only says "(Lyrics)"/"(Lirik)".
    if let Ok(player_url) = Url::parse(INNERTUBE_PLAYER_URL) {
        if proxy.verify_host_public(&player_url).await.is_ok() {
            if let Some(sample) = fetch_player_tag_sample(orig_id, proxy).await {
                if sample_has_karaoke_metadata(&sample) {
                    perf.log(
                        "yt.native.discover_clean",
                        &format!(
                            "orig={} rejected=metadata_karaoke ms={}",
                            orig_id,
                            t0.elapsed().as_millis()
                        ),
                    );
                    return Some(CleanAudioResolution {
                        item: SearchResultItem {
                            id: orig_id.to_string(),
                            title: title.to_string(),
                            artist: artist.to_string(),
                            duration,
                            source: "remote".to_string(),
                            target: format!("https://www.youtube.com/watch?v={}", orig_id),
                            is_official_audio: false,
                            is_live: false,
                        },
                        upgraded: false,
                        keep_original_mix_seed: false,
                        rejected_karaoke: true,
                        reason: "metadata_karaoke".to_string(),
                    });
                }
            }
        }
    }

    perf.log(
        "yt.native.discover_clean",
        &format!(
            "orig={} kept=original ms={}",
            orig_id,
            t0.elapsed().as_millis()
        ),
    );
    None
}

/// Fast native YouTube Radio Mix + Related discovery (~300-450 ms) via InnerTube /next,
/// supporting Strict mode (seed-anchored Mix + soft consensus tag boost + tag search backfill)
/// and Free mode (organic track-to-track radio drift).
#[allow(clippy::too_many_arguments)]
pub async fn fetch_related_music(
    seed_video_id: &str,
    anchor_video_id: Option<&str>,
    seed_duration: Option<f64>,
    seed_title: Option<&str>,
    seed_artist: Option<&str>,
    strict_mode: bool,
    tags: &[String],
    avoid_artists: &[String],
    recent_artists: &[String],
    exclude_ids: &[String],
    exclude_titles: &[String],
    limit: usize,
    proxy: &ProxyState,
    perf: &PerfLogger,
) -> Option<Vec<SearchResultItem>> {
    let seed_id = seed_video_id.trim();
    if !is_valid_id(seed_id, 16) {
        return None;
    }

    let t0 = Instant::now();
    let endpoint = Url::parse(INNERTUBE_NEXT_URL).ok()?;
    if proxy.verify_host_public(&endpoint).await.is_err() {
        return None;
    }

    let anchor_id = anchor_video_id
        .map(str::trim)
        .filter(|id| is_valid_id(id, 16) && *id != seed_id);

    let seed_is_anchor = strict_mode && anchor_id.is_none();

    // Optional parallel tag-guided search in Strict mode once the initial Mix starts getting consumed
    let tag_query = if strict_mode && !tags.is_empty() && exclude_ids.len() >= 4 {
        let top_tags: Vec<&str> = tags
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .take(3)
            .collect();
        if top_tags.is_empty() {
            None
        } else {
            Some(format!("{} music", top_tags.join(" ")))
        }
    } else {
        None
    };

    let (primary_res, anchor_res, tag_search_res) = tokio::join!(
        fetch_next_once(seed_id, seed_is_anchor, proxy),
        async {
            if strict_mode {
                if let Some(aid) = anchor_id {
                    return fetch_next_once(aid, true, proxy).await;
                }
            }
            None
        },
        async {
            if let Some(ref q) = tag_query {
                let Ok(su) = Url::parse(INNERTUBE_SEARCH_URL) else {
                    return None;
                };
                if proxy.verify_host_public(&su).await.is_err() {
                    return None;
                }
                return tokio::time::timeout(
                    DISCOVER_HTTP_TIMEOUT,
                    innertube_search_once(q, 10, proxy),
                )
                .await
                .ok()
                .flatten();
            }
            None
        }
    );

    let mut mix_hits = Vec::new();
    let mut sidebar_hits = Vec::new();

    if let Some((m, s)) = anchor_res {
        mix_hits.extend(m);
        sidebar_hits.extend(s);
    }
    if let Some((m, s)) = primary_res {
        mix_hits.extend(m);
        sidebar_hits.extend(s);
    }
    if let Some(raw_tag_hits) = tag_search_res {
        for (idx, h) in raw_tag_hits.into_iter().enumerate() {
            mix_hits.push(RelatedRawHit {
                id: h.id,
                title: h.title,
                channel: h.channel,
                duration: h.duration,
                is_live: h.is_live,
                is_topic_channel: h.is_topic_channel,
                is_verified_artist: h.is_verified_artist,
                view_count: h.view_count,
                from_mix: false,
                from_sidebar: false,
                from_anchor_mix: false,
                from_tag_search: true,
                mix_rank: 20 + idx,
            });
        }
    }

    if mix_hits.is_empty() && sidebar_hits.is_empty() {
        return None;
    }

    let excl_ids: HashSet<String> = exclude_ids.iter().cloned().collect();
    let safe_limit = limit.clamp(2, 20);
    let opts = DiscoverOptions {
        strict_mode,
        tags,
        avoid_artists,
        seed_title,
        seed_artist,
    };

    let curated = DiscoverRanker::curate(
        seed_id,
        seed_duration,
        recent_artists,
        &excl_ids,
        exclude_titles,
        mix_hits,
        sidebar_hits,
        safe_limit,
        &opts,
    );

    perf.log(
        "yt.native.discover",
        &format!(
            "seed={} strict={} tags={} results={} ms={}",
            seed_id,
            strict_mode,
            tags.len(),
            curated.len(),
            t0.elapsed().as_millis()
        ),
    );

    if curated.is_empty() {
        None
    } else {
        Some(curated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_youtube_duration_strings() {
        assert_eq!(parse_duration_text("3:42"), Some(222.0));
        assert_eq!(parse_duration_text("1:02:15"), Some(3735.0));
        assert_eq!(parse_duration_text("0:09"), Some(9.0));
        assert_eq!(parse_duration_text("LIVE"), None);
        assert_eq!(parse_duration_text(""), None);
    }

    #[test]
    fn cleans_lyric_tags_without_destroying_musical_info() {
        assert_eq!(
            clean_music_title("Coldplay - Yellow (Lyrics)"),
            "Coldplay - Yellow"
        );
        assert_eq!(
            clean_music_title("Soda Stereo - De Música Ligera [Official Lyric Video]"),
            "Soda Stereo - De Música Ligera"
        );
        assert_eq!(
            clean_music_title("Daft Punk - Instant Crush | Letra / Lyrics"),
            "Daft Punk - Instant Crush"
        );
        assert_eq!(
            clean_music_title("Nirvana - About A Girl (Acoustic) (Lyrics)"),
            "Nirvana - About A Girl (Acoustic)"
        );
        assert_eq!(
            clean_music_title("Queen - Bohemian Rhapsody (Live) [Letra]"),
            "Queen - Bohemian Rhapsody (Live)"
        );
        assert_eq!(clean_music_title("(Lyrics)"), "(Lyrics)");
    }

    #[test]
    fn detects_explicit_search_modifiers() {
        assert!(has_explicit_search_modifier("joe rogan podcast"));
        assert!(has_explicit_search_modifier("queen live aid"));
        assert!(has_explicit_search_modifier("cancion letra"));
        assert!(!has_explicit_search_modifier("pink floyd time"));
        assert!(!has_explicit_search_modifier("howard shore foundations of stone"));
    }

    #[test]
    fn parses_localized_view_counts() {
        assert_eq!(
            parse_view_count_text("45 M de visualizaciones"),
            Some(45_000_000)
        );
        assert_eq!(parse_view_count_text("1.2M views"), Some(1_200_000));
        assert_eq!(parse_view_count_text("340 K vistas"), Some(340_000));
        assert_eq!(parse_view_count_text("12,345 views"), Some(12_345));
        assert_eq!(parse_view_count_text("850 visualizaciones"), Some(850));
    }
}
