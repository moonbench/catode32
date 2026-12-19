//! Two pets greeting or sniffing on a playdate stand nose to nose, not on
//! top of each other, whatever positions each side's view starts from.

use catode32_core::{
    assets::character::PoseId,
    behaviors::greeting::{facing_spot, SNIFF_SPACING},
    character::pose_layout,
};
use embedded_graphics::prelude::Point;

/// Each side works out its own spot from its own view.
fn spots(inviter_x: i32, invitee_x: i32) -> (i32, i32) {
    let a = facing_spot(inviter_x, invitee_x, true);
    let b = facing_spot(invitee_x, inviter_x, false);
    // Each faces the other once there.
    assert_eq!(a.face_x > a.stand_x, b.stand_x > a.stand_x, "inviter faces away");
    assert_eq!(b.face_x > b.stand_x, a.stand_x > b.stand_x, "invitee faces away");
    (a.stand_x, b.stand_x)
}

#[test]
fn they_end_up_sniffing_distance_apart() {
    for (a, b) in [(32, 96), (10, 200), (70, 64), (64, 70), (50, 51), (51, 50), (-5, 3), (80, 80)] {
        let (sa, sb) = spots(a, b);
        assert_eq!((sa - sb).abs(), SNIFF_SPACING, "from {a} and {b}");
        // Each keeps its own side.
        if a != b {
            assert_eq!(sa < sb, a < b, "from {a} and {b}");
        }
    }
}

#[test]
fn level_with_each_other_the_inviter_takes_the_left() {
    let (sa, sb) = spots(80, 80);
    assert!(sa < sb);
}

#[test]
fn sniffing_noses_meet_without_the_cats_overlapping() {
    // How far the sniffing pose reaches in front of `pos.x`, facing right.
    let pose = PoseId::StandingSideSniffing.data();
    let layout = pose_layout(pose, Point::new(0, 50), true);
    let nose = layout.head.0 as i32 + pose.head.sprite.width as i32;
    let gap = SNIFF_SPACING - 2 * nose;
    assert!((0..=4).contains(&gap), "noses {gap} px apart");
}

// --- Greeting a friend -------------------------------------------------------

use catode32_core::{
    behavior::{Behavior, BehaviorState},
    behaviors::greeting::{GreetingBehavior, CHEERS, CHEER_S},
    context::{GameContext, VisitRole, VisitState},
    entities::character::Character,
    led::Led,
};

const DT: f32 = 1.0 / 12.0;

/// A context on a visit with a pet we've played with for `secs` before.
fn visiting(secs: f32) -> GameContext {
    let mut ctx = GameContext::new(Led::new());
    let visit = VisitState {
        peer_addr: [1; 6],
        peer_id: [2; 6],
        peer_name: heapless::String::new(),
        role: VisitRole::Inviter,
        play_time: secs,
        greeted: true,
        room: Default::default(),
        guest: None,
        peer_protocol: 0,
    };
    ctx.record_visit_end(&visit);
    ctx.visit = Some(visit);
    ctx
}

/// Sniff in place; returns how long it took and the pose it ended in.
fn greet(ctx: &mut GameContext) -> (f32, PoseId) {
    let mut cat = Character::new(Point::new(60, 50));
    let mut g = GreetingBehavior::new();
    g.enter(ctx, &mut cat);
    let mut t = 0.0;
    while g.update(ctx, &mut cat, DT) == BehaviorState::Running {
        t += DT;
        assert!(t < 20.0);
    }
    (t, g.pose())
}

#[test]
fn a_friend_is_greeted_gladly_and_a_stranger_warily() {
    let (friend_t, friend_pose) = greet(&mut visiting(900.0));
    let (stranger_t, stranger_pose) = greet(&mut visiting(0.0));
    assert_eq!(friend_pose, PoseId::SittingSideHappy);
    assert_eq!(stranger_pose, PoseId::SittingSideNeutral);
    // The friend's cheers take a little longer than a stranger's pause.
    let cheers = CHEERS as f32 * CHEER_S;
    assert!((friend_t - stranger_t - (cheers - 2.0)).abs() < 2.0 * DT, "{friend_t} vs {stranger_t}");
}
