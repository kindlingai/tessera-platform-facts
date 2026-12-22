//! GPU and NPU architecture facts derived from the platform compilers.

#![no_std]

#[rustfmt::skip]
mod axera;
#[rustfmt::skip]
mod cuda;
#[rustfmt::skip]
mod intel;
#[rustfmt::skip]
mod rocm;

pub use axera::{AXERA, AXERA_TOOLCHAIN};
pub use cuda::{CUDA, CUDA_TOOLCHAIN};
pub use intel::{INTEL, INTEL_TOOLCHAIN};
pub use rocm::{ROCM, ROCM_TOOLCHAIN};

/// The Axera facts with the simulator output that supports each one.
pub const AXERA_JSON: &str = include_str!("../facts/axera.json");
/// The CUDA facts with the compiler output that supports each one.
pub const CUDA_JSON: &str = include_str!("../facts/cuda.json");
/// The Intel facts with the compiler output that supports each one.
pub const INTEL_JSON: &str = include_str!("../facts/intel.json");
/// The ROCm facts with the compiler output that supports each one.
pub const ROCM_JSON: &str = include_str!("../facts/rocm.json");

/// One answer from a compiler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fact<T> {
    Known(T),
    /// The compiler accepts the operation but uses other instructions for it.
    Emulated,
    /// The compiler refuses the probe for this chip.
    Unsupported,
    /// The compiler gave no answer that the prober can read.
    Undetermined,
}

impl<T: Copy> Fact<T> {
    pub fn known(self) -> Option<T> {
        match self {
            Self::Known(value) => Some(value),
            Self::Emulated | Self::Unsupported | Self::Undetermined => None,
        }
    }
}

/// The vector register file as one wave size sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Registers {
    /// Registers per lane, shared by all waves on one SIMD unit.
    pub total: usize,
    /// Registers are allocated to a wave in multiples of this.
    pub granule: usize,
    /// The most waves one SIMD unit holds.
    pub waves: usize,
}

/// The input type of a matrix multiply. Sums are f32.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Fp16,
    Bf16,
    /// Fp8 with four exponent bits.
    Fp8,
    /// Block-scaled fp8 with four exponent bits.
    Mxfp8,
    Tf32,
}

/// One matrix multiply instruction form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    /// The compiler builtin or the PTX instruction.
    pub op: &'static str,
    pub input: Input,
    /// Rows, columns and depth.
    pub shape: [usize; 3],
    /// Whether this chip has the instruction.
    pub fact: Fact<()>,
}

/// The first tile for an input type that the chip has.
fn first(tiles: &'static [Tile], input: Input) -> Option<&'static Tile> {
    let has = |t: &&Tile| t.input == input && t.fact == Fact::Known(());
    tiles.iter().find(has)
}

/// What a ROCm chip offers at one wave size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RocmMode {
    pub lanes: usize,
    pub registers: Fact<Registers>,
    pub tiles: &'static [Tile],
}

impl RocmMode {
    pub fn tile(&self, input: Input) -> Option<&'static Tile> {
        first(self.tiles, input)
    }
}

/// One ROCm chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rocm {
    pub arch: &'static str,
    /// The wave size the compiler picks when none is asked.
    pub default_lanes: Fact<usize>,
    /// The most group memory one kernel may declare, in bytes.
    pub group_bytes: Fact<usize>,
    pub modes: &'static [RocmMode],
}

impl Rocm {
    pub fn mode(&self, lanes: usize) -> Option<&'static RocmMode> {
        self.modes.iter().find(|m| m.lanes == lanes)
    }
}

/// The facts for one chip, such as `gfx1151`.
pub fn rocm(arch: &str) -> Option<&'static Rocm> {
    ROCM.iter().find(|c| c.arch == arch)
}

/// One CUDA compiler target.
///
/// A target that ends in `a`, such as `sm_120a`, permits features that only
/// that chip has. The plain target gives the portable subset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cuda {
    pub arch: &'static str,
    /// The CUDA release that gave these facts, such as `13.5`.
    pub release: &'static str,
    /// The most shared memory one kernel may declare, in bytes. A plain target
    /// gives the portable limit, which can be less than the chip has.
    pub group_bytes: Fact<usize>,
    /// The most 32-bit registers one thread uses.
    pub registers: Fact<usize>,
    pub tiles: &'static [Tile],
}

impl Cuda {
    pub fn tile(&self, input: Input) -> Option<&'static Tile> {
        first(self.tiles, input)
    }
}

/// The facts for one target, such as `sm_121a`.
pub fn cuda(arch: &str) -> Option<&'static Cuda> {
    CUDA.iter().find(|c| c.arch == arch)
}

/// The general registers of one Intel hardware thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grf {
    pub count: usize,
    /// Hardware threads per execution unit.
    pub threads: usize,
}

