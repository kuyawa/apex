use eframe::egui::{self, Color32};
use std::cell::RefCell;
use std::path::PathBuf;

use crate::apf::{ControlDensity, ControlRole, FormatDef, Formats, Palette, Rgb, ThemeMode};
use crate::apl::{LayoutKind, LayoutNode};
use crate::app_icon::AppIcon;
use crate::capabilities;
use crate::script::{Runtime, Value};

const DEFAULT_BACKGROUND: Rgb = Rgb {
    r: 0x10,
    g: 0x10,
    b: 0x16,
};
const DEFAULT_COLOR: Rgb = Rgb {
    r: 0xf5,
    g: 0xf5,
    b: 0xf5,
};
const DEFAULT_BUTTON_BACKGROUND: Rgb = Rgb {
    r: 0x1e,
    g: 0x29,
    b: 0x3b,
};
const DEFAULT_SIZE: u32 = 32;
const STACK_GAP: f32 = crate::geometry::SPACE_LG;
const ROW_GAP: f32 = crate::geometry::SPACE_MD;
const INPUT_WIDTH: f32 = 832.0;
const LIST_WIDTH: f32 = 504.0;
const LIST_ROW_HEIGHT: f32 = 32.0;
const LIST_MAX_HEIGHT: f32 = 160.0;
const ROW_HEIGHT: f32 = 42.0;
const THEMED_DEFAULT_SIZE: u32 = 16;
const THEMED_CONTROL_HEIGHT: f32 = crate::geometry::DESKTOP_CONTROL_HEIGHT;
/// Theme-geometry token: the corner radius shared by every themed control
/// surface (buttons, fields, selectable rows, chips). Cards stay at 12 and the
/// host chrome keeps its own shape.
const THEMED_CONTROL_RADIUS: u8 = crate::geometry::CONTROL_RADIUS;
/// Action buttons only: the 44px control baseline minus 2px on top and 2px
/// below. Toolbar choices and task-table buttons use their own measurements.
const THEMED_BUTTON_HEIGHT: f32 = crate::geometry::DESKTOP_ACTION_BUTTON_HEIGHT;
const THEMED_COMPACT_BUTTON_HEIGHT: f32 = 30.0;
/// Desktop viewport for the generic datatable (4 rows of 42pt).
const DESKTOP_DATATABLE_VIEWPORT_HEIGHT: f32 = 168.0;
/// Desktop task-table viewport: four 46pt rows plus three 7pt gaps.
const DESKTOP_TASK_TABLE_VIEWPORT_HEIGHT: f32 = 205.0;
/// Desktop thumbnail: 176x116 cover image with an 8pt gutter (five per row
/// at the 960px Gallery window).
const THUMBNAIL_WIDTH: f32 = 176.0;
const THUMBNAIL_HEIGHT: f32 = 116.0;
const THUMBNAIL_GAP: f32 = crate::geometry::SPACE_SM;

/// Everything the draw functions need to resolve semantic appearance.
#[derive(Clone, Copy)]
pub enum AppearanceAction {
    SetTheme(egui::ThemePreference),
    ToggleContrast,
}

struct ViewContext<'a> {
    formats: &'a Formats,
    palette: Palette,
    themed: bool,
    mode: ThemeMode,
    short_desktop_tables: bool,
    tall_image_preview: bool,
    theme_preference: egui::ThemePreference,
    high_contrast: bool,
    webview_allowed: bool,
    appearance_action: &'a RefCell<Option<AppearanceAction>>,
    webviews: &'a RefCell<Vec<WebViewSurface>>,
}

impl<'a> ViewContext<'a> {
    fn get(&self, name: &str) -> Option<&'a FormatDef> {
        self.formats.get(name)
    }

    fn token(&self, name: &str) -> Color32 {
        rgb(self
            .palette
            .get(name)
            .unwrap_or_else(|| panic!("built-in color token `{name}` is missing")))
    }

    fn text_color(&self, format: Option<&FormatDef>) -> Color32 {
        format
            .and_then(|format| format.text_color(&self.palette))
            .map(rgb)
            .unwrap_or_else(|| {
                if self.themed {
                    self.token("text")
                } else {
                    rgb(DEFAULT_COLOR)
                }
            })
    }

    fn background_color(&self, format: Option<&FormatDef>) -> Option<Color32> {
        format
            .and_then(|format| format.background_color(&self.palette))
            .map(rgb)
    }

    fn size(&self, format: Option<&FormatDef>) -> f32 {
        format
            .and_then(|format| format.size)
            .unwrap_or(if self.themed {
                THEMED_DEFAULT_SIZE
            } else {
                DEFAULT_SIZE
            }) as f32
    }
}

/// egui owns a few sub-widgets we have not rebuilt yet (checkboxes and the
/// generic selectable label). Point its palette at the same semantic tokens so
/// those controls do not fall back to stock theme colors.
fn themed_visuals(ctx: &ViewContext<'_>) -> egui::Visuals {
    let mut visuals = if ctx.mode == ThemeMode::Dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.override_text_color = Some(ctx.token("text"));
    visuals.weak_text_color = Some(ctx.token("text-muted"));
    visuals.weak_text_alpha = 1.0;
    visuals.hyperlink_color = ctx.token("accent-text");
    visuals.warn_fg_color = ctx.token("warning");
    visuals.error_fg_color = ctx.token("danger");
    visuals.faint_bg_color = ctx.token("surface-muted");
    visuals.extreme_bg_color = ctx.token("surface");
    visuals.text_edit_bg_color = Some(ctx.token("surface"));
    visuals.panel_fill = ctx.token("background");
    visuals.window_fill = ctx.token("surface");
    visuals.window_stroke = egui::Stroke::new(1.0, ctx.token("border"));
    visuals.selection.bg_fill = ctx.token("selection");
    visuals.selection.stroke = egui::Stroke::new(1.0, ctx.token("selection-text"));
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, ctx.token("text-muted"));
    visuals.widgets.noninteractive.bg_fill = ctx.token("background");
    visuals.widgets.noninteractive.weak_bg_fill = ctx.token("background");
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, ctx.token("border"));
    visuals.widgets.inactive.bg_fill = ctx.token("surface");
    visuals.widgets.inactive.weak_bg_fill = ctx.token("surface-muted");
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, ctx.token("text"));
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, ctx.token("border-strong"));
    visuals.widgets.hovered.bg_fill = ctx.token("surface-muted");
    visuals.widgets.hovered.weak_bg_fill = ctx.token("surface-muted");
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, ctx.token("text"));
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, ctx.token("border-strong"));
    visuals.widgets.active.bg_fill = ctx.token("selection");
    visuals.widgets.active.weak_bg_fill = ctx.token("selection");
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, ctx.token("selection-text"));
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, ctx.token("focus-ring"));
    visuals.widgets.open = visuals.widgets.active;
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = egui::CornerRadius::same(THEMED_CONTROL_RADIUS);
    }
    visuals
}

/// Use the platform's own sans-serif face for themed apps. egui's bundled font
/// is Ubuntu Light; the design baseline asks for the system face instead.
/// Weight 600 is selected per text item through the font's `wght` variation.
pub fn install_system_fonts(ctx: &egui::Context) {
    let candidates: &[&str] = if cfg!(target_os = "macos") {
        &[
            "/System/Library/Fonts/SFNS.ttf",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
        ]
    } else if cfg!(target_os = "windows") {
        &["C:/Windows/Fonts/segoeui.ttf", "C:/Windows/Fonts/arial.ttf"]
    } else {
        &[
            "/usr/share/fonts/truetype/inter/Inter[opsz,wght].ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        ]
    };
    let Some(bytes) = candidates.iter().find_map(|path| std::fs::read(path).ok()) else {
        return;
    };
    ctx.add_font(egui::FontInsert::new(
        "Apex System Sans",
        egui::FontData::from_owned(bytes),
        vec![egui::InsertFontFamily {
            family: egui::FontFamily::Proportional,
            priority: egui::FontPriority::Highest,
        }],
    ));
}

/// Drop an in-progress Canvas session when AppBrowser loads another state.
pub fn reset_canvas_session() {
    if let Ok(mut session) = CANVAS_READY.lock() {
        *session = CanvasSessionState::default();
    }
    crate::canvas::reset();
}

/// Render the prototype scene through eframe/egui.
///
/// egui is only the temporary drawing backend. AppView owns the scene semantics
/// (nodes, bindings, actions, and format references) and the egui calls sit
/// behind this module.
pub struct ViewDrawOptions<'a> {
    pub theme_mode: ThemeMode,
    pub high_contrast: bool,
    pub theme_preference: egui::ThemePreference,
    pub app_id: &'a str,
    pub webview_allowed: bool,
}

/// A native web surface rectangle requested by the AppView for this frame.
#[derive(Debug, Clone)]
pub struct WebViewSurface {
    pub id: egui::Id,
    pub url: String,
}

pub struct ViewDrawOutput {
    pub appearance_action: Option<AppearanceAction>,
    pub webviews: Vec<WebViewSurface>,
}

pub fn draw(
    ui: &mut egui::Ui,
    layout: &LayoutNode,
    formats: &Formats,
    runtime: &mut Runtime,
    options: &ViewDrawOptions<'_>,
) -> ViewDrawOutput {
    let appearance_action = RefCell::new(None);
    let webviews = RefCell::new(Vec::new());
    let ctx = ViewContext {
        formats,
        palette: formats.palette_with_contrast(options.theme_mode, options.high_contrast),
        themed: formats.is_themed(),
        mode: options.theme_mode,
        short_desktop_tables: matches!(
            options.app_id,
            "net.kuyawa.controlsheet" | "net.kuyawa.themelab"
        ),
        tall_image_preview: options.app_id == "net.kuyawa.themelab",
        theme_preference: options.theme_preference,
        high_contrast: options.high_contrast,
        webview_allowed: options.webview_allowed,
        appearance_action: &appearance_action,
        webviews: &webviews,
    };
    if ctx.themed {
        ui.style_mut().visuals = themed_visuals(&ctx);
    }
    let background = layout
        .format
        .as_deref()
        .and_then(|name| ctx.get(name))
        .and_then(|format| ctx.background_color(Some(format)))
        .unwrap_or_else(|| {
            if ctx.themed {
                ctx.token("background")
            } else {
                rgb(DEFAULT_BACKGROUND)
            }
        });

    egui::CentralPanel::no_frame()
        .frame(egui::Frame::NONE.fill(background))
        .show(ui, |ui| {
            if layout
                .children
                .iter()
                .any(|child| child.kind == LayoutKind::Scene)
            {
                if let Some(scene) = active_scene(layout, runtime) {
                    draw_node(ui, scene, &ctx, runtime);
                } else {
                    ui.label("No active scene");
                }
            } else {
                draw_children(ui, &layout.children, &ctx, runtime);
            }
        });
    drop(ctx);
    ViewDrawOutput {
        appearance_action: appearance_action.into_inner(),
        webviews: webviews.into_inner(),
    }
}

/// True when an app has opted into host-drawn appearance controls in its own
/// layout. Such apps hide the separate Appearance bar.
pub fn has_inline_appearance(layout: &LayoutNode) -> bool {
    layout.kind == LayoutKind::Appearance || layout.children.iter().any(has_inline_appearance)
}

#[derive(Clone, Copy)]
enum AppearanceIcon {
    Sun,
    Moon,
    System,
    Contrast(bool),
}

fn appearance_icon(
    ui: &mut egui::Ui,
    icon: AppearanceIcon,
    label: &str,
    active: bool,
    ctx: &ViewContext<'_>,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::click());
    let hovered = response.hovered();
    let fill = if active {
        ctx.token("accent-subtle")
    } else if hovered {
        ctx.token("surface-muted")
    } else {
        ctx.token("surface-raised")
    };
    let color = if active {
        ctx.token("accent-text")
    } else {
        ctx.token("text")
    };
    let painter = ui.painter();
    painter.rect_filled(rect, egui::CornerRadius::same(12), fill);
    painter.rect_stroke(
        rect,
        egui::CornerRadius::same(12),
        egui::Stroke::new(1.0, ctx.token("border")),
        egui::StrokeKind::Inside,
    );
    let center = rect.center();
    let ink = egui::Stroke::new(1.6, color);
    match icon {
        AppearanceIcon::Sun => {
            for index in 0..8 {
                let angle = index as f32 * std::f32::consts::PI / 4.0;
                let direction = egui::vec2(angle.cos(), angle.sin());
                painter.line_segment([center + direction * 6.7, center + direction * 8.5], ink);
            }
            painter.circle_stroke(center, 4.4, ink);
        }
        AppearanceIcon::Moon => {
            painter.circle_filled(center + egui::vec2(-0.5, -0.2), 6.6, color);
            painter.circle_filled(center + egui::vec2(2.7, -2.5), 5.9, fill);
        }
        AppearanceIcon::System => {
            let screen = egui::Rect::from_center_size(
                center + egui::vec2(0.0, -1.5),
                egui::vec2(15.0, 10.0),
            );
            painter.rect_stroke(
                screen,
                egui::CornerRadius::same(2),
                ink,
                egui::StrokeKind::Inside,
            );
            painter.line_segment(
                [center + egui::vec2(0.0, 3.5), center + egui::vec2(0.0, 5.5)],
                ink,
            );
            painter.line_segment(
                [
                    center + egui::vec2(-4.0, 6.0),
                    center + egui::vec2(4.0, 6.0),
                ],
                ink,
            );
        }
        AppearanceIcon::Contrast(on) => {
            let radius = 5.7;
            painter.circle_stroke(center, radius, ink);
            if on {
                let mut points = vec![center];
                for index in 0..=20 {
                    let angle =
                        -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * index as f32 / 20.0;
                    points.push(center + egui::vec2(angle.cos(), angle.sin()) * radius);
                }
                painter.add(egui::Shape::convex_polygon(
                    points,
                    color,
                    egui::Stroke::NONE,
                ));
            } else {
                painter.line_segment(
                    [
                        center - egui::vec2(0.0, radius),
                        center + egui::vec2(0.0, radius),
                    ],
                    egui::Stroke::new(1.0, color),
                );
            }
        }
    }
    let response = response.on_hover_text(label);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, label));
    response.clicked()
}

fn theme_preference_label(value: egui::ThemePreference) -> &'static str {
    match value {
        egui::ThemePreference::System => "System",
        egui::ThemePreference::Light => "Light",
        egui::ThemePreference::Dark => "Dark",
    }
}

fn draw_appearance(ui: &mut egui::Ui, ctx: &ViewContext<'_>) {
    if !ctx.themed {
        return;
    }
    let preference = ctx.theme_preference;
    let next = match preference {
        egui::ThemePreference::System => egui::ThemePreference::Light,
        egui::ThemePreference::Light => egui::ThemePreference::Dark,
        egui::ThemePreference::Dark => egui::ThemePreference::System,
    };
    let icon = match preference {
        egui::ThemePreference::System => AppearanceIcon::System,
        egui::ThemePreference::Light => AppearanceIcon::Sun,
        egui::ThemePreference::Dark => AppearanceIcon::Moon,
    };
    let theme_hover = format!(
        "Theme: {} · click for {}",
        theme_preference_label(preference),
        theme_preference_label(next)
    );
    let contrast_hover = if ctx.high_contrast {
        "High contrast: on · click to turn off"
    } else {
        "High contrast: off · click to turn on"
    };
    let (theme_clicked, contrast_clicked) = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            // This slot lives in a right-to-left Sides UI: the first widget
            // is placed nearest the edge. Draw contrast first so theme reads
            // first when scanning left to right.
            let contrast_clicked = appearance_icon(
                ui,
                AppearanceIcon::Contrast(ctx.high_contrast),
                contrast_hover,
                ctx.high_contrast,
                ctx,
            );
            let theme_clicked = appearance_icon(ui, icon, &theme_hover, false, ctx);
            (theme_clicked, contrast_clicked)
        })
        .inner;
    if theme_clicked {
        *ctx.appearance_action.borrow_mut() = Some(AppearanceAction::SetTheme(next));
    } else if contrast_clicked {
        *ctx.appearance_action.borrow_mut() = Some(AppearanceAction::ToggleContrast);
    }
}

