//! IP Scanner — desktop entry point (Windows, Linux, macOS).
//!
//! The UI itself lives in the library crate (`app` module), so the exact same code is reused
//! by the Android APK.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    ip_scanner_gui::run_desktop()
}
