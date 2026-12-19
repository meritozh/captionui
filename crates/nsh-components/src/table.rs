//! Quiet Monograph data [`Table`] backed by [`nsh_base::Table`] semantic parts
//! (`10px` radius, uppercase monospace headers, tabular numerals, 1px horizontal
//! hairlines, zero vertical cell borders).

use nsh_core::prelude::*;

use crate::theme::{Theme, theme};

/// Horizontal alignment of a [`TableColumn`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TableAlign {
    #[default]
    Left,
    Right,
}

/// Column definition for [`Table`].
#[derive(Debug, Clone)]
pub struct TableColumn {
    pub title: SharedString,
    pub align: TableAlign,
    pub width: Option<f32>,
}

impl TableColumn {
    pub fn left(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            align: TableAlign::Left,
            width: None,
        }
    }

    pub fn right(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            align: TableAlign::Right,
            width: None,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

/// Clean desktop data table without vertical grid noise.
pub struct Table {
    columns: Vec<TableColumn>,
    rows: Vec<Vec<AnyElement>>,
    footer_rows: Vec<Vec<AnyElement>>,
    caption: Option<SharedString>,
    selected: Option<Signal<usize>>,
}

impl Table {
    pub fn new(columns: Vec<TableColumn>) -> Self {
        Self {
            columns,
            rows: Vec::new(),
            footer_rows: Vec::new(),
            caption: None,
            selected: None,
        }
    }

    /// Bind reactive row selection (clicking a row selects it).
    pub fn selected(mut self, selected: Signal<usize>) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Optional semantic caption below the table (`nsh_base::table_caption`).
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Append one row of elements matching the columns.
    pub fn row(mut self, cells: Vec<AnyElement>) -> Self {
        self.rows.push(cells);
        self
    }

    /// Append a semantic footer summary row (`nsh_base::table_footer`).
    pub fn footer_row(mut self, cells: Vec<AnyElement>) -> Self {
        self.footer_rows.push(cells);
        self
    }

    /// Helper to build a standard left-aligned text cell.
    pub fn text_cell(content: impl Into<SharedString>, primary: bool) -> AnyElement {
        text(content.into())
            .text_size(px(13.0))
            .font_weight(if primary {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            })
            .text_color(move || {
                let c = theme().colors;
                if primary {
                    c.on_surface
                } else {
                    c.on_surface_secondary
                }
            })
            .into_element()
    }

    /// Helper to build a right-aligned tabular numeric cell.
    pub fn numeric_cell(content: impl Into<SharedString>) -> AnyElement {
        text(content.into())
            .text_size(px(12.0))
            .font_family(move || theme().typography.font_mono)
            .tabular_nums()
            .text_color(move || theme().colors.on_surface)
            .into_element()
    }
}

impl IntoElement for Table {
    fn into_element(self) -> AnyElement {
        let selected = self.selected;
        let columns = self.columns;
        let row_count = self.rows.len();

        let mut header_row = nsh_base::table_row()
            .items_center()
            .w_full()
            .px(px(16.0))
            .py(px(10.0))
            .gap(px(16.0))
            .border_b_1()
            .border_color(move || theme().colors.border);

        for col in &columns {
            let mut head = nsh_base::table_head().flex_row().items_center();
            head = match col.width {
                Some(w) => head.w(px(w)),
                None => head.flex_1(),
            };
            if col.align == TableAlign::Right {
                head = head.justify_end();
            }
            header_row = header_row.child(
                head.child(
                    text(col.title.clone())
                        .text_size(px(10.0))
                        .font_family(move || theme().typography.font_mono)
                        .font_weight(FontWeight::MEDIUM)
                        .letter_spacing(px(1.0))
                        .text_color(move || theme().colors.on_surface_muted),
                ),
            );
        }

        let mut body = nsh_base::table_body().flex_col().w_full();

        for (idx, cells) in self.rows.into_iter().enumerate() {
            let mut inner = view()
                .flex_row()
                .items_center()
                .w_full()
                .px(px(16.0))
                .py(px(11.0))
                .gap(px(16.0));

            if idx + 1 < row_count {
                inner = inner
                    .border_b_1()
                    .border_color(move || theme().colors.border_subtle);
            }

            if let Some(sel) = selected {
                inner = inner
                    .cursor(Cursor::Pointer)
                    .bg(move || {
                        if sel.get() == idx {
                            if dark() {
                                theme().colors.surface_hover
                            } else {
                                theme().colors.surface_sunken
                            }
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }
                    })
                    .hover(move |s| {
                        s.bg(move || {
                            if sel.get() == idx {
                                if dark() {
                                    theme().colors.surface_hover
                                } else {
                                    theme().colors.surface_sunken
                                }
                            } else {
                                theme().colors.surface_hover
                            }
                        })
                    })
                    .on_press(move || sel.set(idx));
            }

            for (col_idx, cell_el) in cells.into_iter().enumerate() {
                let col = columns.get(col_idx);
                let mut cell = nsh_base::table_cell().flex_row().items_center();
                cell = match col.and_then(|c| c.width) {
                    Some(w) => cell.w(px(w)),
                    None => cell.flex_1(),
                };
                if col.is_some_and(|c| c.align == TableAlign::Right) {
                    cell = cell.justify_end();
                }
                inner = inner.child(cell.child(cell_el));
            }

            body = body.child(nsh_base::table_row().w_full().child(inner));
        }

        let mut table = nsh_base::table()
            .flex_col()
            .w_full()
            .overflow_hidden()
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border)
            .shadow(Theme::card_shadows())
            .child(nsh_base::table_header().w_full().child(header_row))
            .child(body);

        if !self.footer_rows.is_empty() {
            let mut footer = nsh_base::table_footer()
                .flex_col()
                .w_full()
                .bg(move || theme().colors.surface_sunken)
                .border_t_1()
                .border_color(move || theme().colors.border);
            for cells in self.footer_rows {
                let mut frow = view()
                    .flex_row()
                    .items_center()
                    .w_full()
                    .px(px(16.0))
                    .py(px(10.0))
                    .gap(px(16.0));
                for (col_idx, cell_el) in cells.into_iter().enumerate() {
                    let col = columns.get(col_idx);
                    let mut cell = nsh_base::table_cell().flex_row().items_center();
                    cell = match col.and_then(|c| c.width) {
                        Some(w) => cell.w(px(w)),
                        None => cell.flex_1(),
                    };
                    if col.is_some_and(|c| c.align == TableAlign::Right) {
                        cell = cell.justify_end();
                    }
                    frow = frow.child(cell.child(cell_el));
                }
                footer = footer.child(nsh_base::table_row().w_full().child(frow));
            }
            table = table.child(footer);
        }

        if let Some(caption) = self.caption {
            table = table.child(
                nsh_base::table_caption()
                    .w_full()
                    .px(px(16.0))
                    .py(px(8.0))
                    .border_t_1()
                    .border_color(move || theme().colors.border_subtle)
                    .child(
                        text(caption)
                            .text_size(px(11.5))
                            .text_color(move || theme().colors.on_surface_muted),
                    ),
            );
        }

        table.into_element()
    }
}