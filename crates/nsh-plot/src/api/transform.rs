//! Composable, strongly-typed transform builders:
//! [`Bin`], [`Group`], [`Stack`], [`Window`], [`Normalize`], [`Select`],
//! [`Dodge`], [`Shift`], [`Map`], [`SortDomain`], [`Reduce`], [`Tip`].

use nsh_core::prelude::SharedString;

use crate::mark::{
    Axis as AxisDir, BinConfig, DomainSort, GroupConfig, GroupFilter, GroupOutput, MapTarget, Mark,
    PointerMode, SelectConfig, ShiftAxisConfig, ShiftInterval, TipOption,
};
use crate::render::stack::{NormalizeBasis, Offset, StackAnchor, StackOrder, StackSpec};
use crate::table::IntoSharedString;
use crate::transform::{
    Anchor, Dodge as RawDodge, DodgeAnchor, GroupReducer, Mapper, Reducer, Selector, Thresholds,
    WindowReducer,
};

/// Re-export [`GroupReducer`] as [`Reduce`] for concise transform expressions.
pub type Reduce = GroupReducer;

/// Cumulative aggregation direction for [`Bin`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cumulative {
    /// Accumulate from lower bins upward (`+1`).
    Forward,
    /// Complementary accumulation from higher bins downward (`-1`).
    Reverse,
}

/// Interactive tooltip configuration attached to a mark via `.tip(...)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tip {
    pub(crate) mode: Option<PointerMode>,
    pub(crate) max_radius: f32,
}

impl Tip {
    /// Automatically pick `x`, `y`, or `xy` pointing based on the mark kind.
    pub const fn auto() -> Self {
        Self {
            mode: None,
            max_radius: 40.0,
        }
    }

    /// Nearest datum primarily along `x`.
    pub const fn x() -> Self {
        Self {
            mode: Some(PointerMode::X),
            max_radius: 40.0,
        }
    }

    /// Nearest datum primarily along `y`.
    pub const fn y() -> Self {
        Self {
            mode: Some(PointerMode::Y),
            max_radius: 40.0,
        }
    }

    /// Nearest datum by 2D Euclidean distance.
    pub const fn xy() -> Self {
        Self {
            mode: Some(PointerMode::XY),
            max_radius: 40.0,
        }
    }

    /// Maximum pointing radius in pixels (default: `40.0`).
    pub const fn max_radius(mut self, radius: f32) -> Self {
        self.max_radius = radius;
        self
    }

    pub(crate) const fn into_option(self) -> TipOption {
        TipOption {
            mode: self.mode,
            max_radius: self.max_radius,
        }
    }
}

/// A composable transform applied to a layer via `.transform(...)`.
pub trait Transform {
    fn apply(self, mark: &mut Mark);
}

/// Binning transform (histogram / 2D heatmap binning).
#[derive(Clone, Debug)]
pub struct Bin {
    thresholds: Thresholds,
    outputs: Vec<GroupOutput>,
    cumulative: i8,
    keep_empty: bool,
}

impl Bin {
    /// Bin with automatic (Scott's rule) thresholds.
    pub fn auto() -> Self {
        Self::new(Thresholds::Auto)
    }

    /// Bin with approximately `count` bins.
    pub fn count(count: usize) -> Self {
        Self::new(Thresholds::Count(count))
    }

    /// Bin with explicit [`Thresholds`].
    pub fn new(thresholds: Thresholds) -> Self {
        Self {
            thresholds,
            outputs: Vec::new(),
            cumulative: 0,
            keep_empty: false,
        }
    }

    /// Reduce each bin into the `x` channel.
    pub fn x(self, reducer: Reduce) -> Self {
        self.output("x", reducer)
    }

    /// Reduce each bin into the `x2` channel.
    pub fn x2(self, reducer: Reduce) -> Self {
        self.output("x2", reducer)
    }

    /// Reduce each bin into the `y` channel.
    pub fn y(self, reducer: Reduce) -> Self {
        self.output("y", reducer)
    }

    /// Reduce each bin into the `y2` channel.
    pub fn y2(self, reducer: Reduce) -> Self {
        self.output("y2", reducer)
    }

    /// Reduce each bin into the `fill` channel.
    pub fn fill(self, reducer: Reduce) -> Self {
        self.output("fill", reducer)
    }

