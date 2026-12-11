use eframe::egui;
use std::{
    fs::{File, OpenOptions},
    io,
    os::unix::fs::OpenOptionsExt,
    sync::OnceLock,
};

extern "C" {
    fn cuefloat_activate_pid(pid: i32);
    fn cuefloat_activate_existing() -> bool;
    fn cuefloat_listen_for_reopen();
}

fn lock_file(path: &std::path::Path) -> io::Result<File> {
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .mode(0o600)
        .open(path)
}

// The startup lock serializes admission. A per-process lock stays held until
// exit, including across window minimization. The OS releases it after a crash.
pub fn register(resuming: bool) -> io::Result<Option<File>> {
    let dir = std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .ok_or_else(|| io::Error::other("Missing home directory"))?
        .join("Library/Application Support")
        .join(crate::preferences::DOMAIN)
        .join("instances");
    std::fs::create_dir_all(&dir)?;
    let gate = lock_file(&dir.join("startup.lock"))?;
    gate.lock()?;
    let reuse = !resuming && !crate::preferences::multiple();
    for entry in std::fs::read_dir(&dir)? {
        let path = entry?.path();
        let Some(pid) = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.parse::<i32>().ok())
        else {
            continue;
        };
        let lease = File::open(&path)?;
        match lease.try_lock() {
            Ok(()) => std::fs::remove_file(&path)?,
            Err(std::fs::TryLockError::WouldBlock) if reuse => {
                unsafe { cuefloat_activate_pid(pid) };
                return Ok(None);
            }
            Err(std::fs::TryLockError::WouldBlock) => (),
            Err(std::fs::TryLockError::Error(err)) => return Err(err),
        }
    }
    // Older releases have no lease; reuse their window if one is still open.
    if reuse && unsafe { cuefloat_activate_existing() } {
        return Ok(None);
    }
    let lease = lock_file(&dir.join(std::process::id().to_string()))?;
    lease.lock()?;
    Ok(Some(lease))
}

static CONTEXT: OnceLock<egui::Context> = OnceLock::new();
pub fn listen(ctx: &egui::Context) {
    CONTEXT.get_or_init(|| ctx.clone());
    unsafe { cuefloat_listen_for_reopen() }
}

#[no_mangle]
pub extern "C" fn cuefloat_focus_requested() {
    if let Some(ctx) = CONTEXT.get() {
        ctx.send_viewport_cmd_to(
            egui::ViewportId::ROOT,
            egui::ViewportCommand::Minimized(false),
        );
        ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Focus);
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }
}
