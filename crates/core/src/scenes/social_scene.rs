//! Social menu: peer discovery and playdate handshake.
//!
//! State machine:
//!
//! ```text
//!                          [B]
//!  +-------------------+ <-----+
//!  |     Browsing      |       |
//!  +---------+---------+       |
//!            | A on nearby     | vno / timeout
//!            v                 |
//!  +-------------------+-------+
//!  |     Inviting      |---vok-+---> visit (Some) + change_scene(Inside)
//!  +-------------------+
//!
//!  +-------------------+
//!  |  Browsing on vreq |---> Invited (popup)
//!  +-------------------+
//!            | A on prompt  -> send vok, visit (Some), change_scene(Inside)
//!            | B on prompt  -> send vno -> back to Browsing
//! ```
//!
//! Wire format: binary tags defined in [`crate::social_msg`] (`hi  `,
//! `vreq`, `vok `, `vno `), sent over Bluetooth by [`crate::social_link`].
//! Discovery broadcasts a hello every 2 s; nearby peers age out after 6 s
//! without a fresh hello; an outgoing invite is repeated every 2 s and
//! times out after 10 s, and the prompt it raises after 8 s.
//!
//! Any frame can be missed on the air, so the handshake doesn't hinge on
//! one: the invite repeats, and if the `vok` is lost the inviter still
//! joins when it hears the invitee waiting for the link (`vwt `). Once
//! the visit starts, the two pets connect and nothing more is lost (see
//! [`crate::ble::social`]).
//!
//! Session handoff: the scene holds an interactive social session while
//! open, and a successful handshake starts a second one for the visit, so
//! the link stays up after this scene exits. `end_visit` stops that one.

use core::fmt::Write as _;

use embedded_graphics::prelude::Point;
use heapless::{String, Vec};
use crate::t;

use crate::{
    context::{GameContext, VisitRole, VisitState, PET_NAME_MAX},
    social_link::{self, Listen, PeerAddr},
    social_msg::{
        self, compat, Compat, PeerVersion, PetId, PetName, NAMED_FRAME_MAX, TAG_HELLO, TAG_VNO, TAG_VOK, TAG_VREQ,
        TAG_VST, TAG_VWAIT,
    },
    input::{Button, Buttons},
    render::Renderer,
    scene::{Scene, SceneId},
    scenes::versus::{Lobby, LobbyOut},
    ui::{
        confirm::{Confirm, ConfirmResult},
        menu::{Menu, MenuItem, MenuResult},
        popup::Popup,
    },
    versus::Game,
};

/// What a row of the playdate menu does.
#[derive(Clone, Copy)]
enum VisitAction {
    Play(Game),
    End,
}

const fn game_row(game: Game, label: &'static str) -> MenuItem<VisitAction> {
    MenuItem { label, icon: None, submenu: None, action: Some(VisitAction::Play(game)), confirm: None, confirm_on_vacation: None }
}

/// The games, in the Games menu's order. Scratch stays untranslated there
/// too (t!("Scratch") is the verb).
const VISIT_GAMES: &[MenuItem<VisitAction>] = &[
    game_row(Game::Scratch, "Scratch"),
    game_row(Game::TicTacToe, t!("TicTacToe")),
    game_row(Game::Reversi, t!("Reversi")),
    game_row(Game::HideSeek, t!("Hide & Seek")),
    game_row(Game::Purrimeter, t!("Purrimeter")),
];

/// During a playdate with a pet that plays games with us.
const VISIT_MENU: &[MenuItem<VisitAction>] = &[
    MenuItem { label: t!("Play a game"), icon: None, submenu: Some(VISIT_GAMES), action: None, confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("End visit"), icon: None, submenu: None, action: Some(VisitAction::End), confirm: Some(t!("End visit?")), confirm_on_vacation: None },
];

