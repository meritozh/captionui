//! Interactive overlays and plot furniture marks:
//! [`Crosshair`], [`TipMark`], [`Frame`], [`AxisMark`], [`GridMark`], [`FacetAxisMark`].

use crate::api::color::Color;
use crate::api::data::{Accessor, IntoDataRef, IntoValue, Row};
use crate::api::layers::{Layer, LayerCore, impl_data_layer};
use crate::mark::{
    Axis as AxisDir, FrameAnchor, Interval, LineAnchor, Mark, MarkKind, PointerConfig, PointerMode,
    TextAnchor,
};
use crate::options::{AxisAnchor, LabelAnchor, TickFormat, Ticks};
use crate::table::IntoSharedString;
use crate::value::Value;

// ---------------------------------------------------------------------------
// Crosshair
// ---------------------------------------------------------------------------

/// Interactive crosshair showing guide rules and axis readouts for the hovered datum.
pub struct Crosshair<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Crosshair);

impl<'a, T> Crosshair<'a, T> {
    /// 2D crosshair tracking nearest datum by Euclidean distance.
    pub fn xy<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Crosshair, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        core.mark.pointer = Some(PointerConfig::new(PointerMode::XY));
        Self { core }
    }

    /// Vertical-rule crosshair tracking nearest datum along `x`.
    pub fn x<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Crosshair, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        core.mark.pointer = Some(PointerConfig::new(PointerMode::X));
        Self { core }
    }

    /// Horizontal-rule crosshair tracking nearest datum along `y`.
    pub fn y<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Crosshair, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        core.mark.pointer = Some(PointerConfig::new(PointerMode::Y));
        Self { core }
    }

    /// 1D crosshair tracking `x` only.
    pub fn x_only<X: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Crosshair, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mark.pointer = Some(PointerConfig::new(PointerMode::X));
        Self { core }
    }

    /// 1D crosshair tracking `y` only.
    pub fn y_only<Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Crosshair, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(y));
        core.mark.pointer = Some(PointerConfig::new(PointerMode::Y));
        Self { core }
    }

    /// Override the crosshair rule stroke color.
    pub fn rule_stroke(mut self, color: impl Into<Color>) -> Self {
        self.core.mark.style.rule_stroke = color.into().to_hsla();
        self
    }

    /// Override the crosshair axis readout text color.
    pub fn text_fill(mut self, color: impl Into<Color>) -> Self {
        self.core.mark.style.text_fill = color.into().to_hsla();
        self
    }

    /// Overall color for both rules and labels.
    pub fn color(mut self, color: impl Into<Color>) -> Self {
        let c = color.into();
        self.core.mat.stroke = Some(crate::api::data::ColorBinding::Constant(c));
        self.core.mat.fill = Some(crate::api::data::ColorBinding::Constant(c));
        self
    }
}

impl<'a> Crosshair<'a, Row> {
    pub fn xy_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Crosshair, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        core.mark.pointer = Some(PointerConfig::new(PointerMode::XY));
        Self { core }
    }

    pub fn x_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Crosshair, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        core.mark.pointer = Some(PointerConfig::new(PointerMode::X));
        Self { core }
    }

    pub fn y_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Crosshair, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        core.mark.pointer = Some(PointerConfig::new(PointerMode::Y));
        Self { core }
    }

    pub fn x_col(data: impl IntoDataRef<'a, Item = Row>, x: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::Crosshair, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mark.pointer = Some(PointerConfig::new(PointerMode::X));
        Self { core }
    }

    pub fn y_col(data: impl IntoDataRef<'a, Item = Row>, y: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::Crosshair, data.into_data_ref());
        core.mat.y = Some(Accessor::column(y));
        core.mark.pointer = Some(PointerConfig::new(PointerMode::Y));
        Self { core }
    }

    /// Encode both crosshair rule stroke and label fill from a named column.
    pub fn color_col(mut self, col: impl IntoSharedString) -> Self {
        let col = col.into_shared();
        self.core.mat.stroke = Some(crate::api::data::ColorBinding::Scaled(Accessor::column(
            col.clone(),
        )));
        self.core.mat.fill = Some(crate::api::data::ColorBinding::Scaled(Accessor::column(col)));
        self
    }
}

