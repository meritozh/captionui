//! Observable Plot's documentation gallery, rendered natively with NSH.
//!
//! Launch the interactive gallery:
//! ```bash
//! cargo run -p nsh-plot --example plot-vis
//! ```
//!
//! Verification & benchmark subcommands:
//! ```bash
//! cargo run --release -p nsh-plot --example plot-vis -- snapshots
//! BENCH_PAGE=transforms/group cargo run --release -p nsh-plot --example plot-vis -- frame-bench
//! cargo run --release -p nsh-plot --example plot-vis -- bench
//! DUMP_DIR=/tmp/dump cargo run --release -p nsh-plot --example plot-vis -- dump
//! cargo run -p nsh-plot --example plot-vis -- hover-capture
//! ```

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

pub mod data;
pub mod docs;
pub mod examples;
pub mod prelude;
mod tools;

#[cfg(test)]
mod tests;

use std::process::ExitCode;

use docs::{APP_ID, app_root};

fn print_help() {
    println!(
        "plot-vis — Observable Plot gallery and verification harness for nsh-plot

USAGE:
  cargo run -p nsh-plot --example plot-vis [-- <SUBCOMMAND>]

SUBCOMMANDS:
  (none)          Launch the native NSH gallery window (451 examples)
  snapshots       Verify all ported examples record non-empty Canvas drawings
  frame-bench     Benchmark RetainedPlot hover latency vs full rebuild (BENCH_PAGE)
  bench           Time build, pipeline, and canvas recording per example (BENCH_FILTER)
  dump            Dump deterministic pipeline resolution to $DUMP_DIR (DUMP_FILTER)
  hover-capture   Sweep pointer/crosshair/tip hit-testing on interactive examples
  compare         Score snapshot PNGs against $REFERENCE_DIR
  help            Show this message"
    );
}

fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    env_logger::init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => Ok(std::process::Termination::report(platform::run_app(
            platform::AppSource::Rust(app_root()?),
            platform::AppOptions {
                app_id: APP_ID.into(),
                title: "NSH Plot · Gallery".into(),
                size: (1180, 820),
                ..Default::default()
            },
        ))),
        Some("snapshots") => {
            tools::snapshots();
            Ok(ExitCode::SUCCESS)
        }
        Some("bench") => {
            tools::bench();
            Ok(ExitCode::SUCCESS)
        }
        Some("frame-bench" | "frame_bench") => {
            tools::frame_bench();
            Ok(ExitCode::SUCCESS)
        }
        Some("dump") => {
            tools::dump();
            Ok(ExitCode::SUCCESS)
        }
        Some("hover-capture" | "hover_capture") => {
            tools::hover_capture();
            Ok(ExitCode::SUCCESS)
        }
        Some("compare") => {
            tools::compare();
            Ok(ExitCode::SUCCESS)
        }
        Some("-h" | "--help" | "help") => {
            print_help();
            Ok(ExitCode::SUCCESS)
        }
        Some(other) => {
            eprintln!("unknown subcommand: {other}\n");
            print_help();
            Ok(ExitCode::FAILURE)
        }
    }
}
