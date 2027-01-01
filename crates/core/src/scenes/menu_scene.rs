use crate::t;

use crate::{
    assets::icons,
    context::GameContext,
    input::Buttons,
    render::Renderer,
    scene::{Scene, SceneId},
    scenes::store_scene::StoreSection,
    ui::menu::{Menu, MenuItem, MenuResult},
};
#[cfg(deep_wake)]
use crate::ui::{confirm::ConfirmResult, long_confirm::LongConfirm};

/// What a big-menu row does: switch scene, open the store (optionally on
/// a given section), or hibernate.
#[derive(Clone, Copy)]
enum MenuAction {
    Go(SceneId),
    Store(Option<StoreSection>),
    #[cfg(deep_wake)]
    Hibernate,
}
use MenuAction::Go;

/// A row that leaves for `scene`. That ends a vacation, so it asks first
/// while on one.
const fn go(label: &'static str, icon: &'static [u8], scene: SceneId) -> MenuItem<MenuAction> {
    page(label, icon, scene).confirm_on_vacation(t!("End vacation?"))
}

/// A row that opens `scene`, no questions asked.
const fn page(label: &'static str, icon: &'static [u8], scene: SceneId) -> MenuItem<MenuAction> {
    MenuItem::new(label, Go(scene)).icon(icon)
}

/// A row that leads into `items`.
const fn list(
    label: &'static str,
    icon: &'static [u8],
    items: &'static [MenuItem<MenuAction>],
) -> MenuItem<MenuAction> {
    MenuItem::submenu(label, items).icon(icon)
}

const LOCATIONS: &[MenuItem<MenuAction>] = &[
    go(t!("Living Room"), icons::HOUSE, SceneId::Inside),
    go(t!("Bedroom"), icons::HOUSE, SceneId::Bedroom),
    go(t!("Kitchen"), icons::MEAL, SceneId::Kitchen),
    go(t!("Bathroom"), icons::CLEANLINESS, SceneId::Bathroom),
    go(t!("Study"), icons::HOUSE, SceneId::Study),
    go(t!("Outside"), icons::SUN, SceneId::Outside),
    go(t!("Treehouse"), icons::TREES, SceneId::Treehouse),
    go(t!("Garage"), icons::GARAGE, SceneId::Garage),
    MenuItem::new(t!("Vacations..."), MenuAction::Store(Some(StoreSection::Trips))).icon(icons::SUN),
];

const MINIGAMES: &[MenuItem<MenuAction>] = &[
    go(t!("Zoomies"), icons::ZOOMIES, SceneId::Zoomies),
    go(t!("Hunter"), icons::PLATFORMER, SceneId::Platformer),
    go(t!("Snake"), icons::SNAKE, SceneId::Snake),
    go(t!("Breakout"), icons::BREAKOUT, SceneId::Breakout),
    go(t!("Paw Pong"), icons::PAW_PONG, SceneId::PawPong),
    go(t!("Pest Control"), icons::PEST_CONTROL, SceneId::PestControl),
    go(t!("Meowteor"), icons::MEOWTEOR, SceneId::Meowteor),
    go(t!("Herding"), icons::HERDING, SceneId::Herding),
    go(t!("Lucky Landing"), icons::LUCKY_LANDING, SceneId::LuckyLanding),
    go(t!("Balancing Act"), icons::BALANCING_ACT, SceneId::BalancingAct),
    go(t!("Cat Tree"), icons::CAT_TREE, SceneId::CatTree),
    go(t!("Treat Toss"), icons::TREAT_TOSS, SceneId::TreatToss),
    go(t!("Mini Golf"), icons::MINI_GOLF, SceneId::MiniGolf),
    // Untranslated, like the other game names: t!("Scratch") is the verb.
    go("Scratch", icons::SCRATCH, SceneId::Scratch),
    go(t!("TicTacToe"), icons::TICTACTOE, SceneId::TicTacToe),
    go(t!("Reversi"), icons::REVERSI, SceneId::Reversi),
    go(t!("Hide & Seek"), icons::HIDE_SEEK, SceneId::HideSeek),
    go(t!("Purrimeter"), icons::PURRIMETER, SceneId::Purrimeter),
    go(t!("Memory"), icons::MEMORY, SceneId::Memory),
    go(t!("Maze"), icons::MAZE, SceneId::Maze),
    go(t!("Lights Out"), icons::POWER, SceneId::LightsOut),
    go(t!("Meowltiply"), icons::MEOWLTIPLY, SceneId::Meowltiply),
    go(t!("Pipes"), icons::PLUMBING, SceneId::Pipes),
    go(t!("Sunny Spot"), icons::SUN, SceneId::SunnySpot),
    go(t!("Boxed In"), icons::BOXED_IN, SceneId::BoxedIn),
    go(t!("Laser Bounce"), icons::LASER_BOUNCE, SceneId::LaserBounce),
    go(t!("Yarnball"), icons::YARNBALL, SceneId::Yarnball),
    go(t!("Sleeping Dogs"), icons::SLEEPING_DOGS, SceneId::SleepingDogs),
    go(t!("Hanjie"), icons::HANJIE, SceneId::Hanjie),
    go(t!("Sudokat"), icons::SUDOKAT, SceneId::Sudokat),
    go(t!("Game of Life"), icons::LIFE, SceneId::Life),
];

