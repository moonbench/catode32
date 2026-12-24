//! Pets doing things together on a playdate: what's picked, the message
//! that carries it, how far apart they stand, and how one pet's part runs.

#![cfg(feature = "desktop")]

use catode32_core::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState, NextBehavior},
    behaviors::together::TogetherBehavior,
    character::pose_layout,
    context::GameContext,
    entities::character::Character,
    led::Led,
    social_msg::{decode_vtg, encode_vtg, TogetherMsg},
    together::{busy, next_delay, pick, Activity, Mood, Partner, Pick, Plan, ACTIVITIES},
};
use embedded_graphics::prelude::Point;

const DT: f32 = 1.0 / 12.0;

fn mood(friendship: f32, can_invite: bool) -> Mood {
    Mood { friendship, playfulness: 70.0, energy: 70.0, can_invite }
}

#[test]
fn the_together_message_round_trips() {
    for activity in ACTIVITIES {
        for friendly in [false, true] {
            let msg = TogetherMsg::Start(Pick { activity, host_leads: true, secs: 12, seed: 200, friendly });
            assert_eq!(decode_vtg(&encode_vtg(&msg)), Some(msg));
        }
    }
    assert_eq!(decode_vtg(&encode_vtg(&TogetherMsg::Stop)), Some(TogetherMsg::Stop));
    // An activity from a later firmware isn't taken for one of ours.
    let mut later = encode_vtg(&TogetherMsg::Stop);
    later[4] = 40;
    assert_eq!(decode_vtg(&later), None);
}

#[test]
fn anything_can_happen_between_strangers_and_friends_alike() {
    for friendship in [0.0, 1.0] {
        let mut rng = 12345;
        let mut seen = [false; ACTIVITIES.len()];
        for _ in 0..3000 {
            let p = pick(&mood(friendship, true), false, &mut rng);
            seen[p.activity.to_wire() as usize] = true;
        }
        assert!(seen.iter().all(|s| *s), "friendship {friendship}: {seen:?}");
    }
}

#[test]
fn no_invitation_where_there_is_nowhere_to_go() {
    let mut rng = 99;
    for _ in 0..2000 {
        assert_ne!(pick(&mood(1.0, false), true, &mut rng).activity, Activity::Invite);
    }
}

#[test]
fn the_next_suggestion_comes_in_20_to_40_seconds_sooner_for_friends() {
    let mut rng = 7;
    for _ in 0..500 {
        let stranger = next_delay(0.0, &mut rng);
        assert!((20.0..=40.0).contains(&stranger));
        let friend = next_delay(1.0, &mut rng);
        assert!((12.0..=24.0).contains(&friend));
    }
}

#[test]
fn each_side_knows_its_part() {
    let p = Pick { activity: Activity::Chase, host_leads: true, secs: 10, seed: 3, friendly: true };
    let host = Plan::for_role(&p, true);
    let guest = Plan::for_role(&p, false);
    assert!(host.lead && !guest.lead);
    assert!(host.left_on_tie && !guest.left_on_tie);
    // Both go by the host's view of the friendship.
    assert!(host.friendly && guest.friendly);
}

#[test]
fn busy_pets_are_left_alone() {
    for id in [BehaviorId::Eating, BehaviorId::Sleeping, BehaviorId::Napping, BehaviorId::Playing, BehaviorId::Together] {
        assert!(busy(id), "{id:?}");
    }
    for id in [BehaviorId::Idle, BehaviorId::Lounging, BehaviorId::Observing, BehaviorId::Meandering] {
        assert!(!busy(id), "{id:?}");
    }
}

/// How far a pose reaches in front of `pos.x`, facing right.
fn front(id: PoseId) -> i32 {
    let pose = id.data();
    let l = pose_layout(pose, Point::new(0, 50), true);
    [(l.body, pose.body.sprite.width), (l.head, pose.head.sprite.width), (l.tail, pose.tail.sprite.width)]
        .iter()
        .map(|((x, _), w)| *x as i32 + *w as i32)
        .max()
        .unwrap()
}

