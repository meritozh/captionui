use nsh_components::prelude::*;
use nsh_core::prelude::*;

use crate::doc::{doc_page, labeled, open_specimen, specimen, usage};

pub fn badge(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "FEEDBACK",
        "Badge",
        "4px 圆角紧凑等宽标签，提供 Neutral、Accent、Vermilion、Gold、Success 与 Warning 六种变体。",
        go_home,
        vec![
            specimen(
                "All Variants",
                "4PX RADIUS · MONOSPACE META",
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(12.0))
                    .child(labeled("Neutral", Badge::new("DEFAULT")))
                    .child(labeled("Neutral + Dot", Badge::new("ACTIVE").dot(DotTone::Accent)))
                    .child(labeled("Accent", Badge::new("PRIMARY").variant(BadgeVariant::Accent)))
                    .child(labeled("Vermilion", Badge::new("SEAL").variant(BadgeVariant::Vermilion)))
                    .child(labeled("Gold", Badge::new("PINNED").variant(BadgeVariant::Gold)))
                    .child(labeled("Success", Badge::new("READY").variant(BadgeVariant::Success)))
                    .child(labeled("Warning", Badge::new("DRAFT").variant(BadgeVariant::Warning))),
            ),
            usage(r#"Badge::new("ACTIVE").dot(DotTone::Accent)
Badge::new("PINNED").variant(BadgeVariant::Gold)"#),
        ],
    )
}

pub fn status_dot(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "FEEDBACK",
        "StatusDot",
        "5px 单点颜料状态指示器，在侧栏、表格与通知中替代喧闹的彩色胶囊。",
        go_home,
        vec![
            specimen(
                "Tones & Sizes",
                "ACCENT · VERMILION · GOLD · SUCCESS · MUTED",
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(24.0))
                    .child(labeled("Accent 5px", StatusDot::new(DotTone::Accent)))
                    .child(labeled("Vermilion 5px", StatusDot::new(DotTone::Vermilion)))
                    .child(labeled("Gold 5px", StatusDot::new(DotTone::Gold)))
                    .child(labeled("Success 5px", StatusDot::new(DotTone::Success)))
                    .child(labeled("Muted 5px", StatusDot::new(DotTone::Muted)))
                    .child(labeled("Large 8px", StatusDot::new(DotTone::Accent).size(8.0))),
            ),
            usage(r#"StatusDot::new(DotTone::Accent)
StatusDot::new(DotTone::Vermilion).size(6.0)"#),
        ],
    )
}

