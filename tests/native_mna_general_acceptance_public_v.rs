//! Independent N6a2 general native MNA acceptance numerical preregistration.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type GReceipt = NativeMnaGeneralAcceptanceReceiptV1;
type GError = NativeMnaGeneralAcceptanceErrorV1;
type Cause = NativeMnaGeneralAcceptanceCauseV1;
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
fn context() -> (ResourceContextV1, NativeMnaGeneralPermitV1) {
    create_native_mna_general_context_v1(ResourceRequestV1::ExplicitV1(limits()), slots(), &NO)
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
    let p = r.acceptance.physical.physical;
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
    s: &NativeMnaAcceptedStateV1<'_>,
    g: &PinnedF64V1<'_>,
    method: Method,
    t: f64,
    h: Option<f64>,
    previous: Option<&NativeMnaAcceptedStateV1<'_>>,
    older: Option<&NativeMnaAcceptedStateV1<'_>>,
    lineage: u64,
    corrected: bool,
    nnz: u64,
    fill: u64,
    lp: NativeMnaGeneralLinearPolicyV1,
) {
    let a = &r.acceptance;
    let e = a.nonlinear.final_eval_descriptor;
    let d = s.descriptor();
    let n = d.source.unknowns;
    assert_eq!(r.linear, lp);
    assert_eq!(a.state, d);
    assert_eq!(d.method, method);
    assert_eq!(d.time_bits, t.to_bits());
    assert_eq!(d.h_bits, h.map(f64::to_bits));
    assert_eq!(d.lineage_id, lineage);
    assert_eq!(
        r.previous_lineage_id,
        previous.map(|v| v.descriptor().lineage_id)
    );
    assert_eq!(r.older_lineage_id, older.map(|v| v.descriptor().lineage_id));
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
fn pair_deck(n: u64, injections: bool, diag: [f64; 2], off: [f64; 2]) -> (Vec<u64>, Vec<f64>) {
    let mut tags = Vec::new();
    let mut p = Vec::new();
    for r in (0..n).step_by(2) {
        for (index, g) in [(r, diag[0]), (r + 1, diag[1])] {
            controls(&mut tags, &mut p, [10, index, n, X, X], g);
        }
        controls(&mut tags, &mut p, [3, r, n, r + 1, n], off[0]);
        controls(&mut tags, &mut p, [3, r + 1, n, r, n], off[1]);
        if n > 2 && r + 2 < n {
            controls(&mut tags, &mut p, [3, r, n, r + 2, n], 0.25);
        }
        if injections {
            controls(
                &mut tags,
                &mut p,
                [2, n, r, X, X],
                diag[0] + off[0] + if r + 2 < n { 0.25 } else { 0. },
            );
            controls(&mut tags, &mut p, [2, n, r + 1, X, X], diag[1] + off[1]);
        }
    }
    controls(&mut tags, &mut p, [10, 0, n, X, X], 0.);
    (tags, p)
}
#[test]
fn genuine_non_wcdd_adequate_and_corrected_share_actual_general_backend() {
    let (tags, p) = pair_deck(2, true, [1., 1.], [2., 1.]);
    // Old API must still return actual rank Unproven on a zero residual.
    {
        let (c, mut permit) = create_native_mna_open_context_v1(
            ResourceRequestV1::ExplicitV1(limits()),
            slots(),
            &NO,
        )
        .unwrap();
        let j = c.open_job(limits(), &NO).unwrap();
        let t = j.import_u64(&tags, &NO).unwrap().0;
        let pv = j.import_f64(&p, &NO).unwrap().0;
        let src = j.bind_native_mna_source_v3(2, &t, &pv, &NO).unwrap();
        let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let g = j.import_f64(&[1., 1.], &NO).unwrap().0;
        let b = c.snapshot().unwrap();
        let e = j
            .accept_native_mna_open_initial_v1(&mut permit, &s, &g, 0., gm(2), policy(), &NO)
            .err()
            .unwrap();
        assert!(matches!(
            e.cause,
            NativeMnaOpenAcceptanceCauseV1::Diagnostic {
                cause: NativeMnaOpenDiagnosticCauseV1::Unproven,
                ..
            }
        ));
        refused(b, c.snapshot().unwrap());
    }
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let t = j.import_u64(&tags, &NO).unwrap().0;
    let pv = j.import_f64(&p, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(2, &t, &pv, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let good = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let lp = linear(4);
    let (a, r) = j
        .accept_native_mna_general_initial_v1(&mut permit, &s, &good, 0., lp, policy(), &NO)
        .unwrap();
    identity(
        &r,
        &a,
        &good,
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
    assert_eq!(a.as_slice(), [1., 1.]);
    physical(&r, [2., 2., 0., 0., 0., 0.]);
    let zero = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let (b, r) = j
        .accept_native_mna_general_initial_v1(&mut permit, &s, &zero, 0., lp, policy(), &NO)
        .unwrap();
    identity(
        &r,
        &b,
        &zero,
        Method::Initial,
        0.,
        None,
        None,
        None,
        2,
        true,
        4,
        0,
        lp,
    );
    assert_eq!(b.as_slice(), [1., 1.]);
    assert_eq!(zero.as_slice(), [0., 0.]);
    physical(&r, [2., 2., 0., 0., 0., 0.]);
}
#[test]
fn genuine_rc_previous_unproven_be_and_bdf2_history() {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let tags = j
        .import_u64(
            &[10, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X, 10, 0, 1, X, X],
            &NO,
        )
        .unwrap()
        .0;
    let p = j.import_f64(&[1., 1., 1., 1., 0.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &tags, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let good = j.import_f64(&[1., 0.], &NO).unwrap().0;
    let zero = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let lp = linear(4);
    let (i, r) = j
        .accept_native_mna_general_initial_v1(&mut permit, &s, &good, 0., lp, policy(), &NO)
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
    physical(&r, [1., 1., 0., 0., 0.5, 0.]);
    let (b, r) = j
        .accept_native_mna_general_be_v1(&mut permit, &s, &zero, &i, 1., lp, policy(), &NO)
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
    physical(&r, [1., 1., 0., 0., 0.5, 0.]);
    assert_eq!(b.as_slice(), [1., 0.]);
    let snapshot = c.snapshot().unwrap();
    let e = j
        .accept_native_mna_general_bdf2_v1(&mut permit, &s, &zero, &b, &b, 3., lp, policy(), &NO)
        .err()
        .unwrap();
    assert!(matches!(e.cause, Cause::Lower(_)));
    refused(snapshot, c.snapshot().unwrap());
    let (b2, r) = j
        .accept_native_mna_general_be_v1(&mut permit, &s, &zero, &b, 3., lp, policy(), &NO)
        .unwrap();
    identity(
        &r,
        &b2,
        &zero,
        Method::BackwardEuler,
        3.,
        Some(2.),
        Some(&b),
        None,
        3,
        true,
        4,
        0,
        lp,
    );
    physical(&r, [1., 1., 0., 0., 0.5, 0.]);
    assert_eq!(b2.as_slice(), [1., 0.]);
    let (z, r) = j
        .accept_native_mna_general_bdf2_v1(&mut permit, &s, &zero, &b2, &b, 5., lp, policy(), &NO)
        .unwrap();
    identity(
        &r,
        &z,
        &zero,
        Method::Bdf2,
        5.,
        Some(2.),
        Some(&b2),
        Some(&b),
        4,
        true,
        4,
        0,
        lp,
    );
    physical(&r, [1., 1., 0., 0., 0.5, 0.]);
    assert_eq!(i.as_slice(), [1., 0.]);
    assert_eq!(b.as_slice(), [1., 0.]);
    assert_eq!(b2.as_slice(), [1., 0.]);
    assert_eq!(z.as_slice(), [1., 0.]);
    assert_eq!(zero.as_slice(), [0., 0.]);
}
fn diagnostic(e: &GError) -> &D {
    let Cause::Diagnostic { completed, cause } = &e.cause else {
        panic!("actual diagnostic expected")
    };
    assert!(completed.nonlinear.is_some());
    assert!(completed.physical.is_none());
    cause
}
#[test]
fn true_floating_singular_and_unproven_terminal_factor_refusals() {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[0.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let g = j.import_f64(&[0.], &NO).unwrap().0;
    let b = c.snapshot().unwrap();
    let e = j
        .accept_native_mna_general_initial_v1(&mut permit, &s, &g, 0., linear(1), policy(), &NO)
        .err()
        .unwrap();
    refused(b, c.snapshot().unwrap());
    assert!(matches!(diagnostic(&e), D::Floating));
    assert!(e.gauge.is_some());
    assert!(e.canonical.is_none());
    assert!(e.terminal_factor.is_none());
    for (d, o, code) in [
        ([1., 1.], [1., 1.], F::SingularZeroColumn),
        ([3., 1.], [3., 1.], F::UnprovenPivot),
    ] {
        let (tags, pars) = pair_deck(2, false, d, o);
        let t = j.import_u64(&tags, &NO).unwrap().0;
        let p = j.import_f64(&pars, &NO).unwrap().0;
        let src = j.bind_native_mna_source_v3(2, &t, &p, &NO).unwrap();
        let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let g = j.import_f64(&[0., 0.], &NO).unwrap().0;
        let b = c.snapshot().unwrap();
        let e = j
            .accept_native_mna_general_initial_v1(&mut permit, &s, &g, 0., linear(4), policy(), &NO)
            .err()
            .unwrap();
        refused(b, c.snapshot().unwrap());
        let D::Factor(f) = diagnostic(&e) else {
            panic!("actual LU failure expected")
        };
        assert!(matches!(f.cause,FC::Numeric{code:c,..} if c==code));
        assert_eq!(f.site.column, Some(1));
        assert!(matches!(
            e.gauge.unwrap().outcome,
            NativeMnaVoltageGaugeOutcomeV1::Referenced { .. }
        ));
        assert!(e.canonical.is_some());
        assert!(e.terminal_factor.is_none());
        assert!(e.directions.last_completed.is_none());
    }
    // Successful request after every refusal has first lineage, no hidden publish.
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let (a, r) = j
        .accept_native_mna_general_initial_v1(&mut permit, &s, &g, 0., linear(1), policy(), &NO)
        .unwrap();
    identity(
        &r,
        &a,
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
        linear(1),
    );
}
#[test]
fn policy_and_actual_strict_physical_refusal_preserve_lineage() {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let t = j
        .import_u64(&[10, 0, 1, X, X, 10, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[1., 0.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let bad = j.import_f64(&[1.], &NO).unwrap().0;
    let zero = j.import_f64(&[0.], &NO).unwrap().0;
    for code in [
        P::TerminalMustCertified,
        P::UnsupportedDirectionProfile,
        P::InvalidSolveTolerance,
    ] {
        let mut lp = linear(1);
        let mut pol = policy();
        match code {
            P::TerminalMustCertified => lp.terminal.profile = NativeCscLuProfileV1::OrdinaryF64,
            P::UnsupportedDirectionProfile => {
                pol.direction_profile =
                    NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement
            }
            P::InvalidSolveTolerance => lp.solve.relative_tolerance_bits = 2_f64.to_bits(),
        }
        let b = c.snapshot().unwrap();
        let e = j
            .accept_native_mna_general_initial_v1(&mut permit, &s, &zero, 0., lp, pol, &NO)
            .err()
            .unwrap();
        refused(b, c.snapshot().unwrap());
        let Cause::Policy(q) = e.cause else {
            panic!("typed general policy")
        };
        assert_eq!(q.code, code);
        assert_eq!(q.work.authorized, 128);
        assert_eq!(
            q.raw_word,
            if code == P::InvalidSolveTolerance {
                Some(2_f64.to_bits())
            } else {
                None
            }
        );
        assert!(e.terminal_factor.is_none());
    }
    let mut pol = policy();
    pol.tolerance.absolute_a = 2.;
    let b = c.snapshot().unwrap();
    let e = j
        .accept_native_mna_general_initial_v1(&mut permit, &s, &bad, 0., linear(1), pol, &NO)
        .err()
        .unwrap();
    refused(b, c.snapshot().unwrap());
    let Cause::Lower(l) = e.cause else {
        panic!("actual lower physical")
    };
    assert_eq!(l.stage, NativeMnaInitialAcceptanceStageV1::Physical);
    assert!(matches!(
        l.cause,
        NativeMnaInitialAcceptanceCauseV1::Physical(_)
    ));
    assert!(e.gauge.is_some());
    assert_eq!(
        e.terminal_factor.unwrap().descriptor.rank,
        NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots: 1 }
    );
    assert_eq!(
        e.terminal_factor.unwrap().descriptor.source,
        e.canonical.unwrap().matrix
    );
    let (a, r) = j
        .accept_native_mna_general_initial_v1(&mut permit, &s, &zero, 0., linear(1), policy(), &NO)
        .unwrap();
    identity(
        &r,
        &a,
        &zero,
        Method::Initial,
        0.,
        None,
        None,
        None,
        1,
        false,
        1,
        0,
        linear(1),
    );
}
#[test]
#[ignore = "actual connected 100k nonsymmetric VCCS physical network correction and terminal LU"]
fn true_connected_100k_general_vccs_corrected() {
    const N: u64 = 100000;
    const Z: u64 = 249999;
    const CAP: u64 = 299998;
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let (tags, pars) = pair_deck(N, true, [1., 1.], [2., 1.]);
    assert_eq!(pars.len(), 350000);
    let t = j.import_u64(&tags, &NO).unwrap().0;
    let p = j.import_f64(&pars, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(N, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let g = j.import_f64(&vec![0.; N as usize], &NO).unwrap().0;
    let lp = linear(CAP);
    let (a, r) = j
        .accept_native_mna_general_initial_v1(&mut permit, &s, &g, 0., lp, policy(), &NO)
        .unwrap();
    identity(
        &r,
        &a,
        &g,
        Method::Initial,
        0.,
        None,
        None,
        None,
        1,
        true,
        Z,
        49999,
        lp,
    );
    assert_eq!(a.as_slice().len(), N as usize);
    assert!(a.as_slice().iter().all(|&v| v == 1.));
    assert!(g.as_slice().iter().all(|&v| v == 0.));
    // Independent net source delivery: injected 262499.75 W less VCCS
    // absorbed 162499.75 W = passive G absorbed 100000 W.
    physical(&r, [100000., 100000., 0., 0., 0., 0.]);
    assert_eq!(r.gauge.open_devices, 1);
}
#[test]
fn actual_fill_refusal_in_correction_then_terminal_preserves_direction_evidence() {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let (tags, pars) = pair_deck(4, true, [1., 1.], [2., 1.]);
    let t = j.import_u64(&tags, &NO).unwrap().0;
    let p = j.import_f64(&pars, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(4, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let zero = j.import_f64(&[0.; 4], &NO).unwrap().0;
    let mut lp = linear(10);
    lp.correction.fill_slots = 9;
    let b = c.snapshot().unwrap();
    let e = j
        .accept_native_mna_general_initial_v1(&mut permit, &s, &zero, 0., lp, policy(), &NO)
        .err()
        .unwrap();
    refused(b, c.snapshot().unwrap());
    let Cause::Direction { progress, .. } = e.cause else {
        panic!("actual correction factor refusal")
    };
    let NativeMnaGeneralDirectionCauseV1::Factor(f) = progress.cause else {
        panic!("actual LU fill refusal")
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
    assert_eq!((f.site.row, f.site.column), (Some(1), Some(2)));
    assert!(progress.original_csc.is_some());
    assert!(progress.negative_rhs.is_some());
    assert!(progress.factor.is_none());
    assert!(progress.solve.is_none());
    assert!(progress.original_audit.is_none());
    assert!(e.directions.last_completed.is_none());
    assert!(e.terminal_factor.is_none());
    let mut lp = linear(10);
    lp.terminal.fill_slots = 9;
    let b = c.snapshot().unwrap();
    let e = j
        .accept_native_mna_general_initial_v1(&mut permit, &s, &zero, 0., lp, policy(), &NO)
        .err()
        .unwrap();
    refused(b, c.snapshot().unwrap());
    let D::Factor(f) = diagnostic(&e) else {
        panic!("actual terminal factor fill refusal")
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
    let q = e.directions.last_completed.unwrap();
    assert_eq!(q.factor.descriptor.fill_insertions, 1);
    assert_eq!(q.solve.progress.audited_rows, 4);
    assert!(e.terminal_factor.is_none());
    assert_eq!(e.canonical.unwrap().matrix.nnz, 9);
    let lp = linear(10);
    let (a, r) = j
        .accept_native_mna_general_initial_v1(&mut permit, &s, &zero, 0., lp, policy(), &NO)
        .unwrap();
    identity(
        &r,
        &a,
        &zero,
        Method::Initial,
        0.,
        None,
        None,
        None,
        1,
        true,
        9,
        1,
        lp,
    );
    assert_eq!(a.as_slice(), [1.; 4]);
    physical(&r, [4., 4., 0., 0., 0., 0.]);
}
