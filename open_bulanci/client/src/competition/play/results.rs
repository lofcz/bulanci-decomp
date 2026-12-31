mod draw;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

use super::*;
use crate::competition::hud::scores::{self, Viewer};
use bulanci_core::arena::{
    rules::{EndReason, ObjectiveEvent},
    Actor, Event, Mode,
};

const LAST_PLAY: u32 = 8 * HZ;
const BUTTON_Y: i32 = 475;
const BUTTON_HEIGHT: i32 = 50;
const RETURN_X: std::ops::Range<i32> = 74..174;
const RETURN_Y: std::ops::Range<i32> = 345..383;

#[derive(Default)]
pub(super) struct Summary {
    pub(super) save: bool,
    owner: Option<u8>,
    page: Option<usize>,
    hover: Option<Action>,
    inspect: Option<u8>,
    pub(super) events: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Scores,
    Last,
    Replay,
    Events,
    Leave,
}

struct Button {
    x: i32,
    w: i32,
    action: Action,
}

fn buttons(recorded: bool) -> impl Iterator<Item = Button> {
    use Action::*;
    let choices = [
        Some(Scores),
        recorded.then_some(Last),
        recorded.then_some(Replay),
        recorded.then_some(Events),
        Some(Leave),
    ];
    let step = if recorded { 132 } else { 332 };
    choices
        .into_iter()
        .flatten()
        .enumerate()
        .map(move |(i, action)| Button {
            x: if recorded { 74 } else { 72 } + i as i32 * step,
            w: step - 8,
            action,
        })
}

impl Summary {
    fn choose(
        &mut self,
        frame: &Frame,
        local: Option<u8>,
        recorded: bool,
        input: &Input,
    ) -> Option<Action> {
        if !input.focused() {
            return None;
        }
        let key = |k| input.just_pressed(k);
        let point = |(x, y): (f32, f32)| (x.floor() as i32, y.floor() as i32);
        let click = (input.left_pressed && !input.pointer_cancelled)
            .then(|| point(input.pressed_at.unwrap_or(input.mouse)));
        if let Some(page) = self.page {
            let viewer = local.map_or(Viewer::Broadcast(None), Viewer::Player);
            let press = click.map_or(scores::Action::None, |p| {
                scores::click(frame, page, viewer, p)
            });
            let count = scores::pages(frame);
            let prev = key(PageUp) || key(ArrowLeft) || input.wheel > 0.;
            let next = key(PageDown) || key(ArrowRight) || input.wheel < 0.;
            if key(Tab) || key(Escape) || key(Backspace) || press == scores::Action::Close {
                self.page = None;
            } else if let scores::Action::Page(to) = press {
                self.page = Some(to);
            } else if let Some(id) = click.and_then(|p| scores::inspect(frame, page, p)) {
                self.inspect = Some(id).filter(|&id| local != Some(id));
                self.page = None;
            } else if prev || next {
                self.page = Some(scores::turn(page, count, prev));
            } else if key(Home) {
                self.page = Some(0);
            } else if key(End) {
                self.page = Some(count - 1);
            } else if key(Enter) {
                if let Some(id) = local {
                    self.page = Some(scores::player_page(frame, id));
                }
            }
            return None;
        }
        if self.inspect.is_some()
            && (key(Enter)
                || key(Escape)
                || key(Backspace)
                || click.is_some_and(|(x, y)| RETURN_X.contains(&x) && RETURN_Y.contains(&y)))
        {
            self.inspect = None;
            return None;
        }
        let pick = |(x, y)| {
            buttons(recorded)
                .find(|b| {
                    (b.x..b.x + b.w).contains(&x)
                        && (BUTTON_Y..BUTTON_Y + BUTTON_HEIGHT).contains(&y)
                })
                .map(|b| b.action)
        };
        self.hover = input.inside.then(|| point(input.mouse)).and_then(pick);
        let action = if key(Escape) {
            Some(Action::Leave)
        } else if key(Tab) {
            Some(Action::Scores)
        } else if recorded && (key(KeyR) || key(Space) || key(Home)) {
            Some(Action::Replay)
        } else if recorded && key(KeyF) {
            Some(Action::Last)
        } else if recorded && key(KeyB) {
            Some(Action::Events)
        } else {
            click.and_then(pick)
        };
        if action == Some(Action::Scores) {
            self.page = Some(
                self.inspect
                    .or(local)
                    .map_or(0, |id| scores::player_page(frame, id)),
            );
            self.hover = None;
        }
        action
    }
}

