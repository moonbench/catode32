//! Headless pet simulator. Steps the same code the device runs while its
//! screen is off (`TimeSystem::advance` plus a scene update, in 500 ms
//! steps), and the normal scene update while the player is "at the device".

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use catode32_core::{
    behavior::{AffectionVariant, BehaviorId, PlayVariant, TrainingKind},
    context::{FoodItem, GameContext, InputSnapshot, StatId, ToyVariant},
    input::{ButtonPin, Buttons},
    led::Led,
    plant_system,
    reward::Reward,
    scene::{SceneId, SceneManager},
    scenes::vet_scene::{service_care_kind, service_reward, ServiceKind},
    sim_hooks,
    time_system::{TimeSystem, Weather},
    ui::location_menu::LocationAction,
};

/// Every stat the harness tracks, in report order.
pub const STATS: [StatId; 17] = [
    StatId::Fullness,
    StatId::Energy,
    StatId::Comfort,
    StatId::Playfulness,
    StatId::Focus,
    StatId::Fulfillment,
    StatId::Cleanliness,
    StatId::Intelligence,
    StatId::Maturity,
    StatId::Affection,
    StatId::Fitness,
    StatId::Serenity,
    StatId::Courage,
    StatId::Loyalty,
    StatId::Manners,
    StatId::Curiosity,
    StatId::Sociability,
];

pub fn stat_index(stat: StatId) -> usize {
    STATS.iter().position(|&s| s == stat).unwrap()
}

pub fn stat_value(ctx: &GameContext, stat: StatId) -> f32 {
    match stat {
        StatId::Fullness => ctx.fullness,
        StatId::Energy => ctx.energy,
        StatId::Comfort => ctx.comfort,
        StatId::Playfulness => ctx.playfulness,
        StatId::Focus => ctx.focus,
        StatId::Fulfillment => ctx.fulfillment,
        StatId::Cleanliness => ctx.cleanliness,
        StatId::Intelligence => ctx.intelligence,
        StatId::Maturity => ctx.maturity,
        StatId::Affection => ctx.affection,
        StatId::Fitness => ctx.fitness,
        StatId::Serenity => ctx.serenity,
        StatId::Courage => ctx.courage,
        StatId::Loyalty => ctx.loyalty,
        StatId::Manners => ctx.manners,
        StatId::Curiosity => ctx.curiosity,
        StatId::Sociability => ctx.sociability,
    }
}

/// Device sim step while unattended (`SLEEP_STEP_MS`).
const IDLE_DT: f32 = 0.5;
/// Frame time while the player is interacting (~12 FPS on the device).
const FRAME_DT: f32 = 1.0 / 12.0;
/// The device stays awake this long after the last button press.
const AWAKE_AFTER_VISIT: f64 = 300.0;
/// Seconds between samples: 15 real minutes = 1 game hour.
pub const SAMPLE_EVERY: f64 = 900.0;
/// Longest a single interaction is allowed to run before the player gives up.
const INTERACTION_TIMEOUT: f64 = 600.0;
/// Share of training rounds the simulated player wins. Training gains
/// follow the score, so this stands in for an average player.
const TRAINING_SKILL: f32 = 0.7;
/// Real-time clock the simulation starts at (hours after midnight).
pub const START_REAL_HOUR: f64 = 7.0;

/// One state snapshot.
#[derive(Clone)]
pub struct Sample {
    /// Real hours since the simulation started.
    pub t: f64,
    pub stats: [f32; 17],
    pub health: f32,
    pub sickness: f32,
    pub game_hour: u8,
    pub weather: Weather,
    pub scene: SceneId,
    pub behavior: &'static str,
}

/// How well a need is met: 0 unmet, 1 in between, 2 met.
pub fn band(v: f32, unmet_below: f32, met_from: f32) -> u8 {
    if v < unmet_below {
        0
    } else if v < met_from {
        1
    } else {
        2
    }
}

