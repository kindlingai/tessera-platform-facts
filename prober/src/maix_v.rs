//! Probes for Maix-V chips through three toolchains: axnn, OpenMaix-V and
//! open-npu. Each one compiles the kernels and runs them in its simulator.

mod open_npu;

use crate::facts::{self, Fact, Facts};
use crate::tool::{self, Folder, parallel};
use serde::{Deserialize, Serialize};

/// AXDSL kernels are Python functions.
const AXNN: &str = include_str!("maix_v/axnn.py");

/// Graphs for the compiler and the simulator of OpenMaix-V.
const OPENMAIX: &str = include_str!("maix_v/openmaix.py");

/// The name of the chip in open-npu.
const CHIP: &str = "maix2027";

/// The names of a unit start with its kind.
const KINDS: [&str; 4] = ["CONV", "TENG", "SDMA", "DAU"];

/// The matmul errors that name an input the chip does not accept.
const REFUSALS: [&str; 2] = ["op: AxMatMul, <DataType", "only supports float x"];

/// A buffer is a whole number of these bytes.
const STEP: usize = 64;

/// Rows and columns for a matmul that needs one unit.
const SMALL: &str = "64";

/// Rows and columns for a kernel that uses all units of a kind.
const LARGE: &str = "512";

const INPUTS: [&str; 8] = [
    "fp32", "bf16", "fp16", "fp8_e4m3", "fp8_e5m2", "int16", "int8", "uint8",
];

const WEIGHTS: [&str; 10] = [
    "bf16",
    "fp16",
    "fp8_e4m3",
    "fp8_e5m2",
    "mxfp8_e4m3",
    "mxfp4",
    "nvfp4",
    "int8",
    "uint8",
    "int4",
];

/// The hardware units of one core.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Units {
    pub conv: usize,
    pub teng: usize,
    pub sdma: usize,
    pub dau: usize,
}

/// One pair of matmul types.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Product {
    pub input: String,
    pub weight: String,
    pub fact: Fact<()>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Chip {
    pub name: String,
    pub buffer_bytes: Fact<usize>,
    pub units: Fact<Units>,
    pub products: Vec<Product>,
}

/// Runs one AXDSL kernel. The result names the units that it used.
fn axnn(args: &[&str]) -> Result<String, String> {
    script("AXNN_PYTHON", AXNN, args)
}

/// Runs one probe of OpenMaix-V.
fn openmaix(args: &[&str]) -> Result<String, String> {
    let folder = tool::path("OPENMAIX");
    let mut all = vec![folder.as_str()];
    all.extend(args);
    script("OPENMAIX_PYTHON", OPENMAIX, &all)
}

fn script(python: &str, text: &str, args: &[&str]) -> Result<String, String> {
    let folder = Folder::new();
    let script = folder.write("probe.py", text);
    let mut all = vec!["-B", script.as_str()];
    all.extend(args);
    let output = tool::run(&tool::path(python), &all, "")?;
    Ok(output.trim().to_string())
}

/// The units that the large axnn kernels use.
fn axnn_units() -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    for args in [
        &["matmul", "fp8_e4m3", "fp8_e4m3", LARGE][..],
        &["elementwise", LARGE],
    ] {
        let used = axnn(args)?;
        names.extend(
            used.lines()
                .map(|n| n.trim_end_matches(".CORE").to_string()),
        );
    }
    Ok(names)
}

fn openmaix_units() -> Result<Vec<String>, String> {
    Ok(openmaix(&["units"])?.lines().map(str::to_string).collect())
}

