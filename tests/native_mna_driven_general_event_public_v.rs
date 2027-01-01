//! Independent N6a4 same-time driven general MNA acceptance numerical preregistration.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type GReceipt = NativeMnaDrivenGeneralAcceptanceReceiptV1;
type Cause = NativeMnaDrivenGeneralEventAcceptanceCauseV1;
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
    create_native_mna_driven_general_event_context_v1(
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
type EventReceipt = NativeMnaDrivenGeneralEventAcceptanceReceiptV1;
#[allow(clippy::too_many_arguments)]
fn event_identity(
    r: &EventReceipt,
    s: &NativeMnaDrivenAcceptedStateV1<'_>,
    g: &PinnedF64V1<'_>,
    previous: &NativeMnaDrivenAcceptedStateV1<'_>,
    left: &NativeMnaDriveProgramV1<'_, '_>,
    right: &NativeMnaDriveProgramV1<'_, '_>,
    bracket: (u64, u64),
    lineage: u64,
    corrected: bool,
    nnz: u64,
    fill: u64,
    lp: NativeMnaGeneralLinearPolicyV1,
) {
    let t = f64::from_bits(previous.descriptor().state.time_bits);
    assert_eq!(r.previous_program, left.descriptor());
    assert_eq!(r.previous_program, previous.descriptor().program);
    assert_eq!(r.acceptance.acceptance.program, right.descriptor());
    assert_ne!(
        left.descriptor().drive_owner_ids,
        right.descriptor().drive_owner_ids
    );
    identity(
        &r.acceptance,
        s,
        g,
        Method::Event,
        t,
        None,
        Some(previous),
        None,
        lineage,
        corrected,
        nnz,
        fill,
        lp,
    );
    sample(r.acceptance.acceptance.sample, right, t, bracket, s);
    assert_eq!(
        s.descriptor().state.step_index,
        previous.descriptor().state.step_index + 1
    );
    assert_eq!(
        r.acceptance.acceptance.acceptance.physical.physical.energy,
        None
    );
    if let NativeMnaDrivePwlReceiptV1::Interpolated(q) = r.acceptance.acceptance.sample {
        assert!(
            !left
                .descriptor()
                .drive_owner_ids
                .contains(&q.descriptor.output_owner_id)
        );
        let f = r.acceptance.terminal_factor.descriptor.factor_owner_ids;
        assert!(!f.contains(&q.descriptor.output_owner_id));
        if let Some(d) = r.acceptance.directions.last_completed {
            assert!(
                !d.factor
                    .descriptor
                    .factor_owner_ids
                    .contains(&q.descriptor.output_owner_id)
            );
            assert_ne!(d.solve.output_owner_id, q.descriptor.output_owner_id);
            assert_ne!(d.negative_rhs.owner, q.descriptor.output_owner_id);
        }
    }
}
#[test]
fn true_rc_same_raw_negative_zero_event_and_restart_history() {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let t = j
        .import_u64(&[10, 0, 1, X, X, 4, 0, 1, X, X, 10, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[1.5, 1., 1., 1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[2], &NO).unwrap().0;
    let tl = j.import_f64(&[-0., 4.], &NO).unwrap().0;
    let vl = j.import_f64(&[0.5, 0.5], &NO).unwrap().0;
    let tr = j.import_f64(&[-1., 1., 4.], &NO).unwrap().0;
    let vr = j.import_f64(&[-0.; 3], &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v3(&s, &o, &tl, &vl, &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v3(&s, &o, &tr, &vr, &NO)
        .unwrap()
        .0;
    let x = j.import_f64(&[1., -2.], &NO).unwrap().0;
    let y = j.import_f64(&[1., -1.5], &NO).unwrap().0;
    let zero = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let lp = linear(4);
    let (i, r) = j
        .accept_native_mna_driven_general_initial_v1(
            &mut permit,
            &s,
            &x,
            &left,
            -0.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &i,
        &x,
        Method::Initial,
        -0.,
        None,
        None,
        None,
        1,
        false,
        3,
        1,
        lp,
    );
    physical(&r, [0., 2., -2., 0., 0.5, 0.]);
    let before = c.snapshot().unwrap();
    let fail = j
        .accept_native_mna_driven_general_event_v1(
            &mut permit,
            &s,
            &y,
            &left,
            &left,
            &i,
            lp,
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    refused(before, c.snapshot().unwrap());
    assert!(matches!(
        fail.cause,
        Cause::Lower(NativeMnaDrivenEventAcceptanceErrorV1::Lower {
            error: NativeMnaDrivenAcceptanceErrorV1::Acceptance { sample: None, .. }
        })
    ));
    assert_eq!(c.snapshot().unwrap().work_spent, before.work_spent);
    let (e, r) = j
        .accept_native_mna_driven_general_event_v1(
            &mut permit,
            &s,
            &y,
            &left,
            &right,
            &i,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    event_identity(&r, &e, &y, &i, &left, &right, (0, 1), 2, false, 3, 1, lp);
    physical(&r.acceptance, [0., 1.5, -1.5, 0., 0.5, 0.]);
    assert_eq!(e.as_slice(), [1., -1.5]);
    assert_eq!(e.descriptor().state.time_bits, (-0_f64).to_bits());
    // Actual branch from same retained left token, one correction with same complete right sample.
    let (ec, r) = j
        .accept_native_mna_driven_general_event_v1(
            &mut permit,
            &s,
            &zero,
            &left,
            &right,
            &i,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    event_identity(&r, &ec, &zero, &i, &left, &right, (0, 1), 3, true, 3, 1, lp);
    assert_eq!(ec.as_slice(), [1., -1.5]);
    physical(&r.acceptance, [0., 1.5, -1.5, 0., 0.5, 0.]);
    let before = c.snapshot().unwrap();
    let fail = j
        .accept_native_mna_driven_general_bdf2_v1(
            &mut permit,
            &s,
            &zero,
            &right,
            &ec,
            &i,
            2.,
            lp,
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    refused(before, c.snapshot().unwrap());
    assert!(
        matches!(fail.cause,NativeMnaDrivenGeneralAcceptanceCauseV1::Lower(NativeMnaDrivenAcceptanceErrorV1::Acceptance{error,sample:None}) if matches!(error.cause,NativeMnaInitialAcceptanceCauseV1::Input{code:NativeMnaInitialAcceptanceCodeV1::InvalidHistoryPhase,..}))
    );
    let z = j.import_f64(&[0.25, -0.375], &NO).unwrap().0;
    let (b, r) = j
        .accept_native_mna_driven_general_be_v1(
            &mut permit,
            &s,
            &z,
            &right,
            &ec,
            2.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &b,
        &z,
        Method::BackwardEuler,
        2.,
        Some(2.),
        Some(&ec),
        None,
        4,
        false,
        4,
        0,
        lp,
    );
    sample(r.acceptance.sample, &right, 2., (1, 2), &b);
    physical(&r, [0., 0.09375, -0.09375, 0., 0.03125, 0.]);
    let (b2, r) = j
        .accept_native_mna_driven_general_bdf2_v1(
            &mut permit,
            &s,
            &zero,
            &right,
            &b,
            &ec,
            4.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r,
        &b2,
        &zero,
        Method::Bdf2,
        4.,
        Some(2.),
        Some(&b),
        Some(&ec),
        5,
        false,
        4,
        0,
        lp,
    );
    sample(r.acceptance.sample, &right, 4., (2, 2), &b2);
    physical(&r, [0.; 6]);
    assert_eq!(b2.as_slice(), [0., 0.]);
    assert_eq!(i.as_slice(), [1., -2.]);
    assert_eq!(e.as_slice(), [1., -1.5]);
    assert_eq!(ec.as_slice(), [1., -1.5]);
}
type EventDeck = (Vec<u64>, Vec<f64>, Vec<u64>, Vec<f64>, Vec<f64>);
fn event_deck(n: u64, diag: [f64; 2], off: [f64; 2]) -> EventDeck {
    let mut tags = Vec::new();
    let mut p = Vec::new();
    let mut ord = Vec::new();
    let mut l = Vec::new();
    let mut r0 = Vec::new();
    let mut r2 = Vec::new();
    for r in (0..n).step_by(2) {
        for (i, g) in [(r, diag[0]), (r + 1, diag[1])] {
            controls(&mut tags, &mut p, [10, i, n, X, X], g);
        }
        controls(&mut tags, &mut p, [3, r, n, r + 1, n], off[0]);
        controls(&mut tags, &mut p, [3, r + 1, n, r, n], off[1]);
        if r + 2 < n {
            controls(&mut tags, &mut p, [3, r, n, r + 2, n], 0.25);
        }
        for i in [r, r + 1] {
            ord.push(p.len() as u64);
            controls(&mut tags, &mut p, [10, i, n, X, X], 2.);
            l.push(2.);
            r0.push(0.);
            r2.push(0.);
        }
        for (i, b) in [
            (r, diag[0] + off[0] + if r + 2 < n { 0.25 } else { 0. }),
            (r + 1, diag[1] + off[1]),
        ] {
            ord.push(p.len() as u64);
            controls(&mut tags, &mut p, [2, n, i, X, X], 0.);
            l.push(0.);
            r0.push(0.);
            r2.push(2. * b);
        }
    }
    let ll = l.clone();
    l.extend(ll);
    r0.extend(r2);
    (tags, p, ord, l, r0)
}
#[test]
fn actual_non_wcdd_event_legacy_refusal_and_new_correction_same_time() {
    let (tags, pars, ord, l, r) = event_deck(2, [1., 1.], [2., 1.]);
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
        let vl = j.import_f64(&l, &NO).unwrap().0;
        let vr = j.import_f64(&r, &NO).unwrap().0;
        let left = j
            .bind_native_mna_drive_program_v3(&s, &o, &ts, &vl, &NO)
            .unwrap()
            .0;
        let right = j
            .bind_native_mna_drive_program_v3(&s, &o, &ts, &vr, &NO)
            .unwrap()
            .0;
        let g = j.import_f64(&[0., 0.], &NO).unwrap().0;
        let g1 = j.import_f64(&[1., 1.], &NO).unwrap().0;
        let (i, _) = j
            .accept_native_mna_driven_open_initial_v1(
                &mut permit,
                &s,
                &g,
                &left,
                1.,
                gm(2),
                policy(),
                &NO,
            )
            .unwrap();
        let b = c.snapshot().unwrap();
        let e = j
            .accept_native_mna_driven_open_event_v1(
                &mut permit,
                &s,
                &g1,
                &left,
                &right,
                &i,
                gm(2),
                policy(),
                &NO,
            )
            .err()
            .unwrap();
        refused(b, c.snapshot().unwrap());
        assert!(matches!(
            e.cause,
            NativeMnaDrivenOpenEventAcceptanceCauseV1::Diagnostic {
                cause: NativeMnaOpenDiagnosticCauseV1::Unproven,
                ..
            }
        ));
    }
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let t = j.import_u64(&tags, &NO).unwrap().0;
    let p = j.import_f64(&pars, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(2, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&ord, &NO).unwrap().0;
    let ts = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let vl = j.import_f64(&l, &NO).unwrap().0;
    let vr = j.import_f64(&r, &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vl, &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vr, &NO)
        .unwrap()
        .0;
    let wrong_v = j.import_f64(&l, &NO).unwrap().0;
    let wrong = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &wrong_v, &NO)
        .unwrap()
        .0;
    let g = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let lp = linear(4);
    let (i, r) = j
        .accept_native_mna_driven_general_initial_v1(
            &mut permit,
            &s,
            &g,
            &left,
            1.,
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
        1.,
        None,
        None,
        None,
        1,
        false,
        4,
        0,
        lp,
    );
    let before = c.snapshot().unwrap();
    let x = j
        .accept_native_mna_driven_general_event_v1(
            &mut permit,
            &s,
            &g,
            &wrong,
            &right,
            &i,
            lp,
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    assert!(matches!(x.cause, Cause::Lower(_)));
    refused(before, c.snapshot().unwrap());
    assert_eq!(before.work_spent, c.snapshot().unwrap().work_spent);
    let (e, r) = j
        .accept_native_mna_driven_general_event_v1(
            &mut permit,
            &s,
            &g,
            &left,
            &right,
            &i,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    event_identity(&r, &e, &g, &i, &left, &right, (0, 1), 2, true, 4, 0, lp);
    physical(&r.acceptance, [2., 2., 0., 0., 0., 0.]);
    assert_eq!(e.as_slice(), [1., 1.]);
    assert_eq!(i.as_slice(), [0., 0.]);
    assert_eq!(r.acceptance.gauge.open_devices, 2);
}
#[test]
fn true_inductor_event_current_continuity_and_floating() {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    for (fixed, initial, expected) in [(true, [-0.5, 1.], [-1., 1.]), (false, [0., 0.], [0., 0.])] {
        let (t, p, ord) = if fixed {
            (
                vec![10, 0, 1, X, X, 5, 0, 1, X, X, 10, 0, 1, X, X],
                vec![1., 1., 1., 1.],
                2,
            )
        } else {
            (vec![5, 0, 1, X, X, 10, 0, 1, X, X], vec![1., 0., 1.], 1)
        };
        let t = j.import_u64(&t, &NO).unwrap().0;
        let p = j.import_f64(&p, &NO).unwrap().0;
        let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
        let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let o = j.import_u64(&[ord], &NO).unwrap().0;
        let ts = j.import_f64(&[0., 1.], &NO).unwrap().0;
        let vl = j.import_f64(&[1., 1.], &NO).unwrap().0;
        let vr = j.import_f64(&[0., 0.], &NO).unwrap().0;
        let left = j
            .bind_native_mna_drive_program_v3(&s, &o, &ts, &vl, &NO)
            .unwrap()
            .0;
        let right = j
            .bind_native_mna_drive_program_v3(&s, &o, &ts, &vr, &NO)
            .unwrap()
            .0;
        let g = j.import_f64(&initial, &NO).unwrap().0;
        let y = j.import_f64(&expected, &NO).unwrap().0;
        let lp = linear(4);
        let (i, _) = j
            .accept_native_mna_driven_general_initial_v1(
                &mut permit,
                &s,
                &g,
                &left,
                0.,
                lp,
                policy(),
                &NO,
            )
            .unwrap();
        let b = c.snapshot().unwrap();
        let result = j.accept_native_mna_driven_general_event_v1(
            &mut permit,
            &s,
            &y,
            &left,
            &right,
            &i,
            lp,
            policy(),
            &NO,
        );
        if fixed {
            let (e, r) = result.unwrap();
            event_identity(
                &r,
                &e,
                &y,
                &i,
                &left,
                &right,
                (0, 0),
                i.descriptor().state.lineage_id + 1,
                false,
                3,
                0,
                lp,
            );
            assert_eq!(e.as_slice(), expected);
            physical(&r.acceptance, [0., 1., 0., -1., 0., 0.5]);
        } else {
            let e = result.err().unwrap();
            refused(b, c.snapshot().unwrap());
            assert!(matches!(
                e.cause,
                Cause::Diagnostic {
                    sample: NativeMnaDrivePwlReceiptV1::Exact(_),
                    cause: D::Floating,
                    ..
                }
            ));
            assert!(e.gauge.is_some());
            assert!(e.canonical.is_none());
            assert!(e.terminal_factor.is_none());
        }
        assert_eq!(i.as_slice(), initial);
    }
}
#[test]
fn actual_event_terminal_singular_uncertain_and_strict_physical_refusal() {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let cases = [
        (
            1,
            vec![10, 0, 1, X, X, 3, 0, 1, 0, 1, 10, 0, 1, X, X],
            vec![1., -1., 2.],
            vec![2],
            0,
        ),
        (
            2,
            vec![
                10, 0, 2, X, X, 10, 1, 2, X, X, 3, 0, 2, 1, 2, 3, 1, 2, 0, 2, 10, 0, 2, X, X, 10,
                1, 2, X, X,
            ],
            vec![3., 1., 3., 1., 2., 2.],
            vec![4, 5],
            1,
        ),
        (
            1,
            vec![10, 0, 1, X, X, 10, 0, 1, X, X],
            vec![1., 2.],
            vec![1],
            2,
        ),
    ];
    for (n, t, p, ord, case) in cases {
        let t = j.import_u64(&t, &NO).unwrap().0;
        let p = j.import_f64(&p, &NO).unwrap().0;
        let src = j.bind_native_mna_source_v2(n, &t, &p, &NO).unwrap();
        let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let o = j.import_u64(&ord, &NO).unwrap().0;
        let ts = j.import_f64(&[0., 1.], &NO).unwrap().0;
        let vl = j.import_f64(&vec![2.; 2 * ord.len()], &NO).unwrap().0;
        let vr = j.import_f64(&vec![0.; 2 * ord.len()], &NO).unwrap().0;
        let left = j
            .bind_native_mna_drive_program_v3(&s, &o, &ts, &vl, &NO)
            .unwrap()
            .0;
        let right = j
            .bind_native_mna_drive_program_v3(&s, &o, &ts, &vr, &NO)
            .unwrap()
            .0;
        let g = j.import_f64(&vec![0.; n as usize], &NO).unwrap().0;
        let bad = j.import_f64(&vec![1.; n as usize], &NO).unwrap().0;
        let lp = linear(n * n);
        let (i, _) = j
            .accept_native_mna_driven_general_initial_v1(
                &mut permit,
                &s,
                &g,
                &left,
                0.,
                lp,
                policy(),
                &NO,
            )
            .unwrap();
        let mut pol = policy();
        if case == 2 {
            pol.tolerance.absolute_a = 2.;
        }
        let b = c.snapshot().unwrap();
        let e = j
            .accept_native_mna_driven_general_event_v1(
                &mut permit,
                &s,
                if case == 2 { &bad } else { &g },
                &left,
                &right,
                &i,
                lp,
                pol,
                &NO,
            )
            .err()
            .unwrap();
        refused(b, c.snapshot().unwrap());
        assert!(matches!(
            e.gauge.unwrap().outcome,
            NativeMnaVoltageGaugeOutcomeV1::Referenced { .. }
        ));
        assert!(e.canonical.is_some());
        match case {
            0 | 1 => {
                let Cause::Diagnostic {
                    cause: D::Factor(f),
                    sample: NativeMnaDrivePwlReceiptV1::Exact(q),
                    ..
                } = e.cause
                else {
                    panic!("actual factor refusal")
                };
                assert_eq!(q.descriptor.program, right.descriptor());
                let want = if case == 0 {
                    F::SingularZeroColumn
                } else {
                    F::UnprovenPivot
                };
                assert!(matches!(f.cause,FC::Numeric{code,..}if code==want));
                assert!(e.terminal_factor.is_none());
            }
            _ => {
                let Cause::Lower(NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                    error:
                        NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                            error,
                            sample: Some(NativeMnaDrivePwlReceiptV1::Exact(q)),
                        },
                }) = e.cause
                else {
                    panic!("actual physical failure after proof")
                };
                assert_eq!(q.descriptor.program, right.descriptor());
                assert_eq!(error.stage, NativeMnaInitialAcceptanceStageV1::Physical);
                assert!(matches!(
                    error.cause,
                    NativeMnaInitialAcceptanceCauseV1::Physical(_)
                ));
                assert!(e.terminal_factor.is_some());
            }
        }
        if case == 2 {
            for code in [
                P::TerminalMustCertified,
                P::UnsupportedDirectionProfile,
                P::InvalidSolveTolerance,
            ] {
                let mut lin = lp;
                let mut pol = policy();
                match code {
                    P::TerminalMustCertified => {
                        lin.terminal.profile = NativeCscLuProfileV1::OrdinaryF64
                    }
                    P::UnsupportedDirectionProfile => {
                        pol.direction_profile =
                            NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement
                    }
                    P::InvalidSolveTolerance => lin.solve.relative_tolerance_bits = 2_f64.to_bits(),
                };
                let b = c.snapshot().unwrap();
                let e = j
                    .accept_native_mna_driven_general_event_v1(
                        &mut permit,
                        &s,
                        &g,
                        &left,
                        &right,
                        &i,
                        lin,
                        pol,
                        &NO,
                    )
                    .err()
                    .unwrap();
                refused(b, c.snapshot().unwrap());
                let Cause::Policy {
                    error,
                    sample: NativeMnaDrivePwlReceiptV1::Exact(q),
                    ..
                } = e.cause
                else {
                    panic!("actual policy after right sample")
                };
                assert_eq!(q.descriptor.program, right.descriptor());
                assert_eq!(error.code, code);
                assert_eq!(error.work.authorized, 128);
                assert!(e.terminal_factor.is_none());
            }
        }
        let vv = j.import_f64(vl.as_slice(), &NO).unwrap().0;
        let recover = j
            .bind_native_mna_drive_program_v3(&s, &o, &ts, &vv, &NO)
            .unwrap()
            .0;
        let (a, r) = j
            .accept_native_mna_driven_general_event_v1(
                &mut permit,
                &s,
                &g,
                &left,
                &recover,
                &i,
                lp,
                policy(),
                &NO,
            )
            .unwrap();
        assert_eq!(
            a.descriptor().state.lineage_id,
            i.descriptor().state.lineage_id + 1
        );
        assert_eq!(r.previous_program, left.descriptor());
        assert!(a.as_slice().iter().all(|&v| v == 0.));
    }
}
#[test]
#[ignore = "actual 100k coupled nonsymmetric Event, 200000 right selected interpolation"]
fn true_connected_100k_driven_general_event() {
    const N: u64 = 100000;
    const Z: u64 = 249999;
    const CAP: u64 = 299998;
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let (tags, pars, ord, l, r) = event_deck(N, [1., 1.], [2., 1.]);
    assert_eq!(pars.len(), 449999);
    assert_eq!(ord.len(), 200000);
    assert_eq!(l.len(), 400000);
    assert_eq!(r.len(), 400000);
    let t = j.import_u64(&tags, &NO).unwrap().0;
    let p = j.import_f64(&pars, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(N, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&ord, &NO).unwrap().0;
    let ts = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let vl = j.import_f64(&l, &NO).unwrap().0;
    let vr = j.import_f64(&r, &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vl, &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vr, &NO)
        .unwrap()
        .0;
    let g = j.import_f64(&vec![0.; N as usize], &NO).unwrap().0;
    let lp = linear(CAP);
    let (i, r) = j
        .accept_native_mna_driven_general_initial_v1(
            &mut permit,
            &s,
            &g,
            &left,
            1.,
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
        1.,
        None,
        None,
        None,
        1,
        false,
        Z,
        49999,
        lp,
    );
    sample(r.acceptance.sample, &left, 1., (0, 1), &i);
    physical(&r, [0.; 6]);
    let (e, r) = j
        .accept_native_mna_driven_general_event_v1(
            &mut permit,
            &s,
            &g,
            &left,
            &right,
            &i,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    event_identity(&r, &e, &g, &i, &left, &right, (0, 1), 2, true, Z, 49999, lp);
    physical(&r.acceptance, [100000., 100000., 0., 0., 0., 0.]);
    assert_eq!(r.acceptance.gauge.open_devices, N);
    assert_eq!(e.as_slice().len(), N as usize);
    assert!(e.as_slice().iter().all(|&v| v == 1.));
    assert!(i.as_slice().iter().all(|&v| v == 0.));
}
