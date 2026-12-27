//! A Rust-idiomatic data visualization library for Native Shell (NSH).
//!
//! `nsh-plot` combines a Grammar-of-Graphics rendering engine (marks, scales,
//! transforms, facets, projections, and retained Canvas 2D rendering) with an
//! ergonomic, strongly-typed Rust API:
//!
//! - **Typed Rust data first**: Pass `&[T]`, `Vec<T>`, or `Data<T>` directly to
//!   layers with inferred closures (`|d| d.date`, `|d| d.close`). Dynamic
//!   [`Dataset`] / [`Row`] data is available as a zero-copy opt-in adapter for
//!   runtime CSV/JSON.
//! - **Scoped layer structs**: [`Scatter`], [`Line`], [`Area`], [`Bar`], [`Rect`],
//!   [`Cell`], [`Rule`], [`Tick`], [`Text`], [`Histogram`], [`BoxPlot`], [`Violin`],
//!   [`Density`], [`Geo`], [`Raster`], [`Contour`], and more expose only inherent
//!   methods valid for that mark.
//! - **Explicit styling & enums**: Constant colors ([`Color`]) vs data-encoded
//!   scales (`.fill_by(...)`) are unambiguous; scales ([`Axis`], [`ColorScale`],
//!   [`NumericScale`]), color schemes ([`Scheme`]), markers ([`Marker`]), and
//!   transforms ([`Bin`], [`Group`], [`Stack`], [`Window`], [`Normalize`],
//!   [`Select`], [`Dodge`], [`Shift`], [`Map`], [`SortDomain`]) are strongly typed.
//!
//! ```
//! use nsh_plot::prelude::*;
//!
//! struct Sale {
//!     region: &'static str,
//!     amount: f64,
//! }
//!
//! let sales = vec![
//!     Sale { region: "North", amount: 158.0 },
//!     Sale { region: "South", amount: 42.0 },
//! ];
//!
//! let plot = Plot::from(sales)
//!     .title("Sales by Region")
//!     .y_axis(Axis::linear().zero(true).grid(true))
//!     .with_layer(|data| {
//!         Bar::vertical(data, |s| s.region, |s| s.amount)
//!             .fill(Color::steel_blue())
//!             .corner_radius(4.0)
//!     })
//!     .rule_y(0.0);
//! ```

pub mod api;
pub mod auto;
pub mod css;
mod debug_dump;
#[doc(hidden)]
pub use debug_dump::audit::MarkAudit;
pub mod delaunay;
pub mod density;
pub mod facet;
pub mod format;
pub mod frame;
pub mod geo;
pub mod hierarchy;
pub mod io;
pub mod mark;
#[doc(hidden)]
pub mod marks;
pub mod options;
pub mod paint;
pub mod plot;
pub mod projection;
pub mod raster;
pub mod render;
mod retained;
pub mod scale;
pub mod schemes;
pub mod style;
pub mod table;
pub mod theme;
pub mod ticks;
pub mod transform;
pub mod tree;
pub mod value;

#[cfg(test)]
#[allow(unused_imports)]
pub(crate) mod test_prelude {
    pub use crate::mark::{
        AxisOptions, ChannelOptions, Curve, GeoOptions, ImageOptions, Mark, MarkKind, MarkOptions,
        RasterOptions, StackOptions, StyleOptions, TextOptions, TransformOptions, TypedMark,
    };
    pub use crate::marks::*;
    pub use crate::plot::Plot;
    pub use crate::{
        Channel, ColorChannel, Dataset, GroupReducer, IntoChannel, NumberChannel, PlotImage,
        Reducer, RetainedPlot, Selector, StackOffset, Table, Thresholds, Value,
    };
}

/// Common types for building charts with `nsh-plot`.
///
/// Layer methods are inherent, so `use nsh_plot::prelude::*` is purely a
/// convenience import rather than a requirement for method resolution.
pub mod prelude {
    pub use crate::api::*;
    pub use crate::geo::{GeoProjection, Geometry, Topology};
    pub use crate::hierarchy::{TreeLayout, TreeSort, TreeSpec};
    pub use crate::mark::{
        BlendMode, Curve, FrameAnchor, Interval, LineAnchor, Marker, ShiftInterval, Sweep,
        TextAnchor, VectorAnchor,
    };
    pub use crate::options::{AxisAnchor, LabelAnchor, ScaleType, TickFormat, Ticks};
    pub use crate::plot::{Interaction, LegendPosition};
    pub use crate::raster::{ImageRendering, Interpolate};
    pub use crate::render::stack::{NormalizeBasis, Offset, StackAnchor, StackOrder};
    pub use crate::retained::RetainedPlot;
    pub use crate::style::Symbol;
    pub use crate::table::Dataset;
    pub use crate::theme::PlotTheme;
    pub use crate::transform::{
        Anchor, DodgeAnchor, GroupReducer, Mapper, Reducer, Selector, StackOffset, Thresholds,
        WindowReducer,
    };
    pub use crate::value::Value;
    pub use crate::{PlotImage, image_from_rgba};
}

