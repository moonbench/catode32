//! App frames pets send each other (over Bluetooth LE; see
//! [`crate::ble::social_wire`] for how a frame goes on the air).
//!
//! Every message is a 4-byte ASCII tag followed by a small binary body.
//! The tag identifies the message kind; the body shape is per-tag and
//! documented next to each encode/decode helper. The largest frame must
//! fit [`FRAME_MAX`] (23 bytes).
//!
//! Tags are padded to 4 bytes with spaces (so they sort and grep cleanly
//! in the debug log). Unknown tags are dropped silently by the
//! receiver.

use heapless::String;
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    assets::accessories::AccessoryId,
    assets::character::{PoseId, ALL_POSES},
    behavior::BehaviorId,
    context::PET_NAME_MAX,
    litterbox::{FULL_STAGE, SMELLY_STAGE},
    scene::SceneId,
    save_v1,
    sky::BirdSpawn,
    time_system::{Eclipse, Season, Weather},
    ui::bubble::BubbleIcon,
    together::{Activity, Pick},
    visit_world::{HostEnv, PlantChunk, ShownPlant},
};

pub use crate::ble::social_wire::FRAME_MAX;

pub const TAG_VOCALIZE: [u8; 4] = *b"voc ";
/// Discovery hello. Body: u8 name_len, then name_len UTF-8 bytes
/// (truncated to [`PET_NAME_MAX`]), then the 6-byte [`PetId`].
pub const TAG_HELLO: [u8; 4] = *b"hi  ";
/// Visit request. Same body shape as hello (sender's name and id).
pub const TAG_VREQ: [u8; 4] = *b"vreq";
/// Visit accepted. Same body shape (acceptor's name and id).
pub const TAG_VOK: [u8; 4] = *b"vok ";
/// Visit declined. Empty body.
pub const TAG_VNO: [u8; 4] = *b"vno ";
/// End visit. Empty body. Either side may send when leaving the visit.
pub const TAG_VBYE: [u8; 4] = *b"vbye";
/// An invitee that said yes, waiting for the inviter to connect. Empty
/// body. Advertised (connectable) until the link comes up; an inviter
/// that missed the `vok` takes this as the answer.
pub const TAG_VWAIT: [u8; 4] = *b"vwt ";
/// Visitor state heartbeat. Body shape:
///   `[x_lo, x_hi, pose_lo, pose_hi, mirror, vx_q2, room, moves, accessory]`
/// where `x` is a little-endian i16, `pose` is a little-endian u16
/// index into [`ALL_POSES`], `mirror` is 0/1, and `vx_q2` is an i8 storing
/// `vx * 2.0` (so range +/-63.5 px/s, enough for a zooming cat).
/// `room` is the sender's room (see [`scene_id_to_wire`]; 0xFF for
/// none) and `moves` its room-move count, which keep the two pets in
/// the same room (see [`crate::room_sync`]). `accessory` is what the
/// cat is wearing ([`AccessoryId::id`]; 0xFF for nothing).
pub const TAG_VST: [u8; 4] = *b"vst ";

/// Wire size of the `vst ` body, after the 4-byte tag.
pub const VST_BODY_LEN: usize = 10;
/// The body from a pet that doesn't say how wet it is.
const VST_BODY_LEN_NO_WETNESS: usize = 9;
/// `accessory` byte for "wearing nothing".
const NO_ACCESSORY: u8 = 0xFF;
/// `room` byte for "not in a room".
const NO_ROOM: u8 = 0xFF;

/// Behavior id heartbeat. Body: u8 [`BehaviorId`] discriminant. Sent
/// from one peer to the other whenever the local cat's behavior
/// changes during a visit. Receiver may mirror via the lookup table
/// in [`mirror_behavior`].
pub const TAG_VBEH: [u8; 4] = *b"vbeh";

/// The host's place (inviter -> invitee, ~1 Hz during a visit), which
/// the guest shows instead of its own (see [`crate::visit_world`]). Body:
/// u8 hour, u8 minute, u8 weather, u8 season, u8 moon phase, i8
/// temperature, u8 flags (meteor shower, station owned, station
/// damaged, telescope owned, crystal ball owned), u8 room (see [`scene_id_to_wire`]; 0xFF for none), u16-LE
/// plants hash of that room.
pub const TAG_VENV: [u8; 4] = *b"venv";
pub const VENV_BODY_LEN: usize = 15;
/// A `venv` from before the day of the year travelled: the guest shows no
/// planets.
pub const VENV_BODY_LEN_NO_DAY: usize = 13;
/// A `venv` from before holidays travelled: the guest shows none.
pub const VENV_BODY_LEN_NO_HOLIDAYS: usize = 10;

/// Something to do together (host -> guest), or calling it off (either
/// way). Body: u8 activity (see [`crate::together::Activity`]; 0xFF to
/// stop), u8 flags (1: the host's pet leads, 2: they're friends, as the
/// host sees it, so both show the same hearts), u8 seconds, u8 seed.
pub const TAG_VTG: [u8; 4] = *b"vtg ";
const VTG_STOP: u8 = 0xFF;

/// How long we've played with the other pet by our count (both ways, as a
/// visit reaches its first room), so the two agree. Body: u16-LE seconds.
pub const TAG_VFR: [u8; 4] = *b"vfr ";

/// Which playdates this pet can join (see [`PeerVersion`]). Body: u8
/// protocol, u8 oldest protocol it plays with, u8 x3 firmware version.
/// Sent alongside every hello. Pets from before it existed (v0.23.0)
/// ignore it, as they do any tag they don't know.
pub const TAG_VER: [u8; 4] = *b"ver ";

/// A guest asking for the host's room (guest -> host) when its copy of
/// the plants there is out of date. Body: u8 room. The host answers with
/// a `vsd ` and the room's `vpl ` frames.
pub const TAG_VWQ: [u8; 4] = *b"vwq ";
/// The host's pet seed (host -> guest), which lays out its fridge and
/// stars. Body: u64-LE.
pub const TAG_VSD: [u8; 4] = *b"vsd ";
/// Part of a room's plants (host -> guest). Body: u8 room, u16-LE plants
/// hash, u8 chunk index (high nibble) and count (low nibble), then up to
/// [`PLANTS_PER_CHUNK`] plants of [`PLANT_LEN`] bytes (see
/// [`encode_plant`]).
pub const TAG_VPL: [u8; 4] = *b"vpl ";
/// Bytes per plant in a `vpl ` frame.
pub const PLANT_LEN: usize = 5;
/// Plants in one `vpl ` frame: as many as fit after its 4-byte head.
pub const PLANTS_PER_CHUNK: usize = (FRAME_MAX - 4 - 4) / PLANT_LEN;
const VPL_HEAD: usize = 4 + 4;

