//! Weather station: wear only after it has aged, damage only at the start of
//! a storm or windy spell, buying and repairing at the store, and the
//! Forecast page staying locked without a working station. Mechanics only;
//! how often it breaks is a tuning question for the balance sim, not a test.

#![cfg(feature = "desktop")]

use std::sync::{Mutex, MutexGuard};

use catode32_core::{
    context::GameContext,
    input::{set_desktop_button, Button, ButtonPin, Buttons},
    led::Led,
    scene::{SceneId, SceneManager},
    scenes::store_scene::{StoreSection, STATION_COST, STATION_REPAIR_COST},
    time_system::Weather,
    assets::nature::WIND_VANE,
    weather_station::{damage_chance, on_weather_spell, WindVane, VANE_FRAMES, WEAR_START_DAYS},
    weather_system::{init_from_seed, WeatherSystem},
};

const ALL_WEATHER: [Weather; 7] = [
    Weather::Clear,
    Weather::Cloudy,
    Weather::Overcast,
    Weather::Windy,
    Weather::Rain,
    Weather::Storm,
    Weather::Snow,
];

static BUTTONS: Mutex<()> = Mutex::new(());

/// Hold the desktop buttons for a whole test.
fn buttons() -> MutexGuard<'static, ()> {
    BUTTONS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Press and release `button` for one frame.
fn press(manager: &mut SceneManager, ctx: &mut GameContext, button: Button) -> Option<SceneId> {
    let mut b = Buttons::new([0, 1, 2, 3, 4, 5, 6, 7].map(ButtonPin::new));
    set_desktop_button(button as usize, true);
    let requested = manager.update(ctx, &mut b, 1.0 / 12.0);
    set_desktop_button(button as usize, false);
    requested
}

fn fresh() -> GameContext {
    let mut ctx = GameContext::new(Led::new());
    ctx.pet_seed = 99;
    ctx.last_main_scene = SceneId::Kitchen;
    ctx
}

#[test]
fn no_wear_before_two_years() {
    for age in [0, 1, 365, WEAR_START_DAYS - 1] {
        for w in ALL_WEATHER {
            assert_eq!(damage_chance(age, w), 0, "{w:?} at {age} days");
        }
    }
    assert!(damage_chance(WEAR_START_DAYS + 30, Weather::Storm) > 0);
    assert!(damage_chance(10 * 365, Weather::Windy) > 0);
    for w in [Weather::Clear, Weather::Cloudy, Weather::Overcast, Weather::Rain, Weather::Snow] {
        assert_eq!(damage_chance(10 * 365, w), 0, "{w:?} never damages it");
    }
}

#[test]
fn only_a_working_aged_station_is_damaged_by_a_storm() {
    let mut ctx = fresh();
    ctx.day_number = 10 * 365;

    // Not owned: nothing to damage.
    on_weather_spell(&mut ctx, Weather::Storm, 0);
    assert!(!ctx.weather_station.owned && !ctx.weather_station.damaged);

    // Brand new: a storm can't hurt it.
    ctx.weather_station.install(ctx.day_number);
    on_weather_spell(&mut ctx, Weather::Storm, 0);
    assert!(ctx.weather_station.working());

    // Old, calm weather: fine.
    ctx.weather_station.install(0);
    on_weather_spell(&mut ctx, Weather::Rain, 0);
    assert!(ctx.weather_station.working());

    // Old, storm, and the roll lands: damaged.
    on_weather_spell(&mut ctx, Weather::Storm, 0);
    assert!(ctx.weather_station.owned && ctx.weather_station.damaged);
    assert!(!ctx.weather_station.working());
}

#[test]
fn weather_damages_an_old_station_only_as_a_storm_or_wind_begins() {
    let mut ctx = fresh();
    init_from_seed(&mut ctx);
    ctx.day_number = 10 * 365;
    ctx.weather_station.install(0);
    let mut ws = WeatherSystem::new();

    // Up to ten years of weather, in steps shorter than any spell so each
    // step sees at most one change.
    for _ in 0..10 * 365 * 24 * 4 {
        let before = ctx.weather;
        ws.update(15, &mut ctx);
        if ctx.weather_station.damaged {
            assert!(matches!(ctx.weather, Weather::Storm | Weather::Windy), "broke in {:?}", ctx.weather);
            assert_ne!(before, ctx.weather, "broke as a new spell began");
            return;
        }
    }
    panic!("an old station saw ten years of weather and never broke");
}

#[test]
fn young_station_survives_any_weather() {
    let mut ctx = fresh();
    init_from_seed(&mut ctx);
    ctx.day_number = WEAR_START_DAYS - 1;
    ctx.weather_station.install(0);
    let mut ws = WeatherSystem::new();
    for _ in 0..365 * 24 {
        ws.update(60, &mut ctx);
    }
    assert!(ctx.weather_station.working());
}

