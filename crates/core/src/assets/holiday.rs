//! Holiday decorations and seasonal effects (see `crate::holidays`).
//!
//! The pumpkins, the winter tree and its gifts are the real art. Everything
//! else here is still PLACEHOLDER ART: rough stand-ins until the real sprites are drawn.
//! Replace freely; only the names and frame layouts (documented on each)
//! are relied on.

use crate::{
    holiday_decor::{Insert, Look},
    render::Sprite,
};

// The winter tree, built up from its parts when compiling: a star on top,
// eight tiers of the same side piece stepping out to either side, a
// zig-zag hem, the stand and a line of floor under it. Baubles hang on it, and its
// lights twinkle between two frames.

const TREE_TOP: &[u8] = &[0xa0, 0x40, 0xe0, 0x40]; // 3x4
const TREE_HEM: &[u8] = &[0x1c, 0xe0]; // 6x2, the left half's
const TREE_SIDE: &[u8] = &[0x08, 0x08, 0x10, 0x20, 0x40, 0xc0]; // 5x6, a left tier
const TREE_STAND: &[u8] = &[0x22, 0x00, 0x22, 0x00, 0x63, 0x00, 0xff, 0x80]; // 9x4
const ORNAMENT: &[u8] = &[0x40, 0xa0, 0x40]; // 3x3

const TREE_TIERS: usize = 8;
/// Its middle column: each tier steps out 2 more.
const TREE_MID: usize = 4 + 2 * (TREE_TIERS - 1);
const TREE_W: usize = 2 * TREE_MID + 1;
/// The hem's top row, the bottom tier's last.
const TREE_HEM_Y: usize = 1 + 6 * TREE_TIERS;
/// The hem's two rows (the stand's first alongside its second), the rest
/// of the stand and the floor line.
const TREE_H: usize = TREE_HEM_Y + 6;
const TREE_STRIDE: usize = TREE_W.div_ceil(8);
const TREE_LEN: usize = TREE_STRIDE * TREE_H;
/// Top-left of each bauble.
const TREE_BAUBLES: &[(usize, usize)] = &[
    (17, 11), (15, 16), (19, 19), (14, 23), (20, 26), (11, 29), (16, 32), (23, 32),
    (20, 39), (9, 41), (27, 42), (15, 45), (24, 46), (5, 46),
];
/// The lights lit on each frame: they take turns.
const TREE_LIGHTS: [&[(usize, usize)]; 2] = [
    &[(18, 8), (20, 15), (15, 21), (24, 24), (20, 30), (11, 35), (27, 35), (15, 40), (21, 43), (28, 46), (10, 47)],
    &[(16, 14), (22, 18), (18, 24), (13, 27), (26, 30), (15, 30), (21, 35), (25, 39), (13, 42), (7, 44), (20, 47), (30, 47)],
];

const fn set(mut buf: [u8; TREE_LEN], x: usize, y: usize) -> [u8; TREE_LEN] {
    buf[y * TREE_STRIDE + x / 8] |= 0x80 >> (x % 8);
    buf
}

/// `part` (`w` x `h`) drawn onto `buf` with its top-left at (`x`, `y`),
/// mirrored left to right if `mirror`.
const fn stamp(mut buf: [u8; TREE_LEN], part: &[u8], w: usize, h: usize, x: usize, y: usize, mirror: bool) -> [u8; TREE_LEN] {
    let stride = w.div_ceil(8);
    let mut r = 0;
    while r < h {
        let mut c = 0;
        while c < w {
            if part[r * stride + c / 8] & (0x80 >> (c % 8)) != 0 {
                let dx = if mirror { w - 1 - c } else { c };
                buf = set(buf, x + dx, y + r);
            }
            c += 1;
        }
        r += 1;
    }
    buf
}

const fn hline(mut buf: [u8; TREE_LEN], x0: usize, x1: usize, y: usize) -> [u8; TREE_LEN] {
    let mut x = x0;
    while x <= x1 {
        buf = set(buf, x, y);
        x += 1;
    }
    buf
}

const fn tree_outline() -> [u8; TREE_LEN] {
    let mut buf = stamp([0; TREE_LEN], TREE_TOP, 3, 4, TREE_MID - 1, 0, false);
    let mut i = 0;
    while i < TREE_TIERS {
        buf = stamp(buf, TREE_SIDE, 5, 6, TREE_MID - 4 - 2 * i, 2 + 6 * i, false);
        buf = stamp(buf, TREE_SIDE, 5, 6, TREE_MID + 2 * i, 2 + 6 * i, true);
        i += 1;
    }
    // Three hem pieces a side, from the tips of the bottom tier in to the
    // middle, where the last two meet over the trunk.
    let mut k = 0;
    while k < 3 {
        let x = 1 + 6 * k;
        buf = stamp(buf, TREE_HEM, 6, 2, x, TREE_HEM_Y, false);
        buf = stamp(buf, TREE_HEM, 6, 2, TREE_W - 6 - x, TREE_HEM_Y, true);
        k += 1;
    }
    buf = stamp(buf, TREE_STAND, 9, 4, TREE_MID - 4, TREE_HEM_Y + 1, false);
    // The floor it stands on.
    buf = hline(buf, TREE_MID - 11, TREE_MID + 11, TREE_H - 1);
    let mut b = 0;
    while b < TREE_BAUBLES.len() {
        buf = stamp(buf, ORNAMENT, 3, 3, TREE_BAUBLES[b].0, TREE_BAUBLES[b].1, false);
        b += 1;
    }
    buf
}

