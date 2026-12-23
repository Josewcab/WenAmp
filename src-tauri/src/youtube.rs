use crate::perflog::PerfLogger;
use crate::proxy::ProxyState;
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
        .header(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        )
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

#[derive(Debug, Clone)]
struct RawSearchHit {
    id: String,
    title: String,
    channel: String,
    duration: Option<f64>,
    is_live: bool,
    is_topic_channel: bool,
    is_verified_artist: bool,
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
    for suffix in [" official lyric video", " lyric video", " official audio", " audio oficial", " lyrics", " letra"] {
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

fn is_topic_channel_name(channel: &str) -> bool {
    let lower = channel.trim().to_lowercase();
    lower.ends_with(" - topic") || lower.ends_with(" - tema")
}

fn is_official_audio_title(title: &str) -> bool {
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

fn is_strict_official_audio(hit: &RawSearchHit) -> bool {
    if hit.is_live {
        return false;
    }
    if hit.is_topic_channel {
        return true;
    }
    hit.is_verified_artist && is_official_audio_title(&hit.title)
}

fn hit_to_result(hit: &RawSearchHit, is_official_audio: bool, clean_title: bool) -> SearchResultItem {
    let title = if clean_title {
        clean_music_title(&hit.title)
    } else {
        hit.title.trim().to_string()
    };
    SearchResultItem {
        id: hit.id.clone(),
        title,
        artist: hit.channel.clone(),
        duration: hit.duration,
        source: "remote".to_string(),
        target: format!("https://www.youtube.com/watch?v={}", hit.id),
        is_official_audio,
        is_live: hit.is_live,
    }
}

fn strip_topic_suffix(channel: &str) -> &str {
    let trimmed = channel.trim();
    for suffix in [" - Topic", " - topic", " - Tema", " - tema"] {
        if let Some(prefix) = trimmed.strip_suffix(suffix) {
            return prefix.trim();
        }
    }
    trimmed
}

fn song_identity_tokens(hit: &RawSearchHit) -> HashSet<String> {
    const STOP: &[&str] = &[
        "the", "a", "an", "of", "to", "in", "on", "at", "by", "for", "and", "or",
        "el", "la", "los", "las", "de", "del", "en", "y", "con", "por", "para",
        "official", "oficial", "video", "music", "audio", "lyrics", "lyric",
        "letra", "letras", "hd", "hq", "4k", "vevo", "topic", "tema", "records",
        "channel", "tv", "mv", "visualizer",
    ];
    let clean_t = clean_music_title(&hit.title);
    let clean_c = strip_topic_suffix(&hit.channel);
    // Include channel tokens only for Topic/Artist channels so random fan channels ("7clouds")
    // don't pollute song identity matching.
    let combined = if hit.is_topic_channel || hit.is_verified_artist {
        format!("{} {}", clean_t, clean_c)
    } else {
        clean_t
    };

    combined
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 2 && !STOP.contains(w))
        .map(|w| w.to_string())
        .collect()
}

fn title_only_tokens(hit: &RawSearchHit) -> HashSet<String> {
    const STOP: &[&str] = &[
        "the", "a", "an", "of", "to", "in", "on", "at", "by", "for", "and", "or",
        "el", "la", "los", "las", "de", "del", "en", "y", "con", "por", "para",
        "official", "oficial", "video", "music", "audio", "lyrics", "lyric",
        "letra", "letras", "hd", "hq", "4k", "mv", "visualizer",
    ];
    clean_music_title(&hit.title)
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 2 && !STOP.contains(w))
        .map(|w| w.to_string())
        .collect()
}

fn are_same_song(a: &RawSearchHit, b: &RawSearchHit) -> bool {
    if a.id == b.id {
        return true;
    }
    let ta = song_identity_tokens(a);
    let tb = song_identity_tokens(b);
    if ta.is_empty() || tb.is_empty() {
        return false;
    }
    let inter = ta.intersection(&tb).count();
    let min_len = ta.len().min(tb.len());
    if min_len >= 2 && inter * 4 >= min_len * 3 {
        return true;
    }
    // Single-word song titles (e.g. "Hello" by Adele - Topic vs "Adele - Hello" by 7clouds)
    let title_a = title_only_tokens(a);
    let title_b = title_only_tokens(b);
    if title_a.len() == 1 && !title_b.is_empty() {
        let only = title_a.iter().next().unwrap();
        if title_b.contains(only) {
            let chan_a: HashSet<String> = strip_topic_suffix(&a.channel)
                .to_lowercase()
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| w.chars().count() >= 2)
                .map(|w| w.to_string())
                .collect();
            if chan_a.iter().any(|cw| tb.contains(cw)) {
                return true;
            }
        }
    }
    if title_b.len() == 1 && !title_a.is_empty() {
        let only = title_b.iter().next().unwrap();
        if title_a.contains(only) {
            let chan_b: HashSet<String> = strip_topic_suffix(&b.channel)
                .to_lowercase()
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| w.chars().count() >= 2)
                .map(|w| w.to_string())
                .collect();
            if chan_b.iter().any(|cw| ta.contains(cw)) {
                return true;
            }
        }
    }
    false
}

