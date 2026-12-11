use eframe::egui;
use std::ffi::{c_char, CString};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    OnceLock,
};

static CONTEXT: OnceLock<egui::Context> = OnceLock::new();
static REQUESTED: AtomicBool = AtomicBool::new(false);

extern "C" {
    fn cuefloat_set_menu_titles(title: *const c_char, about: *const c_char);
}

pub fn install(ctx: &egui::Context, labels: &crate::language::Labels) {
    CONTEXT.get_or_init(|| ctx.clone());
    let title = CString::new(labels.settings).expect("static menu label");
    let about = CString::new(labels.about).expect("static About label");
    // AppKit consumes the title synchronously on the event-loop thread.
    unsafe { cuefloat_set_menu_titles(title.as_ptr(), about.as_ptr()) }
}

#[no_mangle]
pub extern "C" fn cuefloat_open_settings() {
    REQUESTED.store(true, Ordering::Release);
    if let Some(ctx) = CONTEXT.get() {
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }
}

pub fn take_request() -> bool {
    REQUESTED.swap(false, Ordering::AcqRel)
}

use std::{ffi::CStr, sync::Mutex};
static CHANGES: Mutex<Vec<(String, f64)>> = Mutex::new(Vec::new());

extern "C" {
    fn cuefloat_show_preferences(json: *const c_char);
    fn cuefloat_apply_appearance();
    fn cuefloat_sync_reading(speed: f64, size: f64, opacity: f64);
    fn cuefloat_settings_error(message: *const c_char);
}

#[no_mangle]
extern "C" fn cuefloat_setting_changed(key: *const c_char, value: f64) {
    // The native control owns the identifier for the duration of this call.
    let key = unsafe { CStr::from_ptr(key) }
        .to_string_lossy()
        .into_owned();
    CHANGES.lock().unwrap().push((key, value));
    if let Some(ctx) = CONTEXT.get() {
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }
}

pub fn changes() -> Vec<(String, f64)> {
    std::mem::take(&mut *CHANGES.lock().unwrap())
}

pub fn show(app: &crate::Prompter) {
    use crate::language::Language;
    let state = serde_json::json!({
        "labels":app.language.labels(), "languages":Language::ALL.map(|language|language.labels().name),
        "language":Language::ALL.iter().position(|language|*language==app.language),
        "speed":app.speed, "text_size":app.text_size, "background":app.opacity_percent(),
        "multiple":app.multiple, "protected":app.protected,
    });
    let json = CString::new(state.to_string()).unwrap();
    unsafe { cuefloat_show_preferences(json.as_ptr()) }
}

pub fn apply_appearance() {
    unsafe { cuefloat_apply_appearance() }
}
pub fn sync_reading(app: &crate::Prompter) {
    unsafe {
        cuefloat_sync_reading(
            app.speed.into(),
            app.text_size.into(),
            app.opacity_percent().into(),
        )
    }
}
pub fn error(message: &str) {
    let message = CString::new(message).unwrap();
    unsafe { cuefloat_settings_error(message.as_ptr()) }
}
