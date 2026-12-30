use super::with_activity;
use crate::app::ClientApp;
use crate::library::MapLibrary;
use anyhow::{anyhow, Context, Result};
use bulanci_core::arena::tape::{self, Tape};
use bulanci_core::levels::LevelDescriptor;
use bulanci_core::replay::{Replay, REPLAY_MAGIC};
use bulanci_core::transport::{CHUNK_BYTES, MAX_REPLAY_CHUNKS};
use jni::objects::{GlobalRef, JValue};
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::BorrowedFd;
use std::sync::Arc;
use std::thread::JoinHandle;
use winit::platform::android::activity::AndroidApp;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Document {
    OpenMap,
    OpenReplay,
    SaveReplay,
}

enum Selection {
    Waiting,
    Cancelled,
    Open(PickedFile),
}

struct PickedFile {
    descriptor: GlobalRef,
    vm: jni::JavaVM,
}

impl PickedFile {
    fn process(self, work: impl FnOnce(File) -> Result<Transfer>) -> Result<Transfer> {
        let mut env = self.vm.attach_current_thread()?;
        let fd = env
            .call_method(&self.descriptor, "getFd", "()I", &[])?
            .i()?;
        anyhow::ensure!(fd >= 0, "Soubor se nepodařilo otevřít.");
        let source = unsafe { BorrowedFd::borrow_raw(fd) };
        let result = source
            .try_clone_to_owned()
            .map_err(anyhow::Error::from)
            .and_then(|owned| work(File::from(owned)));
        if result.is_err() {
            let error = env.new_string("Přenos souboru se nezdařil.")?;
            env.call_method(
                &self.descriptor,
                "closeWithError",
                "(Ljava/lang/String;)V",
                &[JValue::Object(&error)],
            )?;
        } else {
            env.call_method(&self.descriptor, "close", "()V", &[])?;
        }
        result
    }
}

enum Transfer {
    Map(MapLibrary, LevelDescriptor),
    Arena(Tape),
    Replay(Arc<Replay>),
    Saved,
}

enum Task {
    Choosing(Document, GlobalRef),
    Copying(JoinHandle<Result<Transfer>>),
}

#[derive(Default)]
pub(crate) struct Documents {
    task: Option<Task>,
    check_replay: bool,
}

impl Documents {
    pub fn busy(&self) -> bool {
        self.task.is_some()
    }

    pub fn resumed(&mut self) {
        self.check_replay = true;
    }

    pub fn update(&mut self, app: &AndroidApp, client: &mut ClientApp) {
        if let Err(error) = self.poll(app, client) {
            self.task = None;
            eprintln!("Document: {error:#}");
            client.document_error(error.to_string());
        }
    }

    fn poll(&mut self, app: &AndroidApp, client: &mut ClientApp) -> Result<()> {
        match self.task.take() {
            None => {
                if let Some(request) = client.menus.document.take() {
                    self.task = Some(Task::Choosing(request, request.choose(app)?));
                } else if self.check_replay && client.can_open_recording() {
                    self.check_replay = false;
                    self.task = with_activity(app, |env, activity| {
                        let future = env
                            .call_method(
                                activity,
                                "takeReplay",
                                "()Ljava/util/concurrent/CompletableFuture;",
                                &[],
                            )?
                            .l()?;
                        if future.is_null() {
                            return Ok(None);
                        }
                        Ok(Some(Task::Choosing(
                            Document::OpenReplay,
                            env.new_global_ref(future)?,
                        )))
                    })?;
                }
            }
            Some(Task::Choosing(request, result)) => match selection(app, &result)? {
                Selection::Waiting => self.task = Some(Task::Choosing(request, result)),
                Selection::Cancelled => {}
                Selection::Open(file) => {
                    self.task = Some(Task::Copying(request.transfer(client, file)?))
                }
            },
            Some(Task::Copying(job)) if !job.is_finished() => self.task = Some(Task::Copying(job)),
            Some(Task::Copying(job)) => match job
                .join()
                .map_err(|_| anyhow!("Přenos souboru se nezdařil."))??
            {
                Transfer::Map(maps, level) => {
                    client.game.maps = maps;
                    client.menus.select_imported_map(level);
                }
                Transfer::Arena(tape) => client.play_arena_recording(tape)?,
                Transfer::Replay(replay) => {
                    if !client.menu_started {
                        client.enter_menu_from_intro(client.clock.elapsed_ms);
                    }
                    client.play_replay(replay)?;
                    client.competition = None;
                }
                Transfer::Saved => client.menus.show_message("Záznam byl uložen."),
            },
        }
        Ok(())
    }
}

