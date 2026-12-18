//! Monograph [`Calendar`] and anchored [`DatePicker`] backed by
//! [`nsh_base::Calendar`] and [`nsh_base::DatePicker`], formatted in
//! `YYYY-MM-DD` tabular monospace with full keyboard grid navigation,
//! month/year quick-jump views, and `chrono::NaiveDate` interop.

use std::fmt;

use chrono::{Datelike, NaiveDate};
use nsh_base::{
    CalendarEntry, CalendarItemKind, CalendarMonth, CalendarValue, Date, DatePickerEvent,
    DatePickerValue, DateTime, PickedDate, calendar, date_picker,
};
use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::badge::{DotTone, StatusDot};
use crate::theme::{Theme, theme};

/// Simple Gregorian calendar date (`YYYY-MM-DD`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CalendarDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl CalendarDate {
    pub const fn new(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }

    pub const fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
    }

    pub const fn days_in_month(year: i32, month: u8) -> u8 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => {
                if Self::is_leap_year(year) {
                    29
                } else {
                    28
                }
            }
            _ => 30,
        }
    }

    /// Monday = 0 .. Sunday = 6 (Sakamoto's algorithm).
    pub const fn weekday_monday_zero(year: i32, month: u8, day: u8) -> u8 {
        const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let y = if month < 3 { year - 1 } else { year };
        let m = if month >= 1 && month <= 12 {
            month as usize - 1
        } else {
            0
        };
        let sun_zero = (y + y / 4 - y / 100 + y / 400 + T[m] + day as i32).rem_euclid(7);
        ((sun_zero + 6) % 7) as u8
    }

    pub const fn prev_month(year: i32, month: u8) -> (i32, u8) {
        if month <= 1 {
            (year - 1, 12)
        } else {
            (year, month - 1)
        }
    }

    pub const fn next_month(year: i32, month: u8) -> (i32, u8) {
        if month >= 12 {
            (year + 1, 1)
        } else {
            (year, month + 1)
        }
    }

    pub fn to_naive(self) -> NaiveDate {
        let m = (self.month as u32).clamp(1, 12);
        let max_d = Self::days_in_month(self.year, m as u8) as u32;
        let d = (self.day as u32).clamp(1, max_d);
        NaiveDate::from_ymd_opt(self.year, m, d)
            .unwrap_or_else(|| NaiveDate::from_ymd_opt(2026, 1, 1).expect("valid fallback date"))
    }

    pub fn from_naive(date: NaiveDate) -> Self {
        Self {
            year: date.year(),
            month: date.month() as u8,
            day: date.day() as u8,
        }
    }
}

impl fmt::Display for CalendarDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

fn popup_shadows() -> [BoxShadow; 2] {
    [
        BoxShadow {
            offset_x: px(0.0),
            offset_y: px(1.0),
            blur: px(0.0),
            spread: px(0.0),
            color: rgba(0xFFFFFF18).to_packed(),
            inset: true,
        },
        BoxShadow {
            offset_x: px(0.0),
            offset_y: px(10.0),
            blur: px(28.0),
            spread: px(0.0),
            color: rgba(0x14151822).to_packed(),
            inset: false,
        },
    ]
}