/// Greeting trigger (inviter -> invitee on first scene entry of a
/// visit). Empty body; the invitee responds by triggering its own
/// greeting toward the inviter.
pub const TAG_VGREET: [u8; 4] = *b"vgrt";

/// Proximity sniff (inviter -> invitee when the local cat gets close
/// enough to the visitor entity). Empty body; invitee responds by
/// also triggering a sniff in place.
pub const TAG_VPROX: [u8; 4] = *b"vprx";

/// Shooting star (inviter -> invitee). Body shape:
/// `[x_lo,x_hi, y_lo,y_hi, max_life_lo,max_life_hi, sx, sy]` (same
/// numbers the local sky uses to spawn the streak). Receiver applies
/// directly to its sky.
pub const TAG_VSS: [u8; 4] = *b"vss ";
pub const VSS_BODY_LEN: usize = 8;

/// Other sky event (inviter -> invitee). Body shape:
/// `[event_idx, dir, y_lo,y_hi, speed_q4]`. `event_idx` selects
/// which kind (balloon / plane / etc.), `dir` is -1/0/1 stored as
/// i8, `y` is i16 LE, `speed_q4` is i8 = `speed * 4.0`.
pub const TAG_VSE: [u8; 4] = *b"vse ";
pub const VSE_BODY_LEN: usize = 5;
/// Birds in the sky: flags (bit 0 far off, bit 1 flying right), then the
/// flock's seed.
pub const TAG_VBD: [u8; 4] = *b"vbd ";
pub const VBD_BODY_LEN: usize = 5;

/// Generate paired `pub fn $to(_: $Enum) -> u8` and
/// `pub fn $from(_: u8) -> $Enum` from a `Variant => byte` table.
///
/// The decode arm falls back to `$default` for unknown bytes so the receiver
/// always gets a sensible value rather than dropping the whole message.
/// Variant bytes are stable across versions; the table is append-only.
macro_rules! wire_enum_default {
    (
        $Enum:ident, $to:ident, $from:ident, $default:expr;
        $($Variant:ident => $byte:literal),+ $(,)?
    ) => {
        pub fn $to(e: $Enum) -> u8 {
            match e {
                $($Enum::$Variant => $byte,)+
            }
        }
        pub fn $from(b: u8) -> $Enum {
            match b {
                $($byte => $Enum::$Variant,)+
                _ => $default,
            }
        }
    };
}

/// Variant of [`wire_enum_default`] whose decode returns `None` on an
/// unrecognized byte (used where forward-compat would silently mask a real
/// protocol mismatch - e.g. behavior ids).
macro_rules! wire_enum_option {
    (
        $Enum:ident, $to:ident, $from:ident;
        $($Variant:ident => $byte:literal),+ $(,)?
    ) => {
        pub fn $to(e: $Enum) -> u8 {
            match e {
                $($Enum::$Variant => $byte,)+
            }
        }
        pub fn $from(b: u8) -> Option<$Enum> {
            Some(match b {
                $($byte => $Enum::$Variant,)+
                _ => return None,
            })
        }
    };
}

/// Variant of [`wire_enum_option`] where only a *subset* of the enum's
/// variants are encodable — `to_wire` itself returns `Option<u8>` and yields
/// `None` for any variant not listed. Used by [`scene_id_to_wire`] since
/// only `LocationScene`-backed scenes (home rooms and vacations) mirror
/// across a visit.
macro_rules! wire_enum_subset_option {
    (
        $Enum:ident, $to:ident, $from:ident;
        $($Variant:ident => $byte:literal),+ $(,)?
    ) => {
        pub fn $to(e: $Enum) -> Option<u8> {
            Some(match e {
                $($Enum::$Variant => $byte,)+
                _ => return None,
            })
        }
        pub fn $from(b: u8) -> Option<$Enum> {
            Some(match b {
                $($byte => $Enum::$Variant,)+
                _ => return None,
            })
        }
    };
}

wire_enum_default! {
    BubbleIcon, icon_to_wire, icon_from_wire, BubbleIcon::Exclaim;
    Heart      => 0,
    Question   => 1,
    Exclaim    => 2,
    Note       => 3,
    Star       => 4,
    Hunger     => 5,
    Discomfort => 6,
    Bored      => 7,
    Lonely     => 8,
    Home       => 9,
    Hot        => 10,
    Wet        => 11,
    Cold       => 12,
    Meteor     => 13,
    Idea       => 14,
    Bow        => 15,
    Scarf      => 16,
    Bowtie     => 17,
    Tree       => 18,
    Pot        => 19,
    Palm       => 20,
    LowSun     => 21,
    Crescent   => 22,
    Flower     => 23,
    Leaf       => 24,
    Yarn       => 25,
    Feather    => 26,
    Paw        => 27,
    Bowl       => 28,
    Drumstick  => 29,
    Treat      => 30,
    Zzz        => 31,
    Die        => 32,
    Bolt       => 33,
    Person     => 34,
    Perch      => 35,
}

/// Encode a vocalize frame: `[v, o, c, ' ', icon_byte]`.
pub fn encode_vocalize(icon: BubbleIcon) -> [u8; 5] {
    let mut buf = [0u8; 5];
    buf[0..4].copy_from_slice(&TAG_VOCALIZE);
    buf[4] = icon_to_wire(icon);
    buf
}

/// If `data` is a `voc ` frame, return the decoded icon. Returns
/// `None` if the tag does not match or the body is malformed.
pub fn decode_vocalize(data: &[u8]) -> Option<BubbleIcon> {
    if data.len() < 5 {
        return None;
    }
    if data[0..4] != TAG_VOCALIZE {
        return None;
    }
    Some(icon_from_wire(data[4]))
}

