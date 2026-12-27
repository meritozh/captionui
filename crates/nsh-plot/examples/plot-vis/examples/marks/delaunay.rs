//! Delaunay marks <VersionBadge version="0.5.1" />: `marks/delaunay.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "delaunay", 1, e01),
        example("marks", "delaunay", 2, e02),
        example("marks", "delaunay", 3, e03),
        example("marks", "delaunay", 4, e04),
        example("marks", "delaunay", 5, e05),
        example("marks", "delaunay", 6, e06),
        example("marks", "delaunay", 7, e07),
    ]
}

fn e01() -> Plot {
    Plot::new()
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Voronoi::cols(data::penguins(), "culmen_depth_mm", "culmen_length_mm")
                .fill_col("species")
                .fill_opacity(0.2)
                .stroke(Color::Background),
        )
        .layer(Frame::new())
        .layer(
            Scatter::cols(data::penguins(), "culmen_depth_mm", "culmen_length_mm")
                .fill_col("species"),
        )
}

fn e02() -> Plot {
    Plot::new()
        .layer(VoronoiMesh::cols(
            data::penguins(),
            "culmen_depth_mm",
            "culmen_length_mm",
        ))
        .layer(
            Scatter::cols(data::penguins(), "culmen_depth_mm", "culmen_length_mm")
                .fill_col("species"),
        )
}

fn e03() -> Plot {
    Plot::new()
        .layer(
            DelaunayMesh::cols(data::penguins(), "culmen_depth_mm", "culmen_length_mm")
                .series_col("species")
                .stroke_col("species")
                .stroke_opacity(0.5),
        )
        .layer(
            Scatter::cols(data::penguins(), "culmen_depth_mm", "culmen_length_mm")
                .fill_col("species"),
        )
}

fn e04() -> Plot {
    Plot::new()
        .layer(
            Hull::cols(data::penguins(), "culmen_depth_mm", "culmen_length_mm")
                .fill_col("species")
                .fill_opacity(0.2),
        )
        .layer(
            Scatter::cols(data::penguins(), "culmen_depth_mm", "culmen_length_mm")
                .stroke_col("species"),
        )
}

fn e05() -> Plot {
    Plot::new()
        .color_scale(ColorScale::new().legend(true))
        .layer(
            DelaunayLink::cols(data::penguins(), "culmen_depth_mm", "culmen_length_mm")
                .stroke_col("body_mass_g")
                .stroke_width(1.5),
        )
}

fn e06() -> Plot {
    Plot::new()
        .layer(Voronoi::x_col(data::penguins(), "body_mass_g").fill_col("species"))
        .layer(
            VoronoiMesh::x_col(data::penguins(), "body_mass_g")
                .stroke(Color::WHITE)
                .stroke_opacity(1.),
        )
}

fn e07() -> Plot {
    Plot::new()
        .projection(GeoProjection::albers())
        .layer(Geo::shape(data::nation()))
        .layer(
            Scatter::cols(data::walmarts(), "longitude", "latitude")
                .fill(Color::Current)
                .radius(1.),
        )
        .layer(VoronoiMesh::cols(data::walmarts(), "longitude", "latitude"))
}
