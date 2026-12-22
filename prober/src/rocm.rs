//! Probes for AMD chips, through LLVM.

use crate::facts::{self, Fact, Facts, Tile, check_forms};
use crate::tool::{self, parallel};
use serde::{Deserialize, Serialize};

const TARGET: &str = "--target=amdgcn-amd-amdhsa";

/// The errors that name a missing feature.
const REFUSALS: [&str; 2] = ["needs target feature", "Cannot select: intrinsic"];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Registers {
    pub total: usize,
    pub granule: usize,
    pub waves: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mode {
    pub lanes: usize,
    pub registers: Fact<Registers>,
    pub tiles: Vec<Tile>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Chip {
    pub arch: String,
    pub default_lanes: Fact<usize>,
    pub group_bytes: Fact<usize>,
    pub modes: Vec<Mode>,
}

struct Clang {
    path: String,
}

impl Clang {
    /// The LLVM version, as `22.1.8`.
    fn version(&self) -> String {
        let out = tool::run(&self.path, &["-dumpversion"], "");
        out.expect("clang -dumpversion failed").trim().to_string()
    }

    /// Every chip the compiler names, without the generic targets.
    fn chips(&self) -> Vec<String> {
        let out = tool::run(&self.path, &[TARGET, "--print-supported-cpus"], "");
        let text = out.expect("clang does not list its chips");
        let mut chips = Vec::new();
        for word in text.lines().map(str::trim) {
            if word.starts_with("gfx") && !word.contains('-') {
                chips.push(word.to_string());
            }
        }
        assert!(!chips.is_empty(), "clang lists no amdgcn chips:\n{text}");
        chips
    }

    /// Compiles to assembly. This runs instruction selection.
    fn assembly(&self, chip: &str, flags: &[&str], source: &str) -> Result<String, String> {
        let cpu = format!("-mcpu={chip}");
        let mut args = vec![TARGET, &cpu, "-nogpulib", "-O2", "-fno-crash-diagnostics"];
        args.extend_from_slice(flags);
        args.extend_from_slice(&["-x", "c", "-S", "-o", "-", "-"]);
        tool::run(&self.path, &args, source)
    }
}

/// The external call keeps the register count symbolic, so LLVM prints the
/// limits it compares the count with.
const CALLS: &str = "void other(void);
__attribute__((amdgpu_kernel)) void k(void) { other(); }";

/// A matrix multiply builtin and its operand types.
struct Wmma {
    builtin: &'static str,
    input: &'static str,
    lanes: usize,
    operand: &'static str,
    operand_count: usize,
}

const fn wmma(
    lanes: usize,
    input: &'static str,
    operand: (&'static str, usize),
    builtin: &'static str,
) -> Wmma {
    Wmma {
        builtin,
        input,
        lanes,
        operand: operand.0,
        operand_count: operand.1,
    }
}

const SHAPE: [usize; 3] = [16, 16, 16];

const WMMA: [Wmma; 10] = [
    wmma(
        32,
        "Fp16",
        ("_Float16", 16),
        "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32",
    ),
    wmma(
        32,
        "Bf16",
        ("__bf16", 16),
        "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32",
    ),
    wmma(
        32,
        "Fp16",
        ("_Float16", 8),
        "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12",
    ),
    wmma(
        32,
        "Bf16",
        ("__bf16", 8),
        "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12",
    ),
    wmma(
        32,
        "Fp8",
        ("int", 2),
        "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12",
    ),
    wmma(
        64,
        "Fp16",
        ("_Float16", 16),
        "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64",
    ),
    wmma(
        64,
        "Bf16",
        ("__bf16", 16),
        "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64",
    ),
    wmma(
        64,
        "Fp16",
        ("_Float16", 4),
        "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12",
    ),
    wmma(
        64,
        "Bf16",
        ("__bf16", 4),
        "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12",
    ),
    wmma(
        64,
        "Fp8",
        ("int", 1),
        "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12",
    ),
];

/// Probes every chip the compiler names.
pub fn probe() -> Facts<Chip> {
    let clang = Clang {
        path: tool::path("CLANG"),
    };
    let chips = parallel(&clang.chips(), |arch| chip(&clang, arch.clone()));
    let modes = chips.iter().flat_map(|c: &Chip| &c.modes);
    check_forms(modes.flat_map(|m| &m.tiles));
    Facts {
        toolchain: format!("LLVM {}", clang.version()),
        chips,
    }
}

fn chip(clang: &Clang, arch: String) -> Chip {
    let mut modes = Vec::new();
    for (lanes, flag) in [(32, "-mno-wavefrontsize64"), (64, "-mwavefrontsize64")] {
        let Ok(asm) = clang.assembly(&arch, &[flag], CALLS) else {
            continue;
        };
        if wavefront(&asm) != Some(lanes) {
            continue;
        }
        let mut tiles = Vec::new();
        for wmma in WMMA.iter().filter(|w| w.lanes == lanes) {
            tiles.push(tile(clang, &arch, flag, wmma));
        }
        modes.push(Mode {
            lanes,
            registers: registers(&asm),
            tiles,
        });
    }
    Chip {
        default_lanes: default_lanes(clang, &arch),
        group_bytes: group_bytes(clang, &arch),
        modes,
        arch,
    }
}

fn default_lanes(clang: &Clang, arch: &str) -> Fact<usize> {
    let asm = match clang.assembly(arch, &[], CALLS) {
        Ok(asm) => asm,
        Err(evidence) => return Fact::Undetermined { evidence },
    };
    match wavefront(&asm) {
        Some(value) => Fact::Known {
            value,
            evidence: format!(".wavefront_size: {value}"),
        },
        None => Fact::Undetermined {
            evidence: "no .wavefront_size in the metadata".into(),
        },
    }
}

fn wavefront(asm: &str) -> Option<usize> {
    let mut lines = asm.lines().map(str::trim);
    lines.find_map(|l| l.strip_prefix(".wavefront_size:")?.trim().parse().ok())
}

/// Reads `occupancy(waves, granule, total, ...)` from the kernel comments.
fn registers(asm: &str) -> Fact<Registers> {
    let mut lines = asm.lines();
    let Some(call) = lines.find_map(|l| l.split_once("; Occupancy: occupancy(")) else {
        return Fact::Undetermined {
            evidence: "no occupancy expression in the assembly".into(),
        };
    };
    let numbers: Vec<usize> = call.1.split(", ").map_while(|n| n.parse().ok()).collect();
    let evidence = format!("occupancy({})", call.1.trim());
    match numbers[..] {
        [waves, granule, total, _generation, _initial, ..] => Fact::Known {
            value: Registers {
                total,
                granule,
                waves,
            },
            evidence,
        },
        _ => Fact::Undetermined { evidence },
    }
}

fn group_source(bytes: usize) -> String {
    format!(
        "static __attribute__((address_space(3), loader_uninitialized)) char b[{bytes}];
__attribute__((amdgpu_kernel)) void k(__attribute__((address_space(1))) char *o, int i) {{
    ((volatile __attribute__((address_space(3))) char *)b)[i] = 1;
    *o = ((volatile __attribute__((address_space(3))) char *)b)[i + 1];
}}"
    )
}

fn group_bytes(clang: &Clang, arch: &str) -> Fact<usize> {
    let compile = |bytes| {
        let compiled = clang.assembly(arch, &[], &group_source(bytes));
        compiled.map(|_| ())
    };
    facts::group_bytes(compile, |error| {
        let (_, rest) = error.split_once("exceeds limit (")?;
        rest.split_once(')')?.0.parse().ok()
    })
}

fn tile(clang: &Clang, arch: &str, flag: &str, wmma: &Wmma) -> Tile {
    let sums = 256 / wmma.lanes;
    let operand = match wmma.operand_count {
        1 => format!("typedef {} operand;", wmma.operand),
        n => format!(
            "typedef {} operand __attribute__((ext_vector_type({n})));",
            wmma.operand
        ),
    };
    let source = format!(
        "{operand}
typedef float sums __attribute__((ext_vector_type({sums})));
__attribute__((amdgpu_kernel)) void k(__attribute__((address_space(1))) sums *o,
                                      __attribute__((address_space(1))) operand *p) {{
    *o = {}(p[0], p[1], *o);
}}",
        wmma.builtin
    );
    Tile {
        op: wmma.builtin.into(),
        input: wmma.input.into(),
        shape: SHAPE,
        fact: facts::tile(clang.assembly(arch, &[flag], &source), "v_wmma_", &REFUSALS),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_occupancy_form_is_undetermined() {
        let known = "; Occupancy: occupancy(16, 24, 1536, 10, 16, max(a, 1), max(b, 1))";
        let Fact::Known { value, .. } = registers(known) else {
            panic!("the current form must parse");
        };
        assert_eq!((value.total, value.granule, value.waves), (1536, 24, 16));
        for other in [
            "; Occupancy: 16",
            "; Occupancy: occupancy(16, 24, max(a, 1))",
        ] {
            assert!(matches!(registers(other), Fact::Undetermined { .. }));
        }
    }
}
