pub(crate) mod ballot;
mod callouts;
pub(super) mod radar;
pub(super) mod scores;
mod status;
#[cfg(test)]
mod tests;
mod weapons;
pub(super) mod widgets;

use super::{
    controls::{bindings::Action, Controls},
    studio::Cast,
    world::Camera,
    Font,
};
use crate::gfx::Canvas;
use crate::input::Input;
use ballot::Ballot;
use bulanci_core::arena::{
    net, rules::ObjectiveEvent, Event, Frame, Mode, Phase, VoteCommand, Weapon, HZ,
};
pub(crate) use callouts::callouts;
use radar::Radar;
use std::collections::VecDeque;
use widgets::*;
use winit::keyboard::KeyCode;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Panel {
    #[default]
    Play,
    Scores,
    Help,
    Vote,
    Weapons,
}

const DROP_X: i32 = 576;
const DROP_Y: i32 = 49;
const DROP_WIDTH: i32 = 136;
const DROP_HEIGHT: i32 = 32;

#[derive(Default)]
pub(super) struct Hud {
    following: Option<(u8, u8)>,
    panel: Panel,
    page: usize,
    ballot: Ballot,
    radar: Radar,
    seen: Option<(u64, u8, u32)>,
    feed: VecDeque<Cue>,
    notice: Option<(u32, String)>,
    hit: Option<(u32, u16, bool)>,
    hurt: Option<u32>,
    capture: bool,
    drop_requested: bool,
    weapon_requested: Option<Weapon>,
    purchase_requested: Option<Weapon>,
    picker: weapons::Picker,
    touch: bool,
}

impl Hud {
    pub fn follow(&mut self, local: u8, teammate: Option<u8>) {
        let target = teammate.filter(|&id| id != local).map(|id| (local, id));
        if target != self.following {
            self.hit = None;
            self.hurt = None;
            self.notice = None;
            self.following = target;
            if self.panel == Panel::Weapons {
                self.dismiss();
            }
        }
    }

    fn pov(&self, frame: &Frame, local: u8) -> u8 {
        if let Some((owner, id)) = self.following {
            if owner == local
                && frame.player(id).is_some_and(|p| p.visible)
                && net::feed(frame, Some(local), Some(id), None) == net::Feed::Following(id)
            {
                return id;
            }
        }
        local
    }

    pub fn chosen_weapon(&self) -> Option<Weapon> {
        self.weapon_requested
    }

    pub fn purchase(&self) -> Option<Weapon> {
        self.purchase_requested
    }

    pub fn dropped(&self) -> bool {
        self.drop_requested
    }

    fn drop_button(&self, frame: &Frame, local: u8) -> bool {
        self.panel == Panel::Play
            && frame.mode == Mode::Competitive
            && frame.phase == Phase::Live
            && frame.objectives.bomb.carrier == Some(local)
            && frame.player(local).is_some_and(|p| p.alive() && p.visible)
    }

    pub fn query(&self) -> Option<&str> {
        self.ballot.query().filter(|_| self.panel == Panel::Vote)
    }

    pub fn back(&mut self) -> bool {
        (self.panel == Panel::Vote && self.ballot.blur()) || self.dismiss()
    }

    pub fn dismiss(&mut self) -> bool {
        self.drop_requested = false;
        self.weapon_requested = None;
        self.purchase_requested = None;
        self.picker = weapons::Picker::default();
        let open = self.panel != Panel::Play;
        self.panel = Panel::Play;
        open
    }

    pub fn modal(&self) -> bool {
        self.panel != Panel::Play || self.capture
    }