#[test]
fn they_gather_close_without_overlapping() {
    use PoseId::*;
    let uses: [(Activity, &[PoseId]); 6] = [
        (Activity::PawPlay, &[PawingSideHappy, PawingSideHappy2, PawingSideNeutral]),
        (Activity::Invite, &[PawingSideHappy, PawingSideNeutral, SittingSideHappy]),
        (Activity::LeanIn, &[LeaningForwardSideStretch, KneadingSideHappy]),
        (Activity::Groom, &[SittingSideHappy, SittingLickingSideLickingLeg, SittingLickingSideLickingPaw]),
        (
            Activity::Lounge,
            &[LayingSideHappy, LayingSideNeutral, LayingSideNeutral2, LayingSideAloof, KneadingSideNeutral],
        ),
        (
            Activity::Nap,
            &[LayingSideContent, SleepingSideModest, SleepingSideCrossed, SleepingSideSploot, SleepingSideCurled],
        ),
    ];
    for (activity, poses) in uses {
        let spacing = activity.spacing().expect("gathers");
        for &pose in poses {
            assert!(spacing >= 2 * front(pose), "{activity:?} in {pose:?}: {spacing} < 2 x {}", front(pose));
        }
    }
}

fn plan(activity: Activity, lead: bool) -> Plan {
    Plan { activity, lead, secs: 6, seed: 4, left_on_tie: true, friendly: true }
}

fn setup(partner_x: i32) -> (GameContext, Character) {
    let mut ctx = GameContext::new(Led::new());
    ctx.scene_x_min = 10;
    ctx.scene_x_max = 300;
    ctx.together.partner = Some(Partner { id: [9; 6], x: partner_x, vx: 0.0, behavior: None });
    (ctx, Character::new(Point::new(20, 50)))
}

/// Run until it completes (or `max_s`), returning the state it ended in.
fn run(b: &mut TogetherBehavior, ctx: &mut GameContext, cat: &mut Character, max_s: f32) -> BehaviorState {
    for _ in 0..(max_s / DT) as usize {
        if b.update(ctx, cat, DT) == BehaviorState::Completed {
            return BehaviorState::Completed;
        }
    }
    BehaviorState::Running
}

#[test]
fn a_nap_together_gathers_then_naps_by_the_other_pet() {
    let (mut ctx, mut cat) = setup(150);
    let mut b = TogetherBehavior::new(plan(Activity::Nap, true));
    b.enter(&mut ctx, &mut cat);
    assert_eq!(run(&mut b, &mut ctx, &mut cat, 20.0), BehaviorState::Completed);
    // Facing the other pet, nap spacing from where it'll lie.
    let spacing = Activity::Nap.spacing().unwrap();
    assert_eq!((20 + 150) / 2 - spacing / 2, cat.pos.x);
    assert!(cat.mirror_h, "faces right, towards it");
    assert!(matches!(b.next(&ctx), Some(NextBehavior::Napping)));
    b.exit(&mut ctx, true);
    assert!(ctx.together.nap_here, "not off to the cat bed");
}

#[test]
fn grooming_and_lounging_carry_on_as_usual() {
    for (activity, expect) in [(Activity::Groom, BehaviorId::SelfGrooming), (Activity::Lounge, BehaviorId::Lounging)] {
        let (mut ctx, mut cat) = setup(150);
        let mut b = TogetherBehavior::new(plan(activity, false));
        b.enter(&mut ctx, &mut cat);
        assert_eq!(run(&mut b, &mut ctx, &mut cat, 20.0), BehaviorState::Completed);
        assert_eq!(b.next(&ctx).map(|n| n.id()), Some(expect));
    }
}

#[test]
fn calling_it_off_ends_it_with_nothing_after() {
    let (mut ctx, mut cat) = setup(150);
    let mut b = TogetherBehavior::new(plan(Activity::Nap, true));
    b.enter(&mut ctx, &mut cat);
    b.update(&mut ctx, &mut cat, DT);
    ctx.together.stop = true;
    assert_eq!(b.update(&mut ctx, &mut cat, DT), BehaviorState::Completed);
    assert!(b.next(&ctx).is_none());
    assert!(!ctx.together.stop, "the stop is used up");
}

