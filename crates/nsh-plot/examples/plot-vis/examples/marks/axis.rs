//! Axis mark: `marks/axis.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "axis", 1, e01),
        example("marks", "axis", 2, e02),
        example("marks", "axis", 3, e03),
        example("marks", "axis", 4, e04),
        example("marks", "axis", 5, e05),
        example("marks", "axis", 6, e06),
        example("marks", "axis", 7, e07),
        example("marks", "axis", 8, e08),
        example("marks", "axis", 9, e09),
        Example {
            height: 60.,
            ..example("marks", "axis", 10, e10)
        },
        Example {
            height: 60.,
            ..example("marks", "axis", 11, e11)
        },
        Example {
            height: 60.,
            ..example("marks", "axis", 12, e12)
        },
        Example {
            height: 40.,
            ..example("marks", "axis", 13, e13)
        },
        Example {
            height: 640.,
            ..example("marks", "axis", 14, e14)
        },
        Example {
            height: 80.,
            ..example("marks", "axis", 15, e15)
        },
        example("marks", "axis", 16, e16),
    ]
}

/// `d3.ticks(0, 1, 10)`
fn ticks_0_1() -> Vec<Value> {
    (0..=10).map(|i| Value::Number(i as f64 / 10.)).collect()
}

/// Plot's `ticks: []`: an axis with its label and no ticks.
fn no_ticks() -> Vec<Value> {
    Vec::new()
}

/// The x domain `Plot.axisX(data)` takes from its ticks; an axis mark's
/// ticks don't reach the scale, so the port pins it.
fn ticks_domain() -> Axis {
    Axis::new().domain(0.0..=1.0)
}

fn e01() -> Plot {
    Plot::new()
        .x_axis(Axis::new().percent(true).grid(true).anchor(AxisAnchor::Both))
        .layer(Bar::horizontal_cols(data::alphabet(), "frequency", "letter"))
        .layer(Rule::x(0.))
}

fn e02() -> Plot {
    Plot::new()
        .x_axis(Axis::new().percent(true))
        .layer(AxisMark::x().anchor(AxisAnchor::Top))
        .layer(AxisMark::x().anchor(AxisAnchor::Bottom).no_label())
        .layer(Bar::horizontal_cols(data::alphabet(), "frequency", "letter"))
        .layer(
            // `interval: 1` in percent units: a line every percentage point.
            GridMark::x()
                .tick_interval(Interval::Step(0.01))
                .stroke(Color::WHITE)
                .stroke_opacity(0.5),
        )
        .layer(Rule::x(0.))
}

fn e03() -> Plot {
    let responses = Dataset::new(
        [
            ("Family in feud with Zucker\u{ad}bergs", 0.17),
            ("Committed 671 birthdays to memory", 0.19),
            ("Ex is doing too well", 0.10),
            ("High school friends all dead now", 0.15),
            ("Discovered how to “like” things mentally", 0.27),
            ("Not enough politics", 0.12),
        ]
        .map(|(name, value)| {
            Row::empty()
                .with("name", Value::text(name))
                .with("value", Value::Number(value))
        }),
    );
    Plot::new()
        // The axis's `marginBottom: 40`, as the plot's.
        .margin_bottom(40.)
        .y_axis(Axis::new().percent(true))
        .layer(AxisMark::x().no_label().line_width(8.))
        .layer(AxisMark::y().label("Responses (%)"))
        .layer(Bar::vertical_cols(responses, "name", "value"))
        .layer(Rule::y(0.))
}

fn e04() -> Plot {
    // `Plot.barX([42, 17, 32], {y: [...]})`: the values with their labels.
    let fruit = Dataset::new(
        [(42., "🍌 banana"), (17., "🍎 apple"), (32., "🍐 pear")].map(|(value, name)| {
            Row::empty()
                .with("value", Value::Number(value))
                .with("name", Value::text(name))
        }),
    );
    Plot::new()
        .margin_top(0.)
        .margin_left(4.)
        .x_axis(Axis::new().ticks(4).label("Yield (kg)"))
        .layer(Bar::horizontal_cols(fruit, "value", "name"))
        .layer(
            AxisMark::y()
                .text_anchor(TextAnchor::Start)
                .fill(Color::Background)
                .dx(14.),
        )
}

fn e05() -> Plot {
    Plot::new()
        .inset(10.)
        .layer(Frame::new().fill(Color::hex(0xeaeaea)))
        .layer(GridMark::y().stroke(Color::WHITE).stroke_opacity(1.))
        .layer(GridMark::x().stroke(Color::WHITE).stroke_opacity(1.))
        .layer(Line::cols(data::aapl(), "Date", "Close").stroke(Color::BLACK))
}

