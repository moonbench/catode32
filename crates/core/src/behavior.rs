use core::fmt;

use embedded_graphics::prelude::Point;

use crate::ui::bubble::BubbleIcon;
use crate::{
    assets::character::PoseId,
    behaviors::{self, auto_select, ActiveBehavior},
    context::{FoodItem, GameContext},
    entities::character::Character,
    environment::Layer,
    render::Renderer,
};

/// Where an Eating behavior was kicked off from. `Item` is player-fed food
/// (decremented from inventory at trigger time) and looks up the full
/// per-item FOOD_CONFIG. `CaughtSnack` is the post-hunt nibble that uses a
/// MOUSE_TOY sprite and a cut-down bonus table.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EatingSource {
    Item(FoodItem),
    CaughtSnack,
}

/// What startled the cat, which colours how it reacts
/// (see `behaviors::startled`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StartleCause {
    /// A jump at something, or nothing: real alarm makes an arch likelier.
    Ordinary,
    /// A lightning flash: mostly the shocked sit, now and then an arch.
    Thunder,
    /// Always the arch (the debug screen; later, a dog).
    Arch,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum BehaviorId {
    Idle,
    Sleeping,
    Napping,
    Stretching,
    Kneading,
    Lounging,
    Investigating,
    Observing,
    Chattering,
    Zoomies,
    Vocalizing,
    SelfGrooming,
    BeingGroomed,
    Hunting,
    GiftBringing,
    Pacing,
    Sulking,
    Mischief,
    Hiding,
    Training,
    Playing,
    Affection,
    Attention,
    Eating,
    Startled,
    Meandering,
    GoTo,
    Hearing,
    Greeting,
    Pawing,
    Sniffing,
    Climbing,
    Drinking,
    /// Something done with the other pet on a playdate.
    Together,
    /// The witch-moon easter egg: poof into the witch costume and back.
    Bewitched,
    /// Charge into the backyard's leaf pile.
    LeafDive,
    /// Bat at and chase the critters outside.
    CritterPlay,
    /// Ears back, jaw wide, eyes squeezed shut.
    Yawning,
    /// Snub, stomp off, flop down cross: after refusing the player while upset.
    StormingOff,
    /// Head tilt, thinking hard (the spinner), then a `!` or a `?`.
    Puzzled,
    /// Hop in the litterbox, sit a while, hop out.
    Litterbox,
    /// Look up and about at a noise overhead.
    LookingUp,
    /// In tears: only a cat in real misery (see `behaviors::crying`).
    Crying,
}

