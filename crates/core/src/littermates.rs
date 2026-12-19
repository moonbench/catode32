//! The cat's littermates: the kittens not chosen at adoption. They live
//! nearby and now and then turn up at the park, where the cat can meet and
//! play with them as it would on a playdate (see
//! [`crate::entities::park_cat`]).
//!
//! Each is kept by its genome, like any other pet, so the friendship
//! (`GameContext::friends`, by [`crate::social_msg::PetId`]) grows the same
//! way. Its name and its signature accessory are stored rather than worked
//! out again from the seed, so a later change to either can't change a cat
//! the player already knows.
//!
//! Cats adopted before littermates were saved get stand-ins: three siblings
//! worked out from their own genome ([`stand_ins`]), saved from then on.
//!
//! Pure, so it's tested on the host.

use heapless::{String, Vec};

use crate::{
    assets::accessories::AccessoryId,
    context::{GameContext, PET_NAME_MAX},
    pet_names,
    pet_seed::{absorb, derive_favorites, derive_trait_offsets, next_expanded, PetGender},
    social_msg::{pet_id, PetId},
};

/// How many littermates a cat has: the litter is four.
pub const LITTERMATES_MAX: usize = 3;

/// One littermate.
#[derive(Clone, Debug, PartialEq)]
pub struct Littermate {
    /// Its genome.
    pub seed: u64,
    pub name: String<PET_NAME_MAX>,
    /// What it always wears, so the player can tell it apart.
    pub accessory: AccessoryId,
}

impl Littermate {
    pub fn new(seed: u64, name: &str, accessory: AccessoryId) -> Self {
        let mut n = String::new();
        for c in name.chars() {
            if n.push(c).is_err() {
                break;
            }
        }
        Self { seed, name: n, accessory }
    }

    /// The id its friendship is kept under.
    pub fn id(&self) -> PetId {
        pet_id(self.seed)
    }

    /// How outgoing it is, 0-100: how often it comes to the park, and
    /// how keen it is to come over and play.
    pub fn sociability(&self) -> f32 {
        50.0 + derive_trait_offsets(self.seed)[4] as f32
    }

    /// How playful it is, 0-100, from its curiosity and courage.
    pub fn playfulness(&self) -> f32 {
        let offs = derive_trait_offsets(self.seed);
        50.0 + (offs[0] + offs[3]) as f32
    }
}

/// Accessories a littermate may wear: ones that are easy to spot.
const SIGNATURES: &[AccessoryId] = &[
    AccessoryId::Bandana,
    AccessoryId::Scarf,
    AccessoryId::CollarBell,
    AccessoryId::Hairbow,
    AccessoryId::Flower,
    AccessoryId::Visor,
    AccessoryId::Cape,
    AccessoryId::Bowtie,
];

/// Give each of `seeds` its own signature accessory.
fn signatures(seeds: &[u64]) -> Vec<AccessoryId, LITTERMATES_MAX> {
    let mut out: Vec<AccessoryId, LITTERMATES_MAX> = Vec::new();
    for &seed in seeds.iter().take(LITTERMATES_MAX) {
        let start = ((seed >> 12) as usize) % SIGNATURES.len();
        let pick = (0..SIGNATURES.len())
            .map(|i| SIGNATURES[(start + i) % SIGNATURES.len()])
            .find(|a| !out.contains(a))
            .unwrap_or(SIGNATURES[start]);
        let _ = out.push(pick);
    }
    out
}

/// The littermates from an adoption: the candidates not chosen, each as
/// `(seed, name)` as the adoption screen showed it.
pub fn from_litter(others: &[(u64, &str)]) -> Vec<Littermate, LITTERMATES_MAX> {
    let seeds: Vec<u64, LITTERMATES_MAX> = others.iter().take(LITTERMATES_MAX).map(|o| o.0).collect();
    let accessories = signatures(&seeds);
    others
        .iter()
        .zip(accessories.iter())
        .map(|(&(seed, name), &acc)| Littermate::new(seed, name, acc))
        .collect()
}

