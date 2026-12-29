//! The vet: health care and paperwork for the pet, laid out like the store
//! (menu on the left, the building on the right). Checkups (see
//! `checkup`), medicine, the vaccine, grooming and training, and renaming.

use core::fmt::Write as _;

use embedded_graphics::prelude::{Point, Size};
use heapless::String;

use crate::{
    assets::vet as art,
    care_memory::CareKind,
    checkup,
    context::{GameContext, StatId, PET_NAME_MAX},
    i18n::substitute,
    input::{Button, Buttons},
    render::{Renderer, SpriteOpts},
    reward::Reward,
    scene::{Scene, SceneId},
    t,
    ui::{
        confirm::{Confirm, ConfirmResult},
        keyboard::{Charset, OnScreenKeyboard},
        menu::{Menu, MenuItem, MenuResult},
        popup::Popup,
        text_page::TextPage,
    },
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ServiceKind {
    Groom,
    Train,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VetAction {
    Checkup(u8),
    BuyMedicine(u8),
    BuyVaccine(u8),
    Service(ServiceKind, u8),
    Rename(u8),
    /// The genome lab: free to look at.
    Genome,
    Leave,
}

/// The day's first checkup, the one that gives its boost. Reading the
/// report again later that day is free.
pub const CHECKUP_COST: u8 = 5;
pub const MEDICINE_COST: u8 = 50;
pub const VACCINE_COST: u8 = 75;
pub const GROOM_COST: u8 = 50;
pub const TRAIN_COST: u8 = 100;
pub const RENAME_COST: u8 = 100;

/// Game days a vaccine protects for.
pub const VACCINE_DAYS: u32 = 14;
/// Cleanliness a full-price groom gives a pet not groomed lately.
const GROOM_CLEAN: f32 = 40.0;
/// A pet this clean is turned away from grooming, free of charge.
pub const GROOM_CLEAN_ENOUGH: f32 = 90.0;

const MENU_WIDTH: i32 = 60;
/// Left edge of the building art, which runs to the screen's right edge.
const ART_X: i32 = 57;

const SERVICES: &[MenuItem<VetAction>] = &[
    MenuItem {
        label: t!("Groom"),
        icon: None,
        submenu: None,
        action: Some(VetAction::Service(ServiceKind::Groom, GROOM_COST)),
        confirm: None,
        confirm_on_vacation: None,
    },
    MenuItem {
        label: t!("Train"),
        icon: None,
        submenu: None,
        action: Some(VetAction::Service(ServiceKind::Train, TRAIN_COST)),
        confirm: None,
        confirm_on_vacation: None,
    },
];

const ROOT: &[MenuItem<VetAction>] = &[
    MenuItem { label: t!("Checkup"), icon: None, submenu: None, action: Some(VetAction::Checkup(CHECKUP_COST)), confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("store_medicine"), icon: None, submenu: None, action: Some(VetAction::BuyMedicine(MEDICINE_COST)), confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Vaccine"), icon: None, submenu: None, action: Some(VetAction::BuyVaccine(VACCINE_COST)), confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Service"), icon: None, submenu: Some(SERVICES), action: None, confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Genome"), icon: None, submenu: None, action: Some(VetAction::Genome), confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Rename"), icon: None, submenu: None, action: Some(VetAction::Rename(RENAME_COST)), confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("Exit"), icon: None, submenu: None, action: Some(VetAction::Leave), confirm: None, confirm_on_vacation: None },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Menu,
    /// Reading the checkup report.
    Report,
    /// Typing a new name.
    Naming,
}

pub struct VetScene {
    mode: Mode,
    menu: Menu<VetAction>,
    popup: Popup,
    popup_active: bool,
    confirm: Confirm,
    pending_action: Option<VetAction>,
    /// The typed name waiting on the rename confirm.
    pending_name: String<PET_NAME_MAX>,
    page: TextPage,
    keyboard: OnScreenKeyboard,
}

impl VetScene {
    pub fn new() -> Self {
        Self {
            mode: Mode::Menu,
            menu: Menu::with_width(ROOT, MENU_WIDTH, MENU_WIDTH),
            popup: Popup::new(14, 20, 100, 24),
            popup_active: false,
            confirm: Confirm::new(),
            pending_action: None,
            pending_name: String::new(),
            page: TextPage::new(),
            keyboard: OnScreenKeyboard::new(Charset::Full, PET_NAME_MAX),
        }
    }

    fn set_popup(&mut self, text: &str) {
        self.popup.set_text(text, true, true);
        self.popup.fit_height(24, 32);
        self.popup_active = true;
    }

