//! The title, subtitle and caption painters.

use nsh_core::prelude::{Bounds, FontWeight, Points as Pixels, point, px};

use crate::paint::{FontSpec, Label, PlotCanvas, TextAlign};
use crate::plot::Plot;
use crate::theme::PlotTheme;

impl Plot {
    /// Plot's `caption`, a figcaption below the plot, in the band
    /// [`Self::insets`] reserves at the figure's bottom.
    pub(super) fn paint_caption(
        &self,
        bounds: Bounds<Pixels>,
        theme: &PlotTheme,
        canvas: &mut PlotCanvas,
    ) {
        let Some(caption) = &self.caption else {
            return;
        };
        let label = Label::new(
            caption.clone(),
            theme.label_size,
            theme.label,
            FontWeight::NORMAL,
            FontSpec::new(theme.font_family.clone()),
        );
        let band = theme.label_size.0 + 8.;
        let y = bounds.size.height.0 - band + 4.;
        label.paint_at(
            bounds.origin + point(px(0.), px(y)),
            TextAlign::Left,
            None,
            canvas,
        );
    }

    pub(super) fn paint_title(
        &self,
        bounds: Bounds<Pixels>,
        theme: &PlotTheme,
        canvas: &mut PlotCanvas,
    ) {
        let Some(title) = &self.title.text else {
            return;
        };
        let font = FontSpec::new(theme.font_family.clone());
        let label = Label::new(
            title.clone(),
            theme.title_size,
            theme.title,
            FontWeight::SEMIBOLD,
            font.clone(),
        );
        label.paint_at(
            bounds.origin + point(px(12.), px(6.)),
            TextAlign::Left,
            None,
            canvas,
        );
        if let Some(subtitle) = &self.title.subtitle {
            let sub = Label::new(
                subtitle.clone(),
                theme.label_size,
                theme.label,
                FontWeight::NORMAL,
                font,
            );
            sub.paint_at(
                bounds.origin + point(px(12.), px(6. + theme.title_size.0 + 6.)),
                TextAlign::Left,
                None,
                canvas,
            );
        }
    }
}
