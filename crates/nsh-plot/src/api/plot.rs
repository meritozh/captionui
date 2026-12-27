//! The top-level [`Plot<T>`] builder: unified scales, figure chrome, multi-dataset
//! layer composition (`Plot::new().layer(...)`), and data-bound shorthand
//! (`Plot::from(rows)` with typed `on_hover(&T)` / `on_press(&T)` / `tooltip(&T)`).

use std::rc::Rc;

use nsh_core::canvas::Drawing;
use nsh_core::prelude::{AnyElement, IntoElement, Points as Pixels, Size};

use crate::api::color::Edges;
use crate::api::data::{Data, DataRef, IntoValue, Row};
use crate::api::layers::{Area, Bar, Histogram, Layer, Line, Rule, Scatter};
use crate::api::scale::{Axis, ColorScale, FacetAxis, Legend, NumericScale, SymbolScale};
use crate::geo::GeoProjection;
use crate::plot::{Interaction, Plot as EnginePlot};
use crate::retained::RetainedPlot;
use crate::table::{Dataset, INDEX, IntoSharedString, Table};
use crate::theme::PlotTheme;

/// A data visualization composed from strongly-typed layers, scales, and interactive overlays.
///
/// Use [`Plot::new()`] for multi-dataset charts (where each layer brings its own `&[T]`):
/// ```ignore
/// Plot::new()
///     .title("Stock Price")
///     .y_axis(Axis::log().domain(30.0..=300.0).grid(true))
///     .layer(Rule::y(0.0))
///     .layer(Line::new(&stocks, |d| d.date, |d| d.close).stroke_by(|d| d.ticker))
/// ```
///
/// Or [`Plot::from(rows)`] / [`Plot::with_data(rows)`] for single-dataset shorthand with
/// strongly-typed hover, press, and tooltip callbacks:
/// ```ignore
/// Plot::from(sales)
///     .title("Sales by Region")
///     .y_axis(Axis::linear().zero(true))
///     .bar_y(|d| d.region, |d| d.amount)
///     .on_hover(|sale: Option<&Sale>| { ... })
/// ```
pub struct Plot<T = ()> {
    pub(crate) inner: EnginePlot,
    source: Option<Data<T>>,
    /// Zero-copy dataset handle when `T = Row` and built from a `Dataset`.
    dataset: Option<(Dataset, fn(&Dataset) -> &[T])>,
}

impl Default for Plot<()> {
    fn default() -> Self {
        Self::new()
    }
}

impl Plot<()> {
    /// Create an empty plot whose layers bring their own data.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            inner: EnginePlot::plot(),
            source: None,
            dataset: None,
        }
    }

    /// Automatic chart selection inferred from column shapes (`Plot::auto`).
    pub fn auto(
        data: &Dataset,
        x: Option<&str>,
        y: Option<&str>,
        color: Option<&str>,
    ) -> Self {
        Self {
            inner: EnginePlot::auto(data.rows().iter().cloned(), x, y, color),
            source: None,
            dataset: None,
        }
    }

    /// Automatic chart selection with explicit [`AutoOptions`](crate::auto::AutoOptions).
    pub fn auto_with(data: &Dataset, options: crate::auto::AutoOptions) -> Self {
        Self {
            inner: EnginePlot::auto_with(data.rows().iter().cloned(), options),
            source: None,
            dataset: None,
        }
    }
}

impl<T> Plot<T> {
    /// Bind a shared collection of typed records (`Vec<T>`, `Data<T>`, `Rc<[T]>`, `[T; N]`)
    /// so shorthand mark methods and interaction callbacks receive `&T`.
    #[track_caller]
    pub fn with_data(data: impl Into<Data<T>>) -> Self {
        Self {
            inner: EnginePlot::plot(),
            source: Some(data.into()),
            dataset: None,
        }
    }

    /// Erase the bound datum type `T` to return a plain `Plot` (`Plot<()>`).
    pub fn into_untyped(self) -> Plot<()> {
        Plot {
            inner: self.inner,
            source: None,
            dataset: None,
        }
    }

