//! A `GameContext` with every saved list full and every field set to a
//! distinctive value. Used for save-size budgets and round-trip tests, and
//! (run against the v0 encoder) to produce `fixtures/v0_maxed.json`.

use catode32_core::{
    assets::accessories::{AccessoryId, ALL_ACCESSORIES},
    assets::character::PoseId,
    littermates::Littermate,
    assets::plants::{PlantStage, PotKind},
    context::{
        AccessoryEntry, FavWeather, FoodItem, FriendEntry, GameContext, MealEntry, ToyEntry, ToyVariant,
        WifiEntry, BLE_FAMILIAR_MAX, BLE_RECENT_MAX, FOOD_ITEM_COUNT, FRIENDS_MAX, MAX_PLANTS, WIFI_FAMILIAR_MAX,
        WIFI_RECENT_MAX,
    },
    led::Led,
    pet_seed::{PetGender, StarSign},
    plant_system::{Plant, PlantLayer},
    scene::SceneId,
    context::SeedKind,
    time_system::{Season, Weather},
};

pub const ROOMS: [SceneId; 8] = [
    SceneId::Inside,
    SceneId::Outside,
    SceneId::Bedroom,
    SceneId::Kitchen,
    SceneId::Treehouse,
    SceneId::Garage,
    SceneId::Bathroom,
    SceneId::Study,
];

const STAGES: [PlantStage; 18] = [
    PlantStage::EmptyPot,
    PlantStage::Seedling,
    PlantStage::Young,
    PlantStage::Growing,
    PlantStage::Mature,
    PlantStage::Thriving,
    PlantStage::SeedlingWilted,
    PlantStage::YoungWilted,
    PlantStage::GrowingWilted,
    PlantStage::MatureWilted,
    PlantStage::ThrivingWilted,
    PlantStage::SeedlingDead,
    PlantStage::YoungDead,
    PlantStage::GrowingDead,
    PlantStage::MatureDead,
    PlantStage::ThrivingDead,
    PlantStage::Dead,
    PlantStage::Dormant,
];

const SEEDS: [Option<SeedKind>; 5] = [
    Some(SeedKind::CatGrass),
    Some(SeedKind::Freesia),
    Some(SeedKind::Sunflower),
    Some(SeedKind::Rose),
    None,
];

const POTS: [PotKind; 5] = [
    PotKind::Small,
    PotKind::Medium,
    PotKind::Large,
    PotKind::Planter,
    PotKind::Ground,
];

const LAYERS: [PlantLayer; 3] = [PlantLayer::Background, PlantLayer::Midground, PlantLayer::Foreground];

