use nsh_components::prelude::*;
use nsh_core::prelude::*;

use crate::doc::{doc_page, open_specimen, specimen, usage};

pub fn table(go_home: impl Fn() + 'static) -> AnyElement {
    let sel = signal(0usize);

    let status = |tone: DotTone, label: &'static str| -> AnyElement {
        view()
            .flex_row()
            .items_center()
            .gap(px(7.0))
            .child(StatusDot::new(tone))
            .child(
                text(label)
                    .text_size(px(12.0))
                    .text_color(move || theme().colors.on_surface_secondary),
            )
            .into_element()
    };

    let selectable = Table::new(vec![
        TableColumn::left("组件族"),
        TableColumn::left("状态").width(100.0),
        TableColumn::left("圆角").width(100.0),
        TableColumn::right("渲染耗时").width(100.0),
    ])
    .selected(sel)
    .row(vec![
        Table::text_cell("Button", true),
        status(DotTone::Accent, "稳定"),
        Table::numeric_cell("4 / 6 / 8 px"),
        Table::numeric_cell("0.18 ms"),
    ])
    .row(vec![
        Table::text_cell("Slider", true),
        status(DotTone::Gold, "精选"),
        Table::numeric_cell("full"),
        Table::numeric_cell("0.21 ms"),
    ])
    .row(vec![
        Table::text_cell("ModalDialog", true),
        status(DotTone::Success, "就绪"),
        Table::numeric_cell("10 px"),
        Table::numeric_cell("0.32 ms"),
    ]);

    let readonly = Table::new(vec![
        TableColumn::left("令牌角色"),
        TableColumn::left("浅色值").width(110.0),
        TableColumn::left("深色值").width(110.0),
        TableColumn::right("对比度").width(90.0),
    ])
    .row(vec![
        Table::text_cell("surface", false),
        Table::numeric_cell("#FAF9F6"),
        Table::numeric_cell("#0C0E13"),
        Table::numeric_cell("17.34 : 1"),
    ])
    .row(vec![
        Table::text_cell("accent (Klein Blue)", false),
        Table::numeric_cell("#002FA7"),
        Table::numeric_cell("#2351D4"),
        Table::numeric_cell("10.15 : 1"),
    ]);

    doc_page(
        "DATA & DISPLAY",
        "Table",
        "无竖向网格线的 Monograph 数据表：左对齐文本、右对齐等宽数字与单点状态指示。",
        go_home,
        vec![
            open_specimen("Selectable Rows (Click to Select)", "INTERACTIVE SELECTION", selectable),
            open_specimen("Read-only Reference Table", "STATIC", readonly),
            usage(r#"let selected = signal(0usize);
Table::new(vec![
    TableColumn::left("名称"),
    TableColumn::right("耗时").width(100.0),
])
.selected(selected)
.row(vec![Table::text_cell("Button", true), Table::numeric_cell("0.18 ms")])"#),
        ],
    )
}

