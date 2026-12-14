//! 128x64 I2C OLED driver for the two controllers sold as "1.3 inch" modules:
//! SSD1306 and SH1106. They look identical from the outside and are mostly
//! command-compatible, so the controller is detected at boot and one image
//! drives both.
//!
//! The differences that matter here:
//! - The SH1106 has no horizontal addressing mode (`20h`) or column/page
//!   range commands (`21h`/`22h`). Data written past the end of a page just
//!   stays on that page. So `flush` always writes page by page, which both
//!   chips support.
//! - The SH1106 has 132 columns of RAM and the glass shows columns 2..130,
//!   so its column offset is 2.
//! - Panel power is the charge pump (`8Dh`) on the SSD1306 and the DC-DC
//!   converter (`ADh`) on the SH1106.

use core::convert::Infallible;

use embedded_graphics::{
    draw_target::DrawTarget, geometry::Size, pixelcolor::BinaryColor, prelude::OriginDimensions,
    Pixel,
};
use esp_hal::{
    i2c::master::{Error, I2c},
    Blocking,
};

const ADDR: u8 = 0x3C;
const WIDTH: usize = 128;
const HEIGHT: usize = 64;
const PAGES: usize = HEIGHT / 8;

/// Control byte: the rest of the transfer is commands.
const CTRL_CMD: u8 = 0x00;
/// Control byte: the rest of the transfer is display data.
const CTRL_DATA: u8 = 0x40;

/// Precharge (phase 2 << 4 | phase 1) and contrast, matching the values the
/// `ssd1306` crate used for its `NORMAL` and `DIMMEST` brightness presets.
const NORMAL: (u8, u8) = (0x21, 0x5F);
const DIMMEST: (u8, u8) = (0x11, 0x00);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Controller {
    Ssd1306,
    Sh1106,
}

impl Controller {
    fn col_offset(self) -> u8 {
        match self {
            Controller::Ssd1306 => 0,
            Controller::Sh1106 => 2,
        }
    }

    fn power_cmd(self, on: bool) -> [u8; 2] {
        match self {
            Controller::Ssd1306 => [0x8D, if on { 0x14 } else { 0x10 }],
            Controller::Sh1106 => [0xAD, if on { 0x8B } else { 0x8A }],
        }
    }
}

pub struct Oled {
    i2c: I2c<'static, Blocking>,
    ctrl: Controller,
    /// Page-major, as the panel stores it: byte `page * 128 + x`, bit `y % 8`.
    buf: [u8; WIDTH * PAGES],
}

impl Oled {
    /// Detect the controller, log it, and initialise the panel.
    pub fn new(mut i2c: I2c<'static, Blocking>) -> Result<Self, Error> {
        let (ctrl, status) = detect(&mut i2c);
        crate::println!("[Boot] OLED: {:?} (status 0x{:02X})", ctrl, status);
        let mut oled = Self {
            i2c,
            ctrl,
            buf: [0; WIDTH * PAGES],
        };
        oled.init()?;
        Ok(oled)
    }

    fn init(&mut self) -> Result<(), Error> {
        self.cmd(&[0xAE])?; // display off
        self.cmd(&[0xD5, 0x80])?; // clock divide / oscillator
        self.cmd(&[0xA8, (HEIGHT - 1) as u8])?; // multiplex ratio
        self.cmd(&[0xD3, 0x00])?; // display offset
        self.cmd(&[0x40])?; // start line 0
        self.cmd(&self.ctrl.power_cmd(true))?;
        if self.ctrl == Controller::Ssd1306 {
            // Page addressing. The power-on default, but the panel keeps the
            // mode across an MCU reset (e.g. after flashing), so set it.
            self.cmd(&[0x20, 0x02])?;
        }
        self.cmd(&[0xDA, 0x12])?; // COM pins: alternative, no L/R remap
        self.cmd(&[0xA1])?; // segment remap
        self.cmd(&[0xC8])?; // COM scan direction reversed
        self.set_brightness(false)?;
        self.cmd(&[0xDB, 0x40])?; // VCOMH deselect level
        self.cmd(&[0xA4])?; // display follows RAM
        self.cmd(&[0xA6])?; // not inverted
        if self.ctrl == Controller::Ssd1306 {
            self.cmd(&[0x2E])?; // scroll off (SSD1306-only command)
        }
        self.cmd(&[0xAF]) // display on
    }

