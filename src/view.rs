use eframe::egui::{self, Color32};

use crate::apf::{Formats, Rgb};
use crate::apl::{LayoutKind, LayoutNode};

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
const DEFAULT_SIZE: u32 = 32;

/// Render the prototype-0 scene through eframe/egui.
///
/// egui is only the temporary drawing backend. AppView owns the scene semantics
/// (here: scene, center, label and format references) and the egui calls sit
/// behind this module.
pub fn draw(ui: &mut egui::Ui, layout: &LayoutNode, formats: &Formats) {
    let background = layout
        .format
        .as_deref()
        .and_then(|name| formats.get(name))
        .and_then(|format| format.background)
        .unwrap_or(DEFAULT_BACKGROUND);

    egui::CentralPanel::no_frame()
        .frame(egui::Frame::NONE.fill(rgb(background)))
        .show(ui, |ui| {
            draw_children(ui, &layout.children, formats);
        });
}

fn draw_children(ui: &mut egui::Ui, children: &[LayoutNode], formats: &Formats) {
    for child in children {
        draw_node(ui, child, formats);
    }
}

fn draw_node(ui: &mut egui::Ui, node: &LayoutNode, formats: &Formats) {
    match node.kind {
        LayoutKind::Scene => draw_children(ui, &node.children, formats),
        LayoutKind::Center => {
            ui.with_layout(
                egui::Layout::centered_and_justified(egui::Direction::TopDown),
                |ui| {
                    draw_children(ui, &node.children, formats);
                },
            );
        }
        LayoutKind::Label => {
            let format = node.format.as_deref().and_then(|name| formats.get(name));
            let color = format
                .and_then(|format| format.color)
                .unwrap_or(DEFAULT_COLOR);
            let size = format
                .and_then(|format| format.size)
                .unwrap_or(DEFAULT_SIZE);
            let text = node.text.as_deref().unwrap_or_default();

            ui.add(
                egui::Label::new(
                    egui::RichText::new(text)
                        .size(size as f32)
                        .color(rgb(color)),
                )
                .selectable(false),
            );
        }
    }
}

fn rgb(color: Rgb) -> Color32 {
    Color32::from_rgb(color.r, color.g, color.b)
}
