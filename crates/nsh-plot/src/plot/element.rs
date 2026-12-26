//! The plot as a high-performance, interactive NSH element with 1-to-1
//! Observable Plot parity:
//!
//! - **Static plots** (no `crosshair`, `pointer`, `tip`, or explicit
//!   `Interaction::enabled`): render ONLY a single memoized Canvas 2D layer
//!   with zero pointer listeners, zero crosshair, and zero tooltip.
//! - **Observable Plot interactive plots** (`Plot.crosshair*`, `Plot.pointer*`,
//!   `tip: true | "x" | "y"`):
//!   - **Layer 1 (Memoized Static Canvas)**: paints all static marks once per
//!     `(size, scale, theme)` — never re-recorded on pointer motion.
//!   - **Layer 2 (Pointer / Crosshair / Tip Overlay Canvas)**: runs Observable
//!     Plot's exact `pointer` / `pointerX` / `pointerY` nearest-datum search
//!     (`maxRadius = 40px`, `dy/100` tiebreaker on `pointerX`, `dx/100` on
//!     `pointerY`, `px`/`py` target channels, geo centroids, facet scoping) and
//!     paints ONLY the matched 1-row pointer marks, crosshair rules + 5px-haloed
//!     axis labels, and Observable Plot `tip` callouts.

use std::cell::RefCell;
use std::rc::Rc;

use nsh_core::canvas::Drawing;
use nsh_core::prelude::Points as Pixels;
use nsh_core::prelude::*;

use crate::frame::Frame;
use crate::mark::{MarkKind, MarkStyle, PointerMode};
use crate::paint::{self, PlotCanvas};
use crate::plot::Plot;
use crate::plot::hover::{hover_targets, hoverable, interval_rect, is_annotation};
use crate::plot::layout::cell_frame;
use crate::render::{self, PreparedMark, PreparedRow, basic::DrawContext};
use crate::retained::RetainedPlot;
use crate::table::Table;
use crate::theme::PlotTheme;

/// One interactive mark's matched datum under the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointerMatch {
    pub cell: usize,
    pub mark_index: usize,
    pub row_index: usize,
    /// `true` when synthesized from a mark's `.tip(...)` option rather than a
    /// `pointer`-filtered mark itself.
    pub as_tip: bool,
}

/// What a legacy opt-in hover (`Interaction { enabled: true, .. }`) landed on.
#[derive(Clone, Debug, PartialEq)]
pub struct HoverHit {
    pub flat_index: usize,
    pub cell: usize,
    pub mark_index: usize,
    pub row_index: usize,
    pub hit_point: Point<Pixels>,
    pub dots: Vec<Point<Pixels>>,
    pub crosshair_axes: (bool, bool),
    pub facet_plot: Bounds<Pixels>,
    pub interval_box: Option<Bounds<Pixels>>,
    pub color: Hsla,
    pub title: SharedString,
    pub mark_label: SharedString,
    pub value_label: SharedString,
    pub extra_rows: Vec<(SharedString, SharedString)>,
}

fn draw_mark(mark: &PreparedMark, ctx: DrawContext<'_>) {
    use crate::mark::MarkFamily;
    let style = &mark.mark.style;
    // Text, images and tips apply offsets in their own placement.
    let shifted;
    let frame = if (style.dx != 0. || style.dy != 0.)
        && !matches!(
            mark.mark.kind,
            MarkKind::Text | MarkKind::TextX | MarkKind::TextY | MarkKind::Image | MarkKind::Tip
        ) {
        let mut plot = ctx.frame.plot;
        plot.origin += point(px(style.dx), px(style.dy));
        shifted = ctx.frame.facet(plot);
        &shifted
    } else {
        ctx.frame
    };
    let mut ctx = DrawContext { frame, ..ctx };
    match mark.mark.kind.category().family {
        MarkFamily::Radial => render::radial::draw(mark, &mut ctx),
        MarkFamily::Delaunay => render::delaunay::draw(mark, &mut ctx),
        MarkFamily::Basic => render::basic::draw(mark, &mut ctx),
    }
}

/// Whether a plot-local point sits inside `plot_size` (with a small edge
/// tolerance so points right on the domain boundary remain hoverable).
fn within_plot_local(pt: Point<Pixels>, plot_size: Size<Pixels>) -> bool {
    const EPS: f32 = 2.0;
    pt.x.0.is_finite()
        && pt.y.0.is_finite()
        && pt.x.0 >= -EPS
        && pt.x.0 <= plot_size.width.0 + EPS
        && pt.y.0 >= -EPS
        && pt.y.0 <= plot_size.height.0 + EPS
}

/// Clamp `rect` into `clip`, returning `None` if they do not overlap.
fn clamp_bounds(rect: Bounds<Pixels>, clip: Bounds<Pixels>) -> Option<Bounds<Pixels>> {
    let x0 = rect.origin.x.0.max(clip.origin.x.0);
    let y0 = rect.origin.y.0.max(clip.origin.y.0);
    let x1 = (rect.origin.x.0 + rect.size.width.0).min(clip.origin.x.0 + clip.size.width.0);
    let y1 = (rect.origin.y.0 + rect.size.height.0).min(clip.origin.y.0 + clip.size.height.0);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some(Bounds::new(
        point(px(x0), px(y0)),
        size(px(x1 - x0), px(y1 - y0)),
    ))
}

/// Infer Observable Plot's default pointer mode for `tip: true` on a mark.
fn default_tip_mode(kind: MarkKind) -> PointerMode {
    match kind {
        MarkKind::Line
        | MarkKind::LineY
        | MarkKind::AreaY
        | MarkKind::BarY
        | MarkKind::RectY
        | MarkKind::DifferenceY
        | MarkKind::RuleX
        | MarkKind::TickX
        | MarkKind::LinearRegressionY
        | MarkKind::BollingerY => PointerMode::X,
        MarkKind::LineX
        | MarkKind::AreaX
        | MarkKind::BarX
        | MarkKind::RectX
        | MarkKind::DifferenceX
        | MarkKind::RuleY
        | MarkKind::TickY
        | MarkKind::LinearRegressionX
        | MarkKind::BollingerX => PointerMode::Y,
        _ => PointerMode::XY,
    }
}

