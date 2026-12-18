//! Cardless 1px-hairline KPI [`StatStrip`] with tabular monospace figures.

use nsh_core::prelude::*;

use crate::theme::theme;

/// Visual emphasis of a [`StatItem`]'s numeric readout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatTone {
    #[default]
    Default,
    Accent,
    Vermilion,
}

/// One metric cell inside a [`StatStrip`].
pub struct StatItem {
    label: SharedString,
    value: SharedString,
    note: Option<SharedString>,
    tone: StatTone,
}

impl StatItem {
    pub fn new(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            note: None,
            tone: StatTone::Default,
        }
    }

    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn tone(mut self, tone: StatTone) -> Self {
        self.tone = tone;
        self
    }
}

/// Cardless horizontal KPI strip framed only by top and bottom 1px hairlines.
pub struct StatStrip {
    items: Vec<StatItem>,
}

impl StatStrip {
    pub fn new(items: Vec<StatItem>) -> Self {
        Self { items }
    }
}

impl IntoElement for StatStrip {
    fn into_element(self) -> AnyElement {
        let mut row = view()
            .flex_row()
            .items_start()
            .w_full()
            .py(px(18.0))
            .gap(px(28.0))
            .border_t_1()
            .border_b_1()
            .border_color(move || theme().colors.border);

        for item in self.items {
            let tone = item.tone;
            let mut col = view()
                .flex_col()
                .flex_1()
                .gap(px(6.0))
                .child(
                    text(item.label)
                        .text_size(px(10.0))
                        .font_family(move || theme().typography.font_mono)
                        .font_weight(FontWeight::MEDIUM)
                        .letter_spacing(px(1.1))
                        .text_color(move || theme().colors.on_surface_muted),
                )
                .child(
                    text(item.value)
                        .text_size(px(22.0))
                        .font_family(move || theme().typography.font_mono)
                        .font_weight(FontWeight::MEDIUM)
                        .tabular_nums()
                        .text_color(move || {
                            let c = theme().colors;
                            match tone {
                                StatTone::Default => c.on_surface,
                                StatTone::Accent => c.accent_text,
                                StatTone::Vermilion => c.vermilion,
                            }
                        }),
                );

            if let Some(note) = item.note {
                col = col.child(
                    text(note)
                        .text_size(px(11.0))
                        .text_color(move || theme().colors.on_surface_muted),
                );
            }
            row = row.child(col);
        }

        row.into_element()
    }
}