use crate::t;
use crate::{
    character::{AccessoryView, CharPart},
    render::Sprite,
};

/// Which head mount an accessory attaches to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AccessoryAnchor {
    Neck,
    Ear,
    Headband,
    Collar,
    /// The collar's mount, with the pose's own cape setting.
    Cape,
}

pub struct Accessory {
    pub anchor: AccessoryAnchor,
    /// One drawing per head view. A view with no entry hides the
    /// accessory on heads of that view.
    pub variants: &'static [Variant],
    /// Hung from the drawing's `charm_at` point (collar tag or bell).
    pub charm: Option<&'static CharPart>,
}

/// An accessory's drawing for one head view.
pub struct Variant {
    pub view: AccessoryView,
    pub part: &'static CharPart,
    /// Drawn before the head, so the head's fill clips it and only what
    /// sticks out past the silhouette shows (e.g. a bow behind an ear on a
    /// facing-away head). Otherwise drawn over the whole cat.
    pub behind_head: bool,
    /// Where a charm hangs, as its top-left relative to this drawing's
    /// top-left. `None`: no charm on this drawing.
    pub charm_at: Option<(i16, i16)>,
    /// A second drawing that goes with this one, and its top-left relative
    /// to this drawing's top-left (e.g. the wowed cape's chin and back).
    pub piece: Option<(&'static CharPart, i16, i16)>,
}

const fn over(view: AccessoryView, part: &'static CharPart) -> Variant {
    Variant { view, part, behind_head: false, charm_at: None, piece: None }
}

const fn behind(view: AccessoryView, part: &'static CharPart) -> Variant {
    Variant { view, part, behind_head: true, charm_at: None, piece: None }
}

/// Drawn over the cat, with a charm hanging at (x, y).
const fn hangs(view: AccessoryView, part: &'static CharPart, x: i16, y: i16) -> Variant {
    Variant { view, part, behind_head: false, charm_at: Some((x, y)), piece: None }
}

/// Drawn over the cat, with a second drawing `piece` at (x, y).
const fn pair(
    view: AccessoryView,
    part: &'static CharPart,
    piece: &'static CharPart,
    x: i16,
    y: i16,
) -> Variant {
    Variant { view, part, behind_head: false, charm_at: None, piece: Some((piece, x, y)) }
}

impl Accessory {
    pub fn variant(&self, view: AccessoryView) -> Option<&'static Variant> {
        self.variants.iter().find(|v| v.view == view)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AccessoryId {
    Bowtie,
    Hairbow,
    FancyBowtie,
    FancyHairbow,
    Clover,
    Flower,
    Headband,
    Collar,
    CollarTag,
    CollarBell,
    Bandana,
    Scarf,
    Cape,
    Visor,
    Tie,
}

/// How many accessories exist (one inventory slot each).
pub const ACCESSORY_COUNT: usize = 15;

pub const ALL_ACCESSORIES: &[AccessoryId] = &[
    AccessoryId::Bowtie,
    AccessoryId::Hairbow,
    AccessoryId::FancyBowtie,
    AccessoryId::FancyHairbow,
    AccessoryId::Clover,
    AccessoryId::Flower,
    AccessoryId::Headband,
    AccessoryId::Collar,
    AccessoryId::CollarTag,
    AccessoryId::CollarBell,
    AccessoryId::Bandana,
    AccessoryId::Scarf,
    AccessoryId::Cape,
    AccessoryId::Visor,
    AccessoryId::Tie,
];
const _: () = assert!(ALL_ACCESSORIES.len() == ACCESSORY_COUNT);

impl AccessoryId {
    pub fn name(self) -> &'static str {
        match self {
            AccessoryId::Bowtie => t!("Bowtie"),
            AccessoryId::Hairbow => t!("Hairbow"),
            AccessoryId::FancyBowtie => t!("Fancy bowtie"),
            AccessoryId::FancyHairbow => t!("Fancy hairbow"),
            AccessoryId::Clover => t!("Clover"),
            AccessoryId::Flower => t!("Flower"),
            AccessoryId::Headband => t!("Headband"),
            AccessoryId::Collar => t!("Collar"),
            AccessoryId::CollarTag => t!("Collar + tag"),
            AccessoryId::CollarBell => t!("Collar + bell"),
            AccessoryId::Bandana => t!("Bandana"),
            AccessoryId::Scarf => t!("Scarf"),
            AccessoryId::Cape => t!("Cape"),
            AccessoryId::Visor => t!("Visor"),
            AccessoryId::Tie => t!("Tie"),
        }
    }

    /// Stable id for saves and the playdate wire. FROZEN: never renumber or
    /// reuse one; a new accessory takes the next free number.
    pub const fn id(self) -> u8 {
        match self {
            AccessoryId::Bowtie => 0,
            AccessoryId::Hairbow => 1,
            AccessoryId::Clover => 2,
            AccessoryId::Flower => 3,
            AccessoryId::Headband => 4,
            AccessoryId::Collar => 5,
            AccessoryId::CollarTag => 6,
            AccessoryId::CollarBell => 7,
            AccessoryId::Bandana => 8,
            AccessoryId::Scarf => 9,
            AccessoryId::Cape => 10,
            AccessoryId::Visor => 11,
            AccessoryId::Tie => 12,
            AccessoryId::FancyBowtie => 13,
            AccessoryId::FancyHairbow => 14,
        }
    }

    /// Inverse of [`Self::id`]; `None` for an unknown id (from newer firmware).
    pub fn from_id(id: u8) -> Option<Self> {
        ALL_ACCESSORIES.iter().copied().find(|a| a.id() == id)
    }

    /// Store price in coins. A repair costs half, rounded up (see
    /// [`Self::repair_price`]).
    pub const fn price(self) -> u16 {
        match self {
            AccessoryId::Bowtie => 90,
            AccessoryId::Hairbow => 90,
            AccessoryId::FancyBowtie => 140,
            AccessoryId::FancyHairbow => 140,
            AccessoryId::Clover => 75,
            AccessoryId::Flower => 75,
            AccessoryId::Headband => 110,
            AccessoryId::Collar => 90,
            AccessoryId::CollarTag => 120,
            AccessoryId::CollarBell => 140,
            AccessoryId::Bandana => 110,
            AccessoryId::Scarf => 140,
            AccessoryId::Cape => 200,
            AccessoryId::Visor => 150,
            AccessoryId::Tie => 150,
        }
    }

    /// How many times longer than an everyday accessory this one lasts when
    /// worn the same way: flowers are delicate, fabric and leather sturdy.
    pub const fn sturdiness(self) -> f32 {
        match self {
            AccessoryId::Flower | AccessoryId::Clover => 0.8,
            AccessoryId::Bowtie
            | AccessoryId::FancyBowtie
            | AccessoryId::Hairbow
            | AccessoryId::FancyHairbow
            | AccessoryId::Headband
            | AccessoryId::Visor
            | AccessoryId::Tie => 1.0,
            AccessoryId::Collar
            | AccessoryId::CollarTag
            | AccessoryId::CollarBell
            | AccessoryId::Bandana
            | AccessoryId::Scarf
            | AccessoryId::Cape => 1.8,
        }
    }

    pub const fn repair_price(self) -> u16 {
        self.price().div_ceil(2)
    }

