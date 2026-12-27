//! Rust-idiomatic public API for `nsh-plot`.
//!
//! See `docs/rfcs/nsh-plot-rust-api.md` for the full design specification.

pub mod color;
pub mod data;
pub mod layers;
pub mod plot;
pub mod scale;
pub mod transform;

pub use color::{Color, Edges, FontVariant, Scheme};
pub use data::{
    Col, Constant, Data, DataRef, Identity, Index, IntoDataRef, IntoValue, Named, Row, StrBy,
    ToValue, col, constant, identity, index, named, str_by,
};
pub use layers::{
    Arc, Area, Arrow, AxisMark, Bar, Bollinger, BoxPlot, Cell, Contour, Crosshair, DelaunayLink,
    DelaunayMesh, Density, Difference, FacetAxisMark, Frame, Geo, GridMark, Hexbin, Hexgrid,
    Histogram, Hull, Image, Layer, Line, LinearRegression, Link, Pie, Raster, Rect, Rule, Scatter,
    Spike, Text, Tick, TipMark, Tree, Vector, Violin, Voronoi, VoronoiMesh, Waffle,
};
pub use plot::Plot;
pub use scale::{
    Axis, ColorScale, Domain, FacetAxis, IntoDomain, IntoRange, Legend, NumericScale, SymbolScale,
};
pub use transform::{
    Bin, Cumulative, Dodge, GeoCentroid, Group, HexbinTransform, Map, Normalize, Reduce, Select,
    Shift, SortDomain, Stack, Tip, Transform, TreeLink, TreeNode, Window,
};

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use nsh_core::prelude::{px, size};

    use super::*;
    use crate::mark::{Curve, MarkKind, Marker};
    use crate::options::{AxisAnchor, ScaleType};
    use crate::render::stack::NormalizeBasis;
    use crate::style::Symbol;
    use crate::table::{Dataset, Table};
    use crate::theme::PlotTheme;
    use crate::value::Value;

    #[derive(Clone)]
    struct Stock {
        date: NaiveDate,
        close: f64,
        ticker: &'static str,
        note: String,
    }

    fn sample_stocks() -> Vec<Stock> {
        vec![
            Stock {
                date: NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
                close: 120.0,
                ticker: "AAPL",
                note: "open".into(),
            },
            Stock {
                date: NaiveDate::from_ymd_opt(2025, 1, 2).unwrap(),
                close: 126.5,
                ticker: "AAPL",
                note: "up".into(),
            },
            Stock {
                date: NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
                close: 180.0,
                ticker: "GOOG",
                note: "open".into(),
            },
            Stock {
                date: NaiveDate::from_ymd_opt(2025, 1, 2).unwrap(),
                close: 175.0,
                ticker: "GOOG",
                note: "down".into(),
            },
        ]
    }

    #[test]
    fn typed_structs_borrow_without_cloning_and_render_cleanly() {
        let stocks = sample_stocks();
        let baseline = 100.0; // local variable captured by non-'static closure!

        let mut plot = Plot::new()
            .title("Tech Stocks")
            .subtitle("Relative to $100")
            .y_axis(Axis::log().domain(50.0..=300.0).grid(true).label("Close ($)"))
            .color_scale(ColorScale::categorical(Scheme::Tableau10).legend(true))
            .layer(Rule::y(baseline).stroke(Color::Current).stroke_opacity(0.3))
            .layer(
                Line::new(&stocks, |d| d.date, |d| d.close)
                    .stroke_by(|d| d.ticker)
                    .curve(Curve::MonotoneX)
                    .stroke_width(2.0)
                    .marker_end(Marker::Dot)
                    .filter(|d| d.close > baseline),
            )
            .layer(
                Text::new_str(&stocks, |d| d.date, |d| d.close, |d| &d.note)
                    .font_size(11.0)
                    .halo(Color::Background, 3.0),
            );

        assert_eq!(plot.marks().len(), 3);
        let drawing = plot.render_drawing(size(px(640.0), px(400.0)), &PlotTheme::default(), 2.0);
        assert!(!drawing.ops.is_empty());
    }

    #[test]
    fn data_bound_plot_shorthand_and_typed_callbacks() {
        #[derive(Clone)]
        struct Sale {
            region: &'static str,
            amount: f64,
        }
        let sales = vec![
            Sale {
                region: "North",
                amount: 158.0,
            },
            Sale {
                region: "South",
                amount: 42.0,
            },
            Sale {
                region: "West",
                amount: 110.0,
            },
        ];

        let mut plot = Plot::from(sales)
            .title("Sales by Region")
            .y_axis(Axis::linear().zero(true).grid(true))
            .with_layer(|data| {
                Bar::vertical(data, |s| s.region, |s| s.amount)
                    .fill(Color::steel_blue())
                    .corner_radius(4.0)
            })
            .rule_y(0.0)
            .on_hover(|_sale: Option<&Sale>| {});

        assert_eq!(plot.marks().len(), 2);
        let drawing = plot.render_drawing(size(px(640.0), px(360.0)), &PlotTheme::default(), 2.0);
        assert!(!drawing.ops.is_empty());
    }

    #[test]
    fn dynamic_dataset_zero_copy_fast_path_preserves_identity() {
        let ds = Dataset::new([
            Table::empty()
                .with("x", Value::Number(1.0))
                .with("y", Value::Number(10.0)),
            Table::empty()
                .with("x", Value::Number(2.0))
                .with("y", Value::Number(20.0)),
        ]);

        let plot = Plot::new()
            .layer(Scatter::cols(&ds, "x", "y").radius(4.0).symbol(Symbol::Diamond));

        let mark_data = plot.marks()[0].data.as_ref().expect("mark has dataset");
        assert!(
            mark_data.same_rows(&ds),
            "pure col() bindings should reuse the Dataset Rc without copying rows"
        );
    }

    #[test]
    fn dynamic_dataset_with_closure_preserves_existing_columns() {
        let ds = Dataset::new([
            Table::empty()
                .with("x", Value::Number(1.0))
                .with("y", Value::Number(10.0))
                .with("cat", Value::text("A")),
            Table::empty()
                .with("x", Value::Number(2.0))
                .with("y", Value::Number(20.0))
                .with("cat", Value::text("B")),
        ]);

        let mut plot = Plot::new().layer(
            Scatter::new(&ds, |r| r.value("x"), |r| r.num("y") * 2.0)
                .fill_col("cat"),
        );

        let drawing = plot.render_drawing(size(px(400.0), px(300.0)), &PlotTheme::default(), 1.0);
        assert!(!drawing.ops.is_empty());
    }

    #[test]
    fn transform_order_is_respected_automatically() {
        let stocks = sample_stocks();

        // Normalize before Select -> select_post set automatically
        let m1 = Line::new(&stocks, |d| d.date, |d| d.close)
            .stroke_by(|d| d.ticker)
            .transform(Normalize::y(NormalizeBasis::First))
            .transform(Select::last())
            .into_mark();
        assert!(m1.select_post.is_some());
        assert!(m1.select.is_none());

        // Group before Window -> window_after_group set automatically
        let m2 = Line::y_from(&stocks, |d| d.date)
            .transform(Group::x().y_out(Reduce::Mean))
            .transform(Window::new(7).mean())
            .into_mark();
        assert!(m2.window_after_group);
        assert!(m2.window.is_some());
    }

    #[test]
    fn histogram_and_scoped_marks_compile_cleanly() {
        let values = [1.0, 2.0, 2.2, 3.1, 3.5, 3.8, 4.0, 5.2, 7.1];
        let mut plot = Plot::new()
            .y_axis(Axis::linear().percent(true).anchor(AxisAnchor::Left))
            .layer(
                Histogram::from_values(values)
                    .fill(Color::hex(0x2563eb))
                    .normalize(NormalizeBasis::Sum),
            )
            .layer(Rule::y(0.0));

        assert_eq!(plot.marks()[0].kind, MarkKind::RectY);
        let drawing = plot.render_drawing(size(px(500.0), px(300.0)), &PlotTheme::default(), 1.0);
        assert!(!drawing.ops.is_empty());

        let log_axis = Axis::log().base(2.0).domain(1.0..=64.0).into_options();
        assert_eq!(log_axis.r#type, Some(ScaleType::Log));
        assert_eq!(log_axis.base, Some(2.0));
    }
}
