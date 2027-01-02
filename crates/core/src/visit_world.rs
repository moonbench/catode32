//! A playdate is the invitee (the guest) visiting the inviter's (the
//! host's) place: while it lasts the guest shows the host's time of day,
//! weather, season, moon, planets and sky, its weather station, telescope and
//! crystal ball (to look at, not to use), the plants in each of its rooms,
//! and the fridge and stars its pet seed lays out.
//!
//! The guest's own home carries on underneath. Each frame the clock and
//! weather advance on the guest's own values ([`advance_home`]), saves
//! write them ([`with_home`]), its plants pause and catch up afterwards,
//! and when the visit ends ([`finish_guest`]) they come back as if the
//! playdate never happened, and the guest walks back to the room it came
//! from. Only what's on screen is swapped; the day count, the weather
//! simulation's own state and the weather station are always the guest's,
//! so nothing stamped or bought mid-visit is lost. The host's world is
//! never touched.
//!
//! Pure, so it's tested on the host. The wire side is in
//! [`crate::social_msg`] (`venv`, `vwq `, `vsd `, `vpl `).

use heapless::Vec;

use crate::{
    assets::plants::{PlantStage, PotKind},
    context::{GameContext, SeedKind},
    litterbox::SMELLY_STAGE,
    plant_system::{display_stage, Plant, PlantLayer},
    scene::SceneId,
    time_system::{Season, Weather},
    weather_station::WeatherStation,
};

/// Most of a room's plants a guest is shown.
pub const SHOWN_PLANTS_MAX: usize = 24;

/// The part of the world a guest shows from the host instead of its own:
/// what's on screen and what advances with the clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldEnv {
    pub time_hours: u8,
    pub time_minutes: u8,
    pub season: Season,
    pub moon_phase: u8,
    pub weather: Weather,
    pub temperature: f32,
    pub meteor_shower_timer: f32,
}

impl WorldEnv {
    pub fn capture(ctx: &GameContext) -> Self {
        Self {
            time_hours: ctx.time_hours,
            time_minutes: ctx.time_minutes,
            season: ctx.season,
            moon_phase: ctx.moon_phase,
            weather: ctx.weather,
            temperature: ctx.temperature,
            meteor_shower_timer: ctx.meteor_shower_timer,
        }
    }

    pub fn apply(&self, ctx: &mut GameContext) {
        ctx.time_hours = self.time_hours;
        ctx.time_minutes = self.time_minutes;
        ctx.season = self.season;
        ctx.moon_phase = self.moon_phase;
        ctx.weather = self.weather;
        ctx.temperature = self.temperature;
        ctx.meteor_shower_timer = self.meteor_shower_timer;
    }
}

/// The host's place as it reports it every second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HostEnv {
    pub hour: u8,
    pub minute: u8,
    pub weather: Weather,
    pub season: Season,
    pub moon_phase: u8,
    /// Days into its moon phase the host is (`None` if its firmware
    /// doesn't say), so the moon rises where it does there.
    pub moon_day: Option<u8>,
    /// The eclipse on at the host's place today (`None` too if its
    /// firmware doesn't say).
    pub eclipse: Option<crate::time_system::Eclipse>,
    pub temperature: i8,
    pub meteor_shower: bool,
    pub station_owned: bool,
    pub station_damaged: bool,
    /// Whether a telescope stands in the host's treehouse, and a crystal
    /// ball on its dresser (both clear from firmware older than them).
    pub telescope_owned: bool,
    pub crystal_ball_owned: bool,
    /// How used the host's litterbox looks (`Litterbox::stage`). Older
    /// firmware says only whether it smells, or nothing (0).
    pub litterbox_stage: u8,
    /// The room the host is in, if it's one a guest can be in.
    pub room: Option<SceneId>,
    /// [`plants_hash`] of that room.
    pub plants_hash: u16,
    /// The holidays on at the host's place, if its firmware says (older
    /// ones don't: no decorations then).
    pub holidays: Option<crate::holidays::Holidays>,
    /// The host's in-game year, for laying its decorations out the way it
    /// does (only the low 16 bits travel).
    pub year: u16,
    /// The day of its year it is there, which with the year says where the
    /// planets are (`None` if its firmware doesn't say: no planets then).
    pub day_of_year: Option<u16>,
}

