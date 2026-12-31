//! Independent N3c knot-aware controller compositing same genuine N3a lower attempts.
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
fn policy(atol: f64) -> NativeMnaAdaptiveBeControllerPolicyV1 {
    NativeMnaAdaptiveBeControllerPolicyV1 {
        minimum_h: 0.125,
        initial_h: 1.,
        maximum_h: 1.,
        end_time: 1.,
        max_total_attempts: 8,
        max_consecutive_rejections: 4,
        gmres: GmresPolicyV1 {
            restart: 3,
            max_iterations: 12,
            relative_tolerance: 1e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-10,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        },
        nonlinear: NativeMnaNonlinearPolicyV1 {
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
        },
        tolerance: NativeMnaAdaptiveBeToleranceV1 {
            absolute_v: 0.125,
            absolute_a: atol,
            relative: 0.,
        },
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
    trial: NativeMnaAdaptiveBeTrialReceiptV1,
    knot: NativeMnaDriveNextKnotReceiptV1,
    knot_work: u128,
    work: u128,
    attempts: u64,
    peak: u64,
    live: (u64, u64, u32, u32, u32),
    state: NativeMnaDrivenAcceptedStateDescriptorV1,
    older: Option<NativeMnaDrivenAcceptedStateDescriptorV1>,
}
fn exercise(kind: u8, manual: &[Manual]) -> Vec<Manual> {
    use NativeMnaAdaptiveBeControllerOutcomeV1 as O;
    use NativeMnaAdaptiveBeControllerStageV1 as S;
    use NativeMnaAdaptiveBeControllerStatusV1 as Status;
    let (ctx, mut permit) = create_native_mna_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(limits(2)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    let other = ctx.open_job(limits(1), &NO).unwrap();
    let mut results = Vec::new();
    {
        let na = u64::MAX;
        let rec = j
            .import_u64(&[1, 0, 1, na, na, 0, 0, 1, na, na, 5, 0, 1, na, na], &NO)
            .unwrap()
            .0;
        let par = j.import_f64(&[99., 1., 1., 1.], &NO).unwrap().0;
        let src = j.bind_native_mna_source_v1(1, &rec, &par, &NO).unwrap();
        let shape = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ord = j.import_u64(&[0], &NO).unwrap().0;
        let times = j.import_f64(&[0., 1., 2.], &NO).unwrap().0;
        let table = j.import_f64(&[1., 5., 9.], &NO).unwrap().0;
        let (program, _) = j
            .bind_native_mna_drive_program_v1(&shape, &ord, &times, &table, &NO)
            .unwrap();
        let guess = j.import_f64(&[1., -2., 1.], &NO).unwrap().0;
        let p = policy(if kind == 0 || kind == 2 || kind >= 7 {
            0.5
        } else {
            2.
        });
        let (initial, init) = j
            .accept_native_mna_driven_initial_v1(
                permit.adaptive_mut().driven_mut(),
                &shape,
                &guess,
                &program,
                0.,
                p.gmres,
                p.nonlinear,
                &NO,
            )
            .unwrap();
        assert_eq!(init.acceptance.state.lineage_id, 1);
        let init_desc = initial.descriptor();
        let baseline = live(&ctx);
        if kind < 2 {
            let mut current = initial;
            let mut older = None;
            let targets: &[f64] = if kind == 0 { &[1., 0.5, 1.] } else { &[1.] };
            for (i, &target) in targets.iter().enumerate() {
                let knot_before = ctx.snapshot().unwrap();
                let knot = j
                    .next_native_mna_drive_knot_v1(
                        permit.drive_pwl(),
                        &program,
                        f64::from_bits(current.descriptor().state.time_bits),
                        &NO,
                    )
                    .unwrap();
                assert_eq!(knot.program, program.descriptor());
                assert_eq!(knot.next.unwrap().index, 1);
                assert_eq!(knot.next.unwrap().time_bits, 1f64.to_bits());
                assert_eq!(
                    (
                        knot.search_visits,
                        knot.successor_read,
                        knot.lookup_work.authorized,
                        knot.lookup_work.prepaid
                    ),
                    (2, false, 24, 32)
                );
                let before = ctx.snapshot().unwrap();
                let knot_work = before.work_spent - knot_before.work_spent;
                assert_eq!(knot_work, 96);
                assert_eq!(before.allocator_attempts, knot_before.allocator_attempts);
                let (out, trial) = j
                    .trial_native_mna_adaptive_be_v1(
                        permit.adaptive_mut(),
                        &shape,
                        &program,
                        &current,
                        target,
                        p.gmres,
                        p.nonlinear,
                        p.tolerance,
                        &NO,
                    )
                    .unwrap();
                match out {
                    NativeMnaAdaptiveBeOutcomeV1::Rejected => {
                        assert_eq!((kind, i), (0, 0));
                        assert_eq!(current.descriptor(), init_desc);
                    }
                    NativeMnaAdaptiveBeOutcomeV1::Accepted {
                        midpoint,
                        final_state,
                    } => {
                        assert!(kind == 1 || i > 0);
                        older = Some(midpoint);
                        current = final_state;
                    }
                }
                let after = ctx.snapshot().unwrap();
                results.push(Manual {
                    trial,
                    knot,
                    knot_work,
                    work: after.work_spent - before.work_spent,
                    attempts: after.allocator_attempts - before.allocator_attempts,
                    peak: after.peak_resident_bytes,
                    live: live(&ctx),
                    state: current.descriptor(),
                    older: older
                        .as_ref()
                        .map(NativeMnaDrivenAcceptedStateV1::descriptor),
                });
            }
            if kind == 0 {
                near(current.as_slice(), &[5., -9.5, 4.5]);
                assert_eq!(current.descriptor().state.lineage_id, 10);
            }
            drop(current);
            drop(older);
        } else {
            let start_old = ctx.snapshot().unwrap();
            let (mut cursor, start) = j
                .begin_native_mna_adaptive_be_controller_v1(
                    &mut permit,
                    &shape,
                    &program,
                    initial,
                    p,
                    &NO,
                )
                .unwrap();
            assert_eq!(start.authorized, 128);
            assert_eq!(
                ctx.snapshot().unwrap().work_spent - start_old.work_spent,
                128
            );
            assert_eq!(
                ctx.snapshot().unwrap().allocator_attempts,
                start_old.allocator_attempts
            );
            assert_eq!(live(&ctx), baseline);
            assert_eq!(cursor.current().descriptor(), init_desc);
            assert!(cursor.older().is_none());
            if kind == 2 {
                for (i, m) in manual.iter().enumerate() {
                    let before = ctx.snapshot().unwrap();
                    let r = j
                        .advance_native_mna_adaptive_be_controller_v1(
                            &mut permit,
                            &shape,
                            &program,
                            &mut cursor,
                            &NO,
                        )
                        .unwrap();
                    let after = ctx.snapshot().unwrap();
                    assert_eq!(
                        r.trial.unwrap(),
                        m.trial,
                        "actual genuine N3a receipt mismatch at attempt {i}"
                    );
                    assert_eq!(r.knot.unwrap(), m.knot);
                    assert_eq!(r.cap_time_bits, Some(1f64.to_bits()));
                    assert_eq!(r.plan.unwrap().authorized, 64);
                    assert_eq!(r.candidates.iter().flatten().count(), 1);
                    assert_eq!(r.candidates[0].unwrap().work.authorized, 32);
                    assert_eq!(r.decision.unwrap().authorized, 64);
                    assert_eq!(
                        after.work_spent - before.work_spent,
                        m.work + m.knot_work + 160
                    );
                    assert_eq!(
                        after.allocator_attempts - before.allocator_attempts,
                        m.attempts
                    );
                    assert_eq!(after.peak_resident_bytes, m.peak);
                    assert_eq!(live(&ctx), m.live);
                    assert_eq!(cursor.current().descriptor(), m.state);
                    assert_eq!(
                        cursor
                            .older()
                            .map(NativeMnaDrivenAcceptedStateV1::descriptor),
                        m.older
                    );
                    let c = cursor.counters();
                    assert_eq!(r.counters, c);
                    assert_eq!(
                        (c.issued, c.completed, c.accepted, c.rejected),
                        (i as u64 + 1, i as u64 + 1, i as u64, 1)
                    );
                    assert_eq!(
                        r.outcome,
                        Some(if i == 0 { O::Rejected } else { O::Accepted })
                    );
                    assert_eq!(c.consecutive_rejections, if i == 0 { 1 } else { 0 });
                    if i == 0 {
                        assert_eq!(cursor.current().descriptor(), init_desc);
                        assert_eq!(cursor.next_h(), 0.5);
                    }
                }
                assert_eq!(cursor.status(), Status::Finished);
                near(cursor.current().as_slice(), &[5., -9.5, 4.5]);
                assert_eq!(cursor.current().descriptor().state.step_index, 4);
                assert_eq!(cursor.older().unwrap().descriptor().state.step_index, 3);
                let before = ctx.snapshot().unwrap();
                let terminal = j
                    .advance_native_mna_adaptive_be_controller_v1(
                        &mut permit,
                        &shape,
                        &program,
                        &mut cursor,
                        &NO,
                    )
                    .unwrap();
                assert_eq!(terminal.outcome, Some(O::Finished));
                assert!(
                    terminal.knot.is_none()
                        && terminal.plan.is_none()
                        && terminal.trial.is_none()
                        && terminal.decision.is_none()
                );
                assert_eq!(ctx.snapshot().unwrap(), before);
            } else {
                // One-short real global budget before stages, same genuine accepted lower receipt in Decision lane.
                let lower = manual[0].work;
                let knot_work = manual[0].knot_work;
                let left = match kind {
                    3 => knot_work + 63,
                    4 => knot_work + 64 + 31,
                    5 => knot_work + 64 + 32 + lower + 63,
                    6 => knot_work + 64 + 32 + 64,
                    7 => 87,
                    _ => unreachable!(),
                };
                other
                    .debit_work(LIMIT - ctx.snapshot().unwrap().work_spent - left, &NO)
                    .unwrap();
                let old = ctx.snapshot().unwrap();
                let e = j
                    .advance_native_mna_adaptive_be_controller_v1(
                        &mut permit,
                        &shape,
                        &program,
                        &mut cursor,
                        &NO,
                    )
                    .unwrap_err();
                assert_eq!(cursor.current().descriptor(), init_desc);
                assert!(cursor.older().is_none());
                assert_eq!(live(&ctx), baseline);
                near(cursor.current().as_slice(), &[1., -2., 1.]);
                assert!(matches!(cursor.status(), Status::Stopped(_)));
                assert_eq!(cursor.next_h(), 1.);
                let c = cursor.counters();
                assert_eq!(e.completed.counters, c);
                assert_eq!((c.accepted, c.rejected), (0, 0));
                let expected = match kind {
                    3 => S::Plan,
                    4 => S::Grid,
                    5 => S::Decision,
                    7 => S::Knot,
                    _ => S::Trial,
                };
                assert_eq!(e.stage, expected);
                if kind == 7 {
                    let NativeMnaAdaptiveBeControllerCauseV1::Drive {
                        error: NativeMnaDrivePwlErrorV1::Drive(error),
                    } = e.cause
                    else {
                        panic!("actual nested knot error")
                    };
                    assert_eq!(error.stage, NativeMnaDriveStageV1::NextKnot);
                    assert!(
                        matches!(error.cause,NativeMnaDriveCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::WorkLimit)
                    );
                    let active = error.active_work.unwrap();
                    assert_eq!(
                        (active.prepaid, active.authorized, active.unused),
                        (23, 16, 7)
                    );
                    assert_eq!(error.completed.time_validation.unwrap().authorized, 64);
                    assert!(
                        e.active_work.is_none()
                            && e.completed.knot.is_none()
                            && e.completed.cap_time_bits.is_none()
                            && e.completed.plan.is_none()
                            && e.completed.candidates.iter().all(Option::is_none)
                            && e.completed.trial.is_none()
                    );
                    assert_eq!((c.issued, c.completed), (0, 0));
                    assert_eq!(ctx.snapshot().unwrap().work_spent - old.work_spent, 87);
                    assert_eq!(
                        ctx.snapshot().unwrap().allocator_attempts,
                        old.allocator_attempts
                    );
                } else if kind == 6 {
                    assert!(matches!(
                        e.cause,
                        NativeMnaAdaptiveBeControllerCauseV1::Trial { .. }
                    ));
                    assert_eq!((c.issued, c.completed), (1, 0));
                } else {
                    assert!(
                        matches!(e.cause,NativeMnaAdaptiveBeControllerCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::WorkLimit)
                    );
                }
                if kind != 7 {
                    assert_eq!(e.completed.knot.unwrap(), manual[0].knot);
                }
                if kind == 5 {
                    assert_eq!(e.completed.trial.unwrap(), manual[0].trial);
                    assert_eq!((c.issued, c.completed), (1, 1));
                    assert!(e.completed.decision.is_none());
                    assert_eq!(
                        ctx.snapshot().unwrap().work_spent - old.work_spent,
                        knot_work + 64 + 32 + lower
                    );
                    assert_eq!(
                        ctx.snapshot().unwrap().allocator_attempts - old.allocator_attempts,
                        manual[0].attempts
                    );
                } else if kind < 5 {
                    assert_eq!((c.issued, c.completed), (0, 0));
                    assert!(e.completed.trial.is_none());
                    assert_eq!(
                        ctx.snapshot().unwrap().allocator_attempts,
                        old.allocator_attempts
                    );
                }
                let before = ctx.snapshot().unwrap();
                let terminal = j
                    .advance_native_mna_adaptive_be_controller_v1(
                        &mut permit,
                        &shape,
                        &program,
                        &mut cursor,
                        &NO,
                    )
                    .unwrap();
                assert!(matches!(terminal.outcome, Some(O::Stopped(_))));
                assert!(
                    terminal.knot.is_none()
                        && terminal.plan.is_none()
                        && terminal.trial.is_none()
                        && terminal.decision.is_none()
                );
                assert_eq!(ctx.snapshot().unwrap(), before);
            }
            let (current, older) = cursor.into_states();
            drop(current);
            drop(older);
        }
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    results
}
#[test]
fn adaptive_controller_actual_n3a_manual_composition_and_real_budget_boundaries() {
    let manual = exercise(0, &[]);
    assert_eq!(manual.len(), 3);
    exercise(2, &manual);
    let acceptance = exercise(1, &[]);
    assert_eq!(acceptance.len(), 1);
    for kind in 3..=7 {
        exercise(kind, &acceptance);
    }
}
#[test]
fn adaptive_controller_quote_exact_one_short() {
    let req = ResourceRequestV1::ExplicitV1(limits(2));
    let mut slot = slots();
    let q = quote_native_mna_adaptive_be_controller_context_v1(req, slot).unwrap();
    slot.metadata_bytes = q.metadata.metadata_bytes;
    let mut small = slot;
    small.metadata_bytes -= 1;
    let e = quote_native_mna_adaptive_be_controller_context_v1(req, small).unwrap_err();
    assert_eq!(
        (e.code, e.need, e.cap),
        (
            ResourceLedgerCodeV1::MetadataLimit,
            Some(slot.metadata_bytes as u128),
            Some(small.metadata_bytes as u128)
        )
    );
    assert!(
        matches!(create_native_mna_adaptive_be_controller_context_v1(req,small,&NO),Err(e) if e.code==ResourceLedgerCodeV1::MetadataLimit)
    );
    let (c, _) = create_native_mna_adaptive_be_controller_context_v1(req, slot, &NO).unwrap();
    assert_eq!(c.metadata_quote(), q.metadata);
}
#[test]
fn adaptive_controller_begin_token_return_foreign_and_explicit_terminal_limits() {
    use NativeMnaAdaptiveBeControllerCodeV1 as Code;
    use NativeMnaAdaptiveBeControllerOutcomeV1 as O;
    use NativeMnaAdaptiveBeControllerStageV1 as S;
    use NativeMnaAdaptiveBeControllerStatusV1 as Status;
    for lane in 0..4 {
        let (ctx, mut permit) = create_native_mna_adaptive_be_controller_context_v1(
            ResourceRequestV1::ExplicitV1(limits(2)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        let other = ctx.open_job(limits(1), &NO).unwrap();
        {
            let na = u64::MAX;
            let rec = j
                .import_u64(&[1, 0, 1, na, na, 0, 0, 1, na, na, 5, 0, 1, na, na], &NO)
                .unwrap()
                .0;
            let par = j.import_f64(&[99., 1., 1., 1.], &NO).unwrap().0;
            let src = j.bind_native_mna_source_v1(1, &rec, &par, &NO).unwrap();
            let shape = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
            let ord = j.import_u64(&[0], &NO).unwrap().0;
            let times = j.import_f64(&[0., 1., 2.], &NO).unwrap().0;
            let table = j.import_f64(&[1., 5., 9.], &NO).unwrap().0;
            let false_table = j.import_f64(&[1., 5., 9.], &NO).unwrap().0;
            let (program, _) = j
                .bind_native_mna_drive_program_v1(&shape, &ord, &times, &table, &NO)
                .unwrap();
            let (wrong, _) = j
                .bind_native_mna_drive_program_v1(&shape, &ord, &times, &false_table, &NO)
                .unwrap();
            let guess = j.import_f64(&[1., -2., 1.], &NO).unwrap().0;
            let mut p = policy(if lane == 2 { 2. } else { 0.5 });
            let (initial, _) = j
                .accept_native_mna_driven_initial_v1(
                    permit.adaptive_mut().driven_mut(),
                    &shape,
                    &guess,
                    &program,
                    0.,
                    p.gmres,
                    p.nonlinear,
                    &NO,
                )
                .unwrap();
            let desc = initial.descriptor();
            let base = live(&ctx);
            let before = ctx.snapshot().unwrap();
            let (initial, e) = j
                .begin_native_mna_adaptive_be_controller_v1(
                    &mut permit,
                    &shape,
                    &wrong,
                    initial,
                    p,
                    &NO,
                )
                .unwrap_err();
            assert_eq!(e.stage, S::Bind);
            assert_eq!(initial.descriptor(), desc);
            assert_eq!(ctx.snapshot().unwrap(), before);
            assert_eq!(live(&ctx), base);
            let mut invalid = p;
            invalid.minimum_h = 0.;
            let before = ctx.snapshot().unwrap();
            let (initial, e) = j
                .begin_native_mna_adaptive_be_controller_v1(
                    &mut permit,
                    &shape,
                    &program,
                    initial,
                    invalid,
                    &NO,
                )
                .unwrap_err();
            assert_eq!(e.stage, S::Start);
            assert!(matches!(
                e.cause,
                NativeMnaAdaptiveBeControllerCauseV1::Input {
                    code: Code::InvalidStepBounds,
                    ..
                }
            ));
            assert_eq!(e.active_work.unwrap().authorized, 128);
            assert_eq!(ctx.snapshot().unwrap().work_spent - before.work_spent, 128);
            assert_eq!(initial.descriptor(), desc);
            assert_eq!(live(&ctx), base);
            if lane == 3 {
                other
                    .debit_work(LIMIT - ctx.snapshot().unwrap().work_spent - 127, &NO)
                    .unwrap();
                let before = ctx.snapshot().unwrap();
                let (initial, e) = j
                    .begin_native_mna_adaptive_be_controller_v1(
                        &mut permit,
                        &shape,
                        &program,
                        initial,
                        p,
                        &NO,
                    )
                    .unwrap_err();
                assert_eq!(e.stage, S::Start);
                assert!(
                    matches!(e.cause,NativeMnaAdaptiveBeControllerCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::WorkLimit)
                );
                assert_eq!(ctx.snapshot().unwrap(), before);
                assert_eq!(initial.descriptor(), desc);
                assert_eq!(live(&ctx), base);
                drop(initial);
            } else {
                p.max_consecutive_rejections = 1;
                if lane == 1 {
                    p.minimum_h = 1.;
                }
                if lane == 2 {
                    p.max_total_attempts = 1;
                    p.end_time = 2.;
                }
                let (mut cursor, _) = j
                    .begin_native_mna_adaptive_be_controller_v1(
                        &mut permit,
                        &shape,
                        &program,
                        initial,
                        p,
                        &NO,
                    )
                    .unwrap();
                let before = ctx.snapshot().unwrap();
                let e = j
                    .advance_native_mna_adaptive_be_controller_v1(
                        &mut permit,
                        &shape,
                        &wrong,
                        &mut cursor,
                        &NO,
                    )
                    .unwrap_err();
                assert_eq!(e.stage, S::Bind);
                assert_eq!(cursor.status(), Status::Ready);
                assert_eq!(cursor.current().descriptor(), desc);
                assert_eq!(ctx.snapshot().unwrap(), before);
                let r = j
                    .advance_native_mna_adaptive_be_controller_v1(
                        &mut permit,
                        &shape,
                        &program,
                        &mut cursor,
                        &NO,
                    )
                    .unwrap();
                let want = match lane {
                    0 => Code::RejectLimit,
                    1 => Code::MinStep,
                    _ => Code::AttemptLimit,
                };
                assert_eq!(cursor.status(), Status::Stopped(want));
                assert_eq!(r.status, cursor.status());
                assert_eq!(
                    r.outcome,
                    Some(if lane == 2 { O::Accepted } else { O::Rejected })
                );
                if lane < 2 {
                    assert_eq!(cursor.current().descriptor(), desc);
                    assert_eq!(live(&ctx), base);
                    assert!(cursor.older().is_none());
                } else {
                    assert_eq!(
                        cursor.current().descriptor().state.time_bits,
                        1f64.to_bits()
                    );
                    assert!(cursor.older().is_some());
                }
                let before = ctx.snapshot().unwrap();
                let again = j
                    .advance_native_mna_adaptive_be_controller_v1(
                        &mut permit,
                        &shape,
                        &program,
                        &mut cursor,
                        &NO,
                    )
                    .unwrap();
                assert_eq!(again.outcome, Some(O::Stopped(want)));
                assert_eq!(ctx.snapshot().unwrap(), before);
                drop(cursor);
            }
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
#[test]
fn adaptive_controller_grid_check_actual_paid_one_ulp_horizon_no_lower() {
    use NativeMnaAdaptiveBeControllerCodeV1 as Code;
    use NativeMnaAdaptiveBeControllerOutcomeV1 as O;
    use NativeMnaAdaptiveBeControllerStatusV1 as Status;
    let (ctx, mut permit) = create_native_mna_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(limits(2)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    {
        let na = u64::MAX;
        let rec = j
            .import_u64(&[1, 0, 1, na, na, 0, 0, 1, na, na], &NO)
            .unwrap()
            .0;
        let par = j.import_f64(&[99., 1.], &NO).unwrap().0;
        let src = j.bind_native_mna_source_v1(1, &rec, &par, &NO).unwrap();
        let shape = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let t = 1e16f64;
        let knot = t.next_up();
        let end = knot.next_up();
        let ord = j.import_u64(&[0], &NO).unwrap().0;
        let times = j.import_f64(&[t, knot, end], &NO).unwrap().0;
        let table = j.import_f64(&[1., 1., 1.], &NO).unwrap().0;
        let (program, _) = j
            .bind_native_mna_drive_program_v1(&shape, &ord, &times, &table, &NO)
            .unwrap();
        let guess = j.import_f64(&[1., -1.], &NO).unwrap().0;
        let mut p = policy(1.);
        p.end_time = end;
        p.minimum_h = 0.5;
        p.initial_h = 1.;
        p.maximum_h = 4.;
        p.gmres.restart = 2;
        let (initial, _) = j
            .accept_native_mna_driven_initial_v1(
                permit.adaptive_mut().driven_mut(),
                &shape,
                &guess,
                &program,
                t,
                p.gmres,
                p.nonlinear,
                &NO,
            )
            .unwrap();
        let desc = initial.descriptor();
        let base = live(&ctx);
        let (mut cursor, _) = j
            .begin_native_mna_adaptive_be_controller_v1(
                &mut permit,
                &shape,
                &program,
                initial,
                p,
                &NO,
            )
            .unwrap();
        let old = ctx.snapshot().unwrap();
        let r = j
            .advance_native_mna_adaptive_be_controller_v1(
                &mut permit,
                &shape,
                &program,
                &mut cursor,
                &NO,
            )
            .unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(r.status, Status::Stopped(Code::UnrepresentableGrid));
        assert_eq!(r.outcome, Some(O::Stopped(Code::UnrepresentableGrid)));
        assert_eq!(r.nominal_target_bits, Some(knot.to_bits()));
        assert_eq!(r.knot.unwrap().next.unwrap().time_bits, knot.to_bits());
        assert_eq!(r.cap_time_bits, Some(knot.to_bits()));
        assert_eq!(r.plan.unwrap().authorized, 64);
        assert_eq!(r.candidates.iter().flatten().count(), 1);
        let g = r.candidates[0].unwrap();
        assert_eq!(g.target_bits, knot.to_bits());
        assert!(g.grid.is_none());
        assert_eq!(g.code, Some(Code::UnrepresentableGrid));
        assert_eq!(g.work.authorized, 32);
        assert!(r.trial.is_none() && r.decision.is_none());
        assert_eq!((r.counters.issued, r.counters.completed), (0, 0));
        assert_eq!(after.work_spent - old.work_spent, 192);
        assert_eq!(after.allocator_attempts, old.allocator_attempts);
        assert_eq!(cursor.current().descriptor(), desc);
        assert_eq!(live(&ctx), base);
        drop(cursor);
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
}
#[test]
fn adaptive_controller_next_knot_boundary_strict_min_no_grid_or_lower() {
    use NativeMnaAdaptiveBeControllerCodeV1 as Code;
    use NativeMnaAdaptiveBeControllerOutcomeV1 as O;
    use NativeMnaAdaptiveBeControllerStatusV1 as Status;
    let (ctx, mut permit) = create_native_mna_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(limits(2)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    {
        let na = u64::MAX;
        let rec = j
            .import_u64(&[1, 0, 1, na, na, 0, 0, 1, na, na], &NO)
            .unwrap()
            .0;
        let par = j.import_f64(&[99., 1.], &NO).unwrap().0;
        let src = j.bind_native_mna_source_v1(1, &rec, &par, &NO).unwrap();
        let shape = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ord = j.import_u64(&[0], &NO).unwrap().0;
        let times = j.import_f64(&[0., 0.0625, 1.], &NO).unwrap().0;
        let table = j.import_f64(&[1., 1., 1.], &NO).unwrap().0;
        let (program, _) = j
            .bind_native_mna_drive_program_v1(&shape, &ord, &times, &table, &NO)
            .unwrap();
        let guess = j.import_f64(&[1., -1.], &NO).unwrap().0;
        let mut p = policy(1.);
        p.gmres.restart = 2;
        let (initial, _) = j
            .accept_native_mna_driven_initial_v1(
                permit.adaptive_mut().driven_mut(),
                &shape,
                &guess,
                &program,
                0.,
                p.gmres,
                p.nonlinear,
                &NO,
            )
            .unwrap();
        let desc = initial.descriptor();
        let base = live(&ctx);
        let (mut cursor, _) = j
            .begin_native_mna_adaptive_be_controller_v1(
                &mut permit,
                &shape,
                &program,
                initial,
                p,
                &NO,
            )
            .unwrap();
        let old = ctx.snapshot().unwrap();
        let r = j
            .advance_native_mna_adaptive_be_controller_v1(
                &mut permit,
                &shape,
                &program,
                &mut cursor,
                &NO,
            )
            .unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(r.status, Status::Stopped(Code::MinStep));
        assert_eq!(r.outcome, Some(O::Stopped(Code::MinStep)));
        let knot = r.knot.unwrap();
        assert_eq!(knot.next.unwrap().time_bits, 0.0625f64.to_bits());
        assert_eq!(r.cap_time_bits, Some(0.0625f64.to_bits()));
        assert_eq!(
            (knot.lookup_work.authorized, knot.lookup_work.prepaid),
            (24, 32)
        );
        assert_eq!(r.plan.unwrap().authorized, 64);
        assert!(
            r.candidates.iter().all(Option::is_none) && r.trial.is_none() && r.decision.is_none()
        );
        assert_eq!(r.counters.issued, 0);
        assert_eq!(after.work_spent - old.work_spent, 160);
        assert_eq!(after.allocator_attempts, old.allocator_attempts);
        assert_eq!(cursor.current().descriptor(), desc);
        assert_eq!(live(&ctx), base);
        let before = ctx.snapshot().unwrap();
        let terminal = j
            .advance_native_mna_adaptive_be_controller_v1(
                &mut permit,
                &shape,
                &program,
                &mut cursor,
                &NO,
            )
            .unwrap();
        assert!(terminal.knot.is_none() && terminal.plan.is_none());
        assert_eq!(ctx.snapshot().unwrap(), before);
        drop(cursor);
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
}
