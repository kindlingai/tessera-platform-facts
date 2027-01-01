//! Writes the facts as Rust tables.

use crate::facts::{Fact, Facts, Instruction, Tile};
use crate::{cuda, intel, maix_v, metal, rocm};

/// A chip that has a row in a Rust table.
pub trait Row {
    /// The row type, and the types it uses.
    const TYPE: &str;
    const USES: &str;
    const TABLE: &str;

    /// The name that finds the chip.
    fn key(&self) -> &str;

    fn row(&self) -> String;
}

pub fn rust<C: Row>(facts: &Facts<C>) -> String {
    let (kind, uses, table) = (C::TYPE, C::USES, C::TABLE);
    let rows: String = facts.chips.iter().map(Row::row).collect();
    format!(
        "// Written by the prober. Do not edit.

use crate::{{{uses}}};

/// The toolchain that gave these facts.
pub const {table}_TOOLCHAIN: &str = {:?};

/// Every chip that the toolchain names.
pub const {table}: &[{kind}] = &[
{rows}];
",
        facts.toolchain
    )
}

fn fact<T>(fact: &Fact<T>, value: impl Fn(&T) -> String) -> String {
    match fact {
        Fact::Known { value: v, .. } => format!("Fact::Known({})", value(v)),
        Fact::Emulated { .. } => "Fact::Emulated".into(),
        Fact::Unsupported { .. } => "Fact::Unsupported".into(),
        Fact::Undetermined { .. } => "Fact::Undetermined".into(),
    }
}

fn number(value: &Fact<usize>) -> String {
    fact(value, usize::to_string)
}

fn unit(_: &()) -> String {
    "()".into()
}

fn instructions<T>(list: &[Instruction<T>], value: fn(&T) -> String) -> String {
    let mut out = String::from("&[\n");
    for i in list {
        out.push_str(&format!(
            "            Instruction {{ op: Op::{}, fact: {} }},\n",
            i.op,
            fact(&i.fact, value)
        ));
    }
    out + "        ]"
}

fn tiles<T>(tiles: &[Tile<T>], indent: &str, value: fn(&T) -> String) -> String {
    let mut out = String::from("&[\n");
    for t in tiles {
        let runs = fact(&t.fact, value);
        out.push_str(&format!(
            "{indent}    Tile {{ op: {:?}, input: Input::{}, shape: {:?}, fact: {runs} }},\n",
            t.op, t.input, t.shape
        ));
    }
    out + indent + "]"
}

fn cost(value: &rocm::Cost) -> String {
    format!("{value:?}")
}

impl Row for rocm::Chip {
    const TYPE: &str = "Rocm";
    const USES: &str = "Cost, Fact, Input, Instruction, Op, Registers, Rocm, RocmMode, Tile";
    const TABLE: &str = "ROCM";

    fn key(&self) -> &str {
        &self.arch
    }

    fn row(&self) -> String {
        let mut modes = String::new();
        for mode in &self.modes {
            modes.push_str(&format!(
                "            RocmMode {{
                lanes: {},
                registers: {},
                tiles: {},
            }},\n",
                mode.lanes,
                fact(&mode.registers, |r| format!("{r:?}")),
                tiles(&mode.tiles, "                ", cost)
            ));
        }
        format!(
            "    Rocm {{
        arch: {:?},
        default_lanes: {},
        group_bytes: {},
        modes: &[\n{modes}        ],
        instructions: {},
    }},\n",
            self.arch,
            number(&self.default_lanes),
            number(&self.group_bytes),
            instructions(&self.instructions, cost)
        )
    }
}

impl Row for cuda::Chip {
    const TYPE: &str = "Cuda";
    const USES: &str = "Cuda, Fact, Input, Instruction, Op, Tile";
    const TABLE: &str = "CUDA";

    fn key(&self) -> &str {
        &self.arch
    }

    fn row(&self) -> String {
        format!(
            "    Cuda {{
        arch: {:?},
        release: {:?},
        group_bytes: {},
        registers: {},
        tiles: {},
        instructions: {},
    }},\n",
            self.arch,
            self.release,
            number(&self.group_bytes),
            number(&self.registers),
            tiles(&self.tiles, "        ", unit),
            instructions(&self.instructions, unit)
        )
    }
}

impl Row for intel::Chip {
    const TYPE: &str = "Intel";
    const USES: &str = "Fact, Grf, Input, Instruction, Intel, IntelMode, Op, Tile";
    const TABLE: &str = "INTEL";

    fn key(&self) -> &str {
        &self.ip
    }

    fn row(&self) -> String {
        let mut modes = String::new();
        for mode in &self.modes {
            let tiles = tiles(&mode.tiles, "                ", unit);
            modes.push_str(&format!(
                "            IntelMode {{
                lanes: {},
                tiles: {tiles},
            }},\n",
                mode.lanes
            ));
        }
        let ids: Vec<_> = self
            .device_ids
            .iter()
            .map(|id| format!("{id:#x}"))
            .collect();
        let grf =
            |r: &intel::Registers| format!("Grf {{ count: {}, threads: {} }}", r.count, r.threads);
        format!(
            "    Intel {{
        ip: {:?},
        names: &{:?},
        device_ids: &[{}],
        group_bytes: {},
        registers: {},
        large_registers: {},
        modes: &[\n{modes}        ],
        instructions: {},
    }},\n",
            self.ip,
            self.names,
            ids.join(", "),
            number(&self.group_bytes),
            fact(&self.registers, grf),
            fact(&self.large_registers, grf),
            instructions(&self.instructions, unit)
        )
    }
}

impl Row for metal::Chip {
    const TYPE: &str = "Metal";
    const USES: &str = "Fact, Instruction, Metal, Op";
    const TABLE: &str = "METAL";

    fn key(&self) -> &str {
        &self.arch
    }

    fn row(&self) -> String {
        format!(
            "    Metal {{
        arch: {:?},
        group_bytes: {},
        kernels: {},
    }},\n",
            self.arch,
            number(&self.group_bytes),
            instructions(&self.kernels, usize::to_string)
        )
    }
}

/// The Rust variant for a type name of the prober.
fn number_type(name: &str) -> &'static str {
    match name {
        "fp32" => "Fp32",
        "bf16" => "Bf16",
        "fp16" => "Fp16",
        "fp8_e4m3" => "Fp8E4m3",
        "fp8_e5m2" => "Fp8E5m2",
        "mxfp8_e4m3" => "Mxfp8E4m3",
        "mxfp4" => "Mxfp4",
        "nvfp4" => "Nvfp4",
        "int16" => "Int16",
        "int8" => "Int8",
        "uint8" => "Uint8",
        "int4" => "Int4",
        _ => panic!("no variant for {name}"),
    }
}

impl Row for maix_v::Chip {
    const TYPE: &str = "MaixV";
    const USES: &str = "Fact, MaixV, Number, Product, Units";
    const TABLE: &str = "MAIX_V";

    fn key(&self) -> &str {
        &self.name
    }

    fn row(&self) -> String {
        let mut products = String::new();
        for p in &self.products {
            products.push_str(&format!(
                "            Product {{ input: Number::{}, weight: Number::{}, fact: {} }},\n",
                number_type(&p.input),
                number_type(&p.weight),
                fact(&p.fact, |()| "()".into())
            ));
        }
        format!(
            "    MaixV {{
        name: {:?},
        buffer_bytes: {},
        units: {},
        products: &[\n{products}        ],
    }},\n",
            self.name,
            number(&self.buffer_bytes),
            fact(&self.units, |u| format!("{u:?}"))
        )
    }
}
