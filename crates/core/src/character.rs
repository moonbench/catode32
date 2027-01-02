use embedded_graphics::prelude::Point;

use crate::assets::accessories::{AccessoryAnchor, AccessoryId};
use crate::render::{Renderer, Sprite, SpriteOpts};

/// The pixels water gathers at on a part when the cat is wet (in sprite
/// pixels, unmirrored): just under or beside the outline, so a drop shows.
/// On parts that move, where they spend most of their frames. See
/// [`crate::entities::drips`].
pub type DripPoints = &'static [(i8, i8)];

pub struct CharBody {
    pub sprite: Sprite,
    pub anchor_x: i16,
    pub anchor_y: i16,
    pub head_x: i16,
    pub head_y: i16,
    pub tail_x: i16,
    pub tail_y: i16,
    pub speed: f32,
    pub extra_frames: u8,
    pub drips: DripPoints,
}

/// Which drawing of an accessory suits a head. A head whose shape needs
/// its own drawing gets its own case here rather than a per-head override.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AccessoryView {
    Side,
    Front,
    /// Head lying on its side (sick flop): drawings turned a quarter.
    SideFlop,
    /// Facing away.
    Back,
    /// Three-quarter back (sitting_back.side).
    BackSide,
    /// Wider face-on heads (squat, sleeping): the band's ends curl down.
    FrontFlipped,
    /// Head resting on the floor (sleeping): seen along the side of the neck.
    Lay,
    /// Side head with a long jaw (AIRPLANE2): a thinner drawing.
    SideThin,
    /// Wide yawn (YAWN2): the head tipped far back, so headbands and visors
    /// tilt with it.
    SideTilted,
    /// Angry side heads (AIRPLANE, and AIRPLANE2 for neck items): side
    /// drawings, some set higher or lower than on the other side heads.
    SideAngry,
    /// Leaning forward: the neck runs up the back of the head.
    Lean,
    /// Licking poses (set per pose): the neck bends down to the paw.
    Licking,
    /// Walking and running poses (set per pose): side drawings, some set lower.
    Walking,
    /// Laying angry and annoyed (set per pose): the angry head's drawings,
    /// some set lower.
    LayingAngry,
    /// Sitting upright (set per pose, capes only): the back rises behind the
    /// head.
    Sitting,
    /// Wowed (set per pose): the head rests on the paws, so the cape is
    /// drawn in two pieces and the tie lies flat between the paws.
    Wowed,
    /// Laying sulking (set per pose): the long-jawed head with its chin
    /// near the floor, leaving no room to hang a tie.
    Sulking,
    /// Witch costume head (neck items): the bow sits on the cloak's collar.
    Witch,
}

