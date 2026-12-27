//! Our pet's part in something done together with another pet, on a
//! playdate or with a park cat (see [`crate::together`]). Started only by
//! the other pet being there, never picked on its own.
//!
//! First the two gather, facing each other at the activity's spacing
//! (unless it starts where they are), then do it for the agreed time.
//! Grooming, lounging and napping then carry on as the usual behaviors,
//! side by side, so their effects on the pet are the usual ones.
//!
//! Where the other pet is comes from [`crate::together::Shared::partner`],
//! which the room fills in every frame; if it leaves, this ends.

use embedded_graphics::prelude::Point;

use crate::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState, GoToParams, NextBehavior},
    behaviors::{common, greeting, playing},
    context::{GameContext, StatId},
    entities::character::Character,
    rand,
    render::Renderer,
    scene::SceneId,
    together::{Activity, Partner, Plan},
    ui::bubble::{self, BubbleIcon},
};

const WALK_SPEED: f32 = 20.0;
/// Longest the two spend gathering before starting anyway.
const GATHER_MAX_S: f32 = 6.0;
const ZOOM_SPEED: f32 = 45.0;
/// The chaser is a little quicker, so it catches up.
const CHASE_SPEED: f32 = 52.0;
/// How far behind the zooming pet the chaser runs.
const CHASE_GAP: i32 = 34;
/// Margin a zoom keeps from the room's ends.
const ZOOM_MARGIN: i32 = 20;
/// A paw swipe each this often.
const PAW_SWAP_S: f32 = 0.4;
/// Leaning in: stretch, then knead, this often.
const LEAN_SWAP_S: f32 = 1.4;
/// A heart or sparkle starts this often, and lasts this long.
const BUBBLE_EVERY_S: f32 = 3.0;
const BUBBLE_S: f32 = 1.6;
/// A watcher may join the zoom once this share of it has gone by.
const WATCH_JOIN_AT: f32 = 0.45;
/// An invitation: this long pawing at the other before leading off.
const INVITE_PAW_S: f32 = 2.5;
const INVITE_WALK_SPEED: f32 = 16.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Gathering,
    Doing,
}

/// One pet's part in something done together, apart from the game state:
/// gathering, then the activity's motion, poses and bubbles. Our pet runs
/// it as [`TogetherBehavior`]; a park cat ([`crate::entities::park_cat`])
/// runs it directly.
pub struct TogetherPart {
    plan: Plan,
    phase: Phase,
    timer: f32,
    pose_id: PoseId,
    walker_accum: f32,
    stand_x: Option<i32>,
    /// Zooming: which way, and when it next turns.
    dir: i32,
    turn_in: f32,
    rng: u32,
    eye: Option<usize>,
    /// A watcher that joined the zoom.
    joined: bool,
    /// Where an invitation leads.
    invite_to: Option<SceneId>,
    /// The bubble over this pet, and how far along it is.
    bubble: Option<(BubbleIcon, f32)>,
    /// The bubble over the partner, and how far along it is.
    partner_bubble: Option<(BubbleIcon, f32)>,
}

impl TogetherPart {
    pub fn new(plan: Plan) -> Self {
        Self {
            plan,
            phase: Phase::Doing,
            timer: 0.0,
            pose_id: PoseId::SittingSideHappy,
            walker_accum: 0.0,
            stand_x: None,
            dir: 1,
            turn_in: 2.0,
            rng: 1,
            eye: None,
            joined: false,
            invite_to: None,
            bubble: None,
            partner_bubble: None,
        }
    }

    pub fn activity(&self) -> Activity {
        self.plan.activity
    }

    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    pub fn pose(&self) -> PoseId {
        self.pose_id
    }

    pub fn eye(&self) -> Option<usize> {
        self.eye
    }

    /// The bubble over this pet.
    pub fn bubble(&self) -> Option<(BubbleIcon, f32)> {
        self.bubble
    }

    /// The bubble over the partner.
    pub fn partner_bubble(&self) -> Option<(BubbleIcon, f32)> {
        self.partner_bubble
    }

    /// A watcher that joined the zoom.
    pub fn joined(&self) -> bool {
        self.joined
    }

    /// Where an invitation leads, once it's been worked out.
    pub fn invite_to(&self) -> Option<SceneId> {
        self.invite_to
    }

