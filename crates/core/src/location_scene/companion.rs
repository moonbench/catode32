//! The other pet in the room, for [`LocationScene`]: a playdate's guest or
//! host (moved by its own device, see `playdate.rs`, only with the `ble`
//! capability) or a littermate at the park ([`ParkCat`], run here).
//!
//! What our pet does about the other one is the same either way: sniffing
//! hello when they're close, answering its meows, copying what it does
//! now and then, and (as the host) suggesting things to do together. That
//! lives here; what the other pet is told goes through [`Tell`], over the
//! link on a playdate or straight to the park cat.

use crate::{
    behaviors::greeting,
    entities::park_cat::{Host, ParkCat},
    littermates,
    social_msg::{PetId, TogetherMsg},
};

use super::*;

/// World-pixel distance at which the host triggers a proximity sniff with
/// the other pet. Both then step to
/// [`SNIFF_SPACING`](crate::behaviors::greeting::SNIFF_SPACING) apart,
/// facing each other.
const SNIFF_PROXIMITY: i32 = 40;

/// Minimum seconds between consecutive proximity sniffs so the pets
/// don't endlessly head-butt each other.
const SNIFF_COOLDOWN: f32 = 45.0;

/// How long the two must stay close (and calm) before sniffing, so just
/// passing by doesn't count.
const SNIFF_LINGER_S: f32 = 1.5;

/// Approximate length of the greeting sniff, used to size the
/// familiarity bubble shown over the other pet while it sniffs back.
const SNIFF_DURATION: f32 = greeting::SNIFF_DURATION;

/// How long the familiarity bubble stays above the other pet.
const VISITOR_BUBBLE_DURATION: f32 = SNIFF_DURATION + 0.5;

/// How long the other pet's vocalize bubble stays above it.
const VISITOR_VOCALIZE_DURATION: f32 = 4.0;

/// Chance our pet answers the other pet's vocalization, and the delay
/// range (seconds) before it does.
const VOC_REPLY_CHANCE: f32 = 0.5;
const VOC_REPLY_DELAY_MIN: f32 = 1.0;
const VOC_REPLY_DELAY_MAX: f32 = 4.0;

/// Friendship level at or above which the other pet greets with a heart
/// instead of a question mark.
pub(super) const FAMILIAR_THRESHOLD: f32 = greeting::FRIENDLY;

/// After a greeting, the host suggests doing something together this soon
/// (rather than waiting its usual 20 to 40 s): a friend sooner.
const TOGETHER_AFTER_GREETING_S: f32 = 8.0;
const TOGETHER_AFTER_FRIENDLY_GREETING_S: f32 = 3.0;
/// When a suggestion has to wait (one pet is busy), look again this soon.
const TOGETHER_RETRY_S: f32 = 2.0;

/// How often the park checks whether a littermate has come or gone.
const PARK_CHECK_S: f32 = 1.0;

/// The other pet in the room.
pub(super) enum OtherPet {
    /// A playdate's other pet, moved by its device.
    Remote(VisitorCat),
    /// A littermate at the park.
    Park(ParkCat),
}

impl OtherPet {
    pub(super) fn x(&self) -> i32 {
        match self {
            OtherPet::Remote(v) => v.pos.x,
            OtherPet::Park(c) => c.character.pos.x,
        }
    }

    fn y(&self) -> i32 {
        match self {
            OtherPet::Remote(v) => v.pos.y,
            OtherPet::Park(c) => c.character.pos.y,
        }
    }

    pub(super) fn vx(&self) -> f32 {
        match self {
            OtherPet::Remote(v) => v.vx,
            OtherPet::Park(c) => c.vx(),
        }
    }

    fn mirror_h(&self) -> bool {
        match self {
            OtherPet::Remote(v) => v.mirror_h,
            OtherPet::Park(c) => c.character.mirror_h,
        }
    }

    fn draw(&self, renderer: &mut Renderer, camera_x: i32, raise: i32) {
        match self {
            OtherPet::Remote(v) => v.draw(renderer, camera_x, raise),
            OtherPet::Park(c) => c.draw(renderer, camera_x),
        }
    }
}

