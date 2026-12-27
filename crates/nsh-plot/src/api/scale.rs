//! Strongly-typed scale, axis, and legend builders:
//! [`Axis`], [`ColorScale`], [`NumericScale`], [`SymbolScale`], [`FacetAxis`], and [`Legend`].

use std::ops::{Range, RangeInclusive};

use nsh_core::prelude::SharedString;

use crate::api::color::{Color, Scheme};
use crate::api::data::IntoValue;
use crate::mark::Interval;
use crate::options::{AxisAnchor, LabelAnchor, ScaleOptions, ScaleTransform, ScaleType, TickFormat, Ticks};
use crate::plot::LegendPosition;
use crate::table::IntoSharedString;
use crate::value::Value;

/// An explicit scale domain (continuous `[min, max]` or discrete ordered values).
#[derive(Clone, Debug, Default)]
pub struct Domain(pub Vec<Value>);

impl<V: IntoValue> FromIterator<V> for Domain {
    fn from_iter<T: IntoIterator<Item = V>>(iter: T) -> Self {
        Self(iter.into_iter().map(IntoValue::into_value).collect())
    }
}

/// Anything convertible into a scale domain:
/// - Rust ranges: `0.0..=100.0`, `100.0..=0.0`, `d1..=d2`
/// - Arrays / slices / vectors: `["A", "B", "C"]`, `[false, true]`, `vec`
/// - [`Domain`] (built from any iterator via `.collect::<Domain>()`)
pub trait IntoDomain {
    fn into_domain(self) -> Vec<Value>;
}

impl IntoDomain for Domain {
    fn into_domain(self) -> Vec<Value> {
        self.0
    }
}

impl<V: IntoValue> IntoDomain for RangeInclusive<V> {
    fn into_domain(self) -> Vec<Value> {
        let (lo, hi) = self.into_inner();
        vec![lo.into_value(), hi.into_value()]
    }
}

impl<V: IntoValue> IntoDomain for Range<V> {
    fn into_domain(self) -> Vec<Value> {
        vec![self.start.into_value(), self.end.into_value()]
    }
}

impl<V: IntoValue, const N: usize> IntoDomain for [V; N] {
    fn into_domain(self) -> Vec<Value> {
        self.into_iter().map(IntoValue::into_value).collect()
    }
}

impl<V: Clone + IntoValue> IntoDomain for &[V] {
    fn into_domain(self) -> Vec<Value> {
        self.iter().cloned().map(IntoValue::into_value).collect()
    }
}

impl<V: IntoValue> IntoDomain for Vec<V> {
    fn into_domain(self) -> Vec<Value> {
        self.into_iter().map(IntoValue::into_value).collect()
    }
}

/// Anything convertible into a numeric output range (`0.0..=12.0`, `[0.0, 12.0]`, `Vec<f64>`).
pub trait IntoRange {
    fn into_range(self) -> Vec<f64>;
}

impl IntoRange for RangeInclusive<f64> {
    fn into_range(self) -> Vec<f64> {
        let (lo, hi) = self.into_inner();
        vec![lo, hi]
    }
}

impl IntoRange for Range<f64> {
    fn into_range(self) -> Vec<f64> {
        vec![self.start, self.end]
    }
}

impl IntoRange for RangeInclusive<f32> {
    fn into_range(self) -> Vec<f64> {
        let (lo, hi) = self.into_inner();
        vec![lo as f64, hi as f64]
    }
}

impl IntoRange for Range<f32> {
    fn into_range(self) -> Vec<f64> {
        vec![self.start as f64, self.end as f64]
    }
}

impl<const N: usize> IntoRange for [f64; N] {
    fn into_range(self) -> Vec<f64> {
        self.into_iter().collect()
    }
}

impl<const N: usize> IntoRange for [f32; N] {
    fn into_range(self) -> Vec<f64> {
        self.into_iter().map(|v| v as f64).collect()
    }
}

impl IntoRange for Vec<f64> {
    fn into_range(self) -> Vec<f64> {
        self
    }
}

