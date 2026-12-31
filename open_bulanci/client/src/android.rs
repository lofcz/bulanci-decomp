mod documents;
use crate::app::ClientApp;
use crate::input::Input;
use crate::menus::TextEdit;
use crate::options::Options;
use anyhow::{Context, Result};
pub(crate) use documents::{Document, Documents};
use jni::objects::{GlobalRef, JObject, JString, JValue};
use jni::{JNIEnv, JavaVM};
use ndk::native_window::NativeWindow;
use std::io::Read;
use std::path::PathBuf;
use std::sync::OnceLock;
use wgpu::rwh::{DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle};
use winit::dpi::PhysicalSize;
use winit::keyboard::KeyCode;
use winit::platform::android::activity::{AndroidApp, WindowManagerFlags};

#[derive(Debug)]
pub struct Window(pub(crate) NativeWindow);

impl Window {
    pub fn inner_size(&self) -> PhysicalSize<u32> {
        PhysicalSize::new(self.0.width().max(0) as u32, self.0.height().max(0) as u32)
    }
}

impl HasWindowHandle for Window {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.0.window_handle()
    }
}

impl HasDisplayHandle for Window {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(DisplayHandle::android())
    }
}

fn with_activity<T>(
    app: &AndroidApp,
    f: impl FnOnce(&mut JNIEnv, JObject) -> Result<T>,
) -> Result<T> {
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast())? };
    let mut env = vm.get_env()?;
    env.with_local_frame(8, |env| {
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        f(env, activity)
    })
}

pub(crate) fn fullscreen(app: &AndroidApp, enabled: bool) -> Result<()> {
    with_activity(app, |env, activity| {
        env.call_method(
            activity,
            "fullscreen",
            "(Z)V",
            &[JValue::Bool(enabled.into())],
        )?;
        Ok(())
    })
}

#[derive(Default)]
pub(crate) struct Keyboard {
    active: Option<(Edit, GlobalRef)>,
}

#[derive(PartialEq, Eq)]
enum Edit {
    Menu(TextEdit),
    Lobby(&'static str, String),
}

impl Edit {
    fn focused(client: &ClientApp) -> Option<Self> {
        match &client.competition {
            Some(arena) => {
                let (mode, draft) = arena.text_edit()?;
                Some(Self::Lobby(mode, draft))
            }
            None => client.menus.text_edit().map(Self::Menu),
        }
    }

    fn finish(&self, value: Option<String>, client: &mut ClientApp, input: &mut Input) {
        match (self, value) {
            (Self::Menu(field), Some(text)) => client.menus.commit_text(field, text, input),
            (Self::Menu(_), None) => {}
            (Self::Lobby(..), Some(text)) => {
                input.press_key(KeyCode::Delete);
                input.text = text;
                input.press_key(KeyCode::Enter);
            }
            (Self::Lobby(..), None) => input.press_key(KeyCode::Escape),
        }
    }
}

impl Keyboard {
    pub fn active(&self) -> bool {
        self.active.is_some()
    }

    pub fn update(
        &mut self,
        app: &AndroidApp,
        client: &mut ClientApp,
        tapped: bool,
        input: &mut Input,
    ) -> Result<()> {
        if !tapped && self.active.is_none() {
            return Ok(());
        }
        with_activity(app, |env, activity| {
            if let Some((field, future)) = &self.active {
                if Edit::focused(client).as_ref() != Some(field) {
                    env.call_method(future, "cancel", "(Z)Z", &[JValue::Bool(0)])?;
                } else if input.focused() && env.call_method(future, "isDone", "()Z", &[])?.z()? {
                    let result = env
                        .call_method(future, "get", "()Ljava/lang/Object;", &[])?
                        .l()?;
                    let value = if result.is_null() {
                        None
                    } else {
                        Some(env.get_string(&JString::from(result))?.into())
                    };
                    field.finish(value, client, input);
                } else {
                    return Ok(());
                }
                self.active = None;
            }
            if tapped {
                if let Some(field) = Edit::focused(client) {
                    self.active = Some(Self::open(env, activity, field)?);
                }
            }
            Ok(())
        })
    }

    fn open(env: &mut JNIEnv, activity: JObject, field: Edit) -> Result<(Edit, GlobalRef)> {
        let (mode, text) = match &field {
            Edit::Menu(menu) => (menu.mode, &menu.text),
            Edit::Lobby(mode, text) => (*mode, text),
        };
        let mode = env.new_string(mode)?;
        let value = env.new_string(text)?;
        let future = env
            .call_method(
                activity,
                "editText",
                "(Ljava/lang/String;Ljava/lang/String;)Ljava/util/concurrent/CompletableFuture;",
                &[JValue::Object(&mode), JValue::Object(&value)],
            )?
            .l()?;
        Ok((field, env.new_global_ref(future)?))
    }
}

static FILES: OnceLock<PathBuf> = OnceLock::new();
static SHARED: OnceLock<PathBuf> = OnceLock::new();

pub(crate) fn files() -> Option<PathBuf> {
    FILES.get().cloned()
}

pub(crate) fn shared() -> Option<PathBuf> {
    SHARED.get().cloned().or_else(files)
}

fn run(app: AndroidApp) -> Result<()> {
    let internal = app
        .internal_data_path()
        .context("missing Android files directory")?;
    std::fs::create_dir_all(&internal)?;
    FILES.get_or_init(|| internal);
    if let Some(external) = app.external_data_path() {
        if std::fs::create_dir_all(&external).is_ok() {
            SHARED.get_or_init(|| external);
        }
    }

    let assets = app.asset_manager();
    if let Some(mut file) = assets.open(c"arenas.pack") {
        anyhow::ensure!(
            file.length() <= bulanci_core::arena::content::MAX_PACK_BYTES,
            "arena pack too large"
        );
        let mut bytes = Vec::with_capacity(file.length());
        file.read_to_end(&mut bytes)?;
        bulanci_core::arena::content::mount_bytes(bytes)?;
    }
    let args: Vec<String> = match assets.open(c"launch.json") {
        Some(file) => serde_json::from_reader(file)?,
        None => Vec::new(),
    };
    let root = shared().context("missing Android game directory")?;
    let mut options = Options::parse_in(args, Some(&root))?;
    if options.print_report()? {
        return Ok(());
    }
    options.archive = if let Some(path) = &options.data {
        let file = crate::arena::RetailAssets::game_file(path);
        bulanci_core::eap::read_pack(&file)?
    } else {
        let mut file = assets
            .open(c"bulanci.dat")
            .context("missing game archive")?;
        let mut archive = Vec::with_capacity(file.length());
        file.read_to_end(&mut archive)?;
        archive.into()
    };
    if options.maps.is_none() {
        let maps = root.join("Maps");
        if std::fs::create_dir_all(&maps).is_ok() {
            options.maps = Some(maps);
        }
    }
    if options.headless {
        return crate::window::headless(options);
    }
    app.set_window_flags(
        WindowManagerFlags::KEEP_SCREEN_ON,
        WindowManagerFlags::empty(),
    );
    crate::window::mobile::run(app, options)
}

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    if let Err(error) = run(app) {
        eprintln!("Open Bulánci: {error:#}");
    }
}