// ---------------------------------------------------------------------------
// TipMark (explicit pinned or pointer-filtered callout box)
// ---------------------------------------------------------------------------

/// Explicit callout tooltip box mark (`TipMark::new`, `TipMark::from_data`).
pub struct TipMark<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(TipMark);

impl<'a, T> TipMark<'a, T> {
    pub fn new<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Tip, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    pub fn from_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::Tip, data.into_data_ref()),
        }
    }

    pub fn x_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.x = Some(Accessor::from_fn(f));
        self
    }

    pub fn y_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.y = Some(Accessor::from_fn(f));
        self
    }

    pub fn x1<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.x1 = Some(Accessor::from_fn(f));
        self
    }

    pub fn x2<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.x2 = Some(Accessor::from_fn(f));
        self
    }

    pub fn y1<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.y1 = Some(Accessor::from_fn(f));
        self
    }

    pub fn y2<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.y2 = Some(Accessor::from_fn(f));
        self
    }

    pub fn text_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.text = Some(Accessor::from_fn(f));
        self
    }

    pub fn text_const(mut self, text: impl IntoSharedString) -> Self {
        self.core.mat.text = Some(Accessor::Constant(Value::Text(text.into_shared())));
        self
    }

    pub fn anchor(mut self, anchor: FrameAnchor) -> Self {
        self.core.mark.style.tip_anchor = Some(anchor);
        self
    }

    pub fn frame_anchor(mut self, anchor: FrameAnchor) -> Self {
        self.core.mark.style.frame_anchor = Some(anchor);
        self
    }

    pub fn padding(mut self, px: f32) -> Self {
        self.core.mark.style.text_padding = Some(px);
        self
    }

    pub fn pointer_size(mut self, px: f32) -> Self {
        self.core.mark.style.pointer_size = Some(px);
        self
    }

    pub fn font_size(mut self, px: f32) -> Self {
        self.core.mark.style.font_size = Some(px);
        self
    }

    pub fn line_width(mut self, ems: f32) -> Self {
        self.core.mark.style.line_width = Some(ems);
        self
    }
}

impl<'a> TipMark<'a, Row> {
    pub fn cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Tip, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn x_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x = Some(Accessor::column(col));
        self
    }

    pub fn y_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y = Some(Accessor::column(col));
        self
    }

    pub fn x1_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x1 = Some(Accessor::column(col));
        self
    }

    pub fn x2_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x2 = Some(Accessor::column(col));
        self
    }

    pub fn y1_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y1 = Some(Accessor::column(col));
        self
    }

    pub fn y2_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y2 = Some(Accessor::column(col));
        self
    }

    pub fn x_identity(mut self) -> Self {
        self.core.mat.x = Some(Accessor::ValueIdentity);
        self
    }

    pub fn y_identity(mut self) -> Self {
        self.core.mat.y = Some(Accessor::ValueIdentity);
        self
    }

    pub fn x_const(mut self, value: impl IntoValue) -> Self {
        self.core.mat.x = Some(Accessor::Constant(value.into_value()));
        self
    }

    pub fn y_const(mut self, value: impl IntoValue) -> Self {
        self.core.mat.y = Some(Accessor::Constant(value.into_value()));
        self
    }

    pub fn text_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.text = Some(Accessor::column(col));
        self
    }
}

// ---------------------------------------------------------------------------
// Frame (outline around each facet / plot area)
// ---------------------------------------------------------------------------

/// Plot frame border mark (`Frame::new`).
pub struct Frame {
    mark: Mark,
}

impl Frame {
    pub fn new() -> Self {
        Self {
            mark: Mark::new(MarkKind::Frame),
        }
    }

    /// Draw only one edge of the frame (`Top`, `Bottom`, `Left`, `Right`).
    pub fn anchor(mut self, anchor: AxisAnchor) -> Self {
        self.mark.axis.axis = Some(Some(anchor));
        self
    }

    /// Anchor the frame mark within the plot frame.
    pub fn frame_anchor(mut self, anchor: FrameAnchor) -> Self {
        self.mark.style.frame_anchor = Some(anchor);
        self
    }

    pub fn stroke(mut self, color: impl Into<Color>) -> Self {
        self.mark.channels.stroke = Some(color.into().into_channel());
        self
    }

