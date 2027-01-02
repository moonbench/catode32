use embedded_graphics::prelude::Point;
use crate::platform::time::Instant;

use crate::t;
use crate::{
    assets::accessories::AccessoryId,
    assets::character::{PoseId, ALL_POSES},
    character::{accessory_layout, draw_pose, drip_point, pose_layout, PoseAnim},
    context::GameContext,
    entities::drips::Drips,
    input::{Button, Buttons},
    render::Renderer,
    scene::{Scene, SceneId},
    ui::menu::{MenuItem, OptionsMenu},
};

const CHAR_X: i32 = 64;
const CHAR_Y: i32 = 60;
const FLOOR_Y: i32 = 60;
const GRID_SPACING: i32 = 8;
const GRID_SPEED: f32 = 16.0;

#[derive(Clone, Copy)]
enum PoseAction {
    Flip,
    Accessory(Option<AccessoryId>),
    /// An index into `WETNESS_LEVELS`.
    Wetness(usize),
}

/// How wet each choice makes the pet.
const WETNESS_LEVELS: [(&str, f32); 4] = [(t!("Dry"), 0.0), (t!("Damp"), 0.15), (t!("Wet"), 0.5), (t!("Soaked"), 1.0)];

const WETNESS_ITEMS: &[MenuItem<PoseAction>] = &[
    MenuItem::new(WETNESS_LEVELS[0].0, PoseAction::Wetness(0)),
    MenuItem::new(WETNESS_LEVELS[1].0, PoseAction::Wetness(1)),
    MenuItem::new(WETNESS_LEVELS[2].0, PoseAction::Wetness(2)),
    MenuItem::new(WETNESS_LEVELS[3].0, PoseAction::Wetness(3)),
];

/// One row per entry in `ALL_ACCESSORIES`, plus None.
const ACCESSORY_ITEMS: &[MenuItem<PoseAction>] = &[
    MenuItem::new(t!("None"), PoseAction::Accessory(None)),
    MenuItem::new(t!("Bowtie"), PoseAction::Accessory(Some(AccessoryId::Bowtie))),
    MenuItem::new(t!("Hairbow"), PoseAction::Accessory(Some(AccessoryId::Hairbow))),
    MenuItem::new(t!("Fancy bowtie"), PoseAction::Accessory(Some(AccessoryId::FancyBowtie))),
    MenuItem::new(t!("Fancy hairbow"), PoseAction::Accessory(Some(AccessoryId::FancyHairbow))),
    MenuItem::new(t!("Clover"), PoseAction::Accessory(Some(AccessoryId::Clover))),
    MenuItem::new(t!("Flower"), PoseAction::Accessory(Some(AccessoryId::Flower))),
    MenuItem::new(t!("Headband"), PoseAction::Accessory(Some(AccessoryId::Headband))),
    MenuItem::new(t!("Collar"), PoseAction::Accessory(Some(AccessoryId::Collar))),
    MenuItem::new(t!("Collar + tag"), PoseAction::Accessory(Some(AccessoryId::CollarTag))),
    MenuItem::new(t!("Collar + bell"), PoseAction::Accessory(Some(AccessoryId::CollarBell))),
    MenuItem::new(t!("Bandana"), PoseAction::Accessory(Some(AccessoryId::Bandana))),
    MenuItem::new(t!("Scarf"), PoseAction::Accessory(Some(AccessoryId::Scarf))),
    MenuItem::new(t!("Cape"), PoseAction::Accessory(Some(AccessoryId::Cape))),
    MenuItem::new(t!("Visor"), PoseAction::Accessory(Some(AccessoryId::Visor))),
    MenuItem::new(t!("Tie"), PoseAction::Accessory(Some(AccessoryId::Tie))),
];

const OPTIONS_ITEMS: &[MenuItem<PoseAction>] = &[
    MenuItem::new(t!("Flip pet"), PoseAction::Flip),
    MenuItem::submenu(t!("Accessory"), ACCESSORY_ITEMS),
    MenuItem::submenu(t!("Wetness"), WETNESS_ITEMS),
];

pub struct PoseScene {
    pose_index: usize,
    show_anchors: bool,
    show_grid: bool,
    grid_offset: f32,
    anim: PoseAnim,
    accessory: Option<AccessoryId>,
    /// An index into `WETNESS_LEVELS`.
    wetness: usize,
    drips: Drips,
    mirror_h: bool,
    options_menu: OptionsMenu<PoseAction>,
}

impl PoseScene {
    pub fn new() -> Self {
        Self {
            pose_index: 0,
            show_anchors: false,
            show_grid: false,
            grid_offset: 0.0,
            anim: PoseAnim::new(1),
            accessory: None,
            wetness: 0,
            drips: Drips::new(),
            mirror_h: false,
            options_menu: OptionsMenu::new(),
        }
    }

    fn current_pose(&self) -> PoseId {
        ALL_POSES[self.pose_index]
    }

    /// An options row was picked.
    fn pick_option(&mut self, action: PoseAction) {
        match action {
            PoseAction::Flip => self.mirror_h = !self.mirror_h,
            PoseAction::Accessory(acc) => self.accessory = acc,
            PoseAction::Wetness(i) => self.wetness = i,
        }
    }
}

