//! Painting helpers: the shapes marks draw, and the text they label with.
//!
//! Every mark reduces to a handful of native Canvas 2D primitives — a filled
//! path, a stroked path, a dashed line, a rectangle, a circle, a text label,
//! or an image — recorded into a [`PlotCanvas`] wrapping NSH's [`Painter`].
//! The platform replays the recorded [`Drawing`] natively (Core Graphics on
//! macOS/iOS, Direct2D on Windows, Cairo on Linux, Android Canvas, Web Canvas)
//! at screen resolution.

use nsh_core::canvas::{CanvasTextAlign, CanvasTextBaseline, Drawing, FillRule, LineCap, LineJoin};
use nsh_core::prelude::{
    Bounds, FontWeight, Hsla, Painter, Point, Points, SharedString, Size, point, px,
    radians, size,
};

/// Horizontal text alignment for plot labels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// Pixel unit alias kept for convenience across plotting internals.
pub type Pixels = Points;

/// Convenience accessor matching GPUI's `Pixels::as_f32`.
pub trait PixelsExt {
    fn as_f32(self) -> f32;
}

impl PixelsExt for Points {
    #[inline]
    fn as_f32(self) -> f32 {
        self.0
    }
}

/// A font specification for canvas text measurement and drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct FontSpec {
    pub family: SharedString,
    pub weight: FontWeight,
    pub italic: bool,
    pub variant: Option<SharedString>,
}

impl Default for FontSpec {
    fn default() -> Self {
        Self {
            family: SharedString::default(),
            weight: FontWeight::NORMAL,
            italic: false,
            variant: None,
        }
    }
}

impl FontSpec {
    pub fn new(family: impl Into<SharedString>) -> Self {
        Self {
            family: family.into(),
            weight: FontWeight::NORMAL,
            italic: false,
            variant: None,
        }
    }

    /// Format as a CSS `font` shorthand understood by NSH's `CanvasFont::parse`.
    pub fn to_css(&self, font_size: f32) -> String {
        let style = if self.italic { "italic " } else { "" };
        let weight = self.weight.0;
        let family = self.family.as_ref().trim();
        if family.is_empty() || family.starts_with('.') {
            format!("{style}{weight} {font_size:.2}px sans-serif")
        } else {
            let clean = family.replace(['"', '\''], "");
            format!("{style}{weight} {font_size:.2}px \"{clean}\", sans-serif")
        }
    }
}

/// Mutable Canvas 2D recorder backing every mark painter in `nsh-plot`.
pub struct PlotCanvas {
    painter: Painter,
    scale_factor: f32,
}

impl Default for PlotCanvas {
    fn default() -> Self {
        Self::new(1.0)
    }
}

impl PlotCanvas {
    pub fn new(scale_factor: f32) -> Self {
        Self {
            painter: Painter::new(),
            scale_factor: scale_factor.max(1.0),
        }
    }

    pub fn from_painter(painter: Painter, scale_factor: f32) -> Self {
        Self {
            painter,
            scale_factor: scale_factor.max(1.0),
        }
    }

    pub fn scale_factor(&self) -> f32 {
        self.scale_factor
    }

    pub fn finish(self) -> Drawing {
        self.painter.finish()
    }

    pub fn into_painter(self) -> Painter {
        self.painter
    }

    #[inline]
    pub fn record(&mut self, f: impl FnOnce(Painter) -> Painter) {
        let p = std::mem::take(&mut self.painter);
        self.painter = f(p);
    }

    /// Clip subsequent drawing calls inside `f` to `bounds`.
    pub fn with_clip_rect<R>(&mut self, bounds: Bounds<Points>, f: impl FnOnce(&mut Self) -> R) -> R {
        self.record(|p| p.save().begin_path().rect(bounds).clip());
        let out = f(self);
        self.record(|p| p.restore());
        out
    }

    /// Run `f` under a native Canvas 2D `globalCompositeOperation` (CSS `mix-blend-mode`).
    pub fn with_composite<R>(
        &mut self,
        mode: Option<crate::mark::BlendMode>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let Some(mode) = mode else {
            return f(self);
        };
        self.record(|p| p.save().composite(mode.to_composite()));
        let out = f(self);
        self.record(|p| p.restore());
        out
    }

    /// Paint a circle natively via Canvas `arc`.
    pub fn paint_circle(
        &mut self,
        center: Point<Points>,
        radius: f32,
        fill: Hsla,
        stroke: Hsla,
        stroke_width: f32,
    ) {
        if !(radius > 0.0 && center.x.0.is_finite() && center.y.0.is_finite()) {
            return;
        }
        let has_fill = fill.a > 0.0;
        let has_stroke = stroke.a > 0.0 && stroke_width > 0.0;
        if !has_fill && !has_stroke {
            return;
        }
        self.record(|mut p| {
            p = p.begin_path().arc(
                center.x,
                center.y,
                px(radius),
                radians(0.0),
                radians(std::f32::consts::TAU),
            );
            if has_fill {
                p = p.fill_color(fill).fill();
            }
            if has_stroke {
                p = p
                    .stroke_color(stroke)
                    .line_width(px(stroke_width))
                    .stroke();
            }
            p
        });
    }

