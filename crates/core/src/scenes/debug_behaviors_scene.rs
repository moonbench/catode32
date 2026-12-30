use embedded_graphics::prelude::{Point, Size};
use crate::t;

use crate::{
    behavior::{
        AffectionVariant, AttentionVariant, BehaviorId, BehaviorManager, EatingSource, GiftKind,
        NextBehavior, PlayVariant, StartleCause, TrainingKind, YawnThen,
    },
    assets::holiday::LEAF_PILE_SIZES,
    context::{FoodItem, GameContext, InputSnapshot},
    entities::{
        character::Character,
        critters::{self, CritterKind, CritterScene, Critters},
        flyer::FlyerKind,
        jumper::JumperKind,
        leaf_pile::LeafPile,
        leaves::Leaves,
    },
    environment::Layer,
    input::{Button, Buttons},
    render::Renderer,
    scene::{Scene, SceneId},
    ui::{
        bubble::{self, Corner},
        scrollbar::Scrollbar,
    },
};

const LINES_VISIBLE: usize = 7;
const LINE_HEIGHT: i32 = 8;
const FLOOR_Y: i32 = 60;
const CHAR_X: i32 = 100;
const CHAR_Y: i32 = 60;
const SCENE_X_MIN: i32 = 10;
const SCENE_X_MAX: i32 = 118;
/// Left edge of the room for the leaf pile, leaving the cat space to run
/// up at it from either side.
const PILE_X: i32 = 40;
/// Critters for "Critter play", a different one each time it's run,
/// down near the floor where the cat can get at them.
const CRITTER_KINDS: &[CritterKind] = &[
    CritterKind::Jumper(JumperKind::Frog),
    CritterKind::Jumper(JumperKind::Grasshopper),
    CritterKind::Worm,
    CritterKind::Flyer(FlyerKind::Butterfly),
    CritterKind::Flyer(FlyerKind::Moth),
    CritterKind::Flyer(FlyerKind::Firefly),
];
const CRITTER_SCENE: CritterScene = CritterScene {
    world_width: 128,
    floors: [FLOOR_Y - 1; 3],
    flyer_y: (40.0, 45.0),
    firefly_y: (40.0, 45.0),
};
/// How far from the cat a critter turns up.
const CRITTER_GAP: i32 = 40;

struct Entry {
    label: &'static str,
    next: NextBehavior,
    target: BehaviorId,
}

