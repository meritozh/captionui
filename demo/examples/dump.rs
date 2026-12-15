//! Dumps what the pipeline resolves for every ported documentation example
//! to `$DUMP_DIR/<id>.txt`: the identity harness for pipeline rewrites.
//!
//! ```sh
//! DUMP_DIR=/tmp/dump cargo run --release -p nsh-plot-demo --example dump
//! DUMP_DIR=/tmp/dump DUMP_FILTER=marks-dot,transforms-bin cargo run --release -p nsh-plot-demo --example dump
//! ```

use std::path::PathBuf;

use nsh_core::prelude::{Bounds, point, px, size};
use nsh_plot_demo::examples;

const WIDTH: f32 = 640.;

fn main() {
    let dir = PathBuf::from(std::env::var("DUMP_DIR").expect("set DUMP_DIR to the output folder"));
    std::fs::create_dir_all(&dir).expect("failed to create the dump directory");
    let filter = std::env::var("DUMP_FILTER").ok();
    let all = examples::examples();
    let selected: Vec<_> = all
        .iter()
        .filter(|example| {
            filter
                .as_ref()
                .is_none_or(|filter| filter.split(',').any(|f| example.id().contains(f)))
        })
        .collect();
    if selected.is_empty() {
        println!("no examples match");
        return;
    }

    let mut panicked = Vec::new();
    for example in &selected {
        let id = example.id();
        let dumped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let plot = (example.build)();
            let mut dump = plot.debug_dump(WIDTH);
            let height = plot.natural_height(WIDTH);
            let bounds = Bounds::new(point(px(0.), px(0.)), size(px(WIDTH), px(height)));
            dump.push_str("--- frame\n");
            dump.push_str(&plot.debug_dump_frame(bounds));
            dump
        }));
        let dump = dumped.unwrap_or_else(|_| {
            panicked.push(id.to_string());
            "panicked\n".to_string()
        });
        let path = dir.join(format!("{id}.txt"));
        std::fs::write(&path, dump)
            .unwrap_or_else(|error| panic!("failed to write {}: {error}", path.display()));
    }
    println!(
        "dumped {} examples to {}{}",
        selected.len(),
        dir.display(),
        if panicked.is_empty() {
            String::new()
        } else {
            format!(", {} panicked: {}", panicked.len(), panicked.join(" "))
        }
    );
}