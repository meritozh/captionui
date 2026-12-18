use nsh_components::prelude::*;
use nsh_core::prelude::*;

use crate::doc::{doc_page, open_specimen, specimen, usage};

pub fn tabs(go_home: impl Fn() + 'static) -> AnyElement {
    let active = signal(0usize);

    doc_page(
        "NAVIGATION",
        "Tabs",
        "克制下划线页签（1.5px 墨色底线），各状态字号恒定以消除切换抖动。",
        go_home,
        vec![
            specimen(
                "Interactive Tabs",
                "1.5PX INK INDICATOR · ZERO LAYOUT SHIFT",
                view()
                    .flex_col()
                    .gap(px(16.0))
                    .child(Tabs::new(
                        vec![
                            TabItem::new("overview", "概览"),
                            TabItem::new("tokens", "令牌"),
                            TabItem::new("a11y", "无障碍"),
                            TabItem::new("motion", "动效"),
                        ],
                        active,
                    ))
                    .child(
                        text(move || {
                            let label = match active.get() {
                                0 => "当前页签：概览 — 展示组件结构与默认视觉。",
                                1 => "当前页签：令牌 — 所有数值映射自 docs/design-system/DESIGN.md。",
                                2 => "当前页签：无障碍 — 全部组合满足 WCAG AA 对比度。",
                                _ => "当前页签：动效 — 遵循交互频率与 reduce_motion()。",
                            };
                            SharedString::new_static(label)
                        })
                        .text_size(px(13.0))
                        .text_color(move || theme().colors.on_surface_secondary),
                    ),
            ),
            usage(r#"let tab = signal(0usize);
Tabs::new(vec![
    TabItem::new("a", "概览"),
    TabItem::new("b", "令牌"),
], tab)"#),
        ],
    )
}

pub fn segmented(go_home: impl Fn() + 'static) -> AnyElement {
    let mode = signal(0usize);
    let range = signal(1usize);

    doc_page(
        "NAVIGATION",
        "Segmented",
        "同心圆角分段切换器（4px 抬升滑块嵌套于 6px 沉降槽内）。",
        go_home,
        vec![
            specimen(
                "Variants",
                "CONCENTRIC 4PX + 2PX = 6PX",
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(24.0))
                    .child(Segmented::new(
                        vec![
                            TabItem::new("list", "列表"),
                            TabItem::new("grid", "画廊"),
                            TabItem::new("code", "令牌"),
                        ],
                        mode,
                    ))
                    .child(Segmented::new(
                        vec![
                            TabItem::new("1d", "24H"),
                            TabItem::new("7d", "7D"),
                            TabItem::new("30d", "30D"),
                        ],
                        range,
                    )),
            ),
            usage(r#"let mode = signal(0usize);
Segmented::new(vec![
    TabItem::new("list", "列表"),
    TabItem::new("grid", "画廊"),
], mode)"#),
        ],
    )
}

pub fn breadcrumb(go_home: impl Fn() + 'static) -> AnyElement {
    let clicked = signal("点击任一祖先节点测试回调".to_owned());

    doc_page(
        "NAVIGATION",
        "Breadcrumb",
        "等宽斜杠 `/` 分隔的路径导航，末级节点以主墨色定焦。",
        go_home,
        vec![
            specimen(
                "Interactive Trail",
                "12PX · HAIRLINE SLASH",
                view()
                    .flex_col()
                    .gap(px(14.0))
                    .child(Breadcrumb::new(vec![
                        BreadcrumbItem::link("Workspace", move || clicked.set("导航 -> Workspace".to_owned())),
                        BreadcrumbItem::link("crates", move || clicked.set("导航 -> crates".to_owned())),
                        BreadcrumbItem::link("nsh-components", move || clicked.set("导航 -> nsh-components".to_owned())),
                        BreadcrumbItem::current("Breadcrumb"),
                    ]))
                    .child(
                        text(move || SharedString::from(clicked.get()))
                            .text_size(px(12.0))
                            .font_family(move || theme().typography.font_mono)
                            .text_color(move || theme().colors.on_surface_muted),
                    ),
            ),
            usage(r#"Breadcrumb::new(vec![
    BreadcrumbItem::link("Workspace", || {}),
    BreadcrumbItem::current("Settings"),
])"#),
        ],
    )
}