/// What our pet tells the other pet.
#[derive(Clone, Copy, Debug)]
pub(super) enum Tell {
    /// Let's greet: the start of a playdate, a park cat's first hello.
    Greet,
    /// Close by: let's sniff.
    Prox,
    Together(TogetherMsg),
    /// Our pet started doing this.
    Behavior(BehaviorId),
}

impl LocationScene {
    /// This room is the park: littermates may turn up (see
    /// [`crate::littermates`]). Call from the room's `enter`, after the
    /// base scene's; one already at the park is here from the start.
    pub fn welcome_littermates(&mut self, ctx: &mut GameContext) {
        self.park_company = true;
        self.park_check_in = PARK_CHECK_S;
        if self.other.is_some() {
            return;
        }
        if let Some(lm) = littermates::at_park_now(ctx).cloned() {
            let mut rng = crate::rand::child_seed(&mut ctx.rng);
            let x = ParkCat::waiting_x(ctx, self.character.pos.x, &mut rng);
            self.other = Some(OtherPet::Park(ParkCat::new(&lm, ctx, x, self.floor_y, false, rng)));
            self.visitor_bubble = None;
        }
    }

    /// The littermate visiting the park, while one is.
    pub fn park_cat(&self) -> Option<&ParkCat> {
        match self.other.as_ref() {
            Some(OtherPet::Park(cat)) => Some(cat),
            _ => None,
        }
    }

    /// Per-frame hook for the other pet, if any: the playdate link (with
    /// `ble`), a park cat's comings and goings, and our pet's side of
    /// their time together. Out of the `foreground` (the screen off, or a
    /// menu over the room) only the park carries on; pet-to-pet radio
    /// traffic waits for the room to be back.
    pub(super) fn tick_company(&mut self, ctx: &mut GameContext, dt: f32, foreground: bool) {
        let park = match self.other {
            Some(OtherPet::Park(_)) => true,
            Some(OtherPet::Remote(_)) => false,
            None => self.park_company && ctx.visit.is_none(),
        };
        if !foreground && !park {
            return;
        }
        // Read-and-cleared once a frame: a meow goes out over the air
        // and a park cat may answer it.
        let our_meow = ctx.pending_vocalize_broadcast.take();
        #[cfg(feature = "ble")]
        if foreground {
            self.tick_social(ctx, dt, our_meow);
        }
        self.tick_park(ctx, dt, our_meow.is_some());

        if self.other.is_some() {
            self.note_own_behavior(ctx);
            self.maybe_proximity_sniff(ctx, dt);
        } else {
            // Reset the memo so the next visit resends right away rather
            // than skipping if the cat happens to be in the same behavior
            // as the last visit.
            self.last_vbeh = None;
        }
        self.tick_together(ctx, dt);
        self.tick_voc_reply(ctx, dt);
        self.tick_visitor_bubble(dt);
    }

    /// Leaving the room: what time a park cat spent with our pet counts
    /// toward their friendship, and it stays behind.
    pub(super) fn part_from_park_cat(&mut self, ctx: &mut GameContext) {
        if let Some(OtherPet::Park(cat)) = self.other.take() {
            ctx.record_play(cat.id, cat.name.as_str(), cat.play_time);
        }
        self.visitor_bubble = None;
    }

    /// The player came back from a menu: a park cat here already said
    /// hello.
    pub(super) fn resume_company(&mut self) {
        if let Some(OtherPet::Park(cat)) = self.other.as_mut() {
            cat.resume();
        }
    }

    /// Who the other pet is: what its friendship is kept under.
    pub(super) fn other_id(&self, ctx: &GameContext) -> Option<PetId> {
        match self.other.as_ref()? {
            OtherPet::Park(cat) => Some(cat.id),
            OtherPet::Remote(_) => ctx.visit.as_ref().map(|v| v.peer_id),
        }
    }

    /// Our pet leads: suggests things to do and starts sniffs. Always
    /// with a park cat; on a playdate, the inviter.
    pub(super) fn hosting(&self, ctx: &GameContext) -> bool {
        match self.other.as_ref() {
            Some(OtherPet::Park(_)) => true,
            Some(OtherPet::Remote(_)) => {
                ctx.visit.as_ref().is_some_and(|v| v.role == crate::context::VisitRole::Inviter)
            }
            None => false,
        }
    }