const fn tree_frame(lights: &[(usize, usize)]) -> [u8; TREE_LEN] {
    let mut buf = tree_outline();
    let mut i = 0;
    while i < lights.len() {
        buf = set(buf, lights[i].0, lights[i].1);
        i += 1;
    }
    buf
}

/// A fill for the `w`-wide sprite `bits`: solid from the left edge of each
/// row to its right, from row `top` down.
const fn span_fill<const N: usize>(bits: &[u8; N], w: usize, top: usize) -> [u8; N] {
    const fn on<const N: usize>(bits: &[u8; N], stride: usize, x: usize, y: usize) -> bool {
        bits[y * stride + x / 8] & (0x80 >> (x % 8)) != 0
    }
    let stride = w.div_ceil(8);
    let mut buf = [0; N];
    let mut y = top;
    while y < N / stride {
        let mut x0 = 0;
        while x0 < w && !on(bits, stride, x0, y) {
            x0 += 1;
        }
        let mut x1 = w;
        while x1 > x0 && !on(bits, stride, x1 - 1, y) {
            x1 -= 1;
        }
        while x0 < x1 {
            buf[y * stride + x0 / 8] |= 0x80 >> (x0 % 8);
            x0 += 1;
        }
        y += 1;
    }
    buf
}

const TREE_FRAME_0: [u8; TREE_LEN] = tree_frame(TREE_LIGHTS[0]);
const TREE_FRAME_1: [u8; TREE_LEN] = tree_frame(TREE_LIGHTS[1]);
/// The side pieces' masks and the branches between them, the stand and
/// the line.
const TREE_FILL: [u8; TREE_LEN] = span_fill(&tree_outline(), TREE_W, 0);
/// Frames cycle so the lights twinkle; one fill serves both.
pub static WINTER_TREE: Sprite = Sprite {
    width: TREE_W as u16,
    height: TREE_H as u16,
    frames: &[&TREE_FRAME_0, &TREE_FRAME_1],
    fill_frames: Some(&[&TREE_FILL]),
};

// Gifts under the tree. Each is masked with a rectangle from the top of its
// box down, so its bow stays see-through; it can sit inside the box's edges,
// which draw anyway.

/// A `w`-wide, `N`-byte fill: columns `x0..=x1`, from row `top` down.
const fn rect_fill<const N: usize>(w: usize, x0: usize, x1: usize, top: usize) -> [u8; N] {
    let stride = w.div_ceil(8);
    let mut buf = [0; N];
    let mut y = top;
    while y < N / stride {
        let mut x = x0;
        while x <= x1 {
            buf[y * stride + x / 8] |= 0x80 >> (x % 8);
            x += 1;
        }
        y += 1;
    }
    buf
}

const GIFT_1_BITS: [u8; 22] = [
    0x12, 0x00, 0x2d, 0x00, 0xff, 0xc0, 0x8c, 0x40, 0x8c, 0x40, 0xff, 0xc0, 0x4c, 0x80, 0x4c, 0x80,
    0x4c, 0x80, 0x4c, 0x80, 0x7f, 0x80,
];
const GIFT_1_FILL: [u8; 22] = rect_fill(10, 1, 8, 2);
pub static GIFT_1: Sprite = Sprite { width: 10, height: 11, frames: &[&GIFT_1_BITS], fill_frames: Some(&[&GIFT_1_FILL]) };

const GIFT_2_BITS: [u8; 18] = [
    0xff, 0x80, 0x88, 0x80, 0xff, 0x80, 0x88, 0x80, 0xaa, 0x80, 0x88, 0x80, 0xaa, 0x80, 0x88, 0x80,
    0xff, 0x80,
];
const GIFT_2_FILL: [u8; 18] = rect_fill(9, 0, 8, 0);
pub static GIFT_2: Sprite = Sprite { width: 9, height: 9, frames: &[&GIFT_2_BITS], fill_frames: Some(&[&GIFT_2_FILL]) };

const GIFT_3_BITS: [u8; 16] = [0x0d, 0x80, 0x12, 0x40, 0xff, 0xf8, 0x82, 0x08, 0xff, 0xf8, 0xaa, 0xa8, 0xd7, 0x58, 0xff, 0xf8];
const GIFT_3_FILL: [u8; 16] = rect_fill(13, 0, 12, 2);
pub static GIFT_3: Sprite = Sprite { width: 13, height: 8, frames: &[&GIFT_3_BITS], fill_frames: Some(&[&GIFT_3_FILL]) };

