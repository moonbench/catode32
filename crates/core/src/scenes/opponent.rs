//! Who a two-sided game is played against: the pet, or on a playdate the
//! other player (see [`crate::versus`]).
//!
//! The game plays both the same way, and "the pet" in its code is whoever
//! is on the other side. It asks its [`Opponent`] who starts, what to call
//! them and whether a move has come in, and tells it what was played.
//! Against the pet no moves ever come in, and there's no one to tell.
//!
//! Playdates need the `ble` feature. Without it, it's always the pet.
#![cfg_attr(not(feature = "ble"), allow(unused_variables))]

use core::fmt::Write as _;
use heapless::String;

use crate::{
    context::GameContext,
    input::Buttons,
    render::Renderer,
    scene::SceneId,
    t,
    versus::{Game, Msg},
};
#[cfg(feature = "ble")]
use super::versus::{Lobby, LobbyOut, Versus};

/// What the opponent makes of a frame, before the game gets it.
pub enum Step {
    /// Play on.
    Play,
    /// A match is starting: deal its first round.
    Start,
    /// Nothing more this frame: the lobby or a notice is up, or it's time
    /// to leave for a scene.
    Stop(Option<SceneId>),
}

pub struct Opponent {
    #[cfg(feature = "ble")]
    game: Game,
    /// Choosing between the pet and the other player, on a playdate.
    #[cfg(feature = "ble")]
    lobby: Option<Lobby>,
    /// Playing the other player.
    #[cfg(feature = "ble")]
    versus: Option<Versus>,
}

impl Opponent {
    /// The pet, until the game is entered during a playdate.
    pub fn new(game: Game) -> Self {
        Self {
            #[cfg(feature = "ble")]
            game,
            #[cfg(feature = "ble")]
            lobby: None,
            #[cfg(feature = "ble")]
            versus: None,
        }
    }

    /// The game opens, before it deals: straight into a match the other
    /// player said yes to, or asking who to play on a playdate.
    pub fn enter(&mut self, ctx: &mut GameContext) {
        #[cfg(feature = "ble")]
        {
            self.versus = ctx.versus.take().map(|m| Versus::new(ctx, m));
            self.lobby = if self.is_human() { None } else { Lobby::offer(ctx, self.game) };
        }
    }

    /// The game closes: tell the other player.
    pub fn leave(&mut self, ctx: &GameContext) {
        #[cfg(feature = "ble")]
        if let Some(v) = self.versus.as_mut() {
            v.leave(ctx);
        }
    }

    /// Every frame, before anything else (menus included).
    pub fn update(&mut self, ctx: &mut GameContext, buttons: &mut Buttons, dt: f32) -> Step {
        #[cfg(feature = "ble")]
        if let Some(lobby) = self.lobby.as_mut() {
            return match lobby.update(ctx, buttons, dt) {
                LobbyOut::Pending => Step::Stop(None),
                LobbyOut::Pet | LobbyOut::Cancel => {
                    self.lobby = None;
                    Step::Stop(None)
                }
                LobbyOut::Play(m) if m.game == self.game => {
                    self.lobby = None;
                    self.versus = Some(Versus::new(ctx, m));
                    Step::Start
                }
                // We invited each other at once, and theirs stands.
                LobbyOut::Play(m) => {
                    ctx.versus = Some(m);
                    Step::Stop(Some(m.game.scene()))
                }
                LobbyOut::Go(next) => Step::Stop(Some(next)),
            };
        }
        #[cfg(feature = "ble")]
        if let Some(v) = self.versus.as_mut() {
            if let Some(next) = v.poll(ctx, dt) {
                return Step::Stop(Some(next));
            }
            if v.peer_left() {
                return Step::Stop(v.after_left(ctx, buttons));
            }
        }
        Step::Play
    }

    /// Playing the other player rather than the pet.
    pub fn is_human(&self) -> bool {
        #[cfg(feature = "ble")]
        return self.versus.is_some();
        #[cfg(not(feature = "ble"))]
        false
    }

    /// In a match the other player invited us to.
    pub fn invited_us(&self) -> bool {
        #[cfg(feature = "ble")]
        return self.versus.as_ref().is_some_and(|v| !v.m.i_invited);
        #[cfg(not(feature = "ble"))]
        false
    }