fn theme_choice(ui: &mut egui::Ui, label: &str, palette: &Palette, selected: bool) -> bool {
    let token = |name: &str| {
        rgb(palette
            .get(name)
            .unwrap_or_else(|| panic!("built-in color token `{name}` is missing")))
    };
    let font = egui::FontId::proportional(13.0);
    let probe = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), token("text"));
    let width = (probe.size().x + 22.0).max(68.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 30.0), egui::Sense::click());
    let hovered = response.hovered();
    let fill = if selected {
        token("accent-subtle")
    } else if hovered {
        token("surface-muted")
    } else {
        Color32::TRANSPARENT
    };
    let text_color = if selected {
        token("accent-text")
    } else {
        token("text-muted")
    };
    let painter = ui.painter();
    if fill != Color32::TRANSPARENT {
        painter.rect_filled(rect, egui::CornerRadius::same(THEMED_CONTROL_RADIUS), fill);
    }
    let galley = painter.layout_no_wrap(label.to_owned(), font, text_color);
    painter.galley(rect.center() - galley.size() * 0.5, galley, text_color);
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            egui::CornerRadius::same(THEMED_CONTROL_RADIUS + 2),
            egui::Stroke::new(2.0, token("focus-ring")),
            egui::StrokeKind::Outside,
        );
    }
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::accesskit::Role::RadioButton, true, selected, label)
    });
    response.clicked()
}

/// Host-owned appearance switch for token-aware apps. It changes the active
/// palette without touching app runtime state.
pub fn draw_theme_bar(
    ui: &mut egui::Ui,
    preference: &mut egui::ThemePreference,
    mode: ThemeMode,
    high_contrast: &mut bool,
) -> bool {
    let palette = Palette::builtin_with_contrast(mode, *high_contrast);
    let token = |name: &str| {
        rgb(palette
            .get(name)
            .unwrap_or_else(|| panic!("built-in color token `{name}` is missing")))
    };
    let mut changed = false;
    egui::Panel::top("apex-appearance")
        .frame(
            egui::Frame::NONE
                .fill(token("surface"))
                .inner_margin(egui::Margin::symmetric(24, 6)),
        )
        .show_separator_line(false)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_centered(|ui| {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new("APPEARANCE")
                            .size(12.0)
                            .color(token("text-muted")),
                    )
                    .selectable(false),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for (option, label) in [
                        (egui::ThemePreference::Dark, "Dark"),
                        (egui::ThemePreference::Light, "Light"),
                        (egui::ThemePreference::System, "System"),
                    ] {
                        if theme_choice(ui, label, &palette, *preference == option) {
                            *preference = option;
                            changed = true;
                        }
                    }
                    if theme_choice(ui, "High contrast", &palette, *high_contrast) {
                        *high_contrast = !*high_contrast;
                        changed = true;
                    }
                });
            });
            let rect = ui.min_rect();
            ui.painter().hline(
                rect.x_range(),
                rect.bottom(),
                egui::Stroke::new(1.0, token("border")),
            );
        });
    changed
}

/// The first named child scene whose `when` bool is true.
pub fn active_scene<'a>(layout: &'a LayoutNode, runtime: &Runtime) -> Option<&'a LayoutNode> {
    layout.children.iter().find(|child| {
        child.kind == LayoutKind::Scene
            && child
                .when
                .as_deref()
                .is_none_or(|name| matches!(runtime.value(name), Some(Value::Bool(true))))
    })
}

/// AppBrowser's host-owned Navigator surface.
///
/// This is not an APX app or built from APL yet. The address bar is the
/// prototype Navigator: `app://host/path` is visibly rewritten to HTTPS for
#[derive(Default)]
pub struct HomeAction {
    pub submitted: bool,
    pub open_recent: Option<PathBuf>,
    pub open_remote: Option<String>,
    pub gallery_app_id: Option<String>,
    pub clear_recents: bool,
}

/// the request.
pub fn draw_home(
    ui: &mut egui::Ui,
    address: &mut String,
    notice: Option<&str>,
    loading: bool,
    recent_apps: &[crate::recents::RecentApp],
) -> HomeAction {
    const BACKGROUND: Color32 = Color32::from_rgb(0x0b, 0x12, 0x20);
    const TEXT: Color32 = Color32::from_rgb(0xf8, 0xfa, 0xfc);
    const MUTED: Color32 = Color32::from_rgb(0x94, 0xa3, 0xb8);
    const PANEL: Color32 = Color32::from_rgb(0x11, 0x1c, 0x2e);
    const ACCENT: Color32 = Color32::from_rgb(0x60, 0xa5, 0xfa);
    const PRIMARY: Color32 = Color32::from_rgb(0x25, 0x63, 0xeb);
    const BUTTON_TEXT: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
    const WARNING: Color32 = Color32::from_rgb(0xfd, 0xe6, 0x8a);
    const BAR_WIDTH: f32 = 620.0;
    const FIELD_WIDTH: f32 = 532.0;
    const GO_WIDTH: f32 = 76.0;

    let mut action = HomeAction::default();
    let host_version = env!("CARGO_PKG_VERSION");
    egui::CentralPanel::no_frame()
        .frame(egui::Frame::NONE.fill(BACKGROUND))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("apex-home-gallery-scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(40.0);
                        ui.label(egui::RichText::new("AppBrowser").size(44.0).color(TEXT));
                        ui.add_space(26.0);
                        ui.allocate_ui_with_layout(
                            egui::vec2(BAR_WIDTH, 44.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.spacing_mut().item_spacing.x = 12.0;
                                let field = ui.add(
                                    egui::TextEdit::singleline(address)
                                        .id(egui::Id::unique("apex-home-address"))
                                        .hint_text("kuyawa.net/apex/todo")
                                        .font(egui::FontId::proportional(18.0))
                                        .text_color(TEXT)
                                        .background_color(PANEL)
                                        .desired_width(FIELD_WIDTH)
                                        .min_size(egui::vec2(FIELD_WIDTH, 44.0))
                                        .margin(egui::Margin::symmetric(12, 8)),
                                );
                                if !loading
                                    && address.is_empty()
                                    && ui.memory(|memory| memory.focused().is_none())
                                {
                                    field.request_focus();
                                }
                                let entered = field.lost_focus()
                                    && ui.input(|input| input.key_pressed(egui::Key::Enter));
                                if entered {
                                    field.request_focus();
                                }
                                let go = ui.add_enabled(
                                    !loading,
                                    egui::Button::new(
                                        egui::RichText::new("Go").size(18.0).color(BUTTON_TEXT),
                                    )
                                    .fill(PRIMARY)
                                    .corner_radius(10)
                                    .min_size(egui::vec2(GO_WIDTH, 44.0)),
                                );
                                action.submitted = entered || go.clicked();
                            },
                        );

                        ui.add_space(20.0);
                        draw_home_gallery(ui, &mut action);
                        if !recent_apps.is_empty() {
                            ui.add_space(20.0);
                            draw_home_recents(ui, recent_apps, &mut action);
                        }
                        ui.add_space(4.0);

                        if loading {
                            ui.add_space(14.0);
                            ui.label(
                                egui::RichText::new("Fetching package...")
                                    .size(14.0)
                                    .color(ACCENT),
                            );
                        }

                        if let Some(notice) = notice {
                            ui.add_space(16.0);
                            let panel = egui::Frame::NONE
                                .fill(PANEL)
                                .corner_radius(12)
                                .inner_margin(egui::Margin::same(18));
                            panel.show(ui, |ui| {
                                ui.set_max_width(610.0);
                                ui.label(egui::RichText::new(notice).size(16.0).color(WARNING));
                            });
                        }

                        ui.add_space(20.0);
                        ui.label(
                            egui::RichText::new("Or open a local .apx file from Finder.")
                                .size(15.0)
                                .color(MUTED),
                        );
                        ui.add_space(18.0);
                        ui.label(
                            egui::RichText::new(format!(
                                "AppBrowser.app · APEX prototype · v{host_version}"
                            ))
                            .size(13.0)
                            .color(MUTED),
                        );
                    });
                });
        });
    action
}

const HOME_RECENT_TILE_WIDTH: f32 = 148.0;
const HOME_RECENT_TILE_HEIGHT: f32 = 126.0;

fn draw_home_gallery(ui: &mut egui::Ui, action: &mut HomeAction) {
    const MUTED: Color32 = Color32::from_rgb(0x94, 0xa3, 0xb8);

    ui.label(egui::RichText::new("APP GALLERY").size(13.0).color(MUTED));
    for row in crate::app_catalog::apps().chunks(4) {
        ui.add_space(7.0);
        ui.allocate_ui_with_layout(
            egui::vec2(HOME_RECENT_TILE_WIDTH * 4.0 + 48.0, HOME_RECENT_TILE_HEIGHT),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                for app in row {
                    draw_home_gallery_tile(ui, app, action);
                }
                for _ in row.len()..4 {
                    let _ = ui.allocate_ui_with_layout(
                        egui::vec2(HOME_RECENT_TILE_WIDTH, HOME_RECENT_TILE_HEIGHT),
                        egui::Layout::top_down(egui::Align::Center),
                        |_ui| {},
                    );
                }
            },
        );
    }
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(
            "Tap an app to load it from kuyawa.net. Install from App Review to keep it.",
        )
        .size(12.0)
        .color(MUTED),
    );
}

fn draw_home_gallery_tile(
    ui: &mut egui::Ui,
    app: &crate::app_catalog::CatalogApp,
    action: &mut HomeAction,
) {
    const TEXT: Color32 = Color32::from_rgb(0xf8, 0xfa, 0xfc);
    const MUTED: Color32 = Color32::from_rgb(0x94, 0xa3, 0xb8);
    const ACCENT: Color32 = Color32::from_rgb(0x60, 0xa5, 0xfa);

    let inner = ui.allocate_ui_with_layout(
        egui::vec2(HOME_RECENT_TILE_WIDTH, HOME_RECENT_TILE_HEIGHT),
        egui::Layout::top_down(egui::Align::Center),
        |ui| {
            ui.set_min_size(egui::vec2(HOME_RECENT_TILE_WIDTH, HOME_RECENT_TILE_HEIGHT));
            ui.vertical_centered(|ui| {
                if let Some(icon) = &app.icon {
                    let image = egui::ColorImage::from_rgba_unmultiplied(
                        [icon.width() as usize, icon.height() as usize],
                        icon.rgba(),
                    );
                    let texture = ui.ctx().load_texture(
                        format!("apex-gallery-icon:{}", app.slug),
                        image,
                        egui::TextureOptions::LINEAR,
                    );
                    ui.add(
                        egui::Image::new((texture.id(), egui::vec2(64.0, 64.0))).corner_radius(14),
                    );
                } else {
                    let initial = app
                        .name
                        .chars()
                        .find(|character| character.is_alphanumeric())
                        .unwrap_or('?')
                        .to_uppercase()
                        .collect::<String>();
                    ui.add_space(12.0);
                    ui.add(
                        egui::Label::new(egui::RichText::new(initial).size(28.0).color(ACCENT))
                            .selectable(false),
                    );
                }
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(egui::RichText::new(&app.name).size(13.0).color(TEXT))
                        .selectable(false),
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!("v{}", app.version))
                            .size(11.0)
                            .color(MUTED),
                    )
                    .selectable(false),
                );
            });
        },
    );
    let response = inner.response.interact(egui::Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if response.clicked() {
        action.open_remote = Some(app.url.clone());
        action.gallery_app_id = Some(app.app_id.clone());
    }
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::accesskit::Role::Button,
            true,
            format!("{} — load from kuyawa.net", app.name),
        )
    });
}

fn draw_home_recents(
    ui: &mut egui::Ui,
    recent_apps: &[crate::recents::RecentApp],
    action: &mut HomeAction,
) {
    const MUTED: Color32 = Color32::from_rgb(0x94, 0xa3, 0xb8);
    const ACCENT: Color32 = Color32::from_rgb(0x60, 0xa5, 0xfa);

    ui.label(egui::RichText::new("RECENT APPS").size(13.0).color(MUTED));
    if recent_apps.is_empty() {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Apps you open appear here for one-tap access.")
                .size(14.0)
                .color(MUTED),
        );
        return;
    }
    for row in recent_apps.chunks(3) {
        ui.add_space(7.0);
        ui.allocate_ui_with_layout(
            egui::vec2(HOME_RECENT_TILE_WIDTH * 3.0 + 32.0, HOME_RECENT_TILE_HEIGHT),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                for entry in row {
                    draw_home_recent_tile(ui, entry, &mut action.open_recent);
                }
                for _ in row.len()..3 {
                    let _ = ui.allocate_ui_with_layout(
                        egui::vec2(HOME_RECENT_TILE_WIDTH, HOME_RECENT_TILE_HEIGHT),
                        egui::Layout::top_down(egui::Align::Center),
                        |_ui| {},
                    );
                }
            },
        );
    }
    ui.add_space(8.0);
    if ui
        .link(
            egui::RichText::new("Clear recent apps")
                .size(13.0)
                .color(ACCENT),
        )
        .clicked()
    {
        action.clear_recents = true;
    }
}

fn draw_home_recent_tile(
    ui: &mut egui::Ui,
    entry: &crate::recents::RecentApp,
    open_recent: &mut Option<PathBuf>,
) {
    const TEXT: Color32 = Color32::from_rgb(0xf8, 0xfa, 0xfc);
    const MUTED: Color32 = Color32::from_rgb(0x94, 0xa3, 0xb8);
    const ACCENT: Color32 = Color32::from_rgb(0x60, 0xa5, 0xfa);

    let inner = ui.allocate_ui_with_layout(
        egui::vec2(HOME_RECENT_TILE_WIDTH, HOME_RECENT_TILE_HEIGHT),
        egui::Layout::top_down(egui::Align::Center),
        |ui| {
            ui.set_min_size(egui::vec2(HOME_RECENT_TILE_WIDTH, HOME_RECENT_TILE_HEIGHT));
            ui.vertical_centered(|ui| {
                if let Some(icon) = &entry.icon {
                    let image = egui::ColorImage::from_rgba_unmultiplied(
                        [icon.width() as usize, icon.height() as usize],
                        icon.rgba(),
                    );
                    let texture = ui.ctx().load_texture(
                        format!("apex-app-icon:{}", entry.app_id),
                        image,
                        egui::TextureOptions::LINEAR,
                    );
                    ui.add(
                        egui::Image::new((texture.id(), egui::vec2(64.0, 64.0))).corner_radius(14),
                    );
                } else {
                    let initial = entry
                        .name
                        .chars()
                        .find(|character| character.is_alphanumeric())
                        .unwrap_or('?')
                        .to_uppercase()
                        .collect::<String>();
                    ui.add_space(12.0);
                    ui.add(
                        egui::Label::new(egui::RichText::new(initial).size(28.0).color(ACCENT))
                            .selectable(false),
                    );
                }
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(egui::RichText::new(&entry.name).size(13.0).color(TEXT))
                        .selectable(false),
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!("v{}", entry.version))
                            .size(11.0)
                            .color(MUTED),
                    )
                    .selectable(false),
                );
            });
        },
    );
    let response = inner.response.interact(egui::Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if response.clicked() {
        *open_recent = Some(entry.source.clone());
    }
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, &entry.name)
    });
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionReviewAction {
    None,
    Open,
    Install,
    Cancel,
}

pub struct PermissionReviewUi<'a> {
    pub app_name: &'a str,
    pub app_id: &'a str,
    pub app_version: &'a str,
    pub source: &'a str,
    pub icon: Option<&'a AppIcon>,
    pub permissions: &'a [String],
    pub choices: &'a mut [bool],
    pub installed: bool,
    pub install_message: Option<&'a str>,
    pub install_error: bool,
}

fn risk_colors(risk: capabilities::RiskBand) -> (Color32, Color32) {
    match risk {
        capabilities::RiskBand::Basic => (
            Color32::from_rgb(0x3a, 0x32, 0x18),
            Color32::from_rgb(0xfd, 0xe6, 0x8a),
        ),
        capabilities::RiskBand::Moderate => (
            Color32::from_rgb(0x40, 0x2a, 0x16),
            Color32::from_rgb(0xfd, 0xba, 0x74),
        ),
        capabilities::RiskBand::Risky => (
            Color32::from_rgb(0x45, 0x1d, 0x28),
            Color32::from_rgb(0xfe, 0xcd, 0xd3),
        ),
    }
}

fn permission_switch(ui: &mut egui::Ui, on: &mut bool, label: &str) -> egui::Response {
    let (rect, mut response) = ui.allocate_exact_size(egui::vec2(46.0, 26.0), egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let enabled = *on;
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::accesskit::Role::Switch, true, enabled, label)
    });
    let background = if enabled {
        Color32::from_rgb(0x60, 0xa5, 0xfa)
    } else {
        Color32::from_rgb(0x33, 0x41, 0x55)
    };
    let radius = (rect.height() / 2.0) as u8;
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(radius), background);
    let knob_radius = rect.height() / 2.0 - 4.0;
    let knob_x = if enabled {
        rect.right() - rect.height() / 2.0
    } else {
        rect.left() + rect.height() / 2.0
    };
    ui.painter().circle_filled(
        egui::pos2(knob_x, rect.center().y),
        knob_radius,
        Color32::from_rgb(0xf8, 0xfa, 0xfc),
    );
    response
}

