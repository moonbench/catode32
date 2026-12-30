//! A littermate at the park ([`crate::littermates`]): another cat our pet
//! can meet and play with, run on this device instead of over a playdate
//! link.
//!
//! It has a small mind of its own: it wanders, sits, grooms, lounges,
//! naps, sniffs about, meows and now and then has the zoomies, each
//! reported as the [`BehaviorId`] our pet's own version would be, so the
//! room treats it as it does a playdate guest (mirroring, answering
//! meows, sniffing when close, doing things together). Our pet is always
//! the host: it suggests what to do together and the park cat joins in
//! with its own part ([`TogetherPart`]).
//!
//! Nothing here touches our pet's stats; what our pet gets out of the
//! company comes from its own behaviors, as on a playdate.

use embedded_graphics::prelude::Point;
use heapless::String;

use crate::{
    assets::{accessories::AccessoryId, character::PoseId},
    behavior::BehaviorId,
    behaviors::{
        common,
        greeting::{self, GreetingSpot},
        together::{follow_up, TogetherPart},
    },
    context::{GameContext, PET_NAME_MAX},
    entities::{character::Character, visitor_cat::MotionSender},
    littermates::Littermate,
    rand,
    render::Renderer,
    social_msg::{PetId, TogetherMsg},
    together::{self, Activity, Partner, Plan},
    ui::bubble::BubbleIcon,
};

const WALK_SPEED: f32 = 18.0;
const WANDER_SPEED: f32 = 14.0;
const ZOOM_SPEED: f32 = 50.0;
/// How far off the end of the park it comes from and goes to.
const OFFSTAGE_PX: i32 = 30;
/// Close enough to our pet, having come over.
const NEAR_PX: i32 = 44;
/// Margin a zoom keeps from the park's ends.
const ZOOM_MARGIN: i32 = 20;
/// How long a meow shows its yell before it sits back.
const MEOW_YELL_S: f32 = 1.2;
/// Chance it answers our pet's meow, and how long it waits first.
const MEOW_REPLY_CHANCE: f32 = 0.4;
const MEOW_REPLY_MIN_S: f32 = 1.0;
const MEOW_REPLY_MAX_S: f32 = 4.0;
/// A groom swaps paw and leg this often.
const GROOM_SWAP_S: f32 = 3.0;

/// What it's up to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    /// Walking in from the end of the park.
    Arriving,
    Idle,
    Wander,
    Observe,
    Groom,
    Lounge,
    Nap,
    SniffGround,
    Meow,
    Zoom,
    /// Going over to our pet.
    Approach,
    /// Sniffing hello: walking to its spot, sniffing, then reacting.
    Greet,
    Together,
    /// Off home, out the end of the park.
    Leaving,
    /// Gone.
    Gone,
}

impl Act {
    /// The behavior our pet would be running doing the same.
    fn behavior(self) -> BehaviorId {
        match self {
            Act::Arriving | Act::Leaving | Act::Gone => BehaviorId::GoTo,
            Act::Idle => BehaviorId::Idle,
            Act::Wander | Act::Approach => BehaviorId::Meandering,
            Act::Observe => BehaviorId::Observing,
            Act::Groom => BehaviorId::SelfGrooming,
            Act::Lounge => BehaviorId::Lounging,
            Act::Nap => BehaviorId::Napping,
            Act::SniffGround => BehaviorId::Sniffing,
            Act::Meow => BehaviorId::Vocalizing,
            Act::Zoom => BehaviorId::Zoomies,
            Act::Greet => BehaviorId::Greeting,
            Act::Together => BehaviorId::Together,
        }
    }
}

/// Our pet, as the park cat sees it.
#[derive(Clone, Copy, Debug)]
pub struct Host {
    pub id: PetId,
    pub x: i32,
    pub vx: f32,
    pub behavior: BehaviorId,
    /// How well the two know each other, 0-1.
    pub friendship: f32,
}

impl Host {
    fn partner(&self) -> Partner {
        Partner { id: self.id, x: self.x, vx: self.vx, behavior: Some(self.behavior) }
    }
}

