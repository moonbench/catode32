//! A playdate guest shows the host's place while its own world carries on
//! underneath and comes back, as if the visit never happened, when it
//! ends. Also the frames that carry the host's place.

#![cfg(feature = "desktop")]

use catode32_core::{
    assets::plants::{PlantStage, PotKind},
    context::{GameContext, SeedKind, VisitRole, VisitState},
    led::Led,
    plant_system::{tick_plants, Plant, PlantLayer},
    ring::MAX_PAYLOAD,
    save_v1::{self, SECTION_WORLD},
    scene::SceneId,
    social_msg::{
        decode_plant, decode_venv, decode_vpl, decode_vsd, decode_vwq, encode_plant, encode_venv, encode_vpl,
        encode_vsd, encode_vwq, FRAME_MAX,
    },
    time_system::{Season, TimeSystem, Weather},
    visit_world::{
        self, finish_guest, plant_chunks, plants_hash, room_plants, with_home, HostEnv, HostPlants, ShownPlant,
        WorldEnv, SHOWN_PLANTS_MAX,
    },
};

/// Real seconds in one game hour.
const HOUR_S: f32 = 15.0 * 60.0;

fn fresh() -> GameContext {
    GameContext::new(Led::new())
}

/// A host's place: late evening, stormy, in winter.
fn host_env(room: SceneId) -> HostEnv {
    HostEnv {
        hour: 22,
        minute: 30,
        weather: Weather::Storm,
        season: Season::Winter,
        moon_phase: 5,
        moon_day: Some(4),
        eclipse: Some(catode32_core::time_system::Eclipse::Partial { deep: true }),
        temperature: -3,
        meteor_shower: true,
        station_owned: true,
        station_damaged: true,
        telescope_owned: true,
        crystal_ball_owned: true,
        litterbox_stage: 4,
        room: Some(room),
        plants_hash: 0x1234,
        holidays: None,
        year: 0,
    }
}

/// A context at home (10:00, clear, summer, in the Kitchen) that has just
/// become the guest on a visit.
fn guest_ctx() -> GameContext {
    let mut ctx = fresh();
    ctx.time_hours = 10;
    ctx.time_minutes = 0;
    ctx.weather = Weather::Clear;
    ctx.season = Season::Summer;
    ctx.weather_timer = 100_000.0;
    ctx.last_main_scene = SceneId::Kitchen;
    ctx.visit = Some(VisitState {
        peer_addr: [1; 6],
        peer_id: [2; 6],
        peer_name: heapless::String::new(),
        role: VisitRole::Invitee,
        play_time: 0.0,
        greeted: false,
        room: Default::default(),
        guest: None,
        peer_protocol: 0,
    });
    visit_world::begin_guest(&mut ctx);
    host_env(SceneId::Inside).show(&mut ctx);
    ctx
}

fn advance(ctx: &mut GameContext, time: &mut TimeSystem, secs: f32) {
    visit_world::advance_home(ctx, |ctx| time.advance(ctx, secs));
}

#[test]
fn the_guest_shows_the_hosts_place() {
    let ctx = guest_ctx();
    assert_eq!((ctx.time_hours, ctx.time_minutes), (22, 30));
    assert_eq!((ctx.weather, ctx.season, ctx.moon_phase), (Weather::Storm, Season::Winter, 5));
    assert_eq!(ctx.temperature, -3.0);
    assert!(ctx.meteor_shower_timer > 0.0);
    let station = visit_world::shown_station(&ctx);
    assert!(station.owned && station.damaged);
    assert!(visit_world::shown_telescope(&ctx) && visit_world::shown_crystal_ball(&ctx));
    // Its own station, telescope and ball are untouched.
    assert!(!ctx.weather_station.owned);
    assert!(!ctx.telescope && !ctx.crystal_ball);
    assert_eq!((visit_world::shown_litterbox_stage(&ctx), ctx.litterbox.stage()), (4, 0));
}

#[test]
fn the_guests_own_clock_runs_on_underneath() {
    let mut ctx = guest_ctx();
    let mut time = TimeSystem::new();
    for _ in 0..3 {
        advance(&mut ctx, &mut time, HOUR_S);
    }
    // On screen: still the host's place (only the host moves it on).
    assert_eq!((ctx.time_hours, ctx.time_minutes), (22, 30));
    assert_eq!(ctx.weather, Weather::Storm);
    // Underneath: three hours later at home.
    let home = visit_world::guest(&ctx).unwrap().home;
    assert_eq!((home.time_hours, home.time_minutes), (13, 0));
    assert_eq!(home.weather, Weather::Clear);
}

