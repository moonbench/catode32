use core::fmt::Write as _;

use embedded_graphics::prelude::{Point, Size};
use heapless::String;
use crate::t;

use crate::{
    assets::accessories::AccessoryId,
    assets::store as art,
    context::{FoodItem, GameContext, PotSize, SeedKind, ToolKind, ToyVariant},
    input::{Button, Buttons},
    render::Renderer,
    scene::{Scene, SceneId},
    ui::menu::{Menu, MenuItem, MenuResult},
    ui::popup::Popup,
};

#[derive(Clone, Copy, Debug)]
pub enum StoreAction {
    BuyFood(FoodItem, u8),
    BuyToy(ToyVariant, u8),
    BuyPot(PotSize, u8),
    BuySeeds(SeedKind, u8),
    BuyTool(ToolKind, u8),
    BuyFertilizer(u8),
    BuyTrip(SceneId, u8),
    /// Buy an accessory, or repair it if it's too damaged to wear (resolved
    /// when picked, see `resolve_action`). Prices come from
    /// `AccessoryId::price`.
    BuyAccessory(AccessoryId),
    RepairAccessory(AccessoryId),
    /// What this does depends on the station's state; it's resolved when
    /// picked (see `resolve_action`).
    BuyStation(StationDeal),
    /// The treehouse telescope, once.
    BuyTelescope,
    /// The crystal ball for the bedroom dresser, once.
    BuyCrystalBall,
    Leave,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StationDeal {
    Buy,
    Repair,
}

const FOOD_USES: u8 = 5;
const SEEDS_PER_PACK: u8 = 3;
const FERTILIZER_COST: u8 = 25;
pub const STATION_COST: u8 = 80;
pub const STATION_REPAIR_COST: u8 = 40;
pub const TELESCOPE_COST: u8 = 90;
pub const CRYSTAL_BALL_COST: u8 = 100;

const MENU_WIDTH: i32 = 60;
const ART_PANEL_X: i32 = 64;

const COIN_X: i32 = 84;
const COIN_Y: i32 = 29;

const FOOD: &[MenuItem<StoreAction>] = &[
    food_item(t!("Kibble"),  FoodItem::Kibble,  5),
    food_item(t!("Cod"),     FoodItem::Cod,     6),
    food_item(t!("Haddock"), FoodItem::Haddock, 7),
    food_item(t!("Trout"),   FoodItem::Trout,   8),
    food_item(t!("Shrimp"),  FoodItem::Shrimp,  9),
    food_item(t!("Herring"), FoodItem::Herring, 10),
    food_item(t!("Turkey"),  FoodItem::Turkey,  10),
    food_item(t!("Tuna"),    FoodItem::Tuna,    12),
    food_item(t!("Salmon"),  FoodItem::Salmon,  12),
    food_item(t!("Chicken"), FoodItem::Chicken, 13),
    food_item(t!("Liver"),   FoodItem::Liver,   14),
    food_item(t!("Beef"),    FoodItem::Beef,    14),
    food_item(t!("Lamb"),    FoodItem::Lamb,    15),
];

const SNACKS: &[MenuItem<StoreAction>] = &[
    food_item(t!("Carrots"), FoodItem::Carrots,  2),
    food_item(t!("Pumpkin"), FoodItem::Pumpkin,  2),
    food_item(t!("Treats"),  FoodItem::Treats,   3),
    food_item(t!("Bytes"),   FoodItem::FishBite, 4),
    food_item(t!("Eggs"),    FoodItem::Eggs,     5),
    food_item(t!("Nuggets"), FoodItem::Nugget,   5),
    food_item(t!("Milk"),    FoodItem::Milk,     6),
    food_item(t!("Sticks"),  FoodItem::ChewStick, 6),
    food_item(t!("Puree"),   FoodItem::Puree,    8),
];

const TOYS: &[MenuItem<StoreAction>] = &[
    toy_item(t!("String"),  ToyVariant::String_, 20),
    toy_item(t!("Feather"), ToyVariant::Feather, 35),
    toy_item(t!("Mouse"),   ToyVariant::Mouse,   40),
    toy_item(t!("Yarn"),    ToyVariant::Ball,    50),
    toy_item(t!("Bubbles"), ToyVariant::Bubbles, 45),
    toy_item(t!("Laser"),   ToyVariant::Laser,   75),
    toy_item(t!("Ball"),    ToyVariant::FeatherBall, 45),
];

const NECKWEAR: &[MenuItem<StoreAction>] = &[
    accessory_item(t!("Bowtie"),  AccessoryId::Bowtie),
    accessory_item(t!("Fancy"),   AccessoryId::FancyBowtie),
    accessory_item(t!("Tie"),     AccessoryId::Tie),
    accessory_item(t!("Bandana"), AccessoryId::Bandana),
    accessory_item(t!("Scarf"),   AccessoryId::Scarf),
    accessory_item(t!("Cape"),    AccessoryId::Cape),
];

const HEADWEAR: &[MenuItem<StoreAction>] = &[
    accessory_item(t!("Hairbow"),  AccessoryId::Hairbow),
    accessory_item(t!("Fancy"),    AccessoryId::FancyHairbow),
    accessory_item(t!("Clover"),   AccessoryId::Clover),
    accessory_item(t!("Flower"),   AccessoryId::Flower),
    accessory_item(t!("Headband"), AccessoryId::Headband),
    accessory_item(t!("Visor"),    AccessoryId::Visor),
];

const COLLARS: &[MenuItem<StoreAction>] = &[
    accessory_item(t!("Plain"), AccessoryId::Collar),
    accessory_item(t!("Tag"),   AccessoryId::CollarTag),
    accessory_item(t!("Bell"),  AccessoryId::CollarBell),
];

const WARDROBE: &[MenuItem<StoreAction>] = &[
    MenuItem { label: t!("Neck"),    icon: None, submenu: Some(NECKWEAR), action: None, confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Head"),    icon: None, submenu: Some(HEADWEAR), action: None, confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Collars"), icon: None, submenu: Some(COLLARS),  action: None, confirm: None, confirm_on_vacation: None },
];

