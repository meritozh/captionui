//! Statistical and distribution marks: [`Histogram`], [`BoxPlot`], [`Violin`],
//! [`Density`], [`Hexbin`], [`Hexgrid`], [`LinearRegression`], [`Bollinger`], and [`Difference`].

use crate::api::color::Color;
use crate::api::data::{Accessor, DataRef, IntoDataRef, IntoValue, Row};
use crate::api::layers::{Layer, LayerCore, impl_data_layer};
use crate::api::transform::{Bin, Cumulative, Normalize, Reduce, Transform};
use crate::mark::{Curve, Mark, MarkKind};
use crate::render::stack::NormalizeBasis;
use crate::table::IntoSharedString;
use crate::transform::Thresholds;

// ---------------------------------------------------------------------------
// Histogram
// ---------------------------------------------------------------------------

/// First-class histogram layer (auto-binned counts or proportions).
pub struct Histogram<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Histogram);

impl Histogram<'static, Row> {
    /// Vertical histogram over a plain slice/iterator of numeric values (e.g. `&[f64]`).
    pub fn from_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        let mut core = LayerCore::new(
            MarkKind::RectY,
            DataRef::Dataset(
                crate::table::Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                crate::table::Dataset::rows,
            ),
        );
        core.mat.x = Some(Accessor::ValueIdentity);
        Bin::auto().y(Reduce::Count).apply(&mut core.mark);
        Self { core }
    }
}

impl<'a, T> Histogram<'a, T> {
    /// Vertical histogram binning `x` values into counts along `y`.
    pub fn new<X: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::RectY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        Bin::auto().y(Reduce::Count).apply(&mut core.mark);
        Self { core }
    }

    /// Horizontal histogram binning `y` values into counts along `x`.
    pub fn horizontal<Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::RectX, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(y));
        Bin::auto().x(Reduce::Count).apply(&mut core.mark);
        Self { core }
    }

    pub fn thresholds(mut self, thresholds: Thresholds) -> Self {
        self.core
            .mark
            .bin
            .get_or_insert_with(Default::default)
            .thresholds = thresholds;
        self
    }

    /// Set the bin reducer for the bar height/length (`Reduce::Count`, `Reduce::Proportion`, …).
    pub fn reduce(mut self, reducer: Reduce) -> Self {
        let out_name = if self.core.mark.kind == MarkKind::RectX {
            "x"
        } else {
            "y"
        };
        let bin = self.core.mark.bin.get_or_insert_with(Default::default);
        bin.outputs.clear();
        bin.outputs
            .push(crate::mark::GroupOutput::new(out_name, reducer));
        self
    }

    pub fn cumulative(mut self, direction: Cumulative) -> Self {
        let bin = self.core.mark.bin.get_or_insert_with(Default::default);
        bin.cumulative = match direction {
            Cumulative::Forward => 1,
            Cumulative::Reverse => -1,
        };
        self
    }

    pub fn keep_empty(mut self) -> Self {
        self.core
            .mark
            .bin
            .get_or_insert_with(Default::default)
            .keep_empty = true;
        self
    }

    pub fn normalize(mut self, basis: NormalizeBasis) -> Self {
        let axis_norm = if self.core.mark.kind == MarkKind::RectX {
            Normalize::x(basis)
        } else {
            Normalize::y(basis)
        };
        axis_norm.apply(&mut self.core.mark);
        self
    }

    pub fn corner_radius(mut self, radius: f32) -> Self {
        self.core.mark.style.corner_radius = radius;
        self
    }

    pub fn inset(mut self, px: f32) -> Self {
        self.core.mark.style.inset = Some(px);
        self
    }
}

impl<'a> Histogram<'a, Row> {
    pub fn col(data: impl IntoDataRef<'a, Item = Row>, x: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::RectY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        Bin::auto().y(Reduce::Count).apply(&mut core.mark);
        Self { core }
    }

    pub fn horizontal_col(data: impl IntoDataRef<'a, Item = Row>, y: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::RectX, data.into_data_ref());
        core.mat.y = Some(Accessor::column(y));
        Bin::auto().x(Reduce::Count).apply(&mut core.mark);
        Self { core }
    }
}

// ---------------------------------------------------------------------------
// BoxPlot
// ---------------------------------------------------------------------------

/// Box-and-whisker summary mark (`BoxPlot::vertical`, `BoxPlot::horizontal`).
pub struct BoxPlot<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(BoxPlot);

impl BoxPlot<'static, Row> {
    /// Single horizontal box plot over plain numeric values.
    pub fn horizontal_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::BoxX,
                DataRef::Dataset(
                    crate::table::Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    crate::table::Dataset::rows,
                ),
            ),
        }
    }

    /// Single vertical box plot over plain numeric values.
    pub fn vertical_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::BoxY,
                DataRef::Dataset(
                    crate::table::Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    crate::table::Dataset::rows,
                ),
            ),
        }
    }
}

