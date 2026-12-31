use super::super::probe::Action;
use super::*;
use bulanci_core::arena::Weapon;

fn hit_row(i: usize) -> [i32; 4] {
    [596, 310 + i as i32 * 41, 193, 39]
}

impl Editor {
    pub(super) fn probe_buttons(&self, b: &mut Vec<Button>) {
        let probe = &self.probe;
        let button =
            |rect, label: &str, action, tip| Button::new(rect, label, Cmd::Probe(action), tip);
        b.push(button(
            [596, 123, 24, 26],
            "<",
            Action::Weapon(-1),
            "Previous firearm",
        ));
        b.push(button(
            [622, 123, 141, 26],
            probe.weapon.name(),
            Action::Weapon(1),
            "Trace one bullet or a single shotgun pellet",
        ));
        b.push(button(
            [765, 123, 24, 26],
            ">",
            Action::Weapon(1),
            "Next firearm",
        ));
        for i in 0..2 {
            let y = 154 + i as i32 * 28;
            b.push(button(
                [671, y, 21, 25],
                "-",
                Action::Height(i, -1),
                "Lower this end by four units",
            ));
            b.push(button(
                [694, y, 72, 25],
                &format!("+{}", probe.offsets[i]),
                Action::Height(i, 0),
                "Reset to normal aim height above the surface",
            ));
            b.push(button(
                [768, y, 21, 25],
                "+",
                Action::Height(i, 1),
                "Raise this end by four units",
            ));
        }
        let placed = probe.ends.is_some();
        b.push(
            button(
                [596, 212, 68, 24],
                "Reverse",
                Action::Reverse,
                "Swap origin and target",
            )
            .on(placed),
        );
        b.push(
            button(
                [667, 212, 60, 24],
                "Frame",
                Action::Frame,
                "Fit the whole shot in view    F",
            )
            .on(placed),
        );
        b.push(button([730, 212, 59, 24], "Clear", Action::Clear, "Reset the test").on(placed));
        if let Some(shot) = &probe.shot {
            for i in 0..shot.impacts.len() {
                b.push(
                    button(
                        hit_row(i),
                        "",
                        Action::Inspect(i),
                        "Inspect this obstacle    T returns to the shot",
                    )
                    .on(probe.hit(i).is_some()),
                );
            }
        }
        let breakable = probe
            .shot
            .as_ref()
            .is_some_and(|s| s.impacts.iter().any(|e| e.part.is_some()));
        let tip = if self.doc.sliced {
            "Show all floors to preview breakage   L"
        } else {
            "Run the damage and support simulation   J rewinds"
        };
        b.push(
            button(
                [596, 523, 193, 27],
                if self.logic.preview {
                    "Restore cover"
                } else {
                    "Preview impact"
                },
                Action::Fire,
                tip,
            )
            .active(self.logic.preview)
            .on(breakable && !self.doc.sliced),
        );
    }

    pub(super) fn draw_probe(&self, c: &mut Canvas, f: &Font) {
        let probe = &self.probe;
        f.text(c, 596, 158, "Fire  A", BLUE);
        f.text(c, 596, 186, "Aim  B", GOLD);
        let Some(shot) = &probe.shot else {
            f.center(c, 692, 264, "Drag across the map", ACCENT);
            for (i, text) in [
                "Start at your firing point",
                "and finish at the target.",
                "Drag either end to move it.",
                "Ctrl uses the active floor.",
                "Heights are relative to",
                "the surface under each end.",
            ]
            .iter()
            .enumerate()
            {
                f.text(c, 596, 297 + i as i32 * 23, text, MUTED);
            }
            return;
        };
        fill(c, [596, 244, 193, 58], INK);
        let (label, color) = if shot.remaining == 0 {
            ("Blocked", RED)
        } else if shot.impacts.is_empty() {
            ("Clear", ACCENT)
        } else {
            ("Through", GOLD)
        };
        f.text(c, 602, 249, label, color);
        let energy = format!("{} / {}", shot.remaining, shot.energy);
        f.text(c, 782 - f.width(&energy), 249, &energy, PAPER);
        let fraction = 181 * i32::from(shot.remaining) / i32::from(shot.energy.max(1));
        fill(c, [602, 271, 181, 4], RIM);
        fill(c, [602, 271, fraction, 4], color);
        let unit = if probe.weapon == Weapon::Shotgun {
            "Pellet damage"
        } else {
            "Bullet damage"
        };
        f.text(c, 602, 280, unit, MUTED);
        if shot.impacts.is_empty() {
            f.center(c, 692, 340, "No cover in this line", MUTED);
        }
        for (i, impact) in shot.impacts.iter().enumerate() {
            let rect = hit_row(i);
            let [x, y, _, _] = rect;
            let over = contains(rect, self.cursor) && probe.hit(i).is_some();
            fill(c, rect, if over { OVER } else { PLATE });
            let color = if impact.exit.is_some() { GOLD } else { RED };
            fill(c, [x, y, 3, 39], color);
            let map = &self.doc.full;
            let tag = impact.part.map_or(&map.surface(impact.material).tag, |id| {
                &map.parts[usize::from(id)].tag
            });
            let label = format!("{}    {:?}    {tag}", i + 1, impact.material);
            f.text(c, x + 8, y + 2, &trim(f, &label, 181), PAPER);
            let status = if impact.broken {
                "Broke"
            } else if impact.exit.is_some() {
                "Through"
            } else {
                "Stopped"
            };
            f.text(c, x + 8, y + 20, status, color);
            let power = format!("{}  >  {}", impact.energy, impact.remaining);
            f.text(c, x + 186 - f.width(&power), y + 20, &power, MUTED);
        }
        f.center(
            c,
            692,
            553,
            if self.doc.sliced {
                "Testing all floors"
            } else {
                "Click a hit to inspect"
            },
            MUTED,
        );
    }
}