/// What the pet was doing, where, and how its needs stood. Time is summed
/// per key, to see whether its behavior shows its needs.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TellKey {
    pub behavior: &'static str,
    /// `SceneId::to_u8` of the room.
    pub room: u8,
    /// Bands for fullness, energy, cleanliness.
    pub needs: [u8; 3],
}

/// Something the player did, for the action markers on the charts.
#[derive(Clone)]
pub struct ActionMark {
    pub t: f64,
    pub label: String,
    pub category: &'static str,
}

/// Stat movement summed per real day, per source, per stat.
#[derive(Default, Clone)]
pub struct Attribution {
    /// (day, source) -> per-stat (gain, loss) totals.
    pub by_day: HashMap<(usize, &'static str), [(f64, f64); 17]>,
    /// The same for what went into the slow stats' care memory (the stats
    /// themselves then drift, labeled "care_memory" above).
    pub credit_by_day: HashMap<(usize, &'static str), [(f64, f64); 17]>,
}

impl Attribution {
    fn record(&mut self, day: usize, source: &'static str, stat: StatId, delta: f32) {
        Self::add(&mut self.by_day, day, source, stat, delta);
    }

    fn record_credit(&mut self, day: usize, source: &'static str, stat: StatId, delta: f32) {
        Self::add(&mut self.credit_by_day, day, source, stat, delta);
    }

    fn add(
        map: &mut HashMap<(usize, &'static str), [(f64, f64); 17]>,
        day: usize,
        source: &'static str,
        stat: StatId,
        delta: f32,
    ) {
        let e = map.entry((day, source)).or_insert([(0.0, 0.0); 17]);
        let i = stat_index(stat);
        if delta >= 0.0 {
            e[i].0 += delta as f64;
        } else {
            e[i].1 += delta as f64;
        }
    }
}

/// What the player can do. Room actions go through the same
/// `LocationScene::apply_menu_action` the menu uses.
#[derive(Clone, Copy, Debug)]
pub enum Action {
    Feed(FoodItem),
    Affection(AffectionVariant),
    Groom,
    Play(PlayVariant),
    Train(TrainingKind),
    Medicine,
    WaterPlants,
    CleanLitterbox,
    Minigame(crate::minigames::Minigame, crate::minigames::Perf),
    VetGroom,
    VetTrain,
}

impl Action {
    pub fn category(self) -> &'static str {
        match self {
            Action::Feed(f) if f.is_snack() => "snack",
            Action::Feed(_) => "feed",
            Action::Affection(_) => "affection",
            Action::Groom | Action::VetGroom => "groom",
            Action::Play(_) => "play",
            Action::Train(_) | Action::VetTrain => "train",
            Action::Medicine => "medicine",
            Action::WaterPlants => "plants",
            Action::CleanLitterbox => "litterbox",
            Action::Minigame(..) => "minigame",
        }
    }

    /// Attribution label for stat changes this action causes.
    pub fn source(self) -> &'static str {
        match self {
            Action::Feed(f) if f.is_snack() => "player:snack",
            Action::Feed(_) => "player:feed",
            Action::Affection(_) => "player:affection",
            Action::Groom => "player:groom",
            Action::Play(_) => "player:play",
            Action::Train(_) => "player:train",
            Action::Medicine => "player:medicine",
            Action::WaterPlants => "player:plants",
            Action::CleanLitterbox => "player:litterbox",
            Action::Minigame(g, _) => g.source(),
            Action::VetGroom => "vet:groom",
            Action::VetTrain => "vet:train",
        }
    }

    pub fn label(self) -> String {
        match self {
            Action::Feed(f) => format!("feed {:?}", f),
            Action::Affection(v) => format!("{:?}", v).to_lowercase(),
            Action::Groom => "groom".into(),
            Action::Play(v) => format!("play {:?}", v).to_lowercase(),
            Action::Train(k) => format!("train {:?}", k).to_lowercase(),
            Action::Medicine => "medicine".into(),
            Action::WaterPlants => "water plants".into(),
            Action::CleanLitterbox => "clean litterbox".into(),
            Action::Minigame(g, p) => format!("{} ({:?})", g.name(), p).to_lowercase(),
            Action::VetGroom => "spa groom".into(),
            Action::VetTrain => "pro training".into(),
        }
    }
}

/// How the scenario sets the world up.
#[derive(Clone, Copy, Debug)]
pub enum Plants {
    /// The game's starter plants, left to their fate unless watered.
    Starter,
    /// No plants anywhere.
    None,
}

#[derive(Clone)]
pub struct WorldSetup {
    pub seed: u64,
    pub plants: Plants,
    /// Pin the weather (applies everywhere, so outdoor rooms get it).
    pub forced_weather: Option<Weather>,
    pub season_offset: u16,
    /// Starting stats; `None` keeps the defaults a new adoption gets.
    pub start_stats: Option<[f32; 17]>,
    pub start_sickness: f32,
}

impl WorldSetup {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            plants: Plants::Starter,
            forced_weather: None,
            season_offset: 0,
            start_stats: None,
            start_sickness: 0.0,
        }
    }
}