    /// Access the bound typed records (if constructed via [`Plot::with_data`] / `From`).
    pub fn bound_data(&self) -> Option<&[T]> {
        if let Some(data) = &self.source {
            Some(data.as_slice())
        } else if let Some((ds, project)) = &self.dataset {
            Some(project(ds))
        } else {
            None
        }
    }

    fn bound_data_ref<'b>(&self) -> DataRef<'b, T>
    where
        T: 'b,
    {
        if let Some((ds, project)) = &self.dataset {
            DataRef::Dataset(ds.clone(), *project)
        } else if let Some(data) = &self.source {
            DataRef::Owned(data.clone().into_rc())
        } else {
            DataRef::Empty
        }
    }

    /// Add any typed [`Layer`] (`Scatter`, `Line`, `Area`, `Bar`, `Rect`, `Rule`, `Text`, …).
    pub fn layer(mut self, layer: impl Layer) -> Self {
        self.inner = self.inner.mark(layer.into_mark());
        self
    }

    /// Conditionally add a layer when `layer` is `Some(...)`.
    pub fn layer_opt<L: Layer>(self, layer: Option<L>) -> Self {
        match layer {
            Some(l) => self.layer(l),
            None => self,
        }
    }

    /// Add multiple homogeneous layers from an iterator.
    pub fn layers<L: Layer>(mut self, layers: impl IntoIterator<Item = L>) -> Self {
        for layer in layers {
            self.inner = self.inner.mark(layer.into_mark());
        }
        self
    }

    fn attach_bound_mark(mut self, mut mark: crate::mark::Mark) -> Self {
        if mark.fx.is_none()
            && let Some(fx) = self.inner.facet_x().cloned()
        {
            mark.fx = Some(crate::table::Channel::Field(fx));
        }
        if mark.fy.is_none()
            && let Some(fy) = self.inner.facet_y().cloned()
        {
            mark.fy = Some(crate::table::Channel::Field(fy));
        }
        self.inner = self.inner.mark(mark);
        self
    }

