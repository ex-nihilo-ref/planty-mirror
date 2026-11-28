use egui::{Align, Align2, Layout, Rect, ScrollArea, Vec2};

use crate::app::OpenGarden;

impl OpenGarden {
    pub(crate) fn draw_log_overlay(&mut self, ctx: &egui::Context, canvas: Rect) {
        if !self.show_log {
            return;
        }
        let mut clear = false;
        egui::Area::new(egui::Id::unique("activity_log"))
            .order(egui::Order::Foreground)
            .pivot(Align2::RIGHT_BOTTOM)
            .fixed_pos(canvas.right_bottom() + Vec2::new(-8.0, -8.0))
            .show(ctx, |ui| {
                ui.set_opacity(0.92);
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_width(260.0);
                    ui.horizontal(|ui| {
                        ui.strong("Activity");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("Clear").clicked() {
                                clear = true;
                            }
                        });
                    });
                    ui.separator();

                    if self.log.is_empty() {
                        ui.weak("Nothing yet");
                        return;
                    }
                    let last = self.log.len() - 1;
                    ScrollArea::vertical()
                        .max_height(150.0)
                        .stick_to_bottom(true)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            for (i, entry) in self.log.iter().enumerate() {
                                let text = egui::RichText::new(format!(
                                    "{:>3}  {}",
                                    entry.seq, entry.text
                                ))
                                .monospace();
                                ui.label(if i == last { text } else { text.weak() });
                            }
                        });
                });
            });
        if clear {
            self.log.clear();
        }
    }
}
