use nsh_components::prelude::*;
use nsh_core::prelude::*;

use crate::doc::{doc_page, labeled, open_specimen, specimen, usage};

pub fn overview(go_home: impl Fn() + 'static) -> AnyElement {
    let swatch = |name: &'static str, role: &'static str, color: AdaptiveColor| -> AnyElement {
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

    let t = theme();
    let palette = view()
        .flex_row()
        .gap(px(12.0))
        .child(swatch("Surface", "surface", t.colors.surface))
        .child(swatch("Raised", "surface_raised", t.colors.surface_raised))
        .child(swatch("Ink Spine", "ink_action", t.colors.ink_action))
        .child(swatch("Accent", "accent", t.colors.accent))
        .child(swatch("Vermilion", "vermilion", t.colors.vermilion))
        .child(swatch("Gold", "gold_fill", t.colors.gold_fill));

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
        "克制、精密、去繁复的原生 NSH 组件库：92% 无彩瓷白/丝绒靛墨骨架、等比圆角与可替换矿物主色。",
        go_home,
        vec![
            open_specimen(
                "System Overview",
                "92-6-2 DISCIPLINE",
                StatStrip::new(vec![
                    StatItem::new("MODULES", "36").note("Pure nsh-core"),
                    StatItem::new("COMPONENTS", "50").tone(StatTone::Accent).note("Interactive Docs"),
                    StatItem::new("CONTRAST", "17.34 : 1").note("WCAG AAA / AA"),
                    StatItem::new("RADIUS", "4 / 6 / 8 / 10").note("Proportional"),
                ]),
            ),
            open_specimen("Semantic Palette", "ADAPTIVE LIGHT & DARK", palette),
            specimen("Architectural Radius Scale", "PROPORTIONAL & CONCENTRIC", radii_row),
            usage(r#"use nsh_components::prelude::*;

// Switch mineral accent globally or scope to a subtree:
set_accent_preset(AccentPreset::KleinBlue);
provide_theme(Theme::with_accent(AccentPreset::Forest));"#),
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
        "ButtonGroup & Toolbar",
        "共享外圆角与 1px 内发丝线的连体按钮组，以及 42px 高度的工具栏条。",
        go_home,
        vec![
            specimen(
                "ButtonGroup",
                "6PX SHARED RADIUS · 1PX INTERNAL HAIRLINES",
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        ButtonGroup::new()
                            .item("日", move || last.set("ButtonGroup -> 日".to_owned()))
                            .item("周", move || last.set("ButtonGroup -> 周".to_owned()))
                            .item("月", move || last.set("ButtonGroup -> 月".to_owned()))
                            .item("年", move || last.set("ButtonGroup -> 年".to_owned())),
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
                        ButtonGroup::new()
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
    .child(ButtonGroup::new().item("日", || {}).item("周", || {}))"#),
        ],
    )
}