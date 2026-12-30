use super::{Control, Menus, ScoreRow};
use crate::arena::RetailAssets;
use crate::gfx::Texture;
use bulanci_core::scene::host::SceneRandom;

const FIRST_PLACE: u32 = 0x100b4;
const TRACKS_PER_PLACE: u32 = 4;
const NO_RECORD_PLACE: u32 = 3;

pub(super) struct ColorSet;

impl ColorSet {
    const COLUMNS: i32 = 4;
    const ROWS: i32 = 2;
    const BORDER: i32 = 1;
    pub(super) const COUNT: u8 = (Self::COLUMNS * Self::ROWS) as u8;
    pub(super) const WIDTH: i32 = 20;
    pub(super) const HEIGHT: i32 = 15;

    pub(super) fn select(control: &Control, (x, y): (i32, i32)) -> u8 {
        let column = (x - control.x).clamp(0, control.w - 2 * Self::BORDER) / Self::WIDTH;
        let row = (y - control.y).clamp(0, control.h - 2 * Self::BORDER) / Self::HEIGHT;
        ((row * Self::COLUMNS + column) as u8).min(Self::COUNT - 1)
    }

    pub(super) fn origin(control: Control, color: u8) -> (i32, i32) {
        let index = i32::from(color);
        (
            control.x + index % Self::COLUMNS * (Self::WIDTH + Self::BORDER),
            control.y + index / Self::COLUMNS * (Self::HEIGHT + Self::BORDER),
        )
    }
}

pub(super) fn standings(rows: &[ScoreRow]) -> impl Iterator<Item = (usize, &ScoreRow)> {
    let mut place = 0;
    rows.iter().enumerate().map(move |(i, row)| {
        if i > 0 && row.score != rows[i - 1].score {
            place += 1;
        }
        (place, row)
    })
}

struct Portrait {
    first: u32,
    sequence: u32,
    started: Option<u64>,
    frame: usize,
}

impl Portrait {
    fn new(place: u32, random: &SceneRandom) -> Self {
        let first = FIRST_PLACE + place * TRACKS_PER_PLACE;
        Self {
            first,
            sequence: first + Self::choose_track(random),
            started: None,
            frame: 0,
        }
    }

    fn choose_track(random: &SceneRandom) -> u32 {
        random.range(0, i64::from(TRACKS_PER_PLACE - 1)) as u32
    }

    fn finish_track(&mut self, random: &SceneRandom, started: Option<u64>) {
        self.sequence = self.first + Self::choose_track(random);
        self.started = started;
        self.frame = 0;
    }

    fn advance(&mut self, random: &SceneRandom, assets: &RetailAssets, previous: u64, now: u64) {
        let elapsed = now.saturating_sub(*self.started.get_or_insert(previous));
        if assets
            .last_frame_ms(self.sequence)
            .is_some_and(|end| elapsed >= end)
        {
            self.finish_track(random, Some(now));
        } else {
            self.frame = assets.frame_once(self.sequence, elapsed as u32);
        }
    }
}

#[derive(Default)]
pub(super) struct Portraits {
    random: SceneRandom,
    players: Vec<Portrait>,
}

impl Portraits {
    pub(super) fn clear(&mut self) {
        self.players.clear();
    }

    pub(super) fn finish_scores(&mut self) {
        for portrait in &mut self.players {
            portrait.finish_track(&self.random, None);
        }
    }

    pub(super) fn lobby(&mut self, count: usize) {
        self.players.clear();
        self.players
            .resize_with(count, || Portrait::new(0, &self.random));
    }

    pub(super) fn scores(&mut self, rows: &[ScoreRow], new_record: bool) {
        self.players.clear();
        for (place, _) in standings(rows) {
            let pose = if rows.len() == 1 && !new_record {
                NO_RECORD_PLACE
            } else {
                place as u32
            };
            self.players.push(Portrait::new(pose, &self.random));
        }
    }

    pub(super) fn image(&self, slot: usize, color: u8, assets: &RetailAssets) -> Option<Texture> {
        let portrait = self.players.get(slot)?;
        assets.tinted(portrait.sequence, portrait.frame, color)
    }
}

impl Menus {
    pub(crate) fn set_random(&mut self, random: SceneRandom) {
        self.portraits.random = random;
    }

    pub(crate) fn set_random_source_state(&mut self, state: u32) {
        self.portraits.random.reseed(state);
    }

