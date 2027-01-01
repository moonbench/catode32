use embedded_graphics::prelude::Point;
use crate::t;

use crate::{
    behavior::{BehaviorId, BehaviorManager, EatingSource, NextBehavior, SuspendedBehavior},
    context::GameContext,
    entities::{
        character::Character,
        visitor_cat::{MotionSender, VisitorCat},
    },
    environment::{foreground_x, Environment, Layer},
    gardening_ui::{
        PlacementKind, PlacementMode, PlacementResult, PlantBursts, PlantSelectionMode,
        rehome_stranded_plants, PlantSurface, SelectionFilter, SelectionResult,
    },
    holiday_decor::{place_room, Blocker, Placed, RoomDecor, MAX_BLOCKERS, MAX_PLACED},
    visit_world::ShownPlant,
    input::{Button, Buttons},
    plant_renderer::{draw_plant_at, draw_plants_layer, draw_shown_plants},
    visit_world::{is_guest, world_seed},
    plant_system::{
        self, fertilize_plant, get_plant, get_plant_mut, move_plant, place_empty_pot,
        plant_in_ground, plant_seed_into_pot, pluck_plant, repot_plant, scene_plant_health_score,
        stow_empty_pot, tick_plants, water_plant, PlantLayer,
    },
    render::Renderer,
    scene::SceneId,
    sky::SkyRenderer,
    wind::Wind,
    ui::{
        bubble::{self, BubbleIcon, Corner},
        burst::HEAL_STYLE,
        location_menu::{GardeningAction, LocationAction, LocationMenu, LocationMenuResult},
        popup::Popup,
    },
};

#[cfg(feature = "ble")]
use crate::social_msg;

mod companion;
#[cfg(feature = "ble")]
mod playdate;

use companion::OtherPet;

const PAN_SPEED: i32 = 4;
const DISPLAY_WIDTH: i32 = 128;
const FOLLOW_MARGIN: i32 = 32;

/// Shared "entry" anchor used when placing the two pets at the start
/// of a visit. Both devices use the same constant so the absolute x
/// each pet broadcasts in its first `vst ` lands at the position the
/// other device expects.
const VISIT_ANCHOR_X: i32 = 64;

/// Distance from the anchor to each pet at the start of a visit.
/// Inviter is placed at `ANCHOR - GAP`, invitee at `ANCHOR + GAP`;
/// the visitor (the other device's pet) sits at the mirror position.
/// A little wider than they stand to sniff, so the greeting is a few
/// steps in, and both stay on screen.
const VISIT_HALF_GAP: i32 = 32;

/// After entering a room on a playdate, the host waits this long (the
/// greeting has its moment) before suggesting something to do together.
const FIRST_TOGETHER_S: f32 = 12.0;

/// Bubble drawn above the visitor cat during a playdate: a heart or
/// question mark (familiarity) on greetings/sniffs, or the icon of a
/// sound the visitor just made.
#[derive(Clone, Copy)]
struct VisitorBubble {
    icon: BubbleIcon,
    remaining: f32,
    max: f32,
}

#[derive(Clone, Copy)]
struct HeardFlash {
    icon: BubbleIcon,
    corner: Corner,
    #[cfg(feature = "ble")]
    remaining: f32,
    /// Time since the flash began, used to drive the y-bob animation.
    elapsed: f32,
}

/// How long a stepped-out-of room keeps the cat as it was. Past this the
/// room starts fresh on return, as it does after a room change.
pub const SUSPEND_MAX_AWAY_SECS: f32 = 120.0;

/// The cat as it was when the player stepped out of a room to a non-room
/// scene (stats, store, a minigame, a tool). Lives in RAM only, on the
/// `SceneManager`, and puts the cat back on return to the same room.
/// One instance is kept for the whole run and reused, so the behavior it
/// holds is swapped in and out rather than copied.
pub struct SuspendedPet {
    active: bool,
    scene: SceneId,
    /// Seconds (game time) since the player left the room.
    away: f32,
    behavior: SuspendedBehavior,
    pos: Point,
    mirror_h: bool,
    draw_y_offset: i32,
    camera_x: i32,
    perch: Option<crate::behaviors::climbing::Perched>,
    in_cat_bed: bool,
}

impl SuspendedPet {
    pub fn new() -> Self {
        Self {
            active: false,
            scene: SceneId::Inside,
            away: 0.0,
            behavior: SuspendedBehavior::new(),
            pos: Point::zero(),
            mirror_h: false,
            draw_y_offset: 0,
            camera_x: 0,
            perch: None,
            in_cat_bed: false,
        }
    }

    pub fn active(&self) -> bool {
        self.active
    }

    /// The room the cat was left in, while a stash is held.
    pub fn scene(&self) -> Option<SceneId> {
        self.active.then_some(self.scene)
    }

    /// The suspended behavior, while a stash is held.
    pub fn behavior_id(&self) -> Option<BehaviorId> {
        self.active.then(|| self.behavior.id())
    }

    pub fn tick(&mut self, dt: f32) {
        if self.active {
            self.away += dt;
        }
    }

    /// Whether returning to `next` can't pick the cat back up: it's a
    /// different room, the player was gone too long, or a playdate began
    /// (which places both pets itself).
    pub fn stale_for(&self, next: SceneId, ctx: &GameContext) -> bool {
        self.away > SUSPEND_MAX_AWAY_SECS
            || ctx.visit.is_some()
            || (next.is_room() && next != self.scene)
    }

    /// Give up on the stash, paying the behavior's partial reward as
    /// leaving the room would have. Call before a new room's `enter`
    /// changes `last_main_scene`, which the reward reads. No-op when
    /// nothing is held.
    pub fn discard(&mut self, ctx: &mut GameContext) {
        if !self.active {
            return;
        }
        self.active = false;
        ctx.perch = self.perch;
        ctx.in_cat_bed = self.in_cat_bed;
        log!(Cat, "gives up {} in {:?}, the player was away too long", self.behavior.id().name(), self.scene);
        self.behavior.abort(ctx);
    }
}

/// Seconds between checks that the holiday decorations still fit.
const DECOR_CHECK_SECS: f32 = 0.25;