/// Host-owned review shown before an app opens. The app's API never draws this.
pub fn draw_permission_review(
    ui: &mut egui::Ui,
    review: &mut PermissionReviewUi<'_>,
) -> PermissionReviewAction {
    const BACKGROUND: Color32 = Color32::from_rgb(0x0b, 0x12, 0x20);
    const TEXT: Color32 = Color32::from_rgb(0xf8, 0xfa, 0xfc);
    const MUTED: Color32 = Color32::from_rgb(0x94, 0xa3, 0xb8);
    const PANEL: Color32 = Color32::from_rgb(0x11, 0x1c, 0x2e);
    const ACCENT: Color32 = Color32::from_rgb(0x60, 0xa5, 0xfa);
    const PRIMARY: Color32 = Color32::from_rgb(0x25, 0x63, 0xeb);
    const BUTTON_TEXT: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
    const SAFE: Color32 = Color32::from_rgb(0x86, 0xef, 0xac);
    const SAFE_BACKGROUND: Color32 = Color32::from_rgb(0x0f, 0x2a, 0x22);
    const INSTALL_BACKGROUND: Color32 = Color32::from_rgb(0x1e, 0x3a, 0x5f);
    const ERROR: Color32 = Color32::from_rgb(0xfd, 0xa4, 0xaf);

    let app_name = review.app_name;
    let app_id = review.app_id;
    let app_version = review.app_version;
    let source = review.source;
    let permissions = review.permissions;
    let choices = &mut *review.choices;
    let icon = review.icon;

    let mut action = PermissionReviewAction::None;
    egui::CentralPanel::no_frame()
        .frame(
            egui::Frame::NONE
                .fill(BACKGROUND)
                .inner_margin(egui::Margin {
                    left: 70,
                    right: 70,
                    top: 26,
                    bottom: 22,
                }),
        )
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    if let Some(icon) = icon {
                        let image = egui::ColorImage::from_rgba_unmultiplied(
                            [icon.width() as usize, icon.height() as usize],
                            icon.rgba(),
                        );
                        let texture = ui.ctx().load_texture(
                            format!("apex-app-icon:{app_id}"),
                            image,
                            egui::TextureOptions::LINEAR,
                        );
                        ui.add(egui::Image::new((texture.id(), egui::vec2(64.0, 64.0))));
                        ui.add_space(12.0);
                    }
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("APP REVIEW").size(13.0).color(ACCENT));
                        ui.add_space(3.0);
                        ui.label(egui::RichText::new(app_name).size(42.0).color(TEXT));
                        ui.add_space(2.0);
                        ui.label(
                            egui::RichText::new(format!("{app_id}  ·  v{app_version}"))
                                .size(14.0)
                                .color(MUTED),
                        );
                    });
                });

                ui.add_space(16.0);
                egui::Frame::NONE
                    .fill(PANEL)
                    .corner_radius(12)
                    .inner_margin(egui::Margin::symmetric(16, 11))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new("SOURCE").size(11.0).color(ACCENT));
                        ui.add_space(2.0);
                        ui.label(egui::RichText::new(source).size(15.0).color(TEXT));
                    });

                ui.add_space(20.0);
                if permissions.is_empty() {
                    egui::Frame::NONE
                        .fill(SAFE_BACKGROUND)
                        .corner_radius(14)
                        .inner_margin(egui::Margin::symmetric(16, 15))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                egui::RichText::new("No permissions requested")
                                    .size(22.0)
                                    .color(SAFE),
                            );
                            ui.add_space(3.0);
                            ui.label(
                                egui::RichText::new("This app runs inside the default sandbox.")
                                    .size(15.0)
                                    .color(MUTED),
                            );
                        });
                } else {
                    let noun = if permissions.len() == 1 {
                        "permission"
                    } else {
                        "permissions"
                    };
                    ui.label(
                        egui::RichText::new(format!("{} {noun} requested", permissions.len()))
                            .size(20.0)
                            .color(TEXT),
                    );
                    ui.add_space(8.0);

                    for (index, id) in permissions.iter().enumerate() {
                        let Some(definition) = capabilities::definition(id) else {
                            continue;
                        };
                        let Some(enabled) = choices.get_mut(index) else {
                            continue;
                        };
                        let (badge_background, badge_color) = risk_colors(definition.risk);

                        egui::Frame::NONE
                            .fill(PANEL)
                            .corner_radius(14)
                            .inner_margin(egui::Margin::symmetric(16, 13))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                egui::Sides::new().height(30.0).show(
                                    ui,
                                    |ui| {
                                        egui::Frame::NONE
                                            .fill(badge_background)
                                            .corner_radius(6)
                                            .inner_margin(egui::Margin::symmetric(8, 3))
                                            .show(ui, |ui| {
                                                ui.label(
                                                    egui::RichText::new(definition.risk.label())
                                                        .size(11.0)
                                                        .color(badge_color),
                                                );
                                            });
                                        ui.add_space(3.0);
                                        ui.label(
                                            egui::RichText::new(definition.title)
                                                .size(22.0)
                                                .color(TEXT),
                                        );
                                    },
                                    |ui| {
                                        permission_switch(ui, enabled, definition.title);
                                        let (state, color) = if *enabled {
                                            ("ON", ACCENT)
                                        } else {
                                            ("OFF", MUTED)
                                        };
                                        ui.label(
                                            egui::RichText::new(state).size(12.0).color(color),
                                        );
                                    },
                                );
                                ui.label(
                                    egui::RichText::new(definition.description)
                                        .size(15.0)
                                        .color(MUTED),
                                );
                            });
                        ui.add_space(8.0);
                    }

                    ui.label(
                        egui::RichText::new(
                            "Only the permissions switched on here are granted for this run.",
                        )
                        .size(14.0)
                        .color(MUTED),
                    );
                }

                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(egui::RichText::new("Cancel").size(17.0).color(TEXT))
                                .fill(PANEL)
                                .corner_radius(10)
                                .min_size(egui::vec2(96.0, 42.0)),
                        )
                        .clicked()
                    {
                        action = PermissionReviewAction::Cancel;
                    }
                    let install_label = if review.installed {
                        "Installed"
                    } else {
                        "Install"
                    };
                    let install_response = ui.add_enabled(
                        !review.installed,
                        egui::Button::new(
                            egui::RichText::new(install_label)
                                .size(17.0)
                                .color(if review.installed { MUTED } else { ACCENT }),
                        )
                        .fill(INSTALL_BACKGROUND)
                        .stroke(egui::Stroke::new(
                            1.0,
                            if review.installed { MUTED } else { ACCENT },
                        ))
                        .corner_radius(10)
                        .min_size(egui::vec2(106.0, 42.0)),
                    );
                    if install_response.clicked() {
                        action = PermissionReviewAction::Install;
                    }
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new("Open app")
                                    .size(17.0)
                                    .color(BUTTON_TEXT),
                            )
                            .fill(PRIMARY)
                            .corner_radius(10)
                            .min_size(egui::vec2(116.0, 42.0)),
                        )
                        .clicked()
                    {
                        action = PermissionReviewAction::Open;
                    }
                });
                if let Some(message) = review.install_message {
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new(message)
                            .size(13.0)
                            .color(if review.install_error { ERROR } else { SAFE }),
                    );
                }
            });
        });
    action
}

fn draw_children(
    ui: &mut egui::Ui,
    children: &[LayoutNode],
    ctx: &ViewContext<'_>,
    runtime: &mut Runtime,
) {
    for child in children {
        draw_node(ui, child, ctx, runtime);
    }
}

