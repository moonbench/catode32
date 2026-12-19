//! How the pet learns where home is: radio sources it notices again and
//! again become familiar, and seeing a familiar one means it's at home.
//!
//! Shared by Wi-Fi access points ([`crate::wifi_tracker`]) and, on boards
//! without Wi-Fi, Bluetooth devices (`ble_tracker`). Pure, so it's
//! tested on the host.
//!
//! Each scan adds one to the count of every source seen and decays every
//! source that wasn't. Sources that decay to nothing are forgotten; recent
//! ones that reach [`PROMOTE_MIN`] are promoted to familiar.

use heapless::Vec;

use crate::context::{WifiEntry, WIFI_SSID_MAX};

/// Count subtracted from every unseen entry each scan.
pub const DECAY_PER_SCAN: f32 = 0.25;
/// Min count before a recent entry can be promoted.
pub const PROMOTE_MIN: f32 = 5.0;

/// Something a scan saw.
pub trait Sighting {
    /// Stable 6-byte id (a BSSID, a Bluetooth address).
    fn id(&self) -> [u8; 6];
    /// Human-readable label, possibly empty (an SSID).
    fn label(&self) -> &str;
}

/// Fold one scan into `familiar` / `recent`. Returns whether a familiar
/// source was seen, i.e. whether this looks like home.
pub fn learn<S: Sighting, const F: usize, const R: usize>(
    familiar: &mut Vec<WifiEntry, F>,
    recent: &mut Vec<WifiEntry, R>,
    seen: &[S],
) -> bool {
    // Decay unseen entries, then prune the ones that hit zero.
    for entry in familiar.iter_mut().chain(recent.iter_mut()) {
        if !seen.iter().any(|s| s.id() == entry.bssid) {
            entry.count -= DECAY_PER_SCAN;
        }
    }
    familiar.retain(|e| e.count > 0.0);
    recent.retain(|e| e.count > 0.0);

    // Increment seen entries; route genuinely new ones into the recent list,
    // evicting the lowest-count entry only when its score is below the
    // newcomer's.
    for s in seen.iter() {
        let id = s.id();
        if let Some(e) = familiar.iter_mut().find(|e| e.bssid == id) {
            e.count += 1.0;
            continue;
        }
        if let Some(e) = recent.iter_mut().find(|e| e.bssid == id) {
            e.count += 1.0;
            continue;
        }
        let mut new_entry = WifiEntry { bssid: id, ssid: heapless::String::new(), count: 1.0 };
        for c in s.label().chars() {
            if new_entry.ssid.len() + c.len_utf8() > WIFI_SSID_MAX || new_entry.ssid.push(c).is_err() {
                break;
            }
        }
        if !recent.is_full() {
            let _ = recent.push(new_entry);
        } else if let Some(victim_idx) = lowest_idx(recent) {
            if recent[victim_idx].count < new_entry.count {
                recent[victim_idx] = new_entry;
            }
        }
    }

    // Promote: recent entries that have hit the threshold. Swap the weakest
    // familiar entry out when full, demoting it into recent only if recent
    // has room (otherwise it falls out of tracking entirely).
    let mut i = 0;
    while i < recent.len() {
        if recent[i].count < PROMOTE_MIN {
            i += 1;
            continue;
        }
        let candidate = recent.remove(i);
        if !familiar.is_full() {
            let _ = familiar.push(candidate);
        } else if let Some(weakest_idx) = lowest_idx(familiar) {
            if candidate.count > familiar[weakest_idx].count {
                let demoted = core::mem::replace(&mut familiar[weakest_idx], candidate);
                if !recent.is_full() {
                    let _ = recent.push(demoted);
                }
                // If recent is also full, the demoted entry is dropped.
            } else {
                // Candidate is weaker than the weakest familiar, put it
                // back where it came from.
                let _ = recent.insert(i, candidate);
                i += 1;
            }
        }
    }

    familiar.iter().any(|e| seen.iter().any(|s| s.id() == e.bssid))
}

/// How strange a scan is to the pet, before [`learn`] folds it in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strangeness {
    /// Share never heard before (in neither list), 0..1.
    pub new: f32,
    /// Share heard before but not yet familiar (in the recent list): what
    /// the pet is learning right now, 0..1.
    pub learning: f32,
}

/// What share of a scan is new and what share is being learned. `None`
/// for an empty scan. Call before [`learn`].
pub fn strangeness<S: Sighting>(familiar: &[WifiEntry], recent: &[WifiEntry], seen: &[S]) -> Option<Strangeness> {
    if seen.is_empty() {
        return None;
    }
    let (mut new, mut learning) = (0usize, 0usize);
    for s in seen {
        let id = s.id();
        if familiar.iter().any(|e| e.bssid == id) {
            continue;
        }
        if recent.iter().any(|e| e.bssid == id) {
            learning += 1;
        } else {
            new += 1;
        }
    }
    let n = seen.len() as f32;
    Some(Strangeness { new: new as f32 / n, learning: learning as f32 / n })
}

/// [`learn`] for Bluetooth devices on a board without Wi-Fi. Until a
/// device has become familiar, the pet feels at home anywhere, as it
/// always did on these boards: a home with no Bluetooth device that keeps
/// its address must not leave the pet feeling away forever.
pub fn learn_ble<const F: usize, const R: usize>(
    familiar: &mut Vec<WifiEntry, F>,
    recent: &mut Vec<WifiEntry, R>,
    seen: &[[u8; 6]],
) -> bool {
    let home = learn(familiar, recent, seen);
    home || familiar.is_empty()
}

fn lowest_idx<const N: usize>(v: &Vec<WifiEntry, N>) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, e) in v.iter().enumerate() {
        match best {
            None => best = Some((i, e.count)),
            Some((_, c)) if e.count < c => best = Some((i, e.count)),
            _ => {}
        }
    }
    best.map(|(i, _)| i)
}

/// A Bluetooth device seen by a survey: its address, as on the air.
impl Sighting for [u8; 6] {
    fn id(&self) -> [u8; 6] {
        *self
    }
    fn label(&self) -> &str {
        ""
    }
}

/// Whether a Bluetooth advertiser's address stays the same over time, so
/// it can tell a place apart. Public addresses and static random ones do;
/// phones, laptops and trackers use private addresses that change every
/// few minutes, and would only ever look new.
///
/// `kind` is the HCI address type (0 public, 1 random); `addr` is in air
/// order (least significant byte first), so the type bits are in `addr[5]`.
pub fn is_stable_ble_address(kind: u8, addr: &[u8; 6]) -> bool {
    match kind {
        0 => true,
        1 => addr[5] & 0xC0 == 0xC0,
        _ => false,
    }
}
