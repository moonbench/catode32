use heapless::Vec;
use crate::t;

#[cfg(feature = "wifi")]
use crate::platform::radio::{WifiController, WIFI};
use crate::platform::{analog::Analog, rng::Rng, time::Instant};

use crate::{
    assets::{
        icons,
        plants::{PlantStage, PotKind},
    },
    behavior::{BehaviorId, PlayVariant},
    led::Led,
    pet_seed::{PetGender, StarSign},
    plant_system::{Plant, PlantLayer},
    scene::SceneId,
    social_msg::PetId,
    time_system::{Season, Weather},
};
use crate::assets::accessories::{AccessoryId, ACCESSORY_COUNT};
use crate::assets::character::{legacy_portrait, PoseId};

pub const PET_NAME_MAX: usize = 12;

/// Caps for the wifi tracker's two AP lists.
pub const WIFI_FAMILIAR_MAX: usize = 16;
pub const WIFI_RECENT_MAX: usize = 8;

/// Caps for the Bluetooth home lists (boards without Wi-Fi).
pub const BLE_FAMILIAR_MAX: usize = 12;
pub const BLE_RECENT_MAX: usize = 8;

/// Max SSID length we persist with each tracked AP. Truncated to 16 at scan
/// time so saves round-trip cleanly.
pub const WIFI_SSID_MAX: usize = 16;

/// Max peers remembered in `GameContext::friends`. When full, the peer
/// with the least total playtime is evicted to make room. Room for ten
/// playdate friends and the three littermates.
pub const FRIENDS_MAX: usize = 13;

/// Total playtime (seconds, summed across visits) at which a peer counts
/// as fully familiar.
pub const FRIEND_FULL_SECS: f32 = 900.0;

/// Visits shorter than this (seconds) aren't recorded as friendship.
const FRIEND_MIN_VISIT_SECS: f32 = 5.0;

/// A remembered playdate peer, known by its genome ([`PetId`]).
#[derive(Clone, Debug)]
pub struct FriendEntry {
    pub id: PetId,
    pub name: heapless::String<PET_NAME_MAX>,
    pub total_secs: f32,
    pub visits: u16,
}

/// One tracked access point. `b` is the BSSID (6 raw bytes; rendered as
/// `aa:bb:cc:dd:ee:ff` in JSON), `s` is the SSID, `n` is the running
/// "times seen" count subject to per-scan decay.
#[derive(Clone, Debug)]
pub struct WifiEntry {
    pub bssid: [u8; 6],
    pub ssid: heapless::String<WIFI_SSID_MAX>,
    pub count: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StatId {
    Fullness,
    Energy,
    Comfort,
    Playfulness,
    Focus,
    Fulfillment,
    Cleanliness,
    Intelligence,
    Maturity,
    Affection,
    Fitness,
    Serenity,
    Courage,
    Loyalty,
    Manners,
    Curiosity,
    Sociability,
}

/// One log line for a batch of stat changes.
#[inline(never)]
fn log_stats(from: &str, changed: &[(StatId, f32)]) {
    log!(
        Stats, "{}:{}",
        from,
        crate::log::Show(|f| {
            changed.iter().enumerate().try_for_each(|(i, (stat, d))| {
                write!(f, "{} {} {:+.1}", if i > 0 { "," } else { "" }, stat.name(), d)
            })
        })
    );
}

impl StatId {
    pub const COUNT: usize = StatId::Sociability as usize + 1;

    pub fn name(self) -> &'static str {
        match self {
            StatId::Fullness => "fullness",
            StatId::Energy => "energy",
            StatId::Comfort => "comfort",
            StatId::Playfulness => "playfulness",
            StatId::Focus => "focus",
            StatId::Fulfillment => "fulfillment",
            StatId::Cleanliness => "cleanliness",
            StatId::Intelligence => "intelligence",
            StatId::Maturity => "maturity",
            StatId::Affection => "affection",
            StatId::Fitness => "fitness",
            StatId::Serenity => "serenity",
            StatId::Courage => "courage",
            StatId::Loyalty => "loyalty",
            StatId::Manners => "manners",
            StatId::Curiosity => "curiosity",
            StatId::Sociability => "sociability",
        }
    }

    fn affected_by_sickness(self) -> bool {
        matches!(
            self,
            StatId::Serenity
                | StatId::Fulfillment
                | StatId::Playfulness
                | StatId::Comfort
                | StatId::Energy
                | StatId::Fitness
                | StatId::Focus
        )
    }
}

/// Which role this device is playing in an active visit. Determines
/// which side runs greeting/proximity-sniff/environment-broadcast logic
/// in the visit manager (Phase 5).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VisitRole {
    Inviter,
    Invitee,
}

/// Active playdate session. Set by the social scene the moment the
/// vreq/vok handshake completes; cleared when the visit ends (`vbye`,
/// timeout, or local exit). While `Some`, it holds a social session
/// across scene transitions so the visit runtime keeps receiving.
#[derive(Clone)]
pub struct VisitState {
    /// The peer's air address, which frames are sent to and come from.
    pub peer_addr: [u8; 6],
    /// The peer's lasting identity, which the friendship is kept under.
    pub peer_id: PetId,
    pub peer_name: heapless::String<PET_NAME_MAX>,
    pub role: VisitRole,
    /// Seconds the visit has been running in a location scene. Bumped
    /// each frame by `LocationScene::update`; folded into
    /// `GameContext::friends` when the visit ends.
    pub play_time: f32,
    /// Becomes true after the greeting ritual has fired on local-cat
    /// scene entry. Phase-5 hook.
    pub greeted: bool,
    /// Which room each pet is in, so they stay together.
    pub room: crate::room_sync::RoomSync,
    /// As the invitee: we're at the host's place, and our own world waits
    /// here (see [`crate::visit_world`]).
    pub guest: Option<crate::visit_world::GuestWorld>,
    /// The other pet's playdate protocol (see
    /// [`crate::social_msg::PLAYDATE_PROTOCOL`]), from its `ver `: which
    /// games we can play with it.
    pub peer_protocol: u8,
}

impl VisitState {
    /// The two players can play games against each other.
    pub fn versus(&self) -> bool {
        self.peer_protocol >= crate::social_msg::VERSUS_PROTOCOL
    }

    /// The other pet's firmware has `room`, so it can follow us there.
    pub fn knows_room(&self, room: SceneId) -> bool {
        match room {
            SceneId::Bathroom => self.peer_protocol >= crate::social_msg::BATHROOM_PROTOCOL,
            SceneId::Study => self.peer_protocol >= crate::social_msg::STUDY_PROTOCOL,
            _ => true,
        }
    }
}

/// Minutes in one in-game day.
pub const MINUTES_PER_GAME_DAY: u32 = 24 * 60;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PowerAction {
    Reboot,
    LightSleep,
    /// Debug: one-way deep sleep without saving first.
    DeepSleep,
    /// Save, then one-way deep sleep with no timer wake. No game time
    /// passes until a wake button boots the device again.
    #[cfg(deep_wake)]
    Hibernate,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FavWeather {
    Sunny,
    Rainy,
    Snowy,
    Overcast,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FoodKind {
    Kibble,
    WetFood,
    Treat,
    Fish,
    CaughtSnack,
}

/// Specific food/snack items the player can keep stock of.
/// Distinct from `FoodKind`, which is the coarse category used for meal variety.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum FoodItem {
    // Meals
    Kibble = 0,
    Cod,
    Haddock,
    Trout,
    Shrimp,
    Herring,
    Turkey,
    Tuna,
    Salmon,
    Chicken,
    Liver,
    Beef,
    Lamb,
    Mackerel,
    // Snacks
    Carrots,
    Pumpkin,
    Treats,
    FishBite,
    Eggs,
    Nugget,
    Milk,
    ChewStick,
    Puree,
}

pub const FOOD_ITEM_COUNT: usize = 23;

/// What's fixed about a food, apart from what eating it does for the cat
/// (see `behaviors::eating`).
#[derive(Clone, Copy)]
pub struct FoodInfo {
    pub label: &'static str,
    /// The label for the store's narrow menu, where a long one won't fit.
    pub store_label: &'static str,
    pub icon: &'static [u8],
    pub kind: FoodKind,
    pub is_snack: bool,
    /// What the store asks for a purchase.
    pub price: u16,
}

impl FoodItem {
    pub const fn info(self) -> FoodInfo {
        use FoodKind::*;

        const fn meal(label: &'static str, icon: &'static [u8], kind: FoodKind, price: u16) -> FoodInfo {
            FoodInfo { label, store_label: label, icon, kind, is_snack: false, price }
        }
        const fn snack(label: &'static str, icon: &'static [u8], kind: FoodKind, price: u16) -> FoodInfo {
            FoodInfo { is_snack: true, ..meal(label, icon, kind, price) }
        }

        match self {
            FoodItem::Kibble => meal(t!("Kibble"), icons::KIBBLE, Kibble, 5),
            FoodItem::Cod => meal(t!("Cod"), icons::FISH, Fish, 6),
            FoodItem::Haddock => meal(t!("Haddock"), icons::FISH, Fish, 7),
            FoodItem::Trout => meal(t!("Trout"), icons::FISH, Fish, 8),
            FoodItem::Shrimp => meal(t!("Shrimp"), icons::FISH, Fish, 9),
            FoodItem::Herring => meal(t!("Herring"), icons::FISH, Fish, 10),
            FoodItem::Turkey => meal(t!("Turkey"), icons::CHICKEN, WetFood, 10),
            FoodItem::Tuna => meal(t!("Tuna"), icons::FISH, Fish, 12),
            FoodItem::Salmon => meal(t!("Salmon"), icons::FISH, Fish, 12),
            FoodItem::Chicken => meal(t!("Chicken"), icons::CHICKEN, WetFood, 13),
            FoodItem::Liver => meal(t!("Liver"), icons::MEAL, WetFood, 14),
            FoodItem::Beef => meal(t!("Beef"), icons::MEAL, WetFood, 14),
            FoodItem::Lamb => meal(t!("Lamb"), icons::MEAL, WetFood, 15),
            FoodItem::Mackerel => meal(t!("Mackerel"), icons::FISH, Fish, 12),
            FoodItem::Carrots => snack(t!("Carrots"), icons::KIBBLE, CaughtSnack, 2),
            FoodItem::Pumpkin => snack(t!("Pumpkin"), icons::KIBBLE, CaughtSnack, 2),
            FoodItem::Treats => snack(t!("Treats"), icons::KIBBLE, Treat, 3),
            // "Bytes" on purpose: it's a digital cat.
            FoodItem::FishBite => FoodInfo { store_label: t!("Bytes"), ..snack(t!("Fish Bite"), icons::FISH, Fish, 4) },
            FoodItem::Eggs => snack(t!("Eggs"), icons::KIBBLE, Treat, 5),
            FoodItem::Nugget => FoodInfo { store_label: t!("Nuggets"), ..snack(t!("Nugget"), icons::KIBBLE, Treat, 5) },
            FoodItem::Milk => snack(t!("Milk"), icons::KIBBLE, CaughtSnack, 6),
            FoodItem::ChewStick => FoodInfo { store_label: t!("Sticks"), ..snack(t!("Chew Stick"), icons::KIBBLE, Treat, 6) },
            FoodItem::Puree => snack(t!("Puree"), icons::KIBBLE, CaughtSnack, 8),
        }
    }

    /// The coarse category that meal variety is judged by.
    pub const fn kind(self) -> FoodKind {
        self.info().kind
    }

    pub const fn label(self) -> &'static str {
        self.info().label
    }

    pub const fn is_snack(self) -> bool {
        self.info().is_snack
    }
}

