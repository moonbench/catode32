//! Playing a game against the other player on a playdate (see
//! [`crate::versus`]), for the games that offer it: the lobby a game (or
//! the Social menu) opens with, to pick who to play and invite them, and
//! [`Versus`], the match a game then plays over.
//!
//! While either is up the game reads the radio instead of a room, so both
//! keep the playdate going as a room would: anything from the other pet
//! counts as company, a goodbye ends the visit, and so does a long
//! silence, after which the game goes where `end_visit` sends it.

use embedded_graphics::prelude::Point;
use heapless::{Deque, String, Vec};

use crate::{
    context::{GameContext, VisitRole},
    i18n::substitute,
    input::{Button, Buttons},
    render::Renderer,
    scene::SceneId,
    scenes::minigame,
    social_link::{self, InboxItem, INBOX_CAPACITY},
    social_msg::{self, PetName, QuitReason},
    t,
    ui::{
        menu::{draw_menu_row, DEFAULT_CONTENT_WIDTH, ROW_HEIGHT},
        popup::Popup,
    },
    versus::{decode_ready, ready_msg, Event, Game, Link, Match, Msg, ReadyGate},
};

/// How long an invite waits for an answer.
pub const INVITE_TIMEOUT_S: f32 = 30.0;
/// How long the invited player's prompt stays up: a little under the
/// inviter's wait, so a last-moment yes still arrives while it listens.
pub const ANSWER_TIMEOUT_S: f32 = INVITE_TIMEOUT_S - 2.0;
/// The invite goes out again this often while it waits: the other player
/// sees it once they're back in a room.
const INVITE_RESEND_S: f32 = 1.0;
/// How long a "said no" or "didn't answer" stays up unless dismissed.
const NOTICE_S: f32 = 3.0;

/// There's a playdate, and the other pet can play games with us.
pub fn can_play(ctx: &GameContext) -> bool {
    ctx.visit.as_ref().is_some_and(|v| v.versus())
}

/// The other pet's frames since last time, keeping the playdate going (or
/// ending it) as a room would.
fn pump(ctx: &mut GameContext, silence: &mut f32, dt: f32) -> Vec<InboxItem, INBOX_CAPACITY> {
    let inbox = social_link::drain();
    let mut out = Vec::new();
    let Some(peer) = ctx.visit.as_ref().map(|v| v.peer_addr) else {
        return out;
    };
    *silence += dt;
    for item in inbox {
        if item.src != peer {
            continue;
        }
        *silence = 0.0;
        if social_msg::matches_tag(social_msg::TAG_VBYE, &item.data) {
            social_link::end_visit(ctx, false);
            return Vec::new();
        }
        let _ = out.push(item);
    }
    if *silence >= social_link::VISIT_SILENCE_S {
        social_link::end_visit(ctx, false);
        return Vec::new();
    }
    out
}

/// Where to go once the playdate has ended: the trip home `end_visit`
/// staged.
fn after_visit(ctx: &mut GameContext) -> Option<SceneId> {
    if ctx.visit.is_some() {
        return None;
    }
    Some(ctx.pending_scene.take().unwrap_or(ctx.last_main_scene))
}

fn send(ctx: &GameContext, frame: &[u8]) {
    if let Some(addr) = ctx.visit.as_ref().map(|v| v.peer_addr) {
        social_link::send_to(ctx, addr, frame);
    }
}

fn peer_name(ctx: &GameContext) -> PetName {
    ctx.visit.as_ref().map(|v| v.peer_name.clone()).unwrap_or_default()
}

/// `template` with `{name}` filled in.
fn named(template: &str, name: &str) -> String<64> {
    let mut out = String::new();
    substitute(&mut out, template, &[("name", name)]);
    out
}

/// A message in a box over the screen. Built as it's drawn, so a scene
/// doesn't carry a popup's buffer for a message it rarely shows.
fn draw_notice(renderer: &mut Renderer, template: &str, name: &str) {
    let mut popup = Popup::new(10, 14, 108, 36);
    popup.set_text(named(template, name).as_str(), true, true);
    popup.fit_height(24, 32);
    popup.draw(renderer, false);
}

