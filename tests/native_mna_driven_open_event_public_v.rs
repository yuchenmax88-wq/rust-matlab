//! Independent N5b2c direct driven-open Event, frozen before implementation.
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
type Receipt = NativeMnaDrivenOpenAcceptanceReceiptV1;
type Cause = NativeMnaDrivenOpenAcceptanceCauseV1;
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
fn context() -> (ResourceContextV1, NativeMnaDrivenOpenPermitV1) {
    let l = limits();
    create_native_mna_driven_open_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
        .unwrap()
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
    s: &NativeMnaDrivenAcceptedStateV1<'_>,
    guess: &PinnedF64V1<'_>,
    method: Method,
    time: f64,
    h: Option<f64>,
    previous: Option<&NativeMnaDrivenAcceptedStateV1<'_>>,
    older: Option<&NativeMnaDrivenAcceptedStateV1<'_>>,
    lineage: u64,
    proof: Proof,
    corrected: bool,
    nnz: u64,
) {
    let a = &r.acceptance.acceptance;
    let d = s.descriptor().state;
    assert_eq!(s.descriptor().program, r.acceptance.program);
    match r.acceptance.sample {
        NativeMnaDrivePwlReceiptV1::Exact(q) => {
            assert_eq!(q.descriptor.program, r.acceptance.program);
            assert_eq!(q.descriptor.target_time_bits, time.to_bits());
        }
        NativeMnaDrivePwlReceiptV1::Interpolated(q) => {
            assert_eq!(q.descriptor.program, r.acceptance.program);
            assert_eq!(q.descriptor.target_time_bits, time.to_bits());
        }
    }
    let e = a.nonlinear.final_eval_descriptor;
    assert_eq!(a.state, d);
    assert_eq!(d.method, method);
    assert_eq!(d.time_bits, time.to_bits());
    assert_eq!(d.h_bits, h.map(f64::to_bits));
    assert_eq!(d.lineage_id, lineage);
    assert_eq!(
        d.step_index,
        previous.map_or(0, |p| p.descriptor().state.step_index + 1)
    );
    assert_eq!(
        d.predecessor_lineage_id,
        previous.map(|p| p.descriptor().state.lineage_id)
    );
    assert_eq!(r.previous_lineage_id, d.predecessor_lineage_id);
    assert_eq!(
        r.older_lineage_id,
        older.map(|p| p.descriptor().state.lineage_id)
    );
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

type EventError = NativeMnaDrivenOpenEventAcceptanceErrorV1;
type EventCause = NativeMnaDrivenOpenEventAcceptanceCauseV1;
fn event_lower(e: &EventError, code: ACode) {
    assert_eq!(e.diagnostics, Progress::default());
    let EventCause::Lower(NativeMnaDrivenEventAcceptanceErrorV1::Lower {
        error:
            NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                error,
                sample: None,
            },
    }) = &e.cause
    else {
        panic!("real old Event bind error")
    };
    assert_eq!(error.stage, Stage::Bind);
    assert!(matches!(error.cause, AC::Input { code: c, .. } if code == c));
}