/// Per-frame snapshot of player input. LocationScene refreshes this from the
/// current `Buttons` view before invoking the behavior layer so behaviors
/// (currently only Playing) can read held directions and one-shot presses.
/// A leaf pile the cat could dive into (see `ctx.leaf_pile`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LeafPileSpot {
    /// Foreground world-x of its left and right edges.
    pub left: i32,
    pub right: i32,
    /// Heaped up and worth diving into (not scattered).
    pub ready: bool,
}

/// A foreground critter the cat could play with (see `ctx.critters`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CritterSpot {
    pub id: u8,
    pub kind: crate::entities::critters::CritterKind,
    /// Its middle's foreground world-x, and how high that is above the
    /// scene's floor.
    pub x: i32,
    pub height: i32,
    /// Hopping or flying off after a swipe.
    pub fleeing: bool,
}

/// Room for the foreground critters listed in `ctx.critters`.
pub const MAX_CRITTER_SPOTS: usize = 8;

#[derive(Clone, Copy, Default)]
pub struct InputSnapshot {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub a: bool,
    pub b: bool,
    pub a_just_pressed: bool,
    pub b_just_pressed: bool,
    pub up_just_pressed: bool,
    pub down_just_pressed: bool,
    pub left_just_pressed: bool,
    pub right_just_pressed: bool,
    /// The player's presses are going to the room, not to an overlay (menu,
    /// popup, plant cursor, the big menu). Held bits are still filled in
    /// while it's false; a behavior that reads them for a game (training)
    /// pauses instead.
    pub focused: bool,
}

/// What the eating behavior records in `recent_meals`. Typed so the variety
/// penalty can compare entries cleanly.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MealEntry {
    Item(FoodItem),
    CaughtSnack,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum ToyVariant {
    String_ = 0,
    Feather,
    Mouse,
    Ball,
    Bubbles,
    Laser,
    /// Feathery-tailed ball. Shown as "Ball"; `Ball` is the yarn ball.
    FeatherBall,
}

pub const TOY_VARIANT_COUNT: usize = 7;

/// What's fixed about a toy.
#[derive(Clone, Copy)]
pub struct ToyInfo {
    pub label: &'static str,
    /// The label for the store's narrow menu, where a long one won't fit.
    pub store_label: &'static str,
    pub icon: &'static [u8],
    /// How the cat plays with it.
    pub play: PlayVariant,
    pub max_durability: u8,
    /// What the store asks for a new one.
    pub price: u16,
}

impl ToyVariant {
    pub const fn info(self) -> ToyInfo {
        const fn toy(label: &'static str, icon: &'static [u8], play: PlayVariant, max_durability: u8, price: u16) -> ToyInfo {
            ToyInfo { label, store_label: label, icon, play, max_durability, price }
        }

        match self {
            ToyVariant::String_ => toy(t!("String"), icons::STRING_ICON, PlayVariant::String, 28, 60),
            ToyVariant::Feather => toy(t!("Feather"), icons::FEATHER, PlayVariant::Feather, 28, 100),
            ToyVariant::Mouse => toy(t!("Mouse"), icons::MOUSE, PlayVariant::Mouse, 42, 120),
            ToyVariant::Ball => ToyInfo { store_label: t!("Yarn"), ..toy(t!("Yarn Ball"), icons::TOYS, PlayVariant::Ball, 42, 150) },
            ToyVariant::Bubbles => toy(t!("Bubbles"), icons::BUBBLES, PlayVariant::Bubbles, 35, 140),
            ToyVariant::Laser => toy(t!("Laser"), icons::LASER, PlayVariant::Laser, 100, 250),
            ToyVariant::FeatherBall => toy(t!("Ball"), icons::FEATHER_BALL, PlayVariant::FeatherBall, 35, 140),
        }
    }

    pub const fn label(self) -> &'static str {
        self.info().label
    }

    pub const fn max_durability(self) -> u8 {
        self.info().max_durability
    }

    pub const fn to_play_variant(self) -> PlayVariant {
        self.info().play
    }
}

#[derive(Clone, Copy)]
pub struct ToyEntry {
    pub variant: ToyVariant,
    pub durability: u8,
}

/// An owned accessory and how much wear it has left. At 0 it's too damaged
/// to wear until repaired at the store.
#[derive(Clone, Copy)]
pub struct AccessoryEntry {
    pub id: AccessoryId,
    pub condition: u16,
}

/// Condition of a new or repaired accessory: how many wear ticks it takes
/// before it's too damaged to wear.
pub const ACCESSORY_MAX_CONDITION: u16 = 240;

/// Roughly how many game days an everyday accessory (sturdiness 1) lasts,
/// worn constantly by a cat that rests in rooms of one kind. Flowers last
/// half as long, collars and fabric half as long again (see
/// `AccessoryId::sturdiness`).
const ACCESSORY_DAYS_ROUGH: f32 = 365.0;
const ACCESSORY_DAYS_NORMAL: f32 = 730.0;
const ACCESSORY_DAYS_CALM: f32 = 1095.0;

/// Each full rest in a game day counts this much less than the one before,
/// so the first few matter and a cat that sleeps all day (a neglected one
/// rests 50-100 times) wears its accessory only a little faster: the whole
/// day can't add up to more than 1 / (1 - falloff) = 5 first rests.
const REST_FALLOFF: f32 = 0.8;
/// Full naps and sleeps on a typical cared-for day (from the balance sim).
/// The day lengths above assume this many.
const TYPICAL_RESTS_PER_DAY: u32 = 10;

