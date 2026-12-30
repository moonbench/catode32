//! What the brain ([`super::brain`]) can tell apart: some forty broad
//! kinds of thing, one neuron each. Bins on purpose: the particulars (which
//! toy, which room, which food) are already learned in [`super::habits`];
//! here the cat only has impressions.
//!
//! The numbers are saved: never reorder or reuse one, only add at the end
//! (up to 63, what a saved link can hold).

use crate::assets::accessories::AccessoryId;
use crate::behavior::BehaviorId;
use crate::care_memory::CareKind;
use crate::context::{FoodItem, GameContext, ToyVariant};
use crate::scene::SceneId;
use crate::time_system::{Season, Weather};
use crate::ui::bubble::BubbleIcon;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sense {
    // What it's wearing.
    Bare = 0,
    Pretty,
    Cozy,
    Fancy,
    // Where it is.
    Outside,
    Comfy,
    Utility,
    Vacation,
    // When.
    Morning,
    Day,
    Evening,
    Night,
    Clear,
    Stormy,
    Snowy,
    Winter,
    Spring,
    Summer,
    Fall,
    // What the player does for it.
    Love,
    Play,
    Fed,
    Kibble,
    Fish,
    Meat,
    Snack,
    GroundToy,
    AirToy,
    PuzzleGame,
    ActionGame,
    BoardGame,
    // What it does itself.
    Resting,
    Playing,
    SelfCare,
    Needs,
    Higher,
    /// The other pet, on a playdate.
    Company,
    // What stands out to it.
    /// The player is about, petting or not.
    You,
    /// Startled or alarmed.
    Fright,
    /// Something it hasn't come across before.
    New,
    /// It just had the toy or food it likes best.
    Favourite,
    Hungry,
    /// Up on a perch or the furniture.
    High,
    // How well the home is looked after.
    /// Healthy plants about.
    Blooming,
    /// Mostly wilted or dead ones.
    Wilting,
    CleanLitter,
    SmellyLitter,
}

pub const SENSES: usize = 47;

const ALL: [Sense; SENSES] = [
    Sense::Bare,
    Sense::Pretty,
    Sense::Cozy,
    Sense::Fancy,
    Sense::Outside,
    Sense::Comfy,
    Sense::Utility,
    Sense::Vacation,
    Sense::Morning,
    Sense::Day,
    Sense::Evening,
    Sense::Night,
    Sense::Clear,
    Sense::Stormy,
    Sense::Snowy,
    Sense::Winter,
    Sense::Spring,
    Sense::Summer,
    Sense::Fall,
    Sense::Love,
    Sense::Play,
    Sense::Fed,
    Sense::Kibble,
    Sense::Fish,
    Sense::Meat,
    Sense::Snack,
    Sense::GroundToy,
    Sense::AirToy,
    Sense::PuzzleGame,
    Sense::ActionGame,
    Sense::BoardGame,
    Sense::Resting,
    Sense::Playing,
    Sense::SelfCare,
    Sense::Needs,
    Sense::Higher,
    Sense::Company,
    Sense::You,
    Sense::Fright,
    Sense::New,
    Sense::Favourite,
    Sense::Hungry,
    Sense::High,
    Sense::Blooming,
    Sense::Wilting,
    Sense::CleanLitter,
    Sense::SmellyLitter,
];

const _: () = {
    let mut i = 0;
    while i < SENSES {
        assert!(ALL[i] as usize == i, "ALL must follow the saved numbers");
        i += 1;
    }
};

impl Sense {
    pub fn from_id(id: u8) -> Option<Self> {
        ALL.get(id as usize).copied()
    }