/// Type alias matching the on-context pet-name buffer.
pub type PetName = String<PET_NAME_MAX>;

/// A pet's lasting identity: 48 bits of its genome (see [`pet_id`]).
/// Friendships are kept under it. It belongs to the cat, not the board:
/// it follows the save to new hardware, and a new adoption is a new pet
/// to everyone. Six bytes because the longest named frame must still fit
/// one advertisement ([`FRAME_MAX`]).
pub type PetId = [u8; 6];

/// The [`PetId`] of the pet with genome `pet_seed`: its low 48 bits. Seeds
/// are well mixed, so pets sharing one is vanishingly unlikely.
pub fn pet_id(pet_seed: u64) -> PetId {
    let mut id = PetId::default();
    id.copy_from_slice(&pet_seed.to_le_bytes()[..6]);
    id
}

/// Buffer big enough to encode any of the named frames (`hi`, `vreq`,
/// `vok`): 4-byte tag + 1-byte length + up to [`PET_NAME_MAX`] bytes +
/// the 6-byte [`PetId`].
pub const NAMED_FRAME_MAX: usize = 4 + 1 + PET_NAME_MAX + 6;
const _: () = assert!(NAMED_FRAME_MAX <= FRAME_MAX);

/// Encode `[tag, name_len, name_bytes..., id]` into a stack buffer. The
/// returned length is `11 + name.len().min(PET_NAME_MAX)`. Same shape
/// used by hello / vreq / vok.
pub fn encode_named(tag: [u8; 4], name: &str, id: &PetId, buf: &mut [u8; NAMED_FRAME_MAX]) -> usize {
    buf[0..4].copy_from_slice(&tag);
    // Cut on a character boundary so the name stays valid UTF-8.
    let mut n = name.len().min(PET_NAME_MAX);
    while !name.is_char_boundary(n) {
        n -= 1;
    }
    buf[4] = n as u8;
    buf[5..5 + n].copy_from_slice(&name.as_bytes()[..n]);
    buf[5 + n..11 + n].copy_from_slice(id);
    11 + n
}

/// Decode `[tag, name_len, name_bytes..., id]`. Returns the embedded name
/// and id if `data` starts with `tag` and the lengths are consistent;
/// else `None`. Invalid UTF-8 bytes are dropped from the returned name
/// (the pet-name surface is restricted to ASCII anyway).
pub fn decode_named(tag: [u8; 4], data: &[u8]) -> Option<(PetName, PetId)> {
    if data.len() < 5 || data[0..4] != tag {
        return None;
    }
    let n = data[4] as usize;
    if n > PET_NAME_MAX || data.len() < 11 + n {
        return None;
    }
    let mut out = PetName::new();
    if let Ok(s) = core::str::from_utf8(&data[5..5 + n]) {
        for c in s.chars() {
            if out.push(c).is_err() {
                break;
            }
        }
    }
    let mut id = [0u8; 6];
    id.copy_from_slice(&data[5 + n..11 + n]);
    Some((out, id))
}

/// Encode an empty-body frame (vno, vbye). Always 4 bytes.
pub fn encode_empty(tag: [u8; 4]) -> [u8; 4] {
    tag
}

/// Match an empty-body frame. Returns true if `data` begins with
/// `tag`; ignores any trailing bytes for forward-compatibility.
pub fn matches_tag(tag: [u8; 4], data: &[u8]) -> bool {
    data.len() >= 4 && data[0..4] == tag
}

/// Map a [`PoseId`] to the number we put on the wire (the index into
/// [`ALL_POSES`]). Returns 0 (which is `SittingSideNeutral`) if the
/// pose somehow isn't in the array; that shouldn't happen but a
/// sane default beats panicking on a broadcast hot path.
pub fn pose_to_wire(pose: PoseId) -> u16 {
    ALL_POSES
        .iter()
        .position(|p| *p == pose)
        .unwrap_or(0) as u16
}

/// Inverse of [`pose_to_wire`]. Out-of-range numbers fall back to
/// [`PoseId::SittingSideNeutral`].
pub fn pose_from_wire(id: u16) -> PoseId {
    *ALL_POSES.get(id as usize).unwrap_or(&PoseId::SittingSideNeutral)
}

/// Encode a `vst ` frame: tag + i16-LE x + u16-LE pose index + u8 mirror
/// + i8 quantized vx + u8 room + u8 move count + u8 accessory + u8 wetness
/// (0 dry to 255 soaked).
#[allow(clippy::too_many_arguments)]
pub fn encode_vst(
    x: i32,
    pose: PoseId,
    mirror: bool,
    vx: f32,
    room: Option<SceneId>,
    moves: u8,
    accessory: Option<AccessoryId>,
    wetness: f32,
) -> [u8; 4 + VST_BODY_LEN] {
    let mut buf = [0u8; 4 + VST_BODY_LEN];
    buf[0..4].copy_from_slice(&TAG_VST);
    let x_i16 = x.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
    buf[4..6].copy_from_slice(&x_i16.to_le_bytes());
    buf[6..8].copy_from_slice(&pose_to_wire(pose).to_le_bytes());
    buf[8] = if mirror { 1 } else { 0 };
    // Quantize vx to i8 with 0.5 px/s precision. Saturating cast
    // means very fast cats just clamp to the rails, which is fine.
    let vx_q2 = (vx * 2.0).round().clamp(i8::MIN as f32, i8::MAX as f32) as i8;
    buf[9] = vx_q2 as u8;
    buf[10] = room.and_then(scene_id_to_wire).unwrap_or(NO_ROOM);
    buf[11] = moves;
    buf[12] = accessory.map(AccessoryId::id).unwrap_or(NO_ACCESSORY);
    buf[13] = (wetness * 255.0) as u8;
    buf
}

/// The same `vst ` frame with the cat standing still: what to keep
/// sending while the game is in a menu.
pub fn vst_stopped(frame: &[u8]) -> Option<[u8; 4 + VST_BODY_LEN]> {
    if frame.len() != 4 + VST_BODY_LEN || frame[0..4] != TAG_VST {
        return None;
    }
    let mut buf = [0u8; 4 + VST_BODY_LEN];
    buf.copy_from_slice(frame);
    buf[9] = 0;
    Some(buf)
}

