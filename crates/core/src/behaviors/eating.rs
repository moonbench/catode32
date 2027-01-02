use embedded_graphics::prelude::Point;

use crate::{
    assets::{
        character::PoseId,
        items::{
            CHEW_STICKS, FOOD_BOWL, FOOD_BOWL_ALT, FOOD_BOWL_KIBBLE, MOUSE_TOY, SNACK_PUREE,
            TREAT_PILE,
        },
    },
    behavior::{Behavior, BehaviorId, BehaviorState, EatingSource, NextBehavior},
    behaviors::common,
    context::{FoodItem, GameContext, MealEntry, StatId},
    entities::character::Character,
    rand,
    render::{Renderer, Sprite, SpriteOpts},
};

const FOOD_OFFSET_X: i32 = 34;
const REJECTION_LOOK_DURATION: f32 = 4.5;
const LOWER_DURATION: f32 = 1.0;
/// Chance it looks up at the food coming down, and until how far down.
const LOOK_UP_CHANCE: f32 = 0.5;
const LOOK_UP_UNTIL: f32 = 0.6;
const PAUSE_DURATION: f32 = 1.5;
/// Chance a finished meal queues a post-meal groom (see self_grooming).
const POST_MEAL_GROOM_CHANCE: f32 = 0.5;
/// Learned liking (`spirit::habits`) at which a food delights like a
/// genome favourite.
const LEARNED_FAVOURITE: f32 = 0.5;

const REJECTION_POSES: &[PoseId] = &[
    PoseId::StandingSideNeutralLookingDown,
    PoseId::SittingSideLookingDown,
    PoseId::LayingSideNeutral2,
    PoseId::LayingSideBored,
    PoseId::SittingSillySideNeutral,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Lowering,
    PreEating,
    Eating,
    PostEating,
    Rejecting,
}

pub struct EatingBehavior {
    source: EatingSource,
    food: Food,
    phase: Phase,
    phase_timer: f32,
    food_y_progress: f32,
    food_frame: f32,
    pose_id: PoseId,
    /// Pose held while eating: lapping for liquids, chomping otherwise.
    eat_pose: PoseId,
    rejecting: bool,
}

impl EatingBehavior {
    pub fn new(source: EatingSource) -> Self {
        Self {
            source,
            food: food(source),
            phase: Phase::Lowering,
            phase_timer: 0.0,
            food_y_progress: 0.0,
            food_frame: 0.0,
            pose_id: PoseId::StandingSideHappy,
            eat_pose: eat_pose(source),
            rejecting: false,
        }
    }

    /// Linear ramp from 0% at `start` to 100% at fullness=100. Midpoint of the
    /// ramp is offset by appeal: 76 + appeal*8 for meals, 86 + appeal*8 for
    /// snacks, so meals are refused more readily than treats at the same
    /// fullness level.
    fn rejection_chance(fullness: f32, appeal: f32, is_snack: bool) -> f32 {
        let base = if is_snack { 86.0 } else { 76.0 };
        let midpoint = base + appeal * 8.0;
        let start = 2.0 * midpoint - 100.0;
        if fullness <= start {
            0.0
        } else {
            ((fullness - start) / (100.0 - start)).min(1.0)
        }
    }
}

