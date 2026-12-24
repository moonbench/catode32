//! Real-world randomness, all through the cat's life.
//!
//! Adoption already draws a seed from physical noise. After that the cat's
//! everyday choices ran on `ctx.rng`, a xorshift32 seeded once per boot,
//! and at boot the hardware RNG is only pseudo-random (no RF or ADC noise
//! source is running yet). Here the real world is stirred back in, at
//! moments that are part of the cat's life:
//!
//! - **Birth:** the adoption seed itself.
//! - **Boot:** ADC noise, read the same way as adoption seeds.
//! - **A radio scan:** hardware RNG words drawn while RF fed it, and the
//!   signal strengths of everything heard. The room's radio weather becomes
//!   part of what the cat does next.
//! - **A wake press:** the microsecond the player's touch landed.
//! - **An insight:** a new best hash the cat found ([`super::mind`]), and
//!   the nonce that made it.
//!
//! Everything folds into the saved pool with [`absorb`], which never loses
//! entropy it already holds, and the pool reseeds `ctx.rng`. Observably it
//! makes no difference which RNG drives the cat; the point is that its
//! choices are never fully decided by its past.
//!
//! Only firmware and the desktop game loop stir. The balance simulator never
//! reaches a stir point, so its runs stay reproducible.

use crate::context::GameContext;
use crate::pet_seed::absorb;

/// What last stirred the pool (debug page only).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    None,
    Birth,
    Boot,
    Scan,
    Survey,
    Wake,
    Insight,
}

impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Source::None => "-",
            Source::Birth => "birth",
            Source::Boot => "boot",
            Source::Scan => "wifi scan",
            Source::Survey => "ble survey",
            Source::Wake => "wake",
            Source::Insight => "insight",
        }
    }
}

/// Fold `words` into the pool, then reseed `ctx.rng` from it. The old
/// `ctx.rng` goes into the pool first, so nothing it held is lost.
pub fn stir(ctx: &mut GameContext, source: Source, words: &[u32]) {
    let mut pool = ctx.spirit.pool;
    absorb(&mut pool, u64::from(ctx.rng));
    for &w in words {
        absorb(&mut pool, u64::from(w));
    }
    ctx.spirit.pool = pool;
    ctx.rng = fold(pool);
    ctx.spirit.stirs = ctx.spirit.stirs.wrapping_add(1);
    ctx.spirit.last_stir = source;
}

/// A nonzero 32-bit seed from the pool.
fn fold(pool: u64) -> u32 {
    ((pool ^ (pool >> 32)) as u32).max(1)
}

/// Stir in a few fresh hardware RNG words, plus the `extra` words that came
/// with the event. Call while (or just after) RF or ADC noise fed the RNG.
pub fn stir_hw(ctx: &mut GameContext, source: Source, extra: impl IntoIterator<Item = u32>) {
    let mut words: heapless::Vec<u32, 40> = heapless::Vec::new();
    for _ in 0..4 {
        let _ = words.push(ctx.hw_rng.random());
    }
    for w in extra {
        if words.push(w).is_err() {
            break;
        }
    }
    stir(ctx, source, &words);
}
