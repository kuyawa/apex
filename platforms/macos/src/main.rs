#[cfg(target_os = "macos")]
mod macos;
mod webview_host;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use apex_core::apf::ThemeMode;
use apex_core::apx::{self, LoadedApp};
use apex_core::capabilities;
use apex_core::feeds;
use apex_core::file_picker;
use apex_core::install;
use apex_core::lan;
use apex_core::manifest::{Manifest, ThemeHint};
use apex_core::permission_grants;
use apex_core::recents;
use apex_core::remote_app::{self, RemoteAppUrl};
use apex_core::script::Value;
use apex_core::sqlite_storage;
use apex_core::theme_prefs;
use apex_core::todo_store::{self, TodoStore};
use apex_core::view;

const HOME_TITLE: &str = concat!("AppBrowser ", env!("CARGO_PKG_VERSION"));
const HOME_WIDTH: u32 = 760;
const HOME_HEIGHT: u32 = 620;
// Home minimum outer size is 720×520. egui's minimum is for the inner client
// area (the macOS title bar adds 32px).
const HOME_MIN_INNER_WIDTH: u32 = 720;
const HOME_MIN_INNER_HEIGHT: u32 = 488;
const HOME_APP_ID: &str = "dev.apex.appbrowser";

fn main() {
    if let Err(error) = run() {
        eprintln!("apex-appbrowser: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        crate::macos::set_process_name("AppBrowser");
        apex_core::install::register_file_icon_installer(crate::macos::set_file_icon);
    }

    let inputs = command_line_inputs()?;
    if inputs
        .iter()
        .any(|input| matches!(input.as_str(), "--help" | "-h"))
    {
        println!("{}", usage());
        return Ok(());
    }
    if inputs
        .iter()
        .any(|input| matches!(input.as_str(), "--version" | "-V"))
    {
        println!("apex-appbrowser {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if inputs.len() > 1 {
        bail!("expected at most one APX path or URL");
    }

    let initial_state = match inputs.first() {
        Some(input) => BrowserState::from_input(input),
        None => BrowserState::home(),
    };
    let startup = viewport_for(&initial_state);
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title(startup.title.as_str())
        .with_app_id(startup.app_id.as_str())
        .with_inner_size([startup.width as f32, startup.height as f32])
        // On macOS this suppresses eframe's default egui runtime icon, so
        // AppKit renders the padded bundle icon in Dock and Cmd+Tab.
        .with_icon(eframe::egui::IconData::default());
    if !matches!(initial_state, BrowserState::App(_)) {
        viewport = viewport
            .with_min_inner_size([HOME_MIN_INNER_WIDTH as f32, HOME_MIN_INNER_HEIGHT as f32]);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let app_creator: eframe::AppCreator<'_> = Box::new(move |creation_context| {
        #[cfg(target_os = "macos")]
        crate::macos::install_open_delegate().map_err(
            |error| -> Box<dyn std::error::Error + Send + Sync> {
                format!("could not install the macOS open-URL handler: {error:#}").into()
            },
        )?;

        let theme_preferences = theme_prefs::load();
        let high_contrast = theme_prefs::load_high_contrast();
        let initial_theme = match &initial_state {
            BrowserState::App(app) => {
                theme_preference_for_manifest(&app.manifest, &theme_preferences)
            }
            _ => eframe::egui::ThemePreference::System,
        };
        let mut browser = BrowserApp {
            state: initial_state,
            initial_repaints: 2,
            children: Vec::new(),
            todo_store: None,
            remote_job: None,
            webview_host: webview_host::WebViewHost::new(creation_context.embedded_views().clone()),
            webview_requests: Vec::new(),
            granted: Vec::new(),
            recent_apps: recents::load(),
            theme_preference: initial_theme,
            theme_preferences,
            permission_grants: permission_grants::load(),
            high_contrast,
            system_fonts_installed: false,
            lan_attached: false,
        };
        browser.maybe_resume_remembered(&creation_context.egui_ctx);
        browser.attach_todo_store();
        Ok(Box::new(browser))
    });

    // The window title is per-app and changes when a package opens. The
    // macOS application menu should always carry the browser's name.
    eframe::run_native(HOME_TITLE, options, app_creator)
        .map_err(|error| anyhow::anyhow!("could not start the AppBrowser window: {error}"))?;
    Ok(())
}

fn command_line_inputs() -> Result<Vec<String>> {
    let mut inputs = Vec::new();
    for argument in std::env::args().skip(1) {
        if argument.starts_with("-psn_") {
            // Older macOS Launch Services versions pass a process serial number.
            continue;
        }
        if argument.starts_with('-')
            && !matches!(argument.as_str(), "--help" | "-h" | "--version" | "-V")
        {
            bail!("unknown option `{argument}`");
        }
        inputs.push(argument);
    }
    Ok(inputs)
}

enum BrowserState {
    App(Box<LoadedApp>),
    Home(HomeState),
    PermissionReview(Box<PermissionReview>),
}

#[derive(Default)]
struct HomeState {
    address: String,
    notice: Option<String>,
}

struct PermissionReview {
    app: Box<LoadedApp>,
    source: String,
    return_address: Option<String>,
    choices: Vec<bool>,
    installed: bool,
    install_message: Option<InstallMessage>,
}

struct InstallMessage {
    text: String,
    error: bool,
}

impl PermissionReview {
    fn new(app: LoadedApp, source: String, return_address: Option<String>) -> Self {
        let choices = app
            .manifest
            .permissions
            .iter()
            .map(|id| {
                capabilities::definition(id).is_some_and(|definition| definition.default_granted)
            })
            .collect();
        let installed_path = install::installed_path(&app.manifest.id);
        let install_message = installed_path.map(|path| InstallMessage {
            text: format!("Installed at {}", path.parent().unwrap_or(&path).display()),
            error: false,
        });
        Self {
            app: Box::new(app),
            source,
            return_address,
            choices,
            installed: install_message.is_some(),
            install_message,
        }
    }
}

impl BrowserState {
    fn home() -> Self {
        Self::Home(HomeState::default())
    }

    fn home_error(input: &str, notice: String) -> Self {
        Self::Home(HomeState {
            address: input.to_owned(),
            notice: Some(notice),
        })
    }

    fn from_loaded(app: LoadedApp, source: String, return_address: Option<String>) -> Self {
        Self::PermissionReview(Box::new(PermissionReview::new(app, source, return_address)))
    }

    fn from_input(input: &str) -> Self {
        match parse_open_input(input) {
            Ok(OpenInput::Local(path)) => match apx::load_path(&path) {
                Ok(app) => {
                    let source = app.source.display().to_string();
                    Self::from_loaded(app, source, None)
                }
                Err(error) => Self::home_error(
                    input,
                    format!("Could not open this APX package:\n\n{input}\n\n{error:#}"),
                ),
            },
            Ok(OpenInput::Remote(request)) => match remote_app::fetch(&request) {
                Ok(app) => Self::from_loaded(
                    app,
                    request.fetch_url().to_string(),
                    Some(request.input().to_owned()),
                ),
                Err(error) => Self::home_error(
                    input,
                    format!("Could not open {}.\n\n{error:#}", request.fetch_url()),
                ),
            },
            Err(error) => Self::home_error(
                input,
                format!("Could not open this input:\n\n{input}\n\n{error:#}"),
            ),
        }
    }
}

enum OpenInput {
    Local(PathBuf),
    Remote(RemoteAppUrl),
}

fn parse_open_input(input: &str) -> Result<OpenInput> {
    if input.contains("://") {
        let url = url::Url::parse(input).with_context(|| format!("invalid URL: {input}"))?;
        match url.scheme() {
            "file" => {
                let path = url.to_file_path().map_err(|()| {
                    anyhow::anyhow!(
                        "file:// URL must point to an absolute local path, for example file:///Users/.../hello.apx"
                    )
                })?;
                Ok(OpenInput::Local(path))
            }
            "app" | "https" => Ok(OpenInput::Remote(RemoteAppUrl::parse(input)?)),
            scheme => bail!(
                "unsupported URL scheme `{scheme}`; this AppBrowser opens local paths, file:// URLs, https:// URLs, and app:// aliases"
            ),
        }
    } else {
        Ok(OpenInput::Local(PathBuf::from(input)))
    }
}

struct ViewportSpec {
    title: String,
    width: u32,
    height: u32,
    app_id: String,
}

fn viewport_for(state: &BrowserState) -> ViewportSpec {
    match state {
        BrowserState::App(app) => ViewportSpec {
            title: app.manifest.window.title.clone(),
            width: app.manifest.window.width,
            height: app.manifest.window.height,
            app_id: app.manifest.id.clone(),
        },
        BrowserState::Home(_) => ViewportSpec {
            title: HOME_TITLE.to_owned(),
            width: HOME_WIDTH,
            height: HOME_HEIGHT,
            app_id: HOME_APP_ID.to_owned(),
        },
        BrowserState::PermissionReview(_) => ViewportSpec {
            title: HOME_TITLE.to_owned(),
            width: HOME_WIDTH,
            height: 520,
            app_id: HOME_APP_ID.to_owned(),
        },
    }
}

fn theme_preference_from_key(preference: &str) -> eframe::egui::ThemePreference {
    match preference {
        "light" => eframe::egui::ThemePreference::Light,
        "dark" => eframe::egui::ThemePreference::Dark,
        _ => eframe::egui::ThemePreference::System,
    }
}

fn theme_preference_key(preference: eframe::egui::ThemePreference) -> Option<&'static str> {
    match preference {
        eframe::egui::ThemePreference::Light => Some("light"),
        eframe::egui::ThemePreference::Dark => Some("dark"),
        eframe::egui::ThemePreference::System => None,
    }
}