#[test]
fn the_day_rolls_over_at_home_not_at_the_hosts() {
    let mut ctx = guest_ctx();
    let mut time = TimeSystem::new();
    let day = ctx.day_number;
    // The host shows 22:30; three hours on it would be past midnight, but
    // home is at 10:00, so the day doesn't change.
    for _ in 0..3 {
        advance(&mut ctx, &mut time, HOUR_S);
    }
    assert_eq!(ctx.day_number, day);
    for _ in 0..12 {
        advance(&mut ctx, &mut time, HOUR_S);
    }
    assert_eq!(ctx.day_number, day + 1);
}

#[test]
fn the_visit_ends_as_if_it_never_happened() {
    let mut ctx = guest_ctx();
    let mut time = TimeSystem::new();
    for _ in 0..2 {
        advance(&mut ctx, &mut time, HOUR_S);
    }
    let guest = ctx.visit.as_mut().unwrap().guest.take().unwrap();
    ctx.visit = None;
    finish_guest(&mut ctx, guest);
    assert_eq!((ctx.time_hours, ctx.time_minutes), (12, 0));
    assert_eq!((ctx.weather, ctx.season), (Weather::Clear, Season::Summer));
    assert_eq!(ctx.meteor_shower_timer, 0.0);
    // Home, to the room it came from.
    assert_eq!(ctx.last_main_scene, SceneId::Kitchen);
    assert_eq!(visit_world::world_seed(&ctx), ctx.pet_seed);
}

#[test]
fn a_save_made_while_visiting_holds_the_guests_own_world() {
    let mut ctx = guest_ctx();
    let mut buf = vec![0u8; MAX_PAYLOAD];
    let n = with_home(&mut ctx, |ctx| save_v1::encode(ctx, &mut buf)).expect("encode");
    // Still showing the host's place afterwards.
    assert_eq!(ctx.time_hours, 22);
    let mut loaded = fresh();
    save_v1::decode_world(save_v1::section(&buf[..n], SECTION_WORLD).expect("world"), &mut loaded);
    assert_eq!((loaded.time_hours, loaded.time_minutes), (10, 0));
    assert_eq!((loaded.weather, loaded.season), (Weather::Clear, Season::Summer));
}

#[test]
fn the_guests_plants_catch_up_after_the_visit() {
    let mut ctx = guest_ctx();
    let mut time = TimeSystem::new();
    // Anchor the plants on the home clock, as a room did before the visit.
    let home_hour = ctx.day_number * 24 + 10;
    ctx.last_plant_tick_hour = Some(home_hour);
    let ages: Vec<u32> = ctx.plants.iter().map(|p| p.age_hours).collect();
    // Rooms don't tick plants for a guest; four hours pass at home.
    for _ in 0..4 {
        advance(&mut ctx, &mut time, HOUR_S);
    }
    let guest = ctx.visit.as_mut().unwrap().guest.take().unwrap();
    ctx.visit = None;
    finish_guest(&mut ctx, guest);
    tick_plants(&mut ctx);
    assert_eq!(ctx.last_plant_tick_hour, Some(home_hour + 4));
    let grew = ctx.plants.iter().zip(&ages).filter(|(p, a)| p.seed.is_some() && p.age_hours > **a).count();
    assert!(grew > 0, "plants should have caught up on the hours at home");
}

#[test]
fn world_env_round_trips() {
    let mut ctx = guest_ctx();
    let shown = WorldEnv::capture(&ctx);
    let mut other = fresh();
    shown.apply(&mut other);
    assert_eq!(WorldEnv::capture(&other), shown);
    ctx.time_hours = 1;
    shown.apply(&mut ctx);
    assert_eq!(ctx.time_hours, 22);
}

// --- Frames -----------------------------------------------------------------