fn end_tick(frame: &Frame) -> u32 {
    if frame.phase_end == 0 {
        frame.tick
    } else {
        frame.phase_end.min(frame.tick)
    }
}

impl Play {
    pub(super) fn show_results(&self) -> bool {
        self.feed.result.is_some()
            && self.seek.is_none()
            && self.menu.is_none()
            && self.ended()
            && (!matches!(self.source, Source::Replay(_)) || self.feed.director.showing_results())
    }

    pub(super) fn result_input(&mut self, media: Media<'_>, input: &Input) -> Result<bool> {
        let Some(frame) = self.feed.result.as_deref() else {
            return Ok(false);
        };
        let local = self.results.owner.or(self.feed.local);
        if self.results.page.is_none()
            && input.focused()
            && matches!(self.source, Source::Replay(_))
        {
            if let Some(key) = [Comma, ArrowLeft]
                .into_iter()
                .find(|&k| input.just_pressed(k))
            {
                self.feed.director.key(key, true);
                return Ok(false);
            }
        }
        let action = self
            .results
            .choose(frame, local, self.source.recorded(), input);
        let target = match action {
            Some(Action::Leave) => return Ok(true),
            Some(Action::Replay) => 0,
            Some(Action::Events) if matches!(self.source, Source::Replay(_)) => {
                self.feed.director.key(KeyB, true);
                return Ok(false);
            }
            Some(Action::Events) => frame.tick,
            Some(Action::Last) => end_tick(frame).saturating_sub(LAST_PLAY),
            _ => return Ok(false),
        };
        let mut feed = Feed::new(media, None, None)?;
        if !matches!(self.source, Source::Replay(_)) {
            let Some(tape) = self.finish()? else {
                return Ok(false);
            };
            self.source = Source::replay(tape)?;
            self.results.save = true;
            self.results.owner = local;
        }
        if let Source::Replay(archive) = &mut self.source {
            if let Some(audio) = media.audio {
                audio.stop_arena();
            }
            feed.director
                .restart_recording(&mut self.feed.director, archive.duration());
            let first = archive.restore(target.saturating_sub(6 * HZ))?;
            feed.from_game(media, first, None);
            feed.focus(media, Duration::ZERO);
            self.feed = feed;
            self.results.hover = None;
            self.results.events = action == Some(Action::Events);
            self.capture_click = input.left_down;
            self.seek = Some(target);
            self.budget = 0;
            self.finished = None;
        }
        Ok(false)
    }

    pub(super) fn draw_results(&self, canvas: &mut Canvas, font: &Font, cast: &Cast) {
        let Some(frame) = self.feed.result.as_deref() else {
            return;
        };
        let local = self.results.owner.or(self.feed.local);
        if let Some((world, camera, seat)) = self.feed.view() {
            self.feed.scene(canvas, cast, world, camera, seat);
        }
        let mut d = Deck { canvas, font };
        d.fill(0, 0, 800, 600, Color::new(4, 9, 16, 168));
        if let Some(page) = self.results.page {
            d.scores(
                frame,
                page,
                local.map_or(Viewer::Broadcast(None), Viewer::Player),
            );
        } else {
            self.results
                .draw(&mut d, frame, local, self.source.recorded(), cast);
        }
    }
}
