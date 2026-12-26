//! The Forecast's second face: each day's high and low, two weeks back
//! from the temperature history and a week ahead from the forecast, the
//! future as a checkered band that widens the further it looks.
//!
//! Left and Right pick a day; the header gives its high and low.

use core::fmt::Write as _;

use embedded_graphics::prelude::{Point, Size};
use heapless::String;

use crate::{
    context::GameContext,
    i18n::substitute,
    render::Renderer,
    t,
    temp_history::{HighLow, HISTORY_DAYS},
    temperature_system::get_temperature,
    ui::{dither, wrap::SMALL_CHAR_W},
    weather_system::WeatherSystem,
};

/// Days of forecast after today.
pub const AHEAD_DAYS: usize = 7;
const COLS: usize = HISTORY_DAYS + 1 + AHEAD_DAYS;
/// Index of today's column.
const TODAY: usize = HISTORY_DAYS;

/// The y axis spans the shown temperatures, rounded out to whole 10 C
/// steps, at least `AXIS_MIN_SPAN` tall.
const AXIS_STEP: i32 = 10;
const AXIS_MIN_SPAN: i32 = 20;
const CHART_TOP: i32 = 13;
const CHART_BOTTOM: i32 = 54;
/// Left edge of the plot, right of the axis labels (room for "-10").
const PLOT_X: i32 = 15;
/// Days are this far apart; bars are `BAR_W` wide.
const COL_PITCH: i32 = 5;
const BAR_W: i32 = 3;
/// How much wider (C, each side) the forecast band grows per day ahead.
/// The forecast holds today's season and temperature fixed while the real
/// weather feeds back on them, so far ahead it's a guess.
const BAND_PER_DAY: f32 = 0.8;
/// Shade of the forecast band (of 16): a checkerboard.
const BAND_SHADE: u8 = 8;
const CHAR_W: i32 = 6;

pub struct Thermograph {
    /// (high, low) per day, `None` when there's no record.
    days: [Option<HighLow>; COLS],
    cursor: usize,
    /// The y axis, bottom and top, C.
    axis: (i32, i32),
}

fn round(t: f32) -> i8 {
    (if t >= 0.0 { t + 0.5 } else { t - 0.5 }) as i8
}

/// How far the band reaches past a forecast day's high and low.
fn spread(col: usize) -> f32 {
    col.saturating_sub(TODAY) as f32 * BAND_PER_DAY
}

impl Thermograph {
    pub const fn new() -> Self {
        Self { days: [None; COLS], cursor: TODAY, axis: (0, AXIS_MIN_SPAN) }
    }

    /// Gather the days: the history's for the past, the forecast's for the
    /// rest of today and the week after. A forecast hour's temperature is
    /// worked out from the weather the forecast expects at its start, as
    /// the world itself does each hour.
    pub fn build(ctx: &GameContext) -> Self {
        let mut days = [None; COLS];
        let today = ctx.day_number;
        for (k, slot) in days[..TODAY].iter_mut().rev().enumerate() {
            *slot = today.checked_sub(k as u32 + 1).and_then(|d| ctx.temp_history.day_at(d));
        }

        // Today so far, then each forecast hour folded into its day.
        let mut ahead: [Option<(f32, f32)>; AHEAD_DAYS + 1] = [None; AHEAD_DAYS + 1];
        ahead[0] = Some(match ctx.temp_history.day_at(today) {
            Some((hi, lo)) => (hi as f32, lo as f32),
            None => (ctx.temperature, ctx.temperature),
        });
        let seed = ctx.pet_seed as u32;
        let now = today.saturating_mul(24) + ctx.time_hours as u32;
        let last_day = today + AHEAD_DAYS as u32;
        let hours = (24 - ctx.time_hours as u32) + AHEAD_DAYS as u32 * 24;
        let (mut start, mut tick) = (0i32, 1u32);
        WeatherSystem::new().walk_forecast(ctx, hours, |spell| {
            let end = start + spell.duration_minutes as i32;
            // The hour ticks inside this spell, minutes from now.
            while (tick * 60) as i32 - (ctx.time_minutes as i32) < end {
                let h = now + tick;
                let day = h / 24;
                if day > last_day {
                    return false;
                }
                let t = get_temperature(day, ctx.season_offset, (h % 24) as u8, spell.weather, seed);
                let b = &mut ahead[(day - today) as usize];
                *b = Some(match *b {
                    Some((hi, lo)) => (hi.max(t), lo.min(t)),
                    None => (t, t),
                });
                tick += 1;
            }
            start = end;
            true
        });
        for (slot, b) in days[TODAY..].iter_mut().zip(ahead.iter()) {
            *slot = b.map(|(hi, lo)| (round(hi), round(lo)));
        }

        Self { days, cursor: TODAY, axis: axis_for(&days) }
    }

