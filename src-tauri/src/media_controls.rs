//! Native OS Media Controls & Hardware Media Key Integration (Windows SMTC, macOS Now Playing /
//! MPRemoteCommandCenter, Linux D-Bus MPRIS2 via pure-Rust `zbus`).
//!
//! Each OS has explicit platform configuration so Windows, macOS, and Linux remain cleanly isolated
//! and never conflict with WebView-level media handlers.

use crate::perflog::PerfLogger;
use serde::{Deserialize, Serialize};
use souvlaki::{
    MediaControlEvent, MediaMetadata, MediaPlayback, MediaPosition, MediaControls, PlatformConfig,
    SeekDirection,
};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

pub const MEDIA_CONTROL_EVENT_NAME: &str = "wenvox:media-control";
const DEFAULT_SEEK_STEP_SECS: f64 = 10.0;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct OsMediaEventPayload {
    pub action: String,
    pub value: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OsMediaStatePayload {
    pub status: String, // "playing" | "paused" | "stopped"
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration: Option<f64>,
    pub position: Option<f64>,
    pub volume: Option<f64>,
}

pub struct OsMediaControls {
    inner: Mutex<Option<MediaControls>>,
    last_meta_key: Mutex<String>,
}

impl OsMediaControls {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(None),
            last_meta_key: Mutex::new(String::new()),
        }
    }

    /// Initializes and attaches native OS media controls. Must be called from the main UI thread
    /// during Tauri setup (required by Windows HWND SMTC and macOS `MPRemoteCommandCenter`).
    /// Errors are logged and treated as non-fatal so playback always continues cleanly.
    pub fn init(&self, app: &AppHandle, window: &WebviewWindow, perf: &PerfLogger) {
        let Some(config) = build_platform_config(window) else {
            perf.log("media_controls.init", "ok=false reason=no_platform_handle");
            return;
        };

        let mut controls = match MediaControls::new(config) {
            Ok(c) => c,
            Err(err) => {
                perf.log("media_controls.init", &format!("ok=false err={}", err));
                return;
            }
        };

        let app_handle = app.clone();
        if let Err(err) = controls.attach(move |event| {
            handle_os_media_event(&app_handle, event);
        }) {
            perf.log("media_controls.attach", &format!("ok=false err={}", err));
            return;
        }

        let _ = controls.set_playback(MediaPlayback::Stopped);
        if let Ok(mut guard) = self.inner.lock() {
            *guard = Some(controls);
        }
        perf.log(
            "media_controls.init",
            &format!("ok=true os={}", std::env::consts::OS),
        );
    }

    pub fn update_state(&self, payload: &OsMediaStatePayload) {
        let Ok(mut guard) = self.inner.lock() else {
            return;
        };
        let Some(controls) = guard.as_mut() else {
            return;
        };

        let title = payload
            .title
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let artist = payload
            .artist
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let album = payload
            .album
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let duration = payload
            .duration
            .filter(|d| d.is_finite() && *d > 0.0)
            .map(Duration::from_secs_f64);

        let meta_key = format!(
            "{}|{}|{}|{}",
            title.unwrap_or(""),
            artist.unwrap_or(""),
            album.unwrap_or(""),
            duration.map(|d| d.as_millis()).unwrap_or(0)
        );
        let should_push_meta = if let Ok(mut key_guard) = self.last_meta_key.lock() {
            if *key_guard != meta_key {
                *key_guard = meta_key;
                true
            } else {
                false
            }
        } else {
            true
        };

        if should_push_meta && (title.is_some() || artist.is_some()) {
            let _ = controls.set_metadata(MediaMetadata {
                title,
                artist,
                album,
                cover_url: None,
                duration,
            });
        }

        let playback = build_playback(&payload.status, payload.position);
        let _ = controls.set_playback(playback);

        #[cfg(all(unix, not(target_os = "macos")))]
        if let Some(vol) = payload.volume.filter(|v| v.is_finite()) {
            let _ = controls.set_volume(vol.clamp(0.0, 1.0));
        }
        #[cfg(not(all(unix, not(target_os = "macos"))))]
        let _ = payload.volume;
    }
}

#[cfg(target_os = "windows")]
fn build_platform_config(window: &WebviewWindow) -> Option<PlatformConfig<'static>> {
    let hwnd = window.hwnd().ok()?;
    Some(PlatformConfig {
        dbus_name: "wenvox",
        display_name: "WenVox",
        hwnd: Some(hwnd.0 as *mut std::ffi::c_void),
    })
}

#[cfg(target_os = "macos")]
fn build_platform_config(_window: &WebviewWindow) -> Option<PlatformConfig<'static>> {
    Some(PlatformConfig {
        dbus_name: "wenvox",
        display_name: "WenVox",
        hwnd: None,
    })
}

