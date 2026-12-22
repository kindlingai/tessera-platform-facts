//! Probes for Apple chips, through the Metal compiler.
//!
//! The toolchain has no disassembler for these chips. A probe shows whether
//! the compiler accepts a kernel, and the size of the machine code.

use crate::facts::{Fact, Facts, Instruction, check_ops};
use crate::tool::{self, Folder, parallel};
use serde::{Deserialize, Serialize};

/// The errors for a name that is not a target.
const NOT_TARGETS: [&str; 3] = [
    "invalid architecture",
    "No available translator for",
    "Architectures not supported for deployment target",
];

/// The errors for an operation that the chip does not have.
const REFUSALS: [&str; 1] = ["Unsupported float atomic operation for given target"];

/// The errors for a kernel with too much group memory.
const TOO_LARGE: [&str; 2] = [
    "cannot emit pipeline",
    "Too many resources of type 'Local Memory'",
];

/// More group memory than any chip has.
const TOO_MUCH_GROUP: usize = 1 << 17;

/// Metal allocates group memory in multiples of this.
const GROUP_STEP: usize = 16;

/// The first chip generation that Metal names, and the names in each one.
const FIRST_GENERATION: usize = 11;
const VARIANTS: [&str; 6] = ["p", "g", "s", "c", "d", "m"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Chip {
    pub arch: String,
    pub group_bytes: Fact<usize>,
    /// The machine code bytes of one kernel for each operation.
    pub kernels: Vec<Instruction<usize>>,
}

struct Kernel {
    op: &'static str,
    /// The type of the first buffer.
    buffer: &'static str,
    body: &'static str,
}

const fn kernel(op: &'static str, buffer: &'static str, body: &'static str) -> Kernel {
    Kernel { op, buffer, body }
}

const KERNELS: [Kernel; 12] = [
    kernel(
        "MatrixFp32",
        "float",
        "simdgroup_float8x8 a, b; simdgroup_load(a, p); simdgroup_load(b, p + 64); simdgroup_store(a * b, p);",
    ),
    kernel(
        "MatrixFp16",
        "half",
        "simdgroup_half8x8 a, b; simdgroup_load(a, p); simdgroup_load(b, p + 64); simdgroup_store(a * b, p);",
    ),
    kernel(
        "MatrixBf16",
        "bfloat",
        "simdgroup_bfloat8x8 a, b; simdgroup_load(a, p); simdgroup_load(b, p + 64); simdgroup_store(a * b, p);",
    ),
    kernel("MatrixTensorFp16", "half", TENSOR),
    kernel("Fp32ToBf16", "bfloat", "p[i] = bfloat(f[i]);"),
    kernel(
        "AtomicAddFp32",
        "atomic_float",
        "atomic_fetch_add_explicit(p + i, f[i], memory_order_relaxed);",
    ),
    kernel(
        "AtomicMaxUint64",
        "atomic_ulong",
        "atomic_max_explicit(p + i, ulong(f[i]), memory_order_relaxed);",
    ),
    kernel("Popcount", "uint", "p[i] = popcount(p[i]);"),
    kernel("MulInt64", "long", "p[i] = p[i] * p[i + 1];"),
    kernel("ReduceFp32", "float", "p[i] = simd_min(p[i]);"),
    kernel("ReduceInt32", "int", "p[i] = simd_sum(p[i]);"),
    kernel(
        "LaneShuffle",
        "float",
        "p[i] = simd_shuffle(p[i], ushort(f[i]));",
    ),
];

const TENSOR: &str = "using namespace mpp::tensor_ops;
    constexpr auto shape = matmul2d_descriptor(16, 16, 16, false, false, false);
    matmul2d<shape, execution_simdgroups<1>> multiply;
    using extents = dextents<int32_t, 2>;
    tensor<device half, extents, tensor_inline> a(p, extents(16, 16));
    tensor<device half, extents, tensor_inline> b(p + 256, extents(16, 16));
    tensor<device float, extents, tensor_inline> c(f, extents(16, 16));
    multiply.run(a, b, c);";

fn source(buffer: &str, body: &str) -> String {
    format!(
        "#include <metal_stdlib>
#include <metal_tensor>
#include <MetalPerformancePrimitives/MetalPerformancePrimitives.h>
using namespace metal;
kernel void k(device {buffer} *p [[buffer(0)]], device float *f [[buffer(1)]],
              uint i [[thread_position_in_grid]]) {{
    {body}
}}
"
    )
}

/// One kernel in the form that is common to all chips.
struct Library {
    folder: Folder,
    script: String,
    path: String,
}

impl Library {
    fn new(source: &str) -> Self {
        let folder = Folder::new();
        let input = folder.write("k.metal", source);
        let path = folder.file("k.metallib");
        let args = ["metal", "-std=metal4.0", &input, "-o", &path];
        tool::run("xcrun", &args, "").unwrap_or_else(|e| panic!("{source}: {e}"));
        let script = serde_json::json!({
            "version": { "major": 2, "minor": 6, "sub_minor": 0 },
            "libraries": { "paths": [{ "label": "l", "path": path }] },
            "pipelines": { "compute_pipelines": [{ "compute_function": "alias:l#k" }] },
        });
        let script = folder.write("k.mtlp-json", &script.to_string());
        Self {
            folder,
            script,
            path,
        }
    }

    /// Compiles for one chip. Returns the machine code bytes.
    fn translate(&self, arch: &str) -> Result<usize, String> {
        let output = self.folder.file(arch);
        let args = [
            "metal-tt",
            "-arch",
            arch,
            &self.path,
            &self.script,
            "-o",
            &output,
        ];
        tool::output("xcrun", &args, "").map_err(|e| reason(&e))?;
        let object = tool::run("xcrun", &["metal-readobj", "--all", &output], "");
        let object = object.unwrap_or_else(|e| panic!("{arch}: {e}"));
        Ok(code_bytes(&object).unwrap_or_else(|| panic!("{arch}: no code size in {object}")))
    }
}

/// The known reason, without the file paths before it. The compiler also gives
/// a general error after a refusal, so refusals come first.
fn reason(error: &str) -> String {
    for known in [&REFUSALS[..], &NOT_TARGETS, &TOO_LARGE].concat() {
        if let Some(at) = error.find(known) {
            let line = error[at..].lines().next().expect("the text has a line");
            return line.trim().to_string();
        }
    }
    error.trim().to_string()
}

/// The size of the section that holds the machine code.
fn code_bytes(object: &str) -> Option<usize> {
    let (_, section) = object.split_once("Name: __compute")?;
    let (_, size) = section.split_once("Size: 0x")?;
    usize::from_str_radix(size.split_whitespace().next()?, 16).ok()
}

fn is_target(library: &Library, arch: &str) -> bool {
    match library.translate(arch) {
        Ok(_) => true,
        Err(e) if NOT_TARGETS.iter().any(|n| e.contains(n)) => false,
        Err(e) => panic!("{arch}: {e}"),
    }
}

/// Every chip name that the compiler accepts. The tools do not list them.
fn targets() -> Vec<String> {
    let library = Library::new(&source("float", "p[i] = f[i];"));
    let mut found = Vec::new();
    for generation in FIRST_GENERATION..100 {
        let names = VARIANTS.map(|v| format!("applegpu_g{generation}{v}"));
        let accepted = parallel(&names, |arch| is_target(&library, arch));
        if !found.is_empty() && !accepted.contains(&true) {
            break;
        }
        let pairs = names.into_iter().zip(accepted);
        found.extend(pairs.filter(|(_, yes)| *yes).map(|(name, _)| name));
    }
    assert!(!found.is_empty(), "the compiler accepts no chip name");
    found
}

fn kernel_fact(library: &Library, arch: &str) -> Fact<usize> {
    match library.translate(arch) {
        Ok(value) => Fact::Known {
            value,
            evidence: "compiles".into(),
        },
        Err(evidence) if REFUSALS.iter().any(|r| evidence.contains(r)) => {
            Fact::Unsupported { evidence }
        }
        Err(evidence) => Fact::Undetermined { evidence },
    }
}

/// Finds the limit by bisection. The error does not give it.
fn group_bytes(arch: &str) -> Fact<usize> {
    let refusal = |bytes: usize| {
        let body = format!(
            "threadgroup uchar t[{bytes}]; t[uint(f[i])] = 1;
    threadgroup_barrier(mem_flags::mem_threadgroup); p[i] = t[uint(f[i + 1])];"
        );
        let result = Library::new(&source("float", &body)).translate(arch);
        let error = result.err()?;
        let expected = TOO_LARGE.iter().any(|t| error.contains(t));
        assert!(expected, "{arch}: {bytes} bytes: {error}");
        Some(error)
    };
    let (mut fits, mut fails) = (0, TOO_MUCH_GROUP / GROUP_STEP);
    let Some(mut evidence) = refusal(TOO_MUCH_GROUP) else {
        return Fact::Undetermined {
            evidence: format!("the compiler accepts {TOO_MUCH_GROUP} bytes"),
        };
    };
    while fails - fits > 1 {
        let middle = (fits + fails) / 2;
        match refusal(middle * GROUP_STEP) {
            None => fits = middle,
            Some(error) => (fails, evidence) = (middle, error),
        }
    }
    Fact::Known {
        value: fits * GROUP_STEP,
        evidence: format!("{} bytes: {evidence}", fails * GROUP_STEP),
    }
}

fn toolchain() -> String {
    let text = tool::run("xcrun", &["metal", "--version"], "");
    let text = text.unwrap_or_else(|e| panic!("xcrun metal: {e}"));
    let (_, version) = text
        .split_once("Apple metal version ")
        .unwrap_or_else(|| panic!("no version in {text}"));
    let version = version.split_whitespace().next().expect("a version");
    format!("metal {version}")
}

pub fn probe() -> Facts<Chip> {
    let archs = targets();
    let libraries = parallel(&KERNELS, |k| Library::new(&source(k.buffer, k.body)));
    let chips = parallel(&archs, |arch| Chip {
        arch: arch.clone(),
        group_bytes: group_bytes(arch),
        kernels: KERNELS
            .iter()
            .zip(&libraries)
            .map(|(kernel, library)| Instruction {
                op: kernel.op.into(),
                fact: kernel_fact(library, arch),
            })
            .collect(),
    });
    check_ops(chips.iter().flat_map(|c| &c.kernels));
    Facts {
        toolchain: toolchain(),
        chips,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_comes_before_the_general_error() {
        let refusal = REFUSALS[0];
        let error = format!("nt: error: plugin '/x' cannot emit pipeline\nnt: note: {refusal}.\n");
        assert_eq!(reason(&error), format!("{refusal}."));
    }

    #[test]
    fn the_code_size_is_from_the_compute_section() {
        let object = "Name: __reflection (5F)\n Size: 0x1D0\n Name: __compute (5F)\n Size: 0x5F0\n";
        assert_eq!(code_bytes(object), Some(0x5f0));
        assert_eq!(code_bytes("Name: __reflection"), None);
    }
}