crate::enum_str_method! {
    BehaviorId::name;
    Idle          => "idle",
    Sleeping      => "sleeping",
    Napping       => "napping",
    Stretching    => "stretching",
    Kneading      => "kneading",
    Lounging      => "lounging",
    Investigating => "investigating",
    Observing     => "observing",
    Chattering    => "chattering",
    Zoomies       => "zoomies",
    Vocalizing    => "vocalizing",
    SelfGrooming  => "self_grooming",
    BeingGroomed  => "being_groomed",
    Hunting       => "hunting",
    GiftBringing  => "gift_bringing",
    Pacing        => "pacing",
    Sulking       => "sulking",
    Mischief      => "mischief",
    Hiding        => "hiding",
    Training      => "training",
    Playing       => "playing",
    Affection     => "affection",
    Attention     => "attention",
    Eating        => "eating",
    Startled      => "startled",
    Meandering    => "meandering",
    GoTo          => "go_to",
    Hearing       => "hearing",
    Greeting      => "greeting",
    Pawing        => "pawing",
    Sniffing      => "sniffing",
    Climbing      => "climbing",
    Drinking      => "drinking",
    Together      => "together",
    Bewitched     => "bewitched",
    LeafDive      => "leaf_dive",
    CritterPlay   => "critter_play",
    Yawning       => "yawning",
    StormingOff   => "storming_off",
    Puzzled       => "puzzled",
    Litterbox     => "litterbox",
    LookingUp     => "looking_up",
    Crying        => "crying",
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BehaviorState {
    Running,
    Completed,
}

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayVariant {
    Ball,
    String,
    Feather,
    Mouse,
    Hand,
    Laser,
    Bubbles,
    FeatherBall,
}

impl PlayVariant {
    /// The inventory toy this play variant uses, or `None` for `Hand`.
    pub const fn to_toy_variant(self) -> Option<crate::context::ToyVariant> {
        use crate::context::ToyVariant;
        match self {
            PlayVariant::String => Some(ToyVariant::String_),
            PlayVariant::Feather => Some(ToyVariant::Feather),
            PlayVariant::Mouse => Some(ToyVariant::Mouse),
            PlayVariant::Ball => Some(ToyVariant::Ball),
            PlayVariant::Bubbles => Some(ToyVariant::Bubbles),
            PlayVariant::Laser => Some(ToyVariant::Laser),
            PlayVariant::FeatherBall => Some(ToyVariant::FeatherBall),
            PlayVariant::Hand => None,
        }
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AffectionVariant {
    Kiss,
    Pets,
    Scratching,
    ChinScratch,
}

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttentionVariant {
    Psst,
    PointBird,
    Talk,
    Sing,
    SlowBlink,
}

/// What the player is doing, shown over the whole scene rather than by the
/// cat (`Behavior::player_view`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PlayerView {
    Nothing,
    /// Saying (or singing) something: a bubble in a corner of the screen,
    /// `elapsed` seconds into it.
    Says { icon: BubbleIcon, elapsed: f32 },
    /// Blinking: how far shut the eyelids are, 0..1.
    Blink(f32),
}

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrainingKind {
    Intelligence,
    Behavior,
    Fitness,
    Sociability,
}

/// What a yawn leads into.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum YawnThen {
    /// It chose to yawn (tired, or late): it may go to bed or stretch next.
    Auto,
    /// Just woke: a stretch follows.
    Stretch,
    /// After a stretch: nothing in particular.
    Nothing,
}

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GiftKind {
    Fish,
    Mouse,
}

/// What a behavior wants to chain to on natural completion. The manager turns
/// `None` into auto-select, and unknown variants into Idle.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub enum NextBehavior {
    Idle,
    Sleeping,
    Napping,
    Stretching,
    Kneading,
    Lounging,
    Investigating,
    Observing,
    Chattering,
    Zoomies,
    Vocalizing,
    /// bool: after_meal (post-eating wash; always uses the paw-licking pose).
    SelfGrooming(bool),
    Hunting,
    Pacing,
    Sulking,
    Mischief,
    Pawing,
    Sniffing,
    Hiding,
    Meandering,
    Hearing(Option<&'static str>),
    Startled(StartleCause),
    Greeting,
    /// bool: self_initiated (cat chose to play; never rejects its own toy).
    Playing(PlayVariant, bool),
    Affection(AffectionVariant),
    Attention(AttentionVariant),
    BeingGroomed,
    Eating(EatingSource),
    GiftBringing(GiftKind),
    Training(TrainingKind),
    GoTo(GoToParams),
    /// bool: up (onto one of `ctx.perches`) or back down to the floor.
    Climbing(bool),
    /// Walk to the scene's water bowl and lap at it.
    Drinking,
    /// Our part in something done with the other pet on a playdate.
    Together(crate::together::Plan),
    /// Poof into the witch costume for a while (see `behaviors::bewitched`).
    Bewitched,
    /// Dive into the backyard's leaf pile (see `behaviors::leaf_dive`).
    LeafDive,
    /// Bat at and chase a critter (see `behaviors::critter_play`).
    CritterPlay,
    /// A yawn, and what it leads into (see `behaviors::yawning`).
    Yawning(YawnThen),
    /// Stomp off after refusing the player (see `behaviors::storming_off`).
    StormingOff,
    /// Think hard about something (see `behaviors::puzzled`).
    Puzzled,
    /// Use the litterbox (see `behaviors::litterbox`).
    Litterbox,
    /// Hear something up there (see `behaviors::looking_up`).
    LookingUp,
    /// Break down in tears (see `behaviors::crying`).
    Crying,
}

impl NextBehavior {
    pub fn id(&self) -> BehaviorId {
        match self {
            NextBehavior::Idle => BehaviorId::Idle,
            NextBehavior::Sleeping => BehaviorId::Sleeping,
            NextBehavior::Napping => BehaviorId::Napping,
            NextBehavior::Stretching => BehaviorId::Stretching,
            NextBehavior::Kneading => BehaviorId::Kneading,
            NextBehavior::Lounging => BehaviorId::Lounging,
            NextBehavior::Investigating => BehaviorId::Investigating,
            NextBehavior::Observing => BehaviorId::Observing,
            NextBehavior::Chattering => BehaviorId::Chattering,
            NextBehavior::Zoomies => BehaviorId::Zoomies,
            NextBehavior::Vocalizing => BehaviorId::Vocalizing,
            NextBehavior::SelfGrooming(_) => BehaviorId::SelfGrooming,
            NextBehavior::Hunting => BehaviorId::Hunting,
            NextBehavior::Pacing => BehaviorId::Pacing,
            NextBehavior::Sulking => BehaviorId::Sulking,
            NextBehavior::Mischief => BehaviorId::Mischief,
            NextBehavior::Pawing => BehaviorId::Pawing,
            NextBehavior::Sniffing => BehaviorId::Sniffing,
            NextBehavior::Hiding => BehaviorId::Hiding,
            NextBehavior::Meandering => BehaviorId::Meandering,
            NextBehavior::Hearing(_) => BehaviorId::Hearing,
            NextBehavior::Startled(_) => BehaviorId::Startled,
            NextBehavior::Greeting => BehaviorId::Greeting,
            NextBehavior::Playing(..) => BehaviorId::Playing,
            NextBehavior::Affection(_) => BehaviorId::Affection,
            NextBehavior::Attention(_) => BehaviorId::Attention,
            NextBehavior::BeingGroomed => BehaviorId::BeingGroomed,
            NextBehavior::Eating(_) => BehaviorId::Eating,
            NextBehavior::GiftBringing(_) => BehaviorId::GiftBringing,
            NextBehavior::Training(_) => BehaviorId::Training,
            NextBehavior::GoTo(_) => BehaviorId::GoTo,
            NextBehavior::Climbing(_) => BehaviorId::Climbing,
            NextBehavior::Drinking => BehaviorId::Drinking,
            NextBehavior::Together(_) => BehaviorId::Together,
            NextBehavior::Bewitched => BehaviorId::Bewitched,
            NextBehavior::LeafDive => BehaviorId::LeafDive,
            NextBehavior::CritterPlay => BehaviorId::CritterPlay,
            NextBehavior::Yawning(_) => BehaviorId::Yawning,
            NextBehavior::StormingOff => BehaviorId::StormingOff,
            NextBehavior::Puzzled => BehaviorId::Puzzled,
            NextBehavior::Litterbox => BehaviorId::Litterbox,
            NextBehavior::LookingUp => BehaviorId::LookingUp,
            NextBehavior::Crying => BehaviorId::Crying,
        }
    }
}

/// For the log: what it's about to do, and with what.
impl fmt::Display for NextBehavior {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NextBehavior::Eating(EatingSource::Item(food)) => write!(f, "eating {:?}", food),
            NextBehavior::Eating(EatingSource::CaughtSnack) => f.write_str("eating what it caught"),
            NextBehavior::Training(kind) => write!(f, "training {:?}", kind),
            NextBehavior::Playing(toy, by_itself) => {
                write!(f, "playing with {:?}{}", toy, if *by_itself { " (by itself)" } else { "" })
            }
            NextBehavior::Affection(v) => write!(f, "affection: {:?}", v),
            NextBehavior::Attention(v) => write!(f, "attention: {:?}", v),
            NextBehavior::Startled(cause) => write!(f, "startled: {:?}", cause),
            NextBehavior::GiftBringing(gift) => write!(f, "bringing a gift: {:?}", gift),
            NextBehavior::Hearing(Some(icon)) => write!(f, "hearing the other pet: {}", icon),
            NextBehavior::Together(plan) => {
                write!(f, "together: {:?}, {}", plan.activity, if plan.lead { "leading" } else { "following" })
            }
            NextBehavior::SelfGrooming(true) => f.write_str("washing after a meal"),
            NextBehavior::Climbing(up) => f.write_str(if *up { "hopping up" } else { "hopping down" }),
            NextBehavior::GoTo(p) => {
                match p.pending_scene {
                    Some(room) => write!(f, "walking to {:?}", room)?,
                    None => write!(f, "walking to x={}", p.target_x)?,
                }
                match p.then {
                    Some(then) => write!(f, ", then {}", then.into_next()),
                    None => Ok(()),
                }
            }
            _ => f.write_str(self.id().name()),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GoToParams {
    pub target_x: i32,
    pub speed: f32,
    pub pending_scene: Option<crate::scene::SceneId>,
    pub then: Option<GoToThen>,
}

/// A limited set of behaviors go_to can chain into on arrival. Kept flat so
/// `NextBehavior` doesn't need to be recursive.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub enum GoToThen {
    Sleeping,
    Napping,
    Lounging,
    Idle,
}

impl GoToThen {
    pub fn into_next(self) -> NextBehavior {
        match self {
            GoToThen::Sleeping => NextBehavior::Sleeping,
            GoToThen::Napping => NextBehavior::Napping,
            GoToThen::Lounging => NextBehavior::Lounging,
            GoToThen::Idle => NextBehavior::Idle,
        }
    }
}

#[allow(dead_code)]
pub trait Behavior {
    fn id(&self) -> BehaviorId;

    fn name(&self) -> &'static str {
        self.id().name()
    }

    fn progress(&self) -> f32;
    fn pose(&self) -> PoseId;

    fn enter(&mut self, _ctx: &mut GameContext, _character: &mut Character) {}
    fn update(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) -> BehaviorState;
    fn exit(&mut self, _ctx: &mut GameContext, _completed: bool) {}

    fn apply_completion_bonus(&self, _ctx: &mut GameContext, _progress: f32) {}
    /// The toy or food this behaviour is about, if any (`spirit::habits`
    /// learns likings from it).
    fn subject(&self) -> Option<crate::spirit::habits::Subject> {
        None
    }

    fn next(&self, _ctx: &GameContext) -> Option<NextBehavior> {
        None
    }

    /// Optional draw hook for particles, bubbles, item sprites, etc.
    /// `char_screen` is the on-screen character anchor; `mirror_h` matches the
    /// character so behavior visuals stay aligned with the pose.
    fn draw(
        &self,
        _renderer: &mut Renderer,
        _ctx: &GameContext,
        _char_screen: Point,
        _mirror_h: bool,
    ) {
    }

    /// What to show of the player during this behavior.
    fn player_view(&self) -> PlayerView {
        PlayerView::Nothing
    }

    /// Lets a behavior force a specific eye frame (eye-tracking a toy,
    /// a yawn timing the yell's mouth).
    fn eye_frame_override(&self) -> Option<usize> {
        None
    }

    /// Wind down quickly on wake-from-sleep. Only sleeping / napping override.
    /// Implementations may consult / clear `ctx.pending_wake_greeting` to honor
    /// or veto the wake transition based on the cat's state.
    fn mark_almost_done(&mut self, _ctx: &mut GameContext) {}

    /// The cat won't have what the player offered (petting, grooming).
    fn refused(&self) -> bool {
        false
    }

    /// Picked back up after being petted or groomed through it. A sleeping
    /// cat may wake.
    fn petted_awake(&mut self, _ctx: &mut GameContext) {}

    /// True if this behavior steals the d-pad while it's running. The location
    /// scene uses this to suppress camera panning so the player can steer the
    /// active toy instead. Only PlayingBehavior overrides today.
    fn captures_dpad(&self) -> bool {
        false
    }

    /// A spot on another layer, as (layer, that layer's world-x), to hold
    /// the cat at while this behavior runs. The location scene re-pins the
    /// cat there every frame, so it stays lined up with something drawn on
    /// that layer (the kitchen's water bowl) as the layers scroll at their
    /// own speeds.
    fn pin(&self) -> Option<(Layer, i32)> {
        None
    }
}

