use super::*;
use bulanci_core::arena::{interactions::Opponent, Weapon};

const PATH: &str = "/interactions/opponents";
pub(super) const HEADER: &str = "Training opponents";

pub(super) enum Edit {
    Add,
    Remove,
    Select,
    Weapon,
    Color,
}

impl Editor {
    pub(in crate::competition::editor) fn open_roster(&mut self) {
        self.doc.selected.clear();
        self.reset();
        self.scroll = self
            .rows()
            .iter()
            .position(|row| row.label == HEADER)
            .unwrap_or_default();
    }

    pub(super) fn roster_rows(&self, rows: &mut Vec<Row>) {
        let rivals = &self.doc.full.interactions.opponents;
        let n = rivals.len();
        rows.push(Row::title(HEADER));
        if n > 0 {
            let at = self.logic.opponent % n;
            let rival = &rivals[at];
            let slot = format!("{} / {n}", at + 1);
            let tint = rival
                .color
                .map_or("Auto".to_string(), |i| format!("Tint {}", i + 1));
            rows.push(Row::new("Opponent", slot, Field::Rival(Edit::Select)));
            let mut color = Row::new("Color", tint, Field::Rival(Edit::Color));
            color.swatch = rival.color.map(crate::arena::player_color);
            rows.push(color);
            rows.push(Row::new(
                "Weapon",
                rival.weapon.map_or("Auto", Weapon::name),
                Field::Rival(Edit::Weapon),
            ));
            rows.push(Row::numeric(
                "Hits",
                f32::from(rival.hits),
                format!("{PATH}/{at}/hits"),
                1.,
            ));
            rows.push(Row::numeric(
                "Speed %",
                f32::from(rival.speed_percent),
                format!("{PATH}/{at}/speed_percent"),
                5.,
            ));
            rows.push(Row::new("Remove", "Drop rival", Field::Rival(Edit::Remove)));
        }
        if n < Opponent::LIMIT {
            rows.push(Row::new("Rival", "Add rival", Field::Rival(Edit::Add)));
        }
    }

    pub(super) fn edit_rival(&mut self, edit: Edit, by: i32) -> Result<()> {
        let mut rivals = self.doc.full.interactions.opponents.clone();
        let mut slot = self.logic.opponent % rivals.len().max(1);
        match edit {
            Edit::Select => {
                self.logic.opponent = (slot as i32 + by).rem_euclid(rivals.len() as i32) as usize;
                return Ok(());
            }
            Edit::Add => {
                slot = rivals.len();
                rivals.push(Opponent {
                    color: None,
                    hits: 1,
                    speed_percent: 100,
                    weapon: None,
                });
            }
            Edit::Remove => {
                rivals.remove(slot);
                slot = slot.min(rivals.len().saturating_sub(1));
            }
            Edit::Weapon => {
                let weapons = std::iter::once(None)
                    .chain(Opponent::WEAPONS.into_iter().map(Some))
                    .collect::<Vec<_>>();
                rivals[slot].weapon = step(&weapons, &rivals[slot].weapon, by)?;
            }
            Edit::Color => {
                let options = std::iter::once(None)
                    .chain((0..Opponent::COLORS).map(Some))
                    .collect::<Vec<_>>();
                rivals[slot].color = step(&options, &rivals[slot].color, by)?;
            }
        }
        self.doc.edit("Training opponent", |src, _| {
            src["interactions"]["opponents"] = serde_json::to_value(&rivals)?;
            Ok(())
        })?;
        self.logic.opponent = slot;
        self.scroll = self
            .rows()
            .iter()
            .position(|r| r.label == HEADER)
            .unwrap_or_default();
        Ok(())
    }
}