    /// Draw an image URI into `image_bounds`, clipped to `clip_bounds` (and
    /// optionally to a rounded corner radius for circular avatars / dots).
    pub fn draw_image(
        &mut self,
        uri: &str,
        clip_bounds: Bounds<Points>,
        image_bounds: Bounds<Points>,
        corner_radius: Option<f32>,
    ) {
        self.record(|mut p| {
            p = p.save().begin_path();
            if let Some(r) = corner_radius.filter(|r| *r > 0.0) {
                p = p.round_rect(clip_bounds, px(r));
            } else {
                p = p.rect(clip_bounds);
            }
            p.clip().draw_image(uri, image_bounds).restore()
        });
    }
}

/// One path segment in a [`PlotPath`].
#[derive(Clone, Copy, Debug)]
pub enum PathSeg {
    MoveTo(Point<Points>),
    LineTo(Point<Points>),
    QuadTo {
        control: Point<Points>,
        to: Point<Points>,
    },
    CubicTo {
        c1: Point<Points>,
        c2: Point<Points>,
        to: Point<Points>,
    },
    Close,
}

/// A lightweight vector path builder matching GPUI's `PathBuilder` ergonomics
/// and replaying directly onto NSH's native Canvas `Painter`.
#[derive(Clone, Debug)]
pub struct PlotPath {
    pub segments: Vec<PathSeg>,
    pub stroke_width: Option<f32>,
    pub fill_rule: FillRule,
}

impl PlotPath {
    pub fn fill() -> Self {
        Self {
            segments: Vec::new(),
            stroke_width: None,
            fill_rule: FillRule::NonZero,
        }
    }

    pub fn fill_evenodd() -> Self {
        Self {
            segments: Vec::new(),
            stroke_width: None,
            fill_rule: FillRule::EvenOdd,
        }
    }

    pub fn stroke(width: Points) -> Self {
        Self {
            segments: Vec::new(),
            stroke_width: Some(width.0.max(0.1)),
            fill_rule: FillRule::NonZero,
        }
    }

    pub fn move_to(&mut self, p: Point<Points>) {
        self.segments.push(PathSeg::MoveTo(p));
    }

    pub fn line_to(&mut self, p: Point<Points>) {
        self.segments.push(PathSeg::LineTo(p));
    }

    /// Quadratic Bézier curve to `to` with control point `control` (GPUI order).
    pub fn curve_to(&mut self, to: Point<Points>, control: Point<Points>) {
        self.segments.push(PathSeg::QuadTo { control, to });
    }

    /// Cubic Bézier curve to `to` with control points `c1`, `c2` (GPUI order).
    pub fn cubic_bezier_to(
        &mut self,
        to: Point<Points>,
        c1: Point<Points>,
        c2: Point<Points>,
    ) {
        self.segments.push(PathSeg::CubicTo { c1, c2, to });
    }

    pub fn add_polygon(&mut self, points: &[Point<Points>], closed: bool) {
        if let Some((&first, rest)) = points.split_first() {
            self.move_to(first);
            for &p in rest {
                self.line_to(p);
            }
            if closed {
                self.close();
            }
        }
    }

    pub fn close(&mut self) {
        self.segments.push(PathSeg::Close);
    }

    pub fn build(self) -> Result<Self, ()> {
        if self.segments.is_empty() {
            Err(())
        } else {
            Ok(self)
        }
    }
}

thread_local! {
    /// The convex polygon the current mark is clipped to (Plot's
    /// `clip: "sphere"`), counter-clockwise in plot pixels.
    static CLIP: std::cell::RefCell<Option<Vec<Point<Points>>>> =
        const { std::cell::RefCell::new(None) };
}

/// Run `f` with fills and strokes clipped to `ring`, when it is a convex
/// polygon; a concave outline (a conic's sphere) leaves the mark unclipped.
pub fn with_clip_polygon<R>(ring: Option<Vec<Point<Points>>>, f: impl FnOnce() -> R) -> R {
    let ring = ring.and_then(convex_ccw);
    let previous = CLIP.with_borrow_mut(|clip| std::mem::replace(clip, ring));
    let result = f();
    CLIP.with_borrow_mut(|clip| *clip = previous);
    result
}

