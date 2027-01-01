//! Independent N6a3 driven general native MNA acceptance numerical preregistration.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type GReceipt = NativeMnaDrivenGeneralAcceptanceReceiptV1;
type Cause = NativeMnaDrivenGeneralAcceptanceCauseV1;
type D = NativeMnaGeneralDiagnosticCauseV1;
type P = NativeMnaGeneralPolicyCodeV1;
type F = NativeCscLuFailureCodeV1;
type FC = NativeCscLuCauseV1;
type Method = NativeMnaEvaluationMethodV1;
type Disp = NativeMnaInitialAcceptanceDispositionV1;
fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 768 << 20,
        work_credits: 8_000_000_000,
        payload_bytes: 128 << 20,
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
fn context() -> (ResourceContextV1, NativeMnaDrivenGeneralPermitV1) {
    create_native_mna_driven_general_context_v1(
        ResourceRequestV1::ExplicitV1(limits()),
        slots(),
        &NO,
    )
    .unwrap()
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
        direction_profile: NativeMnaDirectionProfileV1::Unprojected,
        tolerance: NativeMnaCorrectionToleranceV1 {
            absolute_a: 1e-12,
            absolute_v: 1e-12,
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
fn linear(cap: u64) -> NativeMnaGeneralLinearPolicyV1 {
    let correction = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::OrdinaryF64,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: cap,
    };
    NativeMnaGeneralLinearPolicyV1 {
        correction,
        solve: NativeCscLuSolvePolicyV1 {
            audit: NativeCscLuAuditV1::ExactComponentwise,
            relative_tolerance_bits: 0,
        },
        terminal: NativeCscLuPolicyV1 {
            profile: NativeCscLuProfileV1::CertifiedPivots,
            ..correction
        },
    }
}
fn refused(b: ResourceContextSnapshotV1, a: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations,
            a.pending_bytes,
            a.committed_bytes,
            a.payload_spent
        ),
        (
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.pending_bytes,
            b.committed_bytes,
            b.payload_spent
        )
    );
}
fn physical(r: &GReceipt, expected: [f64; 6]) {
    let p = r.acceptance.acceptance.physical.physical;
    assert_eq!(
        [
            p.source_delivered_w,
            p.resistor_absorbed_w,
            p.capacitor_absorbed_w,
            p.inductor_absorbed_w,
            p.capacitor_stored_j,
            p.inductor_stored_j
        ],
        expected
    );
    assert_eq!(p.max_kcl_a, 0.);
    assert_eq!(p.power_balance_w, 0.);
    assert!(
        p.max_kcl_relative <= 64. * f64::EPSILON
            && p.max_storage_relative <= 64. * f64::EPSILON
            && p.max_voltage_source_relative <= 64. * f64::EPSILON
    );
}
fn csc_actual(c: NativeMnaOpenCanonicalReceiptV1, e: NativeMnaEvaluationDescriptorV1) {
    assert_eq!(
        c.matrix.shape,
        CscShapeV1 {
            rows: e.source.unknowns,
            cols: e.source.unknowns
        }
    );
    assert_eq!(c.matrix.nnz, e.numeric_nnz);
    assert_eq!(
        [c.matrix.ptr_owner, c.matrix.row_owner],
        e.numeric_coordinate_owner_ids
    );
    assert_eq!(c.matrix.value_owner, e.output_owner_ids[2]);
}
#[allow(clippy::too_many_arguments)]
fn identity(
    r: &GReceipt,
    s: &NativeMnaDrivenAcceptedStateV1<'_>,
    g: &PinnedF64V1<'_>,
    method: Method,
    t: f64,
    h: Option<f64>,
    previous: Option<&NativeMnaDrivenAcceptedStateV1<'_>>,
    older: Option<&NativeMnaDrivenAcceptedStateV1<'_>>,
    lineage: u64,
    corrected: bool,
    nnz: u64,
    fill: u64,
    lp: NativeMnaGeneralLinearPolicyV1,
) {
    let a = &r.acceptance.acceptance;
    let e = a.nonlinear.final_eval_descriptor;
    let d = s.descriptor().state;
    let n = d.source.unknowns;
    assert_eq!(s.descriptor().program, r.acceptance.program);
    assert_eq!(r.linear, lp);
    assert_eq!(a.state, d);
    assert_eq!(d.method, method);
    assert_eq!(d.time_bits, t.to_bits());
    assert_eq!(d.h_bits, h.map(f64::to_bits));
    assert_eq!(d.lineage_id, lineage);
    assert_eq!(
        r.previous_lineage_id,
        previous.map(|v| v.descriptor().state.lineage_id)
    );
    assert_eq!(
        r.older_lineage_id,
        older.map(|v| v.descriptor().state.lineage_id)
    );
    assert_eq!(d.predecessor_lineage_id, r.previous_lineage_id);
    let hist = [
        previous.map(|v| v.values().owner_id()),
        older.map(|v| v.values().owner_id()),
    ];
    assert_eq!(e.history_owner_ids, hist);
    assert_eq!(a.physical.history_owner_ids, hist);
    assert_eq!(e.source, d.source);
    assert_eq!(e.structure_owner_ids, d.structure_owner_ids);
    assert_eq!(e.x_owner_id, s.values().owner_id());
    assert_eq!(a.nonlinear.initial_x_owner_id, g.owner_id());
    assert_eq!(a.nonlinear.final_x_owner_id, d.x_owner_id);
    assert_eq!(a.initial_evaluation.descriptor.x_owner_id, g.owner_id());
    assert_eq!(a.physical.descriptor, e);
    assert_eq!(r.gauge.descriptor, e);
    assert!(matches!(
        r.gauge.outcome,
        NativeMnaVoltageGaugeOutcomeV1::Referenced { .. }
    ));
    assert_eq!(e.numeric_nnz, nnz);
    csc_actual(r.canonical, e);
    let f = r.terminal_factor;
    assert_eq!(f.descriptor.source, r.canonical.matrix);
    assert_eq!(f.descriptor.policy, lp.terminal);
    assert_eq!(
        f.descriptor.rank,
        NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots: n }
    );
    assert_eq!(f.descriptor.fill_insertions, fill);
    assert_eq!(f.descriptor.placements, nnz + fill);
    assert_eq!(f.progress.pivots, n);
    assert_eq!(a.time_validation.authorized, 64);
    assert_eq!(a.publication.authorized, 64);
    assert_eq!(a.nonlinear.last_completed_projection, None);
    assert_eq!(a.nonlinear.last_completed_defect_refinement, None);
    let w = a.nonlinear.work;
    assert_eq!((w.normalization, w.normalized_csc), (0, 0));
    assert_eq!(
        w.solver,
        r.directions.factor_prepaid + r.directions.solve_prepaid
    );
    if corrected {
        assert_eq!(a.disposition, Disp::MovedCorrected);
        assert_ne!(s.values().owner_id(), g.owner_id());
        let c = a.nonlinear.counts;
        assert_eq!(
            (
                c.directions_issued,
                c.directions_completed,
                c.trials_issued,
                c.trials_completed,
                c.accepted_iterations,
                c.rejected_trials
            ),
            (1, 1, 1, 1, 1, 0)
        );
        let q = r
            .directions
            .last_completed
            .expect("actual corrected direction");
        assert_eq!(q.input, a.initial_evaluation.descriptor);
        csc_actual(q.original_csc, q.input);
        assert_eq!(q.factor.descriptor.source, q.original_csc.matrix);
        assert_eq!(q.factor.descriptor.policy, lp.correction);
        assert_eq!(q.factor.descriptor.fill_insertions, fill);
        assert_eq!(
            q.factor.descriptor.rank,
            match lp.correction.profile {
                NativeCscLuProfileV1::OrdinaryF64 =>
                    NativeCscLuRankEvidenceV1::NumericalOnly { pivots: n },
                NativeCscLuProfileV1::CertifiedPivots =>
                    NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots: n },
            }
        );
        assert_eq!(q.solve.factor, q.factor.descriptor);
        assert_eq!(q.solve.rhs_owner_id, q.negative_rhs.owner);
        assert_eq!(q.solve.policy, lp.solve);
        assert_eq!(q.original_audit.checked_rows, n);
        assert_eq!(q.solve.progress.audited_rows, n);
        assert_ne!(
            q.original_csc.matrix.value_owner,
            r.canonical.matrix.value_owner
        );
        assert_ne!(q.solve.output_owner_id, d.x_owner_id);
        assert!(
            q.factor
                .descriptor
                .factor_owner_ids
                .iter()
                .all(|id| !f.descriptor.factor_owner_ids.contains(id))
        );
        assert_eq!(r.directions.factor_prepaid, q.factor.work.prepaid);
        assert_eq!(r.directions.solve_prepaid, q.solve.work.prepaid);
        assert_eq!(w.original_audit, q.original_audit.work.prepaid);
        match q.solve.audit {
            NativeCscLuAuditEvidenceV1::Exact { lower, upper } => {
                assert_eq!((lower.numerator_mantissa, upper.numerator_mantissa), (0, 0));
            }
            _ => panic!("actual exact original audit"),
        }
    } else {
        assert_eq!(a.disposition, Disp::RepinnedAdequate);
        assert_eq!(s.values().owner_id(), g.owner_id());
        assert_eq!(a.nonlinear.counts.directions_issued, 0);
        assert_eq!(a.nonlinear.counts.accepted_iterations, 0);
        assert_eq!(r.directions.last_completed, None);
        assert_eq!(
            (r.directions.factor_prepaid, r.directions.solve_prepaid),
            (0, 0)
        );
    }
}
fn controls(tags: &mut Vec<u64>, par: &mut Vec<f64>, tag: [u64; 5], value: f64) {
    tags.extend(tag);
    par.push(value);
}
fn sample(
    q: NativeMnaDrivePwlReceiptV1,
    p: &NativeMnaDriveProgramV1<'_, '_>,
    t: f64,
    bracket: (u64, u64),
    s: &NativeMnaDrivenAcceptedStateV1<'_>,
) {
    let d = p.descriptor();
    let count = d.source_count;
    match q {
        NativeMnaDrivePwlReceiptV1::Exact(r) => {
            assert_eq!(bracket.0, bracket.1);
            assert_eq!(r.descriptor.program, d);
            assert_eq!(r.descriptor.target_time_bits, t.to_bits());
            assert_eq!(r.descriptor.knot_index, bracket.0);
            assert_eq!(r.descriptor.row_start, bracket.0 * count);
            assert_eq!(r.descriptor.row_len, count);
        }
        NativeMnaDrivePwlReceiptV1::Interpolated(r) => {
            assert_ne!(bracket.0, bracket.1);
            assert_eq!(r.descriptor.program, d);
            assert_eq!(r.descriptor.target_time_bits, t.to_bits());
            assert_eq!(
                (r.descriptor.lower_knot_index, r.descriptor.upper_knot_index),
                bracket
            );
            assert_eq!(r.descriptor.lower_row_start, bracket.0 * count);
            assert_eq!(r.descriptor.upper_row_start, bracket.1 * count);
            assert_eq!(r.descriptor.value_count, count);
            assert_eq!(r.initialized_values, count);
            assert!(!d.drive_owner_ids.contains(&r.descriptor.output_owner_id));
            assert_ne!(r.descriptor.output_owner_id, s.values().owner_id());
        }
    }
}
fn pair_deck(n: u64, diag: [f64; 2], off: [f64; 2]) -> (Vec<u64>, Vec<f64>, Vec<u64>, Vec<f64>) {
    let mut tags = Vec::new();
    let mut p = Vec::new();
    let mut ord = Vec::new();
    let mut right = Vec::new();
    for r in (0..n).step_by(2) {
        for (index, g) in [(r, diag[0]), (r + 1, diag[1])] {
            controls(&mut tags, &mut p, [10, index, n, X, X], g);
        }
        controls(&mut tags, &mut p, [3, r, n, r + 1, n], off[0]);
        controls(&mut tags, &mut p, [3, r + 1, n, r, n], off[1]);
        if r + 2 < n {
            controls(&mut tags, &mut p, [3, r, n, r + 2, n], 0.25);
        }
        ord.push(p.len() as u64);
        controls(&mut tags, &mut p, [2, n, r, X, X], 0.);
        right.push(2. * (diag[0] + off[0] + if r + 2 < n { 0.25 } else { 0. }));
        ord.push(p.len() as u64);
        controls(&mut tags, &mut p, [2, n, r + 1, X, X], 0.);
        right.push(2. * (diag[1] + off[1]));
    }
    ord.push(p.len() as u64);
    controls(&mut tags, &mut p, [10, 0, n, X, X], 1.);
    right.push(-0.);
    let mut table = vec![0.; ord.len()];
    *table.last_mut().unwrap() = -0.;
    table.extend(right);
    (tags, p, ord, table)
}
#[test]
fn real_driven_rc_non_wcdd_be_and_interpolated_bdf2() {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let t = j
        .import_u64(
            &[10, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X, 10, 0, 1, X, X],
            &NO,
        )
        .unwrap()
        .0;
    let p = j.import_f64(&[1., 1., 1., 1., 1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[3], &NO).unwrap().0;
    let ts = j.import_f64(&[0., 1., 2., 4.], &NO).unwrap().0;
    let v = j.import_f64(&[-0.; 4], &NO).unwrap().0;
    let pr = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &v, &NO)
        .unwrap()
        .0;
    let good = j.import_f64(&[1., 0.], &NO).unwrap().0;
    let zero = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let lp = linear(4);
    let (i, r) = j
        .accept_native_mna_driven_general_initial_v1(
            &mut permit,
            &s,
            &good,
            &pr,
            0.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &i,
        &good,
        Method::Initial,
        0.,
        None,
        None,
        None,
        1,
        false,
        3,
        1,
        lp,
    );
    sample(r.acceptance.sample, &pr, 0., (0, 0), &i);
    physical(&r, [1., 1., 0., 0., 0.5, 0.]);
    assert_eq!(r.gauge.open_devices, 1);
    let (b, r) = j
        .accept_native_mna_driven_general_be_v1(
            &mut permit,
            &s,
            &zero,
            &pr,
            &i,
            1.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &b,
        &zero,
        Method::BackwardEuler,
        1.,
        Some(1.),
        Some(&i),
        None,
        2,
        true,
        4,
        0,
        lp,
    );
    sample(r.acceptance.sample, &pr, 1., (1, 1), &b);
    physical(&r, [1., 1., 0., 0., 0.5, 0.]);
    let (b2, r) = j
        .accept_native_mna_driven_general_be_v1(
            &mut permit,
            &s,
            &zero,
            &pr,
            &b,
            2.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &b2,
        &zero,
        Method::BackwardEuler,
        2.,
        Some(1.),
        Some(&b),
        None,
        3,
        true,
        4,
        0,
        lp,
    );
    sample(r.acceptance.sample, &pr, 2., (2, 2), &b2);
    let before = c.snapshot().unwrap();
    let e = j
        .accept_native_mna_driven_general_bdf2_v1(
            &mut permit,
            &s,
            &zero,
            &pr,
            &b2,
            &b2,
            3.,
            lp,
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    assert!(matches!(
        e.cause,
        Cause::Lower(NativeMnaDrivenAcceptanceErrorV1::Acceptance { sample: None, .. })
    ));
    refused(before, c.snapshot().unwrap());
    let (z, r) = j
        .accept_native_mna_driven_general_bdf2_v1(
            &mut permit,
            &s,
            &zero,
            &pr,
            &b2,
            &b,
            3.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &z,
        &zero,
        Method::Bdf2,
        3.,
        Some(1.),
        Some(&b2),
        Some(&b),
        4,
        true,
        4,
        0,
        lp,
    );
    sample(r.acceptance.sample, &pr, 3., (2, 3), &z);
    physical(&r, [1., 1., 0., 0., 0.5, 0.]);
    assert_eq!(r.gauge.open_devices, 1);
    for q in [&i, &b, &b2, &z] {
        assert_eq!(q.as_slice(), [1., 0.]);
    }
    assert!(
        v.as_slice()
            .iter()
            .all(|v| v.to_bits() == (-0_f64).to_bits())
    );
}
#[test]
fn real_dynamic_vccs_current_and_conductance_program_with_foreign_program_refusal() {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let (tags, pars, ord, table) = pair_deck(2, [1., 1.], [2., 1.]);
    let t = j.import_u64(&tags, &NO).unwrap().0;
    let p = j.import_f64(&pars, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(2, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&ord, &NO).unwrap().0;
    let ts = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let v = j.import_f64(&table, &NO).unwrap().0;
    let pr = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &v, &NO)
        .unwrap()
        .0;
    let vv = j.import_f64(&table, &NO).unwrap().0;
    let foreign_pr = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vv, &NO)
        .unwrap()
        .0;
    assert_ne!(foreign_pr.descriptor(), pr.descriptor());
    let zero = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let lp = linear(4);
    let (i, r) = j
        .accept_native_mna_driven_general_initial_v1(
            &mut permit,
            &s,
            &zero,
            &pr,
            0.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &i,
        &zero,
        Method::Initial,
        0.,
        None,
        None,
        None,
        1,
        false,
        4,
        0,
        lp,
    );
    sample(r.acceptance.sample, &pr, 0., (0, 0), &i);
    physical(&r, [0.; 6]);
    let old = i.descriptor();
    let before = c.snapshot().unwrap();
    let e = j
        .accept_native_mna_driven_general_be_v1(
            &mut permit,
            &s,
            &zero,
            &foreign_pr,
            &i,
            1.,
            lp,
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    assert!(matches!(
        e.cause,
        Cause::Lower(NativeMnaDrivenAcceptanceErrorV1::Acceptance { sample: None, .. })
    ));
    refused(before, c.snapshot().unwrap());
    assert_eq!(i.descriptor(), old);
    let before = c.snapshot().unwrap();
    let e = j
        .accept_native_mna_driven_general_be_v1(
            &mut permit,
            &s,
            &zero,
            &pr,
            &i,
            3.,
            lp,
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    assert!(matches!(
        e.cause,
        Cause::Lower(NativeMnaDrivenAcceptanceErrorV1::Sample { .. })
    ));
    refused(before, c.snapshot().unwrap());
    let (b, r) = j
        .accept_native_mna_driven_general_be_v1(
            &mut permit,
            &s,
            &zero,
            &pr,
            &i,
            1.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &b,
        &zero,
        Method::BackwardEuler,
        1.,
        Some(1.),
        Some(&i),
        None,
        2,
        true,
        4,
        0,
        lp,
    );
    sample(r.acceptance.sample, &pr, 1., (0, 1), &b);
    physical(&r, [2., 2., 0., 0., 0., 0.]);
    assert_eq!(b.as_slice(), [1., 1.]);
    assert_eq!(r.gauge.open_devices, 1);
    let guess = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let (z, r) = j
        .accept_native_mna_driven_general_be_v1(
            &mut permit,
            &s,
            &guess,
            &pr,
            &b,
            2.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &z,
        &guess,
        Method::BackwardEuler,
        2.,
        Some(1.),
        Some(&b),
        None,
        3,
        true,
        4,
        0,
        lp,
    );
    sample(r.acceptance.sample, &pr, 2., (1, 1), &z);
    physical(&r, [8., 8., 0., 0., 0., 0.]);
    assert_eq!(z.as_slice(), [2., 2.]);
    assert_eq!(i.as_slice(), [0., 0.]);
    assert_eq!(b.as_slice(), [1., 1.]);
}
#[test]
fn actual_floating_interpolated_sample_then_retry_same_token_and_policy_refusal() {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let ts = j.import_f64(&[0., 1., 3., 4.], &NO).unwrap().0;
    let v = j.import_f64(&[1., -0., -0., 1.], &NO).unwrap().0;
    let pr = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &v, &NO)
        .unwrap()
        .0;
    let g = j.import_f64(&[0.], &NO).unwrap().0;
    let lp = linear(1);
    let (i, r) = j
        .accept_native_mna_driven_general_initial_v1(
            &mut permit,
            &s,
            &g,
            &pr,
            0.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &i,
        &g,
        Method::Initial,
        0.,
        None,
        None,
        None,
        1,
        false,
        1,
        0,
        lp,
    );
    sample(r.acceptance.sample, &pr, 0., (0, 0), &i);
    let id = i.descriptor();
    let before = c.snapshot().unwrap();
    let e = j
        .accept_native_mna_driven_general_be_v1(&mut permit, &s, &g, &pr, &i, 2., lp, policy(), &NO)
        .err()
        .unwrap();
    refused(before, c.snapshot().unwrap());
    let Cause::Diagnostic {
        completed,
        sample: NativeMnaDrivePwlReceiptV1::Interpolated(q),
        cause: D::Floating,
    } = e.cause
    else {
        panic!("actual floating interpolated")
    };
    assert!(completed.nonlinear.is_some());
    assert!(completed.physical.is_none());
    assert_eq!(q.descriptor.program, pr.descriptor());
    assert_eq!(q.descriptor.target_time_bits, 2_f64.to_bits());
    assert_eq!(q.initialized_values, 1);
    assert!(e.gauge.is_some());
    assert!(e.canonical.is_none());
    assert!(e.terminal_factor.is_none());
    for code in [
        P::TerminalMustCertified,
        P::UnsupportedDirectionProfile,
        P::InvalidSolveTolerance,
    ] {
        let mut lin = lp;
        let mut pol = policy();
        match code {
            P::TerminalMustCertified => lin.terminal.profile = NativeCscLuProfileV1::OrdinaryF64,
            P::UnsupportedDirectionProfile => {
                pol.direction_profile =
                    NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement
            }
            P::InvalidSolveTolerance => lin.solve.relative_tolerance_bits = 2_f64.to_bits(),
        };
        let b = c.snapshot().unwrap();
        let e = j
            .accept_native_mna_driven_general_be_v1(&mut permit, &s, &g, &pr, &i, 4., lin, pol, &NO)
            .err()
            .unwrap();
        refused(b, c.snapshot().unwrap());
        let Cause::Policy {
            completed,
            sample: NativeMnaDrivePwlReceiptV1::Exact(q),
            error,
        } = e.cause
        else {
            panic!("actual policy and sample")
        };
        assert_eq!(error.code, code);
        assert_eq!(error.work.authorized, 128);
        assert!(completed.nonlinear.is_none());
        assert_eq!(q.descriptor.program, pr.descriptor());
        assert!(e.terminal_factor.is_none());
    }
    let (b, r) = j
        .accept_native_mna_driven_general_be_v1(&mut permit, &s, &g, &pr, &i, 4., lp, policy(), &NO)
        .unwrap();
    identity(
        &r,
        &b,
        &g,
        Method::BackwardEuler,
        4.,
        Some(4.),
        Some(&i),
        None,
        2,
        false,
        1,
        0,
        lp,
    );
    sample(r.acceptance.sample, &pr, 4., (3, 3), &b);
    assert_eq!(i.descriptor(), id);
    assert_eq!(b.as_slice(), [0.]);
}
#[test]
#[ignore = "actual 100k dynamic VCCS network, 100001 source interpolation and two native LU proofs"]
fn actual_connected_100k_dynamic_selected_program() {
    const N: u64 = 100000;
    const Z: u64 = 249999;
    const CAP: u64 = 299998;
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let (tags, pars, ord, table) = pair_deck(N, [1., 1.], [2., 1.]);
    assert_eq!(pars.len(), 350000);
    assert_eq!(ord.len(), 100001);
    let t = j.import_u64(&tags, &NO).unwrap().0;
    let p = j.import_f64(&pars, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(N, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&ord, &NO).unwrap().0;
    let ts = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let v = j.import_f64(&table, &NO).unwrap().0;
    let pr = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &v, &NO)
        .unwrap()
        .0;
    let g = j.import_f64(&vec![0.; N as usize], &NO).unwrap().0;
    let lp = linear(CAP);
    let (i, r) = j
        .accept_native_mna_driven_general_initial_v1(
            &mut permit,
            &s,
            &g,
            &pr,
            0.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &i,
        &g,
        Method::Initial,
        0.,
        None,
        None,
        None,
        1,
        false,
        Z,
        49999,
        lp,
    );
    sample(r.acceptance.sample, &pr, 0., (0, 0), &i);
    physical(&r, [0.; 6]);
    let (b, r) = j
        .accept_native_mna_driven_general_be_v1(&mut permit, &s, &g, &pr, &i, 1., lp, policy(), &NO)
        .unwrap();
    identity(
        &r,
        &b,
        &g,
        Method::BackwardEuler,
        1.,
        Some(1.),
        Some(&i),
        None,
        2,
        true,
        Z,
        49999,
        lp,
    );
    sample(r.acceptance.sample, &pr, 1., (0, 1), &b);
    physical(&r, [100000., 100000., 0., 0., 0., 0.]);
    assert_eq!(r.gauge.open_devices, 1);
    assert!(i.as_slice().iter().all(|&x| x == 0.));
    assert!(b.as_slice().iter().all(|&x| x == 1.));
    assert_eq!(b.as_slice().len(), N as usize);
}
#[test]
fn real_old_driven_non_wcdd_refusal_and_general_fill_failures_after_sample() {
    let (tags, pars, ord, table) = pair_deck(2, [1., 1.], [2., 1.]);
    {
        let (c, mut permit) = create_native_mna_driven_open_context_v1(
            ResourceRequestV1::ExplicitV1(limits()),
            slots(),
            &NO,
        )
        .unwrap();
        let j = c.open_job(limits(), &NO).unwrap();
        let t = j.import_u64(&tags, &NO).unwrap().0;
        let p = j.import_f64(&pars, &NO).unwrap().0;
        let src = j.bind_native_mna_source_v3(2, &t, &p, &NO).unwrap();
        let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let o = j.import_u64(&ord, &NO).unwrap().0;
        let ts = j.import_f64(&[0., 2.], &NO).unwrap().0;
        let v = j.import_f64(&table, &NO).unwrap().0;
        let pr = j
            .bind_native_mna_drive_program_v3(&s, &o, &ts, &v, &NO)
            .unwrap()
            .0;
        let g = j.import_f64(&[0., 0.], &NO).unwrap().0;
        let before = c.snapshot().unwrap();
        let e = j
            .accept_native_mna_driven_open_initial_v1(
                &mut permit,
                &s,
                &g,
                &pr,
                0.,
                gm(2),
                policy(),
                &NO,
            )
            .err()
            .unwrap();
        refused(before, c.snapshot().unwrap());
        assert!(matches!(
            e.cause,
            NativeMnaDrivenOpenAcceptanceCauseV1::Diagnostic {
                cause: NativeMnaOpenDiagnosticCauseV1::Unproven,
                sample: NativeMnaDrivePwlReceiptV1::Exact(_),
                ..
            }
        ));
    }
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let (tags, pars, ord, table) = pair_deck(4, [1., 1.], [2., 1.]);
    let t = j.import_u64(&tags, &NO).unwrap().0;
    let p = j.import_f64(&pars, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(4, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&ord, &NO).unwrap().0;
    let ts = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let v = j.import_f64(&table, &NO).unwrap().0;
    let pr = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &v, &NO)
        .unwrap()
        .0;
    let g = j.import_f64(&[0.; 4], &NO).unwrap().0;
    let lp = linear(10);
    let (i, r) = j
        .accept_native_mna_driven_general_initial_v1(
            &mut permit,
            &s,
            &g,
            &pr,
            0.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &i,
        &g,
        Method::Initial,
        0.,
        None,
        None,
        None,
        1,
        false,
        9,
        1,
        lp,
    );
    let mut lin = lp;
    lin.correction.fill_slots = 9;
    let b = c.snapshot().unwrap();
    let e = j
        .accept_native_mna_driven_general_be_v1(
            &mut permit,
            &s,
            &g,
            &pr,
            &i,
            1.,
            lin,
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    refused(b, c.snapshot().unwrap());
    let Cause::Direction {
        progress,
        sample: NativeMnaDrivePwlReceiptV1::Interpolated(q),
        ..
    } = e.cause
    else {
        panic!("actual direction refusal after sample")
    };
    assert_eq!(q.descriptor.program, pr.descriptor());
    let NativeMnaGeneralDirectionCauseV1::Factor(f) = progress.cause else {
        panic!("actual factor failure")
    };
    assert!(matches!(
        f.cause,
        FC::Input {
            code: F::FillLimit,
            need: Some(10),
            cap: Some(9),
            ..
        }
    ));
    assert!(progress.original_csc.is_some());
    assert!(progress.negative_rhs.is_some());
    assert!(progress.factor.is_none());
    assert!(e.directions.last_completed.is_none());
    let mut lin = lp;
    lin.terminal.fill_slots = 9;
    let b = c.snapshot().unwrap();
    let e = j
        .accept_native_mna_driven_general_be_v1(
            &mut permit,
            &s,
            &g,
            &pr,
            &i,
            1.,
            lin,
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    refused(b, c.snapshot().unwrap());
    let Cause::Diagnostic {
        cause: D::Factor(f),
        sample: NativeMnaDrivePwlReceiptV1::Interpolated(q),
        ..
    } = e.cause
    else {
        panic!("actual terminal factor failure")
    };
    assert_eq!(q.descriptor.program, pr.descriptor());
    assert!(matches!(
        f.cause,
        FC::Input {
            code: F::FillLimit,
            need: Some(10),
            cap: Some(9),
            ..
        }
    ));
    assert!(e.directions.last_completed.is_some());
    assert!(e.terminal_factor.is_none());
    let (a, r) = j
        .accept_native_mna_driven_general_be_v1(&mut permit, &s, &g, &pr, &i, 1., lp, policy(), &NO)
        .unwrap();
    identity(
        &r,
        &a,
        &g,
        Method::BackwardEuler,
        1.,
        Some(1.),
        Some(&i),
        None,
        2,
        true,
        9,
        1,
        lp,
    );
    sample(r.acceptance.sample, &pr, 1., (0, 1), &a);
    physical(&r, [4., 4., 0., 0., 0., 0.]);
}
#[test]
fn actual_driven_terminal_singular_unproven_and_physical_refusal() {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    for (d, o, code) in [
        ([1., 1.], [1., 1.], F::SingularZeroColumn),
        ([3., 1.], [3., 1.], F::UnprovenPivot),
    ] {
        let (tags, pars, ord, table) = pair_deck(2, d, o);
        let t = j.import_u64(&tags, &NO).unwrap().0;
        let p = j.import_f64(&pars, &NO).unwrap().0;
        let src = j.bind_native_mna_source_v3(2, &t, &p, &NO).unwrap();
        let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let o = j.import_u64(&ord, &NO).unwrap().0;
        let ts = j.import_f64(&[0., 2.], &NO).unwrap().0;
        let v = j.import_f64(&table, &NO).unwrap().0;
        let pr = j
            .bind_native_mna_drive_program_v3(&s, &o, &ts, &v, &NO)
            .unwrap()
            .0;
        let g = j.import_f64(&[0., 0.], &NO).unwrap().0;
        let b = c.snapshot().unwrap();
        let e = j
            .accept_native_mna_driven_general_initial_v1(
                &mut permit,
                &s,
                &g,
                &pr,
                0.,
                linear(4),
                policy(),
                &NO,
            )
            .err()
            .unwrap();
        refused(b, c.snapshot().unwrap());
        let Cause::Diagnostic {
            cause: D::Factor(f),
            sample: NativeMnaDrivePwlReceiptV1::Exact(q),
            ..
        } = e.cause
        else {
            panic!("actual factor refusal")
        };
        assert_eq!(q.descriptor.program, pr.descriptor());
        assert!(matches!(f.cause,FC::Numeric{code:c,..}if c==code));
        assert!(e.gauge.is_some());
        assert!(e.canonical.is_some());
        assert!(e.terminal_factor.is_none());
    }
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[2.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let ts = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let v = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let pr = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &v, &NO)
        .unwrap()
        .0;
    let g = j.import_f64(&[1.], &NO).unwrap().0;
    let zero = j.import_f64(&[0.], &NO).unwrap().0;
    let mut loose = policy();
    loose.tolerance.absolute_a = 2.;
    let b = c.snapshot().unwrap();
    let e = j
        .accept_native_mna_driven_general_initial_v1(
            &mut permit,
            &s,
            &g,
            &pr,
            1.,
            linear(1),
            loose,
            &NO,
        )
        .err()
        .unwrap();
    refused(b, c.snapshot().unwrap());
    let Cause::Lower(NativeMnaDrivenAcceptanceErrorV1::Acceptance {
        error,
        sample: Some(NativeMnaDrivePwlReceiptV1::Interpolated(q)),
    }) = e.cause
    else {
        panic!("actual physical refusal with sample")
    };
    assert_eq!(q.descriptor.program, pr.descriptor());
    assert_eq!(error.stage, NativeMnaInitialAcceptanceStageV1::Physical);
    assert!(matches!(
        error.cause,
        NativeMnaInitialAcceptanceCauseV1::Physical(_)
    ));
    assert!(e.gauge.is_some());
    assert!(e.terminal_factor.is_some());
    let (a, r) = j
        .accept_native_mna_driven_general_initial_v1(
            &mut permit,
            &s,
            &zero,
            &pr,
            1.,
            linear(1),
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &a,
        &zero,
        Method::Initial,
        1.,
        None,
        None,
        None,
        1,
        false,
        1,
        0,
        linear(1),
    );
    sample(r.acceptance.sample, &pr, 1., (0, 1), &a);
    physical(&r, [0.; 6]);
}

#[test]
fn actual_v_i_g_selected_program_switches_numeric_pattern() {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let t = j
        .import_u64(&[1, 0, 1, X, X, 2, 1, 0, X, X, 10, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[1., 0., 1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0, 1, 2], &NO).unwrap().0;
    let ts = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let v = j.import_f64(&[0., 0., 1., 4., 2., 0.], &NO).unwrap().0;
    let pr = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &v, &NO)
        .unwrap()
        .0;
    let zero = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let lp = linear(4);
    let (i, r) = j
        .accept_native_mna_driven_general_initial_v1(
            &mut permit,
            &s,
            &zero,
            &pr,
            0.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &i,
        &zero,
        Method::Initial,
        0.,
        None,
        None,
        None,
        1,
        false,
        3,
        1,
        lp,
    );
    sample(r.acceptance.sample, &pr, 0., (0, 0), &i);
    physical(&r, [0.; 6]);
    assert_eq!(i.as_slice(), [0., 0.]);
    assert_eq!(r.gauge.open_devices, 0);
    let (b, r) = j
        .accept_native_mna_driven_general_be_v1(
            &mut permit,
            &s,
            &zero,
            &pr,
            &i,
            1.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &b,
        &zero,
        Method::BackwardEuler,
        1.,
        Some(1.),
        Some(&i),
        None,
        2,
        true,
        3,
        0,
        lp,
    );
    sample(r.acceptance.sample, &pr, 1., (0, 1), &b);
    physical(&r, [2., 2., 0., 0., 0., 0.]);
    assert_eq!(b.as_slice(), [2., 0.]);
    assert_eq!(r.gauge.open_devices, 0);
    let guess = j.import_f64(&[2., 0.], &NO).unwrap().0;
    let (z, r) = j
        .accept_native_mna_driven_general_be_v1(
            &mut permit,
            &s,
            &guess,
            &pr,
            &b,
            2.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &z,
        &guess,
        Method::BackwardEuler,
        2.,
        Some(1.),
        Some(&b),
        None,
        3,
        true,
        2,
        0,
        lp,
    );
    sample(r.acceptance.sample, &pr, 2., (1, 1), &z);
    physical(&r, [0.; 6]);
    assert_eq!(z.as_slice(), [4., 2.]);
    assert_eq!(r.gauge.open_devices, 1);
    assert_eq!(i.as_slice(), [0., 0.]);
    assert_eq!(b.as_slice(), [2., 0.]);
}
