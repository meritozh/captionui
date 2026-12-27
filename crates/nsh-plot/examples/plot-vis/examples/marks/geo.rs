//! Geo mark <VersionBadge version="0.6.1" />: `marks/geo.md`.

use std::f64::consts::PI;

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "geo", 1, e01),
        example("marks", "geo", 2, e02),
        example("marks", "geo", 3, e03),
        example("marks", "geo", 4, e04),
        example("marks", "geo", 5, e05),
        Example {
            height: 1400.,
            ..example("marks", "geo", 6, e06)
        },
    ]
}

fn e01() -> Plot {
    Plot::new()
        .projection(GeoProjection::albers_usa())
        .color_scale(
            ColorScale::quantile(9)
                .scheme(Scheme::Blues)
                .label("Unemployment (%)")
                .legend(true),
        )
        .layer(
            Geo::new(data::counties_unemployment())
                .fill_col("unemployment")
                .tip(Tip::auto())
                .tip_title(|d| {
                    format!(
                        "{} {}%",
                        d.value("name").label(),
                        d.value("unemployment").label()
                    )
                }),
        )
}

fn e02() -> Plot {
    // The USGS earthquake feed is fetched live by the docs and is not in
    // examples/plot-vis/data, so only the land and the sphere are drawn.
    Plot::new()
        .projection(GeoProjection::equirectangular())
        .radius_scale(NumericScale::new().transform(|r| 10f64.powf(r))) // Richter to amplitude
        .layer(
            Geo::shape(data::land())
                .fill(Color::Current)
                .fill_opacity(0.2),
        )
        .layer(Geo::sphere())
}

fn e03() -> Plot {
    Plot::new()
        .inset(2.)
        .projection(GeoProjection::orthographic().rotate([0., -30., 20.]))
        .layer(
            Geo::sphere()
                .fill(Color::Background)
                .stroke(Color::Current),
        )
        .layer(Geo::graticule().stroke_opacity(0.3))
}

/// `d3.geoCircle().center(center).radius(radius)`: the polygon of points
/// `radius` degrees from `center` on the sphere.
fn geo_circle(center: [f64; 2], radius: f64) -> Geometry {
    let (lon0, lat0) = (center[0].to_radians(), center[1].to_radians());
    let r = radius.to_radians();
    let ring = (0..=72)
        .map(|step| {
            let bearing = 2. * PI * f64::from(step) / 72.;
            let lat = (lat0.sin() * r.cos() + lat0.cos() * r.sin() * bearing.cos()).asin();
            let lon = lon0
                + (bearing.sin() * r.sin() * lat0.cos()).atan2(r.cos() - lat0.sin() * lat.sin());
            [lon.to_degrees(), lat.to_degrees()]
        })
        .collect();
    Geometry::Polygon(vec![ring])
}

fn e04() -> Plot {
    let radii: Vec<f64> = [0.5, 179.5]
        .into_iter()
        .chain((10..=170).step_by(10).map(f64::from))
        .collect();
    Plot::new()
        .projection(GeoProjection::equal_earth().rotate([90., 0., 0.]))
        .color_scale(
            ColorScale::new()
                .legend(true)
                .label("Distance from Tonga (km)")
                .transform(|d| 111.2 * d) // degrees to km
                .zero(true),
        )
        .layer(Geo::shape(data::land()))
        .layer(
            Geo::new(radii)
                .geometry(|&r| geo_circle([-175.38, -20.57], r))
                .stroke_by(|&r| r)
                .stroke_width(2.),
        )
        .layer(Geo::sphere())
}

fn e05() -> Plot {
    Plot::new()
        .projection(GeoProjection::albers_usa())
        .layer(
            Geo::new(data::states())
                .stroke_opacity(0.1)
                .tip(Tip::auto())
                .tip_title_col("name"),
        )
        .layer(Geo::shape(data::nation()))
        .layer(
            Scatter::from_data(data::states())
                .transform(GeoCentroid)
                .fill(Color::red())
                .stroke(Color::Background),
        )
}

fn e06() -> Plot {
    Plot::new()
        .margin(0.)
        .padding(0.)
        .projection(GeoProjection::albers())
        .fy_axis(FacetAxis::new().interval("10 years"))
        .layer(Geo::shape(data::statemesh()).stroke_opacity(0.2))
        .layer(Geo::shape(data::nation()))
        .layer(
            Geo::new(data::walmart_points())
                .facet_y_col("date")
                .fill(Color::blue())
                .radius(1.5)
                .tip(Tip::auto())
                .tip_title_col("date"),
        )
        .layer(
            FacetAxisMark::fy()
                .frame_anchor(FrameAnchor::Top)
                .dy(30.)
                .tick_format(|d: &Value| match d {
                    Value::Date(date) => format!("{}’s", date.year()),
                    other => other.label().to_string(),
                }),
        )
}