impl IntoRange for &[f64] {
    fn into_range(self) -> Vec<f64> {
        self.to_vec()
    }
}

/// Legend placement and styling configuration.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Legend {
    pub position: LegendPosition,
    pub title: Option<SharedString>,
    pub swatch_size: Option<f32>,
    pub columns: Option<usize>,
}

impl Legend {
    pub const fn none() -> Self {
        Self {
            position: LegendPosition::None,
            title: None,
            swatch_size: None,
            columns: None,
        }
    }

    pub const fn top() -> Self {
        Self {
            position: LegendPosition::Top,
            title: None,
            swatch_size: None,
            columns: None,
        }
    }

    pub const fn bottom() -> Self {
        Self {
            position: LegendPosition::Bottom,
            title: None,
            swatch_size: None,
            columns: None,
        }
    }

    pub const fn left() -> Self {
        Self {
            position: LegendPosition::Left,
            title: None,
            swatch_size: None,
            columns: None,
        }
    }

    pub const fn right() -> Self {
        Self {
            position: LegendPosition::Right,
            title: None,
            swatch_size: None,
            columns: None,
        }
    }

    /// Heading above the legend entries.
    pub fn title(mut self, title: impl IntoSharedString) -> Self {
        self.title = Some(title.into_shared());
        self
    }

    /// Swatch side length in pixels.
    pub fn swatch_size(mut self, size: f32) -> Self {
        self.swatch_size = Some(size.max(2.0));
        self
    }

    /// Wrap legend entries into a fixed number of columns.
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = Some(columns.max(1));
        self
    }
}

impl From<LegendPosition> for Legend {
    fn from(position: LegendPosition) -> Self {
        Self {
            position,
            ..Self::default()
        }
    }
}

/// Position axis & scale configuration (for `x`, `y`, `fx`, `fy`).
#[derive(Clone, Debug, Default)]
pub struct Axis {
    pub(crate) opts: ScaleOptions,
}

impl Axis {
    /// Default axis (scale type inferred automatically from the data).
    pub fn new() -> Self {
        Self::default()
    }

    /// Explicit linear quantitative scale.
    pub fn linear() -> Self {
        Self::typed(ScaleType::Linear)
    }

    /// Logarithmic quantitative scale (base 10 by default; adjust with [`Axis::base`]).
    pub fn log() -> Self {
        Self::typed(ScaleType::Log)
    }

    /// Symmetric logarithmic scale (handles zero and negatives; adjust with [`Axis::constant`]).
    pub fn symlog() -> Self {
        Self::typed(ScaleType::Symlog)
    }

    /// Square-root quantitative scale.
    pub fn sqrt() -> Self {
        Self::typed(ScaleType::Sqrt)
    }

    /// Power scale with the given exponent (`v^exponent`).
    pub fn pow(exponent: f64) -> Self {
        let mut axis = Self::typed(ScaleType::Pow);
        axis.opts.exponent = Some(exponent);
        axis
    }

    /// Calendar / UTC timestamp scale.
    pub fn utc() -> Self {
        Self::typed(ScaleType::Utc)
    }

    /// Discrete band scale (for bars and heatmap cells).
    pub fn band() -> Self {
        Self::typed(ScaleType::Band)
    }

    /// Discrete point scale.
    pub fn point() -> Self {
        Self::typed(ScaleType::Point)
    }

    /// Identity scale (channel values are already visual coordinates).
    pub fn identity() -> Self {
        Self::typed(ScaleType::Identity)
    }

    /// Explicit [`ScaleType`].
    pub fn typed(kind: ScaleType) -> Self {
        Self {
            opts: ScaleOptions {
                r#type: Some(kind),
                ..Default::default()
            },
        }
    }

    /// Pin the scale domain (e.g. `0.0..=100.0`, `d1..=d2`, or `["A", "B", "C"]`).
    pub fn domain(mut self, domain: impl IntoDomain) -> Self {
        self.opts.domain = Some(domain.into_domain());
        self
    }

