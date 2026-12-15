//! Observable Plot's documentation gallery, rendered natively with NSH.
//!
//! Run directly with `cargo run -p nsh-plot-demo` or `nsh run`.

#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

use nsh_plot_demo::{APP_ID, app_root};

fn main() -> Result<std::process::ExitCode, Box<dyn std::error::Error>> {
    env_logger::init();
    Ok(std::process::Termination::report(platform::run_app(
        platform::AppSource::Rust(app_root()?),
        platform::AppOptions {
            app_id: APP_ID.into(),
            title: "NSH Plot · Gallery".into(),
            size: (1180, 820),
            ..Default::default()
        },
    )))
}