    fn set_popup_with_item(&mut self, template: &str, item: &str) {
        let mut buf: String<48> = String::new();
        substitute(&mut buf, template, &[("item", item)]);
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

    /// Why `action` can't be had right now, if it can't. Checked before
    /// asking to confirm, so nothing is charged for it.
    fn refusal(ctx: &GameContext, action: VetAction) -> Option<&'static str> {
        match action {
            VetAction::BuyVaccine(_) if ctx.vaccinated() => Some(t!("Already vaccinated!")),
            VetAction::Service(ServiceKind::Groom, _) if ctx.cleanliness >= GROOM_CLEAN_ENOUGH => {
                Some(t!("Already squeaky clean!"))
            }
            VetAction::Rename(cost) if ctx.coins < cost as i32 => Some(t!("Can't afford!")),
            _ => None,
        }
    }

    fn confirm_text(&self, action: VetAction) -> String<48> {
        let mut buf: String<48> = String::new();
        let (template, item, cost) = match action {
            VetAction::Checkup(cost) => (t!("{item}: {cost}c"), t!("Checkup"), cost),
            VetAction::BuyMedicine(cost) => (t!("{item}: {cost}c"), t!("Medicine"), cost),
            VetAction::BuyVaccine(cost) => (t!("{item}: {cost}c"), t!("Vaccine"), cost),
            VetAction::Service(kind, cost) => (t!("{item}: {cost}c"), service_label(kind), cost),
            VetAction::Rename(cost) => (t!("Rename to {item}: {cost}c"), self.pending_name.as_str(), cost),
            VetAction::Leave | VetAction::Genome => return buf,
        };
        let mut cost_b: String<8> = String::new();
        let _ = write!(cost_b, "{}", cost);
        substitute(&mut buf, template, &[("item", item), ("cost", cost_b.as_str())]);
        buf
    }

    fn ask(&mut self, action: VetAction) {
        let text = self.confirm_text(action);
        self.pending_action = Some(action);
        self.confirm.open(text.as_str());
    }

    /// A menu row was picked.
    fn pick(&mut self, ctx: &mut GameContext, action: VetAction) -> Option<SceneId> {
        if let Some(msg) = Self::refusal(ctx, action) {
            self.set_popup(msg);
            return None;
        }
        match action {
            VetAction::Leave => return Some(ctx.last_main_scene),
            VetAction::Genome => return Some(SceneId::Genome),
            // Today's checkup is paid for: read the report again for free.
            VetAction::Checkup(_) if !checkup::due(ctx) => self.show_report(ctx, false),
            // Pay once there's a new name to pay for.
            VetAction::Rename(_) => {
                self.keyboard.open(ctx.pet_name.as_str());
                self.mode = Mode::Naming;
            }
            _ => self.ask(action),
        }
        None
    }

    fn show_report(&mut self, ctx: &GameContext, boosted: bool) {
        checkup::build_report(&mut self.page, ctx, boosted);
        self.mode = Mode::Report;
    }

    /// A typed name was submitted: ask to pay for it if it's a new one.
    fn submit_name(&mut self, ctx: &GameContext, typed: &str) {
        self.mode = Mode::Menu;
        let name = typed.trim();
        if name.is_empty() || name == ctx.pet_name.as_str() {
            return;
        }
        self.pending_name.clear();
        for c in name.chars().take(PET_NAME_MAX) {
            if self.pending_name.push(c).is_err() {
                break;
            }
        }
        self.ask(VetAction::Rename(RENAME_COST));
    }

    /// Run a confirmed purchase.
    fn buy(&mut self, ctx: &mut GameContext, action: VetAction) {
        let cost = match action {
            VetAction::Checkup(c)
            | VetAction::BuyMedicine(c)
            | VetAction::BuyVaccine(c)
            | VetAction::Service(_, c)
            | VetAction::Rename(c) => c,
            VetAction::Leave | VetAction::Genome => return,
        };
        if !Self::try_spend(ctx, cost) {
            log!(Store, "vet, {:?}: can't afford it ({} coins)", action, ctx.coins);
            self.set_popup(t!("Can't afford!"));
            return;
        }
        log!(Store, "vet, {:?}: paid {} coins, {} left", action, cost, ctx.coins);
        match action {
            VetAction::Checkup(_) => {
                let boosted = checkup::give(ctx);
                self.show_report(ctx, boosted);
            }
            VetAction::BuyMedicine(_) => {
                ctx.medicine = ctx.medicine.saturating_add(1);
                self.set_popup_with_item(t!("{item} bought!"), t!("Medicine"));
            }
            VetAction::BuyVaccine(_) => {
                ctx.vaccine_until_day = ctx.day_number + VACCINE_DAYS;
                self.set_popup(t!("Vaccine given!"));
            }
            VetAction::Service(kind, _) => {
                service_reward(kind, ctx).apply_as(ctx, service_care_kind(kind));
                match kind {
                    ServiceKind::Groom => self.set_popup(t!("A luxurious spa day!")),
                    ServiceKind::Train => self.set_popup(t!("Professional training done!")),
                }
            }
            VetAction::Rename(_) => {
                ctx.pet_name.clear();
                let _ = ctx.pet_name.push_str(self.pending_name.as_str());
                let mut buf: String<48> = String::new();
                substitute(&mut buf, t!("Hello, {name}!"), &[("name", ctx.pet_name.as_str())]);
                self.set_popup(buf.as_str());
            }
            VetAction::Leave | VetAction::Genome => {}
        }
    }

