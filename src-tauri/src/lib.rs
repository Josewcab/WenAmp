mod discover_ranker;
#[cfg(any(target_os = "macos", test))]
mod macos_audio;
#[cfg(target_os = "macos")]
mod macos_window;
mod media_controls;
mod musicbrainz;
mod perflog;
mod proxy;
mod search_ranker;
mod security;
mod storage;
mod updater;
mod youtube;
mod ytdlp;

use media_controls::{OsMediaControls, OsMediaStatePayload};
use perflog::PerfLogger;
use proxy::{ProxyState, RegisteredStream};
use security::safe_resolve_inside;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::Instant;
use storage::{ProjectDirs, SavedState, SkinInfo, DEFAULT_UI_SCALE};
use tauri::{LogicalSize, Manager, PhysicalPosition, State};
use updater::{YtdlpUpdateInfo, YtdlpUpdateResult};
use youtube::{SearchCache, SearchCancellation, SearchResultItem};
use ytdlp::{ResolvedAudio, TrackItem};

struct AppState {
    dirs: ProjectDirs,
    proxy: ProxyState,
    perf: PerfLogger,
    ytdlp_bin: RwLock<Option<PathBuf>>,
    ytdlp_version: RwLock<String>,
    search_cache: SearchCache,
    search_cancel: Arc<SearchCancellation>,
    media_controls: Arc<OsMediaControls>,
}

impl AppState {
    fn current_ytdlp_bin(&self) -> Option<PathBuf> {
        self.ytdlp_bin
            .read()
            .ok()
            .and_then(|g| g.clone())
            .or_else(|| self.dirs.ytdlp_bin.clone())
    }
}

fn detect_unavailable_source(err: &str) -> Option<&'static str> {
    let lower = err.to_ascii_lowercase();
    if lower.contains("private video") {
        return Some("private");
    }
    if lower.contains("copyright claim") || lower.contains("due to a copyright") {
        return Some("copyright");
    }
    if lower.contains("account associated with this video has been terminated")
        || lower.contains("uploader has closed their youtube account")
    {
        return Some("account_terminated");
    }
    if lower.contains("this video has been removed")
        || lower.contains("removed by the uploader")
        || lower.contains("removed for violating")
    {
        return Some("removed");
    }
    if lower.contains("video unavailable")
        || lower.contains("this video is unavailable")
        || lower.contains("this video is no longer available")
        || lower.contains("members-only content")
        || lower.contains("join this channel to get access")
    {
        return Some("unavailable");
    }
    None
}

fn detect_policy_issue(err: &str) -> Option<&'static str> {
    let lower = err.to_ascii_lowercase();
    if lower.contains("javascript runtime")
        || lower.contains("n challenge")
        || lower.contains("nsig")
        || lower.contains("ejs")
    {
        return Some("no_js_runtime");
    }
    if lower.contains("po token") || lower.contains("sign in to confirm") {
        return Some("po_token_or_verify");
    }
    if lower.contains(":403") || lower.contains("http error 403") || lower.contains("forbidden") {
        return Some("http_403_all");
    }
    None
}

fn build_anonymous_diagnostic(
    state: &AppState,
    reason: &str,
    profiles: &[&str],
) -> String {
    let ytdlp_ver = state
        .ytdlp_version
        .read()
        .map(|v| v.clone())
        .unwrap_or_else(|_| "unknown".to_string());
    let js_tag = state
        .dirs
        .js_runtime
        .as_ref()
        .map(|(k, _)| format!("local:{}", k))
        .unwrap_or_else(|| "none".to_string());
    let diag = format!(
        "WenVox v{} | yt-dlp {} | js={} | reason={} | profiles={}",
        env!("CARGO_PKG_VERSION"),
        ytdlp_ver,
        js_tag,
        reason,
        profiles.join("->")
    );
    state.perf.log("extract.policy_alert", &diag);
    diag
}

#[derive(Debug, Serialize)]
struct PreparedTrack {
    stream_url: String,
    title: String,
    artist: String,
    duration: Option<f64>,
    bitrate: Option<u32>,
}

#[derive(Debug, Serialize)]
struct PlaylistResponse {
    playlist_title: String,
    tracks: Vec<TrackItem>,
    pre_resolved: Option<PreparedTrack>,
}