/// Decoded `vst ` frame.
pub struct DecodedVst {
    pub x: i32,
    pub pose: PoseId,
    pub mirror: bool,
    pub vx: f32,
    pub room: Option<SceneId>,
    pub moves: u8,
    /// What the cat is wearing. `None` also for an id this firmware
    /// doesn't know (a newer accessory).
    pub accessory: Option<AccessoryId>,
    /// 0 (dry, or it doesn't say) to 1 (soaked).
    pub wetness: f32,
}

/// Decode a `vst ` frame. Returns `None` on a tag mismatch or short
/// buffer.
pub fn decode_vst(data: &[u8]) -> Option<DecodedVst> {
    if data.len() < 4 + VST_BODY_LEN_NO_WETNESS || data[0..4] != TAG_VST {
        return None;
    }
    let x = i16::from_le_bytes([data[4], data[5]]) as i32;
    let pose = pose_from_wire(u16::from_le_bytes([data[6], data[7]]));
    let mirror = data[8] != 0;
    let vx_q2 = data[9] as i8;
    let vx = vx_q2 as f32 / 2.0;
    Some(DecodedVst {
        x,
        pose,
        mirror,
        vx,
        room: scene_id_from_wire(data[10]),
        moves: data[11],
        accessory: AccessoryId::from_id(data[12]),
        wetness: data.get(13).map_or(0.0, |&w| w as f32 / 255.0),
    })
}

/// Decode a `vbeh` frame into its [`BehaviorId`]. `None` on tag
/// mismatch, short buffer, or out-of-range discriminant.
pub fn decode_vbeh(data: &[u8]) -> Option<BehaviorId> {
    if data.len() < 5 || data[0..4] != TAG_VBEH {
        return None;
    }
    behavior_from_wire(data[4])
}

/// Encode a `vbeh` frame.
pub fn encode_vbeh(id: BehaviorId) -> [u8; 5] {
    let mut buf = [0u8; 5];
    buf[0..4].copy_from_slice(&TAG_VBEH);
    buf[4] = behavior_to_wire(id);
    buf
}

// Wire bytes mirror the source-order discriminants `as u8` used historically;
// generating both directions from a single table keeps them in lockstep if the
// enum ever has variants inserted out of order.
wire_enum_option! {
    BehaviorId, behavior_to_wire, behavior_from_wire;
    Idle          => 0,
    Sleeping      => 1,
    Napping       => 2,
    Stretching    => 3,
    Kneading      => 4,
    Lounging      => 5,
    Investigating => 6,
    Observing     => 7,
    Chattering    => 8,
    Zoomies       => 9,
    Vocalizing    => 10,
    SelfGrooming  => 11,
    BeingGroomed  => 12,
    Hunting       => 13,
    GiftBringing  => 14,
    Pacing        => 15,
    Sulking       => 16,
    Mischief      => 17,
    Hiding        => 18,
    Training      => 19,
    Playing       => 20,
    Affection     => 21,
    Attention     => 22,
    Eating        => 23,
    Startled      => 24,
    Meandering    => 25,
    GoTo          => 26,
    Hearing       => 27,
    Greeting      => 28,
    Pawing        => 29,
    Sniffing      => 30,
    Climbing      => 31,
    Drinking      => 32,
    Together      => 33,
    Bewitched     => 34,
    LeafDive      => 35,
    CritterPlay   => 36,
    Yawning       => 37,
    StormingOff   => 38,
    Puzzled       => 39,
    Litterbox     => 40,
    LookingUp     => 41,
    Crying        => 42,
}

/// Encode a `venv` frame.
pub fn encode_venv(env: &HostEnv) -> [u8; 4 + VENV_BODY_LEN] {
    let mut buf = [0u8; 4 + VENV_BODY_LEN];
    buf[0..4].copy_from_slice(&TAG_VENV);
    buf[4] = env.hour;
    buf[5] = env.minute;
    buf[6] = weather_to_wire(env.weather);
    buf[7] = season_to_wire(env.season);
    // The phase in the low bits, then one more than the days into it, so
    // zero (from an older host) means it didn't say, then the eclipse.
    buf[8] = env.moon_phase % 8
        | env.moon_day.map_or(0, |d| (d.min(MOON_DAY_MAX) + 1) << 3)
        | eclipse_to_wire(env.eclipse) << 6;
    buf[9] = env.temperature as u8;
    buf[10] = env.meteor_shower as u8
        | (env.station_owned as u8) << 1
        | (env.station_damaged as u8) << 2
        | (env.telescope_owned as u8) << 3
        | (env.crystal_ball_owned as u8) << 4
        | litterbox_to_wire(env.litterbox_stage) << 5;
    buf[11] = env.room.and_then(scene_id_to_wire).unwrap_or(NO_ROOM);
    buf[12..14].copy_from_slice(&env.plants_hash.to_le_bytes());
    // Holidays: a flag that they're there (so an all-clear set still
    // differs from an older host's zero padding), then the set and year.
    buf[14] = env.holidays.map_or(0, |h| HOLIDAYS_PRESENT | h.0);
    buf[15..17].copy_from_slice(&env.year.to_le_bytes());
    // One more than the day of the year, so zero means not said.
    buf[17..19].copy_from_slice(&env.day_of_year.map_or(0, |d| d + 1).to_le_bytes());
    buf
}

/// Most days into a moon phase a `venv` moon byte carries.
const MOON_DAY_MAX: u8 = crate::time_system::MOON_PHASE_DAYS as u8 - 1;

/// A litterbox's stage as the top three bits of a `venv` flags byte: the
/// lowest is whether it smells (all that older hosts send), the other two
/// how many stages it is past clean, or past smelly.
fn litterbox_to_wire(stage: u8) -> u8 {
    let stage = stage.min(FULL_STAGE);
    match stage.checked_sub(SMELLY_STAGE) {
        Some(past) => 1 | past << 1,
        None => stage << 1,
    }
}

fn litterbox_from_wire(b: u8) -> u8 {
    let past = (b >> 1) & 3;
    if b & 1 != 0 {
        (SMELLY_STAGE + past).min(FULL_STAGE)
    } else {
        past.min(SMELLY_STAGE - 1)
    }
}