pub struct Sim {
    pub ctx: GameContext,
    scenes: SceneManager,
    time: TimeSystem,
    buttons: Buttons,
    forced_weather: Option<Weather>,
    /// Real seconds since start.
    pub now: f64,
    awake_until: f64,
    next_sample: f64,
    pub samples: Vec<Sample>,
    pub actions: Vec<ActionMark>,
    attribution: Rc<RefCell<Attribution>>,
    /// Real seconds spent per (day, behavior name).
    pub behavior_time: HashMap<(usize, &'static str), f64>,
    pub last_meal_at: Option<f64>,
    /// Room actions whose behavior never started.
    pub failed_actions: u32,
    /// Real seconds per (behavior, room, need bands).
    pub tells: HashMap<TellKey, f64>,
    tell_key: Option<TellKey>,
    tell_acc: f64,
    /// Inner-life events (`spirit`): visits, greetings by kind, waits, and
    /// starts of the behaviours it leans on.
    pub spirit_events: HashMap<&'static str, u32>,
    /// Real seconds per strongest feeling (`spirit::mood::feeling`), and
    /// the time integral of the slow mood (key "mood").
    pub mood_secs: HashMap<&'static str, f64>,
    /// Real seconds per home room (`last_main_scene`).
    pub room_secs: HashMap<&'static str, f64>,
    was_waiting: bool,
    last_behavior: &'static str,
    last_room: SceneId,
}

/// Behaviours whose starts are counted in `spirit_events`.
const COUNTED_STARTS: &[&str] = &["startled", "investigating", "sniffing", "sulking", "stretching", "zoomies", "hiding"];

/// Home rooms, for `room_secs`.
pub const ROOMS: &[(SceneId, &str)] = &[
    (SceneId::Inside, "inside"),
    (SceneId::Bedroom, "bedroom"),
    (SceneId::Kitchen, "kitchen"),
    (SceneId::Outside, "outside"),
    (SceneId::Treehouse, "treehouse"),
    (SceneId::Garage, "garage"),
    (SceneId::Bathroom, "bathroom"),
    (SceneId::Study, "study"),
];

fn new_buttons() -> Buttons {
    Buttons::new([
        ButtonPin::new(0),
        ButtonPin::new(1),
        ButtonPin::new(2),
        ButtonPin::new(3),
        ButtonPin::new(4),
        ButtonPin::new(5),
        ButtonPin::new(6),
        ButtonPin::new(7),
    ])
}

impl Sim {
    pub fn new(setup: &WorldSetup) -> Self {
        sim_hooks::set_log_quiet(true);
        // The cat's real problem solving would only burn laptop time here.
        sim_hooks::set_mind_stub(true);
        let mut ctx = GameContext::new(Led::new());
        ctx.season_offset = setup.season_offset;
        ctx.reseed(setup.seed);
        ctx.rng = (setup.seed as u32) ^ ((setup.seed >> 32) as u32) | 1;
        ctx.first_impressions = false;
        match setup.plants {
            Plants::Starter => ctx.reset_plants_to_starter(),
            Plants::None => ctx.plants.clear(),
        }
        if let Some(stats) = setup.start_stats {
            for (i, &s) in STATS.iter().enumerate() {
                set_stat(&mut ctx, s, stats[i]);
            }
        }
        ctx.sickness = setup.start_sickness;
        ctx.recompute_health();
        if let Some(w) = setup.forced_weather {
            ctx.weather = w;
        }
        let scenes = SceneManager::new(&mut ctx, SceneId::Inside);

        let attribution = Rc::new(RefCell::new(Attribution::default()));
        let mut sim = Self {
            ctx,
            scenes,
            time: TimeSystem::new(),
            buttons: new_buttons(),
            forced_weather: setup.forced_weather,
            now: 0.0,
            awake_until: 0.0,
            next_sample: 0.0,
            samples: Vec::new(),
            actions: Vec::new(),
            attribution: attribution.clone(),
            behavior_time: HashMap::new(),
            last_meal_at: None,
            failed_actions: 0,
            tells: HashMap::new(),
            tell_key: None,
            tell_acc: 0.0,
            spirit_events: HashMap::new(),
            mood_secs: HashMap::new(),
            room_secs: HashMap::new(),
            was_waiting: false,
            last_behavior: "none",
            last_room: SceneId::Inside,
        };
        sim.install_observer();
        sim.sample();
        sim
    }

