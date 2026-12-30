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
pub mod together;
pub mod training;
pub mod vocalizing;
pub mod yawning;
pub mod zoomies;

use crate::{
    behavior::{Behavior, BehaviorId, NextBehavior, StartleCause, YawnThen},
    context::GameContext,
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
    #[allow(dead_code)]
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

/// Every behaviour the cat can pick by itself.
pub const AUTO_SELECT_NAMES: &[BehaviorId] = &[
    BehaviorId::Sleeping,
    BehaviorId::Napping,
    BehaviorId::Zoomies,
    BehaviorId::Vocalizing,
    BehaviorId::Hunting,
    BehaviorId::Playing,
    BehaviorId::Investigating,
    BehaviorId::Pawing,
    BehaviorId::Sniffing,
    BehaviorId::Observing,
    BehaviorId::SelfGrooming,
    BehaviorId::Stretching,
    BehaviorId::Pacing,
    BehaviorId::Sulking,
    BehaviorId::Mischief,
    BehaviorId::Hiding,
    BehaviorId::Lounging,
    BehaviorId::Startled,
    BehaviorId::Drinking,
    BehaviorId::Yawning,
    BehaviorId::Puzzled,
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
        && can_trigger(BehaviorId::Meandering, ctx)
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
    let mut candidates: heapless::Vec<(BehaviorId, u32), { AUTO_SELECT_NAMES.len() }> = heapless::Vec::new();
    for &id in AUTO_SELECT_NAMES {
        if common::sick_blocks(id, ctx) {
            detail!(Pick, "  {}: too sick", id.name());
            continue;
        }
        if !can_trigger(id, ctx) {
            if crate::log::VERBOSE {
                log_skip_reason(id, ctx);
            }
            continue;
        }
        let mut p = priority(id, ctx);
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
        let _ = candidates.push((id, p));
    }

    if candidates.is_empty() {
        log!(Pick, "idle, nothing else it can do");
        return NextBehavior::Idle;
    }

    // Bin priorities (ceil to nearest 10) and randomly pick within the lowest bin.
    let mut best_bin = u32::MAX;
    for &(_, p) in &candidates {
        let b = ((p + 9) / 10) * 10;
        if b < best_bin {
            best_bin = b;
        }
    }
    let mut tied: heapless::Vec<BehaviorId, 16> = heapless::Vec::new();
    for &(id, p) in &candidates {
        if ((p + 9) / 10) * 10 == best_bin {
            let _ = tied.push(id);
        }
    }
    let pick = rand::rand_range_u32(&mut ctx.rng, 0, (tied.len() - 1) as u32) as usize;
    let chosen = tied[pick];
    if crate::log::on() {
        log_pick(chosen, &candidates, ctx);
    }
    if chosen == BehaviorId::Playing {
        let solo = playing::solo_toys_in_inventory(ctx);
        if !solo.is_empty() {
            // Toys it has come to like get picked more, and the kind that's
            // on its mind.
            let mut weights = [0.0f32; playing::SOLO_PLAY_VARIANTS.len()];
            for (w, &t) in weights.iter_mut().zip(solo.iter()) {
                *w = 1.0
                    + 2.0 * crate::spirit::habits::toy_liking(ctx, t)
                    + 0.7 * crate::spirit::brain::toy_pull(ctx, t);
            }
            let total: f32 = weights[..solo.len()].iter().sum();
            let mut r = rand::rand_range_f32(&mut ctx.rng, 0.0, total);
            let mut i = solo.len() - 1;
            for (j, &w) in weights[..solo.len()].iter().enumerate() {
                r -= w;
                if r <= 0.0 {
                    i = j;
                    break;
                }
            }
            let variant = solo[i].to_play_variant();
            return NextBehavior::Playing(variant, true);
        }
    }
    to_next_default(chosen)
}

/// Log what it picked, the likeliest others (lowest first), and what in its
/// inner life leaned on the choice.
#[inline(never)]
fn log_pick(chosen: BehaviorId, candidates: &[(BehaviorId, u32)], ctx: &GameContext) {
    use crate::log::Show;
    let recent = |id| ctx.recent_index(id).map_or(0, |i| (50 - i as i32 * 10).max(0));
    if crate::log::VERBOSE {
        for &(id, p) in candidates {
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
            .filter(|(_, c)| c.0 != chosen)
            .map(|(i, c)| (c.1, i))
            .filter(|&k| last.is_none_or(|l| k > l))
            .min()
    };
    let first = after(None);
    let second = first.and_then(|k| after(Some(k)));
    let p = candidates.iter().find(|c| c.0 == chosen).map_or(0, |c| c.1);
    let leans = crate::spirit::affect::leans(chosen, ctx);
    // It picks by a roll among those level with the lowest, in tens.
    let bin = |p: u32| p.div_ceil(10);
    log!(
        Pick, "{} ({}){}{}",
        chosen.name(),
        p,
        Show(|f| {
            let mut last = "";
            for (q, i) in [first, second].into_iter().flatten() {
                let word = if bin(q) == bin(p) { " level with" } else { " over" };
                write!(f, "{} {} {}", if word == last { "," } else { word }, candidates[i].0.name(), q)?;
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

fn log_skip_reason(id: BehaviorId, ctx: &GameContext) {
    match id {
        BehaviorId::Sleeping => log!(Pick, "  sleeping: can't. Energy: {:6.4}", ctx.energy),
        BehaviorId::Napping => log!(Pick, "  napping: can't. Energy: {:6.4}", ctx.energy),
        BehaviorId::Zoomies => log!(
            Pick, "  zoomies: can't. Energy: {:6.4}, Playfulness: {:6.4}",
            ctx.energy, ctx.playfulness
        ),
        BehaviorId::Vocalizing => log!(
            Pick, "  vocalizing: can't. Energy: {:6.4}, Playfulness: {:6.4}, Fullness: {:6.4}, Comfort: {:6.4}, Fulfillment: {:6.4}, Affection: {:6.4}, Sociability: {:6.4}",
            ctx.energy, ctx.playfulness, ctx.fullness, ctx.comfort, ctx.fulfillment, ctx.affection, ctx.sociability
        ),
        BehaviorId::Hunting => log!(
            Pick, "  hunting: can't. Energy: {:6.4}, Playfulness: {:6.4}, Fullness: {:6.4}",
            ctx.energy, ctx.playfulness, ctx.fullness
        ),
        BehaviorId::Playing => log!(Pick, "  playing: can't. Playfulness: {:6.4} or no solo toys.", ctx.playfulness),
        BehaviorId::Investigating => log!(Pick, "  investigating: can't. Curiosity: {:6.4}", ctx.curiosity),
        BehaviorId::Pawing => log!(
            Pick, "  pawing: can't. Energy: {:6.4}, Playfulness: {:6.4}, Manners: {:6.4} or nothing to paw at.",
            ctx.energy, ctx.playfulness, ctx.manners
        ),
        BehaviorId::Sniffing => log!(Pick, "  sniffing: can't. Curiosity: {:6.4}", ctx.curiosity),
        BehaviorId::Observing => log!(Pick, "  observing: can't. Curiosity: {:6.4}", ctx.curiosity),
        BehaviorId::SelfGrooming => log!(
            Pick, "  self grooming: can't. Cleanliness: {:6.4}, Energy: {:6.4}",
            ctx.cleanliness, ctx.energy
        ),
        BehaviorId::Stretching => log!(Pick, "  stretching: can't. Comfort: {:6.2}", ctx.comfort),
        BehaviorId::Pacing => log!(
            Pick, "  pacing: can't. Comfort: {:6.4}, Serenity: {:6.4}",
            ctx.comfort, ctx.serenity
        ),
        BehaviorId::Sulking => log!(
            Pick, "  sulking: can't. Fulfillment: {:6.4}, Affection: {:6.4}, Fullness: {:6.4}, Comfort: {:6.4}",
            ctx.fulfillment, ctx.affection, ctx.fullness, ctx.comfort
        ),
        BehaviorId::Mischief => log!(
            Pick, "  mischief: can't. Manners: {:6.4}, Maturity: {:6.4}, Playfulness: {:6.4}, Energy: {:6.4}",
            ctx.manners, ctx.maturity, ctx.playfulness, ctx.energy
        ),
        BehaviorId::Hiding => log!(
            Pick, "  hiding: can't. Courage: {:6.4}, Affection: {:6.4}, Energy: {:6.4}",
            ctx.courage, ctx.affection, ctx.energy
        ),
        BehaviorId::Lounging => log!(
            Pick, "  lounging: can't. Focus: {:6.4}, Serenity: {:6.4}",
            ctx.focus, ctx.serenity
        ),
        BehaviorId::Startled => log!(Pick, "  startled: can't. Courage: {:6.4}", ctx.courage),
        BehaviorId::Meandering => log!(Pick, "  meandering: can't. Energy: {:6.4}", ctx.energy),
        BehaviorId::Drinking => log!(Pick, "  drinking: can't. No water bowl here or on a playdate."),
        BehaviorId::Puzzled => log!(
            Pick, "  puzzled: can't. Curiosity: {:6.4}, focus: {:6.4}",
            ctx.curiosity, ctx.focus
        ),
        BehaviorId::Yawning => log!(
            Pick, "  yawning: can't. Energy: {:6.4}, hour: {}",
            ctx.energy, ctx.time_hours
        ),
        _ => {}
    }
}

fn to_next_default(id: BehaviorId) -> NextBehavior {
    match id {
        BehaviorId::Sleeping => NextBehavior::Sleeping,
        BehaviorId::Napping => NextBehavior::Napping,
        BehaviorId::Zoomies => NextBehavior::Zoomies,
        BehaviorId::Vocalizing => NextBehavior::Vocalizing,
        BehaviorId::Hunting => NextBehavior::Hunting,
        BehaviorId::Investigating => NextBehavior::Investigating,
        BehaviorId::Pawing => NextBehavior::Pawing,
        BehaviorId::Sniffing => NextBehavior::Sniffing,
        BehaviorId::Observing => NextBehavior::Observing,
        BehaviorId::SelfGrooming => NextBehavior::SelfGrooming(false),
        BehaviorId::Stretching => NextBehavior::Stretching,
        BehaviorId::Pacing => NextBehavior::Pacing,
        BehaviorId::Sulking => NextBehavior::Sulking,
        BehaviorId::Mischief => NextBehavior::Mischief,
        BehaviorId::Hiding => NextBehavior::Hiding,
        BehaviorId::Lounging => NextBehavior::Lounging,
        BehaviorId::Startled => NextBehavior::Startled(StartleCause::Ordinary),
        BehaviorId::Meandering => NextBehavior::Meandering,
        BehaviorId::Idle => NextBehavior::Idle,
        BehaviorId::Chattering => NextBehavior::Chattering,
        BehaviorId::Drinking => NextBehavior::Drinking,
        BehaviorId::Yawning => NextBehavior::Yawning(YawnThen::Auto),
        BehaviorId::Puzzled => NextBehavior::Puzzled,
        _ => NextBehavior::Idle,
    }
}

// can_trigger dispatch, keeps the gate logic centralized.
fn can_trigger(id: BehaviorId, ctx: &GameContext) -> bool {
    match id {
        BehaviorId::Sleeping => SleepingBehavior::can_trigger(ctx),
        BehaviorId::Napping => NappingBehavior::can_trigger(ctx),
        BehaviorId::Zoomies => ZoomiesBehavior::can_trigger(ctx),
        BehaviorId::Vocalizing => VocalizingBehavior::can_trigger(ctx),
        BehaviorId::Hunting => HuntingBehavior::can_trigger(ctx),
        BehaviorId::Investigating => InvestigatingBehavior::can_trigger(ctx),
        BehaviorId::Pawing => PawingBehavior::can_trigger(ctx),
        BehaviorId::Sniffing => SniffingBehavior::can_trigger(ctx),
        BehaviorId::Observing => ObservingBehavior::can_trigger(ctx),
        BehaviorId::SelfGrooming => SelfGroomingBehavior::can_trigger(ctx),
        BehaviorId::Stretching => StretchingBehavior::can_trigger(ctx),
        BehaviorId::Pacing => PacingBehavior::can_trigger(ctx),
        BehaviorId::Sulking => SulkingBehavior::can_trigger(ctx),
        BehaviorId::Mischief => MischiefBehavior::can_trigger(ctx),
        BehaviorId::Hiding => HidingBehavior::can_trigger(ctx),
        BehaviorId::Lounging => LoungingBehavior::can_trigger(ctx),
        BehaviorId::Startled => StartledBehavior::can_trigger(ctx),
        BehaviorId::Meandering => MeanderingBehavior::can_trigger(ctx),
        BehaviorId::Playing => PlayingBehavior::can_trigger(ctx),
        BehaviorId::Drinking => DrinkingBehavior::can_trigger(ctx),
        BehaviorId::Yawning => YawningBehavior::can_trigger(ctx),
        BehaviorId::Puzzled => PuzzledBehavior::can_trigger(ctx),
        _ => false,
    }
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

fn priority(id: BehaviorId, ctx: &GameContext) -> u32 {
    let base = base_priority(id, ctx);
    let scale = scene_priority_scale(id, ctx.last_main_scene) * crate::spirit::priority_scale(id, ctx);
    if scale == 1.0 {
        base
    } else {
        (base as f32 * scale) as u32
    }
}

fn base_priority(id: BehaviorId, ctx: &GameContext) -> u32 {
    // The same `ctx.rng` is borrowed mutably by each priority fn via interior
    // copy. They take `&GameContext` and roll using a local RNG view. We use
    // the global rng field via a tiny mutation helper to keep priorities
    // deterministically advanced.
    let mut rng = ctx.rng.wrapping_mul(2654435769).wrapping_add(id as u32);
    match id {
        BehaviorId::Sleeping => SleepingBehavior::priority(ctx, &mut rng),
        BehaviorId::Napping => NappingBehavior::priority(ctx, &mut rng),
        BehaviorId::Zoomies => ZoomiesBehavior::priority(ctx, &mut rng),
        BehaviorId::Vocalizing => VocalizingBehavior::priority(ctx, &mut rng),
        BehaviorId::Hunting => HuntingBehavior::priority(ctx, &mut rng),
        BehaviorId::Investigating => InvestigatingBehavior::priority(ctx, &mut rng),
        BehaviorId::Pawing => PawingBehavior::priority(ctx, &mut rng),
        BehaviorId::Sniffing => SniffingBehavior::priority(ctx, &mut rng),
        BehaviorId::Observing => ObservingBehavior::priority(ctx, &mut rng),
        BehaviorId::SelfGrooming => SelfGroomingBehavior::priority(ctx, &mut rng),
        BehaviorId::Stretching => StretchingBehavior::priority(ctx, &mut rng),
        BehaviorId::Pacing => PacingBehavior::priority(ctx, &mut rng),
        BehaviorId::Sulking => SulkingBehavior::priority(ctx, &mut rng),
        BehaviorId::Mischief => MischiefBehavior::priority(ctx, &mut rng),
        BehaviorId::Hiding => HidingBehavior::priority(ctx, &mut rng),
        BehaviorId::Lounging => LoungingBehavior::priority(ctx, &mut rng),
        BehaviorId::Startled => StartledBehavior::priority(ctx, &mut rng),
        BehaviorId::Playing => PlayingBehavior::priority(ctx, &mut rng),
        BehaviorId::Drinking => DrinkingBehavior::priority(ctx, &mut rng),
        BehaviorId::Yawning => YawningBehavior::priority(ctx, &mut rng),
        BehaviorId::Puzzled => PuzzledBehavior::priority(ctx, &mut rng),
        _ => 100,
    }
}