/// What happened this frame that the room should react to.
#[derive(Clone, Copy, Default, Debug)]
pub struct Events {
    /// It meowed: show it over it, and maybe our pet answers.
    pub meow: Option<BubbleIcon>,
    /// It turned down, or stopped, doing something together.
    pub stop_together: bool,
}

pub struct ParkCat {
    pub id: PetId,
    pub name: String<PET_NAME_MAX>,
    pub accessory: AccessoryId,
    pub character: Character,
    /// How outgoing and how playful it is, 0-100.
    sociability: f32,
    playfulness: f32,
    rng: u32,
    act: Act,
    /// Time in the current act, and how long it lasts.
    timer: f32,
    act_len: f32,
    walker_accum: f32,
    /// Where a walk is headed.
    target_x: i32,
    pose: PoseId,
    /// Greeting: where it stands, and whether it has got there.
    greet_spot: Option<GreetingSpot>,
    greet_sniffing: bool,
    greet_react_s: f32,
    together: Option<TogetherPart>,
    /// Zoom direction.
    dir: i32,
    /// Seconds until it answers our pet's meow; 0 when it won't.
    meow_reply_in: f32,
    /// Measures its walking speed, for our pet to chase.
    motion: MotionSender,
    /// It has said hello to our pet this time.
    pub greeted: bool,
    /// Seconds spent in our pet's company, for the friendship.
    pub play_time: f32,
}

impl ParkCat {
    /// `littermate` at `x` on the floor at `floor_y`. `arriving` has it
    /// walk in from there (off the end of the park, see
    /// [`Self::arrival_x`]); otherwise it's already at the park.
    pub fn new(littermate: &Littermate, ctx: &GameContext, x: i32, floor_y: i32, arriving: bool, rng: u32) -> Self {
        let mut character = Character::new(Point::new(x, floor_y));
        let mut rng = rng.max(1);
        character.reseed_anim(&mut rng);
        let mut cat = Self {
            id: littermate.id(),
            name: littermate.name.clone(),
            accessory: littermate.accessory,
            character,
            sociability: littermate.sociability(),
            playfulness: littermate.playfulness(),
            rng,
            act: Act::Idle,
            timer: 0.0,
            act_len: 0.0,
            walker_accum: 0.0,
            target_x: x,
            pose: PoseId::SittingSideNeutral,
            greet_spot: None,
            greet_sniffing: false,
            greet_react_s: 0.0,
            together: None,
            dir: 1,
            meow_reply_in: 0.0,
            motion: MotionSender::new(x),
            greeted: false,
            play_time: 0.0,
        };
        if arriving {
            // A little way into the park.
            cat.target_x = if x < ctx.scene_x_min { ctx.scene_x_min + 16 } else { ctx.scene_x_max - 16 };
            cat.set_act(Act::Arriving, 0.0);
        } else {
            cat.idle(2.0, 5.0);
        }
        cat
    }

    /// What it's doing, as our pet's behavior would be.
    pub fn behavior(&self) -> BehaviorId {
        self.act.behavior()
    }

    /// Here with our pet: arrived and not on its way out.
    pub fn present(&self) -> bool {
        !matches!(self.act, Act::Arriving | Act::Leaving | Act::Gone)
    }

    /// Walked out of the park.
    pub fn gone(&self) -> bool {
        self.act == Act::Gone
    }

    /// Its walking speed, px/s.
    pub fn vx(&self) -> f32 {
        self.motion.vx()
    }

    /// Head home, out the nearer end of the park.
    pub fn leave(&mut self, ctx: &GameContext) {
        if matches!(self.act, Act::Leaving | Act::Gone) {
            return;
        }
        let x = self.character.pos.x;
        self.target_x = if x - ctx.scene_x_min < ctx.scene_x_max - x {
            ctx.scene_x_min - OFFSTAGE_PX
        } else {
            ctx.scene_x_max + OFFSTAGE_PX
        };
        self.together = None;
        self.set_act(Act::Leaving, 0.0);
    }

    /// It was here when the player came back to the park (from a menu):
    /// it has already said hello.
    pub fn resume(&mut self) {
        self.greeted = true;
    }