#[cfg(all(unix, not(target_os = "macos")))]
fn build_platform_config(_window: &WebviewWindow) -> Option<PlatformConfig<'static>> {
    Some(PlatformConfig {
        dbus_name: "wenvox",
        display_name: "WenVox",
        hwnd: None,
    })
}

fn handle_os_media_event(app: &AppHandle, event: MediaControlEvent) {
    match event {
        MediaControlEvent::Raise => {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.show();
                let _ = win.set_focus();
            }
        }
        MediaControlEvent::Quit => {
            app.exit(0);
        }
        other => {
            if let Some(payload) = map_media_event(other) {
                let _ = app.emit(MEDIA_CONTROL_EVENT_NAME, payload);
            }
        }
    }
}

fn build_playback(status: &str, position_secs: Option<f64>) -> MediaPlayback {
    let progress = position_secs
        .filter(|p| p.is_finite() && *p >= 0.0)
        .map(|p| MediaPosition(Duration::from_secs_f64(p)));

    match status {
        "playing" => MediaPlayback::Playing { progress },
        "paused" => MediaPlayback::Paused { progress },
        _ => MediaPlayback::Stopped,
    }
}

fn map_media_event(event: MediaControlEvent) -> Option<OsMediaEventPayload> {
    match event {
        MediaControlEvent::Play => Some(OsMediaEventPayload {
            action: "play".to_string(),
            value: None,
        }),
        MediaControlEvent::Pause => Some(OsMediaEventPayload {
            action: "pause".to_string(),
            value: None,
        }),
        MediaControlEvent::Toggle => Some(OsMediaEventPayload {
            action: "toggle".to_string(),
            value: None,
        }),
        MediaControlEvent::Next => Some(OsMediaEventPayload {
            action: "next".to_string(),
            value: None,
        }),
        MediaControlEvent::Previous => Some(OsMediaEventPayload {
            action: "previous".to_string(),
            value: None,
        }),
        MediaControlEvent::Stop => Some(OsMediaEventPayload {
            action: "stop".to_string(),
            value: None,
        }),
        MediaControlEvent::Seek(dir) => Some(OsMediaEventPayload {
            action: "seek_by".to_string(),
            value: Some(match dir {
                SeekDirection::Forward => DEFAULT_SEEK_STEP_SECS,
                SeekDirection::Backward => -DEFAULT_SEEK_STEP_SECS,
            }),
        }),
        MediaControlEvent::SeekBy(dir, dur) => {
            let secs = dur.as_secs_f64();
            Some(OsMediaEventPayload {
                action: "seek_by".to_string(),
                value: Some(match dir {
                    SeekDirection::Forward => secs,
                    SeekDirection::Backward => -secs,
                }),
            })
        }
        MediaControlEvent::SetPosition(pos) => Some(OsMediaEventPayload {
            action: "set_position".to_string(),
            value: Some(pos.0.as_secs_f64()),
        }),
        MediaControlEvent::SetVolume(vol) => Some(OsMediaEventPayload {
            action: "set_volume".to_string(),
            value: Some(vol.clamp(0.0, 1.0)),
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_hardware_media_key_events_cleanly() {
        assert_eq!(
            map_media_event(MediaControlEvent::Toggle),
            Some(OsMediaEventPayload {
                action: "toggle".into(),
                value: None
            })
        );
        assert_eq!(
            map_media_event(MediaControlEvent::Next),
            Some(OsMediaEventPayload {
                action: "next".into(),
                value: None
            })
        );
        assert_eq!(
            map_media_event(MediaControlEvent::Seek(SeekDirection::Backward)),
            Some(OsMediaEventPayload {
                action: "seek_by".into(),
                value: Some(-10.0)
            })
        );
        assert_eq!(
            map_media_event(MediaControlEvent::SetPosition(MediaPosition(
                Duration::from_secs(42)
            ))),
            Some(OsMediaEventPayload {
                action: "set_position".into(),
                value: Some(42.0)
            })
        );
        assert_eq!(
            map_media_event(MediaControlEvent::SetVolume(1.5)),
            Some(OsMediaEventPayload {
                action: "set_volume".into(),
                value: Some(1.0)
            })
        );
    }

    #[test]
    fn builds_playback_states_safely_ignoring_invalid_positions() {
        assert_eq!(build_playback("stopped", Some(12.0)), MediaPlayback::Stopped);
        assert_eq!(
            build_playback("playing", Some(f64::NAN)),
            MediaPlayback::Playing { progress: None }
        );
        assert_eq!(
            build_playback("paused", Some(30.5)),
            MediaPlayback::Paused {
                progress: Some(MediaPosition(Duration::from_secs_f64(30.5)))
            }
        );
    }
}