#[test]
fn rc_event_same_time_signed_zero_distinct_program_restart() {
    let (ctx, mut permit) = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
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
    let vr = j.import_f64(&[-0., -0., -0.], &NO).unwrap().0;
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
    let z = j.import_f64(&[0.25, -0.375], &NO).unwrap().0;
    let zz = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let (i, _) = j
        .accept_native_mna_driven_open_initial_v1(
            &mut permit,
            &s,
            &x,
            &left,
            -0.,
            gm(2),
            policy(),
            &NO,
        )
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let e = j
        .accept_native_mna_driven_open_event_v1(
            &mut permit,
            &s,
            &y,
            &left,
            &left,
            &i,
            gm(2),
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    event_lower(&e, ACode::SameProgram);
    refused(before, ctx.snapshot().unwrap());
    assert_eq!(before.work_spent, ctx.snapshot().unwrap().work_spent);
    let (event, r) = j
        .accept_native_mna_driven_open_event_v1(
            &mut permit,
            &s,
            &y,
            &left,
            &right,
            &i,
            gm(2),
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r.acceptance,
        &event,
        &y,
        Method::Event,
        -0.,
        None,
        Some(&i),
        None,
        2,
        Proof::Singleton,
        false,
        3,
    );
    assert_eq!(r.previous_program, i.descriptor().program);
    assert_eq!(event.as_slice(), [1., -1.5]);
    assert_eq!(i.as_slice(), [1., -2.]);
    assert_eq!(r.acceptance.gauge.open_devices, 1);
    let NativeMnaDrivePwlReceiptV1::Interpolated(q) = r.acceptance.acceptance.sample else {
        panic!("actual PWL")
    };
    assert_eq!(
        (q.descriptor.lower_knot_index, q.descriptor.upper_knot_index),
        (0, 1)
    );
    assert_eq!(q.initialized_values, 1);
    assert_eq!(q.interpolation_work.authorized, 512);
    assert_ne!(q.descriptor.output_owner_id, event.values().owner_id());
    assert_eq!(ctx.snapshot().unwrap().live_owners, before.live_owners);
    ph(
        r.acceptance.acceptance.acceptance.physical.physical,
        [0., 1.5, -1.5, 0., 0.5, 0.],
    );
    assert_eq!(
        r.acceptance.acceptance.acceptance.physical.physical.energy,
        None
    );
    let before = ctx.snapshot().unwrap();
    let e = j
        .accept_native_mna_driven_open_bdf2_v1(
            &mut permit,
            &s,
            &zz,
            &right,
            &event,
            &i,
            2.,
            gm(2),
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    assert_eq!(e.diagnostics, Progress::default());
    assert!(
        matches!(e.cause,Cause::Lower(NativeMnaDrivenAcceptanceErrorV1::Acceptance{error,sample:None}) if matches!(error.cause,AC::Input{code:ACode::InvalidHistoryPhase,..}))
    );
    refused(before, ctx.snapshot().unwrap());
    let (b, r) = j
        .accept_native_mna_driven_open_be_v1(
            &mut permit,
            &s,
            &z,
            &right,
            &event,
            2.,
            gm(2),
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
        Some(&event),
        None,
        3,
        Proof::WeaklyChainedDominant,
        false,
        4,
    );
    assert_eq!(b.as_slice(), [0.25, -0.375]);
    let (b2, r) = j
        .accept_native_mna_driven_open_bdf2_v1(
            &mut permit,
            &s,
            &zz,
            &right,
            &b,
            &event,
            4.,
            gm(2),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(r.previous_lineage_id, Some(3));
    assert_eq!(r.older_lineage_id, Some(2));
    assert_eq!(b2.descriptor().state.lineage_id, 4);
    assert_eq!(b2.as_slice(), [0., 0.]);
}

#[test]
fn inductor_event_current_continuity_and_floating_refusal() {
    let (ctx, mut permit) = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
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
        let times = j.import_f64(&[0., 1.], &NO).unwrap().0;
        let vl = j.import_f64(&[1., 1.], &NO).unwrap().0;
        let vr = j.import_f64(&[0., 0.], &NO).unwrap().0;
        let left = j
            .bind_native_mna_drive_program_v3(&s, &o, &times, &vl, &NO)
            .unwrap()
            .0;
        let right = j
            .bind_native_mna_drive_program_v3(&s, &o, &times, &vr, &NO)
            .unwrap()
            .0;
        let x = j.import_f64(&initial, &NO).unwrap().0;
        let y = j.import_f64(&expected, &NO).unwrap().0;
        let (i, _) = j
            .accept_native_mna_driven_open_initial_v1(
                &mut permit,
                &s,
                &x,
                &left,
                0.,
                gm(2),
                policy(),
                &NO,
            )
            .unwrap();
        let before = ctx.snapshot().unwrap();
        let result = j.accept_native_mna_driven_open_event_v1(
            &mut permit,
            &s,
            &y,
            &left,
            &right,
            &i,
            gm(2),
            policy(),
            &NO,
        );
        if fixed {
            let (e, r) = result.unwrap();
            assert_eq!(e.as_slice(), expected);
            assert_eq!(r.previous_program, i.descriptor().program);
            assert_eq!(
                e.descriptor().state.predecessor_lineage_id,
                Some(i.descriptor().state.lineage_id)
            );
            assert_eq!(
                r.acceptance.rank.outcome,
                Rank::Proven {
                    proof: Proof::Singleton
                }
            );
            ph(
                r.acceptance.acceptance.acceptance.physical.physical,
                [0., 1., 0., -1., 0., 0.5],
            );
            assert_eq!(
                r.acceptance.acceptance.acceptance.physical.physical.energy,
                None
            );
        } else {
            let error = result.err().unwrap();
            assert!(matches!(
                error.cause,
                EventCause::Diagnostic {
                    cause: Diagnostic::Floating,
                    ..
                }
            ));
            assert!(matches!(
                error.diagnostics.gauge.unwrap().outcome,
                Gauge::Floating { .. }
            ));
            assert!(error.diagnostics.canonical.is_none() && error.diagnostics.rank.is_none());
            refused(before, ctx.snapshot().unwrap());
        }
        assert_eq!(i.as_slice(), initial);
    }
}

#[test]
fn actual_rank_loss_unproven_and_physical_refusal() {
    let (ctx, mut permit) = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    // Constant G=1 and self-controlled G=-1; right opening removes final positive diagonal.
    // Alternatively full rank but unproven cross-controlled two-row case.
    for (n, t, p, ord, expected) in [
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
            vec![1., 1., 2., 1., 2., 2.],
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
    ] {
        let t = j.import_u64(&t, &NO).unwrap().0;
        let p = j.import_f64(&p, &NO).unwrap().0;
        let src = j.bind_native_mna_source_v2(n, &t, &p, &NO).unwrap();
        let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let o = j.import_u64(&ord, &NO).unwrap().0;
        let times = j.import_f64(&[0., 1.], &NO).unwrap().0;
        let vl = j.import_f64(&vec![2.; 2 * ord.len()], &NO).unwrap().0;
        let vr = j.import_f64(&vec![0.; 2 * ord.len()], &NO).unwrap().0;
        let left = j
            .bind_native_mna_drive_program_v3(&s, &o, &times, &vl, &NO)
            .unwrap()
            .0;
        let right = j
            .bind_native_mna_drive_program_v3(&s, &o, &times, &vr, &NO)
            .unwrap()
            .0;
        let x = j.import_f64(&vec![0.; n as usize], &NO).unwrap().0;
        let bad = j.import_f64(&vec![1.; n as usize], &NO).unwrap().0;
        let (i, _) = j
            .accept_native_mna_driven_open_initial_v1(
                &mut permit,
                &s,
                &x,
                &left,
                0.,
                gm(n),
                policy(),
                &NO,
            )
            .unwrap();
        let mut pol = policy();
        if expected == 2 {
            pol.tolerance.absolute_a = 2.;
        }
        let before = ctx.snapshot().unwrap();
        let error = j
            .accept_native_mna_driven_open_event_v1(
                &mut permit,
                &s,
                if expected == 2 { &bad } else { &x },
                &left,
                &right,
                &i,
                gm(n),
                pol,
                &NO,
            )
            .err()
            .unwrap();
        refused(before, ctx.snapshot().unwrap());
        assert!(matches!(
            error.diagnostics.gauge.unwrap().outcome,
            Gauge::Referenced { .. }
        ));
        let rank = error.diagnostics.rank.unwrap();
        assert_eq!(error.diagnostics.canonical.unwrap().matrix, rank.matrix);
        match expected {
            0 => {
                assert!(matches!(
                    error.cause,
                    EventCause::Diagnostic {
                        cause: Diagnostic::SingularWitness,
                        ..
                    }
                ));
                assert!(matches!(rank.outcome, Rank::SingularWitness { .. }));
            }
            1 => {
                assert!(matches!(
                    error.cause,
                    EventCause::Diagnostic {
                        cause: Diagnostic::Unproven,
                        ..
                    }
                ));
                assert!(matches!(
                    rank.outcome,
                    Rank::Unproven {
                        code: NativeCscRankUnprovenCodeV1::NotWeaklyDominant,
                        ..
                    }
                ));
            }
            _ => {
                assert_eq!(
                    rank.outcome,
                    Rank::Proven {
                        proof: Proof::Singleton
                    }
                );
                assert!(
                    matches!(error.cause,EventCause::Lower(NativeMnaDrivenEventAcceptanceErrorV1::Lower{error:NativeMnaDrivenAcceptanceErrorV1::Acceptance{error,sample:Some(_)}}) if error.stage==Stage::Physical && matches!(error.cause,AC::Physical(_)))
                );
            }
        }
        // Separate owner, same numerical values as left; refusal did not consume next lineage.
        let recover_vals = j.import_f64(&vec![2.; 2 * ord.len()], &NO).unwrap().0;
        let recover = j
            .bind_native_mna_drive_program_v3(&s, &o, &times, &recover_vals, &NO)
            .unwrap()
            .0;
        let (e, r) = j
            .accept_native_mna_driven_open_event_v1(
                &mut permit,
                &s,
                &x,
                &left,
                &recover,
                &i,
                gm(n),
                policy(),
                &NO,
            )
            .unwrap();
        assert_eq!(
            e.descriptor().state.lineage_id,
            i.descriptor().state.lineage_id + 1
        );
        assert_eq!(r.previous_program, i.descriptor().program);
        assert!(e.as_slice().iter().all(|v| *v == 0.));
    }
}

#[test]
#[ignore = "actual 100k selected-zero connected same-time Event"]
fn actual_100k_connected_event() {
    const N: u64 = 100_000;
    let (ctx, mut permit) = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let mut t = Vec::new();
    let mut p = Vec::new();
    let mut ord = Vec::new();
    for k in 0..N {
        t.extend([10, k, k + 1, X, X, 10, k, N, X, X]);
        p.extend([1., 1.]);
        ord.push(2 * k + 1);
    }
    let t = j.import_u64(&t, &NO).unwrap().0;
    let p = j.import_f64(&p, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(N, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&ord, &NO).unwrap().0;
    let times = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let vl = j.import_f64(&vec![1.; 2 * N as usize], &NO).unwrap().0;
    let vr = j.import_f64(&vec![-0.; 2 * N as usize], &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v3(&s, &o, &times, &vl, &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v3(&s, &o, &times, &vr, &NO)
        .unwrap()
        .0;
    let x = j.import_f64(&vec![0.; N as usize], &NO).unwrap().0;
    let (i, _) = j
        .accept_native_mna_driven_open_initial_v1(
            &mut permit,
            &s,
            &x,
            &left,
            1.,
            gm(N),
            policy(),
            &NO,
        )
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let (e, r) = j
        .accept_native_mna_driven_open_event_v1(
            &mut permit,
            &s,
            &x,
            &left,
            &right,
            &i,
            gm(N),
            policy(),
            &NO,
        )
        .unwrap();
    identity(
        &r.acceptance,
        &e,
        &x,
        Method::Event,
        1.,
        None,
        Some(&i),
        None,
        2,
        Proof::WeaklyChainedDominant,
        false,
        3 * N - 2,
    );
    assert_eq!(r.previous_program, i.descriptor().program);
    let r = r.acceptance;
    assert_eq!(
        (
            r.gauge.records_scanned,
            r.gauge.open_devices,
            r.gauge.constraint_edges,
            r.gauge.merged_edges,
            r.gauge.checked_nodes
        ),
        (2 * N, N, N, N, N)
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
    let NativeMnaDrivePwlReceiptV1::Interpolated(q) = r.acceptance.sample else {
        panic!("actual PWL")
    };
    assert_eq!(q.initialized_values, N);
    assert_eq!(q.interpolation_work.authorized, 512 * u128::from(N));
    assert_ne!(q.descriptor.output_owner_id, e.values().owner_id());
    assert!(e.as_slice().iter().all(|v| *v == 0.) && i.as_slice().iter().all(|v| *v == 0.));
    assert_eq!(ctx.snapshot().unwrap().live_owners, before.live_owners);
    clean(before, ctx.snapshot().unwrap());
    ph(r.acceptance.acceptance.physical.physical, [0.; 6]);
    assert_eq!(r.acceptance.acceptance.physical.physical.energy, None);
}
