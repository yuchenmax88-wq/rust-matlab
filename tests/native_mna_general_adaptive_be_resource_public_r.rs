//! Independent N6b1 actual three-lower and resource tests, frozen before product.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const NA: u64 = u64::MAX;
type LP = NativeMnaGeneralLinearPolicyV1;
type NP = NativeMnaNonlinearPolicyV1;
type RR = NativeMnaGeneralAdaptiveBeTrialReceiptV1;
type GR = NativeMnaDrivenGeneralAcceptanceReceiptV1;
type C = NativeMnaGeneralAdaptiveBeCauseV1;
type St = NativeMnaAdaptiveBeStageV1;
type Out<'j> = NativeMnaAdaptiveBeOutcomeV1<'j>;
fn lim() -> ResourceLimitsV1 {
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
        metadata_bytes: 4_000_000,
    }
}
fn policies() -> (LP, NP) {
    let p = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::CertifiedPivots,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: 16,
    };
    (
        LP {
            correction: p,
            terminal: p,
            solve: NativeCscLuSolvePolicyV1 {
                audit: NativeCscLuAuditV1::ExactComponentwise,
                relative_tolerance_bits: 0,
            },
        },
        NP {
            direction_profile: NativeMnaDirectionProfileV1::Unprojected,
            tolerance: NativeMnaCorrectionToleranceV1 {
                absolute_a: 0.,
                absolute_v: 0.,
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
    )
}
fn tol(a: f64) -> NativeMnaAdaptiveBeToleranceV1 {
    NativeMnaAdaptiveBeToleranceV1 {
        absolute_a: a,
        absolute_v: a,
        relative: 0.,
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
                    0, 0, 3, NA, NA, 0, 1, 3, NA, NA, 0, 2, 3, NA, NA, 4, 2, 3, NA, NA, 3, 0, 3, 1,
                    3, 3, 0, 3, 2, 3, 3, 1, 3, 0, 3, 3, 1, 3, 2, 3, 2, 3, 2, NA, NA,
                ],
                &NO,
            )
            .unwrap()
            .0;
        let p = $j
            .import_f64(&[1., 1., 1., 2., 9., 2., -3., 1., -2., 0.], &NO)
            .unwrap()
            .0;
        let source = $j.bind_native_mna_source_v3(3, &t, &p, &NO).unwrap();
        let $st = $j.compile_native_mna_structure_v1(&source, &NO).unwrap();
        let $o = $j.import_u64(&[8], &NO).unwrap().0;
        let $times = $j.import_f64(&[0., 2., 4.], &NO).unwrap().0;
        let v = $j.import_f64(&[0., 0., 0.], &NO).unwrap().0;
        let $pr = $j
            .bind_native_mna_drive_program_v3(&$st, &$o, &$times, &v, &NO)
            .unwrap()
            .0;
        let $x = $j.import_f64(&[9., 9., 9., -9.], &NO).unwrap().0;
    };
}
#[test]
fn n6b1_r_exact_context_quote_and_old_authority_layout() {
    let req = ResourceRequestV1::ExplicitV1(lim());
    let mut s = slots();
    let q = quote_native_mna_general_adaptive_be_context_v1(req, s).unwrap();
    let roles = NATIVE_MNA_GENERAL_ADAPTIVE_BE_METADATA_ROLES_V1;
    let shell = (*roles.iter().max().unwrap() as u64)
        .max(NATIVE_MNA_ADAPTIVE_BE_METADATA_SHELL_BYTES_V1)
        .max(NATIVE_MNA_DRIVEN_GENERAL_METADATA_SHELL_BYTES_V1)
        .max(NATIVE_MNA_DRIVEN_GENERAL_EVENT_METADATA_SHELL_BYTES_V1);
    assert_eq!(q.metadata.shell_bytes, shell);
    assert_eq!(
        NATIVE_MNA_GENERAL_ADAPTIVE_BE_METADATA_SHELL_BYTES_V1,
        shell
    );
    assert_eq!(
        size_of::<NativeMnaGeneralAdaptiveBePermitV1>(),
        size_of::<NativeMnaDrivenGeneralPermitV1>()
    );
    assert_eq!(
        align_of::<NativeMnaGeneralAdaptiveBePermitV1>(),
        align_of::<NativeMnaDrivenGeneralPermitV1>()
    );
    s.metadata_bytes = q.metadata.metadata_bytes;
    let (c, _) = create_native_mna_general_adaptive_be_context_v1(req, s, &NO).unwrap();
    assert_eq!(c.metadata_quote(), q.metadata);
    s.metadata_bytes -= 1;
    let e = match create_native_mna_general_adaptive_be_context_v1(req, s, &NO) {
        Ok(_) => panic!("metadata one-short"),
        Err(e) => e,
    };
    assert_eq!(e.code, ResourceLedgerCodeV1::MetadataLimit);
}
fn compare_proof(r: &RR, k: usize, l: &GR) {
    let q = r.common.steps[k].unwrap();
    let p = r.proofs[k].unwrap();
    let a = &l.acceptance.acceptance;
    assert_eq!(q.lineage_id, a.state.lineage_id);
    assert_eq!(
        q.predecessor_lineage_id,
        a.state.predecessor_lineage_id.unwrap()
    );
    assert_eq!(q.time_bits, a.state.time_bits);
    assert_eq!(Some(q.h_bits), a.state.h_bits);
    assert_eq!(q.nonlinear_counts, a.nonlinear.counts);
    assert_eq!(q.physical, a.physical.physical);
    assert_eq!(q.physical_authorized, a.physical.work.authorized);
    assert_eq!(p.previous_lineage_id, l.previous_lineage_id.unwrap());
    assert_eq!(Some(p.previous_lineage_id), a.state.predecessor_lineage_id);
    assert_eq!(p.factor_prepaid, l.directions.factor_prepaid);
    assert_eq!(p.solve_prepaid, l.directions.solve_prepaid);
    assert_eq!(p.gauge, l.gauge.outcome);
    assert_eq!(p.gauge_work, l.gauge.work);
    assert_eq!(p.open_devices, l.gauge.open_devices);
    assert_eq!(p.checked_nodes, l.gauge.checked_nodes);
    assert_eq!(p.canonical.prepaid, l.canonical.prepaid);
    assert_eq!(p.canonical.matrix.nnz, l.canonical.matrix.nnz);
    assert_eq!(
        p.terminal_factor.policy,
        l.terminal_factor.descriptor.policy
    );
    assert_eq!(
        p.terminal_factor.placements,
        l.terminal_factor.descriptor.placements
    );
    assert_eq!(
        p.terminal_factor.fill_insertions,
        l.terminal_factor.descriptor.fill_insertions
    );
    assert_eq!(
        p.terminal_factor.rank,
        NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots: 4 }
    );
    assert_eq!(p.terminal_factor_work, l.terminal_factor.work);
    assert_eq!(p.terminal_factor.source, p.canonical.matrix);
}
#[inline(never)]
fn direct_trial() -> (u128, [GR; 3]) {
    let l = lim();
    let (c, mut p) =
        create_native_mna_driven_general_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, st, pr, x, o, times);
    let (lp, nl) = policies();
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(&mut p, &st, &x, &pr, 0., lp, nl, &NO)
        .unwrap();
    let w = c.snapshot().unwrap().work_spent;
    let (a, ra) = j
        .accept_native_mna_driven_general_be_v1(&mut p, &st, i.values(), &pr, &i, 2., lp, nl, &NO)
        .unwrap();
    let (b, rb) = j
        .accept_native_mna_driven_general_be_v1(&mut p, &st, i.values(), &pr, &i, 1., lp, nl, &NO)
        .unwrap();
    let (d, rd) = j
        .accept_native_mna_driven_general_be_v1(&mut p, &st, b.values(), &pr, &b, 2., lp, nl, &NO)
        .unwrap();
    assert_eq!(a.as_slice(), &[4.5, 4.5, 4.5, -4.5]);
    assert_eq!(b.as_slice(), &[6., 6., 6., -6.]);
    assert_eq!(d.as_slice(), &[4., 4., 4., -4.]);
    (c.snapshot().unwrap().work_spent - w, [ra, rb, rd])
}
#[inline(never)]
fn trial(a: f64) -> (u128, RR) {
    let l = lim();
    let (c, mut p) = create_native_mna_general_adaptive_be_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, st, pr, x, o, times);
    let (lp, nl) = policies();
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(p.general_mut(), &st, &x, &pr, 0., lp, nl, &NO)
        .unwrap();
    let old = i.descriptor();
    let baseline = c.snapshot().unwrap();
    let (out, r) = j
        .trial_native_mna_general_adaptive_be_v1(&mut p, &st, &pr, &i, 2., lp, nl, tol(a), &NO)
        .unwrap();
    assert_eq!(r.linear, lp);
    assert_eq!(r.common.checked_coordinates, 4);
    assert_eq!(r.common.preflight.unwrap().authorized, 64);
    assert_eq!(r.common.comparison.unwrap().authorized, 256);
    assert!(r.proofs.iter().all(Option::is_some));
    assert_eq!(r.common.worst.unwrap().index, 0);
    if a >= 0.5 {
        let Out::Accepted {
            midpoint,
            final_state,
        } = out
        else {
            panic!("actual equality or loose accept")
        };
        assert_eq!(midpoint.as_slice(), &[6., 6., 6., -6.]);
        assert_eq!(final_state.as_slice(), &[4., 4., 4., -4.]);
        assert_eq!(r.common.publication.unwrap().authorized, 64);
        assert_eq!(
            midpoint.descriptor().state.lineage_id,
            r.common.steps[1].unwrap().lineage_id
        );
        assert_eq!(
            final_state.descriptor().state.lineage_id,
            r.common.steps[2].unwrap().lineage_id
        );
        drop((midpoint, final_state));
    } else {
        assert!(matches!(out, Out::Rejected));
        assert!(r.common.publication.is_none());
    }
    let after = c.snapshot().unwrap();
    assert_eq!(live(after), live(baseline));
    assert_eq!(i.descriptor(), old);
    (after.work_spent - baseline.work_spent, r)
}
#[test]
fn n6b1_r_three_actual_lower_comparator_exact_work_and_cleanup() {
    let (w, lower) = direct_trial();
    for a in [1., 0.5, 0.25, 0.5f64.next_down()] {
        let (delta, r) = trial(a);
        assert_eq!(delta, w + 64 + 256 + if a >= 0.5 { 64 } else { 0 });
        for (k, step) in lower.iter().enumerate() {
            compare_proof(&r, k, step);
        }
    }
}
#[test]
fn n6b1_r_actual_event_right_authority_and_zero_work_wrong_program() {
    let l = lim();
    let (c, mut p) = create_native_mna_general_adaptive_be_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, st, pr, x, o, times);
    let (lp, nl) = policies();
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(p.general_mut(), &st, &x, &pr, 0., lp, nl, &NO)
        .unwrap();
    let right_values = j.import_f64(&[1., 1., 1.], &NO).unwrap().0;
    let right = j
        .bind_native_mna_drive_program_v3(&st, &o, &times, &right_values, &NO)
        .unwrap()
        .0;
    assert_ne!(pr.descriptor(), right.descriptor());
    let (event, _) = j
        .accept_native_mna_driven_general_event_v1(
            p.general_mut(),
            &st,
            i.values(),
            &pr,
            &right,
            &i,
            lp,
            nl,
            &NO,
        )
        .unwrap();
    let base = c.snapshot().unwrap();
    let old = event.descriptor();
    let e = j
        .trial_native_mna_general_adaptive_be_v1(
            &mut p,
            &st,
            &pr,
            &event,
            2.,
            lp,
            nl,
            tol(100.),
            &NO,
        )
        .unwrap_err();
    assert_eq!(e.stage, St::Bind);
    assert!(matches!(e.cause, C::Bind { .. }));
    assert_eq!(
        e.completed.common,
        NativeMnaAdaptiveBeTrialReceiptV1::default()
    );
    assert!(e.completed.proofs.iter().all(Option::is_none));
    assert_eq!(c.snapshot().unwrap().work_spent, base.work_spent);
    // Preserve the genuine strict midpoint failure: with I=+1 the exact
    // discrete midpoint is 19/3 (non-dyadic), so zero-tolerance audit refuses.
    let e = j
        .trial_native_mna_general_adaptive_be_v1(
            &mut p,
            &st,
            &right,
            &event,
            2.,
            lp,
            nl,
            tol(100.),
            &NO,
        )
        .unwrap_err();
    assert_eq!(e.stage, St::Midpoint);
    assert!(e.active_work.is_none());
    assert_eq!(e.completed.common.preflight.unwrap().authorized, 64);
    assert_eq!(e.completed.common.checked_coordinates, 0);
    assert!(e.completed.common.comparison.is_none());
    assert!(e.completed.common.publication.is_none());
    assert_eq!(
        e.completed.common.steps.map(|x| x.is_some()),
        [true, false, false]
    );
    assert_eq!(
        e.completed.proofs.map(|x| x.is_some()),
        [true, false, false]
    );
    let coarse = e.completed.common.steps[0].unwrap();
    assert_eq!(coarse.lineage_id, old.state.lineage_id + 1);
    assert_eq!(coarse.predecessor_lineage_id, old.state.lineage_id);
    assert_eq!(coarse.physical.capacitor_stored_j, 25.);
    assert_eq!(
        e.completed.proofs[0].unwrap().previous_lineage_id,
        old.state.lineage_id
    );
    let C::Lower { error } = e.cause else {
        panic!("actual typed general lower failure")
    };
    assert_eq!(error.linear, lp);
    assert!(error.gauge.is_none() && error.canonical.is_none() && error.terminal_factor.is_none());
    let NativeMnaDrivenGeneralAcceptanceCauseV1::Direction {
        completed,
        sample,
        progress,
    } = error.cause
    else {
        panic!("actual midpoint direction")
    };
    assert!(completed.initial_evaluation.is_some() && completed.nonlinear.is_none());
    assert!(matches!(sample, NativeMnaDrivePwlReceiptV1::Interpolated(r)
        if r.descriptor.target_time_bits == 1f64.to_bits() && r.initialized_values == 1));
    assert!(
        progress.original_csc.is_some()
            && progress.negative_rhs.is_some()
            && progress.factor.is_some()
    );
    assert!(progress.solve.is_none() && progress.original_audit.is_none());
    let NativeMnaGeneralDirectionCauseV1::Solve(e) = progress.cause else {
        panic!("exact original-system audit")
    };
    assert_eq!(e.stage, NativeCscLuStageV1::AuditRows);
    assert_eq!(e.site.row, Some(0));
    let NativeCscLuCauseV1::Residual {
        evidence: NativeCscLuAuditEvidenceV1::Exact { lower, upper },
        tolerance_bits,
    } = e.cause
    else {
        panic!("actual exact residual interval")
    };
    assert_eq!(tolerance_bits, 0);
    assert_eq!(lower.row, 0);
    assert_eq!(upper.row, 0);
    assert_eq!(lower.numerator_mantissa, 1u64 << 52);
    assert_eq!(upper.numerator_mantissa, 1u64 << 52);
    assert_eq!(lower.denominator_mantissa, (1u64 << 52) + 1);
    assert_eq!(upper.denominator_mantissa, 1u64 << 52);
    assert_eq!(
        (lower.numerator_exponent, lower.denominator_exponent),
        (-102, -48)
    );
    assert_eq!(
        (upper.numerator_exponent, upper.denominator_exponent),
        (-102, -48)
    );
    assert_eq!(e.work.authorized, 3847);
    assert_eq!(live(c.snapshot().unwrap()), live(base));
    assert_eq!(event.descriptor(), old);
    // Coarse actually consumed lineage; refused midpoint did not.
    let (retry, _) = j
        .accept_native_mna_driven_general_be_v1(
            p.general_mut(),
            &st,
            event.values(),
            &right,
            &event,
            2.,
            lp,
            nl,
            &NO,
        )
        .unwrap();
    assert_eq!(
        retry.descriptor().state.lineage_id,
        old.state.lineage_id + 2
    );
    assert_eq!(retry.as_slice(), &[5., 5., 5., -4.]);
    drop(retry);
    assert_eq!(live(c.snapshot().unwrap()), live(base));
}

