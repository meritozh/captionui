//! Static command audit. Curves and clips use conservative bounding boxes;
//! text uses its anchor. This does not attempt rasterization or occlusion.
use crate::{PlotTheme, paint::PlotCanvas};
use nsh_core::Color;
use nsh_core::canvas::{CanvasOp as Op, Num, Paint, PathOp};
use nsh_core::prelude::{Points, Size};

#[derive(Default, Debug)]
#[doc(hidden)]
pub struct MarkAudit {
    pub kind: &'static str,
    pub cell: usize,
    pub index: usize,
    pub rows: usize,
    pub populated: bool,
    pub hover: bool,
    pub furniture: bool,
    pub visible_paints: usize,
    pub in_canvas_paints: usize,
    pub contrasting_paints: usize,
    pub background_paints: usize,
    pub white_paints: usize,
    pub outlined_text: usize,
    pub max_y: Option<f64>,
    pub nonfinite: usize,
    pub images: Vec<String>,
    pub first_origin: Option<(f32, f32)>,
    pub first_text: Option<(f32, f32)>,
    pub(crate) label: std::ops::Range<usize>,
    pub(crate) start: usize,
    pub(crate) end: usize,
}

// Painter exposes its drawing only by value. Round-trip it only during audits.
pub(crate) fn position(canvas: &mut PlotCanvas) -> usize {
    let mut len = 0;
    canvas.record(|p| {
        let drawing = p.finish();
        len = drawing.ops.len();
        drawing.into()
    });
    len
}

type Matrix = [f32; 6];
fn mul([a, b, c, d, e, f]: Matrix, [g, h, i, j, k, l]: Matrix) -> Matrix {
    [
        a * g + c * h,
        b * g + d * h,
        a * i + c * j,
        b * i + d * j,
        a * k + c * l + e,
        b * k + d * l + f,
    ]
}

