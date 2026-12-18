//! Containment [`Card`], pure-color [`PigmentPlate`], and 1px hairline [`Divider`].

use nsh_core::prelude::*;

use crate::theme::{Theme, theme};

/// Surface treatment of a [`Card`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CardVariant {
    /// Raised paper surface with 1px hairline and physical rim (default).
    #[default]
    Raised,
    /// Recessed sunken tray for secondary grouping.
    Sunken,
    /// Transparent canvas surface framed only by a 1px hairline.
    Outline,
}

/// A `10px`-radius containment surface with 1px hairline and physical rim.
/// Use only where grouping genuinely requires containment; prefer open canvas
/// with [`Divider`] hairlines first.
pub struct Card {
    variant: CardVariant,
    padding: f32,
    gap: f32,
    children: Vec<AnyElement>,
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

impl Card {
    pub fn new() -> Self {
        Self {
            variant: CardVariant::Raised,
            padding: 24.0,
            gap: 16.0,
            children: Vec::new(),
        }
    }

    pub fn variant(mut self, variant: CardVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_element());
        self
    }
}

impl IntoElement for Card {
    fn into_element(self) -> AnyElement {
        let variant = self.variant;
        let mut el = view()
            .flex_col()
            .p(px(self.padding))
            .gap(px(self.gap))
            .rounded(move || theme().radii.lg)
            .bg(move || {
                let c = theme().colors;
                match variant {
                    CardVariant::Raised => c.surface_raised,
                    CardVariant::Sunken => c.surface_sunken,
                    CardVariant::Outline => AdaptiveColor::TRANSPARENT,
                }
            })
            .border_1()
            .border_color(move || theme().colors.border);

        if variant == CardVariant::Raised {
            el = el.shadow(Theme::card_shadows());
        }

        for child in self.children {
            el = el.child(child);
        }
        el.into_element()
    }
}

/// Pigment fill tone of a [`PigmentPlate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PigmentTone {
    /// Active swappable mineral accent (Klein Blue by default).
    #[default]
    Accent,
    /// High-contrast monochrome ink plate.
    Ink,
    /// Editorial Vermilion plate.
    Vermilion,
}

/// A `14px`-radius solid pigment plate for rare focal callouts or intentional
/// empty states, with reversed high-contrast copy.
pub struct PigmentPlate {
    tone: PigmentTone,
    eyebrow: Option<SharedString>,
    eyebrow_trailing: Option<SharedString>,
    headline: Option<SharedString>,
    body: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl Default for PigmentPlate {
    fn default() -> Self {
        Self::new()
    }
}

impl PigmentPlate {
    pub fn new() -> Self {
        Self {
            tone: PigmentTone::Accent,
            eyebrow: None,
            eyebrow_trailing: None,
            headline: None,
            body: None,
            children: Vec::new(),
        }
    }

    pub fn tone(mut self, tone: PigmentTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn eyebrow(mut self, label: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(label.into());
        self
    }

    pub fn eyebrow_trailing(mut self, label: impl Into<SharedString>) -> Self {
        self.eyebrow_trailing = Some(label.into());
        self
    }

    pub fn headline(mut self, headline: impl Into<SharedString>) -> Self {
        self.headline = Some(headline.into());
        self
    }

    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
        self.body = Some(body.into());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_element());
        self
    }
}

impl IntoElement for PigmentPlate {
    fn into_element(self) -> AnyElement {
        let tone = self.tone;
        let fg = move || {
            let c = theme().colors;
            match tone {
                PigmentTone::Accent => c.on_accent,
                PigmentTone::Ink => c.on_ink_action,
                PigmentTone::Vermilion => c.on_vermilion,
            }
        };

        let mut plate = view()
            .flex_col()
            .justify_between()
            .p(px(28.0))
            .gap(px(18.0))
            .rounded(move || theme().radii.xl)
            .bg(move || {
                let c = theme().colors;
                match tone {
                    PigmentTone::Accent => c.accent,
                    PigmentTone::Ink => c.ink_action,
                    PigmentTone::Vermilion => c.vermilion,
                }
            })
            .shadow(Theme::solid_button_shadows());

        if self.eyebrow.is_some() || self.eyebrow_trailing.is_some() {
            let mut top = view()
                .flex_row()
                .items_center()
                .justify_between()
                .pb(px(12.0))
                .border_b_1()
                .border_color(AdaptiveColor::new(rgba(0xFAF9F62E), rgba(0x8A90A038)));

            if let Some(left) = self.eyebrow {
                top = top.child(
                    text(left)
                        .text_size(px(10.0))
                        .font_family(move || theme().typography.font_mono)
                        .font_weight(FontWeight::MEDIUM)
                        .letter_spacing(px(1.0))
                        .tabular_nums()
                        .text_color(fg)
                        .opacity(0.82),
                );
            }
            if let Some(right) = self.eyebrow_trailing {
                top = top.child(
                    text(right)
                        .text_size(px(10.0))
                        .font_family(move || theme().typography.font_mono)
                        .font_weight(FontWeight::MEDIUM)
                        .letter_spacing(px(1.0))
                        .tabular_nums()
                        .text_color(fg)
                        .opacity(0.82),
                );
            }
            plate = plate.child(top);
        }

        let mut body_col = view().flex_col().gap(px(8.0));
        if let Some(headline) = self.headline {
            body_col = body_col.child(
                text(headline)
                    .text_size(px(28.0))
                    .font_weight(FontWeight::MEDIUM)
                    .tabular_nums()
                    .text_color(fg),
            );
        }
        if let Some(body) = self.body {
            body_col = body_col.child(
                text(body)
                    .text_size(px(13.0))
                    .text_color(fg)
                    .opacity(0.88),
            );
        }
        plate = plate.child(body_col);

        for child in self.children {
            plate = plate.child(child);
        }

        plate.into_element()
    }
}

/// Orientation of a 1px hairline [`Divider`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DividerAxis {
    #[default]
    Horizontal,
    Vertical,
}

/// A subtle 1px hairline rule separating cardless open sections.
pub struct Divider {
    axis: DividerAxis,
    subtle: bool,
}

impl Divider {
    pub fn horizontal() -> Self {
        Self {
            axis: DividerAxis::Horizontal,
            subtle: false,
        }
    }

    pub fn vertical() -> Self {
        Self {
            axis: DividerAxis::Vertical,
            subtle: false,
        }
    }

    pub fn subtle(mut self) -> Self {
        self.subtle = true;
        self
    }
}

impl IntoElement for Divider {
    fn into_element(self) -> AnyElement {
        let subtle = self.subtle;
        let base = match self.axis {
            DividerAxis::Horizontal => view().w_full().h(px(1.0)),
            DividerAxis::Vertical => view().h_full().w(px(1.0)),
        };
        base.bg(move || {
            let c = theme().colors;
            if subtle { c.border_subtle } else { c.border }
        })
        .into_element()
    }
}