use std::collections::hash_map::RandomState;
use std::fs;
use std::hash::{BuildHasher, Hasher};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::{Path, PathBuf};
use url::Url;

const MAX_URL_LEN: usize = 2048;
const MAX_SKIN_BYTES: usize = 64 * 1024;

pub fn generate_session_token() -> String {
    let mut out = String::with_capacity(64);
    for i in 0u64..4 {
        let state = RandomState::new();
        let mut hasher = state.build_hasher();
        hasher.write_u64(i);
        hasher.write_u32(std::process::id());
        out.push_str(&format!("{:016x}", hasher.finish()));
    }
    out
}

pub fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn validate_https_url(raw: &str) -> Result<Url, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("La URL está vacía.".to_string());
    }
    if trimmed.len() > MAX_URL_LEN {
        return Err("La URL supera la longitud máxima permitida.".to_string());
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err("La URL contiene caracteres de control no permitidos.".to_string());
    }

    let parsed = Url::parse(trimmed).map_err(|_| "URL no válida.".to_string())?;
    if parsed.scheme() != "https" {
        return Err("Solo se permiten URLs con esquema https://.".to_string());
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("No se permiten credenciales incrustadas en la URL.".to_string());
    }

    let host = parsed
        .host_str()
        .ok_or_else(|| "La URL no tiene un host válido.".to_string())?
        .to_ascii_lowercase();

    if host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
    {
        return Err("Host local o interno bloqueado por política de seguridad.".to_string());
    }

    if let Ok(ip) = host.trim_matches(|c| c == '[' || c == ']').parse::<IpAddr>() {
        if is_forbidden_ip(ip) {
            return Err("Dirección IP privada o reservada bloqueada.".to_string());
        }
    }

    Ok(parsed)
}

pub async fn verify_host_not_private(url: &Url) -> Result<(), String> {
    let host = url
        .host_str()
        .ok_or_else(|| "Host ausente en la URL.".to_string())?;
    let port = url.port_or_known_default().unwrap_or(443);

    let addrs = tokio::net::lookup_host((host, port))
        .await
        .map_err(|e| format!("No se pudo resolver el dominio '{}': {}", host, e))?;

    let mut count = 0usize;
    for addr in addrs {
        count += 1;
        if is_forbidden_ip(addr.ip()) {
            return Err("Bloqueado por protección anti-SSRF (IP privada o reservada).".to_string());
        }
    }

    if count == 0 {
        return Err("El dominio no devolvió direcciones IP válidas.".to_string());
    }

    Ok(())
}

pub fn is_forbidden_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_forbidden_v4(v4),
        IpAddr::V6(v6) => is_forbidden_v6(v6),
    }
}

fn is_forbidden_v4(ip: Ipv4Addr) -> bool {
    let oct = ip.octets();
    let is_cgnat = oct[0] == 100 && (oct[1] & 0b1100_0000) == 0b0100_0000;
    let is_benchmark = oct[0] == 198 && (oct[1] == 18 || oct[1] == 19);
    let is_reserved = oct[0] >= 240;

    ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_unspecified()
        || ip.is_multicast()
        || is_cgnat
        || is_benchmark
        || is_reserved
}

fn is_forbidden_v6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return is_forbidden_v4(v4);
    }
    let seg0 = ip.segments()[0];
    let is_unique_local = (seg0 & 0xfe00) == 0xfc00;
    let is_link_local = (seg0 & 0xffc0) == 0xfe80;

    ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        || is_unique_local
        || is_link_local
}

pub fn is_safe_filename(name: &str) -> bool {
    if name.is_empty() || name.len() > 180 {
        return false;
    }
    if name == "." || name == ".." {
        return false;
    }
    if name.contains('/') || name.contains('\\') || name.contains("..") || name.contains('\0') {
        return false;
    }
    !name.chars().any(|c| c.is_control())
}

