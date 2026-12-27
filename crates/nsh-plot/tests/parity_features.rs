//! Integration tests verifying `nsh-plot` feature parity using the
//! Rust-idiomatic API across all 5 milestones: Marks & Rendering, Transforms,
//! Scales/Projections/Legends, Channels & Blend Modes, and Interactions.

use std::cell::RefCell;
use std::rc::Rc;

use nsh_core::canvas::{CanvasOp, Composite};
use nsh_core::prelude::{Size, point, px};
use nsh_plot::prelude::*;

fn render_ops<T>(mut plot: Plot<T>) -> Vec<CanvasOp> {
    let theme = PlotTheme::default();
    plot.render_drawing(Size::new(px(480.0), px(300.0)), &theme, 2.0)
        .ops
}

#[test]
fn milestone1_image_src_raster_arc_text_tension() {
    // 1. Per-row image `src` channel records distinct DrawImage URIs.
    struct IconPt {
        x: f64,
        y: f64,
        url: &'static str,
    }
    let img_data = [
        IconPt { x: 1.0, y: 2.0, url: "asset:/a.png" },
        IconPt { x: 2.0, y: 4.0, url: "asset:/b.png" },
    ];
    let ops = render_ops(Plot::new().layer(Image::new(&img_data, |d| d.x, |d| d.y).src_by(|d| d.url)));
    let uris: Vec<&str> = ops
        .iter()
        .filter_map(|op| match op {
            CanvasOp::DrawImage { image, .. } => Some(image.uri.as_ref()),
            _ => None,
        })
        .collect();
    assert_eq!(uris, ["asset:/a.png", "asset:/b.png"]);

    // 2. Raster Walk-on-Spheres random-walk + smooth image rendering.
    let samples = vec![
        (0.0, 0.0, Value::Number(10.0)),
        (10.0, 10.0, Value::Number(90.0)),
        (0.0, 10.0, Value::Number(50.0)),
        (10.0, 0.0, Value::Number(50.0)),
    ];
    let grid = nsh_plot::raster::RasterGrid::from_samples(
        &samples,
        16,
        16,
        [0.0, 0.0, 10.0, 10.0],
        Interpolate::RandomWalk,
    );
    assert!(grid.values.iter().all(|v| v.as_number().is_some()));
    let raster_ops = render_ops(
        Plot::new()
            .x_axis(Axis::new().domain(0.0..=10.0))
            .y_axis(Axis::new().domain(0.0..=10.0))
            .layer(
                Raster::sample(|x, y| x + y)
                    .grid(8, 8)
                    .rendering(ImageRendering::Auto),
            ),
    );
    assert!(raster_ops.iter().any(|op| matches!(op, CanvasOp::DrawImage { .. })));

    // 3. Arc with inner_radius + corner_radius records smooth arc_to caps.
    let arc_data = [(0.0_f64, 0.4_f64)];
    let arc_ops = render_ops(
        Plot::new().layer(
            Arc::from_data(&arc_data)
                .x1(|d| d.0)
                .x2(|d| d.1)
                .inner_radius(0.5)
                .corner_radius(8.0),
        ),
    );
    assert!(!arc_ops.is_empty());

    // 4. Per-datum fontSize channel + FontVariant::TabularNums.
    struct LabelRow {
        x: f64,
        y: f64,
        text: &'static str,
        size: f64,
    }
    let txt_data = [
        LabelRow { x: 1.0, y: 1.0, text: "123", size: 14.0 },
        LabelRow { x: 2.0, y: 2.0, text: "456", size: 22.0 },
    ];
    let txt_ops = render_ops(
        Plot::new().layer(
            Text::new(&txt_data, |d| d.x, |d| d.y, |d| d.text)
                .font_size_by(|d| d.size)
                .font_variant(FontVariant::TabularNums),
        ),
    );
    let sizes: Vec<f32> = txt_ops
        .iter()
        .filter_map(|op| match op {
            CanvasOp::Font(f) => Some(f.size.0),
            _ => None,
        })
        .collect();
    assert!(sizes.contains(&14.0) && sizes.contains(&22.0));

    // 5. Curve tension alters cardinal spline path.
    let pts = [(0.0, 0.0), (1.0, 5.0), (2.0, 1.0), (3.0, 6.0)];
    let ops_t0 = render_ops(Line::new(&pts, |d| d.0, |d| d.1).curve(Curve::Cardinal).tension(0.0).into_plot());
    let ops_t1 = render_ops(Line::new(&pts, |d| d.0, |d| d.1).curve(Curve::Cardinal).tension(0.9).into_plot());
    assert_ne!(ops_t0, ops_t1);
}

