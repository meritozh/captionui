//! Typed data sources and channel accessors, plus opt-in dynamic [`Row`]/[`Dataset`] support.

use std::borrow::Cow;
use std::ops::Deref;
use std::rc::Rc;

use chrono::{DateTime, NaiveDate, Utc};
use nsh_core::prelude::SharedString;

use crate::api::color::Color;
use crate::geo::Geometry;
use crate::style::{ColorChannel, NumberChannel};
use crate::table::{Channel, Dataset, INDEX, IntoSharedString, Table, VALUE};
use crate::value::Value;

/// A single dynamic record of named fields (alias of [`Table`]).
pub type Row = Table;

/// Convert native Rust values into a plot scalar [`Value`].
pub trait IntoValue {
    fn into_value(self) -> Value;
}

impl IntoValue for Value {
    #[inline]
    fn into_value(self) -> Value {
        self
    }
}

impl IntoValue for &Value {
    #[inline]
    fn into_value(self) -> Value {
        self.clone()
    }
}

impl IntoValue for f64 {
    #[inline]
    fn into_value(self) -> Value {
        Value::number(self)
    }
}

impl IntoValue for f32 {
    #[inline]
    fn into_value(self) -> Value {
        Value::number(self as f64)
    }
}

macro_rules! impl_int_into_value {
    ($($t:ty),* $(,)?) => {
        $(
            impl IntoValue for $t {
                #[inline]
                fn into_value(self) -> Value {
                    Value::Number(self as f64)
                }
            }
        )*
    };
}

impl_int_into_value!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

impl IntoValue for bool {
    #[inline]
    fn into_value(self) -> Value {
        Value::Bool(self)
    }
}

impl IntoValue for &str {
    #[inline]
    fn into_value(self) -> Value {
        Value::text(self)
    }
}

impl IntoValue for String {
    #[inline]
    fn into_value(self) -> Value {
        Value::Text(SharedString::from(self))
    }
}

impl IntoValue for &String {
    #[inline]
    fn into_value(self) -> Value {
        Value::Text(SharedString::from(self.clone()))
    }
}

impl IntoValue for SharedString {
    #[inline]
    fn into_value(self) -> Value {
        Value::Text(self)
    }
}

impl IntoValue for &SharedString {
    #[inline]
    fn into_value(self) -> Value {
        Value::Text(self.clone())
    }
}

impl IntoValue for Cow<'_, str> {
    #[inline]
    fn into_value(self) -> Value {
        Value::Text(SharedString::from(self.into_owned()))
    }
}

impl IntoValue for NaiveDate {
    #[inline]
    fn into_value(self) -> Value {
        Value::date(self)
    }
}

impl IntoValue for DateTime<Utc> {
    #[inline]
    fn into_value(self) -> Value {
        Value::Date(self)
    }
}

impl IntoValue for Rc<Geometry> {
    #[inline]
    fn into_value(self) -> Value {
        Value::Geo(self)
    }
}

impl IntoValue for &Rc<Geometry> {
    #[inline]
    fn into_value(self) -> Value {
        Value::Geo(self.clone())
    }
}

impl IntoValue for Geometry {
    #[inline]
    fn into_value(self) -> Value {
        Value::Geo(Rc::new(self))
    }
}

impl<V: IntoValue> IntoValue for Option<V> {
    #[inline]
    fn into_value(self) -> Value {
        match self {
            Some(v) => v.into_value(),
            None => Value::Null,
        }
    }
}

/// Clone-by-reference scalar conversion used by [`identity()`].
pub trait ToValue {
    fn to_value(&self) -> Value;
}

impl<T: Clone + IntoValue> ToValue for T {
    #[inline]
    fn to_value(&self) -> Value {
        self.clone().into_value()
    }
}

/// Shared, cheaply-cloneable owned collection of typed records (`Rc<[T]>`).
#[derive(Debug)]
pub struct Data<T>(Rc<[T]>);

impl<T> Clone for Data<T> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<T> Default for Data<T> {
    fn default() -> Self {
        Self(Rc::from([]))
    }
}

impl<T> Data<T> {
    /// Collect an iterator into shared plot data.
    pub fn new(iter: impl IntoIterator<Item = T>) -> Self {
        Self(iter.into_iter().collect::<Vec<_>>().into())
    }

    /// Clone a slice into shared plot data.
    pub fn from_slice(slice: &[T]) -> Self
    where
        T: Clone,
    {
        Self(Rc::from(slice))
    }

    pub fn as_slice(&self) -> &[T] {
        &self.0
    }

    pub fn into_rc(self) -> Rc<[T]> {
        self.0
    }
}

