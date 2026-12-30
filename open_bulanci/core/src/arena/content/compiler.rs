use super::super::map::Map;
use super::{active, bake, catalog, format, Entries, Library, ACTIVE, MAX_BYTES};
use anyhow::{ensure, Context, Result};
use serde_json::Value;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Playtest(pub(in crate::arena) Arc<Map>);

impl PartialEq for Playtest {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for Playtest {}

pub fn playtest(source: &Value) -> Result<Playtest> {
    let bytes = serde_json::to_vec(source)?;
    let table = bake::compile(source)?;
    let map = Map::load(&bytes, &table)?;
    for item in &map.scenery {
        ensure!(
            super::super::scenery::mesh(&item.mesh).is_some(),
            "missing mesh {}",
            item.mesh
        );
    }
    Ok(Playtest(Arc::new(map)))
}

fn open(path: &Path) -> Result<Library> {
    ensure!(
        fs::metadata(path)?.len() <= MAX_BYTES as u64,
        "pack too large"
    );
    Library::open(fs::read(path)?.into(), true).with_context(|| format!("open {}", path.display()))
}

pub fn mount(path: &Path) -> Result<()> {
    let library = open(path)?;
    if let Err(library) = ACTIVE.set(library) {
        ensure!(
            active().id == library.id,
            "mount the arena pack before opening a map"
        );
    }
    Ok(())
}

pub fn inspect(path: &Path) -> Result<Vec<(u8, String, String)>> {
    Ok(open(path)?
        .maps
        .into_iter()
        .map(|m| (m.id, m.slug, m.name))
        .collect())
}

fn write(path: &Path, entries: Entries) -> Result<()> {
    let maps = catalog::catalog(&entries)?;
    catalog::validate_assets(&entries, &maps)?;
    ensure!(
        path.extension().is_some_and(|ext| ext == "pack"),
        "output must be a .pack file"
    );
    let bytes = format::encode(&entries)?;
    let temp = path.with_extension(format!("pack.{}.tmp", std::process::id()));
    let mut f =
        fs::File::create_new(&temp).with_context(|| format!("create {}", temp.display()))?;
    let result = (|| -> Result<()> {
        f.write_all(&bytes)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&temp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

pub(super) fn replace(assets: &mut Entries, source: &Value) -> Result<()> {
    let slug = source["slug"].as_str().context("missing map slug")?;
    let path = format!("maps/{slug}.json");
    let bytes = serde_json::to_vec(source)?;
    let entry = catalog::Entry::from_source(&path, &bytes)?;
    let old = active().maps.get(entry.id as usize);
    if let Some(old) = old {
        if old.slug != slug {
            assets.remove(&old.source());
            assets.remove(&old.routes());
        }
    }
    if let Some(previous) = assets.get(&path) {
        let map = catalog::Entry::from_source(&path, previous)?;
        ensure!(
            map.id == entry.id,
            "slug {slug} is in use by map {}",
            map.id
        );
        if &serde_json::from_slice::<Value>(previous)? == source {
            return Ok(());
        }
    }
    let table = bake::compile(source).with_context(|| format!("compile {slug}"))?;
    assets.insert(entry.source(), bytes.into());
    assets.insert(entry.routes(), table.into());
    Ok(())
}

pub fn compile(path: &Path, source: &Value) -> Result<()> {
    let mut entries = active().assets.clone();
    replace(&mut entries, source)?;
    write(path, entries)
}

pub fn build(input: &Path, output: &Path) -> Result<()> {
    if input.is_file() {
        let source: Value = serde_json::from_slice(&fs::read(input)?)?;
        return compile(output, &source);
    }
    let mut entries = active().assets.clone();
    let mut files = Entries::new();
    format::collect(input, "", &mut files)?;
    let mut ids = std::collections::BTreeSet::new();
    for (name, data) in files {
        if catalog::is_map(&name) {
            let entry = catalog::Entry::from_source(&name, &data)?;
            ensure!(ids.insert(entry.id), "duplicate map id {}", entry.id);
            replace(&mut entries, &serde_json::from_slice(&data)?)?;
        } else {
            ensure!(
                !name.starts_with("navigation/"),
                "navigation is generated during packing"
            );
            entries.insert(name, data);
        }
    }
    write(output, entries)
}
