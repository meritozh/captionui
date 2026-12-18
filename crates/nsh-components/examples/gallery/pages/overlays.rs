use nsh_components::prelude::*;
use nsh_core::prelude::*;

use crate::doc::{doc_page, open_specimen, specimen, usage};

pub fn modal_dialog(go_home: impl Fn() + 'static) -> AnyElement {
    let open_form = signal(false);
    let open_danger = signal(false);
    let preset_name = signal("Monograph · Porcelain".to_owned());
    let log = signal("点击按钮体验静止蒙层淡入淡出 + 面板落位动效".to_owned());

    let page = doc_page(
        "OVERLAYS & LAYOUT",
        "ModalDialog",
        "聚焦锁定弹窗：背景蒙层保持静止纯透明度淡入淡出，面板独立以 220ms/140ms 微缩落位，Escape 与遮罩点击均可流畅退场。",
        go_home,
        vec![
            specimen(
                "Variants (Form Confirmation & Destructive Alert)",
                "STATIONARY SCRIM · 220MS ENTER / 140MS EXIT",
                view()
                    .flex_col()
                    .gap(px(14.0))
                    .child(
                        view()
                            .flex_row()
                            .gap(px(10.0))
                            .child(Button::new("打开表单弹窗").variant(ButtonVariant::Ink).on_press(move || open_form.set(true)))
                            .child(Button::new("打开危险确认弹窗").variant(ButtonVariant::Destructive).on_press(move || open_danger.set(true))),
                    )
                    .child(
                        text(move || SharedString::from(log.get()))
                            .text_size(px(12.0))
                            .font_family(move || theme().typography.font_mono)
                            .text_color(move || theme().colors.on_surface_muted),
                    ),
            ),
            usage(r#"let open = signal(false);
ModalDialog::new(open, "创建主题预设")
    .eyebrow("DIALOG · 10PX")
    .description("浅色与深色画布共享同一套语义键名。")
    .action(move || Button::new("取消").variant(ButtonVariant::Secondary).on_press(move || open.set(false)))
    .action(move || Button::new("保存").on_press(move || open.set(false)))"#),
        ],
    );

    view()
        .w_full()
        .child(page)
        .child(
            ModalDialog::new(open_form, "创建主题预设")
                .eyebrow("DIALOG · FORM VARIANT")
                .description("保存后将写入 nsh-components 的 AdaptiveColor 令牌表。")
                .child(move || TextInput::new(preset_name).label("预设名称"))
                .action(move || Button::new("取消").variant(ButtonVariant::Secondary).on_press(move || open_form.set(false)))
                .action(move || {
                    Button::new("保存预设").variant(ButtonVariant::Ink).on_press(move || {
                        log.set(format!("已保存预设: {}", preset_name.get_untracked()));
                        open_form.set(false);
                    })
                }),
        )
        .child(
            ModalDialog::new(open_danger, "确认移除该主题分支")
                .eyebrow("DIALOG · DESTRUCTIVE VARIANT")
                .description("移除后无法自动撤销，依赖该分支的预览将回退至默认 NSH Monograph。")
                .action(move || Button::new("保留分支").variant(ButtonVariant::Secondary).on_press(move || open_danger.set(false)))
                .action(move || {
                    Button::new("确认移除").variant(ButtonVariant::Destructive).on_press(move || {
                        log.set("已确认移除分支".to_owned());
                        open_danger.set(false);
                    })
                }),
        )
        .into_element()
}

pub fn drawer(go_home: impl Fn() + 'static) -> AnyElement {
    let open_r = signal(false);
    let open_l = signal(false);
    let pad = signal(16.0f64);

    let page = doc_page(
        "OVERLAYS & LAYOUT",
        "Drawer",
        "左右侧边抽屉：静止蒙层淡入淡出 + 侧边面板 220ms 指数减速水平滑入，适合参数检查器与二级导航。",
        go_home,
        vec![
            specimen(
                "Sides",
                "DRAWERSIDE::RIGHT · DRAWERSIDE::LEFT",
                view()
                    .flex_row()
                    .gap(px(10.0))
                    .child(Button::new("右侧检查器抽屉").variant(ButtonVariant::Ink).on_press(move || open_r.set(true)))
                    .child(Button::new("左侧导航抽屉").variant(ButtonVariant::Secondary).on_press(move || open_l.set(true))),
            ),
            usage(r#"Drawer::new(open, "参数检查器")
    .side(DrawerSide::Right)
    .width(380.0)
    .child(move || NumberInput::new(pad).label("内边距"))"#),
        ],
    );

    view()
        .w_full()
        .child(page)
        .child(
            Drawer::new(open_r, "右侧参数检查器")
                .side(DrawerSide::Right)
                .eyebrow("DRAWERSIDE::RIGHT")
                .description("背景蒙层静止淡入淡出，面板平稳滑入。")
                .child(move || NumberInput::new(pad).label("内边距").range(4.0, 48.0).step(4.0).unit(" px"))
                .footer_action(move || Button::new("关闭").variant(ButtonVariant::Secondary).on_press(move || open_r.set(false)))
                .footer_action(move || Button::new("应用").variant(ButtonVariant::Ink).on_press(move || open_r.set(false))),
        )
        .child(
            Drawer::new(open_l, "左侧导航抽屉")
                .side(DrawerSide::Left)
                .width(300.0)
                .eyebrow("DRAWERSIDE::LEFT")
                .child(|| {
                    ListView::new()
                        .row(ListRow::new("工作区概览").trailing(StatusDot::new(DotTone::Accent)))
                        .row(ListRow::new("令牌审计").trailing(Badge::new("PASS").variant(BadgeVariant::Success)))
                })
                .footer_action(move || Button::new("关闭").variant(ButtonVariant::Secondary).on_press(move || open_l.set(false))),
        )
        .into_element()
}

pub fn popover_menu(go_home: impl Fn() + 'static) -> AnyElement {
    let open = signal(false);
    let anchor = element_ref();
    let status = signal("点击触发按钮打开同心下拉菜单".to_owned());

    doc_page(
        "OVERLAYS & LAYOUT",
        "PopoverMenu",
        "锚定触发器的同心圆角下拉菜单（6px 菜单项 + 4px 托盘内边距 = 10px 外框），带快捷键提示与朱砂危险项。",
        go_home,
        vec![
            specimen(
                "Anchored Menu",
                "CONCENTRIC 10PX TRAY · 150MS FADE",
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        view().element_ref(&anchor).child(
                            Button::new("打开操作菜单")
                                .variant(ButtonVariant::Secondary)
                                .trailing_icon(Lucide::ChevronDown)
                                .on_press(move || open.set(!open.get_untracked())),
                        ),
                    )
                    .child(
                        text(move || SharedString::from(status.get()))
                            .text_size(px(12.0))
                            .font_family(move || theme().typography.font_mono)
                            .text_color(move || theme().colors.on_surface_muted),
                    )
                    .child(PopoverMenu::new(
                        open,
                        anchor,
                        vec![
                            MenuItem::action("导出 DESIGN.md", move || status.set("触发 -> 导出 DESIGN.md".to_owned())).shortcut("⌘E"),
                            MenuItem::action("复制组件代码", move || status.set("触发 -> 复制组件代码".to_owned())).shortcut("⌘C"),
                            MenuItem::Separator,
                            MenuItem::action("删除当前快照", move || status.set("触发 -> 删除快照".to_owned())).shortcut("⌫").destructive(),
                        ],
                    )),
            ),
            usage(r#"PopoverMenu::new(open, anchor, vec![
    MenuItem::action("导出", || {}).shortcut("⌘E"),
    MenuItem::Separator,
    MenuItem::action("删除", || {}).destructive(),
])"#),
        ],
    )
}