#[test]
fn n6b1_r_actual_event_right_dyadic_accepted_without_relaxation() {
    let l = lim();
    let (c, mut p) = create_native_mna_general_adaptive_be_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, st, pr, x, o, times);
    let (lp, nl) = policies();
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(p.general_mut(), &st, &x, &pr, 0., lp, nl, &NO)
        .unwrap();
    // I enters x. BE x_new=(2*x_prev/h+I)/(1+2/h).
    // Right program I=+3 at t0, 0 at midpoint, −3 at target:
    // Event x=9, iC=−6; midpoint x=6; coarse and fine x=3.
    let right_values = j.import_f64(&[3., -3., -3.], &NO).unwrap().0;
    let right = j
        .bind_native_mna_drive_program_v3(&st, &o, &times, &right_values, &NO)
        .unwrap()
        .0;
    assert_ne!(pr.descriptor(), right.descriptor());
    let (event, _) = j
        .accept_native_mna_driven_general_event_v1(
            p.general_mut(),
            &st,
            i.values(),
            &pr,
            &right,
            &i,
            lp,
            nl,
            &NO,
        )
        .unwrap();
    assert_eq!(event.as_slice(), &[9., 9., 9., -6.]);
    let base = c.snapshot().unwrap();
    let old = event.descriptor();
    let (out, r) = j
        .trial_native_mna_general_adaptive_be_v1(
            &mut p,
            &st,
            &right,
            &event,
            2.,
            lp,
            nl,
            tol(0.5),
            &NO,
        )
        .unwrap();
    let Out::Accepted {
        midpoint,
        final_state,
    } = out
    else {
        panic!("actual right continuation")
    };
    assert_eq!(midpoint.as_slice(), &[6., 6., 6., -6.]);
    assert_eq!(final_state.as_slice(), &[3., 3., 3., -6.]);
    assert_eq!(r.common.checked_coordinates, 4);
    assert_eq!(
        r.common.worst.unwrap().difference_upper_bits,
        0f64.to_bits()
    );
    assert_eq!(r.common.steps[0].unwrap().physical.capacitor_stored_j, 9.);
    assert_eq!(r.common.steps[1].unwrap().physical.capacitor_stored_j, 36.);
    assert_eq!(r.common.steps[2].unwrap().physical.capacitor_stored_j, 9.);
    assert_eq!(
        r.proofs[0].unwrap().previous_lineage_id,
        old.state.lineage_id
    );
    assert_eq!(
        r.proofs[1].unwrap().previous_lineage_id,
        old.state.lineage_id
    );
    assert_eq!(
        r.proofs[2].unwrap().previous_lineage_id,
        midpoint.descriptor().state.lineage_id
    );
    assert_eq!(
        r.common.steps[1].unwrap().sample_kind,
        NativeMnaAdaptiveBeSampleKindV1::Interpolated
    );
    assert_eq!(r.common.publication.unwrap().authorized, 64);
    drop((midpoint, final_state));
    assert_eq!(live(c.snapshot().unwrap()), live(base));
    assert_eq!(event.descriptor(), old);
}

