//! Save format v1: compact, tagged, upgrade-safe.
//!
//! A snapshot payload is a sequence of sections:
//!
//! ```text
//! [section id u8][body len u16 LE][crc16 u16 LE][body]
//! ```
//!
//! The CRC covers the id, the length and the body, so a damaged section is
//! detected on its own and the loader can take that section from an older
//! snapshot instead. A body is a sequence of tagged fields:
//!
//! ```text
//! [tag u8][value len u16 LE][value]
//! ```
//!
//! Lists are a value of `[count u8]` followed by `count` records, each
//! `[record len u8][record bytes]`.
//!
//! # Compatibility rules (never break an existing cat)
//!
//! 1. Never reuse or renumber a section id, tag, or enum id below. Retired
//!    numbers stay reserved forever.
//! 2. Never change what a field means or how it is encoded. Add a new tag
//!    instead.
//! 3. Fixed-layout values (stats, clock, records) only ever grow at the end.
//!    Readers stop at the end of the bytes they were given and leave any
//!    field they didn't get at its `GameContext::new` default; older readers
//!    ignore trailing bytes they don't know.
//! 4. Unknown sections and tags are skipped.
//! 5. Missing fields keep the `GameContext::new` value, so those defaults
//!    must always be safe (never a starving or dead cat).
//! 6. Every older save must load on newer firmware. Older firmware loading
//!    a newer save is not a goal: when a change means older firmware would
//!    misread a new save, bump `ring::SCHEMA` so firmware from then on
//!    refuses it (keeping it safe) instead of loading the wrong cat.
//!
//! Plant water debt is stored in half hours and fertilizer in whole units,
//! rounded to nearest. That's off by at most 15 game minutes of water debt
//! and 0.5 fertilizer (about 2 game hours of decay), and keeps both to one
//! byte for most plants. Everything else is stored exactly.

use heapless::{String, Vec};

use crate::{
    assets::accessories::AccessoryId,
    assets::character::PoseId,
    assets::plants::{PlantStage, PotKind},
    behavior::BehaviorId,
    littermates::Littermate,
    context::{
        AccessoryEntry, FavWeather, FoodItem, FriendEntry, GameContext, MealEntry, PotSize,
        SeedKind, ToolKind, ToyEntry, ToyVariant, WifiEntry, PET_NAME_MAX,
    },
    pet_seed::{PetGender, StarSign},
    plant_system::{Plant, PlantLayer},
    ring::crc16_update,
    scene::SceneId,
    time_system::{Season, Weather},
};

// ---------------------------------------------------------------------------
// Section ids and tags. FROZEN: see the compatibility rules above.
// ---------------------------------------------------------------------------

pub const SECTION_PET: u8 = 1;
pub const SECTION_WORLD: u8 = 2;

mod pet {
    pub const SEED: u8 = 1;
    pub const NAME: u8 = 2;
    /// Retired: stats with slot 17 holding mischievousness (100 - manners).
    /// Read and migrated, never written.
    pub const STATS_MISCHIEF: u8 = 3;
    pub const SICKNESS: u8 = 4;
    pub const COINS: u8 = 5;
    pub const IDENTITY: u8 = 6;
    pub const RECENT_MEALS: u8 = 7;
    pub const MILESTONES: u8 = 8;
    pub const FOOD_STOCK: u8 = 9;
    pub const TOYS: u8 = 10;
    pub const POTS: u8 = 11;
    pub const SEEDS: u8 = 12;
    pub const TOOLS: u8 = 13;
    pub const FERTILIZER: u8 = 14;
    pub const MEDICINE: u8 = 15;
    pub const MEDICINE_PENDING: u8 = 16;
    /// Retired: friends keyed by chip MAC. Skipped on load.
    #[allow(dead_code)]
    pub const FRIENDS_BY_MAC: u8 = 17;
    pub const LAST_CHECKUP: u8 = 18;
    pub const VACCINE_UNTIL: u8 = 19;
    pub const ACCESSORIES: u8 = 20;
    pub const ACCESSORY_WORN: u8 = 21;
    pub const ACCESSORY_WEAR_DAY: u8 = 22;
    /// Friends keyed by genome-derived [`crate::social_msg::PetId`].
    pub const FRIENDS: u8 = 23;
    /// Stats, in the `stats()` order (slot 17 is manners).
    pub const STATS: u8 = 24;
    /// The littermates: `[seed u64][accessory id u8][name]` records.
    pub const LITTERMATES: u8 = 25;
    /// The cat's inner life, core: `[clock secs u32][continuous since
    /// u32][entropy pool u64]`. Fixed layout, grows at the end.
    pub const SPIRIT_CORE: u8 = 26;
    /// The player's visits as the cat knows them: `[last seen u32][gap mean
    /// f32][gap var f32][24 hour bins][expected u32][credited u32][rhythm
    /// day u32]`. Fixed layout, grows at the end.
    pub const SPIRIT_VISITS: u8 = 27;
    /// Things the cat has had, by save id: `[food bits u32][toy bits
    /// u16][accessory bits u32]`. Absent means "not looked yet".
    pub const SPIRIT_SEEN: u8 = 28;
    /// What places usually hold: `[novelty mean f32][novelty var f32]`.
    pub const SPIRIT_PLACE: u8 = 29;
    /// The hidden inner state, each in 1/127ths: `[valence i8][arousal
    /// i8][mood i8][drift i8]`. Fixed layout, grows at the end.
    pub const SPIRIT_MOOD: u8 = 30;
    /// Leanings toward behaviours: `[faded day u32][n u8][n × affinity
    /// i8]`, affinities by behaviour save id in 1/127ths.
    pub const SPIRIT_HABITS: u8 = 31;
    /// Learned likings and favourite spots, each a counted run so it can
    /// grow: `[n u8][n × toy liking i8]`, the same for food and for rooms
    /// (by save id, in 1/127ths), then `[n u8][n × spot]`, a spot being
    /// `[x i16][spread u8][weight u8]` per room.
    pub const SPIRIT_LIKINGS: u8 = 32;
    /// Moments, in game days (the cat's age): `[faded to day u32][n u8]`
    /// then n `[kind u8][day u16][strength u8]` records.
    pub const SPIRIT_MOMENTS: u8 = 33;
    /// The portrait pose, by pose id: `[id u16]`. One byte, the low one, in
    /// saves up to v0.32.0, when there were fewer than 256 poses. Absent in saves from before it was
    /// stored: those cats keep the portrait their seed gave them, from
    /// [`crate::assets::character::legacy_portrait`].
    pub const PORTRAIT: u8 = 34;
    /// The cat's mind (`spirit::mind`): `[hash goal u16][nonces tried
    /// u32][solved u16][stretches solved u16]`, the current goal's best as
    /// a record, then the trophies (best per pattern) as a list. A hash
    /// record is `[bits u8][nonce u32][goal u16]`. Absent means a mind
    /// that hasn't thought yet.
    pub const SPIRIT_MIND: u8 = 35;
    /// The cat's brain (`spirit::brain`): `[layout u8 = 1]`, then per kept
    /// cell five links `[sense id: low 6 bits, weight: high 2]` and `[feeling:
    /// low 4 bits, 7 being neutral; strength: high 4]`. Absent means still
    /// as wired by its genome.
    pub const SPIRIT_BRAIN: u8 = 36;
}

mod world {
    pub const CLOCK: u8 = 1;
    pub const WEATHER: u8 = 2;
    pub const TIME_SPEED: u8 = 3;
    pub const PLANTS: u8 = 4;
    pub const NEXT_PLANT_ID: u8 = 5;
    pub const SCORES: u8 = 6;
    pub const SUDOKAT: u8 = 7;
    pub const WIFI_FAMILIAR: u8 = 8;
    pub const WIFI_RECENT: u8 = 9;
    pub const SCAN_STARTED: u8 = 10;
    pub const WEATHER_STATION: u8 = 11;
    pub const BLE_FAMILIAR: u8 = 12;
    pub const BLE_RECENT: u8 = 13;
    pub const SNOW: u8 = 14;
    /// The thermograph's history: today's day number and its high and low
    /// so far, then the 14 days before it, oldest first, as (high, low)
    /// i8 pairs (`NO_TEMP` high: no record).
    pub const TEMP_HISTORY: u8 = 15;
    /// Household extras as flag bits: bit 0, the treehouse telescope;
    /// bit 1, the crystal ball on the bedroom dresser. Written only when
    /// one is owned.
    pub const EXTRAS: u8 = 16;
    /// The litterbox: `[uses u8][game hour next needed u32]`. Fixed layout,
    /// grows at the end. Absent means clean, with the next use not worked
    /// out yet.
    pub const LITTERBOX: u8 = 17;
}

