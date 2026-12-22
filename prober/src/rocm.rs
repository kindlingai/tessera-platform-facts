//! Probes for AMD chips.

use crate::clang::Clang;
use crate::facts::{Chip, Fact, Facts, Mode, Registers, Tile};
use std::sync::atomic::{AtomicUsize, Ordering};

/// The external call keeps the register count symbolic, so LLVM prints the
/// limits it compares the count with.
const CALLS: &str = "void other(void);
__attribute__((amdgpu_kernel)) void k(void) { other(); }";

/// More group memory than any chip has.
const TOO_MUCH_GROUP: usize = 1 << 30;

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
pub fn probe(clang: &Clang) -> Facts {
    let chips = parallel(&clang.chips(), |arch| chip(clang, arch.clone()));
    let facts = Facts {
        llvm: clang.version(),
        chips,
    };
    check_builtins(&facts);
    facts
}

/// Runs `work` on each item, one thread per CPU. Keeps the order.
fn parallel<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism().expect("the CPU count is known");
    let next = AtomicUsize::new(0);
    let worker = || {
        let mut done = Vec::new();
        while let Some((at, item)) = {
            let at = next.fetch_add(1, Ordering::Relaxed);
            items.get(at).map(|item| (at, item))
        } {
            done.push((at, work(item)));
        }
        done
    };
    let mut results = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads.get()).map(|_| scope.spawn(worker)).collect();
        let mut results = Vec::new();
        for handle in workers {
            results.extend(handle.join().expect("a probe thread panicked"));
        }
        results
    });
    results.sort_by_key(|(at, _)| *at);
    results.into_iter().map(|(_, result)| result).collect()
}

/// A builtin that no chip accepts points to an error in its probe.
fn check_builtins(facts: &Facts) {
    for wmma in &WMMA {
        let mut accepted = false;
        for mode in facts.chips.iter().flat_map(|c| &c.modes) {
            for tile in &mode.tiles {
                accepted |= tile.builtin == wmma.builtin && matches!(tile.fact, Fact::Known { .. });
            }
        }
        assert!(accepted, "no chip accepts {}", wmma.builtin);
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

/// Takes the limit from the error, then compiles on each side of it.
fn group_bytes(clang: &Clang, arch: &str) -> Fact<usize> {
    let evidence = match clang.assembly(arch, &[], &group_source(TOO_MUCH_GROUP)) {
        Ok(_) => "the compiler sets no limit".to_string(),
        Err(evidence) => evidence,
    };
    let limit = evidence
        .split_once("exceeds limit (")
        .and_then(|(_, rest)| rest.split_once(')')?.0.parse::<usize>().ok());
    let Some(value) = limit else {
        return Fact::Undetermined { evidence };
    };
    if let Err(evidence) = clang.assembly(arch, &[], &group_source(value)) {
        return Fact::Undetermined { evidence };
    }
    match clang.assembly(arch, &[], &group_source(value + 1)) {
        Ok(_) => Fact::Undetermined {
            evidence: format!("{} bytes compile above the limit {value}", value + 1),
        },
        Err(evidence) => Fact::Known { value, evidence },
    }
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
        builtin: wmma.builtin.into(),
        input: wmma.input.into(),
        shape: SHAPE,
        fact: tile_fact(clang.assembly(arch, &[flag], &source)),
    }
}

/// Only a refusal that names the chip's features means "unsupported".
fn tile_fact(compiled: Result<String, String>) -> Fact<()> {
    match compiled {
        Ok(asm) => match asm
            .lines()
            .map(str::trim)
            .find(|l| l.starts_with("v_wmma_"))
        {
            Some(line) => Fact::Known {
                value: (),
                evidence: line.split_whitespace().collect::<Vec<_>>().join(" "),
            },
            None => Fact::Undetermined {
                evidence: "no v_wmma instruction in the assembly".into(),
            },
        },
        Err(evidence) => {
            let refused = evidence.contains("needs target feature")
                || evidence.contains("Cannot select: intrinsic");
            match refused {
                true => Fact::Unsupported { evidence },
                false => Fact::Undetermined { evidence },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_probe_error_is_not_a_refusal() {
        let wrong_type = Err("initializing 'half16' with incompatible type".to_string());
        assert!(matches!(tile_fact(wrong_type), Fact::Undetermined { .. }));
        let refused = Err("Cannot select: intrinsic %llvm.amdgcn.wmma".to_string());
        assert!(matches!(tile_fact(refused), Fact::Unsupported { .. }));
    }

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