#[inline(never)]
fn run_work_cap(cap: u128) -> (u128, Option<(St, u128)>) {
    let mut l = lim();
    l.work_credits = cap;
    let (c, mut p) = create_native_mna_general_adaptive_be_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, st, pr, x, o, times);
    let (lp, nl) = policies();
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(p.general_mut(), &st, &x, &pr, 0., lp, nl, &NO)
        .unwrap();
    let base = c.snapshot().unwrap();
    let old = i.descriptor();
    let result =
        j.trial_native_mna_general_adaptive_be_v1(&mut p, &st, &pr, &i, 2., lp, nl, tol(1.), &NO);
    let fail = match result {
        Ok((
            Out::Accepted {
                midpoint,
                final_state,
            },
            r,
        )) => {
            assert_eq!(r.common.publication.unwrap().authorized, 64);
            drop((midpoint, final_state));
            None
        }
        Ok(_) => panic!("expected admitted estimator"),
        Err(e) => {
            assert!(
                matches!(e.cause,C::Ledger{error} if error.code==ResourceLedgerCodeV1::WorkLimit)
            );
            assert_eq!(e.stage, St::Publish);
            assert!(e.completed.proofs.iter().all(Option::is_some));
            assert_eq!(e.completed.common.comparison.unwrap().authorized, 256);
            assert!(e.completed.common.publication.is_none());
            Some((e.stage, e.active_work.unwrap().authorized))
        }
    };
    let after = c.snapshot().unwrap();
    assert_eq!(live(after), live(base));
    assert_eq!(i.descriptor(), old);
    (after.work_spent, fail)
}
#[test]
fn n6b1_r_actual_publish_work_one_short_keeps_private_receipts() {
    let (used, none) = run_work_cap(lim().work_credits);
    assert_eq!(none, None);
    let (exact, none) = run_work_cap(used);
    assert_eq!(exact, used);
    assert_eq!(none, None);
    let (_, failed) = run_work_cap(used - 1);
    assert_eq!(failed, Some((St::Publish, 0)));
}
#[test]
fn n6b1_r_real_policy_fill_and_foreign_permit_no_false_pair() {
    let l = lim();
    let (c, mut p) = create_native_mna_general_adaptive_be_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, st, pr, x, o, times);
    let (lp, nl) = policies();
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(p.general_mut(), &st, &x, &pr, 0., lp, nl, &NO)
        .unwrap();
    let before = c.snapshot().unwrap();
    let old = i.descriptor();
    let (_foreign, mut q) = create_native_mna_general_adaptive_be_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let e = j
        .trial_native_mna_general_adaptive_be_v1(&mut q, &st, &pr, &i, 2., lp, nl, tol(1.), &NO)
        .unwrap_err();
    assert_eq!(e.stage, St::Entry);
    assert!(
        matches!(e.cause,C::Bind{error:NativeMnaDrivenAcceptanceErrorV1::Acceptance{error,..}} if error.cause==NativeMnaInitialAcceptanceCauseV1::WrongPermitContext)
    );
    assert_eq!(c.snapshot().unwrap().work_spent, before.work_spent);
    assert_eq!(live(c.snapshot().unwrap()), live(before));
    for n in 0..3 {
        let mut bad = lp;
        if n == 0 {
            bad.terminal.profile = NativeCscLuProfileV1::OrdinaryF64;
        }
        if n == 1 {
            bad.correction.fill_slots = 1;
        }
        if n == 2 {
            bad.terminal.fill_slots = 1;
        }
        let e = j
            .trial_native_mna_general_adaptive_be_v1(
                &mut p,
                &st,
                &pr,
                &i,
                2.,
                bad,
                nl,
                tol(1.),
                &NO,
            )
            .unwrap_err();
        assert_eq!(e.stage, St::Coarse);
        assert_eq!(e.completed.linear, bad);
        assert!(e.completed.common.steps.iter().all(Option::is_none));
        assert!(e.completed.proofs.iter().all(Option::is_none));
        assert!(e.active_work.is_none());
        assert_eq!(e.completed.common.preflight.unwrap().authorized, 64);
        let C::Lower { error } = e.cause else {
            panic!("real lower cause")
        };
        match (n, error.cause) {
            (0, NativeMnaDrivenGeneralAcceptanceCauseV1::Policy { error, .. }) => assert_eq!(
                error.code,
                NativeMnaGeneralPolicyCodeV1::TerminalMustCertified
            ),
            (1, NativeMnaDrivenGeneralAcceptanceCauseV1::Direction { progress, .. }) => {
                assert!(progress.original_csc.is_some() && progress.factor.is_none());
                assert!(matches!(
                    progress.cause,
                    NativeMnaGeneralDirectionCauseV1::Factor(_)
                ));
            }
            (
                2,
                NativeMnaDrivenGeneralAcceptanceCauseV1::Diagnostic {
                    cause: NativeMnaGeneralDiagnosticCauseV1::Factor(_),
                    ..
                },
            ) => {
                assert!(
                    error.gauge.is_some()
                        && error.canonical.is_some()
                        && error.terminal_factor.is_none()
                );
            }
            _ => panic!("actual policy/correction/terminal phases must remain distinct"),
        }
        assert_eq!(live(c.snapshot().unwrap()), live(before));
        assert_eq!(i.descriptor(), old);
    }
    let (out, r) = j
        .trial_native_mna_general_adaptive_be_v1(&mut p, &st, &pr, &i, 2., lp, nl, tol(1.), &NO)
        .unwrap();
    let Out::Accepted {
        midpoint,
        final_state,
    } = out
    else {
        panic!("real retry")
    };
    assert_eq!(r.common.steps[0].unwrap().lineage_id, 2);
    drop((midpoint, final_state));
    assert_eq!(live(c.snapshot().unwrap()), live(before));
}