/// "None" for optional enum ids.
const NONE: u8 = 0xFF;
/// `MealEntry::CaughtSnack` in the recent-meals list.
const CAUGHT_SNACK: u8 = 0xFE;
/// Plant water debt is stored in half hours.
const WATER_SCALE: f32 = 2.0;
/// Plant fertilizer is stored in whole units.
const FERT_SCALE: f32 = 1.0;

// ---------------------------------------------------------------------------
// Stable enum ids. FROZEN: append new variants with new ids, never renumber.
// ---------------------------------------------------------------------------

macro_rules! save_ids {
    ($to:ident, $from:ident, $Enum:ident; $($rest:tt)+) => {
        save_ids! { $to, $from, $Enum: u8; $($rest)+ }
    };
    ($to:ident, $from:ident, $Enum:ident: $Int:ty; $($Variant:ident => $id:literal),+ $(,)?) => {
        pub(crate) fn $to(e: $Enum) -> $Int {
            match e { $($Enum::$Variant => $id,)+ }
        }
        #[allow(dead_code)]
        pub(crate) fn $from(v: $Int) -> Option<$Enum> {
            match v { $($id => Some($Enum::$Variant),)+ _ => None }
        }
    };
}

save_ids! { food_id, food_from_id, FoodItem;
    Kibble => 0, Cod => 1, Haddock => 2, Trout => 3, Shrimp => 4, Herring => 5,
    Turkey => 6, Tuna => 7, Salmon => 8, Chicken => 9, Liver => 10, Beef => 11,
    Lamb => 12, Mackerel => 13, Carrots => 14, Pumpkin => 15, Treats => 16,
    FishBite => 17, Eggs => 18, Nugget => 19, Milk => 20, ChewStick => 21, Puree => 22,
}

save_ids! { toy_id, toy_from_id, ToyVariant;
    String_ => 0, Feather => 1, Mouse => 2, Ball => 3, Bubbles => 4, Laser => 5,
    FeatherBall => 6,
}

save_ids! { behavior_id, behavior_from_id, BehaviorId;
    Idle => 0, Sleeping => 1, Napping => 2, Stretching => 3, Kneading => 4, Lounging => 5,
    Investigating => 6, Observing => 7, Chattering => 8, Zoomies => 9, Vocalizing => 10,
    SelfGrooming => 11, BeingGroomed => 12, Hunting => 13, GiftBringing => 14, Pacing => 15,
    Sulking => 16, Mischief => 17, Hiding => 18, Training => 19, Playing => 20, Affection => 21,
    Attention => 22, Eating => 23, Startled => 24, Meandering => 25, GoTo => 26, Hearing => 27,
    Greeting => 28, Pawing => 29, Sniffing => 30, Climbing => 31, Drinking => 32, Together => 33,
    Bewitched => 34, LeafDive => 35, CritterPlay => 36, Yawning => 37, StormingOff => 38,
    Puzzled => 39, Litterbox => 40, LookingUp => 41, Crying => 42,
}

// Poses, for the saved portrait. These ids are the saves' own: they don't
// match the poses' `ALL_POSES` index (their wire id), which can change.
save_ids! { pose_id, pose_from_id, PoseId: u16;
    SittingSideNeutral => 0, SittingSideAngry => 1, SittingSideHappy => 2, SittingSideAloof => 3,
    SittingSideAnnoyed => 4, SittingSideLookingDown => 5, SittingForwardNeutral => 6,
    SittingForwardSleepy => 7, SittingForwardShocked => 8, SittingForwardHappy => 9,
    SittingForwardAloof => 10, SittingForwardContent => 11, SittingSillySideNeutral => 12,
    SittingSillySideAloof => 13, SittingSillySideHappy => 14, SittingSillySideAngry => 15,
    SittingSillySideAnnoyed => 16, SittingLickingSideLickingLeg => 17,
    SittingLickingSideLickingPaw => 18, BeggingSideArmUp => 19, BeggingSideArmUp2 => 20,
    BeggingSideDemanding => 21, LayingSideNeutral => 22, LayingSideNeutral2 => 23,
    LayingSideAnnoyed => 24, LayingSideHappy => 25, LayingSideAloof => 26, LayingSideAngry => 27,
    LayingSideBored => 28, LayingSideContent => 29, LayingSideBliss => 30, LayingSideSulking => 31,
    LayingSideSulking2 => 32, LayingSideSick => 33, SleepingSideSploot => 34,
    SleepingSideModest => 35, SleepingSideCrossed => 36, StandingSideNeutral => 37,
    StandingSideAnnoyed => 38, StandingSideSniffing => 39, StandingSideHappy => 40,
    StandingSideAloof => 41, StandingSideAngry => 42, StandingSideNeutralLookingDown => 43,
    StandingSideCrazy => 44, LeaningForwardSideNeutral => 45, LeaningForwardSideStretch => 46,
    LeaningForwardSideEating => 47, LeaningForwardSidePounce => 48, LeaningForwardSideCrazy => 49,
    KneadingSideNeutral => 50, KneadingSideHappy => 51, KneadingSideAngry => 52,
    WalkingSideNeutral => 53, WalkingSideDetermined => 54, RunningSideNeutral => 55,
    RunningSideAngry => 56, RunningSideCrazy => 57, YellingForwardLiftAndYell => 58,
    PlayfulForwardWowed => 59, CostumeSittingSideWitch => 60, CostumeSittingSideWitchAnnoyed => 61,
    CostumeSittingSideWitchHappy => 62, SittingBackBackNeutral => 63, SittingBackSideNeutral => 64,
    PawingSideAngry => 65, PawingSideNeutral => 66, PawingSideHappy => 67, PawingSideHappy2 => 68,
    SittingSideSniffing => 69, LeaningForwardSideSniffing => 70, LeaningForwardSideLapping => 71,
    ArchSideSurprised => 72, ArchSideAnnoyed => 73, ArchSideAngry => 74, ArchSideSettling => 75,
    SittingSideNeutralWrapped => 76, SittingSideHappyWrapped => 77, SittingSideAloofWrapped => 78,
    SittingSideLookingDownWrapped => 79, SittingSideDrowsy => 80, SittingSideYawnOpen => 81,
    SittingSideYawnWide => 82, SittingSideDrowsyWrapped => 83, SittingSideYawnOpenWrapped => 84,
    SittingSideYawnWideWrapped => 85, StandingSideDrowsy => 86, StandingSideYawnOpen => 87,
    StandingSideYawnWide => 88, SittingSideChatter => 89, SittingSideMeow => 90,
    SittingSideChatterOpen => 91, SittingSideMeowOpen => 92, SleepingSideCurled => 93,
    SittingSideNeutral2 => 94, SittingSideNeutral2Wrapped => 95, SittingSillySideNeutral2 => 96,
    StandingSideNeutral2 => 97, LayingSideNeutral3 => 98, SittingSideIrked => 99,
    SittingSillySideIrked => 100, StandingSideIrked => 101, LayingSideIrked => 102,
    SittingSideStare => 103, SittingSideUp => 104, SittingSideUpAhead => 105,
    SittingSideStareWrapped => 106, SittingSideUpWrapped => 107, SittingSideUpAheadWrapped => 108,
    SittingSillySideStare => 109, SittingSillySideUp => 110, SittingSillySideUpAhead => 111,
    StandingSideStare => 112, StandingSideUp => 113, StandingSideUpAhead => 114,
    LayingSideStare => 115, LayingSideUp => 116, LayingSideUpAhead => 117,
    BeggingSideStare => 118, BeggingSideUp => 119, BeggingSideUpAhead => 120,
    SittingSideDown => 121, SittingSideDownAhead => 122,
    SittingSideDownBack => 123, SittingSideDownWrapped => 124,
    SittingSideDownAheadWrapped => 125, SittingSideDownBackWrapped => 126,
    SittingSillySideDown => 127, SittingSillySideDownAhead => 128,
    SittingSillySideDownBack => 129, StandingSideDown => 130,
    StandingSideDownAhead => 131, StandingSideDownBack => 132,
    LayingSideDown => 133, LayingSideDownAhead => 134,
    LayingSideDownBack => 135, LeaningForwardSideDown => 136,
    LeaningForwardSideDownAhead => 137, LeaningForwardSideDownBack => 138,
    SittingSideSniffingDown => 139, SittingSideSniffingDownAhead => 140,
    SittingSideSniffingDownBack => 141, StandingSideSniffingDown => 142,
    StandingSideSniffingDownAhead => 143, StandingSideSniffingDownBack => 144,
    LeaningForwardSideSniffingDown => 145, LeaningForwardSideSniffingDownAhead => 146,
    LeaningForwardSideSniffingDownBack => 147, SittingSideLookingDown2 => 148,
    SittingSideLookingDown2Wrapped => 149, StandingSideNeutralLookingDown2 => 150,
    LeaningForwardSideNeutral2 => 151, StandingSideSniffing2 => 152,
    LeaningForwardSideSniffing2 => 153,
    SittingSideCrying => 154,
    SittingSideCryingWrapped => 155,
    SittingSideCryingEarsBack => 156,
    LayingSideCrying => 157,
    LayingSideCryingHeadDown => 158,
    SittingSideSobbing => 159,
    SittingSideSobbingWrapped => 160,
    SittingSideSobbingEarsBack => 161,
    LayingSideSobbing => 162,
    LayingSideSobbingHeadDown => 163,
    SittingSideNeutralAhead => 164,
    SittingSideNeutralBack => 165,
    SittingSideNeutralAheadWrapped => 166,
    SittingSideNeutralBackWrapped => 167,
    SittingSillySideNeutralAhead => 168,
    SittingSillySideNeutralBack => 169,
    StandingSideNeutralAhead => 170,
    StandingSideNeutralBack => 171,
    LayingSideNeutralAhead => 172,
    LayingSideNeutralBack => 173,
    LayingSideNeutral2Ahead => 174,
    LayingSideNeutral2Back => 175,
    SittingSideLookingDownAhead => 176,
    SittingSideLookingDownBack => 177,
    SittingSideLookingDownAheadWrapped => 178,
    SittingSideLookingDownBackWrapped => 179,
    StandingSideNeutralLookingDownAhead => 180,
    StandingSideNeutralLookingDownBack => 181,
    LeaningForwardSideNeutralAhead => 182,
    LeaningForwardSideNeutralBack => 183,
    StandingSideSniffingAhead => 184,
    StandingSideSniffingBack => 185,
    LeaningForwardSideSniffingAhead => 186,
    LeaningForwardSideSniffingBack => 187,
    SittingSideLow => 188,
    SittingSideLowAhead => 189,
    SittingSideLowBack => 190,
    SittingSideLowWrapped => 191,
    SittingSideLowAheadWrapped => 192,
    SittingSideLowBackWrapped => 193,
    SittingSillySideLow => 194,
    SittingSillySideLowAhead => 195,
    SittingSillySideLowBack => 196,
    LayingSideLow => 197,
    LayingSideLowAhead => 198,
    LayingSideLowBack => 199,
    SittingForwardOut => 200,
    SittingForwardOutAhead => 201,
    SittingForwardOutBack => 202,
    LayingSideOut => 203,
    LayingSideOutAhead => 204,
    LayingSideOutBack => 205,
    LayingSideOut2 => 206,
    LayingSideOut2Ahead => 207,
    LayingSideOut2Back => 208,
    SittingForwardOutUp => 209,
    SittingForwardOutUpAhead => 210,
    SittingForwardOutUpBack => 211,
    SittingForwardOutDown => 212,
    SittingForwardOutDownAhead => 213,
    SittingForwardOutDownBack => 214,
    LayingSideOutUp => 215,
    LayingSideOutUpAhead => 216,
    LayingSideOutUpBack => 217,
    LayingSideOutDown => 218,
    LayingSideOutDownAhead => 219,
    LayingSideOutDownBack => 220,
    LayingSideOut2Up => 221,
    LayingSideOut2UpAhead => 222,
    LayingSideOut2UpBack => 223,
    LayingSideOut2Down => 224,
    LayingSideOut2DownAhead => 225,
    LayingSideOut2DownBack => 226,
    SittingForwardOutStare => 227,
    LayingSideOutStare => 228,
    LayingSideOut2Stare => 229,
    PawingSideNeutralAhead => 230,
    PawingSideNeutralBack => 231,
    WalkingSideNeutralAhead => 232,
    WalkingSideNeutralBack => 233,
    SittingSideAloofAhead => 234,
    SittingSideAloofBack => 235,
    SittingSideAloofAheadWrapped => 236,
    SittingSideAloofBackWrapped => 237,
    SittingSillySideAloofAhead => 238,
    SittingSillySideAloofBack => 239,
    LayingSideAloofAhead => 240,
    LayingSideAloofBack => 241,
    StandingSideAloofAhead => 242,
    StandingSideAloofBack => 243,
    CostumeSittingSideWitchAhead => 244,
    CostumeSittingSideWitchBack => 245,
    SittingForwardAloofAhead => 246,
    SittingForwardAloofBack => 247,
    SittingForwardContentAhead => 248,
    SittingForwardContentBack => 249,
    LayingSideBoredAhead => 250,
    LayingSideBoredBack => 251,
    LayingSideContentAhead => 252,
    LayingSideContentBack => 253,
    LayingSideSulkingAhead => 254,
    LayingSideSulkingBack => 255,
    SittingSideIrkedAhead => 256,
    SittingSideIrkedBack => 257,
    SittingSillySideIrkedAhead => 258,
    SittingSillySideIrkedBack => 259,
    StandingSideIrkedAhead => 260,
    StandingSideIrkedBack => 261,
    LayingSideIrkedAhead => 262,
    LayingSideIrkedBack => 263,
    SittingSideAnnoyedBack => 264,
    SittingSillySideAnnoyedBack => 265,
    LayingSideAnnoyedBack => 266,
    StandingSideAnnoyedBack => 267,
    WalkingSideDeterminedBack => 268,
    RunningSideNeutralBack => 269,
    CostumeSittingSideWitchAnnoyedBack => 270,
    ArchSideAnnoyedBack => 271,
    ArchSideSettlingBack => 272,
    SittingSideAngryStare => 273,
    SittingSillySideAngryStare => 274,
    BeggingSideDemandingStare => 275,
    PawingSideAngryStare => 276,
    LayingSideAngryStare => 277,
    LayingSideSulking2Stare => 278,
    StandingSideAngryStare => 279,
    LeaningForwardSidePounceStare => 280,
    KneadingSideAngryStare => 281,
    RunningSideAngryStare => 282,
    ArchSideAngryStare => 283,
}

