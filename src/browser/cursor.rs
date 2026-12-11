use super::dom::*;
use web_sys::{Element, PointerEvent};
#[derive(Default)]
pub(super) struct Cursor {
    element: Option<Element>,
    x: f64,
    y: f64,
    fx: f64,
    fy: f64,
    visible: bool,
    dirty: bool,
    magnetic: Option<Element>,
    spot: Option<Element>,
    hero: Option<Element>,
    signal_visible: bool,
    started: f64,
    last: f64,
    samples: u8,
    slow: u8,
}
impl Cursor {
    pub(super) fn new() -> Self {
        Self {
            element: query(".cursor"),
            started: window().performance().map_or(0.0, |p| p.now()),
            ..Self::default()
        }
    }
    fn clear(el: &Element) {
        for k in [
            "--mag-x",
            "--mag-y",
            "--spot-x",
            "--spot-y",
            "--tilt-x",
            "--tilt-y",
            "--signal-x",
            "--signal-y",
        ] {
            clear_style(el, k);
        }
        class(el, "spot-active", false);
    }
    pub(super) fn reset(&mut self) {
        if let Some(c) = self.element.as_ref() {
            for k in [
                "is-visible",
                "is-interactive",
                "is-labelled",
                "is-lab",
                "label-left",
                "label-up",
            ] {
                class(c, k, false);
            }
        }
        self.clear_effects();
        self.visible = false;
        self.dirty = false;
        self.last = 0.0;
        self.samples = 0;
        self.slow = 0;
    }
    pub(super) fn clear_effects(&mut self) {
        for el in [&mut self.magnetic, &mut self.spot, &mut self.hero] {
            if let Some(e) = el.take() {
                Self::clear(&e);
            }
        }
    }
    pub(super) fn signal_visible(&mut self, visible: bool) {
        self.signal_visible = visible;
        if !visible {
            Self::replace(&mut self.hero, None);
        }
    }
    fn replace(slot: &mut Option<Element>, next: Option<Element>) {
        if *slot != next {
            if let Some(e) = slot.take() {
                Self::clear(&e);
            }
            *slot = next;
        }
    }
    pub(super) fn move_to(&mut self, e: &PointerEvent, el: &Element) {
        if reduced()
            || low_motion()
            || !matches("(hover: hover) and (pointer: fine)")
            || e.pointer_type() != "mouse"
            || doc().hidden()
        {
            self.reset();
            return;
        }
        let Some(c) = self.element.clone() else {
            return;
        };
        self.dirty = true;
        self.x = e.client_x() as f64;
        self.y = e.client_y() as f64;
        if !self.visible {
            self.fx = self.x;
            self.fy = self.y;
            self.visible = true;
            class(&c, "is-visible", true);
        }
        Self::replace(&mut self.magnetic, closest(el, "[data-magnetic]"));
        Self::replace(&mut self.spot, closest(el, "[data-spotlight]"));
        Self::replace(
            &mut self.hero,
            if self.signal_visible {
                closest(el, "[data-signal]")
            } else {
                None
            },
        );
        if let Some(a) = &self.magnetic {
            let r = a.get_bounding_client_rect();
            style(
                a,
                "--mag-x",
                &format!(
                    "{}px",
                    ((self.x - r.left()) / r.width().max(1.0) - 0.5).clamp(-0.5, 0.5) * 12.0
                ),
            );
            style(
                a,
                "--mag-y",
                &format!(
                    "{}px",
                    ((self.y - r.top()) / r.height().max(1.0) - 0.5).clamp(-0.5, 0.5) * 8.0
                ),
            );
        }
        if let Some(a) = &self.spot {
            let r = a.get_bounding_client_rect();
            style(a, "--spot-x", &format!("{}px", self.x - r.left()));
            style(a, "--spot-y", &format!("{}px", self.y - r.top()));
            style(
                a,
                "--tilt-x",
                &format!(
                    "{}deg",
                    ((0.5 - (self.y - r.top()) / r.height().max(1.0)) * 9.0).clamp(-4.5, 4.5)
                ),
            );
            style(
                a,
                "--tilt-y",
                &format!(
                    "{}deg",
                    (((self.x - r.left()) / r.width().max(1.0) - 0.5) * 12.0).clamp(-6.0, 6.0)
                ),
            );
            class(a, "spot-active", true);
        }
        if let Some(a) = &self.hero {
            let r = a.get_bounding_client_rect();
            style(
                a,
                "--signal-x",
                &format!(
                    "{}px",
                    ((self.x - r.left()) / r.width().max(1.0) - 0.5).clamp(-0.5, 0.5) * 22.0
                ),
            );
            style(
                a,
                "--signal-y",
                &format!(
                    "{}px",
                    ((self.y - r.top()) / r.height().max(1.0) - 0.5).clamp(-0.5, 0.5) * 22.0
                ),
            );
        }
        let link = closest(el, "a,button");
        let lab =
            closest(el, "[data-signal]").is_some() && closest(el, ".hero-copy,a,button").is_none();
        let label = link
            .as_ref()
            .and_then(|e| e.get_attribute("data-cursor"))
            .unwrap_or_else(|| {
                if lab {
                    if indonesian() {
                        "Pulsa".into()
                    } else {
                        "Pulse".into()
                    }
                } else {
                    String::new()
                }
            });
        class(&c, "is-interactive", link.is_some());
        class(&c, "is-lab", lab);
        class(&c, "is-labelled", !label.is_empty());
        class(&c, "label-left", self.x > width() - 150.0);
        class(&c, "label-up", self.y > height() - 60.0);
        if let Some(l) = query(".cursor-label") {
            l.set_text_content(Some(&label));
        }
    }
    pub(super) fn frame(&mut self, now: f64) -> bool {
        if !self.visible || !self.dirty {
            return false;
        }
        if reduced()
            || low_motion()
            || doc().hidden()
            || !matches("(hover: hover) and (pointer: fine)")
        {
            self.reset();
            return false;
        }
        if self.last > 0.0 && now - self.started > 2500.0 {
            self.samples += 1;
            if now - self.last > 34.0 {
                self.slow += 1;
            }
            if self.samples >= 12 {
                if self.slow >= 8 {
                    attr(&root(), "data-motion-tier", "low");
                    super::animation::cancel(None);
                    self.reset();
                    return false;
                }
                self.samples = 0;
                self.slow = 0;
            }
        }
        self.last = now;
        self.fx += (self.x - self.fx) * 0.24;
        self.fy += (self.y - self.fy) * 0.24;
        let moving = (self.x - self.fx).abs() + (self.y - self.fy).abs() > 0.25;
        if !moving {
            self.fx = self.x;
            self.fy = self.y;
            self.dirty = false;
            self.last = 0.0;
            self.samples = 0;
            self.slow = 0;
        }
        if let Some(c) = self.element.as_ref() {
            style(
                c,
                "transform",
                &format!("translate3d({:.1}px,{:.1}px,0)", self.fx, self.fy),
            );
        }
        moving
    }
}