/// Computes reference duration for a song cluster:
/// 1. Official Audio (- Topic / Verified Artist Official Audio) duration if present (exact master).
/// 2. Otherwise mode in 5-second buckets among non-live cluster members (immune to +20s outros & loops).
fn cluster_reference_duration(members: &[&RawSearchHit]) -> Option<f64> {
    if let Some(d) = members
        .iter()
        .find(|h| is_strict_official_audio(h) && h.duration.is_some())
        .and_then(|h| h.duration)
    {
        return Some(d);
    }

    let durs: Vec<f64> = members
        .iter()
        .filter(|h| !h.is_live)
        .filter_map(|h| h.duration)
        .filter(|&d| d >= 30.0)
        .collect();
    if durs.len() < 2 {
        return None;
    }

    // Group into 5-second buckets and find the modal bucket (ties broken toward tighter/shorter clean duration)
    let mut buckets: HashMap<i64, Vec<f64>> = HashMap::new();
    for d in &durs {
        let key = (d / 5.0).round() as i64;
        buckets.entry(key).or_default().push(*d);
    }
    let best_bucket = buckets
        .into_iter()
        .max_by(|(ka, va), (kb, vb)| va.len().cmp(&vb.len()).then_with(|| kb.cmp(ka)))?;

    // Require at least 2 agreeing hits for a trustworthy mode
    if best_bucket.1.len() < 2 {
        return None;
    }
    let mut vals = best_bucket.1;
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Some(vals[vals.len() / 2])
}

/// Ranks candidates within a lyrics/letra bucket so clean versions (close to their own song's
/// Official Audio or modal duration) outrank uploads with "+20s subscribe outros" or sped-up edits,
/// WITHOUT penalizing distinct homonymous songs (e.g. Limp Bizkit "Rollin'" vs Adele "Rolling in the Deep").
fn rank_candidates_by_duration<'a>(
    candidates: &'a [RawSearchHit],
    all_pool: &[&RawSearchHit],
) -> Vec<&'a RawSearchHit> {
    let mut scored: Vec<(i32, usize, &'a RawSearchHit)> = candidates
        .iter()
        .enumerate()
        .map(|(idx, hit)| {
            // Preserve YouTube's natural relevance ordering as baseline
            let mut score: i32 = 100 - (idx as i32) * 8;
            if let Some(dur) = hit.duration {
                let cluster: Vec<&RawSearchHit> = all_pool
                    .iter()
                    .copied()
                    .filter(|other| are_same_song(hit, other))
                    .collect();
                if let Some(ref_dur) = cluster_reference_duration(&cluster) {
                    let delta = dur - ref_dur;
                    let abs_delta = delta.abs();
                    if abs_delta <= 6.0 {
                        score += 40;
                    } else if abs_delta <= 12.0 {
                        score += 15;
                    } else if delta > 25.0 {
                        // Strong signal of long outro ("subscribe!") or music-video intro
                        score -= 45;
                    } else if delta > 12.0 {
                        score -= 25;
                    } else if delta < -12.0 {
                        // Likely sped-up or cut version
                        score -= 35;
                    }
                }
            }
            if is_strict_official_audio(hit) {
                score += 20;
            }
            (score, idx, hit)
        })
        .collect();

    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    scored.into_iter().map(|(_, _, h)| h).collect()
}

