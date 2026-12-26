//! Observable Plot's `crosshair`, `crosshairX`, and `crosshairY` marks:
//! horizontal and/or vertical rules centered on the pointed datum, plus
//! x and y value labels drawn directly atop the active axes (bottom/top and
//! left/right) with a 5px background stroke halo.

use nsh_core::canvas::CanvasTextBaseline;
use nsh_core::prelude::{point, px};

use crate::options::AxisAnchor;
use crate::paint::{self, TextAlign};
use crate::render::PreparedMark;
use crate::value::Value;

use super::{Colors, DrawContext, position};

fn format_crosshair_value(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::Date(d) => crate::format::format_time("%Y-%m-%d", *d),
        Value::Number(n) => crate::format::format_number("", *n),
        other => other.label().to_string(),
    }
}

pub(super) fn draw_crosshair(prepared: &PreparedMark, ctx: &mut DrawContext<'_>) {
    if prepared.rows.is_empty() {
        return;
    }
    let style = &prepared.mark.style;
    let has_x = prepared.mark.channels.x.is_some();
    let has_y = prepared.mark.channels.y.is_some();
    if !has_x && !has_y {
        return;
    }

    let colors = Colors::resolve(prepared, ctx);
    let has_color = prepared.mark.channels.stroke.is_some() || prepared.mark.channels.fill.is_some();
    let plot = ctx.frame.plot;
    let font_size = ctx.theme.label_size.0;
    let family = ctx.theme.font_family.as_ref();
    let halo = style.halo(ctx.theme.background);
    let halo_color = halo.unwrap_or(ctx.theme.background);
    let halo_width = if halo.is_some() {
        style.text_stroke_width
    } else {
        5.0
    };
    let line_width = style.stroke_width.max(1.0);
    let x_top = ctx.x_axis_anchor == Some(AxisAnchor::Top);
    let y_right = ctx.y_axis_anchor == Some(AxisAnchor::Right);

    for (index, row) in prepared.rows.iter().enumerate() {
        let Some(local) = position(prepared, ctx, row) else {
            continue;
        };
        let abs = ctx.absolute(local);
        let channel_color = if has_color {
            colors.stroke(index)
        } else {
            ctx.theme.axis
        };
        let rule_base = style.rule_stroke.unwrap_or(channel_color);
        let text_color = style.text_fill.unwrap_or(channel_color);
        let rule_opacity = row.opacity.unwrap_or(style.stroke_opacity);
        let rule_color = paint::alpha(rule_base, rule_opacity);

        // 1. Rules clipped cleanly inside the facet's plot frame.
        ctx.canvas.with_clip_rect(plot, |canvas| {
            if has_x {
                paint::paint_stroke(
                    &[
                        point(abs.x, plot.origin.y),
                        point(abs.x, plot.origin.y + plot.size.height),
                    ],
                    line_width,
                    rule_color,
                    canvas,
                );
            }
            if has_y {
                paint::paint_stroke(
                    &[
                        point(plot.origin.x, abs.y),
                        point(plot.origin.x + plot.size.width, abs.y),
                    ],
                    line_width,
                    rule_color,
                    canvas,
                );
            }
        });

        // 2. Axis value labels directly atop the active x/y axis edge with halo.
        if has_x {
            let text = format_crosshair_value(row.x_value());
            if !text.is_empty() {
                let (y, baseline) = if x_top {
                    (plot.origin.y - px(9.0), CanvasTextBaseline::Bottom)
                } else {
                    (
                        plot.origin.y + plot.size.height + px(9.0),
                        CanvasTextBaseline::Top,
                    )
                };
                paint::paint_outlined_text(
                    &text,
                    font_size,
                    text_color,
                    halo_color,
                    halo_width,
                    family,
                    point(abs.x, y),
                    TextAlign::Center,
                    baseline,
                    ctx.canvas,
                );
            }
        }
        if has_y {
            let text = format_crosshair_value(row.y_value());
            if !text.is_empty() {
                let (x, align) = if y_right {
                    (plot.origin.x + plot.size.width + px(9.0), TextAlign::Left)
                } else {
                    (plot.origin.x - px(9.0), TextAlign::Right)
                };
                paint::paint_outlined_text(
                    &text,
                    font_size,
                    text_color,
                    halo_color,
                    halo_width,
                    family,
                    point(x, abs.y),
                    align,
                    CanvasTextBaseline::Middle,
                    ctx.canvas,
                );
            }
        }
    }
}