/// Resolve the pointing target `(x, y)` in facet-local pixels for `row`,
/// respecting explicit `px`/`py` channels, projected geo centroids, and
/// regular Cartesian/1D positions.
fn pointer_target_in(
    mark: &PreparedMark,
    frame: &Frame,
    row: &PreparedRow,
) -> Option<Point<Pixels>> {
    let ch = &mark.mark.channels;
    if ch.px.is_some() || ch.py.is_some() {
        let base = render::basic::position_in(mark, frame, row);
        let x = if let Some(px_ch) = &ch.px {
            let v = px_ch.read(&row.row);
            frame.x.scale.position(&v)?
        } else {
            base.map(|p| p.x.0).unwrap_or(frame.plot.size.width.0 / 2.0)
        };
        let y = if let Some(py_ch) = &ch.py {
            let v = py_ch.read(&row.row);
            frame.y.scale.position(&v)?
        } else {
            base.map(|p| p.y.0)
                .unwrap_or(frame.plot.size.height.0 / 2.0)
        };
        return Some(point(px(x), px(y)));
    }
    if mark.mark.kind == MarkKind::Geo
        && let Some(proj) = &frame.projection
        && let Some(geom) = row.row.get("geometry").and_then(|v| v.as_geo())
    {
        if let Some([lon, lat]) = crate::geo::centroid(geom)
            && let Some([x, y]) = proj.project(lon, lat)
        {
            return Some(point(px(x as f32), px(y as f32)));
        }
    }
    render::basic::position_in(mark, frame, row)
}

impl Plot {
    /// Whether any mark on this plot uses Observable Plot's `pointer`,
    /// `crosshair`, or `tip: true` interaction model.
    pub fn has_pointer_marks(&self) -> bool {
        self.marks
            .iter()
            .any(|m| m.pointer.is_some() || m.tip_option.is_some() || m.kind == MarkKind::Crosshair)
    }

    /// Whether this plot has any interactive behavior (either Observable Plot
    /// pointer/crosshair/tip marks or an explicit `.interaction(...)`).
    pub fn is_interactive(&self) -> bool {
        self.has_pointer_marks() || self.interaction.enabled
    }

    /// Resolve the pipeline, layout, scales and colors for `size` and `theme`,
    /// caching them on this plot so painting and hit-testing share one view.
    pub fn resolve(&mut self, size: Size<Pixels>, theme: &PlotTheme) {
        let bounds = Bounds::new(point(px(0.0), px(0.0)), size);
        let (facets, colors, frame, grid) = self.resolve_for_paint(bounds, theme);
        self.facets_cache = Some(Rc::new(facets));
        self.colors_cache = Some(Rc::new(colors));
        self.frame_cache = Some(frame);
        self.facet_cache = Some(grid);
    }

    /// Paint the resolved static chart (title, caption, legend, grid, static
    /// marks, axes) into `canvas`. Pointer-filtered and crosshair marks are
    /// omitted here because they render dynamically on the overlay canvas.
    pub fn paint_to_canvas(
        &self,
        bounds: Bounds<Pixels>,
        theme: &PlotTheme,
        canvas: &mut PlotCanvas,
    ) {
        self.paint_with_audit(bounds, theme, canvas, None);
    }

    pub(crate) fn paint_with_audit(
        &self,
        bounds: Bounds<Pixels>,
        theme: &PlotTheme,
        canvas: &mut PlotCanvas,
        mut audit: Option<&mut Vec<crate::MarkAudit>>,
    ) {
        let (Some(facets), Some(frame), Some(grid), Some(colors)) = (
            self.facets_cache.as_ref(),
            self.frame_cache.as_ref(),
            self.facet_cache.as_ref(),
            self.colors_cache.as_ref(),
        ) else {
            return;
        };

        let appear = self.appear_progress;

        self.paint_title(bounds, theme, canvas);
        self.paint_caption(bounds, theme, canvas);
        self.paint_legend(frame.bounds, theme, canvas, facets, colors);

        let (x_grid, y_grid) = (
            self.scales.x.grid.unwrap_or(self.grid) && self.x_axis_anchor().is_some(),
            self.scales.y.grid.unwrap_or(self.grid) && self.y_axis_anchor().is_some(),
        );
        if x_grid || y_grid {
            crate::frame::paint_grid(frame, theme, canvas, x_grid, y_grid, grid);
        }
        let no_axes = self.no_axes;
        let (fx_grid, fy_grid) = (
            (self.scales.fx.grid == Some(true) && !no_axes).then_some(&self.scales.fx),
            (self.scales.fy.grid == Some(true) && !no_axes).then_some(&self.scales.fy),
        );
        if fx_grid.is_some() || fy_grid.is_some() {
            crate::frame::paint_facet_grid(frame, theme, canvas, grid, fx_grid, fy_grid);
        }

        let mut row_offset = 0;
        for (cell, marks) in facets.iter().enumerate() {
            let facet_frame = cell_frame(frame, grid, cell);
            let skip = grid.is_faceted() && grid.is_empty(cell);
            for (index, mark) in marks.iter().enumerate() {
                let offset = row_offset;
                row_offset += mark.rows.len();
                // Pointer-filtered and crosshair marks paint only when hovered!
                let hover = mark.mark.pointer.is_some() || mark.mark.kind == MarkKind::Crosshair;
                if let Some(records) = audit.as_mut() {
                    records.push(crate::MarkAudit {
                        kind: mark.mark.kind.name(),
                        furniture: mark.mark.kind.is_furniture(),
                        cell,
                        index,
                        rows: mark.rows.len(),
                        max_y: mark
                            .rows
                            .iter()
                            .filter_map(|r| r.y_value().as_number())
                            .reduce(f64::max),
                        populated: !skip,
                        hover,
                        start: crate::debug_dump::audit::position(canvas),
                        ..Default::default()
                    });
                }
                if skip || hover {
                    continue;
                }
                canvas.with_composite(mark.mark.style.mix_blend_mode, |canvas| {
                    let ctx = DrawContext {
                        frame: &facet_frame,
                        theme,
                        mark_index: index,
                        appear,
                        hover_progress: self.hover_progress,
                        hovered: self.hover,
                        row_offset: offset,
                        colors,
                        clip: mark.mark.style.clip,
                        x_axis_anchor: self.x_axis_anchor(),
                        y_axis_anchor: self.y_axis_anchor(),
                        canvas,
                    };
                    draw_mark(mark, ctx);
                });
            }
        }
        if let Some(last) = audit.as_mut().and_then(|records| records.last_mut()) {
            last.end = crate::debug_dump::audit::position(canvas);
        }

        canvas.with_clip_rect(bounds, |canvas| {
            self.paint_axes_layer(frame, grid, theme, canvas, audit.map(Vec::as_mut_slice));
        });
    }

