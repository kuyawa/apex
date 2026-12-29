use eframe::egui::{self, Color32};

use crate::apf::{Formats, Rgb};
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
const STACK_GAP: f32 = 18.0;
const ROW_GAP: f32 = 12.0;
const INPUT_WIDTH: f32 = 832.0;
const LIST_WIDTH: f32 = 504.0;
const LIST_ROW_HEIGHT: f32 = 32.0;
const LIST_MAX_HEIGHT: f32 = 160.0;
const ROW_HEIGHT: f32 = 42.0;

/// Render the prototype scene through eframe/egui.
///
/// egui is only the temporary drawing backend. AppView owns the scene semantics
/// (nodes, bindings, actions, and format references) and the egui calls sit
/// behind this module.
pub fn draw(ui: &mut egui::Ui, layout: &LayoutNode, formats: &Formats, runtime: &mut Runtime) {
    let background = layout
        .format
        .as_deref()
        .and_then(|name| formats.get(name))
        .and_then(|format| format.background)
        .unwrap_or(DEFAULT_BACKGROUND);

    egui::CentralPanel::no_frame()
        .frame(egui::Frame::NONE.fill(rgb(background)))
        .show(ui, |ui| {
            if layout
                .children
                .iter()
                .any(|child| child.kind == LayoutKind::Scene)
            {
                if let Some(scene) = active_scene(layout, runtime) {
                    draw_node(ui, scene, formats, runtime);
                } else {
                    ui.label("No active scene");
                }
            } else {
                draw_children(ui, &layout.children, formats, runtime);
            }
        });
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
/// the request. Returns true when the user submits the address.
pub fn draw_home(
    ui: &mut egui::Ui,
    address: &mut String,
    notice: Option<&str>,
    loading: bool,
) -> bool {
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

    let mut submitted = false;
    egui::CentralPanel::no_frame()
        .frame(egui::Frame::NONE.fill(BACKGROUND))
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(40.0);
                ui.label(egui::RichText::new("AppBrowser").size(44.0).color(TEXT));
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("APEX app runtime")
                        .size(18.0)
                        .color(MUTED),
                );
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
                        submitted = entered || go.clicked();
                    },
                );

                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new(
                        "Shorthand: kuyawa.net/apex/todo becomes app://kuyawa.net/apex/todo.apx.",
                    )
                    .size(14.0)
                    .color(MUTED),
                );
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(
                        "app:// is a prototype alias - this build requests the same host and path over https://.",
                    )
                    .size(14.0)
                    .color(MUTED),
                );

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
                        ui.label(
                            egui::RichText::new(notice)
                                .size(16.0)
                                .color(WARNING),
                        );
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
                    egui::RichText::new("AppBrowser.app · APEX prototype")
                        .size(13.0)
                        .color(MUTED),
                );
            });
        });
    submitted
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
    formats: &Formats,
    runtime: &mut Runtime,
) {
    for child in children {
        draw_node(ui, child, formats, runtime);
    }
}