/// The units are known if all toolchains have the same ones.
fn same_units(found: [(&str, Result<Vec<String>, String>); 3]) -> Fact<Units> {
    let mut evidence = Vec::new();
    let mut lists = Vec::new();
    for (source, names) in found {
        let mut names = match names {
            Ok(names) => names,
            Err(e) => {
                evidence.push(format!("{source}: {e}"));
                continue;
            }
        };
        names.retain(|n| KINDS.iter().any(|kind| n.starts_with(kind)));
        names.sort();
        names.dedup();
        evidence.push(format!("{source}: {}", names.join(" ")));
        lists.push(names);
    }
    let evidence = evidence.join("; ");
    let [first, second, third] = &lists[..] else {
        return Fact::Undetermined { evidence };
    };
    if first != second || first != third {
        return Fact::Undetermined { evidence };
    }
    let [conv, teng, sdma, dau] =
        KINDS.map(|kind| first.iter().filter(|n| n.starts_with(kind)).count());
    Fact::Known {
        value: Units {
            conv,
            teng,
            sdma,
            dau,
        },
        evidence,
    }
}

fn units() -> Fact<Units> {
    same_units([
        ("axnn", axnn_units()),
        ("OpenMaix-V", openmaix_units()),
        ("open-npu", open_npu::units()),
    ])
}

/// The largest size that `fits`, in steps, and the error for the next one.
fn largest(fits: impl Fn(usize) -> Result<(), String>) -> Result<(usize, String), String> {
    let mut good = 1;
    fits(good)?;
    let (mut bad, mut error) = loop {
        match fits(good * 2) {
            Ok(()) => good *= 2,
            Err(error) => break (good * 2, error),
        }
    };
    while bad - good > 1 {
        let middle = good + (bad - good) / 2;
        match fits(middle) {
            Ok(()) => good = middle,
            Err(e) => (bad, error) = (middle, e),
        }
    }
    Ok((good, error))
}

/// The largest buffer that axnn and open-npu both hold.
fn buffer_bytes() -> Fact<usize> {
    let axnn = |bytes: usize| axnn(&["buffer", &bytes.to_string()]).map(drop);
    let axnn = largest(|steps| axnn(steps * STEP));
    let open = largest(|steps| open_npu::buffer(steps * STEP));
    let mut evidence = Vec::new();
    let mut sizes = Vec::new();
    for (source, error, found) in [
        ("axnn", "ocm alloc", axnn),
        ("open-npu", "bytes of OCM", open),
    ] {
        match found {
            Ok((steps, e)) if e.contains(error) => {
                sizes.push(steps * STEP);
                evidence.push(format!("{source}: {} bytes, then {e}", steps * STEP));
            }
            Ok((_, e)) | Err(e) => evidence.push(format!("{source}: {e}")),
        }
    }
    let evidence = evidence.join("; ");
    match sizes[..] {
        [first, second] => Fact::Known {
            value: first.min(second),
            evidence,
        },
        _ => Fact::Undetermined { evidence },
    }
}

/// Adds the products that the open toolchains calculate to the answer of axnn.
/// axnn can refuse a product only because its language has no form for it.
fn add_open(axnn: Fact<()>, open: &[(&str, String)]) -> Fact<()> {
    let label = |evidence: String| {
        let open = open.iter().map(|(source, e)| format!("{source}: {e}"));
        let all: Vec<_> = std::iter::once(format!("axnn: {evidence}"))
            .chain(open)
            .collect();
        all.join("; ")
    };
    match axnn {
        Fact::Known { evidence, .. } => Fact::Known {
            value: (),
            evidence: label(evidence),
        },
        Fact::Emulated { evidence }
        | Fact::Unsupported { evidence }
        | Fact::Undetermined { evidence }
            if !open.is_empty() =>
        {
            Fact::Known {
                value: (),
                evidence: label(evidence),
            }
        }
        Fact::Emulated { evidence } => Fact::Emulated {
            evidence: label(evidence),
        },
        Fact::Unsupported { evidence } => Fact::Unsupported {
            evidence: label(evidence),
        },
        Fact::Undetermined { evidence } => Fact::Undetermined {
            evidence: label(evidence),
        },
    }
}

