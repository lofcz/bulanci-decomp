mod draw;
pub(crate) use draw::damage;
#[cfg(test)]
mod tests;

use bulanci_core::arena::{Actor, Frame, Mode, Phase};
use std::cmp::Reverse;
use std::ops::Range;

const LEFT: i32 = 34;
const WIDTH: i32 = 800 - 2 * LEFT;
const TOP: i32 = 58;
const TABLE: i32 = 100;
const HEADER: i32 = 28;
const FOOTER: i32 = 466;
const END: i32 = 510;
const TEAM_ROWS: usize = 6;
const SOLO_ROWS: usize = 10;
const COLUMNS: usize = 2;
const GUTTER: i32 = 8;
const JUMP: Range<i32> = 558..756;
const PREV: Range<i32> = 44..148;
const NEXT: Range<i32> = 504..608;
const CLOSE: Range<i32> = 650..756;

#[derive(Clone, Copy)]
pub(crate) enum Viewer {
    Player(u8),
    Broadcast(Option<u8>),
}

impl Viewer {
    fn current(self) -> Option<u8> {
        match self {
            Self::Player(id) => Some(id),
            Self::Broadcast(id) => id,
        }
    }

    fn detail(self, frame: &Frame, actor: &Actor) -> bool {
        frame.phase != Phase::Finished
            && actor.visible
            && match self {
                Self::Player(id) => frame.player(id).is_some_and(|p| p.allied(actor)),
                Self::Broadcast(_) => true,
            }
    }

    fn location<'a>(self, frame: &'a Frame, actor: &Actor) -> Option<&'a str> {
        if self.detail(frame, actor) && actor.alive() {
            frame.map().callout(actor.pos)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Action {
    Page(usize),
    Follow(u8),
    Close,
    None,
}

struct Standings<'a> {
    players: Vec<&'a Actor>,
    split: Option<usize>,
    capacity: usize,
    pages: usize,
}

#[derive(Clone, Copy)]
struct Section<'a> {
    x: i32,
    y: i32,
    w: i32,
    row: i32,
    offset: usize,
    players: &'a [&'a Actor],
    team: Option<u8>,
}

impl Section<'_> {
    fn at(&self, x: i32, y: i32) -> Option<&Actor> {
        let start = self.y + HEADER;
        if !(self.x..self.x + self.w).contains(&x) || y < start {
            return None;
        }
        self.players.get(((y - start) / self.row) as usize).copied()
    }
}

impl<'a> Standings<'a> {
    fn new(frame: &'a Frame) -> Self {
        let teams = frame.mode.team_play();
        let mut players: Vec<_> = frame.players.iter().filter(|p| p.connected).collect();
        players.sort_unstable_by_key(|p| {
            (
                teams.then_some(p.team),
                Reverse(
                    !teams
                        && frame.phase == Phase::Finished
                        && frame.objectives.winner == Some(p.id),
                ),
                Reverse(frame.mode == Mode::BattleRoyale && p.alive()),
                Reverse((frame.mode == Mode::Lives).then_some(p.lives)),
                Reverse(p.score),
                Reverse(p.kills),
                Reverse(p.assists),
                p.deaths,
                p.id,
            )
        });
        let split = teams.then(|| players.partition_point(|p| p.team == 0));
        let capacity = if teams && players.len() > TEAM_ROWS * 2 {
            TEAM_ROWS
        } else if teams {
            TEAM_ROWS * 2
        } else {
            COLUMNS * SOLO_ROWS
        };
        let largest = split.map_or(players.len(), |i| i.max(players.len() - i));
        Self {
            players,
            split,
            capacity,
            pages: largest.div_ceil(capacity).max(1),
        }
    }

    fn locate(&self, viewer: Viewer) -> Option<(&Actor, usize, usize)> {
        let id = viewer.current()?;
        let i = self.players.iter().position(|p| p.id == id)?;
        let offset = self.split.filter(|&s| s <= i).unwrap_or_default();
        let index = i - offset;
        Some((self.players[i], index + 1, index / self.capacity))
    }

