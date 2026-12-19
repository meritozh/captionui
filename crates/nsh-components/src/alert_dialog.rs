//! Native system [`AlertDialog`] builder backed by [`nsh_base::AlertDialog`]
//! (`UIAlertController`, `NSAlert`, Android `AlertDialog`, desktop action sheet).

use nsh_core::prelude::*;

pub use nsh_base::{
    AlertDialogAction, AlertDialogInput, AlertDialogOptions, AlertDialogPresentation,
    AlertDialogResult, AlertDialogRole,
};

/// Ergonomic Monograph builder for invoking the platform's native [`nsh_base::AlertDialog`].
#[derive(Debug, Clone, Default)]
pub struct AlertDialog {
    options: AlertDialogOptions,
}

impl AlertDialog {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            options: nsh_base::alert_dialog().title(title),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.options = self.options.description(description);
        self
    }

    pub fn presentation(mut self, presentation: AlertDialogPresentation) -> Self {
        self.options.presentation = presentation;
        self
    }

    pub fn action(mut self, id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.options = self.options.action(id, label);
        self
    }

    pub fn cancel(mut self, id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.options = self.options.cancel(id, label);
        self
    }

    pub fn destructive(
        mut self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        self.options = self.options.destructive(id, label);
        self
    }

    pub fn input(mut self, input: AlertDialogInput) -> Self {
        self.options = self.options.input(input);
        self
    }

    pub fn close_on_escape(mut self, allow: bool) -> Self {
        self.options = self.options.close_on_escape(allow);
        self
    }

    pub fn close_on_backdrop_press(mut self, allow: bool) -> Self {
        self.options = self.options.close_on_backdrop_press(allow);
        self
    }

    /// Borrow the underlying [`AlertDialogOptions`].
    pub fn options(&self) -> &AlertDialogOptions {
        &self.options
    }

    /// Present the native alert dialog and await the user's choice.
    pub async fn show(self) -> Result<AlertDialogResult, String> {
        self.options.show().await
    }
}