impl<'a, T> BoxPlot<'a, T> {
    /// Vertical box plots (categories on `x`, distribution on `y`).
    pub fn vertical<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BoxY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Single vertical box plot of `y`.
    pub fn vertical_single<Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BoxY, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Horizontal box plots (distribution on `x`, categories on `y`).
    pub fn horizontal<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BoxX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Single horizontal box plot of `x`.
    pub fn horizontal_single<X: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BoxX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        Self { core }
    }

    /// Outlier dot radius in pixels.
    pub fn radius(mut self, px: f32) -> Self {
        self.core.mat.r = Some(crate::api::data::NumberBinding::Constant(px));
        self
    }
}

impl<'a> BoxPlot<'a, Row> {
    pub fn vertical_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BoxY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn vertical_col(data: impl IntoDataRef<'a, Item = Row>, y: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::BoxY, data.into_data_ref());
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn horizontal_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BoxX, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn horizontal_col(data: impl IntoDataRef<'a, Item = Row>, x: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::BoxX, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        Self { core }
    }
}

// ---------------------------------------------------------------------------
// Violin
// ---------------------------------------------------------------------------

/// Kernel-density violin plot (`Violin::vertical`, `Violin::horizontal`).
pub struct Violin<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Violin);

impl<'a, T> Violin<'a, T> {
    pub fn vertical<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::ViolinY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    pub fn horizontal<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::ViolinX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }
}

impl<'a> Violin<'a, Row> {
    pub fn vertical_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::ViolinY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn horizontal_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::ViolinX, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }
}

// ---------------------------------------------------------------------------
// Density (1D & 2D KDE)
// ---------------------------------------------------------------------------

/// Kernel density estimation mark (`Density::xy` for 2D contours, `Density::x` / `Density::y` for 1D).
pub struct Density<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Density);

impl<'a, T> Density<'a, T> {
    /// 2D kernel density contours of `(x, y)`.
    pub fn xy<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Density, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// 1D kernel density estimate along `x`.
    pub fn x<X: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::DensityX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        Self { core }
    }

    /// 1D kernel density estimate along `y`.
    pub fn y<Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::DensityY, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// KDE Gaussian bandwidth in pixels (default: `20.0`).
    pub fn bandwidth(mut self, pixels: f32) -> Self {
        self.core
            .mark
            .density
            .get_or_insert_with(Default::default)
            .bandwidth = Some(pixels);
        self
    }

    /// Approximate number of density contour thresholds (default: `20`).
    pub fn thresholds(mut self, count: usize) -> Self {
        self.core
            .mark
            .density
            .get_or_insert_with(Default::default)
            .count = Some(count);
        self
    }

    /// Explicit contour threshold values.
    pub fn threshold_values(mut self, values: impl IntoIterator<Item = f64>) -> Self {
        self.core
            .mark
            .density
            .get_or_insert_with(Default::default)
            .values = Some(values.into_iter().collect());
        self
    }

    /// Per-datum observation weight.
    pub fn weight(mut self, weight: impl Fn(&T) -> f64 + 'a) -> Self {
        self.core.mat.density_weight = Some(Box::new(weight));
        self
    }
}

impl<'a> Density<'a, Row> {
    pub fn xy_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Density, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    /// 2D density contour (`MarkKind::Density`) laid along a single `x` column.
    pub fn contour_x_col(data: impl IntoDataRef<'a, Item = Row>, x: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::Density, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        Self { core }
    }

    pub fn x_col(data: impl IntoDataRef<'a, Item = Row>, x: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::DensityX, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        Self { core }
    }

    pub fn y_col(data: impl IntoDataRef<'a, Item = Row>, y: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::DensityY, data.into_data_ref());
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }
}

// ---------------------------------------------------------------------------
// Hexbin & Hexgrid
// ---------------------------------------------------------------------------

/// Hexagonal binning mark (`Hexbin::new`).
pub struct Hexbin<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Hexbin);

impl<'a, T> Hexbin<'a, T> {
    pub fn new<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Hexbin, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    pub fn bin_width(mut self, pixels: f32) -> Self {
        self.core.mark.style.bin_width = pixels;
        let (outputs, _) = self.core.mark.hexbin.take().unwrap_or((Vec::new(), 20.0));
        self.core.mark.hexbin = Some((outputs, pixels));
        self
    }
}

impl<'a> Hexbin<'a, Row> {
    pub fn cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Hexbin, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }
}

/// Static decorative hexagonal underlay grid (`Hexgrid::new`).
pub struct Hexgrid {
    mark: Mark,
}

impl Hexgrid {
    pub fn new() -> Self {
        Self {
            mark: Mark::new(MarkKind::Hexgrid),
        }
    }

    pub fn bin_width(mut self, pixels: f32) -> Self {
        self.mark.style.bin_width = pixels;
        self
    }

    pub fn stroke(mut self, color: impl Into<Color>) -> Self {
        self.mark.channels.stroke = Some(color.into().into_channel());
        self
    }

