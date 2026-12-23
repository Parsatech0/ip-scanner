//! Android glue: activity bookkeeping, export folder and system clipboard via JNI.
//!
//! Uses the `jni` crate version already linked by `android-activity` (0.22). The clipboard
//! is reached through the standard Android APIs:
//! `activity.getSystemService("clipboard")` -> `ClipboardManager.setPrimaryClip(ClipData)`.

use std::ffi::c_void;
use std::path::PathBuf;
use std::ptr;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::OnceLock;

use jni::errors::Result as JniResult;
use jni::objects::{JObject, JValue};
use jni::{jni_sig, jni_str, JavaVM};
use winit::platform::android::activity::AndroidApp;

static VM: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static ACTIVITY: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static FILES_DIR: OnceLock<PathBuf> = OnceLock::new();

/// Remember the Java VM / Activity pointers and the app's external files directory.
pub fn init(app: &AndroidApp) {
    VM.store(app.vm_as_ptr(), Ordering::Release);
    ACTIVITY.store(app.activity_as_ptr(), Ordering::Release);
    if let Some(path) = app
        .external_data_path()
        .or_else(|| app.internal_data_path())
    {
        let _ = FILES_DIR.set(path);
    }
}

/// Directory where exported TXT / JSON files are written on Android.
pub fn files_dir() -> Option<PathBuf> {
    FILES_DIR.get().cloned()
}

fn copy_text_jni(vm: &JavaVM, activity_ptr: *mut c_void, text: &str) -> JniResult<()> {
    vm.attach_current_thread(|env| -> JniResult<()> {
        let context = unsafe { JObject::from_raw(env, activity_ptr as jni::sys::jobject) };
        let service_name = env.new_string("clipboard")?;
        let clipboard = env
            .call_method(
                &context,
                jni_str!("getSystemService"),
                jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
                &[JValue::Object(service_name.as_ref())],
            )?
            .l()?;
        let label = env.new_string("IP Scanner")?;
        let body = env.new_string(text)?;
        let clip_data_class = env.find_class(jni_str!("android/content/ClipData"))?;
        let clip = env
            .call_static_method(
                &clip_data_class,
                jni_str!("newPlainText"),
                jni_sig!(
                    "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;"
                ),
                &[
                    JValue::Object(label.as_ref()),
                    JValue::Object(body.as_ref()),
                ],
            )?
            .l()?;
        env.call_method(
            &clipboard,
            jni_str!("setPrimaryClip"),
            jni_sig!("(Landroid/content/ClipData;)V"),
            &[JValue::Object(&clip)],
        )?;
        Ok(())
    })
}

/// Put text on the Android system clipboard (`ClipData.newPlainText` + `setPrimaryClip`).
pub fn copy_text(text: &str) -> Result<(), String> {
    let vm_ptr = VM.load(Ordering::Acquire);
    let activity_ptr = ACTIVITY.load(Ordering::Acquire);
    if vm_ptr.is_null() || activity_ptr.is_null() {
        return Err("Android activity is not ready yet".to_string());
    }

    let vm = unsafe { JavaVM::from_raw(vm_ptr.cast::<jni::sys::JavaVM>()) };
    copy_text_jni(&vm, activity_ptr, text).map_err(|err| format!("Clipboard: {}", err))
}
