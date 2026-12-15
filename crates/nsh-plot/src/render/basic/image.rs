//! Plot's `image`: a picture centred on each row's position.

use nsh_core::prelude::{Bounds, point, px, size};

use crate::render::PreparedMark;

use super::{DrawContext, position};

/// Plot's `image` reads an `src` per row; here the mark carries one
/// [`crate::PlotImage`] shared across its rows.
///
/// Plot's `image`: each row's image centred on its position in a box
/// `width` × `height` pixels (16 by default, each defaulting to the other),
/// or a circle of radius `r`, fit to the box by `preserveAspectRatio`
/// (`xMidYMid meet` by default; `slice` covers the box and crops).
pub(super) fn draw_image(prepared: &PreparedMark, ctx: &mut DrawContext<'_>) {
    if prepared.rows.is_empty() {
        return;
    }
    let shared_image = prepared.mark.image.clone();
    let src_channel = prepared.mark.channels.src.as_ref();
    if shared_image.is_none() && src_channel.is_none() {
        return;
    }
    let style = &prepared.mark.style;
    let aspect = style.preserve_aspect_ratio.as_deref().unwrap_or("xMidYMid meet");
    let mut words = aspect.split_whitespace();
    let align = words.next().unwrap_or("xMidYMid");
    let slice = words.next() == Some("slice");
    // SVG's alignment: where the image sits along each axis of the box.
    let along = |axis: &str| {
        if align.contains(&format!("{axis}Min")) {
            0.
        } else if align.contains(&format!("{axis}Max")) {
            1.
        } else {
            0.5
        }
    };
    let (ax, ay) = (along("x"), along("y"));
    let none = align == "none";
    ctx.clipped(|ctx| {
        for row in prepared.rows.iter() {
            let Some(centre) = position(prepared, ctx, row) else {
                continue;
            };
            let r = prepared
                .mark
                .channels
                .r
                .as_ref()
                .map(|channel| channel.read(&row.row));
            let (w, h) = match (r, style.image_size) {
                (Some(r), _) => (r * 2., r * 2.),
                (None, [Some(w), Some(h)]) => (w, h),
                (None, [Some(s), None] | [None, Some(s)]) => (s, s),
                (None, [None, None]) => (16., 16.),
            };
            if !(w > 0. && h > 0.) {
                continue;
            }
            let at = ctx.absolute(centre);
            let origin = point(
                at.x + px(style.dx - w / 2.),
                at.y + px(style.dy - h / 2.),
            );
            let row_uri: Option<nsh_core::prelude::SharedString> = src_channel
                .map(|ch| ch.read(&row.row))
                .filter(|v| !v.is_null())
                .map(|v| v.label())
                .filter(|s| !s.is_empty());
            let (uri, natural_w, natural_h) = match (&row_uri, &shared_image) {
                (Some(uri), _) => (uri.as_ref(), w, h),
                (None, Some(img)) if img.width > 0 && img.height > 0 => {
                    (img.uri.as_ref(), img.width as f32, img.height as f32)
                }
                _ => continue,
            };
            let bounds = Bounds::new(origin, size(px(w), px(h)));
            let image_bounds = if none {
                bounds
            } else {
                let scale = if slice {
                    (w / natural_w).max(h / natural_h)
                } else {
                    (w / natural_w).min(h / natural_h)
                };
                let (iw, ih) = (natural_w * scale, natural_h * scale);
                Bounds::new(
                    point(
                        origin.x + px((w - iw) * ax),
                        origin.y + px((h - ih) * ay),
                    ),
                    size(px(iw), px(ih)),
                )
            };
            ctx.canvas.draw_image(uri, bounds, image_bounds, r);
        }
    });
}
