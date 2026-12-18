//! General-purpose native UI component library for Native Shell (NSH), built on
//! [`nsh_base`] headless primitives (`nsh-core` + `nsh-icon`) and governed by
//! the **NSH Monograph** design system (`docs/design-system/DESIGN.md`).

pub mod alert;
pub mod avatar;
pub mod badge;
pub mod button;
pub mod calendar;
pub mod card;
pub mod chip;
pub mod code_block;
pub mod command;
pub mod context_menu;
pub mod controls;
pub mod disclosure;
pub mod drawer;
pub mod dropzone;
pub mod feedback;
pub mod hover_card;
pub mod input;

pub use nsh_icon;
pub use nsh_icon_lucide;
pub mod list;
pub mod meter;
pub mod navigation;
pub mod number_input;
pub mod otp_input;
pub mod overlay;
pub mod palette;
pub mod radio;
pub mod search_input;
pub mod select;
pub mod shell;
pub mod slider;
pub mod split_pane;
pub mod stat;
pub mod stepper;
pub mod table;
pub mod textarea;
pub mod theme;
pub mod toolbar;
pub mod tree;

/// Common imports for apps using `nsh-components`.
pub mod prelude {
    pub use crate::alert::{Callout, CalloutTone};
    pub use crate::avatar::{Avatar, AvatarSize};
    pub use crate::badge::{Badge, BadgeVariant, DotTone, StatusDot};
    pub use crate::button::{Button, ButtonSize, ButtonVariant};
    pub use crate::calendar::{Calendar, CalendarDate, DatePicker};
    pub use crate::card::{Card, CardVariant, Divider, DividerAxis, PigmentPlate, PigmentTone};
    pub use crate::chip::Chip;
    pub use crate::code_block::{CodeBlock, CodeLang, InlineCode};
    pub use crate::command::{CommandItem, CommandPalette};
    pub use crate::context_menu::ContextMenu;
    pub use crate::controls::{Checkbox, Segmented, Switch, TabItem, Tabs};
    pub use crate::disclosure::{Accordion, AccordionItem};
    pub use crate::drawer::{Drawer, DrawerSide};
    pub use crate::dropzone::FileDropZone;
    pub use crate::feedback::{
        EmptyState, EmptyStateVariant, Kbd, Progress, ProgressTone, Skeleton,
    };
    pub use crate::hover_card::HoverCard;
    pub use crate::input::TextInput;
    pub use nsh_icon::{Icon, icon, icon_set, labeled_icon};
    pub use nsh_icon_lucide::Lucide;
    pub use crate::list::{ListRow, ListView, PropertyList};
    pub use crate::meter::{RadialGauge, Rating};
    pub use crate::navigation::{Breadcrumb, BreadcrumbItem, Pagination};
    pub use crate::number_input::NumberInput;
    pub use crate::otp_input::OtpInput;
    pub use crate::overlay::{MenuItem, ModalDialog, PopoverMenu, Toast, Tooltip};
    pub use crate::palette::{AccentTokens, ColorScale, Oklch, Shade, Swatch};
    pub use crate::radio::{RadioAxis, RadioGroup, RadioOption};
    pub use crate::search_input::SearchInput;
    pub use crate::select::{Select, SelectOption};
    pub use crate::shell::{AppShell, SidebarItem, SidebarSection};
    pub use crate::slider::Slider;
    pub use crate::split_pane::SplitPane;
    pub use crate::stat::{StatItem, StatStrip, StatTone};
    pub use crate::stepper::{StepItem, Stepper};
    pub use crate::table::{Table, TableAlign, TableColumn};
    pub use crate::textarea::TextArea;
    pub use crate::theme::{
        AccentPreset, Theme, ThemeColors, ThemeRadii, ThemeSpacing, ThemeTypography, ThemeMotion,
        provide_theme, set_accent_preset, set_accent_seed, set_theme, theme,
    };
    pub use crate::toolbar::{ButtonGroup, IconButton, Toolbar};
    pub use crate::tree::{TreeNode, TreeView};
}