    /// Ready to greet our pet: here, and close to it.
    pub fn wants_greeting(&self, host_x: i32) -> bool {
        !self.greeted
            && self.present()
            && !matches!(self.act, Act::Greet | Act::Together)
            && (self.character.pos.x - host_x).abs() <= NEAR_PX + 4
    }

    /// Our pet is greeting it: step to the matching spot, facing it, and
    /// sniff. `host_x` is where our pet is now; our pet takes the left on
    /// a tie.
    pub fn greet(&mut self, host_x: i32) {
        let spot = greeting::facing_spot(self.character.pos.x, host_x, false);
        self.greeted = true;
        self.together = None;
        self.greet_spot = Some(spot);
        self.greet_sniffing = false;
        self.set_act(Act::Greet, 0.0);
    }

    /// Our pet came close for a sniff: join in, unless busy.
    pub fn sniff(&mut self, host_x: i32) {
        if together::calm(self.behavior()) {
            self.greet(host_x);
        }
    }

    /// Our pet suggests (or calls off) doing something together. Returns
    /// true when it says no, or stops.
    pub fn hear_together(&mut self, msg: TogetherMsg, host: &Host) -> bool {
        match msg {
            TogetherMsg::Stop => {
                if self.act == Act::Together {
                    self.together = None;
                    self.idle(1.0, 3.0);
                }
                false
            }
            TogetherMsg::Start(pick) => {
                if together::busy(self.behavior()) || !self.present() {
                    return true;
                }
                let mut part = TogetherPart::new(Plan::for_role(&pick, false));
                let seed = rand::child_seed(&mut self.rng);
                // On vacation: no room to lead the way to.
                part.start(seed, self.energy(), &[], Some(host.partner()), &mut self.character);
                self.together = Some(part);
                self.set_act(Act::Together, 0.0);
                false
            }
        }
    }

    /// Our pet started doing `behavior`: maybe do the same.
    pub fn see_host(&mut self, behavior: BehaviorId) {
        if !self.present() || together::busy(self.behavior()) {
            return;
        }
        let roll = rand::rand_f32(&mut self.rng);
        match behavior {
            BehaviorId::Zoomies if self.playfulness > 45.0 && roll < 0.4 => self.zoom(),
            BehaviorId::Napping | BehaviorId::Sleeping if roll < 0.4 => self.set_act(Act::Nap, 15.0),
            BehaviorId::Lounging if roll < 0.35 => self.set_act(Act::Lounge, 12.0),
            BehaviorId::SelfGrooming if roll < 0.35 => self.set_act(Act::Groom, 8.0),
            BehaviorId::Sniffing if roll < 0.3 => self.set_act(Act::SniffGround, 4.0),
            _ => {}
        }
    }

    /// Our pet meowed: maybe answer after a moment.
    pub fn hear_meow(&mut self) {
        if self.meow_reply_in <= 0.0
            && self.present()
            && !matches!(self.act, Act::Nap | Act::Greet | Act::Together)
            && rand::rand_bool(&mut self.rng, MEOW_REPLY_CHANCE)
        {
            self.meow_reply_in = rand::rand_range_f32(&mut self.rng, MEOW_REPLY_MIN_S, MEOW_REPLY_MAX_S);
        }
    }

