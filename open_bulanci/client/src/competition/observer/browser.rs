mod display;
mod input;

use super::{Cue, Frame, Observer, Panel, Timeline};
use bulanci_core::arena::{rules::ObjectiveEvent, Event, Mode, MAX_PLAYERS, SOLO};
use std::collections::{BTreeMap, BTreeSet};

type Key = (u32, usize);
const TOP: i32 = 205;
const ROW: i32 = 39;
const ROWS: usize = 7;
const END: i32 = TOP + ROW * ROWS as i32;
const LEFT: i32 = 66;
const RIGHT: i32 = 703;
const RAIL: i32 = 724;
const TABS: [(i32, i32, Filter, &str); 4] = [
    (66, 70, Filter::All, "All"),
    (142, 80, Filter::Kills, "Kills"),
    (228, 116, Filter::Objectives, "Objectives"),
    (350, 98, Filter::Rounds, "Rounds"),
];

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Filter {
    #[default]
    All,
    Kills,
    Objectives,
    Rounds,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Player {
    name: String,
    id: u8,
    team: u8,
}

impl Player {
    fn at(frame: &Frame, id: u8) -> Option<Self> {
        let p = frame.player(id).filter(|p| p.visible && p.connected)?;
        Some(Self {
            name: p.name.clone(),
            id: p.id,
            team: p.team,
        })
    }
}

struct Entry {
    cue: Cue,
    category: Filter,
    round: u16,
    actor: Option<Player>,
    victim: Option<Player>,
    mode: Mode,
}

impl Entry {
    fn new(frame: &Frame, event: Event) -> Option<Self> {
        use ObjectiveEvent::*;
        let (category, subject, other) = match event {
            Event::Kill { killer, victim, .. } => (Filter::Kills, killer, Some(victim)),
            Event::Objective(
                FlagTaken { player }
                | FlagDropped { player }
                | Captured { player }
                | BombTaken { player }
                | BombDropped { player }
                | Planted { player, .. }
                | Defused { player },
            ) => (Filter::Objectives, player, None),
            Event::Objective(FlagReturned { .. } | Detonated { .. } | ZoneClosed { .. }) => {
                (Filter::Objectives, SOLO, None)
            }
            Event::Objective(RoundEnded {
                winner: Some(player),
                ..
            }) if !frame.mode.team_play() => (Filter::Rounds, player, None),
            Event::Objective(RoundStarted { .. } | RoundEnded { .. }) => {
                (Filter::Rounds, SOLO, None)
            }
            _ => return None,
        };
        let actor = if usize::from(subject) >= MAX_PLAYERS {
            None
        } else {
            Some(Player::at(frame, subject)?)
        };
        let victim = if let Some(id) = other {
            Some(Player::at(frame, id)?)
        } else {
            None
        };
        let cue = Cue {
            tick: frame.tick.into(),
            subject,
            other,
            event,
        };
        Some(Self {
            cue,
            category,
            actor,
            victim,
            round: frame.round,
            mode: frame.mode,
        })
    }

    fn participants(&self) -> impl Iterator<Item = &Player> {
        self.actor.iter().chain(&self.victim)
    }
}

#[test]
fn solo_winners_keep_their_identity_and_hidden_players_do_not_enter_event_filters() {
    use crate::competition::hud::widgets::objective_text;
    use bulanci_core::arena::{destruction::COLLAPSE, rules::EndReason, Arena, Settings, Weapon};
    let mut settings = Settings::new(Mode::Lives);
    settings.seats = 8;
    let mut frame = Arena::new(settings).unwrap().frame;
    for seat in [0, 1, 7] {
        let result = ObjectiveEvent::RoundEnded {
            winner: Some(seat),
            reason: EndReason::Eliminated,
        };
        let event = Event::Objective(result);
        let entry = Entry::new(&frame, event).unwrap();
        assert_eq!(entry.actor.unwrap().id, seat);
        assert_eq!(objective_text(frame.mode, result), "wins the match");
        frame.players[usize::from(seat)].visible = false;
        assert!(Entry::new(&frame, event).is_none());
    }
    let falling = Event::Kill {
        killer: COLLAPSE,
        victim: 3,
        weapon: Weapon::Detonator,
    };
    let entry = Entry::new(&frame, falling).unwrap();
    assert!(entry.actor.is_none());
    assert_eq!(entry.participants().next().unwrap().id, 3);
    frame.players[3].visible = false;
    assert!(Entry::new(&frame, falling).is_none());
}

#[derive(Default)]
pub(super) struct Browser {
    events: BTreeMap<Key, Entry>,
    keys: Vec<Key>,
    players: Vec<Player>,
    filter: Filter,
    player: Option<Player>,
    choosing: bool,
    selected: usize,
    first: usize,
    drag: Option<input::Gesture>,
    dirty: bool,
    through: Option<u32>,
    indexed: u32,
}

impl Browser {
    pub(super) fn cancel(&mut self) {
        self.drag = None;
    }

    pub(super) fn index(&mut self, frame: &Frame) {
        for (i, &event) in frame.events.iter().enumerate() {
            if let Some(entry) = Entry::new(frame, event) {
                self.dirty |= self.events.insert((frame.tick, i), entry).is_none();
            }
        }
        self.through = Some(self.through.unwrap_or_default().max(frame.tick));
    }
}

impl Browser {
    fn live(&mut self, timeline: &Timeline) {
        let now = timeline.frame().map_or(0, |f| f.tick);
        let first = timeline.bounds().0 as u32;
        let start = match self.through {
            Some(last) if last <= now => last,
            _ => first,
        };
        while self
            .events
            .first_key_value()
            .is_some_and(|((tick, _), _)| *tick < first)
        {
            self.events.pop_first();
            self.dirty = true;
        }
        while self
            .events
            .last_key_value()
            .is_some_and(|((tick, _), _)| *tick >= start)
        {
            self.events.pop_last();
            self.dirty = true;
        }
        self.through = Some(now);
        for f in timeline.history(start, now) {
            self.index(f);
        }
    }

    fn rebuild(&mut self) {
        self.dirty = false;
        let selected = self.keys.get(self.selected).copied();
        let mut players = BTreeSet::new();
        for entry in self.events.values() {
            players.extend(entry.participants());
        }
        self.players = players.into_iter().cloned().collect();
        if self
            .player
            .as_ref()
            .is_some_and(|p| !self.players.contains(p))
        {
            self.player = None;
        }
        self.keys.clear();
        for (&key, entry) in &self.events {
            if self.filter != Filter::All && self.filter != entry.category {
                continue;
            }
            if self
                .player
                .as_ref()
                .is_some_and(|p| !entry.participants().any(|a| a == p))
            {
                continue;
            }
            self.keys.push(key);
        }
        if !self.choosing {
            if let Some(key) = selected {
                self.selected = self.keys.partition_point(|&k| k < key);
            }
        }
        self.focus(self.selected);
    }

    fn count(&self) -> usize {
        if self.choosing {
            self.players.len() + 1
        } else {
            self.keys.len()
        }
    }

    fn focus(&mut self, selection: usize) {
        self.selected = selection.min(self.count().saturating_sub(1));
        self.first = self
            .first
            .clamp(self.selected.saturating_sub(ROWS - 1), self.selected)
            .min(self.count().saturating_sub(ROWS));
    }

    fn nearest(&mut self, now: u32) {
        let next = self.keys.partition_point(|&(tick, _)| tick < now);
        self.first = next.saturating_sub(ROWS / 2);
        self.focus(next);
    }
}

impl Observer {
    pub fn scan(&mut self, frame: &Frame) {
        self.index_recording(frame);
        self.browser.indexed = frame.tick;
    }

    pub fn browsing(&self) -> bool {
        self.panel == Panel::Events && !self.hidden
    }

    pub(super) fn refresh_events(&mut self) {
        if self.browsing() {
            if self.recording.is_none() {
                self.browser.live(&self.timeline);
            }
            if self.browser.dirty {
                self.browser.rebuild();
            }
        }
    }

    pub(super) fn events_panel(&mut self) {
        self.release();
        self.show(Panel::Events);
        if !self.browsing() {
            return;
        }
        self.browser.choosing = false;
        if self.recording.is_none() {
            self.browser.through = None;
        }
        self.refresh_events();
        let now = self
            .timeline
            .highlight()
            .map_or_else(|| self.frame().map_or(0, |f| f.tick), |cue| cue.tick as u32);
        self.browser.nearest(now);
    }
}