    /// Build a layer from this plot's bound data using a single closure:
    /// `Plot::from(sales).with_layer(|d| Bar::vertical(d, |s| s.region, |s| s.amount).corner_radius(4.0))`.
    pub fn with_layer<'a, L: Layer>(self, build: impl FnOnce(DataRef<'a, T>) -> L) -> Self
    where
        T: 'a,
    {
        let mark = build(self.bound_data_ref()).into_mark();
        self.attach_bound_mark(mark)
    }

    // -----------------------------------------------------------------------
    // Shorthand mark helpers on bound data
    // -----------------------------------------------------------------------

    /// Add a [`Scatter`] layer over this plot's bound data.
    pub fn scatter<'a, X: IntoValue, Y: IntoValue>(
        self,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self
    where
        T: 'a,
    {
        let mark = Scatter::new(self.bound_data_ref(), x, y).into_mark();
        self.attach_bound_mark(mark)
    }

    /// Add a [`Line`] layer over this plot's bound data.
    pub fn line<'a, X: IntoValue, Y: IntoValue>(
        self,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self
    where
        T: 'a,
    {
        let mark = Line::new(self.bound_data_ref(), x, y).into_mark();
        self.attach_bound_mark(mark)
    }

    /// Add a vertical [`Bar`] layer over this plot's bound data.
    pub fn bar_y<'a, X: IntoValue, Y: IntoValue>(
        self,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self
    where
        T: 'a,
    {
        let mark = Bar::vertical(self.bound_data_ref(), x, y).into_mark();
        self.attach_bound_mark(mark)
    }

    /// Add a horizontal [`Bar`] layer over this plot's bound data.
    pub fn bar_x<'a, X: IntoValue, Y: IntoValue>(
        self,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self
    where
        T: 'a,
    {
        let mark = Bar::horizontal(self.bound_data_ref(), x, y).into_mark();
        self.attach_bound_mark(mark)
    }

    /// Add a vertical [`Area`] layer over this plot's bound data.
    pub fn area_y<'a, X: IntoValue, Y: IntoValue>(
        self,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self
    where
        T: 'a,
    {
        let mark = Area::vertical(self.bound_data_ref(), x, y).into_mark();
        self.attach_bound_mark(mark)
    }

    /// Add a [`Histogram`] layer over this plot's bound data.
    pub fn histogram<'a, X: IntoValue>(self, x: impl Fn(&T) -> X + 'a) -> Self
    where
        T: 'a,
    {
        let mark = Histogram::new(self.bound_data_ref(), x).into_mark();
        self.attach_bound_mark(mark)
    }

    /// Add a horizontal reference line at constant `y` (shorthand for `.layer(Rule::y(y))`).
    pub fn rule_y(self, y: impl IntoValue) -> Self {
        self.layer(Rule::y(y))
    }

    /// Add a vertical reference line at constant `x` (shorthand for `.layer(Rule::x(x))`).
    pub fn rule_x(self, x: impl IntoValue) -> Self {
        self.layer(Rule::x(x))
    }

    // -----------------------------------------------------------------------
    // Unified Scales & Axes
    // -----------------------------------------------------------------------

    /// Configure the `x` axis & scale (preserving any prior `inset_left`/`inset_right`
    /// unless overridden on `axis`).
    pub fn x_axis(mut self, axis: Axis) -> Self {
        let mut opts = axis.into_options();
        self.inner = self.inner.x(|prev| {
            if opts.inset_start.is_none() {
                opts.inset_start = prev.inset_start;
            }
            if opts.inset_end.is_none() {
                opts.inset_end = prev.inset_end;
            }
            opts
        });
        self
    }

    /// Configure the `y` axis & scale (preserving any prior `inset_top`/`inset_bottom`
    /// unless overridden on `axis`).
    pub fn y_axis(mut self, axis: Axis) -> Self {
        let mut opts = axis.into_options();
        self.inner = self.inner.y(|prev| {
            if opts.inset_start.is_none() {
                opts.inset_start = prev.inset_start;
            }
            if opts.inset_end.is_none() {
                opts.inset_end = prev.inset_end;
            }
            opts
        });
        self
    }

    /// Configure the horizontal facet (`fx`) axis & scale.
    pub fn fx_axis(mut self, axis: FacetAxis) -> Self {
        let opts = axis.into_options();
        self.inner = self.inner.fx_scale(|_| opts);
        self
    }

    /// Configure the vertical facet (`fy`) axis & scale.
    pub fn fy_axis(mut self, axis: FacetAxis) -> Self {
        let opts = axis.into_options();
        self.inner = self.inner.fy_scale(|_| opts);
        self
    }

    /// Configure the color scale (and optionally its legend).
    pub fn color_scale(mut self, scale: ColorScale) -> Self {
        if let Some(legend) = scale.legend {
            self = self.legend(legend);
        }
        let opts = scale.opts;
        self.inner = self.inner.color(|_| opts);
        self
    }

    /// Configure the dot radius (`r`) scale.
    pub fn radius_scale(mut self, scale: NumericScale) -> Self {
        let opts = scale.into_options();
        self.inner = self.inner.r(|_| opts);
        self
    }

    /// Configure the opacity scale.
    pub fn opacity_scale(mut self, scale: NumericScale) -> Self {
        let opts = scale.into_options();
        self.inner = self.inner.opacity(|_| opts);
        self
    }

    /// Configure the vector/spike length scale.
    pub fn length_scale(mut self, scale: NumericScale) -> Self {
        let opts = scale.into_options();
        self.inner = self.inner.length(|_| opts);
        self
    }

    /// Configure the dot symbol scale.
    pub fn symbol_scale(mut self, scale: SymbolScale) -> Self {
        let opts = scale.into_options();
        self.inner = self.inner.symbol(|_| opts);
        self
    }

    // -----------------------------------------------------------------------
    // Figure Chrome, Layout & Convenience Shortcuts
    // -----------------------------------------------------------------------

    /// Element id (replaces the default `file:line:col` id when rendering sibling plots in a loop).
    pub fn id(mut self, id: impl IntoSharedString) -> Self {
        self.inner = self.inner.id(id);
        self
    }

    pub fn title(mut self, title: impl IntoSharedString) -> Self {
        self.inner = self.inner.title(title);
        self
    }

    pub fn subtitle(mut self, subtitle: impl IntoSharedString) -> Self {
        self.inner = self.inner.subtitle(subtitle);
        self
    }

    pub fn caption(mut self, caption: impl IntoSharedString) -> Self {
        self.inner = self.inner.caption(caption);
        self
    }

    pub fn accessibility_label(mut self, label: impl IntoSharedString) -> Self {
        self.inner = self.inner.accessibility_label(label);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.inner = self.inner.width(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.inner = self.inner.height(height);
        self
    }

    pub fn size(self, width: f32, height: f32) -> Self {
        self.width(width).height(height)
    }

    pub fn aspect_ratio(mut self, ratio: f32) -> Self {
        self.inner = self.inner.aspect_ratio(ratio);
        self
    }

    /// Set figure margins uniformly (`16.0`) or per-side (`Edges::new(t, r, b, l)`).
    pub fn margin(mut self, edges: impl Into<Edges>) -> Self {
        let [t, r, b, l] = edges.into().to_array();
        if let Some(v) = t {
            self.inner = self.inner.margin_top(v);
        }
        if let Some(v) = r {
            self.inner = self.inner.margin_right(v);
        }
        if let Some(v) = b {
            self.inner = self.inner.margin_bottom(v);
        }
        if let Some(v) = l {
            self.inner = self.inner.margin_left(v);
        }
        self
    }

    pub fn margin_top(mut self, px: f32) -> Self {
        self.inner = self.inner.margin_top(px);
        self
    }

    pub fn margin_right(mut self, px: f32) -> Self {
        self.inner = self.inner.margin_right(px);
        self
    }

    pub fn margin_bottom(mut self, px: f32) -> Self {
        self.inner = self.inner.margin_bottom(px);
        self
    }

    pub fn margin_left(mut self, px: f32) -> Self {
        self.inner = self.inner.margin_left(px);
        self
    }

    /// Inset all position scales from the frame edges in pixels.
    pub fn inset(mut self, px: f32) -> Self {
        self.inner = self.inner.inset(px);
        self
    }

    pub fn inset_left(mut self, px: f32) -> Self {
        self.inner = self.inner.inset_left(px);
        self
    }

    pub fn inset_right(mut self, px: f32) -> Self {
        self.inner = self.inner.inset_right(px);
        self
    }

    pub fn inset_top(mut self, px: f32) -> Self {
        self.inner = self.inner.inset_top(px);
        self
    }

    pub fn inset_bottom(mut self, px: f32) -> Self {
        self.inner = self.inner.inset_bottom(px);
        self
    }

    /// Default band inner padding across discrete axes (`0.0..1.0`).
    pub fn padding(mut self, padding: f32) -> Self {
        self.inner = self.inner.padding(padding);
        self
    }

    /// Show or hide default grid lines on both axes.
    pub fn grid(mut self, show: bool) -> Self {
        self.inner = self.inner.grid(show);
        self
    }

    /// Hide every axis and tick line.
    pub fn no_axes(mut self) -> Self {
        self.inner = self.inner.no_axes();
        self
    }

    /// Hide every axis label.
    pub fn no_labels(mut self) -> Self {
        self.inner = self.inner.no_labels();
        self
    }

    /// Shorthand for setting the `x` axis label.
    pub fn x_label(mut self, label: impl IntoSharedString) -> Self {
        self.inner = self.inner.x_label(label);
        self
    }

    /// Shorthand for setting the `y` axis label.
    pub fn y_label(mut self, label: impl IntoSharedString) -> Self {
        self.inner = self.inner.y_label(label);
        self
    }

    /// Configure the figure-level legend placement and styling.
    pub fn legend(mut self, legend: impl Into<Legend>) -> Self {
        let legend = legend.into();
        self.inner = self.inner.legend(legend.position);
        if let Some(title) = legend.title {
            self.inner = self.inner.legend_title(title);
        }
        if let Some(size) = legend.swatch_size {
            self.inner = self.inner.legend_swatch_size(size);
        }
        if let Some(cols) = legend.columns {
            self.inner = self.inner.legend_columns(cols);
        }
        self
    }

    /// Split the figure into columns by a named field on the plot's data.
    pub fn facet_x(mut self, field: impl IntoSharedString) -> Self {
        self.inner = self.inner.fx(field);
        self
    }

    /// Split the figure into rows by a named field on the plot's data.
    pub fn facet_y(mut self, field: impl IntoSharedString) -> Self {
        self.inner = self.inner.fy(field);
        self
    }

    /// Set a geographic projection for `Geo` and projected positional layers.
    pub fn projection(mut self, projection: impl Into<GeoProjection>) -> Self {
        self.inner = self.inner.projection(projection);
        self
    }

    /// Enable or disable entrance appear animation (enabled by default).
    pub fn appear(mut self, appear: bool) -> Self {
        self.inner = self.inner.appear(appear);
        self
    }

    /// Enable or disable the opt-in interactive hover/tooltip overlay.
    pub fn interactive(mut self, enabled: bool) -> Self {
        self.inner = self.inner.interactive(enabled);
        self
    }

    /// Configure the opt-in interactive overlay (`Interaction`).
    pub fn interaction(mut self, interaction: Interaction) -> Self {
        self.inner = self.inner.interaction(interaction);
        self
    }

    /// Provide one reusable element for the opt-in tooltip, updated via `on_hover`.
    pub fn tooltip_content(mut self, make: impl Fn() -> AnyElement + 'static) -> Self {
        self.inner = self.inner.tooltip_content(make);
        self
    }

    /// Subscribe to raw hovered row events (works even on heterogeneous `Plot<()>`).
    pub fn on_hover_row(mut self, callback: impl Fn(Option<&Row>) + 'static) -> Self {
        self.inner = self.inner.on_hover(callback);
        self
    }

    /// Subscribe to raw pressed row events.
    pub fn on_press_row(mut self, callback: impl Fn(&Row) + 'static) -> Self {
        self.inner = self.inner.on_press(callback);
        self
    }

    /// Custom tooltip builder receiving the raw hovered [`Row`].
    pub fn tooltip_row(mut self, formatter: impl Fn(&Row) -> AnyElement + 'static) -> Self {
        self.inner = self.inner.tooltip(formatter);
        self
    }

    // -----------------------------------------------------------------------
    // Retention, Inspection & Rendering
    // -----------------------------------------------------------------------

    /// Wrap this plot in a [`RetainedPlot`] whose static Canvas 2D drawing is
    /// memoized across frames and hover updates.
    pub fn retained(self) -> RetainedPlot {
        self.inner.retained()
    }

    /// Compute the natural height of the figure at `width` pixels.
    pub fn natural_height(&self, width: f32) -> f32 {
        self.inner.natural_height(width)
    }

    pub fn requested_width(&self) -> Option<f32> {
        self.inner.requested_width()
    }

    pub fn requested_height(&self) -> Option<f32> {
        self.inner.requested_height()
    }

    pub fn has_pointer_marks(&self) -> bool {
        self.inner.has_pointer_marks()
    }

    pub fn is_interactive(&self) -> bool {
        self.inner.is_interactive()
    }

    /// Record a Canvas 2D [`Drawing`] for offscreen inspection or testing.
    pub fn render_drawing(
        &mut self,
        size: Size<Pixels>,
        theme: &PlotTheme,
        scale: f32,
    ) -> Drawing {
        self.inner.render_drawing(size, theme, scale)
    }

    /// Deterministic text dump of resolved marks and scales at `width`.
    pub fn debug_dump(&self, width: f32) -> String {
        self.inner.debug_dump(width)
    }

    /// Deterministic text dump of resolved marks, frame, and bounds.
    pub fn debug_dump_frame(&self, bounds: nsh_core::prelude::Bounds<Pixels>) -> String {
        self.inner.debug_dump_frame(bounds)
    }

    /// Access the underlying compiled marks (for inspection and tests).
    pub fn marks(&self) -> &[crate::mark::Mark] {
        self.inner.marks()
    }
}