save_ids! { pot_id, pot_from_id, PotKind;
    Small => 0, Medium => 1, Large => 2, Planter => 3, Ground => 4,
}

save_ids! { seed_id, seed_from_id, SeedKind;
    CatGrass => 0, Freesia => 1, Sunflower => 2, Rose => 3, Fern => 4,
}

save_ids! { layer_id, layer_from_id, PlantLayer;
    Background => 0, Midground => 1, Foreground => 2,
}

save_ids! { stage_id, stage_from_id, PlantStage;
    EmptyPot => 0, Seedling => 1, Young => 2, Growing => 3, Mature => 4, Thriving => 5,
    SeedlingWilted => 6, YoungWilted => 7, GrowingWilted => 8, MatureWilted => 9,
    ThrivingWilted => 10, SeedlingDead => 11, YoungDead => 12, GrowingDead => 13,
    MatureDead => 14, ThrivingDead => 15, Dead => 16, Dormant => 17,
}

save_ids! { weather_id, weather_from_id, Weather;
    Clear => 0, Cloudy => 1, Overcast => 2, Windy => 3, Rain => 4, Storm => 5, Snow => 6,
}

save_ids! { season_id, season_from_id, Season;
    Winter => 0, Spring => 1, Summer => 2, Fall => 3,
}

save_ids! { gender_id, gender_from_id, PetGender;
    Tom => 0, Queen => 1,
}

save_ids! { fav_weather_id, fav_weather_from_id, FavWeather;
    Sunny => 0, Rainy => 1, Snowy => 2, Overcast => 3,
}

save_ids! { star_sign_id, star_sign_from_id, StarSign;
    Aries => 0, Taurus => 1, Gemini => 2, Cancer => 3, Leo => 4, Virgo => 5,
    Libra => 6, Scorpio => 7, Sagittarius => 8, Capricorn => 9, Aquarius => 10, Pisces => 11,
}

/// Rooms. Only rooms are stored (plant locations, favourite places), so
/// `SceneId` doesn't go through `save_ids!`: most of its variants are
/// minigames and menus that never reach a save.
pub(crate) fn scene_id(s: SceneId) -> u8 {
    match s {
        SceneId::Outside => 1,
        SceneId::Bedroom => 2,
        SceneId::Kitchen => 3,
        SceneId::Treehouse => 4,
        SceneId::Garage => 5,
        SceneId::Bathroom => 6,
        SceneId::Study => 7,
        // Inside, and anything that isn't a room.
        _ => 0,
    }
}

pub(crate) fn scene_from_id(v: u8) -> Option<SceneId> {
    Some(match v {
        0 => SceneId::Inside,
        1 => SceneId::Outside,
        2 => SceneId::Bedroom,
        3 => SceneId::Kitchen,
        4 => SceneId::Treehouse,
        5 => SceneId::Garage,
        6 => SceneId::Bathroom,
        7 => SceneId::Study,
        _ => return None,
    })
}