fn draw_node(ui: &mut egui::Ui, node: &LayoutNode, ctx: &ViewContext<'_>, runtime: &mut Runtime) {
    match node.kind {
        LayoutKind::Scene => draw_children(ui, &node.children, ctx, runtime),
        LayoutKind::Center => {
            let id = egui::Id::unique(("apex-center", node as *const LayoutNode as usize));
            egui::Area::new(id)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .fade_in(false)
                .show(ui.ctx(), |ui| {
                    draw_children(ui, &node.children, ctx, runtime);
                });
        }
        LayoutKind::Screen => {
            let screen_id = node as *const LayoutNode as usize;
            let gutter = if ctx.themed {
                crate::geometry::SPACE_XL
            } else {
                crate::geometry::SPACE_2XL
            };
            let header = node
                .children
                .iter()
                .find(|child| child.kind == LayoutKind::Header);
            let footer = node
                .children
                .iter()
                .find(|child| child.kind == LayoutKind::Footer);

            if let Some(header) = header {
                let mut frame = egui::Frame::NONE.inner_margin(egui::Margin {
                    left: gutter as i8,
                    right: gutter as i8,
                    top: if ctx.themed { 22 } else { 26 },
                    bottom: if ctx.themed { 12 } else { 14 },
                });
                if let Some(background) = header
                    .format
                    .as_deref()
                    .and_then(|name| ctx.get(name))
                    .and_then(|format| ctx.background_color(Some(format)))
                {
                    frame = frame.fill(background);
                }
                egui::Panel::top(egui::Id::unique(("apex-screen-header", screen_id)))
                    .frame(frame)
                    .show_separator_line(false)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        draw_children(ui, &header.children, ctx, runtime);
                    });
            }

            if let Some(footer) = footer {
                let mut frame = egui::Frame::NONE.inner_margin(egui::Margin {
                    left: gutter as i8,
                    right: gutter as i8,
                    top: if ctx.themed { 12 } else { 14 },
                    bottom: if ctx.themed { 14 } else { 16 },
                });
                if let Some(background) = footer
                    .format
                    .as_deref()
                    .and_then(|name| ctx.get(name))
                    .and_then(|format| ctx.background_color(Some(format)))
                {
                    frame = frame.fill(background);
                }
                egui::Panel::bottom(egui::Id::unique(("apex-screen-footer", screen_id)))
                    .frame(frame)
                    .show_separator_line(false)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        draw_children(ui, &footer.children, ctx, runtime);
                    });
            }

            egui::CentralPanel::no_frame()
                .frame(egui::Frame::NONE.inner_margin(egui::Margin {
                    left: gutter as i8,
                    right: gutter as i8,
                    top: if ctx.themed { 16 } else { 14 },
                    bottom: if ctx.themed { 24 } else { 18 },
                }))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 16.0;
                    if node.fill.as_deref() == Some("true") {
                        for child in &node.children {
                            if !matches!(child.kind, LayoutKind::Header | LayoutKind::Footer) {
                                draw_node(ui, child, ctx, runtime);
                            }
                        }
                    } else {
                        egui::ScrollArea::vertical()
                            .id_salt(("apex-screen-body", screen_id))
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 16.0;
                                for child in &node.children {
                                    if !matches!(
                                        child.kind,
                                        LayoutKind::Header | LayoutKind::Footer
                                    ) {
                                        draw_node(ui, child, ctx, runtime);
                                    }
                                }
                            });
                    }
                });
        }
        LayoutKind::Header | LayoutKind::Footer => {
            draw_children(ui, &node.children, ctx, runtime);
        }
        LayoutKind::Sides => {
            let runtime_cell = std::cell::RefCell::new(runtime);
            let left = &node.children[0];
            let right = &node.children[1];
            egui::Sides::new().height(ROW_HEIGHT).spacing(ROW_GAP).show(
                ui,
                |ui| {
                    let mut runtime = runtime_cell.borrow_mut();
                    draw_node(ui, left, ctx, &mut runtime);
                },
                |ui| {
                    let mut runtime = runtime_cell.borrow_mut();
                    draw_node(ui, right, ctx, &mut runtime);
                },
            );
        }
        LayoutKind::Stack => {
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = STACK_GAP;
                ui.vertical_centered(|ui| {
                    draw_children(ui, &node.children, ctx, runtime);
                });
            });
        }
        LayoutKind::Row => {
            if !node.children.is_empty()
                && node
                    .children
                    .iter()
                    .all(|child| child.fill.as_deref() == Some("true"))
            {
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.x = ROW_GAP;
                    ui.columns(node.children.len(), |columns| {
                        for (column, child) in columns.iter_mut().zip(&node.children) {
                            draw_node(column, child, ctx, runtime);
                        }
                    });
                });
                return;
            }

            // A horizontal layout takes the whole available width. Remember
            // the measured content width and allocate exactly that on the
            // next frame, so the centered stack can center the whole group.
            let width_id =
                ui.make_persistent_id(("apex-row-width", node as *const LayoutNode as usize));
            let available_width = ui.available_width();
            let fill = node.fill.as_deref() == Some("true");
            let width = if fill {
                available_width
            } else {
                ui.ctx()
                    .data(|data| data.get_temp::<f32>(width_id))
                    .unwrap_or(available_width)
            };
            let inner = ui.allocate_ui_with_layout(
                egui::vec2(width, ROW_HEIGHT),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = ROW_GAP;
                    draw_children(ui, &node.children, ctx, runtime);
                },
            );
            let measured = inner.response.rect.width();
            if !fill && (measured - width).abs() > 0.5 {
                ui.ctx()
                    .data_mut(|data| data.insert_temp(width_id, measured));
                ui.ctx().request_repaint();
            }
        }
        LayoutKind::Image => draw_image(ui, node, ctx, runtime),
        LayoutKind::Thumbnails => draw_thumbnails(ui, node, ctx, runtime),
        LayoutKind::Label => {
            let format = node.format.as_deref().and_then(|name| ctx.get(name));
            let color = ctx.text_color(format);
            let size = ctx.size(format);
            let text = if let Some(binding) = &node.bind {
                runtime
                    .value(binding)
                    .and_then(Value::display_text)
                    .unwrap_or_else(|| format!("<{binding}>"))
            } else {
                node.text.clone().unwrap_or_default()
            };

            let mut rich = egui::RichText::new(text).size(size).color(color);
            if let Some(weight) = format.and_then(|format| format.weight) {
                rich = rich.variation("wght", weight as f32);
            }
            ui.add(egui::Label::new(rich).selectable(false));
        }
        LayoutKind::Button => {
            let format = node.format.as_deref().and_then(|name| ctx.get(name));
            let text = if let Some(binding) = &node.bind {
                runtime
                    .value(binding)
                    .and_then(Value::display_text)
                    .unwrap_or_default()
            } else {
                node.text.clone().unwrap_or_default()
            };
            let enabled = node
                .enabled
                .as_deref()
                .is_none_or(|binding| matches!(runtime.value(binding), Some(Value::Bool(true))));
            let clicked = if ctx.themed {
                draw_themed_button(ui, node, ctx, &text, format, enabled)
            } else {
                let color = format
                    .and_then(|format| format.color.as_ref())
                    .and_then(|spec| ctx.palette.resolve(spec))
                    .unwrap_or(DEFAULT_COLOR);
                let background = format
                    .and_then(|format| format.background.as_ref())
                    .and_then(|spec| ctx.palette.resolve(spec))
                    .unwrap_or(DEFAULT_BUTTON_BACKGROUND);
                let size = format
                    .and_then(|format| format.size)
                    .unwrap_or(DEFAULT_SIZE);
                let width = if node.fill.as_deref() == Some("true") {
                    ui.available_width().max(92.0)
                } else {
                    92.0
                };
                let height = if node.square.as_deref() == Some("true") {
                    width
                } else {
                    42.0
                };

                let button = egui::Button::new(
                    egui::RichText::new(text.as_str())
                        .size(size as f32)
                        .color(rgb(color)),
                )
                .fill(rgb(background))
                .min_size(egui::vec2(width, height));
                let button = if node.square.as_deref() == Some("true") {
                    button
                        .left_text(egui::Atom::grow())
                        .right_text(egui::Atom::grow())
                } else {
                    button
                };

                ui.add_enabled(enabled, button).clicked()
            };

            if clicked
                && let Some(action) = &node.action
                && let Err(error) = runtime.perform(action)
            {
                eprintln!("apex-appbrowser: action `{action}` failed: {error:#}");
            }
        }
        LayoutKind::TextField => draw_text_field(ui, node, ctx, runtime),
        LayoutKind::List => {
            let format = node.format.as_deref().and_then(|name| ctx.get(name));
            let color = ctx.text_color(format);
            let size = ctx.size(format);

            let items: Vec<String> = match node
                .bind
                .as_deref()
                .and_then(|binding| runtime.value(binding))
            {
                Some(Value::List(values)) => values
                    .iter()
                    .filter_map(|value| match value {
                        Value::Text(text) => Some(text.clone()),
                        _ => None,
                    })
                    .collect(),
                _ => Vec::new(),
            };
            let disabled = disabled_mask(node, runtime);
            let selected = node
                .select
                .as_deref()
                .and_then(|name| runtime.int(name))
                .unwrap_or(-1);
            let mut new_selection = None;

            ui.allocate_ui_with_layout(
                egui::vec2(LIST_WIDTH, LIST_MAX_HEIGHT),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_min_width(LIST_WIDTH);
                    ui.spacing_mut().item_spacing.y = 4.0;
                    egui::ScrollArea::vertical()
                        .id_salt(("apex-list-scroll", node as *const LayoutNode as usize))
                        .max_height(LIST_MAX_HEIGHT)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            if items.is_empty() {
                                let muted = if ctx.themed {
                                    ctx.token("text-muted")
                                } else {
                                    Color32::from_rgba_unmultiplied(
                                        color.r(),
                                        color.g(),
                                        color.b(),
                                        150,
                                    )
                                };
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(
                                            node.empty.as_deref().unwrap_or("No tasks yet."),
                                        )
                                        .size((size - 4.0).max(12.0))
                                        .color(muted),
                                    )
                                    .selectable(false),
                                );
                            } else {
                                for (index, item) in items.iter().enumerate() {
                                    let is_selected = selected == index as i64;
                                    let is_disabled = disabled.get(index).copied().unwrap_or(false);
                                    let text_color = if is_disabled && ctx.themed {
                                        ctx.token("disabled-text")
                                    } else if ctx.themed && is_selected {
                                        ctx.token("selection-text")
                                    } else {
                                        color
                                    };
                                    let row = egui::Button::selectable(
                                        is_selected && !is_disabled,
                                        egui::RichText::new(item).size(size).color(text_color),
                                    )
                                    .min_size(egui::vec2(LIST_WIDTH, LIST_ROW_HEIGHT));
                                    if ui.add_enabled(!is_disabled, row).clicked() {
                                        new_selection = Some(index as i64);
                                    }
                                }
                            }
                        });
                },
            );

            if let Some(index) = new_selection
                && let Some(selection) = &node.select
            {
                if let Err(error) = runtime.set_int(selection, index) {
                    eprintln!("apex-appbrowser: cannot select list row: {error:#}");
                }
                ui.ctx().request_repaint();
            }
        }
        LayoutKind::Checklist => {
            let format = node.format.as_deref().and_then(|name| ctx.get(name));
            let color = ctx.text_color(format);
            let size = ctx.size(format);

            let items: Vec<String> = match node
                .bind
                .as_deref()
                .and_then(|binding| runtime.value(binding))
            {
                Some(Value::List(values)) => values
                    .iter()
                    .filter_map(|value| match value {
                        Value::Text(text) => Some(text.clone()),
                        _ => None,
                    })
                    .collect(),
                _ => Vec::new(),
            };
            let checks: Vec<bool> = match node
                .checked
                .as_deref()
                .and_then(|binding| runtime.value(binding))
            {
                Some(Value::List(values)) => values
                    .iter()
                    .map(|value| matches!(value, Value::Bool(true)))
                    .collect(),
                _ => Vec::new(),
            };
            let mut selected = node
                .select
                .as_deref()
                .and_then(|name| runtime.int(name))
                .unwrap_or(-1);
            let disabled = disabled_mask(node, runtime);
            let focus_id =
                ui.make_persistent_id(("apex-checklist", node as *const LayoutNode as usize));
            let mut next_selection = None;
            let mut toggle_index = None;
            let mut delete_pressed = false;
            let mut focus_requested = false;
            let mut moved_with_keyboard = false;

            // egui clears focus for ids that are not a widget in the current
            // pass. Register the checklist as a non-interactive focus target so
            // keyboard selection survives between frames.
            let _focus_anchor = ui.interact(
                ui.available_rect_before_wrap(),
                focus_id,
                egui::Sense::focusable_noninteractive(),
            );

            if ui.memory(|memory| memory.has_focus(focus_id)) {
                ui.memory_mut(|memory| {
                    memory.set_focus_lock_filter(
                        focus_id,
                        egui::EventFilter {
                            vertical_arrows: true,
                            ..Default::default()
                        },
                    );
                });
                let (down, up, activate, remove) = ui.input(|input| {
                    (
                        input.key_pressed(egui::Key::ArrowDown),
                        input.key_pressed(egui::Key::ArrowUp),
                        input.key_pressed(egui::Key::Space) || input.key_pressed(egui::Key::Enter),
                        input.key_pressed(egui::Key::Delete)
                            || input.key_pressed(egui::Key::Backspace),
                    )
                });
                if !items.is_empty() && (down || up) {
                    let movement = if down { RowMove::Down } else { RowMove::Up };
                    if let Some(target) =
                        row_navigation_target(&disabled, items.len(), selected, movement)
                        && target != selected
                    {
                        next_selection = Some(target);
                        selected = target;
                        moved_with_keyboard = true;
                    }
                }
                if activate
                    && selected >= 0
                    && (selected as usize) < items.len()
                    && !disabled.get(selected as usize).copied().unwrap_or(false)
                {
                    toggle_index = Some(selected);
                }
                if remove
                    && selected >= 0
                    && (selected as usize) < items.len()
                    && !disabled.get(selected as usize).copied().unwrap_or(false)
                {
                    delete_pressed = true;
                }
            }

            ui.allocate_ui_with_layout(
                egui::vec2(LIST_WIDTH, LIST_MAX_HEIGHT),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_min_width(LIST_WIDTH);
                    ui.spacing_mut().item_spacing.y = 4.0;
                    egui::ScrollArea::vertical()
                        .id_salt(("apex-checklist-scroll", node as *const LayoutNode as usize))
                        .max_height(LIST_MAX_HEIGHT)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            if items.is_empty() {
                                let muted = if ctx.themed {
                                    ctx.token("text-muted")
                                } else {
                                    Color32::from_rgba_unmultiplied(
                                        color.r(),
                                        color.g(),
                                        color.b(),
                                        150,
                                    )
                                };
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(
                                            node.empty.as_deref().unwrap_or("No tasks yet."),
                                        )
                                        .size((size - 4.0).max(12.0))
                                        .color(muted),
                                    )
                                    .selectable(false),
                                );
                            } else {
                                for (index, item) in items.iter().enumerate() {
                                    let checked = checks.get(index).copied().unwrap_or(false);
                                    let is_selected = selected == index as i64;
                                    let is_disabled = disabled.get(index).copied().unwrap_or(false);
                                    ui.horizontal(|ui| {
                                        let mut flag = checked;
                                        let checkbox = ui.add_enabled(
                                            !is_disabled,
                                            egui::Checkbox::without_text(&mut flag),
                                        );
                                        if checkbox.changed() && !is_disabled {
                                            toggle_index = Some(index as i64);
                                            focus_requested = true;
                                        }

                                        let text_color = if ctx.themed && is_disabled {
                                            ctx.token("disabled-text")
                                        } else if ctx.themed && is_selected {
                                            ctx.token("selection-text")
                                        } else if ctx.themed && checked {
                                            ctx.token("text-muted")
                                        } else {
                                            color
                                        };
                                        let mut text =
                                            egui::RichText::new(item).size(size).color(text_color);
                                        if checked {
                                            text = text.strikethrough();
                                        }
                                        let row = if is_disabled {
                                            ui.add(egui::Label::new(text).selectable(false))
                                        } else {
                                            ui.selectable_label(is_selected, text)
                                        };
                                        if row.clicked() && !is_disabled {
                                            next_selection = Some(index as i64);
                                            focus_requested = true;
                                        }
                                        if moved_with_keyboard && is_selected {
                                            row.scroll_to_me(Some(egui::Align::Center));
                                        }
                                    });
                                }
                            }
                        });
                },
            );

            if focus_requested {
                ui.memory_mut(|memory| memory.request_focus(focus_id));
            }
            if let Some(index) = next_selection
                && let Some(selection) = &node.select
                && let Err(error) = runtime.set_int(selection, index)
            {
                eprintln!("apex-appbrowser: cannot select checklist row: {error:#}");
            }
            if let Some(index) = toggle_index {
                if let Some(selection) = &node.select
                    && let Err(error) = runtime.set_int(selection, index)
                {
                    eprintln!("apex-appbrowser: cannot select checklist row: {error:#}");
                }
                if let Some(action) = &node.toggle
                    && let Err(error) = runtime.perform(action)
                {
                    eprintln!("apex-appbrowser: action `{action}` failed: {error:#}");
                }
            } else if delete_pressed
                && let Some(action) = &node.delete
                && let Err(error) = runtime.perform(action)
            {
                eprintln!("apex-appbrowser: action `{action}` failed: {error:#}");
            }
            if next_selection.is_some()
                || toggle_index.is_some()
                || delete_pressed
                || focus_requested
            {
                ui.ctx().request_repaint();
            }
        }
        LayoutKind::Table => draw_table(ui, node, ctx, runtime),
        LayoutKind::DataTable => draw_datatable(ui, node, ctx, runtime),
        LayoutKind::Camera => draw_camera(ui, node, ctx, runtime),
        LayoutKind::Lan => {}
        LayoutKind::Chat => draw_chat(ui, node, ctx, runtime),
        LayoutKind::Appearance => draw_appearance(ui, ctx),
        LayoutKind::Canvas => draw_canvas(ui, node, runtime),
        LayoutKind::WebView => draw_webview(ui, node, ctx, runtime),
    }
}

fn themed_button_colors(
    ctx: &ViewContext<'_>,
    role: ControlRole,
    enabled: bool,
    hovered: bool,
    pressed: bool,
) -> (Color32, Color32, Color32) {
    if !enabled {
        let surface = ctx.token("disabled-surface");
        return (surface, surface, ctx.token("disabled-text"));
    }
    match role {
        ControlRole::Primary => {
            let fill = if pressed {
                ctx.token("accent-pressed")
            } else if hovered {
                ctx.token("accent-hover")
            } else {
                ctx.token("accent")
            };
            (fill, fill, ctx.token("on-accent"))
        }
        ControlRole::Secondary => {
            let fill = if pressed {
                ctx.token("selection")
            } else if hovered {
                ctx.token("surface-muted")
            } else {
                ctx.token("surface")
            };
            (fill, ctx.token("border-strong"), ctx.token("text"))
        }
        ControlRole::Quiet => {
            let fill = if pressed {
                ctx.token("selection")
            } else if hovered {
                ctx.token("accent-subtle")
            } else {
                Color32::TRANSPARENT
            };
            (fill, Color32::TRANSPARENT, ctx.token("accent-text"))
        }
        ControlRole::Destructive => {
            let fill = if pressed {
                ctx.token("danger-pressed")
            } else if hovered {
                ctx.token("danger-hover")
            } else {
                ctx.token("danger-solid")
            };
            (fill, fill, ctx.token("on-danger"))
        }
    }
}

/// A themed button owns all of its interaction states: role colors, a
/// controlled hover/pressed recipe, explicit disabled colors, and a focus ring.
/// It keeps the same click, keyboard activation, and accessibility semantics as
/// the legacy egui button.
fn draw_themed_button(
    ui: &mut egui::Ui,
    node: &LayoutNode,
    ctx: &ViewContext<'_>,
    text: &str,
    format: Option<&FormatDef>,
    enabled: bool,
) -> bool {
    let role = format
        .and_then(|format| format.role)
        .unwrap_or(ControlRole::Secondary);
    let size = ctx.size(format);
    let font = egui::FontId::proportional(size);
    let weight = format.and_then(|format| format.weight);
    let control_radius = format
        .and_then(|format| format.radius)
        .map_or(THEMED_CONTROL_RADIUS, |radius| radius as u8);
    let radius = egui::CornerRadius::same(control_radius);
    let mut probe_job = egui::text::LayoutJob::simple(
        text.to_owned(),
        font.clone(),
        ctx.token("text"),
        f32::INFINITY,
    );
    if let Some(weight) = weight {
        probe_job.sections[0]
            .format
            .coords
            .push("wght", weight as f32);
    }
    let probe = ui.painter().layout_job(probe_job);
    let square = node.square.as_deref() == Some("true");
    let compact = format.and_then(|format| format.density) == Some(ControlDensity::Compact);
    let height = if compact {
        THEMED_COMPACT_BUTTON_HEIGHT
    } else {
        THEMED_BUTTON_HEIGHT
    };
    let width = if square {
        height
    } else if node.fill.as_deref() == Some("true") {
        ui.available_width().max(92.0)
    } else if compact {
        (probe.size().x + 22.0).max(56.0)
    } else {
        (probe.size().x + 32.0).max(88.0)
    };
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), sense);
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let activated = enabled && response.clicked();
    if activated {
        response.request_focus();
    }
    let (fill, border, text_color) = themed_button_colors(ctx, role, enabled, hovered, pressed);

    let painter = ui.painter();
    if fill != Color32::TRANSPARENT {
        painter.rect_filled(rect, radius, fill);
    }
    if border != Color32::TRANSPARENT {
        painter.rect_stroke(
            rect,
            radius,
            egui::Stroke::new(1.0, border),
            egui::StrokeKind::Inside,
        );
    }
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, text_color, f32::INFINITY);
    if let Some(weight) = weight {
        job.sections[0].format.coords.push("wght", weight as f32);
    }
    let galley = painter.layout_job(job);
    let pos = rect.center() - galley.size() * 0.5;
    painter.galley(pos, galley, text_color);
    if enabled && (response.has_focus() || activated) {
        painter.rect_stroke(
            rect.expand(2.0),
            egui::CornerRadius::same(control_radius + 2),
            egui::Stroke::new(2.0, ctx.token("focus-ring")),
            egui::StrokeKind::Outside,
        );
    }
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, enabled, text));
    activated
}

fn draw_text_field(
    ui: &mut egui::Ui,
    node: &LayoutNode,
    ctx: &ViewContext<'_>,
    runtime: &mut Runtime,
) {
    let format = node.format.as_deref().and_then(|name| ctx.get(name));
    let color = ctx.text_color(format);
    let background = ctx.background_color(format).unwrap_or_else(|| {
        if ctx.themed {
            ctx.token("surface")
        } else {
            rgb(DEFAULT_BUTTON_BACKGROUND)
        }
    });
    let size = ctx.size(format);
    let enabled = node
        .enabled
        .as_deref()
        .is_none_or(|binding| matches!(runtime.value(binding), Some(Value::Bool(true))));
    let invalid = ctx.themed
        && enabled
        && node
            .invalid
            .as_deref()
            .is_some_and(|binding| matches!(runtime.value(binding), Some(Value::Bool(true))));
    let warning = ctx.themed
        && enabled
        && !invalid
        && node
            .warning
            .as_deref()
            .is_some_and(|binding| matches!(runtime.value(binding), Some(Value::Bool(true))));
    let helper_text = node
        .helper
        .as_deref()
        .and_then(|binding| runtime.value(binding))
        .and_then(Value::display_text)
        .unwrap_or_default();
    let hint = node.placeholder.clone().unwrap_or_default();
    let hint: egui::WidgetText = if ctx.themed {
        egui::RichText::new(hint)
            .color(ctx.token("text-muted"))
            .into()
    } else {
        hint.into()
    };
    let desired_width = if node.fill.as_deref() == Some("true") {
        (ui.available_width() - 52.0).max(160.0)
    } else {
        INPUT_WIDTH
    };

    let draw_field = |ui: &mut egui::Ui| -> bool {
        let mut submitted = false;
        if let Some(binding) = &node.bind
            && let Some(Value::Text(text)) = runtime.value_mut(binding)
        {
            let response = ui.add(
                egui::TextEdit::singleline(text)
                    .hint_text(hint)
                    .font(egui::FontId::proportional(size))
                    .text_color(if ctx.themed && !enabled {
                        ctx.token("disabled-text")
                    } else {
                        color
                    })
                    .background_color(if ctx.themed && !enabled {
                        ctx.token("disabled-surface")
                    } else if invalid {
                        ctx.token("danger-subtle")
                    } else if warning {
                        ctx.token("warning-subtle")
                    } else {
                        background
                    })
                    .interactive(enabled)
                    .desired_width(desired_width)
                    .min_size(egui::vec2(
                        0.0,
                        if ctx.themed {
                            THEMED_CONTROL_HEIGHT - 16.0
                        } else {
                            ROW_HEIGHT
                        },
                    ))
                    .margin(egui::Margin::symmetric(12, 8)),
            );
            if ctx.themed {
                let control_radius = format
                    .and_then(|format| format.radius)
                    .map_or(THEMED_CONTROL_RADIUS, |radius| radius as u8);
                let radius = egui::CornerRadius::same(control_radius);
                let border = if invalid {
                    ctx.token("danger")
                } else if warning {
                    ctx.token("warning")
                } else if enabled {
                    ctx.token("border-strong")
                } else {
                    ctx.token("border")
                };
                let stroke_width = if invalid || warning { 2.0 } else { 1.0 };
                ui.painter().rect_stroke(
                    response.rect,
                    radius,
                    egui::Stroke::new(stroke_width, border),
                    egui::StrokeKind::Inside,
                );
                if enabled && response.has_focus() {
                    ui.painter().rect_stroke(
                        response.rect.expand(2.0),
                        egui::CornerRadius::same(control_radius + 2),
                        egui::Stroke::new(2.0, ctx.token("focus-ring")),
                        egui::StrokeKind::Outside,
                    );
                }
            }
            if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                submitted = true;
                response.request_focus();
            }
        }

        submitted
    };
    let submitted = if helper_text.is_empty() {
        draw_field(ui)
    } else {
        ui.allocate_ui_with_layout(
            egui::vec2(desired_width, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(desired_width);
                let submitted = draw_field(ui);
                let helper_color = if !ctx.themed {
                    color
                } else if !enabled {
                    ctx.token("disabled-text")
                } else if invalid {
                    ctx.token("danger")
                } else if warning {
                    ctx.token("warning")
                } else {
                    ctx.token("text-muted")
                };
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(helper_text)
                            .size(12.0)
                            .color(helper_color),
                    )
                    .selectable(false),
                );
                submitted
            },
        )
        .inner
    };
    if submitted && let Some(action) = &node.submit {
        if let Err(error) = runtime.perform(action) {
            eprintln!("apex-appbrowser: action `{action}` failed: {error:#}");
        }
        ui.ctx().request_repaint();
    }
}

