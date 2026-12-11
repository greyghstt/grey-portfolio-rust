//! Browser runtime. The document owns a single mounted application.
mod animation;
mod canvas;
mod cursor;
mod dom;
mod lifecycle;
mod preferences;
mod projects;
use self::{
    animation::{Effect, animate, cancel},
    canvas::Lab,
    cursor::Cursor,
    dom::*,
    lifecycle::Resources,
    preferences::*,
    projects::{Filters, preview},
};
use std::cell::RefCell;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::{
    Element, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
    KeyboardEvent, MutationObserver, MutationObserverInit, PointerEvent, ResizeObserver,
};
#[derive(Default)]
struct App {
    frame: Option<i32>,
    suspended: bool,
    dirty_scroll: bool,
    lab: Option<Lab>,
    cursor: Cursor,
    filters: Option<Filters>,
}
type FrameCallback = Closure<dyn FnMut(f64)>;
thread_local! {
    static APP:RefCell<App>=RefCell::new(App::default());
    static FRAME:RefCell<Option<FrameCallback>>=const{RefCell::new(None)};
    static RESOURCES:RefCell<Option<Resources>>=const{RefCell::new(None)};
}
fn schedule() {
    APP.with(|a| {
        let mut a = a.borrow_mut();
        if a.frame.is_none() && !a.suspended {
            FRAME.with(|f| {
                if let Some(c) = f.borrow().as_ref() {
                    a.frame = window()
                        .request_animation_frame(c.as_ref().unchecked_ref())
                        .ok();
                }
            });
        }
    });
}
fn scroll_update() {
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
}