    fn sections(&self, page: usize) -> impl Iterator<Item = Section<'_>> {
        let offset = page.min(self.pages - 1) * self.capacity;
        let compact = self.split.is_none() && self.players.len() > SOLO_ROWS;
        let span = FOOTER - TABLE - GUTTER;
        let count = if self.split.is_some() {
            self.players.len().clamp(10, TEAM_ROWS * 2) as i32
        } else {
            SOLO_ROWS as i32
        };
        let row = if self.split.is_some() {
            (span - HEADER * 2) / count
        } else {
            (span - HEADER) / count
        };
        let w = if compact { (WIDTH - GUTTER) / 2 } else { WIDTH };
        fn slice<'b>(side: &'b [&'b Actor], offset: usize, n: usize) -> &'b [&'b Actor] {
            &side[offset.min(side.len())..(offset + n).min(side.len())]
        }
        let mut first = Section {
            x: LEFT,
            y: TABLE,
            w,
            row,
            offset,
            team: None,
            players: &[],
        };
        let mut second = None;
        if let Some(i) = self.split {
            let (blue, red) = self.players.split_at(i);
            first.team = Some(0);
            first.players = slice(blue, offset, self.capacity);
            let seats = if self.pages > 1 {
                TEAM_ROWS
            } else {
                blue.len()
                    .max((count as usize - red.len()).min(count as usize / 2))
            };
            second = Some(Section {
                y: TABLE + HEADER + seats as i32 * row + GUTTER,
                team: Some(1),
                players: slice(red, offset, self.capacity),
                ..first
            });
        } else {
            first.players = slice(&self.players, offset, SOLO_ROWS);
            if compact {
                second = Some(Section {
                    x: LEFT + w + GUTTER,
                    offset: offset + SOLO_ROWS,
                    players: slice(&self.players, offset + SOLO_ROWS, SOLO_ROWS),
                    ..first
                });
            }
        }
        [Some(first), second].into_iter().flatten()
    }
}

fn tabs(page: usize, count: usize) -> impl Iterator<Item = (usize, Range<i32>)> {
    let n = count.min(5);
    let first = page.saturating_sub(n / 2).min(count - n);
    (0..n).map(move |i| {
        let left = (PREV.end + NEXT.start - n as i32 * 56) / 2 + i as i32 * 56;
        (first + i, left..left + 56)
    })
}

pub(crate) fn pages(frame: &Frame) -> usize {
    Standings::new(frame).pages
}

pub(crate) fn leaders(frame: &Frame) -> Vec<&Actor> {
    Standings::new(frame).players
}

pub(crate) fn player_page(frame: &Frame, local: u8) -> usize {
    Standings::new(frame)
        .locate(Viewer::Player(local))
        .map_or(0, |(_, _, page)| page)
}

pub(crate) fn turn(page: usize, count: usize, previous: bool) -> usize {
    (page.min(count - 1) + if previous { count - 1 } else { 1 }) % count
}

pub(crate) fn inspect(frame: &Frame, page: usize, (x, y): (i32, i32)) -> Option<u8> {
    let board = Standings::new(frame);
    let player = board
        .sections(page)
        .find_map(|section| section.at(x, y).map(|p| p.id));
    player
}

pub(crate) fn click(frame: &Frame, page: usize, viewer: Viewer, (x, y): (i32, i32)) -> Action {
    if !(LEFT..LEFT + WIDTH).contains(&x) || !(TOP..END).contains(&y) {
        return Action::Close;
    }
    let standings = Standings::new(frame);
    let n = standings.pages;
    let page = page.min(n - 1);
    if y < TABLE && JUMP.contains(&x) {
        if let Some((_, _, mine)) = standings.locate(viewer) {
            return Action::Page(mine);
        }
    }
    if y >= FOOTER {
        if CLOSE.contains(&x) {
            return Action::Close;
        }
        if n > 1 {
            if PREV.contains(&x) || NEXT.contains(&x) {
                return Action::Page(turn(page, n, PREV.contains(&x)));
            }
            if let Some((target, _)) = tabs(page, n).find(|(_, bounds)| bounds.contains(&x)) {
                return Action::Page(target);
            }
        }
    }
    if frame.phase != Phase::Finished && matches!(viewer, Viewer::Broadcast(_)) {
        for section in standings.sections(page) {
            if let Some(p) = section.at(x, y).filter(|p| p.visible && p.alive()) {
                return Action::Follow(p.id);
            }
        }
    }
    Action::None
}