const GIFT_4_BITS: [u8; 9] = [0x44, 0x28, 0x10, 0xfe, 0x92, 0xfe, 0x92, 0x92, 0xfe];
const GIFT_4_FILL: [u8; 9] = rect_fill(7, 0, 6, 3);
pub static GIFT_4: Sprite = Sprite { width: 7, height: 9, frames: &[&GIFT_4_BITS], fill_frames: Some(&[&GIFT_4_FILL]) };

const GIFT_5_BITS: [u8; 18] = [
    0x21, 0x00, 0x12, 0x00, 0x7f, 0x80, 0x8c, 0x40, 0x8c, 0x40, 0xff, 0xc0, 0x8c, 0x40, 0x8c, 0x40,
    0xff, 0xc0,
];
const GIFT_5_FILL: [u8; 18] = rect_fill(10, 1, 8, 2);
pub static GIFT_5: Sprite = Sprite { width: 10, height: 9, frames: &[&GIFT_5_BITS], fill_frames: Some(&[&GIFT_5_FILL]) };

/// A leaf turning, 4x4, about 25 degrees a frame from lying nearly flat
/// (sloping down to the right) round to standing up (sloping up to the
/// right). Mirrored, frames 2, 1 and 0 carry on round to lying flat
/// again, sloping up: seven steps to half a turn, which brings it back
/// to how it started. See [`leaf_frame`]. Flat frames lie on row 2.
const LEAF_FRAMES: &[&[u8]] = &[
    &[0b0000_0000, 0b1110_0000, 0b0111_0000, 0b0000_0000],
    &[0b1100_0000, 0b0110_0000, 0b0011_0000, 0b0000_0000],
    &[0b1000_0000, 0b1100_0000, 0b0110_0000, 0b0010_0000],
    &[0b0010_0000, 0b0110_0000, 0b0110_0000, 0b0100_0000],
];
pub static LEAF: Sprite = Sprite { width: 4, height: 4, frames: LEAF_FRAMES, fill_frames: None };
/// Steps in a leaf's half turn.
pub const LEAF_TURN: usize = 7;

/// The `LEAF` frame, and whether it's mirrored, for turn step `step` (0
/// to `LEAF_TURN - 1`). Mirroring costs nothing to draw, so the last three
/// steps reuse frames rather than storing them.
pub const fn leaf_frame(step: usize) -> (usize, bool) {
    match step {
        0..=3 => (step, false),
        _ => (LEAF_TURN - 1 - step, true),
    }
}

/// A heap of fallen leaves in the backyard, for the cat to dive into (the
/// user's art). It grows small, medium, large through the fall-leaves days
/// and lies scattered for a while after the cat dives in. Each stage is its
/// own size, standing on its bottom row, centred on the pile's spot.
/// Early in the fall-leaves days. 20x8.
pub static LEAF_PILE_SMALL: Sprite = Sprite { width: 20, height: 8, frames: &[b"\x00\xd0\x00\x05\x20\x00\x0a\x1b\x40\x48\x84\x80\x33\x31\x00\x40\x08\xd0\x28\x62\x20\xc7\x19\x90"], fill_frames: Some(&[b"\x00\xd0\x00\x05\xe0\x00\x0f\xfb\x40\x4f\xff\x80\x3f\xff\x00\x7f\xff\xd0\x3f\xff\xe0\xff\xff\xf0"]) };
/// Partway through. 27x10.
pub static LEAF_PILE_MEDIUM: Sprite = Sprite { width: 27, height: 10, frames: &[b"\x01\x2c\xd0\x00\x02\xd3\x20\x00\x14\x24\x59\x00\x09\x98\x06\x00\x08\x23\x21\xa0\x56\x88\xc4\x40\x20\x34\x18\x80\x4c\x89\x82\x40\x91\x22\x12\x20\xa6\x5d\xed\xc0"], fill_frames: Some(&[b"\x01\x2c\xd0\x00\x03\xff\xe0\x00\x17\xff\xf9\x00\x0f\xff\xfe\x00\x0f\xff\xff\xa0\x5f\xff\xff\xc0\x3f\xff\xff\x80\x7f\xff\xff\xc0\xff\xff\xff\xe0\xff\xdd\xed\xc0"]) };
/// At its biggest. 40x16.
pub static LEAF_PILE_LARGE: Sprite = Sprite { width: 40, height: 16, frames: &[b"\x00\x02\x84\x00\x00\x00\x11\x4a\x00\x00\x00\x0d\x2a\x66\x00\x00\x12\x11\x98\x00\x00\x10\x60\x25\x00\x02\xcb\x06\xc2\x00\x01\x28\x90\x14\xa0\x01\x12\x64\xa3\x40\x00\x84\x0b\x20\x40\x11\x63\x00\x8b\x34\x0d\x08\x64\x30\x48\xb2\xd0\x18\x83\x88\x40\x06\x83\x10\x52\x29\x11\x10\x4d\x0d\x26\x62\x65\x82\xd1\xd9\x9d\x9a\x7d\x2e"], fill_frames: Some(&[b"\x00\x02\x84\x00\x00\x00\x11\xce\x00\x00\x00\x0d\xee\x66\x00\x00\x1f\xff\xf8\x00\x00\x1f\xff\xfd\x00\x02\xcf\xff\xfe\x00\x01\xef\xff\xfc\xa0\x01\xff\xff\xff\xc0\x00\xff\xff\xff\xc0\x11\xff\xff\xff\xf4\x0d\xff\xff\xff\xf8\xbf\xff\xff\xff\xf8\x7f\xff\xff\xff\xf2\x3f\xff\xff\xff\xff\x3f\xff\xff\xfe\xff\xd9\x9d\x9a\x7d\x2e"]) };
/// Flattened by a dive. 44x6.
pub static LEAF_PILE_SCATTERED: Sprite = Sprite { width: 44, height: 6, frames: &[b"\x00\x00\x00\x00\x10\x40\x02\x00\x20\x00\x08\xa0\x64\x04\x50\x00\x95\x50\x9a\x43\x50\x00\x62\x20\x65\x24\x90\x68\x85\x20\x9a\xd5\x2c\x95\x59\x50"], fill_frames: Some(&[b"\x00\x00\x00\x00\x10\x40\x02\x00\x20\x00\x08\xe0\x64\x04\x70\x00\x9d\xf0\xfe\x43\x70\x00\x7f\xe0\x7f\x27\xf0\x68\xff\xe0\xff\xf7\xfc\xfd\xff\xf0"]) };
/// The heaped-up stages, smallest first.
pub static LEAF_PILE_SIZES: [&Sprite; 3] = [&LEAF_PILE_SMALL, &LEAF_PILE_MEDIUM, &LEAF_PILE_LARGE];
/// What the decorations make room for: the pile at its widest (scattered).
pub static LEAF_PILE_LOOK: Look = Look::plain(&LEAF_PILE_SCATTERED);