const ENTRIES: &[Entry] = &[
    Entry { label: t!("Idle"),              next: NextBehavior::Idle,                                          target: BehaviorId::Idle },
    Entry { label: t!("Sleeping"),          next: NextBehavior::Sleeping,                                      target: BehaviorId::Sleeping },
    Entry { label: t!("Napping"),           next: NextBehavior::Napping,                                       target: BehaviorId::Napping },
    Entry { label: t!("Stretching"),        next: NextBehavior::Stretching,                                    target: BehaviorId::Stretching },
    Entry { label: t!("Kneading"),          next: NextBehavior::Kneading,                                      target: BehaviorId::Kneading },
    Entry { label: t!("Lounging"),          next: NextBehavior::Lounging,                                      target: BehaviorId::Lounging },
    Entry { label: t!("Investigating"),     next: NextBehavior::Investigating,                                 target: BehaviorId::Investigating },
    Entry { label: "Pawing",              next: NextBehavior::Pawing,                                        target: BehaviorId::Pawing },
    Entry { label: "Sniffing",            next: NextBehavior::Sniffing,                                      target: BehaviorId::Sniffing },
    Entry { label: "Drinking",            next: NextBehavior::Drinking,                                      target: BehaviorId::Drinking },
    Entry { label: t!("Startled"),          next: NextBehavior::Startled(StartleCause::Ordinary),              target: BehaviorId::Startled },
    Entry { label: "Startled (arch)",     next: NextBehavior::Startled(StartleCause::Arch),                  target: BehaviorId::Startled },
    Entry { label: t!("Observing"),         next: NextBehavior::Observing,                                     target: BehaviorId::Observing },
    Entry { label: t!("Chattering"),        next: NextBehavior::Chattering,                                    target: BehaviorId::Chattering },
    Entry { label: t!("Zoomies"),           next: NextBehavior::Zoomies,                                       target: BehaviorId::Zoomies },
    Entry { label: t!("Vocalizing"),        next: NextBehavior::Vocalizing,                                    target: BehaviorId::Vocalizing },
    Entry { label: t!("Self Grooming"),     next: NextBehavior::SelfGrooming(false),                           target: BehaviorId::SelfGrooming },
    Entry { label: "Groom (after meal)",    next: NextBehavior::SelfGrooming(true),                            target: BehaviorId::SelfGrooming },
    Entry { label: t!("Being Groomed"),     next: NextBehavior::BeingGroomed,                                  target: BehaviorId::BeingGroomed },
    Entry { label: t!("Hunting"),           next: NextBehavior::Hunting,                                       target: BehaviorId::Hunting },
    Entry { label: "Gift (fish)",           next: NextBehavior::GiftBringing(GiftKind::Fish),                  target: BehaviorId::GiftBringing },
    Entry { label: "Gift (mouse)",          next: NextBehavior::GiftBringing(GiftKind::Mouse),                 target: BehaviorId::GiftBringing },
    Entry { label: t!("Pacing"),            next: NextBehavior::Pacing,                                        target: BehaviorId::Pacing },
    Entry { label: t!("Meandering"),        next: NextBehavior::Meandering,                                    target: BehaviorId::Meandering },
    Entry { label: t!("Sulking"),           next: NextBehavior::Sulking,                                       target: BehaviorId::Sulking },
    Entry { label: t!("Mischief"),          next: NextBehavior::Mischief,                                      target: BehaviorId::Mischief },
    Entry { label: t!("Hiding"),            next: NextBehavior::Hiding,                                        target: BehaviorId::Hiding },
    Entry { label: "Bewitched",             next: NextBehavior::Bewitched,                                     target: BehaviorId::Bewitched },
    Entry { label: "Critter play",          next: NextBehavior::CritterPlay,                                   target: BehaviorId::CritterPlay },
    Entry { label: "Yawning",               next: NextBehavior::Yawning(YawnThen::Nothing),                    target: BehaviorId::Yawning },
    Entry { label: "Storming off",          next: NextBehavior::StormingOff,                                   target: BehaviorId::StormingOff },
    Entry { label: "Puzzled",               next: NextBehavior::Puzzled,                                       target: BehaviorId::Puzzled },
    Entry { label: "Litterbox",             next: NextBehavior::Litterbox,                                     target: BehaviorId::Litterbox },
    Entry { label: "Looking up",            next: NextBehavior::LookingUp,                                     target: BehaviorId::LookingUp },
    Entry { label: "Crying",                next: NextBehavior::Crying,                                        target: BehaviorId::Crying },
    Entry { label: "Leaf dive",             next: NextBehavior::LeafDive,                                      target: BehaviorId::LeafDive },
    Entry { label: "Train (intel)",         next: NextBehavior::Training(TrainingKind::Intelligence),          target: BehaviorId::Training },
    Entry { label: "Train (behav)",         next: NextBehavior::Training(TrainingKind::Behavior),              target: BehaviorId::Training },
    Entry { label: "Train (fit)",           next: NextBehavior::Training(TrainingKind::Fitness),               target: BehaviorId::Training },
    Entry { label: "Train (social)",        next: NextBehavior::Training(TrainingKind::Sociability),           target: BehaviorId::Training },
    Entry { label: "Play (ball)",           next: NextBehavior::Playing(PlayVariant::Ball, false),                    target: BehaviorId::Playing },
    Entry { label: "Play (string)",         next: NextBehavior::Playing(PlayVariant::String, false),                  target: BehaviorId::Playing },
    Entry { label: "Play (feather)",        next: NextBehavior::Playing(PlayVariant::Feather, false),                 target: BehaviorId::Playing },
    Entry { label: "Play (mouse)",          next: NextBehavior::Playing(PlayVariant::Mouse, false),                   target: BehaviorId::Playing },
    Entry { label: "Play (hand)",           next: NextBehavior::Playing(PlayVariant::Hand, false),                    target: BehaviorId::Playing },
    Entry { label: "Play (laser)",          next: NextBehavior::Playing(PlayVariant::Laser, false),                   target: BehaviorId::Playing },
    Entry { label: "Play (bubbles)",        next: NextBehavior::Playing(PlayVariant::Bubbles, false),                 target: BehaviorId::Playing },
    Entry { label: "Play (feather ball)",   next: NextBehavior::Playing(PlayVariant::FeatherBall, false),             target: BehaviorId::Playing },
    Entry { label: "Affection (kiss)",      next: NextBehavior::Affection(AffectionVariant::Kiss),             target: BehaviorId::Affection },
    Entry { label: "Affection (pets)",      next: NextBehavior::Affection(AffectionVariant::Pets),             target: BehaviorId::Affection },
    Entry { label: "Affection (scratch)",   next: NextBehavior::Affection(AffectionVariant::Scratching),       target: BehaviorId::Affection },
    Entry { label: "Affection (chin)",      next: NextBehavior::Affection(AffectionVariant::ChinScratch),      target: BehaviorId::Affection },
    Entry { label: "Attention (talk)",      next: NextBehavior::Attention(AttentionVariant::Talk),             target: BehaviorId::Attention },
    Entry { label: "Attention (sing)",      next: NextBehavior::Attention(AttentionVariant::Sing),             target: BehaviorId::Attention },
    Entry { label: "Attention (blink)",     next: NextBehavior::Attention(AttentionVariant::SlowBlink),        target: BehaviorId::Attention },
    Entry { label: "Attention (psst)",      next: NextBehavior::Attention(AttentionVariant::Psst),             target: BehaviorId::Attention },
    Entry { label: "Attention (bird)",      next: NextBehavior::Attention(AttentionVariant::PointBird),        target: BehaviorId::Attention },
    Entry { label: t!("Hearing (exclaim)"), next: NextBehavior::Hearing(Some("exclaim")),                      target: BehaviorId::Hearing },
    Entry { label: t!("Hearing (heart)"),   next: NextBehavior::Hearing(Some("heart")),                        target: BehaviorId::Hearing },
    Entry { label: t!("Hearing (note)"),    next: NextBehavior::Hearing(Some("note")),                         target: BehaviorId::Hearing },
    Entry { label: "Eat (kibble)",          next: NextBehavior::Eating(EatingSource::Item(FoodItem::Kibble)),  target: BehaviorId::Eating },
    Entry { label: "Eat (wet)",             next: NextBehavior::Eating(EatingSource::Item(FoodItem::Chicken)), target: BehaviorId::Eating },
    Entry { label: "Eat (fish)",            next: NextBehavior::Eating(EatingSource::Item(FoodItem::Tuna)),    target: BehaviorId::Eating },
    Entry { label: "Eat (snack)",           next: NextBehavior::Eating(EatingSource::CaughtSnack),             target: BehaviorId::Eating },
    Entry { label: "Eat (treat)",           next: NextBehavior::Eating(EatingSource::Item(FoodItem::Treats)),  target: BehaviorId::Eating },
    Entry { label: "Greeting",              next: NextBehavior::Greeting,                                      target: BehaviorId::Greeting },
];