    /// Resolve and record the full static chart as an NSH Canvas [`Drawing`].
    pub fn render_drawing(
        &mut self,
        size: Size<Pixels>,
        theme: &PlotTheme,
        scale_factor: f32,
    ) -> Drawing {
        self.resolve(size, theme);
        let bounds = Bounds::new(point(px(0.0), px(0.0)), size);
        let mut plot_canvas = PlotCanvas::new(scale_factor);
        self.paint_to_canvas(bounds, theme, &mut plot_canvas);
        plot_canvas.finish()
    }

    /// Resolve and record the full static chart as an NSH [`Painter`].
    pub fn render_painter(
        &mut self,
        size: Size<Pixels>,
        theme: &PlotTheme,
        scale_factor: f32,
    ) -> Painter {
        self.resolve(size, theme);
        let bounds = Bounds::new(point(px(0.0), px(0.0)), size);
        let mut plot_canvas = PlotCanvas::new(scale_factor);
        self.paint_to_canvas(bounds, theme, &mut plot_canvas);
        plot_canvas.into_painter()
    }

    /// Run Observable Plot's exact `pointer` / `pointerX` / `pointerY` search
    /// for all interactive marks (`pointer`, `crosshair`, `tip: true`) at
    /// figure-local coordinates `position`.
    pub fn pointer_hit_test(&self, position: Point<Pixels>) -> Vec<PointerMatch> {
        let (Some(frame), Some(grid), Some(facets)) = (
            self.frame_cache.as_ref(),
            self.facet_cache.as_ref(),
            self.facets_cache.as_ref(),
        ) else {
            return Vec::new();
        };

        // Ignore axis gutters outside the plot frame.
        if !frame.plot.contains(&position) {
            return Vec::new();
        }

        let cell_frames: Vec<Frame> = (0..facets.len())
            .map(|cell| cell_frame(frame, grid, cell))
            .collect();

        // On faceted plots, match only within the facet panel under the pointer.
        let active_cell = if grid.is_faceted() {
            let Some(cell) = cell_frames
                .iter()
                .enumerate()
                .find(|(c, cf)| !grid.is_empty(*c) && cf.plot.contains(&position))
                .map(|(c, _)| c)
            else {
                return Vec::new();
            };
            Some(cell)
        } else {
            None
        };

        let mut matches = Vec::new();
        for (cell, marks) in facets.iter().enumerate() {
            if let Some(active) = active_cell
                && cell != active
            {
                continue;
            }
            if grid.is_faceted() && grid.is_empty(cell) {
                continue;
            }
            let facet_frame = &cell_frames[cell];
            let local = position - facet_frame.plot.origin;

            for (mark_index, mark) in marks.iter().enumerate() {
                // Determine pointer specs for this mark (a mark can have
                // `pointer` / `Crosshair`, and/or `tip_option`).
                let mut specs: smallvec::SmallVec<[(PointerMode, f32, bool); 2]> =
                    smallvec::SmallVec::new();
                if let Some(cfg) = mark.mark.pointer {
                    specs.push((cfg.mode, cfg.max_radius, false));
                } else if mark.mark.kind == MarkKind::Crosshair {
                    specs.push((PointerMode::XY, 40.0, false));
                }
                if let Some(tip) = mark.mark.tip_option {
                    let mode = tip.mode.unwrap_or_else(|| default_tip_mode(mark.mark.kind));
                    specs.push((mode, tip.max_radius, true));
                }

                for (mode, max_radius, as_tip) in specs {
                    let mut contained: Option<usize> = None;
                    let mut best: Option<(usize, f32)> = None;

                    for (row_index, row) in mark.rows.iter().enumerate() {
                        let Some(pt) = pointer_target_in(mark, facet_frame, row) else {
                            continue;
                        };
                        if !within_plot_local(pt, facet_frame.plot.size) {
                            continue;
                        }
                        // Interval body hit (bars, rects, cells) beats radius check.
                        if interval_rect(mark, row, facet_frame).is_some_and(|r| r.contains(&local))
                        {
                            contained = Some(row_index);
                            continue;
                        }
                        let dx = pt.x.0 - local.x.0;
                        let dy = pt.y.0 - local.y.0;
                        let score = match mode {
                            PointerMode::XY => {
                                let d2 = dx * dx + dy * dy;
                                if d2 > max_radius * max_radius {
                                    continue;
                                }
                                d2
                            }
                            PointerMode::X => {
                                if dx.abs() > max_radius {
                                    continue;
                                }
                                // Observable Plot pointerX: non-dominant axis scaled by 1/100
                                // so vertical pointer movement selects between series.
                                let ny = dy / 100.0;
                                dx * dx + ny * ny
                            }
                            PointerMode::Y => {
                                if dy.abs() > max_radius {
                                    continue;
                                }
                                let nx = dx / 100.0;
                                nx * nx + dy * dy
                            }
                        };
                        if best.is_none_or(|(_, b)| score < b) {
                            best = Some((row_index, score));
                        }
                    }

                    if let Some(row_index) = contained.or_else(|| best.map(|(idx, _)| idx)) {
                        matches.push(PointerMatch {
                            cell,
                            mark_index,
                            row_index,
                            as_tip,
                        });
                    }
                }
            }
        }
        matches
    }

