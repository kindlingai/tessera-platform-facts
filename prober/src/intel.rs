//! Probes for Intel chips, through ocloc.

use crate::facts::{self, Fact, Facts, Instruction, Tile, check_forms, check_ops};
use crate::tool::{self, Folder, parallel};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// The errors that name a missing feature.
const REFUSALS: [&str; 2] = [
    "unsupported on this platform",
    "use of undeclared identifier",
];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Registers {
    pub count: usize,
    pub threads: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mode {
    pub lanes: usize,
    pub tiles: Vec<Tile>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Chip {
    /// The hardware version, as `20.2.0`.
    pub ip: String,
    pub names: Vec<String>,
    pub device_ids: Vec<u32>,
    pub group_bytes: Fact<usize>,
    pub registers: Fact<Registers>,
    pub large_registers: Fact<Registers>,
    pub modes: Vec<Mode>,
    pub instructions: Vec<Instruction>,
}

/// One matrix builtin. Eight rows, one column per lane.
struct Mad {
    builtin: &'static str,
    input: &'static str,
    depth: usize,
    lanes: usize,
    /// The types of the first and second operands.
    types: [&'static str; 2],
}

const fn mad(
    lanes: usize,
    input: &'static str,
    depth: usize,
    types: [&'static str; 2],
    builtin: &'static str,
) -> Mad {
    Mad {
        builtin,
        input,
        depth,
        lanes,
        types,
    }
}

const MAD: [Mad; 5] = [
    mad(
        8,
        "Fp16",
        16,
        ["int8", "int8"],
        "intel_sub_group_f16_f16_matrix_mad_k16",
    ),
    mad(
        8,
        "Bf16",
        16,
        ["int8", "int8"],
        "intel_sub_group_bf16_bf16_matrix_mad_k16",
    ),
    mad(
        16,
        "Fp16",
        16,
        ["short8", "int8"],
        "intel_sub_group_f16_f16_matrix_mad_k16",
    ),
    mad(
        16,
        "Bf16",
        16,
        ["short8", "int8"],
        "intel_sub_group_bf16_bf16_matrix_mad_k16",
    ),
    mad(
        16,
        "Tf32",
        8,
        ["float4", "float8"],
        "intel_sub_group_tf32_tf32_matrix_mad_k8",
    ),
];

struct Ocloc {
    path: String,
}

/// A chip as `ocloc query SUPPORTED_DEVICES` lists it.
#[derive(Debug, PartialEq)]
struct Device {
    ip: u32,
    names: Vec<String>,
    ids: Vec<u32>,
}

impl Ocloc {
    /// Runs a query, which writes its answer to a file.
    fn query(&self, what: &[&str]) -> String {
        let folder = Folder::new();
        let mut command = std::process::Command::new(&self.path);
        let output = command
            .arg("query")
            .args(what)
            .current_dir(folder.path())
            .output();
        let output = output.unwrap_or_else(|e| panic!("cannot run {}: {e}", self.path));
        let files = read_all(folder.path());
        assert!(
            files.len() == 1,
            "ocloc query {what:?} wrote {} files: {output:?}",
            files.len()
        );
        let text = String::from_utf8_lossy(&files[0]);
        text.trim_end_matches('\0').trim().to_string()
    }

    /// Compiles for one chip. Returns the binary and its folder.
    fn compile(&self, ip: &str, options: &str, source: &str) -> Result<(Vec<u8>, Folder), String> {
        let folder = Folder::new();
        let source = folder.write("k.cl", source);
        let out = folder.file("out");
        let mut args = vec!["compile", "-file", &source, "-device", ip, "-out_dir", &out];
        if !options.is_empty() {
            args.extend_from_slice(&["-options", options]);
        }
        tool::run(&self.path, &args, "")?;
        let elf = |f: &Vec<u8>| f.starts_with(b"\x7fELF");
        match read_all(Path::new(&out)).into_iter().find(elf) {
            Some(binary) => Ok((binary, folder)),
            None => Err("ocloc wrote no ELF file".into()),
        }
    }

    fn assembly(&self, ip: &str, options: &str, source: &str) -> Result<String, String> {
        let (binary, folder) = self.compile(ip, options, source)?;
        let (file, dump) = (folder.file("k.bin"), folder.file("dump"));
        std::fs::write(&file, binary).unwrap_or_else(|e| panic!("{file}: {e}"));
        tool::run(
            &self.path,
            &["disasm", "-file", &file, "-device", ip, "-dump", &dump],
            "",
        )?;
        let mut text = String::new();
        for entry in entries(Path::new(&dump)) {
            if entry.extension().is_some_and(|e| e == "asm") {
                text.push_str(&String::from_utf8_lossy(&read(&entry)));
            }
        }
        match text.is_empty() {
            true => Err("ocloc disasm wrote no .asm file".into()),
            false => Ok(text),
        }
    }
}

fn entries(folder: &Path) -> Vec<std::path::PathBuf> {
    let list = std::fs::read_dir(folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    let mut paths: Vec<_> = list
        .map(|e| e.expect("the folder is readable").path())
        .collect();
    paths.sort();
    paths
}

fn read(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn read_all(folder: &Path) -> Vec<Vec<u8>> {
    entries(folder).iter().map(|p| read(p)).collect()
}

fn hex(text: &str) -> u32 {
    let digits = text.trim().strip_prefix("0x");
    let value = digits.and_then(|d| u32::from_str_radix(d, 16).ok());
    value.unwrap_or_else(|| panic!("not a hexadecimal number: {text}"))
}

fn device(devices: &mut [Device], ip: u32) -> &mut Device {
    let found = devices.iter_mut().find(|d| d.ip == ip);
    found.unwrap_or_else(|| panic!("{ip:#x} is not in device_ip_versions"))
}

/// Reads the device list. Later sections describe older ocloc versions.
fn devices(text: &str) -> Vec<Device> {
    let mut devices: Vec<Device> = Vec::new();
    let mut section = "";
    let mut ip = 0;
    for line in text.lines().skip(1) {
        if !line.starts_with(' ') {
            break;
        }
        let Some((key, value)) = line.trim().trim_start_matches("- ").split_once(':') else {
            if section == "device_ip_versions" {
                devices.push(Device {
                    ip: hex(line.trim().trim_start_matches("- ")),
                    names: Vec::new(),
                    ids: Vec::new(),
                });
            }
            continue;
        };
        if value.is_empty() {
            section = key;
            continue;
        }
        match (section, key) {
            ("ip_to_dev_rev_id", "ip") => ip = hex(value),
            ("ip_to_dev_rev_id", "device_id") => device(&mut devices, ip).ids.push(hex(value)),
            ("acronym", name) => device(&mut devices, hex(value))
                .names
                .push(name.to_string()),
            _ => {}
        }
    }
    devices
}

/// The dotted form of a packed hardware version.
fn dotted(ip: u32) -> String {
    format!("{}.{}.{}", ip >> 22, (ip >> 14) & 0xff, ip & 0x3f)
}

pub fn probe() -> Facts<Chip> {
    let ocloc = Ocloc {
        path: tool::path("OCLOC"),
    };
    let devices = devices(&ocloc.query(&["SUPPORTED_DEVICES", "-concat"]));
    assert!(!devices.is_empty(), "ocloc lists no chips");
    let chips = parallel(&devices, |device| chip(&ocloc, device));
    let modes = chips.iter().flat_map(|c: &Chip| &c.modes);
    check_forms(modes.flat_map(|m| &m.tiles));
    check_ops(chips.iter().flat_map(|c: &Chip| &c.instructions));
    Facts {
        toolchain: format!("ocloc {}", ocloc.query(&["OCL_DRIVER_VERSION"])),
        chips,
    }
}

fn chip(ocloc: &Ocloc, device: &Device) -> Chip {
    let ip = dotted(device.ip);
    let mut modes = Vec::new();
    for lanes in [8, 16, 32] {
        let source = format!(
            "__attribute__((intel_reqd_sub_group_size({lanes})))
kernel void k(global int *o) {{ o[get_global_id(0)] = get_sub_group_size(); }}"
        );
        match ocloc.compile(&ip, "", &source) {
            Ok(_) => {}
            Err(error) if error.contains(REFUSALS[0]) => continue,
            Err(error) => panic!("{ip}: {lanes} lanes: {error}"),
        }
        let mads = MAD.iter().filter(|m| m.lanes == lanes);
        modes.push(Mode {
            lanes,
            tiles: mads.map(|m| tile(ocloc, &ip, m)).collect(),
        });
    }
    Chip {
        names: device.names.clone(),
        device_ids: device.ids.clone(),
        group_bytes: group_bytes(ocloc, &ip),
        registers: registers(ocloc, &ip, ""),
        large_registers: registers(ocloc, &ip, "-cl-intel-256-GRF-per-thread"),
        modes,
        instructions: OPS.iter().map(|p| instruction(ocloc, &ip, p)).collect(),
        ip,
    }
}

fn group_bytes(ocloc: &Ocloc, ip: &str) -> Fact<usize> {
    let compile = |bytes| {
        let source = format!(
            "kernel void k(global int *o, int i) {{
    local char b[{bytes}];
    b[i] = i;
    barrier(CLK_LOCAL_MEM_FENCE);
    *o = b[i + 1];
}}"
        );
        ocloc.compile(ip, "", &source).map(|_| ())
    };
    // No limit message is known, because no chip refuses the size.
    facts::group_bytes(compile, |_| None)
}

/// The number after `key` in the kernel metadata.
fn metadata(binary: &[u8], key: &str) -> Option<usize> {
    let text = String::from_utf8_lossy(binary);
    let rest = text.split_once(key)?.1.trim_start_matches([':', ' ']);
    let end = rest.find(|c: char| !c.is_ascii_digit())?;
    rest[..end].parse().ok()
}

fn registers(ocloc: &Ocloc, ip: &str, options: &str) -> Fact<Registers> {
    let binary = match ocloc.compile(ip, options, "kernel void k(global int *o) { *o = 1; }") {
        Ok((binary, _)) => binary,
        Err(evidence) => return Fact::Undetermined { evidence },
    };
    let read = |key| metadata(&binary, key);
    match (read("grf_count"), read("eu_thread_count")) {
        (Some(count), Some(threads)) => Fact::Known {
            value: Registers { count, threads },
            evidence: format!("grf_count: {count}, eu_thread_count: {threads}"),
        },
        found => Fact::Undetermined {
            evidence: format!("grf_count and eu_thread_count read as {found:?}"),
        },
    }
}

fn tile(ocloc: &Ocloc, ip: &str, mad: &Mad) -> Tile {
    let [a, b] = mad.types;
    let source = format!(
        "__attribute__((intel_reqd_sub_group_size({})))
kernel void k(global float8 *o, global {a} *a, global {b} *b) {{
    int i = get_global_id(0);
    o[i] = {}(a[i], b[i], o[i]);
}}",
        mad.lanes, mad.builtin
    );
    Tile {
        op: mad.builtin.into(),
        input: mad.input.into(),
        shape: [8, mad.lanes, mad.depth],
        fact: facts::instruction(ocloc.assembly(ip, "", &source), &["dpas"], &REFUSALS),
    }
}

/// An operation, the machine instructions that do it and the kernel that asks.
struct Probe {
    op: &'static str,
    /// A memory instruction is named by the comment of the disassembler.
    names: &'static [&'static str],
    parameters: &'static str,
    body: &'static str,
}

const fn op(
    op: &'static str,
    names: &'static [&'static str],
    parameters: &'static str,
    body: &'static str,
) -> Probe {
    Probe {
        op,
        names,
        parameters,
        body,
    }
}

const EXTENSIONS: &str = "#pragma OPENCL EXTENSION cl_khr_fp16 : enable
#pragma OPENCL EXTENSION cl_khr_fp64 : enable
#pragma OPENCL EXTENSION cl_khr_int64_base_atomics : enable
#pragma OPENCL EXTENSION cl_khr_int64_extended_atomics : enable
";

const OPS: [Probe; 16] = [
    op(
        "DotInt8",
        &["dp4a"],
        "global int *o, uint a, uint b",
        "*o = dot_4x8packed_ss_int(a, b);",
    ),
    op(
        "DotUint8",
        &["dp4a"],
        "global uint *o, uint a, uint b",
        "*o = dot_4x8packed_uu_uint(a, b);",
    ),
    op(
        "DotInt8Uint8",
        &["dp4a"],
        "global int *o, uint a, uint b",
        "*o = dot_4x8packed_su_int(a, b);",
    ),
    op(
        "Fp32ToBf16",
        &[":bf "],
        "global ushort *o, float a",
        "*o = intel_convert_bfloat16_as_ushort(a);",
    ),
    op(
        "FmaFp32",
        &["mad "],
        "global float *o, float a",
        "*o = fma(a, *o, a);",
    ),
    op(
        "FmaFp64",
        &["mad "],
        "global double *o, double a",
        "*o = fma(a, *o, a);",
    ),
    op(
        "FmaFp16",
        &["mad "],
        "global half *o, half a",
        "*o = fma(a, *o, a);",
    ),
    op(
        "ReciprocalFp32",
        &["math.inv"],
        "global float *o",
        "*o = native_recip(*o);",
    ),
    op(
        "SqrtFp32",
        &["math.sqt"],
        "global float *o",
        "*o = native_sqrt(*o);",
    ),
    op(
        "Exp2Fp32",
        &["math.exp"],
        "global float *o",
        "*o = native_exp2(*o);",
    ),
    op(
        "Popcount",
        &["cbit"],
        "global uint *o",
        "*o = popcount(*o);",
    ),
    op(
        "Logic3",
        &["bfn"],
        "global uint *o, uint a, uint b",
        "*o = (*o & a) ^ ~(*o | b);",
    ),
    op(
        "AtomicAddFp32",
        &["atomic_fadd.ugm.d32", "float atomic add"],
        "volatile global atomic_float *o, float a",
        "atomic_fetch_add_explicit(o, a, memory_order_relaxed);",
    ),
    op(
        "AtomicAddFp64",
        &["atomic_fadd.ugm.d64"],
        "volatile global atomic_double *o, double a",
        "atomic_fetch_add_explicit(o, a, memory_order_relaxed);",
    ),
    op(
        "AtomicMinFp32",
        &["atomic_fmin.ugm.d32", "float atomic min"],
        "volatile global atomic_float *o, float a",
        "atomic_fetch_min_explicit(o, a, memory_order_relaxed);",
    ),
    op(
        "AtomicMaxUint64",
        &["atomic_umax.ugm.d64", "atomic int64 unsigned-integer max"],
        "volatile global ulong *o, ulong a",
        "atom_max(o, a);",
    ),
];

/// The errors that name a type or instruction the chip does not have.
const MISSING: [&str; 3] = [
    "conversion instruction not supported",
    "requires cl_khr_fp64",
    "unknown type name 'atomic_double'",
];

fn instruction(ocloc: &Ocloc, ip: &str, probe: &Probe) -> Instruction {
    let source = format!(
        "{EXTENSIONS}kernel void k({}) {{ {} }}",
        probe.parameters, probe.body
    );
    let asm = ocloc.assembly(ip, "-cl-std=CL3.0", &source);
    Instruction {
        op: probe.op.into(),
        fact: facts::instruction(asm, probe.names, &MISSING),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_device_list_groups_ids_by_version() {
        let text = "ocloc:
  device_ip_versions:
    - 0x5004000
    - 0x5008000
  ip_to_dev_rev_id:
    - ip: 0x5008000
      revision_id: 0
      device_id: 0xe222
    - ip: 0x5008000
      revision_id: 0
      device_id: 0xe223
  acronym:
    bmg-g31: 0x5008000
  family_groups:
    xe2: [0x5004000, 0x5008000]
ocloc_old:
  acronym:
    skl: 0x2400009";
        let found = devices(text);
        assert_eq!(found.len(), 2);
        assert_eq!(found[1].ids, [0xe222, 0xe223]);
        assert_eq!(found[1].names, ["bmg-g31"]);
        assert_eq!(dotted(found[1].ip), "20.2.0");
    }
}
