//! Manual bead placement in embroidery units (0.1 mm). The stitch plan stays
//! independent so a normal machine never tries to sew through an embellishment.
use crate::geom::{Bounds, P, Polyline, polyline_length};
use crate::params::{fmt_num, parse_hex};
use crate::svg::{Geometry, Shape};
use std::collections::HashMap;
use std::fmt::Write;

pub const DIAMETER: std::ops::RangeInclusive<f64> = 0.5..=12.0;
pub const GAP: std::ops::RangeInclusive<f64> = 0.0..=30.0;
const MAX_BEADS: usize = 20_000;
const MAX_ATTEMPTS: usize = MAX_BEADS * 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Outline,
    Fill,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Outline => "outline",
            Self::Fill => "fill",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "outline" => Some(Self::Outline),
            "fill" => Some(Self::Fill),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spec {
    pub mode: Mode,
    pub diameter_mm: f64,
    pub gap_mm: f64,
    pub color: [u8; 3],
}

impl Default for Spec {
    fn default() -> Self {
        Self {
            mode: Mode::Outline,
            diameter_mm: 2.0,
            gap_mm: 0.5,
            color: [196, 151, 73],
        }
    }
}

impl Spec {
    pub fn valid(self) -> bool {
        DIAMETER.contains(&self.diameter_mm) && GAP.contains(&self.gap_mm)
    }

    pub fn token(self) -> String {
        let [r, g, b] = self.color;
        format!(
            "beads={}:{}:{}:{r:02x}{g:02x}{b:02x}",
            self.mode.name(),
            fmt_num(self.diameter_mm),
            fmt_num(self.gap_mm)
        )
    }

    pub fn parse(value: &str) -> Option<Self> {
        let mut fields = value.split(':');
        let spec = Self {
            mode: Mode::parse(fields.next()?)?,
            diameter_mm: fields.next()?.parse().ok()?,
            gap_mm: fields.next()?.parse().ok()?,
            color: parse_hex(fields.next()?)?,
        };
        (fields.next().is_none() && spec.valid()).then_some(spec)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bead {
    pub shape: usize,
    pub at: P,
    pub diameter_mm: f64,
    pub color: [u8; 3],
}

impl Bead {
    pub fn outside(&self, (w, h): (f64, f64)) -> bool {
        let r = self.diameter_mm * 5.0;
        self.at.x.abs() + r > w * 5.0 + 1e-6 || self.at.y.abs() + r > h * 5.0 + 1e-6
    }
}

#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub beads: Vec<Bead>,
    pub counts: Vec<usize>,
    pub skipped: usize,
    pub truncated: bool,
}

impl Layout {
    /// A placement sheet for hand finishing, indexed from the hoop centre.
    pub fn csv(&self) -> String {
        let mut out = String::from("bead,object_index,x_mm,y_mm,diameter_mm,color_hex\r\n");
        for (i, b) in self.beads.iter().enumerate() {
            let [r, g, blue] = b.color;
            let _ = write!(
                out,
                "{},{},{:.3},{:.3},{:.3},#{r:02X}{g:02X}{blue:02X}\r\n",
                i + 1,
                b.shape,
                b.at.x / 10.0,
                b.at.y / 10.0,
                b.diameter_mm
            );
        }
        out
    }
}

// One spatial index across objects prevents stacked beads on adjacent outlines,
// self-crossings, shared vertices and the seam of a closed curve.
#[derive(Default)]
struct Builder {
    layout: Layout,
    bins: HashMap<(i64, i64), Vec<usize>>,
    cell: f64,
    attempts: usize,
}

impl Builder {
    fn full(&mut self) -> bool {
        self.layout.truncated |=
            self.layout.beads.len() >= MAX_BEADS || self.attempts >= MAX_ATTEMPTS;
        self.layout.truncated
    }

