use core::{mem::MaybeUninit, ptr::addr_of_mut};

use crate::{
    context::GameContext,
    input::{Button, Buttons},
    render::Renderer,
    location_scene::SuspendedPet,
    scenes::{menu_scene::MenuScene, minigame, tool, ActiveScene},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum SceneId {
    Inside,
    Outside,
    Bedroom,
    Kitchen,
    Treehouse,
    Menu,
    #[cfg(debug_menu)]
    PoseViewer,
    Stats,
    Forecast,
    Store,
    Adoption,
    PetInfo,
    Credits,
    #[cfg(debug_menu)]
    DebugBehaviors,
    #[cfg(debug_menu)]
    DebugEnv,
    #[cfg(debug_menu)]
    DebugStats,
    #[cfg(debug_menu)]
    DebugTime,
    #[cfg(all(debug_menu, rgb_led))]
    DebugLed,
    #[cfg(debug_menu)]
    DebugPlants,
    #[cfg(debug_menu)]
    DebugPower,
    #[cfg(debug_menu)]
    DebugContext,
    #[cfg(debug_menu)]
    DebugHwTest,
    #[cfg(all(debug_menu, feature = "wifi"))]
    DebugWifi,
    #[cfg(all(debug_menu, feature = "ble"))]
    DebugSocial,
    #[cfg(debug_menu)]
    DebugSpirit,
    #[cfg(feature = "ble")]
    Social,
    #[cfg(feature = "ble")]
    Travel,
    Zoomies,
    Breakout,
    Snake,
    Memory,
    Maze,
    Hanjie,
    TicTacToe,
    LightsOut,
    Pipes,
    Platformer,
    VacationPark,
    VacationForest,
    VacationAquarium,
    VacationBeach,
    Herding,
    Meowltiply,
    Sudokat,
    Reversi,
    SunnySpot,
    Purrimeter,
    LuckyLanding,
    Yarnball,
    BalancingAct,
    SleepingDogs,
    MiniGolf,
    LaserBounce,
    BoxedIn,
    PestControl,
    PawPong,
    Life,
    Meowteor,
    Scratch,
    CatTree,
    HideSeek,
    TreatToss,
    Garage,
    SaveRecovery,
    Dice,
    LuckyNumbers,
    #[cfg(rgb_led)]
    Flashlight,
    EightBall,
    Calculator,
    #[cfg(feature = "wifi")]
    WifiScanner,
    Timer,
    Pomodoro,
    Breathe,
    Metronome,
    Morse,
    #[cfg(feature = "ble")]
    Remote,
    Converter,
    Vet,
    Genome,
    StarMap,
    CrystalBall,
    Bathroom,
    Study,
}

impl SceneId {
    /// Every variant in declaration order, so `ALL[id as usize] == id`.
    const ALL: &[SceneId] = &[
        SceneId::Inside,
        SceneId::Outside,
        SceneId::Bedroom,
        SceneId::Kitchen,
        SceneId::Treehouse,
        SceneId::Menu,
        #[cfg(debug_menu)]
        SceneId::PoseViewer,
        SceneId::Stats,
        SceneId::Forecast,
        SceneId::Store,
        SceneId::Adoption,
        SceneId::PetInfo,
        SceneId::Credits,
        #[cfg(debug_menu)]
        SceneId::DebugBehaviors,
        #[cfg(debug_menu)]
        SceneId::DebugEnv,
        #[cfg(debug_menu)]
        SceneId::DebugStats,
        #[cfg(debug_menu)]
        SceneId::DebugTime,
        #[cfg(all(debug_menu, rgb_led))]
        SceneId::DebugLed,
        #[cfg(debug_menu)]
        SceneId::DebugPlants,
        #[cfg(debug_menu)]
        SceneId::DebugPower,
        #[cfg(debug_menu)]
        SceneId::DebugContext,
        #[cfg(debug_menu)]
        SceneId::DebugHwTest,
        #[cfg(all(debug_menu, feature = "wifi"))]
        SceneId::DebugWifi,
        #[cfg(all(debug_menu, feature = "ble"))]
        SceneId::DebugSocial,
        #[cfg(debug_menu)]
        SceneId::DebugSpirit,
        #[cfg(feature = "ble")]
        SceneId::Social,
        #[cfg(feature = "ble")]
        SceneId::Travel,
        SceneId::Zoomies,
        SceneId::Breakout,
        SceneId::Snake,
        SceneId::Memory,
        SceneId::Maze,
        SceneId::Hanjie,
        SceneId::TicTacToe,
        SceneId::LightsOut,
        SceneId::Pipes,
        SceneId::Platformer,
        SceneId::VacationPark,
        SceneId::VacationForest,
        SceneId::VacationAquarium,
        SceneId::VacationBeach,
        SceneId::Herding,
        SceneId::Meowltiply,
        SceneId::Sudokat,
        SceneId::Reversi,
        SceneId::SunnySpot,
        SceneId::Purrimeter,
        SceneId::LuckyLanding,
        SceneId::Yarnball,
        SceneId::BalancingAct,
        SceneId::SleepingDogs,
        SceneId::MiniGolf,
        SceneId::LaserBounce,
        SceneId::BoxedIn,
        SceneId::PestControl,
        SceneId::PawPong,
        SceneId::Life,
        SceneId::Meowteor,
        SceneId::Scratch,
        SceneId::CatTree,
        SceneId::HideSeek,
        SceneId::TreatToss,
        SceneId::Garage,
        SceneId::SaveRecovery,
        SceneId::Dice,
        SceneId::LuckyNumbers,
        #[cfg(rgb_led)]
        SceneId::Flashlight,
        SceneId::EightBall,
        SceneId::Calculator,
        #[cfg(feature = "wifi")]
        SceneId::WifiScanner,
        SceneId::Timer,
        SceneId::Pomodoro,
        SceneId::Breathe,
        SceneId::Metronome,
        SceneId::Morse,
        #[cfg(feature = "ble")]
        SceneId::Remote,
        SceneId::Converter,
        SceneId::Vet,
        SceneId::Genome,
        SceneId::StarMap,
        SceneId::CrystalBall,
        SceneId::Bathroom,
        SceneId::Study,
    ];

    pub fn to_u8(self) -> u8 {
        self as u8
    }

    pub fn from_u8(v: u8) -> Option<SceneId> {
        Self::ALL.get(v as usize).copied()
    }

    /// Whether a crash-resume intent may boot straight into this scene.
    /// Adoption only runs without a save, Social needs a live
    /// Bluetooth session, Menu is an overlay that is never swapped to, and
    /// SaveRecovery is chosen by the boot path itself. Remote would start
    /// Bluetooth advertising unasked after a reset (and loop if BLE was
    /// what crashed).
    pub fn resumable(self) -> bool {
        match self {
            SceneId::Adoption | SceneId::Menu | SceneId::SaveRecovery => false,
            #[cfg(feature = "ble")]
            SceneId::Remote => false,
            #[cfg(feature = "ble")]
            SceneId::Social => false,
            #[cfg(feature = "ble")]
            SceneId::Travel => false,
            _ => true,
        }
    }

    /// Whether Menu 1 opens the big menu from this scene. Menu 1 is the
    /// global escape hatch, so only scenes the player must not leave
    /// opt out: Adoption hasn't saved a pet yet (leaving would persist a
    /// nameless one), and SaveRecovery locks storage over an unreadable
    /// save until the player decides what to do with it. The hardware
    /// test has Menu1 under test, and its own way out.
    pub fn allows_global_menu(self) -> bool {
        match self {
            SceneId::Adoption | SceneId::SaveRecovery => false,
            #[cfg(debug_menu)]
            SceneId::DebugHwTest => false,
            _ => true,
        }
    }

    /// Whether swapping into this scene from `room` (the room the player
    /// was last in, `ctx.last_main_scene`) may run a due radio scan (and
    /// save) behind the fade. Only a real change of place pays the
    /// ~3 s scan: a quick check of Pet stats on waking, and the trip back
    /// to the same room, don't, so "wake, check, care" has no blackout.
    pub fn allows_scan_from(self, room: SceneId) -> bool {
        self != SceneId::Stats && self != room
    }

    /// A place the pet is in (a home room or a vacation spot), built on
    /// `LocationScene`. Everything else is a screen the player visits.
    pub fn is_room(self) -> bool {
        crate::behaviors::common::is_home_room(self)
            || matches!(
                self,
                SceneId::VacationPark
                    | SceneId::VacationForest
                    | SceneId::VacationAquarium
                    | SceneId::VacationBeach
            )
    }
}

// Keep `ALL` in declaration order: a reordered entry fails the build. A
// variant left out of `ALL` is merely never resumed.
const _: () = {
    let mut i = 0;
    while i < SceneId::ALL.len() {
        assert!(SceneId::ALL[i] as usize == i);
        i += 1;
    }
};

/// For the log, scenes whose id doesn't say what the player is using.
fn what_it_is(scene: SceneId) -> &'static str {
    match scene {
        SceneId::StarMap => " (the telescope)",
        SceneId::Life => " (Conway's)",
        _ => "",
    }
}