fn plant(seed: Option<SeedKind>, stage: PlantStage, x: i32) -> Plant {
    Plant {
        id: 7,
        seed,
        scene: SceneId::Inside,
        layer: PlantLayer::Foreground,
        x,
        y_snap: 54,
        pot: PotKind::Planter,
        stage,
        age_hours: 3,
        water_debt: 0.0,
        fertilizer: 1.0,
        planted_day: Some(2),
        mirror: true,
        aged: false,
    }
}

#[test]
fn the_host_env_frame_round_trips() {
    let env = host_env(SceneId::Garage);
    let frame = encode_venv(&env);
    assert!(frame.len() <= FRAME_MAX);
    assert_eq!(decode_venv(&frame), Some(env));
    for stage in 0..=4 {
        let env = HostEnv { litterbox_stage: stage, ..host_env(SceneId::Bathroom) };
        let frame = encode_venv(&env);
        assert_eq!(decode_venv(&frame).unwrap().litterbox_stage, stage);
        // The bit older guests read: whether it smells.
        assert_eq!(frame[10] & 32 != 0, stage >= 3);
    }
}

#[test]
fn seed_and_room_requests_round_trip() {
    assert_eq!(decode_vsd(&encode_vsd(0xDEAD_BEEF_0123_4567)), Some(0xDEAD_BEEF_0123_4567));
    assert_eq!(decode_vwq(&encode_vwq(SceneId::Treehouse).unwrap()), Some(SceneId::Treehouse));
    assert_eq!(encode_vwq(SceneId::Menu), None);
}

#[test]
fn a_plant_record_round_trips() {
    for seed in [None, Some(SeedKind::CatGrass), Some(SeedKind::Rose)] {
        for stage in [PlantStage::EmptyPot, PlantStage::GrowingWilted, PlantStage::Dormant] {
            let shown = ShownPlant::of(&plant(seed, stage, -12));
            assert_eq!(decode_plant(&encode_plant(&shown)), Some(shown));
        }
    }
}

/// A context whose Inside room has `n` plants.
fn ctx_with_inside_plants(n: usize) -> GameContext {
    let mut ctx = fresh();
    ctx.plants.clear();
    for i in 0..n {
        let _ = ctx.plants.push(plant(Some(SeedKind::Freesia), PlantStage::Mature, i as i32 * 10));
    }
    ctx
}

#[test]
fn a_room_reaches_the_guest_intact() {
    for n in [0, 1, 3, 4, 16, SHOWN_PLANTS_MAX, 40] {
        let host = ctx_with_inside_plants(n);
        let mut received = HostPlants::default();
        for chunk in plant_chunks(&host, SceneId::Inside).iter() {
            let frame = encode_vpl(chunk).expect("encodes");
            assert!(frame.len() <= FRAME_MAX);
            received.take_chunk(&decode_vpl(&frame).expect("decodes"));
        }
        let hash = plants_hash(&host, SceneId::Inside);
        assert!(received.is_current(SceneId::Inside, hash), "{n} plants");
        let sent: Vec<ShownPlant> = room_plants(&host, SceneId::Inside).collect();
        assert_eq!(received.for_room(SceneId::Inside), &sent[..]);
        assert_eq!(sent.len(), n.min(SHOWN_PLANTS_MAX));
        assert!(received.for_room(SceneId::Kitchen).is_empty());
    }
}

#[test]
fn a_reply_cut_short_is_not_taken_as_current() {
    let host = ctx_with_inside_plants(9);
    let chunks = plant_chunks(&host, SceneId::Inside);
    let mut received = HostPlants::default();
    received.take_chunk(&chunks[0]);
    received.take_chunk(&chunks[2]);
    assert!(!received.is_current(SceneId::Inside, plants_hash(&host, SceneId::Inside)));
}

#[test]
fn the_fingerprint_follows_what_is_drawn() {
    let mut ctx = ctx_with_inside_plants(3);
    let before = plants_hash(&ctx, SceneId::Inside);
    // Drier, but not enough to show: same picture.
    ctx.plants[0].water_debt = 0.5;
    ctx.plants[0].age_hours += 5;
    assert_eq!(plants_hash(&ctx, SceneId::Inside), before);
    ctx.plants[1].x += 1;
    assert_ne!(plants_hash(&ctx, SceneId::Inside), before);
    let moved = plants_hash(&ctx, SceneId::Inside);
    ctx.plants[2].stage = PlantStage::Thriving;
    assert_ne!(plants_hash(&ctx, SceneId::Inside), moved);
}
