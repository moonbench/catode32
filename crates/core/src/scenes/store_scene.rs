use core::fmt::Write as _;

use embedded_graphics::prelude::{Point, Size};
use heapless::String;
use crate::t;

use crate::{
    assets::accessories::AccessoryId,
    assets::store as art,
    context::{FoodItem, GameContext, PotSize, SeedKind, ToolKind, ToyVariant},
    i18n::substitute,
    input::{Button, Buttons},
    render::Renderer,
    scene::{Scene, SceneId},
    ui::confirm::{Confirm, ConfirmResult},
    ui::menu::{Menu, MenuItem, MenuResult},
    ui::popup::Popup,
};

#[derive(Clone, Copy, Debug)]
pub enum StoreAction {
    BuyFood(FoodItem, u16),
    BuyToy(ToyVariant, u16),
    BuyPot(PotSize, u16),
    BuySeeds(SeedKind, u16),
    BuyTool(ToolKind, u16),
    BuyFertilizer(u16),
    BuyTrip(SceneId, u16),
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
const FERTILIZER_COST: u16 = 75;
pub const STATION_COST: u16 = 250;
pub const STATION_REPAIR_COST: u16 = 125;
pub const TELESCOPE_COST: u16 = 1000;
pub const CRYSTAL_BALL_COST: u16 = 1200;

const MENU_WIDTH: i32 = 60;

const COIN_X: i32 = 84;
const COIN_Y: i32 = 29;

const FOOD: &[MenuItem<StoreAction>] = &[
    food_item(FoodItem::Kibble),
    food_item(FoodItem::Cod),
    food_item(FoodItem::Haddock),
    food_item(FoodItem::Trout),
    food_item(FoodItem::Shrimp),
    food_item(FoodItem::Herring),
    food_item(FoodItem::Turkey),
    food_item(FoodItem::Tuna),
    food_item(FoodItem::Salmon),
    food_item(FoodItem::Mackerel),
    food_item(FoodItem::Chicken),
    food_item(FoodItem::Liver),
    food_item(FoodItem::Beef),
    food_item(FoodItem::Lamb),
];

const SNACKS: &[MenuItem<StoreAction>] = &[
    food_item(FoodItem::Carrots),
    food_item(FoodItem::Pumpkin),
    food_item(FoodItem::Treats),
    food_item(FoodItem::FishBite),
    food_item(FoodItem::Eggs),
    food_item(FoodItem::Nugget),
    food_item(FoodItem::Milk),
    food_item(FoodItem::ChewStick),
    food_item(FoodItem::Puree),
];

const TOYS: &[MenuItem<StoreAction>] = &[
    toy_item(ToyVariant::String_),
    toy_item(ToyVariant::Feather),
    toy_item(ToyVariant::Mouse),
    toy_item(ToyVariant::Ball),
    toy_item(ToyVariant::Bubbles),
    toy_item(ToyVariant::Laser),
    toy_item(ToyVariant::FeatherBall),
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
    MenuItem::submenu(t!("Neck"), NECKWEAR),
    MenuItem::submenu(t!("Head"), HEADWEAR),
    MenuItem::submenu(t!("Collars"), COLLARS),
];

const POTS: &[MenuItem<StoreAction>] = &[
    pot_item(t!("Small"),   PotSize::Small,   45),
    pot_item(t!("Medium"),  PotSize::Medium,  75),
    pot_item(t!("Large"),   PotSize::Large,   120),
    pot_item(t!("Planter"), PotSize::Planter, 165),
];

const SEEDS: &[MenuItem<StoreAction>] = &[
    seed_item(t!("Grass"),   SeedKind::CatGrass,  12),
    seed_item(t!("Freesia"), SeedKind::Freesia,   30),
    seed_item(t!("Sun"),     SeedKind::Sunflower, 36),
    seed_item(t!("Rose"),    SeedKind::Rose,      45),
    seed_item(t!("Fern"),    SeedKind::Fern,      36),
];

const TOOLS: &[MenuItem<StoreAction>] = &[
    tool_item(t!("Spade"),  ToolKind::Spade,       120),
    tool_item(t!("W. Can"), ToolKind::WateringCan, 150),
];

const WEATHER: &[MenuItem<StoreAction>] = &[
    MenuItem::new(t!("Station"), StoreAction::BuyStation(StationDeal::Buy)),
];

const GARDEN: &[MenuItem<StoreAction>] = &[
    MenuItem::submenu(t!("Pots"), POTS),
    MenuItem::submenu(t!("Seeds"), SEEDS),
    MenuItem::submenu(t!("Tools"), TOOLS),
    MenuItem::submenu(t!("Weather"), WEATHER),
    MenuItem::new(t!("Fertilizer"), StoreAction::BuyFertilizer(FERTILIZER_COST)),
];

const HOME: &[MenuItem<StoreAction>] = &[
    MenuItem::new(t!("Telescope"), StoreAction::BuyTelescope),
    MenuItem::new(t!("Crystal"), StoreAction::BuyCrystalBall),
];

const TRIPS: &[MenuItem<StoreAction>] = &[
    MenuItem::new(t!("Park"), StoreAction::BuyTrip(SceneId::VacationPark, 15)),
    MenuItem::new(t!("Forest"), StoreAction::BuyTrip(SceneId::VacationForest, 25)),
    MenuItem::new(t!("Aqua."), StoreAction::BuyTrip(SceneId::VacationAquarium, 50)),
    MenuItem::new(t!("Beach"), StoreAction::BuyTrip(SceneId::VacationBeach, 100)),
];

const ROOT: &[MenuItem<StoreAction>] = &[
    MenuItem::submenu(t!("Food"), FOOD),
    MenuItem::submenu(t!("Snacks"), SNACKS),
    MenuItem::submenu(t!("Toys"), TOYS),
    MenuItem::submenu(t!("Wardrobe"), WARDROBE),
    MenuItem::submenu(t!("Garden"), GARDEN),
    MenuItem::submenu(t!("Home"), HOME),
    MenuItem::submenu(t!("Trips"), TRIPS),
    MenuItem::new(t!("Exit"), StoreAction::Leave),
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

const fn food_item(item: FoodItem) -> MenuItem<StoreAction> {
    let info = item.info();
    MenuItem::new(info.store_label, StoreAction::BuyFood(item, info.price))
}

const fn toy_item(variant: ToyVariant) -> MenuItem<StoreAction> {
    let info = variant.info();
    MenuItem::new(info.store_label, StoreAction::BuyToy(variant, info.price))
}

const fn accessory_item(label: &'static str, id: AccessoryId) -> MenuItem<StoreAction> {
    MenuItem::new(label, StoreAction::BuyAccessory(id))
}

const fn pot_item(label: &'static str, pot: PotSize, cost: u16) -> MenuItem<StoreAction> {
    MenuItem::new(label, StoreAction::BuyPot(pot, cost))
}

const fn seed_item(label: &'static str, seed: SeedKind, cost: u16) -> MenuItem<StoreAction> {
    MenuItem::new(label, StoreAction::BuySeeds(seed, cost))
}

const fn tool_item(label: &'static str, tool: ToolKind, cost: u16) -> MenuItem<StoreAction> {
    MenuItem::new(label, StoreAction::BuyTool(tool, cost))
}

pub struct StoreScene {
    menu: Menu<StoreAction>,
    popup: Popup,
    popup_active: bool,
    pending_scene: Option<SceneId>,
    confirm: Confirm,
    pending_action: Option<StoreAction>,
}

impl StoreScene {
    pub fn new() -> Self {
        Self {
            menu: Menu::with_width(ROOT, MENU_WIDTH, MENU_WIDTH),
            popup: Popup::new(14, 20, 100, 24),
            popup_active: false,
            pending_scene: None,
            confirm: Confirm::new(),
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
    /// instead: things the player can only have one of may be owned already,
    /// or need replacing or repairing.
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
            StoreAction::BuyToy(variant, _) if ctx.find_toy(variant).is_some_and(|i| ctx.toys[i].durability > 0) => {
                Err(t!("Already owned!"))
            }
            StoreAction::BuyTool(tool, _) if ctx.owns_tool(tool) => Err(t!("Already owned!")),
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

    /// What `action` costs, in coins.
    fn cost(action: StoreAction) -> u16 {
        match action {
            StoreAction::BuyFood(_, cost)
            | StoreAction::BuyToy(_, cost)
            | StoreAction::BuyPot(_, cost)
            | StoreAction::BuySeeds(_, cost)
            | StoreAction::BuyTool(_, cost)
            | StoreAction::BuyFertilizer(cost)
            | StoreAction::BuyTrip(_, cost) => cost,
            StoreAction::BuyAccessory(id) => id.price(),
            StoreAction::RepairAccessory(id) => id.repair_price(),
            StoreAction::BuyStation(StationDeal::Buy) => STATION_COST,
            StoreAction::BuyStation(StationDeal::Repair) => STATION_REPAIR_COST,
            StoreAction::BuyTelescope => TELESCOPE_COST,
            StoreAction::BuyCrystalBall => CRYSTAL_BALL_COST,
            StoreAction::Leave => 0,
        }
    }

    /// The full name of what `action` is about, for `{item}` in messages.
    fn item_name(action: StoreAction) -> &'static str {
        match action {
            StoreAction::BuyFood(item, _) => item.label(),
            StoreAction::BuyToy(variant, _) => variant.label(),
            StoreAction::BuyPot(pot, _) => pot.label(),
            StoreAction::BuySeeds(seed, _) => seed.label(),
            StoreAction::BuyTool(tool, _) => tool.label(),
            StoreAction::BuyAccessory(id) | StoreAction::RepairAccessory(id) => id.name(),
            StoreAction::BuyStation(_) => t!("Weather Station"),
            StoreAction::BuyTelescope => t!("Telescope"),
            StoreAction::BuyCrystalBall => t!("Crystal ball"),
            StoreAction::BuyTrip(SceneId::VacationPark, _) => t!("Park"),
            StoreAction::BuyTrip(SceneId::VacationForest, _) => t!("Forest"),
            StoreAction::BuyTrip(SceneId::VacationAquarium, _) => t!("Aquarium"),
            StoreAction::BuyTrip(SceneId::VacationBeach, _) => t!("Beach"),
            // Their messages name them already.
            StoreAction::BuyTrip(..) | StoreAction::BuyFertilizer(_) | StoreAction::Leave => "",
        }
    }

    /// Build the localized confirm prompt for a store action.
    fn confirm_text(ctx: &GameContext, action: StoreAction) -> String<48> {
        // A littermate waiting at the park: say who before the player pays.
        // Kept to the box's three lines.
        let waiting = matches!(action, StoreAction::BuyTrip(SceneId::VacationPark, _))
            .then(|| crate::littermates::at_park_now(ctx))
            .flatten();
        let template = match action {
            StoreAction::BuyFood(..) => t!("{item}({uses}): {cost}c"),
            StoreAction::BuySeeds(..) => t!("{item}x{n}: {cost}c"),
            StoreAction::BuyFertilizer(_) => t!("Fertilizer: {cost}c"),
            StoreAction::BuyTrip(..) if waiting.is_some() => t!("Park trip: {cost}c\n{name} is there!"),
            StoreAction::BuyTrip(..) => t!("A trip to the {dest}: {cost}c"),
            StoreAction::RepairAccessory(_) => t!("Repair {item}: {cost}c"),
            StoreAction::BuyStation(StationDeal::Repair) => t!("Repair station: {cost}c"),
            _ => t!("{item}: {cost}c"),
        };
        let number = |n: u16| {
            let mut s: String<5> = String::new();
            let _ = write!(s, "{n}");
            s
        };
        let item = Self::item_name(action);
        let mut buf = String::new();
        substitute(
            &mut buf,
            template,
            &[
                ("item", item),
                ("dest", item),
                ("cost", number(Self::cost(action)).as_str()),
                ("uses", number(FOOD_USES.into()).as_str()),
                ("n", number(SEEDS_PER_PACK.into()).as_str()),
                ("name", waiting.map_or("", |lm| lm.name.as_str())),
            ],
        );
        buf
    }

    fn set_popup(&mut self, text: &str) {
        self.popup.set_notice(text);
        self.popup_active = true;
    }

    /// Pay for `action` (already resolved and confirmed) and hand it over.
    fn carry_out(&mut self, ctx: &mut GameContext, action: StoreAction) {
        let cost = Self::cost(action);
        if !ctx.try_spend(cost) {
            log!(Store, "{:?}: not bought ({} coins)", action, ctx.coins);
            self.set_popup(t!("Can't afford!"));
            return;
        }
        log!(Store, "{:?}: paid {} coins, {} left", action, cost, ctx.coins);
        let message = match action {
            StoreAction::Leave => return,
            StoreAction::BuyFood(item, _) => {
                ctx.add_food_stock(item, FOOD_USES);
                t!("{item} purchased!")
            }
            StoreAction::BuyToy(variant, _) => {
                if ctx.refresh_toy(variant) {
                    t!("{item} replaced!")
                } else {
                    ctx.add_toy(variant);
                    t!("{item} purchased!")
                }
            }
            StoreAction::BuyPot(pot, _) => {
                ctx.add_pot(pot);
                t!("{item} bought!")
            }
            StoreAction::BuySeeds(seed, _) => {
                ctx.add_seeds(seed, SEEDS_PER_PACK);
                t!("{item} bought!")
            }
            StoreAction::BuyTool(tool, _) => {
                ctx.set_tool(tool, true);
                t!("{item} bought!")
            }
            StoreAction::BuyFertilizer(_) => {
                ctx.fertilizer = ctx.fertilizer.saturating_add(1);
                t!("Fertilizer bought!")
            }
            StoreAction::BuyTrip(dest, _) => {
                self.pending_scene = Some(dest);
                t!("Enjoy the trip!")
            }
            StoreAction::BuyAccessory(id) => {
                ctx.add_accessory(id);
                t!("{item} bought!")
            }
            StoreAction::RepairAccessory(id) => {
                ctx.repair_accessory(id);
                t!("{item} repaired!")
            }
            StoreAction::BuyStation(StationDeal::Buy) => {
                ctx.weather_station.install(ctx.day_number);
                t!("Weather station now outside!")
            }
            StoreAction::BuyStation(StationDeal::Repair) => {
                ctx.weather_station.repair(ctx.day_number);
                t!("{item} repaired!")
            }
            StoreAction::BuyTelescope => {
                ctx.telescope = true;
                t!("Telescope placed in the treehouse!")
            }
            StoreAction::BuyCrystalBall => {
                ctx.crystal_ball = true;
                t!("Crystal ball in the bedroom!")
            }
        };
        let mut text: String<64> = String::new();
        substitute(&mut text, message, &[("item", Self::item_name(action))]);
        self.set_popup(&text);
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
        let _ = write!(buf, "{}c", ctx.coins.clamp(0, 9999));
        renderer.draw_text(buf.as_str(), Point::new(COIN_X, COIN_Y));
    }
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
            match self.confirm.handle_input(buttons) {
                ConfirmResult::Pending => {}
                ConfirmResult::Confirmed => {
                    if let Some(action) = self.pending_action.take() {
                        self.carry_out(ctx, action);
                    }
                }
                ConfirmResult::Cancelled => self.pending_action = None,
            }
            return None;
        }

        match self.menu.handle_input(buttons, false) {
            MenuResult::Continue => None,
            MenuResult::Closed | MenuResult::Action(StoreAction::Leave) => Some(ctx.last_main_scene),
            MenuResult::Action(action) => {
                match Self::resolve_action(ctx, action) {
                    Ok(action) => {
                        self.pending_action = Some(action);
                        self.confirm.open(&Self::confirm_text(ctx, action));
                    }
                    Err(msg) => self.set_popup(msg),
                }
                None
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