/// `ring` as a counter-clockwise convex polygon, or `None` when it is not
/// convex.
fn convex_ccw(mut ring: Vec<Point<Points>>) -> Option<Vec<Point<Points>>> {
    if ring.len() > 1 && ring.first() == ring.last() {
        ring.pop();
    }
    if ring.len() < 3 || !finite(&ring) {
        return None;
    }
    let n = ring.len();
    let cross = |i: usize| {
        let (a, b, c) = (ring[i], ring[(i + 1) % n], ring[(i + 2) % n]);
        (b.x - a.x).0 * (c.y - b.y).0 - (b.y - a.y).0 * (c.x - b.x).0
    };
    let turns: Vec<f32> = (0..n).map(cross).filter(|c| c.abs() > 1e-3).collect();
    let positive = turns.iter().filter(|c| **c > 0.).count();
    if positive != 0 && positive != turns.len() {
        return None;
    }
    // In y-down pixels a positive cross product turns clockwise on screen;
    // the half-plane test below wants the interior on the left.
    if positive == 0 {
        ring.reverse();
    }
    Some(ring)
}

/// Which side of edge `a → b` the point is on: positive inside.
fn side(a: Point<Points>, b: Point<Points>, p: Point<Points>) -> f32 {
    (b.x - a.x).0 * (p.y - a.y).0 - (b.y - a.y).0 * (p.x - a.x).0
}

fn lerp(a: Point<Points>, b: Point<Points>, t: f32) -> Point<Points> {
    point(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
}

/// A polygon cut to the clip polygon (Sutherland–Hodgman), or as it is
/// when nothing clips.
fn clip_polygon(points: &[Point<Points>]) -> std::borrow::Cow<'_, [Point<Points>]> {
    CLIP.with_borrow(|clip| {
        let Some(clip) = clip else {
            return std::borrow::Cow::Borrowed(points);
        };
        let mut out = points.to_vec();
        for (i, &a) in clip.iter().enumerate() {
            let b = clip[(i + 1) % clip.len()];
            let input = std::mem::take(&mut out);
            for (j, &p) in input.iter().enumerate() {
                let q = input[(j + 1) % input.len()];
                let (sp, sq) = (side(a, b, p), side(a, b, q));
                if sp >= 0. {
                    out.push(p);
                }
                if (sp >= 0.) != (sq >= 0.) {
                    out.push(lerp(p, q, sp / (sp - sq)));
                }
            }
            if out.is_empty() {
                break;
            }
        }
        std::borrow::Cow::Owned(out)
    })
}

/// A polyline cut to the clip polygon (Cyrus–Beck per segment), as the
/// runs that stay inside; the whole line when nothing clips.
fn clip_polyline(points: &[Point<Points>]) -> Vec<Vec<Point<Points>>> {
    CLIP.with_borrow(|clip| {
        let Some(clip) = clip else {
            return vec![points.to_vec()];
        };
        let mut runs: Vec<Vec<Point<Points>>> = Vec::new();
        let mut current: Vec<Point<Points>> = Vec::new();
        for pair in points.windows(2) {
            let (p, q) = (pair[0], pair[1]);
            let (mut t0, mut t1) = (0f32, 1f32);
            for (i, &a) in clip.iter().enumerate() {
                let b = clip[(i + 1) % clip.len()];
                let (sp, sq) = (side(a, b, p), side(a, b, q));
                if sp < 0. && sq < 0. {
                    t0 = 1.;
                    t1 = 0.;
                    break;
                }
                let t = sp / (sp - sq);
                if sp < 0. {
                    t0 = t0.max(t);
                } else if sq < 0. {
                    t1 = t1.min(t);
                }
            }
            if t0 > t1 {
                if current.len() > 1 {
                    runs.push(std::mem::take(&mut current));
                }
                current.clear();
                continue;
            }
            let (from, to) = (lerp(p, q, t0), lerp(p, q, t1));
            if current.last() != Some(&from) {
                if current.len() > 1 {
                    runs.push(std::mem::take(&mut current));
                }
                current = vec![from];
            }
            current.push(to);
            if t1 < 1. {
                runs.push(std::mem::take(&mut current));
            }
        }
        if current.len() > 1 {
            runs.push(current);
        }
        runs
    })
}

/// Whether every point is finite.
pub fn finite(points: &[Point<Points>]) -> bool {
    points
        .iter()
        .all(|p| p.x.0.is_finite() && p.y.0.is_finite())
}

/// A path built from points, filled.
pub fn fill_path(points: &[Point<Points>], _color: Hsla) -> Option<PlotPath> {
    let points = clip_polygon(points);
    let points = points.as_ref();
    if points.len() < 3 || !finite(points) {
        return None;
    }
    let mut builder = PlotPath::fill();
    builder.add_polygon(points, true);
    builder.build().ok()
}

/// A path built from points, stroked.
pub fn stroke_path(points: &[Point<Points>], width: f32, _color: Hsla) -> Option<PlotPath> {
    if points.is_empty() || !finite(points) {
        return None;
    }
    let width = width.max(0.1);
    let clipped = CLIP.with_borrow(Option::is_some);
    let runs = if clipped {
        let runs = clip_polyline(points);
        if runs.is_empty() {
            return None;
        }
        Some(runs)
    } else {
        None
    };
    let mut builder = PlotPath::stroke(px(width));
    match &runs {
        Some(runs) => {
            for run in runs {
                if let Some((&first, rest)) = run.split_first() {
                    builder.move_to(first);
                    for &p in rest {
                        builder.line_to(p);
                    }
                }
            }
        }
        None => {
            builder.move_to(points[0]);
            for &p in &points[1..] {
                builder.line_to(p);
            }
        }
    }
    builder.build().ok()
}