pub struct DebugBehaviorsScene {
    character: Character,
    behaviors: BehaviorManager,
    selected: usize,
    scroll: usize,
    /// Out for "Leaf dive", a size bigger each time it's run.
    pile: LeafPile,
    next_pile_size: usize,
    leaves: Leaves,
    /// Out for "Critter play".
    critters: Critters,
    next_critter: usize,
    rng: u32,
}

impl DebugBehaviorsScene {
    pub fn new() -> Self {
        Self {
            character: Character::new(Point::new(CHAR_X, CHAR_Y)),
            behaviors: BehaviorManager::new(),
            selected: 0,
            scroll: 0,
            pile: LeafPile::new(),
            next_pile_size: 0,
            leaves: Leaves::new(),
            critters: Critters::new(),
            next_critter: 0,
            rng: 1,
        }
    }

    /// Put the leaf pile out (heaped up, the next size along) for a leaf
    /// dive, or take it away for anything else.
    fn set_pile(&mut self, ctx: &mut GameContext, out: bool) {
        self.leaves.clear();
        self.pile.reset();
        if out {
            self.pile.set(Some((PILE_X, FLOOR_Y)), self.next_pile_size);
            self.next_pile_size = (self.next_pile_size + 1) % LEAF_PILE_SIZES.len();
        } else {
            self.pile.set(None, 0);
        }
        ctx.leaf_pile = self.pile.spot();
        ctx.leaf_pile_hit = None;
    }

