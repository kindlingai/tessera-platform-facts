//! Probes for AMD chips, through LLVM.

use crate::facts::{self, Fact, Facts, Instruction, Tile, check_forms, check_ops};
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

/// The cost of one instruction in the scheduling model of LLVM.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cost {
    pub latency: usize,
    pub interval: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mode {
    pub lanes: usize,
    pub registers: Fact<Registers>,
    pub tiles: Vec<Tile<Cost>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Chip {
    pub arch: String,
    pub default_lanes: Fact<usize>,
    pub group_bytes: Fact<usize>,
    pub modes: Vec<Mode>,
    pub instructions: Vec<Instruction<Cost>>,
}

struct Clang {
    path: String,
    mca: String,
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

    /// Reads the cost of one line of assembly.
    fn cost(&self, chip: &str, lanes: usize, line: &str) -> Cost {
        let cpu = format!("-mcpu={chip}");
        let wave = format!("-mattr=+wavefrontsize{lanes}");
        let args = ["-mtriple=amdgcn-amd-amdhsa", &cpu, &wave, "-"];
        let text = tool::run(&self.mca, &args, &format!("{line}\n"));
        let text = text.unwrap_or_else(|e| panic!("{chip}: {line}: {e}"));
        cost(&text).unwrap_or_else(|| panic!("{chip}: {line}: no cost in:\n{text}"))
    }
}

/// Reads the first row of the `llvm-mca` instruction table.
fn cost(text: &str) -> Option<Cost> {
    let mut lines = text.lines();
    lines.find(|l| l.ends_with("Instructions:") && l.starts_with('['))?;
    let mut words = lines.next()?.split_whitespace().skip(1);
    let latency = words.next()?.parse().ok()?;
    let interval = words.next()?.strip_suffix(".00")?.parse().ok()?;
    Some(Cost { latency, interval })
}

/// The external call keeps the register count symbolic, so LLVM prints the
/// limits it compares the count with.
const CALLS: &str = "void other(void);
__attribute__((amdgpu_kernel)) void k(void) { other(); }";

/// A matrix multiply builtin and its types.
struct Form {
    builtin: &'static str,
    /// The start of the machine instruction.
    name: &'static str,
    input: &'static str,
    lanes: usize,
    shape: [usize; 3],
    operand: &'static str,
    operand_count: usize,
    /// Sums per lane.
    sums: usize,
    /// The constant operands after the sums.
    options: &'static str,
}

const fn wmma(
    lanes: usize,
    input: &'static str,
    operand: (&'static str, usize),
    builtin: &'static str,
) -> Form {
    Form {
        builtin,
        name: "v_wmma_",
        input,
        lanes,
        shape: [16, 16, 16],
        operand: operand.0,
        operand_count: operand.1,
        sums: 256 / lanes,
        options: "",
    }
}

const fn mfma(
    input: &'static str,
    shape: [usize; 3],
    operand: (&'static str, usize),
    sums: usize,
    builtin: &'static str,
) -> Form {
    Form {
        builtin,
        name: "v_mfma_",
        input,
        lanes: 64,
        shape,
        operand: operand.0,
        operand_count: operand.1,
        sums,
        options: ", 0, 0, 0",
    }
}

/// For each input type, the largest form is first.
const FORMS: [Form; 18] = [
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
    mfma(
        "Fp16",
        [32, 32, 4],
        ("_Float16", 4),
        32,
        "__builtin_amdgcn_mfma_f32_32x32x4f16",
    ),
    mfma(
        "Fp16",
        [16, 16, 4],
        ("_Float16", 4),
        16,
        "__builtin_amdgcn_mfma_f32_16x16x4f16",
    ),
    mfma(
        "Bf16",
        [32, 32, 4],
        ("short", 4),
        32,
        "__builtin_amdgcn_mfma_f32_32x32x4bf16_1k",
    ),
    mfma(
        "Bf16",
        [16, 16, 4],
        ("short", 4),
        16,
        "__builtin_amdgcn_mfma_f32_16x16x4bf16_1k",
    ),
    mfma(
        "Tf32",
        [32, 32, 4],
        ("float", 2),
        16,
        "__builtin_amdgcn_mfma_f32_32x32x4_xf32",
    ),
    mfma(
        "Tf32",
        [16, 16, 8],
        ("float", 2),
        4,
        "__builtin_amdgcn_mfma_f32_16x16x8_xf32",
    ),
    mfma(
        "Fp8",
        [32, 32, 16],
        ("long", 1),
        16,
        "__builtin_amdgcn_mfma_f32_32x32x16_fp8_fp8",
    ),
    mfma(
        "Fp8",
        [16, 16, 32],
        ("long", 1),
        4,
        "__builtin_amdgcn_mfma_f32_16x16x32_fp8_fp8",
    ),
];

/// Probes every chip the compiler names.
pub fn probe() -> Facts<Chip> {
    let clang = Clang {
        path: tool::path("CLANG"),
        mca: tool::path("LLVM_MCA"),
    };
    let chips = parallel(&clang.chips(), |arch| chip(&clang, arch.clone()));
    let modes = chips.iter().flat_map(|c: &Chip| &c.modes);
    check_forms(modes.flat_map(|m| &m.tiles));
    check_ops(chips.iter().flat_map(|c: &Chip| &c.instructions));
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
        for form in FORMS.iter().filter(|w| w.lanes == lanes) {
            tiles.push(tile(clang, &arch, flag, form));
        }
        modes.push(Mode {
            lanes,
            registers: registers(&asm),
            tiles,
        });
    }
    let default_lanes = default_lanes(clang, &arch);
    let Fact::Known { value: lanes, .. } = default_lanes else {
        panic!("{arch}: no default wave size: {default_lanes:?}");
    };
    let instructions = OPS.iter().map(|p| instruction(clang, &arch, lanes, p));
    Chip {
        instructions: instructions.collect(),
        default_lanes,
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

fn tile(clang: &Clang, arch: &str, flag: &str, form: &Form) -> Tile<Cost> {
    let operand = match form.operand_count {
        1 => format!("typedef {} operand;", form.operand),
        n => format!(
            "typedef {} operand __attribute__((ext_vector_type({n})));",
            form.operand
        ),
    };
    let source = format!(
        "{operand}
typedef float sums __attribute__((ext_vector_type({})));
__attribute__((amdgpu_kernel)) void k(__attribute__((address_space(1))) sums *o,
                                      __attribute__((address_space(1))) operand *p) {{
    *o = {}(p[0], p[1], *o{});
}}",
        form.sums, form.builtin, form.options
    );
    let asm = clang.assembly(arch, &[flag], &source);
    let fact = facts::instruction(asm, &[form.name], &REFUSALS);
    Tile {
        op: form.builtin.into(),
        input: form.input.into(),
        shape: form.shape,
        fact: fact.and_then(|line| clang.cost(arch, form.lanes, line)),
    }
}

/// An operation and the instructions that do it.
struct Probe {
    op: &'static str,
    names: &'static [&'static str],
    /// Statements that ask for it. Families of chips have different builtins.
    bodies: &'static [&'static str],
}

const fn op(
    op: &'static str,
    names: &'static [&'static str],
    bodies: &'static [&'static str],
) -> Probe {
    Probe { op, names, bodies }
}

