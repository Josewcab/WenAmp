//! macOS-only window space behavior helpers.
//!
//! When PIN (always-on-top) or Mini-Bar mode is active on macOS, this configures the underlying
//! `NSWindow`'s `collectionBehavior` with `CanJoinAllSpaces | FullScreenAuxiliary` (after clearing
//! mutually exclusive AppKit flags) so WenVox follows the user across all Desktop Spaces AND
//! stays visible over maximized/fullscreen macOS apps.

use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};
use tauri::WebviewWindow;

pub fn apply_pinned_spaces(window: &WebviewWindow, pinned: bool) {
    let win = window.clone();
    let _ = window.run_on_main_thread(move || {
        let Ok(ns_ptr) = win.ns_window() else {
            return;
        };
        if ns_ptr.is_null() {
            return;
        }
        // SAFETY: `win.ns_window()` returns a valid `NSWindow*` for the live Tauri window, and
        // we are executing on the macOS main thread via `run_on_main_thread`.
        unsafe {
            let ns_win: &NSWindow = &*(ns_ptr as *const NSWindow);
            let mut behavior = ns_win.collectionBehavior();
            if pinned {
                behavior.remove(
                    NSWindowCollectionBehavior::MoveToActiveSpace
                        | NSWindowCollectionBehavior::FullScreenPrimary
                        | NSWindowCollectionBehavior::FullScreenNone,
                );
                behavior.insert(
                    NSWindowCollectionBehavior::CanJoinAllSpaces
                        | NSWindowCollectionBehavior::FullScreenAuxiliary,
                );
            } else {
                behavior.remove(
                    NSWindowCollectionBehavior::CanJoinAllSpaces
                        | NSWindowCollectionBehavior::FullScreenAuxiliary,
                );
            }
            ns_win.setCollectionBehavior(behavior);
        }
    });
}
