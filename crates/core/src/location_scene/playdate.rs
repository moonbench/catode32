//! Playdates and pet-to-pet sounds over ESP-NOW, for [`LocationScene`]:
//! the per-frame radio hook, the visit-state broadcasts, and reactions to
//! what the other pet does. Only boards with the `wifi` capability have
//! it; without it there is never a visit or a heard sound, and the scene
//! draws neither.

use super::*;

/// How long a heard-bubble overlay stays on screen after a `vocalize`
/// frame arrives (5.5 s).
const HEARD_FLASH_DURATION: f32 = 5.5;

/// Cap on consecutive Hearing-triggered hearings before we stop
/// interrupting whatever the cat is doing. Crowd control: if the last
/// 3 entries in `recent_behaviors` are all Hearing, the next vocalize
/// only shows the corner bubble.
const HEARING_CROWD_CAP: usize = 3;

/// Minimum on-screen x drift that triggers an out-of-cycle `vst `
/// broadcast. Picks up walking motion smoothly without spamming the
/// radio for every per-frame pixel nudge.
const VST_POS_DELTA: i32 = 4;

/// How long to wait for any `vst ` (or other visit traffic) from the
/// peer before declaring the playdate dead and tearing it down. The
/// peer is sending heartbeats every 3 s, so 10 s is comfortably
/// past three missed beats (a real silence).
const VISIT_SILENCE_TIMEOUT: f32 = 10.0;

/// World-pixel distance at which the inviter triggers a proximity
/// sniff exchange (`vprx`) with the visitor.
const SNIFF_PROXIMITY: i32 = 15;

/// Minimum seconds between consecutive proximity sniffs so the pets
/// don't endlessly head-butt each other.
const SNIFF_COOLDOWN: f32 = 30.0;

/// Inviter to invitee environment-sync broadcast interval.
const VENV_INTERVAL: f32 = 1.0;

/// Approximate length of the greeting sniff, used to size the
/// familiarity bubble shown over the visitor while it sniffs back.
const SNIFF_DURATION: f32 = 3.5;

/// How long the familiarity bubble stays above the visitor.
const VISITOR_BUBBLE_DURATION: f32 = SNIFF_DURATION + 0.5;

/// How long a peer's vocalize bubble stays above the visitor.
const VISITOR_VOCALIZE_DURATION: f32 = 4.0;

/// Chance the local cat answers a visiting peer's vocalization, and the
/// delay range (seconds) before it does.
const VOC_REPLY_CHANCE: f32 = 0.5;
const VOC_REPLY_DELAY_MIN: f32 = 1.0;
const VOC_REPLY_DELAY_MAX: f32 = 4.0;

/// Friendship level at or above which the visitor greets with a heart
/// instead of a question mark.
const FAMILIAR_THRESHOLD: f32 = 0.5;

