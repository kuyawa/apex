use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use apex_appbrowser::apf::Formats;
use apex_appbrowser::apl::LayoutNode;
use apex_appbrowser::{apx, view};

fn main() {
    if let Err(error) = run() {
        eprintln!("apex-appbrowser: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let Some(input) = args.next() else {
        eprintln!("{}", usage());
        std::process::exit(2);
    };
    if matches!(input.as_str(), "--help" | "-h") {
        println!("{}", usage());
        return Ok(());
    }
    if args.next().is_some() {
        bail!("expected exactly one path or file:// URL");
    }

    let path = resolve_input(&input)?;
    let app = apx::load_path(&path)?;

    let title = app.manifest.window.title.clone();
    let app_id = app.manifest.id.clone();
    let width = app.manifest.window.width as f32;
    let height = app.manifest.window.height as f32;

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(title.as_str())
            .with_app_id(app_id)
            .with_inner_size([width, height]),
        ..Default::default()
    };

    let app_creator: eframe::AppCreator<'_> = Box::new(move |_creation_context| {
        Ok(Box::new(BrowserApp {
            layout: app.layout,
            formats: app.formats,
        }))
    });

    eframe::run_native(&title, options, app_creator)
        .map_err(|error| anyhow::anyhow!("could not start the AppBrowser window: {error}"))?;
    Ok(())
}

struct BrowserApp {
    layout: LayoutNode,
    formats: Formats,
}

impl eframe::App for BrowserApp {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        view::draw(ui, &self.layout, &self.formats);
    }
}

fn resolve_input(input: &str) -> Result<PathBuf> {
    if input.starts_with("file://") {
        let url = url::Url::parse(input).with_context(|| format!("invalid file URL: {input}"))?;
        return url
            .to_file_path()
            .map_err(|()| {
                anyhow::anyhow!(
                    "file:// URL must point to an absolute local path, for example file:///Users/.../hello.apx"
                )
            });
    }
    if input.contains("://") {
        bail!(
            "unsupported URL scheme; prototype 0 opens local paths and file:// URLs only (app:// is not implemented yet)"
        );
    }
    Ok(PathBuf::from(input))
}

fn usage() -> &'static str {
    "Usage: apex-appbrowser <path-to-apx | file:///absolute/path/to.apx>\n\n\
     Prototype 0 opens a local APX in App mode.\n\
     The Navigator, app:// addressing, permissions, and App Info are not implemented yet."
}
