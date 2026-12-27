use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use apex_appbrowser::apx::{self, LoadedApp};
use apex_appbrowser::view;

const HOME_TITLE: &str = "AppBrowser";
const HOME_WIDTH: u32 = 720;
const HOME_HEIGHT: u32 = 440;
const HOME_APP_ID: &str = "dev.apex.appbrowser";

fn main() {
    if let Err(error) = run() {
        eprintln!("apex-appbrowser: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    #[cfg(target_os = "macos")]
    apex_appbrowser::macos::set_process_name("AppBrowser");

    let inputs = command_line_inputs()?;
    if inputs
        .iter()
        .any(|input| matches!(input.as_str(), "--help" | "-h"))
    {
        println!("{}", usage());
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
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(startup.title.as_str())
            .with_app_id(startup.app_id.as_str())
            .with_inner_size([startup.width as f32, startup.height as f32]),
        ..Default::default()
    };

    let app_creator: eframe::AppCreator<'_> = Box::new(move |_creation_context| {
        #[cfg(target_os = "macos")]
        apex_appbrowser::macos::install_open_delegate().map_err(
            |error| -> Box<dyn std::error::Error + Send + Sync> {
                format!("could not install the macOS open-URL handler: {error:#}").into()
            },
        )?;

        Ok(Box::new(BrowserApp {
            state: initial_state,
            initial_repaints: 2,
            children: Vec::new(),
        }))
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
        if argument.starts_with('-') && !matches!(argument.as_str(), "--help" | "-h") {
            bail!("unknown option `{argument}`");
        }
        inputs.push(argument);
    }
    Ok(inputs)
}

enum BrowserState {
    App(Box<LoadedApp>),
    Home { notice: Option<String> },
}

impl BrowserState {
    fn home() -> Self {
        Self::Home { notice: None }
    }

    fn from_input(input: &str) -> Self {
        match parse_open_input(input) {
            Ok(OpenInput::Local(path)) => match apx::load_path(&path) {
                Ok(app) => Self::App(Box::new(app)),
                Err(error) => Self::Home {
                    notice: Some(format!(
                        "Could not open this APX package:\n\n{input}\n\n{error:#}"
                    )),
                },
            },
            Ok(OpenInput::AppUrl(url)) => Self::Home {
                notice: Some(format!(
                    "app:// is registered with macOS, but remote app loading is not implemented in this local-only build.\n\n{url}"
                )),
            },
            Err(error) => Self::Home {
                notice: Some(format!(
                    "Could not open this input:\n\n{input}\n\n{error:#}"
                )),
            },
        }
    }
}

enum OpenInput {
    Local(PathBuf),
    AppUrl(String),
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
            "app" => Ok(OpenInput::AppUrl(input.to_owned())),
            scheme => bail!(
                "unsupported URL scheme `{scheme}`; this AppBrowser opens local paths, file:// URLs, and registered app:// URLs"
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
        BrowserState::Home { .. } => ViewportSpec {
            title: HOME_TITLE.to_owned(),
            width: HOME_WIDTH,
            height: HOME_HEIGHT,
            app_id: HOME_APP_ID.to_owned(),
        },
    }
}

struct BrowserApp {
    state: BrowserState,
    initial_repaints: u8,
    /// App windows opened from this browser process run as independent
    /// AppBrowser worker processes. Keep the handles so we can reap exits.
    children: Vec<std::process::Child>,
}

impl BrowserApp {
    fn apply_state(&mut self, state: BrowserState, ctx: &eframe::egui::Context) {
        let viewport = viewport_for(&state);
        ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Title(viewport.title));
        ctx.send_viewport_cmd(eframe::egui::ViewportCommand::InnerSize(
            eframe::egui::vec2(viewport.width as f32, viewport.height as f32),
        ));
        self.state = state;
        self.initial_repaints = 2;
        ctx.request_repaint();
    }

    fn poll_open_urls(&mut self, ctx: &eframe::egui::Context) {
        #[cfg(target_os = "macos")]
        {
            let urls = apex_appbrowser::macos::take_open_urls();
            for url in urls {
                self.handle_open_input(&url, ctx);
            }
            let reopen_requests = apex_appbrowser::macos::take_reopen_requests();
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
        apex_appbrowser::macos::set_app_menu_title("AppBrowser");

        self.poll_open_urls(ui.ctx());

        match &mut self.state {
            BrowserState::App(app) => {
                view::draw(ui, &app.layout, &app.formats, &mut app.runtime);
            }
            BrowserState::Home { notice } => {
                view::draw_home(ui, notice.as_deref());
            }
        }

        // An egui Area starts with a hidden sizing pass. Ask for the follow-up
        // frames it needs even though this otherwise-static app requests none.
        if self.initial_repaints > 0 {
            ui.ctx().request_repaint();
            self.initial_repaints -= 1;
        }
    }
}

fn usage() -> &'static str {
    "Usage: apex-appbrowser [path-to.apx | file:///absolute/path.apx | app://...]\n\n\
     With no input, opens the AppBrowser home window. A local APX opens in App mode.\n\
     app:// is registered with macOS in the AppBrowser.app bundle, but remote loading\n\
     is not implemented in this local-only build. Navigator, permissions, and App Info\n\
     are not implemented yet."
}