    fn install_observer(&self) {
        let attr = self.attribution.clone();
        let day_of = self.day_handle();
        sim_hooks::set_stat_observer(Some(Box::new(move |stat, delta, source| {
            attr.borrow_mut().record(day_of.get(), source, stat, delta);
        })));
        let attr = self.attribution.clone();
        let day_of = self.day_handle();
        sim_hooks::set_care_observer(Some(Box::new(move |stat, amount, source| {
            attr.borrow_mut().record_credit(day_of.get(), source, stat, amount);
        })));
    }

    // The observer needs the current day; share it through a Cell the
    // step loop keeps current.
    fn day_handle(&self) -> Rc<std::cell::Cell<usize>> {
        DAY.with(|d| d.clone())
    }

    pub fn attribution(&self) -> Attribution {
        self.attribution.borrow().clone()
    }

    pub fn day(&self) -> usize {
        (self.now / 86400.0) as usize
    }

    pub fn hours(&self) -> f64 {
        self.now / 3600.0
    }

    fn step(&mut self, dt: f32) {
        self.time.advance(&mut self.ctx, dt);
        if let Some(w) = self.forced_weather {
            self.ctx.weather = w;
            self.ctx.weather_timer = 1.0e6;
        }
        if self.now < self.awake_until {
            // Screen on: scene changes the pet asks for go through.
            if let Some(next) = self.scenes.update(&mut self.ctx, &mut self.buttons, dt) {
                if next != SceneId::Menu {
                    self.scenes.swap_to(&mut self.ctx, next);
                }
            }
        } else {
            // Screen off: `sleep_update` applies the pet's own room moves
            // and drops any other scene change, as on the device.
            self.scenes.sleep_update(&mut self.ctx, &mut self.buttons, dt);
        }
        let name = self.ctx.current_behavior_name.unwrap_or("none");
        *self.behavior_time.entry((self.day(), name)).or_insert(0.0) += dt as f64;
        if name != self.last_behavior {
            self.last_behavior = name;
            if let Some(&n) = COUNTED_STARTS.iter().find(|&&n| n == name) {
                self.count(n);
            }
        }
        let feeling = catode32_core::spirit::mood::feeling(&self.ctx);
        *self.mood_secs.entry(feeling).or_insert(0.0) += dt as f64;
        *self.mood_secs.entry("mood").or_insert(0.0) += self.ctx.spirit.mood.mood as f64 * dt as f64;
        let waiting = self.ctx.spirit.waiting;
        if waiting && !self.was_waiting {
            self.count("wait");
        }
        self.was_waiting = waiting;
        let room = self.ctx.last_main_scene;
        if room != self.last_room {
            self.last_room = room;
            self.count("room move");
        }
        if let Some(r) = ROOMS.iter().find(|r| r.0 == room) {
            *self.room_secs.entry(r.1).or_insert(0.0) += dt as f64;
        }
        // Are its bed and the furniture used (favourite spots mustn't
        // keep them empty)?
        if self.ctx.in_cat_bed {
            *self.room_secs.entry("cat bed").or_insert(0.0) += dt as f64;
        }
        if self.ctx.perch.is_some() {
            *self.room_secs.entry("furniture").or_insert(0.0) += dt as f64;
        }
        self.track_tells(name, dt as f64);
        self.now += dt as f64;
        let day = self.day();
        DAY.with(|d| d.set(day));
        if self.now >= self.next_sample {
            self.sample();
        }
    }

