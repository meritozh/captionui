//! Headless NSH integration tests covering every `nsh-components` wrapper and
//! all `nsh-base` primitives.

use nsh_components::prelude::*;
use nsh_core::{element::Root, prelude::*};

#[component]
fn TestHost() -> impl IntoElement {
    theme().apply_runtime();

    let nav = signal(0usize);
    let count = signal(0u32);
    let checked = signal(false);
    let toggled = signal(true);
    let toggle_a = signal(true);
    let toggle_b = signal(false);
    let tab = signal(0usize);
    let text_val = signal("initial".to_owned());
    let notes = signal("multiline".to_owned());
    let slider_val = signal(50.0f64);
    let row_sel = signal(0usize);
    let dialog_open = signal(false);
    let sheet_open = signal(false);
    let popover_open = signal(false);
    let select_idx = signal(0usize);
    let combo_vals = signal(vec![SharedString::new_static("ikb")]);
    let radio_idx = signal(0usize);
    let acc_open = signal(Some(0usize));
    let coll_open = signal(true);
    let progress = signal(0.65f32);
    let palette_open = signal(false);
    let page_num = signal(1usize);
    let num_val = signal(16.0f64);
    let search_q = signal(String::new());
    let step_idx = signal(1usize);
    let date = signal(CalendarDate::new(2026, 12, 16));
    let time_val = signal(TimeOfDay::default());
    let color_val = signal(Hsla::from(rgb(0x002FA7)));
    let carousel_idx = signal(0u32);
    let tree_sel = signal(SharedString::new_static("node1"));
    let files = signal(Vec::<String>::new());
    let otp = signal("1234".to_owned());
    let gauge = signal(0.8f32);
    let rating = signal(4u8);
    let scroll_ref = element_ref();
    let dock_layout = signal(DockAreaLayout::new(
        DockLayout::h_split()
            .child(DockLayout::tabs().panel("dock_left"), Some(px(180.0)))
            .child(DockLayout::tabs().panel("dock_main"), None),
    ));
    let code_src = signal("fn main() {}\n".to_owned());

    let dt_cols = vec![
        DataTable::column("name", "Name"),
        DataTable::numeric_column("ms", "Latency"),
    ];
    let dt_rows = DataTableRows::new(2)
        .texts("name", ["Alpha", "Beta"])
        .numbers("ms", [0.18, 0.42]);

    let body = view()
        .flex_col()
        .p(px(24.0))
        .gap(px(12.0))
        .child(TitleBar::new().title("MONOGRAPH TITLE"))
        .child(
            Button::new("Increment")
                .variant(ButtonVariant::Accent)
                .size(ButtonSize::Lg)
                .tooltip("Increment counter")
                .on_press(move || count.set(count.get_untracked() + 1)),
        )
        .child(Button::new("Compact").size(ButtonSize::Sm))
        .child(Link::new("DocsLink").href("https://nsh.dev"))
        .child(
            ToggleGroup::new()
                .child(Toggle::new("ToggleBold", toggle_a))
                .child(Toggle::new("ToggleItalic", toggle_b)),
        )
        .child(Checkbox::new(checked).label("Hairline"))
        .child(Switch::new(toggled).label("Sync"))
        .child(Tabs::new(
            vec![TabItem::new("a", "Overview"), TabItem::new("b", "Tokens")],
            tab,
        ))
        .child(TextInput::new(text_val).label("Name"))
        .child(TextArea::new(notes).label("Notes"))
        .child(Select::new(vec![SelectOption::new("k", "KleinOption")], select_idx).label("Theme"))
        .child(
            Combobox::new(
                vec![
                    SelectOption::new("ikb", "Klein Blue"),
                    SelectOption::new("ver", "Vermilion"),
                ],
                combo_vals,
            )
            .label("ComboField"),
        )
        .child(TimeField::new(time_val).label("TimeFieldLbl"))
        .child(ColorPicker::new(color_val))
        .child(RadioGroup::new(vec![RadioOption::new("RadioChoice")], radio_idx))
        .child(Slider::new(slider_val).label("Damping"))
        .child(Progress::new(progress).label("BuildProgress"))
        .child(Skeleton::line(12.0))
        .child(Avatar::new("YK").status(DotTone::Accent))
        .child(AvatarGroup::new(vec![
            Avatar::new("AA"),
            Avatar::new("BB"),
            Avatar::new("CC"),
            Avatar::new("DD"),
        ]))
        .child(Kbd::new("⌘K"))
        .child(Accordion::new(
            vec![AccordionItem::new("FaqHeader", || text("FaqBody"))],
            acc_open,
        ))
        .child(Collapsible::new("CollTitle", coll_open, || text("CollBody")))
        .child(EmptyState::new("EmptyTitle"))
        .child(
            Table::new(vec![TableColumn::left("Name"), TableColumn::right("Time")])
                .selected(row_sel)
                .caption("TableCaption")
                .row(vec![Table::text_cell("RowOne", true), Table::numeric_cell("0.18 ms")])
                .footer_row(vec![Table::text_cell("Total", true), Table::numeric_cell("0.18 ms")]),
        )
        .child(DataTable::new(dt_cols, dt_rows).height(140.0))
        .child(Toast::new("Synced").subtitle("All tokens verified"))
        .child(ToastStack::new().toast(Toast::new("StackedToast")))
        .child(Badge::new("READY").variant(BadgeVariant::Success))
        .child(Card::new().child(text("Card Body")).child(Divider::horizontal()))
        .child(PigmentPlate::new().headline("Monograph"))
        .child(Breadcrumb::new(vec![BreadcrumbItem::current("CrumbCurrent")]))
        .child(Pagination::new(page_num, 5))
        .child(NavigationStack::new().page(NavigationPage::new(text("NavPageBody")).title("NavTitle")))
        .child(NumberInput::new(num_val).label("StepValue").unit(" px"))
        .child(Callout::new("CalloutTitle").tone(CalloutTone::Accent))
        .child(StatStrip::new(vec![StatItem::new("METRIC", "42 ms")]))
        .child(ModalDialog::new(dialog_open, "Modal Title"))
        .child(Sheet::new(sheet_open, "Sheet Title"))
        .child(
            Popover::new(Button::new("PopTrigger"), || text("PopBody"))
                .open(popover_open),
        )
        .child(Menu::new(
            Button::new("MenuTrigger"),
            vec![
                MenuItem::action("MenuAct", || {}),
                MenuItem::submenu("SubMenu", vec![MenuItem::action("SubAct", || {})]),
            ],
        ))
        .child(MenuButton::new(
            "NativeMenuBtn",
            vec![nsh_base::MenuButtonItem::new("export", "Export")],
        ))
        .child(MenuBar::new())
        .child(SearchInput::new(search_q).shortcut("⌘F"))
        .child(CodeBlock::new("let x = 1;").title("SNIPPET"))
        .child(InlineCode::new("inline_fn"))
        .child(ListView::new().row(ListRow::new("ListEntry")))
        .child(PropertyList::new().entry("KeyProp", "ValProp"))
        .child(Stepper::new(vec![StepItem::new("StepAlpha")], step_idx))
        .child(
            ResizablePanelGroup::horizontal()
                .height(120.0)
                .panel(ResizablePanel::new(text("LeftPane")).size(200.0))
                .panel(ResizablePanel::new(text("RightPane"))),
        )
        .child(
            SplitView::new()
                .height(120.0)
                .sidebar(text("SplitSidebar"))
                .detail(text("SplitDetail")),
        )
        .child(
            DockArea::new(dock_layout, |p| {
                text(SharedString::from(format!("Dock:{}", p.id.as_str())))
            })
            .height(140.0),
        )
        .child(
            Carousel::new(carousel_idx)
                .height(100.0)
                .slide(text("SlideOne"))
                .slide(text("SlideTwo")),
        )
        .child(
            view()
                .relative()
                .h(px(80.0))
                .child(scroll().element_ref(&scroll_ref).h_full().child(text("ScrollContent")))
                .child(Scrollbar::vertical(scroll_ref)),
        )
        .child(TextView::markdown("# HeadingMd\nBody text"))
        .child(Editor::new(code_src).language("rust").height(120.0))
        .child(DiffView::texts("let a = 1;\n", "let a = 2;\n").language("rust").height(120.0))
        .child(RichEditor::new().placeholder("RichPlaceholder").height(120.0))
        .child(Terminal::new().read_only(true).height(120.0))
        .child(EmojiPicker::new().height(200.0))
        .child(Calendar::new(date))
        .child(DatePicker::new(date).label("PickDate"))
        .child(TreeView::new(vec![TreeNode::leaf("node1", "TreeLeaf")], tree_sel))
        .child(ContextMenu::new(text("CtxTarget"), vec![]))
        .child(HoverCard::new(text("HoverTrigger"), || text("HoverBody")))
        .child(FileDropZone::new(files))
        .child(OtpInput::new(otp, 4).label("OtpField"))
        .child(
            Toolbar::new()
                .child(IconButton::new(Lucide::Plus, "Add"))
                .separator()
                .child(ToolbarGroup::new().item("GrpBtn", || {})),
        )
        .child(RadialGauge::new(gauge).label("GAUGE"))
        .child(Rating::new(rating))
        .child(CommandPalette::new(palette_open, vec![]));

    AppShell::new("MONOGRAPH", nav)
        .section(SidebarSection::new(
            "TEST",
            vec![SidebarItem::new(0, "Home").dot(DotTone::Accent)],
        ))
        .content(body)
}