/// Paint a filled path.
pub fn paint_fill(points: &[Point<Points>], color: Hsla, canvas: &mut PlotCanvas) {
    if color.a <= 0.0 {
        return;
    }
    let points = clip_polygon(points);
    let points = points.as_ref();
    if points.len() < 3 || !finite(points) {
        return;
    }
    canvas.record(|mut p| {
        p = p.begin_path().move_to(points[0].x, points[0].y);
        for pt in &points[1..] {
            p = p.line_to(pt.x, pt.y);
        }
        p.close_path().fill_color(color).fill_with(FillRule::NonZero)
    });
}

/// Fill a polygon by SVG's `nonzero` rule natively via Canvas 2D.
pub fn paint_fill_nonzero(points: &[Point<Points>], color: Hsla, canvas: &mut PlotCanvas) {
    paint_fill(points, color, canvas);
}

/// Paint a stroked path.
pub fn paint_stroke(points: &[Point<Points>], width: f32, color: Hsla, canvas: &mut PlotCanvas) {
    if color.a <= 0.0 || points.len() < 2 || !finite(points) {
        return;
    }
    let width = width.max(0.1);
    let clipped = CLIP.with_borrow(Option::is_some);
    if clipped {
        let runs = clip_polyline(points);
        if runs.is_empty() {
            return;
        }
        canvas.record(|mut p| {
            p = p.begin_path();
            for run in &runs {
                if let Some((&first, rest)) = run.split_first() {
                    p = p.move_to(first.x, first.y);
                    for &pt in rest {
                        p = p.line_to(pt.x, pt.y);
                    }
                }
            }
            p.stroke_color(color)
                .line_width(px(width))
                .line_cap(LineCap::Butt)
                .line_join(LineJoin::Miter)
                .stroke()
        });
    } else {
        canvas.record(|mut p| {
            p = p.begin_path().move_to(points[0].x, points[0].y);
            for pt in &points[1..] {
                p = p.line_to(pt.x, pt.y);
            }
            p.stroke_color(color)
                .line_width(px(width))
                .line_cap(LineCap::Butt)
                .line_join(LineJoin::Miter)
                .stroke()
        });
    }
}

/// Paint a recorded [`PlotPath`] onto `canvas`.
pub fn paint_path(path: Option<PlotPath>, color: Hsla, canvas: &mut PlotCanvas) {
    let Some(path) = path else {
        return;
    };
    if color.a <= 0.0 || path.segments.is_empty() {
        return;
    }
    canvas.record(|mut p| {
        p = p.begin_path();
        for seg in &path.segments {
            match *seg {
                PathSeg::MoveTo(pt) => p = p.move_to(pt.x, pt.y),
                PathSeg::LineTo(pt) => p = p.line_to(pt.x, pt.y),
                PathSeg::QuadTo { control, to } => p = p.quadratic_curve_to(control, to),
                PathSeg::CubicTo { c1, c2, to } => p = p.bezier_curve_to(c1, c2, to),
                PathSeg::Close => p = p.close_path(),
            }
        }
        if let Some(width) = path.stroke_width {
            p.stroke_color(color)
                .line_width(px(width))
                .line_join(LineJoin::Round)
                .stroke()
        } else {
            p.fill_color(color).fill_with(path.fill_rule)
        }
    });
}

/// Paint a rectangle with optional rounded corners.
pub fn paint_rect(bounds: Bounds<Points>, radius: f32, color: Hsla, canvas: &mut PlotCanvas) {
    if color.a <= 0.0 || bounds.size.width.0 <= 0.0 || bounds.size.height.0 <= 0.0 {
        return;
    }
    canvas.record(|p| {
        if radius > 0.0 {
            p.begin_path()
                .round_rect(bounds, px(radius))
                .fill_color(color)
                .fill()
        } else {
            p.fill_color(color).fill_rect(
                bounds.origin.x,
                bounds.origin.y,
                bounds.size.width,
                bounds.size.height,
            )
        }
    });
}

/// Paint a stroked rectangle outline.
pub fn paint_rect_outline(
    bounds: Bounds<Points>,
    radius: f32,
    width: f32,
    color: Hsla,
    canvas: &mut PlotCanvas,
) {
    if color.a <= 0.0 || width <= 0.0 {
        return;
    }
    canvas.record(|p| {
        if radius > 0.0 {
            p.begin_path()
                .round_rect(bounds, px(radius))
                .stroke_color(color)
                .line_width(px(width))
                .stroke()
        } else {
            p.stroke_color(color)
                .line_width(px(width))
                .stroke_rect(bounds)
        }
    });
}

