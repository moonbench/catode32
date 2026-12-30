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

const END_VAC: Option<&'static str> = Some(t!("End vacation?"));

const LOCATIONS: &[MenuItem<MenuAction>] = &[
    MenuItem { label: t!("Living Room"), icon: Some(icons::HOUSE), submenu: None, action: Some(Go(SceneId::Inside)),    confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Bedroom"),     icon: Some(icons::HOUSE), submenu: None, action: Some(Go(SceneId::Bedroom)),   confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Kitchen"),     icon: Some(icons::MEAL),  submenu: None, action: Some(Go(SceneId::Kitchen)),   confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Bathroom"),    icon: Some(icons::CLEANLINESS), submenu: None, action: Some(Go(SceneId::Bathroom)), confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Study"),       icon: Some(icons::HOUSE), submenu: None, action: Some(Go(SceneId::Study)),     confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Outside"),     icon: Some(icons::SUN),   submenu: None, action: Some(Go(SceneId::Outside)),   confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Treehouse"),   icon: Some(icons::TREES), submenu: None, action: Some(Go(SceneId::Treehouse)), confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Garage"),      icon: Some(icons::GARAGE), submenu: None, action: Some(Go(SceneId::Garage)),    confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Vacations..."), icon: Some(icons::SUN),  submenu: None, action: Some(MenuAction::Store(Some(StoreSection::Trips))), confirm: None, confirm_on_vacation: None },
];

const MINIGAMES: &[MenuItem<MenuAction>] = &[
    MenuItem { label: t!("Zoomies"),   icon: Some(icons::ZOOMIES),    submenu: None, action: Some(Go(SceneId::Zoomies)),    confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Hunter"),    icon: Some(icons::PLATFORMER), submenu: None, action: Some(Go(SceneId::Platformer)), confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Snake"),     icon: Some(icons::SNAKE),      submenu: None, action: Some(Go(SceneId::Snake)),      confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Breakout"),  icon: Some(icons::BREAKOUT),   submenu: None, action: Some(Go(SceneId::Breakout)),   confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Paw Pong"),  icon: Some(icons::PAW_PONG),   submenu: None, action: Some(Go(SceneId::PawPong)),    confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Pest Control"), icon: Some(icons::PEST_CONTROL), submenu: None, action: Some(Go(SceneId::PestControl)), confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Meowteor"),  icon: Some(icons::MEOWTEOR),   submenu: None, action: Some(Go(SceneId::Meowteor)),   confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Herding"),   icon: Some(icons::HERDING),    submenu: None, action: Some(Go(SceneId::Herding)),    confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Lucky Landing"), icon: Some(icons::LUCKY_LANDING), submenu: None, action: Some(Go(SceneId::LuckyLanding)), confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Balancing Act"), icon: Some(icons::BALANCING_ACT), submenu: None, action: Some(Go(SceneId::BalancingAct)), confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Cat Tree"),  icon: Some(icons::CAT_TREE),   submenu: None, action: Some(Go(SceneId::CatTree)),    confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Treat Toss"), icon: Some(icons::TREAT_TOSS), submenu: None, action: Some(Go(SceneId::TreatToss)), confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Mini Golf"), icon: Some(icons::MINI_GOLF),  submenu: None, action: Some(Go(SceneId::MiniGolf)),   confirm: None, confirm_on_vacation: END_VAC },
    // Untranslated, like the other game names: t!("Scratch") is the verb.
    MenuItem { label: "Scratch",       icon: Some(icons::SCRATCH),    submenu: None, action: Some(Go(SceneId::Scratch)),    confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("TicTacToe"), icon: Some(icons::TICTACTOE),  submenu: None, action: Some(Go(SceneId::TicTacToe)),  confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Reversi"),   icon: Some(icons::REVERSI),    submenu: None, action: Some(Go(SceneId::Reversi)),    confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Hide & Seek"), icon: Some(icons::HIDE_SEEK), submenu: None, action: Some(Go(SceneId::HideSeek)), confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Purrimeter"), icon: Some(icons::PURRIMETER), submenu: None, action: Some(Go(SceneId::Purrimeter)), confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Memory"),    icon: Some(icons::MEMORY),     submenu: None, action: Some(Go(SceneId::Memory)),     confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Maze"),      icon: Some(icons::MAZE),       submenu: None, action: Some(Go(SceneId::Maze)),       confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Lights Out"), icon: Some(icons::POWER),     submenu: None, action: Some(Go(SceneId::LightsOut)),  confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Meowltiply"), icon: Some(icons::MEOWLTIPLY), submenu: None, action: Some(Go(SceneId::Meowltiply)), confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Pipes"),     icon: Some(icons::PLUMBING),   submenu: None, action: Some(Go(SceneId::Pipes)),      confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Sunny Spot"), icon: Some(icons::SUN),       submenu: None, action: Some(Go(SceneId::SunnySpot)),  confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Boxed In"),  icon: Some(icons::BOXED_IN),   submenu: None, action: Some(Go(SceneId::BoxedIn)),    confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Laser Bounce"), icon: Some(icons::LASER_BOUNCE), submenu: None, action: Some(Go(SceneId::LaserBounce)), confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Yarnball"),  icon: Some(icons::YARNBALL),   submenu: None, action: Some(Go(SceneId::Yarnball)),   confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Sleeping Dogs"), icon: Some(icons::SLEEPING_DOGS), submenu: None, action: Some(Go(SceneId::SleepingDogs)), confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Hanjie"),    icon: Some(icons::HANJIE),     submenu: None, action: Some(Go(SceneId::Hanjie)),     confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Sudokat"),   icon: Some(icons::SUDOKAT),    submenu: None, action: Some(Go(SceneId::Sudokat)),    confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Game of Life"), icon: Some(icons::LIFE), submenu: None, action: Some(Go(SceneId::Life)), confirm: None, confirm_on_vacation: END_VAC },
];