pub fn card(go_home: impl Fn() + 'static) -> AnyElement {
    let mk = |variant: CardVariant, tag: &'static str, desc: &'static str| {
        view().flex_1().child(
            Card::new()
                .variant(variant)
                .padding(20.0)
                .gap(10.0)
                .child(
                    text(tag)
                        .text_size(px(10.0))
                        .font_family(move || theme().typography.font_mono)
                        .letter_spacing(px(1.0))
                        .text_color(move || theme().colors.on_surface_muted),
                )
                .child(
                    text(desc)
                        .text_size(px(13.0))
                        .text_color(move || theme().colors.on_surface_secondary),
                ),
        )
    };

    doc_page(
        "DATA & DISPLAY",
        "Card",
        "10px 圆角容器表面，提供 Raised（抬升微边）、Sunken（沉降槽）与 Outline（纯发丝线）三种变体。",
        go_home,
        vec![
            open_specimen(
                "Variants",
                "RAISED · SUNKEN · OUTLINE",
                view()
                    .flex_row()
                    .gap(px(16.0))
                    .child(mk(CardVariant::Raised, "CARDVARIANT::RAISED", "默认抬升棉纸 + 1px 微光顶边与贴底接触影。"))
                    .child(mk(CardVariant::Sunken, "CARDVARIANT::SUNKEN", "沉降槽表面，适合次级说明、代码预览或分组托盘。"))
                    .child(mk(CardVariant::Outline, "CARDVARIANT::OUTLINE", "零阴影纯发丝线容器，直接承接主画布底色。")),
            ),
            usage(r#"Card::new()
    .variant(CardVariant::Raised)
    .padding(24.0)
    .child(text("内容"))"#),
        ],
    )
}

pub fn pigment_plate(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "DATA & DISPLAY",
        "PigmentPlate",
        "14px 圆角高饱和纯色展板，提供 Accent（可换主色）、Ink（极简墨黑）与 Vermilion（朱砂印）三款色调。",
        go_home,
        vec![
            open_specimen(
                "Tones",
                "ACCENT · INK · VERMILION",
                view()
                    .flex_col()
                    .gap(px(16.0))
                    .child(
                        view()
                            .flex_row()
                            .gap(px(16.0))
                            .child(
                                view().flex_1().child(
                                    PigmentPlate::new()
                                        .tone(PigmentTone::Accent)
                                        .eyebrow("PIGMENTTONE::ACCENT")
                                        .eyebrow_trailing("SWAPPABLE")
                                        .headline("99.94%")
                                        .body("随主题主色实时联动（克莱因蓝 / 朱砂 / 深松 / 曜石黑）。"),
                                ),
                            )
                            .child(
                                view().flex_1().child(
                                    PigmentPlate::new()
                                        .tone(PigmentTone::Ink)
                                        .eyebrow("PIGMENTTONE::INK")
                                        .eyebrow_trailing("MONOCHROME")
                                        .headline("17.34 : 1")
                                        .body("极致克制的反白墨色展板，浅色为碳墨黑、深色自动反转为暖象牙。"),
                                ),
                            ),
                    )
                    .child(
                        PigmentPlate::new()
                            .tone(PigmentTone::Vermilion)
                            .eyebrow("PIGMENTTONE::VERMILION")
                            .eyebrow_trailing("EDITION SEAL")
                            .headline("Red Full Moon")
                            .body("用于重要专题头或精选通告，克制与主色错峰出场。"),
                    ),
            ),
            usage(r#"PigmentPlate::new()
    .tone(PigmentTone::Accent)
    .eyebrow("PLATE 01")
    .headline("99.94%")
    .body("整块纯色沉淀视觉重心。")"#),
        ],
    )
}

pub fn divider(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "DATA & DISPLAY",
        "Divider",
        "1px 水平与竖直发丝分割线，提供默认与 Subtle 极淡两种深度。",
        go_home,
        vec![
            specimen(
                "Horizontal & Vertical Variants",
                "DEFAULT · SUBTLE",
                view()
                    .flex_col()
                    .gap(px(16.0))
                    .child(text("Default Horizontal").text_size(px(12.0)).text_color(move || theme().colors.on_surface_muted))
                    .child(Divider::horizontal())
                    .child(text("Subtle Horizontal").text_size(px(12.0)).text_color(move || theme().colors.on_surface_muted))
                    .child(Divider::horizontal().subtle())
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .h(px(28.0))
                            .gap(px(16.0))
                            .child(text("左栏").text_size(px(13.0)).text_color(move || theme().colors.on_surface))
                            .child(Divider::vertical())
                            .child(text("中栏").text_size(px(13.0)).text_color(move || theme().colors.on_surface))
                            .child(Divider::vertical().subtle())
                            .child(text("右栏").text_size(px(13.0)).text_color(move || theme().colors.on_surface)),
                    ),
            ),
            usage(r#"Divider::horizontal()
Divider::horizontal().subtle()
Divider::vertical()"#),
        ],
    )
}

