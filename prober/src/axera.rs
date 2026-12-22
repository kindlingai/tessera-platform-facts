//! Probes for Axera chips, through the simulator in the axnn package.

use crate::facts::{self, Fact, Facts};
use crate::tool::{self, Folder, parallel};
use serde::{Deserialize, Serialize};

/// AXDSL kernels are Python functions.
const KERNELS: &str = include_str!("axera.py");

/// The matmul errors that name an input the chip does not accept.
const REFUSALS: [&str; 2] = ["op: AxMatMul, <DataType", "only supports float x"];

const NO_MEMORY: &str = "ocm alloc";

/// A buffer is a whole number of these bytes.
const STEP: usize = 64;

/// Rows and columns for a matmul that needs one unit.
const SMALL: &str = "64";

/// Rows and columns for a kernel that uses all units of a kind.
const LARGE: &str = "512";

const INPUTS: [&str; 8] = [
    "fp32", "bf16", "fp16", "fp8_e4m3", "fp8_e5m2", "int16", "int8", "uint8",
];

const WEIGHTS: [&str; 9] = [
    "bf16",
    "fp16",
    "fp8_e4m3",
    "fp8_e5m2",
    "mxfp8_e4m3",
    "mxfp4",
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

/// Runs one kernel. The result names the units that it used.
fn kernel(args: &[&str]) -> Result<String, String> {
    let folder = Folder::new();
    let script = folder.write("axera.py", KERNELS);
    let mut all = vec![script.as_str()];
    all.extend(args);
    tool::run(&tool::path("AXNN_PYTHON"), &all, "")
}

fn units() -> Fact<Units> {
    let mut names = Vec::new();
    for args in [
        &["matmul", "fp8_e4m3", "fp8_e4m3", LARGE][..],
        &["elementwise", LARGE],
    ] {
        match kernel(args) {
            Ok(used) => names.extend(used.lines().map(str::to_string)),
            Err(evidence) => return Fact::Undetermined { evidence },
        }
    }
    names.sort();
    names.dedup();
    let count = |kind: &str| names.iter().filter(|n| n.starts_with(kind)).count();
    Fact::Known {
        value: Units {
            conv: count("CONV"),
            teng: count("TENG"),
            sdma: count("SDMA"),
            dau: count("DAU"),
        },
        evidence: names.join(" "),
    }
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

fn buffer_bytes() -> Fact<usize> {
    let fits = |steps: usize| kernel(&["buffer", &(steps * STEP).to_string()]).map(drop);
    match largest(fits) {
        Ok((steps, evidence)) if evidence.contains(NO_MEMORY) => Fact::Known {
            value: steps * STEP,
            evidence,
        },
        Ok((_, evidence)) | Err(evidence) => Fact::Undetermined { evidence },
    }
}

fn products() -> Vec<Product> {
    let pairs: Vec<_> = INPUTS
        .iter()
        .flat_map(|input| WEIGHTS.iter().map(move |weight| (*input, *weight)))
        .collect();
    let products = parallel(&pairs, |(input, weight)| Product {
        input: input.to_string(),
        weight: weight.to_string(),
        fact: facts::instruction(
            kernel(&["matmul", input, weight, SMALL]),
            &["CONV"],
            &REFUSALS,
        ),
    });
    for weight in WEIGHTS {
        let mut tried = products.iter().filter(|p| p.weight == weight);
        let accepted = tried.any(|p| matches!(p.fact, Fact::Known { .. }));
        assert!(accepted, "no input type accepts {weight} weights");
    }
    products
}

pub fn probe() -> Facts<Chip> {
    let version = kernel(&["version"]).unwrap_or_else(|e| panic!("axnn: {e}"));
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
        toolchain: format!("axnn {}", version.trim()),
        chips: vec![Chip {
            name: "AX8860".into(),
            buffer_bytes,
            units,
            products,
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::largest;

    #[test]
    fn the_largest_size_is_exact() {
        for limit in [1, 2, 3, 64, 1000] {
            let fits = |size: usize| (size <= limit).then_some(()).ok_or(size.to_string());
            assert_eq!(largest(fits), Ok((limit, (limit + 1).to_string())));
        }
    }
}