#[test]
fn alert_dialog_builder_sets_options() {
    let dlg = AlertDialog::new("Delete Preset")
        .description("This cannot be undone.")
        .cancel("cancel", "Cancel")
        .destructive("delete", "Delete");
    assert_eq!(dlg.options().title.as_deref(), Some("Delete Preset"));
    assert_eq!(dlg.options().actions.len(), 2);
}

#[test]
fn monograph_theme_projects_to_nsh_base_tokens() {
    let t = Theme::with_accent(AccentPreset::Vermilion);
    let tokens = t.to_core_tokens();
    assert_eq!(tokens.color("primary"), Some(t.colors.accent));
    assert_eq!(tokens.color("primary-foreground"), Some(t.colors.on_accent));
    assert_eq!(tokens.color("background"), Some(t.colors.surface));
    let sb = t.scrollbar_theme();
    assert!(sb.vertical.is_some());
    assert!(sb.horizontal.is_some());
}

#[test]
fn headless_all_components_mount_cleanly() {
    let root = Root::of::<TestHost>().app_id("io.augite.nsh-components.test");
    let config = nsh_engine::EngineConfig::new(root);
    let mut app = nsh_testing::Headless::start(config).expect("headless NSH engine should start");

    app.wait_for("Increment").expect("Button Lg should mount");
    app.wait_for("DocsLink").expect("Link should mount");
    app.wait_for("ToggleBold").expect("ToggleGroup should mount");
    app.wait_for("Damping").expect("Slider should mount");
    app.wait_for("RowOne").expect("Table row should mount");
    app.wait_for("TableCaption").expect("Table caption should mount");
    app.wait_for("KleinOption").expect("Select should mount");
    app.wait_for("ComboField").expect("Combobox should mount");
    app.wait_for("TimeFieldLbl").expect("TimeField should mount");
    app.wait_for("RadioChoice").expect("RadioGroup should mount");
    app.wait_for("BuildProgress").expect("Progress should mount");
    app.wait_for("FaqHeader").expect("Accordion should mount");
    app.wait_for("CollTitle").expect("Collapsible should mount");
    app.wait_for("EmptyTitle").expect("EmptyState should mount");
    app.wait_for("YK").expect("Avatar should mount");
    app.wait_for("+1").expect("AvatarGroup overflow should mount");
    app.wait_for("CrumbCurrent").expect("Breadcrumb should mount");
    app.wait_for("NavPageBody").expect("NavStack/NavPage should mount");
    app.wait_for("StepValue").expect("NumberInput should mount");
    app.wait_for("CalloutTitle").expect("Callout should mount");
    app.wait_for("42 ms").expect("StatStrip should mount");
    app.wait_for("PopTrigger").expect("Popover should mount");
    app.wait_for("MenuTrigger").expect("Menu should mount");
    app.wait_for("NativeMenuBtn").expect("MenuButton should mount");
    app.wait_for("SNIPPET").expect("CodeBlock should mount");
    app.wait_for("ListEntry").expect("List should mount");
    app.wait_for("ValProp").expect("PropertyList should mount");
    app.wait_for("StepAlpha").expect("Stepper should mount");
    app.wait_for("LeftPane").expect("ResizablePanelGroup should mount");
    app.wait_for("SplitSidebar").expect("SplitView should mount");
    app.wait_for("SlideOne").expect("Carousel should mount");
    app.wait_for("ScrollContent").expect("Scrollbar should mount");
    app.wait_for("HeadingMd").expect("TextView should mount");
    app.wait_for("PickDate").expect("DatePicker should mount");
    app.wait_for("TreeLeaf").expect("TreeView should mount");
    app.wait_for("CtxTarget").expect("ContextMenu target should mount");
    app.wait_for("HoverTrigger").expect("HoverCard trigger should mount");
    app.wait_for("OtpField").expect("OtpInput should mount");
    app.wait_for("GrpBtn").expect("ToolbarGroup should mount");
    app.wait_for("GAUGE").expect("RadialGauge should mount");
}