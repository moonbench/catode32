//! WiFi-based location tracking.
//!
//! Maintains two lists of access points on the game context:
//!
//! * `wifi_familiar`: up to [`WIFI_FAMILIAR_MAX`] APs seen most often.
//! * `wifi_recent`: up to [`WIFI_RECENT_MAX`] APs seen recently but not yet
//!   promoted.
//!
//! Each scan increments the count for any visible AP and decays the count
//! for every other tracked entry. Entries decayed below 0 are pruned; recent
//! entries past a threshold are promoted into the familiar set (see
//! [`crate::places`], shared with Bluetooth home detection).
//!
//! `in_familiar_location` is set true on the context whenever a familiar
//! AP is visible in the latest scan. That's the "is the cat at home?"
//! signal behaviors gate on.
//!
//! Scans are driven from the game-loop's transition midpoint (see
//! `Game::maybe_save_and_scan`) so the ~1-3 s blocking call is hidden behind a
//! black screen.
//!
//! Boards without the `wifi` capability keep only [`SCAN_INTERVAL`] (their
//! Bluetooth survey runs on it) and the BSSID helpers the save layer
//! uses; the lists stay in the save, untouched.
//!
//! Power: the radio is fully off at rest. `scan_now` calls
//! [`crate::radio::acquire`] to bring it up (which does a full
//! `WifiController::new`, pausing any pet-to-pet Bluetooth first), runs
//! the scan, and calls `release` to drop the controller and park the
//! peripheral again.

use crate::platform::time::Duration;
#[cfg(feature = "wifi")]
use heapless::Vec;

#[cfg(feature = "wifi")]
use crate::context::{GameContext, WIFI_SSID_MAX};
#[cfg(feature = "wifi")]
use crate::context::WIFI_FAMILIAR_MAX;

#[cfg(feature = "wifi")]
use crate::radio;

/// Interval between hourly radio scans, in real time. A save comes before
/// a scan when `save::SAVE_INTERVAL` has passed.
pub const SCAN_INTERVAL: Duration = Duration::from_secs(60 * 60);

/// How many APs to ask the driver for per scan.
#[cfg(feature = "wifi")]
const SCAN_MAX_APS: usize = 20;

/// Active-scan dwell per channel, in ms. The driver leaves a channel
/// after the minimum if no probe response has arrived, and probe
/// responses get missed often enough that short minimums (esp-radio's
/// default is 10 ms) give empty scans with no error. A minimum above the
/// usual ~102 ms beacon interval means every channel hears at least one
/// beacon either way. A full 2.4 GHz sweep takes about 1.6-2 s.
#[cfg(feature = "wifi")]
const SCAN_DWELL_MIN_MS: u64 = 120;
#[cfg(feature = "wifi")]
const SCAN_DWELL_MAX_MS: u64 = 150;

#[cfg(feature = "wifi")]
/// Snapshot of the latest scan, surfaced to the debug scene so it can show
/// signal strength + auth mode alongside the familiar/recent lists.
#[derive(Clone)]
pub struct ScanAp {
    pub bssid: [u8; 6],
    pub ssid: heapless::String<WIFI_SSID_MAX>,
    pub rssi: i8,
    pub channel: u8,
    /// False for open networks.
    pub secured: bool,
}

/// Drive a single wifi scan: bring the radio up, run the scan, release,
/// and update `wifi_familiar` / `wifi_recent` / `in_familiar_location`.
/// `None` if the radio couldn't be brought up or the scan failed.
#[cfg(feature = "wifi")]
pub fn scan_now(ctx: &mut GameContext) -> Option<Vec<ScanAp, 32>> {
    let aps = scan_aps(ctx).ok()?;
    process(ctx, &aps);

    println!(
        "[WiFi] Scan done. familiar={} ({}/{} known)",
        ctx.in_familiar_location,
        ctx.wifi_familiar.len(),
        WIFI_FAMILIAR_MAX,
    );
    Some(aps)
}

