//! Monograph [`ColorPicker`] composing [`nsh_base::ColorPicker`],
//! [`nsh_base::ColorArea`], [`nsh_base::ColorSlider`], [`nsh_base::ColorField`],
//! [`nsh_base::ColorSwatch`], and [`nsh_base::ColorEyeDropper`].

pub use nsh_base::{ColorChannel, ColorFormat, ColorSpace};
use nsh_base::{
    ColorPickerEvent, color_area, color_eye_dropper, color_field, color_picker, color_slider,
    color_swatch,
};
use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::theme::{AccentPreset, Theme, theme};

/// Complete Monograph color picker backed by [`nsh_base::ColorPicker`] and all
/// of its interactive parts.
pub struct ColorPicker {
    value: Signal<Hsla>,
    format: ColorFormat,
    show_alpha: bool,
    show_eye_dropper: bool,
    presets: Vec<Hsla>,
    disabled: bool,
}

impl ColorPicker {
    pub fn new(value: Signal<Hsla>) -> Self {
        let presets = AccentPreset::ALL
            .iter()
            .map(|p| Hsla::from(rgb(p.seed())))
            .collect();
        Self {
            value,
            format: ColorFormat::Hex,
            show_alpha: true,
            show_eye_dropper: true,
            presets,
            disabled: false,
        }
    }

    pub fn format(mut self, format: ColorFormat) -> Self {
        self.format = format;
        self
    }

    pub fn show_alpha(mut self, show: bool) -> Self {
        self.show_alpha = show;
        self
    }

    pub fn show_eye_dropper(mut self, show: bool) -> Self {
        self.show_eye_dropper = show;
        self
    }

