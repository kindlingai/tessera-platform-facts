// Written by the prober. Do not edit.

use crate::{Fact, Input, Mode, Registers, Rocm, Tile};

/// The LLVM version that gave these facts.
pub const ROCM_LLVM: &str = "22.1.8";

/// Every AMD chip that LLVM names.
pub const ROCM: &[Rocm] = &[
    Rocm {
        arch: "gfx1010",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 8, waves: 20 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 4, waves: 20 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1011",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 8, waves: 20 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 4, waves: 20 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1012",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 8, waves: 20 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 4, waves: 20 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1013",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 8, waves: 20 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 4, waves: 20 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1030",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 16, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 8, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1031",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 16, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 8, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1032",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 16, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 8, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1033",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 16, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 8, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1034",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 16, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 8, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1035",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 16, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 8, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1036",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 16, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 8, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1100",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1536, granule: 24, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 768, granule: 12, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1101",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1536, granule: 24, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 768, granule: 12, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1102",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 16, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 8, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1103",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 16, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 8, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1150",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 16, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 8, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1151",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1536, granule: 24, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 768, granule: 12, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1152",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 16, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 8, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1153",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 16, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 8, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1200",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1536, granule: 24, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Known(()) },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 768, granule: 12, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Known(()) },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1201",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1536, granule: 24, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Known(()) },
                ],
            },
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 768, granule: 12, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Known(()) },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Known(()) },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1250",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(327680),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 16, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx1251",
        default_lanes: Fact::Known(32),
        group_bytes: Fact::Known(327680),
        modes: &[
            Mode {
                lanes: 32,
                registers: Fact::Known(Registers { total: 1024, granule: 16, waves: 16 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w32_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w32_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w32_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx600",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(32768),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx601",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(32768),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx602",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(32768),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx700",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx701",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx702",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx703",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx704",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx705",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx801",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx802",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx803",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx805",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx810",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx900",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx902",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx904",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx906",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx908",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx909",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx90a",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 8, waves: 8 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx90c",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 256, granule: 4, waves: 10 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx942",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(65536),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 8, waves: 8 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
    Rocm {
        arch: "gfx950",
        default_lanes: Fact::Known(64),
        group_bytes: Fact::Known(163840),
        modes: &[
            Mode {
                lanes: 64,
                registers: Fact::Known(Registers { total: 512, granule: 8, waves: 8 }),
                tiles: &[
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_f16_w64_gfx12", input: Input::Fp16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_bf16_w64_gfx12", input: Input::Bf16, shape: [16, 16, 16], fact: Fact::Unsupported },
                    Tile { builtin: "__builtin_amdgcn_wmma_f32_16x16x16_fp8_fp8_w64_gfx12", input: Input::Fp8, shape: [16, 16, 16], fact: Fact::Unsupported },
                ],
            },
        ],
    },
];