impl<T> Deref for Data<T> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> AsRef<[T]> for Data<T> {
    fn as_ref(&self) -> &[T] {
        &self.0
    }
}

impl<T> From<Vec<T>> for Data<T> {
    fn from(v: Vec<T>) -> Self {
        Self(v.into())
    }
}

impl<T> From<Rc<[T]>> for Data<T> {
    fn from(rc: Rc<[T]>) -> Self {
        Self(rc)
    }
}

impl<T, const N: usize> From<[T; N]> for Data<T> {
    fn from(arr: [T; N]) -> Self {
        Self(Rc::from(arr))
    }
}

impl<T> FromIterator<T> for Data<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self::new(iter)
    }
}

/// A borrowed or shared sequence of records held by a layer builder.
///
/// Layers borrow `&[T]` without cloning; channels are materialized when the
/// layer is added to a [`Plot`](crate::api::Plot), keeping `Plot` `'static`.
pub enum DataRef<'a, T> {
    /// Borrowed slice of typed Rust values (zero-copy during builder chain).
    Borrowed(&'a [T]),
    /// Owned shared slice of typed Rust values.
    Owned(Rc<[T]>),
    /// Zero-copy fast path for an existing dynamic [`Dataset`].
    ///
    /// The function pointer projects `&Dataset` to `&[T]` safely (only
    /// constructed for `T = Row` via [`Dataset::rows`]).
    Dataset(Dataset, fn(&Dataset) -> &[T]),
    /// Empty placeholder (used for constant-only layers like `Rule::y(0.0)`).
    Empty,
}

/// Anything that can supply rows to a layer constructor: `&[T]`, `&Vec<T>`,
/// `Vec<T>`, `[T; N]`, `&Data<T>`, `Data<T>`, `&Dataset`, `Dataset`.
///
/// Using an associated `Item` type lets Rust infer closure parameter types
/// (`|d| d.field`) immediately from the `data` argument with zero annotations.
pub trait IntoDataRef<'a> {
    type Item;
    fn into_data_ref(self) -> DataRef<'a, Self::Item>;
}

impl<'a, T> IntoDataRef<'a> for DataRef<'a, T> {
    type Item = T;
    fn into_data_ref(self) -> DataRef<'a, T> {
        self
    }
}

impl<'a, T> IntoDataRef<'a> for &'a [T] {
    type Item = T;
    fn into_data_ref(self) -> DataRef<'a, T> {
        DataRef::Borrowed(self)
    }
}

impl<'a, T> IntoDataRef<'a> for &'a Vec<T> {
    type Item = T;
    fn into_data_ref(self) -> DataRef<'a, T> {
        DataRef::Borrowed(self.as_slice())
    }
}

impl<'a, T> IntoDataRef<'a> for Vec<T> {
    type Item = T;
    fn into_data_ref(self) -> DataRef<'a, T> {
        DataRef::Owned(self.into())
    }
}

impl<'a, T, const N: usize> IntoDataRef<'a> for [T; N] {
    type Item = T;
    fn into_data_ref(self) -> DataRef<'a, T> {
        DataRef::Owned(Rc::from(self))
    }
}

impl<'a, T, const N: usize> IntoDataRef<'a> for &'a [T; N] {
    type Item = T;
    fn into_data_ref(self) -> DataRef<'a, T> {
        DataRef::Borrowed(self.as_slice())
    }
}

impl<'a, T> IntoDataRef<'a> for Rc<[T]> {
    type Item = T;
    fn into_data_ref(self) -> DataRef<'a, T> {
        DataRef::Owned(self)
    }
}

impl<'a, T> IntoDataRef<'a> for &'a Rc<[T]> {
    type Item = T;
    fn into_data_ref(self) -> DataRef<'a, T> {
        DataRef::Owned(Rc::clone(self))
    }
}

impl<'a, T> IntoDataRef<'a> for Data<T> {
    type Item = T;
    fn into_data_ref(self) -> DataRef<'a, T> {
        DataRef::Owned(self.0)
    }
}

impl<'a, T> IntoDataRef<'a> for &'a Data<T> {
    type Item = T;
    fn into_data_ref(self) -> DataRef<'a, T> {
        DataRef::Owned(Rc::clone(&self.0))
    }
}

impl<'a> IntoDataRef<'a> for Dataset {
    type Item = Row;
    fn into_data_ref(self) -> DataRef<'a, Row> {
        DataRef::Dataset(self, Dataset::rows)
    }
}

