use crate::geometry::{Mode, Projection, shape};
use std::{cell::RefCell, f64::consts::TAU};
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::{
    CanvasRenderingContext2d, Document, Element, Event, EventTarget, HtmlCanvasElement,
    HtmlDialogElement, HtmlElement, IntersectionObserver, IntersectionObserverEntry,
    IntersectionObserverInit, KeyboardEvent, PointerEvent, ResizeObserver, Window,
};

fn window() -> Window {
    web_sys::window().expect("browser window")
}
fn doc() -> Document {
    window().document().expect("browser document")
}
fn root() -> Element {
    doc().document_element().expect("document root")
}
fn query(s: &str) -> Option<Element> {
    doc().query_selector(s).ok().flatten()
}
fn all_in(el: &Element, s: &str) -> Vec<Element> {
    el.query_selector_all(s)
        .ok()
        .map(|ns| {
            (0..ns.length())
                .filter_map(|i| ns.item(i)?.dyn_into().ok())
                .collect()
        })
        .unwrap_or_default()
}
fn all(s: &str) -> Vec<Element> {
    all_in(&root(), s)
}
fn attr(el: &Element, name: &str, val: &str) {
    let _ = el.set_attribute(name, val);
}
fn remove(el: &Element, name: &str) {
    let _ = el.remove_attribute(name);
}
fn hidden(el: &Element, hide: bool) {
    if hide {
        attr(el, "hidden", "")
    } else {
        remove(el, "hidden")
    }
}
fn style(el: &Element, k: &str, v: &str) {
    if let Some(h) = el.dyn_ref::<HtmlElement>() {
        let _ = h.style().set_property(k, v);
    }
}
fn clear_style(el: &Element, k: &str) {
    if let Some(h) = el.dyn_ref::<HtmlElement>() {
        let _ = h.style().remove_property(k);
    }
}
fn class(el: &Element, k: &str, on: bool) {
    let _ = el.class_list().toggle_with_force(k, on);
}
fn matches(s: &str) -> bool {
    window()
        .match_media(s)
        .ok()
        .flatten()
        .is_some_and(|m| m.matches())
}
fn reduced() -> bool {
    matches("(prefers-reduced-motion: reduce)")
}
fn light() -> bool {
    match root().get_attribute("data-theme").as_deref() {
        Some("light") => true,
        Some("dark") => false,
        _ => matches("(prefers-color-scheme: light)"),
    }
}
fn paused() -> bool {
    root().get_attribute("data-ambient-paused").as_deref() == Some("true")
}
fn indonesian() -> bool {
    root().get_attribute("lang").as_deref() == Some("id")
}
fn storage_get(k: &str) -> Option<String> {
    window()
        .local_storage()
        .ok()
        .flatten()?
        .get_item(k)
        .ok()
        .flatten()
}
fn storage_set(k: &str, v: &str) {
    if let Ok(Some(s)) = window().local_storage() {
        let _ = s.set_item(k, v);
    }
}
fn width() -> f64 {
    window()
        .inner_width()
        .ok()
        .and_then(|x| x.as_f64())
        .unwrap_or(1024.0)
}
fn height() -> f64 {
    window()
        .inner_height()
        .ok()
        .and_then(|x| x.as_f64())
        .unwrap_or(768.0)
}
fn scroll_y() -> f64 {
    window().scroll_y().unwrap_or(0.0)
}
fn closest(el: &Element, s: &str) -> Option<Element> {
    el.closest(s).ok().flatten()
}
fn target(e: &Event) -> Option<Element> {
    e.target()?.dyn_into().ok()
}
fn on(t: &EventTarget, name: &str, f: impl FnMut(Event) + 'static) -> Result<(), JsValue> {
    let c = Closure::<dyn FnMut(Event)>::new(f);
    t.add_event_listener_with_callback(name, c.as_ref().unchecked_ref())?;
    // Page-lifetime listeners; browser releases them with the document.
    c.forget();
    Ok(())
}
fn focus(el: &Element) {
    if let Some(h) = el.dyn_ref::<HtmlElement>() {
        let _ = h.focus();
    }
}
fn sync_theme() {
    if let Some(b) = query(".theme-switch") {
        attr(&b, "aria-pressed", if light() { "true" } else { "false" });
        if let Ok(Some(svg)) = b.query_selector("svg") {
            svg.set_inner_html(if light(){r#"<path d="M20.5 14.1A8.7 8.7 0 0 1 9.9 3.5a8.8 8.8 0 1 0 10.6 10.6Z"/>"#}else{r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5"/>"#});
        }
        hidden(&b, false);
    }
}
fn sync_motion() {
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
fn menu() -> Option<HtmlDialogElement> {
    query(".quick-dialog")?.dyn_into().ok()
}
fn toggle_menu() {
    if let Some(d) = menu() {
        if d.open() {
            d.close()
        } else {
            let _ = d.show_modal();
        }
    }
}
fn animate(el: &Element, offset: f64, delay: f64, duration: f64) {
    if reduced() {
        return;
    }
    // Use the browser's Web Animations API through a Rust binding, without authored JS logic.
    let Ok(fun) = js_sys::Reflect::get(el, &JsValue::from_str("animate")) else {
        return;
    };
    let Ok(fun) = fun.dyn_into::<js_sys::Function>() else {
        return;
    };
    let frames = js_sys::Array::new();
    for (opacity, transform) in [
        (0.42, format!("translateY({offset}px)")),
        (1.0, "translateY(0)".to_string()),
    ] {
        let k = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&k, &"opacity".into(), &opacity.into());
        let _ = js_sys::Reflect::set(&k, &"transform".into(), &transform.into());
        frames.push(&k);
    }
    let opts = js_sys::Object::new();
    for (k, v) in [
        ("duration", duration.into()),
        ("delay", delay.into()),
        ("easing", "cubic-bezier(.16,1,.3,1)".into()),
        ("fill", "backwards".into()),
    ] {
        let _ = js_sys::Reflect::set(&opts, &k.into(), &v);
    }
    let _ = fun.call2(el, &frames, &opts);
}
fn preview(row: &Element) {
    let Some(card) = row.query_selector("[data-work-card]").ok().flatten() else {
        return;
    };
    let Some(aside) = query(".work-preview") else {
        return;
    };
    if let (Ok(Some(src)), Ok(Some(dst))) =
        (card.query_selector("img"), aside.query_selector("img"))
        && let Some(path) = src.get_attribute("src")
    {
        attr(&dst, "src", &path);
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
        dst.set_text_content(Some(value.split(" / ").next().unwrap_or(&value)));
    }
    if let Ok(Some(el)) = aside.query_selector(".preview-image") {
        animate(&el, 6.0, 0.0, 180.0);
    }
}
struct Filters {
    rows: Vec<Element>,
    list: Element,
    buttons: Vec<Element>,
}
impl Filters {
    fn new() -> Option<Self> {
        let list = query(".project-list")?;
        let rows = all_in(&list, ".index-item");
        let buttons = all(".index-filters button");
        let keys = ["all", "autonomy", "software", "embedded"];
        for (b, key) in buttons.iter().zip(keys) {
            attr(b, "data-filter", key);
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
    fn apply(&self, b: &Element) {
        let filter = b
            .get_attribute("data-filter")
            .unwrap_or_else(|| "all".into());
        for button in &self.buttons {
            attr(
                button,
                "aria-pressed",
                if button == b { "true" } else { "false" },
            );
        }
        let mut visible = Vec::new();
        for row in &self.rows {
            let cat = row
                .query_selector("[data-category]")
                .ok()
                .flatten()
                .and_then(|e| e.get_attribute("data-category"));
            row.remove();
            if filter == "all" || cat.as_deref() == Some(&filter) {
                let _ = self.list.append_child(row);
                visible.push(row);
            }
        }
        for (i, row) in visible.iter().enumerate() {
            animate(row, 8.0, (i.min(4) * 30) as f64, 210.0);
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
    fn reset_preview(&self) {
        if let Some(row) = all_in(&self.list, ".index-item").first() {
            preview(row);
        }
    }
}
#[derive(Default)]
struct Cursor {
    x: f64,
    y: f64,
    fx: f64,
    fy: f64,
    visible: bool,
    magnetic: Option<Element>,
    spot: Option<Element>,
    hero: Option<Element>,
}
impl Cursor {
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
    fn reset(&mut self) {
        if let Some(c) = query(".cursor") {
            for k in [
                "is-visible",
                "is-interactive",
                "is-labelled",
                "is-lab",
                "label-left",
                "label-up",
            ] {
                class(&c, k, false);
            }
        }
        for el in [&mut self.magnetic, &mut self.spot, &mut self.hero] {
            if let Some(e) = el.take() {
                Self::clear(&e);
            }
        }
        self.visible = false;
    }
    fn replace(slot: &mut Option<Element>, next: Option<Element>) {
        if *slot != next {
            if let Some(e) = slot.take() {
                Self::clear(&e);
            }
            *slot = next;
        }
    }
    fn move_to(&mut self, e: &PointerEvent, el: &Element) {
        if reduced()
            || !matches("(hover: hover) and (pointer: fine)")
            || e.pointer_type() != "mouse"
            || doc().hidden()
        {
            self.reset();
            return;
        }
        let Some(c) = query(".cursor") else { return };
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
        Self::replace(&mut self.hero, closest(el, "[data-signal]"));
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
        let lab = self.hero.is_some() && closest(el, ".hero-copy,a,button").is_none();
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
    fn frame(&mut self) -> bool {
        if !self.visible {
            return false;
        }
        self.fx += (self.x - self.fx) * 0.24;
        self.fy += (self.y - self.fy) * 0.24;
        if let Some(c) = query(".cursor") {
            style(
                &c,
                "transform",
                &format!("translate3d({:.1}px,{:.1}px,0)", self.fx, self.fy),
            );
        }
        (self.x - self.fx).abs() + (self.y - self.fy).abs() > 0.25
    }
}
struct Lab {
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    box_el: Element,
    w: f64,
    h: f64,
    t: f64,
    last: f64,
    drawn: f64,
    interval: f64,
    slow: u8,
    visible: bool,
    dirty: bool,
    coarse: bool,
    light: bool,
    moving: bool,
    px: f64,
    py: f64,
    tx: f64,
    ty: f64,
    pulse: f64,
    scroll: f64,
    old: Mode,
    current: Mode,
    blend: f64,
}
impl Lab {
    fn new() -> Option<Self> {
        let canvas: HtmlCanvasElement = query(".lab-canvas")?.dyn_into().ok()?;
        let ctx = canvas.get_context("2d").ok().flatten()?.dyn_into().ok()?;
        let box_el = query(".ambient-window")?;
        let coarse = matches("(pointer: coarse)");
        Some(Self {
            canvas,
            ctx,
            box_el,
            w: 1.0,
            h: 1.0,
            t: 0.0,
            last: 0.0,
            drawn: 0.0,
            interval: if coarse { 42.0 } else { 30.0 },
            slow: 0,
            visible: true,
            dirty: true,
            coarse,
            light: light(),
            moving: false,
            px: 0.0,
            py: 0.0,
            tx: 0.0,
            ty: 0.0,
            pulse: 0.0,
            scroll: 0.0,
            old: Mode::Orbit,
            current: Mode::Orbit,
            blend: 1.0,
        })
    }
    fn resize(&mut self) {
        let r = self.box_el.get_bounding_client_rect();
        self.w = r.width().max(1.0);
        self.h = r.height().max(1.0);
        let d = window()
            .device_pixel_ratio()
            .min(1.5)
            .min((2_200_000.0 / (self.w * self.h)).sqrt());
        self.canvas.set_width((self.w * d).round() as u32);
        self.canvas.set_height((self.h * d).round() as u32);
        let _ = self.ctx.set_transform(d, 0.0, 0.0, d, 0.0, 0.0);
        self.dirty = true;
    }
    fn active(&self) -> bool {
        self.visible && !doc().hidden() && !paused() && !reduced()
    }
    fn draw(&mut self, now: f64) -> bool {
        if !self.visible || doc().hidden() {
            self.last = 0.0;
            return false;
        }
        let motion = self.active();
        if !self.dirty && !motion && !self.moving {
            return false;
        }
        if !self.dirty && motion && now - self.drawn < self.interval {
            return true;
        }
        let start = window().performance().map_or(now, |p| p.now());
        let dt = if self.last > 0.0 {
            ((now - self.last) / 1000.0).clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.last = now;
        if motion {
            self.t += dt;
            let mode = Mode::for_cycle((self.t / 9.0).floor() as u64);
            if mode != self.current {
                self.old = self.current;
                self.current = mode;
                self.blend = 0.0;
            }
            self.px += (self.tx - self.px) * 0.09;
            self.py += (self.ty - self.py) * 0.09;
            self.scroll += ((scroll_y() / self.h).clamp(0.0, 1.0) - self.scroll) * 0.06;
            self.blend = (self.blend + dt * 0.75).min(1.0);
            self.pulse = (self.pulse - dt * 0.85).max(0.0);
        } else {
            self.blend = 1.0;
            self.px = 0.0;
            self.py = 0.0;
            self.pulse = 0.0;
        }
        self.moving = motion;
        self.dirty = false;
        self.drawn = now;
        self.light = light();
        attr(&self.canvas, "data-form", self.current.name());
        let proj = Projection {
            width: self.w,
            height: self.h,
            rx: -0.62 + self.py * 0.38,
            ry: self.t * 0.19 + self.px * 0.45 + 0.35,
            scroll: self.scroll,
        };
        let t = self.t;
        let blend = self.blend;
        let pulse = self.pulse;
        let mode = self.current;
        let old = self.old;
        let coords = |u: f64, v: f64| {
            let b = shape(mode, u, v, t);
            let a = if blend < 1.0 { shape(old, u, v, t) } else { b };
            let e = blend * blend * (3.0 - 2.0 * blend);
            let k = 1.0 + pulse * 0.08 * (TAU * u - t * 5.0).sin();
            proj.project(std::array::from_fn(|i| (a[i] + (b[i] - a[i]) * e) * k))
        };
        let ctx = &self.ctx;
        ctx.clear_rect(0.0, 0.0, self.w, self.h);
        let compact = self.coarse || self.w < 650.0;
        for family in 0..2 {
            let (lines, steps) = match (family, compact) {
                (0, true) => (12, 43),
                (0, false) => (17, 65),
                (_, true) => (16, 23),
                _ => (24, 33),
            };
            for i in 0..lines {
                ctx.begin_path();
                let mut depth = 0.0;
                for j in 0..steps {
                    let a = i as f64 / (lines - 1) as f64;
                    let b = j as f64 / (steps - 1) as f64;
                    let [x, y, z] = if family == 0 {
                        coords(b, a)
                    } else {
                        coords(a, b)
                    };
                    if j == 0 {
                        ctx.move_to(x, y)
                    } else {
                        ctx.line_to(x, y)
                    }
                    depth += z / steps as f64;
                }
                let alpha = (0.64 - depth * 0.35).clamp(0.2, 0.95);
                let highlight = family == 0 && i % 6 == 0;
                let color = match (self.light, highlight) {
                    (true, true) => "35,83,150",
                    (true, false) => "51,104,182",
                    (false, true) => "170,204,255",
                    _ => "65,136,255",
                };
                ctx.set_stroke_style_str(&format!("rgba({color},{alpha})"));
                ctx.set_line_width(if highlight { 1.9 } else { 0.95 });
                ctx.stroke();
            }
        }
        for i in 0..12 {
            let [x, y, z] = coords(i as f64 / 12.0, 0.25);
            ctx.begin_path();
            let _ = ctx.arc(x, y, if z < 0.0 { 2.0 } else { 1.2 }, 0.0, TAU);
            ctx.set_fill_style_str(if self.light {
                "#285796"
            } else if z < 0.0 {
                "#b8d1ff"
            } else {
                "#6089c6"
            });
            ctx.fill();
        }
        if pulse > 0.0 {
            ctx.begin_path();
            let _ = ctx.arc(
                self.w * 0.5,
                self.h * 0.49,
                self.w.min(self.h) * (0.12 + (1.0 - pulse) * 0.42),
                0.0,
                TAU,
            );
            ctx.set_stroke_style_str(&format!(
                "rgba({},{})",
                if self.light {
                    "48,100,176"
                } else {
                    "137,182,255"
                },
                pulse * 0.65
            ));
            ctx.set_line_width(1.2);
            ctx.stroke();
        }
        if motion {
            let elapsed = window().performance().map_or(start, |p| p.now()) - start;
            self.slow = if elapsed > 13.0 {
                self.slow.saturating_add(1)
            } else {
                self.slow.saturating_sub(1)
            };
            if self.slow > 20 {
                self.interval = 55.0;
            } else if self.slow > 5 {
                self.interval = self.interval.max(42.0);
            }
        }
        motion
    }
}
#[derive(Default)]
struct App {
    frame: i32,
    dirty_scroll: bool,
    lab: Option<Lab>,
    cursor: Cursor,
    filters: Option<Filters>,
    reveal: Vec<Element>,
}
type FrameCallback = Closure<dyn FnMut(f64)>;
thread_local! {
    static APP:RefCell<App>=RefCell::new(App::default());
    static FRAME:RefCell<Option<FrameCallback>>=const{RefCell::new(None)};
}
fn schedule() {
    APP.with(|a| {
        let mut a = a.borrow_mut();
        if a.frame == 0 {
            FRAME.with(|f| {
                if let Some(c) = f.borrow().as_ref() {
                    a.frame = window()
                        .request_animation_frame(c.as_ref().unchecked_ref())
                        .unwrap_or(0);
                }
            });
        }
    });
}
fn scroll_update(app: &mut App) {
    let max = (root().scroll_height() as f64 - height()).max(1.0);
    if let Some(p) = query("[data-reading-progress]").or_else(|| query("[data-site-progress]")) {
        style(
            &p,
            "transform",
            &format!("scaleX({})", (scroll_y() / max).clamp(0.0, 1.0)),
        );
    }
    let mut current = "home";
    for id in ["home", "overview", "about-preview", "connect"] {
        if doc()
            .get_element_by_id(id)
            .is_some_and(|e| e.get_bounding_client_rect().top() < height() * 0.42)
        {
            current = id;
        }
    }
    for a in all(".chapter-rail a") {
        if a.get_attribute("href") == Some(format!("#{current}")) {
            attr(&a, "aria-current", "location")
        } else {
            remove(&a, "aria-current")
        }
    }
    app.reveal.retain(|el| {
        let r = el.get_bounding_client_rect();
        if r.top() < height() * 0.88 && r.bottom() > 0.0 {
            if !reduced() && r.top() > 120.0 {
                let group = el.get_attribute("data-reveal").as_deref() == Some("stagger");
                let mut children = if group {
                    all_in(el, "article,li")
                } else {
                    vec![]
                };
                if children.is_empty() {
                    children.push(el.clone());
                }
                for (i, e) in children.iter().take(8).enumerate() {
                    if !doc().active_element().is_some_and(|a| e.contains(Some(&a))) {
                        animate(e, 22.0, i as f64 * 65.0, 520.0);
                    }
                }
            }
            false
        } else {
            true
        }
    });
}
fn tick(now: f64) {
    let more = APP.with(|a| {
        let mut a = a.borrow_mut();
        a.frame = 0;
        if a.dirty_scroll {
            a.dirty_scroll = false;
            scroll_update(&mut a);
        }
        let cursor = a.cursor.frame();
        let lab = a.lab.as_mut().is_some_and(|l| l.draw(now));
        cursor || lab
    });
    if more {
        schedule();
    }
}
fn change_lab(f: impl FnOnce(&mut Lab)) {
    APP.with(|a| {
        if let Some(l) = a.borrow_mut().lab.as_mut() {
            f(l);
        }
    });
    schedule();
}
fn reset_cursor() {
    APP.with(|a| a.borrow_mut().cursor.reset());
}
fn on_scroll() {
    APP.with(|a| {
        let mut a = a.borrow_mut();
        a.dirty_scroll = true;
        {
            let slot = &mut a.cursor.spot;
            if let Some(e) = slot.take() {
                Cursor::clear(&e);
            }
        }
    });
    schedule();
}
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    if let Some(t) = storage_get("portfolio-theme").filter(|s| s == "light" || s == "dark") {
        attr(&root(), "data-theme", &t);
    }
    if storage_get("portfolio-motion").as_deref() == Some("off") {
        attr(&root(), "data-ambient-paused", "true");
    }
    attr(&root(), "data-motion-tier", "normal");
    sync_theme();
    sync_motion();
    for s in [".quick-trigger", ".chapter-rail"] {
        if let Some(el) = query(s) {
            hidden(&el, false);
        }
    }
    FRAME.with(|f| *f.borrow_mut() = Some(Closure::new(tick)));
    APP.with(|a| {
        let mut a = a.borrow_mut();
        a.filters = Filters::new();
        a.dirty_scroll = true;
        a.reveal = all("[data-reveal]")
            .into_iter()
            .filter(|e| e.get_bounding_client_rect().top() > height())
            .collect();
        if let Some(mut l) = Lab::new() {
            hidden(&l.canvas, false);
            l.resize();
            l.draw(window().performance().map_or(0.0, |p| p.now()));
            if let Some(f) = query(".lab-fallback") {
                hidden(&f, true);
            }
            a.lab = Some(l);
        }
    });
    if let Some(box_el) = query(".ambient-window") {
        let c = Closure::<dyn FnMut(js_sys::Array, IntersectionObserver)>::new(
            move |entries: js_sys::Array, _: IntersectionObserver| {
                if let Some(e) = entries.get(0).dyn_ref::<IntersectionObserverEntry>() {
                    change_lab(|l| {
                        l.visible = e.is_intersecting() && e.intersection_ratio() >= 0.05;
                        l.last = 0.0;
                        l.dirty = true;
                    });
                }
            },
        );
        let opts = IntersectionObserverInit::new();
        opts.set_threshold(&JsValue::from_f64(0.05));
        let o = IntersectionObserver::new_with_options(c.as_ref().unchecked_ref(), &opts)?;
        o.observe(&box_el);
        c.forget();
        std::mem::forget(o);
        let resize = Closure::<dyn FnMut(js_sys::Array, ResizeObserver)>::new(move |_, _| {
            change_lab(Lab::resize)
        });
        let ro = ResizeObserver::new(resize.as_ref().unchecked_ref())?;
        ro.observe(&box_el);
        resize.forget();
        std::mem::forget(ro);
    }
    on(doc().as_ref(), "click", move |e| {
        let Some(el) = target(&e) else { return };
        if closest(&el, ".theme-switch").is_some() {
            let next = if light() { "dark" } else { "light" };
            attr(&root(), "data-theme", next);
            storage_set("portfolio-theme", next);
            sync_theme();
            change_lab(|l| l.dirty = true);
        } else if closest(&el, ".motion-preference").is_some() {
            let off = !paused();
            attr(
                &root(),
                "data-ambient-paused",
                if off { "true" } else { "false" },
            );
            storage_set("portfolio-motion", if off { "off" } else { "on" });
            sync_motion();
            change_lab(|l| {
                l.dirty = true;
                l.last = 0.0;
            });
        } else if closest(&el, ".quick-trigger").is_some() {
            if let Some(d) = menu() {
                let _ = d.show_modal();
            }
        } else if closest(&el, ".quick-top button").is_some()
            || el.class_list().contains("quick-dialog")
        {
            if let Some(d) = menu() {
                d.close();
            }
        } else if let Some(b) = closest(&el, ".index-filters button") {
            APP.with(|a| {
                if let Some(f) = &a.borrow().filters {
                    f.apply(&b);
                }
            });
        }
    })?;
    if let Some(d) = menu() {
        on(d.as_ref(), "close", |_| {
            if let Some(t) = query(".quick-trigger") {
                focus(&t);
            }
        })?;
    }
    on(doc().as_ref(), "keydown", |e| {
        if let Some(k) = e.dyn_ref::<KeyboardEvent>() {
            if (k.ctrl_key() || k.meta_key()) && k.key().eq_ignore_ascii_case("k") {
                e.prevent_default();
                toggle_menu();
            } else if k.key() == "Escape" {
                APP.with(|a| {
                    if let Some(f) = &a.borrow().filters {
                        f.reset_preview();
                    }
                });
            }
        }
    })?;
    for row in all(".index-item") {
        let r = row.clone();
        on(row.as_ref(), "pointerenter", move |e| {
            if e.dyn_ref::<PointerEvent>()
                .is_some_and(|p| p.pointer_type() == "mouse")
            {
                preview(&r);
            }
        })?;
        let r = row.clone();
        on(row.as_ref(), "focusin", move |_| preview(&r))?;
    }
    if let Some(list) = query(".project-list") {
        on(list.as_ref(), "pointerleave", |_| {
            if !doc()
                .active_element()
                .is_some_and(|e| closest(&e, ".index-item").is_some())
            {
                APP.with(|a| {
                    if let Some(f) = &a.borrow().filters {
                        f.reset_preview();
                    }
                });
            }
        })?;
        on(list.as_ref(), "focusout", |e| {
            if e.dyn_ref::<web_sys::FocusEvent>()
                .and_then(|f| f.related_target())
                .and_then(|t| t.dyn_into::<Element>().ok())
                .is_none_or(|el| closest(&el, ".index-item").is_none())
            {
                APP.with(|a| {
                    if let Some(f) = &a.borrow().filters {
                        f.reset_preview();
                    }
                });
            }
        })?;
    }
    on(doc().as_ref(), "pointermove", |e| {
        if let (Some(p), Some(el)) = (e.dyn_ref::<PointerEvent>(), target(&e)) {
            APP.with(|a| {
                let mut a = a.borrow_mut();
                a.cursor.move_to(p, &el);
                if let Some(l) = a.lab.as_mut() {
                    if l.active()
                        && p.pointer_type() == "mouse"
                        && closest(&el, "[data-signal]").is_some()
                    {
                        let r = l.box_el.get_bounding_client_rect();
                        l.tx = ((p.client_x() as f64 - r.left()) / r.width().max(1.0)) * 2.0 - 1.0;
                        l.ty = ((p.client_y() as f64 - r.top()) / r.height().max(1.0)) * 2.0 - 1.0;
                    } else {
                        l.tx = 0.0;
                        l.ty = 0.0;
                    }
                }
            });
            schedule();
        }
    })?;
    on(root().as_ref(), "pointerleave", |_| reset_cursor())?;
    for event in ["blur", "pagehide", "resize"] {
        on(window().as_ref(), event, |_| reset_cursor())?;
    }
    on(window().as_ref(), "scroll", |_| on_scroll())?;
    on(window().as_ref(), "resize", |_| on_scroll())?;
    on(window().as_ref(), "pageshow", |_| {
        on_scroll();
        change_lab(|l| {
            l.dirty = true;
            l.last = 0.0;
        });
    })?;
    on(doc().as_ref(), "visibilitychange", |_| {
        reset_cursor();
        change_lab(|l| {
            l.last = 0.0;
            l.dirty = true;
        });
    })?;
    if let Some(hero) = query("[data-signal]") {
        on(hero.as_ref(), "pointerup", |e| {
            if let (Some(p), Some(el)) = (e.dyn_ref::<PointerEvent>(), target(&e))
                && p.button() == 0
                && closest(&el, "a,button,.hero-copy").is_none()
                && window()
                    .get_selection()
                    .ok()
                    .flatten()
                    .is_none_or(|s| s.to_string().as_string().unwrap_or_default().is_empty())
            {
                change_lab(|l| {
                    if l.active() {
                        l.pulse = 1.0;
                        l.dirty = true;
                    }
                });
            }
        })?;
    }
    for pref in [
        "(prefers-reduced-motion: reduce)",
        "(prefers-color-scheme: light)",
        "(hover: hover) and (pointer: fine)",
    ] {
        if let Ok(Some(m)) = window().match_media(pref) {
            on(m.as_ref(), "change", |_| {
                reset_cursor();
                sync_theme();
                change_lab(|l| {
                    l.dirty = true;
                    l.last = 0.0;
                });
            })?;
        }
    }
    attr(&root(), "data-rust-ready", "true");
    schedule();
    Ok(())
}
