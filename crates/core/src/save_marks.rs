//! What the player has and has done, noted at each save so hibernation can
//! tell whether anything since is worth a flash write.
//!
//! Only things the player would miss count: purchases, plants they placed,
//! scores and the like. Stats, the clock, scans, wear and used-up supplies
//! change all the time and don't. A supply used since the save comes back
//! if the change is lost, so counts only matter when they go up.

use crate::{
    assets::accessories::ACCESSORY_COUNT,
    context::{
        GameContext, FOOD_ITEM_COUNT, FRIENDS_MAX, PET_NAME_MAX, POT_SIZE_COUNT, SEED_KIND_COUNT,
        TOOL_COUNT, TOY_VARIANT_COUNT,
    },
    plant_system::Plant,
    social_msg::PetId,
};

const SCORE_COUNT: usize = 12;

#[derive(Clone)]
pub struct SaveMarks {
    food: [u8; FOOD_ITEM_COUNT],
    pots: [u8; POT_SIZE_COUNT],
    seeds: [u8; SEED_KIND_COUNT],
    fertilizer: u8,
    medicine: u8,
    tools: [bool; TOOL_COUNT],
    telescope: bool,
    crystal_ball: bool,
    /// By variant: 0 when not owned, else durability + 1.
    toys: [u16; TOY_VARIANT_COUNT],
    /// By id: 0 when not owned, else condition + 1.
    accessories: [u16; ACCESSORY_COUNT],
    scores: [u32; SCORE_COUNT],
    friends: heapless::Vec<PetId, FRIENDS_MAX>,
    pet_name: heapless::String<PET_NAME_MAX>,
    vaccine_until_day: u32,
    plants: u32,
    sudokat: u32,
}

impl SaveMarks {
    pub fn capture(ctx: &GameContext) -> Self {
        let mut toys = [0; TOY_VARIANT_COUNT];
        for t in &ctx.toys {
            toys[t.variant as usize] = t.durability as u16 + 1;
        }
        let mut accessories = [0; ACCESSORY_COUNT];
        for a in &ctx.accessories {
            accessories[a.id as usize] = a.condition.saturating_add(1);
        }
        Self {
            food: ctx.food_stock,
            pots: ctx.pots,
            seeds: ctx.seeds,
            fertilizer: ctx.fertilizer,
            medicine: ctx.medicine,
            tools: ctx.tools,
            telescope: ctx.telescope,
            crystal_ball: ctx.crystal_ball,
            toys,
            accessories,
            scores: [
                ctx.zoomies_high_score as u32,
                ctx.maze_best_time as u32,
                ctx.snake_high_score as u32,
                ctx.memory_best_score as u32,
                ctx.meowltiply_high_score as u32,
                ctx.cattree_high_score,
                ctx.balancing_high_score,
                ctx.breakout_high_score,
                ctx.pestcontrol_high_score,
                ctx.meowteor_high_score,
                ctx.herding_best_level,
                ctx.treattoss_high_score,
            ],
            friends: ctx.friends.iter().map(|f| f.id).collect(),
            pet_name: ctx.pet_name.clone(),
            vaccine_until_day: ctx.vaccine_until_day,
            // Summed, so the order plants are listed in doesn't matter.
            plants: ctx.plants.iter().fold(0, |sum, p| sum.wrapping_add(plant_hash(p))),
            sudokat: fnv1a(fnv1a(FNV_START, &ctx.sudokat_givens), &ctx.sudokat_entries),
        }
    }

    /// True if `now` holds something the player would miss if the game went
    /// back to `self`.
    pub fn worth_saving(&self, now: &Self) -> bool {
        any_up(&self.food, &now.food)
            || any_up(&self.pots, &now.pots)
            || any_up(&self.seeds, &now.seeds)
            || now.fertilizer > self.fertilizer
            || now.medicine > self.medicine
            || any_up(&self.tools, &now.tools)
            || now.telescope && !self.telescope
            || now.crystal_ball && !self.crystal_ball
            || any_up(&self.toys, &now.toys)
            || any_up(&self.accessories, &now.accessories)
            // Any change: the maze's best time goes down.
            || now.scores != self.scores
            || now.friends.iter().any(|id| !self.friends.contains(id))
            || now.pet_name != self.pet_name
            || now.vaccine_until_day != self.vaccine_until_day
            || now.plants != self.plants
            || now.sudokat != self.sudokat
    }
}

fn any_up<T: PartialOrd>(before: &[T], now: &[T]) -> bool {
    before.iter().zip(now).any(|(b, n)| n > b)
}

/// The parts of a plant the player decides. Growth, water and fertilizer
/// are left out.
fn plant_hash(p: &Plant) -> u32 {
    let mut h = fnv1a(FNV_START, &p.id.to_le_bytes());
    h = fnv1a(h, &p.x.to_le_bytes());
    fnv1a(
        h,
        &[
            p.seed.map_or(0xFF, |s| s as u8),
            p.pot as u8,
            p.scene as u8,
            p.layer as u8,
            p.mirror as u8,
        ],
    )
}

const FNV_START: u32 = 0x811C_9DC5;

fn fnv1a(mut h: u32, bytes: &[u8]) -> u32 {
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x0100_0193);
    }
    h
}