impl Scene for PoseScene {
    fn enter(&mut self, _ctx: &mut GameContext) {
        let seed = (Instant::now().duration_since_epoch().as_micros() as u32).max(1);
        self.anim = PoseAnim::new(seed);
        self.anim.reseed_for(self.current_pose().data());
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        dt: f32,
    ) -> Option<SceneId> {
        if self.options_menu.is_open() {
            if let Some(action) = self.options_menu.picked(buttons) {
                self.pick_option(action);
            }
            return None;
        }
        if buttons.was_just_pressed(Button::Menu2) {
            self.options_menu.open(OPTIONS_ITEMS);
            return None;
        }
        if buttons.was_just_pressed(Button::Left) {
            self.pose_index = if self.pose_index == 0 {
                ALL_POSES.len() - 1
            } else {
                self.pose_index - 1
            };
            self.anim.reseed_for(self.current_pose().data());
        }
        if buttons.was_just_pressed(Button::Right) {
            self.pose_index = (self.pose_index + 1) % ALL_POSES.len();
            self.anim.reseed_for(self.current_pose().data());
        }
        if buttons.was_just_pressed(Button::Up) {
            self.show_anchors = !self.show_anchors;
        }
        if buttons.was_just_pressed(Button::Down) {
            self.show_grid = !self.show_grid;
        }
        if buttons.was_just_pressed(Button::B) {
            return Some(ctx.last_main_scene);
        }

        self.anim.update(self.current_pose().data(), dt);
        self.drips.update(
            dt,
            WETNESS_LEVELS[self.wetness].1,
            self.current_pose().data(),
            Point::new(CHAR_X, CHAR_Y),
            self.mirror_h,
        );
        if self.show_grid {
            self.grid_offset = (self.grid_offset + dt * GRID_SPEED) % GRID_SPACING as f32;
        }
        None
    }

    fn draw(&self, _ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        if self.options_menu.draw(renderer) {
            return;
        }
        if self.show_grid {
            let offset = self.grid_offset as i32;
            let mut x = -GRID_SPACING + offset;
            while x <= 128 + GRID_SPACING {
                renderer.draw_line(Point::new(x, 0), Point::new(x, 64));
                x += GRID_SPACING;
            }
            let mut y = -GRID_SPACING + offset;
            while y <= 64 + GRID_SPACING {
                renderer.draw_line(Point::new(0, y), Point::new(128, y));
                y += GRID_SPACING;
            }
        }

        renderer.draw_line(Point::new(0, FLOOR_Y), Point::new(128, FLOOR_Y));

        let pose = self.current_pose();
        let name = pose.name();
        for (i, part) in name.split('.').enumerate() {
            renderer.draw_text(part, Point::new(0, (i as i32) * 8));
        }

        let pose_data = pose.data();
        draw_pose(
            renderer,
            pose_data,
            &self.anim,
            Point::new(CHAR_X, CHAR_Y),
            self.mirror_h,
            None,
            self.accessory,
        );

        self.drips.draw(renderer, 0, 0);
        if self.wetness > 0 {
            renderer.draw_text_right(WETNESS_LEVELS[self.wetness].0, 128, 8);
        }

        let layout = pose_layout(pose_data, Point::new(CHAR_X, CHAR_Y), self.mirror_h);
        let acc_placed = self
            .accessory
            .and_then(|a| accessory_layout(pose_data, &layout, a, self.mirror_h));
        if let Some(acc) = self.accessory {
            // "(n/a)" flags a head with no mount or drawing for this item.
            let label = if acc_placed.is_some() { acc.name() } else { "(n/a)" };
            renderer.draw_text_right(label, 128, 0);
        }

        if self.show_anchors {
            draw_anchor_rect(renderer, CHAR_X, CHAR_Y);
            draw_anchor_rect(renderer, layout.head_attach.0 as i32, layout.head_attach.1 as i32);
            draw_anchor_rect(renderer, layout.tail_attach.0 as i32, layout.tail_attach.1 as i32);
            draw_x_marker(renderer, layout.head_attach.0 as i32, layout.head_attach.1 as i32);
            draw_x_marker(renderer, layout.tail_attach.0 as i32, layout.tail_attach.1 as i32);
            if let Some(attach) = layout.eye_attach {
                draw_anchor_rect(renderer, attach.0 as i32, attach.1 as i32);
                draw_x_marker(renderer, attach.0 as i32, attach.1 as i32);
            }
            if let Some(placed) = acc_placed {
                let (x, y) = placed.attach;
                draw_anchor_rect(renderer, x as i32, y as i32);
                draw_x_marker(renderer, x as i32, y as i32);
            }
            // Where the drips start, on a wet pet.
            if self.wetness > 0 {
                let at = Point::new(CHAR_X, CHAR_Y);
                for p in (0..).map_while(|i| drip_point(pose_data, at, self.mirror_h, i)) {
                    draw_plus_marker(renderer, p);
                }
            }
        }
    }
}

fn draw_anchor_rect(renderer: &mut Renderer, cx: i32, cy: i32) {
    for dx in -2..=2 {
        for dy in -2..=2 {
            renderer.draw_pixel(Point::new(cx + dx, cy + dy), true);
        }
    }
    for dx in -1..=1 {
        for dy in -1..=1 {
            renderer.draw_pixel(Point::new(cx + dx, cy + dy), false);
        }
    }
}

fn draw_plus_marker(renderer: &mut Renderer, at: Point) {
    for d in -1..=1 {
        renderer.draw_pixel(at + Point::new(d, 0), true);
        renderer.draw_pixel(at + Point::new(0, d), true);
    }
}

fn draw_x_marker(renderer: &mut Renderer, cx: i32, cy: i32) {
    renderer.draw_pixel(Point::new(cx - 1, cy - 1), true);
    renderer.draw_pixel(Point::new(cx, cy), true);
    renderer.draw_pixel(Point::new(cx + 1, cy + 1), true);
    renderer.draw_pixel(Point::new(cx + 1, cy - 1), true);
    renderer.draw_pixel(Point::new(cx - 1, cy + 1), true);
}