    /// Reduce each bin into the `stroke` channel.
    pub fn stroke(self, reducer: Reduce) -> Self {
        self.output("stroke", reducer)
    }

    /// Reduce each bin into the `r` (radius) channel.
    pub fn r(self, reducer: Reduce) -> Self {
        self.output("r", reducer)
    }

    /// Reduce each bin into the `opacity` channel.
    pub fn opacity(self, reducer: Reduce) -> Self {
        self.output("opacity", reducer)
    }

    /// Reduce each bin into the `fillOpacity` channel.
    pub fn fill_opacity(self, reducer: Reduce) -> Self {
        self.output("fillOpacity", reducer)
    }

    /// Reduce each bin into the `text` channel.
    pub fn text(self, reducer: Reduce) -> Self {
        self.output("text", reducer)
    }

    /// Reduce each bin into an arbitrary channel or field.
    pub fn output(mut self, channel: impl IntoSharedString, reducer: Reduce) -> Self {
        self.outputs
            .push(GroupOutput::new(channel.into_shared(), reducer));
        self
    }

    /// Accumulate bins cumulatively ([`Cumulative::Forward`] or [`Cumulative::Reverse`]).
    pub fn cumulative(mut self, direction: Cumulative) -> Self {
        self.cumulative = match direction {
            Cumulative::Forward => 1,
            Cumulative::Reverse => -1,
        };
        self
    }

    /// Retain empty bins (with 0 count) instead of dropping them.
    pub fn keep_empty(mut self) -> Self {
        self.keep_empty = true;
        self
    }
}

impl Transform for Bin {
    fn apply(self, mark: &mut Mark) {
        mark.bin = Some(BinConfig {
            thresholds: self.thresholds,
            outputs: self.outputs,
            edges: [None, None],
            cumulative: self.cumulative,
            keep_empty: self.keep_empty,
        });
    }
}

/// Categorical grouping & aggregation transform (`groupX`, `groupY`, `groupXY`, `groupZ`).
#[derive(Clone)]
pub struct Group {
    axis: Option<AxisDir>,
    both: bool,
    outputs: Vec<GroupOutput>,
    min_filter: Option<GroupFilter>,
}

impl Group {
    /// Group rows by `x`.
    pub fn x() -> Self {
        Self {
            axis: Some(AxisDir::X),
            both: false,
            outputs: Vec::new(),
            min_filter: None,
        }
    }

    /// Group rows by `y`.
    pub fn y() -> Self {
        Self {
            axis: Some(AxisDir::Y),
            both: false,
            outputs: Vec::new(),
            min_filter: None,
        }
    }

    /// Group rows by `(x, y)` pairs.
    pub fn xy() -> Self {
        Self {
            axis: Some(AxisDir::X),
            both: true,
            outputs: Vec::new(),
            min_filter: None,
        }
    }

    /// Group rows by series `z` alone (or all rows as one group if unset).
    pub fn z() -> Self {
        Self {
            axis: None,
            both: false,
            outputs: Vec::new(),
            min_filter: None,
        }
    }

    pub fn x_out(self, reducer: Reduce) -> Self {
        self.output("x", reducer)
    }

    pub fn x1_out(self, reducer: Reduce) -> Self {
        self.output("x1", reducer)
    }

    pub fn x2_out(self, reducer: Reduce) -> Self {
        self.output("x2", reducer)
    }

    pub fn y_out(self, reducer: Reduce) -> Self {
        self.output("y", reducer)
    }

    pub fn y1_out(self, reducer: Reduce) -> Self {
        self.output("y1", reducer)
    }

    pub fn y2_out(self, reducer: Reduce) -> Self {
        self.output("y2", reducer)
    }

    pub fn fill(self, reducer: Reduce) -> Self {
        self.output("fill", reducer)
    }

    pub fn stroke(self, reducer: Reduce) -> Self {
        self.output("stroke", reducer)
    }

    pub fn r(self, reducer: Reduce) -> Self {
        self.output("r", reducer)
    }

    pub fn text(self, reducer: Reduce) -> Self {
        self.output("text", reducer)
    }

    pub fn opacity(self, reducer: Reduce) -> Self {
        self.output("opacity", reducer)
    }