#[test]
fn buy_then_repair_at_the_store() {
    let _buttons = buttons();
    let mut ctx = fresh();
    ctx.coins = 200;
    ctx.day_number = 10;
    ctx.store_section = Some(StoreSection::Weather);
    let mut manager = SceneManager::new(&mut ctx, SceneId::Store);

    // Station row is highlighted: pick, confirm, dismiss.
    press(&mut manager, &mut ctx, Button::A);
    press(&mut manager, &mut ctx, Button::A);
    press(&mut manager, &mut ctx, Button::A);
    assert!(ctx.weather_station.working());
    assert_eq!(ctx.weather_station.installed_day, 10);
    assert_eq!(ctx.coins, 200 - STATION_COST as i32);

    // Working: "Already owned!" and no charge.
    press(&mut manager, &mut ctx, Button::A);
    press(&mut manager, &mut ctx, Button::A);
    press(&mut manager, &mut ctx, Button::A);
    press(&mut manager, &mut ctx, Button::A);
    assert_eq!(ctx.coins, 200 - STATION_COST as i32);

    // Damaged: the same row repairs it at the repair price, and the wear
    // clock restarts.
    ctx.weather_station.damaged = true;
    ctx.day_number = 2000;
    let coins = ctx.coins;
    // A dangling popup from the last round would eat one press.
    manager.swap_to(&mut ctx, SceneId::Kitchen);
    ctx.store_section = Some(StoreSection::Weather);
    manager.swap_to(&mut ctx, SceneId::Store);
    press(&mut manager, &mut ctx, Button::A);
    press(&mut manager, &mut ctx, Button::A);
    assert!(ctx.weather_station.working());
    assert_eq!(ctx.weather_station.installed_day, 2000);
    assert_eq!(ctx.coins, coins - STATION_REPAIR_COST as i32);
}

#[test]
fn cant_afford_the_station() {
    let _buttons = buttons();
    let mut ctx = fresh();
    ctx.coins = STATION_COST as i32 - 1;
    ctx.store_section = Some(StoreSection::Weather);
    let mut manager = SceneManager::new(&mut ctx, SceneId::Store);
    press(&mut manager, &mut ctx, Button::A);
    press(&mut manager, &mut ctx, Button::A);
    assert!(!ctx.weather_station.owned);
    assert_eq!(ctx.coins, STATION_COST as i32 - 1);
}

#[test]
fn locked_forecast_links_to_the_station_in_the_store() {
    let _buttons = buttons();
    let mut ctx = fresh();
    let mut manager = SceneManager::new(&mut ctx, SceneId::Forecast);

    assert_eq!(press(&mut manager, &mut ctx, Button::A), Some(SceneId::Store));
    assert_eq!(ctx.store_section, Some(StoreSection::Weather));

    // Back steps out: Weather -> Garden -> store top -> leave.
    manager.swap_to(&mut ctx, SceneId::Store);
    assert_eq!(press(&mut manager, &mut ctx, Button::B), None, "back to Garden");
    assert_eq!(press(&mut manager, &mut ctx, Button::B), None, "back to the store's top");
    assert_eq!(press(&mut manager, &mut ctx, Button::B), Some(SceneId::Kitchen));
}

#[test]
fn locked_forecast_back_leaves() {
    let _buttons = buttons();
    let mut ctx = fresh();
    ctx.weather_station.install(0);
    ctx.weather_station.damaged = true;
    let mut manager = SceneManager::new(&mut ctx, SceneId::Forecast);
    assert_eq!(press(&mut manager, &mut ctx, Button::B), Some(SceneId::Kitchen));
    assert_eq!(ctx.store_section, None);
}

#[test]
fn working_station_shows_the_full_forecast() {
    let _buttons = buttons();
    let mut ctx = fresh();
    ctx.weather_station.install(0);
    let mut manager = SceneManager::new(&mut ctx, SceneId::Forecast);
    // On the full forecast, A leaves rather than going to the store.
    assert_eq!(press(&mut manager, &mut ctx, Button::A), Some(SceneId::Kitchen));
    assert_eq!(ctx.store_section, None);
}

/// Frames the vane visits over ten minutes of `weather`, from at rest.
fn vane_frames_seen(weather: Weather) -> [bool; VANE_FRAMES] {
    let mut vane = WindVane::default();
    let mut rng = 12345;
    let mut seen = [false; VANE_FRAMES];
    for _ in 0..10 * 60 * 12 {
        vane.update(weather, 1.0 / 12.0, &mut rng);
        seen[vane.frame()] = true;
    }
    seen
}

#[test]
fn vane_sprite_has_every_heading() {
    assert_eq!(WIND_VANE.frames.len(), VANE_FRAMES);
}

#[test]
fn calm_weather_only_wiggles_the_vane() {
    for w in [Weather::Clear, Weather::Cloudy, Weather::Overcast, Weather::Rain, Weather::Snow] {
        let seen = vane_frames_seen(w);
        assert!(seen[0] && seen[1], "{w:?} wiggles: {seen:?}");
        assert!(!seen[3..].iter().any(|&s| s), "{w:?} stays near the cloud direction: {seen:?}");
    }
}

#[test]
fn wind_and_storms_swing_the_vane_all_the_way_round() {
    for w in [Weather::Windy, Weather::Storm] {
        assert!(vane_frames_seen(w).iter().all(|&s| s), "{w:?}");
    }
}