pub struct BehaviorManager {
    current: ActiveBehavior,
    started: bool,
    /// Sickness accrued from exposure/neglect but not yet applied to ctx.
    sickness_pending: f32,
    /// Metabolism drained but not yet applied to ctx.
    metabolism: crate::needs::Pending,
    /// What to start once the current hop onto or off the furniture lands.
    after_climb: Option<NextBehavior>,
    /// The behaviour about to start is what a walk was for (`GoToThen`):
    /// it happens where the walk ended, with no detour to the bed, the
    /// furniture or a favourite spot.
    arrived: bool,
    /// The rest the cat is being petted or groomed through, to carry on
    /// with afterwards.
    held: Option<Held>,
}

/// A rest set aside while the player pets or grooms the cat, with its
/// habits episode.
struct Held {
    rest: Rest,
    episode: Option<crate::spirit::habits::Episode>,
}

impl Held {
    /// The rest won't be resumed: end it, paying its partial reward.
    fn abort(self, ctx: &mut GameContext) {
        let running = crate::spirit::habits::set_aside(ctx);
        crate::spirit::habits::put_back(ctx, self.episode);
        abort_behavior(&mut self.rest.into_active(), ctx);
        crate::spirit::habits::put_back(ctx, running);
    }
}

/// The rests the cat can be petted or groomed through. Not a whole
/// `ActiveBehavior`, which is as big as the biggest behaviour.
enum Rest {
    Sleeping(behaviors::SleepingBehavior),
    Napping(behaviors::NappingBehavior),
    Lounging(behaviors::LoungingBehavior),
    Kneading(behaviors::KneadingBehavior),
}