    /// Pin the scale domain from any iterator of values.
    pub fn domain_iter<V: IntoValue>(mut self, iter: impl IntoIterator<Item = V>) -> Self {
        self.opts.domain = Some(iter.into_iter().map(IntoValue::into_value).collect());
        self
    }

    /// Explicit pixel output range.
    pub fn range(mut self, range: impl IntoRange) -> Self {
        self.opts.range = Some(range.into_range());
        self
    }

    /// Axis label text.
    pub fn label(mut self, label: impl IntoSharedString) -> Self {
        self.opts.label = Some(Some(label.into_shared()));
        self
    }

    /// Hide the axis label completely.
    pub fn no_label(mut self) -> Self {
        self.opts.label = Some(None);
        self
    }

    pub fn label_anchor(mut self, anchor: LabelAnchor) -> Self {
        self.opts.label_anchor = Some(anchor);
        self
    }

    pub fn label_offset(mut self, offset: f32) -> Self {
        self.opts.label_offset = Some(offset);
        self
    }

    pub fn label_arrow(mut self, arrow: bool) -> Self {
        self.opts.label_arrow = Some(arrow);
        self
    }

    /// Show or hide grid lines for this axis.
    pub fn grid(mut self, show: bool) -> Self {
        self.opts.grid = Some(show);
        self
    }

    /// Place the axis on a specific side (or both sides).
    pub fn anchor(mut self, anchor: AxisAnchor) -> Self {
        self.opts.axis = Some(Some(anchor));
        self
    }

    /// Hide this axis completely.
    pub fn hidden(mut self) -> Self {
        self.opts.axis = Some(None);
        self
    }

    /// Approximate tick count.
    pub fn ticks(mut self, count: usize) -> Self {
        self.opts.ticks = Some(Ticks::Count(count));
        self
    }

    /// Explicit tick specification ([`Ticks::Count`], [`Ticks::Values`], [`Ticks::Interval`]).
    pub fn ticks_spec(mut self, ticks: Ticks) -> Self {
        self.opts.ticks = Some(ticks);
        self
    }

    /// Explicit tick values.
    pub fn tick_values<V: IntoValue>(mut self, values: impl IntoIterator<Item = V>) -> Self {
        self.opts.ticks = Some(Ticks::Values(
            values.into_iter().map(IntoValue::into_value).collect(),
        ));
        self
    }

    /// Place ticks at every step of `interval`.
    pub fn tick_interval(mut self, interval: impl Into<Interval>) -> Self {
        self.opts.ticks = Some(Ticks::Interval(interval.into()));
        self
    }

    /// Tick label format: a d3-format / d3-time-format specifier (`"+f"`, `"%Y"`) or closure.
    pub fn tick_format(mut self, format: impl Into<TickFormat>) -> Self {
        self.opts.tick_format = Some(format.into());
        self
    }

    pub fn tick_size(mut self, size: f32) -> Self {
        self.opts.tick_size = Some(size);
        self
    }

    pub fn tick_padding(mut self, padding: f32) -> Self {
        self.opts.tick_padding = Some(padding);
        self
    }

    pub fn tick_rotate(mut self, degrees: f32) -> Self {
        self.opts.tick_rotate = Some(degrees);
        self
    }

    /// Draw the axis spine line.
    pub fn line(mut self, show: bool) -> Self {
        self.opts.line = Some(show);
        self
    }

    /// Round domain endpoints to nice numbers.
    pub fn nice(mut self, nice: bool) -> Self {
        self.opts.nice = Some(nice);
        self
    }

    /// Include zero in the numeric domain.
    pub fn zero(mut self, zero: bool) -> Self {
        self.opts.zero = Some(zero);
        self
    }

    /// Clamp values outside the domain to the plot edges.
    pub fn clamp(mut self, clamp: bool) -> Self {
        self.opts.clamp = Some(clamp);
        self
    }

    /// Reverse the direction of this axis.
    pub fn reverse(mut self, reverse: bool) -> Self {
        self.opts.reverse = Some(reverse);
        self
    }