fn e06() -> Plot {
    Plot::new()
        .margin_left(0.)
        .inset_left(36.)
        .x_axis(Axis::new().no_label().round(true))
        .y_axis(Axis::new().round(true))
        .layer(GridMark::y().dash([0.75, 2.]).stroke_opacity(1.))
        .layer(
            AxisMark::y()
                .tick_size(0.)
                .dx(38.)
                .dy(-6.)
                .line_anchor(LineAnchor::Bottom)
                // `(d, i, _) => (i === _.length - 1 ? `$${d}` : d)`: the tick
                // formatter does not see the tick's index.
                .tick_format(|v: &Value| format_number("", v.as_number().unwrap_or(0.))),
        )
        .layer(Rule::y(0.))
        .layer(Line::cols(data::aapl(), "Date", "Close").marker_end(Marker::Dot))
}

fn e07() -> Plot {
    Plot::new()
        .layer(Rule::y(0.))
        .layer(AxisMark::x().tick_interval(Interval::parse("3 months").expect("an interval")))
        .layer(GridMark::x())
        .layer(Line::cols(data::aapl(), "Date", "Close"))
}

fn e08() -> Plot {
    let aapl = data::aapl();
    let rows = aapl.rows();
    let slice: Dataset = rows[rows.len() - 340..rows.len() - 10]
        .iter()
        .cloned()
        .collect();
    Plot::new()
        // `nice: d3.utcWeek` has no equivalent.
        .x_axis(Axis::new().round(true))
        .y_axis(Axis::new().inset(6.))
        .layer(Frame::new().fill(Color::Current).fill_opacity(0.1))
        .layer(Frame::new().frame_anchor(FrameAnchor::Bottom))
        .layer(
            AxisMark::x()
                .tick_interval(Interval::parse("year").expect("an interval"))
                .tick_size(28.)
                .tick_padding(-11.)
                .tick_format("  %Y")
                .text_anchor(TextAnchor::Start),
        )
        .layer(
            AxisMark::x()
                .tick_interval(Interval::parse("month").expect("an interval"))
                .tick_size(16.)
                .tick_padding(-11.)
                .tick_format("  %b")
                .text_anchor(TextAnchor::Start),
        )
        .layer(
            GridMark::x()
                .tick_interval(Interval::parse("week").expect("an interval"))
                .stroke(Color::WHITE)
                .stroke_opacity(1.),
        )
        .layer(Line::cols(slice, "Date", "Close").curve(Curve::Step))
}

fn e09() -> Plot {
    // `x: (y) => aapl.find((d) => d.Close >= y)?.Date` places each grid line
    // and tick at the date the price first reached it; the port's axis and
    // grid can't read the tick value, so they span the frame.
    Plot::new()
        .margin_right(0.)
        .layer(Rule::y(0.))
        .layer(Line::cols(data::aapl(), "Date", "Close"))
        .layer(GridMark::y())
        .layer(AxisMark::y())
}

/// `Plot.axisX(d3.ticks(0, 1, 10), {color: "red"}).plot()`
fn e10() -> Plot {
    AxisMark::x()
        .tick_values(ticks_0_1())
        .color(Color::red())
        .into_plot()
        .x_axis(ticks_domain())
}

/// `Plot.axisX(d3.ticks(0, 1, 10), {stroke: Plot.identity, strokeWidth: 3, tickSize: 10}).plot()`
fn e11() -> Plot {
    // `stroke: Plot.identity` reads each tick's value as its color.
    AxisMark::x()
        .tick_values(ticks_0_1())
        .stroke_width(3.)
        .tick_size(10.)
        .into_plot()
        .x_axis(ticks_domain())
}

/// `Plot.axisX(d3.ticks(0, 1, 10), {fill: "red"}).plot()`
fn e12() -> Plot {
    AxisMark::x()
        .tick_values(ticks_0_1())
        .fill(Color::red())
        .into_plot()
        .x_axis(ticks_domain())
}

fn e13() -> Plot {
    // Fill the entire figure, placing the axis above its 30px label band.
    Plot::new()
        .height(40.)
        .margin(0.)
        .inset_left(20.)
        .inset_right(20.)
        .x_axis(Axis::new().domain(0.0..=100.0))
        .layer(Frame::new().fill(Color::hex(0x777777)))
        .layer(
            AxisMark::x()
                .dy(-30.)
                .fill(Color::BLACK)
                .stroke(Color::WHITE)
                .halo(Color::hexa(0xffffff99), 3.),
        )
}

fn e14() -> Plot {
    // The docs' `anchor` and `facetAnchor` inputs, at their defaults:
    // "bottom" and "auto". `Plot.axisFx({color: "blue", anchor: "top"})` has
    // no mark form; the fx axis is the plot's.
    Plot::new()
        .margin_right(80.)
        .grid(true)
        .fx_axis(FacetAxis::new().anchor(AxisAnchor::Top))
        .layer(Frame::new())
        .layer(
            Scatter::cols(data::penguins(), "culmen_length_mm", "culmen_depth_mm")
                .facet_x_col("sex")
                .facet_y_col("species"),
        )
        .layer(AxisMark::x().color(Color::red()).anchor(AxisAnchor::Bottom))
}

