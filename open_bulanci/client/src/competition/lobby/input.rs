use super::*;
use winit::keyboard::KeyCode::*;

impl Lobby {
    pub(super) fn begin(&mut self, field: Field) {
        if field == Field::Search {
            self.picker.reset(self.settings().map);
        }
        let draft = self.value(field);
        let mut line = LineEdit::default();
        line.focus(draft.len(), self.clock.as_millis() as u64, true);
        self.focus = Target::Edit(field);
        self.editing = Some(Editing { field, draft, line });
    }

    fn commit(&mut self) {
        let Some(Editing { field, draft, .. }) = self.editing.take() else {
            return;
        };
        let broker = self.via_broker();
        let settings = &mut self.presets[self.selected];
        match field {
            Field::Search => (),
            Field::Name => self.name = draft.trim().to_owned(),
            Field::Room => self.room = draft.trim().to_owned(),
            Field::Address if self.route == Route::Lan => {
                if let Some(port) = draft.parse::<u16>().ok().filter(|p| *p != 0) {
                    if port != self.lan.port {
                        self.lan.reset(port);
                    }
                } else {
                    self.error = Some("Enter a UDP port from 1 to 65535.".to_owned());
                }
            }
            Field::Address if broker => self.broker = draft.trim().to_owned(),
            Field::Address => match self.route {
                Route::Host => self.bind = draft.trim().to_owned(),
                Route::Join => self.server = draft.trim().to_owned(),
                Route::Local | Route::Lan => (),
            },
            Field::Players => {
                if let Ok(n) = draft.parse::<u16>() {
                    settings.seats = n.clamp(2, MAX_PLAYERS as u16) as u8;
                }
            }
            Field::Limit => {
                if let Ok(n) = draft.parse::<u16>() {
                    settings.limit = n.clamp(1, MAX_LIMIT);
                }
            }
        }
    }

