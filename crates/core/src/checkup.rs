//! The vet's checkup: a report on how the pet is doing, and once a game
//! day a small boost.
//!
//! The boost is gated on the saved `last_checkup_day`, so neither repeat
//! visits nor a reboot can get a second one the same day. Staying away
//! isn't punished: the boost grows a little with the days since the last
//! one, up to `MAX_SCALE`.

use core::fmt::Write as _;

use heapless::String;

use crate::{
    care_memory::CareKind,
    context::{FoodKind, GameContext, MealEntry, StatId},
    i18n::substitute,
    pet_seed::{PetGender, Pronouns},
    reward::Reward,
    t,
    ui::text_page::TextPage,
};

/// Boost for each day past the first since the last checkup.
const SCALE_PER_DAY: f32 = 0.25;
/// Largest boost, after a few days away.
pub const MAX_SCALE: f32 = 1.5;
/// Sickness a checkup eases, times the boost scale.
pub const SICKNESS_RELIEF: f32 = 0.5;

/// Boost scale for a checkup on game day `today`, or `None` when the pet
/// already had its boosted checkup that day. A first-ever checkup, or one
/// after the clock was set back, counts as a day's gap.
pub fn boost_scale(last: Option<u32>, today: u32) -> Option<f32> {
    match last {
        Some(day) if day == today => None,
        Some(day) => {
            let gap = today.saturating_sub(day).max(1);
            Some((1.0 + SCALE_PER_DAY * (gap - 1) as f32).min(MAX_SCALE))
        }
        None => Some(1.0),
    }
}

/// Whether today's checkup (the boosted, paid one) is still to come.
pub fn due(ctx: &GameContext) -> bool {
    boost_scale(ctx.last_checkup_day, ctx.day_number).is_some()
}

/// What a checkup does for the pet's stats at boost `scale`.
pub fn reward(scale: f32) -> Reward {
    Reward::new(
        &[
            (StatId::Comfort, 3.0 * scale),
            (StatId::Serenity, 2.0 * scale),
            (StatId::Courage, 1.5 * scale),
            (StatId::Fitness, 1.0 * scale),
        ],
        0,
    )
}

/// Give a checkup: the boost if one is due today. Returns whether it was.
pub fn give(ctx: &mut GameContext) -> bool {
    let Some(scale) = boost_scale(ctx.last_checkup_day, ctx.day_number) else {
        return false;
    };
    reward(scale).apply_as(ctx, CareKind::Vet);
    let was = ctx.sickness;
    ctx.sickness = (was - SICKNESS_RELIEF * scale).max(0.0);
    crate::needs::log_sickness(was, ctx.sickness);
    ctx.recompute_health();
    ctx.last_checkup_day = Some(ctx.day_number);
    true
}

/// A low stat the checkup reports: (value, threshold, finding, advice).
/// `{s}` in the finding is the subject pronoun, `{h}` the possessive.
type MoodCheck = (f32, f32, &'static str, &'static str);