/// Food-stock bytes are indexed by food id; this lists the ids in order.
const FOOD_BY_ID: [FoodItem; 23] = [
    FoodItem::Kibble, FoodItem::Cod, FoodItem::Haddock, FoodItem::Trout, FoodItem::Shrimp,
    FoodItem::Herring, FoodItem::Turkey, FoodItem::Tuna, FoodItem::Salmon, FoodItem::Chicken,
    FoodItem::Liver, FoodItem::Beef, FoodItem::Lamb, FoodItem::Mackerel, FoodItem::Carrots,
    FoodItem::Pumpkin, FoodItem::Treats, FoodItem::FishBite, FoodItem::Eggs, FoodItem::Nugget,
    FoodItem::Milk, FoodItem::ChewStick, FoodItem::Puree,
];

const POTS_ORDER: [PotSize; 4] = [PotSize::Small, PotSize::Medium, PotSize::Large, PotSize::Planter];
const SEEDS_ORDER: [SeedKind; 5] = [
    SeedKind::CatGrass, SeedKind::Freesia, SeedKind::Sunflower, SeedKind::Rose, SeedKind::Fern,
];

// ---------------------------------------------------------------------------
// Byte writer / reader.
// ---------------------------------------------------------------------------

struct Writer<'a> {
    buf: &'a mut [u8],
    pos: usize,
    ok: bool,
}

impl<'a> Writer<'a> {
    fn new(buf: &'a mut [u8]) -> Self {
        Self { buf, pos: 0, ok: true }
    }

    fn bytes(&mut self, b: &[u8]) {
        match self.buf.get_mut(self.pos..self.pos + b.len()) {
            Some(dst) => {
                dst.copy_from_slice(b);
                self.pos += b.len();
            }
            None => self.ok = false,
        }
    }

    fn u8(&mut self, v: u8) {
        self.bytes(&[v]);
    }
    fn u16(&mut self, v: u16) {
        self.bytes(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.bytes(&v.to_le_bytes());
    }
    fn i32(&mut self, v: i32) {
        self.bytes(&v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }
    fn f32(&mut self, v: f32) {
        self.bytes(&v.to_le_bytes());
    }

    fn varint(&mut self, mut v: u32) {
        loop {
            let byte = (v & 0x7F) as u8;
            v >>= 7;
            if v == 0 {
                self.u8(byte);
                return;
            }
            self.u8(byte | 0x80);
        }
    }

    fn zigzag(&mut self, v: i32) {
        self.varint(((v << 1) ^ (v >> 31)) as u32);
    }

    fn short_str(&mut self, s: &str) {
        let b = s.as_bytes();
        let n = b.len().min(255);
        self.u8(n as u8);
        self.bytes(&b[..n]);
    }

    /// Reserve `n` bytes to patch later; returns their position.
    fn reserve(&mut self, n: usize) -> usize {
        let at = self.pos;
        for _ in 0..n {
            self.u8(0);
        }
        at
    }

    fn patch(&mut self, at: usize, b: &[u8]) {
        if self.ok {
            self.buf[at..at + b.len()].copy_from_slice(b);
        }
    }

    fn field(&mut self, tag: u8, f: impl FnOnce(&mut Self)) {
        self.u8(tag);
        let at = self.reserve(2);
        let start = self.pos;
        f(self);
        let len = self.pos - start;
        if len > u16::MAX as usize {
            self.ok = false;
        }
        self.patch(at, &(len as u16).to_le_bytes());
    }

    fn record(&mut self, f: impl FnOnce(&mut Self)) {
        let at = self.reserve(1);
        let start = self.pos;
        f(self);
        let len = self.pos - start;
        if len > u8::MAX as usize {
            self.ok = false;
        }
        self.patch(at, &[len as u8]);
    }

    fn section(&mut self, id: u8, f: impl FnOnce(&mut Self)) {
        let head = self.pos;
        self.u8(id);
        let len_at = self.reserve(2);
        let crc_at = self.reserve(2);
        let start = self.pos;
        f(self);
        if !self.ok {
            return;
        }
        let len = self.pos - start;
        if len > u16::MAX as usize {
            self.ok = false;
            return;
        }
        self.patch(len_at, &(len as u16).to_le_bytes());
        let crc = crc16_update(crc16_update(0xFFFF, &self.buf[head..head + 3]), &self.buf[start..self.pos]);
        self.patch(crc_at, &crc.to_le_bytes());
    }
}

#[derive(Clone)]
struct Reader<'a> {
    b: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(b: &'a [u8]) -> Self {
        Self { b, pos: 0 }
    }

    fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let out = self.b.get(self.pos..self.pos.checked_add(n)?)?;
        self.pos += n;
        Some(out)
    }

    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.bytes(N)?.try_into().ok()
    }

    fn u8(&mut self) -> Option<u8> {
        Some(self.bytes(1)?[0])
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.array()?))
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.array()?))
    }
    fn i32(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.array()?))
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.array()?))
    }
    fn f32(&mut self) -> Option<f32> {
        Some(f32::from_le_bytes(self.array()?))
    }

    fn varint(&mut self) -> Option<u32> {
        let mut out = 0u32;
        for shift in (0..35).step_by(7) {
            let b = self.u8()?;
            out |= ((b & 0x7F) as u32).checked_shl(shift)?;
            if b & 0x80 == 0 {
                return Some(out);
            }
        }
        None
    }

    fn zigzag(&mut self) -> Option<i32> {
        let v = self.varint()?;
        Some(((v >> 1) as i32) ^ -((v & 1) as i32))
    }

    fn short_str(&mut self) -> Option<&'a str> {
        let n = self.u8()? as usize;
        core::str::from_utf8(self.bytes(n)?).ok()
    }

    /// Next `[tag][len u16][value]` field.
    fn field(&mut self) -> Option<(u8, &'a [u8])> {
        let tag = self.u8()?;
        let len = self.u16()? as usize;
        Some((tag, self.bytes(len)?))
    }

    /// Iterate a list value's records, each as its own reader.
    fn records(mut self, mut f: impl FnMut(Reader<'a>)) {
        let Some(count) = self.u8() else {
            return;
        };
        for _ in 0..count {
            let Some(len) = self.u8() else {
                return;
            };
            let Some(rec) = self.bytes(len as usize) else {
                return;
            };
            f(Reader::new(rec));
        }
    }
}

/// Copy as much of `s` as fits, on char boundaries.
fn push_truncated<const N: usize>(dst: &mut String<N>, s: &str) {
    dst.clear();
    for c in s.chars() {
        if dst.push(c).is_err() {
            break;
        }
    }
}

// ---------------------------------------------------------------------------
// Encode.
// ---------------------------------------------------------------------------

/// Encode `ctx` into `buf`. Returns the payload length, or `None` if it
/// didn't fit (can't happen with the context's capacity limits).
pub fn encode(ctx: &GameContext, buf: &mut [u8]) -> Option<usize> {
    let mut w = Writer::new(buf);
    w.section(SECTION_PET, |w| encode_pet(ctx, w));
    w.section(SECTION_WORLD, |w| encode_world(ctx, w));
    w.ok.then_some(w.pos)
}

fn stats(ctx: &GameContext) -> [f32; 17] {
    [
        ctx.fullness, ctx.energy, ctx.comfort, ctx.playfulness, ctx.focus, ctx.fulfillment,
        ctx.cleanliness, ctx.curiosity, ctx.sociability, ctx.intelligence, ctx.maturity,
        ctx.affection, ctx.fitness, ctx.serenity, ctx.courage, ctx.loyalty, ctx.manners,
    ]
}

fn stats_mut(ctx: &mut GameContext) -> [&mut f32; 17] {
    [
        &mut ctx.fullness, &mut ctx.energy, &mut ctx.comfort, &mut ctx.playfulness,
        &mut ctx.focus, &mut ctx.fulfillment, &mut ctx.cleanliness, &mut ctx.curiosity,
        &mut ctx.sociability, &mut ctx.intelligence, &mut ctx.maturity, &mut ctx.affection,
        &mut ctx.fitness, &mut ctx.serenity, &mut ctx.courage, &mut ctx.loyalty,
        &mut ctx.manners,
    ]
}

fn opt<T>(v: Option<T>, f: fn(T) -> u8) -> u8 {
    v.map(f).unwrap_or(NONE)
}

