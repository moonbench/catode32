#![no_std]
#![no_main]

mod panic;

use catode32_core::{
    board, espnow_manager::EspNowManager, game::Game, platform::watchdog, render::Renderer,
    storage,
};
use esp_hal::{clock::CpuClock, main, timer::timg::TimerGroup};
use esp_println::println;
use static_cell::StaticCell;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    // Heap for the wifi stack. esp-radio (the wifi driver) and esp-rtos (the
    // scheduler it needs) both allocate from a global heap. 64 KB is the size
    // the esp-rs maintainers recommend for scan-only wifi; it holds the
    // driver's permanent buffers plus transient per-scan AP lists with
    // comfortable headroom. The only other allocation is a one-off at boot,
    // before wifi starts: reading a legacy (v0) save to migrate it.
    esp_alloc::heap_allocator!(size: 64 * 1024);
    // A second region for Bluetooth, in RAM the bootloader hands back once
    // it's done (otherwise unused). The BLE controller and host allocate
    // from here only while the Remote tool is open.
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 64 * 1024);

    // 80 MHz rather than the 160 MHz max: lower active current, and the
    // 12 FPS game loop has headroom to spare.
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::_80MHz);
    let peripherals = esp_hal::init(config);
    // `init` disables every watchdog. Arm ours before anything that could
    // hang (flash, display, radio scheduler); the game loop feeds it.
    watchdog::start();
    let board = board::init(peripherals);
    storage::init(board.flash);
    let renderer = Renderer::new(board.i2c);

    println!("catode32 v0.17.0 behavior framework");

    // Start the preemptive scheduler. The radio stack drives its event loop
    // on a task scheduled by esp-rtos, so the scheduler must be running
    // before `WifiController::new`. Our main game loop runs on top of this
    // as the "main" task.
    let timg0 = TimerGroup::new(board.timg0);
    esp_rtos::start(timg0.timer0, board.sw_int0);

    // The async Bluetooth host gets its own scheduler thread. It idles
    // until the Remote tool starts a session; the blocking game loop below
    // never waits on it.
    catode32_core::ble::spawn(board.bt);

    // The game lives in a static, built in place. It is tens of KB (it
    // holds the current scene), which the C3's main stack can't spare:
    // on the stack, it and its construction temporaries overflowed into
    // `.bss`. As a static, the linker accounts for it.
    //
    // No wifi init at boot. The radio is brought up on demand by
    // `radio::acquire` and dropped again on the last release. The
    // peripheral and an empty ESP-NOW manager are stashed on the game
    // context so the first acquire can do the actual `wifi::new`.
    static GAME: StaticCell<Game> = StaticCell::new();
    let game = Game::init_in(
        GAME.uninit(),
        renderer,
        board.buttons,
        board.rng,
        board.entropy,
        board.led,
        board.wifi,
        EspNowManager::new(),
    );
    game.run();
}