    pub fn stroke_opacity(mut self, opacity: f32) -> Self {
        self.mark.style.stroke_opacity = opacity;
        self
    }

    pub fn stroke_width(mut self, width: f32) -> Self {
        self.mark.style.stroke_width = width;
        self
    }

    pub fn clip(mut self, clip: bool) -> Self {
        self.mark.style.clip = clip;
        self
    }
}

impl Default for Hexgrid {
    fn default() -> Self {
        Self::new()
    }
}

impl Layer for Hexgrid {
    fn into_mark(self) -> Mark {
        self.mark
    }
}

// ---------------------------------------------------------------------------
// LinearRegression
// ---------------------------------------------------------------------------

/// Ordinary least-squares regression line with optional confidence band.
pub struct LinearRegression<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(LinearRegression);

impl<'a, T> LinearRegression<'a, T> {
    /// Fit `y` as a linear function of `x`.
    pub fn y<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::LinearRegressionY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Fit `x` as a linear function of `y`.
    pub fn x<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::LinearRegressionX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Confidence level (`0.95` by default; `0.0` hides the confidence band).
    pub fn confidence(mut self, level: f32) -> Self {
        self.core.mark.style.ci = level;
        self
    }
}

impl<'a> LinearRegression<'a, Row> {
    pub fn y_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::LinearRegressionY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn x_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::LinearRegressionX, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }
}

// ---------------------------------------------------------------------------
// Bollinger
// ---------------------------------------------------------------------------

/// Moving average with standard-deviation Bollinger bands.
pub struct Bollinger<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Bollinger);

impl Bollinger<'static, Row> {
    /// Vertical Bollinger bands over plain `y` values indexed along `x`.
    pub fn y_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::BollingerY,
                DataRef::Dataset(
                    crate::table::Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    crate::table::Dataset::rows,
                ),
            ),
        }
    }
}

impl<'a, T> Bollinger<'a, T> {
    /// Vertical Bollinger bands over `y` along `x`.
    pub fn y<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BollingerY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Horizontal Bollinger bands over `x` along `y`.
    pub fn x<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BollingerX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Set the rolling window size `n` (default: `20`).
    pub fn window(mut self, n: usize) -> Self {
        self.core.mark.style.window = n;
        self
    }

    /// Set the standard-deviation multiplier `k` (default: `2.0`).
    pub fn std_dev(mut self, k: f32) -> Self {
        self.core.mark.style.k = k;
        self
    }
}

impl<'a> Bollinger<'a, Row> {
    pub fn y_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BollingerY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn x_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BollingerX, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }
}

// ---------------------------------------------------------------------------
// Difference
// ---------------------------------------------------------------------------

/// Two-series difference chart colored by which series leads (`Difference::vertical`, `Difference::horizontal`).
pub struct Difference<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Difference);

impl<'a, T> Difference<'a, T> {
    /// Vertical difference chart between `y1` (comparison) and `y2` (metric) along `x`.
    pub fn vertical<X: IntoValue, Y1: IntoValue, Y2: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y1: impl Fn(&T) -> Y1 + 'a,
        y2: impl Fn(&T) -> Y2 + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::DifferenceY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y1 = Some(Accessor::from_fn(y1));
        core.mat.y2 = Some(Accessor::from_fn(y2));
        Self { core }
    }

    /// Vertical difference chart comparing `y` against a shifted or transformed baseline.
    pub fn vertical_single<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::DifferenceY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Horizontal difference chart between `x1` and `x2` along `y`.
    pub fn horizontal<X1: IntoValue, X2: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x1: impl Fn(&T) -> X1 + 'a,
        x2: impl Fn(&T) -> X2 + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::DifferenceX, data.into_data_ref());
        core.mat.x1 = Some(Accessor::from_fn(x1));
        core.mat.x2 = Some(Accessor::from_fn(x2));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Fill color where the primary series is above the comparison series.
    pub fn positive_fill(mut self, color: impl Into<Color>) -> Self {
        self.core.mark.style.positive_fill = color.into().to_hsla();
        self
    }

    /// Fill color where the primary series is below the comparison series.
    pub fn negative_fill(mut self, color: impl Into<Color>) -> Self {
        self.core.mark.style.negative_fill = color.into().to_hsla();
        self
    }

    pub fn curve(mut self, curve: Curve) -> Self {
        self.core.mark.style.curve = curve;
        self
    }
}

impl<'a> Difference<'a, Row> {
    pub fn vertical_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y1: impl IntoSharedString,
        y2: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::DifferenceY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y1 = Some(Accessor::column(y1));
        core.mat.y2 = Some(Accessor::column(y2));
        Self { core }
    }

    pub fn vertical_single_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::DifferenceY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn horizontal_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x1: impl IntoSharedString,
        x2: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::DifferenceX, data.into_data_ref());
        core.mat.x1 = Some(Accessor::column(x1));
        core.mat.x2 = Some(Accessor::column(x2));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }
}