impl LocationScene {
    /// Per-frame ESP-NOW dispatch hook. Called from [`Self::update`].
    /// Drains the manager's inbox, processes any `voc ` frames into a
    /// heard-bubble overlay + maybe-Hearing trigger, ticks the
    /// existing flash timer, and broadcasts a `voc ` of our own if
    /// the Vocalizing behavior asked us to.
    ///
    /// Whole method is a no-op when ESP-NOW has not been activated for
    /// this scene (the inbox stays empty and the broadcast no-ops).
    pub(super) fn tick_espnow(&mut self, ctx: &mut GameContext, dt: f32) {
        // Outgoing: behaviors set `pending_vocalize_broadcast` when
        // they want a sound to travel over the air; we read-and-clear
        // it here so the same vocalization only goes out once.
        if let Some(name) = ctx.pending_vocalize_broadcast.take() {
            if let Some(icon) = BubbleIcon::from_name(name) {
                if let Some(espnow) = ctx.espnow.as_mut() {
                    let frame = espnow_msg::encode_vocalize(icon);
                    espnow.send_broadcast(&frame);
                }
            }
        }

        // Visit silence timeout, checked before broadcast so a dead
        // peer can't keep the heartbeat going forever.
        if ctx.visit.is_some() {
            self.visit_silence_timer += dt;
            if self.visit_silence_timer >= VISIT_SILENCE_TIMEOUT {
                // Peer hasn't been heard in a while. End the visit
                // locally without notifying; they're probably gone.
                crate::espnow_manager::end_visit(ctx, false);
            }
        }

        // Outgoing: visit-state heartbeat. Only relevant while a
        // visit is active. Compute the local cat's instantaneous
        // velocity from the per-frame delta, then broadcast if pose
        // changed, position drifted past the delta threshold, or the
        // heartbeat fired.
        if let Some(visit) = ctx.visit.as_mut() {
            visit.play_time += dt;
            let peer_mac = visit.peer_mac;
            let role = visit.role;
            self.broadcast_vst(ctx, peer_mac, dt);
            self.broadcast_vbeh_on_change(ctx, peer_mac);
            self.maybe_proximity_sniff(ctx, peer_mac, role, dt);
            // Inviter is the authority on time-of-day during a
            // visit. Sending hour/minute/weather/season every ~1 s
            // keeps both screens visually in sync.
            if matches!(role, crate::context::VisitRole::Inviter) {
                self.venv_timer += dt;
                if self.venv_timer >= VENV_INTERVAL {
                    self.venv_timer = 0.0;
                    if let Some(espnow) = ctx.espnow.as_mut() {
                        let frame = espnow_msg::encode_venv(
                            ctx.time_hours,
                            ctx.time_minutes,
                            espnow_msg::weather_to_wire(ctx.weather),
                            espnow_msg::season_to_wire(ctx.season),
                        );
                        espnow.send_to(peer_mac, &frame);
                    }
                }
                // Sky event sync: any locally-spawned shooting star
                // gets relayed to the invitee so both screens see the
                // same streak. The `take_*` API ensures we only
                // broadcast each star once.
                if let Some((sx_pos, sy_pos, max_len, vx, vy)) =
                    self.sky.take_just_spawned_shooting_star()
                {
                    if let Some(espnow) = ctx.espnow.as_mut() {
                        let frame = espnow_msg::encode_vss(
                            sx_pos as i32,
                            sy_pos as i32,
                            max_len as i32,
                            vx as i32,
                            vy as i32,
                        );
                        espnow.send_to(peer_mac, &frame);
                    }
                }
                if let Some((idx, going_right, y, speed)) =
                    self.sky.take_just_spawned_sky_event()
                {
                    if let Some(espnow) = ctx.espnow.as_mut() {
                        let frame = espnow_msg::encode_vse(idx, going_right, y, speed);
                        espnow.send_to(peer_mac, &frame);
                    }
                }
            }
        } else {
            // Reset the vbeh memo so the next visit resends right
            // away rather than skipping if the cat happens to be in
            // the same behavior as the last visit.
            self.last_vbeh = None;
        }

        // Incoming: process every queued frame. `drain` returns an
        // owned vec so the manager borrow ends before we touch other
        // ctx fields (Hearing trigger reads stats, recent_behaviors,
        // etc.).
        let inbox = match ctx.espnow.as_mut() {
            Some(m) => m.drain(),
            None => Default::default(),
        };
        let peer_mac = ctx.visit.as_ref().map(|v| v.peer_mac);
        for item in inbox.iter() {
            if let Some(icon) = espnow_msg::decode_vocalize(&item.data) {
                if Some(item.src) == peer_mac && self.visitor.is_some() {
                    // The visiting pet made the sound: show it over
                    // their head rather than as a distant corner flash.
                    self.visit_silence_timer = 0.0;
                    self.handle_visitor_vocalize(ctx, icon);
                } else {
                    self.handle_heard_vocalize(ctx, icon);
                }
                continue;
            }
            if let Some(vst) = espnow_msg::decode_vst(&item.data) {
                if Some(item.src) == peer_mac {
                    self.visit_silence_timer = 0.0;
                }
                if let Some(visitor) = self.visitor.as_mut() {
                    visitor.apply_state(vst.x, vst.pose, vst.mirror, vst.vx);
                }
                continue;
            }
            if espnow_msg::matches_tag(espnow_msg::TAG_VBYE, &item.data) {
                if Some(item.src) == peer_mac {
                    // Peer is leaving. End locally without re-notifying.
                    crate::espnow_manager::end_visit(ctx, false);
                }
                continue;
            }
            if Some(item.src) == peer_mac {
                if let Some(peer_id) = espnow_msg::decode_vbeh(&item.data) {
                    self.visit_silence_timer = 0.0;
                    self.handle_peer_vbeh(ctx, peer_id);
                    continue;
                }
                if espnow_msg::matches_tag(espnow_msg::TAG_VGREET, &item.data) {
                    self.visit_silence_timer = 0.0;
                    self.handle_peer_vgreet(ctx);
                    continue;
                }
                if espnow_msg::matches_tag(espnow_msg::TAG_VPROX, &item.data) {
                    self.visit_silence_timer = 0.0;
                    self.handle_peer_vprox(ctx);
                    continue;
                }
                if let Some(env) = espnow_msg::decode_venv(&item.data) {
                    self.visit_silence_timer = 0.0;
                    // Invitee mirrors the inviter's clock + weather
                    // for the duration of the visit. We don't touch
                    // day_number or season_offset, those are local-only.
                    ctx.time_hours = env.hour.min(23);
                    ctx.time_minutes = env.minute.min(59);
                    ctx.weather = espnow_msg::weather_from_wire(env.weather);
                    ctx.season = espnow_msg::season_from_wire(env.season);
                    continue;
                }
                if let Some(ss) = espnow_msg::decode_vss(&item.data) {
                    self.visit_silence_timer = 0.0;
                    self.sky.spawn_shooting_star_from_packet(
                        ss.x as f32,
                        ss.y as f32,
                        ss.max_life as f32,
                        ss.sx as f32,
                        ss.sy as f32,
                    );
                    continue;
                }
                if let Some(se) = espnow_msg::decode_vse(&item.data) {
                    self.visit_silence_timer = 0.0;
                    self.sky.spawn_sky_event_from_packet(
                        se.event_idx,
                        se.going_right,
                        se.y,
                        se.speed,
                    );
                    continue;
                }
                if let Some(target_scene) = espnow_msg::decode_vloc(&item.data) {
                    self.visit_silence_timer = 0.0;
                    if target_scene != self.scene_id {
                        // Stage a scene swap. `update` checks
                        // `ctx.pending_scene` at the bottom of the
                        // frame and returns it; the scene manager
                        // then handles enter/exit. Our own follow-up
                        // `vloc` after enter doesn't cause a ping-pong
                        // because the peer will be in the same scene
                        // by then and the comparison short-circuits.
                        ctx.pending_scene = Some(target_scene);
                    }
                    continue;
                }
            }
        }

        // Drop the visitor cat after any end-visit path (vbye,
        // timeout, or someone else flipped `ctx.visit` to None).
        if ctx.visit.is_none() && self.visitor.is_some() {
            self.visitor = None;
            self.visitor_bubble = None;
            self.voc_reply_timer = 0.0;
        }

        // Extrapolate the visitor between packets + tick its
        // animation.
        if let Some(visitor) = self.visitor.as_mut() {
            visitor.update(dt);
        }

        self.tick_voc_reply(ctx, dt);

        // Tick the visitor's bubble.
        if let Some(b) = self.visitor_bubble.as_mut() {
            b.remaining -= dt;
            if b.remaining <= 0.0 {
                self.visitor_bubble = None;
            }
        }

        // Tick the active flash.
        if let Some(flash) = self.heard_flash.as_mut() {
            flash.remaining -= dt;
            flash.elapsed += dt;
            if flash.remaining <= 0.0 {
                self.heard_flash = None;
            }
        }
    }