// Spring bloom flowers. Frames: bud (just the stem, head rows blank), open.
// Each stands on the grass row like a tuft (bottom row on the ground).

/// For the far-off backyard.
pub static BLOOM_FLOWER_1: Sprite = Sprite { width: 3, height: 5, frames: &[b"\x00\x00\x40\x40\x40", b"\x40\xa0\x40\x40\x40"], fill_frames: None };
pub static BLOOM_FLOWER_2: Sprite = Sprite { width: 5, height: 8, frames: &[b"\x00\x00\x20\x20\x60\x20\x30\x20", b"\x70\x88\x70\x20\x60\x20\x30\x20"], fill_frames: None };
pub static BLOOM_FLOWER_3: Sprite = Sprite { width: 5, height: 7, frames: &[b"\x00\x00\x20\x28\x28\xa8\xa8", b"\x40\x40\x20\x28\x28\xa8\xa8"], fill_frames: None };
pub static BLOOM_FLOWER_4: Sprite = Sprite { width: 5, height: 6, frames: &[b"\x00\x00\x20\x20\x20\x20", b"\xa8\x50\x20\x20\x20\x20"], fill_frames: None };
pub static BLOOM_FLOWER_5: Sprite = Sprite { width: 5, height: 7, frames: &[b"\x00\x00\x20\x50\x20\x20\x20", b"\xa8\x50\x20\x50\x20\x20\x20"], fill_frames: None };
/// The middle and front grass picks from these.
pub static BLOOM_FLOWERS_NEAR: [&Sprite; 4] = [&BLOOM_FLOWER_2, &BLOOM_FLOWER_3, &BLOOM_FLOWER_4, &BLOOM_FLOWER_5];

// --- Pumpkins -------------------------------------------------------------
//
// The bare pumpkins (the real art). What goes on their fronts, carvings or
// the uncarved look, is an insert drawn over the body (see
// `holiday_decor::Look`), so a few pumpkins and a few carvings make lots
// of jack-o'-lanterns.

/// The big, wide pumpkin. 32x29.
const PUMPKIN_LARGE_FRAMES: &[&[u8]] = &[b"\x00\x3c\x00\x00\x00\x7a\x00\x00\x00\x7d\x00\x00\x00\x1e\x80\x00\x00\x07\xc0\x00\x00\x1b\xfc\x00\x00\xe7\xe3\x00\x03\x40\x10\xc0\x04\x40\x09\x30\x0a\x80\x04\x88\x15\x00\x00\x44\x29\x00\x00\x24\x20\x00\x00\x02\x42\x00\x00\x0a\x40\x00\x00\x09\x80\x00\x00\x05\x80\x00\x00\x01\x80\x00\x00\x01\x80\x00\x00\x01\x80\x00\x00\x01\x80\x00\x00\x05\x80\x00\x00\x01\x40\x00\x00\x89\x49\x00\x00\x09\x40\x00\x01\x02\x24\x80\x01\x22\x10\x60\x02\x04\x08\x10\x0c\x08\x07\xef\xf3\xf0"];
const PUMPKIN_LARGE_FILL: &[&[u8]] = &[b"\x00\x3c\x00\x00\x00\x7e\x00\x00\x00\x7f\x00\x00\x00\x1f\x80\x00\x00\x07\xc0\x00\x00\x1f\xfc\x00\x00\xff\xff\x00\x03\xff\xff\xc0\x07\xff\xff\xf0\x0f\xff\xff\xf8\x1f\xff\xff\xfc\x3f\xff\xff\xfc\x3f\xff\xff\xfe\x7f\xff\xff\xfe\x7f\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\x7f\xff\xff\xff\x7f\xff\xff\xff\x7f\xff\xff\xfe\x3f\xff\xff\xfe\x1f\xff\xff\xfc\x0f\xff\xff\xf8\x07\xff\xff\xf0"];
pub static PUMPKIN_LARGE: Sprite = Sprite { width: 32, height: 29, frames: PUMPKIN_LARGE_FRAMES, fill_frames: Some(PUMPKIN_LARGE_FILL) };