pub fn context_menu(go_home: impl Fn() + 'static) -> AnyElement {
    let status = signal("在下方卡片任意位置点击鼠标右键".to_owned());

    doc_page(
        "OVERLAYS & LAYOUT",
        "ContextMenu",
        "包裹任意目标元素的右键上下文菜单，精准锚定指针坐标并支持点击外部或 Escape 关闭。",
        go_home,
        vec![
            open_specimen(
                "Right-Click Target Surface",
                "POINTER ANCHORED",
                ContextMenu::new(
                    Card::new()
                        .padding(32.0)
                        .child(
                            text("RIGHT-CLICK HERE")
                                .text_size(px(10.0))
                                .font_family(move || theme().typography.font_mono)
                                .letter_spacing(px(1.2))
                                .text_color(move || theme().colors.on_surface_muted),
                        )
                        .child(
                            text(move || SharedString::from(status.get()))
                                .text_size(px(14.0))
                                .text_color(move || theme().colors.on_surface),
                        ),
                    vec![
                        MenuItem::action("新建副本", move || status.set("右键触发 -> 新建副本".to_owned())).shortcut("⌘D"),
                        MenuItem::action("检查对比度", move || status.set("右键触发 -> 检查对比度".to_owned())).shortcut("⌘I"),
                        MenuItem::Separator,
                        MenuItem::action("移除对象", move || status.set("右键触发 -> 移除对象".to_owned())).destructive(),
                    ],
                ),
            ),
            usage(r#"ContextMenu::new(target_view, vec![
    MenuItem::action("复制", || {}).shortcut("⌘C"),
    MenuItem::Separator,
    MenuItem::action("删除", || {}).destructive(),
])"#),
        ],
    )
}