    fn broadcast_vst(&mut self, ctx: &mut GameContext, peer_mac: [u8; 6], dt: f32) {
        let cur_x = self.character.pos.x;
        let cur_pose = self.character.pose_id;
        let cur_mirror = self.character.mirror_h;
        // Pixels per second over the last frame. Capped to keep
        // teleporting pets (scene swap, behavior snap) from generating
        // huge velocity spikes the visitor would extrapolate from.

        let raw_vx = if dt > 0.0 {
            (cur_x - self.prev_x_for_vx) as f32 / dt
        } else {
            0.0
        };
        let vx = raw_vx.clamp(-20.0, 20.0);
        // Update the per-frame baseline regardless of whether we
        // ended up broadcasting this tick.
        self.prev_x_for_vx = cur_x;

        self.vst_heartbeat += dt;
        let pose_changed = cur_pose != self.last_vst_pose;
        let pos_changed = self.last_vst_x == i32::MIN
            || (cur_x - self.last_vst_x).abs() >= VST_POS_DELTA;
        let stop_edge = vx == 0.0 && self.last_vst_vx != 0.0;
        let heartbeat = self.vst_heartbeat >= VST_HEARTBEAT;
        if !(pose_changed || pos_changed || stop_edge || heartbeat) {
            return;
        }
        let Some(espnow) = ctx.espnow.as_mut() else {
            return;
        };
        // Ensure the peer is registered for unicast; `start_session`
        // only adds the broadcast peer. Idempotent on repeat calls.
        espnow.add_peer(peer_mac);
        let frame = espnow_msg::encode_vst(cur_x, cur_pose, cur_mirror, vx);
        espnow.send_to(peer_mac, &frame);
        self.last_vst_x = cur_x;
        self.last_vst_pose = cur_pose;
        self.last_vst_vx = vx;
        self.vst_heartbeat = 0.0;
    }