/// Where an accessory lands for a pose; see [`accessory_layout`].
#[derive(Clone, Copy)]
pub struct AccessoryPlacement {
    pub part: &'static CharPart,
    /// Top-left of the sprite.
    pub pos: (i16, i16),
    /// The mount point on the head.
    pub attach: (i16, i16),
    /// Draw before the head rather than on top of everything.
    pub behind_head: bool,
    /// A charm hanging from it (collar tag or bell) and its top-left.
    pub charm: Option<(&'static CharPart, (i16, i16))>,
    /// The drawing's second piece, if it has one, and its top-left.
    pub piece: Option<(&'static CharPart, (i16, i16))>,
}

/// Where an accessory attaches on a head sprite (in head-sprite pixels,
/// unmirrored) and which drawing of it to use there.
#[derive(Clone, Copy, Debug)]
pub struct Mount {
    pub x: i16,
    pub y: i16,
    pub view: AccessoryView,
}

pub struct CharHead {
    pub sprite: Sprite,
    pub anchor_x: i16,
    pub anchor_y: i16,
    pub eye_x: i16,
    pub eye_y: i16,
    pub speed: f32,
    pub extra_frames: u8,
    /// Under the chin, for bowties. `None` hides neck accessories on this
    /// head (e.g. facing away).
    pub neck_mount: Option<Mount>,
    /// On an ear, for hairbows. `None` hides ear accessories (e.g. hat).
    pub ear_mount: Option<Mount>,
    /// Where the front end of a headband's main row meets the head's
    /// front outline. `None` hides headbands (e.g. hat, or no drawing yet).
    pub headband_mount: Option<Mount>,
    /// Top-left of a collar drawing, around where the head meets the body.
    pub collar_mount: Option<Mount>,
    pub drips: DripPoints,
}

pub struct CharTail {
    pub sprite: Sprite,
    pub anchor_x: i16,
    pub anchor_y: i16,
    pub speed: f32,
    pub extra_frames: u8,
    pub drips: DripPoints,
}

pub struct CharPart {
    pub sprite: Sprite,
    pub anchor_x: i16,
    pub anchor_y: i16,
    pub speed: f32,
    pub extra_frames: u8,
}

pub struct Pose {
    pub body: &'static CharBody,
    pub head: &'static CharHead,
    pub tail: &'static CharTail,
    pub eyes: Option<&'static CharPart>,
    pub head_first: bool,
    pub tail_last: bool,
    pub head_offset: Option<(i16, i16)>,
    /// How neck accessories sit in this pose, relative to the head's
    /// `neck_mount`.
    pub neck: NeckFit,
    /// The same for collars, relative to the head's `collar_mount`.
    pub collar: NeckFit,
    /// The same for capes, also from `collar_mount`. A cape drapes over the
    /// body, so upright poses pick the sitting drawing here.
    pub cape: NeckFit,
    /// How the body and tail play. The head and eyes always loop.
    pub play: Play,
}

/// How a pose's body and tail frames play.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Play {
    /// Round and round, from a random frame.
    Loop,
    /// Once from the first frame, then hold the last. Every few seconds
    /// ([`RIPPLE_MIN_S`] to [`RIPPLE_MAX_S`]) the body and tail play again
    /// from `body_from` / `tail_from`: the puffed-up fur bristling anew.
    Rise { body_from: u8, tail_from: u8 },
    /// The frames once backwards, then hold the first: a rise settling.
    Fall,
}

/// How long a risen pose holds before its fur ripples again.
pub const RIPPLE_MIN_S: f32 = 3.0;
pub const RIPPLE_MAX_S: f32 = 6.0;

/// A pose's adjustment to a head's neck or collar mount. Where the neck
/// is depends on how head and body meet, which only the pose knows.
#[derive(Clone, Copy, Debug)]
pub enum NeckFit {
    /// Use the head's mount as-is.
    Head,
    /// Nudge the mount by (x, y) pixels, x toward the body (facing left).
    Shift(i16, i16),
    /// Don't draw neck accessories (e.g. chin on the floor).
    Hidden,
    /// Use this drawing instead of the mount's, nudged by (x, y) from the
    /// mount. For a body that holds the neck unlike any head's default
    /// (e.g. leaning forward).
    Drawing(AccessoryView, i16, i16),
}

impl NeckFit {
    /// The mount to use and the nudge from it; `None` when hidden.
    fn apply(self, mount: Mount) -> Option<(Mount, (i16, i16))> {
        match self {
            NeckFit::Head => Some((mount, (0, 0))),
            NeckFit::Shift(x, y) => Some((mount, (x, y))),
            NeckFit::Hidden => None,
            NeckFit::Drawing(view, x, y) => Some((Mount { view, ..mount }, (x, y))),
        }
    }
}

pub struct PoseAnim {
    pub body: f32,
    pub head: f32,
    pub eyes: f32,
    pub tail: f32,
    /// A risen pose ([`Play::Rise`]): seconds of holding left before the
    /// fur ripples again.
    ripple_in: f32,
    rng: u32,
}

impl PoseAnim {
    pub fn new(seed: u32) -> Self {
        Self {
            body: 0.0,
            head: 0.0,
            eyes: 0.0,
            tail: 0.0,
            ripple_in: 0.0,
            rng: seed.max(1),
        }
    }

    fn next_u32(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x
    }