    fn move_up(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
        if self.selected < self.scroll {
            self.scroll = self.selected;
        }
    }

    fn move_down(&mut self) {
        if self.selected + 1 < ENTRIES.len() {
            self.selected += 1;
        }
        if self.selected >= self.scroll + LINES_VISIBLE {
            self.scroll = self.selected + 1 - LINES_VISIBLE;
        }
    }

    /// Put the next critter out near the cat for a critter play, or take
    /// them all away for anything else.
    fn set_critter(&mut self, ctx: &mut GameContext, out: bool) {
        self.critters.clear();
        critters::clear_ctx(ctx);
        if !out {
            return;
        }
        let kind = CRITTER_KINDS[self.next_critter];
        self.next_critter = (self.next_critter + 1) % CRITTER_KINDS.len();
        let cx = self.character.pos.x;
        let x = if cx > 64 { cx - CRITTER_GAP } else { cx + CRITTER_GAP };
        self.critters.spawn_at(kind, Layer::Foreground, x as f32, &CRITTER_SCENE, &mut self.rng);
        // Listed for the cat before it goes looking.
        let _ = self.critters.update(ctx, &CRITTER_SCENE, 0.0);
    }

    fn trigger_selected(&mut self, ctx: &mut GameContext) {
        let next = ENTRIES[self.selected].next;
        self.set_pile(ctx, matches!(next, NextBehavior::LeafDive));
        self.set_critter(ctx, matches!(next, NextBehavior::CritterPlay));
        self.behaviors.trigger(next, ctx, &mut self.character);
    }
}

impl Scene for DebugBehaviorsScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        ctx.scene_x_min = SCENE_X_MIN;
        ctx.scene_x_max = SCENE_X_MAX;
        self.character.reseed_anim(&mut ctx.rng);
        self.rng = ctx.rng | 1;
        self.set_pile(ctx, false);
        self.set_critter(ctx, false);
        self.behaviors.start(ctx, &mut self.character);
    }

    fn exit(&mut self, ctx: &mut GameContext) {
        self.set_pile(ctx, false);
        self.set_critter(ctx, false);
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
        if buttons.was_just_pressed(Button::Up) {
            self.move_up();
        }
        if buttons.was_just_pressed(Button::Down) {
            self.move_down();
        }
        if buttons.was_just_pressed(Button::A) {
            self.trigger_selected(ctx);
        }

        // The buttons drive the list here. Behaviors see no presses, but
        // aren't held up as if behind a menu (training plays out unattended).
        ctx.input = InputSnapshot { focused: true, ..Default::default() };
        self.behaviors.update(ctx, &mut self.character, dt);
        let pose = self.behaviors.current_pose();
        self.character.set_pose(pose);
        self.character.animate(dt);
        self.update_pile(ctx, dt);
        let _ = self.critters.update(ctx, &CRITTER_SCENE, dt);

        // Behaviors may request a scene transition (e.g. go_to). Consume it so
        // the debug scene doesn't end up jumping somewhere unexpected.
        ctx.pending_scene.take();
        None
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        renderer.draw_line(Point::new(0, FLOOR_Y), Point::new(128, FLOOR_Y));

        self.draw_list(renderer);
        self.draw_progress(renderer);

        self.pile.draw(renderer, 0);
        self.critters.draw(renderer, Layer::Foreground, 0);
        self.character.draw(renderer, 0, ctx.accessory_worn);
        self.leaves.draw(renderer, 2, 0);
        let char_screen = Point::new(self.character.pos.x, self.character.pos.y);
        self.behaviors
            .draw_overlay(renderer, ctx, char_screen, self.character.mirror_h);
        bubble::draw_player_view(renderer, self.behaviors.player_view(), Corner::away_from(char_screen.x));
    }
}

