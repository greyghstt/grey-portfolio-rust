use crate::model::{Locale, Theme};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, Event, HtmlElement, Window};

pub(super) fn report<T>(result: Result<T, JsValue>, operation: &str) {
    if let Err(error) = result {
        web_sys::console::warn_2(&operation.into(), &error);
    }
}
pub(super) fn window() -> Window {
    web_sys::window().expect("browser window")
}
pub(super) fn doc() -> Document {
    window().document().expect("browser document")
}
pub(super) fn root() -> Element {
    doc().document_element().expect("document root")
}
pub(super) fn query(s: &str) -> Option<Element> {
    doc().query_selector(s).ok().flatten()
}
pub(super) fn all_in(el: &Element, s: &str) -> Vec<Element> {
    el.query_selector_all(s)
        .ok()
        .map(|ns| {
            (0..ns.length())
                .filter_map(|i| ns.item(i)?.dyn_into().ok())
                .collect()
        })
        .unwrap_or_default()
}
pub(super) fn all(s: &str) -> Vec<Element> {
    all_in(&root(), s)
}
pub(super) fn attr(el: &Element, name: &str, val: &str) {
    report(el.set_attribute(name, val), "set attribute");
}
pub(super) fn remove(el: &Element, name: &str) {
    report(el.remove_attribute(name), "remove attribute");
}
pub(super) fn hidden(el: &Element, hide: bool) {
    if hide {
        attr(el, "hidden", "")
    } else {
        remove(el, "hidden")
    }
}
pub(super) fn style(el: &Element, k: &str, v: &str) {
    if let Some(h) = el.dyn_ref::<HtmlElement>() {
        report(h.style().set_property(k, v), "set style");
    }
}
pub(super) fn clear_style(el: &Element, k: &str) {
    if let Some(h) = el.dyn_ref::<HtmlElement>() {
        report(h.style().remove_property(k), "remove style");
    }
}
pub(super) fn class(el: &Element, k: &str, on: bool) {
    report(el.class_list().toggle_with_force(k, on), "toggle class");
}
pub(super) fn matches(s: &str) -> bool {
    window()
        .match_media(s)
        .ok()
        .flatten()
        .is_some_and(|m| m.matches())
}
pub(super) fn low_motion() -> bool {
    root().get_attribute("data-motion-tier").as_deref() == Some("low")
}
pub(super) fn reduced() -> bool {
    matches("(prefers-reduced-motion: reduce)")
}
pub(super) fn theme() -> Theme {
    root()
        .get_attribute("data-theme")
        .as_deref()
        .and_then(Theme::parse)
        .unwrap_or_else(|| {
            if matches("(prefers-color-scheme: light)") {
                Theme::Light
            } else {
                Theme::Dark
            }
        })
}
pub(super) fn light() -> bool {
    theme() == Theme::Light
}
pub(super) fn paused() -> bool {
    root().get_attribute("data-ambient-paused").as_deref() == Some("true")
}
pub(super) fn indonesian() -> bool {
    root()
        .get_attribute("lang")
        .as_deref()
        .and_then(Locale::parse)
        == Some(Locale::Id)
}
pub(super) fn storage_get(k: &str) -> Option<String> {
    window()
        .local_storage()
        .ok()
        .flatten()?
        .get_item(k)
        .ok()
        .flatten()
}
pub(super) fn storage_set(k: &str, v: &str) {
    if let Ok(Some(s)) = window().local_storage() {
        let _ = s.set_item(k, v);
    }
}
pub(super) fn width() -> f64 {
    window()
        .inner_width()
        .ok()
        .and_then(|x| x.as_f64())
        .unwrap_or(1024.0)
}
pub(super) fn height() -> f64 {
    window()
        .inner_height()
        .ok()
        .and_then(|x| x.as_f64())
        .unwrap_or(768.0)
}
pub(super) fn scroll_y() -> f64 {
    window().scroll_y().unwrap_or(0.0)
}
pub(super) fn closest(el: &Element, s: &str) -> Option<Element> {
    el.closest(s).ok().flatten()
}
pub(super) fn target(e: &Event) -> Option<Element> {
    e.target()?.dyn_into().ok()
}
pub(super) fn focus(el: &Element) {
    if let Some(h) = el.dyn_ref::<HtmlElement>() {
        report(h.focus(), "focus");
    }
}
