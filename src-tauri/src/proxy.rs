use crate::perflog::PerfLogger;
use crate::security::{
    audio_mime_for_extension, constant_time_eq, generate_session_token, is_valid_skin_id,
    normalize_skin_asset_relpath, safe_resolve_inside, safe_resolve_skin_asset,
    skin_asset_mime_for_extension, validate_https_url, verify_host_not_private,
};
use axum::body::Body;
use axum::extract::{Path as AxumPath, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::Response;
use axum::routing::get;
use axum::Router;
use futures_util::TryStreamExt;
use reqwest::redirect::Policy;
use std::collections::{HashMap, VecDeque};
use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use url::Url;

const MAX_REGISTERED_STREAMS: usize = 64;
const MAX_REDIRECTS: usize = 3;
const HOST_CACHE_TTL: Duration = Duration::from_secs(180);
const PROBE_HTTP_TIMEOUT: Duration = Duration::from_secs(6);
const STREAM_HEADERS_TIMEOUT: Duration = Duration::from_secs(12);
// YouTube IOS/adaptive streams reject open-ended `bytes=0-` with 403; bounded chunks get 206.
// macOS uses its own dedicated range strategy in `macos_audio.rs`.
#[cfg(not(target_os = "macos"))]
const GOOGLEVIDEO_CHUNK_BYTES: u64 = 1024 * 1024;

#[derive(Clone)]
pub struct RegisteredStream {
    pub url: Url,
    pub headers: Vec<(String, String)>,
    pub content_type: String,
    pub total_len: Option<u64>,
}

#[derive(Clone)]
pub struct ProxyState {
    pub token: String,
    pub port: u16,
    pub media_dir: PathBuf,
    pub skins_dirs: Vec<PathBuf>,
    client: reqwest::Client,
    streams: Arc<RwLock<StreamStore>>,
    verified_hosts: Arc<RwLock<HashMap<String, Instant>>>,
    perf: PerfLogger,
}

struct StreamStore {
    map: HashMap<String, RegisteredStream>,
    order: VecDeque<String>,
}

impl ProxyState {
    pub async fn start(
        media_dir: PathBuf,
        skins_dirs: Vec<PathBuf>,
        perf: PerfLogger,
    ) -> Result<Self, String> {
        let client = reqwest::Client::builder()
            .redirect(Policy::none())
            .local_address(IpAddr::V4(Ipv4Addr::UNSPECIFIED))
            .tcp_nodelay(true)
            .pool_max_idle_per_host(8)
            .pool_idle_timeout(Duration::from_secs(90))
            .connect_timeout(Duration::from_secs(12))
            .build()
            .map_err(|e| format!("No se pudo crear el cliente HTTP: {}", e))?;

        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .map_err(|e| format!("No se pudo abrir el proxy local en 127.0.0.1: {}", e))?;

        let port = listener
            .local_addr()
            .map_err(|e| format!("Error leyendo puerto local: {}", e))?
            .port();

        let state = Self {
            token: generate_session_token(),
            port,
            media_dir,
            skins_dirs,
            client,
            streams: Arc::new(RwLock::new(StreamStore {
                map: HashMap::new(),
                order: VecDeque::new(),
            })),
            verified_hosts: Arc::new(RwLock::new(HashMap::new())),
            perf,
        };

        let router_state = state.clone();
        let app = Router::new()
            .route("/stream/{token}/{id}", get(handle_remote_stream))
            .route("/local/{token}/{filename}", get(handle_local_file))
            .route("/skin/{token}/{skin_id}/{*asset_path}", get(handle_skin_asset))
            .with_state(router_state);

        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        Ok(state)
    }

    pub async fn register_stream(&self, stream: RegisteredStream) -> String {
        let id = generate_session_token()[..16].to_string();
        let mut store = self.streams.write().await;
        if store.order.len() >= MAX_REGISTERED_STREAMS {
            if let Some(oldest) = store.order.pop_front() {
                store.map.remove(&oldest);
            }
        }
        store.map.insert(id.clone(), stream);
        store.order.push_back(id.clone());
        format!("http://127.0.0.1:{}/stream/{}/{}", self.port, self.token, id)
    }

    pub fn http_client(&self) -> &reqwest::Client {
        &self.client
    }

    pub async fn verify_host_public(&self, url: &Url) -> Result<(), String> {
        self.verify_host_cached(url)
            .await
            .map_err(|_| "Host bloqueado por protección anti-SSRF.".to_string())
    }

    pub async fn probe_stream_full(
        &self,
        url: &Url,
        headers: &[(String, String)],
    ) -> Result<(u16, Option<u64>, &'static str), String> {
        // 1. Probe start of stream (bounded by PROBE_HTTP_TIMEOUT so stalled CDN nodes never hang)
        let resp = fetch_with_safe_redirects(
            self,
            url,
            headers,
            Some("bytes=0-1"),
            PROBE_HTTP_TIMEOUT,
        )
        .await
        .map_err(|s| format!("start HTTP {}", s.as_u16()))?;
        let status = resp.status().as_u16();
        if status != 200 && status != 206 {
            return Ok((status, None, "start"));
        }

        let total_len = resp
            .headers()
            .get(header::CONTENT_RANGE)
            .and_then(|v| v.to_str().ok())
            .and_then(|cr| cr.rsplit_once('/'))
            .and_then(|(_, tot)| tot.parse::<u64>().ok())
            .or_else(|| {
                url.query_pairs()
                    .find(|(k, _)| k == "clen")
                    .and_then(|(_, v)| v.parse::<u64>().ok())
            });

        // 2. Always probe near the end too: YouTube can allow `bytes=0-1` while returning 403
        //    on the rest of the stream (including < 1 MB format 139/249 tracks on short songs).
        if let Some(tot) = total_len {
            if tot > 64 {
                let tail_start = tot - 2;
                let tail_end = tot - 1;
                let tail_range = format!("bytes={}-{}", tail_start, tail_end);
                let tail_resp = fetch_with_safe_redirects(
                    self,
                    url,
                    headers,
                    Some(&tail_range),
                    PROBE_HTTP_TIMEOUT,
                )
                .await
                .map_err(|s| format!("tail HTTP {}", s.as_u16()))?;
                let tail_status = tail_resp.status().as_u16();
                if tail_status != 200 && tail_status != 206 {
                    return Ok((tail_status, total_len, "tail"));
                }
            }
        }

        Ok((status, total_len, "ok"))
    }

    pub fn local_file_url(&self, filename: &str) -> String {
        let encoded = urlencoding_segment(filename);
        format!(
            "http://127.0.0.1:{}/local/{}/{}",
            self.port, self.token, encoded
        )
    }

    pub fn skin_asset_base_url(&self, skin_id: &str) -> String {
        format!(
            "http://127.0.0.1:{}/skin/{}/{}",
            self.port, self.token, skin_id
        )
    }

    async fn verify_host_cached(&self, url: &Url) -> Result<(), StatusCode> {
        let Some(host) = url.host_str() else {
            return Err(StatusCode::FORBIDDEN);
        };
        let key = format!(
            "{}:{}",
            host.to_ascii_lowercase(),
            url.port_or_known_default().unwrap_or(443)
        );
        {
            let cache = self.verified_hosts.read().await;
            if let Some(ts) = cache.get(&key) {
                if ts.elapsed() < HOST_CACHE_TTL {
                    return Ok(());
                }
            }
        }

        verify_host_not_private(url)
            .await
            .map_err(|_| StatusCode::FORBIDDEN)?;

        let mut cache = self.verified_hosts.write().await;
        if cache.len() > 128 {
            cache.retain(|_, ts| ts.elapsed() < HOST_CACHE_TTL);
        }
        cache.insert(key, Instant::now());
        Ok(())
    }
}

fn urlencoding_segment(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        let keep = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~');
        if keep {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn allowed_cors_origin(req_headers: &HeaderMap) -> Option<HeaderValue> {
    let origin = req_headers.get(header::ORIGIN)?.to_str().ok()?;
    if origin == "http://tauri.localhost"
        || origin == "https://tauri.localhost"
        || origin == "tauri://localhost"
        || origin.starts_with("http://127.0.0.1:")
        || origin.starts_with("http://localhost:")
    {
        HeaderValue::from_str(origin).ok()
    } else {
        None
    }
}

fn apply_cors_headers(
    builder: axum::http::response::Builder,
    req_headers: &HeaderMap,
) -> axum::http::response::Builder {
    if let Some(origin) = allowed_cors_origin(req_headers) {
        builder
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin)
            .header(header::VARY, "Origin")
    } else {
        builder
    }
}

fn sanitize_range_header(req_headers: &HeaderMap) -> Option<String> {
    let raw = req_headers.get(header::RANGE)?.to_str().ok()?.trim();
    if !raw.starts_with("bytes=") || raw.len() > 64 {
        return None;
    }
    let spec = &raw[6..];
    if spec.chars().all(|c| c.is_ascii_digit() || c == '-') {
        Some(raw.to_string())
    } else {
        None
    }
}

async fn fetch_with_safe_redirects(
    state: &ProxyState,
    initial_url: &Url,
    headers: &[(String, String)],
    range: Option<&str>,
    headers_timeout: Duration,
) -> Result<reqwest::Response, StatusCode> {
    let mut current_url = initial_url.clone();

    for _ in 0..=MAX_REDIRECTS {
        state.verify_host_cached(&current_url).await?;

        let mut req = state.client.get(current_url.clone());
        for (k, v) in headers {
            req = req.header(k.as_str(), v.as_str());
        }
        if let Some(r) = range {
            req = req.header(header::RANGE, r);
        }

        // Bound TTFB / response-header wait so dead keep-alive sockets or stalled CDN nodes
        // fail fast with 504 instead of hanging `prepare_track` forever.
        let resp = tokio::time::timeout(headers_timeout, req.send())
            .await
            .map_err(|_| StatusCode::GATEWAY_TIMEOUT)?
            .map_err(|_| StatusCode::BAD_GATEWAY)?;
        if resp.status().is_redirection() {
            let loc = resp
                .headers()
                .get(header::LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or(StatusCode::BAD_GATEWAY)?;
            let next = current_url
                .join(loc)
                .map_err(|_| StatusCode::BAD_GATEWAY)?;
            current_url = validate_https_url(next.as_str()).map_err(|_| StatusCode::FORBIDDEN)?;
            continue;
        }
        return Ok(resp);
    }

    Err(StatusCode::BAD_GATEWAY)
}

#[cfg(target_os = "macos")]
fn bound_googlevideo_range(
    url: &Url,
    range: Option<String>,
    total_len: Option<u64>,
) -> Option<String> {
    crate::macos_audio::bound_googlevideo_range(url, range, total_len)
}

#[cfg(not(target_os = "macos"))]
fn bound_googlevideo_range(url: &Url, range: Option<String>, total_len: Option<u64>) -> Option<String> {
    let host = url.host_str().unwrap_or("").to_ascii_lowercase();
    if !host.ends_with(".googlevideo.com") && host != "googlevideo.com" {
        return range;
    }

    let max_end = total_len.filter(|&t| t > 0).map(|t| t - 1);
    let make_bounded = |start: u64| -> String {
        let mut end = start.saturating_add(GOOGLEVIDEO_CHUNK_BYTES - 1);
        if let Some(m) = max_end {
            end = end.min(m);
        }
        format!("bytes={}-{}", start, end)
    };

    match range {
        Some(r) => {
            if let Some(start_s) = r.strip_prefix("bytes=").and_then(|s| s.strip_suffix('-')) {
                if let Ok(start) = start_s.parse::<u64>() {
                    return Some(make_bounded(start));
                }
            }
            Some(r)
        }
        None => Some(make_bounded(0)),
    }
}

async fn handle_remote_stream(
    State(state): State<ProxyState>,
    AxumPath((token, id)): AxumPath<(String, String)>,
    req_headers: HeaderMap,
) -> Response {
    if !constant_time_eq(&token, &state.token) {
        return Response::builder()
            .status(StatusCode::FORBIDDEN)
            .body(Body::empty())
            .unwrap();
    }

    let entry = {
        let store = state.streams.read().await;
        store.map.get(&id).cloned()
    };

    let Some(stream) = entry else {
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::empty())
            .unwrap();
    };

    let t_req = Instant::now();
    let raw_range = sanitize_range_header(&req_headers);
    let range = bound_googlevideo_range(&stream.url, raw_range.clone(), stream.total_len);
    let upstream = match fetch_with_safe_redirects(
        &state,
        &stream.url,
        &stream.headers,
        range.as_deref(),
        STREAM_HEADERS_TIMEOUT,
    )
    .await
    {
        Ok(r) => r,
        Err(status) => {
            state.perf.log(
                "proxy.stream.error",
                &format!(
                    "id={} status={} range={} ttfb_ms={}",
                    id,
                    status.as_u16(),
                    range.as_deref().unwrap_or("-"),
                    t_req.elapsed().as_millis()
                ),
            );
            return Response::builder()
                .status(status)
                .body(Body::empty())
                .unwrap();
        }
    };

    let status = StatusCode::from_u16(upstream.status().as_u16()).unwrap_or(StatusCode::OK);
    let content_type = upstream
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or(&stream.content_type)
        .to_string();
    let content_len = upstream
        .headers()
        .get(header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("-");
    let content_range = upstream
        .headers()
        .get(header::CONTENT_RANGE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("-");

    state.perf.log(
        "proxy.stream.ttfb",
        &format!(
            "id={} status={} req_range={} resp_range={} len={} mime={} ttfb_ms={}",
            id,
            status.as_u16(),
            range.as_deref().unwrap_or("-"),
            content_range,
            content_len,
            content_type,
            t_req.elapsed().as_millis()
        ),
    );

    let mut builder = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, &content_type)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CACHE_CONTROL, "no-store");

    builder = apply_cors_headers(builder, &req_headers);

    if let Some(len) = upstream.headers().get(header::CONTENT_LENGTH) {
        builder = builder.header(header::CONTENT_LENGTH, len.clone());
    }
    if let Some(cr) = upstream.headers().get(header::CONTENT_RANGE) {
        builder = builder.header(header::CONTENT_RANGE, cr.clone());
    }

    #[cfg(target_os = "macos")]
    let macos_patch_meta = {
        let parsed_len = upstream
            .headers()
            .get(header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse::<u64>().ok());
        let cr_str = upstream
            .headers()
            .get(header::CONTENT_RANGE)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());
        (parsed_len, cr_str)
    };

    let byte_stream = upstream
        .bytes_stream()
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e));

    #[cfg(target_os = "macos")]
    {
        let (parsed_len, cr_str) = macos_patch_meta;
        if crate::macos_audio::should_patch_mp4_response(
            status.as_u16(),
            &content_type,
            cr_str.as_deref(),
            parsed_len,
        ) {
            let (patched, patched_stream) =
                crate::macos_audio::patch_mp4_byte_stream(byte_stream).await;
            if patched {
                state.perf.log(
                    "proxy.macos.moov_patch",
                    &format!("id={} patched=true len={}", id, parsed_len.unwrap_or(0)),
                );
            }
            return builder.body(Body::from_stream(patched_stream)).unwrap();
        }
    }

    builder.body(Body::from_stream(byte_stream)).unwrap()
}