impl Rest {
    /// Take the rest out of `current`, leaving a fresh one there to be
    /// replaced. `None` if it's doing something else.
    fn take(current: &mut ActiveBehavior) -> Option<Self> {
        use core::mem::replace;
        Some(match current {
            ActiveBehavior::Sleeping(b) => Rest::Sleeping(replace(b, behaviors::SleepingBehavior::new())),
            ActiveBehavior::Napping(b) => Rest::Napping(replace(b, behaviors::NappingBehavior::new())),
            ActiveBehavior::Lounging(b) => Rest::Lounging(replace(b, behaviors::LoungingBehavior::new())),
            ActiveBehavior::Kneading(b) => Rest::Kneading(replace(b, behaviors::KneadingBehavior::new())),
            _ => return None,
        })
    }

    fn into_active(self) -> ActiveBehavior {
        match self {
            Rest::Sleeping(b) => ActiveBehavior::Sleeping(b),
            Rest::Napping(b) => ActiveBehavior::Napping(b),
            Rest::Lounging(b) => ActiveBehavior::Lounging(b),
            Rest::Kneading(b) => ActiveBehavior::Kneading(b),
        }
    }
}

#[allow(dead_code)]
impl BehaviorManager {
    pub fn new() -> Self {
        Self {
            current: ActiveBehavior::from_next(NextBehavior::Idle),
            started: false,
            sickness_pending: 0.0,
            metabolism: crate::needs::Pending::default(),
            after_climb: None,
            arrived: false,
            held: None,
        }
    }

    pub fn start(&mut self, ctx: &mut GameContext, character: &mut Character) {
        self.started = true;
        let name = self.current.as_dyn().name();
        ctx.current_behavior_name = Some(name);
        crate::spirit::habits::begin(ctx, self.current.as_dyn().id());
        self.current.as_dyn_mut().enter(ctx, character);
    }

    pub fn update(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) {
        if !self.started {
            self.start(ctx, character);
        }
        self.accumulate_sickness(ctx, dt);
        self.metabolize(ctx, dt);
        crate::care_memory::tick(ctx, dt);
        let state = self.current.as_dyn_mut().update(ctx, character, dt);
        if state == BehaviorState::Completed {
            self.advance(ctx, character, true);
        }
    }

    /// Accrue sickness over real time spent exposed to bad weather or neglect.
    /// Rested time (sleeping / napping) doesn't count. Applied in small steps
    /// rather than every frame.
    fn accumulate_sickness(&mut self, ctx: &mut GameContext, dt: f32) {
        if ctx.fullness < crate::needs::HUNGER_SICK_BELOW {
            ctx.starving_secs += dt;
        } else {
            ctx.starving_secs = 0.0;
        }
        if matches!(self.current_id(), BehaviorId::Sleeping | BehaviorId::Napping) {
            return;
        }
        use crate::needs::*;
        let outdoor = crate::behaviors::common::is_outdoor(ctx.last_main_scene);
        let mut per_min = weather_sick_per_min(ctx.weather, outdoor, ctx.vaccinated());
        let bad_weather = per_min > 0.0;
        // Hunger starts it; dirt, loneliness, and bad weather make it worse.
        let below = |v: f32, t: f32| ((t - v) / t).clamp(0.0, 1.0);
        let hunger = if ctx.starving_secs >= STARVING_DELAY_H * 3600.0 {
            below(ctx.fullness, HUNGER_SICK_BELOW)
        } else {
            0.0
        };
        if hunger > 0.0 {
            let mut mult = 1.0;
            mult += DIRTY_SICK_MULT * below(ctx.cleanliness, DIRTY_SICK_BELOW);
            mult += LONELY_SICK_MULT * below(ctx.affection, LONELY_SICK_BELOW);
            if bad_weather {
                mult += BAD_WEATHER_SICK_MULT;
            }
            per_min += STARVING_SICK_PER_MIN * hunger * mult;
        }
        per_min += litterbox_neglect(ctx).sick_per_min;
        if per_min <= 0.0 {
            return;
        }
        self.sickness_pending += per_min * dt / 60.0;
        if self.sickness_pending >= SICK_APPLY_STEP {
            let delta = self.sickness_pending;
            self.sickness_pending = 0.0;
            let was = ctx.sickness;
            ctx.sickness = (was + delta).min(10.0);
            ctx.recompute_health();
            crate::needs::log_sickness(was, ctx.sickness);
        }
    }