    fn count(&mut self, event: &'static str) {
        *self.spirit_events.entry(event).or_insert(0) += 1;
    }

    fn track_tells(&mut self, behavior: &'static str, dt: f64) {
        use crate::expectations as e;
        let key = TellKey {
            behavior,
            room: self.scenes.current_id().to_u8(),
            needs: [
                band(self.ctx.fullness, e::HUNGRY, e::FED),
                band(self.ctx.energy, e::TIRED, e::RESTED),
                band(self.ctx.cleanliness, e::DIRTY, e::CLEAN),
            ],
        };
        if self.tell_key != Some(key) {
            self.flush_tells();
            self.tell_key = Some(key);
        }
        self.tell_acc += dt;
    }

    fn flush_tells(&mut self) {
        if let Some(k) = self.tell_key {
            *self.tells.entry(k).or_insert(0.0) += self.tell_acc;
        }
        self.tell_acc = 0.0;
    }

    /// Fold any time still being counted into `tells`.
    pub fn finish(&mut self) {
        self.flush_tells();
        self.tell_key = None;
    }

    fn sample(&mut self) {
        let mut stats = [0.0; 17];
        for (i, &s) in STATS.iter().enumerate() {
            stats[i] = stat_value(&self.ctx, s);
        }
        self.samples.push(Sample {
            t: self.hours(),
            stats,
            health: self.ctx.health,
            sickness: self.ctx.sickness,
            game_hour: self.ctx.time_hours,
            weather: self.ctx.weather,
            scene: self.scenes.current_id(),
            behavior: self.ctx.current_behavior_name.unwrap_or("none"),
        });
        self.next_sample += SAMPLE_EVERY;
    }

    /// Let the pet run on its own until real time `until` (seconds).
    pub fn run_until(&mut self, until: f64) {
        while self.now < until {
            let dt = if self.now < self.awake_until { FRAME_DT } else { IDLE_DT };
            self.step(dt);
        }
    }

    pub fn run_for_hours(&mut self, hours: f64) {
        self.run_until(self.now + hours * 3600.0);
    }

    /// The player picks up the device: it wakes, the pet greets them.
    pub fn wake(&mut self) {
        if self.now >= self.awake_until {
            self.ctx.pending_wake_greeting = true;
            self.scenes.mark_behavior_almost_done(&mut self.ctx);
        }
        // A press, as on the device: the cat notices its person (and a
        // return after a while away).
        let sp = &self.ctx.spirit;
        let away = sp.clock.secs().saturating_sub(sp.visits.last_seen);
        let is_visit = sp.visits.last_seen != 0 && away >= catode32_core::spirit::visits::VISIT_GAP_SECS;
        let found_waiting = sp.waiting;
        catode32_core::spirit::visits::on_player_active(&mut self.ctx);
        if is_visit {
            self.count("visit");
            if found_waiting {
                self.count("found waiting");
            }
            if let Some(g) = self.ctx.spirit.greeting {
                self.count(match g.label() {
                    "plain" => "greet plain",
                    "expected" => "greet expected",
                    "early" => "greet early",
                    "reunion" => "greet reunion",
                    "sulk" => "greet sulk",
                    _ => "greet startle",
                });
            }
        }
        self.awake_until = self.now + AWAKE_AFTER_VISIT;
    }