/// A rectangle between two corners, normalised so `min` is its origin.
pub fn rect_between(a: Point<Points>, b: Point<Points>) -> Bounds<Points> {
    let min = point(a.x.min(b.x), a.y.min(b.y));
    let max = point(a.x.max(b.x), a.y.max(b.y));
    Bounds::new(min, size(max.x - min.x, max.y - min.y))
}

/// A circle as a polygon.
pub fn circle_points(center: Point<Points>, radius: f32, segments: usize) -> Vec<Point<Points>> {
    (0..segments.max(8))
        .map(|i| {
            let angle = std::f32::consts::TAU * i as f32 / segments.max(8) as f32;
            point(
                px(center.x.0 + radius * angle.cos()),
                px(center.y.0 + radius * angle.sin()),
            )
        })
        .collect()
}

/// An arc's outline: the outer edge from `start` to `end` (radians, clockwise
/// from twelve o'clock), then the inner edge back.
pub fn arc_points(
    center: Point<Points>,
    inner_radius: f32,
    outer_radius: f32,
    start_angle: f32,
    end_angle: f32,
) -> Vec<Point<Points>> {
    let span = (end_angle - start_angle).abs();
    let segments = ((span / (std::f32::consts::TAU)) * 96.).ceil().max(2.) as usize;
    let mut points = Vec::with_capacity(segments * 2 + 2);
    // Angles run clockwise from twelve o'clock: sine and cosine with y negated.
    for i in 0..=segments {
        let angle = start_angle + (end_angle - start_angle) * i as f32 / segments as f32;
        points.push(point(
            px(center.x.0 + outer_radius * angle.sin()),
            px(center.y.0 - outer_radius * angle.cos()),
        ));
    }
    for i in (0..=segments).rev() {
        let angle = start_angle + (end_angle - start_angle) * i as f32 / segments as f32;
        points.push(point(
            px(center.x.0 + inner_radius * angle.sin()),
            px(center.y.0 - inner_radius * angle.cos()),
        ));
    }
    points
}

/// Paint an annular sector (arc/pie slice) with optional rounded corners (`corner_radius`).
#[allow(clippy::too_many_arguments)]
pub fn paint_arc(
    center: Point<Points>,
    inner_radius: f32,
    outer_radius: f32,
    start_angle: f32,
    end_angle: f32,
    corner_radius: f32,
    fill: Hsla,
    stroke: Option<(f32, Hsla)>,
    canvas: &mut PlotCanvas,
) {
    let span = (end_angle - start_angle).abs();
    if span <= 1e-5 || outer_radius <= 0.0 {
        return;
    }
    let thickness = (outer_radius - inner_radius).max(0.0);
    let cr = corner_radius.max(0.0).min(thickness / 2.0);
    if cr <= 0.1 || span >= std::f32::consts::TAU - 1e-4 {
        let pts = arc_points(center, inner_radius, outer_radius, start_angle, end_angle);
        if fill.a > 0.0 {
            paint_fill(&pts, fill, canvas);
        }
        if let Some((w, sc)) = stroke
            && sc.a > 0.0
            && w > 0.0
        {
            paint_stroke(&pts, w, sc, canvas);
        }
        return;
    }
    let a0 = start_angle - std::f32::consts::FRAC_PI_2;
    let a1 = end_angle - std::f32::consts::FRAC_PI_2;
    let dir = if a1 >= a0 { 1.0_f32 } else { -1.0_f32 };
    let r_out = outer_radius;
    let r_in = inner_radius.max(0.0);
    let d_out = (cr / (r_out - cr).max(1.0)).asin().min(span * 0.45);
    let d_in = if r_in > 1.0 {
        (cr / (r_in + cr)).asin().min(span * 0.45)
    } else {
        0.0
    };
    let pt_at = |r: f32, a: f32| point(px(center.x.0 + r * a.cos()), px(center.y.0 + r * a.sin()));
    let p_out_start = pt_at(r_out, a0 + dir * d_out);
    let p_out_corner_end = pt_at(r_out, a1);
    let p_side_end = pt_at((r_out - cr).max(r_in), a1);
    let p_in_corner_end = pt_at(r_in, a1);
    let p_in_end = pt_at(r_in, a1 - dir * d_in);
    let p_in_corner_start = pt_at(r_in, a0);
    let p_side_start = pt_at((r_in + cr).min(r_out), a0);
    let p_out_corner_start = pt_at(r_out, a0);
    canvas.record(|mut p| {
        p = p
            .begin_path()
            .move_to(p_out_start.x, p_out_start.y)
            .arc(
                center.x,
                center.y,
                px(r_out),
                nsh_core::prelude::radians(a0 + dir * d_out),
                nsh_core::prelude::radians(a1 - dir * d_out),
            )
            .arc_to(p_out_corner_end, p_side_end, px(cr));
        if r_in > 1.0 {
            p = p
                .arc_to(p_in_corner_end, p_in_end, px(cr))
                .arc_counterclockwise(
                    center.x,
                    center.y,
                    px(r_in),
                    nsh_core::prelude::radians(a1 - dir * d_in),
                    nsh_core::prelude::radians(a0 + dir * d_in),
                )
                .arc_to(p_in_corner_start, p_side_start, px(cr));
        } else {
            p = p.line_to(center.x, center.y);
        }
        p = p.arc_to(p_out_corner_start, p_out_start, px(cr)).close_path();
        if fill.a > 0.0 {
            p = p.fill_color(fill).fill();
        }
        if let Some((w, sc)) = stroke
            && sc.a > 0.0
            && w > 0.0
        {
            p = p.stroke_color(sc).line_width(px(w)).stroke();
        }
        p
    });
}
/// The point on an arc at `angle` and `radius`, in the same clockwise
/// convention [`arc_points`] uses.
pub fn arc_point(center: Point<Points>, radius: f32, angle: f32) -> Point<Points> {
    point(
        px(center.x.0 + radius * angle.sin()),
        px(center.y.0 - radius * angle.cos()),
    )
}