    /// Paint the matched Observable Plot interactive marks (`crosshair`,
    /// `pointer`-filtered marks, and `tip: true` callouts) onto an overlay
    /// [`Painter`].
    pub fn paint_pointer_matches(
        &self,
        matches: &[PointerMatch],
        theme: &PlotTheme,
        scale_factor: f32,
    ) -> Painter {
        if matches.is_empty() {
            return Painter::new();
        }
        let (Some(facets), Some(frame), Some(grid), Some(colors)) = (
            self.facets_cache.as_ref(),
            self.frame_cache.as_ref(),
            self.facet_cache.as_ref(),
            self.colors_cache.as_ref(),
        ) else {
            return Painter::new();
        };

        let mut plot_canvas = PlotCanvas::new(scale_factor);
        for &m in matches {
            let Some(mark) = facets.get(m.cell).and_then(|ms| ms.get(m.mark_index)) else {
                continue;
            };
            let Some(row) = mark.rows.get(m.row_index) else {
                continue;
            };
            let facet_frame = cell_frame(frame, grid, m.cell);

            let mut single_mark = mark.mark.clone();
            if m.as_tip {
                single_mark.kind = MarkKind::Tip;
                single_mark.pointer = None;
                single_mark.tip_option = None;
                // Keep tip callout legible with theme background/border rather
                // than inheriting the data mark's fill/stroke color.
                single_mark.channels.fill = None;
                single_mark.channels.stroke = None;
                let defaults = MarkStyle::default();
                single_mark.style.fill = defaults.fill;
                single_mark.style.stroke = defaults.stroke;
                single_mark.style.stroke_width = 1.0;
                single_mark.style.dx = 0.0;
                single_mark.style.dy = 0.0;
                single_mark.style.clip = false;
                if mark.mark.channels.fill.is_some()
                    || mark.mark.channels.stroke.is_some()
                    || row.z.is_some()
                {
                    single_mark.style.tip_swatch = Some(colors.identity(mark, m.mark_index, row));
                }
            }

            let single = PreparedMark {
                mark: single_mark,
                rows: vec![row.clone()],
                raster: mark.raster.clone(),
                filtered_domain: Default::default(),
                density_max: mark.density_max,
                dodge_along_x: mark.dodge_along_x,
            };

            let ctx = DrawContext {
                frame: &facet_frame,
                theme,
                mark_index: m.mark_index,
                appear: 1.0,
                hover_progress: 1.0,
                hovered: None,
                row_offset: 0,
                colors,
                clip: single.mark.style.clip,
                x_axis_anchor: self.x_axis_anchor(),
                y_axis_anchor: self.y_axis_anchor(),
                canvas: &mut plot_canvas,
            };
            draw_mark(&single, ctx);
        }
        plot_canvas.into_painter()
    }

    /// Find the datum under figure-local pointer coordinates `position` for
    /// legacy opt-in `Interaction { enabled: true, .. }`.
    pub fn hit_test(&self, position: Point<Pixels>) -> Option<HoverHit> {
        if !self.interaction.enabled {
            return None;
        }
        let frame = self.frame_cache.as_ref()?;
        let grid = self.facet_cache.as_ref()?;
        let facets = self.facets_cache.as_ref()?;
        let colors = self.colors_cache.as_ref()?;

        if !frame.plot.contains(&position) {
            return None;
        }
        let cell_frames: Vec<Frame> = (0..facets.len())
            .map(|cell| cell_frame(frame, grid, cell))
            .collect();

        let active_cell = if grid.is_faceted() {
            let cell = cell_frames
                .iter()
                .enumerate()
                .find(|(c, cf)| !grid.is_empty(*c) && cf.plot.contains(&position))
                .map(|(c, _)| c)?;
            Some(cell)
        } else {
            None
        };

        let has_plotted_data = facets.iter().enumerate().any(|(cell, marks)| {
            active_cell.is_none_or(|c| c == cell)
                && !(grid.is_faceted() && grid.is_empty(cell))
                && marks
                    .iter()
                    .any(|m| hoverable(m) && !is_annotation(m) && !m.rows.is_empty())
        });

        let targets = hover_targets(facets);
        let mut contained: Option<(usize, Point<Pixels>)> = None;
        let mut best: Option<(usize, Point<Pixels>, f32)> = None;

        for (flat, &(cell, mark_index, row_index)) in targets.iter().enumerate() {
            if let Some(active) = active_cell
                && cell != active
            {
                continue;
            }
            if grid.is_faceted() && grid.is_empty(cell) {
                continue;
            }
            let mark = &facets[cell][mark_index];
            if !hoverable(mark) {
                continue;
            }
            if has_plotted_data && is_annotation(mark) {
                continue;
            }
            let Some(row) = mark.rows.get(row_index) else {
                continue;
            };
            let facet_frame = &cell_frames[cell];
            let local_in_facet = position - facet_frame.plot.origin;
            let Some(pt_in_facet) = render::basic::position_in(mark, facet_frame, row) else {
                continue;
            };
            if !within_plot_local(pt_in_facet, facet_frame.plot.size) {
                continue;
            }
            let lift = facet_frame.plot.origin - frame.plot.origin;
            let pt_in_plot = pt_in_facet + lift;
            if interval_rect(mark, row, facet_frame).is_some_and(|r| r.contains(&local_in_facet)) {
                contained = Some((flat, pt_in_plot));
            }
            let dx = pt_in_facet.x.0 - local_in_facet.x.0;
            let dy = pt_in_facet.y.0 - local_in_facet.y.0;
            let distance = dx * dx + dy * dy;
            if best.as_ref().is_none_or(|(_, _, b)| distance < *b) {
                best = Some((flat, pt_in_plot, distance));
            }
        }

        let (flat, hit) = contained.or_else(|| best.map(|(flat, pt, _)| (flat, pt)))?;
        self.build_hover_hit(flat, hit, &targets, &cell_frames, frame, facets, colors)
    }

