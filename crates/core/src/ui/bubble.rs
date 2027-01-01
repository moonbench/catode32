use embedded_graphics::prelude::Point;
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::behavior::PlayerView;
use crate::render::{Renderer, Sprite, SpriteOpts};

/// Speech bubble frame sprite (17x17). One frame, no fill layer.
const SPEECH_BUBBLE_FRAMES: &[&[u8]] = &[
    b"\x3f\xfe\x00\x7f\xff\x00\xff\xff\x80\xff\xff\x80\xff\xff\x80\xff\xff\x80\xff\xff\x80\xff\xff\x80\xff\xff\x80\xff\xff\x80\xff\xff\x80\x7f\xff\x00\x3f\xfe\x00\x0f\xfc\x00\x00\xfe\x00\x00\x1f\x00\x00\x07\x80",
];

pub const SPEECH_BUBBLE: Sprite = Sprite {
    width: 17,
    height: 17,
    frames: SPEECH_BUBBLE_FRAMES,
    fill_frames: None,
};

/// Thought bubble (27x21), its trailing dots at the bottom left.
const THOUGHT_BUBBLE_FRAMES: &[&[u8]] = &[
    b"\x00\x00\x3f\x00\x00\xf1\xff\x80\x01\xff\xff\xc0\x03\xff\xff\xc0\x03\xff\xff\xc0\x07\xff\xff\x80\x07\xff\xff\x80\x03\xff\xff\x80\x03\xff\xff\xc0\x01\xff\xff\xc0\x01\xff\xff\xe0\x03\xff\xff\xe0\x03\xff\xff\xe0\x01\xff\xff\xc0\x0c\xff\xff\x80\x1e\x1f\xff\x00\x1e\x00\x3c\x00\x0c\x00\x00\x00\x60\x00\x00\x00\xf0\x00\x00\x00\x60\x00\x00\x00",
];

const THOUGHT_BUBBLE: Sprite = Sprite {
    width: 27,
    height: 21,
    frames: THOUGHT_BUBBLE_FRAMES,
    fill_frames: None,
};
/// Blacked out behind the thought bubble, to stand out from what's behind it:
/// a pixel bigger than it on every side.
const THOUGHT_BUBBLE_MASK: &[u8] = b"\x00\x00\x3f\xc0\x00\xfd\xff\xe0\x01\xff\xff\xf0\x03\xff\xff\xf0\x03\xff\xff\xf0\x07\xff\xff\xf0\x07\xff\xff\xf0\x07\xff\xff\xe0\x07\xff\xff\xf0\x03\xff\xff\xf0\x03\xff\xff\xf8\x03\xff\xff\xf8\x03\xff\xff\xf8\x03\xff\xff\xf8\x0f\xff\xff\xf8\x1f\xff\xff\xf0\x1f\xff\xff\xe0\x1f\x9f\xff\xc0\x7f\x80\x3f\x00\xff\x00\x00\x00\xfc\x00\x00\x00\xfc\x00\x00\x00\x78\x00\x00\x00";

/// 9x9 content sprites drawn inside the bubble, inverted.
pub const BUBBLE_W: u16 = 9;
pub const BUBBLE_H: u16 = 9;

const HEART: &[u8] =
    b"\x36\x00\x7f\x00\xff\x80\xff\x80\xff\x80\x7f\x00\x3e\x00\x1c\x00\x08\x00";
const QUESTION: &[u8] =
    b"\x3e\x00\x7f\x00\x73\x00\x67\x00\x0e\x00\x1c\x00\x00\x00\x1c\x00\x1c\x00";
const EXCLAIM: &[u8] =
    b"\x1c\x00\x3c\x00\x3c\x00\x3c\x00\x3c\x00\x18\x00\x00\x00\x0c\x00\x0c\x00";
const NOTE: &[u8] = b"\x0c\x00\x0e\x00\x0b\x00\x08\x00\x08\x00\x08\x00\x38\x00\x78\x00\x30\x00";
const STAR: &[u8] = b"\x08\x00\x1c\x00\x1c\x00\xff\x80\x7f\x00\x3e\x00\x3e\x00\x63\x00\x41\x00";
const HUNGER: &[u8] =
    b"\x10\x80\x7d\x80\xfd\x00\xbf\x00\xff\x00\xff\x00\x7d\x80\x38\x80\x04\x00";