    /// The other pet is here with ours (a playdate's may be in another
    /// room; a park cat may be walking in or out).
    pub(super) fn other_here(&self, ctx: &GameContext) -> bool {
        match self.other.as_ref() {
            Some(OtherPet::Park(cat)) => cat.present(),
            Some(OtherPet::Remote(_)) => self.peer_here(ctx),
            None => false,
        }
    }

    /// The other pet is asleep in the cat bed, going by where it lies.
    fn other_in_cat_bed(&self, ctx: &GameContext) -> bool {
        let Some(other) = self.other.as_ref().filter(|_| self.other_shown(ctx)) else {
            return false;
        };
        matches!(self.peer_behavior, Some(BehaviorId::Sleeping | BehaviorId::Napping))
            && ctx.cat_bed_x.is_some_and(|bx| (other.x() - bx).abs() < 8)
    }

    /// Someone is asleep in the cat bed, so its near side goes over them.
    pub fn cat_bed_taken(&self, ctx: &GameContext) -> bool {
        ctx.in_cat_bed || self.other_in_cat_bed(ctx)
    }

    /// The other pet is to be drawn.
    fn other_shown(&self, ctx: &GameContext) -> bool {
        match self.other.as_ref() {
            Some(OtherPet::Park(cat)) => !cat.gone(),
            Some(OtherPet::Remote(_)) => self.peer_here(ctx),
            None => false,
        }
    }

    /// Our pet, as a park cat sees it.
    fn host_view(&self, ctx: &GameContext, other: PetId) -> Host {
        Host {
            id: crate::social_msg::pet_id(ctx.pet_seed),
            x: self.character.pos.x,
            vx: self.vst.vx(),
            behavior: self.behaviors.current_id(),
            friendship: ctx.friendship_level(&other),
        }
    }

    /// Tell the other pet something.
    pub(super) fn tell(&mut self, ctx: &mut GameContext, msg: Tell) {
        let Some(other) = self.other.as_ref() else {
            return;
        };
        let id = match other {
            OtherPet::Park(cat) => cat.id,
            #[cfg(feature = "ble")]
            OtherPet::Remote(_) => {
                self.tell_peer(ctx, msg);
                return;
            }
            #[cfg(not(feature = "ble"))]
            OtherPet::Remote(_) => return,
        };
        let host = self.host_view(ctx, id);
        let Some(OtherPet::Park(cat)) = self.other.as_mut() else {
            return;
        };
        let declined = match msg {
            Tell::Greet => {
                cat.greet(host.x);
                false
            }
            Tell::Prox => {
                cat.sniff(host.x);
                false
            }
            Tell::Together(m) => cat.hear_together(m, &host),
            Tell::Behavior(b) => {
                cat.see_host(b);
                false
            }
        };
        if declined {
            self.other_says_stop(ctx);
        }
    }

    /// The other pet called off doing something together.
    pub(super) fn other_says_stop(&mut self, ctx: &mut GameContext) {
        if self.behaviors.current_id() == BehaviorId::Together {
            ctx.together.stop = true;
        }
    }

    /// A park cat's comings and goings, and its frame.
    fn tick_park(&mut self, ctx: &mut GameContext, dt: f32, our_meow: bool) {
        if self.park_company {
            self.park_check_in -= dt;
            if self.park_check_in <= 0.0 {
                self.park_check_in = PARK_CHECK_S;
                self.check_littermates(ctx);
            }
        }
        let Some(OtherPet::Park(cat)) = self.other.as_ref() else {
            return;
        };
        let id = cat.id;
        let host = self.host_view(ctx, id);
        // Our pet's walking speed, for the park cat to chase. (No
        // playdate is on while a park cat is here, so nothing else uses
        // this.)
        let c = &self.character;
        let _ = self.vst.tick(c.pos.x, c.pose_id, c.mirror_h, dt);
        let Some(OtherPet::Park(cat)) = self.other.as_mut() else {
            return;
        };
        if our_meow {
            cat.hear_meow();
        }
        let events = cat.update(ctx, &host, dt);
        let (present, behavior, gone) = (cat.present(), cat.behavior(), cat.gone());
        let wants_greeting = cat.wants_greeting(host.x);

        if gone {
            self.part_from_park_cat(ctx);
            self.peer_behavior = None;
            return;
        }
        let seen = present.then_some(behavior);
        if seen != self.peer_behavior {
            match seen {
                Some(b) => self.handle_peer_vbeh(ctx, b),
                None => self.peer_behavior = None,
            }
        }
        if let Some(icon) = events.meow {
            self.handle_visitor_vocalize(ctx, icon);
        }
        if events.stop_together {
            self.other_says_stop(ctx);
        }
        // Its first hello, once our pet is free for it.
        if wants_greeting && !crate::together::busy(self.behaviors.current_id()) {
            self.greet_park_cat(ctx, id);
        }
    }