pub fn pagination(go_home: impl Fn() + 'static) -> AnyElement {
    let p1 = signal(2usize);
    let p2 = signal(4usize);

    doc_page(
        "NAVIGATION",
        "Pagination",
        "28px / 4px 紧凑分页条，右侧配等宽 `PAGE x / y` 读数。",
        go_home,
        vec![
            specimen(
                "Variants",
                "5 PAGES · 7 PAGES",
                view()
                    .flex_col()
                    .gap(px(20.0))
                    .child(Pagination::new(p1, 5))
                    .child(Divider::horizontal().subtle())
                    .child(Pagination::new(p2, 7)),
            ),
            usage(r#"let page = signal(1usize);
Pagination::new(page, 6)"#),
        ],
    )
}

pub fn stepper(go_home: impl Fn() + 'static) -> AnyElement {
    let active = signal(1usize);
    let static_step = signal(2usize);

    doc_page(
        "NAVIGATION",
        "Stepper",
        "单色碳墨多步骤进度条，已完成步骤自动切换为 `✓` 并点亮 1px 连接发丝线。",
        go_home,
        vec![
            specimen(
                "Interactive Stepper (Click Any Step)",
                "INTERACTIVE · WITH SUBTITLES",
                view()
                    .flex_col()
                    .gap(px(18.0))
                    .child(Stepper::new(
                        vec![
                            StepItem::new("对齐审美").subtitle("DESIGN.md"),
                            StepItem::new("构建原子").subtitle("nsh-components"),
                            StepItem::new("原生验收").subtitle("Gallery Docs"),
                            StepItem::new("发布归档").subtitle("v0.1.0"),
                        ],
                        active,
                    ))
                    .child(
                        view()
                            .flex_row()
                            .gap(px(8.0))
                            .child(Button::new("上一步").variant(ButtonVariant::Secondary).size(ButtonSize::Sm).on_press(move || {
                                active.set(active.get_untracked().saturating_sub(1));
                            }))
                            .child(Button::new("下一步").variant(ButtonVariant::Ink).size(ButtonSize::Sm).on_press(move || {
                                active.set((active.get_untracked() + 1).min(3));
                            })),
                    ),
            ),
            specimen(
                "Read-only Display Variant",
                "NON-INTERACTIVE",
                Stepper::new(
                    vec![
                        StepItem::new("解析数据"),
                        StepItem::new("构建比例尺"),
                        StepItem::new("绘制静态层"),
                    ],
                    static_step,
                )
                .interactive(false),
            ),
            usage(r#"let step = signal(1usize);
Stepper::new(vec![
    StepItem::new("定义规范").subtitle("DESIGN.md"),
    StepItem::new("构建组件"),
], step)"#),
        ],
    )
}

pub fn app_shell(go_home: impl Fn() + 'static) -> AnyElement {
    let mini_nav = signal(0usize);

    doc_page(
        "NAVIGATION",
        "AppShell",
        "228px 沉降侧边栏 + 1px 竖向墨线 + 46px 顶栏 + 开放式滚动主画布，本组件文档窗口本身即由它构成。",
        go_home,
        vec![
            open_specimen(
                "Embedded Preview",
                "SIDEBAR 228PX · 1PX HAIRLINE",
                view()
                    .w_full()
                    .h(px(300.0))
                    .overflow_hidden()
                    .rounded(move || theme().radii.lg)
                    .border_1()
                    .border_color(move || theme().colors.border)
                    .child(
                        AppShell::new("MINI APP", mini_nav)
                            .section(SidebarSection::new(
                                "WORKSPACE",
                                vec![
                                    SidebarItem::new(0, "概览").dot(DotTone::Accent),
                                    SidebarItem::new(1, "数据").count("12"),
                                    SidebarItem::new(2, "告警").dot(DotTone::Vermilion),
                                ],
                            ))
                            .topbar_left(
                                text("MINI WORKSPACE")
                                    .text_size(px(10.0))
                                    .font_family(move || theme().typography.font_mono)
                                    .text_color(move || theme().colors.on_surface_muted),
                            )
                            .content(
                                view().p(px(24.0)).child(
                                    text(move || SharedString::from(format!("当前选中侧栏索引: {}", mini_nav.get())))
                                        .text_size(px(13.0))
                                        .text_color(move || theme().colors.on_surface_secondary),
                                ),
                            ),
                    ),
            ),
            usage(r#"AppShell::new("APP", selected)
    .section(SidebarSection::new("MAIN", vec![
        SidebarItem::new(0, "概览").dot(DotTone::Accent),
    ]))
    .content(main_view)"#),
        ],
    )
}