    fn random_unit(&mut self) -> f32 {
        (self.next_u32() & 0xFFFFFF) as f32 / (1u32 << 24) as f32
    }

    fn random_offset(&mut self, total: usize) -> f32 {
        if total == 0 {
            return 0.0;
        }
        self.random_unit() * total as f32
    }

    fn ripple_delay(&mut self) -> f32 {
        RIPPLE_MIN_S + self.random_unit() * (RIPPLE_MAX_S - RIPPLE_MIN_S)
    }

    pub fn reseed_for(&mut self, pose: &Pose) {
        let body_total = total_frames(pose.body.sprite.frames.len(), pose.body.extra_frames);
        let head_total = total_frames(pose.head.sprite.frames.len(), pose.head.extra_frames);
        let tail_total = total_frames(pose.tail.sprite.frames.len(), pose.tail.extra_frames);
        self.body = self.random_offset(body_total);
        self.head = self.random_offset(head_total);
        self.tail = self.random_offset(tail_total);
        self.eyes = match pose.eyes {
            Some(e) => {
                let t = total_frames(e.sprite.frames.len(), e.extra_frames);
                self.random_offset(t)
            }
            None => 0.0,
        };
        // Rising and settling start from their first frame.
        if pose.play != Play::Loop {
            self.body = 0.0;
            self.tail = 0.0;
            self.ripple_in = self.ripple_delay();
        }
    }

    /// Change from pose `from` to `to`. Between rising and settling poses
    /// that share a body and tail (the same arch with other eyes), the body
    /// and tail carry on from the frame shown rather than starting over:
    /// a new look mid-rise doesn't rise again, and settling comes down from
    /// wherever the fur is. Anything else starts afresh, as `reseed_for`,
    /// except that looping parts both poses share carry on where they were:
    /// stepping through a yawn doesn't restart the tail or the blinks. New
    /// eyes on the same body (only the face changing) blink when the old
    /// ones would have ([`carry_blink`]), so looking about doesn't put it
    /// off. After eyes that don't blink they start open, at the start of
    /// their rest, so a jaw clicking open and shut doesn't blink each time
    /// it shuts.
    pub fn switch(&mut self, from: &Pose, to: &Pose) {
        let shared = core::ptr::eq(from.body, to.body) && core::ptr::eq(from.tail, to.tail);
        if !shared || from.play == Play::Loop || to.play == Play::Loop {
            let before = (self.body, self.tail, self.head, self.eyes);
            self.reseed_for(to);
            if from.play == Play::Loop && to.play == Play::Loop {
                if core::ptr::eq(from.body, to.body) {
                    self.body = before.0;
                }
                if core::ptr::eq(from.tail, to.tail) {
                    self.tail = before.1;
                }
            }
            if core::ptr::eq(from.head, to.head) {
                self.head = before.2;
            }
            match (from.eyes, to.eyes) {
                (Some(a), Some(b)) if core::ptr::eq(a, b) => self.eyes = before.3,
                (Some(a), Some(b))
                    if core::ptr::eq(from.body, to.body)
                        && to.play == Play::Loop
                        && a.extra_frames > 0
                        && b.extra_frames > 0 =>
                {
                    self.eyes = carry_blink(before.3, a, b);
                }
                (_, Some(b)) if core::ptr::eq(from.body, to.body) && to.play == Play::Loop => {
                    self.eyes = if b.extra_frames > 0 { b.sprite.frames.len() as f32 } else { 0.0 };
                }
                _ => {}
            }
            return;
        }
        let shown = (self.body_frame(from), self.tail_frame(from));
        let (body, tail, eyes, ripple_in) = (self.body, self.tail, self.eyes, self.ripple_in);
        self.reseed_for(to);
        if let (Some(a), Some(b)) = (from.eyes, to.eyes) {
            if a.extra_frames > 0 && b.extra_frames > 0 {
                self.eyes = carry_blink(eyes, a, b);
            }
        }
        let flip = |play: Play| matches!(play, Play::Fall);
        if flip(from.play) == flip(to.play) {
            (self.body, self.tail, self.ripple_in) = (body, tail, ripple_in);
        } else {
            // Turning round: the timer counts the other way from the frame
            // on show.
            self.body = (to.body.sprite.frames.len() - 1 - shown.0) as f32;
            self.tail = (to.tail.sprite.frames.len() - 1 - shown.1) as f32;
        }
    }

