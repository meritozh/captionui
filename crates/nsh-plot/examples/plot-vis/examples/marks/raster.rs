//! Raster mark <VersionBadge version="0.6.2" />: `marks/raster.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    (1..=13)
        .map(|i| {
            example(
                "marks",
                "raster",
                i,
                [
                    e01, e02, e03, e04, e05, e06, e07, e08, e09, e10, e11, e12, e13,
                ][i - 1],
            )
        })
        .collect()
}

/// The docs' `volcano`: Maunga Whau's elevation, `{width: 87, height: 61, values}`.
fn volcano() -> (usize, usize, Vec<f64>) {
    let json = data::json("volcano.json");
    let width = json["width"].as_u64().unwrap_or(87) as usize;
    let height = json["height"].as_u64().unwrap_or(61) as usize;
    let values: Vec<f64> = json["values"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| v.as_f64().unwrap_or(f64::NAN))
        .collect();
    (width, height, values)
}

/// The docs' `grid`: `d3.cross(d3.range(10), d3.range(10), (x, y) => x * y)`,
/// 10 × 10. Each record also holds its index, for `(d, i) => …`.
fn grid() -> Dataset {
    Dataset::new(
        (0..10)
            .flat_map(|x| (0..10).map(move |y| f64::from(x * y)))
            .enumerate()
            .map(|(i, value)| {
                Row::empty()
                    .with(nsh_plot::table::VALUE, value)
                    .with("index", i as f64)
            }),
    )
}

/// `x: (d, i) => i % grid.width + 0.5, y: (d, i) => Math.floor(i / grid.width) + 0.5`
fn grid_text() -> Text<'static, Row> {
    Text::from_data(grid())
        .text_identity()
        .x_by(|d| d.num("index") % 10. + 0.5)
        .y_by(|d| (d.num("index") / 10.).floor() + 0.5)
}

/// The docs' `vapor`: NASA's water vapor for November 2022, 360 × 180, with
/// `99999.0` as missing.
fn vapor() -> Dataset {
    data::cached("raster vapor", || {
        Dataset::values_of(
            nsh_plot::io::rows(
                &data::text("MYDAL2_M_SKY_WV_2022-11-01_rgb_360x180.csv"),
                b',',
            )
            .into_iter()
            .flatten()
            .map(|x| match x.trim() {
                "99999.0" => f64::NAN,
                x => x.parse().unwrap_or(f64::NAN),
            })
            .map(Value::number)
            .collect::<Vec<_>>(),
        )
    })
}

/// `Plot.raster(ca55, {x: "LONGITUDE", y: "LATITUDE", fill: "MAG_IGRF90", interpolate})`
fn ca55_raster(interpolate: Interpolate) -> Raster<'static, Row> {
    Raster::cols(data::ca55(), "LONGITUDE", "LATITUDE")
        .fill_col("MAG_IGRF90")
        .interpolate(interpolate)
}

/// ```js
/// Plot.plot({
///   color: {label: "Elevation (m)", legend: true},
///   marks: [
///     Plot.raster(volcano.values, {width: volcano.width, height: volcano.height})
///   ]
/// })
/// ```
fn e01() -> Plot {
    let (width, height, values) = volcano();
    Plot::new()
        .color_scale(ColorScale::new().label("Elevation (m)").legend(true))
        .layer(Raster::from_grid(values, width, height))
}

/// ```js
/// Plot.plot({
///   grid: true,
///   x: {domain: [0, grid.width], label: "column"},
///   y: {domain: [0, grid.height], label: "row"},
///   marks: [
///     Plot.text(grid.values, {
///       text: Plot.identity,
///       fill: Plot.identity,
///       x: (d, i) => i % grid.width + 0.5,
///       y: (d, i) => Math.floor(i / grid.width) + 0.5
///     })
///   ]
/// })
/// ```
fn e02() -> Plot {
    Plot::new()
        .grid(true)
        .x_axis(Axis::new().domain(0.0..=10.0).label("column"))
        .y_axis(Axis::new().domain(0.0..=10.0).label("row"))
        .layer(grid_text().fill_identity())
}

/// ```js
/// Plot.plot({
///   marks: [
///     Plot.raster(grid.values, {
///       width: grid.width,
///       height: grid.height,
///       imageRendering: "pixelated" // to better show the grid
///     }),
///     Plot.text(grid.values, {
///       text: Plot.identity,
///       fill: "white",
///       x: (d, i) => i % grid.width + 0.5,
///       y: (d, i) => Math.floor(i / grid.width) + 0.5
///     })
///   ]
/// })
/// ```
fn e03() -> Plot {
    Plot::new()
        .layer(
            Raster::from_data(grid())
                .grid(10, 10)
                .rendering(ImageRendering::Pixelated),
        )
        .layer(grid_text().fill(Color::WHITE))
}

/// `Plot.dot(ca55, {x: "LONGITUDE", y: "LATITUDE", fill: "MAG_IGRF90"}).plot({color: {type: "diverging"}})`
fn e04() -> Plot {
    Scatter::cols(data::ca55(), "LONGITUDE", "LATITUDE")
        .fill_col("MAG_IGRF90")
        .into_plot()
        .color_scale(ColorScale::typed(ScaleType::Diverging))
}