fn theme_preference_for_manifest(
    manifest: &Manifest,
    preferences: &HashMap<String, String>,
) -> eframe::egui::ThemePreference {
    if let Some(preference) = preferences.get(&manifest.id) {
        return theme_preference_from_key(preference);
    }
    match manifest.theme_hint {
        Some(ThemeHint::Light) => eframe::egui::ThemePreference::Light,
        Some(ThemeHint::Dark) => eframe::egui::ThemePreference::Dark,
        None => eframe::egui::ThemePreference::System,
    }
}

struct BrowserApp {
    state: BrowserState,
    initial_repaints: u8,
    /// App windows opened from this browser process run as independent
    /// AppBrowser worker processes. Keep the handles so we can reap exits.
    children: Vec<std::process::Child>,
    todo_store: Option<TodoStore>,
    remote_job: Option<RemoteJob>,
    webview_host: webview_host::WebViewHost,
    webview_requests: Vec<view::WebViewSurface>,
    granted: Vec<String>,
    recent_apps: Vec<recents::RecentApp>,
    /// Host preference. System is the default; an app never locks this.
    theme_preference: eframe::egui::ThemePreference,
    /// Host-chosen Light/Dark preference per app id; System is stored as absent.
    theme_preferences: HashMap<String, String>,
    permission_grants: permission_grants::PermissionGrants,
    high_contrast: bool,
    system_fonts_installed: bool,
    /// True once the LAN room for the visible scene has been attached (or its
    /// permission/start failure was reported), so the per-frame refresh is a no-op.
    lan_attached: bool,
}