    /// One frame. `ctx` gives the park's bounds; nothing in it changes.
    pub fn update(&mut self, ctx: &GameContext, host: &Host, dt: f32) -> Events {
        let mut events = Events::default();
        self.timer += dt;
        if self.present() {
            self.play_time += dt;
        }
        if self.meow_reply_in > 0.0 {
            self.meow_reply_in -= dt;
            if self.meow_reply_in <= 0.0 && self.present() && !together::busy(self.behavior()) {
                events.meow = self.meow(host);
            }
        }
        match self.act {
            Act::Arriving | Act::Leaving => {
                self.pose = PoseId::WalkingSideNeutral;
                if self.walk_offstage(WALK_SPEED, dt) {
                    if self.act == Act::Leaving {
                        self.set_act(Act::Gone, 0.0);
                    } else {
                        self.set_act(Act::Approach, 0.0);
                    }
                }
            }
            Act::Gone => {}
            Act::Wander => {
                self.pose = PoseId::WalkingSideNeutral;
                if self.walk_to(ctx, self.target_x, WANDER_SPEED, dt) {
                    self.idle(2.0, 6.0);
                }
            }
            Act::Approach => {
                let side = if self.character.pos.x < host.x { -1 } else { 1 };
                let target = (host.x + side * NEAR_PX).clamp(ctx.scene_x_min, ctx.scene_x_max);
                self.pose = PoseId::WalkingSideNeutral;
                if self.walk_to(ctx, target, WALK_SPEED, dt) || self.timer > 20.0 {
                    self.face(host.x);
                    self.idle(3.0, 8.0);
                }
            }
            Act::Meow => {
                self.pose = if self.timer < MEOW_YELL_S {
                    PoseId::YellingForwardLiftAndYell
                } else {
                    PoseId::SittingForwardNeutral
                };
            }
            Act::Groom => {
                let swap = (self.timer / GROOM_SWAP_S) as u32 % 2 == 0;
                self.pose = if swap {
                    PoseId::SittingLickingSideLickingPaw
                } else {
                    PoseId::SittingLickingSideLickingLeg
                };
            }
            Act::Zoom => self.tick_zoom(ctx, dt),
            Act::Greet => self.tick_greet(ctx, host, dt),
            Act::Together => {
                let (energy, playfulness) = (self.energy(), self.playfulness);
                let done = match self.together.as_mut() {
                    Some(part) => {
                        part.tick(dt);
                        let done = part.update(ctx, host.partner(), energy, playfulness, &mut self.character, dt);
                        self.pose = part.pose();
                        done
                    }
                    None => true,
                };
                if done {
                    let after = self.together.take().map(|p| p.activity());
                    self.after_together(after);
                }
            }
            Act::Idle | Act::Observe | Act::Lounge | Act::Nap | Act::SniffGround => {}
        }
        // Timed acts end; the walking ones end on arrival.
        let timed = !matches!(
            self.act,
            Act::Arriving | Act::Leaving | Act::Gone | Act::Wander | Act::Approach | Act::Greet | Act::Together
        );
        if timed && self.timer >= self.act_len {
            events.meow = events.meow.or(self.choose_next(ctx, host));
        }
        self.character.eye_override = self.together.as_ref().and_then(|p| p.eye());
        self.character.set_pose(self.pose);
        self.character.animate(dt);
        let c = &self.character;
        let _ = self.motion.tick(c.pos.x, c.pose_id, c.mirror_h, dt);
        events
    }

    pub fn draw(&self, renderer: &mut Renderer, camera_x: i32) {
        self.character.draw(renderer, camera_x, Some(self.accessory));
    }

    fn energy(&self) -> f32 {
        // Lively in the day; a little less so the longer it's played.
        (70.0 - self.play_time / 30.0).max(30.0)
    }

    fn set_act(&mut self, act: Act, len: f32) {
        self.act = act;
        self.timer = 0.0;
        self.act_len = len;
        self.walker_accum = 0.0;
        self.pose = match act {
            Act::Idle => {
                let p = self.pick(&[PoseId::SittingSideNeutral, PoseId::SittingForwardContent, PoseId::StandingSideNeutral]);
                common::maybe_wrap_tail(&mut self.rng, p)
            }
            Act::Observe => {
                let p = self.pick(&[PoseId::SittingSideLookingDown, PoseId::LeaningForwardSideNeutral]);
                let p = common::vary_down(&mut self.rng, p);
                common::maybe_wrap_tail(&mut self.rng, p)
            }
            Act::Lounge => self.pick(&[PoseId::LayingSideNeutral, PoseId::LayingSideHappy]),
            Act::Nap => PoseId::SleepingSideModest,
            Act::SniffGround => {
                let p = self.pick(&[PoseId::LeaningForwardSideSniffing, PoseId::StandingSideSniffing]);
                common::vary_down(&mut self.rng, p)
            }
            Act::Groom => PoseId::SittingLickingSideLickingPaw,
            Act::Zoom => PoseId::RunningSideAngry,
            Act::Meow => PoseId::YellingForwardLiftAndYell,
            Act::Arriving | Act::Leaving | Act::Wander | Act::Approach | Act::Greet => PoseId::WalkingSideNeutral,
            Act::Together | Act::Gone => self.pose,
        };
    }

