use crate::discover_ranker::DiscoverRanker;
use crate::perflog::PerfLogger;
use crate::proxy::ProxyState;
use crate::youtube::{clean_music_title, is_topic_channel_name, strip_topic_suffix};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};
use url::Url;

const MB_HOST: &str = "musicbrainz.org";
const MB_ARTIST_SEARCH_URL: &str = "https://musicbrainz.org/ws/2/artist";
const MB_ARTIST_LOOKUP_BASE: &str = "https://musicbrainz.org/ws/2/artist/";
const MB_RECORDING_SEARCH_URL: &str = "https://musicbrainz.org/ws/2/recording";
const MB_HTTP_TIMEOUT: Duration = Duration::from_secs(4);
const MB_RATE_LIMIT_GAP: Duration = Duration::from_millis(1100);
const MAX_MB_RESPONSE_BYTES: usize = 128 * 1024; // Hard 128 KB ceiling against oversized payloads
const MAX_MB_ENTRIES: usize = 5;
const MAX_MB_TAGS_PER_ENTRY: usize = 40;

#[derive(Debug, Deserialize)]
struct MbTag {
    #[serde(default)]
    count: i64,
    #[serde(default)]
    name: String,
}

#[derive(Debug, Deserialize)]
struct MbAlias {
    #[serde(default)]
    name: String,
}

#[derive(Debug, Deserialize)]
struct MbArtistEntry {
    #[serde(default)]
    name: String,
    #[serde(default, rename = "sort-name")]
    sort_name: String,
    #[serde(default)]
    aliases: Vec<MbAlias>,
    #[serde(default)]
    score: u32,
    #[serde(default)]
    tags: Vec<MbTag>,
}

#[derive(Debug, Deserialize)]
struct MbArtistSearchPayload {
    #[serde(default)]
    artists: Vec<MbArtistEntry>,
}

#[derive(Debug, Deserialize)]
struct MbArtistRef {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
}

#[derive(Debug, Deserialize)]
struct MbArtistCredit {
    #[serde(default)]
    name: String,
    #[serde(default)]
    artist: Option<MbArtistRef>,
}

#[derive(Debug, Deserialize)]
struct MbRecordingEntry {
    #[serde(default)]
    title: String,
    #[serde(default)]
    score: u32,
    #[serde(default)]
    tags: Vec<MbTag>,
    #[serde(default, rename = "artist-credit")]
    artist_credit: Vec<MbArtistCredit>,
}

#[derive(Debug, Deserialize)]
struct MbRecordingSearchPayload {
    #[serde(default)]
    recordings: Vec<MbRecordingEntry>,
}

#[derive(Debug, Deserialize)]
struct MbArtistLookupPayload {
    #[serde(default)]
    name: String,
    #[serde(default)]
    tags: Vec<MbTag>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum MbFetchErr {
    RateLimited(u16, String),
    HttpStatus(u16),
    Failed(&'static str),
}

// ---------------------------------------------------------------------------
// Security validation & text normalization
// ---------------------------------------------------------------------------

/// Strictly validates that an external tag contains only safe display characters
/// (Unicode letters, ASCII digits, space, `-`, `'`, `&`) and no HTML/URL/control chars.
pub fn sanitize_external_genre_tag(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return None;
    }
    let valid_chars = trimmed.chars().all(|c| {
        !c.is_control()
            && (c.is_alphabetic() || c.is_ascii_digit() || matches!(c, ' ' | '-' | '\'' | '&'))
    });
    if !valid_chars {
        return None;
    }
    let collapsed = trimmed
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let char_len = collapsed.chars().count();
    if !(2..=28).contains(&char_len) || collapsed.split_whitespace().count() > 3 {
        return None;
    }
    if collapsed.contains("http") || collapsed.contains("www") {
        return None;
    }
    if DiscoverRanker::is_seo_junk_tag(&collapsed) {
        return None;
    }
    if collapsed.chars().all(|c| c.is_ascii_digit()) {
        let ok_year = collapsed
            .parse::<u32>()
            .map(|y| (1950..=2029).contains(&y))
            .unwrap_or(false);
        if !ok_year {
            return None;
        }
    }
    Some(collapsed)
}

/// Strictly validates a canonical MusicBrainz UUID (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`)
/// so untrusted IDs can never inject path traversal or query strings into URLs.
pub fn is_valid_mbid(id: &str) -> bool {
    let bytes = id.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    bytes.iter().enumerate().all(|(i, &b)| {
        if matches!(i, 8 | 13 | 18 | 23) {
            b == b'-'
        } else {
            matches!(b, b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F')
        }
    })
}

fn is_valid_json_content_type(ct: Option<&str>) -> bool {
    let Some(val) = ct else {
        return false;
    };
    val.split(';')
        .next()
        .unwrap_or("")
        .trim()
        .eq_ignore_ascii_case("application/json")
}

fn fold_latin_char(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ā' => 'a',
        'é' | 'è' | 'ê' | 'ë' | 'ē' => 'e',
        'í' | 'ì' | 'î' | 'ï' | 'ī' => 'i',
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ō' => 'o',
        'ú' | 'ù' | 'û' | 'ü' | 'ū' => 'u',
        'ñ' => 'n',
        'ç' => 'c',
        'ý' | 'ÿ' => 'y',
        'ž' => 'z',
        'š' => 's',
        'č' => 'c',
        'ł' => 'l',
        _ => c,
    }
}

fn normalize_cmp(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .map(fold_latin_char)
        .collect()
}

fn word_set_cmp(s: &str) -> HashSet<String> {
    let folded: String = s
        .chars()
        .flat_map(|c| c.to_lowercase())
        .map(fold_latin_char)
        .collect();
    folded
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 2)
        .map(|w| w.to_string())
        .collect()
}