    /// Body frame currently shown for `pose`. Lets behaviors react to a
    /// specific animation beat (e.g. the paw reaching out) even though pose
    /// changes start the animation at a random offset.
    pub fn body_frame(&self, pose: &Pose) -> usize {
        part_frame(self.body, pose.body.sprite.frames.len(), pose.body.extra_frames, pose.play)
    }

    /// Tail frame currently shown for `pose`.
    pub fn tail_frame(&self, pose: &Pose) -> usize {
        part_frame(self.tail, pose.tail.sprite.frames.len(), pose.tail.extra_frames, pose.play)
    }

    pub fn update(&mut self, pose: &Pose, dt: f32) {
        let (body_len, tail_len) = (pose.body.sprite.frames.len(), pose.tail.sprite.frames.len());
        match pose.play {
            Play::Loop => {
                self.body = advance(self.body, pose.body.speed, dt, body_len, pose.body.extra_frames);
                self.tail = advance(self.tail, pose.tail.speed, dt, tail_len, pose.tail.extra_frames);
            }
            Play::Rise { .. } | Play::Fall => {
                self.body = advance_once(self.body, pose.body.speed, dt, body_len);
                self.tail = advance_once(self.tail, pose.tail.speed, dt, tail_len);
            }
        }
        if let Play::Rise { body_from, tail_from } = pose.play {
            let held = self.body >= last_frame(body_len) && self.tail >= last_frame(tail_len);
            if held {
                self.ripple_in -= dt;
                if self.ripple_in <= 0.0 {
                    self.body = body_from as f32;
                    self.tail = tail_from as f32;
                    self.ripple_in = self.ripple_delay();
                }
            }
        }
        self.head = advance(self.head, pose.head.speed, dt, pose.head.sprite.frames.len(), pose.head.extra_frames);
        if let Some(eyes) = pose.eyes {
            self.eyes = advance(self.eyes, eyes.speed, dt, eyes.sprite.frames.len(), eyes.extra_frames);
        }
    }
}

/// The timer for eyes `to` taking over from `from` at `timer`: as long until
/// the next blink, or as far through the one under way.
fn carry_blink(timer: f32, from: &CharPart, to: &CharPart) -> f32 {
    let (from_len, to_len) = (from.sprite.frames.len() as f32, to.sprite.frames.len() as f32);
    if timer < from_len {
        return timer / from_len * to_len;
    }
    let left = (from_len + from.extra_frames as f32 - timer) / from.speed;
    (to_len + to.extra_frames as f32 - left * to.speed).max(to_len)
}

fn last_frame(frames_len: usize) -> f32 {
    frames_len.saturating_sub(1) as f32
}

/// Play through once, stopping on the last frame.
fn advance_once(timer: f32, speed: f32, dt: f32, frames_len: usize) -> f32 {
    (timer + dt * speed).min(last_frame(frames_len))
}

/// The frame shown for a body or tail `timer` under `play`.
fn part_frame(timer: f32, frames_len: usize, extra: u8, play: Play) -> usize {
    let last = frames_len.saturating_sub(1);
    match play {
        Play::Loop => frame_index(timer, frames_len, extra),
        Play::Rise { .. } => (timer as usize).min(last),
        Play::Fall => last - (timer as usize).min(last),
    }
}

fn advance(timer: f32, speed: f32, dt: f32, frames_len: usize, extra: u8) -> f32 {
    let total = total_frames(frames_len, extra) as f32;
    let mut next = (timer + dt * speed) % total;
    if next < 0.0 {
        next += total;
    }
    next
}

fn total_frames(frames_len: usize, extra: u8) -> usize {
    (frames_len + extra as usize).max(1)
}

fn frame_index(timer: f32, frames_len: usize, extra: u8) -> usize {
    let total = total_frames(frames_len, extra);
    let idx = (timer as usize) % total;
    if idx < frames_len {
        idx
    } else {
        0
    }
}

fn mirror_x(value: i16, width: u16, mirror: bool) -> i16 {
    if mirror {
        width as i16 - value
    } else {
        value
    }
}

pub struct PoseLayout {
    pub body: (i16, i16),
    pub head: (i16, i16),
    pub tail: (i16, i16),
    pub eyes: Option<(i16, i16)>,
    pub head_attach: (i16, i16),
    pub tail_attach: (i16, i16),
    pub eye_attach: Option<(i16, i16)>,
}

pub fn pose_layout(pose: &Pose, pos: Point, mirror_h: bool) -> PoseLayout {
    let body = pose.body;
    let head = pose.head;
    let tail = pose.tail;

    let body_anchor_x = mirror_x(body.anchor_x, body.sprite.width, mirror_h);
    let body_x = pos.x as i16 - body_anchor_x;
    let body_y = pos.y as i16 - body.anchor_y;

    let head_attach_x = body_x + mirror_x(body.head_x, body.sprite.width, mirror_h);
    let head_attach_y = body_y + body.head_y;
    let head_anchor_x = mirror_x(head.anchor_x, head.sprite.width, mirror_h);
    let mut head_x = head_attach_x - head_anchor_x;
    let mut head_y = head_attach_y - head.anchor_y;
    if let Some((ox, oy)) = pose.head_offset {
        head_x += if mirror_h { -ox } else { ox };
        head_y += oy;
    }

    let tail_attach_x = body_x + mirror_x(body.tail_x, body.sprite.width, mirror_h);
    let tail_attach_y = body_y + body.tail_y;
    let tail_anchor_x = mirror_x(tail.anchor_x, tail.sprite.width, mirror_h);
    let tail_x = tail_attach_x - tail_anchor_x;
    let tail_y = tail_attach_y - tail.anchor_y;

    let (eyes, eye_attach) = if let Some(e) = pose.eyes {
        let attach_x = head_x + mirror_x(head.eye_x, head.sprite.width, mirror_h);
        let attach_y = head_y + head.eye_y;
        let anchor_x = mirror_x(e.anchor_x, e.sprite.width, mirror_h);
        let ex = attach_x - anchor_x;
        let ey = attach_y - e.anchor_y;
        (Some((ex, ey)), Some((attach_x, attach_y)))
    } else {
        (None, None)
    };

    PoseLayout {
        body: (body_x, body_y),
        head: (head_x, head_y),
        tail: (tail_x, tail_y),
        eyes,
        head_attach: (head_attach_x, head_attach_y),
        tail_attach: (tail_attach_x, tail_attach_y),
        eye_attach,
    }
}

/// Drip point `i` of `pose`, counting through the head's, the body's and
/// the tail's, for the pose drawn at `pos`. `None` past the last.
pub fn drip_point(pose: &Pose, pos: Point, mirror_h: bool, i: usize) -> Option<Point> {
    let layout = pose_layout(pose, pos, mirror_h);
    let parts = [
        (pose.head.drips, layout.head, pose.head.sprite.width),
        (pose.body.drips, layout.body, pose.body.sprite.width),
        (pose.tail.drips, layout.tail, pose.tail.sprite.width),
    ];
    let mut i = i;
    for (points, (left, top), width) in parts {
        if let Some(&(x, y)) = points.get(i) {
            // A pixel, not an edge: mirrored, column 0 is the last column.
            let x = if mirror_h { width as i16 - 1 - x as i16 } else { x as i16 };
            return Some(Point::new((left + x) as i32, (top + y as i16) as i32));
        }
        i -= points.len();
    }
    None
}

/// How many drip points `pose` has (see [`drip_point`]).
pub fn drip_points(pose: &Pose) -> usize {
    pose.head.drips.len() + pose.body.drips.len() + pose.tail.drips.len()
}

/// Where `accessory` lands for `pose`, given that pose's `layout`.
/// `None` when the head has no mount for the accessory's anchor, the pose
/// hides it, or the accessory has no drawing for that head's view.
pub fn accessory_layout(
    pose: &Pose,
    layout: &PoseLayout,
    accessory: AccessoryId,
    mirror_h: bool,
) -> Option<AccessoryPlacement> {
    let head = pose.head;
    let acc = accessory.data();
    let (mount, (shift_x, shift_y)) = match acc.anchor {
        AccessoryAnchor::Neck => pose.neck.apply(head.neck_mount?)?,
        AccessoryAnchor::Ear => (head.ear_mount?, (0, 0)),
        AccessoryAnchor::Headband => (head.headband_mount?, (0, 0)),
        AccessoryAnchor::Collar => pose.collar.apply(head.collar_mount?)?,
        AccessoryAnchor::Cape => pose.cape.apply(head.collar_mount?)?,
    };
    let variant = acc.variant(mount.view)?;
    let part = variant.part;
    let shift_x = if mirror_h { -shift_x } else { shift_x };
    let attach_x = layout.head.0 + mirror_x(mount.x, head.sprite.width, mirror_h) + shift_x;
    let attach_y = layout.head.1 + mount.y + shift_y;
    let anchor_x = mirror_x(part.anchor_x, part.sprite.width, mirror_h);
    let pos = (attach_x - anchor_x, attach_y - part.anchor_y);
    // Charms hang under the chin like a bowtie, so a pose that hides neck
    // accessories (chin on the floor) hides them too.
    // Top-left of `p` placed at (x, y) from the drawing's top-left.
    let at = |p: &'static CharPart, x: i16, y: i16| {
        let x = if mirror_h {
            pos.0 + part.sprite.width as i16 - x - p.sprite.width as i16
        } else {
            pos.0 + x
        };
        (p, (x, pos.1 + y))
    };
    let charm = match (acc.charm, variant.charm_at, pose.neck) {
        (_, _, NeckFit::Hidden) => None,
        (Some(c), Some((cx, cy)), _) => Some(at(c, cx, cy)),
        _ => None,
    };
    let piece = variant.piece.map(|(p, x, y)| at(p, x, y));
    Some(AccessoryPlacement {
        part,
        pos,
        attach: (attach_x, attach_y),
        behind_head: variant.behind_head,
        charm,
        piece,
    })
}