const HELLO_INTERVAL: f32 = 2.0;
const NEARBY_TIMEOUT: f32 = 6.0;
const INVITE_TIMEOUT: f32 = 10.0;
/// While inviting, the invite goes out again this often, in case it was
/// missed. The invitee ignores repeats while its prompt is up.
const INVITE_RESEND: f32 = 2.0;
/// How long the invitee's prompt stays up: a little under the inviter's
/// wait, so a last-moment yes still arrives while the inviter listens.
const ANSWER_TIMEOUT: f32 = INVITE_TIMEOUT - 2.0;
/// After declining, repeats of the same invite still in the air are
/// ignored for this long.
const DECLINED_IGNORE: f32 = INVITE_TIMEOUT;

/// A pet that has sent this many hellos without ever a `ver ` is taken to
/// be from before versions were sent (v0.23.0). Its first `ver ` may
/// simply not have arrived yet, so not after the first one.
const UNVERSIONED_HELLOS: u8 = 3;
/// How long a "needs an update" message stays up unless dismissed.
const NOTICE_SECS: f32 = 4.0;

const MAX_NEARBY: usize = 5;
const LINE_HEIGHT: i32 = 8;
const LINES_VISIBLE: usize = 5;

#[derive(Clone)]
struct NearbyEntry {
    addr: PeerAddr,
    id: PetId,
    name: PetName,
    /// Seconds since the last `hi  ` from this peer; entries with
    /// `since_hello > NEARBY_TIMEOUT` are pruned each frame.
    since_hello: f32,
    /// Its playdate version, once a `ver ` has arrived.
    version: Option<PeerVersion>,
    /// Hellos heard while `version` is unknown.
    unversioned_hellos: u8,
}

impl NearbyEntry {
    /// Whether we can play together, once we know. A pet whose version
    /// hasn't arrived yet counts as able to.
    fn compat(&self) -> Compat {
        let theirs = match self.version {
            Some(v) => v,
            None if self.unversioned_hellos >= UNVERSIONED_HELLOS => PeerVersion::LEGACY,
            None => return Compat::Ok,
        };
        compat(&PeerVersion::OURS, &theirs)
    }

    /// What to tell the player when we can't play together.
    fn notice(&self) -> Option<String<64>> {
        let mut text = String::new();
        match self.compat() {
            Compat::Ok => return None,
            Compat::PeerTooOld => {
                let _ = write!(text, "{}{}", self.name.as_str(), t!(" needs an update to play."));
            }
            Compat::WeAreTooOld => {
                let [major, minor, patch] = self.version.map_or([0; 3], |v| v.firmware);
                let _ = write!(
                    text,
                    "{}{} (v{}.{}.{})",
                    t!("Update to play with "),
                    self.name.as_str(),
                    major,
                    minor,
                    patch
                );
            }
        }
        Some(text)
    }
}

enum State {
    Browsing,
    Inviting {
        peer_addr: PeerAddr,
        peer_id: PetId,
        peer_name: PetName,
        elapsed: f32,
        /// Seconds since the invite last went out.
        since_sent: f32,
    },
    Invited {
        peer_addr: PeerAddr,
        peer_id: PetId,
        peer_name: PetName,
        /// Seconds the confirm has been on screen. Past
        /// [`ANSWER_TIMEOUT`] the prompt vanishes on its own (and sends a
        /// `vno`).
        elapsed: f32,
    },
    /// Active playdate. The user navigated back into the Social menu
    /// to leave. Shows an "End visit?" confirm; A ends, B returns to
    /// the previous scene without disturbing the visit.
    Visiting,
    /// Active playdate with a pet that plays games with us: "Play a game"
    /// or "End visit".
    VisitMenu,
    /// Inviting the other player to a game, from the playdate menu.
    GameInvite(Lobby),
}

pub struct SocialScene {
    state: State,
    nearby: Vec<NearbyEntry, MAX_NEARBY>,
    selected: usize,
    hello_timer: f32,
    /// A pet whose invite we just turned down, and for how much longer
    /// its repeats are ignored.
    declined: Option<(PeerAddr, f32)>,
    /// Shared yes/no dialog used both for incoming `vreq` invites
    /// (Invited state) and the leave-visit prompt (Visiting state).
    confirm: Confirm,
    visit_menu: Menu<VisitAction>,
    /// A "needs an update" message over the list, and how much longer
    /// it stays.
    notice: Option<f32>,
    popup: Popup,
}