/// Every minigame's menu icon (the crystal ball shows one as a game to
/// play together).
pub(crate) fn minigame_icons() -> impl Iterator<Item = &'static [u8]> {
    MINIGAMES.iter().filter_map(|m| m.icon)
}

const TOOLS: &[MenuItem<MenuAction>] = &[
    go(t!("Calculator"), icons::CALCULATOR, SceneId::Calculator),
    go(t!("Unit Converter"), icons::CONVERT, SceneId::Converter),
    go(t!("Timer"), icons::TIMER, SceneId::Timer),
    go(t!("Pomodoro"), icons::TOMATO, SceneId::Pomodoro),
    #[cfg(rgb_led)]
    go(t!("Flashlight"), icons::FLASHLIGHT, SceneId::Flashlight),
    go(t!("Dice"), icons::DICE, SceneId::Dice),
    go(t!("Metronome"), icons::METRONOME, SceneId::Metronome),
    go(t!("Breathe"), icons::BREATHE, SceneId::Breathe),
    go(t!("Lucky Numbers"), icons::CLOVER, SceneId::LuckyNumbers),
    go(t!("Magic 8 Ball"), icons::EIGHTBALL, SceneId::EightBall),
    go(t!("Morse Code"), icons::MORSE, SceneId::Morse),
    #[cfg(feature = "ble")]
    go(t!("Remote"), icons::BLUETOOTH, SceneId::Remote),
    #[cfg(feature = "wifi")]
    go(t!("WiFi Scanner"), icons::WIFI, SceneId::WifiScanner),
];

#[cfg(debug_menu)]
const VACATIONS: &[MenuItem<MenuAction>] = &[
    page(t!("Park"), icons::TREES, SceneId::VacationPark),
    page(t!("Forest"), icons::TREES, SceneId::VacationForest),
    page(t!("Aquarium"), icons::FISH, SceneId::VacationAquarium),
    page(t!("Beach"), icons::SUN, SceneId::VacationBeach),
];

#[cfg(all(debug_menu, feature = "ble"))]
const WIRELESS: &[MenuItem<MenuAction>] = &[
    #[cfg(feature = "wifi")]
    page(t!("Wifi"), icons::WIFI, SceneId::DebugWifi),
    page(t!("Social link"), icons::BLUETOOTH, SceneId::DebugSocial),
];