impl Document {
    fn choose(self, app: &AndroidApp) -> Result<GlobalRef> {
        let name = if self == Self::SaveReplay {
            "Bulanci.obr"
        } else {
            ""
        };
        with_activity(app, |env, activity| {
            let suggested = env.new_string(name)?;
            let result = env
                .call_method(
                    activity,
                    "chooseDocument",
                    "(Ljava/lang/String;)Ljava/util/concurrent/CompletableFuture;",
                    &[JValue::Object(&suggested)],
                )?
                .l()?;
            Ok(env.new_global_ref(result)?)
        })
    }

    fn transfer(
        self,
        client: &ClientApp,
        picked: PickedFile,
    ) -> Result<JoinHandle<Result<Transfer>>> {
        let thread = std::thread::Builder::new().name("documents".into());
        Ok(match self {
            Self::OpenMap => {
                let mut maps = client.game.maps.clone();
                let folder = super::shared()
                    .context("Složka map není dostupná.")?
                    .join("Maps");
                thread.spawn(move || {
                    picked.process(|file| {
                        let level = maps
                            .import_map(file, &folder)
                            .context("Mapu se nepodařilo načíst.")?;
                        Ok(Transfer::Map(maps, level))
                    })
                })?
            }
            Self::OpenReplay => thread.spawn(move || picked.process(read_recording))?,
            Self::SaveReplay => {
                let replay = client.game.saved_replay()?;
                thread.spawn(move || {
                    picked.process(|mut file| {
                        file.write_all(&replay.encode()?)
                            .context("Záznam se nepodařilo uložit.")?;
                        file.flush()?;
                        Ok(Transfer::Saved)
                    })
                })?
            }
        })
    }
}

fn read_recording(mut file: File) -> Result<Transfer> {
    let mut magic = [0; 4];
    file.read_exact(&mut magic).context("Neplatný záznam.")?;
    let limit = match &magic {
        tape::MAGIC => tape::MAX_FILE,
        REPLAY_MAGIC => MAX_REPLAY_CHUNKS * CHUNK_BYTES,
        _ => anyhow::bail!("Neplatný záznam."),
    };
    let mut bytes = magic.to_vec();
    file.take((limit - magic.len()) as u64 + 1)
        .read_to_end(&mut bytes)?;
    anyhow::ensure!(bytes.len() <= limit, "Záznam je příliš velký.");
    if &magic == tape::MAGIC {
        let tape = Tape::decode(&bytes).context("Neplatný nebo nekompatibilní záznam arény.")?;
        Ok(Transfer::Arena(tape))
    } else {
        let replay = Replay::decode(&bytes).context("Neplatný nebo nekompatibilní záznam.")?;
        Ok(Transfer::Replay(Arc::new(replay)))
    }
}

fn selection(app: &AndroidApp, result: &GlobalRef) -> Result<Selection> {
    with_activity(app, |env, _| {
        if !env.call_method(result, "isDone", "()Z", &[])?.z()? {
            return Ok(Selection::Waiting);
        }
        let descriptor = env
            .call_method(result, "get", "()Ljava/lang/Object;", &[])?
            .l()?;
        if descriptor.is_null() {
            return Ok(Selection::Cancelled);
        }
        Ok(Selection::Open(PickedFile {
            descriptor: env.new_global_ref(descriptor)?,
            vm: env.get_java_vm()?,
        }))
    })
}
