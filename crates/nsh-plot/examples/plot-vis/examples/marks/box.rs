//! Box mark: `marks/box.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "box", 1, e01),
        example("marks", "box", 2, e02),
        example("marks", "box", 3, e03),
        example("marks", "box", 4, e04),
        example("marks", "box", 5, e05),
    ]
}

/// `(x) => x.toFixed(1)`
fn fixed1(v: &Value) -> String {
    format!("{:.1}", v.as_number().unwrap_or(f64::NAN))
}

fn e01() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true).inset(6.))
        .layer(BoxPlot::vertical_cols(data::morley(), "Expt", "Speed"))
}

fn e02() -> Plot {
    Plot::new()
        .x_axis(Axis::new().grid(true).inset(6.))
        .layer(BoxPlot::horizontal_cols(data::morley(), "Speed", "Expt"))
}

/// `Plot.boxX([0, 3, 4.4, 4.5, 4.6, 5, 7]).plot()`
fn e03() -> Plot {
    BoxPlot::horizontal_single([0., 3., 4.4, 4.5, 4.6, 5., 7.], |&x| x).into_plot()
}

fn e04() -> Plot {
    Plot::new()
        .margin_left(60.)
        .y_axis(Axis::new().grid(true).label("Price"))
        .x_axis(
            Axis::new()
                .interval(0.5)
                .label("Carats")
                .label_anchor(LabelAnchor::End)
                .tick_format(fixed1),
        )
        .layer(Rule::y(0.))
        .layer(BoxPlot::vertical(
            data::diamonds(),
            |d| (d.num("carat") * 2.).floor() / 2.,
            |d| d.value("price"),
        ))
}

fn e05() -> Plot {
    Plot::new()
        .margin_left(60.)
        .y_axis(Axis::new().grid(true).label("Price"))
        .fx_axis(
            FacetAxis::new()
                .interval(0.5)
                .label("Carats")
                .label_anchor(LabelAnchor::End)
                .tick_format(fixed1),
        )
        .layer(Rule::y(0.))
        .layer(BoxPlot::vertical_col(data::diamonds(), "price").facet_x_col("carat"))
}