    /// Format values as percentages (`0.25` → `25%`, scaling values by 100).
    pub fn percent(mut self, percent: bool) -> Self {
        self.opts.percent = Some(percent);
        self
    }

    /// Inset both ends of this axis in pixels.
    pub fn inset(mut self, px: f32) -> Self {
        self.opts.inset = Some(px);
        self
    }

    pub fn inset_start(mut self, px: f32) -> Self {
        self.opts.inset_start = Some(px);
        self
    }

    pub fn inset_end(mut self, px: f32) -> Self {
        self.opts.inset_end = Some(px);
        self
    }

    /// Inner and outer padding for discrete band/point scales.
    pub fn padding(mut self, padding: f32) -> Self {
        self.opts.padding = Some(padding);
        self
    }

    pub fn padding_inner(mut self, padding: f32) -> Self {
        self.opts.padding_inner = Some(padding);
        self
    }

    pub fn padding_outer(mut self, padding: f32) -> Self {
        self.opts.padding_outer = Some(padding);
        self
    }

    pub fn align(mut self, align: f32) -> Self {
        self.opts.align = Some(align);
        self
    }

    pub fn round(mut self, round: bool) -> Self {
        self.opts.round = Some(round);
        self
    }

    /// Log base (for [`Axis::log`]).
    pub fn base(mut self, base: f64) -> Self {
        self.opts.base = Some(base);
        self
    }

    /// Power exponent (for [`Axis::pow`]).
    pub fn exponent(mut self, exponent: f64) -> Self {
        self.opts.exponent = Some(exponent);
        self
    }

    /// Linear-threshold constant (for [`Axis::symlog`]).
    pub fn constant(mut self, constant: f64) -> Self {
        self.opts.constant = Some(constant);
        self
    }

    /// Regular ordinal interval (so missing days/years still reserve bands).
    pub fn interval(mut self, interval: impl Into<Interval>) -> Self {
        self.opts.interval = Some(interval.into());
        self
    }

    /// Transform numeric channel values before computing the domain and ticks.
    pub fn transform(mut self, f: impl Fn(f64) -> f64 + 'static) -> Self {
        self.opts.transform = Some(ScaleTransform::new(f));
        self
    }

    pub(crate) fn into_options(self) -> ScaleOptions {
        self.opts
    }
}

/// Facet axis configuration (alias of [`Axis`] for `fx` / `fy`).
pub type FacetAxis = Axis;

/// Color scale configuration (`color_scale(...)`).
#[derive(Clone, Debug, Default)]
pub struct ColorScale {
    pub(crate) opts: ScaleOptions,
    pub(crate) legend: Option<Legend>,
}

impl ColorScale {
    /// Default color scale (inferred from the bound data).
    pub fn new() -> Self {
        Self::default()
    }

    /// Linear continuous color scale.
    pub fn linear() -> Self {
        Self::typed(ScaleType::Linear)
    }

    /// Logarithmic continuous color scale.
    pub fn log() -> Self {
        Self::typed(ScaleType::Log)
    }

    /// Square-root continuous color scale.
    pub fn sqrt() -> Self {
        Self::typed(ScaleType::Sqrt)
    }

    /// Symmetric log continuous color scale.
    pub fn symlog() -> Self {
        Self::typed(ScaleType::Symlog)
    }

    /// Power continuous color scale.
    pub fn pow(exponent: f64) -> Self {
        let mut s = Self::typed(ScaleType::Pow);
        s.opts.exponent = Some(exponent);
        s
    }

    /// Sequential continuous color scale using a built-in [`Scheme`].
    pub fn sequential(scheme: Scheme) -> Self {
        Self::new().scheme(scheme)
    }

    /// Diverging continuous color scale centered on a pivot (0.0 by default).
    pub fn diverging(scheme: Scheme) -> Self {
        Self::typed(ScaleType::Diverging).scheme(scheme)
    }

    /// Categorical color scale using a built-in [`Scheme`].
    pub fn categorical(scheme: Scheme) -> Self {
        Self::typed(ScaleType::Categorical).scheme(scheme)
    }