    /// How far through the activity, 0 while gathering.
    pub fn progress(&self) -> f32 {
        match self.phase {
            Phase::Gathering => 0.0,
            Phase::Doing => (self.timer / self.plan.secs.max(1) as f32).clamp(0.0, 1.0),
        }
    }

    /// Get going: `rng` seeds the variation, `energy` is this pet's,
    /// `rooms` are the ways out of the room (for an invitation), and
    /// `partner` is the other pet if it's here.
    pub fn start(
        &mut self,
        rng: u32,
        energy: f32,
        rooms: &[SceneId],
        partner: Option<Partner>,
        character: &mut Character,
    ) {
        self.rng = rng;
        self.timer = 0.0;
        self.walker_accum = 0.0;
        self.eye = None;
        self.joined = false;
        self.bubble = None;
        self.partner_bubble = None;
        // Too tired to chase: watch instead.
        if self.plan.activity == Activity::Chase && !self.plan.lead && energy < 25.0 {
            self.plan.activity = Activity::ZoomWatch;
        }
        // Lead the way to a room next door; with none (on vacation), play.
        if self.plan.activity == Activity::Invite && self.plan.lead {
            if rooms.is_empty() {
                self.plan.activity = Activity::PawPlay;
            } else {
                let i = (self.plan.seed as usize) % rooms.len();
                self.invite_to = Some(rooms[i]);
            }
        }
        self.dir = if self.plan.seed & 1 == 0 { 1 } else { -1 };
        self.turn_in = rand::rand_range_f32(&mut self.rng, 1.0, 3.0);
        self.stand_x = match (self.plan.activity.spacing(), partner) {
            (Some(spacing), Some(p)) => {
                Some(greeting::facing_spot_at(character.pos.x, p.x, self.plan.left_on_tie, spacing).stand_x)
            }
            _ => None,
        };
        match self.stand_x {
            Some(x) if common::distance_to(character, x) > 1 => {
                self.phase = Phase::Gathering;
                character.mirror_h = x > character.pos.x;
                self.pose_id = PoseId::WalkingSideNeutral;
            }
            _ => self.start_doing(Some(partner_x_or(partner, character)), character),
        }
    }

    /// One frame with the partner at `partner`. `energy` and `playfulness`
    /// are this pet's; `ctx` gives the room's bounds. Returns true once
    /// it's done.
    pub fn update(
        &mut self,
        ctx: &GameContext,
        partner: Partner,
        energy: f32,
        playfulness: f32,
        character: &mut Character,
        dt: f32,
    ) -> bool {
        if self.phase == Phase::Gathering {
            let x = self.stand_x.unwrap_or(character.pos.x);
            common::step_walker_to(character, ctx, x, WALK_SPEED, dt, &mut self.walker_accum);
            if common::distance_to(character, x) <= 1 {
                character.pos.x = x;
                self.start_doing(Some(partner.x), character);
            } else if self.timer >= GATHER_MAX_S {
                self.start_doing(Some(partner.x), character);
            }
            return false;
        }

        let secs = self.plan.secs as f32;
        self.eye = None;
        match self.plan.activity {
            Activity::Chase | Activity::ZoomWatch if self.plan.lead => self.zoom(ctx, character, dt),
            Activity::Chase => self.chase(ctx, character, partner.x, partner.vx, dt),
            Activity::ZoomWatch => {
                let playful = energy > 30.0 && playfulness > 30.0;
                if !self.joined && playful && self.plan.seed & 2 != 0 && self.timer >= secs * WATCH_JOIN_AT {
                    self.joined = true;
                }
                if self.joined {
                    self.chase(ctx, character, partner.x, partner.vx, dt);
                } else {
                    // Wowed, eyes following the zooming pet.
                    self.pose_id = PoseId::PlayfulForwardWowed;
                    self.eye = Some(playing::compute_eye_frame((partner.x - character.pos.x) as f32, false));
                }
            }
            Activity::PawPlay => {
                // Trade swipes, out of step with each other.
                let beat = (self.timer / PAW_SWAP_S) as u32 + self.plan.lead as u32;
                self.pose_id = if beat % 2 == 0 { PoseId::PawingSideHappy } else { PoseId::PawingSideHappy2 };
            }
            Activity::LeanIn => {
                let beat = (self.timer / LEAN_SWAP_S) as u32 + self.plan.lead as u32;
                self.pose_id =
                    if beat % 2 == 0 { PoseId::LeaningForwardSideStretch } else { PoseId::KneadingSideHappy };
            }
            Activity::Groom => self.pose_id = PoseId::SittingSideHappy,
            Activity::Lounge => self.pose_id = PoseId::LayingSideHappy,
            Activity::Nap => self.pose_id = PoseId::LayingSideContent,
            Activity::Invite if self.plan.lead => {
                let beat = (self.timer / PAW_SWAP_S) as u32;
                self.pose_id = if beat % 2 == 0 { PoseId::PawingSideHappy } else { PoseId::PawingSideNeutral };
                if self.timer >= INVITE_PAW_S {
                    return true;
                }
            }
            // Invited: watch it go; following it is the room's business.
            Activity::Invite => self.pose_id = PoseId::SittingSideHappy,
        }
        self.tick_bubbles();
        self.timer >= secs
    }