/// What the lobby decided.
pub enum LobbyOut {
    Pending,
    /// Play the pet, as without a playdate.
    Pet,
    /// The other player said yes.
    Play(Match),
    /// Back out of inviting (the Social menu's).
    Cancel,
    /// Leave: B on the chooser, or the playdate ended.
    Go(SceneId),
}

enum Phase {
    /// "vs Pet" or "vs <name>".
    Choose { sel: usize },
    Inviting { m: Match, elapsed: f32, resend: f32 },
    Notice { text: &'static str, left: f32 },
}

/// Picking who to play, and inviting the other player.
pub struct Lobby {
    game: Game,
    phase: Phase,
    /// Opened by the game, with its "vs Pet" choice to go back to.
    chooser: bool,
    silence: f32,
    name: PetName,
}

impl Lobby {
    /// The game is opening during a playdate with a pet that can play:
    /// ask who to play. `None` when there's no one but the pet.
    pub fn offer(ctx: &GameContext, game: Game) -> Option<Self> {
        can_play(ctx).then(|| Self::new(ctx, game, true, Phase::Choose { sel: 0 }))
    }

    /// From the Social menu: invite the other player straight away.
    pub fn invite(ctx: &mut GameContext, game: Game) -> Self {
        let m = new_match(ctx, game);
        send(ctx, &social_msg::encode_vgi(m.id, game.to_wire(), m.seed));
        Self::new(ctx, game, false, Phase::Inviting { m, elapsed: 0.0, resend: INVITE_RESEND_S })
    }

    fn new(ctx: &GameContext, game: Game, chooser: bool, phase: Phase) -> Self {
        Self { game, phase, chooser, silence: 0.0, name: peer_name(ctx) }
    }

    pub fn update(&mut self, ctx: &mut GameContext, buttons: &mut Buttons, dt: f32) -> LobbyOut {
        let frames = pump(ctx, &mut self.silence, dt);
        if let Some(next) = after_visit(ctx) {
            return LobbyOut::Go(next);
        }
        match &mut self.phase {
            Phase::Choose { sel } => {
                for item in frames.iter() {
                    answer_stray(ctx, &item.data);
                }
                if buttons.was_just_pressed(Button::Up) {
                    *sel = 0;
                } else if buttons.was_just_pressed(Button::Down) {
                    *sel = 1;
                } else if buttons.was_just_pressed(Button::B) {
                    return LobbyOut::Go(minigame::exit_scene(ctx));
                } else if buttons.was_just_pressed(Button::A) {
                    if *sel == 0 {
                        return LobbyOut::Pet;
                    }
                    let m = new_match(ctx, self.game);
                    send(ctx, &social_msg::encode_vgi(m.id, self.game.to_wire(), m.seed));
                    self.phase = Phase::Inviting { m, elapsed: 0.0, resend: INVITE_RESEND_S };
                }
            }
            Phase::Inviting { m, elapsed, resend } => {
                let m = *m;
                for item in frames.iter() {
                    match invite_reply(ctx, &m, &item.data) {
                        Reply::None => answer_stray(ctx, &item.data),
                        Reply::Yes(m) => return LobbyOut::Play(m),
                        Reply::No => {
                            self.notice(t!("{name} said no."));
                            return LobbyOut::Pending;
                        }
                    }
                }
                *elapsed += dt;
                *resend -= dt;
                if buttons.was_just_pressed(Button::B) {
                    send(ctx, &social_msg::encode_vgq(m.id, QuitReason::Left));
                    return self.back();
                }
                if *elapsed >= INVITE_TIMEOUT_S {
                    send(ctx, &social_msg::encode_vgq(m.id, QuitReason::Left));
                    self.notice(t!("{name} didn't answer."));
                } else if *resend <= 0.0 {
                    *resend = INVITE_RESEND_S;
                    send(ctx, &social_msg::encode_vgi(m.id, m.game.to_wire(), m.seed));
                }
            }
            Phase::Notice { left, .. } => {
                for item in frames.iter() {
                    answer_stray(ctx, &item.data);
                }
                *left -= dt;
                let dismissed = buttons.was_just_pressed(Button::A) || buttons.was_just_pressed(Button::B);
                if dismissed || *left <= 0.0 {
                    return self.back();
                }
            }
        }
        LobbyOut::Pending
    }