#[cfg(debug_menu)]
const DEBUG: &[MenuItem<MenuAction>] = &[
    page(t!("Environment"), icons::SUN, SceneId::DebugEnv),
    page(t!("Poses"), icons::CAT, SceneId::PoseViewer),
    page(t!("Behaviors"), icons::CAT, SceneId::DebugBehaviors),
    page(t!("Stats"), icons::CAT, SceneId::DebugStats),
    page(t!("Plants"), icons::TREES, SceneId::DebugPlants),
    list(t!("Vacations"), icons::SUN, VACATIONS),
    page(t!("Time Speed"), icons::WRENCH, SceneId::DebugTime),
    #[cfg(rgb_led)]
    page(t!("RGB LED"), icons::WRENCH, SceneId::DebugLed),
    page(t!("Power"), icons::POWER, SceneId::DebugPower),
    page(t!("Hardware test"), icons::WRENCH, SceneId::DebugHwTest),
    page(t!("Context"), icons::WRENCH, SceneId::DebugContext),
    page(t!("Spirit"), icons::CAT, SceneId::DebugSpirit),
    #[cfg(feature = "ble")]
    list(t!("Wireless"), icons::WIFI, WIRELESS),
];

// Only on boards where a button can wake the chip from deep sleep (see
// `deep_wake` in `build.rs`); never on desktop.
#[cfg(deep_wake)]
const POWER: &[MenuItem<MenuAction>] = &[
    MenuItem::new(t!("Hibernate"), MenuAction::Hibernate).icon(icons::POWER),
];

/// Open the Hibernate prompt. People took it for the way to put the device
/// down, so it says what it's really for and has to be read to the end.
#[cfg(deep_wake)]
fn ask_hibernate(prompt: &mut LongConfirm, on_vacation: bool) {
    prompt.open(
        [
            Some(t!("Hang on. Are you sure you want to hibernate?")),
            Some(t!("Hibernation is only meant for rare, long breaks (several days, or weeks), when you aren't able to take care of the cat. It will cause time to stop and some progress may be lost.")),
            Some(t!("You probably don't need to hibernate. For normal days, just set the device down. It will go into low-power mode by itself and your cat will carry on as normal.")),
            on_vacation.then_some(t!("This ends the vacation.")),
            Some(t!("Do you actually want to hibernate now?")),
        ]
        .into_iter()
        .flatten(),
    );
}

// Debug only exists in builds made with `CATODE32_DEBUG=1` (see
// `build.rs`). Social is compiled out without `ble`. Power only with
// `deep_wake`.
const BIG_MENU: &[MenuItem<MenuAction>] = &[
    page(t!("Pet stats"), icons::STATS, SceneId::Stats),
    list(t!("Locations"), icons::HOUSE, LOCATIONS),
    list(t!("Games"), icons::MINIGAMES, MINIGAMES),
    MenuItem::new(t!("Store"), MenuAction::Store(None)).icon(icons::STORE),
    page(t!("Vet"), icons::PILL, SceneId::Vet),
    page(t!("Pet info"), icons::CAT, SceneId::PetInfo),
    page(t!("Forecast"), icons::SUN, SceneId::Forecast),
    list(t!("Tools"), icons::TOOLS, TOOLS),
    #[cfg(feature = "ble")]
    page(t!("Social"), icons::CAT, SceneId::Social),
    page(t!("Credits"), icons::CREDITS, SceneId::Credits),
    #[cfg(deep_wake)]
    list(t!("Power"), icons::POWER, POWER),
    #[cfg(debug_menu)]
    list(t!("Debug"), icons::WRENCH, DEBUG),
];

/// Seconds between battery readings while the Power submenu is open.
#[cfg(all(deep_wake, battery_adc))]
const BATTERY_REFRESH_S: f32 = 1.0;
/// Top of the battery line: FONT_6X10 at the bottom of the 64px screen.
#[cfg(all(deep_wake, battery_adc))]
const BATTERY_Y: i32 = 53;

