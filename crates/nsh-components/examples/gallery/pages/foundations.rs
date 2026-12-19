use nsh_components::prelude::*;
use nsh_core::prelude::*;

use crate::doc::{doc_page, labeled, open_specimen, specimen, usage};

pub fn overview(go_home: impl Fn() + 'static) -> AnyElement {
    let swatch = |name: &'static str,
                  role: &'static str,
                  color: fn() -> AdaptiveColor|
     -> AnyElement {
        view()
            .flex_col()
            .flex_1()
            .overflow_hidden()
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border)
            .child(
                view()
                    .h(px(52.0))
                    .w_full()
                    .bg(color)
                    .border_b_1()
                    .border_color(move || theme().colors.border_subtle),
            )
            .child(
                view()
                    .flex_col()
                    .p(px(10.0))
                    .gap(px(2.0))
                    .child(
                        text(name)
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || theme().colors.on_surface),
                    )
                    .child(
                        text(role)
                            .text_size(px(10.0))
                            .font_family(move || theme().typography.font_mono)
                            .text_color(move || theme().colors.on_surface_muted),
                    ),
            )
            .into_element()
    };

    let palette = view()
        .flex_row()
        .gap(px(12.0))
        .child(swatch("Surface", "surface", || theme().colors.surface))
        .child(swatch("Raised", "surface_raised", || theme().colors.surface_raised))
        .child(swatch("Ink Spine", "ink_action", || theme().colors.ink_action))
        .child(swatch("Accent", "accent", || theme().colors.accent))
        .child(swatch("Accent Subtle", "accent_subtle", || theme().colors.accent_subtle))
        .child(swatch("Vermilion", "vermilion", || theme().colors.vermilion))
        .child(swatch("Gold", "gold_fill", || theme().colors.gold_fill));

    // Computed 11-step OKLCH color ramps (50–950) for all four curated mineral accents.
    let mut accent_scales = view().flex_col().w_full().gap(px(14.0));
    for preset in AccentPreset::ALL {
        let scale = preset.scale();
        let anchor_swatch = scale.get(scale.anchor);
        let seed_meta = format!(
            "{} · SEED @ {} · oklch({:.2} {:.2} {:.0}°)",
            anchor_swatch.hex_string(),
            scale.anchor.label(),
            anchor_swatch.oklch.l,
            anchor_swatch.oklch.c,
            anchor_swatch.oklch.h,
        );

        let mut ramp_row = view().flex_row().w_full().gap(px(5.0));
        for sw in scale.swatches() {
            let is_anchor = sw.shade == scale.anchor;
            let fill = sw.hsla();
            let light_ink = Hsla::from(rgb(0xFAF9F6));
            let dark_ink = Hsla::from(rgb(0x0C0E13));
            let dot_color = if light_ink.contrast_ratio(fill) >= dark_ink.contrast_ratio(fill) {
                light_ink
            } else {
                dark_ink
            };

            let mut chip = view()
                .h(px(44.0))
                .w_full()
                .rounded(px(6.0))
                .bg(fill)
                .border_1()
                .border_color(AdaptiveColor::new(rgba(0x14151818), rgba(0xFFFFFF1C)))
                .items_center()
                .justify_center();

            if is_anchor {
                chip = chip.child(
                    view()
                        .w(px(6.0))
                        .h(px(6.0))
                        .rounded(px(9999.0))
                        .bg(dot_color),
                );
            }

            ramp_row = ramp_row.child(
                view()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.0))
                    .gap(px(5.0))
                    .child(chip)
                    .child(
                        view()
                            .flex_col()
                            .gap(px(1.0))
                            .child(
                                text(sw.shade.label())
                                    .text_size(px(10.5))
                                    .font_family(move || theme().typography.font_mono)
                                    .font_weight(if is_anchor {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .text_color(move || {
                                        if is_anchor {
                                            theme().colors.on_surface
                                        } else {
                                            theme().colors.on_surface_secondary
                                        }
                                    }),
                            )
                            .child(
                                text(sw.hex_string())
                                    .text_size(px(9.5))
                                    .font_family(move || theme().typography.font_mono)
                                    .text_color(move || theme().colors.on_surface_muted),
                            ),
                    ),
            );
        }

        let card = view()
            .flex_col()
            .w_full()
            .p(px(16.0))
            .gap(px(12.0))
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || {
                if theme().accent_preset == preset {
                    theme().colors.border_control
                } else {
                    theme().colors.border
                }
            })
            .shadow(Theme::card_shadows())
            .cursor(Cursor::Pointer)
            .on_press(move || set_accent_preset(preset))
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                view()
                                    .w(px(10.0))
                                    .h(px(10.0))
                                    .rounded(px(9999.0))
                                    .bg(anchor_swatch.hsla()),
                            )
                            .child(
                                text(preset.label())
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(move || theme().colors.on_surface),
                            )
                            .child(
                                text(seed_meta)
                                    .text_size(px(10.5))
                                    .font_family(move || theme().typography.font_mono)
                                    .text_color(move || theme().colors.on_surface_muted),
                            ),
                    )
                    .child(dynamic(move || {
                        if theme().accent_preset == preset {
                            Badge::new("ACTIVE")
                                .variant(BadgeVariant::Accent)
                                .into_element()
                        } else {
                            text("点击切换")
                                .text_size(px(11.0))
                                .text_color(move || theme().colors.on_surface_muted)
                                .into_element()
                        }
                    })),
            )
            .child(ramp_row);

        accent_scales = accent_scales.child(card);
    }

    let radii_row = view()
        .flex_row()
        .items_end()
        .gap(px(18.0))
        .child(labeled("xs · 4px", view().w(px(40.0)).h(px(40.0)).rounded(px(4.0)).border_1().border_color(move || theme().colors.border_control)))
        .child(labeled("sm · 6px", view().w(px(48.0)).h(px(48.0)).rounded(px(6.0)).border_1().border_color(move || theme().colors.border_control)))
        .child(labeled("md · 8px", view().w(px(56.0)).h(px(56.0)).rounded(px(8.0)).border_1().border_color(move || theme().colors.border_control)))
        .child(labeled("lg · 10px", view().w(px(64.0)).h(px(64.0)).rounded(px(10.0)).border_1().border_color(move || theme().colors.border_control)))
        .child(labeled("xl · 14px", view().w(px(72.0)).h(px(72.0)).rounded(px(14.0)).border_1().border_color(move || theme().colors.border_control)));

    doc_page(
        "OVERVIEW",
        "NSH Monograph",
        "克制、精密、去繁复的原生 NSH 组件库：92% 无彩瓷白/丝绒靛墨骨架、等比圆角与 OKLCH 自动派生矿物主色。",
        go_home,
        vec![
            open_specimen(
                "System Overview",
                "92-6-2 DISCIPLINE",
                StatStrip::new(vec![
                    StatItem::new("MODULES", "54").note("Full nsh/base"),
                    StatItem::new("PAGES", "69").tone(StatTone::Accent).note("Interactive Docs"),
                    StatItem::new("CONTRAST", "17.34 : 1").note("WCAG AAA / AA"),
                    StatItem::new("SCALE", "50 – 950").note("OKLCH 11-Step"),
                ]),
            ),
            open_specimen("Semantic Palette", "ADAPTIVE LIGHT & DARK", palette),
            open_specimen("Mineral Accent Scales", "OKLCH 50–950 · CLICK TO APPLY", accent_scales),
            specimen("Architectural Radius Scale", "PROPORTIONAL & CONCENTRIC", radii_row),
            usage(r#"use nsh_components::prelude::*;

// Switch mineral accent globally (OKLCH 50–950 scale & tokens derived automatically):
set_accent_preset(AccentPreset::KleinBlue);
set_accent_seed(0x7C3AED); // or any custom 24-bit sRGB seed

// Inspect the computed 11-step scale directly:
let scale = ColorScale::from_seed(0x002FA7);
let tint = scale.hsla(Shade::S100);"#),
        ],
    )
}

