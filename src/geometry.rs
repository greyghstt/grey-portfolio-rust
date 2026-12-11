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
impl Projection {
    pub fn project(self, [x, y, z]: Point) -> Point {
        let (sx, cx) = self.rx.sin_cos();
        let (sy, cy) = self.ry.sin_cos();
        let (x, z) = (x * cy - z * sy, x * sy + z * cy);
        let (y, depth) = (y * cx - z * sx, y * sx + z * cx);
        let mobile = self.width < 650.0;
        let f = 3.5 / (3.5 + depth);
        let s = (self.width * 0.64).min(self.height) * if mobile { 0.43 } else { 0.59 };
        [
            self.width * if mobile { 0.7 } else { 0.73 } + x * s * f,
            self.height * if mobile { 0.35 } else { 0.49 } + y * s * f + self.scroll * 55.0,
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