/// Composes the curated music-first result list:
/// - Artist search (2+ distinct Official Audio songs found):
///   up to 3 distinct Official Audio songs + 1 lyrics + 1 letra + 1 raw (all tagged accurately).
/// - Song / homonymous / general search:
///   [Optional 1 Official Audio] + [up to 2 duration-ranked lyrics] + [up to 2 duration-ranked letra]
///   + [1 raw unaltered], strictly deduplicated by videoId and with honest Official Audio badges on all rows.
fn compose_curated_results(
    audio_hits: &[RawSearchHit],
    lyrics_hits: &[RawSearchHit],
    letra_hits: &[RawSearchHit],
    raw_hits: &[RawSearchHit],
) -> Vec<SearchResultItem> {
    let mut out = Vec::with_capacity(6);
    let mut seen: HashSet<String> = HashSet::new();

    let mut all_pool: Vec<&RawSearchHit> = Vec::new();
    let mut pool_ids: HashSet<&str> = HashSet::new();
    for hit in audio_hits
        .iter()
        .chain(lyrics_hits.iter())
        .chain(letra_hits.iter())
        .chain(raw_hits.iter())
    {
        if pool_ids.insert(hit.id.as_str()) {
            all_pool.push(hit);
        }
    }

    // Collect distinct Official Audio songs (prefer Topic channels first, then verified artist audio)
    let mut distinct_officials: Vec<&RawSearchHit> = Vec::new();
    for hit in audio_hits
        .iter()
        .filter(|h| !h.is_live && h.is_topic_channel)
        .chain(raw_hits.iter().filter(|h| !h.is_live && h.is_topic_channel))
        .chain(audio_hits.iter().filter(|h| is_strict_official_audio(h)))
        .chain(raw_hits.iter().filter(|h| is_strict_official_audio(h)))
    {
        if distinct_officials.iter().any(|existing| are_same_song(existing, hit)) {
            continue;
        }
        distinct_officials.push(hit);
        if distinct_officials.len() >= 3 {
            break;
        }
    }

    let ranked_lyrics = rank_candidates_by_duration(lyrics_hits, &all_pool);
    let ranked_letra = rank_candidates_by_duration(letra_hits, &all_pool);

    if distinct_officials.len() >= 2 {
        // Artist-style search: surface up to 3 distinct Official Audio tracks first,
        // then 1 lyrics + 1 letra + 1 raw for breadth & discovery.
        for hit in distinct_officials {
            if seen.insert(hit.id.clone()) {
                out.push(hit_to_result(hit, true, true));
            }
        }
        for hit in ranked_lyrics {
            if !hit.is_live && seen.insert(hit.id.clone()) {
                out.push(hit_to_result(hit, is_strict_official_audio(hit), true));
                break;
            }
        }
        for hit in ranked_letra {
            if !hit.is_live && seen.insert(hit.id.clone()) {
                out.push(hit_to_result(hit, is_strict_official_audio(hit), true));
                break;
            }
        }
        for hit in raw_hits {
            if out.len() >= 6 {
                break;
            }
            if seen.insert(hit.id.clone()) {
                out.push(hit_to_result(hit, is_strict_official_audio(hit), false));
                break;
            }
        }
        return out;
    }

    // Standard song / homonymous / podcast search:
    // 1. Official Audio (0 or 1)
    if let Some(hit) = distinct_officials.into_iter().next() {
        if seen.insert(hit.id.clone()) {
            out.push(hit_to_result(hit, true, true));
        }
    }

    // 2. Up to 2 duration-ranked "lyrics" results
    let mut lyrics_added = 0usize;
    for hit in ranked_lyrics {
        if lyrics_added >= 2 {
            break;
        }
        if hit.is_live {
            continue;
        }
        if seen.insert(hit.id.clone()) {
            out.push(hit_to_result(hit, is_strict_official_audio(hit), true));
            lyrics_added += 1;
        }
    }

    // 3. Up to 2 duration-ranked "letra" results
    let mut letra_added = 0usize;
    for hit in ranked_letra {
        if letra_added >= 2 {
            break;
        }
        if hit.is_live {
            continue;
        }
        if seen.insert(hit.id.clone()) {
            out.push(hit_to_result(hit, is_strict_official_audio(hit), true));
            letra_added += 1;
        }
    }

    // 4. 1 raw unaltered result (ideal for podcasts, speeches, interviews, or original upload)
    for hit in raw_hits {
        if seen.insert(hit.id.clone()) {
            out.push(hit_to_result(hit, is_strict_official_audio(hit), false));
            break;
        }
    }

    out
}

fn compose_direct_results(raw_hits: &[RawSearchHit], max_items: usize) -> Vec<SearchResultItem> {
    let mut out = Vec::with_capacity(max_items);
    let mut seen: HashSet<String> = HashSet::new();

    // Surface any authentic Official Audio hits first (can be multiple for artist queries!)
    for hit in raw_hits
        .iter()
        .filter(|h| !h.is_live && h.is_topic_channel)
        .chain(raw_hits.iter().filter(|h| is_strict_official_audio(h)))
    {
        if out.len() >= max_items {
            break;
        }
        if seen.insert(hit.id.clone()) {
            out.push(hit_to_result(hit, true, true));
        }
    }

    for hit in raw_hits {
        if out.len() >= max_items {
            break;
        }
        if seen.insert(hit.id.clone()) {
            out.push(hit_to_result(hit, is_strict_official_audio(hit), false));
        }
    }

    out
}

