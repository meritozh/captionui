//! Pointer transform: `interactions/pointer.md`.
//!
//! Each example matches Observable Plot's `Plot.pointer` / `Plot.pointerX`
//! transform and `tip: "x"` option directly.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("interactions", "pointer", 1, e01),
        example("interactions", "pointer", 2, e02),
        example("interactions", "pointer", 3, e03),
        example("interactions", "pointer", 4, e04),
        Example {
            height: 160.,
            ..example("interactions", "pointer", 5, e05)
        },
    ]
}

fn e01() -> Plot {
    Plot::new()
        .layer(
            Scatter::cols(data::penguins(), "culmen_length_mm", "culmen_depth_mm")
                .fill(Color::red())
                .radius(8.)
                .pointer(),
        )
        .layer(Scatter::cols(
            data::penguins(),
            "culmen_length_mm",
            "culmen_depth_mm",
        ))
}

/// `Plot.lineY(aapl, {x: "Date", y: "Close", tip: "x"}).plot()`
fn e02() -> Plot {
    Line::cols(data::aapl(), "Date", "Close")
        .tip(Tip::x())
        .into_plot()
}

fn e03() -> Plot {
    Plot::new().rule_y(0.).layer(
        Line::cols(data::bls_industry_unemployment(), "date", "unemployed")
            .stroke_col("industry")
            .tip(Tip::x()),
    )
}

fn e04() -> Plot {
    let aapl: Dataset = data::aapl()
        .rows()
        .iter()
        .map(|d| {
            d.clone()
                .with("logVolume", Value::number(d.num("Volume").log10()))
        })
        .collect();
    Plot::new()
        .x_axis(Axis::new().label("Daily volume (log₁₀)"))
        .layer(
            Rect::vertical_col(aapl.clone(), "logVolume")
                .transform(Bin::count(40).y(Reduce::Count))
                .tip(Tip::x()),
        )
        .layer(
            Scatter::from_data(aapl)
                .x_set_col("logVolume")
                .transform(Bin::count(40).y(Reduce::Count))
                .transform(Stack::y())
                .stroke(Color::red()),
        )
}

fn e05() -> Plot {
    Plot::new()
        .height(160.)
        .y_axis(Axis::new().anchor(AxisAnchor::Right).grid(true).nice(true))
        .layer(Line::cols(data::aapl(), "Date", "Close"))
        .layer(
            Rule::x_col(data::aapl(), "Date")
                .pointer_y_col("Close")
                .stroke(Color::red())
                .pointer_x(),
        )
        .layer(
            Scatter::cols(data::aapl(), "Date", "Close")
                .stroke(Color::red())
                .pointer_x(),
        )
        .layer(
            Text::from_data(data::aapl())
                .pointer_x_col("Date")
                .pointer_y_col("Close")
                .dy(-17.)
                .frame_anchor(FrameAnchor::TopLeft)
                .font_variant(FontVariant::TabularNums)
                .text_by(|d| {
                    let date = match d.value("Date") {
                        Value::Date(dt) => format_time("%Y-%m-%d", dt),
                        other => other.label().to_string(),
                    };
                    let close = d
                        .number("Close")
                        .map(|n| format!("{n:.2}"))
                        .unwrap_or_default();
                    format!("Date {date}   Close {close}")
                })
                .pointer_x(),
        )
}