    /// Resolve a [`HoverHit`] for legacy keyboard stepping.
    pub fn step_hover(&self, current: Option<usize>, delta: isize) -> Option<HoverHit> {
        if !self.interaction.enabled {
            return None;
        }
        let frame = self.frame_cache.as_ref()?;
        let grid = self.facet_cache.as_ref()?;
        let facets = self.facets_cache.as_ref()?;
        let colors = self.colors_cache.as_ref()?;
        let cell_frames: Vec<Frame> = (0..facets.len())
            .map(|cell| cell_frame(frame, grid, cell))
            .collect();
        let has_plotted_data = facets.iter().enumerate().any(|(cell, marks)| {
            !(grid.is_faceted() && grid.is_empty(cell))
                && marks
                    .iter()
                    .any(|m| hoverable(m) && !is_annotation(m) && !m.rows.is_empty())
        });
        let targets = hover_targets(facets);
        let valid: Vec<(usize, Point<Pixels>)> = targets
            .iter()
            .enumerate()
            .filter_map(|(flat, &(cell, mark_index, row_index))| {
                if grid.is_faceted() && grid.is_empty(cell) {
                    return None;
                }
                let mark = &facets[cell][mark_index];
                if !hoverable(mark) || (has_plotted_data && is_annotation(mark)) {
                    return None;
                }
                let row = mark.rows.get(row_index)?;
                let facet_frame = &cell_frames[cell];
                let pt_in_facet = render::basic::position_in(mark, facet_frame, row)?;
                if !within_plot_local(pt_in_facet, facet_frame.plot.size) {
                    return None;
                }
                let lift = facet_frame.plot.origin - frame.plot.origin;
                Some((flat, pt_in_facet + lift))
            })
            .collect();
        if valid.is_empty() {
            return None;
        }
        let next_pos = match current.and_then(|c| valid.iter().position(|(f, _)| *f == c)) {
            Some(pos) => (pos as isize + delta).rem_euclid(valid.len() as isize) as usize,
            None if delta < 0 => valid.len() - 1,
            None => 0,
        };
        let (flat, hit) = valid[next_pos];
        self.build_hover_hit(flat, hit, &targets, &cell_frames, frame, facets, colors)
    }

    pub(crate) fn row_for_hit(&self, hit: &HoverHit) -> Option<&Table> {
        self.facets_cache
            .as_ref()?
            .get(hit.cell)?
            .get(hit.mark_index)?
            .rows
            .get(hit.row_index)
            .map(|r| &r.row)
    }

    #[allow(clippy::too_many_arguments)]
    fn build_hover_hit(
        &self,
        flat: usize,
        hit_local: Point<Pixels>,
        targets: &[(usize, usize, usize)],
        cell_frames: &[Frame],
        frame: &Frame,
        facets: &[Vec<PreparedMark>],
        colors: &render::color::PlotColors,
    ) -> Option<HoverHit> {
        let (cell, mark_index, row_index) = *targets.get(flat)?;
        let facet_frame = &cell_frames[cell];
        let lift = facet_frame.plot.origin - frame.plot.origin;
        let mark = facets.get(cell)?.get(mark_index)?;
        let row = mark.rows.get(row_index)?;
        let color = colors.identity(mark, mark_index, row);

        let interval = interval_rect(mark, row, facet_frame);
        let interval_box = interval.and_then(|r| {
            let abs = Bounds::new(facet_frame.plot.origin + r.origin, r.size);
            clamp_bounds(abs, facet_frame.plot)
        });

        let dots: Vec<Point<Pixels>> = if interval.is_some() {
            vec![hit_local]
        } else {
            let along_y = mark.mark.kind.is_y_only();
            let key = |other: &render::PreparedRow| {
                if along_y {
                    other.y_value().key()
                } else {
                    other.x_value().key()
                }
            };
            let hovered_key = key(row);
            let series_dots: Vec<Point<Pixels>> = mark
                .rows
                .iter()
                .filter(|other| key(other) == hovered_key)
                .filter_map(|other| {
                    let pt = render::basic::position_in(mark, facet_frame, other)?;
                    within_plot_local(pt, facet_frame.plot.size).then_some(pt + lift)
                })
                .collect();
            if series_dots.is_empty() {
                vec![hit_local]
            } else {
                series_dots
            }
        };

        let x_val = row.x_value();
        let y_val = row.y_value();
        let x_str = if !x_val.is_null() {
            x_val.label()
        } else if let (Some(x1), Some(x2)) = (&row.x1, &row.x2) {
            SharedString::from(format!("{} – {}", x1.label(), x2.label()))
        } else {
            SharedString::default()
        };
        let y_str = if !y_val.is_null() {
            y_val.label()
        } else if let (Some(y1), Some(y2)) = (&row.y1, &row.y2) {
            SharedString::from(format!("{} – {}", y1.label(), y2.label()))
        } else {
            SharedString::default()
        };

        let explicit_title = mark
            .mark
            .channels
            .title
            .as_ref()
            .map(|channel| channel.read(&row.row).label())
            .filter(|t| !t.is_empty());

        let mark_label = mark
            .mark
            .title
            .clone()
            .unwrap_or_else(|| mark.mark.kind.name().into());

        let (title, value_label) = if y_str.is_empty() && !x_str.is_empty() {
            let title = explicit_title
                .or_else(|| row.z.as_ref().map(|z| z.label()))
                .unwrap_or_default();
            (title, x_str)
        } else if x_str.is_empty() && !y_str.is_empty() {
            let title = explicit_title
                .or_else(|| row.z.as_ref().map(|z| z.label()))
                .unwrap_or_default();
            (title, y_str)
        } else {
            let title = explicit_title.unwrap_or(x_str);
            (title, y_str)
        };

        let mut extra_rows = Vec::new();
        if let Some(z) = &row.z {
            let z_label = z.label();
            if !z_label.is_empty() && z_label != title {
                extra_rows.push((SharedString::from("series"), z_label));
            }
        }
        for name in ["group", "name", "label"] {
            if let Some(value) = row.row.get(name)
                && !value.is_null()
            {
                let v = value.label();
                if !v.is_empty() && v != title {
                    extra_rows.push((SharedString::from(name), v));
                }
            }
        }

        if self.tooltip_formatter.is_none()
            && self.tooltip_content.is_none()
            && title.is_empty()
            && value_label.is_empty()
            && extra_rows.is_empty()
        {
            return None;
        }

        let crosshair_axes = if self.projection.is_some() {
            (false, false)
        } else {
            (self.reads_axis(true), self.reads_axis(false))
        };

        Some(HoverHit {
            flat_index: flat,
            cell,
            mark_index,
            row_index,
            hit_point: frame.absolute(hit_local),
            dots: dots.into_iter().map(|p| frame.absolute(p)).collect(),
            crosshair_axes,
            facet_plot: facet_frame.plot,
            interval_box,
            color,
            title,
            mark_label,
            value_label,
            extra_rows,
        })
    }
}

