//! Probes for NVIDIA chips, through ptxas and nvdisasm.

use crate::facts::{self, Fact, Facts, Instruction, Tile, check_forms, check_ops};
use crate::tool::{self, Folder, parallel};
use serde::{Deserialize, Serialize};

/// The errors that name a missing feature.
const REFUSALS: [&str; 2] = ["not supported on .target", "requires .target"];

/// More live values than a thread has registers.
const LIVE: usize = 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Chip {
    pub arch: String,
    /// The CUDA release that gave the facts.
    pub release: String,
    pub group_bytes: Fact<usize>,
    pub registers: Fact<usize>,
    pub tiles: Vec<Tile>,
    pub instructions: Vec<Instruction>,
}

/// One `mma` form. The counts are registers per operand.
struct Mma {
    op: &'static str,
    /// The machine instruction that runs the form.
    instruction: &'static str,
    input: &'static str,
    shape: [usize; 3],
    a: usize,
    b: usize,
    sums: usize,
    /// The scale operands of a block-scaled form.
    scales: &'static str,
}

const fn mma(
    input: &'static str,
    shape: [usize; 3],
    (a, b): (usize, usize),
    instruction: &'static str,
    op: &'static str,
) -> Mma {
    Mma {
        op,
        instruction,
        input,
        shape,
        a,
        b,
        sums: 4,
        scales: "",
    }
}

const MXFP8: Mma = Mma {
    scales: ",{%s1},{%h1,%h2},{%s2},{%h3,%h4}",
    ..mma(
        "Mxfp8",
        [16, 8, 32],
        (4, 2),
        "QMMA.SF.16832.F32.E4M3.E4M3.E8 ",
        "mma.sync.aligned.kind::mxf8f6f4.block_scale.scale_vec::1X.m16n8k32.row.col.f32.e4m3.e4m3.f32.ue8m0",
    )
};

/// Volta's form. One thread holds eight sums.
const VOLTA: Mma = Mma {
    sums: 8,
    ..mma(
        "Fp16",
        [8, 8, 4],
        (2, 2),
        "HMMA.884.F32.F32.STEP0 ",
        "mma.sync.aligned.m8n8k4.row.col.f32.f16.f16.f32",
    )
};

/// For each input type, the largest form is first.
const MMA: [Mma; 7] = [
    mma(
        "Fp16",
        [16, 8, 16],
        (4, 2),
        "HMMA.16816.F32 ",
        "mma.sync.aligned.m16n8k16.row.col.f32.f16.f16.f32",
    ),
    mma(
        "Fp16",
        [16, 8, 8],
        (2, 1),
        "HMMA.1688.F32 ",
        "mma.sync.aligned.m16n8k8.row.col.f32.f16.f16.f32",
    ),
    VOLTA,
    mma(
        "Tf32",
        [16, 8, 8],
        (4, 2),
        "HMMA.1688.F32.TF32 ",
        "mma.sync.aligned.m16n8k8.row.col.f32.tf32.tf32.f32",
    ),
    mma(
        "Bf16",
        [16, 8, 16],
        (4, 2),
        "HMMA.16816.F32.BF16 ",
        "mma.sync.aligned.m16n8k16.row.col.f32.bf16.bf16.f32",
    ),
    mma(
        "Fp8",
        [16, 8, 32],
        (4, 2),
        "QMMA.16832.F32.E4M3.E4M3 ",
        "mma.sync.aligned.m16n8k32.row.col.f32.e4m3.e4m3.f32",
    ),
    MXFP8,
];

struct Ptxas {
    path: String,
    nvdisasm: String,
    /// The compiler release, as `13.5`.
    release: String,
    /// The newest PTX version it accepts, as `9.5`.
    ptx: String,
}

/// Asks for a version that does not exist. The error gives the newest one.
fn ptx_version(ptxas: &str) -> String {
    let folder = Folder::new();
    let source = folder.write("k.ptx", ".version 99.0\n.target sm_75\n");
    let error = tool::run(ptxas, &[&source, "-o", &folder.file("k.cubin")], "");
    let error = error.expect_err("ptxas accepts PTX 99.0");
    let version = error
        .split_once("current version is '")
        .and_then(|(_, v)| v.split_once('\''));
    let Some((version, _)) = version else {
        panic!("ptxas gives no PTX version: {error}");
    };
    version.to_string()
}