    pub fn fill_opacity(self, reducer: Reduce) -> Self {
        self.output("fillOpacity", reducer)
    }

    /// Reduce a named channel over each group.
    pub fn output(mut self, channel: impl IntoSharedString, reducer: Reduce) -> Self {
        self.outputs
            .push(GroupOutput::new(channel.into_shared(), reducer));
        self
    }

    /// Keep only groups whose row count satisfies `predicate`.
    pub fn filter_count(mut self, predicate: impl Fn(usize) -> bool + 'static) -> Self {
        self.min_filter = Some(GroupFilter(std::rc::Rc::new(predicate)));
        self
    }
}

impl Transform for Group {
    fn apply(self, mark: &mut Mark) {
        mark.group = Some(GroupConfig {
            axis: self.axis,
            outputs: self.outputs,
            both: self.both,
        });
        if let Some(f) = self.min_filter {
            mark.group_filter = Some(f);
        }
    }
}

/// Stacking transform (`Stack::y()`, `Stack::x()`).
#[derive(Clone, Debug)]
pub struct Stack {
    spec: StackSpec,
}

impl Stack {
    /// Stack rows vertically along `y` within each `x`.
    pub fn y() -> Self {
        Self {
            spec: StackSpec::new(AxisDir::Y),
        }
    }

    /// Stack rows horizontally along `x` within each `y`.
    pub fn x() -> Self {
        Self {
            spec: StackSpec::new(AxisDir::X),
        }
    }

    /// Set which point of the stacked interval becomes the singular channel (`Middle`, `Start`, `End`).
    pub fn anchor(mut self, anchor: StackAnchor) -> Self {
        self.spec.anchor = anchor;
        self
    }

    /// Set the baseline offset (`None`, `Center`, `Wiggle`, `Normalize`).
    pub fn offset(mut self, offset: Offset) -> Self {
        self.spec.offset = offset;
        self
    }

    /// Set how series are ordered within each stack.
    pub fn order(mut self, order: StackOrder) -> Self {
        self.spec.order = order;
        self
    }

    /// Order stacked series by a named field (`descending = true` for largest first).
    pub fn order_by_field(mut self, field: impl IntoSharedString, descending: bool) -> Self {
        self.spec.order = StackOrder::Field(field.into_shared(), descending);
        self
    }

    /// Reverse the stack order.
    pub fn reverse(mut self, reverse: bool) -> Self {
        self.spec.reverse = reverse;
        self
    }
}

impl Transform for Stack {
    fn apply(self, mark: &mut Mark) {
        mark.stack_spec = Some(self.spec);
    }
}

/// Rolling window transform (`Window::new(k)`).
#[derive(Clone, Copy, Debug)]
pub struct Window {
    k: usize,
    reducer: WindowReducer,
    anchor: Anchor,
    strict: bool,
}

impl Window {
    /// Create a rolling window of width `k` (defaults to centered mean).
    pub const fn new(k: usize) -> Self {
        Self {
            k,
            reducer: WindowReducer::Mean,
            anchor: Anchor::Middle,
            strict: false,
        }
    }

    pub const fn reducer(mut self, reducer: WindowReducer) -> Self {
        self.reducer = reducer;
        self
    }

    pub const fn mean(self) -> Self {
        self.reducer(WindowReducer::Mean)
    }

    pub const fn median(self) -> Self {
        self.reducer(WindowReducer::Median)
    }

    pub const fn sum(self) -> Self {
        self.reducer(WindowReducer::Sum)
    }

    pub const fn min(self) -> Self {
        self.reducer(WindowReducer::Min)
    }

    pub const fn max(self) -> Self {
        self.reducer(WindowReducer::Max)
    }

    pub const fn deviation(self) -> Self {
        self.reducer(WindowReducer::Deviation)
    }

    pub const fn variance(self) -> Self {
        self.reducer(WindowReducer::Variance)
    }

    pub const fn difference(self) -> Self {
        self.reducer(WindowReducer::Difference)
    }

    pub const fn ratio(self) -> Self {
        self.reducer(WindowReducer::Ratio)
    }

    pub const fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Drop partial windows at the series ends (or windows containing missing values).
    pub const fn strict(mut self, strict: bool) -> Self {
        self.strict = strict;
        self
    }
}

