use super::with_activity;
use crate::app::ClientApp;
use crate::library::MapLibrary;
use anyhow::{anyhow, Context, Result};
use bulanci_core::levels::LevelDescriptor;
use bulanci_core::replay::Replay;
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
    Replay(Arc<Replay>),
    Saved,
}

enum Task {
    Choosing(Document, GlobalRef),
    Copying(JoinHandle<Result<Transfer>>),
}

#[derive(Default)]
pub(crate) struct Documents(Option<Task>);

impl Documents {
    pub fn busy(&self) -> bool {
        self.0.is_some()
    }

    pub fn update(&mut self, app: &AndroidApp, client: &mut ClientApp) {
        if let Err(error) = self.poll(app, client) {
            self.0 = None;
            eprintln!("Document: {error:#}");
            client.menus.show_message(error.to_string());
        }
    }

    fn poll(&mut self, app: &AndroidApp, client: &mut ClientApp) -> Result<()> {
        match self.0.take() {
            None => {
                if let Some(request) = client.menus.document.take() {
                    self.0 = Some(Task::Choosing(request, request.choose(app)?));
                }
            }
            Some(Task::Choosing(request, result)) => match selection(app, &result)? {
                Selection::Waiting => self.0 = Some(Task::Choosing(request, result)),
                Selection::Cancelled => {}
                Selection::Open(file) => {
                    self.0 = Some(Task::Copying(request.transfer(client, file)?))
                }
            },
            Some(Task::Copying(job)) if !job.is_finished() => self.0 = Some(Task::Copying(job)),
            Some(Task::Copying(job)) => match job
                .join()
                .map_err(|_| anyhow!("Přenos souboru se nezdařil."))??
            {
                Transfer::Map(maps, level) => {
                    client.game.maps = maps;
                    client.menus.select_imported_map(level);
                }
                Transfer::Replay(replay) => client.play_replay(replay)?,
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
            Self::OpenReplay => thread.spawn(move || {
                picked.process(|file| {
                    let mut bytes = Vec::new();
                    file.take((MAX_REPLAY_CHUNKS * CHUNK_BYTES) as u64 + 1)
                        .read_to_end(&mut bytes)?;
                    let replay =
                        Replay::decode(&bytes).context("Neplatný nebo nekompatibilní záznam.")?;
                    Ok(Transfer::Replay(Arc::new(replay)))
                })
            })?,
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