    fn notice(&mut self, text: &'static str) {
        self.phase = Phase::Notice { text, left: NOTICE_S };
    }

    /// Back to the chooser, or out of the Social menu's invite.
    fn back(&mut self) -> LobbyOut {
        if self.chooser {
            self.phase = Phase::Choose { sel: 1 };
            LobbyOut::Pending
        } else {
            LobbyOut::Cancel
        }
    }

    pub fn draw(&self, renderer: &mut Renderer) {
        match &self.phase {
            Phase::Choose { sel } => {
                renderer.draw_text(self.game.name(), Point::new(2, 2));
                let them = named(t!("vs {name}"), &self.name);
                for (i, label) in [t!("vs Pet"), them.as_str()].into_iter().enumerate() {
                    let y = 16 + i as i32 * ROW_HEIGHT;
                    draw_menu_row(renderer, label, None, false, y, *sel == i, DEFAULT_CONTENT_WIDTH);
                }
            }
            Phase::Inviting { .. } => {
                renderer.draw_text(t!("Inviting..."), Point::new(0, 0));
                renderer.draw_text(self.name.as_str(), Point::new(0, 16));
                renderer.draw_text(t!("Waiting..."), Point::new(0, 32));
                renderer.draw_text(t!("B=cancel"), Point::new(0, 56));
            }
            Phase::Notice { text, .. } => draw_notice(renderer, text, &self.name),
        }
    }
}

fn new_match(ctx: &mut GameContext, game: Game) -> Match {
    let mut rng = ctx.rng;
    let id = crate::rand::xorshift32(&mut rng) as u8;
    let seed = crate::rand::xorshift32(&mut rng);
    ctx.rng = rng;
    Match { id, game, i_invited: true, seed }
}

enum Reply {
    None,
    Yes(Match),
    No,
}

/// What a frame says about our invite `m`.
fn invite_reply(ctx: &GameContext, m: &Match, data: &[u8]) -> Reply {
    if let Some((id, yes)) = social_msg::decode_vga(data) {
        return match (id == m.id, yes) {
            (false, _) => Reply::None,
            (true, true) => Reply::Yes(*m),
            (true, false) => Reply::No,
        };
    }
    // Already playing: its yes went missing.
    if social_msg::match_frame_id(data) == Some(m.id) && social_msg::decode_vgq(data).is_none() {
        return Reply::Yes(*m);
    }
    // We invited each other at once: the playdate's host's invite stands.
    if let Some((id, game, seed)) = social_msg::decode_vgi(data) {
        let host = ctx.visit.as_ref().is_some_and(|v| v.role == VisitRole::Inviter);
        if let (false, Some(game)) = (host, Game::from_wire(game)) {
            send(ctx, &social_msg::encode_vgq(m.id, QuitReason::Left));
            send(ctx, &social_msg::encode_vga(id, true));
            return Reply::Yes(Match { id, game, i_invited: false, seed });
        }
    }
    Reply::None
}

/// Answer the other player's invite to match `id`.
pub fn answer_invite(ctx: &GameContext, id: u8, yes: bool) {
    send(ctx, &social_msg::encode_vga(id, yes));
}

/// Tell the other side there's no match here for a frame about one.
pub fn answer_stray(ctx: &GameContext, data: &[u8]) {
    let Some(id) = social_msg::match_frame_id(data) else {
        return;
    };
    if social_msg::decode_vgq(data).is_none() {
        send(ctx, &social_msg::encode_vgq(id, QuitReason::NotHere));
    }
}

/// A match against the other player, as a game plays it.
pub struct Versus {
    pub m: Match,
    link: Link,
    silence: f32,
    /// Messages from the other player, waiting for the game.
    inbox: Deque<Msg, 2>,
    gate: ReadyGate,
    /// The other player left the game.
    left: bool,
    name: PetName,
}

impl Versus {
    pub fn new(ctx: &GameContext, m: Match) -> Self {
        let name = peer_name(ctx);
        log!(Game, "match against the other player: {:?}", m.game);
        Self { m, link: Link::new(m.id), silence: 0.0, inbox: Deque::new(), gate: ReadyGate::default(), left: false, name }
    }

