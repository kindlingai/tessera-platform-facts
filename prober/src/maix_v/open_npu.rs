//! Probes through the compiler and the simulator of open-npu.

use npu_sim::exec::{ADDRESS_UNIT, Chip, Kernel, Memory};
use npu_tinyc::asm::write_axmodel;
use npu_tinyc::compile::Source;

const LOCK: &str = include_str!("../../../Cargo.lock");

/// Inputs and outputs of a product. One job has 128 outputs.
const INPUTS: usize = 256;
const OUTPUTS: usize = 128;

/// Zeros that come before the scales.
const ZEROS: usize = 512;

/// Microcode space for a kernel that only copies.
const PROGRAM_BYTES: usize = 4096;

/// Columns of a buffer of bytes.
const COLUMNS: usize = 64;

/// The error for a unit number that a core does not have.
const NO_UNIT: &str = "cannot run this job";

/// How the language writes a product, with the bytes of 1.0 in each type.
struct Form {
    input: (&'static str, &'static [u8]),
    weight: (&'static str, &'static [u8]),
    /// Weights that share a scale.
    group: usize,
    scale: &'static [u8],
    job: &'static str,
}

const FP32_ONE: &[u8] = &1f32.to_le_bytes();
const BF16_ONE: &[u8] = &[0x80, 0x3f];
const FP8_ONE: &[u8] = &[0x38];
const E8M0_ONE: &[u8] = &[127];
/// Each byte holds two values.
const FP4_ONES: &[u8] = &[0x22];
const INT4_ONES: &[u8] = &[0x11];

fn form(input: &str, weight: &str) -> Option<Form> {
    const BF16: (&str, &[u8]) = ("bf16", BF16_ONE);
    const FP8: (&str, &[u8]) = ("fp8", FP8_ONE);
    const FP4: (&str, &[u8]) = ("fp4", FP4_ONES);
    const INT4: (&str, &[u8]) = ("s4", INT4_ONES);
    const INT8: (&str, &[u8]) = ("s8", &[1]);
    let (input, weight, group, scale, job) = match (input, weight) {
        ("bf16", "bf16") => (BF16, BF16, INPUTS, FP32_ONE, "bf16"),
        ("bf16", "fp8_e4m3") => (BF16, FP8, 32, FP8_ONE, "fp8_g32_fp8"),
        ("bf16", "mxfp8_e4m3") => (BF16, FP8, 16, E8M0_ONE, "mxfp8"),
        ("bf16", "mxfp4") => (BF16, FP4, 32, E8M0_ONE, "mxfp4"),
        ("bf16", "nvfp4") => (BF16, FP4, 16, FP8_ONE, "nvfp4"),
        ("bf16", "int4") => (BF16, INT4, 128, FP8_ONE, "g128_fp8"),
        ("int8", "int4") => (INT8, INT4, 128, FP8_ONE, "s8_g128_fp8"),
        _ => return None,
    };
    Some(Form {
        input,
        weight,
        group,
        scale,
        job,
    })
}

pub fn version() -> String {
    let mut lines = LOCK.lines();
    lines
        .find(|l| *l == "name = \"open-npu-sim\"")
        .expect("the lock file has open-npu-sim");
    let version = lines.next().and_then(|l| l.strip_prefix("version = \""));
    let version = version.and_then(|l| l.strip_suffix('"'));
    version.expect("a version follows the name").to_string()
}

/// Compiles a kernel, runs it on `inputs` and gives its output `y`. The byte
/// offsets of the tensors stay 0.
fn run(source: &str, inputs: &[(&str, &[u8])]) -> Result<Vec<u8>, String> {
    let module = Source::parse(source)?.module(&[])?;
    let kernel = Kernel::from_axmodel(&write_axmodel(&module)?)?;
    let mut memory = Memory::new();
    let mut arguments = Vec::new();
    let mut result = None;
    for region in kernel.inputs().iter().chain(kernel.outputs()) {
        let (address, _) = memory.alloc(region.bytes, ADDRESS_UNIT, false)?;
        arguments.push(address);
        if let Some((_, data)) = inputs.iter().find(|(name, _)| *name == region.name) {
            memory.write(address, data)?;
        }
        if region.name == "y" {
            result = Some((address, vec![0; region.bytes as usize]));
        }
    }
    Chip::default().run(&kernel, &arguments, &mut memory)?;
    let (address, mut bytes) = result.ok_or("the kernel has no output y")?;
    memory.read(address, &mut bytes)?;
    Ok(bytes)
}