fn draw_camera(ui: &mut egui::Ui, node: &LayoutNode, ctx: &ViewContext<'_>, _runtime: &Runtime) {
    let message = if node.mode.as_deref() == Some("qr") {
        "Live camera preview is not available in this macOS host. Use Choose QR image below."
    } else {
        "Live camera capture is not available in this macOS host."
    };
    ui.colored_label(ctx.token("text-muted"), message);
}

fn draw_chat(ui: &mut egui::Ui, node: &LayoutNode, ctx: &ViewContext<'_>, runtime: &Runtime) {
    let fmt = node.format.as_deref().and_then(|name| ctx.get(name));
    let size = ctx.size(fmt);
    let messages: Vec<String> = match node.bind.as_deref().and_then(|name| runtime.value(name)) {
        Some(Value::List(values)) => values
            .iter()
            .filter_map(|value| match value {
                Value::Text(text) => Some(text.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    let mine: Vec<bool> = match node.checked.as_deref().and_then(|name| runtime.value(name)) {
        Some(Value::List(values)) => values
            .iter()
            .map(|value| matches!(value, Value::Bool(true)))
            .collect(),
        _ => Vec::new(),
    };
    let width = ui.available_width();
    let max_height = ui.available_height().max(120.0);
    let max_bubble = (width * 0.78).clamp(120.0, 520.0).min(width);
    let text_color = ctx.token("text");
    let muted = ctx.token("text-muted");
    let incoming_bg = if ctx.themed {
        ctx.token("surface-raised")
    } else {
        ctx.token("surface")
    };
    let my_bg = ctx.token("accent");
    let my_fg = ctx.token("on-accent");
    egui::ScrollArea::vertical()
        .id_salt(("apex-chat-body", node as *const LayoutNode as usize))
        .stick_to_bottom(true)
        .auto_shrink([false, false])
        .max_height(max_height)
        .show(ui, |ui| {
            if messages.is_empty() {
                ui.colored_label(muted, node.empty.as_deref().unwrap_or("No messages yet."));
                return;
            }
            for (index, raw) in messages.iter().enumerate() {
                let is_mine = mine.get(index).copied().unwrap_or(false);
                let (sender, body) = match raw.split_once(": ") {
                    Some((sender, body)) => (sender, body),
                    None => ("", raw.as_str()),
                };
                let fg = if is_mine { my_fg } else { text_color };
                let bg = if is_mine { my_bg } else { incoming_bg };
                let wrap = (max_bubble - 24.0).max(60.0);
                let body_galley = ui.painter().layout(
                    body.to_owned(),
                    egui::FontId::proportional(size),
                    fg,
                    wrap,
                );
                let sender_galley = if !is_mine && !sender.is_empty() {
                    Some(ui.painter().layout(
                        sender.to_owned(),
                        egui::FontId::proportional((size - 3.0).max(11.0)),
                        ctx.token("accent-text"),
                        wrap,
                    ))
                } else {
                    None
                };
                let mut content_w = body_galley.size().x;
                let mut content_h = body_galley.size().y;
                if let Some(sender_galley) = &sender_galley {
                    content_w = content_w.max(sender_galley.size().x);
                    content_h += sender_galley.size().y + 4.0;
                }
                let bubble_w = (content_w + 24.0).max(56.0).min(max_bubble);
                let bubble_h = content_h + 16.0;
                let (row, _) =
                    ui.allocate_exact_size(egui::vec2(width, bubble_h), egui::Sense::hover());
                let x = if is_mine {
                    row.right() - bubble_w - 4.0
                } else {
                    row.left() + 4.0
                };
                let bubble = egui::Rect::from_min_size(
                    egui::pos2(x, row.top()),
                    egui::vec2(bubble_w, bubble_h),
                );
                let painter = ui.painter();
                painter.rect_filled(bubble, egui::CornerRadius::same(14), bg);
                let mut cursor = bubble.min + egui::vec2(12.0, 8.0);
                if let Some(sender_galley) = sender_galley {
                    let sender_height = sender_galley.size().y;
                    painter.galley(cursor, sender_galley, ctx.token("accent-text"));
                    cursor.y += sender_height + 4.0;
                }
                painter.galley(cursor, body_galley, fg);
            }
        });
}

#[derive(Default)]
struct CanvasSessionState {
    node: Option<usize>,
    width: i64,
    height: i64,
}

static CANVAS_READY: std::sync::Mutex<CanvasSessionState> =
    std::sync::Mutex::new(CanvasSessionState {
        node: None,
        width: 0,
        height: 0,
    });

const CANVAS_KEYS: &[(egui::Key, &str)] = &[
    (egui::Key::ArrowLeft, "left"),
    (egui::Key::ArrowRight, "right"),
    (egui::Key::ArrowUp, "up"),
    (egui::Key::ArrowDown, "down"),
    (egui::Key::Escape, "escape"),
    (egui::Key::Enter, "enter"),
    (egui::Key::P, "p"),
    (egui::Key::R, "r"),
    (egui::Key::H, "h"),
];

fn canvas_number(value: &Value) -> Option<f32> {
    match value {
        Value::Int(value) => Some(*value as f32),
        _ => None,
    }
}

fn canvas_color(value: &Value) -> Option<egui::Color32> {
    let Value::Text(value) = value else {
        return None;
    };
    let hex = value.strip_prefix('#')?;
    let channel = |start: usize| u8::from_str_radix(hex.get(start..start + 2)?, 16).ok();
    if hex.len() == 6 {
        Some(egui::Color32::from_rgb(
            channel(0)?,
            channel(2)?,
            channel(4)?,
        ))
    } else if hex.len() == 8 {
        Some(egui::Color32::from_rgba_unmultiplied(
            channel(0)?,
            channel(2)?,
            channel(4)?,
            channel(6)?,
        ))
    } else {
        None
    }
}

fn canvas_anchor(value: &Value) -> Option<egui::Align2> {
    let Value::Text(value) = value else {
        return None;
    };
    Some(match value.as_str() {
        "lt" => egui::Align2::LEFT_TOP,
        "ct" => egui::Align2::CENTER_TOP,
        "rt" => egui::Align2::RIGHT_TOP,
        "lc" => egui::Align2::LEFT_CENTER,
        "cc" => egui::Align2::CENTER_CENTER,
        "rc" => egui::Align2::RIGHT_CENTER,
        "lb" => egui::Align2::LEFT_BOTTOM,
        "cb" => egui::Align2::CENTER_BOTTOM,
        "rb" => egui::Align2::RIGHT_BOTTOM,
        _ => return None,
    })
}

fn paint_canvas_frame(
    painter: &egui::Painter,
    origin: egui::Pos2,
    frame: &Value,
) -> Result<(), String> {
    let Value::List(commands) = frame else {
        return Err("frame must be a list of command lists".to_owned());
    };
    for (index, command) in commands.iter().enumerate() {
        let Value::List(parts) = command else {
            return Err(format!("command {index} is not a list"));
        };
        let Some(Value::Text(op)) = parts.first() else {
            return Err(format!("command {index} has no text op name"));
        };
        match op.as_str() {
            "rect" => {
                if parts.len() != 7 {
                    return Err(format!("rect command {index} needs 6 arguments"));
                }
                let (Some(x), Some(y), Some(width), Some(height), Some(color), Some(radius)) = (
                    canvas_number(&parts[1]),
                    canvas_number(&parts[2]),
                    canvas_number(&parts[3]),
                    canvas_number(&parts[4]),
                    canvas_color(&parts[5]),
                    canvas_number(&parts[6]),
                ) else {
                    return Err(format!("rect command {index} has invalid arguments"));
                };
                painter.rect_filled(
                    egui::Rect::from_min_size(
                        origin + egui::vec2(x, y),
                        egui::vec2(width.max(0.0), height.max(0.0)),
                    ),
                    egui::CornerRadius::same(radius.round().clamp(0.0, 255.0) as u8),
                    color,
                );
            }
            "line" => {
                if parts.len() != 7 {
                    return Err(format!("line command {index} needs 6 arguments"));
                }
                let (Some(x1), Some(y1), Some(x2), Some(y2), Some(color), Some(width)) = (
                    canvas_number(&parts[1]),
                    canvas_number(&parts[2]),
                    canvas_number(&parts[3]),
                    canvas_number(&parts[4]),
                    canvas_color(&parts[5]),
                    canvas_number(&parts[6]),
                ) else {
                    return Err(format!("line command {index} has invalid arguments"));
                };
                painter.line_segment(
                    [origin + egui::vec2(x1, y1), origin + egui::vec2(x2, y2)],
                    egui::Stroke::new(width.max(0.5), color),
                );
            }
            "arc" => {
                if parts.len() != 7 {
                    return Err(format!("arc command {index} needs 6 arguments"));
                }
                let (Some(cx), Some(cy), Some(radius), Some(start), Some(sweep), Some(color)) = (
                    canvas_number(&parts[1]),
                    canvas_number(&parts[2]),
                    canvas_number(&parts[3]),
                    canvas_number(&parts[4]),
                    canvas_number(&parts[5]),
                    canvas_color(&parts[6]),
                ) else {
                    return Err(format!("arc command {index} has invalid arguments"));
                };
                if radius <= 0.0 || sweep.abs() < 0.01 {
                    continue;
                }
                let center = origin + egui::vec2(cx, cy);
                if sweep.abs() >= 359.0 {
                    painter.circle_filled(center, radius, color);
                } else {
                    let steps = ((sweep.abs() / 8.0).ceil() as usize).clamp(8, 96);
                    let mut points = Vec::with_capacity(steps + 2);
                    points.push(center);
                    for step in 0..=steps {
                        let angle = (start + sweep * step as f32 / steps as f32).to_radians();
                        points.push(center + egui::vec2(angle.cos(), angle.sin()) * radius);
                    }
                    painter.add(egui::Shape::convex_polygon(
                        points,
                        color,
                        egui::Stroke::NONE,
                    ));
                }
            }
            "polygon" => {
                if parts.len() < 8 || parts.len() % 2 != 0 {
                    return Err(format!(
                        "polygon command {index} needs an even number of coordinates and a color"
                    ));
                }
                let Some(color) = canvas_color(parts.last().unwrap()) else {
                    return Err(format!("polygon command {index} has an invalid color"));
                };
                let mut points = Vec::new();
                for pair in parts[1..parts.len() - 1].as_chunks::<2>().0 {
                    let (Some(x), Some(y)) = (canvas_number(&pair[0]), canvas_number(&pair[1]))
                    else {
                        return Err(format!("polygon command {index} has an invalid coordinate"));
                    };
                    points.push(origin + egui::vec2(x, y));
                }
                painter.add(egui::Shape::convex_polygon(
                    points,
                    color,
                    egui::Stroke::NONE,
                ));
            }
            "text" => {
                if parts.len() != 7 {
                    return Err(format!("text command {index} needs 6 arguments"));
                }
                let Value::Text(text) = &parts[1] else {
                    return Err(format!("text command {index} has a non-text argument"));
                };
                let (Some(x), Some(y), Some(size), Some(color), Some(anchor)) = (
                    canvas_number(&parts[2]),
                    canvas_number(&parts[3]),
                    canvas_number(&parts[4]),
                    canvas_color(&parts[5]),
                    canvas_anchor(&parts[6]),
                ) else {
                    return Err(format!("text command {index} has invalid arguments"));
                };
                painter.text(
                    origin + egui::vec2(x, y),
                    anchor,
                    text,
                    egui::FontId::proportional(size),
                    color,
                );
            }
            _ => return Err(format!("unknown canvas command `{op}` in command {index}")),
        }
    }
    Ok(())
}

fn canvas_event(
    runtime: &mut Runtime,
    action: Option<&str>,
    event: Vec<Value>,
    width: i64,
    height: i64,
) {
    crate::canvas::publish_event(event, width, height);
    if let Some(action) = action
        && let Err(error) = runtime.perform(action)
    {
        eprintln!("apex-appbrowser: canvas action `{action}` failed: {error:#}");
    }
}

fn canvas_tick_enabled(runtime: &Runtime, node: &LayoutNode) -> bool {
    node.tick
        .as_deref()
        .is_some_and(|name| matches!(runtime.value(name), Some(Value::Bool(true))))
}

fn draw_canvas(ui: &mut egui::Ui, node: &LayoutNode, runtime: &mut Runtime) {
    let size = ui.available_size();
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let width = rect.width().round() as i64;
    let height = rect.height().round() as i64;
    let node_id = node as *const LayoutNode as usize;
    let action = node.action.as_deref();

    let (ready, resized) = {
        let mut session = CANVAS_READY
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let ready = session.node != Some(node_id);
        let resized = !ready && (session.width != width || session.height != height);
        if ready {
            session.node = Some(node_id);
        }
        session.width = width;
        session.height = height;
        (ready, resized)
    };

    if ready {
        canvas_event(
            runtime,
            action,
            vec![Value::Text("ready".to_owned())],
            width,
            height,
        );
    } else if resized {
        canvas_event(
            runtime,
            action,
            vec![Value::Text("resize".to_owned())],
            width,
            height,
        );
    }

    if response.clicked()
        && let Some(pointer) = response.interact_pointer_pos()
    {
        let x = (pointer.x - rect.left()).round() as i64;
        let y = (pointer.y - rect.top()).round() as i64;
        canvas_event(
            runtime,
            action,
            vec![Value::Text("tap".to_owned()), Value::Int(x), Value::Int(y)],
            width,
            height,
        );
    }

    if ui.memory(|memory| memory.focused().is_none()) {
        for (key, name) in CANVAS_KEYS {
            if ui.input(|input| input.key_pressed(*key)) {
                canvas_event(
                    runtime,
                    action,
                    vec![
                        Value::Text("key".to_owned()),
                        Value::Text((*name).to_owned()),
                    ],
                    width,
                    height,
                );
            }
        }
    }

    if canvas_tick_enabled(runtime, node) {
        let dt = ui
            .input(|input| input.stable_dt.clamp(0.0, 0.1) * 1000.0)
            .round() as i64;
        canvas_event(
            runtime,
            action,
            vec![Value::Text("tick".to_owned()), Value::Int(dt)],
            width,
            height,
        );
    }

    if let Some(frame) = node.bind.as_deref().and_then(|name| runtime.value(name)) {
        let painter = ui.painter().clone().with_clip_rect(rect);
        if let Err(error) = paint_canvas_frame(&painter, rect.min, frame) {
            eprintln!("apex-appbrowser: canvas frame error: {error}");
        }
    }

    let label = node.text.clone().unwrap_or_else(|| "Canvas".to_owned());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Image, true, &label));

    if canvas_tick_enabled(runtime, node) {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));
    }
}

