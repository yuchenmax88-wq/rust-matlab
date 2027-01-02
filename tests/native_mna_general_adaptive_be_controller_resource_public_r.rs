//! Independent N6b2 actual controller resource and direct-lower comparisons.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
const X: u64 = u64::MAX;
static NO: AtomicBool = AtomicBool::new(false);
type CP = NativeMnaGeneralAdaptiveBeControllerPolicyV1;
type C = NativeMnaGeneralAdaptiveBeControllerCauseV1;
type St = NativeMnaAdaptiveBeControllerStageV1;
type Status = NativeMnaAdaptiveBeControllerStatusV1;
type Code = NativeMnaAdaptiveBeControllerCodeV1;
type Outcome = NativeMnaAdaptiveBeControllerOutcomeV1;
type Counters = NativeMnaAdaptiveBeControllerCountersV1;
type Receipt = NativeMnaGeneralAdaptiveBeControllerAdvanceReceiptV1;
type Trial = NativeMnaGeneralAdaptiveBeTrialReceiptV1;
type Out<'j> = NativeMnaAdaptiveBeOutcomeV1<'j>;
fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 1_000_000_000,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 192,
        pins: 256,
        reservations: 128,
        metadata_bytes: 8_000_000,
    }
}
fn policy() -> CP {
    let lu = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::CertifiedPivots,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: 25,
    };
    CP {
        minimum_h: 0.125,
        initial_h: 0.5,
        maximum_h: 0.5,
        end_time: 0.5,
        max_total_attempts: 8,
        max_consecutive_rejections: 4,
        linear: NativeMnaGeneralLinearPolicyV1 {
            correction: lu,
            terminal: lu,
            solve: NativeCscLuSolvePolicyV1 {
                audit: NativeCscLuAuditV1::ExactComponentwise,
                relative_tolerance_bits: 0,
            },
        },
        nonlinear: NativeMnaNonlinearPolicyV1 {
            direction_profile: NativeMnaDirectionProfileV1::Unprojected,
            tolerance: NativeMnaCorrectionToleranceV1 {
                absolute_v: 0.,
                absolute_a: 0.,
            },
            scales: NativeMnaMeritScaleV1 {
                scale_a: 1.,
                scale_v: 1.,
            },
            initial_damping: 1.,
            minimum_damping: 0.5,
            max_accepted_iterations: 2,
            max_backtracks_per_direction: 0,
        },
        tolerance: NativeMnaAdaptiveBeToleranceV1 {
            absolute_v: 0.25,
            absolute_a: 0.25,
            relative: 0.,
        },
    }
}
fn live(s: ResourceContextSnapshotV1) -> (u64, u64, u32, u32, u32, u64) {
    (
        s.committed_bytes,
        s.pending_bytes,
        s.live_owners,
        s.live_pin_slots,
        s.live_reservations,
        s.payload_spent,
    )
}
macro_rules! setup {
    ($j:ident,$st:ident,$pr:ident,$x:ident,$o:ident,$times:ident) => {
        let t = $j
            .import_u64(
                &[
                    10, 0, 3, X, X, 10, 1, 3, X, X, 3, 0, 3, 1, 3, 3, 1, 3, 0, 3, 3, 0, 3, 2, 3, 3,
                    1, 3, 2, 3, 1, 2, 3, X, X, 0, 2, 3, X, X, 5, 2, 3, X, X,
                ],
                &NO,
            )
            .unwrap()
            .0;
        let p = $j
            .import_f64(&[1., 1., 2., 1., -3., -2., 1., 1., 1., 1.], &NO)
            .unwrap()
            .0;
        let src = $j.bind_native_mna_source_v3(3, &t, &p, &NO).unwrap();
        let $st = $j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let $o = $j.import_u64(&[6], &NO).unwrap().0;
        let $times = $j.import_f64(&[0., 0.5, 1., 2.], &NO).unwrap().0;
        let v = $j.import_f64(&[1., 5., 1., 1.], &NO).unwrap().0;
        let $pr = $j
            .bind_native_mna_drive_program_v3(&$st, &$o, &$times, &v, &NO)
            .unwrap()
            .0;
        let $x = $j.import_f64(&[1., 1., 1., -2., 1.], &NO).unwrap().0;
    };
}
#[test]
fn n6b2_r_controller_quote_exact_new_and_legacy() {
    let req = ResourceRequestV1::ExplicitV1(limits());
    let mut s = slots();
    let old = quote_native_mna_adaptive_be_controller_context_v1(req, s).unwrap();
    let oldroles = NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1;
    assert_eq!(
        old.metadata.shell_bytes,
        (*oldroles.iter().max().unwrap() as u64)
            .max(NATIVE_MNA_ADAPTIVE_BE_METADATA_SHELL_BYTES_V1)
    );
    let q = quote_native_mna_general_adaptive_be_controller_context_v1(req, s).unwrap();
    let roles = NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1;
    assert_eq!(
        q.metadata.shell_bytes,
        (*roles.iter().max().unwrap() as u64)
            .max(NATIVE_MNA_GENERAL_ADAPTIVE_BE_METADATA_SHELL_BYTES_V1)
            .max(NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1)
    );
    assert_eq!(
        NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1,
        q.metadata.shell_bytes
    );
    assert_eq!(
        size_of::<NativeMnaGeneralAdaptiveBeControllerPermitV1>(),
        size_of::<NativeMnaGeneralAdaptiveBePermitV1>()
    );
    assert_eq!(
        align_of::<NativeMnaGeneralAdaptiveBeControllerPermitV1>(),
        align_of::<NativeMnaGeneralAdaptiveBePermitV1>()
    );
    s.metadata_bytes = q.metadata.metadata_bytes;
    let (c, _) = create_native_mna_general_adaptive_be_controller_context_v1(req, s, &NO).unwrap();
    assert_eq!(c.metadata_quote(), q.metadata);
    s.metadata_bytes -= 1;
    let e = match create_native_mna_general_adaptive_be_controller_context_v1(req, s, &NO) {
        Ok(_) => panic!("one-short metadata"),
        Err(e) => e,
    };
    assert_eq!(e.code, ResourceLedgerCodeV1::MetadataLimit);
}
#[derive(Clone, Copy)]
struct Direct {
    work: u128,
    knot: NativeMnaDriveNextKnotReceiptV1,
    trial: Trial,
}
#[inline(never)]
fn direct() -> [Direct; 3] {
    let l = limits();
    let (c, mut permit) = create_native_mna_general_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, st, pr, x, o, times);
    let p = policy();
    let (mut current, _) = j
        .accept_native_mna_driven_general_initial_v1(
            permit.adaptive_mut().general_mut(),
            &st,
            &x,
            &pr,
            0.,
            p.linear,
            p.nonlinear,
            &NO,
        )
        .unwrap();
    let mut older = None;
    let mut data = Vec::new();
    for target in [0.5, 0.25, 0.5] {
        let base = c.snapshot().unwrap();
        let desc = current.descriptor();
        let knot = j
            .next_native_mna_drive_knot_v1(
                permit.drive_pwl(),
                &pr,
                f64::from_bits(desc.state.time_bits),
                &NO,
            )
            .unwrap();
        let (out, trial) = j
            .trial_native_mna_general_adaptive_be_v1(
                permit.adaptive_mut(),
                &st,
                &pr,
                &current,
                target,
                p.linear,
                p.nonlinear,
                p.tolerance,
                &NO,
            )
            .unwrap();
        if let Out::Accepted {
            midpoint,
            final_state,
        } = out
        {
            drop(std::mem::replace(&mut current, final_state));
            drop(older.replace(midpoint));
        }
        data.push(Direct {
            work: c.snapshot().unwrap().work_spent - base.work_spent,
            knot,
            trial,
        });
    }
    assert_eq!(current.as_slice(), &[5., 5., 5., -7.75, 2.75]);
    assert_eq!(older.unwrap().as_slice(), &[4., 4., 4., -6.125, 2.125]);
    data.try_into().ok().unwrap()
}
fn compare(d: Direct, r: &Receipt) {
    let k = r.knot.unwrap();
    let t = r.trial.unwrap();
    assert_eq!(k.query_time_bits, d.knot.query_time_bits);
    assert_eq!(k.relation, d.knot.relation);
    assert_eq!(k.lower, d.knot.lower);
    assert_eq!(k.next, d.knot.next);
    assert_eq!(k.search_visits, d.knot.search_visits);
    assert_eq!(k.successor_read, d.knot.successor_read);
    assert_eq!(k.time_validation, d.knot.time_validation);
    assert_eq!(k.lookup_work, d.knot.lookup_work);
    assert_eq!(t.common.grid, d.trial.common.grid);
    assert_eq!(t.common.preflight, d.trial.common.preflight);
    assert_eq!(t.common.comparison, d.trial.common.comparison);
    assert_eq!(t.common.publication, d.trial.common.publication);
    assert_eq!(t.common.worst, d.trial.common.worst);
    assert_eq!(t.common.checked_coordinates, 5);
    for i in 0..3 {
        let a = t.common.steps[i].unwrap();
        let b = d.trial.common.steps[i].unwrap();
        assert_eq!(
            (
                a.lineage_id,
                a.predecessor_lineage_id,
                a.time_bits,
                a.h_bits,
                a.nonlinear_counts,
                a.physical
            ),
            (
                b.lineage_id,
                b.predecessor_lineage_id,
                b.time_bits,
                b.h_bits,
                b.nonlinear_counts,
                b.physical
            )
        );
        let a = t.proofs[i].unwrap();
        let b = d.trial.proofs[i].unwrap();
        assert_eq!(a.previous_lineage_id, b.previous_lineage_id);
        assert_eq!(a.gauge_work, b.gauge_work);
        assert_eq!(a.factor_prepaid, b.factor_prepaid);
        assert_eq!(a.solve_prepaid, b.solve_prepaid);
        assert_eq!(a.canonical.prepaid, b.canonical.prepaid);
        assert_eq!(a.canonical.matrix.nnz, b.canonical.matrix.nnz);
        assert_eq!(a.terminal_factor.rank, b.terminal_factor.rank);
        assert_eq!(a.terminal_factor_work, b.terminal_factor_work);
        assert_eq!(a.canonical.matrix, a.terminal_factor.source);
    }
}
#[inline(never)]
fn run_completed(d: [Direct; 3]) {
    let l = limits();
    let (c, mut permit) = create_native_mna_general_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, st, pr, x, o, times);
    let p = policy();
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(
            permit.adaptive_mut().general_mut(),
            &st,
            &x,
            &pr,
            0.,
            p.linear,
            p.nonlinear,
            &NO,
        )
        .unwrap();
    let desc = i.descriptor();
    let startlive = live(c.snapshot().unwrap());
    let w = c.snapshot().unwrap().work_spent;
    let (mut cursor, start) = j
        .begin_native_mna_general_adaptive_be_controller_v1(&mut permit, &st, &pr, i, p, &NO)
        .unwrap();
    assert_eq!(start.authorized, 128);
    assert_eq!(c.snapshot().unwrap().work_spent - w, start.prepaid);
    let mut accepted_live = None;
    for (k, a) in d.into_iter().enumerate() {
        let prev = cursor.current().descriptor();
        let before = c.snapshot().unwrap();
        let r = j
            .advance_native_mna_general_adaptive_be_controller_v1(
                &mut permit,
                &st,
                &pr,
                &mut cursor,
                &NO,
            )
            .unwrap();
        compare(a, &r);
        assert_eq!(r.plan.unwrap().authorized, 64);
        assert_eq!(r.candidates.iter().flatten().count(), 1);
        assert_eq!(r.candidates[0].unwrap().work.authorized, 32);
        assert_eq!(r.decision.unwrap().authorized, 64);
        assert_eq!(
            c.snapshot().unwrap().work_spent - before.work_spent,
            a.work + 64 + 32 + 64
        );
        if k == 0 {
            assert_eq!(r.outcome, Some(Outcome::Rejected));
            assert_eq!(cursor.current().descriptor(), desc);
            assert!(cursor.older().is_none());
            assert_eq!(live(c.snapshot().unwrap()), startlive);
            assert_eq!(cursor.next_h(), 0.25);
        } else {
            assert_eq!(r.outcome, Some(Outcome::Accepted));
            assert_ne!(cursor.current().descriptor(), prev);
            assert_eq!(
                cursor.current().descriptor().state.lineage_id,
                if k == 1 { 7 } else { 10 }
            );
            assert_eq!(
                cursor.older().unwrap().descriptor().state.lineage_id,
                if k == 1 { 6 } else { 9 }
            );
        }
        if k == 1 {
            accepted_live = Some(live(c.snapshot().unwrap()));
        }
        if k == 2 {
            assert_eq!(Some(live(c.snapshot().unwrap())), accepted_live);
        }
        assert_eq!(r.counters, cursor.counters());
    }
    assert_eq!(cursor.status(), Status::Finished);
    assert_eq!(
        cursor.counters(),
        Counters {
            issued: 3,
            completed: 3,
            accepted: 2,
            rejected: 1,
            consecutive_rejections: 0
        }
    );
    let before = c.snapshot().unwrap();
    let prior = cursor.current().descriptor();
    let older = cursor.older().unwrap().descriptor();
    let r = j
        .advance_native_mna_general_adaptive_be_controller_v1(
            &mut permit,
            &st,
            &pr,
            &mut cursor,
            &NO,
        )
        .unwrap();
    assert_eq!(r.outcome, Some(Outcome::Finished));
    assert!(r.knot.is_none() && r.trial.is_none() && r.plan.is_none() && r.decision.is_none());
    assert_eq!(c.snapshot().unwrap().work_spent, before.work_spent);
    let (a, b) = cursor.into_states();
    assert_eq!(a.descriptor(), prior);
    assert_eq!(b.unwrap().descriptor(), older);
}
#[test]
fn n6b2_r_direct_actual_knot_trial_work_and_owned_complete_pair() {
    run_completed(direct());
}
#[test]
fn n6b2_r_start_foreign_auth_and_invalid_limits_preserve_original_token() {
    let l = limits();
    let (c, mut permit) = create_native_mna_general_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, st, pr, x, o, times);
    let p = policy();
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(
            permit.adaptive_mut().general_mut(),
            &st,
            &x,
            &pr,
            0.,
            p.linear,
            p.nonlinear,
            &NO,
        )
        .unwrap();
    let desc = i.descriptor();
    let ptr = i.as_slice().as_ptr();
    let base = c.snapshot().unwrap();
    let (_, mut foreign) = create_native_mna_general_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let (i, e) = j
        .begin_native_mna_general_adaptive_be_controller_v1(&mut foreign, &st, &pr, i, p, &NO)
        .unwrap_err();
    assert_eq!(e.stage, St::Entry);
    assert!(
        matches!(e.cause,C::Trial{error} if matches!(error.cause,NativeMnaGeneralAdaptiveBeCauseV1::Bind{..}))
    );
    assert_eq!(e.completed, Receipt::default());
    assert_eq!(i.descriptor(), desc);
    assert_eq!(i.as_slice().as_ptr(), ptr);
    assert_eq!(c.snapshot().unwrap().work_spent, base.work_spent);
    let mut bad = p;
    bad.max_total_attempts = 0;
    let (i, e) = j
        .begin_native_mna_general_adaptive_be_controller_v1(&mut permit, &st, &pr, i, bad, &NO)
        .unwrap_err();
    assert_eq!(e.stage, St::Start);
    assert!(matches!(
        e.cause,
        C::Input {
            code: Code::InvalidAttemptLimits,
            ..
        }
    ));
    assert_eq!(e.active_work.unwrap().authorized, 128);
    assert_eq!(i.descriptor(), desc);
    assert_eq!(live(c.snapshot().unwrap()), live(base));
    let (cursor, _) = j
        .begin_native_mna_general_adaptive_be_controller_v1(&mut permit, &st, &pr, i, p, &NO)
        .unwrap();
    assert_eq!(cursor.current().as_slice().as_ptr(), ptr);
}
#[inline(never)]
fn budget_pull(cap: u128, expected: Option<St>) -> (u128, u128, u128) {
    let mut l = limits();
    l.work_credits = cap;
    let (c, mut permit) = create_native_mna_general_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, st, pr, x, o, times);
    let mut p = policy();
    p.tolerance.absolute_a = 1.;
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(
            permit.adaptive_mut().general_mut(),
            &st,
            &x,
            &pr,
            0.,
            p.linear,
            p.nonlinear,
            &NO,
        )
        .unwrap();
    let desc = i.descriptor();
    let (mut cursor, _) = j
        .begin_native_mna_general_adaptive_be_controller_v1(&mut permit, &st, &pr, i, p, &NO)
        .unwrap();
    let before = c.snapshot().unwrap();
    let r = j.advance_native_mna_general_adaptive_be_controller_v1(
        &mut permit,
        &st,
        &pr,
        &mut cursor,
        &NO,
    );
    let (knot, used) = match expected {
        None => {
            let r = r.unwrap();
            let k = r.knot.unwrap();
            assert_eq!(r.outcome, Some(Outcome::Accepted));
            (
                k.time_validation.prepaid + k.lookup_work.prepaid,
                c.snapshot().unwrap().work_spent,
            )
        }
        Some(stage) => {
            let e = r.unwrap_err();
            assert_eq!(e.stage, stage);
            assert!(
                matches!(e.cause,C::Ledger{error} if error.code==ResourceLedgerCodeV1::WorkLimit)
            );
            assert_eq!(e.active_work.unwrap().authorized, 0);
            assert_eq!(cursor.current().descriptor(), desc);
            assert!(cursor.older().is_none());
            assert_eq!(live(c.snapshot().unwrap()), live(before));
            if stage == St::Plan {
                assert!(
                    e.completed.plan.is_none()
                        && e.completed.candidates.iter().all(Option::is_none)
                );
                assert_eq!(cursor.counters(), Counters::default());
            }
            if stage == St::Grid {
                assert!(
                    e.completed.plan.is_some()
                        && e.completed.candidates.iter().all(Option::is_none)
                );
                assert_eq!(cursor.counters(), Counters::default());
            }
            if stage == St::Decision {
                assert!(e.completed.trial.unwrap().common.publication.is_some());
                assert_eq!(
                    cursor.counters(),
                    Counters {
                        issued: 1,
                        completed: 1,
                        ..Counters::default()
                    }
                );
            }
            let k = e.completed.knot.unwrap();
            (
                k.time_validation.prepaid + k.lookup_work.prepaid,
                c.snapshot().unwrap().work_spent,
            )
        }
    };
    (before.work_spent, knot, used)
}
#[test]
fn n6b2_r_actual_plan_grid_decision_work_caps_one_short() {
    let (before, knot, used) = budget_pull(limits().work_credits, None);
    budget_pull(before + knot + 63, Some(St::Plan));
    budget_pull(before + knot + 64 + 31, Some(St::Grid));
    budget_pull(used - 1, Some(St::Decision));
    assert_eq!(budget_pull(used, None).2, used);
}