    /// The vet building, right of the menu. Coordinates are relative to
    /// `ART_X`.
    fn draw_vet_art(&self, r: &mut Renderer) {
        use crate::assets::{plants::GRASS_THRIVING, store::{SHINGLE1, SHINGLE1_H, SHINGLE1_W}};

        let at = |x: i32, y: i32| Point::new(ART_X + x, y);
        // Set bits draw black: lettering cut out of a filled bar, or a mask
        // clearing the space behind a sprite.
        let knockout = SpriteOpts { invert: true, transparent: true, transparent_color: true, ..Default::default() };
        let plain = SpriteOpts::default();
        let rect = |r: &mut Renderer, x: i32, y: i32, w: u32, h: u32| r.draw_rect(at(x, y), Size::new(w, h), true);
        let line = |r: &mut Renderer, x0: i32, y0: i32, x1: i32, y1: i32| r.draw_line(at(x0, y0), at(x1, y1));
        let dots = |r: &mut Renderer, x: i32, y: i32| r.draw_sprite_raw(art::DOTTED, art::DOTTED_W, art::DOTTED_H, at(x, y), plain);

        // Roof.
        for i in 0..7 {
            r.draw_sprite_raw(SHINGLE1, SHINGLE1_W, SHINGLE1_H, at(16 + i * 9, -1), plain);
        }

        // Cross sign, hung in front of the roof.
        r.draw_sprite_raw(art::SIGN_MASK, art::SIGN_MASK_W, art::SIGN_MASK_H, at(5, 0), knockout);
        r.draw_sprite_raw(art::SIGN, art::SIGN_W, art::SIGN_H, at(5, 0), plain);

        // Name board.
        line(r, 27, 5, 70, 5);
        line(r, 28, 7, 29, 7);
        r.draw_pixel(at(29, 8), true);
        rect(r, 30, 7, 41, 9);
        r.draw_sprite_raw(art::TEXT, art::TEXT_W, art::TEXT_H, at(40, 9), knockout);
        r.draw_sprite_raw(art::HEART, art::HEART_W, art::HEART_H, at(58, 8), knockout);
        line(r, 29, 17, 70, 17);
        for i in 0..11 {
            dots(r, 29 + i * 4, 19);
        }
        rect(r, 64, 20, 7, 2);

        // Door.
        r.draw_sprite_raw(art::DOOR_TOP, art::DOOR_TOP_W, art::DOOR_TOP_H, at(26, 20), plain);
        rect(r, 30, 28, 2, 36);
        rect(r, 55, 28, 2, 36);
        line(r, 26, 28, 26, 63);
        line(r, 53, 28, 53, 63);
        line(r, 32, 63, 53, 63);
        line(r, 33, 46, 47, 46);
        rect(r, 48, 43, 4, 7);
        // Glints on the glass.
        for (x0, y0, x1, y1) in [
            (44, 28, 46, 30),
            (43, 31, 46, 34),
            (47, 31, 49, 33),
            (34, 35, 38, 39),
            (47, 35, 50, 38),
            (45, 51, 46, 52),
            (41, 53, 45, 57),
            (47, 53, 51, 57),
            (35, 57, 38, 60),
        ] {
            line(r, x0, y0, x1, y1);
        }

        // Side window.
        rect(r, 58, 28, 2, 8);
        rect(r, 58, 37, 2, 6);
        r.draw_pixel(at(60, 42), true);
        line(r, 64, 24, 70, 24);
        rect(r, 62, 25, 2, 16);
        line(r, 63, 41, 70, 41);
        line(r, 67, 26, 70, 29);
        line(r, 65, 28, 68, 31);
        line(r, 68, 36, 70, 38);

        // Wall left of the door.
        r.draw_sprite_raw(art::WALL1, art::WALL1_W, art::WALL1_H, at(16, 26), plain);
        rect(r, 15, 37, 10, 6);
        for x in [15, 19, 23] {
            dots(r, x, 44);
        }
        dots(r, 18, 45);
        r.draw_pixel(at(18, 45), true);
        r.draw_pixel(at(23, 45), true);
        line(r, 16, 44, 16, 63);
        rect(r, 18, 46, 7, 7);
        rect(r, 16, 53, 9, 8);
        line(r, 19, 63, 24, 63);

        // Wall right of the door.
        for x in [57, 61, 65, 69] {
            dots(r, x, 44);
        }
        for x in [59, 63, 67] {
            dots(r, x, 45);
        }
        line(r, 58, 45, 59, 45);
        rect(r, 58, 46, 13, 15);
        line(r, 58, 63, 62, 63);

        // Grass in front of both walls, each cut out of what's behind it.
        for (x, y) in [(2, 47), (61, 52)] {
            r.draw_sprite_raw(
                art::GRASS_THRIVING_MASK,
                art::GRASS_THRIVING_MASK_W,
                art::GRASS_THRIVING_MASK_H,
                at(x - 1, y - 1),
                knockout,
            );
            r.draw_sprite(&GRASS_THRIVING, at(x, y), plain);
        }
        // The left wall's groove stays dark through the grass, and the right
        // wall's edge shows through the right clump.
        r.draw_line_color(at(17, 44), at(17, 52), false);
        r.draw_pixel(at(70, 52), true);
        line(r, 70, 60, 70, 62);
    }
}