fn draw_thumbnails(
    ui: &mut egui::Ui,
    node: &LayoutNode,
    ctx: &ViewContext<'_>,
    runtime: &mut Runtime,
) {
    let format = node.format.as_deref().and_then(|name| ctx.get(name));
    let color = ctx.text_color(format);
    let binding = node
        .bindings
        .as_deref()
        .unwrap_or_default()
        .split('|')
        .map(str::trim)
        .find(|name| !name.is_empty())
        .unwrap_or_default();
    let paths: Vec<String> = match runtime.value(binding) {
        Some(Value::List(items)) => items
            .iter()
            .filter_map(|item| match item {
                Value::Text(text) => Some(text.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    let selected = node
        .select
        .as_deref()
        .and_then(|name| runtime.int(name))
        .unwrap_or(-1);
    let disabled = disabled_mask(node, runtime);
    if paths.is_empty() {
        ui.colored_label(color, node.empty.as_deref().unwrap_or("No photos."));
        return;
    }
    let mut clicked: Option<usize> = None;
    let columns = ((ui.available_width() + THUMBNAIL_GAP) / (THUMBNAIL_WIDTH + THUMBNAIL_GAP))
        .floor()
        .max(1.0) as usize;
    for (row, chunk) in paths.chunks(columns).enumerate() {
        if row > 0 {
            ui.add_space(THUMBNAIL_GAP);
        }
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = THUMBNAIL_GAP;
            for (offset, path) in chunk.iter().enumerate() {
                let index = row * columns + offset;
                let label = std::path::Path::new(path)
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("image");
                ui.vertical(|ui| {
                    let is_disabled = disabled.get(index).copied().unwrap_or(false);
                    let previous_opacity = ui.opacity();
                    if ctx.themed && is_disabled {
                        ui.set_opacity(previous_opacity * 0.55);
                    }
                    ui.set_width(THUMBNAIL_WIDTH);
                    let file_size = std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
                    let decoded = image::open(path);
                    let mut dimension_label = None;
                    let response = match decoded {
                        Ok(image) => {
                            dimension_label =
                                Some(format!("{} × {}", image.width(), image.height()));
                            let thumb = image
                                .resize_to_fill(
                                    THUMBNAIL_WIDTH as u32,
                                    THUMBNAIL_HEIGHT as u32,
                                    image::imageops::FilterType::Triangle,
                                )
                                .to_rgba8();
                            let size = [thumb.width() as usize, thumb.height() as usize];
                            let pixels = thumb.into_raw();
                            let color_image =
                                egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
                            let texture = ui.ctx().load_texture(
                                format!("gallery-thumb:{path}"),
                                color_image,
                                egui::TextureOptions::LINEAR,
                            );
                            ui.add(
                                egui::Image::new(egui::load::SizedTexture::new(
                                    texture.id(),
                                    egui::vec2(size[0] as f32, size[1] as f32),
                                ))
                                .alt_text(label)
                                .sense(egui::Sense::click()),
                            )
                        }
                        Err(_) => {
                            ui.colored_label(
                                if ctx.themed && is_disabled {
                                    ctx.token("disabled-text")
                                } else {
                                    color
                                },
                                "Could not decode thumbnail",
                            );
                            ui.allocate_response(
                                egui::vec2(THUMBNAIL_WIDTH, THUMBNAIL_HEIGHT),
                                egui::Sense::click(),
                            )
                        }
                    };
                    let is_selected = selected == index as i64;
                    if ctx.themed {
                        let border_color = if is_disabled {
                            ctx.token("border")
                        } else if is_selected {
                            ctx.token("accent")
                        } else if response.hovered() {
                            ctx.token("border-strong")
                        } else {
                            ctx.token("border")
                        };
                        let width = if is_selected && !is_disabled {
                            2.0
                        } else {
                            1.0
                        };
                        let expand = if is_selected && !is_disabled {
                            2.0
                        } else {
                            0.0
                        };
                        ui.painter().rect_stroke(
                            response.rect.expand(expand),
                            4.0,
                            egui::Stroke::new(width, border_color),
                            egui::StrokeKind::Outside,
                        );
                    } else if is_selected {
                        ui.painter().rect_stroke(
                            response.rect.expand(2.0),
                            4.0,
                            egui::Stroke::new(2.0, color),
                            egui::StrokeKind::Outside,
                        );
                    }
                    if response.clicked() && !is_disabled {
                        clicked = Some(index);
                    }
                    let filename_color = if ctx.themed {
                        if is_disabled {
                            ctx.token("disabled-text")
                        } else {
                            ctx.token("text")
                        }
                    } else {
                        color
                    };
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(
                        egui::RichText::new(label)
                            .size(11.0)
                            .color(filename_color)
                            .variation("wght", 600.0),
                    );
                    if let Some(dimensions) = dimension_label {
                        let secondary = if ctx.themed {
                            ctx.token("text-muted")
                        } else {
                            color
                        };
                        let _ = egui::Sides::new().height(14.0).spacing(4.0).show(
                            ui,
                            |ui| {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(dimensions).size(10.0).color(secondary),
                                    )
                                    .selectable(false),
                                );
                            },
                            |ui| {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(format_thumbnail_size(file_size))
                                            .size(10.0)
                                            .color(secondary),
                                    )
                                    .selectable(false),
                                );
                            },
                        );
                    }
                    ui.set_opacity(previous_opacity);
                });
            }
        });
    }
    if let Some(index) = clicked {
        let _ = runtime.set_int(node.select.as_deref().unwrap_or_default(), index as i64);
        if let Some(action) = node.onselect.as_deref() {
            let _ = runtime.perform(action);
        }
    }
}

fn format_thumbnail_size(bytes: u64) -> String {
    if bytes >= 1_048_576 {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0)
    } else if bytes >= 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

fn draw_image(ui: &mut egui::Ui, node: &LayoutNode, ctx: &ViewContext<'_>, runtime: &Runtime) {
    let path = node
        .bind
        .as_deref()
        .and_then(|name| runtime.value(name))
        .and_then(Value::display_text)
        .unwrap_or_default();
    let format = node.format.as_deref().and_then(|name| ctx.get(name));
    let color = ctx.text_color(format);
    if path.is_empty() {
        ui.label(egui::RichText::new("No photo selected.").color(color));
        return;
    }
    let zoom_id = ui.make_persistent_id(("gallery-image-zoom", node as *const LayoutNode as usize));
    let mut zoom = ui
        .ctx()
        .data(|data| data.get_temp::<f32>(zoom_id).unwrap_or(1.0))
        .clamp(0.25, 4.0);
    let base_width = ui.available_width().max(120.0);
    let preview_min_height = if ctx.tall_image_preview { 360.0 } else { 220.0 };
    let available_preview_height = ui.available_height().clamp(preview_min_height, 520.0);
    let decoded = match image::open(&path) {
        Ok(image) => image,
        Err(error) => {
            ui.colored_label(color, format!("Could not decode image: {error}"));
            return;
        }
    };
    let base_height = if node.fill.as_deref() == Some("true") {
        (base_width * decoded.height() as f32 / decoded.width().max(1) as f32).max(120.0)
    } else {
        available_preview_height
    };
    let zoom_rect = ui.available_rect_before_wrap();
    if ui.rect_contains_pointer(zoom_rect) {
        let gesture = ui.input(|input| input.zoom_delta());
        if (gesture - 1.0).abs() > 0.01 {
            zoom = (zoom * gesture).clamp(0.25, 4.0);
        }
    }
    let before = zoom;
    ui.horizontal(|ui| {
        if ui.small_button("−").clicked() {
            zoom = (zoom / 1.25).max(0.25);
        }
        ui.label(format!("{:.0}%", zoom * 100.0));
        if ui.small_button("+").clicked() {
            zoom = (zoom * 1.25).min(4.0);
        }
        if ui.small_button("Fit").clicked() {
            zoom = 1.0;
        }
    });
    if (zoom - before).abs() > 0.001 {
        ui.ctx().data_mut(|data| data.insert_temp(zoom_id, zoom));
    }
    let max_width = (base_width * zoom).max(120.0);
    let max_height = (base_height * zoom).max(120.0);
    let rgba = decoded
        .resize(
            max_width as u32,
            max_height as u32,
            image::imageops::FilterType::Triangle,
        )
        .to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let pixels = rgba.into_raw();
    let image = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
    let texture = ui.ctx().load_texture(
        format!("gallery-image:{path}"),
        image,
        egui::TextureOptions::LINEAR,
    );
    egui::ScrollArea::both()
        .max_height(base_height)
        .min_scrolled_height(base_height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add(
                egui::Image::new(egui::load::SizedTexture::new(
                    texture.id(),
                    egui::vec2(size[0] as f32, size[1] as f32),
                ))
                .alt_text("Selected photo"),
            );
        });
}

