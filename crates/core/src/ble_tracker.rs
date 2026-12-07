//! Bluetooth home detection, for boards without Wi-Fi (the ESP32-H2).
//!
//! Where Wi-Fi boards learn home from access points, these learn it from
//! the Bluetooth devices around that keep their address (TVs, speakers,
//! smart plugs): the same counting as [`crate::wifi_tracker`] (see
//! [`crate::places`]), kept in `ble_familiar` / `ble_recent`.
//!
//! The hourly scan starts a short survey on the Bluetooth thread; it runs
//! in the background, and [`poll`] folds the result in when it's ready.

use crate::{
    ble::{self, survey, Status},
    context::GameContext,
    places, social_link,
};

/// Start the hourly survey. Pet-to-pet listening steps aside for it and
/// comes back after. Skipped while the Remote has the radio.
pub fn start_scan(ctx: &mut GameContext) {
    social_link::pause_for_radio(ctx);
    if ble::status() != Status::Off {
        println!("[BLE] radio busy; skipping this survey");
        return;
    }
    ble::start_survey(social_link::own_addr());
}

/// Fold in a finished survey. Call once per frame.
pub fn poll(ctx: &mut GameContext) {
    let Some(devices) = survey::take_result() else {
        return;
    };
    ctx.in_familiar_location = places::learn_ble(&mut ctx.ble_familiar, &mut ctx.ble_recent, &devices);
    println!(
        "[BLE] Survey done: {} devices. familiar={} ({} known)",
        devices.len(),
        ctx.in_familiar_location,
        ctx.ble_familiar.len(),
    );
}
