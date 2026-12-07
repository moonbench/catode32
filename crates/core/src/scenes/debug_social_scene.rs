//! Debug screen for the pet-to-pet link (Bluetooth LE). Smoke-tests the
//! radio at the frame level: shows our air address, the link's state,
//! send and receive counters, and a scrollable log of the most recent
//! frames with their signal strength.
//!
//! Holds an interactive social session while open.
//!
//! Delivery test: run this screen on two devices and turn on auto-ping
//! on one. The other shows `RX heard/sent` for its pings (from the
//! counters they carry), which is how many frames the radio delivers.
//!
//! Controls:
//!   * A: broadcast a 4-byte `b"png "` tag followed by a u32 counter.
//!   * Right: auto-ping on/off (two a second).
//!   * Up / Down: scroll the log.
//!   * B: back to the main scene.

use core::fmt::Write as _;

use embedded_graphics::prelude::Point;
use heapless::{String, Vec};

use crate::{
    ble::{self, Status},
    context::GameContext,
    social_link::{self, Listen},
    input::{Button, Buttons},
    render::Renderer,
    scene::{Scene, SceneId},
};

const LINES_VISIBLE: usize = 8;
const LINE_HEIGHT: i32 = 8;
const LOG_LINE_LEN: usize = 24;
/// Cap on log lines we retain. Older entries fall off the bottom of the
/// `heapless::Deque`-style ring buffer below.
const LOG_CAPACITY: usize = 32;

/// 4-byte tag the debug scene broadcasts on every A press.
const PING_TAG: [u8; 4] = *b"png ";
/// Seconds between auto-pings.
const AUTO_PING_S: f32 = 0.5;

/// The pings heard from one device, by the counters they carry.
#[derive(Clone, Copy)]
struct PingTally {
    first: u32,
    last: u32,
    heard: u32,
}

type Line = String<LOG_LINE_LEN>;

pub struct DebugSocialScene {
    /// Ring buffer of formatted log lines (most recent at the end).
    log: Vec<Line, LOG_CAPACITY>,
    /// 0 = pinned to the bottom (auto-scroll on new packets). Anything
    /// else freezes the view so the player can read older entries.
    scroll_from_bottom: usize,
    send_count: u32,
    recv_count: u32,
    pings: Option<PingTally>,
    auto_ping: bool,
    auto_timer: f32,
}

impl DebugSocialScene {
    pub fn new() -> Self {
        Self {
            log: Vec::new(),
            scroll_from_bottom: 0,
            send_count: 0,
            recv_count: 0,
            pings: None,
            auto_ping: false,
            auto_timer: 0.0,
        }
    }

    fn push_log<F: FnOnce(&mut Line)>(&mut self, f: F) {
        let mut s = Line::new();
        f(&mut s);
        if self.log.is_full() {
            // Drop the oldest entry to make room.
            let _ = self.log.remove(0);
        }
        let _ = self.log.push(s);
    }

    /// Drain the link's inbox into our log. Run every frame so the
    /// scene reflects packets that arrived between ticks even when no
    /// input was pressed.
    fn ingest_inbox(&mut self) {
        let drained = social_link::drain();
        for item in drained.iter() {
            self.recv_count = self.recv_count.saturating_add(1);
            if item.data.len() >= 8 && item.data[0..4] == PING_TAG {
                let n = u32::from_be_bytes([item.data[4], item.data[5], item.data[6], item.data[7]]);
                self.pings = match self.pings {
                    // The sender restarted its count: start over.
                    Some(t) if n > t.last => Some(PingTally { last: n, heard: t.heard + 1, ..t }),
                    _ => Some(PingTally { first: n, last: n, heard: 1 }),
                };
            }
            // Format: `<XX:YY tag N -RR`. Top two address bytes (enough to
            // distinguish nearby devices), 4-byte ASCII tag if present,
            // payload length and signal strength in dBm.
            let tag_bytes: [u8; 4] = if item.data.len() >= 4 {
                [item.data[0], item.data[1], item.data[2], item.data[3]]
            } else {
                [b'?', b'?', b'?', b'?']
            };
            self.push_log(|s| {
                let _ = write!(
                    s,
                    "<{:02x}:{:02x} {}{}{}{} {} {}",
                    item.src[5],
                    item.src[4],
                    printable(tag_bytes[0]),
                    printable(tag_bytes[1]),
                    printable(tag_bytes[2]),
                    printable(tag_bytes[3]),
                    item.data.len(),
                    item.rssi,
                );
            });
        }
    }

