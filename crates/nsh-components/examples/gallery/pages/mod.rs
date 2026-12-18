pub mod data;
pub mod feedback;
pub mod forms;
pub mod foundations;
pub mod navigation;
pub mod overlays;

use nsh_core::prelude::AnyElement;

/// Every individual documentation page in the `nsh-components` catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocId {
    Overview,
    // Actions
    Button,
    IconButton,
    Toolbar,
    // Forms
    TextInput,
    TextArea,
    SearchInput,
    NumberInput,
    OtpInput,
    Select,
    Checkbox,
    Switch,
    RadioGroup,
    Slider,
    Calendar,
    FileDropZone,
    // Navigation
    Tabs,
    Segmented,
    Breadcrumb,
    Pagination,
    Stepper,
    AppShell,
    // Data & Display
    Table,
    Card,
    PigmentPlate,
    Divider,
    ListView,
    TreeView,
    StatStrip,
    Meter,
    CodeBlock,
    // Feedback
    Badge,
    StatusDot,
    Chip,
    Avatar,
    Callout,
    Toast,
    Tooltip,
    Progress,
    Skeleton,
    EmptyState,
    Kbd,
    // Overlays & Layout
    ModalDialog,
    Drawer,
    PopoverMenu,
    ContextMenu,
    CommandPalette,
    HoverCard,
    Accordion,
    SplitPane,
}

#[derive(Debug, Clone, Copy)]
pub struct DocEntry {
    pub id: DocId,
    pub category: &'static str,
    pub name: &'static str,
    pub keywords: &'static str,
}

pub const CATEGORIES: &[&str] = &[
    "OVERVIEW",
    "ACTIONS",
    "FORMS",
    "NAVIGATION",
    "DATA & DISPLAY",
    "FEEDBACK",
    "OVERLAYS & LAYOUT",
];

