//! The litterbox in the bathroom. The cat uses it every day or two (game
//! days, see `behaviors::litterbox`), and only the player empties it. Left
//! too long it smells: first it's unpleasant to be in the bathroom, and
//! once it's full the smell gets everywhere and can make the cat ill (the
//! rates are in `needs`).

use crate::context::GameContext;
use crate::rand::rand_range_u32;

/// Uses it can take before it smells, and before it's full.
pub const SMELLY_USES: u8 = 8;
pub const FULL_USES: u8 = 16;
/// Uses at which it gets to each stage past clean. Stages 1 to 3 have that
/// many stink lines: the first two are only a reminder.
const STAGE_USES: [u8; 4] = [1, 5, SMELLY_USES, FULL_USES];
/// The stage where it smells, and the last, where it's full.
pub const SMELLY_STAGE: u8 = 3;
pub const FULL_STAGE: u8 = 4;
/// Game hours from one use to the next.
const HOURS_BETWEEN: (u32, u32) = (24, 48);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Litterbox {
    /// Uses since it was last emptied, up to `FULL_USES`.
    pub uses: u8,
    /// `game_hour` when the cat next needs it (0: not worked out yet).
    pub due_at: u32,
}

impl Litterbox {
    pub fn smelly(&self) -> bool {
        self.uses >= SMELLY_USES
    }

    pub fn full(&self) -> bool {
        self.uses >= FULL_USES
    }

    /// How used it looks, from 0 (clean) to `FULL_STAGE`.
    pub fn stage(&self) -> u8 {
        STAGE_USES.iter().filter(|&&uses| self.uses >= uses).count() as u8
    }

    pub fn empty(&mut self) {
        self.uses = 0;
    }
}

/// Hours since the start of the pet's day 0.
fn game_hour(ctx: &GameContext) -> u32 {
    ctx.day_number.saturating_mul(24).saturating_add(ctx.time_hours as u32)
}

fn schedule(ctx: &mut GameContext) {
    let wait = rand_range_u32(&mut ctx.rng, HOURS_BETWEEN.0, HOURS_BETWEEN.1);
    ctx.litterbox.due_at = game_hour(ctx).saturating_add(wait);
}

/// Whether the cat needs the litterbox now. Never away from home, where it
/// waits: on vacation and on playdates (a guest shows the host's clock).
pub fn is_due(ctx: &mut GameContext) -> bool {
    if ctx.on_vacation || ctx.visit.is_some() {
        return false;
    }
    let now = game_hour(ctx);
    let due = ctx.litterbox.due_at;
    // Not worked out yet (a new cat, or an older save), or further off than
    // it can be (the clock was set back).
    if due == 0 || due > now.saturating_add(HOURS_BETWEEN.1) {
        schedule(ctx);
        return false;
    }
    now >= due
}

/// The cat used it.
pub fn record_use(ctx: &mut GameContext) {
    ctx.litterbox.uses = (ctx.litterbox.uses + 1).min(FULL_USES);
    schedule(ctx);
    log!(Cat, "litterbox used: {}/{}", ctx.litterbox.uses, FULL_USES);
}