    /// Ordinal color scale.
    pub fn ordinal(scheme: Scheme) -> Self {
        Self::typed(ScaleType::Ordinal).scheme(scheme)
    }

    /// Cyclical continuous color scale wrapping around the domain.
    pub fn cyclical(scheme: Scheme) -> Self {
        Self::typed(ScaleType::Cyclical).scheme(scheme)
    }

    /// Threshold color scale split at explicit domain cutpoints.
    pub fn threshold(thresholds: impl IntoDomain) -> Self {
        Self::typed(ScaleType::Threshold).domain(thresholds)
    }

    /// Quantize color scale split into `n` equal-width buckets.
    pub fn quantize(n: usize) -> Self {
        let mut s = Self::typed(ScaleType::Quantize);
        s.opts.n = Some(n);
        s
    }

    /// Quantile color scale split into `n` equal-count buckets.
    pub fn quantile(n: usize) -> Self {
        let mut s = Self::typed(ScaleType::Quantile);
        s.opts.n = Some(n);
        s
    }

    /// Multi-stop piecewise linear color scale.
    pub fn piecewise() -> Self {
        Self::typed(ScaleType::Piecewise)
    }

    /// Identity color scale (channel values are already literal colors).
    pub fn identity() -> Self {
        Self::typed(ScaleType::Identity)
    }

    pub fn typed(kind: ScaleType) -> Self {
        Self {
            opts: ScaleOptions {
                r#type: Some(kind),
                ..Default::default()
            },
            legend: None,
        }
    }

    pub fn scheme(mut self, scheme: Scheme) -> Self {
        self.opts.scheme = Some(SharedString::new_static(scheme.as_str()));
        self
    }

    /// Explicit color range stops / palette.
    pub fn colors(mut self, colors: impl IntoIterator<Item = Color>) -> Self {
        self.opts.colors = Some(colors.into_iter().map(Color::to_scale_hsla).collect());
        self
    }

    pub fn domain(mut self, domain: impl IntoDomain) -> Self {
        self.opts.domain = Some(domain.into_domain());
        self
    }

    pub fn domain_iter<V: IntoValue>(mut self, iter: impl IntoIterator<Item = V>) -> Self {
        self.opts.domain = Some(iter.into_iter().map(IntoValue::into_value).collect());
        self
    }

    pub fn label(mut self, label: impl IntoSharedString) -> Self {
        self.opts.label = Some(Some(label.into_shared()));
        self
    }

    pub fn no_label(mut self) -> Self {
        self.opts.label = Some(None);
        self
    }

    /// Center value for a diverging scale.
    pub fn pivot(mut self, pivot: f64) -> Self {
        self.opts.pivot = Some(pivot);
        self
    }

    /// Number of steps for quantize/quantile scales.
    pub fn steps(mut self, n: usize) -> Self {
        self.opts.n = Some(n);
        self
    }

    pub fn zero(mut self, zero: bool) -> Self {
        self.opts.zero = Some(zero);
        self
    }

    pub fn nice(mut self, nice: bool) -> Self {
        self.opts.nice = Some(nice);
        self
    }

    pub fn clamp(mut self, clamp: bool) -> Self {
        self.opts.clamp = Some(clamp);
        self
    }

    pub fn reverse(mut self, reverse: bool) -> Self {
        self.opts.reverse = Some(reverse);
        self
    }

    pub fn percent(mut self, percent: bool) -> Self {
        self.opts.percent = Some(percent);
        self
    }

    pub fn base(mut self, base: f64) -> Self {
        self.opts.base = Some(base);
        self
    }

    pub fn exponent(mut self, exponent: f64) -> Self {
        self.opts.exponent = Some(exponent);
        self
    }

    pub fn constant(mut self, constant: f64) -> Self {
        self.opts.constant = Some(constant);
        self
    }

    pub fn ticks(mut self, count: usize) -> Self {
        self.opts.ticks = Some(Ticks::Count(count));
        self
    }

    pub fn tick_format(mut self, format: impl Into<TickFormat>) -> Self {
        self.opts.tick_format = Some(format.into());
        self
    }