impl Behavior for EatingBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Eating
    }
    fn progress(&self) -> f32 {
        let n = self.food.sprite.frames.len().max(1) as f32;
        (self.food_frame / n).clamp(0.0, 1.0)
    }
    fn pose(&self) -> PoseId {
        self.pose_id
    }

    fn enter(&mut self, ctx: &mut GameContext, character: &mut Character) {
        self.phase = Phase::Lowering;
        self.phase_timer = 0.0;
        self.food_y_progress = 0.0;
        self.food_frame = 0.0;

        let chance = Self::rejection_chance(ctx.fullness, self.food.appeal, self.food.is_snack);
        self.rejecting = rand::rand_f32(&mut ctx.rng) < chance;
        if self.rejecting {
            log!(Cat, "turns its nose up at it (fullness {:.0})", ctx.fullness);
        }

        self.pose_id = if rand::rand_bool(&mut ctx.rng, LOOK_UP_CHANCE) {
            PoseId::StandingSideUpAhead
        } else {
            PoseId::StandingSideHappy
        };

        // Don't serve the meal on top of the scene's water bowl: if the food
        // would land on it, turn around so it lands on the other side.
        if let Some(bowl_x) = ctx.water_bowl_fg_x() {
            let dir = if character.mirror_h { 1 } else { -1 };
            let food_x = character.pos.x + dir * FOOD_OFFSET_X;
            let clearance = (self.food.sprite.width + FOOD_BOWL.width) as i32 / 2;
            if (food_x - bowl_x).abs() < clearance {
                character.mirror_h = !character.mirror_h;
            }
        }
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) -> BehaviorState {
        self.phase_timer += dt;
        match self.phase {
            Phase::Lowering => {
                self.food_y_progress = (self.phase_timer / LOWER_DURATION).min(1.0);
                if self.food_y_progress >= LOOK_UP_UNTIL {
                    self.pose_id = PoseId::StandingSideHappy;
                }
                if self.phase_timer >= LOWER_DURATION {
                    self.phase_timer = 0.0;
                    if self.rejecting {
                        self.phase = Phase::Rejecting;
                        self.pose_id = common::pick_pose(&mut ctx.rng, REJECTION_POSES);
                    } else {
                        self.phase = Phase::PreEating;
                        self.pose_id = common::vary_down(&mut ctx.rng, PoseId::LeaningForwardSideNeutral);
                    }
                }
            }
            Phase::PreEating => {
                if self.phase_timer >= PAUSE_DURATION {
                    self.phase = Phase::Eating;
                    self.phase_timer = 0.0;
                    self.pose_id = self.eat_pose;
                }
            }
            Phase::Eating => {
                let n = self.food.sprite.frames.len() as f32;
                self.food_frame += dt * self.food.eating_speed;
                if self.food_frame >= n {
                    self.food_frame = n;
                    self.phase = Phase::PostEating;
                    self.phase_timer = 0.0;
                    self.pose_id = common::vary_down(&mut ctx.rng, PoseId::LeaningForwardSideNeutral);
                }
            }
            Phase::Rejecting => {
                if self.phase_timer >= REJECTION_LOOK_DURATION {
                    return BehaviorState::Completed;
                }
            }
            Phase::PostEating => {
                if self.phase_timer >= PAUSE_DURATION {
                    // Kitchen-location burst.
                    if !self.rejecting
                        && matches!(ctx.last_main_scene, crate::scene::SceneId::Kitchen)
                    {
                        // A genome favourite, or one it has come to love.
                        let is_fav = if let EatingSource::Item(item) = self.source {
                            ctx.fav_meal == Some(item)
                                || ctx.fav_snack == Some(item)
                                || crate::spirit::habits::food_liking(ctx, item) >= LEARNED_FAVOURITE
                        } else {
                            false
                        };
                        let count = if is_fav { 8 } else { 5 };
                        character.play_bursts(&mut ctx.rng, count);
                    }
                    return BehaviorState::Completed;
                }
            }
        }
        BehaviorState::Running
    }

    fn next(&self, _ctx: &GameContext) -> Option<NextBehavior> {
        if self.rejecting {
            Some(NextBehavior::Meandering)
        } else {
            None
        }
    }

    fn exit(&mut self, ctx: &mut GameContext, completed: bool) {
        if completed && !self.rejecting {
            ctx.milestone_fed = true;
        }
    }

    fn subject(&self) -> Option<crate::spirit::habits::Subject> {
        match self.source {
            EatingSource::Item(item) => Some(crate::spirit::habits::Subject::Food(item)),
            _ => None,
        }
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        if self.rejecting {
            return;
        }

        // Cats often wash up after a meal: sometimes groom within 1-5 behaviors.
        if rand::rand_bool(&mut ctx.rng, POST_MEAL_GROOM_CHANCE) {
            ctx.post_meal_groom_in = Some(rand::rand_range_u32(&mut ctx.rng, 1, 5) as u8);
        }

        let mut bonus = common::Bonus::new(self.food.stats);

        // Variety penalty: scale all non-exempt stats by the repeat multiplier.
        let entry = source_to_meal_entry(self.source);
        let repeat_count = ctx
            .recent_meals
            .iter()
            .filter(|m| **m == entry)
            .count() as f32;
        if repeat_count > 0.0 {
            let multiplier = (1.0 - repeat_count * 0.18 * (1.0 - self.food.appeal)).max(0.25);
            for (stat, val) in bonus.iter_mut() {
                if !matches!(stat, StatId::Fullness | StatId::Energy) {
                    *val *= multiplier;
                }
            }
        }

        // Meals (not snacks, not caught) award loyalty.
        if !self.food.is_snack && !matches!(self.source, EatingSource::CaughtSnack) {
            let loyalty = if repeat_count == 0.0 { 0.5 } else { 0.15 };
            bonus.add(StatId::Loyalty, loyalty);
        }

        // Being fed by the owner is a small social interaction.
        if !matches!(self.source, EatingSource::CaughtSnack) {
            bonus.add(StatId::Sociability, 0.1);
        }

        ctx.record_meal(entry);

        // Snack streak adds sickness once you've eaten 4+ snacks in the
        // recent-meals window.
        if self.food.is_snack {
            let snacks = ctx.recent_meals.iter().filter_map(|m| match m {
                MealEntry::Item(it) if it.is_snack() => Some(food(EatingSource::Item(*it)).unhealthiness),
                _ => None,
            });
            let n = snacks.clone().count();
            if n >= 4 {
                let avg = snacks.sum::<f32>() / n as f32;
                let base = if n >= 5 { 2.0 } else { 1.0 };
                let scale = crate::needs::exposure_sick_scale(ctx.vaccinated());
                let was = ctx.sickness;
                ctx.sickness = (was + base * avg * scale).min(10.0);
                crate::needs::log_sickness(was, ctx.sickness);
            }
        }

        // Kitchen location bonus: 1.2x to fullness/energy.
        if matches!(ctx.last_main_scene, crate::scene::SceneId::Kitchen) {
            bonus.scale(StatId::Fullness, 1.2);
            bonus.scale(StatId::Energy, 1.2);
        }

        // Favorite / least-favorite affection multiplier.
        if let EatingSource::Item(item) = self.source {
            let (fav, dislike) = if self.food.is_snack {
                (ctx.fav_snack, ctx.least_fav_snack)
            } else {
                (ctx.fav_meal, ctx.least_fav_meal)
            };
            if fav == Some(item) {
                bonus.scale(StatId::Affection, 1.2);
            } else if dislike == Some(item) {
                bonus.scale(StatId::Affection, 0.85);
            }
        }

        bonus.scale_all(progress);
        // A caught mouse is the cat's own doing; anything from the
        // inventory was served by the player.
        if matches!(self.source, EatingSource::CaughtSnack) {
            ctx.apply_stat_changes(&bonus);
        } else {
            ctx.apply_care(crate::care_memory::CareKind::Feed, &bonus);
        }
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        _ctx: &GameContext,
        char_screen: Point,
        mirror_h: bool,
    ) {
        let food_w = self.food.sprite.width as i32;
        let food_h = self.food.sprite.height as i32;

        let ground_y = char_screen.y - food_h;
        let start_y = ground_y - 40;
        let food_y =
            (start_y as f32 + (ground_y - start_y) as f32 * self.food_y_progress) as i32;

        let food_x = if mirror_h {
            char_screen.x + FOOD_OFFSET_X - food_w / 2
        } else {
            char_screen.x - FOOD_OFFSET_X - food_w / 2
        };

        let frame =
            (self.food_frame as usize).min(self.food.sprite.frames.len().saturating_sub(1));
        renderer.draw_sprite(
            self.food.sprite,
            Point::new(food_x, food_y),
            SpriteOpts {
                frame,
                ..Default::default()
            },
        );
    }
}

