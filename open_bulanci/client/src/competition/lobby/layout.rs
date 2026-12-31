use super::*;

#[cfg(not(target_arch = "wasm32"))]
pub(super) const TABS: [Route; 4] = [Route::Local, Route::Host, Route::Lan, Route::Join];
#[cfg(target_arch = "wasm32")]
pub(super) const TABS: [Route; 3] = [Route::Local, Route::Host, Route::Join];

#[derive(Clone, Copy)]
pub(super) struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Area {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub fn cx(self) -> i32 {
        self.x + self.w / 2
    }

    pub fn cy(self) -> i32 {
        self.y + self.h / 2
    }

    pub(super) fn contains(self, (x, y): (f32, f32)) -> bool {
        (self.x as f32..(self.x + self.w) as f32).contains(&x)
            && (self.y as f32..(self.y + self.h) as f32).contains(&y)
    }
}

const GRID_WIDTH: i32 = 372;
const GAP: i32 = 3;
const ROW_HEIGHT: i32 = 49;
const GRID_BOTTOM: i32 = 517;

pub(super) struct Gallery {
    columns: i32,
    pub top: i32,
}

impl Gallery {
    pub fn new(count: u8) -> Self {
        let (columns, rows) = match count {
            0..=4 => (4, 1),
            5 => (5, 1),
            6..=8 => (4, 2),
            9..=10 => (5, 2),
            _ => (4, 3),
        };
        Self {
            columns,
            top: GRID_BOTTOM + GAP - ROW_HEIGHT * rows,
        }
    }

    pub fn card(&self, id: u8) -> Area {
        let index = i32::from(id % MAPS_PER_PAGE);
        let row = index / self.columns;
        let col = index % self.columns;
        let edge = |n| n * (GRID_WIDTH + GAP) / self.columns;
        Area::new(
            24 + edge(col),
            self.top + row * ROW_HEIGHT,
            edge(col + 1) - edge(col) - GAP,
            ROW_HEIGHT - GAP,
        )
    }

    pub fn filters(&self) -> i32 {
        self.top - 124
    }
}

impl Target {
    pub(super) fn area(self) -> Area {
        use Target::*;
        match self {
            Tab(tab) => {
                let i = TABS.iter().position(|t| *t == tab).unwrap() as i32;
                #[cfg(target_arch = "wasm32")]
                let (x, w) = (436 + i * 110, 104);
                #[cfg(not(target_arch = "wasm32"))]
                let (x, w) = match tab {
                    Route::Lan => (612, 60),
                    Route::Join => (678, 82),
                    _ => (436 + i * 88, 82),
                };
                Area::new(x, 38, w, 40)
            }
            Page(dir) => Area::new(if dir < 0 { 658 } else { 712 }, 180, 48, 42),
            Game(row) => Area::new(436, 230 + 66 * row as i32, 324, 61),
            Edit(Field::Room) => Area::new(24, 88, 272, 42),
            RoomAction => Area::new(302, 88, 94, 42),
            Edit(Field::Search) if Level::count() > MAPS_PER_PAGE => {
                Area::new(178, Gallery::new(Level::count()).filters() - 2, 58, 44)
            }
            Edit(Field::Search) => Area::new(204, Gallery::new(Level::count()).filters(), 192, 40),
            SearchPage(dir) => Area::new(if dir < 0 { 304 } else { 352 }, 138, 44, 44),
            CloseSearch => Area::new(352, 88, 44, 44),
            Result(index) => Area::new(24, 188 + index as i32 * 48, 372, 45),
            Edit(Field::Name) => Area::new(436, 86, 324, 40),
            Edit(Field::Address) => Area::new(436, 132, 324, 40),
            Mode(mode) => {
                let i = bulanci_core::arena::Mode::ALL
                    .iter()
                    .position(|m| *m == mode)
                    .unwrap();
                Area::new(436, 195 + 39 * i as i32, 324, 36)
            }
            Edit(field) | Step(field, _) => {
                let x = if field == Field::Players { 436 } else { 604 };
                let (offset, w) = match self {
                    Step(_, -1) => (0, 44),
                    Step(_, _) => (112, 44),
                    _ => (44, 68),
                };
                Area::new(x + offset, 446, w, 44)
            }
            Play => Area::new(436, 512, 156, 50),
            Economy => Area::new(436, 446, 156, 44),
            Broadcast => Area::new(604, 512, 156, 50),
            Map(id) => Gallery::new(Level::count()).card(id),
            MapPage(dir) => Area::new(
                if dir < 0 { 304 } else { 352 },
                Gallery::new(Level::count()).filters() - 2,
                44,
                44,
            ),
            Skill => {
                let width = if Level::count() > MAPS_PER_PAGE {
                    148
                } else {
                    173
                };
                Area::new(24, Gallery::new(Level::count()).filters(), width, 40)
            }
            #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
            EditMap => Area::new(338, 534, 64, 44),
            #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
            Packs => Area::new(24, 78, 372, 38),
            Back => Area::new(24, 534, 110, 44),
            Replay => Area::new(146, 534, 184, 44),
            #[cfg(target_os = "android")]
            Open => Area::new(338, 534, 64, 44),
        }
    }
}