/// An eclipse as the top two bits of a `venv` moon byte: 0 none (as older
/// hosts send), 1 a small bite, 2 a big one, 3 total.
fn eclipse_to_wire(e: Option<Eclipse>) -> u8 {
    match e {
        None => 0,
        Some(Eclipse::Partial { deep: false }) => 1,
        Some(Eclipse::Partial { deep: true }) => 2,
        Some(Eclipse::Total) => 3,
    }
}

fn eclipse_from_wire(b: u8) -> Option<Eclipse> {
    match b & 3 {
        1 => Some(Eclipse::Partial { deep: false }),
        2 => Some(Eclipse::Partial { deep: true }),
        3 => Some(Eclipse::Total),
        _ => None,
    }
}

/// Set in a `venv`'s holiday byte when the host sent its holidays.
/// [`crate::holidays::Holiday`] uses the low bits.
const HOLIDAYS_PRESENT: u8 = 0x80;

pub fn decode_venv(data: &[u8]) -> Option<HostEnv> {
    if data.len() < 4 + VENV_BODY_LEN_NO_HOLIDAYS || data[0..4] != TAG_VENV {
        return None;
    }
    let holidays = (data.len() >= 4 + VENV_BODY_LEN_NO_DAY && data[14] & HOLIDAYS_PRESENT != 0)
        .then(|| crate::holidays::Holidays(data[14] & !HOLIDAYS_PRESENT));
    let year = if holidays.is_some() { u16::from_le_bytes([data[15], data[16]]) } else { 0 };
    let day_of_year = (data.len() >= 4 + VENV_BODY_LEN)
        .then(|| u16::from_le_bytes([data[17], data[18]]))
        .and_then(|d| d.checked_sub(1));
    Some(HostEnv {
        hour: data[4],
        minute: data[5],
        weather: weather_from_wire(data[6]),
        season: season_from_wire(data[7]),
        moon_phase: data[8] & 7,
        moon_day: ((data[8] >> 3) & 7).checked_sub(1).filter(|&d| d <= MOON_DAY_MAX),
        eclipse: eclipse_from_wire(data[8] >> 6),
        temperature: data[9] as i8,
        meteor_shower: data[10] & 1 != 0,
        station_owned: data[10] & 2 != 0,
        station_damaged: data[10] & 4 != 0,
        telescope_owned: data[10] & 8 != 0,
        crystal_ball_owned: data[10] & 16 != 0,
        litterbox_stage: litterbox_from_wire(data[10] >> 5),
        room: scene_id_from_wire(data[11]),
        plants_hash: u16::from_le_bytes([data[12], data[13]]),
        holidays,
        year,
        day_of_year,
    })
}

pub fn encode_vwq(room: SceneId) -> Option<[u8; 5]> {
    let mut buf = [0u8; 5];
    buf[0..4].copy_from_slice(&TAG_VWQ);
    buf[4] = scene_id_to_wire(room)?;
    Some(buf)
}

pub fn decode_vwq(data: &[u8]) -> Option<SceneId> {
    if data.len() < 5 || data[0..4] != TAG_VWQ {
        return None;
    }
    scene_id_from_wire(data[4])
}

pub fn encode_vsd(seed: u64) -> [u8; 12] {
    let mut buf = [0u8; 12];
    buf[0..4].copy_from_slice(&TAG_VSD);
    buf[4..12].copy_from_slice(&seed.to_le_bytes());
    buf
}

pub fn decode_vsd(data: &[u8]) -> Option<u64> {
    if data.len() < 12 || data[0..4] != TAG_VSD {
        return None;
    }
    let mut seed = [0u8; 8];
    seed.copy_from_slice(&data[4..12]);
    Some(u64::from_le_bytes(seed))
}

/// One plant as a guest draws it: i16-LE x, u8 y, then seed (3 bits,
/// 7 for none), layer (2 bits) and pot (3 bits), then stage (5 bits) and
/// mirror. Kinds use the save format's frozen ids. A seed kind this firmware
/// doesn't know (from newer firmware) shows as its pot alone rather than
/// dropping the whole room.
pub fn encode_plant(p: &ShownPlant) -> [u8; PLANT_LEN] {
    let seed = p.seed.map(save_v1::seed_id).unwrap_or(7) & 0x07;
    let layer = save_v1::layer_id(p.layer) & 0x03;
    let pot = save_v1::pot_id(p.pot) & 0x07;
    let stage = save_v1::stage_id(p.stage) & 0x1F;
    let [x_lo, x_hi] = p.x.to_le_bytes();
    [x_lo, x_hi, p.y, seed | layer << 3 | pot << 5, stage | (p.mirror as u8) << 5]
}

pub fn decode_plant(b: &[u8]) -> Option<ShownPlant> {
    if b.len() < PLANT_LEN {
        return None;
    }
    let seed = match b[3] & 0x07 {
        7 => None,
        id => save_v1::seed_from_id(id),
    };
    Some(ShownPlant {
        seed,
        stage: save_v1::stage_from_id(b[4] & 0x1F)?,
        layer: save_v1::layer_from_id((b[3] >> 3) & 0x03)?,
        pot: save_v1::pot_from_id(b[3] >> 5)?,
        mirror: b[4] & 0x20 != 0,
        x: i16::from_le_bytes([b[0], b[1]]),
        y: b[2],
    })
}

/// Encode one `vpl ` frame.
pub fn encode_vpl(chunk: &PlantChunk) -> Option<heapless::Vec<u8, FRAME_MAX>> {
    let mut buf = heapless::Vec::new();
    buf.extend_from_slice(&TAG_VPL).ok()?;
    buf.push(scene_id_to_wire(chunk.room)?).ok()?;
    buf.extend_from_slice(&chunk.hash.to_le_bytes()).ok()?;
    buf.push((chunk.index & 0x0F) << 4 | (chunk.count & 0x0F)).ok()?;
    for plant in chunk.plants.iter() {
        buf.extend_from_slice(&encode_plant(plant)).ok()?;
    }
    Some(buf)
}