pub struct LocationScene {
    pub environment: Environment,
    pub character: Character,
    pub sky: SkyRenderer,
    /// Wind in the plants here; still indoors.
    wind: Wind,
    pub behaviors: BehaviorManager,
    menu: LocationMenu,
    menu_active: bool,
    placement: PlacementMode,
    selection: PlantSelectionMode,
    plant_bursts: PlantBursts,
    /// Seconds into the poof played when a witch-costume cat is
    /// interrupted (see `behaviors::bewitched`), if one is playing.
    poof_timer: Option<f32>,
    /// What this room puts out for holidays, if anything (set by the
    /// room's `enter`).
    decor_room: Option<&'static RoomDecor>,
    /// The holiday decorations out right now.
    decor: heapless::Vec<Placed, MAX_PLACED>,
    /// What `decor` was laid out for: holidays, year, and a hash of the
    /// plants it keeps clear of. Laid out again when it changes.
    decor_key: Option<(u8, u32, u32)>,
    /// Seconds until `decor_key` is next checked.
    decor_check_in: f32,
    /// Milliseconds of decoration animation, wrapping.
    decor_ms: u32,
    /// Raindrops on the room's window, for rooms with one.
    pub window_rain: crate::entities::window_rain::WindowRain,
    scene_id: SceneId,
    plant_surfaces: &'static [PlantSurface],
    /// True while the player is chaining tend actions (Water/Fertilize). The
    /// menu re-opens the selection cursor after each one so multiple plants
    /// can be tended in succession without re-navigating from Menu2.
    in_tend_mode: bool,
    last_tended_plant_id: Option<u32>,
    /// Pending seed kind for an in-ground placement flow. Set when the player
    /// picks "Plant Seed -> In Ground -> Rose" before placement starts.
    pending_ground_seed: Option<crate::context::SeedKind>,
    popup: Popup,
    popup_active: bool,
    /// Bubble shown in a screen corner when another nearby device
    /// broadcasts a `vocalize` (`voc `) frame. `None` when no sound is
    /// currently being "heard". Only updated while this scene listens for
    /// other pets.
    heard_flash: Option<HeardFlash>,
    /// The other pet: a playdate's (created on `enter` when
    /// `ctx.visit.is_some()`, moved by inbound `vst ` frames) or a
    /// littermate at the park. See `companion.rs`.
    other: Option<OtherPet>,
    /// Familiarity bubble above the other pet, set on greetings/sniffs.
    visitor_bubble: Option<VisitorBubble>,
    /// A friend's cheers still to show over the other pet after its sniff
    /// bubble (see `GreetingBehavior`'s).
    visitor_cheers: u32,
    /// This room is the park: littermates may come (see
    /// [`Self::welcome_littermates`]).
    park_company: bool,
    /// Seconds until the park next checks whether a littermate came or
    /// went.
    park_check_in: f32,
    /// Countdown to the local cat answering the visitor's vocalization.
    /// 0.0 means no reply is pending.
    voc_reply_timer: f32,
    /// Decides when the visitor's device needs a fresh `vst ` about our
    /// cat.
    vst: MotionSender,
    /// What the last `vst ` said our cat wears; a change sends a fresh one.
    #[cfg(feature = "ble")]
    vst_accessory: Option<crate::assets::accessories::AccessoryId>,
    /// Seconds since the last *anything* arrived from the peer
    /// during a visit. Past [`VISIT_SILENCE_TIMEOUT`] we declare the
    /// playdate dead and tear it down without notifying.
    visit_silence_timer: f32,
    /// The other player invited us to a game (see [`crate::versus`]), and
    /// how long the prompt has been up.
    #[cfg(feature = "ble")]
    game_invite: Option<(crate::versus::Match, f32)>,
    /// The yes/no for `game_invite`.
    #[cfg(feature = "ble")]
    invite_confirm: crate::ui::confirm::Confirm,
    /// The last invite we said no to: its repeats still in the air are
    /// ignored.
    #[cfg(feature = "ble")]
    declined_game: Option<u8>,
    /// Last broadcast behavior id. `tick_social` compares against
    /// `behaviors.current_id()` and sends `vbeh` on change. Sentinel
    /// `None` means "no broadcast yet this visit".
    last_vbeh: Option<BehaviorId>,
    /// Seconds since the last inviter-to-invitee proximity sniff; the
    /// inviter waits this much before firing another one.
    sniff_cooldown: f32,
    /// How long the two pets have been close and calm (see the proximity
    /// sniff).
    sniff_near_for: f32,
    /// What the visiting pet is doing, from its last `vbeh`.
    peer_behavior: Option<BehaviorId>,
    /// As the host: seconds until we next suggest doing something
    /// together (see [`crate::together`]).
    together_in: f32,
    /// Inviter-only: seconds since the last `venv` broadcast.
    #[cfg(feature = "ble")]
    venv_timer: f32,
    /// The cat's `pos.y` standing on the floor.
    floor_y: i32,
    /// Where the two pets meet at the start of a visit. Scenes with
    /// furniture over the default spot move it to their own spawn point.
    pub visit_anchor_x: i32,
}

impl LocationScene {
    pub fn new(world_width: i32, character_pos: Point) -> Self {
        Self {
            environment: Environment::new(world_width),
            character: Character::new(character_pos),
            sky: SkyRenderer::new(world_width),
            wind: Wind::new(),
            behaviors: BehaviorManager::new(),
            menu: LocationMenu::new(),
            menu_active: false,
            placement: PlacementMode::new(),
            selection: PlantSelectionMode::new(),
            plant_bursts: PlantBursts::new(),
            poof_timer: None,
            decor_room: None,
            decor: heapless::Vec::new(),
            decor_key: None,
            decor_check_in: 0.0,
            decor_ms: 0,
            window_rain: crate::entities::window_rain::WindowRain::new(),
            scene_id: SceneId::Inside,
            plant_surfaces: &[],
            in_tend_mode: false,
            last_tended_plant_id: None,
            pending_ground_seed: None,
            popup: Popup::new(14, 12, 100, 40),
            popup_active: false,
            heard_flash: None,
            other: None,
            visitor_bubble: None,
            visitor_cheers: 0,
            park_company: false,
            park_check_in: 0.0,
            voc_reply_timer: 0.0,
            vst: MotionSender::new(0),
            #[cfg(feature = "ble")]
            vst_accessory: None,
            visit_silence_timer: 0.0,
            #[cfg(feature = "ble")]
            game_invite: None,
            #[cfg(feature = "ble")]
            invite_confirm: crate::ui::confirm::Confirm::new(),
            #[cfg(feature = "ble")]
            declined_game: None,
            last_vbeh: None,
            sniff_cooldown: 0.0,
            sniff_near_for: 0.0,
            peer_behavior: None,
            together_in: FIRST_TOGETHER_S,
            #[cfg(feature = "ble")]
            venv_timer: 0.0,
            floor_y: character_pos.y,
            visit_anchor_x: VISIT_ANCHOR_X,
        }
    }

    /// React to a just-finished wifi scan. Calm behaviors are interrupted
    /// with a sniff right away (it plays as the scene fades in). Busy
    /// behaviors leave the flag set for `BehaviorManager::advance` to
    /// pick up at the next boundary. Sleeping cats and cats too sick to
    /// sniff just drop it.
    fn maybe_scan_sniff(&mut self, ctx: &mut GameContext) {
        if !ctx.pending_scan_sniff {
            return;
        }
        let current = self.behaviors.current_id();
        if crate::behaviors::common::sick_blocks(BehaviorId::Sniffing, ctx)
            || matches!(current, BehaviorId::Sleeping | BehaviorId::Napping)
        {
            ctx.pending_scan_sniff = false;
            return;
        }
        let calm = matches!(
            current,
            BehaviorId::Idle
                | BehaviorId::Lounging
                | BehaviorId::Observing
                | BehaviorId::Meandering
                | BehaviorId::Pacing
        );
        if calm {
            ctx.pending_scan_sniff = false;
            log!(Pick, "sniffing the air (scan)");
            self.behaviors
                .trigger(NextBehavior::Sniffing, ctx, &mut self.character);
        }
    }

    fn show_popup(&mut self, text: &str) {
        self.popup.set_text(text, true, true);
        self.popup_active = true;
    }

    pub fn menu_active(&self) -> bool {
        self.menu_active
    }

    pub fn plant_overlay_active(&self) -> bool {
        self.placement.active() || self.selection.active()
    }