impl HostEnv {
    /// Our place, to send while hosting from `room`.
    pub fn of(ctx: &GameContext, room: SceneId) -> Self {
        Self {
            hour: ctx.time_hours,
            minute: ctx.time_minutes,
            weather: ctx.weather,
            season: ctx.season,
            moon_phase: ctx.moon_phase,
            moon_day: Some((ctx.day_number % crate::time_system::MOON_PHASE_DAYS) as u8),
            eclipse: ctx.eclipse(),
            temperature: ctx.temperature.clamp(i8::MIN as f32, i8::MAX as f32) as i8,
            meteor_shower: ctx.meteor_shower_timer > 0.0,
            station_owned: ctx.weather_station.owned,
            station_damaged: ctx.weather_station.damaged,
            telescope_owned: ctx.telescope,
            crystal_ball_owned: ctx.crystal_ball,
            litterbox_stage: ctx.litterbox.stage(),
            room: Some(room),
            plants_hash: plants_hash(ctx, room),
            holidays: Some(ctx.holidays()),
            year: ctx.holiday_year() as u16,
            day_of_year: Some(crate::time_system::day_of_year(ctx.day_number, ctx.season_offset) as u16),
        }
    }

    /// Show the host's place: as a guest, put it on screen.
    pub fn show(&self, ctx: &mut GameContext) {
        WorldEnv {
            time_hours: self.hour.min(23),
            time_minutes: self.minute.min(59),
            season: self.season,
            moon_phase: self.moon_phase % 8,
            weather: self.weather,
            temperature: self.temperature as f32,
            // Only whether a shower is on matters for drawing; the shown
            // world doesn't count down.
            meteor_shower_timer: if self.meteor_shower { 1.0 } else { 0.0 },
        }
        .apply(ctx);
        if let Some(guest) = guest_mut(ctx) {
            guest.station = WeatherStation {
                owned: self.station_owned,
                damaged: self.station_damaged,
                installed_day: 0,
            };
            guest.host_telescope = self.telescope_owned;
            guest.host_crystal_ball = self.crystal_ball_owned;
            guest.host_litterbox_stage = self.litterbox_stage;
            guest.host_holidays = self.holidays;
            guest.host_year = self.year as u32;
            guest.host_day_of_year = self.day_of_year;
            guest.host_moon_day = self.moon_day;
            guest.host_eclipse = self.eclipse;
        }
    }
}

/// One of the host's plants, as the guest draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShownPlant {
    pub seed: Option<SeedKind>,
    /// What the host draws (wilting already worked out).
    pub stage: PlantStage,
    pub layer: PlantLayer,
    pub pot: PotKind,
    pub mirror: bool,
    pub x: i16,
    pub y: u8,
}

impl ShownPlant {
    pub fn of(plant: &Plant) -> Self {
        Self {
            seed: plant.seed,
            stage: display_stage(plant),
            layer: plant.layer,
            pot: plant.pot,
            mirror: plant.mirror,
            x: plant.x.clamp(i16::MIN as i32, i16::MAX as i32) as i16,
            y: plant.y_snap.clamp(0, u8::MAX as i32) as u8,
        }
    }

    /// A stand-in [`Plant`] for the renderer.
    pub fn to_plant(&self, scene: SceneId) -> Plant {
        Plant {
            id: u32::MAX,
            seed: self.seed,
            scene,
            layer: self.layer,
            x: self.x as i32,
            y_snap: self.y as i32,
            pot: self.pot,
            stage: self.stage,
            age_hours: 0,
            // Zero, so the stage drawn is the one sent.
            water_debt: 0.0,
            fertilizer: 0.0,
            planted_day: None,
            mirror: self.mirror,
            aged: false,
        }
    }
}

/// The plants a guest is shown in `room`: the first [`SHOWN_PLANTS_MAX`].
pub fn room_plants(ctx: &GameContext, room: SceneId) -> impl Iterator<Item = ShownPlant> + '_ {
    ctx.plants.iter().filter(move |p| p.scene == room).take(SHOWN_PLANTS_MAX).map(ShownPlant::of)
}

