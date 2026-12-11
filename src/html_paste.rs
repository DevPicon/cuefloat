use eframe::egui;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::ffi::{c_char, c_void, CStr};
use std::sync::{Mutex, OnceLock};

static CONTEXT: OnceLock<egui::Context> = OnceLock::new();
static PASTES: Mutex<Vec<egui::Event>> = Mutex::new(Vec::new());

extern "C" {
    fn cuefloat_install_html_paste(view: *mut c_void);
}

pub fn install(cc: &eframe::CreationContext<'_>) -> Result<(), raw_window_handle::HandleError> {
    if let RawWindowHandle::AppKit(handle) = cc.window_handle()?.as_raw() {
        CONTEXT.get_or_init(|| cc.egui_ctx.clone());
        unsafe { cuefloat_install_html_paste(handle.ns_view.as_ptr()) }
    }
    Ok(())
}

pub fn editor_id() -> egui::Id {
    egui::Id::new("script-editor")
}

#[no_mangle]
pub extern "C" fn cuefloat_editor_has_focus() -> bool {
    CONTEXT
        .get()
        .is_some_and(|ctx| ctx.memory(|m| m.has_focus(editor_id())))
}

fn convert_table(html: &str) -> Option<String> {
    let converter = htmd::HtmlToMarkdown::new();
    let tree = converter.html_to_tree(html).ok()?;
    tree.root().find(|node| node.tag_name() == Some("table"))?;
    converter.convert(&tree).ok().filter(|s| !s.is_empty())
}

#[no_mangle]
extern "C" fn cuefloat_paste_html(html: *const c_char) -> bool {
    // AppKit owns the string for the duration of this synchronous callback.
    let html = unsafe { CStr::from_ptr(html) };
    let Some(markdown) = html.to_str().ok().and_then(convert_table) else {
        return false;
    };
    PASTES.lock().unwrap().push(egui::Event::Paste(markdown));
    if let Some(ctx) = CONTEXT.get() {
        ctx.request_repaint();
    }
    true
}

pub fn deliver(input: &mut egui::RawInput) {
    let mut pastes = PASTES.lock().unwrap();
    if !pastes.is_empty() {
        input.events.splice(0..0, pastes.drain(..));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markdown::{parse, Block};

    #[test]
    fn converts_document_with_table_and_keeps_surrounding_content() {
        let md = convert_table("<h1>Agenda</h1><table><tr><th>Tema</th><th>Min</th></tr><tr><td>A | B</td><td>5</td></tr></table><p>Fin.</p>").unwrap();
        let blocks = parse(&md).unwrap();
        let [Block::Text(before), Block::Table { rows, .. }, Block::Text(after)] =
            blocks.as_slice()
        else {
            panic!("expected text, table, text");
        };
        assert_eq!(before.text, "Agenda");
        assert_eq!(after.text, "Fin.");
        assert_eq!(rows[1][0].text, "A | B");
        assert_eq!(rows[1][1].text, "5");
        assert!(convert_table("<pre>&lt;table&gt;</pre>").is_none());
    }
}