impl Lobby {
    pub(super) fn enabled(&self, t: Target) -> bool {
        match t {
            Target::Tab(Route::Lan) => !cfg!(target_arch = "wasm32"),
            Target::Game(row) => {
                self.route == Route::Lan && self.lan.first() + row < self.lan.games.len()
            }
            Target::Page(dir) => {
                self.route == Route::Lan
                    && if dir < 0 {
                        self.lan.first() > 0
                    } else {
                        self.lan.first() + ROWS < self.lan.games.len()
                    }
            }
            Target::Play | Target::Broadcast if self.route == Route::Lan => self
                .lan
                .current()
                .is_some_and(|game| game.listing.available(t == Target::Broadcast)),
            Target::Replay => self.last_replay,
            Target::RoomAction => {
                self.route == Route::Host || (self.route == Route::Join && !self.room.is_empty())
            }
            Target::Edit(Field::Room) => self.route.manual(),
            Target::Edit(Field::Address) => self.route != Route::Local,
            Target::Edit(Field::Name) => true,
            Target::MapPage(_) => self.route.setup() && Level::count() > MAPS_PER_PAGE,
            Target::Edit(Field::Search) => self.route.setup() && Level::count() > 1,
            Target::Result(row) => self.searching() && row < self.picker.rows().len(),
            Target::SearchPage(_) => self.searching() && self.picker.len() > picker::ROWS,
            Target::CloseSearch => self.searching(),
            Target::Skill => self.route.setup(),
            Target::Economy => self.route.setup() && self.settings().mode == Mode::Competitive,
            Target::Edit(Field::Players) | Target::Step(Field::Players, _) => {
                self.route.setup() && self.settings().mode != Mode::Competitive
            }
            Target::Mode(_) | Target::Step(..) | Target::Edit(Field::Limit) | Target::Map(_) => {
                self.route.setup()
            }
            _ => true,
        }
    }

    pub(super) fn hit(&self, p: (f32, f32)) -> Option<Target> {
        use Target::*;
        if self.searching() {
            if !Area::new(14, 78, 392, 450).contains(p) {
                return Some(CloseSearch);
            }
            return [CloseSearch, SearchPage(-1), SearchPage(1)]
                .into_iter()
                .chain((0..self.picker.rows().len()).map(Result))
                .find(|&t| self.enabled(t) && t.area().contains(p));
        }
        TABS.into_iter()
            .map(Tab)
            .chain([
                Edit(Field::Name),
                Edit(Field::Room),
                RoomAction,
                Edit(Field::Address),
            ])
            .chain(bulanci_core::arena::Mode::ALL.into_iter().map(Mode))
            .chain((0..ROWS).map(Game))
            .chain([Page(-1), Page(1)])
            .chain([Economy])
            .chain(
                [Field::Players, Field::Limit]
                    .into_iter()
                    .flat_map(|f| [Step(f, -1), Edit(f), Step(f, 1)]),
            )
            .chain(self.maps().map(Map))
            .chain([Skill, Edit(Field::Search), MapPage(-1), MapPage(1)])
            .chain([
                Play,
                Broadcast,
                Back,
                Replay,
                #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
                EditMap,
                #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
                Packs,
                #[cfg(target_os = "android")]
                Open,
            ])
            .find(|&t| self.enabled(t) && t.area().contains(p))
    }
}
