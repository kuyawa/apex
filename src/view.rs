use eframe::egui::{self, Color32};

use crate::apf::{Formats, Rgb};
use crate::apl::{LayoutKind, LayoutNode};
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
const INPUT_WIDTH: f32 = 400.0;
const LIST_WIDTH: f32 = 504.0;
const LIST_ROW_HEIGHT: f32 = 32.0;
const LIST_MAX_HEIGHT: f32 = 160.0;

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
            draw_children(ui, &layout.children, formats, runtime);
        });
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
        LayoutKind::Stack => {
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = STACK_GAP;
                ui.vertical_centered(|ui| {
                    draw_children(ui, &node.children, formats, runtime);
                });
            });
        }
        LayoutKind::Row => {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = ROW_GAP;
                draw_children(ui, &node.children, formats, runtime);
            });
        }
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
            let text = node.text.as_deref().unwrap_or_default();

            let button = egui::Button::new(
                egui::RichText::new(text)
                    .size(size as f32)
                    .color(rgb(color)),
            )
            .fill(rgb(background))
            .min_size(egui::vec2(92.0, 42.0));

            let response = ui.add(button);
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
                        .desired_width(INPUT_WIDTH),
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

            ui.scope(|ui| {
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
                                    egui::RichText::new("No tasks yet.")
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
            });

            if let Some(index) = new_selection
                && let Some(selection) = &node.select
            {
                if let Err(error) = runtime.set_int(selection, index) {
                    eprintln!("apex-appbrowser: cannot select list row: {error:#}");
                }
                ui.ctx().request_repaint();
            }
        }
    }
}

fn rgb(color: Rgb) -> Color32 {
    Color32::from_rgb(color.r, color.g, color.b)
}
