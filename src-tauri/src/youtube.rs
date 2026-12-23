use crate::perflog::PerfLogger;
use crate::proxy::ProxyState;
use crate::ytdlp::{PlaylistExtraction, TrackItem};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::time::Instant;
use url::Url;

const INNERTUBE_BROWSE_URL: &str = "https://www.youtube.com/youtubei/v1/browse?prettyPrint=false";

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
