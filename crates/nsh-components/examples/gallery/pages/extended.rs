use nsh_components::prelude::*;
use nsh_core::prelude::*;

use crate::doc::{doc_page, open_specimen, specimen, usage};

pub fn link(go_home: impl Fn() + 'static) -> AnyElement {
    let last = signal("点击链接测试 App 路由回调".to_owned());

    doc_page(
        "ACTIONS",
        "Link",
        "基于 nsh_base::Link 的语义超链接：支持 Accent / Subtle 变体、外部打开或应用内路由。",
        go_home,
        vec![
            specimen(
                "Variants & States",
                "ACCENT · SUBTLE · DISABLED",
                view()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(18.0))
                            .child(
                                Link::new("NSH 文档站")
                                    .href("https://nsh.dev")
                                    .open_with(nsh_base::LinkOpenWith::App)
                                    .trailing_icon(Lucide::ArrowUpRight)
                                    .on_open(move |href| last.set(format!("打开 -> {href}"))),
                            )
                            .child(
                                Link::new("查看设计规范")
                                    .variant(LinkVariant::Subtle)
                                    .href("#design-system")
                                    .open_with(nsh_base::LinkOpenWith::App)
                                    .on_open(move |href| last.set(format!("跳转 -> {href}"))),
                            )
                            .child(Link::new("禁用链接").disabled(true)),
                    )
                    .child(
                        text(move || SharedString::from(last.get()))
                            .text_size(px(12.0))
                            .font_family(move || theme().typography.font_mono)
                            .text_color(move || theme().colors.on_surface_muted),
                    ),
            ),
            usage(r#"Link::new("NSH 文档站")
    .href("https://nsh.dev")
    .trailing_icon(Lucide::ArrowUpRight)"#),
        ],
    )
}

pub fn toggle(go_home: impl Fn() + 'static) -> AnyElement {
    let bold = signal(true);
    let italic = signal(false);
    let underline = signal(false);
    let pinned = signal(true);

    doc_page(
        "ACTIONS",
        "Toggle & ToggleGroup",
        "基于 nsh_base::Toggle 与 ToggleGroup 的双态切换按钮及方向键游走分组。",
        go_home,
        vec![
            specimen(
                "ToggleGroup & Standalone Toggle",
                "ROVING FOCUS · MONOCHROME ACTIVE FILL",
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(16.0))
                    .child(
                        ToggleGroup::new()
                            .child(Toggle::new("粗体", bold).size(ToggleSize::Sm).variant(ToggleVariant::Ghost))
                            .child(Toggle::new("斜体", italic).size(ToggleSize::Sm).variant(ToggleVariant::Ghost))
                            .child(Toggle::new("下划线", underline).size(ToggleSize::Sm).variant(ToggleVariant::Ghost)),
                    )
                    .child(Toggle::new("固定面板", pinned).dot(DotTone::Accent)),
            ),
            usage(r#"ToggleGroup::new()
    .child(Toggle::new("粗体", bold))
    .child(Toggle::new("斜体", italic))"#),
        ],
    )
}