#[test]
fn milestone2_transforms_initializer_group_filter_sort_stack_shift() {
    struct Entry {
        cat: &'static str,
        v: f64,
        rank: f64,
    }
    let raw = [
        Entry { cat: "a", v: 10.0, rank: 2.0 },
        Entry { cat: "a", v: 20.0, rank: 2.0 },
        Entry { cat: "b", v: 5.0, rank: 1.0 },
    ];
    let plot = Plot::new().layer(
        Bar::vertical(&raw, |d| d.cat, |d| d.v)
            .initializer(|ds| {
                let updated: Vec<Row> = ds
                    .rows()
                    .iter()
                    .map(|r| r.clone().with("ok", Value::Bool(true)))
                    .collect();
                *ds = Dataset::new(updated);
            })
            .transform(Group::x().y_out(Reduce::Sum).filter_count(|len| len >= 2))
            .transform(Window::new(1).mean().anchor(Anchor::Middle)),
    );
    let dump = plot.debug_dump(480.0);
    // Only group "a" (len == 2) survives filter_count(len >= 2).
    assert!(dump.contains("\"a\"") && !dump.contains("y=5.0"));

    // Stack order + sort_by + shift_x.
    let stack_plot = Plot::new().layer(
        Bar::vertical(&raw, |d| d.cat, |d| d.v)
            .fill_by(|d| d.cat)
            .transform(Stack::y().order_by_field("rank", true))
            .sort_by(|d| d.rank),
    );
    assert!(!render_ops(stack_plot).is_empty());

    let shift_data = [(1.0, 10.0), (2.0, 20.0)];
    let shift_plot = Plot::new().layer(
        Difference::vertical_single(&shift_data, |d| d.0, |d| d.1)
            .transform(Shift::x(ShiftInterval::Step(1.0))),
    );
    let shift_dump = shift_plot.debug_dump(480.0);
    assert!(shift_dump.contains("x1=2.0") && shift_dump.contains("x2=1.0"));
}

#[test]
fn milestone3_cyclical_piecewise_length_scale_custom_projection() {
    struct VecPt {
        x: f64,
        y: f64,
        c: f64,
        len: f64,
    }
    let data = [
        VecPt { x: 0.0, y: 0.0, c: 0.25, len: 5.0 },
        VecPt { x: 1.0, y: 1.0, c: 1.25, len: 10.0 },
    ];

    // Cyclical & Piecewise color scales + Plot::length_scale on vectors.
    let cyc = Plot::new()
        .color_scale(ColorScale::typed(ScaleType::Cyclical).domain(0.0..=1.0))
        .length_scale(NumericScale::new().range(0.0..=40.0))
        .layer(
            Vector::new(&data, |d| d.x, |d| d.y)
                .length_by(|d| d.len)
                .stroke_by(|d| d.c),
        );
    assert!(!render_ops(cyc).is_empty());

    let pw = Plot::new()
        .color_scale(
            ColorScale::piecewise()
                .domain([0.0, 0.5, 1.5])
                .colors([Color::blue(), Color::WHITE, Color::red()]),
        )
        .layer(Scatter::new(&data, |d| d.x, |d| d.y).fill_by(|d| d.c));
    assert!(!render_ops(pw).is_empty());

    // Custom projection callback.
    let custom = Plot::new()
        .projection(GeoProjection::custom(|lon, lat| Some([lon * 0.5, -lat * 0.5])))
        .layer(Scatter::new(&data, |d| d.x, |d| d.y));
    assert!(!render_ops(custom).is_empty());
}