/// Mixed into the genome so stand-ins don't share a stream with anything
/// else derived from it.
const STAND_IN_SALT: u64 = 0x4C49_5454_4552_0001;

/// Three siblings for a cat adopted before littermates were saved, worked
/// out from its genome: always the same three for the same cat. Both
/// genders, distinct names, none named `own_name`.
pub fn stand_ins(pet_seed: u64, own_name: &str) -> Vec<Littermate, LITTERMATES_MAX> {
    let mut root = pet_seed;
    absorb(&mut root, STAND_IN_SALT);
    let mut picked: Vec<(u64, &'static str), LITTERMATES_MAX> = Vec::new();
    let (mut toms, mut queens) = (0, 0);
    for _ in 0..256 {
        if picked.is_full() {
            break;
        }
        let seed = next_expanded(&mut root);
        if seed == pet_seed {
            continue;
        }
        let gender = derive_favorites(seed).pet_gender;
        // At most two of one gender.
        let count = match gender {
            PetGender::Tom => &mut toms,
            PetGender::Queen => &mut queens,
        };
        if *count >= 2 {
            continue;
        }
        let names = match gender {
            PetGender::Tom => pet_names::TOM_NAMES,
            PetGender::Queen => pet_names::QUEEN_NAMES,
        };
        let name = pet_names::pick_name(seed, names);
        if name.eq_ignore_ascii_case(own_name) || picked.iter().any(|p| p.1 == name) {
            continue;
        }
        *count += 1;
        let _ = picked.push((seed, name));
    }
    from_litter(&picked)
}

/// A littermate's day at the park.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ParkDay {
    /// Which littermate.
    pub index: usize,
    /// Game minutes after midnight it arrives, and leaves.
    pub from_min: u16,
    pub to_min: u16,
}

impl ParkDay {
    /// It's at the park at `minute` (after midnight).
    pub fn covers(&self, minute: u16) -> bool {
        (self.from_min..self.to_min).contains(&minute)
    }
}

/// Mixed into the day's roll.
const PARK_SALT: u64 = 0x5041_524B_0000_0001;
/// Share of days nobody comes, out of 100.
const NOBODY_PERCENT: u64 = 25;
/// The hours a littermate is at the park on its days: all daytime, so
/// any trip then finds it.
const ARRIVE_HOUR: u16 = 8;
const LEAVE_HOUR: u16 = 17;

/// Who (if anyone) comes to the park on game day `day`, and when: about
/// three days in four, one littermate from 08:00 to 17:00, the more
/// sociable ones more often. The same answer every time.
pub fn park_day(pet_seed: u64, day: u32, littermates: &[Littermate]) -> Option<ParkDay> {
    if littermates.is_empty() {
        return None;
    }
    let mut state = pet_seed;
    absorb(&mut state, PARK_SALT ^ day as u64);
    let roll = next_expanded(&mut state);
    if roll % 100 < NOBODY_PERCENT {
        return None;
    }
    let weights: Vec<u64, LITTERMATES_MAX> =
        littermates.iter().map(|l| l.sociability().max(10.0) as u64).collect();
    let total: u64 = weights.iter().sum();
    let mut r = next_expanded(&mut state) % total.max(1);
    let mut index = 0;
    for (i, w) in weights.iter().enumerate() {
        if r < *w {
            index = i;
            break;
        }
        r -= w;
    }
    Some(ParkDay { index, from_min: ARRIVE_HOUR * 60, to_min: LEAVE_HOUR * 60 })
}

/// The littermate at the park right now, if any. Never during a playdate:
/// the cat already has company.
pub fn at_park_now(ctx: &GameContext) -> Option<&Littermate> {
    if ctx.visit.is_some() {
        return None;
    }
    let day = park_day(ctx.pet_seed, ctx.day_number, &ctx.littermates)?;
    let minute = ctx.time_hours as u16 * 60 + ctx.time_minutes as u16;
    day.covers(minute).then(|| ctx.littermates.get(day.index)).flatten()
}
