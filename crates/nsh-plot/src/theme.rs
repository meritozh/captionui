//! The plot's theme: the colors, fonts and spacing it draws its frame, axes,
//! grid and legends with.
//!
//! Plot has no theme of its own beyond CSS variables; an NSH application has
//! `nsh_base::theme::Theme`, so [`PlotTheme`] projects those semantic tokens
//! (resolved for the active light/dark appearance) and keeps the plotting code
//! independent of any component library.

use nsh_base::Theme;
use nsh_core::prelude::{AdaptiveColor, Hsla, Points, SharedString, px};

use crate::scale::ColorRange;

/// The tokens a plot draws with.
#[derive(Clone, Debug, PartialEq)]
pub struct PlotTheme {
    /// The plot's background.
    pub background: Hsla,
    /// Axis lines and grid lines.
    pub grid: Hsla,
    /// The axis line itself, where it is drawn.
    pub axis: Hsla,
    /// Tick and axis labels.
    pub label: Hsla,
    /// The title's text.
    pub title: Hsla,
    /// The tooltip's background.
    pub tooltip_background: Hsla,
    /// The tooltip's border.
    pub tooltip_border: Hsla,
    /// The tooltip's title text.
    pub tooltip_foreground: Hsla,
    /// The tooltip's secondary text.
    pub tooltip_muted: Hsla,
    /// The categorical palette a series is colored from (Observable10 by default).
    pub palette: Vec<Hsla>,
    /// The sequential ramp a quantitative color channel is interpolated through.
    pub sequential: Vec<Hsla>,
    /// The color a mark draws in when it names no color of its own (`currentColor`).
    pub mark_color: Hsla,
    /// The grid line dash, in points; empty for a solid line.
    pub grid_dash: Vec<Points>,
    /// The font the labels use.
    pub font_family: SharedString,
    /// The axis and tick label size.
    pub label_size: Points,
    /// The title's size.
    pub title_size: Points,
    /// The stroke width of an axis or grid line.
    pub line_width: Points,
}

fn resolve(color: AdaptiveColor, is_dark: bool) -> Hsla {
    if is_dark { color.dark } else { color.light }
}

impl Default for PlotTheme {
    fn default() -> Self {
        Self::from_theme(&Theme::default(), false)
    }
}

impl PlotTheme {
    /// Project an NSH [`Theme`] onto a plot theme for the given appearance.
    pub fn from_theme(theme: &Theme, is_dark: bool) -> Self {
        let bg = resolve(theme.background, is_dark);
        let fg = resolve(theme.foreground, is_dark);
        let chart_colors = vec![
            resolve(theme.chart_1, is_dark),
            resolve(theme.chart_2, is_dark),
            resolve(theme.chart_3, is_dark),
            resolve(theme.chart_4, is_dark),
            resolve(theme.chart_5, is_dark),
        ];
        Self {
            background: bg,
            grid: Hsla {
                a: fg.a * 0.1,
                ..fg
            },
            axis: fg,
            label: fg,
            title: fg,
            tooltip_background: resolve(theme.popover, is_dark),
            tooltip_border: resolve(theme.border, is_dark),
            tooltip_foreground: resolve(theme.popover_foreground, is_dark),
            tooltip_muted: resolve(theme.muted_foreground, is_dark),
            palette: ColorRange::observable10_colors(),
            sequential: chart_colors,
            mark_color: fg,
            grid_dash: Vec::new(),
            font_family: theme.font_sans.clone().unwrap_or_default(),
            // Plot's default font is 10px.
            label_size: px(10.),
            title_size: px(13.),
            line_width: px(1.),
        }
    }

    /// The active NSH theme's plot tokens (reactively tracking both theme
    /// tokens and dark/light appearance when inside an NSH engine; falling back
    /// to the default light theme outside an engine).
    pub fn current() -> Self {
        if nsh_core::prelude::try_os().is_some() {
            let t = nsh_base::theme();
            let is_dark = nsh_core::prelude::dark();
            Self::from_theme(&t, is_dark)
        } else {
            Self::default()
        }
    }

    /// The palette color at `index`, cycling.
    pub fn palette_color(&self, index: usize) -> Hsla {
        if self.palette.is_empty() {
            return Hsla::default();
        }
        self.palette[index % self.palette.len()]
    }

    /// The ramp a continuous color channel interpolates through.
    pub fn sequential_range(&self) -> ColorRange {
        if self.sequential.len() >= 2 {
            return ColorRange::Continuous(self.sequential.clone());
        }
        let base = self.palette_color(0);
        ColorRange::Continuous(vec![
            Hsla { l: 0.92, ..base },
            base,
            Hsla { l: 0.35, ..base },
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_cycles() {
        let theme = PlotTheme {
            palette: vec![Hsla::default(), Hsla::default()],
            ..PlotTheme::default()
        };
        assert_eq!(theme.palette_color(0), theme.palette_color(2));
        assert_eq!(theme.palette_color(3), theme.palette[1]);
    }
}