pub fn safe_resolve_inside(base_dir: &Path, filename: &str) -> Result<PathBuf, String> {
    if !is_safe_filename(filename) {
        return Err("Nombre de archivo no permitido.".to_string());
    }

    let canon_base = fs::canonicalize(base_dir)
        .map_err(|_| "Directorio base no accesible.".to_string())?;
    let candidate = canon_base.join(filename);

    let meta = fs::symlink_metadata(&candidate)
        .map_err(|_| "El archivo solicitado no existe.".to_string())?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err("Solo se permiten archivos regulares (sin enlaces simbólicos).".to_string());
    }

    let canon_target = fs::canonicalize(&candidate)
        .map_err(|_| "No se pudo validar la ruta del archivo.".to_string())?;

    if !canon_target.starts_with(&canon_base) {
        return Err("Acceso denegado: ruta fuera del directorio confinado.".to_string());
    }

    Ok(canon_target)
}

pub fn validate_skin_css(css: &str) -> Result<String, String> {
    if css.len() > MAX_SKIN_BYTES {
        return Err("La skin supera el tamaño máximo permitido (64 KB).".to_string());
    }
    let lower = css.to_ascii_lowercase();
    let forbidden_tokens = [
        "@import",
        "url(",
        "expression(",
        "javascript:",
        "</style",
        "behavior:",
        "-moz-binding",
    ];
    for token in forbidden_tokens {
        if lower.contains(token) {
            return Err(format!(
                "Skin bloqueada por política de seguridad: contiene '{}'.",
                token
            ));
        }
    }
    Ok(css.to_string())
}

pub fn audio_mime_for_extension(ext: &str) -> Option<&'static str> {
    match ext.to_ascii_lowercase().as_str() {
        "mp3" => Some("audio/mpeg"),
        "m4a" | "mp4" => Some("audio/mp4"),
        "webm" => Some("audio/webm"),
        "ogg" | "oga" => Some("audio/ogg"),
        "opus" => Some("audio/opus"),
        "wav" => Some("audio/wav"),
        "flac" => Some("audio/flac"),
        "aac" => Some("audio/aac"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

    #[test]
    fn url_validation_blocks_non_https_and_local_hosts() {
        assert!(validate_https_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ").is_ok());
        assert!(validate_https_url("http://www.youtube.com/watch?v=dQw4w9WgXcQ").is_err());
        assert!(validate_https_url("file:///C:/Windows/System32/cmd.exe").is_err());
        assert!(validate_https_url("https://localhost/test").is_err());
        assert!(validate_https_url("https://127.0.0.1/test").is_err());
        assert!(validate_https_url("https://192.168.1.1/test").is_err());
        assert!(validate_https_url("https://169.254.169.254/latest/meta-data").is_err());
        assert!(validate_https_url("https://user:pass@youtube.com/watch").is_err());
    }

    #[test]
    fn ip_ssrf_checks_work() {
        assert!(is_forbidden_ip(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1))));
        assert!(is_forbidden_ip(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1))));
        assert!(is_forbidden_ip(IpAddr::V4(Ipv4Addr::new(100, 64, 0, 1))));
        assert!(is_forbidden_ip(IpAddr::V4(Ipv4Addr::new(169, 254, 169, 254))));
        assert!(is_forbidden_ip(IpAddr::V6(Ipv6Addr::LOCALHOST)));
        assert!(!is_forbidden_ip(IpAddr::V4(Ipv4Addr::new(142, 250, 185, 78))));
    }

    #[test]
    fn filename_and_skin_validation_block_traversal_and_remote_css() {
        assert!(is_safe_filename("minimal-dark.css"));
        assert!(!is_safe_filename("../secrets.txt"));
        assert!(!is_safe_filename("sub/file.css"));
        assert!(!is_safe_filename("sub\\file.css"));

        assert!(validate_skin_css(":root { --accent: #3be49c; }").is_ok());
        assert!(validate_skin_css("@import url('https://evil.example/a.css');").is_err());
        assert!(validate_skin_css("body { background: url(https://evil.example/x.png); }").is_err());
        assert!(validate_skin_css("</style><script>alert(1)</script>").is_err());
    }
}