impl<'a> IntoDataRef<'a> for &'a Dataset {
    type Item = Row;
    fn into_data_ref(self) -> DataRef<'a, Row> {
        DataRef::Dataset(self.clone(), Dataset::rows)
    }
}

/// A named field accessor for dynamic [`Row`]/[`Dataset`] data.
///
/// Created with [`col`]. Reads the named column directly with zero row
/// reconstruction and carries the column name as the default axis/tip label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Col(pub SharedString);

/// Reference a named column in a dynamic [`Dataset`] / [`Row`].
pub fn col(name: impl IntoSharedString) -> Col {
    Col(name.into_shared())
}

/// Borrowed `&str` field accessor wrapper for structs with `String` fields.
///
/// Created with [`str_by`]: `str_by(|d: &Sale| d.region.as_str())`.
pub struct StrBy<F>(pub F);

/// Extract a borrowed `&str` field from `&T` without cloning.
pub fn str_by<T, F>(f: F) -> StrBy<F>
where
    F: Fn(&T) -> &str,
{
    StrBy(f)
}

/// Attach a human-readable channel label to any accessor (used for axis labels
/// and tooltip keys).
pub struct Named<A> {
    pub label: SharedString,
    pub inner: A,
}

/// Give a typed closure or accessor a display label for axes and tooltips.
pub fn named<A>(label: impl IntoSharedString, inner: A) -> Named<A> {
    Named {
        label: label.into_shared(),
        inner,
    }
}

/// Accessor marker representing the datum itself (for plain value slices like `[1.0, 2.0]`).
#[derive(Clone, Copy, Debug)]
pub struct Identity;

/// Read the datum itself as a channel value (for plain value slices or `Dataset::values_of`).
pub const fn identity() -> Identity {
    Identity
}

/// Accessor marker representing the datum's 0-based index in the data sequence.
#[derive(Clone, Copy, Debug)]
pub struct Index;

/// Read the datum's 0-based index as a channel value.
pub const fn index() -> Index {
    Index
}

/// Accessor marker representing a constant scalar value for every datum.
#[derive(Clone, Debug)]
pub struct Constant(pub Value);

/// Bind a channel to a constant scalar value for every datum.
pub fn constant(value: impl IntoValue) -> Constant {
    Constant(value.into_value())
}

/// Internal representation of a channel binding before materialization.
pub enum Accessor<'a, T> {
    /// Constant value for all rows.
    Constant(Value),
    /// Direct named column on a `Dataset` (zero-copy fast path).
    Column(SharedString),
    /// Datum's 0-based index (`$index`).
    Index,
    /// Datum itself on a `Dataset::values_of` (`$value`).
    ValueIdentity,
    /// Closure evaluated per `&T` during layer materialization, with optional display label.
    Eval {
        label: Option<SharedString>,
        func: Box<dyn Fn(&T, usize) -> Value + 'a>,
    },
}

impl<'a, T> Accessor<'a, T> {
    /// Build an accessor from a typed closure `|d| d.field` (full Rust type inference).
    pub fn from_fn<V: IntoValue>(f: impl Fn(&T) -> V + 'a) -> Self {
        Self::Eval {
            label: None,
            func: Box::new(move |row, _| f(row).into_value()),
        }
    }

    /// Build an accessor from a borrowed `&str` closure `|d| &d.name`.
    pub fn from_str_fn(f: impl Fn(&T) -> &str + 'a) -> Self {
        Self::Eval {
            label: None,
            func: Box::new(move |row, _| Value::text(f(row))),
        }
    }

    /// Build a named column accessor (`Row` / `Dataset` zero-copy fast path).
    pub fn column(name: impl IntoSharedString) -> Self {
        Self::Column(name.into_shared())
    }

    /// Attach a human-readable display label (for axes and tooltips).
    pub fn with_label(self, label: impl IntoSharedString) -> Self {
        match self {
            Self::Eval { func, .. } => Self::Eval {
                label: Some(label.into_shared()),
                func,
            },
            other => other,
        }
    }
}

/// Color channel binding on a typed layer before materialization.
pub enum ColorBinding<'a, T> {
    /// Constant color (or theme token).
    Constant(Color),
    /// Data-encoded color (passes through the plot's color scale).
    Scaled(Accessor<'a, T>),
    /// Direct per-datum color function (bypasses color scale).
    Direct(Box<dyn Fn(&T) -> Color + 'a>),
}

/// Numeric channel binding on a typed layer before materialization.
pub enum NumberBinding<'a, T> {
    /// Constant pixel/numeric value.
    Constant(f32),
    /// Data-encoded numeric channel (passes through the channel's scale, e.g. `r` scale).
    Scaled(Accessor<'a, T>),
    /// Direct per-datum numeric value (unscaled).
    Direct(Box<dyn Fn(&T) -> f32 + 'a>),
}

/// Filter predicate before materialization.
pub struct TypedFilter<'a, T>(pub Box<dyn Fn(&T) -> bool + 'a>);

/// Sort key extractor before materialization.
pub struct TypedSort<'a, T> {
    pub key: Accessor<'a, T>,
    pub descending: bool,
}

