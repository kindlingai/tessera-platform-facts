//! GPU and NPU architecture facts derived from the platform compilers.

#![no_std]

#[rustfmt::skip]
mod cuda;
#[rustfmt::skip]
mod intel;
#[rustfmt::skip]
mod maix_v;
#[rustfmt::skip]
mod metal;
#[rustfmt::skip]
mod rocm;

pub use cuda::{CUDA, CUDA_TOOLCHAIN};
pub use intel::{INTEL, INTEL_TOOLCHAIN};
pub use maix_v::{MAIX_V, MAIX_V_TOOLCHAIN};
pub use metal::{METAL, METAL_TOOLCHAIN};
pub use rocm::{ROCM, ROCM_TOOLCHAIN};

/// The CUDA facts with the compiler output that supports each one.
pub const CUDA_JSON: &str = include_str!("../facts/cuda.json");
/// The Intel facts with the compiler output that supports each one.
pub const INTEL_JSON: &str = include_str!("../facts/intel.json");
/// The Maix-V facts with the output of each toolchain that supports them.
pub const MAIX_V_JSON: &str = include_str!("../facts/maix-v.json");
/// The Metal facts with the compiler output that supports each one.
pub const METAL_JSON: &str = include_str!("../facts/metal.json");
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
pub struct Tile<T: 'static = ()> {
    /// The compiler builtin or the PTX instruction.
    pub op: &'static str,
    pub input: Input,
    /// Rows, columns and depth.
    pub shape: [usize; 3],
    /// Whether this chip has the instruction.
    pub fact: Fact<T>,
}

/// The first tile for an input type that the chip has.
fn first<T: Copy>(tiles: &'static [Tile<T>], input: Input) -> Option<&'static Tile<T>> {
    let has = |t: &&Tile<T>| t.input == input && t.fact.known().is_some();
    tiles.iter().find(has)
}

/// An operation that some chips do in one instruction. `x2` marks a packed
/// pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    /// Four signed products, summed.
    DotInt8,
    /// Four unsigned products, summed.
    DotUint8,
    /// Four products of signed and unsigned values, summed.
    DotInt8Uint8,
    /// Eight signed products, summed.
    DotInt4,
    /// Two products, summed in fp32.
    DotFp16,
    /// Two products, summed in fp32.
    DotBf16,
    /// Fp8 with four exponent bits, here and below.
    Fp8ToFp32,
    Fp32ToFp8,
    Fp16ToFp32,
    Fp32ToFp16,
    Fp32ToBf16,
    FmaFp32,
    FmaFp64,
    FmaFp16,
    FmaFp16x2,
    FmaBf16x2,
    FmaFp32x2,
    ReciprocalFp32,
    SqrtFp32,
    Exp2Fp32,
    TanhFp32,
    MulHighUint32,
    /// The low 64 bits of the product.
    MulInt64,
    Popcount,
    /// Any bitwise function of three values.
    Logic3,
    /// The atomics work on global memory.
    AtomicAddFp32,
    AtomicAddFp64,
    AtomicAddFp16x2,
    AtomicMinFp32,
    AtomicMaxUint64,
    /// The same on group memory.
    GroupAddFp32,
    GroupAddFp64,
    /// Any permutation in a row of 16 lanes.
    LanePermute16,
    /// Swaps the two halves of 64 lanes.
    LaneSwap32,
    /// Any permutation in a row of 8 lanes.
    LanePermute8,
    Fp8ToFp16,
    Fp4ToFp16,
    Fp32ToFp4,
    Exp2Fp16,
    /// Compare and swap.
    AtomicSwap128,
    /// Adds a value over all lanes.
    ReduceInt32,
    /// Takes the minimum over all lanes.
    ReduceFp32,
    /// Copies global memory to shared memory without registers.
    AsyncCopy,
    /// Copies a large block and signals a barrier in memory.
    BulkCopy,
    /// A barrier object in shared memory.
    MessageBarrier,
    /// Lets the next kernel start before this one ends.
    DependentLaunch,
    /// An 8x8 matrix product through the Metal matrix types.
    MatrixFp32,
    MatrixFp16,
    MatrixBf16,
    /// A 16x16x16 matrix product through the Metal 4 tensor operations.
    MatrixTensorFp16,
    /// Reads a value from any lane.
    LaneShuffle,
}

/// Whether a chip has one instruction for an operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Instruction<T: 'static = ()> {
    pub op: Op,
    pub fact: Fact<T>,
}

/// The answer for `op`. An operation that was not probed is undetermined.
fn answer<T: Copy>(instructions: &[Instruction<T>], op: Op) -> Fact<T> {
    let found = instructions.iter().find(|i| i.op == op);
    found.map_or(Fact::Undetermined, |i| i.fact)
}

