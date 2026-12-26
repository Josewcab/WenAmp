use crate::security::{
    audio_mime_for_extension, is_safe_filename, is_valid_skin_id, safe_resolve_inside,
    validate_and_rewrite_skin_pack_css, validate_skin_css,
};
use crate::ytdlp::TrackItem;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(not(debug_assertions))]
use tauri::Manager;

const MAX_STATE_BYTES: usize = 5 * 1024 * 1024;
const MAX_PLAYLIST_FILE_BYTES: usize = 2 * 1024 * 1024;
const PLAYLIST_FILE_EXT: &str = ".wenvox.json";
const LEGACY_PLAYLIST_FILE_EXT: &str = ".wenamp.json";
const MAX_LOCAL_AUDIO_BYTES: usize = 150 * 1024 * 1024;
pub const DEFAULT_UI_SCALE: f64 = 1.10;

#[derive(Clone)]
pub struct ProjectDirs {
    pub data_dir: PathBuf,
    pub skins_dir: PathBuf,
    pub user_skins_dir: PathBuf,
    pub media_dir: PathBuf,
    pub ytdlp_bin: Option<PathBuf>,
    pub ytdlp_update_dir: PathBuf,
    pub js_runtime: Option<(String, PathBuf)>,
}

impl ProjectDirs {
    /// Returns skin search roots in priority order (user-writable skins first, then bundled skins).
    pub fn all_skins_dirs(&self) -> Vec<PathBuf> {
        let mut dirs = vec![self.user_skins_dir.clone()];
        if self.skins_dir != self.user_skins_dir {
            dirs.push(self.skins_dir.clone());
        }
        dirs
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedPlaylist {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub is_discover: bool,
    #[serde(default)]
    pub last_added_at: u64,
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
    #[serde(default = "default_true")]
    pub discover_strict: bool,
    #[serde(default)]
    pub discover_tags: Vec<String>,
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
            discover_strict: true,
            discover_tags: vec![],
            playlists: vec![SavedPlaylist {
                id: "default".to_string(),
                name: "Playlist 1".to_string(),
                is_discover: false,
                last_added_at: 0,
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

        let ytdlp_bin = find_local_ytdlp(&root).or_else(find_macos_homebrew_ytdlp);
        let ytdlp_update_dir = root.join("bin").join("yt-dlp");
        let js_runtime = find_local_js_runtime(&root);
        return Ok(ProjectDirs {
            data_dir,
            user_skins_dir: skins_dir.clone(),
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
            .or_else(|| find_local_ytdlp(&resource_dir))
            .or_else(find_macos_homebrew_ytdlp);
        let js_runtime = find_local_js_runtime(&writable_base)
            .or_else(|| find_local_js_runtime(&exe_dir))
            .or_else(|| find_local_js_runtime(&resource_dir));

        let data_dir = writable_base.join("data");
        let media_dir = writable_base.join("media");
        let user_skins_dir = if is_portable {
            skins_dir.clone()
        } else {
            writable_base.join("skins")
        };

        // One-time transparent migration from legacy `local.wenamp.player` data directory
        if !is_portable && !data_dir.join("settings.json").exists() {
            if let Some(parent) = writable_base.parent() {
                let legacy_base = parent.join("local.wenamp.player");
                if legacy_base.is_dir() && legacy_base != writable_base {
                    copy_dir_contents_no_overwrite(&legacy_base.join("data"), &data_dir);
                    copy_dir_contents_no_overwrite(&legacy_base.join("skins"), &user_skins_dir);
                }
            }
        }

        for dir in [&data_dir, &media_dir, &user_skins_dir] {
            fs::create_dir_all(dir)
                .map_err(|e| format!("No se pudo preparar directorio '{}': {}", dir.display(), e))?;
        }
        if !skins_dir.exists() {
            let _ = fs::create_dir_all(&skins_dir);
        }

        Ok(ProjectDirs {
            data_dir,
            skins_dir,
            user_skins_dir,
            media_dir,
            ytdlp_bin,
            ytdlp_update_dir,
            js_runtime,
        })
    }
}

#[cfg(unix)]
fn is_executable_file(meta: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.is_file() && (meta.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable_file(meta: &fs::Metadata) -> bool {
    meta.is_file()
}

fn find_local_js_runtime(root: &Path) -> Option<(String, PathBuf)> {
    let canon_root = fs::canonicalize(root).ok()?;
    #[cfg(target_os = "windows")]
    let candidates = [
        ("deno", "deno.exe"),
        ("quickjs", "qjs.exe"),
        ("node", "node.exe"),
    ];
    #[cfg(not(target_os = "windows"))]
    let candidates = [("deno", "deno"), ("quickjs", "qjs"), ("node", "node")];

    for (kind, exe_name) in candidates {
        let candidate = canon_root.join("bin").join("js").join(exe_name);
        let Ok(meta) = fs::symlink_metadata(&candidate) else {
            continue;
        };
        if meta.file_type().is_symlink() || !is_executable_file(&meta) {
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
    #[cfg(target_os = "windows")]
    let candidates: &[&str] = &["yt-dlp.exe"];
    #[cfg(target_os = "macos")]
    let candidates: &[&str] = &["yt-dlp", "yt-dlp_macos"];
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let candidates: &[&str] = &["yt-dlp", "yt-dlp_linux", "yt-dlp_linux_aarch64"];

    for name in candidates {
        let candidate = canon_root.join("bin").join("yt-dlp").join(name);
        let Ok(meta) = fs::symlink_metadata(&candidate) else {
            continue;
        };
        if meta.file_type().is_symlink() || !is_executable_file(&meta) {
            continue;
        }
        if let Ok(canon_bin) = fs::canonicalize(&candidate) {
            if canon_bin.starts_with(&canon_root) {
                return Some(canon_bin);
            }
        }
    }
    None
}

/// macOS Finder/Dock `.app` launches omit Homebrew from PATH; check standard Homebrew prefixes as fallback.
#[cfg(target_os = "macos")]
fn find_macos_homebrew_ytdlp() -> Option<PathBuf> {
    for raw in ["/opt/homebrew/bin/yt-dlp", "/usr/local/bin/yt-dlp"] {
        let p = PathBuf::from(raw);
        if let Ok(meta) = fs::metadata(&p) {
            if is_executable_file(&meta) {
                return Some(p);
            }
        }
    }
    None
}

#[cfg(not(target_os = "macos"))]
fn find_macos_homebrew_ytdlp() -> Option<PathBuf> {
    None
}

fn default_playlist_format() -> String {
    "wenvox-playlist".to_string()
}

#[cfg(not(debug_assertions))]
fn copy_dir_contents_no_overwrite(src: &Path, dst: &Path) {
    if !src.is_dir() {
        return;
    }
    if fs::create_dir_all(dst).is_err() {
        return;
    }
    let Ok(entries) = fs::read_dir(src) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        let target = dst.join(entry.file_name());
        if ft.is_dir() {
            copy_dir_contents_no_overwrite(&entry.path(), &target);
        } else if ft.is_file() && !target.exists() {
            let _ = fs::copy(entry.path(), target);
        }
    }
}

fn default_playlist_version() -> u32 {
    1
}

fn is_zero_u64(v: &u64) -> bool {
    *v == 0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PlaylistFile {
    #[serde(default = "default_playlist_format")]
    format: String,
    #[serde(default = "default_playlist_version")]
    version: u32,
    #[serde(default)]
    id: String,
    name: String,
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    last_added_at: u64,
    #[serde(default)]
    tracks: Vec<TrackItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SettingsFile {
    active_skin: String,
    volume: f32,
    #[serde(default)]
    balance: f32,
    shuffle: bool,
    repeat_mode: String,
    #[serde(default = "default_true")]
    eq_enabled: bool,
    #[serde(default = "default_true")]
    eq_limiter: bool,
    #[serde(default)]
    eq_preamp: f32,
    #[serde(default = "default_eq_bands")]
    eq_bands: Vec<f32>,
    #[serde(default = "default_eq_preset")]
    eq_preset: String,
    #[serde(default = "default_language")]
    language: String,
    #[serde(default = "default_ui_scale")]
    ui_scale: f64,
    #[serde(default)]
    last_track_playlist_id: Option<String>,
    #[serde(default)]
    last_track_id: Option<String>,
    #[serde(default)]
    mini_pos: Option<(i32, i32)>,
    #[serde(default)]
    search_history: Vec<String>,
    #[serde(default = "default_true")]
    discover_strict: bool,
    #[serde(default)]
    discover_tags: Vec<String>,
    #[serde(default)]
    playlist_order: Vec<String>,
    #[serde(default)]
    active_playlist_id: Option<String>,
    #[serde(default)]
    discover_session: Option<SavedPlaylist>,
}

fn is_windows_reserved_stem(stem: &str) -> bool {
    let upper = stem.trim().to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

fn safe_playlist_filename(name: &str, used_lower: &mut HashSet<String>) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => ' ',
            _ => c,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let trimmed = cleaned
        .trim()
        .trim_matches('.')
        .chars()
        .take(56)
        .collect::<String>()
        .trim()
        .trim_matches('.')
        .to_string();

    let base_stem = if trimmed.is_empty() || is_windows_reserved_stem(&trimmed) {
        "Playlist".to_string()
    } else {
        trimmed
    };

    let mut suffix = 1usize;
    loop {
        let candidate = if suffix == 1 {
            format!("{}{}", base_stem, PLAYLIST_FILE_EXT)
        } else {
            format!("{} ({}){}", base_stem, suffix, PLAYLIST_FILE_EXT)
        };
        let lower = candidate.to_lowercase();
        if is_safe_filename(&candidate) && used_lower.insert(lower) {
            return candidate;
        }
        suffix += 1;
    }
}

fn write_atomic_no_symlink(dir: &Path, filename: &str, bytes: &[u8]) -> Result<(), String> {
    if !is_safe_filename(filename) {
        return Err("Nombre de archivo inválido.".to_string());
    }
    let final_path = dir.join(filename);
    if let Ok(meta) = fs::symlink_metadata(&final_path) {
        if meta.file_type().is_symlink() {
            return Err("No se permite sobrescribir un enlace simbólico.".to_string());
        }
    }
    let tmp_path = dir.join(format!("{}.tmp", filename));
    if let Ok(meta) = fs::symlink_metadata(&tmp_path) {
        if meta.file_type().is_symlink() {
            return Err("No se permite escribir sobre un enlace simbólico temporal.".to_string());
        }
    }
    fs::write(&tmp_path, bytes)
        .map_err(|e| format!("Error escribiendo archivo temporal '{}': {}", filename, e))?;
    if let Err(rename_err) = fs::rename(&tmp_path, &final_path) {
        // Fallback on Windows if target is momentarily held by AV/indexer
        fs::write(&final_path, bytes).map_err(|_| {
            format!("Error guardando '{}': {}", filename, rename_err)
        })?;
        let _ = fs::remove_file(&tmp_path);
    }
    Ok(())
}

fn load_playlists_from_dir(playlists_dir: &Path, order: &[String]) -> Vec<SavedPlaylist> {
    let Ok(entries) = fs::read_dir(playlists_dir) else {
        return Vec::new();
    };

    let mut loaded: Vec<(String, SavedPlaylist)> = Vec::new();
    let mut seen_ids: HashSet<String> = HashSet::new();

    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_symlink() || !ft.is_file() {
            continue;
        }
        let fname = entry.file_name().to_string_lossy().to_string();
        let matched_ext = if fname.ends_with(PLAYLIST_FILE_EXT) {
            Some(PLAYLIST_FILE_EXT)
        } else if fname.ends_with(LEGACY_PLAYLIST_FILE_EXT) {
            Some(LEGACY_PLAYLIST_FILE_EXT)
        } else {
            None
        };
        let Some(ext) = matched_ext else {
            continue;
        };
        if !is_safe_filename(&fname) {
            continue;
        }
        let Ok(resolved) = safe_resolve_inside(playlists_dir, &fname) else {
            continue;
        };
        let Ok(bytes) = fs::read(&resolved) else {
            continue;
        };
        if bytes.len() > MAX_PLAYLIST_FILE_BYTES {
            continue;
        }
        let Ok(parsed) = serde_json::from_slice::<PlaylistFile>(&bytes) else {
            continue;
        };
        let stem = fname.trim_end_matches(ext).trim();
        let name = if parsed.name.trim().is_empty() {
            if stem.is_empty() {
                "Playlist".to_string()
            } else {
                stem.to_string()
            }
        } else {
            parsed.name.trim().to_string()
        };
        let mut id = parsed.id.trim().to_string();
        if id.is_empty() || id == "__discover__" {
            let slug: String = stem
                .to_lowercase()
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                .collect();
            id = format!("file-{}", slug.trim_matches('-'));
        }
        if !seen_ids.insert(id.clone()) {
            let mut n = 2usize;
            while !seen_ids.insert(format!("{}-{}", id, n)) {
                n += 1;
            }
            id = format!("{}-{}", id, n);
        }
        loaded.push((
            fname.to_lowercase(),
            SavedPlaylist {
                id,
                name,
                is_discover: false,
                last_added_at: parsed.last_added_at,
                tracks: parsed.tracks,
            },
        ));
    }

    let order_pos: HashMap<&str, usize> = order
        .iter()
        .enumerate()
        .map(|(i, id)| (id.as_str(), i))
        .collect();

    loaded.sort_by(|(fa, a), (fb, b)| {
        let oa = order_pos.get(a.id.as_str()).copied().unwrap_or(usize::MAX);
        let ob = order_pos.get(b.id.as_str()).copied().unwrap_or(usize::MAX);
        oa.cmp(&ob)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| fa.cmp(fb))
    });

    loaded.into_iter().map(|(_, pl)| pl).collect()
}

pub fn load_saved_state(dirs: &ProjectDirs) -> Result<SavedState, String> {
    let settings_path = dirs.data_dir.join("settings.json");
    let playlists_dir = dirs.data_dir.join("playlists");

    if settings_path.exists() {
        let resolved = safe_resolve_inside(&dirs.data_dir, "settings.json")?;
        let bytes = fs::read(&resolved).map_err(|e| format!("Error leyendo settings.json: {}", e))?;
        if bytes.len() > MAX_STATE_BYTES {
            return Err("El archivo settings.json supera el límite permitido.".to_string());
        }
        let settings: SettingsFile =
            serde_json::from_slice(&bytes).map_err(|_| "settings.json está dañado.".to_string())?;

        let mut playlists = load_playlists_from_dir(&playlists_dir, &settings.playlist_order);
        if playlists.is_empty() {
            playlists.push(SavedPlaylist {
                id: "default".to_string(),
                name: "Playlist 1".to_string(),
                is_discover: false,
                last_added_at: 0,
                tracks: vec![],
            });
        }
        if let Some(mut disc) = settings.discover_session {
            disc.is_discover = true;
            if !disc.tracks.is_empty() {
                playlists.push(disc);
            }
        }

        let active_playlist_id = settings
            .active_playlist_id
            .filter(|id| playlists.iter().any(|p| p.id == *id))
            .or_else(|| playlists.first().map(|p| p.id.clone()));

        return Ok(SavedState {
            active_skin: settings.active_skin,
            volume: settings.volume,
            balance: settings.balance,
            shuffle: settings.shuffle,
            repeat_mode: settings.repeat_mode,
            eq_enabled: settings.eq_enabled,
            eq_limiter: settings.eq_limiter,
            eq_preamp: settings.eq_preamp,
            eq_bands: settings.eq_bands,
            eq_preset: settings.eq_preset,
            language: settings.language,
            ui_scale: settings.ui_scale,
            last_track_playlist_id: settings.last_track_playlist_id,
            last_track_id: settings.last_track_id,
            mini_pos: settings.mini_pos,
            search_history: settings.search_history,
            discover_strict: settings.discover_strict,
            discover_tags: settings.discover_tags,
            playlists,
            active_playlist_id,
        });
    }

    // One-time transparent migration from legacy monolithic `data/playlists.json`
    let legacy_path = dirs.data_dir.join("playlists.json");
    if legacy_path.exists() {
        let resolved = safe_resolve_inside(&dirs.data_dir, "playlists.json")?;
        let bytes = fs::read(&resolved).map_err(|e| format!("Error leyendo estado: {}", e))?;
        if bytes.len() > MAX_STATE_BYTES {
            return Err("El archivo playlists.json supera el límite permitido.".to_string());
        }
        let legacy: SavedState =
            serde_json::from_slice(&bytes).map_err(|_| "playlists.json está dañado.".to_string())?;
        // Persist in the new split layout (settings.json + data/playlists/*.wenvox.json)
        if save_saved_state(dirs, &legacy).is_ok() {
            let backup = dirs.data_dir.join("playlists.legacy.bak");
            if !backup.exists() {
                let _ = fs::rename(&resolved, &backup);
            }
        }
        return Ok(legacy);
    }

    // Even without settings.json, pick up any manually dropped `.wenvox.json` / legacy `.wenamp.json` files in `data/playlists/`
    if playlists_dir.is_dir() {
        let dropped = load_playlists_from_dir(&playlists_dir, &[]);
        if !dropped.is_empty() {
            let mut st = SavedState::default();
            st.active_playlist_id = Some(dropped[0].id.clone());
            st.playlists = dropped;
            return Ok(st);
        }
    }

    Ok(SavedState::default())
}

pub fn save_saved_state(dirs: &ProjectDirs, state: &SavedState) -> Result<(), String> {
    let canon_data = fs::canonicalize(&dirs.data_dir)
        .map_err(|_| "Directorio data/ no accesible.".to_string())?;
    let playlists_dir = canon_data.join("playlists");
    fs::create_dir_all(&playlists_dir)
        .map_err(|e| format!("No se pudo crear data/playlists/: {}", e))?;
    let canon_pl_dir = fs::canonicalize(&playlists_dir)
        .map_err(|_| "Directorio data/playlists/ no accesible.".to_string())?;

    let mut playlist_order: Vec<String> = Vec::new();
    let mut discover_session: Option<SavedPlaylist> = None;
    let mut written_lower: HashSet<String> = HashSet::new();

    for pl in &state.playlists {
        if pl.is_discover || pl.id == "__discover__" {
            let mut disc = pl.clone();
            disc.is_discover = true;
            discover_session = Some(disc);
            continue;
        }
        playlist_order.push(pl.id.clone());
        let filename = safe_playlist_filename(&pl.name, &mut written_lower);
        let file_obj = PlaylistFile {
            format: default_playlist_format(),
            version: default_playlist_version(),
            id: pl.id.clone(),
            name: pl.name.clone(),
            last_added_at: pl.last_added_at,
            tracks: pl.tracks.clone(),
        };
        let bytes = serde_json::to_vec_pretty(&file_obj)
            .map_err(|e| format!("Error serializando playlist '{}': {}", pl.name, e))?;
        if bytes.len() > MAX_PLAYLIST_FILE_BYTES {
            return Err(format!(
                "La playlist '{}' supera el tamaño máximo permitido (2 MB).",
                pl.name
            ));
        }
        write_atomic_no_symlink(&canon_pl_dir, &filename, &bytes)?;
    }

    // Remove stale `.wenvox.json` and migrated legacy `.wenamp.json` files belonging to renamed or deleted playlists
    if let Ok(entries) = fs::read_dir(&canon_pl_dir) {
        for entry in entries.flatten() {
            let Ok(ft) = entry.file_type() else { continue };
            if ft.is_symlink() || !ft.is_file() {
                continue;
            }
            let fname = entry.file_name().to_string_lossy().to_string();
            let is_pl_file =
                fname.ends_with(PLAYLIST_FILE_EXT) || fname.ends_with(LEGACY_PLAYLIST_FILE_EXT);
            if is_pl_file
                && is_safe_filename(&fname)
                && !written_lower.contains(&fname.to_lowercase())
            {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    let settings = SettingsFile {
        active_skin: state.active_skin.clone(),
        volume: state.volume,
        balance: state.balance,
        shuffle: state.shuffle,
        repeat_mode: state.repeat_mode.clone(),
        eq_enabled: state.eq_enabled,
        eq_limiter: state.eq_limiter,
        eq_preamp: state.eq_preamp,
        eq_bands: state.eq_bands.clone(),
        eq_preset: state.eq_preset.clone(),
        language: state.language.clone(),
        ui_scale: state.ui_scale,
        last_track_playlist_id: state.last_track_playlist_id.clone(),
        last_track_id: state.last_track_id.clone(),
        mini_pos: state.mini_pos,
        search_history: state.search_history.clone(),
        discover_strict: state.discover_strict,
        discover_tags: state.discover_tags.clone(),
        playlist_order,
        active_playlist_id: state.active_playlist_id.clone(),
        discover_session,
    };

    let serialized = serde_json::to_vec_pretty(&settings)
        .map_err(|e| format!("Error serializando configuración: {}", e))?;
    if serialized.len() > MAX_STATE_BYTES {
        return Err("La configuración supera el tamaño máximo permitido (5 MB).".to_string());
    }

    write_atomic_no_symlink(&canon_data, "settings.json", &serialized)?;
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
        "{}.wenvox.json",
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

#[derive(Debug, Deserialize)]
struct SkinManifest {
    #[serde(default)]
    name: Option<String>,
}

fn default_skin_label(id: &str) -> String {
    id.split(['-', '_'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn read_skin_pack_label(pack_dir: &Path, id: &str) -> String {
    if let Ok(manifest_path) = safe_resolve_inside(pack_dir, "skin.json") {
        if let Ok(bytes) = fs::read(&manifest_path) {
            if bytes.len() <= 8192 {
                if let Ok(manifest) = serde_json::from_slice::<SkinManifest>(&bytes) {
                    if let Some(raw_name) = manifest.name {
                        let clean: String = raw_name
                            .chars()
                            .filter(|c| !c.is_control())
                            .collect::<String>()
                            .trim()
                            .chars()
                            .take(48)
                            .collect();
                        if !clean.is_empty() {
                            return clean;
                        }
                    }
                }
            }
        }
    }
    default_skin_label(id)
}

pub fn list_skins(dirs: &ProjectDirs) -> Result<Vec<SkinInfo>, String> {
    let mut skins_by_id: HashMap<String, SkinInfo> = HashMap::new();

    // Scan bundled dir first, then user dir so user overrides bundled cleanly if IDs match
    let mut scan_roots = dirs.all_skins_dirs();
    scan_roots.reverse();

    for root in scan_roots {
        let Ok(entries) = fs::read_dir(&root) else {
            continue;
        };

        // Pass 1: single-file `.css` skins
        let mut pack_dirs: Vec<(String, PathBuf)> = Vec::new();
        for entry in entries.flatten() {
            let Ok(ft) = entry.file_type() else { continue };
            if ft.is_symlink() {
                continue;
            }
            let fname = entry.file_name().to_string_lossy().to_string();
            if !is_safe_filename(&fname) {
                continue;
            }
            if ft.is_file() && fname.ends_with(".css") {
                let id = fname.trim_end_matches(".css").to_string();
                if !is_valid_skin_id(&id) {
                    continue;
                }
                let label = default_skin_label(&id);
                skins_by_id.insert(id.clone(), SkinInfo { id, label });
            } else if ft.is_dir() && is_valid_skin_id(&fname) {
                pack_dirs.push((fname, entry.path()));
            }
        }

        // Pass 2: folder Skin Packs (`skins/<id>/skin.css` + optional `skin.json` + local assets)
        for (id, pack_dir) in pack_dirs {
            if safe_resolve_inside(&pack_dir, "skin.css").is_ok() {
                let label = read_skin_pack_label(&pack_dir, &id);
                skins_by_id.insert(id.clone(), SkinInfo { id, label });
            }
        }
    }

    let mut skins: Vec<SkinInfo> = skins_by_id.into_values().collect();
    skins.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(skins)
}

pub fn load_skin(
    dirs: &ProjectDirs,
    skin_id: &str,
    asset_url_prefix: &str,
) -> Result<String, String> {
    if !is_valid_skin_id(skin_id) {
        return Err("Identificador de skin inválido.".to_string());
    }

    // Priority: user skins dir first, then bundled skins dir; folder Skin Pack wins over single `.css`
    for root in dirs.all_skins_dirs() {
        let pack_dir = root.join(skin_id);
        if let Ok(meta) = fs::symlink_metadata(&pack_dir) {
            if !meta.file_type().is_symlink() && meta.is_dir() {
                if let Ok(css_path) = safe_resolve_inside(&pack_dir, "skin.css") {
                    let css = fs::read_to_string(&css_path)
                        .map_err(|e| format!("Error leyendo skin pack: {}", e))?;
                    return validate_and_rewrite_skin_pack_css(&css, &pack_dir, asset_url_prefix);
                }
            }
        }

        let filename = format!("{}.css", skin_id);
        if let Ok(path) = safe_resolve_inside(&root, &filename) {
            let css =
                fs::read_to_string(&path).map_err(|e| format!("Error leyendo skin: {}", e))?;
            return validate_skin_css(&css);
        }
    }

    Err(format!("Skin '{}' no encontrada.", skin_id))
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

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dirs(tag: &str) -> (PathBuf, ProjectDirs) {
        let base = std::env::temp_dir().join(format!(
            "wenvox_storage_test_{}_{}",
            tag,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        let data_dir = base.join("data");
        let skins_dir = base.join("skins");
        let media_dir = base.join("media");
        fs::create_dir_all(&data_dir).unwrap();
        fs::create_dir_all(&skins_dir).unwrap();
        fs::create_dir_all(&media_dir).unwrap();
        let dirs = ProjectDirs {
            data_dir,
            user_skins_dir: skins_dir.clone(),
            skins_dir,
            media_dir,
            ytdlp_bin: None,
            ytdlp_update_dir: base.join("bin"),
            js_runtime: None,
        };
        (base, dirs)
    }

    fn sample_track(id: &str, title: &str) -> TrackItem {
        TrackItem {
            id: id.to_string(),
            title: title.to_string(),
            artist: "Artist".to_string(),
            duration: Some(200.0),
            bitrate: Some(128),
            unavailable: false,
            source: "remote".to_string(),
            target: format!("https://www.youtube.com/watch?v={}", id),
        }
    }

    #[test]
    fn saves_each_playlist_to_own_file_cleans_renames_and_loads_dropins() {
        let (base, dirs) = temp_dirs("per_file");
        let mut st = SavedState::default();
        st.playlists = vec![
            SavedPlaylist {
                id: "pl-1".into(),
                name: "Rock 90s".into(),
                is_discover: false,
                last_added_at: 1_700_000_100_000,
                tracks: vec![sample_track("abc12345678", "Track One")],
            },
            SavedPlaylist {
                id: "pl-2".into(),
                name: "Synthwave".into(),
                is_discover: false,
                last_added_at: 1_700_000_200_000,
                tracks: vec![sample_track("def12345678", "Track Two")],
            },
            SavedPlaylist {
                id: "__discover__".into(),
                name: "Descubrir".into(),
                is_discover: true,
                last_added_at: 0,
                tracks: vec![sample_track("ghi12345678", "Radio Track")],
            },
        ];
        st.active_playlist_id = Some("pl-2".into());

        save_saved_state(&dirs, &st).unwrap();
        let pl_dir = dirs.data_dir.join("playlists");
        assert!(dirs.data_dir.join("settings.json").is_file());
        assert!(pl_dir.join("Rock 90s.wenvox.json").is_file());
        assert!(pl_dir.join("Synthwave.wenvox.json").is_file());
        // Discover stays ephemeral in settings.json, NOT cluttering data/playlists/
        assert!(!pl_dir.join("Descubrir.wenvox.json").exists());

        // Drop an external legacy `.wenamp.json` (no id field) into data/playlists/ to verify backward compatibility
        fs::write(
            pl_dir.join("Amigos.wenamp.json"),
            r#"{"name":"Mix Amigos","tracks":[]}"#,
        )
        .unwrap();

        let loaded = load_saved_state(&dirs).unwrap();
        assert_eq!(loaded.playlists.len(), 4);
        assert_eq!(loaded.playlists[0].name, "Rock 90s");
        assert_eq!(loaded.playlists[0].last_added_at, 1_700_000_100_000);
        assert_eq!(loaded.playlists[1].name, "Synthwave");
        assert_eq!(loaded.playlists[1].last_added_at, 1_700_000_200_000);
        assert_eq!(loaded.playlists[2].name, "Mix Amigos");
        assert_eq!(loaded.playlists[2].last_added_at, 0);
        assert!(loaded.playlists[3].is_discover);
        assert_eq!(loaded.active_playlist_id.as_deref(), Some("pl-2"));

        // Rename "Rock 90s" -> "Classic Rock" and delete "Synthwave"
        st.playlists[0].name = "Classic Rock".into();
        st.playlists.remove(1);
        save_saved_state(&dirs, &st).unwrap();
        assert!(pl_dir.join("Classic Rock.wenvox.json").is_file());
        assert!(!pl_dir.join("Rock 90s.wenvox.json").exists());
        assert!(!pl_dir.join("Synthwave.wenvox.json").exists());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn migrates_legacy_monolithic_playlists_json_cleanly() {
        let (base, dirs) = temp_dirs("legacy_mig");
        let mut legacy = SavedState::default();
        legacy.volume = 0.65;
        legacy.playlists = vec![SavedPlaylist {
            id: "default".into(),
            name: "Cola Principal".into(),
            is_discover: false,
            last_added_at: 0,
            tracks: vec![sample_track("mig12345678", "Migrated Song")],
        }];
        let bytes = serde_json::to_vec_pretty(&legacy).unwrap();
        fs::write(dirs.data_dir.join("playlists.json"), bytes).unwrap();

        let loaded = load_saved_state(&dirs).unwrap();
        assert_eq!(loaded.playlists.len(), 1);
        assert_eq!(loaded.playlists[0].tracks[0].title, "Migrated Song");
        assert!((loaded.volume - 0.65).abs() < 0.001);
        assert!(dirs.data_dir.join("settings.json").is_file());
        assert!(dirs
            .data_dir
            .join("playlists")
            .join("Cola Principal.wenvox.json")
            .is_file());
        assert!(dirs.data_dir.join("playlists.legacy.bak").is_file());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn discovers_and_loads_folder_skin_pack_with_manifest_and_assets() {
        let (base, dirs) = temp_dirs("skin_pack");
        // Single-file classic skin
        fs::write(
            dirs.skins_dir.join("simple.css"),
            ":root { --accent: #3be49c; }",
        )
        .unwrap();

        // Folder Skin Pack with skin.json + local PNG asset
        let zerg_dir = dirs.skins_dir.join("zerg-amp");
        fs::create_dir_all(zerg_dir.join("assets")).unwrap();
        fs::write(
            zerg_dir.join("skin.json"),
            r#"{"name": "Zerg Amp (1999)", "author": "Community"}"#,
        )
        .unwrap();
        fs::write(zerg_dir.join("assets").join("shell.png"), b"\x89PNG\r\n\x1a\n").unwrap();
        fs::write(
            zerg_dir.join("skin.css"),
            ".player-shell { background-image: url('./assets/shell.png'); }",
        )
        .unwrap();

        let skins = list_skins(&dirs).unwrap();
        assert_eq!(skins.len(), 2);
        assert_eq!(skins[0].id, "simple");
        assert_eq!(skins[0].label, "Simple");
        assert_eq!(skins[1].id, "zerg-amp");
        assert_eq!(skins[1].label, "Zerg Amp (1999)");

        let loaded = load_skin(
            &dirs,
            "zerg-amp",
            "http://127.0.0.1:9999/skin/tok/zerg-amp",
        )
        .unwrap();
        assert!(loaded.contains("url(\"http://127.0.0.1:9999/skin/tok/zerg-amp/assets/shell.png\")"));

        let _ = fs::remove_dir_all(&base);
    }
}
