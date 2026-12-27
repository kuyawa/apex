use eframe::egui::{self, Color32};

use crate::apf::{Formats, Rgb};
use crate::apl::{LayoutKind, LayoutNode};
use crate::script::Runtime;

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
                    .map(|value| value.to_string())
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
    }
}

fn rgb(color: Rgb) -> Color32 {
    Color32::from_rgb(color.r, color.g, color.b)
}