    /// Per-scene entry point. `plant_surfaces` is the slice of placement
    /// surfaces defined as a const on the scene type (empty slice for scenes
    /// that don't support gardening).
    pub fn enter(
        &mut self,
        ctx: &mut GameContext,
        scene_id: SceneId,
        plant_surfaces: &'static [PlantSurface],
    ) {
        ctx.last_main_scene = scene_id;
        // A costume cut short somewhere else (a set-aside behavior given
        // up) doesn't poof here.
        ctx.pending_poof = false;
        // Already here: a pending trip to this room (home after a visit)
        // is done.
        if ctx.pending_scene == Some(scene_id) {
            ctx.pending_scene = None;
        }
        self.scene_id = scene_id;
        self.plant_surfaces = plant_surfaces;
        // A guest leaves its own plants alone; it's at someone else's place.
        if !plant_surfaces.is_empty() && !is_guest(ctx) {
            rehome_stranded_plants(ctx, scene_id, plant_surfaces, &self.environment);
        }
        self.sky.reseed_stars(world_seed(ctx));
        // From a copy of the game's RNG: the weather's dice follow a seeded
        // run (lightning can startle the cat) without shifting the game's.
        let mut peek = ctx.rng;
        self.sky.reseed(crate::rand::child_seed(&mut peek));
        self.wind.set(self.wind_weather(ctx));
        // Default walkable strip. Scenes that need tighter bounds (e.g.
        // treehouse's tree trunks, bedroom's bed) overwrite these after
        // calling `base.enter`.
        ctx.scene_x_min = 10;
        ctx.scene_x_max = (self.environment.world_width - 10).max(10);
        // Every scene starts with the cat on the floor; scenes with furniture
        // to climb set `perches` after this.
        ctx.perches = &[];
        ctx.perch = None;
        self.character.reseed_anim(&mut ctx.rng);
        self.character.randomize_facing(&mut ctx.rng);
        self.environment
            .set_camera(self.character.pos.x - DISPLAY_WIDTH / 2);
        self.behaviors.start(ctx, &mut self.character);
        self.placement.cancel();
        self.selection.cancel();
        self.in_tend_mode = false;
        self.pending_ground_seed = None;

        // Deterministic placement during a visit: the inviter's cat
        // is always on the left at `ANCHOR - GAP`, the invitee's is
        // always on the right at `ANCHOR + GAP`. Both devices use the
        // same constants so the first `vst ` from the peer lands at
        // the position we already drew them at. No jump, no
        // randomness. mirror_h has them facing inward toward each
        // other (cats face left by default; `mirror_h = true` flips
        // to face right).
        if let Some(visit) = ctx.visit.as_ref() {
            let inviter_x = self.visit_anchor_x - VISIT_HALF_GAP;
            let invitee_x = self.visit_anchor_x + VISIT_HALF_GAP;
            let (local_x, visitor_x, local_face_right, visitor_face_right) = match visit.role {
                crate::context::VisitRole::Inviter => (inviter_x, invitee_x, true, false),
                crate::context::VisitRole::Invitee => (invitee_x, inviter_x, false, true),
            };
            self.character.pos.x = local_x;
            self.character.mirror_h = local_face_right;
            let pos = Point::new(visitor_x, self.character.pos.y);
            let mut v = VisitorCat::new(pos);
            v.mirror_h = visitor_face_right;
            self.other = Some(OtherPet::Remote(v));
            self.visitor_bubble = None;
            self.voc_reply_timer = 0.0;
            // Camera was set from the (pre-visit) character x above.
            // Re-center on the new x.
            self.environment
                .set_camera(self.character.pos.x - DISPLAY_WIDTH / 2);
        } else {
            self.other = None;
            self.visitor_bubble = None;
        }
        // The park says so in its own `enter`.
        self.park_company = false;
        // The very first frame after enter broadcasts our pose and
        // position.
        self.vst = MotionSender::new(self.character.pos.x);
        self.visit_silence_timer = 0.0;
        self.last_vbeh = None;
        self.sniff_cooldown = 0.0;
        self.sniff_near_for = 0.0;
        self.peer_behavior = None;
        self.together_in = FIRST_TOGETHER_S;
        ctx.together = Default::default();

        // Our first `vst ` (sent next frame) tells the peer which room
        // we're in, so it can follow us here or we it.
        if let Some(visit) = ctx.visit.as_mut() {
            visit.room.entered(scene_id);
        }
        #[cfg(feature = "ble")]
        self.share_room_on_enter(ctx);

        // Greeting ritual on the very first scene entry of a visit
        // (`greeted == false`). Both cats walk toward the anchor; the
        // inviter (on the left) sends `vgrt` so the invitee mirrors
        // the trigger.
        if let Some(visit) = ctx.visit.as_ref() {
            if !visit.greeted {
                let spot = self.visit_greeting_spot(visit.role);
                let role = visit.role;
                ctx.pending_greeting = Some(spot);
                self.behaviors.trigger(
                    NextBehavior::Greeting,
                    ctx,
                    &mut self.character,
                );
                if matches!(role, crate::context::VisitRole::Inviter) {
                    self.tell(ctx, companion::Tell::Greet);
                }
                if let Some(visit) = ctx.visit.as_mut() {
                    visit.greeted = true;
                }
            }
        }

        // Honor a pending cross-scene plant move arriving at this scene.
        if let Some(pending) = ctx.pending_gardening_move {
            if pending.dest_scene == scene_id && !plant_surfaces.is_empty() {
                if let Some(plant) = get_plant(ctx, pending.plant_id) {
                    let pot = plant.pot;
                    let id = plant.id;
                    if pot != crate::assets::plants::PotKind::Ground {
                        self.placement.enter(
                            PlacementKind::Move { pot, plant_id: id },
                            plant_surfaces,
                            &self.environment,
                        );
                    }
                }
                ctx.pending_gardening_move = None;
            }
        }
    }

    /// Tell the active behavior to wind down quickly (wake from device sleep).
    /// Forwarded by the `Scene` trait method of the same name.
    pub fn mark_behavior_almost_done(&mut self, ctx: &mut GameContext) {
        self.behaviors.mark_almost_done(ctx);
    }

    /// The behavior the pet is running right now.
    pub fn current_behavior_id(&self) -> crate::behavior::BehaviorId {
        self.behaviors.current_id()
    }

    /// The player is stepping out to a non-room scene: set the cat aside in
    /// `slot` instead of ending what it's doing. Call before `exit`, which
    /// then has nothing to abort.
    pub fn suspend_into(&mut self, ctx: &mut GameContext, slot: &mut SuspendedPet) {
        // `SceneManager` never leaves an older stash behind, but if it did,
        // end it properly (its discard borrows ctx's perch state, so put
        // this room's back after).
        if slot.active {
            let (perch, in_cat_bed) = (ctx.perch, ctx.in_cat_bed);
            slot.discard(ctx);
            ctx.perch = perch;
            ctx.in_cat_bed = in_cat_bed;
        }
        self.behaviors.suspend_into(&mut slot.behavior);
        slot.active = true;
        slot.scene = self.scene_id;
        slot.away = 0.0;
        slot.pos = self.character.pos;
        slot.mirror_h = self.character.mirror_h;
        slot.draw_y_offset = self.character.draw_y_offset;
        slot.camera_x = self.environment.camera_x;
        slot.perch = ctx.perch;
        slot.in_cat_bed = ctx.in_cat_bed;
    }

    /// Put the cat back as `slot` left it. Call after `enter`, so the
    /// scene's perches and bounds are already set up.
    pub fn resume_from(&mut self, ctx: &mut GameContext, slot: &mut SuspendedPet) {
        slot.active = false;
        self.environment.set_camera(slot.camera_x);
        self.character.pos = slot.pos;
        self.character.mirror_h = slot.mirror_h;
        self.character.draw_y_offset = slot.draw_y_offset;
        ctx.perch = slot.perch;
        ctx.in_cat_bed = slot.in_cat_bed;
        self.behaviors.resume_from(&mut slot.behavior, ctx);
        self.pose_cat(ctx);
        self.character.eye_override = self.behaviors.current_eye_frame_override();
        self.vst.rebase(self.character.pos.x);
        self.sync_perch(ctx);
        self.resume_company();
    }