/// The tall one, its stem to one side. 29x28.
const PUMPKIN_TALL_FRAMES: &[&[u8]] = &[b"\x00\x00\xc0\x00\x00\x01\x60\x00\x00\x02\xc0\x00\x00\x07\xc0\x00\x00\x1f\x80\x00\x00\x62\x60\x00\x01\xa2\x10\x00\x02\x44\x4c\x00\x04\x80\x22\x00\x08\x00\x11\x00\x10\x00\x08\x80\x20\x00\x00\x40\x20\x00\x00\x20\x40\x00\x00\x20\x40\x00\x00\x10\x40\x00\x00\x10\x80\x00\x00\x10\x80\x00\x00\x08\x80\x00\x00\x08\x80\x00\x00\x08\x80\x00\x00\x08\x80\x00\x00\x08\x80\x00\x00\x08\x82\x00\x01\x08\x42\x00\x01\x10\x41\x08\x02\x10\x21\x64\x04\x20\x1f\x9f\xff\xc0"];
const PUMPKIN_TALL_FILL: &[&[u8]] = &[b"\x00\x00\xc0\x00\x00\x01\xe0\x00\x00\x03\xc0\x00\x00\x07\xc0\x00\x00\x1f\x80\x00\x00\x7f\xe0\x00\x01\xff\xf0\x00\x03\xff\xfc\x00\x07\xff\xfe\x00\x0f\xff\xff\x00\x1f\xff\xff\x80\x3f\xff\xff\xc0\x3f\xff\xff\xe0\x7f\xff\xff\xe0\x7f\xff\xff\xf0\x7f\xff\xff\xf0\xff\xff\xff\xf0\xff\xff\xff\xf8\xff\xff\xff\xf8\xff\xff\xff\xf8\xff\xff\xff\xf8\xff\xff\xff\xf8\xff\xff\xff\xf8\xff\xff\xff\xf8\x7f\xff\xff\xf0\x7f\xff\xff\xf0\x3f\xff\xff\xe0\x1f\x9f\xff\xc0"];
pub static PUMPKIN_TALL: Sprite = Sprite { width: 29, height: 28, frames: PUMPKIN_TALL_FRAMES, fill_frames: Some(PUMPKIN_TALL_FILL) };

/// The little one. 20x18.
const PUMPKIN_SMALL_FRAMES: &[&[u8]] = &[b"\x03\x40\x00\x01\xa0\x00\x00\xf0\x00\x01\xf8\x00\x06\x26\x00\x1a\x23\x80\x20\x00\x40\x40\x00\x20\x40\x00\x20\x80\x00\x10\x80\x00\x10\x80\x00\x10\x80\x00\x10\x80\x00\x10\x80\x00\x10\x40\x00\x20\x32\x22\x40\x0f\xff\x80"];
const PUMPKIN_SMALL_FILL: &[&[u8]] = &[b"\x03\xc0\x00\x01\xe0\x00\x00\xf0\x00\x01\xf8\x00\x07\xfe\x00\x1f\xff\x80\x3f\xff\xc0\x7f\xff\xe0\x7f\xff\xe0\xff\xff\xf0\xff\xff\xf0\xff\xff\xf0\xff\xff\xf0\xff\xff\xf0\xff\xff\xf0\x7f\xff\xe0\x3f\xff\xc0\x0f\xff\x80"];
pub static PUMPKIN_SMALL: Sprite = Sprite { width: 20, height: 18, frames: PUMPKIN_SMALL_FRAMES, fill_frames: Some(PUMPKIN_SMALL_FILL) };

/// A tiny one for far away: out back, or on the window sill. 14x14. No
/// inserts: it's too small to carve.
const PUMPKIN_TINY_FRAMES: &[&[u8]] = &[b"\x1e\x00\x13\x00\x07\x80\x19\x60\x2a\x50\x42\x48\x50\x28\xa4\x04\x80\x14\xa4\x14\x90\x24\x42\x08\x29\x50\x1f\xe0"];
const PUMPKIN_TINY_FILL: &[&[u8]] = &[b"\x1e\x00\x13\x00\x07\x80\x1f\xe0\x3f\xf0\x7f\xf8\x7f\xf8\xff\xfc\xff\xfc\xff\xfc\xff\xfc\x7f\xf8\x3f\xf0\x1f\xe0"];
pub static PUMPKIN_TINY: Sprite = Sprite { width: 14, height: 14, frames: PUMPKIN_TINY_FRAMES, fill_frames: Some(PUMPKIN_TINY_FILL) };

