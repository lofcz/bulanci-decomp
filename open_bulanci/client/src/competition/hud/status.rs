use super::{widgets::*, Action, Camera, Controls, Hud};
use crate::competition::controls::bindings::{Bindings, Wheel};
use crate::gfx::Color;
use bulanci_core::arena::{
    combat::{dash_cooldown, pistol_reload},
    rules::economy,
    Actor, Frame, Mode, Phase, Weapon, HZ, MAX_HEALTH,
};

impl Hud {
    pub(super) fn feedback(&self, d: &mut Deck, frame: &Frame, player: &Actor, camera: Camera) {
        let now = frame.tick;
        if let Some(tick) = self.hurt.filter(|tick| now.saturating_sub(*tick) < HZ / 3) {
            let fade = 1. - now.saturating_sub(tick) as f32 / (HZ / 3) as f32;
            d.canvas.draw_rectangle_lines(
                1,
                1,
                798,
                598,
                Color::new(255, 60, 30, (200. * fade) as u8),
            );
            d.canvas.draw_rectangle_lines(
                2,
                2,
                796,
                596,
                Color::new(255, 60, 30, (120. * fade) as u8),
            );
        }
        if let Some((tick, amount, kill)) = self
            .hit
            .filter(|(tick, _, _)| now.saturating_sub(*tick) < HZ / 4)
        {
            let [x, y] = camera.project(player.aim);
            let ink = if kill { GOLD } else { WHITE };
            let gap = 7. + now.saturating_sub(tick) as f32 * 0.23;
            for (dx, dy) in [(1., 1.), (-1., 1.), (1., -1.), (-1., -1.)] {
                d.canvas
                    .line(x + dx * gap, y + dy * gap, 6. * dx, 6. * dy, 4., INK);
                d.canvas
                    .line(x + dx * gap, y + dy * gap, 6. * dx, 6. * dy, 2., ink);
            }
            if amount > 0 {
                let text = amount.to_string();
                let (x, y) = (x.round() as i32 + 1, y.round() as i32 - 23);
                d.center(x + 1, y + 1, &text, INK);
                d.center(x, y, &text, ink);
            }
        }
        let max_width = if frame.objectives.vote.is_some() {
            190
        } else {
            270
        };
        for (i, cue) in self.feed.iter().rev().enumerate() {
            let text = d.fit(&d.message(cue, frame), max_width);
            let width = d.font.width(&text) + 24;
            let y = 83 + i as i32 * 28;
            let color = if cue.subject == player.id {
                AQUA
            } else if cue.other == Some(player.id) {
                RED
            } else {
                PALE
            };
            d.panel(788 - width, y, width, 25, GLASS);
            d.fill(785, y + 2, 3, 21, color);
            d.text(798 - width, y + 12, &text, color);
        }
        if let Some(label) = outcome(frame) {
            d.banner(&label, 206, GOLD);
            if let Some(mvp) = frame.players.iter().find(|p| p.round_mvp) {
                d.banner(&format!("MVP   {}", mvp.name), 245, team(mvp.team));
            }
        } else if !player.alive() && frame.phase == Phase::Live {
            let text = if player.respawn_at > now {
                format!("Respawn in {}", (player.respawn_at - now).div_ceil(HZ))
            } else if frame.mode == Mode::Competitive {
                "Waiting for next round".into()
            } else {
                "Eliminated".into()
            };
            d.banner(&text, 206, WHITE);
        } else if let Some((_, label)) = self
            .notice
            .as_ref()
            .filter(|(tick, _)| now.saturating_sub(*tick) < 3 * HZ)
        {
            d.banner(label, 206, GOLD);
        }
    }
}