    pub fn fill(mut self, color: impl Into<Color>) -> Self {
        self.mark.channels.fill = Some(color.into().into_channel());
        self
    }

    /// Fill the frame using a constant data value mapped through the plot's color scale.
    pub fn fill_value(mut self, value: impl IntoValue) -> Self {
        let v = value.into_value();
        self.mark.channels.fill = Some(crate::style::ColorChannel::Value(std::rc::Rc::new(
            move |_| v.clone(),
        )));
        self
    }

    pub fn stroke_width(mut self, width: f32) -> Self {
        self.mark.style.stroke_width = width;
        self
    }

    pub fn stroke_opacity(mut self, opacity: f32) -> Self {
        self.mark.style.stroke_opacity = opacity;
        self
    }

    pub fn fill_opacity(mut self, opacity: f32) -> Self {
        self.mark.style.fill_opacity = opacity;
        self
    }

    pub fn inset(mut self, px: f32) -> Self {
        self.mark.style.inset = Some(px);
        self
    }

    /// Per-side insets `[top, right, bottom, left]` in pixels.
    pub fn insets(mut self, insets: [f32; 4]) -> Self {
        self.mark.style.frame_insets = Some(insets);
        self
    }

    pub fn facet_x(mut self, value: impl IntoValue) -> Self {
        self.mark.fx = Some(crate::table::Channel::Constant(value.into_value()));
        self
    }

    pub fn facet_y(mut self, value: impl IntoValue) -> Self {
        self.mark.fy = Some(crate::table::Channel::Constant(value.into_value()));
        self
    }
}

impl Default for Frame {
    fn default() -> Self {
        Self::new()
    }
}

impl Layer for Frame {
    fn into_mark(self) -> Mark {
        self.mark
    }
}

// ---------------------------------------------------------------------------
// AxisMark (in-frame / custom-styled axis layer)
// ---------------------------------------------------------------------------

/// Explicit axis drawn as a layer (`AxisMark::x()`, `AxisMark::y()`).
pub struct AxisMark {
    mark: Mark,
}

impl AxisMark {
    pub fn x() -> Self {
        Self {
            mark: Mark::new(MarkKind::AxisX),
        }
    }

    pub fn y() -> Self {
        Self {
            mark: Mark::new(MarkKind::AxisY),
        }
    }

    /// Position this x-axis at a specific `y` data value (e.g. `y = 0.0`).
    pub fn at_y(mut self, y: impl IntoValue) -> Self {
        self.mark.channels.y = Some(crate::table::Channel::Constant(y.into_value()));
        self
    }

    /// Position this y-axis at a specific `x` data value (e.g. `x = 0.0`).
    pub fn at_x(mut self, x: impl IntoValue) -> Self {
        self.mark.channels.x = Some(crate::table::Channel::Constant(x.into_value()));
        self
    }

    pub fn anchor(mut self, anchor: AxisAnchor) -> Self {
        self.mark.axis.axis = Some(Some(anchor));
        self
    }

    pub fn label(mut self, label: impl IntoSharedString) -> Self {
        self.mark.axis.label = Some(Some(label.into_shared()));
        self
    }

    pub fn no_label(mut self) -> Self {
        self.mark.axis.label = Some(None);
        self
    }

    pub fn label_anchor(mut self, anchor: LabelAnchor) -> Self {
        self.mark.axis.label_anchor = Some(anchor);
        self
    }

    pub fn label_offset(mut self, offset: f32) -> Self {
        self.mark.axis.label_offset = Some(offset);
        self
    }

    pub fn label_arrow(mut self, arrow: bool) -> Self {
        self.mark.axis.label_arrow = Some(arrow);
        self
    }

    pub fn ticks(mut self, count: usize) -> Self {
        self.mark.axis.ticks = Some(Ticks::Count(count));
        self
    }

    pub fn tick_values<V: IntoValue>(mut self, values: impl IntoIterator<Item = V>) -> Self {
        self.mark.axis.ticks = Some(Ticks::Values(
            values.into_iter().map(IntoValue::into_value).collect(),
        ));
        self
    }

    pub fn tick_interval(mut self, interval: Interval) -> Self {
        self.mark.axis.ticks = Some(Ticks::Interval(interval));
        self
    }