impl Transform for Window {
    fn apply(self, mark: &mut Mark) {
        // Respect call order automatically: if `Group` was already applied, run window after group.
        if mark.group.is_some() {
            mark.window_after_group = true;
        }
        mark.window = Some((self.k, self.reducer, self.anchor));
        mark.window_strict = self.strict;
    }
}

/// Series normalization transform (`Normalize::x(...)`, `Normalize::y(...)`).
#[derive(Clone, Copy, Debug)]
pub struct Normalize {
    axis: AxisDir,
    basis: NormalizeBasis,
}

impl Normalize {
    pub const fn x(basis: NormalizeBasis) -> Self {
        Self {
            axis: AxisDir::X,
            basis,
        }
    }

    pub const fn y(basis: NormalizeBasis) -> Self {
        Self {
            axis: AxisDir::Y,
            basis,
        }
    }
}

impl Transform for Normalize {
    fn apply(self, mark: &mut Mark) {
        mark.normalize_by = Some((self.axis, self.basis));
    }
}

/// Row selection transform (keep one extreme or endpoint per series).
#[derive(Clone, Debug)]
pub struct Select {
    selector: Selector,
    group: Option<SharedString>,
    axis: Option<AxisDir>,
}

impl Select {
    pub fn first() -> Self {
        Self {
            selector: Selector::First,
            group: None,
            axis: None,
        }
    }

    pub fn last() -> Self {
        Self {
            selector: Selector::Last,
            group: None,
            axis: None,
        }
    }

    pub fn min_x() -> Self {
        Self {
            selector: Selector::Min(SharedString::new_static("x")),
            group: None,
            axis: Some(AxisDir::X),
        }
    }

    pub fn max_x() -> Self {
        Self {
            selector: Selector::Max(SharedString::new_static("x")),
            group: None,
            axis: Some(AxisDir::X),
        }
    }

    pub fn min_y() -> Self {
        Self {
            selector: Selector::Min(SharedString::new_static("y")),
            group: None,
            axis: Some(AxisDir::Y),
        }
    }

    pub fn max_y() -> Self {
        Self {
            selector: Selector::Max(SharedString::new_static("y")),
            group: None,
            axis: Some(AxisDir::Y),
        }
    }

    pub fn min(field: impl IntoSharedString) -> Self {
        Self {
            selector: Selector::Min(field.into_shared()),
            group: None,
            axis: None,
        }
    }

    pub fn max(field: impl IntoSharedString) -> Self {
        Self {
            selector: Selector::Max(field.into_shared()),
            group: None,
            axis: None,
        }
    }

    /// Partition selection by an explicit group field (otherwise uses series `z`).
    pub fn by(mut self, group: impl IntoSharedString) -> Self {
        self.group = Some(group.into_shared());
        self
    }
}

impl Transform for Select {
    fn apply(self, mark: &mut Mark) {
        let cfg = SelectConfig {
            selector: self.selector,
            group: self.group,
            axis: self.axis,
        };
        // Respect call order automatically: if `Normalize` was already applied, run select after it.
        if mark.normalize_by.is_some() {
            mark.select_post = Some(cfg);
        } else {
            mark.select = Some(cfg);
        }
    }
}

/// Beeswarm dodging transform (`Dodge::x(...)`, `Dodge::y(...)`).
#[derive(Clone, Copy, Debug)]
pub struct Dodge {
    raw: RawDodge,
}

impl Dodge {
    /// Pack points horizontally along `x` (anchored at `Left`, `Middle`, or `Right`).
    pub const fn x(anchor: DodgeAnchor) -> Self {
        Self {
            raw: RawDodge {
                anchor,
                radius: 3.0,
                padding: 1.0,
            },
        }
    }

    /// Pack points vertically along `y` (anchored at `Bottom`, `Middle`, or `Top`).
    pub const fn y(anchor: DodgeAnchor) -> Self {
        Self {
            raw: RawDodge {
                anchor,
                radius: 3.0,
                padding: 1.0,
            },
        }
    }

    /// Point radius used for beeswarm packing in pixels (default: `3.0`).
    pub const fn radius(mut self, radius: f32) -> Self {
        self.raw.radius = radius;
        self
    }