async fn handle_local_file(
    State(state): State<ProxyState>,
    AxumPath((token, filename)): AxumPath<(String, String)>,
    req_headers: HeaderMap,
) -> Response {
    if !constant_time_eq(&token, &state.token) {
        return Response::builder()
            .status(StatusCode::FORBIDDEN)
            .body(Body::empty())
            .unwrap();
    }

    let Ok(path) = safe_resolve_inside(&state.media_dir, &filename) else {
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::empty())
            .unwrap();
    };

    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
    let Some(mime) = audio_mime_for_extension(ext) else {
        return Response::builder()
            .status(StatusCode::UNSUPPORTED_MEDIA_TYPE)
            .body(Body::empty())
            .unwrap();
    };

    let Ok(mut file) = File::open(&path).await else {
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::empty())
            .unwrap();
    };
    let Ok(meta) = file.metadata().await else {
        return Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(Body::empty())
            .unwrap();
    };
    let total_len = meta.len();

    if let Some(range_str) = sanitize_range_header(&req_headers) {
        if let Some((start, end)) = parse_byte_range(&range_str, total_len) {
            let chunk_len = end - start + 1;
            if file.seek(SeekFrom::Start(start)).await.is_ok() {
                let mut buf = vec![0u8; chunk_len.min(1024 * 1024 * 4) as usize];
                let to_read = buf.len();
                if let Ok(n) = file.read(&mut buf[..to_read]).await {
                    buf.truncate(n);
                    let actual_end = start + (n as u64).saturating_sub(1);
                    let mut builder = Response::builder()
                        .status(StatusCode::PARTIAL_CONTENT)
                        .header(header::CONTENT_TYPE, mime)
                        .header(header::ACCEPT_RANGES, "bytes")
                        .header(header::CONTENT_LENGTH, n)
                        .header(
                            header::CONTENT_RANGE,
                            format!("bytes {}-{}/{}", start, actual_end, total_len),
                        )
                        .header(header::CACHE_CONTROL, "no-store");
                    builder = apply_cors_headers(builder, &req_headers);
                    return builder.body(Body::from(buf)).unwrap();
                }
            }
        }
    }

    let Ok(bytes) = tokio::fs::read(&path).await else {
        return Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(Body::empty())
            .unwrap();
    };

    let mut builder = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, bytes.len())
        .header(header::CACHE_CONTROL, "no-store");
    builder = apply_cors_headers(builder, &req_headers);
    builder.body(Body::from(bytes)).unwrap()
}