pub fn chip(go_home: impl Fn() + 'static) -> AnyElement {
    let a = signal(true);
    let b = signal(true);
    let c = signal(false);
    let removed = signal(false);

    doc_page(
        "FEEDBACK",
        "Chip",
        "26px / 4px 紧凑筛选与可移除标签，选中态切为碳墨反白。",
        go_home,
        vec![
            specimen(
                "Toggleable & Removable Variants",
                "FILTER CHIPS · DOT · REMOVABLE",
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .child(Chip::new("Porcelain").selected(a).dot(DotTone::Accent))
                    .child(Chip::new("Native NSH").selected(b))
                    .child(Chip::new("WCAG AA").selected(c))
                    .child(dynamic(move || {
                        if removed.get() {
                            Button::new("恢复已移除标签")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_press(move || removed.set(false))
                                .into_element()
                        } else {
                            Chip::new("点击 × 移除")
                                .dot(DotTone::Gold)
                                .on_remove(move || removed.set(true))
                                .into_element()
                        }
                    })),
            ),
            usage(r#"let active = signal(true);
Chip::new("Porcelain")
    .selected(active)
    .dot(DotTone::Accent)"#),
        ],
    )
}

pub fn avatar(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "FEEDBACK",
        "Avatar",
        "单色字母头像圆环（24 / 32 / 40px），可选右下角单点状态微标。",
        go_home,
        vec![
            specimen(
                "Sizes & Status Indicators",
                "SM 24PX · MD 32PX · LG 40PX",
                view()
                    .flex_row()
                    .items_end()
                    .gap(px(20.0))
                    .child(labeled("Sm · 24px", Avatar::new("LM").size(AvatarSize::Sm)))
                    .child(labeled("Md · 32px", Avatar::new("NY").size(AvatarSize::Md)))
                    .child(labeled("Lg · 40px", Avatar::new("YK").size(AvatarSize::Lg)))
                    .child(labeled("Online", Avatar::new("PM").status(DotTone::Success)))
                    .child(labeled("Active", Avatar::new("LE").status(DotTone::Accent)))
                    .child(labeled("Alert", Avatar::new("NO").status(DotTone::Vermilion))),
            ),
            usage(r#"Avatar::new("YK")
    .size(AvatarSize::Md)
    .status(DotTone::Success)"#),
        ],
    )
}

pub fn callout(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "FEEDBACK",
        "Callout",
        "10px 内联提示横幅：严格遵守规范，禁用粗侧边条，以 1px 发丝边框 + 6px 单点表达五种语义。",
        go_home,
        vec![
            open_specimen(
                "All 5 Tones & Action Slot",
                "NEUTRAL · ACCENT · SUCCESS · GOLD · ERROR",
                view()
                    .flex_col()
                    .gap(px(12.0))
                    .child(Callout::new("Neutral · 静默说明").tone(CalloutTone::Neutral).description("默认信息提示，保持最低视觉干扰。"))
                    .child(Callout::new("Accent · 重点引导").tone(CalloutTone::Accent).description("携带可替换主色微点与右侧行动按钮。").action(Button::new("查看详情").variant(ButtonVariant::Secondary).size(ButtonSize::Sm)))
                    .child(Callout::new("Success · 校验通过").tone(CalloutTone::Success).description("全部 60 项组件令牌已通过 WCAG AA 校验。"))
                    .child(Callout::new("Gold · 精选提示").tone(CalloutTone::Gold).description("已固定至工作区首页展示槽。"))
                    .child(Callout::new("Error · 异常警示").tone(CalloutTone::Error).description("未能解析色值，请检查十六进制格式后重试。")),
            ),
            usage(r#"Callout::new("校验通过")
    .tone(CalloutTone::Success)
    .description("全部令牌已通过对比度校验。")"#),
        ],
    )
}

pub fn toast(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "FEEDBACK",
        "Toast",
        "10px 轻量操作反馈卡片，支持单点色调、副标题与右侧等宽元信息。",
        go_home,
        vec![
            open_specimen(
                "Tones",
                "SUCCESS · GOLD · ACCENT · VERMILION",
                view()
                    .flex_col()
                    .gap(px(12.0))
                    .max_w(px(520.0))
                    .child(Toast::new("令牌已同步").tone(DotTone::Success).subtitle("DESIGN.md 与 Rust Theme 已一致。").meta("0.12 S"))
                    .child(Toast::new("画板已固定").tone(DotTone::Gold).subtitle("可在左侧快速入口直接访问。").meta("PINNED"))
                    .child(Toast::new("主色已更新").tone(DotTone::Accent).subtitle("当前预设已切换。"))
                    .child(Toast::new("连接已断开").tone(DotTone::Vermilion).subtitle("请检查本地引擎状态后重试。").meta("ERR")),
            ),
            usage(r#"Toast::new("令牌已同步")
    .tone(DotTone::Success)
    .subtitle("对比度校验通过。")
    .meta("0.12 S")"#),
        ],
    )
}

pub fn tooltip(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "FEEDBACK",
        "Tooltip",
        "6px 反白高对比度微提示胶囊（浅色为深墨底象牙字，深色为暖象牙底深墨字），底层由 nsh_base::Tooltip 驱动悬停延迟与连续触发宽限期。",
        go_home,
        vec![
            specimen(
                "Hover Interactive Triggers (nsh_base::Tooltip)",
                "HOVER OR KEYBOARD FOCUS · 300MS GRACE PERIOD",
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(12.0))
                    .child(
                        Button::new("悬停导出快照")
                            .variant(ButtonVariant::Secondary)
                            .tooltip("导出快照 · ⌘E"),
                    )
                    .child(
                        IconButton::new(Lucide::Copy, "复制色值")
                            .tooltip("复制十六进制色值 · ⌘C"),
                    )
                    .child(
                        IconButton::new(Lucide::SunMoon, "切换外观")
                            .tooltip("切换浅色 / 深色 · ⌘⇧D"),
                    ),
            ),
            specimen(
                "Inline Capsule Specimen",
                "INVERTED HIGH CONTRAST · 6PX RADIUS",
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(12.0))
                    .child(Tooltip::new("导出快照 · ⌘E"))
                    .child(Tooltip::new("切换外观 · ⌘⇧D"))
                    .child(Tooltip::new("复制色值")),
            ),
            usage(r#"Button::new("导出快照").tooltip("导出快照 · ⌘E")
IconButton::new(Lucide::Copy, "复制").tooltip("复制色值 · ⌘C")
view().tooltip(Tooltip::new("任意元素提示"))"#),
        ],
    )
}