pub fn list_view(go_home: impl Fn() + 'static) -> AnyElement {
    let sw = signal(true);

    doc_page(
        "DATA & DISPLAY",
        "ListView & PropertyList",
        "支持去卡片发丝线或 10px 抬升容器的设置列表，以及双列等宽键值检查表。",
        go_home,
        vec![
            open_specimen(
                "Cardless ListView (Default)",
                "HAIRLINE ONLY",
                ListView::new()
                    .row(
                        ListRow::new("静态画布记忆化")
                            .subtitle("悬停与缩放不触发布局重算。")
                            .leading(StatusDot::new(DotTone::Success).size(6.0))
                            .trailing(Switch::new(sw)),
                    )
                    .row(
                        ListRow::new("导出 DESIGN.md")
                            .subtitle("输出规范 JSON / CSS 令牌。")
                            .leading(StatusDot::new(DotTone::Accent).size(6.0))
                            .trailing(Kbd::new("⌘E"))
                            .on_press(|| {}),
                    ),
            ),
            open_specimen(
                "Contained ListView",
                "LISTVIEW::CONTAINED()",
                ListView::new()
                    .contained()
                    .row(ListRow::new("Porcelain Ivory").subtitle("日间主画布 #FAF9F6").trailing(Badge::new("LIGHT")))
                    .row(ListRow::new("Velvet Ink").subtitle("暗夜主画布 #0C0E13").trailing(Badge::new("DARK"))),
            ),
            open_specimen(
                "PropertyList (Key-Value Inspector)",
                "TABULAR MONOSPACE",
                PropertyList::new()
                    .entry("Crate", "nsh-components")
                    .entry("Edition", "2024")
                    .entry("Control Radius", "4 / 6 / 8 px")
                    .entry("Motion Enter", "220 ms"),
            ),
            usage(r#"ListView::new()
    .contained()
    .row(ListRow::new("自动保存").trailing(Switch::new(enabled)))"#),
        ],
    )
}

pub fn tree_view(go_home: impl Fn() + 'static) -> AnyElement {
    let sel = signal(SharedString::new_static("theme.rs"));

    let nodes = vec![TreeNode::branch(
        "root",
        "crates/nsh-components",
        vec![
            TreeNode::branch(
                "src",
                "src",
                vec![
                    TreeNode::leaf("theme.rs", "theme.rs").meta("tokens"),
                    TreeNode::leaf("button.rs", "button.rs").meta("R4/6/8"),
                    TreeNode::leaf("overlay.rs", "overlay.rs").meta("modal"),
                    TreeNode::leaf("calendar.rs", "calendar.rs").meta("date"),
                ],
            ),
            TreeNode::branch(
                "examples",
                "examples",
                vec![TreeNode::leaf("gallery", "gallery/main.rs").meta("docs")],
            )
            .expanded(false),
            TreeNode::leaf("Cargo.toml", "Cargo.toml").meta("crate"),
        ],
    )];

    doc_page(
        "DATA & DISPLAY",
        "TreeView",
        "层级目录树与大纲视图，支持展开/收起分支、元信息标注与选中单点高亮。",
        go_home,
        vec![
            open_specimen("Interactive Outline Tree", "CLICK TO EXPAND OR SELECT", TreeView::new(nodes, sel)),
            usage(r#"let selected = signal(SharedString::new_static("theme.rs"));
TreeView::new(vec![
    TreeNode::branch("src", "src", vec![
        TreeNode::leaf("theme.rs", "theme.rs").meta("tokens"),
    ]),
], selected)"#),
        ],
    )
}

pub fn stat_strip(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "DATA & DISPLAY",
        "StatStrip",
        "无卡片的上下 1px 发丝线 KPI 指标条，支持 Default / Accent / Vermilion 三种数值强调。",
        go_home,
        vec![
            open_specimen(
                "Tones & Notes",
                "DEFAULT · ACCENT · VERMILION",
                StatStrip::new(vec![
                    StatItem::new("INK CONTRAST", "17.34 : 1").note("WCAG AAA"),
                    StatItem::new("ACCENT RATIO", "10.15 : 1").tone(StatTone::Accent).note("Primary"),
                    StatItem::new("ERRORS", "0").tone(StatTone::Vermilion).note("Zero drift"),
                    StatItem::new("BUDGET", "8.00 ms").note("120Hz"),
                ]),
            ),
            usage(r#"StatStrip::new(vec![
    StatItem::new("CONTRAST", "10.15 : 1").tone(StatTone::Accent),
    StatItem::new("BUDGET", "8.00 ms"),
])"#),
        ],
    )
}