fn encode_pet(ctx: &GameContext, w: &mut Writer) {
    w.field(pet::SEED, |w| w.u64(ctx.pet_seed));
    w.field(pet::NAME, |w| w.bytes(ctx.pet_name.as_bytes()));
    w.field(pet::PORTRAIT, |w| w.u16(pose_id(ctx.portrait())));
    w.field(pet::STATS, |w| stats(ctx).iter().for_each(|&s| w.f32(s)));
    w.field(pet::SICKNESS, |w| w.f32(ctx.sickness));
    w.field(pet::COINS, |w| w.i32(ctx.coins));
    w.field(pet::IDENTITY, |w| {
        w.u8(opt(ctx.pet_gender, gender_id));
        w.u8(opt(ctx.star_sign, star_sign_id));
        w.u8(opt(ctx.fav_weather, fav_weather_id));
        w.u8(opt(ctx.fav_meal, food_id));
        w.u8(opt(ctx.least_fav_meal, food_id));
        w.u8(opt(ctx.fav_snack, food_id));
        w.u8(opt(ctx.least_fav_snack, food_id));
        w.u8(opt(ctx.fav_toy, toy_id));
        w.u8(opt(ctx.least_fav_toy, toy_id));
        w.u8(opt(ctx.fav_location, scene_id));
        w.u8(opt(ctx.least_fav_location, scene_id));
    });
    w.field(pet::RECENT_MEALS, |w| {
        for m in ctx.recent_meals.iter() {
            w.u8(match m {
                MealEntry::Item(item) => food_id(*item),
                MealEntry::CaughtSnack => CAUGHT_SNACK,
            });
        }
    });
    w.field(pet::MILESTONES, |w| {
        let bits = [
            ctx.milestone_fed,
            ctx.milestone_groomed,
            ctx.milestone_played,
            ctx.milestone_petted,
            ctx.milestone_store,
        ];
        w.u8(pack_bits(&bits));
    });
    w.field(pet::FOOD_STOCK, |w| {
        for item in FOOD_BY_ID {
            w.u8(ctx.food_stock[item as usize]);
        }
    });
    w.field(pet::TOYS, |w| {
        w.u8(ctx.toys.len() as u8);
        for t in ctx.toys.iter() {
            w.record(|w| {
                w.u8(toy_id(t.variant));
                w.u8(t.durability);
            });
        }
    });
    // Accessory ids are `AccessoryId::id` (frozen there).
    w.field(pet::ACCESSORIES, |w| {
        w.u8(ctx.accessories.len() as u8);
        for a in ctx.accessories.iter() {
            w.record(|w| {
                w.u8(a.id.id());
                w.u16(a.condition);
            });
        }
    });
    w.field(pet::ACCESSORY_WORN, |w| w.u8(ctx.accessory_worn.map(|a| a.id()).unwrap_or(NONE)));
    // The day's rest count, and the day it's for. Absent means no rest yet.
    if let Some(day) = ctx.accessory_wear_day {
        w.field(pet::ACCESSORY_WEAR_DAY, |w| {
            w.u32(day);
            w.u8(ctx.accessory_rests_today);
        });
    }
    w.field(pet::POTS, |w| POTS_ORDER.iter().for_each(|&p| w.u8(ctx.pots[p as usize])));
    w.field(pet::SEEDS, |w| SEEDS_ORDER.iter().for_each(|&s| w.u8(ctx.seeds[s as usize])));
    w.field(pet::TOOLS, |w| {
        w.u8(pack_bits(&[
            ctx.tools[ToolKind::Spade as usize],
            ctx.tools[ToolKind::WateringCan as usize],
        ]))
    });
    w.field(pet::FERTILIZER, |w| w.u8(ctx.fertilizer));
    w.field(pet::MEDICINE, |w| w.u8(ctx.medicine));
    w.field(pet::MEDICINE_PENDING, |w| w.u8(ctx.medicine_pending as u8));
    // Absent means "never had a boosted checkup".
    if let Some(day) = ctx.last_checkup_day {
        w.field(pet::LAST_CHECKUP, |w| w.u32(day));
    }
    w.field(pet::VACCINE_UNTIL, |w| w.u32(ctx.vaccine_until_day));
    w.field(pet::FRIENDS, |w| {
        w.u8(ctx.friends.len() as u8);
        for f in ctx.friends.iter() {
            w.record(|w| {
                w.bytes(&f.id);
                w.f32(f.total_secs);
                w.u16(f.visits);
                w.short_str(&f.name);
            });
        }
    });
    w.field(pet::LITTERMATES, |w| {
        w.u8(ctx.littermates.len() as u8);
        for l in ctx.littermates.iter() {
            w.record(|w| {
                w.u64(l.seed);
                w.u8(l.accessory.id());
                w.short_str(&l.name);
            });
        }
    });
    w.field(pet::SPIRIT_CORE, |w| {
        w.u32(ctx.spirit.clock.secs());
        w.u32(ctx.spirit.clock.continuous_since());
        w.u64(ctx.spirit.pool);
    });
    let v = &ctx.spirit.visits;
    w.field(pet::SPIRIT_VISITS, |w| {
        w.u32(v.last_seen);
        w.f32(v.gap.mean);
        w.f32(v.gap.var);
        w.bytes(v.rhythm.bins());
        w.u32(v.rhythm.expected_mask());
        w.u32(v.rhythm.credited_mask());
        w.u32(v.rhythm.day());
    });
    let seen = &ctx.spirit.seen;
    if seen.ready {
        w.field(pet::SPIRIT_SEEN, |w| {
            w.u32(seen.food);
            w.u16(seen.toys);
            w.u32(seen.accessories);
        });
    }
    w.field(pet::SPIRIT_PLACE, |w| {
        w.f32(ctx.spirit.place.novelty.mean);
        w.f32(ctx.spirit.place.novelty.var);
    });
    let m = &ctx.spirit.mood;
    w.field(pet::SPIRIT_MOOD, |w| {
        for v in [m.valence, m.arousal, m.mood, m.drift] {
            w.u8(unit_to_i8(v) as u8);
        }
    });
    let h = &ctx.spirit.habits;
    w.field(pet::SPIRIT_HABITS, |w| {
        w.u32(ctx.spirit.faded_day.unwrap_or(0));
        w.u8(h.affinity.len() as u8);
        for &a in h.affinity.iter() {
            w.u8(unit_to_i8(a) as u8);
        }
    });
    w.field(pet::SPIRIT_LIKINGS, |w| {
        for run in [&h.toys[..], &h.food[..], &h.rooms[..]] {
            w.u8(run.len() as u8);
            for &v in run {
                w.u8(unit_to_i8(v) as u8);
            }
        }
        w.u8(h.spots.len() as u8);
        for sp in h.spots.iter() {
            w.u16(sp.x.clamp(-32768.0, 32767.0) as i16 as u16);
            w.u8(sp.sd().clamp(0.0, 255.0) as u8);
            w.u8(unit_to_u8(sp.weight));
        }
    });
    w.field(pet::SPIRIT_MOMENTS, |w| {
        w.u32(ctx.spirit.moments.rolled.unwrap_or(u32::MAX));
        w.u8(ctx.spirit.moments.ring.len() as u8);
        for m in ctx.spirit.moments.ring.iter() {
            w.record(|w| {
                w.u8(m.kind as u8);
                w.u16(m.day.min(u16::MAX as u32) as u16);
                w.u8(m.strength);
            });
        }
    });
    let mind = &ctx.spirit.mind;
    let hash_record = |w: &mut Writer, rec: &crate::spirit::mind::Record| {
        w.record(|w| {
            w.u8(rec.bits);
            w.u32(rec.nonce);
            w.u16(rec.goal);
        });
    };
    w.field(pet::SPIRIT_MIND, |w| {
        w.u16(mind.goal);
        w.u32(mind.tried);
        w.u16(mind.solved);
        w.u16(mind.stretches);
        hash_record(w, &mind.best);
        w.u8(mind.trophies.len() as u8);
        for rec in mind.trophies.iter() {
            hash_record(w, rec);
        }
    });
    if ctx.spirit.brain.ready {
        use crate::spirit::brain::KEPT;
        w.field(pet::SPIRIT_BRAIN, |w| {
            w.u8(BRAIN_LAYOUT);
            for c in ctx.spirit.brain.cells[..KEPT].iter() {
                for b in c.pack() {
                    w.u8(b);
                }
            }
        });
    }
}

const BRAIN_LAYOUT: u8 = 1;

/// A 0..1 value in 1/255ths.
fn unit_to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// A −1..1 value in 1/127ths.
fn unit_to_i8(v: f32) -> i8 {
    let x = v.clamp(-1.0, 1.0) * 127.0;
    // Round half away from zero (no `f32::round` without std).
    (if x >= 0.0 { x + 0.5 } else { x - 0.5 }) as i8
}

fn i8_to_unit(b: u8) -> f32 {
    (b as i8) as f32 / 127.0
}