const DISCOMFORT: &[u8] =
    b"\x00\x00\x30\x00\x78\x00\x7e\x00\xff\x80\xff\x80\xff\x00\x76\x00\x00\x00";
const MINICAT: &[u8] =
    b"\x08\x80\x8f\x80\x8a\x80\x8f\x80\xff\x00\xfe\x00\xfe\x00\xaa\x00\xaa\x00";
const MINIGAME: &[u8] =
    b"\x7f\x00\x41\x00\x5d\x00\x5d\x00\x41\x00\x45\x00\x51\x00\x41\x00\x7e\x00";
const HOME: &[u8] = b"\x1c\x00\x3e\x00\x7f\x00\xff\x80\x41\x00\x55\x00\x51\x00\x51\x00\x7f\x00";
const HOT: &[u8] = b"\x08\x00\x41\x00\x1c\x00\x3e\x00\xbe\x80\x3e\x00\x1c\x00\x41\x00\x08\x00";
const WET: &[u8] = b"\x08\x00\x1c\x00\x3e\x00\x3e\x00\x7f\x00\x6f\x00\x55\x00\x2a\x00\x1c\x00";
/// A shooting star: a sparkling head low left, its trail up to the right.
const METEOR: &[u8] = b"\x00\x80\x01\x00\x02\x00\x04\x00\x28\x00\x70\x00\xf8\x00\x70\x00\x20\x00";
const COLD: &[u8] = b"\x1c\x00\xc9\x80\xeb\x80\x3e\x00\x08\x00\x3e\x00\xeb\x80\xc9\x80\x1c\x00";
/// A light bulb: an idea, something worked out. Placeholder art.
const IDEA: &[u8] = b"\x3e\x00\x7f\x00\xff\x80\xff\x80\x7f\x00\x3e\x00\x1c\x00\x00\x00\x1c\x00";

