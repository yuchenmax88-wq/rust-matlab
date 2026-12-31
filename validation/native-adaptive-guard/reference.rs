const PULSE_UP: Ref = Ref {
    times: [
        f64::from_bits(0x0000000000000000),
        f64::from_bits(0x3fd0000000000000),
        f64::from_bits(0x3fe0000000000000),
    ],
    states: [
        [
            f64::from_bits(0x3ff0000000000000),
            f64::from_bits(0xc000000000000000),
            f64::from_bits(0x3ff0000000000000),
        ],
        [
            f64::from_bits(0x4008000000000000),
            f64::from_bits(0xc013000000000000),
            f64::from_bits(0x3ffc000000000000),
        ],
        [
            f64::from_bits(0x4014000000000000),
            f64::from_bits(0xc020000000000000),
            f64::from_bits(0x4008000000000000),
        ],
    ],
    coarse: [
        f64::from_bits(0x4014000000000000),
        f64::from_bits(0xc021000000000000),
        f64::from_bits(0x400c000000000000),
    ],
    error: f64::from_bits(0x3fe0000000000000),
};
const PULSE_DOWN: Ref = Ref {
    times: [
        f64::from_bits(0x3fe0000000000000),
        f64::from_bits(0x3fe8000000000000),
        f64::from_bits(0x3ff0000000000000),
    ],
    states: [
        [
            f64::from_bits(0x4014000000000000),
            f64::from_bits(0xc020000000000000),
            f64::from_bits(0x4008000000000000),
        ],
        [
            f64::from_bits(0x4008000000000000),
            f64::from_bits(0xc01b000000000000),
            f64::from_bits(0x400e000000000000),
        ],
        [
            f64::from_bits(0x3ff0000000000000),
            f64::from_bits(0xc014000000000000),
            f64::from_bits(0x4010000000000000),
        ],
    ],
    coarse: [
        f64::from_bits(0x3ff0000000000000),
        f64::from_bits(0xc012000000000000),
        f64::from_bits(0x400c000000000000),
    ],
    error: f64::from_bits(0x3fe0000000000000),
};
const INTERIOR_BRANCH: Ref = Ref {
    times: [
        f64::from_bits(0x0000000000000000),
        f64::from_bits(0x3fe0000000000000),
        f64::from_bits(0x3ff0000000000000),
    ],
    states: [
        [
            f64::from_bits(0x400c000000000000),
            f64::from_bits(0xc012000000000000),
            f64::from_bits(0x3ff0000000000000),
        ],
        [
            f64::from_bits(0x4004000000000000),
            f64::from_bits(0xc013000000000000),
            f64::from_bits(0x4002000000000000),
        ],
        [
            f64::from_bits(0x3ff8000000000000),
            f64::from_bits(0xc012000000000000),
            f64::from_bits(0x4008000000000000),
        ],
    ],
    coarse: [
        f64::from_bits(0x3ff8000000000000),
        f64::from_bits(0xc010000000000000),
        f64::from_bits(0x4004000000000000),
    ],
    error: f64::from_bits(0x3fe0000000000000),
};
const MANUAL_HIT: Ref = Ref {
    times: [
        f64::from_bits(0x0000000000000000),
        f64::from_bits(0x3fc0000000000000),
        f64::from_bits(0x3fd0000000000000),
    ],
    states: [
        [
            f64::from_bits(0x3ff0000000000000),
            f64::from_bits(0xc000000000000000),
            f64::from_bits(0x3ff0000000000000),
        ],
        [
            f64::from_bits(0x4000000000000000),
            f64::from_bits(0xc00a000000000000),
            f64::from_bits(0x3ff4000000000000),
        ],
        [
            f64::from_bits(0x4008000000000000),
            f64::from_bits(0xc012800000000000),
            f64::from_bits(0x3ffa000000000000),
        ],
    ],
    coarse: [
        f64::from_bits(0x4008000000000000),
        f64::from_bits(0xc013000000000000),
        f64::from_bits(0x3ffc000000000000),
    ],
    error: f64::from_bits(0x3fc0000000000000),
};
const REJECTED_RAMP: Ref = Ref {
    times: [
        f64::from_bits(0x0000000000000000),
        f64::from_bits(0x3fe0000000000000),
        f64::from_bits(0x3ff0000000000000),
    ],
    states: [
        [
            f64::from_bits(0x3ff0000000000000),
            f64::from_bits(0xc000000000000000),
            f64::from_bits(0x3ff0000000000000),
        ],
        [
            f64::from_bits(0x4008000000000000),
            f64::from_bits(0xc016000000000000),
            f64::from_bits(0x4004000000000000),
        ],
        [
            f64::from_bits(0x4014000000000000),
            f64::from_bits(0xc024000000000000),
            f64::from_bits(0x4014000000000000),
        ],
    ],
    coarse: [
        f64::from_bits(0x4014000000000000),
        f64::from_bits(0xc026000000000000),
        f64::from_bits(0x4018000000000000),
    ],
    error: f64::from_bits(0x3ff0000000000000),
};