#[derive(Clone, Copy)]
struct Rect(f32, f32, f32, f32);
impl Rect {
    const EMPTY: Self = Self(f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    fn intersect(self, r: Self) -> Self {
        Self(
            self.0.max(r.0),
            self.1.max(r.1),
            self.2.min(r.2),
            self.3.min(r.3),
        )
    }
    fn area(self) -> bool {
        self.0 < self.2 && self.1 < self.3
    }
    fn add(&mut self, [a, b, c, d, e, f]: Matrix, x: f32, y: f32, bad: &mut usize) {
        let (x, y) = (a * x + c * y + e, b * x + d * y + f);
        if !x.is_finite() || !y.is_finite() {
            *bad += 1;
            return;
        }
        self.0 = self.0.min(x);
        self.1 = self.1.min(y);
        self.2 = self.2.max(x);
        self.3 = self.3.max(y);
    }
    fn rect(&mut self, m: Matrix, [x, y, w, h]: [f32; 4], bad: &mut usize) {
        for u in [x, x + w] {
            for v in [y, y + h] {
                self.add(m, u, v, bad)
            }
        }
    }
    fn path(&mut self, m: Matrix, p: &PathOp, bad: &mut usize) {
        let mut n = |v| number(v, bad);
        match *p {
            PathOp::MoveTo(x, y) | PathOp::LineTo(x, y) => self.add(m, n(x), n(y), bad),
            PathOp::CubicTo(a) => {
                let pts = a.map(n);
                for xy in pts.as_chunks::<2>().0 {
                    self.add(m, xy[0], xy[1], bad)
                }
            }
            PathOp::QuadTo(a) => {
                let [x, y, u, v] = a.map(n);
                self.add(m, x, y, bad);
                self.add(m, u, v, bad)
            }
            PathOp::ArcTo(a) => {
                let [x, y, u, v, _] = a.map(n);
                self.add(m, x, y, bad);
                self.add(m, u, v, bad)
            }
            PathOp::Rect(r) => self.rect(m, r.map(n), bad),
            PathOp::RoundRect(r, radii) => {
                let _ = radii.map(&mut n);
                self.rect(m, r.map(n), bad)
            }
            PathOp::Arc {
                x,
                y,
                radius,
                start,
                end,
                ..
            } => {
                let [x, y, r, s, t] = [x, y, radius, start, end].map(n);
                if r > 0. && s != t {
                    self.rect(m, [x - r, y - r, 2. * r, 2. * r], bad)
                }
            }
            PathOp::Ellipse {
                geometry,
                start,
                end,
                ..
            } => {
                let [x, y, u, v, angle] = geometry.map(&mut n);
                let [s, t] = [start, end].map(n);
                if u > 0. && v > 0. && s != t {
                    let (sn, cs) = angle.sin_cos();
                    let (w, h) = ((u * cs).hypot(v * sn), (u * sn).hypot(v * cs));
                    self.rect(m, [x - w, y - h, 2. * w, 2. * h], bad)
                }
            }
            PathOp::Close => {}
        }
    }
}

fn number(n: Num, bad: &mut usize) -> f32 {
    if let Num::Const(v) = n
        && v.is_finite()
    {
        return v;
    }
    *bad += 1;
    0.
}

#[derive(Clone)]
struct State {
    m: Matrix,
    clip: Rect,
    alpha: f32,
    width: f32,
    fill: Paint,
    stroke: Paint,
}

pub(crate) fn replay(
    ops: &[Op],
    size: Size<Points>,
    theme: &PlotTheme,
    records: &mut Vec<MarkAudit>,
) {
    let bg = Color::from(theme.background).0 >> 8;
    let mut state = State {
        m: [1., 0., 0., 1., 0., 0.],
        clip: Rect(0., 0., size.width.0, size.height.0),
        alpha: 1.,
        width: 1.,
        fill: Paint::Color(Color(255)),
        stroke: Paint::Color(Color(255)),
    };
    let mut stack = Vec::new();
    let mut path = Rect::EMPTY;
    let mut chrome = MarkAudit {
        kind: "automatic axes and decorations",
        ..Default::default()
    };
    for i in 1..records.len() {
        records[i - 1].end = records[i].start
    }
    // Explicit axis labels paint after the ticks, in the final axes layer.
    let mut spans = Vec::new();
    for (index, mark) in records.iter().enumerate() {
        for range in [mark.start..mark.end, mark.label.clone()] {
            if !range.is_empty() {
                spans.push((range, index));
            }
        }
    }
    spans.sort_unstable_by_key(|(range, _)| range.start);
    let mut spans = spans.into_iter().peekable();
    for (i, op) in ops.iter().enumerate() {
        while spans.peek().is_some_and(|(range, _)| range.end <= i) {
            spans.next();
        }
        let out = match spans.peek() {
            Some((range, index)) if range.contains(&i) => &mut records[*index],
            _ => &mut chrome,
        };
        let bad = &mut out.nonfinite;
        let mut n = |v| number(v, bad);
        let m = state.m;
        let mut bounds = Rect::EMPTY;
        let stroke = matches!(
            op,
            Op::Stroke(..) | Op::StrokeRect(..) | Op::StrokeText { .. }
        );
        let text = matches!(op, Op::FillText { .. } | Op::StrokeText { .. });
        match op {
            Op::Save => stack.push(state.clone()),
            Op::Restore => state = stack.pop().expect("unbalanced canvas restore"),
            Op::Translate(x, y) => state.m = mul(m, [1., 0., 0., 1., n(*x), n(*y)]),
            Op::Scale(x, y) => state.m = mul(m, [n(*x), 0., 0., n(*y), 0., 0.]),
            Op::Rotate(a) => {
                let (s, c) = n(*a).sin_cos();
                state.m = mul(m, [c, s, -s, c, 0., 0.])
            }
            Op::Transform(a) => state.m = mul(m, a.map(n)),
            Op::SetTransform(a) => state.m = a.map(n),
            Op::FillStyle(p) | Op::StrokeStyle(p) => {
                if let Paint::Gradient(g) = p {
                    use nsh_core::canvas::GradientShape::*;
                    let coords = match g.shape {
                        Linear { start, end } => [start.x.0, start.y.0, end.x.0, end.y.0, 0., 0.],
                        Radial {
                            start,
                            end,
                            start_radius,
                            end_radius,
                        } => [
                            start.x.0,
                            start.y.0,
                            end.x.0,
                            end.y.0,
                            start_radius.0,
                            end_radius.0,
                        ],
                        Conic {
                            center,
                            start_angle,
                        } => [center.x.0, center.y.0, start_angle.0, 0., 0., 0.],
                    };
                    *bad += coords.iter().filter(|v| !v.is_finite()).count();
                }
                if matches!(op, Op::FillStyle(_)) {
                    state.fill = p.clone()
                } else {
                    state.stroke = p.clone()
                }
            }
            Op::LineWidth(w) => state.width = n(*w),
            Op::GlobalAlpha(a) => state.alpha = n(*a),
            Op::BeginPath => path = Rect::EMPTY,
            Op::Path(p) => path.path(m, p, bad),
            Op::Fill(p, _) | Op::Stroke(p) | Op::Clip(p, _) => {
                if let Some(p) = p {
                    for part in p.iter() {
                        bounds.path(m, part, bad)
                    }
                } else {
                    bounds = path
                }
                if matches!(op, Op::Clip(..)) {
                    state.clip = state.clip.intersect(bounds);
                    continue;
                }
            }
            Op::FillRect(r) | Op::StrokeRect(r) | Op::ClearRect(r) => {
                bounds.rect(m, r.map(n), bad);
                if matches!(op, Op::ClearRect(_)) {
                    continue;
                }
            }
            Op::FillText { text, x, y, .. } | Op::StrokeText { text, x, y, .. } => {
                bounds.add(m, n(*x), n(*y), bad);
                if text.trim().is_empty() {
                    continue;
                }
            }
            Op::DrawImage {
                image,
                source,
                dest,
            } => {
                if let Some(r) = source {
                    let _ = [r.origin.x.0, r.origin.y.0, r.size.width.0, r.size.height.0]
                        .map(|v| n(Num::Const(v)));
                }
                out.images.push(image.uri.to_string());
                bounds.rect(m, dest.map(n), bad)
            }
            _ => continue,
        }
        if bounds.0 > bounds.2 || state.alpha <= 0. || m[0] * m[3] == m[1] * m[2] {
            continue;
        }
        let origin = (bounds.0, bounds.1);
        if stroke {
            if state.width <= 0. || (!text && bounds.0 == bounds.2 && bounds.1 == bounds.3) {
                continue;
            }
            let x = state.width * m[0].hypot(m[2]) / 2.;
            let y = state.width * m[1].hypot(m[3]) / 2.;
            bounds = Rect(bounds.0 - x, bounds.1 - y, bounds.2 + x, bounds.3 + y);
        }
        if !text && !bounds.area() {
            continue;
        }
        let mut visible = false;
        let mut contrast = false;
        let mut white = false;
        let mut color = |c: Color| {
            if c.0 & 255 != 0 {
                visible = true;
                white |= c.0 >> 8 == 0xffffff;
                contrast |= c.0 >> 8 != bg
            }
        };
        if matches!(op, Op::DrawImage { .. }) {
            visible = true;
            contrast = true
        } else {
            match if stroke { &state.stroke } else { &state.fill } {
                Paint::Color(c) => color(*c),
                Paint::Gradient(g) => {
                    for (_, c) in &g.stops {
                        color(*c)
                    }
                }
                Paint::Slot(_) => out.nonfinite += 1,
            }
        }
        if visible {
            out.visible_paints += 1;
            out.first_origin.get_or_insert(origin);
            if text {
                out.first_text.get_or_insert(origin);
            }
            let b = state.clip.intersect(bounds);
            if state.clip.area() && (b.area() || (text && b.0 <= b.2 && b.1 <= b.3)) {
                out.in_canvas_paints += 1;
                out.white_paints += usize::from(white);
                out.background_paints += usize::from(!contrast);
                out.outlined_text += usize::from(text && stroke);
                out.contrasting_paints += usize::from(contrast);
            }
        }
    }
    if chrome.nonfinite > 0 || !chrome.images.is_empty() {
        records.push(chrome)
    }
}

#[test]
fn replay_keeps_state_across_spans_and_rejects_invisible_ink() {
    use Num::Const as N;
    use nsh_core::prelude::px;
    let rect = [N(0.), N(0.), N(5.), N(5.)];
    let theme = PlotTheme::default();
    let ops = [
        Op::BeginPath,
        Op::Path(PathOp::Rect(rect)),
        Op::Clip(None, Default::default()),
        Op::Save,
        Op::Translate(N(10.), N(0.)),
        Op::FillRect(rect),
        Op::Restore,
        Op::FillStyle(Paint::Color(Color::from(theme.background))),
        Op::FillRect(rect),
        Op::FillStyle(Paint::Color(Color(0))),
        Op::FillRect(rect),
        Op::LineWidth(N(0.)),
        Op::StrokeRect(rect),
        Op::GlobalAlpha(N(0.)),
        Op::FillRect(rect),
        Op::Path(PathOp::MoveTo(N(f32::NAN), N(2.))),
    ];
    let mut marks = vec![
        MarkAudit {
            start: 5,
            ..Default::default()
        },
        MarkAudit {
            start: 6,
            end: ops.len(),
            ..Default::default()
        },
    ];
    replay(&ops, Size::new(px(20.), px(20.)), &theme, &mut marks);
    assert_eq!((marks[0].visible_paints, marks[0].in_canvas_paints), (1, 0));
    assert_eq!((marks[1].visible_paints, marks[1].in_canvas_paints), (1, 1));
    assert_eq!(marks[1].contrasting_paints, 0);
    assert_eq!(marks[1].nonfinite, 1);
}