impl Ptxas {
    /// Opens the tools in one CUDA `bin` folder.
    fn new(folder: &str) -> Self {
        let path = format!("{folder}/ptxas");
        let text = tool::run(&path, &["--version"], "").expect("ptxas --version failed");
        let release = text
            .split_once("release ")
            .and_then(|(_, r)| r.split_once(','));
        let release = release.expect("ptxas gives no release").0.to_string();
        Self {
            ptx: ptx_version(&path),
            nvdisasm: format!("{folder}/nvdisasm"),
            path,
            release,
        }
    }

    /// Every chip in the help text, as `'sm_120a'`.
    fn chips(&self) -> Vec<String> {
        let text = tool::run(&self.path, &["--help"], "").expect("ptxas --help failed");
        let mut chips = Vec::new();
        for word in text.split('\'') {
            let digits = word.strip_prefix("sm_").unwrap_or_default();
            let whole = digits.chars().all(|c| c.is_ascii_alphanumeric());
            if !digits.is_empty() && whole && !chips.iter().any(|c| c == word) {
                chips.push(word.to_string());
            }
        }
        assert!(!chips.is_empty(), "ptxas lists no chips:\n{text}");
        chips
    }

    /// Compiles a kernel body. Returns the messages and the binary's folder.
    fn compile(&self, arch: &str, body: &str) -> Result<(String, Folder), String> {
        let folder = Folder::new();
        let source = format!(
            ".version {}\n.target {arch}\n.address_size 64\n.visible .entry k(.param .u64 o) {{\n{body}\nret;\n}}\n",
            self.ptx
        );
        let source = folder.write("k.ptx", &source);
        let chip = format!("-arch={arch}");
        let binary = folder.file("k.cubin");
        let text = tool::run(&self.path, &[&chip, "-v", &source, "-o", &binary], "")?;
        Ok((text, folder))
    }

    fn assembly(&self, arch: &str, body: &str) -> Result<String, String> {
        let (_, folder) = self.compile(arch, body)?;
        tool::run(&self.nvdisasm, &["-c", &folder.file("k.cubin")], "")
    }
}

/// Probes each chip with the first release that names it. `CUDA_BINS` lists
/// the `bin` folders, newest first.
pub fn probe() -> Facts<Chip> {
    let folders = tool::path("CUDA_BINS");
    let releases: Vec<Ptxas> = folders.split(':').map(Ptxas::new).collect();
    let mut work: Vec<(&Ptxas, String)> = Vec::new();
    for ptxas in &releases {
        for arch in ptxas.chips() {
            if !work.iter().any(|(_, a)| *a == arch) {
                work.push((ptxas, arch));
            }
        }
    }
    let mut chips = parallel(&work, |(ptxas, arch)| Chip {
        release: ptxas.release.clone(),
        group_bytes: group_bytes(ptxas, arch),
        registers: registers(ptxas, arch),
        tiles: MMA.iter().map(|m| tile(ptxas, arch, m)).collect(),
        instructions: OPS.iter().map(|p| instruction(ptxas, arch, p)).collect(),
        arch: arch.clone(),
    });
    drop_portable_limits(&mut chips);
    check_forms(chips.iter().flat_map(|c: &Chip| &c.tiles));
    check_ops(chips.iter().flat_map(|c: &Chip| &c.instructions));
    let names: Vec<_> = releases.iter().map(|r| r.release.as_str()).collect();
    Facts {
        toolchain: format!("CUDA {}", names.join(", ")),
        chips,
    }
}

/// Some releases give a chip-specific target, such as `sm_101a`, only the
/// portable limit of its plain target. That is not the limit of the chip.
fn drop_portable_limits(chips: &mut [Chip]) {
    let limit = |fact: &Fact<usize>| match fact {
        Fact::Known { value, .. } => Some(*value),
        _ => None,
    };
    let limits: Vec<_> = chips
        .iter()
        .map(|c| (c.arch.clone(), limit(&c.group_bytes)))
        .collect();
    for chip in chips {
        let Some(plain) = chip.arch.strip_suffix('a') else {
            continue;
        };
        let (Some(value), true) = (
            limit(&chip.group_bytes),
            limits.contains(&(plain.to_string(), limit(&chip.group_bytes))),
        ) else {
            continue;
        };
        chip.group_bytes = Fact::Undetermined {
            evidence: format!("{value} bytes, the same as {plain}"),
        };
    }
}