impl DebugBehaviorsScene {
    /// As out in the backyard: scattered when the cat dives in, heaped
    /// back up a while later, the leaves fluttering down meanwhile.
    fn update_pile(&mut self, ctx: &mut GameContext, dt: f32) {
        if let Some(dir) = ctx.leaf_pile_hit.take() {
            if let Some((x, y)) = self.pile.scatter() {
                self.leaves.burst(x, y, dir, self.pile.burst_size(), &mut self.rng);
            }
        }
        if self.pile.update(dt) {
            self.leaves.sweep_settled();
        }
        self.leaves.update(dt, false, [0; 3], [FLOOR_Y; 3], &mut self.rng);
        ctx.leaf_pile = self.pile.spot();
    }

    fn draw_list(&self, renderer: &mut Renderer) {
        let visible_end = (self.scroll + LINES_VISIBLE).min(ENTRIES.len());
        let current_id = self.behaviors.current_id();
        for (row, idx) in (self.scroll..visible_end).enumerate() {
            let entry = &ENTRIES[idx];
            let y = row as i32 * LINE_HEIGHT;
            let selected = idx == self.selected;
            if selected {
                renderer.draw_rect(Point::new(0, y), Size::new(128, LINE_HEIGHT as u32), true);
            }

            let mut buf = [0u8; 24];
            let active_marker = entry.target == current_id;
            let written = format_label(&mut buf, entry.label, active_marker);
            let text = core::str::from_utf8(&buf[..written]).unwrap_or(entry.label);

            if selected {
                renderer.draw_text_inverted(text, Point::new(1, y));
            } else {
                renderer.draw_text(text, Point::new(1, y));
            }
        }

        let track_height = (LINES_VISIBLE as i32 * LINE_HEIGHT) as u32;
        let bar = Scrollbar::right_edge(0, track_height);
        bar.draw(renderer, ENTRIES.len(), LINES_VISIBLE, self.scroll);
    }

    fn draw_progress(&self, renderer: &mut Renderer) {
        let progress = self.behaviors.current_progress();
        if progress <= 0.0 {
            return;
        }
        let width = (progress.clamp(0.0, 1.0) * 128.0) as i32;
        if width > 0 {
            renderer.draw_rect(
                Point::new(0, FLOOR_Y),
                Size::new(width as u32, 4),
                true,
            );
        }
    }
}

/// Copy `label` into `buf`, appending `*` if `active`. Returns the byte length
/// written. The label is truncated if it would overflow `buf`.
fn format_label(buf: &mut [u8], label: &str, active: bool) -> usize {
    let max = if active { buf.len().saturating_sub(1) } else { buf.len() };
    let bytes = label.as_bytes();
    let n = bytes.len().min(max);
    buf[..n].copy_from_slice(&bytes[..n]);
    if active && n < buf.len() {
        buf[n] = b'*';
        n + 1
    } else {
        n
    }
}