pub trait Scene {
    fn enter(&mut self, _ctx: &mut GameContext) {}
    fn exit(&mut self, _ctx: &mut GameContext) {}
    fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        dt: f32,
    ) -> Option<SceneId>;
    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, dt_ms: u64);

    /// Advance world state without consuming input or returning a scene swap.
    /// Called on the underlying scene while the big-menu overlay is open so
    /// timers, behaviors, and animations keep moving while the player navigates
    /// the menu. Default is a no-op (the scene pauses).
    fn tick_background(&mut self, _ctx: &mut GameContext, _dt: f32) {}

    /// The room this scene wraps, for scenes built on `LocationScene`.
    fn location_mut(&mut self) -> Option<&mut crate::location_scene::LocationScene> {
        None
    }
}

/// Screen-off time (game seconds) on a non-room screen before the player is
/// taken back to the cat's room. The cat only lives in rooms, so a device
/// put down in a minigame would otherwise freeze it while the days go by.
pub const DARK_EXIT_SECS: f32 = 600.0;

pub struct SceneManager {
    current: ActiveScene,
    current_id: SceneId,
    /// Big-menu overlay drawn over `current` without exiting it. Opened
    /// instantly (no transition) when the underlying scene requests
    /// `SceneId::Menu`; closed instantly when the menu is dismissed or
    /// when a chosen item matches the underlying scene.
    overlay: Option<MenuScene>,
    /// True after the overlay has dispatched a scene-swap action. Input is
    /// frozen but the menu stays drawn so the player sees the fade-out
    /// covering the menu rather than briefly revealing the underlying scene.
    /// Cleared by `swap_to` when the transition midpoint actually fires.
    overlay_pending_close: bool,
    /// The cat as it was when the player last stepped out of a room to a
    /// non-room scene, put back if they return to that room soon enough.
    /// RAM only: lost on reset and never saved.
    suspended: SuspendedPet,
    /// Game seconds stepped with the screen off since it was last on.
    dark_for: f32,
    /// What was going on in the last room's sky, while the player is between
    /// rooms. RAM only.
    held_sky: Option<HeldSky>,
}

