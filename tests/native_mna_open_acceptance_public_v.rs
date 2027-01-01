//! Independent N5b1b2 actual direct open-aware acceptance, finite represented proof.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 512 << 20,
        work_credits: 2_000_000_000,
        payload_bytes: 64 << 20,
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
        a.is_finite() && (a - b).abs() <= 64. * f64::EPSILON * b.abs().max(1.),
        "{a:?} != {b:?}"
    );
}
fn ph(p: NativeMnaPhysicalReceiptV1, w: [f64; 6]) {
    for (a, b) in [
        p.source_delivered_w,
        p.resistor_absorbed_w,
        p.capacitor_absorbed_w,
        p.inductor_absorbed_w,
        p.capacitor_stored_j,
        p.inductor_stored_j,
    ]
    .into_iter()
    .zip(w)
    {
        near(a, b);
    }
    assert!(
        p.max_kcl_relative <= 64. * f64::EPSILON
            && p.max_storage_relative <= 64. * f64::EPSILON
            && p.max_voltage_source_relative <= 64. * f64::EPSILON
    );
    assert!(
        p.power_balance_w.abs() <= 64. * f64::EPSILON * w[..4].iter().map(|x| x.abs()).sum::<f64>()
    );
}
type Receipt = NativeMnaOpenAcceptanceReceiptV1;
type Error = NativeMnaOpenAcceptanceErrorV1;
type Cause = NativeMnaOpenAcceptanceCauseV1;
type Diagnostic = NativeMnaOpenDiagnosticCauseV1;
type Progress = NativeMnaOpenDiagnosticProgressV1;
type Method = NativeMnaEvaluationMethodV1;
type Gauge = NativeMnaVoltageGaugeOutcomeV1;
type Rank = NativeCscRankOutcomeV1;
type Proof = NativeCscRankProofV1;
type ACode = NativeMnaInitialAcceptanceCodeV1;
type AC = NativeMnaInitialAcceptanceCauseV1;
type Stage = NativeMnaInitialAcceptanceStageV1;
type Disp = NativeMnaInitialAcceptanceDispositionV1;
fn context() -> (ResourceContextV1, NativeMnaOpenPermitV1) {
    let l = limits();
    create_native_mna_open_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap()
}
fn clean(before: ResourceContextSnapshotV1, after: ResourceContextSnapshotV1) {
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(after.pending_bytes, before.pending_bytes);
    assert_eq!(after.payload_spent, before.payload_spent);
}
fn refused(before: ResourceContextSnapshotV1, after: ResourceContextSnapshotV1) {
    clean(before, after);
    assert_eq!(after.live_owners, before.live_owners);
    assert_eq!(after.live_pin_slots, before.live_pin_slots);
    assert_eq!(after.committed_bytes, before.committed_bytes);
}
#[allow(clippy::too_many_arguments)]
fn identity(
    r: &Receipt,
    s: &NativeMnaAcceptedStateV1<'_>,
    guess: &PinnedF64V1<'_>,
    method: Method,
    time: f64,
    h: Option<f64>,
    previous: Option<&NativeMnaAcceptedStateV1<'_>>,
    older: Option<&NativeMnaAcceptedStateV1<'_>>,
    lineage: u64,
    proof: Proof,
    corrected: bool,
    nnz: u64,
) {
    let a = &r.acceptance;
    let d = s.descriptor();
    let e = a.nonlinear.final_eval_descriptor;
    assert_eq!(a.state, d);
    assert_eq!(d.method, method);
    assert_eq!(d.time_bits, time.to_bits());
    assert_eq!(d.h_bits, h.map(f64::to_bits));
    assert_eq!(d.lineage_id, lineage);
    assert_eq!(
        d.step_index,
        previous.map_or(0, |p| p.descriptor().step_index + 1)
    );
    assert_eq!(
        d.predecessor_lineage_id,
        previous.map(|p| p.descriptor().lineage_id)
    );
    assert_eq!(r.previous_lineage_id, d.predecessor_lineage_id);
    assert_eq!(r.older_lineage_id, older.map(|p| p.descriptor().lineage_id));
    let history = [
        previous.map(|p| p.values().owner_id()),
        older.map(|p| p.values().owner_id()),
    ];
    assert_eq!(e.history_owner_ids, history);
    assert_eq!(a.physical.history_owner_ids, history);
    assert_eq!(e.source, d.source);
    assert_eq!(e.structure_owner_ids, d.structure_owner_ids);
    assert_eq!(e.mode, method);
    assert_eq!(e.x_owner_id, d.x_owner_id);
    assert_eq!(s.values().owner_id(), d.x_owner_id);
    assert_eq!(a.initial_evaluation.descriptor.x_owner_id, guess.owner_id());
    assert_eq!(a.nonlinear.initial_x_owner_id, guess.owner_id());
    assert_eq!(a.nonlinear.final_x_owner_id, d.x_owner_id);
    assert!(matches!(r.gauge.outcome, Gauge::Referenced { .. }));
    assert_eq!(r.gauge.descriptor, e);
    assert_eq!(a.physical.descriptor, e);
    assert_eq!(r.canonical.matrix, r.rank.matrix);
    assert_eq!(
        r.canonical.matrix.shape,
        CscShapeV1 {
            rows: d.source.unknowns,
            cols: d.source.unknowns
        }
    );
    assert_eq!(r.canonical.matrix.nnz, nnz);
    assert_eq!(e.numeric_nnz, nnz);
    assert_eq!(
        [r.canonical.matrix.ptr_owner, r.canonical.matrix.row_owner],
        e.numeric_coordinate_owner_ids
    );
    assert_eq!(r.canonical.matrix.value_owner, e.output_owner_ids[2]);
    let n = u128::from(d.source.unknowns);
    assert_eq!(r.canonical.prepaid, 2 * (n + 1) + n + 4 * u128::from(nnz));
    assert_eq!(r.rank.outcome, Rank::Proven { proof });
    assert_eq!(a.time_validation.authorized, 64);
    assert_eq!(a.publication.authorized, 64);
    assert_eq!(
        a.disposition,
        if corrected {
            Disp::MovedCorrected
        } else {
            Disp::RepinnedAdequate
        }
    );
    if corrected {
        assert_ne!(s.values().owner_id(), guess.owner_id());
        assert!(a.nonlinear.counts.accepted_iterations > 0);
    } else {
        assert_eq!(s.values().owner_id(), guess.owner_id());
        assert_eq!(a.nonlinear.counts.accepted_iterations, 0);
    }
}
fn completed(e: &Error) -> &NativeMnaInitialAcceptanceCompletedV1 {
    match &e.cause {
        Cause::Diagnostic {
            completed,
            cause: _,
        } => completed,
        Cause::Lower(l) => &l.completed,
    }
}
fn diagnostic(e: &Error) -> &Diagnostic {
    match &e.cause {
        Cause::Diagnostic { cause, .. } => cause,
        _ => panic!("expected actual diagnostic denial"),
    }
}
fn assert_terminal_stop(e: &Error) {
    assert!(completed(e).nonlinear.is_some());
    assert!(completed(e).physical.is_none());
}
#[inline(never)]
fn lower(e: &Error, code: ACode, stage: Stage) {
    assert_eq!(e.diagnostics, Progress::default());
    let Cause::Lower(l) = &e.cause else {
        panic!("expected actual lower error")
    };
    assert_eq!(l.stage, stage);
    assert!(matches!(l.cause,AC::Input{code:c,..}if c==code));
}
#[test]
fn exact_rc_open_initial_be_bdf2_and_real_history_refusals() {
    let (ctx, mut permit) = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let t = j
        .import_u64(&[10, 0, 1, X, X, 4, 0, 1, X, X, 10, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[1.5, 1., 1., -0.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let x0 = j.import_f64(&[1., -1.5], &NO).unwrap().0;
    let x1 = j.import_f64(&[0.25, -0.375], &NO).unwrap().0;
    let x2 = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let (i, r) = j
        .accept_native_mna_open_initial_v1(&mut permit, &s, &x0, 0., gm(2), policy(), &NO)
        .unwrap();
    clean(before, ctx.snapshot().unwrap());
    identity(
        &r,
        &i,
        &x0,
        Method::Initial,
        0.,
        None,
        None,
        None,
        1,
        Proof::Singleton,
        false,
        3,
    );
    assert_eq!(i.as_slice(), [1., -1.5]);
    assert_eq!(r.gauge.open_devices, 1);
    assert_eq!(r.rank.peeled, 2);
    ph(r.acceptance.physical.physical, [0., 1.5, -1.5, 0., 0.5, 0.]);
    assert_eq!(r.acceptance.physical.physical.energy, None);
    let before = ctx.snapshot().unwrap();
    let e = j
        .accept_native_mna_open_bdf2_v1(&mut permit, &s, &x2, &i, &i, 2., gm(2), policy(), &NO)
        .err()
        .unwrap();
    lower(&e, ACode::InvalidHistoryPhase, Stage::Bind);
    refused(before, ctx.snapshot().unwrap());
    let before = ctx.snapshot().unwrap();
    let e = j
        .accept_native_mna_open_be_v1(&mut permit, &s, &x1, &i, 0., gm(2), policy(), &NO)
        .err()
        .unwrap();
    lower(&e, ACode::NonIncreasingTime, Stage::ValidateTime);
    refused(before, ctx.snapshot().unwrap());
    let before = ctx.snapshot().unwrap();
    let (b, r) = j
        .accept_native_mna_open_be_v1(&mut permit, &s, &x1, &i, 2., gm(2), policy(), &NO)
        .unwrap();
    clean(before, ctx.snapshot().unwrap());
    identity(
        &r,
        &b,
        &x1,
        Method::BackwardEuler,
        2.,
        Some(2.),
        Some(&i),
        None,
        2,
        Proof::WeaklyChainedDominant,
        false,
        4,
    );
    assert_eq!(b.as_slice(), [0.25, -0.375]);
    assert_eq!(
        (r.rank.peeled, r.rank.strict_rows, r.rank.reached_rows),
        (0, 2, 2)
    );
    ph(
        r.acceptance.physical.physical,
        [0., 3. / 32., -3. / 32., 0., 1. / 32., 0.],
    );
    let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = r.acceptance.physical.physical.energy
    else {
        panic!("BE energy")
    };
    assert_eq!(
        (
            e.source_work_j,
            e.resistor_work_j,
            e.capacitor_change_j,
            e.capacitor_be_damping_j,
            e.energy_balance_j
        ),
        (0., 3. / 16., -15. / 32., 9. / 32., 0.)
    );
    let before = ctx.snapshot().unwrap();
    let e = j
        .accept_native_mna_open_bdf2_v1(&mut permit, &s, &x2, &b, &b, 4., gm(2), policy(), &NO)
        .err()
        .unwrap();
    lower(&e, ACode::WrongPredecessor, Stage::Bind);
    refused(before, ctx.snapshot().unwrap());
    let before = ctx.snapshot().unwrap();
    let e = j
        .accept_native_mna_open_bdf2_v1(&mut permit, &s, &x2, &b, &i, 1000., gm(2), policy(), &NO)
        .err()
        .unwrap();
    assert_eq!(e.diagnostics, Progress::default());
    let Cause::Lower(e) = e.cause else {
        panic!("typed lower ratio refusal")
    };
    assert!(matches!(
        e.cause,
        AC::Evaluation(NativeMnaModeEvaluationErrorV1 {
            error: NativeMnaErrorV1::Input {
                code: NativeMnaInputCodeV1::StepRatioOutOfRange,
                ..
            },
            ..
        })
    ));
    refused(before, ctx.snapshot().unwrap());
    let before = ctx.snapshot().unwrap();
    let (z, r) = j
        .accept_native_mna_open_bdf2_v1(&mut permit, &s, &x2, &b, &i, 4., gm(2), policy(), &NO)
        .unwrap();
    clean(before, ctx.snapshot().unwrap());
    identity(
        &r,
        &z,
        &x2,
        Method::Bdf2,
        4.,
        Some(2.),
        Some(&b),
        Some(&i),
        3,
        Proof::WeaklyChainedDominant,
        false,
        4,
    );
    assert_eq!(z.as_slice(), [0., 0.]);
    assert_eq!(
        (r.rank.peeled, r.rank.strict_rows, r.rank.reached_rows),
        (0, 2, 2)
    );
    ph(r.acceptance.physical.physical, [0.; 6]);
    let Some(NativeRlcIntervalEnergyV1::Bdf2(e)) = r.acceptance.physical.physical.energy else {
        panic!("BDF2 energy")
    };
    assert_eq!(
        (
            e.source_work_j,
            e.resistor_work_j,
            e.capacitor_change_j,
            e.capacitor_discrete_defect_j,
            e.capacitor_g_change_j,
            e.capacitor_g_dissipation_j
        ),
        (0., 0., -1. / 32., 1. / 32., -1. / 16., 1. / 16.)
    );
    assert_eq!(i.as_slice(), [1., -1.5]);
    assert_eq!(b.as_slice(), [0.25, -0.375]);
}
#[test]
fn real_corrected_scalar_all_three_modes_have_exact_terminal_proof() {
    let (ctx, mut permit) = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let t = j
        .import_u64(&[10, 0, 1, X, X, 2, 1, 0, X, X, 10, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[1., 1., 0.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let x = j.import_f64(&[0.], &NO).unwrap().0;
    let (i, r) = j
        .accept_native_mna_open_initial_v1(&mut permit, &s, &x, 0., gm(1), policy(), &NO)
        .unwrap();
    identity(
        &r,
        &i,
        &x,
        Method::Initial,
        0.,
        None,
        None,
        None,
        1,
        Proof::Singleton,
        true,
        1,
    );
    assert_eq!(i.as_slice(), [1.]);
    ph(r.acceptance.physical.physical, [1., 1., 0., 0., 0., 0.]);
    let (b, r) = j
        .accept_native_mna_open_be_v1(&mut permit, &s, &x, &i, 1., gm(1), policy(), &NO)
        .unwrap();
    identity(
        &r,
        &b,
        &x,
        Method::BackwardEuler,
        1.,
        Some(1.),
        Some(&i),
        None,
        2,
        Proof::Singleton,
        true,
        1,
    );
    assert_eq!(b.as_slice(), [1.]);
    ph(r.acceptance.physical.physical, [1., 1., 0., 0., 0., 0.]);
    let (z, r) = j
        .accept_native_mna_open_bdf2_v1(&mut permit, &s, &x, &b, &i, 2., gm(1), policy(), &NO)
        .unwrap();
    identity(
        &r,
        &z,
        &x,
        Method::Bdf2,
        2.,
        Some(1.),
        Some(&b),
        Some(&i),
        3,
        Proof::Singleton,
        true,
        1,
    );
    assert_eq!(z.as_slice(), [1.]);
    ph(r.acceptance.physical.physical, [1., 1., 0., 0., 0., 0.]);
    assert_eq!(x.as_slice(), [0.]);
}
#[test]
fn real_floating_singular_and_physical_refusal_do_not_consume_lineage() {
    let (ctx, mut permit) = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[0.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let x = j.import_f64(&[0.], &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let error = j
        .accept_native_mna_open_initial_v1(&mut permit, &s, &x, 0., gm(1), policy(), &NO)
        .err()
        .unwrap();
    refused(before, ctx.snapshot().unwrap());
    assert!(matches!(diagnostic(&error), Diagnostic::Floating));
    assert_terminal_stop(&error);
    assert_eq!(
        error.diagnostics.gauge.unwrap().outcome,
        Gauge::Floating {
            node: 0,
            component_root: 0,
            ground_root: 1
        }
    );
    assert!(error.diagnostics.canonical.is_none() && error.diagnostics.rank.is_none());
    let t = j
        .import_u64(&[1, 0, 1, X, X, 1, 0, 1, X, X, 10, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[0., 0., 0.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let x = j.import_f64(&[0.; 3], &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let error = j
        .accept_native_mna_open_initial_v1(&mut permit, &s, &x, 0., gm(3), policy(), &NO)
        .err()
        .unwrap();
    refused(before, ctx.snapshot().unwrap());
    assert!(matches!(diagnostic(&error), Diagnostic::SingularWitness));
    assert_terminal_stop(&error);
    assert!(matches!(
        error.diagnostics.gauge.unwrap().outcome,
        Gauge::Referenced { .. }
    ));
    let rank = error.diagnostics.rank.unwrap();
    assert_eq!(error.diagnostics.canonical.unwrap().matrix, rank.matrix);
    assert_eq!(rank.peeled, 0);
    let Rank::SingularWitness {
        code: NativeCscRankSingularCodeV1::ReducedEmptyRow,
        site,
    } = rank.outcome
    else {
        panic!("actual reduced empty row")
    };
    assert_eq!(
        (site.row, site.column, site.slot),
        (Some(2), Some(0), Some(1))
    );
    let t = j
        .import_u64(&[10, 0, 1, X, X, 10, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[1., 0.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let bad = j.import_f64(&[1.], &NO).unwrap().0;
    let x = j.import_f64(&[0.], &NO).unwrap().0;
    let mut loose = policy();
    loose.tolerance.absolute_a = 2.;
    let before = ctx.snapshot().unwrap();
    let error = j
        .accept_native_mna_open_initial_v1(&mut permit, &s, &bad, 0., gm(1), loose, &NO)
        .err()
        .unwrap();
    refused(before, ctx.snapshot().unwrap());
    let Cause::Lower(l) = &error.cause else {
        panic!("physical rejection after actual rank")
    };
    assert_eq!(l.stage, Stage::Physical);
    assert!(matches!(l.cause, AC::Physical(_)));
    assert_terminal_stop(&error);
    assert!(matches!(
        error.diagnostics.gauge.unwrap().outcome,
        Gauge::Referenced { .. }
    ));
    assert_eq!(
        error.diagnostics.rank.unwrap().outcome,
        Rank::Proven {
            proof: Proof::Singleton
        }
    );
    assert_eq!(
        error.diagnostics.canonical.unwrap().matrix,
        error.diagnostics.rank.unwrap().matrix
    );
    let (accepted, r) = j
        .accept_native_mna_open_initial_v1(&mut permit, &s, &x, 0., gm(1), policy(), &NO)
        .unwrap();
    identity(
        &r,
        &accepted,
        &x,
        Method::Initial,
        0.,
        None,
        None,
        None,
        1,
        Proof::Singleton,
        false,
        1,
    );
}
#[test]
fn real_full_rank_unproven_be_then_h2_retries_same_token() {
    let (ctx, mut permit) = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let t = j
        .import_u64(
            &[10, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X, 10, 0, 1, X, X],
            &NO,
        )
        .unwrap()
        .0;
    let p = j.import_f64(&[1., 1., 1., 1., 0.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let x = j.import_f64(&[1., 0.], &NO).unwrap().0;
    let (i, _) = j
        .accept_native_mna_open_initial_v1(&mut permit, &s, &x, 0., gm(2), policy(), &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let e = j
        .accept_native_mna_open_be_v1(&mut permit, &s, &x, &i, 1., gm(2), policy(), &NO)
        .err()
        .unwrap();
    refused(before, ctx.snapshot().unwrap());
    assert!(matches!(diagnostic(&e), Diagnostic::Unproven));
    assert_terminal_stop(&e);
    let rank = e.diagnostics.rank.unwrap();
    assert!(matches!(
        rank.outcome,
        Rank::Unproven {
            code: NativeCscRankUnprovenCodeV1::UnreachableStrictRow,
            ..
        }
    ));
    assert_eq!(
        (rank.peeled, rank.strict_rows, rank.reached_rows),
        (0, 0, 0)
    );
    assert_eq!(rank.matrix, e.diagnostics.canonical.unwrap().matrix);
    let (b, r) = j
        .accept_native_mna_open_be_v1(&mut permit, &s, &x, &i, 2., gm(2), policy(), &NO)
        .unwrap();
    identity(
        &r,
        &b,
        &x,
        Method::BackwardEuler,
        2.,
        Some(2.),
        Some(&i),
        None,
        2,
        Proof::WeaklyChainedDominant,
        false,
        4,
    );
    assert_eq!((r.rank.strict_rows, r.rank.reached_rows), (1, 2));
    assert_eq!(i.as_slice(), [1., 0.]);
    assert_eq!(b.as_slice(), [1., 0.]);
}
#[test]
fn wrong_context_permit_and_old_path_still_refuses_open() {
    let (ctx, mut permit) = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let (_, mut foreign) = context();
    let t = j
        .import_u64(&[10, 0, 1, X, X, 10, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[1., 0.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let x = j.import_f64(&[0.], &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let e = j
        .accept_native_mna_open_initial_v1(&mut foreign, &s, &x, 0., gm(1), policy(), &NO)
        .err()
        .unwrap();
    assert_eq!(e.diagnostics, Progress::default());
    let Cause::Lower(e) = e.cause else {
        panic!("wrong context before proof")
    };
    assert_eq!(e.stage, Stage::Entry);
    assert!(matches!(e.cause, AC::WrongPermitContext));
    assert_eq!(ctx.snapshot().unwrap(), before);
    let (a, _) = j
        .accept_native_mna_open_initial_v1(&mut permit, &s, &x, 0., gm(1), policy(), &NO)
        .unwrap();
    assert_eq!(a.descriptor().lineage_id, 1);
    let recompiled = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let before = ctx.snapshot().unwrap();
    let e = j
        .accept_native_mna_open_be_v1(&mut permit, &recompiled, &x, &a, 1., gm(1), policy(), &NO)
        .err()
        .unwrap();
    lower(&e, ACode::WrongSource, Stage::Bind);
    assert_eq!(ctx.snapshot().unwrap(), before);
    let (b, r) = j
        .accept_native_mna_open_be_v1(&mut permit, &s, &x, &a, 1., gm(1), policy(), &NO)
        .unwrap();
    identity(
        &r,
        &b,
        &x,
        Method::BackwardEuler,
        1.,
        Some(1.),
        Some(&a),
        None,
        2,
        Proof::Singleton,
        false,
        1,
    );
    let l = limits();
    let (old, mut p0) =
        create_native_mna_transient_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = old.open_job(l, &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[0.], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let a = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&[0.], &NO).unwrap().0;
    let before = old.snapshot().unwrap();
    let e = j
        .accept_native_mna_initial_v1(&mut p0, &a, &x, 0., gm(1), policy(), &NO)
        .err()
        .unwrap();
    assert_eq!(e.stage, Stage::Bind);
    assert!(matches!(
        e.cause,
        AC::Input {
            code: ACode::OpenAdmissionRequired,
            ..
        }
    ));
    assert_eq!(old.snapshot().unwrap(), before);
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let a = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let (state, _) = j
        .accept_native_mna_initial_v1(&mut p0, &a, &x, 0., gm(1), policy(), &NO)
        .unwrap();
    assert_eq!(state.descriptor().lineage_id, 1);
}
#[test]
#[ignore = "actual connected 100k sparse open-aware acceptance gate"]
fn actual_connected_100k_open_aware_rank_and_accepted_state() {
    const N: u64 = 100_000;
    let (ctx, mut permit) = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let mut t = Vec::new();
    let mut p = Vec::new();
    for i in 0..N - 1 {
        t.extend([10, i, i + 1, X, X]);
        p.push(1.);
    }
    t.extend([10, N - 1, N, X, X, 2, N, N - 1, X, X, 10, 0, N, X, X]);
    p.extend([1., 1., -0.]);
    let t = j.import_u64(&t, &NO).unwrap().0;
    let p = j.import_f64(&p, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(N, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let x = j.import_f64(&vec![1.; N as usize], &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let (accepted, r) = j
        .accept_native_mna_open_initial_v1(&mut permit, &s, &x, 0., gm(N), policy(), &NO)
        .unwrap();
    clean(before, ctx.snapshot().unwrap());
    identity(
        &r,
        &accepted,
        &x,
        Method::Initial,
        0.,
        None,
        None,
        None,
        1,
        Proof::WeaklyChainedDominant,
        false,
        3 * N - 2,
    );
    assert!(accepted.as_slice().iter().all(|v| *v == 1.));
    assert_eq!(r.gauge.outcome, Gauge::Referenced { ground_root: 0 });
    assert_eq!(
        (
            r.gauge.records_scanned,
            r.gauge.open_devices,
            r.gauge.constraint_edges,
            r.gauge.merged_edges,
            r.gauge.checked_nodes
        ),
        (N + 2, 1, N, N, N)
    );
    assert_eq!(
        (
            r.rank.peeled,
            r.rank.remaining,
            r.rank.strict_rows,
            r.rank.reached_rows
        ),
        (0, N, 1, N)
    );
    assert_eq!(
        r.rank.work.authorized,
        u128::from(64 + 38 * N + 16 * (3 * N - 2))
    );
    ph(r.acceptance.physical.physical, [1., 1., 0., 0., 0., 0.]);
    assert_eq!(r.acceptance.physical.physical.energy, None);
}