    /// Steady fullness and cleanliness drain over real time, awake or asleep
    /// (and comfort, near a neglected litterbox).
    fn metabolize(&mut self, ctx: &mut GameContext, dt: f32) {
        use crate::needs::*;
        use crate::context::StatId;
        let smell = litterbox_neglect(ctx);
        let m = &mut self.metabolism;
        m.comfort += smell.comfort_per_hour * dt / 3600.0;
        m.fullness += FULLNESS_PER_HOUR * dt / 3600.0;
        m.cleanliness += (CLEANLINESS_PER_HOUR + smell.cleanliness_per_hour) * dt / 3600.0;
        if m.fullness.max(m.cleanliness).max(m.comfort) < METABOLISM_STEP {
            return;
        }
        let changes = [
            (StatId::Fullness, -core::mem::take(&mut m.fullness)),
            (StatId::Cleanliness, -core::mem::take(&mut m.cleanliness)),
            (StatId::Comfort, -core::mem::take(&mut m.comfort)),
        ];
        ctx.apply_stat_changes_from(&changes, StatSource::Body);
    }

    /// Player-initiated trigger. Interrupts the current behavior.
    pub fn trigger(
        &mut self,
        next: NextBehavior,
        ctx: &mut GameContext,
        character: &mut Character,
    ) {
        if matches!(next.id(), BehaviorId::Affection | BehaviorId::BeingGroomed) {
            return self.care(next, ctx, character);
        }
        self.abort_current(ctx);
        self.after_climb = None;
        ctx.spirit.habits.next_by_player = true;
        self.swap_to(next, ctx, character);
    }

    /// Pet or groom the cat where and as it is. A rest is set aside to
    /// carry on with afterwards, unless the cat won't have it.
    fn care(&mut self, next: NextBehavior, ctx: &mut GameContext, character: &mut Character) {
        if let Some(rest) = Rest::take(&mut self.current) {
            self.held = Some(Held { rest, episode: crate::spirit::habits::set_aside(ctx) });
        } else {
            self.abort_current_only(ctx);
        }
        self.after_climb = None;
        ctx.spirit.habits.next_by_player = true;
        if !ctx.in_cat_bed {
            character.draw_y_offset = 0;
        }
        self.start_next(next, ctx, character);
        if self.current.as_dyn().refused() {
            self.drop_held(ctx);
        }
    }

    /// Carry on with the rest the cat was petted or groomed through.
    fn resume_held(&mut self, held: Held, ctx: &mut GameContext) {
        self.current = held.rest.into_active();
        crate::spirit::habits::put_back(ctx, held.episode);
        let name = self.current.as_dyn().name();
        ctx.current_behavior_name = Some(name);
        log!(Cat, "back to {}", name);
        self.current.as_dyn_mut().petted_awake(ctx);
    }

    fn drop_held(&mut self, ctx: &mut GameContext) {
        if let Some(held) = self.held.take() {
            held.abort(ctx);
        }
    }

    /// Break off for something that happened to the cat (thunder), not
    /// something the player did: like `trigger`, but the habits don't count
    /// it as the player's doing.
    pub fn react(&mut self, next: NextBehavior, ctx: &mut GameContext, character: &mut Character) {
        self.abort_current(ctx);
        self.after_climb = None;
        self.swap_to(next, ctx, character);
    }

    /// Skip the current behavior (debug / dev hook). Falls back to auto-select.
    pub fn skip(&mut self, ctx: &mut GameContext, character: &mut Character) {
        self.abort_current(ctx);
        self.after_climb = None;
        let next = auto_select(ctx);
        self.swap_to(next, ctx, character);
    }

    /// The scene is going away (room change, tool, minigame): pay out the
    /// running behavior's partial reward. Safe to call more than once.
    pub fn leave(&mut self, ctx: &mut GameContext) {
        if !self.started {
            return;
        }
        self.abort_current(ctx);
        self.started = false;
        self.after_climb = None;
        self.current = ActiveBehavior::from_next(NextBehavior::Idle);
    }

    /// Cut the current behavior short, paying out a share of its reward
    /// along `partial_reward_scale`, and any rest it was holding up too.
    fn abort_current(&mut self, ctx: &mut GameContext) {
        self.abort_current_only(ctx);
        self.drop_held(ctx);
    }

    fn abort_current_only(&mut self, ctx: &mut GameContext) {
        abort_behavior(&mut self.current, ctx);
    }