    /// Gap between adjacent dodged circles in pixels (default: `1.0`).
    pub const fn padding(mut self, padding: f32) -> Self {
        self.raw.padding = padding;
        self
    }
}

impl Transform for Dodge {
    fn apply(self, mark: &mut Mark) {
        mark.dodge = Some(self.raw);
    }
}

/// Interval shift transform (`Shift::x(interval)`, `Shift::y(interval)`).
#[derive(Clone, Copy, Debug)]
pub struct Shift {
    axis: AxisDir,
    interval: ShiftInterval,
}

impl Shift {
    pub const fn x(interval: ShiftInterval) -> Self {
        Self {
            axis: AxisDir::X,
            interval,
        }
    }

    pub const fn y(interval: ShiftInterval) -> Self {
        Self {
            axis: AxisDir::Y,
            interval,
        }
    }
}

impl Transform for Shift {
    fn apply(self, mark: &mut Mark) {
        mark.shift_axis = Some(ShiftAxisConfig {
            axis: self.axis,
            interval: self.interval,
        });
    }
}

/// Per-series channel mapping transform (`Map::x(mapper)`, `Map::y(mapper)`, `Map::channel(...)`).
#[derive(Clone, Debug)]
pub struct Map {
    target: MapTarget,
    mapper: Mapper,
}

impl Map {
    pub fn x(mapper: Mapper) -> Self {
        Self {
            target: MapTarget::X,
            mapper,
        }
    }

    pub fn y(mapper: Mapper) -> Self {
        Self {
            target: MapTarget::Y,
            mapper,
        }
    }

    pub fn channel(name: impl IntoSharedString, mapper: Mapper) -> Self {
        Self {
            target: MapTarget::Channel(name.into_shared()),
            mapper,
        }
    }
}

impl Transform for Map {
    fn apply(self, mark: &mut Mark) {
        mark.maps.push((self.target, self.mapper));
    }
}

/// Whole-mark row reducer transform.
impl Transform for Reducer {
    fn apply(self, mark: &mut Mark) {
        mark.reduce = Some(self);
    }
}

/// Hexbin transform for [`Scatter`](crate::api::Scatter) / point marks.
#[derive(Clone, Debug)]
pub struct HexbinTransform {
    width: f32,
    outputs: Vec<GroupOutput>,
}

impl HexbinTransform {
    pub fn new(bin_width: f32) -> Self {
        Self {
            width: bin_width,
            outputs: Vec::new(),
        }
    }

    pub fn r(self, reducer: Reduce) -> Self {
        self.output("r", reducer)
    }

    pub fn fill(self, reducer: Reduce) -> Self {
        self.output("fill", reducer)
    }

    pub fn stroke(self, reducer: Reduce) -> Self {
        self.output("stroke", reducer)
    }

    pub fn text(self, reducer: Reduce) -> Self {
        self.output("text", reducer)
    }

    pub fn output(mut self, channel: impl IntoSharedString, reducer: Reduce) -> Self {
        self.outputs
            .push(GroupOutput::new(channel.into_shared(), reducer));
        self
    }
}

impl Transform for HexbinTransform {
    fn apply(self, mark: &mut Mark) {
        mark.hexbin = Some((self.outputs, self.width));
    }
}

/// Domain ordering rule for an ordinal scale (`SortDomain::x()`, `SortDomain::y()`, …).
#[derive(Clone, Debug)]
pub struct SortDomain {
    scale: SharedString,
    by: SharedString,
    reduce: Reduce,
    descending: bool,
    limit: Option<usize>,
}

impl SortDomain {
    /// Order the `x` scale domain.
    pub fn x() -> Self {
        Self::scale("x")
    }

    /// Order the `y` scale domain.
    pub fn y() -> Self {
        Self::scale("y")
    }

    /// Order the `fx` facet scale domain.
    pub fn fx() -> Self {
        Self::scale("fx")
    }

    /// Order the `fy` facet scale domain.
    pub fn fy() -> Self {
        Self::scale("fy")
    }

    /// Order the `color` scale domain.
    pub fn color() -> Self {
        Self::scale("color")
    }

    fn scale(scale: &'static str) -> Self {
        Self {
            scale: SharedString::new_static(scale),
            by: SharedString::new_static("y"),
            reduce: Reduce::Max,
            descending: false,
            limit: None,
        }
    }

