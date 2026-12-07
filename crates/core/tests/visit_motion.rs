//! A playdate visitor follows the peer's cat from sparse, late `vst `
//! frames: the sender only says what the receiver can't guess, and the
//! receiver carries the walk on between frames.

use catode32_core::{
    assets::character::PoseId,
    entities::visitor_cat::{Motion, MotionSender, VisitorCat, HEARTBEAT_S},
};
use embedded_graphics::prelude::Point;

const DT: f32 = 1.0 / 12.0;
/// From the sender's frame to the receiver applying it, about what the
/// radio takes on a bad moment.
const LATENCY: f32 = 0.3;

/// Walks a cat right at `speed` px/s for `walk_s`, then sits for
/// `sit_s`, relaying it with `LATENCY`. Returns the visitor's x every
/// frame, the visitor, the cat's final x and how many frames were sent.
fn relay(speed: f32, walk_s: f32, sit_s: f32) -> (Vec<i32>, VisitorCat, i32, usize) {
    let mut x = 40;
    let mut accum = 0.0;
    let mut sender = MotionSender::new(x);
    let mut visitor = VisitorCat::new(Point::new(x, 50));
    let mut in_flight: Vec<(f32, Motion)> = Vec::new();
    let mut trail = Vec::new();
    let mut sent = 0;
    let frames = ((walk_s + sit_s) / DT) as usize;
    for i in 0..frames {
        let t = i as f32 * DT;
        let walking = t < walk_s;
        if walking {
            // As `behaviors::common::step_walker` does it.
            accum += speed * DT;
            let whole = accum as i32;
            accum -= whole as f32;
            x += whole;
        }
        let pose = if walking { PoseId::WalkingSideNeutral } else { PoseId::SittingSideNeutral };
        if let Some(m) = sender.tick(x, pose, true, DT) {
            in_flight.push((t + LATENCY, m));
            sent += 1;
        }
        while in_flight.first().is_some_and(|(at, _)| *at <= t) {
            let (_, m) = in_flight.remove(0);
            visitor.apply_state(m.x, m.pose, m.mirror, m.vx);
        }
        visitor.update(DT, 0, 1000);
        trail.push(visitor.pos.x);
    }
    (trail, visitor, x, sent)
}

#[test]
fn the_visitor_walks_on_between_frames_without_lurching_back() {
    for speed in [10.0, 12.0, 20.0, 50.0] {
        let (trail, _, _, _) = relay(speed, 4.0, 0.0);
        // Once it's set off, it moves forward nearly every frame...
        let start = trail.iter().position(|&x| x != trail[0]).expect("visitor set off");
        let stalls = trail[start..].windows(2).filter(|w| w[1] == w[0]).count();
        assert!(stalls * 4 < trail.len() - start, "{speed} px/s: stalled {stalls} frames: {trail:?}");
        // ...and never back.
        assert!(trail.windows(2).all(|w| w[1] >= w[0]), "{speed} px/s: stepped back: {trail:?}");
    }
}

#[test]
fn the_visitor_ends_where_the_cat_sat_down() {
    for speed in [10.0, 12.0, 20.0, 50.0] {
        let (_, visitor, x, _) = relay(speed, 3.0, 1.5);
        assert_eq!(visitor.pose_id, PoseId::SittingSideNeutral);
        assert_eq!(visitor.vx, 0.0);
        assert_eq!(visitor.pos.x, x, "{speed} px/s");
    }
}

#[test]
fn a_still_cat_only_sends_heartbeats() {
    let (_, _, _, sent) = relay(0.0, 0.0, 10.0);
    // The first frame, then one per heartbeat (the last may fall just
    // past the end).
    let beats = (10.0 / HEARTBEAT_S) as usize;
    assert!(sent == beats || sent == beats + 1, "sent {sent}");
}
