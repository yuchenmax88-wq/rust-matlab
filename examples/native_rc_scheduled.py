#!/usr/bin/env python3
"""Author a synthetic SI RC circuit and explicit NVMNA001 schedule.

This optional stdlib-only input writer contains no numerical solver or result
values. The native Rust CLI is responsible for solving the circuit.
"""
import argparse
import struct
from pathlib import Path


def u64s(words):
    return b"".join(struct.pack("<Q", word) for word in words)


def f64s(words):
    return b"".join(struct.pack("<d", word) for word in words)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    ground, unused = 1, (1 << 64) - 1
    # R 1 ohm; C 1 F with authored initial voltage 0 V; independent
    # current source from ground to node 0, selected PWL overrides 99 A.
    records = (0, 0, ground, unused, unused,
               4, 0, ground, unused, unused,
               2, ground, 0, unused, unused)
    params = (1., 1., 0., 99.)
    drive_ordinals = (2,)
    knots_s = (0., 6.)
    current_a = (1., 7.)
    targets_s = (0., 1., 2., 2.5, 4., 5.5)
    methods = (0, 1, 2, 2, 1, 2)  # Initial, BE, BDF2, BDF2, BE, BDF2
    guess = (0., 0.)  # V(node0), A(capacitor branch); not a solution hint
    header = b"NVMNA001" + u64s((1, len(records) // 5, len(params),
                                len(drive_ordinals), len(knots_s),
                                len(targets_s), len(guess)))
    sections = (header, u64s(records), f64s(params), u64s(drive_ordinals),
                f64s(knots_s), f64s(current_a), f64s(targets_s),
                u64s(methods), f64s(guess))
    with args.output.open("xb") as file:
        for section in sections:
            file.write(section)


if __name__ == "__main__":
    main()