/// Decode a `vpl ` frame. `None` if anything in it is unknown, so a
/// half-understood room is never drawn.
pub fn decode_vpl(data: &[u8]) -> Option<PlantChunk> {
    if data.len() < VPL_HEAD || data[0..4] != TAG_VPL {
        return None;
    }
    let mut plants = heapless::Vec::new();
    for record in data[VPL_HEAD..].chunks_exact(PLANT_LEN) {
        plants.push(decode_plant(record)?).ok()?;
    }
    Some(PlantChunk {
        room: scene_id_from_wire(data[4])?,
        hash: u16::from_le_bytes([data[5], data[6]]),
        index: data[7] >> 4,
        count: data[7] & 0x0F,
        plants,
    })
}

pub fn encode_vss(x: i32, y: i32, max_life: i32, sx: i32, sy: i32) -> [u8; 4 + VSS_BODY_LEN] {
    let mut buf = [0u8; 4 + VSS_BODY_LEN];
    buf[0..4].copy_from_slice(&TAG_VSS);
    let xb = (x.clamp(i16::MIN as i32, i16::MAX as i32) as i16).to_le_bytes();
    let yb = (y.clamp(i16::MIN as i32, i16::MAX as i32) as i16).to_le_bytes();
    let ml = (max_life.clamp(i16::MIN as i32, i16::MAX as i32) as i16).to_le_bytes();
    buf[4..6].copy_from_slice(&xb);
    buf[6..8].copy_from_slice(&yb);
    buf[8..10].copy_from_slice(&ml);
    buf[10] = sx.clamp(i8::MIN as i32, i8::MAX as i32) as i8 as u8;
    buf[11] = sy.clamp(i8::MIN as i32, i8::MAX as i32) as i8 as u8;
    buf
}

pub struct DecodedVss {
    pub x: i32,
    pub y: i32,
    pub max_life: i32,
    pub sx: i32,
    pub sy: i32,
}

wire_enum_default! {
    Weather, weather_to_wire, weather_from_wire, Weather::Clear;
    Clear    => 0,
    Cloudy   => 1,
    Overcast => 2,
    Windy    => 3,
    Rain     => 4,
    Storm    => 5,
    Snow     => 6,
}

wire_enum_default! {
    Season, season_to_wire, season_from_wire, Season::Spring;
    Winter => 0,
    Spring => 1,
    Summer => 2,
    Fall   => 3,
}

pub fn decode_vss(data: &[u8]) -> Option<DecodedVss> {
    if data.len() < 4 + VSS_BODY_LEN || data[0..4] != TAG_VSS {
        return None;
    }
    Some(DecodedVss {
        x: i16::from_le_bytes([data[4], data[5]]) as i32,
        y: i16::from_le_bytes([data[6], data[7]]) as i32,
        max_life: i16::from_le_bytes([data[8], data[9]]) as i32,
        sx: (data[10] as i8) as i32,
        sy: (data[11] as i8) as i32,
    })
}

/// Encode a `vse ` frame (other sky events: balloons / planes).
pub fn encode_vse(event_idx: u8, going_right: bool, y: i16, speed: f32) -> [u8; 4 + VSE_BODY_LEN] {
    let mut buf = [0u8; 4 + VSE_BODY_LEN];
    buf[0..4].copy_from_slice(&TAG_VSE);
    buf[4] = event_idx;
    buf[5] = if going_right { 1 } else { 0 };
    buf[6..8].copy_from_slice(&y.to_le_bytes());
    // Quantize speed to i8 with 0.25 px/s precision (range +/-31.75).
    let speed_q4 = (speed * 4.0).clamp(i8::MIN as f32, i8::MAX as f32) as i8;
    buf[8] = speed_q4 as u8;
    buf
}

pub struct DecodedVse {
    pub event_idx: u8,
    pub going_right: bool,
    pub y: i16,
    pub speed: f32,
}

// `scene_id_to_wire` likewise returns `Option<u8>` rather than `u8` because
// only `LocationScene`-backed scenes (home rooms and vacations) are
// encodable; minigames, menus, the store, tools, and debug screens are
// intentionally unrepresentable. Append-only: older peers decode unknown
// bytes to `None` and simply stay put.
wire_enum_subset_option! {
    SceneId, scene_id_to_wire, scene_id_from_wire;
    Inside           => 0,
    Outside          => 1,
    Treehouse        => 2,
    Bedroom          => 3,
    Kitchen          => 4,
    Garage           => 5,
    VacationPark     => 6,
    VacationForest   => 7,
    VacationAquarium => 8,
    VacationBeach    => 9,
    Bathroom         => 10,
    Study            => 11,
}

pub fn decode_vse(data: &[u8]) -> Option<DecodedVse> {
    if data.len() < 4 + VSE_BODY_LEN || data[0..4] != TAG_VSE {
        return None;
    }
    Some(DecodedVse {
        event_idx: data[4],
        going_right: data[5] != 0,
        y: i16::from_le_bytes([data[6], data[7]]),
        speed: (data[8] as i8) as f32 / 4.0,
    })
}

/// Encode a `vbd ` frame (birds). Not a kind of `vse `, as older pets would
/// take one they don't know for a balloon.
pub fn encode_vbd(birds: BirdSpawn) -> [u8; 4 + VBD_BODY_LEN] {
    let mut buf = [0u8; 4 + VBD_BODY_LEN];
    buf[0..4].copy_from_slice(&TAG_VBD);
    buf[4] = birds.far as u8 | (birds.going_right as u8) << 1;
    buf[5..9].copy_from_slice(&birds.seed.to_le_bytes());
    buf
}

pub fn decode_vbd(data: &[u8]) -> Option<BirdSpawn> {
    if data.len() < 4 + VBD_BODY_LEN || data[0..4] != TAG_VBD {
        return None;
    }
    Some(BirdSpawn {
        far: data[4] & 1 != 0,
        going_right: data[4] & 2 != 0,
        seed: u32::from_le_bytes([data[5], data[6], data[7], data[8]]),
    })
}

// --- Playdate versions ---------------------------------------------------

