use super::dom::*;
use crate::geometry::{Mode, Projection, shape};
use std::f64::consts::TAU;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, Element, HtmlCanvasElement};
pub(super) struct Lab {
    pub(super) canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    pub(super) box_el: Element,
    w: f64,
    h: f64,
    t: f64,
    pub(super) last: f64,
    drawn: f64,
    interval: f64,
    slow: u8,
    pub(super) visible: bool,
    pub(super) dirty: bool,
    coarse: bool,
    light: bool,
    moving: bool,
    px: f64,
    py: f64,
    pub(super) tx: f64,
    pub(super) ty: f64,
    pub(super) pulse: f64,
    scroll: f64,
    old: Mode,
    current: Mode,
    blend: f64,
}
impl Lab {
    pub(super) fn new() -> Option<Self> {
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
    pub(super) fn resize(&mut self) {
        let r = self.box_el.get_bounding_client_rect();
        self.w = r.width().max(1.0);
        self.h = r.height().max(1.0);
        let d = window()
            .device_pixel_ratio()
            .min(1.5)
            .min((2_200_000.0 / (self.w * self.h)).sqrt());
        self.canvas.set_width((self.w * d).round() as u32);
        self.canvas.set_height((self.h * d).round() as u32);
        report(
            self.ctx.set_transform(d, 0.0, 0.0, d, 0.0, 0.0),
            "canvas transform",
        );
        self.dirty = true;
    }
    pub(super) fn active(&self) -> bool {
        self.visible && !doc().hidden() && !paused() && !reduced() && !low_motion()
    }
    pub(super) fn draw(&mut self, now: f64) -> bool {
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
        }
        .prepare();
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
            report(
                ctx.arc(x, y, if z < 0.0 { 2.0 } else { 1.2 }, 0.0, TAU),
                "canvas point",
            );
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