// What the cat may have on its mind (`Sense::icon`). Placeholder art.
/// A hairbow: something pretty to wear.
const BOW: &[u8] = b"\xc1\x80\xe3\x80\xf7\x80\xff\x80\xf7\x80\xeb\x80\xd5\x80\x36\x00\x63\x00";
/// A scarf: something cozy.
const SCARF: &[u8] = b"\x00\x00\x7f\x00\xff\x80\x7f\x00\x07\x00\x07\x00\x07\x00\x07\x00\x05\x00";
/// A bowtie: dressed up.
const BOWTIE: &[u8] = b"\x00\x00\xc1\x80\xe3\x80\xf7\x80\xf7\x80\xf7\x80\xe3\x80\xc1\x80\x00\x00";
/// Outdoors.
const TREE: &[u8] = b"\x1c\x00\x3e\x00\x7f\x00\xff\x80\x7f\x00\x1c\x00\x08\x00\x08\x00\x3e\x00";
/// The kitchen and the other working rooms.
const POT: &[u8] = b"\x22\x00\x11\x00\x22\x00\x00\x00\xff\x80\x7f\x00\x7f\x00\x7f\x00\x3e\x00";
/// A palm: away on a trip.
const PALM: &[u8] = b"\x63\x00\xf7\x80\x9c\x80\x3e\x00\x6b\x00\x49\x00\x0c\x00\x0c\x00\x7f\x00";
/// The sun on the horizon.
const LOW_SUN: &[u8] = b"\x08\x00\x41\x00\x1c\x00\x3e\x00\xbe\x80\x3e\x00\xff\x80\x00\x00\x3e\x00";
/// Night.
const CRESCENT: &[u8] = b"\x1c\x00\x70\x00\x60\x00\xe0\x00\xe0\x00\xe0\x80\x71\x80\x7f\x00\x1c\x00";
/// Spring.
const FLOWER: &[u8] = b"\x1c\x00\x6b\x00\x7f\x00\x6b\x00\x1c\x00\x08\x00\x6b\x00\x3e\x00\x08\x00";
/// Autumn.
const LEAF: &[u8] = b"\x03\x80\x1f\x00\x3d\x00\x7b\x00\x77\x00\x6f\x00\x5e\x00\x7c\x00\x80\x00";
/// A toy along the ground.
const YARN: &[u8] = b"\x3e\x00\x53\x00\xa5\x80\xca\x80\x94\x80\xa9\x80\x53\x00\x3e\x00\x03\x80";
/// A toy in the air.
const FEATHER: &[u8] = b"\x03\x00\x0f\x00\x1d\x00\x3b\x00\x36\x00\x2e\x00\x3c\x00\x60\x00\x80\x00";
/// You, playing with it.
const PAW: &[u8] = b"\x22\x00\x77\x00\x77\x00\xa2\x80\xdd\x80\xbe\x80\x7f\x00\x7f\x00\x36\x00";
/// Something to eat.
const BOWL: &[u8] = b"\x00\x00\x2a\x00\x55\x00\x00\x00\xff\x80\xff\x80\x7f\x00\x7f\x00\x00\x00";
/// Meat.
const DRUMSTICK: &[u8] = b"\x1e\x00\x3f\x00\x7f\x80\x7f\x80\x7f\x00\x3e\x00\x70\x00\xe0\x00\x40\x00";
/// A snack.
const TREAT: &[u8] = b"\x00\x00\x9c\x80\xdd\x80\xff\x80\xff\x80\xdd\x80\x9c\x80\x00\x00\x00\x00";
/// Resting.
const ZZZ: &[u8] = b"\x0f\x80\x01\x00\x02\x00\x04\x00\xf7\x80\x10\x00\x20\x00\x40\x00\xf0\x00";
/// A board game.
const DIE: &[u8] = b"\xff\x80\x80\x80\xb0\x80\xb0\x80\x80\x80\x86\x80\x86\x80\x80\x80\xff\x80";
/// A fast game.
const BOLT: &[u8] = b"\x07\x00\x0e\x00\x1c\x00\x3f\x00\x0e\x00\x1c\x00\x38\x00\x30\x00\x20\x00";
/// A person: you.
const PERSON: &[u8] = b"\x1c\x00\x3e\x00\x3e\x00\x1c\x00\x00\x00\x7f\x00\xff\x80\xff\x80\xff\x80";
/// A cat on a perch: up high.
const PERCH: &[u8] = b"\xa0\x00\xe1\x00\xfc\x80\xfe\x80\x7f\x00\xff\x80\x1c\x00\x1c\x00\x7f\x00";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BubbleIcon {
    Heart,
    Question,
    Exclaim,
    Note,
    Star,
    Hunger,
    Discomfort,
    Bored,   // minigame sprite
    Lonely,  // minicat sprite
    Home,
    Hot,
    Wet,
    Cold,
    Meteor,
    Idea,
    Bow,
    Scarf,
    Bowtie,
    Tree,
    Pot,
    Palm,
    LowSun,
    Crescent,
    Flower,
    Leaf,
    Yarn,
    Feather,
    Paw,
    Bowl,
    Drumstick,
    Treat,
    Zzz,
    Die,
    Bolt,
    Person,
    Perch,
}