    pub fn presets(mut self, presets: Vec<Hsla>) -> Self {
        self.presets = presets;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl IntoElement for ColorPicker {
    fn into_element(self) -> AnyElement {
        let value = self.value;
        let disabled = self.disabled;
        let checker = move || {
            let b = theme().colors.border;
            if dark() { b.dark } else { b.light }
        };

        let area = color_area()
            .accessibility_label(Some(SharedString::new_static("饱和度与亮度")))
            .fill_thumb(true)
            .panel_style(|s| {
                s.rounded(move || theme().radii.sm)
                    .border_1()
                    .border_color(move || theme().colors.border)
            })
            .thumb_class(Some(SharedString::new_static(
                "focus-visible:ring-[3px] focus-visible:ring-ring/30",
            )))
            .thumb_style(|s| {
                s.w(px(16.0))
                    .h(px(16.0))
                    .rounded(px(9999.0))
                    .border(px(2.0))
                    .border_color(AdaptiveColor::rgb(0xFFFFFF, 0xFFFFFF))
                    .shadow(Theme::card_shadows())
            })
            .relative()
            .w_full()
            .h(px(156.0));

        let hue_slider = color_slider()
            .color_space(ColorSpace::Hsb)
            .channel(ColorChannel::Hue)
            .accessibility_label(Some(SharedString::new_static("色相")))
            .fill_thumb(true)
            .track_style(|s| {
                s.w_full()
                    .h(px(10.0))
                    .rounded(px(9999.0))
                    .border_1()
                    .border_color(move || theme().colors.border)
            })
            .thumb_class(Some(SharedString::new_static(
                "focus-visible:ring-[3px] focus-visible:ring-ring/30",
            )))
            .thumb_style(|s| {
                s.w(px(16.0))
                    .h(px(16.0))
                    .rounded(px(9999.0))
                    .border(px(2.0))
                    .border_color(AdaptiveColor::rgb(0xFFFFFF, 0xFFFFFF))
                    .shadow(Theme::card_shadows())
            })
            .relative()
            .w_full()
            .h(px(20.0))
            .px(px(8.0))
            .justify_center();

        let alpha_slider = color_slider()
            .color_space(ColorSpace::Hsb)
            .channel(ColorChannel::Alpha)
            .accessibility_label(Some(SharedString::new_static("不透明度")))
            .fill_thumb(true)
            .checkerboard_color(move || Some(checker()))
            .track_style(|s| {
                s.w_full()
                    .h(px(10.0))
                    .rounded(px(9999.0))
                    .border_1()
                    .border_color(move || theme().colors.border)
            })
            .thumb_class(Some(SharedString::new_static(
                "focus-visible:ring-[3px] focus-visible:ring-ring/30",
            )))
            .thumb_style(|s| {
                s.w(px(16.0))
                    .h(px(16.0))
                    .rounded(px(9999.0))
                    .border(px(2.0))
                    .border_color(AdaptiveColor::rgb(0xFFFFFF, 0xFFFFFF))
                    .shadow(Theme::card_shadows())
            })
            .relative()
            .w_full()
            .h(px(20.0))
            .px(px(8.0))
            .justify_center();

        let preview = color_swatch()
            .checkerboard_color(move || Some(checker()))
            .w(px(32.0))
            .h(px(32.0))
            .rounded(move || theme().radii.sm)
            .border_1()
            .border_color(move || theme().colors.border);

        let hex_field = color_field()
            .format(self.format)
            .accessibility_label(Some(SharedString::new_static("色值")))
            .flex_1()
            .h(px(32.0))
            .px(px(10.0))
            .rounded(move || theme().radii.sm)
            .border_1()
            .border_color(move || theme().colors.border_control)
            .bg(move || {
                let c = theme().colors;
                if dark() {
                    c.surface_sunken
                } else {
                    c.surface_raised
                }
            })
            .text_size(px(12.0))
            .font_family(move || theme().typography.font_mono)
            .tabular_nums()
            .text_color(move || theme().colors.on_surface)
            .focus(|f| {
                f.border_color(move || theme().colors.accent_text)
                    .ring(px(3.0))
                    .ring_color(move || theme().colors.accent_halo)
            });

        let mut field_row = view()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .child(preview)
            .child(hex_field);

        if self.show_eye_dropper {
            field_row = field_row.child(
                color_eye_dropper()
                    .accessibility_label(Some(SharedString::new_static("屏幕取色")))
                    .w(px(32.0))
                    .h(px(32.0))
                    .items_center()
                    .justify_center()
                    .rounded(move || theme().radii.sm)
                    .border_1()
                    .border_color(move || theme().colors.border)
                    .bg(move || theme().colors.surface_raised)
                    .cursor(Cursor::Pointer)
                    .hover(|s| s.bg(move || theme().colors.surface_hover))
                    .focus_visible(|s| {
                        s.border_color(move || theme().colors.accent_text)
                            .ring(px(3.0))
                            .ring_color(move || theme().colors.accent_halo)
                    })
                    .child(
                        icon(Lucide::Pipette)
                            .size(px(14.0))
                            .text_color(move || theme().colors.on_surface),
                    ),
            );
        }

        let mut body = view()
            .flex_col()
            .gap(px(12.0))
            .p(px(14.0))
            .w(px(272.0))
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border)
            .shadow(Theme::card_shadows())
            .when(disabled, |v| v.opacity(0.45))
            .child(area)
            .child(hue_slider);

        if self.show_alpha {
            body = body.child(alpha_slider);
        }
        body = body.child(field_row);

        if !self.presets.is_empty() {
            let mut swatches = view().flex_row().flex_wrap().items_center().gap(px(6.0));
            for preset in self.presets {
                swatches = swatches.child(
                    color_swatch()
                        .color(Some(preset))
                        .checkerboard_color(move || Some(checker()))
                        .selected_style(|s| {
                            s.ring(px(2.0))
                                .ring_color(move || theme().colors.on_surface)
                        })
                        .w(px(22.0))
                        .h(px(22.0))
                        .rounded(move || theme().radii.xs)
                        .border_1()
                        .border_color(move || theme().colors.border)
                        .cursor(Cursor::Pointer)
                        .focus_visible(|s| {
                            s.ring(px(3.0))
                                .ring_color(move || theme().colors.accent_halo)
                        }),
                );
            }
            body = body.child(
                view()
                    .pt(px(8.0))
                    .border_t_1()
                    .border_color(move || theme().colors.border_subtle)
                    .child(swatches),
            );
        }

        color_picker()
            .value(move || Some(value.get()))
            .format(self.format)
            .disabled(disabled)
            .on_change(move |ev: &ColorPickerEvent| {
                if let ColorPickerEvent::Change(color, _) = *ev {
                    value.set(color);
                }
            })
            .child(body)
            .into_element()
    }
}