impl SocialScene {
    pub fn new() -> Self {
        Self {
            state: State::Browsing,
            nearby: Vec::new(),
            selected: 0,
            hello_timer: 0.0,
            declined: None,
            confirm: Confirm::new(),
            visit_menu: Menu::new(VISIT_MENU),
            notice: None,
            popup: Popup::new(10, 14, 108, 36),
        }
    }

    fn broadcast_hello(&mut self, ctx: &mut GameContext) {
        self.send_named(ctx, None, TAG_HELLO);
        // Which playdates we can join goes alongside; pets that don't
        // know the frame ignore it.
        social_link::send_broadcast(ctx, &social_msg::encode_ver(&PeerVersion::OURS));
    }

    fn show_notice(&mut self, text: &str) {
        self.popup.set_text(text, true, true);
        self.popup.fit_height(24, 32);
        self.notice = Some(NOTICE_SECS);
    }

    /// Send a named frame (our name and id) to `to`, or to everyone.
    fn send_named(&self, ctx: &GameContext, to: Option<PeerAddr>, tag: [u8; 4]) {
        let mut buf = [0u8; NAMED_FRAME_MAX];
        let n = social_msg::encode_named(tag, ctx.pet_name.as_str(), &social_link::own_pet_id(ctx), &mut buf);
        match to {
            Some(addr) => social_link::send_to(ctx, addr, &buf[..n]),
            None => social_link::send_broadcast(ctx, &buf[..n]),
        }
    }

    /// Add or refresh a peer in the nearby list. Drops on overflow
    /// rather than evicting; a missing peer just won't appear in the
    /// list until an older entry ages out.
    fn note_hello(&mut self, addr: PeerAddr, id: PetId, name: PetName) {
        if let Some(entry) = self.nearby.iter_mut().find(|e| e.addr == addr) {
            entry.id = id;
            entry.name = name;
            entry.since_hello = 0.0;
            if entry.version.is_none() {
                entry.unversioned_hellos = entry.unversioned_hellos.saturating_add(1);
            }
            return;
        }
        let entry = NearbyEntry {
            addr,
            id,
            name,
            since_hello: 0.0,
            version: None,
            unversioned_hellos: 1,
        };
        let _ = self.nearby.push(entry);
    }

    /// Tick `since_hello` on every entry, drop the stale ones, and clamp
    /// `selected` so the cursor never points past the end.
    fn prune_nearby(&mut self, dt: f32) {
        for e in self.nearby.iter_mut() {
            e.since_hello += dt;
        }
        self.nearby.retain(|e| e.since_hello <= NEARBY_TIMEOUT);
        if !self.nearby.is_empty() && self.selected >= self.nearby.len() {
            self.selected = self.nearby.len() - 1;
        }
    }

    fn drain_and_dispatch(&mut self, ctx: &mut GameContext) {
        let inbox = social_link::drain();
        for item in inbox.iter() {
            let src = item.src;
            let data = &item.data[..];
            if let Some((name, id)) = social_msg::decode_named(TAG_HELLO, data) {
                self.note_hello(src, id, name);
                continue;
            }
            if let Some(version) = social_msg::decode_ver(data) {
                if let Some(entry) = self.nearby.iter_mut().find(|e| e.addr == src) {
                    entry.version = Some(version);
                }
                continue;
            }
            if let Some((name, id)) = social_msg::decode_named(TAG_VREQ, data) {
                self.handle_vreq(ctx, src, id, name);
                continue;
            }
            if let Some((name, id)) = social_msg::decode_named(TAG_VOK, data) {
                self.handle_vok(ctx, src, id, name);
                continue;
            }
            if social_msg::matches_tag(TAG_VNO, data) {
                self.handle_vno(src);
                continue;
            }
            if social_msg::matches_tag(TAG_VST, data) || social_msg::matches_tag(TAG_VWAIT, data) {
                self.handle_visit_traffic(ctx, src);
                continue;
            }
            // Other tags belong to the visit runtime (Phase 5).
        }
    }

