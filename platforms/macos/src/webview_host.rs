use std::collections::{HashMap, HashSet};

use apex_core::view::WebViewSurface;
use eframe::egui;
use wry::dpi::{LogicalPosition, LogicalSize};
use wry::{NewWindowResponse, PermissionResponse, Rect, WebView, WebViewBuilder};

struct ManagedWebView {
    view: WebView,
    url: String,
    bounds: [f32; 4],
}

pub struct WebViewHost {
    window: eframe::EmbeddedViews,
    views: HashMap<egui::Id, ManagedWebView>,
    failed: HashMap<egui::Id, String>,
}

impl WebViewHost {
    pub fn new(window: eframe::EmbeddedViews) -> Self {
        Self {
            window,
            views: HashMap::new(),
            failed: HashMap::new(),
        }
    }

    pub fn sync(&mut self, outputs: &[egui::EmbeddedViewOutput], requests: &[WebViewSurface]) {
        let requested: HashMap<egui::Id, &str> = requests
            .iter()
            .map(|request| (request.id, request.url.as_str()))
            .collect();
        self.views.retain(|id, _| requested.contains_key(id));
        self.failed.retain(|id, _| requested.contains_key(id));

        let visible: HashSet<egui::Id> = outputs.iter().map(|output| output.id).collect();
        for (id, managed) in &mut self.views {
            if !visible.contains(id) {
                let _ = managed.view.set_visible(false);
            }
        }

        for output in outputs {
            let Some(url) = requested.get(&output.id) else {
                continue;
            };
            if output.visible.width() <= 0.0 || output.visible.height() <= 0.0 {
                if let Some(managed) = self.views.get_mut(&output.id) {
                    let _ = managed.view.set_visible(false);
                }
                continue;
            }
            let bounds = embedded_bounds(output.visible);
            if self
                .failed
                .get(&output.id)
                .is_some_and(|failed| failed == url)
            {
                continue;
            }

            if let Some(managed) = self.views.get_mut(&output.id) {
                if managed.url != *url {
                    match managed.view.load_url(url) {
                        Ok(()) => managed.url = (*url).to_owned(),
                        Err(error) => {
                            eprintln!("apex-appbrowser: could not load web view URL: {error:#}");
                            self.failed.insert(output.id, (*url).to_owned());
                        }
                    }
                }
                let next = bounds;
                if managed.bounds != next {
                    if let Err(error) = managed.view.set_bounds(to_wry_rect(next)) {
                        eprintln!("apex-appbrowser: could not position web view: {error:#}");
                    } else {
                        managed.bounds = next;
                    }
                }
                if let Err(error) = managed.view.set_visible(true) {
                    eprintln!("apex-appbrowser: could not show web view: {error:#}");
                }
                continue;
            }

            let builder = WebViewBuilder::new()
                .with_url(*url)
                .with_bounds(to_wry_rect(bounds))
                .with_incognito(true)
                .with_navigation_handler(|url| {
                    url::Url::parse(&url).is_ok_and(|url| url.scheme() == "https")
                })
                .with_permission_handler(|_| PermissionResponse::Deny)
                .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
                .with_download_started_handler(|_, _| false);
            match builder.build_as_child(&self.window) {
                Ok(view) => {
                    let _ = view.set_visible(true);
                    self.views.insert(
                        output.id,
                        ManagedWebView {
                            view,
                            url: (*url).to_owned(),
                            bounds,
                        },
                    );
                }
                Err(error) => {
                    eprintln!("apex-appbrowser: could not create web view: {error:#}");
                    self.failed.insert(output.id, (*url).to_owned());
                }
            }
        }
    }
}

fn embedded_bounds(rect: egui::Rect) -> [f32; 4] {
    [rect.min.x, rect.min.y, rect.width(), rect.height()]
}

fn to_wry_rect(bounds: [f32; 4]) -> Rect {
    Rect {
        position: LogicalPosition::new(bounds[0], bounds[1]).into(),
        size: LogicalSize::new(bounds[2], bounds[3]).into(),
    }
}