pub fn button(go_home: impl Fn() + 'static) -> AnyElement {
    let clicks = signal(0u32);

    doc_page(
        "ACTIONS",
        "Button",
        "等比圆角与 1px 物理微边按钮。常规主操作优先用 Ink，Accent 主色每屏克制使用一次。",
        go_home,
        vec![
            specimen(
                "Variants",
                "INK · ACCENT · SECONDARY · GHOST · DESTRUCTIVE",
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(12.0))
                    .child(labeled("Ink (Default)", Button::new("保存更改").variant(ButtonVariant::Ink).on_press(move || clicks.set(clicks.get_untracked() + 1))))
                    .child(labeled("Accent", Button::new("唯一主操作").variant(ButtonVariant::Accent).on_press(move || clicks.set(clicks.get_untracked() + 1))))
                    .child(labeled("Secondary", Button::new("导出快照").variant(ButtonVariant::Secondary).on_press(move || clicks.set(clicks.get_untracked() + 1))))
                    .child(labeled("Ghost", Button::new("取消").variant(ButtonVariant::Ghost).on_press(move || clicks.set(clicks.get_untracked() + 1))))
                    .child(labeled("Destructive", Button::new("删除分支").variant(ButtonVariant::Destructive).on_press(move || clicks.set(clicks.get_untracked() + 1)))),
            ),
            specimen(
                "Sizes (Proportional Corner Radius)",
                "SM 28PX/R4 · MD 34PX/R6 · LG 40PX/R8",
                view()
                    .flex_row()
                    .items_end()
                    .gap(px(16.0))
                    .child(labeled("Sm · 28px / 4px", Button::new("小号按钮").leading_icon(Lucide::Plus).size(ButtonSize::Sm)))
                    .child(labeled("Md · 34px / 6px", Button::new("默认按钮").leading_icon(Lucide::Plus).size(ButtonSize::Md)))
                    .child(labeled("Lg · 40px / 8px", Button::new("大号按钮").leading_icon(Lucide::Plus).size(ButtonSize::Lg))),
            ),
            specimen(
                "States & Interactive Counter",
                "DISABLED · FOCUS HALO",
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        view()
                            .flex_row()
                            .gap(px(10.0))
                            .child(Button::new("禁用 Ink").variant(ButtonVariant::Ink).disabled(true))
                            .child(Button::new("禁用 Accent").variant(ButtonVariant::Accent).disabled(true))
                            .child(Button::new("禁用 Secondary").variant(ButtonVariant::Secondary).disabled(true))
                            .child(Button::new("禁用 Destructive").variant(ButtonVariant::Destructive).disabled(true)),
                    )
                    .child(
                        text(move || SharedString::from(format!("点击累计: {} 次", clicks.get())))
                            .text_size(px(12.0))
                            .font_family(move || theme().typography.font_mono)
                            .tabular_nums()
                            .text_color(move || theme().colors.on_surface_muted),
                    ),
            ),
            usage(r#"Button::new("保存更改")
    .variant(ButtonVariant::Ink)
    .size(ButtonSize::Md)
    .on_press(|| { /* ... */ })"#),
        ],
    )
}