/// Materializes all typed bindings of a layer over `DataRef<'a, T>` into an
/// internal `Mark` + `Dataset`.
///
/// - When the data is already a `Dataset` and all bindings are `Col`/`Constant`/`Index`/`ValueIdentity`,
///   no rows are copied or allocated (preserving `Dataset::same_rows` identity).
/// - When the data is `&[T]` (or has non-`Col` closures on `Dataset`), bindings are
///   evaluated once into compact fields on materialized `Table` rows, keeping the
///   resulting `Mark` completely `'static`.
pub(crate) struct Materializer<'a, T> {
    pub data: DataRef<'a, T>,
    pub x: Option<Accessor<'a, T>>,
    pub y: Option<Accessor<'a, T>>,
    pub x1: Option<Accessor<'a, T>>,
    pub x2: Option<Accessor<'a, T>>,
    pub y1: Option<Accessor<'a, T>>,
    pub y2: Option<Accessor<'a, T>>,
    pub z: Option<Accessor<'a, T>>,
    pub px: Option<Accessor<'a, T>>,
    pub py: Option<Accessor<'a, T>>,
    pub fx: Option<Accessor<'a, T>>,
    pub fy: Option<Accessor<'a, T>>,
    pub path: Option<Accessor<'a, T>>,
    pub text: Option<Accessor<'a, T>>,
    pub symbol: Option<Accessor<'a, T>>,
    pub title: Option<Accessor<'a, T>>,
    pub src: Option<Accessor<'a, T>>,
    pub fill: Option<ColorBinding<'a, T>>,
    pub stroke: Option<ColorBinding<'a, T>>,
    pub r: Option<NumberBinding<'a, T>>,
    pub opacity: Option<NumberBinding<'a, T>>,
    pub fill_opacity: Option<NumberBinding<'a, T>>,
    pub stroke_opacity: Option<NumberBinding<'a, T>>,
    pub stroke_width: Option<NumberBinding<'a, T>>,
    pub font_size: Option<NumberBinding<'a, T>>,
    pub length: Option<NumberBinding<'a, T>>,
    pub rotate: Option<NumberBinding<'a, T>>,
    pub extra: Vec<(SharedString, Accessor<'a, T>)>,
    pub filter: Option<TypedFilter<'a, T>>,
    pub sort: Option<TypedSort<'a, T>>,
    pub density_weight: Option<Box<dyn Fn(&T) -> f64 + 'a>>,
}

impl<'a, T> Default for Materializer<'a, T> {
    fn default() -> Self {
        Self {
            data: DataRef::Empty,
            x: None,
            y: None,
            x1: None,
            x2: None,
            y1: None,
            y2: None,
            z: None,
            px: None,
            py: None,
            fx: None,
            fy: None,
            path: None,
            text: None,
            symbol: None,
            title: None,
            src: None,
            fill: None,
            stroke: None,
            r: None,
            opacity: None,
            fill_opacity: None,
            stroke_opacity: None,
            stroke_width: None,
            font_size: None,
            length: None,
            rotate: None,
            extra: Vec::new(),
            filter: None,
            sort: None,
            density_weight: None,
        }
    }
}

impl<'a, T> Materializer<'a, T> {
    pub fn with_data(data: DataRef<'a, T>) -> Self {
        Self {
            data,
            ..Self::default()
        }
    }