fn tick(now: f64) {
    let more = APP.with(|a| {
        let mut a = a.borrow_mut();
        a.frame = None;
        if a.dirty_scroll {
            a.dirty_scroll = false;
            scroll_update();
        }
        let cursor = a.cursor.frame(now);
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
        a.cursor.clear_effects();
    });
    schedule();
}
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    mount()
}
#[wasm_bindgen]
pub fn mount() -> Result<(), JsValue> {
    if RESOURCES.with(|r| r.borrow().is_some()) {
        return Ok(());
    }
    match initialize() {
        Ok(resources) => {
            RESOURCES.with(|r| *r.borrow_mut() = Some(resources));
            attr(&root(), "data-rust-ready", "true");
            schedule();
            Ok(())
        }
        Err(error) => {
            unmount();
            Err(error)
        }
    }
}
#[wasm_bindgen]
pub fn unmount() {
    suspend();
    cancel(None);
    RESOURCES.with(|r| r.borrow_mut().take());
    FRAME.with(|f| f.borrow_mut().take());
    if let Some(f) = APP.with(|a| a.borrow().filters.clone()) {
        f.restore();
    }
    if let Some(d) = menu() {
        d.close();
    }
    APP.with(|a| *a.borrow_mut() = App::default());
    remove(&root(), "data-rust-ready");
    remove(&root(), "data-motion-tier");
    for s in [
        ".theme-switch",
        ".quick-trigger",
        ".chapter-rail",
        ".work-index-bar",
        ".lab-canvas",
    ] {
        if let Some(e) = query(s) {
            hidden(&e, true);
        }
    }
    if let Some(e) = query(".lab-fallback") {
        hidden(&e, false);
    }
}
fn suspend() {
    reset_cursor();
    APP.with(|a| {
        let mut a = a.borrow_mut();
        a.suspended = true;
        if let Some(id) = a.frame.take() {
            report(window().cancel_animation_frame(id), "cancel frame");
        }
        if let Some(l) = a.lab.as_mut() {
            l.last = 0.0;
        }
    });
}
fn initialize() -> Result<Resources, JsValue> {
    let mut resources = Resources::default();
    if let Some(t) = storage_get("portfolio-theme")
        .as_deref()
        .and_then(crate::model::Theme::parse)
    {
        attr(&root(), "data-theme", t.as_str());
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
        a.cursor = Cursor::new();
        a.dirty_scroll = true;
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
    if !reduced() {
        let mut seen = Vec::<Element>::new();
        let callback = Closure::<dyn FnMut(js_sys::Array, IntersectionObserver)>::new(
            move |entries: js_sys::Array, observer: IntersectionObserver| {
                for entry in entries
                    .iter()
                    .filter_map(|v| v.dyn_into::<IntersectionObserverEntry>().ok())
                {
                    let el = entry.target();
                    if !seen.contains(&el) {
                        seen.push(el.clone());
                        if entry.bounding_client_rect().top() < height() {
                            observer.unobserve(&el);
                            continue;
                        }
                    }
                    if !entry.is_intersecting() {
                        continue;
                    }
                    observer.unobserve(&el);
                    if reduced()
                        || low_motion()
                        || el.get_bounding_client_rect().top() <= 120.0
                        || doc()
                            .active_element()
                            .is_some_and(|a| el.contains(Some(&a)))
                    {
                        continue;
                    }
                    let mut children =
                        if el.get_attribute("data-reveal").as_deref() == Some("stagger") {
                            all_in(&el, "article,li")
                        } else {
                            vec![]
                        };
                    if children.is_empty() {
                        children.push(el);
                    }
                    for (i, child) in children.iter().take(8).enumerate() {
                        if !doc()
                            .active_element()
                            .is_some_and(|a| child.contains(Some(&a)))
                        {
                            animate(child, Effect::Reveal, i as f64 * 65.0);
                        }
                    }
                }
            },
        );
        let opts = IntersectionObserverInit::new();
        opts.set_threshold(&JsValue::from_f64(0.12));
        let observer =
            IntersectionObserver::new_with_options(callback.as_ref().unchecked_ref(), &opts)?;
        for el in all("[data-reveal]") {
            observer.observe(&el);
        }
        resources.intersection(observer, callback);
    }
    if let Some(hero) = query("[data-signal]") {
        let callback = Closure::<dyn FnMut(js_sys::Array, IntersectionObserver)>::new(
            move |entries: js_sys::Array, _: IntersectionObserver| {
                let visible = entries
                    .get(0)
                    .dyn_ref::<IntersectionObserverEntry>()
                    .is_some_and(|e| e.is_intersecting());
                APP.with(|a| a.borrow_mut().cursor.signal_visible(visible));
            },
        );
        let observer = IntersectionObserver::new(callback.as_ref().unchecked_ref())?;
        observer.observe(&hero);
        resources.intersection(observer, callback);
    }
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
        resources.intersection(o, c);
        let resize = Closure::<dyn FnMut(js_sys::Array, ResizeObserver)>::new(move |_, _| {
            change_lab(Lab::resize)
        });
        let ro = ResizeObserver::new(resize.as_ref().unchecked_ref())?;
        ro.observe(&box_el);
        resources.resize(ro, resize);
        resources.on(box_el.as_ref(), "signal-change", |_| {
            change_lab(|l| l.dirty = true)
        })?;
        let callback = Closure::<dyn FnMut(js_sys::Array, MutationObserver)>::new(move |_, _| {
            change_lab(|l| {
                l.dirty = true;
                l.last = 0.0;
            });
        });
        let observer = MutationObserver::new(callback.as_ref().unchecked_ref())?;
        let opts = MutationObserverInit::new();
        opts.set_attributes(true);
        let names = js_sys::Array::new();
        for name in ["data-motion-tier", "data-theme", "data-ambient-paused"] {
            names.push(&name.into());
        }
        opts.set_attribute_filter(&names.into());
        observer.observe_with_options(root().as_ref(), &opts)?;
        resources.mutation(observer, callback);
    }
    resources.on(doc().as_ref(), "click", move |e| {
        let Some(el) = target(&e) else { return };
        if closest(&el, ".theme-switch").is_some() {
            let next = theme().toggle().as_str();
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
                report(d.show_modal(), "open menu");
            }
        } else if closest(&el, ".quick-top button").is_some()
            || el.class_list().contains("quick-dialog")
        {
            if let Some(d) = menu() {
                d.close();
            }
        } else if let Some(b) = closest(&el, ".index-filters button")
            && let Some(f) = APP.with(|a| a.borrow().filters.clone())
        {
            f.apply(&b);
        }
    })?;
    if let Some(d) = menu() {
        resources.on(d.as_ref(), "close", |_| {
            if let Some(t) = query(".quick-trigger") {
                focus(&t);
            }
        })?;
    }
    resources.on(doc().as_ref(), "keydown", |e| {
        if let Some(k) = e.dyn_ref::<KeyboardEvent>() {
            if (k.ctrl_key() || k.meta_key()) && k.key().eq_ignore_ascii_case("k") {
                e.prevent_default();
                toggle_menu();
            } else if k.key() == "Escape"
                && target(&e).is_some_and(|el| closest(&el, ".work-layout").is_some())
            {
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
        resources.on(row.as_ref(), "pointerenter", move |e| {
            if e.dyn_ref::<PointerEvent>()
                .is_some_and(|p| p.pointer_type() == "mouse")
            {
                preview(&r);
            }
        })?;
        let r = row.clone();
        resources.on(row.as_ref(), "focusin", move |_| preview(&r))?;
    }
    if let Some(list) = query(".project-list") {
        resources.on(list.as_ref(), "pointerleave", |_| {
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
        resources.on(list.as_ref(), "focusout", |e| {
            let previous = target(&e).and_then(|el| closest(&el, ".index-item"));
            let next = e
                .dyn_ref::<web_sys::FocusEvent>()
                .and_then(|f| f.related_target())
                .and_then(|t| t.dyn_into::<Element>().ok())
                .and_then(|el| closest(&el, ".index-item"));
            if previous.is_some() && previous != next {
                APP.with(|a| {
                    if let Some(f) = &a.borrow().filters {
                        f.reset_preview();
                    }
                });
            }
        })?;
    }
    resources.on(doc().as_ref(), "pointermove", |e| {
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
    resources.on(root().as_ref(), "pointerleave", |_| reset_cursor())?;
    for event in ["blur", "resize"] {
        resources.on(window().as_ref(), event, |_| reset_cursor())?;
    }
    resources.on(window().as_ref(), "scroll", |_| on_scroll())?;
    resources.on(window().as_ref(), "resize", |_| on_scroll())?;
    resources.on(window().as_ref(), "pagehide", |_| suspend())?;
    resources.on(window().as_ref(), "pageshow", |_| {
        APP.with(|a| a.borrow_mut().suspended = false);
        on_scroll();
        change_lab(|l| {
            l.dirty = true;
            l.last = 0.0;
        });
    })?;
    resources.on(doc().as_ref(), "visibilitychange", |_| {
        reset_cursor();
        change_lab(|l| {
            l.last = 0.0;
            l.dirty = true;
        });
    })?;
    if let Some(hero) = query("[data-signal]") {
        resources.on(hero.as_ref(), "pointerleave", |_| {
            change_lab(|l| {
                l.tx = 0.0;
                l.ty = 0.0;
            })
        })?;
        resources.on(hero.as_ref(), "pointerup", |e| {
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
            resources.on(m.as_ref(), "change", move |_| {
                if pref == "(prefers-reduced-motion: reduce)" {
                    cancel(None);
                }
                reset_cursor();
                sync_theme();
                change_lab(|l| {
                    l.dirty = true;
                    l.last = 0.0;
                });
            })?;
        }
    }
    Ok(resources)
}