    /// Per-scene exit hook. Call before the scene clears any ctx state, since
    /// the interrupted behavior's partial reward reads the scene it ran in.
    pub fn exit(&mut self, ctx: &mut GameContext) {
        self.behaviors.leave(ctx);
        self.part_from_park_cat(ctx);
        // Leaving mid-costume: no poof waiting for the next room.
        ctx.pending_poof = false;
        self.poof_timer = None;
    }

    /// Give this room holiday decorations (call from the room's `enter`).
    pub fn set_holiday_decor(&mut self, ctx: &GameContext, room: &'static RoomDecor) {
        self.decor_room = Some(room);
        self.decor_key = None;
        self.decor_check_in = 0.0;
        self.tick_decor(ctx, 0.0);
    }

    /// Lay the holiday decorations out again when the holidays, the year
    /// or the room's plants change. Checked a few times a second, so a
    /// plant set down where a pumpkin stood moves it straight away.
    fn tick_decor(&mut self, ctx: &GameContext, dt: f32) {
        self.decor_ms = self.decor_ms.wrapping_add((dt * 1000.0) as u32);
        let Some(room) = self.decor_room else {
            return;
        };
        self.decor_check_in -= dt;
        if self.decor_check_in > 0.0 {
            return;
        }
        self.decor_check_in = DECOR_CHECK_SECS;

        let holidays = ctx.holidays();
        let year = ctx.holiday_year();
        let mut blockers: heapless::Vec<Blocker, MAX_BLOCKERS> = heapless::Vec::new();
        let mut hash: u32 = 0x811C_9DC5;
        // Only plants standing on a floor decorations use are in the way
        // (not, say, one up on a shelf or the window sill).
        let mut add = |p: &ShownPlant| {
            let Some(b) = room.plant_blocker(p) else {
                return;
            };
            for v in [b.layer as i32, b.x0, b.x1] {
                hash = (hash ^ v as u32).wrapping_mul(0x0100_0193);
            }
            let _ = blockers.push(b);
        };
        match crate::visit_world::guest(ctx) {
            Some(g) => g.plants.for_room(self.scene_id).iter().for_each(&mut add),
            None => crate::visit_world::room_plants(ctx, self.scene_id).for_each(|p| add(&p)),
        }
        let key = (holidays.0, year, hash);
        if self.decor_key == Some(key) {
            return;
        }
        self.decor_key = Some(key);
        let seed = crate::visit_world::world_seed(ctx);
        place_room(room, holidays, seed, year, &blockers, &mut self.decor);
    }

    /// Draw the holiday decorations standing on `layer`.
    pub fn draw_decor(&self, ctx: &GameContext, renderer: &mut Renderer, layer: PlantLayer) {
        if self.decor.is_empty() {
            return;
        }
        let offset = self.environment.camera_offset(layer.to_env());
        crate::holiday_decor::draw_layer(renderer, &self.decor, layer, offset, !ctx.is_daytime(), self.decor_ms);
    }

    /// The holiday decorations out in this room right now.
    pub fn holiday_decor(&self) -> &[Placed] {
        &self.decor
    }

    /// Milliseconds of holiday animation so far, for rooms' own
    /// decorations (strings of lights).
    pub fn decor_ms(&self) -> u32 {
        self.decor_ms
    }

    /// Start the poof a cut-short witch costume asked for, and run it.
    fn tick_poof(&mut self, ctx: &mut GameContext, dt: f32) {
        if core::mem::take(&mut ctx.pending_poof) {
            self.poof_timer = Some(0.0);
        } else if let Some(t) = self.poof_timer.as_mut() {
            *t += dt;
            if *t >= crate::behaviors::bewitched::POOF_CLOUD_SECS {
                self.poof_timer = None;
            }
        }
    }

    /// World-tick used by callers (e.g. the big-menu overlay) that want the
    /// scene to keep advancing while input is being consumed elsewhere. Runs
    /// the same world updates as `update` but without reading the player's
    /// buttons, dispatching menu/placement input, or returning a scene swap.
    pub fn tick_background(&mut self, ctx: &mut GameContext, dt: f32) {
        ctx.scene_camera_x = self.environment.camera_offset(Layer::Foreground);
        ctx.input.left = false;
        ctx.input.right = false;
        ctx.input.up = false;
        ctx.input.down = false;
        ctx.input.a = false;
        ctx.input.b = false;
        ctx.input.a_just_pressed = false;
        ctx.input.b_just_pressed = false;
        ctx.input.up_just_pressed = false;
        ctx.input.down_just_pressed = false;
        ctx.input.left_just_pressed = false;
        ctx.input.right_just_pressed = false;
        ctx.input.focused = false;

        ctx.scene_plant_health = self.plant_health(ctx);

        self.sky.set_camera_x(self.environment.camera_x);
        self.sky.update(ctx, dt);
        self.wind.update(self.wind_weather(ctx), dt);
        // Unseen lightning doesn't startle the cat (nor, later, on waking).
        let _ = self.sky.take_flash();
        if !is_guest(ctx) {
            tick_plants(ctx);
        }
        // A park cat carries on with the screen off (a playdate's link
        // doesn't: visits end when the screen goes off).
        self.tick_company(ctx, dt, false);
        self.maybe_scan_sniff(ctx);
        self.sync_perch(ctx);
        let prev_x = self.character.pos.x;
        self.behaviors.update(ctx, &mut self.character, dt);
        self.pose_cat(ctx);
        self.character.animate(dt);
        self.character.eye_override = self.behaviors.current_eye_frame_override();
        self.plant_bursts.update(dt);
        self.tick_poof(ctx, dt);
        self.tick_decor(ctx, dt);
        let storm = ctx.weather == crate::time_system::Weather::Storm;
        let raining = storm || ctx.weather == crate::time_system::Weather::Rain;
        self.window_rain.update(dt, raining, storm);
        if self.placement.active() {
            self.placement.update(dt);
        }
        if self.selection.active() {
            self.selection.update(dt);
        }

        // Auto-follow: player isn't panning (they're in the overlay), so the
        // camera tracks the cat normally if a behavior nudged it.
        let cursor_active = self.placement.active() || self.selection.active();
        if !cursor_active && self.character.pos.x != prev_x {
            self.keep_cat_in_view();
        }
    }

    /// Nudge the camera so the cat sits at least FOLLOW_MARGIN inside the
    /// screen edges.
    fn keep_cat_in_view(&mut self) {
        let screen_x = self.character.pos.x - self.environment.camera_x;
        if screen_x < FOLLOW_MARGIN {
            self.environment
                .set_camera(self.character.pos.x - FOLLOW_MARGIN);
        } else if screen_x > DISPLAY_WIDTH - FOLLOW_MARGIN {
            self.environment
                .set_camera(self.character.pos.x - (DISPLAY_WIDTH - FOLLOW_MARGIN));
        }
    }

    /// Put the cat in its behavior's pose, tucked in to fit if it's on a
    /// snug perch.
    fn pose_cat(&mut self, ctx: &GameContext) {
        use crate::behaviors::climbing::{is_snug, snug_pose};
        let mut pose = self.behaviors.current_pose();
        if is_snug(ctx) {
            pose = snug_pose(pose);
            self.character.mirror_h = false;
        }
        self.character.set_pose(pose);
        // It may lie down further along than it sat.
        self.place_on_perch(ctx);
    }

    fn place_on_perch(&mut self, ctx: &GameContext) {
        let c = &mut self.character;
        if let Some((at, p)) = ctx.perch.and_then(|at| Some((at, ctx.perches.get(at.idx as usize)?))) {
            c.pos.x = p.cat_fg_x(at.x, c.pose_id, c.mirror_h, self.environment.camera_x);
            c.pos.y = p.top_y;
        }
    }