impl Deck<'_> {
    pub(crate) fn banner(&mut self, label: &str, y: i32, color: Color) {
        let text = self.fit(label, 412);
        let width = self.font.width(&text) + 40;
        self.panel(400 - width / 2, y - 18, width, 36, INK);
        self.center(400, y, &text, color);
    }

    pub(super) fn vitals(
        &mut self,
        frame: &Frame,
        p: &Actor,
        controls: &Controls,
        choose: bool,
        touch: bool,
    ) {
        let hp = p.hp.clamp(0, MAX_HEALTH);
        let now = frame.tick;
        self.panel(12, 520, 776, 68, INK);
        self.fill(12, 522, 4, 64, team(p.team));
        for x in [188, 299, 535] {
            self.fill(x, 531, 1, 46, LINE);
        }
        let ink = if hp <= 25 { RED } else { AQUA };
        self.text(26, 537, &self.fit(&p.name, 105), team(p.team));
        let health = format!("{hp} HP");
        self.text(178 - self.font.width(&health), 537, &health, ink);
        self.fill(26, 550, 152, 7, LINE);
        self.fill(26, 550, 152 * i32::from(hp) / i32::from(MAX_HEALTH), 7, ink);
        for i in 1..10 {
            self.fill(26 + i * 152 / 10, 550, 2, 7, INK);
        }
        self.text(26, 571, &format!("{} K    {} D", p.kills, p.deaths), PALE);
        if economy::enabled(frame) {
            let cash = format!("${}", p.cash);
            self.text(178 - self.font.width(&cash), 571, &cash, GOLD);
        }
        if choose && economy::buy_time(frame) {
            let time = frame.phase_end - now;
            let seconds = time.div_ceil(HZ);
            let ink = if seconds <= 3 { RED } else { GOLD };
            self.center(244, 537, if touch { "Buy" } else { "Buy    I" }, ink);
            self.fill(202, 550, 84, 7, LINE);
            self.fill(
                202,
                550,
                (84 * time.min(economy::BUY_TICKS) / economy::BUY_TICKS) as i32,
                7,
                ink,
            );
            self.center(244, 571, &format!("{seconds}s left"), WHITE);
        } else {
            self.dash(frame, p, controls.walking);
        }
        self.loadout(frame, p, choose, touch);
        self.objective(
            frame,
            p,
            controls.camera,
            if touch {
                "hand"
            } else {
                controls.bindings.name(Action::Interact)
            },
        );
    }

    fn dash(&mut self, frame: &Frame, p: &Actor, walking: bool) {
        let now = frame.tick;
        let dash = p.dash_ready.saturating_sub(now);
        let ready = dash == 0 && p.alive() && frame.phase == Phase::Live;
        let status = if !p.alive() || frame.phase != Phase::Live {
            "Wait".to_string()
        } else if p.dash_until > now {
            "Dashing".to_string()
        } else if ready {
            "Ready".to_string()
        } else {
            format!("{:.1}s", dash as f32 / HZ as f32)
        };
        self.center(
            244,
            537,
            if walking { "Walk  /  Dash" } else { "Dash" },
            if walking { AQUA } else { WHITE },
        );
        self.fill(202, 550, 84, 7, LINE);
        let charge = dash_cooldown().saturating_sub(dash) * 84 / dash_cooldown();
        self.fill(202, 550, charge as i32, 7, if ready { GOLD } else { PALE });
        self.center(244, 571, &status, if ready { GOLD } else { PALE });
    }

    fn loadout(&mut self, frame: &Frame, p: &Actor, choose: bool, touch: bool) {
        let now = frame.tick;
        if choose {
            self.fill(314, 528, 20, 19, LINE);
            if touch {
                for side in [-1., 1.] {
                    self.canvas.line(324., 535., side * 5., 5., 2., AQUA);
                }
            } else {
                self.center(324, 538, "I", AQUA);
            }
        }
        self.text(if choose { 342 } else { 314 }, 538, p.weapon.name(), WHITE);
        let reload = p.weapon == Weapon::Pistol && p.reload_ready > now;
        if reload {
            self.text(453, 538, "Reload", GOLD);
            self.fill(314, 548, 206, 2, LINE);
            let width =
                206 * pistol_reload().saturating_sub(p.reload_ready - now) / pistol_reload();
            self.fill(314, 548, width as i32, 2, GOLD);
        } else {
            let ammo = p.ammo[p.weapon as usize];
            self.text(
                456,
                538,
                &format!("{ammo} left"),
                if ammo == 0 { RED } else { AQUA },
            );
        }
        for (i, weapon) in Weapon::ALL.into_iter().enumerate() {
            let x = 314 + i as i32 * 21;
            let active = p.weapon == weapon;
            self.fill(x, 555, 18, 22, if active { GOLD } else { LINE });
            self.center(
                x + 9,
                566,
                &((i + 1) % 10).to_string(),
                if active {
                    INK
                } else if p.ammo[i] > 0 {
                    WHITE
                } else {
                    Color::new(120, 130, 142, 255)
                },
            );
        }
    }

    fn objective(&mut self, f: &Frame, p: &Actor, camera: Camera, use_key: &str) {
        let map = f.map();
        let bomb = &f.objectives.bomb;
        let team_id = usize::from(p.team);
        let zone = &f.objectives.zone;
        let (goal, label, destination) = match f.mode {
            Mode::Competitive if bomb.user == Some(p.id) => {
                let action = if bomb.planted() {
                    "Defusing"
                } else {
                    "Planting"
                };
                let left = u32::from(bomb.duration.saturating_sub(bomb.progress));
                (
                    action,
                    format!("Hold {use_key}    {:.1}s", left as f32 / HZ as f32),
                    None,
                )
            }
            Mode::Competitive if bomb.planted() => {
                let action = if p.team == bomb.attackers {
                    "Protect the bomb".to_owned()
                } else if bomb.kit == Some(p.id) {
                    format!("Hold {use_key} to defuse with kit")
                } else {
                    format!("Hold {use_key} to defuse")
                };
                ("Bomb planted", action, Some(bomb.pos))
            }
            Mode::Competitive if bomb.carrier == Some(p.id) => {
                let site = map
                    .sites
                    .iter()
                    .min_by_key(|site| site.distance_squared(p.pos))
                    .copied();
                ("Carry the bomb", format!("Hold {use_key} at A or B"), site)
            }
            Mode::Competitive if bomb.attackers == p.team => {
                if bomb.carrier.is_some() {
                    ("Attack", "Escort the carrier".to_string(), Some(bomb.pos))
                } else {
                    ("Attack", "Recover the bomb".to_string(), Some(bomb.pos))
                }
            }
            Mode::Competitive => {
                let text = if bomb.kit == Some(p.id) {
                    "Defuse kit equipped"
                } else {
                    "Guard both sites"
                };
                ("Defend A and B", text.to_string(), None)
            }
            Mode::Ctf if team_id < 2 => {
                let own = f.objectives.flags[team_id];
                let enemy = f.objectives.flags[1 - team_id];
                if enemy.carrier == Some(p.id) {
                    (
                        "You have the flag",
                        if own.home() {
                            "Return to base"
                        } else {
                            "Your flag must be home"
                        }
                        .to_string(),
                        Some(map.flags[team_id]),
                    )
                } else if !own.home() {
                    (
                        "Our flag is away",
                        "Recover the flag".to_string(),
                        Some(own.pos),
                    )
                } else if enemy.carrier.is_some() {
                    (
                        "Flag taken",
                        "Escort the carrier".to_string(),
                        Some(enemy.pos),
                    )
                } else {
                    (
                        "Capture the flag",
                        format!("First to {}", f.limit),
                        Some(enemy.pos),
                    )
                }
            }
            Mode::BattleRoyale => {
                let away = !zone.contains(p.pos);
                let shrinking = zone.starts_at <= f.tick;
                let seconds = (if shrinking {
                    zone.closes_at
                } else {
                    zone.starts_at
                })
                .saturating_sub(f.tick)
                .div_ceil(HZ);
                let text = if shrinking {
                    format!("Closes in {}", stamp(seconds))
                } else {
                    format!("Shrinks in {}", stamp(seconds))
                };
                (
                    if away {
                        "Outside safe area"
                    } else {
                        "Next safe area"
                    },
                    text,
                    Some(zone.next_center),
                )
            }
            Mode::Lives => (
                "Lives remaining",
                format!("{} / {}", p.lives, f.limit),
                None,
            ),
            _ => (
                "Team deathmatch",
                format!("First to {} kills", f.limit),
                None,
            ),
        };
        let width = if destination.is_some() { 176 } else { 226 };
        self.text(551, 540, &self.fit(goal, width), GOLD);
        self.text(551, 566, &self.fit(&label, width), WHITE);
        if let Some(target) = destination {
            let [px, py] = camera.project(p.pos);
            let [tx, ty] = camera.project(target);
            self.arrow(tx - px, ty - py);
        }
    }

    fn arrow(&mut self, x: f32, y: f32) {
        let l = x.hypot(y);
        self.canvas.draw_circle(752, 553, 19., LINE);
        if l < 1. {
            self.canvas.draw_circle(752, 553, 4., GOLD);
            return;
        }
        let (dx, dy) = (x / l, y / l);
        let (tip_x, tip_y) = (752. + dx * 10., 553. + dy * 10.);
        self.canvas
            .line(tip_x, tip_y, -dx * 20., -dy * 20., 3., GOLD);
        for sign in [-1., 1.] {
            self.canvas.line(
                tip_x,
                tip_y,
                -dx * 9. + sign * dy * 8.,
                -dy * 9. - sign * dx * 8.,
                3.,
                GOLD,
            );
        }
    }

    pub(super) fn player_help(&mut self, touch: bool, frame: &Frame, bindings: &Bindings) {
        let armory = economy::enabled(frame);
        if touch {
            self.touch_help(frame.mode, armory);
            return;
        }
        use Action::*;
        let key = |action| bindings.name(action);
        let movement = format!(
            "{} {} {} {}   or arrows",
            key(Forward),
            key(Left),
            key(Back),
            key(Right)
        );
        let actions = format!("{}   /   {}   /   {}", key(Walk), key(Dash), key(Jump));
        let marks = format!("{}   /   {}", key(Mark), key(Danger));
        let plant = format!("Hold {}", key(Interact));
        let drop = format!("{}   or tap Drop bomb", key(Action::Drop));
        let cycle = format!("I   /   {} or {}", key(Cycle), key(Alternate));
        let zoom = if bindings.wheel == Wheel::Zoom {
            "Right click   /   wheel"
        } else {
            "Right click  /  Alt + wheel"
        };
        let scope = if bindings.hold_scope {
            "Hold scope or zoom"
        } else {
            "Toggle scope or zoom"
        };
        self.panel(158, 82, 484, 432, INK);
        self.text(182, 108, "Arena controls", GOLD);
        self.fill(182, 126, 436, 1, LINE);
        for (i, (keys, action)) in [
            (movement.as_str(), "Move"),
            ("Mouse   /   left click", "Aim and fire"),
            (zoom, scope),
            ("Sniper scope", "Aim at the screen edge to pan"),
            (&actions, "Quiet walk   /   Dash   /   Jump"),
            (&marks, "Team marker   /   Danger"),
            (&plant, "Plant or defuse while still"),
            (&drop, "Drop the bomb for a teammate"),
            if armory {
                (&cycle, "Armory while buying   /   Cycle")
            } else {
                (&cycle, "Weapon panel   /   Cycle weapons")
            },
            ("1   2   3   4", "Pistol, shotgun, machine gun, rocket"),
            ("5   6   7", "Mine, detonator, sniper rifle"),
            ("8   9   0", "Flash, smoke, HE grenade"),
            ("B   Y / N", "Call a vote, approve or reject"),
            (
                "Tab    PgUp / PgDn",
                "Scores, pages    /    Enter finds you",
            ),
            ("F3   F9", "Connection, observer offline"),
            ("Esc   /   F2", "Game menu   /   Change controls"),
            ("H   or tap", "Close this guide"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 146 + i as i32 * 22;
            self.text(182, y, keys, AQUA);
            self.text(353, y, action, WHITE);
        }
    }

    fn touch_help(&mut self, mode: Mode, armory: bool) {
        let inset = if mode == Mode::Competitive {
            0
        } else if mode.team_play() {
            20
        } else {
            52
        };
        self.panel(136, 82 + inset, 528, 432 - inset * 2, INK);
        self.text(160, 108 + inset, "Touch controls", GOLD);
        self.fill(160, 126 + inset, 480, 1, LINE);
        let mut y = 148 + inset;
        let mut row = |key: &str, action: &str| {
            self.text(160, y, key, AQUA);
            self.text(345, y, action, WHITE);
            y += 22;
        };
        row("Left stick", "Walk inside the ring, run outside");
        row("Right stick", "Aim inside the ring, fire outside");
        row("Grenades", "Drag for range, release to throw");
        row("Cancel a throw", "Slide back to the center of the stick");
        row("Up arrow", "Jump, or run first for more height");
        row("Double arrow", "Dash when ready");
        row("Crosshair   /   + and -", "Toggle scope or zoom");
        row("Opposing arrows", "Cycle weapons");
        if armory {
            row("Weapon numbers", "Tap to equip or buy before the round");
        } else {
            row("Weapon numbers", "Tap to open the weapon panel");
        }
        if mode.team_play() {
            row("Pin above left stick", "Tap to mark your position");
            row("Drag the pin", "Release to mark a spot");
            row("Drag onto an enemy", "Warn your team of danger");
        }
        if mode == Mode::Competitive {
            row("Hand", "Hold while still to plant or defuse");
            row("Drop bomb", "Pass the bomb to a teammate");
        }
        row("Vote", "Choose a map or kick a player");
        row("Scores", "Tap a page or your rank");
        row("Tap anywhere", "Close this guide");
    }
}
