pub mod affection;
pub mod attention;
pub mod being_groomed;
pub mod bewitched;
pub mod chattering;
pub mod climbing;
pub mod common;
pub mod critter_play;
pub mod crying;
pub mod drinking;
pub mod eating;
pub mod gift_bringing;
pub mod go_to;
pub mod greeting;
pub mod hearing;
pub mod hiding;
pub mod hunting;
pub mod idle;
pub mod investigating;
pub mod kneading;
pub mod leaf_dive;
pub mod litterbox;
pub mod looking_up;
pub mod lounging;
pub mod meandering;
pub mod mischief;
pub mod napping;
pub mod observing;
pub mod pacing;
pub mod pawing;
pub mod playing;
pub mod puzzled;
pub mod self_grooming;
pub mod sleeping;
pub mod sniffing;
pub mod startled;
pub mod storming_off;
pub mod stretching;
pub mod sulking;
pub mod to_and_fro;
pub mod together;
pub mod training;
pub mod vocalizing;
pub mod yawning;
pub mod zoomies;

use crate::{
    behavior::{Behavior, BehaviorId, NextBehavior, PlayVariant, StartleCause, YawnThen},
    context::{GameContext, StatId},
    rand,
    scene::SceneId,
};

pub use affection::AffectionBehavior;
pub use attention::AttentionBehavior;
pub use being_groomed::BeingGroomedBehavior;
pub use bewitched::BewitchedBehavior;
pub use leaf_dive::LeafDiveBehavior;
pub use critter_play::CritterPlayBehavior;
pub use crying::CryingBehavior;
pub use chattering::ChatteringBehavior;
pub use climbing::ClimbingBehavior;
pub use drinking::DrinkingBehavior;
pub use eating::EatingBehavior;
pub use gift_bringing::GiftBringingBehavior;
pub use go_to::GoToBehavior;
pub use greeting::GreetingBehavior;
pub use hearing::HearingBehavior;
pub use hiding::HidingBehavior;
pub use hunting::HuntingBehavior;
pub use idle::IdleBehavior;
pub use investigating::InvestigatingBehavior;
pub use pawing::PawingBehavior;
pub use sniffing::SniffingBehavior;
pub use kneading::KneadingBehavior;
pub use litterbox::LitterboxBehavior;
pub use looking_up::LookingUpBehavior;
pub use lounging::LoungingBehavior;
pub use meandering::MeanderingBehavior;
pub use mischief::MischiefBehavior;
pub use napping::NappingBehavior;
pub use observing::ObservingBehavior;
pub use pacing::PacingBehavior;
pub use playing::PlayingBehavior;
pub use puzzled::PuzzledBehavior;
pub use self_grooming::SelfGroomingBehavior;
pub use sleeping::SleepingBehavior;
pub use startled::StartledBehavior;
pub use storming_off::StormingOffBehavior;
pub use stretching::StretchingBehavior;
pub use sulking::SulkingBehavior;
pub use together::TogetherBehavior;
pub use training::TrainingBehavior;
pub use vocalizing::VocalizingBehavior;
pub use yawning::YawningBehavior;
pub use zoomies::ZoomiesBehavior;