    fn broadcast_vbeh_on_change(&mut self, ctx: &mut GameContext, peer_mac: [u8; 6]) {
        let cur = self.behaviors.current_id();
        if Some(cur) == self.last_vbeh {
            return;
        }
        self.last_vbeh = Some(cur);
        if let Some(espnow) = ctx.espnow.as_mut() {
            let frame = espnow_msg::encode_vbeh(cur);
            espnow.send_to(peer_mac, &frame);
        }
    }

    /// Inviter-only proximity check. When the local cat drifts close
    /// to the visitor and the per-pair cooldown has elapsed, trigger
    /// a sniff locally and tell the invitee to do the same.
    fn maybe_proximity_sniff(
        &mut self,
        ctx: &mut GameContext,
        peer_mac: [u8; 6],
        role: crate::context::VisitRole,
        dt: f32,
    ) {
        if self.sniff_cooldown > 0.0 {
            self.sniff_cooldown -= dt;
        }
        if !matches!(role, crate::context::VisitRole::Inviter) {
            return;
        }
        let Some(visitor) = self.visitor.as_ref() else {
            return;
        };
        if self.sniff_cooldown > 0.0 {
            return;
        }
        let dist = (self.character.pos.x - visitor.pos.x).abs();
        if dist > SNIFF_PROXIMITY {
            return;
        }
        // Don't interrupt a sniff already in progress.
        if self.behaviors.current_id() == BehaviorId::Greeting {
            self.sniff_cooldown = SNIFF_COOLDOWN;
            return;
        }
        // Trigger local sniff in place (no target_x, we're already
        // close), and tell the peer to do the same.
        ctx.pending_greeting_target_x = None;
        self.behaviors
            .trigger(NextBehavior::Greeting, ctx, &mut self.character);
        if let Some(espnow) = ctx.espnow.as_mut() {
            let frame = espnow_msg::encode_empty(espnow_msg::TAG_VPROX);
            espnow.send_to(peer_mac, &frame);
        }
        self.sniff_cooldown = SNIFF_COOLDOWN;
        self.show_visitor_bubble(ctx, peer_mac);
    }