/// Every minigame's menu icon (the crystal ball shows one as a game to
/// play together).
pub(crate) fn minigame_icons() -> impl Iterator<Item = &'static [u8]> {
    MINIGAMES.iter().filter_map(|m| m.icon)
}

const TOOLS: &[MenuItem<MenuAction>] = &[
    MenuItem { label: t!("Calculator"),    icon: Some(icons::CALCULATOR), submenu: None, action: Some(Go(SceneId::Calculator)),   confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Unit Converter"), icon: Some(icons::CONVERT),  submenu: None, action: Some(Go(SceneId::Converter)),    confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Timer"),         icon: Some(icons::TIMER),      submenu: None, action: Some(Go(SceneId::Timer)),        confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Pomodoro"),      icon: Some(icons::TOMATO),     submenu: None, action: Some(Go(SceneId::Pomodoro)),     confirm: None, confirm_on_vacation: END_VAC },
   #[cfg(rgb_led)]
    MenuItem { label: t!("Flashlight"),    icon: Some(icons::FLASHLIGHT), submenu: None, action: Some(Go(SceneId::Flashlight)),   confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Dice"),          icon: Some(icons::DICE),       submenu: None, action: Some(Go(SceneId::Dice)),         confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Metronome"),     icon: Some(icons::METRONOME),  submenu: None, action: Some(Go(SceneId::Metronome)),    confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Breathe"),       icon: Some(icons::BREATHE),    submenu: None, action: Some(Go(SceneId::Breathe)),      confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Lucky Numbers"), icon: Some(icons::CLOVER),     submenu: None, action: Some(Go(SceneId::LuckyNumbers)), confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Magic 8 Ball"),  icon: Some(icons::EIGHTBALL),  submenu: None, action: Some(Go(SceneId::EightBall)),    confirm: None, confirm_on_vacation: END_VAC },
    MenuItem { label: t!("Morse Code"),    icon: Some(icons::MORSE),      submenu: None, action: Some(Go(SceneId::Morse)),        confirm: None, confirm_on_vacation: END_VAC },
    #[cfg(feature = "ble")]
    MenuItem { label: t!("Remote"),        icon: Some(icons::BLUETOOTH),  submenu: None, action: Some(Go(SceneId::Remote)),       confirm: None, confirm_on_vacation: END_VAC },
    #[cfg(feature = "wifi")]
    MenuItem { label: t!("WiFi Scanner"),  icon: Some(icons::WIFI),       submenu: None, action: Some(Go(SceneId::WifiScanner)),  confirm: None, confirm_on_vacation: END_VAC },
];

#[cfg(debug_menu)]
const VACATIONS: &[MenuItem<MenuAction>] = &[
    MenuItem { label: t!("Park"),     icon: Some(icons::TREES), submenu: None, action: Some(Go(SceneId::VacationPark)),     confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Forest"),   icon: Some(icons::TREES), submenu: None, action: Some(Go(SceneId::VacationForest)),   confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Aquarium"), icon: Some(icons::FISH),  submenu: None, action: Some(Go(SceneId::VacationAquarium)), confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Beach"),    icon: Some(icons::SUN),   submenu: None, action: Some(Go(SceneId::VacationBeach)),    confirm: None, confirm_on_vacation: None },
];

