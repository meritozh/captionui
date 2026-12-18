//! Headless NSH integration tests for `nsh-components` Phase 1, 2 & 3.

use nsh_components::prelude::*;
use nsh_core::{element::Root, prelude::*};

#[component]
fn TestHost() -> impl IntoElement {
    let nav = signal(0usize);
    let count = signal(0u32);
    let checked = signal(false);
    let toggled = signal(true);
    let tab = signal(0usize);
    let text_val = signal("initial".to_owned());
    let notes = signal("multiline".to_owned());
    let slider_val = signal(50.0f64);
    let row_sel = signal(0usize);
    let dialog_open = signal(false);
    let select_idx = signal(0usize);
    let radio_idx = signal(0usize);
    let acc_open = signal(Some(0usize));
    let progress = signal(0.65f32);
    let drawer_open = signal(false);
    let palette_open = signal(false);
    let page_num = signal(1usize);
    let num_val = signal(16.0f64);
    let chip_sel = signal(true);
    let search_q = signal(String::new());
    let step_idx = signal(1usize);
    let split_r = signal(0.5f32);
    let date = signal(CalendarDate::new(2026, 12, 16));
    let tree_sel = signal(SharedString::new_static("node1"));
    let files = signal(Vec::<String>::new());
    let otp = signal("1234".to_owned());
    let gauge = signal(0.8f32);
    let rating = signal(4u8);

    let body = view()
        .flex_col()
        .p(px(24.0))
        .gap(px(12.0))
        .child(
            Button::new("Increment")
                .variant(ButtonVariant::Accent)
                .size(ButtonSize::Lg)
                .tooltip("Increment counter")
                .on_press(move || count.set(count.get_untracked() + 1)),
        )
        .child(Button::new("Compact").size(ButtonSize::Sm))
        .child(Checkbox::new(checked).label("Hairline"))
        .child(Switch::new(toggled).label("Sync"))
        .child(Tabs::new(
            vec![TabItem::new("a", "Overview"), TabItem::new("b", "Tokens")],
            tab,
        ))
        .child(TextInput::new(text_val).label("Name"))
        .child(TextArea::new(notes).label("Notes"))
        .child(Select::new(vec![SelectOption::new("k", "KleinOption")], select_idx).label("Theme"))
        .child(RadioGroup::new(vec![RadioOption::new("RadioChoice")], radio_idx))
        .child(Slider::new(slider_val).label("Damping"))
        .child(Progress::new(progress).label("BuildProgress"))
        .child(Skeleton::line(12.0))
        .child(Avatar::new("YK").status(DotTone::Accent))
        .child(Kbd::new("⌘K"))
        .child(Accordion::new(
            vec![AccordionItem::new("FaqHeader", || text("FaqBody"))],
            acc_open,
        ))
        .child(EmptyState::new("EmptyTitle"))
        .child(
            Table::new(vec![TableColumn::left("Name"), TableColumn::right("Time")])
                .selected(row_sel)
                .row(vec![Table::text_cell("RowOne", true), Table::numeric_cell("0.18 ms")]),
        )
        .child(Toast::new("Synced").subtitle("All tokens verified"))
        .child(Badge::new("READY").variant(BadgeVariant::Success))
        .child(Card::new().child(text("Card Body")).child(Divider::horizontal()))
        .child(PigmentPlate::new().headline("Monograph"))
        .child(Breadcrumb::new(vec![BreadcrumbItem::current("CrumbCurrent")]))
        .child(Pagination::new(page_num, 5))
        .child(NumberInput::new(num_val).label("StepValue").unit(" px"))
        .child(Callout::new("CalloutTitle").tone(CalloutTone::Accent))
        .child(StatStrip::new(vec![StatItem::new("METRIC", "42 ms")]))
        .child(ModalDialog::new(dialog_open, "Modal Title"))
        .child(Drawer::new(drawer_open, "Drawer Title"))
        .child(Chip::new("FilterChip").selected(chip_sel))
        .child(SearchInput::new(search_q).shortcut("⌘F"))
        .child(CodeBlock::new("let x = 1;").title("SNIPPET"))
        .child(InlineCode::new("inline_fn"))
        .child(ListView::new().row(ListRow::new("ListEntry")))
        .child(PropertyList::new().entry("KeyProp", "ValProp"))
        .child(Stepper::new(vec![StepItem::new("StepAlpha")], step_idx))
        .child(SplitPane::new(split_r, text("LeftPane"), text("RightPane")).height(120.0))
        .child(Calendar::new(date))
        .child(DatePicker::new(date).label("PickDate"))
        .child(TreeView::new(vec![TreeNode::leaf("node1", "TreeLeaf")], tree_sel))
        .child(ContextMenu::new(text("CtxTarget"), vec![]))
        .child(HoverCard::new(text("HoverTrigger"), || text("HoverBody")))
        .child(FileDropZone::new(files))
        .child(OtpInput::new(otp, 4).label("OtpField"))
        .child(Toolbar::new().child(IconButton::new(Lucide::Plus, "Add")).separator().child(ButtonGroup::new().item("GrpBtn", || {})))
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
fn headless_all_components_mount_cleanly() {
    let root = Root::of::<TestHost>().app_id("io.augite.nsh-components.test");
    let config = nsh_engine::EngineConfig::new(root);
    let mut app = nsh_testing::Headless::start(config).expect("headless NSH engine should start");

    app.wait_for("Increment").expect("Button Lg should mount");
    app.wait_for("Damping").expect("Slider should mount");
    app.wait_for("RowOne").expect("Table row should mount");
    app.wait_for("KleinOption").expect("Select should mount");
    app.wait_for("RadioChoice").expect("RadioGroup should mount");
    app.wait_for("BuildProgress").expect("Progress should mount");
    app.wait_for("FaqHeader").expect("Accordion should mount");
    app.wait_for("FaqBody").expect("Accordion open body should mount");
    app.wait_for("EmptyTitle").expect("EmptyState should mount");
    app.wait_for("YK").expect("Avatar should mount");
    app.wait_for("CrumbCurrent").expect("Breadcrumb should mount");
    app.wait_for("StepValue").expect("NumberInput should mount");
    app.wait_for("CalloutTitle").expect("Callout should mount");
    app.wait_for("42 ms").expect("StatStrip should mount");
    app.wait_for("FilterChip").expect("Chip should mount");
    app.wait_for("SNIPPET").expect("CodeBlock should mount");
    app.wait_for("ListEntry").expect("List should mount");
    app.wait_for("ValProp").expect("PropertyList should mount");
    app.wait_for("StepAlpha").expect("Stepper should mount");
    app.wait_for("LeftPane").expect("SplitPane should mount");
    app.wait_for("PickDate").expect("DatePicker should mount");
    app.wait_for("TreeLeaf").expect("TreeView should mount");
    app.wait_for("CtxTarget").expect("ContextMenu target should mount");
    app.wait_for("HoverTrigger").expect("HoverCard trigger should mount");
    app.wait_for("OtpField").expect("OtpInput should mount");
    app.wait_for("GrpBtn").expect("ButtonGroup should mount");
    app.wait_for("GAUGE").expect("RadialGauge should mount");
}