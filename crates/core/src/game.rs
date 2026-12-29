use core::{mem::MaybeUninit, ptr::addr_of_mut};
#[cfg(deep_wake)]
use crate::t;

#[cfg(feature = "wifi")]
use crate::platform::radio::WIFI;
use crate::platform::{
    persist, watchdog,
    power::software_reset,
    analog::Analog,
    rng::Rng,
    time::{self, Duration, Instant},
};

use crate::{
    context::{GameContext, PowerAction},
    input::Buttons,
    led::Led,
    render::Renderer,
    save,
    scene::{SceneId, SceneManager},
    sleep_manager::SleepManager,
    time_system::TimeSystem,
    transition::{Style, TransitionManager, TransitionStep},
    wifi_tracker,
};
// The WiFi peripheral stash lives on `GameContext`. The wifi controller
// itself only exists between `radio::acquire` / `radio::release` calls.

/// Boots allowed to resume an interrupted scene change before giving up.
const MAX_RESUME_ATTEMPTS: u8 = 2;

const FPS: u64 = 12;
const FRAME_TIME_MS: u64 = 1000 / FPS;

pub struct Game {
    renderer: Renderer,
    buttons: Buttons,
    context: GameContext,
    scene_manager: SceneManager,
    time_system: TimeSystem,
    sleep_manager: SleepManager,
    transition: TransitionManager,
    /// Scene swap waiting on the current transition's midpoint.
    pending_scene: Option<SceneId>,
    /// True while a transition-out is playing pre-sleep.
    sleep_pending: bool,
    /// True while a transition-out is playing before deep sleep. Deep sleep
    /// is one-way (device resets on wake), so there is no `in_only` reveal
    /// to play afterwards.
    deep_sleep_pending: bool,
    /// True while a transition-out is playing before hibernation. Like deep
    /// sleep it is one-way, unless the save before it fails, in which case
    /// the game fades back in. Never set on boards without `deep_wake`.
    hibernate_pending: bool,
    /// True on the first frame after a sleep-wake transition was started, so
    /// the frame-timer can be reset and we don't apply a huge dt spike.
    just_woke: bool,
    last_dt_ms: u64,
    /// Real-time instant at which the next hourly radio scan (and, when
    /// `save::SAVE_INTERVAL` has passed, the save before it) becomes due.
    /// `None` means "ASAP" (used on boot). The wifi controller itself lives
    /// on `GameContext` so scenes can share it.
    next_scan: Option<Instant>,
    /// Promoted from a local in `run()` so `tick()` can compute dt across
    /// calls. Initialised lazily on the first tick.
    last_frame: Option<Instant>,
    /// True when this boot resumed a scene from a crash-resume intent. The
    /// intent is cleared after the first completed tick.
    resumed_intent: bool,
}