async fn handle_skin_asset(
    State(state): State<ProxyState>,
    AxumPath((token, skin_id, asset_path)): AxumPath<(String, String, String)>,
    req_headers: HeaderMap,
) -> Response {
    if !constant_time_eq(&token, &state.token) {
        return Response::builder()
            .status(StatusCode::FORBIDDEN)
            .body(Body::empty())
            .unwrap();
    }
    if !is_valid_skin_id(&skin_id) {
        return Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .body(Body::empty())
            .unwrap();
    }
    let Ok(segments) = normalize_skin_asset_relpath(&asset_path) else {
        return Response::builder()
            .status(StatusCode::FORBIDDEN)
            .body(Body::empty())
            .unwrap();
    };
    let ext = segments
        .last()
        .and_then(|s| std::path::Path::new(s).extension())
        .and_then(|e| e.to_str())
        .unwrap_or("");
    let Some(mime) = skin_asset_mime_for_extension(ext) else {
        return Response::builder()
            .status(StatusCode::UNSUPPORTED_MEDIA_TYPE)
            .body(Body::empty())
            .unwrap();
    };

    let mut resolved_path: Option<PathBuf> = None;
    for skins_root in &state.skins_dirs {
        let candidate_skin_dir = skins_root.join(&skin_id);
        let Ok(meta) = std::fs::symlink_metadata(&candidate_skin_dir) else {
            continue;
        };
        if meta.file_type().is_symlink() || !meta.is_dir() {
            continue;
        }
        if let Ok(path) = safe_resolve_skin_asset(&candidate_skin_dir, &segments) {
            resolved_path = Some(path);
            break;
        }
    }

    let Some(path) = resolved_path else {
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::empty())
            .unwrap();
    };

    let Ok(bytes) = tokio::fs::read(&path).await else {
        return Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(Body::empty())
            .unwrap();
    };

    let mut builder = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CONTENT_LENGTH, bytes.len())
        .header("X-Content-Type-Options", "nosniff")
        .header(
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; style-src 'unsafe-inline'; sandbox",
        )
        .header(header::CACHE_CONTROL, "no-store");
    builder = apply_cors_headers(builder, &req_headers);
    builder.body(Body::from(bytes)).unwrap()
}

fn parse_byte_range(range: &str, total: u64) -> Option<(u64, u64)> {
    if total == 0 {
        return None;
    }
    let spec = range.strip_prefix("bytes=")?;
    let (start_s, end_s) = spec.split_once('-')?;
    let start: u64 = if start_s.is_empty() {
        let suffix: u64 = end_s.parse().ok()?;
        total.saturating_sub(suffix)
    } else {
        start_s.parse().ok()?
    };
    let end: u64 = if end_s.is_empty() || start_s.is_empty() {
        total - 1
    } else {
        end_s.parse::<u64>().ok()?.min(total - 1)
    };
    if start > end || start >= total {
        return None;
    }
    Some((start, end))
}