pub const CATALOG: &[DocEntry] = &[
    DocEntry { id: DocId::Overview, category: "OVERVIEW", name: "Introduction & Theme", keywords: "theme tokens palette accent colors" },
    // Actions
    DocEntry { id: DocId::Button, category: "ACTIONS", name: "Button", keywords: "ink accent secondary ghost destructive" },
    DocEntry { id: DocId::IconButton, category: "ACTIONS", name: "IconButton", keywords: "icon square action" },
    DocEntry { id: DocId::Toolbar, category: "ACTIONS", name: "ButtonGroup & Toolbar", keywords: "group bar actions" },
    // Forms
    DocEntry { id: DocId::TextInput, category: "FORMS", name: "TextInput", keywords: "input text field form error" },
    DocEntry { id: DocId::TextArea, category: "FORMS", name: "TextArea", keywords: "multiline notes input" },
    DocEntry { id: DocId::SearchInput, category: "FORMS", name: "SearchInput", keywords: "search filter clear" },
    DocEntry { id: DocId::NumberInput, category: "FORMS", name: "NumberInput", keywords: "stepper numeric counter" },
    DocEntry { id: DocId::OtpInput, category: "FORMS", name: "OtpInput", keywords: "pin verification code" },
    DocEntry { id: DocId::Select, category: "FORMS", name: "Select", keywords: "dropdown picker options" },
    DocEntry { id: DocId::Checkbox, category: "FORMS", name: "Checkbox", keywords: "check boolean toggle" },
    DocEntry { id: DocId::Switch, category: "FORMS", name: "Switch", keywords: "toggle boolean pill" },
    DocEntry { id: DocId::RadioGroup, category: "FORMS", name: "RadioGroup", keywords: "radio choice single" },
    DocEntry { id: DocId::Slider, category: "FORMS", name: "Slider", keywords: "range ruler ticks drag" },
    DocEntry { id: DocId::Calendar, category: "FORMS", name: "Calendar & DatePicker", keywords: "date month picker" },
    DocEntry { id: DocId::FileDropZone, category: "FORMS", name: "FileDropZone", keywords: "upload drop drag files" },
    // Navigation
    DocEntry { id: DocId::Tabs, category: "NAVIGATION", name: "Tabs", keywords: "tab underline navigation" },
    DocEntry { id: DocId::Segmented, category: "NAVIGATION", name: "Segmented", keywords: "segmented switcher tray" },
    DocEntry { id: DocId::Breadcrumb, category: "NAVIGATION", name: "Breadcrumb", keywords: "path trail hierarchy" },
    DocEntry { id: DocId::Pagination, category: "NAVIGATION", name: "Pagination", keywords: "pages next prev" },
    DocEntry { id: DocId::Stepper, category: "NAVIGATION", name: "Stepper", keywords: "steps progress wizard" },
    DocEntry { id: DocId::AppShell, category: "NAVIGATION", name: "AppShell", keywords: "sidebar workspace chrome" },
    // Data & Display
    DocEntry { id: DocId::Table, category: "DATA & DISPLAY", name: "Table", keywords: "data grid rows tabular" },
    DocEntry { id: DocId::Card, category: "DATA & DISPLAY", name: "Card", keywords: "surface container raised sunken outline" },
    DocEntry { id: DocId::PigmentPlate, category: "DATA & DISPLAY", name: "PigmentPlate", keywords: "plate klein vermilion ink" },
    DocEntry { id: DocId::Divider, category: "DATA & DISPLAY", name: "Divider", keywords: "hairline separator line" },
    DocEntry { id: DocId::ListView, category: "DATA & DISPLAY", name: "ListView & PropertyList", keywords: "list settings key value inspector" },
    DocEntry { id: DocId::TreeView, category: "DATA & DISPLAY", name: "TreeView", keywords: "tree outline hierarchy files" },
    DocEntry { id: DocId::StatStrip, category: "DATA & DISPLAY", name: "StatStrip", keywords: "kpi metrics stats" },
    DocEntry { id: DocId::Meter, category: "DATA & DISPLAY", name: "RadialGauge & Rating", keywords: "gauge canvas ring stars" },
    DocEntry { id: DocId::CodeBlock, category: "DATA & DISPLAY", name: "CodeBlock & InlineCode", keywords: "code copy monospace snippet" },
    // Feedback
    DocEntry { id: DocId::Badge, category: "FEEDBACK", name: "Badge", keywords: "tag label status seal" },
    DocEntry { id: DocId::StatusDot, category: "FEEDBACK", name: "StatusDot", keywords: "dot indicator pigment" },
    DocEntry { id: DocId::Chip, category: "FEEDBACK", name: "Chip", keywords: "filter removable tag" },
    DocEntry { id: DocId::Avatar, category: "FEEDBACK", name: "Avatar", keywords: "monogram initials user" },
    DocEntry { id: DocId::Callout, category: "FEEDBACK", name: "Callout", keywords: "alert banner notice" },
    DocEntry { id: DocId::Toast, category: "FEEDBACK", name: "Toast", keywords: "notification feedback" },
    DocEntry { id: DocId::Tooltip, category: "FEEDBACK", name: "Tooltip", keywords: "hint caption" },
    DocEntry { id: DocId::Progress, category: "FEEDBACK", name: "Progress", keywords: "bar determinate loading" },
    DocEntry { id: DocId::Skeleton, category: "FEEDBACK", name: "Skeleton", keywords: "loading placeholder shimmer" },
    DocEntry { id: DocId::EmptyState, category: "FEEDBACK", name: "EmptyState", keywords: "empty zero blank" },
    DocEntry { id: DocId::Kbd, category: "FEEDBACK", name: "Kbd", keywords: "keyboard shortcut keycap" },
    // Overlays & Layout
    DocEntry { id: DocId::ModalDialog, category: "OVERLAYS & LAYOUT", name: "ModalDialog", keywords: "dialog modal scrim popup" },
    DocEntry { id: DocId::Drawer, category: "OVERLAYS & LAYOUT", name: "Drawer", keywords: "sheet side panel slide" },
    DocEntry { id: DocId::PopoverMenu, category: "OVERLAYS & LAYOUT", name: "PopoverMenu", keywords: "menu dropdown popup" },
    DocEntry { id: DocId::ContextMenu, category: "OVERLAYS & LAYOUT", name: "ContextMenu", keywords: "right click menu" },
    DocEntry { id: DocId::CommandPalette, category: "OVERLAYS & LAYOUT", name: "CommandPalette", keywords: "command spotlight search" },
    DocEntry { id: DocId::HoverCard, category: "OVERLAYS & LAYOUT", name: "HoverCard", keywords: "hover preview card" },
    DocEntry { id: DocId::Accordion, category: "OVERLAYS & LAYOUT", name: "Accordion", keywords: "disclosure collapse expand" },
    DocEntry { id: DocId::SplitPane, category: "OVERLAYS & LAYOUT", name: "SplitPane", keywords: "resizable split divider" },
];

