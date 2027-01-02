use embedded_graphics::prelude::Point;

use crate::{
    assets::character::{Look, PoseId},
    behavior::{Behavior, BehaviorId, BehaviorState, NextBehavior},
    behaviors::common,
    context::{CritterSpot, GameContext, StatId},
    entities::character::Character,
    rand,
    render::Renderer,
    scene::SceneId,
    spirit::brain,
    ui::bubble::{self, BubbleIcon},
};

const NEUTRAL: &[PoseId] = &[
    PoseId::SittingSideNeutral,
    PoseId::SittingSideLookingDown,
    PoseId::SittingForwardNeutral,
    PoseId::SittingForwardContent,
    PoseId::SittingForwardOut,
    PoseId::SittingSillySideNeutral,
    PoseId::StandingSideNeutral,
    PoseId::StandingSideNeutralLookingDown,
];

const HAPPY: &[PoseId] = &[
    // NEUTRAL
    PoseId::SittingSideNeutral,
    PoseId::SittingSideLookingDown,
    PoseId::SittingForwardNeutral,
    PoseId::SittingForwardContent,
    PoseId::SittingForwardOut,
    PoseId::SittingSillySideNeutral,
    PoseId::StandingSideNeutral,
    PoseId::StandingSideNeutralLookingDown,
    // extras
    PoseId::StandingSideHappy,
    PoseId::StandingSideAloof,
    PoseId::SittingForwardAloof,
    PoseId::SittingForwardHappy,
    PoseId::SittingSideHappy,
    PoseId::SittingSideAloof,
    PoseId::SittingSillySideHappy,
    PoseId::SittingSillySideAloof,
];

const UPSET: &[PoseId] = &[
    // NEUTRAL
    PoseId::SittingSideNeutral,
    PoseId::SittingSideLookingDown,
    PoseId::SittingForwardNeutral,
    PoseId::SittingForwardContent,
    PoseId::SittingForwardOut,
    PoseId::SittingSillySideNeutral,
    PoseId::StandingSideNeutral,
    PoseId::StandingSideNeutralLookingDown,
    // extras
    PoseId::StandingSideAngry,
    PoseId::SittingSideAngry,
    PoseId::SittingSideAnnoyed,
    PoseId::SittingSillySideAnnoyed,
    PoseId::SittingSillySideAngry,
    PoseId::StandingSideIrked,
    PoseId::SittingSideIrked,
    PoseId::SittingSillySideIrked,
];

/// Wet from the rain (`ctx.wetness`), and not pleased about it.
const WET: &[PoseId] = &[
    PoseId::SittingSideIrked,
    PoseId::SittingSillySideIrked,
    PoseId::StandingSideIrked,
    PoseId::SittingSideAnnoyed,
    PoseId::SittingSillySideAnnoyed,
    PoseId::StandingSideAnnoyed,
];

/// Soaked through.
const SOAKED: &[PoseId] = &[
    PoseId::SittingSideAnnoyed,
    PoseId::SittingSillySideAnnoyed,
    PoseId::StandingSideAnnoyed,
    PoseId::SittingSideAngry,
    PoseId::SittingSillySideAngry,
    PoseId::StandingSideAngry,
];

/// A wet cat out of the rain often sits just this many seconds, then licks
/// itself dry.
const LICK_DRY_CHANCE: f32 = 0.6;
const LICK_DRY_AFTER: (f32, f32) = (6.0, 14.0);
/// Too tired to bother with less energy than this.
const LICK_DRY_ENERGY: f32 = 15.0;

