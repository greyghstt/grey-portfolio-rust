use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Orbit,
    Wave,
    Mesh,
}
impl Mode {
    pub fn for_cycle(cycle: u64) -> Self {
        [Self::Orbit, Self::Wave, Self::Mesh][(cycle % 3) as usize]
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Orbit => "orbit",
            Self::Wave => "wave",
            Self::Mesh => "mesh",
        }
    }
}
pub type Point = [f64; 3];
pub fn shape(mode: Mode, u: f64, v: f64, t: f64) -> Point {
    match mode {
        Mode::Orbit => {
            let (a, b) = (TAU * u, TAU * v);
            let r = 0.29 + 0.045 * (a * 5.0 + t * 1.5).sin();
            [
                (0.73 + r * b.cos()) * a.cos(),
                r * b.sin(),
                (0.73 + r * b.cos()) * a.sin(),
            ]
        }
        Mode::Wave => {
            let (x, z) = ((u - 0.5) * 2.1, (v - 0.5) * 1.7);
            [
                x,
                0.23 * (x * 5.0 + t * 1.6).sin() + 0.12 * (z * 5.0 - t * 0.9).cos(),
                z,
            ]
        }
        Mode::Mesh => {
            let (a, b) = (TAU * u, PI * v);
            let r = 0.9 + 0.075 * (a * 6.0 + t).sin() * (b * 5.0).sin();
            [r * b.sin() * a.cos(), r * b.cos(), r * b.sin() * a.sin()]
        }
    }
}
#[derive(Clone, Copy)]
pub struct Projection {
    pub width: f64,
    pub height: f64,
    pub rx: f64,
    pub ry: f64,
    pub scroll: f64,
}
/// Frame-invariant projection terms, calculated once instead of per vertex.
#[derive(Clone, Copy)]
pub struct Projector {
    sx: f64,
    cx: f64,
    sy: f64,
    cy: f64,
    center_x: f64,
    center_y: f64,
    scale: f64,
    scroll: f64,
}
impl Projection {
    pub fn prepare(self) -> Projector {
        let (sx, cx) = self.rx.sin_cos();
        let (sy, cy) = self.ry.sin_cos();
        let mobile = self.width < 650.0;
        Projector {
            sx,
            cx,
            sy,
            cy,
            center_x: self.width * if mobile { 0.7 } else { 0.73 },
            center_y: self.height * if mobile { 0.35 } else { 0.49 },
            scale: (self.width * 0.64).min(self.height) * if mobile { 0.43 } else { 0.59 },
            scroll: self.scroll * 55.0,
        }
    }
    pub fn project(self, point: Point) -> Point {
        self.prepare().project(point)
    }
}
impl Projector {
    pub fn project(self, [x, y, z]: Point) -> Point {
        let (x, z) = (x * self.cy - z * self.sy, x * self.sy + z * self.cy);
        let (y, depth) = (y * self.cx - z * self.sx, y * self.sx + z * self.cx);
        let f = 3.5 / (3.5 + depth);
        [
            self.center_x + x * self.scale * f,
            self.center_y + y * self.scale * f + self.scroll,
            depth,
        ]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cycle_and_orbit() {
        assert_eq!(Mode::for_cycle(3), Mode::Orbit);
        assert!((shape(Mode::Orbit, 0.0, 0.0, 0.0)[0] - 1.02).abs() < 1e-12);
    }
    #[test]
    fn finite_geometry() {
        for i in 0..3 {
            for u in 0..=20 {
                for v in 0..=20 {
                    let p = shape(Mode::for_cycle(i), u as f64 / 20.0, v as f64 / 20.0, 2.0);
                    assert!(p.into_iter().all(f64::is_finite));
                }
            }
        }
    }
    #[test]
    fn prepared_projection_matches_reference() {
        for width in [320.0, 650.0, 1440.0] {
            let p = Projection {
                width,
                height: 700.0,
                rx: -0.62,
                ry: 0.35,
                scroll: 0.4,
            };
            for mode in [Mode::Orbit, Mode::Wave, Mode::Mesh] {
                for u in 0..20 {
                    for v in 0..20 {
                        let [x, y, z] = shape(mode, u as f64 / 20.0, v as f64 / 20.0, 1.0);
                        let (sx, cx) = p.rx.sin_cos();
                        let (sy, cy) = p.ry.sin_cos();
                        let (x, z) = (x * cy - z * sy, x * sy + z * cy);
                        let (y, depth) = (y * cx - z * sx, y * sx + z * cx);
                        let mobile = width < 650.0;
                        let f = 3.5 / (3.5 + depth);
                        let scale = (width * 0.64).min(p.height) * if mobile { 0.43 } else { 0.59 };
                        let expected = [
                            width * if mobile { 0.7 } else { 0.73 } + x * scale * f,
                            p.height * if mobile { 0.35 } else { 0.49 }
                                + y * scale * f
                                + p.scroll * 55.0,
                            depth,
                        ];
                        let point = shape(mode, u as f64 / 20.0, v as f64 / 20.0, 1.0);
                        assert_eq!(p.prepare().project(point), expected);
                    }
                }
            }
        }
    }
    #[test]
    fn projection_origin() {
        let p = Projection {
            width: 1000.0,
            height: 500.0,
            rx: 0.0,
            ry: 0.0,
            scroll: 0.0,
        };
        assert_eq!(p.project([0.0; 3]), [730.0, 245.0, 0.0]);
    }
}
