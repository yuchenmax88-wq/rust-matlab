//! Independent public direct physical-refinement regressions.
//! Parent strict playback refusal and exact mathematical references were
//! frozen before implementation; no test-only hooks or alternative solver.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
// Exact actual synthetic public prefix from storage-refusal.ndjson,
// SHA256 0ba4dbe96cf8147bfaded095747e112eccb6b7420da13d4803d43624190dccd7.
// These are genuinely accepted histories, not inputs supplied to the solver.
const PREFIX: [[u64; 2]; 8] = [
    [0x0000000000000000, 0x0000000000000000],
    [0x3fffffffffffffff, 0x4000000000000000],
    [0xbfeffffffffffffa, 0xc008000000000000],
    [0x4008000000000000, 0x4010000000000001],
    [0xc000000000000000, 0xc013ffffffffffff],
    [0x4008000000000000, 0x4014000000000001],
    [0xc000000000000000, 0xc013ffffffffffff],
    [0x3feffffffffffffc, 0x4007fffffffffffe],
];
const RC: &[u64] = &[
    0,
    0,
    1,
    u64::MAX,
    u64::MAX,
    4,
    0,
    1,
    u64::MAX,
    u64::MAX,
    2,
    1,
    0,
    u64::MAX,
    u64::MAX,
];
fn caps() -> ResourceLimitsV1 {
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
        owners: 96,
        reservations: 48,
        pins: 128,
        metadata_bytes: 1_000_000,
    }
}
fn gmres() -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: 2,
        max_iterations: 128,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn policy(max: u64) -> NativeMnaNonlinearPolicyV1 {
    NativeMnaNonlinearPolicyV1 {
        direction_profile: NativeMnaDirectionProfileV1::ExactOriginalDefectRefinement,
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
        max_accepted_iterations: max,
        max_backtracks_per_direction: 4,
    }
}
fn bits(x: &[f64]) -> Vec<u64> {
    x.iter().map(|v| v.to_bits()).collect()
}
fn close(actual: f64, expected: f64) {
    assert!(actual.is_finite());
    assert!(
        (actual - expected).abs() <= 64. * f64::EPSILON * expected.abs(),
        "actual={actual:e}, expected={expected:e}"
    )
}
macro_rules! model {
    ($j:ident,$v0:expr,$times:expr,$amps:expr,$st:ident,$program:ident) => {
        let records = $j.import_u64(RC, &NO).unwrap().0;
        let params = $j.import_f64(&[1., 1., $v0, 99.], &NO).unwrap().0;
        let source = $j
            .bind_native_mna_source_v1(1, &records, &params, &NO)
            .unwrap();
        let $st = $j.compile_native_mna_structure_v1(&source, &NO).unwrap();
        let ord = $j.import_u64(&[2], &NO).unwrap().0;
        let knots = $j.import_f64($times, &NO).unwrap().0;
        let drives = $j.import_f64($amps, &NO).unwrap().0;
        let ($program, _) = $j
            .bind_native_mna_drive_program_v1(&$st, &ord, &knots, &drives, &NO)
            .unwrap();
    };
}
fn storage_failure(error: &NativeMnaDrivenAcceptanceErrorV1) -> &NativeMnaPhysicalAuditErrorV1 {
    let NativeMnaDrivenAcceptanceErrorV1::Acceptance {
        error,
        sample: Some(_),
    } = error
    else {
        panic!("wrong lower error {error:?}")
    };
    assert_eq!(error.stage, NativeMnaInitialAcceptanceStageV1::Physical);
    let NativeMnaInitialAcceptanceCauseV1::Physical(p) = &error.cause else {
        panic!("wrong cause {error:?}")
    };
    assert!(matches!(
        &p.cause,
        NativeMnaPhysicalAuditCauseV1::Physics {
            code: NativeRlcPhysicsCodeV1::StorageLaw,
            ..
        }
    ));
    p
}
fn witness(e: &NativeMnaPhysicalRefinementEvidenceV1, p: &NativeMnaPhysicalAuditErrorV1) {
    let w = e.witness;
    assert_eq!((w.record, w.branch_row), (1, 1));
    assert_eq!(p.index, Some(1));
    let defect = f64::from_bits(w.defect_upper_bits);
    let scale = f64::from_bits(w.local_scale_bits);
    let threshold = f64::from_bits(w.threshold_bits);
    assert!(defect.is_finite() && scale.is_finite() && scale > 0. && defect > threshold);
    assert_eq!(threshold.to_bits(), (64. * f64::EPSILON * scale).to_bits());
    let lo = f64::from_bits(w.signed_lower_bits);
    let hi = f64::from_bits(w.signed_upper_bits);
    assert!(lo <= hi && defect >= lo.abs().max(hi.abs()));
    let first = e.first_audit;
    assert_eq!(
        (
            first.stage,
            first.index,
            first.lengths,
            first.requested_bytes,
            first.actual_capacity_bytes,
            first.work
        ),
        (
            p.stage,
            p.index,
            p.lengths,
            p.requested_bytes,
            p.actual_capacity_bytes,
            p.work
        )
    );
    let work = e.eligibility_work.expect("actual eligibility work");
    assert_eq!((work.authorized, work.actions, work.barriers), (64, 1, 1));
}
fn success_evidence(
    e: &NativeMnaPhysicalRefinementEvidenceV1,
    a: &NativeMnaTransientAcceptanceReceiptV1,
) {
    assert!(e.repair_direction_issued);
    assert_eq!(e.decision_within, Some(true));
    assert_eq!(e.decision_strict_descent, Some(true));
    let decision = e.decision.unwrap();
    assert_eq!(
        decision.outcome,
        NativeMnaNonlinearDecisionOutcomeV1::WithinRepresentedTolerance
    );
    assert_eq!(a.nonlinear.final_decision, Some(decision));
    assert_eq!(
        e.final_candidate_descriptor,
        Some(a.nonlinear.final_eval_descriptor)
    );
    assert_eq!(a.nonlinear.final_eval_descriptor, a.physical.descriptor);
    assert_eq!(a.nonlinear.final_x_owner_id, a.state.x_owner_id);
    assert_ne!(e.first_descriptor.x_owner_id, a.state.x_owner_id);
    let f = e.first_counts;
    let c = a.nonlinear.counts;
    assert_eq!(c.directions_issued, f.directions_issued + 1);
    assert_eq!(c.directions_completed, f.directions_completed + 1);
    assert_eq!(c.trials_issued, f.trials_issued + 1);
    assert_eq!(c.trials_completed, f.trials_completed + 1);
    assert_eq!(c.accepted_iterations, f.accepted_iterations + 1);
    assert_eq!(c.rejected_trials, f.rejected_trials);
    let work = e.eligibility_work.unwrap();
    assert_eq!(work.authorized, 64);
    assert_eq!(work.actions, 1);
    assert_eq!(work.barriers, 1);
    let p = a.physical.physical;
    for value in [
        p.max_kcl_relative,
        p.max_storage_relative,
        p.max_voltage_source_relative,
    ] {
        assert!(value <= 64. * f64::EPSILON);
    }
}
fn lineage(
    a: &NativeMnaDrivenAcceptedStateV1,
    old: &NativeMnaDrivenAcceptedStateV1,
    r: &NativeMnaDrivenAcceptanceReceiptV1,
    target: f64,
) {
    assert_eq!(a.descriptor().state, r.acceptance.state);
    assert_eq!(a.descriptor().program, old.descriptor().program);
    assert_eq!(
        a.descriptor().state.lineage_id,
        old.descriptor().state.lineage_id + 1
    );
    assert_eq!(
        a.descriptor().state.predecessor_lineage_id,
        Some(old.descriptor().state.lineage_id)
    );
    assert_eq!(
        a.descriptor().state.step_index,
        old.descriptor().state.step_index + 1
    );
    assert_eq!(a.descriptor().state.time_bits, target.to_bits());
    assert_eq!(a.values().owner_id(), a.descriptor().state.x_owner_id);
}
#[test]
fn real_public_rc_t8_strict_prefix_cap_then_one_repair() {
    let (ctx, mut permit, repair) = create_native_mna_driven_physical_refinement_context_v1(
        ResourceRequestV1::ExplicitV1(caps()),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(caps(), &NO).unwrap();
    let times = (0..18).map(|k| k as f64).collect::<Vec<_>>();
    model!(
        j,
        0.,
        &times,
        &[
            0., 4., -4., 7., -7., 8., -7., 4., 1., -9., 12., -12., 12., -4., 10., -15., 9., -2.
        ],
        st,
        p
    );
    let guess = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let (mut previous, ir) = j
        .accept_native_mna_driven_initial_v1(
            &mut permit,
            &st,
            &guess,
            &p,
            0.,
            gmres(),
            policy(8),
            &NO,
        )
        .unwrap();
    assert_eq!(bits(previous.as_slice()), PREFIX[0]);
    assert_eq!(ir.acceptance.state.lineage_id, 1);
    drop(guess);
    for (k, expected) in PREFIX.iter().enumerate().skip(1) {
        let (next, r) = j
            .accept_native_mna_driven_be_v1(
                &mut permit,
                &st,
                previous.values(),
                &p,
                &previous,
                k as f64,
                gmres(),
                policy(8),
                &NO,
            )
            .unwrap();
        assert_eq!(bits(next.as_slice()), *expected);
        lineage(&next, &previous, &r, k as f64);
        previous = next;
    }
    let old = previous.descriptor();
    let strict = j
        .accept_native_mna_driven_be_v1(
            &mut permit,
            &st,
            previous.values(),
            &p,
            &previous,
            8.,
            gmres(),
            policy(8),
            &NO,
        )
        .unwrap_err();
    let first = storage_failure(&strict);
    assert_eq!(previous.descriptor(), old);
    assert_eq!(bits(previous.as_slice()), PREFIX[7]);
    let cap = j
        .accept_native_mna_driven_be_with_physical_refinement_v1(
            &mut permit,
            &repair,
            &st,
            previous.values(),
            &p,
            &previous,
            8.,
            gmres(),
            policy(1),
            &NO,
        )
        .unwrap_err();
    assert_eq!(
        cap.refusal,
        NativeMnaPhysicalRefinementRefusalV1::IterationLimit
    );
    assert!(cap.first_failure.is_none());
    let NativeMnaPhysicalRefinementCauseV1::Lower { error } = &cap.cause else {
        panic!("wrong cap envelope {cap:?}")
    };
    let w = cap.refinement.unwrap();
    witness(&w, storage_failure(error));
    assert!(!w.repair_direction_issued);
    assert!(w.decision.is_none() && w.final_candidate_descriptor.is_none());
    assert_eq!(w.first_counts.accepted_iterations, 1);
    assert_eq!(previous.descriptor(), old);
    let hard = j
        .accept_native_mna_driven_be_with_physical_refinement_v1(
            &mut permit,
            &repair,
            &st,
            previous.values(),
            &p,
            &previous,
            18.,
            gmres(),
            policy(8),
            &NO,
        )
        .unwrap_err();
    assert_eq!(hard.refusal, NativeMnaPhysicalRefinementRefusalV1::Lower);
    assert!(hard.refinement.is_none() && hard.first_failure.is_none());
    let NativeMnaPhysicalRefinementCauseV1::Lower { error } = hard.cause else {
        panic!("hard error cause")
    };
    assert_eq!(error.stage(), NativeMnaDrivenAcceptanceStageV1::Sample);
    let (next, r) = j
        .accept_native_mna_driven_be_with_physical_refinement_v1(
            &mut permit,
            &repair,
            &st,
            previous.values(),
            &p,
            &previous,
            8.,
            gmres(),
            policy(8),
            &NO,
        )
        .unwrap();
    let e = r.refinement.unwrap();
    witness(&e, first);
    success_evidence(&e, &r.acceptance.acceptance);
    lineage(&next, &previous, &r.acceptance, 8.);
    let d = f64::from_bits(0x3cb0000000000000);
    let v = 1. - d;
    close(next.as_slice()[0], v);
    close(next.as_slice()[1], d);
    close(
        next.as_slice()[1],
        next.as_slice()[0] - previous.as_slice()[0],
    );
    assert_eq!(
        r.acceptance.acceptance.physical.history_owner_ids,
        [Some(old.state.x_owner_id), None]
    );
    let phy = r.acceptance.acceptance.physical.physical;
    close(phy.source_delivered_w, v);
    close(phy.resistor_absorbed_w, v * v);
    close(phy.capacitor_absorbed_w, v * d);
    close(phy.capacitor_stored_j, v * v / 2.);
    let NativeRlcIntervalEnergyV1::BackwardEuler(be) = phy.energy.unwrap() else {
        panic!("BE energy")
    };
    close(be.capacitor_change_j, f64::from_bits(0x3caffffffffffffd));
    close(be.capacitor_be_damping_j, d * d / 2.);
    assert!(be.max_storage_energy_defect_j <= be.energy_allowance_j);
    assert_eq!(previous.descriptor(), old);
    assert_eq!(bits(previous.as_slice()), PREFIX[7]);
}
#[test]
fn signed_be_initial_within_repair_then_first_pass_no_extra() {
    let (ctx, mut permit, repair) = create_native_mna_driven_physical_refinement_context_v1(
        ResourceRequestV1::ExplicitV1(caps()),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(caps(), &NO).unwrap();
    let d = f64::from_bits(0x3cb0000000000000);
    let old = -(1. - 2. * d);
    let v = -(1. - d);
    model!(j, old, &[0., 1., 2.], &[old, -1., 2. * v - old], st, p);
    let x = j.import_f64(&[old, 0.], &NO).unwrap().0;
    let (prev, _) = j
        .accept_native_mna_driven_initial_v1(&mut permit, &st, &x, &p, 0., gmres(), policy(8), &NO)
        .unwrap();
    let bad = j.import_f64(&[v, -2. * d], &NO).unwrap().0;
    let (next, r) = j
        .accept_native_mna_driven_be_with_physical_refinement_v1(
            &mut permit,
            &repair,
            &st,
            &bad,
            &p,
            &prev,
            1.,
            gmres(),
            policy(8),
            &NO,
        )
        .unwrap();
    let e = r.refinement.unwrap();
    assert_eq!(e.first_counts, NativeMnaNonlinearCountsV1::default());
    success_evidence(&e, &r.acceptance.acceptance);
    lineage(&next, &prev, &r.acceptance, 1.);
    close(next.as_slice()[0], v);
    close(next.as_slice()[1], -d);
    close(next.as_slice()[1], next.as_slice()[0] - prev.as_slice()[0]);
    // Independent exact solution at the same target; explicit user guess, not hidden prediction.
    // Reuse the genuine initial lineage for an alternate first-pass branch, instead of
    // changing the state or providing an unauthenticated history.
    let exact = j.import_f64(&[v, -d], &NO).unwrap().0;
    let (plain, receipt) = j
        .accept_native_mna_driven_be_with_physical_refinement_v1(
            &mut permit,
            &repair,
            &st,
            &exact,
            &p,
            &prev,
            1.,
            gmres(),
            policy(8),
            &NO,
        )
        .unwrap();
    assert!(receipt.refinement.is_none());
    assert_eq!(
        receipt.acceptance.acceptance.nonlinear.counts,
        NativeMnaNonlinearCountsV1::default()
    );
    assert_eq!(plain.values().owner_id(), exact.owner_id());
    assert_eq!(
        plain.descriptor().state.predecessor_lineage_id,
        Some(prev.descriptor().state.lineage_id)
    );
    assert_eq!(
        plain.descriptor().state.lineage_id,
        next.descriptor().state.lineage_id + 1
    );
}
#[test]
fn fixed_bdf2_nonzero_small_rate_real_two_histories() {
    let (ctx, mut permit, repair) = create_native_mna_driven_physical_refinement_context_v1(
        ResourceRequestV1::ExplicitV1(caps()),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(caps(), &NO).unwrap();
    let d = f64::from_bits(0x3cc0000000000000);
    let o2 = 1. - 4. * d;
    let old = 1. - d;
    let v = 1. + d;
    let i = 1.5 * d;
    let drive = v + i;
    model!(j, o2, &[0., 1., 2.], &[o2, old + 3. * d, drive], st, p);
    let x = j.import_f64(&[o2, 0.], &NO).unwrap().0;
    let (older, _) = j
        .accept_native_mna_driven_initial_v1(&mut permit, &st, &x, &p, 0., gmres(), policy(8), &NO)
        .unwrap();
    let x1 = j.import_f64(&[old, 3. * d], &NO).unwrap().0;
    let (prev, br) = j
        .accept_native_mna_driven_be_v1(
            &mut permit,
            &st,
            &x1,
            &p,
            &older,
            1.,
            gmres(),
            policy(8),
            &NO,
        )
        .unwrap();
    lineage(&prev, &older, &br, 1.);
    let bad = j.import_f64(&[v, i + d], &NO).unwrap().0;
    let strict = j
        .accept_native_mna_driven_bdf2_v1(
            &mut permit,
            &st,
            &bad,
            &p,
            &prev,
            &older,
            2.,
            gmres(),
            policy(8),
            &NO,
        )
        .unwrap_err();
    let first = storage_failure(&strict);
    let (new, r) = j
        .accept_native_mna_driven_bdf2_with_physical_refinement_v1(
            &mut permit,
            &repair,
            &st,
            &bad,
            &p,
            &prev,
            &older,
            2.,
            gmres(),
            policy(8),
            &NO,
        )
        .unwrap();
    let e = r.refinement.unwrap();
    witness(&e, first);
    success_evidence(&e, &r.acceptance.acceptance.acceptance);
    assert_eq!(e.first_counts, NativeMnaNonlinearCountsV1::default());
    lineage(&new, &prev, &r.acceptance.acceptance, 2.);
    assert_eq!(
        (
            r.acceptance.previous_lineage_id,
            r.acceptance.older_lineage_id
        ),
        (
            prev.descriptor().state.lineage_id,
            older.descriptor().state.lineage_id
        )
    );
    close(new.as_slice()[0], v);
    close(new.as_slice()[1], i);
    let law = 1.5 * (new.as_slice()[0] - prev.as_slice()[0])
        - 0.5 * (prev.as_slice()[0] - older.as_slice()[0]);
    close(new.as_slice()[1], law);
    let a = r.acceptance.acceptance.acceptance;
    assert_eq!(
        a.physical.history_owner_ids,
        [
            Some(prev.values().owner_id()),
            Some(older.values().owner_id())
        ]
    );
    let NativeRlcIntervalEnergyV1::Bdf2(b) = a.physical.physical.energy.unwrap() else {
        panic!("BDF2 energy")
    };
    let expect_delta = (v - old) * (v + old) / 2.;
    close(b.capacitor_change_j, expect_delta);
    close(b.capacitor_discrete_defect_j, v * i - expect_delta);
    assert!(b.max_storage_energy_defect_j <= b.energy_allowance_j);
    assert!(b.max_g_identity_defect_j.is_finite());
}
#[test]
fn variable_bdf2_exact_zero_center_keeps_actual_refusal() {
    let (ctx, mut permit, repair) = create_native_mna_driven_physical_refinement_context_v1(
        ResourceRequestV1::ExplicitV1(caps()),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(caps(), &NO).unwrap();
    let d = f64::from_bits(0x3cc0000000000000);
    let o2 = 1. - 27. * d;
    let old = 1. - 3. * d;
    model!(j, o2, &[0., 1., 1.5], &[o2, old + 24. * d, 1.], st, p);
    let x = j.import_f64(&[o2, 0.], &NO).unwrap().0;
    let (older, _) = j
        .accept_native_mna_driven_initial_v1(&mut permit, &st, &x, &p, 0., gmres(), policy(8), &NO)
        .unwrap();
    let x1 = j.import_f64(&[old, 24. * d], &NO).unwrap().0;
    let (prev, _) = j
        .accept_native_mna_driven_be_v1(
            &mut permit,
            &st,
            &x1,
            &p,
            &older,
            1.,
            gmres(),
            policy(8),
            &NO,
        )
        .unwrap();
    let bad = j.import_f64(&[1., 0.], &NO).unwrap().0;
    let before = (older.descriptor(), prev.descriptor());
    let strict = j
        .accept_native_mna_driven_bdf2_v1(
            &mut permit,
            &st,
            &bad,
            &p,
            &prev,
            &older,
            1.5,
            gmres(),
            policy(8),
            &NO,
        )
        .unwrap_err();
    let first = storage_failure(&strict);
    let e = j
        .accept_native_mna_driven_bdf2_with_physical_refinement_v1(
            &mut permit,
            &repair,
            &st,
            &bad,
            &p,
            &prev,
            &older,
            1.5,
            gmres(),
            policy(8),
            &NO,
        )
        .unwrap_err();
    assert_eq!(
        e.refusal,
        NativeMnaPhysicalRefinementRefusalV1::ZeroResidualCenter
    );
    assert!(e.first_failure.is_none());
    let r = e.refinement.unwrap();
    witness(&r, first);
    assert_eq!(r.first_counts, NativeMnaNonlinearCountsV1::default());
    assert!(!r.repair_direction_issued);
    assert!(r.decision.is_none() && r.final_candidate_descriptor.is_none());
    assert_eq!((older.descriptor(), prev.descriptor()), before);
}