    fn pick(&mut self, poses: &[PoseId]) -> PoseId {
        poses[rand::rand_range_u32(&mut self.rng, 0, poses.len() as u32 - 1) as usize]
    }

    fn idle(&mut self, lo: f32, hi: f32) {
        let len = rand::rand_range_f32(&mut self.rng, lo, hi);
        self.set_act(Act::Idle, len);
    }

    fn zoom(&mut self) {
        self.dir = if rand::rand_bool(&mut self.rng, 0.5) { 1 } else { -1 };
        let len = rand::rand_range_f32(&mut self.rng, 4.0, 7.0);
        self.set_act(Act::Zoom, len);
    }

    fn face(&mut self, x: i32) {
        if x != self.character.pos.x {
            // `mirror_h` faces the natively-left sprite right.
            self.character.mirror_h = x > self.character.pos.x;
        }
    }

    /// Meow at our pet: a friendly sound once they're friends.
    fn meow(&mut self, host: &Host) -> Option<BubbleIcon> {
        self.face(host.x);
        self.set_act(Act::Meow, 2.5);
        let friendly = host.friendship >= greeting::FRIENDLY;
        let icons: &[BubbleIcon] = if friendly {
            &[BubbleIcon::Heart, BubbleIcon::Note, BubbleIcon::Star]
        } else {
            &[BubbleIcon::Note, BubbleIcon::Question, BubbleIcon::Exclaim]
        };
        Some(icons[rand::rand_range_u32(&mut self.rng, 0, icons.len() as u32 - 1) as usize])
    }

    /// Pick what to do next. Returns a meow when it picked one.
    fn choose_next(&mut self, ctx: &GameContext, host: &Host) -> Option<BubbleIcon> {
        let far = (self.character.pos.x - host.x).abs() > NEAR_PX + 16;
        // Hasn't said hello yet: go over to our pet and wait there.
        if !self.greeted {
            if far {
                self.set_act(Act::Approach, 0.0);
            } else {
                self.face(host.x);
                self.idle(2.0, 4.0);
            }
            return None;
        }
        let social = self.sociability / 50.0;
        let playful = self.playfulness / 50.0;
        let weights = [
            (Act::Wander, 3.0),
            (Act::Idle, 2.0),
            (Act::Observe, 2.0),
            (Act::Groom, 1.5),
            (Act::Lounge, 1.5),
            (Act::SniffGround, 2.0),
            (Act::Meow, 0.6 * social),
            (Act::Zoom, 0.4 * playful),
            (Act::Nap, 0.5),
            (Act::Approach, if far { 1.5 * social } else { 0.0 }),
        ];
        let total: f32 = weights.iter().map(|w| w.1).sum();
        let mut r = rand::rand_range_f32(&mut self.rng, 0.0, total);
        let mut act = Act::Idle;
        for (a, w) in weights {
            if w > 0.0 && r <= w {
                act = a;
                break;
            }
            r -= w;
        }
        match act {
            Act::Wander => {
                let lo = ctx.scene_x_min;
                let hi = ctx.scene_x_max.max(lo);
                self.target_x = rand::rand_range_u32(&mut self.rng, lo.max(0) as u32, hi.max(0) as u32) as i32;
                self.set_act(Act::Wander, 0.0);
            }
            Act::Meow => return self.meow(host),
            Act::Zoom => self.zoom(),
            Act::Approach => self.set_act(Act::Approach, 0.0),
            Act::Idle => self.idle(4.0, 10.0),
            other => {
                let (lo, hi) = match other {
                    Act::Observe => (4.0, 8.0),
                    Act::Groom => (6.0, 12.0),
                    Act::Lounge => (10.0, 20.0),
                    Act::Nap => (12.0, 30.0),
                    _ => (3.0, 6.0),
                };
                let len = rand::rand_range_f32(&mut self.rng, lo, hi);
                self.set_act(other, len);
            }
        }
        None
    }