/// All mood checks, in order.
fn mood_checks(ctx: &GameContext) -> [MoodCheck; 18] {
    [
        (ctx.health, 35.0, t!("{s}'s not feeling {h} best."), t!("Good meals, rest and grooming will help.")),
        (ctx.fullness, 30.0, t!("{s}'s feeling hungry."), t!("Try a proper meal soon.")),
        (ctx.energy, 30.0, t!("{s}'s feeling tired."), t!("A long nap in a cosy bed would help.")),
        (ctx.comfort, 30.0, t!("{s} seems uncomfortable."), t!("Some petting and a cosy spot would help.")),
        (ctx.cleanliness, 25.0, t!("{s}'s feeling grubby."), t!("A good grooming is overdue.")),
        (ctx.fitness, 20.0, t!("{s}'s feeling sluggish."), t!("More active play would do some good.")),
        (ctx.focus, 25.0, t!("{s}'s feeling scattered."), t!("Try some training or a puzzle game.")),
        (ctx.intelligence, 20.0, t!("{s}'s understimulated."), t!("Puzzles and training keep the mind busy.")),
        (ctx.curiosity, 25.0, t!("{s}'s feeling bored."), t!("New toys or a trip somewhere new could help.")),
        (ctx.playfulness, 30.0, t!("{s}'s not feeling playful."), t!("Play together with a favorite toy.")),
        (ctx.affection, 25.0, t!("{s} wants more attention."), t!("Plenty of cuddles and attention, please!")),
        (ctx.fulfillment, 25.0, t!("{s}'s feeling unfulfilled."), t!("Games and play together give a sense of purpose.")),
        (ctx.serenity, 25.0, t!("{s} seems restless."), t!("A calm routine and a home with living plants help.")),
        (ctx.sociability, 20.0, t!("{s}'s been withdrawn."), t!("Gentle company every day helps.")),
        (ctx.courage, 20.0, t!("{s}'s been timid lately."), t!("Gentle play builds confidence.")),
        (ctx.loyalty, 20.0, t!("{s} seems detached."), t!("Spend some time together every day.")),
        (ctx.manners, 20.0, t!("{s}'s been getting into trouble."), t!("Training and play together help.")),
        (ctx.maturity, 20.0, t!("{s}'s been impulsive."), t!("Patient training builds good habits.")),
    ]
}

/// How many tips the report gives at most.
const MAX_ADVICE: usize = 2;

/// Recent snacks at which the report warns, one short of the snack binge
/// that makes the pet sick (see `behaviors::eating`).
const SNACK_WARN_AT: usize = 3;

/// Count the most-repeated meal in `ctx.recent_meals`.
pub fn recent_meal_dominance(ctx: &GameContext) -> u8 {
    let meals = &ctx.recent_meals;
    if meals.len() < 4 {
        return 0;
    }
    let mut best: u8 = 0;
    for kind in [
        FoodKind::Kibble,
        FoodKind::WetFood,
        FoodKind::Treat,
        FoodKind::Fish,
        FoodKind::CaughtSnack,
    ] {
        let count = meals
            .iter()
            .filter(|m| match **m {
                MealEntry::Item(item) => item.kind() == kind,
                MealEntry::CaughtSnack => kind == FoodKind::CaughtSnack,
            })
            .count() as u8;
        if count > best {
            best = count;
        }
    }
    best
}

fn recent_snacks(ctx: &GameContext) -> usize {
    ctx.recent_meals
        .iter()
        .filter(|m| matches!(m, MealEntry::Item(it) if it.is_snack()))
        .count()
}

/// A weigh-in, from how fed and how fit the pet is.
fn weigh_in(ctx: &GameContext) -> &'static str {
    if ctx.fullness < 30.0 {
        t!("{s}'s looking a little thin.")
    } else if ctx.fitness < 30.0 && ctx.fullness > 70.0 {
        t!("{s}'s looking a bit round.")
    } else if ctx.fitness >= 70.0 {
        t!("{s}'s lean and fit.")
    } else {
        t!("{s}'s a healthy weight.")
    }
}

/// Substitute `{s}` (subject pronoun) and `{h}` (possessive pronoun)
/// placeholders in mood-check templates.
fn expand_template(out: &mut String<64>, template: &str, p: &Pronouns) {
    substitute(out, template, &[("s", p.she), ("h", p.her.as_str())]);
}