fn draw_datatable(
    ui: &mut egui::Ui,
    node: &LayoutNode,
    ctx: &ViewContext<'_>,
    runtime: &mut Runtime,
) {
    let format = node.format.as_deref().and_then(|name| ctx.get(name));
    let color = ctx.text_color(format);
    let size = ctx.size(format);
    if ctx.themed {
        return draw_themed_datatable(ui, node, ctx, runtime);
    }
    let headers: Vec<&str> = node
        .headers
        .as_deref()
        .unwrap_or_default()
        .split('|')
        .map(str::trim)
        .filter(|header| !header.is_empty())
        .collect();
    let bindings: Vec<&str> = node
        .bindings
        .as_deref()
        .unwrap_or_default()
        .split('|')
        .map(str::trim)
        .filter(|binding| !binding.is_empty())
        .collect();
    let columns: Vec<Vec<String>> = bindings
        .iter()
        .map(|binding| match runtime.value(binding) {
            Some(Value::List(values)) => values
                .iter()
                .filter_map(|value| match value {
                    Value::Text(text) => Some(text.clone()),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        })
        .collect();
    let row_count = columns.iter().map(Vec::len).min().unwrap_or(0);
    let disabled = disabled_mask(node, runtime);
    let mut selected = node
        .select
        .as_deref()
        .and_then(|name| runtime.int(name))
        .unwrap_or(-1);
    let mut new_selection = None;

    if row_count == 0 {
        ui.label(
            egui::RichText::new(node.empty.as_deref().unwrap_or("No rows yet."))
                .size((size - 4.0).max(12.0))
                .color(Color32::from_rgba_unmultiplied(
                    color.r(),
                    color.g(),
                    color.b(),
                    150,
                )),
        );
        return;
    }

    let wide = ui.available_width() >= 640.0;
    let focus_id = ui.make_persistent_id(("apex-datatable", node as *const LayoutNode as usize));
    let mut focus_requested = false;
    let mut moved_with_keyboard = false;
    let mut activate_requested = false;

    if wide {
        let _focus_anchor = ui.interact(
            ui.available_rect_before_wrap(),
            focus_id,
            egui::Sense::focusable_noninteractive(),
        );
        if ui.memory(|memory| memory.has_focus(focus_id)) {
            ui.memory_mut(|memory| {
                memory.set_focus_lock_filter(
                    focus_id,
                    egui::EventFilter {
                        vertical_arrows: true,
                        ..Default::default()
                    },
                );
            });
            let (down, up, home, end, page_up, page_down, activate) = ui.input(|input| {
                (
                    input.key_pressed(egui::Key::ArrowDown),
                    input.key_pressed(egui::Key::ArrowUp),
                    input.key_pressed(egui::Key::Home),
                    input.key_pressed(egui::Key::End),
                    input.key_pressed(egui::Key::PageUp),
                    input.key_pressed(egui::Key::PageDown),
                    input.key_pressed(egui::Key::Enter),
                )
            });
            let movement = if down {
                Some(RowMove::Down)
            } else if up {
                Some(RowMove::Up)
            } else if home {
                Some(RowMove::Home)
            } else if end {
                Some(RowMove::End)
            } else if page_down {
                Some(RowMove::PageDown)
            } else if page_up {
                Some(RowMove::PageUp)
            } else {
                None
            };
            if let Some(movement) = movement
                && let Some(target) =
                    row_navigation_target(&disabled, row_count, selected, movement)
                && (target != selected || selected < 0)
            {
                selected = target;
                new_selection = Some(target);
                moved_with_keyboard = true;
            }
            if activate
                && selected >= 0
                && (selected as usize) < row_count
                && !disabled.get(selected as usize).copied().unwrap_or(false)
            {
                activate_requested = true;
            }
        }
    }

    let mut scroll_area = egui::ScrollArea::vertical();
    if ctx.short_desktop_tables {
        scroll_area = scroll_area
            .max_height(DESKTOP_DATATABLE_VIEWPORT_HEIGHT)
            .min_scrolled_height(DESKTOP_DATATABLE_VIEWPORT_HEIGHT)
            .auto_shrink([false, false]);
    } else {
        scroll_area = scroll_area.max_height(340.0).auto_shrink([false, true]);
    }
    scroll_area.show(ui, |ui| {
        if wide {
            egui::Frame::NONE
                .inner_margin(egui::Margin::symmetric(6, 3))
                .show(ui, |ui| {
                    ui.columns(headers.len(), |column_uis| {
                        for (column_ui, header) in column_uis.iter_mut().zip(&headers) {
                            column_ui.add(
                                egui::Label::new(
                                    egui::RichText::new(*header)
                                        .strong()
                                        .size((size * 0.78).max(12.0))
                                        .color(color),
                                )
                                .selectable(false),
                            );
                        }
                    });
                });
            ui.add_space(4.0);
            for index in 0..row_count {
                let is_selected = selected == index as i64;
                let is_disabled = disabled.get(index).copied().unwrap_or(false);
                let row_color = if is_disabled {
                    color.gamma_multiply(0.5)
                } else {
                    color
                };
                let fill = if is_disabled {
                    Color32::from_rgb(0x0b, 0x18, 0x27)
                } else if is_selected {
                    Color32::from_rgb(0x1f, 0x3b, 0x40)
                } else if index % 2 == 1 {
                    Color32::from_rgb(0x11, 0x18, 0x20)
                } else {
                    Color32::TRANSPARENT
                };
                let row = egui::Frame::NONE
                    .fill(fill)
                    .inner_margin(egui::Margin::symmetric(6, 3))
                    .show(ui, |ui| {
                        ui.columns(headers.len(), |column_uis| {
                            for (column_ui, column) in column_uis.iter_mut().zip(columns.iter()) {
                                column_ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(
                                            column.get(index).map(String::as_str).unwrap_or(""),
                                        )
                                        .size(size)
                                        .color(row_color),
                                    )
                                    .selectable(false),
                                );
                            }
                        });
                    });
                let response = row.response.interact(egui::Sense::click());
                let readable = headers
                    .iter()
                    .zip(&columns)
                    .map(|(header, column)| {
                        format!(
                            "{header}: {}",
                            column.get(index).map(String::as_str).unwrap_or("")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" · ");
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::accesskit::Role::Row,
                        true,
                        is_selected,
                        readable.clone(),
                    )
                });
                if response.clicked() && !is_disabled {
                    new_selection = Some(index as i64);
                    moved_with_keyboard = false;
                    focus_requested = true;
                }
                if moved_with_keyboard && is_selected {
                    response.scroll_to_me(Some(egui::Align::Center));
                }
            }
        } else {
            for index in 0..row_count {
                let is_disabled = disabled.get(index).copied().unwrap_or(false);
                let text = headers
                    .iter()
                    .zip(&columns)
                    .map(|(header, column)| {
                        format!(
                            "{header}: {}",
                            column.get(index).map(String::as_str).unwrap_or("")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                let response = ui.add(
                    egui::Button::selectable(
                        selected == index as i64,
                        egui::RichText::new(text).size(size).color(if is_disabled {
                            color.gamma_multiply(0.5)
                        } else {
                            color
                        }),
                    )
                    .min_size(egui::vec2(ui.available_width(), 0.0)),
                );
                if response.clicked() && !is_disabled {
                    new_selection = Some(index as i64);
                }
            }
        }
    });

    if let Some(index) = new_selection
        && let Some(select) = &node.select
    {
        if let Err(error) = runtime.set_int(select, index) {
            eprintln!("apex-appbrowser: cannot select datatable row: {error:#}");
        }
        if let Some(action) = &node.onselect
            && let Err(error) = runtime.perform(action)
        {
            eprintln!("apex-appbrowser: action `{action}` failed: {error:#}");
        }
        ui.ctx().request_repaint();
    }
    if activate_requested
        && let Some(action) = &node.action
        && let Err(error) = runtime.perform(action)
    {
        eprintln!("apex-appbrowser: action `{action}` failed: {error:#}");
    }
    if focus_requested {
        ui.memory_mut(|memory| memory.request_focus(focus_id));
    }
    if new_selection.is_some() || activate_requested || focus_requested {
        ui.ctx().request_repaint();
    }
}

#[derive(Clone, Copy)]
enum RowMove {
    Down,
    Up,
    Home,
    End,
    PageUp,
    PageDown,
}

fn disabled_mask(node: &LayoutNode, runtime: &Runtime) -> Vec<bool> {
    match node
        .disabled
        .as_deref()
        .and_then(|binding| runtime.value(binding))
    {
        Some(Value::List(values)) => values
            .iter()
            .map(|value| matches!(value, Value::Bool(true)))
            .collect(),
        _ => Vec::new(),
    }
}

fn next_enabled_row(disabled: &[bool], count: usize, start: isize, step: isize) -> Option<usize> {
    let mut index = start;
    while index >= 0 && (index as usize) < count {
        let candidate = index as usize;
        if !disabled.get(candidate).copied().unwrap_or(false) {
            return Some(candidate);
        }
        index += step;
    }
    None
}

fn row_navigation_target(
    disabled: &[bool],
    count: usize,
    selected: i64,
    movement: RowMove,
) -> Option<i64> {
    if count == 0 {
        return None;
    }
    let last = count as isize - 1;
    let (start, step) = match movement {
        RowMove::Down => (
            if selected < 0 {
                0
            } else {
                selected as isize + 1
            },
            1,
        ),
        RowMove::Up => (
            if selected < 0 {
                last
            } else {
                selected as isize - 1
            },
            -1,
        ),
        RowMove::Home => (0, 1),
        RowMove::End => (last, -1),
        RowMove::PageDown => (
            if selected < 0 {
                0
            } else {
                (selected as isize + 10).min(last)
            },
            1,
        ),
        RowMove::PageUp => (
            if selected < 0 {
                last
            } else {
                (selected as isize - 10).max(0)
            },
            -1,
        ),
    };
    next_enabled_row(disabled, count, start, step).map(|index| index as i64)
}

fn draw_themed_datatable(
    ui: &mut egui::Ui,
    node: &LayoutNode,
    ctx: &ViewContext<'_>,
    runtime: &mut Runtime,
) {
    let format = node.format.as_deref().and_then(|name| ctx.get(name));
    let text = ctx.text_color(format);
    let size = ctx.size(format);
    let headers: Vec<&str> = node
        .headers
        .as_deref()
        .unwrap_or_default()
        .split('|')
        .map(str::trim)
        .filter(|header| !header.is_empty())
        .collect();
    let bindings: Vec<&str> = node
        .bindings
        .as_deref()
        .unwrap_or_default()
        .split('|')
        .map(str::trim)
        .filter(|binding| !binding.is_empty())
        .collect();
    let alignment: Vec<&str> = node
        .align
        .as_deref()
        .map(|align| align.split('|').map(str::trim).collect())
        .unwrap_or_default();
    let column_layout = |column: usize| {
        if alignment.get(column).copied() == Some("right") {
            egui::Layout::right_to_left(egui::Align::Center)
        } else {
            egui::Layout::left_to_right(egui::Align::Center)
        }
    };
    let columns: Vec<Vec<String>> = bindings
        .iter()
        .map(|binding| match runtime.value(binding) {
            Some(Value::List(values)) => values
                .iter()
                .filter_map(|value| match value {
                    Value::Text(text) => Some(text.clone()),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        })
        .collect();
    let row_count = columns.iter().map(Vec::len).min().unwrap_or(0);
    let disabled = disabled_mask(node, runtime);

    if row_count == 0 {
        egui::Frame::NONE
            .fill(ctx.token("surface-muted"))
            .corner_radius(12)
            .inner_margin(egui::Margin::symmetric(16, 14))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(node.empty.as_deref().unwrap_or("No rows yet."))
                        .size(size)
                        .color(ctx.token("text-muted")),
                );
            });
        return;
    }

    let mut selected = node
        .select
        .as_deref()
        .and_then(|name| runtime.int(name))
        .unwrap_or(-1);
    let mut new_selection = None;
    let mut activate_requested = false;
    let mut focus_requested = false;
    let mut moved_with_keyboard = false;
    let wide = ui.available_width() >= 640.0;
    let focus_id =
        ui.make_persistent_id(("apex-datatable-themed", node as *const LayoutNode as usize));

    if wide {
        let _focus_anchor = ui.interact(
            ui.available_rect_before_wrap(),
            focus_id,
            egui::Sense::focusable_noninteractive(),
        );
        if ui.memory(|memory| memory.has_focus(focus_id)) {
            ui.memory_mut(|memory| {
                memory.set_focus_lock_filter(
                    focus_id,
                    egui::EventFilter {
                        vertical_arrows: true,
                        ..Default::default()
                    },
                );
            });
            let (down, up, home, end, page_up, page_down, activate) = ui.input(|input| {
                (
                    input.key_pressed(egui::Key::ArrowDown),
                    input.key_pressed(egui::Key::ArrowUp),
                    input.key_pressed(egui::Key::Home),
                    input.key_pressed(egui::Key::End),
                    input.key_pressed(egui::Key::PageUp),
                    input.key_pressed(egui::Key::PageDown),
                    input.key_pressed(egui::Key::Enter),
                )
            });
            let movement = if down {
                Some(RowMove::Down)
            } else if up {
                Some(RowMove::Up)
            } else if home {
                Some(RowMove::Home)
            } else if end {
                Some(RowMove::End)
            } else if page_down {
                Some(RowMove::PageDown)
            } else if page_up {
                Some(RowMove::PageUp)
            } else {
                None
            };
            if let Some(movement) = movement
                && let Some(target) =
                    row_navigation_target(&disabled, row_count, selected, movement)
                && (target != selected || selected < 0)
            {
                selected = target;
                new_selection = Some(target);
                moved_with_keyboard = true;
            }
            if activate
                && selected >= 0
                && (selected as usize) < row_count
                && !disabled.get(selected as usize).copied().unwrap_or(false)
            {
                activate_requested = true;
            }
        }
    }

    let focused = wide && ui.memory(|memory| memory.has_focus(focus_id));
    let border = ctx.token("border");
    let selection_bg = ctx.token("selection");
    let selection_text = ctx.token("selection-text");
    let hover_layer = if ctx.mode == ThemeMode::Dark {
        Color32::from_white_alpha(10)
    } else {
        Color32::from_black_alpha(9)
    };
    let pressed_layer = if ctx.mode == ThemeMode::Dark {
        Color32::from_white_alpha(22)
    } else {
        Color32::from_black_alpha(18)
    };
    let card_radius = egui::CornerRadius::same(12);
    let card = egui::Frame::NONE
        .fill(ctx.token("surface"))
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(card_radius)
        .inner_margin(egui::Margin::same(0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            if wide {
                let total_width = ui.available_width();
                let usable_width = (total_width - 32.0).max(0.0);
                let cell_width = usable_width / headers.len().max(1) as f32;
                let header_frame = egui::Frame::NONE
                    .fill(ctx.token("surface-muted"))
                    .corner_radius(egui::CornerRadius {
                        nw: 12,
                        ne: 12,
                        sw: 0,
                        se: 0,
                    })
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        let response = ui.allocate_ui_with_layout(
                            egui::vec2(total_width, 38.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.set_min_width(total_width);
                                ui.add_space(16.0);
                                for (column, header) in headers.iter().enumerate() {
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(cell_width, 38.0),
                                        column_layout(column),
                                        |ui| {
                                            ui.set_min_size(egui::vec2(cell_width, 38.0));
                                            ui.add(
                                                egui::Label::new(
                                                    egui::RichText::new(*header)
                                                        .strong()
                                                        .size((size * 0.78).max(12.0))
                                                        .color(ctx.token("text-muted")),
                                                )
                                                .truncate()
                                                .selectable(false),
                                            );
                                        },
                                    );
                                }
                            },
                        );
                        response.response
                    });
                ui.painter().hline(
                    header_frame.response.rect.x_range(),
                    header_frame.response.rect.bottom(),
                    egui::Stroke::new(1.0, border),
                );

                let mut scroll_area = egui::ScrollArea::vertical().id_salt((
                    "apex-datatable-themed-scroll",
                    node as *const LayoutNode as usize,
                ));
                if ctx.short_desktop_tables {
                    scroll_area = scroll_area
                        .max_height(DESKTOP_DATATABLE_VIEWPORT_HEIGHT)
                        .min_scrolled_height(DESKTOP_DATATABLE_VIEWPORT_HEIGHT)
                        .auto_shrink([false, false]);
                } else {
                    scroll_area = scroll_area.max_height(336.0).auto_shrink([false, true]);
                }
                scroll_area.show(ui, |ui| {
                    ui.set_min_width(total_width);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for index in 0..row_count {
                        let is_selected = selected == index as i64;
                        let is_disabled = disabled.get(index).copied().unwrap_or(false);
                        let row_fill = if is_disabled {
                            ctx.token("disabled-surface")
                        } else if is_selected {
                            selection_bg
                        } else {
                            Color32::TRANSPARENT
                        };
                        let row_text = if is_disabled {
                            ctx.token("disabled-text")
                        } else if is_selected {
                            selection_text
                        } else {
                            text
                        };
                        let row = egui::Frame::NONE.fill(row_fill).show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            let response = ui.allocate_ui_with_layout(
                                egui::vec2(total_width, 42.0),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.set_min_width(total_width);
                                    ui.add_space(16.0);
                                    for (column_index, column) in columns.iter().enumerate() {
                                        ui.allocate_ui_with_layout(
                                            egui::vec2(cell_width, 42.0),
                                            column_layout(column_index),
                                            |ui| {
                                                ui.set_min_size(egui::vec2(cell_width, 42.0));
                                                ui.add(
                                                    egui::Label::new(
                                                        egui::RichText::new(
                                                            column
                                                                .get(index)
                                                                .map(String::as_str)
                                                                .unwrap_or(""),
                                                        )
                                                        .size(size)
                                                        .color(row_text),
                                                    )
                                                    .truncate()
                                                    .selectable(false),
                                                );
                                            },
                                        );
                                    }
                                },
                            );
                            response.response
                        });
                        let response = row.response.interact(egui::Sense::click());
                        let rect = response.rect;
                        if !is_disabled && response.is_pointer_button_down_on() {
                            ui.painter().rect_filled(rect, 0.0, pressed_layer);
                        } else if !is_disabled && response.hovered() && !is_selected {
                            ui.painter().rect_filled(rect, 0.0, hover_layer);
                        }
                        if is_selected && !is_disabled {
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(
                                    rect.left_top() + egui::vec2(6.0, 9.0),
                                    egui::vec2(3.0, (rect.height() - 18.0).max(0.0)),
                                ),
                                2.0,
                                ctx.token("accent"),
                            );
                        }
                        ui.painter().hline(
                            rect.x_range(),
                            rect.bottom(),
                            egui::Stroke::new(1.0, border),
                        );
                        let readable = headers
                            .iter()
                            .zip(&columns)
                            .map(|(header, column)| {
                                format!(
                                    "{header}: {}",
                                    column.get(index).map(String::as_str).unwrap_or("")
                                )
                            })
                            .collect::<Vec<_>>()
                            .join(" · ");
                        response.widget_info(|| {
                            egui::WidgetInfo::selected(
                                egui::accesskit::Role::Row,
                                true,
                                is_selected,
                                readable.clone(),
                            )
                        });
                        if response.clicked() && !is_disabled {
                            new_selection = Some(index as i64);
                            moved_with_keyboard = false;
                            focus_requested = true;
                        }
                        if moved_with_keyboard && is_selected {
                            response.scroll_to_me(Some(egui::Align::Center));
                        }
                    }
                });
            } else {
                egui::ScrollArea::vertical()
                    .id_salt((
                        "apex-datatable-themed-cards",
                        node as *const LayoutNode as usize,
                    ))
                    .max_height(420.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 8.0;
                        for index in 0..row_count {
                            let is_selected = selected == index as i64;
                            let is_disabled = disabled.get(index).copied().unwrap_or(false);
                            let mut frame = egui::Frame::NONE
                                .fill(if is_disabled {
                                    ctx.token("disabled-surface")
                                } else if is_selected {
                                    selection_bg
                                } else {
                                    ctx.token("surface")
                                })
                                .corner_radius(THEMED_CONTROL_RADIUS)
                                .stroke(egui::Stroke::new(1.0, border))
                                .inner_margin(egui::Margin::symmetric(12, 10));
                            if is_selected && !is_disabled {
                                frame = frame.stroke(egui::Stroke::new(1.0, ctx.token("accent")));
                            }
                            let card = frame.show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.vertical(|ui| {
                                    let value_color = if is_disabled {
                                        ctx.token("disabled-text")
                                    } else if is_selected {
                                        selection_text
                                    } else {
                                        text
                                    };
                                    if headers.len() == 1 {
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(
                                                    columns[0]
                                                        .get(index)
                                                        .map(String::as_str)
                                                        .unwrap_or(""),
                                                )
                                                .size(size)
                                                .color(value_color),
                                            )
                                            .selectable(false),
                                        );
                                    } else {
                                        for (header, column) in headers.iter().zip(&columns) {
                                            ui.horizontal(|ui| {
                                                ui.add_sized(
                                                    egui::vec2(96.0, 22.0),
                                                    egui::Label::new(
                                                        egui::RichText::new(*header)
                                                            .size(12.0)
                                                            .color(if is_disabled {
                                                                ctx.token("disabled-text")
                                                            } else if is_selected {
                                                                selection_text
                                                            } else {
                                                                ctx.token("text-muted")
                                                            }),
                                                    )
                                                    .selectable(false),
                                                );
                                                ui.add(
                                                    egui::Label::new(
                                                        egui::RichText::new(
                                                            column
                                                                .get(index)
                                                                .map(String::as_str)
                                                                .unwrap_or(""),
                                                        )
                                                        .size(size)
                                                        .color(value_color),
                                                    )
                                                    .selectable(false),
                                                );
                                            });
                                        }
                                    }
                                });
                            });
                            let response = card.response.interact(egui::Sense::click());
                            if response.clicked() && !is_disabled {
                                new_selection = Some(index as i64);
                                focus_requested = true;
                            }
                        }
                    });
            }
        });

    if focused {
        ui.painter().rect_stroke(
            card.response.rect.expand(2.0),
            egui::CornerRadius::same(14),
            egui::Stroke::new(2.0, ctx.token("focus-ring")),
            egui::StrokeKind::Outside,
        );
    }

    if let Some(index) = new_selection
        && let Some(select) = &node.select
    {
        if let Err(error) = runtime.set_int(select, index) {
            eprintln!("apex-appbrowser: cannot select datatable row: {error:#}");
        }
        if let Some(action) = &node.onselect
            && let Err(error) = runtime.perform(action)
        {
            eprintln!("apex-appbrowser: action `{action}` failed: {error:#}");
        }
        ui.ctx().request_repaint();
    }
    if activate_requested
        && let Some(action) = &node.action
        && let Err(error) = runtime.perform(action)
    {
        eprintln!("apex-appbrowser: action `{action}` failed: {error:#}");
    }
    if focus_requested {
        ui.memory_mut(|memory| memory.request_focus(focus_id));
    }
    if new_selection.is_some() || activate_requested || focus_requested {
        ui.ctx().request_repaint();
    }
}

fn draw_webview(ui: &mut egui::Ui, node: &LayoutNode, ctx: &ViewContext<'_>, runtime: &Runtime) {
    let text_color = ctx.text_color(None);
    if !ctx.webview_allowed {
        ui.label(
            egui::RichText::new(
                "In-app web pages are off for this run. Reopen the app and turn on In-app web pages in App Review.",
            )
            .size(14.0)
            .color(text_color),
        );
        return;
    }
    let url = node
        .bind
        .as_deref()
        .and_then(|binding| match runtime.value(binding) {
            Some(Value::Text(url)) => Some(url.trim().to_owned()),
            _ => None,
        })
        .unwrap_or_default();
    if url.is_empty() || !url::Url::parse(&url).is_ok_and(|url| url.scheme() == "https") {
        ui.label(
            egui::RichText::new("This web view needs an HTTPS page address.")
                .size(14.0)
                .color(text_color),
        );
        return;
    }
    let size = if node.fill.as_deref() == Some("true") {
        ui.available_size()
    } else {
        egui::vec2(ui.available_width(), 360.0)
    };
    let size = egui::vec2(size.x.max(1.0), size.y.max(1.0));
    let id = ui.make_persistent_id(("apex-webview", node as *const LayoutNode as usize));
    ui.add(egui::EmbeddedView::new(id).size(size));
    ctx.webviews.borrow_mut().push(WebViewSurface { id, url });
}

