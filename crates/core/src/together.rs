//! Things two pets do together: on a playdate, or with a park cat.
//!
//! Each pet runs only its own part, so joint activities are agreed between
//! them: every so often the host picks one and who leads it ([`pick`]) and
//! tells the other (on a playdate over the link, `vtg `, see
//! [`crate::social_msg`]), and each side runs its part, our pet as the
//! `Together` behavior ([`crate::behaviors::together`]). Either side can
//! call it off. With a park cat our pet is always the host.
//!
//! Every activity is open to every pair; friendship makes the playful and
//! affectionate ones more likely.
//!
//! Pure, so it's tested on the host.

use crate::{
    behavior::BehaviorId,
    rand,
    ui::bubble::BubbleIcon,
};

/// One thing to do together.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Activity {
    /// The leader zooms around; the other runs after it.
    Chase,
    /// The leader zooms; the other watches, wowed, eyes following it, and
    /// may join in.
    ZoomWatch,
    /// Pawing at each other, face to face.
    PawPlay,
    /// Leaning in towards each other, stretching and kneading.
    LeanIn,
    /// Settling down to groom, near each other.
    Groom,
    /// Lying down near each other.
    Lounge,
    /// Napping near each other.
    Nap,
    /// The leader paws at the other, then leads the way to another room.
    Invite,
}

pub const ACTIVITIES: [Activity; 8] = [
    Activity::Chase,
    Activity::ZoomWatch,
    Activity::PawPlay,
    Activity::LeanIn,
    Activity::Groom,
    Activity::Lounge,
    Activity::Nap,
    Activity::Invite,
];

impl Activity {
    pub fn to_wire(self) -> u8 {
        ACTIVITIES.iter().position(|a| *a == self).unwrap_or(0) as u8
    }

    pub fn from_wire(b: u8) -> Option<Self> {
        ACTIVITIES.get(b as usize).copied()
    }

    /// How far apart (`pos.x` to `pos.x`) the two gather, facing each
    /// other, before it starts: nose to nose for the poses it uses. `None`
    /// for the ones that start where they are.
    pub fn spacing(self) -> Option<i32> {
        match self {
            Activity::Chase | Activity::ZoomWatch => None,
            // Pawing poses reach about 19 px in front of `pos.x`.
            Activity::PawPlay | Activity::Invite => Some(40),
            // Stretching and kneading reach 25.
            Activity::LeanIn => Some(52),
            // Licking poses reach 21.
            Activity::Groom => Some(48),
            // Lying and sleeping poses reach up to 32.
            Activity::Lounge | Activity::Nap => Some(66),
        }
    }

    /// Hearts and sparkles over the pair while it runs. Leaning in always;
    /// the cosier ones once they're friends.
    pub fn bubbles(self, friendly: bool) -> bool {
        match self {
            Activity::LeanIn => true,
            Activity::PawPlay | Activity::Lounge | Activity::Nap | Activity::Groom => friendly,
            _ => false,
        }
    }

    /// Which bubble, alternating hearts and sparkles.
    pub fn bubble(self, nth: u32) -> BubbleIcon {
        if nth % 2 == 0 {
            BubbleIcon::Heart
        } else {
            BubbleIcon::Star
        }
    }
}

/// What the host picked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pick {
    pub activity: Activity,
    /// The host's pet leads (zooms, invites); otherwise the guest's.
    pub host_leads: bool,
    /// How long it lasts once under way.
    pub secs: u8,
    /// Shared randomness, so both sides vary the same way.
    pub seed: u8,
    /// They're friends, as the host sees it: both show the same hearts.
    pub friendly: bool,
}

/// One side's part in a [`Pick`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Plan {
    pub activity: Activity,
    /// This pet leads.
    pub lead: bool,
    pub secs: u8,
    pub seed: u8,
    /// This pet is the host's, which takes the left when the two are level.
    pub left_on_tie: bool,
    /// They're friends: more hearts.
    pub friendly: bool,
}

impl Plan {
    /// Our part, on the host's device (`host`) or the guest's.
    pub fn for_role(pick: &Pick, host: bool) -> Self {
        Self {
            activity: pick.activity,
            lead: pick.host_leads == host,
            secs: pick.secs,
            seed: pick.seed,
            left_on_tie: host,
            friendly: pick.friendly,
        }
    }
}