    /// Has a littermate come, or is the one here due home?
    fn check_littermates(&mut self, ctx: &mut GameContext) {
        let due = littermates::at_park_now(ctx).cloned();
        match (self.other.as_mut(), due) {
            (None, Some(lm)) => {
                let x = ParkCat::arrival_x(ctx, self.character.pos.x);
                let rng = crate::rand::child_seed(&mut ctx.rng);
                self.other = Some(OtherPet::Park(ParkCat::new(&lm, ctx, x, self.floor_y, true, rng)));
                self.visitor_bubble = None;
            }
            (Some(OtherPet::Park(cat)), due) if due.as_ref().is_none_or(|lm| lm.id() != cat.id) => {
                cat.leave(ctx);
            }
            _ => {}
        }
    }

    /// Our pet and the park cat sniff hello.
    fn greet_park_cat(&mut self, ctx: &mut GameContext, id: PetId) {
        let Some(other_x) = self.other.as_ref().map(|o| o.x()) else {
            return;
        };
        let our_x = self.character.pos.x;
        ctx.pending_greeting = Some(greeting::facing_spot(our_x, other_x, true));
        self.behaviors.trigger(NextBehavior::Greeting, ctx, &mut self.character);
        self.tell(ctx, Tell::Greet);
        self.sniff_cooldown = SNIFF_COOLDOWN;
        self.show_visitor_bubble(ctx, id);
    }

    /// Tell the other pet when our pet starts something new. A greeting
    /// just finished: suggest doing something together soon (only the
    /// host suggests), rather than both just sitting there.
    fn note_own_behavior(&mut self, ctx: &mut GameContext) {
        let cur = self.behaviors.current_id();
        if Some(cur) == self.last_vbeh {
            return;
        }
        if self.last_vbeh == Some(BehaviorId::Greeting) {
            let friendly = self.other_id(ctx).is_some_and(|id| ctx.friendship_level(&id) >= FAMILIAR_THRESHOLD);
            let soon = if friendly { TOGETHER_AFTER_FRIENDLY_GREETING_S } else { TOGETHER_AFTER_GREETING_S };
            self.together_in = self.together_in.min(soon);
        }
        self.last_vbeh = Some(cur);
        self.tell(ctx, Tell::Behavior(cur));
    }

    /// Host only: when our pet drifts close to the other pet and the
    /// cooldown has passed, sniff, and have the other pet do the same.
    fn maybe_proximity_sniff(&mut self, ctx: &mut GameContext, dt: f32) {
        if self.sniff_cooldown > 0.0 {
            self.sniff_cooldown -= dt;
        }
        if !self.hosting(ctx) || !self.other_here(ctx) {
            return;
        }
        // Close together on purpose: no sniff to break it up.
        if self.behaviors.current_id() == BehaviorId::Together || self.peer_behavior == Some(BehaviorId::Together) {
            return;
        }
        let Some((other_x, other_vx)) = self.other.as_ref().map(|o| (o.x(), o.vx())) else {
            return;
        };
        if self.sniff_cooldown > 0.0 {
            return;
        }
        // Only when the two have really met: close, both calm (not off
        // somewhere, zooming or busy), the other standing still, for a
        // moment.
        let dist = (self.character.pos.x - other_x).abs();
        let both_calm = crate::together::calm(self.behaviors.current_id())
            && self.peer_behavior.is_none_or(crate::together::calm)
            && other_vx == 0.0;
        if dist > SNIFF_PROXIMITY || !both_calm {
            self.sniff_near_for = 0.0;
            return;
        }
        self.sniff_near_for += dt;
        if self.sniff_near_for < SNIFF_LINGER_S {
            return;
        }
        self.sniff_near_for = 0.0;
        // Step to sniffing distance facing the other pet, and have it do
        // the same from its side. Only the host starts this.
        ctx.pending_greeting = Some(greeting::facing_spot(self.character.pos.x, other_x, true));
        self.behaviors.trigger(NextBehavior::Greeting, ctx, &mut self.character);
        self.tell(ctx, Tell::Prox);
        self.sniff_cooldown = SNIFF_COOLDOWN;
        if let Some(id) = self.other_id(ctx) {
            self.show_visitor_bubble(ctx, id);
        }
    }