/// Replay a cached static [`Drawing`] into a fresh [`Painter`], optionally
/// wrapped in a native `AnimatedValue` clip reveal while appearing.
fn replay_drawing_with_appear(
    drawing: &Drawing,
    size: Size<Pixels>,
    appear: Option<&AnimatedValue>,
) -> Painter {
    let mut p = Painter::new();
    if let Some(progress) = appear {
        let width = progress.mul(size.width.0);
        p = p
            .save()
            .begin_path()
            .move_to(0.0, 0.0)
            .line_to(&width, 0.0)
            .line_to(&width, size.height.0)
            .line_to(0.0, size.height.0)
            .close_path()
            .clip();
    }
    for op in &drawing.ops {
        p = p.op(op.clone());
    }
    if appear.is_some() {
        p = p.restore();
    }
    p
}

/// Record the legacy opt-in hover overlay (when `.interaction(Interaction { enabled: true, .. })`
/// is explicitly set without Observable Plot pointer/crosshair marks).
fn paint_legacy_hover_overlay(
    hit: &HoverHit,
    interaction: &crate::plot::Interaction,
    theme: &PlotTheme,
    fade: &AnimatedValue,
) -> Painter {
    let plot = hit.facet_plot;
    let mut p = Painter::new().save().global_alpha(fade);
    p = p.save().begin_path().rect(plot).clip();

    if interaction.crosshair && hit.crosshair_axes != (false, false) {
        let line_color = paint::alpha(theme.axis, 0.34);
        let (has_x, has_y) = hit.crosshair_axes;
        let x = hit.hit_point.x.0;
        let y = hit.hit_point.y.0;
        if has_x {
            p = p
                .stroke_color(line_color)
                .line_width(px(1.0))
                .begin_path()
                .move_to(px(x), plot.origin.y)
                .line_to(px(x), plot.origin.y + plot.size.height)
                .stroke();
        }
        if has_y {
            p = p
                .stroke_color(line_color)
                .line_width(px(1.0))
                .begin_path()
                .move_to(plot.origin.x, px(y))
                .line_to(plot.origin.x + plot.size.width, px(y))
                .stroke();
        }
    }

    // An interval (a bar, a cell) is framed in `currentColor`: it fills
    // itself with the datum's color, on which a frame of that color would
    // not show.
    if interaction.highlight
        && let Some(box_bounds) = hit.interval_box
    {
        p = p
            .fill_color(paint::alpha(theme.axis, 0.08))
            .fill_rect(
                box_bounds.origin.x,
                box_bounds.origin.y,
                box_bounds.size.width,
                box_bounds.size.height,
            )
            .stroke_color(paint::alpha(theme.mark_color, 0.9))
            .line_width(px(1.5))
            .stroke_rect(box_bounds);
    }

    p = p.restore();

    // A point's dots; an interval is framed instead.
    if interaction.highlight && hit.interval_box.is_none() {
        let halo = paint::alpha(hit.color, 0.22);
        for &dot in &hit.dots {
            p = p
                .begin_path()
                .arc(
                    dot.x,
                    dot.y,
                    px(6.5),
                    radians(0.0),
                    radians(std::f32::consts::TAU),
                )
                .fill_color(halo)
                .fill()
                .begin_path()
                .arc(
                    dot.x,
                    dot.y,
                    px(3.8),
                    radians(0.0),
                    radians(std::f32::consts::TAU),
                )
                .fill_color(hit.color)
                .fill()
                .stroke_color(theme.background)
                .line_width(px(1.5))
                .stroke();
        }
    }

    p.restore()
}

fn place_tooltip(
    cursor: Point<Pixels>,
    plot_size: Size<Pixels>,
    tip_size: Size<Pixels>,
) -> (f32, f32) {
    let w = if tip_size.width.0 > 1.0 {
        tip_size.width.0
    } else {
        172.0
    };
    let h = if tip_size.height.0 > 1.0 {
        tip_size.height.0
    } else {
        56.0
    };
    let gap = 12.0_f32;
    let pad = 6.0_f32;
    let max_x = (plot_size.width.0 - w - pad).max(pad);
    let max_y = (plot_size.height.0 - h - pad).max(pad);

    let x = if cursor.x.0 + gap + w + pad <= plot_size.width.0 {
        cursor.x.0 + gap
    } else {
        (cursor.x.0 - gap - w).clamp(pad, max_x)
    };
    let y = if cursor.y.0 + gap + h + pad <= plot_size.height.0 {
        cursor.y.0 + gap
    } else {
        (cursor.y.0 - gap - h).clamp(pad, max_y)
    };
    (x, y)
}