// Enum-dispatched union of every concrete behavior implementation. Eight
// variants (Hearing, Playing, Eating, GiftBringing, Training, GoTo,
// Affection, Attention) carry construction payload from the matching
// `NextBehavior` variant; the rest construct with `::new()`.
crate::dispatch_enum! {
    pub enum ActiveBehavior from NextBehavior via from_next / write_from_next,
    as dyn Behavior via as_dyn / as_dyn_mut
    {
        Idle(IdleBehavior)                              = IdleBehavior::new(),
        Sleeping(SleepingBehavior)                      = SleepingBehavior::new(),
        Napping(NappingBehavior)                        = NappingBehavior::new(),
        Stretching(StretchingBehavior)                  = StretchingBehavior::new(),
        Kneading(KneadingBehavior)                      = KneadingBehavior::new(),
        Lounging(LoungingBehavior)                      = LoungingBehavior::new(),
        Investigating(InvestigatingBehavior)            = InvestigatingBehavior::new(),
        Pawing(PawingBehavior)                          = PawingBehavior::new(),
        Sniffing(SniffingBehavior)                      = SniffingBehavior::new(),
        Observing(ObservingBehavior)                    = ObservingBehavior::new(),
        Chattering(ChatteringBehavior)                  = ChatteringBehavior::new(),
        Zoomies(ZoomiesBehavior)                        = ZoomiesBehavior::new(),
        Vocalizing(VocalizingBehavior)                  = VocalizingBehavior::new(),
        SelfGrooming(SelfGroomingBehavior)(after_meal)  = SelfGroomingBehavior::new(after_meal),
        BeingGroomed(BeingGroomedBehavior)              = BeingGroomedBehavior::new(),
        Hunting(HuntingBehavior)                        = HuntingBehavior::new(),
        GiftBringing(GiftBringingBehavior)(gift)        = GiftBringingBehavior::new(gift),
        Pacing(PacingBehavior)                          = PacingBehavior::new(),
        Sulking(SulkingBehavior)                        = SulkingBehavior::new(),
        Mischief(MischiefBehavior)                      = MischiefBehavior::new(),
        Hiding(HidingBehavior)                          = HidingBehavior::new(),
        Training(TrainingBehavior)(kind)                = TrainingBehavior::new(kind),
        Playing(PlayingBehavior)(variant, self_initiated) = PlayingBehavior::new(variant, self_initiated),
        Affection(AffectionBehavior)(variant)           = AffectionBehavior::new(variant),
        Attention(AttentionBehavior)(variant)           = AttentionBehavior::new(variant),
        Eating(EatingBehavior)(source)                  = EatingBehavior::new(source),
        Startled(StartledBehavior)(cause)               = StartledBehavior::new(cause),
        Meandering(MeanderingBehavior)                  = MeanderingBehavior::new(),
        GoTo(GoToBehavior)(params)                      = GoToBehavior::new(params),
        Hearing(HearingBehavior)(icon)                  = HearingBehavior::new(icon),
        Greeting(GreetingBehavior)                      = GreetingBehavior::new(),
        Climbing(ClimbingBehavior)(up)                  = ClimbingBehavior::new(up),
        Drinking(DrinkingBehavior)                      = DrinkingBehavior::new(),
        Together(TogetherBehavior)(plan)                = TogetherBehavior::new(plan),
        Bewitched(BewitchedBehavior)                    = BewitchedBehavior::new(),
        LeafDive(LeafDiveBehavior)                      = LeafDiveBehavior::new(),
        CritterPlay(CritterPlayBehavior)                = CritterPlayBehavior::new(),
        Yawning(YawningBehavior)(then)                  = YawningBehavior::new(then),
        StormingOff(StormingOffBehavior)                = StormingOffBehavior::new(),
        Puzzled(PuzzledBehavior)                        = PuzzledBehavior::new(),
        Litterbox(LitterboxBehavior)                    = LitterboxBehavior::new(),
        LookingUp(LookingUpBehavior)                    = LookingUpBehavior::new(),
        Crying(CryingBehavior)                          = CryingBehavior::new(),
    }
}

// ---------------------------------------------------------------------------
// Auto-selection
// ---------------------------------------------------------------------------

/// A behavior the cat can pick by itself.
pub struct Choice {
    pub id: BehaviorId,
    next: NextBehavior,
    can_trigger: fn(&GameContext) -> bool,
    /// Lower is likelier.
    priority: fn(&GameContext, &mut u32) -> u32,
    /// What `can_trigger` goes by, for the log: stats, and anything else.
    needs: &'static [StatId],
    also: &'static str,
}

macro_rules! choice {
    ($next:expr, $behavior:ident, [$($stat:ident),*], $also:literal) => {
        Choice {
            id: $next.id(),
            next: $next,
            can_trigger: $behavior::can_trigger,
            priority: $behavior::priority,
            needs: &[$(StatId::$stat),*],
            also: $also,
        }
    };
}

/// Every behavior the cat can pick by itself.
pub const CHOICES: [Choice; 21] = [
    choice!(NextBehavior::Sleeping, SleepingBehavior, [Energy], ""),
    choice!(NextBehavior::Napping, NappingBehavior, [Energy], ""),
    choice!(NextBehavior::Zoomies, ZoomiesBehavior, [Energy, Playfulness], ""),
    choice!(NextBehavior::Vocalizing, VocalizingBehavior, [Energy, Playfulness, Fullness, Comfort, Fulfillment, Affection, Sociability], ""),
    choice!(NextBehavior::Hunting, HuntingBehavior, [Energy, Playfulness, Fullness], ""),
    // `pick_solo_toy` picks the toy.
    choice!(NextBehavior::Playing(PlayVariant::Ball, true), PlayingBehavior, [Playfulness], ", or no toy it can play with alone"),
    choice!(NextBehavior::Investigating, InvestigatingBehavior, [Curiosity], ""),
    choice!(NextBehavior::Pawing, PawingBehavior, [Energy, Playfulness, Manners], ", or nothing to paw at"),
    choice!(NextBehavior::Sniffing, SniffingBehavior, [Curiosity], ""),
    choice!(NextBehavior::Observing, ObservingBehavior, [Curiosity], ""),
    choice!(NextBehavior::SelfGrooming(false), SelfGroomingBehavior, [Cleanliness, Energy], ""),
    choice!(NextBehavior::Stretching, StretchingBehavior, [Comfort], ""),
    choice!(NextBehavior::Pacing, PacingBehavior, [Comfort, Serenity], ""),
    choice!(NextBehavior::Sulking, SulkingBehavior, [Fulfillment, Affection, Fullness, Comfort], ""),
    choice!(NextBehavior::Mischief, MischiefBehavior, [Manners, Maturity, Playfulness, Energy], ""),
    choice!(NextBehavior::Hiding, HidingBehavior, [Courage, Affection, Energy], ""),
    choice!(NextBehavior::Lounging, LoungingBehavior, [Focus, Serenity], ""),
    choice!(NextBehavior::Startled(StartleCause::Ordinary), StartledBehavior, [Courage], ""),
    choice!(NextBehavior::Drinking, DrinkingBehavior, [], " no water bowl here, or on a playdate"),
    choice!(NextBehavior::Yawning(YawnThen::Auto), YawningBehavior, [Energy], ", or not late enough"),
    choice!(NextBehavior::Puzzled, PuzzledBehavior, [Curiosity, Focus], ""),
];