#[cfg(feature = "wifi")]
/// Why [`scan_aps`] came back without a list.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScanError {
    /// The radio couldn't be brought up.
    NoRadio,
    /// The radio started but the scan itself returned an error.
    Failed,
}

/// Run a scan and return what was seen, without touching the familiar /
/// recent tracking. For tools that let the player scan on demand, where
/// repeated scans would otherwise skew the location counts. Blocks for
/// ~1-3 s on firmware.
#[cfg(feature = "wifi")]
pub fn scan_aps(ctx: &mut GameContext) -> Result<Vec<ScanAp, 32>, ScanError> {
    use embassy_futures::block_on;

    if !radio::acquire(ctx) {
        println!("[WiFi] scan_aps: radio unavailable");
        return Err(ScanError::NoRadio);
    }
    let started = crate::platform::time::Instant::now();
    let result = {
        let controller = ctx.wifi.as_mut().expect("acquire succeeded");
        block_on(perform_scan(controller, None))
    };
    // RF is feeding the hardware RNG right now: the cat takes some of the
    // room's radio noise, and below, the signal strengths it heard.
    let rf_noise = [ctx.hw_rng.random(), ctx.hw_rng.random(), ctx.hw_rng.random(), ctx.hw_rng.random()];
    radio::release(ctx);
    match result {
        Ok(v) => {
            println!(
                "[WiFi] scan_aps: {} APs in {} ms",
                v.len(),
                started.elapsed().as_millis()
            );
            let heard = v.iter().map(|ap| {
                u32::from(ap.rssi as u8) | u32::from(ap.channel) << 8 | u32::from(ap.bssid[5]) << 16
            });
            crate::spirit::entropy::stir_hw(
                ctx,
                crate::spirit::entropy::Source::Scan,
                rf_noise.into_iter().chain(heard),
            );
            Ok(v)
        }
        Err(e) => {
            println!("[WiFi] scan_aps failed: {:?}", e);
            Err(ScanError::Failed)
        }
    }
}

#[cfg(feature = "wifi")]
/// 2.4 GHz channels covered by a [`ChannelSweep`].
pub const SWEEP_CHANNELS: u8 = 13;

#[cfg(feature = "wifi")]
/// A scan done one channel per call, so the caller's frame loop keeps
/// running (and animating) between channels instead of blocking for the
/// whole sweep. Each step blocks for about one channel's dwell. Like
/// [`scan_aps`] it leaves the familiar-network tracking alone.
///
/// The radio is held from [`begin`](Self::begin) until the last step or
/// [`abort`](Self::abort); call `abort` when leaving mid-sweep.
pub struct ChannelSweep {
    /// Next channel to scan, 1-based. 0 when no sweep is running.
    next: u8,
    aps: Vec<ScanAp, 32>,
    /// APs seen per channel, index 0 = channel 1.
    per_channel: [u8; SWEEP_CHANNELS as usize],
    started_ms: u64,
}

#[cfg(feature = "wifi")]
impl Default for ChannelSweep {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "wifi")]
impl ChannelSweep {
    pub const fn new() -> Self {
        Self { next: 0, aps: Vec::new(), per_channel: [0; SWEEP_CHANNELS as usize], started_ms: 0 }
    }

    pub fn is_running(&self) -> bool {
        self.next != 0
    }

    /// Channels finished so far in the current or last sweep.
    pub fn channels_done(&self) -> u8 {
        if self.next == 0 { SWEEP_CHANNELS } else { self.next - 1 }
    }

    /// APs found, strongest reading per BSSID.
    pub fn results(&self) -> &[ScanAp] {
        &self.aps
    }

    pub fn per_channel(&self) -> &[u8; SWEEP_CHANNELS as usize] {
        &self.per_channel
    }

    /// Bring the radio up and start from channel 1.
    pub fn begin(&mut self, ctx: &mut GameContext) -> Result<(), ScanError> {
        self.abort(ctx);
        self.aps.clear();
        self.per_channel = [0; SWEEP_CHANNELS as usize];
        if !radio_acquire(ctx) {
            println!("[WiFi] sweep: radio unavailable");
            return Err(ScanError::NoRadio);
        }
        self.next = 1;
        self.started_ms = crate::platform::time::now_ms();
        Ok(())
    }