    pub fn by_x(mut self) -> Self {
        self.by = SharedString::new_static("x");
        self
    }

    pub fn by_x1(mut self) -> Self {
        self.by = SharedString::new_static("x1");
        self
    }

    pub fn by_x2(mut self) -> Self {
        self.by = SharedString::new_static("x2");
        self
    }

    pub fn by_y(mut self) -> Self {
        self.by = SharedString::new_static("y");
        self
    }

    pub fn by_y1(mut self) -> Self {
        self.by = SharedString::new_static("y1");
        self
    }

    pub fn by_y2(mut self) -> Self {
        self.by = SharedString::new_static("y2");
        self
    }

    pub fn by_fill(mut self) -> Self {
        self.by = SharedString::new_static("fill");
        self
    }

    pub fn by_stroke(mut self) -> Self {
        self.by = SharedString::new_static("stroke");
        self
    }

    pub fn by_width(mut self) -> Self {
        self.by = SharedString::new_static("width");
        self.descending = true;
        self
    }

    pub fn by_height(mut self) -> Self {
        self.by = SharedString::new_static("height");
        self.descending = true;
        self
    }

    pub fn by_data(mut self) -> Self {
        self.by = SharedString::new_static("data");
        self
    }

    pub fn by_channel(mut self, channel: impl IntoSharedString) -> Self {
        self.by = channel.into_shared();
        self
    }

    pub fn reduce(mut self, reducer: Reduce) -> Self {
        self.reduce = reducer;
        self
    }

    pub fn asc(mut self) -> Self {
        self.descending = false;
        self
    }

    pub fn desc(mut self) -> Self {
        self.descending = true;
        self
    }

    pub fn limit(mut self, n: usize) -> Self {
        self.limit = Some(n);
        self
    }

    pub(crate) fn into_domain_sort(self) -> DomainSort {
        DomainSort {
            scale: self.scale,
            by: self.by,
            reduce: self.reduce,
            reverse: self.descending,
            limit: self.limit,
        }
    }
}

/// Spherical centroid positioning transform (`GeoCentroid`): reads each record's
/// `"geometry"` field and binds `x` and `y` to its spherical `(lon, lat)` centroid.
#[derive(Clone, Copy, Debug, Default)]
pub struct GeoCentroid;

impl Transform for GeoCentroid {
    fn apply(self, mark: &mut Mark) {
        use crate::mark::GeoOptions;
        let updated = std::mem::replace(mark, Mark::new(mark.kind)).geo_centroid();
        *mark = updated;
    }
}

/// Hierarchy node layout transform (`TreeNode`): turns slash-separated paths
/// into positioned node rows (`$tree:x`, `$tree:y`, `node:name`, `node:depth`, …).
#[derive(Clone, Debug)]
pub struct TreeNode {
    pub spec: crate::hierarchy::TreeSpec,
    pub filter: Option<SharedString>,
}

impl TreeNode {
    pub fn new(spec: crate::hierarchy::TreeSpec) -> Self {
        Self { spec, filter: None }
    }

    pub fn filter(mut self, field: impl IntoSharedString) -> Self {
        self.filter = Some(field.into_shared());
        self
    }
}

impl Transform for TreeNode {
    fn apply(self, mark: &mut Mark) {
        use crate::mark::TransformOptions;
        let mut updated = std::mem::replace(mark, Mark::new(mark.kind)).tree_node(self.spec);
        if let Some(f) = self.filter {
            updated.tree_filter = Some(f);
        }
        *mark = updated;
    }
}

/// Hierarchy link layout transform (`TreeLink`): turns slash-separated paths
/// into parent → child link rows.
#[derive(Clone, Debug)]
pub struct TreeLink {
    pub spec: crate::hierarchy::TreeSpec,
}

impl TreeLink {
    pub fn new(spec: crate::hierarchy::TreeSpec) -> Self {
        Self { spec }
    }
}

impl Transform for TreeLink {
    fn apply(self, mark: &mut Mark) {
        use crate::mark::TransformOptions;
        let updated = std::mem::replace(mark, Mark::new(mark.kind)).tree_link(self.spec);
        *mark = updated;
    }
}