/// Waiting for the player at their usual hour (`spirit::visits`): sitting
/// looking out of the screen, toward where they'll be.
const WAITING: &[PoseId] = &[
    PoseId::SittingForwardNeutral,
    PoseId::SittingForwardContent,
    PoseId::SittingForwardHappy,
    PoseId::SittingForwardOut,
    PoseId::SittingForwardOutStare,
    PoseId::SittingSideStare,
];
/// How long it waits, in seconds of game time. Long enough that a visit at
/// about the usual time often finds it still waiting.
const WAIT_MIN: f32 = 6.0 * 60.0;
const WAIT_MAX: f32 = 15.0 * 60.0;
const SICK_POSE: PoseId = PoseId::LayingSideSick;
const LOOK_AWAY_POSES: &[PoseId] = &[
    PoseId::SittingBackBackNeutral,
    PoseId::SittingBackSideNeutral,
];

/// Inner valence past which the idle poses follow it, not the stats.
const INNER_SHOWS: f32 = 0.4;

/// How the cat feels while idle, which picks its poses.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Happy,
    Upset,
    Neutral,
}

pub fn mood(ctx: &GameContext) -> Mood {
    // A strong inner feeling shows, whatever the stats say (`spirit::mood`).
    let felt = crate::spirit::mood::valence(ctx);
    if felt >= INNER_SHOWS {
        return Mood::Happy;
    }
    if felt <= -INNER_SHOWS {
        return Mood::Upset;
    }
    if ctx.fullness >= 50.0
        && ctx.comfort >= 50.0
        && ctx.affection >= 60.0
        && ctx.serenity >= 60.0
    {
        Mood::Happy
    } else if ctx.fullness <= 25.0
        || ctx.comfort <= 20.0
        || ctx.affection <= 25.0
        || ctx.serenity <= 15.0
    {
        Mood::Upset
    } else {
        Mood::Neutral
    }
}

const MIN_POSE_DURATION: f32 = 15.0;
const MAX_POSE_DURATION: f32 = 60.0;
/// It doesn't change pose with less than this left of the idle, or the new
/// one would be gone again in a moment.
const LAST_POSE_SECS: f32 = 10.0;
/// Chance that a tired cat sitting facing out has sleepy eyes.
const SLEEPY_CHANCE: f32 = 0.5;
const SLEEPY_BELOW: f32 = 40.0;

/// Musing: how long it has been idle before a thought may show, and how
/// long its bubble does.
const MUSE_AFTER: f32 = 3.0;
const MUSE_SECS: f32 = 5.0;

/// A critter flying past overhead or down on the ground nearby: the chance a
/// second of watching it,
/// how far off it can be in front and behind, and for how long.
const LOOK_RATE: f32 = 0.06;
const LOOK_AHEAD: i32 = 70;
const LOOK_BEHIND: i32 = 50;
const LOOK_MIN_SECS: f32 = 3.0;
const LOOK_MAX_SECS: f32 = 8.0;

/// Watching a critter without getting up.
struct Watching {
    id: u8,
    left: f32,
    gaze: common::Gaze,
    pose: PoseId,
}

pub struct IdleBehavior {
    watching: Option<Watching>,
    glances: common::Glances,
    /// `pose_id` with its eyes where they've wandered to.
    glance_pose: PoseId,
    /// Waiting for the player (set on enter from `ctx.spirit.waiting`).
    waiting: bool,
    /// Whether it was wet when it took up `pose_id`.
    wet: bool,
    /// It's about to lick itself dry.
    lick_dry: bool,
    pose_id: PoseId,
    elapsed: f32,
    duration: f32,
    pose_timer: f32,
    pose_change_in: f32,
    /// Whether the next thing to come to mind shows, and what did, for how
    /// long so far (`spirit::brain`).
    musing: bool,
    thought: Option<(BubbleIcon, f32)>,
}

impl IdleBehavior {
    pub fn new() -> Self {
        Self {
            watching: None,
            glances: common::Glances::default(),
            glance_pose: PoseId::SittingSideNeutral,
            waiting: false,
            wet: false,
            lick_dry: false,
            pose_id: PoseId::SittingSideNeutral,
            elapsed: 0.0,
            duration: 30.0,
            pose_timer: 0.0,
            pose_change_in: 30.0,
            musing: false,
            thought: None,
        }
    }

