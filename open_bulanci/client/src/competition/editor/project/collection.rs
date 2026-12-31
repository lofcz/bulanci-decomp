use super::*;
use crate::menus::LineEdit;
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::mpsc::TryRecvError;

pub const PAGE: usize = 9;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edit {
    Name,
    Toggle(usize),
    Move(i32),
    Page(i32),
    All(bool),
    Export,
}

#[derive(Clone)]
pub struct Item {
    pub file: String,
    pub name: String,
    pub slug: String,
    pub picked: bool,
    pub slot: Option<usize>,
    file_version: Option<(PathBuf, u64)>,
}

impl Item {
    pub fn current(&self) -> bool {
        self.file_version.is_none()
    }

    pub fn valid(&self) -> bool {
        !self.slug.is_empty()
    }

    fn from_disk(file: String, path: PathBuf) -> Self {
        let version = read(&path).ok().and_then(|bytes| {
            let map = serde_json::from_slice::<content::MapInfo>(&bytes).ok()?;
            valid_name(&map.slug).then(|| (map.name, map.slug, fingerprint(&bytes)))
        });
        let (name, slug, hash) =
            version.unwrap_or_else(|| ("Not a readable map".into(), String::new(), 0));
        Self {
            file,
            name,
            slug,
            picked: false,
            slot: None,
            file_version: Some((path, hash)),
        }
    }

    fn source(self, draft: &mut Option<Value>) -> Result<Value> {
        let mut source = if let Some((path, version)) = self.file_version {
            let data = read(&path).with_context(|| format!("Cannot read {}", self.file))?;
            ensure!(
                version == fingerprint(&data),
                "{} changed on disk. Reopen Pack to refresh.",
                self.file
            );
            serde_json::from_slice(&data)?
        } else {
            draft.take().context("Current draft is missing")?
        };
        source["id"] = json!(self.slot.context("Map slot not assigned")?);
        Ok(source)
    }
}

fn fingerprint(bytes: &[u8]) -> u64 {
    let mut hash = DefaultHasher::new();
    bytes.hash(&mut hash);
    hash.finish()
}

pub struct Collection {
    pub items: Vec<Item>,
    pub first: usize,
    pub cursor: usize,
    pub stem: String,
    pub line: LineEdit,
    pub typing: bool,
    pub replace: bool,
    pub total: usize,
    pub changed: usize,
    pub issue: Option<String>,
    loading: Option<Receiver<Item>>,
    slots: BTreeMap<String, u8>,
}

impl Collection {
    pub fn open(project: &Project, doc: &Document) -> Result<Self> {
        let current = Item {
            file: project
                .path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            name: doc.full.name.clone(),
            slug: doc.full.slug.clone(),
            picked: true,
            slot: None,
            file_version: None,
        };
        let files = project
            .entries()
            .into_iter()
            .filter_map(|(location, name)| match location {
                Location::File(path) if path != project.path => Some((name, path)),
                _ => None,
            })
            .collect::<Vec<_>>();
        let (tx, rx) = mpsc::sync_channel(32);
        std::thread::Builder::new()
            .name("arena-sources".into())
            .spawn(move || {
                for (file, path) in files {
                    if tx.send(Item::from_disk(file, path)).is_err() {
                        return;
                    }
                }
            })?;
        let mut pack = Self {
            items: vec![current],
            first: 0,
            cursor: 0,
            stem: project.next_name("collection"),
            line: LineEdit::default(),
            typing: false,
            replace: false,
            total: 0,
            changed: 0,
            issue: None,
            loading: Some(rx),
            slots: (0..Map::count())
                .map(|slot| (content::info(slot).slug.clone(), slot))
                .collect(),
        };
        pack.plan();
        Ok(pack)
    }

    pub fn poll(&mut self) {
        while let Some(rx) = &self.loading {
            match rx.try_recv() {
                Ok(item) => self.items.push(item),
                Err(TryRecvError::Disconnected) => self.loading = None,
                Err(TryRecvError::Empty) => return,
            }
        }
    }