    /// Scan the next channel. `Ok(true)` once the sweep is complete, at
    /// which point the radio has been released.
    pub fn step(&mut self, ctx: &mut GameContext) -> Result<bool, ScanError> {
        if self.next == 0 {
            return Ok(true);
        }
        let channel = self.next;
        let found = match scan_channel(ctx, channel) {
            Ok(found) => found,
            Err(e) => {
                self.abort(ctx);
                return Err(e);
            }
        };
        self.per_channel[channel as usize - 1] = found.len().min(u8::MAX as usize) as u8;
        for ap in found {
            match self.aps.iter_mut().find(|a| a.bssid == ap.bssid) {
                // Overlapping channels can hear the same AP twice.
                Some(seen) => {
                    if ap.rssi > seen.rssi {
                        *seen = ap;
                    }
                }
                None => {
                    let _ = self.aps.push(ap);
                }
            }
        }
        if channel >= SWEEP_CHANNELS {
            self.next = 0;
            radio_release(ctx);
            println!(
                "[WiFi] sweep: {} APs in {} ms",
                self.aps.len(),
                crate::platform::time::now_ms() - self.started_ms
            );
            Ok(true)
        } else {
            self.next += 1;
            Ok(false)
        }
    }

    /// Stop a sweep part way and release the radio. Safe to call when
    /// nothing is running.
    pub fn abort(&mut self, ctx: &mut GameContext) {
        if self.next != 0 {
            self.next = 0;
            radio_release(ctx);
        }
    }
}

#[cfg(feature = "wifi")]
/// Repeated scans of a single channel, for following one network's
/// signal. Holds the radio from [`begin`](Self::begin) to
/// [`end`](Self::end), so each [`scan`](Self::scan) costs only one
/// channel's dwell (~150 ms) rather than a radio start-up. Like
/// [`scan_aps`] it leaves the familiar-network tracking alone.
pub struct ChannelWatch {
    /// The channel being watched; 0 when not running.
    channel: u8,
}

#[cfg(feature = "wifi")]
impl Default for ChannelWatch {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "wifi")]
impl ChannelWatch {
    pub const fn new() -> Self {
        Self { channel: 0 }
    }

    pub fn is_running(&self) -> bool {
        self.channel != 0
    }

    /// Bring the radio up to watch `channel`.
    pub fn begin(&mut self, ctx: &mut GameContext, channel: u8) -> Result<(), ScanError> {
        self.end(ctx);
        if channel == 0 {
            return Err(ScanError::Failed);
        }
        if !radio_acquire(ctx) {
            println!("[WiFi] watch: radio unavailable");
            return Err(ScanError::NoRadio);
        }
        self.channel = channel;
        Ok(())
    }

    /// Scan the watched channel once. Blocks for one channel's dwell.
    pub fn scan(&mut self, ctx: &mut GameContext) -> Result<Vec<ScanAp, 32>, ScanError> {
        if self.channel == 0 {
            return Err(ScanError::NoRadio);
        }
        scan_channel(ctx, self.channel)
    }

    /// Release the radio. Safe to call when nothing is running.
    pub fn end(&mut self, ctx: &mut GameContext) {
        if self.channel != 0 {
            self.channel = 0;
            radio_release(ctx);
        }
    }
}

#[cfg(feature = "wifi")]
fn radio_acquire(ctx: &mut GameContext) -> bool {
    radio::acquire(ctx)
}

#[cfg(feature = "wifi")]
fn radio_release(ctx: &mut GameContext) {
    radio::release(ctx);
}

#[cfg(feature = "wifi")]
fn scan_channel(ctx: &mut GameContext, channel: u8) -> Result<Vec<ScanAp, 32>, ScanError> {
    use embassy_futures::block_on;
    let Some(controller) = ctx.wifi.as_mut() else {
        return Err(ScanError::NoRadio);
    };
    block_on(perform_scan(controller, Some(channel))).map_err(|e| {
        println!("[WiFi] sweep: channel {} failed: {:?}", channel, e);
        ScanError::Failed
    })
}

