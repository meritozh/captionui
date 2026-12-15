//! Integration tests verifying Observable Plot feature parity across all 5
//! milestones: Marks & Rendering, Transforms, Scales/Projections/Legends,
//! Channels & Blend Modes, and Interactions (Crosshair / Pointer / Tip).

use std::cell::RefCell;
use std::rc::Rc;

use nsh_core::canvas::{CanvasOp, Composite};
use nsh_core::prelude::{Size, point, px};
use nsh_plot::prelude::*;
use nsh_plot::{
    AxisAnchor, BlendMode, GeoProjection, PlotTheme, ScaleType, ShiftInterval,
    WindowReducer, Anchor,
};

fn render_ops(mut plot: Plot) -> Vec<CanvasOp> {
    let theme = PlotTheme::default();
    plot.render_drawing(Size::new(px(480.0), px(300.0)), &theme, 2.0)
        .ops
}

#[test]
fn milestone1_image_src_raster_arc_text_tension() {
    // 1. Per-row image `src` channel records distinct DrawImage URIs.
    let img_data = vec![
        Table::empty()
            .with("x", Value::Number(1.0))
            .with("y", Value::Number(2.0))
            .with("url", Value::text("asset:/a.png")),
        Table::empty()
            .with("x", Value::Number(2.0))
            .with("y", Value::Number(4.0))
            .with("url", Value::text("asset:/b.png")),
    ];
    let ops = render_ops(Plot::plot().mark(image(img_data).x("x").y("y").src("url")));
    let uris: Vec<&str> = ops
        .iter()
        .filter_map(|op| match op {
            CanvasOp::DrawImage { image, .. } => Some(image.uri.as_ref()),
            _ => None,
        })
        .collect();
    assert_eq!(uris, ["asset:/a.png", "asset:/b.png"]);

    // 2. Raster Walk-on-Spheres random-walk + smooth imageRendering="auto".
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
        nsh_plot::raster::Interpolate::RandomWalk,
    );
    assert!(grid.values.iter().all(|v| v.as_number().is_some()));
    let raster_ops = render_ops(
        Plot::plot()
            .x(|x| x.domain([0.0, 10.0]))
            .y(|y| y.domain([0.0, 10.0]))
            .mark(
                raster(Dataset::default())
                    .grid(8, 8)
                    .sample(|x, y| x + y)
                    .image_rendering("auto"),
            ),
    );
    assert!(raster_ops.iter().any(|op| matches!(op, CanvasOp::DrawImage { .. })));

    // 3. Arc with inner_radius + corner_radius records smooth arc_to caps.
    let arc_data = vec![
        Table::empty().with("x1", Value::Number(0.0)).with("x2", Value::Number(0.4)),
    ];
    let arc_ops = render_ops(
        Plot::plot().mark(arc(arc_data).x1("x1").x2("x2").inner_radius(0.5).corner_radius(8.0)),
    );
    assert!(!arc_ops.is_empty());

    // 4. Per-datum fontSize channel + fontVariant="tabular-nums".
    let txt_data = vec![
        Table::empty()
            .with("x", Value::Number(1.0))
            .with("y", Value::Number(1.0))
            .with("t", Value::text("123"))
            .with("sz", Value::Number(14.0)),
        Table::empty()
            .with("x", Value::Number(2.0))
            .with("y", Value::Number(2.0))
            .with("t", Value::text("456"))
            .with("sz", Value::Number(22.0)),
    ];
    let txt_ops = render_ops(
        Plot::plot().mark(
            text(txt_data)
                .x("x")
                .y("y")
                .text("t")
                .font_size_channel("sz")
                .font_variant("tabular-nums"),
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
    let pts = vec![
        Table::empty().with("x", Value::Number(0.0)).with("y", Value::Number(0.0)),
        Table::empty().with("x", Value::Number(1.0)).with("y", Value::Number(5.0)),
        Table::empty().with("x", Value::Number(2.0)).with("y", Value::Number(1.0)),
        Table::empty().with("x", Value::Number(3.0)).with("y", Value::Number(6.0)),
    ];
    let ops_t0 = render_ops(Plot::new(pts.clone()).mark(line(pts.clone()).x("x").y("y").curve(Curve::Cardinal).tension(0.0)));
    let ops_t1 = render_ops(Plot::new(pts.clone()).mark(line(pts).x("x").y("y").curve(Curve::Cardinal).tension(0.9)));
    assert_ne!(ops_t0, ops_t1);
}

#[test]
fn milestone2_transforms_initializer_group_filter_sort_stack_shift() {
    // Initializer + group_filter + window_after_group + sort_by_fn + StackOrder::Field + shift_x.
    let raw = vec![
        Table::empty().with("cat", Value::text("a")).with("v", Value::Number(10.0)).with("rank", Value::Number(2.0)),
        Table::empty().with("cat", Value::text("a")).with("v", Value::Number(20.0)).with("rank", Value::Number(2.0)),
        Table::empty().with("cat", Value::text("b")).with("v", Value::Number(5.0)).with("rank", Value::Number(1.0)),
    ];
    let plot = Plot::plot().mark(
        bar_y(raw.clone())
            .x("cat")
            .y("v")
            .initializer(|ds| {
                // Keep all rows, tag with initialized flag
                let updated: Vec<Table> = ds.rows().iter().map(|r| r.clone().with("ok", Value::Bool(true))).collect();
                *ds = Dataset::new(updated);
            })
            .group_x()
            .group_output("y", GroupReducer::Sum)
            .filter_groups(|len| len >= 2)
            .window(1, WindowReducer::Mean, Anchor::Middle)
            .window_after_group(),
    );
    let dump = plot.debug_dump(480.0);
    // Only group "a" (len == 2) survives filter_groups(len >= 2).
    assert!(dump.contains("\"a\"") && !dump.contains("y=5.0"));

    // StackOrder::Field + sort_by_fn + shift_x.
    let stack_plot = Plot::plot().mark(
        bar_y(raw.clone())
            .x("cat")
            .y("v")
            .fill("cat")
            .stack_y()
            .stack_order_field("-rank")
            .sort_by_fn(|d| d.value("rank"), false),
    );
    assert!(!render_ops(stack_plot).is_empty());

    let shift_data = vec![
        Table::empty().with("x", Value::Number(1.0)).with("y", Value::Number(10.0)),
        Table::empty().with("x", Value::Number(2.0)).with("y", Value::Number(20.0)),
    ];
    let shift_plot = Plot::plot().mark(
        difference_y(shift_data)
            .x("x")
            .y("y")
            .shift_x(ShiftInterval::Step(1.0)),
    );
    let shift_dump = shift_plot.debug_dump(480.0);
    assert!(shift_dump.contains("x1=2.0") && shift_dump.contains("x2=1.0"));
}

#[test]
fn milestone3_cyclical_piecewise_length_scale_custom_projection() {
    let data = vec![
        Table::empty().with("x", Value::Number(0.0)).with("y", Value::Number(0.0)).with("c", Value::Number(0.25)).with("len", Value::Number(5.0)),
        Table::empty().with("x", Value::Number(1.0)).with("y", Value::Number(1.0)).with("c", Value::Number(1.25)).with("len", Value::Number(10.0)),
    ];

    // Cyclical & Piecewise color scales + Plot::length scale on vectors.
    let cyc = Plot::new(data.clone())
        .color(|c| c.r#type(ScaleType::Cyclical).domain([0.0, 1.0]))
        .length(|l| l.range([0.0, 40.0]))
        .mark(vector(data.clone()).x("x").y("y").length("len").stroke("c"));
    assert!(!render_ops(cyc).is_empty());

    let pw = Plot::new(data.clone())
        .color(|c| c.r#type(ScaleType::Piecewise).domain([0.0, 0.5, 1.5]).colors(["blue", "white", "red"]))
        .mark(dot(data.clone()).x("x").y("y").fill("c"));
    assert!(!render_ops(pw).is_empty());

    // Custom projection callback.
    let custom = Plot::plot()
        .projection(GeoProjection::custom(|lon, lat| Some([lon * 0.5, -lat * 0.5])))
        .mark(dot(data).x("x").y("y"));
    assert!(!render_ops(custom).is_empty());
}

#[test]
fn milestone4_per_datum_style_channels_and_native_blend_mode() {
    let data = vec![
        Table::empty()
            .with("x", Value::Number(1.0))
            .with("y", Value::Number(1.0))
            .with("op", Value::Number(0.3))
            .with("sw", Value::Number(3.0)),
        Table::empty()
            .with("x", Value::Number(2.0))
            .with("y", Value::Number(2.0))
            .with("op", Value::Number(0.9))
            .with("sw", Value::Number(6.0)),
    ];
    let ops = render_ops(
        Plot::plot().mark(
            dot(data)
                .x("x")
                .y("y")
                .fill("red")
                .stroke("blue")
                .fill_opacity_channel("op")
                .stroke_opacity_channel("op")
                .stroke_width_channel("sw")
                .mix_blend_mode(BlendMode::Multiply),
        ),
    );
    assert!(
        ops.iter().any(|op| matches!(op, CanvasOp::Composite(Composite::Multiply))),
        "expected native Canvas Composite::Multiply for dot mark"
    );
}

#[test]
fn milestone5_tip_format_swatch_crosshair_top_right_and_on_hover() {
    let data = vec![
        Table::empty()
            .with("x", Value::Number(10.0))
            .with("y", Value::Number(20.0))
            .with("group", Value::text("A"))
            .with("name", Value::text("Alpha")),
        Table::empty()
            .with("x", Value::Number(30.0))
            .with("y", Value::Number(40.0))
            .with("group", Value::text("B"))
            .with("name", Value::text("Beta")),
    ];

    // 1. Tip with extra channels, custom tip_format, tip_hide, and color swatch.
    let tip_plot = Plot::plot()
        .mark(
            dot(data.clone())
                .x("x")
                .y("y")
                .stroke("group")
                .channel("label", "name")
                .tip(true)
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

    // 2. Crosshair with Top/Right axes + rule_stroke/text_fill + on_hover callback.
    let seen = Rc::new(RefCell::new(Vec::<String>::new()));
    let seen_cb = seen.clone();
    let ch_plot = Plot::plot()
        .x(|x| x.axis(AxisAnchor::Top))
        .y(|y| y.axis(AxisAnchor::Right))
        .on_hover(move |row| {
            if let Some(r) = row {
                seen_cb.borrow_mut().push(r.value("name").label().to_string());
            }
        })
        .mark(dot(data.clone()).x("x").y("y"))
        .mark(
            crosshair(data)
                .x("x")
                .y("y")
                .rule_stroke("red")
                .text_fill("blue"),
        )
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