pub fn combobox(go_home: impl Fn() + 'static) -> AnyElement {
    let selected = signal(vec![SharedString::new_static("klein")]);

    doc_page(
        "FORMS",
        "Combobox",
        "基于 nsh_base::Combobox 的可搜索筛选下拉选择器，支持单选/多选与一键清空。",
        go_home,
        vec![
            specimen(
                "Filterable Combobox",
                "36PX INPUT · CONCENTRIC POPUP",
                Combobox::new(
                    vec![
                        SelectOption::new("klein", "International Klein Blue"),
                        SelectOption::new("vermilion", "Editorial Vermilion"),
                        SelectOption::new("forest", "Deep Malachite Forest"),
                        SelectOption::new("obsidian", "Pure Obsidian"),
                    ],
                    selected,
                )
                .label("搜索矿物色预设")
                .placeholder("输入关键词筛选..."),
            ),
            usage(r#"let value = signal(vec![SharedString::new_static("klein")]);
Combobox::new(options, value).label("矿物色预设")"#),
        ],
    )
}

pub fn time_field(go_home: impl Fn() + 'static) -> AnyElement {
    let time = signal(TimeOfDay::default());

    doc_page(
        "FORMS",
        "TimeField",
        "基于 nsh_base::TimeField 的分段等宽时间输入，支持方向键步进与 12/24 小时制。",
        go_home,
        vec![
            specimen(
                "24-Hour & Seconds Precision",
                "TABULAR NUMERALS · SEGMENT STEPPING",
                view()
                    .flex_row()
                    .items_end()
                    .gap(px(16.0))
                    .child(TimeField::new(time).label("开始时间（分）"))
                    .child(TimeField::new(time).precision(TimePrecision::Second).label("精确到秒")),
            ),
            usage(r#"let t = signal(TimeOfDay::default());
TimeField::new(t).precision(TimePrecision::Second).label("时间")"#),
        ],
    )
}

pub fn color_picker(go_home: impl Fn() + 'static) -> AnyElement {
    let color = signal(Hsla::from(rgb(0x002FA7)));

    doc_page(
        "FORMS",
        "ColorPicker",
        "基于 nsh_base::ColorPicker 完整组件族（ColorArea / ColorSlider / ColorField / ColorSwatch / ColorEyeDropper）。",
        go_home,
        vec![
            specimen(
                "Interactive Color Picker",
                "HSB AREA · HUE & ALPHA SLIDERS · PRESET SWATCHES",
                ColorPicker::new(color),
            ),
            usage(r#"let color = signal(Hsla::from(rgb(0x002FA7)));
ColorPicker::new(color)"#),
        ],
    )
}

pub fn emoji_picker(go_home: impl Fn() + 'static) -> AnyElement {
    let picked = signal("点击任意表情测试选择".to_owned());

    doc_page(
        "FORMS",
        "EmojiPicker",
        "基于 nsh_base::EmojiPicker 的可搜索表情面板。",
        go_home,
        vec![
            specimen(
                "Searchable Emoji Grid",
                "8 COLUMNS · LIVE FILTER",
                view()
                    .flex_col()
                    .gap(px(10.0))
                    .child(EmojiPicker::new().height(260.0).on_select(move |e| {
                        picked.set(format!("已选择 -> {e}"));
                    }))
                    .child(
                        text(move || SharedString::from(picked.get()))
                            .text_size(px(12.0))
                            .font_family(move || theme().typography.font_mono)
                            .text_color(move || theme().colors.on_surface_muted),
                    ),
            ),
            usage(r#"EmojiPicker::new().on_select(|emoji| { /* ... */ })"#),
        ],
    )
}

pub fn carousel(go_home: impl Fn() + 'static) -> AnyElement {
    let idx = signal(0u32);

    doc_page(
        "DATA & DISPLAY",
        "Carousel",
        "基于 nsh_base::Carousel 的吸附式幻灯片轮播，含前后翻页与指示点。",
        go_home,
        vec![
            open_specimen(
                "Snapping Carousel",
                "KEYBOARD ARROWS · LOOPING",
                Carousel::new(idx)
                    .height(150.0)
                    .looping(true)
                    .slide(
                        view().w_full().h_full().p(px(24.0)).justify_center().child(
                            text("01 · Porcelain Ivory & Velvet Ink")
                                .text_size(px(16.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || theme().colors.on_surface),
                        ),
                    )
                    .slide(
                        view().w_full().h_full().p(px(24.0)).justify_center().child(
                            text("02 · OKLCH Perceptual Mineral Scales")
                                .text_size(px(16.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || theme().colors.on_surface),
                        ),
                    )
                    .slide(
                        view().w_full().h_full().p(px(24.0)).justify_center().child(
                            text("03 · Concentric Architectural Geometry")
                                .text_size(px(16.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || theme().colors.on_surface),
                        ),
                    ),
            ),
            usage(r#"let idx = signal(0u32);
Carousel::new(idx).looping(true).slide(s1).slide(s2)"#),
        ],
    )
}

pub fn data_table(go_home: impl Fn() + 'static) -> AnyElement {
    let cols = vec![
        DataTable::column("token", "TOKEN"),
        DataTable::column("light", "LIGHT"),
        DataTable::column("dark", "DARK"),
        DataTable::numeric_column("ratio", "CONTRAST"),
    ];
    let rows = DataTableRows::new(4)
        .texts("token", ["on_surface", "accent (IKB)", "accent (Vermilion)", "accent (Forest)"])
        .texts("light", ["#141518", "#002FA7", "#B93224", "#1B5E43"])
        .texts("dark", ["#F0EFEA", "#0F47CC", "#D64E3E", "#2D7557"])
        .numbers("ratio", [17.34, 10.15, 5.63, 7.31]);

    doc_page(
        "DATA & DISPLAY",
        "DataTable",
        "基于 nsh_base::DataTable 的虚拟化大数据表格：支持排序、列宽拖拽、列重排与行选择。",
        go_home,
        vec![
            open_specimen(
                "Virtualized Data Table",
                "RESIZABLE COLUMNS · ROW SELECTION",
                DataTable::new(cols, rows).stripe(true).height(200.0),
            ),
            usage(r#"let cols = vec![DataTable::column("name", "NAME"), DataTable::numeric_column("ms", "MS")];
DataTable::new(cols, rows).stripe(true).height(240.0)"#),
        ],
    )
}

pub fn text_view(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "DATA & DISPLAY",
        "TextView",
        "基于 nsh_base::TextView 的 Markdown / HTML 排版视图，内置 Monograph 字体与引用样式。",
        go_home,
        vec![
            specimen(
                "Markdown Document",
                "HEADINGS · BLOCKQUOTE · INLINE CODE",
                TextView::markdown(
                    "## NSH Monograph\n\n克制的 **92-6-2** 色彩纪律与 `OKLCH` 感知色阶。\n\n> 表面分隔依靠 1px 发丝线与微妙顶缘高光，而非厚重阴影。\n\n- 原生文本选择与复制\n- 自动跟随浅色 / 深色主题切换",
                ),
            ),
            usage("TextView::markdown(\"## 标题\\n正文与 `inline_code`\")"),
        ],
    )
}

pub fn editor(go_home: impl Fn() + 'static) -> AnyElement {
    let src = signal("use nsh_components::prelude::*;\n\nfn main() {\n    set_accent_preset(AccentPreset::KleinBlue);\n}\n".to_owned());

    doc_page(
        "DATA & DISPLAY",
        "Editor",
        "基于 nsh_base::Editor 的原生代码编辑器：支持语法高亮、行号、折叠、多光标与键盘编辑。",
        go_home,
        vec![
            open_specimen(
                "Rust Code Editor",
                "SYNTAX HIGHLIGHT · LINE NUMBERS · MULTI-CARET",
                Editor::new(src).language("rust").height(200.0),
            ),
            usage(r#"let code = signal("fn main() {}\n".to_owned());
Editor::new(code).language("rust").height(240.0)"#),
        ],
    )
}

pub fn diff_view(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "DATA & DISPLAY",
        "DiffView",
        "基于 nsh_base::DiffView 的代码对比视图：支持并排/统一视图与词级高亮。",
        go_home,
        vec![
            open_specimen(
                "Split Diff",
                "WORD-LEVEL HIGHLIGHT · MONOGRAPH TINTS",
                DiffView::texts(
                    "let hover = (chosen + 1).min(10);\nlet pressed = (chosen + 2).min(10);\n",
                    "let (hover, pressed) = self.interactive_steps(chosen, on_accent);\n",
                )
                .language("rust")
                .height(170.0),
            ),
            usage(r#"DiffView::texts(old_src, new_src).language("rust").height(220.0)"#),
        ],
    )
}

pub fn rich_editor(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "DATA & DISPLAY",
        "RichEditor",
        "基于 nsh_base::rich_editor 的富文本编辑器，支持块级排版与 ProseMirror 事务模型。",
        go_home,
        vec![
            open_specimen(
                "Structured Prose Editor",
                "PROSEMIRROR KERNEL · MONOGRAPH TYPOGRAPHY",
                RichEditor::new()
                    .placeholder("输入富文本段落、标题或列表...")
                    .height(180.0),
            ),
            usage(r#"RichEditor::new().placeholder("开始写作...").height(220.0)"#),
        ],
    )
}

pub fn terminal(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "DATA & DISPLAY",
        "Terminal",
        "基于 nsh_base::Terminal 的原生虚拟化终端视图，自动适配 Monograph 沉降画布与等宽字体。",
        go_home,
        vec![
            open_specimen(
                "Terminal Surface",
                "VT EMULATOR · MONOGRAPH PALETTE",
                Terminal::new().read_only(true).height(160.0),
            ),
            usage(r#"Terminal::new().scrollback(2000).height(240.0)"#),
        ],
    )
}

pub fn collapsible(go_home: impl Fn() + 'static) -> AnyElement {
    let open = signal(true);

    doc_page(
        "OVERLAYS & LAYOUT",
        "Collapsible",
        "基于 nsh_base::Collapsible 的单项折叠面板，带弹簧展开动画与焦点光环。",
        go_home,
        vec![
            open_specimen(
                "Single Disclosure Section",
                "SPRING REVEAL · KEYBOARD FOCUS",
                Collapsible::new("高级色阶参数", open, || {
                    PropertyList::new()
                        .entry("Color Space", "OKLCH")
                        .entry("WCAG Target", ">= 4.5 : 1 (Rest / Hover / Pressed)")
                })
                .meta("OKLCH"),
            ),
            usage(r#"let open = signal(true);
Collapsible::new("高级参数", open, || text("内容"))"#),
        ],
    )
}

pub fn menu(go_home: impl Fn() + 'static) -> AnyElement {
    let status = signal("点击菜单按钮体验 WAI-ARIA 下拉菜单与子菜单".to_owned());
    let grid_on = signal(true);

    doc_page(
        "OVERLAYS & LAYOUT",
        "Menu, MenuButton & MenuBar",
        "基于 nsh_base::Menu / Submenu / MenuButton / MenuBar 的完整菜单体系。",
        go_home,
        vec![
            specimen(
                "Dropdown Menu (with Submenu & Checkbox) + Native MenuButton",
                "CONCENTRIC 10PX · SUBMENU · NATIVE MENU",
                view()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(12.0))
                            .child(Menu::new(
                                Button::new("打开菜单")
                                    .variant(ButtonVariant::Secondary)
                                    .trailing_icon(Lucide::ChevronDown),
                                vec![
                                    MenuItem::action("导出快照", move || status.set("Menu -> 导出快照".to_owned())).shortcut("⌘E"),
                                    MenuItem::checkbox("显示网格线", grid_on),
                                    MenuItem::submenu(
                                        "切换预设",
                                        vec![
                                            MenuItem::action("Klein Blue", move || {
                                                set_accent_preset(AccentPreset::KleinBlue);
                                                status.set("Submenu -> Klein Blue".to_owned());
                                            }),
                                            MenuItem::action("Vermilion", move || {
                                                set_accent_preset(AccentPreset::Vermilion);
                                                status.set("Submenu -> Vermilion".to_owned());
                                            }),
                                        ],
                                    ),
                                    MenuItem::separator(),
                                    MenuItem::action("删除项目", move || status.set("Menu -> 删除项目".to_owned())).destructive(),
                                ],
                            ))
                            .child(
                                MenuButton::new(
                                    "系统菜单按钮",
                                    vec![
                                        nsh_base::MenuButtonItem::new("copy", "复制令牌"),
                                        nsh_base::MenuButtonItem::new("export", "导出 JSON"),
                                    ],
                                )
                                .on_select(move |id| status.set(format!("MenuButton -> {id}"))),
                            ),
                    )
                    .child(
                        text(move || SharedString::from(status.get()))
                            .text_size(px(12.0))
                            .font_family(move || theme().typography.font_mono)
                            .text_color(move || theme().colors.on_surface_muted),
                    ),
            ),
            usage(r#"Menu::new(Button::new("操作"), vec![
    MenuItem::action("导出", || {}).shortcut("⌘E"),
    MenuItem::submenu("更多", vec![MenuItem::action("复制", || {})]),
])"#),
        ],
    )
}

pub fn popover(go_home: impl Fn() + 'static) -> AnyElement {
    let name = signal("Monograph".to_owned());

    doc_page(
        "OVERLAYS & LAYOUT",
        "Popover",
        "基于 nsh_base::Popover 的通用锚定浮层，用于承接任意表单、色板或参数微调。",
        go_home,
        vec![
            specimen(
                "Anchored Popover",
                "10PX SURFACE · 150MS ENTRANCE",
                Popover::new(
                    Button::new("打开参数浮层").variant(ButtonVariant::Secondary),
                    move || {
                        view()
                            .flex_col()
                            .gap(px(10.0))
                            .child(TextInput::new(name).label("名称"))
                            .child(
                                text("点击外部或按 Escape 自动收起")
                                    .text_size(px(11.5))
                                    .text_color(move || theme().colors.on_surface_muted),
                            )
                    },
                )
                .width(260.0),
            ),
            usage(r#"Popover::new(Button::new("设置"), || {
    TextInput::new(name).label("名称")
}).width(260.0)"#),
        ],
    )
}

pub fn alert_dialog(go_home: impl Fn() + 'static) -> AnyElement {
    let status = signal("点击触发原生系统 AlertDialog".to_owned());

    doc_page(
        "OVERLAYS & LAYOUT",
        "AlertDialog",
        "基于 nsh_base::AlertDialog 的原生系统警告框 / 操作表（NSAlert / UIAlertController）。",
        go_home,
        vec![
            specimen(
                "Native System Alert",
                "ASYNC RESULT · CANCEL & DESTRUCTIVE ROLES",
                view()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        Button::new("调用系统 AlertDialog")
                            .variant(ButtonVariant::Destructive)
                            .on_press(move || {
                                spawn(async move {
                                    if let Ok(res) = AlertDialog::new("确认移除工作区？")
                                        .description("该操作调用原生系统弹窗，不会影响应用内聚焦栈。")
                                        .cancel("cancel", "取消")
                                        .destructive("delete", "确认移除")
                                        .show()
                                        .await
                                    {
                                        status.set(format!("AlertDialog 结果 -> {:?}", res.action));
                                    }
                                });
                            }),
                    )
                    .child(
                        text(move || SharedString::from(status.get()))
                            .text_size(px(12.0))
                            .font_family(move || theme().typography.font_mono)
                            .text_color(move || theme().colors.on_surface_muted),
                    ),
            ),
            usage(r#"let res = AlertDialog::new("确认删除？")
    .cancel("cancel", "取消")
    .destructive("delete", "删除")
    .show()
    .await;"#),
        ],
    )
}

pub fn split_view(go_home: impl Fn() + 'static) -> AnyElement {
    doc_page(
        "OVERLAYS & LAYOUT",
        "SplitView",
        "基于 nsh_base::SplitView 的响应式多栏主从布局。",
        go_home,
        vec![
            open_specimen(
                "Two-Column SplitView",
                "SIDEBAR · DETAIL",
                SplitView::new()
                    .height(190.0)
                    .sidebar(
                        view().p(px(14.0)).child(
                            text("SIDEBAR COLUMN")
                                .text_size(px(11.0))
                                .font_family(move || theme().typography.font_mono)
                                .text_color(move || theme().colors.on_surface_muted),
                        ),
                    )
                    .detail(
                        view().p(px(18.0)).child(
                            text("Detail workspace surface")
                                .text_size(px(13.0))
                                .text_color(move || theme().colors.on_surface),
                        ),
                    ),
            ),
            usage(r#"SplitView::new()
    .sidebar(sidebar_view)
    .detail(detail_view)"#),
        ],
    )
}

pub fn dock_area(go_home: impl Fn() + 'static) -> AnyElement {
    let layout = signal(DockAreaLayout::new(
        DockLayout::h_split()
            .child(DockLayout::tabs().panel("outline"), Some(px(190.0)))
            .child(DockLayout::tabs().panel("canvas").panel("tokens"), None),
    ));

    doc_page(
        "OVERLAYS & LAYOUT",
        "DockArea",
        "基于 nsh_base::DockArea 的可拖拽停靠工作台布局。",
        go_home,
        vec![
            open_specimen(
                "Draggable Dock Workspace",
                "TAB GROUPS · DRAG TO SPLIT",
                DockArea::new(layout, |panel| {
                    view().p(px(16.0)).child(
                        text(SharedString::from(format!("Panel · {}", panel.id.as_str())))
                            .text_size(px(13.0))
                            .font_family(move || theme().typography.font_mono)
                            .text_color(move || theme().colors.on_surface_secondary),
                    )
                })
                .height(210.0),
            ),
            usage(r#"DockArea::new(layout, |panel| render_panel(panel)).height(320.0)"#),
        ],
    )
}

pub fn chrome(go_home: impl Fn() + 'static) -> AnyElement {
    let scroller = element_ref();

    doc_page(
        "OVERLAYS & LAYOUT",
        "TitleBar, Scrollbar & NavStack",
        "基于 nsh_base::TitleBar / Scrollbar / NavStack / NavPage 的窗口骨架原语。",
        go_home,
        vec![
            open_specimen(
                "TitleBar Preview",
                "44PX · SAFE TRAFFIC-LIGHT INSETS",
                view()
                    .w_full()
                    .overflow_hidden()
                    .rounded(move || theme().radii.lg)
                    .border_1()
                    .border_color(move || theme().colors.border)
                    .child(
                        TitleBar::new()
                            .title("MONOGRAPH WORKSPACE")
                            .trailing(Badge::new("SYNCED").variant(BadgeVariant::Success)),
                    ),
            ),
            open_specimen(
                "Custom Scrollbar Overlay",
                "HOVER REVEAL · PILL THUMB",
                view()
                    .relative()
                    .w_full()
                    .h(px(110.0))
                    .rounded(move || theme().radii.lg)
                    .border_1()
                    .border_color(move || theme().colors.border)
                    .bg(move || theme().colors.surface_raised)
                    .child(
                        scroll().element_ref(&scroller).h_full().p(px(14.0)).child(
                            view().flex_col().gap(px(8.0)).children((1..=8).map(|i| {
                                text(SharedString::from(format!("Row {i:02} · Scroll to reveal Monograph Scrollbar")))
                                    .text_size(px(12.5))
                                    .font_family(move || theme().typography.font_mono)
                                    .text_color(move || theme().colors.on_surface_secondary)
                            })),
                        ),
                    )
                    .child(Scrollbar::vertical(scroller)),
            ),
            usage(r#"TitleBar::new().title("WORKSPACE")
Scrollbar::vertical(scroll_ref)"#),
        ],
    )
}