"""Runs one probe with the compiler and the simulator of OpenMaix-V.

The first argument is the folder of OpenMaix-V. Prints one line with the error if the probe fails.
"""

import struct
import subprocess
import sys

folder, probe, *args = sys.argv[1:]
sys.path.insert(0, folder)

from optional.device_sim import evaluate, plan  # noqa: E402
from optional.graph import build  # noqa: E402
from optional.graph_trace import trace  # noqa: E402
from tools.control import eu_name, pack, unpack  # noqa: E402

INPUTS = 256
OUTPUTS = 128
BF16_ONE = b"\x80\x3f"
FP32_ONE = struct.pack("<f", 1)
FP8_ONE = b"\x38"
# The parameters start with zeros.
ZEROS = bytes(512)

# For each pair of types: the operation, its weight and scale inputs, and their bytes.
PRODUCTS = {
    ("bf16", "bf16"): (
        "project",
        f"bf16 {OUTPUTS * INPUTS}",
        BF16_ONE * OUTPUTS * INPUTS,
        "f32 256",
        ZEROS + FP32_ONE * OUTPUTS,
    ),
    ("bf16", "nvfp4"): (
        "fp4.f32",
        f"u8 {OUTPUTS * INPUTS // 2}",
        b"\x22" * (OUTPUTS * INPUTS // 2),
        f"u8 {512 + OUTPUTS * INPUTS // 16}",
        ZEROS + FP8_ONE * (OUTPUTS * INPUTS // 16),
    ),
    ("bf16", "int4"): (
        "g128.f32",
        f"u8 {OUTPUTS * INPUTS // 2}",
        b"\x11" * (OUTPUTS * INPUTS // 2),
        f"u8 {512 + OUTPUTS * INPUTS // 128 * 4}",
        ZEROS + FP32_ONE * (OUTPUTS * INPUTS // 128),
    ),
}


def version():
    command = ["git", "-C", folder, "rev-parse", "--short=12", "HEAD"]
    return [subprocess.run(command, check=True, capture_output=True, text=True).stdout.strip()]


def products():
    return [" ".join(pair) for pair in PRODUCTS]


def matmul(value, weight):
    operation, weight_type, weights, scale_type, scales = PRODUCTS[value, weight]
    image = build(
        f"input X bf16 {INPUTS}\ninput W {weight_type}\ninput S {scale_type}\n"
        f"{operation} Y X W S\nreturn Y"
    )
    result = evaluate(plan(image), BF16_ONE * INPUTS + weights + scales)
    if result != struct.pack("<f", INPUTS) * OUTPUTS:
        raise ValueError(f"{operation} gives a wrong result")
    if "CONV" not in {event["unit"] for event in trace(image)["events"]}:
        raise ValueError(f"{operation} does not use CONV")
    return [f"{operation} gives {INPUTS}"]


def units():
    words = [pack("LDI", {"eu": unit, "address": 0, "value": 0}) for unit in range(16)]
    return [eu_name(unpack(word)["values"]["eu"]) for word in words]


try:
    probes = {"version": version, "products": products, "matmul": matmul, "units": units}
    print(*probes[probe](*args), sep="\n")
except Exception as error:
    lines = str(error).splitlines() or [""]
    print(f"error: {type(error).__name__}: {lines[0]}")
    sys.exit(1)