/// Rows from the top of a head sprite down to the top of the skull. The ears
/// occupy roughly this many rows above it on the head sprites.
const HEAD_EAR_HEIGHT: i16 = 6;

/// Screen y of the top of the cat's head (below the ear tips) for `pose`
/// drawn at `pos`. Used to rest hand / brush sprites on the head.
pub fn head_top_y(pose: &Pose, pos: Point, mirror_h: bool) -> i32 {
    let layout = pose_layout(pose, pos, mirror_h);
    (layout.head.1 + HEAD_EAR_HEIGHT) as i32
}

/// Screen x of the middle of the cat's head for `pose` drawn at `pos`.
pub fn head_center_x(pose: &Pose, pos: Point, mirror_h: bool) -> i32 {
    let layout = pose_layout(pose, pos, mirror_h);
    layout.head.0 as i32 + pose.head.sprite.width as i32 / 2
}

/// Screen point on a lying cat's outline, `t` of the way (0 to 1) from the
/// top of its head, down the back of the neck and along its back to the
/// rump. A stroking hand or brush rests there.
pub fn back_stroke(pose: &Pose, pos: Point, mirror_h: bool, t: f32) -> Point {
    /// In from the back edge of the head, and of the body.
    const NAPE_IN: f32 = 4.0;
    const RUMP_IN: f32 = 5.0;
    /// How far along the neck takes to come down to the back.
    const NECK: f32 = 7.0;
    // Worked out facing left; facing right is the same, reflected in `pos`.
    let layout = pose_layout(pose, pos, false);
    let head_w = pose.head.sprite.width as f32;
    let crown = layout.head.0 as f32 + head_w / 2.0;
    let nape = layout.head.0 as f32 + head_w - NAPE_IN;
    let rump = (layout.body.0 as f32 + pose.body.sprite.width as f32 - RUMP_IN).max(crown);
    let x = crown + (rump - crown) * t.clamp(0.0, 1.0);
    let head_y = (layout.head.1 + HEAD_EAR_HEIGHT) as f32;
    let down = ((x - nape) / NECK).clamp(0.0, 1.0);
    let y = head_y + (layout.body.1 as f32 - head_y) * down;
    let x = x as i32;
    Point::new(if mirror_h { 2 * pos.x - x } else { x }, y as i32)
}

