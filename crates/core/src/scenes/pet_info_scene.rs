//! Pet info, a scrollable biography page: who the pet is. How the pet is
//! doing (health, mood, diet) is the vet's checkup report, and renaming is
//! at the vet too.

use core::fmt::Write;

use embedded_graphics::prelude::Point;
use heapless::{String, Vec};
use crate::t;

use crate::{
    assets::character::{PoseId, ALL_POSES},
    context::{FavWeather, FoodItem, GameContext, ToyVariant},
    input::{Button, Buttons},
    pet_seed::{PetGender, Temperament},
    render::{Renderer, SpriteOpts},
    scene::{Scene, SceneId},
    ui::text_page::{wrap_intro, TextPage, CHAR_W, FULL_CPL},
};

pub struct PetInfoScene {
    portrait_poses: Vec<PoseId, 80>,
    portrait: Option<PoseId>,
    page: TextPage,
    /// x offset for lines that sit beside the headshot.
    narrow_x: i32,
    /// How many leading lines use `narrow_x`.
    narrow_lines: usize,
}

impl PetInfoScene {
    pub fn new() -> Self {
        Self {
            portrait_poses: Vec::new(),
            portrait: None,
            page: TextPage::new(),
            narrow_x: 0,
            narrow_lines: 0,
        }
    }

    fn build_portrait_poses(out: &mut Vec<PoseId, 80>) {
        out.clear();
        for &id in ALL_POSES {
            let name = id.name();
            // No portraits of a frightened cat (and leaving the arch out keeps
            // older cats' portraits, chosen by index, as they were). The
            // wrapped-tail sits are left out for the same reason.
            if name.starts_with("costume_sitting.")
                || name.starts_with("sitting_back.")
                || name.starts_with("arch.")
                || name.ends_with("_wrapped")
            {
                continue;
            }
            if id.data().eyes.is_some() {
                let _ = out.push(id);
            }
        }
    }

    fn build_content(&mut self, ctx: &GameContext) {
        self.page.clear();
        if self.portrait_poses.is_empty() {
            return;
        }

        // Choose portrait pose from the stored seed.
        let portrait_idx = ((ctx.pet_seed >> 40) as usize) % self.portrait_poses.len();
        let pose_id = self.portrait_poses[portrait_idx];
        self.portrait = Some(pose_id);
        let pose = pose_id.data();
        let head_w = pose.head.sprite.width as i32;
        let head_h = pose.head.sprite.height as i32;
        self.narrow_lines = ((head_h + 7) / 8) as usize;
        self.narrow_x = head_w + 6;
        let narrow_cpl = (((128 - self.narrow_x - 3) / CHAR_W) as usize).max(1);

        let p = PetGender::pronouns(ctx.pet_gender);
        let (she, her_cap) = (p.she, p.her_cap);

        // Intro paragraph 1, floated beside headshot.
        let name = if ctx.pet_name.is_empty() {
            "?"
        } else {
            ctx.pet_name.as_str()
        };
        let days = ctx.day_number;
        let temper = current_temperament(ctx);
        let sign_lower: String<24> = match ctx.star_sign {
            Some(s) => to_lower(s.label()),
            None => {
                let mut q: String<24> = String::new();
                let _ = q.push('?');
                q
            }
        };

        let mut days_buf: String<8> = String::new();
        let _ = write!(&mut days_buf, "{}", days);
        let mut intro1: String<96> = String::new();
        substitute(
            &mut intro1,
            t!("{name} is a {days} day old {gnoun}."),
            &[("name", name), ("days", days_buf.as_str()), ("gnoun", p.noun)],
        );
        wrap_intro(
            &mut self.page.lines,
            intro1.as_str(),
            narrow_cpl,
            FULL_CPL,
            self.narrow_lines,
        );
        self.page.push_blank();

        let temper_lower: String<24> = to_lower(temper.label());
        let mut intro2: String<64> = String::new();
        substitute(
            &mut intro2,
            t!("{she} is a {temper} {sign}."),
            &[("she", she), ("temper", temper_lower.as_str()), ("sign", sign_lower.as_str())],
        );
        self.page.push_paragraph(intro2.as_str());

        // Body paragraphs. Each label is translated then lowercased so it
        // reads naturally embedded in a sentence (e.g. "favorite meal is
        // kibble").
        let meal: String<24> = to_lower(food_label(ctx.fav_meal));
        let snack: String<24> = to_lower(food_label(ctx.fav_snack));
        let toy: String<24> = to_lower(toy_label(ctx.fav_toy));
        let room: String<24> = to_lower(location_label(ctx.fav_location));
        let weather = weather_label(ctx.fav_weather);

        let mut buf: String<96> = String::new();

        substitute(
            &mut buf,
            t!("{Her} favorite meal is {meal}, and {her} favorite snack is {snack}."),
            &[
                ("Her", her_cap),
                ("meal", meal.as_str()),
                ("her", p.her.as_str()),
                ("snack", snack.as_str()),
            ],
        );
        self.page.push_paragraph(buf.as_str());
        buf.clear();

        substitute(
            &mut buf,
            t!("{She} loves to hang out in the {room}, and {she_l} really enjoys {weather} days."),
            &[
                ("She", she),
                ("room", room.as_str()),
                ("she_l", p.she_l.as_str()),
                ("weather", weather),
            ],
        );
        self.page.push_paragraph(buf.as_str());
        buf.clear();

        substitute(
            &mut buf,
            t!("Of all the toys, {she_l} loves to play with the {toy} the most."),
            &[("she_l", p.she_l.as_str()), ("toy", toy.as_str())],
        );
        self.page.push_paragraph(buf.as_str());
        buf.clear();

        // Familiar location.
        if ctx.in_familiar_location {
            substitute(&mut buf, t!("{she} feels at home here."), &[("she", she)]);
            self.page.push_paragraph(buf.as_str());
            buf.clear();
        }

        // How the pet is doing lives in the vet's checkup now.
        substitute(
            &mut buf,
            t!("To see how {she_l}'s doing, visit the vet for a checkup."),
            &[("she_l", p.she_l.as_str())],
        );
        self.page.push_paragraph(buf.as_str());

        self.page.finish();
    }