/// Paint a dashed line from `start` to `end`, Plot's `strokeDasharray`,
/// natively using Canvas 2D `line_dash`.
pub fn paint_dashed(
    start: Point<Points>,
    end: Point<Points>,
    dash: &[f32],
    width: f32,
    color: Hsla,
    canvas: &mut PlotCanvas,
) {
    if color.a <= 0.0 || dash.is_empty() {
        return;
    }
    let segments: Vec<Points> = dash.iter().map(|&d| px(d.max(0.5))).collect();
    canvas.record(|p| {
        p.save()
            .line_dash(&segments)
            .stroke_color(color)
            .line_width(px(width.max(0.1)))
            .begin_path()
            .move_to(start.x, start.y)
            .line_to(end.x, end.y)
            .stroke()
            .restore()
    });
}

/// Paint a dashed polyline natively using Canvas 2D `line_dash`.
pub fn paint_dashed_path(
    points: &[Point<Points>],
    dash: &[f32],
    width: f32,
    color: Hsla,
    canvas: &mut PlotCanvas,
) {
    if color.a <= 0.0 || points.len() < 2 || !finite(points) {
        return;
    }
    if dash.is_empty() {
        paint_stroke(points, width, color, canvas);
        return;
    }
    let segments: Vec<Points> = dash.iter().map(|&d| px(d.max(0.5))).collect();
    canvas.record(|mut p| {
        p = p
            .save()
            .line_dash(&segments)
            .stroke_color(color)
            .line_width(px(width.max(0.1)))
            .begin_path()
            .move_to(points[0].x, points[0].y);
        for pt in &points[1..] {
            p = p.line_to(pt.x, pt.y);
        }
        p.stroke().restore()
    });
}

/// Fill several rings as one shape with the even-odd rule, so a polygon's
/// holes stay open.
pub fn paint_fill_rings(rings: &[Vec<Point<Points>>], color: Hsla, canvas: &mut PlotCanvas) {
    if color.a <= 0.0 {
        return;
    }
    let clipped: Vec<std::borrow::Cow<'_, [Point<Points>]>> = rings
        .iter()
        .filter(|r| r.len() >= 3 && finite(r))
        .map(|ring| clip_polygon(ring))
        .filter(|ring| ring.len() >= 3)
        .collect();
    if clipped.is_empty() {
        return;
    }
    canvas.record(|mut p| {
        p = p.begin_path();
        for ring in &clipped {
            p = p.move_to(ring[0].x, ring[0].y);
            for pt in &ring[1..] {
                p = p.line_to(pt.x, pt.y);
            }
            p = p.close_path();
        }
        p.fill_color(color).fill_with(FillRule::EvenOdd)
    });
}

/// Measure text width/ascent/descent using NSH's platform text engine when
/// entered, or a deterministic metric fallback outside an active engine
/// (unit tests / headless benchmarks).
pub fn measure_text_metrics(text: &str, font_size: f32, font: &FontSpec) -> (f32, f32, f32) {
    if nsh_core::prelude::try_os().is_some() {
        let css = font.to_css(font_size);
        let m = nsh_core::prelude::text_metrics(&css, text);
        let ascent = if m.ascent.0 > 0.0 {
            m.ascent.0
        } else {
            font_size * 0.8
        };
        let descent = if m.descent.0 > 0.0 {
            m.descent.0
        } else {
            font_size * 0.2
        };
        return (m.width.0, ascent, descent);
    }
    // Deterministic fallback for headless/unit-test environments without a
    // running NSH engine.
    let weight_factor = if font.weight.0 >= 600 { 1.04 } else { 1.0 };
    let width: f32 = text
        .chars()
        .map(|ch| {
            if ch.is_ascii_whitespace() {
                0.30
            } else if ch.is_ascii_punctuation() || matches!(ch, 'i' | 'l' | 'I' | '1' | 't' | 'f' | 'j') {
                0.36
            } else if ch.is_ascii_uppercase() || matches!(ch, 'm' | 'w' | 'M' | 'W') {
                0.72
            } else if !ch.is_ascii() {
                0.95
            } else {
                0.56
            }
        })
        .sum::<f32>()
        * font_size
        * weight_factor;
    (width, font_size * 0.8, font_size * 0.2)
}