    /// Whether the player goes first in `round` (counting from 0): turn
    /// about, the other player's invite deciding who starts a match.
    pub fn player_starts(&self, round: u32) -> bool {
        #[cfg(feature = "ble")]
        if let Some(v) = &self.versus {
            return v.m.i_start(round);
        }
        round % 2 == 0
    }

    /// In a match, what both sides deal `round` from.
    pub fn round_seed(&self, round: u32) -> Option<u32> {
        #[cfg(feature = "ble")]
        return self.versus.as_ref().map(|v| v.m.round_seed(round));
        #[cfg(not(feature = "ble"))]
        None
    }

    /// The other player's next message. A game takes one only when it can
    /// act on it; until then it waits.
    pub fn next(&mut self) -> Option<Msg> {
        #[cfg(feature = "ble")]
        return self.versus.as_mut()?.next();
        #[cfg(not(feature = "ble"))]
        None
    }

    /// Tell the other player what we did.
    pub fn send(&mut self, ctx: &GameContext, msg: &[u8]) {
        #[cfg(feature = "ble")]
        if let Some(v) = self.versus.as_mut() {
            v.send(ctx, msg);
        }
    }

    /// A on a finished round, to play `round` next. True when the other
    /// player has to be ready too, and [`Opponent::both_ready`] says when;
    /// the pet always is.
    pub fn wait_for(&mut self, ctx: &GameContext, round: u32) -> bool {
        #[cfg(feature = "ble")]
        if let Some(v) = self.versus.as_mut() {
            v.ready(ctx, round);
            return true;
        }
        false
    }

    /// Both players are ready for `round`: start it.
    pub fn both_ready(&mut self, round: u32) -> bool {
        #[cfg(feature = "ble")]
        return self.versus.as_mut().is_some_and(|v| v.go(round));
        #[cfg(not(feature = "ble"))]
        false
    }

    /// What to call them, in up to `chars` characters.
    pub fn label(&self, chars: usize) -> &str {
        #[cfg(feature = "ble")]
        if let Some(v) = &self.versus {
            return v.short_name(chars);
        }
        t!("Pet")
    }

    /// `pet`, or for the other player `them` with `{name}` filled in.
    pub fn text(&self, pet: &str, them: &str) -> String<64> {
        #[cfg(feature = "ble")]
        if let Some(v) = &self.versus {
            return v.named(them);
        }
        let mut out = String::new();
        let _ = out.push_str(pet);
        out
    }

    /// The last line of a result popup: A plays `round` next, or we've
    /// said so and are waiting for the other player.
    pub fn prompt(&self, round: u32) -> &'static str {
        #[cfg(feature = "ble")]
        if self.versus.as_ref().is_some_and(|v| v.waiting(round)) {
            return t!("Waiting...");
        }
        t!("A: New Game")
    }

    /// A result popup: who won, the score, and the prompt for `round`.
    pub fn result(&self, headline: &str, ours: u32, theirs: u32, round: u32) -> String<64> {
        let mut out = String::new();
        let _ = write!(out, "{}\n{}-{}\n{}", headline, ours, theirs, self.prompt(round));
        out
    }

    /// Draw the lobby if it's up. Returns whether it was, so the game
    /// knows not to draw itself.
    #[must_use]
    pub fn draw_lobby(&self, renderer: &mut Renderer) -> bool {
        #[cfg(feature = "ble")]
        if let Some(lobby) = &self.lobby {
            lobby.draw(renderer);
            return true;
        }
        false
    }

    /// Over the game: a notice once the other player has left.
    pub fn draw_notice(&self, renderer: &mut Renderer) {
        #[cfg(feature = "ble")]
        if let Some(v) = self.versus.as_ref().filter(|v| v.peer_left()) {
            v.draw_left(renderer);
        }
    }
}

/// Rounds won as the score panels show them: a draw counts a half.
pub fn score_text(wins: f32) -> String<8> {
    let mut out = String::new();
    let whole = wins as i32;
    let half = if (wins - whole as f32).abs() < 0.001 { "" } else { ".5" };
    let _ = write!(out, "{}{}", whole, half);
    out
}