pub fn auto_select(ctx: &mut GameContext) -> NextBehavior {
    // Getting out of the rain beats everything else.
    if let Some(next) = common::shelter_exit(ctx) {
        return next;
    }

    // When it needs to go, it goes.
    if let Some(next) = litterbox::errand(ctx) {
        return next;
    }

    // Something it has never had is here: it goes to see.
    if let Some(next) = crate::spirit::novelty::first_encounter(ctx) {
        return next;
    }

    // A visit is due and nobody's here yet: sometimes it waits, facing out.
    if crate::spirit::visits::anticipate(ctx) {
        return NextBehavior::Idle;
    }

    // Random meander gate, scaled by sickness.
    let meander_p = if ctx.sickness >= 8.0 {
        0.02
    } else if ctx.sickness >= 5.0 {
        0.06
    } else if ctx.sickness >= 2.0 {
        0.12
    } else {
        0.2
    };
    if ctx.fullness >= 5.0
        && MeanderingBehavior::can_trigger(ctx)
        && rand::rand_f32(&mut ctx.rng) <= meander_p
    {
        log!(Pick, "meandering, on a whim");
        return NextBehavior::Meandering;
    }

    // Scene-exit detour.
    if let Some(next) = common::auto_select_scene_exit(ctx) {
        if let NextBehavior::GoTo(p) = &next {
            if let Some(dest) = p.pending_scene {
                log!(Pick, "off to {:?}", dest);
            }
        }
        return next;
    }

    // High serenity stay-idle gate.
    if ctx.fullness >= 5.0
        && ctx.serenity > 25.0
        && rand::rand_f32(&mut ctx.rng) < (ctx.serenity - 25.0) / 150.0
    {
        log!(Pick, "staying put (serenity {:.0})", ctx.serenity);
        return NextBehavior::Idle;
    }

    // Gather eligible candidates.
    let mut candidates: heapless::Vec<(&Choice, u32), { CHOICES.len() }> = heapless::Vec::new();
    for choice in &CHOICES {
        let id = choice.id;
        if common::sick_blocks(id, ctx) {
            detail!(Pick, "  {}: too sick", id.name());
            continue;
        }
        if !(choice.can_trigger)(ctx) {
            if crate::log::VERBOSE {
                log_skip_reason(choice, ctx);
            }
            continue;
        }
        let mut p = priority(choice, ctx);
        // Recency penalty.
        if let Some(idx) = ctx.recent_index(id) {
            let mut penalty = 50_i32 - (idx as i32) * 10;
            if ctx.sickness >= 2.0
                && matches!(id, BehaviorId::Sleeping | BehaviorId::Napping)
            {
                penalty /= 2;
            }
            p = p.saturating_add(penalty.max(0) as u32);
        }
        let _ = candidates.push((choice, p));
    }

    // One of those level with the lowest, in tens.
    let Some(lowest) = candidates.iter().map(|c| bin(c.1)).min() else {
        log!(Pick, "idle, nothing else it can do");
        return NextBehavior::Idle;
    };
    let mut level = candidates.iter().filter(|c| bin(c.1) == lowest);
    let pick = rand::rand_range_u32(&mut ctx.rng, 0, level.clone().count() as u32 - 1);
    let Some(&(chosen, _)) = level.nth(pick as usize) else {
        return NextBehavior::Idle;
    };
    if crate::log::on() {
        log_pick(chosen.id, &candidates, ctx);
    }
    if chosen.id == BehaviorId::Playing {
        return pick_solo_toy(ctx).map_or(NextBehavior::Idle, |toy| NextBehavior::Playing(toy, true));
    }
    chosen.next
}

/// Priorities count in tens, rounded up: anything in the same ten is level.
fn bin(priority: u32) -> u32 {
    priority.div_ceil(10)
}