/// The opt-in tooltip's card around `body`, in the theme's tooltip colors.
fn tooltip_card(theme: &PlotTheme, body: AnyElement) -> AnyElement {
    view()
        .min_w(px(136.0))
        .max_w(px(260.0))
        .px(px(10.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(theme.tooltip_background)
        .border_1()
        .border_color(theme.tooltip_border)
        .shadow([BoxShadow {
            offset_x: px(0.0),
            offset_y: px(4.0),
            blur: px(12.0),
            spread: px(0.0),
            color: nsh_core::Color::rgba(0, 0, 0, 38),
            inset: false,
        }])
        .child(body)
        .into_element()
}

/// Build the NSH view tree for a [`RetainedPlot`].
pub(crate) fn build_plot_element(retained: RetainedPlot) -> AnyElement {
    let has_pointer = retained.has_pointer_marks();
    let legacy_interactive = !has_pointer && retained.legacy_interactive();
    let interaction = retained.interaction();
    let a11y_label = retained.accessibility_title();

    let layout_size = signal(Size::new(px(0.0), px(0.0)));

    // One-shot appear animation driven natively by the platform animator.
    let reveal = retained.appears() && !retained.appeared() && !reduce_motion();
    let appear_val = animated_value(if reveal { 0.0 } else { 1.0 });
    let appearing = signal(reveal);
    let plot = retained.clone();
    let started = RefCell::new(false);
    effect(move || {
        let sz = layout_size.get();
        if sz.width.0 <= 0.0 || sz.height.0 <= 0.0 || started.replace(true) {
            return;
        }
        if plot.begin_appear() && reveal && !reduce_motion() {
            spawn(async move {
                let _ = appear_val
                    .timing_with(1.0, Timing::new(220.0, Easing::EaseOut))
                    .await;
                appearing.set(false);
            });
        } else {
            appear_val.set(1.0);
            appearing.set(false);
        }
    });

    // Layer 1: Memoized static chart canvas (never re-records on hover!).
    let base_plot = retained.clone();
    let static_canvas = canvas(move || {
        let sz = layout_size.get();
        if sz.width.0 <= 0.0 || sz.height.0 <= 0.0 {
            return Painter::new();
        }
        let theme = PlotTheme::current();
        let scale = pixel_ratio();
        let drawing = base_plot.cached_drawing(sz, &theme, scale);
        let clip_anim = appearing.get().then_some(&appear_val);
        replay_drawing_with_appear(&drawing, sz, clip_anim)
    })
    .on_layout(move |b: &Bounds<Pixels>| {
        if b.size != layout_size.get_untracked() {
            layout_size.set(b.size);
        }
    });

    if !has_pointer && !legacy_interactive {
        let mut chart = static_canvas
            .size_full()
            .accessible(true)
            .role(AccessibilityRole::Image);
        if let Some(label) = a11y_label {
            chart = chart.label(label);
        }
        return chart.into_element();
    }

    let mut root = view()
        .relative()
        .size_full()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .child(
            static_canvas
                .absolute()
                .inset_0()
                .pointer_events(PointerEvents::None),
        );

    if let Some(label) = a11y_label {
        root = root.label(label);
    }

    // Mode A: Observable Plot native pointer / crosshair / tip marks.
    if has_pointer {
        let active_matches = signal(Vec::<PointerMatch>::new());
        let overlay_plot = retained.clone();
        let overlay_canvas = canvas(move || {
            let matches = active_matches.get();
            if matches.is_empty() {
                return Painter::new();
            }
            let theme = PlotTheme::current();
            let scale = pixel_ratio();
            overlay_plot.paint_pointer_matches(&matches, &theme, scale)
        })
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None);

        let hit_plot = retained.clone();
        let leave_plot = retained.clone();
        if retained.takes_presses() {
            let press_plot = retained.clone();
            root = root.on_mouse_up(move |e: &MouseEvent| {
                if let Some(m) = press_plot.pointer_hit_test(e.position).first() {
                    press_plot.emit_press(m.cell, m.mark_index, m.row_index);
                }
            });
        }
        root = root
            .on_mouse_move(move |e: &MouseEvent| {
                if e.pressed_button.is_some() {
                    return;
                }
                let next = hit_plot.pointer_hit_test(e.position);
                if next != active_matches.get_untracked() {
                    hit_plot.emit_hover_matches(&next);
                    active_matches.set(next);
                }
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                if !active_matches.get_untracked().is_empty() {
                    leave_plot.emit_hover_matches(&[]);
                    active_matches.set(Vec::new());
                }
            })
            .child(overlay_canvas);

        return root.into_element();
    }

    // Mode B: Legacy opt-in `Interaction { enabled: true, .. }`.
    if legacy_interactive {
        let last_hit = signal(None::<HoverHit>);
        let hover_active = signal(false);
        let tip_size = signal(Size::new(px(0.0), px(0.0)));
        let last_cursor = signal(point(px(0.0), px(0.0)));
        let focused = signal(false);
        let hover_fade = animated_value(0.0);
        let tip_x = animated_value(0.0);
        let tip_y = animated_value(0.0);

        // `on_hover` hears of each datum the hover shows, by the pointer or
        // the keys, and of the hover going.
        let hover_plot = retained.clone();
        let reported = RefCell::new(None::<usize>);
        effect(move || {
            let hit = if hover_active.get() { last_hit.get() } else { None };
            let index = hit.as_ref().map(|hit| hit.flat_index);
            if reported.replace(index) != index {
                hover_plot.emit_hover_hit(hit.as_ref());
            }
        });

        effect(move || {
            let tsz = tip_size.get();
            if tsz.width.0 > 0.0 && hover_active.get_untracked() {
                let (tx, ty) = place_tooltip(
                    last_cursor.get_untracked(),
                    layout_size.get_untracked(),
                    tsz,
                );
                tip_x.set(tx);
                tip_y.set(ty);
            }
        });

        let step_plot = retained.clone();
        let step_by = move |delta: isize| {
            let current = hover_active
                .get_untracked()
                .then(|| last_hit.get_untracked().map(|h| h.flat_index))
                .flatten();
            if let Some(hit) = step_plot.step_hover(current, delta) {
                let anchor = hit.hit_point;
                last_cursor.set(anchor);
                let (tx, ty) = place_tooltip(
                    anchor,
                    layout_size.get_untracked(),
                    tip_size.get_untracked(),
                );
                tip_x.set(tx);
                tip_y.set(ty);
                last_hit.set(Some(hit));
                hover_active.set(true);
                hover_fade.set(1.0);
            }
        };
        let key_opts = KeyOptions {
            for_focus: true,
            ..Default::default()
        };
        let step_next = step_by.clone();
        on_key_with("ArrowRight", key_opts, move |_| {
            if focused.get_untracked() {
                step_next(1);
            }
        });
        let step_prev = step_by;
        on_key_with("ArrowLeft", key_opts, move |_| {
            if focused.get_untracked() {
                step_prev(-1);
            }
        });
        if retained.takes_presses() {
            for key in ["Enter", "Space"] {
                let press_plot = retained.clone();
                on_key_with(key, key_opts, move |_| {
                    if focused.get_untracked()
                        && hover_active.get_untracked()
                        && let Some(hit) = last_hit.get_untracked()
                    {
                        press_plot.emit_press(hit.cell, hit.mark_index, hit.row_index);
                    }
                });
            }
        }
        on_key_with("Escape", key_opts, move |_| {
            if focused.get_untracked() && hover_active.get_untracked() {
                hover_active.set(false);
                hover_fade.set(0.0);
            }
        });

        let interaction_for_overlay = interaction.clone();
        let overlay_canvas = canvas(move || {
            let Some(hit) = last_hit.get() else {
                return Painter::new();
            };
            let theme = PlotTheme::current();
            paint_legacy_hover_overlay(&hit, &interaction_for_overlay, &theme, &hover_fade)
        })
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None);

        let tooltip_plot = retained.clone();
        let tooltip_layer = view()
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .pointer_events(PointerEvents::None)
            .bind_translate_x(&tip_x)
            .bind_translate_y(&tip_y)
            .bind_opacity(&hover_fade)
            .on_layout(move |b: &Bounds<Pixels>| {
                if b.size.width.0 > 0.0 && b.size != tip_size.get_untracked() {
                    tip_size.set(b.size);
                }
            })
            .child(dynamic(move || {
                let theme = PlotTheme::current();
                // The app's one element, made again only with the theme:
                // it reads no hover here, the app fills it from `on_hover`.
                if let Some(content) = tooltip_plot.tooltip_content() {
                    return tooltip_card(&theme, content);
                }
                let Some(hit) = last_hit.get() else {
                    return view().into_element();
                };
                let card_body: AnyElement = if let Some(custom) = tooltip_plot.custom_tooltip(&hit)
                {
                    custom
                } else {
                    // One surface for the entire tooltip, including its swatch.
                    let rows = hit.extra_rows.len()
                        + usize::from(!hit.title.is_empty())
                        + usize::from(!hit.value_label.is_empty());
                    let family = if theme.font_family.is_empty() {
                        "sans-serif"
                    } else {
                        theme.font_family.as_str()
                    };
                    let title_font = format!("600 12px {family}");
                    let body_font = format!("12px {family}");
                    let font = paint::FontSpec::new(family.to_owned());
                    let width = |s: &str| paint::measure_text_metrics(s, 12., &font).0;
                    let w = hit
                        .extra_rows
                        .iter()
                        .map(|(k, v)| width(k) + width(v) + 12.)
                        .fold(width(&hit.title) * 1.1, f32::max)
                        .max(width(&hit.mark_label) + width(&hit.value_label) + 26.)
                        .clamp(116., 240.);
                    let fg = theme.tooltip_foreground;
                    let muted = theme.tooltip_muted;
                    canvas(move || {
                        use nsh_core::canvas::CanvasTextAlign;
                        let mut p = Painter::new();
                        let mut y = 13.;
                        if !hit.title.is_empty() {
                            p = p.font(&title_font).fill_style(fg).fill_text_max_width(
                                hit.title.as_str(),
                                0.,
                                y,
                                px(w),
                            );
                            y += 18.;
                        }
                        let main = (!hit.value_label.is_empty())
                            .then_some((&hit.mark_label, &hit.value_label));
                        for (i, (key, value)) in main
                            .into_iter()
                            .chain(hit.extra_rows.iter().map(|(k, v)| (k, v)))
                            .enumerate()
                        {
                            let swatch = i == 0 && !hit.value_label.is_empty();
                            let x = if swatch { 14. } else { 0. };
                            if swatch {
                                p = p.fill_style(hit.color).fill_rect(0., y - 8., 8., 8.);
                            }
                            let right = paint::measure_text_metrics(value, 12., &font)
                                .0
                                .min(w * 0.6);
                            p = p
                                .font(&body_font)
                                .text_align(CanvasTextAlign::Left)
                                .fill_style(muted)
                                .fill_text_max_width(key.as_str(), x, y, px(w - right - x - 10.))
                                .text_align(CanvasTextAlign::Right)
                                .fill_style(fg)
                                .fill_text_max_width(value.as_str(), w, y, px(right));
                            y += 18.;
                        }
                        p
                    })
                    .w(px(w))
                    .h(px(rows as f32 * 18.))
                    .into_element()
                };
                tooltip_card(&theme, card_body)
            }));

        if retained.takes_presses() {
            let press_plot = retained.clone();
            root = root.on_mouse_up(move |e: &MouseEvent| {
                if let Some(hit) = press_plot.hit_test(e.position) {
                    press_plot.emit_press(hit.cell, hit.mark_index, hit.row_index);
                }
            });
        }
        let hit_plot = retained.clone();
        root = root
            .focusable(true)
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .on_mouse_move(move |e: &MouseEvent| {
                if e.pressed_button.is_some() {
                    return;
                }
                let next = hit_plot.hit_test(e.position);
                let was_active = hover_active.get_untracked();
                match next {
                    Some(hit) => {
                        last_cursor.set(e.position);
                        let (tx, ty) = place_tooltip(
                            e.position,
                            layout_size.get_untracked(),
                            tip_size.get_untracked(),
                        );
                        tip_x.set(tx);
                        tip_y.set(ty);
                        let changed = last_hit
                            .get_untracked()
                            .is_none_or(|prev| prev.flat_index != hit.flat_index);
                        if changed {
                            last_hit.set(Some(hit));
                        }
                        if !was_active {
                            hover_active.set(true);
                            if reduce_motion() {
                                hover_fade.set(1.0);
                            } else {
                                drop(
                                    hover_fade
                                        .timing_with(1.0, Timing::new(100.0, Easing::EaseOut)),
                                );
                            }
                        }
                    }
                    None if was_active => {
                        hover_active.set(false);
                        if reduce_motion() {
                            hover_fade.set(0.0);
                        } else {
                            drop(hover_fade.timing_with(0.0, Timing::new(140.0, Easing::EaseOut)));
                        }
                    }
                    None => {}
                }
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                if hover_active.get_untracked() {
                    hover_active.set(false);
                    if reduce_motion() {
                        hover_fade.set(0.0);
                    } else {
                        drop(hover_fade.timing_with(0.0, Timing::new(140.0, Easing::EaseOut)));
                    }
                }
            })
            .child(overlay_canvas)
            .child(tooltip_layer);
    }

    root.into_element()
}

impl IntoElement for Plot {
    fn into_element(self) -> AnyElement {
        build_plot_element(self.retained())
    }
}
