//! Derives platform facts from compilers.
//!
//! `prober write rocm` updates the ROCm facts. `prober check rocm` compares
//! them with a new probe. The other platforms are `cuda`, `intel`,
//! `maix-v` and `metal`. `AXNN_PYTHON`, `CLANG`, `CUDA_BINS`, `LLVM_MCA`, `OCLOC`,
//! `OPENMAIX` and `OPENMAIX_PYTHON` name the tools. The Metal tools come from `xcrun`.

mod cuda;
mod facts;
mod intel;
mod maix_v;
mod metal;
mod render;
mod rocm;
mod tool;

use facts::Facts;
use render::Row;
use serde::{Serialize, de::DeserializeOwned};
use std::fmt::Debug;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: prober write|check rocm|cuda|intel|maix-v|metal";

#[derive(Clone, Copy)]
enum Command {
    Write,
    Check,
}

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

/// The toolchain without its minor version.
fn major(toolchain: &str) -> &str {
    toolchain.split('.').next().expect("split gives one part")
}

/// Every difference between the stored facts and a new probe.
fn differences<C: Row + PartialEq + Debug>(stored: &Facts<C>, probed: &Facts<C>) -> Vec<String> {
    let mut found = Vec::new();
    if major(&stored.toolchain) != major(&probed.toolchain) {
        found.push(format!(
            "{} stored, {} probed",
            stored.toolchain, probed.toolchain
        ));
    }
    for chip in &probed.chips {
        match stored.chips.iter().find(|c| c.key() == chip.key()) {
            None => found.push(format!("{}: not stored", chip.key())),
            Some(old) if old != chip => {
                found.push(format!(
                    "{}:\n  stored {old:?}\n  probed {chip:?}",
                    chip.key()
                ));
            }
            Some(_) => {}
        }
    }
    for chip in &stored.chips {
        if !probed.chips.iter().any(|c| c.key() == chip.key()) {
            found.push(format!("{}: not probed", chip.key()));
        }
    }
    found
}

fn go<C>(command: Command, platform: &str, probe: fn() -> Facts<C>) -> ExitCode
where
    C: Row + PartialEq + Debug + Serialize + DeserializeOwned,
{
    let json = root().join(format!("facts/{platform}.json"));
    let table = root().join(format!("src/{}.rs", platform.replace('-', "_")));
    let probed = probe();
    match command {
        Command::Write => {
            let text = serde_json::to_string_pretty(&probed).expect("facts serialize");
            save(&json, &(text + "\n"));
            save(&table, &render::rust(&probed));
            ExitCode::SUCCESS
        }
        Command::Check => {
            let stored = serde_json::from_str(&read(&json));
            let stored = stored.unwrap_or_else(|e| panic!("{}: {e}", json.display()));
            let mut found = differences(&stored, &probed);
            if render::rust(&stored) != read(&table) {
                found.push(format!("{} is out of date", table.display()));
            }
            for difference in &found {
                eprintln!("{difference}");
            }
            ExitCode::from(u8::from(!found.is_empty()))
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let (command, platform) = match args[..] {
        ["write", platform] => (Command::Write, platform),
        ["check", platform] => (Command::Check, platform),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match platform {
        "rocm" => go(command, platform, rocm::probe),
        "cuda" => go(command, platform, cuda::probe),
        "intel" => go(command, platform, intel::probe),
        "maix-v" => go(command, platform, maix_v::probe),
        "metal" => go(command, platform, metal::probe),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