/// Screen point under the front of the head: the chin, on the side-on
/// sitting heads.
pub fn chin_pos(pose: &Pose, pos: Point, mirror_h: bool) -> Point {
    /// In from the front edge of the head sprite, and up from its bottom.
    const IN: i16 = 7;
    const UP: i16 = 2;
    let layout = pose_layout(pose, pos, mirror_h);
    let head = &pose.head.sprite;
    Point::new(
        (layout.head.0 + mirror_x(IN, head.width, mirror_h)) as i32,
        (layout.head.1 + head.height as i16 - UP) as i32,
    )
}

pub fn draw_pose(
    renderer: &mut Renderer,
    pose: &Pose,
    anim: &PoseAnim,
    pos: Point,
    mirror_h: bool,
    eye_override: Option<usize>,
    accessory: Option<AccessoryId>,
) {
    let layout = pose_layout(pose, pos, mirror_h);
    let body_frame = anim.body_frame(pose);
    let head_frame = frame_index(anim.head, pose.head.sprite.frames.len(), pose.head.extra_frames);
    let tail_frame = anim.tail_frame(pose);
    let eye_frame = pose
        .eyes
        .map(|e| match eye_override {
            Some(ov) => ov.min(e.sprite.frames.len().saturating_sub(1)),
            None => frame_index(anim.eyes, e.sprite.frames.len(), e.extra_frames),
        });

    let opts = |frame: usize| SpriteOpts {
        frame,
        transparent: true,
        invert: false,
        mirror_h,
        mirror_v: false,
        transparent_color: false,
    };

    if !pose.tail_last {
        renderer.draw_sprite(
            &pose.tail.sprite,
            Point::new(layout.tail.0 as i32, layout.tail.1 as i32),
            opts(tail_frame),
        );
    }
    let acc = accessory.and_then(|a| accessory_layout(pose, &layout, a, mirror_h));
    let draw_acc = |renderer: &mut Renderer, behind: bool| {
        if let Some(a) = acc.filter(|a| a.behind_head == behind) {
            renderer.draw_sprite(&a.part.sprite, Point::new(a.pos.0 as i32, a.pos.1 as i32), opts(0));
            for (p, (x, y)) in [a.charm, a.piece].into_iter().flatten() {
                renderer.draw_sprite(&p.sprite, Point::new(x as i32, y as i32), opts(0));
            }
        }
    };

    if pose.head_first {
        draw_acc(renderer, true);
        renderer.draw_sprite(
            &pose.head.sprite,
            Point::new(layout.head.0 as i32, layout.head.1 as i32),
            opts(head_frame),
        );
        renderer.draw_sprite(
            &pose.body.sprite,
            Point::new(layout.body.0 as i32, layout.body.1 as i32),
            opts(body_frame),
        );
    } else {
        renderer.draw_sprite(
            &pose.body.sprite,
            Point::new(layout.body.0 as i32, layout.body.1 as i32),
            opts(body_frame),
        );
        draw_acc(renderer, true);
        renderer.draw_sprite(
            &pose.head.sprite,
            Point::new(layout.head.0 as i32, layout.head.1 as i32),
            opts(head_frame),
        );
    }
    if let (Some(eyes), Some(epos), Some(efr)) = (pose.eyes, layout.eyes, eye_frame) {
        renderer.draw_sprite(
            &eyes.sprite,
            Point::new(epos.0 as i32, epos.1 as i32),
            opts(efr),
        );
    }
    draw_acc(renderer, false);
    if pose.tail_last {
        renderer.draw_sprite(
            &pose.tail.sprite,
            Point::new(layout.tail.0 as i32, layout.tail.1 as i32),
            opts(tail_frame),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::character::PoseId;

    fn frames(anim: &PoseAnim, pose: &Pose) -> (usize, usize) {
        (anim.body_frame(pose), anim.tail_frame(pose))
    }

    #[test]
    fn arch_rises_once_ripples_keeps_its_place_and_settles_from_there() {
        let rise = PoseId::ArchSideSurprised.data();
        let last = (rise.body.sprite.frames.len() - 1, rise.tail.sprite.frames.len() - 1);
        let mut anim = PoseAnim::new(7);
        anim.reseed_for(rise);
        assert_eq!(frames(&anim, rise), (0, 0));

        // The rise plays through once and holds, short of the earliest ripple.
        let dt = 0.05;
        let mut t = 0.0;
        while t < RIPPLE_MIN_S {
            anim.update(rise, dt);
            t += dt;
        }
        assert_eq!(frames(&anim, rise), last);

        // Within the longest wait the fur ripples: back to the bristle
        // frames, never the start of the rise.
        let Play::Rise { body_from, .. } = rise.play else { panic!("arch rises") };
        let mut rippled = false;
        while t < 2.0 * RIPPLE_MAX_S {
            anim.update(rise, dt);
            t += dt;
            let body = anim.body_frame(rise);
            assert!(body >= body_from as usize);
            rippled |= body < last.0;
        }
        assert!(rippled);

        // Mid-rise, a change of eyes carries on from the frame shown.
        anim.reseed_for(rise);
        anim.update(rise, 0.4);
        let shown = frames(&anim, rise);
        assert!(shown.0 > 0 && shown.0 < last.0);
        let angry = PoseId::ArchSideAngry.data();
        anim.switch(rise, angry);
        assert_eq!(frames(&anim, angry), shown);

        // Settling comes down from there and holds the first frame.
        let settle = PoseId::ArchSideSettling.data();
        anim.switch(angry, settle);
        assert_eq!(frames(&anim, settle), shown);
        for _ in 0..40 {
            anim.update(settle, dt);
        }
        assert_eq!(frames(&anim, settle), (0, 0));

        // Anything else starts afresh.
        anim.switch(settle, PoseId::SittingForwardShocked.data());
        anim.switch(PoseId::SittingForwardShocked.data(), rise);
        assert_eq!(frames(&anim, rise), (0, 0));
    }

    #[test]
    fn looping_parts_two_poses_share_keep_their_timing() {
        // The yawn's steps share the sitting body and tail; the drowsy
        // lead-in and the looking-down sit share the body, head and eyes.
        let drowsy = PoseId::SittingSideDrowsy.data();
        let open = PoseId::SittingSideYawnOpen.data();
        let down = PoseId::SittingSideLookingDown.data();
        let mut anim = PoseAnim::new(11);
        anim.reseed_for(drowsy);
        anim.update(drowsy, 1.3);
        let (body, tail) = (anim.body, anim.tail);
        anim.switch(drowsy, open);
        assert_eq!((anim.body, anim.tail), (body, tail));
        anim.switch(open, drowsy);
        assert_eq!((anim.body, anim.tail), (body, tail));
        // Back from the squeezed eyes, the drowsy ones open, not blinking.
        let eyes = drowsy.eyes.unwrap();
        assert_eq!(anim.eyes, eyes.sprite.frames.len() as f32);
        let (head, eyes) = (anim.head, anim.eyes);
        anim.switch(drowsy, down);
        assert_eq!((anim.body, anim.head, anim.eyes), (body, head, eyes));
        // Looking about doesn't put off the next blink.
        let (aloof, ahead) = (PoseId::SittingSideAloof.data(), PoseId::SittingSideAloofAhead.data());
        anim.switch(down, aloof);
        anim.update(aloof, 1.0);
        let eyes = anim.eyes;
        anim.switch(aloof, ahead);
        assert!((anim.eyes - eyes).abs() < 0.001);
    }
}
