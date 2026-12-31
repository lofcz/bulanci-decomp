use crate::arena::content;
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(Deserialize)]
struct Bank {
    name: String,
    samples: BTreeMap<u16, String>,
}

fn library() -> &'static BTreeMap<u32, Bank> {
    static SOUND_BANKS: OnceLock<BTreeMap<u32, Bank>> = OnceLock::new();
    SOUND_BANKS.get_or_init(|| {
        content::read("cues.json")
            .and_then(|bytes| serde_json::from_slice(bytes).ok())
            .unwrap_or_default()
    })
}

pub fn banks() -> impl Iterator<Item = (u32, &'static str)> {
    library().iter().map(|(&id, bank)| (id, bank.name.as_str()))
}

pub fn samples(bank: u32) -> impl Iterator<Item = (u16, &'static str)> {
    library()
        .get(&bank)
        .into_iter()
        .flat_map(|bank| &bank.samples)
        .map(|(&index, label)| (index, label.as_str()))
}
