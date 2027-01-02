use crate::{
    character::{AccessoryView, CharBody, CharHead, CharPart, CharTail, Mount, NeckFit, Play, Pose},
    render::Sprite,
};

const BODY_BACKSIDE_SITTING_FRAMES: &[&[u8]] = &[
    b"\x00\x28\x00\x00\x52\x00\x00\x04\x00\x00\x04\x00\x00\x02\x00\x00\x02\x00\x10\x01\x00\x10\x01\x00\x10\x00\x80\x10\x00\x80\x20\x00\x40\x20\x00\x20\x20\x00\x10\x40\x00\x08\x20\x00\x04\x40\x00\x04\x20\x00\x02\x22\x00\x02\x21\x00\x01\x11\x00\x01\x12\x00\x01\x62\x00\x01\x82\x00\x01\x82\x00\x02\x7d\xff\xfc",
];

const BODY_BACKSIDE_SITTING_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x28\x00\x00\xfe\x00\x01\xfc\x00\x03\xfc\x00\x07\xfe\x00\x0f\xfe\x00\x1f\xff\x00\x1f\xff\x00\x1f\xff\x80\x1f\xff\x80\x3f\xff\xc0\x3f\xff\xe0\x3f\xff\xf0\x7f\xff\xf8\x3f\xff\xfc\x7f\xff\xfc\x3f\xff\xfe\x3f\xff\xfe\x3f\xff\xff\x1f\xff\xff\x1f\xff\xff\x7f\xff\xff\xff\xff\xff\xff\xff\xfe\x7d\xff\xfc",
];

pub static BODY_BACKSIDE_SITTING: CharBody = CharBody {
    sprite: Sprite {
        width: 24,
        height: 25,
        frames: BODY_BACKSIDE_SITTING_FRAMES,
        fill_frames: Some(BODY_BACKSIDE_SITTING_FILL_FRAMES),
    },
    anchor_x: 12,
    anchor_y: 25,
    head_x: 10,
    head_y: 6,
    tail_x: 20,
    tail_y: 21,
    speed: 1.0,
    extra_frames: 0,
    drips: &[(4, 9), (20, 14), (8, 18)],
};

const BODY_BACK_SITTING_FRAMES: &[&[u8]] = &[
    b"\x04\x04\x00\x04\x04\x00\x08\x02\x00\x08\x02\x00\x08\x02\x00\x10\x01\x00\x10\x01\x00\x20\x00\x80\x20\x00\x80\x20\x00\x80\x20\x00\x80\x20\x00\x80\x20\x00\x80\x20\x00\x80\x40\x00\x40\x40\x00\x40\x40\x00\x40\x88\x02\x20\x77\xfd\xc0",
];

const BODY_BACK_SITTING_FILL_FRAMES: &[&[u8]] = &[
    b"\x07\xfc\x00\x07\xfc\x00\x0f\xfe\x00\x0f\xfe\x00\x0f\xfe\x00\x1f\xff\x00\x1f\xff\x00\x3f\xff\x80\x3f\xff\x80\x3f\xff\x80\x3f\xff\x80\x3f\xff\x80\x3f\xff\x80\x3f\xff\x80\x7f\xff\xc0\x7f\xff\xc0\x7f\xff\xc0\xff\xff\xe0\x77\xfd\xc0",
];

pub static BODY_BACK_SITTING: CharBody = CharBody {
    sprite: Sprite {
        width: 19,
        height: 19,
        frames: BODY_BACK_SITTING_FRAMES,
        fill_frames: Some(BODY_BACK_SITTING_FILL_FRAMES),
    },
    anchor_x: 9,
    anchor_y: 19,
    head_x: 9,
    head_y: 0,
    tail_x: 15,
    tail_y: 14,
    speed: 1.0,
    extra_frames: 0,
    drips: &[(3, 8), (15, 8)],
};

const BODY_FRONT_SITTING_FRAMES: &[&[u8]] = &[
    b"\x04\x10\x00\x08\x08\x00\x10\x04\x00\x10\x04\x00\x20\x02\x00\x20\x02\x00\x40\x01\x00\x40\x01\x00\x40\x01\x00\x40\x00\x00\x80\x00\x00\x80\x00\x00\x80\x00\x00\x80\x00\x80\x80\x00\x80\x60\x03\x00\x10\x84\x00\x0f\x78\x00",
];

const BODY_FRONT_SITTING_FILL_FRAMES: &[&[u8]] = &[
    b"\x07\xf0\x00\x0f\xf8\x00\x1f\xfc\x00\x1f\xfc\x00\x3f\xfe\x00\x3f\xfe\x00\x7f\xff\x00\x7f\xff\x00\x7f\xff\x00\x7f\xff\x00\xff\xff\x80\xff\xff\x80\xff\xff\x80\xff\xff\x80\xff\xff\x80\x7f\xff\x00\x1f\xfc\x00\x0f\x78\x00",
];

pub static BODY_FRONT_SITTING: CharBody = CharBody {
    sprite: Sprite {
        width: 17,
        height: 18,
        frames: BODY_FRONT_SITTING_FRAMES,
        fill_frames: Some(BODY_FRONT_SITTING_FILL_FRAMES),
    },
    anchor_x: 9,
    anchor_y: 18,
    head_x: 9,
    head_y: 0,
    tail_x: 16,
    tail_y: 11,
    speed: 1.0,
    extra_frames: 0,
    drips: &[(2, 7), (14, 7)],
};

const BODY_FRONT_SQUAT_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x01\xf8\x00\x00\x00\x06\x07\xc0\x00\x00\x08\x00\x00\x00\x00\x10\x00\x00\x00\x00\x20\x00\x00\x00\x00\x40\x00\x00\x00\x00\x80\x00\x40\x00\x00\x00\x00\x40\x00\x00\x00\x00\x20\x00\x00\x00\x00\x10\x00\x00\x00\x00\x10\x00\x00\x00\x00\x08\x00\x00\x00\x00\x08\x04\x00\x00\x00\x08\x08\x00\x00\x00\x04\x10\x00\x00\x08\x04\x10\x00\x00\x94\x04\x20\x30\x07\x12\x04\x20\xc8\x1a\x11\x04\x41\x04\x22\x20\x84\x82\x04\x22\x20\x84\x84\x08\x44\x21\x08\x78\x07\x83\xc0\xf0",
];

const BODY_FRONT_SQUAT_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x01\xf8\x00\x00\x00\x07\xff\xc0\x00\x00\x0f\xff\xc0\x00\x00\x1f\xff\xc0\x00\x00\x3f\xff\xc0\x00\x00\x7f\xff\xc0\x00\x00\xff\xff\xc0\x00\x01\xff\xff\xc0\x00\x07\xff\xff\xe0\x00\x0f\xff\xff\xf0\x00\x3f\xff\xff\xf0\x00\x7f\xff\xff\xf8\x01\xff\xff\xff\xf8\x07\xff\xff\xff\xf8\x0f\xff\xff\xff\xfc\x1f\xff\xff\xff\xfc\x1f\xff\xff\xf7\xfc\x3f\xff\xff\xf3\xfc\x3f\xcf\xfb\xf1\xfc\x7f\x07\xe3\xe0\xfc\xfe\x07\xe3\xe0\xfc\xfc\x0f\xc7\xe1\xf8\x78\x07\x83\xc0\xf0",
];

pub static BODY_FRONT_SQUAT: CharBody = CharBody {
    sprite: Sprite {
        width: 38,
        height: 23,
        frames: BODY_FRONT_SQUAT_FRAMES,
        fill_frames: Some(BODY_FRONT_SQUAT_FILL_FRAMES),
    },
    anchor_x: 18,
    anchor_y: 23,
    head_x: 8,
    head_y: 16,
    tail_x: 33,
    tail_y: 4,
    speed: 1.0,
    extra_frames: 0,
    drips: &[(10, 18), (28, 16), (33, 9)],
};

const BODY_SIDE_ARCH_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x3f\xe0\x00\x01\xc0\x1c\x00\x02\x00\x03\x00\x04\x00\x00\xe0\x00\x00\x00\x10\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x80\x00\x00\x00\x80\x00\x00\x10\x40\x00\x00\x20\x40\x00\x00\x20\x20\x07\x80\x20\x10\x08\x40\x40\x10\x10\x20\x40\x08\x10\x10\x40\x08\x10\x10\x80\x04\x10\x10\x80\x04\x10\x20\x80\x02\x10\x21\x00\x02\x10\x41\x00\x02\x10\x41\x00\x02\x10\x41\x00\x04\x10\x82\x00\x03\xe0\x7c\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x0f\xf0\x00\x00\x30\x0c\x00\x00\xc0\x03\x00\x01\x00\x00\x80\x02\x00\x00\x40\x04\x00\x00\x20\x00\x00\x00\x10\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x80\x00\x00\x00\x80\x00\x00\x10\x40\x07\x80\x20\x40\x08\x40\x20\x20\x10\x20\x20\x10\x10\x20\x40\x10\x10\x20\x40\x08\x10\x10\x40\x08\x10\x10\x80\x04\x10\x10\x80\x04\x10\x20\x80\x02\x10\x21\x00\x02\x10\x41\x00\x02\x10\x41\x00\x02\x10\x41\x00\x04\x10\x82\x00\x03\xe0\x7c\x00",
    b"\x00\x00\x00\x00\x00\x01\xf0\x00\x00\x0e\x0c\x00\x00\x10\x02\x00\x00\x20\x01\x00\x00\x40\x00\x80\x00\x80\x00\x80\x01\x00\x00\x40\x02\x00\x00\x40\x02\x00\x00\x20\x04\x00\x00\x20\x00\x00\x00\x10\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x80\x07\x00\x00\x80\x08\x80\x10\x40\x08\x40\x20\x40\x10\x40\x20\x20\x10\x20\x20\x10\x10\x20\x40\x10\x10\x20\x40\x08\x10\x10\x40\x08\x10\x10\x80\x04\x10\x10\x80\x04\x10\x20\x80\x02\x10\x21\x00\x02\x10\x41\x00\x02\x10\x41\x00\x02\x10\x41\x00\x04\x10\x82\x00\x03\xe0\x7c\x00",
    b"\x00\x01\x54\x00\x00\x02\xa8\x00\x00\x0c\x04\x00\x00\x10\x02\x00\x00\x20\x01\x00\x00\x40\x00\x80\x00\x80\x00\x80\x01\x00\x00\x40\x02\x00\x00\x40\x02\x00\x00\x20\x04\x00\x00\x20\x00\x00\x00\x10\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x80\x07\x00\x00\x80\x08\x80\x10\x40\x08\x40\x20\x40\x10\x40\x20\x20\x10\x20\x20\x10\x10\x20\x40\x10\x10\x20\x40\x08\x10\x10\x40\x08\x10\x10\x80\x04\x10\x10\x80\x04\x10\x20\x80\x02\x10\x21\x00\x02\x10\x41\x00\x02\x10\x41\x00\x02\x10\x41\x00\x04\x10\x82\x00\x03\xe0\x7c\x00",
    b"\x00\x01\x54\x00\x00\x02\xa8\x00\x00\x0c\x06\x00\x00\x10\x01\x00\x00\x20\x00\x80\x00\x40\x00\x40\x00\x80\x00\x80\x01\x00\x00\x40\x02\x00\x00\x20\x02\x00\x00\x10\x04\x00\x00\x20\x00\x00\x00\x10\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x80\x07\x00\x00\x80\x08\x80\x10\x40\x08\x40\x20\x40\x10\x40\x20\x20\x10\x20\x20\x10\x10\x20\x40\x10\x10\x20\x40\x08\x10\x10\x40\x08\x10\x10\x80\x04\x10\x10\x80\x04\x10\x20\x80\x02\x10\x21\x00\x02\x10\x41\x00\x02\x10\x41\x00\x02\x10\x41\x00\x04\x10\x82\x00\x03\xe0\x7c\x00",
];

const BODY_SIDE_ARCH_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x3f\xe0\x00\x01\xff\xfc\x00\x03\xff\xff\x00\x07\xff\xff\xe0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x1f\xff\xff\xf0\x3f\xff\xff\xf0\x7f\xff\xff\xf0\x7f\xff\xff\xf0\xff\xff\xff\xf0\xff\xff\xff\xf0\x7f\xff\xff\xe0\x7f\xff\xff\xe0\x3f\xff\xff\xe0\x1f\xf8\x7f\xc0\x1f\xf0\x3f\xc0\x0f\xf0\x1f\xc0\x0f\xf0\x1f\x80\x07\xf0\x1f\x80\x07\xf0\x3f\x80\x03\xf0\x3f\x00\x03\xf0\x7f\x00\x03\xf0\x7f\x00\x03\xf0\x7f\x00\x07\xf0\xfe\x00\x03\xe0\x7c\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x0f\xf0\x00\x00\x3f\xfc\x00\x00\xff\xff\x00\x01\xff\xff\x80\x03\xff\xff\xc0\x07\xff\xff\xe0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x1f\xff\xff\xf0\x3f\xff\xff\xf0\x7f\xff\xff\xf0\x7f\xff\xff\xf0\xff\xff\xff\xf0\xff\xff\xff\xf0\x7f\xff\xff\xe0\x7f\xf8\x7f\xe0\x3f\xf0\x3f\xe0\x1f\xf0\x3f\xc0\x1f\xf0\x3f\xc0\x0f\xf0\x1f\xc0\x0f\xf0\x1f\x80\x07\xf0\x1f\x80\x07\xf0\x3f\x80\x03\xf0\x3f\x00\x03\xf0\x7f\x00\x03\xf0\x7f\x00\x03\xf0\x7f\x00\x07\xf0\xfe\x00\x03\xe0\x7c\x00",
    b"\x00\x00\x00\x00\x00\x01\xf0\x00\x00\x0f\xfc\x00\x00\x1f\xfe\x00\x00\x3f\xff\x00\x00\x7f\xff\x80\x00\xff\xff\x80\x01\xff\xff\xc0\x03\xff\xff\xc0\x03\xff\xff\xe0\x07\xff\xff\xe0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x1f\xff\xff\xf0\x3f\xff\xff\xf0\x7f\xff\xff\xf0\x7f\xff\xff\xf0\xff\xff\xff\xf0\xff\xf8\xff\xf0\x7f\xf8\x7f\xe0\x7f\xf0\x7f\xe0\x3f\xf0\x3f\xe0\x1f\xf0\x3f\xc0\x1f\xf0\x3f\xc0\x0f\xf0\x1f\xc0\x0f\xf0\x1f\x80\x07\xf0\x1f\x80\x07\xf0\x3f\x80\x03\xf0\x3f\x00\x03\xf0\x7f\x00\x03\xf0\x7f\x00\x03\xf0\x7f\x00\x07\xf0\xfe\x00\x03\xe0\x7c\x00",
    b"\x00\x01\x54\x00\x00\x03\xf8\x00\x00\x0f\xfc\x00\x00\x1f\xfe\x00\x00\x3f\xff\x00\x00\x7f\xff\x80\x00\xff\xff\x80\x01\xff\xff\xc0\x03\xff\xff\xc0\x03\xff\xff\xe0\x07\xff\xff\xe0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x1f\xff\xff\xf0\x3f\xff\xff\xf0\x7f\xff\xff\xf0\x7f\xff\xff\xf0\xff\xff\xff\xf0\xff\xf8\xff\xf0\x7f\xf8\x7f\xe0\x7f\xf0\x7f\xe0\x3f\xf0\x3f\xe0\x1f\xf0\x3f\xc0\x1f\xf0\x3f\xc0\x0f\xf0\x1f\xc0\x0f\xf0\x1f\x80\x07\xf0\x1f\x80\x07\xf0\x3f\x80\x03\xf0\x3f\x00\x03\xf0\x7f\x00\x03\xf0\x7f\x00\x03\xf0\x7f\x00\x07\xf0\xfe\x00\x03\xe0\x7c\x00",
    b"\x00\x01\x54\x00\x00\x03\xf8\x00\x00\x0f\xfe\x00\x00\x1f\xff\x00\x00\x3f\xff\x80\x00\x7f\xff\xc0\x00\xff\xff\x80\x01\xff\xff\xc0\x03\xff\xff\xe0\x03\xff\xff\xf0\x07\xff\xff\xe0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x1f\xff\xff\xf0\x3f\xff\xff\xf0\x7f\xff\xff\xf0\x7f\xff\xff\xf0\xff\xff\xff\xf0\xff\xf8\xff\xf0\x7f\xf8\x7f\xe0\x7f\xf0\x7f\xe0\x3f\xf0\x3f\xe0\x1f\xf0\x3f\xc0\x1f\xf0\x3f\xc0\x0f\xf0\x1f\xc0\x0f\xf0\x1f\x80\x07\xf0\x1f\x80\x07\xf0\x3f\x80\x03\xf0\x3f\x00\x03\xf0\x7f\x00\x03\xf0\x7f\x00\x03\xf0\x7f\x00\x07\xf0\xfe\x00\x03\xe0\x7c\x00",
];

/// The arch (scared, startled, puffed up): frames 1-3 rise, 4-5 raise the
/// hackles and move them back along the spine. Plays once ([`Play::Rise`]).
pub static BODY_SIDE_ARCH: CharBody = CharBody {
    sprite: Sprite {
        width: 28,
        height: 34,
        frames: BODY_SIDE_ARCH_FRAMES,
        fill_frames: Some(BODY_SIDE_ARCH_FILL_FRAMES),
    },
    anchor_x: 14,
    anchor_y: 34,
    head_x: 0,
    head_y: 15,
    tail_x: 28,
    tail_y: 15,
    speed: 6.0,
    extra_frames: 0,
    drips: &[(13, 18), (0, 19), (27, 19)],
};

const BODY_SIDE_BEGGING_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x10\x00\x00\x80\x08\x00\x00\x80\x04\x00\x3c\x80\x02\x00\x43\x80\x01\x00\x80\x80\x00\x80\x98\x80\x00\x80\x64\x40\x00\x40\x02\x40\x00\x40\x01\x40\x00\x20\x00\xc0\x00\x00\x00\x40\x00\x00\x00\x40\x00\x00\x00\x80\x00\x00\x00\x80\x00\x00\x00\x88\x00\x20\x03\x08\x00\x40\x04\x18\x00\x40\x03\xe7\xff\x80",
];

const BODY_SIDE_BEGGING_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x10\x00\x00\xff\xf8\x00\x00\xff\xfc\x00\x3c\xff\xfe\x00\x7f\xff\xff\x00\xff\xff\xff\x80\xff\xff\xff\x80\x67\xff\xff\xc0\x03\xff\xff\xc0\x01\xff\xff\xe0\x00\xff\xff\xe0\x00\x7f\xff\xe0\x00\x7f\xff\xe0\x00\xff\xff\xe0\x00\xff\xff\xe0\x00\xff\xff\xe0\x03\xff\xff\xc0\x07\xff\xff\xc0\x03\xe7\xff\x80",
];

pub static BODY_SIDE_BEGGING: CharBody = CharBody {
    sprite: Sprite {
        width: 27,
        height: 19,
        frames: BODY_SIDE_BEGGING_FRAMES,
        fill_frames: Some(BODY_SIDE_BEGGING_FILL_FRAMES),
    },
    anchor_x: 14,
    anchor_y: 19,
    head_x: 14,
    head_y: 1,
    tail_x: 27,
    tail_y: 12,
    speed: 1.0,
    extra_frames: 0,
    drips: &[(1, 8), (8, 11), (24, 9)],
};

const BODY_SIDE_PAWING_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x01\x00\x00\x08\x00\x80\x00\x08\x00\x40\x00\x08\x00\x20\x00\x08\x00\x10\x00\x08\x00\x08\x00\x18\x00\x08\x00\x24\x00\x04\x00\x44\x00\x04\x00\x84\x00\x02\x01\x04\x00\x00\x02\x3c\x00\x00\x02\x44\x00\x00\x01\x88\x00\x00\x00\x08\x00\x00\x00\x08\x80\x02\x00\x30\x80\x04\x00\x41\x80\x04\x00\x3e\x7f\xf8",
    b"\x00\x00\x01\x00\x00\x08\x00\x80\x00\x08\x00\x40\x03\xc8\x00\x20\x04\x38\x00\x10\x08\x08\x00\x08\x09\x88\x00\x08\x06\x44\x00\x04\x00\x24\x00\x04\x00\x14\x00\x02\x00\x0c\x00\x00\x00\x04\x00\x00\x00\x04\x00\x00\x00\x08\x00\x00\x00\x08\x00\x00\x00\x08\x80\x02\x00\x30\x80\x04\x00\x41\x80\x04\x00\x3e\x7f\xf8",
    b"\x00\x00\x01\x00\x00\x08\x00\x80\x00\x08\x00\x40\x60\x08\x00\x20\x98\x08\x00\x10\x87\xf8\x00\x08\x80\x08\x00\x08\x60\x04\x00\x04\x1f\x04\x00\x04\x00\xe4\x00\x02\x00\x1c\x00\x00\x00\x04\x00\x00\x00\x04\x00\x00\x00\x08\x00\x00\x00\x08\x00\x00\x00\x08\x80\x02\x00\x30\x80\x04\x00\x41\x80\x04\x00\x3e\x7f\xf8",
    b"\x00\x00\x01\x00\x00\x08\x00\x80\x00\x08\x00\x40\x00\x08\x00\x20\x00\x08\x00\x10\x00\x08\x00\x08\x00\x78\x00\x08\x1f\x84\x00\x04\x60\x04\x00\x04\x80\x04\x00\x02\x8f\xfc\x00\x00\x70\x04\x00\x00\x00\x04\x00\x00\x00\x08\x00\x00\x00\x08\x00\x00\x00\x08\x80\x02\x00\x30\x80\x04\x00\x41\x80\x04\x00\x3e\x7f\xf8",
];

const BODY_SIDE_PAWING_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x07\xff\x00\x00\x0f\xff\x80\x00\x0f\xff\xc0\x00\x0f\xff\xe0\x00\x0f\xff\xf0\x00\x0f\xff\xf8\x00\x1f\xff\xf8\x00\x3f\xff\xfc\x00\x7f\xff\xfc\x00\xff\xff\xfe\x01\xff\xff\xfe\x03\xff\xff\xfe\x03\xc7\xff\xfe\x01\x8f\xff\xfe\x00\x0f\xff\xfe\x00\x0f\xff\xfe\x00\x3f\xff\xfc\x00\x7f\xff\xfc\x00\x3e\x7f\xf8",
    b"\x00\x07\xff\x00\x00\x0f\xff\x80\x00\x0f\xff\xc0\x03\xcf\xff\xe0\x07\xff\xff\xf0\x0f\xff\xff\xf8\x0f\xff\xff\xf8\x06\x7f\xff\xfc\x00\x3f\xff\xfc\x00\x1f\xff\xfe\x00\x0f\xff\xfe\x00\x07\xff\xfe\x00\x07\xff\xfe\x00\x0f\xff\xfe\x00\x0f\xff\xfe\x00\x0f\xff\xfe\x00\x3f\xff\xfc\x00\x7f\xff\xfc\x00\x3e\x7f\xf8",
    b"\x00\x07\xff\x00\x00\x0f\xff\x80\x00\x0f\xff\xc0\x60\x0f\xff\xe0\xf8\x0f\xff\xf0\xff\xff\xff\xf8\xff\xff\xff\xf8\x7f\xff\xff\xfc\x1f\xff\xff\xfc\x00\xff\xff\xfe\x00\x1f\xff\xfe\x00\x07\xff\xfe\x00\x07\xff\xfe\x00\x0f\xff\xfe\x00\x0f\xff\xfe\x00\x0f\xff\xfe\x00\x3f\xff\xfc\x00\x7f\xff\xfc\x00\x3e\x7f\xf8",
    b"\x00\x07\xff\x00\x00\x0f\xff\x80\x00\x0f\xff\xc0\x00\x0f\xff\xe0\x00\x0f\xff\xf0\x00\x0f\xff\xf8\x00\x7f\xff\xf8\x1f\xff\xff\xfc\x7f\xff\xff\xfc\xff\xff\xff\xfe\xff\xff\xff\xfe\x70\x07\xff\xfe\x00\x07\xff\xfe\x00\x0f\xff\xfe\x00\x0f\xff\xfe\x00\x0f\xff\xfe\x00\x3f\xff\xfc\x00\x7f\xff\xfc\x00\x3e\x7f\xf8",
];

pub static BODY_SIDE_PAWING: CharBody = CharBody {
    sprite: Sprite {
        width: 31,
        height: 19,
        frames: BODY_SIDE_PAWING_FRAMES,
        fill_frames: Some(BODY_SIDE_PAWING_FILL_FRAMES),
    },
    anchor_x: 18,
    anchor_y: 19,
    head_x: 18,
    head_y: 1,
    tail_x: 31,
    tail_y: 12,
    speed: 6.0,
    extra_frames: 3,
    drips: &[(12, 11), (28, 9)],
};

const BODY_SIDE_FLOP_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x1f\xc0\x00\x01\xe0\x30\x00\x1e\x00\x08\x00\x20\x00\x06\x00\x00\x00\x01\x00\x00\x00\x00\x80\x04\x00\x00\x80\x04\x00\x00\x80\x02\x20\x10\x80\x02\x20\x09\x00\x01\xc0\x06\x00\x00\x00\x00\x00\x30\x00\x00\x00\x48\x00\x01\x00\x84\x00\x01\x00\x84\x00\x81\x00\x7b\xff\x7e\x00",
    b"\x00\x1f\x80\x00\x00\x60\x60\x00\x03\x80\x10\x00\x1c\x00\x08\x00\x20\x00\x06\x00\x00\x00\x01\x00\x04\x00\x00\x80\x04\x00\x00\x80\x02\x20\x00\x80\x02\x20\x10\x80\x01\xc0\x09\x00\x00\x00\x06\x00\x00\x00\x00\x00\x30\x00\x00\x00\x48\x00\x01\x00\x84\x00\x01\x00\x84\x00\x81\x00\x7b\xff\x7e\x00",
    b"\x00\x00\x00\x00\x00\x1f\xc0\x00\x01\xe0\x30\x00\x1e\x00\x08\x00\x20\x00\x06\x00\x00\x00\x01\x00\x04\x00\x00\x80\x04\x00\x00\x80\x02\x20\x00\x80\x02\x20\x10\x80\x01\xc0\x09\x00\x00\x00\x06\x00\x00\x00\x00\x00\x30\x00\x00\x00\x48\x00\x01\x00\x84\x00\x01\x00\x84\x00\x81\x00\x7b\xff\x7e\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\xff\xf0\x00\x1f\x00\x08\x00\x20\x00\x06\x00\x00\x00\x01\x00\x00\x00\x00\x80\x04\x00\x00\x80\x04\x00\x00\x80\x02\x20\x10\x80\x02\x20\x09\x00\x01\xc0\x06\x00\x00\x00\x00\x00\x30\x00\x00\x00\x48\x00\x01\x00\x84\x00\x01\x00\x84\x00\x81\x00\x7b\xff\x7e\x00",
];

const BODY_SIDE_FLOP_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x1f\xc0\x00\x01\xff\xf0\x00\x1f\xff\xf8\x00\x3f\xff\xfe\x00\x3f\xff\xff\x00\x3f\xff\xff\x80\x3f\xff\xff\x80\x3f\xff\xff\x80\x3f\xff\xff\x80\x7f\xff\xff\x00\x7f\xff\xff\x00\x7f\xff\xff\x00\x7f\xff\xff\x00\x7f\xff\xff\x00\xff\xff\xff\x00\xff\xff\xff\x00\x7b\xff\x7e\x00",
    b"\x00\x1f\x80\x00\x00\x7f\xe0\x00\x03\xff\xf0\x00\x1f\xff\xf8\x00\x3f\xff\xfe\x00\x3f\xff\xff\x00\x3f\xff\xff\x80\x3f\xff\xff\x80\x3f\xff\xff\x80\x3f\xff\xff\x80\x7f\xff\xff\x00\x7f\xff\xff\x00\x7f\xff\xff\x00\x7f\xff\xff\x00\x7f\xff\xff\x00\xff\xff\xff\x00\xff\xff\xff\x00\x7b\xff\x7e\x00",
    b"\x00\x00\x00\x00\x00\x1f\xc0\x00\x01\xff\xf0\x00\x1f\xff\xf8\x00\x3f\xff\xfe\x00\x3f\xff\xff\x00\x3f\xff\xff\x80\x3f\xff\xff\x80\x3f\xff\xff\x80\x3f\xff\xff\x80\x7f\xff\xff\x00\x7f\xff\xff\x00\x7f\xff\xff\x00\x7f\xff\xff\x00\x7f\xff\xff\x00\xff\xff\xff\x00\xff\xff\xff\x00\x7b\xff\x7e\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\xff\xf0\x00\x1f\xff\xf8\x00\x3f\xff\xfe\x00\x3f\xff\xff\x00\x3f\xff\xff\x80\x3f\xff\xff\x80\x3f\xff\xff\x80\x3f\xff\xff\x80\x7f\xff\xff\x00\x7f\xff\xff\x00\x7f\xff\xff\x00\x7f\xff\xff\x00\x7f\xff\xff\x00\xff\xff\xff\x00\xff\xff\xff\x00\x7b\xff\x7e\x00",
];

pub static BODY_SIDE_FLOP: CharBody = CharBody {
    sprite: Sprite {
        width: 25,
        height: 18,
        frames: BODY_SIDE_FLOP_FRAMES,
        fill_frames: Some(BODY_SIDE_FLOP_FILL_FRAMES),
    },
    anchor_x: 13,
    anchor_y: 18,
    head_x: 2,
    head_y: 11,
    tail_x: 24,
    tail_y: 13,
    speed: 1.0,
    extra_frames: 0,
    drips: &[(21, 5), (23, 9)],
};

const BODY_SIDE_KNEADING_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x01\xe0\x80\x00\x00\x00\x06\x00\x40\x00\x00\x00\x18\x00\x40\x00\x00\x00\x60\x00\x20\x00\x00\x01\x80\x00\x20\x00\x00\x06\x00\x00\x20\x00\x00\x08\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x20\x00\x00\x00\x00\x00\x20\x00\x00\x00\x1c\x00\x20\x00\x00\x00\x6a\x00\x20\x77\xfe\x00\x85\x00\x40\x88\x00\x0f\x05\x00\x40\x88\x00\xf0\x0a\x00\x80\x77\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xe0\x80\x00\x00\x00\x06\x00\x40\x00\x00\x00\x18\x00\x40\x00\x00\x00\x60\x00\x20\x00\x00\x01\x80\x00\x20\x00\x00\x06\x00\x00\x20\x00\x00\x08\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x20\x00\x00\x00\x00\x00\x20\x00\x00\x00\x1c\x00\x20\x00\x00\x00\x6a\x00\x20\x37\xfe\x00\x85\x00\x40\x48\x00\x0f\x05\x00\x40\x88\x00\xf0\x0a\x00\x80\xf7\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xe0\x80\x00\x00\x00\x06\x00\x40\x00\x00\x00\x18\x00\x40\x00\x00\x00\x60\x00\x20\x00\x00\x01\x80\x00\x20\x00\x00\x06\x00\x00\x20\x00\x00\x08\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x20\x00\x00\x00\x00\x00\x20\x00\x00\x00\x1c\x00\x20\x00\x00\x00\x6a\x00\x20\x77\xfe\x00\x85\x00\x40\x88\x00\x0f\x05\x00\x40\x88\x00\xf0\x0a\x00\x80\x77\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xe0\x80\x00\x00\x00\x06\x00\x40\x00\x00\x00\x18\x00\x40\x00\x00\x00\x60\x00\x20\x00\x00\x01\x80\x00\x20\x00\x00\x06\x00\x00\x20\x00\x00\x08\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x20\x00\x00\x00\x00\x00\x20\x00\x00\x00\x1c\x00\x20\x00\x00\x00\x6a\x00\x20\x2f\xfe\x00\x85\x00\x40\x50\x00\x0f\x05\x00\x40\x50\x00\xf0\x0a\x00\x80\x2f\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xe0\x80\x00\x00\x00\x06\x00\x40\x00\x00\x00\x18\x00\x40\x00\x00\x00\x60\x00\x20\x00\x00\x01\x80\x00\x20\x00\x00\x06\x00\x00\x20\x00\x00\x08\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x20\x00\x00\x00\x00\x00\x20\x00\x00\x00\x1c\x00\x20\x00\x00\x00\x6a\x00\x20\x1f\xfe\x00\x85\x00\x40\x20\x00\x0f\x05\x00\x40\x20\x00\xf0\x0a\x00\x80\x1f\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xe0\x80\x00\x00\x00\x06\x00\x40\x00\x00\x00\x18\x00\x40\x00\x00\x00\x60\x00\x20\x00\x00\x01\x80\x00\x20\x00\x00\x06\x00\x00\x20\x00\x00\x08\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x20\x00\x00\x00\x00\x00\x20\x00\x00\x00\x1c\x00\x20\x00\x00\x00\x6a\x00\x20\x3f\xfe\x00\x85\x00\x40\x40\x00\x0f\x05\x00\x40\x40\x00\xf0\x0a\x00\x80\x3f\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xe0\x80\x00\x00\x00\x06\x00\x40\x00\x00\x00\x18\x00\x40\x00\x00\x00\x60\x00\x20\x00\x00\x01\x80\x00\x20\x00\x00\x06\x00\x00\x20\x00\x00\x08\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x20\x00\x00\x00\x00\x00\x20\x00\x00\x00\x1c\x00\x20\x00\x00\x00\x6a\x00\x20\x7f\xfe\x00\x85\x00\x40\x80\x00\x0f\x05\x00\x40\x80\x00\xf0\x0a\x00\x80\x7f\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xe0\x80\x00\x00\x00\x06\x00\x40\x00\x00\x00\x18\x00\x40\x00\x00\x00\x60\x00\x20\x00\x00\x01\x80\x00\x20\x00\x00\x06\x00\x00\x20\x00\x00\x08\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x20\x00\x00\x00\x00\x00\x20\x00\x00\x00\x1c\x00\x20\x00\x00\x00\x6a\x00\x20\x3f\xfe\x00\x85\x00\x40\x40\x00\x0f\x05\x00\x40\x80\x00\xf0\x0a\x00\x80\xff\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xe0\x80\x00\x00\x00\x06\x00\x40\x00\x00\x00\x18\x00\x40\x00\x00\x00\x60\x00\x20\x00\x00\x01\x80\x00\x20\x00\x00\x06\x00\x00\x20\x00\x00\x08\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x20\x00\x00\x00\x00\x00\x20\x00\x00\x00\x1c\x00\x20\x00\x00\x00\x6a\x00\x20\x7f\xfe\x00\x85\x00\x40\x80\x00\x0f\x05\x00\x40\x80\x00\xf0\x0a\x00\x80\x7f\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xe0\x80\x00\x00\x00\x06\x00\x40\x00\x00\x00\x18\x00\x40\x00\x00\x00\x60\x00\x20\x00\x00\x01\x80\x00\x20\x00\x00\x06\x00\x00\x20\x00\x00\x08\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x20\x00\x00\x00\x00\x00\x20\x00\x00\x00\x1c\x00\x20\x00\x00\x00\x6a\x00\x20\x3f\xfe\x00\x85\x00\x40\x40\x00\x0f\x05\x00\x40\x40\x00\xf0\x0a\x00\x80\x3f\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xe0\x80\x00\x00\x00\x06\x00\x40\x00\x00\x00\x18\x00\x40\x00\x00\x00\x60\x00\x20\x00\x00\x01\x80\x00\x20\x00\x00\x06\x00\x00\x20\x00\x00\x08\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x20\x00\x00\x00\x00\x00\x20\x00\x00\x00\x1c\x00\x20\x00\x00\x00\x6a\x00\x20\x1f\xfe\x00\x85\x00\x40\x20\x00\x0f\x05\x00\x40\x20\x00\xf0\x0a\x00\x80\x1f\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xe0\x80\x00\x00\x00\x06\x00\x40\x00\x00\x00\x18\x00\x40\x00\x00\x00\x60\x00\x20\x00\x00\x01\x80\x00\x20\x00\x00\x06\x00\x00\x20\x00\x00\x08\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x20\x00\x00\x00\x00\x00\x20\x00\x00\x00\x1c\x00\x20\x00\x00\x00\x6a\x00\x20\x2f\xfe\x00\x85\x00\x40\x50\x00\x0f\x05\x00\x40\x50\x00\xf0\x0a\x00\x80\x2f\xff\x00\x05\xff\x80",
];

const BODY_SIDE_KNEADING_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x01\xff\x80\x00\x00\x00\x07\xff\xc0\x00\x00\x00\x1f\xff\xc0\x00\x00\x00\x7f\xff\xe0\x00\x00\x01\xff\xff\xe0\x00\x00\x07\xff\xff\xe0\x00\x00\x0f\xff\xff\xf0\x00\x00\x1f\xff\xff\xf0\x00\x00\x3f\xff\xff\xf0\x00\x00\x7f\xff\xff\xf0\x00\x00\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xef\xff\xe0\x77\xff\xff\x87\xff\xc0\xff\xff\xff\x07\xff\xc0\xff\xff\xf0\x0f\xff\x80\x77\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xff\x80\x00\x00\x00\x07\xff\xc0\x00\x00\x00\x1f\xff\xc0\x00\x00\x00\x7f\xff\xe0\x00\x00\x01\xff\xff\xe0\x00\x00\x07\xff\xff\xe0\x00\x00\x0f\xff\xff\xf0\x00\x00\x1f\xff\xff\xf0\x00\x00\x3f\xff\xff\xf0\x00\x00\x7f\xff\xff\xf0\x00\x00\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xef\xff\xe0\x37\xff\xff\x87\xff\xc0\x7f\xff\xff\x07\xff\xc0\xff\xff\xf0\x0f\xff\x80\xf7\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xff\x80\x00\x00\x00\x07\xff\xc0\x00\x00\x00\x1f\xff\xc0\x00\x00\x00\x7f\xff\xe0\x00\x00\x01\xff\xff\xe0\x00\x00\x07\xff\xff\xe0\x00\x00\x0f\xff\xff\xf0\x00\x00\x1f\xff\xff\xf0\x00\x00\x3f\xff\xff\xf0\x00\x00\x7f\xff\xff\xf0\x00\x00\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xef\xff\xe0\x77\xff\xff\x87\xff\xc0\xff\xff\xff\x07\xff\xc0\xff\xff\xf0\x0f\xff\x80\x77\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xff\x80\x00\x00\x00\x07\xff\xc0\x00\x00\x00\x1f\xff\xc0\x00\x00\x00\x7f\xff\xe0\x00\x00\x01\xff\xff\xe0\x00\x00\x07\xff\xff\xe0\x00\x00\x0f\xff\xff\xf0\x00\x00\x1f\xff\xff\xf0\x00\x00\x3f\xff\xff\xf0\x00\x00\x7f\xff\xff\xf0\x00\x00\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xef\xff\xe0\x2f\xff\xff\x87\xff\xc0\x7f\xff\xff\x07\xff\xc0\x7f\xff\xf0\x0f\xff\x80\x2f\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xff\x80\x00\x00\x00\x07\xff\xc0\x00\x00\x00\x1f\xff\xc0\x00\x00\x00\x7f\xff\xe0\x00\x00\x01\xff\xff\xe0\x00\x00\x07\xff\xff\xe0\x00\x00\x0f\xff\xff\xf0\x00\x00\x1f\xff\xff\xf0\x00\x00\x3f\xff\xff\xf0\x00\x00\x7f\xff\xff\xf0\x00\x00\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xef\xff\xe0\x1f\xff\xff\x87\xff\xc0\x3f\xff\xff\x07\xff\xc0\x3f\xff\xf0\x0f\xff\x80\x1f\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xff\x80\x00\x00\x00\x07\xff\xc0\x00\x00\x00\x1f\xff\xc0\x00\x00\x00\x7f\xff\xe0\x00\x00\x01\xff\xff\xe0\x00\x00\x07\xff\xff\xe0\x00\x00\x0f\xff\xff\xf0\x00\x00\x1f\xff\xff\xf0\x00\x00\x3f\xff\xff\xf0\x00\x00\x7f\xff\xff\xf0\x00\x00\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xef\xff\xe0\x3f\xff\xff\x87\xff\xc0\x7f\xff\xff\x07\xff\xc0\x7f\xff\xf0\x0f\xff\x80\x3f\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xff\x80\x00\x00\x00\x07\xff\xc0\x00\x00\x00\x1f\xff\xc0\x00\x00\x00\x7f\xff\xe0\x00\x00\x01\xff\xff\xe0\x00\x00\x07\xff\xff\xe0\x00\x00\x0f\xff\xff\xf0\x00\x00\x1f\xff\xff\xf0\x00\x00\x3f\xff\xff\xf0\x00\x00\x7f\xff\xff\xf0\x00\x00\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xef\xff\xe0\x7f\xff\xff\x87\xff\xc0\xff\xff\xff\x07\xff\xc0\xff\xff\xf0\x0f\xff\x80\x7f\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xff\x80\x00\x00\x00\x07\xff\xc0\x00\x00\x00\x1f\xff\xc0\x00\x00\x00\x7f\xff\xe0\x00\x00\x01\xff\xff\xe0\x00\x00\x07\xff\xff\xe0\x00\x00\x0f\xff\xff\xf0\x00\x00\x1f\xff\xff\xf0\x00\x00\x3f\xff\xff\xf0\x00\x00\x7f\xff\xff\xf0\x00\x00\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xef\xff\xe0\x3f\xff\xff\x87\xff\xc0\x7f\xff\xff\x07\xff\xc0\xff\xff\xf0\x0f\xff\x80\xff\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xff\x80\x00\x00\x00\x07\xff\xc0\x00\x00\x00\x1f\xff\xc0\x00\x00\x00\x7f\xff\xe0\x00\x00\x01\xff\xff\xe0\x00\x00\x07\xff\xff\xe0\x00\x00\x0f\xff\xff\xf0\x00\x00\x1f\xff\xff\xf0\x00\x00\x3f\xff\xff\xf0\x00\x00\x7f\xff\xff\xf0\x00\x00\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xef\xff\xe0\x7f\xff\xff\x87\xff\xc0\xff\xff\xff\x07\xff\xc0\xff\xff\xf0\x0f\xff\x80\x7f\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xff\x80\x00\x00\x00\x07\xff\xc0\x00\x00\x00\x1f\xff\xc0\x00\x00\x00\x7f\xff\xe0\x00\x00\x01\xff\xff\xe0\x00\x00\x07\xff\xff\xe0\x00\x00\x0f\xff\xff\xf0\x00\x00\x1f\xff\xff\xf0\x00\x00\x3f\xff\xff\xf0\x00\x00\x7f\xff\xff\xf0\x00\x00\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xef\xff\xe0\x3f\xff\xff\x87\xff\xc0\x7f\xff\xff\x07\xff\xc0\x7f\xff\xf0\x0f\xff\x80\x3f\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xff\x80\x00\x00\x00\x07\xff\xc0\x00\x00\x00\x1f\xff\xc0\x00\x00\x00\x7f\xff\xe0\x00\x00\x01\xff\xff\xe0\x00\x00\x07\xff\xff\xe0\x00\x00\x0f\xff\xff\xf0\x00\x00\x1f\xff\xff\xf0\x00\x00\x3f\xff\xff\xf0\x00\x00\x7f\xff\xff\xf0\x00\x00\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xef\xff\xe0\x1f\xff\xff\x87\xff\xc0\x3f\xff\xff\x07\xff\xc0\x3f\xff\xf0\x0f\xff\x80\x1f\xff\x00\x05\xff\x80",
    b"\x00\x00\x00\x01\xff\x80\x00\x00\x00\x07\xff\xc0\x00\x00\x00\x1f\xff\xc0\x00\x00\x00\x7f\xff\xe0\x00\x00\x01\xff\xff\xe0\x00\x00\x07\xff\xff\xe0\x00\x00\x0f\xff\xff\xf0\x00\x00\x1f\xff\xff\xf0\x00\x00\x3f\xff\xff\xf0\x00\x00\x7f\xff\xff\xf0\x00\x00\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xe0\x00\x03\xff\xef\xff\xe0\x2f\xff\xff\x87\xff\xc0\x7f\xff\xff\x07\xff\xc0\x7f\xff\xf0\x0f\xff\x80\x2f\xff\x00\x05\xff\x80",
];

pub static BODY_SIDE_KNEADING: CharBody = CharBody {
    sprite: Sprite {
        width: 44,
        height: 21,
        frames: BODY_SIDE_KNEADING_FRAMES,
        fill_frames: Some(BODY_SIDE_KNEADING_FILL_FRAMES),
    },
    anchor_x: 22,
    anchor_y: 21,
    head_x: 12,
    head_y: 16,
    tail_x: 38,
    tail_y: 0,
    speed: 4.0,
    extra_frames: 0,
    drips: &[(27, 16), (43, 13), (24, 5)],
};

const BODY_SIDE_LAYING_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x00\xf0\x00\x00\x03\x0c\x00\x00\x04\x03\x00\x00\x00\x00\x80\x00\x00\x00\x40\x10\x00\x00\x20\x10\x00\x00\x20\x10\x00\x00\x10\x10\x00\x00\x10\x10\x00\x00\x08\x10\x00\x00\x08\x20\x00\x00\x00\x40\x00\x00\x80\x81\x00\x00\x80\x81\x00\x01\x08\x7e\xff\xff\xf0",
];

const BODY_SIDE_LAYING_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x00\xf0\x00\x00\x03\xfc\x00\x07\xff\xff\x00\x0f\xff\xff\x80\x1f\xff\xff\xc0\x1f\xff\xff\xe0\x1f\xff\xff\xe0\x1f\xff\xff\xf0\x1f\xff\xff\xf0\x1f\xff\xff\xf8\x1f\xff\xff\xf8\x3f\xff\xff\xf8\x7f\xff\xff\xf8\xff\xff\xff\xf8\xff\xff\xff\xf8\x7e\xff\xff\xf0",
];

pub static BODY_SIDE_LAYING: CharBody = CharBody {
    sprite: Sprite {
        width: 29,
        height: 17,
        frames: BODY_SIDE_LAYING_FRAMES,
        fill_frames: Some(BODY_SIDE_LAYING_FILL_FRAMES),
    },
    anchor_x: 14,
    anchor_y: 17,
    head_x: 9,
    head_y: 5,
    tail_x: 28,
    tail_y: 13,
    speed: 1.0,
    extra_frames: 0,
    drips: &[(22, 4), (26, 9)],
};

const BODY_SIDE_LAYING2_FRAMES: &[&[u8]] = &[
    b"\x00\x00\xf0\x00\x00\x03\x0c\x00\x00\x0c\x03\x00\x00\x30\x00\x80\x00\xc0\x00\x40\x01\x00\x00\x20\x02\x00\x00\x20\x00\x00\x00\x10\x00\x00\x00\x10\x00\x00\x00\x08\x10\x00\x00\x08\x20\x00\x00\x00\x40\x40\x00\x80\x80\x80\x00\x80\x81\x00\x01\x08\x7e\xff\xff\xf0",
];

const BODY_SIDE_LAYING2_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\xf0\x00\x00\x03\xfc\x00\x00\x0f\xff\x00\x00\x3f\xff\x80\x00\xff\xff\xc0\x01\xff\xff\xe0\x03\xff\xff\xe0\x03\xff\xff\xf0\x07\xff\xff\xf0\x0f\xff\xff\xf8\x1f\xff\xff\xf8\x3f\xff\xff\xf8\x7f\xff\xff\xf8\xff\xff\xff\xf8\xff\xff\xff\xf8\x7e\xff\xff\xf0",
];

pub static BODY_SIDE_LAYING2: CharBody = CharBody {
    sprite: Sprite {
        width: 29,
        height: 16,
        frames: BODY_SIDE_LAYING2_FRAMES,
        fill_frames: Some(BODY_SIDE_LAYING2_FILL_FRAMES),
    },
    anchor_x: 14,
    anchor_y: 16,
    head_x: 9,
    head_y: 4,
    tail_x: 28,
    tail_y: 12,
    speed: 1.0,
    extra_frames: 0,
    drips: &[(23, 4), (26, 8)],
};

const BODY_SIDE_LEANING_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x01\xe0\x80\x00\x00\x00\x06\x00\x40\x00\x00\x00\x18\x00\x40\x00\x00\x00\x60\x00\x20\x00\x00\x01\x80\x00\x20\x00\x00\x06\x00\x00\x20\x00\x00\x08\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x20\x00\x00\x00\x00\x00\x20\x00\x00\x00\x1c\x00\x20\x00\x00\x00\x6a\x00\x20\x77\xfe\x00\x85\x00\x40\x88\x00\x0f\x05\x00\x40\x88\x00\xf0\x0a\x00\x80\x77\xff\x00\x05\xff\x80",
];

const BODY_SIDE_LEANING_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x01\xff\x80\x00\x00\x00\x07\xff\xc0\x00\x00\x00\x1f\xff\xc0\x00\x00\x00\x7f\xff\xe0\x00\x00\x01\xff\xff\xe0\x00\x00\x07\xff\xff\xe0\x00\x00\x3f\xff\xff\xf0\x00\x00\xff\xff\xff\xf0\x00\x01\xff\xff\xff\xf0\x00\x03\xff\xff\xff\xf0\x00\x07\xff\xff\xff\xf0\x00\x0f\xff\xff\xff\xf0\x00\x1f\xff\xff\xff\xf0\x00\x3f\xff\xff\xff\xe0\x00\x3f\xff\xff\xff\xe0\x00\x1f\xff\xff\xff\xe0\x00\x1f\xff\xef\xff\xe0\x7f\xff\xff\x87\xff\xc0\xff\xff\xff\x07\xff\xc0\xff\xff\xf0\x0f\xff\x80\x77\xff\x00\x07\xff\x80",
];

pub static BODY_SIDE_LEANING: CharBody = CharBody {
    sprite: Sprite {
        width: 44,
        height: 21,
        frames: BODY_SIDE_LEANING_FRAMES,
        fill_frames: Some(BODY_SIDE_LEANING_FILL_FRAMES),
    },
    anchor_x: 22,
    anchor_y: 21,
    head_x: 12,
    head_y: 16,
    tail_x: 38,
    tail_y: 0,
    speed: 1.0,
    extra_frames: 0,
    drips: &[(27, 16), (43, 13), (24, 5)],
};

const BODY_SIDE_RUNNING_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x07\xf0\x00\x00\x00\x00\x18\x0f\x00\x00\x00\x01\xe0\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x80\x00\x01\x00\x00\x00\x40\x00\x01\x00\x00\x00\x20\x00\x00\x80\x00\x00\x40\x00\x00\x40\x00\x00\x80\x00\x00\x20\x00\x03\x00\x00\x00\x10\x00\x0c\x00\x1f\xc0\x08\x00\x10\x00\xe0\x30\x04\x00\x60\x0f\x00\x0c\x02\x00\x80\xf0\x00\x03\x01\x00\x43\x00\x00\x00\xc0\x80\x3c\x00\x00\x00\x30\x40\x00\x00\x00\x00\x08\x40\x00\x00\x00\x00\x07\x80\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x07\xf0\x00\x00\x00\x00\x18\x0f\x00\x00\x00\x01\xe0\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x80\x00\x01\x00\x00\x00\x40\x00\x01\x00\x00\x00\x20\x00\x02\x00\x00\x00\x20\x00\x02\x00\x00\x00\x40\x00\x02\x00\x00\x00\x80\x00\x02\x00\x00\x01\x00\x1f\x01\x00\x00\x02\x01\xe0\x81\x00\x00\x04\x02\x00\x40\x80\x00\x08\x0c\x00\x20\x40\x00\x10\x30\x00\x18\x20\x00\x20\x40\x00\x04\x20\x00\x41\x80\x00\x08\x20\x00\x46\x00\x00\x07\xc0\x00\x38\x00\x00\x00\x00\x00",
    b"\x00\x00\x1f\xc0\x00\x00\x00\x00\x60\x3f\x00\x00\x00\x01\x80\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x80\x00\x01\x00\x00\x00\x40\x00\x01\x00\x00\x00\x20\x00\x02\x00\x00\x00\x20\x00\x02\x00\x00\x00\x40\x00\x04\x00\x00\x00\x40\x00\x04\x00\x00\x00\x80\x78\x08\x00\x00\x01\x01\x84\x06\x00\x00\x02\x02\x03\x01\x00\x00\x02\x04\x00\xc0\x80\x00\x04\x18\x00\x20\x80\x00\x04\x20\x00\x43\x00\x00\x08\x40\x00\x3c\x00\x00\x11\x80\x00\x00\x00\x00\x0e\x00\x00\x00\x00\x00",
    b"\x00\x00\x1f\x80\x00\x00\x00\x00\x60\x7f\x00\x00\x00\x01\x80\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x80\x00\x01\x00\x00\x00\x40\x00\x01\x00\x00\x00\x20\x00\x02\x00\x00\x00\x20\x00\x02\x00\x00\x00\x20\x00\x01\x00\x00\x00\x20\x3e\x01\x00\x00\x00\x20\x41\x00\x80\x00\x00\x10\x40\x80\x80\x00\x00\x10\x40\x80\x40\x00\x00\x08\x40\x40\x80\x00\x00\x08\x20\x81\x00\x00\x00\x04\x21\x06\x00\x00\x00\x04\x21\x08\x00\x00\x00\x02\x22\x10\x00\x00\x00\x01\xc1\xe0\x00\x00",
    b"\x00\x00\x07\xf8\x00\x00\x00\x00\x18\x07\x00\x00\x00\x01\xe0\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x80\x00\x01\x00\x00\x00\x40\x00\x01\x00\x00\x00\x20\x00\x01\x00\x00\x00\x20\x00\x02\x00\x00\x00\x40\x00\x02\x00\x00\x00\x80\x00\x02\x00\x00\x01\x00\x7e\x01\x00\x00\x02\x07\x81\x01\x00\x00\x02\x08\x01\x00\x80\x00\x01\x06\x00\x80\x40\x00\x01\x01\x00\x60\x20\x00\x00\xc6\x00\x3c\x20\x00\x00\x38\x00\x02\x20\x00\x00\x00\x00\x04\x20\x00\x00\x00\x00\x03\xc0\x00",
];

const BODY_SIDE_RUNNING_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x07\xf0\x00\x00\x00\x00\x1f\xff\x00\x00\x00\x03\xff\xff\x00\x00\x00\x0f\xff\xff\x00\x00\x00\x3f\xff\xff\x00\x00\x00\xff\xff\xff\x00\x00\x01\xff\xff\xff\x00\x00\x00\x7f\xff\xff\x00\x00\x00\x3f\xff\xff\x80\x00\x00\x7f\xff\xff\xc0\x00\x00\xff\xff\xff\xe0\x00\x03\xff\xff\xff\xf0\x00\x0f\xff\xff\xff\xf8\x00\x1f\xff\xe0\x3f\xfc\x00\x7f\xff\x00\x0f\xfe\x00\xff\xf0\x00\x03\xff\x00\x7f\x00\x00\x00\xff\x80\x3c\x00\x00\x00\x3f\xc0\x00\x00\x00\x00\x0f\xc0\x00\x00\x00\x00\x07\x80\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x07\xf0\x00\x00\x00\x00\x1f\xff\x00\x00\x00\x03\xff\xff\x00\x00\x00\x0f\xff\xff\x00\x00\x00\x3f\xff\xff\x00\x00\x00\xff\xff\xff\x00\x00\x01\xff\xff\xff\x00\x00\x00\x7f\xff\xff\x00\x00\x00\x3f\xff\xfe\x00\x00\x00\x3f\xff\xfe\x00\x00\x00\x7f\xff\xfe\x00\x00\x00\xff\xff\xfe\x00\x00\x01\xff\xff\xff\x00\x00\x03\xff\xe0\xff\x00\x00\x07\xfe\x00\x7f\x80\x00\x0f\xfc\x00\x3f\xc0\x00\x1f\xf0\x00\x1f\xe0\x00\x3f\xc0\x00\x07\xe0\x00\x7f\x80\x00\x0f\xe0\x00\x7e\x00\x00\x07\xc0\x00\x38\x00\x00\x00\x00\x00",
    b"\x00\x00\x1f\xc0\x00\x00\x00\x00\x7f\xff\x00\x00\x00\x03\xff\xff\x00\x00\x00\x0f\xff\xff\x00\x00\x00\x3f\xff\xff\x00\x00\x00\xff\xff\xff\x00\x00\x01\xff\xff\xff\x00\x00\x00\x7f\xff\xff\x00\x00\x00\x3f\xff\xfe\x00\x00\x00\x3f\xff\xfe\x00\x00\x00\x7f\xff\xfc\x00\x00\x00\x7f\xff\xfc\x00\x00\x00\xff\xff\xf8\x00\x00\x01\xff\x87\xfe\x00\x00\x03\xfe\x03\xff\x00\x00\x03\xfc\x00\xff\x80\x00\x07\xf8\x00\x3f\x80\x00\x07\xe0\x00\x7f\x00\x00\x0f\xc0\x00\x3c\x00\x00\x1f\x80\x00\x00\x00\x00\x0e\x00\x00\x00\x00\x00",
    b"\x00\x00\x1f\x80\x00\x00\x00\x00\x7f\xff\x00\x00\x00\x03\xff\xff\x00\x00\x00\x0f\xff\xff\x00\x00\x00\x3f\xff\xff\x00\x00\x00\xff\xff\xff\x00\x00\x01\xff\xff\xff\x00\x00\x00\x7f\xff\xff\x00\x00\x00\x3f\xff\xfe\x00\x00\x00\x3f\xff\xfe\x00\x00\x00\x3f\xff\xff\x00\x00\x00\x3f\xff\xff\x00\x00\x00\x3f\xc1\xff\x80\x00\x00\x1f\xc0\xff\x80\x00\x00\x1f\xc0\xff\xc0\x00\x00\x0f\xc0\x7f\x80\x00\x00\x0f\xe0\xff\x00\x00\x00\x07\xe1\xfe\x00\x00\x00\x07\xe1\xf8\x00\x00\x00\x03\xe3\xf0\x00\x00\x00\x01\xc1\xe0\x00\x00",
    b"\x00\x00\x07\xf8\x00\x00\x00\x00\x1f\xff\x00\x00\x00\x03\xff\xff\x00\x00\x00\x0f\xff\xff\x00\x00\x00\x3f\xff\xff\x00\x00\x00\xff\xff\xff\x00\x00\x01\xff\xff\xff\x00\x00\x00\x7f\xff\xff\x00\x00\x00\x3f\xff\xff\x00\x00\x00\x3f\xff\xfe\x00\x00\x00\x7f\xff\xfe\x00\x00\x00\xff\xff\xfe\x00\x00\x01\xff\xff\xff\x00\x00\x03\xff\x81\xff\x00\x00\x03\xf8\x01\xff\x80\x00\x01\xfe\x00\xff\xc0\x00\x01\xff\x00\x7f\xe0\x00\x00\xfe\x00\x3f\xe0\x00\x00\x38\x00\x03\xe0\x00\x00\x00\x00\x07\xe0\x00\x00\x00\x00\x03\xc0\x00",
];

pub static BODY_SIDE_RUNNING: CharBody = CharBody {
    sprite: Sprite {
        width: 42,
        height: 21,
        frames: BODY_SIDE_RUNNING_FRAMES,
        fill_frames: Some(BODY_SIDE_RUNNING_FILL_FRAMES),
    },
    anchor_x: 21,
    anchor_y: 21,
    head_x: 14,
    head_y: 6,
    tail_x: 33,
    tail_y: 4,
    speed: 10.0,
    extra_frames: 0,
    drips: &[(7, 7), (20, 13), (31, 8)],
};

const BODY_SIDE_SITTING_FRAMES: &[&[u8]] = &[
    b"\x00\x02\x00\x10\x01\x00\x10\x00\x80\x10\x00\x40\x10\x00\x20\x10\x00\x10\x10\x00\x10\x08\x00\x08\x08\x00\x08\x08\x00\x04\x08\x00\x00\x08\x00\x00\x08\x00\x00\x10\x00\x00\x10\x00\x00\x11\x00\x04\x61\x00\x08\x83\x00\x08\x7c\xff\xf0",
];

const BODY_SIDE_SITTING_FILL_FRAMES: &[&[u8]] = &[
    b"\x03\xfe\x00\x07\xff\x00\x0f\xff\x80\x1f\xff\xc0\x1f\xff\xe0\x1f\xff\xf0\x1f\xff\xf0\x0f\xff\xf8\x0f\xff\xf8\x0f\xff\xfc\x0f\xff\xfc\x0f\xff\xfc\x0f\xff\xfc\x1f\xff\xfc\x1f\xff\xfc\x1f\xff\xfc\x7f\xff\xf8\xff\xff\xf8\x7c\xff\xf0",
];

pub static BODY_SIDE_SITTING: CharBody = CharBody {
    sprite: Sprite {
        width: 22,
        height: 19,
        frames: BODY_SIDE_SITTING_FRAMES,
        fill_frames: Some(BODY_SIDE_SITTING_FILL_FRAMES),
    },
    anchor_x: 9,
    anchor_y: 19,
    head_x: 10,
    head_y: 1,
    tail_x: 23,
    tail_y: 12,
    speed: 1.0,
    extra_frames: 0,
    drips: &[(3, 7), (19, 9)],
};

const BODY_SIDE_SITTING2_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x80\x00\x08\x00\x80\x00\x08\x00\x40\x00\x08\x00\x20\x00\x08\x00\x10\x00\x04\x00\x08\x00\x04\x00\x04\x00\x04\x00\x04\x00\x02\x00\x02\x00\x02\x00\x02\x00\x02\x00\x02\x00\x06\x00\x01\x00\x06\x01\x01\x00\x0a\x01\x00\x80\x12\x22\x20\x00\x12\x22\x40\x00\x62\x22\x80\x00\x82\x23\x80\x80\x85\xde\x43\x00\x78\x00\x3c\x00",
];

const BODY_SIDE_SITTING2_FILL_FRAMES: &[&[u8]] = &[
    b"\x03\xff\x00\x00\x07\xff\x80\x00\x0f\xff\xc0\x00\x0f\xff\xe0\x00\x0f\xff\xf0\x00\x07\xff\xf8\x00\x07\xff\xfc\x00\x07\xff\xfc\x00\x03\xff\xfe\x00\x03\xff\xfe\x00\x03\xff\xfe\x00\x07\xff\xff\x00\x07\xff\xff\x00\x0f\xff\xff\x80\x1f\xff\xff\x80\x1f\xff\xff\x80\x7f\xff\xff\x80\xff\xff\xff\x80\xfd\xde\x7f\x00\x78\x00\x3c\x00",
];

pub static BODY_SIDE_SITTING2: CharBody = CharBody {
    sprite: Sprite {
        width: 25,
        height: 20,
        frames: BODY_SIDE_SITTING2_FRAMES,
        fill_frames: Some(BODY_SIDE_SITTING2_FILL_FRAMES),
    },
    anchor_x: 12,
    anchor_y: 20,
    head_x: 12,
    head_y: 0,
    tail_x: 25,
    tail_y: 15,
    speed: 1.0,
    extra_frames: 0,
    drips: &[(4, 5), (21, 10)],
};

const BODY_SIDE_SITTING_LEGOUT_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x1e\x00\x00\x00\x01\x80\x00\x00\x00\x40\x00\x00\x00\x20\x00\x00\x00\x10\x00\x00\x00\x08\x00\x78\x00\x04\x00\x0c\x00\x04\x00\x14\x00\x02\x00\x24\x02\x02\x00\x44\x02\x01\x40\x84\x44\x40\xa3\x04\x44\x80\x9c\x04\x45\x00\x80\x04\x47\x01\x80\x1f\xbc\x86\x7f\xe0\x00\x78",
];

const BODY_SIDE_SITTING_LEGOUT_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x1e\x00\x00\x00\x3f\x80\x00\x00\xff\xc0\x00\x03\xff\xe0\x00\x0f\xff\xf0\x00\x1f\xff\xf8\x00\x3f\xff\xfc\x00\x0f\xff\xfc\x00\x1f\xff\xfe\x00\x3f\xff\xfe\x00\x7f\xff\xff\x40\xff\xff\xff\xe3\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xbc\xfe\x7f\xe0\x00\x78",
];

pub static BODY_SIDE_SITTING_LEGOUT: CharBody = CharBody {
    sprite: Sprite {
        width: 32,
        height: 17,
        frames: BODY_SIDE_SITTING_LEGOUT_FRAMES,
        fill_frames: Some(BODY_SIDE_SITTING_LEGOUT_FILL_FRAMES),
    },
    anchor_x: 18,
    anchor_y: 17,
    head_x: 16,
    head_y: 7,
    tail_x: 32,
    tail_y: 12,
    speed: 1.0,
    extra_frames: 0,
    drips: &[(10, 7), (29, 10)],
};

const BODY_SIDE_STANDING_FRAMES: &[&[u8]] = &[
    b"\x00\x01\xfc\x00\x00\x06\x03\xc0\x00\x78\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x60\x00\x00\x40\x10\x00\x00\x40\x08\x00\x00\x20\x08\x00\x00\x10\x08\x00\x00\x08\x08\x00\x00\x08\x08\x01\x00\x08\x10\x02\x80\x08\x10\x04\x80\x08\x20\x04\x40\x08\x20\x04\x40\x10\x40\x08\x44\x10\x82\x08\x46\x10\x86\x10\x85\x10\x79\xe0\x78\xe0",
];

const BODY_SIDE_STANDING_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x01\xfc\x00\x00\x07\xff\xc0\x00\x7f\xff\x80\x01\xff\xff\x80\x01\xff\xff\xc0\x03\xff\xff\xc0\x03\xff\xff\xc0\x07\xff\xff\xc0\x07\xff\xff\xe0\x07\xff\xff\xf0\x0f\xff\xff\xf8\x0f\xff\xff\xf8\x0f\xff\xff\xf8\x1f\xfe\xff\xf8\x1f\xfc\xff\xf8\x3f\xfc\x7f\xf8\x3f\xfc\x7f\xf0\x7f\xf8\x7f\xf0\xff\xf8\x7f\xf0\xff\xf0\xfd\xf0\x79\xe0\x78\xe0",
];

pub static BODY_SIDE_STANDING: CharBody = CharBody {
    sprite: Sprite {
        width: 29,
        height: 21,
        frames: BODY_SIDE_STANDING_FRAMES,
        fill_frames: Some(BODY_SIDE_STANDING_FILL_FRAMES),
    },
    anchor_x: 15,
    anchor_y: 21,
    head_x: 7,
    head_y: 6,
    tail_x: 26,
    tail_y: 4,
    speed: 1.0,
    extra_frames: 0,
    drips: &[(14, 14), (28, 16), (23, 2)],
};

const BODY_SIDE_WALKING_FRAMES: &[&[u8]] = &[
    b"\x00\x01\xfc\x00\x00\x06\x03\xc0\x00\x78\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x60\x00\x00\x40\x10\x00\x00\x40\x08\x00\x00\x20\x08\x00\x00\x10\x08\x00\x00\x10\x08\x00\x00\x10\x10\x01\x00\x10\x10\x02\x80\x10\x10\x04\x80\x10\x20\x04\x42\x10\x20\x82\x45\x10\x41\x42\x85\x08\x82\x42\x89\x08\x84\x22\x88\x88\x78\x1c\x70\x70",
    b"\x00\x01\xf8\x00\x00\x0e\x07\xc0\x00\x70\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x60\x00\x00\x40\x10\x00\x00\x40\x08\x00\x00\x20\x08\x00\x00\x10\x08\x00\x00\x10\x08\x00\x00\x10\x08\x03\x00\x10\x10\x04\x80\x10\x10\x08\x80\x10\x10\x08\x40\x20\x10\x84\x40\x10\x20\x84\x42\x08\x20\xc8\x85\x90\x21\x30\x84\x60\x1e\x00\x78\x00",
    b"\x00\x01\xf8\x00\x00\x1e\x07\xc0\x00\x60\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x60\x00\x00\x40\x10\x00\x00\x40\x08\x00\x00\x20\x08\x00\x00\x10\x08\x00\x00\x10\x08\x00\x00\x10\x08\x03\x00\x10\x08\x04\x80\x20\x08\x08\x80\x20\x08\x08\x40\x20\x08\x08\x41\x10\x04\x10\x21\x90\x04\x20\x21\x60\x04\x20\x22\x00\x03\xc0\x1c\x00",
    b"\x00\x01\xf8\x00\x00\x0e\x07\xc0\x00\x70\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x60\x00\x00\x40\x10\x00\x00\x40\x08\x00\x00\x20\x08\x00\x00\x10\x08\x00\x00\x10\x08\x00\x00\x10\x08\x03\x00\x20\x10\x04\x80\x20\x10\x04\x80\x40\x20\x08\x40\x40\x40\x08\x24\x20\x42\x08\x14\x20\x25\x08\x0a\x20\x18\x88\x02\x20\x00\x70\x01\xc0",
    b"\x00\x01\xfc\x00\x00\x06\x03\xc0\x00\x78\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x60\x00\x00\x40\x10\x00\x00\x40\x08\x00\x00\x20\x08\x00\x00\x10\x08\x00\x00\x10\x08\x00\x00\x10\x10\x01\x00\x10\x10\x02\x80\x20\x10\x04\x84\x20\x20\x08\x84\x20\x20\x09\x0a\x10\x41\x05\x0a\x10\x82\x84\x89\x10\x44\x88\x71\x10\x38\x70\x00\xe0",
];

const BODY_SIDE_WALKING_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x01\xfc\x00\x00\x07\xff\xc0\x00\xff\xff\xc0\x03\xff\xff\xc0\x0f\xff\xff\xc0\x3f\xff\xff\xc0\x7f\xff\xff\xc0\x1f\xff\xff\xc0\x0f\xff\xff\xe0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x1f\xff\xff\xf0\x1f\xfe\xff\xf0\x1f\xfc\xff\xf0\x3f\xfc\x7f\xf0\x3f\xfe\x7d\xf0\x7f\x7e\xfd\xf8\xfe\x7e\xf9\xf8\xfc\x3e\xf8\xf8\x78\x1c\x70\x70",
    b"\x00\x01\xf8\x00\x00\x0f\xff\xc0\x00\xff\xff\xc0\x03\xff\xff\xc0\x0f\xff\xff\xc0\x3f\xff\xff\xc0\x7f\xff\xff\xc0\x1f\xff\xff\xc0\x0f\xff\xff\xe0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x1f\xfc\xff\xf0\x1f\xf8\xff\xf0\x1f\xf8\x7f\xe0\x1f\xfc\x7f\xf0\x3f\xfc\x7f\xf8\x3f\xf8\xfd\xf0\x3f\x30\xfc\x60\x1e\x00\x78\x00",
    b"\x00\x01\xf8\x00\x00\x1f\xff\xc0\x00\xff\xff\xc0\x03\xff\xff\xc0\x0f\xff\xff\xc0\x3f\xff\xff\xc0\x7f\xff\xff\xc0\x1f\xff\xff\xc0\x0f\xff\xff\xe0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x0f\xfc\xff\xe0\x0f\xf8\xff\xe0\x0f\xf8\x7f\xe0\x0f\xf8\x7f\xf0\x07\xf0\x3f\xf0\x07\xe0\x3f\x60\x07\xe0\x3e\x00\x03\xc0\x1c\x00",
    b"\x00\x01\xf8\x00\x00\x0f\xff\xc0\x00\xff\xff\xc0\x03\xff\xff\xc0\x0f\xff\xff\xc0\x3f\xff\xff\xc0\x7f\xff\xff\xc0\x1f\xff\xff\xc0\x0f\xff\xff\xe0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x0f\xff\xff\xe0\x1f\xfc\xff\xe0\x1f\xfc\xff\xc0\x3f\xf8\x7f\xc0\x7f\xf8\x3f\xe0\x7f\xf8\x1f\xe0\x3d\xf8\x0b\xe0\x18\xf8\x03\xe0\x00\x70\x01\xc0",
    b"\x00\x01\xfc\x00\x00\x07\xff\xc0\x00\xff\xff\xc0\x03\xff\xff\xc0\x0f\xff\xff\xc0\x3f\xff\xff\xc0\x7f\xff\xff\xc0\x1f\xff\xff\xc0\x0f\xff\xff\xe0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x0f\xff\xff\xf0\x1f\xff\xff\xf0\x1f\xfe\xff\xe0\x1f\xfc\xff\xe0\x3f\xf8\xff\xe0\x3f\xf9\xfb\xf0\x7f\xfd\xfb\xf0\xfe\xfc\xf9\xf0\x7c\xf8\x71\xf0\x38\x70\x00\xe0",
];

pub static BODY_SIDE_WALKING: CharBody = CharBody {
    sprite: Sprite {
        width: 29,
        height: 21,
        frames: BODY_SIDE_WALKING_FRAMES,
        fill_frames: Some(BODY_SIDE_WALKING_FILL_FRAMES),
    },
    anchor_x: 15,
    anchor_y: 21,
    head_x: 7,
    head_y: 6,
    tail_x: 26,
    tail_y: 4,
    speed: 8.0,
    extra_frames: 0,
    drips: &[(14, 13), (26, 11), (23, 2)],
};

const BODY_SIDE_WITCH_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x30\x00\x00\x00\x1f\xf8\x00\x00\x07\xff\xfc\x00\x00\x03\x3e\x1e\x00\x00\x03\xf8\x0f\x00\x00\x03\xf0\x0f\x00\x00\x03\xb0\x07\x80\x00\x03\x90\x07\x80\x00\x07\x80\x07\xc0\x00\x07\x80\x03\xc0\x00\x0f\x80\x03\xc0\x00\x1f\x80\x03\xc0\x00\x3f\x00\x03\xc0\x00\x7f\x00\x01\xc0\x01\xff\x10\x01\xc0\x07\xfe\x10\x01\x80\x1f\xfe\x30\x07\x80\xff\xff\xcf\xff\x00",
];

const BODY_SIDE_WITCH_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x30\x00\x00\x00\x1f\xf8\x00\x00\x07\xff\xfc\x00\x00\x03\xff\xfe\x00\x00\x03\xff\xff\x00\x00\x03\xff\xff\x00\x00\x03\xff\xff\x80\x00\x03\xff\xff\x80\x00\x07\xff\xff\xc0\x00\x07\xff\xff\xc0\x00\x0f\xff\xff\xc0\x00\x1f\xff\xff\xc0\x00\x3f\xff\xff\xc0\x00\x7f\xff\xff\xc0\x01\xff\xff\xff\xc0\x07\xff\xff\xff\x80\x1f\xff\xff\xff\x80\xff\xff\xcf\xff\x00",
];

pub static BODY_SIDE_WITCH: CharBody = CharBody {
    sprite: Sprite {
        width: 34,
        height: 18,
        frames: BODY_SIDE_WITCH_FRAMES,
        fill_frames: Some(BODY_SIDE_WITCH_FILL_FRAMES),
    },
    anchor_x: 24,
    anchor_y: 18,
    head_x: 20,
    head_y: 1,
    tail_x: 34,
    tail_y: 12,
    speed: 1.0,
    extra_frames: 0,
    drips: &[(8, 13), (33, 15)],
};

const EYES_FRONT_ALOOF_FRAMES: &[&[u8]] = &[
    b"\x20\x10\x40\x20\x48\x24\xcc\x66\x30\x18",
    b"\x00\x00\x20\x10\x40\x20\xcc\x66\x30\x18",
    b"\x00\x00\x00\x00\x20\x10\xcc\x66\x30\x18",
    b"\x00\x00\x00\x00\x00\x00\xfc\x7e\x30\x18",
    b"\x00\x00\x00\x00\x20\x10\xcc\x66\x30\x18",
    b"\x00\x00\x20\x10\x40\x20\xcc\x66\x30\x18",
];

pub static EYES_FRONT_ALOOF: CharPart = CharPart {
    sprite: Sprite {
        width: 15,
        height: 5,
        frames: EYES_FRONT_ALOOF_FRAMES,
        fill_frames: None,
    },
    anchor_x: 7,
    anchor_y: 3,
    speed: 6.0,
    extra_frames: 20,
};

const EYES_FRONT_ALOOF_AHEAD_FRAMES: &[&[u8]] = &[
    b"\x40\x20\x80\x40\x90\x48\x9c\x4e\x60\x30",
    b"\x00\x00\x40\x20\x80\x40\x9c\x4e\x60\x30",
    b"\x00\x00\x00\x00\x40\x20\x9c\x4e\x60\x30",
    b"\x00\x00\x00\x00\x00\x00\xfc\x7e\x60\x30",
    b"\x00\x00\x00\x00\x40\x20\x9c\x4e\x60\x30",
    b"\x00\x00\x40\x20\x80\x40\x9c\x4e\x60\x30",
];

/// `EYES_FRONT_ALOOF` looking the way it faces.
pub static EYES_FRONT_ALOOF_AHEAD: CharPart = CharPart {
    sprite: Sprite {
        width: 15,
        height: 5,
        frames: EYES_FRONT_ALOOF_AHEAD_FRAMES,
        fill_frames: None,
    },
    anchor_x: 7,
    anchor_y: 3,
    speed: 6.0,
    extra_frames: 20,
};

const EYES_FRONT_ALOOF_BACK_FRAMES: &[&[u8]] = &[
    b"\x10\x08\x20\x10\x24\x12\xe4\x72\x18\x0c",
    b"\x00\x00\x10\x08\x20\x10\xe4\x72\x18\x0c",
    b"\x00\x00\x00\x00\x10\x08\xe4\x72\x18\x0c",
    b"\x00\x00\x00\x00\x00\x00\xfc\x7e\x18\x0c",
    b"\x00\x00\x00\x00\x10\x08\xe4\x72\x18\x0c",
    b"\x00\x00\x10\x08\x20\x10\xe4\x72\x18\x0c",
];

/// `EYES_FRONT_ALOOF` looking back the other way.
pub static EYES_FRONT_ALOOF_BACK: CharPart = CharPart {
    sprite: Sprite {
        width: 15,
        height: 5,
        frames: EYES_FRONT_ALOOF_BACK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 7,
    anchor_y: 3,
    speed: 6.0,
    extra_frames: 20,
};

const EYES_FRONT_HAPPY_FRAMES: &[&[u8]] = &[
    b"\x78\x3c\x84\x42",
];

pub static EYES_FRONT_HAPPY: CharPart = CharPart {
    sprite: Sprite {
        width: 15,
        height: 2,
        frames: EYES_FRONT_HAPPY_FRAMES,
        fill_frames: None,
    },
    anchor_x: 7,
    anchor_y: 2,
    speed: 1.0,
    extra_frames: 0,
};

const EYES_FRONT_LOOKAROUND_FRAMES: &[&[u8]] = &[
    b"\x00\x02\x00\x02\x05\x00\x05\x05\x00\x05\x05\x80\x1d\x02\x00\x06\x00\x00",
    b"\x00\x04\x00\x04\x0a\x00\x0a\x0a\x00\x0a\x0b\x00\x3a\x04\x00\x0c\x00\x00",
    b"\x00\x00\x00\x08\x08\x00\x14\x14\x00\x14\x14\x00\x74\x17\x00\x18\x0c\x00",
    b"\x10\x00\x00\x28\x10\x00\x28\x28\x00\x68\x28\x00\x10\x2e\x00\x00\x18\x00",
    b"\x20\x00\x00\x50\x20\x00\x50\x50\x00\xd0\x50\x00\x20\x5c\x00\x00\x30\x00",
    b"\x10\x00\x00\x28\x10\x00\x28\x28\x00\x68\x28\x00\x10\x2e\x00\x00\x18\x00",
    b"\x00\x00\x00\x08\x08\x00\x14\x14\x00\x14\x14\x00\x74\x17\x00\x18\x0c\x00",
    b"\x00\x04\x00\x04\x0a\x00\x0a\x0a\x00\x0a\x0b\x00\x3a\x04\x00\x0c\x00\x00",
];

pub static EYES_FRONT_LOOKAROUND: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 6,
        frames: EYES_FRONT_LOOKAROUND_FRAMES,
        fill_frames: None,
    },
    anchor_x: 9,
    anchor_y: 2,
    speed: 8.0,
    extra_frames: 8,
};

const EYES_FRONT_NEUTRAL_FRAMES: &[&[u8]] = &[
    b"\x4c\x13\x00\xc4\x11\x80\x38\x0e\x00",
    b"\x00\x00\x00\xcc\x13\x80\x38\x0e\x00",
    b"\x00\x00\x00\x00\x00\x00\xfc\x1f\x80",
    b"\x00\x00\x00\xcc\x13\x80\x38\x0e\x00",
];

pub static EYES_FRONT_NEUTRAL: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 3,
        frames: EYES_FRONT_NEUTRAL_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 1,
    speed: 5.0,
    extra_frames: 20,
};

const EYES_FRONT_NEUTRAL_AHEAD_FRAMES: &[&[u8]] = &[
    b"\xb8\x17\x00\x9c\x13\x80\x70\x0e\x00",
    b"\x00\x00\x00\xbc\x17\x80\x70\x0e\x00",
    b"\x00\x00\x00\xfc\x1f\x80\x00\x00\x00",
    b"\x00\x00\x00\xbc\x17\x80\x70\x0e\x00",
];

/// `EYES_FRONT_NEUTRAL` looking the way it faces.
pub static EYES_FRONT_NEUTRAL_AHEAD: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 3,
        frames: EYES_FRONT_NEUTRAL_AHEAD_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 1,
    speed: 5.0,
    extra_frames: 20,
};

const EYES_FRONT_NEUTRAL_BACK_FRAMES: &[&[u8]] = &[
    b"\x6c\x0d\x80\xe4\x1c\x80\x38\x0f\x00",
    b"\x00\x00\x00\xec\x1d\x80\x38\x0f\x00",
    b"\x00\x00\x00\xfc\x1f\x80\x00\x00\x00",
    b"\x00\x00\x00\xec\x1d\x80\x38\x0f\x00",
];

/// `EYES_FRONT_NEUTRAL` looking back the other way.
pub static EYES_FRONT_NEUTRAL_BACK: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 3,
        frames: EYES_FRONT_NEUTRAL_BACK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 1,
    speed: 5.0,
    extra_frames: 20,
};

const EYES_FRONT_NEUTRAL2_FRAMES: &[&[u8]] = &[
    b"\x60\x03\x00\xe8\x0b\x80\xe4\x19\x80\x38\x0e\x00",
    b"\x00\x00\x00\xe8\x0b\x80\xe4\x19\x80\x38\x0e\x00",
    b"\x00\x00\x00\x00\x00\x00\xec\x1b\x80\x38\x0e\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\xfc\x1f\x80",
    b"\x00\x00\x00\x00\x00\x00\xec\x1b\x80\x38\x0e\x00",
    b"\x00\x00\x00\xe8\x0b\x80\xe4\x19\x80\x38\x0e\x00",
];

pub static EYES_FRONT_NEUTRAL2: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 4,
        frames: EYES_FRONT_NEUTRAL2_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 2,
    speed: 5.0,
    extra_frames: 20,
};

const EYES_FRONT_SLEEPY_FRAMES: &[&[u8]] = &[
    b"\xc4\x11\x80\x38\x0e\x00",
    b"\x80\x00\x80\x7c\x1f\x00",
    b"\x80\x00\x80\x7c\x1f\x00",
    b"\x80\x00\x80\x7c\x1f\x00",
];

/// `EYES_FRONT_NEUTRAL` with the lids drooping, in long, heavy blinks.
pub static EYES_FRONT_SLEEPY: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 2,
        frames: EYES_FRONT_SLEEPY_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 0,
    speed: 3.0,
    extra_frames: 9,
};

/// A sprite frame `width` px wide, flipped left to right.
const fn mirrored<const N: usize>(frame: &[u8; N], width: usize) -> [u8; N] {
    let stride = width.div_ceil(8);
    let mut out = [0; N];
    let mut i = 0;
    while i < N / stride * width {
        let (y, x) = (i / width, i % width);
        if frame[y * stride + x / 8] >> (7 - x % 8) & 1 != 0 {
            let to = width - 1 - x;
            out[y * stride + to / 8] |= 1 << (7 - to % 8);
        }
        i += 1;
    }
    out
}

/// A front-facing blink: open, closing, nearly shut, shut.
type FrontLook = [[u8; 12]; 4];

/// The same look the other way: the front head and its eyes are symmetrical.
const fn mirrored_look(look: &FrontLook) -> FrontLook {
    [
        mirrored(&look[0], 17),
        mirrored(&look[1], 17),
        mirrored(&look[2], 17),
        mirrored(&look[3], 17),
    ]
}

const FRONT_LOOK_OUT: FrontLook = [
    *b"\x38\x0e\x00\x70\x07\x00\xf2\x27\x80\x3c\x1e\x00",
    *b"\x00\x00\x00\x78\x0f\x00\xf2\x27\x80\x3c\x1e\x00",
    *b"\x00\x00\x00\x78\x0f\x00\xfe\x3f\x80\x00\x00\x00",
    *b"\x00\x00\x00\x00\x00\x00\xfe\x3f\x80\x00\x00\x00",
];
const FRONT_LOOK_AHEAD: FrontLook = [
    *b"\x38\x0e\x00\x3c\x0f\x00\xbe\x2f\x80\x7c\x1e\x00",
    *b"\x00\x00\x00\x3c\x0f\x00\xbe\x2f\x80\x7c\x1e\x00",
    *b"\x00\x00\x00\x3c\x0f\x00\xfe\x3f\x80\x00\x00\x00",
    *b"\x00\x00\x00\x00\x00\x00\xfe\x3f\x80\x00\x00\x00",
];
const FRONT_LOOK_UP: FrontLook = [
    *b"\x24\x12\x00\x66\x33\x00\xfe\x3f\x80\x3c\x1e\x00",
    *b"\x24\x12\x00\xe6\x33\x80\x7c\x1f\x00\x00\x00\x00",
    *b"\x00\x00\x00\xe6\x33\x80\x7c\x1f\x00\x00\x00\x00",
    *b"\x00\x00\x00\xfe\x3f\x80\x00\x00\x00\x00\x00\x00",
];
const FRONT_LOOK_UP_AHEAD: FrontLook = [
    *b"\x0c\x06\x00\x4e\x27\x00\xfe\x3f\x80\x3c\x1e\x00",
    *b"\x0c\x06\x00\xce\x27\x80\x7c\x1f\x00\x00\x00\x00",
    *b"\x00\x00\x00\xce\x27\x80\x7c\x1f\x00\x00\x00\x00",
    *b"\x00\x00\x00\xfe\x3f\x80\x00\x00\x00\x00\x00\x00",
];
const FRONT_LOOK_DOWN: FrontLook = [
    *b"\x3c\x1e\x00\x7e\x3f\x00\xe6\x33\x80\x24\x12\x00",
    *b"\x00\x00\x00\x7e\x3f\x00\xe6\x33\x80\x24\x12\x00",
    *b"\x00\x00\x00\x7e\x3f\x00\xe6\x33\x80\x00\x00\x00",
    *b"\x00\x00\x00\x00\x00\x00\xfe\x3f\x80\x00\x00\x00",
];
const FRONT_LOOK_DOWN_AHEAD: FrontLook = [
    *b"\x3c\x1e\x00\x7e\x3f\x00\x9e\x27\x80\x1c\x06\x00",
    *b"\x00\x00\x00\x7e\x3f\x00\x9e\x27\x80\x1c\x06\x00",
    *b"\x00\x00\x00\x7e\x3f\x00\x9e\x27\x80\x00\x00\x00",
    *b"\x00\x00\x00\x00\x00\x00\xfe\x3f\x80\x00\x00\x00",
];
const FRONT_LOOK_STARE: FrontLook = [
    *b"\x64\x13\x00\x66\x33\x00\x34\x16\x00\x18\x0c\x00",
    *b"\x00\x00\x00\x66\x33\x00\x34\x16\x00\x18\x0c\x00",
    *b"\x00\x00\x00\x76\x37\x00\x3c\x1e\x00\x00\x00\x00",
    *b"\x00\x00\x00\xfe\x3f\x80\x00\x00\x00\x00\x00\x00",
];
const FRONT_LOOK_BACK: FrontLook = mirrored_look(&FRONT_LOOK_AHEAD);
const FRONT_LOOK_UP_BACK: FrontLook = mirrored_look(&FRONT_LOOK_UP_AHEAD);
const FRONT_LOOK_DOWN_BACK: FrontLook = mirrored_look(&FRONT_LOOK_DOWN_AHEAD);

const EYES_FRONT_OUT_FRAMES: &[&[u8]] = &[
    &FRONT_LOOK_OUT[0],
    &FRONT_LOOK_OUT[1],
    &FRONT_LOOK_OUT[2],
    &FRONT_LOOK_OUT[3],
    &FRONT_LOOK_OUT[2],
    &FRONT_LOOK_OUT[1],
];

/// Looking straight out of the screen.
pub static EYES_FRONT_OUT: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 4,
        frames: EYES_FRONT_OUT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 2,
    speed: 6.0,
    extra_frames: 24,
};

const EYES_FRONT_AHEAD_FRAMES: &[&[u8]] = &[
    &FRONT_LOOK_AHEAD[0],
    &FRONT_LOOK_AHEAD[1],
    &FRONT_LOOK_AHEAD[2],
    &FRONT_LOOK_AHEAD[3],
    &FRONT_LOOK_AHEAD[2],
    &FRONT_LOOK_AHEAD[1],
];

/// `EYES_FRONT_OUT` turned to the left, the way an unmirrored cat faces.
pub static EYES_FRONT_AHEAD: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 4,
        frames: EYES_FRONT_AHEAD_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 2,
    speed: 6.0,
    extra_frames: 24,
};

const EYES_FRONT_BACK_FRAMES: &[&[u8]] = &[
    &FRONT_LOOK_BACK[0],
    &FRONT_LOOK_BACK[1],
    &FRONT_LOOK_BACK[2],
    &FRONT_LOOK_BACK[3],
    &FRONT_LOOK_BACK[2],
    &FRONT_LOOK_BACK[1],
];

/// `EYES_FRONT_OUT` turned the other way.
pub static EYES_FRONT_BACK: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 4,
        frames: EYES_FRONT_BACK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 2,
    speed: 6.0,
    extra_frames: 24,
};

const EYES_FRONT_UP_FRAMES: &[&[u8]] = &[
    &FRONT_LOOK_UP[0],
    &FRONT_LOOK_UP[1],
    &FRONT_LOOK_UP[2],
    &FRONT_LOOK_UP[3],
    &FRONT_LOOK_UP[2],
    &FRONT_LOOK_UP[1],
];

/// `EYES_FRONT_OUT` looking up.
pub static EYES_FRONT_UP: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 4,
        frames: EYES_FRONT_UP_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 2,
    speed: 6.0,
    extra_frames: 24,
};

const EYES_FRONT_UP_AHEAD_FRAMES: &[&[u8]] = &[
    &FRONT_LOOK_UP_AHEAD[0],
    &FRONT_LOOK_UP_AHEAD[1],
    &FRONT_LOOK_UP_AHEAD[2],
    &FRONT_LOOK_UP_AHEAD[3],
    &FRONT_LOOK_UP_AHEAD[2],
    &FRONT_LOOK_UP_AHEAD[1],
];

/// `EYES_FRONT_OUT` looking up and to the left.
pub static EYES_FRONT_UP_AHEAD: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 4,
        frames: EYES_FRONT_UP_AHEAD_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 2,
    speed: 6.0,
    extra_frames: 24,
};

const EYES_FRONT_UP_BACK_FRAMES: &[&[u8]] = &[
    &FRONT_LOOK_UP_BACK[0],
    &FRONT_LOOK_UP_BACK[1],
    &FRONT_LOOK_UP_BACK[2],
    &FRONT_LOOK_UP_BACK[3],
    &FRONT_LOOK_UP_BACK[2],
    &FRONT_LOOK_UP_BACK[1],
];

/// `EYES_FRONT_OUT` looking up and the other way.
pub static EYES_FRONT_UP_BACK: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 4,
        frames: EYES_FRONT_UP_BACK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 2,
    speed: 6.0,
    extra_frames: 24,
};

const EYES_FRONT_DOWN_FRAMES: &[&[u8]] = &[
    &FRONT_LOOK_DOWN[0],
    &FRONT_LOOK_DOWN[1],
    &FRONT_LOOK_DOWN[2],
    &FRONT_LOOK_DOWN[3],
    &FRONT_LOOK_DOWN[2],
    &FRONT_LOOK_DOWN[1],
];

/// `EYES_FRONT_OUT` looking down.
pub static EYES_FRONT_DOWN: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 4,
        frames: EYES_FRONT_DOWN_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 2,
    speed: 6.0,
    extra_frames: 24,
};

const EYES_FRONT_DOWN_AHEAD_FRAMES: &[&[u8]] = &[
    &FRONT_LOOK_DOWN_AHEAD[0],
    &FRONT_LOOK_DOWN_AHEAD[1],
    &FRONT_LOOK_DOWN_AHEAD[2],
    &FRONT_LOOK_DOWN_AHEAD[3],
    &FRONT_LOOK_DOWN_AHEAD[2],
    &FRONT_LOOK_DOWN_AHEAD[1],
];

/// `EYES_FRONT_OUT` looking down and to the left.
pub static EYES_FRONT_DOWN_AHEAD: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 4,
        frames: EYES_FRONT_DOWN_AHEAD_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 2,
    speed: 6.0,
    extra_frames: 24,
};

const EYES_FRONT_DOWN_BACK_FRAMES: &[&[u8]] = &[
    &FRONT_LOOK_DOWN_BACK[0],
    &FRONT_LOOK_DOWN_BACK[1],
    &FRONT_LOOK_DOWN_BACK[2],
    &FRONT_LOOK_DOWN_BACK[3],
    &FRONT_LOOK_DOWN_BACK[2],
    &FRONT_LOOK_DOWN_BACK[1],
];

/// `EYES_FRONT_OUT` looking down and the other way.
pub static EYES_FRONT_DOWN_BACK: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 4,
        frames: EYES_FRONT_DOWN_BACK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 2,
    speed: 6.0,
    extra_frames: 24,
};

const EYES_FRONT_STARE_FRAMES: &[&[u8]] = &[
    &FRONT_LOOK_STARE[0],
    &FRONT_LOOK_STARE[1],
    &FRONT_LOOK_STARE[2],
    &FRONT_LOOK_STARE[3],
    &FRONT_LOOK_STARE[2],
    &FRONT_LOOK_STARE[1],
];

/// `EYES_FRONT_OUT` staring straight out at the player.
pub static EYES_FRONT_STARE: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 4,
        frames: EYES_FRONT_STARE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 2,
    speed: 6.0,
    extra_frames: 24,
};

const EYES_FRONT_SHOCKED_FRAMES: &[&[u8]] = &[
    b"\x20\x08\x50\x14\x88\x22\xa8\x2a\x88\x22\x50\x14\x20\x08",
    b"\x00\x00\x20\x08\x50\x14\xa8\x2a\x88\x22\x50\x14\x20\x08",
    b"\x00\x00\x00\x00\x20\x08\x50\x14\xa8\x2a\x50\x14\x20\x08",
    b"\x00\x00\x00\x00\x00\x00\x20\x08\xf8\x3e\x50\x14\x20\x08",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x20\x08\xf8\x3e\x20\x08",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\xf8\x3e",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x20\x08\xf8\x3e\x20\x08",
    b"\x00\x00\x00\x00\x20\x08\x50\x14\xa8\x2a\x50\x14\x20\x08",
];

pub static EYES_FRONT_SHOCKED: CharPart = CharPart {
    sprite: Sprite {
        width: 15,
        height: 7,
        frames: EYES_FRONT_SHOCKED_FRAMES,
        fill_frames: None,
    },
    anchor_x: 7,
    anchor_y: 4,
    speed: 16.0,
    extra_frames: 40,
};

const EYES_FRONT_YELL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x88\x22\x70\x1c\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x08\x20\xf0\x1e\x00\x00\x00\x00\x00\x00\x01\x00",
    b"\x00\x00\x00\x00\x70\x1c\x88\x22\x00\x00\x00\x00\x01\x00\x02\x80\x00\x00",
    b"\x00\x00\x01\x00\x00\x00\x00\x00\x01\x00\x02\x80\x04\x40\x00\x00\x00\x00",
    b"\x01\x00\x00\x00\x00\x00\x01\x00\x02\x80\x04\x40\x04\x40\x05\x40\x03\x80",
    b"\x00\x00\x01\x00\x00\x00\x00\x00\x01\x00\x02\x80\x04\x40\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x70\x1c\x88\x22\x00\x00\x00\x00\x01\x00\x02\x80\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x08\x20\xf0\x1e\x00\x00\x00\x00\x00\x00\x01\x00",
];

pub static EYES_FRONT_YELL: CharPart = CharPart {
    sprite: Sprite {
        width: 15,
        height: 9,
        frames: EYES_FRONT_YELL_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 5,
    speed: 4.0,
    extra_frames: 8,
};

const EYES_LICKING_FRAMES: &[&[u8]] = &[
    b"\x18\x38\x24\x44\x00\x00\x00\x00\x00\x00\x00\x00\x0f\x00\x1f\x00\x1e\x00\x1e\x00\x06\x00",
    b"\x18\x38\x24\x44\x00\x00\x00\x00\x00\x00\x00\x00\x1e\x00\x3e\x00\x3c\x00\x3c\x00\x0c\x00",
    b"\x18\x38\x24\x44\x00\x00\x00\x00\x00\x00\x00\x00\x3c\x00\x7c\x00\x78\x00\x78\x00\x30\x00",
    b"\x18\x38\x24\x44\x00\x00\x00\x00\x00\x00\x00\x00\x3c\x00\x7c\x00\x78\x00\x78\x00\x60\x00",
    b"\x18\x38\x24\x44\x00\x00\x00\x00\x00\x00\x00\x00\x3c\x00\x7c\x00\x78\x00\xe0\x00\x00\x00",
    b"\x18\x38\x24\x44\x00\x00\x00\x00\x00\x00\x00\x00\x3c\x00\x7c\x00\x78\x00\x00\x00\x00\x00",
    b"\x18\x38\x24\x44\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x1f\x00\x1e\x00\x00\x00\x00\x00",
    b"\x18\x38\x24\x44\x00\x00\x00\x00\x00\x00\x00\x00\x0e\x00\x1f\x00\x1e\x00\x0c\x00\x00\x00",
];

pub static EYES_LICKING: CharPart = CharPart {
    sprite: Sprite {
        width: 14,
        height: 11,
        frames: EYES_LICKING_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 0,
    speed: 4.0,
    extra_frames: 0,
};

const EYES_SHUT_FRAMES: &[&[u8]] = &[
    b"\x80\x10\x70\xe0",
];

pub static EYES_SHUT: CharPart = CharPart {
    sprite: Sprite {
        width: 12,
        height: 2,
        frames: EYES_SHUT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

const EYES_SIDE_ALOOF_FRAMES: &[&[u8]] = &[
    b"\x20\x20\x10\x10\x50\x50\xd8\x58\x20\x20",
    b"\x00\x00\x20\x20\x10\x10\xd8\x58\x20\x20",
    b"\x00\x00\x00\x00\x00\x00\xd8\x58\x20\x20",
    b"\x00\x00\x00\x00\x00\x00\xf8\x78\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\xd8\x58\x20\x20",
    b"\x00\x00\x20\x20\x10\x10\xd8\x58\x20\x20",
];

pub static EYES_SIDE_ALOOF: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 5,
        frames: EYES_SIDE_ALOOF_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 2,
    speed: 8.0,
    extra_frames: 30,
};

const EYES_SIDE_ALOOF_AHEAD_FRAMES: &[&[u8]] = &[
    b"\x40\x40\x20\x20\xa0\xa0\xb8\xb0\x40\x40",
    b"\x00\x00\x40\x40\x20\x20\xb8\xb0\x40\x40",
    b"\x00\x00\x00\x00\x00\x00\xb8\xb0\x40\x40",
    b"\x00\x00\x00\x00\x00\x00\xf8\xf0\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\xb8\xb0\x40\x40",
    b"\x00\x00\x40\x40\x20\x20\xb8\xb0\x40\x40",
];

/// `EYES_SIDE_ALOOF` looking out in front.
pub static EYES_SIDE_ALOOF_AHEAD: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 5,
        frames: EYES_SIDE_ALOOF_AHEAD_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 2,
    speed: 8.0,
    extra_frames: 30,
};

const EYES_SIDE_ALOOF_BACK_FRAMES: &[&[u8]] = &[
    b"\x10\x10\x08\x08\x28\x28\xe8\x68\x10\x10",
    b"\x00\x00\x10\x10\x08\x08\xe8\x68\x10\x10",
    b"\x00\x00\x00\x00\x00\x00\xe8\x68\x10\x10",
    b"\x00\x00\x00\x00\x00\x00\xf8\x78\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\xe8\x68\x10\x10",
    b"\x00\x00\x10\x10\x08\x08\xe8\x68\x10\x10",
];

/// `EYES_SIDE_ALOOF` looking back behind it.
pub static EYES_SIDE_ALOOF_BACK: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 5,
        frames: EYES_SIDE_ALOOF_BACK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 2,
    speed: 8.0,
    extra_frames: 30,
};

const EYES_SIDE_ANGRY_FRAMES: &[&[u8]] = &[
    b"\x20\x00\x10\x40\x00\x80\x40\x00\x40\x20\xd0\x60\x61\x78\x00\xe0",
    b"\x20\x00\x10\x40\x00\x80\x00\x00\x40\x00\xd0\x20\x61\x78\x00\xe0",
    b"\x20\x00\x10\x40\x00\x80\x00\x00\x00\x00\xf0\x00\x61\xf8\x00\xe0",
    b"\x20\x00\x10\x40\x00\x80\x00\x00\x00\x00\x00\x00\xf0\x00\x01\xf8",
    b"\x20\x00\x10\x40\x00\x80\x00\x00\x00\x00\xf0\x00\x61\xf8\x00\xe0",
    b"\x20\x00\x10\x40\x00\x80\x00\x00\x40\x00\xd0\x20\x61\x78\x00\xe0",
];

pub static EYES_SIDE_ANGRY: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 8,
        frames: EYES_SIDE_ANGRY_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 6,
    speed: 12.0,
    extra_frames: 40,
};

const EYES_SIDE_ANGRY_STARE_FRAMES: &[&[u8]] = &[
    b"\x20\x00\x10\x40\x00\x80\x40\x00\x60\x20\xe8\xb0\x71\xb8\x00\xf0",
    b"\x20\x00\x10\x40\x00\x80\x00\x00\x40\x00\xe8\x10\x71\xb8\x00\xf0",
    b"\x20\x00\x10\x40\x00\x80\x00\x00\x00\x00\xe8\x00\x31\xb8\x00\xe0",
    b"\x20\x00\x10\x40\x00\x80\x00\x00\x00\x00\xf8\x00\x01\xf8\x00\x00",
    b"\x20\x00\x10\x40\x00\x80\x00\x00\x00\x00\xe8\x00\x31\xb8\x00\xe0",
    b"\x20\x00\x10\x40\x00\x80\x00\x00\x40\x00\xe8\x10\x71\xb8\x00\xf0",
];

/// `EYES_SIDE_ANGRY` glaring at the player.
pub static EYES_SIDE_ANGRY_STARE: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 8,
        frames: EYES_SIDE_ANGRY_STARE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 6,
    speed: 12.0,
    extra_frames: 40,
};

const EYES_SIDE_ANNOYED_FRAMES: &[&[u8]] = &[
    b"\x40\x00\xd0\x40\x61\x78\x00\xe0",
    b"\x00\x00\xd0\x00\x61\x78\x00\xe0",
    b"\x00\x00\x00\x00\xe0\x00\x01\xf0",
    b"\x00\x00\xd0\x00\x61\x78\x00\xe0",
];

pub static EYES_SIDE_ANNOYED: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 4,
        frames: EYES_SIDE_ANNOYED_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 2,
    speed: 8.0,
    extra_frames: 40,
};

const EYES_SIDE_ANNOYED_BACK_FRAMES: &[&[u8]] = &[
    b"\x60\x00\xe8\xc0\x71\xd8\x00\xe0",
    b"\x00\x00\xe8\x00\x71\xd8\x00\xe0",
    b"\x00\x00\xf8\x00\x01\xf8\x00\x00",
    b"\x00\x00\xe8\x00\x71\xd8\x00\xe0",
];

/// `EYES_SIDE_ANNOYED` looking back behind it. There are none looking ahead:
/// the drawing has no room for it.
pub static EYES_SIDE_ANNOYED_BACK: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 4,
        frames: EYES_SIDE_ANNOYED_BACK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 2,
    speed: 8.0,
    extra_frames: 40,
};

const EYES_SIDE_DOWN_FRAMES: &[&[u8]] = &[
    b"\x70\xe0\xd1\xb8\x40\x30",
    b"\x00\x00\x70\xe0\xd1\xb8",
    b"\x00\x00\x00\x00\xf1\xf8",
    b"\x00\x00\x70\xe0\xd1\xb8",
];

pub static EYES_SIDE_DOWN: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 3,
        frames: EYES_SIDE_DOWN_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 1,
    speed: 8.0,
    extra_frames: 30,
};

const EYES_SIDE_HAPPY_FRAMES: &[&[u8]] = &[
    b"\x70\xf0\x89\x08",
];

pub static EYES_SIDE_HAPPY: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 2,
        frames: EYES_SIDE_HAPPY_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

const EYES_SIDE_HUGE_FRAMES: &[&[u8]] = &[
    b"\x60\x00\x91\xc0\x92\x20\x92\x20\x92\x20\x62\x20\x01\xc0",
    b"\x00\x00\x60\x00\x91\xc0\x92\x20\x92\x20\x62\x20\x01\xc0",
    b"\x00\x00\x00\x00\x00\x00\x60\x00\x91\xc0\x62\x20\x01\xc0",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x80\x00\x70\x20\x03\xc0",
    b"\x00\x00\x00\x00\x00\x00\x60\x00\x91\xc0\x62\x20\x01\xc0",
];

pub static EYES_SIDE_HUGE: CharPart = CharPart {
    sprite: Sprite {
        width: 11,
        height: 7,
        frames: EYES_SIDE_HUGE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 3,
    speed: 8.0,
    extra_frames: 24,
};

const EYES_SIDE_NEUTRAL_FRAMES: &[&[u8]] = &[
    b"\x50\xa0\xd1\xb8\x60\x70",
    b"\x00\x00\xd1\xb8\x60\x70",
    b"\x00\x00\x00\x00\xf1\xf8",
    b"\x00\x00\xd1\xb8\x60\x70",
];

pub static EYES_SIDE_NEUTRAL: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 3,
        frames: EYES_SIDE_NEUTRAL_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 1,
    speed: 5.0,
    extra_frames: 20,
};

const EYES_SIDE_NEUTRAL2_FRAMES: &[&[u8]] = &[
    b"\xd8\xd8\x4c\x4c\x38\x38",
    b"\x00\x00\xdc\xdc\x38\x38",
    b"\x00\x00\xfc\xfc\x00\x00",
    b"\x00\x00\xdc\xdc\x38\x38",
];

/// A rounder take on `EYES_SIDE_NEUTRAL`.
pub static EYES_SIDE_NEUTRAL2: CharPart = CharPart {
    sprite: Sprite {
        width: 14,
        height: 3,
        frames: EYES_SIDE_NEUTRAL2_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 1,
    speed: 6.0,
    extra_frames: 24,
};

const EYES_SIDE_IRKED_FRAMES: &[&[u8]] = &[
    b"\x00\x00\xd8\xdc\xd8\xdc\x70\x78",
    b"\x00\x00\xd8\xdc\x70\x78\x00\x00",
    b"\x00\x00\x00\x00\xf8\xfc\x00\x00",
    b"\x00\x00\xd8\xdc\x70\x78\x00\x00",
];

/// Irked: a flat, unimpressed stare.
pub static EYES_SIDE_IRKED: CharPart = CharPart {
    sprite: Sprite {
        width: 14,
        height: 4,
        frames: EYES_SIDE_IRKED_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 2,
    speed: 10.0,
    extra_frames: 40,
};

const EYES_SIDE_IRKED_AHEAD_FRAMES: &[&[u8]] = &[
    b"\xb8\xbc\xb8\xbc\x70\x78",
    b"\x00\x00\xb8\xbc\x70\x78",
    b"\x00\x00\xf8\xfc\x00\x00",
    b"\x00\x00\xb8\xbc\x70\x78",
];

/// `EYES_SIDE_IRKED` looking ahead.
pub static EYES_SIDE_IRKED_AHEAD: CharPart = CharPart {
    sprite: Sprite {
        width: 14,
        height: 3,
        frames: EYES_SIDE_IRKED_AHEAD_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 1,
    speed: 10.0,
    extra_frames: 40,
};

const EYES_SIDE_IRKED_BACK_FRAMES: &[&[u8]] = &[
    b"\xe8\xec\xe8\xec\x70\x78",
    b"\x00\x00\xe8\xec\x70\x78",
    b"\x00\x00\xf8\xfc\x00\x00",
    b"\x00\x00\xe8\xec\x70\x78",
];

/// `EYES_SIDE_IRKED` looking back behind it.
pub static EYES_SIDE_IRKED_BACK: CharPart = CharPart {
    sprite: Sprite {
        width: 14,
        height: 3,
        frames: EYES_SIDE_IRKED_BACK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 1,
    speed: 10.0,
    extra_frames: 40,
};

const EYES_SIDE_STARE_FRAMES: &[&[u8]] = &[
    b"\x60\x70\xd0\xd8\xd1\xd8\x60\xf0",
    b"\x00\x00\x60\x70\xd0\xd8\x60\xf0",
    b"\x00\x00\x00\x00\xf0\xf8\x60\xf0",
    b"\x00\x00\x00\x00\xf0\xf8\x00\x00",
    b"\x00\x00\x00\x00\xf0\xf8\x60\xf0",
    b"\x00\x00\x60\x70\xd0\xd8\x60\xf0",
];

/// Looking right at the player.
pub static EYES_SIDE_STARE: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 4,
        frames: EYES_SIDE_STARE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 2,
    speed: 10.0,
    extra_frames: 40,
};

const EYES_SIDE_UP_FRAMES: &[&[u8]] = &[
    b"\x40\x50\xd0\xd8\xf1\xf8\x60\xf0",
    b"\x40\x50\xd0\xd8\xf1\xf8\x00\x00",
    b"\x00\x00\xd0\xd8\xf1\xf8\x00\x00",
    b"\x00\x00\xf0\xf8\x00\x00\x00\x00",
    b"\x00\x00\xd0\xd8\xf1\xf8\x00\x00",
    b"\x40\x50\xd0\xd8\xf1\xf8\x00\x00",
];

/// Looking straight up, or a little behind.
pub static EYES_SIDE_UP: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 4,
        frames: EYES_SIDE_UP_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 2,
    speed: 10.0,
    extra_frames: 40,
};

const EYES_SIDE_UP_AHEAD_FRAMES: &[&[u8]] = &[
    b"\x20\x30\xb0\xb8\xf1\xf8\x60\xf0",
    b"\x20\x30\xb0\xb8\xf1\xf8\x00\x00",
    b"\x00\x00\xb0\xb8\xf1\xf8\x00\x00",
    b"\x00\x00\xf1\xf8\x00\x00\x00\x00",
    b"\x00\x00\xb0\xb8\xf1\xf8\x00\x00",
    b"\x20\x30\xb0\xb8\xf1\xf8\x00\x00",
];

/// Looking up and ahead.
pub static EYES_SIDE_UP_AHEAD: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 4,
        frames: EYES_SIDE_UP_AHEAD_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 2,
    speed: 10.0,
    extra_frames: 40,
};

const EYES_SIDE_DOWN2_FRAMES: &[&[u8]] = &[
    b"\x70\x70\xb8\xbc\x30\x38",
    b"\xf8\xfc\x30\x38\x00\x00",
    b"\x00\x00\xf8\xfc\x00\x00",
    b"\xf8\xfc\x30\x38\x00\x00",
];

/// Another take on `EYES_SIDE_DOWN`.
pub static EYES_SIDE_DOWN2: CharPart = CharPart {
    sprite: Sprite {
        width: 14,
        height: 3,
        frames: EYES_SIDE_DOWN2_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 1,
    speed: 8.0,
    extra_frames: 30,
};

const EYES_SIDE_SLIGHT_DOWN_FRAMES: &[&[u8]] = &[
    b"\x78\xf0\xd8\xdc\x50\x58",
    b"\x00\x00\xf8\xfc\x58\xd8",
    b"\x00\x00\x00\x00\xf8\xfc",
    b"\x00\x00\xf8\xfc\x58\xd8",
];

/// Looking a little way down.
pub static EYES_SIDE_SLIGHT_DOWN: CharPart = CharPart {
    sprite: Sprite {
        width: 14,
        height: 3,
        frames: EYES_SIDE_SLIGHT_DOWN_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 1,
    speed: 10.0,
    extra_frames: 40,
};

const EYES_SIDE_DOWN_AHEAD_FRAMES: &[&[u8]] = &[
    b"\x78\xf0\xb8\xbc\x30\x38",
    b"\x00\x00\xf8\xfc\x30\x38",
    b"\x00\x00\x00\x00\xf8\xfc",
    b"\x00\x00\xf8\xfc\x30\x38",
];

/// Looking down and ahead.
pub static EYES_SIDE_DOWN_AHEAD: CharPart = CharPart {
    sprite: Sprite {
        width: 14,
        height: 3,
        frames: EYES_SIDE_DOWN_AHEAD_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 1,
    speed: 10.0,
    extra_frames: 40,
};

const EYES_SIDE_DOWN_BACK_FRAMES: &[&[u8]] = &[
    b"\x78\xf0\xe8\xec\x68\x68",
    b"\x00\x00\xf8\xfc\x68\x68",
    b"\x00\x00\x00\x00\xf8\xfc",
    b"\x00\x00\xf8\xfc\x68\x68",
];

/// Looking down and back, toward its own feet.
pub static EYES_SIDE_DOWN_BACK: CharPart = CharPart {
    sprite: Sprite {
        width: 14,
        height: 3,
        frames: EYES_SIDE_DOWN_BACK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 1,
    speed: 10.0,
    extra_frames: 40,
};

const EYES_SIDE_AHEAD_FRAMES: &[&[u8]] = &[
    b"\x30\x60\xb1\x78\x60\xf0",
    b"\x00\x00\xb1\x78\x60\xf0",
    b"\x00\x00\x00\x00\xf1\xf8",
    b"\x00\x00\xb1\x78\x60\xf0",
];

/// `EYES_SIDE_NEUTRAL` looking out in front.
pub static EYES_SIDE_AHEAD: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 3,
        frames: EYES_SIDE_AHEAD_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 1,
    speed: 5.0,
    extra_frames: 20,
};

const EYES_SIDE_BACK_FRAMES: &[&[u8]] = &[
    b"\x60\xe0\xe1\xe8\x70\x70",
    b"\x00\x00\xe1\xe8\x70\x70",
    b"\x00\x00\x00\x00\xf1\xf8",
    b"\x00\x00\xe1\xe8\x70\x70",
];

/// `EYES_SIDE_NEUTRAL` looking back behind it.
pub static EYES_SIDE_BACK: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 3,
        frames: EYES_SIDE_BACK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 1,
    speed: 5.0,
    extra_frames: 20,
};

const EYES_SIDE_LOW_AHEAD_FRAMES: &[&[u8]] = &[
    b"\x70\xe0\xb1\x78\x20\x70",
    b"\x00\x00\x70\xe0\xb1\x78",
    b"\x00\x00\x00\x00\xf1\xf8",
    b"\x00\x00\x70\xe0\xb1\x78",
];

/// `EYES_SIDE_DOWN` turned to the front.
pub static EYES_SIDE_LOW_AHEAD: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 3,
        frames: EYES_SIDE_LOW_AHEAD_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 1,
    speed: 8.0,
    extra_frames: 30,
};

const EYES_SIDE_LOW_BACK_FRAMES: &[&[u8]] = &[
    b"\x70\xe0\xe9\xd8\x60\x50",
    b"\x00\x00\x70\xe0\xe9\xd8",
    b"\x00\x00\x00\x00\xf1\xf8",
    b"\x00\x00\x70\xe0\xe9\xd8",
];

/// `EYES_SIDE_DOWN` turned back toward its feet.
pub static EYES_SIDE_LOW_BACK: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 3,
        frames: EYES_SIDE_LOW_BACK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 1,
    speed: 8.0,
    extra_frames: 30,
};

const EYES_SIDE_SOB_FRAMES: &[&[u8]] = &[
    b"\x38\x78\x44\x84\x84\x82\x84\x82\xb8\x7a\xe0\x0e\x00\x00\xc0\x06\xc0\x06\x00\x00",
    b"\x38\x78\x44\x84\x84\x82\x84\x82\xb8\x7a\xa0\x0a\xe0\x0e\x00\x00\xc0\x06\xc0\x06",
    b"\x38\x78\x44\x84\x84\x82\x84\x82\xb8\x7a\xc0\x06\xa0\x0a\xc0\x06\x00\x00\xc0\x06",
    b"\x38\x78\x44\x84\x84\x82\x84\x82\xb8\x7a\xc0\x06\xc0\x06\xa0\x0a\xc0\x06\x00\x00",
];

/// Sobbing: tears streaming, never a blink. Only for a cat in real misery
/// (`behaviors::crying`).
pub static EYES_SIDE_SOB: CharPart = CharPart {
    sprite: Sprite {
        width: 15,
        height: 10,
        frames: EYES_SIDE_SOB_FRAMES,
        fill_frames: None,
    },
    anchor_x: 7,
    anchor_y: 3,
    speed: 6.0,
    extra_frames: 0,
};

/// A tear welling up and running down from each eye.
const CRY_LIGHT_TEAR: [&[u8]; 6] = [
    b"\x11\x00\x31\x60\xb1\x78\xe0\xf0\x00\x00\x00\x00\x00\x00\x00\x00",
    b"\x11\x00\x31\x60\xb1\x78\xe0\xf0\x00\x10\x00\x00\x00\x00\x00\x00",
    b"\x11\x00\x31\x60\xb1\x78\xe0\xf0\x80\x00\x00\x10\x00\x00\x00\x00",
    b"\x11\x00\x31\x60\xb1\x78\xe0\xf0\x00\x00\x80\x00\x00\x10\x00\x00",
    b"\x11\x00\x31\x60\xb1\x78\xe0\xf0\x00\x00\x00\x00\x80\x00\x00\x10",
    b"\x11\x00\x31\x60\xb1\x78\xe0\xf0\x00\x00\x00\x00\x00\x00\x80\x00",
];
/// Eyes half shut, nearly shut and shut.
const CRY_LIGHT_BLINK: [&[u8]; 3] = [
    b"\x00\x00\x31\x40\xb1\x78\xe0\xe0\x00\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\xb1\x78\xe0\xe0\x00\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\xf1\xf8\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00",
];

// The tears fall a few times, then it blinks them away, twice.
const EYES_SIDE_CRY_FRAMES: &[&[u8]] = &[
    CRY_LIGHT_TEAR[0], CRY_LIGHT_TEAR[1], CRY_LIGHT_TEAR[2],
    CRY_LIGHT_TEAR[3], CRY_LIGHT_TEAR[4], CRY_LIGHT_TEAR[5],
    CRY_LIGHT_TEAR[0], CRY_LIGHT_TEAR[1], CRY_LIGHT_TEAR[2],
    CRY_LIGHT_TEAR[3], CRY_LIGHT_TEAR[4], CRY_LIGHT_TEAR[5],
    CRY_LIGHT_TEAR[0], CRY_LIGHT_TEAR[1], CRY_LIGHT_TEAR[2],
    CRY_LIGHT_TEAR[3], CRY_LIGHT_TEAR[4], CRY_LIGHT_TEAR[5],
    CRY_LIGHT_TEAR[0], CRY_LIGHT_TEAR[1], CRY_LIGHT_TEAR[2],
    CRY_LIGHT_TEAR[3], CRY_LIGHT_TEAR[4], CRY_LIGHT_TEAR[5],
    CRY_LIGHT_BLINK[0], CRY_LIGHT_BLINK[1], CRY_LIGHT_BLINK[2], CRY_LIGHT_BLINK[1],
    CRY_LIGHT_BLINK[0], CRY_LIGHT_BLINK[1], CRY_LIGHT_BLINK[2], CRY_LIGHT_BLINK[1],
];

/// Crying quietly. Only for a cat in real misery (`behaviors::crying`).
pub static EYES_SIDE_CRY: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 8,
        frames: EYES_SIDE_CRY_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 2,
    speed: 6.0,
    extra_frames: 4,
};

// Squeezed shut for a yawn. YAWN_1 sits on `HEAD_SIDE_YAWN1`, YAWN_2 tips
// back with `HEAD_SIDE_YAWN2`.

const EYES_SIDE_YAWN_1_FRAMES: &[&[u8]] = &[
    b"\xe0\x00\x10\x00\x03\xc0\x00\x20",
];

pub static EYES_SIDE_YAWN_1: CharPart = CharPart {
    sprite: Sprite {
        width: 11,
        height: 4,
        frames: EYES_SIDE_YAWN_1_FRAMES,
        fill_frames: None,
    },
    anchor_x: 5,
    anchor_y: 4,
    speed: 1.0,
    extra_frames: 0,
};

const EYES_SIDE_YAWN_2_FRAMES: &[&[u8]] = &[
    b"\x80\x00\x40\x00\x0c\x00\x03\xc0",
];

pub static EYES_SIDE_YAWN_2: CharPart = CharPart {
    sprite: Sprite {
        width: 10,
        height: 4,
        frames: EYES_SIDE_YAWN_2_FRAMES,
        fill_frames: None,
    },
    anchor_x: 4,
    anchor_y: 2,
    speed: 1.0,
    extra_frames: 0,
};

const HEAD_BACKSIDE_NEUTRAL_FRAMES: &[&[u8]] = &[
    b"\x00\x80\x80\x00\x00\xc0\xc0\x00\x00\xa0\xa0\x00\x00\x90\x90\x00\x00\x88\x88\x00\x00\x84\x84\x00\x00\x83\xe2\x00\x00\x81\x12\x00\x01\x00\x81\x00\x02\x00\x01\x00\x04\x00\x01\x00\x04\x00\x00\x80\x08\x00\x00\x80\x08\x00\x00\x80\x08\x00\x00\x80\x08\x00\x00\x80\x10\x00\x00\x80\xe0\x00\x01\x00\x20\x00\x01\x00\xe0\x00\x01\x00\x10\x00\x02\x00\x08\x00\x00\x00\x06\x00\x00\x00\x01\xf0\x00\x00",
];

const HEAD_BACKSIDE_NEUTRAL_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x80\x80\x00\x00\xc0\xc0\x00\x00\xe0\xe0\x00\x00\xf0\xf0\x00\x00\xf8\xf8\x00\x00\xfc\xfc\x00\x00\xff\xfe\x00\x00\xff\xfe\x00\x01\xff\xff\x00\x03\xff\xff\x00\x07\xff\xff\x00\x07\xff\xff\x80\x0f\xff\xff\x80\x0f\xff\xff\x80\x0f\xff\xff\x80\x0f\xff\xff\x80\x1f\xff\xff\x80\xff\xff\xff\x00\x3f\xff\xff\x00\xff\xff\xff\x00\x1f\xff\xfe\x00\x0f\xff\xf8\x00\x07\xff\x80\x00\x01\xf8\x00\x00",
];

pub static HEAD_BACKSIDE_NEUTRAL: CharHead = CharHead {
    sprite: Sprite {
        width: 25,
        height: 24,
        frames: HEAD_BACKSIDE_NEUTRAL_FRAMES,
        fill_frames: Some(HEAD_BACKSIDE_NEUTRAL_FILL_FRAMES),
    },
    anchor_x: 17,
    anchor_y: 23,
    eye_x: 0,
    eye_y: 0,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: None,
    ear_mount: Some(Mount { x: 8, y: 8, view: AccessoryView::Back }),
    headband_mount: Some(Mount { x: 5, y: 11, view: AccessoryView::BackSide }),
    collar_mount: Some(Mount { x: 10, y: 21, view: AccessoryView::BackSide }),
    drips: &[(1, 20), (20, 22), (20, 3)],
};

const HEAD_BACK_NEUTRAL_FRAMES: &[&[u8]] = &[
    b"\x20\x00\x00\x80\x50\x00\x01\x40\x48\x00\x02\x40\x44\x00\x04\x40\x42\x00\x08\x40\x41\x00\x10\x40\x40\xff\xe0\x40\x41\x00\x10\x40\x42\x00\x08\x40\x40\x00\x00\x40\x40\x00\x00\x40\x40\x00\x00\x40\x40\x00\x00\x40\x40\x00\x00\x40\x40\x00\x00\x40\x40\x00\x00\x40\x20\x00\x00\x80\x20\x00\x00\x80\x20\x00\x00\x80\x20\x00\x00\x80\xf0\x00\x01\xe0\x08\x00\x02\x00\x7c\x00\x07\xc0\x03\xc0\x78\x00",
];

const HEAD_BACK_NEUTRAL_FILL_FRAMES: &[&[u8]] = &[
    b"\x20\x00\x00\x80\x70\x00\x01\xc0\x78\x00\x03\xc0\x7c\x00\x07\xc0\x7e\x00\x0f\xc0\x7f\x00\x1f\xc0\x7f\xff\xff\xc0\x7f\xff\xff\xc0\x7f\xff\xff\xc0\x7f\xff\xff\xc0\x7f\xff\xff\xc0\x7f\xff\xff\xc0\x7f\xff\xff\xc0\x7f\xff\xff\xc0\x7f\xff\xff\xc0\x7f\xff\xff\xc0\x3f\xff\xff\x80\x3f\xff\xff\x80\x3f\xff\xff\x80\x3f\xff\xff\x80\xff\xff\xff\xe0\x0f\xff\xfe\x00\x7f\xff\xff\xc0\x03\xff\xf8\x00",
];

pub static HEAD_BACK_NEUTRAL: CharHead = CharHead {
    sprite: Sprite {
        width: 27,
        height: 24,
        frames: HEAD_BACK_NEUTRAL_FRAMES,
        fill_frames: Some(HEAD_BACK_NEUTRAL_FILL_FRAMES),
    },
    anchor_x: 13,
    anchor_y: 23,
    eye_x: 0,
    eye_y: 0,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: None,
    ear_mount: Some(Mount { x: 2, y: 8, view: AccessoryView::Back }),
    headband_mount: Some(Mount { x: 1, y: 11, view: AccessoryView::Back }),
    collar_mount: Some(Mount { x: 9, y: 24, view: AccessoryView::Back }),
    drips: &[(1, 23), (25, 23), (7, 4)],
};

const HEAD_FRONT_NEUTRAL_FRAMES: &[&[u8]] = &[
    b"\x40\x00\x01\x00\xa0\x00\x02\x80\x90\x00\x04\x80\x88\x00\x08\x80\xa4\x00\x12\x80\xa2\x00\x22\x80\x91\xff\xc4\x80\x90\x00\x04\x80\x88\x00\x08\x80\x88\x00\x08\x80\xb0\x00\x06\x80\x80\x00\x00\x80\x80\x00\x00\x80\x80\x00\x00\x80\x80\x00\x00\x80\x80\x00\x00\x80\x40\x00\x01\x00\x40\x00\x01\x00\x40\x00\x01\x00\x40\x00\x01\x00\xe0\x00\x03\x80\x10\x00\x04\x00\x78\x00\x0f\x00\x07\x80\xf0\x00",
];

const HEAD_FRONT_NEUTRAL_FILL_FRAMES: &[&[u8]] = &[
    b"\x40\x00\x01\x00\xe0\x00\x03\x80\xf0\x00\x07\x80\xf8\x00\x0f\x80\xfc\x00\x1f\x80\xfe\x00\x3f\x80\xff\xff\xff\x80\xff\xff\xff\x80\xff\xff\xff\x80\xff\xff\xff\x80\xff\xff\xff\x80\xff\xff\xff\x80\xff\xff\xff\x80\xff\xff\xff\x80\xff\xff\xff\x80\xff\xff\xff\x80\x7f\xff\xff\x00\x7f\xff\xff\x00\x7f\xff\xff\x00\x7f\xff\xff\x00\xff\xff\xff\x80\x1f\xff\xfc\x00\x7f\xff\xff\x00\x07\xff\xf0\x00",
];

pub static HEAD_FRONT_NEUTRAL: CharHead = CharHead {
    sprite: Sprite {
        width: 25,
        height: 24,
        frames: HEAD_FRONT_NEUTRAL_FRAMES,
        fill_frames: Some(HEAD_FRONT_NEUTRAL_FILL_FRAMES),
    },
    anchor_x: 13,
    anchor_y: 24,
    eye_x: 12,
    eye_y: 17,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 12, y: 26, view: AccessoryView::Front }),
    ear_mount: Some(Mount { x: 23, y: 9, view: AccessoryView::Front }),
    headband_mount: Some(Mount { x: 1, y: 11, view: AccessoryView::Front }),
    collar_mount: Some(Mount { x: 9, y: 24, view: AccessoryView::Front }),
    drips: &[(1, 23), (23, 23), (7, 24), (17, 24)],
};

const HEAD_FRONT_SHOCKED_FRAMES: &[&[u8]] = &[
    b"\x10\x00\x01\x00\x28\x00\x02\x80\x24\x00\x04\x80\x22\x00\x08\x80\x29\x00\x12\x80\x2c\x80\x26\x80\x2a\x40\x4a\x80\x29\x3f\x92\x80\x22\x00\x08\x80\x20\x00\x00\x80\x20\x00\x00\x80\x20\x00\x00\x80\x10\x00\x01\x00\x10\x00\x01\x00\x10\x00\x01\x00\x10\x00\x01\x00\x10\x00\x01\x00\x10\x00\x01\x00\x10\x00\x01\x00\x90\x00\x01\x20\x70\x00\x01\xc0\x18\x00\x03\x00\x04\x00\x04\x00\x1e\x00\x0f\x00\x61\xc0\x70\xc0",
];

const HEAD_FRONT_SHOCKED_FILL_FRAMES: &[&[u8]] = &[
    b"\x10\x00\x01\x00\x38\x00\x03\x80\x3c\x00\x07\x80\x3e\x00\x0f\x80\x3f\x00\x1f\x80\x3f\x80\x3f\x80\x3f\xc0\x7f\x80\x3f\xff\xff\x80\x3f\xff\xff\x80\x3f\xff\xff\x80\x3f\xff\xff\x80\x3f\xff\xff\x80\x1f\xff\xff\x00\x1f\xff\xff\x00\x1f\xff\xff\x00\x1f\xff\xff\x00\x1f\xff\xff\x00\x1f\xff\xff\x00\x1f\xff\xff\x00\x9f\xff\xff\x20\x7f\xff\xff\xc0\x1f\xff\xff\x00\x07\xff\xfc\x00\x1f\xff\xff\x00\x61\xff\xf0\xc0",
];

pub static HEAD_FRONT_SHOCKED: CharHead = CharHead {
    sprite: Sprite {
        width: 27,
        height: 25,
        frames: HEAD_FRONT_SHOCKED_FRAMES,
        fill_frames: Some(HEAD_FRONT_SHOCKED_FILL_FRAMES),
    },
    anchor_x: 14,
    anchor_y: 24,
    eye_x: 13,
    eye_y: 17,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 13, y: 27, view: AccessoryView::Front }),
    ear_mount: Some(Mount { x: 24, y: 9, view: AccessoryView::Front }),
    headband_mount: Some(Mount { x: 2, y: 12, view: AccessoryView::Front }),
    collar_mount: Some(Mount { x: 10, y: 25, view: AccessoryView::Front }),
    drips: &[(1, 25), (25, 25), (8, 25)],
};

const HEAD_FRONT_SQUAT_FRAMES: &[&[u8]] = &[
    b"\x30\x00\x00\x18\x4c\x00\x00\x64\x43\x00\x01\x84\x40\xcf\xe6\x04\x24\x30\x18\x48\x22\x00\x00\x88\x20\x00\x00\x08\x20\x00\x00\x08\x10\x00\x00\x10\x10\x00\x00\x10\x10\x00\x00\x10\x10\x00\x00\x10\x10\x00\x00\x10\x08\x00\x00\x20\x38\x00\x00\x38\xc8\x00\x00\x26\x08\x00\x00\x20\x14\x00\x00\x50\x62\x00\x00\x8c\x01\x80\x03\x00\x00\x70\x1c\x00",
];

const HEAD_FRONT_SQUAT_FILL_FRAMES: &[&[u8]] = &[
    b"\x30\x00\x00\x18\x7c\x00\x00\x7c\x7f\x00\x01\xfc\x7f\xcf\xe7\xfc\x3f\xff\xff\xf8\x3f\xff\xff\xf8\x3f\xff\xff\xf8\x3f\xff\xff\xf8\x1f\xff\xff\xf0\x1f\xff\xff\xf0\x1f\xff\xff\xf0\x1f\xff\xff\xf0\x1f\xff\xff\xf0\x0f\xff\xff\xe0\x3f\xff\xff\xf8\xcf\xff\xff\xe6\x0f\xff\xff\xe0\x17\xff\xff\xd0\x63\xff\xff\x8c\x01\xff\xff\x00\x00\xff\xfe\x00",
];

pub static HEAD_FRONT_SQUAT: CharHead = CharHead {
    sprite: Sprite {
        width: 31,
        height: 21,
        frames: HEAD_FRONT_SQUAT_FRAMES,
        fill_frames: Some(HEAD_FRONT_SQUAT_FILL_FRAMES),
    },
    anchor_x: 16,
    anchor_y: 21,
    eye_x: 16,
    eye_y: 13,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 15, y: 23, view: AccessoryView::Front }),
    ear_mount: Some(Mount { x: 28, y: 7, view: AccessoryView::Front }),
    headband_mount: Some(Mount { x: 4, y: 8, view: AccessoryView::FrontFlipped }),
    collar_mount: Some(Mount { x: 11, y: 21, view: AccessoryView::FrontFlipped }),
    drips: &[(1, 19), (29, 19), (10, 21)],
};

const HEAD_LAYING_SIDE_FLOP_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x24\x00\x7f\x48\x07\x80\xf0\x18\x00\x10\x63\x00\x08\x84\x00\x04\x40\x08\x02\x30\x08\x02\x0c\x10\x00\x02\x10\x00\x01\x00\x00\x01\x00\x00\x01\x00\x00\x01\x00\x00\x01\x10\x00\x01\x10\x00\x06\x08\x00\x18\x08\x00\x21\x00\x02\x46\x00\x0c\x80\x00\x70\xff\xff\x80",
];

const HEAD_LAYING_SIDE_FLOP_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x24\x00\x7f\x48\x07\xff\xf0\x1f\xff\xf0\x7f\xff\xf8\xff\xff\xfc\x7f\xff\xfe\x3f\xff\xfe\x0f\xff\xfe\x03\xff\xfe\x01\xff\xfe\x01\xff\xfe\x01\xff\xfe\x01\xff\xfe\x01\xff\xfe\x01\xff\xfe\x07\xff\xfe\x1f\xff\xfe\x3f\xff\xfe\x7f\xff\xfc\xff\xff\xf0\xff\xff\x80",
];

pub static HEAD_LAYING_SIDE_FLOP: CharHead = CharHead {
    sprite: Sprite {
        width: 23,
        height: 22,
        frames: HEAD_LAYING_SIDE_FLOP_FRAMES,
        fill_frames: Some(HEAD_LAYING_SIDE_FLOP_FILL_FRAMES),
    },
    anchor_x: 23,
    anchor_y: 15,
    eye_x: 0,
    eye_y: 0,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 23, y: 12, view: AccessoryView::SideFlop }),
    ear_mount: Some(Mount { x: 7, y: 3, view: AccessoryView::SideFlop }),
    headband_mount: Some(Mount { x: 7, y: 11, view: AccessoryView::SideFlop }),
    collar_mount: Some(Mount { x: 23, y: 7, view: AccessoryView::SideFlop }),
    drips: &[(3, 8), (5, 9)],
};

const HEAD_SIDE_AIRPLANE_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x60\x00\x00\x03\xa0\x7c\x00\x1c\x4f\x84\x00\x60\x70\x08\x00\x80\x00\x88\x01\x00\x07\x10\x02\x00\x08\x10\x04\x00\x04\x20\x04\x00\x00\x20\x08\x00\x00\x40\x08\x00\x00\x40\x08\x00\x00\x80\x08\x00\x00\x40\x10\x00\x00\x20\x20\x00\x00\x20\x20\x00\x00\x10\xe0\x00\x00\x10\x10\x00\x00\x00\x78\x00\x00\x00\x06\x01\xe0\x00\x03\xfe\x00\x00",
];

const HEAD_SIDE_AIRPLANE_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x60\x00\x00\x03\xe0\x7c\x00\x1f\xcf\xfc\x00\x7f\xff\xf8\x00\xff\xff\xf8\x01\xff\xff\xf0\x03\xff\xff\xf0\x07\xff\xff\xe0\x07\xff\xff\xe0\x0f\xff\xff\xc0\x0f\xff\xff\xc0\x0f\xff\xff\x80\x0f\xff\xff\xc0\x1f\xff\xff\xe0\x3f\xff\xff\xe0\x3f\xff\xff\xf0\xff\xff\xff\xe0\x1f\xff\xff\x00\x7f\xff\xf8\x00\x07\xff\xe0\x00\x03\xfe\x00\x00",
];

pub static HEAD_SIDE_AIRPLANE: CharHead = CharHead {
    sprite: Sprite {
        width: 30,
        height: 21,
        frames: HEAD_SIDE_AIRPLANE_FRAMES,
        fill_frames: Some(HEAD_SIDE_AIRPLANE_FILL_FRAMES),
    },
    anchor_x: 22,
    anchor_y: 17,
    eye_x: 12,
    eye_y: 13,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 17, y: 21, view: AccessoryView::SideAngry }),
    ear_mount: Some(Mount { x: 26, y: 8, view: AccessoryView::Side }),
    headband_mount: Some(Mount { x: 4, y: 9, view: AccessoryView::Side }),
    collar_mount: Some(Mount { x: 18, y: 13, view: AccessoryView::SideAngry }),
    drips: &[(10, 21), (2, 19), (28, 5)],
};

const HEAD_SIDE_AIRPLANE2_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x60\x00\x00\x03\xa0\x7c\x00\x1c\x4f\x84\x00\x60\x70\x08\x00\x80\x00\x88\x01\x00\x07\x10\x02\x00\x08\x10\x04\x00\x04\x20\x04\x00\x00\x20\x08\x00\x00\x40\x08\x00\x00\x40\x08\x00\x00\x40\x08\x00\x00\x38\x10\x00\x00\x00\x20\x00\x00\x00\x20\x00\x00\x00\xe0\x00\x00\x00\x10\x00\x00\x00\x78\x00\x00\x00\x06\x01\xfc\x00\x03\xfe\x00\x00",
];

const HEAD_SIDE_AIRPLANE2_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x60\x00\x00\x03\xa0\x7c\x00\x1f\xcf\xfc\x00\x7f\xff\xf8\x00\xff\xff\xf8\x01\xff\xff\xf0\x03\xff\xff\xf0\x07\xff\xff\xe0\x07\xff\xff\xe0\x0f\xff\xff\xc0\x0f\xff\xff\xc0\x0f\xff\xff\xc0\x0f\xff\xff\xf8\x1f\xff\xff\xf0\x3f\xff\xff\xe0\x3f\xff\xff\xc0\xff\xff\xff\x80\x1f\xff\xff\x00\x7f\xff\xfe\x00\x07\xff\xfc\x00\x03\xfe\x00\x00",
];

pub static HEAD_SIDE_AIRPLANE2: CharHead = CharHead {
    sprite: Sprite {
        width: 30,
        height: 21,
        frames: HEAD_SIDE_AIRPLANE2_FRAMES,
        fill_frames: Some(HEAD_SIDE_AIRPLANE2_FILL_FRAMES),
    },
    anchor_x: 21,
    anchor_y: 17,
    eye_x: 12,
    eye_y: 13,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 17, y: 21, view: AccessoryView::SideAngry }),
    ear_mount: Some(Mount { x: 26, y: 8, view: AccessoryView::Side }),
    headband_mount: Some(Mount { x: 4, y: 9, view: AccessoryView::Side }),
    collar_mount: Some(Mount { x: 19, y: 13, view: AccessoryView::SideThin }),
    drips: &[(10, 21), (2, 19), (28, 5)],
};

const HEAD_SIDE_NEUTRAL_FRAMES: &[&[u8]] = &[
    b"\x02\x02\x00\x03\x03\x00\x02\x82\x80\x02\x42\x40\x02\x22\x20\x02\x12\x90\x02\x0e\x48\x02\x00\x28\x04\x00\x44\x08\x00\x04\x10\x00\x04\x10\x00\x02\x20\x00\x02\x20\x00\x02\x20\x00\x02\x20\x00\x02\x40\x00\x02\x80\x00\x04\x80\x00\x04\x80\x00\x04\x40\x00\x08\x20\x00\x08\x18\x00\x00\x07\x80\x00",
];

const HEAD_SIDE_NEUTRAL_FILL_FRAMES: &[&[u8]] = &[
    b"\x02\x02\x00\x03\x03\x00\x03\x83\x80\x03\xc3\xc0\x03\xe3\xe0\x03\xf3\xf0\x03\xff\xf8\x03\xff\xf8\x07\xff\xfc\x0f\xff\xfc\x1f\xff\xfc\x1f\xff\xfe\x3f\xff\xfe\x3f\xff\xfe\x3f\xff\xfe\x3f\xff\xfe\x7f\xff\xfe\xff\xff\xfc\xff\xff\xfc\xff\xff\xfc\x7f\xff\xf8\x3f\xff\xf8\x1f\xff\xe0\x07\x80\x00",
];

pub static HEAD_SIDE_NEUTRAL: CharHead = CharHead {
    sprite: Sprite {
        width: 23,
        height: 24,
        frames: HEAD_SIDE_NEUTRAL_FRAMES,
        fill_frames: Some(HEAD_SIDE_NEUTRAL_FILL_FRAMES),
    },
    anchor_x: 15,
    anchor_y: 23,
    eye_x: 11,
    eye_y: 15,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 10, y: 24, view: AccessoryView::Side }),
    ear_mount: Some(Mount { x: 19, y: 8, view: AccessoryView::Side }),
    headband_mount: Some(Mount { x: 3, y: 10, view: AccessoryView::Side }),
    collar_mount: Some(Mount { x: 11, y: 19, view: AccessoryView::Side }),
    drips: &[(7, 24), (1, 21), (22, 17), (5, 1)],
};

const HEAD_SIDE_SNIFF_FRAMES: &[&[u8]] = &[
    b"\x02\x02\x00\x03\x03\x00\x02\x82\x80\x02\x42\x40\x02\x22\x20\x02\x12\x90\x02\x0e\x48\x02\x00\x28\x04\x00\x44\x08\x00\x04\x10\x00\x04\x10\x00\x02\x20\x00\x02\x20\x00\x02\x20\x00\x02\x20\x00\x02\x40\x00\x02\x80\x00\x04\x80\x00\x04\x80\x00\x04\x40\x00\x08\x20\x00\x08\x18\x00\x00\x07\x80\x00",
    b"\x02\x02\x00\x03\x03\x00\x02\x82\x80\x02\x42\x40\x02\x22\x20\x02\x12\x90\x02\x0e\x48\x02\x00\x28\x04\x00\x44\x08\x00\x04\x10\x00\x04\x10\x00\x02\x20\x00\x02\x20\x00\x02\x20\x00\x02\x40\x00\x02\x80\x00\x02\x80\x00\x04\x80\x00\x04\x40\x00\x04\x40\x00\x08\x20\x00\x08\x18\x00\x00\x07\x80\x00",
];

const HEAD_SIDE_SNIFF_FILL_FRAMES: &[&[u8]] = &[
    b"\x02\x02\x00\x03\x03\x00\x03\x83\x80\x03\xc3\xc0\x03\xe3\xe0\x03\xf3\xf0\x03\xff\xf8\x03\xff\xf8\x07\xff\xfc\x0f\xff\xfc\x1f\xff\xfc\x1f\xff\xfe\x3f\xff\xfe\x3f\xff\xfe\x3f\xff\xfe\x3f\xff\xfe\x7f\xff\xfe\xff\xff\xfc\xff\xff\xfc\xff\xff\xfc\x7f\xff\xf8\x3f\xff\xf8\x1f\xff\xe0\x07\x80\x00",
    b"\x02\x02\x00\x03\x03\x00\x03\x83\x80\x03\xc3\xc0\x03\xe3\xe0\x03\xf3\xf0\x03\xff\xf8\x03\xff\xf8\x07\xff\xfc\x0f\xff\xfc\x1f\xff\xfc\x1f\xff\xfe\x3f\xff\xfe\x3f\xff\xfe\x3f\xff\xfe\x7f\xff\xfe\xff\xff\xfe\xff\xff\xfc\xff\xff\xfc\x7f\xff\xfc\x7f\xff\xf8\x3f\xff\xf8\x1f\xff\xe0\x07\x80\x00",
];

/// Neutral side head with a twitching nose. Same geometry as
/// `HEAD_SIDE_NEUTRAL`. The extra frames hold frame 0, so the nose goes
/// twitch, twitch, pause.
pub static HEAD_SIDE_SNIFF: CharHead = CharHead {
    sprite: Sprite {
        width: 23,
        height: 24,
        frames: HEAD_SIDE_SNIFF_FRAMES,
        fill_frames: Some(HEAD_SIDE_SNIFF_FILL_FRAMES),
    },
    anchor_x: 15,
    anchor_y: 23,
    eye_x: 11,
    eye_y: 15,
    speed: 5.0,
    extra_frames: 2,
    neck_mount: Some(Mount { x: 10, y: 24, view: AccessoryView::Side }),
    ear_mount: Some(Mount { x: 19, y: 8, view: AccessoryView::Side }),
    headband_mount: Some(Mount { x: 3, y: 10, view: AccessoryView::Side }),
    collar_mount: Some(Mount { x: 11, y: 19, view: AccessoryView::Side }),
    drips: &[(7, 24), (1, 21), (22, 17), (5, 1)],
};

const HEAD_SIDE_NEUTRAL2_FRAMES: &[&[u8]] = &[
    b"\x00\x40\x00\x00\x00\x60\x00\x00\x00\x50\x00\x00\x00\x48\x00\x00\x00\x84\x00\x7c\x00\x82\x0f\x84\x00\x81\xf0\x08\x00\x80\x00\x08\x01\x00\x01\x90\x02\x00\x0e\x10\x04\x00\x10\x20\x04\x00\x08\x20\x08\x00\x00\x40\x08\x00\x00\x40\x08\x00\x00\x80\x08\x00\x00\x80\x10\x00\x00\x80\x20\x00\x00\x80\xe0\x00\x00\x80\x20\x00\x01\x00\x70\x00\x02\x00\x08\x00\x02\x00\x06\x00\x01\x00\x03\xf8\x00\x00",
];

const HEAD_SIDE_NEUTRAL2_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x40\x00\x00\x00\x60\x00\x00\x00\x70\x00\x00\x00\x78\x00\x00\x00\xfc\x00\x7c\x00\xfe\x0f\xfc\x00\xff\xff\xf8\x00\xff\xff\xf8\x01\xff\xff\xf0\x03\xff\xff\xf0\x07\xff\xff\xe0\x07\xff\xff\xe0\x0f\xff\xff\xc0\x0f\xff\xff\xc0\x0f\xff\xff\x80\x0f\xff\xff\x80\x1f\xff\xff\x80\x3f\xff\xff\x80\xff\xff\xff\x80\x3f\xff\xff\x00\x7f\xff\xfe\x00\x0f\xff\xfe\x00\x07\xff\xff\x00\x03\xf8\x00\x00",
];

pub static HEAD_SIDE_NEUTRAL2: CharHead = CharHead {
    sprite: Sprite {
        width: 30,
        height: 24,
        frames: HEAD_SIDE_NEUTRAL2_FRAMES,
        fill_frames: Some(HEAD_SIDE_NEUTRAL2_FILL_FRAMES),
    },
    anchor_x: 19,
    anchor_y: 23,
    eye_x: 12,
    eye_y: 16,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 12, y: 24, view: AccessoryView::Side }),
    ear_mount: Some(Mount { x: 27, y: 10, view: AccessoryView::Side }),
    headband_mount: Some(Mount { x: 5, y: 10, view: AccessoryView::Side }),
    collar_mount: Some(Mount { x: 15, y: 19, view: AccessoryView::Side }),
    drips: &[(9, 24), (1, 21), (28, 8)],
};

const HEAD_SIDE_NOM_FRAMES: &[&[u8]] = &[
    b"\x00\x40\x00\x00\x00\x60\x00\x00\x00\x50\x00\x00\x00\x48\x00\x00\x00\x84\x00\x7c\x00\x82\x0f\x84\x00\x81\xf0\x08\x00\x80\x00\x08\x01\x00\x01\x90\x02\x00\x0e\x10\x04\x00\x10\x20\x04\x00\x08\x20\x08\x00\x00\x40\x08\x00\x00\x40\x08\x00\x00\x80\x08\x00\x00\x80\x10\x00\x00\x80\x20\x00\x00\x80\xe0\x00\x00\x80\x20\x00\x01\x00\x70\x00\x02\x00\x08\x00\x02\x00\x06\x00\x01\x00\x01\xf8\x00\x00",
    b"\x00\x40\x00\x00\x00\x60\x00\x00\x00\x50\x00\x00\x00\x48\x00\x00\x00\x84\x00\x7c\x00\x82\x0f\x84\x00\x81\xf0\x08\x00\x80\x00\x08\x01\x00\x01\x90\x02\x00\x0e\x10\x04\x00\x10\x20\x04\x00\x08\x20\x08\x00\x00\x40\x08\x00\x00\x40\x08\x00\x00\x80\x08\x00\x00\x80\x10\x00\x00\x80\x20\x00\x00\x80\xe0\x00\x00\x80\x20\x00\x01\x00\x73\x00\x02\x00\x0c\x80\x02\x00\x00\x80\x01\x00\x01\xf8\x00\x00",
];

const HEAD_SIDE_NOM_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x40\x00\x00\x00\x60\x00\x00\x00\x70\x00\x00\x00\x78\x00\x00\x00\xfc\x00\x7c\x00\xfe\x0f\xfc\x00\xff\xff\xf8\x00\xff\xff\xf8\x01\xff\xff\xf0\x03\xff\xff\xf0\x07\xff\xff\xe0\x07\xff\xff\xe0\x0f\xff\xff\xc0\x0f\xff\xff\xc0\x0f\xff\xff\x80\x0f\xff\xff\x80\x1f\xff\xff\x80\x3f\xff\xff\x80\xff\xff\xff\x80\x3f\xff\xff\x00\x7f\xff\xfe\x00\x0f\xff\xfe\x00\x07\xff\xff\x00\x03\xf8\x00\x00",
    b"\x00\x40\x00\x00\x00\x60\x00\x00\x00\x70\x00\x00\x00\x78\x00\x00\x00\xfc\x00\x7c\x00\xfe\x0f\xfc\x00\xff\xff\xf8\x00\xff\xff\xf8\x01\xff\xff\xf0\x03\xff\xff\xf0\x07\xff\xff\xe0\x07\xff\xff\xe0\x0f\xff\xff\xc0\x0f\xff\xff\xc0\x0f\xff\xff\x80\x0f\xff\xff\x80\x1f\xff\xff\x80\x3f\xff\xff\x80\xff\xff\xff\x80\x3f\xff\xff\x00\x7f\xff\xfe\x00\x0f\xff\xfe\x00\x07\xff\xff\x00\x03\xf8\x00\x00",
];

pub static HEAD_SIDE_NOM: CharHead = CharHead {
    sprite: Sprite {
        width: 30,
        height: 24,
        frames: HEAD_SIDE_NOM_FRAMES,
        fill_frames: Some(HEAD_SIDE_NOM_FILL_FRAMES),
    },
    anchor_x: 19,
    anchor_y: 23,
    eye_x: 12,
    eye_y: 16,
    speed: 4.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 12, y: 24, view: AccessoryView::Side }),
    ear_mount: Some(Mount { x: 27, y: 10, view: AccessoryView::Side }),
    headband_mount: Some(Mount { x: 5, y: 10, view: AccessoryView::Side }),
    collar_mount: Some(Mount { x: 15, y: 19, view: AccessoryView::Side }),
    drips: &[(1, 21), (28, 8)],
};

const HEAD_SIDE_SLEEP1_FRAMES: &[&[u8]] = &[
    b"\x01\x00\x00\x02\x00\x02\xc0\x00\x0d\x00\x02\x30\x00\x31\x00\x02\x08\x00\x41\x00\x02\x06\x79\x81\x00\x01\x01\x86\x02\x00\x01\x00\x00\x02\x00\x00\x80\x00\x02\x00\x00\x80\x00\x02\x00\x00\x80\x00\x00\x00\x00\x40\x00\x00\x00\x00\x40\x00\x00\x00\x04\x40\x00\x00\x00\x03\x40\x00\x00\x00\x00\x80\x00\x00\x00\x04\x80\x00\x00\x00\x3f\x80\x00\x07\x00\x41\x00\x00\x08\x80\x81\x00\x00\x10\x40\x80\x80\x00\x10\x40\xff\x7f\xff\xef\x80",
];

const HEAD_SIDE_SLEEP1_FILL_FRAMES: &[&[u8]] = &[
    b"\x01\x00\x00\x02\x00\x03\xc0\x00\x0f\x00\x03\xf0\x00\x3f\x00\x03\xf8\x00\x7f\x00\x03\xfe\x79\xff\x00\x01\xff\xff\xfe\x00\x01\xff\xff\xfe\x00\x00\xff\xff\xfe\x00\x00\xff\xff\xfe\x00\x00\xff\xff\xfe\x00\x00\x7f\xff\xfe\x00\x00\x7f\xff\xfe\x00\x04\x7f\xff\xfe\x00\x03\x7f\xff\xfe\x00\x00\xff\xff\xfe\x00\x04\xff\xff\xfe\x00\x3f\xff\xff\xff\x00\x7f\xff\xff\xff\x80\xff\xff\xff\xff\xc0\xff\xff\xff\xff\xc0\xff\x7f\xff\xef\x80",
];

pub static HEAD_SIDE_SLEEP1: CharHead = CharHead {
    sprite: Sprite {
        width: 34,
        height: 21,
        frames: HEAD_SIDE_SLEEP1_FRAMES,
        fill_frames: Some(HEAD_SIDE_SLEEP1_FILL_FRAMES),
    },
    anchor_x: 28,
    anchor_y: 9,
    eye_x: 19,
    eye_y: 15,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 12, y: 21, view: AccessoryView::Side }),
    ear_mount: Some(Mount { x: 30, y: 7, view: AccessoryView::Side }),
    headband_mount: Some(Mount { x: 7, y: 10, view: AccessoryView::FrontFlipped }),
    collar_mount: Some(Mount { x: 30, y: 8, view: AccessoryView::Lay }),
    drips: &[(5, 4), (32, 4)],
};

const HEAD_SIDE_SLEEP2_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x08\x00\x00\x00\x34\x78\x00\x00\xc4\x87\x00\x01\x04\x40\xe0\x02\x04\x48\x1c\x0c\x08\x24\x03\xf0\x48\x22\x00\x00\x88\x20\x00\x00\x08\x10\x00\x00\x08\x10\x00\x00\x08\x10\x00\x00\x10\x08\x00\x00\x10\x08\x00\x00\x20\x88\x00\x00\x20\x68\x00\x00\x00\x10\x00\x00\x00\xf0\x00\x00\x00\x0c\x00\x0e\x00\x13\x00\x11\x00\x10\x80\x20\x80\x10\x40\x20\x80\x08\x7f\xe1\x40\x07\x80\x1e\x00",
];

const HEAD_SIDE_SLEEP2_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x08\x00\x00\x00\x3c\x78\x00\x00\xfc\xff\x00\x01\xfc\x7f\xe0\x03\xfc\x7f\xfc\x0f\xf8\x3f\xff\xff\xf8\x3f\xff\xff\xf8\x3f\xff\xff\xf8\x1f\xff\xff\xf8\x1f\xff\xff\xf8\x1f\xff\xff\xf0\x0f\xff\xff\xf0\x0f\xff\xff\xe0\x8f\xff\xff\xe0\x6f\xff\xff\xc0\x1f\xff\xff\xc0\xff\xff\xff\x80\x0f\xff\xff\x80\x1f\xff\xff\x00\x1f\xff\xff\x80\x1f\xff\xff\x80\x0f\xff\xff\x40\x07\x80\x1e\x00",
];

pub static HEAD_SIDE_SLEEP2: CharHead = CharHead {
    sprite: Sprite {
        width: 30,
        height: 24,
        frames: HEAD_SIDE_SLEEP2_FRAMES,
        fill_frames: Some(HEAD_SIDE_SLEEP2_FILL_FRAMES),
    },
    anchor_x: 25,
    anchor_y: 10,
    eye_x: 14,
    eye_y: 16,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 14, y: 24, view: AccessoryView::Side }),
    ear_mount: Some(Mount { x: 28, y: 8, view: AccessoryView::Side }),
    headband_mount: Some(Mount { x: 3, y: 11, view: AccessoryView::FrontFlipped }),
    collar_mount: Some(Mount { x: 26, y: 14, view: AccessoryView::Lay }),
    drips: &[(0, 4), (1, 18), (28, 11)],
};

const HEAD_SIDE_SLEEP3_FRAMES: &[&[u8]] = &[
    b"\x40\x00\x00\x40\xb0\x00\x01\xa0\x8c\x00\x06\x20\x82\x3f\x08\xa0\x91\xc0\xf1\x20\x48\x00\x01\x20\x48\x00\x01\x20\x48\x00\x00\x20\x40\x00\x00\x20\x20\x00\x00\x20\x20\x00\x00\x40\x20\x00\x00\x00\x20\x00\x00\x00\x20\x00\x00\x00\x20\x00\x00\x00\x20\x00\x02\x00\x58\x00\x0c\x00\x47\x80\x70\x20\x40\x73\x80\x20\x40\x0c\x00\x40\x30\x08\x01\x80\x0f\xff\xfe\x00",
];

const HEAD_SIDE_SLEEP3_FILL_FRAMES: &[&[u8]] = &[
    b"\x40\x00\x00\x40\xf0\x00\x01\xe0\xfc\x00\x07\xe0\xfe\x3f\x0f\xe0\xff\xff\xff\xe0\x7f\xff\xff\xe0\x7f\xff\xff\xe0\x7f\xff\xff\xe0\x7f\xff\xff\xe0\x3f\xff\xff\xe0\x3f\xff\xff\xe0\x3f\xff\xff\xe0\x3f\xff\xff\xe0\x3f\xff\xff\xe0\x3f\xff\xff\xe0\x3f\xff\xff\xe0\x7f\xff\xff\xe0\x7f\xff\xff\xe0\x7f\xff\xff\xe0\x7f\xff\xff\xc0\x3f\xff\xff\x80\x0f\xff\xfe\x00",
];

pub static HEAD_SIDE_SLEEP3: CharHead = CharHead {
    sprite: Sprite {
        width: 27,
        height: 22,
        frames: HEAD_SIDE_SLEEP3_FRAMES,
        fill_frames: Some(HEAD_SIDE_SLEEP3_FILL_FRAMES),
    },
    anchor_x: 24,
    anchor_y: 10,
    eye_x: 13,
    eye_y: 14,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 13, y: 22, view: AccessoryView::Side }),
    ear_mount: Some(Mount { x: 26, y: 7, view: AccessoryView::Side }),
    headband_mount: Some(Mount { x: 2, y: 9, view: AccessoryView::FrontFlipped }),
    collar_mount: Some(Mount { x: 25, y: 10, view: AccessoryView::Lay }),
    drips: &[(0, 5), (1, 20)],
};

const HEAD_SIDE_CURLED_FRAMES: &[&[u8]] = &[
    b"\x40\x00\x00\x00\xb0\x00\x00\x00\x8c\x00\x00\x7c\x82\x00\x03\x84\x91\x00\x1c\x08\x4c\xc0\xe0\xc8\x42\x3f\x03\x10\x40\x00\x04\x10\x40\x00\x00\x10\x40\x00\x00\x20\x40\x00\x00\x20\x20\x00\x00\x20\x20\x00\x00\x40\x10\x00\x00\x40\x10\x00\x00\x40\x10\x00\x00\x58\x08\x00\x00\x20\x78\x00\x00\x38\x09\xc0\x03\xe0\x3e\x20\x04\x10\x50\x10\x04\x10\x10\x1c\x04\x10\x1f\xf3\xfb\xe0",
];

const HEAD_SIDE_CURLED_FILL_FRAMES: &[&[u8]] = &[
    b"\x40\x00\x00\x00\xf0\x00\x00\x00\xfc\x00\x00\x7c\xfe\x00\x03\xfc\xff\x00\x1f\xf8\x7f\xc0\xff\xf8\x7f\xff\xff\xf0\x7f\xff\xff\xf0\x7f\xff\xff\xf0\x7f\xff\xff\xe0\x7f\xff\xff\xe0\x3f\xff\xff\xe0\x3f\xff\xff\xc0\x1f\xff\xff\xc0\x1f\xff\xff\xc0\x1f\xff\xff\xd8\x0f\xff\xff\xe0\x7f\xff\xff\xf8\x0f\xff\xff\xe0\x3f\xff\xff\xf0\x5f\xff\xff\xf0\x1f\xff\xff\xf0\x1f\xf3\xfb\xe0",
];

/// Head down on the floor with the paws tucked under the chin, for the
/// curled-up sleep on `BODY_SIDE_LAYING`.
pub static HEAD_SIDE_CURLED: CharHead = CharHead {
    sprite: Sprite {
        width: 30,
        height: 23,
        frames: HEAD_SIDE_CURLED_FRAMES,
        fill_frames: Some(HEAD_SIDE_CURLED_FILL_FRAMES),
    },
    anchor_x: 22,
    anchor_y: 11,
    eye_x: 17,
    eye_y: 16,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 16, y: 23, view: AccessoryView::Side }),
    ear_mount: Some(Mount { x: 27, y: 7, view: AccessoryView::Side }),
    headband_mount: Some(Mount { x: 1, y: 9, view: AccessoryView::FrontFlipped }),
    collar_mount: Some(Mount { x: 25, y: 10, view: AccessoryView::Lay }),
    drips: &[(0, 5), (29, 4), (1, 21)],
};

const HEAD_SIDE_WITCH_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x7f\xf0\x00\x00\x01\xff\xf8\x00\x00\x07\xff\xfc\x00\x00\x0f\xff\xfe\x00\x00\x1f\xff\xfe\x00\x00\x1f\xff\xc2\x00\x00\x3f\xff\xc0\x00\x00\x28\x40\x40\x00\x00\x4b\x40\x20\x00\x00\x4b\x40\x20\x00\x00\x48\x40\x20\x00\x00\x7f\xff\xe0\x00\xff\xff\xff\xff\xf0\x7f\xe0\x00\x7f\xe0\x3f\xc0\x00\x3f\x80\x40\x00\x00\x00\x40\x20\x00\x00\x00\x80\x10\x00\x00\x01\x00\x08\x00\x00\x02\x00\x05\x00\x00\x04\x00\x03\x00\x00\x18\x00\x02\x00\x00\x10\x00\x04\x00\x00\x20\x00\x04\x00\x00\x20\x00\x04\x00\x00\x20\x00\x02\x00\x00\x40\x00\x01\x00\x00\x40\x00\x00\xc0\x00\x40\x00\x00\x3c\x00\x00\x00",
];

const HEAD_SIDE_WITCH_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x7f\xf0\x00\x00\x01\xff\xf8\x00\x00\x07\xff\xfc\x00\x00\x0f\xff\xfe\x00\x00\x1f\xff\xfe\x00\x00\x1f\xff\xc2\x00\x00\x3f\xff\xc0\x00\x00\x3f\xff\xc0\x00\x00\x7f\xff\xe0\x00\x00\x7f\xff\xe0\x00\x00\x7f\xff\xe0\x00\x00\x7f\xff\xe0\x00\xff\xff\xff\xff\xf0\x7f\xff\xff\xff\xe0\x3f\xff\xff\xff\x80\x7f\xff\xff\xff\xc0\x3f\xff\xff\xff\x80\x1f\xff\xff\xff\x00\x0f\xff\xff\xfe\x00\x07\xff\xff\xfc\x00\x03\xff\xff\xf8\x00\x03\xff\xff\xf0\x00\x07\xff\xff\xe0\x00\x07\xff\xff\xe0\x00\x07\xff\xff\xe0\x00\x03\xff\xff\xc0\x00\x01\xff\xff\xc0\x00\x00\xff\xff\xc0\x00\x00\x3f\xc0\x00\x00",
];

pub static HEAD_SIDE_WITCH: CharHead = CharHead {
    sprite: Sprite {
        width: 36,
        height: 29,
        frames: HEAD_SIDE_WITCH_FRAMES,
        fill_frames: Some(HEAD_SIDE_WITCH_FILL_FRAMES),
    },
    anchor_x: 19,
    anchor_y: 28,
    eye_x: 15,
    eye_y: 22,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 14, y: 29, view: AccessoryView::Witch }),
    ear_mount: None,
    headband_mount: None,
    collar_mount: Some(Mount { x: 15, y: 24, view: AccessoryView::Side }),
    drips: &[(0, 13), (35, 13), (13, 29)],
};

// --- Open-mouthed side heads --------------------------------------------------
// Drawn from the angry head (`HEAD_SIDE_AIRPLANE`): ears back, the back of
// the head and the throat where they were, only the face moving. On their
// 31x22 canvas a pixel (x, y) is the angry head's (x + 1, y - 1), so the
// anchor, eyes and mounts are the angry head's moved by that.
//
// On the standing body the back of the neck runs on from where these heads
// leave off. The sitting body expects the head to draw the nape (as the
// angry head does), so the sitting copies add it. They sit 5 px further
// forward than the angry head would put them, the jaw meeting the chest
// where it starts rather than running across it, and their nape slopes
// down to where the sitting body's back begins.

const HEAD_SIDE_YAWN1_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x03\xe0\x00\x00\x0c\x10\x00\x00\xf0\x60\xf8\x01\x00\x3f\x08\x02\x00\x00\x10\x04\x00\x02\x10\x18\x00\x0c\x20\x60\x00\x10\x40\x80\x00\x08\x80\x80\x00\x01\x00\x80\x00\x01\x00\x40\x00\x01\x00\x30\x00\x00\xc0\x08\x00\x00\x00\x04\x00\x00\x00\x04\x00\x00\x00\x04\x00\x00\x00\x08\x00\x00\x00\x10\x00\x00\x00\x08\x0f\xf0\x00\x07\xf0\x00\x00",
];

const HEAD_SIDE_YAWN1_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x03\xe0\x00\x00\x0f\xf0\x00\x00\xff\xe0\xf8\x01\xff\xff\xf8\x03\xff\xff\xf0\x07\xff\xff\xf0\x1f\xff\xff\xe0\x7f\xff\xff\xc0\xff\xff\xff\x80\xff\xff\xff\x00\xff\xff\xff\x00\x7f\xff\xff\x00\x3f\xff\xff\xc0\x0f\xff\xff\x80\x07\xff\xff\x00\x07\xff\xfe\x00\x07\xff\xfe\x00\x0f\xff\xfc\x00\x1f\xff\xf8\x00\x0f\xff\xf0\x00\x07\xf0\x00\x00",
];

/// Mouth opening, face tilting up: the start and end of a yawn.
pub static HEAD_SIDE_YAWN1: CharHead = CharHead {
    sprite: Sprite {
        width: 31,
        height: 22,
        frames: HEAD_SIDE_YAWN1_FRAMES,
        fill_frames: Some(HEAD_SIDE_YAWN1_FILL_FRAMES),
    },
    anchor_x: 21,
    anchor_y: 18,
    eye_x: 11,
    eye_y: 14,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 16, y: 22, view: AccessoryView::SideAngry }),
    ear_mount: Some(Mount { x: 25, y: 9, view: AccessoryView::Side }),
    // On the forehead's outline, which rose as the face tilted up.
    headband_mount: Some(Mount { x: 2, y: 8, view: AccessoryView::Side }),
    collar_mount: Some(Mount { x: 17, y: 14, view: AccessoryView::SideAngry }),
    drips: &[(8, 22), (1, 13), (28, 5)],
};

const HEAD_SIDE_YAWN1_SITTING_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x03\xe0\x00\x00\x0c\x10\x00\x00\xf0\x60\xf8\x01\x00\x3f\x08\x02\x00\x00\x10\x04\x00\x02\x10\x18\x00\x0c\x20\x60\x00\x10\x40\x80\x00\x08\x80\x80\x00\x01\x00\x80\x00\x01\x00\x40\x00\x01\x00\x30\x00\x00\xc0\x08\x00\x00\x20\x04\x00\x00\x18\x04\x00\x00\x04\x04\x00\x00\x00\x08\x00\x00\x00\x10\x00\x00\x00\x08\x0f\xf0\x00\x07\xf0\x00\x00",
];

const HEAD_SIDE_YAWN1_SITTING_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x03\xe0\x00\x00\x0f\xf0\x00\x00\xff\xe0\xf8\x01\xff\xff\xf8\x03\xff\xff\xf0\x07\xff\xff\xf0\x1f\xff\xff\xe0\x7f\xff\xff\xc0\xff\xff\xff\x80\xff\xff\xff\x00\xff\xff\xff\x00\x7f\xff\xff\x00\x3f\xff\xff\xc0\x0f\xff\xff\xe0\x07\xff\xff\xf8\x07\xff\xff\xfc\x07\xff\xfe\x00\x0f\xff\xfc\x00\x1f\xff\xf8\x00\x0f\xff\xf0\x00\x07\xf0\x00\x00",
];

/// `HEAD_SIDE_YAWN1` with the nape drawn in, for the sitting body.
pub static HEAD_SIDE_YAWN1_SITTING: CharHead = CharHead {
    sprite: Sprite {
        width: 31,
        height: 22,
        frames: HEAD_SIDE_YAWN1_SITTING_FRAMES,
        fill_frames: Some(HEAD_SIDE_YAWN1_SITTING_FILL_FRAMES),
    },
    anchor_x: 26,
    anchor_y: 18,
    eye_x: 11,
    eye_y: 14,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 16, y: 22, view: AccessoryView::SideAngry }),
    ear_mount: Some(Mount { x: 25, y: 9, view: AccessoryView::Side }),
    // On the forehead's outline, which rose as the face tilted up.
    headband_mount: Some(Mount { x: 2, y: 8, view: AccessoryView::Side }),
    collar_mount: Some(Mount { x: 17, y: 14, view: AccessoryView::SideAngry }),
    drips: &[(8, 22), (1, 13), (28, 5)],
};

const HEAD_SIDE_YAWN2_FRAMES: &[&[u8]] = &[
    b"\x00\x7f\xc0\x00\x01\x80\x3c\x00\x02\x00\x03\x00\x1c\x00\x00\x80\x20\x00\x07\x00\x20\x00\x00\xf0\x20\x00\x02\x0c\x1c\x00\x05\x82\x12\x00\x00\x0c\x01\x00\x00\x30\x00\x80\x00\xc0\x00\x40\x01\x00\x00\x40\x01\x00\x00\x40\x00\xc0\x00\x40\x00\x00\x00\x80\x00\x00\x01\x00\x00\x00\x00\xff\x00\x00\x00\x00\xc0\x00\x00\x00\x20\x00\x00\x00\x10\x00\x00\x00\x00\x00",
];

const HEAD_SIDE_YAWN2_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x7f\xc0\x00\x01\xff\xfc\x00\x03\xff\xff\x00\x1f\xff\xff\x80\x3f\xff\xff\x00\x3f\xff\xff\xf0\x3f\xff\xff\xfc\x1f\xff\xff\xfe\x13\xff\xff\xfc\x01\xff\xff\xf0\x00\xff\xff\xc0\x00\x7f\xff\x00\x00\x7f\xff\x00\x00\x7f\xff\xc0\x00\x7f\xff\x80\x00\xff\xff\x00\x01\xff\xfe\x00\x00\xff\xfe\x00\x00\x00\xfc\x00\x00\x00\x38\x00\x00\x00\x10\x00\x00\x00\x00\x00",
];

/// The full yawn: head tipped back, jaw wide. Same canvas as YAWN1; the
/// neck meets the body in the same place.
pub static HEAD_SIDE_YAWN2: CharHead = CharHead {
    sprite: Sprite {
        width: 31,
        height: 22,
        frames: HEAD_SIDE_YAWN2_FRAMES,
        fill_frames: Some(HEAD_SIDE_YAWN2_FILL_FRAMES),
    },
    anchor_x: 21,
    anchor_y: 18,
    eye_x: 13,
    eye_y: 5,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 16, y: 22, view: AccessoryView::SideAngry }),
    ear_mount: Some(Mount { x: 27, y: 7, view: AccessoryView::Side }),
    headband_mount: Some(Mount { x: 7, y: 1, view: AccessoryView::SideTilted }),
    collar_mount: Some(Mount { x: 17, y: 14, view: AccessoryView::SideAngry }),
    drips: &[(10, 18), (2, 7), (29, 9)],
};

const HEAD_SIDE_YAWN2_SITTING_FRAMES: &[&[u8]] = &[
    b"\x00\x7f\xc0\x00\x01\x80\x3c\x00\x02\x00\x03\x00\x1c\x00\x00\x80\x20\x00\x07\x00\x20\x00\x00\xf0\x20\x00\x02\x0c\x1c\x00\x05\x82\x12\x00\x00\x0c\x01\x00\x00\x30\x00\x80\x00\xc0\x00\x40\x01\x00\x00\x40\x01\x00\x00\x40\x00\xc0\x00\x40\x00\x20\x00\x80\x00\x18\x01\x00\x00\x04\x00\xff\x00\x00\x00\x00\xc0\x00\x00\x00\x20\x00\x00\x00\x10\x00\x00\x00\x00\x00",
];

const HEAD_SIDE_YAWN2_SITTING_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x7f\xc0\x00\x01\xff\xfc\x00\x03\xff\xff\x00\x1f\xff\xff\x80\x3f\xff\xff\x00\x3f\xff\xff\xf0\x3f\xff\xff\xfc\x1f\xff\xff\xfe\x13\xff\xff\xfc\x01\xff\xff\xf0\x00\xff\xff\xc0\x00\x7f\xff\x00\x00\x7f\xff\x00\x00\x7f\xff\xc0\x00\x7f\xff\xe0\x00\xff\xff\xf8\x01\xff\xff\xfc\x00\xff\xfe\x00\x00\x00\xfc\x00\x00\x00\x38\x00\x00\x00\x10\x00\x00\x00\x00\x00",
];

/// `HEAD_SIDE_YAWN2` with the nape drawn in, for the sitting body.
pub static HEAD_SIDE_YAWN2_SITTING: CharHead = CharHead {
    sprite: Sprite {
        width: 31,
        height: 22,
        frames: HEAD_SIDE_YAWN2_SITTING_FRAMES,
        fill_frames: Some(HEAD_SIDE_YAWN2_SITTING_FILL_FRAMES),
    },
    anchor_x: 26,
    anchor_y: 18,
    eye_x: 13,
    eye_y: 5,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 16, y: 22, view: AccessoryView::SideAngry }),
    ear_mount: Some(Mount { x: 27, y: 7, view: AccessoryView::Side }),
    headband_mount: Some(Mount { x: 7, y: 1, view: AccessoryView::SideTilted }),
    collar_mount: Some(Mount { x: 17, y: 14, view: AccessoryView::SideAngry }),
    drips: &[(10, 18), (2, 7), (29, 9)],
};

/// The angry head's drawing for open eyes (neutral, huge), which hang from
/// their middle row rather than sitting under a brow as the angry and
/// annoyed eyes do. Its headband sits higher, clear of them. The shut-mouth
/// step of side chattering and meowing; the open-mouth step is
/// `HEAD_SIDE_YAWN1_SITTING`.
pub static HEAD_SIDE_AIRPLANE_OPEN_EYES: CharHead = CharHead {
    sprite: Sprite {
        width: 30,
        height: 21,
        frames: HEAD_SIDE_AIRPLANE_FRAMES,
        fill_frames: Some(HEAD_SIDE_AIRPLANE_FILL_FRAMES),
    },
    anchor_x: 22,
    anchor_y: 17,
    eye_x: 13,
    eye_y: 12,
    speed: 1.0,
    extra_frames: 0,
    neck_mount: Some(Mount { x: 17, y: 21, view: AccessoryView::SideAngry }),
    ear_mount: Some(Mount { x: 26, y: 8, view: AccessoryView::Side }),
    headband_mount: Some(Mount { x: 6, y: 7, view: AccessoryView::Side }),
    collar_mount: Some(Mount { x: 18, y: 13, view: AccessoryView::SideAngry }),
    drips: &[(10, 21), (2, 19), (28, 5)],
};

const TAIL_ANNOYED_FRAMES: &[&[u8]] = &[
    b"\xe0\x00\x00\x1f\x00\x00\x00\xe0\x00\xc0\x18\x00\x3f\x07\x00\x00\xe0\xc0\x00\x1e\x20\x00\x01\xc0",
    b"\xe0\x00\x00\x1f\x00\x00\x00\xe0\x00\xc0\x18\x00\x3f\x07\x80\x00\xe0\x40\x00\x1f\x20\x00\x00\xc0",
    b"\xe0\x00\x00\x1f\x00\x00\x00\xf8\x00\xc0\x07\x00\x3f\x00\xc0\x00\xfe\x20\x00\x01\xc0\x00\x00\x00",
    b"\xe0\x00\x00\x1f\x00\x00\x00\xfc\x00\xc0\x03\xc0\x3f\x00\x20\x00\xff\xc0\x00\x00\x00\x00\x00\x00",
    b"\xe0\x00\x00\x1f\x00\x00\x00\xf0\x00\xc0\x0f\xc0\x3f\x00\x20\x00\xe3\xc0\x00\x1c\x00\x00\x00\x00",
    b"\xe0\x00\x00\x1f\x00\x00\x00\xe0\x00\xc0\x1c\x00\x3f\x03\xc0\x00\xe0\x20\x00\x1f\xc0\x00\x00\x00",
];

const TAIL_ANNOYED_FILL_FRAMES: &[&[u8]] = &[
    b"\xe0\x00\x00\xff\x00\x00\xff\xe0\x00\xff\xf8\x00\x3f\xff\x00\x00\xff\xc0\x00\x1f\xe0\x00\x01\xc0",
    b"\xe0\x00\x00\xff\x00\x00\xff\xe0\x00\xff\xf8\x00\x3f\xff\x80\x00\xff\xc0\x00\x1f\xe0\x00\x00\xc0",
    b"\xe0\x00\x00\xff\x00\x00\xff\xf8\x00\xff\xff\x00\x3f\xff\xc0\x00\xff\xe0\x00\x01\xc0\x00\x00\x00",
    b"\xe0\x00\x00\xff\x00\x00\xff\xfc\x00\xff\xff\xc0\x3f\xff\xe0\x00\xff\xc0\x00\x00\x00\x00\x00\x00",
    b"\xe0\x00\x00\xff\x00\x00\xff\xf0\x00\xff\xff\xc0\x3f\xff\xe0\x00\xff\xc0\x00\x1c\x00\x00\x00\x00",
    b"\xe0\x00\x00\xff\x00\x00\xff\xe0\x00\xff\xfc\x00\x3f\xff\xc0\x00\xff\xe0\x00\x1f\xc0\x00\x00\x00",
];

pub static TAIL_ANNOYED: CharTail = CharTail {
    sprite: Sprite {
        width: 19,
        height: 8,
        frames: TAIL_ANNOYED_FRAMES,
        fill_frames: Some(TAIL_ANNOYED_FILL_FRAMES),
    },
    anchor_x: 1,
    anchor_y: 2,
    speed: 12.0,
    extra_frames: 12,
    drips: &[(5, 5), (9, 6)],
};

const TAIL_ARCH_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x00\x1f\x00\x00\x60\x80\x00\x80\x40\x00\x00\x40\x00\x0c\x20\x00\x32\x20\x00\x41\x20\x00\x81\x10\x00\x00\x90\x00\x00\x88\x00\x00\x88\x00\x00\x48\x00\x00\x48\x00\x00\x48\x00\x00\x30\x00",
    b"\x00\x00\x00\x2a\x00\x00\x35\x00\x00\x40\x80\x00\x80\x40\x00\x00\x40\x00\x0c\x20\x00\x32\x20\x00\x41\x20\x00\x81\x10\x00\x00\x90\x00\x00\x90\x00\x00\x48\x00\x00\x44\x00\x00\x24\x00\x00\x12\x00\x00\x0c\x00",
    b"\x0a\x00\x00\x2a\x80\x00\x35\x20\x00\x40\xc0\x00\x80\x20\x00\x00\x40\x00\x0c\x20\x00\x32\x20\x00\x41\x20\x00\x81\x10\x00\x00\x90\x00\x00\x90\x00\x00\x4c\x00\x00\x43\x00\x00\x30\x80\x00\x0f\x00\x00\x00\x00",
    b"\x0a\x00\x00\x2a\x80\x00\x35\x20\x00\x40\xc0\x00\x80\x20\x00\x00\x40\x00\x0c\x20\x00\x32\x10\x00\x41\x20\x00\x81\x10\x00\x00\x88\x00\x00\x90\x00\x00\x4c\x00\x00\x43\x00\x00\x30\x80\x00\x0f\x00\x00\x00\x00",
    b"\x00\x00\x00\x2a\x80\x00\x35\x20\x00\x40\xc0\x00\x80\x20\x00\x00\x40\x00\x0c\x20\x00\x32\x10\x00\x41\x20\x00\x81\x10\x00\x00\x88\x00\x00\x90\x00\x00\x4c\x00\x00\x43\x00\x00\x30\x80\x00\x0f\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x3f\x00\x00\x40\x80\x00\x80\x40\x00\x00\x40\x00\x0c\x20\x00\x32\x10\x00\x41\x20\x00\x81\x10\x00\x00\x88\x00\x00\x90\x00\x00\x4c\x00\x00\x43\x00\x00\x30\x80\x00\x0f\x00\x00\x00\x00",
];

const TAIL_ARCH_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x00\x1f\x00\x00\x7f\x80\x00\xff\xc0\x00\xff\xc0\x00\xff\xe0\x00\xf3\xe0\x00\xc1\xe0\x00\x81\xf0\x00\x00\xf0\x00\x00\xf8\x00\x00\xf8\x00\x00\x78\x00\x00\x78\x00\x00\x78\x00\x00\x30\x00",
    b"\x00\x00\x00\x2a\x00\x00\x3f\x00\x00\x7f\x80\x00\xff\xc0\x00\xff\xc0\x00\xff\xe0\x00\xf3\xe0\x00\xc1\xe0\x00\x81\xf0\x00\x00\xf0\x00\x00\xf0\x00\x00\x78\x00\x00\x7c\x00\x00\x3c\x00\x00\x1e\x00\x00\x0c\x00",
    b"\x0a\x00\x00\x2a\x80\x00\x3f\x20\x00\x7f\xc0\x00\xff\xe0\x00\xff\xc0\x00\xff\xe0\x00\xf3\xe0\x00\xc1\xe0\x00\x81\xf0\x00\x00\xf0\x00\x00\xf0\x00\x00\x7c\x00\x00\x7f\x00\x00\x3f\x80\x00\x0f\x00\x00\x00\x00",
    b"\x0a\x00\x00\x2a\x80\x00\x3f\x20\x00\x7f\xc0\x00\xff\xe0\x00\xff\xc0\x00\xff\xe0\x00\xf3\xf0\x00\xc1\xe0\x00\x81\xf0\x00\x00\xf8\x00\x00\xf0\x00\x00\x7c\x00\x00\x7f\x00\x00\x3f\x80\x00\x0f\x00\x00\x00\x00",
    b"\x00\x00\x00\x2a\x80\x00\x3f\x20\x00\x7f\xc0\x00\xff\xe0\x00\xff\xc0\x00\xff\xe0\x00\xf3\xf0\x00\xc1\xe0\x00\x81\xf0\x00\x00\xf8\x00\x00\xf0\x00\x00\x7c\x00\x00\x7f\x00\x00\x3f\x80\x00\x0f\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x3f\x00\x00\x7f\x80\x00\xff\xc0\x00\xff\xc0\x00\xff\xe0\x00\xf3\xf0\x00\xc1\xe0\x00\x81\xf0\x00\x00\xf8\x00\x00\xf0\x00\x00\x7c\x00\x00\x7f\x00\x00\x3f\x80\x00\x0f\x00\x00\x00\x00",
];

/// The arched pose's tail: the puff runs from the base toward the tip.
pub static TAIL_ARCH: CharTail = CharTail {
    sprite: Sprite {
        width: 17,
        height: 17,
        frames: TAIL_ARCH_FRAMES,
        fill_frames: Some(TAIL_ARCH_FILL_FRAMES),
    },
    anchor_x: 0,
    anchor_y: 7,
    speed: 6.0,
    extra_frames: 0,
    drips: &[(4, 7), (13, 16)],
};

const TAIL_NEUTRAL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x78\x00\x86\x00\x71\x00\x08\x80\x04\x40\x02\x20\x01\x20\x01\x20\x01\x20\x01\x20\x06\x20\x38\x40\x00\x80\x01\x00\x06\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x3c\x00\x43\x00\x38\x80\x04\x40\x02\x20\x01\x10\x00\x90\x00\x90\x00\x90\x01\x20\x06\x20\x38\x40\x00\x80\x01\x00\x06\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x1e\x00\x21\x80\x1c\x40\x02\x20\x01\x10\x00\x88\x00\x48\x00\x48\x00\x48\x00\x90\x07\x10\x38\x20\x00\x40\x01\x80\x06\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x07\x00\x08\xc0\x06\x20\x01\x10\x00\x88\x00\x44\x00\x24\x00\x24\x00\x44\x00\x88\x07\x10\x38\x20\x00\x40\x01\x80\x06\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\xc0\x02\x20\x01\x10\x00\x88\x00\x44\x00\x24\x00\x24\x00\x24\x00\x44\x00\x88\x07\x10\x38\x20\x00\x40\x01\x80\x06\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\xc0\x01\x20\x00\x90\x00\x90\x00\x48\x00\x48\x00\x48\x00\x48\x00\x48\x00\x48\x00\x88\x07\x10\x38\x20\x00\x40\x01\x80\x06\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x40\x00\xa0\x00\xa0\x00\xa0\x00\x90\x00\x90\x00\x48\x00\x48\x00\x48\x00\x48\x00\x48\x00\x88\x00\x90\x07\x10\x38\x20\x00\x40\x01\x80\x06\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x10\x00\x28\x00\x28\x00\x48\x00\x48\x00\x48\x00\x48\x00\x48\x00\x48\x00\x48\x00\x88\x00\x88\x01\x10\x06\x10\x38\x20\x00\x40\x01\x80\x06\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x18\x00\x24\x00\x28\x00\x48\x00\x48\x00\x48\x00\x48\x00\x50\x00\x90\x00\x90\x00\x90\x01\x10\x02\x10\x04\x20\x38\x40\x00\x80\x01\x00\x06\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x1c\x00\x22\x00\x44\x00\x48\x00\x90\x00\x90\x00\x90\x00\x90\x01\x20\x01\x20\x01\x20\x02\x20\x04\x20\x38\x40\x00\x80\x01\x00\x06\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x38\x00\x44\x00\x88\x00\x90\x01\x20\x01\x20\x01\x20\x01\x20\x01\x20\x02\x20\x02\x40\x02\x40\x04\x40\x38\x80\x01\x00\x02\x00\x04\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x38\x00\x44\x00\x88\x01\x10\x01\x20\x01\x20\x01\x20\x01\x20\x01\x20\x02\x20\x02\x40\x02\x40\x04\x40\x38\x80\x01\x00\x02\x00\x04\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x10\x00\x68\x00\x88\x01\x10\x01\x20\x01\x20\x01\x20\x01\x20\x01\x20\x02\x20\x02\x20\x02\x40\x02\x40\x04\x40\x38\x80\x01\x00\x02\x00\x04\x00\x38\x00",
    b"\x00\x40\x00\xa0\x01\x20\x01\x20\x01\x20\x01\x20\x01\x20\x01\x20\x01\x20\x01\x20\x01\x20\x02\x40\x02\x40\x02\x40\x02\x40\x04\x80\x38\x80\x01\x00\x02\x00\x04\x00\x38\x00",
    b"\x00\x00\x0e\x00\x11\x00\x08\x80\x04\x40\x04\x40\x02\x20\x01\x20\x01\x20\x01\x20\x01\x20\x01\x20\x01\x20\x02\x20\x02\x40\x04\x40\x38\x80\x01\x00\x02\x00\x04\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x3c\x00\x42\x00\x31\x00\x08\x80\x04\x40\x02\x20\x01\x20\x01\x20\x01\x20\x01\x20\x01\x20\x06\x20\x38\x40\x00\x80\x01\x00\x06\x00\x38\x00",
];

const TAIL_NEUTRAL_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x78\x00\xfe\x00\x7f\x00\x0f\x80\x07\xc0\x03\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x07\xe0\x3f\xc0\x3f\x80\x3f\x00\x3e\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x3c\x00\x7f\x00\x3f\x80\x07\xc0\x03\xe0\x01\xf0\x00\xf0\x00\xf0\x00\xf0\x01\xe0\x07\xe0\x3f\xc0\x3f\x80\x3f\x00\x3e\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x1e\x00\x3f\x80\x1f\xc0\x03\xe0\x01\xf0\x00\xf8\x00\x78\x00\x78\x00\x78\x00\xf0\x07\xf0\x3f\xe0\x3f\xc0\x3f\x80\x3e\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x07\x00\x0f\xc0\x07\xe0\x01\xf0\x00\xf8\x00\x7c\x00\x3c\x00\x3c\x00\x7c\x00\xf8\x07\xf0\x3f\xe0\x3f\xc0\x3f\x80\x3e\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\xc0\x03\xe0\x01\xf0\x00\xf8\x00\x7c\x00\x3c\x00\x3c\x00\x3c\x00\x7c\x00\xf8\x07\xf0\x3f\xe0\x3f\xc0\x3f\x80\x3e\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\xc0\x01\xe0\x00\xf0\x00\xf0\x00\x78\x00\x78\x00\x78\x00\x78\x00\x78\x00\x78\x00\xf8\x07\xf0\x3f\xe0\x3f\xc0\x3f\x80\x3e\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x40\x00\xe0\x00\xe0\x00\xe0\x00\xf0\x00\xf0\x00\x78\x00\x78\x00\x78\x00\x78\x00\x78\x00\xf8\x00\xf0\x07\xf0\x3f\xe0\x3f\xc0\x3f\x80\x3e\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x10\x00\x38\x00\x38\x00\x78\x00\x78\x00\x78\x00\x78\x00\x78\x00\x78\x00\x78\x00\xf8\x00\xf8\x01\xf0\x07\xf0\x3f\xe0\x3f\xc0\x3f\x80\x3e\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x18\x00\x3c\x00\x38\x00\x78\x00\x78\x00\x78\x00\x78\x00\x70\x00\xf0\x00\xf0\x00\xf0\x01\xf0\x03\xf0\x07\xe0\x3f\xc0\x3f\x80\x3f\x00\x3e\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x1c\x00\x3e\x00\x7c\x00\x78\x00\xf0\x00\xf0\x00\xf0\x00\xf0\x01\xe0\x01\xe0\x01\xe0\x03\xe0\x07\xe0\x3f\xc0\x3f\x80\x3f\x00\x3e\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x38\x00\x7c\x00\xf8\x00\xf0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x03\xe0\x03\xc0\x03\xc0\x07\xc0\x3f\x80\x3f\x00\x3e\x00\x3c\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x38\x00\x7c\x00\xf8\x01\xf0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x03\xe0\x03\xc0\x03\xc0\x07\xc0\x3f\x80\x3f\x00\x3e\x00\x3c\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x10\x00\x78\x00\xf8\x01\xf0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x03\xe0\x03\xe0\x03\xc0\x03\xc0\x07\xc0\x3f\x80\x3f\x00\x3e\x00\x3c\x00\x38\x00",
    b"\x00\x40\x00\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x07\x80\x3f\x80\x3f\x00\x3e\x00\x3c\x00\x38\x00",
    b"\x00\x00\x0e\x00\x1f\x00\x0f\x80\x07\xc0\x07\xc0\x03\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x03\xe0\x03\xc0\x07\xc0\x3f\x80\x3f\x00\x3e\x00\x3c\x00\x38\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x3c\x00\x7e\x00\x3f\x00\x0f\x80\x07\xc0\x03\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x07\xe0\x3f\xc0\x3f\x80\x3f\x00\x3e\x00\x38\x00",
];

pub static TAIL_NEUTRAL: CharTail = CharTail {
    sprite: Sprite {
        width: 15,
        height: 21,
        frames: TAIL_NEUTRAL_FRAMES,
        fill_frames: Some(TAIL_NEUTRAL_FILL_FRAMES),
    },
    anchor_x: 3,
    anchor_y: 18,
    speed: 4.0,
    extra_frames: 0,
    drips: &[(9, 7), (8, 12)],
};

const TAIL_NEUTRAL2_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x70\x00\x88\x00\x64\x00\x12\x00\x09\x00\x09\x00\x04\x80\x04\x80\x02\x40\x02\x40\x02\x40\x02\x40\x02\x40\x02\x40\x02\x40\x00\x40\x00\x40\x00\x80\x00\x80\x01\x00\x02\x00",
    b"\x00\x00\x00\x00\x38\x00\x44\x00\x32\x00\x09\x00\x04\x80\x04\x80\x02\x40\x02\x40\x01\x20\x01\x20\x01\x20\x01\x20\x01\x20\x02\x40\x02\x40\x00\x40\x00\x40\x00\x80\x00\x80\x01\x00\x02\x00",
    b"\x00\x00\x00\x00\x0e\x00\x11\x00\x0c\x80\x02\x40\x01\x20\x01\x20\x00\x90\x00\x90\x00\x90\x00\x90\x01\x20\x01\x20\x01\x20\x02\x40\x02\x40\x00\x40\x00\x40\x00\x80\x00\x80\x01\x00\x02\x00",
    b"\x00\x00\x03\x00\x04\x80\x02\x40\x02\x20\x01\x10\x00\x90\x00\x90\x00\x90\x00\x90\x00\x90\x00\x90\x01\x20\x01\x20\x01\x20\x02\x40\x02\x40\x00\x40\x00\x40\x00\x80\x00\x80\x01\x00\x02\x00",
    b"\x00\x60\x00\x90\x00\x90\x00\x90\x00\x90\x00\x48\x00\x48\x00\x48\x00\x90\x00\x90\x00\x90\x00\x90\x01\x20\x01\x20\x01\x20\x02\x40\x02\x40\x00\x40\x00\x40\x00\x80\x00\x80\x01\x00\x02\x00",
    b"\x00\x30\x00\x48\x00\x48\x00\x48\x00\x48\x00\x48\x00\x48\x00\x48\x00\x90\x00\x90\x00\x90\x00\x90\x01\x20\x01\x20\x01\x20\x02\x40\x02\x40\x00\x40\x00\x40\x00\x80\x00\x80\x01\x00\x02\x00",
    b"\x00\x30\x00\x48\x00\x48\x00\x48\x00\x48\x00\x90\x00\x90\x00\x90\x00\x90\x01\x20\x01\x20\x01\x20\x01\x20\x01\x20\x01\x20\x02\x40\x02\x40\x00\x40\x00\x40\x00\x80\x00\x80\x01\x00\x02\x00",
    b"\x00\x60\x00\x90\x00\x90\x01\x20\x01\x20\x02\x40\x02\x40\x02\x40\x02\x40\x02\x40\x02\x40\x02\x40\x01\x20\x01\x20\x01\x20\x02\x40\x02\x40\x00\x40\x00\x40\x00\x80\x00\x80\x01\x00\x02\x00",
    b"\x01\x80\x02\x40\x04\x40\x04\x80\x04\x80\x04\x80\x04\x80\x04\x80\x02\x40\x02\x40\x02\x40\x02\x40\x01\x20\x01\x20\x01\x20\x02\x40\x02\x40\x00\x40\x00\x40\x00\x80\x00\x80\x01\x00\x02\x00",
    b"\x00\x00\x18\x00\x24\x00\x22\x00\x11\x00\x09\x00\x04\x80\x04\x80\x02\x40\x02\x40\x02\x40\x02\x40\x01\x20\x01\x20\x01\x20\x02\x40\x02\x40\x00\x40\x00\x40\x00\x80\x00\x80\x01\x00\x02\x00",
];

const TAIL_NEUTRAL2_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x70\x00\xf8\x00\x7c\x00\x1e\x00\x0f\x00\x0f\x00\x07\x80\x07\x80\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\x80\x03\x80\x03\x00\x02\x00",
    b"\x00\x00\x00\x00\x38\x00\x7c\x00\x3e\x00\x0f\x00\x07\x80\x07\x80\x03\xc0\x03\xc0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\x80\x03\x80\x03\x00\x02\x00",
    b"\x00\x00\x00\x00\x0e\x00\x1f\x00\x0f\x80\x03\xc0\x01\xe0\x01\xe0\x00\xf0\x00\xf0\x00\xf0\x00\xf0\x01\xe0\x01\xe0\x01\xe0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\x80\x03\x80\x03\x00\x02\x00",
    b"\x00\x00\x03\x00\x07\x80\x03\xc0\x03\xe0\x01\xf0\x00\xf0\x00\xf0\x00\xf0\x00\xf0\x00\xf0\x00\xf0\x01\xe0\x01\xe0\x01\xe0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\x80\x03\x80\x03\x00\x02\x00",
    b"\x00\x60\x00\xf0\x00\xf0\x00\xf0\x00\xf0\x00\x78\x00\x78\x00\x78\x00\xf0\x00\xf0\x00\xf0\x00\xf0\x01\xe0\x01\xe0\x01\xe0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\x80\x03\x80\x03\x00\x02\x00",
    b"\x00\x30\x00\x78\x00\x78\x00\x78\x00\x78\x00\x78\x00\x78\x00\x78\x00\xf0\x00\xf0\x00\xf0\x00\xf0\x01\xe0\x01\xe0\x01\xe0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\x80\x03\x80\x03\x00\x02\x00",
    b"\x00\x30\x00\x78\x00\x78\x00\x78\x00\x78\x00\xf0\x00\xf0\x00\xf0\x00\xf0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x01\xe0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\x80\x03\x80\x03\x00\x02\x00",
    b"\x00\x60\x00\xf0\x00\xf0\x01\xe0\x01\xe0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x01\xe0\x01\xe0\x01\xe0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\x80\x03\x80\x03\x00\x02\x00",
    b"\x01\x80\x03\xc0\x07\xc0\x07\x80\x07\x80\x07\x80\x07\x80\x07\x80\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x01\xe0\x01\xe0\x01\xe0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\x80\x03\x80\x03\x00\x02\x00",
    b"\x00\x00\x18\x00\x3c\x00\x3e\x00\x1f\x00\x0f\x00\x07\x80\x07\x80\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x01\xe0\x01\xe0\x01\xe0\x03\xc0\x03\xc0\x03\xc0\x03\xc0\x03\x80\x03\x80\x03\x00\x02\x00",
];

pub static TAIL_NEUTRAL2: CharTail = CharTail {
    sprite: Sprite {
        width: 13,
        height: 23,
        frames: TAIL_NEUTRAL2_FRAMES,
        fill_frames: Some(TAIL_NEUTRAL2_FILL_FRAMES),
    },
    anchor_x: 7,
    anchor_y: 19,
    speed: 4.0,
    extra_frames: 0,
    drips: &[(8, 7), (8, 13)],
};

const TAIL_SHOCKED_FRAMES: &[&[u8]] = &[
    b"\x02\x00\x05\x00\x05\x00\x09\x00\x09\x00\x11\x00\x12\x00\x12\x00\x22\x00\x24\x00\x44\x00\x48\x00\x88\x00\x08\x00\x10\x00\x10\x00\x10\x00\x20\x00\x40\x00",
    b"\x02\x00\x05\x00\x05\x00\x09\x00\x09\x00\x11\x00\x12\x00\x12\x00\x22\x00\x24\x00\x44\x00\x88\x00\x88\x00\x08\x00\x08\x00\x10\x00\x10\x00\x20\x00\x40\x00",
    b"\x02\x00\x05\x00\x05\x00\x09\x00\x09\x00\x11\x00\x12\x00\x12\x00\x22\x00\x44\x00\x44\x00\x48\x00\x84\x00\x08\x00\x10\x00\x10\x00\x10\x00\x20\x00\x40\x00",
    b"\x02\x00\x05\x00\x05\x00\x09\x00\x09\x00\x11\x00\x12\x00\x22\x00\x22\x00\x24\x00\x42\x00\x44\x00\x88\x00\x08\x00\x10\x00\x10\x00\x10\x00\x20\x00\x40\x00",
    b"\x02\x00\x05\x00\x05\x00\x09\x00\x19\x00\x21\x00\x12\x00\x12\x00\x21\x00\x22\x00\x44\x00\x48\x00\x88\x00\x08\x00\x10\x00\x10\x00\x10\x00\x20\x00\x40\x00",
    b"\x02\x00\x05\x00\x0d\x00\x11\x00\x09\x00\x11\x00\x11\x00\x12\x00\x22\x00\x24\x00\x44\x00\x48\x00\x88\x00\x08\x00\x10\x00\x10\x00\x10\x00\x20\x00\x40\x00",
    b"\x06\x00\x09\x00\x05\x00\x09\x00\x08\x80\x11\x00\x12\x00\x12\x00\x22\x00\x24\x00\x44\x00\x48\x00\x88\x00\x08\x00\x10\x00\x10\x00\x10\x00\x20\x00\x40\x00",
    b"\x02\x00\x05\x00\x04\x80\x09\x00\x09\x00\x11\x00\x12\x00\x12\x00\x22\x00\x24\x00\x44\x00\x48\x00\x88\x00\x08\x00\x10\x00\x10\x00\x10\x00\x20\x00\x40\x00",
];

const TAIL_SHOCKED_FILL_FRAMES: &[&[u8]] = &[
    b"\x02\x00\x07\x00\x07\x00\x0f\x00\x0f\x00\x1f\x00\x1e\x00\x1e\x00\x3e\x00\x3c\x00\x7c\x00\x78\x00\xf8\x00\xf8\x00\xf0\x00\xf0\x00\xf0\x00\xe0\x00\xc0\x00",
    b"\x02\x00\x07\x00\x07\x00\x0f\x00\x0f\x00\x1f\x00\x1e\x00\x1e\x00\x3e\x00\x3c\x00\x7c\x00\xf8\x00\xf8\x00\xf8\x00\xf8\x00\xf0\x00\xf0\x00\xe0\x00\xc0\x00",
    b"\x02\x00\x07\x00\x07\x00\x0f\x00\x0f\x00\x1f\x00\x1e\x00\x1e\x00\x3e\x00\x7c\x00\x7c\x00\x78\x00\xfc\x00\xf8\x00\xf0\x00\xf0\x00\xf0\x00\xe0\x00\xc0\x00",
    b"\x02\x00\x07\x00\x07\x00\x0f\x00\x0f\x00\x1f\x00\x1e\x00\x3e\x00\x3e\x00\x3c\x00\x7e\x00\x7c\x00\xf8\x00\xf8\x00\xf0\x00\xf0\x00\xf0\x00\xe0\x00\xc0\x00",
    b"\x02\x00\x07\x00\x07\x00\x0f\x00\x1f\x00\x3f\x00\x1e\x00\x1e\x00\x3f\x00\x3e\x00\x7c\x00\x78\x00\xf8\x00\xf8\x00\xf0\x00\xf0\x00\xf0\x00\xe0\x00\xc0\x00",
    b"\x02\x00\x07\x00\x0f\x00\x1f\x00\x0f\x00\x1f\x00\x1f\x00\x1e\x00\x3e\x00\x3c\x00\x7c\x00\x78\x00\xf8\x00\xf8\x00\xf0\x00\xf0\x00\xf0\x00\xe0\x00\xc0\x00",
    b"\x06\x00\x0f\x00\x07\x00\x0f\x00\x0f\x80\x1f\x00\x1e\x00\x1e\x00\x3e\x00\x3c\x00\x7c\x00\x78\x00\xf8\x00\xf8\x00\xf0\x00\xf0\x00\xf0\x00\xe0\x00\xc0\x00",
    b"\x02\x00\x07\x00\x07\x80\x0f\x00\x0f\x00\x1f\x00\x1e\x00\x1e\x00\x3e\x00\x3c\x00\x7c\x00\x78\x00\xf8\x00\xf8\x00\xf0\x00\xf0\x00\xf0\x00\xe0\x00\xc0\x00",
];

pub static TAIL_SHOCKED: CharTail = CharTail {
    sprite: Sprite {
        width: 9,
        height: 19,
        frames: TAIL_SHOCKED_FRAMES,
        fill_frames: Some(TAIL_SHOCKED_FILL_FRAMES),
    },
    anchor_x: 1,
    anchor_y: 16,
    speed: 8.0,
    extra_frames: 20,
    drips: &[(3, 12)],
};

const TAIL_SICK_FRAMES: &[&[u8]] = &[
    b"\x80\x00\x40\x00\x30\x00\x0e\x00\xc1\xfe\x30\x01\x0f\xfe",
    b"\x80\x00\x40\x00\x30\x00\x0e\x1e\xc1\xe1\x30\x06\x0f\xf8",
    b"\x80\x00\x40\x00\x30\x00\x0e\x7e\xc1\x81\x30\x1e\x0f\xe0",
    b"\x80\x00\x40\x00\x30\x00\x0e\x78\xc1\x86\x30\x31\x0f\xce",
    b"\x80\x00\x40\x00\x30\x00\x0e\xf0\xc1\x0e\x30\x61\x0f\x9e",
    b"\x80\x00\x40\x00\x30\x00\x0f\x80\xc0\x7e\x38\x01\x07\xfe",
];

const TAIL_SICK_FILL_FRAMES: &[&[u8]] = &[
    b"\x80\x00\xc0\x00\xf0\x00\xfe\x00\xff\xfe\x3f\xff\x0f\xfe",
    b"\x80\x00\xc0\x00\xf0\x00\xfe\x1e\xff\xff\x3f\xfe\x0f\xf8",
    b"\x80\x00\xc0\x00\xf0\x00\xfe\x7e\xff\xff\x3f\xfe\x0f\xe0",
    b"\x80\x00\xc0\x00\xf0\x00\xfe\x78\xff\xfe\x3f\xff\x0f\xce",
    b"\x80\x00\xc0\x00\xf0\x00\xfe\xf0\xff\xfe\x3f\xff\x0f\x9e",
    b"\x80\x00\xc0\x00\xf0\x00\xff\x80\xff\xfe\x3f\xff\x07\xfe",
];

pub static TAIL_SICK: CharTail = CharTail {
    sprite: Sprite {
        width: 16,
        height: 7,
        frames: TAIL_SICK_FRAMES,
        fill_frames: Some(TAIL_SICK_FILL_FRAMES),
    },
    anchor_x: 0,
    anchor_y: 3,
    speed: 4.0,
    extra_frames: 16,
    drips: &[(7, 7), (13, 7)],
};

const TAIL_UP_NEUTRAL_FRAMES: &[&[u8]] = &[
    b"\x08\x00\x14\x00\x22\x00\x22\x00\x21\x00\x11\x00\x11\x00\x11\x00\x08\x80\x08\x80\x08\x80\x08\x80\x08\x40\x04\x40\x04\x40\x04\x40\x02\x40\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20",
    b"\x10\x00\x28\x00\x44\x00\x44\x00\x42\x00\x22\x00\x22\x00\x22\x00\x11\x00\x11\x00\x10\x80\x08\x80\x08\x40\x04\x40\x04\x40\x04\x40\x04\x40\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20",
    b"\x00\x00\x70\x00\x88\x00\x88\x00\x84\x00\x44\x00\x42\x00\x22\x00\x21\x00\x11\x00\x10\x80\x08\x80\x08\x40\x04\x40\x04\x40\x04\x40\x04\x40\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20",
    b"\x00\x00\x38\x00\x44\x00\x44\x00\x42\x00\x22\x00\x22\x00\x22\x00\x11\x00\x11\x00\x10\x80\x08\x80\x08\x40\x04\x40\x04\x40\x04\x40\x04\x40\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20",
    b"\x08\x00\x14\x00\x22\x00\x22\x00\x21\x00\x11\x00\x11\x00\x11\x00\x08\x80\x08\x80\x08\x80\x08\x80\x08\x40\x04\x40\x04\x40\x04\x40\x02\x40\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20",
    b"\x04\x00\x0a\x00\x11\x00\x11\x00\x11\x00\x11\x00\x08\x80\x08\x80\x08\x80\x08\x80\x08\x40\x04\x40\x04\x40\x04\x40\x04\x40\x04\x40\x02\x40\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20",
    b"\x02\x00\x05\x00\x08\x80\x08\x80\x08\x80\x08\x80\x08\x80\x08\x80\x08\x80\x08\x80\x08\x40\x04\x40\x04\x40\x04\x40\x04\x40\x04\x40\x02\x40\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20",
    b"\x00\x80\x01\x40\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x04\x40\x04\x40\x04\x40\x04\x40\x04\x40\x04\x40\x04\x40\x04\x40\x04\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20",
    b"\x00\x00\x00\xe0\x01\x10\x01\x10\x01\x10\x01\x10\x01\x10\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20",
    b"\x00\x00\x00\x38\x00\x44\x00\x84\x00\x88\x01\x08\x01\x10\x01\x10\x02\x10\x02\x20\x02\x20\x02\x20\x04\x40\x04\x40\x04\x40\x04\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20",
    b"\x00\x00\x00\x38\x00\x44\x00\x44\x00\x88\x00\x88\x01\x10\x01\x10\x01\x10\x02\x20\x02\x20\x02\x20\x04\x40\x04\x40\x04\x40\x04\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20",
    b"\x00\x00\x00\xe0\x01\x10\x01\x10\x01\x10\x01\x10\x02\x10\x02\x20\x02\x20\x02\x20\x04\x40\x04\x40\x04\x40\x04\x40\x04\x40\x04\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20",
    b"\x00\x80\x01\x40\x02\x20\x02\x20\x02\x20\x02\x20\x04\x20\x04\x20\x04\x40\x04\x40\x04\x40\x04\x40\x04\x40\x04\x40\x04\x40\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20",
    b"\x02\x00\x05\x00\x08\x80\x08\x80\x08\x80\x08\x80\x08\x80\x08\x80\x04\x40\x04\x40\x04\x40\x04\x40\x04\x40\x04\x40\x04\x40\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20\x02\x20",
];

const TAIL_UP_NEUTRAL_FILL_FRAMES: &[&[u8]] = &[
    b"\x08\x00\x1c\x00\x3e\x00\x3e\x00\x3f\x00\x1f\x00\x1f\x00\x1f\x00\x0f\x80\x0f\x80\x0f\x80\x0f\x80\x0f\xc0\x07\xc0\x07\xc0\x07\xc0\x03\xc0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0",
    b"\x10\x00\x38\x00\x7c\x00\x7c\x00\x7e\x00\x3e\x00\x3e\x00\x3e\x00\x1f\x00\x1f\x00\x1f\x80\x0f\x80\x0f\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0",
    b"\x00\x00\x70\x00\xf8\x00\xf8\x00\xfc\x00\x7c\x00\x7e\x00\x3e\x00\x3f\x00\x1f\x00\x1f\x80\x0f\x80\x0f\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0",
    b"\x00\x00\x38\x00\x7c\x00\x7c\x00\x7e\x00\x3e\x00\x3e\x00\x3e\x00\x1f\x00\x1f\x00\x1f\x80\x0f\x80\x0f\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0",
    b"\x08\x00\x1c\x00\x3e\x00\x3e\x00\x3f\x00\x1f\x00\x1f\x00\x1f\x00\x0f\x80\x0f\x80\x0f\x80\x0f\x80\x0f\xc0\x07\xc0\x07\xc0\x07\xc0\x03\xc0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0",
    b"\x04\x00\x0e\x00\x1f\x00\x1f\x00\x1f\x00\x1f\x00\x0f\x80\x0f\x80\x0f\x80\x0f\x80\x0f\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x03\xc0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0",
    b"\x02\x00\x07\x00\x0f\x80\x0f\x80\x0f\x80\x0f\x80\x0f\x80\x0f\x80\x0f\x80\x0f\x80\x0f\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x03\xc0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0",
    b"\x00\x80\x01\xc0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0",
    b"\x00\x00\x00\xe0\x01\xf0\x01\xf0\x01\xf0\x01\xf0\x01\xf0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0",
    b"\x00\x00\x00\x38\x00\x7c\x00\xfc\x00\xf8\x01\xf8\x01\xf0\x01\xf0\x03\xf0\x03\xe0\x03\xe0\x03\xe0\x07\xc0\x07\xc0\x07\xc0\x07\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0",
    b"\x00\x00\x00\x38\x00\x7c\x00\x7c\x00\xf8\x00\xf8\x01\xf0\x01\xf0\x01\xf0\x03\xe0\x03\xe0\x03\xe0\x07\xc0\x07\xc0\x07\xc0\x07\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0",
    b"\x00\x00\x00\xe0\x01\xf0\x01\xf0\x01\xf0\x01\xf0\x03\xf0\x03\xe0\x03\xe0\x03\xe0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0",
    b"\x00\x80\x01\xc0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x07\xe0\x07\xe0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0",
    b"\x02\x00\x07\x00\x0f\x80\x0f\x80\x0f\x80\x0f\x80\x0f\x80\x0f\x80\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x07\xc0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0\x03\xe0",
];

pub static TAIL_UP_NEUTRAL: CharTail = CharTail {
    sprite: Sprite {
        width: 14,
        height: 22,
        frames: TAIL_UP_NEUTRAL_FRAMES,
        fill_frames: Some(TAIL_UP_NEUTRAL_FILL_FRAMES),
    },
    anchor_x: 9,
    anchor_y: 22,
    speed: 8.0,
    extra_frames: 0,
    drips: &[(7, 7), (8, 13)],
};

const TAIL_UP_NEUTRAL2_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\xc0\x00\x00\x0e\x20\x00\x01\xf0\x10\x00\x0e\x00\x20\x07\xf0\x00\xc0\x18\x00\x0f\x00\x20\x00\xf0\x00\x40\x1f\x00\x00\x81\xe0\x00\x00\x82\x00\x00\x00\x84\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x01\xc0\x00\x00\x0e\x20\x00\x00\x70\x10\x00\x01\x80\x20\x00\x1e\x00\xc0\x07\xe0\x0f\x00\x18\x00\x30\x00\x20\x00\xc0\x00\x40\x1f\x00\x00\x81\xe0\x00\x00\x82\x00\x00\x00\x84\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x01\xc0\x00\x00\x06\x20\x00\x00\x18\x20\x00\x00\x60\x20\x00\x01\x80\xc0\x00\x1e\x03\x00\x07\xe0\x0c\x00\x18\x00\x30\x00\x20\x00\xc0\x00\x40\x1f\x00\x00\x81\xe0\x00\x00\x82\x00\x00\x00\x84\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x01\xc0\x00\x00\x0e\x20\x00\x00\x70\x20\x00\x01\x80\x20\x00\x1e\x00\xc0\x07\xe0\x0f\x00\x18\x00\x30\x00\x20\x00\xc0\x00\x40\x1f\x00\x00\x81\xe0\x00\x00\x82\x00\x00\x00\x84\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\xc0\x00\x00\x0e\x20\x00\x01\xf0\x10\x00\x0e\x00\x20\x07\xf0\x00\xc0\x18\x00\x0f\x00\x20\x00\xf0\x00\x40\x1f\x00\x00\x81\xe0\x00\x00\x82\x00\x00\x00\x84\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x03\xc0\x00\x00\x7c\x20\x00\x0f\x80\x10\x07\xf0\x00\x20\x18\x00\x03\xc0\x20\x00\x3c\x00\x40\x1f\xc0\x00\x81\xe0\x00\x00\x82\x00\x00\x00\x84\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x7f\xc0\x00\x0f\x80\x20\x07\xf0\x00\x10\x18\x00\x00\x20\x20\x00\x3f\xc0\x40\x1f\xc0\x00\x81\xe0\x00\x00\x82\x00\x00\x00\x84\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x0f\xf8\x00\x07\xf0\x07\xc0\x18\x00\x00\x20\x20\x00\x00\x10\x40\x07\xf8\x20\x81\xf8\x07\xc0\x82\x00\x00\x00\x84\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x07\xff\xf8\x00\x18\x00\x07\xc0\x20\x00\x00\x20\x40\x00\x00\x20\x81\xff\xf8\x20\x82\x00\x07\xc0\x84\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x0f\x00\x00\x07\xf0\xf0\x00\x18\x00\x0e\x00\x20\x00\x01\x80\x40\x07\x00\x40\x81\xf8\xe0\x20\x82\x00\x1c\x20\x84\x00\x03\x20\x00\x00\x00\xc0",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x0f\x00\x00\x07\xf0\xe0\x00\x18\x00\x1c\x00\x20\x00\x03\x00\x40\x07\x00\xc0\x81\xf8\xe0\x20\x82\x00\x1c\x20\x84\x00\x03\x20\x00\x00\x00\xc0",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x0f\xc0\x00\x07\xf0\x3c\x00\x18\x00\x03\xc0\x20\x00\x00\x20\x40\x07\xc0\x20\x81\xf8\x38\x20\x82\x00\x07\xc0\x84\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x07\xfc\x00\x07\xf8\x03\xc0\x18\x00\x00\x20\x20\x00\x00\x10\x40\x07\xf0\x20\x81\xf8\x0f\xc0\x82\x00\x00\x00\x84\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x0f\xc0\x00\x07\xf0\x20\x07\xf8\x00\x10\x18\x00\x00\x20\x20\x00\x0f\xc0\x40\x07\xf0\x00\x81\xf8\x00\x00\x82\x00\x00\x00\x84\x00\x00\x00\x00\x00\x00\x00",
];

const TAIL_UP_NEUTRAL2_FILL_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\xc0\x00\x00\x0f\xe0\x00\x01\xff\xf0\x00\x0f\xff\xe0\x07\xff\xff\xc0\x1f\xff\xff\x00\x3f\xff\xf0\x00\x7f\xff\x00\x00\xff\xe0\x00\x00\xfe\x00\x00\x00\xfc\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x01\xc0\x00\x00\x0f\xe0\x00\x00\x7f\xf0\x00\x01\xff\xe0\x00\x1f\xff\xc0\x07\xff\xff\x00\x1f\xff\xf0\x00\x3f\xff\xc0\x00\x7f\xff\x00\x00\xff\xe0\x00\x00\xfe\x00\x00\x00\xfc\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x01\xc0\x00\x00\x07\xe0\x00\x00\x1f\xe0\x00\x00\x7f\xe0\x00\x01\xff\xc0\x00\x1f\xff\x00\x07\xff\xfc\x00\x1f\xff\xf0\x00\x3f\xff\xc0\x00\x7f\xff\x00\x00\xff\xe0\x00\x00\xfe\x00\x00\x00\xfc\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x01\xc0\x00\x00\x0f\xe0\x00\x00\x7f\xe0\x00\x01\xff\xe0\x00\x1f\xff\xc0\x07\xff\xff\x00\x1f\xff\xf0\x00\x3f\xff\xc0\x00\x7f\xff\x00\x00\xff\xe0\x00\x00\xfe\x00\x00\x00\xfc\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\xc0\x00\x00\x0f\xe0\x00\x01\xff\xf0\x00\x0f\xff\xe0\x07\xff\xff\xc0\x1f\xff\xff\x00\x3f\xff\xf0\x00\x7f\xff\x00\x00\xff\xe0\x00\x00\xfe\x00\x00\x00\xfc\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x03\xc0\x00\x00\x7f\xe0\x00\x0f\xff\xf0\x07\xff\xff\xe0\x1f\xff\xff\xc0\x3f\xff\xfc\x00\x7f\xff\xc0\x00\xff\xe0\x00\x00\xfe\x00\x00\x00\xfc\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x7f\xc0\x00\x0f\xff\xe0\x07\xff\xff\xf0\x1f\xff\xff\xe0\x3f\xff\xff\xc0\x7f\xff\xc0\x00\xff\xe0\x00\x00\xfe\x00\x00\x00\xfc\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x0f\xf8\x00\x07\xff\xff\xc0\x1f\xff\xff\xe0\x3f\xff\xff\xf0\x7f\xff\xff\xe0\xff\xf8\x07\xc0\xfe\x00\x00\x00\xfc\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x07\xff\xf8\x00\x1f\xff\xff\xc0\x3f\xff\xff\xe0\x7f\xff\xff\xe0\xff\xff\xff\xe0\xfe\x00\x07\xc0\xfc\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x0f\x00\x00\x07\xff\xf0\x00\x1f\xff\xfe\x00\x3f\xff\xff\x80\x7f\xff\xff\xc0\xff\xf8\xff\xe0\xfe\x00\x1f\xe0\xfc\x00\x03\xe0\x00\x00\x00\xc0",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x0f\x00\x00\x07\xff\xe0\x00\x1f\xff\xfc\x00\x3f\xff\xff\x00\x7f\xff\xff\xc0\xff\xf8\xff\xe0\xfe\x00\x1f\xe0\xfc\x00\x03\xe0\x00\x00\x00\xc0",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x0f\xc0\x00\x07\xff\xfc\x00\x1f\xff\xff\xc0\x3f\xff\xff\xe0\x7f\xff\xff\xe0\xff\xf8\x3f\xe0\xfe\x00\x07\xc0\xfc\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x07\xfc\x00\x07\xff\xff\xc0\x1f\xff\xff\xe0\x3f\xff\xff\xf0\x7f\xff\xff\xe0\xff\xf8\x0f\xc0\xfe\x00\x00\x00\xfc\x00\x00\x00\x00\x00\x00\x00",
    b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x0f\xc0\x00\x07\xff\xe0\x07\xff\xff\xf0\x1f\xff\xff\xe0\x3f\xff\xff\xc0\x7f\xff\xf0\x00\xff\xf8\x00\x00\xfe\x00\x00\x00\xfc\x00\x00\x00\x00\x00\x00\x00",
];

pub static TAIL_UP_NEUTRAL2: CharTail = CharTail {
    sprite: Sprite {
        width: 28,
        height: 14,
        frames: TAIL_UP_NEUTRAL2_FRAMES,
        fill_frames: Some(TAIL_UP_NEUTRAL2_FILL_FRAMES),
    },
    anchor_x: 4,
    anchor_y: 13,
    speed: 8.0,
    extra_frames: 0,
    drips: &[(8, 11), (18, 9)],
};

const TAIL_WRAP_1: &[u8] = b"\x00\x00\xc0\x00\x00\x20\x00\x00\x10\x60\x00\x08\x98\x00\x88\x87\xff\x08\x40\x00\x10\x30\x00\x20\x0f\xff\xc0";
const TAIL_WRAP_2: &[u8] = b"\x00\x00\xc0\x00\x00\x20\x00\x00\x10\x00\x00\x08\x70\x00\x88\x8f\xff\x08\x80\x00\x10\x40\x00\x20\x3f\xff\xc0";
const TAIL_WRAP_3: &[u8] = b"\x00\x00\xc0\x00\x00\x20\x00\x00\x10\x00\x00\x08\x00\x00\x88\x7f\xff\x08\x80\x00\x10\x80\x00\x20\x7f\xff\xc0";
const TAIL_WRAP_FILL_1: &[u8] = b"\x00\x00\xc0\x00\x00\xe0\x00\x00\xf0\x60\x00\xf8\xf8\x00\xf8\xff\xff\xf8\x7f\xff\xf0\x3f\xff\xe0\x0f\xff\xc0";
const TAIL_WRAP_FILL_2: &[u8] = b"\x00\x00\xc0\x00\x00\xe0\x00\x00\xf0\x00\x00\xf8\x70\x00\xf8\xff\xff\xf8\xff\xff\xf0\x7f\xff\xe0\x3f\xff\xc0";
const TAIL_WRAP_FILL_3: &[u8] = b"\x00\x00\xc0\x00\x00\xe0\x00\x00\xf0\x00\x00\xf8\x00\x00\xf8\x7f\xff\xf8\xff\xff\xf0\xff\xff\xe0\x7f\xff\xc0";

// Tip flat first, so the extra frames rest there: lift, settle, pause.
const TAIL_WRAP_FRAMES: &[&[u8]] = &[TAIL_WRAP_3, TAIL_WRAP_2, TAIL_WRAP_1, TAIL_WRAP_2];
const TAIL_WRAP_FILL_FRAMES: &[&[u8]] = &[
    TAIL_WRAP_FILL_3,
    TAIL_WRAP_FILL_2,
    TAIL_WRAP_FILL_1,
    TAIL_WRAP_FILL_2,
];

/// Tail curled down around the front of the feet, made for
/// `BODY_SIDE_SITTING`. It crosses in front of the body, so poses using it
/// set `tail_last`. The tip lies flat and lazily flicks every few seconds.
pub static TAIL_WRAP: CharTail = CharTail {
    sprite: Sprite {
        width: 21,
        height: 9,
        frames: TAIL_WRAP_FRAMES,
        fill_frames: Some(TAIL_WRAP_FILL_FRAMES),
    },
    anchor_x: 17,
    anchor_y: 2,
    speed: 4.0,
    extra_frames: 16,
    drips: &[(19, 4), (17, 2)],
};

/// `TAIL_WRAP` for the curled-up sleep on `BODY_SIDE_LAYING`, whose tail
/// point sits lower than the sitting body's. Asleep, the tip flicks about
/// half as often.
pub static TAIL_WRAP_CURLED: CharTail = CharTail {
    sprite: Sprite {
        width: 21,
        height: 9,
        frames: TAIL_WRAP_FRAMES,
        fill_frames: Some(TAIL_WRAP_FILL_FRAMES),
    },
    anchor_x: 17,
    anchor_y: 5,
    speed: 2.0,
    extra_frames: 16,
    drips: &[(19, 4), (17, 2)],
};

pub static POSE_SITTING_SIDE_NEUTRAL: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_NEUTRAL),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_ANGRY: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_AIRPLANE,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANGRY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 2),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_ANGRY_STARE: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_AIRPLANE,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANGRY_STARE),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 2),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_HAPPY: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_HAPPY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_ALOOF: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_ALOOF),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_ALOOF_AHEAD: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_ALOOF_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_ALOOF_BACK: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_ALOOF_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_ANNOYED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_AIRPLANE,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANNOYED),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 2),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_ANNOYED_BACK: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_AIRPLANE,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANNOYED_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 2),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_SNIFFING: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_NEUTRAL),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_LOOKING_DOWN: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

// The side sits again with the tail wrapped around the feet (`TAIL_WRAP`).
// See `PoseId::tail_wrapped`.

pub static POSE_SITTING_SIDE_NEUTRAL_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_NEUTRAL),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_HAPPY_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_HAPPY),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_ALOOF_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_ALOOF),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_ALOOF_AHEAD_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_ALOOF_AHEAD),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_ALOOF_BACK_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_ALOOF_BACK),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_LOOKING_DOWN_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_DOWN),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_NEUTRAL: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_NEUTRAL2),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_SLEEPY: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_SLEEPY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_SHOCKED: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_SHOCKED,
    tail: &TAIL_SHOCKED,
    eyes: Some(&EYES_FRONT_SHOCKED),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_HAPPY: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_HAPPY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_ALOOF: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_ALOOF),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_ALOOF_AHEAD: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_ALOOF_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_ALOOF_BACK: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_ALOOF_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_CONTENT: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_NEUTRAL),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_CONTENT_AHEAD: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_NEUTRAL_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_CONTENT_BACK: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_NEUTRAL_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_NEUTRAL: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_NEUTRAL),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_ALOOF: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_ALOOF),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_ALOOF_AHEAD: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_ALOOF_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_ALOOF_BACK: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_ALOOF_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_HAPPY: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_HAPPY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_ANGRY: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_AIRPLANE,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANGRY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(0, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 2),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_ANGRY_STARE: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_AIRPLANE,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANGRY_STARE),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(0, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 2),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_ANNOYED: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_AIRPLANE,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANNOYED),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(0, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 2),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_ANNOYED_BACK: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_AIRPLANE,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANNOYED_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(0, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 2),
    play: Play::Loop,
};

pub static POSE_SITTING_LICKING_SIDE_LICKING_LEG: Pose = Pose {
    body: &BODY_SIDE_SITTING_LEGOUT,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_LICKING),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(3, 0),
    collar: NeckFit::Drawing(AccessoryView::Licking, 0, -1),
    cape: NeckFit::Drawing(AccessoryView::Licking, 0, -1),
    play: Play::Loop,
};

pub static POSE_SITTING_LICKING_SIDE_LICKING_PAW: Pose = Pose {
    body: &BODY_SIDE_BEGGING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_LICKING),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(4, 0),
    collar: NeckFit::Drawing(AccessoryView::Licking, -2, 0),
    cape: NeckFit::Drawing(AccessoryView::Licking, -2, 0),
    play: Play::Loop,
};

pub static POSE_BEGGING_SIDE_ARM_UP: Pose = Pose {
    body: &BODY_SIDE_BEGGING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_HAPPY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -2, 0),
    play: Play::Loop,
};

pub static POSE_BEGGING_SIDE_ARM_UP2: Pose = Pose {
    body: &BODY_SIDE_BEGGING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -2, 0),
    play: Play::Loop,
};

pub static POSE_BEGGING_SIDE_DEMANDING: Pose = Pose {
    body: &BODY_SIDE_BEGGING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANGRY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -2, 0),
    play: Play::Loop,
};

pub static POSE_BEGGING_SIDE_DEMANDING_STARE: Pose = Pose {
    body: &BODY_SIDE_BEGGING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANGRY_STARE),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -2, 0),
    play: Play::Loop,
};

pub static POSE_PAWING_SIDE_ANGRY: Pose = Pose {
    body: &BODY_SIDE_PAWING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANGRY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -2, 0),
    play: Play::Loop,
};

pub static POSE_PAWING_SIDE_ANGRY_STARE: Pose = Pose {
    body: &BODY_SIDE_PAWING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANGRY_STARE),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -2, 0),
    play: Play::Loop,
};

pub static POSE_PAWING_SIDE_NEUTRAL: Pose = Pose {
    body: &BODY_SIDE_PAWING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_NEUTRAL),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -2, 0),
    play: Play::Loop,
};

pub static POSE_PAWING_SIDE_NEUTRAL_AHEAD: Pose = Pose {
    body: &BODY_SIDE_PAWING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -2, 0),
    play: Play::Loop,
};

pub static POSE_PAWING_SIDE_NEUTRAL_BACK: Pose = Pose {
    body: &BODY_SIDE_PAWING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -2, 0),
    play: Play::Loop,
};

pub static POSE_PAWING_SIDE_HAPPY: Pose = Pose {
    body: &BODY_SIDE_PAWING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_HAPPY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -2, 0),
    play: Play::Loop,
};

pub static POSE_PAWING_SIDE_HAPPY2: Pose = Pose {
    body: &BODY_SIDE_PAWING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_HAPPY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -2, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_NEUTRAL: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_NEUTRAL),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_NEUTRAL2: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_NEUTRAL),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Shift(-2, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_ANNOYED: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_AIRPLANE,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANNOYED),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::LayingAngry, -2, 0),
    cape: NeckFit::Drawing(AccessoryView::LayingAngry, -2, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_ANNOYED_BACK: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_AIRPLANE,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANNOYED_BACK),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::LayingAngry, -2, 0),
    cape: NeckFit::Drawing(AccessoryView::LayingAngry, -2, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_HAPPY: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_HAPPY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_ALOOF: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_ALOOF),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_ALOOF_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_ALOOF_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_ALOOF_BACK: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_ALOOF_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_ANGRY: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_AIRPLANE,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANGRY),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::LayingAngry, -2, 0),
    cape: NeckFit::Drawing(AccessoryView::LayingAngry, -2, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_ANGRY_STARE: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_AIRPLANE,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANGRY_STARE),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::LayingAngry, -2, 0),
    cape: NeckFit::Drawing(AccessoryView::LayingAngry, -2, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_BORED: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP1,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_NEUTRAL),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_BORED_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP1,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_NEUTRAL_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_BORED_BACK: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP1,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_NEUTRAL_BACK),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_CONTENT: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP3,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_NEUTRAL),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_CONTENT_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP3,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_NEUTRAL_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_CONTENT_BACK: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP3,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_NEUTRAL_BACK),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_BLISS: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP1,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_HAPPY),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_SULKING: Pose = Pose {
    body: &BODY_SIDE_LAYING2,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_NEUTRAL),
    head_first: false,
    tail_last: false,
    head_offset: Some((-9, 8)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Drawing(AccessoryView::Sulking, 0, 0),
    cape: NeckFit::Drawing(AccessoryView::Lay, 5, -1),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_SULKING_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LAYING2,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: Some((-9, 8)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Drawing(AccessoryView::Sulking, 0, 0),
    cape: NeckFit::Drawing(AccessoryView::Lay, 5, -1),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_SULKING_BACK: Pose = Pose {
    body: &BODY_SIDE_LAYING2,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_BACK),
    head_first: false,
    tail_last: false,
    head_offset: Some((-9, 8)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Drawing(AccessoryView::Sulking, 0, 0),
    cape: NeckFit::Drawing(AccessoryView::Lay, 5, -1),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_SULKING2: Pose = Pose {
    body: &BODY_SIDE_LAYING2,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANGRY),
    head_first: false,
    tail_last: false,
    head_offset: Some((-10, 8)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Drawing(AccessoryView::Sulking, 0, 0),
    cape: NeckFit::Drawing(AccessoryView::Lay, 5, -1),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_SULKING2_STARE: Pose = Pose {
    body: &BODY_SIDE_LAYING2,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANGRY_STARE),
    head_first: false,
    tail_last: false,
    head_offset: Some((-10, 8)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Drawing(AccessoryView::Sulking, 0, 0),
    cape: NeckFit::Drawing(AccessoryView::Lay, 5, -1),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_SICK: Pose = Pose {
    body: &BODY_SIDE_FLOP,
    head: &HEAD_LAYING_SIDE_FLOP,
    tail: &TAIL_SICK,
    eyes: None,
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SLEEPING_SIDE_SPLOOT: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP1,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SHUT),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SLEEPING_SIDE_MODEST: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP2,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SHUT),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Shift(0, -3),
    play: Play::Loop,
};

pub static POSE_SLEEPING_SIDE_CROSSED: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP3,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SHUT),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

/// Curled up: head down on the paws, tail wrapped round the front.
pub static POSE_SLEEPING_SIDE_CURLED: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_CURLED,
    tail: &TAIL_WRAP_CURLED,
    eyes: Some(&EYES_SHUT),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_NEUTRAL: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_NEUTRAL),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_ANNOYED: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANNOYED),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_ANNOYED_BACK: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANNOYED_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_SNIFFING: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_HAPPY: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_HAPPY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_ALOOF: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_ALOOF),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_ALOOF_AHEAD: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_ALOOF_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_ALOOF_BACK: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_ALOOF_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_ANGRY: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANGRY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_ANGRY_STARE: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANGRY_STARE),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_NEUTRAL_LOOKING_DOWN: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_CRAZY: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_HUGE),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_NEUTRAL: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_SNIFFING: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_STRETCH: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_UP_NEUTRAL,
    eyes: Some(&EYES_SIDE_HAPPY),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_EATING: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_NOM,
    tail: &TAIL_UP_NEUTRAL,
    eyes: Some(&EYES_SIDE_HAPPY),
    head_first: true,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 6, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 6, -6),
    play: Play::Loop,
};

/// The eating lean with the self-groom tongue: lapping water or milk.
pub static POSE_LEANING_FORWARD_SIDE_LAPPING: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_UP_NEUTRAL,
    eyes: Some(&EYES_LICKING),
    head_first: true,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 6, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 6, -6),
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_POUNCE: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_UP_NEUTRAL,
    eyes: Some(&EYES_SIDE_ANGRY),
    head_first: true,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Shift(5, -2),
    collar: NeckFit::Drawing(AccessoryView::Lean, 4, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 4, -6),
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_POUNCE_STARE: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_UP_NEUTRAL,
    eyes: Some(&EYES_SIDE_ANGRY_STARE),
    head_first: true,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Shift(5, -2),
    collar: NeckFit::Drawing(AccessoryView::Lean, 4, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 4, -6),
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_CRAZY: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_UP_NEUTRAL,
    eyes: Some(&EYES_SIDE_HUGE),
    head_first: true,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Shift(5, -2),
    collar: NeckFit::Drawing(AccessoryView::Lean, 4, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 4, -6),
    play: Play::Loop,
};

pub static POSE_KNEADING_SIDE_NEUTRAL: Pose = Pose {
    body: &BODY_SIDE_KNEADING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_KNEADING_SIDE_HAPPY: Pose = Pose {
    body: &BODY_SIDE_KNEADING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_UP_NEUTRAL,
    eyes: Some(&EYES_SIDE_HAPPY),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_KNEADING_SIDE_ANGRY: Pose = Pose {
    body: &BODY_SIDE_KNEADING,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_ANGRY),
    head_first: true,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::Lean, 4, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 4, -6),
    play: Play::Loop,
};

pub static POSE_KNEADING_SIDE_ANGRY_STARE: Pose = Pose {
    body: &BODY_SIDE_KNEADING,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_ANGRY_STARE),
    head_first: true,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::Lean, 4, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 4, -6),
    play: Play::Loop,
};

pub static POSE_WALKING_SIDE_NEUTRAL: Pose = Pose {
    body: &BODY_SIDE_WALKING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_NEUTRAL),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::Walking, 0, 0),
    cape: NeckFit::Drawing(AccessoryView::Walking, 0, 0),
    play: Play::Loop,
};

pub static POSE_WALKING_SIDE_NEUTRAL_AHEAD: Pose = Pose {
    body: &BODY_SIDE_WALKING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::Walking, 0, 0),
    cape: NeckFit::Drawing(AccessoryView::Walking, 0, 0),
    play: Play::Loop,
};

pub static POSE_WALKING_SIDE_NEUTRAL_BACK: Pose = Pose {
    body: &BODY_SIDE_WALKING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::Walking, 0, 0),
    cape: NeckFit::Drawing(AccessoryView::Walking, 0, 0),
    play: Play::Loop,
};

pub static POSE_WALKING_SIDE_DETERMINED: Pose = Pose {
    body: &BODY_SIDE_WALKING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANNOYED),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(3, 0),
    collar: NeckFit::Drawing(AccessoryView::Walking, 0, 0),
    cape: NeckFit::Drawing(AccessoryView::Walking, 0, 0),
    play: Play::Loop,
};

pub static POSE_WALKING_SIDE_DETERMINED_BACK: Pose = Pose {
    body: &BODY_SIDE_WALKING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANNOYED_BACK),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(3, 0),
    collar: NeckFit::Drawing(AccessoryView::Walking, 0, 0),
    cape: NeckFit::Drawing(AccessoryView::Walking, 0, 0),
    play: Play::Loop,
};

pub static POSE_RUNNING_SIDE_NEUTRAL: Pose = Pose {
    body: &BODY_SIDE_RUNNING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANNOYED),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::Walking, -1, 0),
    cape: NeckFit::Drawing(AccessoryView::Walking, -1, 0),
    play: Play::Loop,
};

pub static POSE_RUNNING_SIDE_NEUTRAL_BACK: Pose = Pose {
    body: &BODY_SIDE_RUNNING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANNOYED_BACK),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::Walking, -1, 0),
    cape: NeckFit::Drawing(AccessoryView::Walking, -1, 0),
    play: Play::Loop,
};

pub static POSE_RUNNING_SIDE_ANGRY: Pose = Pose {
    body: &BODY_SIDE_RUNNING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANGRY),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::Walking, -1, 0),
    cape: NeckFit::Drawing(AccessoryView::Walking, -1, 0),
    play: Play::Loop,
};

pub static POSE_RUNNING_SIDE_ANGRY_STARE: Pose = Pose {
    body: &BODY_SIDE_RUNNING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANGRY_STARE),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::Walking, -1, 0),
    cape: NeckFit::Drawing(AccessoryView::Walking, -1, 0),
    play: Play::Loop,
};

pub static POSE_RUNNING_SIDE_CRAZY: Pose = Pose {
    body: &BODY_SIDE_RUNNING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_HUGE),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::Walking, -1, 0),
    cape: NeckFit::Drawing(AccessoryView::Walking, -1, 0),
    play: Play::Loop,
};

pub static POSE_YELLING_FORWARD_LIFT_AND_YELL: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_SQUAT,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_FRONT_YELL),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_PLAYFUL_FORWARD_WOWED: Pose = Pose {
    body: &BODY_FRONT_SQUAT,
    head: &HEAD_FRONT_SQUAT,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_FRONT_LOOKAROUND),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Drawing(AccessoryView::Wowed, 0, 0),
    cape: NeckFit::Drawing(AccessoryView::Wowed, 0, 0),
    play: Play::Loop,
};

pub static POSE_COSTUME_SITTING_SIDE_WITCH: Pose = Pose {
    body: &BODY_SIDE_WITCH,
    head: &HEAD_SIDE_WITCH,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_NEUTRAL),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Hidden,
    play: Play::Loop,
};

pub static POSE_COSTUME_SITTING_SIDE_WITCH_AHEAD: Pose = Pose {
    body: &BODY_SIDE_WITCH,
    head: &HEAD_SIDE_WITCH,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Hidden,
    play: Play::Loop,
};

pub static POSE_COSTUME_SITTING_SIDE_WITCH_BACK: Pose = Pose {
    body: &BODY_SIDE_WITCH,
    head: &HEAD_SIDE_WITCH,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Hidden,
    play: Play::Loop,
};

pub static POSE_COSTUME_SITTING_SIDE_WITCH_ANNOYED: Pose = Pose {
    body: &BODY_SIDE_WITCH,
    head: &HEAD_SIDE_WITCH,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANNOYED),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Hidden,
    play: Play::Loop,
};

pub static POSE_COSTUME_SITTING_SIDE_WITCH_ANNOYED_BACK: Pose = Pose {
    body: &BODY_SIDE_WITCH,
    head: &HEAD_SIDE_WITCH,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_ANNOYED_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Hidden,
    play: Play::Loop,
};

pub static POSE_COSTUME_SITTING_SIDE_WITCH_HAPPY: Pose = Pose {
    body: &BODY_SIDE_WITCH,
    head: &HEAD_SIDE_WITCH,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_HAPPY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Hidden,
    play: Play::Loop,
};

pub static POSE_SITTING_BACK_BACK_NEUTRAL: Pose = Pose {
    body: &BODY_BACK_SITTING,
    head: &HEAD_BACK_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: None,
    head_first: true,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_BACK_SIDE_NEUTRAL: Pose = Pose {
    body: &BODY_BACKSIDE_SITTING,
    head: &HEAD_BACKSIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: None,
    head_first: true,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

/// The arch's rise: on each ripple the hackles come up again (body frame
/// 3 on) and the puff runs down the tail again (tail frame 2 on).
const ARCH_RISE: Play = Play::Rise { body_from: 2, tail_from: 1 };

pub static POSE_ARCH_SIDE_SURPRISED: Pose = Pose {
    body: &BODY_SIDE_ARCH,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_ARCH,
    eyes: Some(&EYES_SIDE_HUGE),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    // A cape drapes over the arched shoulders like an upright back.
    cape: NeckFit::Drawing(AccessoryView::Sitting, 0, 0),
    play: ARCH_RISE,
};

pub static POSE_ARCH_SIDE_ANNOYED: Pose = Pose {
    body: &BODY_SIDE_ARCH,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_ARCH,
    eyes: Some(&EYES_SIDE_ANNOYED),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    // A cape drapes over the arched shoulders like an upright back.
    cape: NeckFit::Drawing(AccessoryView::Sitting, 0, 0),
    play: ARCH_RISE,
};

pub static POSE_ARCH_SIDE_ANNOYED_BACK: Pose = Pose {
    body: &BODY_SIDE_ARCH,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_ARCH,
    eyes: Some(&EYES_SIDE_ANNOYED_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    // A cape drapes over the arched shoulders like an upright back.
    cape: NeckFit::Drawing(AccessoryView::Sitting, 0, 0),
    play: ARCH_RISE,
};

pub static POSE_ARCH_SIDE_ANGRY: Pose = Pose {
    body: &BODY_SIDE_ARCH,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_ARCH,
    eyes: Some(&EYES_SIDE_ANGRY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    // A cape drapes over the arched shoulders like an upright back.
    cape: NeckFit::Drawing(AccessoryView::Sitting, 0, 0),
    play: ARCH_RISE,
};

pub static POSE_ARCH_SIDE_ANGRY_STARE: Pose = Pose {
    body: &BODY_SIDE_ARCH,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_ARCH,
    eyes: Some(&EYES_SIDE_ANGRY_STARE),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    // A cape drapes over the arched shoulders like an upright back.
    cape: NeckFit::Drawing(AccessoryView::Sitting, 0, 0),
    play: ARCH_RISE,
};

pub static POSE_ARCH_SIDE_SETTLING: Pose = Pose {
    body: &BODY_SIDE_ARCH,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_ARCH,
    eyes: Some(&EYES_SIDE_ANNOYED),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    // A cape drapes over the arched shoulders like an upright back.
    cape: NeckFit::Drawing(AccessoryView::Sitting, 0, 0),
    play: Play::Fall,
};

pub static POSE_ARCH_SIDE_SETTLING_BACK: Pose = Pose {
    body: &BODY_SIDE_ARCH,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_ARCH,
    eyes: Some(&EYES_SIDE_ANNOYED_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    // A cape drapes over the arched shoulders like an upright back.
    cape: NeckFit::Drawing(AccessoryView::Sitting, 0, 0),
    play: Play::Fall,
};

// --- Yawning, chattering and meowing -----------------------------------------
// A yawn steps drowsy -> yawn_open -> yawn_wide -> yawn_open -> drowsy
// (`behaviors::yawning`); side chattering and meowing step between a shut
// mouth and yawn_open. Steps share the body and tail, so they keep moving
// throughout (`PoseAnim::switch`). The neck and collar fits are those of
// the poses whose faces they borrow: looking down for drowsy, the angry
// poses' for the rest. The open-mouthed sitting heads sit forward of the
// angry one, so their cape is moved back to where the angry sit's hangs.

/// Eyes lowered, drowsy, before the jaw opens and after it shuts: the
/// looking-down sit's face.
pub static POSE_SITTING_SIDE_DROWSY: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_YAWN_OPEN: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_YAWN1_SITTING,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_YAWN_1),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    // The head sits 5 px forward of the angry sit's; the cape doesn't.
    cape: NeckFit::Drawing(AccessoryView::Sitting, 2, 2),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_YAWN_WIDE: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_YAWN2_SITTING,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_YAWN_2),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    // The head sits 5 px forward of the angry sit's; the cape doesn't.
    cape: NeckFit::Drawing(AccessoryView::Sitting, 2, 2),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_DROWSY_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_DOWN),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_YAWN_OPEN_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_YAWN1_SITTING,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_YAWN_1),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    // The head sits 5 px forward of the angry sit's; the cape doesn't.
    cape: NeckFit::Drawing(AccessoryView::Sitting, 2, 2),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_YAWN_WIDE_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_YAWN2_SITTING,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_YAWN_2),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    // The head sits 5 px forward of the angry sit's; the cape doesn't.
    cape: NeckFit::Drawing(AccessoryView::Sitting, 2, 2),
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_DROWSY: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_YAWN_OPEN: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_YAWN1,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_YAWN_1),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_YAWN_WIDE: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_YAWN2,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_YAWN_2),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

/// Chattering at a bird, wide-eyed, the jaw clicking: this shut, then
/// `POSE_SITTING_SIDE_CHATTER_OPEN` (`behaviors::chattering`).
pub static POSE_SITTING_SIDE_CHATTER: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_AIRPLANE_OPEN_EYES,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_HUGE),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 2),
    play: Play::Loop,
};

/// The chatter's jaw open, eyes squeezed as at the start of a yawn.
pub static POSE_SITTING_SIDE_CHATTER_OPEN: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_YAWN1_SITTING,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_YAWN_1),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, 2, 2),
    play: Play::Loop,
};

/// A side meow, mouth shut between calls. Each call opens it into
/// `POSE_SITTING_SIDE_MEOW_OPEN` (`behaviors::vocalizing`).
pub static POSE_SITTING_SIDE_MEOW: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_AIRPLANE_OPEN_EYES,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_NEUTRAL),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 2),
    play: Play::Loop,
};

/// A side meow's call: the mouth open, eyes squeezed.
pub static POSE_SITTING_SIDE_MEOW_OPEN: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_YAWN1_SITTING,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_YAWN_1),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, 2, 2),
    play: Play::Loop,
};

// The neutral poses again with the rounder eyes (`PoseId::other_eyes`), and
// irked: ears up, staring, the tail flicking.
pub static POSE_SITTING_SIDE_NEUTRAL2: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_NEUTRAL2),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_NEUTRAL2_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_NEUTRAL2),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_NEUTRAL2: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_NEUTRAL2),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_NEUTRAL2: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_NEUTRAL2),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_NEUTRAL3: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_NEUTRAL2),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_IRKED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_IRKED),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_IRKED_AHEAD: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_IRKED_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_IRKED_BACK: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_IRKED_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_IRKED: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_IRKED),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_IRKED_AHEAD: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_IRKED_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_IRKED_BACK: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_IRKED_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_IRKED: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_IRKED),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_IRKED_AHEAD: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_IRKED_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_IRKED_BACK: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_IRKED_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_IRKED: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_IRKED),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_IRKED_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_IRKED_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_IRKED_BACK: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_IRKED_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

// Looking at the player, up, and up ahead (`PoseId::looking`).
pub static POSE_SITTING_SIDE_STARE: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_STARE),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_UP: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_UP),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_UP_AHEAD: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_UP_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_STARE_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_STARE),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_UP_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_UP),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_UP_AHEAD_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_UP_AHEAD),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_STARE: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_STARE),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_UP: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_UP),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_UP_AHEAD: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_UP_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_STARE: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_STARE),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_UP: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_UP),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_UP_AHEAD: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_UP_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_STARE: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_STARE),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_UP: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_UP),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_UP_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_UP_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_BEGGING_SIDE_STARE: Pose = Pose {
    body: &BODY_SIDE_BEGGING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_STARE),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -2, 0),
    play: Play::Loop,
};

pub static POSE_BEGGING_SIDE_UP: Pose = Pose {
    body: &BODY_SIDE_BEGGING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_UP),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -2, 0),
    play: Play::Loop,
};

pub static POSE_BEGGING_SIDE_UP_AHEAD: Pose = Pose {
    body: &BODY_SIDE_BEGGING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_UP_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -2, 0),
    play: Play::Loop,
};

// Looking a little way down, ahead and back (`PoseId::looking`), and the
// looking-down poses with their other eyes (`PoseId::other_down`).
pub static POSE_SITTING_SIDE_DOWN: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_SLIGHT_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_DOWN_AHEAD: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_DOWN_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_DOWN_BACK: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_DOWN_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_DOWN_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_SLIGHT_DOWN),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_DOWN_AHEAD_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_DOWN_AHEAD),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_DOWN_BACK_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_DOWN_BACK),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_DOWN: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_SLIGHT_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_DOWN_AHEAD: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_DOWN_BACK: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_DOWN: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_SLIGHT_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_DOWN_AHEAD: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_DOWN_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_DOWN_BACK: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_DOWN_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_DOWN: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_SLIGHT_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_DOWN_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_DOWN_BACK: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_DOWN: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_SLIGHT_DOWN),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_DOWN_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN_AHEAD),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_DOWN_BACK: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN_BACK),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_SNIFFING_DOWN: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_SLIGHT_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_SNIFFING_DOWN_AHEAD: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_DOWN_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_SNIFFING_DOWN_BACK: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_DOWN_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_SNIFFING_DOWN: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_SLIGHT_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_SNIFFING_DOWN_AHEAD: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_DOWN_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_SNIFFING_DOWN_BACK: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_DOWN_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_SNIFFING_DOWN: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_SLIGHT_DOWN),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_SNIFFING_DOWN_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN_AHEAD),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_SNIFFING_DOWN_BACK: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN_BACK),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_LOOKING_DOWN2: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN2),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_LOOKING_DOWN2_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_DOWN2),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_NEUTRAL_LOOKING_DOWN2: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_DOWN2),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_NEUTRAL2: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN2),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_SNIFFING2: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_DOWN2),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_SNIFFING2: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN2),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_CRYING: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_CRY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_CRYING_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_CRY),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_CRYING_EARS_BACK: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_AIRPLANE,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_CRY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 2),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_CRYING: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_CRY),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_CRYING_HEAD_DOWN: Pose = Pose {
    body: &BODY_SIDE_LAYING2,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_CRY),
    head_first: false,
    tail_last: false,
    head_offset: Some((-9, 8)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Drawing(AccessoryView::Sulking, 0, 0),
    cape: NeckFit::Drawing(AccessoryView::Lay, 5, -1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_SOBBING: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_SOB),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_SOBBING_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_SOB),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_SOBBING_EARS_BACK: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_AIRPLANE,
    tail: &TAIL_ANNOYED,
    eyes: Some(&EYES_SIDE_SOB),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 2),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_SOBBING: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_SOB),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_SOBBING_HEAD_DOWN: Pose = Pose {
    body: &BODY_SIDE_LAYING2,
    head: &HEAD_SIDE_AIRPLANE2,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_SOB),
    head_first: false,
    tail_last: false,
    head_offset: Some((-9, 8)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Drawing(AccessoryView::Sulking, 0, 0),
    cape: NeckFit::Drawing(AccessoryView::Lay, 5, -1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_NEUTRAL_AHEAD: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_NEUTRAL_BACK: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_NEUTRAL_AHEAD_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_AHEAD),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_NEUTRAL_BACK_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_BACK),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_NEUTRAL_AHEAD: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_NEUTRAL_BACK: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_NEUTRAL_AHEAD: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_NEUTRAL_BACK: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_NEUTRAL_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_NEUTRAL_BACK: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_NEUTRAL2_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Shift(-2, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_NEUTRAL2_BACK: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-2, 0),
    cape: NeckFit::Shift(-2, 0),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_LOOKING_DOWN_AHEAD: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_LOW_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_LOOKING_DOWN_BACK: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_LOW_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_LOOKING_DOWN_AHEAD_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_LOW_AHEAD),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_LOOKING_DOWN_BACK_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_LOW_BACK),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_NEUTRAL_LOOKING_DOWN_AHEAD: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_LOW_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_NEUTRAL_LOOKING_DOWN_BACK: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_LOW_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_NEUTRAL_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_LOW_AHEAD),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_NEUTRAL_BACK: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_LOW_BACK),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_SNIFFING_AHEAD: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_LOW_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_STANDING_SIDE_SNIFFING_BACK: Pose = Pose {
    body: &BODY_SIDE_STANDING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_LOW_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_SNIFFING_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_LOW_AHEAD),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_LEANING_FORWARD_SIDE_SNIFFING_BACK: Pose = Pose {
    body: &BODY_SIDE_LEANING,
    head: &HEAD_SIDE_SNIFF,
    tail: &TAIL_UP_NEUTRAL2,
    eyes: Some(&EYES_SIDE_LOW_BACK),
    head_first: true,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(6, 0),
    collar: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    cape: NeckFit::Drawing(AccessoryView::Lean, 7, -6),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_LOW: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_LOW_AHEAD: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_LOW_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_LOW_BACK: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_SIDE_LOW_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_LOW_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_DOWN),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_LOW_AHEAD_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_LOW_AHEAD),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SIDE_LOW_BACK_WRAPPED: Pose = Pose {
    body: &BODY_SIDE_SITTING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_WRAP,
    eyes: Some(&EYES_SIDE_LOW_BACK),
    head_first: false,
    tail_last: true,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_LOW: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_LOW_AHEAD: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_LOW_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_SITTING_SILLY_SIDE_LOW_BACK: Pose = Pose {
    body: &BODY_SIDE_SITTING2,
    head: &HEAD_SIDE_NEUTRAL2,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_LOW_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Shift(1, 1),
    collar: NeckFit::Shift(-3, 1),
    cape: NeckFit::Drawing(AccessoryView::Sitting, -3, 1),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_LOW: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_LOW_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_LOW_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_LOW_BACK: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_NEUTRAL,
    tail: &TAIL_NEUTRAL2,
    eyes: Some(&EYES_SIDE_LOW_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Shift(-1, 0),
    cape: NeckFit::Shift(-1, 0),
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_OUT: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_OUT),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_OUT_AHEAD: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_OUT_BACK: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP1,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_OUT),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP1,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT_BACK: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP1,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_BACK),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT2: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP3,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_OUT),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT2_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP3,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT2_BACK: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP3,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_BACK),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_OUT_UP: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_UP),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_OUT_UP_AHEAD: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_UP_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_OUT_UP_BACK: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_UP_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_OUT_DOWN: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_OUT_DOWN_AHEAD: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_DOWN_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_OUT_DOWN_BACK: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_DOWN_BACK),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT_UP: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP1,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_UP),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT_UP_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP1,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_UP_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT_UP_BACK: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP1,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_UP_BACK),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT_DOWN: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP1,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT_DOWN_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP1,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_DOWN_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT_DOWN_BACK: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP1,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_DOWN_BACK),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT2_UP: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP3,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_UP),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT2_UP_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP3,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_UP_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT2_UP_BACK: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP3,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_UP_BACK),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT2_DOWN: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP3,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_DOWN),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT2_DOWN_AHEAD: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP3,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_DOWN_AHEAD),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT2_DOWN_BACK: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP3,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_DOWN_BACK),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_SITTING_FORWARD_OUT_STARE: Pose = Pose {
    body: &BODY_FRONT_SITTING,
    head: &HEAD_FRONT_NEUTRAL,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_STARE),
    head_first: false,
    tail_last: false,
    head_offset: None,
    neck: NeckFit::Head,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT_STARE: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP1,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_STARE),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

pub static POSE_LAYING_SIDE_OUT2_STARE: Pose = Pose {
    body: &BODY_SIDE_LAYING,
    head: &HEAD_SIDE_SLEEP3,
    tail: &TAIL_NEUTRAL,
    eyes: Some(&EYES_FRONT_STARE),
    head_first: false,
    tail_last: false,
    head_offset: Some((1, 0)),
    neck: NeckFit::Hidden,
    collar: NeckFit::Head,
    cape: NeckFit::Head,
    play: Play::Loop,
};

/// Where a pose's eyes can be turned (`PoseId::looking`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    /// Straight at the player.
    Player,
    /// Overhead, or a little behind.
    Up,
    /// Up and in front.
    UpAhead,
    /// Up and back: only facing out, the rest look `Up`.
    UpBack,
    /// A little way down.
    Down,
    /// Down and in front.
    DownAhead,
    /// Down and back, toward its own feet.
    DownBack,
    /// Level, out in front.
    Ahead,
    /// Level, back behind it.
    Back,
    /// The older, lower looking-down eyes: the same three ways as `Down`.
    /// Poses without them look `Down` instead.
    Low,
    LowAhead,
    LowBack,
}

/// The kinds of eyes looks are drawn with. Eyes flit about within a kind;
/// changing kind is a bigger change of face, so it shouldn't be brief.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LookKind {
    /// Neutral, level eyes: also a pose's own.
    Level,
    Stare,
    Up,
    Down,
    Low,
}

impl LookKind {
    /// The kind of `look`, `None` being the pose's own eyes.
    pub fn of(look: Option<Look>) -> Self {
        match look {
            None | Some(Look::Ahead | Look::Back) => LookKind::Level,
            Some(Look::Player) => LookKind::Stare,
            Some(Look::Up | Look::UpAhead | Look::UpBack) => LookKind::Up,
            Some(Look::Down | Look::DownAhead | Look::DownBack) => LookKind::Down,
            Some(Look::Low | Look::LowAhead | Look::LowBack) => LookKind::Low,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PoseId {
    SittingSideNeutral,
    SittingSideAngry,
    SittingSideAngryStare,
    SittingSideHappy,
    SittingSideAloof,
    SittingSideAloofAhead,
    SittingSideAloofBack,
    SittingSideAnnoyed,
    SittingSideAnnoyedBack,
    SittingSideSniffing,
    SittingSideLookingDown,
    SittingForwardNeutral,
    SittingForwardSleepy,
    SittingForwardShocked,
    SittingForwardHappy,
    SittingForwardAloof,
    SittingForwardAloofAhead,
    SittingForwardAloofBack,
    SittingForwardContent,
    SittingForwardContentAhead,
    SittingForwardContentBack,
    SittingSillySideNeutral,
    SittingSillySideAloof,
    SittingSillySideAloofAhead,
    SittingSillySideAloofBack,
    SittingSillySideHappy,
    SittingSillySideAngry,
    SittingSillySideAngryStare,
    SittingSillySideAnnoyed,
    SittingSillySideAnnoyedBack,
    SittingLickingSideLickingLeg,
    SittingLickingSideLickingPaw,
    BeggingSideArmUp,
    BeggingSideArmUp2,
    BeggingSideDemanding,
    BeggingSideDemandingStare,
    PawingSideAngry,
    PawingSideAngryStare,
    PawingSideNeutral,
    PawingSideNeutralAhead,
    PawingSideNeutralBack,
    PawingSideHappy,
    PawingSideHappy2,
    LayingSideNeutral,
    LayingSideNeutral2,
    LayingSideAnnoyed,
    LayingSideAnnoyedBack,
    LayingSideHappy,
    LayingSideAloof,
    LayingSideAloofAhead,
    LayingSideAloofBack,
    LayingSideAngry,
    LayingSideAngryStare,
    LayingSideBored,
    LayingSideBoredAhead,
    LayingSideBoredBack,
    LayingSideContent,
    LayingSideContentAhead,
    LayingSideContentBack,
    LayingSideBliss,
    LayingSideSulking,
    LayingSideSulkingAhead,
    LayingSideSulkingBack,
    LayingSideSulking2,
    LayingSideSulking2Stare,
    LayingSideSick,
    SleepingSideSploot,
    SleepingSideModest,
    SleepingSideCrossed,
    StandingSideNeutral,
    StandingSideAnnoyed,
    StandingSideAnnoyedBack,
    StandingSideSniffing,
    StandingSideHappy,
    StandingSideAloof,
    StandingSideAloofAhead,
    StandingSideAloofBack,
    StandingSideAngry,
    StandingSideAngryStare,
    StandingSideNeutralLookingDown,
    StandingSideCrazy,
    LeaningForwardSideNeutral,
    LeaningForwardSideSniffing,
    LeaningForwardSideStretch,
    LeaningForwardSideEating,
    LeaningForwardSideLapping,
    LeaningForwardSidePounce,
    LeaningForwardSidePounceStare,
    LeaningForwardSideCrazy,
    KneadingSideNeutral,
    KneadingSideHappy,
    KneadingSideAngry,
    KneadingSideAngryStare,
    WalkingSideNeutral,
    WalkingSideNeutralAhead,
    WalkingSideNeutralBack,
    WalkingSideDetermined,
    WalkingSideDeterminedBack,
    RunningSideNeutral,
    RunningSideNeutralBack,
    RunningSideAngry,
    RunningSideAngryStare,
    RunningSideCrazy,
    YellingForwardLiftAndYell,
    PlayfulForwardWowed,
    CostumeSittingSideWitch,
    CostumeSittingSideWitchAhead,
    CostumeSittingSideWitchBack,
    CostumeSittingSideWitchAnnoyed,
    CostumeSittingSideWitchAnnoyedBack,
    CostumeSittingSideWitchHappy,
    SittingBackBackNeutral,
    SittingBackSideNeutral,
    ArchSideSurprised,
    ArchSideAnnoyed,
    ArchSideAnnoyedBack,
    ArchSideAngry,
    ArchSideAngryStare,
    ArchSideSettling,
    ArchSideSettlingBack,
    SittingSideNeutralWrapped,
    SittingSideHappyWrapped,
    SittingSideAloofWrapped,
    SittingSideAloofAheadWrapped,
    SittingSideAloofBackWrapped,
    SittingSideLookingDownWrapped,
    SittingSideDrowsy,
    SittingSideYawnOpen,
    SittingSideYawnWide,
    SittingSideDrowsyWrapped,
    SittingSideYawnOpenWrapped,
    SittingSideYawnWideWrapped,
    StandingSideDrowsy,
    StandingSideYawnOpen,
    StandingSideYawnWide,
    SittingSideChatter,
    SittingSideMeow,
    SittingSideChatterOpen,
    SittingSideMeowOpen,
    SleepingSideCurled,
    SittingSideNeutral2,
    SittingSideNeutral2Wrapped,
    SittingSillySideNeutral2,
    StandingSideNeutral2,
    LayingSideNeutral3,
    SittingSideIrked,
    SittingSideIrkedAhead,
    SittingSideIrkedBack,
    SittingSillySideIrked,
    SittingSillySideIrkedAhead,
    SittingSillySideIrkedBack,
    StandingSideIrked,
    StandingSideIrkedAhead,
    StandingSideIrkedBack,
    LayingSideIrked,
    LayingSideIrkedAhead,
    LayingSideIrkedBack,
    SittingSideStare,
    SittingSideUp,
    SittingSideUpAhead,
    SittingSideStareWrapped,
    SittingSideUpWrapped,
    SittingSideUpAheadWrapped,
    SittingSillySideStare,
    SittingSillySideUp,
    SittingSillySideUpAhead,
    StandingSideStare,
    StandingSideUp,
    StandingSideUpAhead,
    LayingSideStare,
    LayingSideUp,
    LayingSideUpAhead,
    BeggingSideStare,
    BeggingSideUp,
    BeggingSideUpAhead,
    SittingSideDown,
    SittingSideDownAhead,
    SittingSideDownBack,
    SittingSideDownWrapped,
    SittingSideDownAheadWrapped,
    SittingSideDownBackWrapped,
    SittingSillySideDown,
    SittingSillySideDownAhead,
    SittingSillySideDownBack,
    StandingSideDown,
    StandingSideDownAhead,
    StandingSideDownBack,
    LayingSideDown,
    LayingSideDownAhead,
    LayingSideDownBack,
    LeaningForwardSideDown,
    LeaningForwardSideDownAhead,
    LeaningForwardSideDownBack,
    SittingSideSniffingDown,
    SittingSideSniffingDownAhead,
    SittingSideSniffingDownBack,
    StandingSideSniffingDown,
    StandingSideSniffingDownAhead,
    StandingSideSniffingDownBack,
    LeaningForwardSideSniffingDown,
    LeaningForwardSideSniffingDownAhead,
    LeaningForwardSideSniffingDownBack,
    SittingSideLookingDown2,
    SittingSideLookingDown2Wrapped,
    StandingSideNeutralLookingDown2,
    LeaningForwardSideNeutral2,
    StandingSideSniffing2,
    LeaningForwardSideSniffing2,
    SittingSideCrying,
    SittingSideCryingWrapped,
    SittingSideCryingEarsBack,
    LayingSideCrying,
    LayingSideCryingHeadDown,
    SittingSideSobbing,
    SittingSideSobbingWrapped,
    SittingSideSobbingEarsBack,
    LayingSideSobbing,
    LayingSideSobbingHeadDown,
    SittingSideNeutralAhead,
    SittingSideNeutralBack,
    SittingSideNeutralAheadWrapped,
    SittingSideNeutralBackWrapped,
    SittingSillySideNeutralAhead,
    SittingSillySideNeutralBack,
    StandingSideNeutralAhead,
    StandingSideNeutralBack,
    LayingSideNeutralAhead,
    LayingSideNeutralBack,
    LayingSideNeutral2Ahead,
    LayingSideNeutral2Back,
    SittingSideLookingDownAhead,
    SittingSideLookingDownBack,
    SittingSideLookingDownAheadWrapped,
    SittingSideLookingDownBackWrapped,
    StandingSideNeutralLookingDownAhead,
    StandingSideNeutralLookingDownBack,
    LeaningForwardSideNeutralAhead,
    LeaningForwardSideNeutralBack,
    StandingSideSniffingAhead,
    StandingSideSniffingBack,
    LeaningForwardSideSniffingAhead,
    LeaningForwardSideSniffingBack,
    SittingSideLow,
    SittingSideLowAhead,
    SittingSideLowBack,
    SittingSideLowWrapped,
    SittingSideLowAheadWrapped,
    SittingSideLowBackWrapped,
    SittingSillySideLow,
    SittingSillySideLowAhead,
    SittingSillySideLowBack,
    LayingSideLow,
    LayingSideLowAhead,
    LayingSideLowBack,
    SittingForwardOut,
    SittingForwardOutAhead,
    SittingForwardOutBack,
    LayingSideOut,
    LayingSideOutAhead,
    LayingSideOutBack,
    LayingSideOut2,
    LayingSideOut2Ahead,
    LayingSideOut2Back,
    SittingForwardOutUp,
    SittingForwardOutUpAhead,
    SittingForwardOutUpBack,
    SittingForwardOutDown,
    SittingForwardOutDownAhead,
    SittingForwardOutDownBack,
    LayingSideOutUp,
    LayingSideOutUpAhead,
    LayingSideOutUpBack,
    LayingSideOutDown,
    LayingSideOutDownAhead,
    LayingSideOutDownBack,
    LayingSideOut2Up,
    LayingSideOut2UpAhead,
    LayingSideOut2UpBack,
    LayingSideOut2Down,
    LayingSideOut2DownAhead,
    LayingSideOut2DownBack,
    SittingForwardOutStare,
    LayingSideOutStare,
    LayingSideOut2Stare,
}

impl PoseId {
    pub fn data(self) -> &'static Pose {
        match self {
            PoseId::SittingSideNeutral => &POSE_SITTING_SIDE_NEUTRAL,
            PoseId::SittingSideAngry => &POSE_SITTING_SIDE_ANGRY,
            PoseId::SittingSideAngryStare => &POSE_SITTING_SIDE_ANGRY_STARE,
            PoseId::SittingSideHappy => &POSE_SITTING_SIDE_HAPPY,
            PoseId::SittingSideAloof => &POSE_SITTING_SIDE_ALOOF,
            PoseId::SittingSideAloofAhead => &POSE_SITTING_SIDE_ALOOF_AHEAD,
            PoseId::SittingSideAloofBack => &POSE_SITTING_SIDE_ALOOF_BACK,
            PoseId::SittingSideAnnoyed => &POSE_SITTING_SIDE_ANNOYED,
            PoseId::SittingSideAnnoyedBack => &POSE_SITTING_SIDE_ANNOYED_BACK,
            PoseId::SittingSideSniffing => &POSE_SITTING_SIDE_SNIFFING,
            PoseId::SittingSideLookingDown => &POSE_SITTING_SIDE_LOOKING_DOWN,
            PoseId::SittingForwardNeutral => &POSE_SITTING_FORWARD_NEUTRAL,
            PoseId::SittingForwardSleepy => &POSE_SITTING_FORWARD_SLEEPY,
            PoseId::SittingForwardShocked => &POSE_SITTING_FORWARD_SHOCKED,
            PoseId::SittingForwardHappy => &POSE_SITTING_FORWARD_HAPPY,
            PoseId::SittingForwardAloof => &POSE_SITTING_FORWARD_ALOOF,
            PoseId::SittingForwardAloofAhead => &POSE_SITTING_FORWARD_ALOOF_AHEAD,
            PoseId::SittingForwardAloofBack => &POSE_SITTING_FORWARD_ALOOF_BACK,
            PoseId::SittingForwardContent => &POSE_SITTING_FORWARD_CONTENT,
            PoseId::SittingForwardContentAhead => &POSE_SITTING_FORWARD_CONTENT_AHEAD,
            PoseId::SittingForwardContentBack => &POSE_SITTING_FORWARD_CONTENT_BACK,
            PoseId::SittingSillySideNeutral => &POSE_SITTING_SILLY_SIDE_NEUTRAL,
            PoseId::SittingSillySideAloof => &POSE_SITTING_SILLY_SIDE_ALOOF,
            PoseId::SittingSillySideAloofAhead => &POSE_SITTING_SILLY_SIDE_ALOOF_AHEAD,
            PoseId::SittingSillySideAloofBack => &POSE_SITTING_SILLY_SIDE_ALOOF_BACK,
            PoseId::SittingSillySideHappy => &POSE_SITTING_SILLY_SIDE_HAPPY,
            PoseId::SittingSillySideAngry => &POSE_SITTING_SILLY_SIDE_ANGRY,
            PoseId::SittingSillySideAngryStare => &POSE_SITTING_SILLY_SIDE_ANGRY_STARE,
            PoseId::SittingSillySideAnnoyed => &POSE_SITTING_SILLY_SIDE_ANNOYED,
            PoseId::SittingSillySideAnnoyedBack => &POSE_SITTING_SILLY_SIDE_ANNOYED_BACK,
            PoseId::SittingLickingSideLickingLeg => &POSE_SITTING_LICKING_SIDE_LICKING_LEG,
            PoseId::SittingLickingSideLickingPaw => &POSE_SITTING_LICKING_SIDE_LICKING_PAW,
            PoseId::BeggingSideArmUp => &POSE_BEGGING_SIDE_ARM_UP,
            PoseId::BeggingSideArmUp2 => &POSE_BEGGING_SIDE_ARM_UP2,
            PoseId::BeggingSideDemanding => &POSE_BEGGING_SIDE_DEMANDING,
            PoseId::BeggingSideDemandingStare => &POSE_BEGGING_SIDE_DEMANDING_STARE,
            PoseId::PawingSideAngry => &POSE_PAWING_SIDE_ANGRY,
            PoseId::PawingSideAngryStare => &POSE_PAWING_SIDE_ANGRY_STARE,
            PoseId::PawingSideNeutral => &POSE_PAWING_SIDE_NEUTRAL,
            PoseId::PawingSideNeutralAhead => &POSE_PAWING_SIDE_NEUTRAL_AHEAD,
            PoseId::PawingSideNeutralBack => &POSE_PAWING_SIDE_NEUTRAL_BACK,
            PoseId::PawingSideHappy => &POSE_PAWING_SIDE_HAPPY,
            PoseId::PawingSideHappy2 => &POSE_PAWING_SIDE_HAPPY2,
            PoseId::LayingSideNeutral => &POSE_LAYING_SIDE_NEUTRAL,
            PoseId::LayingSideNeutral2 => &POSE_LAYING_SIDE_NEUTRAL2,
            PoseId::LayingSideAnnoyed => &POSE_LAYING_SIDE_ANNOYED,
            PoseId::LayingSideAnnoyedBack => &POSE_LAYING_SIDE_ANNOYED_BACK,
            PoseId::LayingSideHappy => &POSE_LAYING_SIDE_HAPPY,
            PoseId::LayingSideAloof => &POSE_LAYING_SIDE_ALOOF,
            PoseId::LayingSideAloofAhead => &POSE_LAYING_SIDE_ALOOF_AHEAD,
            PoseId::LayingSideAloofBack => &POSE_LAYING_SIDE_ALOOF_BACK,
            PoseId::LayingSideAngry => &POSE_LAYING_SIDE_ANGRY,
            PoseId::LayingSideAngryStare => &POSE_LAYING_SIDE_ANGRY_STARE,
            PoseId::LayingSideBored => &POSE_LAYING_SIDE_BORED,
            PoseId::LayingSideBoredAhead => &POSE_LAYING_SIDE_BORED_AHEAD,
            PoseId::LayingSideBoredBack => &POSE_LAYING_SIDE_BORED_BACK,
            PoseId::LayingSideContent => &POSE_LAYING_SIDE_CONTENT,
            PoseId::LayingSideContentAhead => &POSE_LAYING_SIDE_CONTENT_AHEAD,
            PoseId::LayingSideContentBack => &POSE_LAYING_SIDE_CONTENT_BACK,
            PoseId::LayingSideBliss => &POSE_LAYING_SIDE_BLISS,
            PoseId::LayingSideSulking => &POSE_LAYING_SIDE_SULKING,
            PoseId::LayingSideSulkingAhead => &POSE_LAYING_SIDE_SULKING_AHEAD,
            PoseId::LayingSideSulkingBack => &POSE_LAYING_SIDE_SULKING_BACK,
            PoseId::LayingSideSulking2 => &POSE_LAYING_SIDE_SULKING2,
            PoseId::LayingSideSulking2Stare => &POSE_LAYING_SIDE_SULKING2_STARE,
            PoseId::LayingSideSick => &POSE_LAYING_SIDE_SICK,
            PoseId::SleepingSideSploot => &POSE_SLEEPING_SIDE_SPLOOT,
            PoseId::SleepingSideModest => &POSE_SLEEPING_SIDE_MODEST,
            PoseId::SleepingSideCrossed => &POSE_SLEEPING_SIDE_CROSSED,
            PoseId::StandingSideNeutral => &POSE_STANDING_SIDE_NEUTRAL,
            PoseId::StandingSideAnnoyed => &POSE_STANDING_SIDE_ANNOYED,
            PoseId::StandingSideAnnoyedBack => &POSE_STANDING_SIDE_ANNOYED_BACK,
            PoseId::StandingSideSniffing => &POSE_STANDING_SIDE_SNIFFING,
            PoseId::StandingSideHappy => &POSE_STANDING_SIDE_HAPPY,
            PoseId::StandingSideAloof => &POSE_STANDING_SIDE_ALOOF,
            PoseId::StandingSideAloofAhead => &POSE_STANDING_SIDE_ALOOF_AHEAD,
            PoseId::StandingSideAloofBack => &POSE_STANDING_SIDE_ALOOF_BACK,
            PoseId::StandingSideAngry => &POSE_STANDING_SIDE_ANGRY,
            PoseId::StandingSideAngryStare => &POSE_STANDING_SIDE_ANGRY_STARE,
            PoseId::StandingSideNeutralLookingDown => &POSE_STANDING_SIDE_NEUTRAL_LOOKING_DOWN,
            PoseId::StandingSideCrazy => &POSE_STANDING_SIDE_CRAZY,
            PoseId::LeaningForwardSideNeutral => &POSE_LEANING_FORWARD_SIDE_NEUTRAL,
            PoseId::LeaningForwardSideSniffing => &POSE_LEANING_FORWARD_SIDE_SNIFFING,
            PoseId::LeaningForwardSideStretch => &POSE_LEANING_FORWARD_SIDE_STRETCH,
            PoseId::LeaningForwardSideEating => &POSE_LEANING_FORWARD_SIDE_EATING,
            PoseId::LeaningForwardSideLapping => &POSE_LEANING_FORWARD_SIDE_LAPPING,
            PoseId::LeaningForwardSidePounce => &POSE_LEANING_FORWARD_SIDE_POUNCE,
            PoseId::LeaningForwardSidePounceStare => &POSE_LEANING_FORWARD_SIDE_POUNCE_STARE,
            PoseId::LeaningForwardSideCrazy => &POSE_LEANING_FORWARD_SIDE_CRAZY,
            PoseId::KneadingSideNeutral => &POSE_KNEADING_SIDE_NEUTRAL,
            PoseId::KneadingSideHappy => &POSE_KNEADING_SIDE_HAPPY,
            PoseId::KneadingSideAngry => &POSE_KNEADING_SIDE_ANGRY,
            PoseId::KneadingSideAngryStare => &POSE_KNEADING_SIDE_ANGRY_STARE,
            PoseId::WalkingSideNeutral => &POSE_WALKING_SIDE_NEUTRAL,
            PoseId::WalkingSideNeutralAhead => &POSE_WALKING_SIDE_NEUTRAL_AHEAD,
            PoseId::WalkingSideNeutralBack => &POSE_WALKING_SIDE_NEUTRAL_BACK,
            PoseId::WalkingSideDetermined => &POSE_WALKING_SIDE_DETERMINED,
            PoseId::WalkingSideDeterminedBack => &POSE_WALKING_SIDE_DETERMINED_BACK,
            PoseId::RunningSideNeutral => &POSE_RUNNING_SIDE_NEUTRAL,
            PoseId::RunningSideNeutralBack => &POSE_RUNNING_SIDE_NEUTRAL_BACK,
            PoseId::RunningSideAngry => &POSE_RUNNING_SIDE_ANGRY,
            PoseId::RunningSideAngryStare => &POSE_RUNNING_SIDE_ANGRY_STARE,
            PoseId::RunningSideCrazy => &POSE_RUNNING_SIDE_CRAZY,
            PoseId::YellingForwardLiftAndYell => &POSE_YELLING_FORWARD_LIFT_AND_YELL,
            PoseId::PlayfulForwardWowed => &POSE_PLAYFUL_FORWARD_WOWED,
            PoseId::CostumeSittingSideWitch => &POSE_COSTUME_SITTING_SIDE_WITCH,
            PoseId::CostumeSittingSideWitchAhead => &POSE_COSTUME_SITTING_SIDE_WITCH_AHEAD,
            PoseId::CostumeSittingSideWitchBack => &POSE_COSTUME_SITTING_SIDE_WITCH_BACK,
            PoseId::CostumeSittingSideWitchAnnoyed => &POSE_COSTUME_SITTING_SIDE_WITCH_ANNOYED,
            PoseId::CostumeSittingSideWitchAnnoyedBack => &POSE_COSTUME_SITTING_SIDE_WITCH_ANNOYED_BACK,
            PoseId::CostumeSittingSideWitchHappy => &POSE_COSTUME_SITTING_SIDE_WITCH_HAPPY,
            PoseId::SittingBackBackNeutral => &POSE_SITTING_BACK_BACK_NEUTRAL,
            PoseId::SittingBackSideNeutral => &POSE_SITTING_BACK_SIDE_NEUTRAL,
            PoseId::ArchSideSurprised => &POSE_ARCH_SIDE_SURPRISED,
            PoseId::ArchSideAnnoyed => &POSE_ARCH_SIDE_ANNOYED,
            PoseId::ArchSideAnnoyedBack => &POSE_ARCH_SIDE_ANNOYED_BACK,
            PoseId::ArchSideAngry => &POSE_ARCH_SIDE_ANGRY,
            PoseId::ArchSideAngryStare => &POSE_ARCH_SIDE_ANGRY_STARE,
            PoseId::ArchSideSettling => &POSE_ARCH_SIDE_SETTLING,
            PoseId::ArchSideSettlingBack => &POSE_ARCH_SIDE_SETTLING_BACK,
            PoseId::SittingSideNeutralWrapped => &POSE_SITTING_SIDE_NEUTRAL_WRAPPED,
            PoseId::SittingSideHappyWrapped => &POSE_SITTING_SIDE_HAPPY_WRAPPED,
            PoseId::SittingSideAloofWrapped => &POSE_SITTING_SIDE_ALOOF_WRAPPED,
            PoseId::SittingSideAloofAheadWrapped => &POSE_SITTING_SIDE_ALOOF_AHEAD_WRAPPED,
            PoseId::SittingSideAloofBackWrapped => &POSE_SITTING_SIDE_ALOOF_BACK_WRAPPED,
            PoseId::SittingSideLookingDownWrapped => &POSE_SITTING_SIDE_LOOKING_DOWN_WRAPPED,
            PoseId::SittingSideDrowsy => &POSE_SITTING_SIDE_DROWSY,
            PoseId::SittingSideYawnOpen => &POSE_SITTING_SIDE_YAWN_OPEN,
            PoseId::SittingSideYawnWide => &POSE_SITTING_SIDE_YAWN_WIDE,
            PoseId::SittingSideDrowsyWrapped => &POSE_SITTING_SIDE_DROWSY_WRAPPED,
            PoseId::SittingSideYawnOpenWrapped => &POSE_SITTING_SIDE_YAWN_OPEN_WRAPPED,
            PoseId::SittingSideYawnWideWrapped => &POSE_SITTING_SIDE_YAWN_WIDE_WRAPPED,
            PoseId::StandingSideDrowsy => &POSE_STANDING_SIDE_DROWSY,
            PoseId::StandingSideYawnOpen => &POSE_STANDING_SIDE_YAWN_OPEN,
            PoseId::StandingSideYawnWide => &POSE_STANDING_SIDE_YAWN_WIDE,
            PoseId::SittingSideChatter => &POSE_SITTING_SIDE_CHATTER,
            PoseId::SittingSideMeow => &POSE_SITTING_SIDE_MEOW,
            PoseId::SittingSideChatterOpen => &POSE_SITTING_SIDE_CHATTER_OPEN,
            PoseId::SittingSideMeowOpen => &POSE_SITTING_SIDE_MEOW_OPEN,
            PoseId::SleepingSideCurled => &POSE_SLEEPING_SIDE_CURLED,
            PoseId::SittingSideNeutral2 => &POSE_SITTING_SIDE_NEUTRAL2,
            PoseId::SittingSideNeutral2Wrapped => &POSE_SITTING_SIDE_NEUTRAL2_WRAPPED,
            PoseId::SittingSillySideNeutral2 => &POSE_SITTING_SILLY_SIDE_NEUTRAL2,
            PoseId::StandingSideNeutral2 => &POSE_STANDING_SIDE_NEUTRAL2,
            PoseId::LayingSideNeutral3 => &POSE_LAYING_SIDE_NEUTRAL3,
            PoseId::SittingSideIrked => &POSE_SITTING_SIDE_IRKED,
            PoseId::SittingSideIrkedAhead => &POSE_SITTING_SIDE_IRKED_AHEAD,
            PoseId::SittingSideIrkedBack => &POSE_SITTING_SIDE_IRKED_BACK,
            PoseId::SittingSillySideIrked => &POSE_SITTING_SILLY_SIDE_IRKED,
            PoseId::SittingSillySideIrkedAhead => &POSE_SITTING_SILLY_SIDE_IRKED_AHEAD,
            PoseId::SittingSillySideIrkedBack => &POSE_SITTING_SILLY_SIDE_IRKED_BACK,
            PoseId::StandingSideIrked => &POSE_STANDING_SIDE_IRKED,
            PoseId::StandingSideIrkedAhead => &POSE_STANDING_SIDE_IRKED_AHEAD,
            PoseId::StandingSideIrkedBack => &POSE_STANDING_SIDE_IRKED_BACK,
            PoseId::LayingSideIrked => &POSE_LAYING_SIDE_IRKED,
            PoseId::LayingSideIrkedAhead => &POSE_LAYING_SIDE_IRKED_AHEAD,
            PoseId::LayingSideIrkedBack => &POSE_LAYING_SIDE_IRKED_BACK,
            PoseId::SittingSideStare => &POSE_SITTING_SIDE_STARE,
            PoseId::SittingSideUp => &POSE_SITTING_SIDE_UP,
            PoseId::SittingSideUpAhead => &POSE_SITTING_SIDE_UP_AHEAD,
            PoseId::SittingSideStareWrapped => &POSE_SITTING_SIDE_STARE_WRAPPED,
            PoseId::SittingSideUpWrapped => &POSE_SITTING_SIDE_UP_WRAPPED,
            PoseId::SittingSideUpAheadWrapped => &POSE_SITTING_SIDE_UP_AHEAD_WRAPPED,
            PoseId::SittingSillySideStare => &POSE_SITTING_SILLY_SIDE_STARE,
            PoseId::SittingSillySideUp => &POSE_SITTING_SILLY_SIDE_UP,
            PoseId::SittingSillySideUpAhead => &POSE_SITTING_SILLY_SIDE_UP_AHEAD,
            PoseId::StandingSideStare => &POSE_STANDING_SIDE_STARE,
            PoseId::StandingSideUp => &POSE_STANDING_SIDE_UP,
            PoseId::StandingSideUpAhead => &POSE_STANDING_SIDE_UP_AHEAD,
            PoseId::LayingSideStare => &POSE_LAYING_SIDE_STARE,
            PoseId::LayingSideUp => &POSE_LAYING_SIDE_UP,
            PoseId::LayingSideUpAhead => &POSE_LAYING_SIDE_UP_AHEAD,
            PoseId::BeggingSideStare => &POSE_BEGGING_SIDE_STARE,
            PoseId::BeggingSideUp => &POSE_BEGGING_SIDE_UP,
            PoseId::BeggingSideUpAhead => &POSE_BEGGING_SIDE_UP_AHEAD,
            PoseId::SittingSideDown => &POSE_SITTING_SIDE_DOWN,
            PoseId::SittingSideDownAhead => &POSE_SITTING_SIDE_DOWN_AHEAD,
            PoseId::SittingSideDownBack => &POSE_SITTING_SIDE_DOWN_BACK,
            PoseId::SittingSideDownWrapped => &POSE_SITTING_SIDE_DOWN_WRAPPED,
            PoseId::SittingSideDownAheadWrapped => &POSE_SITTING_SIDE_DOWN_AHEAD_WRAPPED,
            PoseId::SittingSideDownBackWrapped => &POSE_SITTING_SIDE_DOWN_BACK_WRAPPED,
            PoseId::SittingSillySideDown => &POSE_SITTING_SILLY_SIDE_DOWN,
            PoseId::SittingSillySideDownAhead => &POSE_SITTING_SILLY_SIDE_DOWN_AHEAD,
            PoseId::SittingSillySideDownBack => &POSE_SITTING_SILLY_SIDE_DOWN_BACK,
            PoseId::StandingSideDown => &POSE_STANDING_SIDE_DOWN,
            PoseId::StandingSideDownAhead => &POSE_STANDING_SIDE_DOWN_AHEAD,
            PoseId::StandingSideDownBack => &POSE_STANDING_SIDE_DOWN_BACK,
            PoseId::LayingSideDown => &POSE_LAYING_SIDE_DOWN,
            PoseId::LayingSideDownAhead => &POSE_LAYING_SIDE_DOWN_AHEAD,
            PoseId::LayingSideDownBack => &POSE_LAYING_SIDE_DOWN_BACK,
            PoseId::LeaningForwardSideDown => &POSE_LEANING_FORWARD_SIDE_DOWN,
            PoseId::LeaningForwardSideDownAhead => &POSE_LEANING_FORWARD_SIDE_DOWN_AHEAD,
            PoseId::LeaningForwardSideDownBack => &POSE_LEANING_FORWARD_SIDE_DOWN_BACK,
            PoseId::SittingSideSniffingDown => &POSE_SITTING_SIDE_SNIFFING_DOWN,
            PoseId::SittingSideSniffingDownAhead => &POSE_SITTING_SIDE_SNIFFING_DOWN_AHEAD,
            PoseId::SittingSideSniffingDownBack => &POSE_SITTING_SIDE_SNIFFING_DOWN_BACK,
            PoseId::StandingSideSniffingDown => &POSE_STANDING_SIDE_SNIFFING_DOWN,
            PoseId::StandingSideSniffingDownAhead => &POSE_STANDING_SIDE_SNIFFING_DOWN_AHEAD,
            PoseId::StandingSideSniffingDownBack => &POSE_STANDING_SIDE_SNIFFING_DOWN_BACK,
            PoseId::LeaningForwardSideSniffingDown => &POSE_LEANING_FORWARD_SIDE_SNIFFING_DOWN,
            PoseId::LeaningForwardSideSniffingDownAhead => &POSE_LEANING_FORWARD_SIDE_SNIFFING_DOWN_AHEAD,
            PoseId::LeaningForwardSideSniffingDownBack => &POSE_LEANING_FORWARD_SIDE_SNIFFING_DOWN_BACK,
            PoseId::SittingSideLookingDown2 => &POSE_SITTING_SIDE_LOOKING_DOWN2,
            PoseId::SittingSideLookingDown2Wrapped => &POSE_SITTING_SIDE_LOOKING_DOWN2_WRAPPED,
            PoseId::StandingSideNeutralLookingDown2 => &POSE_STANDING_SIDE_NEUTRAL_LOOKING_DOWN2,
            PoseId::LeaningForwardSideNeutral2 => &POSE_LEANING_FORWARD_SIDE_NEUTRAL2,
            PoseId::StandingSideSniffing2 => &POSE_STANDING_SIDE_SNIFFING2,
            PoseId::LeaningForwardSideSniffing2 => &POSE_LEANING_FORWARD_SIDE_SNIFFING2,
            PoseId::SittingSideCrying => &POSE_SITTING_SIDE_CRYING,
            PoseId::SittingSideCryingWrapped => &POSE_SITTING_SIDE_CRYING_WRAPPED,
            PoseId::SittingSideCryingEarsBack => &POSE_SITTING_SIDE_CRYING_EARS_BACK,
            PoseId::LayingSideCrying => &POSE_LAYING_SIDE_CRYING,
            PoseId::LayingSideCryingHeadDown => &POSE_LAYING_SIDE_CRYING_HEAD_DOWN,
            PoseId::SittingSideSobbing => &POSE_SITTING_SIDE_SOBBING,
            PoseId::SittingSideSobbingWrapped => &POSE_SITTING_SIDE_SOBBING_WRAPPED,
            PoseId::SittingSideSobbingEarsBack => &POSE_SITTING_SIDE_SOBBING_EARS_BACK,
            PoseId::LayingSideSobbing => &POSE_LAYING_SIDE_SOBBING,
            PoseId::LayingSideSobbingHeadDown => &POSE_LAYING_SIDE_SOBBING_HEAD_DOWN,
            PoseId::SittingSideNeutralAhead => &POSE_SITTING_SIDE_NEUTRAL_AHEAD,
            PoseId::SittingSideNeutralBack => &POSE_SITTING_SIDE_NEUTRAL_BACK,
            PoseId::SittingSideNeutralAheadWrapped => &POSE_SITTING_SIDE_NEUTRAL_AHEAD_WRAPPED,
            PoseId::SittingSideNeutralBackWrapped => &POSE_SITTING_SIDE_NEUTRAL_BACK_WRAPPED,
            PoseId::SittingSillySideNeutralAhead => &POSE_SITTING_SILLY_SIDE_NEUTRAL_AHEAD,
            PoseId::SittingSillySideNeutralBack => &POSE_SITTING_SILLY_SIDE_NEUTRAL_BACK,
            PoseId::StandingSideNeutralAhead => &POSE_STANDING_SIDE_NEUTRAL_AHEAD,
            PoseId::StandingSideNeutralBack => &POSE_STANDING_SIDE_NEUTRAL_BACK,
            PoseId::LayingSideNeutralAhead => &POSE_LAYING_SIDE_NEUTRAL_AHEAD,
            PoseId::LayingSideNeutralBack => &POSE_LAYING_SIDE_NEUTRAL_BACK,
            PoseId::LayingSideNeutral2Ahead => &POSE_LAYING_SIDE_NEUTRAL2_AHEAD,
            PoseId::LayingSideNeutral2Back => &POSE_LAYING_SIDE_NEUTRAL2_BACK,
            PoseId::SittingSideLookingDownAhead => &POSE_SITTING_SIDE_LOOKING_DOWN_AHEAD,
            PoseId::SittingSideLookingDownBack => &POSE_SITTING_SIDE_LOOKING_DOWN_BACK,
            PoseId::SittingSideLookingDownAheadWrapped => &POSE_SITTING_SIDE_LOOKING_DOWN_AHEAD_WRAPPED,
            PoseId::SittingSideLookingDownBackWrapped => &POSE_SITTING_SIDE_LOOKING_DOWN_BACK_WRAPPED,
            PoseId::StandingSideNeutralLookingDownAhead => &POSE_STANDING_SIDE_NEUTRAL_LOOKING_DOWN_AHEAD,
            PoseId::StandingSideNeutralLookingDownBack => &POSE_STANDING_SIDE_NEUTRAL_LOOKING_DOWN_BACK,
            PoseId::LeaningForwardSideNeutralAhead => &POSE_LEANING_FORWARD_SIDE_NEUTRAL_AHEAD,
            PoseId::LeaningForwardSideNeutralBack => &POSE_LEANING_FORWARD_SIDE_NEUTRAL_BACK,
            PoseId::StandingSideSniffingAhead => &POSE_STANDING_SIDE_SNIFFING_AHEAD,
            PoseId::StandingSideSniffingBack => &POSE_STANDING_SIDE_SNIFFING_BACK,
            PoseId::LeaningForwardSideSniffingAhead => &POSE_LEANING_FORWARD_SIDE_SNIFFING_AHEAD,
            PoseId::LeaningForwardSideSniffingBack => &POSE_LEANING_FORWARD_SIDE_SNIFFING_BACK,
            PoseId::SittingSideLow => &POSE_SITTING_SIDE_LOW,
            PoseId::SittingSideLowAhead => &POSE_SITTING_SIDE_LOW_AHEAD,
            PoseId::SittingSideLowBack => &POSE_SITTING_SIDE_LOW_BACK,
            PoseId::SittingSideLowWrapped => &POSE_SITTING_SIDE_LOW_WRAPPED,
            PoseId::SittingSideLowAheadWrapped => &POSE_SITTING_SIDE_LOW_AHEAD_WRAPPED,
            PoseId::SittingSideLowBackWrapped => &POSE_SITTING_SIDE_LOW_BACK_WRAPPED,
            PoseId::SittingSillySideLow => &POSE_SITTING_SILLY_SIDE_LOW,
            PoseId::SittingSillySideLowAhead => &POSE_SITTING_SILLY_SIDE_LOW_AHEAD,
            PoseId::SittingSillySideLowBack => &POSE_SITTING_SILLY_SIDE_LOW_BACK,
            PoseId::LayingSideLow => &POSE_LAYING_SIDE_LOW,
            PoseId::LayingSideLowAhead => &POSE_LAYING_SIDE_LOW_AHEAD,
            PoseId::LayingSideLowBack => &POSE_LAYING_SIDE_LOW_BACK,
            PoseId::SittingForwardOut => &POSE_SITTING_FORWARD_OUT,
            PoseId::SittingForwardOutAhead => &POSE_SITTING_FORWARD_OUT_AHEAD,
            PoseId::SittingForwardOutBack => &POSE_SITTING_FORWARD_OUT_BACK,
            PoseId::LayingSideOut => &POSE_LAYING_SIDE_OUT,
            PoseId::LayingSideOutAhead => &POSE_LAYING_SIDE_OUT_AHEAD,
            PoseId::LayingSideOutBack => &POSE_LAYING_SIDE_OUT_BACK,
            PoseId::LayingSideOut2 => &POSE_LAYING_SIDE_OUT2,
            PoseId::LayingSideOut2Ahead => &POSE_LAYING_SIDE_OUT2_AHEAD,
            PoseId::LayingSideOut2Back => &POSE_LAYING_SIDE_OUT2_BACK,
            PoseId::SittingForwardOutUp => &POSE_SITTING_FORWARD_OUT_UP,
            PoseId::SittingForwardOutUpAhead => &POSE_SITTING_FORWARD_OUT_UP_AHEAD,
            PoseId::SittingForwardOutUpBack => &POSE_SITTING_FORWARD_OUT_UP_BACK,
            PoseId::SittingForwardOutDown => &POSE_SITTING_FORWARD_OUT_DOWN,
            PoseId::SittingForwardOutDownAhead => &POSE_SITTING_FORWARD_OUT_DOWN_AHEAD,
            PoseId::SittingForwardOutDownBack => &POSE_SITTING_FORWARD_OUT_DOWN_BACK,
            PoseId::LayingSideOutUp => &POSE_LAYING_SIDE_OUT_UP,
            PoseId::LayingSideOutUpAhead => &POSE_LAYING_SIDE_OUT_UP_AHEAD,
            PoseId::LayingSideOutUpBack => &POSE_LAYING_SIDE_OUT_UP_BACK,
            PoseId::LayingSideOutDown => &POSE_LAYING_SIDE_OUT_DOWN,
            PoseId::LayingSideOutDownAhead => &POSE_LAYING_SIDE_OUT_DOWN_AHEAD,
            PoseId::LayingSideOutDownBack => &POSE_LAYING_SIDE_OUT_DOWN_BACK,
            PoseId::LayingSideOut2Up => &POSE_LAYING_SIDE_OUT2_UP,
            PoseId::LayingSideOut2UpAhead => &POSE_LAYING_SIDE_OUT2_UP_AHEAD,
            PoseId::LayingSideOut2UpBack => &POSE_LAYING_SIDE_OUT2_UP_BACK,
            PoseId::LayingSideOut2Down => &POSE_LAYING_SIDE_OUT2_DOWN,
            PoseId::LayingSideOut2DownAhead => &POSE_LAYING_SIDE_OUT2_DOWN_AHEAD,
            PoseId::LayingSideOut2DownBack => &POSE_LAYING_SIDE_OUT2_DOWN_BACK,
            PoseId::SittingForwardOutStare => &POSE_SITTING_FORWARD_OUT_STARE,
            PoseId::LayingSideOutStare => &POSE_LAYING_SIDE_OUT_STARE,
            PoseId::LayingSideOut2Stare => &POSE_LAYING_SIDE_OUT2_STARE,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            PoseId::SittingSideNeutral => "sitting.side.neutral",
            PoseId::SittingSideAngry => "sitting.side.angry",
            PoseId::SittingSideAngryStare => "sitting.side.angry.stare",
            PoseId::SittingSideHappy => "sitting.side.happy",
            PoseId::SittingSideAloof => "sitting.side.aloof",
            PoseId::SittingSideAloofAhead => "sitting.side.aloof.ahead",
            PoseId::SittingSideAloofBack => "sitting.side.aloof.back",
            PoseId::SittingSideAnnoyed => "sitting.side.annoyed",
            PoseId::SittingSideAnnoyedBack => "sitting.side.annoyed.back",
            PoseId::SittingSideSniffing => "sitting.side.sniffing",
            PoseId::SittingSideLookingDown => "sitting.side.looking_down",
            PoseId::SittingForwardNeutral => "sitting.forward.neutral",
            PoseId::SittingForwardSleepy => "sitting.forward.sleepy",
            PoseId::SittingForwardShocked => "sitting.forward.shocked",
            PoseId::SittingForwardHappy => "sitting.forward.happy",
            PoseId::SittingForwardAloof => "sitting.forward.aloof",
            PoseId::SittingForwardAloofAhead => "sitting.forward.aloof.ahead",
            PoseId::SittingForwardAloofBack => "sitting.forward.aloof.back",
            PoseId::SittingForwardContent => "sitting.forward.content",
            PoseId::SittingForwardContentAhead => "sitting.forward.content.ahead",
            PoseId::SittingForwardContentBack => "sitting.forward.content.back",
            PoseId::SittingSillySideNeutral => "sitting_silly.side.neutral",
            PoseId::SittingSillySideAloof => "sitting_silly.side.aloof",
            PoseId::SittingSillySideAloofAhead => "sitting_silly.side.aloof.ahead",
            PoseId::SittingSillySideAloofBack => "sitting_silly.side.aloof.back",
            PoseId::SittingSillySideHappy => "sitting_silly.side.happy",
            PoseId::SittingSillySideAngry => "sitting_silly.side.angry",
            PoseId::SittingSillySideAngryStare => "sitting_silly.side.angry.stare",
            PoseId::SittingSillySideAnnoyed => "sitting_silly.side.annoyed",
            PoseId::SittingSillySideAnnoyedBack => "sitting_silly.side.annoyed.back",
            PoseId::SittingLickingSideLickingLeg => "sitting_licking.side.licking_leg",
            PoseId::SittingLickingSideLickingPaw => "sitting_licking.side.licking_paw",
            PoseId::BeggingSideArmUp => "begging.side.arm_up",
            PoseId::BeggingSideArmUp2 => "begging.side.arm_up2",
            PoseId::BeggingSideDemanding => "begging.side.demanding",
            PoseId::BeggingSideDemandingStare => "begging.side.demanding.stare",
            PoseId::PawingSideAngry => "pawing.side.angry",
            PoseId::PawingSideAngryStare => "pawing.side.angry.stare",
            PoseId::PawingSideNeutral => "pawing.side.neutral",
            PoseId::PawingSideNeutralAhead => "pawing.side.neutral.ahead",
            PoseId::PawingSideNeutralBack => "pawing.side.neutral.back",
            PoseId::PawingSideHappy => "pawing.side.happy",
            PoseId::PawingSideHappy2 => "pawing.side.happy2",
            PoseId::LayingSideNeutral => "laying.side.neutral",
            PoseId::LayingSideNeutral2 => "laying.side.neutral2",
            PoseId::LayingSideAnnoyed => "laying.side.annoyed",
            PoseId::LayingSideAnnoyedBack => "laying.side.annoyed.back",
            PoseId::LayingSideHappy => "laying.side.happy",
            PoseId::LayingSideAloof => "laying.side.aloof",
            PoseId::LayingSideAloofAhead => "laying.side.aloof.ahead",
            PoseId::LayingSideAloofBack => "laying.side.aloof.back",
            PoseId::LayingSideAngry => "laying.side.angry",
            PoseId::LayingSideAngryStare => "laying.side.angry.stare",
            PoseId::LayingSideBored => "laying.side.bored",
            PoseId::LayingSideBoredAhead => "laying.side.bored.ahead",
            PoseId::LayingSideBoredBack => "laying.side.bored.back",
            PoseId::LayingSideContent => "laying.side.content",
            PoseId::LayingSideContentAhead => "laying.side.content.ahead",
            PoseId::LayingSideContentBack => "laying.side.content.back",
            PoseId::LayingSideBliss => "laying.side.bliss",
            PoseId::LayingSideSulking => "laying.side.sulking",
            PoseId::LayingSideSulkingAhead => "laying.side.sulking.ahead",
            PoseId::LayingSideSulkingBack => "laying.side.sulking.back",
            PoseId::LayingSideSulking2 => "laying.side.sulking2",
            PoseId::LayingSideSulking2Stare => "laying.side.sulking2.stare",
            PoseId::LayingSideSick => "laying.side.sick",
            PoseId::SleepingSideSploot => "sleeping.side.sploot",
            PoseId::SleepingSideModest => "sleeping.side.modest",
            PoseId::SleepingSideCrossed => "sleeping.side.crossed",
            PoseId::StandingSideNeutral => "standing.side.neutral",
            PoseId::StandingSideAnnoyed => "standing.side.annoyed",
            PoseId::StandingSideAnnoyedBack => "standing.side.annoyed.back",
            PoseId::StandingSideSniffing => "standing.side.sniffing",
            PoseId::StandingSideHappy => "standing.side.happy",
            PoseId::StandingSideAloof => "standing.side.aloof",
            PoseId::StandingSideAloofAhead => "standing.side.aloof.ahead",
            PoseId::StandingSideAloofBack => "standing.side.aloof.back",
            PoseId::StandingSideAngry => "standing.side.angry",
            PoseId::StandingSideAngryStare => "standing.side.angry.stare",
            PoseId::StandingSideNeutralLookingDown => "standing.side.neutral_looking_down",
            PoseId::StandingSideCrazy => "standing.side.crazy",
            PoseId::LeaningForwardSideNeutral => "leaning_forward.side.neutral",
            PoseId::LeaningForwardSideSniffing => "leaning_forward.side.sniffing",
            PoseId::LeaningForwardSideStretch => "leaning_forward.side.stretch",
            PoseId::LeaningForwardSideEating => "leaning_forward.side.eating",
            PoseId::LeaningForwardSideLapping => "leaning_forward.side.lapping",
            PoseId::LeaningForwardSidePounce => "leaning_forward.side.pounce",
            PoseId::LeaningForwardSidePounceStare => "leaning_forward.side.pounce.stare",
            PoseId::LeaningForwardSideCrazy => "leaning_forward.side.crazy",
            PoseId::KneadingSideNeutral => "kneading.side.neutral",
            PoseId::KneadingSideHappy => "kneading.side.happy",
            PoseId::KneadingSideAngry => "kneading.side.angry",
            PoseId::KneadingSideAngryStare => "kneading.side.angry.stare",
            PoseId::WalkingSideNeutral => "walking.side.neutral",
            PoseId::WalkingSideNeutralAhead => "walking.side.neutral.ahead",
            PoseId::WalkingSideNeutralBack => "walking.side.neutral.back",
            PoseId::WalkingSideDetermined => "walking.side.determined",
            PoseId::WalkingSideDeterminedBack => "walking.side.determined.back",
            PoseId::RunningSideNeutral => "running.side.neutral",
            PoseId::RunningSideNeutralBack => "running.side.neutral.back",
            PoseId::RunningSideAngry => "running.side.angry",
            PoseId::RunningSideAngryStare => "running.side.angry.stare",
            PoseId::RunningSideCrazy => "running.side.crazy",
            PoseId::YellingForwardLiftAndYell => "yelling.forward.lift_and_yell",
            PoseId::PlayfulForwardWowed => "playful.forward.wowed",
            PoseId::CostumeSittingSideWitch => "costume_sitting.side.witch",
            PoseId::CostumeSittingSideWitchAhead => "costume_sitting.side.witch.ahead",
            PoseId::CostumeSittingSideWitchBack => "costume_sitting.side.witch.back",
            PoseId::CostumeSittingSideWitchAnnoyed => "costume_sitting.side.witch_annoyed",
            PoseId::CostumeSittingSideWitchAnnoyedBack => "costume_sitting.side.witch_annoyed.back",
            PoseId::CostumeSittingSideWitchHappy => "costume_sitting.side.witch_happy",
            PoseId::SittingBackBackNeutral => "sitting_back.back.neutral",
            PoseId::SittingBackSideNeutral => "sitting_back.side.neutral",
            PoseId::ArchSideSurprised => "arch.side.surprised",
            PoseId::ArchSideAnnoyed => "arch.side.annoyed",
            PoseId::ArchSideAnnoyedBack => "arch.side.annoyed.back",
            PoseId::ArchSideAngry => "arch.side.angry",
            PoseId::ArchSideAngryStare => "arch.side.angry.stare",
            PoseId::ArchSideSettling => "arch.side.settling",
            PoseId::ArchSideSettlingBack => "arch.side.settling.back",
            PoseId::SittingSideNeutralWrapped => "sitting.side.neutral_wrapped",
            PoseId::SittingSideHappyWrapped => "sitting.side.happy_wrapped",
            PoseId::SittingSideAloofWrapped => "sitting.side.aloof_wrapped",
            PoseId::SittingSideAloofAheadWrapped => "sitting.side.aloof_wrapped.ahead",
            PoseId::SittingSideAloofBackWrapped => "sitting.side.aloof_wrapped.back",
            PoseId::SittingSideLookingDownWrapped => "sitting.side.looking_down_wrapped",
            PoseId::SittingSideDrowsy => "sitting.side.drowsy",
            PoseId::SittingSideYawnOpen => "sitting.side.yawn_open",
            PoseId::SittingSideYawnWide => "sitting.side.yawn_wide",
            PoseId::SittingSideDrowsyWrapped => "sitting.side.drowsy_wrapped",
            PoseId::SittingSideYawnOpenWrapped => "sitting.side.yawn_open_wrapped",
            PoseId::SittingSideYawnWideWrapped => "sitting.side.yawn_wide_wrapped",
            PoseId::StandingSideDrowsy => "standing.side.drowsy",
            PoseId::StandingSideYawnOpen => "standing.side.yawn_open",
            PoseId::StandingSideYawnWide => "standing.side.yawn_wide",
            PoseId::SittingSideChatter => "sitting.side.chatter",
            PoseId::SittingSideMeow => "sitting.side.meow",
            PoseId::SittingSideChatterOpen => "sitting.side.chatter_open",
            PoseId::SittingSideMeowOpen => "sitting.side.meow_open",
            PoseId::SleepingSideCurled => "sleeping.side.curled",
            PoseId::SittingSideNeutral2 => "sitting.side.neutral2",
            PoseId::SittingSideNeutral2Wrapped => "sitting.side.neutral2_wrapped",
            PoseId::SittingSillySideNeutral2 => "sitting_silly.side.neutral2",
            PoseId::StandingSideNeutral2 => "standing.side.neutral2",
            PoseId::LayingSideNeutral3 => "laying.side.neutral3",
            PoseId::SittingSideIrked => "sitting.side.irked",
            PoseId::SittingSideIrkedAhead => "sitting.side.irked.ahead",
            PoseId::SittingSideIrkedBack => "sitting.side.irked.back",
            PoseId::SittingSillySideIrked => "sitting_silly.side.irked",
            PoseId::SittingSillySideIrkedAhead => "sitting_silly.side.irked.ahead",
            PoseId::SittingSillySideIrkedBack => "sitting_silly.side.irked.back",
            PoseId::StandingSideIrked => "standing.side.irked",
            PoseId::StandingSideIrkedAhead => "standing.side.irked.ahead",
            PoseId::StandingSideIrkedBack => "standing.side.irked.back",
            PoseId::LayingSideIrked => "laying.side.irked",
            PoseId::LayingSideIrkedAhead => "laying.side.irked.ahead",
            PoseId::LayingSideIrkedBack => "laying.side.irked.back",
            PoseId::SittingSideStare => "sitting.side.stare",
            PoseId::SittingSideUp => "sitting.side.up",
            PoseId::SittingSideUpAhead => "sitting.side.up_ahead",
            PoseId::SittingSideStareWrapped => "sitting.side.stare_wrapped",
            PoseId::SittingSideUpWrapped => "sitting.side.up_wrapped",
            PoseId::SittingSideUpAheadWrapped => "sitting.side.up_ahead_wrapped",
            PoseId::SittingSillySideStare => "sitting_silly.side.stare",
            PoseId::SittingSillySideUp => "sitting_silly.side.up",
            PoseId::SittingSillySideUpAhead => "sitting_silly.side.up_ahead",
            PoseId::StandingSideStare => "standing.side.stare",
            PoseId::StandingSideUp => "standing.side.up",
            PoseId::StandingSideUpAhead => "standing.side.up_ahead",
            PoseId::LayingSideStare => "laying.side.stare",
            PoseId::LayingSideUp => "laying.side.up",
            PoseId::LayingSideUpAhead => "laying.side.up_ahead",
            PoseId::BeggingSideStare => "begging.side.stare",
            PoseId::BeggingSideUp => "begging.side.up",
            PoseId::BeggingSideUpAhead => "begging.side.up_ahead",
            PoseId::SittingSideDown => "sitting.side.down",
            PoseId::SittingSideDownAhead => "sitting.side.down_ahead",
            PoseId::SittingSideDownBack => "sitting.side.down_back",
            PoseId::SittingSideDownWrapped => "sitting.side.down_wrapped",
            PoseId::SittingSideDownAheadWrapped => "sitting.side.down_ahead_wrapped",
            PoseId::SittingSideDownBackWrapped => "sitting.side.down_back_wrapped",
            PoseId::SittingSillySideDown => "sitting_silly.side.down",
            PoseId::SittingSillySideDownAhead => "sitting_silly.side.down_ahead",
            PoseId::SittingSillySideDownBack => "sitting_silly.side.down_back",
            PoseId::StandingSideDown => "standing.side.down",
            PoseId::StandingSideDownAhead => "standing.side.down_ahead",
            PoseId::StandingSideDownBack => "standing.side.down_back",
            PoseId::LayingSideDown => "laying.side.down",
            PoseId::LayingSideDownAhead => "laying.side.down_ahead",
            PoseId::LayingSideDownBack => "laying.side.down_back",
            PoseId::LeaningForwardSideDown => "leaning_forward.side.down",
            PoseId::LeaningForwardSideDownAhead => "leaning_forward.side.down_ahead",
            PoseId::LeaningForwardSideDownBack => "leaning_forward.side.down_back",
            PoseId::SittingSideSniffingDown => "sitting.side.sniffing_down",
            PoseId::SittingSideSniffingDownAhead => "sitting.side.sniffing_down_ahead",
            PoseId::SittingSideSniffingDownBack => "sitting.side.sniffing_down_back",
            PoseId::StandingSideSniffingDown => "standing.side.sniffing_down",
            PoseId::StandingSideSniffingDownAhead => "standing.side.sniffing_down_ahead",
            PoseId::StandingSideSniffingDownBack => "standing.side.sniffing_down_back",
            PoseId::LeaningForwardSideSniffingDown => "leaning_forward.side.sniffing_down",
            PoseId::LeaningForwardSideSniffingDownAhead => "leaning_forward.side.sniffing_down_ahead",
            PoseId::LeaningForwardSideSniffingDownBack => "leaning_forward.side.sniffing_down_back",
            PoseId::SittingSideLookingDown2 => "sitting.side.looking_down2",
            PoseId::SittingSideLookingDown2Wrapped => "sitting.side.looking_down2_wrapped",
            PoseId::StandingSideNeutralLookingDown2 => "standing.side.neutral_looking_down2",
            PoseId::LeaningForwardSideNeutral2 => "leaning_forward.side.neutral2",
            PoseId::StandingSideSniffing2 => "standing.side.sniffing2",
            PoseId::LeaningForwardSideSniffing2 => "leaning_forward.side.sniffing2",
            PoseId::SittingSideCrying => "sitting.side.crying",
            PoseId::SittingSideCryingWrapped => "sitting.side.crying.wrapped",
            PoseId::SittingSideCryingEarsBack => "sitting.side.crying.ears_back",
            PoseId::LayingSideCrying => "laying.side.crying",
            PoseId::LayingSideCryingHeadDown => "laying.side.crying.head_down",
            PoseId::SittingSideSobbing => "sitting.side.sobbing",
            PoseId::SittingSideSobbingWrapped => "sitting.side.sobbing.wrapped",
            PoseId::SittingSideSobbingEarsBack => "sitting.side.sobbing.ears_back",
            PoseId::LayingSideSobbing => "laying.side.sobbing",
            PoseId::LayingSideSobbingHeadDown => "laying.side.sobbing.head_down",
            PoseId::SittingSideNeutralAhead => "sitting.side.neutral.ahead",
            PoseId::SittingSideNeutralBack => "sitting.side.neutral.back",
            PoseId::SittingSideNeutralAheadWrapped => "sitting.side.neutral_wrapped.ahead",
            PoseId::SittingSideNeutralBackWrapped => "sitting.side.neutral_wrapped.back",
            PoseId::SittingSillySideNeutralAhead => "sitting_silly.side.neutral.ahead",
            PoseId::SittingSillySideNeutralBack => "sitting_silly.side.neutral.back",
            PoseId::StandingSideNeutralAhead => "standing.side.neutral.ahead",
            PoseId::StandingSideNeutralBack => "standing.side.neutral.back",
            PoseId::LayingSideNeutralAhead => "laying.side.neutral.ahead",
            PoseId::LayingSideNeutralBack => "laying.side.neutral.back",
            PoseId::LayingSideNeutral2Ahead => "laying.side.neutral2.ahead",
            PoseId::LayingSideNeutral2Back => "laying.side.neutral2.back",
            PoseId::SittingSideLookingDownAhead => "sitting.side.looking_down.ahead",
            PoseId::SittingSideLookingDownBack => "sitting.side.looking_down.back",
            PoseId::SittingSideLookingDownAheadWrapped => "sitting.side.looking_down_wrapped.ahead",
            PoseId::SittingSideLookingDownBackWrapped => "sitting.side.looking_down_wrapped.back",
            PoseId::StandingSideNeutralLookingDownAhead => "standing.side.neutral_looking_down.ahead",
            PoseId::StandingSideNeutralLookingDownBack => "standing.side.neutral_looking_down.back",
            PoseId::LeaningForwardSideNeutralAhead => "leaning_forward.side.neutral.ahead",
            PoseId::LeaningForwardSideNeutralBack => "leaning_forward.side.neutral.back",
            PoseId::StandingSideSniffingAhead => "standing.side.sniffing.ahead",
            PoseId::StandingSideSniffingBack => "standing.side.sniffing.back",
            PoseId::LeaningForwardSideSniffingAhead => "leaning_forward.side.sniffing.ahead",
            PoseId::LeaningForwardSideSniffingBack => "leaning_forward.side.sniffing.back",
            PoseId::SittingSideLow => "sitting.side.low",
            PoseId::SittingSideLowAhead => "sitting.side.low_ahead",
            PoseId::SittingSideLowBack => "sitting.side.low_back",
            PoseId::SittingSideLowWrapped => "sitting.side.low_wrapped",
            PoseId::SittingSideLowAheadWrapped => "sitting.side.low_ahead_wrapped",
            PoseId::SittingSideLowBackWrapped => "sitting.side.low_back_wrapped",
            PoseId::SittingSillySideLow => "sitting_silly.side.low",
            PoseId::SittingSillySideLowAhead => "sitting_silly.side.low_ahead",
            PoseId::SittingSillySideLowBack => "sitting_silly.side.low_back",
            PoseId::LayingSideLow => "laying.side.low",
            PoseId::LayingSideLowAhead => "laying.side.low_ahead",
            PoseId::LayingSideLowBack => "laying.side.low_back",
            PoseId::SittingForwardOut => "sitting.forward.out",
            PoseId::SittingForwardOutAhead => "sitting.forward.out.ahead",
            PoseId::SittingForwardOutBack => "sitting.forward.out.back",
            PoseId::LayingSideOut => "laying.side.out",
            PoseId::LayingSideOutAhead => "laying.side.out.ahead",
            PoseId::LayingSideOutBack => "laying.side.out.back",
            PoseId::LayingSideOut2 => "laying.side.out2",
            PoseId::LayingSideOut2Ahead => "laying.side.out2.ahead",
            PoseId::LayingSideOut2Back => "laying.side.out2.back",
            PoseId::SittingForwardOutUp => "sitting.forward.out.up",
            PoseId::SittingForwardOutUpAhead => "sitting.forward.out.up_ahead",
            PoseId::SittingForwardOutUpBack => "sitting.forward.out.up_back",
            PoseId::SittingForwardOutDown => "sitting.forward.out.down",
            PoseId::SittingForwardOutDownAhead => "sitting.forward.out.down_ahead",
            PoseId::SittingForwardOutDownBack => "sitting.forward.out.down_back",
            PoseId::LayingSideOutUp => "laying.side.out.up",
            PoseId::LayingSideOutUpAhead => "laying.side.out.up_ahead",
            PoseId::LayingSideOutUpBack => "laying.side.out.up_back",
            PoseId::LayingSideOutDown => "laying.side.out.down",
            PoseId::LayingSideOutDownAhead => "laying.side.out.down_ahead",
            PoseId::LayingSideOutDownBack => "laying.side.out.down_back",
            PoseId::LayingSideOut2Up => "laying.side.out2.up",
            PoseId::LayingSideOut2UpAhead => "laying.side.out2.up_ahead",
            PoseId::LayingSideOut2UpBack => "laying.side.out2.up_back",
            PoseId::LayingSideOut2Down => "laying.side.out2.down",
            PoseId::LayingSideOut2DownAhead => "laying.side.out2.down_ahead",
            PoseId::LayingSideOut2DownBack => "laying.side.out2.down_back",
            PoseId::SittingForwardOutStare => "sitting.forward.out.stare",
            PoseId::LayingSideOutStare => "laying.side.out.stare",
            PoseId::LayingSideOut2Stare => "laying.side.out2.stare",
        }
    }

    /// Down on its belly or side, awake or asleep, whatever its eyes do:
    /// longer than sitting, with the head and paws reaching out in front.
    pub fn lies_down(self) -> bool {
        let body = self.data().body;
        [&BODY_SIDE_LAYING, &BODY_SIDE_LAYING2, &BODY_SIDE_FLOP].iter().any(|b| core::ptr::eq(*b, body))
    }

    /// Lying down with its eyes shut.
    pub fn asleep(self) -> bool {
        self.lies_down() && self.data().eyes.is_some_and(|e| core::ptr::eq(e, &EYES_SHUT))
    }

    /// How the cat looks being petted or groomed without getting up or
    /// turning round: its body as it is, with a happy face. A sleeping cat
    /// sleeps on. `None` for poses that can't be held for it.
    pub fn petted(self) -> Option<PoseId> {
        use PoseId::*;
        if self.asleep() {
            return Some(self);
        }
        let pose = self.data();
        let body = |b: &'static CharBody| core::ptr::eq(pose.body, b);
        let head = |h: &'static CharHead| core::ptr::eq(pose.head, h);
        Some(if body(&BODY_SIDE_SITTING) {
            if core::ptr::eq(pose.tail, &TAIL_WRAP) { SittingSideHappyWrapped } else { SittingSideHappy }
        } else if body(&BODY_SIDE_SITTING2) {
            SittingSillySideHappy
        } else if body(&BODY_FRONT_SITTING) {
            SittingForwardHappy
        } else if body(&BODY_SIDE_LAYING) && (head(&HEAD_SIDE_SLEEP1) || head(&HEAD_SIDE_SLEEP3)) {
            // Its head on the floor, facing out.
            LayingSideBliss
        } else if body(&BODY_SIDE_LAYING) || body(&BODY_SIDE_LAYING2) {
            LayingSideHappy
        } else if body(&BODY_SIDE_KNEADING) {
            KneadingSideHappy
        } else if body(&BODY_SIDE_STANDING)
            || body(&BODY_SIDE_WALKING)
            || body(&BODY_SIDE_RUNNING)
            || body(&BODY_SIDE_LEANING)
        {
            StandingSideHappy
        } else if body(&BODY_SIDE_WITCH) {
            CostumeSittingSideWitchHappy
        } else {
            return None;
        })
    }

    /// The same side sit with the tail wrapped around the feet, for the
    /// poses that have one.
    pub fn tail_wrapped(self) -> Option<PoseId> {
        match self {
            PoseId::SittingSideNeutral => Some(PoseId::SittingSideNeutralWrapped),
            PoseId::SittingSideNeutral2 => Some(PoseId::SittingSideNeutral2Wrapped),
            PoseId::SittingSideStare => Some(PoseId::SittingSideStareWrapped),
            PoseId::SittingSideUp => Some(PoseId::SittingSideUpWrapped),
            PoseId::SittingSideUpAhead => Some(PoseId::SittingSideUpAheadWrapped),
            PoseId::SittingSideDown => Some(PoseId::SittingSideDownWrapped),
            PoseId::SittingSideDownAhead => Some(PoseId::SittingSideDownAheadWrapped),
            PoseId::SittingSideDownBack => Some(PoseId::SittingSideDownBackWrapped),
            PoseId::SittingSideLookingDown2 => Some(PoseId::SittingSideLookingDown2Wrapped),
            PoseId::SittingSideHappy => Some(PoseId::SittingSideHappyWrapped),
            PoseId::SittingSideAloof => Some(PoseId::SittingSideAloofWrapped),
            PoseId::SittingSideAloofAhead => Some(PoseId::SittingSideAloofAheadWrapped),
            PoseId::SittingSideAloofBack => Some(PoseId::SittingSideAloofBackWrapped),
            PoseId::SittingSideLookingDown => Some(PoseId::SittingSideLookingDownWrapped),
            PoseId::SittingSideDrowsy => Some(PoseId::SittingSideDrowsyWrapped),
            PoseId::SittingSideYawnOpen => Some(PoseId::SittingSideYawnOpenWrapped),
            PoseId::SittingSideYawnWide => Some(PoseId::SittingSideYawnWideWrapped),
            _ => None,
        }
    }

    /// The same pose with its eyes turned to `look`, for the poses that can:
    /// the neutral, aloof and irked ones, (looking back only) the annoyed ones,
    /// (at the player only) the angry ones,
    /// (looking down only) the ones looking down, leaning and sniffing, and
    /// the ones facing out.
    pub fn looking(self, look: Look) -> Option<PoseId> {
        use PoseId::*;
        // Angry eyes only turn to the player.
        let glare = match self {
            SittingSideAngry => Some(SittingSideAngryStare),
            SittingSillySideAngry => Some(SittingSillySideAngryStare),
            BeggingSideDemanding => Some(BeggingSideDemandingStare),
            PawingSideAngry => Some(PawingSideAngryStare),
            LayingSideAngry => Some(LayingSideAngryStare),
            LayingSideSulking2 => Some(LayingSideSulking2Stare),
            StandingSideAngry => Some(StandingSideAngryStare),
            LeaningForwardSidePounce => Some(LeaningForwardSidePounceStare),
            KneadingSideAngry => Some(KneadingSideAngryStare),
            RunningSideAngry => Some(RunningSideAngryStare),
            ArchSideAngry => Some(ArchSideAngryStare),
            _ => None,
        };
        if glare.is_some() {
            return glare.filter(|_| look == Look::Player);
        }
        // These eyes only turn back.
        let back = match self {
            SittingSideAnnoyed => Some(SittingSideAnnoyedBack),
            SittingSillySideAnnoyed => Some(SittingSillySideAnnoyedBack),
            LayingSideAnnoyed => Some(LayingSideAnnoyedBack),
            StandingSideAnnoyed => Some(StandingSideAnnoyedBack),
            WalkingSideDetermined => Some(WalkingSideDeterminedBack),
            RunningSideNeutral => Some(RunningSideNeutralBack),
            CostumeSittingSideWitchAnnoyed => Some(CostumeSittingSideWitchAnnoyedBack),
            ArchSideAnnoyed => Some(ArchSideAnnoyedBack),
            ArchSideSettling => Some(ArchSideSettlingBack),
            _ => None,
        };
        if back.is_some() {
            return back.filter(|_| look == Look::Back);
        }
        // Facing out: player, [ahead, back], [up, ahead, back], [down,
        // ahead, back].
        let out = match self {
            SittingForwardOut => Some((
                SittingForwardOutStare,
                [SittingForwardOutAhead, SittingForwardOutBack],
                [SittingForwardOutUp, SittingForwardOutUpAhead, SittingForwardOutUpBack],
                [SittingForwardOutDown, SittingForwardOutDownAhead, SittingForwardOutDownBack],
            )),
            LayingSideOut => Some((
                LayingSideOutStare,
                [LayingSideOutAhead, LayingSideOutBack],
                [LayingSideOutUp, LayingSideOutUpAhead, LayingSideOutUpBack],
                [LayingSideOutDown, LayingSideOutDownAhead, LayingSideOutDownBack],
            )),
            LayingSideOut2 => Some((
                LayingSideOut2Stare,
                [LayingSideOut2Ahead, LayingSideOut2Back],
                [LayingSideOut2Up, LayingSideOut2UpAhead, LayingSideOut2UpBack],
                [LayingSideOut2Down, LayingSideOut2DownAhead, LayingSideOut2DownBack],
            )),
            _ => None,
        };
        if let Some((player, level, up, down)) = out {
            return Some(match look {
                Look::Player => player,
                Look::Ahead => level[0],
                Look::Back => level[1],
                Look::Up => up[0],
                Look::UpAhead => up[1],
                Look::UpBack => up[2],
                Look::Down | Look::Low => down[0],
                Look::DownAhead | Look::LowAhead => down[1],
                Look::DownBack | Look::LowBack => down[2],
            });
        }
        // [player, up, up ahead], [ahead, back], [down, ahead, back] and
        // the lower [down, ahead, back].
        let (up, level, down, low) = match self {
            SittingSideNeutral | SittingSideNeutral2 => (
                Some([SittingSideStare, SittingSideUp, SittingSideUpAhead]),
                Some([SittingSideNeutralAhead, SittingSideNeutralBack]),
                Some([SittingSideDown, SittingSideDownAhead, SittingSideDownBack]),
                Some([SittingSideLow, SittingSideLowAhead, SittingSideLowBack]),
            ),
            SittingSideNeutralWrapped | SittingSideNeutral2Wrapped => (
                Some([SittingSideStareWrapped, SittingSideUpWrapped, SittingSideUpAheadWrapped]),
                Some([SittingSideNeutralAheadWrapped, SittingSideNeutralBackWrapped]),
                Some([SittingSideDownWrapped, SittingSideDownAheadWrapped, SittingSideDownBackWrapped]),
                Some([SittingSideLowWrapped, SittingSideLowAheadWrapped, SittingSideLowBackWrapped]),
            ),
            SittingSillySideNeutral | SittingSillySideNeutral2 => (
                Some([SittingSillySideStare, SittingSillySideUp, SittingSillySideUpAhead]),
                Some([SittingSillySideNeutralAhead, SittingSillySideNeutralBack]),
                Some([SittingSillySideDown, SittingSillySideDownAhead, SittingSillySideDownBack]),
                Some([SittingSillySideLow, SittingSillySideLowAhead, SittingSillySideLowBack]),
            ),
            StandingSideNeutral | StandingSideNeutral2 => (
                Some([StandingSideStare, StandingSideUp, StandingSideUpAhead]),
                Some([StandingSideNeutralAhead, StandingSideNeutralBack]),
                Some([StandingSideDown, StandingSideDownAhead, StandingSideDownBack]),
                Some([StandingSideNeutralLookingDown, StandingSideNeutralLookingDownAhead, StandingSideNeutralLookingDownBack]),
            ),
            LayingSideNeutral | LayingSideNeutral3 => (
                Some([LayingSideStare, LayingSideUp, LayingSideUpAhead]),
                Some([LayingSideNeutralAhead, LayingSideNeutralBack]),
                Some([LayingSideDown, LayingSideDownAhead, LayingSideDownBack]),
                Some([LayingSideLow, LayingSideLowAhead, LayingSideLowBack]),
            ),
            LayingSideNeutral2 => (
                None,
                Some([LayingSideNeutral2Ahead, LayingSideNeutral2Back]),
                None,
                None,
            ),
            SittingSideAloof => (None, Some([SittingSideAloofAhead, SittingSideAloofBack]), None, None),
            SittingSideAloofWrapped => (None, Some([SittingSideAloofAheadWrapped, SittingSideAloofBackWrapped]), None, None),
            SittingSillySideAloof => (None, Some([SittingSillySideAloofAhead, SittingSillySideAloofBack]), None, None),
            LayingSideAloof => (None, Some([LayingSideAloofAhead, LayingSideAloofBack]), None, None),
            StandingSideAloof => (None, Some([StandingSideAloofAhead, StandingSideAloofBack]), None, None),
            CostumeSittingSideWitch => (None, Some([CostumeSittingSideWitchAhead, CostumeSittingSideWitchBack]), None, None),
            SittingForwardAloof => (None, Some([SittingForwardAloofAhead, SittingForwardAloofBack]), None, None),
            SittingForwardContent => (None, Some([SittingForwardContentAhead, SittingForwardContentBack]), None, None),
            LayingSideBored => (None, Some([LayingSideBoredAhead, LayingSideBoredBack]), None, None),
            LayingSideContent => (None, Some([LayingSideContentAhead, LayingSideContentBack]), None, None),
            LayingSideSulking => (None, Some([LayingSideSulkingAhead, LayingSideSulkingBack]), None, None),
            SittingSideIrked => (None, Some([SittingSideIrkedAhead, SittingSideIrkedBack]), None, None),
            SittingSillySideIrked => (None, Some([SittingSillySideIrkedAhead, SittingSillySideIrkedBack]), None, None),
            StandingSideIrked => (None, Some([StandingSideIrkedAhead, StandingSideIrkedBack]), None, None),
            LayingSideIrked => (None, Some([LayingSideIrkedAhead, LayingSideIrkedBack]), None, None),
            PawingSideNeutral => (None, Some([PawingSideNeutralAhead, PawingSideNeutralBack]), None, None),
            WalkingSideNeutral => (None, Some([WalkingSideNeutralAhead, WalkingSideNeutralBack]), None, None),
            BeggingSideArmUp2 => (
                Some([BeggingSideStare, BeggingSideUp, BeggingSideUpAhead]),
                None,
                None,
                None,
            ),
            // Its head is turned differently, so only its own eyes will do.
            SittingSideLookingDown | SittingSideLookingDown2 => (
                None,
                None,
                Some([SittingSideLookingDown, SittingSideLookingDownAhead, SittingSideLookingDownBack]),
                Some([SittingSideLookingDown, SittingSideLookingDownAhead, SittingSideLookingDownBack]),
            ),
            SittingSideLookingDownWrapped | SittingSideLookingDown2Wrapped => (
                None,
                None,
                Some([SittingSideLookingDownWrapped, SittingSideLookingDownAheadWrapped, SittingSideLookingDownBackWrapped]),
                Some([SittingSideLookingDownWrapped, SittingSideLookingDownAheadWrapped, SittingSideLookingDownBackWrapped]),
            ),
            StandingSideNeutralLookingDown | StandingSideNeutralLookingDown2 => (
                None,
                None,
                Some([StandingSideDown, StandingSideDownAhead, StandingSideDownBack]),
                Some([StandingSideNeutralLookingDown, StandingSideNeutralLookingDownAhead, StandingSideNeutralLookingDownBack]),
            ),
            LeaningForwardSideNeutral | LeaningForwardSideNeutral2 => (
                None,
                None,
                Some([LeaningForwardSideDown, LeaningForwardSideDownAhead, LeaningForwardSideDownBack]),
                Some([LeaningForwardSideNeutral, LeaningForwardSideNeutralAhead, LeaningForwardSideNeutralBack]),
            ),
            SittingSideSniffing => (
                None,
                None,
                Some([SittingSideSniffingDown, SittingSideSniffingDownAhead, SittingSideSniffingDownBack]),
                // Only its own.
                Some([SittingSideSniffing; 3]),
            ),
            StandingSideSniffing | StandingSideSniffing2 => (
                None,
                None,
                Some([StandingSideSniffingDown, StandingSideSniffingDownAhead, StandingSideSniffingDownBack]),
                Some([StandingSideSniffing, StandingSideSniffingAhead, StandingSideSniffingBack]),
            ),
            LeaningForwardSideSniffing | LeaningForwardSideSniffing2 => (
                None,
                None,
                Some([LeaningForwardSideSniffingDown, LeaningForwardSideSniffingDownAhead, LeaningForwardSideSniffingDownBack]),
                Some([LeaningForwardSideSniffing, LeaningForwardSideSniffingAhead, LeaningForwardSideSniffingBack]),
            ),
            _ => return None,
        };
        let pick = |poses: Option<[PoseId; 3]>, i: usize| poses.map(|p| p[i]);
        match look {
            Look::Player => pick(up, 0),
            Look::Up | Look::UpBack => pick(up, 1),
            Look::UpAhead => pick(up, 2),
            Look::Ahead => level.map(|p| p[0]),
            Look::Back => level.map(|p| p[1]),
            Look::Down => pick(down, 0),
            Look::DownAhead => pick(down, 1),
            Look::DownBack => pick(down, 2),
            Look::Low => pick(low.or(down), 0),
            Look::LowAhead => pick(low.or(down), 1),
            Look::LowBack => pick(low.or(down), 2),
        }
    }

    /// Whether it's one of the poses facing out of the screen whose eyes can
    /// be turned.
    pub fn looks_out(self) -> bool {
        matches!(self, PoseId::SittingForwardOut | PoseId::LayingSideOut | PoseId::LayingSideOut2)
    }

    /// The same looking-down pose with its other eyes, for the poses that
    /// have them.
    pub fn other_down(self) -> Option<PoseId> {
        match self {
            PoseId::SittingSideLookingDown => Some(PoseId::SittingSideLookingDown2),
            PoseId::SittingSideLookingDownWrapped => Some(PoseId::SittingSideLookingDown2Wrapped),
            PoseId::StandingSideNeutralLookingDown => Some(PoseId::StandingSideNeutralLookingDown2),
            PoseId::LeaningForwardSideNeutral => Some(PoseId::LeaningForwardSideNeutral2),
            PoseId::StandingSideSniffing => Some(PoseId::StandingSideSniffing2),
            PoseId::LeaningForwardSideSniffing => Some(PoseId::LeaningForwardSideSniffing2),
            _ => None,
        }
    }

    /// The same neutral pose with the rounder eyes, for the poses that have
    /// one.
    pub fn other_eyes(self) -> Option<PoseId> {
        match self {
            PoseId::SittingSideNeutral => Some(PoseId::SittingSideNeutral2),
            PoseId::SittingSillySideNeutral => Some(PoseId::SittingSillySideNeutral2),
            PoseId::StandingSideNeutral => Some(PoseId::StandingSideNeutral2),
            PoseId::LayingSideNeutral => Some(PoseId::LayingSideNeutral3),
            _ => None,
        }
    }

    /// Whether a newly adopted cat can get this pose as its portrait. The
    /// pose a cat gets is saved, so changing this never changes an existing
    /// cat's portrait. For now it's the same pool as before portraits were
    /// saved; to add poses, allow them here, not in [`LEGACY_PORTRAITS`].
    pub fn in_portraits(self) -> bool {
        LEGACY_PORTRAITS.contains(&self)
    }
}

/// The portrait pool as it stood before portraits were saved, in order.
/// Saves from then carry only the seed, and their cat's portrait is this
/// pool indexed by the seed. FROZEN: never edit, or those cats' portraits
/// change.
const LEGACY_PORTRAITS: [PoseId; 66] = [
    PoseId::SittingSideNeutral, PoseId::SittingSideAngry, PoseId::SittingSideHappy,
    PoseId::SittingSideAloof, PoseId::SittingSideAnnoyed, PoseId::SittingSideLookingDown,
    PoseId::SittingForwardNeutral, PoseId::SittingForwardSleepy, PoseId::SittingForwardShocked,
    PoseId::SittingForwardHappy, PoseId::SittingForwardAloof, PoseId::SittingForwardContent,
    PoseId::SittingSillySideNeutral, PoseId::SittingSillySideAloof, PoseId::SittingSillySideHappy,
    PoseId::SittingSillySideAngry, PoseId::SittingSillySideAnnoyed,
    PoseId::SittingLickingSideLickingLeg, PoseId::SittingLickingSideLickingPaw,
    PoseId::BeggingSideArmUp, PoseId::BeggingSideArmUp2, PoseId::BeggingSideDemanding,
    PoseId::LayingSideNeutral, PoseId::LayingSideNeutral2, PoseId::LayingSideAnnoyed,
    PoseId::LayingSideHappy, PoseId::LayingSideAloof, PoseId::LayingSideAngry,
    PoseId::LayingSideBored, PoseId::LayingSideContent, PoseId::LayingSideBliss,
    PoseId::LayingSideSulking, PoseId::LayingSideSulking2, PoseId::SleepingSideSploot,
    PoseId::SleepingSideModest, PoseId::SleepingSideCrossed, PoseId::StandingSideNeutral,
    PoseId::StandingSideAnnoyed, PoseId::StandingSideSniffing, PoseId::StandingSideHappy,
    PoseId::StandingSideAloof, PoseId::StandingSideAngry, PoseId::StandingSideNeutralLookingDown,
    PoseId::StandingSideCrazy, PoseId::LeaningForwardSideNeutral,
    PoseId::LeaningForwardSideStretch, PoseId::LeaningForwardSideEating,
    PoseId::LeaningForwardSidePounce, PoseId::LeaningForwardSideCrazy, PoseId::KneadingSideNeutral,
    PoseId::KneadingSideHappy, PoseId::KneadingSideAngry, PoseId::WalkingSideNeutral,
    PoseId::WalkingSideDetermined, PoseId::RunningSideNeutral, PoseId::RunningSideAngry,
    PoseId::RunningSideCrazy, PoseId::YellingForwardLiftAndYell, PoseId::PlayfulForwardWowed,
    PoseId::PawingSideAngry, PoseId::PawingSideNeutral, PoseId::PawingSideHappy,
    PoseId::PawingSideHappy2, PoseId::SittingSideSniffing, PoseId::LeaningForwardSideSniffing,
    PoseId::LeaningForwardSideLapping,
];

/// The portrait of a cat whose save predates saved portraits.
pub fn legacy_portrait(seed: u64) -> PoseId {
    LEGACY_PORTRAITS[((seed >> 40) as usize) % LEGACY_PORTRAITS.len()]
}

/// Every pose, with similar ones next to each other: the debug pose viewer
/// steps through them in this order. The indices are also the pose numbers
/// playdates send in `vst ` frames, so inserting or moving a pose needs a
/// new [`crate::social_msg::PLAYDATE_PROTOCOL`]. `SittingSideNeutral` stays
/// first: numbers we don't know show as it.
pub const ALL_POSES: &[PoseId] = &[
    // Sitting side
    PoseId::SittingSideNeutral,
    PoseId::SittingSideNeutralAhead,
    PoseId::SittingSideNeutralBack,
    PoseId::SittingSideNeutralWrapped,
    PoseId::SittingSideNeutralAheadWrapped,
    PoseId::SittingSideNeutralBackWrapped,
    PoseId::SittingSideNeutral2,
    PoseId::SittingSideNeutral2Wrapped,
    PoseId::SittingSideStare,
    PoseId::SittingSideStareWrapped,
    PoseId::SittingSideUp,
    PoseId::SittingSideUpAhead,
    PoseId::SittingSideUpWrapped,
    PoseId::SittingSideUpAheadWrapped,
    PoseId::SittingSideDown,
    PoseId::SittingSideDownAhead,
    PoseId::SittingSideDownBack,
    PoseId::SittingSideDownWrapped,
    PoseId::SittingSideDownAheadWrapped,
    PoseId::SittingSideDownBackWrapped,
    PoseId::SittingSideLow,
    PoseId::SittingSideLowAhead,
    PoseId::SittingSideLowBack,
    PoseId::SittingSideLowWrapped,
    PoseId::SittingSideLowAheadWrapped,
    PoseId::SittingSideLowBackWrapped,
    PoseId::SittingSideLookingDown,
    PoseId::SittingSideLookingDownAhead,
    PoseId::SittingSideLookingDownBack,
    PoseId::SittingSideLookingDownWrapped,
    PoseId::SittingSideLookingDownAheadWrapped,
    PoseId::SittingSideLookingDownBackWrapped,
    PoseId::SittingSideLookingDown2,
    PoseId::SittingSideLookingDown2Wrapped,
    PoseId::SittingSideHappy,
    PoseId::SittingSideHappyWrapped,
    PoseId::SittingSideAloof,
    PoseId::SittingSideAloofAhead,
    PoseId::SittingSideAloofBack,
    PoseId::SittingSideAloofWrapped,
    PoseId::SittingSideAloofAheadWrapped,
    PoseId::SittingSideAloofBackWrapped,
    PoseId::SittingSideAnnoyed,
    PoseId::SittingSideAnnoyedBack,
    PoseId::SittingSideIrked,
    PoseId::SittingSideIrkedAhead,
    PoseId::SittingSideIrkedBack,
    PoseId::SittingSideAngry,
    PoseId::SittingSideAngryStare,
    PoseId::SittingSideCrying,
    PoseId::SittingSideCryingWrapped,
    PoseId::SittingSideCryingEarsBack,
    PoseId::SittingSideSobbing,
    PoseId::SittingSideSobbingWrapped,
    PoseId::SittingSideSobbingEarsBack,
    PoseId::SittingSideDrowsy,
    PoseId::SittingSideDrowsyWrapped,
    PoseId::SittingSideYawnOpen,
    PoseId::SittingSideYawnOpenWrapped,
    PoseId::SittingSideYawnWide,
    PoseId::SittingSideYawnWideWrapped,
    PoseId::SittingSideSniffing,
    PoseId::SittingSideSniffingDown,
    PoseId::SittingSideSniffingDownAhead,
    PoseId::SittingSideSniffingDownBack,
    PoseId::SittingSideChatter,
    PoseId::SittingSideChatterOpen,
    PoseId::SittingSideMeow,
    PoseId::SittingSideMeowOpen,
    // Sitting forward
    PoseId::SittingForwardNeutral,
    PoseId::SittingForwardOut,
    PoseId::SittingForwardOutAhead,
    PoseId::SittingForwardOutBack,
    PoseId::SittingForwardOutStare,
    PoseId::SittingForwardOutUp,
    PoseId::SittingForwardOutUpAhead,
    PoseId::SittingForwardOutUpBack,
    PoseId::SittingForwardOutDown,
    PoseId::SittingForwardOutDownAhead,
    PoseId::SittingForwardOutDownBack,
    PoseId::SittingForwardHappy,
    PoseId::SittingForwardContent,
    PoseId::SittingForwardContentAhead,
    PoseId::SittingForwardContentBack,
    PoseId::SittingForwardAloof,
    PoseId::SittingForwardAloofAhead,
    PoseId::SittingForwardAloofBack,
    PoseId::SittingForwardSleepy,
    PoseId::SittingForwardShocked,
    // Sitting silly side
    PoseId::SittingSillySideNeutral,
    PoseId::SittingSillySideNeutralAhead,
    PoseId::SittingSillySideNeutralBack,
    PoseId::SittingSillySideNeutral2,
    PoseId::SittingSillySideStare,
    PoseId::SittingSillySideUp,
    PoseId::SittingSillySideUpAhead,
    PoseId::SittingSillySideDown,
    PoseId::SittingSillySideDownAhead,
    PoseId::SittingSillySideDownBack,
    PoseId::SittingSillySideLow,
    PoseId::SittingSillySideLowAhead,
    PoseId::SittingSillySideLowBack,
    PoseId::SittingSillySideHappy,
    PoseId::SittingSillySideAloof,
    PoseId::SittingSillySideAloofAhead,
    PoseId::SittingSillySideAloofBack,
    PoseId::SittingSillySideAnnoyed,
    PoseId::SittingSillySideAnnoyedBack,
    PoseId::SittingSillySideIrked,
    PoseId::SittingSillySideIrkedAhead,
    PoseId::SittingSillySideIrkedBack,
    PoseId::SittingSillySideAngry,
    PoseId::SittingSillySideAngryStare,
    // Sitting licking side
    PoseId::SittingLickingSideLickingLeg,
    PoseId::SittingLickingSideLickingPaw,
    // Sitting back
    PoseId::SittingBackBackNeutral,
    PoseId::SittingBackSideNeutral,
    // Costume sitting side
    PoseId::CostumeSittingSideWitch,
    PoseId::CostumeSittingSideWitchAhead,
    PoseId::CostumeSittingSideWitchBack,
    PoseId::CostumeSittingSideWitchHappy,
    PoseId::CostumeSittingSideWitchAnnoyed,
    PoseId::CostumeSittingSideWitchAnnoyedBack,
    // Begging side
    PoseId::BeggingSideArmUp,
    PoseId::BeggingSideArmUp2,
    PoseId::BeggingSideStare,
    PoseId::BeggingSideUp,
    PoseId::BeggingSideUpAhead,
    PoseId::BeggingSideDemanding,
    PoseId::BeggingSideDemandingStare,
    // Pawing side
    PoseId::PawingSideNeutral,
    PoseId::PawingSideNeutralAhead,
    PoseId::PawingSideNeutralBack,
    PoseId::PawingSideHappy,
    PoseId::PawingSideHappy2,
    PoseId::PawingSideAngry,
    PoseId::PawingSideAngryStare,
    // Laying side
    PoseId::LayingSideNeutral,
    PoseId::LayingSideNeutralAhead,
    PoseId::LayingSideNeutralBack,
    PoseId::LayingSideNeutral2,
    PoseId::LayingSideNeutral2Ahead,
    PoseId::LayingSideNeutral2Back,
    PoseId::LayingSideNeutral3,
    PoseId::LayingSideStare,
    PoseId::LayingSideUp,
    PoseId::LayingSideUpAhead,
    PoseId::LayingSideDown,
    PoseId::LayingSideDownAhead,
    PoseId::LayingSideDownBack,
    PoseId::LayingSideLow,
    PoseId::LayingSideLowAhead,
    PoseId::LayingSideLowBack,
    PoseId::LayingSideOut,
    PoseId::LayingSideOutAhead,
    PoseId::LayingSideOutBack,
    PoseId::LayingSideOutStare,
    PoseId::LayingSideOutUp,
    PoseId::LayingSideOutUpAhead,
    PoseId::LayingSideOutUpBack,
    PoseId::LayingSideOutDown,
    PoseId::LayingSideOutDownAhead,
    PoseId::LayingSideOutDownBack,
    PoseId::LayingSideOut2,
    PoseId::LayingSideOut2Ahead,
    PoseId::LayingSideOut2Back,
    PoseId::LayingSideOut2Stare,
    PoseId::LayingSideOut2Up,
    PoseId::LayingSideOut2UpAhead,
    PoseId::LayingSideOut2UpBack,
    PoseId::LayingSideOut2Down,
    PoseId::LayingSideOut2DownAhead,
    PoseId::LayingSideOut2DownBack,
    PoseId::LayingSideHappy,
    PoseId::LayingSideContent,
    PoseId::LayingSideContentAhead,
    PoseId::LayingSideContentBack,
    PoseId::LayingSideBliss,
    PoseId::LayingSideAloof,
    PoseId::LayingSideAloofAhead,
    PoseId::LayingSideAloofBack,
    PoseId::LayingSideBored,
    PoseId::LayingSideBoredAhead,
    PoseId::LayingSideBoredBack,
    PoseId::LayingSideAnnoyed,
    PoseId::LayingSideAnnoyedBack,
    PoseId::LayingSideIrked,
    PoseId::LayingSideIrkedAhead,
    PoseId::LayingSideIrkedBack,
    PoseId::LayingSideAngry,
    PoseId::LayingSideAngryStare,
    PoseId::LayingSideSulking,
    PoseId::LayingSideSulkingAhead,
    PoseId::LayingSideSulkingBack,
    PoseId::LayingSideSulking2,
    PoseId::LayingSideSulking2Stare,
    PoseId::LayingSideCrying,
    PoseId::LayingSideCryingHeadDown,
    PoseId::LayingSideSobbing,
    PoseId::LayingSideSobbingHeadDown,
    PoseId::LayingSideSick,
    // Sleeping side
    PoseId::SleepingSideSploot,
    PoseId::SleepingSideModest,
    PoseId::SleepingSideCrossed,
    PoseId::SleepingSideCurled,
    // Standing side
    PoseId::StandingSideNeutral,
    PoseId::StandingSideNeutralAhead,
    PoseId::StandingSideNeutralBack,
    PoseId::StandingSideNeutral2,
    PoseId::StandingSideStare,
    PoseId::StandingSideUp,
    PoseId::StandingSideUpAhead,
    PoseId::StandingSideDown,
    PoseId::StandingSideDownAhead,
    PoseId::StandingSideDownBack,
    PoseId::StandingSideNeutralLookingDown,
    PoseId::StandingSideNeutralLookingDownAhead,
    PoseId::StandingSideNeutralLookingDownBack,
    PoseId::StandingSideNeutralLookingDown2,
    PoseId::StandingSideHappy,
    PoseId::StandingSideAloof,
    PoseId::StandingSideAloofAhead,
    PoseId::StandingSideAloofBack,
    PoseId::StandingSideAnnoyed,
    PoseId::StandingSideAnnoyedBack,
    PoseId::StandingSideIrked,
    PoseId::StandingSideIrkedAhead,
    PoseId::StandingSideIrkedBack,
    PoseId::StandingSideAngry,
    PoseId::StandingSideAngryStare,
    PoseId::StandingSideCrazy,
    PoseId::StandingSideDrowsy,
    PoseId::StandingSideYawnOpen,
    PoseId::StandingSideYawnWide,
    PoseId::StandingSideSniffing,
    PoseId::StandingSideSniffingAhead,
    PoseId::StandingSideSniffingBack,
    PoseId::StandingSideSniffing2,
    PoseId::StandingSideSniffingDown,
    PoseId::StandingSideSniffingDownAhead,
    PoseId::StandingSideSniffingDownBack,
    // Leaning forward side
    PoseId::LeaningForwardSideNeutral,
    PoseId::LeaningForwardSideNeutralAhead,
    PoseId::LeaningForwardSideNeutralBack,
    PoseId::LeaningForwardSideNeutral2,
    PoseId::LeaningForwardSideDown,
    PoseId::LeaningForwardSideDownAhead,
    PoseId::LeaningForwardSideDownBack,
    PoseId::LeaningForwardSideSniffing,
    PoseId::LeaningForwardSideSniffingAhead,
    PoseId::LeaningForwardSideSniffingBack,
    PoseId::LeaningForwardSideSniffing2,
    PoseId::LeaningForwardSideSniffingDown,
    PoseId::LeaningForwardSideSniffingDownAhead,
    PoseId::LeaningForwardSideSniffingDownBack,
    PoseId::LeaningForwardSideEating,
    PoseId::LeaningForwardSideLapping,
    PoseId::LeaningForwardSideStretch,
    PoseId::LeaningForwardSidePounce,
    PoseId::LeaningForwardSidePounceStare,
    PoseId::LeaningForwardSideCrazy,
    // Kneading side
    PoseId::KneadingSideNeutral,
    PoseId::KneadingSideHappy,
    PoseId::KneadingSideAngry,
    PoseId::KneadingSideAngryStare,
    // Walking side
    PoseId::WalkingSideNeutral,
    PoseId::WalkingSideNeutralAhead,
    PoseId::WalkingSideNeutralBack,
    PoseId::WalkingSideDetermined,
    PoseId::WalkingSideDeterminedBack,
    // Running side
    PoseId::RunningSideNeutral,
    PoseId::RunningSideNeutralBack,
    PoseId::RunningSideAngry,
    PoseId::RunningSideAngryStare,
    PoseId::RunningSideCrazy,
    // Arch side
    PoseId::ArchSideSurprised,
    PoseId::ArchSideAnnoyed,
    PoseId::ArchSideAnnoyedBack,
    PoseId::ArchSideAngry,
    PoseId::ArchSideAngryStare,
    PoseId::ArchSideSettling,
    PoseId::ArchSideSettlingBack,
    // Yelling forward
    PoseId::YellingForwardLiftAndYell,
    // Playful forward
    PoseId::PlayfulForwardWowed,
];
