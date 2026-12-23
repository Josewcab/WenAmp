use crate::security::{
    audio_mime_for_extension, is_safe_filename, safe_resolve_inside, validate_skin_css,
};
use crate::ytdlp::TrackItem;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(not(debug_assertions))]
use tauri::Manager;

const MAX_STATE_BYTES: usize = 5 * 1024 * 1024;
const MAX_LOCAL_AUDIO_BYTES: usize = 150 * 1024 * 1024;
pub const DEFAULT_UI_SCALE: f64 = 1.10;

#[derive(Clone)]
pub struct ProjectDirs {
    pub data_dir: PathBuf,
    pub skins_dir: PathBuf,
    pub media_dir: PathBuf,
    pub ytdlp_bin: Option<PathBuf>,
    pub ytdlp_update_dir: PathBuf,
    pub js_runtime: Option<(String, PathBuf)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedPlaylist {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub is_discover: bool,
    pub tracks: Vec<TrackItem>,
}

fn default_true() -> bool {
    true
}

fn default_eq_bands() -> Vec<f32> {
    vec![0.0; 10]
}

fn default_eq_preset() -> String {
    "flat".to_string()
}

fn default_language() -> String {
    "auto".to_string()
}

fn default_ui_scale() -> f64 {
    DEFAULT_UI_SCALE
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedState {
    pub active_skin: String,
    pub volume: f32,
    #[serde(default)]
    pub balance: f32,
    pub shuffle: bool,
    pub repeat_mode: String, // "none" | "all" | "one"
    #[serde(default = "default_true")]
    pub eq_enabled: bool,
    #[serde(default = "default_true")]
    pub eq_limiter: bool,
    #[serde(default)]
    pub eq_preamp: f32,
    #[serde(default = "default_eq_bands")]
    pub eq_bands: Vec<f32>,
    #[serde(default = "default_eq_preset")]
    pub eq_preset: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_ui_scale")]
    pub ui_scale: f64,
    #[serde(default)]
    pub last_track_playlist_id: Option<String>,
    #[serde(default)]
    pub last_track_id: Option<String>,
    #[serde(default)]
    pub mini_pos: Option<(i32, i32)>,
    #[serde(default)]
    pub search_history: Vec<String>,
    pub playlists: Vec<SavedPlaylist>,
    pub active_playlist_id: Option<String>,
}

impl Default for SavedState {
    fn default() -> Self {
        Self {
            active_skin: "classic".to_string(),
            volume: 0.85,
            balance: 0.0,
            shuffle: false,
            repeat_mode: "all".to_string(),
            eq_enabled: true,
            eq_limiter: true,
            eq_preamp: 0.0,
            eq_bands: default_eq_bands(),
            eq_preset: default_eq_preset(),
            language: default_language(),
            ui_scale: default_ui_scale(),
            last_track_playlist_id: None,
            last_track_id: None,
            mini_pos: None,
            search_history: vec![],
            playlists: vec![SavedPlaylist {
                id: "default".to_string(),
                name: "Playlist 1".to_string(),
                is_discover: false,
                tracks: vec![],
            }],
            active_playlist_id: Some("default".to_string()),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SkinInfo {
    pub id: String,
    pub label: String,
}

pub fn resolve_project_dirs(app: &tauri::AppHandle) -> Result<ProjectDirs, String> {
    #[cfg(debug_assertions)]
    {
        let _ = app;
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| "No se pudo determinar la raíz del proyecto.".to_string())?;

        let data_dir = root.join("data");
        let skins_dir = root.join("skins");
        let media_dir = root.join("media");

        for dir in [&data_dir, &skins_dir, &media_dir] {
            fs::create_dir_all(dir)
                .map_err(|e| format!("No se pudo preparar directorio '{}': {}", dir.display(), e))?;
        }

        let ytdlp_bin = find_local_ytdlp(&root);
        let ytdlp_update_dir = root.join("bin").join("yt-dlp");
        let js_runtime = find_local_js_runtime(&root);
        return Ok(ProjectDirs {
            data_dir,
            skins_dir,
            media_dir,
            ytdlp_bin,
            ytdlp_update_dir,
            js_runtime,
        });
    }

    #[cfg(not(debug_assertions))]
    {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .ok_or_else(|| "No se pudo determinar el directorio del ejecutable.".to_string())?;

        let resource_dir = app
            .path()
            .resource_dir()
            .unwrap_or_else(|_| exe_dir.clone());

        let skins_dir = if exe_dir.join("skins").is_dir() {
            exe_dir.join("skins")
        } else if resource_dir.join("skins").is_dir() {
            resource_dir.join("skins")
        } else {
            exe_dir.join("skins")
        };

        let is_portable = exe_dir.join("portable.txt").is_file();
        let writable_base = if is_portable {
            exe_dir.clone()
        } else {
            app.path()
                .app_local_data_dir()
                .unwrap_or_else(|_| exe_dir.clone())
        };

        let ytdlp_update_dir = writable_base.join("bin").join("yt-dlp");
        let ytdlp_bin = find_local_ytdlp(&writable_base)
            .or_else(|| find_local_ytdlp(&exe_dir))
            .or_else(|| find_local_ytdlp(&resource_dir));
        let js_runtime = find_local_js_runtime(&writable_base)
            .or_else(|| find_local_js_runtime(&exe_dir))
            .or_else(|| find_local_js_runtime(&resource_dir));

        let data_dir = writable_base.join("data");
        let media_dir = writable_base.join("media");

        for dir in [&data_dir, &media_dir] {
            fs::create_dir_all(dir)
                .map_err(|e| format!("No se pudo preparar directorio '{}': {}", dir.display(), e))?;
        }
        if !skins_dir.exists() {
            let _ = fs::create_dir_all(&skins_dir);
        }

        Ok(ProjectDirs {
            data_dir,
            skins_dir,
            media_dir,
            ytdlp_bin,
            ytdlp_update_dir,
            js_runtime,
        })
    }
}

fn find_local_js_runtime(root: &Path) -> Option<(String, PathBuf)> {
    let canon_root = fs::canonicalize(root).ok()?;
    let candidates = [
        ("deno", "deno.exe"),
        ("quickjs", "qjs.exe"),
        ("node", "node.exe"),
    ];
    for (kind, exe_name) in candidates {
        let candidate = canon_root.join("bin").join("js").join(exe_name);
        let Ok(meta) = fs::symlink_metadata(&candidate) else {
            continue;
        };
        if meta.file_type().is_symlink() || !meta.is_file() {
            continue;
        }
        if let Ok(canon_bin) = fs::canonicalize(&candidate) {
            if canon_bin.starts_with(&canon_root) {
                return Some((kind.to_string(), canon_bin));
            }
        }
    }
    None
}

fn find_local_ytdlp(root: &Path) -> Option<PathBuf> {
    let canon_root = fs::canonicalize(root).ok()?;
    let candidate = canon_root.join("bin").join("yt-dlp").join("yt-dlp.exe");
    let meta = fs::symlink_metadata(&candidate).ok()?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return None;
    }
    let canon_bin = fs::canonicalize(&candidate).ok()?;
    if canon_bin.starts_with(&canon_root) {
        Some(canon_bin)
    } else {
        None
    }
}

pub fn load_saved_state(dirs: &ProjectDirs) -> Result<SavedState, String> {
    let path = dirs.data_dir.join("playlists.json");
    if !path.exists() {
        return Ok(SavedState::default());
    }
    let resolved = safe_resolve_inside(&dirs.data_dir, "playlists.json")?;
    let bytes = fs::read(&resolved).map_err(|e| format!("Error leyendo estado: {}", e))?;
    if bytes.len() > MAX_STATE_BYTES {
        return Err("El archivo playlists.json supera el límite permitido.".to_string());
    }
    serde_json::from_slice(&bytes).map_err(|_| "playlists.json está dañado.".to_string())
}

pub fn save_saved_state(dirs: &ProjectDirs, state: &SavedState) -> Result<(), String> {
    let serialized = serde_json::to_vec_pretty(state)
        .map_err(|e| format!("Error serializando estado: {}", e))?;
    if serialized.len() > MAX_STATE_BYTES {
        return Err("El estado supera el tamaño máximo permitido (5 MB).".to_string());
    }

    let canon_data = fs::canonicalize(&dirs.data_dir)
        .map_err(|_| "Directorio data/ no accesible.".to_string())?;
    let tmp_path = canon_data.join("playlists.json.tmp");
    let final_path = canon_data.join("playlists.json");

    if let Ok(meta) = fs::symlink_metadata(&final_path) {
        if meta.file_type().is_symlink() {
            return Err("No se permite sobrescribir un enlace simbólico.".to_string());
        }
    }

    fs::write(&tmp_path, serialized)
        .map_err(|e| format!("Error escribiendo estado temporal: {}", e))?;
    fs::rename(&tmp_path, &final_path)
        .map_err(|e| format!("Error guardando playlists.json: {}", e))?;
    Ok(())
}

pub fn export_playlist_to_data_dir(
    dirs: &ProjectDirs,
    playlist_name: &str,
    json_content: &str,
) -> Result<String, String> {
    if json_content.len() > 1024 * 1024 {
        return Err("La playlist exportada supera 1 MB.".to_string());
    }
    let canon_data = fs::canonicalize(&dirs.data_dir)
        .map_err(|_| "Directorio data/ no accesible.".to_string())?;
    let exports_dir = canon_data.join("exports");
    fs::create_dir_all(&exports_dir)
        .map_err(|e| format!("No se pudo crear data/exports/: {}", e))?;

    let safe_stem: String = playlist_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(48)
        .collect();
    let stem = safe_stem.trim_matches('_');
    let filename = format!(
        "{}.wenamp.json",
        if stem.is_empty() { "playlist" } else { stem }
    );

    let canon_exports = fs::canonicalize(&exports_dir)
        .map_err(|_| "Directorio data/exports/ no accesible.".to_string())?;
    let target = canon_exports.join(&filename);
    if let Ok(meta) = fs::symlink_metadata(&target) {
        if meta.file_type().is_symlink() {
            return Err("No se permite sobrescribir un enlace simbólico.".to_string());
        }
    }
    fs::write(&target, json_content.as_bytes())
        .map_err(|e| format!("Error guardando playlist exportada: {}", e))?;
    Ok(target.to_string_lossy().to_string())
}

pub fn list_skins(dirs: &ProjectDirs) -> Result<Vec<SkinInfo>, String> {
    let mut skins = Vec::new();
    let entries = fs::read_dir(&dirs.skins_dir)
        .map_err(|e| format!("No se pudo leer skins/: {}", e))?;

    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_symlink() || !ft.is_file() {
            continue;
        }
        let fname = entry.file_name().to_string_lossy().to_string();
        if !is_safe_filename(&fname) || !fname.ends_with(".css") {
            continue;
        }
        let id = fname.trim_end_matches(".css").to_string();
        if !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            continue;
        }
        let label = id
            .split(['-', '_'])
            .filter(|w| !w.is_empty())
            .map(|w| {
                let mut chars = w.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        skins.push(SkinInfo { id, label });
    }

    skins.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(skins)
}

pub fn load_skin(dirs: &ProjectDirs, skin_id: &str) -> Result<String, String> {
    if skin_id.is_empty()
        || !skin_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("Identificador de skin inválido.".to_string());
    }
    let filename = format!("{}.css", skin_id);
    let path = safe_resolve_inside(&dirs.skins_dir, &filename)?;
    let css = fs::read_to_string(&path).map_err(|e| format!("Error leyendo skin: {}", e))?;
    validate_skin_css(&css)
}

pub fn list_local_media(dirs: &ProjectDirs) -> Result<Vec<TrackItem>, String> {
    let mut tracks = Vec::new();
    let entries = fs::read_dir(&dirs.media_dir)
        .map_err(|e| format!("No se pudo leer media/: {}", e))?;

    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_symlink() || !ft.is_file() {
            continue;
        }
        let fname = entry.file_name().to_string_lossy().to_string();
        if !is_safe_filename(&fname) {
            continue;
        }
        let ext = Path::new(&fname)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        if audio_mime_for_extension(ext).is_none() {
            continue;
        }
        let stem = Path::new(&fname)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(&fname)
            .to_string();

        tracks.push(TrackItem {
            id: format!("local:{}", fname),
            title: stem,
            artist: "Local (media/)".to_string(),
            duration: None,
            bitrate: None,
            unavailable: false,
            source: "local".to_string(),
            target: fname,
        });
    }

    tracks.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    Ok(tracks)
}

pub fn import_local_media_file(
    dirs: &ProjectDirs,
    raw_filename: &str,
    bytes: &[u8],
) -> Result<TrackItem, String> {
    if bytes.is_empty() {
        return Err("El archivo de audio está vacío.".to_string());
    }
    if bytes.len() > MAX_LOCAL_AUDIO_BYTES {
        return Err("Archivo demasiado grande (máximo 150 MB).".to_string());
    }

    // Keep only the basename (strip any directory components)
    let base = raw_filename
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("")
        .trim();

    let ext = Path::new(base)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if audio_mime_for_extension(&ext).is_none() {
        return Err(format!(
            "Formato no soportado (.{}). Usa MP3, FLAC, WAV, OGG, M4A, OPUS o AAC.",
            ext
        ));
    }

    let raw_stem = Path::new(base)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("pista");
    let clean_stem: String = raw_stem
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => ' ',
            _ => c,
        })
        .collect::<String>()
        .trim()
        .trim_matches('.')
        .chars()
        .take(110)
        .collect();
    let stem = if clean_stem.is_empty() {
        "pista_local".to_string()
    } else {
        clean_stem
    };

    let safe_name = format!("{}.{}", stem, ext);
    if !is_safe_filename(&safe_name) {
        return Err("Nombre de archivo de audio no válido.".to_string());
    }

    let canon_media = fs::canonicalize(&dirs.media_dir)
        .map_err(|_| "Directorio media/ no accesible.".to_string())?;
    let target = canon_media.join(&safe_name);

    if let Ok(meta) = fs::symlink_metadata(&target) {
        if meta.file_type().is_symlink() {
            return Err("No se permite sobrescribir un enlace simbólico.".to_string());
        }
    }

    // Write only if absent or size differs (avoids redundant disk writes on re-import)
    let already_same = fs::metadata(&target)
        .map(|m| m.is_file() && m.len() == bytes.len() as u64)
        .unwrap_or(false);
    if !already_same {
        fs::write(&target, bytes)
            .map_err(|e| format!("Error guardando audio local: {}", e))?;
    }

    Ok(TrackItem {
        id: format!("local:{}", safe_name),
        title: stem,
        artist: "Archivo local".to_string(),
        duration: None,
        bitrate: None,
        unavailable: false,
        source: "local".to_string(),
        target: safe_name,
    })
}
