//! Observable Plot's documentation examples, ported to Native Shell (NSH):
//! the datasets, every gallery chart, and the native NSH docs app.

pub mod data;
pub mod docs;
pub mod examples;

pub use docs::{APP_ID, App, app_root};

use nsh_core::prelude::*;

#[native_module("nsh-plot/demo")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

/// What every example file uses.
pub mod prelude {
    pub use crate::data;
    pub use crate::examples::{Example, example};
    pub use chrono::Datelike;
    pub use nsh_plot::format::{format_number, format_time};
    pub use nsh_plot::mark::*;
    pub use nsh_plot::marks::*;
    pub use nsh_plot::{
        AxisAnchor, Channel, Dataset, GroupReducer, LabelAnchor, LegendPosition, NormalizeBasis,
        Offset, Plot, Reducer, ScaleType, Selector, StackOffset, StackOrder, Table, Thresholds,
        TreeLayout, TreeSort, TreeSpec, Value,
    };
    pub use nsh_plot::{ColorChannel, Geometry, NumberChannel};
}