    /// Keep a perched cat on its furniture as the layers scroll at their
    /// own speeds, and put the cat back on the floor if a hop down was cut
    /// short. A behavior's pin (drinking from a bowl further back) holds the
    /// cat the same way. Runs before the behavior update so the camera
    /// follow doesn't mistake the shift for the cat walking.
    fn sync_perch(&mut self, ctx: &GameContext) {
        if let Some((layer, x)) = self.behaviors.current_pin() {
            self.character.pos.x = foreground_x(x, layer, self.environment.camera_x);
        }
        if ctx.perch.is_some() {
            self.place_on_perch(ctx);
        } else if self.behaviors.current_id() != BehaviorId::Climbing {
            self.character.pos.y = self.floor_y;
        }
    }

    pub fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        dt: f32,
    ) -> Option<SceneId> {
        ctx.scene_camera_x = self.environment.camera_offset(Layer::Foreground);
        ctx.input.left = buttons.is_pressed(Button::Left);
        ctx.input.right = buttons.is_pressed(Button::Right);
        ctx.input.up = buttons.is_pressed(Button::Up);
        ctx.input.down = buttons.is_pressed(Button::Down);
        ctx.input.a = buttons.is_pressed(Button::A);
        ctx.input.b = buttons.is_pressed(Button::B);
        // `was_just_pressed` is consume-once: calling it here marks the edge
        // as seen and prevents downstream readers (menu, placement, selection)
        // from observing the same press. Only sample for behaviors when there
        // is no overlay competing for the press.
        let overlay_active = self.menu_active
            || self.placement.active()
            || self.selection.active()
            || self.popup_active;
        #[cfg(feature = "ble")]
        let overlay_active = overlay_active || self.invite_confirm.is_open();
        ctx.input.a_just_pressed = !overlay_active && buttons.was_just_pressed(Button::A);
        ctx.input.b_just_pressed = !overlay_active && buttons.was_just_pressed(Button::B);
        ctx.input.up_just_pressed = !overlay_active && buttons.was_just_pressed(Button::Up);
        ctx.input.down_just_pressed = !overlay_active && buttons.was_just_pressed(Button::Down);
        ctx.input.left_just_pressed = !overlay_active && buttons.was_just_pressed(Button::Left);
        ctx.input.right_just_pressed = !overlay_active && buttons.was_just_pressed(Button::Right);
        ctx.input.focused = !overlay_active;
        #[cfg(feature = "desktop")]
        if let Some(input) = crate::sim_hooks::input_override() {
            ctx.input = input;
        }

        // Refresh the aggregate plant-health score behaviors read from ctx.
        ctx.scene_plant_health = self.plant_health(ctx);

        // World ticks regardless of menu state.
        self.sky.set_camera_x(self.environment.camera_x);
        self.sky.update(ctx, dt);
        self.wind.update(self.wind_weather(ctx), dt);
        // Lightning the player can see may make the cat jump.
        if let Some(bolt) = self.sky.take_flash() {
            if crate::behaviors::startled::thunder(ctx, bolt, self.behaviors.current_id()) {
                let next = NextBehavior::Startled(crate::behavior::StartleCause::Thunder);
                self.behaviors.react(next, ctx, &mut self.character);
            }
        }
        // Advance plants once per in-game hour (catches up if many hours elapsed).
        if !is_guest(ctx) {
            tick_plants(ctx);
        }
        // Pet-to-pet: drain any inbound frames from nearby pets, emit our
        // own pending broadcast, and keep company with the other pet
        // (a playdate's, or a park cat), if any.
        self.tick_company(ctx, dt, true);
        self.maybe_scan_sniff(ctx);
        self.sync_perch(ctx);
        let prev_x = self.character.pos.x;
        self.behaviors.update(ctx, &mut self.character, dt);
        self.pose_cat(ctx);
        self.character.animate(dt);
        self.character.eye_override = self.behaviors.current_eye_frame_override();
        self.plant_bursts.update(dt);
        self.tick_poof(ctx, dt);
        self.tick_decor(ctx, dt);
        let storm = ctx.weather == crate::time_system::Weather::Storm;
        let raining = storm || ctx.weather == crate::time_system::Weather::Rain;
        self.window_rain.update(dt, raining, storm);
        if self.placement.active() {
            self.placement.update(dt);
        }
        if self.selection.active() {
            self.selection.update(dt);
        }

        // Auto-follow: when the cat moves on its own, nudge the camera so it
        // stays within FOLLOW_MARGIN of the screen edges. Suppressed while the
        // player is actively panning or steering plant cursors.
        let panning = buttons.is_pressed(Button::Left) || buttons.is_pressed(Button::Right);
        let cursor_active = self.placement.active() || self.selection.active();
        if !panning && !cursor_active && self.character.pos.x != prev_x {
            self.keep_cat_in_view();
        }

        // The other player's game invite is modal, over everything else.
        #[cfg(feature = "ble")]
        if let Some(next) = self.answer_game_invite(ctx, buttons, dt) {
            return next;
        }

        // Popup messages are modal: A or B dismisses, and if the player was
        // tending we re-enter the selection cursor for the next action.
        if self.popup_active {
            if buttons.was_just_pressed(Button::A)
                || buttons.was_just_pressed(Button::B)
                || buttons.was_just_pressed(Button::Menu1)
                || buttons.was_just_pressed(Button::Menu2)
            {
                self.popup_active = false;
                if self.in_tend_mode {
                    self.reenter_tend_selection(ctx);
                }
            } else if buttons.was_just_pressed(Button::Down) {
                self.popup.scroll_down();
            } else if buttons.was_just_pressed(Button::Up) {
                self.popup.scroll_up();
            }
            return None;
        }

        // Cursor modes take precedence over the menu so the player can confirm
        // placement / selection without first dismissing the menu.
        if self.placement.active() {
            return self.handle_placement_input(ctx, buttons);
        }
        if self.selection.active() {
            return self.handle_selection_input(ctx, buttons);
        }

        if self.menu_active {
            return self.handle_menu_input(ctx, buttons);
        }

        if buttons.was_just_pressed(Button::Menu2) {
            // A guest can't garden: it's the host's garden.
            self.menu.open(
                ctx,
                self.scene_id,
                !self.plant_surfaces.is_empty() && !is_guest(ctx),
                ctx.on_vacation,
            );
            self.menu_active = true;
            return None;
        }

        if !self.behaviors.current_captures_dpad() {
            if buttons.is_pressed(Button::Left) {
                self.environment.pan(-PAN_SPEED);
            }
            if buttons.is_pressed(Button::Right) {
                self.environment.pan(PAN_SPEED);
            }
            // Re-pin a perched cat to the camera it'll be drawn with, or it
            // lags the furniture by a frame while panning.
            self.sync_perch(ctx);
        }

        if let Some(next) = ctx.pending_scene.take() {
            return Some(next);
        }
        None
    }

    fn handle_menu_input(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
    ) -> Option<SceneId> {
        match self.menu.handle_input(ctx, buttons) {
            LocationMenuResult::Continue => None,
            LocationMenuResult::Closed => {
                self.menu_active = false;
                // Closing the Tend menu returns to plant selection; only B from
                // the selection cursor itself leaves tend mode.
                if self.in_tend_mode {
                    self.reenter_tend_selection(ctx);
                }
                None
            }
            LocationMenuResult::Action(action) => {
                self.menu_active = false;
                self.apply_menu_action(ctx, action)
            }
        }
    }

    fn handle_placement_input(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
    ) -> Option<SceneId> {
        let kind = self.placement.current_kind();
        match self.placement.handle_input(buttons, &mut self.environment) {
            PlacementResult::Continue => None,
            PlacementResult::Cancelled => {
                self.pending_ground_seed = None;
                // Re-enter tend selection if we cancelled out of a within-scene
                // move; otherwise just drop back to play.
                if self.in_tend_mode {
                    self.reenter_tend_selection(ctx);
                }
                None
            }
            PlacementResult::Confirm { layer, x, y_snap } => {
                self.commit_placement(ctx, kind, layer, x, y_snap);
                if self.in_tend_mode {
                    self.reenter_tend_selection(ctx);
                }
                None
            }
        }
    }

    fn commit_placement(
        &mut self,
        ctx: &mut GameContext,
        kind: PlacementKind,
        layer: PlantLayer,
        x: i32,
        y_snap: i32,
    ) {
        match kind {
            PlacementKind::Pot(pot) => {
                // Cap to 16 plants per scene.
                let scene_count = ctx.plants.iter().filter(|p| p.scene == self.scene_id).count();
                if scene_count < 16 {
                    let placed = place_empty_pot(ctx, self.scene_id, layer, x, y_snap, pot);
                    log!(Plant, "{:?} pot placed in {:?}: {}", pot, self.scene_id, done(placed.is_some()));
                }
            }
            PlacementKind::Ground => {
                if let Some(seed) = self.pending_ground_seed.take() {
                    let scene_count =
                        ctx.plants.iter().filter(|p| p.scene == self.scene_id).count();
                    if scene_count < 16 {
                        let planted = plant_in_ground(ctx, self.scene_id, layer, x, y_snap, seed);
                        log!(Plant, "{:?} planted in the ground in {:?}: {}", seed, self.scene_id, done(planted.is_some()));
                    }
                }
            }
            PlacementKind::GroundSeed => {
                if let Some(seed) = self.pending_ground_seed.take() {
                    let scene_count =
                        ctx.plants.iter().filter(|p| p.scene == self.scene_id).count();
                    if scene_count < 16 {
                        let planted = plant_in_ground(ctx, self.scene_id, layer, x, y_snap, seed);
                        log!(Plant, "{:?} planted in the ground in {:?}: {}", seed, self.scene_id, done(planted.is_some()));
                    }
                }
            }
            PlacementKind::Move { plant_id, .. } => {
                log!(Plant, "#{} moved to {:?}", plant_id, self.scene_id);
                move_plant(ctx, plant_id, self.scene_id, layer, x, y_snap);
            }
        }
    }

    fn handle_selection_input(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
    ) -> Option<SceneId> {
        match self.selection.handle_input(ctx, buttons, &mut self.environment) {
            SelectionResult::Continue => None,
            SelectionResult::Cancelled => {
                self.in_tend_mode = false;
                self.pending_ground_seed = None;
                None
            }
            SelectionResult::Confirm(id) => {
                self.handle_selection_confirm(ctx, id);
                None
            }
        }
    }

    fn handle_selection_confirm(&mut self, ctx: &mut GameContext, id: u32) {
        // Selection is reused for two flows: tending an existing plant, and
        // dropping a seed into an empty pot. Inspect which mode we're in by
        // looking at whether a pending seed was queued.
        if let Some(seed) = self.pending_ground_seed.take() {
            // We were planting a seed; this id is the empty pot.
            let _ = plant_seed_into_pot(ctx, id, seed);
            return;
        }
        // Otherwise: open the dynamic Tend menu for this plant.
        self.last_tended_plant_id = Some(id);
        self.in_tend_mode = true;
        self.menu.open_tend(ctx, self.scene_id, id);
        self.menu_active = true;
    }

    /// Re-open the plant-selection cursor for the next tend action. Drops out
    /// of tend mode if no plants remain in the scene.
    fn reenter_tend_selection(&mut self, ctx: &GameContext) {
        let found = self.selection.enter(
            ctx,
            &mut self.environment,
            self.scene_id,
            SelectionFilter::All,
            self.last_tended_plant_id,
        );
        if !found {
            self.in_tend_mode = false;
        }
    }

    pub fn apply_menu_action(
        &mut self,
        ctx: &mut GameContext,
        action: LocationAction,
    ) -> Option<SceneId> {
        log_action(ctx, action);
        match action {
            LocationAction::Affection(variant) => {
                self.behaviors.trigger(
                    NextBehavior::Affection(variant),
                    ctx,
                    &mut self.character,
                );
            }
            LocationAction::Attention(variant) => {
                if variant == crate::behavior::AttentionVariant::SlowBlink {
                    // So the player sees it blink back.
                    self.keep_cat_in_view();
                }
                self.behaviors.trigger(
                    NextBehavior::Attention(variant),
                    ctx,
                    &mut self.character,
                );
            }
            LocationAction::Eat(item) => {
                let idx = item as usize;
                if ctx.food_stock[idx] > 0 {
                    ctx.food_stock[idx] -= 1;
                }
                let screen_x = self.character.pos.x - self.environment.camera_x;
                self.character.mirror_h = screen_x < 64;
                self.behaviors.trigger(
                    NextBehavior::Eating(EatingSource::Item(item)),
                    ctx,
                    &mut self.character,
                );
            }
            LocationAction::Groom => {
                self.behaviors
                    .trigger(NextBehavior::BeingGroomed, ctx, &mut self.character);
            }
            LocationAction::Train(kind) => {
                // The game is played with the cat in view, and it holds
                // the d-pad, so the player can't pan to find it.
                self.keep_cat_in_view();
                self.behaviors.trigger(
                    NextBehavior::Training(kind),
                    ctx,
                    &mut self.character,
                );
            }
            LocationAction::Play(variant) => {
                if ctx.toy_is_broken(variant) {
                    self.show_popup(t!("Too damaged! Buy a new one at the store."));
                } else {
                    self.behaviors.trigger(
                        NextBehavior::Playing(variant, false),
                        ctx,
                        &mut self.character,
                    );
                }
            }
            LocationAction::Medicine => {
                if ctx.medicine > 0 {
                    let first_dose = !ctx.medicine_pending;
                    ctx.medicine -= 1;
                    ctx.medicine_pending = true;
                    if first_dose {
                        self.character.play_bursts_styled(&mut ctx.rng, 10, HEAL_STYLE);
                    }
                }
            }
            LocationAction::GoToStore(section) => {
                ctx.store_section = Some(section);
                return Some(SceneId::Store);
            }
            LocationAction::Stargaze => return Some(SceneId::StarMap),
            LocationAction::Gaze => return Some(SceneId::CrystalBall),
            LocationAction::CleanLitterbox => {
                if ctx.litterbox.uses == 0 {
                    self.show_popup(t!("The litterbox is already clean!"));
                } else {
                    // The bathroom sees it's empty and sparkles.
                    ctx.litterbox.empty();
                }
            }
            LocationAction::Wear(id) => {
                if ctx.wear_accessory(id) && id.is_some() {
                    self.character.play_bursts(&mut ctx.rng, 6);
                }
            }
            LocationAction::Gardening(action) => return self.apply_gardening_action(ctx, action),
            LocationAction::GoHome => return Some(SceneId::Inside),
        }
        None
    }

    fn apply_gardening_action(
        &mut self,
        ctx: &mut GameContext,
        action: GardeningAction,
    ) -> Option<SceneId> {
        match action {
            GardeningAction::PlacePot(pot) => {
                self.placement.enter(
                    PlacementKind::Pot(pot),
                    self.plant_surfaces,
                    &self.environment,
                );
            }
            GardeningAction::PlantSeedInPot(seed) => {
                if !ctx.owns_tool(crate::context::ToolKind::Spade) {
                    self.show_popup(t!("You need the Spade to plant seeds. Buy one at the store!"));
                    return None;
                }
                self.pending_ground_seed = Some(seed);
                let found = self.selection.enter(
                    ctx,
                    &mut self.environment,
                    self.scene_id,
                    SelectionFilter::EmptyPot,
                    None,
                );
                if !found {
                    self.pending_ground_seed = None;
                    self.show_popup(t!("No empty pots in this location"));
                }
            }
            GardeningAction::PlantSeedInGround(seed) => {
                if !ctx.owns_tool(crate::context::ToolKind::Spade) {
                    self.show_popup(t!("You need the Spade to plant seeds. Buy one at the store!"));
                    return None;
                }
                self.pending_ground_seed = Some(seed);
                self.placement.enter(
                    PlacementKind::Ground,
                    self.plant_surfaces,
                    &self.environment,
                );
            }
            GardeningAction::StartTend => {
                self.in_tend_mode = true;
                let found = self.selection.enter(
                    ctx,
                    &mut self.environment,
                    self.scene_id,
                    SelectionFilter::All,
                    self.last_tended_plant_id,
                );
                if !found {
                    self.in_tend_mode = false;
                }
            }
            GardeningAction::Water(id) => {
                if !ctx.owns_tool(crate::context::ToolKind::WateringCan) {
                    self.show_popup(
                        t!("You need the Watering Can to water plants. Buy one at the store!"),
                    );
                    return None;
                }
                if let Some(p) = get_plant_mut(ctx, id) {
                    water_plant(p);
                    let mut rng = ctx.rng;
                    self.plant_bursts.trigger(id, &mut rng, 4);
                    ctx.rng = rng;
                }
                if self.in_tend_mode {
                    self.reenter_tend_selection(ctx);
                }
            }
            GardeningAction::Fertilize(id) => {
                if ctx.fertilizer > 0 {
                    if let Some(p) = get_plant_mut(ctx, id) {
                        fertilize_plant(p);
                        ctx.fertilizer = ctx.fertilizer.saturating_sub(1);
                        let mut rng = ctx.rng;
                        self.plant_bursts.trigger(id, &mut rng, 4);
                        ctx.rng = rng;
                    }
                }
                if self.in_tend_mode {
                    self.reenter_tend_selection(ctx);
                }
            }
            GardeningAction::Pluck(id) => {
                pluck_plant(ctx, id);
                if self.in_tend_mode {
                    self.reenter_tend_selection(ctx);
                }
            }
            GardeningAction::StowPot(id) => {
                stow_empty_pot(ctx, id);
                if self.in_tend_mode {
                    self.reenter_tend_selection(ctx);
                }
            }
            GardeningAction::Repot(id, target) => {
                repot_plant(ctx, id, target);
                if self.in_tend_mode {
                    self.reenter_tend_selection(ctx);
                }
            }
            GardeningAction::MoveHere(id) => {
                if let Some(plant) = get_plant(ctx, id) {
                    let pot = plant.pot;
                    if pot != crate::assets::plants::PotKind::Ground {
                        self.placement.enter(
                            PlacementKind::Move { pot, plant_id: id },
                            self.plant_surfaces,
                            &self.environment,
                        );
                    }
                }
            }
            GardeningAction::MoveTo(id, dest) => {
                ctx.pending_gardening_move = Some(crate::context::PendingGardeningMove {
                    plant_id: id,
                    dest_scene: dest,
                });
                self.in_tend_mode = false;
                return Some(dest);
            }
            GardeningAction::InspectDismiss => {
                if self.in_tend_mode {
                    self.reenter_tend_selection(ctx);
                }
            }
        }
        None
    }

    /// The weather whose wind reaches this room: none indoors.
    fn wind_weather(&self, ctx: &GameContext) -> Option<crate::time_system::Weather> {
        crate::behaviors::common::is_outdoor(self.scene_id).then_some(ctx.weather)
    }

    pub fn wind(&self) -> &Wind {
        &self.wind
    }

    pub fn draw_sky(&self, renderer: &mut Renderer, ctx: &GameContext) {
        renderer.set_invert(self.sky.lightning_invert());
        self.sky.draw(renderer, ctx, self.environment.camera_x);
    }

    pub fn draw_layers(&self, renderer: &mut Renderer) {
        self.environment.draw_all_layers(renderer);
    }

    pub fn draw_plants(&self, ctx: &GameContext, renderer: &mut Renderer, layer: PlantLayer) {
        self.draw_plants_where(ctx, renderer, layer, |_| true);
    }

    /// `draw_plants`, but only those standing at heights (`y_snap`) that
    /// `keep` says to, for a layer with something between its surfaces
    /// (the study's window sill is behind its monitor).
    pub fn draw_plants_where(&self, ctx: &GameContext, renderer: &mut Renderer, layer: PlantLayer, keep: fn(i32) -> bool) {
        if self.plant_surfaces.is_empty() {
            return;
        }
        // A guest sees the host's plants here, not its own.
        if let Some(guest) = crate::visit_world::guest(ctx) {
            draw_shown_plants(renderer, &self.environment, self.scene_id, layer, keep, guest.plants.for_room(self.scene_id), &self.wind);
            return;
        }
        let moving = self.placement.moving_plant();
        draw_plants_layer(
            ctx,
            renderer,
            &self.environment,
            self.scene_id,
            layer,
            keep,
            moving.map(|(id, ..)| id),
            &self.wind,
        );
        // The plant being moved follows the cursor, drawn in the layer it
        // would land on. Looked up by id, not scene, so a plant arriving
        // from another scene shows up too.
        if let Some((id, move_layer, x, y_snap)) = moving {
            if move_layer == layer && keep(y_snap) {
                if let Some(plant) = ctx.plants.iter().find(|p| p.id == id) {
                    let offset = self.environment.camera_offset(layer.to_env());
                    draw_plant_at(renderer, plant, x - offset, y_snap, self.wind.bend_at(x));
                }
            }
        }
    }

    /// Where this pet stands to greet the visitor when a visit reaches a
    /// room: both walk in from their spawn spots to sniff at the anchor.
    fn visit_greeting_spot(&self, role: crate::context::VisitRole) -> crate::behaviors::greeting::GreetingSpot {
        let (inviter_x, invitee_x) = (self.visit_anchor_x - VISIT_HALF_GAP, self.visit_anchor_x + VISIT_HALF_GAP);
        match role {
            crate::context::VisitRole::Inviter => crate::behaviors::greeting::facing_spot(inviter_x, invitee_x, true),
            crate::context::VisitRole::Invitee => crate::behaviors::greeting::facing_spot(invitee_x, inviter_x, false),
        }
    }

    /// Ready to be seen. A guest's room waits for the host's plants here
    /// (and its seed), so the room doesn't appear and then fill in.
    pub fn ready(&self, ctx: &GameContext) -> bool {
        let Some(guest) = crate::visit_world::guest(ctx) else {
            return true;
        };
        self.plant_surfaces.is_empty() || (guest.plants.has_room(self.scene_id) && guest.host_seed.is_some())
    }

    /// How the plants here make the pet feel. Neutral for a guest: they
    /// aren't its plants.
    fn plant_health(&self, ctx: &GameContext) -> i8 {
        if is_guest(ctx) {
            return 0;
        }
        scene_plant_health_score(ctx, self.scene_id).clamp(-100, 100) as i8
    }

    /// The visiting pet is in this room (it may be elsewhere until one of
    /// them follows the other).
    fn peer_here(&self, ctx: &GameContext) -> bool {
        ctx.visit.as_ref().is_some_and(|v| v.room.peer_room() == Some(self.scene_id))
    }

    pub fn draw_character(&self, renderer: &mut Renderer, ctx: &GameContext) {
        let camera_offset = self.environment.camera_offset(Layer::Foreground);
        self.character.draw(renderer, camera_offset, ctx.accessory_worn);
        // The other pet sits behind the local cat's overlays but on top
        // of the base sprite. Same z-order as having two siblings on
        // the same layer.
        self.draw_other(renderer, ctx, camera_offset);
        let screen = Point::new(
            self.character.pos.x - camera_offset,
            self.character.pos.y,
        );
        self.behaviors
            .draw_overlay(renderer, ctx, screen, self.character.mirror_h);
        if let Some(t) = self.poof_timer {
            crate::behaviors::bewitched::draw_poof_cloud(renderer, screen, self.character.mirror_h, t);
        }
        self.character.draw_sick_overlay(renderer, camera_offset, ctx);
        self.character.draw_bursts(renderer, screen);
        self.plant_bursts.draw(ctx, renderer, &self.environment);
    }

    pub fn draw_menu(&self, renderer: &mut Renderer) {
        self.menu.draw(renderer);
    }

    pub fn draw_overlay(&self, ctx: &GameContext, renderer: &mut Renderer) {
        // The player's words go in the corner away from the cat, unless a
        // sound heard from nearby is showing there.
        let screen_x = self.character.pos.x - self.environment.camera_offset(Layer::Foreground);
        let corner = self.heard_flash.map_or(Corner::away_from(screen_x), |f| f.corner.other());
        bubble::draw_player_view(renderer, self.behaviors.player_view(), corner);
        // Cursor overlays (placement reticle, selection marker). Drawn last so
        // they sit above sprites and plants.
        self.placement.draw(renderer, &self.environment);
        self.selection.draw(ctx, renderer, &self.environment);
        if let Some(flash) = self.heard_flash {
            bubble::draw_heard(renderer, flash.icon, flash.corner, bubble::bob(flash.elapsed));
        }
        if self.popup_active {
            self.popup.draw(renderer, true);
        }
        #[cfg(feature = "ble")]
        self.invite_confirm.draw(renderer);
    }
}

