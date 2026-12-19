//! Searchable [`EmojiPicker`] backed by [`nsh_base::EmojiPicker`] with
//! Monograph concentric search bar, quiet group headers, and crisp hover/focus
//! cell framing.

use std::rc::Rc;

pub use nsh_base::{EmojiEntry, EmojiGroupId, EmojiSkinTone};
use nsh_base::{EmojiPickerEvent, emoji_picker};
use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::theme::{Theme, theme};

type EmojiSelectHandler = Rc<dyn Fn(&SharedString)>;

/// Searchable emoji picker surface backed by [`nsh_base::EmojiPicker`].
pub struct EmojiPicker {
    columns: u32,
    searchable: bool,
    skin_tone: EmojiSkinTone,
    placeholder: SharedString,
    height: f32,
    on_select: Option<EmojiSelectHandler>,
}

impl Default for EmojiPicker {
    fn default() -> Self {
        Self::new()
    }
}

impl EmojiPicker {
    pub fn new() -> Self {
        Self {
            columns: 8,
            searchable: true,
            skin_tone: EmojiSkinTone::None,
            placeholder: SharedString::new_static("搜索表情..."),
            height: 280.0,
            on_select: None,
        }
    }

    pub fn columns(mut self, columns: u32) -> Self {
        self.columns = columns.clamp(4, 12);
        self
    }

    pub fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    pub fn skin_tone(mut self, skin_tone: EmojiSkinTone) -> Self {
        self.skin_tone = skin_tone;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(180.0);
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&SharedString) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for EmojiPicker {
    fn into_element(self) -> AnyElement {
        let mut el = emoji_picker()
            .columns(self.columns)
            .searchable(self.searchable)
            .skin_tone(self.skin_tone)
            .placeholder(Some(self.placeholder))
            .search_bar_style(|s| {
                s.flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .h(px(34.0))
                    .px(px(10.0))
                    .mb(px(8.0))
                    .rounded(move || theme().radii.sm)
                    .bg(move || theme().colors.surface_sunken)
                    .border_1()
                    .border_color(move || theme().colors.border)
            })
            .search_prefix(
                icon(Lucide::Search)
                    .size(px(13.0))
                    .text_color(move || theme().colors.on_surface_muted),
            )
            .search_style(|s| {
                s.flex_1()
                    .h_full()
                    .bg(AdaptiveColor::TRANSPARENT)
                    .border(px(0.0))
                    .text_size(px(12.5))
                    .text_color(move || theme().colors.on_surface)
                    .placeholder_color(move || theme().colors.on_surface_muted)
            })
            .list_style(|s| s.flex_1().w_full())
            .row_style(|s| s.flex_row().items_center().gap(px(2.0)))
            .group_style(|s| {
                s.px(px(6.0))
                    .py(px(6.0))
                    .text_size(px(10.0))
                    .font_family(move || theme().typography.font_mono)
                    .letter_spacing(px(1.0))
                    .text_color(move || theme().colors.on_surface_muted)
            })
            .item_class(Some(SharedString::new_static(
                "hover:bg-accent focus:bg-accent",
            )))
            .item_style(|s| {
                s.flex_1()
                    .h(px(34.0))
                    .items_center()
                    .justify_center()
                    .rounded(move || theme().radii.sm)
                    .cursor(Cursor::Pointer)
                    .text_size(px(18.0))
            })
            .empty(
                view()
                    .py(px(20.0))
                    .items_center()
                    .justify_center()
                    .child(
                        text("无匹配表情")
                            .text_size(px(12.0))
                            .text_color(move || theme().colors.on_surface_muted),
                    ),
            )
            .flex_col()
            .w(px(312.0))
            .h(px(self.height))
            .p(px(10.0))
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border)
            .shadow(Theme::card_shadows());

        if let Some(cb) = self.on_select {
            el = el.on_select(move |ev: &EmojiPickerEvent| {
                if let EmojiPickerEvent::Select(emoji, _, _, _) = ev {
                    cb(emoji);
                }
            });
        }

        el.into_element()
    }
}