    /// The player stepped out of the room for a moment: move the running
    /// behavior (and what it was chaining into) into `slot` without ending
    /// it or paying anything out. Leaves the manager unstarted, so the
    /// scene's `leave` on exit does nothing.
    pub fn suspend_into(&mut self, slot: &mut SuspendedBehavior) {
        core::mem::swap(&mut self.current, &mut slot.current);
        slot.after_climb = self.after_climb.take();
        slot.held = self.held.take();
        slot.sickness_pending = core::mem::take(&mut self.sickness_pending);
        slot.metabolism = core::mem::take(&mut self.metabolism);
        self.started = false;
    }

    /// Pick a suspended behavior back up where it left off. Whatever the
    /// manager was running (the Idle a fresh scene starts with) is ended
    /// without a reward. The resumed behavior isn't entered again.
    pub fn resume_from(&mut self, slot: &mut SuspendedBehavior, ctx: &mut GameContext) {
        core::mem::swap(&mut self.current, &mut slot.current);
        slot.current.as_dyn_mut().exit(ctx, false);
        self.after_climb = slot.after_climb.take();
        self.held = slot.held.take();
        self.sickness_pending = core::mem::take(&mut slot.sickness_pending);
        self.metabolism = core::mem::take(&mut slot.metabolism);
        self.started = true;
        let name = self.current.as_dyn().name();
        ctx.current_behavior_name = Some(name);
        log!(Cat, "back to {}", name);
    }

    pub fn mark_almost_done(&mut self, ctx: &mut GameContext) {
        self.current.as_dyn_mut().mark_almost_done(ctx);
    }

    pub fn current_id(&self) -> BehaviorId {
        self.current.as_dyn().id()
    }

    pub fn current_name(&self) -> &'static str {
        self.current.as_dyn().name()
    }

    pub fn current_progress(&self) -> f32 {
        self.current.as_dyn().progress()
    }

    pub fn current_pose(&self) -> PoseId {
        self.current.as_dyn().pose()
    }

    pub fn current_eye_frame_override(&self) -> Option<usize> {
        self.current.as_dyn().eye_frame_override()
    }

    pub fn player_view(&self) -> PlayerView {
        self.current.as_dyn().player_view()
    }

    pub fn current_captures_dpad(&self) -> bool {
        self.current.as_dyn().captures_dpad()
    }

    pub fn current_pin(&self) -> Option<(Layer, i32)> {
        self.current.as_dyn().pin()
    }

    pub fn draw_overlay(
        &self,
        renderer: &mut Renderer,
        ctx: &GameContext,
        char_screen: Point,
        mirror_h: bool,
    ) {
        self.current
            .as_dyn()
            .draw(renderer, ctx, char_screen, mirror_h);
    }

    fn advance(&mut self, ctx: &mut GameContext, character: &mut Character, completed: bool) {
        let id = self.current.as_dyn().id();
        // A hop isn't a behavior of its own: no history or bonuses, just
        // start whatever it was clearing the way for.
        if id == BehaviorId::Climbing {
            self.current.as_dyn_mut().exit(ctx, completed);
            let next = match self.after_climb.take() {
                Some(n) => n,
                None => auto_select(ctx),
            };
            self.swap_to(next, ctx, character);
            return;
        }
        let progress = self.current.as_dyn().progress();
        let subject = self.current.as_dyn().subject();
        crate::spirit::habits::end(ctx, id, subject, completed, Some(character.pos.x));
        // Caught outside in bad weather: head for shelter, overriding any chain.
        let shelter = if completed && id != BehaviorId::GoTo && ctx.pending_scene.is_none() {
            crate::behaviors::common::shelter_exit(ctx)
        } else {
            None
        };
        let chained = if shelter.is_some() {
            shelter
        } else if completed {
            self.current.as_dyn().next(ctx).filter(|n| {
                let next_id = ActiveBehavior::from_next(n.clone()).as_dyn().id();
                !crate::behaviors::common::sick_blocks(next_id, ctx)
            })
        } else {
            None
        };
        self.current.as_dyn_mut().exit(ctx, completed);
        if completed {
            ctx.record_behavior(id);
            self.current.as_dyn().apply_completion_bonus(ctx, progress);
            if let Some(n) = ctx.post_meal_groom_in.as_mut() {
                *n = n.saturating_sub(1);
            }
        }

        if let Some(held) = self.held.take() {
            if shelter.is_none() {
                return self.resume_held(held, ctx);
            }
            held.abort(ctx);
        }

        self.arrived = id == BehaviorId::GoTo && completed && chained.is_some();
        let next = if let Some(n) = chained {
            n
        } else if completed {
            // Wake-from-sleep greeting takes precedence over auto-select.
            if ctx.pending_wake_greeting {
                ctx.pending_wake_greeting = false;
                if let Some(g) = wake_greeting(ctx) {
                    log!(Pick, "greeting the player");
                    g
                } else {
                    auto_select(ctx)
                }
            } else if core::mem::take(&mut ctx.pending_scan_sniff)
                && !crate::behaviors::common::sick_blocks(BehaviorId::Sniffing, ctx)
            {
                // Somewhere surprisingly new is worth more than a sniff.
                if ctx.spirit.affect.interest >= 0.35
                    && ctx.curiosity >= 40.0
                    && !crate::behaviors::common::sick_blocks(BehaviorId::Investigating, ctx)
                {
                    log!(Pick, "investigating the new smells in the air (scan)");
                    NextBehavior::Investigating
                } else {
                    log!(Pick, "sniffing the air (scan)");
                    NextBehavior::Sniffing
                }
            } else if let Some(g) = crate::behaviors::self_grooming::post_meal_groom(ctx) {
                g
            } else {
                auto_select(ctx)
            }
        } else {
            auto_select(ctx)
        };

        self.swap_to(next, ctx, character);
    }

    fn swap_to(
        &mut self,
        next: NextBehavior,
        ctx: &mut GameContext,
        character: &mut Character,
    ) {
        ctx.in_cat_bed = false;
        character.draw_y_offset = 0;
        let next = crate::behaviors::common::sleep_elsewhere(next, ctx);
        // Just walked here for this: settle where the walk ended.
        if core::mem::take(&mut self.arrived) {
            return self.start_next(next, ctx, character);
        }
        // Already up on the furniture is as good as the cat bed.
        let next = if ctx.perch.is_some() {
            next
        } else {
            maybe_redirect_to_bed(next, ctx, character)
        };
        let next = self.route_via_perch(next, ctx, character);
        // Its favourite spot only when the bed and the furniture have had
        // their chance: a spot never keeps them unused.
        let next = crate::spirit::habits::maybe_go_to_spot(next, ctx, character.pos.x);
        self.start_next(next, ctx, character);
    }

    fn start_next(
        &mut self,
        next: NextBehavior,
        ctx: &mut GameContext,
        character: &mut Character,
    ) {
        ctx.was_crying = self.current_id() == BehaviorId::Crying;
        self.current = ActiveBehavior::from_next(next);
        let id = self.current.as_dyn().id();
        if matches!(id, BehaviorId::Sleeping | BehaviorId::Napping) && ctx.perch.is_none() {
            if let Some(bx) = ctx.cat_bed_x {
                if (character.pos.x - bx).abs() < 8 {
                    ctx.in_cat_bed = true;
                    character.draw_y_offset = crate::behaviors::common::bed_lift(ctx);
                }
            }
        }
        let name = self.current.as_dyn().name();
        ctx.current_behavior_name = Some(name);
        log!(Cat, "{}", next);
        crate::spirit::habits::begin(ctx, id);
        self.current.as_dyn_mut().enter(ctx, character);
    }
}