// --- Pumpkin inserts ------------------------------------------------------
//
// Cropped to their art and placed on a body by the `at` offset in the
// pumpkin's Look. Carvings: frame 0 dark (day), 1 lit (night).
// The uncarved fronts are one frame, so they stay dark at night.

/// The large pumpkin's uncarved front: its middle ribs. 20x17.
const PUMPKIN_LARGE_UNCARVED_FRAMES: &[&[u8]] = &[b"\x02\x08\x00\x02\x00\x00\x04\x04\x40\x44\x04\x20\x44\x00\x20\x00\x00\x00\x04\x00\x00\x00\x00\x00\x80\x02\x10\x80\x00\x10\x84\x02\x00\x44\x02\x20\x44\x02\x20\x42\x04\x20\x02\x04\x00\x01\x08\x00\x00\x80\x00"];
pub static PUMPKIN_LARGE_UNCARVED: Sprite = Sprite { width: 20, height: 17, frames: PUMPKIN_LARGE_UNCARVED_FRAMES, fill_frames: None };

/// The tall pumpkin's uncarved front. 20x14.
const PUMPKIN_TALL_UNCARVED_FRAMES: &[&[u8]] = &[b"\x10\x80\x00\x11\x04\x00\x21\x00\x00\x21\x02\x20\x42\x02\x20\x42\x01\x10\x82\x00\x10\x82\x00\x10\x82\x00\x10\x81\x01\x10\x01\x01\x10\x41\x00\x00\x00\x82\x00\x00\x04\x00"];
pub static PUMPKIN_TALL_UNCARVED: Sprite = Sprite { width: 20, height: 14, frames: PUMPKIN_TALL_UNCARVED_FRAMES, fill_frames: None };

/// The small pumpkin's uncarved front. 12x10.
const PUMPKIN_SMALL_UNCARVED_FRAMES: &[&[u8]] = &[b"\x24\x40\x40\x20\x00\x10\x80\x10\x88\x10\x08\x10\x00\x00\x88\x00\x44\x10\x44\x10"];
pub static PUMPKIN_SMALL_UNCARVED: Sprite = Sprite { width: 12, height: 10, frames: PUMPKIN_SMALL_UNCARVED_FRAMES, fill_frames: None };

/// A small grinning face (fits the small pumpkin). 14x8.
const CARVING_FACE_SMALL_FRAMES: &[&[u8]] = &[b"\x38\x70\x24\x90\x18\x60\x00\x00\xf0\x3c\x4b\x48\x34\xb0\x0b\x40", b"\x38\x70\x3c\xf0\x1c\xe0\x00\x00\xf0\x3c\x7f\x78\x3f\xf0\x0b\xc0"];
pub static CARVING_FACE_SMALL: Sprite = Sprite { width: 14, height: 8, frames: CARVING_FACE_SMALL_FRAMES, fill_frames: None };

/// A big toothy grin (fits the large and tall pumpkins). 21x16.
const CARVING_FACE_GRIN_FRAMES: &[&[u8]] = &[b"\x02\x01\x00\x06\x02\x80\x0a\x02\x80\x0a\x02\x40\x11\x02\x40\x18\x84\x40\x87\x87\xc0\xe0\x00\x08\xa0\x00\x38\x58\xf8\xd0\x44\x8c\x90\x25\x05\x30\x12\x02\x40\x0e\x00\xc0\x03\xc7\x80\x00\x38\x00", b"\x02\x01\x00\x06\x03\x80\x0e\x03\x80\x0e\x03\xc0\x1f\x03\xc0\x1f\x87\xc0\x87\x87\xc0\xe0\x00\x08\xe0\x00\x38\x78\xf8\xf0\x7c\xfc\xf0\x3d\xfd\xf0\x1f\xff\xc0\x0f\xff\xc0\x03\xff\x80\x00\x38\x00"];
pub static CARVING_FACE_GRIN: Sprite = Sprite { width: 21, height: 16, frames: CARVING_FACE_GRIN_FRAMES, fill_frames: None };

/// A cat face, ears and whiskers (fits the large and tall pumpkins). 18x12.
const CARVING_CAT_FRAMES: &[&[u8]] = &[b"\x10\x02\x00\x18\x06\x00\x14\x0a\x00\x13\xf2\x00\x10\x02\x00\x10\x02\x00\xe0\x01\xc0\x10\x02\x00\x70\x03\x80\x08\x04\x00\x04\x08\x00\x03\xf0\x00", b"\x10\x02\x00\x18\x06\x00\x1c\x0e\x00\x1f\xfe\x00\x1f\xfe\x00\x1f\xfe\x00\xff\xff\xc0\x1f\xfe\x00\x7f\xff\x80\x0f\xfc\x00\x07\xf8\x00\x03\xf0\x00"];
pub static CARVING_CAT: Sprite = Sprite { width: 18, height: 12, frames: CARVING_CAT_FRAMES, fill_frames: None };

