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
    Plot::plot()
        .mark(
            dot(data::penguins())
                .x("culmen_length_mm")
                .y("culmen_depth_mm")
                .fill("red")
                .r(8.)
                .pointer(),
        )
        .mark(
            dot(data::penguins())
                .x("culmen_length_mm")
                .y("culmen_depth_mm"),
        )
}

/// `Plot.lineY(aapl, {x: "Date", y: "Close", tip: "x"}).plot()`
fn e02() -> Plot {
    line(data::aapl()).x("Date").y("Close").tip_x().plot()
}

fn e03() -> Plot {
    Plot::plot().mark(rule_y([0.])).mark(
        line(data::bls_industry_unemployment())
            .x("date")
            .y("unemployed")
            .stroke("industry")
            .tip_x(),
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
    Plot::plot()
        .x(|x| x.label("Daily volume (log₁₀)"))
        .mark(
            rect_y(aapl.clone())
                .x("logVolume")
                .bin(Thresholds::Count(40))
                .bin_output("y", GroupReducer::Count)
                .tip_x(),
        )
        .mark(
            dot(aapl)
                .x("logVolume")
                .bin(Thresholds::Count(40))
                .bin_output("y", GroupReducer::Count)
                .stack_y()
                .stroke("red"),
        )
}

fn e05() -> Plot {
    Plot::plot()
        .height(160.)
        .y(|y| y.axis(AxisAnchor::Right).grid(true).nice(true))
        .mark(line(data::aapl()).x("Date").y("Close"))
        .mark(
            rule_x(data::aapl())
                .x("Date")
                .py("Close")
                .stroke("red")
                .pointer_x(),
        )
        .mark(
            dot(data::aapl())
                .x("Date")
                .y("Close")
                .stroke("red")
                .pointer_x(),
        )
        .mark(
            text(data::aapl())
                .px("Date")
                .py("Close")
                .dy(-17.)
                .frame_anchor(FrameAnchor::TopLeft)
                .font_variant("tabular-nums")
                .text(|d: &Table| {
                    let date = match d.value("Date") {
                        Value::Date(dt) => format_time("%Y-%m-%d", dt),
                        other => other.label().to_string(),
                    };
                    let close = d.number("Close").map(|n| format!("{n:.2}")).unwrap_or_default();
                    Value::text(format!("Date {date}   Close {close}"))
                })
                .pointer_x(),
        )
}