fn encode_world(ctx: &GameContext, w: &mut Writer) {
    w.field(world::CLOCK, |w| {
        w.u8(ctx.time_hours);
        w.u8(ctx.time_minutes);
        w.u32(ctx.day_number);
        w.u16(ctx.season_offset);
        w.u8(season_id(ctx.season));
        w.u8(ctx.moon_phase);
    });
    w.field(world::WEATHER, |w| {
        w.u8(weather_id(ctx.weather));
        w.f32(ctx.temperature);
        w.u32(ctx.weather_step);
        w.f32(ctx.weather_timer);
        w.f32(ctx.meteor_shower_timer);
    });
    w.field(world::TIME_SPEED, |w| w.f32(ctx.time_speed));
    w.field(world::PLANTS, |w| {
        w.u8(ctx.plants.len() as u8);
        for p in ctx.plants.iter() {
            w.record(|w| encode_plant(p, w));
        }
    });
    w.field(world::NEXT_PLANT_ID, |w| w.u32(ctx.next_plant_id));
    w.field(world::SCORES, |w| {
        w.i32(ctx.zoomies_high_score);
        w.i32(ctx.maze_best_time);
        w.i32(ctx.snake_high_score);
        w.i32(ctx.memory_best_score);
        w.i32(ctx.meowltiply_high_score);
        w.u32(ctx.cattree_high_score);
        w.u32(ctx.balancing_high_score);
        w.u32(ctx.breakout_high_score);
        w.u32(ctx.pestcontrol_high_score);
        w.u32(ctx.meowteor_high_score);
        w.u32(ctx.herding_best_level);
        w.u32(ctx.treattoss_high_score);
    });
    w.field(world::SUDOKAT, |w| {
        w.u8(ctx.sudokat_difficulty);
        // No board: the difficulty alone.
        if ctx.sudokat_givens.iter().any(|&v| v != 0) {
            pack_cells(&ctx.sudokat_givens, w);
            pack_cells(&ctx.sudokat_entries, w);
        }
    });
    w.field(world::WIFI_FAMILIAR, |w| encode_wifi(&ctx.wifi_familiar, w));
    w.field(world::WIFI_RECENT, |w| encode_wifi(&ctx.wifi_recent, w));
    w.field(world::BLE_FAMILIAR, |w| encode_wifi(&ctx.ble_familiar, w));
    w.field(world::BLE_RECENT, |w| encode_wifi(&ctx.ble_recent, w));
    w.field(world::SCAN_STARTED, |w| w.u8(ctx.scan_started as u8));
    w.field(world::SNOW, |w| w.f32(ctx.snow_depth));
    w.field(world::WEATHER_STATION, |w| {
        let st = &ctx.weather_station;
        w.u8(pack_bits(&[st.owned, st.damaged]));
        w.u32(st.installed_day);
    });
    if let Some(((today, (hi, lo)), past)) = ctx.temp_history.parts() {
        w.field(world::TEMP_HISTORY, |w| {
            w.varint(today);
            w.u8(hi as u8);
            w.u8(lo as u8);
            for hl in past {
                let (hi, lo) = hl.unwrap_or((NO_TEMP, NO_TEMP));
                w.u8(hi as u8);
                w.u8(lo as u8);
            }
        });
    }
    if ctx.litterbox != Default::default() {
        w.field(world::LITTERBOX, |w| {
            w.u8(ctx.litterbox.uses);
            w.u32(ctx.litterbox.due_at);
        });
    }
    if ctx.telescope || ctx.crystal_ball {
        w.field(world::EXTRAS, |w| w.u8(pack_bits(&[ctx.telescope, ctx.crystal_ball])));
    }
}

/// A day in the temperature history with no record.
const NO_TEMP: i8 = i8::MIN;

fn encode_plant(p: &Plant, w: &mut Writer) {
    w.varint(p.id);
    w.u8(scene_id(p.scene));
    w.u8(stage_id(p.stage));
    let seed = p.seed.map(seed_id).unwrap_or(0x0F);
    w.u8((seed & 0x0F) | (layer_id(p.layer) << 4));
    w.u8((pot_id(p.pot) & 0x0F) | ((p.mirror as u8) << 4) | ((p.aged as u8) << 5));
    w.zigzag(p.x);
    w.zigzag(p.y_snap);
    w.varint(p.age_hours);
    w.varint(to_fixed(p.water_debt, WATER_SCALE));
    w.varint(to_fixed(p.fertilizer, FERT_SCALE));
    w.varint(p.planted_day.map(|d| d.saturating_add(1)).unwrap_or(0));
}

fn encode_wifi<const N: usize>(list: &Vec<WifiEntry, N>, w: &mut Writer) {
    w.u8(list.len() as u8);
    for e in list.iter() {
        w.record(|w| {
            w.bytes(&e.bssid);
            w.f32(e.count);
            w.short_str(&e.ssid);
        });
    }
}

fn to_fixed(v: f32, scale: f32) -> u32 {
    // Rounds to nearest. NaN and negatives become 0; the cast saturates.
    (v.max(0.0) * scale + 0.5) as u32
}

fn from_fixed(v: u32, scale: f32) -> f32 {
    v as f32 / scale
}

fn pack_bits(bits: &[bool]) -> u8 {
    bits.iter().enumerate().fold(0, |acc, (i, &b)| acc | ((b as u8) << i))
}

fn bit(v: u8, i: u8) -> bool {
    v & (1 << i) != 0
}

/// 81 cells, two per byte, low nibble first.
fn pack_cells(cells: &[u8; 81], w: &mut Writer) {
    for pair in cells.chunks(2) {
        let lo = pair[0].min(9);
        let hi = pair.get(1).copied().unwrap_or(0).min(9);
        w.u8(lo | (hi << 4));
    }
}

fn unpack_cells(b: &[u8]) -> Option<[u8; 81]> {
    if b.len() < 41 {
        return None;
    }
    let mut cells = [0u8; 81];
    for (i, cell) in cells.iter_mut().enumerate() {
        let byte = b[i / 2];
        let v = if i % 2 == 0 { byte & 0x0F } else { byte >> 4 };
        if v > 9 {
            return None;
        }
        *cell = v;
    }
    Some(cells)
}

// ---------------------------------------------------------------------------
// Decode.
// ---------------------------------------------------------------------------

/// Find section `id` in a payload. `None` if it's absent or its CRC fails.
pub fn section(payload: &[u8], id: u8) -> Option<&[u8]> {
    let mut r = Reader::new(payload);
    loop {
        let head = r.pos;
        let sid = r.u8()?;
        let len = r.u16()? as usize;
        let crc = r.u16()?;
        let body = r.bytes(len)?;
        if sid == id {
            let want = crc16_update(crc16_update(0xFFFF, &payload[head..head + 3]), body);
            return (want == crc).then_some(body);
        }
    }
}

fn fields(body: &[u8], mut f: impl FnMut(u8, Reader)) {
    let mut r = Reader::new(body);
    while let Some((tag, value)) = r.field() {
        f(tag, Reader::new(value));
    }
}