/// `Plot.line(ca55, {x: "LONGITUDE", y: "LATITUDE", stroke: "MAG_IGRF90", z: "LINE_NUMB-SEG"}).plot({color: {type: "diverging"}})`
fn e05() -> Plot {
    Line::cols(data::ca55(), "LONGITUDE", "LATITUDE")
        .stroke_col("MAG_IGRF90")
        .series_col("LINE_NUMB-SEG")
        .into_plot()
        .color_scale(ColorScale::typed(ScaleType::Diverging))
}

/// `Plot.raster(ca55, {x: "LONGITUDE", y: "LATITUDE", fill: "MAG_IGRF90", interpolate: "nearest"}).plot({color: {type: "diverging"}})`
fn e06() -> Plot {
    ca55_raster(Interpolate::Nearest)
        .into_plot()
        .color_scale(ColorScale::typed(ScaleType::Diverging))
}

/// `Plot.raster(ca55, {x: "LONGITUDE", y: "LATITUDE", fill: "MAG_IGRF90", interpolate: "barycentric"}).plot({color: {type: "diverging"}})`
fn e07() -> Plot {
    ca55_raster(Interpolate::Barycentric)
        .into_plot()
        .color_scale(ColorScale::typed(ScaleType::Diverging))
}

/// `Plot.raster(ca55, {x: "LONGITUDE", y: "LATITUDE", fill: "MAG_IGRF90", interpolate: "random-walk"}).plot({color: {type: "diverging"}})`
fn e08() -> Plot {
    ca55_raster(Interpolate::RandomWalk)
        .into_plot()
        .color_scale(ColorScale::typed(ScaleType::Diverging))
}

/// `Plot.raster(ca55, {x: "LONGITUDE", y: "LATITUDE", fill: "MAG_IGRF90", interpolate: "random-walk", blur: 5}).plot({color: {type: "diverging"}})`
fn e09() -> Plot {
    ca55_raster(Interpolate::RandomWalk)
        .blur(5.)
        .into_plot()
        .color_scale(ColorScale::typed(ScaleType::Diverging))
}

/// ```js
/// Plot.plot({
///   color: {legend: true},
///   marks: [
///     Plot.raster(penguins, {x: "culmen_length_mm", y: "culmen_depth_mm", fill: "species", interpolate: "random-walk"}),
///     Plot.dot(penguins, {x: "culmen_length_mm", y: "culmen_depth_mm"})
///   ]
/// })
/// ```
fn e10() -> Plot {
    Plot::new()
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Raster::cols(data::penguins(), "culmen_length_mm", "culmen_depth_mm")
                .fill_col("species")
                .interpolate(Interpolate::RandomWalk),
        )
        .layer(Scatter::cols(
            data::penguins(),
            "culmen_length_mm",
            "culmen_depth_mm",
        ))
}

/// `Plot.raster({fill: mandelbrot, x1: -2, x2: 1, y1: -1.164, y2: 1.164}).plot({aspectRatio: 1})`
///
/// ```js
/// function mandelbrot(x, y) {
///   for (let n = 0, zr = 0, zi = 0; n < 80; ++n) {
///     [zr, zi] = [zr * zr - zi * zi + x, 2 * zr * zi + y];
///     if (zr * zr + zi * zi > 4) return n;
///   }
/// }
/// ```
fn e11() -> Plot {
    fn mandelbrot(x: f64, y: f64) -> f64 {
        let (mut zr, mut zi) = (0., 0.);
        for n in 0..80 {
            (zr, zi) = (zr * zr - zi * zi + x, 2. * zr * zi + y);
            if zr * zr + zi * zi > 4. {
                return n as f64;
            }
        }
        f64::NAN // undefined
    }
    Raster::sample(mandelbrot)
        .bounds(-2., 1., -1.164, 1.164)
        .into_plot()
        .aspect_ratio(1.)
}

/// `Plot.raster({x1: -1, x2: 1, y1: -1, y2: 1, fill: (x, y) => Math.atan2(y, x)}).plot()`
fn e12() -> Plot {
    Raster::sample(|x, y| y.atan2(x))
        .bounds(-1., 1., -1., 1.)
        .into_plot()
}

/// ```js
/// Plot.plot({
///   projection: "equal-earth",
///   color: {scheme: "BuPu", domain: [0, 6], legend: true, label: "Water vapor (cm)"},
///   marks: [
///     Plot.raster(vapor, {
///       fill: Plot.identity,
///       width: 360,
///       height: 180,
///       x1: -180,
///       y1: 90,
///       x2: 180,
///       y2: -90,
///       interpolate: "barycentric",
///       clip: "sphere"
///     }),
///     Plot.sphere({stroke: "black"})
///   ]
/// })
/// ```
fn e13() -> Plot {
    Plot::new()
        .projection("equal-earth")
        .color_scale(
            ColorScale::new()
                .scheme(Scheme::BuPu)
                .domain(0.0..=6.0)
                .legend(true)
                .label("Water vapor (cm)"),
        )
        .layer(
            Raster::from_data(vapor())
                .fill_identity()
                .grid(360, 180)
                .bounds(-180., 180., 90., -90.)
                .interpolate(Interpolate::Barycentric)
                .clip_sphere(),
        )
        .layer(Geo::sphere().stroke(Color::BLACK))
}