/// A short fingerprint of how `room`'s plants look. It changes when
/// anything drawn changes (and not when, say, water drops without
/// showing), so a guest knows when to ask again.
pub fn plants_hash(ctx: &GameContext, room: SceneId) -> u16 {
    // FNV-1a, folded to 16 bits.
    let mut h: u32 = 0x811C_9DC5;
    for plant in room_plants(ctx, room) {
        for b in crate::social_msg::encode_plant(&plant) {
            h ^= b as u32;
            h = h.wrapping_mul(0x0100_0193);
        }
    }
    (h ^ (h >> 16)) as u16
}

/// One `vpl ` frame's worth of a room's plants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlantChunk {
    pub room: SceneId,
    pub hash: u16,
    /// This chunk's place, and how many chunks the room takes.
    pub index: u8,
    pub count: u8,
    pub plants: Vec<ShownPlant, { crate::social_msg::PLANTS_PER_CHUNK }>,
}

/// Split a room's plants into chunks (at least one, so an empty room is
/// sent too).
pub fn plant_chunks(ctx: &GameContext, room: SceneId) -> Vec<PlantChunk, { chunks_max() }> {
    let per = crate::social_msg::PLANTS_PER_CHUNK;
    let hash = plants_hash(ctx, room);
    let total = room_plants(ctx, room).count();
    let count = total.div_ceil(per).max(1) as u8;
    let mut chunks: Vec<PlantChunk, { chunks_max() }> = Vec::new();
    for index in 0..count {
        let plants = room_plants(ctx, room).skip(index as usize * per).take(per).collect();
        let _ = chunks.push(PlantChunk { room, hash, index, count, plants });
    }
    chunks
}

pub const fn chunks_max() -> usize {
    SHOWN_PLANTS_MAX.div_ceil(crate::social_msg::PLANTS_PER_CHUNK)
}

/// The host's plants for one room, as the guest assembles them.
#[derive(Clone, Debug, Default)]
pub struct HostPlants {
    room: Option<SceneId>,
    hash: u16,
    next: u8,
    complete: bool,
    plants: Vec<ShownPlant, SHOWN_PLANTS_MAX>,
}

impl HostPlants {
    /// Up to date for `room` as the host last described it.
    pub fn is_current(&self, room: SceneId, hash: u16) -> bool {
        self.complete && self.room == Some(room) && self.hash == hash
    }

    /// Add one chunk. A first chunk starts over; one out of turn (a reply
    /// cut short by a dropped link) is ignored until the next first one.
    pub fn take_chunk(&mut self, chunk: &PlantChunk) {
        if chunk.index == 0 {
            self.room = Some(chunk.room);
            self.hash = chunk.hash;
            self.next = 0;
            self.complete = false;
            self.plants.clear();
        }
        if self.room != Some(chunk.room) || self.hash != chunk.hash || chunk.index != self.next {
            return;
        }
        for plant in chunk.plants.iter() {
            let _ = self.plants.push(*plant);
        }
        self.next += 1;
        self.complete = self.next >= chunk.count;
    }

    /// A whole set of plants for `room` has arrived.
    pub fn has_room(&self, room: SceneId) -> bool {
        self.complete && self.room == Some(room)
    }

    /// What to draw in `room`.
    pub fn for_room(&self, room: SceneId) -> &[ShownPlant] {
        if self.room == Some(room) {
            &self.plants
        } else {
            &[]
        }
    }
}

/// A guest's side of a visit.
#[derive(Clone, Debug)]
pub struct GuestWorld {
    /// Our own world, advanced in the background.
    pub home: WorldEnv,
    /// The room we were in before the visit; we go back there after.
    pub home_room: SceneId,
    /// The host has said how its place looks.
    pub host_seen: bool,
    /// The host's pet seed, once it has said (fridge and stars).
    pub host_seed: Option<u64>,
    /// The host's weather station, as drawn Outside.
    pub station: WeatherStation,
    /// The host's telescope and crystal ball, as drawn in its treehouse
    /// and bedroom (only to look at: the guest can't use them).
    pub host_telescope: bool,
    pub host_crystal_ball: bool,
    /// How used the host's litterbox looks (`Litterbox::stage`).
    pub host_litterbox_stage: u8,
    pub plants: HostPlants,
    /// The holidays on at the host's place (`None` until it says, or if
    /// its firmware doesn't).
    pub host_holidays: Option<crate::holidays::Holidays>,
    /// The host's in-game year (low 16 bits).
    pub host_year: u32,
    /// The day of the host's year (`None` until it says, or if its firmware
    /// doesn't).
    pub host_day_of_year: Option<u16>,
    /// Days into its moon phase the host is (`None` until it says, or if
    /// its firmware doesn't).
    pub host_moon_day: Option<u8>,
    /// The eclipse on at the host's place today, if it says.
    pub host_eclipse: Option<crate::time_system::Eclipse>,
    /// Seconds until we may ask the host for its room again.
    pub ask_cooldown: f32,
}