/// The playdate protocol this firmware speaks. It goes up only when
/// playdates change in a way older pets would get wrong, not with every
/// release:
///
/// 1. v0.23.0: playdates over Bluetooth. Sends no `ver `.
/// 2. The guest shows the host's place (`venv` grew; `vwq `, `vsd `,
///    `vpl `), the pets do things together (`vtg `), and say which
///    playdates they can join (`ver `). Still plays with 1: its `venv`
///    starts as 1's did, and 1 ignores the frames it doesn't know.
///
/// 3. Games between the two players (`vgi `, `vga `, `vgm `, `vgk `,
///    `vgq `; see [`crate::versus`]), offered only to a pet at 3 or later,
///    and `ver ` also goes over the link as a visit starts. Still plays
///    with 1 and 2, which never see an invite.
/// 4. There's a bathroom. Still plays with the rest, which don't know the
///    room: with one of them, the pets don't wander there or invite each
///    other in (their pet would stay behind).
/// 5. There's a study. As with the bathroom, still plays with the rest.
/// 6. `vst ` sends the pose as two bytes, for more than 256 poses, which
///    moves everything after it. Pets before 6 would misread it, so it
///    plays only with 6 and later.
/// 7. The poses were renumbered, to keep similar ones together in
///    [`ALL_POSES`]. Pets before 7 would show the wrong ones, so it plays
///    only with 7 and later.
///
/// `venv` later grew again, to carry the host's holidays and year, without
/// a bump: older pets read only the bytes they know, and a guest shows no
/// holidays for a host that doesn't send them. Its flags byte later gained
/// the host's telescope and crystal ball the same way: older hosts leave
/// those bits clear (the guest shows neither), older guests never look.
/// So too whether the host's litterbox smells, and later how used it looks
/// (older guests still see whether it smells). Later still it grew the day
/// of the host's year, for where the planets are: a guest shows none for a
/// host that doesn't send it. Birds in the host's sky
/// (`vbd `) needed no bump either: older guests ignore them. Nor did how wet
/// the cat is, on the end of `vst `: older pets ignore it, and one that
/// doesn't send it shows as dry.
pub const PLAYDATE_PROTOCOL: u8 = 7;
/// The first protocol that plays games between players.
pub const VERSUS_PROTOCOL: u8 = 3;
/// The first protocol that knows the bathroom.
pub const BATHROOM_PROTOCOL: u8 = 4;
/// The first protocol that knows the study.
pub const STUDY_PROTOCOL: u8 = 5;
/// The oldest protocol we can still play with. Raise it, noting why
/// above, when a change leaves older pets unable to play with this one;
/// they're then told they need an update.
pub const MIN_PEER_PROTOCOL: u8 = 7;

/// A pet's playdate version, from its `ver ` frames.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PeerVersion {
    pub protocol: u8,
    /// The oldest protocol it plays with.
    pub min_protocol: u8,
    /// Its firmware version (major, minor, patch), to show in messages.
    pub firmware: [u8; 3],
}

impl PeerVersion {
    /// This firmware.
    pub const OURS: Self = Self {
        protocol: PLAYDATE_PROTOCOL,
        min_protocol: MIN_PEER_PROTOCOL,
        firmware: [
            parse_u8(env!("CARGO_PKG_VERSION_MAJOR")),
            parse_u8(env!("CARGO_PKG_VERSION_MINOR")),
            parse_u8(env!("CARGO_PKG_VERSION_PATCH")),
        ],
    };
    /// A pet that sends hellos but never a `ver `: v0.23.0, which tries
    /// to play with anyone.
    pub const LEGACY: Self = Self { protocol: 1, min_protocol: 0, firmware: [0, 23, 0] };
}

const fn parse_u8(s: &str) -> u8 {
    let b = s.as_bytes();
    let mut i = 0;
    let mut n: u8 = 0;
    while i < b.len() {
        n = n * 10 + (b[i] - b'0');
        i += 1;
    }
    n
}

/// Whether two pets can play together.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Compat {
    Ok,
    /// They need an update to play with us.
    PeerTooOld,
    /// We need an update to play with them.
    WeAreTooOld,
}

pub fn compat(ours: &PeerVersion, theirs: &PeerVersion) -> Compat {
    if theirs.protocol < ours.min_protocol {
        Compat::PeerTooOld
    } else if ours.protocol < theirs.min_protocol {
        Compat::WeAreTooOld
    } else {
        Compat::Ok
    }
}

pub fn encode_ver(v: &PeerVersion) -> [u8; 9] {
    let [major, minor, patch] = v.firmware;
    let mut buf = [0u8; 9];
    buf[0..4].copy_from_slice(&TAG_VER);
    buf[4..9].copy_from_slice(&[v.protocol, v.min_protocol, major, minor, patch]);
    buf
}

/// Decode a `ver ` frame. Later versions may add to the body.
pub fn decode_ver(data: &[u8]) -> Option<PeerVersion> {
    if data.len() < 9 || data[0..4] != TAG_VER {
        return None;
    }
    Some(PeerVersion { protocol: data[4], min_protocol: data[5], firmware: [data[6], data[7], data[8]] })
}

// --- Doing things together -------------------------------------------------

/// A `vtg ` frame: something to do together, or calling it off.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TogetherMsg {
    Start(Pick),
    Stop,
}

pub fn encode_vtg(msg: &TogetherMsg) -> [u8; 8] {
    let mut buf = [0u8; 8];
    buf[0..4].copy_from_slice(&TAG_VTG);
    match msg {
        TogetherMsg::Start(p) => {
            let flags = p.host_leads as u8 | (p.friendly as u8) << 1;
            buf[4..8].copy_from_slice(&[p.activity.to_wire(), flags, p.secs, p.seed]);
        }
        TogetherMsg::Stop => buf[4] = VTG_STOP,
    }
    buf
}

/// Decode a `vtg ` frame. An activity this firmware doesn't know (a later
/// one's) is `None`, as is anything that isn't one.
pub fn decode_vtg(data: &[u8]) -> Option<TogetherMsg> {
    if data.len() < 8 || data[0..4] != TAG_VTG {
        return None;
    }
    if data[4] == VTG_STOP {
        return Some(TogetherMsg::Stop);
    }
    Some(TogetherMsg::Start(Pick {
        activity: Activity::from_wire(data[4])?,
        host_leads: data[5] & 1 != 0,
        friendly: data[5] & 2 != 0,
        secs: data[6],
        seed: data[7],
    }))
}