async fn pick_and_register_working(
    state: &AppState,
    candidates: Vec<ResolvedAudio>,
) -> Result<(ResolvedAudio, String), String> {
    if candidates.is_empty() {
        return Err("No hay formatos reproducibles disponibles.".to_string());
    }

    let t0 = Instant::now();
    let mut trace = Vec::new();
    let mut chosen: Option<(ResolvedAudio, Option<u64>)> = None;
    let mut failed_403_clients: std::collections::HashSet<String> =
        std::collections::HashSet::new();

    for cand in candidates {
        // Formats from the same YouTube client response share the same auth/n-token:
        // once a client returns 403 (start or tail), remaining formats from that client fail too.
        let client_key = cand.client_tag.to_ascii_uppercase();
        if !client_key.is_empty() && failed_403_clients.contains(&client_key) {
            continue;
        }

        let probe = state
            .proxy
            .probe_stream_full(&cand.stream_url, &cand.headers)
            .await;
        match probe {
            Ok((code, total_len, "ok")) if code == 200 || code == 206 => {
                trace.push(format!("{}:{}:{}", cand.format_id, cand.client_tag, code));
                chosen = Some((cand, total_len));
                break;
            }
            Ok((code, _, phase)) => {
                trace.push(format!(
                    "{}:{}:{}:{}",
                    cand.format_id, cand.client_tag, phase, code
                ));
                if code == 403 && !client_key.is_empty() {
                    failed_403_clients.insert(client_key);
                }
            }
            Err(e) => {
                trace.push(format!("{}:{}:err({})", cand.format_id, cand.client_tag, e));
            }
        }
    }

    state.perf.log(
        "probe.formats",
        &format!(
            "ok={} elapsed_ms={} trace=[{}]",
            chosen.is_some(),
            t0.elapsed().as_millis(),
            trace.join(",")
        ),
    );

    let (winner, total_len) = chosen.ok_or_else(|| {
        format!(
            "Ningún formato respondió 200/206 (traza: {}).",
            trace.join(", ")
        )
    })?;

    let stream_url = state
        .proxy
        .register_stream(RegisteredStream {
            url: winner.stream_url.clone(),
            headers: winner.headers.clone(),
            content_type: winner.content_type.clone(),
            total_len,
        })
        .await;

    Ok((winner, stream_url))
}

#[tauri::command]
async fn check_ytdlp(state: State<'_, AppState>) -> Result<String, String> {
    let bin = state.current_ytdlp_bin();
    let ver = ytdlp::check_ytdlp_version(bin.as_deref(), &state.perf).await?;
    if let Ok(mut guard) = state.ytdlp_version.write() {
        *guard = ver.clone();
    }
    Ok(ver)
}

#[tauri::command]
async fn check_ytdlp_update(state: State<'_, AppState>) -> Result<YtdlpUpdateInfo, String> {
    let current = state
        .ytdlp_version
        .read()
        .map(|v| v.clone())
        .unwrap_or_else(|_| "unknown".to_string());
    updater::check_official_ytdlp_update(&current, &state.perf).await
}

#[tauri::command]
async fn update_ytdlp(state: State<'_, AppState>) -> Result<YtdlpUpdateResult, String> {
    let result =
        updater::install_official_ytdlp_update(&state.dirs.ytdlp_update_dir, &state.perf).await?;
    if let Ok(mut bin_guard) = state.ytdlp_bin.write() {
        *bin_guard = Some(result.installed_path.clone());
    }
    if let Ok(mut ver_guard) = state.ytdlp_version.write() {
        *ver_guard = result.version.clone();
    }
    Ok(result)
}

#[tauri::command]
fn log_perf_event(state: State<'_, AppState>, stage: String, detail: String) {
    let safe_stage: String = stage
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        .take(48)
        .collect();
    state.perf.log(&safe_stage, &detail);
}