    fn mark(&mut self, action: Action) {
        self.actions.push(ActionMark {
            t: self.hours(),
            label: action.label(),
            category: action.category(),
        });
    }

    /// Get back to a room if the pet is somewhere else (after a minigame).
    fn ensure_room(&mut self) {
        if self.scenes.location_mut().is_none() {
            let room = self.ctx.last_main_scene;
            self.scenes.swap_to(&mut self.ctx, room);
        }
    }

    /// Do one player action and play it out to the end.
    pub fn act(&mut self, action: Action) {
        self.wake();
        self.ensure_room();
        self.mark(action);
        match action {
            Action::Feed(item) => {
                self.ctx.food_stock[item as usize] = self.ctx.food_stock[item as usize].max(1);
                self.room_action(LocationAction::Eat(item), BehaviorId::Eating, action.source(), None);
                if !item.is_snack() {
                    self.last_meal_at = Some(self.now);
                }
            }
            Action::Affection(v) => {
                self.room_action(LocationAction::Affection(v), BehaviorId::Affection, action.source(), None)
            }
            Action::Groom => {
                self.room_action(LocationAction::Groom, BehaviorId::BeingGroomed, action.source(), None)
            }
            Action::Train(k) => {
                sim_hooks::set_training_skill(Some(TRAINING_SKILL));
                self.room_action(LocationAction::Train(k), BehaviorId::Training, action.source(), None);
                sim_hooks::set_training_skill(None);
            }
            Action::Play(v) => {
                if let Some(tv) = v.to_toy_variant() {
                    self.ensure_toy(tv);
                }
                self.room_action(LocationAction::Play(v), BehaviorId::Playing, action.source(), Some(()))
            }
            Action::Medicine => {
                self.ctx.medicine = self.ctx.medicine.max(1);
                if let Some(room) = self.scenes.location_mut() {
                    room.apply_menu_action(&mut self.ctx, LocationAction::Medicine);
                }
            }
            Action::CleanLitterbox => self.ctx.litterbox.empty(),
            Action::WaterPlants => {
                for p in self.ctx.plants.iter_mut() {
                    plant_system::water_plant(p);
                }
            }
            Action::Minigame(game, perf) => {
                let (reward, minutes) = game.session(perf);
                self.away_session(game.source(), reward, minutes);
            }
            Action::VetGroom => self.vet_session("vet:groom", ServiceKind::Groom, 3.0),
            Action::VetTrain => self.vet_session("vet:train", ServiceKind::Train, 3.0),
        }
        self.wake();
    }

    fn ensure_toy(&mut self, tv: ToyVariant) {
        if self.ctx.find_toy(tv).is_none() {
            self.ctx.add_toy(tv);
        } else {
            self.ctx.refresh_toy(tv);
        }
    }

    /// Run a room menu action, stepping at frame rate until the behavior it
    /// started is over. With `steer`, wiggle the toy like a player would.
    fn room_action(
        &mut self,
        action: LocationAction,
        id: BehaviorId,
        source: &'static str,
        steer: Option<()>,
    ) {
        let Some(room) = self.scenes.location_mut() else {
            return;
        };
        // Whatever the interrupted behavior earns is still the pet's own.
        room.apply_menu_action(&mut self.ctx, action);
        sim_hooks::set_source(Some(source));
        let start = self.now;
        let mut started = false;
        loop {
            let current = self
                .scenes
                .location_mut()
                .map(|r| r.current_behavior_id())
                .unwrap_or(BehaviorId::Idle);
            let elapsed = self.now - start;
            if current == id {
                started = true;
            } else if started {
                break;
            } else if !matches!(current, BehaviorId::Climbing | BehaviorId::GoTo) || elapsed > 60.0 {
                // A hop off the furniture comes first; anything else means
                // the action didn't take.
                break;
            }
            if started && steer.is_some() {
                // Sweep the toy back and forth every couple of seconds.
                let phase = (elapsed / 2.5) as u64 % 2 == 0;
                let give_up = elapsed > INTERACTION_TIMEOUT;
                sim_hooks::set_input_override(Some(InputSnapshot {
                    left: phase,
                    right: !phase,
                    b_just_pressed: give_up,
                    ..Default::default()
                }));
            }
            self.awake_until = self.now + AWAKE_AFTER_VISIT;
            self.step(FRAME_DT);
            if elapsed > INTERACTION_TIMEOUT + 5.0 {
                break;
            }
        }
        sim_hooks::set_source(None);
        if !started {
            self.failed_actions += 1;
        }
        sim_hooks::set_input_override(None);
    }