fn draw_node(ui: &mut egui::Ui, node: &LayoutNode, formats: &Formats, runtime: &mut Runtime) {
    match node.kind {
        LayoutKind::Scene => draw_children(ui, &node.children, formats, runtime),
        LayoutKind::Center => {
            let id = egui::Id::unique(("apex-center", node as *const LayoutNode as usize));
            egui::Area::new(id)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .fade_in(false)
                .show(ui.ctx(), |ui| {
                    draw_children(ui, &node.children, formats, runtime);
                });
        }
        LayoutKind::Screen => {
            let screen_id = node as *const LayoutNode as usize;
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
                    left: 32,
                    right: 32,
                    top: 26,
                    bottom: 14,
                });
                if let Some(background) = header
                    .format
                    .as_deref()
                    .and_then(|name| formats.get(name))
                    .and_then(|format| format.background)
                {
                    frame = frame.fill(rgb(background));
                }
                egui::Panel::top(egui::Id::unique(("apex-screen-header", screen_id)))
                    .frame(frame)
                    .show_separator_line(false)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        draw_children(ui, &header.children, formats, runtime);
                    });
            }

            if let Some(footer) = footer {
                let mut frame = egui::Frame::NONE.inner_margin(egui::Margin {
                    left: 32,
                    right: 32,
                    top: 14,
                    bottom: 16,
                });
                if let Some(background) = footer
                    .format
                    .as_deref()
                    .and_then(|name| formats.get(name))
                    .and_then(|format| format.background)
                {
                    frame = frame.fill(rgb(background));
                }
                egui::Panel::bottom(egui::Id::unique(("apex-screen-footer", screen_id)))
                    .frame(frame)
                    .show_separator_line(false)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        draw_children(ui, &footer.children, formats, runtime);
                    });
            }

            egui::CentralPanel::no_frame()
                .frame(egui::Frame::NONE.inner_margin(egui::Margin {
                    left: 32,
                    right: 32,
                    top: 14,
                    bottom: 18,
                }))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 16.0;
                    egui::ScrollArea::vertical()
                        .id_salt(("apex-screen-body", screen_id))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 16.0;
                            for child in &node.children {
                                if !matches!(child.kind, LayoutKind::Header | LayoutKind::Footer) {
                                    draw_node(ui, child, formats, runtime);
                                }
                            }
                        });
                });
        }
        LayoutKind::Header | LayoutKind::Footer => {
            draw_children(ui, &node.children, formats, runtime);
        }
        LayoutKind::Sides => {
            let runtime_cell = std::cell::RefCell::new(runtime);
            let left = &node.children[0];
            let right = &node.children[1];
            egui::Sides::new().height(ROW_HEIGHT).spacing(ROW_GAP).show(
                ui,
                |ui| {
                    let mut runtime = runtime_cell.borrow_mut();
                    draw_node(ui, left, formats, &mut runtime);
                },
                |ui| {
                    let mut runtime = runtime_cell.borrow_mut();
                    draw_node(ui, right, formats, &mut runtime);
                },
            );
        }
        LayoutKind::Stack => {
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = STACK_GAP;
                ui.vertical_centered(|ui| {
                    draw_children(ui, &node.children, formats, runtime);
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
                            draw_node(column, child, formats, runtime);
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
                    draw_children(ui, &node.children, formats, runtime);
                },
            );
            let measured = inner.response.rect.width();
            if !fill && (measured - width).abs() > 0.5 {
                ui.ctx()
                    .data_mut(|data| data.insert_temp(width_id, measured));
                ui.ctx().request_repaint();
            }
        }
        LayoutKind::Image => draw_image(ui, node, formats, runtime),
        LayoutKind::Thumbnails => draw_thumbnails(ui, node, formats, runtime),
        LayoutKind::Label => {
            let format = node.format.as_deref().and_then(|name| formats.get(name));
            let color = format
                .and_then(|format| format.color)
                .unwrap_or(DEFAULT_COLOR);
            let size = format
                .and_then(|format| format.size)
                .unwrap_or(DEFAULT_SIZE);
            let text = if let Some(binding) = &node.bind {
                runtime
                    .value(binding)
                    .and_then(Value::display_text)
                    .unwrap_or_else(|| format!("<{binding}>"))
            } else {
                node.text.clone().unwrap_or_default()
            };

            ui.add(
                egui::Label::new(
                    egui::RichText::new(text)
                        .size(size as f32)
                        .color(rgb(color)),
                )
                .selectable(false),
            );
        }
        LayoutKind::Button => {
            let format = node.format.as_deref().and_then(|name| formats.get(name));
            let color = format
                .and_then(|format| format.color)
                .unwrap_or(DEFAULT_COLOR);
            let background = format
                .and_then(|format| format.background)
                .unwrap_or(DEFAULT_BUTTON_BACKGROUND);
            let size = format
                .and_then(|format| format.size)
                .unwrap_or(DEFAULT_SIZE);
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

            let response = ui.add_enabled(enabled, button);
            if response.clicked()
                && let Some(action) = &node.action
                && let Err(error) = runtime.perform(action)
            {
                eprintln!("apex-appbrowser: action `{action}` failed: {error:#}");
            }
        }
        LayoutKind::TextField => {
            let format = node.format.as_deref().and_then(|name| formats.get(name));
            let color = format
                .and_then(|format| format.color)
                .unwrap_or(DEFAULT_COLOR);
            let background = format
                .and_then(|format| format.background)
                .unwrap_or(DEFAULT_BUTTON_BACKGROUND);
            let size = format
                .and_then(|format| format.size)
                .unwrap_or(DEFAULT_SIZE);
            let hint = node.placeholder.clone().unwrap_or_default();
            let desired_width = if node.fill.as_deref() == Some("true") {
                (ui.available_width() - 104.0).max(160.0)
            } else {
                INPUT_WIDTH
            };

            let mut submitted = false;
            if let Some(binding) = &node.bind
                && let Some(Value::Text(text)) = runtime.value_mut(binding)
            {
                let response = ui.add(
                    egui::TextEdit::singleline(text)
                        .hint_text(hint)
                        .font(egui::FontId::proportional(size as f32))
                        .text_color(rgb(color))
                        .background_color(rgb(background))
                        .desired_width(desired_width)
                        .min_size(egui::vec2(0.0, ROW_HEIGHT))
                        .margin(egui::Margin::symmetric(12, 8)),
                );
                if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                    submitted = true;
                    response.request_focus();
                }
            }

            if submitted && let Some(action) = &node.submit {
                if let Err(error) = runtime.perform(action) {
                    eprintln!("apex-appbrowser: action `{action}` failed: {error:#}");
                }
                ui.ctx().request_repaint();
            }
        }
        LayoutKind::List => {
            let format = node.format.as_deref().and_then(|name| formats.get(name));
            let color = format
                .and_then(|format| format.color)
                .unwrap_or(DEFAULT_COLOR);
            let size = format
                .and_then(|format| format.size)
                .unwrap_or(DEFAULT_SIZE);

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
                        .max_height(LIST_MAX_HEIGHT)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            if items.is_empty() {
                                let muted =
                                    Color32::from_rgba_unmultiplied(color.r, color.g, color.b, 150);
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(
                                            node.empty.as_deref().unwrap_or("No tasks yet."),
                                        )
                                        .size((size.saturating_sub(4)).max(12) as f32)
                                        .color(muted),
                                    )
                                    .selectable(false),
                                );
                            } else {
                                for (index, item) in items.iter().enumerate() {
                                    let is_selected = selected == index as i64;
                                    let row = egui::Button::selectable(
                                        is_selected,
                                        egui::RichText::new(item)
                                            .size(size as f32)
                                            .color(rgb(color)),
                                    )
                                    .min_size(egui::vec2(LIST_WIDTH, LIST_ROW_HEIGHT));
                                    if ui.add(row).clicked() {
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
            let format = node.format.as_deref().and_then(|name| formats.get(name));
            let color = format
                .and_then(|format| format.color)
                .unwrap_or(DEFAULT_COLOR);
            let size = format
                .and_then(|format| format.size)
                .unwrap_or(DEFAULT_SIZE);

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
                    let last = items.len() as i64 - 1;
                    let target = if down {
                        if selected < 0 {
                            0
                        } else {
                            (selected + 1).min(last)
                        }
                    } else if selected < 0 {
                        last
                    } else {
                        (selected - 1).max(0)
                    };
                    if target != selected {
                        next_selection = Some(target);
                        selected = target;
                        moved_with_keyboard = true;
                    }
                }
                if activate && selected >= 0 && (selected as usize) < items.len() {
                    toggle_index = Some(selected);
                }
                if remove && selected >= 0 && (selected as usize) < items.len() {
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
                        .max_height(LIST_MAX_HEIGHT)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            if items.is_empty() {
                                let muted =
                                    Color32::from_rgba_unmultiplied(color.r, color.g, color.b, 150);
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(
                                            node.empty.as_deref().unwrap_or("No tasks yet."),
                                        )
                                        .size((size.saturating_sub(4)).max(12) as f32)
                                        .color(muted),
                                    )
                                    .selectable(false),
                                );
                            } else {
                                for (index, item) in items.iter().enumerate() {
                                    let checked = checks.get(index).copied().unwrap_or(false);
                                    let is_selected = selected == index as i64;
                                    ui.horizontal(|ui| {
                                        let mut flag = checked;
                                        let checkbox =
                                            ui.add(egui::Checkbox::without_text(&mut flag));
                                        if checkbox.changed() {
                                            toggle_index = Some(index as i64);
                                            focus_requested = true;
                                        }

                                        let mut text = egui::RichText::new(item)
                                            .size(size as f32)
                                            .color(rgb(color));
                                        if checked {
                                            text = text.strikethrough();
                                        }
                                        let row = ui.selectable_label(is_selected, text);
                                        if row.clicked() {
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
        LayoutKind::Table => draw_table(ui, node, formats, runtime),
        LayoutKind::DataTable => draw_datatable(ui, node, formats, runtime),
    }
}

fn draw_thumbnails(ui: &mut egui::Ui, node: &LayoutNode, formats: &Formats, runtime: &mut Runtime) {
    let format = node.format.as_deref().and_then(|name| formats.get(name));
    let color = format
        .and_then(|format| format.color)
        .unwrap_or(DEFAULT_COLOR);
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
    if paths.is_empty() {
        ui.colored_label(rgb(color), node.empty.as_deref().unwrap_or("No photos."));
        return;
    }
    let mut clicked: Option<usize> = None;
    ui.horizontal_wrapped(|ui| {
        for (index, path) in paths.iter().enumerate() {
            let label = std::path::Path::new(path)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("image");
            ui.vertical(|ui| {
                ui.set_width(160.0);
                let decoded = image::open(path);
                let response = match decoded {
                    Ok(image) => {
                        let thumb = image.thumbnail(160, 108).to_rgba8();
                        let size = [thumb.width() as usize, thumb.height() as usize];
                        let pixels = thumb.into_raw();
                        let color_image = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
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
                        ui.colored_label(rgb(color), "Could not decode thumbnail");
                        ui.allocate_response(egui::vec2(160.0, 108.0), egui::Sense::click())
                    }
                };
                if selected == index as i64 {
                    ui.painter().rect_stroke(
                        response.rect.expand(2.0),
                        4.0,
                        egui::Stroke::new(2.0, rgb(color)),
                        egui::StrokeKind::Outside,
                    );
                }
                if response.clicked() {
                    clicked = Some(index);
                }
                ui.label(egui::RichText::new(label).size(11.0).color(rgb(color)));
            });
        }
    });
    if let Some(index) = clicked {
        let _ = runtime.set_int(node.select.as_deref().unwrap_or_default(), index as i64);
        if let Some(action) = node.onselect.as_deref() {
            let _ = runtime.perform(action);
        }
    }
}

fn draw_image(ui: &mut egui::Ui, node: &LayoutNode, formats: &Formats, runtime: &Runtime) {
    let path = node
        .bind
        .as_deref()
        .and_then(|name| runtime.value(name))
        .and_then(Value::display_text)
        .unwrap_or_default();
    let color = node
        .format
        .as_deref()
        .and_then(|name| formats.get(name))
        .and_then(|format| format.color)
        .unwrap_or(DEFAULT_COLOR);
    if path.is_empty() {
        ui.label(egui::RichText::new("No photo selected.").color(rgb(color)));
        return;
    }
    let zoom_id = ui.make_persistent_id(("gallery-image-zoom", node as *const LayoutNode as usize));
    let mut zoom = ui
        .ctx()
        .data(|data| data.get_temp::<f32>(zoom_id).unwrap_or(1.0))
        .clamp(0.25, 4.0);
    let base_width = ui.available_width().max(120.0);
    let base_height = ui.available_height().clamp(220.0, 520.0);
    let decoded = match image::open(&path) {
        Ok(image) => image,
        Err(error) => {
            ui.colored_label(rgb(color), format!("Could not decode image: {error}"));
            return;
        }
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

fn draw_datatable(ui: &mut egui::Ui, node: &LayoutNode, formats: &Formats, runtime: &mut Runtime) {
    let format = node.format.as_deref().and_then(|name| formats.get(name));
    let color = format
        .and_then(|format| format.color)
        .unwrap_or(DEFAULT_COLOR);
    let size = format
        .and_then(|format| format.size)
        .unwrap_or(DEFAULT_SIZE);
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
    let mut selected = node
        .select
        .as_deref()
        .and_then(|name| runtime.int(name))
        .unwrap_or(-1);
    let mut new_selection = None;

    if row_count == 0 {
        ui.label(
            egui::RichText::new(node.empty.as_deref().unwrap_or("No rows yet."))
                .size((size.saturating_sub(4)).max(12) as f32)
                .color(Color32::from_rgba_unmultiplied(
                    color.r, color.g, color.b, 150,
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
            let last = row_count as i64 - 1;
            let page = 10i64;
            if down || up || home || end || page_up || page_down {
                let target = if down {
                    if selected < 0 {
                        0
                    } else {
                        (selected + 1).min(last)
                    }
                } else if up {
                    if selected < 0 {
                        last
                    } else {
                        (selected - 1).max(0)
                    }
                } else if home {
                    0
                } else if end {
                    last
                } else if page_down {
                    if selected < 0 {
                        0
                    } else {
                        (selected + page).min(last)
                    }
                } else if selected < 0 {
                    last
                } else {
                    (selected - page).max(0)
                };
                if target != selected || selected < 0 {
                    selected = target;
                    new_selection = Some(target);
                    moved_with_keyboard = true;
                }
            }
            if activate && selected >= 0 && (selected as usize) < row_count {
                activate_requested = true;
            }
        }
    }

    egui::ScrollArea::vertical()
        .max_height(340.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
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
                                            .size((size as f32 * 0.78).max(12.0))
                                            .color(rgb(color)),
                                    )
                                    .selectable(false),
                                );
                            }
                        });
                    });
                ui.add_space(4.0);
                for index in 0..row_count {
                    let is_selected = selected == index as i64;
                    let fill = if is_selected {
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
                                for (column_ui, column) in column_uis.iter_mut().zip(columns.iter())
                                {
                                    column_ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(
                                                column.get(index).map(String::as_str).unwrap_or(""),
                                            )
                                            .size(size as f32)
                                            .color(rgb(color)),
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
                    if response.clicked() {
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
                            egui::RichText::new(text)
                                .size(size as f32)
                                .color(rgb(color)),
                        )
                        .min_size(egui::vec2(ui.available_width(), 0.0)),
                    );
                    if response.clicked() {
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

fn draw_table(ui: &mut egui::Ui, node: &LayoutNode, formats: &Formats, runtime: &mut Runtime) {
    let format = node.format.as_deref().and_then(|name| formats.get(name));
    let color = format
        .and_then(|format| format.color)
        .unwrap_or(DEFAULT_COLOR);
    let size = format
        .and_then(|format| format.size)
        .unwrap_or(DEFAULT_SIZE);
    let background = format
        .and_then(|format| format.background)
        .unwrap_or(DEFAULT_BUTTON_BACKGROUND);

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
            let last = items.len() as i64 - 1;
            let target = if down {
                if selected < 0 {
                    0
                } else {
                    (selected + 1).min(last)
                }
            } else if selected < 0 {
                last
            } else {
                (selected - 1).max(0)
            };
            if target != selected {
                next_selection = Some(target);
                selected = target;
                moved_with_keyboard = true;
            }
        }
        if activate && selected >= 0 && (selected as usize) < items.len() {
            toggle_index = Some(selected);
        }
        if remove && selected >= 0 && (selected as usize) < items.len() {
            delete_pressed = true;
        }
    }

    let available_width = ui.available_width();
    let available_height = ui.available_height().max(160.0);
    let card_border = Color32::from_rgb(0x19, 0x2c, 0x43);
    let card = egui::Frame::NONE
        .fill(rgb(background))
        .corner_radius(18)
        .stroke(egui::Stroke::new(1.0, card_border))
        .inner_margin(egui::Margin {
            left: 8,
            right: 8,
            top: 8,
            bottom: 8,
        });

    card.show(ui, |ui| {
        ui.set_min_width((available_width - 16.0).max(0.0));
        ui.set_min_height((available_height - 16.0).max(0.0));
        let header_color = Color32::from_rgb(0x6e, 0x86, 0xa3);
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
        egui::ScrollArea::vertical()
            .id_salt(("apex-table-scroll", node as *const LayoutNode as usize))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let muted = Color32::from_rgb(0x85, 0x99, 0xb3);
                if items.is_empty() {
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), ui.available_height().max(100.0)),
                        egui::Layout::top_down(egui::Align::Center),
                        |ui| {
                            ui.add_space(30.0);
                            let empty =
                                node.empty.as_deref().unwrap_or("Nothing on your list yet.");
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(empty)
                                        .size((size + 4) as f32)
                                        .color(Color32::from_rgb(0xdb, 0xe6, 0xf4)),
                                )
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
                        let badge = badges.get(index).map(String::as_str).unwrap_or("Normal");
                        let (badge_background, badge_color) = priority_colors(badge);

                        let (row_background, row_border) = if is_selected {
                            (
                                Color32::from_rgb(0x16, 0x35, 0x49),
                                egui::Stroke::new(1.0, Color32::from_rgb(0x2c, 0x76, 0x86)),
                            )
                        } else if checked {
                            (
                                Color32::from_rgb(0x0b, 0x18, 0x27),
                                egui::Stroke::new(1.0, Color32::from_rgb(0x14, 0x26, 0x36)),
                            )
                        } else {
                            (
                                Color32::from_rgb(0x10, 0x21, 0x35),
                                egui::Stroke::new(1.0, Color32::from_rgb(0x16, 0x2b, 0x40)),
                            )
                        };
                        let title_color = if checked {
                            Color32::from_rgb(0x7c, 0x90, 0xa8)
                        } else {
                            rgb(color)
                        };
                        let mut title_text = egui::RichText::new(item)
                            .size(size as f32)
                            .color(title_color);
                        if checked {
                            title_text = title_text.strikethrough();
                        }
                        let (done_label, done_background, done_color) = if checked {
                            (
                                "Reopen",
                                Color32::from_rgb(0x1e, 0x3a, 0x5f),
                                Color32::from_rgb(0x60, 0xa5, 0xfa),
                            )
                        } else {
                            (
                                "Mark done",
                                Color32::from_rgb(0x18, 0x2c, 0x43),
                                Color32::from_rgb(0xd9, 0xe6, 0xf3),
                            )
                        };

                        let row_frame = egui::Frame::NONE
                            .fill(row_background)
                            .corner_radius(12)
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
                                let badge_response = ui.add_sized(
                                    egui::vec2(badge_width, 30.0),
                                    egui::Button::new(
                                        egui::RichText::new(badge).size(14.0).color(badge_color),
                                    )
                                    .fill(badge_background)
                                    .stroke(egui::Stroke::NONE)
                                    .corner_radius(9),
                                );
                                if badge_response.clicked() {
                                    next_selection = Some(index as i64);
                                    cycle_index = Some(index as i64);
                                    focus_requested = true;
                                }

                                let title_response = ui
                                    .allocate_ui_with_layout(
                                        egui::vec2(title_width, 30.0),
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            ui.set_min_size(egui::vec2(title_width, 30.0));
                                            ui.add(
                                                egui::Label::new(title_text)
                                                    .truncate()
                                                    .selectable(false)
                                                    .sense(egui::Sense::click()),
                                            )
                                        },
                                    )
                                    .inner;
                                if title_response.clicked() {
                                    next_selection = Some(index as i64);
                                    focus_requested = true;
                                }

                                let done_response = ui.add_sized(
                                    egui::vec2(action_width, 30.0),
                                    egui::Button::new(
                                        egui::RichText::new(done_label)
                                            .size(15.0)
                                            .color(done_color),
                                    )
                                    .fill(done_background)
                                    .stroke(egui::Stroke::NONE)
                                    .corner_radius(9),
                                );
                                if done_response.clicked() {
                                    next_selection = Some(index as i64);
                                    toggle_index = Some(index as i64);
                                    focus_requested = true;
                                }
                            });
                        });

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

fn rgb(color: Rgb) -> Color32 {
    Color32::from_rgb(color.r, color.g, color.b)
}