    /// For the debug page.
    pub fn label(self) -> &'static str {
        match self {
            Sense::Bare => "bare",
            Sense::Pretty => "pretty",
            Sense::Cozy => "cozy",
            Sense::Fancy => "fancy",
            Sense::Outside => "outside",
            Sense::Comfy => "comfy room",
            Sense::Utility => "utility room",
            Sense::Vacation => "vacation",
            Sense::Morning => "morning",
            Sense::Day => "day",
            Sense::Evening => "evening",
            Sense::Night => "night",
            Sense::Clear => "clear",
            Sense::Stormy => "stormy",
            Sense::Snowy => "snowy",
            Sense::Winter => "winter",
            Sense::Spring => "spring",
            Sense::Summer => "summer",
            Sense::Fall => "fall",
            Sense::Love => "love",
            Sense::Play => "play (you)",
            Sense::Fed => "fed",
            Sense::Kibble => "kibble",
            Sense::Fish => "fish",
            Sense::Meat => "meat",
            Sense::Snack => "snack",
            Sense::GroundToy => "ground toy",
            Sense::AirToy => "air toy",
            Sense::PuzzleGame => "puzzle game",
            Sense::ActionGame => "action game",
            Sense::BoardGame => "board game",
            Sense::Resting => "resting",
            Sense::Playing => "playing",
            Sense::SelfCare => "self-care",
            Sense::Needs => "needs",
            Sense::Higher => "exploring",
            Sense::Company => "company",
            Sense::You => "you",
            Sense::Fright => "fright",
            Sense::New => "new",
            Sense::Favourite => "favourite",
            Sense::Hungry => "hungry",
            Sense::High => "up high",
            Sense::Blooming => "blooming",
            Sense::Wilting => "wilting",
            Sense::CleanLitter => "clean litter",
            Sense::SmellyLitter => "smelly litter",
        }
    }

    /// A small picture of it, for the crystal ball. `None` for wearing
    /// nothing, which has none to show.
    pub fn icon(self) -> Option<BubbleIcon> {
        Some(match self {
            Sense::Bare => return None,
            Sense::Pretty => BubbleIcon::Bow,
            Sense::Cozy => BubbleIcon::Scarf,
            Sense::Fancy => BubbleIcon::Bowtie,
            Sense::Outside => BubbleIcon::Tree,
            Sense::High => BubbleIcon::Perch,
            Sense::Comfy => BubbleIcon::Home,
            Sense::Utility => BubbleIcon::Pot,
            Sense::Vacation => BubbleIcon::Palm,
            Sense::Morning | Sense::Evening => BubbleIcon::LowSun,
            Sense::Night => BubbleIcon::Crescent,
            Sense::Day | Sense::Clear | Sense::Summer => BubbleIcon::Hot,
            Sense::Stormy => BubbleIcon::Wet,
            Sense::Snowy | Sense::Winter => BubbleIcon::Cold,
            Sense::Spring | Sense::Blooming => BubbleIcon::Flower,
            Sense::Fall | Sense::Wilting => BubbleIcon::Leaf,
            Sense::SmellyLitter => BubbleIcon::Discomfort,
            Sense::Love => BubbleIcon::Heart,
            Sense::You => BubbleIcon::Person,
            Sense::Play => BubbleIcon::Paw,
            Sense::Fed | Sense::Kibble | Sense::Needs | Sense::Hungry => BubbleIcon::Bowl,
            // The hunger icon is a fish.
            Sense::Fish => BubbleIcon::Hunger,
            Sense::Meat => BubbleIcon::Drumstick,
            Sense::Snack => BubbleIcon::Treat,
            Sense::GroundToy | Sense::Playing => BubbleIcon::Yarn,
            Sense::AirToy => BubbleIcon::Feather,
            Sense::PuzzleGame => BubbleIcon::Bored,
            Sense::ActionGame => BubbleIcon::Bolt,
            Sense::BoardGame => BubbleIcon::Die,
            Sense::Resting => BubbleIcon::Zzz,
            Sense::SelfCare | Sense::Favourite | Sense::CleanLitter => BubbleIcon::Star,
            Sense::Higher => BubbleIcon::Question,
            Sense::Company => BubbleIcon::Lonely,
            Sense::Fright => BubbleIcon::Exclaim,
            Sense::New => BubbleIcon::Idea,
        })
    }

    /// How much it stands out: the backdrop (hour, weather, season) less
    /// than things that happen. The player less still: they're there for
    /// nearly everything that matters, so at full brightness every cell would
    /// spend a link on them, and echoes would join everything through it.
    pub fn gain(self) -> f32 {
        match self as u8 {
            8..=18 => 0.6,
            0..=7 => 0.9,
            37 => 0.5,
            43 | 45 => 0.6,
            _ => 1.0,
        }
    }

    /// How common to take it for until the cat has been up a while (the
    /// running averages aren't saved).
    pub fn usual(self) -> f32 {
        match self as u8 {
            15..=18 => 0.8,
            0..=14 => 0.25,
            37 => 0.1,
            43 => 0.25,
            _ => 0.0,
        }
    }
}

