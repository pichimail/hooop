//! Bead settings share the editor's shape snapshots, undo and background planner.
use crate::app::Studio;
use crate::canvas::View;
use crate::layout::Drag;
use crate::theme::{self, caption, form_for, value_row};
use eframe::egui::{self, Color32, Rect, Stroke, Vec2};
use zigzag::beads::{DIAMETER, GAP, Layout, Mode};
use zigzag::geom::affine_apply;
use zigzag::svg::Geometry;

impl Studio {
    pub(crate) fn bead_controls(&mut self, ui: &mut egui::Ui, subjects: &[usize]) {
        let selected: Vec<_> = subjects
            .iter()
            .copied()
            .filter(|&i| {
                let p = &self.doc.shapes[i].params;
                !p.locked() && !p.hidden()
            })
            .collect();
        let Some(&first) = selected.first() else {
            return;
        };
        let all_areas = selected
            .iter()
            .all(|&i| matches!(self.doc.shapes[i].geometry, Geometry::Fill { .. }));
        let old = self.doc.shapes[first].params.beads;
        let mut enabled = old.is_some();
        let mixed = selected
            .iter()
            .any(|&i| self.doc.shapes[i].params.beads != old);
        let mut spec = old.unwrap_or_default();
        let mut touched = false;
        ui.horizontal(|ui| {
            touched = ui
                .add(egui::Checkbox::new(&mut enabled, "Beadwork").indeterminate(mixed))
                .on_hover_text("Plan hand-applied beads on the selected objects")
                .changed();
            if enabled || mixed {
                let count: usize = selected
                    .iter()
                    .filter_map(|&i| self.design.beadwork.counts.get(i))
                    .sum();
                caption(ui, format!("{count} beads"));
            }
        });
        if enabled {
            let mut diameter = None;
            let mut gap = None;
            form_for(ui, "bead-settings", false, |fm| {
                fm.row("Layout", |ui, _| {
                    if all_areas {
                        touched |= theme::segmented(
                            ui,
                            "bead-mode",
                            &mut spec.mode,
                            &[(Mode::Outline, "Outline"), (Mode::Fill, "Fill")],
                        );
                    } else {
                        ui.label("Along path");
                    }
                });
                value_row(
                    fm,
                    "Diameter",
                    &mut diameter,
                    spec.diameter_mm,
                    DIAMETER,
                    " mm",
                    0.1,
                    "Physical bead diameter",
                );
                value_row(
                    fm,
                    "Gap",
                    &mut gap,
                    spec.gap_mm,
                    GAP,
                    " mm",
                    0.1,
                    "Space between bead edges along the path",
                );
                fm.row("Bead color", |ui, _| {
                    touched |= ui.color_edit_button_srgb(&mut spec.color).changed();
                });
            });
            if let Some(mm) = diameter {
                spec.diameter_mm = mm;
                touched = true;
            }
            if let Some(mm) = gap {
                spec.gap_mm = mm;
                touched = true;
            }
            caption(
                ui,
                "Hand placement after stitching. Machine files contain thread only.",
            );
            if !self.design.beadwork.beads.is_empty()
                && ui
                    .button("Export bead positions…")
                    .on_hover_text("All visible beads, in millimetres from the hoop centre (CSV)")
                    .clicked()
            {
                self.export_dialog("csv");
            }
        }
        if touched {
            for i in selected {
                let s = &mut self.doc.shapes[i];
                if !enabled {
                    s.params.beads = None;
                    continue;
                }
                let mut value = s.params.beads.unwrap_or_default();
                let prev = old.unwrap_or_default();
                if old.is_none() || spec.mode != prev.mode {
                    value.mode = spec.mode;
                }
                if matches!(s.geometry, Geometry::Stroke { .. }) {
                    value.mode = Mode::Outline;
                }
                if spec.diameter_mm != prev.diameter_mm {
                    value.diameter_mm = spec.diameter_mm;
                }
                if spec.gap_mm != prev.gap_mm {
                    value.gap_mm = spec.gap_mm;
                }
                if spec.color != prev.color {
                    value.color = spec.color;
                }
                s.params.beads = Some(value);
            }
        }
    }
}

pub(crate) fn draw(
    p: &egui::Painter,
    rect: Rect,
    view: &View,
    layout: &Layout,
    drag: Option<&Drag>,
) {
    if layout.beads.is_empty() {
        return;
    }
    let moving = drag.map(|d| {
        d.carried
            .iter()
            .copied()
            .collect::<std::collections::HashSet<_>>()
    });
    for b in &layout.beads {
        let r = (view.scale * b.diameter_mm as f32 / 2.0).max(0.5);
        let [red, green, blue] = b.color;
        let color = Color32::from_rgb(red, green, blue);
        let paint = |at| {
            let c = view.to_screen(rect, at);
            if !p.clip_rect().expand(r).contains(c) {
                return;
            }
            if r < 2.0 {
                p.circle_filled(c, r, color);
            } else {
                p.circle(
                    c,
                    r,
                    color,
                    Stroke::new((r * 0.09).clamp(0.6, 1.5), Color32::from_black_alpha(130)),
                );
                p.circle_filled(c, r * 0.22, Color32::from_black_alpha(175));
                p.circle_filled(
                    c + Vec2::new(-0.33, -0.37) * r,
                    r * 0.17,
                    Color32::from_white_alpha(190),
                );
            }
        };
        if let (Some(d), Some(set)) = (drag, &moving)
            && set.contains(&b.shape)
        {
            paint(affine_apply(d.m, b.at));
            if !d.copy {
                continue;
            }
        }
        paint(b.at);
    }
}