#[cfg(feature = "wifi")]
async fn perform_scan(
    controller: &mut esp_radio::wifi::WifiController<'static>,
    channel: Option<u8>,
) -> Result<Vec<ScanAp, 32>, esp_radio::wifi::WifiError> {
    use esp_radio::wifi::{
        scan::{ScanConfig, ScanTypeConfig},
        sta::StationConfig,
        Config as WifiConfig,
    };

    // Apply a station config. This selects STA mode for a freshly
    // initialized controller. Cheap on subsequent calls within the
    // same `radio::acquire` lifetime.
    let sta_config = WifiConfig::Station(StationConfig::default());
    controller.set_config(&sta_config)?;

    let mut scan_config = ScanConfig::default()
        .with_max(SCAN_MAX_APS)
        .with_scan_type(ScanTypeConfig::Active {
            min: Duration::from_millis(SCAN_DWELL_MIN_MS),
            max: Duration::from_millis(SCAN_DWELL_MAX_MS),
        });
    if let Some(channel) = channel {
        scan_config = scan_config.with_channel(channel);
    }
    let result = controller.scan_async(&scan_config).await?;

    let mut out: Vec<ScanAp, 32> = Vec::new();
    for ap in result.iter() {
        let mut ssid: heapless::String<WIFI_SSID_MAX> = heapless::String::new();
        for c in ap.ssid.as_str().chars() {
            if ssid.push(c).is_err() {
                break;
            }
        }
        let entry = ScanAp {
            bssid: ap.bssid,
            ssid,
            rssi: ap.signal_strength,
            channel: ap.channel,
            secured: !matches!(
                ap.auth_method,
                None | Some(esp_radio::wifi::AuthenticationMethod::None)
            ),
        };
        if out.push(entry).is_err() {
            break;
        }
    }
    Ok(out)
}

/// Fold a scan into the familiar / recent lists and the "at home?" flag
/// (see [`crate::places`]).
#[cfg(feature = "wifi")]
fn process(ctx: &mut GameContext, aps: &[ScanAp]) {
    let strange = crate::places::strangeness(&ctx.wifi_familiar, &ctx.wifi_recent, aps);
    let was_home = ctx.in_familiar_location;
    ctx.in_familiar_location = crate::places::learn(&mut ctx.wifi_familiar, &mut ctx.wifi_recent, aps);
    if let Some(st) = strange {
        crate::spirit::novelty::on_scan(ctx, st, was_home, ctx.in_familiar_location);
    }
}

#[cfg(feature = "wifi")]
impl crate::places::Sighting for ScanAp {
    fn id(&self) -> [u8; 6] {
        self.bssid
    }
    fn label(&self) -> &str {
        self.ssid.as_str()
    }
}

/// Format a BSSID as `aa:bb:cc:dd:ee:ff`. Used by the save layer and the
/// debug scene.
pub fn format_bssid(b: &[u8; 6]) -> heapless::String<17> {
    use core::fmt::Write;
    let mut s: heapless::String<17> = heapless::String::new();
    for (i, byte) in b.iter().enumerate() {
        if i > 0 {
            let _ = s.push(':');
        }
        let _ = write!(s, "{:02x}", byte);
    }
    s
}

/// Parse `aa:bb:cc:dd:ee:ff` (case-insensitive). Returns None if malformed.
/// Used by the save layer to reconstitute persisted wifi entries.
pub fn parse_bssid(s: &str) -> Option<[u8; 6]> {
    let mut out = [0u8; 6];
    let mut parts = s.split(':');
    for slot in out.iter_mut() {
        let part = parts.next()?;
        if part.len() != 2 {
            return None;
        }
        *slot = u8::from_str_radix(part, 16).ok()?;
    }
    if parts.next().is_some() {
        return None;
    }
    Some(out)
}