    /// Pop a heart (familiar friend) or question mark (stranger) above
    /// the other pet, based on accumulated playtime with it.
    pub(super) fn show_visitor_bubble(&mut self, ctx: &GameContext, id: PetId) {
        if self.other.is_none() {
            return;
        }
        let friendly = ctx.friendship_level(&id) >= FAMILIAR_THRESHOLD;
        let icon = if friendly { BubbleIcon::Heart } else { BubbleIcon::Question };
        self.visitor_cheers = if friendly { greeting::CHEERS } else { 0 };
        self.visitor_bubble = Some(VisitorBubble {
            icon,
            remaining: VISITOR_BUBBLE_DURATION,
            max: VISITOR_BUBBLE_DURATION,
        });
    }

    /// The other pet started doing `peer`: remember it, and maybe copy it.
    pub(super) fn handle_peer_vbeh(&mut self, ctx: &mut GameContext, peer: BehaviorId) {
        self.peer_behavior = Some(peer);
        if self.behaviors.current_id() == BehaviorId::Greeting {
            // Don't break a greeting/sniff with a mirrored idle.
            return;
        }
        // Doing something together: no copying each other meanwhile.
        if peer == BehaviorId::Together || self.behaviors.current_id() == BehaviorId::Together {
            return;
        }
        if let Some(next) = mirror_for_peer(peer, ctx) {
            self.behaviors.trigger(next, ctx, &mut self.character);
        }
    }