    fn pose_pool(ctx: &GameContext) -> &'static [PoseId] {
        if ctx.sickness >= 2.0 {
            return &[SICK_POSE];
        }
        if ctx.wetness.is_soaked() {
            return SOAKED;
        }
        if ctx.wetness.is_wet() {
            return WET;
        }
        match mood(ctx) {
            Mood::Happy => HAPPY,
            Mood::Upset => UPSET,
            Mood::Neutral => NEUTRAL,
        }
    }

    fn look_away_weight(scene: SceneId) -> u32 {
        match scene {
            SceneId::VacationAquarium => 10,
            SceneId::VacationBeach => 6,
            SceneId::Outside | SceneId::Treehouse => 3,
            _ => 0,
        }
    }

    /// Now and then look about the room, over the floor or at the player for
    /// a bit.
    fn glance_about(&mut self, ctx: &mut GameContext, dt: f32) {
        if self.waiting || self.watching.is_some() {
            self.glances.stop();
            self.glance_pose = self.pose_id;
        } else {
            self.glance_pose = self.glances.update(&mut ctx.rng, self.pose_id, dt);
        }
    }

    /// Now and then watch a critter flying past or on the ground nearby,
    /// following it with its eyes until it's bored or it's out of sight.
    fn watch_critters(&mut self, ctx: &mut GameContext, character: &Character, dt: f32) {
        let in_view = |c: &CritterSpot| {
            (-LOOK_BEHIND..=LOOK_AHEAD).contains(&common::ahead_of(character, c.x))
        };
        if let Some(mut w) = self.watching.take() {
            w.left -= dt;
            let spot = ctx.critters.iter().find(|c| c.id == w.id).filter(|c| in_view(c));
            // It ends once the eyes have held long enough, gone or not.
            if w.left > 0.0 && spot.is_some() || !w.gaze.settled() {
                match spot {
                    Some(c) => {
                        w.pose =
                            w.gaze.follow(self.pose_id, common::ahead_of(character, c.x), c.height, dt);
                    }
                    None => w.gaze.linger(dt),
                }
                self.watching = Some(w);
            }
            return;
        }
        if self.waiting || !self.glances.settled() || ctx.perch.is_some() || self.pose_id.looking(Look::Ahead).is_none() {
            return;
        }
        let Some(id) = ctx.critters.iter().find(|c| in_view(c)).map(|c| c.id) else {
            return;
        };
        if rand::rand_bool(&mut ctx.rng, LOOK_RATE * dt) {
            self.watching = Some(Watching {
                id,
                left: rand::rand_range_f32(&mut ctx.rng, LOOK_MIN_SECS, LOOK_MAX_SECS),
                gaze: common::Gaze::new(&mut ctx.rng),
                pose: self.pose_id,
            });
        }
    }

    fn pick_new_pose(&mut self, ctx: &mut GameContext) {
        self.wet = ctx.wetness.is_wet();
        if self.waiting {
            let i = rand::rand_range_u32(&mut ctx.rng, 0, WAITING.len() as u32 - 1) as usize;
            self.pose_id = WAITING[i];
            return;
        }
        let pool = Self::pose_pool(ctx);
        // A wet cat glares rather than taking in the view.
        let weight = if self.wet { 0 } else { Self::look_away_weight(ctx.last_main_scene) as usize };
        // The current pose is left out of the candidates when it's in the
        // pool and the pool has at least 2 entries.
        // A pose with its other eyes or its tail wrapped counts as the plain
        // one here.
        let current = pool
            .iter()
            .copied()
            .find(|&p| {
                [Some(p), p.other_eyes(), p.other_down()]
                    .into_iter()
                    .flatten()
                    .any(|p| p == self.pose_id || p.tail_wrapped() == Some(self.pose_id))
            })
            .unwrap_or(self.pose_id);
        let exclude = pool.len() > 1 && pool.iter().any(|p| *p == current);
        let pool_slots = if exclude { pool.len() - 1 } else { pool.len() };
        // Each weight unit appends both LOOK_AWAY poses.
        let look_away_slots = weight * LOOK_AWAY_POSES.len();
        let total = pool_slots + look_away_slots;
        let roll = if total == 0 {
            0
        } else {
            rand::rand_range_u32(&mut ctx.rng, 0, total as u32 - 1) as usize
        };
        self.pose_id = if roll >= pool_slots {
            LOOK_AWAY_POSES[(roll - pool_slots) % LOOK_AWAY_POSES.len()]
        } else if exclude {
            // Walk the pool skipping `current` and pick by index.
            let mut i = 0;
            let mut chosen = pool[0];
            for &p in pool {
                if p == current {
                    continue;
                }
                if i == roll {
                    chosen = p;
                    break;
                }
                i += 1;
            }
            chosen
        } else {
            pool[roll]
        };
        self.pose_id = common::maybe_other_eyes(ctx, self.pose_id);
        self.pose_id = common::vary_down(&mut ctx.rng, self.pose_id);
        if matches!(self.pose_id, PoseId::SittingForwardNeutral | PoseId::SittingForwardContent)
            && ctx.energy < SLEEPY_BELOW
            && rand::rand_bool(&mut ctx.rng, SLEEPY_CHANCE)
        {
            self.pose_id = PoseId::SittingForwardSleepy;
        }
        self.pose_id = common::maybe_wrap_tail(&mut ctx.rng, self.pose_id);
        detail!(
            Cat, "idle pose: scene {:?}, weight {}, {:?}",
            ctx.last_main_scene, weight, self.pose_id
        );
    }
}