// Reuse plant_system helpers in other modules via re-export.
#[allow(unused_imports)]
pub use plant_system::scene_plant_health_score as plant_health;

fn done(ok: bool) -> &'static str {
    if ok { "done" } else { "couldn't" }
}

/// Log what the player asked for, as they asked: before it's carried out,
/// with what they have.
fn log_action(ctx: &GameContext, action: LocationAction) {
    match action {
        LocationAction::Eat(food) => {
            log!(Player, "feeds {:?} ({} in stock)", food, ctx.food_stock[food as usize]);
        }
        LocationAction::Play(crate::behavior::PlayVariant::Hand) => log!(Player, "plays, by hand"),
        LocationAction::Play(toy) => {
            let left = toy.to_toy_variant().and_then(|t| ctx.find_toy(t)).map_or(0, |i| ctx.toys[i].durability);
            log!(Player, "plays with {:?} ({} uses left in it)", toy, left);
        }
        LocationAction::Train(kind) => log!(Player, "trains {:?}", kind),
        LocationAction::Affection(v) => log!(Player, "gives affection: {:?}", v),
        LocationAction::Attention(v) => log!(Player, "gets its attention: {:?}", v),
        LocationAction::Groom => log!(Player, "grooms the cat"),
        LocationAction::Medicine => log!(Player, "gives medicine ({} in stock)", ctx.medicine),
        LocationAction::CleanLitterbox => {
            log!(Player, "cleans the litterbox ({} uses in it)", ctx.litterbox.uses);
        }
        LocationAction::Wear(Some(id)) => log!(Player, "puts the {:?} on the cat", id),
        LocationAction::Wear(None) => log!(Player, "takes off what the cat is wearing"),
        LocationAction::Stargaze => log!(Player, "looks through the telescope"),
        LocationAction::Gaze => log!(Player, "looks into the crystal ball"),
        LocationAction::GoToStore(section) => log!(Player, "goes to the store, for {:?}", section),
        LocationAction::GoHome => log!(Player, "ends the trip"),
        LocationAction::Gardening(GardeningAction::InspectDismiss) => {}
        LocationAction::Gardening(a) => log!(Player, "gardening: {:?}", a),
    }
}