    /// The other pet vocalized: bubble above it, and maybe have our cat
    /// answer after a short pause.
    pub(super) fn handle_visitor_vocalize(&mut self, ctx: &mut GameContext, icon: BubbleIcon) {
        use crate::rand::{rand_bool, rand_range_f32};
        self.visitor_bubble = Some(VisitorBubble {
            icon,
            remaining: VISITOR_VOCALIZE_DURATION,
            max: VISITOR_VOCALIZE_DURATION,
        });
        if self.voc_reply_timer <= 0.0 && rand_bool(&mut ctx.rng, VOC_REPLY_CHANCE) {
            self.voc_reply_timer = rand_range_f32(&mut ctx.rng, VOC_REPLY_DELAY_MIN, VOC_REPLY_DELAY_MAX);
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
        if self.other.is_none() {
            return;
        }
        if matches!(
            self.behaviors.current_id(),
            BehaviorId::Sleeping | BehaviorId::Eating | BehaviorId::BeingGroomed | BehaviorId::Vocalizing
        ) {
            return;
        }
        self.behaviors.trigger(NextBehavior::Vocalizing, ctx, &mut self.character);
    }

    /// Tick the other pet's bubble; after a friend's sniff bubble, its
    /// cheers follow, as they do over ours.
    fn tick_visitor_bubble(&mut self, dt: f32) {
        let Some(b) = self.visitor_bubble.as_mut() else {
            return;
        };
        b.remaining -= dt;
        if b.remaining > 0.0 {
            return;
        }
        self.visitor_bubble = None;
        if self.visitor_cheers > 0 {
            use crate::behaviors::greeting::{cheer_icon, CHEERS, CHEER_S};
            let nth = CHEERS - self.visitor_cheers;
            self.visitor_cheers -= 1;
            self.visitor_bubble = Some(VisitorBubble { icon: cheer_icon(nth), remaining: CHEER_S, max: CHEER_S });
        }
    }

    /// Doing things together (see [`crate::together`]), every frame: tell
    /// the behavior where the other pet is, have the host suggest
    /// something now and then, pass on a cut-short one, and show the
    /// other pet's hearts.
    fn tick_together(&mut self, ctx: &mut GameContext, dt: f32) {
        let Some(id) = self.other_id(ctx) else {
            ctx.together = Default::default();
            self.peer_behavior = None;
            return;
        };
        ctx.together.partner = if self.other_here(ctx) {
            self.other.as_ref().map(|o| crate::together::Partner {
                id,
                x: o.x(),
                vx: o.vx(),
                behavior: self.peer_behavior,
            })
        } else {
            None
        };
        if core::mem::take(&mut ctx.together.aborted) {
            self.tell(ctx, Tell::Together(TogetherMsg::Stop));
        }
        if let Some((icon, progress)) = ctx.together.partner_bubble {
            self.visitor_bubble = Some(VisitorBubble { icon, remaining: 1.0 - progress, max: 1.0 });
        }
        if self.hosting(ctx) {
            self.maybe_suggest_together(ctx, id, dt);
        }
    }

    /// As the host: now and then, when both pets are free, pick something
    /// to do together, start our part, and tell the other pet.
    fn maybe_suggest_together(&mut self, ctx: &mut GameContext, id: PetId, dt: f32) {
        self.together_in -= dt;
        if self.together_in > 0.0 {
            return;
        }
        let friendship = ctx.friendship_level(&id);
        let peer_free = ctx.together.partner.is_some() && !self.peer_behavior.is_some_and(crate::together::busy);
        if !peer_free || !self.can_join_together(ctx) {
            // Not now: look again soon rather than waiting a whole round.
            self.together_in = TOGETHER_RETRY_S;
            return;
        }
        self.together_in = crate::together::next_delay(friendship, &mut ctx.rng);
        let mood = crate::together::Mood {
            friendship,
            playfulness: ctx.playfulness,
            energy: ctx.energy,
            can_invite: !crate::behaviors::common::neighbor_rooms(ctx, self.scene_id).is_empty(),
        };
        let pick = crate::together::pick(&mood, friendship >= FAMILIAR_THRESHOLD, &mut ctx.rng);
        let plan = crate::together::Plan::for_role(&pick, true);
        self.behaviors.trigger(NextBehavior::Together(plan), ctx, &mut self.character);
        // Ours first, so a "no" from a park cat finds it running.
        self.tell(ctx, Tell::Together(TogetherMsg::Start(pick)));
    }

    /// Our pet is free to do something together: not busy, not too
    /// hungry or unwell, and the other pet is here.
    pub(super) fn can_join_together(&self, ctx: &GameContext) -> bool {
        !crate::together::busy(self.behaviors.current_id())
            && ctx.sickness < 5.0
            && ctx.fullness >= 10.0
            && ctx.together.partner.is_some()
    }

    /// Draw the other pet, and the bubble over it.
    pub(super) fn draw_other(&self, renderer: &mut Renderer, ctx: &GameContext, camera_offset: i32) {
        let Some(other) = self.other.as_ref().filter(|_| self.other_shown(ctx)) else {
            return;
        };
        let raise = if self.other_in_cat_bed(ctx) { ctx.cat_bed_raise } else { 0 };
        other.draw(renderer, camera_offset, raise);
        if let Some(b) = self.visitor_bubble {
            let progress = if b.max > 0.0 { 1.0 - b.remaining / b.max } else { 0.0 };
            bubble::draw_above_char(renderer, b.icon, other.x() - camera_offset, other.y(), progress, other.mirror_h());
        }
    }
}

/// "Mirror" table: given the other pet's new behavior, returns a
/// [`NextBehavior`] we should consider triggering locally, or `None` if
/// it shouldn't propagate. The returned behavior is gated by a
/// probability + stat check, both rolled here using `ctx.rng`. Entries and
/// weights are tuned for social-feel.
fn mirror_for_peer(peer: BehaviorId, ctx: &mut GameContext) -> Option<NextBehavior> {
    use crate::rand::rand_f32;
    let roll = rand_f32(&mut ctx.rng);
    match peer {
        BehaviorId::Zoomies if ctx.playfulness > 50.0 && roll < 0.40 => Some(NextBehavior::Zoomies),
        BehaviorId::Sleeping if ctx.energy < 60.0 && roll < 0.50 => Some(NextBehavior::Napping),
        BehaviorId::Napping if ctx.energy < 60.0 && roll < 0.40 => Some(NextBehavior::Napping),
        BehaviorId::Eating if ctx.fullness < 70.0 && roll < 0.60 => Some(NextBehavior::Vocalizing),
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
