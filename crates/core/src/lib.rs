#![cfg_attr(not(feature = "desktop"), no_std)]

// The firmware's global allocator (esp-alloc) exists for the wifi stack.
// Core only allocates briefly at boot, to migrate a legacy save.
extern crate alloc;

// Cfg-aware `println!`. Firmware routes to `esp_println` (USB serial-jtag /
// UART per the `auto` backend); desktop uses the std macro. Only [`log`] should
// use it: everything else logs through `log!`, `warn!` and `detail!`.
#[cfg(not(feature = "desktop"))]
#[macro_export]
macro_rules! println {
    ($($arg:tt)*) => { ::esp_println::println!($($arg)*) };
}

#[cfg(feature = "desktop")]
#[macro_export]
macro_rules! println {
    ($($arg:tt)*) => {
        if !$crate::sim_hooks::log_quiet() {
            ::std::println!($($arg)*)
        }
    };
}

#[cfg(all(feature = "wifi", feature = "desktop"))]
compile_error!("The desktop build has no Wi-Fi radio; don't enable `wifi` with `desktop`.");
#[cfg(all(feature = "ble", feature = "desktop"))]
compile_error!("The desktop build has no Bluetooth radio; don't enable `ble` with `desktop`.");

// First, so its macros are in scope in every module after it.
#[macro_use]
pub mod log;
pub mod platform;

mod macros;

/// Compile-time translation lookup; see `catode32_i18n_macros::t`.
pub use catode32_i18n_macros::t;

pub mod assets;
pub mod i18n;
pub mod battery;
pub mod behavior;
pub mod behaviors;
pub mod ble;
pub mod board;
#[cfg(all(feature = "ble", not(feature = "wifi")))]
pub mod ble_tracker;
pub mod calc;
pub mod care_memory;
pub mod character;
pub mod checkup;
pub mod clock;
pub mod cold;
pub mod context;
pub mod entities;
pub mod environment;

pub mod fireworks;
pub mod game;
pub mod gardening_ui;
#[cfg(deep_wake)]
pub mod hibernate;
pub mod holiday_decor;
pub mod holidays;
pub mod hwtest;
pub mod input;
pub mod led;
pub mod litterbox;
pub mod littermates;
pub mod location_scene;
pub mod needs;
pub mod pet_names;
pub mod pet_seed;
pub mod plant_renderer;
pub mod places;
pub mod planets;
pub mod plant_system;
#[cfg(feature = "wifi")]
pub mod radio;
pub mod room_sync;
pub mod rand;
pub mod reward;
pub mod ring;
pub mod render;
#[cfg(not(feature = "desktop"))]
pub mod oled;
pub mod save;
pub mod save_marks;
pub mod save_v1;
pub mod scene;
pub mod scenes;
pub mod sky;
#[cfg(feature = "ble")]
pub mod social_link;
pub mod social_msg;
#[cfg(feature = "desktop")]
pub mod sim_hooks;
pub mod sleep_manager;
pub mod spirit;
pub mod storage;
pub mod temp_history;
pub mod temperature_system;
pub mod together;
pub mod time_system;
pub mod transition;
pub mod ui;
pub mod units;
pub mod weather_station;
pub mod weather_system;
pub mod wetness;
pub mod wind;
pub mod versus;
pub mod visit_world;
pub mod wifi_tracker;