struct RemoteJob {
    request: RemoteAppUrl,
    receiver: Receiver<Result<LoadedApp, String>>,
}

impl BrowserApp {
    fn apply_state(&mut self, state: BrowserState, ctx: &eframe::egui::Context) {
        self.remote_job = None;
        lan::stop();
        self.lan_attached = false;
        view::reset_canvas_session();
        let viewport = viewport_for(&state);
        ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Title(viewport.title));
        let min_inner = if matches!(state, BrowserState::App(_)) {
            eframe::egui::vec2(0.0, 0.0)
        } else {
            eframe::egui::vec2(HOME_MIN_INNER_WIDTH as f32, HOME_MIN_INNER_HEIGHT as f32)
        };
        ctx.send_viewport_cmd(eframe::egui::ViewportCommand::MinInnerSize(min_inner));
        ctx.send_viewport_cmd(eframe::egui::ViewportCommand::InnerSize(
            eframe::egui::vec2(viewport.width as f32, viewport.height as f32),
        ));
        self.state = state;
        self.theme_preference = match &self.state {
            BrowserState::App(app) => {
                theme_preference_for_manifest(&app.manifest, &self.theme_preferences)
            }
            _ => eframe::egui::ThemePreference::System,
        };
        self.attach_todo_store();
        self.attach_sqlite_store();
        file_picker::set_granted(
            matches!(self.state, BrowserState::App(_))
                && self
                    .granted
                    .iter()
                    .any(|permission| permission == capabilities::FILES),
        );
        feeds::set_granted(
            matches!(self.state, BrowserState::App(_))
                && self
                    .granted
                    .iter()
                    .any(|permission| permission == capabilities::INTERNET),
        );
        if let BrowserState::App(app) = &mut self.state
            && !app
                .manifest
                .modules
                .iter()
                .any(|module| module.name == "sqlite")
            && app.runtime.has_action("on_open")
            && let Err(error) = app.runtime.perform("on_open")
        {
            eprintln!("apex-appbrowser: on_open action failed: {error:#}");
        }
        self.attach_lan_service();
        self.initial_repaints = 2;
        ctx.request_repaint();
    }

    fn present_loaded_app(
        &mut self,
        app: LoadedApp,
        source: String,
        return_address: Option<String>,
        ctx: &eframe::egui::Context,
    ) {
        self.granted.clear();
        self.apply_state(BrowserState::from_loaded(app, source, return_address), ctx);
        self.maybe_resume_remembered(ctx);
    }

    /// Open an approved package without App Review when its id, version, and
    /// complete package fingerprint match a previously saved granting choice.
    fn maybe_resume_remembered(&mut self, ctx: &eframe::egui::Context) {
        let choices = match &self.state {
            BrowserState::PermissionReview(review) => self.permission_grants.choices_for(
                &review.app.manifest.id,
                &review.app.manifest.version,
                &review.app.fingerprint,
                &review.app.manifest.permissions,
            ),
            _ => return,
        };
        let Some(choices) = choices else {
            return;
        };
        let BrowserState::PermissionReview(review) =
            std::mem::replace(&mut self.state, BrowserState::home())
        else {
            return;
        };
        self.open_approved_review(review.app, review.source, &choices, ctx);
    }

    fn open_approved_review(
        &mut self,
        app: Box<LoadedApp>,
        source: String,
        choices: &[bool],
        ctx: &eframe::egui::Context,
    ) {
        if Path::new(&source).exists() {
            match recents::remember(&app, Path::new(&source)) {
                Ok(entries) => self.recent_apps = entries,
                Err(error) => eprintln!("apex-appbrowser: could not save recent app: {error:#}"),
            }
        }
        self.granted = app
            .manifest
            .permissions
            .iter()
            .zip(choices)
            .filter(|(_, granted)| **granted)
            .map(|(permission, _)| permission.clone())
            .collect();
        self.apply_state(BrowserState::App(app), ctx);
    }

    fn confirm_permission_review(&mut self, ctx: &eframe::egui::Context) {
        let BrowserState::PermissionReview(review) =
            std::mem::replace(&mut self.state, BrowserState::home())
        else {
            return;
        };
        let PermissionReview {
            app,
            choices,
            source,
            ..
        } = *review;
        self.permission_grants.remember(
            &app.manifest.id,
            &app.manifest.version,
            &app.fingerprint,
            &app.manifest.permissions,
            &choices,
        );
        if let Err(error) = permission_grants::save(&self.permission_grants) {
            eprintln!("apex-appbrowser: could not save permission grants: {error:#}");
        }
        self.open_approved_review(app, source, &choices, ctx);
    }

    fn cancel_permission_review(&mut self, ctx: &eframe::egui::Context) {
        let BrowserState::PermissionReview(review) =
            std::mem::replace(&mut self.state, BrowserState::home())
        else {
            return;
        };
        self.granted.clear();
        self.apply_state(
            BrowserState::Home(HomeState {
                address: review.return_address.unwrap_or_default(),
                notice: None,
            }),
            ctx,
        );
    }

    fn install_permission_review(&mut self, ctx: &eframe::egui::Context) {
        let BrowserState::PermissionReview(review) = &mut self.state else {
            return;
        };
        if review.installed {
            return;
        }
        match install::install(&review.app, &review.source) {
            Ok(installed) => {
                review.installed = true;
                let text = match install::apply_finder_icon(&installed, &review.app) {
                    Ok(()) => format!("Installed to {}", installed.directory.display()),
                    Err(error) => format!(
                        "Installed to {}, but the Finder icon could not be applied: {error:#}",
                        installed.directory.display()
                    ),
                };
                review.install_message = Some(InstallMessage { text, error: false });
            }
            Err(error) => {
                review.install_message = Some(InstallMessage {
                    text: format!("Install failed: {error:#}"),
                    error: true,
                });
            }
        }
        ctx.request_repaint();
    }

    fn open_home_address(&mut self, ctx: &eframe::egui::Context) {
        if self.remote_job.is_some() {
            return;
        }
        let BrowserState::Home(home) = &mut self.state else {
            return;
        };
        let request = match RemoteAppUrl::parse(&home.address) {
            Ok(request) => request,
            Err(error) => {
                home.notice = Some(format!("Could not use that address:\n\n{error:#}"));
                ctx.request_repaint();
                return;
            }
        };
        home.address = request.input().to_owned();
        home.notice = Some(request.request_note());
        let request_for_thread = request.clone();
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let result =
                remote_app::fetch(&request_for_thread).map_err(|error| format!("{error:#}"));
            let _ = sender.send(result);
        });
        self.remote_job = Some(RemoteJob { request, receiver });
        ctx.request_repaint();
    }

    fn poll_remote_job(&mut self, ctx: &eframe::egui::Context) {
        let received = match self.remote_job.as_ref().map(|job| job.receiver.try_recv()) {
            None => return,
            Some(Ok(result)) => result,
            Some(Err(TryRecvError::Empty)) => {
                ctx.request_repaint_after(Duration::from_millis(100));
                return;
            }
            Some(Err(TryRecvError::Disconnected)) => {
                self.remote_job = None;
                if let BrowserState::Home(home) = &mut self.state {
                    home.notice = Some("The address lookup stopped unexpectedly.".to_owned());
                }
                ctx.request_repaint();
                return;
            }
        };
        let job = self
            .remote_job
            .take()
            .expect("remote job disappeared while receiving");
        match received {
            Ok(app) => {
                self.present_loaded_app(
                    app,
                    job.request.fetch_url().to_string(),
                    Some(job.request.input().to_owned()),
                    ctx,
                );
            }
            Err(error) => {
                if let BrowserState::Home(home) = &mut self.state {
                    home.notice = Some(format!(
                        "Could not open {}.\n\n{error}",
                        job.request.fetch_url()
                    ));
                }
            }
        }
        ctx.request_repaint();
    }

    fn open_recent(&mut self, source: &Path, ctx: &eframe::egui::Context) {
        let state = BrowserState::from_input(&source.to_string_lossy());
        self.apply_state(state, ctx);
        self.maybe_resume_remembered(ctx);
    }

    fn attach_lan_service(&mut self) {
        let active_config = match &self.state {
            BrowserState::App(app) => {
                let has_scene_children = app
                    .layout
                    .children
                    .iter()
                    .any(|child| child.kind == apex_core::apl::LayoutKind::Scene);
                let active = if has_scene_children {
                    view::active_scene(&app.layout, &app.runtime)
                } else {
                    Some(&app.layout)
                };
                active.and_then(lan::config_from_layout)
            }
            _ => None,
        };
        let Some(config) = active_config else {
            lan::stop();
            self.lan_attached = false;
            return;
        };
        if self.lan_attached {
            return;
        }
        self.lan_attached = true;
        let BrowserState::App(app) = &mut self.state else {
            return;
        };
        if !self
            .granted
            .iter()
            .any(|permission| permission == capabilities::LOCAL_NETWORK)
        {
            if let Some(Value::List(items)) = app.runtime.value_mut(&config.messages) {
                items.clear();
                items.push(apex_core::script::Value::Text(
                    "Local network is off for this run. Reopen Messenger and turn on Local network in App Review.".to_owned(),
                ));
            }
            let _ = app.runtime.perform(&config.action);
            return;
        }
        if let Err(error) = lan::start(config.clone()) {
            eprintln!("apex-appbrowser: could not start the Local Messenger service: {error:#}");
            if let Some(Value::List(items)) = app.runtime.value_mut(&config.messages) {
                items.clear();
                items.push(apex_core::script::Value::Text(format!(
                    "Local network unavailable: {error:#}"
                )));
            }
            let _ = app.runtime.perform(&config.action);
        }
    }

    fn attach_sqlite_store(&mut self) {
        sqlite_storage::close();
        let BrowserState::App(app) = &mut self.state else {
            return;
        };
        if !self
            .granted
            .iter()
            .any(|permission| permission == capabilities::STORAGE)
        {
            return;
        }
        if !app
            .manifest
            .modules
            .iter()
            .any(|module| module.name == "sqlite")
        {
            return;
        }
        match sqlite_storage::open(&app.manifest.id) {
            Ok(_) => {
                if let Err(error) = app.runtime.perform("on_open") {
                    sqlite_storage::close();
                    eprintln!(
                        "apex-appbrowser: could not open Expenses Database storage: {error:#}"
                    );
                }
            }
            Err(error) => {
                eprintln!("apex-appbrowser: could not open Expenses Database storage: {error:#}")
            }
        }
    }

    fn attach_todo_store(&mut self) {
        self.todo_store = None;
        let BrowserState::App(app) = &mut self.state else {
            return;
        };
        if app.manifest.id != todo_store::TODO_APP_ID {
            return;
        }
        if !self
            .granted
            .iter()
            .any(|permission| permission == capabilities::STORAGE)
        {
            return;
        }
        match TodoStore::open(app) {
            Ok(store) => {
                self.todo_store = Some(store);
            }
            Err(error) => {
                eprintln!("apex-appbrowser: could not load ToDo tasks: {error:#}");
            }
        }
    }

    fn persist_todo(&mut self) {
        let Self {
            state, todo_store, ..
        } = self;
        let BrowserState::App(app) = state else {
            return;
        };
        let Some(store) = todo_store.as_mut() else {
            return;
        };
        if let Err(error) = store.save_if_changed(app) {
            eprintln!("apex-appbrowser: could not save ToDo tasks: {error:#}");
        }
    }

    fn poll_open_urls(&mut self, ctx: &eframe::egui::Context) {
        #[cfg(target_os = "macos")]
        {
            let urls = crate::macos::take_open_urls();
            for url in urls {
                self.handle_open_input(&url, ctx);
            }
            let reopen_requests = crate::macos::take_reopen_requests();
            for _ in 0..reopen_requests {
                match spawn_new_window(None) {
                    Ok(child) => self.children.push(child),
                    Err(error) => {
                        eprintln!("apex-appbrowser: could not open a new empty window: {error:#}");
                    }
                }
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = ctx;

        self.reap_child_windows();

        // AppKit delivers open events on its own schedule. Polling at a low
        // rate lets the eframe loop notice them without an extra event bridge.
        ctx.request_repaint_after(Duration::from_millis(200));
    }

    fn handle_open_input(&mut self, input: &str, ctx: &eframe::egui::Context) {
        if matches!(&self.state, BrowserState::App(_)) {
            // Each opened package gets its own window and its own state. The
            // window that received the event keeps its current app untouched.
            match spawn_new_window(Some(input)) {
                Ok(child) => self.children.push(child),
                Err(error) => {
                    eprintln!(
                        "apex-appbrowser: could not open a new window for `{input}`: {error:#}"
                    );
                }
            }
        } else {
            let state = BrowserState::from_input(input);
            self.apply_state(state, ctx);
        }
    }

    fn reap_child_windows(&mut self) {
        let mut index = 0;
        while index < self.children.len() {
            match self.children[index].try_wait() {
                Ok(Some(_)) => {
                    let mut child = self.children.remove(index);
                    let _ = child.wait();
                }
                _ => index += 1,
            }
        }
    }
}

fn spawn_new_window(input: Option<&str>) -> Result<std::process::Child> {
    let executable =
        std::env::current_exe().context("could not locate the AppBrowser executable")?;
    let mut command = std::process::Command::new(executable);
    if let Some(input) = input {
        command.arg(input);
    }
    command.spawn().with_context(|| match input {
        Some(input) => format!("spawning another AppBrowser window for {input}"),
        None => "spawning a new empty AppBrowser window".to_owned(),
    })
}

impl eframe::App for BrowserApp {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        #[cfg(target_os = "macos")]
        crate::macos::set_app_menu_title("AppBrowser");

        self.poll_open_urls(ui.ctx());
        self.poll_remote_job(ui.ctx());
        self.attach_lan_service();
        self.webview_requests.clear();

        let webview_allowed = self
            .granted
            .iter()
            .any(|permission| permission == capabilities::WEBVIEW);
        let loading = self.remote_job.is_some();
        let mut home_action = view::HomeAction::default();
        let mut permission_action = view::PermissionReviewAction::None;
        let mut appearance_action: Option<view::AppearanceAction> = None;
        let themed = matches!(&self.state, BrowserState::App(app) if app.formats.is_themed());
        let inline_appearance = matches!(&self.state, BrowserState::App(app) if view::has_inline_appearance(&app.layout));
        let mut theme_mode = if ui.ctx().theme() == eframe::egui::Theme::Dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        if themed {
            if !self.system_fonts_installed {
                view::install_system_fonts(ui.ctx());
                self.system_fonts_installed = true;
            }
            ui.ctx().set_theme(self.theme_preference);
            theme_mode = if ui.ctx().theme() == eframe::egui::Theme::Dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };
            if !inline_appearance
                && view::draw_theme_bar(
                    ui,
                    &mut self.theme_preference,
                    theme_mode,
                    &mut self.high_contrast,
                )
            {
                ui.ctx().set_theme(self.theme_preference);
                theme_mode = if ui.ctx().theme() == eframe::egui::Theme::Dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                };
                if let BrowserState::App(app) = &self.state {
                    let app_id = app.manifest.id.clone();
                    let app_has_hint = app.manifest.theme_hint.is_some();
                    match theme_preference_key(self.theme_preference) {
                        Some(key) => {
                            self.theme_preferences.insert(app_id, key.to_owned());
                        }
                        None if app_has_hint => {
                            self.theme_preferences.insert(app_id, "system".to_owned());
                        }
                        None => {
                            self.theme_preferences.remove(&app_id);
                        }
                    }
                    if let Err(error) = theme_prefs::save(&self.theme_preferences) {
                        eprintln!("apex-appbrowser: could not save theme preference: {error:#}");
                    }
                }
                if let Err(error) = theme_prefs::save_high_contrast(self.high_contrast) {
                    eprintln!("apex-appbrowser: could not save high contrast: {error:#}");
                }
                ui.ctx().request_repaint();
            }
        }
        match &mut self.state {
            BrowserState::App(app) => {
                if ui.input(|input| input.key_pressed(eframe::egui::Key::Escape))
                    && app.runtime.has_action("back")
                    && let Err(error) = app.runtime.perform("back")
                {
                    eprintln!("apex-appbrowser: could not run back action: {error:#}");
                }
                match lan::sync(&mut app.runtime) {
                    Ok(true) => ui.ctx().request_repaint(),
                    Ok(false) => {}
                    Err(error) => eprintln!("apex-appbrowser: LAN state sync failed: {error:#}"),
                }
                let drawn = view::draw(
                    ui,
                    &app.layout,
                    &app.formats,
                    &mut app.runtime,
                    &view::ViewDrawOptions {
                        theme_mode,
                        high_contrast: self.high_contrast,
                        theme_preference: self.theme_preference,
                        app_id: &app.manifest.id,
                        webview_allowed,
                    },
                );
                appearance_action = drawn.appearance_action;
                self.webview_requests = drawn.webviews;
            }
            BrowserState::Home(home) => {
                home_action = view::draw_home(
                    ui,
                    &mut home.address,
                    home.notice.as_deref(),
                    loading,
                    &self.recent_apps,
                );
            }
            BrowserState::PermissionReview(review) => {
                let manifest = &review.app.manifest;
                let mut permission_ui = view::PermissionReviewUi {
                    app_name: &manifest.name,
                    app_id: &manifest.id,
                    app_version: &manifest.version,
                    source: &review.source,
                    icon: review.app.icon.as_ref(),
                    permissions: &manifest.permissions,
                    choices: &mut review.choices,
                    installed: review.installed,
                    install_message: review
                        .install_message
                        .as_ref()
                        .map(|message| message.text.as_str()),
                    install_error: review
                        .install_message
                        .as_ref()
                        .is_some_and(|message| message.error),
                };
                permission_action = view::draw_permission_review(ui, &mut permission_ui);
            }
        }
        if let Some(action) = appearance_action {
            match action {
                view::AppearanceAction::SetTheme(preference) => {
                    self.theme_preference = preference;
                    ui.ctx().set_theme(preference);
                }
                view::AppearanceAction::ToggleContrast => {
                    self.high_contrast = !self.high_contrast;
                }
            }
            if let BrowserState::App(app) = &self.state {
                let app_id = app.manifest.id.clone();
                let app_has_hint = app.manifest.theme_hint.is_some();
                match theme_preference_key(self.theme_preference) {
                    Some(key) => {
                        self.theme_preferences.insert(app_id, key.to_owned());
                    }
                    None if app_has_hint => {
                        self.theme_preferences.insert(app_id, "system".to_owned());
                    }
                    None => {
                        self.theme_preferences.remove(&app_id);
                    }
                }
                if let Err(error) = theme_prefs::save(&self.theme_preferences) {
                    eprintln!("apex-appbrowser: could not save theme preference: {error:#}");
                }
            }
            if let Err(error) = theme_prefs::save_high_contrast(self.high_contrast) {
                eprintln!("apex-appbrowser: could not save high contrast: {error:#}");
            }
            ui.ctx().request_repaint();
        }
        if home_action.submitted {
            self.open_home_address(ui.ctx());
        } else if let Some(app_id) = home_action.gallery_app_id {
            if let Some(path) = apex_core::install::installed_path(&app_id) {
                self.open_recent(&path, ui.ctx());
            } else if let Some(url) = home_action.open_remote {
                if let BrowserState::Home(home) = &mut self.state {
                    home.address = url;
                }
                self.open_home_address(ui.ctx());
            }
        }
        if home_action.clear_recents {
            if let Err(error) = recents::clear(&self.recent_apps) {
                eprintln!("apex-appbrowser: could not clear recent apps: {error:#}");
            }
            self.recent_apps.clear();
        }
        if let Some(source) = home_action.open_recent {
            self.open_recent(&source, ui.ctx());
        }
        match permission_action {
            view::PermissionReviewAction::None => {}
            view::PermissionReviewAction::Open => self.confirm_permission_review(ui.ctx()),
            view::PermissionReviewAction::Install => self.install_permission_review(ui.ctx()),
            view::PermissionReviewAction::Cancel => self.cancel_permission_review(ui.ctx()),
        }

        self.persist_todo();

        // An egui Area starts with a hidden sizing pass. Ask for the follow-up
        // frames it needs even though this otherwise-static app requests none.
        if self.initial_repaints > 0 {
            ui.ctx().request_repaint();
            self.initial_repaints -= 1;
        }
    }

    fn output_hook(&mut self, _ctx: &eframe::egui::Context, output: &mut eframe::egui::FullOutput) {
        self.webview_host.sync(
            &output.platform_output.embedded_views,
            &self.webview_requests,
        );
    }
}