    pub fn data(self) -> &'static Accessory {
        match self {
            AccessoryId::Bowtie => &BOWTIE,
            AccessoryId::Hairbow => &HAIRBOW,
            AccessoryId::FancyBowtie => &FANCY_BOWTIE,
            AccessoryId::FancyHairbow => &FANCY_HAIRBOW,
            AccessoryId::Clover => &CLOVER,
            AccessoryId::Flower => &FLOWER,
            AccessoryId::Headband => &HEADBAND,
            AccessoryId::Collar => &COLLAR,
            AccessoryId::CollarTag => &COLLAR_TAG,
            AccessoryId::CollarBell => &COLLAR_BELL,
            AccessoryId::Bandana => &BANDANA,
            AccessoryId::Scarf => &SCARF,
            AccessoryId::Cape => &CAPE,
            AccessoryId::Visor => &VISOR,
            AccessoryId::Tie => &TIE,
        }
    }
}

// --- Bow drawings (shared by bowtie and hairbow) ------------------------------------------------------------------

const BOWTIE_FRAMES: &[&[u8]] = &[b"\xe0\xe0\x95\x20\x8e\x20\x95\x20\xe0\xe0"];
const BOWTIE_FILL_FRAMES: &[&[u8]] = &[b"\xe0\xe0\xf5\xe0\xff\xe0\xf5\xe0\xe0\xe0"];

/// Side and front views share this drawing.
pub static BOWTIE_FLAT: CharPart = CharPart {
    sprite: Sprite {
        width: 11,
        height: 5,
        frames: BOWTIE_FRAMES,
        fill_frames: Some(BOWTIE_FILL_FRAMES),
    },
    anchor_x: 5,
    anchor_y: 2,
    speed: 1.0,
    extra_frames: 0,
};

const BOWTIE_VERT_FRAMES: &[&[u8]] = &[b"\xf8\x88\x88\x50\x20\x70\x20\x50\x88\x88\xf8"];
const BOWTIE_VERT_FILL_FRAMES: &[&[u8]] = &[b"\xf8\xf8\xf8\x70\x20\x70\x20\x70\xf8\xf8\xf8"];

pub static BOWTIE_VERT: CharPart = CharPart {
    sprite: Sprite {
        width: 5,
        height: 11,
        frames: BOWTIE_VERT_FRAMES,
        fill_frames: Some(BOWTIE_VERT_FILL_FRAMES),
    },
    anchor_x: 2,
    anchor_y: 5,
    speed: 1.0,
    extra_frames: 0,
};

pub static BOWTIE: Accessory = Accessory {
    anchor: AccessoryAnchor::Neck,
    variants: &[
        over(AccessoryView::Side, &BOWTIE_FLAT),
        over(AccessoryView::SideAngry, &BOWTIE_FLAT),
        over(AccessoryView::Witch, &BOWTIE_FLAT),
        over(AccessoryView::Front, &BOWTIE_FLAT),
        over(AccessoryView::SideFlop, &BOWTIE_VERT),
    ],
    charm: None,
};

// --- Hairbow -----------------------------------------------------------------

pub static HAIRBOW: Accessory = Accessory {
    anchor: AccessoryAnchor::Ear,
    variants: &[
        over(AccessoryView::Side, &BOWTIE_FLAT),
        over(AccessoryView::Front, &BOWTIE_FLAT),
        over(AccessoryView::SideFlop, &BOWTIE_VERT),
        behind(AccessoryView::Back, &BOWTIE_FLAT),
    ],
    charm: None,
};

// --- Fancy bow (neck and hair) ------------------------------------------------
// Same mounts as the bowtie and hairbow. Anchored on the middle of the knot.

const FANCY_BOW_FRAMES: &[&[u8]] = &[b"\x71\xc0\x8a\x20\x84\x20\x4e\x40\x35\x80\x24\x80\x2a\x80\x4a\x40\x51\x40\x31\x80"];
const FANCY_BOW_FILL_FRAMES: &[&[u8]] = &[b"\x71\xc0\xfb\xe0\xff\xe0\x7f\xc0\x3f\x80\x3f\x80\x3b\x80\x7b\xc0\x71\xc0\x31\x80"];
const FANCY_BOW_VERT_FRAMES: &[&[u8]] = &[b"\x60\x00\x91\x80\x8e\x40\x88\xc0\x53\x00\x3c\x00\x53\x00\x88\xc0\x8e\x40\x91\x80\x60\x00"];
const FANCY_BOW_VERT_FILL_FRAMES: &[&[u8]] = &[b"\x60\x00\xf1\x80\xff\xc0\xff\xc0\x7f\x00\x3c\x00\x7f\x00\xff\xc0\xff\xc0\xf1\x80\x60\x00"];

/// Front, angry side, witch and facing-away views share this drawing: loops
/// up, tails down.
pub static FANCY_BOW_FLAT: CharPart = CharPart {
    sprite: Sprite {
        width: 11,
        height: 10,
        frames: FANCY_BOW_FRAMES,
        fill_frames: Some(FANCY_BOW_FILL_FRAMES),
    },
    anchor_x: 5,
    anchor_y: 3,
    speed: 1.0,
    extra_frames: 0,
};

/// Other side heads, as a neck bow: 2px lower, so the loops hang from the jaw
/// line instead of covering it.
pub static FANCY_BOW_LOW: CharPart = CharPart {
    sprite: Sprite {
        width: 11,
        height: 10,
        frames: FANCY_BOW_FRAMES,
        fill_frames: Some(FANCY_BOW_FILL_FRAMES),
    },
    anchor_x: 5,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

/// Sick flop head: turned a quarter so the loops point to the top of the
/// head and the tails to the chin.
pub static FANCY_BOW_VERT: CharPart = CharPart {
    sprite: Sprite {
        width: 10,
        height: 11,
        frames: FANCY_BOW_VERT_FRAMES,
        fill_frames: Some(FANCY_BOW_VERT_FILL_FRAMES),
    },
    anchor_x: 3,
    anchor_y: 5,
    speed: 1.0,
    extra_frames: 0,
};

pub static FANCY_BOWTIE: Accessory = Accessory {
    anchor: AccessoryAnchor::Neck,
    variants: &[
        over(AccessoryView::Side, &FANCY_BOW_LOW),
        over(AccessoryView::SideAngry, &FANCY_BOW_FLAT),
        over(AccessoryView::Witch, &FANCY_BOW_FLAT),
        over(AccessoryView::Front, &FANCY_BOW_FLAT),
        over(AccessoryView::SideFlop, &FANCY_BOW_VERT),
    ],
    charm: None,
};

pub static FANCY_HAIRBOW: Accessory = Accessory {
    anchor: AccessoryAnchor::Ear,
    variants: &[
        over(AccessoryView::Side, &FANCY_BOW_FLAT),
        over(AccessoryView::Front, &FANCY_BOW_FLAT),
        over(AccessoryView::SideFlop, &FANCY_BOW_VERT),
        behind(AccessoryView::Back, &FANCY_BOW_FLAT),
    ],
    charm: None,
};

// --- Clover ------------------------------------------------------------------

const CLOVER_FRAMES: &[&[u8]] = &[b"\x6c\x92\x92\x44\x92\x92\x6c"];
const CLOVER_FILL_FRAMES: &[&[u8]] = &[b"\x6c\xfe\xfe\x7c\xfe\xfe\x6c"];

pub static CLOVER_PART: CharPart = CharPart {
    sprite: Sprite {
        width: 7,
        height: 7,
        frames: CLOVER_FRAMES,
        fill_frames: Some(CLOVER_FILL_FRAMES),
    },
    anchor_x: 3,
    anchor_y: 3,
    speed: 1.0,
    extra_frames: 0,
};

/// Same drawing on every head, unrotated on the sick flop.
pub static CLOVER: Accessory = Accessory {
    anchor: AccessoryAnchor::Ear,
    variants: &[
        over(AccessoryView::Side, &CLOVER_PART),
        over(AccessoryView::Front, &CLOVER_PART),
        over(AccessoryView::SideFlop, &CLOVER_PART),
        behind(AccessoryView::Back, &CLOVER_PART),
    ],
    charm: None,
};

// --- Flower ------------------------------------------------------------------

const FLOWER_FRAMES: &[&[u8]] = &[
    b"\x0e\x00\x11\x00\x11\x00\x7b\xc0\x8a\x20\x84\x20\x71\xc0\x24\x80\x24\x80\x1b\x00",
];
const FLOWER_FILL_FRAMES: &[&[u8]] = &[
    b"\x0e\x00\x1f\x00\x1f\x00\x7f\xc0\xff\xe0\xff\xe0\x7f\xc0\x3f\x80\x3f\x80\x1b\x00",
];

pub static FLOWER_PART: CharPart = CharPart {
    sprite: Sprite {
        width: 11,
        height: 10,
        frames: FLOWER_FRAMES,
        fill_frames: Some(FLOWER_FILL_FRAMES),
    },
    anchor_x: 5,
    anchor_y: 5,
    speed: 1.0,
    extra_frames: 0,
};

/// Same drawing on every head, unrotated on the sick flop.
pub static FLOWER: Accessory = Accessory {
    anchor: AccessoryAnchor::Ear,
    variants: &[
        over(AccessoryView::Side, &FLOWER_PART),
        over(AccessoryView::Front, &FLOWER_PART),
        over(AccessoryView::SideFlop, &FLOWER_PART),
        behind(AccessoryView::Back, &FLOWER_PART),
    ],
    charm: None,
};

// --- Headband ----------------------------------------------------------------
// Anchor: the front end of the band's main row, placed on the head's front
// outline by `headband_mount`. Solid, so no fill mask.

const HEADBAND_SIDE_FRAMES: &[&[u8]] = &[
    b"\x3c\x00\x00\x7f\xfe\x00\xff\xff\xe7\x00\x3f\xfe\x00\x00\xf0\x00\x00\x18\x00\x00\x0f",
];

pub static HEADBAND_SIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 24,
        height: 7,
        frames: HEADBAND_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 2,
    speed: 1.0,
    extra_frames: 0,
};

