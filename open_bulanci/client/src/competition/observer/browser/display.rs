use super::super::super::hud::widgets::{
    hazard, objective_text, stamp, team, Deck, AQUA, GOLD, INK, LINE, PALE, WHITE,
};
use super::*;
use crate::gfx::Color;
use bulanci_core::arena::HZ;

impl Observer {
    pub(in super::super) fn draw_events(&self, d: &mut Deck) {
        let b = &self.browser;
        d.panel(52, 96, 696, 436, INK);
        d.fill(54, 96, 692, 2, AQUA);
        d.text(68, 118, "Match events", GOLD);
        let scope = if let Some(recording) = self.recording {
            let at = b.indexed;
            if at >= recording.total {
                format!("Full recording    {}", stamp(recording.total / HZ))
            } else {
                format!(
                    "Indexing    {} / {}",
                    stamp(at / HZ),
                    stamp(recording.total / HZ)
                )
            }
        } else {
            let now = self.frame().map_or(0, |f| f.tick);
            let start = self.timeline.bounds().0 as u32;
            format!(
                "Recent events    {}  -  {}",
                stamp(start / HZ),
                stamp(now / HZ)
            )
        };
        d.text(731 - d.font.width(&scope), 118, &scope, PALE);
        for (x, w, t, label) in TABS {
            let active = !b.choosing && b.filter == t;
            d.panel(x, 139, w, 39, if active { AQUA } else { LINE });
            d.center(x + w / 2, 158, label, if active { INK } else { WHITE });
        }
        let label = b.player.as_ref().map_or("All players", |p| &p.name);
        d.panel(458, 139, 276, 39, if b.choosing { GOLD } else { LINE });
        d.text(472, 158, "P", if b.choosing { INK } else { AQUA });
        d.text(
            498,
            158,
            &d.fit(label, 204),
            if b.choosing { INK } else { WHITE },
        );
        d.center(
            713,
            158,
            if b.choosing { "x" } else { ">" },
            if b.choosing { INK } else { WHITE },
        );
        let count = b.count();
        d.text(82, 192, if b.choosing { "Player" } else { "Time" }, PALE);
        if !b.choosing {
            d.center(198, 192, "Round", PALE);
            d.text(260, 192, "Event", PALE);
        }
        let range = if count == 0 {
            "0".into()
        } else {
            format!(
                "{} - {}   of   {count}",
                b.first + 1,
                (b.first + ROWS).min(count)
            )
        };
        d.text(RIGHT - d.font.width(&range) - 7, 192, &range, PALE);
        if count == 0 {
            d.center(400, 340, "No matching events yet", PALE);
        }
        for (row, i) in (b.first..count).take(ROWS).enumerate() {
            let y = TOP + row as i32 * ROW;
            let center = y + ROW / 2;
            let selected = i == b.selected;
            if selected {
                d.fill(LEFT, y, RIGHT - LEFT, ROW - 2, LINE);
                d.fill(LEFT, y, 3, ROW - 2, AQUA);
                d.center(RIGHT - 16, center, ">", AQUA);
            } else if row % 2 == 0 {
                d.fill(
                    LEFT,
                    y,
                    RIGHT - LEFT,
                    ROW - 2,
                    Color::new(214, 228, 240, 12),
                );
            }
            if b.choosing {
                if i == 0 {
                    d.text(82, center, "All players", WHITE);
                    continue;
                }
                let actor = &b.players[i - 1];
                d.text(82, center, &d.fit(&actor.name, 250), team(actor.team));
                d.text(348, center, &format!("Seat {}", actor.id + 1), PALE);
                continue;
            }
            let entry = &b.events[&b.keys[i]];
            d.text(82, center, &stamp(entry.cue.tick as u32 / HZ), WHITE);
            if entry.mode == Mode::Competitive {
                d.center(198, center, &entry.round.to_string(), GOLD);
            } else {
                d.center(198, center, "-", PALE);
            }
            let mut x = 260;
            if let Some(player) = &entry.actor {
                let name = d.fit(&player.name, 129);
                d.text(x, center, &name, team(player.team));
                x += d.font.width(&name) + 15;
            }
            match entry.cue.event {
                Event::Kill { killer, weapon, .. } => {
                    if let (Some(cause), Some(victim)) = (hazard(entry.mode, killer), &entry.victim)
                    {
                        let name = d.fit(&victim.name, RIGHT - x - 49 - d.font.width(cause));
                        d.text(x, center, &name, team(victim.team));
                        d.text(x + d.font.width(&name) + 8, center, cause, PALE);
                        continue;
                    }
                    let label = weapon.name();
                    d.text(x, center, label, PALE);
                    x += d.font.width(label) + 15;
                    if let Some(victim) = &entry.victim {
                        d.text(
                            x,
                            center,
                            &d.fit(&victim.name, RIGHT - x - 34),
                            team(victim.team),
                        );
                    }
                }
                Event::Objective(event) => d.text(
                    x,
                    center,
                    &d.fit(&objective_text(entry.mode, event), RIGHT - x - 34),
                    if entry.category == Filter::Rounds {
                        GOLD
                    } else {
                        WHITE
                    },
                ),
                _ => {}
            }
        }
        if count > ROWS {
            let (top, height) = b.thumb();
            d.fill(RAIL - 3, TOP, 6, END - TOP, LINE);
            d.fill(RAIL - 5, top, 10, height, AQUA);
        }
        let paging = if count > ROWS { WHITE } else { PALE };
        d.panel(LEFT, 484, 112, 42, LINE);
        d.center(LEFT + 56, 505, "<   Prev", paging);
        d.panel(622, 484, 112, 42, LINE);
        d.center(678, 505, "Next   >", paging);
        d.panel(182, 484, 436, 42, if count > 0 { AQUA } else { LINE });
        let action = if b.choosing {
            "Enter    Select player"
        } else {
            "Enter    Replay event"
        };
        d.center(400, 505, action, if count > 0 { INK } else { PALE });
    }
}
