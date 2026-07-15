//! cava-rs command-line entry point.
//!
//! Scaffolding only: argument parsing and the annotation pipeline are wired up
//! in later epics (P4 I/O, P5 CLI parity). For now this proves the workspace
//! builds into a runnable static binary.

fn main() {
    let arg = std::env::args().nth(1);
    match arg.as_deref() {
        Some("--version" | "-V") => {
            println!("cava-rs {}", env!("CARGO_PKG_VERSION"));
        }
        _ => {
            eprintln!(
                "cava-rs {} — a Rust port of CAVA (work in progress)",
                env!("CARGO_PKG_VERSION")
            );
            eprintln!("Usage: cava-rs --version");
            eprintln!("Annotation is under active development.");
            eprintln!("https://github.com/joshfactorial/cava-rs");
        }
    }
}
