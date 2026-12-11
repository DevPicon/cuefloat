use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::ffi::{c_char, c_void, CString};

extern "C" {
    fn cuefloat_install_grip(view: *mut c_void);
    fn cuefloat_set_grip_hidden(hidden: bool);
    fn cuefloat_set_grip_title(title: *const c_char);
}

pub fn install(cc: &eframe::CreationContext<'_>) -> Result<(), raw_window_handle::HandleError> {
    if let RawWindowHandle::AppKit(handle) = cc.window_handle()?.as_raw() {
        // The root view owns the grip for the lifetime of the native window.
        unsafe { cuefloat_install_grip(handle.ns_view.as_ptr()) }
    }
    Ok(())
}

pub fn set_hidden(hidden: bool) {
    unsafe { cuefloat_set_grip_hidden(hidden) }
}

pub fn set_title(title: &str) {
    let title = CString::new(title).expect("static grip label");
    unsafe { cuefloat_set_grip_title(title.as_ptr()) }
}