    fn needs_eval(&self) -> bool {
        let is_eval = |a: &Option<Accessor<'a, T>>| matches!(a, Some(Accessor::Eval { .. }));
        let is_color_eval = |c: &Option<ColorBinding<'a, T>>| {
            matches!(
                c,
                Some(ColorBinding::Scaled(Accessor::Eval { .. }))
                    | Some(ColorBinding::Direct(_))
            )
        };
        let is_num_eval = |n: &Option<NumberBinding<'a, T>>| {
            matches!(
                n,
                Some(NumberBinding::Scaled(Accessor::Eval { .. }))
                    | Some(NumberBinding::Direct(_))
            )
        };

        is_eval(&self.x)
            || is_eval(&self.y)
            || is_eval(&self.x1)
            || is_eval(&self.x2)
            || is_eval(&self.y1)
            || is_eval(&self.y2)
            || is_eval(&self.z)
            || is_eval(&self.px)
            || is_eval(&self.py)
            || is_eval(&self.fx)
            || is_eval(&self.fy)
            || is_eval(&self.path)
            || is_eval(&self.text)
            || is_eval(&self.symbol)
            || is_eval(&self.title)
            || is_eval(&self.src)
            || is_color_eval(&self.fill)
            || is_color_eval(&self.stroke)
            || is_num_eval(&self.r)
            || is_num_eval(&self.opacity)
            || is_num_eval(&self.fill_opacity)
            || is_num_eval(&self.stroke_opacity)
            || is_num_eval(&self.stroke_width)
            || is_num_eval(&self.font_size)
            || is_num_eval(&self.length)
            || is_num_eval(&self.rotate)
            || self
                .extra
                .iter()
                .any(|(_, a)| matches!(a, Accessor::Eval { .. }))
            || self.filter.is_some()
            || self.sort.as_ref().is_some_and(|s| matches!(s.key, Accessor::Eval { .. }))
            || self.density_weight.is_some()
    }

    /// Compile all typed bindings into `mark`.
    pub fn apply(mut self, mark: &mut crate::mark::Mark) {
        let data = std::mem::replace(&mut self.data, DataRef::Empty);

        // Fast path: dynamic `Dataset` with zero closures to evaluate.
        if let DataRef::Dataset(ref ds, _) = data
            && !self.needs_eval()
        {
            mark.data = Some(ds.clone());
            apply_static_bindings(self, mark);
            return;
        }

        match data {
            DataRef::Dataset(ds, project) => {
                // Keep all existing `Row` fields so `col("...")` bindings and
                // tooltips continue reading them alongside computed closures.
                let slice = project(&ds);
                let mut rows: Vec<Table> = ds.rows().to_vec();
                materialize_into_rows(slice, &mut rows, true, self, mark);
            }
            DataRef::Borrowed(slice) => {
                let mut rows: Vec<Table> = Vec::with_capacity(slice.len());
                materialize_into_rows(slice, &mut rows, false, self, mark);
            }
            DataRef::Owned(rc) => {
                let mut rows: Vec<Table> = Vec::with_capacity(rc.len());
                materialize_into_rows(&rc, &mut rows, false, self, mark);
            }
            DataRef::Empty => apply_static_bindings(self, mark),
        }
    }
}

fn static_channel<T>(acc: Accessor<'_, T>) -> Channel {
    match acc {
        Accessor::Constant(v) => Channel::Constant(v),
        Accessor::Column(name) => Channel::Field(name),
        Accessor::Index => Channel::index(),
        Accessor::ValueIdentity => Channel::identity(),
        Accessor::Eval { .. } => unreachable!("handled by materializer"),
    }
}

fn static_color<T>(binding: ColorBinding<'_, T>) -> ColorChannel {
    match binding {
        ColorBinding::Constant(c) => c.into_channel(),
        ColorBinding::Scaled(Accessor::Column(name)) => ColorChannel::Field(name),
        ColorBinding::Scaled(Accessor::ValueIdentity) => ColorChannel::identity(),
        ColorBinding::Scaled(Accessor::Index) => ColorChannel::Field(SharedString::new_static(INDEX)),
        ColorBinding::Scaled(Accessor::Constant(v)) => {
            ColorChannel::Value(Rc::new(move |_| v.clone()))
        }
        ColorBinding::Scaled(Accessor::Eval { .. }) | ColorBinding::Direct(_) => {
            unreachable!("handled by materializer")
        }
    }
}

fn static_number<T>(binding: NumberBinding<'_, T>) -> NumberChannel {
    match binding {
        NumberBinding::Constant(v) => NumberChannel::Constant(v),
        NumberBinding::Scaled(Accessor::Column(name)) => NumberChannel::Field(name),
        NumberBinding::Scaled(Accessor::ValueIdentity) => {
            NumberChannel::Field(SharedString::new_static(VALUE))
        }
        NumberBinding::Scaled(Accessor::Index) => {
            NumberChannel::Field(SharedString::new_static(INDEX))
        }
        NumberBinding::Scaled(Accessor::Constant(v)) => {
            let n = v.as_number().unwrap_or(f64::NAN);
            NumberChannel::Scaled(Rc::new(move |_| n))
        }
        NumberBinding::Scaled(Accessor::Eval { .. }) | NumberBinding::Direct(_) => {
            unreachable!("handled by materializer")
        }
    }
}

