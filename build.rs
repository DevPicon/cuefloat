fn main() {
    println!("cargo:rerun-if-changed=macos/settings_menu.m");
    println!("cargo:rerun-if-changed=macos/resize_grip.m");
    println!("cargo:rerun-if-changed=macos/instances.m");
    println!("cargo:rerun-if-changed=macos/settings_window.m");
    println!("cargo:rerun-if-changed=macos/html_paste.m");
    cc::Build::new()
        .file("macos/html_paste.m")
        .file("macos/settings_menu.m")
        .file("macos/settings_window.m")
        .file("macos/resize_grip.m")
        .file("macos/instances.m")
        .flag("-fobjc-arc")
        .compile("cuefloat_menu");
    println!("cargo:rustc-link-lib=framework=AppKit");
}