/// A behavior set aside while the player is out of the room (see
/// `BehaviorManager::suspend_into`). Holds the behavior itself plus the
/// manager's bookkeeping that would otherwise be lost with the scene.
pub struct SuspendedBehavior {
    current: ActiveBehavior,
    after_climb: Option<NextBehavior>,
    held: Option<Held>,
    sickness_pending: f32,
    metabolism: crate::needs::Pending,
}

impl SuspendedBehavior {
    pub fn new() -> Self {
        Self {
            current: ActiveBehavior::from_next(NextBehavior::Idle),
            after_climb: None,
            held: None,
            sickness_pending: 0.0,
            metabolism: crate::needs::Pending::default(),
        }
    }

    pub fn id(&self) -> BehaviorId {
        self.current.as_dyn().id()
    }

    pub fn progress(&self) -> f32 {
        self.current.as_dyn().progress()
    }

    /// The behavior won't be resumed: end it the way leaving the room
    /// used to, paying its partial reward. The manager's drain
    /// accumulators are below their apply step and are dropped, as they
    /// are when a scene is rebuilt.
    pub fn abort(&mut self, ctx: &mut GameContext) {
        abort_behavior(&mut self.current, ctx);
        if let Some(held) = self.held.take() {
            held.abort(ctx);
        }
        self.after_climb = None;
        self.sickness_pending = 0.0;
        self.metabolism = crate::needs::Pending::default();
    }
}

/// End `b` early, paying out a share of its reward along
/// `partial_reward_scale`.
fn abort_behavior(b: &mut ActiveBehavior, ctx: &mut GameContext) {
    let id = b.as_dyn().id();
    let progress = b.as_dyn().progress();
    crate::spirit::habits::end(ctx, id, b.as_dyn().subject(), false, None);
    b.as_dyn_mut().exit(ctx, false);
    if id == BehaviorId::Climbing {
        return;
    }
    let scale = partial_reward_scale(progress);
    if scale > 0.0 {
        log!(
            Cat, "{} cut short at {:.0}% ({:.0}% of its reward)",
            id.name(),
            progress * 100.0,
            scale * 100.0
        );
        b.as_dyn().apply_completion_bonus(ctx, scale);
    }
}

impl BehaviorManager {
    /// Hop down before anything that moves around, and sometimes hop up
    /// before something settled. The hop runs first and `next` is kept in
    /// `after_climb` for when it lands.
    fn route_via_perch(
        &mut self,
        next: NextBehavior,
        ctx: &mut GameContext,
        character: &Character,
    ) -> NextBehavior {
        use crate::behaviors::climbing::{climb_chance, is_snug, perch_safe, perch_suits, snug_safe};
        let id = next.id();
        if id == BehaviorId::Climbing {
            return next;
        }
        if ctx.perch.is_some() {
            if perch_safe(id) && (!is_snug(ctx) || snug_safe(id)) {
                return next;
            }
            self.after_climb = Some(next);
            return NextBehavior::Climbing(false);
        }
        // Stay on the floor during a playdate (the other device draws this
        // cat on its floor) and when the cat has just walked to its bed.
        if !ctx.perches.iter().any(|p| perch_suits(p, id)) || ctx.visit.is_some() {
            return next;
        }
        if let Some(bx) = ctx.cat_bed_x {
            if (character.pos.x - bx).abs() < 8 {
                return next;
            }
        }
        let p = climb_chance(id);
        if p <= 0.0 || !crate::rand::rand_bool(&mut ctx.rng, p) {
            return next;
        }
        ctx.climb_for = id;
        self.after_climb = Some(next);
        NextBehavior::Climbing(true)
    }
}