impl BubbleIcon {
    pub(crate) fn data(self) -> &'static [u8] {
        match self {
            BubbleIcon::Heart => HEART,
            BubbleIcon::Question => QUESTION,
            BubbleIcon::Exclaim => EXCLAIM,
            BubbleIcon::Note => NOTE,
            BubbleIcon::Star => STAR,
            BubbleIcon::Hunger => HUNGER,
            BubbleIcon::Discomfort => DISCOMFORT,
            BubbleIcon::Bored => MINIGAME,
            BubbleIcon::Lonely => MINICAT,
            BubbleIcon::Home => HOME,
            BubbleIcon::Hot => HOT,
            BubbleIcon::Wet => WET,
            BubbleIcon::Cold => COLD,
            BubbleIcon::Meteor => METEOR,
            BubbleIcon::Idea => IDEA,
            BubbleIcon::Bow => BOW,
            BubbleIcon::Scarf => SCARF,
            BubbleIcon::Bowtie => BOWTIE,
            BubbleIcon::Tree => TREE,
            BubbleIcon::Pot => POT,
            BubbleIcon::Palm => PALM,
            BubbleIcon::LowSun => LOW_SUN,
            BubbleIcon::Crescent => CRESCENT,
            BubbleIcon::Flower => FLOWER,
            BubbleIcon::Leaf => LEAF,
            BubbleIcon::Yarn => YARN,
            BubbleIcon::Feather => FEATHER,
            BubbleIcon::Paw => PAW,
            BubbleIcon::Bowl => BOWL,
            BubbleIcon::Drumstick => DRUMSTICK,
            BubbleIcon::Treat => TREAT,
            BubbleIcon::Zzz => ZZZ,
            BubbleIcon::Die => DIE,
            BubbleIcon::Bolt => BOLT,
            BubbleIcon::Person => PERSON,
            BubbleIcon::Perch => PERCH,
        }
    }

    /// Look up a bubble icon by string name. Used by behaviors that store a
    /// `&'static str` hint in `ctx.pending_popup_icon`.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "heart" => BubbleIcon::Heart,
            "question" => BubbleIcon::Question,
            "exclaim" => BubbleIcon::Exclaim,
            "note" => BubbleIcon::Note,
            "star" => BubbleIcon::Star,
            "hunger" => BubbleIcon::Hunger,
            "discomfort" => BubbleIcon::Discomfort,
            "bored" => BubbleIcon::Bored,
            "lonely" => BubbleIcon::Lonely,
            "home" => BubbleIcon::Home,
            "hot" => BubbleIcon::Hot,
            "wet" => BubbleIcon::Wet,
            "cold" => BubbleIcon::Cold,
            "meteor" => BubbleIcon::Meteor,
            "idea" => BubbleIcon::Idea,
            "bow" => BubbleIcon::Bow,
            "scarf" => BubbleIcon::Scarf,
            "bowtie" => BubbleIcon::Bowtie,
            "tree" => BubbleIcon::Tree,
            "pot" => BubbleIcon::Pot,
            "palm" => BubbleIcon::Palm,
            "low_sun" => BubbleIcon::LowSun,
            "crescent" => BubbleIcon::Crescent,
            "flower" => BubbleIcon::Flower,
            "leaf" => BubbleIcon::Leaf,
            "yarn" => BubbleIcon::Yarn,
            "feather" => BubbleIcon::Feather,
            "paw" => BubbleIcon::Paw,
            "bowl" => BubbleIcon::Bowl,
            "drumstick" => BubbleIcon::Drumstick,
            "treat" => BubbleIcon::Treat,
            "zzz" => BubbleIcon::Zzz,
            "die" => BubbleIcon::Die,
            "bolt" => BubbleIcon::Bolt,
            "person" => BubbleIcon::Person,
            "perch" => BubbleIcon::Perch,
            _ => return None,
        })
    }
}

/// Draw a speech bubble above a character: a sound it makes, or a reaction.
/// For what's only on its mind, use [`draw_thought`].
///
/// `char_x`/`char_y` is the character's screen position. `progress` (0.0-1.0)
/// drifts the bubble upward up to 10 pixels. `mirror=true` puts the bubble on
/// the right side of the character (tail pointing right).
pub fn draw_above_char(
    renderer: &mut Renderer,
    icon: BubbleIcon,
    char_x: i32,
    char_y: i32,
    progress: f32,
    mirror: bool,
) {
    const DRIFT: i32 = 10;
    let bubble_y = char_y - 45 - (progress * DRIFT as f32) as i32;
    let bubble_x = if mirror {
        char_x + 15
    } else {
        char_x - SPEECH_BUBBLE.width as i32 - 15
    };

    renderer.draw_sprite(
        &SPEECH_BUBBLE,
        Point::new(bubble_x, bubble_y),
        SpriteOpts {
            mirror_h: mirror,
            ..Default::default()
        },
    );

    draw_icon(renderer, icon, bubble_x + 4, bubble_y + 2);
}