const POTS: &[MenuItem<StoreAction>] = &[
    pot_item(t!("Small"),   PotSize::Small,   15),
    pot_item(t!("Medium"),  PotSize::Medium,  25),
    pot_item(t!("Large"),   PotSize::Large,   40),
    pot_item(t!("Planter"), PotSize::Planter, 55),
];

const SEEDS: &[MenuItem<StoreAction>] = &[
    seed_item(t!("Grass"),   SeedKind::CatGrass,  4),
    seed_item(t!("Freesia"), SeedKind::Freesia,   10),
    seed_item(t!("Sun"),     SeedKind::Sunflower, 12),
    seed_item(t!("Rose"),    SeedKind::Rose,      15),
    seed_item(t!("Fern"),    SeedKind::Fern,      12),
];

const TOOLS: &[MenuItem<StoreAction>] = &[
    tool_item(t!("Spade"),  ToolKind::Spade,       40),
    tool_item(t!("W. Can"), ToolKind::WateringCan, 50),
];

const WEATHER: &[MenuItem<StoreAction>] = &[
    MenuItem {
        label: t!("Station"),
        icon: None,
        submenu: None,
        action: Some(StoreAction::BuyStation(StationDeal::Buy)),
        confirm: None,
        confirm_on_vacation: None,
    },
];

const GARDEN: &[MenuItem<StoreAction>] = &[
    MenuItem { label: t!("Pots"),       icon: None, submenu: Some(POTS),  action: None, confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Seeds"),      icon: None, submenu: Some(SEEDS), action: None, confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Tools"),      icon: None, submenu: Some(TOOLS), action: None, confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Weather"),    icon: None, submenu: Some(WEATHER), action: None, confirm: None, confirm_on_vacation: None },
    MenuItem {
        label: t!("Fertilizer"),
        icon: None,
        submenu: None,
        action: Some(StoreAction::BuyFertilizer(FERTILIZER_COST)),
        confirm: None,
        confirm_on_vacation: None,
    },
];

