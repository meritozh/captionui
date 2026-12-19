//! Virtualized interactive [`DataTable`] backed by [`nsh_base::DataTable`]
//! (sorting, column resizing/reordering, fixed columns, row/cell selection,
//! keyboard navigation, and Monograph tabular styling).

use std::rc::Rc;

pub use nsh_base::{
    DataTableAlign, DataTableColumn, DataTableRows, DataTableSelection, DataTableSort,
    DataTableSortDirection, DataTableStyles,
};
use nsh_base::data_table;
use nsh_core::{element::{Style, StyleRefinement}, prelude::*};

use crate::theme::{Theme, theme};

type SortChangeHandler = Rc<dyn Fn(&Option<DataTableSort>)>;

/// Virtualized high-density data table backed by [`nsh_base::DataTable`].
pub struct DataTable {
    columns: Vec<DataTableColumn>,
    rows: DataTableRows,
    row_height: f32,
    header_height: Option<f32>,
    height: f32,
    stripe: bool,
    row_selectable: bool,
    column_selectable: bool,
    cell_selectable: bool,
    resizable_columns: bool,
    movable_columns: bool,
    sort: Option<Signal<Option<DataTableSort>>>,
    selection: Option<Signal<Option<DataTableSelection>>>,
    accessibility_label: Option<SharedString>,
    on_sort_change: Option<SortChangeHandler>,
}

impl DataTable {
    pub fn new(columns: Vec<DataTableColumn>, rows: DataTableRows) -> Self {
        Self {
            columns,
            rows,
            row_height: 34.0,
            header_height: Some(34.0),
            height: 280.0,
            stripe: false,
            row_selectable: true,
            column_selectable: false,
            cell_selectable: false,
            resizable_columns: true,
            movable_columns: true,
            sort: None,
            selection: None,
            accessibility_label: None,
            on_sort_change: None,
        }
    }

    /// Convenience helper to create a left-aligned [`DataTableColumn`].
    pub fn column(key: impl Into<SharedString>, title: impl Into<SharedString>) -> DataTableColumn {
        let mut col = DataTableColumn::default();
        col.key = key.into();
        col.title = Some(title.into());
        col
    }

    /// Convenience helper to create a right-aligned numeric [`DataTableColumn`].
    pub fn numeric_column(
        key: impl Into<SharedString>,
        title: impl Into<SharedString>,
    ) -> DataTableColumn {
        let mut col = Self::column(key, title);
        col.align = DataTableAlign::End;
        col
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(120.0);
        self
    }

    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = height.max(24.0);
        self
    }

    pub fn header_height(mut self, height: f32) -> Self {
        self.header_height = Some(height.max(24.0));
        self
    }

    pub fn stripe(mut self, stripe: bool) -> Self {
        self.stripe = stripe;
        self
    }

    pub fn row_selectable(mut self, enabled: bool) -> Self {
        self.row_selectable = enabled;
        self
    }

    pub fn column_selectable(mut self, enabled: bool) -> Self {
        self.column_selectable = enabled;
        self
    }

    pub fn cell_selectable(mut self, enabled: bool) -> Self {
        self.cell_selectable = enabled;
        self
    }

    pub fn resizable_columns(mut self, enabled: bool) -> Self {
        self.resizable_columns = enabled;
        self
    }

    pub fn movable_columns(mut self, enabled: bool) -> Self {
        self.movable_columns = enabled;
        self
    }

    pub fn sort(mut self, sort: Signal<Option<DataTableSort>>) -> Self {
        self.sort = Some(sort);
        self
    }

    pub fn selection(mut self, selection: Signal<Option<DataTableSelection>>) -> Self {
        self.selection = Some(selection);
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn on_sort_change(mut self, handler: impl Fn(&Option<DataTableSort>) + 'static) -> Self {
        self.on_sort_change = Some(Rc::new(handler));
        self
    }
}

fn monograph_styles() -> DataTableStyles {
    let mut styles = DataTableStyles::default();
    styles.root = Some(
        Style::from(StyleRefinement::default()
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border)
            .shadow(Theme::card_shadows())
            ).into(),
    );
    styles.header = Some(
        Style::from(StyleRefinement::default()
            .bg(move || theme().colors.surface_sunken)
            .border_b_1()
            .border_color(move || theme().colors.border)
            ).into(),
    );
    styles.header_cell = Some(
        Style::from(StyleRefinement::default()
            .px(px(12.0))
            .text_size(px(11.0))
            .font_family(move || theme().typography.font_mono)
            .font_weight(FontWeight::MEDIUM)
            .text_color(move || theme().colors.on_surface_muted)
            ).into(),
    );
    styles.row = Some(
        Style::from(StyleRefinement::default()
            .border_b_1()
            .border_color(move || theme().colors.border_subtle)
            ).into(),
    );
    styles.row_odd = Some(Style::from(StyleRefinement::default().bg(move || theme().colors.surface)).into());
    styles.row_hover = Some(Style::from(StyleRefinement::default().bg(move || theme().colors.surface_hover)).into());
    styles.row_selected = Some(
        Style::from(StyleRefinement::default()
            .bg(move || {
                let c = theme().colors;
                if dark() {
                    c.surface_hover
                } else {
                    c.surface_sunken
                }
            })
            ).into(),
    );
    styles.cell = Some(
        Style::from(StyleRefinement::default()
            .px(px(12.0))
            .text_size(px(13.0))
            .tabular_nums()
            .text_color(move || theme().colors.on_surface)
            ).into(),
    );
    styles.cell_selected = Some(
        Style::from(StyleRefinement::default()
            .bg(move || theme().colors.accent_halo)
            ).into(),
    );
    styles.resize_handle = Some(Style::from(StyleRefinement::default().bg(move || theme().colors.border)).into());
    styles.fixed_edge = Some(Style::from(StyleRefinement::default().bg(move || theme().colors.border)).into());
    styles.selection_outline = Some(
        Style::from(StyleRefinement::default()
            .border_1()
            .border_color(move || theme().colors.accent_text)
            ).into(),
    );
    styles
}

impl IntoElement for DataTable {
    fn into_element(self) -> AnyElement {
        let mut el = data_table()
            .columns(self.columns)
            .data(self.rows)
            .row_height(px(self.row_height))
            .stripe(self.stripe)
            .row_selectable(self.row_selectable)
            .column_selectable(self.column_selectable)
            .cell_selectable(self.cell_selectable)
            .resizable_columns(self.resizable_columns)
            .movable_columns(self.movable_columns)
            .accessibility_label(self.accessibility_label)
            .styles(monograph_styles())
            .w_full()
            .h(px(self.height));

        if let Some(hh) = self.header_height {
            el = el.header_height(Some(px(hh)));
        }
        if let Some(sort) = self.sort {
            let cb = self.on_sort_change;
            el = el
                .sort(move || sort.get())
                .on_sort_change(move |next: &Option<DataTableSort>| {
                    sort.set(next.clone());
                    if let Some(f) = &cb {
                        f(next);
                    }
                });
        } else if let Some(cb) = self.on_sort_change {
            el = el.on_sort_change(move |next: &Option<DataTableSort>| cb(next));
        }
        if let Some(sel) = self.selection {
            el = el
                .selection(move || sel.get())
                .on_selection_change(move |next: &Option<DataTableSelection>| sel.set(*next));
        }

        el.into_element()
    }
}