    /// Color used for missing or out-of-domain values.
    pub fn unknown(mut self, color: Color) -> Self {
        self.opts.unknown = color.to_hsla();
        self
    }

    /// Transform numeric values before color mapping.
    pub fn transform(mut self, f: impl Fn(f64) -> f64 + 'static) -> Self {
        self.opts.transform = Some(ScaleTransform::new(f));
        self
    }

    /// Show a color legend (top by default, or pass a [`Legend`] / [`LegendPosition`]).
    pub fn legend(mut self, show: bool) -> Self {
        self.opts.legend = Some(show);
        self
    }

    /// Place and configure the color legend explicitly.
    pub fn legend_with(mut self, legend: Legend) -> Self {
        self.opts.legend = Some(legend.position != LegendPosition::None);
        self.legend = Some(legend);
        self
    }
}

/// Quantitative non-position scale (for `radius_scale`, `opacity_scale`, `length_scale`).
#[derive(Clone, Debug, Default)]
pub struct NumericScale {
    pub(crate) opts: ScaleOptions,
}

impl NumericScale {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn linear() -> Self {
        Self::typed(ScaleType::Linear)
    }

    pub fn sqrt() -> Self {
        Self::typed(ScaleType::Sqrt)
    }

    pub fn log() -> Self {
        Self::typed(ScaleType::Log)
    }

    pub fn pow(exponent: f64) -> Self {
        let mut s = Self::typed(ScaleType::Pow);
        s.opts.exponent = Some(exponent);
        s
    }

    pub fn identity() -> Self {
        Self::typed(ScaleType::Identity)
    }

    pub fn typed(kind: ScaleType) -> Self {
        Self {
            opts: ScaleOptions {
                r#type: Some(kind),
                ..Default::default()
            },
        }
    }

    pub fn domain(mut self, domain: impl IntoDomain) -> Self {
        self.opts.domain = Some(domain.into_domain());
        self
    }

    pub fn range(mut self, range: impl IntoRange) -> Self {
        self.opts.range = Some(range.into_range());
        self
    }

    pub fn zero(mut self, zero: bool) -> Self {
        self.opts.zero = Some(zero);
        self
    }

    pub fn clamp(mut self, clamp: bool) -> Self {
        self.opts.clamp = Some(clamp);
        self
    }

    pub fn reverse(mut self, reverse: bool) -> Self {
        self.opts.reverse = Some(reverse);
        self
    }

    pub fn percent(mut self, percent: bool) -> Self {
        self.opts.percent = Some(percent);
        self
    }

    pub fn label(mut self, label: impl IntoSharedString) -> Self {
        self.opts.label = Some(Some(label.into_shared()));
        self
    }

    pub fn transform(mut self, f: impl Fn(f64) -> f64 + 'static) -> Self {
        self.opts.transform = Some(ScaleTransform::new(f));
        self
    }

    pub(crate) fn into_options(self) -> ScaleOptions {
        self.opts
    }
}

/// Symbol scale configuration (`symbol_scale(...)`).
#[derive(Clone, Debug, Default)]
pub struct SymbolScale {
    pub(crate) opts: ScaleOptions,
}

impl SymbolScale {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn domain(mut self, domain: impl IntoDomain) -> Self {
        self.opts.domain = Some(domain.into_domain());
        self
    }

    pub fn legend(mut self, show: bool) -> Self {
        self.opts.legend = Some(show);
        self
    }

    pub fn label(mut self, label: impl IntoSharedString) -> Self {
        self.opts.label = Some(Some(label.into_shared()));
        self
    }

    pub(crate) fn into_options(self) -> ScaleOptions {
        self.opts
    }
}

impl ScaleTransform {
    /// Wrap a numeric mapping closure in a [`ScaleTransform`].
    pub fn new(f: impl Fn(f64) -> f64 + 'static) -> Self {
        // Delegate to `ScaleOptions::transform` constructor to keep inner field private.
        ScaleOptions::default()
            .transform(f)
            .transform
            .expect("transform set")
    }
}
