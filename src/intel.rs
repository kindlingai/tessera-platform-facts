// Written by the prober. Do not edit.

use crate::{Fact, Grf, Input, Intel, IntelMode, Tile};

/// The toolchain that gave these facts.
pub const INTEL_TOOLCHAIN: &str = "ocloc 26.44.40734.8";

/// Every chip that the toolchain names.
pub const INTEL: &[Intel] = &[
    Intel {
        ip: "12.0.0",
        names: &["tgl", "tgllp"],
        device_ids: &[0x9a49, 0x9a40, 0x9a59, 0x9a60, 0x9a68, 0x9a70, 0x9a78],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 7 }),
        large_registers: Fact::Known(Grf { count: 128, threads: 7 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.1.0",
        names: &["rkl"],
        device_ids: &[0x4c80, 0x4c8a, 0x4c8b, 0x4c8c, 0x4c90, 0x4c9a],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 7 }),
        large_registers: Fact::Known(Grf { count: 128, threads: 7 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.2.0",
        names: &["adl-s", "rpl-s"],
        device_ids: &[0x4680, 0x4682, 0x4688, 0x468a, 0x468b, 0x4690, 0x4692, 0x4693, 0xa780, 0xa781, 0xa782, 0xa783, 0xa788, 0xa789, 0xa78a, 0xa78b],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 7 }),
        large_registers: Fact::Known(Grf { count: 128, threads: 7 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.3.0",
        names: &["adl-p", "rpl-p"],
        device_ids: &[0x46a0, 0x46b0, 0x46a1, 0x46a3, 0x46a6, 0x46a8, 0x46aa, 0x462a, 0x4626, 0x4628, 0x46b1, 0x46b3, 0x46c0, 0x46c1, 0x46c3, 0xa7a0, 0xa720, 0xa7a8, 0xa7a1, 0xa721, 0xa7a9, 0xa7aa, 0xa7ab, 0xa7ac, 0xa7ad],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 7 }),
        large_registers: Fact::Known(Grf { count: 128, threads: 7 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.4.0",
        names: &["adl-n"],
        device_ids: &[0x46d0, 0x46d1, 0x46d2, 0x46d3, 0x46d4],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 7 }),
        large_registers: Fact::Known(Grf { count: 128, threads: 7 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.10.0",
        names: &["dg1"],
        device_ids: &[0x4905, 0x4906, 0x4907, 0x4908, 0x4909],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 7 }),
        large_registers: Fact::Known(Grf { count: 128, threads: 7 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.55.0",
        names: &[],
        device_ids: &[0x4f80, 0x4f81, 0x4f82, 0x4f83, 0x4f84, 0x5690, 0x5691, 0x5692, 0x56a0, 0x56a1, 0x56a2, 0x56c0, 0x56c2, 0x56be, 0x56bf, 0x56af],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.55.1",
        names: &[],
        device_ids: &[0x4f80, 0x4f81, 0x4f82, 0x4f83, 0x4f84, 0x5690, 0x5691, 0x5692, 0x56a0, 0x56a1, 0x56a2, 0x56c0, 0x56c2, 0x56be, 0x56bf, 0x56af],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.55.4",
        names: &[],
        device_ids: &[0x4f80, 0x4f81, 0x4f82, 0x4f83, 0x4f84, 0x5690, 0x5691, 0x5692, 0x56a0, 0x56a1, 0x56a2, 0x56c0, 0x56c2, 0x56be, 0x56bf, 0x56af],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.55.8",
        names: &["acm-g10", "ats-m150", "dg2-g10", "dg2"],
        device_ids: &[0x4f80, 0x4f81, 0x4f82, 0x4f83, 0x4f84, 0x5690, 0x5691, 0x5692, 0x56a0, 0x56a1, 0x56a2, 0x56c0, 0x56c2, 0x56be, 0x56bf, 0x56af],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.56.0",
        names: &[],
        device_ids: &[0x4f87, 0x4f88, 0x5693, 0x5694, 0x5695, 0x56a5, 0x56a6, 0x56b0, 0x56b1, 0x56ba, 0x56bb, 0x56bc, 0x56bd, 0x56c1],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 128, threads: 8 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.56.4",
        names: &[],
        device_ids: &[0x4f87, 0x4f88, 0x5693, 0x5694, 0x5695, 0x56a5, 0x56a6, 0x56b0, 0x56b1, 0x56ba, 0x56bb, 0x56bc, 0x56bd, 0x56c1],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.56.5",
        names: &["acm-g11", "ats-m75", "dg2-g11"],
        device_ids: &[0x4f87, 0x4f88, 0x5693, 0x5694, 0x5695, 0x56a5, 0x56a6, 0x56b0, 0x56b1, 0x56ba, 0x56bb, 0x56bc, 0x56bd, 0x56c1],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.57.0",
        names: &["acm-g12", "dg2-g12"],
        device_ids: &[0x5696, 0x5697, 0x56a3, 0x56a4, 0x56b2, 0x56b3, 0x4f85, 0x4f86],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.60.0",
        names: &[],
        device_ids: &[0xbd0],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.60.1",
        names: &["pvc-sdv"],
        device_ids: &[0xbd0],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.60.3",
        names: &[],
        device_ids: &[0xbd5, 0xbd6, 0xbd7, 0xbd8, 0xbd9, 0xbda, 0xbdb, 0xb69, 0xb6e],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.60.5",
        names: &[],
        device_ids: &[0xbd5, 0xbd6, 0xbd7, 0xbd8, 0xbd9, 0xbda, 0xbdb, 0xb69, 0xb6e],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.60.6",
        names: &[],
        device_ids: &[0xbd5, 0xbd6, 0xbd7, 0xbd8, 0xbd9, 0xbda, 0xbdb, 0xb69, 0xb6e],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.60.7",
        names: &["pvc"],
        device_ids: &[0xbd5, 0xbd6, 0xbd7, 0xbd8, 0xbd9, 0xbda, 0xbdb, 0xb69, 0xb6e],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.61.7",
        names: &["pvc-vg"],
        device_ids: &[0xbd4],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.70.0",
        names: &[],
        device_ids: &[0x7d40, 0x7d45, 0x7d67, 0x7d41],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.70.4",
        names: &["arl-s", "arl-u", "mtl-m", "mtl-s", "mtl-u", "mtl"],
        device_ids: &[0x7d40, 0x7d45, 0x7d67, 0x7d41],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.71.0",
        names: &[],
        device_ids: &[0x7d55, 0x7dd5],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.71.4",
        names: &["mtl-h", "mtl-p"],
        device_ids: &[0x7d55, 0x7dd5],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.74.0",
        names: &[],
        device_ids: &[0x7d51, 0x7dd1],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "12.74.4",
        names: &["arl-h"],
        device_ids: &[0x7d51, 0x7dd1],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 8,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 8, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 8, 16], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Unsupported },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Unsupported },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "20.1.0",
        names: &["bmg-g21", "bmg"],
        device_ids: &[0xe202, 0xe209, 0xe20b, 0xe20c, 0xe20d, 0xe210, 0xe211, 0xe212, 0xe215, 0xe216],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "20.2.0",
        names: &["bmg-g31"],
        device_ids: &[0xe220, 0xe221, 0xe222, 0xe223],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "20.4.0",
        names: &[],
        device_ids: &[0x6420, 0x64a0, 0x64b0],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "20.4.1",
        names: &[],
        device_ids: &[0x6420, 0x64a0, 0x64b0],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "20.4.4",
        names: &["lnl-m"],
        device_ids: &[0x6420, 0x64a0, 0x64b0],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 128, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "30.0.0",
        names: &[],
        device_ids: &[0xb080, 0xb081, 0xb082, 0xb083, 0xb084, 0xb085, 0xb086, 0xb087, 0xb08f, 0xb0a0, 0xb0a1, 0xb0b0],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 32, threads: 10 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "30.0.4",
        names: &["ptl-h", "ptl"],
        device_ids: &[0xb080, 0xb081, 0xb082, 0xb083, 0xb084, 0xb085, 0xb086, 0xb087, 0xb08f, 0xb0a0, 0xb0a1, 0xb0b0],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 32, threads: 10 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "30.1.0",
        names: &["ptl-u"],
        device_ids: &[0xb090],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 32, threads: 10 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "30.3.0",
        names: &[],
        device_ids: &[0xfd80, 0xfd81],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 32, threads: 10 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "30.3.1",
        names: &["wcl"],
        device_ids: &[0xfd80, 0xfd81],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 32, threads: 10 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "30.4.0",
        names: &[],
        device_ids: &[0xd740, 0xd743, 0xd744],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 32, threads: 10 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "30.4.4",
        names: &["nvl-hx", "nvl-s", "nvl-ul"],
        device_ids: &[0xd740, 0xd743, 0xd744],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 32, threads: 10 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "30.5.0",
        names: &[],
        device_ids: &[0xd741, 0xd742, 0xd745],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 32, threads: 10 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "30.5.1",
        names: &[],
        device_ids: &[0xd741, 0xd742, 0xd745],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 32, threads: 10 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "30.5.4",
        names: &["nvl-h", "nvl-u"],
        device_ids: &[0xd741, 0xd742, 0xd745],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 32, threads: 10 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "35.10.0",
        names: &[],
        device_ids: &[0xd750, 0xd751, 0xd752, 0xd753, 0xd754, 0xd755, 0xd756, 0xd757, 0xd75f, 0xd74a, 0xd74b],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 32, threads: 10 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "35.10.4",
        names: &["nvl-p"],
        device_ids: &[0xd750, 0xd751, 0xd752, 0xd753, 0xd754, 0xd755, 0xd756, 0xd757, 0xd75f, 0xd74a, 0xd74b],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 32, threads: 10 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
    Intel {
        ip: "35.11.0",
        names: &["cri"],
        device_ids: &[0x674c, 0x674d, 0x674e, 0x674f, 0x6750, 0x6751],
        group_bytes: Fact::Undetermined,
        registers: Fact::Known(Grf { count: 32, threads: 8 }),
        large_registers: Fact::Known(Grf { count: 256, threads: 4 }),
        modes: &[
            IntelMode {
                lanes: 16,
                tiles: &[
                    Tile { op: "intel_sub_group_f16_f16_matrix_mad_k16", input: Input::Fp16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_bf16_bf16_matrix_mad_k16", input: Input::Bf16, shape: [8, 16, 16], fact: Fact::Known(()) },
                    Tile { op: "intel_sub_group_tf32_tf32_matrix_mad_k8", input: Input::Tf32, shape: [8, 16, 8], fact: Fact::Known(()) },
                ],
            },
            IntelMode {
                lanes: 32,
                tiles: &[
                ],
            },
        ],
    },
];