/// Apply a PET section body to `ctx`. Fields absent from the body keep
/// their current values.
pub fn decode_pet(body: &[u8], ctx: &mut GameContext) {
    fields(body, |tag, mut r| match tag {
        pet::SEED => {
            if let Some(v) = r.u64() {
                ctx.pet_seed = v;
            }
        }
        pet::NAME => {
            let s = core::str::from_utf8(r.b).unwrap_or("");
            let mut name = String::<PET_NAME_MAX>::new();
            push_truncated(&mut name, s);
            ctx.pet_name = name;
        }
        pet::PORTRAIT => {
            // Older saves end after the low byte.
            let id = r.u8().map(|lo| u16::from_le_bytes([lo, r.u8().unwrap_or(0)]));
            if let Some(p) = id.and_then(pose_from_id) {
                ctx.pet_portrait = Some(p);
            }
        }
        pet::STATS => {
            for s in stats_mut(ctx) {
                match r.f32() {
                    Some(v) => *s = v,
                    None => break,
                }
            }
        }
        pet::STATS_MISCHIEF => {
            // Older saves stored mischievousness where manners now go.
            let before = ctx.manners;
            let mut got_all = true;
            for s in stats_mut(ctx) {
                match r.f32() {
                    Some(v) => *s = v,
                    None => {
                        got_all = false;
                        break;
                    }
                }
            }
            ctx.manners = if got_all { 100.0 - ctx.manners } else { before };
        }
        pet::SICKNESS => {
            if let Some(v) = r.f32() {
                ctx.sickness = v;
            }
        }
        pet::COINS => {
            if let Some(v) = r.i32() {
                ctx.coins = v;
            }
        }
        pet::IDENTITY => {
            // Order is frozen: see `encode_pet`. Stops at the end of what
            // was written, leaving later traits at their current values.
            macro_rules! take {
                ($field:ident, $from:ident) => {
                    match r.u8() {
                        Some(v) => ctx.$field = $from(v),
                        None => return,
                    }
                };
            }
            take!(pet_gender, gender_from_id);
            take!(star_sign, star_sign_from_id);
            take!(fav_weather, fav_weather_from_id);
            take!(fav_meal, food_from_id);
            take!(least_fav_meal, food_from_id);
            take!(fav_snack, food_from_id);
            take!(least_fav_snack, food_from_id);
            take!(fav_toy, toy_from_id);
            take!(least_fav_toy, toy_from_id);
            take!(fav_location, scene_from_id);
            take!(least_fav_location, scene_from_id);
        }
        pet::RECENT_MEALS => {
            ctx.recent_meals.clear();
            for &v in r.b {
                let entry = match v {
                    CAUGHT_SNACK => MealEntry::CaughtSnack,
                    _ => match food_from_id(v) {
                        Some(item) => MealEntry::Item(item),
                        None => continue,
                    },
                };
                let _ = ctx.recent_meals.push(entry);
            }
        }
        pet::MILESTONES => {
            if let Some(v) = r.u8() {
                ctx.milestone_fed = bit(v, 0);
                ctx.milestone_groomed = bit(v, 1);
                ctx.milestone_played = bit(v, 2);
                ctx.milestone_petted = bit(v, 3);
                ctx.milestone_store = bit(v, 4);
            }
        }
        pet::FOOD_STOCK => {
            for (i, &count) in r.b.iter().enumerate() {
                if let Some(&item) = FOOD_BY_ID.get(i) {
                    ctx.food_stock[item as usize] = count;
                }
            }
        }
        pet::TOYS => {
            ctx.toys.clear();
            r.records(|mut rec| {
                let (Some(v), Some(durability)) = (rec.u8(), rec.u8()) else {
                    return;
                };
                if let Some(variant) = toy_from_id(v) {
                    let _ = ctx.toys.push(ToyEntry { variant, durability });
                }
            });
        }
        pet::ACCESSORIES => {
            ctx.accessories.clear();
            r.records(|mut rec| {
                let (Some(v), Some(condition)) = (rec.u8(), rec.u16()) else {
                    return;
                };
                if let Some(id) = AccessoryId::from_id(v) {
                    if ctx.accessories.iter().all(|a| a.id != id) {
                        let _ = ctx.accessories.push(AccessoryEntry { id, condition });
                    }
                }
            });
        }
        pet::ACCESSORY_WORN => {
            if let Some(v) = r.u8() {
                ctx.accessory_worn = AccessoryId::from_id(v);
            }
        }
        pet::ACCESSORY_WEAR_DAY => {
            if let Some(v) = r.u32() {
                ctx.accessory_wear_day = Some(v);
                ctx.accessory_rests_today = r.u8().unwrap_or(0);
            }
        }
        pet::POTS => {
            for (&p, &count) in POTS_ORDER.iter().zip(r.b) {
                ctx.pots[p as usize] = count;
            }
        }
        pet::SEEDS => {
            for (&s, &count) in SEEDS_ORDER.iter().zip(r.b) {
                ctx.seeds[s as usize] = count;
            }
        }
        pet::TOOLS => {
            if let Some(v) = r.u8() {
                ctx.tools[ToolKind::Spade as usize] = bit(v, 0);
                ctx.tools[ToolKind::WateringCan as usize] = bit(v, 1);
            }
        }
        pet::FERTILIZER => {
            if let Some(v) = r.u8() {
                ctx.fertilizer = v;
            }
        }
        pet::MEDICINE => {
            if let Some(v) = r.u8() {
                ctx.medicine = v;
            }
        }
        pet::MEDICINE_PENDING => {
            if let Some(v) = r.u8() {
                ctx.medicine_pending = v != 0;
            }
        }
        pet::LAST_CHECKUP => {
            if let Some(v) = r.u32() {
                ctx.last_checkup_day = Some(v);
            }
        }
        pet::VACCINE_UNTIL => {
            if let Some(v) = r.u32() {
                ctx.vaccine_until_day = v;
            }
        }
        pet::FRIENDS => {
            ctx.friends.clear();
            r.records(|mut rec| {
                let (Some(id), Some(total_secs), Some(visits), Some(name)) =
                    (rec.array::<6>(), rec.f32(), rec.u16(), rec.short_str())
                else {
                    return;
                };
                let mut entry = FriendEntry {
                    id,
                    name: String::new(),
                    total_secs,
                    visits,
                };
                push_truncated(&mut entry.name, name);
                let _ = ctx.friends.push(entry);
            });
        }
        pet::LITTERMATES => {
            ctx.littermates.clear();
            r.records(|mut rec| {
                let (Some(seed), Some(acc), Some(name)) = (rec.u64(), rec.u8(), rec.short_str()) else {
                    return;
                };
                // An accessory this firmware doesn't know: plain bandana.
                let accessory = AccessoryId::from_id(acc).unwrap_or(AccessoryId::Bandana);
                let _ = ctx.littermates.push(Littermate::new(seed, name, accessory));
            });
        }
        pet::SPIRIT_CORE => {
            if let (Some(secs), Some(since)) = (r.u32(), r.u32()) {
                ctx.spirit.clock = crate::spirit::clock::RealClock::from_saved(secs, since);
            }
            if let Some(pool) = r.u64() {
                ctx.spirit.pool = pool;
            }
        }
        pet::SPIRIT_VISITS => {
            let v = &mut ctx.spirit.visits;
            if let Some(last) = r.u32() {
                v.last_seen = last;
            }
            if let (Some(mean), Some(var)) = (r.f32(), r.f32()) {
                if mean.is_finite() && var.is_finite() && var >= 0.0 {
                    v.gap.mean = mean;
                    v.gap.var = var;
                }
            }
            if let (Some(bins), Some(expected), Some(credited), Some(day)) =
                (r.array::<24>(), r.u32(), r.u32(), r.u32())
            {
                v.rhythm = crate::spirit::rhythm::Rhythm::from_parts(bins, expected, credited, day);
            }
        }
        pet::SPIRIT_SEEN => {
            if let (Some(food), Some(toys), Some(accessories)) = (r.u32(), r.u16(), r.u32()) {
                ctx.spirit.seen = crate::spirit::novelty::Seen { food, toys, accessories, ready: true };
            }
        }
        pet::SPIRIT_MOOD => {
            if let (Some(v), Some(a), Some(m), Some(d)) = (r.u8(), r.u8(), r.u8(), r.u8()) {
                ctx.spirit.mood = crate::spirit::mood::Mood::from_saved(
                    i8_to_unit(v),
                    i8_to_unit(a),
                    i8_to_unit(m),
                    i8_to_unit(d),
                );
            }
        }
        pet::SPIRIT_HABITS => {
            if let Some(day) = r.u32() {
                ctx.spirit.faded_day = (day != 0).then_some(day);
            }
            let n = r.u8().unwrap_or(0) as usize;
            let aff = &mut ctx.spirit.habits.affinity;
            for i in 0..n {
                let Some(b) = r.u8() else { break };
                if let Some(a) = aff.get_mut(i) {
                    *a = i8_to_unit(b).clamp(-1.0, 1.0);
                }
            }
        }
        pet::SPIRIT_LIKINGS => {
            let h = &mut ctx.spirit.habits;
            for run in [&mut h.toys[..], &mut h.food[..], &mut h.rooms[..]] {
                let n = r.u8().unwrap_or(0) as usize;
                for i in 0..n {
                    let Some(b) = r.u8() else { break };
                    if let Some(v) = run.get_mut(i) {
                        *v = i8_to_unit(b).clamp(-1.0, 1.0);
                    }
                }
            }
            let n = r.u8().unwrap_or(0) as usize;
            for i in 0..n {
                let (Some(x), Some(sd), Some(wt)) = (r.u16(), r.u8(), r.u8()) else { break };
                if let Some(sp) = h.spots.get_mut(i) {
                    let sd = sd as f32;
                    *sp = crate::spirit::habits::Spot { x: x as i16 as f32, var: sd * sd, weight: wt as f32 / 255.0 };
                }
            }
        }
        pet::SPIRIT_MOMENTS => {
            use crate::spirit::moments::{Kind, Moment};
            let Some(rolled) = r.u32() else { return };
            ctx.spirit.moments.rolled = (rolled != u32::MAX).then_some(rolled);
            let mut ring = Vec::new();
            r.records(|mut rec| {
                let (Some(kind), Some(day), Some(strength)) = (rec.u8(), rec.u16(), rec.u8()) else {
                    return;
                };
                // A kind this firmware doesn't know is skipped.
                let Some(kind) = Kind::from_id(kind) else {
                    return;
                };
                let _ = ring.push(Moment { kind, day: day as u32, strength });
            });
            ctx.spirit.moments.ring = ring;
        }
        pet::SPIRIT_MIND => {
            use crate::spirit::mind::{Record, PATTERNS};
            let hash_record = |mut rec: Reader| match (rec.u8(), rec.u32(), rec.u16()) {
                (Some(bits), Some(nonce), Some(goal)) => Some(Record { bits, nonce, goal }),
                _ => None,
            };
            let (Some(goal), Some(tried), Some(solved), Some(stretches)) =
                (r.u16(), r.u32(), r.u16(), r.u16())
            else {
                return;
            };
            let mind = &mut ctx.spirit.mind;
            mind.goal = goal;
            mind.tried = tried;
            mind.solved = solved;
            mind.stretches = stretches;
            let best = r.u8().and_then(|len| r.bytes(len as usize)).map(Reader::new).and_then(hash_record);
            if let Some(best) = best.filter(|b| b.goal == goal) {
                mind.best = best;
            }
            let mut i = 0;
            r.records(|rec| {
                // Patterns this firmware doesn't know are skipped.
                if let (Some(rec), true) = (hash_record(rec), i < PATTERNS) {
                    mind.trophies[i] = rec;
                }
                i += 1;
            });
        }
        pet::SPIRIT_BRAIN => {
            use crate::spirit::brain::{Brain, Cell, KEPT, PACKED};
            if r.u8() != Some(BRAIN_LAYOUT) {
                return;
            }
            let mut brain = Brain::new();
            for c in brain.cells[..KEPT].iter_mut() {
                let mut packed = [0; PACKED];
                for b in packed.iter_mut() {
                    let Some(x) = r.u8() else { return };
                    *b = x;
                }
                *c = Cell::unpack(&packed);
            }
            brain.wake();
            ctx.spirit.brain = brain;
        }
        pet::SPIRIT_PLACE => {
            if let (Some(mean), Some(var)) = (r.f32(), r.f32()) {
                if mean.is_finite() && var.is_finite() && var >= 0.0 {
                    ctx.spirit.place.novelty.mean = mean;
                    ctx.spirit.place.novelty.var = var;
                }
            }
        }
        _ => {}
    });
    // Only an owned accessory in wearable condition can be worn (fields may
    // arrive in any order, so check once at the end).
    if let Some(worn) = ctx.accessory_worn {
        if !ctx.find_accessory(worn).is_some_and(|a| a.condition > 0) {
            ctx.accessory_worn = None;
        }
    }
}