    /// Pop a heart (familiar friend) or question mark (stranger) above
    /// the visitor, based on accumulated playtime with this peer.
    fn show_visitor_bubble(&mut self, ctx: &GameContext, peer_mac: [u8; 6]) {
        if self.visitor.is_none() {
            return;
        }
        let icon = if ctx.friendship_level(&peer_mac) >= FAMILIAR_THRESHOLD {
            BubbleIcon::Heart
        } else {
            BubbleIcon::Question
        };
        self.visitor_bubble = Some(VisitorBubble {
            icon,
            remaining: VISITOR_BUBBLE_DURATION,
            max: VISITOR_BUBBLE_DURATION,
        });
    }

    fn handle_peer_vbeh(&mut self, ctx: &mut GameContext, peer: BehaviorId) {
        if self.behaviors.current_id() == BehaviorId::Greeting {
            // Don't break a greeting/sniff with a mirrored idle.
            return;
        }
        if let Some(next) = mirror_for_peer(peer, ctx) {
            self.behaviors.trigger(next, ctx, &mut self.character);
        }
    }

    fn handle_peer_vgreet(&mut self, ctx: &mut GameContext) {
        if let Some(mac) = ctx.visit.as_ref().map(|v| v.peer_mac) {
            self.show_visitor_bubble(ctx, mac);
        }
        // Invitee receives the inviter's greeting kickoff. Walk
        // toward the inviter's spawn position.
        let target_x = self
            .visitor
            .as_ref()
            .map(|v| v.pos.x + GREETING_APPROACH_GAP)
            .unwrap_or(self.character.pos.x);
        if self.behaviors.current_id() != BehaviorId::Greeting {
            ctx.pending_greeting_target_x = Some(target_x);
            self.behaviors
                .trigger(NextBehavior::Greeting, ctx, &mut self.character);
        }
    }

    fn handle_peer_vprox(&mut self, ctx: &mut GameContext) {
        if self.behaviors.current_id() == BehaviorId::Greeting {
            return;
        }
        if let Some(mac) = ctx.visit.as_ref().map(|v| v.peer_mac) {
            self.show_visitor_bubble(ctx, mac);
        }
        // Sniff in place.
        ctx.pending_greeting_target_x = None;
        self.behaviors
            .trigger(NextBehavior::Greeting, ctx, &mut self.character);
    }

    /// The visiting pet vocalized: bubble above them, and maybe have our
    /// cat answer after a short pause.
    fn handle_visitor_vocalize(&mut self, ctx: &mut GameContext, icon: BubbleIcon) {
        use crate::rand::{rand_bool, rand_range_f32};
        self.visitor_bubble = Some(VisitorBubble {
            icon,
            remaining: VISITOR_VOCALIZE_DURATION,
            max: VISITOR_VOCALIZE_DURATION,
        });
        if self.voc_reply_timer <= 0.0 && rand_bool(&mut ctx.rng, VOC_REPLY_CHANCE) {
            self.voc_reply_timer =
                rand_range_f32(&mut ctx.rng, VOC_REPLY_DELAY_MIN, VOC_REPLY_DELAY_MAX);
        }
    }

    fn tick_voc_reply(&mut self, ctx: &mut GameContext, dt: f32) {
        if self.voc_reply_timer <= 0.0 {
            return;
        }
        self.voc_reply_timer -= dt;
        if self.voc_reply_timer > 0.0 {
            return;
        }
        self.voc_reply_timer = 0.0;
        if ctx.visit.is_none() {
            return;
        }
        if matches!(
            self.behaviors.current_id(),
            BehaviorId::Sleeping
                | BehaviorId::Eating
                | BehaviorId::BeingGroomed
                | BehaviorId::Vocalizing
        ) {
            return;
        }
        self.behaviors
            .trigger(NextBehavior::Vocalizing, ctx, &mut self.character);
    }