enum BoundSource<T> {
    Owned(Rc<[T]>),
    Dataset(Dataset, fn(&Dataset) -> &[T]),
}

impl<T> BoundSource<T> {
    fn lookup<'s>(&'s self, row: &Table) -> Option<&'s T> {
        let idx = row.number(INDEX)? as usize;
        match self {
            Self::Owned(rc) => rc.get(idx),
            Self::Dataset(ds, project) => project(ds).get(idx),
        }
    }
}

/// Typed interaction callbacks when `Plot<T>` is bound to a collection of `T`.
impl<T: 'static> Plot<T> {
    fn bound_source(&self) -> Option<BoundSource<T>> {
        if let Some(data) = &self.source {
            Some(BoundSource::Owned(data.clone().into_rc()))
        } else if let Some((ds, project)) = &self.dataset {
            Some(BoundSource::Dataset(ds.clone(), *project))
        } else {
            None
        }
    }

    /// Subscribe to hovered datum changes with a strongly-typed `Option<&T>`.
    pub fn on_hover(mut self, callback: impl Fn(Option<&T>) + 'static) -> Self {
        if let Some(source) = self.bound_source() {
            self.inner = self
                .inner
                .on_hover(move |row| callback(row.and_then(|r| source.lookup(r))));
        }
        self
    }

    /// Subscribe to pressed datum events with a strongly-typed `&T`.
    pub fn on_press(mut self, callback: impl Fn(&T) + 'static) -> Self {
        if let Some(source) = self.bound_source() {
            self.inner = self.inner.on_press(move |row| {
                if let Some(datum) = source.lookup(row) {
                    callback(datum);
                }
            });
        }
        self
    }

    /// Render a custom tooltip element from the strongly-typed hovered `&T`.
    pub fn tooltip(mut self, formatter: impl Fn(&T) -> AnyElement + 'static) -> Self {
        if let Some(source) = self.bound_source() {
            self.inner = self.inner.tooltip(move |row| match source.lookup(row) {
                Some(datum) => formatter(datum),
                None => nsh_core::prelude::view().into_element(),
            });
        }
        self
    }
}

