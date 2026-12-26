//! The genome's gene map: each gene is read from its own stretch of
//! bases, and nothing outside that stretch changes it.

#![cfg(feature = "desktop")]

use catode32_core::pet_seed::{derive_favorites, DerivedFavorites, Gene};

const SEEDS: [u64; 4] = [0x1234_5678_9ABC_DEF0, 1, u64::MAX, 0xDEAD_BEEF_0BAD_F00D];

/// What `g` came out as, favourite and least favourite both.
fn value(f: &DerivedFavorites, g: Gene) -> (u32, u32) {
    match g {
        Gene::Gender => (f.pet_gender as u32, 0),
        Gene::StarSign => (f.star_sign as u32, 0),
        Gene::Weather => (f.fav_weather as u32, 0),
        Gene::Meal => (f.fav_meal as u32, f.least_fav_meal as u32),
        Gene::Snack => (f.fav_snack as u32, f.least_fav_snack as u32),
        Gene::Toy => (f.fav_toy as u32, f.least_fav_toy as u32),
        Gene::Room => (f.fav_location as u32, f.least_fav_location as u32),
    }
}

#[test]
fn a_gene_reads_only_its_own_bases() {
    for seed in SEEDS {
        let born = derive_favorites(seed);
        for bit in 0..64 {
            let flipped = derive_favorites(seed ^ (1u64 << bit));
            for g in Gene::ALL {
                if g.mask() & (1u64 << bit) == 0 {
                    assert_eq!(value(&flipped, g), value(&born, g), "{seed:x}: bit {bit} changed {g:?}");
                }
            }
        }
    }
    let covered = Gene::ALL.iter().fold(0u64, |m, g| m | g.mask());
    assert_eq!(covered, u64::MAX, "every base belongs to a gene");
}