fn group_bytes(ptxas: &Ptxas, arch: &str) -> Fact<usize> {
    let compile = |bytes| {
        let body = format!(
            ".reg .b32 %r<4>; .reg .b64 %d<2>;
.shared .align 4 .b8 b[{bytes}];
ld.param.u64 %d1, [o];
mov.u32 %r1, b;
ld.shared.u32 %r2, [%r1+8];
st.shared.u32 [%r1+4], %r2;
ld.shared.u32 %r3, [%r1];
st.global.u32 [%d1], %r3;"
        );
        ptxas.compile(arch, &body).map(|_| ())
    };
    facts::group_bytes(compile, |error| {
        let (_, rest) = error.split_once(" bytes, 0x")?;
        usize::from_str_radix(rest.split_once(" max")?.0, 16).ok()
    })
}

/// Keeps too many values live, then reads how many registers hold them.
fn registers(ptxas: &Ptxas, arch: &str) -> Fact<usize> {
    let mut body = format!(".reg .f32 %f<{LIVE}>; .reg .b64 %d<2>;\nld.param.u64 %d1, [o];\n");
    for (op, store) in [("ld", false), ("st", true)] {
        for at in 0..LIVE {
            let (value, place) = (format!("%f{at}"), format!("[%d1+{}]", 4 * at));
            let (to, from) = if store {
                (place, value)
            } else {
                (value, place)
            };
            body.push_str(&format!("{op}.volatile.global.f32 {to}, {from};\n"));
        }
    }
    let text = match ptxas.compile(arch, &body) {
        Ok((text, _)) => text,
        Err(evidence) => return Fact::Undetermined { evidence },
    };
    let used = text.lines().find_map(|l| {
        let (_, rest) = l.split_once("Used ")?;
        rest.split_once(" registers")?.0.parse().ok()
    });
    match used {
        Some(value) if value < LIVE => Fact::Known {
            value,
            evidence: format!("{LIVE} live values: used {value} registers"),
        },
        _ => Fact::Undetermined { evidence: text },
    }
}

/// `{%a1,%a2}` for two registers named `a`.
fn operand(name: &str, count: usize) -> String {
    let names: Vec<_> = (1..=count).map(|n| format!("%{name}{n}")).collect();
    format!("{{{}}}", names.join(","))
}

fn tile(ptxas: &Ptxas, arch: &str, mma: &Mma) -> Tile {
    let (a, b, sums) = (
        operand("a", mma.a),
        operand("b", mma.b),
        operand("c", mma.sums),
    );
    let body = format!(
        ".reg .b16 %h<5>; .reg .b32 %a<5>; .reg .b32 %b<3>; .reg .b32 %s<3>; .reg .f32 %c<9>; .reg .b64 %d<2>;
ld.param.u64 %d1, [o];
{} {sums}, {a}, {b}, {sums}{};
st.global.f32 [%d1], %c1;",
        mma.op, mma.scales
    );
    Tile {
        op: mma.op.into(),
        input: mma.input.into(),
        shape: mma.shape,
        fact: facts::instruction(ptxas.assembly(arch, &body), &[mma.instruction], &REFUSALS),
    }
}

/// An operation, the machine instructions that do it and the PTX that asks.
struct Probe {
    op: &'static str,
    names: &'static [&'static str],
    body: &'static str,
}