pub fn maxed_context() -> GameContext {
    let mut ctx = GameContext::new(Led::new());

    ctx.pet_seed = 0x0123_4567_89AB_CDEF;
    ctx.pet_name.clear();
    ctx.pet_name.push_str("Señor Mochi").unwrap();
    // The last pose: the highest pose id.
    ctx.pet_portrait = Some(PoseId::SittingSideMeowOpen);
    ctx.pet_gender = Some(PetGender::Queen);
    ctx.star_sign = Some(StarSign::Capricorn);
    ctx.fav_weather = Some(FavWeather::Snowy);
    ctx.fav_meal = Some(FoodItem::Salmon);
    ctx.least_fav_meal = Some(FoodItem::Liver);
    ctx.fav_snack = Some(FoodItem::ChewStick);
    ctx.least_fav_snack = Some(FoodItem::Carrots);
    ctx.fav_toy = Some(ToyVariant::Laser);
    ctx.least_fav_toy = Some(ToyVariant::Bubbles);
    ctx.fav_location = Some(SceneId::Garage);
    ctx.least_fav_location = Some(SceneId::Treehouse);

    let stats = [
        &mut ctx.fullness, &mut ctx.energy, &mut ctx.comfort, &mut ctx.playfulness,
        &mut ctx.focus, &mut ctx.fulfillment, &mut ctx.cleanliness, &mut ctx.curiosity,
        &mut ctx.sociability, &mut ctx.intelligence, &mut ctx.maturity, &mut ctx.affection,
        &mut ctx.fitness, &mut ctx.serenity, &mut ctx.courage, &mut ctx.loyalty,
        &mut ctx.manners,
    ];
    for (i, s) in stats.into_iter().enumerate() {
        *s = 12.345 + i as f32 * 4.917;
    }
    // The v0 fixture written from this context stored mischievousness
    // (91.017), the inverse of manners.
    ctx.manners = 100.0 - ctx.manners;
    ctx.sickness = 7.3125;
    ctx.coins = 98_765;
    ctx.time_speed = 1.0;

    ctx.recent_meals.clear();
    for m in [
        MealEntry::Item(FoodItem::Tuna),
        MealEntry::CaughtSnack,
        MealEntry::Item(FoodItem::Kibble),
        MealEntry::Item(FoodItem::Puree),
        MealEntry::CaughtSnack,
    ] {
        assert!(ctx.recent_meals.push(m).is_ok());
    }
    ctx.milestone_fed = true;
    ctx.milestone_groomed = false;
    ctx.milestone_played = true;
    ctx.milestone_petted = true;
    ctx.milestone_store = false;

    for i in 0..FOOD_ITEM_COUNT {
        ctx.food_stock[i] = (i as u8 * 7 + 3) % 50;
    }
    ctx.toys.clear();
    for (i, v) in [
        ToyVariant::String_,
        ToyVariant::Feather,
        ToyVariant::Mouse,
        ToyVariant::Ball,
        ToyVariant::Bubbles,
        ToyVariant::Laser,
        ToyVariant::FeatherBall,
    ]
    .into_iter()
    .enumerate()
    {
        assert!(ctx.toys.push(ToyEntry { variant: v, durability: 10 + i as u8 * 9 }).is_ok());
    }
    ctx.accessories.clear();
    for (i, &id) in ALL_ACCESSORIES.iter().enumerate() {
        let condition = 1 + i as u16 * 17;
        assert!(ctx.accessories.push(AccessoryEntry { id, condition }).is_ok());
    }
    ctx.accessory_worn = Some(ALL_ACCESSORIES[3]);
    ctx.accessory_wear_day = Some(77);
    ctx.accessory_rests_today = 13;
    ctx.pots = [1, 2, 3, 4];
    ctx.seeds = [5, 6, 7, 8, 9];
    ctx.tools = [true, false];
    ctx.fertilizer = 9;
    ctx.medicine = 2;
    ctx.medicine_pending = true;
    ctx.last_checkup_day = Some(41);
    ctx.vaccine_until_day = 45;

    ctx.friends.clear();
    for i in 0..FRIENDS_MAX {
        let mut name = heapless::String::new();
        name.push_str("Friend").unwrap();
        name.push_str(["Abby", "Bo", "Cleo", "Dot", "Echo", "Fig", "Gus", "Hal", "Ivy", "Jinx", "Kit", "Lou", "Mo"][i]).unwrap();
        let pushed = ctx.friends
            .push(FriendEntry {
                id: [0x10 + i as u8, 0x22, 0x33, 0x44, 0x55, 0x66],
                name,
                total_secs: 12.5 * i as f32 + 0.1,
                visits: (i * 7) as u16,
            })
            .is_ok();
        assert!(pushed);
    }

    ctx.littermates.clear();
    for (i, (name, acc)) in [("Biscuit", AccessoryId::Scarf), ("Clementine", AccessoryId::CollarBell), ("Pip", AccessoryId::Visor)]
        .into_iter()
        .enumerate()
    {
        let seed = 0x1111_2222_3333_4444u64.wrapping_mul(i as u64 + 3);
        assert!(ctx.littermates.push(Littermate::new(seed, name, acc)).is_ok());
    }

    // A cat that has lived for years, lost track of time once, and been
    // stirred by plenty of real-world noise.
    ctx.spirit.clock = catode32_core::spirit::clock::RealClock::from_saved(u32::MAX - 7, 4_000_000_000);
    ctx.spirit.pool = 0xFEDC_BA98_7654_3210;
    {
        use catode32_core::spirit::{expect::Expectation, novelty::Seen, rhythm::Rhythm};
        let v = &mut ctx.spirit.visits;
        v.last_seen = u32::MAX - 100;
        v.gap = Expectation { mean: 9.25, var: 0.75, floor: v.gap.floor };
        let mut bins = [0u8; 24];
        for (i, b) in bins.iter_mut().enumerate() {
            *b = 255 - i as u8;
        }
        v.rhythm = Rhythm::from_parts(bins, 0x00FF_FFFF, 0x00AB_CDEF, u32::MAX / 2);
        ctx.spirit.seen = Seen { food: u32::MAX >> 9, toys: 0x7F, accessories: 0x7FFF, ready: true };
        ctx.spirit.place.novelty.mean = 0.375;
        ctx.spirit.place.novelty.var = 0.0625;
        ctx.spirit.mood = catode32_core::spirit::mood::Mood::from_saved(
            100.0 / 127.0,
            90.0 / 127.0,
            -64.0 / 127.0,
            -20.0 / 127.0,
        );
        // Years of habits: every leaning, liking and spot set, and a full
        // ring of moments.
        let h = &mut ctx.spirit.habits;
        for (i, a) in h.affinity.iter_mut().enumerate() {
            *a = (i as f32 * 5.0 - 117.0) / 127.0;
        }
        for (i, v) in h.toys.iter_mut().chain(h.food.iter_mut()).chain(h.rooms.iter_mut()).enumerate() {
            *v = (120.0 - i as f32 * 6.0) / 127.0;
        }
        for (i, sp) in h.spots.iter_mut().enumerate() {
            *sp = catode32_core::spirit::habits::Spot { x: 380.0 - i as f32 * 61.0, var: 225.0, weight: 200.0 / 255.0 };
        }
        ctx.spirit.faded_day = Some(u32::MAX / 86_400);
        use catode32_core::spirit::moments::{Kind, Moment, SLOTS};
        let kinds = [Kind::Snow, Kind::NewPlace, Kind::FriendMet, Kind::Reunion, Kind::Nursed, Kind::Meteors, Kind::Eureka];
        let _ = ctx.spirit.moments.ring.push(Moment { kind: Kind::Adopted, day: 48_000, strength: 255 });
        ctx.spirit.moments.rolled = Some(u32::MAX - 1);
        for i in 1..SLOTS {
            let _ = ctx.spirit.moments.ring.push(Moment {
                kind: kinds[i % kinds.len()],
                day: 49_000 + i as u32 * 30,
                strength: 255 - i as u8,
            });
        }
        use catode32_core::spirit::mind::Record;
        let m = &mut ctx.spirit.mind;
        m.goal = u16::MAX;
        m.tried = u32::MAX;
        m.solved = u16::MAX;
        m.stretches = u16::MAX - 1;
        m.best = Record { bits: 19, nonce: u32::MAX - 9, goal: u16::MAX };
        for (i, r) in m.trophies.iter_mut().enumerate() {
            *r = Record { bits: 64 - i as u8, nonce: u32::MAX - i as u32, goal: u16::MAX - 4 + i as u16 };
        }
        let b = &mut ctx.spirit.brain;
        b.grow(ctx.pet_seed);
        for (i, c) in b.cells.iter_mut().take(catode32_core::spirit::brain::KEPT).enumerate() {
            for (k, w) in c.weight.iter_mut().enumerate() {
                *w = ((i + k) % 4) as f32 / 3.0;
            }
            c.feeling = (i as f32 - 5.0) / 7.0;
            c.strength = (15 - i) as f32 / 15.0;
        }
    }

    ctx.time_hours = 23;
    ctx.time_minutes = 59;
    ctx.day_number = 1234;
    ctx.season_offset = 200;
    // What the calendar says for that day (a load works it out again).
    ctx.season = Season::for_day(ctx.day_number, ctx.season_offset);
    ctx.moon_phase = 5;
    ctx.weather = Weather::Storm;
    ctx.temperature = -3.75;
    ctx.weather_step = 0xDEAD_BEEF;
    ctx.weather_timer = 33.5;
    ctx.meteor_shower_timer = 12.25;
    ctx.snow_depth = 0.75;

    ctx.plants.clear();
    for i in 0..MAX_PLANTS {
        let pushed = ctx.plants
            .push(Plant {
                id: 1000 + i as u32,
                seed: SEEDS[i % SEEDS.len()],
                scene: ROOMS[i % ROOMS.len()],
                layer: LAYERS[i % LAYERS.len()],
                x: -20 + i as i32 * 3,
                y_snap: 20 + (i % 40) as i32,
                pot: POTS[i % POTS.len()],
                stage: STAGES[i % STAGES.len()],
                age_hours: 20_000 + i as u32 * 13,
                // Off-grid values, so rounding is exercised.
                water_debt: ((i * 37) % 15_400) as f32 / 40.0,
                fertilizer: ((i * 53) % 8_000) as f32 / 40.0,
                planted_day: Some(20_000 + i as u32),
                mirror: i % 2 == 1,
                aged: false,
            })
            .is_ok();
        assert!(pushed);
    }
    // Ferns came after the v0 fixture was written, so only the last plant
    // is one: past the 74 that fixture holds, and the seed cycle above
    // stays as it was.
    if let Some(last) = ctx.plants.last_mut() {
        last.seed = Some(SeedKind::Fern);
    }
    ctx.next_plant_id = 1000 + MAX_PLANTS as u32;

    ctx.zoomies_high_score = 54;
    ctx.maze_best_time = 1_234;
    ctx.snake_high_score = 77;
    ctx.memory_best_score = -1;
    ctx.meowltiply_high_score = 31;
    ctx.cattree_high_score = 412;
    ctx.balancing_high_score = 23;
    ctx.breakout_high_score = 96;
    ctx.pestcontrol_high_score = 180;
    ctx.meowteor_high_score = 350;
    ctx.herding_best_level = 7;
    ctx.treattoss_high_score = 1_050;

    ctx.sudokat_difficulty = 2;
    for i in 0..81 {
        if i % 3 == 0 {
            ctx.sudokat_givens[i] = (i % 9 + 1) as u8;
        } else if i % 3 == 1 {
            ctx.sudokat_entries[i] = ((i + 4) % 9 + 1) as u8;
        }
    }

    ctx.wifi_familiar.clear();
    for i in 0..WIFI_FAMILIAR_MAX {
        let mut ssid = heapless::String::new();
        ssid.push_str("CafeNetwork_00").unwrap();
        ssid.push(char::from(b'A' + i as u8)).unwrap();
        ssid.push('!').unwrap();
        let pushed = ctx.wifi_familiar
            .push(WifiEntry { bssid: [0xA0, 1, 2, 3, 4, i as u8], ssid, count: 5.25 + i as f32 })
            .is_ok();
        assert!(pushed);
    }
    ctx.wifi_recent.clear();
    for i in 0..WIFI_RECENT_MAX {
        let mut ssid = heapless::String::new();
        ssid.push_str("NeighbourNet_0").unwrap();
        ssid.push(char::from(b'a' + i as u8)).unwrap();
        ssid.push('?').unwrap();
        let pushed = ctx.wifi_recent
            .push(WifiEntry { bssid: [0xB0, 9, 8, 7, 6, i as u8], ssid, count: 1.75 })
            .is_ok();
        assert!(pushed);
    }
    // Bluetooth devices carry no label.
    ctx.ble_familiar.clear();
    for i in 0..BLE_FAMILIAR_MAX {
        let entry = WifiEntry { bssid: [i as u8, 2, 3, 4, 5, 0xC6], ssid: heapless::String::new(), count: 6.5 + i as f32 };
        assert!(ctx.ble_familiar.push(entry).is_ok());
    }
    ctx.ble_recent.clear();
    for i in 0..BLE_RECENT_MAX {
        let entry = WifiEntry { bssid: [i as u8, 7, 7, 7, 7, 0xC7], ssid: heapless::String::new(), count: 2.25 };
        assert!(ctx.ble_recent.push(entry).is_ok());
    }
    ctx.scan_started = true;
    ctx.weather_station.owned = true;
    ctx.weather_station.damaged = true;
    ctx.weather_station.installed_day = u32::MAX;
    // Two full weeks of highs and lows, one day unrecorded, on a day
    // number that takes the longest varint.
    ctx.temp_history = catode32_core::temp_history::TempHistory::restore(
        u32::MAX / 2,
        (35, -5),
        (0..catode32_core::temp_history::HISTORY_DAYS as i8).map(|i| if i == 5 { None } else { Some((20 + i, -i)) }),
    );
    ctx.telescope = true;
    ctx.crystal_ball = true;
    ctx.litterbox = catode32_core::litterbox::Litterbox { uses: 13, due_at: 54_321 };
    ctx
}