fn collect_search_renderers(val: &Value, out: &mut Vec<RawSearchHit>, seen: &mut HashSet<String>, cap: usize) {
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

/// Fast native YouTube search (~300-450 ms) running curated music queries in parallel via InnerTube.
/// Returns None if InnerTube fails or yields 0 hits so the caller can escalate to yt-dlp fallback.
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
        compose_direct_results(&raw_hits, 6)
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

        compose_curated_results(&audio_hits, &lyrics_hits, &letra_hits, &raw_hits)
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

#[derive(Debug, Clone)]
struct RelatedRawHit {
    id: String,
    title: String,
    channel: String,
    duration: Option<f64>,
    is_live: bool,
    is_topic_channel: bool,
    is_verified_artist: bool,
    view_count: Option<u64>,
    from_mix: bool,
    from_sidebar: bool,
    mix_rank: usize,
}

/// Parses localized YouTube view count strings ("45 M de visualizaciones", "1.2M views",
/// "340 K vistas", "12,345 views", "850 views") into an approximate integer count.
pub fn parse_view_count_text(raw: &str) -> Option<u64> {
    let lower = raw.trim().to_lowercase();
    if lower.is_empty() {
        return None;
    }
    // Extract the leading numeric token (digits with optional decimal/thousands separators)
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
        // Plain integer with thousands separators like "12,345" or "12.345"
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

/// Rejects typical non-music / low-quality upload noise from Discover recommendations.
pub fn is_non_music_junk_title(title: &str, allow_long_form: bool) -> bool {
    let lower = title.to_lowercase();
    const JUNK_PHRASES: &[&str] = &[
        "reaction",
        "reacción",
        "reaccion",
        "tutorial",
        "karaoke",
        "how to play",
        "guitar lesson",
        "piano lesson",
        "drum lesson",
        "vocal coach",
        "behind the scenes",
        "making of",
        "interview",
        "entrevista",
        "album review",
        "track review",
        "top 10",
        "top 20",
        "full album",
        "álbum completo",
        "album completo",
        "1 hour",
        "1 hora",
        "2 hours",
        "3 hours",
        "10 hours",
        "sped up",
        "speed up",
        "slowed + reverb",
        "slowed and reverb",
        "nightcore",
        "8d audio",
        "8d music",
        "megamix",
        "nonstop mix",
        "non-stop mix",
        "playlist mix",
    ];
    if JUNK_PHRASES.iter().any(|p| lower.contains(p)) {
        return true;
    }
    if !allow_long_form && (lower.contains("podcast") || lower.contains("audiobook")) {
        return true;
    }
    false
}

/// Extracts canonical song tokens (stripping MV/Visualizer/Official/Choreography noise while
/// preserving numbers & percentages like "0%"), used to catch duplicate versions of the same song.
fn canonical_song_tokens(raw_title: &str) -> HashSet<String> {
    const NOISE: &[&str] = &[
        "official",
        "oficial",
        "mv",
        "music",
        "video",
        "videoclip",
        "visualizer",
        "visualiser",
        "debut",
        "audio",
        "lyric",
        "lyrics",
        "letra",
        "letras",
        "choreography",
        "performance",
        "dance",
        "practice",
        "ver",
        "version",
        "versión",
        "hd",
        "hq",
        "4k",
        "live",
        "teaser",
        "clip",
        "short",
        "full",
        "sub",
        "subs",
        "espanol",
        "español",
        "spanish",
        "english",
        "feat",
        "ft",
        "featuring",
        "prod",
        "remastered",
        "remaster",
        "the",
        "a",
        "an",
        "el",
        "la",
        "los",
        "las",
        "de",
        "del",
        "of",
        "by",
        "x",
        "y",
        "and",
    ];

    let cleaned = clean_music_title(raw_title).to_lowercase();
    let mut tokens = HashSet::new();
    let mut buf = String::new();

    let flush = |b: &mut String, out: &mut HashSet<String>| {
        let tok = b.trim_matches('%').to_string();
        let raw_tok = b.clone();
        b.clear();
        if tok.is_empty() {
            return;
        }
        // Keep tokens with >= 2 chars OR numeric/percentage titles like "0%" / "7"
        let has_digit = tok.chars().any(|c| c.is_ascii_digit());
        if !has_digit && tok.chars().count() < 2 {
            return;
        }
        if NOISE.contains(&tok.as_str()) {
            return;
        }
        if raw_tok.ends_with('%') && has_digit {
            out.insert(raw_tok);
        } else {
            out.insert(tok);
        }
    };

    for ch in cleaned.chars() {
        if ch.is_alphanumeric() || ch == '%' {
            buf.push(ch);
        } else {
            flush(&mut buf, &mut tokens);
        }
    }
    flush(&mut buf, &mut tokens);
    tokens
}

/// Extracts just the quoted or post-dash song name tokens when present, helping distinguish
/// "SANTOS BRAVOS - ORIGAMI" from "SANTOS BRAVOS - MHM" while matching "ORIGAMI" with "ORIGAMI OFFICIAL MV".
fn core_title_part(raw_title: &str) -> String {
    // Check quoted song title first (e.g. SANTOS BRAVOS "0%" DEBUT VISUALIZER -> 0%)
    for (open, close) in [('"', '"'), ('“', '”'), ('\'', '\''), ('‘', '’'), ('«', '»')] {
        if let Some(start) = raw_title.find(open) {
            let rest = &raw_title[start + open.len_utf8()..];
            if let Some(end) = rest.find(close) {
                let inside = rest[..end].trim();
                if !inside.is_empty() && inside.len() <= 60 {
                    return inside.to_string();
                }
            }
        }
    }
    // Otherwise prefer the part after " - " if present (Artist - Song)
    for sep in [" - ", " — ", " – "] {
        if let Some((_, right)) = raw_title.split_once(sep) {
            let trimmed = right.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    raw_title.to_string()
}

pub fn are_discover_duplicate_titles(title_a: &str, title_b: &str) -> bool {
    let ta = canonical_song_tokens(title_a);
    let tb = canonical_song_tokens(title_b);
    if ta.is_empty() || tb.is_empty() {
        return false;
    }
    // Exact canonical token equality (e.g. `SANTOS BRAVOS "0%" DEBUT VISUALIZER` == `SANTOS BRAVOS “0%” Official MV`)
    if ta == tb {
        return true;
    }
    // Core song part match + shared artist/context token (e.g. `SANTOS BRAVOS - ORIGAMI` vs `SANTOS BRAVOS x &TEAM - “ORIGAMI” OFFICIAL MV`)
    let core_a = canonical_song_tokens(&core_title_part(title_a));
    let core_b = canonical_song_tokens(&core_title_part(title_b));
    if !core_a.is_empty() && core_a == core_b {
        let shared_all = ta.intersection(&tb).count();
        if shared_all > core_a.len() || core_a.len() >= 2 {
            return true;
        }
    }
    // Strong subset match only when both share the core song part (prevents matching two different songs by the same artist)
    if !core_a.is_empty() && !core_b.is_empty() {
        let core_inter = core_a.intersection(&core_b).count();
        let core_min = core_a.len().min(core_b.len());
        if core_inter == core_min {
            let all_inter = ta.intersection(&tb).count();
            let all_min = ta.len().min(tb.len());
            if all_min >= 2 && all_inter * 4 >= all_min * 3 {
                return true;
            }
        }
    }
    false
}

/// Extracts normalized artist/collaborator keys from BOTH channel (handling "HYBE LABELS y SANTOS BRAVOS",
/// "HYBE LABELS y 2 más", "- Topic") and title prefix ("ARTIST - Song" / `ARTIST "Song"`).
fn extract_artist_keys(channel: &str, title: &str) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    let mut push_key = |raw: &str| {
        let clean = strip_topic_suffix(raw)
            .to_lowercase()
            .replace("vevo", "")
            .replace("official", "")
            .replace("oficial", "")
            .trim()
            .to_string();
        if clean.len() < 2
            || clean.ends_with(" más")
            || clean.ends_with(" mas")
            || clean.ends_with(" more")
            || clean.chars().all(|c| c.is_ascii_digit() || c.is_whitespace())
        {
            return;
        }
        if !keys.contains(&clean) {
            keys.push(clean);
        }
    };

    // Split YouTube collaborator channels ("HYBE LABELS y SANTOS BRAVOS", "Artist A & Artist B")
    let chan_norm = strip_topic_suffix(channel);
    let mut split_found = false;
    for sep in [" y ", " and ", " & ", ", ", " x ", " X "] {
        if chan_norm.contains(sep) {
            split_found = true;
            for part in chan_norm.split(sep) {
                push_key(part);
            }
        }
    }
    if !split_found {
        push_key(chan_norm);
    }

    // Also inspect title lead before " - " or before opening quote (e.g. `SANTOS BRAVOS "0%" ...`)
    if let Some((lead, _)) = title.split_once(" - ") {
        for sep in [" x ", " X ", " & ", " feat. ", " ft. "] {
            if lead.contains(sep) {
                for part in lead.split(sep) {
                    push_key(part);
                }
            }
        }
        push_key(lead);
    } else {
        for q in ['"', '“', '\''] {
            if let Some(pos) = title.find(q) {
                let lead = title[..pos].trim();
                if lead.len() >= 2 && lead.len() <= 40 {
                    push_key(lead);
                }
                break;
            }
        }
    }

    keys
}

fn artists_overlap(a: &[String], b: &[String]) -> bool {
    a.iter().any(|ka| {
        b.iter()
            .any(|kb| ka == kb || (ka.len() >= 4 && kb.len() >= 4 && (ka.contains(kb.as_str()) || kb.contains(ka.as_str()))))
    })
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

fn curate_related_tracks(
    seed_id: &str,
    seed_duration: Option<f64>,
    recent_artists: &[String],
    exclude_ids: &HashSet<String>,
    exclude_titles: &[String],
    mix_hits: Vec<RelatedRawHit>,
    sidebar_hits: Vec<RelatedRawHit>,
    limit: usize,
) -> Vec<SearchResultItem> {
    let allow_long_form = seed_duration.map(|d| d > 600.0).unwrap_or(false);
    let min_dur = 90.0_f64;
    let max_dur = if allow_long_form {
        (seed_duration.unwrap_or(900.0) * 2.5).max(3600.0)
    } else {
        600.0_f64
    };

    // Merge mix + sidebar hits by videoId (keeping Mix affinity + Sidebar view counts/badges)
    let mut merged: HashMap<String, RelatedRawHit> = HashMap::new();
    for hit in mix_hits {
        merged.entry(hit.id.clone()).or_insert(hit);
    }
    for hit in sidebar_hits {
        if let Some(existing) = merged.get_mut(&hit.id) {
            existing.from_sidebar = true;
            if existing.view_count.is_none() {
                existing.view_count = hit.view_count;
            }
            if hit.is_verified_artist {
                existing.is_verified_artist = true;
            }
            if existing.duration.is_none() {
                existing.duration = hit.duration;
            }
        } else {
            merged.insert(hit.id.clone(), hit);
        }
    }

    let mut scored: Vec<(i32, RelatedRawHit)> = Vec::new();
    for hit in merged.into_values() {
        if hit.id == seed_id || exclude_ids.contains(&hit.id) {
            continue;
        }
        if hit.is_live {
            continue;
        }
        if is_non_music_junk_title(&hit.title, allow_long_form) {
            continue;
        }
        if let Some(dur) = hit.duration {
            if dur < min_dur || dur > max_dur {
                continue;
            }
        }
        if exclude_titles
            .iter()
            .any(|ex| are_discover_duplicate_titles(&hit.title, ex))
        {
            continue;
        }

        let mut score: i32 = 0;
        if hit.from_mix {
            score += 90 - (hit.mix_rank.min(25) as i32) * 2;
        } else {
            score += 40;
        }
        if hit.from_mix && hit.from_sidebar {
            score += 20;
        }
        if hit.is_topic_channel {
            score += 35;
        }
        if hit.is_verified_artist {
            score += 25;
        }
        let lower_t = hit.title.to_lowercase();
        if lower_t.contains("choreography")
            || lower_t.contains("dance practice")
            || lower_t.contains("official mv")
            || lower_t.contains("official music video")
        {
            score -= 14;
        }
        if let Some(views) = hit.view_count {
            if views >= 1_000_000 {
                score += 22;
            } else if views >= 100_000 {
                score += 12;
            } else if views < 5_000 && !hit.is_topic_channel && !hit.is_verified_artist {
                score -= 45;
            }
        }
        scored.push((score, hit));
    }

    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.mix_rank.cmp(&b.1.mix_rank)));

    // Deduplicate alternate versions of the same song ("0% DEBUT VISUALIZER" vs "0% Official MV", "ORIGAMI" vs "ORIGAMI OFFICIAL MV")
    let mut unique_pool: Vec<RelatedRawHit> = Vec::with_capacity(scored.len());
    for (_, hit) in scored {
        if unique_pool
            .iter()
            .any(|kept| are_discover_duplicate_titles(&kept.title, &hit.title))
        {
            continue;
        }
        unique_pool.push(hit);
    }

    // Artist cooldown scheduling: require at least 2 tracks by other artists before repeating an artist
    // (including the seed track, collaborator labels, and recent tracks already at the tail of Discover).
    let mut selected: Vec<SearchResultItem> = Vec::with_capacity(limit);
    let mut recent_window: Vec<Vec<String>> = recent_artists
        .iter()
        .map(|entry| {
            let (ch, ti) = entry.split_once("||").unwrap_or((entry.as_str(), ""));
            extract_artist_keys(ch, ti)
        })
        .filter(|keys| !keys.is_empty())
        .collect();
    if recent_window.len() > 2 {
        recent_window = recent_window.split_off(recent_window.len() - 2);
    }

    let push_item = |hit: &RelatedRawHit, out: &mut Vec<SearchResultItem>| {
        let is_official = !hit.is_live
            && (hit.is_topic_channel
                || (hit.is_verified_artist && is_official_audio_title(&hit.title)));
        out.push(SearchResultItem {
            id: hit.id.clone(),
            title: clean_music_title(&hit.title),
            artist: hit.channel.clone(),
            duration: hit.duration,
            source: "remote".to_string(),
            target: format!("https://www.youtube.com/watch?v={}", hit.id),
            is_official_audio: is_official,
            is_live: hit.is_live,
        });
    };

    while selected.len() < limit && !unique_pool.is_empty() {
        // First try strict 2-song cooldown, then 1-song cooldown, then best remaining only if unavoidable
        let pick_idx = unique_pool
            .iter()
            .position(|h| {
                let keys = extract_artist_keys(&h.channel, &h.title);
                keys.is_empty() || !recent_window.iter().any(|r| artists_overlap(r, &keys))
            })
            .or_else(|| {
                unique_pool.iter().position(|h| {
                    let keys = extract_artist_keys(&h.channel, &h.title);
                    keys.is_empty()
                        || recent_window
                            .last()
                            .map(|last| !artists_overlap(last, &keys))
                            .unwrap_or(true)
                })
            })
            .unwrap_or(0);

        let chosen = unique_pool.remove(pick_idx);
        let keys = extract_artist_keys(&chosen.channel, &chosen.title);
        if !keys.is_empty() {
            recent_window.push(keys);
            if recent_window.len() > 2 {
                recent_window.remove(0);
            }
        }
        push_item(&chosen, &mut selected);
    }

    selected
}

/// Fast native YouTube Radio Mix + Related discovery (~300-450 ms) via InnerTube /next.
pub async fn fetch_related_music(
    seed_video_id: &str,
    seed_duration: Option<f64>,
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

    let body = json!({
        "videoId": seed_id,
        "playlistId": format!("RD{}", seed_id),
        "context": {
            "client": web_browse_context()
        }
    });
    let body_bytes = serde_json::to_vec(&body).ok()?;

    let resp = tokio::time::timeout(
        SEARCH_HTTP_TIMEOUT,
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

    let resp_bytes = tokio::time::timeout(SEARCH_HTTP_TIMEOUT, resp.bytes())
        .await
        .ok()?
        .ok()?;
    let json: Value = serde_json::from_slice(&resp_bytes).ok()?;

    let mut mix_hits = Vec::new();
    let mut sidebar_hits = Vec::new();
    collect_next_renderers(&json, &mut mix_hits, &mut sidebar_hits);

    let excl_ids: HashSet<String> = exclude_ids.iter().cloned().collect();

    let safe_limit = limit.clamp(2, 20);
    let curated = curate_related_tracks(
        seed_id,
        seed_duration,
        recent_artists,
        &excl_ids,
        exclude_titles,
        mix_hits,
        sidebar_hits,
        safe_limit,
    );

    perf.log(
        "yt.native.discover",
        &format!(
            "seed={} results={} ms={}",
            seed_id,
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

    fn mk_hit(
        id: &str,
        title: &str,
        channel: &str,
        dur: Option<f64>,
        topic: bool,
        verified_artist: bool,
    ) -> RawSearchHit {
        RawSearchHit {
            id: id.to_string(),
            title: title.to_string(),
            channel: channel.to_string(),
            duration: dur,
            is_live: false,
            is_topic_channel: topic,
            is_verified_artist: verified_artist,
        }
    }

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
        assert_eq!(
            clean_music_title("(Lyrics)"),
            "(Lyrics)"
        );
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
    fn composes_official_plus_2_lyrics_plus_2_letra_plus_1_raw_deduped() {
        let audio = vec![
            mk_hit("off11111111", "Time", "Pink Floyd - Topic", Some(413.0), true, false),
        ];
        let lyrics = vec![
            mk_hit("off11111111", "Time", "Pink Floyd - Topic", Some(413.0), true, false),
            mk_hit("lyr11111111", "Pink Floyd - Time (Lyrics)", "7clouds", Some(414.0), false, false),
            mk_hit("lyr22222222", "Time [Official Lyric Video]", "LyricVibes", Some(410.0), false, false),
        ];
        let letra = vec![
            mk_hit("lyr11111111", "Pink Floyd - Time (Lyrics)", "7clouds", Some(414.0), false, false),
            mk_hit("let11111111", "Pink Floyd - Time (Letra)", "SubEsp", Some(412.0), false, false),
            mk_hit("let22222222", "Time | Letra Español", "MusicaLetras", Some(415.0), false, false),
        ];
        let raw = vec![
            mk_hit("off11111111", "Time", "Pink Floyd - Topic", Some(413.0), true, false),
            mk_hit("raw11111111", "Pink Floyd - Time (Official Music Video)", "Pink Floyd", Some(425.0), false, true),
        ];

        let res = compose_curated_results(&audio, &lyrics, &letra, &raw);
        assert_eq!(res.len(), 6);
        assert_eq!(res[0].id, "off11111111");
        assert!(res[0].is_official_audio);
        assert_eq!(res[1].id, "lyr11111111");
        assert_eq!(res[1].title, "Pink Floyd - Time");
        assert_eq!(res[2].id, "lyr22222222");
        assert_eq!(res[2].title, "Time");
        assert_eq!(res[3].id, "let11111111");
        assert_eq!(res[4].id, "let22222222");
        assert_eq!(res[5].id, "raw11111111");
        assert_eq!(res[5].title, "Pink Floyd - Time (Official Music Video)");
    }

    #[test]
    fn omits_official_slot_when_none_present() {
        let audio = vec![
            mk_hit("fan11111111", "Some Podcast Ep 1", "PodcastChannel", Some(3600.0), false, false),
        ];
        let lyrics = vec![
            mk_hit("lyr11111111", "Podcast Clip (Lyrics)", "ClipChan", Some(120.0), false, false),
        ];
        let letra = vec![];
        let raw = vec![
            mk_hit("raw11111111", "Some Podcast Full Episode", "PodcastChannel", Some(3600.0), false, false),
        ];

        let res = compose_curated_results(&audio, &lyrics, &letra, &raw);
        assert_eq!(res.len(), 2);
        assert!(!res[0].is_official_audio);
        assert_eq!(res[0].id, "lyr11111111");
        assert_eq!(res[1].id, "raw11111111");
    }

    #[test]
    fn artist_search_tags_multiple_official_audio_tracks() {
        let audio = vec![
            mk_hit("ade11111111", "Hello", "Adele - Topic", Some(295.0), true, false),
            mk_hit("ade22222222", "Rolling in the Deep", "Adele - Topic", Some(228.0), true, false),
            mk_hit("ade33333333", "Someone Like You", "Adele - Topic", Some(285.0), true, false),
        ];
        let lyrics = vec![
            mk_hit("lyr11111111", "Adele - Set Fire to the Rain (Lyrics)", "7clouds", Some(242.0), false, false),
        ];
        let letra = vec![
            mk_hit("let11111111", "Adele - Easy On Me (Letra)", "SubEsp", Some(224.0), false, false),
        ];
        let raw = vec![
            mk_hit("raw11111111", "Adele - Hello (Official Music Video)", "Adele", Some(366.0), false, true),
        ];

        let res = compose_curated_results(&audio, &lyrics, &letra, &raw);
        assert_eq!(res.len(), 6);
        assert!(res[0].is_official_audio);
        assert!(res[1].is_official_audio);
        assert!(res[2].is_official_audio);
        assert!(!res[3].is_official_audio);
        assert!(!res[4].is_official_audio);
        assert!(!res[5].is_official_audio);
    }

    #[test]
    fn ranks_clean_lyrics_above_outro_padded_uploads_without_hurting_homonyms() {
        // Adele - Rolling in the Deep master is 228s; lyrics[0] has +28s subscribe outro, lyrics[2] is clean 229s.
        // Limp Bizkit - Rollin' (213s) is a distinct homonymous song and must NOT be penalized against Adele!
        let audio = vec![
            mk_hit("ade11111111", "Rolling in the Deep", "Adele - Topic", Some(228.0), true, false),
        ];
        let lyrics = vec![
            mk_hit("outro111111", "Adele - Rolling in the Deep (Lyrics)", "OutroChannel", Some(256.0), false, false),
            mk_hit("limp1111111", "Limp Bizkit - Rollin' (Lyrics)", "RockLyrics", Some(213.0), false, false),
            mk_hit("clean111111", "Adele - Rolling in the Deep (Lyrics)", "CleanLyrics", Some(229.0), false, false),
        ];
        let letra = vec![];
        let raw = vec![];

        let res = compose_curated_results(&audio, &lyrics, &letra, &raw);
        assert_eq!(res.len(), 3);
        assert_eq!(res[0].id, "ade11111111");
        // Clean Adele (229s) and distinct Limp Bizkit (213s) beat the +28s outro upload (256s)!
        let picked_ids: Vec<&str> = res[1..].iter().map(|r| r.id.as_str()).collect();
        assert!(picked_ids.contains(&"clean111111"));
        assert!(picked_ids.contains(&"limp1111111"));
        assert!(!picked_ids.contains(&"outro111111"));
    }

    #[test]
    fn parses_localized_view_counts() {
        assert_eq!(parse_view_count_text("45 M de visualizaciones"), Some(45_000_000));
        assert_eq!(parse_view_count_text("1.2M views"), Some(1_200_000));
        assert_eq!(parse_view_count_text("340 K vistas"), Some(340_000));
        assert_eq!(parse_view_count_text("12,345 views"), Some(12_345));
        assert_eq!(parse_view_count_text("850 visualizaciones"), Some(850));
    }

    #[test]
    fn filters_non_music_junk_and_enforces_discover_quality_and_diversity() {
        let mix = vec![
            RelatedRawHit {
                id: "seed0000000".into(),
                title: "Seed Song".into(),
                channel: "BandA - Topic".into(),
                duration: Some(220.0),
                is_live: false,
                is_topic_channel: true,
                is_verified_artist: false,
                view_count: None,
                from_mix: true,
                from_sidebar: false,
                mix_rank: 0,
            },
            RelatedRawHit {
                id: "junk1111111".into(),
                title: "BandA - Song REACTION & Review".into(),
                channel: "ReactorGuy".into(),
                duration: Some(300.0),
                is_live: false,
                is_topic_channel: false,
                is_verified_artist: false,
                view_count: Some(500_000),
                from_mix: true,
                from_sidebar: false,
                mix_rank: 1,
            },
            RelatedRawHit {
                id: "long1111111".into(),
                title: "1 Hour Classic Rock Mix".into(),
                channel: "MixChannel".into(),
                duration: Some(3600.0),
                is_live: false,
                is_topic_channel: false,
                is_verified_artist: false,
                view_count: Some(2_000_000),
                from_mix: true,
                from_sidebar: false,
                mix_rank: 2,
            },
            RelatedRawHit {
                id: "good1111111".into(),
                title: "Great Song One (Lyrics)".into(),
                channel: "BandB - Topic".into(),
                duration: Some(240.0),
                is_live: false,
                is_topic_channel: true,
                is_verified_artist: false,
                view_count: None,
                from_mix: true,
                from_sidebar: false,
                mix_rank: 3,
            },
            RelatedRawHit {
                id: "good2222222".into(),
                title: "Another Song By BandB".into(),
                channel: "BandB - Topic".into(),
                duration: Some(215.0),
                is_live: false,
                is_topic_channel: true,
                is_verified_artist: false,
                view_count: None,
                from_mix: true,
                from_sidebar: false,
                mix_rank: 4,
            },
            RelatedRawHit {
                id: "good4444444".into(),
                title: "BandA Second Song".into(),
                channel: "BandA - Topic".into(),
                duration: Some(230.0),
                is_live: false,
                is_topic_channel: true,
                is_verified_artist: false,
                view_count: None,
                from_mix: true,
                from_sidebar: false,
                mix_rank: 1,
            },
            RelatedRawHit {
                id: "good3333333".into(),
                title: "Great Song Two".into(),
                channel: "BandC - Topic".into(),
                duration: Some(250.0),
                is_live: false,
                is_topic_channel: true,
                is_verified_artist: false,
                view_count: None,
                from_mix: true,
                from_sidebar: false,
                mix_rank: 5,
            },
        ];

        // Seed is BandA: BandA cannot reappear until at least 2 tracks by other artists (BandB, BandC)
        let recent = vec!["BandA - Topic||Seed Song".to_string()];
        let res = curate_related_tracks(
            "seed0000000",
            Some(220.0),
            &recent,
            &HashSet::new(),
            &[],
            mix,
            vec![],
            4,
        );
        assert_eq!(res.len(), 4);
        assert_eq!(res[0].id, "good1111111"); // BandB
        assert_eq!(res[1].id, "good3333333"); // BandC
        assert_eq!(res[2].id, "good4444444"); // BandA allowed now (2 songs after seed BandA!)
        assert_eq!(res[3].id, "good2222222"); // BandB allowed now (2 songs after res[0] BandB!)
    }

    #[test]
    fn catches_mv_visualizer_and_collab_duplicate_versions() {
        assert!(are_discover_duplicate_titles(
            "SANTOS BRAVOS \"0%\" DEBUT VISUALIZER",
            "SANTOS BRAVOS “0%” Official MV"
        ));
        assert!(are_discover_duplicate_titles(
            "SANTOS BRAVOS - ORIGAMI",
            "SANTOS BRAVOS x &TEAM - “ORIGAMI” OFFICIAL MV"
        ));
        // Distinct songs by the same artist MUST NOT be treated as duplicates
        assert!(!are_discover_duplicate_titles(
            "SANTOS BRAVOS - ORIGAMI",
            "SANTOS BRAVOS - \"MHM\""
        ));
        assert!(!are_discover_duplicate_titles(
            "SANTOS BRAVOS \"0%\" DEBUT VISUALIZER",
            "SANTOS BRAVOS - \"MHM\""
        ));
        // Collaborator channel "HYBE LABELS y SANTOS BRAVOS" overlaps with title artist "SANTOS BRAVOS - ORIGAMI"
        let k1 = extract_artist_keys("HYBE LABELS y SANTOS BRAVOS", "SANTOS BRAVOS \"0%\" DEBUT VISUALIZER");
        let k2 = extract_artist_keys("Amanecer", "SANTOS BRAVOS - ORIGAMI");
        assert!(artists_overlap(&k1, &k2));
    }
}