impl<T> From<Vec<T>> for Plot<T> {
    #[track_caller]
    fn from(rows: Vec<T>) -> Self {
        Self::with_data(rows)
    }
}

impl<T> From<Data<T>> for Plot<T> {
    #[track_caller]
    fn from(data: Data<T>) -> Self {
        Self::with_data(data)
    }
}

impl<T> From<Rc<[T]>> for Plot<T> {
    #[track_caller]
    fn from(rows: Rc<[T]>) -> Self {
        Self::with_data(rows)
    }
}

impl<T, const N: usize> From<[T; N]> for Plot<T> {
    #[track_caller]
    fn from(rows: [T; N]) -> Self {
        Self::with_data(rows)
    }
}

impl From<Dataset> for Plot<Row> {
    #[track_caller]
    fn from(dataset: Dataset) -> Self {
        let mut inner = EnginePlot::dataset(dataset.clone());
        // Preserve plot-level dataset for marks that read default plot data.
        let _ = &mut inner;
        Self {
            inner,
            source: None,
            dataset: Some((dataset, Dataset::rows)),
        }
    }
}

impl From<&Dataset> for Plot<Row> {
    #[track_caller]
    fn from(dataset: &Dataset) -> Self {
        Self::from(dataset.clone())
    }
}

impl<T: 'static> IntoElement for Plot<T> {
    fn into_element(self) -> AnyElement {
        self.inner.into_element()
    }
}