#[cfg(all(debug_menu, feature = "ble"))]
const WIRELESS: &[MenuItem<MenuAction>] = &[
    #[cfg(feature = "wifi")]
    MenuItem { label: t!("Wifi"),    icon: Some(icons::WIFI),      submenu: None, action: Some(Go(SceneId::DebugWifi)),   confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Social link"), icon: Some(icons::BLUETOOTH), submenu: None, action: Some(Go(SceneId::DebugSocial)), confirm: None, confirm_on_vacation: None },
];

#[cfg(debug_menu)]
const DEBUG: &[MenuItem<MenuAction>] = &[
    MenuItem { label: t!("Environment"), icon: Some(icons::SUN),    submenu: None,             action: Some(Go(SceneId::DebugEnv)),       confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Poses"),       icon: Some(icons::CAT),    submenu: None,             action: Some(Go(SceneId::PoseViewer)),     confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Behaviors"),   icon: Some(icons::CAT),    submenu: None,             action: Some(Go(SceneId::DebugBehaviors)), confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Stats"),       icon: Some(icons::CAT),    submenu: None,             action: Some(Go(SceneId::DebugStats)),     confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Plants"),      icon: Some(icons::TREES),  submenu: None,             action: Some(Go(SceneId::DebugPlants)),    confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Vacations"),   icon: Some(icons::SUN),    submenu: Some(VACATIONS),  action: None,                          confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Time Speed"),  icon: Some(icons::WRENCH), submenu: None,             action: Some(Go(SceneId::DebugTime)),      confirm: None, confirm_on_vacation: None },
    #[cfg(rgb_led)]
    MenuItem { label: t!("RGB LED"),     icon: Some(icons::WRENCH), submenu: None,             action: Some(Go(SceneId::DebugLed)),       confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Power"),       icon: Some(icons::POWER),  submenu: None,             action: Some(Go(SceneId::DebugPower)),     confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Hardware test"), icon: Some(icons::WRENCH), submenu: None,           action: Some(Go(SceneId::DebugHwTest)),    confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Context"), icon: Some(icons::WRENCH), submenu: None,             action: Some(Go(SceneId::DebugContext)),   confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Spirit"),      icon: Some(icons::CAT),    submenu: None,             action: Some(Go(SceneId::DebugSpirit)),    confirm: None, confirm_on_vacation: None },
    #[cfg(feature = "ble")]
    MenuItem { label: t!("Wireless"),    icon: Some(icons::WIFI),   submenu: Some(WIRELESS),   action: None,                          confirm: None, confirm_on_vacation: None },
];

// Only on boards where a button can wake the chip from deep sleep (see
// `deep_wake` in `build.rs`); never on desktop.
#[cfg(deep_wake)]
const POWER: &[MenuItem<MenuAction>] = &[
    MenuItem { label: t!("Hibernate"), icon: Some(icons::POWER), submenu: None, action: Some(MenuAction::Hibernate), confirm: None, confirm_on_vacation: None },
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
    MenuItem { label: t!("Pet stats"),  icon: Some(icons::STATS),     submenu: None,             action: Some(Go(SceneId::Stats)),          confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Locations"),  icon: Some(icons::HOUSE),     submenu: Some(LOCATIONS),  action: None,                          confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Games"),      icon: Some(icons::MINIGAMES), submenu: Some(MINIGAMES),  action: None,                          confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Store"),      icon: Some(icons::STORE),     submenu: None,             action: Some(MenuAction::Store(None)),    confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Vet"),        icon: Some(icons::PILL),      submenu: None,             action: Some(Go(SceneId::Vet)),            confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Pet info"),   icon: Some(icons::CAT),       submenu: None,             action: Some(Go(SceneId::PetInfo)),        confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Forecast"),   icon: Some(icons::SUN),       submenu: None,             action: Some(Go(SceneId::Forecast)),       confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Tools"),      icon: Some(icons::TOOLS),     submenu: Some(TOOLS),      action: None,                          confirm: None, confirm_on_vacation: None },
    #[cfg(feature = "ble")]
    MenuItem { label: t!("Social"),     icon: Some(icons::CAT),       submenu: None,             action: Some(Go(SceneId::Social)),         confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Credits"),    icon: Some(icons::CREDITS),   submenu: None,             action: Some(Go(SceneId::Credits)),        confirm: None, confirm_on_vacation: None },
    #[cfg(deep_wake)]
    MenuItem { label: t!("Power"),      icon: Some(icons::POWER),     submenu: Some(POWER),      action: None,                          confirm: None, confirm_on_vacation: None },
    #[cfg(debug_menu)]
    MenuItem { label: t!("Debug"),      icon: Some(icons::WRENCH),    submenu: Some(DEBUG),      action: None,                          confirm: None, confirm_on_vacation: None },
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
