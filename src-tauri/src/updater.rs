use crate::perflog::PerfLogger;
use crate::security::verify_host_not_private;
use crate::ytdlp;
use futures_util::StreamExt;
use reqwest::redirect::Policy;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use url::Url;

/// Strictly official yt-dlp GitHub Releases API endpoint.
const OFFICIAL_RELEASE_API: &str = "https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest";
const OFFICIAL_REPO_PREFIX: &str = "https://github.com/yt-dlp/yt-dlp/releases/download/";
const MAX_CHECKSUMS_BYTES: usize = 512 * 1024;
const MAX_BINARY_BYTES: u64 = 50 * 1024 * 1024;
const HTTP_TIMEOUT: Duration = Duration::from_secs(90);

#[derive(Debug, Clone, Serialize)]
pub struct YtdlpUpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub official_source: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct YtdlpUpdateResult {
    pub version: String,
    pub sha256_short: String,
    pub installed_path: PathBuf,
}

#[cfg(target_os = "windows")]
fn platform_asset_name() -> &'static str {
    "yt-dlp.exe"
}

#[cfg(target_os = "macos")]
fn platform_asset_name() -> &'static str {
    "yt-dlp_macos"
}

#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
fn platform_asset_name() -> &'static str {
    "yt-dlp_linux_aarch64"
}

#[cfg(all(not(target_os = "windows"), not(target_os = "macos"), not(all(target_os = "linux", target_arch = "aarch64"))))]
fn platform_asset_name() -> &'static str {
    "yt-dlp_linux"
}

#[cfg(target_os = "windows")]
fn installed_binary_name() -> &'static str {
    "yt-dlp.exe"
}

#[cfg(not(target_os = "windows"))]
fn installed_binary_name() -> &'static str {
    "yt-dlp"
}

/// Strictly allow ONLY official GitHub hosts over HTTPS (no third-party mirrors or HTTP).
fn is_allowed_official_url(url: &Url) -> bool {
    if url.scheme() != "https" || url.username() != "" || url.password().is_some() {
        return false;
    }
    let Some(host) = url.host_str() else {
        return false;
    };
    let lower = host.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "api.github.com"
            | "github.com"
            | "objects.githubusercontent.com"
            | "release-assets.githubusercontent.com"
    )
}