/// A wide, wavy grin under triangle eyes (fits the large and tall
/// pumpkins). 20x14.
const CARVING_FACE_WAVY_FRAMES: &[&[u8]] = &[b"\x08\x01\x00\x0c\x03\x00\x14\x02\x80\x12\x04\x80\x3f\x0f\xc0\x00\x00\x00\x01\xf8\x00\x80\x90\x10\xe0\x60\x70\x98\x01\x90\x47\x8e\x20\x20\x70\x40\x13\x06\x80\x0c\xf9\x00", b"\x08\x01\x00\x0c\x03\x00\x1c\x03\x80\x1e\x07\x80\x3f\x0f\xc0\x00\x00\x00\x01\xf8\x00\x80\xf0\x10\xe0\x60\x70\xf8\x01\xf0\x7f\x8f\xe0\x3f\x8f\xc0\x1c\xf9\x80\x0c\xf9\x00"];
pub static CARVING_FACE_WAVY: Sprite = Sprite { width: 20, height: 14, frames: CARVING_FACE_WAVY_FRAMES, fill_frames: None };

/// Just a pair of eyes (fits the large and tall pumpkins). 21x6.
const CARVING_EYES_FRAMES: &[&[u8]] = &[b"\x70\x00\x10\x90\x01\x98\x92\x02\x98\x53\x04\x90\x2b\x04\x40\x1e\x03\xc0", b"\x70\x00\x10\xf0\x01\x98\xf2\x03\x98\x73\x07\x90\x3b\x07\xc0\x1e\x03\xc0"];
pub static CARVING_EYES: Sprite = Sprite { width: 21, height: 6, frames: CARVING_EYES_FRAMES, fill_frames: None };

/// Big round eyes (fits the large and tall pumpkins). 22x8.
const CARVING_EYES_ROUND_FRAMES: &[&[u8]] = &[b"\x1c\x00\xf0\x2e\x03\xf8\x73\x05\x4c\x53\x06\xcc\xe2\x85\x8c\xa3\x06\x8c\x62\x03\x88\x30\x00\xc0", b"\x1c\x00\xf0\x3e\x03\xf8\x73\x07\xcc\x73\x07\xcc\xe3\x87\x8c\xe3\x07\x8c\x62\x03\x88\x30\x00\xc0"];
pub static CARVING_EYES_ROUND: Sprite = Sprite { width: 22, height: 8, frames: CARVING_EYES_ROUND_FRAMES, fill_frames: None };

/// A cat sitting in front of the moon (fits the large pumpkin only). 18x15.
const CARVING_CAT_MOON_FRAMES: &[&[u8]] = &[b"\x03\xf0\x00\x0d\xbc\x00\x31\x53\x00\x21\x08\x80\x41\x08\x80\x81\x08\x40\xb5\x10\x40\xca\x10\x40\x94\x1a\xc0\xa8\x15\x40\xb8\x1a\x80\x98\x1f\x00\x40\x40\x00\x00\x00\x00\x07\xe0\x00", b"\x03\xf0\x00\x0f\xfc\x00\x3f\x5f\x00\x7f\x0f\x80\x7f\x0f\x80\xff\x0f\xc0\xff\x1f\xc0\xce\x1f\xc0\x9c\x1f\xc0\xb8\x1f\xc0\xb8\x1f\x80\x98\x1f\x00\x40\x40\x00\x00\x00\x00\x07\xe0\x00"];
pub static CARVING_CAT_MOON: Sprite = Sprite { width: 18, height: 15, frames: CARVING_CAT_MOON_FRAMES, fill_frames: None };

/// Tall oval eyes over a lopsided grin (fits the large and tall pumpkins).
/// 16x14.
const CARVING_FACE_LOPSIDED_FRAMES: &[&[u8]] = &[b"\x0c\x10\x14\x28\x12\x24\x12\x24\x12\x24\x0c\x18\x00\x00\xc1\xf3\xb9\x0d\x89\x01\x85\x42\x42\xa2\x20\x94\x1f\x98", b"\x0c\x10\x1c\x38\x1e\x3c\x1e\x3c\x1e\x3c\x0c\x18\x00\x00\xc1\xf3\xf9\xff\xf9\xff\xfd\xfe\x7f\xbe\x3f\x9c\x1f\x98"];
pub static CARVING_FACE_LOPSIDED: Sprite = Sprite { width: 16, height: 14, frames: CARVING_FACE_LOPSIDED_FRAMES, fill_frames: None };

/// A wide grin under slanted eyes (fits the small pumpkin). 13x8. Only the
/// lit art, so it looks the same by day and night.
const CARVING_FACE_SLANT_FRAMES: &[&[u8]] = &[b"\x10\x20\x38\x70\x1c\xe0\x00\x08\x80\x38\xe3\xf0\x7f\xe0\x3f\xc0"];
pub static CARVING_FACE_SLANT: Sprite = Sprite { width: 13, height: 8, frames: CARVING_FACE_SLANT_FRAMES, fill_frames: None };