fn service_label(kind: ServiceKind) -> &'static str {
    match kind {
        ServiceKind::Groom => t!("Groom"),
        ServiceKind::Train => t!("Train"),
    }
}

/// What a vet service does for the pet. A groom cleans less the sooner it
/// follows the last grooming (here or at home), as grooming at home does.
pub fn service_reward(kind: ServiceKind, ctx: &GameContext) -> Reward {
    match kind {
        ServiceKind::Groom => Reward::new(&[
            (StatId::Cleanliness, GROOM_CLEAN * ctx.care.freshness(CareKind::Groom)),
            (StatId::Sociability, 8.0),
            (StatId::Courage, 6.0),
        ], 0),
        ServiceKind::Train => Reward::new(&[
            (StatId::Maturity, 5.0),
            (StatId::Sociability, 5.0),
            (StatId::Intelligence, 8.0),
            (StatId::Fitness, 6.0),
            (StatId::Manners, 8.0),
        ], 0),
    }
}

/// The spam guard a vet service counts against: a groom shares grooming's.
pub fn service_care_kind(kind: ServiceKind) -> CareKind {
    match kind {
        ServiceKind::Groom => CareKind::Groom,
        ServiceKind::Train => CareKind::Store,
    }
}

impl Scene for VetScene {
    fn enter(&mut self, _ctx: &mut GameContext) {
        self.mode = Mode::Menu;
        self.menu.reset_to(ROOT);
        self.popup_active = false;
        self.confirm.close();
        self.pending_action = None;
        self.pending_name.clear();
    }

    fn update(&mut self, ctx: &mut GameContext, buttons: &mut Buttons, dt: f32) -> Option<SceneId> {
        match self.mode {
            Mode::Report => {
                if buttons.was_just_pressed(Button::A) || buttons.was_just_pressed(Button::B) {
                    self.mode = Mode::Menu;
                } else {
                    self.page.handle_scroll(buttons, dt);
                }
                return None;
            }
            Mode::Naming => {
                if let Some(typed) = self.keyboard.handle_input(buttons) {
                    self.submit_name(ctx, typed.as_str());
                }
                return None;
            }
            Mode::Menu => {}
        }

        if self.popup_active {
            if buttons.was_just_pressed(Button::A) || buttons.was_just_pressed(Button::B) {
                self.popup_active = false;
            }
            return None;
        }

        if self.confirm.is_open() {
            match self.confirm.handle_input(buttons) {
                ConfirmResult::Pending => {}
                ConfirmResult::Confirmed => {
                    if let Some(action) = self.pending_action.take() {
                        self.buy(ctx, action);
                    }
                }
                ConfirmResult::Cancelled => self.pending_action = None,
            }
            return None;
        }

        match self.menu.handle_input(buttons, false) {
            MenuResult::Continue => None,
            MenuResult::Closed => Some(ctx.last_main_scene),
            MenuResult::Action(action) => self.pick(ctx, action),
        }
    }

