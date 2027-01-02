//! Pet seed to personality / favorites derivation.

use crate::t;

use crate::{
    context::{FoodItem, ToyVariant},
    rand::xorshift32,
    scene::SceneId,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PetGender {
    Tom,
    Queen,
}

/// Translated pronouns for writing about the pet. Lowercase forms are
/// derived from the translated uppercase ones so languages with different
/// pronouns (e.g. es "Ella" → "ella", de "Sie" → "sie") work.
pub struct Pronouns {
    /// "She" / "He".
    pub she: &'static str,
    /// "Her" / "His".
    pub her_cap: &'static str,
    /// "queen" / "tom".
    pub noun: &'static str,
    pub she_l: heapless::String<8>,
    pub her: heapless::String<8>,
}

impl PetGender {
    /// Pronouns for a pet of this gender; an unknown one reads as a queen.
    pub fn pronouns(gender: Option<PetGender>) -> Pronouns {
        let (she, her_cap, noun) = match gender.unwrap_or(PetGender::Queen) {
            PetGender::Tom => (t!("He"), t!("His"), t!("tom")),
            PetGender::Queen => (t!("She"), t!("Her"), t!("queen")),
        };
        Pronouns {
            she,
            her_cap,
            noun,
            she_l: crate::i18n::to_lower(she),
            her: crate::i18n::to_lower(her_cap),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum StarSign {
    Aries = 0,
    Taurus,
    Gemini,
    Cancer,
    Leo,
    Virgo,
    Libra,
    Scorpio,
    Sagittarius,
    Capricorn,
    Aquarius,
    Pisces,
}

impl StarSign {
    pub fn from_index(idx: u32) -> Self {
        Self::ALL[(idx as usize) % Self::ALL.len()]
    }

    pub const ALL: [StarSign; 12] = [
        StarSign::Aries,
        StarSign::Taurus,
        StarSign::Gemini,
        StarSign::Cancer,
        StarSign::Leo,
        StarSign::Virgo,
        StarSign::Libra,
        StarSign::Scorpio,
        StarSign::Sagittarius,
        StarSign::Capricorn,
        StarSign::Aquarius,
        StarSign::Pisces,
    ];
}

crate::enum_str_method! {
    /// Stable English identifier used as the save-file serialization key.
    /// Do not translate — saves would break across language changes.
    StarSign::name;
    Aries       => "Aries",
    Taurus      => "Taurus",
    Gemini      => "Gemini",
    Cancer      => "Cancer",
    Leo         => "Leo",
    Virgo       => "Virgo",
    Libra       => "Libra",
    Scorpio     => "Scorpio",
    Sagittarius => "Sagittarius",
    Capricorn   => "Capricorn",
    Aquarius    => "Aquarius",
    Pisces      => "Pisces",
}

crate::enum_str_method! {
    /// Translated display label for UI rendering.
    StarSign::label;
    Aries       => t!("Aries"),
    Taurus      => t!("Taurus"),
    Gemini      => t!("Gemini"),
    Cancer      => t!("Cancer"),
    Leo         => t!("Leo"),
    Virgo       => t!("Virgo"),
    Libra       => t!("Libra"),
    Scorpio     => t!("Scorpio"),
    Sagittarius => t!("Sagittarius"),
    Capricorn   => t!("Capricorn"),
    Aquarius    => t!("Aquarius"),
    Pisces      => t!("Pisces"),
}

crate::enum_str_method! {
    /// Legacy ASCII lowercase used in a few places that still need a
    /// `&'static str`. Prefer `to_lower(s.label())` for new code so the
    /// embedded form respects the active translation.
    StarSign::lower_name;
    Aries       => "aries",
    Taurus      => "taurus",
    Gemini      => "gemini",
    Cancer      => "cancer",
    Leo         => "leo",
    Virgo       => "virgo",
    Libra       => "libra",
    Scorpio     => "scorpio",
    Sagittarius => "sagittarius",
    Capricorn   => "capricorn",
    Aquarius    => "aquarius",
    Pisces      => "pisces",
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Temperament {
    Bold = 0,
    Loyal,
    Mischievous,
    Curious,
    Sociable,
}

impl Temperament {
    pub fn from_dominant_index(idx: usize) -> Self {
        match idx {
            0 => Temperament::Bold,
            1 => Temperament::Loyal,
            2 => Temperament::Mischievous,
            3 => Temperament::Curious,
            _ => Temperament::Sociable,
        }
    }
}

crate::enum_str_method! {
    Temperament::label;
    Bold        => t!("Bold"),
    Loyal       => t!("Loyal"),
    Mischievous => t!("Mischievous"),
    Curious     => t!("Curious"),
    Sociable    => t!("Sociable"),
}

crate::enum_str_method! {
    Temperament::lower_label;
    Bold        => "bold",
    Loyal       => "loyal",
    Mischievous => "mischievous",
    Curious     => "curious",
    Sociable    => "sociable",
}

pub fn fav_weather_from_index(idx: u32) -> crate::context::FavWeather {
    use crate::context::FavWeather;
    match idx % 4 {
        0 => FavWeather::Sunny,
        1 => FavWeather::Rainy,
        2 => FavWeather::Snowy,
        _ => FavWeather::Overcast,
    }
}

const MEALS: [FoodItem; 14] = [
    FoodItem::Kibble,
    FoodItem::Cod,
    FoodItem::Haddock,
    FoodItem::Trout,
    FoodItem::Shrimp,
    FoodItem::Herring,
    FoodItem::Turkey,
    FoodItem::Tuna,
    FoodItem::Salmon,
    FoodItem::Chicken,
    FoodItem::Liver,
    FoodItem::Beef,
    FoodItem::Lamb,
    FoodItem::Mackerel,
];

const SNACKS: [FoodItem; 9] = [
    FoodItem::Carrots,
    FoodItem::Pumpkin,
    FoodItem::Treats,
    FoodItem::FishBite,
    FoodItem::Eggs,
    FoodItem::Nugget,
    FoodItem::Milk,
    FoodItem::ChewStick,
    FoodItem::Puree,
];

const TOY_VARIANTS: [ToyVariant; 7] = [
    ToyVariant::String_,
    ToyVariant::Feather,
    ToyVariant::Ball,
    ToyVariant::Laser,
    ToyVariant::Mouse,
    ToyVariant::Bubbles,
    ToyVariant::FeatherBall,
];

const LOCATIONS: [SceneId; 4] = [
    SceneId::Outside,
    SceneId::Kitchen,
    SceneId::Treehouse,
    SceneId::Bedroom,
];

const TRAIT_MAGNITUDE: u32 = 10;
const PERSONALITY_TRAITS: usize = 5;

/// Fold `word` into `state`. Each step is invertible, so absorbing more data
/// never shrinks the entropy already held; the multiply keeps it non-linear.
pub fn absorb(state: &mut u64, word: u64) {
    let mut s = (*state ^ word).rotate_left(23);
    s = s.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    *state = s ^ (s >> 29);
}

/// Splitmix64 step: the next pet seed derived from a root `state`. The
/// constant increment means a zero state is not a fixed point.
pub fn next_expanded(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Returns five `(courage, loyalty, mischievousness, curiosity, sociability)`
/// offsets (mischief is applied negated, to manners) in roughly `[-TRAIT_MAGNITUDE, +TRAIT_MAGNITUDE]`, mean-centered.
/// Drawn from the whole genome (its halves folded together), as temperament
/// is in real cats: no one stretch of bases decides it.
pub fn derive_trait_offsets(seed: u64) -> [i32; PERSONALITY_TRAITS] {
    let mut state = ((seed ^ (seed >> 32)) & 0xFFFF_FFFF) as u32;
    if state == 0 {
        state = 1;
    }
    let span = 2 * TRAIT_MAGNITUDE + 1;
    let mut raw = [0u32; PERSONALITY_TRAITS];
    for slot in raw.iter_mut() {
        *slot = xorshift32(&mut state) % span;
    }
    let mean: u32 = raw.iter().sum::<u32>() / PERSONALITY_TRAITS as u32;
    let mut out = [0i32; PERSONALITY_TRAITS];
    for (i, &v) in raw.iter().enumerate() {
        out[i] = v as i32 - mean as i32;
    }
    out
}

#[derive(Clone, Copy)]
pub struct DerivedFavorites {
    pub pet_gender: PetGender,
    pub fav_weather: crate::context::FavWeather,
    pub star_sign: StarSign,
    pub fav_meal: FoodItem,
    pub least_fav_meal: FoodItem,
    pub fav_snack: FoodItem,
    pub least_fav_snack: FoodItem,
    pub fav_toy: ToyVariant,
    pub least_fav_toy: ToyVariant,
    pub fav_location: SceneId,
    pub least_fav_location: SceneId,
}

/// Who the cat is and what it likes, each gene read from its own stretch
/// of the genome ([`Gene::bases`]). Saved at adoption, so changing this
/// (or growing a list) only ever affects cats adopted afterwards.
pub fn derive_favorites(seed: u64) -> DerivedFavorites {
    let gender = if read(seed, Gene::Gender) % 2 == 0 {
        PetGender::Tom
    } else {
        PetGender::Queen
    };
    let fav_weather = fav_weather_from_index(read(seed, Gene::Weather));
    let star_sign = StarSign::from_index(read(seed, Gene::StarSign));

    /// A favourite and a least favourite, never the same.
    fn pick_two<T: Copy, const N: usize>(items: &[T; N], v: u32) -> (T, T) {
        let n = N as u32;
        let fi = v % n;
        let li = (fi + 1 + (v / n) % (n - 1)) % n;
        (items[fi as usize], items[li as usize])
    }

    let (fav_meal, least_fav_meal) = pick_two(&MEALS, read(seed, Gene::Meal));
    let (fav_snack, least_fav_snack) = pick_two(&SNACKS, read(seed, Gene::Snack));
    let (fav_toy, least_fav_toy) = pick_two(&TOY_VARIANTS, read(seed, Gene::Toy));
    let (fav_location, least_fav_location) = pick_two(&LOCATIONS, read(seed, Gene::Room));

    DerivedFavorites {
        pet_gender: gender,
        fav_weather,
        star_sign,
        fav_meal,
        least_fav_meal,
        fav_snack,
        least_fav_snack,
        fav_toy,
        least_fav_toy,
        fav_location,
        least_fav_location,
    }
}

/// The genome as 32 bases, read from the top bit down, two bits each.
pub const BASES: usize = 32;

/// Something the genome decides at birth, from its own stretch of bases.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gene {
    Gender,
    StarSign,
    Weather,
    Meal,
    Snack,
    Toy,
    Room,
}

impl Gene {
    pub const ALL: [Gene; 7] = [
        Gene::Gender,
        Gene::StarSign,
        Gene::Weather,
        Gene::Meal,
        Gene::Snack,
        Gene::Toy,
        Gene::Room,
    ];

    /// The stretch this gene is read from: `(first base, how many)`.
    /// Neighbours share a base or two, as overlapping genes do. Each is
    /// wide enough for its list to grow to dozens (meals and snacks to
    /// hundreds) and still come out near even.
    pub const fn bases(self) -> (usize, usize) {
        match self {
            Gene::Gender => (0, 1),
            Gene::StarSign => (1, 5),
            Gene::Weather => (5, 4),
            Gene::Meal => (9, 8),
            Gene::Snack => (15, 7),
            Gene::Toy => (22, 6),
            Gene::Room => (26, 6),
        }
    }

    /// The genome's bits in this gene's stretch.
    pub const fn mask(self) -> u64 {
        let (first, count) = self.bases();
        let bits = 2 * count as u32;
        ((1u64 << bits) - 1) << (64 - 2 * (first + count) as u32)
    }
}

/// Gene `g`'s stretch of `seed`, stirred so every base in it counts. Each
/// stirring step is a bijection on the stretch's bits, so its readings
/// stay distinct and spread over the gene's choices as evenly as division
/// allows (a one-base gender is exactly half and half).
fn read(seed: u64, g: Gene) -> u32 {
    let (first, count) = g.bases();
    let bits = 2 * count as u32;
    let m = (1u32 << bits) - 1;
    let mut v = (seed >> (64 - 2 * (first + count) as u32)) as u32 & m;
    let salt = (g as u32 + 1).wrapping_mul(0x9E37_79B9);
    for k in 0..2 {
        v ^= salt.rotate_left(11 * k) & m;
        v = v.wrapping_mul(0x2C1B_3C6D) & m;
        v ^= v >> (bits / 2);
    }
    v
}