fn render_calendar_cell(
    entry: &CalendarEntry,
    selected: Signal<CalendarDate>,
    today: Option<CalendarDate>,
) -> AnyElement {
    match entry.kind {
        CalendarItemKind::Previous | CalendarItemKind::Next => {
            let ic = if entry.kind == CalendarItemKind::Previous {
                Lucide::ChevronLeft
            } else {
                Lucide::ChevronRight
            };
            view()
                .w(px(28.0))
                .h(px(28.0))
                .rounded(move || theme().radii.xs)
                .border_1()
                .border_color(move || theme().colors.border)
                .bg(move || theme().colors.surface_raised)
                .items_center()
                .justify_center()
                .cursor(Cursor::Pointer)
                .hover(|s| s.bg(move || theme().colors.surface_hover))
                .group_focus_visible(|s| {
                    s.ring(px(2.0))
                        .ring_color(move || theme().colors.accent_halo)
                })
                .child(
                    icon(ic)
                        .size(px(14.0))
                        .text_color(move || theme().colors.on_surface_secondary),
                )
                .into_element()
        }
        CalendarItemKind::MonthToggle => view()
            .h(px(28.0))
            .px(px(6.0))
            .rounded(move || theme().radii.xs)
            .items_center()
            .justify_center()
            .cursor(Cursor::Pointer)
            .hover(|s| s.bg(move || theme().colors.surface_hover))
            .group_focus_visible(|s| {
                s.ring(px(2.0))
                    .ring_color(move || theme().colors.accent_halo)
            })
            .child(
                text(SharedString::from(format!("{:02}月", entry.month)))
                    .text_size(px(13.0))
                    .font_family(move || theme().typography.font_mono)
                    .font_weight(FontWeight::MEDIUM)
                    .tabular_nums()
                    .text_color(move || theme().colors.on_surface),
            )
            .into_element(),
        CalendarItemKind::YearToggle => view()
            .h(px(28.0))
            .px(px(6.0))
            .rounded(move || theme().radii.xs)
            .items_center()
            .justify_center()
            .cursor(Cursor::Pointer)
            .hover(|s| s.bg(move || theme().colors.surface_hover))
            .group_focus_visible(|s| {
                s.ring(px(2.0))
                    .ring_color(move || theme().colors.accent_halo)
            })
            .child(
                text(SharedString::from(format!("{:04}", entry.year)))
                    .text_size(px(13.0))
                    .font_family(move || theme().typography.font_mono)
                    .font_weight(FontWeight::MEDIUM)
                    .tabular_nums()
                    .text_color(move || theme().colors.on_surface),
            )
            .into_element(),
        CalendarItemKind::Weekday => {
            const WD: [&str; 7] = ["日", "一", "二", "三", "四", "五", "六"];
            let label = WD[entry.value.rem_euclid(7) as usize];
            view()
                .w(px(32.0))
                .h(px(26.0))
                .items_center()
                .justify_center()
                .child(
                    text(label)
                        .text_size(px(11.0))
                        .text_color(move || theme().colors.on_surface_muted),
                )
                .into_element()
        }
        CalendarItemKind::Day => {
            let cell_date = entry
                .date
                .as_deref()
                .and_then(|iso| NaiveDate::parse_from_str(iso, "%Y-%m-%d").ok())
                .map(CalendarDate::from_naive);
            let is_outside = entry.outside;
            let is_today = match today {
                Some(t) => cell_date == Some(t),
                None => entry.today,
            };
            let is_sel = move || cell_date.is_some_and(|d| selected.get() == d);

            view()
                .relative()
                .w(px(32.0))
                .h(px(32.0))
                .rounded(move || theme().radii.sm)
                .items_center()
                .justify_center()
                .cursor(Cursor::Pointer)
                .transition_colors()
                .duration(move || theme().motion.state_change_ms)
                .bg(move || {
                    if is_sel() {
                        theme().colors.ink_action
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                })
                .hover(move |s| {
                    s.bg(move || {
                        if is_sel() {
                            theme().colors.ink_action
                        } else {
                            theme().colors.surface_hover
                        }
                    })
                })
                .group_focus_visible(|s| {
                    s.ring(px(2.0))
                        .ring_color(move || theme().colors.accent_halo)
                })
                .child(
                    text(SharedString::from(entry.value.to_string()))
                        .text_size(px(12.0))
                        .font_family(move || theme().typography.font_mono)
                        .tabular_nums()
                        .opacity(move || {
                            if is_outside && !is_sel() {
                                0.42_f32
                            } else {
                                1.0_f32
                            }
                        })
                        .text_color(move || {
                            let c = theme().colors;
                            if is_sel() {
                                c.on_ink_action
                            } else if is_outside {
                                c.on_surface_muted
                            } else {
                                c.on_surface
                            }
                        }),
                )
                .child(when(
                    move || is_today && !is_sel(),
                    || {
                        view()
                            .absolute()
                            .bottom(px(2.0))
                            .child(StatusDot::new(DotTone::Accent).size(4.0))
                            .into_element()
                    },
                ))
                .into_element()
        }
        CalendarItemKind::Month | CalendarItemKind::Year => {
            let label = if entry.kind == CalendarItemKind::Month {
                format!("{:02}月", entry.value)
            } else {
                format!("{:04}", entry.value)
            };
            view()
                .w_full()
                .h(px(32.0))
                .rounded(move || theme().radii.sm)
                .items_center()
                .justify_center()
                .cursor(Cursor::Pointer)
                .hover(|s| s.bg(move || theme().colors.surface_hover))
                .group_focus_visible(|s| {
                    s.ring(px(2.0))
                        .ring_color(move || theme().colors.accent_halo)
                })
                .child(
                    text(SharedString::from(label))
                        .text_size(px(12.0))
                        .font_family(move || theme().typography.font_mono)
                        .font_weight(FontWeight::MEDIUM)
                        .tabular_nums()
                        .text_color(move || theme().colors.on_surface),
                )
                .into_element()
        }
    }
}

/// Quiet `10px` month calendar backed by [`nsh_base::Calendar`] with carbon-ink
/// selection and 4px accent today mark.
pub struct Calendar {
    selected: Signal<CalendarDate>,
    today: Option<CalendarDate>,
}

impl Calendar {
    pub fn new(selected: Signal<CalendarDate>) -> Self {
        Self {
            selected,
            today: None,
        }
    }

    pub fn today(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }
}

impl IntoElement for Calendar {
    fn into_element(self) -> AnyElement {
        let selected = self.selected;
        let today = self.today;
        let initial_month = CalendarMonth(selected.get_untracked().to_naive());

        calendar()
            .value(move || CalendarValue::Controlled(Date::Single(Some(selected.get().to_naive()))))
            .default_month(Some(initial_month))
            .first_day_of_week(1)
            .previous_accessibility_label(Some(SharedString::new_static("Previous month")))
            .next_accessibility_label(Some(SharedString::new_static("Next month")))
            .on_change(move |d: &Date| {
                if let Some(nd) = d.start() {
                    selected.set(CalendarDate::from_naive(nd));
                }
            })
            .header_style(|s| {
                s.items_center()
                    .justify_between()
                    .pb(px(12.0))
                    .border_b_1()
                    .border_color(move || theme().colors.border_subtle)
            })
            .body_style(|s| s.pt(px(8.0)))
            .month_style(|s| s.flex_col().gap(px(2.0)))
            .row_style(|s| s.justify_between().gap(px(2.0)))
            .item_class(Some(SharedString::new_static("group")))
            .item_style(|s| s.items_center().justify_center())
            .render_item(move |entry: &CalendarEntry| render_calendar_cell(entry, selected, today))
            .w(px(268.0))
            .p(px(14.0))
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border)
            .shadow(Theme::card_shadows())
            .into_element()
    }
}

