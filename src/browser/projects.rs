use super::{
    animation::{Effect, animate, cancel},
    dom::*,
};
use crate::model::{Category, Filter};
use wasm_bindgen::JsCast;
use web_sys::Element;
pub(super) fn preview(row: &Element) {
    update_preview(row, true);
}
fn update_preview(row: &Element, animated: bool) {
    let Some(card) = row.query_selector("[data-work-card]").ok().flatten() else {
        return;
    };
    let Some(aside) = query(".work-preview") else {
        return;
    };
    if let (Ok(Some(src)), Ok(Some(dst))) =
        (card.query_selector("img"), aside.query_selector("img"))
        && let Some(path) = src.get_attribute("src")
        && dst.get_attribute("src").as_deref() != Some(path.as_str())
    {
        // The reference re-mounts the keyed preview image, restarting its CSS animation.
        if let Some(frame) = dst.parent_element()
            && let Ok(new_frame) = frame.clone_node_with_deep(true)
            && let Some(new_frame) = new_frame.dyn_ref::<Element>()
            && let Ok(Some(img)) = new_frame.query_selector("img")
        {
            attr(&img, "src", &path);
            if !animated {
                style(new_frame, "animation", "none");
            } else {
                clear_style(new_frame, "animation");
            }
            report(
                frame.replace_with_with_node_1(new_frame.as_ref()),
                "replace preview",
            );
        }
    }
    if let (Ok(Some(src)), Ok(Some(dst))) = (
        card.query_selector(".project-title"),
        aside.query_selector(".preview-caption strong"),
    ) {
        dst.set_text_content(src.text_content().as_deref());
    }
    if let (Ok(Some(src)), Ok(Some(dst))) = (
        card.query_selector(".project-meta"),
        aside.query_selector(".preview-caption span"),
    ) {
        let value = src.text_content().unwrap_or_default();
        let category = card
            .get_attribute("data-category")
            .and_then(|v| Category::parse(&v));
        let label = match (category, indonesian()) {
            (Some(Category::Embedded), false) => "Embedded systems",
            (Some(Category::Embedded), true) => "Sistem embedded",
            _ => value.split(" / ").next().unwrap_or(&value),
        };
        dst.set_text_content(Some(label));
    }
}
#[derive(Clone)]
pub(super) struct Filters {
    rows: Vec<(Element, Category)>,
    list: Element,
    buttons: Vec<Element>,
}
impl Filters {
    pub(super) fn new() -> Option<Self> {
        let list = query(".project-list")?;
        let rows = all_in(&list, ".index-item")
            .into_iter()
            .map(|row| {
                let category = row
                    .query_selector("[data-category]")
                    .ok()
                    .flatten()?
                    .get_attribute("data-category")?;
                Some((row, Category::parse(&category)?))
            })
            .collect::<Option<Vec<_>>>()?;
        let buttons = all(".index-filters button");
        if buttons.len() != 4
            || buttons.iter().any(|b| {
                b.get_attribute("data-filter")
                    .as_deref()
                    .and_then(Filter::parse)
                    .is_none()
            })
        {
            return None;
        }
        if let Some(b) = query(".work-index-bar") {
            hidden(&b, false);
        }
        Some(Self {
            rows,
            list,
            buttons,
        })
    }
    pub(super) fn apply(&self, b: &Element) {
        let Some(filter) = b
            .get_attribute("data-filter")
            .as_deref()
            .and_then(Filter::parse)
        else {
            return;
        };
        if b.get_attribute("aria-pressed").as_deref() == Some("true") {
            self.reset_preview();
            return;
        }
        cancel(Some(Effect::Filter));
        for button in &self.buttons {
            attr(
                button,
                "aria-pressed",
                if button == b { "true" } else { "false" },
            );
        }
        let mut visible = Vec::new();
        for (row, category) in &self.rows {
            row.remove();
            if filter.accepts(*category) {
                report(self.list.append_child(row), "append project row");
                visible.push(row);
            }
        }
        for (i, row) in visible.iter().enumerate() {
            animate(row, Effect::Filter, (i.min(4) * 30) as f64);
        }
        if let Some(p) = query(".index-live") {
            let n = visible.len();
            p.set_text_content(Some(&format!(
                "{n} {}",
                if indonesian() {
                    "proyek"
                } else if n == 1 {
                    "project"
                } else {
                    "projects"
                }
            )));
        }
        if let Some(row) = visible.first() {
            preview(row);
        }
    }
    pub(super) fn restore(&self) {
        for (row, _) in &self.rows {
            report(self.list.append_child(row), "restore project row");
        }
        for button in &self.buttons {
            attr(
                button,
                "aria-pressed",
                if button.get_attribute("data-filter").as_deref() == Some("all") {
                    "true"
                } else {
                    "false"
                },
            );
        }
        if let Some(p) = query(".index-live") {
            p.set_text_content(Some(&format!(
                "{} {}",
                self.rows.len(),
                if indonesian() { "proyek" } else { "projects" }
            )));
        }
        cancel(Some(Effect::Filter));
        if let Some((row, _)) = self.rows.first() {
            update_preview(row, false);
        }
    }
    pub(super) fn reset_preview(&self) {
        if let Some(row) = all_in(&self.list, ".index-item").first() {
            preview(row);
        }
    }
}