pub fn command_palette(go_home: impl Fn() + 'static) -> AnyElement {
    let open = signal(false);
    let last = signal("点击下方按钮启动实时过滤命令面板".to_owned());

    let page = doc_page(
        "OVERLAYS & LAYOUT",
        "CommandPalette",
        "520px 居中命令面板，支持关键词实时过滤、分组等宽标题与快捷键键帽。",
        go_home,
        vec![
            specimen(
                "Interactive Launcher",
                "520PX · LIVE FILTERING",
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(Button::new("打开命令面板 ⌘K").variant(ButtonVariant::Ink).on_press(move || open.set(true)))
                    .child(
                        text(move || SharedString::from(last.get()))
                            .text_size(px(12.0))
                            .font_family(move || theme().typography.font_mono)
                            .text_color(move || theme().colors.on_surface_muted),
                    ),
            ),
            usage(r#"CommandPalette::new(open, vec![
    CommandItem::new("THEME", "切换浅色 / 深色", || {}).shortcut("⌘⇧D"),
])"#),
        ],
    );

    view()
        .w_full()
        .child(page)
        .child(CommandPalette::new(
            open,
            vec![
                CommandItem::new("THEME", "切换浅色 / 深色外观", move || {
                    let next = if dark() { Appearance::Light } else { Appearance::Dark };
                    set_color_scheme(next);
                    last.set("执行 -> 切换外观".to_owned());
                })
                .keywords("dark light mode")
                .shortcut("⌘⇧D"),
                CommandItem::new("ACCENT", "切换主色为 Klein Blue", move || {
                    set_accent_preset(AccentPreset::KleinBlue);
                    last.set("执行 -> Klein Blue".to_owned());
                })
                .keywords("blue ikb"),
                CommandItem::new("ACCENT", "切换主色为 Vermilion", move || {
                    set_accent_preset(AccentPreset::Vermilion);
                    last.set("执行 -> Vermilion".to_owned());
                })
                .keywords("red vermilion"),
                CommandItem::new("ACCENT", "切换主色为 Forest", move || {
                    set_accent_preset(AccentPreset::Forest);
                    last.set("执行 -> Forest".to_owned());
                })
                .keywords("green forest"),
            ],
        ))
        .into_element()
}

pub fn hover_card(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "OVERLAYS & LAYOUT",
        "HoverCard",
        "指针悬停触发的 10px 预览浮层（150ms 淡入落位），支持自定义宽度。",
        go_home,
        vec![
            specimen(
                "Default (280px) & Compact (220px)",
                "POINTER HOVER · 150MS SETTLE",
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(20.0))
                    .child(HoverCard::new(
                        Button::new("悬停查看作者名片").variant(ButtonVariant::Secondary),
                        || {
                            view()
                                .flex_col()
                                .gap(px(8.0))
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(10.0))
                                        .child(Avatar::new("YK").status(DotTone::Accent))
                                        .child(
                                            view()
                                                .flex_col()
                                                .child(text("NSH Monograph").text_size(px(13.0)).font_weight(FontWeight::SEMIBOLD).text_color(move || theme().colors.on_surface))
                                                .child(text("Design System v0.1").text_size(px(11.0)).font_family(move || theme().typography.font_mono).text_color(move || theme().colors.on_surface_muted)),
                                        ),
                                )
                                .child(text("92% 无彩瓷白/丝绒靛墨骨架，搭配可替换矿物主色。").text_size(px(12.0)).text_color(move || theme().colors.on_surface_secondary))
                        },
                    ))
                    .child(
                        HoverCard::new(Badge::new("HOVER · 220PX").dot(DotTone::Gold), || {
                            text("紧凑宽度 220px 预览卡，适合参数或令牌速览。")
                                .text_size(px(12.0))
                                .text_color(move || theme().colors.on_surface_secondary)
                        })
                        .width(220.0),
                    ),
            ),
            usage(r#"HoverCard::new(trigger, || {
    text("悬浮预览内容")
}).width(280.0)"#),
        ],
    )
}

