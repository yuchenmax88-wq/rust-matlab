//! Independent high-precision Decimal Shockley, separate physical absorption,
//! genuine accepted history and actual typed refusal. No product law imports.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
const IS: f64 = 1. / 16.;
const NVT: f64 = 1.;
struct StateRef {
    x: &'static [u64],
    p: [u64; 7],
    kind: u8,
    e: &'static [u64],
}
const FORWARD: &[StateRef] = &[StateRef {
    x: &[0x3ff0000000000000, 0xbff1b7e151628aed],
    p: [
        0x3ff1b7e151628aed,
        0x3ff0000000000000,
        0x3fbb7e151628aed3,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
    ],
    kind: 0,
    e: &[],
}];
const REVERSE: &[StateRef] = &[StateRef {
    x: &[0xbff0000000000000, 0x3ff0a1d2a7274c43],
    p: [
        0x3ff0a1d2a7274c43,
        0x3ff0000000000000,
        0x3fa43a54e4e98864,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
    ],
    kind: 0,
    e: &[],
}];
const ZERO: &[StateRef] = &[StateRef {
    x: &[0x0000000000000000, 0x0000000000000000],
    p: [
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
    ],
    kind: 0,
    e: &[],
}];
const REVERSE_TERMINAL: &[StateRef] = &[StateRef {
    x: &[0x3ff0000000000000, 0xbff0a1d2a7274c43],
    p: [
        0x3ff0a1d2a7274c43,
        0x3ff0000000000000,
        0x3fa43a54e4e98864,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
    ],
    kind: 0,
    e: &[],
}];
const SOURCE_ABSORBS: &[StateRef] = &[StateRef {
    x: &[0x3ff0000000000000, 0x3fec903d5d3aea26],
    p: [
        0x3ff1b7e151628aed,
        0x3ff0000000000000,
        0x3fbb7e151628aed3,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
    ],
    kind: 0,
    e: &[],
}];
const TWO_DIODES: &[StateRef] = &[StateRef {
    x: &[0x3ff0000000000000, 0xbff28156219b918d],
    p: [
        0x3ff28156219b918d,
        0x3ff0000000000000,
        0x3fc40ab10cdc8c64,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
    ],
    kind: 0,
    e: &[],
}];
const MIXED_RCL_FIXED: &[StateRef] = &[
    StateRef {
        x: &[
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
        ],
        p: [
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
        ],
        kind: 0,
        e: &[],
    },
    StateRef {
        x: &[
            0x3fd0000000000000,
            0xbfe8916bc787d031,
            0x3fd0000000000000,
            0x3fd0000000000000,
        ],
        p: [
            0x3fc8916bc787d031,
            0x3fb0000000000000,
            0x3f722d78f0fa061a,
            0x3fb0000000000000,
            0x3fb0000000000000,
            0x3fa0000000000000,
            0x3fa0000000000000,
        ],
        kind: 1,
        e: &[
            0x3fc8916bc787d031,
            0x3fb0000000000000,
            0x3f722d78f0fa061a,
            0x3fa0000000000000,
            0x3fa0000000000000,
            0x3fa0000000000000,
            0x3fa0000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
        ],
    },
    StateRef {
        x: &[
            0x3fe4000000000000,
            0xbffdde455df80e3c,
            0x3fdc000000000000,
            0x3fe8000000000000,
        ],
        p: [
            0x3ff2aaeb5abb08e6,
            0x3fd9000000000000,
            0x3fa15d6b57611cb0,
            0x3fd1800000000000,
            0x3fde000000000000,
            0x3fc9000000000000,
            0x3fd2000000000000,
        ],
        kind: 2,
        e: &[
            0x3ff2aaeb5abb08e6,
            0x3fd9000000000000,
            0x3fa15d6b57611cb0,
            0x3fc5000000000000,
            0x3fd0000000000000,
            0x3fbc000000000000,
            0x3fcc000000000000,
            0x3fd1400000000000,
            0x3fdd000000000000,
            0x3f70000000000000,
            0x3f90000000000000,
        ],
    },
    StateRef {
        x: &[
            0x3fc0000000000000,
            0xbfc910b022db7ae6,
            0xbfee000000000000,
            0x3ff0000000000000,
        ],
        p: [
            0x3f9910b022db7ae6,
            0x3f90000000000000,
            0x3f510b022db7ae68,
            0xbfbe000000000000,
            0x3fc0000000000000,
            0x3f80000000000000,
            0x3fe0000000000000,
        ],
        kind: 2,
        e: &[
            0x3f9910b022db7ae6,
            0x3f90000000000000,
            0x3f510b022db7ae68,
            0xbfc8000000000000,
            0x3fcc000000000000,
            0x3fb2000000000000,
            0xbfb8000000000000,
            0xbfd3c00000000000,
            0x3fbc000000000000,
            0x3fc8800000000000,
            0x3f90000000000000,
        ],
    },
];
const MIXED_RCL_UNEQUAL: &[StateRef] = &[
    StateRef {
        x: &[
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
        ],
        p: [
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
        ],
        kind: 0,
        e: &[],
    },
    StateRef {
        x: &[
            0x3fd0000000000000,
            0xbfe8916bc787d031,
            0x3fd0000000000000,
            0x3fd0000000000000,
        ],
        p: [
            0x3fc8916bc787d031,
            0x3fb0000000000000,
            0x3f722d78f0fa061a,
            0x3fb0000000000000,
            0x3fb0000000000000,
            0x3fa0000000000000,
            0x3fa0000000000000,
        ],
        kind: 1,
        e: &[
            0x3fc8916bc787d031,
            0x3fb0000000000000,
            0x3f722d78f0fa061a,
            0x3fa0000000000000,
            0x3fa0000000000000,
            0x3fa0000000000000,
            0x3fa0000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
        ],
    },
    StateRef {
        x: &[
            0x3fd8000000000000,
            0xbff1347a513dbef7,
            0x3fd0000000000000,
            0x3fdb000000000000,
        ],
        p: [
            0x3fd9ceb779dc9e72,
            0x3fc2000000000000,
            0x3f85d6ef3b93ce3f,
            0x3fb8000000000000,
            0x3fc4400000000000,
            0x3fb2000000000000,
            0x3fb6c80000000000,
        ],
        kind: 3,
        e: &[
            0x3fc9ceb779dc9e72,
            0x3fb2000000000000,
            0x3f75d6ef3b93ce3f,
            0x3fa4000000000000,
            0x3fad900000000000,
            0x3f80000000000000,
            0x3f95e00000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
        ],
    },
];
const MIXED_RC_CURRENT_FIXED: &[StateRef] = &[
    StateRef {
        x: &[0x0000000000000000, 0x0000000000000000],
        p: [
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
        ],
        kind: 0,
        e: &[],
    },
    StateRef {
        x: &[0x3fbef89ea9e63c4a, 0x3fbef89ea9e63c4a],
        p: [
            0x3f9ef89ea9e63c4a,
            0x3f8df9b51cebd2f9,
            0x3f4fdd319f4d2a21,
            0x3f8df9b51cebd2f9,
            0x0000000000000000,
            0x3f7df9b51cebd2f9,
            0x0000000000000000,
        ],
        kind: 1,
        e: &[
            0x3f9ef89ea9e63c4a,
            0x3f8df9b51cebd2f9,
            0x3f4fdd319f4d2a21,
            0x3f7df9b51cebd2f9,
            0x0000000000000000,
            0x3f7df9b51cebd2f9,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
        ],
    },
    StateRef {
        x: &[0x3fa75b3f9bfa8872, 0xbfc63666cf68491f],
        p: [
            0xbf775b3f9bfa8872,
            0x3f610c2fa27db62f,
            0x3f2171428cf9594b,
            0xbf803670c0d0972a,
            0x0000000000000000,
            0x3f510c2fa27db62f,
            0x0000000000000000,
        ],
        kind: 2,
        e: &[
            0xbf775b3f9bfa8872,
            0x3f610c2fa27db62f,
            0x3f2171428cf9594b,
            0xbf79b6a9344c656d,
            0x0000000000000000,
            0xbf5ad8e13553239c,
            0x0000000000000000,
            0xbf91f9b3c48233e4,
            0x0000000000000000,
            0x3f83bcf6c833d09e,
            0x0000000000000000,
        ],
    },
];
const MIXED_RC_CURRENT_UNEQUAL: &[StateRef] = &[
    StateRef {
        x: &[0x0000000000000000, 0x0000000000000000],
        p: [
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
        ],
        kind: 0,
        e: &[],
    },
    StateRef {
        x: &[0x3fbef89ea9e63c4a, 0x3fbef89ea9e63c4a],
        p: [
            0x3f9ef89ea9e63c4a,
            0x3f8df9b51cebd2f9,
            0x3f4fdd319f4d2a21,
            0x3f8df9b51cebd2f9,
            0x0000000000000000,
            0x3f7df9b51cebd2f9,
            0x0000000000000000,
        ],
        kind: 1,
        e: &[
            0x3f9ef89ea9e63c4a,
            0x3f8df9b51cebd2f9,
            0x3f4fdd319f4d2a21,
            0x3f7df9b51cebd2f9,
            0x0000000000000000,
            0x3f7df9b51cebd2f9,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
        ],
    },
    StateRef {
        x: &[0x3fc948d0b83ac18f, 0x3fc4f7e941c35464],
        p: [
            0x3fb2f69c8a2c112b,
            0x3fa3fa6bd06a35f7,
            0x3f66168779532185,
            0x3fa09164cc58ba47,
            0x0000000000000000,
            0x3f93fa6bd06a35f7,
            0x0000000000000000,
        ],
        kind: 3,
        e: &[
            0x3fa2f69c8a2c112b,
            0x3f93fa6bd06a35f7,
            0x3f56168779532185,
            0x3f88f7fd125e8272,
            0x0000000000000000,
            0x3f7055990ca5e43a,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
        ],
    },
];
const WIDE: &[StateRef] = &[StateRef {
    x: &[0x3fd0000000000000, 0xbfd122d78f0fa062],
    p: [
        0x3fb122d78f0fa062,
        0x3fb0000000000000,
        0x3f722d78f0fa061a,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
    ],
    kind: 0,
    e: &[],
}];
const SMALL_V: f64 = f64::from_bits(0x1a70000000000000);
const SMALL_CURRENT: f64 = f64::from_bits(0x1a7b7e151628aed3);
const BIG_V: f64 = f64::from_bits(0x6bb0000000000000);
const BIG_CURRENT: f64 = f64::from_bits(0x6bbb7e151628aed3);
fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 1 << 30,
        work_credits: 100_000_000_000,
        payload_bytes: 512 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 1,
        owners: 96,
        reservations: 48,
        pins: 128,
        metadata_bytes: 2_000_000,
    }
}
fn gm(n: u64) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: n.min(32),
        max_iterations: 128,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn policy() -> NativeMnaNonlinearPolicyV1 {
    NativeMnaNonlinearPolicyV1 {
        direction_profile: NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement,
        tolerance: NativeMnaCorrectionToleranceV1 {
            absolute_a: 1e-14,
            absolute_v: 1e-14,
        },
        scales: NativeMnaMeritScaleV1 {
            scale_a: 1.,
            scale_v: 1.,
        },
        initial_damping: 1.,
        minimum_damping: 0.5,
        max_accepted_iterations: 8,
        max_backtracks_per_direction: 4,
    }
}
fn near(a: f64, b: f64) {
    assert!(
        a.is_finite() && (a - b).abs() <= 256. * f64::EPSILON * b.abs(),
        "{a:?} expected {b:?}"
    );
}
fn vec_bits(a: &[u64]) -> Vec<f64> {
    a.iter().copied().map(f64::from_bits).collect()
}
fn check_physical(p: NativeMnaPhysicalReceiptV1, w: &StateRef, count: u64, mult: f64) {
    let d = p
        .diode
        .expect("actual separate diode physical contribution");
    assert_eq!(d.device_count, count);
    assert!(d.absorbed_w >= 0. && d.absorbed_w.is_finite());
    let values = [
        p.source_delivered_w,
        p.resistor_absorbed_w,
        d.absorbed_w,
        p.capacitor_absorbed_w,
        p.inductor_absorbed_w,
        p.capacitor_stored_j,
        p.inductor_stored_j,
    ];
    for (a, b) in values.into_iter().zip(w.p.map(f64::from_bits)) {
        near(a, b * mult);
    }
    assert!(
        p.power_balance_w.abs()
            <= 64. * f64::EPSILON * values[..5].iter().map(|x| x.abs()).sum::<f64>()
    );
    for rel in [
        p.max_kcl_relative,
        p.max_voltage_source_relative,
        p.max_storage_relative,
    ] {
        assert!(rel.is_finite() && (0. ..=64. * f64::EPSILON).contains(&rel));
    }
    let (energy, left) = match p.energy {
        None => {
            assert_eq!(w.kind, 0);
            assert_eq!(d.interval_work_j, None);
            return;
        }
        Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) => {
            assert_eq!(w.kind, 1);
            assert!(
                e.energy_balance_j.abs() <= e.energy_allowance_j
                    && e.max_storage_energy_defect_j <= e.energy_allowance_j
            );
            (
                [
                    e.source_work_j,
                    e.resistor_work_j,
                    d.interval_work_j.unwrap(),
                    e.capacitor_change_j,
                    e.inductor_change_j,
                    e.capacitor_be_damping_j,
                    e.inductor_be_damping_j,
                    0.,
                    0.,
                    0.,
                    0.,
                ],
                7,
            )
        }
        Some(NativeRlcIntervalEnergyV1::Bdf2(e)) => {
            assert_eq!(w.kind, 2);
            assert!(
                e.energy_balance_j.abs() <= e.energy_allowance_j
                    && e.max_storage_energy_defect_j <= e.energy_allowance_j
                    && e.max_g_identity_defect_j <= e.energy_allowance_j
            );
            (
                [
                    e.source_work_j,
                    e.resistor_work_j,
                    d.interval_work_j.unwrap(),
                    e.capacitor_change_j,
                    e.inductor_change_j,
                    e.capacitor_discrete_defect_j,
                    e.inductor_discrete_defect_j,
                    e.capacitor_g_change_j,
                    e.inductor_g_change_j,
                    e.capacitor_g_dissipation_j,
                    e.inductor_g_dissipation_j,
                ],
                11,
            )
        }
        Some(NativeRlcIntervalEnergyV1::VariableBdf2(e)) => {
            assert_eq!(w.kind, 3);
            assert!(
                e.energy_balance_j.abs() <= e.energy_allowance_j
                    && e.max_storage_energy_defect_j <= e.energy_allowance_j
            );
            (
                [
                    e.source_work_j,
                    e.resistor_work_j,
                    d.interval_work_j.unwrap(),
                    e.capacitor_change_j,
                    e.inductor_change_j,
                    e.capacitor_discrete_defect_j,
                    e.inductor_discrete_defect_j,
                    0.,
                    0.,
                    0.,
                    0.,
                ],
                7,
            )
        }
    };
    for (&a, &b) in energy[..left].iter().zip(&w.e[..left]) {
        near(a, f64::from_bits(b) * mult);
    }
    assert!(d.interval_work_j.is_some_and(|v| v.is_finite() && v >= 0.));
}
fn check_state(x: &[f64], r: NativeMnaTransientAcceptanceReceiptV1, w: &StateRef) {
    assert_eq!(x.len(), w.x.len());
    for (&a, &b) in x.iter().zip(w.x) {
        near(a, f64::from_bits(b));
    }
    assert_eq!(r.physical.descriptor.x_owner_id, r.state.x_owner_id);
    assert_eq!(r.nonlinear.final_x_owner_id, r.state.x_owner_id);
    assert_eq!(
        r.nonlinear.policy.direction_profile,
        policy().direction_profile
    );
    check_physical(r.physical.physical, w, 1, 1.);
}
fn released(ctx: &ResourceContextV1) {
    let s = ctx.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations
        ),
        (0, 0, 0, 0, 0)
    );
}
#[test]
fn diode_physical_signed_power_forward_reverse_and_separate_losses() {
    let l = limits();
    let (ctx, mut permit) =
        create_native_mna_transient_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    for (reference, reverse, inject, two) in [
        (FORWARD, false, 0., false),
        (REVERSE, false, 0., false),
        (ZERO, false, 0., false),
        (REVERSE_TERMINAL, true, 0., false),
        (SOURCE_ABSORBS, false, 2., false),
        (TWO_DIODES, false, 0., true),
    ] {
        let w = &reference[0];
        let x = vec_bits(w.x);
        let (a, b) = if reverse { (1, 0) } else { (0, 1) };
        let mut rec = vec![6, a, b, X, X, 0, 0, 1, X, X, 1, 0, 1, X, X];
        let mut par = vec![IS, NVT, 1., x[0]];
        if inject != 0. {
            rec.extend([2, 1, 0, X, X]);
            par.push(inject);
        }
        if two {
            rec.extend([6, b, a, X, X]);
            par.extend([IS * 2., NVT * 2.]);
        }
        let records = job.import_u64(&rec, &NO).unwrap().0;
        let params = job.import_f64(&par, &NO).unwrap().0;
        let source = job
            .bind_native_mna_source_v1(1, &records, &params, &NO)
            .unwrap();
        let shape = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
        assert_eq!(shape.receipt().source.unknowns, 2);
        let exact = job.import_f64(&x, &NO).unwrap().0;
        let e = job
            .evaluate_native_mna_mode_v1(&shape, &exact, NativeMnaEvaluationModeV1::Initial, &NO)
            .unwrap();
        let ph = job.audit_native_mna_physical_v1(&e, &NO).unwrap().physical;
        check_physical(ph, w, if two { 2 } else { 1 }, 1.);
        println!("diode direct fixed actual {:?} {:?}", x, ph);
        drop(e);
        let (accepted, r) = job
            .accept_native_mna_initial_v1(&mut permit, &shape, &exact, 0., gm(2), policy(), &NO)
            .unwrap();
        // This explicit exact known candidate is initial isolation, not a prediction.
        for (&got, &want) in accepted.as_slice().iter().zip(&x) {
            near(got, want);
        }
        assert_eq!(r.state.x_owner_id, r.physical.descriptor.x_owner_id);
        check_physical(r.physical.physical, w, if two { 2 } else { 1 }, 1.);
    }
    released(&ctx);
}
#[test]
fn diode_actual_kcl_and_checked_power_refusals() {
    let l = limits();
    let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    {
        // Correct source voltage 1 V, but missing real diode + R current.
        // This direct iterate is physically incorrect; audit must not trust F/J cache.
        let records = job
            .import_u64(&[6, 0, 1, X, X, 0, 0, 1, X, X, 1, 0, 1, X, X], &NO)
            .unwrap()
            .0;
        let params = job.import_f64(&[IS, NVT, 1., 1.], &NO).unwrap().0;
        let src = job
            .bind_native_mna_source_v1(1, &records, &params, &NO)
            .unwrap();
        let shape = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let wrong = job.import_f64(&[1., 0.], &NO).unwrap().0;
        let e = job
            .evaluate_native_mna_mode_v1(&shape, &wrong, NativeMnaEvaluationModeV1::Initial, &NO)
            .unwrap();
        let er = job.audit_native_mna_physical_v1(&e, &NO).unwrap_err();
        assert_eq!(er.stage, NativeMnaPhysicalAuditStageV1::Kcl);
        assert_eq!(er.index, Some(0));
        assert!(matches!(
            er.cause,
            NativeMnaPhysicalAuditCauseV1::Physics {
                code: NativeRlcPhysicsCodeV1::Kcl,
                ..
            }
        ));
    }
    for (v, i) in [(SMALL_V, SMALL_CURRENT), (BIG_V, BIG_CURRENT)] {
        // Law and derivative representable (q=1, Is=nVT=V), but true
        // nonzero V*I is beyond IEEE binary64 power range. Diode first ensures
        // typed device 0 is genuine diode accounting rather than source work.
        let records = job
            .import_u64(&[6, 0, 1, X, X, 1, 0, 1, X, X], &NO)
            .unwrap()
            .0;
        let params = job.import_f64(&[v, v, v], &NO).unwrap().0;
        let src = job
            .bind_native_mna_source_v1(1, &records, &params, &NO)
            .unwrap();
        let shape = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let x = job.import_f64(&[v, -i], &NO).unwrap().0;
        let e = job
            .evaluate_native_mna_mode_v1(&shape, &x, NativeMnaEvaluationModeV1::Initial, &NO)
            .unwrap();
        let er = job.audit_native_mna_physical_v1(&e, &NO).unwrap_err();
        assert_eq!(er.stage, NativeMnaPhysicalAuditStageV1::Device);
        assert_eq!(er.index, Some(0));
        assert!(
            matches!(
                er.cause,
                NativeMnaPhysicalAuditCauseV1::Physics {
                    code: NativeRlcPhysicsCodeV1::Power,
                    ..
                }
            ),
            "{er:?}"
        );
    }
    released(&ctx);
}
#[test]
fn diode_existing_scaled_law_typed_domain_boundaries() {
    let l = limits();
    let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    use NativeMnaEvaluationPhysicsCodeV1 as C;
    let min = f64::from_bits(1);
    for (v, is, nvt, want) in [
        (min, 1., f64::MAX, C::DiodeBiasQuotientErasure),
        (0.125, min, 1., C::DiodeCurrentErasure),
        (-1000., 1., 1., C::DiodeDerivativeArithmetic),
        (1000., 1., 1., C::DiodeCurrentArithmetic),
        (10000., 1., 1., C::DiodeExponentialScaleArithmetic),
    ] {
        let records = job.import_u64(&[6, 0, 1, X, X], &NO).unwrap().0;
        let params = job.import_f64(&[is, nvt], &NO).unwrap().0;
        let source = job
            .bind_native_mna_source_v1(1, &records, &params, &NO)
            .unwrap();
        let shape = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
        let x = job.import_f64(&[v], &NO).unwrap().0;
        let err = match job.evaluate_native_mna_v1(&shape, &x, &NO) {
            Ok(_) => panic!("actual extreme law unexpectedly accepted v={v:e}"),
            Err(e) => e,
        };
        assert!(
            matches!(err,NativeMnaErrorV1::Physics{code,record:Some(0),..} if code==want),
            "{err:?}"
        );
    }
    released(&ctx);
}
fn driven_history(rc_only: bool, times: &[f64], amps: &[f64], refs: &[StateRef]) {
    let l = limits();
    let (ctx, mut permit) =
        create_native_mna_driven_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    {
        let (record, param) = if rc_only {
            (
                vec![2, 1, 0, X, X, 0, 0, 1, X, X, 6, 0, 1, X, X, 4, 0, 1, X, X],
                vec![99., 1., IS, NVT, 1., 0.],
            )
        } else {
            (
                vec![
                    1, 0, 1, X, X, 0, 0, 1, X, X, 6, 0, 1, X, X, 4, 0, 1, X, X, 5, 0, 1, X, X,
                ],
                vec![99., 1., IS, NVT, 1., 0., 1., 0.],
            )
        };
        let n = refs[0].x.len() as u64;
        let rec = job.import_u64(&record, &NO).unwrap().0;
        let par = job.import_f64(&param, &NO).unwrap().0;
        let src = job.bind_native_mna_source_v1(1, &rec, &par, &NO).unwrap();
        let shape = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ord = job.import_u64(&[0], &NO).unwrap().0;
        let knots = job.import_f64(times, &NO).unwrap().0;
        let table = job.import_f64(amps, &NO).unwrap().0;
        let (program, _) = job
            .bind_native_mna_drive_program_v1(&shape, &ord, &knots, &table, &NO)
            .unwrap();
        let guess = job.import_f64(&vec_bits(refs[0].x), &NO).unwrap().0;
        let (mut older, ir) = job
            .accept_native_mna_driven_initial_v1(
                &mut permit,
                &shape,
                &guess,
                &program,
                times[0],
                gm(n),
                policy(),
                &NO,
            )
            .unwrap();
        check_state(older.as_slice(), ir.acceptance, &refs[0]);
        println!("actual diode Initial {:?}", older.as_slice());
        let (mut prev, be) = job
            .accept_native_mna_driven_be_v1(
                &mut permit,
                &shape,
                older.values(),
                &program,
                &older,
                times[1],
                gm(n),
                policy(),
                &NO,
            )
            .unwrap_or_else(|e| panic!("genuine BE refusal after 1 accepted state: {e:#?}"));
        check_state(prev.as_slice(), be.acceptance, &refs[1]);
        println!("actual diode BE {:?}", prev.as_slice());
        for k in 2..times.len() {
            let (next, r) = job
                .accept_native_mna_driven_bdf2_v1(
                    &mut permit,
                    &shape,
                    prev.values(),
                    &program,
                    &prev,
                    &older,
                    times[k],
                    gm(n),
                    policy(),
                    &NO,
                )
                .unwrap_or_else(|e| {
                    panic!("genuine BDF2 refusal after {k} accepted states: {e:#?}")
                });
            assert_eq!(
                (r.previous_lineage_id, r.older_lineage_id),
                (
                    prev.descriptor().state.lineage_id,
                    older.descriptor().state.lineage_id
                )
            );
            check_state(next.as_slice(), r.acceptance.acceptance, &refs[k]);
            println!("actual diode BDF2 {:?} at {}", next.as_slice(), times[k]);
            older = prev;
            prev = next;
        }
    }
    released(&ctx);
}
#[test]
fn diode_driven_rcl_fixed_bdf2_current_predictor() {
    driven_history(
        false,
        &[0., 1., 2., 3.],
        &[0., 0.25, 0.625, 0.125],
        MIXED_RCL_FIXED,
    );
}
#[test]
fn diode_driven_rcl_unequal_bdf2_current_predictor() {
    driven_history(false, &[0., 1., 1.5], &[0., 0.25, 0.375], MIXED_RCL_UNEQUAL);
}
#[test]
fn diode_driven_rc_current_fixed_bdf2_real_nonlinear() {
    driven_history(
        true,
        &[0., 1., 2.],
        &[0., 0.25, -0.125],
        MIXED_RC_CURRENT_FIXED,
    );
}
#[test]
fn diode_driven_rc_current_unequal_bdf2_real_nonlinear() {
    driven_history(
        true,
        &[0., 1., 1.5],
        &[0., 0.25, 0.375],
        MIXED_RC_CURRENT_UNEQUAL,
    );
}
#[test]
#[ignore = "explicit independent real 100k connected diode physical equilibrium"]
fn diode_100k_accepted_equilibrium() {
    const N: u64 = 100_000;
    let l = limits();
    let (ctx, mut permit) =
        create_native_mna_transient_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    {
        let mut rec = Vec::with_capacity(5 * (4 * N - 1) as usize);
        let mut par = Vec::with_capacity((5 * N - 1) as usize);
        let w = &WIDE[0];
        let root = f64::from_bits(w.x[0]);
        let current = f64::from_bits(w.x[1]);
        for k in 0..N {
            rec.extend([1, k, N, X, X, 0, k, N, X, X, 6, k, N, X, X]);
            par.extend([root, 1., IS, NVT]);
        }
        for k in 1..N {
            rec.extend([0, k - 1, k, X, X]);
            par.push(1.);
        }
        let records = job.import_u64(&rec, &NO).unwrap().0;
        drop(rec);
        let params = job.import_f64(&par, &NO).unwrap().0;
        drop(par);
        let src = job
            .bind_native_mna_source_v1(N, &records, &params, &NO)
            .unwrap();
        let shape = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let s = shape.receipt().source;
        assert_eq!((s.nodes, s.devices, s.unknowns), (N, 4 * N - 1, 2 * N));
        let mut v = vec![root; N as usize];
        v.resize(2 * N as usize, current);
        let x = job.import_f64(&v, &NO).unwrap().0;
        drop(v);
        let (state, r) = job
            .accept_native_mna_initial_v1(&mut permit, &shape, &x, 0., gm(2 * N), policy(), &NO)
            .unwrap();
        assert_eq!(state.as_slice().len(), 2 * N as usize);
        for (i, &a) in state.as_slice().iter().enumerate() {
            near(a, if i < N as usize { root } else { current });
        }
        check_physical(r.physical.physical, w, N, N as f64);
        println!(
            "actual diode wide n={} devices={} unknowns={} physical {:?} work={} peak={}",
            s.nodes,
            s.devices,
            s.unknowns,
            r.physical.physical,
            ctx.snapshot().unwrap().work_spent,
            ctx.snapshot().unwrap().peak_resident_bytes
        );
    }
    released(&ctx);
}
