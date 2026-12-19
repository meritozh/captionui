//! Searchable [`EmojiPicker`] backed by [`nsh_base::EmojiPicker`] with
//! Monograph concentric search bar, quiet group headers, crisp hover/focus
//! cell framing, and automatic platform `emoji_version` filtering so glyphs
//! unsupported by the host OS emoji font are omitted.

use std::rc::Rc;

pub use nsh_base::{EmojiEntry, EmojiGroupId, EmojiSkinTone};
use nsh_base::{EmojiPickerEvent, emoji_picker};
use nsh_core::{platform::Os, prelude::*};
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::theme::{Theme, theme};

type EmojiSelectHandler = Rc<dyn Fn(&SharedString)>;

/// Map an OS and `(major, minor)` version (or `(api_level, 0)` on Android) to
/// the newest Unicode Emoji version reliably rendered by that platform's
/// system emoji font.
pub fn emoji_version_for_platform(platform: Os, version: (u16, u16)) -> &'static str {
    match platform {
        Os::MacOs => match version {
            (0, 0) => "15.1",
            v if v >= (26, 4) => "17.0",
            v if v >= (15, 4) => "16.0",
            v if v >= (14, 4) => "15.1",
            v if v >= (13, 3) => "15.0",
            v if v >= (12, 3) => "14.0",
            _ => "13.1",
        },
        Os::Ios => match version {
            (0, 0) => "15.1",
            v if v >= (26, 4) => "17.0",
            v if v >= (18, 4) => "16.0",
            v if v >= (17, 4) => "15.1",
            v if v >= (16, 4) => "15.0",
            v if v >= (15, 4) => "14.0",
            _ => "13.1",
        },
        Os::Android => match version.0 {
            0 => "15.1",
            36.. => "16.0",
            35 => "15.1",
            34 => "15.0",
            33 => "14.0",
            _ => "13.1",
        },
        Os::Windows | Os::Linux | Os::Web => "15.1",
    }
}

/// Resolve the default `emoji_version` for the active NSH runtime platform.
pub fn default_emoji_version() -> &'static str {
    match try_os() {
        Some(platform) => emoji_version_for_platform(platform, os_version()),
        None => "15.1",
    }
}

/// Searchable emoji picker surface backed by [`nsh_base::EmojiPicker`].
pub struct EmojiPicker {
    columns: u32,
    searchable: bool,
    skin_tone: EmojiSkinTone,
    emoji_version: Option<SharedString>,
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
            emoji_version: None,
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

    /// Override the newest Unicode Emoji version shown (e.g. `"15.1"`, `"17.0"`).
    /// When omitted, [`default_emoji_version`] is applied automatically.
    pub fn emoji_version(mut self, version: impl Into<SharedString>) -> Self {
        self.emoji_version = Some(version.into());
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
        let max_version = self
            .emoji_version
            .unwrap_or_else(|| SharedString::new_static(default_emoji_version()));

        let mut el = emoji_picker()
            .columns(self.columns)
            .searchable(self.searchable)
            .skin_tone(self.skin_tone)
            .emoji_version(Some(max_version))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_platform_versions_to_supported_emoji_versions() {
        assert_eq!(emoji_version_for_platform(Os::MacOs, (27, 2)), "17.0");
        assert_eq!(emoji_version_for_platform(Os::MacOs, (26, 4)), "17.0");
        assert_eq!(emoji_version_for_platform(Os::MacOs, (15, 4)), "16.0");
        assert_eq!(emoji_version_for_platform(Os::MacOs, (14, 4)), "15.1");
        assert_eq!(emoji_version_for_platform(Os::MacOs, (13, 3)), "15.0");
        assert_eq!(emoji_version_for_platform(Os::MacOs, (0, 0)), "15.1");

        assert_eq!(emoji_version_for_platform(Os::Ios, (26, 4)), "17.0");
        assert_eq!(emoji_version_for_platform(Os::Ios, (18, 4)), "16.0");
        assert_eq!(emoji_version_for_platform(Os::Ios, (17, 4)), "15.1");

        assert_eq!(emoji_version_for_platform(Os::Android, (36, 0)), "16.0");
        assert_eq!(emoji_version_for_platform(Os::Android, (35, 0)), "15.1");
        assert_eq!(emoji_version_for_platform(Os::Android, (34, 0)), "15.0");

        assert_eq!(emoji_version_for_platform(Os::Windows, (11, 0)), "15.1");
        assert_eq!(emoji_version_for_platform(Os::Linux, (6, 0)), "15.1");
        assert_eq!(emoji_version_for_platform(Os::Web, (0, 0)), "15.1");
    }
}