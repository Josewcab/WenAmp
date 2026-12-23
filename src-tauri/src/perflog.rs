use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG_BYTES: u64 = 512 * 1024;

#[derive(Clone)]
pub struct PerfLogger {
    path: PathBuf,
    lock: std::sync::Arc<Mutex<()>>,
}

impl PerfLogger {
    pub fn new(data_dir: &Path) -> Result<Self, String> {
        let canon = fs::canonicalize(data_dir)
            .map_err(|_| "Directorio data/ no accesible para perf.log.".to_string())?;
        let path = canon.join("perf.log");
        if let Ok(meta) = fs::symlink_metadata(&path) {
            if meta.file_type().is_symlink() {
                return Err("No se permite escribir perf.log sobre un enlace simbólico.".to_string());
            }
        }
        Ok(Self {
            path,
            lock: std::sync::Arc::new(Mutex::new(())),
        })
    }

    pub fn log(&self, stage: &str, detail: &str) {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        // Sanitize control characters so logs remain single-line and passive
        let clean_detail: String = detail
            .chars()
            .map(|c| if c == '\n' || c == '\r' || c.is_control() { ' ' } else { c })
            .take(500)
            .collect();
        let line = format!("[{}] [{}] {}\n", secs, stage, clean_detail);

        #[cfg(debug_assertions)]
        eprint!("[PERF] {}", line);

        if let Ok(_guard) = self.lock.lock() {
            if let Ok(meta) = fs::metadata(&self.path) {
                if meta.len() > MAX_LOG_BYTES {
                    let _ = fs::write(&self.path, b"--- perf.log rotated ---\n");
                }
            }
            if let Ok(mut file) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)
            {
                let _ = file.write_all(line.as_bytes());
            }
        }
    }
}