    #[cfg(test)]
    pub fn finish_scan(&mut self) {
        if let Some(rx) = self.loading.take() {
            self.items.extend(rx);
        }
    }

    pub fn loading(&self) -> bool {
        self.loading.is_some()
    }

    pub fn valid_name(&self) -> bool {
        valid_name(&self.stem)
    }

    pub fn ready(&self) -> bool {
        !self.loading() && self.issue.is_none() && self.valid_name()
    }

    fn plan(&mut self) {
        self.total = self.slots.len();
        self.changed = 0;
        self.issue = None;
        let mut slugs = BTreeSet::new();
        let mut names: BTreeSet<_> = self
            .slots
            .keys()
            .map(|name| name.to_ascii_lowercase())
            .collect();
        for row in &mut self.items {
            row.slot = None;
            if !row.picked {
                continue;
            }
            if !slugs.insert(row.slug.to_ascii_lowercase()) {
                self.issue = Some(format!("Choose only one source for {}", row.slug));
                continue;
            }
            if let Some(&slot) = self.slots.get(&row.slug) {
                row.slot = Some(usize::from(slot));
                self.changed += 1;
            } else if names.insert(row.slug.to_ascii_lowercase()) {
                row.slot = Some(self.total);
                self.total += 1;
            } else {
                self.issue = Some(format!(
                    "{} conflicts with a pack map. Save a copy first.",
                    row.slug
                ));
            }
        }
        if slugs.is_empty() {
            self.issue = Some("Select one or more maps".into());
        } else if self.total > usize::from(u8::MAX) {
            self.issue = Some(format!(
                "{} maps selected. A pack holds at most 255.",
                self.total
            ));
        }
    }

    pub fn scroll(&mut self, by: i32) {
        self.first = self
            .first
            .saturating_add_signed(by as isize)
            .min(self.items.len().saturating_sub(PAGE));
        self.cursor = self.cursor.clamp(self.first, self.first + PAGE - 1);
    }

    pub fn navigate(&mut self, by: i32) {
        self.cursor = self
            .cursor
            .saturating_add_signed(by as isize)
            .min(self.items.len() - 1);
        self.first = self
            .first
            .clamp(self.cursor.saturating_sub(PAGE - 1), self.cursor);
    }

    pub fn apply(&mut self, edit: Edit, now: u64) {
        self.typing = false;
        self.replace = false;
        match edit {
            Edit::Name => {
                self.line.focus(self.stem.len(), now, true);
                self.typing = true;
                return;
            }
            Edit::Toggle(i) => {
                if let Some(row) = self.items.get_mut(i).filter(|r| r.valid()) {
                    self.cursor = i;
                    row.picked = !row.picked;
                }
            }
            Edit::Move(by) => {
                let old = self.cursor;
                self.navigate(by);
                self.items.swap(old, self.cursor);
            }
            Edit::Page(by) => return self.scroll(by * PAGE as i32),
            Edit::All(on) => {
                for row in &mut self.items {
                    row.picked = row.valid() && on;
                }
            }
            Edit::Export => return,
        }
        self.plan();
    }

    pub fn start(&mut self, project: &Project, doc: &Document) -> Result<Option<Worker>> {
        ensure!(
            self.ready(),
            "Finish selecting maps and enter a filename first"
        );
        self.typing = false;
        let path = project.folder().join(format!("{}.pack", self.stem));
        if path.try_exists()? && !self.replace {
            self.replace = true;
            return Ok(None);
        }
        self.replace = false;
        let picked = self
            .items
            .iter()
            .filter(|row| row.picked)
            .cloned()
            .collect::<Vec<_>>();
        let mut draft = picked.iter().any(Item::current).then(|| doc.source.clone());
        let worker = Worker::spawn(Some(path.clone()), move || {
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)?;
            }
            content::compile_maps(&path, picked.into_iter().map(|row| row.source(&mut draft)))?;
            Ok(None)
        })?;
        Ok(Some(worker))
    }
}
