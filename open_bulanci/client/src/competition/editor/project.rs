pub(super) mod collection;
use super::document::Document;
use anyhow::{bail, ensure, Context, Result};
use bulanci_core::arena::{content, map::Map, Settings};
use serde_json::{json, Value};
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};

const MAX_SOURCE: u64 = 16 * 1024 * 1024;

#[derive(Clone, Debug)]
pub(super) enum Location {
    File(PathBuf),
    Template(u8),
}

pub(super) struct Project {
    pub path: PathBuf,
    original: Option<Vec<u8>>,
}

fn read(path: &Path) -> Result<Vec<u8>> {
    ensure!(
        path.metadata()?.len() <= MAX_SOURCE,
        "Map source exceeds 16 MiB"
    );
    Ok(fs::read(path)?)
}

fn replace(path: &Path, data: &[u8]) -> Result<()> {
    let dir = path.parent().context("Missing map folder")?;
    fs::create_dir_all(dir)?;
    let temp = dir.join(format!(
        ".map-{}-{}.tmp",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temp)?;
    let result = (|| -> Result<()> {
        f.write_all(data)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&temp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 80
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

pub(super) fn slug(source: &Value) -> &str {
    source["slug"]
        .as_str()
        .filter(|s| valid_name(s))
        .unwrap_or("arena")
}

fn mounted(slug: &str) -> Option<&'static content::MapInfo> {
    (0..Map::count())
        .map(content::info)
        .find(|m| m.slug.eq_ignore_ascii_case(slug))
}

fn mounted_slot(slug: &str) -> Result<Option<u8>> {
    let Some(map) = mounted(slug) else {
        return Ok(None);
    };
    ensure!(
        map.slug == slug,
        "{slug} conflicts with {}. Save a copy first.",
        map.slug
    );
    Ok(Some(map.id))
}

fn copy_source(doc: &Document, stem: &str) -> Result<Value> {
    ensure!(
        valid_name(stem),
        "Use up to 80 letters, digits, hyphens or underscores"
    );
    ensure!(
        mounted(stem).is_none(),
        "This filename already belongs to a map in the pack"
    );
    let count = Map::count();
    ensure!(count < u8::MAX, "This pack has no free map slots");
    let mut source = doc.source.clone();
    source["id"] = json!(count);
    source["slug"] = json!(stem);
    if let Some(original) = mounted(&doc.full.slug) {
        if doc.full.name == original.name {
            source["name"] = json!(stem.replace(['-', '_'], " "));
        }
        if doc.full.short_name == original.short_name {
            source["short_name"] = json!("");
        }
    }
    Ok(source)
}

impl Project {
    fn from_file(path: PathBuf) -> Result<(Project, Document)> {
        let data = read(&path).with_context(|| format!("Cannot open {}", path.display()))?;
        let source: Value = serde_json::from_slice(&data)?;
        let doc = Document::open(source)?;
        Ok((
            Project {
                path,
                original: Some(data),
            },
            doc,
        ))
    }

    pub fn open(path: &Path, map: u8) -> Result<(Project, Document)> {
        ensure!(map < Map::count(), "Invalid map slot");
        let path = if path.as_os_str().is_empty() {
            Path::new("Maps")
        } else {
            path
        };
        let path = if path.extension().is_none() || path.is_dir() {
            path.join(format!("{}.json", slug(&Map::source(map))))
        } else {
            path.to_owned()
        };
        ensure!(
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json")),
            "Open a .json source or choose a maps directory"
        );
        if path.try_exists()? {
            return Self::from_file(path);
        }
        let doc = Document::open(Map::source(map))?;
        Ok((
            Project {
                path,
                original: None,
            },
            doc,
        ))
    }

    pub fn folder(&self) -> &Path {
        self.path
            .parent()
            .filter(|v| !v.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
    }

    pub fn entries(&self) -> Vec<(Location, String)> {
        let mut files = vec![];
        if let Ok(entries) = fs::read_dir(self.folder()) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
                    && path.is_file()
                {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    files.push((Location::File(path), name));
                }
            }
        }
        files.sort_by(|a, b| a.1.cmp(&b.1));
        for n in 0..Map::count() {
            files.push((Location::Template(n), content::info(n).name.clone()));
        }
        files
    }

    pub fn next_name(&self, base: &str) -> String {
        for i in 0.. {
            let stem = if i == 0 {
                base.to_owned()
            } else {
                format!("{}-{i}", &base[..base.len().min(68)])
            };
            let path = self.folder().join(format!("{stem}.json"));
            if mounted(&stem).is_none()
                && path != self.path
                && !path.exists()
                && !path.with_extension("pack").exists()
            {
                return stem;
            }
        }
        unreachable!()
    }

    pub fn load(&self, location: &Location) -> Result<(Self, Document)> {
        match location {
            Location::File(path) => Self::from_file(path.clone()),
            Location::Template(id) => {
                let source = Map::source(*id);
                let name = slug(&source);
                let file = self.folder().join(format!("{name}.json"));
                let mut doc = Document::open(source)?;
                if file.exists() {
                    let name = self.next_name(slug(&doc.source));
                    let path = self.folder().join(format!("{name}.json"));
                    doc = Document::open(copy_source(&doc, &name)?)?;
                    return Ok((
                        Project {
                            path,
                            original: None,
                        },
                        doc,
                    ));
                }
                Ok((
                    Project {
                        path: file,
                        original: None,
                    },
                    doc,
                ))
            }
        }
    }

    pub fn blank(&self, doc: &Document) -> Result<(Project, Document)> {
        let stem = self.next_name("untitled");
        let path = self.folder().join(format!("{stem}.json"));
        let mut source = copy_source(doc, &stem)?;
        source["name"] = json!("Untitled");
        for key in [
            "solids", "walkable", "parts", "lights", "cutouts", "scenery", "brushes", "zones",
        ] {
            source[key] = json!([]);
        }
        for key in [
            "atlas",
            "props",
            "ground_texture",
            "interactions",
            "short_name",
            "preview",
        ] {
            source.as_object_mut().unwrap().remove(key);
        }
        for path in [
            "/spawns/0",
            "/spawns/1",
            "/flags",
            "/sites",
            "/loot",
            "/drops",
        ] {
            if let Some(points) = source.pointer_mut(path).and_then(Value::as_array_mut) {
                for point in points {
                    point[2] = json!(0);
                }
            }
        }
        let doc = Document::unsaved(source)?;
        Ok((
            Project {
                path,
                original: None,
            },
            doc,
        ))
    }

    pub fn save_as(&mut self, doc: &mut Document, stem: &str) -> Result<()> {
        let source = copy_source(doc, stem)?;
        let path = self.folder().join(format!("{stem}.json"));
        ensure!(
            !path.try_exists()? && !path.with_extension("pack").try_exists()?,
            "This name is in use"
        );
        let mut copy = Project {
            path,
            original: None,
        };
        let mut branch = Document::open(source)?;
        branch.selected.clone_from(&doc.selected);
        copy.save(&mut branch)?;
        *doc = branch;
        *self = copy;
        Ok(())
    }

    pub fn save(&mut self, doc: &mut Document) -> Result<()> {
        match (fs::metadata(&self.path), &self.original) {
            (Ok(_), Some(old)) if read(&self.path)? == *old => {}
            (Err(e), None) if e.kind() == ErrorKind::NotFound => {}
            _ => bail!("Source changed on disk. Save a copy or open it again."),
        }
        let source = Map::source_for_export(doc.source.clone())?;
        let mut bytes = serde_json::to_vec_pretty(&source)?;
        bytes.push(b'\n');
        ensure!(
            bytes.len() as u64 <= MAX_SOURCE,
            "Map source exceeds 16 MiB"
        );
        replace(&self.path, &bytes)?;
        self.original = Some(bytes);
        doc.saved()
    }

    pub fn start(&self, doc: &Document, settings: Option<Settings>) -> Result<Worker> {
        let mut source = doc.source.clone();
        let slot = mounted_slot(&doc.full.slug)?.unwrap_or_else(Map::count);
        ensure!(
            slot < u8::MAX || settings.is_some(),
            "This pack has no free map slots"
        );
        source["id"] = json!(slot);
        let path = self.path.with_extension("pack");
        Worker::spawn(settings.is_none().then(|| path.clone()), move || {
            if let Some(settings) = settings {
                Ok(Some((settings, content::playtest(&source)?)))
            } else {
                if let Some(dir) = path.parent() {
                    fs::create_dir_all(dir)?;
                }
                content::compile(&path, &source)?;
                Ok(None)
            }
        })
    }
}

type Build = Result<Option<(Settings, content::Playtest)>>;

pub(super) struct Worker {
    pub receiver: Receiver<Build>,
    pub output: Option<PathBuf>,
}

impl Worker {
    fn spawn(
        output: Option<PathBuf>,
        task: impl FnOnce() -> Build + Send + 'static,
    ) -> Result<Self> {
        let (sender, receiver) = mpsc::channel();
        std::thread::Builder::new()
            .name("arena-compiler".into())
            .spawn(move || {
                let _ = sender.send(task());
            })?;
        Ok(Self { receiver, output })
    }
}