    /// The player takes the pet out of the room (minigame, store): the room
    /// behavior is cut short, time passes with the pet "busy", then the
    /// reward lands and the pet is back in its room.
    /// Time away from the pet's room (the Stats viewer has no pet in it;
    /// only the world advances).
    fn step_away(&mut self, minutes: f64) {
        self.scenes.swap_to(&mut self.ctx, SceneId::Stats);
        let end = self.now + minutes * 60.0;
        while self.now < end {
            self.awake_until = self.now + AWAKE_AFTER_VISIT;
            self.step(IDLE_DT);
        }
    }

    fn come_back(&mut self) {
        let room = self.ctx.last_main_scene;
        self.scenes.swap_to(&mut self.ctx, room);
    }

    fn away_session(&mut self, source: &'static str, reward: Reward, minutes: f64) {
        self.step_away(minutes);
        sim_hooks::set_source(Some(source));
        reward.apply(&mut self.ctx);
        sim_hooks::set_source(None);
        self.come_back();
    }

    /// A paid vet service. Its reward depends on the pet at the end of the
    /// visit (a groom cleans less soon after the last one).
    fn vet_session(&mut self, source: &'static str, kind: ServiceKind, minutes: f64) {
        self.step_away(minutes);
        sim_hooks::set_source(Some(source));
        service_reward(kind, &self.ctx).apply_as(&mut self.ctx, service_care_kind(kind));
        sim_hooks::set_source(None);
        self.come_back();
    }

    pub fn current_stats(&self) -> [f32; 17] {
        let mut out = [0.0; 17];
        for (i, &s) in STATS.iter().enumerate() {
            out[i] = stat_value(&self.ctx, s);
        }
        out
    }
}

impl Drop for Sim {
    fn drop(&mut self) {
        sim_hooks::set_stat_observer(None);
        sim_hooks::set_care_observer(None);
        sim_hooks::set_input_override(None);
        sim_hooks::set_training_skill(None);
        sim_hooks::set_mind_stub(false);
        sim_hooks::set_source(None);
    }
}

thread_local! {
    static DAY: Rc<std::cell::Cell<usize>> = Rc::new(std::cell::Cell::new(0));
}

fn set_stat(ctx: &mut GameContext, stat: StatId, v: f32) {
    let slot = match stat {
        StatId::Fullness => &mut ctx.fullness,
        StatId::Energy => &mut ctx.energy,
        StatId::Comfort => &mut ctx.comfort,
        StatId::Playfulness => &mut ctx.playfulness,
        StatId::Focus => &mut ctx.focus,
        StatId::Fulfillment => &mut ctx.fulfillment,
        StatId::Cleanliness => &mut ctx.cleanliness,
        StatId::Intelligence => &mut ctx.intelligence,
        StatId::Maturity => &mut ctx.maturity,
        StatId::Affection => &mut ctx.affection,
        StatId::Fitness => &mut ctx.fitness,
        StatId::Serenity => &mut ctx.serenity,
        StatId::Courage => &mut ctx.courage,
        StatId::Loyalty => &mut ctx.loyalty,
        StatId::Manners => &mut ctx.manners,
        StatId::Curiosity => &mut ctx.curiosity,
        StatId::Sociability => &mut ctx.sociability,
    };
    *slot = v;
}