/// A big round carving filling the front (fits the large pumpkin only).
/// 20x16.
const CARVING_ROUND_FRAMES: &[&[u8]] = &[b"\x03\xf8\x00\x04\x0e\x00\x09\xe5\x00\x12\xb6\x80\x35\xeb\x40\x56\x17\xe0\x70\x0d\xb0\xd0\x05\xb0\xa8\x00\x30\xd8\x00\x10\xa8\x40\x10\xd0\x60\x30\x52\xa1\xe0\x64\xe2\xa0\x2c\xa9\xc0\x05\xe4\x00", b"\x03\xf8\x00\x04\x0e\x00\x09\xe7\x00\x13\xf7\x80\x37\xff\xc0\x76\x1f\xe0\x70\x0d\xb0\xf0\x05\xb0\xf8\x00\x30\xf8\x01\x50\xf8\x40\x10\xf0\x60\x30\x72\xe1\xe0\x64\xe3\xe0\x2c\xe9\xc0\x05\xe4\x00"];
pub static CARVING_ROUND: Sprite = Sprite { width: 20, height: 16, frames: CARVING_ROUND_FRAMES, fill_frames: None };

/// Angry slanted brows over a wiggly grin (fits the small pumpkin). 12x7.
/// Only the lit art, so it looks the same by day and night.
const CARVING_FACE_ANGRY_FRAMES: &[&[u8]] = &[b"\xe0\x70\x70\xe0\x39\xc0\x00\x00\xc0\x30\x6f\x60\x19\x80"];
pub static CARVING_FACE_ANGRY: Sprite = Sprite { width: 12, height: 7, frames: CARVING_FACE_ANGRY_FRAMES, fill_frames: None };

// --- Looks -----------------------------------------------------------------

/// Each pumpkin with the inserts that fit it; the year's seed picks one.
/// A carving that fits several pumpkins is listed on each, with its own
/// offset there.
pub static PUMPKIN_LARGE_LOOK: Look = Look { body: &PUMPKIN_LARGE, inserts: &[
    Insert { sprite: &PUMPKIN_LARGE_UNCARVED, at: (4, 9) },
    Insert { sprite: &CARVING_FACE_GRIN, at: (5, 9) },
    Insert { sprite: &CARVING_CAT, at: (7, 12) },
    Insert { sprite: &CARVING_FACE_WAVY, at: (6, 10) },
    Insert { sprite: &CARVING_EYES, at: (5, 14) },
    Insert { sprite: &CARVING_EYES_ROUND, at: (5, 14) },
    Insert { sprite: &CARVING_CAT_MOON, at: (7, 10) },
    Insert { sprite: &CARVING_FACE_LOPSIDED, at: (8, 11) },
    Insert { sprite: &CARVING_ROUND, at: (6, 9) },
], flips: true };
pub static PUMPKIN_TALL_LOOK: Look = Look { body: &PUMPKIN_TALL, inserts: &[
    Insert { sprite: &PUMPKIN_TALL_UNCARVED, at: (5, 11) },
    Insert { sprite: &CARVING_FACE_GRIN, at: (4, 10) },
    Insert { sprite: &CARVING_CAT, at: (5, 13) },
    Insert { sprite: &CARVING_FACE_WAVY, at: (5, 10) },
    Insert { sprite: &CARVING_EYES, at: (4, 14) },
    Insert { sprite: &CARVING_EYES_ROUND, at: (4, 14) },
    Insert { sprite: &CARVING_FACE_LOPSIDED, at: (6, 11) },
], flips: true };
pub static PUMPKIN_SMALL_LOOK: Look = Look { body: &PUMPKIN_SMALL, inserts: &[
    Insert { sprite: &PUMPKIN_SMALL_UNCARVED, at: (5, 6) },
    Insert { sprite: &CARVING_FACE_SMALL, at: (3, 8) },
    Insert { sprite: &CARVING_FACE_SLANT, at: (3, 8) },
    Insert { sprite: &CARVING_FACE_ANGRY, at: (4, 8) },
], flips: true };

pub static PUMPKIN_TINY_LOOK: Look = Look { body: &PUMPKIN_TINY, inserts: &[], flips: true };

pub static WINTER_TREE_LOOK: Look = Look::plain(&WINTER_TREE);
pub static GIFT_1_LOOK: Look = Look { body: &GIFT_1, inserts: &[], flips: true };
pub static GIFT_2_LOOK: Look = Look { body: &GIFT_2, inserts: &[], flips: true };
pub static GIFT_3_LOOK: Look = Look { body: &GIFT_3, inserts: &[], flips: true };
pub static GIFT_4_LOOK: Look = Look { body: &GIFT_4, inserts: &[], flips: true };
pub static GIFT_5_LOOK: Look = Look { body: &GIFT_5, inserts: &[], flips: true };
/// Every gift, for a decoration to pick one of.
pub static GIFTS: [&Look; 5] = [&GIFT_1_LOOK, &GIFT_2_LOOK, &GIFT_3_LOOK, &GIFT_4_LOOK, &GIFT_5_LOOK];