/// Write the checkup report onto `page`. `boosted` is whether this visit
/// gave today's boost.
pub fn build_report(page: &mut TextPage, ctx: &GameContext, boosted: bool) {
    page.clear();
    let p = PetGender::pronouns(ctx.pet_gender);
    let name = if ctx.pet_name.is_empty() { "?" } else { ctx.pet_name.as_str() };
    let mut buf: String<96> = String::new();
    let mut line: String<64> = String::new();

    // How the visit went.
    let status = if boosted {
        t!("Checkup done! {name} was a good patient.")
    } else {
        t!("{name} already had a checkup today. Come back tomorrow!")
    };
    substitute(&mut buf, status, &[("name", name)]);
    page.push_paragraph(buf.as_str());
    buf.clear();

    // Weigh-in.
    expand_template(&mut line, weigh_in(ctx), &p);
    page.push_paragraph(line.as_str());
    line.clear();

    // Sickness.
    let sick = if ctx.sickness >= 7.0 {
        Some(t!("{she} feels very sick."))
    } else if ctx.sickness >= 3.0 {
        Some(t!("{she} feels pretty sick."))
    } else if ctx.sickness > 0.0 {
        Some(t!("{she} feels a little sick."))
    } else {
        None
    };
    if let Some(template) = sick {
        substitute(&mut buf, template, &[("she", p.she)]);
        page.push_paragraph(buf.as_str());
        buf.clear();
        page.push_paragraph(t!("Medicine before a nap or a sleep will speed up recovery."));
    }

    // Mood: one sentence per low stat, or the "feeling great" line.
    let checks = mood_checks(ctx);
    let mut any_mood = false;
    for &(val, threshold, finding, _) in &checks {
        if val < threshold {
            expand_template(&mut line, finding, &p);
            page.push_paragraph(line.as_str());
            line.clear();
            any_mood = true;
        }
    }
    if !any_mood {
        substitute(
            &mut buf,
            t!("It seems like {she_l}'s feeling pretty great at the moment!"),
            &[("she_l", p.she_l.as_str())],
        );
        page.push_paragraph(buf.as_str());
        buf.clear();
    }

    // Advice for the lowest few, furthest below their threshold first.
    let mut low: heapless::Vec<(f32, &'static str), 18> = heapless::Vec::new();
    for &(val, threshold, _, advice) in &checks {
        if val < threshold {
            let _ = low.push((val / threshold, advice));
        }
    }
    low.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    if !low.is_empty() {
        page.push_wrapped(t!("Vet's advice:"));
        for &(_, advice) in low.iter().take(MAX_ADVICE) {
            page.push_paragraph(advice);
        }
    }

    // Diet.
    if recent_meal_dominance(ctx) >= 4 {
        substitute(
            &mut buf,
            t!("{she} wishes {she_l} had more variety in {her} meals."),
            &[("she", p.she), ("she_l", p.she_l.as_str()), ("her", p.her.as_str())],
        );
        page.push_paragraph(buf.as_str());
        buf.clear();
    }
    if recent_snacks(ctx) >= SNACK_WARN_AT {
        substitute(
            &mut buf,
            t!("Easy on the snacks, or {she_l} may get a tummy ache."),
            &[("she_l", p.she_l.as_str())],
        );
        page.push_paragraph(buf.as_str());
        buf.clear();
    }

    // Vaccine.
    if ctx.vaccinated() {
        let days = ctx.vaccine_until_day - ctx.day_number;
        if days == 1 {
            page.push_paragraph(t!("Vaccinated for 1 more day."));
        } else {
            let mut n: String<8> = String::new();
            let _ = write!(n, "{}", days);
            substitute(&mut buf, t!("Vaccinated for {n} more days."), &[("n", n.as_str())]);
            page.push_paragraph(buf.as_str());
            buf.clear();
        }
    } else {
        page.push_paragraph(t!("Not vaccinated."));
    }

    page.finish();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_boost_per_game_day() {
        assert_eq!(boost_scale(None, 0), Some(1.0), "the first checkup is due");
        assert_eq!(boost_scale(Some(5), 5), None, "not twice the same day");
        assert_eq!(boost_scale(Some(5), 6), Some(1.0));
    }

    #[test]
    fn boost_grows_with_days_away_up_to_a_cap() {
        assert_eq!(boost_scale(Some(5), 7), Some(1.25));
        assert_eq!(boost_scale(Some(5), 8), Some(1.5));
        assert_eq!(boost_scale(Some(5), 100), Some(MAX_SCALE));
    }

    #[test]
    fn clock_set_back_still_allows_a_checkup() {
        assert_eq!(boost_scale(Some(9), 3), Some(1.0));
    }
}