const fn op(op: &'static str, names: &'static [&'static str], body: &'static str) -> Probe {
    Probe { op, names, body }
}

/// Loads the operands of each type.
const OPERANDS: &str = ".reg .b8 %b<5>; .reg .b16 %h<5>; .reg .b32 %r<5>; .reg .f32 %f<5>;
.reg .b64 %d<5>; .reg .f64 %e<5>;
.shared .align 16 .b8 s[64];
ld.param.u64 %d1, [o];
ld.global.u32 %r1, [%d1]; ld.global.u32 %r2, [%d1+4]; ld.global.u32 %r3, [%d1+8];
ld.global.b8 %b1, [%d1+12]; ld.global.b16 %h1, [%d1+14]; ld.global.b16 %h2, [%d1+16];
ld.global.f32 %f1, [%d1+20]; ld.global.f32 %f2, [%d1+24];
ld.global.u64 %d2, [%d1+32]; ld.global.f64 %e1, [%d1+40];
";

const OPS: [Probe; 32] = [
    op(
        "DotInt8",
        &["IDP.4A.S8.S8"],
        "dp4a.s32.s32 %r4, %r1, %r2, %r3; st.global.u32 [%d1], %r4;",
    ),
    op(
        "DotUint8",
        &["IDP.4A.U8.U8"],
        "dp4a.u32.u32 %r4, %r1, %r2, %r3; st.global.u32 [%d1], %r4;",
    ),
    op(
        "DotInt8Uint8",
        &["IDP.4A.S8.U8"],
        "dp4a.s32.u32 %r4, %r1, %r2, %r3; st.global.u32 [%d1], %r4;",
    ),
    op(
        "Fp8ToFp16",
        &["F2FP.F16.E4M3."],
        "cvt.rn.f16x2.e4m3x2 %r4, %h1; st.global.u32 [%d1], %r4;",
    ),
    op(
        "Fp32ToFp8",
        &["F2FP.SATFINITE.E4M3.F32."],
        "cvt.rn.satfinite.e4m3x2.f32 %h4, %f1, %f2; st.global.b16 [%d1], %h4;",
    ),
    op(
        "Fp4ToFp16",
        &["F2FP.F16.E2M1."],
        "cvt.rn.f16x2.e2m1x2 %r4, %b1; st.global.u32 [%d1], %r4;",
    ),
    op(
        "Fp32ToFp4",
        &["F2FP.SATFINITE.E2M1.F32."],
        "cvt.rn.satfinite.e2m1x2.f32 %b4, %f1, %f2; st.global.b8 [%d1], %b4;",
    ),
    op(
        "Fp32ToBf16",
        &["F2FP.BF16.PACK_AB", "F2FP.BF16.F32.PACK_AB"],
        "cvt.rn.bf16x2.f32 %r4, %f1, %f2; st.global.u32 [%d1], %r4;",
    ),
    op(
        "FmaFp32",
        &["FFMA"],
        "fma.rn.f32 %f4, %f1, %f2, %f1; st.global.f32 [%d1], %f4;",
    ),
    op(
        "FmaFp64",
        &["DFMA"],
        "fma.rn.f64 %e4, %e1, %e1, %e1; st.global.f64 [%d1], %e4;",
    ),
    op(
        "FmaFp16",
        &["HFMA2"],
        "fma.rn.f16 %h4, %h1, %h2, %h1; st.global.b16 [%d1], %h4;",
    ),
    op(
        "FmaFp16x2",
        &["HFMA2"],
        "fma.rn.f16x2 %r4, %r1, %r2, %r3; st.global.u32 [%d1], %r4;",
    ),
    op(
        "FmaBf16x2",
        &["HFMA2.BF16", "HFMA2.MMA.BF16"],
        "fma.rn.bf16x2 %r4, %r1, %r2, %r3; st.global.u32 [%d1], %r4;",
    ),
    op(
        "ReciprocalFp32",
        &["MUFU.RCP"],
        "rcp.approx.ftz.f32 %f4, %f1; st.global.f32 [%d1], %f4;",
    ),
    op(
        "SqrtFp32",
        &["MUFU.SQRT", "MUFU.RSQ"],
        "sqrt.approx.ftz.f32 %f4, %f1; st.global.f32 [%d1], %f4;",
    ),
    op(
        "Exp2Fp32",
        &["MUFU.EX2"],
        "ex2.approx.ftz.f32 %f4, %f1; st.global.f32 [%d1], %f4;",
    ),
    op(
        "Exp2Fp16",
        &["MUFU.EX2.F16"],
        "ex2.approx.f16 %h4, %h1; st.global.b16 [%d1], %h4;",
    ),
    op(
        "TanhFp32",
        &["MUFU.TANH"],
        "tanh.approx.f32 %f4, %f1; st.global.f32 [%d1], %f4;",
    ),
    op(
        "MulHighUint32",
        &["IMAD.HI.U32", "IMAD.WIDE.U32"],
        "mul.hi.u32 %r4, %r1, %r2; st.global.u32 [%d1], %r4;",
    ),
    op(
        "Popcount",
        &["POPC"],
        "popc.b32 %r4, %r1; st.global.u32 [%d1], %r4;",
    ),
    op(
        "Logic3",
        &["LOP3.LUT"],
        "lop3.b32 %r4, %r1, %r2, %r3, 0x96; st.global.u32 [%d1], %r4;",
    ),
    op(
        "AtomicAddFp32",
        &["ATOMG.E.ADD.F32", "ATOM.E.ADD.F32"],
        "atom.global.add.f32 %f4, [%d2], %f1; st.global.f32 [%d1], %f4;",
    ),
    op(
        "AtomicAddFp64",
        &["ATOMG.E.ADD.F64", "ATOM.E.ADD.F64"],
        "atom.global.add.f64 %e4, [%d2], %e1; st.global.f64 [%d1], %e4;",
    ),
    op(
        "AtomicAddFp16x2",
        &["ATOMG.E.ADD.F16x2", "ATOM.E.ADD.F16x2"],
        "atom.global.add.noftz.f16x2 %r4, [%d2], %r1; st.global.u32 [%d1], %r4;",
    ),
    op(
        "AtomicMaxUint64",
        &["ATOMG.E.MAX.64", "ATOM.E.MAX.U64"],
        "atom.global.max.u64 %d4, [%d2], %d2; st.global.u64 [%d1], %d4;",
    ),
    op(
        "AtomicSwap128",
        &["ATOMG.E.CAS.128"],
        ".reg .b128 %q<3>; mov.b128 %q1, {%d1, %d2}; atom.global.cas.b128 %q2, [%d2], %q1, %q1; mov.b128 {%d3, %d4}, %q2; st.global.u64 [%d1], %d4;",
    ),
    op(
        "ReduceInt32",
        &["REDUX.SUM"],
        "redux.sync.add.u32 %r4, %r1, 0xffffffff; st.global.u32 [%d1], %r4;",
    ),
    op(
        "ReduceFp32",
        &["CREDUX.MIN.F32"],
        "redux.sync.min.f32 %f4, %f1, 0xffffffff; st.global.f32 [%d1], %f4;",
    ),
    op(
        "AsyncCopy",
        &["LDGSTS"],
        "cp.async.cg.shared.global [s], [%d2], 16; cp.async.commit_group; cp.async.wait_group 0;",
    ),
    op(
        "BulkCopy",
        &["UBLKCP"],
        "cp.async.bulk.shared::cluster.global.mbarrier::complete_tx::bytes [s+16], [%d2], 16, [s];",
    ),
    op(
        "MessageBarrier",
        &["SYNCS.ARRIVE", "ATOMS.ARRIVE"],
        "mbarrier.arrive.shared.b64 %d4, [s]; st.global.u64 [%d1], %d4;",
    ),
    op(
        "DependentLaunch",
        &["PREEXIT"],
        "griddepcontrol.launch_dependents;",
    ),
];

fn instruction(ptxas: &Ptxas, arch: &str, probe: &Probe) -> Instruction {
    let asm = ptxas.assembly(arch, &format!("{OPERANDS}{}", probe.body));
    Instruction {
        op: probe.op.into(),
        fact: facts::instruction(asm, probe.names, &REFUSALS),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_portable_limit_is_not_a_chip_limit() {
        let chip = |arch: &str, value| Chip {
            arch: arch.into(),
            release: "12.9".into(),
            group_bytes: Fact::Known {
                value,
                evidence: String::new(),
            },
            registers: Fact::Undetermined {
                evidence: String::new(),
            },
            tiles: Vec::new(),
            instructions: Vec::new(),
        };
        let mut chips = [("sm_1", 48), ("sm_1a", 48), ("sm_2", 48), ("sm_2a", 99)]
            .map(|(arch, value)| chip(arch, value));
        drop_portable_limits(&mut chips);
        let known = |c: &Chip| matches!(c.group_bytes, Fact::Known { .. });
        assert_eq!(chips.each_ref().map(known), [true, false, true, true]);
    }
}