impl Behavior for IdleBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Idle
    }

    fn progress(&self) -> f32 {
        (self.elapsed / self.duration).clamp(0.0, 1.0)
    }

    fn pose(&self) -> PoseId {
        self.watching.as_ref().map_or(self.glance_pose, |w| w.pose)
    }

    fn enter(&mut self, ctx: &mut GameContext, _character: &mut Character) {
        self.elapsed = 0.0;
        self.pose_timer = 0.0;
        self.watching = None;
        self.glances.stop();
        self.waiting = ctx.spirit.waiting;
        self.duration = if self.waiting {
            rand::rand_range_f32(&mut ctx.rng, WAIT_MIN, WAIT_MAX)
        } else {
            // A drowsy cat lingers; a keyed-up one moves on sooner.
            let tempo = 1.3 - 0.6 * crate::spirit::mood::arousal(ctx);
            rand::rand_range_f32(&mut ctx.rng, MIN_POSE_DURATION, MAX_POSE_DURATION * 2.0) * tempo
        };
        self.lick_dry = !self.waiting
            && ctx.wetness.is_drying()
            && ctx.energy > LICK_DRY_ENERGY
            && ctx.recent_index(BehaviorId::SelfGrooming) != Some(0)
            && !common::sick_blocks(BehaviorId::SelfGrooming, ctx)
            && rand::rand_bool(&mut ctx.rng, LICK_DRY_CHANCE);
        if self.lick_dry {
            self.duration = rand::rand_range_f32(&mut ctx.rng, LICK_DRY_AFTER.0, LICK_DRY_AFTER.1);
        }
        self.pose_change_in =
            rand::rand_range_f32(&mut ctx.rng, MIN_POSE_DURATION, MAX_POSE_DURATION);
        self.pick_new_pose(ctx);
        self.glance_pose = self.pose_id;
        self.musing = !self.waiting && brain::might_muse(ctx);
        self.thought = None;
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) -> BehaviorState {
        self.elapsed += dt;
        self.pose_timer += dt;
        // Nothing on its mind but how it sits, and for a while now. (Waiting
        // for the player, it never looks about.)
        let settled = self.watching.is_none() && (self.waiting || self.glances.settled());
        let due = self.pose_timer >= self.pose_change_in && self.elapsed + LAST_POSE_SECS <= self.duration;
        // Dried off, it has nothing to look cross about (and the reverse).
        let wet_or_dry = self.wet != ctx.wetness.is_wet() && !self.waiting;
        if settled && (due || wet_or_dry) {
            self.pose_timer = 0.0;
            self.pose_change_in =
                rand::rand_range_f32(&mut ctx.rng, MIN_POSE_DURATION, MAX_POSE_DURATION);
            self.pick_new_pose(ctx);
            self.glances.stop();
        }
        // Past its time it only finishes what it's looking at.
        if self.elapsed < self.duration || !settled {
            self.watch_critters(ctx, character, dt);
            self.glance_about(ctx, dt);
        }
        if self.musing && self.elapsed >= MUSE_AFTER {
            if let Some(icon) = brain::muse(ctx) {
                self.thought = Some((icon, 0.0));
                self.musing = false;
            }
        } else if let Some((_, t)) = &mut self.thought {
            *t += dt;
            if *t >= MUSE_SECS {
                self.thought = None;
            }
        }
        // It finishes its thought, and its look round, first.
        if self.elapsed >= self.duration && settled && self.thought.is_none() {
            BehaviorState::Completed
        } else {
            BehaviorState::Running
        }
    }

    fn exit(&mut self, ctx: &mut GameContext, _completed: bool) {
        if self.waiting {
            self.waiting = false;
            ctx.spirit.waiting = false;
        }
    }

    fn draw(&self, renderer: &mut Renderer, _ctx: &GameContext, char_screen: Point, mirror_h: bool) {
        if let Some((icon, t)) = self.thought {
            bubble::draw_thought(renderer, icon, char_screen.x, char_screen.y, t / MUSE_SECS, mirror_h);
        }
    }

    fn next(&self, ctx: &GameContext) -> Option<NextBehavior> {
        crate::behaviors::crying::maybe_cry(ctx)
            .or_else(|| (self.lick_dry && ctx.wetness.is_wet()).then_some(NextBehavior::SelfGrooming(false)))
            .or_else(|| crate::behaviors::bewitched::maybe_transform(ctx))
            .or_else(|| crate::behaviors::leaf_dive::maybe_dive(ctx))
            .or_else(|| crate::behaviors::critter_play::maybe_play_with_critter(ctx))
            .or_else(|| crate::behaviors::looking_up::maybe_look_up(ctx))
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        idle_bonus(ctx, progress);
    }
}