/// What carries over from one room's sky to the next: a balloon, plane or
/// flock of birds, and the weather, which may be partway through changing.
struct HeldSky {
    event: Option<crate::sky::SkyEventEntity>,
    weather: Option<crate::sky::ShownWeather>,
    /// The room it was seen from.
    scene: SceneId,
    /// Whether a playdate was on.
    visiting: bool,
}

impl HeldSky {
    /// Whether `scene` looks out on the same sky: the rooms at home share
    /// one, and each vacation spot has its own. A playdate starting or
    /// ending changes it too, so the two pets don't see different things.
    fn seen_from(&self, scene: SceneId, ctx: &GameContext) -> bool {
        let home = crate::behaviors::common::is_home_room;
        self.visiting == ctx.visit.is_some()
            && (self.scene == scene || (home(self.scene) && home(scene)))
    }
}

impl SceneManager {
    /// Build a manager by value. Fine on the desktop and in tests; the
    /// firmware builds its manager in place inside `Game` (see
    /// [`Self::init_in`]), because a scene is several KB and the C3's
    /// stack can't hold extra copies of it.
    pub fn new(ctx: &mut GameContext, start: SceneId) -> Self {
        let mut slot = MaybeUninit::uninit();
        Self::init_in(&mut slot, ctx, start);
        // SAFETY: `init_in` initialised every field.
        unsafe { slot.assume_init() }
    }