fn usage() -> &'static str {
    "Usage: apex-appbrowser [--version] [path-to.apx | file:///absolute/path.apx | https://... | app://...]\n\n\
     --version prints the AppBrowser host version.\n\
     With no input, opens the AppBrowser home window with the prototype address bar.\n\
     A local APX opens in App mode; https:// and app:// addresses fetch a remote APX.\n\
     In this prototype app://host/path is a visible alias for https://host/path.\n\
     Apps are reviewed for requested permissions before opening. App Info and\n\
     installation are not implemented yet."
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hinted_manifest() -> Manifest {
        Manifest::parse(
            br##"{
                "schema":"apx-proto-1",
                "id":"net.kuyawa.test",
                "name":"Theme Hint Test",
                "version":"0.1.0",
                "window":{"title":"Theme Hint Test","width":640,"height":480},
                "entry":{"layout":"layout.apl","format":"format.apf"},
                "themeHint":"dark"
            }"##,
        )
        .unwrap()
    }

    #[test]
    fn theme_hint_precedence_keeps_the_host_override_in_control() {
        let manifest = hinted_manifest();
        let empty = HashMap::new();
        assert_eq!(
            theme_preference_for_manifest(&manifest, &empty),
            eframe::egui::ThemePreference::Dark
        );

        let light = HashMap::from([(manifest.id.clone(), "light".to_owned())]);
        assert_eq!(
            theme_preference_for_manifest(&manifest, &light),
            eframe::egui::ThemePreference::Light
        );

        let explicit_system = HashMap::from([(manifest.id.clone(), "system".to_owned())]);
        assert_eq!(
            theme_preference_for_manifest(&manifest, &explicit_system),
            eframe::egui::ThemePreference::System
        );
    }
}