/// Face-on heads, including the sleeping ones. Anchor: left end of the band.
const HEADBAND_FRONT_FRAMES: &[&[u8]] = &[b"\xe0\x00\x07\xe0\xff\xff\xfe\x00\xff\xff\xff\xc0\x3f\xff\xf8\xe0"];

pub static HEADBAND_FRONT: CharPart = CharPart {
    sprite: Sprite {
        width: 27,
        height: 4,
        frames: HEADBAND_FRONT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 2,
    speed: 1.0,
    extra_frames: 0,
};

/// Wider face-on heads (squat, sleeping): the front band upside down.
/// Anchor: left end of the band, same main row as `HEADBAND_FRONT`.
const HEADBAND_FRONT_FLIPPED_FRAMES: &[&[u8]] = &[b"\x3f\xff\xf8\xe0\xff\xff\xff\xc0\xff\xff\xff\x00\xe0\x00\x07\xe0"];

pub static HEADBAND_FRONT_FLIPPED: CharPart = CharPart {
    sprite: Sprite {
        width: 27,
        height: 4,
        frames: HEADBAND_FRONT_FLIPPED_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

/// Facing away (sitting_back.back). Anchor: left end of the band.
const HEADBAND_REAR_FRAMES: &[&[u8]] = &[b"\xfe\x00\x3f\x80\xff\xff\xff\x80\xff\xff\xff\x80\x0f\xff\xf8\x00\x00\x77\x00\x00\x00\x63\x00\x00\x00\xc1\x80\x00"];

pub static HEADBAND_REAR: CharPart = CharPart {
    sprite: Sprite {
        width: 25,
        height: 7,
        frames: HEADBAND_REAR_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 2,
    speed: 1.0,
    extra_frames: 0,
};

/// Three-quarter back (sitting_back.side). Anchor: left end of the band.
const HEADBAND_REAR_SIDE_FRAMES: &[&[u8]] = &[b"\xfc\x00\x0c\xff\xff\xf8\xff\xff\xf0\x1f\xff\xf0\x00\x00\x1c"];

pub static HEADBAND_REAR_SIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 22,
        height: 5,
        frames: HEADBAND_REAR_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 2,
    speed: 1.0,
    extra_frames: 0,
};

/// Sick flop head, lying on its side. Anchor: middle of the band.
const HEADBAND_VERT_FRAMES: &[&[u8]] = &[b"\x70\x60\xe0\xc0\xc0\xc0\xc0\xc0\xc0\xc0\xc0\xc0\xc0\xc0\xc0\xc0\xc0\xe0\x70"];

pub static HEADBAND_VERT: CharPart = CharPart {
    sprite: Sprite {
        width: 4,
        height: 19,
        frames: HEADBAND_VERT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 9,
    speed: 1.0,
    extra_frames: 0,
};

/// The wide yawn (`AccessoryView::SideTilted`): the side band tipped back
/// with the head. Anchor: the forehead end of the band.
const HEADBAND_TILT_FRAMES: &[&[u8]] = &[
    b"\x60\x00\x00\xfc\x00\x00\xff\x00\x00\x1f\xe0\x00\x03\xf0\x00\x00\xfc\x00\x00\x3e\x00\x00\x1f\x80\x00\x07\xc0\x00\x01\xf8\x00\x00\xfe\x00\x00\x60\x00\x00\x30\x00\x00\x18\x00\x00\x08",
];

pub static HEADBAND_TILT: CharPart = CharPart {
    sprite: Sprite {
        width: 23,
        height: 15,
        frames: HEADBAND_TILT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 3,
    speed: 1.0,
    extra_frames: 0,
};

pub static HEADBAND: Accessory = Accessory {
    anchor: AccessoryAnchor::Headband,
    variants: &[
        over(AccessoryView::Side, &HEADBAND_SIDE),
        over(AccessoryView::Front, &HEADBAND_FRONT),
        over(AccessoryView::FrontFlipped, &HEADBAND_FRONT_FLIPPED),
        over(AccessoryView::Back, &HEADBAND_REAR),
        over(AccessoryView::BackSide, &HEADBAND_REAR_SIDE),
        over(AccessoryView::SideFlop, &HEADBAND_VERT),
        over(AccessoryView::SideTilted, &HEADBAND_TILT),
    ],
    charm: None,
};

// --- Collar ------------------------------------------------------------------
// Anchor: top-left of each drawing; `collar_mount` places it on the head.
// Solid, so no fill masks.

/// Side heads: from the throat up to the back of the neck. Anchored one
/// row down so the extra top pixel reaches up into the outline.
const COLLAR_SIDE_FRAMES: &[&[u8]] = &[b"\x00\x30\x00\x30\x00\x70\x01\xe0\x07\xc0\x3f\x00\xfc\x00\xe0\x00"];

pub static COLLAR_SIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 12,
        height: 8,
        frames: COLLAR_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

/// Face-on heads: a band across the neck, outline to outline.
const COLLAR_FRONT_FRAMES: &[&[u8]] = &[b"\xfe\xfe"];

pub static COLLAR_FRONT: CharPart = CharPart {
    sprite: Sprite {
        width: 7,
        height: 2,
        frames: COLLAR_FRONT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Wider face-on heads (squat): reaches the curls at both sides of the chin.
const COLLAR_FRONT_WIDE_FRAMES: &[&[u8]] = &[b"\xff\x80\xff\x80"];

pub static COLLAR_FRONT_WIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 9,
        height: 2,
        frames: COLLAR_FRONT_WIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Facing away: a band across the neck, outline to outline.
const COLLAR_BACK_FRAMES: &[&[u8]] = &[b"\xff\x80\xff\x80"];

pub static COLLAR_BACK: CharPart = CharPart {
    sprite: Sprite {
        width: 9,
        height: 2,
        frames: COLLAR_BACK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Three-quarter back (sitting_back.side).
const COLLAR_BACK_SIDE_FRAMES: &[&[u8]] = &[b"\x07\xe0\x3f\xe0\xff\x00\xf0\x00"];

pub static COLLAR_BACK_SIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 11,
        height: 4,
        frames: COLLAR_BACK_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Sick flop head: a short bar where the head meets the body.
const COLLAR_FLOP_FRAMES: &[&[u8]] = &[b"\xc0\xc0\xc0\xc0\xc0\xc0\xc0\xc0\xc0\xc0"];

pub static COLLAR_FLOP: CharPart = CharPart {
    sprite: Sprite {
        width: 2,
        height: 10,
        frames: COLLAR_FLOP_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Sleeping heads resting on the floor: along the side of the neck.
const COLLAR_LAY_FRAMES: &[&[u8]] = &[b"\xc0\xc0\xc0\x60\x60\x60\x60\x60\x60"];

pub static COLLAR_LAY: CharPart = CharPart {
    sprite: Sprite {
        width: 3,
        height: 9,
        frames: COLLAR_LAY_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Long-jawed side head (AIRPLANE2): a thinner diagonal.
const COLLAR_THIN_FRAMES: &[&[u8]] = &[b"\x00\xc0\x01\x80\x03\x00\x0e\x00\x1c\x00\xf8\x00"];

pub static COLLAR_THIN: CharPart = CharPart {
    sprite: Sprite {
        width: 10,
        height: 6,
        frames: COLLAR_THIN_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Leaning forward: up the back of the neck, curling forward at the chin.
const COLLAR_LEAN_FRAMES: &[&[u8]] = &[b"\x06\x06\x06\x06\x06\x06\x0e\x0c\x1c\x18\x38\xf0"];

pub static COLLAR_LEAN: CharPart = CharPart {
    sprite: Sprite {
        width: 7,
        height: 12,
        frames: COLLAR_LEAN_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Shared by the plain collar and the ones with a tag or bell. Side
/// drawings hang a charm off the bottom-left (the throat); face-on and the
/// sick flop hang it upright from the middle. No charm facing away,
/// leaning/kneading, or lying on the floor.
const COLLAR_VARIANTS: &[Variant] = &[
    hangs(AccessoryView::Side, &COLLAR_SIDE, -2, 7),
    hangs(AccessoryView::SideThin, &COLLAR_THIN, -2, 5),
    hangs(AccessoryView::Sulking, &COLLAR_THIN, -2, 5),
    hangs(AccessoryView::SideAngry, &COLLAR_SIDE, -2, 7),
    hangs(AccessoryView::Licking, &COLLAR_SIDE, -2, 7),
    hangs(AccessoryView::Walking, &COLLAR_SIDE, -2, 7),
    hangs(AccessoryView::LayingAngry, &COLLAR_SIDE, -2, 7),
    over(AccessoryView::Lean, &COLLAR_LEAN),
    hangs(AccessoryView::Front, &COLLAR_FRONT, 1, 1),
    hangs(AccessoryView::FrontFlipped, &COLLAR_FRONT_WIDE, 2, 1),
    hangs(AccessoryView::Wowed, &COLLAR_FRONT_WIDE, 2, 1),
    over(AccessoryView::Back, &COLLAR_BACK),
    over(AccessoryView::BackSide, &COLLAR_BACK_SIDE),
    hangs(AccessoryView::SideFlop, &COLLAR_FLOP, -1, 4),
    over(AccessoryView::Lay, &COLLAR_LAY),
];

pub static COLLAR: Accessory = Accessory {
    anchor: AccessoryAnchor::Collar,
    variants: COLLAR_VARIANTS,
    charm: None,
};

// --- Collar charms -------------------------------------------------------------

const CHARM_FILL_FRAMES: &[&[u8]] = &[b"\x70\xf8\xf8\x70"];

const TAG_FRAMES: &[&[u8]] = &[b"\x70\x88\x88\x70"];

pub static TAG: CharPart = CharPart {
    sprite: Sprite {
        width: 5,
        height: 4,
        frames: TAG_FRAMES,
        fill_frames: Some(CHARM_FILL_FRAMES),
    },
    anchor_x: 0,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Same outline as the tag, so it shares the tag's mask.
const BELL_FRAMES: &[&[u8]] = &[b"\x70\x88\xa8\x70"];

pub static BELL: CharPart = CharPart {
    sprite: Sprite {
        width: 5,
        height: 4,
        frames: BELL_FRAMES,
        fill_frames: Some(CHARM_FILL_FRAMES),
    },
    anchor_x: 0,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

pub static COLLAR_TAG: Accessory = Accessory {
    anchor: AccessoryAnchor::Collar,
    variants: COLLAR_VARIANTS,
    charm: Some(&TAG),
};

pub static COLLAR_BELL: Accessory = Accessory {
    anchor: AccessoryAnchor::Collar,
    variants: COLLAR_VARIANTS,
    charm: Some(&BELL),
};

// --- Bandana -----------------------------------------------------------------
// Rides the collar's mounts and per-pose collar settings, so it sits wherever
// the collar does. Each drawing's anchor is the pixel that lands on the
// collar's mount point. Solid, so no fill masks.

const BANDANA_SIDE_FRAMES: &[&[u8]] = &[b"\x00\x0c\x00\x1c\x00\x38\x01\xf0\x0f\xf0\x7f\xe0\x7f\xc0\x7f\xc0\x7f\x80\x7f\x00\x7e\x00\xf8\x00\xc0\x00"];
const BANDANA_FRONT_FRAMES: &[&[u8]] = &[b"\xf1\xe0\xff\xe0\xff\xe0\x7f\xc0\x3f\x80\x1f\x00\x0e\x00\x04\x00"];
const BANDANA_LAY_FRAMES: &[&[u8]] = &[b"\x40\x60\x30\x30\x30\x30\x30\x70\x70\xf0"];
const BANDANA_LEAN_FRAMES: &[&[u8]] = &[b"\x00\x0c\x00\x0c\x00\x0c\x00\x0c\x00\x0c\x00\x0c\x00\x1c\x00\x38\x00\x78\x00\xf0\x01\xf0\x1f\xe0\xff\xc0\x3f\x80\x07\x00"];
const BANDANA_SICK_FRAMES: &[&[u8]] = &[b"\x80\x80\xc0\xc0\xc0\xe0\xe0\xe0\xe0\xf0\xf0\xe0\xe0\xc0\x80"];
const BANDANA_REAR_FRAMES: &[&[u8]] = &[b"\xff\xf8\xff\xf8\x0d\x80\x1d\xc0\x18\xc0\x10\x40"];
const BANDANA_REAR_SIDE_FRAMES: &[&[u8]] = &[b"\x00\x06\x00\x00\x7f\x80\x07\xff\x00\x1f\xfd\x00\x3f\xc5\x00\x3f\x05\x00\x7e\x00\x00\x78\x00\x00\xe0\x00\x00\xc0\x00\x00\x80\x00\x00"];

/// Side heads (also licking).
pub static BANDANA_SIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 14,
        height: 13,
        frames: BANDANA_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 2,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Long-jawed side head: the thin collar's mount sits 2px right of where
/// the side collar's would; 1px lower like the other angry head.
pub static BANDANA_SIDE_THIN: CharPart = CharPart {
    sprite: Sprite {
        width: 14,
        height: 13,
        frames: BANDANA_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 4,
    anchor_y: -1,
    speed: 1.0,
    extra_frames: 0,
};

/// Angry side head (AIRPLANE): 1px lower than on the other side heads.
pub static BANDANA_SIDE_ANGRY: CharPart = CharPart {
    sprite: Sprite {
        width: 14,
        height: 13,
        frames: BANDANA_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 2,
    anchor_y: -1,
    speed: 1.0,
    extra_frames: 0,
};

/// Face-on heads, centred on the 7-wide collar band.
pub static BANDANA_FRONT: CharPart = CharPart {
    sprite: Sprite {
        width: 11,
        height: 8,
        frames: BANDANA_FRONT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 2,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Wider face-on head (squat), centred on the 9-wide collar band.
pub static BANDANA_FRONT_WIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 11,
        height: 8,
        frames: BANDANA_FRONT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 1,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Sleeping heads resting on the floor.
pub static BANDANA_LAY: CharPart = CharPart {
    sprite: Sprite {
        width: 4,
        height: 10,
        frames: BANDANA_LAY_FRAMES,
        fill_frames: None,
    },
    anchor_x: 1,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

/// Leaning forward and kneading.
pub static BANDANA_LEAN: CharPart = CharPart {
    sprite: Sprite {
        width: 14,
        height: 15,
        frames: BANDANA_LEAN_FRAMES,
        fill_frames: None,
    },
    anchor_x: 7,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Sick flop head.
pub static BANDANA_SICK: CharPart = CharPart {
    sprite: Sprite {
        width: 4,
        height: 15,
        frames: BANDANA_SICK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Facing away: knot at the back, centred on the collar band.
pub static BANDANA_REAR: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 6,
        frames: BANDANA_REAR_FRAMES,
        fill_frames: None,
    },
    anchor_x: 2,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Three-quarter back (sitting_back.side).
pub static BANDANA_REAR_SIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 11,
        frames: BANDANA_REAR_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 4,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

pub static BANDANA: Accessory = Accessory {
    anchor: AccessoryAnchor::Collar,
    variants: &[
        over(AccessoryView::Side, &BANDANA_SIDE),
        over(AccessoryView::SideThin, &BANDANA_SIDE_THIN),
        over(AccessoryView::Sulking, &BANDANA_SIDE_THIN),
        over(AccessoryView::SideAngry, &BANDANA_SIDE_ANGRY),
        over(AccessoryView::Licking, &BANDANA_SIDE),
        over(AccessoryView::Walking, &BANDANA_SIDE),
        over(AccessoryView::LayingAngry, &BANDANA_SIDE_ANGRY),
        over(AccessoryView::Lean, &BANDANA_LEAN),
        over(AccessoryView::Front, &BANDANA_FRONT),
        over(AccessoryView::FrontFlipped, &BANDANA_FRONT_WIDE),
        over(AccessoryView::Wowed, &BANDANA_FRONT_WIDE),
        over(AccessoryView::Back, &BANDANA_REAR),
        over(AccessoryView::BackSide, &BANDANA_REAR_SIDE),
        over(AccessoryView::SideFlop, &BANDANA_SICK),
        over(AccessoryView::Lay, &BANDANA_LAY),
    ],
    charm: None,
};

// --- Scarf -------------------------------------------------------------------
// Rides the collar's mounts and per-pose collar settings, like the bandana.
// Each drawing's anchor is the pixel that lands on the collar's mount point.
// Solid, so no fill masks.

const SCARF_SIDE_FRAMES: &[&[u8]] = &[b"\x00\x01\x00\x03\x00\x03\x00\x07\x00\x0f\x00\x3e\x01\xfc\x1f\xf8\x1f\xf0\x3f\xf0\x3e\x70\x3c\x70\x7c\xf0\x78\xf0\xf8\xc0\x30\x00"];
const SCARF_REAR_FRAMES: &[&[u8]] = &[b"\x1f\xf0\x7f\xfc\xff\xfe\xff\xfe\xc0\x06\x80\x02"];
const SCARF_REAR_SIDE_FRAMES: &[&[u8]] = &[b"\x00\x1f\x80\x01\xff\xe0\x07\xff\xf0\x07\xff\xf0\x0f\x00\x30\x0c\x00\x10\x18\x00\x00\x18\x00\x00\x38\x00\x00\x78\x00\x00\xf8\x00\x00\x38\x00\x00"];
const SCARF_FRONT_FRAMES: &[&[u8]] = &[b"\x7f\xf0\x7f\xf0\xff\xf8\xff\xf8\x3d\xe0\x3d\xe0\x3d\xe0\x39\xe0\x78\xe0\x78\x60\x78\x00\x70\x00"];
const SCARF_LAY_FRAMES: &[&[u8]] = &[b"\x60\xf0\x78\x78\x78\x78\x78\x78\xf0\xe0"];
const SCARF_LEAN_FRAMES: &[&[u8]] = &[b"\x00\x18\x00\x1e\x00\x1e\x00\x1e\x00\x1e\x00\x1e\x00\x1e\x00\x3e\x00\x3e\x00\x3c\x00\x3c\x00\xfc\x03\xf8\x7f\xe0\x7c\x00\x7c\x00\xf8\x00\xe0\x00"];
const SCARF_LICKING_FRAMES: &[&[u8]] = &[b"\x00\x0e\x00\x0e\x00\x1c\x00\x1c\x00\x1c\x00\x38\x00\xf8\x7f\xf0\x7f\xe0\x7f\x80\x7f\x80\x77\x00\x77\x00\xe3\x00"];
const SCARF_SICK_FRAMES: &[&[u8]] = &[b"\xf0\x00\xf0\x00\xff\x80\x7f\x80\x7e\x00\x38\x00\x38\x00\x38\x00\x7e\x00\x7f\x00\x77\x80\x63\x80\x63\x80"];

/// Side heads.
pub static SCARF_SIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 16,
        height: 16,
        frames: SCARF_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 3,
    anchor_y: 3,
    speed: 1.0,
    extra_frames: 0,
};

/// Long-jawed side head: 1px left of the thin collar's mount, 1px lower.
pub static SCARF_SIDE_THIN: CharPart = CharPart {
    sprite: Sprite {
        width: 16,
        height: 16,
        frames: SCARF_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 2,
    speed: 1.0,
    extra_frames: 0,
};

/// Angry side head (AIRPLANE): 2px lower than on the other side heads.
pub static SCARF_SIDE_ANGRY: CharPart = CharPart {
    sprite: Sprite {
        width: 16,
        height: 16,
        frames: SCARF_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 3,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

/// Walking and running: 1px lower and 2px left of the other side poses, so
/// the top overlaps the head.
pub static SCARF_SIDE_WALKING: CharPart = CharPart {
    sprite: Sprite {
        width: 16,
        height: 16,
        frames: SCARF_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 5,
    anchor_y: 2,
    speed: 1.0,
    extra_frames: 0,
};

/// Laying angry and annoyed: 1px lower and 1px left of the angry head's.
pub static SCARF_SIDE_LAYING_ANGRY: CharPart = CharPart {
    sprite: Sprite {
        width: 16,
        height: 16,
        frames: SCARF_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 4,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Licking poses: the neck bent down to the paw.
pub static SCARF_LICKING: CharPart = CharPart {
    sprite: Sprite {
        width: 15,
        height: 14,
        frames: SCARF_LICKING_FRAMES,
        fill_frames: None,
    },
    anchor_x: 3,
    anchor_y: 2,
    speed: 1.0,
    extra_frames: 0,
};

/// Leaning forward and kneading.
pub static SCARF_LEAN: CharPart = CharPart {
    sprite: Sprite {
        width: 15,
        height: 18,
        frames: SCARF_LEAN_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 2,
    speed: 1.0,
    extra_frames: 0,
};

/// Face-on heads, centred on the 7-wide collar band.
pub static SCARF_FRONT: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 12,
        frames: SCARF_FRONT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 3,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Wider face-on head (squat), centred on the 9-wide collar band.
pub static SCARF_FRONT_WIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 12,
        frames: SCARF_FRONT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 2,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Facing away, centred on the collar band.
pub static SCARF_REAR: CharPart = CharPart {
    sprite: Sprite {
        width: 15,
        height: 6,
        frames: SCARF_REAR_FRAMES,
        fill_frames: None,
    },
    anchor_x: 3,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

/// Three-quarter back (sitting_back.side).
pub static SCARF_REAR_SIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 20,
        height: 12,
        frames: SCARF_REAR_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Sick flop head.
pub static SCARF_SICK: CharPart = CharPart {
    sprite: Sprite {
        width: 9,
        height: 13,
        frames: SCARF_SICK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 1,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

/// Sleeping heads resting on the floor.
pub static SCARF_LAY: CharPart = CharPart {
    sprite: Sprite {
        width: 5,
        height: 10,
        frames: SCARF_LAY_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

pub static SCARF: Accessory = Accessory {
    anchor: AccessoryAnchor::Collar,
    variants: &[
        over(AccessoryView::Side, &SCARF_SIDE),
        over(AccessoryView::SideThin, &SCARF_SIDE_THIN),
        over(AccessoryView::Sulking, &SCARF_SIDE_THIN),
        over(AccessoryView::SideAngry, &SCARF_SIDE_ANGRY),
        over(AccessoryView::Licking, &SCARF_LICKING),
        over(AccessoryView::Walking, &SCARF_SIDE_WALKING),
        over(AccessoryView::LayingAngry, &SCARF_SIDE_LAYING_ANGRY),
        over(AccessoryView::Lean, &SCARF_LEAN),
        over(AccessoryView::Front, &SCARF_FRONT),
        over(AccessoryView::FrontFlipped, &SCARF_FRONT_WIDE),
        over(AccessoryView::Wowed, &SCARF_FRONT_WIDE),
        over(AccessoryView::Back, &SCARF_REAR),
        over(AccessoryView::BackSide, &SCARF_REAR_SIDE),
        over(AccessoryView::SideFlop, &SCARF_SICK),
        over(AccessoryView::Lay, &SCARF_LAY),
    ],
    charm: None,
};

// --- Cape --------------------------------------------------------------------
// A bandana worn backwards. Rides the collar's mounts, with its own per-pose
// setting (`Pose::cape`) since the drawing follows the body: upright poses
// take the sitting drawing. Each drawing's anchor is the pixel that lands on
// the collar's mount point. Solid, so no fill masks.

const CAPE_SIDE_FRAMES: &[&[u8]] = &[b"\x00\x00\xff\x80\x00\x01\xff\x80\x00\x03\xfe\x00\x00\x07\xf8\x00\x00\x1f\xc0\x00\x00\x7f\x00\x00\x01\xf8\x00\x00\x0f\xc0\x00\x00\x7e\x00\x00\x00\x6e\x00\x00\x00\xee\x00\x00\x00\xc3\x00\x00\x00\x81\x00\x00\x00\x80\x00\x00\x00"];
const CAPE_REAR_FRAMES: &[&[u8]] = &[b"\xe0\xe0\xff\xe0\x7f\xc0\x7f\xc0\x3f\x80\x1f\x80\x1f\x00\x0e\x00\x0e\x00\x04\x00"];
const CAPE_REAR_SIDE_FRAMES: &[&[u8]] = &[b"\x01\xf8\x07\xf8\x1f\xfc\xff\xfc\x3f\xfe\x0f\xfe\x03\xfe\x00\xfe\x00\x3e\x00\x0e"];
const CAPE_FRONT_FRAMES: &[&[u8]] = &[b"\x80\x80\xe3\x80\xff\x80\x7f\x00\x36\x00\x22\x00\x22\x00"];
const CAPE_LAY_FRAMES: &[&[u8]] = &[b"\x00\x60\x01\xe0\x07\xc0\x1f\xc0\x7f\x80\x7f\x80\x7f\x80\x3f\x00\x3f\x00\x3e\x00\x3e\x00\x7c\x00\x70\x00\xc0\x00"];
const CAPE_LEAN_FRAMES: &[&[u8]] = &[b"\x00\x18\x00\x78\x01\xf0\x07\xf0\x0f\xe0\x0f\xe0\x0f\xc0\x0f\xc0\x0f\x80\x1f\x80\x1f\x00\x3f\x00\x3e\x00\x78\x00\xe0\x00\x80\x00"];
const CAPE_LICKING_FRAMES: &[&[u8]] = &[b"\x00\x30\x00\x00\x3c\x00\x00\x7e\x00\x00\xff\x80\x03\xff\xe0\x0f\xff\xf0\x3f\xc0\x00\xfc\x00\x00\xf8\x00\x00\xd8\x00\x00\x88\x00\x00\x88\x00\x00"];
const CAPE_SICK_FRAMES: &[&[u8]] = &[b"\x20\x60\xe0\x60\x60\x60\x70\x70\x78\x6c\x64\xe0\xf0\xf0"];
const CAPE_SITTING_FRAMES: &[&[u8]] = &[b"\x00\x04\x00\x00\x1e\x00\x00\x7f\x00\x01\xff\x80\x0f\xff\xe0\x7e\x0f\xf0\x6e\x00\xf8\xee\x00\x0c\xc3\x00\x00\x81\x00\x00\x80\x00\x00"];

/// Side heads on level-backed bodies: standing, walking, laying.
pub static CAPE_SIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 25,
        height: 14,
        frames: CAPE_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 4,
    anchor_y: 3,
    speed: 1.0,
    extra_frames: 0,
};

/// Long-jawed side head: 2px right like the thin collar, 2px lower.
pub static CAPE_SIDE_THIN: CharPart = CharPart {
    sprite: Sprite {
        width: 25,
        height: 14,
        frames: CAPE_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 6,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

/// Angry side head (AIRPLANE): 2px lower.
pub static CAPE_SIDE_ANGRY: CharPart = CharPart {
    sprite: Sprite {
        width: 25,
        height: 14,
        frames: CAPE_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 4,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

/// Sitting upright: sitting, begging, pawing.
pub static CAPE_SITTING: CharPart = CharPart {
    sprite: Sprite {
        width: 22,
        height: 11,
        frames: CAPE_SITTING_FRAMES,
        fill_frames: None,
    },
    anchor_x: 3,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Licking poses.
pub static CAPE_LICKING: CharPart = CharPart {
    sprite: Sprite {
        width: 20,
        height: 12,
        frames: CAPE_LICKING_FRAMES,
        fill_frames: None,
    },
    anchor_x: 2,
    anchor_y: 2,
    speed: 1.0,
    extra_frames: 0,
};

/// Leaning forward and kneading.
pub static CAPE_LEAN: CharPart = CharPart {
    sprite: Sprite {
        width: 13,
        height: 16,
        frames: CAPE_LEAN_FRAMES,
        fill_frames: None,
    },
    anchor_x: -1,
    anchor_y: 5,
    speed: 1.0,
    extra_frames: 0,
};

/// Face-on heads: the ties either side of the 7-wide collar band.
pub static CAPE_FRONT: CharPart = CharPart {
    sprite: Sprite {
        width: 9,
        height: 7,
        frames: CAPE_FRONT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 1,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Wider face-on head (squat), on the 9-wide collar band.
pub static CAPE_FRONT_WIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 9,
        height: 7,
        frames: CAPE_FRONT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Facing away, centred on the collar band.
pub static CAPE_REAR: CharPart = CharPart {
    sprite: Sprite {
        width: 11,
        height: 10,
        frames: CAPE_REAR_FRAMES,
        fill_frames: None,
    },
    anchor_x: 1,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Three-quarter back (sitting_back.side).
pub static CAPE_REAR_SIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 15,
        height: 10,
        frames: CAPE_REAR_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 1,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Sick flop head.
pub static CAPE_SICK: CharPart = CharPart {
    sprite: Sprite {
        width: 6,
        height: 14,
        frames: CAPE_SICK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 1,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

/// Sleeping heads resting on the floor, and the sulking poses (set per pose).
pub static CAPE_LAY: CharPart = CharPart {
    sprite: Sprite {
        width: 11,
        height: 14,
        frames: CAPE_LAY_FRAMES,
        fill_frames: None,
    },
    anchor_x: 1,
    anchor_y: 5,
    speed: 1.0,
    extra_frames: 0,
};

const CAPE_WOWED_CHIN_FRAMES: &[&[u8]] = &[b"\xc0\x60\xff\xe0\x7b\xc0\x71\xc0\x60\xc0\x40\x40"];
const CAPE_WOWED_BACK_FRAMES: &[&[u8]] = &[b"\x3f\x3e\x7c\x7c\xf8\xf0\xe0\xe0\xc0\x80"];

/// Wowed (set per pose): the knot under the chin, centred on the head. Paired with [`CAPE_WOWED_BACK`].
pub static CAPE_WOWED_CHIN: CharPart = CharPart {
    sprite: Sprite {
        width: 11,
        height: 6,
        frames: CAPE_WOWED_CHIN_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

/// Wowed: the cape over the shoulder behind the head. Placed by the chin
/// piece's variant, so its anchor is unused.
pub static CAPE_WOWED_BACK: CharPart = CharPart {
    sprite: Sprite {
        width: 8,
        height: 10,
        frames: CAPE_WOWED_BACK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

pub static CAPE: Accessory = Accessory {
    anchor: AccessoryAnchor::Cape,
    variants: &[
        over(AccessoryView::Side, &CAPE_SIDE),
        over(AccessoryView::SideThin, &CAPE_SIDE_THIN),
        over(AccessoryView::SideAngry, &CAPE_SIDE_ANGRY),
        over(AccessoryView::LayingAngry, &CAPE_SIDE_ANGRY),
        over(AccessoryView::Walking, &CAPE_SIDE),
        over(AccessoryView::Sitting, &CAPE_SITTING),
        over(AccessoryView::Licking, &CAPE_LICKING),
        over(AccessoryView::Lean, &CAPE_LEAN),
        over(AccessoryView::Front, &CAPE_FRONT),
        over(AccessoryView::FrontFlipped, &CAPE_FRONT_WIDE),
        pair(AccessoryView::Wowed, &CAPE_WOWED_CHIN, &CAPE_WOWED_BACK, 16, -16),
        over(AccessoryView::Back, &CAPE_REAR),
        over(AccessoryView::BackSide, &CAPE_REAR_SIDE),
        over(AccessoryView::SideFlop, &CAPE_SICK),
        over(AccessoryView::Lay, &CAPE_LAY),
    ],
    charm: None,
};

// --- Visor -------------------------------------------------------------------
// Rides the headband's mounts. Each drawing's anchor is the pixel that lands
// on the headband's mount point. Solid, so no fill masks.

const VISOR_SIDE_FRAMES: &[&[u8]] = &[b"\x00\x10\x00\x00\x00\x7c\x00\x00\x00\xff\x00\x00\x01\xff\xc0\x00\xff\xff\xf8\x00\x1f\xff\xff\x80"];
const VISOR_REAR_FRAMES: &[&[u8]] = &[b"\x80\x00\x00\x20\xe0\x00\x00\xe0"];
const VISOR_FRONT_FRAMES: &[&[u8]] = &[b"\x07\xff\xfc\x00\x1f\xff\xff\x00\xff\xff\xff\xe0\xff\xff\xff\xe0"];
const VISOR_SICK_FRAMES: &[&[u8]] = &[b"\x10\x10\x10\x10\x30\x30\x30\x30\x30\x30\x70\x70\x70\xf0\xf0\xf0\xf0\xf0\xf0\xf0\x70\x70\x30\x30\x10"];
const VISOR_REAR_SIDE_FRAMES: &[&[u8]] = &[b"\x00\xc0\x00\x01\xe0\x00\x07\xf0\x00\xff\xf8\x00\x1f\xff\x80"];

/// Side heads: brim forward.
pub static VISOR_SIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 25,
        height: 6,
        frames: VISOR_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 4,
    speed: 1.0,
    extra_frames: 0,
};

/// Face-on heads.
pub static VISOR_FRONT: CharPart = CharPart {
    sprite: Sprite {
        width: 27,
        height: 4,
        frames: VISOR_FRONT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 2,
    anchor_y: 2,
    speed: 1.0,
    extra_frames: 0,
};

/// Wider face-on heads (squat, sleeping).
pub static VISOR_FRONT_WIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 27,
        height: 4,
        frames: VISOR_FRONT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 1,
    anchor_y: 2,
    speed: 1.0,
    extra_frames: 0,
};

/// Facing away: only the strap ends show past the head.
pub static VISOR_REAR: CharPart = CharPart {
    sprite: Sprite {
        width: 27,
        height: 2,
        frames: VISOR_REAR_FRAMES,
        fill_frames: None,
    },
    anchor_x: 1,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Three-quarter back (sitting_back.side).
pub static VISOR_REAR_SIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 17,
        height: 5,
        frames: VISOR_REAR_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 8,
    anchor_y: 3,
    speed: 1.0,
    extra_frames: 0,
};

/// Sick flop head.
pub static VISOR_SICK: CharPart = CharPart {
    sprite: Sprite {
        width: 4,
        height: 25,
        frames: VISOR_SICK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 1,
    anchor_y: 15,
    speed: 1.0,
    extra_frames: 0,
};

/// The wide yawn (`AccessoryView::SideTilted`): tipped back with the head,
/// brim pointing up.
const VISOR_TILT_FRAMES: &[&[u8]] = &[b"\xe0\x00\x00\x78\xf0\x00\x3f\xf8\x00\x1f\xf8\x00\x0f\xfc\x00\x03\xfe\x00\x00\x7f\x00\x00\x1f\x80\x00\x0f\xc0\x00\x03\xe0\x00\x01\xf0\x00\x00\x78\x00\x00\x1e\x00\x00\x0e"];

pub static VISOR_TILT: CharPart = CharPart {
    sprite: Sprite {
        width: 23,
        height: 14,
        frames: VISOR_TILT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 2,
    anchor_y: 5,
    speed: 1.0,
    extra_frames: 0,
};

pub static VISOR: Accessory = Accessory {
    anchor: AccessoryAnchor::Headband,
    variants: &[
        over(AccessoryView::Side, &VISOR_SIDE),
        over(AccessoryView::Front, &VISOR_FRONT),
        over(AccessoryView::FrontFlipped, &VISOR_FRONT_WIDE),
        over(AccessoryView::Back, &VISOR_REAR),
        over(AccessoryView::BackSide, &VISOR_REAR_SIDE),
        over(AccessoryView::SideFlop, &VISOR_SICK),
        over(AccessoryView::SideTilted, &VISOR_TILT),
    ],
    charm: None,
};

// --- Tie --------------------------------------------------------------------
// Rides the collar's mounts and per-pose collar settings, like the scarf.
// Each drawing's anchor is the pixel that lands on the collar's mount point.
// Solid, so no fill masks.

const TIE_SIDE_FRAMES: &[&[u8]] = &[b"\x00\x30\x00\xd0\x03\x20\xfc\x40\x4e\x80\x2d\x00\x1c\x00\x0e\x00\x0e\x00\x0e\x00\x0e\x00\x0e\x00\x04\x00"];
const TIE_SIDE_TALL_FRAMES: &[&[u8]] = &[b"\x00\x04\x00\x0c\x00\x3c\x00\xc8\x03\x10\xfc\x20\x4e\xc0\x2d\x00\x1c\x00\x0e\x00\x0e\x00\x0e\x00\x0e\x00\x0e\x00\x04\x00"];
const TIE_SULKING_FRAMES: &[&[u8]] = &[b"\x04\x0c\x0c\x14\x24\x4c\x70\xc0"];
const TIE_REAR_FRAMES: &[&[u8]] = &[b"\xff\xfe\x00\x00\x3f\xf8"];
const TIE_REAR_SIDE_FRAMES: &[&[u8]] = &[b"\x03\xf0\x3c\x30\xc3\xc0\xbc\x00\xc0\x00"];
const TIE_FRONT_FRAMES: &[&[u8]] = &[b"\xf7\x80\x94\x80\xaa\x80\x5d\x00\x1c\x00\x1c\x00\x3e\x00\x3e\x00\x3e\x00\x1c\x00\x08\x00"];
const TIE_LAY_FRAMES: &[&[u8]] = &[b"\x80\x80\xc0\xc0\x60\x50\x50\x48\x90\x60"];
const TIE_LEAN_FRAMES: &[&[u8]] = &[b"\x02\x02\x02\x03\x03\x03\x05\x05\x09\x32\xc4\x38"];
const TIE_LICKING_FRAMES: &[&[u8]] = &[b"\x00\x30\x00\xe0\x01\x40\x02\x40\x0c\x80\x10\x80\x20\x80\x39\x00\x77\x00\x70\x00\x70\x00\x78\x00\xf8\x00\xf0\x00\x70\x00\x20\x00"];
const TIE_SICK_FRAMES: &[&[u8]] = &[b"\xc0\xa0\xa0\x90\xa0\xc0\xe0\xe0\x70\x78\x3c\x1c\x1e\x0e"];
const TIE_WOWED_FRAMES: &[&[u8]] = &[b"\xff\x80\x1e\x00\x0f\x80\x0f\xc0\x0f\xe0\x07\xe0\x03\xe0"];

/// Side heads: knot under the chin, hanging down the chest.
pub static TIE_SIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 12,
        height: 13,
        frames: TIE_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 1,
    anchor_y: -1,
    speed: 1.0,
    extra_frames: 0,
};

/// Long-jawed side head (AIRPLANE2): the taller drawing, so the strap
/// reaches the back of the head.
pub static TIE_SIDE_THIN: CharPart = CharPart {
    sprite: Sprite {
        width: 14,
        height: 15,
        frames: TIE_SIDE_TALL_FRAMES,
        fill_frames: None,
    },
    anchor_x: 4,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Angry side head (AIRPLANE), and laying angry and annoyed: the taller
/// drawing, so the strap reaches the neck line. The tip rests on the floor
/// when laying.
pub static TIE_SIDE_ANGRY: CharPart = CharPart {
    sprite: Sprite {
        width: 14,
        height: 15,
        frames: TIE_SIDE_TALL_FRAMES,
        fill_frames: None,
    },
    anchor_x: 2,
    anchor_y: -1,
    speed: 1.0,
    extra_frames: 0,
};

/// Walking and running: the taller drawing, the band in line with the
/// chin and the strap up to the back of the neck.
pub static TIE_SIDE_WALKING: CharPart = CharPart {
    sprite: Sprite {
        width: 14,
        height: 15,
        frames: TIE_SIDE_TALL_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

/// Laying sulking (set per pose): the chin is near the floor, so only the
/// strap and knot show, the knot in line with the chin.
pub static TIE_SULKING: CharPart = CharPart {
    sprite: Sprite {
        width: 6,
        height: 8,
        frames: TIE_SULKING_FRAMES,
        fill_frames: None,
    },
    anchor_x: -3,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

/// Licking poses: the neck bent down to the paw.
pub static TIE_LICKING: CharPart = CharPart {
    sprite: Sprite {
        width: 12,
        height: 16,
        frames: TIE_LICKING_FRAMES,
        fill_frames: None,
    },
    anchor_x: 1,
    anchor_y: 2,
    speed: 1.0,
    extra_frames: 0,
};

/// Leaning forward and kneading.
pub static TIE_LEAN: CharPart = CharPart {
    sprite: Sprite {
        width: 8,
        height: 12,
        frames: TIE_LEAN_FRAMES,
        fill_frames: None,
    },
    anchor_x: 1,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Face-on heads, centred on the 7-wide collar band.
pub static TIE_FRONT: CharPart = CharPart {
    sprite: Sprite {
        width: 9,
        height: 11,
        frames: TIE_FRONT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 1,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Wider face-on head (squat, yelling), centred on the 9-wide collar band.
pub static TIE_FRONT_WIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 9,
        height: 11,
        frames: TIE_FRONT_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Wowed (set per pose): lying flat between the paws.
pub static TIE_WOWED: CharPart = CharPart {
    sprite: Sprite {
        width: 11,
        height: 7,
        frames: TIE_WOWED_FRAMES,
        fill_frames: None,
    },
    anchor_x: -1,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Facing away: the strap across the neck gap and the back.
pub static TIE_REAR: CharPart = CharPart {
    sprite: Sprite {
        width: 15,
        height: 3,
        frames: TIE_REAR_FRAMES,
        fill_frames: None,
    },
    anchor_x: 2,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

/// Three-quarter back (sitting_back.side).
pub static TIE_REAR_SIDE: CharPart = CharPart {
    sprite: Sprite {
        width: 12,
        height: 5,
        frames: TIE_REAR_SIDE_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Sick flop head.
pub static TIE_SICK: CharPart = CharPart {
    sprite: Sprite {
        width: 7,
        height: 14,
        frames: TIE_SICK_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 0,
    speed: 1.0,
    extra_frames: 0,
};

/// Sleeping heads resting on the floor.
pub static TIE_LAY: CharPart = CharPart {
    sprite: Sprite {
        width: 5,
        height: 10,
        frames: TIE_LAY_FRAMES,
        fill_frames: None,
    },
    anchor_x: 0,
    anchor_y: 1,
    speed: 1.0,
    extra_frames: 0,
};

pub static TIE: Accessory = Accessory {
    anchor: AccessoryAnchor::Collar,
    variants: &[
        over(AccessoryView::Side, &TIE_SIDE),
        over(AccessoryView::SideThin, &TIE_SIDE_THIN),
        over(AccessoryView::SideAngry, &TIE_SIDE_ANGRY),
        over(AccessoryView::Licking, &TIE_LICKING),
        over(AccessoryView::Walking, &TIE_SIDE_WALKING),
        over(AccessoryView::LayingAngry, &TIE_SIDE_ANGRY),
        over(AccessoryView::Sulking, &TIE_SULKING),
        over(AccessoryView::Lean, &TIE_LEAN),
        over(AccessoryView::Front, &TIE_FRONT),
        over(AccessoryView::FrontFlipped, &TIE_FRONT_WIDE),
        over(AccessoryView::Wowed, &TIE_WOWED),
        over(AccessoryView::Back, &TIE_REAR),
        over(AccessoryView::BackSide, &TIE_REAR_SIDE),
        over(AccessoryView::SideFlop, &TIE_SICK),
        over(AccessoryView::Lay, &TIE_LAY),
    ],
    charm: None,
};