    /// Build a manager directly in `slot` and enter the start scene. The
    /// scene is constructed in its final place, never as a stack temporary.
    pub fn init_in<'a>(
        slot: &'a mut MaybeUninit<Self>,
        ctx: &mut GameContext,
        start: SceneId,
    ) -> &'a mut Self {
        let p = slot.as_mut_ptr();
        // SAFETY: each field is written exactly once through `p` before
        // the slot is treated as initialised. `MaybeUninit<T>` has the same
        // layout as `T`, so the field pointer casts are sound.
        unsafe {
            let current = &mut *addr_of_mut!((*p).current).cast::<MaybeUninit<ActiveScene>>();
            ActiveScene::write_from_id(current, start);
            addr_of_mut!((*p).current_id).write(start);
            addr_of_mut!((*p).overlay).write(None);
            addr_of_mut!((*p).overlay_pending_close).write(false);
            addr_of_mut!((*p).suspended).write(SuspendedPet::new());
            addr_of_mut!((*p).dark_for).write(0.0);
            addr_of_mut!((*p).held_sky).write(None);
            let manager = slot.assume_init_mut();
            log!(Scene, "starting in {:?}", start);
            manager.current.as_scene_mut().enter(ctx);
            manager
        }
    }

    /// Compile-time check that `init_in` writes every field: this
    /// exhaustive pattern stops compiling when a field is added, as a
    /// reminder to initialise it there too.
    #[allow(dead_code)]
    fn init_in_covers_every_field(self) {
        let Self {
            current: _,
            current_id: _,
            overlay: _,
            overlay_pending_close: _,
            suspended: _,
            dark_for: _,
            held_sky: _,
        } = self;
    }

    /// Replace the current scene with a fresh `next`, built in place. The
    /// old scene is dropped first, so the two never exist at once.
    fn replace_current(&mut self, next: SceneId) {
        /// Armed while the slot holds a dropped scene. If building the new
        /// one panics and unwinds (desktop/tests), the manager would drop
        /// the old scene a second time, so turn that into an abort: a panic
        /// in a destructor during unwinding aborts. Firmware panics reset.
        struct AbortOnUnwind;
        impl Drop for AbortOnUnwind {
            fn drop(&mut self) {
                panic!("scene constructor panicked during a swap");
            }
        }

        let slot = addr_of_mut!(self.current);
        let guard = AbortOnUnwind;
        // SAFETY: `slot` points to a live scene, which is dropped once and
        // then immediately overwritten with a new one. Nothing reads the
        // slot in between, and `guard` covers an unwinding constructor.
        unsafe {
            core::ptr::drop_in_place(slot);
            ActiveScene::write_from_id(&mut *slot.cast::<MaybeUninit<ActiveScene>>(), next);
        }
        core::mem::forget(guard);
        self.current_id = next;
    }

    /// The scene currently running underneath any menu overlay.
    pub fn current_id(&self) -> SceneId {
        self.current_id
    }

    /// Tick the current scene and report any swap it requested.
    ///
    /// The swap is no longer applied inline. The caller (`Game`) defers it
    /// until the screen transition reaches its midpoint, so the player sees
    /// the fade-out then fade-in rather than an instant cut.
    ///
    /// Menu 1 is intercepted here, before the scene sees input, and opens
    /// the big-menu overlay from any scene that `allows_global_menu`, even
    /// over the scene's own popups or sub-menus. Scenes can also open it by
    /// returning `SceneId::Menu`. Either way it doesn't fade or exit the
    /// underlying scene, and dismissing it returns to the same state.
    pub fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        dt: f32,
    ) -> Option<SceneId> {
        self.dark_for = 0.0;
        self.suspended.tick(dt);
        self.tick_held_sky(ctx, dt);
        if let Some(overlay) = self.overlay.as_mut() {
            // Underlying scene keeps ticking (timers, animations, behaviors)
            // but doesn't receive input or get to request scene swaps.
            self.current.as_scene_mut().tick_background(ctx, dt);

            if self.overlay_pending_close {
                // A swap has already been dispatched; freeze the menu and let
                // the in-flight transition cover it before `swap_to` tears it
                // down at midpoint.
                return None;
            }

            let result = overlay.update(ctx, buttons, dt);
            if overlay.take_dismissed() {
                // Player pressed Menu1/Menu2/B to back out. Close the overlay
                // and stay on the current scene (no transition).
                overlay.exit(ctx);
                self.overlay = None;
                return None;
            }
            if let Some(id) = result {
                if id == self.current_id {
                    overlay.exit(ctx);
                    self.overlay = None;
                    return None;
                }
                // Real swap requested. Leave the menu drawn while the
                // transition plays; `swap_to` will close it at the midpoint.
                self.overlay_pending_close = true;
                return Some(id);
            }
            return None;
        }

        if self.current_id.allows_global_menu() && buttons.was_just_pressed(Button::Menu1) {
            // Keep the world moving on the frame the menu opens; the scene
            // gets `tick_background` every frame the overlay is up anyway.
            self.current.as_scene_mut().tick_background(ctx, dt);
            self.open_overlay(ctx);
            return None;
        }

        match self.current.as_scene_mut().update(ctx, buttons, dt) {
            Some(SceneId::Menu) => {
                self.open_overlay(ctx);
                None
            }
            other => other,
        }
    }

    fn open_overlay(&mut self, ctx: &mut GameContext) {
        detail!(Scene, "menu opened over {:?}", self.current_id);
        let mut overlay = MenuScene::new();
        overlay.enter(ctx);
        self.overlay = Some(overlay);
    }

    /// Whether the big-menu overlay is currently open.
    pub fn menu_open(&self) -> bool {
        self.overlay.is_some()
    }

    /// Apply a deferred scene swap. Called from `Game` at the transition
    /// midpoint while the screen is fully black.
    ///
    /// Stepping out of a room to a non-room scene sets the cat aside
    /// instead of ending its behavior, and coming back to the same room
    /// soon after picks it up again (see `SuspendedPet`).
    pub fn swap_to(&mut self, ctx: &mut GameContext, next: SceneId) {
        if let Some(mut overlay) = self.overlay.take() {
            overlay.exit(ctx);
        }
        self.overlay_pending_close = false;
        // Settle a stash that won't be resumed before a new room's `enter`
        // changes the ctx its partial reward reads.
        if self.suspended.active() && self.suspended.stale_for(next, ctx) {
            self.suspended.discard(ctx);
        }
        if !next.is_room() {
            if let Some(room) = self.current.as_scene_mut().location_mut() {
                room.suspend_into(ctx, &mut self.suspended);
            }
        }
        let from = self.current_id;
        if let Some(room) = self.current.as_scene_mut().location_mut() {
            self.held_sky = Some(HeldSky {
                event: room.sky.take_sky_event(),
                weather: room.sky.shown_weather(),
                scene: from,
                visiting: ctx.visit.is_some(),
            });
        }
        self.current.as_scene_mut().exit(ctx);
        if minigame::ALL.contains(&from) {
            log!(Game, "{:?} closed", from);
        } else if tool::ALL.contains(&from) {
            log!(Tool, "{:?} closed", from);
        }
        log!(Scene, "{:?} -> {:?}{}", from, next, what_it_is(next));
        if minigame::ALL.contains(&next) {
            log!(Game, "{:?} opened", next);
        } else if tool::ALL.contains(&next) {
            log!(Tool, "{:?} opened", next);
        }
        self.replace_current(next);
        crate::spirit::brain::on_scene(ctx, next);
        self.current.as_scene_mut().enter(ctx);
        if let Some(room) = self.current.as_scene_mut().location_mut() {
            if let Some(held) = self.held_sky.take().filter(|h| h.seen_from(next, ctx)) {
                if let Some(event) = held.event {
                    room.sky.resume_sky_event(event);
                }
                if let Some(weather) = held.weather {
                    room.sky.resume_weather(weather);
                }
            }
        }
        if self.suspended.scene() == Some(next) {
            if let Some(room) = self.current.as_scene_mut().location_mut() {
                room.resume_from(ctx, &mut self.suspended);
            }
        } else if self.current.as_scene_mut().location_mut().is_some() {
            log!(Cat, "{}", ctx.current_behavior_name.unwrap_or("nothing"));
        }
    }

    /// The sky carries on while no room is showing it.
    fn tick_held_sky(&mut self, ctx: &GameContext, dt: f32) {
        let Some(held) = self.held_sky.as_mut() else {
            return;
        };
        if held.event.as_mut().is_some_and(|event| !event.update(dt)) {
            held.event = None;
        }
        if let Some(weather) = held.weather.as_mut() {
            weather.tick(ctx, dt);
        }
    }

    /// The cat set aside while the player is out of the room, if any.
    pub fn suspended(&self) -> &SuspendedPet {
        &self.suspended
    }

    /// End a held stash now, paying its partial reward. Called before a
    /// save that ends the session (reboot, quitting the simulator), so the
    /// reward isn't lost with the RAM.
    pub fn flush_suspended(&mut self, ctx: &mut GameContext) {
        self.suspended.discard(ctx);
    }

    /// The current scene is ready to be seen (see
    /// [`crate::location_scene::LocationScene::ready`]).
    pub fn ready(&mut self, ctx: &GameContext) -> bool {
        self.location_mut().is_none_or(|room| room.ready(ctx))
    }

    /// The current room, when the current scene is one (see `Scene::location_mut`).
    pub fn location_mut(&mut self) -> Option<&mut crate::location_scene::LocationScene> {
        if self.overlay.is_some() {
            return None;
        }
        self.current.as_scene_mut().location_mut()
    }

    /// Minimal scene tick used by `SleepManager` while the screen is off.
    ///
    /// Ticks the current scene so behaviors and needs keep advancing. The pet
    /// keeps living while the screen is dark, so its own moves between home
    /// rooms (wandering, sheltering from rain) are applied at once with no
    /// transition. Any other requested swap (menu, minigames) is dropped.
    ///
    /// The cat stands still while the player is on any other screen, so
    /// after [`DARK_EXIT_SECS`] this leaves for its room, as Exit would.
    pub fn sleep_update(&mut self, ctx: &mut GameContext, buttons: &mut Buttons, dt: f32) {
        self.suspended.tick(dt);
        self.tick_held_sky(ctx, dt);
        ctx.screen_dark = true;
        if let Some(next) = self.current.as_scene_mut().update(ctx, buttons, dt) {
            if crate::behaviors::common::is_home_room(next) && next != self.current_id {
                self.swap_to(ctx, next);
            }
        }
        self.dark_for += dt;
        if self.dark_for >= DARK_EXIT_SECS
            && !self.current_id.is_room()
            && self.current_id.allows_global_menu()
        {
            let room = crate::scenes::minigame::exit_scene(ctx);
            log!(Sleep, "left on {:?}; back to {:?}", self.current_id, room);
            self.swap_to(ctx, room);
        }
        ctx.screen_dark = false;
    }

    /// Forward a "wind down" signal to the current scene's active behavior.
    /// Called by `SleepManager` on wake so napping/sleeping can decide whether
    /// to honor the wake greeting or stay asleep.
    pub fn mark_behavior_almost_done(&mut self, ctx: &mut GameContext) {
        if let Some(room) = self.current.as_scene_mut().location_mut() {
            room.behaviors.mark_almost_done(ctx);
        }
    }

    pub fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, dt_ms: u64) {
        if let Some(overlay) = self.overlay.as_ref() {
            overlay.draw(ctx, renderer, dt_ms);
        } else {
            self.current.as_scene().draw(ctx, renderer, dt_ms);
        }
    }
}