/// Chance that the `rest`-th full rest of the day (0 for the first) wears
/// `id` by one tick, resting in `room`.
pub fn accessory_wear_chance(id: AccessoryId, room: SceneId, rest: u8) -> f32 {
    let days = match room {
        SceneId::Outside
        | SceneId::Garage
        | SceneId::VacationPark
        | SceneId::VacationForest
        | SceneId::VacationBeach => ACCESSORY_DAYS_ROUGH,
        SceneId::Bedroom => ACCESSORY_DAYS_CALM,
        _ => ACCESSORY_DAYS_NORMAL,
    } * id.sturdiness();
    // Total weight of a typical day's rests: 1 + f + f^2 + ...
    let mut typical_day = 0.0;
    let mut w = 1.0;
    for _ in 0..TYPICAL_RESTS_PER_DAY {
        typical_day += w;
        w *= REST_FALLOFF;
    }
    let mut weight = 1.0;
    for _ in 0..rest.min(100) {
        weight *= REST_FALLOFF;
    }
    let ticks_per_day = ACCESSORY_MAX_CONDITION as f32 / days;
    (ticks_per_day / typical_day * weight).min(1.0)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum PotSize {
    Small = 0,
    Medium,
    Large,
    Planter,
}

pub const POT_SIZE_COUNT: usize = 4;

impl PotSize {
    pub const fn label(self) -> &'static str {
        match self {
            PotSize::Small => t!("Small pot"),
            PotSize::Medium => t!("Medium pot"),
            PotSize::Large => t!("Large pot"),
            PotSize::Planter => t!("Planter box"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum SeedKind {
    CatGrass = 0,
    Freesia,
    Sunflower,
    Rose,
    Fern,
}

pub const SEED_KIND_COUNT: usize = 5;

impl SeedKind {
    pub const fn label(self) -> &'static str {
        match self {
            SeedKind::CatGrass => t!("Cat Grass"),
            SeedKind::Freesia => t!("Freesia"),
            SeedKind::Sunflower => t!("Sunflower"),
            SeedKind::Rose => t!("Rose"),
            SeedKind::Fern => t!("Fern"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum ToolKind {
    Spade = 0,
    WateringCan,
}

pub const TOOL_COUNT: usize = 2;

impl ToolKind {
    pub const fn label(self) -> &'static str {
        match self {
            ToolKind::Spade => t!("Spade"),
            ToolKind::WateringCan => t!("Watering Can"),
        }
    }
}

pub const RECENT_HISTORY: usize = 5;

/// Global cap on live plants across every scene. Sized for "16 pots per
/// scene" across 5 plantable scenes.
pub const MAX_PLANTS: usize = 80;

/// Pending cross-scene move request. Set when the player picks "Move to <scene>"
/// in the Tend menu; consumed when the destination scene's enter() fires.
#[derive(Clone, Copy)]
pub struct PendingGardeningMove {
    pub plant_id: u32,
    pub dest_scene: SceneId,
}

/// Number of plants populated by `starter_plants()`. Drives the initial value
/// of `next_plant_id` so the first player-placed plant uses a fresh id.
pub const STARTER_PLANT_COUNT: usize = 8;

/// Developer-seeded plants placed in each room on first boot, so the world
/// feels inhabited without immediately demanding player attention.
pub fn starter_plants() -> Vec<Plant, MAX_PLANTS> {
    use crate::plant_system::Plant as P;
    let mut v: Vec<Plant, MAX_PLANTS> = Vec::new();
    let mut id: u32 = 0;
    let mut push = |seed: Option<crate::context::SeedKind>,
                    scene: SceneId,
                    layer: PlantLayer,
                    x: i32,
                    y_snap: i32,
                    pot: PotKind,
                    stage: PlantStage,
                    age_hours: u32,
                    mirror: bool|
     -> Plant {
        let plant = P {
            id,
            seed,
            scene,
            layer,
            x,
            y_snap,
            pot,
            stage,
            age_hours,
            water_debt: 0.0,
            fertilizer: 0.0,
            planted_day: Some(0),
            mirror,
            aged: false,
        };
        id += 1;
        plant
    };
    let _ = v.push(push(
        Some(SeedKind::Rose), SceneId::Inside, PlantLayer::Midground,
        108, 29, PotKind::Small, PlantStage::Growing, 200, false,
    ));
    let _ = v.push(push(
        Some(SeedKind::CatGrass), SceneId::Kitchen, PlantLayer::Background,
        148, 24, PotKind::Medium, PlantStage::Mature, 160, false,
    ));
    let _ = v.push(push(
        Some(SeedKind::CatGrass), SceneId::Outside, PlantLayer::Foreground,
        10, 63, PotKind::Small, PlantStage::Growing, 160, false,
    ));
    let _ = v.push(push(
        Some(SeedKind::Sunflower), SceneId::Outside, PlantLayer::Midground,
        130, 61, PotKind::Ground, PlantStage::Mature, 360, true,
    ));
    let _ = v.push(push(
        Some(SeedKind::CatGrass), SceneId::Outside, PlantLayer::Midground,
        40, 61, PotKind::Ground, PlantStage::Thriving, 150, false,
    ));
    let _ = v.push(push(
        Some(SeedKind::CatGrass), SceneId::Outside, PlantLayer::Background,
        110, 56, PotKind::Ground, PlantStage::Thriving, 320, false,
    ));
    let _ = v.push(push(
        Some(SeedKind::Rose), SceneId::Treehouse, PlantLayer::Foreground,
        15, 63, PotKind::Small, PlantStage::Young, 72, false,
    ));
    let _ = v.push(push(
        Some(SeedKind::Freesia), SceneId::Treehouse, PlantLayer::Midground,
        120, 59, PotKind::Medium, PlantStage::Thriving, 88, true,
    ));
    v
}

/// A colour for the LED to switch to at a set moment. Scenes queue these
/// when the LED needs better timing than the 12 FPS frame loop gives (a
/// metronome, Morse playback); the main loop applies them while it waits
/// between frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LedCue {
    /// Microseconds since boot, as from `platform::time::now_us`.
    pub at_us: u64,
    pub rgb: (u8, u8, u8),
}

pub const LED_CUES_MAX: usize = 24;

/// Settings for the timer-style tools, carried between visits within one
/// session so each reopens as it was left. Never saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolPrefs {
    /// Index into the timer's countdown durations.
    pub countdown: u8,
    /// Indexes into the interval durations, and the round count.
    pub interval_work: u8,
    pub interval_rest: u8,
    pub interval_rounds: u8,
    /// Pomodoro focus, break and long break, in minutes.
    pub pomodoro: [u8; 3],
    pub breathe_pattern: u8,
    pub breathe_level: u8,
    pub metronome_bpm: u16,
    pub metronome_beats: u8,
    pub morse_wpm: u8,
    /// Remote mode, an index into `ble::keys::MODES`.
    #[cfg(feature = "ble")]
    pub remote_mode: u8,
}

impl ToolPrefs {
    pub const DEFAULT: Self = Self {
        countdown: 10,
        interval_work: 6,
        interval_rest: 2,
        interval_rounds: 8,
        pomodoro: [25, 5, 15],
        breathe_pattern: 0,
        breathe_level: 2,
        metronome_bpm: 100,
        metronome_beats: 4,
        morse_wpm: 8,
        #[cfg(feature = "ble")]
        remote_mode: 0,
    };
}

/// Flashlight settings carried between visits within one session.
#[cfg(rgb_led)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlashlightPrefs {
    /// Index into the flashlight's mode list.
    pub mode: u8,
    /// Brightness step for the preset modes.
    pub level: u8,
    /// Colour for the RGB mode.
    pub rgb: [u8; 3],
}

#[cfg(rgb_led)]
impl FlashlightPrefs {
    pub const DEFAULT: Self = Self { mode: 0, level: 5, rgb: [160, 80, 255] };
}

pub struct GameContext {
    pub health: f32,
    pub fullness: f32,
    pub energy: f32,
    pub comfort: f32,
    pub playfulness: f32,
    pub focus: f32,

    pub fulfillment: f32,
    pub cleanliness: f32,
    pub intelligence: f32,
    pub maturity: f32,
    pub affection: f32,

    pub fitness: f32,
    pub serenity: f32,

    pub courage: f32,
    pub loyalty: f32,
    pub manners: f32,
    pub curiosity: f32,
    pub sociability: f32,

    pub sickness: f32,

    pub time_speed: f32,

    pub coins: i32,

    // Inventory, separate per-category storage. Counts are indexed by enum
    // discriminant (use `as usize`). Toys are a sparse list with per-instance
    // durability since each variant has at most one entry in the player's bag.
    pub food_stock: [u8; FOOD_ITEM_COUNT],
    pub toys: Vec<ToyEntry, TOY_VARIANT_COUNT>,
    /// Owned accessories, at most one of each.
    pub accessories: Vec<AccessoryEntry, ACCESSORY_COUNT>,
    /// What the cat is wearing. Always an owned accessory in good enough
    /// condition to wear.
    pub accessory_worn: Option<AccessoryId>,
    /// Game day `accessory_rests_today` counts for.
    pub accessory_wear_day: Option<u32>,
    /// Full rests so far that day; later ones wear accessories less (see
    /// [`GameContext::wear_accessory_after_rest`]).
    pub accessory_rests_today: u8,
    pub pots: [u8; POT_SIZE_COUNT],
    pub seeds: [u8; SEED_KIND_COUNT],
    pub tools: [bool; TOOL_COUNT],
    pub fertilizer: u8,
    pub medicine: u8,
    /// What moves the slow stats (RAM only, not saved). See `care_memory`.
    pub care: crate::care_memory::CareMemory,
    /// The cat's inner life: its sense of real time and the real-world
    /// entropy in its choices. Saved. See `spirit`.
    pub spirit: crate::spirit::Spirit,
    /// Real seconds the cat has been hungry enough to get sick (fullness
    /// below `needs::HUNGER_SICK_BELOW`). RAM only, not saved.
    pub starving_secs: f32,
    /// How wet the rain has left the cat. RAM only, not saved.
    pub wetness: crate::wetness::Wetness,
    /// Set when the player administers a dose; cleared by a sleep/nap cycle.
    /// Drives the healing tick during the next rest.
    pub medicine_pending: bool,
    /// Game day of the last checkup that gave its boost, if any. The vet
    /// gives one boosted checkup per game day (see `checkup`).
    pub last_checkup_day: Option<u32>,
    /// The vaccine protects while `day_number` is below this (0: never
    /// vaccinated). See `vaccinated`.
    pub vaccine_until_day: u32,

    pub zoomies_high_score: i32,
    pub maze_best_time: i32,
    pub snake_high_score: i32,
    pub memory_best_score: i32,
    pub meowltiply_high_score: i32,
    pub cattree_high_score: u32,
    pub balancing_high_score: u32,
    pub breakout_high_score: u32,
    pub pestcontrol_high_score: u32,
    pub meowteor_high_score: u32,
    /// Highest Herding level cleared.
    pub herding_best_level: u32,
    /// Best Treat Toss round total.
    pub treattoss_high_score: u32,
    /// Sudokat board in progress, row by row. 0 is blank. An entry is never
    /// set where there is a given. All-zero givens means no board.
    pub sudokat_givens: [u8; 81],
    pub sudokat_entries: [u8; 81],
    /// 0 Easy, 1 Normal, 2 Hard.
    pub sudokat_difficulty: u8,

    // World/environment state, advanced by TimeSystem each frame.
    pub time_hours: u8,
    pub time_minutes: u8,
    pub day_number: u32,
    pub season_offset: u16,
    pub season: Season,
    pub moon_phase: u8,
    pub weather: Weather,
    pub temperature: f32,
    pub weather_step: u32,
    pub weather_timer: f32,
    pub meteor_shower_timer: f32,
    /// How deep the snow lies outside, 0 (none) to 1 (as deep as it gets).
    /// Builds up while it snows and melts above freezing (see
    /// [`crate::weather_system`]).
    pub snow_depth: f32,
    pub weather_station: crate::weather_station::WeatherStation,
    /// Each day's high and low for the last two weeks, for the
    /// thermograph (see [`crate::temp_history`]).
    pub temp_history: crate::temp_history::TempHistory,
    /// A telescope stands in the treehouse (bought at the store), opening
    /// the star map.
    pub telescope: bool,
    /// A crystal ball stands on the bedroom dresser (bought at the store),
    /// opening a look into the cat's inner life.
    pub crystal_ball: bool,
    /// The bathroom's litterbox: how used it is, and when the cat next
    /// needs it.
    pub litterbox: crate::litterbox::Litterbox,

    pub last_main_scene: SceneId,
    /// Store section a link asked the store to open on (runtime only, not
    /// saved). The store consumes it on entry.
    pub store_section: Option<crate::scenes::store_scene::StoreSection>,

    // Behavior-system state.
    pub recent_behaviors: Vec<BehaviorId, RECENT_HISTORY>,
    pub current_behavior_name: Option<&'static str>,
    pub pending_wake_greeting: bool,
    /// Behaviors left until a post-meal groom (runtime only, not saved).
    pub post_meal_groom_in: Option<u8>,
    /// What it's doing now broke in on (or followed) crying: being comforted,
    /// it won't refuse.
    pub was_crying: bool,
    /// A witch-costume cat was interrupted: the room plays a poof over the
    /// cat as it turns back (runtime only, not saved).
    pub pending_poof: bool,
    /// `game_minute` when the cat last poofed into the witch costume, for
    /// spacing them out (runtime only, not saved).
    pub last_witch_minute: Option<u32>,
    /// The debug Environment screen's holiday setting (runtime only, not
    /// saved).
    pub holiday_override: crate::holidays::HolidayOverride,
    /// Today's [`alignment`](Self::alignment), once it's been worked out
    /// (not saved).
    alignment_memo: crate::planets::AlignmentMemo,
    /// The debug Environment screen's snow depth, shown in place of
    /// `snow_depth` (runtime only, not saved).
    pub snow_override: Option<f32>,
    /// `game_minute` when the cat last dove into a leaf pile, for spacing
    /// them out (runtime only, not saved).
    pub last_leaf_dive_minute: Option<u32>,
    /// `game_minute` when the cat last played with a critter, for spacing
    /// it out (runtime only, not saved).
    pub last_critter_play_minute: Option<u32>,

    // Scene-supplied bounds and props (set by scenes during enter()).
    pub scene_x_min: i32,
    pub scene_x_max: i32,
    pub cat_bed_x: Option<i32>,
    /// Foreground world-x span (left, right) of the cat bed rim, for
    /// behaviors that interact with the bed's edge (e.g. pawing at it).
    pub cat_bed_span: Option<(i32, i32)>,
    /// How many pixels further up the floor (further back) than usual the
    /// cat bed stands.
    pub cat_bed_raise: i32,
    /// The backyard's leaf pile, when there is one: its foreground world-x
    /// span and whether it's heaped up (not scattered).
    pub leaf_pile: Option<LeafPileSpot>,
    /// Set by the leaf-dive behavior as the cat hits the pile (the
    /// direction it was going); the room scatters the pile and clears it.
    pub leaf_pile_hit: Option<i8>,
    /// The scene's foreground critters, listed by it every update (see
    /// `entities::critters`). Empty where there are none.
    pub critters: Vec<CritterSpot, MAX_CRITTER_SPOTS>,
    /// Set by the critter-play behavior when a swipe connects: the
    /// critter's id and the way away from the cat. The scene makes it
    /// flee and clears this.
    pub critter_poke: Option<(u8, i8)>,
    /// The critter pinned under the cat's paw, which keeps still.
    pub critter_held: Option<u8>,
    /// The water bowl's center, when the scene has one: the layer it's
    /// drawn in and its x in that layer's world.
    pub water_bowl: Option<(crate::environment::Layer, i32)>,
    /// The middle of the scene's litterbox, on the cat's floor.
    pub litterbox_x: Option<i32>,
    /// The cat is in the litterbox, so the box is drawn over its feet.
    pub in_litterbox: bool,
    pub in_cat_bed: bool,
    /// Furniture in this scene the cat can hop up onto (couch, bed).
    pub perches: &'static [crate::behaviors::climbing::Perch],
    /// What the cat last hopped up on one for, which decides which suit it.
    pub climb_for: crate::behavior::BehaviorId,
    /// Set while the cat is up on one of `perches`.
    pub perch: Option<crate::behaviors::climbing::Perched>,
    /// Foreground-layer camera offset, refreshed by LocationScene each frame
    /// so behaviors can convert character world-x into screen-x without
    /// plumbing the environment through every call.
    pub scene_camera_x: i32,

    /// Per-frame input view set by the active scene before behavior updates
    /// so behaviors (currently only Playing) can react to held directions
    /// and one-shot B/A presses.
    pub input: InputSnapshot,

    // RNG seed used by the behavior layer.
    pub rng: u32,
    // Hardware RNG handle for code paths that need fresh entropy (e.g. adoption
    // seed generation). Carries no state; `Rng` is a zero-sized peripheral
    // marker; it's stashed on the context so scenes can reach it without
    // plumbing a separate parameter.
    pub hw_rng: Rng,
    /// The ADC: physical noise for adoption seeds and the battery voltage.
    /// `None` only on a context built outside `Game::new`.
    pub analog: Option<Analog>,

    /// On-board WS2812 RGB LED handle (GPIO8). Stored on the context so the
    /// LED debug scene can drive it without a separate plumbing path.
    pub led: Led,

    // Cross-scene signals.
    pub pending_scene: Option<SceneId>,
    pub pending_popup_icon: Option<&'static str>,
    pub pending_power: Option<PowerAction>,
    /// Set by the Vocalizing behavior when it transitions from
    /// WindingUp into the actual Vocalizing phase. `LocationScene`
    /// reads-and-clears this each frame: a park cat there may answer it,
    /// and (with `ble`) it goes out as a `voc ` frame: to the other pet on
    /// a playdate, or else to all nearby cats if ours is outdoors.
    pub pending_vocalize_broadcast: Option<&'static str>,
    /// Where the next Greeting stands and faces. Set by `LocationScene`
    /// when entering a scene during an active visit or when a
    /// `vgrt` / `vprx` packet arrives; read-and-cleared by
    /// `GreetingBehavior::enter`. `None` means "sniff in place".
    pub pending_greeting: Option<crate::behaviors::greeting::GreetingSpot>,
    /// Set by `Game` after every wifi scan. `LocationScene` starts a sniff
    /// right away if the cat is doing something calm; otherwise the behavior
    /// manager picks it up at the next behavior boundary. Runtime only.
    pub pending_scan_sniff: bool,

    /// Aggregate plant-health score for the current scene. Recomputed every
    /// frame by LocationScene from `ctx.plants` (thriving +2, healthy +1,
    /// wilted/dormant -1, dead -2). Behaviors read it during completion
    /// bonuses instead of walking `ctx.plants` themselves.
    pub scene_plant_health: i8,
    pub in_familiar_location: bool,

    /// Long-lived AP list. Survives reboots via the save file. Entries here
    /// are what `in_familiar_location` checks against.
    pub wifi_familiar: Vec<WifiEntry, WIFI_FAMILIAR_MAX>,
    /// Short-lived AP list. Entries here are candidates that haven't been
    /// seen enough times yet to count as "familiar".
    pub wifi_recent: Vec<WifiEntry, WIFI_RECENT_MAX>,
    /// The same two lists for Bluetooth devices, which is how boards
    /// without Wi-Fi learn where home is (`bssid` holds the device
    /// address). Kept in the save on every board.
    pub ble_familiar: Vec<WifiEntry, BLE_FAMILIAR_MAX>,
    pub ble_recent: Vec<WifiEntry, BLE_RECENT_MAX>,
    /// Playdate peers this pet has spent time with. Drives familiarity.
    pub friends: Vec<FriendEntry, FRIENDS_MAX>,
    /// The kittens not chosen at adoption, who sometimes come to the park
    /// (see [`crate::littermates`]).
    pub littermates: Vec<crate::littermates::Littermate, { crate::littermates::LITTERMATES_MAX }>,
    /// Set by the debug scene's "Scan" action; Game::update consumes it
    /// next frame and drives a synchronous scan. Out-of-band from the
    /// hourly midpoint scan so the debug UI can force a fresh result.
    #[cfg(feature = "wifi")]
    pub wifi_scan_requested: bool,
    /// Set by a scene that must not be interrupted by idle sleep, like the
    /// flashlight while it's lit. The screen still dims. Never saved.
    pub keep_awake: bool,
    /// True while the screen is off and the game runs its sleep steps
    /// (`SceneManager::sleep_update`). The cat only really works its
    /// problems out (`spirit::mind`) while the screen is on. Never saved.
    pub screen_dark: bool,
    /// How the flashlight was left, so it reopens the same way. Kept for
    /// the session only; never saved.
    #[cfg(rgb_led)]
    pub flashlight: FlashlightPrefs,
    /// Settings for the timer, Pomodoro, breathing, metronome and Morse
    /// tools. Kept for the session only; never saved.
    pub tool_prefs: ToolPrefs,
    /// Timed LED changes, earliest first. See [`LedCue`]. Never saved.
    pub led_cues: heapless::Vec<LedCue, LED_CUES_MAX>,
    /// True only while writing the pre-scan save, so that save records
    /// "a scan started at this save's moment". Loaded back on boot to defer
    /// the first scan, since no clock survives a reset.
    pub scan_started: bool,
    /// Hardware reset reason for this boot, for the debug wifi screen. Read
    /// from a chip register at boot; never saved.
    pub last_reset_reason: heapless::String<24>,
    /// The panic that caused this boot's reset, if any. Taken from RTC RAM
    /// at boot for the Power debug screen; never saved.
    pub last_crash: Option<crate::platform::persist::CrashRecord>,

    /// WiFi radio controller. `Some` only while the radio is acquired;
    /// `None` at rest. Managed by [`crate::radio`].
    #[cfg(feature = "wifi")]
    pub wifi: Option<WifiController<'static>>,

    /// Stash for the WiFi peripheral while the radio is off. `wifi::new`
    /// consumes this on acquire; teardown steals it back via
    /// `WIFI::steal()` so the next acquire can re-init.
    #[cfg(feature = "wifi")]
    pub wifi_peripheral: Option<WIFI<'static>>,

    /// Refcount of how many subsystems currently want the Wi-Fi radio up.
    /// Bumped by [`crate::radio::acquire`], decremented by
    /// [`crate::radio::release`]; the actual init/teardown happens on
    /// the 0/1 transitions. Always 0 on boards without `wifi`.
    pub radio_users: u8,

    /// Pet-to-pet sessions and the Bluetooth session serving them.
    /// Managed by [`crate::social_link`].
    #[cfg(feature = "ble")]
    pub social: crate::social_link::SocialSessions,
    /// What the room and a `Together` behavior share during a playdate.
    pub together: crate::together::Shared,
    /// The walk between houses to show next, around a visit (see
    /// [`crate::scenes::travel_scene`]).
    #[cfg(feature = "ble")]
    pub trip: Option<crate::scenes::travel_scene::Trip>,

    /// Active playdate, if any. Holds one social session for as long as
    /// it is `Some`: the social scene starts it on handshake success and
    /// `end_visit` stops it.
    pub visit: Option<VisitState>,
    /// A match against the other player, handed to the game scene that
    /// plays it (see [`crate::versus`]). Never saved.
    pub versus: Option<crate::versus::Match>,
    /// The other player moved in a match: counts as activity, so waiting
    /// on them doesn't put the device to sleep (which would end the
    /// playdate). `Game` reads and clears it.
    pub peer_activity: bool,

    /// True while the player is on a vacation scene. Suppresses the
    /// behavior-layer's auto-pick scene exit so the pet stays put.
    pub on_vacation: bool,
    /// Set by the active vacation scene once the enjoyment cap is reached;
    /// drives the vocalizing behavior to surface a "home" bubble icon.
    pub wants_to_go_home: bool,

    // --- Plant / gardening state ---
    pub plants: Vec<Plant, MAX_PLANTS>,
    pub next_plant_id: u32,
    /// Absolute in-game hour index (day_number * 24 + time_hours) at the last
    /// plant tick. None on cold boot, first tick anchors instead of catching
    /// up so saved water_debt remains authoritative.
    pub last_plant_tick_hour: Option<u32>,
    pub pending_gardening_move: Option<PendingGardeningMove>,

    // Pet identity, set during the adoption scene from a 64-bit seed.
    pub pet_seed: u64,
    pub pet_name: heapless::String<PET_NAME_MAX>,
    /// The pose on the pet info page, picked at adoption. `None` for a
    /// cat from before portraits were saved: see [`Self::portrait`].
    pub pet_portrait: Option<PoseId>,
    pub pet_gender: Option<PetGender>,
    pub star_sign: Option<StarSign>,

    // Personality-derived favorites. All set during adoption from `pet_seed`.
    pub fav_weather: Option<FavWeather>,
    pub fav_meal: Option<FoodItem>,
    pub least_fav_meal: Option<FoodItem>,
    pub fav_snack: Option<FoodItem>,
    pub least_fav_snack: Option<FoodItem>,
    pub fav_toy: Option<ToyVariant>,
    pub least_fav_toy: Option<ToyVariant>,
    pub fav_location: Option<SceneId>,
    pub least_fav_location: Option<SceneId>,

    /// Last few meals (per-item granularity). Drives the eating-behavior
    /// variety penalty and the snack-streak sickness ramp.
    pub recent_meals: Vec<MealEntry, RECENT_HISTORY>,

    // First-run tutorial state.
    pub first_impressions: bool,
    // Milestones tracked by interaction behaviors for first-time bonuses.
    pub milestone_fed: bool,
    pub milestone_petted: bool,
    pub milestone_played: bool,
    pub milestone_groomed: bool,
    pub milestone_store: bool,

    /// Instant of the most recent successful save. `None` until the first
    /// save (or load, which also stamps this). Drives `save::save_if_needed`.
    pub last_save_time: Option<Instant>,
    /// Our own world's in-game time ([`Self::game_minute`]) at the most
    /// recent successful save or load. `None` until then. Has
    /// hibernation save again when the last one is old.
    pub last_save_game_minute: Option<u32>,
    /// What the player had at the most recent successful save or load.
    /// `None` until then. Lets hibernation skip a save when nothing they'd
    /// miss has changed.
    pub last_save_marks: Option<crate::save_marks::SaveMarks>,
}

impl GameContext {
    /// Pay `cost` coins. False, and nothing paid, if there aren't enough.
    pub fn try_spend(&mut self, cost: u16) -> bool {
        let enough = self.coins >= cost as i32;
        if enough {
            self.coins -= cost as i32;
        }
        enough
    }

    /// In-game time as minutes since day 0, 00:00.
    pub fn game_minute(&self) -> u32 {
        self.day_number
            .saturating_mul(MINUTES_PER_GAME_DAY)
            .saturating_add(self.time_hours as u32 * 60 + self.time_minutes as u32)
    }

    // Never inlined, so `Game::init_in` can hand its own `context` field to
    // this call as the return slot instead of building the (8 KB) context
    // on the stack and copying it over.
    #[inline(never)]
    pub fn new(led: Led) -> Self {
        Self {
            health: 50.0,
            fullness: 50.0,
            energy: 50.0,
            comfort: 50.0,
            playfulness: 50.0,
            focus: 50.0,
            fulfillment: 50.0,
            cleanliness: 50.0,
            intelligence: 50.0,
            maturity: 50.0,
            affection: 50.0,
            fitness: 50.0,
            serenity: 50.0,
            courage: 50.0,
            loyalty: 50.0,
            manners: 50.0,
            curiosity: 50.0,
            sociability: 50.0,
            sickness: 0.0,
            time_speed: 1.0,
            coins: 150,
            food_stock: {
                let mut s = [0u8; FOOD_ITEM_COUNT];
                s[FoodItem::Kibble as usize] = 5;
                s[FoodItem::Nugget as usize] = 3;
                s
            },
            toys: Vec::new(),
            accessories: Vec::new(),
            accessory_worn: None,
            accessory_wear_day: None,
            accessory_rests_today: 0,
            pots: [0u8; POT_SIZE_COUNT],
            seeds: [0u8; SEED_KIND_COUNT],
            tools: [false; TOOL_COUNT],
            fertilizer: 0,
            medicine: 0,
            medicine_pending: false,
            last_checkup_day: None,
            vaccine_until_day: 0,
            care: crate::care_memory::CareMemory::new(),
            spirit: crate::spirit::Spirit::new(),
            starving_secs: 0.0,
            wetness: crate::wetness::Wetness::DRY,
            zoomies_high_score: 0,
            maze_best_time: 0,
            snake_high_score: 0,
            memory_best_score: -1,
            meowltiply_high_score: 0,
            cattree_high_score: 0,
            balancing_high_score: 0,
            breakout_high_score: 0,
            pestcontrol_high_score: 0,
            meowteor_high_score: 0,
            herding_best_level: 0,
            treattoss_high_score: 0,
            sudokat_givens: [0; 81],
            sudokat_entries: [0; 81],
            sudokat_difficulty: 0,

            time_hours: 12,
            time_minutes: 0,
            day_number: 0,
            // All pets start a week into spring (day 0 is March 8th).
            season_offset: 66,
            season: Season::Spring,
            moon_phase: 2,
            weather: Weather::Clear,
            temperature: 20.0,
            weather_step: 0,
            weather_timer: 0.0,
            meteor_shower_timer: 0.0,
            snow_depth: 0.0,
            weather_station: crate::weather_station::WeatherStation {
                owned: false,
                damaged: false,
                installed_day: 0,
            },
            temp_history: crate::temp_history::TempHistory::new(),
            telescope: false,
            crystal_ball: false,
            litterbox: Default::default(),

            last_main_scene: SceneId::Inside,
            store_section: None,

            recent_behaviors: Vec::new(),
            current_behavior_name: None,
            pending_wake_greeting: false,
            post_meal_groom_in: None,
            was_crying: false,
            pending_poof: false,
            last_witch_minute: None,
            holiday_override: crate::holidays::HolidayOverride::Auto,
            alignment_memo: Default::default(),
            snow_override: None,
            last_leaf_dive_minute: None,
            last_critter_play_minute: None,

            scene_x_min: 10,
            scene_x_max: 118,
            cat_bed_x: None,
            cat_bed_span: None,
            cat_bed_raise: 0,
            leaf_pile: None,
            leaf_pile_hit: None,
            critters: Vec::new(),
            critter_poke: None,
            critter_held: None,
            water_bowl: None,
            litterbox_x: None,
            in_litterbox: false,
            in_cat_bed: false,
            perches: &[],
            climb_for: crate::behavior::BehaviorId::Idle,
            perch: None,
            scene_camera_x: 0,
            input: InputSnapshot::default(),

            rng: 0xC0FFEEu32,
            hw_rng: Rng::new(),
            analog: None,
            led,

            pending_scene: None,
            pending_popup_icon: None,
            pending_vocalize_broadcast: None,
            pending_greeting: None,
            pending_scan_sniff: false,
            pending_power: None,

            scene_plant_health: 0,
            in_familiar_location: true,
            wifi_familiar: Vec::new(),
            wifi_recent: Vec::new(),
            ble_familiar: Vec::new(),
            ble_recent: Vec::new(),
            friends: Vec::new(),
            littermates: Vec::new(),
            #[cfg(feature = "wifi")]
            wifi_scan_requested: false,
            keep_awake: false,
            screen_dark: false,
            versus: None,
            peer_activity: false,
            #[cfg(rgb_led)]
            flashlight: FlashlightPrefs::DEFAULT,
            tool_prefs: ToolPrefs::DEFAULT,
            led_cues: heapless::Vec::new(),
            scan_started: false,
            last_reset_reason: heapless::String::new(),
            last_crash: None,
            #[cfg(feature = "wifi")]
            wifi: None,
            #[cfg(feature = "wifi")]
            wifi_peripheral: None,
            radio_users: 0,
            #[cfg(feature = "ble")]
            social: crate::social_link::SocialSessions::default(),
            together: Default::default(),
            #[cfg(feature = "ble")]
            trip: None,
            visit: None,

            on_vacation: false,
            wants_to_go_home: false,

            plants: starter_plants(),
            next_plant_id: STARTER_PLANT_COUNT as u32,
            last_plant_tick_hour: None,
            pending_gardening_move: None,

            pet_seed: 0,
            pet_name: heapless::String::new(),
            pet_portrait: None,
            pet_gender: None,
            star_sign: None,

            fav_weather: None,
            fav_meal: None,
            least_fav_meal: None,
            fav_snack: None,
            least_fav_snack: None,
            fav_toy: None,
            least_fav_toy: None,
            fav_location: None,
            least_fav_location: None,

            recent_meals: Vec::new(),

            first_impressions: false,
            milestone_fed: false,
            milestone_petted: false,
            milestone_played: false,
            milestone_groomed: false,
            milestone_store: false,

            last_save_time: None,
            last_save_game_minute: None,
            last_save_marks: None,
        }
    }

    pub fn meteor_shower_happening(&self) -> bool {
        self.meteor_shower_timer > 0.0
    }

    /// The foreground world-x that's on screen at the water bowl's center
    /// right now. Moves as the camera pans when the bowl is on another layer.
    pub fn water_bowl_fg_x(&self) -> Option<i32> {
        self.water_bowl
            .map(|(layer, x)| crate::environment::foreground_x(x, layer, self.scene_camera_x))
    }

    /// The holidays on where we are right now: the host's on a playdate
    /// (none if its firmware doesn't say), else ours from the calendar.
    /// The debug override wins either way.
    /// Halloween season: the game calendar's October, or the witch moon
    /// (which the debug Environment screen can force on).
    pub fn spooky_season(&self) -> bool {
        let d = crate::time_system::day_of_year(self.day_number, self.season_offset);
        crate::time_system::OCTOBER_DAYS.contains(&d)
            || self.holidays().has(crate::holidays::Holiday::WitchMoon)
    }

    pub fn holidays(&self) -> crate::holidays::Holidays {
        let here = match crate::visit_world::guest(self) {
            Some(g) => g.host_holidays.unwrap_or_default(),
            None => crate::holidays::at(self.day_number, self.season_offset, self.time_hours),
        };
        self.holiday_override.apply(here)
    }

    /// How deep the snow outside looks right now, 0 to 1: the debug
    /// override, else ours. None on a playdate, where the ground is the
    /// host's and we don't know theirs.
    pub fn shown_snow(&self) -> f32 {
        if let Some(d) = self.snow_override {
            return d;
        }
        if crate::visit_world::guest(self).is_some() {
            return 0.0;
        }
        self.snow_depth
    }

    /// The in-game year where we are right now (the host's on a playdate),
    /// for laying out what changes every year.
    pub fn holiday_year(&self) -> u32 {
        match crate::visit_world::guest(self) {
            Some(g) => g.host_year,
            None => crate::time_system::year(self.day_number, self.season_offset),
        }
    }

    /// How many days into the moon's phase it is where we are: the host's
    /// on a playdate (if its firmware says), else ours.
    pub fn moon_day(&self) -> u32 {
        crate::visit_world::guest(self)
            .and_then(|g| g.host_moon_day)
            .map_or(self.day_number % crate::time_system::MOON_PHASE_DAYS, u32::from)
    }

    /// How far through its cycle the moon in the sky is right now (0 new,
    /// 0.5 full), which says where it is: it rises later each day. Goes by
    /// the phase shown (so the debug override and a playdate's host moon
    /// move it too), how many days into that phase the host is on a
    /// playdate (if its firmware says), else ours, and the hour.
    pub fn moon_age(&self) -> f32 {
        use crate::time_system::moon_age_at;
        let day_in_phase = self.moon_day();
        let hours = self.time_hours as f32 + self.time_minutes as f32 / 60.0;
        moon_age_at(self.moon_phase, day_in_phase, hours)
    }

    /// The eclipse on today where we are: the host's on a playdate (none
    /// if its firmware doesn't say), else the debug override's (forcing
    /// the eclipse holiday makes it total), else the calendar's.
    pub fn eclipse(&self) -> Option<crate::time_system::Eclipse> {
        use crate::holidays::{Holiday, HolidayOverride};
        if let Some(g) = crate::visit_world::guest(self) {
            return g.host_eclipse;
        }
        match self.holiday_override {
            HolidayOverride::Auto => crate::time_system::eclipse_on(self.day_number, self.season_offset),
            HolidayOverride::Force(Holiday::Eclipse) => Some(crate::time_system::Eclipse::Total),
            HolidayOverride::Force(_) | HolidayOverride::Off => None,
        }
    }

    /// The moon is covering some of the sun right now.
    pub fn eclipse_happening(&self) -> bool {
        crate::sky::sun_cover(self).is_some()
    }

    /// The day on the calendar where we are, counted from a New Year (so
    /// every 365th is one): the host's on a playdate, or none if its
    /// firmware doesn't say.
    pub fn calendar_day(&self) -> Option<u32> {
        match crate::visit_world::guest(self) {
            Some(g) => Some(g.host_year * 365 + g.host_day_of_year? as u32),
            None => Some(self.day_number + self.season_offset as u32),
        }
    }

    /// Where Venus and Jupiter are right now.
    pub fn planets(&self) -> Option<crate::planets::Planets> {
        let hours = self.time_hours as f32 + self.time_minutes as f32 / 60.0;
        Some(crate::planets::at(self.calendar_day()?, hours))
    }

    /// How the planets line up today, if they do.
    pub fn alignment(&self) -> Option<crate::planets::Alignment> {
        use crate::time_system::{first_day_of_phase, MOON_CYCLE_DAYS};
        let moon_day = (first_day_of_phase(self.moon_phase) + self.moon_day()) % MOON_CYCLE_DAYS;
        self.alignment_memo.get(self.calendar_day()?, moon_day)
    }

    /// The moon has joined the lined-up planets, and it's the dark half of
    /// the night that's seen in: from when the stars come out until
    /// midnight, or from midnight until they go.
    pub fn moon_alignment_happening(&self) -> bool {
        crate::sky::TimeCategory::from_hour(self.time_hours).show_stars()
            && self.alignment().is_some_and(|a| a.moon && a.evening == (self.time_hours >= 12))
    }

    /// The sky is putting on a show: a meteor shower, an eclipse, or the
    /// moon joining the planets.
    pub fn sky_show_happening(&self) -> bool {
        self.meteor_shower_happening() || self.eclipse_happening() || self.moon_alignment_happening()
    }

    /// Work the season out from the day count again, as the clock does at
    /// midnight. Run after a load so a save from before the seasons moved
    /// to the calendar months shows the right one straight away.
    pub fn sync_season(&mut self) {
        self.season = crate::time_system::Season::for_day(self.day_number, self.season_offset);
    }

    /// Daylight predicate. True when the in-game hour is between 6 (sunrise)
    /// and 20 (sunset). Drives critter spawn pools and any other day/night
    /// gameplay gate.
    pub fn is_daytime(&self) -> bool {
        (6..20).contains(&self.time_hours)
    }

    /// Whether the vet's vaccine is still protecting the pet: less sickness
    /// from bad weather and snack binges (not from going hungry).
    pub fn vaccinated(&self) -> bool {
        self.day_number < self.vaccine_until_day
    }

    /// Reset every numeric stat to its default baseline. Personality traits
    /// fall back to `50 + seed-derived offset` so pet identity survives;
    /// nothing else (inventory, plants, favorites, name, scores) is touched.
    /// Surfaced by the debug-context scene.
    pub fn reset_stats_to_defaults(&mut self) {
        self.fullness = 50.0;
        self.energy = 50.0;
        self.comfort = 50.0;
        self.playfulness = 50.0;
        self.focus = 50.0;
        self.fulfillment = 50.0;
        self.cleanliness = 50.0;
        self.intelligence = 50.0;
        self.maturity = 50.0;
        self.affection = 50.0;
        self.fitness = 50.0;
        self.serenity = 50.0;
        let offsets = crate::pet_seed::derive_trait_offsets(self.pet_seed);
        self.courage = 50.0 + offsets[0] as f32;
        self.loyalty = 50.0 + offsets[1] as f32;
        // Offset 2 is mischief, the inverse of manners.
        self.manners = 50.0 - offsets[2] as f32;
        self.curiosity = 50.0 + offsets[3] as f32;
        self.sociability = 50.0 + offsets[4] as f32;
        self.sickness = 0.0;
        self.medicine_pending = false;
        self.last_checkup_day = None;
        self.vaccine_until_day = 0;
        crate::care_memory::reset(self);
        crate::spirit::reset_for_new_pet(self);
        self.starving_secs = 0.0;
        self.wetness = crate::wetness::Wetness::DRY;
        self.recompute_health();
    }

    /// The cat's portrait pose: the one picked at adoption, or for a cat
    /// adopted before portraits were saved, the one its seed gave it then.
    pub fn portrait(&self) -> PoseId {
        self.pet_portrait.unwrap_or_else(|| legacy_portrait(self.pet_seed))
    }

    /// Apply a new pet seed and re-derive every field that depends on it
    /// (gender, star sign, favorites, personality offsets, weather sequence).
    /// The portrait falls back to the seed's; adoption then sets its own.
    /// Stats, inventory, plants, and name are untouched.
    pub fn reseed(&mut self, new_seed: u64) {
        self.pet_seed = new_seed;
        self.pet_portrait = None;
        let favs = crate::pet_seed::derive_favorites(new_seed);
        self.pet_gender = Some(favs.pet_gender);
        self.star_sign = Some(favs.star_sign);
        self.fav_weather = Some(favs.fav_weather);
        self.fav_meal = Some(favs.fav_meal);
        self.least_fav_meal = Some(favs.least_fav_meal);
        self.fav_snack = Some(favs.fav_snack);
        self.least_fav_snack = Some(favs.least_fav_snack);
        self.fav_toy = Some(favs.fav_toy);
        self.least_fav_toy = Some(favs.least_fav_toy);
        self.fav_location = Some(favs.fav_location);
        self.least_fav_location = Some(favs.least_fav_location);
        let offsets = crate::pet_seed::derive_trait_offsets(new_seed);
        self.courage = 50.0 + offsets[0] as f32;
        self.loyalty = 50.0 + offsets[1] as f32;
        // Offset 2 is mischief, the inverse of manners.
        self.manners = 50.0 - offsets[2] as f32;
        self.curiosity = 50.0 + offsets[3] as f32;
        self.sociability = 50.0 + offsets[4] as f32;
        crate::weather_system::init_from_seed(self);
    }

    /// Replace the player's plants with the developer starter set. Surfaced
    /// by the debug-context scene's "Reset Plants" action.
    pub fn reset_plants_to_starter(&mut self) {
        self.plants = starter_plants();
        self.next_plant_id = STARTER_PLANT_COUNT as u32;
        self.last_plant_tick_hour = None;
    }

    pub fn recompute_health(&mut self) {
        // Each stat counts fully once it's good (`HEALTH_FULL_AT`).
        let good = |v: f32| (v / crate::needs::HEALTH_FULL_AT).min(1.0) * 100.0;
        let raw = 0.25 * good(self.fullness)
            + 0.20 * good(self.fitness)
            + 0.20 * good(self.energy)
            + 0.15 * good(self.cleanliness)
            + 0.05 * good(self.comfort)
            + 0.05 * good(self.affection)
            + 0.025 * good(self.fulfillment)
            + 0.025 * good(self.focus)
            + 0.025 * good(self.intelligence)
            + 0.025 * good(self.playfulness);
        // A sick cat isn't a healthy one, however well its stats look.
        let sick = (1.0 - crate::needs::SICK_HEALTH_PER_POINT * self.sickness).max(0.0);
        self.health = (raw * sick).clamp(0.0, 100.0);
    }

    fn stat_mut(&mut self, id: StatId) -> &mut f32 {
        match id {
            StatId::Fullness => &mut self.fullness,
            StatId::Energy => &mut self.energy,
            StatId::Comfort => &mut self.comfort,
            StatId::Playfulness => &mut self.playfulness,
            StatId::Focus => &mut self.focus,
            StatId::Fulfillment => &mut self.fulfillment,
            StatId::Cleanliness => &mut self.cleanliness,
            StatId::Intelligence => &mut self.intelligence,
            StatId::Maturity => &mut self.maturity,
            StatId::Affection => &mut self.affection,
            StatId::Fitness => &mut self.fitness,
            StatId::Serenity => &mut self.serenity,
            StatId::Courage => &mut self.courage,
            StatId::Loyalty => &mut self.loyalty,
            StatId::Manners => &mut self.manners,
            StatId::Curiosity => &mut self.curiosity,
            StatId::Sociability => &mut self.sociability,
        }
    }

    /// Queue an LED change for `at_us`, keeping the queue in time order.
    /// Returns false, queuing nothing, when the queue is full.
    pub fn schedule_led(&mut self, at_us: u64, rgb: (u8, u8, u8)) -> bool {
        let pos = self.led_cues.iter().position(|c| c.at_us > at_us).unwrap_or(self.led_cues.len());
        self.led_cues.insert(pos, LedCue { at_us, rgb }).is_ok()
    }

    /// Apply every queued LED change that is due by `now_us`.
    pub fn apply_due_led_cues(&mut self, now_us: u64) {
        while let Some(cue) = self.led_cues.first().copied() {
            if cue.at_us > now_us {
                break;
            }
            self.led_cues.remove(0);
            self.led.set(cue.rgb.0, cue.rgb.1, cue.rgb.2);
        }
    }

    /// The cat's own stat changes (behaviors it chose). See `needs.rs`.
    pub fn apply_stat_changes(&mut self, changes: &[(StatId, f32)]) {
        self.apply_stat_changes_from(changes, crate::needs::StatSource::Pet);
    }

    /// Stat changes from care the player gave. Slow stats go to the care
    /// memory (see `care_memory`); the rest change now.
    pub fn apply_care(&mut self, kind: crate::care_memory::CareKind, changes: &[(StatId, f32)]) {
        let rest = crate::care_memory::take_care(self, kind, changes);
        self.apply_stat_changes_from(&rest, crate::needs::StatSource::Player);
    }

    /// The cat's own activity of one kind (playing alone), with a spam
    /// guard on what it credits to the slow stats. See
    /// `care_memory::take_own_care`.
    pub fn apply_own(&mut self, kind: crate::care_memory::CareKind, changes: &[(StatId, f32)]) {
        let rest = crate::care_memory::take_own_care(self, kind, changes);
        self.apply_stat_changes_from(&rest, crate::needs::StatSource::Pet);
    }

    /// Current value of a stat.
    pub fn stat(&self, id: StatId) -> f32 {
        match id {
            StatId::Fullness => self.fullness,
            StatId::Energy => self.energy,
            StatId::Comfort => self.comfort,
            StatId::Playfulness => self.playfulness,
            StatId::Focus => self.focus,
            StatId::Fulfillment => self.fulfillment,
            StatId::Cleanliness => self.cleanliness,
            StatId::Intelligence => self.intelligence,
            StatId::Maturity => self.maturity,
            StatId::Affection => self.affection,
            StatId::Fitness => self.fitness,
            StatId::Serenity => self.serenity,
            StatId::Courage => self.courage,
            StatId::Loyalty => self.loyalty,
            StatId::Manners => self.manners,
            StatId::Curiosity => self.curiosity,
            StatId::Sociability => self.sociability,
        }
    }

    /// Apply a batch of stat changes. Gains are damped near 100 and losses
    /// near 0 (metabolism drains linearly instead). The player's gains are
    /// damped less and boosted on neglected stats; the cat's own gains stop
    /// at the self-care ceilings. Sickness weakens gains either way.
    pub fn apply_stat_changes_from(
        &mut self,
        changes: &[(StatId, f32)],
        source: crate::needs::StatSource,
    ) {
        use crate::needs::StatSource;
        // The slow drains and drifts never stop, so they're only logged as
        // detail.
        self.apply_batch(changes, source, matches!(source, StatSource::Pet | StatSource::Player));
    }

    /// What a nap or sleep restores, bit by bit: the cat's own changes,
    /// too many to log each time (`common::log_rested` sums them up).
    pub fn apply_rest_changes(&mut self, changes: &[(StatId, f32)]) {
        self.apply_batch(changes, crate::needs::StatSource::Pet, false);
    }

    /// `tell`: whether what changed gets a line in the log.
    fn apply_batch(&mut self, changes: &[(StatId, f32)], source: crate::needs::StatSource, tell: bool) {
        #[cfg(not(feature = "desktop"))]
        use micromath::F32Ext;
        use crate::needs::*;
        let sickness = self.sickness;
        let loss = condition_loss(self.sickness, self.fullness, self.affection, self.cleanliness);
        // What changed, for one line in the log.
        let mut changed: heapless::Vec<(StatId, f32), { StatId::COUNT }> = heapless::Vec::new();
        let tell = tell && crate::log::on();
        for &(stat, delta) in changes {
            if delta == 0.0 {
                continue;
            }
            // Slow stats only move through the care memory; the cat's own
            // behaviors feed it a little.
            if source == StatSource::Pet && crate::care_memory::is_slow(stat) {
                crate::care_memory::take_own(self, stat, delta);
                continue;
            }
            let cur = *self.stat_mut(stat);
            let mut d = delta;
            let mut cap = 100.0;
            if source == StatSource::Memory {
                // Drift toward the care target: exact, undamped.
            } else if d > 0.0 {
                let room = ((100.0 - cur) / 100.0).max(0.0);
                if source == StatSource::Player {
                    d *= room.powf(PLAYER_GAIN_DAMPING);
                    if cur < CATCHUP_BELOW {
                        d *= 1.0 + CATCHUP_MAX * (CATCHUP_BELOW - cur) / CATCHUP_BELOW;
                    }
                } else {
                    d *= room.powf(PET_GAIN_DAMPING);
                    if source == StatSource::Pet {
                        if let Some(l) = crate::care_memory::level(self, stat) {
                            cap = l + crate::care_memory::SELF_CARE_ABOVE_LEVEL;
                        } else if let Some(c) = ceiling_for(stat, loss) {
                            cap = c;
                        }
                    }
                }
                if stat.affected_by_sickness() {
                    if sickness >= 8.0 {
                        d *= 0.4;
                    } else if sickness >= 5.0 {
                        d *= 0.6;
                    } else if sickness >= 2.0 {
                        d *= 0.8;
                    }
                }
            } else if source == StatSource::Pet || source == StatSource::Player {
                let room = (cur / 100.0).max(0.0);
                d *= room.powf(LOSS_DAMPING);
            }
            let new_val = if d > 0.0 {
                // A ceiling stops gains; it never pulls a stat down.
                (cur + d).min(cap.max(cur)).min(100.0)
            } else {
                (cur + d).max(0.0)
            };
            if new_val == cur {
                continue;
            }
            detail!(Stats, "{} {:.1} {:+.2} -> {:.1}", stat.name(), cur, new_val - cur, new_val);
            if tell && (new_val - cur).abs() >= 0.05 {
                let _ = changed.push((stat, new_val - cur));
            }
            *self.stat_mut(stat) = new_val;
            #[cfg(feature = "desktop")]
            crate::sim_hooks::notify_stat_change(
                stat,
                new_val - cur,
                match source {
                    StatSource::Body => Some("metabolism"),
                    StatSource::Memory => Some("care_memory"),
                    _ => self.current_behavior_name,
                },
                matches!(source, StatSource::Body | StatSource::Memory),
            );
        }
        if !changed.is_empty() {
            let from = match source {
                StatSource::Player => "from the player",
                _ => self.current_behavior_name.unwrap_or("the cat"),
            };
            log_stats(from, &changed);
        }
        self.recompute_health();
    }

    /// Push a behavior id onto the recent-history ring; index 0 = most recent.
    pub fn record_behavior(&mut self, id: BehaviorId) {
        if self.recent_behaviors.is_full() {
            self.recent_behaviors.pop();
        }
        let _ = self.recent_behaviors.insert(0, id);
    }

    pub fn record_meal(&mut self, entry: MealEntry) {
        if self.recent_meals.is_full() {
            self.recent_meals.pop();
        }
        let _ = self.recent_meals.insert(0, entry);
    }

    /// Familiarity with a playdate peer, 0.0 (stranger) to 1.0. Reaches
    /// 1.0 after `FRIEND_FULL_SECS` of total playtime across visits.
    pub fn friendship_level(&self, id: &PetId) -> f32 {
        self.friends
            .iter()
            .find(|f| &f.id == id)
            .map(|f| (f.total_secs / FRIEND_FULL_SECS).clamp(0.0, 1.0))
            .unwrap_or(0.0)
    }

    /// Record `secs` of playtime with a peer, creating the entry if
    /// needed. When the list is full, a newcomer only takes the slot of
    /// the least-played friend if it has already spent longer with us
    /// than that friend has; otherwise the newcomer isn't remembered.
    pub fn update_friend(&mut self, id: PetId, name: &str, secs: f32) {
        let mut new_name: heapless::String<PET_NAME_MAX> = heapless::String::new();
        for c in name.chars() {
            if new_name.push(c).is_err() {
                break;
            }
        }
        if let Some(f) = self.friends.iter_mut().find(|f| f.id == id) {
            f.name = new_name;
            f.total_secs += secs;
            f.visits = f.visits.saturating_add(1);
            return;
        }
        if self.friends.is_full() {
            let weakest = self
                .friends
                .iter()
                .enumerate()
                .min_by(|a, b| {
                    a.1.total_secs
                        .partial_cmp(&b.1.total_secs)
                        .unwrap_or(core::cmp::Ordering::Equal)
                })
                .map(|(i, f)| (i, f.total_secs));
            match weakest {
                Some((i, weakest_secs)) if secs > weakest_secs => {
                    self.friends.swap_remove(i);
                }
                _ => return,
            }
        }
        let _ = self.friends.push(FriendEntry {
            id,
            name: new_name,
            total_secs: secs,
            visits: 1,
        });
    }

    /// The other pet says how long we've played together by its count. Each
    /// device keeps its own, and a visit that ended badly can leave them
    /// apart, so both keep the larger: the two then agree on how well the
    /// pets know each other.
    pub fn agree_friendship(&mut self, id: PetId, name: &str, their_secs: f32) {
        if let Some(f) = self.friends.iter_mut().find(|f| f.id == id) {
            f.total_secs = f.total_secs.max(their_secs);
            return;
        }
        if their_secs > 0.0 {
            self.update_friend(id, name, their_secs);
        }
    }

    /// Seconds we've played with `id` in all, by our count.
    pub fn friendship_secs(&self, id: &PetId) -> f32 {
        self.friends.iter().find(|f| &f.id == id).map_or(0.0, |f| f.total_secs)
    }

    /// Fold a finished visit's playtime into `friends`. Very short
    /// visits (dropped connections, immediate exits) are ignored.
    pub fn record_visit_end(&mut self, visit: &VisitState) {
        self.record_play(visit.peer_id, visit.peer_name.as_str(), visit.play_time);
    }

    /// Fold `secs` spent with another pet (a playdate, or a park cat) into
    /// `friends`. Very short meetings are ignored.
    pub fn record_play(&mut self, id: PetId, name: &str, secs: f32) {
        if secs > FRIEND_MIN_VISIT_SECS {
            self.update_friend(id, name, secs);
        }
    }

    /// Recency index of `id` in the recent-behaviors ring, or None.
    pub fn recent_index(&self, id: BehaviorId) -> Option<usize> {
        self.recent_behaviors.iter().position(|b| *b == id)
    }

    pub fn add_food_stock(&mut self, item: FoodItem, uses: u8) {
        let i = item as usize;
        self.food_stock[i] = self.food_stock[i].saturating_add(uses);
    }

    pub fn add_pot(&mut self, pot: PotSize) {
        let i = pot as usize;
        self.pots[i] = self.pots[i].saturating_add(1);
    }

    pub fn add_seeds(&mut self, seed: SeedKind, n: u8) {
        let i = seed as usize;
        self.seeds[i] = self.seeds[i].saturating_add(n);
    }

    pub fn owns_tool(&self, tool: ToolKind) -> bool {
        self.tools[tool as usize]
    }

    pub fn set_tool(&mut self, tool: ToolKind, owned: bool) {
        self.tools[tool as usize] = owned;
    }

    pub fn find_toy(&self, variant: ToyVariant) -> Option<usize> {
        self.toys.iter().position(|t| t.variant == variant)
    }

    /// True when `variant` uses an owned toy whose durability has run out.
    /// `Hand` and toys not in the inventory are never broken.
    pub fn toy_is_broken(&self, variant: crate::behavior::PlayVariant) -> bool {
        variant
            .to_toy_variant()
            .and_then(|tv| self.find_toy(tv))
            .map_or(false, |idx| self.toys[idx].durability == 0)
    }

    pub fn add_toy(&mut self, variant: ToyVariant) -> bool {
        if self.find_toy(variant).is_some() {
            return false;
        }
        self.toys
            .push(ToyEntry {
                variant,
                durability: variant.max_durability(),
            })
            .is_ok()
    }

    pub fn find_accessory(&self, id: AccessoryId) -> Option<&AccessoryEntry> {
        self.accessories.iter().find(|a| a.id == id)
    }

    /// True when `id` is owned but too damaged to wear.
    pub fn accessory_is_damaged(&self, id: AccessoryId) -> bool {
        self.find_accessory(id).is_some_and(|a| a.condition == 0)
    }

    /// Add a new accessory in full condition. False if it's already owned.
    pub fn add_accessory(&mut self, id: AccessoryId) -> bool {
        if self.find_accessory(id).is_some() {
            return false;
        }
        self.accessories
            .push(AccessoryEntry { id, condition: ACCESSORY_MAX_CONDITION })
            .is_ok()
    }

    /// Restore an owned accessory to full condition. False if not owned.
    pub fn repair_accessory(&mut self, id: AccessoryId) -> bool {
        match self.accessories.iter_mut().find(|a| a.id == id) {
            Some(a) => {
                a.condition = ACCESSORY_MAX_CONDITION;
                true
            }
            None => false,
        }
    }

    /// Put `id` on the cat, or take it off with `None`. False (and nothing
    /// changes) if it isn't owned or is too damaged to wear.
    pub fn wear_accessory(&mut self, id: Option<AccessoryId>) -> bool {
        if let Some(id) = id {
            if !self.find_accessory(id).is_some_and(|a| a.condition > 0) {
                return false;
            }
        }
        self.accessory_worn = id;
        true
    }

    /// Call when the cat finishes a full nap or sleep: roll for wear on what
    /// it's wearing. The odds depend on the room it rested in (outside wears
    /// things out faster than the bedroom), on the accessory's sturdiness,
    /// and on how many full rests it has had already that game day, each
    /// counting less than the last (see [`accessory_wear_chance`]). An
    /// accessory worn down to nothing comes off.
    pub fn wear_accessory_after_rest(&mut self) {
        if self.accessory_wear_day != Some(self.day_number) {
            self.accessory_wear_day = Some(self.day_number);
            self.accessory_rests_today = 0;
        }
        let rest = self.accessory_rests_today;
        self.accessory_rests_today = rest.saturating_add(1);
        let Some(worn) = self.accessory_worn else {
            return;
        };
        let chance = accessory_wear_chance(worn, self.last_main_scene, rest);
        if !crate::rand::rand_bool(&mut self.rng, chance) {
            return;
        }
        let Some(a) = self.accessories.iter_mut().find(|a| a.id == worn) else {
            self.accessory_worn = None;
            return;
        };
        a.condition = a.condition.saturating_sub(1);
        log!(Cat, "{:?} got a little more worn: condition {}", worn, a.condition);
        if a.condition == 0 {
            log!(Cat, "{:?} is worn out, and comes off", worn);
            self.accessory_worn = None;
        }
    }

    pub fn refresh_toy(&mut self, variant: ToyVariant) -> bool {
        if let Some(idx) = self.find_toy(variant) {
            self.toys[idx].durability = variant.max_durability();
            true
        } else {
            false
        }
    }
}