#[test]
fn it_ends_when_the_other_pet_leaves() {
    let (mut ctx, mut cat) = setup(150);
    let mut b = TogetherBehavior::new(plan(Activity::LeanIn, true));
    b.enter(&mut ctx, &mut cat);
    b.update(&mut ctx, &mut cat, DT);
    ctx.together.partner = None;
    assert_eq!(b.update(&mut ctx, &mut cat, DT), BehaviorState::Completed);
    assert!(b.next(&ctx).is_none());
}

#[test]
fn cut_short_by_the_player_tells_the_other_pet() {
    let (mut ctx, mut cat) = setup(150);
    let mut b = TogetherBehavior::new(plan(Activity::PawPlay, true));
    b.enter(&mut ctx, &mut cat);
    b.exit(&mut ctx, false);
    assert!(ctx.together.aborted);
}

#[test]
fn a_zoom_stays_in_the_room() {
    let (mut ctx, mut cat) = setup(150);
    let mut zoomer = TogetherBehavior::new(Plan { secs: 60, ..plan(Activity::Chase, true) });
    zoomer.enter(&mut ctx, &mut cat);
    for _ in 0..(60.0 / DT) as usize {
        zoomer.update(&mut ctx, &mut cat, DT);
        assert!((ctx.scene_x_min..=ctx.scene_x_max).contains(&cat.pos.x), "at {}", cat.pos.x);
    }
}

#[test]
fn the_chaser_keeps_up_without_running_into_the_zoomer() {
    let (mut ctx, mut cat) = setup(200);
    let mut chaser = TogetherBehavior::new(Plan { secs: 30, ..plan(Activity::Chase, false) });
    chaser.enter(&mut ctx, &mut cat);
    // The zoomer runs right at 40 px/s from 200, turning at 290.
    let mut x = 200.0_f32;
    let mut vx = 40.0_f32;
    for _ in 0..(20.0 / DT) as usize {
        x += vx * DT;
        if x >= 290.0 || x <= 20.0 {
            vx = -vx;
        }
        ctx.together.partner = Some(Partner { id: [9; 6], x: x as i32, vx, behavior: Some(BehaviorId::Together) });
        chaser.update(&mut ctx, &mut cat, DT);
    }
    let gap = (cat.pos.x - x as i32).abs();
    assert!(gap > 10 && gap < 90, "gap {gap}");
}

#[test]
fn only_calm_pets_stop_for_a_sniff() {
    use catode32_core::together::calm;
    for id in [BehaviorId::Idle, BehaviorId::Observing, BehaviorId::Sniffing, BehaviorId::Stretching] {
        assert!(calm(id), "{id:?}");
    }
    for id in [
        BehaviorId::Zoomies,
        BehaviorId::Meandering,
        BehaviorId::GoTo,
        BehaviorId::Playing,
        BehaviorId::Eating,
        BehaviorId::Napping,
        BehaviorId::Greeting,
        BehaviorId::Together,
    ] {
        assert!(!calm(id), "{id:?}");
    }
}

#[test]
fn the_two_pets_agree_on_how_well_they_know_each_other() {
    use catode32_core::social_msg::{decode_vfr, encode_vfr};
    let id = [7; 6];
    let mut ctx = GameContext::new(Led::new());
    ctx.update_friend(id, "Pip", 300.0);
    // The other pet counted more (a visit that ended badly on our side).
    ctx.agree_friendship(id, "Pip", decode_vfr(&encode_vfr(600.0)).unwrap());
    assert_eq!(ctx.friendship_secs(&id), 600.0);
    // Less is ignored: both keep the larger.
    ctx.agree_friendship(id, "Pip", 100.0);
    assert_eq!(ctx.friendship_secs(&id), 600.0);
    // One we'd lost track of comes back.
    let other = [8; 6];
    ctx.agree_friendship(other, "Moss", 450.0);
    assert_eq!(ctx.friendship_secs(&other), 450.0);
    // Nothing on either side: no entry made.
    ctx.agree_friendship([9; 6], "Nobody", 0.0);
    assert_eq!(ctx.friendship_secs(&[9; 6]), 0.0);
}
