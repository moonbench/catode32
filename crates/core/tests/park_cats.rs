//! Littermates at the park: who they are, when they come, and a trip to
//! the park with one there giving our pet a playdate's company.

#![cfg(feature = "desktop")]

use std::collections::HashSet;

use catode32_core::{
    behavior::BehaviorId,
    context::GameContext,
    input::{ButtonPin, Buttons},
    led::Led,
    littermates::{from_litter, park_day, stand_ins},
    pet_seed::{derive_favorites, PetGender},
    scene::{SceneId, SceneManager},
};

const SEED: u64 = 0x0DDB_A11C_A7F0_0D00;

fn buttons() -> Buttons {
    Buttons::new([0, 1, 2, 3, 4, 5, 6, 7].map(ButtonPin::new))
}

#[test]
fn stand_ins_are_fixed_and_distinct() {
    let a = stand_ins(SEED, "Biscuit");
    assert_eq!(a, stand_ins(SEED, "Biscuit"), "same cat, same siblings");
    assert_eq!(a.len(), 3);
    let names: HashSet<&str> = a.iter().map(|l| l.name.as_str()).collect();
    let outfits: HashSet<_> = a.iter().map(|l| l.accessory.id()).collect();
    assert_eq!((names.len(), outfits.len()), (3, 3), "{a:?}");
    assert!(a.iter().all(|l| l.name.as_str() != "Biscuit" && l.seed != SEED));
    let genders: HashSet<_> = a.iter().map(|l| derive_favorites(l.seed).pet_gender == PetGender::Tom).collect();
    assert_eq!(genders.len(), 2, "both genders");
    assert_ne!(a, stand_ins(SEED + 1, "Biscuit"), "another cat, other siblings");
}

#[test]
fn adoption_keeps_the_names_it_showed() {
    let litter = from_litter(&[(11, "Pip"), (22, "Mochi"), (33, "Juniper")]);
    let names: Vec<&str> = litter.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["Pip", "Mochi", "Juniper"]);
    assert_eq!(litter.iter().map(|l| l.accessory.id()).collect::<HashSet<_>>().len(), 3);
}

#[test]
fn a_different_littermate_on_different_days() {
    let litter = stand_ins(SEED, "Biscuit");
    let mut who = HashSet::new();
    let mut empty = 0;
    for day in 0..200 {
        let today = park_day(SEED, day, &litter);
        assert_eq!(today, park_day(SEED, day, &litter), "same day, same answer");
        match today {
            Some(d) => {
                who.insert(d.index);
                // All daytime.
                assert_eq!((d.from_min, d.to_min), (8 * 60, 17 * 60), "{d:?}");
            }
            None => empty += 1,
        }
    }
    assert_eq!(who.len(), 3, "every littermate comes some day");
    assert!((20..=90).contains(&empty), "{empty} of 200 days nobody came");
    assert_eq!(park_day(SEED, 5, &[]), None, "no littermates, nobody comes");
}

/// A trip to the park on a day a littermate is there: it comes over, the
/// two sniff hello and do something together, and the time counts toward
/// their friendship.
#[test]
fn a_park_trip_with_a_littermate_is_a_playdate() {
    let mut ctx = GameContext::new(Led::new());
    ctx.reseed(SEED);
    ctx.littermates = stand_ins(SEED, "Biscuit");
    let (day, today) = (0..50).find_map(|d| park_day(SEED, d, &ctx.littermates).map(|t| (d, t))).unwrap();
    ctx.day_number = day;
    ctx.time_hours = (today.from_min / 60 + 1) as u8;
    ctx.time_minutes = 0;
    let littermate = ctx.littermates[today.index].clone();

    let mut manager = SceneManager::new(&mut ctx, SceneId::VacationPark);
    let mut b = buttons();
    let (mut greeted, mut together, mut met) = (false, false, false);
    let dt = 1.0 / 12.0;
    let mut t = 0.0;
    while t < 12.0 * 60.0 && !(greeted && together) {
        manager.update(&mut ctx, &mut b, dt);
        t += dt;
        let Some(room) = manager.location_mut() else { break };
        let Some(cat) = room.park_cat() else { continue };
        met = true;
        assert_eq!(cat.id, littermate.id());
        assert_eq!(cat.accessory, littermate.accessory);
        let ours = room.current_behavior_id();
        greeted |= ours == BehaviorId::Greeting && cat.behavior() == BehaviorId::Greeting;
        together |= ours == BehaviorId::Together && cat.behavior() == BehaviorId::Together;
    }
    assert!(met, "the littermate was at the park");
    assert!(greeted, "they sniffed hello");
    assert!(together, "they did something together");

    assert_eq!(ctx.friendship_secs(&littermate.id()), 0.0);
    manager.swap_to(&mut ctx, SceneId::Inside);
    let secs = ctx.friendship_secs(&littermate.id());
    assert!(secs > 5.0, "time together counted: {secs}");
    let friend = ctx.friends.iter().find(|f| f.id == littermate.id()).unwrap();
    assert_eq!(friend.name, littermate.name);
}

