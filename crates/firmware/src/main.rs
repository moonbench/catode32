#![no_std]
#![no_main]

mod panic;

use catode32_core::{board, game::Game, hwtest, platform::watchdog, render::Renderer, storage};
use esp_hal::{clock::CpuClock, main, timer::timg::TimerGroup};
use esp_println::println;
use static_cell::StaticCell;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    // The heap is for the radio stacks: esp-rtos (the scheduler), esp-radio's
    // Wi-Fi driver and the BLE controller and host. The only other
    // allocation is a one-off at boot: reading a legacy (v0) save to migrate
    // it. Two regions, filled first-fit in this order:
    //
    // - 64 KB of RAM the bootloader hands back once it's done. It isn't
    //   otherwise usable, so it costs nothing.
    // - 32 KB of .bss. On the C3 the main stack is whatever RAM .bss leaves,
    //   so every KB here is a KB of stack.
    //
    // Measured high-water marks (2026-12, C3 and C6): 16.7 KB at boot, about
    // 57 KB with Wi-Fi up (scanning, or ESP-NOW before social moved to BLE),
    // 61 KB with the BLE Remote open; BLE social not measured yet. Wi-Fi
    // and BLE never run together. The Wi-Fi driver's buffer
    // pools are capped in `radio.rs`, so a busy channel adds at most ~26 KB
    // to the Wi-Fi figure; 96 KB in all leaves room above that.
    //
    // The H2 has no Wi-Fi, so only the BLE figure applies. Measured
    // (2026-12, H2 SuperMini): about 58 KB with the BLE Remote paired and
    // sending keys, nearly all of it in the reclaimed region (~67.8 KB on
    // the H2, so 64 KB fits as on the C3/C6). It keeps the .bss region as
    // headroom: its main stack peaked at 22.6 KB of ~137 KB, so the 32 KB
    // costs nothing it needs.
    //
    // The S3 shares its RAM between code and data, so after the radio
    // blobs' RAM code its main stack comes out about like the C3's (~147
    // KB, from the release ELF, 2026-12). Its reclaimed region is ~72 KB,
    // so the same two regions fit.
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 64 * 1024);
    esp_alloc::heap_allocator!(size: 32 * 1024);

    // 80 MHz rather than the 160 MHz max (240 MHz on the S3): lower active
    // current, and the 12 FPS game loop has headroom to spare. The H2 has a
    // single preset, its 96 MHz max.
    #[cfg(not(feature = "h2"))]
    let cpu_clock = CpuClock::_80MHz;
    #[cfg(feature = "h2")]
    let cpu_clock = CpuClock::_96MHz;
    let config = esp_hal::Config::default().with_cpu_clock(cpu_clock);
    let peripherals = esp_hal::init(config);
    // `init` disables every watchdog. Arm ours before anything that could
    // hang (flash, display, radio scheduler); the game loop feeds it.
    watchdog::start();
    let board = board::init(peripherals);
    // A+B+Left+Right held at power-on or reset: the hardware test instead of
    // the game. A few GPIO reads, so normal boots don't slow down.
    let hardware_test = hwtest::boot_requested(&board.buttons);
    let renderer = Renderer::new(board.i2c);

    println!("catode32 v0.29.0 behavior framework");
    println!("[Boot] Board: {}", board::config::SUMMARY);

    // Start the preemptive scheduler. The radio stack drives its event loop
    // on a task scheduled by esp-rtos, so the scheduler must be running
    // before `WifiController::new`. Our main game loop runs on top of this
    // as the "main" task.
    let timg0 = TimerGroup::new(board.timg0);
    esp_rtos::start(timg0.timer0, board.sw_int0);

    // The test never touches storage, the save or the radios, so a cat on
    // the board is safe. It ends in a reset into a normal boot.
    if hardware_test {
        println!("[Boot] Hardware test (A+B+Left+Right held)");
        hwtest::Standalone::new(renderer, board.buttons, board.led, board.analog).run();
    }

    storage::init(board.flash);

    // The async Bluetooth host gets its own scheduler thread. It idles
    // until the Remote tool starts a session; the blocking game loop below
    // never waits on it.
    catode32_core::ble::spawn(board.bt);

    // The game lives in a static, built in place. It is tens of KB (it
    // holds the current scene), which the C3's main stack can't spare:
    // on the stack, it and its construction temporaries overflowed into
    // `.bss`. As a static, the linker accounts for it.
    //
    // No wifi init at boot (on boards that have it). The radio is brought
    // up on demand by `radio::acquire` and dropped again on the last
    // release. The peripheral is stashed on the game context so the first
    // acquire can do the actual `wifi::new`.
    static GAME: StaticCell<Game> = StaticCell::new();
    let game = Game::init_in(
        GAME.uninit(),
        renderer,
        board.buttons,
        board.rng,
        board.analog,
        board.led,
        #[cfg(feature = "wifi")]
        board.wifi,
    );
    game.run();
}