    pub fn observe(&mut self, frame: &Frame, local: u8) {
        self.refresh_inventory(frame, local);
        let now = frame.tick;
        if let Some((seed, map, tick)) = self.seen {
            if seed != frame.seed || map != frame.map || now < tick {
                *self = Self {
                    following: self.following,
                    ..Self::default()
                };
            } else if now == tick {
                return;
            }
        }
        self.seen = Some((frame.seed, frame.map, now));
        self.feed.extend(cues(frame));
        while self.feed.len() > 3
            || self
                .feed
                .front()
                .is_some_and(|cue| u64::from(now) >= cue.tick + u64::from(5 * HZ))
        {
            self.feed.pop_front();
        }
        if frame.objectives.vote.is_some() && self.panel == Panel::Vote {
            self.panel = Panel::Play;
        }
        let watched = self.pov(frame, local);
        for &event in &frame.events {
            match event {
                Event::Hit {
                    player,
                    victim,
                    damage,
                } => {
                    if player == watched && victim != watched {
                        let (_, amount, killed) = self
                            .hit
                            .filter(|(tick, _, _)| *tick == now)
                            .unwrap_or_default();
                        self.hit = Some((now, amount.saturating_add(damage.into()), killed));
                    }
                    if victim == watched {
                        self.hurt = Some(now);
                    }
                }
                Event::Kill { killer, victim, .. } if killer == watched && victim != watched => {
                    let amount = self
                        .hit
                        .filter(|(tick, _, _)| *tick == now)
                        .map_or(0, |(_, n, _)| n);
                    self.hit = Some((now, amount, true));
                }
                Event::Objective(objective) => {
                    let label = match objective {
                        ObjectiveEvent::VotePassed(issue) => {
                            format!("Vote passed    {}", ballot::label(frame, issue))
                        }
                        ObjectiveEvent::VoteFailed(issue) => {
                            format!("Vote failed    {}", ballot::label(frame, issue))
                        }
                        ObjectiveEvent::SupplyTaken { player, weapon } if player == watched => {
                            format!("Picked up    {}", weapon.name())
                        }
                        ObjectiveEvent::FlagReturned { team } => {
                            format!("{} flag returned", if team == 0 { "Blue" } else { "Red" })
                        }
                        ObjectiveEvent::ZoneClosed { .. } => "The zone has closed".to_string(),
                        _ => continue,
                    };
                    self.notice = Some((now, label));
                }
                _ => {}
            }
        }
    }

    fn toggle(&mut self, panel: Panel) {
        self.picker = weapons::Picker::default();
        self.panel = if self.panel == panel {
            Panel::Play
        } else {
            panel
        };
        self.page = 0;
    }

    pub fn update(&mut self, frame: &Frame, local: u8, input: &Input) -> VoteCommand {
        use KeyCode::*;
        self.drop_requested = false;
        self.weapon_requested = None;
        self.purchase_requested = None;
        self.touch = input.touch_active();
        self.refresh_inventory(frame, local);
        let click = if input.left_pressed && !input.pointer_cancelled {
            let (x, y) = input.pressed_at.unwrap_or(input.mouse);
            Some((x.floor() as i32, y.floor() as i32))
        } else {
            None
        };
        let key = |key| input.just_pressed(key);
        self.capture = (self.capture && input.left_down)
            || (self.panel != Panel::Play && (input.left_down || click.is_some()));
        if matches!(self.panel, Panel::Play | Panel::Weapons)
            && self.can_choose(frame, local)
            && (key(KeyI) || click.is_some_and(|p| weapons::strip(frame, p)))
        {
            self.capture |= click.is_some() || input.left_down;
            self.toggle_inventory(frame);
            return VoteCommand::None;
        }
        if click.is_some_and(|(x, y)| {
            (DROP_X..DROP_X + DROP_WIDTH).contains(&x)
                && (DROP_Y..DROP_Y + DROP_HEIGHT).contains(&y)
        }) && self.drop_button(frame, local)
        {
            self.drop_requested = true;
            self.capture = true;
            return VoteCommand::None;
        }
        let pressed = match click {
            Some((170..=224, 12..=46)) => Some(Panel::Help),
            Some((576..=639, 12..=46)) => Some(Panel::Vote),
            Some((645..=713, 12..=46)) => Some(Panel::Scores),
            _ => None,
        };
        let open = if self.query().is_some() {
            pressed
        } else if key(Tab) {
            Some(Panel::Scores)
        } else if key(KeyH) || key(F1) {
            Some(Panel::Help)
        } else if key(KeyB) {
            Some(Panel::Vote)
        } else {
            pressed
        };
        if let Some(panel) = open {
            self.capture |= pressed.is_some();
            if panel == Panel::Vote && frame.objectives.vote.is_some() {
                self.panel = Panel::Play;
            } else {
                self.toggle(panel);
                if self.panel == Panel::Vote {
                    self.ballot.open(frame, local);
                } else if self.panel == Panel::Scores {
                    self.page = scores::player_page(frame, local);
                }
            }
            return VoteCommand::None;
        }
        if let Some(vote) = frame.objectives.vote {
            if self.panel == Panel::Vote {
                self.panel = Panel::Play;
            }
            let choice = if matches!(self.panel, Panel::Play | Panel::Weapons) {
                ballot::choice(click)
            } else {
                None
            };
            if vote.eligible(local) && !vote.voted(local) && frame.tick < vote.expires_at {
                self.capture |= choice.is_some();
                if key(KeyY) || choice == Some(true) {
                    return VoteCommand::Yes;
                }
                if key(KeyN) || choice == Some(false) {
                    return VoteCommand::No;
                }
            }
        }
        match self.panel {
            Panel::Vote => {
                if let Some(cmd) = self.ballot.update(frame, local, input, click) {
                    self.panel = Panel::Play;
                    return cmd;
                }
            }
            Panel::Scores => {
                let prev = key(PageUp) || key(ArrowLeft) || input.wheel > 0.;
                let next = key(PageDown) || key(ArrowRight) || input.wheel < 0.;
                if key(Backspace) {
                    self.panel = Panel::Play;
                } else if let Some(point) = click {
                    match scores::click(frame, self.page, scores::Viewer::Player(local), point) {
                        scores::Action::Page(page) => self.page = page,
                        scores::Action::Close => self.panel = Panel::Play,
                        _ => (),
                    }
                } else if key(Enter) || key(NumpadEnter) {
                    self.page = scores::player_page(frame, local);
                } else if key(Home) {
                    self.page = 0;
                } else if key(End) {
                    self.page = scores::pages(frame) - 1;
                } else if prev || next {
                    self.page = scores::turn(self.page, scores::pages(frame), prev);
                }
            }
            Panel::Weapons if key(Backspace) => self.panel = Panel::Play,
            Panel::Weapons => {
                if let Some(actor) = frame.player(local) {
                    self.choose(frame, actor, input, click);
                }
            }
            Panel::Help if click.is_some() || key(Backspace) => self.panel = Panel::Play,
            _ => {}
        }
        VoteCommand::None
    }

