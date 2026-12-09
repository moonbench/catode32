//! Playdates and pet-to-pet sounds over Bluetooth, for [`LocationScene`]:
//! the per-frame radio hook, the visit-state broadcasts, and reactions to
//! what the other pet does. Only boards with the `ble` capability have
//! it; without it there is never a visit or a heard sound, and the scene
//! draws neither.

use crate::social_link::{self, PeerAddr};

use super::*;

/// How long a heard-bubble overlay stays on screen after a `vocalize`
/// frame arrives (5.5 s).
const HEARD_FLASH_DURATION: f32 = 5.5;

/// Cap on consecutive Hearing-triggered hearings before we stop
/// interrupting whatever the cat is doing. Crowd control: if the last
/// 3 entries in `recent_behaviors` are all Hearing, the next vocalize
/// only shows the corner bubble.
const HEARING_CROWD_CAP: usize = 3;

/// How long to wait for any `vst ` (or other visit traffic) from the
/// peer before declaring the playdate dead and tearing it down. The
/// peer sends its state at least every second, so 10 s is a real
/// silence, not a few missed frames.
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
    /// Per-frame pet-to-pet hook. Called from [`Self::update`].
    /// Drains the link's inbox, processes any `voc ` frames into a
    /// heard-bubble overlay + maybe-Hearing trigger, ticks the
    /// existing flash timer, and broadcasts a `voc ` of our own if
    /// the Vocalizing behavior asked us to.
    ///
    /// Whole method is a no-op when no scene is listening for other
    /// pets (the inbox stays empty and the broadcast no-ops).
    pub(super) fn tick_social(&mut self, ctx: &mut GameContext, dt: f32) {
        // Outgoing: behaviors set `pending_vocalize_broadcast` when
        // they want a sound to travel over the air; we read-and-clear
        // it here so the same vocalization only goes out once.
        if let Some(name) = ctx.pending_vocalize_broadcast.take() {
            if let Some(icon) = BubbleIcon::from_name(name) {
                social_link::send_broadcast(ctx, &social_msg::encode_vocalize(icon));
            }
        }

        // Visit silence timeout, checked before broadcast so a dead
        // peer can't keep the heartbeat going forever.
        if ctx.visit.is_some() {
            self.visit_silence_timer += dt;
            if self.visit_silence_timer >= VISIT_SILENCE_TIMEOUT {
                // Peer hasn't been heard in a while. End the visit
                // locally without notifying; they're probably gone.
                crate::social_link::end_visit(ctx, false);
            }
        }

        // Outgoing: visit-state heartbeat. Only relevant while a
        // visit is active. Compute the local cat's instantaneous
        // velocity from the per-frame delta, then broadcast if pose
        // changed, position drifted past the delta threshold, or the
        // heartbeat fired.
        if let Some(visit) = ctx.visit.as_mut() {
            visit.play_time += dt;
            let peer_addr = visit.peer_addr;
            let peer_id = visit.peer_id;
            let role = visit.role;
            self.broadcast_vst(ctx, peer_addr, dt);
            self.broadcast_vbeh_on_change(ctx, peer_addr);
            self.maybe_proximity_sniff(ctx, peer_addr, peer_id, role, dt);
            // Inviter is the authority on time-of-day during a
            // visit. Sending hour/minute/weather/season every ~1 s
            // keeps both screens visually in sync.
            if matches!(role, crate::context::VisitRole::Inviter) {
                self.venv_timer += dt;
                if self.venv_timer >= VENV_INTERVAL {
                    self.venv_timer = 0.0;
                    let frame = social_msg::encode_venv(
                        ctx.time_hours,
                        ctx.time_minutes,
                        social_msg::weather_to_wire(ctx.weather),
                        social_msg::season_to_wire(ctx.season),
                    );
                    social_link::send_to(ctx, peer_addr, &frame);
                }
                // Sky event sync: any locally-spawned shooting star
                // gets relayed to the invitee so both screens see the
                // same streak. The `take_*` API ensures we only
                // broadcast each star once.
                if let Some((sx_pos, sy_pos, max_len, vx, vy)) =
                    self.sky.take_just_spawned_shooting_star()
                {
                    let frame = social_msg::encode_vss(
                        sx_pos as i32,
                        sy_pos as i32,
                        max_len as i32,
                        vx as i32,
                        vy as i32,
                    );
                    social_link::send_to(ctx, peer_addr, &frame);
                }
                if let Some((idx, going_right, y, speed)) =
                    self.sky.take_just_spawned_sky_event()
                {
                    let frame = social_msg::encode_vse(idx, going_right, y, speed);
                    social_link::send_to(ctx, peer_addr, &frame);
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
        let inbox = social_link::drain();
        let peer_addr = ctx.visit.as_ref().map(|v| v.peer_addr);
        for item in inbox.iter() {
            if let Some(icon) = social_msg::decode_vocalize(&item.data) {
                if Some(item.src) == peer_addr && self.visitor.is_some() && self.peer_here(ctx) {
                    // The visiting pet made the sound: show it over
                    // their head rather than as a distant corner flash.
                    self.visit_silence_timer = 0.0;
                    self.handle_visitor_vocalize(ctx, icon);
                } else {
                    self.handle_heard_vocalize(ctx, icon);
                }
                continue;
            }
            if let Some(vst) = social_msg::decode_vst(&item.data) {
                if Some(item.src) == peer_addr {
                    self.visit_silence_timer = 0.0;
                    self.handle_peer_state(ctx, &vst);
                }
                continue;
            }
            if social_msg::matches_tag(social_msg::TAG_VBYE, &item.data) {
                if Some(item.src) == peer_addr {
                    // Peer is leaving. End locally without re-notifying.
                    crate::social_link::end_visit(ctx, false);
                }
                continue;
            }
            if Some(item.src) == peer_addr {
                if let Some(peer_id) = social_msg::decode_vbeh(&item.data) {
                    self.visit_silence_timer = 0.0;
                    self.handle_peer_vbeh(ctx, peer_id);
                    continue;
                }
                if social_msg::matches_tag(social_msg::TAG_VGREET, &item.data) {
                    self.visit_silence_timer = 0.0;
                    self.handle_peer_vgreet(ctx);
                    continue;
                }
                if social_msg::matches_tag(social_msg::TAG_VPROX, &item.data) {
                    self.visit_silence_timer = 0.0;
                    self.handle_peer_vprox(ctx);
                    continue;
                }
                if let Some(env) = social_msg::decode_venv(&item.data) {
                    self.visit_silence_timer = 0.0;
                    // Invitee mirrors the inviter's clock + weather
                    // for the duration of the visit. We don't touch
                    // day_number or season_offset, those are local-only.
                    ctx.time_hours = env.hour.min(23);
                    ctx.time_minutes = env.minute.min(59);
                    ctx.weather = social_msg::weather_from_wire(env.weather);
                    ctx.season = social_msg::season_from_wire(env.season);
                    continue;
                }
                if let Some(ss) = social_msg::decode_vss(&item.data) {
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
                if let Some(se) = social_msg::decode_vse(&item.data) {
                    self.visit_silence_timer = 0.0;
                    self.sky.spawn_sky_event_from_packet(
                        se.event_idx,
                        se.going_right,
                        se.y,
                        se.speed,
                    );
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
            visitor.update(dt, ctx.scene_x_min, ctx.scene_x_max);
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

    fn broadcast_vst(&mut self, ctx: &mut GameContext, peer_addr: PeerAddr, dt: f32) {
        if ctx.accessory_worn != self.vst_accessory {
            // Show the peer the change now, not at the next heartbeat.
            self.vst_accessory = ctx.accessory_worn;
            self.vst.resend();
        }
        let c = &self.character;
        let Some(m) = self.vst.tick(c.pos.x, c.pose_id, c.mirror_h, dt) else {
            return;
        };
        let Some((room, moves)) = ctx.visit.as_ref().map(|v| v.room.state()) else {
            return;
        };
        let frame = social_msg::encode_vst(m.x, m.pose, m.mirror, m.vx, room, moves, ctx.accessory_worn);
        social_link::send_to(ctx, peer_addr, &frame);
    }

    /// The peer's `vst `: which room it's in (following it there if it
    /// moved last), and its cat's pose and motion.
    fn handle_peer_state(&mut self, ctx: &mut GameContext, vst: &social_msg::DecodedVst) {
        let Some(visit) = ctx.visit.as_mut() else {
            return;
        };
        let was_here = visit.room.peer_room() == Some(self.scene_id);
        if let Some(room) = vst.room {
            let peer_leads_ties = matches!(visit.role, crate::context::VisitRole::Invitee);
            if let Some(go) = visit.room.heard(room, vst.moves, peer_leads_ties) {
                // `update` returns it at the end of the frame.
                ctx.pending_scene = Some(go);
            }
        }
        if !self.peer_here(ctx) {
            return;
        }
        if !was_here {
            // It just arrived: show it our cat now, not at our next
            // change or heartbeat.
            self.vst.resend();
        }
        if let Some(visitor) = self.visitor.as_mut() {
            visitor.apply_state(vst.x, vst.pose, vst.mirror, vst.vx);
            visitor.accessory = vst.accessory;
        }
    }

    fn broadcast_vbeh_on_change(&mut self, ctx: &mut GameContext, peer_addr: PeerAddr) {
        let cur = self.behaviors.current_id();
        if Some(cur) == self.last_vbeh {
            return;
        }
        self.last_vbeh = Some(cur);
        social_link::send_to(ctx, peer_addr, &social_msg::encode_vbeh(cur));
    }

    /// Inviter-only proximity check. When the local cat drifts close
    /// to the visitor and the per-pair cooldown has elapsed, trigger
    /// a sniff locally and tell the invitee to do the same.
    fn maybe_proximity_sniff(
        &mut self,
        ctx: &mut GameContext,
        peer_addr: PeerAddr,
        peer_id: [u8; 6],
        role: crate::context::VisitRole,
        dt: f32,
    ) {
        if self.sniff_cooldown > 0.0 {
            self.sniff_cooldown -= dt;
        }
        if !matches!(role, crate::context::VisitRole::Inviter) || !self.peer_here(ctx) {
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
        social_link::send_to(ctx, peer_addr, &social_msg::encode_empty(social_msg::TAG_VPROX));
        self.sniff_cooldown = SNIFF_COOLDOWN;
        self.show_visitor_bubble(ctx, peer_id);
    }

    /// Pop a heart (familiar friend) or question mark (stranger) above
    /// the visitor, based on accumulated playtime with this peer.
    fn show_visitor_bubble(&mut self, ctx: &GameContext, peer_id: [u8; 6]) {
        if self.visitor.is_none() {
            return;
        }
        let icon = if ctx.friendship_level(&peer_id) >= FAMILIAR_THRESHOLD {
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
        if let Some(id) = ctx.visit.as_ref().map(|v| v.peer_id) {
            self.show_visitor_bubble(ctx, id);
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
        if let Some(id) = ctx.visit.as_ref().map(|v| v.peer_id) {
            self.show_visitor_bubble(ctx, id);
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