fn significant_words(s: &str) -> HashSet<String> {
    const STOP: &[&str] = &[
        "de", "la", "el", "en", "del", "los", "las", "un", "una", "of", "the", "and", "in", "on",
        "to", "le", "les", "du", "da", "do", "di", "con", "feat", "ft", "vs",
    ];
    let all = word_set_cmp(s);
    let filtered: HashSet<String> = all
        .iter()
        .filter(|w| !STOP.contains(&w.as_str()))
        .cloned()
        .collect();
    if filtered.is_empty() {
        all
    } else {
        filtered
    }
}

fn escape_lucene_phrase(raw: &str) -> String {
    raw.chars()
        .filter(|c| {
            !c.is_control()
                && !matches!(
                    c,
                    '"' | '\\' | '+' | '-' | '&' | '|' | '!' | '(' | ')' | '{' | '}' | '[' | ']'
                        | '^' | '~' | '*' | '?' | ':' | '/'
                )
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn split_once_ascii_ci<'a>(haystack: &'a str, needle_ascii: &str) -> Option<(&'a str, &'a str)> {
    let nb = needle_ascii.as_bytes();
    let hb = haystack.as_bytes();
    if nb.is_empty() || hb.len() < nb.len() {
        return None;
    }
    for i in 0..=(hb.len() - nb.len()) {
        if haystack.is_char_boundary(i)
            && haystack.is_char_boundary(i + nb.len())
            && hb[i..i + nb.len()].eq_ignore_ascii_case(nb)
        {
            return Some((&haystack[..i], &haystack[i + nb.len()..]));
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Candidate extraction (Phase 1 Quick vs Phase 3 Deep)
// ---------------------------------------------------------------------------

fn clean_artist_fragment(raw: &str) -> Option<String> {
    let clean = clean_music_title(raw);
    let trimmed = clean
        .trim()
        .trim_start_matches('@')
        .trim_matches(|c: char| {
            matches!(
                c,
                '"' | '\'' | '“' | '”' | '[' | ']' | '(' | ')' | '「' | '」' | '【' | '】'
            )
        })
        .trim();
    let primary = trimmed
        .split_once(" feat")
        .or_else(|| trimmed.split_once(" ft."))
        .or_else(|| trimmed.split_once(" ft "))
        .or_else(|| trimmed.split_once(','))
        .map(|(a, _)| a.trim())
        .unwrap_or(trimmed);
    if (2..=48).contains(&primary.chars().count()) {
        Some(primary.to_string())
    } else {
        None
    }
}

fn is_fan_uploader_channel(clean_ch: &str) -> bool {
    let low = clean_ch.to_lowercase();
    low.is_empty()
        || low == "youtube"
        || low.contains("lyrics")
        || low.contains("lirik")
        || low.contains("letra")
        || low.contains("7clouds")
        || low.contains("music")
        || low.contains("records")
        || low.contains("entertainment")
        || low.contains("channel")
}

fn strip_suffix_ascii_ci<'a>(s: &'a str, suffix_ascii: &str) -> Option<&'a str> {
    let sb = suffix_ascii.as_bytes();
    if s.len() <= sb.len() + 2 {
        return None;
    }
    let cut = s.len() - sb.len();
    if s.is_char_boundary(cut) && s.as_bytes()[cut..].eq_ignore_ascii_case(sb) {
        Some(s[..cut].trim())
    } else {
        None
    }
}

fn clean_channel_artist(seed_artist: &str) -> Option<String> {
    let mut ch = strip_topic_suffix(seed_artist).trim();
    // Strip channel-level suffixes after separators ("Artist - topic", "Artist - Canal Oficial", "山下達郎 - トピック")
    for sep in [" - ", " — ", " – ", " | "] {
        if let Some((left, _)) = ch.split_once(sep) {
            ch = left.trim();
            break;
        }
    }
    // Strip common official channel suffixes ("VEVO", "Official", "Oficial") safely on UTF-8 boundaries
    for suffix in ["vevo", " official", " oficial"] {
        if let Some(stripped) = strip_suffix_ascii_ci(ch, suffix) {
            ch = stripped;
        }
    }
    if is_fan_uploader_channel(ch) {
        return None;
    }
    clean_artist_fragment(ch)
}

/// Removes `(...)` and `[...]` annotations so separators inside parentheticals
/// (e.g. "Tus Ojillos Negros (Alegrías / En Directo ...)") are never mistaken for Artist / Song.
fn strip_bracketed_segments(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut depth_paren = 0usize;
    let mut depth_sq = 0usize;
    for c in raw.chars() {
        match c {
            '(' => depth_paren += 1,
            ')' => depth_paren = depth_paren.saturating_sub(1),
            '[' => depth_sq += 1,
            ']' => depth_sq = depth_sq.saturating_sub(1),
            _ if depth_paren == 0 && depth_sq == 0 => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Phase 1 (Quick): extracts the single most obvious artist candidate with minimal work.
pub fn extract_quick_artist_candidate(seed_title: &str, seed_artist: &str) -> Option<String> {
    let clean_ch = strip_topic_suffix(seed_artist).trim();
    if is_topic_channel_name(seed_artist) {
        if let Some(c) = clean_artist_fragment(clean_ch) {
            return Some(c);
        }
    }
    for br in ['「', '【'] {
        if let Some((left, _)) = seed_title.split_once(br) {
            if let Some(c) = clean_artist_fragment(left) {
                return Some(c);
            }
        }
    }
    let core_title = strip_bracketed_segments(seed_title);
    for sep in [" - ", " — ", " – ", " / ", " | ", " : "] {
        if let Some((left, _)) = core_title.split_once(sep) {
            if let Some(c) = clean_artist_fragment(left) {
                return Some(c);
            }
        }
    }
    clean_channel_artist(seed_artist)
}

/// Phase 3 (Deep): extracts up to 2 alternative artist candidates NOT already attempted in Phase 1.
pub fn extract_deep_artist_candidates(
    seed_title: &str,
    seed_artist: &str,
    already_tried: Option<&str>,
) -> Vec<String> {
    let mut out = Vec::with_capacity(2);
    let mut seen: HashSet<String> = HashSet::new();
    if let Some(prev) = already_tried {
        let key = normalize_cmp(prev);
        if !key.is_empty() {
            seen.insert(key);
        }
    }
    let mut push_cand = |raw: &str| {
        if out.len() >= 2 {
            return;
        }
        let Some(c) = clean_artist_fragment(raw) else {
            return;
        };
        let key = normalize_cmp(&c);
        if !key.is_empty() && seen.insert(key) {
            out.push(c);
        }
    };

    // 1. Official/non-fan channel name first if not already tried in Phase 1
    //    (e.g. "Soy Gitano - Live at Montreux 1991" on channel "Camarón de la Isla")
    if let Some(ch_artist) = clean_channel_artist(seed_artist) {
        push_cand(&ch_artist);
    }

    let core_title = strip_bracketed_segments(seed_title);

    // 2. "Song by Artist"
    if let Some((_, after)) = split_once_ascii_ci(&core_title, " by ") {
        push_cand(after);
    }

    // 3. Reversed right side of a standard separator ("Daydream - Tatsuro Yamashita")
    let mut had_sep = false;
    for sep in [" - ", " — ", " – ", " / ", " | ", " : "] {
        if let Some((_, right)) = core_title.split_once(sep) {
            had_sep = true;
            let last_part = right
                .rsplit_once(" / ")
                .or_else(|| right.rsplit_once(" | "))
                .map(|(_, r)| r)
                .unwrap_or(right);
            push_cand(last_part);
            break;
        }
    }

    // 4. Separator-free collaboration titles ("Camaron de la isla y Paco de Lucia Como El Agua")
    if !had_sep {
        for conn in [
            " y ", " & ", " con ", " feat. ", " feat ", " ft. ", " ft ", " vs. ", " vs ", " x ",
        ] {
            if let Some((left, _)) = split_once_ascii_ci(&core_title, conn) {
                if (1..=5).contains(&left.split_whitespace().count()) {
                    push_cand(left);
                }
                break;
            }
        }
    }

    out
}

// ---------------------------------------------------------------------------
// Payload parsing (pure, unit-testable, zero duplicated loops)
// ---------------------------------------------------------------------------

fn artist_name_matches(expected: &str, candidate: &str) -> bool {
    let exp_norm = normalize_cmp(expected);
    let cand_norm = normalize_cmp(candidate);
    if exp_norm.is_empty() || cand_norm.is_empty() {
        return false;
    }
    if cand_norm == exp_norm || cand_norm.contains(&exp_norm) || exp_norm.contains(&cand_norm) {
        return true;
    }
    let exp_words = word_set_cmp(expected);
    let cand_words = word_set_cmp(candidate);
    !exp_words.is_empty() && exp_words == cand_words
}

fn mb_artist_matches_expected(entry: &MbArtistEntry, expected_artist: &str) -> bool {
    artist_name_matches(expected_artist, &entry.name)
        || artist_name_matches(expected_artist, &entry.sort_name)
        || entry
            .aliases
            .iter()
            .take(20)
            .any(|al| artist_name_matches(expected_artist, &al.name))
}

fn collect_ranked_tags(tags: &[MbTag], exclude_norms: &[&str], max_tags: usize) -> Vec<String> {
    let mut counts: HashMap<String, (i64, String)> = HashMap::new();
    for tag in tags.iter().take(MAX_MB_TAGS_PER_ENTRY) {
        if tag.count <= 0 {
            continue;
        }
        let Some(clean) = sanitize_external_genre_tag(&tag.name) else {
            continue;
        };
        let compact = normalize_cmp(&clean);
        if compact.is_empty() || exclude_norms.contains(&compact.as_str()) {
            continue;
        }
        counts
            .entry(compact)
            .and_modify(|(c, _)| *c = c.saturating_add(tag.count))
            .or_insert((tag.count, clean));
    }
    let mut ranked: Vec<(i64, String)> = counts.into_values().collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    ranked.into_iter().take(max_tags).map(|(_, t)| t).collect()
}

pub fn parse_artist_payload_tags(
    bytes: &[u8],
    expected_artist: &str,
    seed_title: &str,
    max_tags: usize,
) -> Vec<String> {
    if bytes.is_empty() || bytes.len() > MAX_MB_RESPONSE_BYTES || max_tags == 0 {
        return Vec::new();
    }
    let Ok(payload) = serde_json::from_slice::<MbArtistSearchPayload>(bytes) else {
        return Vec::new();
    };
    let Some(artist) = payload
        .artists
        .into_iter()
        .take(MAX_MB_ENTRIES)
        .find(|a| a.score >= 85 && !a.tags.is_empty() && mb_artist_matches_expected(a, expected_artist))
    else {
        return Vec::new();
    };
    let exp_norm = normalize_cmp(expected_artist);
    let title_norm = normalize_cmp(&clean_music_title(seed_title));
    collect_ranked_tags(&artist.tags, &[exp_norm.as_str(), title_norm.as_str()], max_tags)
}

fn recording_matches_seed(rec: &MbRecordingEntry, seed_words: &HashSet<String>) -> bool {
    if rec.score < 80 {
        return false;
    }
    let title_words = significant_words(&rec.title);
    if title_words.is_empty() {
        return false;
    }
    let title_hits = title_words.iter().filter(|w| seed_words.contains(*w)).count();
    let title_needed = if title_words.len() >= 2 {
        (title_words.len() + 1) / 2
    } else {
        1
    };
    if title_hits < title_needed {
        return false;
    }
    let mut artist_words: HashSet<String> = HashSet::new();
    for credit in rec.artist_credit.iter().take(6) {
        artist_words.extend(significant_words(&credit.name));
        if let Some(a) = &credit.artist {
            artist_words.extend(significant_words(&a.name));
        }
    }
    !artist_words.is_empty() && artist_words.iter().any(|w| seed_words.contains(w))
}

pub fn parse_recording_resolution(
    bytes: &[u8],
    seed_title: &str,
    seed_artist: &str,
    max_tags: usize,
) -> (Vec<String>, Vec<String>) {
    if bytes.is_empty() || bytes.len() > MAX_MB_RESPONSE_BYTES || max_tags == 0 {
        return (Vec::new(), Vec::new());
    }
    let Ok(payload) = serde_json::from_slice::<MbRecordingSearchPayload>(bytes) else {
        return (Vec::new(), Vec::new());
    };
    let clean_artist = strip_topic_suffix(seed_artist);
    let artist_norm = normalize_cmp(clean_artist);
    let title_norm = normalize_cmp(&clean_music_title(seed_title));
    let seed_words = significant_words(&format!("{} {}", seed_title, clean_artist));

    let mut all_tags: Vec<MbTag> = Vec::new();
    let mut artist_mbids: Vec<String> = Vec::new();
    let mut seen_mbids: HashSet<String> = HashSet::new();

    for rec in payload.recordings.into_iter().take(MAX_MB_ENTRIES) {
        if !recording_matches_seed(&rec, &seed_words) {
            continue;
        }
        for credit in rec.artist_credit.iter().take(4) {
            let Some(a) = &credit.artist else {
                continue;
            };
            let mbid = a.id.trim().to_ascii_lowercase();
            if artist_mbids.len() < 2 && is_valid_mbid(&mbid) && seen_mbids.insert(mbid.clone()) {
                artist_mbids.push(mbid);
            }
        }
        all_tags.extend(rec.tags.into_iter().take(MAX_MB_TAGS_PER_ENTRY));
    }

    let tags = collect_ranked_tags(
        &all_tags,
        &[artist_norm.as_str(), title_norm.as_str()],
        max_tags,
    );
    (tags, artist_mbids)
}

pub fn parse_artist_lookup_tags(
    bytes: &[u8],
    seed_title: &str,
    max_tags: usize,
) -> (String, Vec<String>) {
    if bytes.is_empty() || bytes.len() > MAX_MB_RESPONSE_BYTES || max_tags == 0 {
        return (String::new(), Vec::new());
    }
    let Ok(payload) = serde_json::from_slice::<MbArtistLookupPayload>(bytes) else {
        return (String::new(), Vec::new());
    };
    let artist_norm = normalize_cmp(&payload.name);
    let title_norm = normalize_cmp(&clean_music_title(seed_title));
    let tags = collect_ranked_tags(
        &payload.tags,
        &[artist_norm.as_str(), title_norm.as_str()],
        max_tags,
    );
    (payload.name, tags)
}

// ---------------------------------------------------------------------------
// Single hardened HTTP helper (flat, no redirects, anti-SSRF, 128 KB cap)
// ---------------------------------------------------------------------------

fn build_mb_client() -> Option<reqwest::Client> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(MB_HTTP_TIMEOUT)
        .build()
        .ok()
}

fn mb_user_agent() -> String {
    format!(
        "WenVox/{} ( https://github.com/Josewcab/WenVox )",
        env!("CARGO_PKG_VERSION")
    )
}

async fn mb_get_json(
    client: &reqwest::Client,
    url: &Url,
    user_agent: &str,
    proxy: &ProxyState,
) -> Result<Vec<u8>, MbFetchErr> {
    if url.scheme() != "https" || url.host_str() != Some(MB_HOST) {
        return Err(MbFetchErr::Failed("host_mismatch"));
    }
    if proxy.verify_host_public(url).await.is_err() {
        return Err(MbFetchErr::Failed("ssrf_blocked"));
    }
    let mut resp = tokio::time::timeout(
        MB_HTTP_TIMEOUT,
        client
            .get(url.clone())
            .header("User-Agent", user_agent)
            .header("Accept", "application/json")
            .send(),
    )
    .await
    .map_err(|_| MbFetchErr::Failed("timeout"))?
    .map_err(|_| MbFetchErr::Failed("http_err"))?;

    let status = resp.status().as_u16();
    if status == 429 || status == 503 {
        let mut snippet = String::new();
        if let Ok(Ok(Some(chunk))) =
            tokio::time::timeout(Duration::from_secs(1), resp.chunk()).await
        {
            let slice = &chunk[..chunk.len().min(256)];
            snippet = String::from_utf8_lossy(slice)
                .chars()
                .map(|c| if c.is_ascii_graphic() || c == ' ' { c } else { ' ' })
                .collect::<String>()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if snippet.len() > 120 {
                snippet.truncate(120);
            }
        }
        return Err(MbFetchErr::RateLimited(status, snippet));
    }
    if !resp.status().is_success() {
        return Err(MbFetchErr::HttpStatus(status));
    }
    let ct = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok());
    if !is_valid_json_content_type(ct) {
        return Err(MbFetchErr::Failed("bad_content_type"));
    }
    if resp
        .content_length()
        .is_some_and(|len| len as usize > MAX_MB_RESPONSE_BYTES)
    {
        return Err(MbFetchErr::Failed("too_large"));
    }

    let mut buf = Vec::with_capacity(8192);
    while let Some(chunk) = tokio::time::timeout(MB_HTTP_TIMEOUT, resp.chunk())
        .await
        .map_err(|_| MbFetchErr::Failed("chunk_timeout"))?
        .map_err(|_| MbFetchErr::Failed("chunk_err"))?
    {
        if buf.len().saturating_add(chunk.len()) > MAX_MB_RESPONSE_BYTES {
            return Err(MbFetchErr::Failed("too_large"));
        }
        buf.extend_from_slice(&chunk);
    }
    if buf.is_empty() {
        return Err(MbFetchErr::Failed("empty"));
    }
    Ok(buf)
}

async fn query_artist_tags(
    client: &reqwest::Client,
    user_agent: &str,
    artist: &str,
    seed_title: &str,
    max_tags: usize,
    proxy: &ProxyState,
) -> Result<Vec<String>, MbFetchErr> {
    let safe = escape_lucene_phrase(artist);
    if safe.chars().count() < 2 {
        return Ok(Vec::new());
    }
    let mut url = Url::parse(MB_ARTIST_SEARCH_URL).map_err(|_| MbFetchErr::Failed("bad_url"))?;
    url.query_pairs_mut()
        .append_pair("query", &format!("artist:\"{}\" OR alias:\"{}\"", safe, safe))
        .append_pair("fmt", "json")
        .append_pair("limit", "3");

    let bytes = mb_get_json(client, &url, user_agent, proxy).await?;
    Ok(parse_artist_payload_tags(&bytes, artist, seed_title, max_tags))
}

async fn query_recording_then_artist_tags(
    client: &reqwest::Client,
    user_agent: &str,
    seed_title: &str,
    seed_artist: &str,
    max_tags: usize,
    proxy: &ProxyState,
) -> Result<(String, Vec<String>), MbFetchErr> {
    let base_title = strip_bracketed_segments(seed_title);
    let mut clean_t = escape_lucene_phrase(&clean_music_title(&base_title));
    if clean_t.chars().count() < 3 {
        clean_t = escape_lucene_phrase(&clean_music_title(seed_title));
    }
    if clean_t.chars().count() < 3 {
        return Ok((String::new(), Vec::new()));
    }
    let clean_ch = strip_topic_suffix(seed_artist).trim();
    if !is_fan_uploader_channel(clean_ch) && !normalize_cmp(&clean_t).contains(&normalize_cmp(clean_ch)) {
        let safe_ch = escape_lucene_phrase(clean_ch);
        if safe_ch.chars().count() >= 2 {
            clean_t = format!("{} {}", clean_t, safe_ch);
        }
    }
    let mut url =
        Url::parse(MB_RECORDING_SEARCH_URL).map_err(|_| MbFetchErr::Failed("bad_url"))?;
    url.query_pairs_mut()
        .append_pair("query", &clean_t)
        .append_pair("dismax", "true")
        .append_pair("fmt", "json")
        .append_pair("limit", "5");

    let bytes = mb_get_json(client, &url, user_agent, proxy).await?;
    let (mut tags, artist_mbids) =
        parse_recording_resolution(&bytes, seed_title, seed_artist, max_tags);
    if tags.len() >= 2 {
        return Ok(("recording".to_string(), tags));
    }

    for mbid in artist_mbids.into_iter().take(2) {
        if !is_valid_mbid(&mbid) {
            continue;
        }
        tokio::time::sleep(MB_RATE_LIMIT_GAP).await;
        let Ok(mut lookup_url) = Url::parse(&format!("{}{}", MB_ARTIST_LOOKUP_BASE, mbid)) else {
            continue;
        };
        lookup_url
            .query_pairs_mut()
            .append_pair("inc", "tags")
            .append_pair("fmt", "json");

        let a_bytes = mb_get_json(client, &lookup_url, user_agent, proxy).await?;
        let (artist_name, artist_tags) = parse_artist_lookup_tags(&a_bytes, seed_title, max_tags);
        for t in artist_tags {
            if !tags.contains(&t) && tags.len() < max_tags {
                tags.push(t);
            }
        }
        if !tags.is_empty() {
            return Ok((artist_name, tags));
        }
    }
    Ok(("recording".to_string(), tags))
}

// ---------------------------------------------------------------------------
// Public entry points: Phase 1 (Quick) & Phase 3 (Deep background refinement)
// ---------------------------------------------------------------------------

/// Result of a Phase 1 quick MusicBrainz lookup.
pub struct QuickTagResult {
    pub tags: Vec<String>,
    pub rate_limited: bool,
}

/// Phase 1: single fast MusicBrainz lookup using the most obvious artist candidate.
/// Never blocks waiting for retries — on miss/error, caller falls back to YouTube immediately.
pub async fn fetch_quick_genre_tags(
    seed_title: &str,
    seed_artist: &str,
    max_tags: usize,
    proxy: &ProxyState,
    perf: &PerfLogger,
) -> QuickTagResult {
    let t0 = Instant::now();
    let Some(artist) = extract_quick_artist_candidate(seed_title, seed_artist) else {
        perf.log("mb.quick", "miss=no_obvious_artist");
        return QuickTagResult { tags: Vec::new(), rate_limited: false };
    };
    let Some(client) = build_mb_client() else {
        return QuickTagResult { tags: Vec::new(), rate_limited: false };
    };
    let ua = mb_user_agent();
    match query_artist_tags(&client, &ua, &artist, seed_title, max_tags, proxy).await {
        Ok(tags) if !tags.is_empty() => {
            perf.log(
                "mb.quick",
                &format!(
                    "hit=true q={} tags={} ms={}",
                    artist,
                    tags.join(","),
                    t0.elapsed().as_millis()
                ),
            );
            QuickTagResult { tags, rate_limited: false }
        }
        Ok(_) => {
            perf.log(
                "mb.quick",
                &format!("hit=false q={} ms={}", artist, t0.elapsed().as_millis()),
            );
            QuickTagResult { tags: Vec::new(), rate_limited: false }
        }
        Err(MbFetchErr::RateLimited(code, msg)) => {
            perf.log(
                "mb.quick",
                &format!(
                    "rate_limited status={} q={} ms={} body={}",
                    code,
                    artist,
                    t0.elapsed().as_millis(),
                    msg
                ),
            );
            QuickTagResult { tags: Vec::new(), rate_limited: true }
        }
        Err(err) => {
            perf.log(
                "mb.quick",
                &format!("err={:?} q={} ms={}", err, artist, t0.elapsed().as_millis()),
            );
            QuickTagResult { tags: Vec::new(), rate_limited: false }
        }
    }
}

/// Result of a deep MusicBrainz background refinement pass.
pub struct DeepTagResult {
    pub tags: Vec<String>,
    pub rate_limited: bool,
}

/// Phase 3: silent background refinement run only when Phase 1 missed.
/// When `include_quick` is true (used for Discover tracks #2 and #3), tries the obvious
/// artist first + 1 alternative + `/recording` (3 attempts max, paced at 1.1s).
/// Stops immediately on first hit or rate-limit (`429`/`503`).
pub async fn fetch_deep_genre_tags(
    seed_title: &str,
    seed_artist: &str,
    include_quick: bool,
    max_tags: usize,
    proxy: &ProxyState,
    perf: &PerfLogger,
) -> DeepTagResult {
    let t0 = Instant::now();
    let Some(client) = build_mb_client() else {
        return DeepTagResult { tags: Vec::new(), rate_limited: false };
    };
    let ua = mb_user_agent();
    let quick_cand = extract_quick_artist_candidate(seed_title, seed_artist);
    let mut artist_candidates: Vec<String> = Vec::with_capacity(2);
    if include_quick {
        if let Some(q) = quick_cand.clone() {
            artist_candidates.push(q);
        }
    }
    for alt in extract_deep_artist_candidates(seed_title, seed_artist, quick_cand.as_deref()) {
        if artist_candidates.len() >= 2 {
            break;
        }
        artist_candidates.push(alt);
    }

    // Initial pause so we never collide with a previous MusicBrainz request
    tokio::time::sleep(MB_RATE_LIMIT_GAP).await;

    for (idx, artist) in artist_candidates.iter().enumerate() {
        if idx > 0 {
            tokio::time::sleep(MB_RATE_LIMIT_GAP).await;
        }
        match query_artist_tags(&client, &ua, artist, seed_title, max_tags, proxy).await {
            Ok(tags) if !tags.is_empty() => {
                perf.log(
                    "mb.deep",
                    &format!(
                        "mode=artist quick={} q={} tags={} ms={}",
                        include_quick,
                        artist,
                        tags.join(","),
                        t0.elapsed().as_millis()
                    ),
                );
                return DeepTagResult { tags, rate_limited: false };
            }
            Err(MbFetchErr::RateLimited(code, msg)) => {
                perf.log(
                    "mb.deep",
                    &format!(
                        "rate_limited status={} ms={} body={}",
                        code,
                        t0.elapsed().as_millis(),
                        msg
                    ),
                );
                return DeepTagResult { tags: Vec::new(), rate_limited: true };
            }
            _ => {}
        }
    }

    if !artist_candidates.is_empty() {
        tokio::time::sleep(MB_RATE_LIMIT_GAP).await;
    }
    match query_recording_then_artist_tags(
        &client,
        &ua,
        seed_title,
        seed_artist,
        max_tags,
        proxy,
    )
    .await
    {
        Ok((resolved, tags)) if !tags.is_empty() => {
            perf.log(
                "mb.deep",
                &format!(
                    "mode=recording quick={} resolved={} tags={} ms={}",
                    include_quick,
                    resolved,
                    tags.join(","),
                    t0.elapsed().as_millis()
                ),
            );
            DeepTagResult { tags, rate_limited: false }
        }
        Err(MbFetchErr::RateLimited(code, msg)) => {
            perf.log(
                "mb.deep",
                &format!(
                    "rate_limited status={} ms={} body={}",
                    code,
                    t0.elapsed().as_millis(),
                    msg
                ),
            );
            DeepTagResult { tags: Vec::new(), rate_limited: true }
        }
        Ok(_) => {
            perf.log(
                "mb.deep",
                &format!("miss quick={} ms={}", include_quick, t0.elapsed().as_millis()),
            );
            DeepTagResult { tags: Vec::new(), rate_limited: false }
        }
        Err(err) => {
            perf.log(
                "mb.deep",
                &format!("err={:?} quick={} ms={}", err, include_quick, t0.elapsed().as_millis()),
            );
            DeepTagResult { tags: Vec::new(), rate_limited: false }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_and_blocks_malicious_or_junk_external_tags() {
        assert_eq!(sanitize_external_genre_tag("  City Pop "), Some("city pop".to_string()));
        assert_eq!(sanitize_external_genre_tag("90s"), Some("90s".to_string()));
        assert_eq!(sanitize_external_genre_tag("post-punk"), Some("post-punk".to_string()));
        assert_eq!(sanitize_external_genre_tag("<script>alert(1)</script>"), None);
        assert_eq!(sanitize_external_genre_tag("rock; rm -rf /"), None);
        assert_eq!(sanitize_external_genre_tag("https://evil.example"), None);
        assert_eq!(sanitize_external_genre_tag("britpop\ninjected"), None);
        assert_eq!(sanitize_external_genre_tag("official video"), None);
        assert_eq!(sanitize_external_genre_tag("drums"), None);
    }

    #[test]
    fn validates_content_type_and_mbid_strictly() {
        assert!(is_valid_json_content_type(Some("application/json")));
        assert!(is_valid_json_content_type(Some("application/json; charset=utf-8")));
        assert!(!is_valid_json_content_type(Some("text/html")));
        assert!(!is_valid_json_content_type(None));

        assert!(is_valid_mbid("a9c8f4b2-1234-4abc-9def-0123456789ab"));
        assert!(!is_valid_mbid("../recording?evil=1"));
        assert!(!is_valid_mbid("a9c8f4b2-1234-4abc-9def-0123456789a!"));
    }

    #[test]
    fn splits_quick_vs_deep_candidates_cleanly() {
        // Standard "Artist - Song" resolves on Phase 1 (Quick)
        assert_eq!(
            extract_quick_artist_candidate("Oasis - Champagne Supernova", "7clouds Rock").as_deref(),
            Some("Oasis")
        );
        // Topic channel resolves on Phase 1 (Quick)
        assert_eq!(
            extract_quick_artist_candidate("Sparkle", "Tatsuro Yamashita - Topic").as_deref(),
            Some("Tatsuro Yamashita")
        );
        // Slash with Sub. Español resolves on Phase 1 (Quick)
        assert_eq!(
            extract_quick_artist_candidate(
                "Tatsuro Yamashita / Morning Glory. Sub. Español.",
                "Fouché"
            )
            .as_deref(),
            Some("Tatsuro Yamashita")
        );
        // Reversed "Song - Artist": Quick gets "Daydream", Deep picks up both channel and "Tatsuro Yamashita"
        let q = extract_quick_artist_candidate("Daydream - Tatsuro Yamashita", "Jelly of Texas");
        assert_eq!(q.as_deref(), Some("Daydream"));
        let deep = extract_deep_artist_candidates(
            "Daydream - Tatsuro Yamashita",
            "Jelly of Texas",
            q.as_deref(),
        );
        assert!(deep.iter().any(|c| c == "Tatsuro Yamashita"));

        // Official channel with VEVO / Oficial suffix is prioritized in Deep when title has "Song - Live"
        let q_live = extract_quick_artist_candidate("Soy Gitano - Live at Montreux 1991", "Camarón de la Isla Oficial");
        let deep_live = extract_deep_artist_candidates(
            "Soy Gitano - Live at Montreux 1991",
            "Camarón de la Isla Oficial",
            q_live.as_deref(),
        );
        assert_eq!(deep_live[0], "Camarón de la Isla");
        // Multi-byte CJK channel names must never panic on ASCII suffix checks
        assert_eq!(
            extract_quick_artist_candidate("SPARKLE", "山下達郎").as_deref(),
            Some("山下達郎")
        );
        // Channel names with "- topic", "- Canal Oficial", or "- トピック" keep the clean artist
        assert_eq!(
            extract_quick_artist_candidate("Soy Gitano", "Camarón de la Isla - topic").as_deref(),
            Some("Camarón de la Isla")
        );
        assert_eq!(
            extract_quick_artist_candidate("Soy Gitano", "Camarón de la Isla - Official Channel")
                .as_deref(),
            Some("Camarón de la Isla")
        );

        // Separator-free Spanish collab: Deep extracts "Camaron de la isla"
        let q2 = extract_quick_artist_candidate(
            "Camaron de la isla y Paco de Lucia Como El Agua",
            "Flamenco Channel",
        );
        assert!(q2.is_none());
        let deep2 = extract_deep_artist_candidates(
            "Camaron de la isla y Paco de Lucia Como El Agua",
            "Flamenco Channel",
            q2.as_deref(),
        );
        assert_eq!(deep2[0], "Camaron de la isla");

        // Slash inside parentheses must NOT split as Artist / Song
        let q3 = extract_quick_artist_candidate(
            "Tus Ojillos Negros (Alegrías / En Directo En El Cirque d'Hiver de París)",
            "Camarón de la Isla",
        );
        assert_eq!(q3.as_deref(), Some("Camarón de la Isla"));
    }

    #[test]
    fn matches_non_latin_and_accentless_artists_and_verifies_recording_coherence() {
        let jp_json = r#"{
          "artists": [{
            "name": "山下達郎",
            "sort-name": "Yamashita, Tatsuro",
            "aliases": [{ "name": "Tatsuro Yamashita" }],
            "score": 100,
            "tags": [
              { "count": 15, "name": "city pop" },
              { "count": 9, "name": "funk" },
              { "count": 50, "name": "<img src=x onerror=alert(1)>" }
            ]
          }]
        }"#
        .as_bytes();
        assert_eq!(
            parse_artist_payload_tags(jp_json, "Tatsuro Yamashita", "Morning Glory", 5),
            vec!["city pop", "funk"]
        );

        let es_json = r#"{
          "artists": [{
            "name": "Camarón de la Isla",
            "sort-name": "Camarón de la Isla",
            "score": 100,
            "tags": [
              { "count": 18, "name": "flamenco" },
              { "count": 7, "name": "nuevo flamenco" }
            ]
          }]
        }"#
        .as_bytes();
        assert_eq!(
            parse_artist_payload_tags(
                es_json,
                "Camaron de la isla",
                "Camaron de la isla y Paco de Lucia Como El Agua",
                5
            ),
            vec!["flamenco", "nuevo flamenco"]
        );

        let rec_json = r#"{
          "recordings": [
            {
              "title": "Agua",
              "score": 85,
              "artist-credit": [{ "name": "Jarabe de Palo", "artist": { "id": "11111111-1111-1111-1111-111111111111", "name": "Jarabe de Palo" } }],
              "tags": [{ "count": 10, "name": "latin rock" }]
            },
            {
              "title": "Como el agua",
              "score": 96,
              "artist-credit": [
                { "name": "Camarón de la Isla", "artist": { "id": "a9c8f4b2-1234-4abc-9def-0123456789ab", "name": "Camarón de la Isla" } },
                { "name": "Paco de Lucía", "artist": { "id": "b9c8f4b2-1234-4abc-9def-0123456789cd", "name": "Paco de Lucía" } }
              ],
              "tags": []
            }
          ]
        }"#
        .as_bytes();
        let (rec_tags, mbids) = parse_recording_resolution(
            rec_json,
            "Camaron de la isla y Paco de Lucia Como El Agua",
            "Random Uploader",
            5,
        );
        assert!(rec_tags.is_empty());
        assert_eq!(
            mbids,
            vec![
                "a9c8f4b2-1234-4abc-9def-0123456789ab",
                "b9c8f4b2-1234-4abc-9def-0123456789cd"
            ]
        );
    }
}
