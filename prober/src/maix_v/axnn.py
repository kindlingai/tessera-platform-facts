"""Runs one AXDSL kernel in the axnn simulator.

Prints the hardware units that the kernel used, or one line with the error.
"""

import json
import os
import sys

report = os.fdopen(os.dup(1), "w")
quiet = os.open(os.devnull, os.O_WRONLY)
os.dup2(quiet, 1)
os.dup2(quiet, 2)
os.chdir(os.path.dirname(os.path.abspath(__file__)))

import axnn.dsl as ax  # noqa: E402
import torch  # noqa: E402

SIMULATOR = {"run_mode": ax.RunMode.CRUN, "enable_cache": False}
TORCH = {
    "fp32": torch.float32,
    "bf16": torch.bfloat16,
    "fp16": torch.float16,
    "fp8_e4m3": torch.float8_e4m3fn,
    "fp8_e5m2": torch.float8_e5m2,
    "mxfp8_e4m3": torch.float8_e4m3fn,
    "int16": torch.int16,
    "int8": torch.int8,
    "uint8": torch.uint8,
    "int4": torch.int8,
}


@ax.builder(**SIMULATOR)
def multiply(x, w, r):
    ax.dsl.store(ax.dsl.matmul(ax.dsl.load(x), ax.dsl.load(w), transposed=True, output_dtype=ax.fp32), r=r)
    return r


@ax.builder(**SIMULATOR)
def multiply_int4(x, w, r):
    weight = ax.dsl.cast(ax.dsl.load(w), dtype=ax.int4)
    ax.dsl.store(ax.dsl.matmul(ax.dsl.load(x), weight, transposed=True, output_dtype=ax.fp32), r=r)
    return r


@ax.builder(**SIMULATOR)
def multiply_scaled(x, w, s, r):
    product = ax.dsl.matmul(
        ax.dsl.load(x), ax.dsl.load(w), w_scale=ax.dsl.load(s), transposed=True, output_dtype=ax.fp32
    )
    ax.dsl.store(product, r=r)
    return r


@ax.builder(**SIMULATOR)
def square(x, r):
    value = ax.dsl.load(x)
    ax.dsl.store(ax.dsl.mul(value, value), r=r)
    return r


@ax.builder(**SIMULATOR)
def copy(x, r):
    ax.dsl.store(ax.dsl.load(x), r=r)
    return r


def matmul(value, weight, size):
    size = int(size)
    ones = torch.ones(size, size)
    x = ones.to(TORCH[value])
    r = torch.zeros(size, size)
    if weight in ("mxfp4", "nvfp4"):
        # Each byte holds two values. The code for 1.0 is 2.
        w = torch.full((size, size // 2), 0x22, dtype=torch.uint8).view(torch.float4_e2m1fn_x2)
    else:
        w = ones.to(TORCH[weight])
    if weight.startswith("mx"):
        scale = torch.ones(size, size // 32).to(torch.float8_e8m0fnu)
        multiply_scaled[1](x, w, scale, r)
    elif weight == "nvfp4":
        scale = torch.ones(size, size // 16).to(torch.float8_e4m3fn)
        multiply_scaled[1](x, w, scale, r)
    elif weight == "int4":
        multiply_int4[1](x, w, r)
    else:
        multiply[1](x, w, r)
    return r, size


def elementwise(size):
    size = int(size)
    r = torch.zeros(size, size)
    square[1](torch.ones(size, size), r)
    return r, 1


def buffer(size):
    x = torch.ones(int(size) // 64, 64, dtype=torch.uint8)
    r = torch.zeros_like(x)
    copy[1](x, r)
    return r, 1


def units():
    with open("output/simulator_cycle_trace.json") as file:
        events = json.load(file)["traceEvents"]
    return sorted({e["tid"] for e in events if e.get("ph") == "X" and e["tid"].endswith(".CORE")})


def main(probe, *args):
    if probe == "version":
        from importlib.metadata import version

        return [version("axnn")]
    ax.init(chip_num=1, core_num=1)
    result, expected = {"matmul": matmul, "elementwise": elementwise, "buffer": buffer}[probe](*args)
    if not bool((result == expected).all()):
        raise ValueError(f"wrong result: {result.unique()[:4].tolist()}, not {expected}")
    return units()


try:
    print(*main(*sys.argv[1:]), sep="\n", file=report)
except Exception as error:
    lines = str(error).splitlines() or [""]
    print(f"error: {type(error).__name__}: {lines[0]}", file=report)
    report.flush()
    sys.exit(1)