pub fn icon_button(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "ACTIONS",
        "IconButton",
        "基于 nsh-icon（支持 Lucide / Phosphor / Tabler 等任意 nsh-icon 图标集）的等比方形图标按钮，自动适配尺寸且几何完全居中。",
        go_home,
        vec![
            specimen(
                "Variants",
                "NSH-ICON · LUCIDE · SUBPIXEL CENTERED",
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(16.0))
                    .child(labeled("Ink", IconButton::new(Lucide::Plus, "新建").variant(ButtonVariant::Ink)))
                    .child(labeled("Accent", IconButton::new(Lucide::Star, "精选").variant(ButtonVariant::Accent)))
                    .child(labeled("Secondary", IconButton::new(Lucide::Command, "命令").variant(ButtonVariant::Secondary)))
                    .child(labeled("Ghost", IconButton::new(Lucide::Ellipsis, "更多").variant(ButtonVariant::Ghost)))
                    .child(labeled("Destructive", IconButton::new(Lucide::X, "删除").variant(ButtonVariant::Destructive)))
                    .child(labeled("Disabled", IconButton::new(Lucide::Minus, "不可用").disabled(true))),
            ),
            specimen(
                "Sizes (Auto-Scaled nsh-icon)",
                "SM 28/14PX · MD 34/16PX · LG 40/20PX",
                view()
                    .flex_row()
                    .items_end()
                    .gap(px(16.0))
                    .child(labeled("Sm · R4", IconButton::new(Lucide::Plus, "小").size(ButtonSize::Sm)))
                    .child(labeled("Md · R6", IconButton::new(Lucide::Plus, "中").size(ButtonSize::Md)))
                    .child(labeled("Lg · R8", IconButton::new(Lucide::Plus, "大").size(ButtonSize::Lg))),
            ),
            usage(r#"use nsh_components::prelude::*;

IconButton::new(Lucide::Plus, "新建画板")
    .variant(ButtonVariant::Secondary)
    .size(ButtonSize::Md)"#),
        ],
    )
}