const HOME: &[MenuItem<StoreAction>] = &[
    MenuItem { label: t!("Telescope"), icon: None, submenu: None, action: Some(StoreAction::BuyTelescope), confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Crystal"), icon: None, submenu: None, action: Some(StoreAction::BuyCrystalBall), confirm: None, confirm_on_vacation: None },
];

const TRIPS: &[MenuItem<StoreAction>] = &[
    MenuItem {
        label: t!("Park"),
        icon: None,
        submenu: None,
        action: Some(StoreAction::BuyTrip(SceneId::VacationPark, 15)),
        confirm: None,
        confirm_on_vacation: None,
    },
    MenuItem {
        label: t!("Forest"),
        icon: None,
        submenu: None,
        action: Some(StoreAction::BuyTrip(SceneId::VacationForest, 25)),
        confirm: None,
        confirm_on_vacation: None,
    },
    MenuItem {
        label: t!("Aqua."),
        icon: None,
        submenu: None,
        action: Some(StoreAction::BuyTrip(SceneId::VacationAquarium, 50)),
        confirm: None,
        confirm_on_vacation: None,
    },
    MenuItem {
        label: t!("Beach"),
        icon: None,
        submenu: None,
        action: Some(StoreAction::BuyTrip(SceneId::VacationBeach, 100)),
        confirm: None,
        confirm_on_vacation: None,
    },
];

const ROOT: &[MenuItem<StoreAction>] = &[
    MenuItem { label: t!("Food"),    icon: None, submenu: Some(FOOD),    action: None, confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Snacks"),  icon: None, submenu: Some(SNACKS),  action: None, confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Toys"),    icon: None, submenu: Some(TOYS),    action: None, confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Wardrobe"), icon: None, submenu: Some(WARDROBE), action: None, confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Garden"),  icon: None, submenu: Some(GARDEN),  action: None, confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Home"),    icon: None, submenu: Some(HOME),    action: None, confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Trips"),   icon: None, submenu: Some(TRIPS),   action: None, confirm: None, confirm_on_vacation: None },
    MenuItem {
        label: t!("Exit"),
        icon: None,
        submenu: None,
        action: Some(StoreAction::Leave),
        confirm: None,
        confirm_on_vacation: None,
    },
];

/// A store section that a link elsewhere in the game can open directly, via
/// `GameContext::store_section`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StoreSection {
    Food,
    Toys,
    Wardrobe,
    Garden,
    Trips,
    /// Garden > Weather.
    Weather,
}

impl StoreSection {
    fn items(self) -> &'static [MenuItem<StoreAction>] {
        match self {
            StoreSection::Food => FOOD,
            StoreSection::Toys => TOYS,
            StoreSection::Wardrobe => WARDROBE,
            StoreSection::Garden => GARDEN,
            StoreSection::Trips => TRIPS,
            StoreSection::Weather => WEATHER,
        }
    }

    /// The list holding the row that opens this section.
    fn parent(self) -> &'static [MenuItem<StoreAction>] {
        match self {
            StoreSection::Weather => GARDEN,
            _ => ROOT,
        }
    }

    /// Rows to open, starting from the top menu: the ROOT row, then for a
    /// nested section the row inside that.
    fn path(self) -> Option<(usize, Option<usize>)> {
        let parent = self.parent();
        let here = row_opening(parent, self.items())?;
        if core::ptr::eq(parent, ROOT) {
            Some((here, None))
        } else {
            Some((row_opening(ROOT, parent)?, Some(here)))
        }
    }
}

/// Index of the row in `list` whose submenu is `items`.
fn row_opening(list: &[MenuItem<StoreAction>], items: &'static [MenuItem<StoreAction>]) -> Option<usize> {
    list.iter()
        .position(|row| row.submenu.is_some_and(|s| core::ptr::eq(s, items)))
}

fn pot_full_label(p: PotSize) -> &'static str {
    match p {
        PotSize::Small => t!("Small pot"),
        PotSize::Medium => t!("Medium pot"),
        PotSize::Large => t!("Large pot"),
        PotSize::Planter => t!("Planter box"),
    }
}

fn seed_full_label(s: SeedKind) -> &'static str {
    match s {
        SeedKind::CatGrass => t!("Cat Grass"),
        SeedKind::Freesia => t!("Freesia"),
        SeedKind::Sunflower => t!("Sunflower"),
        SeedKind::Rose => t!("Rose"),
        SeedKind::Fern => t!("Fern"),
    }
}

fn tool_label(t: ToolKind) -> &'static str {
    match t {
        ToolKind::Spade => t!("Spade"),
        ToolKind::WateringCan => t!("Watering Can"),
    }
}

// Per-item confirm strings are built at action time by `confirm_text` so they
// can pull from translation keys like "{item}({uses}): {cost}c".
const fn food_item(label: &'static str, item: FoodItem, cost: u8) -> MenuItem<StoreAction> {
    MenuItem {
        label,
        icon: None,
        submenu: None,
        action: Some(StoreAction::BuyFood(item, cost)),
        confirm: None,
        confirm_on_vacation: None,
    }
}

const fn toy_item(label: &'static str, variant: ToyVariant, cost: u8) -> MenuItem<StoreAction> {
    MenuItem {
        label,
        icon: None,
        submenu: None,
        action: Some(StoreAction::BuyToy(variant, cost)),
        confirm: None,
        confirm_on_vacation: None,
    }
}

const fn accessory_item(label: &'static str, id: AccessoryId) -> MenuItem<StoreAction> {
    MenuItem {
        label,
        icon: None,
        submenu: None,
        action: Some(StoreAction::BuyAccessory(id)),
        confirm: None,
        confirm_on_vacation: None,
    }
}