/// A measured line of text ready to paint onto a [`PlotCanvas`].
pub struct Label {
    text: SharedString,
    font_css: String,
    font_variant: Option<SharedString>,
    color: Hsla,
    pub width: Points,
    pub font_size: Points,
    pub height: Points,
    ascent: Points,
    descent: Points,
}

impl Label {
    /// Measure `text` at `font_size` in `font`, ready to paint in `color`.
    pub fn new(
        text: SharedString,
        font_size: Points,
        color: Hsla,
        weight: FontWeight,
        mut font: FontSpec,
    ) -> Self {
        font.weight = weight;
        let font_css = font.to_css(font_size.0);
        let (width, ascent, descent) = measure_text_metrics(&text, font_size.0, &font);
        Self {
            text,
            font_css,
            font_variant: font.variant,
            color,
            width: px(width),
            font_size,
            height: font_size,
            ascent: px(ascent),
            descent: px(descent),
        }
    }

    /// How far below a label's top [`Label::paint_at`] puts its baseline.
    pub fn baseline(&self) -> Points {
        (self.height + self.ascent - self.descent) / 2.
    }

    /// The top that puts this label's baseline at `baseline`, for placing
    /// text the way SVG does, by its baseline (Plot's `dy: "0.71em"`).
    pub fn top_for_baseline(&self, baseline: Points) -> Points {
        baseline - self.baseline()
    }

    /// Paint the line with its top-left (or aligned anchor) at `origin`.
    pub fn paint_at(
        &self,
        origin: Point<Points>,
        align: TextAlign,
        _align_width: Option<Points>,
        canvas: &mut PlotCanvas,
    ) {
        if self.text.is_empty() || self.color.a <= 0.0 {
            return;
        }
        let canvas_align = match align {
            TextAlign::Center => CanvasTextAlign::Center,
            TextAlign::Right => CanvasTextAlign::Right,
            _ => CanvasTextAlign::Left,
        };
        let baseline_y = origin.y + self.baseline();
        let numeric = self.font_variant.as_deref().and_then(|v| match v.trim() {
            "tabular-nums" => Some(nsh_core::FontVariant(nsh_core::FontVariant::TABULAR_NUMS)),
            "proportional-nums" => Some(nsh_core::FontVariant(nsh_core::FontVariant::PROPORTIONAL_NUMS)),
            "lining-nums" => Some(nsh_core::FontVariant(nsh_core::FontVariant::LINING_NUMS)),
            "oldstyle-nums" => Some(nsh_core::FontVariant(nsh_core::FontVariant::OLDSTYLE_NUMS)),
            _ => None,
        });
        canvas.record(|mut p| {
            p = p.font(&self.font_css);
            if let Some(nv) = numeric {
                p = p.font_variant_numeric(nv);
            }
            p.fill_color(self.color)
                .text_align(canvas_align)
                .text_baseline(CanvasTextBaseline::Alphabetic)
                .fill_text(&self.text, origin.x, baseline_y)
        });
    }
}

/// Measure `text` at `font_size` using the default font.
pub fn measure(text: &SharedString, font_size: Points) -> Label {
    Label::new(
        text.clone(),
        font_size,
        Hsla::black(),
        FontWeight::NORMAL,
        FontSpec::default(),
    )
}

/// Paint `text` rotated by `degrees` clockwise about `anchor`, Plot's
/// `rotate` and `tickRotate`, natively using Canvas 2D transforms.
#[allow(clippy::too_many_arguments)]
pub fn paint_rotated_text(
    text: &str,
    font_size: f32,
    color: Hsla,
    family: &str,
    anchor: Point<Points>,
    degrees: f32,
    align: TextAlign,
    canvas: &mut PlotCanvas,
) {
    if text.is_empty() || color.a <= 0.0 {
        return;
    }
    let font = FontSpec::new(SharedString::from(family.to_string()));
    let font_css = font.to_css(font_size);
    let canvas_align = match align {
        TextAlign::Center => CanvasTextAlign::Center,
        TextAlign::Right => CanvasTextAlign::Right,
        _ => CanvasTextAlign::Left,
    };
    let lines: Vec<&str> = text.split('\n').collect();
    let line_height = font_size * 1.2;
    let first_y = -line_height * (lines.len().saturating_sub(1)) as f32 / 2.0;

    canvas.record(|mut p| {
        p = p
            .save()
            .translate(anchor.x, anchor.y)
            .rotate(radians(degrees.to_radians()))
            .font(&font_css)
            .fill_color(color)
            .text_align(canvas_align)
            .text_baseline(CanvasTextBaseline::Middle);
        for (i, line) in lines.iter().enumerate() {
            if !line.is_empty() {
                p = p.fill_text(line, px(0.0), px(first_y + i as f32 * line_height));
            }
        }
        p.restore()
    });
}

