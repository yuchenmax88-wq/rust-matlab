//! N3a genuine driven BE trial resource authorization and ownership.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const LIMIT: u128 = 1_000_000_000;
fn limits(workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: LIMIT,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 128,
        reservations: 64,
        pins: 256,
        metadata_bytes: 2_000_000,
    }
}
fn gm() -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: 2,
        max_iterations: 8,
        relative_tolerance: 1e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn nonlinear() -> NativeMnaNonlinearPolicyV1 {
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
fn tol(v: f64) -> NativeMnaAdaptiveBeToleranceV1 {
    NativeMnaAdaptiveBeToleranceV1 {
        absolute_v: v,
        absolute_a: v,
        relative: 0.,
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
fn near(a: &[f64], b: &[f64]) {
    assert_eq!(a.len(), b.len());
    for (&a, &b) in a.iter().zip(b) {
        assert!((a - b).abs() <= 64. * f64::EPSILON * b.abs().max(1.));
    }
}
#[derive(Clone, Copy)]
struct Manual {
    coarse: u128,
    total: u128,
    attempts: u64,
    peak: u64,
}
fn exercise(mode: u8, manual: Option<Manual>) -> Option<Manual> {
    let (ctx, mut permit) = create_native_mna_adaptive_be_context_v1(
        ResourceRequestV1::ExplicitV1(limits(2)),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(limits(1), &NO).unwrap();
    let other = ctx.open_job(limits(1), &NO).unwrap();
    let result;
    {
        let na = u64::MAX;
        let records = job
            .import_u64(&[0, 0, 1, na, na, 4, 0, 1, na, na, 2, 1, 0, na, na], &NO)
            .unwrap()
            .0;
        let params = job.import_f64(&[1., 1., 0., 99.], &NO).unwrap().0;
        let source = job
            .bind_native_mna_source_v1(1, &records, &params, &NO)
            .unwrap();
        let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
        let ord = job.import_u64(&[2], &NO).unwrap().0;
        let times = job.import_f64(&[0., 2., 4.], &NO).unwrap().0;
        let table = job.import_f64(&[0., 3., 6.], &NO).unwrap().0;
        let (program, _) = job
            .bind_native_mna_drive_program_v1(&structure, &ord, &times, &table, &NO)
            .unwrap();
        let x = job.import_f64(&[0., 0.], &NO).unwrap().0;
        let (initial, ir) = job
            .accept_native_mna_driven_initial_v1(
                permit.driven_mut(),
                &structure,
                &x,
                &program,
                0.,
                gm(),
                nonlinear(),
                &NO,
            )
            .unwrap();
        assert_eq!(initial.descriptor().state.lineage_id, 1);
        assert_eq!(initial.descriptor().state, ir.acceptance.state);
        let base = live(&ctx);
        let old = ctx.snapshot().unwrap();
        let init_desc = initial.descriptor();
        if mode == 0 {
            let (coarse, c) = job
                .accept_native_mna_driven_be_v1(
                    permit.driven_mut(),
                    &structure,
                    initial.values(),
                    &program,
                    &initial,
                    2.,
                    gm(),
                    nonlinear(),
                    &NO,
                )
                .unwrap();
            let first = ctx.snapshot().unwrap();
            let (midpoint, m) = job
                .accept_native_mna_driven_be_v1(
                    permit.driven_mut(),
                    &structure,
                    initial.values(),
                    &program,
                    &initial,
                    1.,
                    gm(),
                    nonlinear(),
                    &NO,
                )
                .unwrap();
            let (fine, f) = job
                .accept_native_mna_driven_be_v1(
                    permit.driven_mut(),
                    &structure,
                    midpoint.values(),
                    &program,
                    &midpoint,
                    2.,
                    gm(),
                    nonlinear(),
                    &NO,
                )
                .unwrap();
            near(coarse.as_slice(), &[2., 1.]);
            near(midpoint.as_slice(), &[0.75, 0.75]);
            near(fine.as_slice(), &[1.875, 1.125]);
            assert_eq!(
                (
                    c.acceptance.state.lineage_id,
                    m.acceptance.state.lineage_id,
                    f.acceptance.state.lineage_id
                ),
                (2, 3, 4)
            );
            let now = ctx.snapshot().unwrap();
            result = Some(Manual {
                coarse: first.work_spent - old.work_spent,
                total: now.work_spent - old.work_spent,
                attempts: now.allocator_attempts - old.allocator_attempts,
                peak: now.peak_resident_bytes,
            });
            drop(coarse);
            drop(midpoint);
            drop(fine);
            assert_eq!(live(&ctx), base);
        } else {
            let manual = manual.unwrap();
            let n = 2u128;
            let compare = 64 * n;
            // Entire global work budget genuinely left to the candidate, not a synthetic mock.
            let remaining = match mode {
                3 => Some(64 + manual.coarse),
                4 => Some(64 + manual.total + compare - 1),
                5 => Some(64 + manual.total + compare + 64 - 1),
                _ => None,
            };
            if let Some(remaining) = remaining {
                other
                    .debit_work(LIMIT - ctx.snapshot().unwrap().work_spent - remaining, &NO)
                    .unwrap();
            }
            let old = ctx.snapshot().unwrap();
            let trial = job.trial_native_mna_adaptive_be_v1(
                &mut permit,
                &structure,
                &program,
                &initial,
                2.,
                gm(),
                nonlinear(),
                tol(if mode == 2 { 0.0625 } else { 1. }),
                &NO,
            );
            let after = ctx.snapshot().unwrap();
            assert_eq!(initial.descriptor(), init_desc);
            assert_eq!(initial.as_slice(), &[0., 0.]);
            assert_eq!(params.as_slice(), &[1., 1., 0., 99.]);
            assert_eq!(table.as_slice(), &[0., 3., 6.]);
            match mode {
                1 | 2 => {
                    let (out, receipt) = trial.unwrap();
                    assert_eq!(receipt.preflight.unwrap().authorized, 64);
                    assert_eq!(
                        (
                            receipt.comparison.unwrap().authorized,
                            receipt.comparison.unwrap().actions
                        ),
                        (compare, n)
                    );
                    assert_eq!(receipt.checked_coordinates, 2);
                    assert!(receipt.worst.is_some());
                    let c = receipt.steps[0].as_ref().unwrap();
                    let m = receipt.steps[1].as_ref().unwrap();
                    let f = receipt.steps[2].as_ref().unwrap();
                    assert_eq!((c.lineage_id, m.lineage_id, f.lineage_id), (2, 3, 4));
                    assert_eq!(
                        (
                            c.predecessor_lineage_id,
                            m.predecessor_lineage_id,
                            f.predecessor_lineage_id
                        ),
                        (1, 1, 3)
                    );
                    assert_eq!((c.step_index, m.step_index, f.step_index), (1, 1, 2));
                    assert_eq!(
                        (c.time_bits, m.time_bits, f.time_bits),
                        (2f64.to_bits(), 1f64.to_bits(), 2f64.to_bits())
                    );
                    assert_ne!(c.x_owner_id, m.x_owner_id);
                    assert_ne!(c.x_owner_id, f.x_owner_id);
                    let grid = receipt.grid.unwrap();
                    assert_eq!(
                        (
                            grid.previous_time_bits,
                            grid.target_time_bits,
                            grid.midpoint_time_bits,
                            grid.full_h_bits,
                            grid.half_h_bits
                        ),
                        (
                            0f64.to_bits(),
                            2f64.to_bits(),
                            1f64.to_bits(),
                            2f64.to_bits(),
                            1f64.to_bits()
                        )
                    );
                    assert_eq!(
                        after.allocator_attempts - old.allocator_attempts,
                        manual.attempts
                    );
                    assert_eq!(after.peak_resident_bytes, manual.peak);
                    assert_eq!(
                        after.work_spent - old.work_spent,
                        manual.total + 64 + compare + if mode == 1 { 64 } else { 0 }
                    );
                    match out {
                        NativeMnaAdaptiveBeOutcomeV1::Accepted {
                            midpoint,
                            final_state,
                        } => {
                            assert_eq!(mode, 1);
                            assert_eq!(receipt.publication.unwrap().authorized, 64);
                            near(midpoint.as_slice(), &[0.75, 0.75]);
                            near(final_state.as_slice(), &[1.875, 1.125]);
                            assert_eq!(midpoint.values().owner_id(), m.x_owner_id);
                            assert_eq!(final_state.values().owner_id(), f.x_owner_id);
                            assert_eq!(
                                live(&ctx),
                                (
                                    base.0
                                        + midpoint.values().capacity_bytes()
                                        + final_state.values().capacity_bytes(),
                                    base.1,
                                    base.2 + 2,
                                    base.3 + 2,
                                    base.4
                                )
                            );
                            drop(midpoint);
                            drop(final_state);
                        }
                        NativeMnaAdaptiveBeOutcomeV1::Rejected => {
                            assert_eq!(mode, 2);
                            assert!(receipt.publication.is_none());
                            assert_eq!(live(&ctx), base);
                            // Rejected numerical states are gone, but actual consumed lineage is not refunded.
                            let (reuse, r) = job
                                .accept_native_mna_driven_be_v1(
                                    permit.driven_mut(),
                                    &structure,
                                    initial.values(),
                                    &program,
                                    &initial,
                                    2.,
                                    gm(),
                                    nonlinear(),
                                    &NO,
                                )
                                .unwrap();
                            assert_eq!(r.acceptance.state.lineage_id, 5);
                            assert_eq!(r.acceptance.state.predecessor_lineage_id, Some(1));
                            near(reuse.as_slice(), &[2., 1.]);
                            drop(reuse);
                        }
                    }
                }
                3..=5 => {
                    let e = trial.unwrap_err();
                    assert_eq!(live(&ctx), base);
                    match mode {
                        3 => {
                            assert_eq!(e.stage, NativeMnaAdaptiveBeStageV1::Midpoint);
                            assert!(matches!(e.cause, NativeMnaAdaptiveBeCauseV1::Lower { .. }));
                            assert!(e.completed.steps[0].is_some());
                            assert!(
                                e.completed.steps[1].is_none() && e.completed.steps[2].is_none()
                            );
                            assert!(
                                e.completed.comparison.is_none()
                                    && e.completed.publication.is_none()
                            );
                        }
                        4 => {
                            assert_eq!(e.stage, NativeMnaAdaptiveBeStageV1::Compare);
                            assert!(
                                matches!(e.cause,NativeMnaAdaptiveBeCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::WorkLimit)
                            );
                            assert!(e.completed.steps.iter().all(Option::is_some));
                            assert_eq!(e.completed.checked_coordinates, 0);
                            assert!(
                                e.completed.comparison.is_none()
                                    && e.completed.publication.is_none()
                            );
                        }
                        _ => {
                            assert_eq!(e.stage, NativeMnaAdaptiveBeStageV1::Publish);
                            assert!(
                                matches!(e.cause,NativeMnaAdaptiveBeCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::WorkLimit)
                            );
                            assert!(e.completed.steps.iter().all(Option::is_some));
                            assert_eq!(e.completed.checked_coordinates, 2);
                            assert_eq!(e.completed.comparison.unwrap().authorized, compare);
                            assert!(e.completed.publication.is_none());
                        }
                    }
                    assert!(after.work_spent - old.work_spent >= 64 + manual.coarse);
                }
                _ => unreachable!(),
            }
            assert_eq!(live(&ctx), base);
            result = None;
        }
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    result
}
#[test]
fn adaptive_be_actual_manual_work_ownership_accept_reject_and_budget_boundaries() {
    let m = exercise(0, None).unwrap();
    for mode in 1..=5 {
        exercise(mode, Some(m));
    }
}
#[test]
fn adaptive_be_context_quote_exact_and_one_short() {
    let req = ResourceRequestV1::ExplicitV1(limits(2));
    let mut slot = slots();
    let q = quote_native_mna_adaptive_be_context_v1(req, slot).unwrap();
    slot.metadata_bytes = q.metadata.metadata_bytes;
    let mut small = slot;
    small.metadata_bytes -= 1;
    let e = quote_native_mna_adaptive_be_context_v1(req, small).unwrap_err();
    assert_eq!(
        (e.code, e.need, e.cap),
        (
            ResourceLedgerCodeV1::MetadataLimit,
            Some(slot.metadata_bytes as u128),
            Some(small.metadata_bytes as u128)
        )
    );
    assert!(
        matches!(create_native_mna_adaptive_be_context_v1(req,small,&NO),Err(e) if e.code==ResourceLedgerCodeV1::MetadataLimit)
    );
    let (c, _) = create_native_mna_adaptive_be_context_v1(req, slot, &NO).unwrap();
    assert_eq!(c.metadata_quote(), q.metadata);
}
#[test]
fn adaptive_be_authentication_and_preflight_no_lower_work() {
    let (ctx, mut permit) = create_native_mna_adaptive_be_context_v1(
        ResourceRequestV1::ExplicitV1(limits(2)),
        slots(),
        &NO,
    )
    .unwrap();
    let (_foreign_ctx, mut foreign_permit) = create_native_mna_adaptive_be_context_v1(
        ResourceRequestV1::ExplicitV1(limits(2)),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(limits(1), &NO).unwrap();
    {
        let na = u64::MAX;
        let records = job
            .import_u64(&[0, 0, 1, na, na, 4, 0, 1, na, na, 2, 1, 0, na, na], &NO)
            .unwrap()
            .0;
        let params = job.import_f64(&[1., 1., 0., 99.], &NO).unwrap().0;
        let source = job
            .bind_native_mna_source_v1(1, &records, &params, &NO)
            .unwrap();
        let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
        let ord = job.import_u64(&[2], &NO).unwrap().0;
        let times = job.import_f64(&[0., 2.], &NO).unwrap().0;
        let table = job.import_f64(&[0., 3.], &NO).unwrap().0;
        let foreign_table = job.import_f64(&[0., 3.], &NO).unwrap().0;
        let (program, _) = job
            .bind_native_mna_drive_program_v1(&structure, &ord, &times, &table, &NO)
            .unwrap();
        let (foreign, _) = job
            .bind_native_mna_drive_program_v1(&structure, &ord, &times, &foreign_table, &NO)
            .unwrap();
        let x = job.import_f64(&[0., 0.], &NO).unwrap().0;
        let (initial, _) = job
            .accept_native_mna_driven_initial_v1(
                permit.driven_mut(),
                &structure,
                &x,
                &program,
                0.,
                gm(),
                nonlinear(),
                &NO,
            )
            .unwrap();
        let base = live(&ctx);
        let expected = initial.descriptor();
        for i in 0..2 {
            let before = ctx.snapshot().unwrap();
            let e = if i == 0 {
                job.trial_native_mna_adaptive_be_v1(
                    &mut permit,
                    &structure,
                    &foreign,
                    &initial,
                    2.,
                    gm(),
                    nonlinear(),
                    tol(1.),
                    &NO,
                )
            } else {
                job.trial_native_mna_adaptive_be_v1(
                    &mut foreign_permit,
                    &structure,
                    &program,
                    &initial,
                    2.,
                    gm(),
                    nonlinear(),
                    tol(1.),
                    &NO,
                )
            }
            .unwrap_err();
            if i == 0 {
                assert_eq!(e.stage, NativeMnaAdaptiveBeStageV1::Bind);
            } else {
                assert!(matches!(
                    e.stage,
                    NativeMnaAdaptiveBeStageV1::Entry | NativeMnaAdaptiveBeStageV1::Bind
                ));
            }
            assert!(
                e.completed.preflight.is_none() && e.completed.steps.iter().all(Option::is_none)
            );
            assert_eq!(ctx.snapshot().unwrap(), before);
            assert_eq!(live(&ctx), base);
        }
        for (target, tolerance, code) in [
            (2., tol(0.), NativeMnaAdaptiveBeCodeV1::InvalidTolerance),
            (
                f64::NAN,
                tol(1.),
                NativeMnaAdaptiveBeCodeV1::NonFiniteTarget,
            ),
            (0., tol(1.), NativeMnaAdaptiveBeCodeV1::NonIncreasingTarget),
        ] {
            let before = ctx.snapshot().unwrap();
            let e = job
                .trial_native_mna_adaptive_be_v1(
                    &mut permit,
                    &structure,
                    &program,
                    &initial,
                    target,
                    gm(),
                    nonlinear(),
                    tolerance,
                    &NO,
                )
                .unwrap_err();
            assert_eq!(e.stage, NativeMnaAdaptiveBeStageV1::Preflight);
            assert!(matches!(e.cause,NativeMnaAdaptiveBeCauseV1::Input{code:got,..} if got==code));
            assert_eq!(e.active_work.unwrap().authorized, 64);
            assert!(
                e.completed.preflight.is_none() && e.completed.steps.iter().all(Option::is_none)
            );
            let after = ctx.snapshot().unwrap();
            assert_eq!(after.work_spent - before.work_spent, 64);
            assert_eq!(after.allocator_attempts, before.allocator_attempts);
            assert_eq!(live(&ctx), base);
            assert_eq!(initial.descriptor(), expected);
        }
        // Exterior target is a true lower program/sampling refusal, not an estimator result.
        let old = ctx.snapshot().unwrap();
        let e = job
            .trial_native_mna_adaptive_be_v1(
                &mut permit,
                &structure,
                &program,
                &initial,
                4.,
                gm(),
                nonlinear(),
                tol(1.),
                &NO,
            )
            .unwrap_err();
        assert_eq!(e.stage, NativeMnaAdaptiveBeStageV1::Coarse);
        assert!(matches!(e.cause, NativeMnaAdaptiveBeCauseV1::Lower { .. }));
        assert_eq!(e.completed.preflight.unwrap().authorized, 64);
        assert!(e.completed.steps.iter().all(Option::is_none));
        assert!(ctx.snapshot().unwrap().work_spent > old.work_spent);
        assert_eq!(live(&ctx), base);
        // Real usable state/permit after preflight and exterior failures; lower lineage consumed only on genuine acceptance.
        let (state, r) = job
            .accept_native_mna_driven_be_v1(
                permit.driven_mut(),
                &structure,
                initial.values(),
                &program,
                &initial,
                2.,
                gm(),
                nonlinear(),
                &NO,
            )
            .unwrap();
        assert_eq!(r.acceptance.state.lineage_id, 2);
        drop(state);
        assert_eq!(live(&ctx), base);
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
}