    fn draw(&self, _ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        match self.mode {
            Mode::Report => self.page.draw(renderer, 0, 3),
            Mode::Naming => self.keyboard.draw(renderer),
            Mode::Menu => {
                self.draw_vet_art(renderer);
                self.menu.draw(renderer);
                if self.popup_active {
                    self.popup.draw(renderer, false);
                }
                if self.confirm.is_open() {
                    self.confirm.draw(renderer);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::led::Led;

    fn ctx() -> GameContext {
        let mut ctx = GameContext::new(Led::new());
        ctx.pet_seed = 99;
        ctx.coins = 500;
        ctx
    }

    #[test]
    fn rename_charges_only_for_a_new_name() {
        let mut c = ctx();
        let _ = c.pet_name.push_str("Mochi");
        let mut vet = VetScene::new();

        // Same name, or nothing typed: back to the menu, nothing to pay.
        vet.submit_name(&c, "  Mochi ");
        assert!(!vet.confirm.is_open());
        vet.submit_name(&c, "   ");
        assert!(!vet.confirm.is_open());

        // A new name asks first and charges on confirm.
        vet.submit_name(&c, "Biscuit");
        assert!(vet.confirm.is_open());
        let action = vet.pending_action.take().unwrap();
        vet.buy(&mut c, action);
        assert_eq!(c.pet_name.as_str(), "Biscuit");
        assert_eq!(c.coins, 500 - RENAME_COST as i32);
    }

    #[test]
    fn rename_is_refused_up_front_when_broke() {
        let mut c = ctx();
        c.coins = RENAME_COST as i32 - 1;
        let mut vet = VetScene::new();
        vet.pick(&mut c, VetAction::Rename(RENAME_COST));
        assert!(vet.popup_active);
        assert!(vet.mode == Mode::Menu, "the keyboard doesn't open");
    }

    #[test]
    fn vaccine_is_refused_while_it_protects() {
        let mut c = ctx();
        c.day_number = 10;
        let mut vet = VetScene::new();
        vet.buy(&mut c, VetAction::BuyVaccine(VACCINE_COST));
        assert!(c.vaccinated());
        assert_eq!(VetScene::refusal(&c, VetAction::BuyVaccine(VACCINE_COST)), Some(t!("Already vaccinated!")));
        c.day_number = 10 + VACCINE_DAYS;
        assert!(!c.vaccinated());
        assert_eq!(VetScene::refusal(&c, VetAction::BuyVaccine(VACCINE_COST)), None);
    }

    #[test]
    fn checkup_charges_once_a_day_and_rereads_are_free() {
        let mut c = ctx();
        c.day_number = 3;
        let mut vet = VetScene::new();
        let checkup = VetAction::Checkup(CHECKUP_COST);

        vet.pick(&mut c, checkup);
        assert!(vet.confirm.is_open(), "the day's first checkup asks to pay");
        let action = vet.pending_action.take().unwrap();
        vet.confirm.close();
        vet.buy(&mut c, action);
        assert_eq!(c.coins, 500 - CHECKUP_COST as i32);
        assert!(vet.mode == Mode::Report);

        vet.mode = Mode::Menu;
        vet.pick(&mut c, checkup);
        assert!(!vet.confirm.is_open(), "no charge to read it again");
        assert!(vet.mode == Mode::Report);
        assert_eq!(c.coins, 500 - CHECKUP_COST as i32);
    }

    #[test]
    fn checkup_boosts_once_a_day() {
        let mut c = ctx();
        c.day_number = 3;
        assert!(checkup::give(&mut c));
        assert_eq!(c.last_checkup_day, Some(3));
        assert!(!checkup::give(&mut c), "a second checkup the same day gives nothing");
        c.day_number = 4;
        assert!(checkup::give(&mut c));
    }

    #[test]
    fn vaccine_cuts_weather_sickness_but_not_indoors_safety() {
        use crate::{behavior::weather_sick_per_min, time_system::Weather};
        let open = weather_sick_per_min(Weather::Storm, true, false);
        let jabbed = weather_sick_per_min(Weather::Storm, true, true);
        assert!(jabbed > 0.0 && jabbed < open, "{jabbed} vs {open}");
        assert_eq!(weather_sick_per_min(Weather::Storm, false, false), 0.0);
    }

    #[test]
    fn repeat_groom_cleans_less() {
        let mut c = ctx();
        let first = service_reward(ServiceKind::Groom, &c).stats[0].1;
        service_reward(ServiceKind::Groom, &c).apply_as(&mut c, service_care_kind(ServiceKind::Groom));
        let again = service_reward(ServiceKind::Groom, &c).stats[0].1;
        assert!(again < first * 0.5, "{again} vs {first}");
    }
}