/// Draw a thought bubble above a character: something on its mind (a musing,
/// a dream, what it's upset about), where nothing is said aloud.
///
/// Takes the same arguments as [`draw_above_char`] and sits on the same side.
/// It drifts less, being taller, to stay on the screen.
pub fn draw_thought(
    renderer: &mut Renderer,
    icon: BubbleIcon,
    char_x: i32,
    char_y: i32,
    progress: f32,
    mirror: bool,
) {
    const DRIFT: i32 = 6;
    let bubble_y = char_y - 49 - (progress * DRIFT as f32) as i32;
    // The dots lead to the character. Drawn as is, they're at the bottom
    // left, the opposite of the speech bubble's tail.
    let (bubble_x, icon_dx) = if mirror {
        (char_x + 15, 12)
    } else {
        (char_x - THOUGHT_BUBBLE.width as i32 - 15, 6)
    };

    renderer.draw_sprite_raw(
        THOUGHT_BUBBLE_MASK,
        THOUGHT_BUBBLE.width + 2,
        THOUGHT_BUBBLE.height + 2,
        Point::new(bubble_x - 1, bubble_y - 1),
        SpriteOpts {
            invert: true,
            transparent_color: true,
            mirror_h: !mirror,
            ..Default::default()
        },
    );
    renderer.draw_sprite(
        &THOUGHT_BUBBLE,
        Point::new(bubble_x, bubble_y),
        SpriteOpts {
            mirror_h: !mirror,
            ..Default::default()
        },
    );
    draw_icon(renderer, icon, bubble_x + icon_dx, bubble_y + 3);
}

/// Draw a bubble's icon, inverted, with its top left corner at `x`, `y`.
fn draw_icon(renderer: &mut Renderer, icon: BubbleIcon, x: i32, y: i32) {
    renderer.draw_sprite_raw(
        icon.data(),
        BUBBLE_W,
        BUBBLE_H,
        Point::new(x, y),
        SpriteOpts {
            invert: true,
            transparent: true,
            transparent_color: true,
            ..Default::default()
        },
    );
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Corner {
    Left,
    Right,
}

impl Corner {
    /// The corner away from something at `x` on screen.
    pub fn away_from(x: i32) -> Self {
        if x < 64 { Corner::Right } else { Corner::Left }
    }

    pub fn other(self) -> Self {
        match self {
            Corner::Left => Corner::Right,
            Corner::Right => Corner::Left,
        }
    }
}

/// Draw what the player is doing (`Behavior::player_view`) over the scene:
/// their words in `corner`, or their eyelids.
pub fn draw_player_view(renderer: &mut Renderer, view: PlayerView, corner: Corner) {
    match view {
        PlayerView::Nothing => {}
        PlayerView::Says { icon, elapsed } => draw_heard(renderer, icon, corner, bob(elapsed)),
        PlayerView::Blink(closed) => super::eyelids::draw(renderer, closed),
    }
}

/// How a corner bubble bobs, `elapsed` seconds in.
pub fn bob(elapsed: f32) -> i32 {
    ((elapsed * 9.42).sin() * 3.0) as i32
}

/// Draw an upside-down speech bubble in a top corner. Represents a sound
/// heard from a nearby cat's device, or something the player says.
pub fn draw_heard(renderer: &mut Renderer, icon: BubbleIcon, corner: Corner, y_offset: i32) {
    let (bubble_x, mirror_h) = match corner {
        Corner::Left => (2, true),
        Corner::Right => (128 - SPEECH_BUBBLE.width as i32 - 2, false),
    };

    renderer.draw_sprite(
        &SPEECH_BUBBLE,
        Point::new(bubble_x, y_offset),
        SpriteOpts {
            mirror_v: true,
            mirror_h,
            ..Default::default()
        },
    );

    // Body occupies the lower ~13 rows once flipped; offset down past the tail.
    draw_icon(renderer, icon, bubble_x + 4, y_offset + 5);
}