fn draw_table(ui: &mut egui::Ui, node: &LayoutNode, ctx: &ViewContext<'_>, runtime: &mut Runtime) {
    let format = node.format.as_deref().and_then(|name| ctx.get(name));
    let color = ctx.text_color(format);
    let size = ctx.size(format);
    let background = ctx.background_color(format).unwrap_or_else(|| {
        if ctx.themed {
            ctx.token("surface")
        } else {
            rgb(DEFAULT_BUTTON_BACKGROUND)
        }
    });

    let items: Vec<String> = match node
        .bind
        .as_deref()
        .and_then(|binding| runtime.value(binding))
    {
        Some(Value::List(values)) => values
            .iter()
            .filter_map(|value| match value {
                Value::Text(text) => Some(text.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    let checks: Vec<bool> = match node
        .checked
        .as_deref()
        .and_then(|binding| runtime.value(binding))
    {
        Some(Value::List(values)) => values
            .iter()
            .map(|value| matches!(value, Value::Bool(true)))
            .collect(),
        _ => Vec::new(),
    };
    let badges: Vec<String> = match node
        .badge
        .as_deref()
        .and_then(|binding| runtime.value(binding))
    {
        Some(Value::List(values)) => values
            .iter()
            .filter_map(|value| match value {
                Value::Text(text) => Some(text.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    let disabled = disabled_mask(node, runtime);
    let mut selected = node
        .select
        .as_deref()
        .and_then(|name| runtime.int(name))
        .unwrap_or(-1);
    let focus_id = ui.make_persistent_id(("apex-table", node as *const LayoutNode as usize));
    let mut next_selection = None;
    let mut toggle_index = None;
    let mut cycle_index = None;
    let mut delete_pressed = false;
    let mut focus_requested = false;
    let mut moved_with_keyboard = false;

    let _focus_anchor = ui.interact(
        ui.available_rect_before_wrap(),
        focus_id,
        egui::Sense::focusable_noninteractive(),
    );

    if ui.memory(|memory| memory.has_focus(focus_id)) {
        ui.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                focus_id,
                egui::EventFilter {
                    vertical_arrows: true,
                    ..Default::default()
                },
            );
        });
        let (down, up, activate, remove) = ui.input(|input| {
            (
                input.key_pressed(egui::Key::ArrowDown),
                input.key_pressed(egui::Key::ArrowUp),
                input.key_pressed(egui::Key::Space) || input.key_pressed(egui::Key::Enter),
                input.key_pressed(egui::Key::Delete) || input.key_pressed(egui::Key::Backspace),
            )
        });
        if !items.is_empty() && (down || up) {
            let movement = if down { RowMove::Down } else { RowMove::Up };
            if let Some(target) = row_navigation_target(&disabled, items.len(), selected, movement)
                && target != selected
            {
                next_selection = Some(target);
                selected = target;
                moved_with_keyboard = true;
            }
        }
        if activate
            && selected >= 0
            && (selected as usize) < items.len()
            && !disabled.get(selected as usize).copied().unwrap_or(false)
        {
            toggle_index = Some(selected);
        }
        if remove
            && selected >= 0
            && (selected as usize) < items.len()
            && !disabled.get(selected as usize).copied().unwrap_or(false)
        {
            delete_pressed = true;
        }
    }

    let available_width = ui.available_width();
    let available_height = ui.available_height().max(160.0);
    let card_border = if ctx.themed {
        ctx.token("border")
    } else {
        Color32::from_rgb(0x19, 0x2c, 0x43)
    };
    let card = egui::Frame::NONE
        .fill(background)
        .corner_radius(if ctx.themed { 12 } else { 18 })
        .stroke(egui::Stroke::new(1.0, card_border))
        .inner_margin(egui::Margin {
            left: 8,
            right: 8,
            top: 8,
            bottom: 8,
        });

    card.show(ui, |ui| {
        ui.set_min_width((available_width - 16.0).max(0.0));
        if !ctx.short_desktop_tables {
            ui.set_min_height((available_height - 16.0).max(0.0));
        }
        let header_color = if ctx.themed {
            ctx.token("text-muted")
        } else {
            Color32::from_rgb(0x6e, 0x86, 0xa3)
        };
        let row_margin_x = 14.0;
        let badge_width = 104.0;
        let action_width = 124.0;
        let column_gap = 14.0;
        let heading_width = ui.available_width();
        let heading_title_width =
            (heading_width - row_margin_x * 2.0 - badge_width - action_width - column_gap * 2.0)
                .max(80.0);
        ui.horizontal(|ui| {
            ui.add_space(row_margin_x);
            ui.spacing_mut().item_spacing.x = column_gap;
            for (label, width) in [
                ("PRIORITY", badge_width),
                ("TASK", heading_title_width),
                ("STATUS", action_width),
            ] {
                ui.allocate_ui_with_layout(
                    egui::vec2(width, 18.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.set_min_size(egui::vec2(width, 18.0));
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(label).size(12.0).color(header_color),
                            )
                            .selectable(false),
                        );
                    },
                );
            }
        });
        ui.add_space(6.0);
        let mut scroll_area = egui::ScrollArea::vertical()
            .id_salt(("apex-table-scroll", node as *const LayoutNode as usize));
        if ctx.short_desktop_tables {
            scroll_area = scroll_area
                .max_height(DESKTOP_TASK_TABLE_VIEWPORT_HEIGHT)
                .min_scrolled_height(DESKTOP_TASK_TABLE_VIEWPORT_HEIGHT);
        }
        scroll_area.auto_shrink([false, false]).show(ui, |ui| {
            let muted = if ctx.themed {
                ctx.token("text-muted")
            } else {
                Color32::from_rgb(0x85, 0x99, 0xb3)
            };
            if items.is_empty() {
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), ui.available_height().max(100.0)),
                    egui::Layout::top_down(egui::Align::Center),
                    |ui| {
                        ui.add_space(30.0);
                        let empty = node.empty.as_deref().unwrap_or("Nothing on your list yet.");
                        ui.add(
                            egui::Label::new(egui::RichText::new(empty).size(size + 4.0).color(
                                if ctx.themed {
                                    color
                                } else {
                                    Color32::from_rgb(0xdb, 0xe6, 0xf4)
                                },
                            ))
                            .selectable(false),
                        );
                        ui.add_space(6.0);
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new("Add a task above to get started.")
                                    .size(16.0)
                                    .color(muted),
                            )
                            .selectable(false),
                        );
                    },
                );
            } else {
                ui.spacing_mut().item_spacing.y = 7.0;
                let row_width = ui.available_width();
                let title_width = (row_width
                    - row_margin_x * 2.0
                    - badge_width
                    - action_width
                    - column_gap * 2.0)
                    .max(80.0);

                for (index, item) in items.iter().enumerate() {
                    let checked = checks.get(index).copied().unwrap_or(false);
                    let is_selected = selected == index as i64;
                    let is_disabled = disabled.get(index).copied().unwrap_or(false);
                    let badge = badges.get(index).map(String::as_str).unwrap_or("Normal");
                    let (badge_background, badge_color) = if is_disabled && ctx.themed {
                        (ctx.token("disabled-surface"), ctx.token("disabled-text"))
                    } else if ctx.themed {
                        themed_priority_colors(badge, ctx)
                    } else {
                        priority_colors(badge)
                    };

                    let (row_background, row_border) = if is_disabled {
                        if ctx.themed {
                            (
                                ctx.token("disabled-surface"),
                                egui::Stroke::new(1.0, ctx.token("border")),
                            )
                        } else {
                            (
                                Color32::from_rgb(0x0b, 0x18, 0x27),
                                egui::Stroke::new(1.0, Color32::from_rgb(0x14, 0x26, 0x36)),
                            )
                        }
                    } else if is_selected {
                        if ctx.themed {
                            (
                                ctx.token("selection"),
                                egui::Stroke::new(1.0, ctx.token("accent")),
                            )
                        } else {
                            (
                                Color32::from_rgb(0x16, 0x35, 0x49),
                                egui::Stroke::new(1.0, Color32::from_rgb(0x2c, 0x76, 0x86)),
                            )
                        }
                    } else if checked {
                        if ctx.themed {
                            (
                                ctx.token("surface-muted"),
                                egui::Stroke::new(1.0, ctx.token("border")),
                            )
                        } else {
                            (
                                Color32::from_rgb(0x0b, 0x18, 0x27),
                                egui::Stroke::new(1.0, Color32::from_rgb(0x14, 0x26, 0x36)),
                            )
                        }
                    } else {
                        if ctx.themed {
                            (
                                ctx.token("surface"),
                                egui::Stroke::new(1.0, ctx.token("border")),
                            )
                        } else {
                            (
                                Color32::from_rgb(0x10, 0x21, 0x35),
                                egui::Stroke::new(1.0, Color32::from_rgb(0x16, 0x2b, 0x40)),
                            )
                        }
                    };
                    let title_color = if is_disabled && ctx.themed {
                        ctx.token("disabled-text")
                    } else if checked {
                        if ctx.themed {
                            ctx.token("text-muted")
                        } else {
                            Color32::from_rgb(0x7c, 0x90, 0xa8)
                        }
                    } else {
                        color
                    };
                    let mut title_text = egui::RichText::new(item).size(size).color(title_color);
                    if checked {
                        title_text = title_text.strikethrough();
                    }
                    let (done_label, done_background, done_color) = if checked {
                        (
                            "Reopen",
                            if ctx.themed {
                                ctx.token("accent-subtle")
                            } else {
                                Color32::from_rgb(0x1e, 0x3a, 0x5f)
                            },
                            if ctx.themed {
                                ctx.token("accent-text")
                            } else {
                                Color32::from_rgb(0x60, 0xa5, 0xfa)
                            },
                        )
                    } else {
                        (
                            "Mark done",
                            if ctx.themed {
                                ctx.token("surface-muted")
                            } else {
                                Color32::from_rgb(0x18, 0x2c, 0x43)
                            },
                            if ctx.themed {
                                ctx.token("text")
                            } else {
                                Color32::from_rgb(0xd9, 0xe6, 0xf3)
                            },
                        )
                    };
                    let (done_background, done_color) = if is_disabled && ctx.themed {
                        (ctx.token("disabled-surface"), ctx.token("disabled-text"))
                    } else {
                        (done_background, done_color)
                    };

                    let row_frame = egui::Frame::NONE
                        .fill(row_background)
                        .corner_radius(if ctx.themed {
                            THEMED_CONTROL_RADIUS
                        } else {
                            12
                        })
                        .stroke(row_border)
                        .inner_margin(egui::Margin {
                            left: row_margin_x as i8,
                            right: row_margin_x as i8,
                            top: 8,
                            bottom: 8,
                        });
                    let row_response = row_frame.show(ui, |ui| {
                        ui.set_min_width(row_width - row_margin_x * 2.0);
                        ui.spacing_mut().item_spacing.x = column_gap;
                        ui.horizontal(|ui| {
                            let badge_response = ui.add_enabled(
                                !is_disabled,
                                egui::Button::new(
                                    egui::RichText::new(badge).size(14.0).color(badge_color),
                                )
                                .min_size(egui::vec2(badge_width, 30.0))
                                .fill(badge_background)
                                .stroke(egui::Stroke::NONE)
                                .corner_radius(if ctx.themed { THEMED_CONTROL_RADIUS } else { 9 }),
                            );
                            if badge_response.clicked() && !is_disabled {
                                next_selection = Some(index as i64);
                                cycle_index = Some(index as i64);
                                focus_requested = true;
                            }

                            let _ = ui.allocate_ui_with_layout(
                                egui::vec2(title_width, 30.0),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.set_min_size(egui::vec2(title_width, 30.0));
                                    ui.add(
                                        egui::Label::new(title_text).truncate().selectable(false),
                                    );
                                },
                            );

                            let done_response = ui.add_enabled(
                                !is_disabled,
                                egui::Button::new(
                                    egui::RichText::new(done_label).size(15.0).color(done_color),
                                )
                                .min_size(egui::vec2(action_width, 30.0))
                                .fill(done_background)
                                .stroke(egui::Stroke::NONE)
                                .corner_radius(if ctx.themed { THEMED_CONTROL_RADIUS } else { 9 }),
                            );
                            if done_response.clicked() && !is_disabled {
                                next_selection = Some(index as i64);
                                toggle_index = Some(index as i64);
                                focus_requested = true;
                            }
                        });
                    });
                    // Hit-test the row here instead of calling
                    // `row_response.response.interact`: a second egui
                    // interaction steals clicks from the badge/done button.
                    let row_clicked = ui.input(|input| {
                        input.pointer.primary_clicked()
                            && input.pointer.interact_pos().is_some_and(|position| {
                                row_response.response.rect.contains(position)
                            })
                    });
                    if row_clicked && !is_disabled {
                        next_selection = Some(index as i64);
                        focus_requested = true;
                    }

                    if moved_with_keyboard && is_selected {
                        row_response
                            .response
                            .scroll_to_me(Some(egui::Align::Center));
                    }
                }
            }
        });
    });

    if let Some(index) = next_selection {
        if let Some(selection) = &node.select
            && let Err(error) = runtime.set_int(selection, index)
        {
            eprintln!("apex-appbrowser: cannot select table row: {error:#}");
        }
        if let Some(action) = &node.onselect
            && let Err(error) = runtime.perform(action)
        {
            eprintln!("apex-appbrowser: action `{action}` failed: {error:#}");
        }
    }
    if let Some(index) = toggle_index {
        if let Some(selection) = &node.select
            && let Err(error) = runtime.set_int(selection, index)
        {
            eprintln!("apex-appbrowser: cannot select table row: {error:#}");
        }
        if let Some(action) = &node.toggle
            && let Err(error) = runtime.perform(action)
        {
            eprintln!("apex-appbrowser: action `{action}` failed: {error:#}");
        }
    }
    if let Some(index) = cycle_index {
        if let Some(selection) = &node.select
            && let Err(error) = runtime.set_int(selection, index)
        {
            eprintln!("apex-appbrowser: cannot select table row: {error:#}");
        }
        if let Some(action) = &node.cycle
            && let Err(error) = runtime.perform(action)
        {
            eprintln!("apex-appbrowser: action `{action}` failed: {error:#}");
        }
    }
    if delete_pressed
        && let Some(action) = &node.delete
        && let Err(error) = runtime.perform(action)
    {
        eprintln!("apex-appbrowser: action `{action}` failed: {error:#}");
    }

    if focus_requested {
        ui.memory_mut(|memory| memory.request_focus(focus_id));
    }
    if next_selection.is_some()
        || toggle_index.is_some()
        || cycle_index.is_some()
        || delete_pressed
        || focus_requested
    {
        ui.ctx().request_repaint();
    }
}

fn priority_colors(label: &str) -> (Color32, Color32) {
    match label.to_ascii_lowercase().as_str() {
        "high" => (
            Color32::from_rgb(0x4b, 0x20, 0x31),
            Color32::from_rgb(0xfe, 0xcd, 0xd3),
        ),
        "low" => (
            Color32::from_rgb(0x13, 0x3b, 0x38),
            Color32::from_rgb(0x99, 0xf6, 0xe4),
        ),
        _ => (
            Color32::from_rgb(0x18, 0x32, 0x4a),
            Color32::from_rgb(0xba, 0xe6, 0xfd),
        ),
    }
}

fn themed_priority_colors(label: &str, ctx: &ViewContext<'_>) -> (Color32, Color32) {
    match label.to_ascii_lowercase().as_str() {
        "high" => (ctx.token("danger-subtle"), ctx.token("danger")),
        "low" => (ctx.token("success-subtle"), ctx.token("success")),
        _ => (ctx.token("accent-subtle"), ctx.token("accent-text")),
    }
}

fn rgb(color: Rgb) -> Color32 {
    Color32::from_rgb(color.r, color.g, color.b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_navigation_skips_disabled_rows() {
        let disabled = [false, true, false, false];
        assert_eq!(
            row_navigation_target(&disabled, 4, -1, RowMove::Down),
            Some(0)
        );
        assert_eq!(
            row_navigation_target(&disabled, 4, 0, RowMove::Down),
            Some(2)
        );
        assert_eq!(row_navigation_target(&disabled, 4, 2, RowMove::Up), Some(0));
        assert_eq!(
            row_navigation_target(&disabled, 4, -1, RowMove::End),
            Some(3)
        );
        assert_eq!(
            row_navigation_target(&[true, true], 2, -1, RowMove::Down),
            None
        );
    }

    #[test]
    fn thumbnail_file_size_labels_are_compact() {
        assert_eq!(format_thumbnail_size(512), "512 B");
        assert_eq!(format_thumbnail_size(38_369), "37.5 KB");
        assert_eq!(format_thumbnail_size(1_234_567), "1.2 MB");
    }
}