fn apply_series_from_color(mark: &mut crate::mark::Mark, color: &ColorChannel) {
    if let Some(field) = color.field()
        && mark.channels.z.is_none()
    {
        mark.channels.z = Some(Channel::Field(field.clone()));
        mark.implied_z = true;
    } else if let ColorChannel::Value(accessor) = color
        && mark.channels.z.is_none()
    {
        mark.channels.z = Some(Channel::Accessor(accessor.clone()));
        mark.implied_z = true;
    }
}

fn apply_static_bindings<T>(m: Materializer<'_, T>, mark: &mut crate::mark::Mark) {
    if let Some(a) = m.x {
        mark.channels.x = Some(static_channel(a));
    }
    if let Some(a) = m.y {
        mark.channels.y = Some(static_channel(a));
    }
    if let Some(a) = m.x1 {
        mark.channels.x1 = Some(static_channel(a));
    }
    if let Some(a) = m.x2 {
        mark.channels.x2 = Some(static_channel(a));
    }
    if let Some(a) = m.y1 {
        mark.channels.y1 = Some(static_channel(a));
    }
    if let Some(a) = m.y2 {
        mark.channels.y2 = Some(static_channel(a));
    }
    if let Some(a) = m.z {
        mark.implied_z = false;
        mark.channels.z = Some(static_channel(a));
    }
    if let Some(a) = m.px {
        mark.channels.px = Some(static_channel(a));
    }
    if let Some(a) = m.py {
        mark.channels.py = Some(static_channel(a));
    }
    if let Some(a) = m.fx {
        mark.fx = Some(static_channel(a));
    }
    if let Some(a) = m.fy {
        mark.fy = Some(static_channel(a));
    }
    if let Some(a) = m.path {
        mark.channels.path = Some(static_channel(a));
    }
    if let Some(a) = m.text {
        mark.channels.text = Some(static_channel(a));
    }
    if let Some(a) = m.symbol {
        mark.channels.symbol = Some(static_channel(a));
    }
    if let Some(a) = m.title {
        mark.channels.title = Some(static_channel(a));
    }
    if let Some(a) = m.src {
        mark.channels.src = Some(static_channel(a));
    }
    if let Some(c) = m.fill {
        let ch = static_color(c);
        apply_series_from_color(mark, &ch);
        mark.channels.fill = Some(ch);
    }
    if let Some(c) = m.stroke {
        let ch = static_color(c);
        apply_series_from_color(mark, &ch);
        mark.channels.stroke = Some(ch);
    }
    if let Some(n) = m.r {
        mark.channels.r = Some(static_number(n));
    }
    if let Some(n) = m.opacity {
        mark.channels.opacity = Some(static_number(n));
    }
    if let Some(n) = m.fill_opacity {
        mark.channels.fill_opacity = Some(static_number(n));
    }
    if let Some(n) = m.stroke_opacity {
        mark.channels.stroke_opacity = Some(static_number(n));
    }
    if let Some(n) = m.stroke_width {
        mark.channels.stroke_width = Some(static_number(n));
    }
    if let Some(n) = m.font_size {
        mark.channels.font_size = Some(static_number(n));
    }
    if let Some(n) = m.length {
        mark.length = Some(static_number(n));
    }
    if let Some(n) = m.rotate {
        mark.rotate = Some(static_number(n));
    }
    for (label, acc) in m.extra {
        mark.extra_channels.push((label, static_channel(acc)));
    }
    if let Some(sort) = m.sort {
        let field = match sort.key {
            Accessor::Column(name) => Some(name),
            Accessor::ValueIdentity => Some(SharedString::new_static(VALUE)),
            Accessor::Index => Some(SharedString::new_static(INDEX)),
            _ => None,
        };
        let reverse = mark.sort.as_ref().is_some_and(|s| s.reverse);
        mark.sort = Some(crate::mark::SortConfig {
            field,
            accessor: None,
            descending: sort.descending,
            reverse,
        });
    }
}