/// A pet doing this is busy: not up for doing something together right
/// now (eating, playing with the player, asleep, already at it, ...).
pub fn busy(id: BehaviorId) -> bool {
    matches!(
        id,
        BehaviorId::Greeting
            | BehaviorId::Eating
            | BehaviorId::Drinking
            | BehaviorId::Litterbox
            | BehaviorId::Playing
            | BehaviorId::Training
            | BehaviorId::Affection
            | BehaviorId::Attention
            | BehaviorId::BeingGroomed
            | BehaviorId::Sleeping
            | BehaviorId::Napping
            | BehaviorId::GoTo
            | BehaviorId::Climbing
            | BehaviorId::Hiding
            | BehaviorId::Startled
            | BehaviorId::Together
    )
}

/// A pet doing this isn't up to anything in particular: it's fine to stop
/// it for a sniff when the other pet is close by. Walking, zooming,
/// playing, eating, resting and the rest carry on.
pub fn calm(id: BehaviorId) -> bool {
    matches!(id, BehaviorId::Idle | BehaviorId::Observing | BehaviorId::Sniffing | BehaviorId::Stretching)
}

/// The host pet's state that weighs the pick.
#[derive(Clone, Copy, Debug)]
pub struct Mood {
    /// 0 (strangers) to 1 (old friends).
    pub friendship: f32,
    pub playfulness: f32,
    pub energy: f32,
    /// This room has a way out to another (not on vacation).
    pub can_invite: bool,
}

/// How likely each activity is, by friendship and mood.
fn weight(activity: Activity, mood: &Mood) -> f32 {
    let f = mood.friendship.clamp(0.0, 1.0);
    let lively = if mood.energy > 30.0 && mood.playfulness > 30.0 { 1.0 } else { 0.2 };
    let sleepy = if mood.energy < 50.0 { 3.0 } else { 1.0 };
    match activity {
        Activity::Chase => (0.5 + 2.5 * f) * lively,
        Activity::ZoomWatch => (0.5 + 2.0 * f) * lively,
        Activity::PawPlay => 2.0 + 1.5 * f,
        Activity::LeanIn => 0.5 + 3.0 * f,
        Activity::Groom => 2.0,
        Activity::Lounge => 1.5 + 1.5 * f,
        Activity::Nap => (0.4 + 1.5 * f) * sleepy,
        Activity::Invite if mood.can_invite => 0.3 + 1.2 * f,
        Activity::Invite => 0.0,
    }
}

/// How long one runs once under way, in seconds.
fn secs_range(activity: Activity) -> (u32, u32) {
    match activity {
        Activity::Chase => (10, 18),
        Activity::ZoomWatch => (8, 14),
        Activity::PawPlay | Activity::LeanIn => (6, 10),
        // A moment together before settling into it as usual.
        Activity::Groom | Activity::Lounge | Activity::Nap => (3, 3),
        Activity::Invite => (3, 3),
    }
}

/// Pick something to do together.
pub fn pick(mood: &Mood, friendly: bool, rng: &mut u32) -> Pick {
    let total: f32 = ACTIVITIES.iter().map(|a| weight(*a, mood)).sum();
    let mut r = rand::rand_range_f32(rng, 0.0, total);
    let mut activity = Activity::PawPlay;
    for a in ACTIVITIES {
        let w = weight(a, mood);
        if w > 0.0 && r <= w {
            activity = a;
            break;
        }
        r -= w;
    }
    let (lo, hi) = secs_range(activity);
    Pick {
        activity,
        host_leads: rand::rand_bool(rng, 0.5),
        secs: rand::rand_range_u32(rng, lo, hi) as u8,
        seed: rand::rand_range_u32(rng, 0, 255) as u8,
        friendly,
    }
}

/// Seconds until the host next suggests something: 20 to 40, sooner the
/// friendlier they are.
pub fn next_delay(friendship: f32, rng: &mut u32) -> f32 {
    rand::rand_range_f32(rng, 20.0, 40.0) * (1.0 - 0.4 * friendship.clamp(0.0, 1.0))
}

/// The other pet, as seen here.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Partner {
    /// Who it is: what its friendship is kept under.
    pub id: crate::social_msg::PetId,
    pub x: i32,
    /// Walking speed, px/s.
    pub vx: f32,
    /// What it's doing, from its last `vbeh`.
    pub behavior: Option<BehaviorId>,
}

/// What the room and the `Together` behavior share while another pet (a
/// playdate guest or host, or a park cat) is here.
#[derive(Clone, Copy, Default, Debug)]
pub struct Shared {
    /// The other pet, while it's in this room.
    pub partner: Option<Partner>,
    /// The partner called it off: a running Together ends.
    pub stop: bool,
    /// Our Together was cut short (the player stepped in): tell the partner.
    pub aborted: bool,
    /// Our Together just handed off to a nap: nap here, by the partner,
    /// not in the cat bed.
    pub nap_here: bool,
    /// A bubble to show over the partner, and how far along it is (0-1).
    pub partner_bubble: Option<(BubbleIcon, f32)>,
}
