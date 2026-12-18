//! Suggestions are local. Opening the panel or refreshing chips never calls an agent.
use super::{AgentState, Entry, Studio};
use crate::icons::Icon;
use crate::theme::{icon_button, pal_ui};
use eframe::egui::{self, Vec2};

#[derive(Debug, PartialEq)]
pub(super) struct Idea {
    label: String,
    prompt: String,
}
impl Idea {
    fn new(label: impl Into<String>, prompt: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            prompt: prompt.into(),
        }
    }
}

impl Studio {
    pub(super) fn prompt_ideas(&self) -> Vec<Idea> {
        let mut ideas = Vec::new();
        let (w, h) = self.hoop_dims();
        let hoop = zigzag::document::format_hoop((w, h));
        let count = self
            .doc
            .shapes
            .iter()
            .filter(|s| !s.params.hidden())
            .count();
        let mut add = |name: &str, prompt: &str| ideas.push(Idea::new(name, prompt));
        let visual = self.agent.attachments.iter().any(|a| a.is_visual());
        if visual {
            add(
                "Trace motif",
                &format!(
                    "Recreate the marked motif from the attached reference as editable embroidery for the {hoop} mm hoop. Preserve proportions, preview and check density."
                ),
            );
            add(
                "Match colors",
                "Match the attached reference to a small thread palette and show the color changes before editing.",
            );
            add(
                "Bead accents",
                "Follow the marked details with 2 mm gold beads at a 0.5 mm gap. Keep the threadwork editable and show the bead count.",
            );
            add(
                "Clean edges",
                "Simplify the reference silhouette for stitching. Retain cutouts and remove tiny isolated specks.",
            );
        } else if !self.agent.attachments.is_empty() {
            add(
                "Use brief",
                "Use the attached design brief as reference for an editable motif. Check dimensions against the open hoop.",
            );
            add(
                "Review brief",
                "Compare the attachment with the current design. List mismatched sizes, colors and stitch details before editing.",
            );
        }
        if count == 0 {
            add(
                "Floral vine",
                &format!(
                    "Create a curved jasmine vine with three open blooms and olive leaves in the {hoop} mm hoop. Use satin petals and a running stem."
                ),
            );
            add(
                "Beaded border",
                "Draw an editable scalloped neckline border with a running line and a row of 2 mm pearl beads. Leave 0.6 mm between beads and check hoop fit.",
            );
            add(
                "Camp badge",
                "Make a round camp badge with a pine tree, three threads and a satin edge. Preview the stitch order.",
            );
            add(
                "Lotus crest",
                "Create a symmetrical lotus crest with shaded petals, a small gold centre and a narrow satin edge.",
            );
            add(
                "Monogram",
                "Make a satin monogram with the letter A framed by two laurel branches. Keep the letter editable.",
            );
            add(
                "Paisley",
                "Design a two-tone paisley with a curved stem and tiny teardrops. Keep the small details sewable.",
            );
        } else {
            let beads = self.design.beadwork.beads.len();
            let trims = self.design.trim_count();
            let colors = self.design.blocks.len();
            let warnings = self
                .issues
                .iter()
                .filter(|e| e.level != zigzag::checks::Level::Info)
                .count();
            if warnings > 0 {
                add(
                    &format!(
                        "Review {warnings} issue{}",
                        if warnings == 1 { "" } else { "s" }
                    ),
                    "Check the current warnings, fix the stitch and hoop problems while preserving the motif, then show what changed.",
                );
            }
            if beads > 0 {
                add(
                    &format!("Space {beads} beads"),
                    "Review the current bead paths for crowding. Increase edge gaps by 0.3 mm, preview the result and report the new count.",
                );
                add(
                    "Pearl finish",
                    "Change the existing beads to warm pearl #F3E7CF, preserving their size, spacing and thread colors.",
                );
            } else {
                add(
                    "Bead edging",
                    "Add an editable row of 2 mm gold beads along the selected outline, or the main motif if nothing is selected. Use a 0.5 mm gap, check fit and report the bead count.",
                );
            }
            if trims > 1 {
                add(
                    &format!("Reduce {trims} trims"),
                    "Reduce unnecessary trims by adjusting stitch order and hidden travel. Compare the before and after trim counts.",
                );
            }
            if self.sel_index().is_some() {
                add(
                    "Refine selection",
                    "Check the selected objects for thin areas, gaps and stitch buildup. Refine only that selection and preview it.",
                );
            }
            if colors > 3 {
                add(
                    "Fewer changes",
                    "Group matching threads where layering permits. Compare the number of color changes before and after.",
                );
            }
            add(
                "Check density",
                "Inspect dense overlaps and bare areas. Adjust spacing only where needed, then show a close-up preview.",
            );
            add(
                &format!("Fit {hoop}"),
                &format!(
                    "Centre the design in the {hoop} mm hoop. Preserve proportions and leave at least 3 mm clearance, including beads."
                ),
            );
            add(
                "Try palettes",
                "Show two color variants side by side with the current design. Keep stitch settings and geometry unchanged.",
            );
            add(
                "Finishing check",
                "Review stitch lengths, hoop clearance, thread order and bead positions. Summarise any problems before export.",
            );
            add(
                "Satin outline",
                "Add a fine satin outline to the main silhouette without covering the small details. Check it at the current size.",
            );
        }
        ideas
    }
}

impl AgentState {
    pub(super) fn suggestions(&mut self, ui: &mut egui::Ui, ideas: &[Idea]) {
        if self.running() || ideas.is_empty() || matches!(self.found[self.kind.index()], Some(None))
        {
            return;
        }
        let turns = self
            .log
            .iter()
            .filter(|e| matches!(e, Entry::You(_)))
            .count();
        let offset = if self.attachments.is_empty() {
            turns.saturating_sub(1)
        } else {
            0
        };
        let start = (self.idea_page * 2 + offset) % ideas.len();
        let pal = pal_ui(ui);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.spacing_mut().button_padding = Vec2::new(7.0, 4.0);
            let width = ((ui.available_width() - 34.0) * 0.5).floor().max(32.0);
            for i in 0..2 {
                let idea = &ideas[(start + i) % ideas.len()];
                let response = ui.add_sized(
                    [width, 24.0],
                    egui::Button::new(
                        egui::RichText::new(&idea.label)
                            .size(12.0)
                            .color(pal.secondary),
                    )
                    .truncate()
                    .corner_radius(8)
                    .fill(pal.header)
                    .stroke(egui::Stroke::new(1.0, pal.separator)),
                );
                if response.on_hover_text(&idea.prompt).clicked() {
                    if !self.prompt.trim().is_empty() && !self.prompt.ends_with('\n') {
                        self.prompt.push('\n');
                    }
                    self.prompt.push_str(&idea.prompt);
                    self.focus = true;
                }
            }
            if icon_button(ui, Icon::Refresh, "Refresh suggestions", false, 24.0).clicked() {
                self.idea_page = (self.idea_page + 1) % ideas.len();
            }
        });
        ui.add_space(6.0);
    }
}