pub fn accordion(go_home: impl Fn() + 'static) -> AnyElement {
    let open = signal(Some(0usize));

    doc_page(
        "OVERLAYS & LAYOUT",
        "Accordion",
        "去卡片化的 1px 水平发丝折叠列表，用等宽 `+ / −` 与右侧元信息建立清晰节奏。",
        go_home,
        vec![
            open_specimen(
                "Hairline Accordion",
                "CARDLESS · SINGLE OPEN",
                Accordion::new(
                    vec![
                        AccordionItem::new("为什么采用 92-6-2 色彩纪律？", || {
                            text("让日常控件保持墨黑与象牙白的绝对克制，才能让克莱因蓝、朱砂与暖金在关键节点真正具备高级感。")
                                .text_size(px(13.0))
                                .text_color(move || theme().colors.on_surface_secondary)
                        })
                        .meta("COLOR"),
                        AccordionItem::new("圆角如何随尺寸保持一致比例？", || {
                            text("小/中/大按钮（28/34/40px）分别采用 4/6/8px 圆角，悬浮菜单采用 6px 项 + 4px 内边距 = 10px 同心圆角。")
                                .text_size(px(13.0))
                                .text_color(move || theme().colors.on_surface_secondary)
                        })
                        .meta("SHAPES"),
                        AccordionItem::new("动效如何兼顾高频快捷键与浮层过渡？", || {
                            text("键盘瞬发操作保持 0ms 零延迟；弹窗与抽屉保持静止蒙层淡入淡出，面板 220ms 进 / 140ms 出。")
                                .text_size(px(13.0))
                                .text_color(move || theme().colors.on_surface_secondary)
                        })
                        .meta("MOTION"),
                    ],
                    open,
                ),
            ),
            usage(r#"let open = signal(Some(0usize));
Accordion::new(vec![
    AccordionItem::new("标题", || text("展开内容")).meta("01"),
], open)"#),
        ],
    )
}

pub fn split_pane(go_home: impl Fn() + 'static) -> AnyElement {
    let ratio = signal(0.38f32);

    doc_page(
        "OVERLAYS & LAYOUT",
        "SplitPane",
        "可拖拽水平分栏容器：1px 视觉发丝线配 9px 隐形热区，拖拽时高亮主色并按上下限平滑缩放。",
        go_home,
        vec![
            open_specimen(
                "Draggable Split View",
                "DRAG CENTER 1PX HAIRLINE",
                SplitPane::new(
                    ratio,
                    view().flex_col().p(px(18.0)).gap(px(10.0)).child(
                        text("LEFT PANE")
                            .text_size(px(10.0))
                            .font_family(move || theme().typography.font_mono)
                            .text_color(move || theme().colors.on_surface_muted),
                    ).child(
                        PropertyList::new()
                            .entry("Min Ratio", "20%")
                            .entry("Max Ratio", "80%")
                            .entry("Handle", "1px / 9px hit"),
                    ),
                    view().flex_col().p(px(18.0)).gap(px(10.0)).child(
                        text("RIGHT PANE")
                            .text_size(px(10.0))
                            .font_family(move || theme().typography.font_mono)
                            .text_color(move || theme().colors.on_surface_muted),
                    ).child(
                        text(move || SharedString::from(format!("当前左栏占比：{:.0}%（拖动中间竖线调整）", ratio.get() * 100.0)))
                            .text_size(px(13.0))
                            .font_family(move || theme().typography.font_mono)
                            .tabular_nums()
                            .text_color(move || theme().colors.on_surface_secondary),
                    ),
                )
                .bounds(0.22, 0.78)
                .height(210.0),
            ),
            usage(r#"let ratio = signal(0.4);
SplitPane::new(ratio, left_view, right_view)
    .bounds(0.2, 0.8)
    .height(240.0)"#),
        ],
    )
}