/// Anchored `36px / 6px` date picker backed by [`nsh_base::DatePicker`].
pub struct DatePicker {
    selected: Signal<CalendarDate>,
    today: Option<CalendarDate>,
    label: Option<SharedString>,
}

impl DatePicker {
    pub fn new(selected: Signal<CalendarDate>) -> Self {
        Self {
            selected,
            today: None,
            label: None,
        }
    }

    pub fn today(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl IntoElement for DatePicker {
    fn into_element(self) -> AnyElement {
        let selected = self.selected;
        let today = self.today;
        let a11y_label = self.label.clone();
        let open = signal(false);
        let initial_month = CalendarMonth(selected.get_untracked().to_naive());

        let mut outer = view().flex_col().gap(px(6.0)).w_full();
        if let Some(label) = self.label {
            outer = outer.child(
                text(label)
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || theme().colors.on_surface),
            );
        }

        let trigger = view()
            .flex_row()
            .items_center()
            .justify_between()
            .w_full()
            .h(px(36.0))
            .px(px(12.0))
            .rounded(move || theme().radii.sm)
            .border_1()
            .cursor(Cursor::Pointer)
            .transition_colors()
            .duration(move || theme().motion.state_change_ms)
            .bg(move || {
                let c = theme().colors;
                if dark() {
                    c.surface_sunken
                } else {
                    c.surface_raised
                }
            })
            .border_color(move || {
                let c = theme().colors;
                if open.get() {
                    c.accent_text
                } else {
                    c.border_control
                }
            })
            .focus_visible(|s| {
                s.border_color(move || theme().colors.accent_text)
                    .ring(px(3.0))
                    .ring_color(move || theme().colors.accent_halo)
            })
            .child(
                text(move || SharedString::from(selected.get().to_string()))
                    .text_size(px(13.0))
                    .font_family(move || theme().typography.font_mono)
                    .tabular_nums()
                    .text_color(move || theme().colors.on_surface),
            )
            .child(
                text("YYYY-MM-DD")
                    .text_size(px(10.0))
                    .font_family(move || theme().typography.font_mono)
                    .text_color(move || theme().colors.on_surface_muted),
            );

        let picker = date_picker()
            .value(move || {
                DatePickerValue::Controlled(DateTime::from(selected.get().to_naive()))
            })
            .default_month(Some(initial_month))
            .first_day_of_week(1)
            .date_format(Some(SharedString::new_static("%Y-%m-%d")))
            .accessibility_label(a11y_label)
            .previous_accessibility_label(Some(SharedString::new_static("Previous month")))
            .next_accessibility_label(Some(SharedString::new_static("Next month")))
            .open(move || Some(open.get()))
            .on_open_change(move |ev: &DatePickerEvent| {
                if let DatePickerEvent::OpenChange(next, _) = *ev {
                    open.set(next);
                }
            })
            .on_change(move |picked: &PickedDate| {
                if let Some(dt) = picked.value.start() {
                    selected.set(CalendarDate::from_naive(dt.date()));
                }
            })
            .offset(px(6.0))
            .trigger(trigger)
            .popup_style(|s| {
                s.rounded(move || theme().radii.lg)
                    .bg(move || theme().colors.surface_raised)
                    .border_1()
                    .border_color(move || theme().colors.border)
                    .shadow(popup_shadows())
                    .opacity(1.0)
                    .scale(1.0)
                    .translate_y(px(0.0))
                    .transition_all()
                    .duration(move || theme().motion.popover_enter_ms)
            })
            .popup_starting_style(|s| s.opacity(0.0).scale(0.97).translate_y(px(-4.0)))
            .popup_ending_style(|s| {
                s.opacity(0.0)
                    .scale(0.97)
                    .translate_y(px(-4.0))
                    .duration(move || theme().motion.state_change_ms)
            })
            .calendar_style(|s| s.w(px(268.0)).p(px(14.0)))
            .header_style(|s| {
                s.items_center()
                    .justify_between()
                    .pb(px(12.0))
                    .border_b_1()
                    .border_color(move || theme().colors.border_subtle)
            })
            .body_style(|s| s.pt(px(8.0)))
            .month_style(|s| s.flex_col().gap(px(2.0)))
            .row_style(|s| s.justify_between().gap(px(2.0)))
            .item_class(Some(SharedString::new_static("group")))
            .item_style(|s| s.items_center().justify_center())
            .render_item(move |entry: &CalendarEntry| render_calendar_cell(entry, selected, today))
            .w_full();

        outer.child(picker).into_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_date_gregorian_math() {
        assert!(CalendarDate::is_leap_year(2024));
        assert!(!CalendarDate::is_leap_year(2026));
        assert_eq!(CalendarDate::days_in_month(2024, 2), 29);
        assert_eq!(CalendarDate::days_in_month(2026, 2), 28);
        // 2026-12-16 is Wednesday -> Monday=0 => 2
        assert_eq!(CalendarDate::weekday_monday_zero(2026, 12, 16), 2);
        assert_eq!(CalendarDate::prev_month(2026, 1), (2025, 12));
        assert_eq!(CalendarDate::next_month(2026, 12), (2027, 1));
    }
}