const fn pot_item(label: &'static str, pot: PotSize, cost: u8) -> MenuItem<StoreAction> {
    MenuItem {
        label,
        icon: None,
        submenu: None,
        action: Some(StoreAction::BuyPot(pot, cost)),
        confirm: None,
        confirm_on_vacation: None,
    }
}

const fn seed_item(label: &'static str, seed: SeedKind, cost: u8) -> MenuItem<StoreAction> {
    MenuItem {
        label,
        icon: None,
        submenu: None,
        action: Some(StoreAction::BuySeeds(seed, cost)),
        confirm: None,
        confirm_on_vacation: None,
    }
}

const fn tool_item(label: &'static str, tool: ToolKind, cost: u8) -> MenuItem<StoreAction> {
    MenuItem {
        label,
        icon: None,
        submenu: None,
        action: Some(StoreAction::BuyTool(tool, cost)),
        confirm: None,
        confirm_on_vacation: None,
    }
}

pub struct StoreScene {
    menu: Menu<StoreAction>,
    popup: Popup,
    popup_active: bool,
    pending_scene: Option<SceneId>,
    confirm: crate::ui::confirm::Confirm,
    pending_action: Option<StoreAction>,
}

impl StoreScene {
    pub fn new() -> Self {
        Self {
            menu: Menu::with_width(ROOT, MENU_WIDTH, MENU_WIDTH),
            popup: Popup::new(14, 20, 100, 24),
            popup_active: false,
            pending_scene: None,
            confirm: crate::ui::confirm::Confirm::new(),
            pending_action: None,
        }
    }

    /// Open the section a link asked for, if any. Starts from the top menu
    /// so Back returns there with that section highlighted.
    fn open_pending_section(&mut self, ctx: &mut GameContext) {
        let Some(section) = ctx.store_section.take() else { return };
        self.menu.reset_to(ROOT);
        self.popup_active = false;
        self.pending_scene = None;
        self.confirm.close();
        self.pending_action = None;
        if let Some((root_row, inner_row)) = section.path() {
            self.menu.open_submenu_at(root_row);
            if let Some(row) = inner_row {
                self.menu.open_submenu_at(row);
            }
        }
    }