pub fn toolbar(go_home: impl Fn() + 'static) -> AnyElement {
    let last = signal("点击工具栏或按钮组测试反馈".to_owned());

    doc_page(
        "ACTIONS",
        "ToolbarGroup & Toolbar",
        "共享外圆角与 1px 内发丝线的连体按钮组，以及 42px 高度的工具栏条。",
        go_home,
        vec![
            specimen(
                "ToolbarGroup",
                "6PX SHARED RADIUS · 1PX INTERNAL HAIRLINES",
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        ToolbarGroup::new()
                            .item("日", move || last.set("ToolbarGroup -> 日".to_owned()))
                            .item("周", move || last.set("ToolbarGroup -> 周".to_owned()))
                            .item("月", move || last.set("ToolbarGroup -> 月".to_owned()))
                            .item("年", move || last.set("ToolbarGroup -> 年".to_owned())),
                    )
                    .child(
                        text(move || SharedString::from(last.get()))
                            .text_size(px(12.0))
                            .font_family(move || theme().typography.font_mono)
                            .text_color(move || theme().colors.on_surface_muted),
                    ),
            ),
            specimen(
                "Toolbar",
                "42PX STRIP · VERTICAL SEPARATORS",
                Toolbar::new()
                    .child(IconButton::new(Lucide::Undo2, "撤销").variant(ButtonVariant::Ghost).size(ButtonSize::Sm).on_press(move || last.set("Toolbar -> 撤销".to_owned())))
                    .child(IconButton::new(Lucide::Redo2, "重做").variant(ButtonVariant::Ghost).size(ButtonSize::Sm).on_press(move || last.set("Toolbar -> 重做".to_owned())))
                    .separator()
                    .child(
                        ToolbarGroup::new()
                            .item("左对齐", move || last.set("Toolbar -> 左对齐".to_owned()))
                            .item("居中", move || last.set("Toolbar -> 居中".to_owned()))
                            .item("右对齐", move || last.set("Toolbar -> 右对齐".to_owned())),
                    )
                    .separator()
                    .child(Button::new("导出").variant(ButtonVariant::Ink).size(ButtonSize::Sm).on_press(move || last.set("Toolbar -> 导出".to_owned()))),
            ),
            usage(r#"Toolbar::new()
    .child(IconButton::new(Lucide::Undo2, "撤销").variant(ButtonVariant::Ghost).size(ButtonSize::Sm))
    .separator()
    .child(ToolbarGroup::new().item("日", || {}).item("周", || {}))"#),
        ],
    )
}