    pub fn tick_format(mut self, format: impl Into<TickFormat>) -> Self {
        self.mark.axis.tick_format = Some(format.into());
        self
    }

    pub fn tick_size(mut self, size: f32) -> Self {
        self.mark.axis.tick_size = Some(size);
        self
    }

    pub fn tick_padding(mut self, padding: f32) -> Self {
        self.mark.axis.tick_padding = Some(padding);
        self
    }

    pub fn tick_rotate(mut self, degrees: f32) -> Self {
        self.mark.axis.tick_rotate = Some(degrees);
        self
    }

    pub fn line(mut self, show: bool) -> Self {
        self.mark.axis.line = Some(show);
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        let ch = color.into().into_channel();
        self.mark.channels.stroke = Some(ch.clone());
        self.mark.channels.fill = Some(ch);
        self
    }

    pub fn stroke(mut self, color: impl Into<Color>) -> Self {
        self.mark.channels.stroke = Some(color.into().into_channel());
        self
    }

    pub fn fill(mut self, color: impl Into<Color>) -> Self {
        self.mark.channels.fill = Some(color.into().into_channel());
        self
    }

    pub fn font_size(mut self, size: f32) -> Self {
        self.mark.style.font_size = Some(size);
        self
    }

    pub fn font_weight(mut self, weight: u16) -> Self {
        self.mark.style.font_weight = Some(weight);
        self
    }

    pub fn text_anchor(mut self, anchor: TextAnchor) -> Self {
        self.mark.style.text_anchor = anchor;
        self.mark.style.text_anchor_set = true;
        self
    }

    pub fn line_anchor(mut self, anchor: LineAnchor) -> Self {
        self.mark.style.line_anchor = anchor;
        self.mark.style.line_anchor_set = true;
        self
    }

    pub fn stroke_width(mut self, width: f32) -> Self {
        self.mark.style.stroke_width = width;
        self
    }

    pub fn dx(mut self, dx: f32) -> Self {
        self.mark.style.dx = dx;
        self
    }

    pub fn dy(mut self, dy: f32) -> Self {
        self.mark.style.dy = dy;
        self
    }

    pub fn line_width(mut self, ems: f32) -> Self {
        self.mark.style.line_width = Some(ems);
        self
    }

    pub fn facet_x(mut self, value: impl IntoValue) -> Self {
        self.mark.fx = Some(crate::table::Channel::Constant(value.into_value()));
        self
    }

    pub fn facet_y(mut self, value: impl IntoValue) -> Self {
        self.mark.fy = Some(crate::table::Channel::Constant(value.into_value()));
        self
    }

    pub fn halo(mut self, color: impl Into<Color>, width: f32) -> Self {
        let c = color.into();
        self.mark.style.text_stroke_background = matches!(c, Color::Background);
        self.mark.style.text_stroke =
            Some(c.to_hsla().unwrap_or_else(nsh_core::prelude::Hsla::white));
        self.mark.style.text_stroke_width = width;
        self
    }
}

impl Layer for AxisMark {
    fn into_mark(self) -> Mark {
        self.mark
    }
}

// ---------------------------------------------------------------------------
// FacetAxisMark (custom facet column / row labels)
// ---------------------------------------------------------------------------

/// Explicit facet axis label layer (`FacetAxisMark::fx()`, `FacetAxisMark::fy()`).
pub struct FacetAxisMark {
    mark: Mark,
}

impl FacetAxisMark {
    pub fn fx() -> Self {
        let mut mark = Mark::new(MarkKind::Text);
        mark.facet_axis = Some(AxisDir::X);
        Self { mark }
    }

    pub fn fy() -> Self {
        let mut mark = Mark::new(MarkKind::Text);
        mark.facet_axis = Some(AxisDir::Y);
        Self { mark }
    }

    pub fn anchor(mut self, anchor: AxisAnchor) -> Self {
        self.mark.axis.axis = Some(Some(anchor));
        self
    }

    pub fn frame_anchor(mut self, anchor: FrameAnchor) -> Self {
        self.mark.style.frame_anchor = Some(anchor);
        self
    }

    pub fn line_anchor(mut self, anchor: LineAnchor) -> Self {
        self.mark.style.line_anchor = anchor;
        self.mark.style.line_anchor_set = true;
        self
    }