    fn after_together(&mut self, activity: Option<Activity>) {
        // Settle into it, as our pet does.
        match activity.and_then(follow_up) {
            Some(crate::behavior::NextBehavior::SelfGrooming(_)) => self.set_act(Act::Groom, 8.0),
            Some(crate::behavior::NextBehavior::Lounging) => self.set_act(Act::Lounge, 15.0),
            Some(crate::behavior::NextBehavior::Napping) => self.set_act(Act::Nap, 20.0),
            _ => self.idle(2.0, 5.0),
        }
    }

    fn tick_zoom(&mut self, ctx: &GameContext, dt: f32) {
        self.pose = PoseId::RunningSideAngry;
        let (lo, hi) = (ctx.scene_x_min + ZOOM_MARGIN, ctx.scene_x_max - ZOOM_MARGIN);
        let target = if self.dir > 0 { hi } else { lo };
        common::step_walker_to(&mut self.character, ctx, target, ZOOM_SPEED, dt, &mut self.walker_accum);
        if self.character.pos.x <= lo {
            self.dir = 1;
        } else if self.character.pos.x >= hi {
            self.dir = -1;
        }
        self.character.mirror_h = self.dir > 0;
    }

    fn tick_greet(&mut self, ctx: &GameContext, host: &Host, dt: f32) {
        let Some(spot) = self.greet_spot else {
            self.idle(1.0, 2.0);
            return;
        };
        if !self.greet_sniffing {
            self.pose = PoseId::WalkingSideNeutral;
            let there = self.walk_to(ctx, spot.stand_x, greeting::WALK_SPEED, dt);
            if there || self.timer > 8.0 {
                self.face(spot.face_x);
                self.greet_sniffing = true;
                self.timer = 0.0;
                self.pose = PoseId::StandingSideSniffing;
            }
            return;
        }
        let friendly = host.friendship >= greeting::FRIENDLY;
        if self.timer < greeting::SNIFF_DURATION {
            self.pose = PoseId::StandingSideSniffing;
            self.greet_react_s = if friendly { greeting::CHEER_S * greeting::CHEERS as f32 } else { greeting::REACT_DURATION };
            return;
        }
        self.pose = if friendly { PoseId::SittingSideHappy } else { PoseId::SittingSideNeutral };
        if self.timer >= greeting::SNIFF_DURATION + self.greet_react_s {
            self.greet_spot = None;
            self.idle(2.0, 5.0);
        }
    }

    /// Walk within the park towards `x`; true once there.
    fn walk_to(&mut self, ctx: &GameContext, x: i32, speed: f32, dt: f32) -> bool {
        if common::distance_to(&self.character, x) <= 1 {
            return true;
        }
        common::step_walker_to(&mut self.character, ctx, x, speed, dt, &mut self.walker_accum);
        common::distance_to(&self.character, x) <= 1
    }

    /// Walk towards `target_x`, which may be off the end of the park
    /// (arriving or leaving); true once there.
    fn walk_offstage(&mut self, speed: f32, dt: f32) -> bool {
        let x = self.character.pos.x;
        let target = self.target_x;
        if x == target {
            return true;
        }
        self.walker_accum += speed * dt;
        let step = self.walker_accum as i32;
        self.walker_accum -= step as f32;
        let dir = (target - x).signum();
        let nx = x + dir * step.min((target - x).abs());
        self.character.pos.x = nx;
        self.character.mirror_h = dir > 0;
        nx == target
    }

    /// Where it arrives at: in from the end of the park further from
    /// `host_x`, off the edge.
    pub fn arrival_x(ctx: &GameContext, host_x: i32) -> i32 {
        if host_x - ctx.scene_x_min > ctx.scene_x_max - host_x {
            ctx.scene_x_min - OFFSTAGE_PX
        } else {
            ctx.scene_x_max + OFFSTAGE_PX
        }
    }

    /// Where it is when it's already at the park: a little way from
    /// `host_x`, in the park.
    pub fn waiting_x(ctx: &GameContext, host_x: i32, rng: &mut u32) -> i32 {
        let away = rand::rand_range_u32(rng, 70, 110) as i32;
        let x = if host_x - ctx.scene_x_min > ctx.scene_x_max - host_x { host_x - away } else { host_x + away };
        x.clamp(ctx.scene_x_min, ctx.scene_x_max)
    }
}