    fn send_ping(&mut self, ctx: &mut GameContext) {
        if !social_link::is_active(ctx) {
            self.push_log(|s| {
                let _ = s.push_str("(no radio)");
            });
            return;
        }
        self.send_count = self.send_count.saturating_add(1);
        let counter = self.send_count;
        // 4-byte tag + 4-byte big-endian counter. Big-endian is just a
        // convention; receivers only log it.
        let mut frame: [u8; 8] = [0; 8];
        frame[0..4].copy_from_slice(&PING_TAG);
        frame[4..8].copy_from_slice(&counter.to_be_bytes());
        social_link::send_broadcast(ctx, &frame);
        self.push_log(|s| {
            let _ = write!(s, ">> png  #{}", counter);
        });
    }
}

/// Render a single byte as a printable ASCII char, falling back to `.`
/// for control/extended bytes so the log column stays a fixed width.
fn printable(b: u8) -> char {
    if (0x20..=0x7e).contains(&b) {
        b as char
    } else {
        '.'
    }
}

impl Scene for DebugSocialScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        self.log.clear();
        self.scroll_from_bottom = 0;
        self.send_count = 0;
        self.recv_count = 0;
        self.pings = None;
        self.auto_ping = false;
        social_link::start_session(ctx, Listen::Interactive);
    }

    fn exit(&mut self, ctx: &mut GameContext) {
        social_link::stop_session(ctx, Listen::Interactive);
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        dt: f32,
    ) -> Option<SceneId> {
        if buttons.was_just_pressed(Button::B) {
            return Some(ctx.last_main_scene);
        }
        if buttons.was_just_pressed(Button::A) {
            self.send_ping(ctx);
            self.scroll_from_bottom = 0;
        }
        if buttons.was_just_pressed(Button::Right) {
            self.auto_ping = !self.auto_ping;
            self.auto_timer = 0.0;
        }
        if self.auto_ping {
            self.auto_timer += dt;
            if self.auto_timer >= AUTO_PING_S {
                self.auto_timer -= AUTO_PING_S;
                self.send_ping(ctx);
            }
        }
        self.ingest_inbox();

        let total = self.log.len();
        let max_scroll = total.saturating_sub(LINES_VISIBLE);
        if buttons.was_just_pressed(Button::Up) && self.scroll_from_bottom < max_scroll {
            self.scroll_from_bottom += 1;
        }
        if buttons.was_just_pressed(Button::Down) && self.scroll_from_bottom > 0 {
            self.scroll_from_bottom -= 1;
        }
        None
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        // Header rows: our address (most significant byte first, as
        // phones show it), then link state and counters. Each row is 8 px
        // tall and the log occupies the remaining 6 lines
        // (LINES_VISIBLE - 2).
        let a = social_link::own_addr();
        let mut addr: String<24> = String::new();
        let _ = write!(&mut addr, "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}", a[5], a[4], a[3], a[2], a[1], a[0]);
        renderer.draw_text(addr.as_str(), Point::new(0, 0));

        let state = match ble::status() {
            Status::Social if social_link::is_active(ctx) => "on",
            Status::Off | Status::Starting => "...",
            Status::Failed => "fail",
            _ => "busy",
        };
        let mut counters: String<24> = String::new();
        let auto = if self.auto_ping { "*" } else { "" };
        let _ = match self.pings {
            Some(t) => write!(
                &mut counters,
                "{}{} TX {} RX {}/{}",
                state,
                auto,
                self.send_count,
                t.heard,
                t.last - t.first + 1
            ),
            None => write!(&mut counters, "{}{} TX {} RX {}", state, auto, self.send_count, self.recv_count),
        };
        renderer.draw_text(counters.as_str(), Point::new(0, LINE_HEIGHT));

        // Log: show the most-recent slice anchored to the bottom, with
        // `scroll_from_bottom` letting the player walk back through the
        // ring buffer.
        let visible = LINES_VISIBLE - 2;
        let total = self.log.len();
        let end = total.saturating_sub(self.scroll_from_bottom);
        let start = end.saturating_sub(visible);
        for (row, line) in self.log[start..end].iter().enumerate() {
            renderer.draw_text(
                line.as_str(),
                Point::new(0, (2 + row as i32) * LINE_HEIGHT),
            );
        }
    }
}