// --- the foods ----------------------------------------------------------

/// How one food looks and goes down.
#[derive(Clone, Copy)]
struct Food {
    sprite: &'static Sprite,
    /// Frames of `sprite` a second as it's eaten.
    eating_speed: f32,
    /// How much cats like it, 0 to 1: a tastier one is refused less, and
    /// bores less when it's had again and again.
    appeal: f32,
    is_snack: bool,
    /// How bad for it a run of snacks with this one is, 0 to 1.
    unhealthiness: f32,
    /// What eating all of it does for the cat.
    stats: &'static [(StatId, f32)],
}

const fn meal(sprite: &'static Sprite, eating_speed: f32, appeal: f32, stats: &'static [(StatId, f32)]) -> Food {
    Food { sprite, eating_speed, appeal, is_snack: false, unhealthiness: 0.0, stats }
}

const fn snack(
    sprite: &'static Sprite,
    eating_speed: f32,
    appeal: f32,
    unhealthiness: f32,
    stats: &'static [(StatId, f32)],
) -> Food {
    Food { sprite, eating_speed, appeal, is_snack: true, unhealthiness, stats }
}

fn food(source: EatingSource) -> Food {
    use StatId::*;
    match source {
        EatingSource::CaughtSnack => meal(&MOUSE_TOY, 0.5, 1.0, &[(Fullness, 20.0)]),
        EatingSource::Item(item) => match item {
            FoodItem::Kibble => meal(&FOOD_BOWL_KIBBLE, 0.45, 0.2, &[(Fullness, 45.0), (Energy, 2.0)]),
            FoodItem::Cod => meal(&FOOD_BOWL, 0.45, 0.4, &[(Fullness, 45.0), (Energy, 2.0), (Affection, 2.0), (Curiosity, 1.0)]),
            FoodItem::Haddock => meal(&FOOD_BOWL, 0.45, 0.5, &[(Fullness, 45.0), (Energy, 3.0), (Affection, 2.0)]),
            FoodItem::Trout => meal(&FOOD_BOWL, 0.45, 0.6, &[(Fullness, 45.0), (Energy, 3.0), (Affection, 3.0)]),
            FoodItem::Shrimp => meal(&FOOD_BOWL_KIBBLE, 0.5, 0.65, &[(Fullness, 25.0), (Energy, 2.0), (Affection, 4.0), (Playfulness, 3.0), (Curiosity, 2.0)]),
            FoodItem::Herring => meal(&FOOD_BOWL, 0.45, 0.5, &[(Fullness, 45.0), (Energy, 4.0), (Affection, 2.0)]),
            FoodItem::Turkey => meal(&FOOD_BOWL, 0.4, 0.6, &[(Fullness, 50.0), (Energy, 3.0), (Serenity, 3.0)]),
            FoodItem::Tuna => meal(&FOOD_BOWL, 0.45, 0.9, &[(Fullness, 40.0), (Energy, 3.0), (Affection, 7.0), (Playfulness, 2.0), (Manners, -1.0)]),
            FoodItem::Salmon => meal(&FOOD_BOWL, 0.45, 0.8, &[(Fullness, 50.0), (Energy, 5.0), (Affection, 2.0)]),
            FoodItem::Chicken => meal(&FOOD_BOWL, 0.5, 0.7, &[(Fullness, 55.0), (Energy, 6.0), (Affection, 4.0)]),
            FoodItem::Liver => meal(&FOOD_BOWL, 0.45, 0.65, &[(Fullness, 55.0), (Energy, 5.0), (Affection, 3.0)]),
            FoodItem::Beef => meal(&FOOD_BOWL, 0.45, 0.7, &[(Fullness, 55.0), (Energy, 4.0), (Affection, 4.0), (Comfort, 2.0)]),
            FoodItem::Lamb => meal(&FOOD_BOWL, 0.45, 0.85, &[(Fullness, 55.0), (Energy, 3.0), (Affection, 4.0), (Comfort, 4.0), (Serenity, 2.0)]),
            // Not in the store, so it never got numbers of its own.
            FoodItem::Mackerel => meal(&FOOD_BOWL, 0.4, 0.5, &[(Fullness, 8.0)]),
            FoodItem::Carrots => snack(&CHEW_STICKS, 1.0, 0.15, 0.15, &[(Fullness, 2.0), (Affection, 1.0)]),
            FoodItem::Pumpkin => snack(&TREAT_PILE, 1.0, 0.25, 0.05, &[(Fullness, 3.0)]),
            FoodItem::Treats => snack(&TREAT_PILE, 1.25, 0.75, 0.55, &[(Fullness, 2.0), (Affection, 3.0), (Playfulness, 1.0)]),
            FoodItem::FishBite => snack(&TREAT_PILE, 1.25, 0.8, 0.2, &[(Fullness, 4.0), (Affection, 2.0), (Playfulness, 1.0), (Curiosity, 2.0)]),
            FoodItem::Eggs => snack(&TREAT_PILE, 1.25, 0.5, 0.1, &[(Fullness, 8.0), (Energy, 3.0)]),
            FoodItem::Nugget => snack(&TREAT_PILE, 1.25, 0.55, 0.7, &[(Fullness, 12.0), (Energy, 3.0), (Affection, 2.0)]),
            FoodItem::Milk => snack(&FOOD_BOWL_ALT, 0.25, 0.7, 0.65, &[(Fullness, 8.0), (Affection, 3.0), (Comfort, 5.0), (Manners, -1.0)]),
            FoodItem::ChewStick => snack(&CHEW_STICKS, 1.0, 0.4, 0.25, &[(Fullness, 6.0), (Playfulness, 2.0), (Comfort, 3.0)]),
            FoodItem::Puree => snack(&SNACK_PUREE, 1.5, 0.85, 0.35, &[(Fullness, 8.0), (Affection, 4.0), (Comfort, 4.0), (Fulfillment, 2.0)]),
        },
    }
}

/// Milk and puree get lapped up; everything else gets chomped.
fn eat_pose(source: EatingSource) -> PoseId {
    match source {
        EatingSource::Item(FoodItem::Milk | FoodItem::Puree) => PoseId::LeaningForwardSideLapping,
        _ => PoseId::LeaningForwardSideEating,
    }
}

fn source_to_meal_entry(source: EatingSource) -> MealEntry {
    match source {
        EatingSource::Item(item) => MealEntry::Item(item),
        EatingSource::CaughtSnack => MealEntry::CaughtSnack,
    }
}