    /// Count `dt` towards the activity (and the gathering's time limit).
    pub fn tick(&mut self, dt: f32) {
        self.timer += dt;
    }

    /// Stop showing bubbles.
    pub fn clear_bubbles(&mut self) {
        self.eye = None;
        self.bubble = None;
        self.partner_bubble = None;
    }

    /// Run about the room, turning now and then and at the ends.
    fn zoom(&mut self, ctx: &GameContext, character: &mut Character, dt: f32) {
        self.pose_id = PoseId::RunningSideCrazy;
        self.turn_in -= dt;
        if self.turn_in <= 0.0 {
            self.dir = -self.dir;
            self.turn_in = rand::rand_range_f32(&mut self.rng, 1.0, 3.0);
        }
        let (lo, hi) = (ctx.scene_x_min + ZOOM_MARGIN, ctx.scene_x_max - ZOOM_MARGIN);
        let target = if self.dir > 0 { hi } else { lo };
        common::step_walker_to(character, ctx, target, ZOOM_SPEED, dt, &mut self.walker_accum);
        if character.pos.x <= lo {
            self.dir = 1;
        } else if character.pos.x >= hi {
            self.dir = -1;
        }
        character.mirror_h = self.dir > 0;
    }

    /// Run after the partner, a little behind it.
    fn chase(&mut self, ctx: &GameContext, character: &mut Character, partner_x: i32, partner_vx: f32, dt: f32) {
        // Behind it as it runs; on our own side when it stops.
        let behind = if partner_vx > 0.0 {
            -1
        } else if partner_vx < 0.0 {
            1
        } else if character.pos.x < partner_x {
            -1
        } else {
            1
        };
        let target = (partner_x + behind * CHASE_GAP).clamp(ctx.scene_x_min, ctx.scene_x_max);
        if common::distance_to(character, target) > 2 {
            common::step_walker_to(character, ctx, target, CHASE_SPEED, dt, &mut self.walker_accum);
            self.pose_id = PoseId::RunningSideNeutral;
        } else {
            character.mirror_h = partner_x > character.pos.x;
            self.pose_id = PoseId::LeaningForwardSidePounce;
        }
    }

    /// Hearts and sparkles: this pet's now, the partner's half a beat
    /// later.
    fn tick_bubbles(&mut self) {
        if !self.activity().bubbles(self.plan.friendly) {
            return;
        }
        let activity = self.activity();
        let at = |t: f32| -> Option<(BubbleIcon, f32)> {
            if t < 0.0 {
                return None;
            }
            let into = t % BUBBLE_EVERY_S;
            let nth = (t / BUBBLE_EVERY_S) as u32;
            (into < BUBBLE_S).then(|| (activity.bubble(nth), into / BUBBLE_S))
        };
        // The leader's beat first, so the two screens agree on whose is
        // whose.
        let (ours, theirs) = if self.plan.lead { (0.0, BUBBLE_EVERY_S / 2.0) } else { (BUBBLE_EVERY_S / 2.0, 0.0) };
        self.bubble = at(self.timer - ours);
        self.partner_bubble = at(self.timer - theirs);
    }

