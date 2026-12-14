//! Snow on the ground: it builds up while it snows, keeps below freezing,
//! melts above it, and settles the same however the minutes arrive.
//! Mechanics only; how deep it gets and how long it lasts are tuning.

#![cfg(feature = "desktop")]

use catode32_core::{
    context::GameContext,
    led::Led,
    time_system::Weather,
    weather_system::{settle_snow, WeatherSystem},
};

#[test]
fn snow_builds_while_snowing_and_melts_only_above_freezing() {
    let half = settle_snow(0.0, Weather::Snow, -2.0, true, 180.0);
    assert!(half > 0.0 && half < 1.0);
    // A long fall tops out.
    assert_eq!(settle_snow(half, Weather::Snow, -2.0, true, 10_000.0), 1.0);
    // Below freezing it stays put, whatever the weather.
    assert_eq!(settle_snow(half, Weather::Clear, -1.0, true, 600.0), half);
    // Above it, it melts, rain faster than cloud.
    let cloudy = settle_snow(half, Weather::Cloudy, 3.0, true, 60.0);
    let rainy = settle_snow(half, Weather::Rain, 3.0, true, 60.0);
    assert!(rainy < cloudy && cloudy < half);
    // And goes in the end.
    assert_eq!(settle_snow(half, Weather::Cloudy, 3.0, true, 100_000.0), 0.0);
}

#[test]
fn catch_up_settles_like_minute_by_minute() {
    // Hours of screen-off arrive as one update; the snow must still build
    // and melt with each spell's own weather.
    let start = |ctx: &mut GameContext| {
        ctx.weather = Weather::Snow;
        ctx.weather_timer = 45.0;
        ctx.weather_step = 7;
        ctx.temperature = 1.0;
        ctx.snow_depth = 0.3;
    };
    let mut bulk = GameContext::new(Led::new());
    start(&mut bulk);
    WeatherSystem::new().update(1_000, &mut bulk);

    let mut steady = GameContext::new(Led::new());
    start(&mut steady);
    let mut sys = WeatherSystem::new();
    for _ in 0..1_000 {
        sys.update(1, &mut steady);
    }

    assert_eq!(bulk.weather_step, steady.weather_step);
    assert!(
        (bulk.snow_depth - steady.snow_depth).abs() < 0.01,
        "bulk {} vs steady {}",
        bulk.snow_depth,
        steady.snow_depth
    );
}