    pub fn text_anchor(mut self, anchor: TextAnchor) -> Self {
        self.mark.style.text_anchor = anchor;
        self.mark.style.text_anchor_set = true;
        self
    }

    pub fn font_size(mut self, size: f32) -> Self {
        self.mark.style.font_size = Some(size);
        self
    }

    pub fn font_weight(mut self, weight: u16) -> Self {
        self.mark.style.font_weight = Some(weight);
        self
    }

    pub fn line_width(mut self, ems: f32) -> Self {
        self.mark.style.line_width = Some(ems);
        self
    }

    pub fn tick_format(mut self, format: impl Into<TickFormat>) -> Self {
        self.mark.axis.tick_format = Some(format.into());
        self
    }

    pub fn tick_padding(mut self, padding: f32) -> Self {
        self.mark.axis.tick_padding = Some(padding);
        self
    }

    pub fn tick_size(mut self, size: f32) -> Self {
        self.mark.axis.tick_size = Some(size);
        self
    }

    pub fn fill(mut self, color: impl Into<Color>) -> Self {
        self.mark.channels.fill = Some(color.into().into_channel());
        self
    }

    pub fn dx(mut self, dx: f32) -> Self {
        self.mark.style.dx = dx;
        self
    }

    pub fn dy(mut self, dy: f32) -> Self {
        self.mark.style.dy = dy;
        self
    }
}

impl Layer for FacetAxisMark {
    fn into_mark(self) -> Mark {
        self.mark
    }
}

// ---------------------------------------------------------------------------
// GridMark (explicit grid lines layer)
// ---------------------------------------------------------------------------

/// Explicit grid lines drawn as a layer (`GridMark::x()`, `GridMark::y()`).
pub struct GridMark {
    mark: Mark,
}

impl GridMark {
    pub fn x() -> Self {
        Self {
            mark: Mark::new(MarkKind::GridX),
        }
    }

    pub fn y() -> Self {
        Self {
            mark: Mark::new(MarkKind::GridY),
        }
    }

    /// Grid lines along `x` at explicit data values (can be styled with `.stroke_identity()`).
    pub fn x_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        let mut mark = Mark::new(MarkKind::GridX);
        mark.data = Some(crate::table::Dataset::values_of(
            values.into_iter().map(IntoValue::into_value),
        ));
        Self { mark }
    }

    /// Grid lines along `y` at explicit data values.
    pub fn y_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        let mut mark = Mark::new(MarkKind::GridY);
        mark.data = Some(crate::table::Dataset::values_of(
            values.into_iter().map(IntoValue::into_value),
        ));
        Self { mark }
    }

    pub fn ticks(mut self, count: usize) -> Self {
        self.mark.axis.ticks = Some(Ticks::Count(count));
        self
    }

    pub fn tick_values<V: IntoValue>(mut self, values: impl IntoIterator<Item = V>) -> Self {
        self.mark.axis.ticks = Some(Ticks::Values(
            values.into_iter().map(IntoValue::into_value).collect(),
        ));
        self
    }

    pub fn tick_interval(mut self, interval: Interval) -> Self {
        self.mark.axis.ticks = Some(Ticks::Interval(interval));
        self
    }

    pub fn stroke(mut self, color: impl Into<Color>) -> Self {
        self.mark.channels.stroke = Some(color.into().into_channel());
        self
    }

    /// Color each grid line through the color scale using its own value (`x_values`/`y_values`).
    pub fn stroke_identity(mut self) -> Self {
        self.mark.channels.stroke = Some(crate::style::ColorChannel::identity());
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

    pub fn dash(mut self, dash: impl IntoIterator<Item = f32>) -> Self {
        self.mark.style.dash = dash.into_iter().collect();
        self
    }

    pub fn facet_x(mut self, value: impl IntoValue) -> Self {
        self.mark.fx = Some(crate::table::Channel::Constant(value.into_value()));
        self
    }

    pub fn facet_y(mut self, value: impl IntoValue) -> Self {
        self.mark.fy = Some(crate::table::Channel::Constant(value.into_value()));
        self
    }
}

impl Layer for GridMark {
    fn into_mark(self) -> Mark {
        self.mark
    }
}
