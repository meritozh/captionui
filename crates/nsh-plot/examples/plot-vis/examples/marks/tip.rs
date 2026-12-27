//! Tip mark <VersionBadge version="0.6.7" />: `marks/tip.md`.
//!
//! Plot's interactive tips (the `tip` mark option and `Plot.tip` with
//! `Plot.pointer`) map onto the plot's built-in hover tooltip here; the
//! static tips are `tip` marks.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    (1..=10)
        .map(|i| {
            example(
                "marks",
                "tip",
                i,
                [e01, e02, e03, e04, e05, e06, e07, e08, e09, e10][i - 1],
            )
        })
        .collect()
}

/// `Plot.lineY(aapl, {x: "Date", y: "Close", tip: true}).plot({y: {grid: true}})`
fn e01() -> Plot {
    Line::cols(data::aapl(), "Date", "Close")
        .tip(Tip::auto())
        .into_plot()
        .y_axis(Axis::new().grid(true))
}

/// A one-row tip dataset: the note and where it points. Plot passes the
/// position as constants (`x: new Date("2015-02-23"), y: 133`); a constant
/// date channel does not make the x scale temporal here, so the position
/// rides along as fields.
fn note(text: &str, (y, m, d): (i32, u32, u32), close: f64) -> Dataset {
    Dataset::new([Row::empty()
        .with("text", Value::text(text.to_string()))
        .with(
            "Date",
            Value::date(chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap()),
        )
        .with("Close", Value::Number(close))])
}

fn e02() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .layer(Line::y_cols(data::aapl(), "Date", "Close"))
        .layer(
            TipMark::cols(
                note(
                    "Apple stock reaches a new high of $133 on Feb. 23, 2015. The release of the first Apple Watch, slated for April, is hotly anticipated.",
                    (2015, 2, 23),
                    133.,
                ),
                "Date",
                "Close",
            )
            .text_col("text")
            .dy(-3.)
            .anchor(FrameAnchor::Bottom),
        )
        .layer(
            TipMark::cols(
                note(
                    "Apple stock drops 8% after the company misses Q2 revenue targets and reports declining iPhone sales. It reaches a two-year low of $90.34 on May 12.",
                    (2016, 5, 12),
                    90.34,
                ),
                "Date",
                "Close",
            )
            .text_col("text")
            .dy(3.)
            .anchor(FrameAnchor::Top),
        )
}

/// The `Plot.tip(olympians, Plot.pointer({…, filter, title}))` becomes the
/// dot's hover tooltip title; there is no pointer transform or filter.
fn e03() -> Plot {
    let has_info = |d: &Row| d.text("info").is_some_and(|s| !s.is_empty());
    Plot::new()
        .grid(true)
        .layer(
            Scatter::cols(data::olympians(), "weight", "height")
                .facet_y_col("sex")
                .sort_col("info")
                .stroke_fn(move |d| {
                    if has_info(d) {
                        Color::BLACK
                    } else {
                        Color::hex(0xaaaaaa)
                    }
                }),
        )
        .layer(
            TipMark::cols(data::olympians(), "weight", "height")
                .facet_y_col("sex")
                .filter(move |d| has_info(d))
                .tip_title(|d| {
                    format!(
                        "{}\n\n{}",
                        d.value("name").label(),
                        d.value("info").label()
                    )
                })
                .pointer(),
        )
}

/// The extra `channels: {name, sport}` become the tooltip title.
fn e04() -> Plot {
    Scatter::cols(data::olympians(), "weight", "height")
        .stroke_col("sex")
        .channel_col("name", "name")
        .channel_col("sport", "sport")
        .tip(Tip::auto())
        .into_plot()
}

/// `Plot.rectY(olympians, Plot.binX({y: "count"}, {x: "weight", fill: "sex", tip: true})).plot()`
fn e05() -> Plot {
    Rect::vertical_col(data::olympians(), "weight")
        .fill_col("sex")
        .transform(Bin::auto().y(Reduce::Count))
        .tip(Tip::auto())
        .into_plot()
}

fn e06() -> Plot {
    Rect::vertical_col(data::olympians(), "weight")
        .y_by(|d| {
            if d.value("sex").label() == "male" {
                1.
            } else {
                -1.
            }
        })
        .fill_col("sex")
        .transform(Bin::auto().y(Reduce::Sum))
        .tip(Tip::auto())
        .into_plot()
        .y_axis(Axis::new().label("Frequency"))
}

/// The tip's `format` (channel order, `kg`/`m` suffixes, hidden stroke)
/// becomes the tooltip title.
fn e07() -> Plot {
    Scatter::cols(data::olympians(), "weight", "height")
        .stroke_col("sex")
        .channel_col("name", "name")
        .channel_col("sport", "sport")
        .channel_col("country", "nationality")
        .tip(Tip::auto())
        .tip_format("y", |v: &Value| format!("{}m", v.label()))
        .tip_format("x", |v: &Value| format!("{}kg", v.label()))
        .tip_hide("stroke")
        .into_plot()
}

fn e08() -> Plot {
    let anchors = [
        ("top", FrameAnchor::Top),
        ("right", FrameAnchor::Right),
        ("bottom", FrameAnchor::Bottom),
        ("left", FrameAnchor::Left),
        ("top-left", FrameAnchor::TopLeft),
        ("top-right", FrameAnchor::TopRight),
        ("bottom-right", FrameAnchor::BottomRight),
        ("bottom-left", FrameAnchor::BottomLeft),
        ("middle", FrameAnchor::Middle),
    ];
    let mut plot = Plot::new()
        .height(160.)
        .layer(Frame::new().stroke_opacity(0.2));
    for (name, anchor) in anchors {
        plot = plot
            .layer(
                Scatter::from_data(Dataset::length(1))
                    .frame_anchor(anchor)
                    .fill(Color::blue()),
            )
            .layer(
                TipMark::from_data([name])
                    .text_by(|&s| s)
                    .frame_anchor(anchor)
                    .anchor(anchor),
            );
    }
    plot
}

fn e09() -> Plot {
    Plot::new()
        .projection("albers-usa")
        .layer(Geo::new(data::states()))
        .layer(
            TipMark::from_data(data::states())
                .transform(GeoCentroid)
                .text_col("name")
                .anchor(FrameAnchor::Bottom)
                .padding(3.),
        )
}

fn e10() -> Plot {
    TipMark::from_data(["Danger! This tip is red."])
        .text_by(|&s| s)
        .frame_anchor(FrameAnchor::Bottom)
        .anchor(FrameAnchor::Bottom)
        .fill(Color::red())
        .into_plot()
}
