//! Playdates and pet-to-pet sounds over Bluetooth, for [`LocationScene`]:
//! the per-frame radio hook, the visit-state broadcasts, and reactions to
//! what the other pet does. Only boards with the `ble` capability have
//! it; without it there is never a visit or a heard sound, and the scene
//! draws neither.

use crate::social_link::{self, PeerAddr};

use super::{
    companion::{OtherPet, Tell},
    *,
};

/// How long a heard-bubble overlay stays on screen after a `vocalize`
/// frame arrives (5.5 s).
const HEARD_FLASH_DURATION: f32 = 5.5;

/// Cap on consecutive Hearing-triggered hearings before we stop
/// interrupting whatever the cat is doing. Crowd control: if the last
/// 3 entries in `recent_behaviors` are all Hearing, the next vocalize
/// only shows the corner bubble.
const HEARING_CROWD_CAP: usize = 3;

/// How long to wait for any `vst ` (or other visit traffic) from the
/// peer before declaring the playdate dead and tearing it down.
const VISIT_SILENCE_TIMEOUT: f32 = social_link::VISIT_SILENCE_S;

/// Inviter to invitee environment-sync broadcast interval.
const VENV_INTERVAL: f32 = 1.0;

impl LocationScene {
    /// Per-frame pet-to-pet radio hook, called from
    /// [`Self::tick_company`]. Drains the link's inbox, processes any
    /// `voc ` frames into a heard-bubble overlay + maybe-Hearing trigger,
    /// ticks the existing flash timer, sends `our_meow` (a sound our pet
    /// made), and runs a playdate's radio side.
    ///
    /// Only pets outdoors call to the neighbours and hear them. That goes
    /// by the room, not by whether the radio is up, which it can be
    /// indoors too. On a playdate the two pets hear each other anywhere.
    pub(super) fn tick_social(&mut self, ctx: &mut GameContext, dt: f32, our_meow: Option<&'static str>) {
        let outdoors = crate::behaviors::common::is_outdoor(self.scene_id);
        // Outgoing: behaviors set `pending_vocalize_broadcast` when
        // they want a sound to travel over the air.
        if let Some(icon) = our_meow.and_then(BubbleIcon::from_name) {
            let frame = social_msg::encode_vocalize(icon);
            match ctx.visit.as_ref().map(|v| v.peer_addr) {
                Some(peer) => social_link::send_to(ctx, peer, &frame),
                None if outdoors => social_link::send_broadcast(ctx, &frame),
                None => {}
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
            let role = visit.role;
            self.broadcast_vst(ctx, peer_addr, dt);
            // The guest is at the inviter's place: every second the
            // inviter says how it looks (clock, weather, sky, station,
            // and a fingerprint of this room's plants).
            if let Some(guest) = crate::visit_world::guest_mut(ctx) {
                guest.ask_cooldown = (guest.ask_cooldown - dt).max(0.0);
            }
            if matches!(role, crate::context::VisitRole::Inviter) {
                self.venv_timer += dt;
                if self.venv_timer >= VENV_INTERVAL {
                    self.venv_timer = 0.0;
                    let env = crate::visit_world::HostEnv::of(ctx, self.scene_id);
                    social_link::send_to(ctx, peer_addr, &social_msg::encode_venv(&env));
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
                if let Some(birds) = self.sky.take_just_spawned_birds() {
                    social_link::send_to(ctx, peer_addr, &social_msg::encode_vbd(birds));
                }
            }
        }

        // Incoming: process every queued frame. `drain` returns an
        // owned vec so the manager borrow ends before we touch other
        // ctx fields (Hearing trigger reads stats, recent_behaviors,
        // etc.).
        let inbox = social_link::drain();
        let peer_addr = ctx.visit.as_ref().map(|v| v.peer_addr);
        for item in inbox.iter() {
            if let Some(icon) = social_msg::decode_vocalize(&item.data) {
                if Some(item.src) == peer_addr && self.remote().is_some() && self.peer_here(ctx) {
                    // The visiting pet made the sound: show it over
                    // their head rather than as a distant corner flash.
                    self.visit_silence_timer = 0.0;
                    self.handle_visitor_vocalize(ctx, icon);
                } else if outdoors || peer_addr.is_some() {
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
                if self.handle_game_frame(ctx, &item.data) {
                    self.visit_silence_timer = 0.0;
                    continue;
                }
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
                    self.handle_host_env(ctx, &env);
                    continue;
                }
                if let Some(room) = social_msg::decode_vwq(&item.data) {
                    self.visit_silence_timer = 0.0;
                    self.answer_room_request(ctx, room);
                    continue;
                }
                if let Some(seed) = social_msg::decode_vsd(&item.data) {
                    self.visit_silence_timer = 0.0;
                    if let Some(guest) = crate::visit_world::guest_mut(ctx) {
                        if guest.host_seed != Some(seed) {
                            guest.host_seed = Some(seed);
                            self.sky.reseed_stars(seed);
                        }
                    }
                    continue;
                }
                if let Some(chunk) = social_msg::decode_vpl(&item.data) {
                    self.visit_silence_timer = 0.0;
                    if let Some(guest) = crate::visit_world::guest_mut(ctx) {
                        guest.plants.take_chunk(&chunk);
                    }
                    continue;
                }
                if let Some(secs) = social_msg::decode_vfr(&item.data) {
                    self.visit_silence_timer = 0.0;
                    if let Some(visit) = ctx.visit.as_ref() {
                        let (id, name) = (visit.peer_id, visit.peer_name.clone());
                        ctx.agree_friendship(id, name.as_str(), secs);
                    }
                    continue;
                }
                if let Some(msg) = social_msg::decode_vtg(&item.data) {
                    self.visit_silence_timer = 0.0;
                    self.handle_together(ctx, msg);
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
                if let Some(birds) = social_msg::decode_vbd(&item.data) {
                    self.visit_silence_timer = 0.0;
                    self.sky.spawn_birds_from_packet(birds);
                    continue;
                }
            }
        }

        // Drop the visitor cat after any end-visit path (vbye,
        // timeout, or someone else flipped `ctx.visit` to None).
        if ctx.visit.is_none() && self.remote().is_some() {
            self.other = None;
            self.visitor_bubble = None;
            self.voc_reply_timer = 0.0;
        }

        // Extrapolate the visitor between packets + tick its
        // animation.
        if let Some(OtherPet::Remote(visitor)) = self.other.as_mut() {
            visitor.update(dt, ctx.scene_x_min, ctx.scene_x_max);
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
        let frame = social_msg::encode_vst(m.x, m.pose, m.mirror, m.vx, room, moves, ctx.accessory_worn, ctx.wetness.level());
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
        if let Some(OtherPet::Remote(visitor)) = self.other.as_mut() {
            visitor.apply_state(vst.x, vst.pose, vst.mirror, vst.vx);
            visitor.accessory = vst.accessory;
            visitor.wetness = vst.wetness;
        }
    }

    /// As the guest: show the host's place, and ask for this room's
    /// plants (and the host's seed) when what we have is out of date.
    fn handle_host_env(&mut self, ctx: &mut GameContext, env: &crate::visit_world::HostEnv) {
        let Some(guest) = crate::visit_world::guest_mut(ctx) else {
            return;
        };
        // Until now the sky showed our own weather: don't watch it turn into
        // the host's.
        if !core::mem::replace(&mut guest.host_seen, true) {
            self.sky.forget_weather();
        }
        env.show(ctx);
        let Some(room) = env.room.filter(|r| *r == self.scene_id) else {
            return;
        };
        let peer_addr = ctx.visit.as_ref().map(|v| v.peer_addr);
        let Some(guest) = crate::visit_world::guest_mut(ctx) else {
            return;
        };
        let stale = !guest.plants.is_current(room, env.plants_hash) || guest.host_seed.is_none();
        if !stale || guest.ask_cooldown > 0.0 {
            return;
        }
        guest.ask_cooldown = 1.0;
        if let (Some(addr), Some(frame)) = (peer_addr, social_msg::encode_vwq(room)) {
            social_link::send_to(ctx, addr, &frame);
        }
    }

    /// As the host: the guest wants this room. Send our seed and the
    /// room's plants; a request for a room we've since left waits for the
    /// guest to follow us.
    fn answer_room_request(&mut self, ctx: &mut GameContext, room: crate::scene::SceneId) {
        let Some(visit) = ctx.visit.as_ref() else {
            return;
        };
        if visit.role != crate::context::VisitRole::Inviter || room != self.scene_id {
            return;
        }
        let peer_addr = visit.peer_addr;
        send_room(ctx, peer_addr, room);
    }

    /// Entering a room during a visit: the host sends its plants here
    /// straight away, and the guest asks for them, so the room needn't
    /// wait (behind a black screen) for the host's next update.
    pub(super) fn share_room_on_enter(&mut self, ctx: &mut GameContext) {
        let Some(visit) = ctx.visit.as_ref() else {
            return;
        };
        let peer_addr = visit.peer_addr;
        // First room of the visit: say how long we've played together by
        // our count, so the two pets agree whether they're friends.
        // And which games we can play together, over the link this time.
        if !visit.greeted {
            let secs = ctx.friendship_secs(&visit.peer_id);
            social_link::send_to(ctx, peer_addr, &social_msg::encode_vfr(secs));
            let ver = social_msg::encode_ver(&social_msg::PeerVersion::OURS);
            social_link::send_to(ctx, peer_addr, &ver);
        }
        match visit.role {
            crate::context::VisitRole::Inviter => send_room(ctx, peer_addr, self.scene_id),
            crate::context::VisitRole::Invitee => {
                if let Some(frame) = social_msg::encode_vwq(self.scene_id) {
                    social_link::send_to(ctx, peer_addr, &frame);
                }
                if let Some(guest) = crate::visit_world::guest_mut(ctx) {
                    guest.ask_cooldown = 1.0;
                }
            }
        }
    }

    /// Games between the players (see [`crate::versus`]): the other
    /// pet's version, its invites, and an answer for frames about a match
    /// that isn't here. False for any other frame.
    fn handle_game_frame(&mut self, ctx: &mut GameContext, data: &[u8]) -> bool {
        if let Some(version) = social_msg::decode_ver(data) {
            if let Some(visit) = ctx.visit.as_mut() {
                visit.peer_protocol = version.protocol;
            }
            return true;
        }
        if let Some((id, game, seed)) = social_msg::decode_vgi(data) {
            let showing = self.game_invite.is_some_and(|(m, _)| m.id == id);
            if showing || self.declined_game == Some(id) {
                return true;
            }
            let Some(game) = crate::versus::Game::from_wire(game) else {
                // A game from a later firmware.
                crate::scenes::versus::answer_invite(ctx, id, false);
                return true;
            };
            let name = ctx.visit.as_ref().map(|v| v.peer_name.clone()).unwrap_or_default();
            let mut text: heapless::String<64> = heapless::String::new();
            crate::i18n::substitute(
                &mut text,
                t!("{name} wants to play {game}!"),
                &[("name", name.as_str()), ("game", game.name())],
            );
            self.invite_confirm.open(text.as_str());
            self.game_invite = Some((crate::versus::Match { id, game, i_invited: false, seed }, 0.0));
            // The prompt goes over the room, so the menu closes.
            self.menu_active = false;
            return true;
        }
        if let Some((id, _)) = social_msg::decode_vgq(data) {
            if self.game_invite.is_some_and(|(m, _)| m.id == id) {
                self.game_invite = None;
                self.invite_confirm.close();
            }
            return true;
        }
        if social_msg::match_frame_id(data).is_some() {
            crate::scenes::versus::answer_stray(ctx, data);
            return true;
        }
        false
    }

    /// The other player's game invite, while it's up: yes goes to the
    /// game, no (or too long) tells them. `None` when there's none.
    pub(super) fn answer_game_invite(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut crate::input::Buttons,
        dt: f32,
    ) -> Option<Option<SceneId>> {
        use crate::ui::confirm::ConfirmResult;
        let (m, shown) = self.game_invite.as_mut()?;
        let m = *m;
        *shown += dt;
        let too_long = *shown >= crate::scenes::versus::ANSWER_TIMEOUT_S || ctx.visit.is_none();
        match (self.invite_confirm.handle_input(buttons), too_long) {
            (ConfirmResult::Confirmed, _) => {
                self.game_invite = None;
                crate::scenes::versus::answer_invite(ctx, m.id, true);
                ctx.versus = Some(m);
                Some(Some(m.game.scene()))
            }
            (ConfirmResult::Cancelled, _) | (ConfirmResult::Pending, true) => {
                self.game_invite = None;
                self.invite_confirm.close();
                self.declined_game = Some(m.id);
                crate::scenes::versus::answer_invite(ctx, m.id, false);
                Some(None)
            }
            (ConfirmResult::Pending, false) => Some(None),
        }
    }

    /// The playdate's other pet, while there is one.
    fn remote(&self) -> Option<&VisitorCat> {
        match self.other.as_ref() {
            Some(OtherPet::Remote(v)) => Some(v),
            _ => None,
        }
    }

    /// Tell the playdate's other pet something, over the link.
    pub(super) fn tell_peer(&mut self, ctx: &mut GameContext, msg: Tell) {
        let Some(peer_addr) = ctx.visit.as_ref().map(|v| v.peer_addr) else {
            return;
        };
        match msg {
            Tell::Greet => social_link::send_to(ctx, peer_addr, &social_msg::encode_empty(social_msg::TAG_VGREET)),
            Tell::Prox => social_link::send_to(ctx, peer_addr, &social_msg::encode_empty(social_msg::TAG_VPROX)),
            Tell::Together(m) => social_link::send_to(ctx, peer_addr, &social_msg::encode_vtg(&m)),
            Tell::Behavior(b) => social_link::send_to(ctx, peer_addr, &social_msg::encode_vbeh(b)),
        }
    }

    fn handle_peer_vgreet(&mut self, ctx: &mut GameContext) {
        if let Some(id) = ctx.visit.as_ref().map(|v| v.peer_id) {
            self.show_visitor_bubble(ctx, id);
        }
        // Invitee receives the inviter's greeting kickoff: walk to our
        // side of the anchor, where the inviter is heading to meet us.
        if self.behaviors.current_id() != BehaviorId::Greeting {
            ctx.pending_greeting = Some(self.visit_greeting_spot(crate::context::VisitRole::Invitee));
            self.behaviors
                .trigger(NextBehavior::Greeting, ctx, &mut self.character);
        }
    }

    fn handle_peer_vprox(&mut self, ctx: &mut GameContext) {
        // Busy with something: carry on with it.
        if !crate::together::calm(self.behaviors.current_id()) {
            return;
        }
        if let Some(id) = ctx.visit.as_ref().map(|v| v.peer_id) {
            self.show_visitor_bubble(ctx, id);
        }
        // Step to sniffing distance from the visitor, facing it.
        ctx.pending_greeting = self
            .remote()
            // Only the inviter starts a proximity sniff, so we're the invitee.
            .map(|v| crate::behaviors::greeting::facing_spot(self.character.pos.x, v.pos.x, false));
        self.behaviors
            .trigger(NextBehavior::Greeting, ctx, &mut self.character);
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

impl LocationScene {
    /// A `vtg ` from the other pet: as the guest, join in (or say no);
    /// either way, a stop ends ours.
    fn handle_together(&mut self, ctx: &mut GameContext, msg: social_msg::TogetherMsg) {
        let Some(visit) = ctx.visit.as_ref() else {
            return;
        };
        let (peer_addr, role) = (visit.peer_addr, visit.role);
        match msg {
            social_msg::TogetherMsg::Stop => self.other_says_stop(ctx),
            social_msg::TogetherMsg::Start(pick) if role == crate::context::VisitRole::Invitee => {
                if !self.can_join_together(ctx) {
                    let frame = social_msg::encode_vtg(&social_msg::TogetherMsg::Stop);
                    social_link::send_to(ctx, peer_addr, &frame);
                    return;
                }
                // The host's view of the friendship, so both show the same.
                let plan = crate::together::Plan::for_role(&pick, false);
                self.behaviors.trigger(NextBehavior::Together(plan), ctx, &mut self.character);
            }
            // Only the host suggests.
            social_msg::TogetherMsg::Start(_) => {}
        }
    }
}

/// As the host: our seed and `room`'s plants, for the guest.
fn send_room(ctx: &GameContext, peer_addr: PeerAddr, room: crate::scene::SceneId) {
    social_link::send_to(ctx, peer_addr, &social_msg::encode_vsd(ctx.pet_seed));
    for chunk in crate::visit_world::plant_chunks(ctx, room).iter() {
        if let Some(frame) = social_msg::encode_vpl(chunk) {
            social_link::send_to(ctx, peer_addr, &frame);
        }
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
        BubbleIcon::Meteor => "meteor",
        BubbleIcon::Idea => "idea",
        BubbleIcon::Bow => "bow",
        BubbleIcon::Scarf => "scarf",
        BubbleIcon::Bowtie => "bowtie",
        BubbleIcon::Tree => "tree",
        BubbleIcon::Pot => "pot",
        BubbleIcon::Palm => "palm",
        BubbleIcon::LowSun => "low_sun",
        BubbleIcon::Crescent => "crescent",
        BubbleIcon::Flower => "flower",
        BubbleIcon::Leaf => "leaf",
        BubbleIcon::Yarn => "yarn",
        BubbleIcon::Feather => "feather",
        BubbleIcon::Paw => "paw",
        BubbleIcon::Bowl => "bowl",
        BubbleIcon::Drumstick => "drumstick",
        BubbleIcon::Treat => "treat",
        BubbleIcon::Zzz => "zzz",
        BubbleIcon::Die => "die",
        BubbleIcon::Bolt => "bolt",
        BubbleIcon::Person => "person",
        BubbleIcon::Perch => "perch",
    })
}