#[tauri::command]
async fn search_youtube(
    state: State<'_, AppState>,
    query: String,
) -> Result<Vec<SearchResultItem>, String> {
    let clean_query = youtube::sanitize_search_query(&query)?;
    let cache_key = youtube::normalize_cache_key(&clean_query);

    if let Some(cached) = state.search_cache.get(&cache_key) {
        state
            .perf
            .log("yt.search.cache_hit", &format!("results={}", cached.len()));
        return Ok(cached);
    }

    let ticket = state.search_cancel.next_ticket();
    let cancel = Arc::clone(&state.search_cancel);
    let proxy = state.proxy.clone();
    let perf = state.perf.clone();
    let ytdlp_bin = state.current_ytdlp_bin();
    let js_runtime = state.dirs.js_runtime.clone();
    let q_for_task = clean_query.clone();

    let search_fut = async move {
        if let Some(items) = youtube::fast_search_youtube(&q_for_task, &proxy, &perf).await {
            return Ok(items);
        }
        ytdlp::search_youtube_fallback(
            &q_for_task,
            6,
            ytdlp_bin.as_deref(),
            js_runtime.as_ref(),
            &perf,
        )
        .await
    };

    let result = tokio::select! {
        _ = cancel.wait_cancelled(ticket) => Err("SEARCH_CANCELLED".to_string()),
        res = search_fut => res,
    };

    if state.search_cancel.is_stale(ticket) {
        return Err("SEARCH_CANCELLED".to_string());
    }

    if let Ok(ref items) = result {
        if !items.is_empty() {
            state.search_cache.insert(cache_key, items.clone());
        }
    }

    result
}

#[tauri::command]
fn cancel_search(state: State<'_, AppState>) {
    state.search_cancel.cancel_all();
}

#[derive(Debug, Clone, Serialize)]
struct DiscoverTagResult {
    tags: Vec<String>,
    source: String,
    rate_limited: bool,
}

#[tauri::command]
async fn extract_discover_tags(
    state: State<'_, AppState>,
    seed_video_id: String,
    seed_title: String,
    seed_artist: String,
) -> Result<DiscoverTagResult, String> {
    // Phase 1: single fast MusicBrainz lookup on the obvious artist candidate (~0.5s)
    let mb_quick = musicbrainz::fetch_quick_genre_tags(
        &seed_title,
        &seed_artist,
        5,
        &state.proxy,
        &state.perf,
    )
    .await;
    if mb_quick.tags.len() >= 2 {
        return Ok(DiscoverTagResult {
            tags: mb_quick.tags,
            source: "musicbrainz".to_string(),
            rate_limited: false,
        });
    }

    // Phase 2: immediate fallback to YouTube consensus tags so Discover never waits
    let mut tags = mb_quick.tags;
    let yt_tags = youtube::extract_seed_consensus_tags(
        &seed_video_id,
        &seed_title,
        &seed_artist,
        &state.proxy,
        &state.perf,
    )
    .await;
    for t in yt_tags {
        if tags.len() >= 5 {
            break;
        }
        if !tags.contains(&t) {
            tags.push(t);
        }
    }
    Ok(DiscoverTagResult {
        tags,
        source: "youtube".to_string(),
        rate_limited: mb_quick.rate_limited,
    })
}

#[derive(Debug, Clone, Serialize)]
struct RefineDiscoverTagsResult {
    tags: Vec<String>,
    rate_limited: bool,
}