    fn place(&mut self, shape: usize, at: P, spec: Spec) {
        self.attempts += 1;
        if !at.x.is_finite() || !at.y.is_finite() {
            return;
        }
        let (x, y) = (
            (at.x / self.cell).floor() as i64,
            (at.y / self.cell).floor() as i64,
        );
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(indices) = self.bins.get(&(x.saturating_add(dx), y.saturating_add(dy)))
                {
                    for &index in indices {
                        let b = &self.layout.beads[index];
                        if at.dist(b.at) + 1e-6 < (spec.diameter_mm + b.diameter_mm) * 5.0 {
                            self.layout.skipped += 1;
                            return;
                        }
                    }
                }
            }
        }
        self.bins
            .entry((x, y))
            .or_default()
            .push(self.layout.beads.len());
        self.layout.beads.push(Bead {
            shape,
            at,
            diameter_mm: spec.diameter_mm,
            color: spec.color,
        });
        self.layout.counts[shape] += 1;
    }

    fn outline(&mut self, i: usize, pts: &[P], closed: bool, spec: Spec) {
        if pts.len() < 2 {
            return;
        }
        let end = pts[pts.len() - 1];
        let close = if closed { end.dist(pts[0]) } else { 0.0 };
        let length = polyline_length(pts) + close;
        if !length.is_finite() || length < 1e-6 {
            return;
        }
        let pitch = (spec.diameter_mm + spec.gap_mm) * 10.0;
        // Closed curves share the remainder evenly, without an extra end bead.
        // On an open path centre the run, leaving equal margins at both ends.
        let n = (length / pitch).floor().max(1.0) as usize;
        let step = if closed { length / n as f64 } else { pitch };
        let mut next = if closed {
            0.0
        } else {
            (length - (n - 1) as f64 * step) * 0.5
        };
        let mut left = n;
        let mut start = 0.0;
        for (a, b) in pts
            .windows(2)
            .map(|p| (p[0], p[1]))
            .chain((close > 0.0).then_some((end, pts[0])))
        {
            let d = a.dist(b);
            if d < 1e-10 {
                continue;
            }
            while left > 0 && next <= start + d + 1e-8 {
                if self.full() {
                    return;
                }
                self.place(i, a.lerp(b, ((next - start) / d).clamp(0.0, 1.0)), spec);
                left -= 1;
                next += step;
            }
            if left == 0 {
                return;
            }
            start += d;
        }
    }

    fn fill(&mut self, i: usize, rings: &[Polyline], rule: crate::geom::FillRule, spec: Spec) {
        // Offset once by the radius so the whole bead fits. i_overlay
        // normalizes holes, so sorted edge crossings form even/odd spans.
        let inset = crate::boolean::offset(rings, rule, -spec.diameter_mm * 5.0);
        let mut bounds = Bounds::empty();
        for &p in inset.iter().flatten() {
            bounds.add(p);
        }
        if bounds.is_empty() {
            return;
        }
        let pitch = (spec.diameter_mm + spec.gap_mm) * 10.0;
        let rows = (bounds.height() / pitch).floor() as usize;
        let y0 = bounds.center().y - rows as f64 * pitch * 0.5;
        let mut xs = Vec::new();
        let mut work = 0usize;
        for row in 0..=rows {
            if self.full() {
                return;
            }
            let y = y0 + row as f64 * pitch;
            // A half-open crossing test would drop the final row on exact fits.
            // Sample infinitesimally inward but keep the centres on the grid.
            let scan = y + (bounds.center().y - y).clamp(-1e-7, 1e-7);
            xs.clear();
            for ring in &inset {
                work = work.saturating_add(ring.len());
                if work > 12_000_000 {
                    self.layout.truncated = true;
                    return;
                }
                for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                    if (a.y > scan) != (b.y > scan) {
                        xs.push(a.x + (b.x - a.x) * (scan - a.y) / (b.y - a.y));
                    }
                }
            }
            xs.sort_unstable_by(f64::total_cmp);
            for pair in xs.chunks_exact(2) {
                let cols = ((pair[1] - pair[0]) / pitch).floor() as usize;
                let x0 = (pair[0] + pair[1] - cols as f64 * pitch) * 0.5;
                for col in 0..=cols {
                    if self.full() {
                        return;
                    }
                    self.place(i, P::new(x0 + col as f64 * pitch, y), spec);
                }
            }
        }
    }
}

