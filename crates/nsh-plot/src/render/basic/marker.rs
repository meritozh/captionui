//! Plot's markers: the dots, arrows and ticks at a path's vertices.

use nsh_core::prelude::{Hsla, Points as Pixels, Point, point, px};

use crate::paint::{self, PlotCanvas};

/// Paint Plot's markers at a path's vertices: `markerStart` at the first,
/// `markerMid` between, `markerEnd` at the last. A marker scales with the
/// stroke width, as SVG's `markerUnits="strokeWidth"` does.
pub fn paint_markers(
    points: &[Point<Pixels>],
    markers: &[Option<crate::mark::Marker>; 3],
    color: Hsla,
    stroke_width: f32,
    background: Hsla,
    canvas: &mut PlotCanvas,
) {
    paint_markers_along(
        points,
        crate::mark::Curve::Linear,
        markers,
        color,
        stroke_width,
        background,
        canvas,
    );
}

/// [`paint_markers`] on a path that `curve` draws through `points`: an arrow
/// or a tick turns with the path where it leaves or meets the vertex, as
/// SVG's `orient="auto"` does, so a `bump-x` link's arrow lies along the x
/// axis rather than along the chord between its ends.
pub fn paint_markers_along(
    points: &[Point<Pixels>],
    curve: crate::mark::Curve,
    markers: &[Option<crate::mark::Marker>; 3],
    color: Hsla,
    stroke_width: f32,
    background: Hsla,
    canvas: &mut PlotCanvas,
) {
    use crate::mark::Marker;
    if points.is_empty() || markers.iter().all(Option::is_none) {
        return;
    }
    let k = 0.667 * stroke_width;
    let direction = |i: usize| -> f32 {
        let (a, b) = if i + 1 < points.len() {
            (points[i], points[i + 1])
        } else if i > 0 {
            (points[i - 1], points[i])
        } else {
            return 0.;
        };
        heading(a, b, curve)
    };
    let last = points.len() - 1;
    for (i, at) in points.iter().enumerate() {
        let which = if i == 0 {
            0
        } else if i == last {
            2
        } else {
            1
        };
        let marker = if points.len() == 1 {
            markers[0].or(markers[2])
        } else {
            markers[which]
        };
        let Some(marker) = marker else {
            continue;
        };
        let (cx, cy) = (at.x.0, at.y.0);
        let rotate = |x: f32, y: f32, angle: f32| {
            let (s, c) = angle.sin_cos();
            point(px(cx + (x * c - y * s) * k), px(cy + (x * s + y * c) * k))
        };
        match marker {
            Marker::Dot => {
                paint::paint_fill(&paint::circle_points(*at, 2.5 * k, 20), color, canvas)
            }
            Marker::CircleFill => {
                paint::paint_fill(&paint::circle_points(*at, 3. * k, 20), color, canvas);
                let mut ring = paint::circle_points(*at, 3. * k, 20);
                ring.push(ring[0]);
                paint::paint_stroke(&ring, 1.5 * k, background, canvas);
            }
            Marker::CircleStroke => {
                paint::paint_fill(&paint::circle_points(*at, 3. * k, 20), background, canvas);
                let mut ring = paint::circle_points(*at, 3. * k, 20);
                ring.push(ring[0]);
                paint::paint_stroke(&ring, 1.5 * k, color, canvas);
            }
            Marker::Arrow | Marker::ArrowReverse => {
                let mut angle = direction(i);
                if marker == Marker::ArrowReverse && which == 0 {
                    angle += std::f32::consts::PI;
                }
                let chevron = [
                    rotate(-1.5, -3., angle),
                    rotate(1.5, 0., angle),
                    rotate(-1.5, 3., angle),
                ];
                paint::paint_stroke(&chevron, 1.5 * k, color, canvas);
            }
            Marker::Tick | Marker::TickX | Marker::TickY => {
                let angle = match marker {
                    Marker::TickX => std::f32::consts::FRAC_PI_2,
                    Marker::TickY => 0.,
                    _ => direction(i),
                };
                let scale = stroke_width;
                let rot = |x: f32, y: f32| {
                    let (s, c) = angle.sin_cos();
                    point(
                        px(cx + (x * c - y * s) * scale),
                        px(cy + (x * s + y * c) * scale),
                    )
                };
                paint::paint_stroke(
                    &[rot(0., -3.), rot(0., 3.)],
                    stroke_width.min(1.),
                    color,
                    canvas,
                );
            }
        }
    }
}

/// The angle, from the x axis, at which `curve` runs from vertex `a` to the
/// next one, `b`, where it leaves and meets them: d3's bump curves along one
/// axis, the others along the chord between them.
fn heading(a: Point<Pixels>, b: Point<Pixels>, curve: crate::mark::Curve) -> f32 {
    use crate::mark::Curve;
    use std::f32::consts::{FRAC_PI_2, PI};
    let (dx, dy) = (b.x.0 - a.x.0, b.y.0 - a.y.0);
    match curve {
        Curve::BumpX if dx < 0. => PI,
        Curve::BumpX => 0.,
        Curve::BumpY if dy < 0. => -FRAC_PI_2,
        Curve::BumpY => FRAC_PI_2,
        _ => dy.atan2(dx),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mark::Curve;
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    #[test]
    fn a_bump_curve_meets_its_points_along_its_axis() {
        let (a, b) = (point(px(100.), px(0.)), point(px(0.), px(100.)));
        assert_eq!(heading(a, b, Curve::BumpX), PI);
        assert_eq!(heading(b, a, Curve::BumpX), 0.);
        assert_eq!(heading(a, b, Curve::BumpY), FRAC_PI_2);
        assert_eq!(heading(b, a, Curve::BumpY), -FRAC_PI_2);
        // Other curves along the chord.
        assert!((heading(b, a, Curve::Linear) + FRAC_PI_4).abs() < 1e-6);
    }
}
