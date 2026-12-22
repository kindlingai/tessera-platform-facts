//! Derives platform facts from compilers.
//!
//! `prober write` updates the facts. `prober check` compares them with a
//! new probe. `CLANG` names the compiler.

mod clang;
mod facts;
mod render;
mod rocm;

use clang::Clang;
use facts::Facts;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn root() -> PathBuf {
    let prober = Path::new(env!("CARGO_MANIFEST_DIR"));
    prober.parent().expect("prober has a parent").to_path_buf()
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn save(path: &Path, text: &str) {
    std::fs::write(path, text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

fn major(version: &str) -> &str {
    version.split('.').next().expect("split gives one part")
}

/// Every difference between the stored facts and a new probe.
fn differences(stored: &Facts, probed: &Facts) -> Vec<String> {
    let mut found = Vec::new();
    if major(&stored.llvm) != major(&probed.llvm) {
        found.push(format!(
            "LLVM {} stored, {} probed",
            stored.llvm, probed.llvm
        ));
    }
    for chip in &probed.chips {
        match stored.chips.iter().find(|c| c.arch == chip.arch) {
            None => found.push(format!("{}: not stored", chip.arch)),
            Some(old) if old != chip => {
                found.push(format!(
                    "{}:\n  stored {old:?}\n  probed {chip:?}",
                    chip.arch
                ));
            }
            Some(_) => {}
        }
    }
    for chip in &stored.chips {
        if !probed.chips.iter().any(|c| c.arch == chip.arch) {
            found.push(format!("{}: not probed", chip.arch));
        }
    }
    found
}

fn main() -> ExitCode {
    let command = std::env::args().nth(1);
    let clang = Clang::new(std::env::var("CLANG").expect("set CLANG to an LLVM clang"));
    let (json, table) = (root().join("facts/rocm.json"), root().join("src/rocm.rs"));
    match command.as_deref() {
        Some("write") => {
            let facts = rocm::probe(&clang);
            let text = serde_json::to_string_pretty(&facts).expect("facts serialize");
            save(&json, &(text + "\n"));
            save(&table, &render::rust(&facts));
            ExitCode::SUCCESS
        }
        Some("check") => {
            let stored: Facts = serde_json::from_str(&read(&json)).expect("rocm.json must parse");
            let mut found = differences(&stored, &rocm::probe(&clang));
            if render::rust(&stored) != read(&table) {
                found.push("src/rocm.rs does not agree with facts/rocm.json".into());
            }
            for difference in &found {
                eprintln!("{difference}");
            }
            ExitCode::from(u8::from(!found.is_empty()))
        }
        _ => {
            eprintln!("usage: prober write|check");
            ExitCode::from(2)
        }
    }
}
