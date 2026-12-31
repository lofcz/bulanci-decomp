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

impl Playtest {
    pub fn map(&self) -> &Map {
        &self.0
    }
}

impl PartialEq for Playtest {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for Playtest {}

pub fn playtest(source: &Value) -> Result<Playtest> {
    let bytes = serde_json::to_vec(source)?;
    let table = bake::compile(source)?;
    let map = Map::load(&bytes, &table, super::read)?;
    catalog::validate_scene(&active().assets, &map, |name| {
        super::super::scenery::mesh(name).is_some()
    })?;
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
    let mut library = open(path)?;
    library.path = Some(path.to_owned());
    activate(library)
}

pub fn mount_bytes(bytes: Vec<u8>) -> Result<()> {
    activate(Library::open(bytes.into(), true)?)
}

fn activate(library: Library) -> Result<()> {
    if let Err(library) = ACTIVE.set(library) {
        ensure!(
            active().id == library.id,
            "mount the arena pack before opening a map"
        );
    }
    Ok(())
}

#[derive(Debug)]
pub struct PackInfo {
    pub id: [u8; 32],
    pub maps: Vec<(u8, String, String)>,
}

pub fn describe(path: &Path) -> Result<PackInfo> {
    let library = open(path)?;
    Ok(PackInfo {
        id: library.id,
        maps: library
            .maps
            .into_iter()
            .map(|m| (m.id, m.slug, m.name))
            .collect(),
    })
}

pub fn inspect(path: &Path) -> Result<Vec<(u8, String, String)>> {
    Ok(describe(path)?.maps)
}

fn write(path: &Path, entries: Entries) -> Result<()> {
    let maps = catalog::catalog(&entries)?;
    super::rotation(&entries, &maps)?;
    let tuning = super::super::combat::Tuning::load(&entries)?;
    super::art::validate(&entries)?;
    super::atlas::Atlas::load(&entries)?;
    catalog::validate_assets(&entries, &maps, &tuning)?;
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

fn install(assets: &mut Entries, entry: &catalog::Entry, source: bytes::Bytes) -> Result<()> {
    let path = entry.source();
    if let Some(previous) = assets.get(&path) {
        let map = catalog::Entry::from_source(&path, previous)?;
        ensure!(
            map.id == entry.id,
            "slug {} is in use by map {}",
            entry.slug,
            map.id
        );
    }
    let table = if active().assets.get(&path) == Some(&source) {
        active().assets[&entry.routes()].clone()
    } else {
        bake::compile(&serde_json::from_slice(&source)?)
            .with_context(|| format!("compile {}", entry.slug))?
            .into()
    };
    assets.insert(path, source);
    assets.insert(entry.routes(), table);
    Ok(())
}

fn add_maps(assets: &mut Entries, files: Entries, standalone: bool) -> Result<()> {
    let mut ids = std::collections::BTreeSet::new();
    let mut renamed = std::collections::BTreeMap::new();
    let mut maps = Vec::new();
    let inherit = !standalone && !files.contains_key("rotation.json");
    for (name, data) in files {
        if catalog::is_map(&name) {
            let entry = catalog::Entry::from_source(&name, &data)?;
            ensure!(ids.insert(entry.id), "duplicate map id {}", entry.id);
            if let Some(old) = active()
                .maps
                .get(entry.id as usize)
                .filter(|m| !standalone && m.slug != entry.slug)
            {
                assets.remove(&old.source());
                assets.remove(&old.routes());
                renamed.insert(&old.slug, entry.slug.clone());
            }
            maps.push((entry, data));
        } else {
            ensure!(
                !name.starts_with("navigation/"),
                "navigation is generated during packing"
            );
            assets.insert(name, data);
        }
    }
    if inherit && !renamed.is_empty() {
        if let Some(data) = assets.get_mut("rotation.json") {
            let mut defaults: std::collections::BTreeMap<String, String> =
                serde_json::from_slice(data)?;
            for name in defaults.values_mut() {
                if let Some(slug) = renamed.get(name) {
                    name.clone_from(slug);
                }
            }
            *data = serde_json::to_vec(&defaults)?.into();
        }
    }
    for (entry, data) in maps {
        install(assets, &entry, data)?;
    }
    Ok(())
}

pub(super) fn replace(assets: &mut Entries, source: &Value) -> Result<()> {
    let slug = source["slug"].as_str().context("missing map slug")?;
    let path = format!("maps/{slug}.json");
    if let Some(previous) = assets.get(&path) {
        if &serde_json::from_slice::<Value>(previous)? == source {
            return Ok(());
        }
    }
    add_maps(
        assets,
        Entries::from([(path, serde_json::to_vec(source)?.into())]),
        false,
    )
}

pub fn compile(path: &Path, source: &Value) -> Result<()> {
    let mut entries = active().assets.clone();
    replace(&mut entries, &Map::source_for_export(source.clone())?)?;
    write(path, entries)
}

pub fn compile_maps(path: &Path, sources: impl IntoIterator<Item = Result<Value>>) -> Result<()> {
    let mut files = Entries::new();
    let mut bytes = 0;
    for source in sources {
        let source = Map::source_for_export(source?)?;
        let slug = source["slug"].as_str().context("missing map slug")?;
        let name = format!("maps/{slug}.json");
        ensure!(catalog::is_map(&name), "invalid map slug {slug}");
        let data = serde_json::to_vec(&source)?;
        bytes += data.len();
        ensure!(bytes <= MAX_BYTES, "map sources exceed pack size");
        ensure!(
            files.insert(name, data.into()).is_none(),
            "duplicate map slug {slug}"
        );
        ensure!(files.len() <= usize::from(u8::MAX), "too many maps");
    }
    ensure!(!files.is_empty(), "choose at least one map");
    let mut entries = active().assets.clone();
    add_maps(&mut entries, files, false)?;
    write(path, entries)
}

#[test]
fn compiling_a_collection_preserves_the_base_and_rejects_duplicate_sources() -> Result<()> {
    use serde_json::json;
    let dir = std::env::temp_dir().join(format!("studio-maps-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let path = dir.join("workshop.pack");
    let mut updated = Map::source(0);
    updated["name"] = json!("Blue Mill");
    let mut extra = Map::source(1);
    extra["slug"] = json!("west-yard");
    extra["id"] = json!(Map::count());
    compile_maps(&path, [Ok(updated.clone()), Ok(extra.clone())])?;
    let library = open(&path)?;
    assert_eq!(library.maps[0].name, updated["name"].as_str().unwrap());
    assert_eq!(library.maps[1].slug, Map::get(1).slug);
    assert_eq!(library.maps.len(), usize::from(Map::count()) + 1);
    let map = library.maps.last().unwrap().level(&library.assets)?;
    assert_eq!(map.slug, "west-yard");
    assert_eq!(map.surfaces, Map::get(1).surfaces);
    assert_eq!(
        map.route(map.flags[0], map.flags[1]),
        Map::get(1).route(map.flags[0], map.flags[1])
    );
    assert!(compile_maps(&path, []).is_err());
    assert!(compile_maps(&path, [Ok(extra.clone()), Ok(extra.clone())]).is_err());
    extra["id"] = json!(0);
    assert!(compile_maps(&path, [Ok(updated), Ok(extra)]).is_err());
    assert_eq!(open(&path)?.id, library.id);
    fs::remove_dir_all(&dir)?;
    Ok(())
}

fn assemble(input: &Path, standalone: bool) -> Result<Entries> {
    let mut entries = active().assets.clone();
    if standalone {
        entries.retain(|name, _| {
            !matches!(
                name.split('/').next(),
                Some("navigation" | "maps" | "scene" | "rotation.json")
            )
        });
    }
    let mut files = Entries::new();
    if input.is_file() {
        let data = fs::read(input)?;
        let source: Value = serde_json::from_slice(&data)?;
        let slug = source["slug"].as_str().context("missing map slug")?;
        files.insert(format!("maps/{slug}.json"), data.into());
    } else {
        format::collect(input, "", &mut files)?;
    }
    add_maps(&mut entries, files, standalone)?;
    Ok(entries)
}

pub fn build(input: &Path, output: &Path) -> Result<()> {
    write(output, assemble(input, false)?)
}

pub fn standalone(input: &Path, output: &Path) -> Result<()> {
    write(output, assemble(input, true)?)
}

pub fn export(input: Option<&Path>, output: &Path) -> Result<()> {
    let source = input.map(open).transpose()?;
    let entries = &source.as_ref().unwrap_or_else(|| active()).assets;
    fs::create_dir(output)
        .with_context(|| format!("create a new folder at {}", output.display()))?;
    for (name, data) in entries {
        if name.starts_with("navigation/") {
            continue;
        }
        let path = output.join(name);
        fs::create_dir_all(path.parent().context("missing output folder")?)?;
        let mut file = fs::File::create_new(&path).with_context(|| format!("export {name}"))?;
        file.write_all(data)?;
    }
    Ok(())
}