pub fn clothing(worn: Option<AccessoryId>) -> Sense {
    let Some(a) = worn else { return Sense::Bare };
    match a {
        AccessoryId::Hairbow
        | AccessoryId::FancyHairbow
        | AccessoryId::Clover
        | AccessoryId::Flower
        | AccessoryId::Headband => Sense::Pretty,
        AccessoryId::Collar
        | AccessoryId::CollarTag
        | AccessoryId::CollarBell
        | AccessoryId::Bandana
        | AccessoryId::Scarf
        | AccessoryId::Cape
        | AccessoryId::Visor => Sense::Cozy,
        AccessoryId::Bowtie | AccessoryId::FancyBowtie | AccessoryId::Tie => Sense::Fancy,
    }
}

/// How keenly it has to feel alarm, or interest, to notice it.
const FRIGHT_ABOVE: f32 = 0.2;
const NEW_ABOVE: f32 = 0.3;
/// Fullness below which it feels its tummy.
const HUNGRY_BELOW: f32 = 40.0;

/// What stands out to it right now, as things are.
pub fn standing_out(ctx: &GameContext) -> [Option<Sense>; 7] {
    let a = &ctx.spirit.affect;
    [
        super::visits::player_here(ctx).then_some(Sense::You),
        (a.alarm >= FRIGHT_ABOVE).then_some(Sense::Fright),
        (a.interest >= NEW_ABOVE).then_some(Sense::New),
        (ctx.fullness < HUNGRY_BELOW).then_some(Sense::Hungry),
        ctx.perch.is_some().then_some(Sense::High),
        plants(ctx),
        litter(ctx),
    ]
}

/// How the plants in the room are doing: a couple of healthy ones to notice,
/// or as many wilted or dead as not. Bare for the winter is neither.
fn plants(ctx: &GameContext) -> Option<Sense> {
    let room = ctx.last_main_scene;
    let healthy = crate::plant_system::count_healthy_plants(ctx, room);
    let ailing = ctx.plants.iter().filter(|p| p.scene == room && (p.stage.is_wilted() || p.stage.is_dead())).count();
    if ailing > 0 && ailing >= healthy {
        Some(Sense::Wilting)
    } else {
        (healthy >= 2).then_some(Sense::Blooming)
    }
}

/// The litterbox, where the cat can tell: in the bathroom, or anywhere at
/// home once it's full (as in `needs`).
fn litter(ctx: &GameContext) -> Option<Sense> {
    let here = ctx.last_main_scene == SceneId::Bathroom;
    if ctx.visit.is_some() {
        return (here && crate::visit_world::shown_litterbox_smelly(ctx)).then_some(Sense::SmellyLitter);
    }
    if (here && ctx.litterbox.smelly()) || (ctx.litterbox.full() && !ctx.on_vacation) {
        Some(Sense::SmellyLitter)
    } else {
        (here && ctx.litterbox.uses == 0).then_some(Sense::CleanLitter)
    }
}

/// The kind of place, for the rooms and the vacation spots.
pub fn place(scene: SceneId) -> Option<Sense> {
    Some(match scene {
        SceneId::Outside | SceneId::Treehouse => Sense::Outside,
        SceneId::Inside | SceneId::Bedroom | SceneId::Study => Sense::Comfy,
        SceneId::Kitchen | SceneId::Garage | SceneId::Bathroom => Sense::Utility,
        SceneId::VacationPark
        | SceneId::VacationForest
        | SceneId::VacationAquarium
        | SceneId::VacationBeach => Sense::Vacation,
        _ => return None,
    })
}

/// The kind of minigame; `None` for anything that isn't one.
pub fn game(scene: SceneId) -> Option<Sense> {
    Some(match scene {
        SceneId::Memory
        | SceneId::Maze
        | SceneId::Hanjie
        | SceneId::LightsOut
        | SceneId::Pipes
        | SceneId::Meowltiply
        | SceneId::Sudokat
        | SceneId::SunnySpot
        | SceneId::Yarnball
        | SceneId::SleepingDogs
        | SceneId::LaserBounce
        | SceneId::BoxedIn => Sense::PuzzleGame,
        SceneId::Zoomies
        | SceneId::Breakout
        | SceneId::Snake
        | SceneId::Platformer
        | SceneId::Herding
        | SceneId::LuckyLanding
        | SceneId::BalancingAct
        | SceneId::MiniGolf
        | SceneId::PestControl
        | SceneId::PawPong
        | SceneId::Meowteor
        | SceneId::CatTree
        | SceneId::TreatToss => Sense::ActionGame,
        SceneId::TicTacToe
        | SceneId::Reversi
        | SceneId::Purrimeter
        | SceneId::Life
        | SceneId::Scratch
        | SceneId::HideSeek => Sense::BoardGame,
        _ => return None,
    })
}

