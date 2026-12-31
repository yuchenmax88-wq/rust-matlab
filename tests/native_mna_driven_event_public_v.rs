//! Independently preregistered exact rational same-time MNA Event tests.
//! No continuous root, impulse, reset, or elapsed-energy claim.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type Stage = NativeMnaInitialAcceptanceStageV1;
type Cause = NativeMnaInitialAcceptanceCauseV1;
type Operand = NativeMnaInitialAcceptanceOperandV1;
type Code = NativeMnaInitialAcceptanceCodeV1;
type Err = NativeMnaDrivenEventAcceptanceErrorV1;
type DrivenErr = NativeMnaDrivenAcceptanceErrorV1;
type Method = NativeMnaEvaluationMethodV1;
type Unit = NativeMnaResidualUnitV1;
fn caps() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 1_000_000_000,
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
        restart: n,
        max_iterations: 4 * n,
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
        max_accepted_iterations: 4,
        max_backtracks_per_direction: 2,
    }
}
fn near(a: f64, b: f64) {
    assert!(
        a.is_finite() && (a - b).abs() <= 64. * f64::EPSILON * b.abs(),
        "{a:?} != {b:?}"
    );
}
fn input(e: &DrivenErr, stage: Stage, operand: Operand, code: Code) {
    let DrivenErr::Acceptance {
        error,
        sample: None,
    } = e
    else {
        panic!("{e:?}")
    };
    assert_eq!(error.stage, stage);
    assert!(
        matches!(&error.cause, Cause::Input {operand: a, code: b, ..} if *a == operand && *b == code),
        "{e:?}"
    );
}
fn event_input(e: &Err, operand: Operand, code: Code) {
    let Err::Lower { error } = e else {
        panic!("{e:?}")
    };
    input(error, Stage::Bind, operand, code);
}
fn physical(p: NativeMnaPhysicalReceiptV1, expected: [f64; 6]) {
    for (a, b) in [
        p.source_delivered_w,
        p.resistor_absorbed_w,
        p.capacitor_absorbed_w,
        p.inductor_absorbed_w,
        p.capacitor_stored_j,
        p.inductor_stored_j,
    ]
    .into_iter()
    .zip(expected)
    {
        near(a, b);
    }
    assert!(p.max_kcl_relative <= 64. * f64::EPSILON);
    assert!(p.max_storage_relative <= 64. * f64::EPSILON);
    assert!(p.max_voltage_source_relative <= 64. * f64::EPSILON);
    assert!(p.power_balance_w.abs() <= 64. * f64::EPSILON * expected[0].abs());
}
#[test]
fn public_n4c1_exact_non_ground_event_and_restart() {
    let l = caps();
    let (ctx, mut permit) =
        create_native_mna_driven_event_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    // Authored source values equal RIGHT at t=1 solely for direct undriven F/J
    // inspection. Actual left and right accepted states use genuine drive owners.
    let records = job
        .import_u64(
            &[
                1, 0, 2, X, X, 0, 1, 2, X, X, 4, 0, 1, X, X, 5, 0, 2, X, X, 2, 2, 1, X, X,
            ],
            &NO,
        )
        .unwrap()
        .0;
    let params = job
        .import_f64(&[3., 1., 1., 0., 1., 0., 1.], &NO)
        .unwrap()
        .0;
    let src = job
        .bind_native_mna_source_v1(2, &records, &params, &NO)
        .unwrap();
    let s = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = job.import_u64(&[0, 4], &NO).unwrap().0;
    let tl = job.import_f64(&[0., 1.], &NO).unwrap().0;
    let vl = job.import_f64(&[2., 0., 2., 0.], &NO).unwrap().0;
    let (left, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &tl, &vl, &NO)
        .unwrap();
    let tr = job.import_f64(&[0., 2., 3.], &NO).unwrap().0;
    let vr = job.import_f64(&[2., -1., 4., 3., 4., 3.], &NO).unwrap().0;
    let (right, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &tr, &vr, &NO)
        .unwrap();
    let te = job.import_f64(&[1., 2., 3.], &NO).unwrap().0;
    let ve = job.import_f64(&[3., 1., 4., 3., 4., 3.], &NO).unwrap().0;
    let (exact_right, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &te, &ve, &NO)
        .unwrap();
    let g0 = job.import_f64(&[2., 2., -2., 2., 0.], &NO).unwrap().0;
    let g1 = job.import_f64(&[2., 1., -3., 1., 2.], &NO).unwrap().0;
    let ge = job.import_f64(&[3., 2., -3., 1., 2.], &NO).unwrap().0;
    let (initial, _) = job
        .accept_native_mna_driven_initial_v1(
            permit.driven_mut(),
            &s,
            &g0,
            &left,
            0.,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap();
    let (prior, rp) = job
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &s,
            &g1,
            &left,
            &initial,
            1.,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(prior.as_slice(), g1.as_slice());
    assert_eq!(prior.descriptor().state.lineage_id, 2);
    physical(rp.acceptance.physical.physical, [6., 1., 1., 4., 0.5, 2.]);
    let prior_descriptor = prior.descriptor();

    // Genuine prior state, explicit Event F/J, row units, no implicit coefficient.
    let mode = NativeMnaEvaluationModeV1::Event {
        previous: prior.values(),
    };
    let e = job
        .evaluate_native_mna_mode_v1(&s, prior.values(), mode, &NO)
        .unwrap();
    assert_eq!(e.residual().as_slice(), &[0., -1., -1., 0., 0.]);
    let mut j = [[0.; 5]; 5];
    for (c, w) in e.col_ptr().as_slice().windows(2).enumerate() {
        for k in w[0]..w[1] {
            j[e.row_idx().as_slice()[k as usize] as usize][c] =
                e.jacobian_values().as_slice()[k as usize];
        }
    }
    assert_eq!(
        j,
        [
            [0., 0., 1., 1., 1.],
            [0., 1., 0., -1., 0.],
            [1., 0., 0., 0., 0.],
            [1., -1., 0., 0., 0.],
            [0., 0., 0., 0., 1.]
        ]
    );
    for (k, unit) in [
        Unit::Ampere,
        Unit::Ampere,
        Unit::Volt,
        Unit::Volt,
        Unit::Ampere,
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(e.row_unit(k as u64), Some(unit));
    }
    assert_eq!(e.row_unit(5), None);
    assert_eq!(
        e.receipt().descriptor.history_owner_ids,
        [Some(prior.values().owner_id()), None]
    );
    assert_eq!(e.receipt().descriptor.discretization, None);
    assert_eq!(e.receipt().coefficient_work, None);
    drop(e);

    // Exact old-program mismatch and same actual generation, before any samples.
    let wrong = job
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &s,
            &ge,
            &right,
            &exact_right,
            &prior,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap_err();
    event_input(&wrong, Operand::PreviousState, Code::WrongSource);
    let same = job
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &s,
            &ge,
            &left,
            &left,
            &prior,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap_err();
    event_input(&same, Operand::RightProgram, Code::SameProgram);
    let (ev, r) = job
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &s,
            &ge,
            &left,
            &right,
            &prior,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap();
    let proof = r.acceptance.acceptance;
    let d = ev.descriptor();
    assert_eq!(r.previous_program, left.descriptor());
    assert_eq!(r.acceptance.program, right.descriptor());
    assert_eq!(d.program, right.descriptor());
    assert_ne!(
        d.program.drive_owner_ids,
        prior_descriptor.program.drive_owner_ids
    );
    assert_eq!(d.state, proof.state);
    assert_eq!(d.state.method, Method::Event);
    assert_eq!(d.state.lineage_id, 3);
    assert_eq!(d.state.step_index, prior_descriptor.state.step_index + 1);
    assert_eq!(d.state.predecessor_lineage_id, Some(2));
    assert_eq!(d.state.time_bits, 1f64.to_bits());
    assert_eq!(d.state.h_bits, None);
    assert_eq!(ev.as_slice(), ge.as_slice());
    assert_eq!(
        ev.as_slice()[0] - ev.as_slice()[1],
        prior.as_slice()[0] - prior.as_slice()[1]
    );
    assert_ne!(ev.as_slice()[1], prior.as_slice()[1]);
    assert_eq!(ev.as_slice()[4], prior.as_slice()[4]);
    let NativeMnaDrivePwlReceiptV1::Interpolated(sample) = r.acceptance.sample else {
        panic!("real PWL midpoint required")
    };
    assert_eq!(sample.descriptor.program, right.descriptor());
    assert_eq!(sample.descriptor.target_time_bits, 1f64.to_bits());
    assert_eq!(
        (
            sample.descriptor.lower_knot_index,
            sample.descriptor.upper_knot_index
        ),
        (0, 1)
    );
    assert_eq!(sample.initialized_values, 2);
    let hist = [Some(prior.values().owner_id()), None];
    assert_eq!(proof.initial_evaluation.descriptor.history_owner_ids, hist);
    assert_eq!(proof.initial_evaluation.coefficient_work, None);
    assert_eq!(proof.initial_evaluation.descriptor.discretization, None);
    assert_eq!(proof.initial_evaluation.descriptor.mode, Method::Event);
    assert_eq!(
        proof.physical.descriptor,
        proof.nonlinear.final_eval_descriptor
    );
    assert_eq!(proof.physical.history_owner_ids, hist);
    assert_eq!(
        proof.physical.distinct_history_bytes,
        u128::from(prior.values().capacity_bytes())
    );
    assert_eq!(proof.physical.descriptor.discretization, None);
    assert_eq!(proof.physical.physical.energy, None);
    physical(proof.physical.physical, [11., 4., 1., 6., 0.5, 2.]);

    // Right exact-knot sibling; correction from true deficient iterate (one branch).
    let bad = job.import_f64(&[3., 2., -4., 1., 2.], &NO).unwrap().0;
    let (sibling, rs) = job
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &s,
            &bad,
            &left,
            &exact_right,
            &prior,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(sibling.descriptor().state.lineage_id, 4);
    assert_eq!(sibling.descriptor().state.predecessor_lineage_id, Some(2));
    assert_eq!(
        rs.acceptance.acceptance.disposition,
        NativeMnaInitialAcceptanceDispositionV1::MovedCorrected
    );
    assert!(
        rs.acceptance
            .acceptance
            .nonlinear
            .counts
            .directions_completed
            > 0
    );
    assert!(
        rs.acceptance
            .acceptance
            .nonlinear
            .counts
            .accepted_iterations
            > 0
    );
    for (&a, &b) in sibling.as_slice().iter().zip(ge.as_slice()) {
        near(a, b);
    }
    let NativeMnaDrivePwlReceiptV1::Exact(es) = rs.acceptance.sample else {
        panic!("exact knot required")
    };
    assert_eq!(es.descriptor.program, exact_right.descriptor());
    assert_eq!(es.descriptor.target_time_bits, 1f64.to_bits());
    assert_eq!(es.descriptor.knot_index, 0);
    assert_eq!(prior.descriptor(), prior_descriptor);
    assert_eq!(prior.as_slice(), g1.as_slice());

    // BDF2 cannot reinterpret zero elapsed Event as a prior step; old drive invalid.
    let be_guess = job.import_f64(&[4., 3., -6., 0., 6.], &NO).unwrap().0;
    let bdf_guess = job.import_f64(&[4., 3., -10., 0., 10.], &NO).unwrap().0;
    let immediate = job
        .accept_native_mna_driven_bdf2_v1(
            permit.driven_mut(),
            &s,
            &bdf_guess,
            &right,
            &ev,
            &prior,
            2.,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap_err();
    input(
        &immediate,
        Stage::Bind,
        Operand::PreviousState,
        Code::InvalidHistoryPhase,
    );
    let old = job
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &s,
            &be_guess,
            &left,
            &ev,
            2.,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap_err();
    input(&old, Stage::Bind, Operand::PreviousState, Code::WrongSource);
    let equal = job
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &s,
            &ge,
            &right,
            &ev,
            1.,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap_err();
    input(
        &equal,
        Stage::ValidateTime,
        Operand::TargetTime,
        Code::NonIncreasingTime,
    );
    let (be, br) = job
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &s,
            &be_guess,
            &right,
            &ev,
            2.,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(be.as_slice(), be_guess.as_slice());
    assert_eq!(be.descriptor().state.lineage_id, 5);
    assert_eq!(be.descriptor().state.predecessor_lineage_id, Some(3));
    assert_eq!(be.descriptor().state.h_bits, Some(1f64.to_bits()));
    assert_eq!(
        br.acceptance
            .initial_evaluation
            .descriptor
            .history_owner_ids,
        [Some(ev.values().owner_id()), None]
    );
    physical(
        br.acceptance.physical.physical,
        [33., 9., 0., 24., 0.5, 18.],
    );
    assert!(matches!(
        br.acceptance.physical.physical.energy,
        Some(NativeRlcIntervalEnergyV1::BackwardEuler(_))
    ));
    let (bdf, rr) = job
        .accept_native_mna_driven_bdf2_v1(
            permit.driven_mut(),
            &s,
            &bdf_guess,
            &right,
            &be,
            &ev,
            3.,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(bdf.as_slice(), bdf_guess.as_slice());
    assert_eq!(bdf.descriptor().state.lineage_id, 6);
    assert_eq!((rr.previous_lineage_id, rr.older_lineage_id), (5, 3));
    assert_eq!(
        rr.acceptance
            .acceptance
            .initial_evaluation
            .descriptor
            .history_owner_ids,
        [Some(be.values().owner_id()), Some(ev.values().owner_id())]
    );
    assert_eq!(bdf.descriptor().state.h_bits, Some(1f64.to_bits()));
    physical(
        rr.acceptance.acceptance.physical.physical,
        [49., 9., 0., 40., 0.5, 50.],
    );
    assert!(matches!(
        rr.acceptance.acceptance.physical.physical.energy,
        Some(NativeRlcIntervalEnergyV1::Bdf2(_))
    ));
}

#[test]
fn public_n4c1_incompatible_parallel_v_c_and_signed_zero() {
    let l = caps();
    let (ctx, mut permit) =
        create_native_mna_driven_event_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let records = job
        .import_u64(&[1, 0, 1, X, X, 4, 0, 1, X, X, 0, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let params = job.import_f64(&[1., 1., 1., 1.], &NO).unwrap().0;
    let src = job
        .bind_native_mna_source_v1(1, &records, &params, &NO)
        .unwrap();
    let s = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = job.import_u64(&[0], &NO).unwrap().0;
    let tl = job.import_f64(&[-0., 1.], &NO).unwrap().0;
    let vl = job.import_f64(&[1., 1.], &NO).unwrap().0;
    let (left, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &tl, &vl, &NO)
        .unwrap();
    let tr = job.import_f64(&[0., 1.], &NO).unwrap().0;
    let vr = job.import_f64(&[2., 2.], &NO).unwrap().0;
    let (right, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &tr, &vr, &NO)
        .unwrap();
    let goodv = job.import_f64(&[1., 1.], &NO).unwrap().0;
    let (good, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &tr, &goodv, &NO)
        .unwrap();
    let guess = job.import_f64(&[1., -1., 0.], &NO).unwrap().0;
    let (initial, _) = job
        .accept_native_mna_driven_initial_v1(
            permit.driven_mut(),
            &s,
            &guess,
            &left,
            -0.,
            gm(3),
            policy(),
            &NO,
        )
        .unwrap();
    let (prior, _) = job
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &s,
            &guess,
            &left,
            &initial,
            1.,
            gm(3),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(prior.as_slice(), guess.as_slice());
    let d = prior.descriptor();
    let pre = ctx.snapshot().unwrap();
    let fail = job
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &s,
            &guess,
            &left,
            &right,
            &prior,
            gm(3),
            policy(),
            &NO,
        )
        .unwrap_err();
    let Err::Lower {
        error: DrivenErr::Acceptance {
            error,
            sample: Some(_),
        },
    } = fail
    else {
        panic!("{fail:?}")
    };
    assert!(
        matches!(error.stage, Stage::Solve | Stage::Physical),
        "{error:?}"
    );
    assert!(error.completed.initial_evaluation.is_some());
    assert!(matches!(
        error.cause,
        Cause::Nonlinear(_) | Cause::Physical(_)
    ));
    let post = ctx.snapshot().unwrap();
    assert_eq!(
        (
            pre.committed_bytes,
            pre.live_owners,
            pre.live_pin_slots,
            pre.live_reservations
        ),
        (
            post.committed_bytes,
            post.live_owners,
            post.live_pin_slots,
            post.live_reservations
        )
    );
    assert_eq!(prior.descriptor(), d);
    assert_eq!(prior.as_slice(), guess.as_slice());

    // Same value, distinct genuine generation is valid; right raw +0 knot with
    // authenticated left signed -0 accepted timestamp, inherited as raw bits.
    let (event, r) = job
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &s,
            &guess,
            &left,
            &good,
            &initial,
            gm(3),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(event.descriptor().state.lineage_id, 3);
    assert_eq!(event.descriptor().state.time_bits, (-0f64).to_bits());
    assert_eq!(event.descriptor().state.h_bits, None);
    assert_eq!(event.descriptor().state.predecessor_lineage_id, Some(1));
    let NativeMnaDrivePwlReceiptV1::Exact(ex) = r.acceptance.sample else {
        panic!("exact signed zero lookup")
    };
    assert_eq!(ex.descriptor.target_time_bits, (-0f64).to_bits());
    assert_eq!(ex.descriptor.knot_time_bits, 0f64.to_bits());
    assert_eq!(r.acceptance.acceptance.physical.physical.energy, None);
    assert_eq!(event.as_slice(), guess.as_slice());

    // Event after Event at same represented time is allowed with a third real
    // generation (the prior left program) and cannot invent elapsed history.
    let (again, ar) = job
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &s,
            &guess,
            &good,
            &left,
            &event,
            gm(3),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(again.descriptor().state.lineage_id, 4);
    assert_eq!(again.descriptor().state.step_index, 2);
    assert_eq!(again.descriptor().state.predecessor_lineage_id, Some(3));
    assert_eq!(again.descriptor().state.time_bits, (-0f64).to_bits());
    assert_eq!(
        ar.acceptance
            .acceptance
            .initial_evaluation
            .descriptor
            .history_owner_ids,
        [Some(event.values().owner_id()), None]
    );
    assert_eq!(again.as_slice(), guess.as_slice());
}
