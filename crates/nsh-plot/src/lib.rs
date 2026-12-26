//! A Plot-style visualization library for Native Shell (NSH).
//!
//! This crate follows Observable Plot's model: data is a collection of records,
//! marks read *channels* from each record, scales turn channel values into
//! positions and colors, and transforms reshape the data between the two. A
//! chart is a [`Plot`] value built from marks, and a [`Plot`] renders as a
//! high-performance, interactive NSH element backed by native Canvas 2D
//! drawing and reactive hover/tooltip layers.
//!
//! ```ignore
//! use nsh_plot::prelude::*;
//!
//! let data = vec![
//!     Table::empty().with("x", Value::text("a")).with("y", Value::Number(4.)),
//!     Table::empty().with("x", Value::text("b")).with("y", Value::Number(7.)),
//! ];
//!
//! let plot = Plot::new(data)
//!     .dot(|mark| mark.x("x").y("y"));
//! ```
//!
//! The main pieces:
//!
//! - [`Table`] and [`Dataset`] hold the data.
//! - [`Value`] is the scalar a channel reads.
//! - [`Mark`] covers Plot's mark types: dot, line, area, bar, rect, cell, rule,
//!   text, tick, vector, box, violin, hexbin, density, contour, pie, arc,
//!   waffle and link. Its options (`x`, `fill`, `stack_y`, …) are builder
//!   traits, which [`prelude`] brings into scope.
//! - [`transform`] holds Plot's transforms: group, bin, stack, window, sort,
//!   filter, normalize.
//! - [`scale`] holds the scales and color ranges.
//! - [`Plot`] assembles them and renders as an interactive NSH element.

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

/// The mark builder traits and the types and mark constructors most charts
/// name. The builder methods (`x`, `fill`, `stack_y`, …) are trait methods,
/// so a module that builds marks starts with `use nsh_plot::prelude::*`.
pub mod prelude {
    pub use crate::mark::{
        AxisOptions, ChannelOptions, GeoOptions, ImageOptions, MarkOptions, RasterOptions,
        StackOptions, StyleOptions, TextOptions, TransformOptions,
    };
    pub use crate::mark::{Curve, Mark, MarkKind, TypedMark};
    pub use crate::marks::*;
    pub use crate::{
        Channel, ColorChannel, Dataset, GroupReducer, IntoChannel, NumberChannel, Plot, PlotImage,
        Reducer, RetainedPlot, Selector, StackOffset, Table, Thresholds, Value,
    };
}

pub use mark::{
    Axis, BlendMode, GroupConfig, GroupOutput, Interval, MapConfig, MapReducer, MapTarget,
    PointerConfig, PointerMode, SelectConfig, ShiftConfig, ShiftInterval, Sweep, TipOption,
};
pub use scale::{
    BandScale, ColorRange, ColorScale, ContinuousScale, OrdinalScale, PointScale, PositionScale,
    Transform,
};
pub use style::{ColorChannel, NumberChannel, Symbol};
pub use table::{Channel, Dataset, IntoChannel, Table};
pub use transform::{
    Anchor, Bin, Dodge, DodgeAnchor, GroupReducer, Mapper, Reducer, Select, Selector, StackOffset,
    StackedPoint, StackedSeries, Thresholds, WindowReducer,
};
pub use value::{PlotKind, Value};

pub use frame::{FrameOptions, ScaleKind};
pub use geo::{GeoProjection, Geometry, Topology};
pub use hierarchy::{TreeLayout, TreeSort, TreeSpec};
pub use nsh_core::prelude::{Bounds, Hsla, Point, Points, Rgba, SharedString, Size};
pub use options::{
    AxisAnchor, LabelAnchor, ScaleOptions, ScaleTransform, ScaleType, TickFormat, Ticks,
};
pub use plot::{Interaction, LegendPosition, Plot, PlotTitle};
pub use projection::{Equirectangular, Mercator, Projection, centroid, geojson_rings};
pub use render::stack::{NormalizeBasis, Offset, StackAnchor, StackOrder};
pub use retained::RetainedPlot;
pub use plot::element::PointerMatch;
pub use theme::PlotTheme;

/// An image ready for an `image` or `raster` mark: its intrinsic pixel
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

/// Build a [`PlotImage`] from tightly-packed RGBA pixels, for an `image` or
/// `raster` mark.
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