/// A window in a wall looking out on the sky. Call it right after
/// `draw_sky`: it blacks out everything outside the opening (tall sky
/// sprites such as the balloon or plane included), then draws the frame and a
/// filled sill. `win_sx` is the opening's left edge on screen.
pub fn draw_window_cutout(renderer: &mut Renderer, win_sx: i32, win_y: i32, win_w: i32, win_h: i32) {
    draw_window_cutout_with(renderer, win_sx, win_y, win_w, win_h, true);
}

/// `draw_window_cutout` without the sill: just the opening and its frame.
pub fn draw_window_cutout_no_sill(renderer: &mut Renderer, win_sx: i32, win_y: i32, win_w: i32, win_h: i32) {
    draw_window_cutout_with(renderer, win_sx, win_y, win_w, win_h, false);
}

fn draw_window_cutout_with(renderer: &mut Renderer, win_sx: i32, win_y: i32, win_w: i32, win_h: i32, sill: bool) {
    use embedded_graphics::prelude::Size;
    black_out_wall(renderer, win_sx, win_y, win_w, win_h);
    // Inner outline, outer outline, and a filled sill.
    renderer.draw_rect(
        Point::new(win_sx, win_y),
        Size::new(win_w as u32, win_h as u32),
        false,
    );
    renderer.draw_rect(
        Point::new(win_sx - 4, win_y - 4),
        Size::new((win_w + 8) as u32, (win_h + 8) as u32),
        false,
    );
    if sill {
        renderer.draw_rect(
            Point::new(win_sx - 6, win_y + win_h + 4),
            Size::new((win_w + 12) as u32, 3),
            true,
        );
    }
}

