//! IP Scanner GUI library: shared by the desktop binaries and the Android APK.
//!
//! Desktop entry point lives in `src/main.rs`; Android exports `android_main` for
//! `android-activity` / `cargo-apk`.

pub mod app;

#[cfg(target_os = "android")]
mod android;

/// Start the desktop GUI (Windows, Linux, macOS).
pub fn run_desktop() -> eframe::Result {
    app::run_app(app::desktop_options())
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(activity: winit::platform::android::activity::AndroidApp) {
    android::init(&activity);
    if let Err(err) = app::run_app(app::android_options(activity)) {
        eprintln!("IP Scanner failed to start: {err}");
    }
}
