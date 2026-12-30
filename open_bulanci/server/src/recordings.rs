use crate::{hosted::MAX_HOSTED_ROOMS, GameHost};
use bulanci_core::replay::{Replay, REPLAY_PART_TICKS};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{sync_channel, SyncSender};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{SystemTime, UNIX_EPOCH};

struct Part {
    series: u64,
    replay: Arc<Replay>,
}

struct Writer {
    sender: Option<SyncSender<Part>>,
    worker: Option<JoinHandle<()>>,
    next: AtomicU64,
}

impl Drop for Writer {
    fn drop(&mut self) {
        self.sender.take();
        if let Some(worker) = self.worker.take() {
            if worker.join().is_err() {
                eprintln!("Replay writer stopped unexpectedly");
            }
        }
    }
}

#[derive(Clone)]
pub struct Recordings(Arc<Writer>);

impl Recordings {
    pub fn open(directory: impl AsRef<Path>) -> io::Result<Self> {
        fs::create_dir_all(&directory)?;
        let directory = directory.as_ref().to_owned();
        let start = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let pid = std::process::id();
        let (sender, queue) = sync_channel::<Part>(MAX_HOSTED_ROOMS);
        let worker = thread::Builder::new()
            .name("replay-writer".into())
            .spawn(move || {
                for Part { series, replay } in queue {
                    let part = replay.initial.tick / REPLAY_PART_TICKS + 1;
                    let path = directory.join(format!(
                        "match-{start}-{pid}-{series:06}-part-{part:03}.obr"
                    ));
                    match save(&path, &replay) {
                        Ok(()) => eprintln!(
                            "Recorded through tick {} in {}",
                            replay.last_tick(),
                            path.display()
                        ),
                        Err(error) => eprintln!("Failed to save {}: {error}", path.display()),
                    }
                }
            })?;
        Ok(Self(Arc::new(Writer {
            sender: Some(sender),
            worker: Some(worker),
            next: AtomicU64::new(1),
        })))
    }

    pub fn attach(&self, game: &mut GameHost) {
        let writer = Arc::clone(&self.0);
        let mut series = 0;
        game.on_recording(move |replay| {
            if series == 0 || replay.initial.tick == 0 {
                series = writer.next.fetch_add(1, Ordering::Relaxed);
            }
            if writer
                .sender
                .as_ref()
                .unwrap()
                .send(Part { series, replay })
                .is_err()
            {
                eprintln!("Unable to queue recording, the replay writer stopped");
            }
        });
    }
}

fn save(path: &Path, replay: &Replay) -> io::Result<()> {
    let bytes = replay.encode().map_err(io::Error::other)?;
    let temporary = path.with_extension("obr.partial");
    let file = File::create_new(&temporary)?;
    let result = (|| {
        if path.try_exists()? {
            return Err(io::Error::from(io::ErrorKind::AlreadyExists));
        }
        let mut file = file;
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}