/// The cost of one instruction in the scheduling model of LLVM.
///
/// These are estimates that LLVM uses to order instructions. They are not
/// measured. The unit is not the same for all chips, so compare only chips of
/// one family. Memory instructions have one fixed value for each family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cost {
    /// Units until a later instruction can use the result.
    pub latency: usize,
    /// Units between two of these instructions that do not depend on each
    /// other.
    pub interval: usize,
}

/// What a ROCm chip offers at one wave size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RocmMode {
    pub lanes: usize,
    pub registers: Fact<Registers>,
    pub tiles: &'static [Tile<Cost>],
}

impl RocmMode {
    pub fn tile(&self, input: Input) -> Option<&'static Tile<Cost>> {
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
    pub instructions: &'static [Instruction<Cost>],
}

impl Rocm {
    pub fn mode(&self, lanes: usize) -> Option<&'static RocmMode> {
        self.modes.iter().find(|m| m.lanes == lanes)
    }

    pub fn instruction(&self, op: Op) -> Fact<Cost> {
        answer(self.instructions, op)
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
    pub instructions: &'static [Instruction],
}

impl Cuda {
    pub fn tile(&self, input: Input) -> Option<&'static Tile> {
        first(self.tiles, input)
    }

    pub fn instruction(&self, op: Op) -> Fact<()> {
        answer(self.instructions, op)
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
    pub instructions: &'static [Instruction],
}

impl Intel {
    pub fn mode(&self, lanes: usize) -> Option<&'static IntelMode> {
        self.modes.iter().find(|m| m.lanes == lanes)
    }

    pub fn instruction(&self, op: Op) -> Fact<()> {
        answer(self.instructions, op)
    }
}

/// Each hardware version of a device, such as `0xe223`.
pub fn intel(device_id: u32) -> impl Iterator<Item = &'static Intel> {
    INTEL
        .iter()
        .filter(move |c| c.device_ids.contains(&device_id))
}

/// One Apple chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Metal {
    /// The compiler's name, such as `applegpu_g15s`.
    pub arch: &'static str,
    /// The most group memory one kernel may declare, in bytes.
    pub group_bytes: Fact<usize>,
    /// The machine code bytes of a small kernel for each operation. The size
    /// includes a fixed part of more than 1000 bytes.
    ///
    /// A known size shows that the compiler accepts the operation. It does not
    /// show that the chip has one instruction for it, because the toolchain
    /// has no disassembler.
    pub kernels: &'static [Instruction<usize>],
}

impl Metal {
    pub fn kernel(&self, op: Op) -> Fact<usize> {
        answer(self.kernels, op)
    }
}

/// The facts for one chip, such as `applegpu_g15s`.
pub fn metal(arch: &str) -> Option<&'static Metal> {
    METAL.iter().find(|c| c.arch == arch)
}

/// The type of a matmul operand on a Maix-V chip.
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
    /// Fp4 with one fp8 scale for each 16 weights.
    Nvfp4,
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

/// The hardware units of one core that the simulators use.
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

/// One Maix-V chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaixV {
    pub name: &'static str,
    /// The largest on-chip buffer that one kernel holds in every toolchain, in
    /// bytes. The toolchains keep part of the memory, so the chip has more.
    pub buffer_bytes: Fact<usize>,
    pub units: Fact<Units>,
    pub products: &'static [Product],
}

impl MaixV {
    /// Whether the matrix units multiply this pair of types.
    pub fn multiplies(&self, input: Number, weight: Number) -> bool {
        let same = |p: &&Product| p.input == input && p.weight == weight;
        let product = self.products.iter().find(same);
        product.is_some_and(|p| p.fact == Fact::Known(()))
    }
}

/// The facts for one chip, such as `maix2027`.
pub fn maix_v(name: &str) -> Option<&'static MaixV> {
    MAIX_V.iter().find(|c| c.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_scaled_weights_need_a_float_input() {
        let chip = maix_v("maix2027").expect("maix2027 is in the table");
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
    fn an_instruction_is_found_by_operation() {
        let has = |arch, op| rocm(arch).map(|c| c.instruction(op).known().is_some());
        assert_eq!(has("gfx1201", Op::Fp8ToFp32), Some(true));
        assert_eq!(has("gfx1151", Op::Fp8ToFp32), Some(false));
        let chip = rocm("gfx1201").expect("gfx1201 is in the table");
        assert_eq!(chip.instruction(Op::BulkCopy), Fact::Undetermined);
    }

    #[test]
    fn metal_kernels_depend_on_the_chip() {
        let size = |arch, op| metal(arch).and_then(|c| c.kernel(op).known());
        assert_eq!(size("applegpu_g13s", Op::AtomicMaxUint64), None);
        assert!(size("applegpu_g15s", Op::AtomicMaxUint64).is_some());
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