fn product(input: &str, weight: &str, openmaix_products: &str) -> Fact<()> {
    let axnn = axnn(&["matmul", input, weight, SMALL]);
    let axnn = facts::instruction(axnn, &["CONV"], &REFUSALS);
    let pair = format!("{input} {weight}");
    let mut open = Vec::new();
    if openmaix_products.lines().any(|l| l == pair) {
        open.push(("OpenMaix-V", openmaix(&["matmul", input, weight])));
    }
    if let Some(result) = open_npu::product(input, weight) {
        open.push(("open-npu", result));
    }
    let open: Vec<_> = open
        .into_iter()
        .map(|(source, result)| {
            let evidence = result.unwrap_or_else(|e| panic!("{source}: {pair}: {e}"));
            (source, evidence)
        })
        .collect();
    add_open(axnn, &open)
}

fn products() -> Vec<Product> {
    let listed = openmaix(&["products"]).unwrap_or_else(|e| panic!("OpenMaix-V: {e}"));
    let pairs: Vec<_> = INPUTS
        .iter()
        .flat_map(|input| WEIGHTS.iter().map(move |weight| (*input, *weight)))
        .collect();
    let products = parallel(&pairs, |(input, weight)| Product {
        input: input.to_string(),
        weight: weight.to_string(),
        fact: product(input, weight, &listed),
    });
    for weight in WEIGHTS {
        let mut tried = products.iter().filter(|p| p.weight == weight);
        let accepted = tried.any(|p| matches!(p.fact, Fact::Known { .. }));
        assert!(accepted, "no input type accepts {weight} weights");
    }
    products
}

pub fn probe() -> Facts<Chip> {
    let axnn = axnn(&["version"]).unwrap_or_else(|e| panic!("axnn: {e}"));
    let openmaix = openmaix(&["version"]).unwrap_or_else(|e| panic!("OpenMaix-V: {e}"));
    let open_npu = open_npu::version();
    let (buffer_bytes, units, products) = std::thread::scope(|scope| {
        let buffer_bytes = scope.spawn(buffer_bytes);
        let units = scope.spawn(units);
        let products = products();
        let buffer_bytes = buffer_bytes.join().expect("the buffer probe panicked");
        (
            buffer_bytes,
            units.join().expect("the unit probe panicked"),
            products,
        )
    });
    Facts {
        toolchain: format!("axnn {axnn}, OpenMaix-V {openmaix}, open-npu {open_npu}"),
        chips: vec![Chip {
            name: CHIP.into(),
            buffer_bytes,
            units,
            products,
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::{add_open, largest, same_units};
    use crate::facts::Fact;

    #[test]
    fn an_open_toolchain_can_show_a_product_that_axnn_refuses() {
        let refusal = || Fact::Unsupported {
            evidence: "no".into(),
        };
        let fact = add_open(refusal(), &[("open-npu", "yes".into())]);
        let Fact::Known { evidence, .. } = fact else {
            panic!("{fact:?}");
        };
        assert_eq!(evidence, "axnn: no; open-npu: yes");
        assert!(matches!(add_open(refusal(), &[]), Fact::Unsupported { .. }));
    }

    #[test]
    fn toolchains_with_different_units_give_no_fact() {
        let units = |names: &str| Ok(names.split(' ').map(str::to_string).collect());
        let found = |last| {
            same_units([
                ("a", units("SDMA0 CONV0 CONV0")),
                ("b", units("CF0 CONV0 SDMA0")),
                ("c", units(last)),
            ])
        };
        assert!(matches!(found("CONV0 SDMA0"), Fact::Known { .. }));
        assert!(matches!(found("CONV0"), Fact::Undetermined { .. }));
    }

    #[test]
    fn the_largest_size_is_exact() {
        for limit in [1, 2, 3, 64, 1000] {
            let fits = |size: usize| (size <= limit).then_some(()).ok_or(size.to_string());
            assert_eq!(largest(fits), Ok((limit, (limit + 1).to_string())));
        }
    }
}