/// Multiplies ones. None if the language has no such product.
pub fn product(input: &str, weight: &str) -> Option<Result<String, String>> {
    let form = form(input, weight)?;
    let scales = OUTPUTS * INPUTS / form.group * form.scale.len();
    let params = ZEROS + scales;
    let source = format!(
        "kernel product
input x {}[1, {INPUTS}]
input w {}[{OUTPUTS}, {INPUTS}]
input p u8[{params}]
output y fp32[1, {OUTPUTS}]
segment {{
    a = load x
    b = load w
    c = load p
    buffer r fp32[1, {OUTPUTS}]
    r[:] = conv.{}(a, b, c)
    y[:] = store r
}}
",
        form.input.0, form.weight.0, form.job
    );
    let weight_bytes = match form.weight.0 {
        "fp4" | "s4" => OUTPUTS * INPUTS / 2,
        _ => OUTPUTS * INPUTS * form.weight.1.len(),
    };
    let fill = |one: &[u8], bytes: usize| one.repeat(bytes / one.len());
    let mut zeros_and_scales = vec![0; ZEROS];
    zeros_and_scales.extend(fill(form.scale, scales));
    let x = form.input.1.repeat(INPUTS);
    let w = fill(form.weight.1, weight_bytes);
    let inputs = [("x", &x[..]), ("w", &w[..]), ("p", &zeros_and_scales[..])];
    Some(run(&source, &inputs).and_then(|bytes| {
        let (values, _) = bytes.as_chunks::<4>();
        match values
            .iter()
            .all(|v| f32::from_le_bytes(*v) == INPUTS as f32)
        {
            true => Ok(format!("conv.{} gives {INPUTS}", form.job)),
            false => Err(format!("conv.{} gives a wrong result", form.job)),
        }
    }))
}

/// Copies a buffer of `bytes` bytes.
pub fn buffer(bytes: usize) -> Result<(), String> {
    let rows = bytes / COLUMNS;
    let source = format!(
        "kernel copy
program_bytes {PROGRAM_BYTES}
input x u8[{rows}, {COLUMNS}]
output y u8[{rows}, {COLUMNS}]
segment {{
    a = load x
    y[:] = store a
}}
"
    );
    let ones = vec![1; bytes];
    match run(&source, &[("x", &ones)])? == ones {
        true => Ok(()),
        false => Err("the copy is wrong".into()),
    }
}

/// A job for each kind of unit. `{unit}` is the unit that runs it.
const JOBS: [(&str, &str); 4] = [
    (
        "CONV",
        "input w bf16[128, 128]
input p u8[1024]
output y fp32[128, 128]
segment {
    a = load x
    b = load w
    c = load p
    buffer r fp32[128, 128]
    r[:] = conv.bf16(a, b, c) on conv[{unit}]
    y[:] = store r
}",
    ),
    (
        "TENG",
        "output y bf16[128, 128]
segment {
    a = load x
    r = teng.add(a, a) on teng[{unit}]
    y[:] = store r
}",
    ),
    (
        "SDMA",
        "output y bf16[128, 128]
segment {
    a = load x on sdma[{unit}]
    y[:] = store a
}",
    ),
    (
        "DAU",
        "input w fp8[128, 32]
output y fp8[32, 128]
segment {
    a = load w
    buffer r fp8[32, 128]
    r[:] = dau.transpose(a) on dau[{unit}]
    y[:] = store r
}",
    ),
];

/// The units of one core that the compiler gives a job.
pub fn units() -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    for (kind, job) in JOBS {
        for unit in 0.. {
            let job = job.replace("{unit}", &unit.to_string());
            let source = format!("kernel unit\ninput x bf16[128, 128]\n{job}\n");
            match Source::parse(&source).and_then(|s| s.module(&[])) {
                Ok(_) => names.push(format!("{kind}{unit}")),
                Err(e) if unit > 0 && e.contains(NO_UNIT) => break,
                Err(e) => return Err(format!("{kind}{unit}: {e}")),
            }
        }
    }
    Ok(names)
}