// Primary Rust-idiomatic API at the crate root.
pub use api::*;

// Supporting enums, geometry, theming, and engine types.
pub use frame::{FrameOptions, ScaleKind};
pub use geo::{GeoProjection, Geometry, Topology};
pub use hierarchy::{TreeLayout, TreeSort, TreeSpec};
pub use mark::{
    BlendMode, Curve, FrameAnchor, Interval, LineAnchor, Marker, PointerConfig, PointerMode,
    ShiftInterval, Sweep, TextAnchor, TipOption, VectorAnchor,
};
pub use nsh_core::prelude::{Bounds, Hsla, Point, Points, Rgba, SharedString, Size};
pub use options::{
    AxisAnchor, LabelAnchor, ScaleOptions, ScaleTransform, ScaleType, TickFormat, Ticks,
};
pub use plot::element::PointerMatch;
pub use plot::{Interaction, LegendPosition, PlotTitle};
pub use projection::{Equirectangular, Mercator, Projection, centroid, geojson_rings};
pub use raster::{ImageRendering, Interpolate};
pub use render::stack::{NormalizeBasis, Offset, StackAnchor, StackOrder};
pub use retained::RetainedPlot;
pub use scale::{
    BandScale, ColorRange, ContinuousScale, OrdinalScale, PointScale, PositionScale,
};
pub use style::{ColorChannel, NumberChannel, Symbol};
pub use table::{Channel, Dataset, IntoChannel, Table};
pub use theme::PlotTheme;
pub use transform::{
    Anchor, DodgeAnchor, GroupReducer, Mapper, Reducer, Selector, StackOffset, StackedPoint,
    StackedSeries, Thresholds, WindowReducer,
};
pub use value::{PlotKind, Value};

/// An image ready for an `Image` or `Raster` mark: its intrinsic pixel
/// dimensions and the URI (`data:image/png;base64,...`, `asset:/...`, or URL)
/// that NSH's native Canvas `draw_image` replays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlotImage {
    pub width: u32,
    pub height: u32,
    pub uri: SharedString,
}

impl PlotImage {
    /// Wrap an existing image URI (`asset:/...`, `data:...`, or URL) with its
    /// intrinsic pixel dimensions.
    pub fn from_uri(width: u32, height: u32, uri: impl Into<SharedString>) -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self {
            width,
            height,
            uri: uri.into(),
        })
    }
}

/// Build a [`PlotImage`] from tightly-packed RGBA pixels, for an `Image` or
/// `Raster` mark.
///
/// `rgba` is `height` rows of `width` RGBA pixels (`width * height * 4` bytes).
/// It is PNG-encoded once into a `data:image/png;base64,...` URI so NSH's
/// native canvas image cache decodes and blits it at native speed.
pub fn image_from_rgba(width: u32, height: u32, rgba: Vec<u8>) -> std::sync::Arc<PlotImage> {
    assert_eq!(
        rgba.len(),
        width as usize * height as usize * 4,
        "RGBA bytes must match width * height * 4"
    );
    let mut png = Vec::new();
    {
        use image::ImageEncoder;
        let encoder = image::codecs::png::PngEncoder::new_with_quality(
            &mut png,
            image::codecs::png::CompressionType::Fast,
            image::codecs::png::FilterType::NoFilter,
        );
        encoder
            .write_image(&rgba, width, height, image::ExtendedColorType::Rgba8)
            .expect("failed to encode RGBA image as PNG");
    }
    let mut uri = String::with_capacity(22 + (png.len() * 4).div_ceil(3));
    uri.push_str("data:image/png;base64,");
    encode_base64(&png, &mut uri);
    std::sync::Arc::new(PlotImage {
        width,
        height,
        uri: SharedString::from(uri),
    })
}

fn encode_base64(bytes: &[u8], out: &mut String) {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut i = 0;
    while i + 3 <= bytes.len() {
        let n = (u32::from(bytes[i]) << 16)
            | (u32::from(bytes[i + 1]) << 8)
            | u32::from(bytes[i + 2]);
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(TABLE[((n >> 6) & 63) as usize] as char);
        out.push(TABLE[(n & 63) as usize] as char);
        i += 3;
    }
    match bytes.len() - i {
        1 => {
            let n = u32::from(bytes[i]) << 16;
            out.push(TABLE[((n >> 18) & 63) as usize] as char);
            out.push(TABLE[((n >> 12) & 63) as usize] as char);
            out.push('=');
            out.push('=');
        }
        2 => {
            let n = (u32::from(bytes[i]) << 16) | (u32::from(bytes[i + 1]) << 8);
            out.push(TABLE[((n >> 18) & 63) as usize] as char);
            out.push(TABLE[((n >> 12) & 63) as usize] as char);
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
            out.push('=');
        }
        _ => {}
    }
}
