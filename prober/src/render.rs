//! Writes the facts as a Rust table.

use crate::facts::{Fact, Facts};
use std::fmt::Write;

fn fact<T>(fact: &Fact<T>, value: impl Fn(&T) -> String) -> String {
    match fact {
        Fact::Known { value: v, .. } => format!("Fact::Known({})", value(v)),
        Fact::Unsupported { .. } => "Fact::Unsupported".into(),
        Fact::Undetermined { .. } => "Fact::Undetermined".into(),
    }
}

pub fn rust(facts: &Facts) -> String {
    let mut out = String::new();
    write(&mut out, facts).expect("a string accepts all writes");
    out
}

fn write(out: &mut String, facts: &Facts) -> std::fmt::Result {
    writeln!(out, "// Written by the prober. Do not edit.\n")?;
    writeln!(
        out,
        "use crate::{{Fact, Input, Mode, Registers, Rocm, Tile}};\n"
    )?;
    writeln!(out, "/// The LLVM version that gave these facts.")?;
    writeln!(out, "pub const ROCM_LLVM: &str = {:?};\n", facts.llvm)?;
    writeln!(out, "/// Every AMD chip that LLVM names.")?;
    writeln!(out, "pub const ROCM: &[Rocm] = &[")?;
    for chip in &facts.chips {
        writeln!(out, "    Rocm {{")?;
        writeln!(out, "        arch: {:?},", chip.arch)?;
        let lanes = fact(&chip.default_lanes, usize::to_string);
        writeln!(out, "        default_lanes: {lanes},")?;
        let group = fact(&chip.group_bytes, usize::to_string);
        writeln!(out, "        group_bytes: {group},")?;
        writeln!(out, "        modes: &[")?;
        for mode in &chip.modes {
            let registers = fact(&mode.registers, |r| format!("{r:?}"));
            writeln!(out, "            Mode {{")?;
            writeln!(out, "                lanes: {},", mode.lanes)?;
            writeln!(out, "                registers: {registers},")?;
            writeln!(out, "                tiles: &[")?;
            for t in &mode.tiles {
                writeln!(
                    out,
                    "                    Tile {{ builtin: {:?}, input: Input::{}, shape: {:?}, fact: {} }},",
                    t.builtin,
                    t.input,
                    t.shape,
                    fact(&t.fact, |()| "()".into())
                )?;
            }
            writeln!(out, "                ],\n            }},")?;
        }
        writeln!(out, "        ],\n    }},")?;
    }
    writeln!(out, "];")
}
