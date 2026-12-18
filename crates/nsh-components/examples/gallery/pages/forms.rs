use nsh_components::prelude::*;
use nsh_core::prelude::*;

use crate::doc::{doc_page, labeled, specimen, usage};

pub fn text_input(go_home: impl Fn() + 'static) -> AnyElement {
    let basic = signal("nsh-components".to_owned());
    let empty = signal(String::new());
    let err = signal("#002FA".to_owned());
    let locked = signal("只读令牌（已锁定）".to_owned());

    doc_page(
        "FORMS",
        "TextInput",
        "36px 高度、6px 圆角单行输入框，聚焦呈现 1px 边界 + 3px 柔和扩散光环。",
        go_home,
        vec![
            specimen(
                "Variants & States",
                "DEFAULT · PLACEHOLDER · ERROR · DISABLED",
                view()
                    .flex_col()
                    .gap(px(16.0))
                    .child(
                        TextInput::new(basic)
                            .label("默认与尾标提示")
                            .trailing_hint("⌘K"),
                    )
                    .child(
                        TextInput::new(empty)
                            .label("带占位符")
                            .placeholder("输入工作区名称..."),
                    )
                    .child(
                        TextInput::new(err)
                            .label("校验错误态")
                            .error("色值须为 6 位十六进制（例如 #002FA7）。"),
                    )
                    .child(
                        TextInput::new(locked)
                            .label("禁用态")
                            .disabled(true),
                    ),
            ),
            usage(r#"let name = signal(String::new());
TextInput::new(name)
    .label("项目名称")
    .placeholder("输入名称...")
    .trailing_hint("⌘K")"#),
        ],
    )
}

pub fn text_area(go_home: impl Fn() + 'static) -> AnyElement {
    let notes = signal("克制但精致的高级感，不靠大面积繁复装饰。".to_owned());
    let err = signal("内容过短".to_owned());
    let locked = signal("归档说明已只读锁定。".to_owned());

    doc_page(
        "FORMS",
        "TextArea",
        "与 TextInput 视觉完全一致的多行输入区域，支持自定义最小高度与校验状态。",
        go_home,
        vec![
            specimen(
                "Variants",
                "DEFAULT · COMPACT · ERROR · DISABLED",
                view()
                    .flex_col()
                    .gap(px(16.0))
                    .child(TextArea::new(notes).label("默认多行输入").min_height(96.0))
                    .child(TextArea::new(err).label("错误态").min_height(72.0).error("请至少填写 12 个字符的变更说明。"))
                    .child(TextArea::new(locked).label("禁用态").min_height(68.0).disabled(true)),
            ),
            usage(r#"let notes = signal(String::new());
TextArea::new(notes)
    .label("备注")
    .min_height(96.0)"#),
        ],
    )
}

pub fn search_input(go_home: impl Fn() + 'static) -> AnyElement {
    let q1 = signal(String::new());
    let q2 = signal("Klein Blue".to_owned());
    let q3 = signal(String::new());

    doc_page(
        "FORMS",
        "SearchInput",
        "带搜索图标的 36px 搜索框：空态展示快捷键键帽，输入后自动切换为一键清空按钮。",
        go_home,
        vec![
            specimen(
                "States",
                "EMPTY + KBD · FILLED + CLEAR · DISABLED",
                view()
                    .flex_col()
                    .gap(px(14.0))
                    .child(SearchInput::new(q1).placeholder("输入任意字符观察清空按钮...").shortcut("⌘F"))
                    .child(SearchInput::new(q2).placeholder("已预填内容..."))
                    .child(SearchInput::new(q3).placeholder("禁用搜索框").disabled(true)),
            ),
            usage(r#"let query = signal(String::new());
SearchInput::new(query)
    .placeholder("搜索组件...")
    .shortcut("⌘F")"#),
        ],
    )
}

pub fn number_input(go_home: impl Fn() + 'static) -> AnyElement {
    let pad = signal(16.0f64);
    let ms = signal(110.0f64);
    let opacity = signal(0.8f64);
    let locked = signal(24.0f64);

    doc_page(
        "FORMS",
        "NumberInput",
        "等宽数字步进输入框，自动约束上下界并在极值处弱化步进按钮。",
        go_home,
        vec![
            specimen(
                "Variants",
                "INTEGER · DECIMAL · BOUNDED · DISABLED",
                view()
                    .flex_col()
                    .gap(px(16.0))
                    .child(
                        view()
                            .flex_row()
                            .gap(px(20.0))
                            .child(view().flex_1().child(NumberInput::new(pad).label("内边距 (4px 步进)").range(0.0, 64.0).step(4.0).unit(" px")))
                            .child(view().flex_1().child(NumberInput::new(ms).label("动效时长 (10ms 步进)").range(0.0, 300.0).step(10.0).unit(" ms"))),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap(px(20.0))
                            .child(view().flex_1().child(NumberInput::new(opacity).label("小数步进 (0.1)").range(0.0, 1.0).step(0.1)))
                            .child(view().flex_1().child(NumberInput::new(locked).label("禁用态").unit(" px").disabled(true))),
                    ),
            ),
            usage(r#"let spacing = signal(16.0);
NumberInput::new(spacing)
    .label("内边距")
    .range(4.0, 48.0)
    .step(4.0)
    .unit(" px")"#),
        ],
    )
}

pub fn otp_input(go_home: impl Fn() + 'static) -> AnyElement {
    let code4 = signal("04".to_owned());
    let code6 = signal("202612".to_owned());

    doc_page(
        "FORMS",
        "OtpInput",
        "离散等宽格验证码输入，支持 4 至 8 位数字/字母连续键入与粘贴。",
        go_home,
        vec![
            specimen(
                "Lengths",
                "4-DIGIT · 6-DIGIT",
                view()
                    .flex_col()
                    .gap(px(20.0))
                    .child(OtpInput::new(code4, 4).label("4 位 PIN 码"))
                    .child(OtpInput::new(code6, 6).label("6 位安全验证码")),
            ),
            usage(r#"let code = signal(String::new());
OtpInput::new(code, 6).label("验证码")"#),
        ],
    )
}

pub fn select(go_home: impl Fn() + 'static) -> AnyElement {
    let theme_idx = signal(0usize);
    let accent_idx = signal(0usize);
    let disabled_idx = signal(1usize);

    let theme_opts = vec![
        SelectOption::new("porcelain", "Porcelain Ivory · 象牙瓷白").hint("LIGHT"),
        SelectOption::new("velvet", "Velvet Ink · 丝绒靛墨").hint("DARK"),
        SelectOption::new("auto", "Adaptive · 跟随系统").hint("AUTO"),
    ];
    let accent_opts = vec![
        SelectOption::new("ikb", "International Klein Blue").hint("#002FA7"),
        SelectOption::new("vermilion", "Editorial Vermilion").hint("#B93224"),
        SelectOption::new("forest", "Malachite Forest").hint("#1B5E43"),
        SelectOption::new("obsidian", "Obsidian Ink").hint("#141518"),
    ];

    doc_page(
        "FORMS",
        "Select",
        "36px 触发器与同心 10px 悬浮下拉菜单（150ms 淡入落位），选中项配单枚 5px 主色微点。",
        go_home,
        vec![
            specimen(
                "Variants",
                "WITH HINTS · FIXED WIDTH · DISABLED",
                view()
                    .flex_col()
                    .gap(px(16.0))
                    .child(Select::new(theme_opts.clone(), theme_idx).label("外观模式（通栏）"))
                    .child(Select::new(accent_opts, accent_idx).label("固定宽度 280px").width(280.0))
                    .child(Select::new(theme_opts, disabled_idx).label("禁用态").disabled(true)),
            ),
            usage(r#"let idx = signal(0usize);
Select::new(vec![
    SelectOption::new("light", "象牙瓷白").hint("LIGHT"),
    SelectOption::new("dark", "丝绒靛墨").hint("DARK"),
], idx).label("外观")"#),
        ],
    )
}

pub fn checkbox(go_home: impl Fn() + 'static) -> AnyElement {
    let a = signal(true);
    let b = signal(false);
    let c = signal(true);
    let d = signal(false);

    doc_page(
        "FORMS",
        "Checkbox",
        "16px / 4px 圆角纯墨色复选框，保持高频表单的视觉安静。",
        go_home,
        vec![
            specimen(
                "States",
                "CHECKED · UNCHECKED · DISABLED",
                view()
                    .flex_col()
                    .gap(px(12.0))
                    .child(Checkbox::new(a).label("已勾选（点击切换）"))
                    .child(Checkbox::new(b).label("未勾选（点击切换）"))
                    .child(Checkbox::new(c).label("禁用且已勾选").disabled(true))
                    .child(Checkbox::new(d).label("禁用且未勾选").disabled(true)),
            ),
            usage(r#"let checked = signal(true);
Checkbox::new(checked).label("启用 1px 物理微边")"#),
        ],
    )
}

pub fn switch(go_home: impl Fn() + 'static) -> AnyElement {
    let a = signal(true);
    let b = signal(false);
    let c = signal(true);
    let d = signal(false);

    doc_page(
        "FORMS",
        "Switch",
        "32x18px 胶囊形纯墨色切换开关，110ms 利落反馈。",
        go_home,
        vec![
            specimen(
                "States",
                "ON · OFF · DISABLED",
                view()
                    .flex_col()
                    .gap(px(12.0))
                    .child(Switch::new(a).label("开启态（点击切换）"))
                    .child(Switch::new(b).label("关闭态（点击切换）"))
                    .child(Switch::new(c).label("禁用开启").disabled(true))
                    .child(Switch::new(d).label("禁用关闭").disabled(true)),
            ),
            usage(r#"let sync = signal(true);
Switch::new(sync).label("同步系统暗色")"#),
        ],
    )
}

pub fn radio_group(go_home: impl Fn() + 'static) -> AnyElement {
    let v_sel = signal(0usize);
    let h_sel = signal(1usize);
    let d_sel = signal(0usize);

    doc_page(
        "FORMS",
        "RadioGroup",
        "16px 纯墨色圆形单选组，支持纵向带说明文案、横向紧凑排列与禁用态。",
        go_home,
        vec![
            specimen(
                "Vertical (With Descriptions)",
                "RADIOAXIS::VERTICAL",
                RadioGroup::new(
                    vec![
                        RadioOption::new("92-6-2 静默无彩").description("日常骨架纯墨黑与瓷白，主色只落关键点位。"),
                        RadioOption::new("高密度表格工作台").description("收紧行高与列间距，突出等宽数字与发丝线。"),
                        RadioOption::new("阅读与展示画册").description("放大留白比例与段落行距。"),
                    ],
                    v_sel,
                ),
            ),
            specimen(
                "Horizontal & Disabled",
                "RADIOAXIS::HORIZONTAL · DISABLED",
                view()
                    .flex_col()
                    .gap(px(18.0))
                    .child(
                        RadioGroup::new(
                            vec![
                                RadioOption::new("浅色"),
                                RadioOption::new("深色"),
                                RadioOption::new("跟随系统"),
                            ],
                            h_sel,
                        )
                        .axis(RadioAxis::Horizontal),
                    )
                    .child(
                        RadioGroup::new(
                            vec![RadioOption::new("已锁定选项 A"), RadioOption::new("已锁定选项 B")],
                            d_sel,
                        )
                        .axis(RadioAxis::Horizontal)
                        .disabled(true),
                    ),
            ),
            usage(r#"let picked = signal(0usize);
RadioGroup::new(vec![
    RadioOption::new("选项一").description("辅助说明"),
    RadioOption::new("选项二"),
], picked)"#),
        ],
    )
}

pub fn slider(go_home: impl Fn() + 'static) -> AnyElement {
    let pct = signal(62.0f64);
    let ms = signal(8.0f64);
    let locked = signal(35.0f64);

    doc_page(
        "FORMS",
        "Slider",
        "标尺刻度发丝轨道与纯洁瓷白圆钮，支持点击与原生平滑拖拽。",
        go_home,
        vec![
            specimen(
                "Variants",
                "PERCENTAGE · FRACTIONAL RANGE · DISABLED",
                view()
                    .flex_col()
                    .gap(px(22.0))
                    .child(Slider::new(pct).label("阻尼系数 (0–100%, 16 刻度)").range(0.0, 100.0).step(Some(1.0)).ticks(16).unit("%"))
                    .child(Slider::new(ms).label("帧预算 (2–16ms, 0.5 步进)").range(2.0, 16.0).step(Some(0.5)).ticks(14).unit(" ms"))
                    .child(Slider::new(locked).label("禁用态").disabled(true).unit("%")),
            ),
            usage(r#"let value = signal(62.0);
Slider::new(value)
    .label("阻尼系数")
    .range(0.0, 100.0)
    .ticks(16)
    .unit("%")"#),
        ],
    )
}

pub fn calendar(go_home: impl Fn() + 'static) -> AnyElement {
    let date = signal(CalendarDate::new(2026, 12, 16));
    let today = CalendarDate::new(2026, 12, 16);

    doc_page(
        "FORMS",
        "Calendar & DatePicker",
        "纯 Rust 公历月历与锚定日期选择器，遵循 YYYY-MM-DD 等宽排版与 4px 今日微点。",
        go_home,
        vec![
            specimen(
                "Inline Calendar & Popover DatePicker",
                "YYYY-MM-DD TABULAR",
                view()
                    .flex_row()
                    .items_start()
                    .gap(px(32.0))
                    .child(labeled("Inline Calendar", Calendar::new(date).today(today)))
                    .child(
                        view()
                            .flex_col()
                            .flex_1()
                            .gap(px(16.0))
                            .child(DatePicker::new(date).today(today).label("Popover DatePicker"))
                            .child(
                                text(move || SharedString::from(format!("当前选中日期: {}", date.get())))
                                    .text_size(px(12.0))
                                    .font_family(move || theme().typography.font_mono)
                                    .tabular_nums()
                                    .text_color(move || theme().colors.on_surface_muted),
                            ),
                    ),
            ),
            usage(r#"let date = signal(CalendarDate::new(2026, 12, 16));
DatePicker::new(date)
    .today(CalendarDate::new(2026, 12, 16))
    .label("发布日期")"#),
        ],
    )
}

pub fn dropzone(go_home: impl Fn() + 'static) -> AnyElement {
    let files1 = signal(Vec::<String>::new());
    let files2 = signal(vec![
        "file:///design/tokens.json".to_owned(),
        "file:///design/palette.svg".to_owned(),
        "file:///design/typography.css".to_owned(),
        "file:///design/overview.html".to_owned(),
        "file:///design/app-shell.html".to_owned(),
        "file:///design/overlays.html".to_owned(),
        "file:///design/DESIGN.md".to_owned(),
    ]);

    doc_page(
        "FORMS",
        "FileDropZone",
        "1px 虚线发丝文件拖放区，响应原生系统拖拽高亮并展示接收计数。",
        go_home,
        vec![
            specimen(
                "Empty & Populated States",
                "DASHED HAIRLINE · NATIVE FILE DROP",
                view()
                    .flex_col()
                    .gap(px(16.0))
                    .child(FileDropZone::new(files1))
                    .child(
                        FileDropZone::new(files2)
                            .title("已导入示例文件")
                            .subtitle("可继续拖入新文件覆盖"),
                    ),
            ),
            usage(r#"let files = signal(Vec::new());
FileDropZone::new(files)
    .title("拖放设计令牌到此处")"#),
        ],
    )
}