    fn cmd(&mut self, bytes: &[u8]) -> Result<(), Error> {
        let mut out = [CTRL_CMD; 4];
        out[1..=bytes.len()].copy_from_slice(bytes);
        self.i2c.write(ADDR, &out[..=bytes.len()])
    }

    pub fn clear_buffer(&mut self) {
        self.buf.fill(0);
    }

    /// Send the whole framebuffer, one page at a time.
    pub fn flush(&mut self) -> Result<(), Error> {
        let col = self.ctrl.col_offset();
        let mut out = [CTRL_DATA; WIDTH + 1];
        for page in 0..PAGES {
            self.cmd(&[0xB0 | page as u8, col & 0x0F, 0x10 | (col >> 4)])?;
            out[1..].copy_from_slice(&self.buf[page * WIDTH..(page + 1) * WIDTH]);
            self.i2c.write(ADDR, &out)?;
        }
        Ok(())
    }

    pub fn set_display_on(&mut self, on: bool) -> Result<(), Error> {
        self.cmd(&[0xAE | on as u8])
    }

    /// Turn the panel's internal supply (charge pump / DC-DC) on or off.
    pub fn set_power(&mut self, on: bool) -> Result<(), Error> {
        let cmd = self.ctrl.power_cmd(on);
        self.cmd(&cmd)
    }

    pub fn set_invert(&mut self, invert: bool) -> Result<(), Error> {
        self.cmd(&[0xA6 | invert as u8])
    }

    pub fn set_brightness(&mut self, dimmed: bool) -> Result<(), Error> {
        let (precharge, contrast) = if dimmed { DIMMEST } else { NORMAL };
        self.cmd(&[0xD9, precharge])?;
        self.cmd(&[0x81, contrast])
    }
}

/// Tell the controllers apart by their status register: write a command
/// control byte, then read one byte back. The low nibble is the ID field.
/// Re-read until two reads agree (at most 4 reads). Same method Meshtastic
/// uses. Returns the controller and the raw status byte; anything unreadable
/// or unrecognised is treated as an SSD1306.
fn detect(i2c: &mut I2c<'static, Blocking>) -> (Controller, u8) {
    let mut prev = None;
    let mut status = 0xFF;
    for _ in 0..4 {
        let mut b = [0u8];
        if i2c.write(ADDR, &[CTRL_CMD]).is_err() || i2c.read(ADDR, &mut b).is_err() {
            return (Controller::Ssd1306, 0xFF);
        }
        status = b[0];
        if prev == Some(status) {
            break;
        }
        prev = Some(status);
    }
    let ctrl = match status & 0x0F {
        0x00 | 0x08 => Controller::Sh1106,
        _ => Controller::Ssd1306,
    };
    (ctrl, status)
}

impl OriginDimensions for Oled {
    fn size(&self) -> Size {
        Size::new(WIDTH as u32, HEIGHT as u32)
    }
}

impl DrawTarget for Oled {
    type Color = BinaryColor;
    type Error = Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        for Pixel(p, c) in pixels {
            if p.x < 0 || p.y < 0 || p.x >= WIDTH as i32 || p.y >= HEIGHT as i32 {
                continue;
            }
            let (x, y) = (p.x as usize, p.y as usize);
            let idx = (y / 8) * WIDTH + x;
            let mask = 1u8 << (y % 8);
            if c.is_on() {
                self.buf[idx] |= mask;
            } else {
                self.buf[idx] &= !mask;
            }
        }
        Ok(())
    }
}
