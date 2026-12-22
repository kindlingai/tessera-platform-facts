//! GPU architecture facts derived from the platform compilers.

#![no_std]

#[rustfmt::skip]
mod rocm;

pub use rocm::{ROCM, ROCM_LLVM};

/// The ROCm facts with the compiler output that supports each one.
pub const ROCM_JSON: &str = include_str!("../facts/rocm.json");

/// One answer from a compiler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fact<T> {
    Known(T),
    /// The compiler refused the probe for this chip.
    Unsupported,
    /// The compiler gave no answer that the prober can read.
    Undetermined,
}

impl<T: Copy> Fact<T> {
    pub fn known(self) -> Option<T> {
        match self {
            Self::Known(value) => Some(value),
            Self::Unsupported | Self::Undetermined => None,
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
}

/// One matrix multiply builtin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    pub builtin: &'static str,
    pub input: Input,
    /// Rows, columns and depth.
    pub shape: [usize; 3],
    /// Whether this chip runs the builtin.
    pub fact: Fact<()>,
}

/// What a chip offers at one wave size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mode {
    pub lanes: usize,
    pub registers: Fact<Registers>,
    pub tiles: &'static [Tile],
}

/// One ROCm chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rocm {
    pub arch: &'static str,
    /// The wave size the compiler picks when none is asked.
    pub default_lanes: Fact<usize>,
    /// The most group memory one kernel may declare, in bytes.
    pub group_bytes: Fact<usize>,
    pub modes: &'static [Mode],
}

impl Rocm {
    pub fn mode(&self, lanes: usize) -> Option<&'static Mode> {
        self.modes.iter().find(|m| m.lanes == lanes)
    }
}

impl Mode {
    /// The first tile this mode runs for an input type.
    pub fn tile(&self, input: Input) -> Option<&'static Tile> {
        let runs = |t: &&Tile| t.input == input && t.fact == Fact::Known(());
        self.tiles.iter().find(runs)
    }
}

/// The facts for one chip, such as `gfx1151`.
pub fn rocm(arch: &str) -> Option<&'static Rocm> {
    ROCM.iter().find(|c| c.arch == arch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_is_found_by_wave_size_and_input() {
        let chip = rocm("gfx1201").expect("gfx1201 is in the table");
        let tile = chip.mode(32).and_then(|m| m.tile(Input::Bf16));
        let builtin = tile.expect("gfx1201 has a bf16 tile").builtin;
        assert_eq!(builtin, "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12");
        assert_eq!(rocm("gfx942").and_then(|c| c.mode(32)), None);
    }
}
