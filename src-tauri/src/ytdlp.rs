use crate::perflog::PerfLogger;
use crate::security::{audio_mime_for_extension, validate_https_url, verify_host_not_private};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::process::Command;
use tokio::time::timeout;
use url::Url;

const YTDLP_TIMEOUT_SECS: u64 = 45;
const MAX_FORMAT_CANDIDATES: usize = 8;

/// Modular yt-dlp extraction profiles, tried in order.
/// If YouTube changes policies in the future, adjust ONLY this table:
/// 1. `fast_no_js`: skips slow JS challenge solvers (~1.7 s), unlocks 128-160 kbps (itag 140/251)
///    via non-JS clients (e.g. VISIONOS) with zero Node/Deno dependency.
/// 2. `default_js_fallback`: automatic safety net letting yt-dlp use its built-in default clients
///    and any available JS runtime if `fast_no_js` fails or returns 0 playable streams.
#[derive(Debug, Clone, Copy)]
pub struct ExtractionProfile {
    pub name: &'static str,
    pub use_js_runtime: bool,
    pub extra_args: &'static [&'static str],
}

pub const EXTRACTION_PROFILES: &[ExtractionProfile] = &[
    ExtractionProfile {
        name: "fast_no_js",
        use_js_runtime: false,
        extra_args: &["--no-js-runtimes"],
    },
    ExtractionProfile {
        name: "default_js_fallback",
        use_js_runtime: true,
        extra_args: &[],
    },
];