    fn handle_vreq(&mut self, ctx: &mut GameContext, src: PeerAddr, id: PetId, name: PetName) {
        // Only honor invites while Browsing. If we're already
        // inviting someone or showing a prompt, the new request is
        // dropped. The other side will see an invite timeout.
        if !matches!(self.state, State::Browsing) {
            return;
        }
        if self.declined.is_some_and(|(addr, _)| addr == src) {
            return;
        }
        // A pet we can't play with: say why, and answer no (which even
        // pets from before versions understand) so it isn't left waiting.
        if let Some(text) = self.nearby.iter().find(|e| e.addr == src).and_then(NearbyEntry::notice) {
            self.send_vno(ctx, src);
            self.declined = Some((src, DECLINED_IGNORE));
            self.show_notice(text.as_str());
            return;
        }
        let mut prompt: String<32> = String::new();
        let _ = prompt.push_str(name.as_str());
        let _ = prompt.push_str(t!(" wants to play!"));
        self.confirm.open(prompt.as_str());
        self.state = State::Invited {
            peer_addr: src,
            peer_id: id,
            peer_name: name,
            elapsed: 0.0,
        };
    }

    fn handle_vok(&mut self, ctx: &mut GameContext, src: PeerAddr, id: PetId, name: PetName) {
        let State::Inviting { peer_addr, .. } = &self.state else {
            return;
        };
        if *peer_addr != src {
            return;
        }
        self.start_visit(ctx, src, id, name, VisitRole::Inviter);
    }

    /// The invited pet is waiting for our link or already sending visit
    /// updates: it said yes, but its `vok` didn't reach us. Join it.
    fn handle_visit_traffic(&mut self, ctx: &mut GameContext, src: PeerAddr) {
        let State::Inviting { peer_addr, peer_id, peer_name, .. } = &self.state else {
            return;
        };
        if *peer_addr != src {
            return;
        }
        let (id, name) = (*peer_id, peer_name.clone());
        self.start_visit(ctx, src, id, name, VisitRole::Inviter);
    }

    fn handle_vno(&mut self, src: PeerAddr) {
        let State::Inviting { peer_addr, .. } = &self.state else {
            return;
        };
        if *peer_addr != src {
            return;
        }
        self.state = State::Browsing;
    }

    fn send_vno(&mut self, ctx: &mut GameContext, addr: PeerAddr) {
        social_link::send_to(ctx, addr, &social_msg::encode_empty(TAG_VNO));
    }

    fn start_visit(
        &mut self,
        ctx: &mut GameContext,
        peer_addr: PeerAddr,
        peer_id: PetId,
        peer_name: PetName,
        role: VisitRole,
    ) {
        // Its `ver `, if one came; the visit's first room sends ours over
        // the link as well, in case one went missing.
        let peer_protocol = self
            .nearby
            .iter()
            .find(|e| e.addr == peer_addr)
            .and_then(|e| e.version)
            .unwrap_or(PeerVersion::LEGACY)
            .protocol;
        log!(Social, "playdate started, as the {:?} (their protocol {})", role, peer_protocol);
        ctx.visit = Some(VisitState {
            peer_addr,
            peer_id,
            peer_name,
            role,
            play_time: 0.0,
            greeted: false,
            room: Default::default(),
            guest: None,
            peer_protocol,
        });
        // The invitee is the guest at the inviter's place.
        if role == VisitRole::Invitee {
            crate::visit_world::begin_guest(ctx);
        }
        // The visit holds its own session so the link survives this
        // scene's `exit` (which stops the one it started in `enter`).
        // `end_visit` stops this one.
        social_link::start_session(ctx, Listen::Interactive);
    }

    fn draw_browsing(&self, renderer: &mut Renderer) {
        renderer.draw_text(t!("Social"), Point::new(0, 0));

        if self.nearby.is_empty() {
            renderer.draw_text(t!("No cats nearby..."), Point::new(0, 18));
        } else {
            for (i, entry) in self.nearby.iter().take(LINES_VISIBLE).enumerate() {
                let mut row: String<24> = String::new();
                let arrow = if i == self.selected { '>' } else { ' ' };
                // "!" marks a pet we can't play with until one of us
                // updates; inviting it says which.
                let mark = if entry.compat() == Compat::Ok { "" } else { " !" };
                let _ = write!(&mut row, "{}{}{}", arrow, entry.name.as_str(), mark);
                renderer.draw_text(row.as_str(), Point::new(0, 14 + i as i32 * LINE_HEIGHT));
            }
        }

        renderer.draw_text(t!("A=invite  B=back"), Point::new(0, 56));
    }