/// Share of the linear part in `partial_reward_scale`. The rest is a p^5
/// term that only catches up near the end.
pub const PARTIAL_REWARD_LINEAR: f32 = 0.6;

/// Fraction of a behavior's reward paid when it's cut short at `progress`.
/// Trails linear until the end: 25% -> 15%, 50% -> 31%, 75% -> 54%,
/// 90% -> 78%, 100% -> 100%.
pub fn partial_reward_scale(progress: f32) -> f32 {
    let p = progress.clamp(0.0, 1.0);
    let p2 = p * p;
    let p5 = p2 * p2 * p;
    PARTIAL_REWARD_LINEAR * p + (1.0 - PARTIAL_REWARD_LINEAR) * p5
}

// Sickness gained per minute awake in each condition. Rates stack. An hour
// outside in the rain is ~+2.4; a single sleep/nap recovers 1.0 (3.0 w/ medicine).
// Neglect sickness (hunger, made worse by dirt and loneliness) is in `needs.rs`.
const SICK_PER_MIN_STORM: f32 = 0.08;
const SICK_PER_MIN_RAIN: f32 = 0.04;
const SICK_APPLY_STEP: f32 = 0.05;

/// Sickness per minute awake from the weather (none indoors). The vet's
/// vaccine cuts it to `needs::VACCINE_SICK_SCALE`.
pub fn weather_sick_per_min(weather: crate::time_system::Weather, outdoor: bool, vaccinated: bool) -> f32 {
    use crate::time_system::Weather;
    if !outdoor {
        return 0.0;
    }
    let rate = match weather {
        Weather::Storm => SICK_PER_MIN_STORM,
        Weather::Rain | Weather::Snow => SICK_PER_MIN_RAIN,
        _ => 0.0,
    };
    rate * crate::needs::exposure_sick_scale(vaccinated)
}

// When a sleep-type behavior starts in a room with a cat bed and the cat is
// not already near it, 60% of the time walk to the bed first and chain into
// the original behavior on arrival.
const BED_REDIRECT_CHANCE: f32 = 0.6;
const BED_NEAR_THRESHOLD: i32 = 64;

fn maybe_redirect_to_bed(
    next: NextBehavior,
    ctx: &mut GameContext,
    character: &Character,
) -> NextBehavior {
    let then = match next {
        NextBehavior::Sleeping => GoToThen::Sleeping,
        NextBehavior::Napping => GoToThen::Napping,
        _ => return next,
    };
    // A nap together stays by the other pet.
    if core::mem::take(&mut ctx.together.nap_here) {
        return next;
    }
    let Some(bx) = ctx.cat_bed_x else {
        return next;
    };
    if (character.pos.x - bx).abs() < BED_NEAR_THRESHOLD {
        return next;
    }
    if !crate::rand::rand_bool(&mut ctx.rng, BED_REDIRECT_CHANCE) {
        return next;
    }
    NextBehavior::GoTo(GoToParams {
        target_x: bx,
        speed: 12.0,
        pending_scene: None,
        then: Some(then),
    })
}

/// How the cat greets the player waking the screen. What it made of the
/// visit (`spirit::visits`) comes first: a sulk or a startle, or a reunion.
/// Then its needs: a cat that wants something says so. Then the ordinary
/// visit: a stretch for the usual hour, a chirp for an early return.
fn wake_greeting(ctx: &mut GameContext) -> Option<NextBehavior> {
    use crate::spirit::visits::Greeting;
    let greeting = ctx.spirit.greeting.take();
    // A cat in misery has nothing else to say.
    if let Some(cry) = crate::behaviors::crying::greet_crying(ctx) {
        return Some(cry);
    }
    if ctx.sickness >= 8.0 {
        return None;
    }
    match greeting {
        Some(Greeting::Sulk) => return Some(NextBehavior::Sulking),
        Some(Greeting::Startle) => return Some(NextBehavior::Startled(StartleCause::Ordinary)),
        Some(Greeting::Reunion) => return Some(NextBehavior::Vocalizing),
        _ => {}
    }
    const NEED: f32 = 50.0;
    let unmet = ctx.fullness < NEED
        || ctx.affection < NEED
        || ctx.comfort < NEED
        || ctx.fulfillment < NEED;
    // Its inner state colours the welcome: a bright mood chirps more, a
    // glum one barely looks up.
    let felt = crate::spirit::mood::valence(ctx);
    let happy = ctx.energy > 40.0 && ctx.playfulness > 45.0 && felt > -0.3;
    let chirp = if felt > 0.3 { 0.75 } else { 0.55 };
    let mut rng = ctx.rng;
    let r = crate::rand::rand_f32(&mut rng);
    if unmet && r < 0.75 {
        Some(NextBehavior::Vocalizing)
    } else if happy && r < chirp {
        Some(NextBehavior::Vocalizing)
    } else {
        match greeting {
            Some(Greeting::Expected) if r < 0.85 && felt > -0.3 => Some(NextBehavior::Stretching),
            Some(Greeting::Early) => Some(NextBehavior::Vocalizing),
            _ => None,
        }
    }
}