fn e15() -> Plot {
    let axis = |anchor: AxisAnchor, label: &'static str, label_anchor: LabelAnchor| {
        AxisMark::x()
            .anchor(anchor)
            .label(label)
            .label_anchor(label_anchor)
    };
    Plot::new()
        .height(80.)
        .grid(true)
        .x_axis(Axis::linear())
        .layer(axis(AxisAnchor::Top, "top-left", LabelAnchor::Start))
        .layer(axis(AxisAnchor::Top, "top-center", LabelAnchor::Center).tick_values(no_ticks()))
        .layer(axis(AxisAnchor::Top, "top-right", LabelAnchor::End).tick_values(no_ticks()))
        .layer(axis(AxisAnchor::Bottom, "bottom-left", LabelAnchor::Start))
        .layer(
            axis(AxisAnchor::Bottom, "bottom-center", LabelAnchor::Center).tick_values(no_ticks()),
        )
        .layer(axis(AxisAnchor::Bottom, "bottom-right", LabelAnchor::End).tick_values(no_ticks()))
}

fn e16() -> Plot {
    let axis = |anchor: AxisAnchor, label: &'static str, label_anchor: LabelAnchor| {
        AxisMark::y()
            .anchor(anchor)
            .label(label)
            .label_anchor(label_anchor)
    };
    Plot::new()
        .grid(true)
        .y_axis(Axis::linear())
        .layer(axis(AxisAnchor::Left, "left-top", LabelAnchor::End))
        .layer(axis(AxisAnchor::Left, "left-center", LabelAnchor::Center).tick_values(no_ticks()))
        .layer(axis(AxisAnchor::Left, "left-bottom", LabelAnchor::Start).tick_values(no_ticks()))
        .layer(axis(AxisAnchor::Right, "right-top", LabelAnchor::End))
        .layer(axis(AxisAnchor::Right, "right-center", LabelAnchor::Center).tick_values(no_ticks()))
        .layer(axis(AxisAnchor::Right, "right-bottom", LabelAnchor::Start).tick_values(no_ticks()))
}

#[test]
fn offsets_and_axis_labels_fit_the_figure() {
    use nsh_core::canvas::{CanvasOp, CanvasTextAlign, Num};
    use nsh_core::prelude::{Size, px};
    use nsh_plot::PlotTheme;

    let examples = crate::examples::examples();
    let draw = |id: &str| {
        let example = examples.iter().find(|e| e.id() == id).unwrap();
        let mut plot = (example.build)();
        let height = plot.natural_height(640.);
        let drawing =
            plot.render_drawing(Size::new(px(640.), px(height)), &PlotTheme::default(), 2.);
        (height, drawing)
    };
    let (_, bars) = draw("features-plots-05");
    let rects: Vec<_> = bars
        .ops
        .iter()
        .filter_map(|op| match op {
            CanvasOp::FillRect([Num::Const(x), Num::Const(y), ..]) => Some((*x, *y)),
            _ => None,
        })
        .collect();
    assert_eq!(rects.len(), 52);
    for ((x, y), (u, v)) in rects[..26].iter().zip(&rects[26..]) {
        assert!((x - u - 4.).abs() < 0.001 && (y - v - 4.).abs() < 0.001);
    }
    for id in [
        "marks-axis-04",
        "marks-axis-06",
        "marks-axis-08",
        "marks-axis-13",
        "marks-waffle-05",
    ] {
        let (height, drawing) = draw(id);
        let mut labels = 0;
        let mut align = None;
        let mut found_tick = false;
        for op in drawing.ops.iter() {
            if let CanvasOp::TextAlign(value) = op {
                align = Some(*value);
            }
            if let CanvasOp::FillText {
                x: Num::Const(x),
                y: Num::Const(y),
                text,
                ..
            } = op
            {
                labels += 1;
                match (id, text.trim()) {
                    ("marks-axis-04", "🍌 banana") | ("marks-axis-08", "Feb") => {
                        assert_eq!(align, Some(CanvasTextAlign::Left));
                        found_tick = true;
                    }
                    ("marks-axis-06", "100") => {
                        assert_eq!(*x, 35.);
                        found_tick = true;
                    }
                    ("marks-waffle-05", line) if line.ends_with("online") => found_tick = true,
                    ("marks-axis-13", "100") => found_tick = true,
                    _ => {}
                }
                assert!(
                    (0. ..=640.).contains(x) && (0. ..=height).contains(y),
                    "{id} {text} at {x},{y} outside 640x{height}"
                );
            }
        }
        assert!(
            found_tick,
            "{id} missing expected tick among {labels} labels"
        );
        if id == "marks-axis-13" {
            assert!(
                drawing
                    .ops
                    .iter()
                    .any(|op| matches!(op, CanvasOp::StrokeText { .. }))
            );
            assert!(drawing.ops.iter().any(|op| matches!(
                op,
                CanvasOp::FillRect([_, _, Num::Const(640.), Num::Const(40.)])
            )));
        }
    }
}