pub fn guest(ctx: &GameContext) -> Option<&GuestWorld> {
    ctx.visit.as_ref()?.guest.as_ref()
}

pub fn guest_mut(ctx: &mut GameContext) -> Option<&mut GuestWorld> {
    ctx.visit.as_mut()?.guest.as_mut()
}

/// We're visiting someone else's place.
pub fn is_guest(ctx: &GameContext) -> bool {
    guest(ctx).is_some()
}

/// The visit just started and we're the guest: remember our own world.
pub fn begin_guest(ctx: &mut GameContext) {
    let home = WorldEnv::capture(ctx);
    let home_room = ctx.last_main_scene;
    let station = ctx.weather_station;
    if let Some(visit) = ctx.visit.as_mut() {
        visit.guest = Some(GuestWorld {
            home,
            home_room,
            host_seen: false,
            host_seed: None,
            station,
            host_telescope: false,
            host_crystal_ball: false,
            host_litterbox_stage: 0,
            plants: HostPlants::default(),
            host_holidays: None,
            host_year: 0,
            host_day_of_year: None,
            host_moon_day: None,
            host_eclipse: None,
            ask_cooldown: 0.0,
        });
    }
}

/// Run `f` (the clock and weather advancing) on our own world while
/// we're a guest, then put the host's back on screen. Otherwise just run
/// it.
pub fn advance_home(ctx: &mut GameContext, f: impl FnOnce(&mut GameContext)) {
    let Some(home) = guest(ctx).map(|g| g.home) else {
        f(ctx);
        return;
    };
    let shown = WorldEnv::capture(ctx);
    home.apply(ctx);
    f(ctx);
    let home = WorldEnv::capture(ctx);
    shown.apply(ctx);
    if let Some(guest) = guest_mut(ctx) {
        guest.home = home;
    }
}

/// Run `f` (a save) with our own world in place, so a save made while
/// visiting holds ours, not the host's.
pub fn with_home<R>(ctx: &mut GameContext, f: impl FnOnce(&mut GameContext) -> R) -> R {
    let Some(home) = guest(ctx).map(|g| g.home) else {
        return f(ctx);
    };
    let shown = WorldEnv::capture(ctx);
    home.apply(ctx);
    let result = f(ctx);
    shown.apply(ctx);
    result
}

/// The visit ended and we were the guest: our own world comes back as if
/// the playdate never happened, and the room we came from is where we
/// head back to.
pub fn finish_guest(ctx: &mut GameContext, guest: GuestWorld) {
    guest.home.apply(ctx);
    ctx.last_main_scene = guest.home_room;
}

/// The seed that lays out the fridge and the stars where we are.
pub fn world_seed(ctx: &GameContext) -> u64 {
    guest(ctx).and_then(|g| g.host_seed).unwrap_or(ctx.pet_seed)
}

/// The weather station where we are.
pub fn shown_station(ctx: &GameContext) -> WeatherStation {
    guest(ctx).map(|g| g.station).unwrap_or(ctx.weather_station)
}

/// Whether a telescope stands in the treehouse where we are.
pub fn shown_telescope(ctx: &GameContext) -> bool {
    guest(ctx).map_or(ctx.telescope, |g| g.host_telescope)
}

/// Whether a crystal ball stands on the dresser where we are.
pub fn shown_crystal_ball(ctx: &GameContext) -> bool {
    guest(ctx).map_or(ctx.crystal_ball, |g| g.host_crystal_ball)
}

/// How used the litterbox where we are looks (see `Litterbox::stage`).
pub fn shown_litterbox_stage(ctx: &GameContext) -> u8 {
    guest(ctx).map_or(ctx.litterbox.stage(), |g| g.host_litterbox_stage)
}

/// Whether the litterbox where we are smells.
pub fn shown_litterbox_smelly(ctx: &GameContext) -> bool {
    shown_litterbox_stage(ctx) >= SMELLY_STAGE
}