impl Game {
    /// Build a game by value. Fine on the desktop and in tests; the firmware
    /// builds its game in place in a static with [`Self::init_in`], because
    /// `Game` (it holds the current scene) is tens of KB and the C3's main
    /// stack can't hold copies of it.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        renderer: Renderer,
        buttons: Buttons,
        rng: Rng,
        analog: Analog,
        led: Led,
        #[cfg(feature = "wifi")] wifi_peripheral: WIFI<'static>,
    ) -> Self {
        let mut slot = MaybeUninit::uninit();
        Self::init_in(
            &mut slot,
            renderer,
            buttons,
            rng,
            analog,
            led,
            #[cfg(feature = "wifi")]
            wifi_peripheral,
        );
        // SAFETY: `init_in` initialised every field.
        unsafe { slot.assume_init() }
    }

    /// Build the game directly in `slot`: load the save, pick the start
    /// scene and enter it. The context and the scene are constructed in
    /// their final places rather than on the stack and then moved.
    #[allow(clippy::too_many_arguments)]
    pub fn init_in<'a>(
        slot: &'a mut MaybeUninit<Self>,
        renderer: Renderer,
        buttons: Buttons,
        rng: Rng,
        analog: Analog,
        led: Led,
        #[cfg(feature = "wifi")] wifi_peripheral: WIFI<'static>,
    ) -> &'a mut Self {
        let p = slot.as_mut_ptr();
        // SAFETY: `context` is written before this reference to it is made,
        // and no other reference to that field exists until `init_in` ends.
        let context = unsafe {
            addr_of_mut!((*p).context).write(GameContext::new(led));
            &mut *addr_of_mut!((*p).context)
        };
        // Seed the behavior RNG from the hardware peripheral so each boot's
        // behavior choices differ. At this point the RNG alone is only
        // pseudo-random, so real ADC noise is drawn too (the radio is off),
        // and stirred in once the save's entropy pool is loaded.
        let seed = rng.random();
        context.rng = if seed == 0 { 1 } else { seed };
        let mut analog = analog;
        let mut boot_noise = [0u32; 8];
        analog.collect_entropy(&rng, false, &mut boot_noise);
        context.hw_rng = rng;
        context.analog = Some(analog);
        #[cfg(feature = "wifi")]
        {
            context.wifi_peripheral = Some(wifi_peripheral);
        }
        let (reset_label, brownout) = persist::reset_reason();
        log!(Boot, "reset reason: {}", reset_label);
        context.last_reset_reason = reset_label;
        context.last_crash = persist::crash_take();
        if let Some(crash) = &context.last_crash {
            warn!(Boot, "previous reset was a panic: {}", crash.msg);
            for pc in crash.pcs.iter() {
                warn!(Boot, "at 0x{:08x}", pc);
            }
        }

        let outcome = save::load(context);
        let loaded = outcome == save::LoadOutcome::Loaded;
        // A save that exists but can't be read must never be replaced by a
        // new adoption. Storage is locked; show the recovery screen instead.
        let unreadable = outcome == save::LoadOutcome::Unreadable;
        // An unreadable save is left exactly as it is: no clock or pool to
        // continue.
        if !unreadable {
            crate::spirit::resume_after_boot(context);
            let now = time::now_us();
            let mut words = [0u32; 10];
            words[..8].copy_from_slice(&boot_noise);
            words[8] = now as u32;
            words[9] = crate::platform::rng::device_id() as u32;
            crate::spirit::entropy::stir(context, crate::spirit::entropy::Source::Boot, &words);
        }

        // Resume a scene change that a reset interrupted. Capped so a scene
        // that crashes on entry gets at most MAX_RESUME_ATTEMPTS boots before
        // we fall back to the normal start scene.
        let mut resumed = false;
        let start = match persist::intent_peek() {
            _ if unreadable => SceneId::SaveRecovery,
            Some((id, attempts)) if loaded && attempts < MAX_RESUME_ATTEMPTS => {
                match SceneId::from_u8(id).filter(|s| s.resumable()) {
                    Some(scene) => {
                        log!(Boot, "resuming {:?} (attempt {})", scene, attempts + 1);
                        persist::intent_rearm(id, attempts + 1);
                        resumed = true;
                        scene
                    }
                    None => SceneId::Inside,
                }
            }
            Some((id, attempts)) => {
                log!(Boot, "dropping intent {} after {} attempt(s)", id, attempts);
                if loaded { SceneId::Inside } else { SceneId::Adoption }
            }
            None if loaded => SceneId::Inside,
            None => SceneId::Adoption,
        };
        if !resumed {
            persist::intent_clear();
        }

        // When the next scan is due. The RTC timer survives every reset but
        // a power-on, and the scan mark in RTC RAM says when the last scan
        // started: carry on that schedule, so a scan that reset the device
        // isn't retried straight away. A brownout defers a full interval
        // (the RTC may not have survived it). Without a mark (a power-on,
        // desktop), a save written just before a scan still says "the last
        // scan was at this save's moment".
        let since_scan = match (persist::scan_mark_peek(), time::rtc_us()) {
            (Some(mark), Some(now)) if now >= mark => Some(now - mark),
            _ => None,
        };
        let next_scan = if brownout {
            log!(Boot, "brownout; deferring the first scan");
            Some(Instant::now() + wifi_tracker::SCAN_INTERVAL)
        } else if let Some(us) = since_scan {
            let interval = wifi_tracker::SCAN_INTERVAL.as_micros();
            log!(Boot, "last scan {} s ago", us / 1_000_000);
            (us < interval).then(|| Instant::now() + Duration::from_micros(interval - us))
        } else if context.scan_started {
            log!(Boot, "saved just before a scan; deferring the first scan");
            Some(Instant::now() + wifi_tracker::SCAN_INTERVAL)
        } else {
            None
        };
        context.scan_started = false;

        // SAFETY: every remaining field is written exactly once through `p`
        // (the scene manager in place, disjoint from `context`) before the
        // slot is treated as initialised.
        unsafe {
            let scene_manager = &mut *addr_of_mut!((*p).scene_manager).cast::<MaybeUninit<SceneManager>>();
            SceneManager::init_in(scene_manager, context, start);
            addr_of_mut!((*p).renderer).write(renderer);
            addr_of_mut!((*p).buttons).write(buttons);
            addr_of_mut!((*p).time_system).write(TimeSystem::new());
            addr_of_mut!((*p).sleep_manager).write(SleepManager::new());
            addr_of_mut!((*p).transition).write(TransitionManager::new());
            addr_of_mut!((*p).pending_scene).write(None);
            addr_of_mut!((*p).sleep_pending).write(false);
            addr_of_mut!((*p).deep_sleep_pending).write(false);
            addr_of_mut!((*p).hibernate_pending).write(false);
            addr_of_mut!((*p).just_woke).write(false);
            addr_of_mut!((*p).last_dt_ms).write(0);
            addr_of_mut!((*p).next_scan).write(next_scan);
            addr_of_mut!((*p).last_frame).write(None);
            addr_of_mut!((*p).resumed_intent).write(resumed);
            slot.assume_init_mut()
        }
    }

    /// Compile-time check that `init_in` writes every field: this
    /// exhaustive pattern stops compiling when a field is added, as a
    /// reminder to initialise it there too.
    #[allow(dead_code)]
    fn init_in_covers_every_field(self) {
        let Self {
            renderer: _,
            buttons: _,
            context: _,
            scene_manager: _,
            time_system: _,
            sleep_manager: _,
            transition: _,
            pending_scene: _,
            sleep_pending: _,
            deep_sleep_pending: _,
            hibernate_pending: _,
            just_woke: _,
            last_dt_ms: _,
            next_scan: _,
            last_frame: _,
            resumed_intent: _,
        } = self;
    }

    /// Run a single frame: input snapshot, update, draw, post-frame
    /// bookkeeping. Does **not** pace the frame; the caller decides when
    /// to invoke the next tick (the firmware idles to 12 FPS in
    /// `run()`; the desktop binary uses the simulator window's vsync /
    /// sleep instead).
    pub fn tick(&mut self) {
        let frame_start = Instant::now();
        let last_frame = self.last_frame.unwrap_or(frame_start);
        let elapsed_ms = (frame_start.duration_since_epoch()
            - last_frame.duration_since_epoch())
        .as_millis();
        self.last_frame = Some(frame_start);
        self.last_dt_ms = elapsed_ms;

        let dt = elapsed_ms as f32 / 1000.0;

        // Catch up on LED cues that fell due while the last frame ran long
        // (or on desktop, where `run` doesn't drive them).
        self.context.apply_due_led_cues(time::now_us());

        // Reset the inactivity timer whenever the player is touching a button.
        // So does the other player moving in a match: waiting on them isn't
        // being idle, and sleeping would end the playdate.
        let pressed = self.buttons.any_pressed();
        let peer_active = core::mem::take(&mut self.context.peer_activity);
        if pressed || peer_active {
            self.sleep_manager.notify_activity();
        }
        // Touched while its eyes were closing: it stays up. Like the press
        // that wakes it, this one does nothing else.
        if (self.sleep_pending || self.deep_sleep_pending) && (peer_active || self.buttons.any_new_press()) {
            log!(Sleep, "kept awake");
            self.sleep_pending = false;
            self.deep_sleep_pending = false;
            self.transition.reopen();
            self.buttons.consume_all();
        }
        // The cat notices its person is here (and, after a while away, that
        // they've come back).
        if pressed {
            crate::spirit::visits::on_player_active(&mut self.context);
        }
        self.sleep_manager.update_dim(&mut self.renderer);

        // Bring pet-to-pet listening up or down to match what the scenes
        // want (frames themselves are read by the scenes).
        #[cfg(feature = "ble")]
        crate::social_link::tick(&mut self.context);
        #[cfg(all(feature = "ble", not(feature = "wifi")))]
        crate::ble_tracker::poll(&mut self.context);

        self.update(dt);
        crate::spirit::maybe_mark_clock(&mut self.context);

        // Debug-scene-requested scan. Runs immediately (no transition
        // cover) since the player is staring at a debug screen and
        // explicitly asked for fresh data.
        #[cfg(feature = "wifi")]
        if self.context.wifi_scan_requested {
            self.context.wifi_scan_requested = false;
            // No pre-scan save here: repeated debug presses would mean
            // repeated flash writes. The hourly clock still restarts.
            self.next_scan = Some(Instant::now() + wifi_tracker::SCAN_INTERVAL);
            if let Some(t) = time::rtc_us() {
                persist::scan_mark_set(t);
            }
            wifi_tracker::scan_now(&mut self.context);
            self.context.pending_scan_sniff = true;
        }

        self.draw();

        if let Some(action) = self.context.pending_power.take() {
            self.handle_power_action(action);
        }

        // Begin a sleep transition if idle long enough. The actual sleep
        // happens at the transition midpoint inside `update`; the
        // in-only reveal then plays automatically on wake.
        //
        // The adoption screen has no cat to simulate, so it deep-sleeps
        // instead: a device waiting to be adopted (say, in the post) lasts
        // far longer than with light sleep's 15 s batches. A wake button
        // boots it back into adoption, with the same litter (see
        // `persist::litter_set`).
        if !self.transition.is_active()
            && !self.sleep_pending
            && !self.deep_sleep_pending
            && !self.context.keep_awake
            && self.sleep_manager.should_sleep(self.context.visit.is_some())
        {
            #[cfg(deep_wake)]
            let deep = self.scene_manager.current_id() == SceneId::Adoption;
            #[cfg(not(deep_wake))]
            let deep = false;
            if deep {
                log!(Sleep, "idle on adoption; deep sleeping");
                self.deep_sleep_pending = true;
            } else {
                self.sleep_pending = true;
            }
            self.transition.start(Style::Eyelids);
        }

        // Sleep ran inside `update` at the transition midpoint. Reset
        // the frame timer so the next iteration doesn't see the entire
        // sleep duration as one dt.
        if self.just_woke {
            self.just_woke = false;
            self.last_frame = Some(Instant::now());
        }

        // A resumed scene survived a full frame, so the intent is done.
        if self.resumed_intent {
            self.resumed_intent = false;
            persist::intent_clear();
        }
    }

    /// Borrow the renderer so the desktop binary can read its framebuffer
    /// between ticks.
    pub fn renderer(&self) -> &Renderer {
        &self.renderer
    }

    /// The simulated LED, for the desktop binary to draw between ticks.
    #[cfg(feature = "desktop")]
    pub fn led(&self) -> &Led {
        &self.context.led
    }

    /// Apply queued LED changes that are due now. The desktop binary calls
    /// this while it waits out a frame, so cues land between ticks the way
    /// `run()` lands them on the firmware.
    #[cfg(feature = "desktop")]
    pub fn apply_due_led_cues(&mut self) {
        self.context.apply_due_led_cues(time::now_us());
    }

    /// Persist the current state, e.g. before the desktop simulator quits.
    /// Skipped while the adoption scene is up, so quitting mid-adoption
    /// doesn't write a nameless pet that would skip adoption next launch.
    pub fn save(&mut self) -> bool {
        if self.scene_manager.current_id() == SceneId::Adoption {
            return false;
        }
        self.scene_manager.flush_suspended(&mut self.context);
        save::save(&mut self.context)
    }

    pub fn run(&mut self) -> ! {
        loop {
            let frame_start = Instant::now();
            watchdog::feed();
            self.tick();
            let frame_end = frame_start + Duration::from_millis(FRAME_TIME_MS);
            // Queued LED changes land on time, not on the next frame: wait
            // for each one that falls inside this frame, then apply it.
            let end_us = frame_end.duration_since_epoch().as_micros();
            while let Some(cue) = self.context.led_cues.first().copied() {
                if cue.at_us > end_us {
                    break;
                }
                let wait = cue.at_us.saturating_sub(time::now_us());
                time::delay_until(Instant::now() + Duration::from_micros(wait));
                self.context.apply_due_led_cues(cue.at_us);
            }
            // Idle (not spin) for the rest of the frame so the CPU can halt.
            time::delay_until(frame_end);
        }
    }

    fn update(&mut self, dt: f32) {
        // Single point of `time_speed` scaling for the whole frame — every
        // subsystem downstream (time-of-day, sky, behaviors, animations,
        // transitions, minigames) sees the scaled dt. Mirrors the
        // MicroPython main loop; do not re-scale inside subsystems.
        let dt = dt * self.context.time_speed;
        // On a visit as the guest, this advances our own world, not the
        // host's one on screen.
        let time_system = &mut self.time_system;
        crate::visit_world::advance_home(&mut self.context, |ctx| time_system.advance(ctx, dt));
        let requested = self
            .scene_manager
            .update(&mut self.context, &mut self.buttons, dt);

        // Stash a scene swap behind the transition. Requests that arrive
        // while another transition is already running are dropped (but not
        // while waking: the eyelids give way).
        if !self.transition.is_active() || self.transition.eyes_opening() {
            if let Some(next) = requested {
                self.pending_scene = Some(next);
                self.transition.start(Style::Fade);
            }
        }

        // The reveal waits for the new scene to be ready to be seen.
        let hold = !self.scene_manager.ready(&mut self.context);
        match self.transition.update(dt, hold) {
            TransitionStep::Midpoint => {
                // Scene swap at midpoint also doubles as the cover for a
                // wifi scan. The screen is fully black, the scan takes
                // ~1-3 s, and the player just sees a slightly longer fade.
                // Only swaps that go somewhere new qualify (see
                // `SceneId::allows_scan_from`); menu-only transitions never
                // do.
                if let Some(next) = self.pending_scene.take() {
                    // Before the swap: a room's `enter` overwrites
                    // `last_main_scene`.
                    let scan_ok = next.allows_scan_from(self.context.last_main_scene);
                    // Record the intent in RTC RAM (no flash write) so a
                    // reset during the swap or the scan resumes into `next`.
                    if next.resumable() {
                        persist::intent_set(next.to_u8());
                    }
                    self.scene_manager.swap_to(&mut self.context, next);
                    // A skipped swap leaves the schedule alone, so the scan
                    // runs at the first qualifying swap after.
                    if scan_ok {
                        self.maybe_save_and_scan();
                    }
                    persist::intent_clear();
                }
                if self.sleep_pending {
                    self.sleep_pending = false;
                    // The WS2812 latches its colour, so it would otherwise
                    // stay lit through sleep.
                    self.context.led.off();
                    self.sleep_manager.enter_sleep(
                        &mut self.renderer,
                        &mut self.buttons,
                        &mut self.context,
                        &mut self.scene_manager,
                        &mut self.time_system,
                    );
                    // Replace the auto-advanced `In` phase with a fresh
                    // in-only reveal so the eyes open from full black.
                    self.transition.start_in_only(Style::Eyelids);
                    self.just_woke = true;
                }
                if self.deep_sleep_pending {
                    // One-way: enter_deep_sleep never returns. The screen is
                    // already fully black from the out phase, so no reveal
                    // is needed (and would never play, device resets on wake).
                    self.enter_deep_sleep();
                }
                #[cfg(deep_wake)]
                if self.hibernate_pending {
                    self.hibernate_pending = false;
                    // Only returns if the save failed or the player
                    // cancelled. Fade back in from black, as after a light
                    // sleep.
                    self.enter_hibernate();
                    self.transition.start_in_only(Style::Fade);
                    self.just_woke = true;
                }
            }
            TransitionStep::Active | TransitionStep::Inactive => {}
        }
    }

    /// The hourly radio scan (Wi-Fi, or Bluetooth on boards without it),
    /// if due, after a save if one is due too. Called only from the
    /// transition midpoint of a swap that goes somewhere new
    /// (`SceneId::allows_scan_from`), so the ~1-3 s blocking scan is hidden
    /// behind a black screen. `next_scan = None` means "now".
    fn maybe_save_and_scan(&mut self) {
        // No `ctx.wifi` check anymore: the controller doesn't exist at
        // rest. `scan_now` does its own acquire/release.
        let now = Instant::now();
        let due = match self.next_scan {
            None => true,
            Some(t) => now >= t,
        };
        if !due {
            return;
        }
        // Bluetooth holds the radio while the Remote is open, and a
        // playdate needs the link (a scan would drop it for seconds, and
        // the swap into a visit is itself a scene swap). Leave the
        // schedule alone so the scan runs at the first swap after.
        // (Pets merely listening from Outside aren't in the way: the scan
        // pauses that.)
        #[cfg(feature = "ble")]
        if self.context.visit.is_some()
            || (crate::ble::status().is_active() && !crate::social_link::holds_bluetooth(&self.context))
        {
            return;
        }
        // Push the next scan out before scanning, success or not, so a
        // failing or resetting scan can't be retried on every swap, and
        // mark when it started (RTC RAM, no flash) for the next boot.
        self.next_scan = Some(now + wifi_tracker::SCAN_INTERVAL);
        if let Some(t) = time::rtc_us() {
            persist::scan_mark_set(t);
        }

        // The periodic save rides on a scan when one is due: a scan is the
        // riskiest moment, and saving first keeps the two writes from
        // landing at separate times. Its `scan_started` marker tells a
        // boot without the RTC mark (after a power-on) that a scan just
        // began. Nothing is written after the scan; results ride along
        // with the next save.
        self.context.scan_started = true;
        save::save_if_needed(&mut self.context);
        self.context.scan_started = false;

        #[cfg(feature = "wifi")]
        wifi_tracker::scan_now(&mut self.context);
        // Boards without Wi-Fi learn home from Bluetooth devices instead.
        #[cfg(all(feature = "ble", not(feature = "wifi")))]
        crate::ble_tracker::start_scan(&mut self.context);
        // The pet "smells" the airwaves. Set regardless of the result, and
        // on boards without wifi too, so the sniff always plays.
        self.context.pending_scan_sniff = true;
    }

    fn draw(&mut self) {
        self.renderer.clear();
        // Baseline; scenes that want lightning override this within their draw.
        self.renderer.set_invert(false);
        self.scene_manager
            .draw(&self.context, &mut self.renderer, self.last_dt_ms);
        self.transition.draw(&mut self.renderer);
        self.renderer.flush();
    }

    fn handle_power_action(&mut self, action: PowerAction) {
        match action {
            PowerAction::Reboot => {
                log!(Power, "software reset");
                // Persist state before the user-initiated reset so progress
                // isn't lost. The reboot itself is the explicit action; the
                // save is incidental.
                self.scene_manager.flush_suspended(&mut self.context);
                save::save(&mut self.context);
                software_reset();
            }
            PowerAction::LightSleep => {
                // Desktop has no light sleep. The basic-sleep loop
                // wouldn't yield back to the SDL pump and the simulator
                // would freeze. Swallow the action so the debug menu's
                // "Sleep" button just no-ops.
                #[cfg(feature = "desktop")]
                {
                    log!(Power, "light sleep ignored on desktop");
                }
                #[cfg(not(feature = "desktop"))]
                {
                    log!(Power, "light sleep (basic mode)");
                    // Defer to the transition path so the eyes close
                    // before the sleep loop blocks.
                    if !self.transition.is_active() && !self.sleep_pending {
                        self.sleep_pending = true;
                        self.transition.start(Style::Eyelids);
                    }
                }
            }
            PowerAction::DeepSleep => {
                // Defer to the transition path so the eyes close
                // before the (one-way) deep sleep. If a transition is
                // already active, fall through to an immediate cut.
                if !self.transition.is_active()
                    && !self.sleep_pending
                    && !self.deep_sleep_pending
                {
                    self.deep_sleep_pending = true;
                    self.transition.start(Style::Eyelids);
                } else {
                    self.enter_deep_sleep();
                }
            }
            #[cfg(deep_wake)]
            PowerAction::Hibernate => {
                // Fade out first; the save and sleep run at the midpoint.
                // Unlike the debug deep sleep there's no immediate cut, as
                // the save has to happen: if something else is fading,
                // ask again next frame.
                if self.transition.is_active()
                    || self.sleep_pending
                    || self.deep_sleep_pending
                    || self.hibernate_pending
                {
                    self.context.pending_power = Some(action);
                } else {
                    self.hibernate_pending = true;
                    self.transition.start(Style::Fade);
                }
            }
        }
    }

    /// Save, then go into deep sleep for good: the player's "power off".
    /// No game time passes while hibernating (nothing runs and there is no
    /// wall clock), and any wake button boots the device into the saved
    /// game. Ends a playdate first. Skips the save when nothing the
    /// player would miss has changed since the last one. Returns if the save failed (after telling the
    /// player) or the player pressed B during the countdown.
    #[cfg(deep_wake)]
    fn enter_hibernate(&mut self) {
        log!(Power, "hibernating");
        self.context.led.off();
        #[cfg(feature = "ble")]
        crate::social_link::suspend_for_sleep(&mut self.context);
        self.scene_manager.flush_suspended(&mut self.context);
        // With only stats and the like changed, the last save is kept as
        // is: repeated hibernating shouldn't wear the flash.
        if !save::needed_before_hibernate(&mut self.context) {
            log!(Power, "nothing new since the last save; not saving again");
        } else if !save::save(&mut self.context) {
            warn!(Power, "save failed, not hibernating");
            crate::hibernate::message(&mut self.renderer, t!("Couldn't save. Not hibernating."));
            self.cancel_hibernate();
            return;
        }
        let go = crate::hibernate::countdown(
            &mut self.renderer,
            &mut self.buttons,
            self.context.accessory_worn,
            self.context.rng,
        );
        if !go {
            log!(Power, "hibernate cancelled");
            self.cancel_hibernate();
            return;
        }
        // The next boot is a plain one, into Inside.
        persist::intent_clear();
        self.enter_deep_sleep();
    }

    /// Back to the game after hibernation was called off.
    #[cfg(deep_wake)]
    fn cancel_hibernate(&mut self) {
        #[cfg(feature = "ble")]
        crate::social_link::resume_after_sleep(&mut self.context);
        // Don't let the cancelling press act in the game too.
        self.buttons.consume_all();
    }

    /// One-way deep sleep. The device resets on wake. Only buttons on the
    /// chip's low-power pins can wake it, falling to low level; which ones
    /// those are follows from the board config (`DEEP_WAKE_BUTTONS`, from
    /// `build.rs`). With the default boards:
    ///
    /// - C6: A/B/Menu1/Menu2 (GPIO0-3). The D-pad is outside the LP-IO
    ///   domain.
    /// - C3: Up/Down/Left/Right/B (GPIO0/1/3/4/5). A, Menu1 and Menu2
    ///   can't wake it.
    /// - H2: the D-pad (GPIO10/11/12/14). A/B/Menu1/Menu2 can't wake it.
    /// - S3: every button (all on RTC GPIOs 1-13).
    ///
    /// Desktop builds have no deep-sleep equivalent; the simulator exits
    /// the process instead.
    #[cfg(not(feature = "desktop"))]
    fn enter_deep_sleep(&mut self) -> ! {
        use esp_hal::{
            gpio::{AnyPin, Event, Input, InputConfig, Pull, WakeupConfig},
            peripherals::LPWR,
            rtc_cntl::sleep::{LowPower, RtcSleepConfig},
        };

        use crate::{
            board::config::{DEEP_WAKE_BUTTONS, DEEP_WAKE_PINS},
            sleep_manager::wait_buttons_stable_released_mask,
        };

        log!(Power, "entering deep sleep");
        self.context.led.off();
        self.renderer.clear();
        self.renderer.flush();
        self.renderer.power_off();

        // Wait for the wake-capable buttons to be released and stable,
        // otherwise the level=Low wake trigger fires immediately on either
        // the still-held press or its release bounce.
        wait_buttons_stable_released_mask(
            &self.buttons,
            &DEEP_WAKE_BUTTONS,
            Duration::from_millis(500),
        );

        // Safety: deep sleep is one-way; on wake the device boots from reset
        // and the old `Input` wrappers in `Buttons` will never be used again.
        let input_config = InputConfig::default().with_pull(Pull::Up);
        let mut pins =
            DEEP_WAKE_PINS.map(|n| Input::new(unsafe { AnyPin::steal(n) }, input_config));

        // Sleep entry copies these pull-ups onto the LP-IO pads before it
        // holds them, so the level=Low trigger doesn't see a floating pin.
        let wake_config = WakeupConfig::default().with_low_power_path(true);
        for pin in &mut pins {
            pin.listen(Event::LowLevel);
            pin.apply_wakeup_config(&wake_config).unwrap();
        }

        #[allow(unused_mut)]
        let mut config = RtcSleepConfig::deep();
        // The C3's and S3's deep-sleep defaults power down RTC fast memory,
        // which would lose the adoption litter (`persist`). The C6/H2 keep
        // their LP memory powered already.
        #[cfg(any(feature = "c3", feature = "s3"))]
        config.set_rtc_fastmem_pd_en(false);

        watchdog::stop();
        LowPower::new(unsafe { LPWR::steal() }).sleep_deep(config);
    }

    #[cfg(feature = "desktop")]
    fn enter_deep_sleep(&mut self) -> ! {
        log!(Power, "deep sleep, exiting simulator");
        self.renderer.clear();
        self.renderer.flush();
        std::process::exit(0)
    }
}