/// Apply a WORLD section body to `ctx`. Fields absent from the body keep
/// their current values.
pub fn decode_world(body: &[u8], ctx: &mut GameContext) {
    let mut next_id = None;
    fields(body, |tag, mut r| match tag {
        world::CLOCK => {
            // Each step stops at the end of what was written.
            let _ = (|| {
                ctx.time_hours = r.u8()?;
                ctx.time_minutes = r.u8()?;
                ctx.day_number = r.u32()?;
                ctx.season_offset = r.u16()?;
                if let Some(s) = season_from_id(r.u8()?) {
                    ctx.season = s;
                }
                ctx.moon_phase = r.u8()? % 8;
                Some(())
            })();
        }
        world::WEATHER => {
            let _ = (|| {
                if let Some(w) = weather_from_id(r.u8()?) {
                    ctx.weather = w;
                }
                ctx.temperature = r.f32()?;
                ctx.weather_step = r.u32()?;
                ctx.weather_timer = r.f32()?;
                ctx.meteor_shower_timer = r.f32()?;
                Some(())
            })();
        }
        world::TIME_SPEED => {
            if let Some(v) = r.f32() {
                ctx.time_speed = v;
            }
        }
        world::PLANTS => {
            ctx.plants.clear();
            r.records(|rec| {
                if let Some(p) = decode_plant(rec) {
                    let _ = ctx.plants.push(p);
                }
            });
        }
        world::NEXT_PLANT_ID => next_id = r.u32(),
        world::SCORES => {
            let _ = (|| {
                ctx.zoomies_high_score = r.i32()?;
                ctx.maze_best_time = r.i32()?;
                ctx.snake_high_score = r.i32()?;
                ctx.memory_best_score = r.i32()?;
                ctx.meowltiply_high_score = r.i32()?;
                ctx.cattree_high_score = r.u32()?;
                ctx.balancing_high_score = r.u32()?;
                ctx.breakout_high_score = r.u32()?;
                ctx.pestcontrol_high_score = r.u32()?;
                ctx.meowteor_high_score = r.u32()?;
                ctx.herding_best_level = r.u32()?;
                ctx.treattoss_high_score = r.u32()?;
                Some(())
            })();
        }
        world::SUDOKAT => {
            let Some(difficulty) = r.u8() else {
                return;
            };
            ctx.sudokat_difficulty = difficulty.min(2);
            ctx.sudokat_givens = [0; 81];
            ctx.sudokat_entries = [0; 81];
            let rest = &r.b[1..];
            let (Some(givens), Some(entries)) =
                (unpack_cells(rest), rest.get(41..).and_then(unpack_cells))
            else {
                return;
            };
            // Same consistency rule as the v0 loader: an entry never sits on
            // a given. Drop a malformed board rather than load it.
            if givens.iter().zip(entries.iter()).any(|(&g, &e)| g != 0 && e != 0) {
                return;
            }
            ctx.sudokat_givens = givens;
            ctx.sudokat_entries = entries;
        }
        world::WIFI_FAMILIAR => decode_wifi(r, &mut ctx.wifi_familiar),
        world::WIFI_RECENT => decode_wifi(r, &mut ctx.wifi_recent),
        world::BLE_FAMILIAR => decode_wifi(r, &mut ctx.ble_familiar),
        world::BLE_RECENT => decode_wifi(r, &mut ctx.ble_recent),
        world::SCAN_STARTED => {
            if let Some(v) = r.u8() {
                ctx.scan_started = v != 0;
            }
        }
        world::SNOW => {
            if let Some(v) = r.f32() {
                // Missing (an older save) leaves the ground bare.
                ctx.snow_depth = if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
            }
        }
        world::WEATHER_STATION => {
            let _ = (|| {
                let flags = r.u8()?;
                ctx.weather_station.owned = bit(flags, 0);
                ctx.weather_station.damaged = bit(flags, 1);
                ctx.weather_station.installed_day = r.u32()?;
                Some(())
            })();
        }
        world::TEMP_HISTORY => {
            let _ = (|| {
                use crate::temp_history::{TempHistory, HISTORY_DAYS};
                let today = r.varint()?;
                let so_far = (r.u8()? as i8, r.u8()? as i8);
                let mut past = [None; HISTORY_DAYS];
                for day in past.iter_mut() {
                    let (hi, lo) = (r.u8()? as i8, r.u8()? as i8);
                    if hi != NO_TEMP {
                        *day = Some((hi, lo));
                    }
                }
                ctx.temp_history = TempHistory::restore(today, so_far, past.into_iter());
                Some(())
            })();
        }
        world::LITTERBOX => {
            if let Some(uses) = r.u8() {
                ctx.litterbox.uses = uses.min(crate::litterbox::FULL_USES);
                ctx.litterbox.due_at = r.u32().unwrap_or(0);
            }
        }
        world::EXTRAS => {
            if let Some(flags) = r.u8() {
                ctx.telescope = bit(flags, 0);
                ctx.crystal_ball = bit(flags, 1);
            }
        }
        _ => {}
    });
    ctx.next_plant_id = match next_id {
        Some(id) => id,
        None => ctx.plants.iter().map(|p| p.id + 1).max().unwrap_or(ctx.next_plant_id),
    };
}

fn decode_plant(mut r: Reader) -> Option<Plant> {
    let id = r.varint()?;
    let scene = scene_from_id(r.u8()?).unwrap_or(SceneId::Inside);
    let stage = stage_from_id(r.u8()?).unwrap_or(PlantStage::Young);
    let seed_layer = r.u8()?;
    let pot_flags = r.u8()?;
    let mut plant = Plant {
        id,
        seed: seed_from_id(seed_layer & 0x0F),
        scene,
        layer: layer_from_id(seed_layer >> 4).unwrap_or(PlantLayer::Midground),
        x: 0,
        y_snap: 0,
        pot: pot_from_id(pot_flags & 0x0F).unwrap_or(PotKind::Small),
        stage,
        age_hours: 0,
        water_debt: 0.0,
        fertilizer: 0.0,
        planted_day: None,
        mirror: bit(pot_flags, 4),
        aged: bit(pot_flags, 5),
    };
    // Everything after the fixed bytes is optional, oldest first.
    let _ = (|| {
        plant.x = r.zigzag()?;
        plant.y_snap = r.zigzag()?;
        plant.age_hours = r.varint()?;
        plant.water_debt = from_fixed(r.varint()?, WATER_SCALE);
        plant.fertilizer = from_fixed(r.varint()?, FERT_SCALE);
        plant.planted_day = r.varint()?.checked_sub(1);
        Some(())
    })();
    Some(plant)
}

fn decode_wifi<const N: usize>(r: Reader, dst: &mut Vec<WifiEntry, N>) {
    dst.clear();
    r.records(|mut rec| {
        let (Some(bssid), Some(count), Some(ssid)) = (rec.array::<6>(), rec.f32(), rec.short_str())
        else {
            return;
        };
        let mut entry = WifiEntry {
            bssid,
            ssid: String::new(),
            count,
        };
        push_truncated(&mut entry.ssid, ssid);
        let _ = dst.push(entry);
    });
}