    fn draw_portrait(&self, renderer: &mut Renderer) {
        // Headshot floats with scroll for the first `narrow_lines` rows.
        let Some(pose_id) = self.portrait else { return };
        let scroll = self.page.scroll();
        if scroll >= self.narrow_lines {
            return;
        }
        let y = -(scroll as i32) * 8;
        let pose = pose_id.data();
        renderer.draw_sprite(&pose.head.sprite, Point::new(0, y), SpriteOpts::default());
        if let Some(eyes) = pose.eyes {
            let ex = pose.head.eye_x as i32 - eyes.anchor_x as i32;
            let ey = y + pose.head.eye_y as i32 - eyes.anchor_y as i32;
            renderer.draw_sprite(&eyes.sprite, Point::new(ex, ey), SpriteOpts::default());
        }
    }
}

impl Scene for PetInfoScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        Self::build_portrait_poses(&mut self.portrait_poses);
        self.build_content(ctx);
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        dt: f32,
    ) -> Option<SceneId> {
        if buttons.was_just_pressed(Button::B) {
            return Some(ctx.last_main_scene);
        }
        self.page.handle_scroll(buttons, dt);
        None
    }

    fn draw(&self, _ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        self.draw_portrait(renderer);
        self.page.draw(renderer, self.narrow_lines, self.narrow_x);
    }
}

// ----------------------------------------------------------------------
// Helpers
// ----------------------------------------------------------------------

use crate::i18n::{substitute, to_lower};

/// Returns the dominant trait index (0..5) based on the live trait values.
fn current_temperament(ctx: &GameContext) -> Temperament {
    let values = [
        ctx.courage,
        ctx.loyalty,
        100.0 - ctx.manners, // mischief
        ctx.curiosity,
        ctx.sociability,
    ];
    let mut best = 0usize;
    let mut best_v = values[0];
    for (i, v) in values.iter().enumerate().skip(1) {
        if *v > best_v {
            best_v = *v;
            best = i;
        }
    }
    Temperament::from_dominant_index(best)
}

// ----------------------------------------------------------------------
// Display labels — return the translated label as-is. Callers lowercase
// at the use-site so embedded forms ("favorite meal is kibble") work in
// languages whose translated label differs in form from the source key.
// ----------------------------------------------------------------------

fn food_label(item: Option<FoodItem>) -> &'static str {
    match item {
        None => "?",
        Some(i) => i.label(),
    }
}

fn toy_label(toy: Option<ToyVariant>) -> &'static str {
    match toy {
        None => "?",
        Some(t) => t.label(),
    }
}

fn location_label(loc: Option<SceneId>) -> &'static str {
    match loc {
        Some(SceneId::Inside) => t!("Living Room"),
        Some(SceneId::Bedroom) => t!("Bedroom"),
        Some(SceneId::Kitchen) => t!("Kitchen"),
        Some(SceneId::Outside) => t!("Outside"),
        Some(SceneId::Treehouse) => t!("Treehouse"),
        Some(SceneId::Garage) => t!("Garage"),
        _ => "?",
    }
}

fn weather_label(w: Option<FavWeather>) -> &'static str {
    match w {
        None => "?",
        Some(FavWeather::Sunny) => t!("sunny"),
        Some(FavWeather::Rainy) => t!("rainy"),
        Some(FavWeather::Snowy) => t!("snowy"),
        Some(FavWeather::Overcast) => t!("cloudy"),
    }
}
