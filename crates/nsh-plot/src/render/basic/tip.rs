//! Plot's `tip`: a box with a pointer, around a row's text, at the datum.

use nsh_core::prelude::{FontWeight, Hsla, Point, Points as Pixels, point, px};

use crate::paint::{self, FontSpec, Label, TextAlign};
use crate::render::PreparedMark;

use super::text::wrap;
use super::{DrawContext, position};

/// Plot's `tip`: a box around the row's text with a pointer at the datum,
/// on the side `anchor` names or else the side that fits.
///
/// As in Plot, the box fills with the background and strokes in the
/// foreground (a `fill` or `stroke` overrides either), the text reads in the
/// foreground at `lineHeight` 1, wraps at `lineWidth` (20 ems), and sits
/// `textPadding` (8px) inside the box, whose pointer is `pointerSize` (12px).
/// Without a `title` (or text) the tip lists the row's channels as bold
/// name, value pairs.
pub(super) fn draw_tips(prepared: &PreparedMark, ctx: &mut DrawContext<'_>) {
    use crate::mark::FrameAnchor as A;
    let style = &prepared.mark.style;
    let font = FontSpec::new(ctx.theme.font_family.clone());
    let size = style.font_size.unwrap_or(ctx.theme.label_size.0);
    let r = style.text_padding.unwrap_or(8.);
    let m = style.pointer_size.unwrap_or(12.);
    let line_width = style.line_width.unwrap_or(20.);
    let ink = ctx.theme.mark_color;
    let defaults = crate::mark::MarkStyle::default();
    let (figure_width, figure_height) = (
        ctx.frame.bounds.size.width.0,
        ctx.frame.bounds.size.height.0,
    );

    // Tips are not clipped to the plot: a tip on the topmost point sits above
    // it, and Plot draws the whole label.
    for row in prepared.rows.iter() {
        let placed = position(prepared, ctx, row).or_else(|| {
            let proj = ctx.frame.projection.as_ref()?;
            let geom = row.row.get("geometry")?.as_geo()?;
            let [lon, lat] = crate::geo::centroid(geom)?;
            let [x, y] = proj.project(lon, lat)?;
            Some(point(px(x as f32), px(y as f32)))
        });
        let Some(placed) = placed else {
            continue;
        };
        // Each line is `(optional_swatch_color, optional_bold_name, value)`.
        let mut lines: Vec<(Option<Hsla>, Option<String>, String)> = Vec::new();
        let title = prepared
            .mark
            .channels
            .text
            .as_ref()
            .or(prepared.mark.channels.title.as_ref());
        if let Some(channel) = title {
            let text = channel.read(&row.row);
            if text.is_null() {
                continue;
            }
            for line in text.label().split('\n') {
                for wrapped in wrap(line, line_width, size, &font) {
                    lines.push((None, None, wrapped));
                }
            }
        } else {
            let channels = &prepared.mark.channels;
            let field_name = |ch: &Option<crate::table::Channel>, fallback: &str| -> String {
                match ch {
                    Some(crate::table::Channel::Field(field)) => field.to_string(),
                    _ => fallback.to_string(),
                }
            };
            let rule_for = |key: &str, label: &str| -> Option<&crate::mark::TipFormatEntry> {
                prepared
                    .mark
                    .tip_format
                    .iter()
                    .rev()
                    .find(|(k, _)| k.as_str() == key || k.as_str() == label)
                    .map(|(_, e)| e)
            };
            let format_with = |key: &str, label: &str, v: &crate::value::Value| -> Option<String> {
                match rule_for(key, label) {
                    Some(crate::mark::TipFormatEntry::Hide) => None,
                    Some(crate::mark::TipFormatEntry::Format(fmt)) => Some(fmt.format(v)),
                    _ => Some(match v {
                        crate::value::Value::Date(d) => crate::format::format_time("%Y-%m-%d", *d),
                        crate::value::Value::Number(n) => crate::format::format_number("", *n),
                        other => other.label().to_string(),
                    }),
                }
            };
            if !row.x_value().is_null() && (channels.x.is_some() || channels.x1.is_some()) {
                let lbl = field_name(&channels.x, "x");
                if let Some(val) = format_with("x", &lbl, row.x_value()) {
                    lines.push((None, Some(lbl), format!(" {val}")));
                }
            } else if let (Some(x1), Some(x2)) = (&row.x1, &row.x2) {
                let lbl = field_name(&channels.x1, "x");
                if let (Some(v1), Some(v2)) = (format_with("x", &lbl, x1), format_with("x", &lbl, x2)) {
                    lines.push((None, Some(lbl), format!(" {v1}–{v2}")));
                }
            }
            if !row.y_value().is_null() && (channels.y.is_some() || channels.y1.is_some() || channels.y2.is_some()) {
                let lbl = field_name(&channels.y, "y");
                if let Some(val) = format_with("y", &lbl, row.y_value()) {
                    lines.push((None, Some(lbl), format!(" {val}")));
                }
            } else if let (Some(y1), Some(y2)) = (&row.y1, &row.y2) {
                let lbl = field_name(&channels.y1, "y");
                if let (Some(v1), Some(v2)) = (format_with("y", &lbl, y1), format_with("y", &lbl, y2)) {
                    lines.push((None, Some(lbl), format!(" {v1}–{v2}")));
                }
            }
            if let Some(z) = &row.z
                && !z.is_null()
            {
                let z_label = channels
                    .z
                    .as_ref()
                    .and_then(|c| match c {
                        crate::table::Channel::Field(f) => Some(f.to_string()),
                        _ => None,
                    })
                    .unwrap_or_else(|| "series".to_string());
                let hidden_by_color_key = matches!(
                    rule_for("stroke", "fill"),
                    Some(crate::mark::TipFormatEntry::Hide)
                );
                if !hidden_by_color_key
                    && let Some(val) = format_with("z", &z_label, z)
                {
                    lines.push((style.tip_swatch, Some(z_label), format!(" {val}")));
                }
            }
            for (label, ch) in &prepared.mark.extra_channels {
                let val = ch.read(&row.row);
                if !val.is_null()
                    && let Some(formatted) = format_with(label.as_str(), label.as_str(), &val)
                {
                    lines.push((None, Some(label.to_string()), format!(" {formatted}")));
                }
            }
        }
        if lines.iter().all(|(_, l, v)| l.is_none() && v.is_empty()) {
            continue;
        }
        let shaped: Vec<(Option<Hsla>, Option<Label>, Label)> = lines
            .into_iter()
            .map(|(swatch, label, value)| {
                let label = label.map(|label| {
                    Label::new(
                        label.into(),
                        px(size),
                        ink,
                        FontWeight::BOLD,
                        font.clone(),
                    )
                });
                let value = Label::new(
                    value.into(),
                    px(size),
                    ink,
                    FontWeight::NORMAL,
                    font.clone(),
                );
                (swatch, label, value)
            })
            .collect();
        let n = shaped.len() as f32;
        let swatch_pad = 12.0_f32;
        let w = shaped
            .iter()
            .map(|(swatch, label, value)| {
                (if swatch.is_some() { swatch_pad } else { 0. })
                    + label.as_ref().map_or(0., |l| l.width.0)
                    + value.width.0
            })
            .fold(0., f32::max)
            .round();
        let h = (size * (n - 1. + 1.15)).round();

        let at = ctx.absolute(point(
            px(placed.x.0.round() + style.dx),
            px(placed.y.0.round() + style.dy),
        ));
        let anchor = style.tip_anchor.unwrap_or_else(|| {
            let x = at.x.0 - ctx.frame.bounds.origin.x.0;
            let y = at.y.0 - ctx.frame.bounds.origin.y.0;
            let fit_left = x + w + m + r * 2. < figure_width;
            let fit_right = x - w - m - r * 2. > 0.;
            let fit_top = y + h + m + r * 2. < figure_height;
            let fit_bottom = y - h - m - r * 2. > 0.;
            match (fit_left && fit_right, fit_top && fit_bottom) {
                (true, true) => A::Bottom,
                (true, false) if fit_bottom => A::Bottom,
                (true, false) => A::Top,
                (false, true) if fit_left => A::Left,
                (false, true) => A::Right,
                _ if (fit_left || fit_right) && (fit_top || fit_bottom) => {
                    match (fit_bottom, fit_left) {
                        (true, true) => A::BottomLeft,
                        (true, false) => A::BottomRight,
                        (false, true) => A::TopLeft,
                        (false, false) => A::TopRight,
                    }
                }
                _ => A::Bottom,
            }
        });

        // Plot's `getPath`, and its `getTextTranslate` for the text block.
        let (bw, bh, m2) = (w + r * 2., h + r * 2., m / 2.);
        let outline: Vec<(f32, f32)> = match anchor {
            A::Middle => vec![
                (-bw / 2., -bh / 2.),
                (bw / 2., -bh / 2.),
                (bw / 2., bh / 2.),
                (-bw / 2., bh / 2.),
            ],
            A::TopLeft => vec![(0., 0.), (m2, m2), (bw, m2), (bw, m2 + bh), (0., m2 + bh)],
            A::Top => vec![
                (0., 0.),
                (m2, m2),
                (bw / 2., m2),
                (bw / 2., m2 + bh),
                (-bw / 2., m2 + bh),
                (-bw / 2., m2),
                (-m2, m2),
            ],
            A::TopRight => vec![(0., 0.), (-m2, m2), (-bw, m2), (-bw, m2 + bh), (0., m2 + bh)],
            A::Right => vec![
                (0., 0.),
                (-m2, -m2),
                (-m2, -bh / 2.),
                (-m2 - bw, -bh / 2.),
                (-m2 - bw, bh / 2.),
                (-m2, bh / 2.),
                (-m2, m2),
            ],
            A::BottomLeft => vec![(0., 0.), (m2, -m2), (bw, -m2), (bw, -m2 - bh), (0., -m2 - bh)],
            A::Bottom => vec![
                (0., 0.),
                (m2, -m2),
                (bw / 2., -m2),
                (bw / 2., -m2 - bh),
                (-bw / 2., -m2 - bh),
                (-bw / 2., -m2),
                (-m2, -m2),
            ],
            A::BottomRight => vec![
                (0., 0.),
                (-m2, -m2),
                (-bw, -m2),
                (-bw, -m2 - bh),
                (0., -m2 - bh),
            ],
            A::Left => vec![
                (0., 0.),
                (m2, -m2),
                (m2, -bh / 2.),
                (m2 + bw, -bh / 2.),
                (m2 + bw, bh / 2.),
                (m2, bh / 2.),
                (m2, m2),
            ],
        };
        let (tx, ty) = match anchor {
            A::Middle => (-w / 2., h / 2.),
            A::TopLeft => (r, m2 + r),
            A::Top => (-w / 2., m2 + r),
            A::TopRight => (-w - r, m2 + r),
            A::Right => (-m2 - w - r, h / 2.),
            A::BottomLeft => (r, -m2 - r),
            A::Bottom => (-w / 2., -m2 - r),
            A::BottomRight => (-w - r, -m2 - r),
            A::Left => (r + m2, h / 2.),
        };
        // Plot's `getLineOffset`: a top anchor hangs the first baseline 0.94em
        // below the text's origin; every other anchor (its regex test is
        // always truthy) rests the last baseline 0.29em above it.
        let first_baseline = match anchor {
            A::Top | A::TopLeft | A::TopRight => 0.94 * size,
            _ => (-0.29 - n + 1.) * size,
        };

        let to_point = |(x, y): (f32, f32)| point(at.x + px(x), at.y + px(y));
        let polygon: Vec<Point<Pixels>> = outline.iter().copied().map(to_point).collect();
        let fill = match &prepared.mark.channels.fill {
            Some(channel) => ctx.colors.channel(channel, &row.row),
            None if style.fill != defaults.fill => style.fill,
            None => ctx.theme.background,
        };
        let stroke = match &prepared.mark.channels.stroke {
            Some(channel) => ctx.colors.channel(channel, &row.row),
            None if style.stroke != defaults.stroke => style.stroke,
            None => ink,
        };
        // Plot's `drop-shadow(0 3px 4px rgba(0,0,0,0.2))`, as stacked offsets
        // that fade with distance.
        for offset in 1..=4 {
            let shadow: Vec<Point<Pixels>> = polygon
                .iter()
                .map(|p| point(p.x, p.y + px(offset as f32)))
                .collect();
            paint::paint_fill(&shadow, paint::alpha(Hsla::black(), 0.05), ctx.canvas);
        }
        paint::paint_fill(&polygon, fill, ctx.canvas);
        let mut closed = polygon.clone();
        closed.push(polygon[0]);
        paint::paint_stroke(&closed, style.stroke_width.max(1.), stroke, ctx.canvas);

        for (i, (swatch, label, value)) in shaped.iter().enumerate() {
            let baseline = ty + first_baseline + i as f32 * size;
            let top = at.y + px(baseline - 0.85 * size);
            let mut left = at.x + px(tx);
            if let Some(color) = swatch {
                let side = (size * 0.78).max(6.);
                paint::paint_rect(
                    nsh_core::prelude::Bounds::new(
                        point(left, top + px((size - side) * 0.5)),
                        nsh_core::prelude::size(px(side), px(side)),
                    ),
                    1.5,
                    *color,
                    ctx.canvas,
                );
                left += px(swatch_pad);
            }
            if let Some(label) = label {
                label.paint_at(point(left, top), TextAlign::Left, None, ctx.canvas);
                left += label.width;
            }
            value.paint_at(point(left, top), TextAlign::Left, None, ctx.canvas);
        }
    }
}