    pub fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        self.cursor = (self.cursor + 1).min(COLS - 1);
    }

    pub fn draw(&self, r: &mut Renderer) {
        let axis = self.axis;
        let y = |t: f32| temp_y(t, axis);
        self.draw_header(r);

        // Axis, labels every 10 C and a dotted grid.
        r.draw_line(Point::new(PLOT_X - 2, CHART_TOP), Point::new(PLOT_X - 2, CHART_BOTTOM));
        let mut t = axis.0;
        while t <= axis.1 {
            let ty = y(t as f32);
            let mut s: String<4> = String::new();
            let _ = write!(s, "{}", t);
            let w = s.len() as i32 * SMALL_CHAR_W;
            r.draw_text_small(s.as_str(), Point::new(PLOT_X - 3 - w, ty - 2));
            r.draw_pixel(Point::new(PLOT_X - 3, ty), true);
            let mut x = PLOT_X;
            while x < 128 {
                r.draw_pixel(Point::new(x, ty), true);
                x += 3;
            }
            t += AXIS_STEP;
        }

        // Days: a bar from low to high, the future as one checkered band
        // whose outline steps from day to day.
        let mut prev_band: Option<(i32, i32)> = None;
        for (i, day) in self.days.iter().enumerate() {
            let x = col_x(i);
            let Some((hi, lo)) = *day else {
                prev_band = None;
                continue;
            };
            if i > TODAY {
                let s = spread(i);
                let (top, bottom) = (y(hi as f32 + s), y(lo as f32 - s));
                let (x0, x1) = (x - 1, x + COL_PITCH - 2);
                dither::fill_rect(r, Point::new(x0, top), Size::new((x1 - x0 + 1) as u32, (bottom - top + 1) as u32), BAND_SHADE);
                r.draw_line(Point::new(x0, top), Point::new(x1, top));
                r.draw_line(Point::new(x0, bottom), Point::new(x1, bottom));
                match prev_band {
                    Some((pt, pb)) => {
                        r.draw_line(Point::new(x0, pt.min(top)), Point::new(x0, pt.max(top)));
                        r.draw_line(Point::new(x0, pb.min(bottom)), Point::new(x0, pb.max(bottom)));
                    }
                    None => r.draw_line(Point::new(x0, top), Point::new(x0, bottom)),
                }
                if i == COLS - 1 {
                    r.draw_line(Point::new(x1, top), Point::new(x1, bottom));
                }
                prev_band = Some((top, bottom));
            } else {
                let (top, bottom) = (y(hi as f32), y(lo as f32));
                r.draw_rect(Point::new(x, top), Size::new(BAR_W as u32, (bottom - top + 1) as u32), true);
                if i == TODAY {
                    // Today: boxed, with a marker above.
                    r.draw_rect(Point::new(x - 2, top - 2), Size::new(BAR_W as u32 + 4, (bottom - top + 5) as u32), false);
                    let cx = x + BAR_W / 2;
                    r.draw_line(Point::new(cx - 2, CHART_TOP - 1), Point::new(cx + 2, CHART_TOP - 1));
                    r.draw_line(Point::new(cx - 1, CHART_TOP), Point::new(cx + 1, CHART_TOP));
                    r.draw_pixel(Point::new(cx, CHART_TOP + 1), true);
                }
                prev_band = None;
            }
        }

        // Cursor: a caret under the picked day.
        let cx = col_x(self.cursor) + BAR_W / 2;
        r.draw_pixel(Point::new(cx, CHART_BOTTOM + 3), true);
        r.draw_line(Point::new(cx - 1, CHART_BOTTOM + 4), Point::new(cx + 1, CHART_BOTTOM + 4));
        r.draw_line(Point::new(cx - 2, CHART_BOTTOM + 5), Point::new(cx + 2, CHART_BOTTOM + 5));
    }

    /// Which day (Today, -3d, +2d), and its high and low.
    fn draw_header(&self, r: &mut Renderer) {
        let mut when: String<12> = String::new();
        if self.cursor == TODAY {
            let _ = when.push_str(t!("Today"));
        } else {
            let mut n: String<6> = String::new();
            let off = self.cursor as i32 - TODAY as i32;
            let _ = write!(n, "{:+}", off);
            substitute(&mut when, t!("{n}d"), &[("n", n.as_str())]);
        }
        let mut values: String<24> = String::new();
        match self.days[self.cursor] {
            Some((hi, lo)) => {
                let (mut h, mut l): (String<6>, String<6>) = (String::new(), String::new());
                let _ = write!(h, "{}C", hi);
                let _ = write!(l, "{}C", lo);
                substitute(&mut values, t!("Hi {hi} Lo {lo}"), &[("hi", h.as_str()), ("lo", l.as_str())]);
            }
            None => {
                let _ = values.push_str(t!("No record"));
            }
        }
        let vw = values.chars().count() as i32 * CHAR_W;
        r.draw_text(values.as_str(), Point::new(128 - vw, 0));
        let ww = when.chars().count() as i32;
        if ww * CHAR_W + vw + CHAR_W <= 128 {
            r.draw_text(when.as_str(), Point::new(0, 0));
        } else {
            r.draw_text_small(when.as_str(), Point::new(0, 2));
        }
        r.draw_line(Point::new(0, 9), Point::new(127, 9));
    }
}