/// Idle's stat changes for `progress` of a full idle. Shared with the
/// witch-costume idle, which stands in for an ordinary one.
pub fn idle_bonus(ctx: &mut GameContext, progress: f32) {
    let mut bonus = common::Bonus::new(&[
        (StatId::Energy, -0.1),
        (StatId::Comfort, -0.4),
        (StatId::Playfulness, -0.05),
        (StatId::Focus, -0.05),
        (StatId::Fulfillment, -0.02),
        (StatId::Curiosity, 0.02),
        (StatId::Intelligence, -0.005),
        (StatId::Fitness, -0.015),
        (StatId::Serenity, 0.0075),
    ]);

    if common::caught_in_weather(ctx) {
        bonus.add(StatId::Comfort, -5.0);
    }
    // The sky putting on a show.
    if ctx.sky_show_happening() {
        bonus.add(StatId::Serenity, 0.5);
        bonus.add(StatId::Fulfillment, 0.3);
        bonus.add(StatId::Comfort, 0.5);
    }
    bonus.add_at(ctx.scene_plant_health as f32, &[
        (StatId::Serenity, 0.15),
        (StatId::Comfort, 0.1),
    ]);
    common::add_fav_weather(&mut bonus, ctx);
    bonus.scale_all(progress);
    ctx.apply_stat_changes(&bonus);
}