fn materialize_into_rows<T>(
    slice: &[T],
    existing_rows: &mut Vec<Table>,
    preserve_existing: bool,
    m: Materializer<'_, T>,
    mark: &mut crate::mark::Mark,
) {
    let n = slice.len();
    // Each row carries `$index` so `Plot<T>` can map hover/press back to `&T`.
    let mut row_fields: Vec<Vec<(SharedString, Value)>> = (0..n)
        .map(|i| vec![(SharedString::new_static(INDEX), Value::Number(i as f64))])
        .collect();

    let mut bind_accessor =
        |acc: Accessor<'_, T>, default_key: &'static str| -> Channel {
            match acc {
                Accessor::Constant(v) => Channel::Constant(v),
                Accessor::Column(name) => Channel::Field(name),
                Accessor::Index => Channel::index(),
                Accessor::ValueIdentity => Channel::identity(),
                Accessor::Eval { label, func } => {
                    let key = label.unwrap_or_else(|| SharedString::new_static(default_key));
                    for (i, item) in slice.iter().enumerate() {
                        row_fields[i].push((key.clone(), func(item, i)));
                    }
                    Channel::Field(key)
                }
            }
        };

    if let Some(a) = m.x {
        mark.channels.x = Some(bind_accessor(a, "$x"));
    }
    if let Some(a) = m.y {
        mark.channels.y = Some(bind_accessor(a, "$y"));
    }
    if let Some(a) = m.x1 {
        mark.channels.x1 = Some(bind_accessor(a, "$x1"));
    }
    if let Some(a) = m.x2 {
        mark.channels.x2 = Some(bind_accessor(a, "$x2"));
    }
    if let Some(a) = m.y1 {
        mark.channels.y1 = Some(bind_accessor(a, "$y1"));
    }
    if let Some(a) = m.y2 {
        mark.channels.y2 = Some(bind_accessor(a, "$y2"));
    }
    if let Some(a) = m.z {
        mark.implied_z = false;
        mark.channels.z = Some(bind_accessor(a, "$z"));
    }
    if let Some(a) = m.px {
        mark.channels.px = Some(bind_accessor(a, "$px"));
    }
    if let Some(a) = m.py {
        mark.channels.py = Some(bind_accessor(a, "$py"));
    }
    if let Some(a) = m.fx {
        mark.fx = Some(bind_accessor(a, "$fx"));
    }
    if let Some(a) = m.fy {
        mark.fy = Some(bind_accessor(a, "$fy"));
    }
    if let Some(a) = m.path {
        mark.channels.path = Some(bind_accessor(a, "$path"));
    }
    if let Some(a) = m.text {
        mark.channels.text = Some(bind_accessor(a, "$text"));
    }
    if let Some(a) = m.symbol {
        mark.channels.symbol = Some(bind_accessor(a, "$symbol"));
    }
    if let Some(a) = m.title {
        mark.channels.title = Some(bind_accessor(a, "$title"));
    }
    if let Some(a) = m.src {
        mark.channels.src = Some(bind_accessor(a, "$src"));
    }

    let mut bind_color = |binding: ColorBinding<'_, T>, default_key: &'static str| -> ColorChannel {
        match binding {
            ColorBinding::Constant(c) => c.into_channel(),
            ColorBinding::Scaled(acc) => match acc {
                Accessor::Column(name) => ColorChannel::Field(name),
                Accessor::ValueIdentity => ColorChannel::identity(),
                Accessor::Index => ColorChannel::Field(SharedString::new_static(INDEX)),
                Accessor::Constant(v) => ColorChannel::Value(Rc::new(move |_| v.clone())),
                Accessor::Eval { label, func } => {
                    let key = label.unwrap_or_else(|| SharedString::new_static(default_key));
                    for (i, item) in slice.iter().enumerate() {
                        row_fields[i].push((key.clone(), func(item, i)));
                    }
                    ColorChannel::Field(key)
                }
            },
            ColorBinding::Direct(func) => {
                let colors: Rc<Vec<Color>> = Rc::new(slice.iter().map(&*func).collect());
                ColorChannel::Accessor(Rc::new(move |row: &Table| {
                    let idx = row.number(INDEX).unwrap_or(0.0) as usize;
                    match colors.get(idx).copied() {
                        Some(Color::Hsla(c)) => c,
                        Some(Color::Current) => nsh_core::prelude::Hsla::black(),
                        Some(Color::Background) => nsh_core::prelude::Hsla::white(),
                        None => nsh_core::prelude::Hsla::transparent_black(),
                    }
                }))
            }
        }
    };

    if let Some(c) = m.fill {
        let ch = bind_color(c, "$fill");
        apply_series_from_color(mark, &ch);
        mark.channels.fill = Some(ch);
    }
    if let Some(c) = m.stroke {
        let ch = bind_color(c, "$stroke");
        apply_series_from_color(mark, &ch);
        mark.channels.stroke = Some(ch);
    }

    let mut bind_number =
        |binding: NumberBinding<'_, T>, default_key: &'static str| -> NumberChannel {
            match binding {
                NumberBinding::Constant(v) => NumberChannel::Constant(v),
                NumberBinding::Scaled(acc) => match acc {
                    Accessor::Column(name) => NumberChannel::Field(name),
                    Accessor::ValueIdentity => NumberChannel::Field(SharedString::new_static(VALUE)),
                    Accessor::Index => NumberChannel::Field(SharedString::new_static(INDEX)),
                    Accessor::Constant(v) => {
                        let num = v.as_number().unwrap_or(f64::NAN);
                        NumberChannel::Scaled(Rc::new(move |_| num))
                    }
                    Accessor::Eval { label, func } => {
                        let key = label.unwrap_or_else(|| SharedString::new_static(default_key));
                        for (i, item) in slice.iter().enumerate() {
                            row_fields[i].push((key.clone(), func(item, i)));
                        }
                        NumberChannel::Field(key)
                    }
                },
                NumberBinding::Direct(func) => {
                    let values: Rc<Vec<f32>> = Rc::new(slice.iter().map(&*func).collect());
                    NumberChannel::Accessor(Rc::new(move |row: &Table| {
                        let idx = row.number(INDEX).unwrap_or(0.0) as usize;
                        values.get(idx).copied().unwrap_or(f32::NAN)
                    }))
                }
            }
        };

    if let Some(n) = m.r {
        mark.channels.r = Some(bind_number(n, "$r"));
    }
    if let Some(n) = m.opacity {
        mark.channels.opacity = Some(bind_number(n, "$opacity"));
    }
    if let Some(n) = m.fill_opacity {
        mark.channels.fill_opacity = Some(bind_number(n, "$fill_opacity"));
    }
    if let Some(n) = m.stroke_opacity {
        mark.channels.stroke_opacity = Some(bind_number(n, "$stroke_opacity"));
    }
    if let Some(n) = m.stroke_width {
        mark.channels.stroke_width = Some(bind_number(n, "$stroke_width"));
    }
    if let Some(n) = m.font_size {
        mark.channels.font_size = Some(bind_number(n, "$font_size"));
    }
    if let Some(n) = m.length {
        mark.length = Some(bind_number(n, "$length"));
    }
    if let Some(n) = m.rotate {
        mark.rotate = Some(bind_number(n, "$rotate"));
    }
    for (idx, (label, acc)) in m.extra.into_iter().enumerate() {
        let ch = match acc {
            Accessor::Eval { func, .. } => {
                let key = SharedString::from(format!("$extra:{idx}"));
                for (i, item) in slice.iter().enumerate() {
                    row_fields[i].push((key.clone(), func(item, i)));
                }
                Channel::Field(key)
            }
            other => static_channel(other),
        };
        mark.extra_channels.push((label, ch));
    }

    if let Some(filter) = m.filter {
        let key = SharedString::new_static("$keep");
        for (i, item) in slice.iter().enumerate() {
            row_fields[i].push((key.clone(), Value::Bool((filter.0)(item))));
        }
        mark.filter = Some(crate::mark::RowFilter(Rc::new(|row: &Table| {
            matches!(row.get("$keep"), Some(Value::Bool(true)))
        })));
    }

    if let Some(sort) = m.sort {
        let key_field = match sort.key {
            Accessor::Column(name) => name,
            Accessor::ValueIdentity => SharedString::new_static(VALUE),
            Accessor::Index => SharedString::new_static(INDEX),
            Accessor::Constant(v) => {
                let key = SharedString::new_static("$sort");
                for row in &mut row_fields {
                    row.push((key.clone(), v.clone()));
                }
                key
            }
            Accessor::Eval { func, .. } => {
                let key = SharedString::new_static("$sort");
                for (i, item) in slice.iter().enumerate() {
                    row_fields[i].push((key.clone(), func(item, i)));
                }
                key
            }
        };
        let reverse = mark.sort.as_ref().is_some_and(|s| s.reverse);
        mark.sort = Some(crate::mark::SortConfig {
            field: Some(key_field),
            accessor: None,
            descending: sort.descending,
            reverse,
        });
    }

    if let Some(weight_fn) = m.density_weight {
        let key = SharedString::new_static("$weight");
        for (i, item) in slice.iter().enumerate() {
            row_fields[i].push((key.clone(), Value::number(weight_fn(item))));
        }
        let spec = mark.density.get_or_insert_with(Default::default);
        spec.weight = Some(Rc::new(|row: &Table| row.num("$weight")));
    }

    let rows: Vec<Table> = if preserve_existing {
        existing_rows
            .drain(..)
            .zip(row_fields)
            .map(|(mut row, extras)| {
                for (k, v) in extras {
                    row.set(k, v);
                }
                row
            })
            .collect()
    } else {
        row_fields.into_iter().map(Table::new).collect()
    };
    mark.data = Some(Dataset::from(rows));
}