pub fn progress(go_home: impl Fn() + 'static) -> AnyElement {
    let val = signal(0.68f32);

    doc_page(
        "FEEDBACK",
        "Progress",
        "3px 发丝确定进度条，提供 Ink（墨色）与 Accent（主色）两种填充与可选百分比读数。",
        go_home,
        vec![
            specimen(
                "Tones & Controls",
                "INK · ACCENT · NO PERCENT",
                view()
                    .flex_col()
                    .gap(px(18.0))
                    .child(Progress::new(val).label("Ink 默认进度条"))
                    .child(Progress::new(val).tone(ProgressTone::Accent).label("Accent 主色进度条"))
                    .child(Progress::new(val).show_percent(false))
                    .child(
                        view()
                            .flex_row()
                            .gap(px(8.0))
                            .child(Button::new("− 15%").variant(ButtonVariant::Secondary).size(ButtonSize::Sm).on_press(move || {
                                val.set((val.get_untracked() - 0.15).clamp(0.0, 1.0));
                            }))
                            .child(Button::new("+ 15%").variant(ButtonVariant::Ink).size(ButtonSize::Sm).on_press(move || {
                                val.set((val.get_untracked() + 0.15).clamp(0.0, 1.0));
                            })),
                    ),
            ),
            usage(r#"let p = signal(0.68);
Progress::new(p).tone(ProgressTone::Accent).label("构建进度")"#),
        ],
    )
}

pub fn skeleton(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "FEEDBACK",
        "Skeleton",
        "低对比度加载占位块（区别于 EmptyState，自动遵循 reduce_motion()）。",
        go_home,
        vec![
            specimen(
                "Lines & Block Composition",
                "SKELETON::LINE · SKELETON::BLOCK",
                view()
                    .flex_row()
                    .gap(px(16.0))
                    .items_center()
                    .child(Skeleton::block(64.0, 64.0))
                    .child(
                        view()
                            .flex_col()
                            .flex_1()
                            .gap(px(10.0))
                            .child(Skeleton::line(14.0).width(180.0))
                            .child(Skeleton::line(12.0))
                            .child(Skeleton::line(12.0).width(240.0)),
                    ),
            ),
            usage(r#"Skeleton::block(64.0, 64.0)
Skeleton::line(12.0).width(180.0)"#),
        ],
    )
}

pub fn empty_state(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "FEEDBACK",
        "EmptyState",
        "仅在请求确认返回零数据时出现的诚实空状态，提供静谧纸面（Paper）与纯色展板（AccentPlate）双形态。",
        go_home,
        vec![
            open_specimen(
                "Variants",
                "PAPER · ACCENTPLATE",
                view()
                    .flex_row()
                    .gap(px(20.0))
                    .child(
                        view().flex_1().child(
                            EmptyState::new("尚无已保存的组件画板")
                                .eyebrow("EMPTY · 0 ITEMS")
                                .description("创建首个画板后，即可在此并行比对浅色与深色渲染。")
                                .action(Button::new("创建画板").variant(ButtonVariant::Ink)),
                        ),
                    )
                    .child(
                        view().flex_1().child(
                            EmptyState::new("从一整块纯净色域开始")
                                .variant(EmptyStateVariant::AccentPlate)
                                .eyebrow("PURE PIGMENT EMPTY STATE")
                                .description("用纯主色展板与反白行动按钮建立安静有力的起始焦面。")
                                .action(Button::new("初始化工作区").variant(ButtonVariant::Secondary)),
                        ),
                    ),
            ),
            usage(r#"EmptyState::new("尚无记录")
    .variant(EmptyStateVariant::Paper)
    .description("创建第一条记录以开始。")
    .action(Button::new("新建"))"#),
        ],
    )
}

pub fn kbd(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "FEEDBACK",
        "Kbd",
        "4px 圆角等宽快捷键键帽，带 1px 细边与贴底微影。",
        go_home,
        vec![
            specimen(
                "Single & Chord Combinations",
                "4PX RADIUS · MONOSPACE",
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(24.0))
                    .child(labeled("Command Palette", view().flex_row().gap(px(4.0)).child(Kbd::new("⌘")).child(Kbd::new("K"))))
                    .child(labeled("Toggle Theme", view().flex_row().gap(px(4.0)).child(Kbd::new("⌘")).child(Kbd::new("⇧")).child(Kbd::new("D"))))
                    .child(labeled("Dismiss", Kbd::new("ESC")))
                    .child(labeled("Confirm", Kbd::new("↩"))),
            ),
            usage(r#"Kbd::new("⌘K")"#),
        ],
    )
}