    fn generate_room(&mut self) {
        let alphabet = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
        match super::super::rendezvous::random_token() {
            Ok(token) => {
                self.room = token[..6]
                    .iter()
                    .map(|b| alphabet[usize::from(*b) % alphabet.len()] as char)
                    .collect();
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    fn adjust(&mut self, field: Field, amount: i32) {
        let settings = &mut self.presets[self.selected];
        match field {
            Field::Players if settings.mode != Mode::Competitive => {
                settings.seats =
                    (i32::from(settings.seats) + amount).clamp(2, MAX_PLAYERS as i32) as u8;
            }
            Field::Limit => {
                settings.limit =
                    (i32::from(settings.limit) + amount).clamp(1, i32::from(MAX_LIMIT)) as u16
            }
            _ => (),
        }
    }

    fn activate(&mut self, target: Target) -> Option<Action> {
        if !self.enabled(target) {
            return None;
        }
        if self.searching() {
            self.pick(target);
            return None;
        }
        self.error = None;
        self.commit();
        if self.error.is_some() {
            return None;
        }
        self.focus = target;
        match target {
            Target::Tab(route) => {
                if self.route == Route::Lan && route != Route::Lan {
                    self.lan.reset(self.lan.port);
                }
                self.route = route;
                if self.managed_host() && self.room.is_empty() {
                    self.generate_room();
                }
            }
            Target::Game(row) => self.lan.select(self.lan.first() + row),
            Target::Page(dir) => {
                self.lan.select(
                    self.lan
                        .first()
                        .saturating_add_signed(dir as isize * ROWS as isize),
                );
                self.focus = Target::Game(0);
            }
            Target::Edit(field) => self.begin(field),
            Target::RoomAction => {
                if self.room.is_empty() || self.managed_host() {
                    self.generate_room();
                } else {
                    self.room.clear();
                }
                self.focus = Target::Edit(Field::Room);
            }
            Target::Step(field, dir) => {
                self.focus = Target::Edit(field);
                self.adjust(field, i32::from(dir));
            }
            Target::Mode(mode) => self.set_mode(mode),
            Target::Economy => {
                self.presets[self.selected].economy = !self.settings().economy;
            }
            Target::Result(_) | Target::SearchPage(_) | Target::CloseSearch => (),
            Target::Map(id) => self.presets[self.selected].map = id,
            Target::MapPage(dir) => {
                let pages = i32::from(Level::count().div_ceil(MAPS_PER_PAGE));
                let page = i32::from(self.settings().map / MAPS_PER_PAGE);
                let first = (page + i32::from(dir)).rem_euclid(pages) as u8 * MAPS_PER_PAGE;
                self.presets[self.selected].map = first;
                self.focus = Target::Map(first);
            }
            Target::Skill => self.change_skill(1),
            #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
            Target::EditMap => return Some(Action::EditMap(self.settings().map)),
            #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
            Target::Packs => self.show_packs(None),
            Target::Play => return self.start(false),
            Target::Broadcast => return self.start(true),
            Target::Back => return Some(Action::Back),
            #[cfg(target_os = "android")]
            Target::Open => self.open_replay = true,
            Target::Replay => {
                self.lan.reset(self.lan.port);
                return Some(Action::Replay);
            }
        }
        None
    }

    fn change_skill(&mut self, direction: i32) {
        let skill = &mut self.presets[self.selected].bot_skill;
        *skill = ((i32::from(*skill) / 100 + direction).rem_euclid(6) * 100) as u16;
    }

    fn navigate(&mut self, previous: bool) {
        self.commit();
        let settings = self.settings();
        let controls = [
            Target::Tab(self.route),
            Target::Edit(Field::Name),
            Target::Edit(Field::Room),
            Target::RoomAction,
            Target::Edit(Field::Address),
            Target::Game(self.lan.index().unwrap_or_default() % ROWS),
            Target::Mode(settings.mode),
            Target::Map(settings.map),
            Target::Edit(Field::Search),
            Target::Skill,
            Target::Edit(Field::Players),
            Target::Economy,
            Target::Edit(Field::Limit),
            Target::Play,
            Target::Broadcast,
            Target::Back,
            Target::Replay,
            #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
            Target::Packs,
            #[cfg(target_os = "android")]
            Target::Open,
        ];
        let i = controls
            .iter()
            .position(|&t| t == self.focus)
            .unwrap_or_default();
        let count = controls.len();
        for step in 1..=count {
            let at = if previous { count - step } else { step };
            let t = controls[(i + at) % count];
            if self.enabled(t) {
                if let Target::Game(row) = t {
                    self.lan.select(self.lan.first() + row);
                }
                self.focus = t;
                return;
            }
        }
    }

    fn cycle(&mut self, target: Target, amount: i32) {
        self.commit();
        self.error = None;
        let dir = amount.signum();
        let shift = |i: usize, n: usize| (i as i32 + dir).rem_euclid(n as i32) as usize;
        let settings = self.settings();
        let target = match target {
            Target::Tab(_) => {
                let tabs = layout::TABS;
                let mut i = tabs.iter().position(|&t| t == self.route).unwrap();
                loop {
                    i = shift(i, tabs.len());
                    let t = Target::Tab(tabs[i]);
                    if self.enabled(t) {
                        break t;
                    }
                }
            }
            Target::RoomAction
            | Target::Result(_)
            | Target::SearchPage(_)
            | Target::CloseSearch => return,
            Target::Game(_) | Target::Page(_) => {
                self.lan.advance(dir);
                self.focus = Target::Game(self.lan.index().unwrap_or_default() % ROWS);
                return;
            }
            Target::Skill => {
                self.change_skill(dir);
                return;
            }
            Target::MapPage(_) => Target::MapPage(dir as i8),
            #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
            Target::EditMap | Target::Packs => return,
            Target::Map(_) => Target::Map(
                (i32::from(settings.map) + dir).rem_euclid(i32::from(Level::count())) as u8,
            ),
            Target::Mode(_) => Target::Mode(Mode::ALL[shift(self.selected, Mode::ALL.len())]),
            Target::Economy => Target::Economy,
            Target::Edit(field) | Target::Step(field, _) => {
                self.focus = Target::Edit(field);
                self.adjust(field, amount);
                return;
            }
            Target::Play | Target::Broadcast => {
                self.focus = if target == Target::Play {
                    Target::Broadcast
                } else {
                    Target::Play
                };
                return;
            }
            #[cfg(target_os = "android")]
            Target::Open => {
                self.focus = Target::Back;
                return;
            }
            Target::Back | Target::Replay => {
                self.focus = if target == Target::Back && self.last_replay {
                    Target::Replay
                } else {
                    Target::Back
                };
                return;
            }
        };
        self.activate(target);
    }

    fn keyboard(&mut self, input: &Input) -> Option<Action> {
        let key = |k| input.just_pressed(k);
        let shift = input.down(ShiftLeft) || input.down(ShiftRight);
        let enter = key(Enter) || key(NumpadEnter);
        if key(Escape) && self.searching() {
            self.pick(Target::CloseSearch);
            return None;
        }
        if key(Escape) {
            if self.editing.is_some() || self.error.is_some() {
                self.editing = None;
                self.error = None;
                return None;
            }
            return Some(Action::Back);
        }
        if let Some(editor) = &mut self.editing {
            let field = editor.field;
            editor.line.edit(
                &mut editor.draft,
                input,
                self.clock.as_millis() as u64,
                |ch| match field {
                    Field::Name | Field::Room | Field::Search => !ch.is_control(),
                    Field::Address if self.route == Route::Lan => ch.is_ascii_digit(),
                    Field::Address => !ch.is_control() && !ch.is_whitespace(),
                    Field::Players | Field::Limit => ch.is_ascii_digit(),
                },
                |s| {
                    s.len()
                        <= match field {
                            Field::Name => NAME_LIMIT,
                            Field::Search => 128,
                            Field::Address if self.route == Route::Lan => 5,
                            Field::Address | Field::Room => 256,
                            Field::Players => 3,
                            Field::Limit => 4,
                        }
                },
            );
            if !input.text.is_empty() || !input.edit_keys.is_empty() {
                self.error = None;
            }
            if field == Field::Search {
                self.search_keys(input);
            } else if key(Tab) || key(ArrowUp) || key(ArrowDown) {
                self.navigate(key(ArrowUp) || shift);
            } else if enter {
                self.commit();
                self.focus = Target::Play;
            }
            return None;
        }
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        if key(KeyO) {
            return self.activate(Target::Packs);
        }
        if matches!(self.focus, Target::Game(_)) && (key(ArrowDown) || key(ArrowUp)) {
            self.cycle(self.focus, if key(ArrowDown) { 1 } else { -1 });
        } else if key(Tab) || key(ArrowDown) || key(ArrowUp) {
            self.navigate(key(ArrowUp) || shift);
        } else if key(ArrowLeft) || key(ArrowRight) || key(PageUp) || key(PageDown) {
            let step = if shift || key(PageUp) || key(PageDown) {
                10
            } else {
                1
            };
            self.cycle(
                self.focus,
                if key(ArrowLeft) || key(PageDown) {
                    -step
                } else {
                    step
                },
            );
        } else if enter || key(Space) {
            return self.activate(if enter && shift {
                Target::Broadcast
            } else if enter
                && matches!(
                    self.focus,
                    Target::Game(_) | Target::Map(_) | Target::Mode(_) | Target::Tab(_)
                )
            {
                Target::Play
            } else {
                self.focus
            });
        } else if key(KeyF) || key(Slash) {
            return self.activate(Target::Edit(Field::Search));
        } else if key(KeyR) {
            return self.activate(Target::Replay);
        } else if key(KeyB) {
            return self.activate(Target::Broadcast);
        } else if key(KeyP) {
            return self.activate(Target::Play);
        } else if key(KeyM) && self.route.setup() {
            self.cycle(Target::Map(self.settings().map), 1);
        } else if let Some(i) = [Digit1, Digit2, Digit3, Digit4, Digit5]
            .into_iter()
            .position(key)
        {
            self.activate(Target::Mode(Mode::ALL[i]));
        }
        None
    }

    pub fn update(&mut self, input: &Input, dt: Duration) -> Option<Action> {
        self.clock += dt;
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        if self.packs.is_some() {
            return self.pack_input(input);
        }
        if self.route == Route::Lan && self.pressed.is_none() && !input.left_pressed {
            self.lan.poll();
        }
        #[cfg(any(test, target_arch = "wasm32"))]
        while let Some(edit) = crate::input::keyboard::next_edit() {
            if self.editing.is_none() {
                crate::input::keyboard::clear();
                break;
            }
            let action = self.keyboard(&edit);
            if self.editing.is_none() || action.is_some() {
                crate::input::keyboard::clear();
                return action;
            }
        }
        if !input.pressed.is_empty() || !input.text.is_empty() || !input.edit_keys.is_empty() {
            self.hover = None;
            self.pressed = None;
            return self.keyboard(input);
        }
        if input.pointer_cancelled || input.focus_lost {
            self.pressed = None;
            self.hover = None;
            return None;
        }
        if input.pointer_moved || input.left_pressed || input.left_released || input.wheel != 0. {
            self.hover = self.hit(input.mouse);
        }
        if input.left_pressed {
            self.pressed = self.hit(input.pressed_at.unwrap_or(input.mouse));
            self.held = Duration::ZERO;
            if self.pressed.is_none() && !self.searching() {
                self.commit();
            }
        }
        if input.left_down && !input.left_pressed {
            if let Some(Target::Step(field, direction)) =
                self.pressed.filter(|&t| self.hover == Some(t))
            {
                let presses = |hold: Duration| hold.as_millis().saturating_sub(340) / 85;
                let prior = presses(self.held);
                self.held += dt;
                let count = presses(self.held) - prior;
                if count > 0 {
                    self.commit();
                    self.focus = Target::Edit(field);
                    self.adjust(field, count.min(10) as i32 * i32::from(direction));
                }
            }
        }
        if input.left_released {
            if let Some(t) = self.pressed.take().filter(|&t| self.hover == Some(t)) {
                return self.activate(t);
            }
        }
        if input.wheel.is_finite() && input.wheel != 0. {
            if self.searching() {
                self.search_keys(input);
                return None;
            }
            let hovered = self.hover.or_else(|| {
                (input.mouse.0 < 416. && self.route.setup())
                    .then_some(Target::Map(self.settings().map))
            });
            if let Some(t @ Target::Game(_)) = hovered {
                self.cycle(t, if input.wheel < 0. { 1 } else { -1 });
            } else if let Some(
                t @ (Target::Mode(_)
                | Target::Economy
                | Target::Skill
                | Target::Map(_)
                | Target::Step(..)
                | Target::Edit(Field::Players | Field::Limit)),
            ) = hovered
            {
                self.cycle(t, if input.wheel < 0. { -1 } else { 1 });
            }
        }
        None
    }
}
