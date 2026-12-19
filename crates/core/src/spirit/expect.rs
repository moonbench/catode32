//! Expectations: what the cat has come to expect of one quantity, and how
//! surprised it is when the world differs.
//!
//! A running mean and variance (exponentially weighted), so recent life
//! counts most. Surprise is how many standard deviations a new value lies
//! from the mean, signed: positive is "more than usual". The cat then
//! learns from it, so the same surprise twice is a smaller one the second
//! time.

#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

/// Largest surprise reported, either way.
pub const MAX_SURPRISE: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Expectation {
    pub mean: f32,
    pub var: f32,
    /// Smallest spread the cat believes in, in the units of the values.
    /// Without it a few identical values would make the next tiny
    /// difference look enormous. Not saved: it belongs to what is measured.
    pub floor: f32,
}

impl Expectation {
    pub const fn new(mean: f32, sd: f32, floor: f32) -> Self {
        Self { mean, var: sd * sd, floor }
    }

    pub fn sd(&self) -> f32 {
        self.var.max(0.0).sqrt().max(self.floor)
    }

    /// How surprising `x` is, in standard deviations, signed.
    pub fn surprise(&self, x: f32) -> f32 {
        ((x - self.mean) / self.sd()).clamp(-MAX_SURPRISE, MAX_SURPRISE)
    }

    /// Learn from `x` at rate `alpha` (0..1).
    pub fn learn(&mut self, x: f32, alpha: f32) {
        if !x.is_finite() {
            return;
        }
        let a = alpha.clamp(0.0, 1.0);
        let d = x - self.mean;
        self.mean += a * d;
        self.var = (1.0 - a) * (self.var + a * d * d);
    }

    /// [`surprise`](Self::surprise), then [`learn`](Self::learn).
    pub fn observe(&mut self, x: f32, alpha: f32) -> f32 {
        let s = self.surprise(x);
        self.learn(x, alpha);
        s
    }
}