    fn handle_heard_vocalize(&mut self, ctx: &mut GameContext, icon: BubbleIcon) {
        // Corner is opposite the cat so the bubble doesn't overlap
        // the sprite. World-to-screen accuracy isn't important; the
        // scene midpoint is good enough.
        let mid = (ctx.scene_x_min + ctx.scene_x_max) / 2;
        let corner = if self.character.pos.x < mid {
            Corner::Right
        } else {
            Corner::Left
        };
        self.heard_flash = Some(HeardFlash {
            icon,
            corner,
            remaining: HEARD_FLASH_DURATION,
            elapsed: 0.0,
        });

        // Trigger Hearing behavior unless: cat is already hearing, or
        // the last few behaviors have been mostly Hearing (so we don't
        // pin the pet into an endless reaction loop).
        if self.behaviors.current_id() == BehaviorId::Hearing {
            return;
        }
        let recent_hearing_count = ctx
            .recent_behaviors
            .iter()
            .filter(|b| **b == BehaviorId::Hearing)
            .count();
        if recent_hearing_count >= HEARING_CROWD_CAP {
            return;
        }
        let icon_name = icon_to_name(icon);
        self.behaviors
            .trigger(NextBehavior::Hearing(icon_name), ctx, &mut self.character);
    }
}

/// "Mirror" table: given the peer's freshly-broadcast behavior id,
/// returns a [`NextBehavior`] we should consider triggering locally,
/// or `None` if the peer's behavior shouldn't propagate. The
/// returned behavior is gated by a probability + stat check, both
/// rolled here using `ctx.rng`. Entries and weights are tuned for
/// social-feel.
fn mirror_for_peer(peer: BehaviorId, ctx: &mut GameContext) -> Option<NextBehavior> {
    use crate::rand::rand_f32;
    let roll = rand_f32(&mut ctx.rng);
    match peer {
        BehaviorId::Zoomies if ctx.playfulness > 50.0 && roll < 0.40 => {
            Some(NextBehavior::Zoomies)
        }
        BehaviorId::Sleeping if ctx.energy < 60.0 && roll < 0.50 => {
            Some(NextBehavior::Napping)
        }
        BehaviorId::Napping if ctx.energy < 60.0 && roll < 0.40 => {
            Some(NextBehavior::Napping)
        }
        BehaviorId::Eating if ctx.fullness < 70.0 && roll < 0.60 => {
            Some(NextBehavior::Vocalizing)
        }
        BehaviorId::Vocalizing if roll < 0.30 => Some(NextBehavior::Vocalizing),
        BehaviorId::Stretching if roll < 0.30 => Some(NextBehavior::Stretching),
        BehaviorId::SelfGrooming if roll < 0.40 => Some(NextBehavior::SelfGrooming(false)),
        BehaviorId::Lounging if roll < 0.40 => Some(NextBehavior::Lounging),
        BehaviorId::Investigating if roll < 0.40 => Some(NextBehavior::Investigating),
        BehaviorId::Pawing if roll < 0.30 => Some(NextBehavior::Pawing),
        BehaviorId::Sniffing if roll < 0.35 => Some(NextBehavior::Sniffing),
        BehaviorId::Observing if roll < 0.35 => Some(NextBehavior::Observing),
        BehaviorId::Chattering if roll < 0.35 => Some(NextBehavior::Chattering),
        _ => None,
    }
}

/// Map a [`BubbleIcon`] to the `&'static str` the Hearing behavior
/// expects. Inverse of [`BubbleIcon::from_name`]. Used when a received
/// `voc ` frame needs to be handed off to the behavior layer.
fn icon_to_name(icon: BubbleIcon) -> Option<&'static str> {
    Some(match icon {
        BubbleIcon::Heart => "heart",
        BubbleIcon::Question => "question",
        BubbleIcon::Exclaim => "exclaim",
        BubbleIcon::Note => "note",
        BubbleIcon::Star => "star",
        BubbleIcon::Hunger => "hunger",
        BubbleIcon::Discomfort => "discomfort",
        BubbleIcon::Bored => "bored",
        BubbleIcon::Lonely => "lonely",
        BubbleIcon::Home => "home",
        BubbleIcon::Hot => "hot",
        BubbleIcon::Wet => "wet",
        BubbleIcon::Cold => "cold",
    })
}