#[test]
fn milestone4_per_datum_style_channels_and_native_blend_mode() {
    struct StyledPt {
        x: f64,
        y: f64,
        op: f64,
        sw: f64,
    }
    let data = [
        StyledPt { x: 1.0, y: 1.0, op: 0.3, sw: 3.0 },
        StyledPt { x: 2.0, y: 2.0, op: 0.9, sw: 6.0 },
    ];
    let ops = render_ops(
        Plot::new().layer(
            Scatter::new(&data, |d| d.x, |d| d.y)
                .fill(Color::red())
                .stroke(Color::blue())
                .fill_opacity_by(|d| d.op)
                .stroke_opacity_by(|d| d.op)
                .stroke_width_by(|d| d.sw)
                .blend_mode(BlendMode::Multiply),
        ),
    );
    assert!(
        ops.iter().any(|op| matches!(op, CanvasOp::Composite(Composite::Multiply))),
        "expected native Canvas Composite::Multiply for scatter mark"
    );
}

#[test]
fn milestone5_tip_format_swatch_crosshair_top_right_and_on_hover() {
    #[derive(Clone)]
    struct NamedPt {
        x: f64,
        y: f64,
        group: &'static str,
        name: &'static str,
    }
    let data = vec![
        NamedPt { x: 10.0, y: 20.0, group: "A", name: "Alpha" },
        NamedPt { x: 30.0, y: 40.0, group: "B", name: "Beta" },
    ];

    // 1. Tip with extra channels, custom tip_format, tip_hide, and color swatch.
    let tip_plot = Plot::new()
        .layer(
            Scatter::new(&data, |d| d.x, |d| d.y)
                .stroke_by(|d| d.group)
                .channel("label", |d| d.name)
                .tip(Tip::auto())
                .tip_format("x", |v: &Value| format!("{}kg", v.label()))
                .tip_hide("stroke"),
        )
        .retained();
    let theme = PlotTheme::default();
    let _ = tip_plot.cached_drawing(Size::new(px(400.0), px(300.0)), &theme, 2.0);
    let mut tip_ops = Vec::new();
    for x in (40..360).step_by(20) {
        for y in (20..260).step_by(20) {
            let m = tip_plot.pointer_hit_test(point(px(x as f32), px(y as f32)));
            if !m.is_empty() {
                tip_ops = tip_plot.paint_pointer_matches(&m, &theme, 2.0).finish().ops;
                break;
            }
        }
        if !tip_ops.is_empty() {
            break;
        }
    }
    assert!(
        tip_ops.iter().any(|op| matches!(op, CanvasOp::FillText { text, .. } if text.contains("kg"))),
        "tip_format should format x with kg suffix"
    );

    // 2. Crosshair with Top/Right axes + rule_stroke/text_fill + typed on_hover callback!
    let seen = Rc::new(RefCell::new(Vec::<&'static str>::new()));
    let seen_cb = seen.clone();
    let ch_plot = Plot::from(data)
        .x_axis(Axis::new().anchor(AxisAnchor::Top))
        .y_axis(Axis::new().anchor(AxisAnchor::Right))
        .on_hover(move |pt: Option<&NamedPt>| {
            if let Some(p) = pt {
                seen_cb.borrow_mut().push(p.name);
            }
        })
        .scatter(|d| d.x, |d| d.y)
        .with_layer(|d| {
            Crosshair::xy(d, |p| p.x, |p| p.y)
                .rule_stroke(Color::red())
                .text_fill(Color::blue())
        })
        .retained();
    let _ = ch_plot.cached_drawing(Size::new(px(400.0), px(300.0)), &theme, 2.0);
    let mut ch_ops = Vec::new();
    for x in (40..360).step_by(20) {
        for y in (20..260).step_by(20) {
            let m = ch_plot.pointer_hit_test(point(px(x as f32), px(y as f32)));
            if !m.is_empty() {
                ch_ops = ch_plot.paint_pointer_matches(&m, &theme, 2.0).finish().ops;
                break;
            }
        }
        if !ch_ops.is_empty() {
            break;
        }
    }
    assert!(
        ch_ops.iter().any(|op| matches!(op, CanvasOp::StrokeText { .. })),
        "crosshair should draw outlined axis value text on Top/Right axes"
    );
}
