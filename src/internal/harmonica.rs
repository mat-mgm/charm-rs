//! Minimal spring physics solver. Port of the `harmonica` package functions
//! used by `progress.rs`.
//!
//! Implements an analytical (closed-form) solution for a damped harmonic
//! oscillator so the integration is unconditionally stable regardless of
//! step size or spring stiffness.

use std::f64::consts::PI;

/// Damped harmonic spring.
///
/// Create with [`Spring::new`], then call [`Spring::update`] once per frame
/// to advance position and velocity toward a target.
#[derive(Debug, Clone, Copy)]
pub struct Spring {
    /// Angular frequency: 2π * frequency_hz.
    w: f64,
    /// Damping ratio (1.0 = critically damped, <1.0 = underdamped).
    z: f64,
    /// Time step = 1.0 / fps.
    dt: f64,
}

impl Spring {
    /// Create a spring.
    ///
    /// * `fps` — frames per second (e.g. 60.0).
    /// * `frequency` — natural frequency in Hz (e.g. 18.0).
    /// * `damping` — damping ratio (e.g. 1.0 for critically damped).
    pub fn new(fps: f64, frequency: f64, damping: f64) -> Self {
        Self {
            w: 2.0 * PI * frequency,
            z: damping,
            dt: 1.0 / fps,
        }
    }

    /// Advance the spring one step toward `target`.
    ///
    /// Returns `(new_pos, new_vel)`. Uses the analytical solution so the
    /// result is exact and stable for any step size.
    pub fn update(&self, pos: f64, vel: f64, target: f64) -> (f64, f64) {
        let w = self.w;
        let z = self.z;
        let dt = self.dt;

        // Shift to origin-centered coordinates.
        let x0 = pos - target;
        let v0 = vel;

        if (z - 1.0).abs() < 1e-10 {
            // Critically damped: z == 1
            // x(t) = (A + B*t) * exp(-w*t)
            // v(t) = (B - w*(A + B*t)) * exp(-w*t)
            let a = x0;
            let b = v0 + w * x0;
            let e = (-w * dt).exp();
            let new_x = (a + b * dt) * e;
            let new_v = (b - w * (a + b * dt)) * e;
            (target + new_x, new_v)
        } else if z < 1.0 {
            // Underdamped
            let wd = w * (1.0 - z * z).sqrt();
            let e = (-z * w * dt).exp();
            let cos = (wd * dt).cos();
            let sin = (wd * dt).sin();
            let a = x0;
            let b = (v0 + z * w * x0) / wd;
            let new_x = e * (a * cos + b * sin);
            let new_v = e * ((v0 + z * w * x0) * cos - wd * x0 * sin) - z * w * new_x;
            (target + new_x, new_v)
        } else {
            // Overdamped: z > 1
            let alpha = (z * z - 1.0).sqrt();
            let r1 = w * (-z + alpha);
            let r2 = w * (-z - alpha);
            let denom = r1 - r2;
            let a = (v0 - r2 * x0) / denom;
            let b = (r1 * x0 - v0) / denom;
            let new_x = a * (r1 * dt).exp() + b * (r2 * dt).exp();
            let new_v = a * r1 * (r1 * dt).exp() + b * r2 * (r2 * dt).exp();
            (target + new_x, new_v)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn critically_damped_reaches_target() {
        let s = Spring::new(60.0, 18.0, 1.0);
        let mut pos = 0.0_f64;
        let mut vel = 0.0_f64;
        for _ in 0..120 {
            (pos, vel) = s.update(pos, vel, 1.0);
        }
        assert!((pos - 1.0).abs() < 0.001, "pos={pos}");
        assert!(vel.abs() < 0.1, "vel={vel}");
    }

    #[test]
    fn underdamped_oscillates_then_settles() {
        let s = Spring::new(60.0, 5.0, 0.5);
        let mut pos = 0.0_f64;
        let mut vel = 0.0_f64;
        for _ in 0..300 {
            (pos, vel) = s.update(pos, vel, 1.0);
        }
        assert!((pos - 1.0).abs() < 0.01, "pos={pos}");
    }

    #[test]
    fn no_change_at_equilibrium() {
        let s = Spring::new(60.0, 18.0, 1.0);
        let (np, nv) = s.update(1.0, 0.0, 1.0);
        assert!((np - 1.0).abs() < 1e-9);
        assert!(nv.abs() < 1e-9);
    }
}