    /// Turn a picked action into what it should do now, or a message to show
    /// instead. Only the weather station, the telescope, the crystal ball
    /// and accessories depend on state.
    fn resolve_action(ctx: &GameContext, action: StoreAction) -> Result<StoreAction, &'static str> {
        match action {
            StoreAction::BuyStation(_) => {
                let st = &ctx.weather_station;
                if !st.owned {
                    Ok(StoreAction::BuyStation(StationDeal::Buy))
                } else if st.damaged {
                    Ok(StoreAction::BuyStation(StationDeal::Repair))
                } else {
                    Err(t!("Already owned!"))
                }
            }
            StoreAction::BuyTelescope if ctx.telescope => Err(t!("Already owned!")),
            StoreAction::BuyCrystalBall if ctx.crystal_ball => Err(t!("Already owned!")),
            StoreAction::BuyAccessory(id) | StoreAction::RepairAccessory(id) => {
                match ctx.find_accessory(id) {
                    None => Ok(StoreAction::BuyAccessory(id)),
                    Some(a) if a.condition == 0 => Ok(StoreAction::RepairAccessory(id)),
                    Some(_) => Err(t!("Already owned!")),
                }
            }
            other => Ok(other),
        }
    }

    /// Build the localized confirm prompt for a store action. Returns `None`
    /// for actions that fire immediately without confirmation (e.g. `Leave`).
    fn confirm_text(ctx: &GameContext, action: StoreAction) -> Option<heapless::String<48>> {
        use crate::i18n::substitute;
        let mut buf: heapless::String<48> = heapless::String::new();
        match action {
            StoreAction::Leave => return None,
            StoreAction::BuyTelescope => {
                let mut cost_b: heapless::String<8> = heapless::String::new();
                let _ = write!(cost_b, "{}", TELESCOPE_COST);
                substitute(&mut buf, t!("{item}: {cost}c"), &[("item", t!("Telescope")), ("cost", cost_b.as_str())]);
            }
            StoreAction::BuyCrystalBall => {
                let mut cost_b: heapless::String<8> = heapless::String::new();
                let _ = write!(cost_b, "{}", CRYSTAL_BALL_COST);
                substitute(&mut buf, t!("{item}: {cost}c"), &[("item", t!("Crystal ball")), ("cost", cost_b.as_str())]);
            }
            StoreAction::BuyFood(item, cost) => {
                let mut uses_b: heapless::String<8> = heapless::String::new();
                let mut cost_b: heapless::String<8> = heapless::String::new();
                let _ = write!(uses_b, "{}", FOOD_USES);
                let _ = write!(cost_b, "{}", cost);
                substitute(
                    &mut buf,
                    t!("{item}({uses}): {cost}c"),
                    &[("item", item.label()), ("uses", uses_b.as_str()), ("cost", cost_b.as_str())],
                );
            }
            StoreAction::BuyToy(variant, cost) => {
                let mut cost_b: heapless::String<8> = heapless::String::new();
                let _ = write!(cost_b, "{}", cost);
                substitute(
                    &mut buf,
                    t!("{item}: {cost}c"),
                    &[("item", variant.label()), ("cost", cost_b.as_str())],
                );
            }
            StoreAction::BuyPot(pot, cost) => {
                let mut cost_b: heapless::String<8> = heapless::String::new();
                let _ = write!(cost_b, "{}", cost);
                substitute(
                    &mut buf,
                    t!("{item}: {cost}c"),
                    &[("item", pot_full_label(pot)), ("cost", cost_b.as_str())],
                );
            }
            StoreAction::BuySeeds(seed, cost) => {
                let mut n_b: heapless::String<8> = heapless::String::new();
                let mut cost_b: heapless::String<8> = heapless::String::new();
                let _ = write!(n_b, "{}", SEEDS_PER_PACK);
                let _ = write!(cost_b, "{}", cost);
                substitute(
                    &mut buf,
                    t!("{item}x{n}: {cost}c"),
                    &[("item", seed_full_label(seed)), ("n", n_b.as_str()), ("cost", cost_b.as_str())],
                );
            }
            StoreAction::BuyTool(tool, cost) => {
                let mut cost_b: heapless::String<8> = heapless::String::new();
                let _ = write!(cost_b, "{}", cost);
                substitute(
                    &mut buf,
                    t!("{item}: {cost}c"),
                    &[("item", tool_label(tool)), ("cost", cost_b.as_str())],
                );
            }
            StoreAction::BuyFertilizer(cost) => {
                let mut cost_b: heapless::String<8> = heapless::String::new();
                let _ = write!(cost_b, "{}", cost);
                substitute(
                    &mut buf,
                    t!("Fertilizer: {cost}c"),
                    &[("cost", cost_b.as_str())],
                );
            }
            StoreAction::BuyTrip(dest, cost) => {
                let mut cost_b: heapless::String<8> = heapless::String::new();
                let _ = write!(cost_b, "{}", cost);
                // A littermate waiting at the park: say who before the
                // player pays. Kept to the box's three lines.
                let waiting = (dest == SceneId::VacationPark)
                    .then(|| crate::littermates::at_park_now(ctx))
                    .flatten();
                if let Some(lm) = waiting {
                    substitute(
                        &mut buf,
                        t!("Park trip: {cost}c\n{name} is there!"),
                        &[("cost", cost_b.as_str()), ("name", lm.name.as_str())],
                    );
                    return Some(buf);
                }
                let dest_label = match dest {
                    SceneId::VacationPark => t!("Park"),
                    SceneId::VacationForest => t!("Forest"),
                    SceneId::VacationAquarium => t!("Aquarium"),
                    SceneId::VacationBeach => t!("Beach"),
                    _ => "?",
                };
                substitute(
                    &mut buf,
                    t!("A trip to the {dest}: {cost}c"),
                    &[("dest", dest_label), ("cost", cost_b.as_str())],
                );
            }
            StoreAction::BuyAccessory(id) | StoreAction::RepairAccessory(id) => {
                let mut cost_b: heapless::String<8> = heapless::String::new();
                let (template, cost) = match action {
                    StoreAction::RepairAccessory(_) => (t!("Repair {item}: {cost}c"), id.repair_price()),
                    _ => (t!("{item}: {cost}c"), id.price()),
                };
                let _ = write!(cost_b, "{}", cost);
                substitute(&mut buf, template, &[("item", id.name()), ("cost", cost_b.as_str())]);
            }
            StoreAction::BuyStation(deal) => {
                let mut cost_b: heapless::String<8> = heapless::String::new();
                let (template, cost) = match deal {
                    StationDeal::Buy => (t!("{item}: {cost}c"), STATION_COST),
                    StationDeal::Repair => (t!("Repair station: {cost}c"), STATION_REPAIR_COST),
                };
                let _ = write!(cost_b, "{}", cost);
                substitute(
                    &mut buf,
                    template,
                    &[("item", t!("Weather Station")), ("cost", cost_b.as_str())],
                );
            }
        }
        Some(buf)
    }

    fn set_popup(&mut self, text: &str) {
        self.popup.set_text(text, true, true);
        self.popup.fit_height(24, 32);
        self.popup_active = true;
    }

    /// Build `template` with `item` substituted in, then show it as a popup.
    /// Template is expected to contain a `{item}` placeholder.
    fn set_popup_with_item(&mut self, template: &str, item: &str) {
        let mut buf: heapless::String<48> = heapless::String::new();
        crate::i18n::substitute(&mut buf, template, &[("item", item)]);
        self.set_popup(buf.as_str());
    }

    fn try_spend(ctx: &mut GameContext, cost: u8) -> bool {
        if ctx.coins >= cost as i32 {
            ctx.coins -= cost as i32;
            true
        } else {
            false
        }
    }

    fn handle_store_action(&mut self, ctx: &mut GameContext, action: StoreAction) -> Option<SceneId> {
        let had = ctx.coins;
        let to = self.carry_out(ctx, action);
        if ctx.coins < had {
            log!(Store, "{:?}: paid {} coins, {} left", action, had - ctx.coins, ctx.coins);
        } else if !matches!(action, StoreAction::Leave) {
            log!(Store, "{:?}: not bought ({} coins)", action, had);
        }
        to
    }

    fn carry_out(&mut self, ctx: &mut GameContext, action: StoreAction) -> Option<SceneId> {
        match action {
            StoreAction::Leave => return Some(ctx.last_main_scene),

            StoreAction::BuyTelescope => match Self::resolve_action(ctx, action) {
                Err(msg) => self.set_popup(msg),
                Ok(_) => {
                    if Self::try_spend(ctx, TELESCOPE_COST) {
                        ctx.telescope = true;
                        self.set_popup(t!("Telescope placed in the treehouse!"));
                    } else {
                        self.set_popup(t!("Can't afford!"));
                    }
                }
            },

            StoreAction::BuyCrystalBall => match Self::resolve_action(ctx, action) {
                Err(msg) => self.set_popup(msg),
                Ok(_) => {
                    if Self::try_spend(ctx, CRYSTAL_BALL_COST) {
                        ctx.crystal_ball = true;
                        self.set_popup(t!("Crystal ball in the bedroom!"));
                    } else {
                        self.set_popup(t!("Can't afford!"));
                    }
                }
            },

            StoreAction::BuyFood(item, cost) => {
                if Self::try_spend(ctx, cost) {
                    ctx.add_food_stock(item, FOOD_USES);
                    self.set_popup_with_item(t!("{item} purchased!"), item.label());
                } else {
                    self.set_popup(t!("Can't afford!"));
                }
            }

            StoreAction::BuyToy(variant, cost) => {
                let existing = ctx.find_toy(variant);
                if let Some(idx) = existing {
                    if ctx.toys[idx].durability > 0 {
                        self.set_popup(t!("Already owned!"));
                    } else if Self::try_spend(ctx, cost) {
                        ctx.refresh_toy(variant);
                        self.set_popup_with_item(t!("{item} replaced!"), variant.label());
                    } else {
                        self.set_popup(t!("Can't afford!"));
                    }
                } else if Self::try_spend(ctx, cost) {
                    ctx.add_toy(variant);
                    self.set_popup_with_item(t!("{item} purchased!"), variant.label());
                } else {
                    self.set_popup(t!("Can't afford!"));
                }
            }

            StoreAction::BuyPot(pot, cost) => {
                if Self::try_spend(ctx, cost) {
                    ctx.add_pot(pot);
                    self.set_popup_with_item(t!("{item} bought!"), pot_full_label(pot));
                } else {
                    self.set_popup(t!("Can't afford!"));
                }
            }

            StoreAction::BuySeeds(seed, cost) => {
                if Self::try_spend(ctx, cost) {
                    ctx.add_seeds(seed, SEEDS_PER_PACK);
                    self.set_popup_with_item(t!("{item} bought!"), seed_full_label(seed));
                } else {
                    self.set_popup(t!("Can't afford!"));
                }
            }

            StoreAction::BuyTool(tool, cost) => {
                if ctx.owns_tool(tool) {
                    self.set_popup(t!("Already owned!"));
                } else if Self::try_spend(ctx, cost) {
                    ctx.set_tool(tool, true);
                    self.set_popup_with_item(t!("{item} bought!"), tool_label(tool));
                } else {
                    self.set_popup(t!("Can't afford!"));
                }
            }

            StoreAction::BuyFertilizer(cost) => {
                if Self::try_spend(ctx, cost) {
                    ctx.fertilizer = ctx.fertilizer.saturating_add(1);
                    self.set_popup(t!("Fertilizer bought!"));
                } else {
                    self.set_popup(t!("Can't afford!"));
                }
            }

            StoreAction::BuyTrip(dest, cost) => {
                if Self::try_spend(ctx, cost) {
                    self.pending_scene = Some(dest);
                    self.set_popup(t!("Enjoy the trip!"));
                } else {
                    self.set_popup(t!("Can't afford!"));
                }
            }

            StoreAction::BuyAccessory(id) => {
                if Self::try_spend(ctx, id.price()) {
                    ctx.add_accessory(id);
                    self.set_popup_with_item(t!("{item} bought!"), id.name());
                } else {
                    self.set_popup(t!("Can't afford!"));
                }
            }

            StoreAction::RepairAccessory(id) => {
                if Self::try_spend(ctx, id.repair_price()) {
                    ctx.repair_accessory(id);
                    self.set_popup_with_item(t!("{item} repaired!"), id.name());
                } else {
                    self.set_popup(t!("Can't afford!"));
                }
            }

            StoreAction::BuyStation(_) => {
                let day = ctx.day_number;
                match Self::resolve_action(ctx, action) {
                    Err(msg) => self.set_popup(msg),
                    Ok(StoreAction::BuyStation(StationDeal::Buy)) => {
                        if Self::try_spend(ctx, STATION_COST) {
                            ctx.weather_station.install(day);
                            self.set_popup(t!("Weather station now outside!"));
                        } else {
                            self.set_popup(t!("Can't afford!"));
                        }
                    }
                    Ok(_) => {
                        if Self::try_spend(ctx, STATION_REPAIR_COST) {
                            ctx.weather_station.repair(day);
                            self.set_popup_with_item(t!("{item} repaired!"), t!("Weather Station"));
                        } else {
                            self.set_popup(t!("Can't afford!"));
                        }
                    }
                }
            }
        }
        None
    }

    fn draw_store_art(&self, renderer: &mut Renderer) {
        use crate::render::SpriteOpts;

        let inverted = SpriteOpts {
            invert: true,
            transparent: true,
            transparent_color: true,
            ..Default::default()
        };

        // Roof shingles row 1
        for i in 0..7 {
            renderer.draw_sprite_raw(
                art::SHINGLE1,
                art::SHINGLE1_W,
                art::SHINGLE1_H,
                Point::new(128 - 62 + (i * 9), 0),
                SpriteOpts::default(),
            );
        }

        // Sign frame
        renderer.draw_line(Point::new(128, 5), Point::new(66, 5));
        renderer.draw_line(Point::new(128, 17), Point::new(66, 17));
        renderer.draw_pixel(Point::new(66, 6), true);
        renderer.draw_pixel(Point::new(66, 16), true);
        renderer.draw_line(Point::new(65, 6), Point::new(65, 16));
        renderer.draw_rect(Point::new(68, 7), Size::new(64, 9), true);
        renderer.draw_line(Point::new(67, 8), Point::new(67, 14));

        renderer.draw_sprite_raw(art::PAW_LOGO, art::PAW_LOGO_W, art::PAW_LOGO_H, Point::new(73, 8), inverted);
        renderer.draw_sprite_raw(art::STORE_TEXT, art::STORE_TEXT_W, art::STORE_TEXT_H, Point::new(86, 9), inverted);
        renderer.draw_sprite_raw(art::PAW_LOGO, art::PAW_LOGO_W, art::PAW_LOGO_H, Point::new(113, 8), inverted);

        // Roof shingles row 2
        for i in 0..9 {
            renderer.draw_sprite_raw(
                art::SHINGLE2,
                art::SHINGLE2_W,
                art::SHINGLE2_H,
                Point::new(128 - 68 + (i * 8), 19),
                SpriteOpts::default(),
            );
        }

        // Pillar
        renderer.draw_rect(Point::new(65, 29), Size::new(2, 15), false);
        renderer.draw_sprite_raw(art::SHADOW1, art::SHADOW1_W, art::SHADOW1_H, Point::new(68, 31), SpriteOpts::default());
        renderer.draw_rect(Point::new(68, 35), Size::new(3, 9), true);

        // Counter
        renderer.draw_rect(Point::new(59, 45), Size::new(69, 2), false);
        renderer.draw_pixel(Point::new(58, 45), true);

        for i in 0..4 {
            renderer.draw_sprite_raw(
                art::COUNTER_STRUT,
                art::COUNTER_STRUT_W,
                art::COUNTER_STRUT_H,
                Point::new(128 - 66 + (i * 18), 48),
                SpriteOpts::default(),
            );
        }

        // Items on counter
        renderer.draw_sprite_raw(art::ITEMS1, art::ITEMS1_W, art::ITEMS1_H, Point::new(79, 37), SpriteOpts::default());
        renderer.draw_sprite_raw(art::ITEMS2, art::ITEMS2_W, art::ITEMS2_H, Point::new(110, 39), SpriteOpts::default());
        renderer.draw_sprite_raw(art::ITEMS3, art::ITEMS3_W, art::ITEMS3_H, Point::new(73, 27), SpriteOpts::default());

        // Under-counter slats
        renderer.draw_line(Point::new(63, 53), Point::new(63, 63));
        renderer.draw_line(Point::new(63, 63), Point::new(128, 63));
        for i in 0..13 {
            renderer.draw_rect(Point::new(65 + i * 5, 53), Size::new(4, 9), true);
        }
    }

    fn draw_coins(&self, ctx: &GameContext, renderer: &mut Renderer) {
        let mut buf: String<8> = String::new();
        let coins = ctx.coins.clamp(0, 9999);
        let _ = write_u16(&mut buf, coins as u16);
        let _ = buf.push('c');
        renderer.draw_text(buf.as_str(), Point::new(COIN_X, COIN_Y));
    }
}