pub fn encode_vfr(secs: f32) -> [u8; 6] {
    let mut buf = [0u8; 6];
    buf[0..4].copy_from_slice(&TAG_VFR);
    buf[4..6].copy_from_slice(&(secs.clamp(0.0, u16::MAX as f32) as u16).to_le_bytes());
    buf
}

pub fn decode_vfr(data: &[u8]) -> Option<f32> {
    if data.len() < 6 || data[0..4] != TAG_VFR {
        return None;
    }
    Some(u16::from_le_bytes([data[4], data[5]]) as f32)
}

// --- Games between players (see [`crate::versus`]) ------------------------

/// A game invite during a playdate. Body: u8 match id, u8 game (see
/// [`crate::versus::Game`]), u32-LE seed both sides deal from. Repeated
/// until answered or called off.
pub const TAG_VGI: [u8; 4] = *b"vgi ";
/// The answer to a `vgi `. Body: u8 match id, u8 1 for yes, 0 for no.
pub const TAG_VGA: [u8; 4] = *b"vga ";
/// Part of a message within a match. Body: u8 match id, u16-LE sequence
/// number, u8 part (index in the high nibble, count in the low), then up
/// to [`VGM_PART_MAX`] bytes of the message.
pub const TAG_VGM: [u8; 4] = *b"vgm ";
/// How far a match's messages have arrived. Body: u8 match id, u16-LE the
/// sequence number expected next. Also sent now and then as a heartbeat.
pub const TAG_VGK: [u8; 4] = *b"vgk ";
/// Leaving a match, or there's no such match here. Body: u8 match id, u8
/// [`QuitReason`].
pub const TAG_VGQ: [u8; 4] = *b"vgq ";

const VGM_HEAD: usize = 4 + 4;
/// Message bytes in one `vgm ` frame.
pub const VGM_PART_MAX: usize = FRAME_MAX - VGM_HEAD;

/// Why a `vgq ` was sent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QuitReason {
    /// The player left the game (or called off the invite).
    Left,
    /// No such match here: the game was left, or an answer came too late.
    NotHere,
}

wire_enum_default! {
    QuitReason, quit_to_wire, quit_from_wire, QuitReason::Left;
    Left    => 0,
    NotHere => 1,
}

pub fn encode_vgi(id: u8, game: u8, seed: u32) -> [u8; 10] {
    let mut buf = [0u8; 10];
    buf[0..4].copy_from_slice(&TAG_VGI);
    buf[4] = id;
    buf[5] = game;
    buf[6..10].copy_from_slice(&seed.to_le_bytes());
    buf
}

/// Decode a `vgi `: (match id, game byte, seed).
pub fn decode_vgi(data: &[u8]) -> Option<(u8, u8, u32)> {
    if data.len() < 10 || data[0..4] != TAG_VGI {
        return None;
    }
    Some((data[4], data[5], u32::from_le_bytes([data[6], data[7], data[8], data[9]])))
}

pub fn encode_vga(id: u8, yes: bool) -> [u8; 6] {
    let mut buf = [0u8; 6];
    buf[0..4].copy_from_slice(&TAG_VGA);
    buf[4] = id;
    buf[5] = yes as u8;
    buf
}

/// Decode a `vga `: (match id, yes).
pub fn decode_vga(data: &[u8]) -> Option<(u8, bool)> {
    if data.len() < 6 || data[0..4] != TAG_VGA {
        return None;
    }
    Some((data[4], data[5] != 0))
}

/// One part of a match message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MsgPart {
    pub id: u8,
    pub seq: u16,
    pub index: u8,
    pub count: u8,
    pub bytes: heapless::Vec<u8, VGM_PART_MAX>,
}

pub fn encode_vgm(part: &MsgPart) -> heapless::Vec<u8, FRAME_MAX> {
    let mut buf = heapless::Vec::new();
    let _ = buf.extend_from_slice(&TAG_VGM);
    let _ = buf.push(part.id);
    let _ = buf.extend_from_slice(&part.seq.to_le_bytes());
    let _ = buf.push((part.index & 0x0F) << 4 | (part.count & 0x0F));
    let _ = buf.extend_from_slice(&part.bytes);
    buf
}

pub fn decode_vgm(data: &[u8]) -> Option<MsgPart> {
    if data.len() < VGM_HEAD || data[0..4] != TAG_VGM {
        return None;
    }
    let (index, count) = (data[7] >> 4, data[7] & 0x0F);
    if count == 0 || index >= count {
        return None;
    }
    Some(MsgPart {
        id: data[4],
        seq: u16::from_le_bytes([data[5], data[6]]),
        index,
        count,
        bytes: heapless::Vec::from_slice(&data[VGM_HEAD..]).ok()?,
    })
}

pub fn encode_vgk(id: u8, next: u16) -> [u8; 7] {
    let mut buf = [0u8; 7];
    buf[0..4].copy_from_slice(&TAG_VGK);
    buf[4] = id;
    buf[5..7].copy_from_slice(&next.to_le_bytes());
    buf
}

/// Decode a `vgk `: (match id, next sequence number expected).
pub fn decode_vgk(data: &[u8]) -> Option<(u8, u16)> {
    if data.len() < 7 || data[0..4] != TAG_VGK {
        return None;
    }
    Some((data[4], u16::from_le_bytes([data[5], data[6]])))
}

pub fn encode_vgq(id: u8, reason: QuitReason) -> [u8; 6] {
    let mut buf = [0u8; 6];
    buf[0..4].copy_from_slice(&TAG_VGQ);
    buf[4] = id;
    buf[5] = quit_to_wire(reason);
    buf
}

/// Decode a `vgq `: (match id, reason).
pub fn decode_vgq(data: &[u8]) -> Option<(u8, QuitReason)> {
    if data.len() < 6 || data[0..4] != TAG_VGQ {
        return None;
    }
    Some((data[4], quit_from_wire(data[5])))
}

/// The match id a match frame (`vgm `, `vgk `, `vgq `, `vga `) is about,
/// for answering one that isn't ours.
pub fn match_frame_id(data: &[u8]) -> Option<u8> {
    let tag = data.get(..4)?;
    if tag == TAG_VGM || tag == TAG_VGK || tag == TAG_VGQ || tag == TAG_VGA {
        data.get(4).copied()
    } else {
        None
    }
}