    /// Every frame, before anything else (menus included). Returns where
    /// to go when the playdate has ended.
    pub fn poll(&mut self, ctx: &mut GameContext, dt: f32) -> Option<SceneId> {
        let frames = pump(ctx, &mut self.silence, dt);
        if let Some(next) = after_visit(ctx) {
            return Some(next);
        }
        for item in frames.iter() {
            let data = &item.data[..];
            if let Some((id, ..)) = social_msg::decode_vgi(data) {
                // The inviter is still asking: our yes went missing.
                if id == self.m.id {
                    send(ctx, &social_msg::encode_vga(id, true));
                }
                continue;
            }
            // No room for another message yet: leave it unanswered, and
            // it comes again.
            if self.inbox.is_full() && social_msg::matches_tag(social_msg::TAG_VGM, data) {
                continue;
            }
            match self.link.receive(data, &mut |f| send(ctx, f)) {
                Some(Event::Message(msg)) => {
                    ctx.peer_activity = true;
                    match decode_ready(&msg) {
                        Some(round) => self.gate.theirs(round),
                        None => {
                            let _ = self.inbox.push_back(msg);
                        }
                    }
                }
                Some(Event::Quit(_)) => {
                    if !self.left {
                        log!(Game, "the other player left the match");
                    }
                    self.left = true;
                }
                None => {}
            }
        }
        self.link.tick(dt, &mut |f| send(ctx, f));
        if let Some(visit) = ctx.visit.as_mut() {
            visit.play_time += dt;
        }
        None
    }

    /// The other player's next message.
    pub fn next(&mut self) -> Option<Msg> {
        self.inbox.pop_front()
    }

    pub fn send(&mut self, ctx: &GameContext, msg: &[u8]) {
        if !self.link.send(msg, &mut |f| send(ctx, f)) {
            warn!(Social, "message dropped ({} bytes)", msg.len());
        }
    }

    /// We're ready for `round` (A on the result).
    pub fn ready(&mut self, ctx: &GameContext, round: u32) {
        if !self.gate.waiting(round) {
            self.gate.mine(round);
            self.send(ctx, &ready_msg(round));
        }
    }

    /// We're ready for `round` and waiting on the other player.
    pub fn waiting(&self, round: u32) -> bool {
        self.gate.waiting(round)
    }

    /// Both are ready for `round`: start it.
    pub fn go(&mut self, round: u32) -> bool {
        self.gate.go(round)
    }

    pub fn peer_left(&self) -> bool {
        self.left
    }

    /// After the other player left, A or B goes back to the room.
    pub fn after_left(&self, ctx: &GameContext, buttons: &mut Buttons) -> Option<SceneId> {
        let done = buttons.was_just_pressed(Button::A) || buttons.was_just_pressed(Button::B);
        done.then(|| minigame::exit_scene(ctx))
    }

    /// Leaving the game: tell the other player.
    pub fn leave(&mut self, ctx: &GameContext) {
        if !self.left {
            send(ctx, &social_msg::encode_vgq(self.m.id, QuitReason::Left));
            self.left = true;
            log!(Game, "left the match");
        }
    }

    pub fn name(&self) -> &str {
        self.name.as_str()
    }

    /// The first `chars` characters of the other pet's name, to fit a
    /// score column.
    pub fn short_name(&self, chars: usize) -> &str {
        let s = self.name.as_str();
        match s.char_indices().nth(chars) {
            Some((i, _)) => &s[..i],
            None => s,
        }
    }

    /// `template` with `{name}` as the other pet's.
    pub fn named(&self, template: &str) -> String<64> {
        named(template, &self.name)
    }

    pub fn draw_left(&self, renderer: &mut Renderer) {
        draw_notice(renderer, t!("{name} left the game."), &self.name);
    }
}