pub fn render(id: DocId, go_home: impl Fn() + Clone + 'static) -> AnyElement {
    match id {
        DocId::Overview => foundations::overview(go_home),
        DocId::Button => foundations::button(go_home),
        DocId::IconButton => foundations::icon_button(go_home),
        DocId::Toolbar => foundations::toolbar(go_home),

        DocId::TextInput => forms::text_input(go_home),
        DocId::TextArea => forms::text_area(go_home),
        DocId::SearchInput => forms::search_input(go_home),
        DocId::NumberInput => forms::number_input(go_home),
        DocId::OtpInput => forms::otp_input(go_home),
        DocId::Select => forms::select(go_home),
        DocId::Checkbox => forms::checkbox(go_home),
        DocId::Switch => forms::switch(go_home),
        DocId::RadioGroup => forms::radio_group(go_home),
        DocId::Slider => forms::slider(go_home),
        DocId::Calendar => forms::calendar(go_home),
        DocId::FileDropZone => forms::dropzone(go_home),

        DocId::Tabs => navigation::tabs(go_home),
        DocId::Segmented => navigation::segmented(go_home),
        DocId::Breadcrumb => navigation::breadcrumb(go_home),
        DocId::Pagination => navigation::pagination(go_home),
        DocId::Stepper => navigation::stepper(go_home),
        DocId::AppShell => navigation::app_shell(go_home),

        DocId::Table => data::table(go_home),
        DocId::Card => data::card(go_home),
        DocId::PigmentPlate => data::pigment_plate(go_home),
        DocId::Divider => data::divider(go_home),
        DocId::ListView => data::list_view(go_home),
        DocId::TreeView => data::tree_view(go_home),
        DocId::StatStrip => data::stat_strip(go_home),
        DocId::Meter => data::meter(go_home),
        DocId::CodeBlock => data::code_block(go_home),

        DocId::Badge => feedback::badge(go_home),
        DocId::StatusDot => feedback::status_dot(go_home),
        DocId::Chip => feedback::chip(go_home),
        DocId::Avatar => feedback::avatar(go_home),
        DocId::Callout => feedback::callout(go_home),
        DocId::Toast => feedback::toast(go_home),
        DocId::Tooltip => feedback::tooltip(go_home),
        DocId::Progress => feedback::progress(go_home),
        DocId::Skeleton => feedback::skeleton(go_home),
        DocId::EmptyState => feedback::empty_state(go_home),
        DocId::Kbd => feedback::kbd(go_home),

        DocId::ModalDialog => overlays::modal_dialog(go_home),
        DocId::Drawer => overlays::drawer(go_home),
        DocId::PopoverMenu => overlays::popover_menu(go_home),
        DocId::ContextMenu => overlays::context_menu(go_home),
        DocId::CommandPalette => overlays::command_palette(go_home),
        DocId::HoverCard => overlays::hover_card(go_home),
        DocId::Accordion => overlays::accordion(go_home),
        DocId::SplitPane => overlays::split_pane(go_home),
    }
}