/// Left edge of column `i`'s bar.
fn col_x(i: usize) -> i32 {
    PLOT_X + 2 + i as i32 * COL_PITCH
}

/// Screen y of a temperature, clamped to the plot.
fn temp_y(t: f32, (lo, hi): (i32, i32)) -> i32 {
    let span = (CHART_BOTTOM - CHART_TOP) as f32;
    let y = CHART_BOTTOM as f32 - (t - lo as f32) * span / (hi - lo) as f32;
    (round(y) as i32).clamp(CHART_TOP, CHART_BOTTOM)
}

/// The y axis for `days`: their lowest and highest temperatures (with the
/// forecast band), rounded out to whole steps.
fn axis_for(days: &[Option<HighLow>; COLS]) -> (i32, i32) {
    let (mut lo, mut hi) = (i32::MAX, i32::MIN);
    for (i, day) in days.iter().enumerate() {
        let Some((h, l)) = *day else { continue };
        let s = spread(i) as i32 + 1;
        let s = if i > TODAY { s } else { 0 };
        lo = lo.min(l as i32 - s);
        hi = hi.max(h as i32 + s);
    }
    if lo > hi {
        return (0, AXIS_MIN_SPAN);
    }
    let mut lo = lo.div_euclid(AXIS_STEP) * AXIS_STEP;
    let mut hi = (hi + AXIS_STEP - 1).div_euclid(AXIS_STEP) * AXIS_STEP;
    while hi - lo < AXIS_MIN_SPAN {
        if (hi - lo) / AXIS_STEP % 2 == 0 {
            hi += AXIS_STEP
        } else {
            lo -= AXIS_STEP
        }
    }
    (lo, hi)
}