    fn start_doing(&mut self, partner_x: Option<i32>, character: &mut Character) {
        self.phase = Phase::Doing;
        self.timer = 0.0;
        if let Some(x) = partner_x {
            if x != character.pos.x {
                character.mirror_h = x > character.pos.x;
            }
        }
    }
}

/// Where the partner is, or (with none) where we are: facing stays as is.
fn partner_x_or(partner: Option<Partner>, character: &Character) -> i32 {
    partner.map_or(character.pos.x, |p| p.x)
}

/// What a pet goes on to do after an activity that ran its course.
pub fn follow_up(activity: Activity) -> Option<NextBehavior> {
    match activity {
        Activity::Groom => Some(NextBehavior::SelfGrooming(false)),
        Activity::Lounge => Some(NextBehavior::Lounging),
        Activity::Nap => Some(NextBehavior::Napping),
        _ => None,
    }
}

pub struct TogetherBehavior {
    part: TogetherPart,
    /// Cut short (the partner left or called it off): nothing follows.
    cut: bool,
}

impl TogetherBehavior {
    pub fn new(plan: Plan) -> Self {
        Self { part: TogetherPart::new(plan), cut: false }
    }
}

impl Behavior for TogetherBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Together
    }

    fn progress(&self) -> f32 {
        self.part.progress()
    }

    fn pose(&self) -> PoseId {
        self.part.pose()
    }

    fn eye_frame_override(&self) -> Option<usize> {
        self.part.eye()
    }

    fn enter(&mut self, ctx: &mut GameContext, character: &mut Character) {
        let rng = (self.part.plan().seed as u32).wrapping_mul(2_654_435_761) ^ ctx.rng;
        self.cut = false;
        ctx.together.stop = false;
        let rooms = common::neighbor_rooms(ctx, ctx.last_main_scene);
        self.part.start(rng, ctx.energy, rooms, ctx.together.partner, character);
    }

    fn update(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) -> BehaviorState {
        self.part.tick(dt);
        // Called off, or the other pet left: stop here.
        let stopped = core::mem::take(&mut ctx.together.stop);
        let Some(partner) = ctx.together.partner.filter(|_| !stopped) else {
            self.cut = true;
            return BehaviorState::Completed;
        };
        let (energy, playfulness) = (ctx.energy, ctx.playfulness);
        let done = self.part.update(ctx, partner, energy, playfulness, character, dt);
        ctx.together.partner_bubble = self.part.partner_bubble();
        if done {
            BehaviorState::Completed
        } else {
            BehaviorState::Running
        }
    }

    fn exit(&mut self, ctx: &mut GameContext, completed: bool) {
        self.part.clear_bubbles();
        ctx.together.partner_bubble = None;
        if !completed {
            ctx.together.aborted = true;
        }
        if completed && !self.cut && self.part.activity() == Activity::Nap {
            ctx.together.nap_here = true;
        }
    }

    fn next(&self, ctx: &GameContext) -> Option<NextBehavior> {
        if self.cut {
            return None;
        }
        match self.part.activity() {
            // Off to the room next door; room sync brings the other pet.
            Activity::Invite if self.part.plan().lead => self.part.invite_to().map(|room| {
                NextBehavior::GoTo(GoToParams {
                    target_x: ctx.scene_x_min,
                    speed: INVITE_WALK_SPEED,
                    pending_scene: Some(room),
                    then: None,
                })
            }),
            other => follow_up(other),
        }
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        let mut bonus: heapless::Vec<(StatId, f32), 4> = heapless::Vec::new();
        common::bonus_add(&mut bonus, StatId::Sociability, 0.3 * progress);
        common::bonus_add(&mut bonus, StatId::Affection, 0.2 * progress);
        let plan = self.part.plan();
        if matches!(plan.activity, Activity::Chase | Activity::ZoomWatch) && (plan.lead || self.part.joined()) {
            common::bonus_add(&mut bonus, StatId::Energy, -1.0 * progress);
            common::bonus_add(&mut bonus, StatId::Playfulness, 0.5 * progress);
        }
        ctx.apply_stat_changes(&bonus);
    }

    fn draw(&self, renderer: &mut Renderer, _ctx: &GameContext, char_screen: Point, mirror_h: bool) {
        if let Some((icon, progress)) = self.part.bubble() {
            bubble::draw_above_char(renderer, icon, char_screen.x, char_screen.y, progress, mirror_h);
        }
    }
}