    pub(crate) fn update_portraits(
        &mut self,
        assets: Option<&RetailAssets>,
        previous: u64,
        now: u64,
    ) {
        let Some(assets) = assets else { return };
        let podium = self.showing_scores();
        let advance = |portrait: &mut Portrait| {
            portrait.advance(&self.portraits.random, assets, previous, now)
        };
        let players = self.portraits.players.iter_mut();
        if podium {
            players.for_each(advance);
        } else {
            players.rev().for_each(advance);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Input;
    use crate::menus::Settings;
    use bulanci_core::levels::LevelRuntime;
    use std::path::Path;

    fn setup() -> Menus {
        Menus::new(Settings::default(), LevelRuntime::catalog(1).unwrap())
    }

    #[test]
    fn moving_through_the_menu_keeps_the_selected_player_color() {
        use winit::keyboard::KeyCode::*;

        let mut menu = setup();
        assert!(menu.open("setup/create/2/2/lan"));
        menu.entries[0].color = 4;
        let focus = menu.focus;
        let level = menu.selected_round().level;
        for key in [ArrowRight, ArrowLeft, Space, ArrowDown, ArrowUp] {
            let mut input = Input::default();
            input.key(key, true);
            assert!(menu.update(&input).is_none());
            assert_eq!(menu.entries[0].color, 4);
            assert_eq!(menu.focus, focus);
            assert_eq!(menu.selected_round().level, level);
        }
        let mut input = Input::default();
        input.mouse = (271., 68.);
        input.wheel = 1.;
        assert!(menu.update(&input).is_none());
        assert_eq!(menu.focus, focus);
        assert_eq!(menu.selected_round().level, level);
    }

    #[test]
    fn portraits_take_their_next_tracks_before_the_menu_background_ticks() -> anyhow::Result<()> {
        use crate::app::ClientApp;
        use crate::options::Options;
        use std::time::Duration;

        let mut app = ClientApp::new(&Options::reference([
            "--skip-intro".into(),
            "--seed".into(),
            "42".into(),
        ])?)?;
        let input = Input::default();
        app.update(&input, Duration::ZERO)?;
        assert!(app.menus.open("setup/create/2/2/lan"));
        app.update(&input, Duration::from_secs(4))?;
        let seed = 7;
        let expected = SceneRandom::new(seed);
        app.menus.set_random_source_state(seed);
        app.update(&input, Duration::from_secs(9))?;
        for portrait in app.menus.portraits.players.iter().rev() {
            assert_eq!(
                portrait.sequence,
                FIRST_PLACE + Portrait::choose_track(&expected)
            );
        }
        Ok(())
    }

    #[test]
    fn a_color_changes_on_press_and_stays_selected_when_dragging_away() {
        let mut menu = setup();
        assert!(menu.open("setup/create/2/2/lan"));
        let second = menu.entries[1].color;
        let mut input = Input::default();
        input.mouse = (331., 82.);
        input.button(true);
        menu.update(&input);
        assert_eq!(menu.entries[0].color, 7);
        input.reset();
        input.mouse = (406., 68.);
        input.button(false);
        menu.update(&input);
        assert_eq!(menu.entries[0].color, 7);
        assert_eq!(menu.entries[1].color, second);
    }

    #[test]
    fn only_visible_players_draw_from_the_shared_random_sequence() {
        let mut menu = setup();
        let random = SceneRandom::new(0);
        menu.set_random(random.clone());
        menu.set_random_source_state(7);
        let expected = SceneRandom::new(7);
        assert!(menu.open("settings"));
        assert!(menu.open("setup/create/4/2/lan"));
        assert_eq!(menu.portraits.players.len(), 2);
        for player in &menu.portraits.players {
            assert_eq!(
                player.sequence,
                FIRST_PLACE + Portrait::choose_track(&expected)
            );
        }
        menu.pop();
        assert!(menu.portraits.players.is_empty());
        assert_eq!(random.range(0, 32767), expected.range(0, 32767));
    }

    #[test]
    fn score_ties_share_the_same_pose_and_a_missed_record_uses_last_place() {
        let mut portraits = Portraits::default();
        let rows = [9, 9, 2, 1].map(|n| ScoreRow::record(String::new(), n, 0));
        portraits.scores(&rows, false);
        for (portrait, place) in portraits.players.iter().zip([0, 0, 1, 2]) {
            assert_eq!(portrait.first, FIRST_PLACE + place * TRACKS_PER_PLACE);
        }
        portraits.scores(&rows[..1], false);
        assert_eq!(
            portraits.players[0].first,
            FIRST_PLACE + NO_RECORD_PLACE * TRACKS_PER_PLACE
        );
        portraits.scores(&rows[..1], true);
        assert_eq!(portraits.players[0].first, FIRST_PLACE);
    }

    #[test]
    fn simultaneous_lobby_portraits_restart_in_reverse_order() {
        let assets =
            RetailAssets::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig")).unwrap();
        let mut menu = setup();
        assert!(menu.open("setup/create/2/2/lan"));
        for portrait in &mut menu.portraits.players {
            portrait.sequence = FIRST_PLACE;
        }
        menu.set_random_source_state(1);
        let expected = SceneRandom::new(1);
        let end = assets.last_frame_ms(FIRST_PLACE).unwrap();
        menu.update_portraits(Some(&assets), 0, end - 1);
        assert!(menu.portraits.players.iter().all(|p| p.frame == 13));
        menu.update_portraits(Some(&assets), end - 1, end);
        for portrait in menu.portraits.players.iter().rev() {
            assert_eq!(portrait.frame, 0);
            assert_eq!(
                portrait.sequence,
                FIRST_PLACE + Portrait::choose_track(&expected)
            );
        }
    }

    #[test]
    fn simultaneous_podium_portraits_restart_from_left_to_right() {
        let assets =
            RetailAssets::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig")).unwrap();
        let mut menu = setup();
        menu.score(vec![ScoreRow::record(String::new(), 0, 0); 3]);
        for portrait in &mut menu.portraits.players {
            portrait.sequence = FIRST_PLACE;
        }
        menu.set_random_source_state(0);
        let expected = SceneRandom::new(0);
        let end = assets.last_frame_ms(FIRST_PLACE).unwrap();
        menu.update_portraits(Some(&assets), 0, end);
        for portrait in &menu.portraits.players {
            assert_eq!(
                portrait.sequence,
                FIRST_PLACE + Portrait::choose_track(&expected)
            );
        }
    }
}
