//! N2d9 independent direct native diode resource proof, not a solve or wire
//! claim. Reverse-biased diode Is=1,nVt=1 at -64 V rounds current to -1 A.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::{
    native_physics::*,
    native_physics_series::*,
    resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*},
};
use std::{path::Path, sync::atomic::AtomicBool};
static NO: AtomicBool = AtomicBool::new(false);
const MAX: u64 = u64::MAX;
const WORK: u128 = 1_000_000;
fn limits(workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 2 << 20,
        work_credits: WORK,
        payload_bytes: 1 << 20,
        disk_bytes: 0,
        workers,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 64,
        pins: 64,
        reservations: 32,
        metadata_bytes: 1_000_000,
    }
}
fn live(c: &ResourceContextV1) -> (u64, u64, u32, u32, u32) {
    let s = c.snapshot().unwrap();
    (
        s.committed_bytes,
        s.pending_bytes,
        s.live_owners,
        s.live_pin_slots,
        s.live_reservations,
    )
}
fn rec(tag: u64) -> [u64; 15] {
    [tag, 0, 1, MAX, MAX, 1, 0, 1, MAX, MAX, 0, 0, 1, MAX, MAX]
}
fn no_leak(
    c: &ResourceContextV1,
    before: ResourceContextSnapshotV1,
    j: &JobBudgetV1,
    jb: ResourceJobSnapshotV1,
    paid: u128,
    allocated: u64,
) {
    let after = c.snapshot().unwrap();
    // Actual audit allocates exactly two temporary roles for one node (32+8).
    // No hidden diode owner or buffer may raise the genuine resident peak.
    assert_eq!(
        after.peak_resident_bytes,
        before
            .peak_resident_bytes
            .max(before.committed_bytes + if allocated == 2 { 40 } else { 0 })
    );
    assert_eq!(after.work_spent - before.work_spent, paid);
    assert_eq!(j.snapshot().unwrap().work_spent - jb.work_spent, paid);
    assert_eq!(
        (
            after.committed_bytes,
            after.pending_bytes,
            after.live_owners,
            after.live_pin_slots,
            after.live_reservations,
            after.payload_spent,
            after.health
        ),
        (
            before.committed_bytes,
            before.pending_bytes,
            before.live_owners,
            before.live_pin_slots,
            before.live_reservations,
            before.payload_spent,
            before.health
        )
    );
    assert_eq!(
        (
            after.allocator_attempts - before.allocator_attempts,
            after.allocator_returns - before.allocator_returns
        ),
        (allocated, allocated)
    );
}
#[test]
fn diode_actual_distinct_physical_loss_and_three_modes_paid() {
    for diode in [false, true] {
        let c = create_resource_context_v1(ResourceRequestV1::ExplicitV1(limits(1)), slots(), &NO)
            .unwrap();
        let j = c.open_job(limits(1), &NO).unwrap();
        {
            let raw = j
                .import_u64(&rec(if diode { 6 } else { 2 }), &NO)
                .unwrap()
                .0;
            let p = j
                .import_f64(
                    if diode {
                        &[1., 1., -64., 64.]
                    } else {
                        &[-1., -64., 64.]
                    },
                    &NO,
                )
                .unwrap()
                .0;
            let src = j.bind_native_mna_source_v1(1, &raw, &p, &NO).unwrap();
            assert_eq!(
                (
                    src.receipt().descriptor.unknowns,
                    src.receipt().descriptor.branch_unknowns
                ),
                (2, 1)
            );
            let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
            let x = j.import_f64(&[-64., 2.], &NO).unwrap().0;
            // Both histories intentionally alias the authenticated actual state.
            for (mode, tariff, history) in [
                (NativeMnaEvaluationModeV1::Initial, 256u128, false),
                (
                    NativeMnaEvaluationModeV1::BackwardEuler {
                        h: 1.,
                        previous: &x,
                    },
                    320,
                    true,
                ),
                (
                    NativeMnaEvaluationModeV1::Bdf2 {
                        h: 1.,
                        previous_h: 1.,
                        previous: &x,
                        older: &x,
                    },
                    640,
                    true,
                ),
                (
                    NativeMnaEvaluationModeV1::Bdf2 {
                        h: 1.,
                        previous_h: 2.,
                        previous: &x,
                        older: &x,
                    },
                    512,
                    true,
                ),
            ] {
                let e = j.evaluate_native_mna_mode_v1(&a, &x, mode, &NO).unwrap();
                assert_eq!(e.residual().as_slice(), &[0., 0.]);
                let before = c.snapshot().unwrap();
                let jb = j.snapshot().unwrap();
                let r = j.audit_native_mna_physical_v1(&e, &NO).unwrap();
                assert_eq!(r.descriptor, e.receipt().descriptor);
                assert_eq!(r.actual_capacity_bytes, [32, 8]);
                assert_eq!(r.requested_bytes, [32, 8]);
                let expected =
                    3 * 16 + 3 * tariff + 3 + 1 + if diode { 256 + 3 * 64 + 256 } else { 0 };
                assert_eq!(
                    (r.work.authorized, r.work.actions),
                    (expected, if diode { 15 } else { 10 })
                );
                assert_eq!(
                    r.work.prepaid,
                    r.work.authorized + u128::from(r.work.unused)
                );
                assert_eq!(
                    r.distinct_history_bytes,
                    if history {
                        u128::from(x.capacity_bytes())
                    } else {
                        0
                    }
                );
                let ph = r.physical;
                assert_eq!(
                    (
                        ph.source_delivered_w,
                        ph.resistor_absorbed_w,
                        ph.capacitor_absorbed_w,
                        ph.inductor_absorbed_w,
                        ph.power_balance_w,
                        ph.max_kcl_a
                    ),
                    (if diode { 128. } else { 64. }, 64., 0., 0., 0., 0.)
                );
                if diode {
                    let d = ph.diode.expect("actual diode category");
                    assert_eq!(d.device_count, 1);
                    assert_eq!(d.absorbed_w, 64.);
                    assert_eq!(d.interval_work_j, history.then_some(64.));
                } else {
                    assert_eq!(ph.diode, None);
                }
                let energy = match ph.energy {
                    Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) => {
                        Some((e.source_work_j, e.resistor_work_j, e.energy_balance_j))
                    }
                    Some(NativeRlcIntervalEnergyV1::Bdf2(e)) => {
                        Some((e.source_work_j, e.resistor_work_j, e.energy_balance_j))
                    }
                    Some(NativeRlcIntervalEnergyV1::VariableBdf2(e)) => {
                        Some((e.source_work_j, e.resistor_work_j, e.energy_balance_j))
                    }
                    None => None,
                };
                assert_eq!(
                    energy,
                    history.then_some((if diode { 128. } else { 64. }, 64., 0.))
                );
                no_leak(&c, before, &j, jb, r.work.prepaid, 2);
            }
        }
        assert_eq!(live(&c), (0, 0, 0, 0, 0));
    }
}
#[test]
fn diode_actual_physical_exact_remaining_work_and_one_short() {
    for (diode, short) in [(false, 0u128), (true, 0), (true, 1)] {
        let c = create_resource_context_v1(ResourceRequestV1::ExplicitV1(limits(2)), slots(), &NO)
            .unwrap();
        let j = c.open_job(limits(1), &NO).unwrap();
        let other = c.open_job(limits(1), &NO).unwrap();
        {
            let raw = j
                .import_u64(&rec(if diode { 6 } else { 2 }), &NO)
                .unwrap()
                .0;
            let p = j
                .import_f64(
                    if diode {
                        &[1., 1., -64., 64.]
                    } else {
                        &[-1., -64., 64.]
                    },
                    &NO,
                )
                .unwrap()
                .0;
            let src = j.bind_native_mna_source_v1(1, &raw, &p, &NO).unwrap();
            let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
            let x = j.import_f64(&[-64., 2.], &NO).unwrap().0;
            let e = j
                .evaluate_native_mna_mode_v1(&a, &x, NativeMnaEvaluationModeV1::Initial, &NO)
                .unwrap();
            let total = 820 + if diode { 256 + 3 * 64 + 256 } else { 0 };
            other
                .debit_work(WORK - c.snapshot().unwrap().work_spent - total + short, &NO)
                .unwrap();
            let before = c.snapshot().unwrap();
            let jb = j.snapshot().unwrap();
            match j.audit_native_mna_physical_v1(&e, &NO) {
                Ok(r) => {
                    assert_eq!(short, 0);
                    assert_eq!(
                        (
                            r.work.prepaid,
                            r.work.authorized,
                            r.work.actions,
                            r.work.barriers
                        ),
                        (total, total, if diode { 15 } else { 10 }, 1)
                    );
                    assert_eq!(r.actual_capacity_bytes, [32, 8]);
                    no_leak(&c, before, &j, jb, r.work.prepaid, 2);
                }
                Err(e) => {
                    assert_eq!(short, 1);
                    assert_eq!(e.stage, NativeMnaPhysicalAuditStageV1::AuditAdmit);
                    assert!(
                        matches!(e.cause,NativeMnaPhysicalAuditCauseV1::Native{error,..} if error.code==ResourceLedgerCodeV1::WorkLimit)
                    );
                    assert_eq!(e.work.authorized, 48);
                    assert_eq!(e.actual_capacity_bytes, [None, None]);
                    assert_eq!(e.requested_bytes, [32, 8]);
                    no_leak(&c, before, &j, jb, e.work.prepaid, 0);
                }
            }
        }
        assert_eq!(live(&c), (0, 0, 0, 0, 0));
    }
}
#[test]
fn diode_zero_category_and_typed_loss_failures_no_leak() {
    for lane in 0..4 {
        let c = create_resource_context_v1(ResourceRequestV1::ExplicitV1(limits(1)), slots(), &NO)
            .unwrap();
        let j = c.open_job(limits(1), &NO).unwrap();
        {
            // Finite F/J but the physical product is either too large or
            // nonzero erased. Last lane valid power and h*power erasure.
            let (v, is, nvt) = match lane {
                0 => (0., 1., 1.),
                1 => (-f64::MAX / 4., 16., f64::MAX / 4.),
                2 => (2f64.powi(-600), 2f64.powi(-600), 2f64.powi(-600)),
                _ => (-2f64.powi(-400), 2f64.powi(-400), 2f64.powi(-406)),
            };
            let raw = j.import_u64(&[6, 0, 1, MAX, MAX], &NO).unwrap().0;
            let p = j.import_f64(&[is, nvt], &NO).unwrap().0;
            let src = j.bind_native_mna_source_v1(1, &raw, &p, &NO).unwrap();
            let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
            let x = j.import_f64(&[v], &NO).unwrap().0;
            let mode = if lane == 3 {
                NativeMnaEvaluationModeV1::BackwardEuler {
                    h: 2f64.powi(-400),
                    previous: &x,
                }
            } else {
                NativeMnaEvaluationModeV1::Initial
            };
            let e = j.evaluate_native_mna_mode_v1(&a, &x, mode, &NO).unwrap();
            assert!(
                e.residual().as_slice()[0].is_finite()
                    && e.jacobian_values().as_slice()[0].is_finite()
            );
            let before = c.snapshot().unwrap();
            let jb = j.snapshot().unwrap();
            match j.audit_native_mna_physical_v1(&e, &NO) {
                Ok(r) => {
                    assert_eq!(lane, 0);
                    let d = r.physical.diode.unwrap();
                    assert_eq!(
                        (d.device_count, d.absorbed_w, d.interval_work_j),
                        (1, 0., None)
                    );
                    assert_eq!(r.work.authorized, 852);
                    no_leak(&c, before, &j, jb, r.work.prepaid, 2);
                }
                Err(err) => {
                    assert!(lane > 0);
                    assert_eq!(
                        (err.stage, err.index),
                        (NativeMnaPhysicalAuditStageV1::Device, Some(0))
                    );
                    assert!(
                        matches!(err.cause,NativeMnaPhysicalAuditCauseV1::Physics{code,..} if code==if lane==3{NativeRlcPhysicsCodeV1::EnergyErasure}else{NativeRlcPhysicsCodeV1::Power})
                    );
                    assert_eq!(err.work.authorized, if lane == 3 { 658 } else { 594 });
                    no_leak(&c, before, &j, jb, err.work.prepaid, 2);
                }
            }
        }
        assert_eq!(live(&c), (0, 0, 0, 0, 0));
    }
}
fn wire_cause(cause: &NativePhysicsCauseV1) {
    assert!(
        matches!(cause,NativePhysicsCauseV1::Source{error:NativeMnaErrorV1::Input{phase:NativeMnaPhaseV1::SourceBind,stage:NativeMnaStageV1::Validate,operand:NativeMnaOperandV1::Record,code:NativeMnaInputCodeV1::WireUnsupportedKind,index:Some(2),field:Some(0),raw_word:Some(6),work,..}} if work.authorized==48)
    );
}
#[test]
fn wire_diode_is_explicitly_blocked_before_any_output_all_hosts() {
    let native = NativePhysicsObservationOptionsV2 {
        limits: limits(1),
        slots: LedgerSlotsV1 { jobs: 1, ..slots() },
        input_bytes: 65536,
        response_bytes: 65536,
        selection: NativePhysicsObservationSelectionV2::All,
    };
    let single = NativePhysicsOptionsV1 {
        limits: native.limits,
        slots: native.slots,
        input_bytes: native.input_bytes,
        response_bytes: native.response_bytes,
        observe: 0,
    };
    let series = NativePhysicsSeriesOptionsV1 {
        index: 0,
        input_bytes: 65536,
        output_bytes: 65536,
    };
    let dir =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("validation/native-vccs-physical/fixtures");
    for text in [false, true] {
        let p = dir.join(if text { "diode.txt" } else { "diode.nvmna" });
        let mut out = Vec::new();
        for run in [
            if text {
                run_native_physics_text_v1
            } else {
                run_native_physics_v1
            },
            if text {
                run_native_physics_text_original_v1
            } else {
                run_native_physics_original_v1
            },
        ] {
            let e = run(&p, single, &mut out, &NO).unwrap_err();
            assert_eq!(e.stage, NativePhysicsStageV1::Source);
            wire_cause(&e.cause);
            assert_eq!(
                (e.accepted_prefix, e.emitted_prefix, e.response_bytes),
                (0, 0, 0)
            );
            assert!(out.is_empty());
            let j = e.job.unwrap();
            assert_eq!((j.pending_bytes, j.live_reservations), (0, 0));
        }
        for run in [
            if text {
                run_native_physics_text_observation_v2
            } else {
                run_native_physics_observation_v2
            },
            if text {
                run_native_physics_text_original_observation_v2
            } else {
                run_native_physics_original_observation_v2
            },
            if text {
                run_native_physics_text_projected_observation_v2
            } else {
                run_native_physics_projected_observation_v2
            },
        ] {
            let e = run(&p, native, &mut out, &NO).unwrap_err();
            assert_eq!(e.stage, NativePhysicsStageV1::Source);
            let NativePhysicsObservationCauseV2::Native(c) = &e.cause else {
                panic!("unexpected wire cause")
            };
            wire_cause(c);
            assert_eq!(e.progress, NativePhysicsObservationProgressV2::default());
            assert!(out.is_empty() && e.frame.is_none());
            let j = e.job.unwrap();
            assert_eq!((j.pending_bytes, j.live_reservations), (0, 0));
        }
        for run in [
            if text {
                run_native_physics_text_refined_observation_v3
            } else {
                run_native_physics_refined_observation_v3
            },
            if text {
                run_native_physics_text_original_refined_observation_v3
            } else {
                run_native_physics_original_refined_observation_v3
            },
            if text {
                run_native_physics_text_projected_refined_observation_v3
            } else {
                run_native_physics_projected_refined_observation_v3
            },
        ] {
            let e = run(&p, native, &mut out, &NO).unwrap_err();
            assert_eq!(e.stage, NativePhysicsStageV1::Source);
            let NativePhysicsRefinedObservationCauseV3::Native(c) = &e.cause else {
                panic!("unexpected refined wire cause")
            };
            wire_cause(c);
            assert_eq!(
                e.progress,
                NativePhysicsRefinedObservationProgressV3::default()
            );
            assert!(out.is_empty() && e.frame.is_none());
            let j = e.job.unwrap();
            assert_eq!((j.pending_bytes, j.live_reservations), (0, 0));
        }
        let live = if text {
            run_native_physics_text_series_v1
        } else {
            run_native_physics_series_v1
        };
        let result = live(&p, native, series, &mut out, &NO);
        let e = result.native.unwrap().unwrap_err();
        assert_eq!(e.stage, NativePhysicsStageV1::Source);
        let NativePhysicsObservationCauseV2::Native(c) = &e.cause else {
            panic!("unexpected series wire cause")
        };
        wire_cause(c);
        assert!(out.is_empty() && !result.receipt.end_emitted);
        assert_eq!(
            (
                result.receipt.received_bytes,
                result.receipt.projected_bytes,
                result.receipt.projected_complete_prefix
            ),
            (0, 0, 0)
        );
        let live = if text {
            run_native_physics_text_refined_series_v2
        } else {
            run_native_physics_refined_series_v2
        };
        let result = live(&p, native, series, &mut out, &NO);
        let e = result.native.unwrap().unwrap_err();
        assert_eq!(e.stage, NativePhysicsStageV1::Source);
        let NativePhysicsRefinedObservationCauseV3::Native(c) = &e.cause else {
            panic!("unexpected refined series wire cause")
        };
        wire_cause(c);
        assert!(out.is_empty() && !result.receipt.series.end_emitted);
        assert_eq!(
            (
                result.receipt.series.received_bytes,
                result.receipt.series.projected_bytes,
                result.receipt.series.projected_complete_prefix
            ),
            (0, 0, 0)
        );
    }
}