    fn draw_inviting(&self, renderer: &mut Renderer, peer_name: &str, _elapsed: f32) {
        renderer.draw_text(t!("Inviting..."), Point::new(0, 0));
        renderer.draw_text(peer_name, Point::new(0, 16));
        renderer.draw_text(t!("Waiting..."), Point::new(0, 32));
        renderer.draw_text(t!("B=cancel"), Point::new(0, 56));
    }
}

impl Scene for SocialScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        self.nearby.clear();
        self.selected = 0;
        self.hello_timer = 0.0;
        self.declined = None;
        social_link::start_session(ctx, Listen::Interactive);
        // If we arrived while a visit is already in progress (the
        // user re-opened the menu mid-playdate), jump straight to
        // Visiting and offer to leave.
        if crate::scenes::versus::can_play(ctx) {
            self.state = State::VisitMenu;
            self.visit_menu.reset_to(VISIT_MENU);
        } else if ctx.visit.is_some() {
            self.state = State::Visiting;
            self.confirm.open(t!("End visit?"));
        } else {
            self.state = State::Browsing;
        }
    }

    fn exit(&mut self, ctx: &mut GameContext) {
        // Always stop the session this scene started in `enter`. A
        // visit holds its own, so the link stays up for it regardless.
        social_link::stop_session(ctx, Listen::Interactive);
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        dt: f32,
    ) -> Option<SceneId> {
        // Periodic hello broadcast while browsing or inviting (so
        // others can still see us). Suppressed during an Invited
        // prompt since responding to that takes priority.
        if !matches!(self.state, State::Invited { .. }) {
            self.hello_timer += dt;
            if self.hello_timer >= HELLO_INTERVAL {
                self.hello_timer -= HELLO_INTERVAL;
                self.broadcast_hello(ctx);
            }
        }

        if let Some((_, left)) = self.declined.as_mut() {
            *left -= dt;
            if *left <= 0.0 {
                self.declined = None;
            }
        }

        // An invite reads the radio itself.
        if !matches!(self.state, State::GameInvite(_)) {
            self.drain_and_dispatch(ctx);
        }
        self.prune_nearby(dt);

        // A "needs an update" message: A or B (or time) clears it.
        if let Some(left) = self.notice.as_mut() {
            *left -= dt;
            let dismissed = buttons.was_just_pressed(Button::A) || buttons.was_just_pressed(Button::B);
            if *left <= 0.0 || dismissed {
                self.notice = None;
            }
            if dismissed || self.notice.is_some() {
                return None;
            }
        }

        match &mut self.state {
            State::Browsing => {
                if buttons.was_just_pressed(Button::B) {
                    return Some(ctx.last_main_scene);
                }
                if !self.nearby.is_empty() {
                    if buttons.was_just_pressed(Button::Up) && self.selected > 0 {
                        self.selected -= 1;
                    }
                    if buttons.was_just_pressed(Button::Down)
                        && self.selected + 1 < self.nearby.len()
                    {
                        self.selected += 1;
                    }
                    if buttons.was_just_pressed(Button::A) {
                        let entry = self.nearby[self.selected].clone();
                        if let Some(text) = entry.notice() {
                            self.show_notice(text.as_str());
                            return None;
                        }
                        self.send_named(ctx, Some(entry.addr), TAG_VREQ);
                        self.state = State::Inviting {
                            peer_addr: entry.addr,
                            peer_id: entry.id,
                            peer_name: entry.name,
                            elapsed: 0.0,
                            since_sent: 0.0,
                        };
                    }
                }
            }
            State::Inviting { peer_addr, elapsed, since_sent, .. } => {
                *elapsed += dt;
                *since_sent += dt;
                let timed_out = *elapsed >= INVITE_TIMEOUT;
                if timed_out || buttons.was_just_pressed(Button::B) {
                    self.state = State::Browsing;
                } else if *since_sent >= INVITE_RESEND {
                    *since_sent = 0.0;
                    let addr = *peer_addr;
                    self.send_named(ctx, Some(addr), TAG_VREQ);
                }
            }
            State::Visiting => {
                match self.confirm.handle_input(buttons) {
                    ConfirmResult::Confirmed => {
                        // Ending the visit stages the walk home.
                        social_link::end_visit(ctx, true);
                        return Some(ctx.pending_scene.take().unwrap_or(ctx.last_main_scene));
                    }
                    ConfirmResult::Cancelled => {
                        return Some(ctx.last_main_scene);
                    }
                    ConfirmResult::Pending => {}
                }
            }
            State::VisitMenu => match self.visit_menu.handle_input(buttons, false) {
                MenuResult::Continue => {}
                MenuResult::Closed => return Some(ctx.last_main_scene),
                MenuResult::Action(VisitAction::End) => {
                    social_link::end_visit(ctx, true);
                    return Some(ctx.pending_scene.take().unwrap_or(ctx.last_main_scene));
                }
                MenuResult::Action(VisitAction::Play(game)) => {
                    self.state = State::GameInvite(Lobby::invite(ctx, game));
                }
            },
            State::GameInvite(lobby) => match lobby.update(ctx, buttons, dt) {
                LobbyOut::Pending => {}
                LobbyOut::Play(m) => {
                    ctx.versus = Some(m);
                    return Some(m.game.scene());
                }
                // Only the games themselves offer the pet.
                LobbyOut::Cancel | LobbyOut::Pet => self.state = State::VisitMenu,
                LobbyOut::Go(next) => return Some(next),
            },
            State::Invited {
                peer_addr, peer_id, elapsed, ..
            } => {
                *elapsed += dt;
                let (addr, id) = (*peer_addr, *peer_id);
                let timed_out = *elapsed >= ANSWER_TIMEOUT;
                let input = self.confirm.handle_input(buttons);
                match (input, timed_out) {
                    (ConfirmResult::Confirmed, _) => {
                        self.send_named(ctx, Some(addr), TAG_VOK);
                        let name = if let State::Invited { peer_name, .. } = &self.state {
                            peer_name.clone()
                        } else {
                            PetName::new()
                        };
                        self.start_visit(ctx, addr, id, name, VisitRole::Invitee);
                    }
                    (ConfirmResult::Cancelled, _) | (ConfirmResult::Pending, true) => {
                        // Either the player declined or the prompt
                        // aged out just ahead of the inviter's own
                        // timer. Either way, drop back to Browsing
                        // and tell the inviter so they aren't left
                        // staring at "Inviting...".
                        self.send_vno(ctx, addr);
                        self.declined = Some((addr, DECLINED_IGNORE));
                        self.confirm.close();
                        self.state = State::Browsing;
                    }
                    (ConfirmResult::Pending, false) => {}
                }
            }
        }

        // A successful handshake (either side) sets `ctx.visit`
        // during dispatch or input handling above. Return the scene
        // swap here so it actually fires.
        if ctx.visit.is_some() && matches!(self.state, State::Browsing | State::Inviting { .. } | State::Invited { .. }) {
            // Walk over to the host's house first, then into its
            // living room.
            ctx.trip = Some(crate::scenes::travel_scene::Trip { home: false, then: SceneId::Inside });
            return Some(SceneId::Travel);
        }
        None
    }

    fn draw(&self, _ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        match &self.state {
            State::Browsing => {
                self.draw_browsing(renderer);
                if self.notice.is_some() {
                    self.popup.draw(renderer, false);
                }
            }
            State::Inviting {
                peer_name, elapsed, ..
            } => self.draw_inviting(renderer, peer_name.as_str(), *elapsed),
            State::Invited { .. } | State::Visiting => {
                self.confirm.draw(renderer);
            }
            State::VisitMenu => self.visit_menu.draw(renderer),
            State::GameInvite(lobby) => lobby.draw(renderer),
        }
    }
}

// Silence unused-import warnings until phase 5 reaches in here.
#[allow(dead_code)]
const _: usize = PET_NAME_MAX;