/// What an Intel chip offers at one subgroup size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntelMode {
    pub lanes: usize,
    pub tiles: &'static [Tile],
}

impl IntelMode {
    pub fn tile(&self, input: Input) -> Option<&'static Tile> {
        first(self.tiles, input)
    }
}

/// One Intel hardware version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Intel {
    /// The version, such as `20.2.0`.
    pub ip: &'static str,
    pub names: &'static [&'static str],
    pub device_ids: &'static [u32],
    /// The most local memory one kernel may declare, in bytes.
    pub group_bytes: Fact<usize>,
    pub registers: Fact<Grf>,
    /// The same with the compiler's large register option.
    pub large_registers: Fact<Grf>,
    pub modes: &'static [IntelMode],
}

impl Intel {
    pub fn mode(&self, lanes: usize) -> Option<&'static IntelMode> {
        self.modes.iter().find(|m| m.lanes == lanes)
    }
}

/// Each hardware version of a device, such as `0xe223`.
pub fn intel(device_id: u32) -> impl Iterator<Item = &'static Intel> {
    INTEL
        .iter()
        .filter(move |c| c.device_ids.contains(&device_id))
}

/// The type of a matmul operand on an Axera chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Number {
    Fp32,
    Bf16,
    Fp16,
    Fp8E4m3,
    Fp8E5m2,
    /// Fp8 with one scale for each 32 weights.
    Mxfp8E4m3,
    /// Fp4 with one scale for each 32 weights.
    Mxfp4,
    Int16,
    Int8,
    Uint8,
    Int4,
}

/// One pair of matmul types. Sums are f32.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Product {
    pub input: Number,
    pub weight: Number,
    pub fact: Fact<()>,
}

/// The hardware units of one core that the simulator uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Units {
    /// Matrix multiply units.
    pub conv: usize,
    /// Elementwise and lookup units.
    pub teng: usize,
    /// Units that move data between DDR and on-chip memory.
    pub sdma: usize,
    /// Units that the fp8 matmul uses with the matrix units.
    pub dau: usize,
}

/// One Axera chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Axera {
    pub name: &'static str,
    /// The largest on-chip buffer one kernel holds, in bytes. The toolchain
    /// keeps part of the memory, so the chip has more.
    pub buffer_bytes: Fact<usize>,
    pub units: Fact<Units>,
    pub products: &'static [Product],
}

impl Axera {
    /// Whether the matrix units multiply this pair of types.
    pub fn multiplies(&self, input: Number, weight: Number) -> bool {
        let same = |p: &&Product| p.input == input && p.weight == weight;
        let product = self.products.iter().find(same);
        product.is_some_and(|p| p.fact == Fact::Known(()))
    }
}

/// The facts for one chip, such as `AX8860`.
pub fn axera(name: &str) -> Option<&'static Axera> {
    AXERA.iter().find(|c| c.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_scaled_weights_need_a_float_input() {
        let chip = axera("AX8860").expect("AX8860 is in the table");
        assert!(chip.multiplies(Number::Bf16, Number::Mxfp4));
        assert!(!chip.multiplies(Number::Int8, Number::Mxfp4));
        assert!(chip.multiplies(Number::Int8, Number::Int4));
    }

    #[test]
    fn a_tile_is_found_by_wave_size_and_input() {
        let chip = rocm("gfx1201").expect("gfx1201 is in the table");
        let tile = chip.mode(32).and_then(|m| m.tile(Input::Bf16));
        let builtin = tile.expect("gfx1201 has a bf16 tile").op;
        assert_eq!(builtin, "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12");
        assert_eq!(rocm("gfx942").and_then(|c| c.mode(32)), None);
    }

    #[test]
    fn an_emulated_tile_is_not_found() {
        let tile = |arch| cuda(arch).and_then(|c| c.tile(Input::Fp8));
        assert_eq!(tile("sm_90a"), None);
        assert!(tile("sm_120a").is_some());
    }

    #[test]
    fn the_largest_tile_is_found_first() {
        let shape = |arch| {
            cuda(arch)
                .and_then(|c| c.tile(Input::Fp16))
                .map(|t| t.shape)
        };
        assert_eq!(shape("sm_61"), None);
        assert_eq!(shape("sm_70"), Some([8, 8, 4]));
        assert_eq!(shape("sm_75"), Some([16, 8, 8]));
        assert_eq!(shape("sm_80"), Some([16, 8, 16]));
    }

    #[test]
    fn a_device_id_finds_its_version() {
        let mut versions = intel(0xe223);
        assert_eq!(versions.next().map(|c| c.ip), Some("20.2.0"));
        assert_eq!(versions.next(), None);
    }
}
