//! General-purpose native UI component library for Native Shell (NSH), built on
//! [`nsh_base`] headless primitives (`nsh-core` + `nsh-icon`) and governed by
//! the **NSH Monograph** design system (`docs/design-system/DESIGN.md`).

pub mod alert;
pub mod alert_dialog;
pub mod avatar;
pub mod badge;
pub mod button;
pub mod calendar;
pub mod card;
pub mod carousel;
pub mod code_block;
pub mod color_picker;
pub mod combobox;
pub mod command;
pub mod controls;
pub mod data_table;
#[cfg(feature = "editor")]
pub mod diff_view;
pub mod disclosure;
pub mod dock;
pub mod dropzone;
#[cfg(feature = "editor")]
pub mod editor;
#[cfg(feature = "emoji-picker")]
pub mod emoji_picker;
pub mod feedback;
pub mod hover_card;
pub mod input;
pub mod link;
pub mod list;
pub mod menu;
pub mod meter;
pub mod navigation;
pub mod number_input;
pub mod otp_input;
pub mod overlay;
pub mod palette;
pub mod radio;
pub mod resizable;
#[cfg(feature = "rich-editor")]
pub mod rich_editor;
pub mod scrollbar;
pub mod search_input;
pub mod select;
pub mod sheet;
pub mod shell;
pub mod slider;
pub mod split_view;
pub mod stat;
pub mod stepper;
pub mod table;
#[cfg(feature = "term")]
pub mod terminal;
pub mod text_view;
pub mod textarea;
pub mod theme;
pub mod time_field;
pub mod title_bar;
pub mod toggle;
pub mod toolbar;
pub mod tree;

pub use nsh_icon;
pub use nsh_icon_lucide;

/// Common imports for apps using `nsh-components`.
pub mod prelude {
    pub use crate::alert::{Callout, CalloutTone};
    pub use crate::alert_dialog::{
        AlertDialog, AlertDialogAction, AlertDialogInput, AlertDialogOptions,
        AlertDialogPresentation, AlertDialogResult, AlertDialogRole,
    };
    pub use crate::avatar::{Avatar, AvatarGroup, AvatarSize};
    pub use crate::badge::{Badge, BadgeVariant, DotTone, StatusDot};
    pub use crate::button::{Button, ButtonSize, ButtonVariant};
    pub use crate::calendar::{Calendar, CalendarDate, DatePicker};
    pub use crate::card::{Card, CardVariant, Divider, DividerAxis, PigmentPlate, PigmentTone};
    pub use crate::carousel::Carousel;
    pub use crate::code_block::{CodeBlock, CodeLang, InlineCode};
    pub use crate::color_picker::{ColorChannel, ColorFormat, ColorPicker, ColorSpace};
    pub use crate::combobox::Combobox;
    pub use crate::command::{CommandItem, CommandPalette};
    pub use crate::controls::{Checkbox, Segmented, Switch, TabItem, Tabs};
    pub use crate::data_table::{
        DataTable, DataTableAlign, DataTableColumn, DataTableRows, DataTableSelection,
        DataTableSort, DataTableSortDirection,
    };
    #[cfg(feature = "editor")]
    pub use crate::diff_view::{DiffIndicators, DiffInline, DiffLayout, DiffView};
    pub use crate::disclosure::{Accordion, AccordionItem, Collapsible};
    pub use crate::dock::{
        DockArea, DockAreaLayout, DockLayout, DockPanel, DockPanelOptions, DockPlacement,
        DockRegion, DockTab,
    };
    pub use crate::dropzone::FileDropZone;
    #[cfg(feature = "editor")]
    pub use crate::editor::Editor;
    #[cfg(feature = "emoji-picker")]
    pub use crate::emoji_picker::{EmojiEntry, EmojiGroupId, EmojiPicker, EmojiSkinTone};
    pub use crate::feedback::{
        EmptyState, EmptyStateVariant, Kbd, Progress, ProgressTone, Skeleton,
    };
    pub use crate::hover_card::HoverCard;
    pub use crate::input::TextInput;
    pub use crate::link::{Link, LinkVariant};
    pub use crate::list::{ListRow, ListView, PropertyList};
    pub use crate::menu::{ContextMenu, Menu, MenuBar, MenuButton, MenuItem};
    pub use crate::meter::{RadialGauge, Rating};
    pub use crate::navigation::{Breadcrumb, BreadcrumbItem, NavigationPage, NavigationStack, Pagination};
    pub use crate::number_input::NumberInput;
    pub use crate::otp_input::OtpInput;
    pub use crate::overlay::{Anchor, ModalDialog, Popover, Toast, ToastManager, ToastStack, Tooltip};
    pub use crate::palette::{AccentTokens, ColorScale, Oklch, Shade, Swatch};
    pub use crate::radio::{RadioAxis, RadioGroup, RadioOption};
    pub use crate::resizable::{ResizablePanel, ResizablePanelGroup};
    #[cfg(feature = "rich-editor")]
    pub use crate::rich_editor::RichEditor;
    pub use crate::scrollbar::Scrollbar;
    pub use crate::search_input::SearchInput;
    pub use crate::select::{Select, SelectOption};
    pub use crate::sheet::{Sheet, SheetSide};
    pub use crate::shell::{AppShell, SidebarItem, SidebarSection};
    pub use crate::slider::Slider;
    pub use crate::split_view::{ColumnVisibility, SplitColumnWidth, SplitView};
    pub use crate::stat::{StatItem, StatStrip, StatTone};
    pub use crate::stepper::{StepItem, Stepper};
    pub use crate::table::{Table, TableAlign, TableColumn};
    #[cfg(feature = "term")]
    pub use crate::terminal::{Terminal, TerminalAnsi, TerminalApi, TerminalPalette};
    pub use crate::text_view::{MarkdownOptions, TextView, TextViewLinkPressEvent, TextViewLinks};
    pub use crate::textarea::TextArea;
    pub use crate::theme::{
        AccentPreset, Theme, ThemeColors, ThemeMotion, ThemeRadii, ThemeSpacing, ThemeTypography,
        provide_theme, set_accent_preset, set_accent_seed, set_theme, theme,
    };
    pub use crate::time_field::{HourCycle, TimeField, TimeOfDay, TimePrecision};
    pub use crate::title_bar::TitleBar;
    pub use crate::toggle::{Toggle, ToggleGroup, ToggleSize, ToggleVariant};
    pub use crate::toolbar::{IconButton, Toolbar, ToolbarGroup};
    pub use crate::tree::{TreeNode, TreeView};
    pub use nsh_icon::{Icon, icon, icon_set, labeled_icon};
    pub use nsh_icon_lucide::Lucide;
}