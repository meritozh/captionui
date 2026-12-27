//! Facets: `features/facets.md`.

use std::collections::HashMap;

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        Example {
            height: 820.,
            ..example("features", "facets", 1, e01)
        },
        Example {
            height: 880.,
            ..example("features", "facets", 2, e02)
        },
        example("features", "facets", 3, e03),
        example("features", "facets", 4, e04),
        example("features", "facets", 5, e05),
        Example {
            height: 320.,
            ..example("features", "facets", 6, e06)
        },
        example("features", "facets", 7, e07),
        example("features", "facets", 8, e08),
    ]
}

fn e01() -> Plot {
    Plot::new()
        .height(800.)
        .margin_right(90.)
        .margin_left(110.)
        .grid(true)
        .x_axis(Axis::new().nice(true))
        .y_axis(Axis::new().inset(5.))
        .color_scale(ColorScale::typed(ScaleType::Categorical))
        .layer(Frame::new())
        .layer(
            Scatter::cols(data::barley(), "yield", "variety")
                .facet_y_col("site")
                .stroke_col("year")
                .sort_domain(SortDomain::y().by_x().reduce(Reduce::Median).desc())
                .sort_domain(SortDomain::fy().by_x().reduce(Reduce::Median).desc()),
        )
}

/// `Plot.groupY({x1: "first", x2: "last", stroke: ([x1, x2]) => x2 - x1})`:
/// the custom stroke reducer sees each group's yields.
fn e02() -> Plot {
    Plot::new()
        .height(800.)
        .margin_left(110.)
        .margin_right(90.)
        .grid(true)
        .x_axis(Axis::new().nice(true))
        .y_axis(Axis::new().inset(5.))
        .color_scale(
            ColorScale::sequential(Scheme::Spectral)
                .label("Change in yield")
                .tick_format("+f")
                .legend(true),
        )
        .layer(Frame::new())
        .layer(
            Arrow::from_data(data::barley())
                .x_col("yield")
                .y_col("variety")
                .facet_y_col("site")
                .stroke_col("yield")
                .series_none()
                .stroke_width(2.)
                .transform(
                    Group::y()
                        .x1_out(Reduce::First)
                        .x2_out(Reduce::Last)
                        .stroke(Reduce::custom(|values, _| {
                            let first = values.first().and_then(Value::as_number);
                            let last = values.last().and_then(Value::as_number);
                            match (first, last) {
                                (Some(x1), Some(x2)) => Value::Number(x2 - x1),
                                _ => Value::Null,
                            }
                        })),
                )
                .sort_domain(SortDomain::y().by_x1().reduce(Reduce::Median).desc())
                .sort_domain(SortDomain::fy().by_x1().reduce(Reduce::Median).desc()),
        )
}

/// `olympians.filter((d) => d.height)`, faceted by 10cm of height.
fn e03() -> Plot {
    let olympians = Dataset::new(
        data::olympians()
            .rows()
            .iter()
            .filter(|d| d.number("height").is_some_and(|h| h != 0.))
            .cloned(),
    );
    Plot::new()
        .fy_axis(
            FacetAxis::new()
                .grid(true)
                .tick_format(".1f")
                .interval(0.1) // 10cm
                .reverse(true),
        )
        .layer(BoxPlot::horizontal_col(olympians, "weight").facet_y_col("height"))
}

fn e04() -> Plot {
    Plot::new()
        .grid(true)
        .margin_right(60.)
        .fx_axis(FacetAxis::new().no_label())
        .fy_axis(FacetAxis::new().no_label())
        .layer(Frame::new())
        .layer(
            Scatter::cols(data::penguins(), "culmen_length_mm", "culmen_depth_mm")
                .facet_x_col("sex")
                .facet_y_col("species"),
        )
}

fn e05() -> Plot {
    Plot::new()
        .grid(true)
        .margin_right(60.)
        .fx_axis(FacetAxis::new().no_label())
        .fy_axis(FacetAxis::new().no_label())
        .layer(Frame::new())
        .layer(
            Scatter::cols(data::penguins(), "culmen_length_mm", "culmen_depth_mm")
                .fill(Color::hex(0xaaaaaa))
                .radius(1.),
        )
        .layer(
            Scatter::cols(data::penguins(), "culmen_length_mm", "culmen_depth_mm")
                .facet_x_col("sex")
                .facet_y_col("species"),
        )
}

/// A facet wrap: each industry's place in a three-column grid.
fn e06() -> Plot {
    let industries = data::bls_industry_unemployment();
    let n = 3;
    let mut keys: Vec<String> = Vec::new();
    for row in industries.rows() {
        let key = row.value("industry").label().to_string();
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    let index: HashMap<String, usize> = keys
        .iter()
        .enumerate()
        .map(|(i, k)| (k.clone(), i))
        .collect();
    Plot::new()
        .height(300.)
        .no_axes()
        .y_axis(Axis::new().inset_end(10.))
        .fx_axis(FacetAxis::new().padding(0.03))
        .layer(
            Area::vertical_cols(industries, "date", "unemployed")
                .series_col("industry")
                .transform(Normalize::y(NormalizeBasis::Extent))
                .facet_x(|d| (index[&*d.value("industry").label()] % n) as f64)
                .facet_y(|d| (index[&*d.value("industry").label()] / n) as f64),
        )
        .layer(
            Text::from_data(&keys)
                .text_str(|k| k.as_str())
                .facet_x(|k| (index[k] % n) as f64)
                .facet_y(|k| (index[k] / n) as f64)
                .frame_anchor(FrameAnchor::TopLeft)
                .dx(6.)
                .dy(6.),
        )
        .layer(Frame::new())
}

fn e07() -> Plot {
    Plot::new()
        .margin_left(60.)
        .margin_right(60.)
        .grid(true)
        .y_axis(Axis::new().no_label())
        .fy_axis(FacetAxis::new().no_label())
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Bar::horizontal_y_col(data::penguins(), "island")
                .facet_y_col("species")
                .fill_col("sex")
                .transform(Group::y()),
        )
        .layer(
            Text::annotation("While Chinstrap and Gentoo penguins were each observed on only one island, Adelie penguins were observed on all three islands.")
                .facet_y_const("Adelie")
                .frame_anchor(FrameAnchor::TopRight)
                .line_width(18.)
                .dx(-6.)
                .dy(6.),
        )
        .layer(Frame::new())
}

/// `facet: {data: anscombe, x: "series"}`
fn e08() -> Plot {
    Plot::from(data::anscombe())
        .facet_x("series")
        .grid(true)
        .aspect_ratio(0.5)
        .layer(Frame::new())
        .with_layer(|d| Line::cols(d, "x", "y"))
        .with_layer(|d| Scatter::cols(d, "x", "y"))
        .into_untyped()
}