/// `i`, `f`, `d`, `l`, `h`, `b` and `s` point to the operands of each type.
/// The lane index keeps the values in vector registers.
const SOURCE: &str = "#define G __attribute__((address_space(1)))
#define L __attribute__((address_space(3)))
#define ATOMIC(space, type, at, op) \\
    [[clang::atomic(no_remote_memory, no_fine_grained_memory, ignore_denormal_mode)]] { \\
        __scoped_atomic_fetch_##op((space type *)(at), *(G type *)i, __ATOMIC_RELAXED, __MEMORY_SCOPE_WRKGRP); \\
    }
typedef _Float16 half2 __attribute__((ext_vector_type(2)));
typedef __bf16 bfloat2 __attribute__((ext_vector_type(2)));
typedef float float2 __attribute__((ext_vector_type(2)));
__attribute__((amdgpu_kernel)) void k(G char *p, L char *t) {
    G char *q = p + 256 * __builtin_amdgcn_workitem_id_x();
    G int *i = (G int *)q;
    G float *f = (G float *)q;
    G double *d = (G double *)q;
    G unsigned long *l = (G unsigned long *)q;
    G _Float16 *h = (G _Float16 *)q;
    G half2 *h2 = (G half2 *)q;
    G bfloat2 *b2 = (G bfloat2 *)q;
    G float2 *f2 = (G float2 *)q;
";

const OPS: [Probe; 35] = [
    op(
        "DotInt8",
        &["v_dot4_i32_i8", "v_dot4c_i32_i8", "v_dot4_i32_iu8"],
        &[
            "*i = __builtin_amdgcn_sdot4(i[1], i[2], *i, 0);",
            "*i = __builtin_amdgcn_sudot4(1, i[1], 1, i[2], *i, 0);",
        ],
    ),
    op(
        "DotUint8",
        &["v_dot4_u32_u8"],
        &["*i = __builtin_amdgcn_udot4(i[1], i[2], *i, 0);"],
    ),
    op(
        "DotInt8Uint8",
        &["v_dot4_i32_iu8"],
        &["*i = __builtin_amdgcn_sudot4(1, i[1], 0, i[2], *i, 0);"],
    ),
    op(
        "DotInt4",
        &["v_dot8_i32_i4", "v_dot8c_i32_i4", "v_dot8_i32_iu4"],
        &[
            "*i = __builtin_amdgcn_sdot8(i[1], i[2], *i, 0);",
            "*i = __builtin_amdgcn_sudot8(1, i[1], 1, i[2], *i, 0);",
        ],
    ),
    op(
        "DotFp16",
        &["v_dot2_f32_f16", "v_dot2c_f32_f16", "dot2acc_f32_f16"],
        &["*f = __builtin_amdgcn_fdot2(h2[2], h2[3], *f, 0);"],
    ),
    op(
        "DotBf16",
        &["v_dot2_f32_bf16", "v_dot2c_f32_bf16", "dot2acc_f32_bf16"],
        &["*f = __builtin_amdgcn_fdot2_f32_bf16(b2[2], b2[3], *f, 0);"],
    ),
    op(
        "Fp8ToFp32",
        &["v_cvt_f32_fp8"],
        &["*f = __builtin_amdgcn_cvt_f32_fp8(*i, 0);"],
    ),
    op(
        "Fp32ToFp8",
        &["v_cvt_pk_fp8_f32"],
        &["*i = __builtin_amdgcn_cvt_pk_fp8_f32(f[1], f[2], *i, 0);"],
    ),
    op("Fp16ToFp32", &["v_cvt_f32_f16"], &["*f = *h;"]),
    op("Fp32ToFp16", &["v_cvt_f16_f32"], &["*h = *f;"]),
    op(
        "Fp32ToBf16",
        &["v_cvt_pk_bf16_f32"],
        &["*b2 = __builtin_convertvector(*f2, bfloat2);"],
    ),
    op(
        "FmaFp32",
        &["v_fma_f32", "v_fmac_f32"],
        &["*f = __builtin_fmaf(f[1], f[2], *f);"],
    ),
    op(
        "FmaFp64",
        &["v_fma_f64", "v_fmac_f64"],
        &["*d = __builtin_fma(d[1], d[2], *d);"],
    ),
    op(
        "FmaFp16",
        &["v_fma_f16", "v_fmac_f16"],
        &["*h = __builtin_fmaf16(h[1], h[2], *h);"],
    ),
    op(
        "FmaFp16x2",
        &["v_pk_fma_f16", "v_pk_fmac_f16"],
        &["*h2 = __builtin_elementwise_fma(h2[1], h2[2], *h2);"],
    ),
    op(
        "FmaBf16x2",
        &["v_pk_fma_bf16"],
        &["*b2 = __builtin_elementwise_fma(b2[1], b2[2], *b2);"],
    ),
    op(
        "FmaFp32x2",
        &["v_pk_fma_f32"],
        &["*f2 = __builtin_elementwise_fma(f2[1], f2[2], *f2);"],
    ),
    op(
        "ReciprocalFp32",
        &["v_rcp_f32"],
        &["*f = __builtin_amdgcn_rcpf(*f);"],
    ),
    op(
        "SqrtFp32",
        &["v_sqrt_f32"],
        &["*f = __builtin_amdgcn_sqrtf(*f);"],
    ),
    op(
        "Exp2Fp32",
        &["v_exp_f32"],
        &["*f = __builtin_amdgcn_exp2f(*f);"],
    ),
    op(
        "TanhFp32",
        &["v_tanh_f32"],
        &["*f = __builtin_amdgcn_tanhf(*f);"],
    ),
    op(
        "MulHighUint32",
        &["v_mul_hi_u32"],
        &["*i = ((unsigned long)(unsigned)i[1] * (unsigned)i[2]) >> 32;"],
    ),
    op(
        "MulInt64",
        &["v_mul_u64", "v_mul_lo_u64"],
        &["*l = l[1] * l[2];"],
    ),
    op(
        "Popcount",
        &["v_bcnt_u32_b32"],
        &["*i = __builtin_popcount(*i);"],
    ),
    op(
        "Logic3",
        &["v_bitop3_b32"],
        &["*i = (i[1] & i[2]) ^ ~(i[3] | i[1]);"],
    ),
    op(
        "AtomicAddFp32",
        &["global_atomic_add_f32", "global_atomic_fadd "],
        &["ATOMIC(G, float, p, add)"],
    ),
    op(
        "AtomicAddFp64",
        &["global_atomic_add_f64"],
        &["ATOMIC(G, double, p, add)"],
    ),
    op(
        "AtomicAddFp16x2",
        &["global_atomic_pk_add_f16"],
        &[
            "__builtin_amdgcn_global_atomic_fadd_v2f16((G half2 *)p, *h2);",
            "__builtin_amdgcn_flat_atomic_fadd_v2f16((__attribute__((address_space(0))) half2 *)p, *h2);",
        ],
    ),
    op(
        "AtomicMinFp32",
        &[
            "global_atomic_fmin",
            "global_atomic_min_f32",
            "global_atomic_min_num_f32",
        ],
        &["ATOMIC(G, float, p, min)"],
    ),
    op(
        "AtomicMaxUint64",
        &[
            "global_atomic_umax_x2",
            "global_atomic_max_u64",
            "flat_atomic_umax_x2",
        ],
        &["ATOMIC(G, unsigned long, p, max)"],
    ),
    op(
        "GroupAddFp32",
        &["ds_add_f32", "ds_add_rtn_f32"],
        &["ATOMIC(L, float, t, add)"],
    ),
    op(
        "GroupAddFp64",
        &["ds_add_f64", "ds_add_rtn_f64"],
        &["ATOMIC(L, double, t, add)"],
    ),
    op(
        "LanePermute16",
        &["v_permlane16_b32"],
        &["*i = __builtin_amdgcn_permlane16(*i, *i, 1, 2, 0, 0);"],
    ),
    op(
        "LaneSwap32",
        &["v_permlane64_b32"],
        &["*i = __builtin_amdgcn_permlane64(*i);"],
    ),
    op(
        "LanePermute8",
        &["_dpp"],
        &["*i = __builtin_amdgcn_mov_dpp8((unsigned)*i, 0x1234);"],
    ),
];

fn instruction(clang: &Clang, arch: &str, lanes: usize, probe: &Probe) -> Instruction<Cost> {
    let mut fact = None;
    for body in probe.bodies {
        let asm = clang.assembly(arch, &[], &format!("{SOURCE}    {body}\n}}"));
        let answer = facts::instruction(asm, probe.names, &REFUSALS);
        let known = matches!(answer, Fact::Known { .. });
        fact = Some(answer);
        if known {
            break;
        }
    }
    let fact = fact.expect("each probe has a body");
    Instruction {
        op: probe.op.into(),
        fact: fact.and_then(|line| clang.cost(arch, lanes, line)),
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