fn build_official_client() -> Result<reqwest::Client, String> {
    let redirect_policy = Policy::custom(|attempt| {
        if attempt.previous().len() >= 5 {
            return attempt.error("Demasiadas redirecciones al descargar yt-dlp.");
        }
        if !is_allowed_official_url(attempt.url()) {
            return attempt.error("Redirección bloqueada: host fuera de GitHub oficial.");
        }
        attempt.follow()
    });

    reqwest::Client::builder()
        .redirect(redirect_policy)
        .timeout(HTTP_TIMEOUT)
        .connect_timeout(Duration::from_secs(12))
        .user_agent(format!("WenVox/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| format!("No se pudo iniciar cliente HTTP seguro: {}", e))
}

fn is_valid_release_tag(tag: &str) -> bool {
    !tag.is_empty()
        && tag.len() <= 32
        && tag
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

fn parse_date_version(ver: &str) -> Option<Vec<u32>> {
    let trimmed = ver.trim().trim_start_matches('v');
    let parts: Vec<u32> = trimmed
        .split('.')
        .map(|p| p.parse::<u32>().ok())
        .collect::<Option<Vec<_>>>()?;
    if parts.len() >= 3 {
        Some(parts)
    } else {
        None
    }
}

pub fn version_is_newer(current: &str, latest: &str) -> bool {
    let cur = current.trim();
    let lat = latest.trim();
    if lat.is_empty() {
        return false;
    }
    if cur.is_empty() || cur.eq_ignore_ascii_case("unknown") || cur == "?" {
        return true;
    }
    match (parse_date_version(cur), parse_date_version(lat)) {
        (Some(c), Some(l)) => l > c,
        _ => cur != lat,
    }
}

/// Parses yt-dlp's official `SHA2-256SUMS` manifest for the exact target filename.
pub fn parse_sha256sums_for_asset(manifest: &str, asset_name: &str) -> Option<String> {
    for line in manifest.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(raw_name) = parts.next() else {
            continue;
        };
        let clean_name = raw_name.trim_start_matches('*');
        if clean_name == asset_name
            && hash.len() == 64
            && hash.chars().all(|c| c.is_ascii_hexdigit())
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn encode_hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

struct OfficialReleaseAssets {
    tag: String,
    binary_url: Url,
    checksums_url: Url,
}

async fn fetch_official_release(client: &reqwest::Client) -> Result<OfficialReleaseAssets, String> {
    let api_url =
        Url::parse(OFFICIAL_RELEASE_API).map_err(|_| "URL de GitHub API inválida.".to_string())?;
    verify_host_not_private(&api_url).await?;

    let resp = client
        .get(api_url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("No se pudo conectar con GitHub oficial: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!(
            "GitHub devolvió estado HTTP {} al comprobar yt-dlp.",
            resp.status().as_u16()
        ));
    }

    let body = resp
        .bytes()
        .await
        .map_err(|e| format!("Error leyendo respuesta de GitHub: {}", e))?;
    let json: Value = serde_json::from_slice(&body)
        .map_err(|_| "Respuesta JSON de GitHub no válida.".to_string())?;

    let tag = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if !is_valid_release_tag(&tag) {
        return Err("Etiqueta de versión oficial no válida.".to_string());
    }

    let assets = json
        .get("assets")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "La release oficial no contiene archivos adjuntos.".to_string())?;

    let target_bin = platform_asset_name();
    let mut binary_url: Option<Url> = None;
    let mut checksums_url: Option<Url> = None;

    for asset in assets {
        let name = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let dl = asset
            .get("browser_download_url")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if !dl.starts_with(OFFICIAL_REPO_PREFIX) {
            continue;
        }
        let Ok(parsed) = Url::parse(dl) else {
            continue;
        };
        if !is_allowed_official_url(&parsed) {
            continue;
        }
        if name == target_bin {
            binary_url = Some(parsed);
        } else if name == "SHA2-256SUMS" {
            checksums_url = Some(parsed);
        }
    }

    let binary_url = binary_url.ok_or_else(|| {
        format!(
            "No se encontró '{}' en la release oficial {}.",
            target_bin, tag
        )
    })?;
    let checksums_url = checksums_url.ok_or_else(|| {
        "No se encontró SHA2-256SUMS en la release oficial (descarga cancelada por seguridad)."
            .to_string()
    })?;

    Ok(OfficialReleaseAssets {
        tag,
        binary_url,
        checksums_url,
    })
}

pub async fn check_official_ytdlp_update(
    current_version: &str,
    perf: &PerfLogger,
) -> Result<YtdlpUpdateInfo, String> {
    let t0 = Instant::now();
    let client = build_official_client()?;
    let release = fetch_official_release(&client).await?;
    let update_available = version_is_newer(current_version, &release.tag);

    perf.log(
        "ytdlp.update.check",
        &format!(
            "current={} latest={} available={} ms={}",
            current_version,
            release.tag,
            update_available,
            t0.elapsed().as_millis()
        ),
    );

    Ok(YtdlpUpdateInfo {
        current_version: current_version.to_string(),
        latest_version: release.tag,
        update_available,
        official_source: "github.com/yt-dlp/yt-dlp".to_string(),
    })
}

pub async fn install_official_ytdlp_update(
    update_dir: &Path,
    perf: &PerfLogger,
) -> Result<YtdlpUpdateResult, String> {
    let t0 = Instant::now();
    let client = build_official_client()?;
    let release = fetch_official_release(&client).await?;

    // 1. Download & parse official SHA2-256SUMS
    verify_host_not_private(&release.checksums_url).await?;
    let sums_resp = client
        .get(release.checksums_url.clone())
        .send()
        .await
        .map_err(|e| format!("No se pudo descargar SHA2-256SUMS oficial: {}", e))?;
    if !sums_resp.status().is_success() {
        return Err(format!(
            "Error HTTP {} al descargar SHA2-256SUMS oficial.",
            sums_resp.status().as_u16()
        ));
    }
    let sums_bytes = sums_resp
        .bytes()
        .await
        .map_err(|e| format!("Error leyendo SHA2-256SUMS: {}", e))?;
    if sums_bytes.len() > MAX_CHECKSUMS_BYTES {
        return Err("Archivo SHA2-256SUMS demasiado grande.".to_string());
    }
    let sums_text = String::from_utf8_lossy(&sums_bytes);
    let expected_sha = parse_sha256sums_for_asset(&sums_text, platform_asset_name())
        .ok_or_else(|| {
            format!(
                "SHA2-256SUMS oficial no contiene firma para '{}'.",
                platform_asset_name()
            )
        })?;

    // 2. Prepare confined target directory
    fs::create_dir_all(update_dir)
        .map_err(|e| format!("No se pudo crear carpeta de yt-dlp: {}", e))?;
    let canon_dir = fs::canonicalize(update_dir)
        .map_err(|e| format!("No se pudo resolver carpeta de yt-dlp: {}", e))?;

    let final_path = canon_dir.join(installed_binary_name());
    let temp_path = canon_dir.join(format!("{}.new", installed_binary_name()));
    let backup_path = canon_dir.join(format!("{}.old", installed_binary_name()));

    // Refuse symlink targets inside update directory
    for p in [&final_path, &temp_path, &backup_path] {
        if let Ok(meta) = fs::symlink_metadata(p) {
            if meta.file_type().is_symlink() {
                return Err("Ruta de actualización bloqueada (enlace simbólico).".to_string());
            }
        }
    }

    // 3. Stream-download official binary while computing SHA-256
    verify_host_not_private(&release.binary_url).await?;
    let bin_resp = client
        .get(release.binary_url.clone())
        .send()
        .await
        .map_err(|e| format!("No se pudo descargar yt-dlp oficial: {}", e))?;
    if !bin_resp.status().is_success() {
        return Err(format!(
            "Error HTTP {} al descargar binario oficial de yt-dlp.",
            bin_resp.status().as_u16()
        ));
    }
    if let Some(len) = bin_resp.content_length() {
        if len > MAX_BINARY_BYTES {
            return Err("El binario excede el límite máximo permitido (50 MB).".to_string());
        }
    }

    let mut file = fs::File::create(&temp_path)
        .map_err(|e| format!("No se pudo crear archivo temporal: {}", e))?;
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;
    let mut stream = bin_resp.bytes_stream();

    while let Some(chunk_res) = stream.next().await {
        let chunk = match chunk_res {
            Ok(c) => c,
            Err(e) => {
                drop(file);
                let _ = fs::remove_file(&temp_path);
                return Err(format!("Error descargando yt-dlp oficial: {}", e));
            }
        };
        downloaded = downloaded.saturating_add(chunk.len() as u64);
        if downloaded > MAX_BINARY_BYTES {
            drop(file);
            let _ = fs::remove_file(&temp_path);
            return Err("Descarga abortada: tamaño mayor de 50 MB.".to_string());
        }
        hasher.update(&chunk);
        if let Err(e) = file.write_all(&chunk) {
            drop(file);
            let _ = fs::remove_file(&temp_path);
            return Err(format!("Error escribiendo binario temporal: {}", e));
        }
    }
    if let Err(e) = file.flush() {
        drop(file);
        let _ = fs::remove_file(&temp_path);
        return Err(format!("Error finalizando escritura: {}", e));
    }
    drop(file);

    // 4. Verify SHA-256 bit-for-bit
    let actual_sha = encode_hex_lower(&hasher.finalize());
    if actual_sha != expected_sha {
        let _ = fs::remove_file(&temp_path);
        perf.log(
            "ytdlp.update.sha_mismatch",
            &format!("expected={} actual={}", &expected_sha[..12], &actual_sha[..12]),
        );
        return Err(
            "Verificación SHA-256 fallida: el archivo descargado no coincide con la firma oficial."
                .to_string(),
        );
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&temp_path, fs::Permissions::from_mode(0o755));
    }

    // 5. Smoke-test new binary with --version BEFORE touching the existing working binary
    let verified_ver = match ytdlp::check_ytdlp_version(Some(&temp_path), perf).await {
        Ok(v) if !v.is_empty() => v,
        Ok(_) => {
            let _ = fs::remove_file(&temp_path);
            return Err("El nuevo yt-dlp no devolvió una versión válida.".to_string());
        }
        Err(e) => {
            let _ = fs::remove_file(&temp_path);
            return Err(format!(
                "El binario verificado no pudo ejecutarse en la prueba previa: {}",
                e
            ));
        }
    };

    // 6. Safe atomic swap with rollback
    let _ = fs::remove_file(&backup_path);
    let had_existing = final_path.exists();
    if had_existing {
        if let Err(e) = fs::rename(&final_path, &backup_path) {
            let _ = fs::remove_file(&temp_path);
            return Err(format!(
                "No se pudo reemplazar yt-dlp (puede estar en uso ahora mismo): {}",
                e
            ));
        }
    }

    if let Err(e) = fs::rename(&temp_path, &final_path) {
        if had_existing {
            let _ = fs::rename(&backup_path, &final_path);
        }
        let _ = fs::remove_file(&temp_path);
        return Err(format!("No se pudo instalar la nueva versión: {}", e));
    }
    let _ = fs::remove_file(&backup_path);

    let sha_short = actual_sha.chars().take(12).collect::<String>();
    perf.log(
        "ytdlp.update.ok",
        &format!(
            "tag={} ver={} bytes={} sha256={} ms={}",
            release.tag,
            verified_ver,
            downloaded,
            sha_short,
            t0.elapsed().as_millis()
        ),
    );

    Ok(YtdlpUpdateResult {
        version: verified_ver,
        sha256_short: sha_short,
        installed_path: final_path,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_only_official_github_https_hosts() {
        assert!(is_allowed_official_url(
            &Url::parse("https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest").unwrap()
        ));
        assert!(is_allowed_official_url(
            &Url::parse("https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.12/yt-dlp.exe").unwrap()
        ));
        assert!(is_allowed_official_url(
            &Url::parse("https://objects.githubusercontent.com/github-production-release-asset/123").unwrap()
        ));
        assert!(is_allowed_official_url(
            &Url::parse("https://release-assets.githubusercontent.com/abc").unwrap()
        ));

        // Reject HTTP, lookalike hosts, local hosts, and arbitrary mirrors
        assert!(!is_allowed_official_url(
            &Url::parse("http://github.com/yt-dlp/yt-dlp/releases/download/x/yt-dlp.exe").unwrap()
        ));
        assert!(!is_allowed_official_url(
            &Url::parse("https://github.com.evil.example/yt-dlp.exe").unwrap()
        ));
        assert!(!is_allowed_official_url(
            &Url::parse("https://127.0.0.1/yt-dlp.exe").unwrap()
        ));
        assert!(!is_allowed_official_url(
            &Url::parse("https://mirror.randomsite.net/yt-dlp.exe").unwrap()
        ));
    }

    #[test]
    fn parses_official_sha256sums_manifest() {
        let sample = "\
0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef  yt-dlp_linux
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  yt-dlp.exe
bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb *yt-dlp_macos
short_invalid_hash  yt-dlp_broken
";
        assert_eq!(
            parse_sha256sums_for_asset(sample, "yt-dlp.exe"),
            Some("a".repeat(64))
        );
        assert_eq!(
            parse_sha256sums_for_asset(sample, "yt-dlp_macos"),
            Some("b".repeat(64))
        );
        assert_eq!(parse_sha256sums_for_asset(sample, "yt-dlp_broken"), None);
        assert_eq!(parse_sha256sums_for_asset(sample, "missing.exe"), None);
    }

    #[test]
    fn compares_ytdlp_date_versions() {
        assert!(version_is_newer("2026.03.17", "2026.12.12"));
        assert!(!version_is_newer("2026.12.12", "2026.12.12"));
        assert!(!version_is_newer("2026.12.12", "2026.03.17"));
        assert!(version_is_newer("unknown", "2026.12.12"));
        assert!(version_is_newer("2026.03.17", "2026.03.17.1"));
    }
}
