//! A short passive Bluetooth scan that lists the devices around, for home
//! detection on boards without Wi-Fi (see `crate::ble_tracker`).
//!
//! Only devices with stable addresses are listed
//! ([`crate::places::is_stable_ble_address`]); phones and other devices
//! that rotate private addresses would only ever look new.

use core::cell::RefCell;

use bt_hci::cmd::le::LeSetScanParams;
use bt_hci::controller::ControllerCmdSync;
use bt_hci::param::{FilterDuplicates, LeAdvReportsIter};
use embassy_futures::select::select3;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use embassy_time::{Duration, Timer};
use heapless::Vec;
use trouble_host::prelude::*;

use crate::places::is_stable_ble_address;

/// Most devices one survey lists.
pub const SURVEY_MAX: usize = 24;
/// How long a survey listens. Most devices advertise at least every
/// second or two.
const SURVEY_MS: u64 = 4_000;
/// Listen continuously while the survey runs.
const SCAN_MS: u64 = 100;

pub type Devices = Vec<[u8; 6], SURVEY_MAX>;

static RESULT: Signal<CriticalSectionRawMutex, Devices> = Signal::new();

/// The devices the last finished survey saw, once.
pub fn take_result() -> Option<Devices> {
    RESULT.try_take()
}

/// Run one survey (unless `stop` fires first), then publish its result.
pub(super) async fn session<C>(controller: C, address: [u8; 6], stop: &Signal<CriticalSectionRawMutex, ()>)
where
    C: Controller + ControllerCmdSync<LeSetScanParams>,
{
    RESULT.reset();
    let mut resources: HostResources<C, DefaultPacketPool, 1, 1, 1, 0> = HostResources::new();
    let stack = trouble_host::new(controller, &mut resources)
        .set_random_address(Address::random(address))
        .build();
    let mut runner = stack.runner();
    let collector = Collector { found: RefCell::new(Vec::new()) };

    let run = async {
        if let Err(e) = runner.run_with_handler(&collector).await {
            println!("[BLE] survey host error: {:?}", e);
        }
    };
    let scan = async {
        let mut scanner = Scanner::new(stack.central());
        let config = ScanConfig {
            active: false,
            interval: Duration::from_millis(SCAN_MS),
            window: Duration::from_millis(SCAN_MS),
            filter_duplicates: FilterDuplicates::Disabled,
            ..Default::default()
        };
        match scanner.scan(&config).await {
            Ok(_session) => {
                Timer::after_millis(SURVEY_MS).await;
                RESULT.signal(collector.found.borrow().clone());
            }
            Err(e) => println!("[BLE] survey scan failed: {:?}", e),
        };
    };
    select3(run, scan, stop.wait()).await;
}

/// Collects addresses; runs inside the host's receive loop.
struct Collector {
    found: RefCell<Devices>,
}

impl EventHandler for Collector {
    fn on_adv_reports(&self, reports: LeAdvReportsIter) {
        for report in reports.flatten() {
            let mut addr = [0u8; 6];
            addr.copy_from_slice(report.addr.raw());
            if !is_stable_ble_address(report.addr_kind.as_raw(), &addr) {
                continue;
            }
            let mut found = self.found.borrow_mut();
            if !found.contains(&addr) {
                let _ = found.push(addr);
            }
        }
    }
}