/// A toy to play with alone. The ones it has come to like get picked more,
/// and the kind that's on its mind.
fn pick_solo_toy(ctx: &mut GameContext) -> Option<PlayVariant> {
    let solo = playing::solo_toys_in_inventory(ctx);
    let mut weights = [0.0f32; playing::SOLO_PLAY_VARIANTS.len()];
    for (w, &t) in weights.iter_mut().zip(solo.iter()) {
        *w = 1.0
            + 2.0 * crate::spirit::habits::toy_liking(ctx, t)
            + 0.7 * crate::spirit::brain::toy_pull(ctx, t);
    }
    let weights = &weights[..solo.len()];
    let last = solo.last()?;
    let mut r = rand::rand_range_f32(&mut ctx.rng, 0.0, weights.iter().sum());
    let toy = weights.iter().position(|w| {
        r -= w;
        r <= 0.0
    });
    Some(toy.map_or(last, |i| &solo[i]).to_play_variant())
}

/// Log what it picked, the likeliest others (lowest first), and what in its
/// inner life leaned on the choice.
#[inline(never)]
fn log_pick(chosen: BehaviorId, candidates: &[(&Choice, u32)], ctx: &GameContext) {
    use crate::log::Show;
    let recent = |id| ctx.recent_index(id).map_or(0, |i| (50 - i as i32 * 10).max(0));
    if crate::log::VERBOSE {
        for &(choice, p) in candidates {
            let id = choice.id;
            match recent(id) {
                0 => log!(Pick, "  {}: {}", id.name(), p),
                r => log!(Pick, "  {}: {} (including {} for doing it lately)", id.name(), p, r),
            }
        }
    }
    // The next lowest after `(p, i)`, in order, leaving out the pick.
    let after = |last: Option<(u32, usize)>| {
        candidates
            .iter()
            .enumerate()
            .filter(|(_, c)| c.0.id != chosen)
            .map(|(i, c)| (c.1, i))
            .filter(|&k| last.is_none_or(|l| k > l))
            .min()
    };
    let first = after(None);
    let second = first.and_then(|k| after(Some(k)));
    let p = candidates.iter().find(|c| c.0.id == chosen).map_or(0, |c| c.1);
    let leans = crate::spirit::affect::leans(chosen, ctx);
    log!(
        Pick, "{} ({}){}{}",
        chosen.name(),
        p,
        Show(|f| {
            let mut last = "";
            for (q, i) in [first, second].into_iter().flatten() {
                let word = if bin(q) == bin(p) { " level with" } else { " over" };
                write!(f, "{} {} {}", if word == last { "," } else { word }, candidates[i].0.id.name(), q)?;
                last = word;
            }
            Ok(())
        }),
        Show(|f| {
            // For it is plus, against it minus.
            let mut sep = "; leaning:";
            for (name, lean) in leans {
                if lean.abs() >= 0.03 {
                    write!(f, "{} {} {:+.2}", sep, name, lean)?;
                    sep = ",";
                }
            }
            Ok(())
        })
    );
}

fn log_skip_reason(choice: &Choice, ctx: &GameContext) {
    log!(
        Pick, "  {}: can't.{}{}",
        choice.id.name(),
        crate::log::Show(|f| {
            choice.needs.iter().enumerate().try_for_each(|(i, stat)| {
                write!(f, "{} {} {:.1}", if i > 0 { "," } else { "" }, stat.name(), ctx.stat(*stat))
            })
        }),
        choice.also
    );
}

/// How the room itself nudges a behavior's priority (lower wins, so < 1.0
/// makes it more likely). The garage is cold and cluttered: a poor place to
/// settle down, a great one to poke around in.
fn scene_priority_scale(id: BehaviorId, scene: SceneId) -> f32 {
    match scene {
        SceneId::Garage => match id {
            BehaviorId::Sleeping | BehaviorId::Napping | BehaviorId::Lounging => 1.8,
            BehaviorId::Investigating
            | BehaviorId::Hunting
            | BehaviorId::Sniffing
            | BehaviorId::Pawing => 0.7,
            // Plenty of dust motes to watch.
            BehaviorId::Observing => 0.85,
            _ => 1.0,
        },
        _ => 1.0,
    }
}

fn priority(choice: &Choice, ctx: &GameContext) -> u32 {
    let id = choice.id;
    // Each rolls for itself, off to the side: working out priorities never
    // moves `ctx.rng` on.
    let mut rng = ctx.rng.wrapping_mul(2654435769).wrapping_add(id as u32);
    let base = (choice.priority)(ctx, &mut rng);
    let scale = scene_priority_scale(id, ctx.last_main_scene) * crate::spirit::priority_scale(id, ctx);
    if scale == 1.0 {
        base
    } else {
        (base as f32 * scale) as u32
    }
}