/// Paint `text` with an outline stroke halo underneath (Observable Plot's
/// crosshair axis value labels: 5px background-colored `textStroke` so the
/// hovered value cleanly replaces underlying axis ticks).
#[allow(clippy::too_many_arguments)]
pub fn paint_outlined_text(
    text: &str,
    font_size: f32,
    fill_color: Hsla,
    stroke_color: Hsla,
    stroke_width: f32,
    family: &str,
    origin: Point<Points>,
    align: TextAlign,
    baseline: CanvasTextBaseline,
    canvas: &mut PlotCanvas,
) {
    if text.is_empty() {
        return;
    }
    let font = FontSpec::new(SharedString::from(family.to_string()));
    let font_css = font.to_css(font_size);
    let canvas_align = match align {
        TextAlign::Center => CanvasTextAlign::Center,
        TextAlign::Right => CanvasTextAlign::Right,
        _ => CanvasTextAlign::Left,
    };
    canvas.record(|mut p| {
        p = p
            .save()
            .font(&font_css)
            .text_align(canvas_align)
            .text_baseline(baseline)
            .line_join(LineJoin::Round);
        if stroke_color.a > 0.0 && stroke_width > 0.0 {
            p = p
                .stroke_color(stroke_color)
                .line_width(px(stroke_width))
                .stroke_text(text, origin.x, origin.y);
        }
        if fill_color.a > 0.0 {
            p = p.fill_color(fill_color).fill_text(text, origin.x, origin.y);
        }
        p.restore()
    });
}

/// A translucent version of `color`.
pub fn alpha(color: Hsla, alpha: f32) -> Hsla {
    Hsla {
        a: color.a * alpha.clamp(0., 1.),
        ..color
    }
}

/// A size from a width and height.
pub fn size_f32(width: f32, height: f32) -> Size<Points> {
    size(px(width), px(height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rects_normalize() {
        let rect = rect_between(point(px(10.), px(20.)), point(px(4.), px(6.)));
        assert_eq!(rect.origin, point(px(4.), px(6.)));
        assert_eq!(rect.size, size(px(6.), px(14.)));
    }

    #[test]
    fn arcs_trace_out_and_back() {
        let points = arc_points(point(px(0.), px(0.)), 4., 8., 0., std::f32::consts::PI);
        assert!(points.len() > 20);
        // Twelve o'clock sits above the center.
        assert_eq!(points[0], point(px(0.), px(-8.)));
    }

    #[test]
    fn paths_need_enough_points() {
        assert!(fill_path(&[], Hsla::default()).is_none());
        assert!(fill_path(&[point(px(0.), px(0.)); 2], Hsla::default()).is_none());
        assert!(stroke_path(&[point(px(0.), px(0.))], 1., Hsla::default()).is_some());
    }

    fn square() -> Vec<Point<Points>> {
        [(0., 0.), (10., 0.), (10., 10.), (0., 10.)]
            .map(|(x, y)| point(px(x), px(y)))
            .to_vec()
    }

    #[test]
    fn a_fill_is_cut_to_a_convex_clip() {
        let big: Vec<_> = [(-5., -5.), (5., -5.), (5., 5.), (-5., 5.)]
            .map(|(x, y)| point(px(x), px(y)))
            .to_vec();
        let cut = with_clip_polygon(Some(square()), || clip_polygon(&big).into_owned());
        for p in &cut {
            assert!((0. ..=5.).contains(&p.x.0) && (0. ..=5.).contains(&p.y.0));
        }
        assert_eq!(cut.len(), 4);
        assert_eq!(clip_polygon(&big).len(), 4);
    }

    #[test]
    fn a_polyline_keeps_only_its_inside_runs() {
        let line: Vec<_> = [(-5., 5.), (5., 5.), (15., 5.), (15., 8.), (5., 8.)]
            .map(|(x, y)| point(px(x), px(y)))
            .to_vec();
        let runs = with_clip_polygon(Some(square()), || clip_polyline(&line));
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].first().map(|p| p.x.0), Some(0.));
        assert_eq!(runs[0].last().map(|p| p.x.0), Some(10.));
        assert_eq!(runs[1].first().map(|p| p.x.0), Some(10.));
        assert_eq!(runs[1].last().map(|p| p.x.0), Some(5.));
    }

    #[test]
    fn a_concave_clip_is_ignored() {
        let notch: Vec<_> = [(0., 0.), (10., 0.), (5., 5.), (10., 10.), (0., 10.)]
            .map(|(x, y)| point(px(x), px(y)))
            .to_vec();
        assert!(convex_ccw(notch).is_none());
    }
}