pub fn time_of_day(hour: u8) -> Sense {
    match hour {
        5..=10 => Sense::Morning,
        11..=16 => Sense::Day,
        17..=21 => Sense::Evening,
        _ => Sense::Night,
    }
}

pub fn weather(w: Weather) -> Sense {
    match w {
        Weather::Clear => Sense::Clear,
        Weather::Cloudy | Weather::Overcast | Weather::Windy | Weather::Rain | Weather::Storm => Sense::Stormy,
        Weather::Snow => Sense::Snowy,
    }
}

pub fn season(s: Season) -> Sense {
    match s {
        Season::Winter => Sense::Winter,
        Season::Spring => Sense::Spring,
        Season::Summer => Sense::Summer,
        Season::Fall => Sense::Fall,
    }
}

/// What a kind of care feels like. The vet, a trip and the store aren't any
/// of them, though they still matter to it.
pub fn care(kind: CareKind) -> Option<Sense> {
    match kind {
        CareKind::Affection | CareKind::Groom | CareKind::Attention => Some(Sense::Love),
        CareKind::Play | CareKind::Train | CareKind::Minigame => Some(Sense::Play),
        CareKind::Feed => Some(Sense::Fed),
        CareKind::Store | CareKind::Vacation | CareKind::Vet | CareKind::OwnPlay => None,
    }
}

pub fn food(f: FoodItem) -> Sense {
    match f {
        FoodItem::Kibble => Sense::Kibble,
        FoodItem::Cod
        | FoodItem::Haddock
        | FoodItem::Trout
        | FoodItem::Shrimp
        | FoodItem::Herring
        | FoodItem::Tuna
        | FoodItem::Salmon
        | FoodItem::Mackerel => Sense::Fish,
        FoodItem::Turkey | FoodItem::Chicken | FoodItem::Liver | FoodItem::Beef | FoodItem::Lamb => Sense::Meat,
        FoodItem::Carrots
        | FoodItem::Pumpkin
        | FoodItem::Treats
        | FoodItem::FishBite
        | FoodItem::Eggs
        | FoodItem::Nugget
        | FoodItem::Milk
        | FoodItem::ChewStick
        | FoodItem::Puree => Sense::Snack,
    }
}

/// Toys chased along the ground (the player's hand too, see
/// `habits::end`), or up in the air.
pub fn toy(t: ToyVariant) -> Sense {
    match t {
        ToyVariant::Mouse | ToyVariant::Ball | ToyVariant::FeatherBall => Sense::GroundToy,
        ToyVariant::String_ | ToyVariant::Feather | ToyVariant::Bubbles | ToyVariant::Laser => Sense::AirToy,
    }
}

pub fn behavior(id: BehaviorId) -> Option<Sense> {
    match id {
        BehaviorId::Napping
        | BehaviorId::Lounging
        | BehaviorId::Kneading
        | BehaviorId::Stretching
        | BehaviorId::Yawning => Some(Sense::Resting),
        BehaviorId::Playing
        | BehaviorId::Hunting
        | BehaviorId::Zoomies
        | BehaviorId::Mischief
        | BehaviorId::Pawing
        | BehaviorId::CritterPlay
        | BehaviorId::LeafDive
        | BehaviorId::GiftBringing
        | BehaviorId::Training => Some(Sense::Playing),
        BehaviorId::SelfGrooming
        | BehaviorId::Sulking
        | BehaviorId::Hiding
        | BehaviorId::Pacing
        | BehaviorId::StormingOff
        | BehaviorId::Crying => Some(Sense::SelfCare),
        BehaviorId::Eating
        | BehaviorId::Sleeping
        | BehaviorId::Drinking
        | BehaviorId::Litterbox
        | BehaviorId::Vocalizing => Some(Sense::Needs),
        BehaviorId::Investigating
        | BehaviorId::Observing
        | BehaviorId::Sniffing
        | BehaviorId::Puzzled
        | BehaviorId::Meandering
        | BehaviorId::Chattering
        | BehaviorId::Hearing
        | BehaviorId::LookingUp => Some(Sense::Higher),
        // On the way somewhere, or something done to it.
        BehaviorId::Idle
        | BehaviorId::GoTo
        | BehaviorId::Climbing
        | BehaviorId::Startled
        | BehaviorId::Greeting
        | BehaviorId::Affection
        | BehaviorId::Attention
        | BehaviorId::BeingGroomed
        | BehaviorId::Together
        | BehaviorId::Bewitched => None,
    }
}
