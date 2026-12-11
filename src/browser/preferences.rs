use super::dom::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlDialogElement;

pub(super) fn sync_theme() {
    if let Some(b) = query(".theme-switch") {
        attr(&b, "aria-pressed", if light() { "true" } else { "false" });
        if let Ok(Some(svg)) = b.query_selector("svg") {
            svg.set_inner_html(if light(){r#"<path d="M20.5 14.1A8.7 8.7 0 0 1 9.9 3.5a8.8 8.8 0 1 0 10.6 10.6Z"/>"#}else{r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5"/>"#});
        }
        hidden(&b, false);
    }
}
pub(super) fn sync_motion() {
    if let Some(b) = query(".motion-preference") {
        attr(&b, "aria-pressed", if paused() { "false" } else { "true" });
        if let Ok(Some(s)) = b.query_selector("span") {
            s.set_text_content(Some(match (indonesian(), paused()) {
                (true, true) => "Mati",
                (true, false) => "Aktif",
                (false, true) => "Off",
                _ => "On",
            }));
        }
    }
}
pub(super) fn menu() -> Option<HtmlDialogElement> {
    query(".quick-dialog")?.dyn_into().ok()
}
pub(super) fn toggle_menu() {
    if let Some(d) = menu() {
        if d.open() {
            d.close()
        } else {
            report(d.show_modal(), "open menu");
        }
    }
}
