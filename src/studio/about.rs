//! About Hooop: which version this is and where it lives.
//! (Hooop's own window rather than the system's About panel, whose text
//! can't carry links.)

use crate::app::Studio;
use eframe::egui;

/// Hooop's home: the source, the releases and the issues.
pub const DEVELOPER: &str = "DamarkamRaavi";

pub const GITHUB_URL: &str = "https://github.com/pichimail/hooop";

impl Studio {
    /// The About window.
    pub(crate) fn about_window(&mut self, ctx: &egui::Context) {
        if !self.about {
            return;
        }
        use crate::dialog;
        let mut close = false;
        dialog::show(
            ctx,
            egui::Id::unique("about"),
            dialog::Place::Center,
            |ui| {
                dialog::heading(ui, "Hooop");
                dialog::body(
                    ui,
                    &format!(
                        "Version {} · SVG to machine embroidery",
                        env!("CARGO_PKG_VERSION")
                    ),
                );
                dialog::body(ui, &format!("Developed and maintained by {DEVELOPER}"));
                dialog::body(ui, "Apache-2.0 · Original project and third-party credits in NOTICE.");
                ui.add_space(crate::theme::space::S);
                if ui
                    .link(egui::RichText::new("github.com/pichimail/hooop").size(13.0))
                    .on_hover_text(GITHUB_URL)
                    .clicked()
                {
                    crate::sew::open_url(GITHUB_URL);
                }
                dialog::buttons(ui, |ui| {
                    close = dialog::primary(ui, "OK", true).clicked()
                        || ui.input(|i| {
                            i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Escape)
                        });
                });
            },
        );
        if close {
            self.about = false;
        }
    }
}