pub fn meter(go_home: impl Fn() + 'static) -> AnyElement {
    let v = signal(0.76f32);
    let r5 = signal(4u8);
    let r8 = signal(6u8);

    doc_page(
        "DATA & DISPLAY",
        "RadialGauge & Rating",
        "原生 Canvas 2D 绘制的精密环形仪表与哑光暖金交互评分控件。",
        go_home,
        vec![
            specimen(
                "RadialGauge Variants",
                "INK · ACCENT · CUSTOM DIAMETER",
                view()
                    .flex_col()
                    .gap(px(18.0))
                    .child(
                        view()
                            .flex_row()
                            .items_end()
                            .gap(px(32.0))
                            .child(RadialGauge::new(v).size(76.0).label("COMPACT 76PX"))
                            .child(RadialGauge::new(v).label("DEFAULT INK"))
                            .child(RadialGauge::new(v).accent().label("ACCENT RING")),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap(px(8.0))
                            .child(Button::new("− 12%").variant(ButtonVariant::Secondary).size(ButtonSize::Sm).on_press(move || {
                                v.set((v.get_untracked() - 0.12).clamp(0.0, 1.0));
                            }))
                            .child(Button::new("+ 12%").variant(ButtonVariant::Ink).size(ButtonSize::Sm).on_press(move || {
                                v.set((v.get_untracked() + 0.12).clamp(0.0, 1.0));
                            })),
                    ),
            ),
            specimen(
                "Rating Variants",
                "5-STAR DEFAULT · 8-STAR CUSTOM",
                view()
                    .flex_col()
                    .gap(px(12.0))
                    .child(Rating::new(r5))
                    .child(Rating::new(r8).max(8)),
            ),
            usage(r#"let v = signal(0.76);
RadialGauge::new(v).accent().label("COVERAGE")"#),
        ],
    )
}

pub fn code_block(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "DATA & DISPLAY",
        "CodeBlock & InlineCode",
        "沉降表面等宽代码块（内置原生系统剪贴板一键复制与 1.4s 反馈）及 4px 行内代码片段。",
        go_home,
        vec![
            open_specimen(
                "Titled CodeBlock (With Native Copy)",
                "COPYABLE · SURFACE_SUNKEN",
                CodeBlock::new(r#"use nsh_components::prelude::*;

let btn = Button::new("导出快照")
    .variant(ButtonVariant::Ink)
    .size(ButtonSize::Md);"#)
                .title("RUST · EXAMPLE"),
            ),
            open_specimen(
                "Minimal Block & InlineCode",
                "COPYABLE(FALSE) · INLINE",
                view()
                    .flex_col()
                    .gap(px(14.0))
                    .child(CodeBlock::new("cargo run -p nsh-components --example gallery").copyable(false))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .child(text("使用").text_size(px(13.0)).text_color(move || theme().colors.on_surface_secondary))
                            .child(InlineCode::new("set_accent_preset(...)"))
                            .child(text("即可全局切换矿物主色。").text_size(px(13.0)).text_color(move || theme().colors.on_surface_secondary)),
                    ),
            ),
            usage(r#"CodeBlock::new("cargo test -p nsh-components")
    .title("SHELL")"#),
        ],
    )
}