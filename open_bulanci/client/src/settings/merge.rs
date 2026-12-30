use super::ScoreRow;
use anyhow::{ensure, Result};
use serde_json::Value;

#[derive(Clone, Copy)]
pub(super) struct Edit<'a> {
    pub previous: Option<&'a Value>,
    pub current: &'a Value,
}

impl Edit<'_> {
    pub fn merge(self, bytes: Option<&[u8]>) -> Result<(Vec<u8>, u32)> {
        let merged = if let Some(bytes) = bytes {
            let mut stored: Value = serde_json::from_slice(bytes)?;
            ensure!(stored.is_object(), "invalid GameSettings document");
            patch(
                &mut stored,
                self.previous.unwrap_or(&Value::Null),
                self.current,
            )?;
            stored
        } else {
            self.current.clone()
        };
        let fullscreen = merged["fullscreen"]
            .as_bool()
            .or_else(|| self.current["fullscreen"].as_bool())
            .unwrap_or_default();
        Ok((serde_json::to_vec(&merged)?, u32::from(!fullscreen)))
    }
}

fn patch(stored: &mut Value, before: &Value, after: &Value) -> Result<()> {
    if after == before || stored == after {
        return Ok(());
    }
    if let Some(fields) = after.as_object().filter(|_| stored.is_object()) {
        for (key, value) in fields {
            if stored.get(key).is_none() {
                stored[key] = value.clone();
            } else if key == "records" && stored[key].is_object() {
                merge_scores(&mut stored[key], &before[key], value)?;
            } else {
                patch(&mut stored[key], &before[key], value)?;
            }
        }
    } else if let (Value::Array(current), Value::Array(old), Value::Array(new)) =
        (&mut *stored, before, after)
    {
        if current.len() == old.len() && old.len() == new.len() {
            for ((live, from), to) in current.iter_mut().zip(old).zip(new) {
                patch(live, from, to)?;
            }
        } else {
            *current = new.clone();
        }
    } else {
        *stored = after.clone();
    }
    Ok(())
}

fn merge_scores(stored: &mut Value, before: &Value, after: &Value) -> Result<()> {
    let boards = stored.as_object_mut().unwrap();
    if let Some(old) = before.as_object() {
        for (key, rows) in old {
            if after.get(key).is_none() && boards.get(key) == Some(rows) {
                boards.remove(key);
            }
        }
    }
    for (key, rows) in after.as_object().unwrap() {
        if before[key] == *rows || boards.get(key) == Some(rows) {
            continue;
        }
        let Some(current) = boards.get_mut(key) else {
            boards.insert(key.clone(), rows.clone());
            continue;
        };
        if *current == before[key] {
            *current = rows.clone();
            continue;
        }
        let mut board: Vec<ScoreRow> = serde_json::from_value(current.clone())?;
        let mut existing = before[key]
            .as_array()
            .or_else(|| current.as_array())
            .cloned()
            .unwrap_or_default();
        for row in rows.as_array().unwrap() {
            if let Some(index) = existing.iter().position(|v| v == row) {
                existing.swap_remove(index);
            } else {
                board.push(serde_json::from_value(row.clone())?);
            }
        }
        ScoreRow::rank(&mut board, ScoreRow::difference);
        board.truncate(6);
        *current = serde_json::to_value(board)?;
    }
    Ok(())
}