/// Black out everything outside a window's opening: the wall it's in.
pub fn black_out_wall(renderer: &mut Renderer, win_sx: i32, win_y: i32, win_w: i32, win_h: i32) {
    use embedded_graphics::prelude::Size;
    const DISPLAY_WIDTH: i32 = 128;
    const DISPLAY_HEIGHT: i32 = 64;
    let wall_bottom = win_y + win_h;
    let screen_left = win_sx.max(0);
    let screen_right = (win_sx + win_w).min(DISPLAY_WIDTH);

    if screen_left > 0 {
        renderer.fill_rect_off(
            Point::new(0, 0),
            Size::new(screen_left as u32, DISPLAY_HEIGHT as u32),
        );
    }
    if screen_right < DISPLAY_WIDTH {
        renderer.fill_rect_off(
            Point::new(screen_right, 0),
            Size::new((DISPLAY_WIDTH - screen_right) as u32, DISPLAY_HEIGHT as u32),
        );
    }
    if win_y > 0 && screen_right > screen_left {
        renderer.fill_rect_off(
            Point::new(screen_left, 0),
            Size::new((screen_right - screen_left) as u32, win_y as u32),
        );
    }
    if wall_bottom < DISPLAY_HEIGHT && screen_right > screen_left {
        renderer.fill_rect_off(
            Point::new(screen_left, wall_bottom),
            Size::new(
                (screen_right - screen_left) as u32,
                (DISPLAY_HEIGHT - wall_bottom) as u32,
            ),
        );
    }
}