#[tauri::command]
async fn refine_discover_tags(
    state: State<'_, AppState>,
    seed_title: String,
    seed_artist: String,
    include_quick: Option<bool>,
) -> Result<RefineDiscoverTagsResult, String> {
    // Phase 3: silent background refinement when Phase 1 missed (paced at 1.1s)
    let res = musicbrainz::fetch_deep_genre_tags(
        &seed_title,
        &seed_artist,
        include_quick.unwrap_or(false),
        5,
        &state.proxy,
        &state.perf,
    )
    .await;
    Ok(RefineDiscoverTagsResult {
        tags: res.tags,
        rate_limited: res.rate_limited,
    })
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn discover_related(
    state: State<'_, AppState>,
    seed_video_id: String,
    anchor_video_id: Option<String>,
    seed_duration: Option<f64>,
    seed_title: Option<String>,
    seed_artist: Option<String>,
    strict_mode: Option<bool>,
    tags: Option<Vec<String>>,
    avoid_artists: Option<Vec<String>>,
    recent_artists: Option<Vec<String>>,
    exclude_ids: Vec<String>,
    exclude_titles: Vec<String>,
    limit: Option<usize>,
) -> Result<Vec<SearchResultItem>, String> {
    let target_limit = limit.unwrap_or(12).clamp(2, 20);
    let recent = recent_artists.unwrap_or_default();
    let active_tags = tags.unwrap_or_default();
    let skipped_artists = avoid_artists.unwrap_or_default();
    let strict = strict_mode.unwrap_or(true);
    if let Some(items) = youtube::fetch_related_music(
        &seed_video_id,
        anchor_video_id.as_deref(),
        seed_duration,
        seed_title.as_deref(),
        seed_artist.as_deref(),
        strict,
        &active_tags,
        &skipped_artists,
        &recent,
        &exclude_ids,
        &exclude_titles,
        target_limit,
        &state.proxy,
        &state.perf,
    )
    .await
    {
        return Ok(items);
    }

    let ytdlp_bin = state.current_ytdlp_bin();
    ytdlp::fetch_related_fallback(
        &seed_video_id,
        &exclude_ids,
        target_limit,
        ytdlp_bin.as_deref(),
        state.dirs.js_runtime.as_ref(),
        &state.perf,
    )
    .await
}

#[tauri::command]
async fn resolve_clean_audio_track(
    state: State<'_, AppState>,
    video_id: String,
    title: String,
    artist: String,
    duration: Option<f64>,
    is_official_audio: Option<bool>,
) -> Result<Option<youtube::CleanAudioResolution>, String> {
    Ok(youtube::resolve_clean_audio_version(
        &video_id,
        &title,
        &artist,
        duration,
        is_official_audio.unwrap_or(false),
        &state.proxy,
        &state.perf,
    )
    .await)
}

#[tauri::command]
async fn resolve_playlist(
    state: State<'_, AppState>,
    url: String,
) -> Result<PlaylistResponse, String> {
    // Fast public playlist listing for YouTube PL/OLAK/UU/FL playlists (~250 ms)
    if let Some(extracted) = youtube::fast_browse_playlist(&url, &state.proxy, &state.perf).await {
        return Ok(PlaylistResponse {
            playlist_title: extracted.playlist_title,
            tracks: extracted.tracks,
            pre_resolved: None,
        });
    }

    // Standard extraction via yt-dlp (reuses pre-resolved stream for single videos)
    let ytdlp_bin = state.current_ytdlp_bin();
    let extracted = ytdlp::resolve_playlist(
        &url,
        ytdlp_bin.as_deref(),
        state.dirs.js_runtime.as_ref(),
        &state.perf,
    )
    .await
    .map_err(|err| {
        if let Some(reason) = detect_unavailable_source(&err) {
            state
                .perf
                .log("resolve_playlist.source_unavailable", &format!("reason={}", reason));
            return format!("SOURCE_UNAVAILABLE::{}::{}", reason, err);
        }
        if let Some(reason) = detect_policy_issue(&err) {
            let diag = build_anonymous_diagnostic(&state, reason, &["fast_no_js", "default_js_fallback"]);
            return format!("POLICY_ALERT::{}::{}", diag, err);
        }
        err
    })?;
    let pre_resolved = if !extracted.pre_resolved_candidates.is_empty() {
        match pick_and_register_working(&state, extracted.pre_resolved_candidates).await {
            Ok((winner, stream_url)) => Some(PreparedTrack {
                stream_url,
                title: winner.title,
                artist: winner.artist,
                duration: winner.duration,
                bitrate: winner.bitrate,
            }),
            Err(_) => None,
        }
    } else {
        None
    };

    Ok(PlaylistResponse {
        playlist_title: extracted.playlist_title,
        tracks: extracted.tracks,
        pre_resolved,
    })
}

#[tauri::command]
async fn prepare_track(
    state: State<'_, AppState>,
    track: TrackItem,
    allow_retry: Option<bool>,
) -> Result<PreparedTrack, String> {
    match track.source.as_str() {
        "local" => {
            safe_resolve_inside(&state.dirs.media_dir, &track.target)?;
            let stream_url = state.proxy.local_file_url(&track.target);
            state
                .perf
                .log("prepare_track.local", &format!("file={}", track.target));
            Ok(PreparedTrack {
                stream_url,
                title: track.title,
                artist: track.artist,
                duration: track.duration,
                bitrate: track.bitrate,
            })
        }
        "remote" => {
            let ytdlp_bin = state.current_ytdlp_bin();
            let do_retry = allow_retry.unwrap_or(true);
            // Try fast_no_js first (~1.7s, 128-160 kbps, zero Node/Deno needed).
            // On explicit user clicks, automatically escalate through fallback profiles if needed.
            let profiles: Vec<ytdlp::ExtractionProfile> = if do_retry {
                let mut seq = Vec::new();
                seq.push(ytdlp::EXTRACTION_PROFILES[0]);
                if ytdlp::EXTRACTION_PROFILES.len() > 1 {
                    seq.push(ytdlp::EXTRACTION_PROFILES[1]);
                }
                seq.push(ytdlp::EXTRACTION_PROFILES[0]);
                seq
            } else {
                // Background prefetch: try fast_no_js + 1 fallback so transient tail:403 still caches cleanly
                let mut seq = vec![ytdlp::EXTRACTION_PROFILES[0]];
                if ytdlp::EXTRACTION_PROFILES.len() > 1 {
                    seq.push(ytdlp::EXTRACTION_PROFILES[1]);
                }
                seq
            };

            let mut last_err = String::new();
            let mut failed_profiles: Vec<&str> = Vec::new();

            for (attempt, profile) in profiles.iter().copied().enumerate() {
                if attempt > 0 {
                    state.perf.log(
                        "prepare_track.fallback",
                        &format!(
                            "attempt={}/{} profile={} prev_err={}",
                            attempt + 1,
                            profiles.len(),
                            profile.name,
                            last_err
                        ),
                    );
                    tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                }

                let candidates = match ytdlp::resolve_audio_candidates_for_profile(
                    &track.target,
                    ytdlp_bin.as_deref(),
                    state.dirs.js_runtime.as_ref(),
                    &state.perf,
                    profile,
                )
                .await
                {
                    Ok(c) => c,
                    Err(e) => {
                        if let Some(reason) = detect_unavailable_source(&e) {
                            state
                                .perf
                                .log("prepare_track.source_unavailable", &format!("reason={}", reason));
                            return Err(format!("SOURCE_UNAVAILABLE::{}::{}", reason, e));
                        }
                        failed_profiles.push(profile.name);
                        last_err = e;
                        continue;
                    }
                };

                match pick_and_register_working(&state, candidates).await {
                    Ok((resolved, stream_url)) => {
                        return Ok(PreparedTrack {
                            stream_url,
                            title: if track.title.is_empty() {
                                resolved.title
                            } else {
                                track.title
                            },
                            artist: if track.artist.is_empty() || track.artist == "Desconocido" {
                                resolved.artist
                            } else {
                                track.artist
                            },
                            duration: track.duration.or(resolved.duration),
                            bitrate: resolved.bitrate.or(track.bitrate),
                        });
                    }
                    Err(e) => {
                        failed_profiles.push(profile.name);
                        last_err = e;
                    }
                }
            }

            if do_retry {
                if let Some(reason) = detect_policy_issue(&last_err) {
                    let diag = build_anonymous_diagnostic(&state, reason, &failed_profiles);
                    return Err(format!("POLICY_ALERT::{}::{}", diag, last_err));
                }
            }

            Err(format!(
                "{} [perfiles probados: {} — si persiste, actualiza yt-dlp (-U) o revisa data/perf.log]",
                last_err,
                failed_profiles.join(" -> ")
            ))
        }
        _ => Err("Tipo de pista no soportado.".to_string()),
    }
}

#[tauri::command]
fn list_local_media(state: State<'_, AppState>) -> Result<Vec<TrackItem>, String> {
    storage::list_local_media(&state.dirs)
}

#[tauri::command]
fn list_skins(state: State<'_, AppState>) -> Result<Vec<SkinInfo>, String> {
    storage::list_skins(&state.dirs)
}

#[tauri::command]
fn load_skin(state: State<'_, AppState>, skin_id: String) -> Result<String, String> {
    let prefix = state.proxy.skin_asset_base_url(&skin_id);
    storage::load_skin(&state.dirs, &skin_id, &prefix)
}

#[tauri::command]
fn load_saved_state(state: State<'_, AppState>) -> Result<SavedState, String> {
    storage::load_saved_state(&state.dirs)
}

#[tauri::command]
fn save_saved_state(state: State<'_, AppState>, payload: SavedState) -> Result<(), String> {
    storage::save_saved_state(&state.dirs, &payload)
}

const MAX_UI_SCALE: f64 = 2.00;
const BASE_WIN_W: f64 = 420.0;
const BASE_WIN_H: f64 = 620.0;
const BASE_MIN_W: f64 = 380.0;
const BASE_MIN_H: f64 = 190.0;
const BASE_MINI_W: f64 = 272.0;
const BASE_MINI_H: f64 = 52.0;

fn clamp_ui_scale(scale: f64) -> f64 {
    if !scale.is_finite() {
        return DEFAULT_UI_SCALE;
    }
    scale.clamp(DEFAULT_UI_SCALE, MAX_UI_SCALE)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct WindowSnapshot {
    width: f64,
    height: f64,
    x: Option<i32>,
    y: Option<i32>,
    was_pinned: bool,
}

fn is_rect_visible_on_any_monitor(
    window: &tauri::WebviewWindow,
    x: i32,
    y: i32,
    phys_w: i32,
    phys_h: i32,
) -> bool {
    let Ok(monitors) = window.available_monitors() else {
        return false;
    };
    let margin = 48;
    for mon in monitors {
        let pos = mon.position();
        let size = mon.size();
        let left = pos.x;
        let top = pos.y;
        let right = pos.x + size.width as i32;
        let bottom = pos.y + size.height as i32;

        // Require titlebar and most of the window to remain reachable inside this monitor
        let fits_x = x >= left - margin && (x + phys_w) <= right + margin;
        let fits_y = y >= top - 8 && (y + phys_h) <= bottom + margin;
        if fits_x && fits_y {
            return true;
        }
    }
    false
}

#[tauri::command]
fn set_ui_scale(
    window: tauri::WebviewWindow,
    old_scale: f64,
    new_scale: f64,
    is_mini: bool,
    is_shaded: bool,
) -> Result<f64, String> {
    let target = clamp_ui_scale(new_scale);
    let prev = if old_scale.is_finite() && old_scale > 0.5 {
        old_scale.clamp(1.0, MAX_UI_SCALE)
    } else {
        DEFAULT_UI_SCALE
    };

    let _ = window.set_zoom(target);

    if is_mini {
        let mw = (BASE_MINI_W * target).round();
        let mh = (BASE_MINI_H * target).round();
        let _ = window.set_min_size(Some(LogicalSize::new(mw, mh)));
        let _ = window.set_size(LogicalSize::new(mw, mh));
        return Ok(target);
    }

    let min_w = (BASE_MIN_W * target).round();
    let min_h = if is_shaded {
        (140.0 * target).round()
    } else {
        (BASE_MIN_H * target).round()
    };
    let _ = window.set_min_size(Some(LogicalSize::new(min_w, min_h)));

    let os_scale = window.scale_factor().unwrap_or(1.0);
    if let Ok(inner) = window.inner_size() {
        let cur_w = inner.width as f64 / os_scale;
        let cur_h = inner.height as f64 / os_scale;
        let ratio = target / prev;
        let next_w = (cur_w * ratio).round().max(min_w);
        let next_h = (cur_h * ratio).round().max(min_h);
        let _ = window.set_size(LogicalSize::new(next_w, next_h));

        if let Ok(pos) = window.outer_position() {
            let phys_w = (next_w * os_scale).round() as i32;
            let phys_h = (next_h * os_scale).round() as i32;
            if !is_rect_visible_on_any_monitor(&window, pos.x, pos.y, phys_w, phys_h) {
                let _ = window.center();
            }
        }
    }

    Ok(target)
}

#[tauri::command]
fn set_window_pinned(window: tauri::WebviewWindow, pinned: bool) -> Result<(), String> {
    let _ = window.set_always_on_top(pinned);
    #[cfg(target_os = "macos")]
    macos_window::apply_pinned_spaces(&window, pinned);
    Ok(())
}

#[tauri::command]
fn enter_mini_window(
    window: tauri::WebviewWindow,
    was_pinned: bool,
    ui_scale: Option<f64>,
    saved_mini_pos: Option<(i32, i32)>,
) -> Result<WindowSnapshot, String> {
    let target = clamp_ui_scale(ui_scale.unwrap_or(DEFAULT_UI_SCALE));
    let os_scale = window.scale_factor().unwrap_or(1.0);
    let inner = window
        .inner_size()
        .map_err(|e| format!("Error leyendo tamaño: {}", e))?;
    // Wayland compositors may decline absolute window coordinates; treat position as optional
    let pos = window.outer_position().ok();

    let snapshot = WindowSnapshot {
        width: (inner.width as f64 / os_scale).max((BASE_MIN_W * target).round()),
        height: (inner.height as f64 / os_scale).max((BASE_MIN_H * target).round()),
        x: pos.map(|p| p.x),
        y: pos.map(|p| p.y),
        was_pinned,
    };

    let mw = (BASE_MINI_W * target).round();
    let mh = (BASE_MINI_H * target).round();
    let _ = window.set_min_size(Some(LogicalSize::new(mw, mh)));
    let _ = window.set_always_on_top(true);
    #[cfg(target_os = "macos")]
    macos_window::apply_pinned_spaces(&window, true);
    let _ = window.set_size(LogicalSize::new(mw, mh));

    if let Some((mx, my)) = saved_mini_pos {
        let phys_mw = (mw * os_scale).round() as i32;
        let phys_mh = (mh * os_scale).round() as i32;
        if is_rect_visible_on_any_monitor(&window, mx, my, phys_mw, phys_mh) {
            let _ = window.set_position(PhysicalPosition::new(mx, my));
        }
    }

    Ok(snapshot)
}

#[tauri::command]
fn exit_mini_window(
    window: tauri::WebviewWindow,
    snapshot: Option<WindowSnapshot>,
    ui_scale: Option<f64>,
) -> Result<Option<(i32, i32)>, String> {
    let target = clamp_ui_scale(ui_scale.unwrap_or(DEFAULT_UI_SCALE));
    let os_scale = window.scale_factor().unwrap_or(1.0);
    let last_mini_pos = window.outer_position().ok().map(|p| (p.x, p.y));

    let min_w = (BASE_MIN_W * target).round();
    let min_h = (BASE_MIN_H * target).round();
    let _ = window.set_min_size(Some(LogicalSize::new(min_w, min_h)));

    if let Some(snap) = snapshot {
        let w = snap.width.max(min_w);
        let h = snap.height.max(min_h);
        let _ = window.set_always_on_top(snap.was_pinned);
        #[cfg(target_os = "macos")]
        macos_window::apply_pinned_spaces(&window, snap.was_pinned);
        let _ = window.set_size(LogicalSize::new(w, h));

        if let (Some(sx), Some(sy)) = (snap.x, snap.y) {
            let phys_w = (w * os_scale).round() as i32;
            let phys_h = (h * os_scale).round() as i32;
            if is_rect_visible_on_any_monitor(&window, sx, sy, phys_w, phys_h) {
                let _ = window.set_position(PhysicalPosition::new(sx, sy));
            } else {
                let _ = window.center();
            }
        }
    } else {
        let _ = window.set_always_on_top(false);
        #[cfg(target_os = "macos")]
        macos_window::apply_pinned_spaces(&window, false);
        let _ = window.set_size(LogicalSize::new(
            (BASE_WIN_W * target).round(),
            (BASE_WIN_H * target).round(),
        ));
        let _ = window.center();
    }
    Ok(last_mini_pos)
}

#[tauri::command]
fn set_window_logical_height(
    window: tauri::WebviewWindow,
    height: f64,
    ui_scale: Option<f64>,
    is_shaded: Option<bool>,
) -> Result<(), String> {
    let target = clamp_ui_scale(ui_scale.unwrap_or(DEFAULT_UI_SCALE));
    let shaded = is_shaded.unwrap_or(false);
    let min_w = (BASE_MIN_W * target).round();
    let min_h = if shaded {
        (140.0 * target).round()
    } else {
        (BASE_MIN_H * target).round()
    };
    let _ = window.set_min_size(Some(LogicalSize::new(min_w, min_h)));

    let os_scale = window.scale_factor().unwrap_or(1.0);
    let inner = window
        .inner_size()
        .map_err(|e| format!("Error leyendo tamaño: {}", e))?;
    let w = (inner.width as f64 / os_scale).max(min_w);
    let _ = window.set_size(LogicalSize::new(w, height.round().max(min_h)));
    Ok(())
}

fn percent_decode_utf8(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex_str, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

#[tauri::command]
fn import_local_audio(
    state: State<'_, AppState>,
    request: tauri::ipc::Request<'_>,
) -> Result<TrackItem, String> {
    let raw_bytes = match request.body() {
        tauri::ipc::InvokeBody::Raw(b) => b.as_slice(),
        _ => return Err("Se esperaban datos binarios de audio.".to_string()),
    };
    let encoded_name = request
        .headers()
        .get("x-wenvox-filename")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let filename = percent_decode_utf8(encoded_name);
    storage::import_local_media_file(&state.dirs, &filename, raw_bytes)
}

#[tauri::command]
fn update_os_media_state(state: State<'_, AppState>, payload: OsMediaStatePayload) {
    state.media_controls.update_state(&payload);
}

#[tauri::command]
fn export_playlist_file(
    state: State<'_, AppState>,
    name: String,
    json_content: String,
) -> Result<String, String> {
    storage::export_playlist_to_data_dir(&state.dirs, &name, &json_content)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dirs = storage::resolve_project_dirs(app.handle())
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            let perf = PerfLogger::new(&dirs.data_dir)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            let js_tag = dirs
                .js_runtime
                .as_ref()
                .map(|(k, _)| k.as_str())
                .unwrap_or("none");
            perf.log(
                "app.start",
                &format!("WenVox v{} initialized (local_js={})", env!("CARGO_PKG_VERSION"), js_tag),
            );

            let media_dir = dirs.media_dir.clone();
            let skins_dirs = dirs.all_skins_dirs();
            let proxy = tauri::async_runtime::block_on(ProxyState::start(
                media_dir,
                skins_dirs,
                perf.clone(),
            ))
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

            let initial_ytdlp_bin = dirs.ytdlp_bin.clone();
            let media_controls = Arc::new(OsMediaControls::new());
            if let Some(main_win) = app.get_webview_window("main") {
                let _ = main_win.set_zoom(DEFAULT_UI_SCALE);
                let _ = main_win.set_min_size(Some(LogicalSize::new(
                    (BASE_MIN_W * DEFAULT_UI_SCALE).round(),
                    (BASE_MIN_H * DEFAULT_UI_SCALE).round(),
                )));
                media_controls.init(app.handle(), &main_win, &perf);
            }
            app.manage(AppState {
                dirs,
                proxy,
                perf,
                ytdlp_bin: RwLock::new(initial_ytdlp_bin),
                ytdlp_version: RwLock::new("unknown".to_string()),
                search_cache: SearchCache::new(),
                search_cancel: Arc::new(SearchCancellation::new()),
                media_controls,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            check_ytdlp,
            check_ytdlp_update,
            update_ytdlp,
            log_perf_event,
            search_youtube,
            cancel_search,
            extract_discover_tags,
            refine_discover_tags,
            discover_related,
            resolve_clean_audio_track,
            resolve_playlist,
            prepare_track,
            list_local_media,
            import_local_audio,
            list_skins,
            load_skin,
            load_saved_state,
            save_saved_state,
            update_os_media_state,
            export_playlist_file,
            set_ui_scale,
            set_window_pinned,
            enter_mini_window,
            exit_mini_window,
            set_window_logical_height,
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar WenVox");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_removed_private_and_unavailable_youtube_sources() {
        assert_eq!(
            detect_unavailable_source("ERROR: [youtube] abc: Video unavailable. This video has been removed by the uploader"),
            Some("removed")
        );
        assert_eq!(
            detect_unavailable_source("ERROR: [youtube] abc: Private video. Sign in if you've been granted access"),
            Some("private")
        );
        assert_eq!(
            detect_unavailable_source("ERROR: [youtube] abc: Video unavailable. This video is no longer available due to a copyright claim"),
            Some("copyright")
        );
        assert_eq!(
            detect_unavailable_source("ERROR: [youtube] abc: Video unavailable"),
            Some("unavailable")
        );
        assert_eq!(
            detect_unavailable_source("HTTP Error 403: Forbidden"),
            None
        );
    }
}