pub fn plan(shapes: &[Shape]) -> Layout {
    let cell = shapes
        .iter()
        .filter_map(|s| s.params.beads)
        .filter(|s| s.valid())
        .map(|s| s.diameter_mm * 10.0)
        .fold(0.0, f64::max);
    if cell == 0.0 {
        return Layout::default();
    }
    let mut builder = Builder {
        cell,
        ..Default::default()
    };
    builder.layout.counts.resize(shapes.len(), 0);
    for (i, s) in shapes.iter().enumerate() {
        let Some(spec) = s.params.beads.filter(|v| v.valid()) else {
            continue;
        };
        if s.params.hidden() {
            continue;
        }
        if builder.full() {
            break;
        }
        match (&s.geometry, spec.mode) {
            (Geometry::Fill { rings, rule }, Mode::Fill) => builder.fill(i, rings, *rule, spec),
            (Geometry::Fill { rings, .. }, Mode::Outline) => {
                for r in rings {
                    builder.outline(i, r, true, spec);
                }
            }
            (Geometry::Stroke { lines, .. }, Mode::Outline) => {
                for (line, closed) in lines {
                    builder.outline(i, line, *closed, spec);
                }
            }
            (Geometry::Stroke { .. }, Mode::Fill) => {}
        }
    }
    builder.layout
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Document;
    use crate::formats::{preview, write_format_with};

    fn doc(body: &str) -> Document {
        let xml = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="40mm" height="40mm" viewBox="0 0 40 40">{body}</svg>"#
        );
        Document::from_svg(&xml, "beads", None).unwrap()
    }

    #[test]
    fn beadwork_open_path_spacing_collision_and_hide() {
        let mut d = doc(
            r#"<path d="M0 10H10H20" fill="none" stroke="red"/><path d="M0 10H20" fill="none" stroke="blue"/>"#,
        );
        for s in &mut d.shapes {
            s.params.beads = Some(Spec::default());
        }
        let l = plan(&d.shapes);
        assert_eq!(l.counts, [8, 0]);
        assert_eq!(l.skipped, 8);
        assert!((l.beads[0].at.x + 87.5).abs() < 0.01);
        for ab in l.beads.windows(2) {
            assert!((ab[0].at.dist(ab[1].at) - 25.0).abs() < 1e-5);
        }
        d.shapes[0].params.hide = Some(true);
        assert_eq!(plan(&d.shapes).counts, [0, 8]);
        d.shapes[1].params.beads.as_mut().unwrap().gap_mm = 3.0;
        assert_eq!(plan(&d.shapes).counts, [0, 4]);
    }

    #[test]
    fn beadwork_closed_ring_no_duplicate_and_no_change_to_stitches() {
        let mut d = doc(r#"<circle cx="20" cy="20" r="10" fill="navy" stroke="blue"/>"#);
        let before = d.plan();
        d.shapes[0].params.beads = Some(Spec::default());
        let design = d.plan();
        let beads = &design.beadwork.beads;
        assert_eq!(beads.len(), 25);
        for (i, a) in beads.iter().enumerate() {
            assert!(beads[..i].iter().all(|b| b.at.dist(a.at) >= 19.999));
        }
        for ext in ["dst", "pes"] {
            let bytes = |plan| write_format_with(plan, ext, &d.settings.export_options()).unwrap();
            assert_eq!(bytes(&before), bytes(&design));
        }
        let saved = d.to_svg().unwrap();
        let again = Document::from_svg(&saved, "beads", None).unwrap();
        assert_eq!(again.shapes[0].params.beads, d.shapes[0].params.beads);
        assert!(again.shapes[1].params.beads.is_none());
        assert_eq!(again.plan().beadwork.beads.len(), 25);
        assert_eq!(design.beadwork.csv().lines().count(), 26);
        assert!(preview::write_svg(&design, &Default::default()).contains("#c49749"));
        let sheet = crate::formats::worksheet::html(&design, &Default::default()).unwrap();
        assert!(sheet.contains("25 beads") && sheet.contains("#C49749"));
        assert!(sheet.contains("20 mm scale check"));
        assert_eq!(sheet.matches("transform=\"translate(").count(), 25);
        let mut unfinished = design.clone();
        unfinished.beadwork.truncated = true;
        let partial = crate::formats::worksheet::html(&unfinished, &Default::default()).unwrap();
        assert!(!partial.contains("Bead placement guide"));
        assert!(partial.contains("Partial layout"));
    }

    #[test]
    fn beadwork_exact_fit_has_both_boundary_rows() {
        let d = doc(r#"<rect id="square_beads=fill:2:0:FFA055" width="10" height="10"/>"#);
        let l = plan(&d.shapes);
        assert_eq!(l.beads.len(), 25);
    }

    #[test]
    fn beadwork_fill_respects_holes_and_bead_radius() {
        let d = doc(
            r#"<path id="garden_beads=fill:2:1:FFA055" fill-rule="evenodd" d="M0 0H40V40H0Z M15 15H25V25H15Z"/>"#,
        );
        let l = plan(&d.shapes);
        assert!(l.beads.len() > 100);
        for bead in &l.beads {
            assert_eq!(bead.color, [255, 160, 85]);
            assert!(!bead.outside((40.01, 40.01)));
            assert!(bead.at.x.abs().max(bead.at.y.abs()) >= 59.99);
        }
        assert!(l.beads.iter().any(|b| b.outside((10.0, 10.0))));
    }

    #[test]
    fn beadwork_rejects_invalid_tokens_and_bounds_huge_paths() {
        for value in [
            "fill:NaN:1:ffffff",
            "fill:0:1:cccccc",
            "outline:2:-1:ffffff",
            "outline:2:1:0é000",
            "bad:2:1:ffffff",
            "fill:1:1:ff0000:extra",
        ] {
            assert_eq!(Spec::parse(value), None);
        }
        let mut d = doc(r#"<path d="M0 0H30" fill="none" stroke="blue"/>"#);
        let s = &mut d.shapes[0];
        s.params.beads = Some(Spec::default());
        s.geometry = Geometry::Stroke {
            lines: vec![(vec![P::default(), P::new(1e10, 0.0)], false)],
            width: 1.0,
        };
        let l = plan(&d.shapes);
        assert!(l.truncated);
        assert_eq!(l.beads.len(), MAX_BEADS);
    }
}