fn apply_profile_args(
    cmd: &mut Command,
    profile: ExtractionProfile,
    js_runtime: Option<&(String, PathBuf)>,
) {
    cmd.args(profile.extra_args);
    if profile.use_js_runtime {
        if let Some((kind, path)) = js_runtime {
            cmd.arg("--js-runtimes")
                .arg(format!("{}:{}", kind, path.display()));
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackItem {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub duration: Option<f64>,
    #[serde(default)]
    pub bitrate: Option<u32>,
    #[serde(default)]
    pub unavailable: bool,
    pub source: String, // "remote" | "local"
    pub target: String, // https URL for remote, filename in media/ for local
}

#[derive(Debug, Clone)]
pub struct PlaylistExtraction {
    pub playlist_title: String,
    pub tracks: Vec<TrackItem>,
    pub pre_resolved_candidates: Vec<ResolvedAudio>,
}

#[derive(Debug, Clone)]
pub struct ResolvedAudio {
    pub format_id: String,
    pub client_tag: String,
    pub stream_url: Url,
    pub headers: Vec<(String, String)>,
    pub content_type: String,
    pub bitrate: Option<u32>,
    pub title: String,
    pub artist: String,
    pub duration: Option<f64>,
}

fn new_ytdlp_command(ytdlp_bin: Option<&Path>) -> Command {
    let mut cmd = match ytdlp_bin {
        Some(path) => Command::new(path),
        None => Command::new("yt-dlp"),
    };
    cmd.kill_on_drop(true);
    #[cfg(windows)]
    {
        // CREATE_NO_WINDOW prevents console popups on Windows
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

pub async fn check_ytdlp_version(
    ytdlp_bin: Option<&Path>,
    perf: &PerfLogger,
) -> Result<String, String> {
    let t0 = Instant::now();
    let mut cmd = new_ytdlp_command(ytdlp_bin);
    cmd.arg("--version");

    let output = timeout(Duration::from_secs(10), cmd.output())
        .await
        .map_err(|_| "Tiempo de espera agotado al comprobar yt-dlp.".to_string())?
        .map_err(|_| {
            "No se encontró 'yt-dlp' en el PATH del sistema ni en bin/yt-dlp/.".to_string()
        })?;

    if !output.status.success() {
        return Err("yt-dlp devolvió un error al comprobar su versión.".to_string());
    }

    let ver = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let mode = if ytdlp_bin.is_some() { "local" } else { "path" };
    perf.log(
        "ytdlp.version",
        &format!("ver={} mode={} elapsed_ms={}", ver, mode, t0.elapsed().as_millis()),
    );
    Ok(ver)
}

pub async fn resolve_playlist(
    raw_url: &str,
    ytdlp_bin: Option<&Path>,
    js_runtime: Option<&(String, PathBuf)>,
    perf: &PerfLogger,
) -> Result<PlaylistExtraction, String> {
    let t_total = Instant::now();
    let url = validate_https_url(raw_url)?;

    let t_dns = Instant::now();
    verify_host_not_private(&url).await?;
    let dns_ms = t_dns.elapsed().as_millis();

    let mut active_profile = EXTRACTION_PROFILES[0];
    let t_yt = Instant::now();
    let mut output = run_playlist_query(url.as_str(), ytdlp_bin, js_runtime, active_profile).await?;
    let mut yt_ms = t_yt.elapsed().as_millis();

    if !output.status.success() && EXTRACTION_PROFILES.len() > 1 {
        let first_err = collect_stderr(&output.stderr);
        perf.log(
            "resolve_playlist.fallback",
            &format!(
                "from={} to={} err={}",
                active_profile.name,
                EXTRACTION_PROFILES[1].name,
                first_err.split(" | ").next().unwrap_or("unknown")
            ),
        );
        active_profile = EXTRACTION_PROFILES[1];
        let t_fb = Instant::now();
        output = run_playlist_query(url.as_str(), ytdlp_bin, js_runtime, active_profile).await?;
        yt_ms = t_fb.elapsed().as_millis();
    }

    let stderr_str = collect_stderr(&output.stderr);
    if !stderr_str.is_empty() {
        perf.log(
            "resolve_playlist.stderr",
            &format!("profile={} {}", active_profile.name, stderr_str),
        );
    }

    if !output.status.success() {
        let first_line = stderr_str
            .split(" | ")
            .next()
            .unwrap_or("Error desconocido de yt-dlp.");
        perf.log(
            "resolve_playlist.error",
            &format!(
                "profile={} host={} dns_ms={} yt_ms={} total_ms={} err={}",
                active_profile.name,
                url.host_str().unwrap_or("-"),
                dns_ms,
                yt_ms,
                t_total.elapsed().as_millis(),
                first_line
            ),
        );
        return Err(format!(
            "yt-dlp no pudo leer la URL (perfil {}): {} — Si YouTube cambió sus métodos, actualiza yt-dlp (-U).",
            active_profile.name, first_line
        ));
    }

    let stdout_bytes = output.stdout.len();
    let t_parse = Instant::now();
    let json: Value = serde_json::from_slice(&output.stdout)
        .map_err(|_| "No se pudo interpretar la respuesta JSON de yt-dlp.".to_string())?;
    let parse_ms = t_parse.elapsed().as_millis();

    let extractor = json
        .get("extractor_key")
        .or_else(|| json.get("extractor"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let playlist_title = json
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("Playlist")
        .trim()
        .to_string();

    if let Some(entries) = json.get("entries").and_then(|v| v.as_array()) {
        let mut tracks = Vec::with_capacity(entries.len());
        for (idx, entry) in entries.iter().enumerate() {
            if entry.is_null() {
                continue;
            }
            let title = entry
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();

            if title == "[Deleted video]" || title == "[Private video]" {
                continue;
            }

            let target = match extract_entry_url(entry, &extractor) {
                Some(u) => u,
                None => continue,
            };

            if validate_https_url(&target).is_err() {
                continue;
            }

            let id = entry
                .get("id")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("track-{}", idx + 1));

            let artist = entry
                .get("uploader")
                .or_else(|| entry.get("channel"))
                .or_else(|| entry.get("artist"))
                .and_then(|v| v.as_str())
                .unwrap_or("Desconocido")
                .trim()
                .to_string();

            let duration = entry.get("duration").and_then(|v| v.as_f64());

            tracks.push(TrackItem {
                id,
                title: if title.is_empty() {
                    format!("Pista {}", idx + 1)
                } else {
                    title.to_string()
                },
                artist,
                duration,
                bitrate: None,
                unavailable: false,
                source: "remote".to_string(),
                target,
            });
        }

        if tracks.is_empty() {
            return Err("No se encontraron pistas reproducibles en esa playlist.".to_string());
        }

        perf.log(
            "resolve_playlist.ok",
            &format!(
                "kind=playlist host={} tracks={} dns_ms={} yt_ms={} parse_ms={} json_kb={} total_ms={}",
                url.host_str().unwrap_or("-"),
                tracks.len(),
                dns_ms,
                yt_ms,
                parse_ms,
                stdout_bytes / 1024,
                t_total.elapsed().as_millis()
            ),
        );

        return Ok(PlaylistExtraction {
            playlist_title,
            tracks,
            pre_resolved_candidates: vec![],
        });
    }

    // Single entry: collect candidate direct HTTPS streams from the JSON we already fetched
    let candidates = collect_audio_candidates(&json);

    let id = json
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("single")
        .to_string();
    let artist = json
        .get("uploader")
        .or_else(|| json.get("channel"))
        .or_else(|| json.get("artist"))
        .and_then(|v| v.as_str())
        .unwrap_or("Desconocido")
        .trim()
        .to_string();
    let duration = json.get("duration").and_then(|v| v.as_f64());
    let target = json
        .get("webpage_url")
        .and_then(|v| v.as_str())
        .filter(|s| validate_https_url(s).is_ok())
        .unwrap_or(url.as_str())
        .to_string();

    perf.log(
        "resolve_playlist.ok",
        &format!(
            "kind=single host={} candidates={} dns_ms={} yt_ms={} parse_ms={} json_kb={} total_ms={}",
            url.host_str().unwrap_or("-"),
            candidates.len(),
            dns_ms,
            yt_ms,
            parse_ms,
            stdout_bytes / 1024,
            t_total.elapsed().as_millis()
        ),
    );

    Ok(PlaylistExtraction {
        playlist_title: playlist_title.clone(),
        tracks: vec![TrackItem {
            id,
            title: playlist_title,
            artist,
            duration,
            bitrate: None,
            unavailable: false,
            source: "remote".to_string(),
            target,
        }],
        pre_resolved_candidates: candidates,
    })
}

async fn run_playlist_query(
    url: &str,
    ytdlp_bin: Option<&Path>,
    js_runtime: Option<&(String, PathBuf)>,
    profile: ExtractionProfile,
) -> Result<std::process::Output, String> {
    let mut cmd = new_ytdlp_command(ytdlp_bin);
    cmd.args([
        "--ignore-config",
        "--no-cache-dir",
        "--no-check-formats",
        "--no-write-subs",
        "--no-write-auto-subs",
        "--force-ipv4",
    ]);
    apply_profile_args(&mut cmd, profile, js_runtime);
    cmd.args([
        "--socket-timeout",
        "10",
        "--flat-playlist",
        "--extractor-args",
        "youtube:skip=translated_subs",
        "--dump-single-json",
        "--",
    ])
    .arg(url);

    timeout(Duration::from_secs(YTDLP_TIMEOUT_SECS), cmd.output())
        .await
        .map_err(|_| "Tiempo de espera agotado al leer la URL con yt-dlp.".to_string())?
        .map_err(|e| format!("Error al ejecutar yt-dlp: {}", e))
}

fn extract_entry_url(entry: &Value, parent_extractor: &str) -> Option<String> {
    if let Some(webpage) = entry.get("webpage_url").and_then(|v| v.as_str()) {
        if webpage.starts_with("https://") {
            return Some(webpage.to_string());
        }
    }
    if let Some(u) = entry.get("url").and_then(|v| v.as_str()) {
        if u.starts_with("https://") {
            return Some(u.to_string());
        }
        if parent_extractor.contains("youtube") && is_valid_yt_id(u) {
            return Some(format!("https://www.youtube.com/watch?v={}", u));
        }
    }
    if let Some(id) = entry.get("id").and_then(|v| v.as_str()) {
        if parent_extractor.contains("youtube") && is_valid_yt_id(id) {
            return Some(format!("https://www.youtube.com/watch?v={}", id));
        }
    }
    None
}

fn is_valid_yt_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 32
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

pub async fn resolve_audio_candidates_for_profile(
    raw_url: &str,
    ytdlp_bin: Option<&Path>,
    js_runtime: Option<&(String, PathBuf)>,
    perf: &PerfLogger,
    profile: ExtractionProfile,
) -> Result<Vec<ResolvedAudio>, String> {
    let t_total = Instant::now();
    let url = validate_https_url(raw_url)?;

    let t_dns = Instant::now();
    verify_host_not_private(&url).await?;
    let dns_ms = t_dns.elapsed().as_millis();

    let t_yt = Instant::now();
    let output = run_audio_query(url.as_str(), ytdlp_bin, js_runtime, profile).await?;
    let yt_ms = t_yt.elapsed().as_millis();

    let stderr_str = collect_stderr(&output.stderr);
    if !stderr_str.is_empty() {
        perf.log(
            "resolve_audio.stderr",
            &format!("profile={} {}", profile.name, stderr_str),
        );
    }

    if !output.status.success() {
        let first_line = stderr_str
            .split(" | ")
            .next()
            .unwrap_or("Error desconocido de yt-dlp.");
        perf.log(
            "resolve_audio.error",
            &format!(
                "profile={} host={} dns_ms={} yt_ms={} total_ms={} err={}",
                profile.name,
                url.host_str().unwrap_or("-"),
                dns_ms,
                yt_ms,
                t_total.elapsed().as_millis(),
                first_line
            ),
        );
        return Err(format!(
            "No se pudo extraer el audio (perfil {}): {}",
            profile.name, first_line
        ));
    }

    let stdout_bytes = output.stdout.len();
    let t_parse = Instant::now();
    let json: Value = serde_json::from_slice(&output.stdout)
        .map_err(|_| "Respuesta JSON inválida de yt-dlp.".to_string())?;
    let parse_ms = t_parse.elapsed().as_millis();

    let candidates = collect_audio_candidates(&json);
    let summary: Vec<String> = candidates
        .iter()
        .map(|c| {
            format!(
                "{}:{}k:{}:{}",
                c.format_id,
                c.bitrate.unwrap_or(0),
                c.content_type,
                c.client_tag
            )
        })
        .collect();

    perf.log(
        "resolve_audio.candidates",
        &format!(
            "profile={} host={} count={} list=[{}] dns_ms={} yt_ms={} parse_ms={} json_kb={} total_ms={}",
            profile.name,
            url.host_str().unwrap_or("-"),
            candidates.len(),
            summary.join(","),
            dns_ms,
            yt_ms,
            parse_ms,
            stdout_bytes / 1024,
            t_total.elapsed().as_millis()
        ),
    );

    if candidates.is_empty() {
        return Err(format!(
            "No se encontraron formatos directos HTTPS con audio (perfil {}).",
            profile.name
        ));
    }

    Ok(candidates)
}

async fn run_audio_query(
    url: &str,
    ytdlp_bin: Option<&Path>,
    js_runtime: Option<&(String, PathBuf)>,
    profile: ExtractionProfile,
) -> Result<std::process::Output, String> {
    let mut cmd = new_ytdlp_command(ytdlp_bin);
    cmd.args([
        "--ignore-config",
        "--no-cache-dir",
        "--no-check-formats",
        "--no-write-subs",
        "--no-write-auto-subs",
        "--force-ipv4",
    ]);
    apply_profile_args(&mut cmd, profile, js_runtime);
    cmd.args([
        "--socket-timeout",
        "10",
        "--no-playlist",
        "--extractor-args",
        "youtube:skip=translated_subs",
        "--dump-single-json",
        "--",
    ])
    .arg(url);

    timeout(Duration::from_secs(YTDLP_TIMEOUT_SECS), cmd.output())
        .await
        .map_err(|_| "Tiempo de espera agotado al obtener el stream de audio.".to_string())?
        .map_err(|e| format!("Error al ejecutar yt-dlp: {}", e))
}

fn collect_stderr(stderr: &[u8]) -> String {
    let text = String::from_utf8_lossy(stderr);
    let joined: String = text
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" | ");
    joined.chars().take(480).collect()
}

fn extract_query_param(url: &Url, key: &str) -> Option<String> {
    url.query_pairs()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.into_owned())
}

fn extract_safe_headers(obj: &Value, fallback: Option<&Value>) -> Vec<(String, String)> {
    let hdr_map = obj
        .get("http_headers")
        .and_then(|v| v.as_object())
        .or_else(|| {
            fallback
                .and_then(|f| f.get("http_headers"))
                .and_then(|v| v.as_object())
        });

    let mut headers = Vec::new();
    if let Some(map) = hdr_map {
        for allowed in [
            "User-Agent",
            "Accept",
            "Accept-Language",
            "Referer",
            "Sec-Fetch-Mode",
        ] {
            if let Some(val) = map.get(allowed).and_then(|v| v.as_str()) {
                if !val.chars().any(|c| c.is_control()) && val.len() <= 512 {
                    headers.push((allowed.to_string(), val.to_string()));
                }
            }
        }
    }
    headers
}

fn collect_audio_candidates(json: &Value) -> Vec<ResolvedAudio> {
    let title = json
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("Sin título")
        .trim()
        .to_string();
    let artist = json
        .get("uploader")
        .or_else(|| json.get("channel"))
        .or_else(|| json.get("artist"))
        .and_then(|v| v.as_str())
        .unwrap_or("Desconocido")
        .trim()
        .to_string();
    let duration = json.get("duration").and_then(|v| v.as_f64());

    let mut audio_only: Vec<(f64, ResolvedAudio)> = Vec::new();
    let mut progressive: Vec<(f64, ResolvedAudio)> = Vec::new();
    let mut seen_urls: HashSet<String> = HashSet::new();

    if let Some(formats) = json.get("formats").and_then(|v| v.as_array()) {
        for fmt in formats {
            let proto = fmt.get("protocol").and_then(|v| v.as_str()).unwrap_or("");
            if proto != "https" && proto != "http" {
                continue;
            }
            let acodec = fmt.get("acodec").and_then(|v| v.as_str()).unwrap_or("none");
            if acodec == "none" {
                continue;
            }
            let ext = fmt.get("ext").and_then(|v| v.as_str()).unwrap_or("");
            let Some(mime) = audio_mime_for_extension(ext) else {
                continue;
            };
            let Some(raw_u) = fmt.get("url").and_then(|v| v.as_str()) else {
                continue;
            };
            let Ok(stream_url) = validate_https_url(raw_u) else {
                continue;
            };
            if !seen_urls.insert(stream_url.as_str().to_string()) {
                continue;
            }

            let vcodec = fmt.get("vcodec").and_then(|v| v.as_str()).unwrap_or("none");
            let format_id = fmt
                .get("format_id")
                .and_then(|v| v.as_str())
                .unwrap_or("?")
                .to_string();
            let client_tag =
                extract_query_param(&stream_url, "c").unwrap_or_else(|| "-".to_string());
            let headers = extract_safe_headers(fmt, Some(json));

            let abr = fmt
                .get("abr")
                .or_else(|| fmt.get("tbr"))
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0);

            let bitrate = if abr > 0.0 {
                Some(abr.round() as u32)
            } else {
                None
            };

            let item = ResolvedAudio {
                format_id,
                client_tag,
                stream_url,
                headers,
                content_type: mime.to_string(),
                bitrate,
                title: title.clone(),
                artist: artist.clone(),
                duration,
            };

            if vcodec == "none" {
                // Deprioritize TVHTML5 (commonly returns 403 without PO Token) so working clients probe first
                let client_bonus = if item.client_tag.eq_ignore_ascii_case("TVHTML5") {
                    -500.0
                } else {
                    100.0
                };
                #[cfg(target_os = "macos")]
                let ext_bonus = crate::macos_audio::ext_format_bonus(ext);
                #[cfg(not(target_os = "macos"))]
                let ext_bonus = match ext {
                    "m4a" => 10.0,
                    "webm" | "opus" => 5.0,
                    _ => 0.0,
                };
                audio_only.push((abr + ext_bonus + client_bonus, item));
            } else {
                let height = fmt.get("height").and_then(|v| v.as_f64()).unwrap_or(9999.0);
                progressive.push((height, item));
            }
        }
    }

    audio_only.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    progressive.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    let mut out = Vec::new();
    for (_, item) in audio_only.into_iter().take(5) {
        out.push(item);
    }
    for (_, item) in progressive.into_iter().take(3) {
        out.push(item);
    }

    if out.is_empty() {
        if let Some(raw_u) = json.get("url").and_then(|v| v.as_str()) {
            if let Ok(stream_url) = validate_https_url(raw_u) {
                let ext = json.get("ext").and_then(|v| v.as_str()).unwrap_or("webm");
                let mime = audio_mime_for_extension(ext).unwrap_or("audio/webm");
                let client_tag =
                    extract_query_param(&stream_url, "c").unwrap_or_else(|| "-".to_string());
                let top_abr = json
                    .get("abr")
                    .or_else(|| json.get("tbr"))
                    .and_then(|v| v.as_f64())
                    .filter(|&v| v > 0.0)
                    .map(|v| v.round() as u32);
                out.push(ResolvedAudio {
                    format_id: json
                        .get("format_id")
                        .and_then(|v| v.as_str())
                        .unwrap_or("top")
                        .to_string(),
                    client_tag,
                    stream_url,
                    headers: extract_safe_headers(json, None),
                    content_type: mime.to_string(),
                    bitrate: top_abr,
                    title,
                    artist,
                    duration,
                });
            }
        }
    }

    out.truncate(MAX_FORMAT_CANDIDATES);
    out
}

/// Fallback search via yt-dlp when native InnerTube search fails or returns 0 hits.
/// Uses --no-js-runtimes + --flat-playlist + `--` argument barrier for speed and safety.
pub async fn search_youtube_fallback(
    clean_query: &str,
    limit: usize,
    ytdlp_bin: Option<&Path>,
    js_runtime: Option<&(String, PathBuf)>,
    perf: &PerfLogger,
) -> Result<Vec<crate::youtube::SearchResultItem>, String> {
    let t0 = Instant::now();
    let safe_limit = limit.clamp(1, 10);
    let search_spec = format!("ytsearch{}:{}", safe_limit, clean_query);

    let mut cmd = new_ytdlp_command(ytdlp_bin);
    cmd.args([
        "--ignore-config",
        "--no-cache-dir",
        "--no-warnings",
        "--force-ipv4",
    ]);
    apply_profile_args(&mut cmd, EXTRACTION_PROFILES[0], js_runtime);
    cmd.args([
        "--socket-timeout",
        "10",
        "--flat-playlist",
        "--extractor-args",
        "youtube:player_skip=configs,webpage",
        "--dump-single-json",
        "--",
    ])
    .arg(&search_spec);

    let output = timeout(Duration::from_secs(20), cmd.output())
        .await
        .map_err(|_| "Tiempo de espera agotado al buscar en YouTube.".to_string())?
        .map_err(|e| format!("Error al ejecutar yt-dlp: {}", e))?;

    if !output.status.success() {
        let stderr = collect_stderr(&output.stderr);
        let first = stderr.split(" | ").next().unwrap_or("Error en búsqueda.");
        perf.log(
            "ytdlp.search_fallback.error",
            &format!("ms={} err={}", t0.elapsed().as_millis(), first),
        );
        return Err(format!("No se pudo buscar en YouTube: {}", first));
    }

    let json: Value = serde_json::from_slice(&output.stdout)
        .map_err(|_| "No se pudo interpretar la respuesta de búsqueda.".to_string())?;

    let mut items = Vec::new();
    let mut seen = HashSet::new();
    if let Some(entries) = json.get("entries").and_then(|v| v.as_array()) {
        for entry in entries {
            let Some(id) = entry.get("id").and_then(|v| v.as_str()) else {
                continue;
            };
            if !is_valid_yt_id(id) || !seen.insert(id.to_string()) {
                continue;
            }
            let raw_title = entry
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if raw_title.is_empty()
                || raw_title == "[Deleted video]"
                || raw_title == "[Private video]"
            {
                continue;
            }
            let artist = entry
                .get("uploader")
                .or_else(|| entry.get("channel"))
                .and_then(|v| v.as_str())
                .unwrap_or("YouTube")
                .trim()
                .to_string();
            let duration = entry
                .get("duration")
                .and_then(|v| v.as_f64())
                .filter(|&d| d > 0.0);
            let live_status = entry
                .get("live_status")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let is_live = live_status == "is_live"
                || entry
                    .get("is_live")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
            let lower_artist = artist.to_lowercase();
            let is_official_audio =
                !is_live && (lower_artist.ends_with(" - topic") || lower_artist.ends_with(" - tema"));
            let title = if is_official_audio {
                crate::youtube::clean_music_title(raw_title)
            } else {
                raw_title.to_string()
            };

            items.push(crate::youtube::SearchResultItem {
                id: id.to_string(),
                title,
                artist,
                duration,
                source: "remote".to_string(),
                target: format!("https://www.youtube.com/watch?v={}", id),
                is_official_audio,
                is_live,
            });
        }
    }

    // Float Official Audio to slot #1 if found
    if let Some(pos) = items.iter().position(|i| i.is_official_audio) {
        if pos > 0 {
            let item = items.remove(pos);
            items.insert(0, item);
        }
    }

    perf.log(
        "ytdlp.search_fallback.ok",
        &format!("results={} ms={}", items.len(), t0.elapsed().as_millis()),
    );
    Ok(items)
}

/// Fallback related tracks via yt-dlp YouTube Radio Mix (list=RD<id>) if InnerTube /next fails.
pub async fn fetch_related_fallback(
    seed_video_id: &str,
    exclude_ids: &[String],
    limit: usize,
    ytdlp_bin: Option<&Path>,
    js_runtime: Option<&(String, PathBuf)>,
    perf: &PerfLogger,
) -> Result<Vec<crate::youtube::SearchResultItem>, String> {
    if !is_valid_yt_id(seed_video_id) {
        return Err("ID de vídeo semilla no válido.".to_string());
    }
    let t0 = Instant::now();
    let mix_url = format!(
        "https://www.youtube.com/watch?v={}&list=RD{}",
        seed_video_id, seed_video_id
    );
    let mut cmd = new_ytdlp_command(ytdlp_bin);
    cmd.args([
        "--ignore-config",
        "--no-cache-dir",
        "--no-warnings",
        "--force-ipv4",
    ]);
    apply_profile_args(&mut cmd, EXTRACTION_PROFILES[0], js_runtime);
    cmd.args([
        "--socket-timeout",
        "10",
        "--flat-playlist",
        "--playlist-end",
        "18",
        "--extractor-args",
        "youtube:player_skip=configs,webpage",
        "--dump-single-json",
        "--",
    ])
    .arg(&mix_url);

    let output = timeout(Duration::from_secs(20), cmd.output())
        .await
        .map_err(|_| "Tiempo de espera agotado buscando relacionadas.".to_string())?
        .map_err(|e| format!("Error ejecutando yt-dlp: {}", e))?;

    if !output.status.success() {
        let stderr = collect_stderr(&output.stderr);
        let first = stderr.split(" | ").next().unwrap_or("Error en relacionadas.");
        perf.log(
            "ytdlp.discover_fallback.error",
            &format!("ms={} err={}", t0.elapsed().as_millis(), first),
        );
        return Err(format!("No se pudieron obtener canciones relacionadas: {}", first));
    }

    let json: Value = serde_json::from_slice(&output.stdout)
        .map_err(|_| "Respuesta de Mix no válida.".to_string())?;
    let excl: HashSet<&str> = exclude_ids.iter().map(|s| s.as_str()).collect();
    let safe_limit = limit.clamp(2, 16);
    let mut items = Vec::new();
    let mut seen = HashSet::new();

    if let Some(entries) = json.get("entries").and_then(|v| v.as_array()) {
        for entry in entries {
            let Some(id) = entry.get("id").and_then(|v| v.as_str()) else {
                continue;
            };
            if id == seed_video_id
                || excl.contains(id)
                || !is_valid_yt_id(id)
                || !seen.insert(id.to_string())
            {
                continue;
            }
            let raw_title = entry.get("title").and_then(|v| v.as_str()).unwrap_or("").trim();
            if raw_title.is_empty()
                || raw_title == "[Deleted video]"
                || raw_title == "[Private video]"
                || crate::discover_ranker::DiscoverRanker::is_non_music_junk_title(raw_title, false)
            {
                continue;
            }
            let duration = entry.get("duration").and_then(|v| v.as_f64());
            if let Some(d) = duration {
                if !(90.0..=600.0).contains(&d) {
                    continue;
                }
            }
            let artist = entry
                .get("uploader")
                .or_else(|| entry.get("channel"))
                .and_then(|v| v.as_str())
                .unwrap_or("YouTube")
                .trim()
                .to_string();
            let lower_artist = artist.to_lowercase();
            let is_official_audio =
                lower_artist.ends_with(" - topic") || lower_artist.ends_with(" - tema");

            items.push(crate::youtube::SearchResultItem {
                id: id.to_string(),
                title: crate::youtube::clean_music_title(raw_title),
                artist,
                duration,
                source: "remote".to_string(),
                target: format!("https://www.youtube.com/watch?v={}", id),
                is_official_audio,
                is_live: false,
            });
            if items.len() >= safe_limit {
                break;
            }
        }
    }

    perf.log(
        "ytdlp.discover_fallback.ok",
        &format!("results={} ms={}", items.len(), t0.elapsed().as_millis()),
    );
    Ok(items)
}