pub struct MenuScene {
    menu: Menu<MenuAction>,
    /// Set on the frame the player dismissed the menu (Menu1/Menu2 or B at
    /// root). `SceneManager` reads this to close the overlay without firing
    /// a scene swap, so the player goes back to whatever was under the menu.
    dismissed: bool,
    /// The Hibernate prompt, over the menu while open.
    #[cfg(deep_wake)]
    hibernate_prompt: LongConfirm,
    /// Battery voltage shown under Hibernate while the Power submenu is
    /// open. `None` outside it, or while the radio is on.
    #[cfg(all(deep_wake, battery_adc))]
    battery_mv: Option<u16>,
    /// Seconds since `battery_mv` was read; `None` while the Power submenu
    /// is closed, so opening it reads straight away.
    #[cfg(all(deep_wake, battery_adc))]
    battery_age: Option<f32>,
}

impl MenuScene {
    pub fn new() -> Self {
        Self {
            menu: Menu::new(BIG_MENU),
            dismissed: false,
            #[cfg(deep_wake)]
            hibernate_prompt: LongConfirm::new(),
            #[cfg(all(deep_wake, battery_adc))]
            battery_mv: None,
            #[cfg(all(deep_wake, battery_adc))]
            battery_age: None,
        }
    }

    /// Keep the battery reading fresh while the Power submenu is open.
    #[cfg(all(deep_wake, battery_adc))]
    fn update_battery(&mut self, ctx: &mut GameContext, dt: f32) {
        if !core::ptr::eq(self.menu.current_items(), POWER) {
            self.battery_mv = None;
            self.battery_age = None;
            return;
        }
        let age = self.battery_age.map_or(BATTERY_REFRESH_S, |a| a + dt);
        if age < BATTERY_REFRESH_S {
            self.battery_age = Some(age);
            return;
        }
        let radio_on = ctx.radio_users > 0;
        self.battery_mv = ctx.analog.as_mut().and_then(|a| a.battery_mv(radio_on));
        self.battery_age = Some(0.0);
    }

    #[cfg(not(all(deep_wake, battery_adc)))]
    fn update_battery(&mut self, _ctx: &mut GameContext, _dt: f32) {}

    /// The estimated charge under Hibernate, when there is a reading.
    #[cfg(all(deep_wake, battery_adc))]
    fn draw_battery(&self, renderer: &mut Renderer) {
        use core::fmt::Write as _;

        let Some(mv) = self.battery_mv else {
            return;
        };
        let mut line: heapless::String<24> = heapless::String::new();
        let _ = write!(
            line,
            t!("Battery: {pct}%"),
            pct = crate::battery::lipo_percent(mv)
        );
        renderer.draw_text(line.as_str(), embedded_graphics::prelude::Point::new(2, BATTERY_Y));
    }

    pub fn take_dismissed(&mut self) -> bool {
        let was = self.dismissed;
        self.dismissed = false;
        was
    }
}

impl Scene for MenuScene {
    fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        dt: f32,
    ) -> Option<SceneId> {
        #[cfg(deep_wake)]
        if self.hibernate_prompt.is_open() {
            if self.hibernate_prompt.handle_input(buttons, dt) == ConfirmResult::Confirmed {
                // Close the menu without a scene swap; `Game` picks the
                // request up after this frame and fades out first.
                ctx.pending_power = Some(crate::context::PowerAction::Hibernate);
                self.dismissed = true;
            }
            return None;
        }
        let next = match self.menu.handle_input(buttons, ctx.on_vacation) {
            MenuResult::Continue => None,
            MenuResult::Closed => {
                self.dismissed = true;
                None
            }
            MenuResult::Action(Go(id)) => Some(id),
            MenuResult::Action(MenuAction::Store(section)) => {
                ctx.store_section = section;
                Some(SceneId::Store)
            }
            #[cfg(deep_wake)]
            MenuResult::Action(MenuAction::Hibernate) => {
                ask_hibernate(&mut self.hibernate_prompt, ctx.on_vacation);
                None
            }
        };
        self.update_battery(ctx, dt);
        next
    }

    fn draw(&self, _ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        #[cfg(deep_wake)]
        if self.hibernate_prompt.is_open() {
            self.hibernate_prompt.draw(renderer);
            return;
        }
        self.menu.draw(renderer);
        #[cfg(all(deep_wake, battery_adc))]
        self.draw_battery(renderer);
    }
}