fn write_u16<const N: usize>(buf: &mut String<N>, mut v: u16) -> Result<(), ()> {
    if v == 0 {
        return buf.push('0').map_err(|_| ());
    }
    let mut digits = [0u8; 5];
    let mut n = 0;
    while v > 0 {
        digits[n] = b'0' + (v % 10) as u8;
        v /= 10;
        n += 1;
    }
    for i in (0..n).rev() {
        buf.push(digits[i] as char).map_err(|_| ())?;
    }
    Ok(())
}

impl Scene for StoreScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        self.menu.reset_to(ROOT);
        self.popup_active = false;
        self.pending_scene = None;
        self.confirm.close();
        self.pending_action = None;
        self.open_pending_section(ctx);
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        _dt: f32,
    ) -> Option<SceneId> {
        // Menu 1 "Vacations..." picked while already in the store closes the
        // overlay without re-entering, so pick the request up here too.
        self.open_pending_section(ctx);

        if self.popup_active {
            if buttons.was_just_pressed(Button::A) || buttons.was_just_pressed(Button::B) {
                self.popup_active = false;
                if let Some(dest) = self.pending_scene.take() {
                    return Some(dest);
                }
            }
            return None;
        }

        if self.confirm.is_open() {
            use crate::ui::confirm::ConfirmResult;
            match self.confirm.handle_input(buttons) {
                ConfirmResult::Pending => return None,
                ConfirmResult::Confirmed => {
                    if let Some(action) = self.pending_action.take() {
                        return self.handle_store_action(ctx, action);
                    }
                    return None;
                }
                ConfirmResult::Cancelled => {
                    self.pending_action = None;
                    return None;
                }
            }
        }

        match self.menu.handle_input(buttons, false) {
            MenuResult::Continue => None,
            MenuResult::Closed => Some(ctx.last_main_scene),
            MenuResult::Action(action) => {
                let action = match Self::resolve_action(ctx, action) {
                    Ok(a) => a,
                    Err(msg) => {
                        self.set_popup(msg);
                        return None;
                    }
                };
                if let Some(text) = Self::confirm_text(ctx, action) {
                    self.pending_action = Some(action);
                    self.confirm.open(text.as_str());
                    None
                } else {
                    self.handle_store_action(ctx, action)
                }
            }
        }
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        self.draw_store_art(renderer);
        self.draw_coins(ctx, renderer);
        self.menu.draw(renderer);
        if self.popup_active {
            self.popup.draw(renderer, false);
        }
        if self.confirm.is_open() {
            self.confirm.draw(renderer);
        }
        // Silence unused-import lint when ART_PANEL_X is not actively used as a
        // const expression at runtime. Kept as documentation of the layout.
        let _ = ART_PANEL_X;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_section_has_a_root_row() {
        for s in [
            StoreSection::Food,
            StoreSection::Toys,
            StoreSection::Wardrobe,
            StoreSection::Garden,
            StoreSection::Trips,
            StoreSection::Weather,
        ] {
            assert!(s.path().is_some(), "{s:?} has no store row");
        }
    }
}