    pub fn draw(
        &self,
        canvas: &mut Canvas,
        font: &Font,
        frame: &Frame,
        local: u8,
        controls: &Controls,
        cast: &Cast,
    ) {
        let camera = controls.camera;
        let keys = &controls.bindings;
        let Some(player) = frame.player(self.pov(frame, local)) else {
            return;
        };
        let mut d = Deck { canvas, font };
        if self.panel == Panel::Play {
            callouts(&mut d, frame, camera, Some(local));
        }
        let clear_of_scope = |left: f32, right: f32, bottom: f32| {
            if self.panel != Panel::Play || !controls.scoped || player.weapon != Weapon::Sniper {
                return true;
            }
            let [x, y] = controls.reticle;
            let margin = controls.gap(frame, player) as f32 + 58.;
            x < left - margin || x > right + margin || y > bottom + margin
        };
        if clear_of_scope(236., 564., 70.) {
            d.header(frame, self.panel == Panel::Play);
        }
        for (x, w, panel, label) in [
            (170, 54, Panel::Help, "Help"),
            (576, 63, Panel::Vote, "Vote"),
            (645, 68, Panel::Scores, "Scores"),
        ] {
            d.panel(x, 12, w, 34, INK);
            d.center(
                x + w / 2,
                29,
                label,
                if self.panel == panel { GOLD } else { WHITE },
            );
        }
        match self.panel {
            Panel::Scores => d.scores(frame, self.page, scores::Viewer::Player(local)),
            Panel::Help => d.player_help(self.touch, frame, keys),
            Panel::Weapons => {
                self.picker.draw(&mut d, cast, player, frame, self.touch);
                if let Some(vote) = frame.objectives.vote {
                    ballot::prompt(&mut d, frame, local, vote);
                }
            }
            Panel::Vote => self.ballot.draw(&mut d, frame, local, &self.radar),
            Panel::Play => {
                if self.drop_button(frame, local) {
                    d.panel(DROP_X, DROP_Y, DROP_WIDTH, DROP_HEIGHT, INK);
                    let label = keys.name(Action::Drop);
                    let width = (d.font.width(label) + 10).max(23);
                    d.fill(DROP_X + 6, DROP_Y + 5, width, 22, GOLD);
                    let center = DROP_Y + DROP_HEIGHT / 2;
                    d.center(DROP_X + 6 + width / 2, center, label, INK);
                    d.center(DROP_X + 70 + width / 2, center, "Drop bomb", GOLD);
                }
                if clear_of_scope(12., 160., 158.) {
                    self.radar.draw(&mut d, frame, player, camera);
                }
                self.feedback(&mut d, frame, player, camera);
                if let Some(vote) = frame.objectives.vote {
                    ballot::prompt(&mut d, frame, local, vote);
                }
            }
        }
        d.vitals(
            frame,
            player,
            controls,
            self.can_choose(frame, local) && matches!(self.panel, Panel::Play | Panel::Weapons),
            self.touch,
        );
    }
}
