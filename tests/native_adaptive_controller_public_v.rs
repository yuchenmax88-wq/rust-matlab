//! Source-independent exact discrete BE rolling controller numerical acceptance.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
struct RefAttempt {
    from: f64,
    h: f64,
    mid: f64,
    target: f64,
    coarse: [f64; 3],
    midpoint: [f64; 3],
    fine: [f64; 3],
    difference: [f64; 3],
    ratio: f64,
    accepted: bool,
    lineage: [u64; 3],
}
include!("../validation/native-adaptive-controller/reference.rs");
fn caps(large: bool) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: if large { 1 << 30 } else { 128 << 20 },
        work_credits: if large {
            100_000_000_000
        } else {
            1_000_000_000
        },
        payload_bytes: if large { 512 << 20 } else { 32 << 20 },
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
fn nonlinear() -> NativeMnaNonlinearPolicyV1 {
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
        a.is_finite() && (a - b).abs() <= 256. * f64::EPSILON * b.abs(),
        "{a:?} expected {b:?}"
    );
}
fn state(x: &[f64], r: &[f64]) {
    assert_eq!(x.len(), r.len());
    for (&a, &b) in x.iter().zip(r) {
        near(a, b)
    }
}
fn check_trial(r: &NativeMnaAdaptiveBeTrialReceiptV1, q: &RefAttempt, previous: u64) {
    let g = r.grid.unwrap();
    assert_eq!(g.previous_time_bits, q.from.to_bits());
    assert_eq!(g.target_time_bits, q.target.to_bits());
    assert_eq!(g.midpoint_time_bits, q.mid.to_bits());
    assert_eq!(g.full_h_bits, q.h.to_bits());
    assert_eq!(g.half_h_bits, (q.h / 2.).to_bits());
    let [Some(c), Some(m), Some(f)] = r.steps else {
        panic!("actual three-step completed witness")
    };
    assert_eq!([c.lineage_id, m.lineage_id, f.lineage_id], q.lineage);
    assert_eq!(
        (
            c.predecessor_lineage_id,
            m.predecessor_lineage_id,
            f.predecessor_lineage_id
        ),
        (previous, previous, m.lineage_id)
    );
    assert_eq!(
        (c.time_bits, m.time_bits, f.time_bits),
        (q.target.to_bits(), q.mid.to_bits(), q.target.to_bits())
    );
    for s in [c, m, f] {
        assert!(
            s.max_kcl_relative <= 64. * f64::EPSILON
                && s.max_storage_relative <= 64. * f64::EPSILON
                && s.max_voltage_source_relative <= 64. * f64::EPSILON
        );
        assert!(s.physical_authorized > 0);
    }
    for a in [c, m, f] {
        let t = f64::from_bits(a.time_bits);
        if t == 1. || t == 3. {
            assert_eq!(a.sample_kind, NativeMnaAdaptiveBeSampleKindV1::Exact);
            let index = if t == 1. { 1 } else { 2 };
            assert_eq!((a.lower_knot_index, a.upper_knot_index), (index, index));
        } else {
            assert_eq!(a.sample_kind, NativeMnaAdaptiveBeSampleKindV1::Interpolated);
            let low = if t < 1. { 0 } else { 1 };
            assert_eq!((a.lower_knot_index, a.upper_knot_index), (low, low + 1));
        }
    }
    assert_eq!(r.checked_coordinates, 3);
    let w = r.worst.unwrap();
    let i = w.index as usize;
    assert!(i == 1 || i == 2);
    assert_eq!(w.unit, NativeMnaAdaptiveBeUnitV1::Ampere);
    near(f64::from_bits(w.coarse_bits), q.coarse[i]);
    near(f64::from_bits(w.fine_bits), q.fine[i]);
    let d = f64::from_bits(w.difference_upper_bits);
    let l = f64::from_bits(w.threshold_lower_bits);
    // Difference error computed independently from the two actual represented
    // same-sign currents: their ratio falls within Sterbenz's exact subtraction.
    assert_eq!(
        d,
        (f64::from_bits(w.coarse_bits) - f64::from_bits(w.fine_bits)).abs()
    );
    assert_eq!(l, 0.5);
    assert!((d - q.difference[i]).abs() <= 256. * f64::EPSILON * q.coarse[i].abs());
    assert!((d / l - q.ratio).abs() <= 512. * f64::EPSILON * q.coarse[i].abs());
    assert_eq!(d <= l, q.accepted);
    assert_eq!(r.publication.is_some(), q.accepted);
}
fn storage_law(e: &NativeMnaDrivenAcceptanceErrorV1) -> bool {
    matches!(
        e,
        NativeMnaDrivenAcceptanceErrorV1::Acceptance {
            error: NativeMnaInitialAcceptanceErrorV1 {
                stage: NativeMnaInitialAcceptanceStageV1::Physical,
                cause: NativeMnaInitialAcceptanceCauseV1::Physical(NativeMnaPhysicalAuditErrorV1 {
                    cause: NativeMnaPhysicalAuditCauseV1::Physics {
                        code: NativeRlcPhysicsCodeV1::StorageLaw,
                        ..
                    },
                    ..
                }),
                ..
            },
            ..
        }
    )
}
type Status = NativeMnaAdaptiveBeControllerStatusV1;
type Outcome = NativeMnaAdaptiveBeControllerOutcomeV1;
type Code = NativeMnaAdaptiveBeControllerCodeV1;
#[allow(clippy::too_many_arguments)]
fn control_policy(
    n: u64,
    end: f64,
    hmin: f64,
    h: f64,
    hmax: f64,
    atol_a: f64,
    attempts: u64,
    rejections: u64,
) -> NativeMnaAdaptiveBeControllerPolicyV1 {
    NativeMnaAdaptiveBeControllerPolicyV1 {
        minimum_h: hmin,
        initial_h: h,
        maximum_h: hmax,
        end_time: end,
        max_total_attempts: attempts,
        max_consecutive_rejections: rejections,
        gmres: gm(n),
        nonlinear: nonlinear(),
        tolerance: NativeMnaAdaptiveBeToleranceV1 {
            absolute_v: 1. / 8.,
            absolute_a: atol_a,
            relative: 0.,
        },
    }
}
fn run_ramp(mode: &str) {
    let l = caps(false);
    let (ctx, mut permit) = create_native_mna_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let rc = job
        .import_u64(&[1, 0, 1, X, X, 0, 0, 1, X, X, 5, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let p = job.import_f64(&[99., 1., 1., 1.], &NO).unwrap().0;
    let src = job.bind_native_mna_source_v1(1, &rc, &p, &NO).unwrap();
    let s = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = job.import_u64(&[0], &NO).unwrap().0;
    let knots = job.import_f64(&[0., 1., 3., 4.], &NO).unwrap().0;
    let table = job.import_f64(&[1., 5., 5.5, 5.75], &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &knots, &table, &NO)
        .unwrap();
    let guess = job.import_f64(&[1., -2., 1.], &NO).unwrap().0;
    let (initial, _) = job
        .accept_native_mna_driven_initial_v1(
            permit.adaptive_mut().driven_mut(),
            &s,
            &guess,
            &program,
            0.,
            gm(3),
            nonlinear(),
            &NO,
        )
        .unwrap();
    let initial_id = initial.descriptor();
    let mut p = control_policy(3, 3., 0.125, 1., 1., 0.5, 20, 8);
    match mode {
        "attempt_limit" => p.max_total_attempts = 1,
        "reject_limit" => p.max_consecutive_rejections = 1,
        "min" => {
            p.minimum_h = 0.5;
            p.tolerance.absolute_a = 0.125;
        }
        "ramp" => {}
        _ => panic!(),
    }
    let (mut cursor, _) = job
        .begin_native_mna_adaptive_be_controller_v1(&mut permit, &s, &program, initial, p, &NO)
        .unwrap();
    assert_eq!(cursor.status(), Status::Ready);
    assert_eq!(cursor.next_h(), 1.);
    assert!(cursor.older().is_none());
    assert_eq!(cursor.current().descriptor(), initial_id);
    if mode != "ramp" {
        let n = if mode == "min" { 2 } else { 1 };
        for i in 0..n {
            let r = job
                .advance_native_mna_adaptive_be_controller_v1(
                    &mut permit,
                    &s,
                    &program,
                    &mut cursor,
                    &NO,
                )
                .unwrap();
            assert_eq!(r.outcome, Some(Outcome::Rejected));
            let trial = r.trial.expect("actual sole trial");
            assert!(trial.comparison.is_some() && trial.publication.is_none());
            assert_eq!(
                trial.grid.unwrap().full_h_bits,
                if i == 0 {
                    1f64.to_bits()
                } else {
                    0.5f64.to_bits()
                }
            );
            assert_eq!(
                (
                    r.counters.issued,
                    r.counters.completed,
                    r.counters.accepted,
                    r.counters.rejected,
                    r.counters.consecutive_rejections
                ),
                (i + 1, i + 1, 0, i + 1, i + 1)
            );
            assert_eq!(cursor.current().descriptor(), initial_id);
            assert!(cursor.older().is_none());
        }
        let code = match mode {
            "min" => Code::MinStep,
            "attempt_limit" => Code::AttemptLimit,
            _ => Code::RejectLimit,
        };
        assert_eq!(cursor.status(), Status::Stopped(code));
        let trialless = job
            .advance_native_mna_adaptive_be_controller_v1(
                &mut permit,
                &s,
                &program,
                &mut cursor,
                &NO,
            )
            .unwrap();
        assert_eq!(trialless.outcome, Some(Outcome::Stopped(code)));
        assert!(trialless.trial.is_none());
        assert_eq!(cursor.counters().issued, n);
        println!(
            "actual ramp {mode} terminal {code:?} counters {:?}",
            cursor.counters()
        );
        return;
    }
    let mut accepted = 0u64;
    let mut rejected = 0u64;
    let mut prev = initial_id.state.lineage_id;
    let mut last_owner = initial_id.state.x_owner_id;
    for (k, q) in REFERENCES.iter().enumerate() {
        let before = cursor.current().descriptor();
        let old = cursor.older().map(|x| x.descriptor());
        let r = job
            .advance_native_mna_adaptive_be_controller_v1(
                &mut permit,
                &s,
                &program,
                &mut cursor,
                &NO,
            )
            .unwrap();
        let trial = r.trial.as_ref().expect("one N3a attempt per advance");
        check_trial(trial, q, prev);
        assert_eq!(r.candidates.iter().flatten().count(), 1);
        assert_eq!(r.nominal_target_bits, Some(q.target.to_bits()));
        if q.accepted {
            accepted += 1;
            assert_eq!(r.outcome, Some(Outcome::Accepted));
            let mid = cursor.older().unwrap();
            let end = cursor.current();
            state(mid.as_slice(), &q.midpoint);
            state(end.as_slice(), &q.fine);
            assert_eq!(mid.descriptor().state.lineage_id, q.lineage[1]);
            assert_eq!(end.descriptor().state.lineage_id, q.lineage[2]);
            assert_eq!(
                (
                    mid.descriptor().state.predecessor_lineage_id,
                    end.descriptor().state.predecessor_lineage_id
                ),
                (Some(prev), Some(q.lineage[1]))
            );
            assert_eq!(
                mid.descriptor().state.x_owner_id,
                trial.steps[1].unwrap().x_owner_id
            );
            assert_eq!(
                end.descriptor().state.x_owner_id,
                trial.steps[2].unwrap().x_owner_id
            );
            assert_eq!(
                (
                    mid.descriptor().state.step_index,
                    end.descriptor().state.step_index
                ),
                (2 * accepted - 1, 2 * accepted)
            );
            assert_ne!(end.descriptor().state.x_owner_id, last_owner);
            prev = end.descriptor().state.lineage_id;
            last_owner = end.descriptor().state.x_owner_id;
        } else {
            rejected += 1;
            assert_eq!(r.outcome, Some(Outcome::Rejected));
            assert_eq!(cursor.current().descriptor(), before);
            assert_eq!(cursor.older().map(|x| x.descriptor()), old);
        }
        assert_eq!(
            (
                r.counters.issued,
                r.counters.completed,
                r.counters.accepted,
                r.counters.rejected,
                r.counters.consecutive_rejections
            ),
            (
                (k + 1) as u64,
                (k + 1) as u64,
                accepted,
                rejected,
                u64::from(!q.accepted)
            )
        );
        assert_eq!(
            cursor.next_h(),
            match k {
                0..=2 => 0.5,
                _ => 1.,
            }
        );
        assert_eq!(
            cursor.status(),
            if k == 5 {
                Status::Finished
            } else {
                Status::Ready
            }
        );
        println!(
            "actual ramp attempt {} accepted={} state {:?} next_h {}",
            k + 1,
            q.accepted,
            cursor.current().as_slice(),
            cursor.next_h()
        );
    }
    let end = cursor.current().descriptor();
    let mid = cursor.older().unwrap().descriptor();
    let r = job
        .advance_native_mna_adaptive_be_controller_v1(&mut permit, &s, &program, &mut cursor, &NO)
        .unwrap();
    assert_eq!(r.outcome, Some(Outcome::Finished));
    assert!(r.trial.is_none());
    assert_eq!(cursor.counters().issued, 6);
    let (current, older) = cursor.into_states();
    let older = older.unwrap();
    assert_eq!(current.descriptor(), end);
    assert_eq!(older.descriptor(), mid);
    state(current.as_slice(), &[5.5, -659. / 32., 483. / 32.]);
    // Genuine adjacent pair extracted and reused by the existing BDF2 lower path.
    assert_eq!(
        current.descriptor().state.predecessor_lineage_id,
        Some(older.descriptor().state.lineage_id)
    );
    // Only the preauthored drive extends to 4; controller end remains exactly 3.
    // Independent BDF2 equal-step: delta=(h*89/16+0.5*44/32)/1.5=133/96.
    let (bdf, receipt) = job
        .accept_native_mna_driven_bdf2_v1(
            permit.adaptive_mut().driven_mut(),
            &s,
            current.values(),
            &program,
            &current,
            &older,
            3.25,
            gm(3),
            nonlinear(),
            &NO,
        )
        .unwrap();
    assert_eq!(
        receipt.previous_lineage_id,
        current.descriptor().state.lineage_id
    );
    assert_eq!(
        receipt.older_lineage_id,
        older.descriptor().state.lineage_id
    );
    state(bdf.as_slice(), &[89. / 16., -529. / 24., 791. / 48.]);
}
#[test]
fn controller_true_shrink_grow_and_adjacent_tokens() {
    run_ramp("ramp")
}
#[test]
fn controller_attempt_limit() {
    run_ramp("attempt_limit")
}
#[test]
fn controller_consecutive_reject_limit() {
    run_ramp("reject_limit")
}
#[test]
fn controller_no_subminimum_retry() {
    run_ramp("min")
}
#[test]
fn controller_lower_physical_refusal_not_estimator_retry() {
    let l = caps(false);
    let (ctx, mut permit) = create_native_mna_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let rc = job
        .import_u64(&[2, 1, 0, X, X, 0, 0, 1, X, X, 4, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let pp = job.import_f64(&[99., 1., 1., 0.], &NO).unwrap().0;
    let src = job.bind_native_mna_source_v1(1, &rc, &pp, &NO).unwrap();
    let s = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = job.import_u64(&[0], &NO).unwrap().0;
    let knots = job.import_f64(&[0., 1.], &NO).unwrap().0;
    let table = job.import_f64(&[5., 1.], &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &knots, &table, &NO)
        .unwrap();
    let guess = job.import_f64(&[0., 5.], &NO).unwrap().0;
    let (initial, _) = job
        .accept_native_mna_driven_initial_v1(
            permit.adaptive_mut().driven_mut(),
            &s,
            &guess,
            &program,
            0.,
            gm(2),
            nonlinear(),
            &NO,
        )
        .unwrap();
    let id = initial.descriptor();
    let mut loose = control_policy(2, 1., 0.125, 1., 1., 2., 20, 8);
    loose.tolerance.absolute_v = 2.;
    let (mut cursor, _) = job
        .begin_native_mna_adaptive_be_controller_v1(&mut permit, &s, &program, initial, loose, &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap().live_owners;
    match job.advance_native_mna_adaptive_be_controller_v1(
        &mut permit,
        &s,
        &program,
        &mut cursor,
        &NO,
    ) {
        Err(e) => {
            assert_eq!(e.stage, NativeMnaAdaptiveBeControllerStageV1::Trial);
            let NativeMnaAdaptiveBeControllerCauseV1::Trial { error } = &e.cause else {
                panic!("{e:?}")
            };
            assert_eq!(error.stage, NativeMnaAdaptiveBeStageV1::Fine);
            let NativeMnaAdaptiveBeCauseV1::Lower { error: lower } = &error.cause else {
                panic!("{e:?}")
            };
            assert!(storage_law(lower), "{e:?}");
            assert!(
                error.completed.steps[0].is_some()
                    && error.completed.steps[1].is_some()
                    && error.completed.steps[2].is_none()
            );
            assert!(error.completed.comparison.is_none() && error.completed.publication.is_none());
            assert_eq!(cursor.status(), Status::Stopped(Code::LowerFailure));
            let c = cursor.counters();
            assert_eq!(
                (
                    c.issued,
                    c.completed,
                    c.accepted,
                    c.rejected,
                    c.consecutive_rejections
                ),
                (1, 0, 0, 0, 0)
            );
            assert_eq!(cursor.current().descriptor(), id);
            assert!(cursor.older().is_none());
            assert_eq!(cursor.next_h(), 1.);
            assert_eq!(ctx.snapshot().unwrap().live_owners, before);
            let r = job
                .advance_native_mna_adaptive_be_controller_v1(
                    &mut permit,
                    &s,
                    &program,
                    &mut cursor,
                    &NO,
                )
                .unwrap();
            assert_eq!(r.outcome, Some(Outcome::Stopped(Code::LowerFailure)));
            assert!(r.trial.is_none());
            assert_eq!(cursor.counters().issued, 1);
            println!(
                "actual genuine original RC Fine StorageLaw terminal (not estimator rejection): {lower:?}"
            );
        }
        Ok(r) => {
            // Portable legitimate success is not forcibly converted to a failure.
            assert_eq!(r.outcome, Some(Outcome::Accepted));
            assert_eq!(cursor.status(), Status::Finished);
            state(cursor.older().unwrap().as_slice(), &[1., 2.]);
            state(cursor.current().as_slice(), &[1., 0.]);
            assert_eq!(cursor.counters().issued, 1);
        }
    }
}
fn equilibrium(n: u64, mode: &str) {
    let l = caps(n > 1000);
    let (ctx, mut permit) = create_native_mna_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let mut rr = Vec::new();
    let mut pp = Vec::new();
    let mut o = Vec::new();
    for k in 0..n {
        rr.extend([0, k, n, X, X, 4, k, n, X, X, 2, n, k, X, X]);
        pp.extend([1., 1., 1., 99.]);
        o.push(3 * k + 2);
    }
    for k in 1..n {
        rr.extend([0, k - 1, k, X, X]);
        pp.push(1.);
    }
    let rc = job.import_u64(&rr, &NO).unwrap().0;
    drop(rr);
    let pp = job.import_f64(&pp, &NO).unwrap().0;
    let src = job.bind_native_mna_source_v1(n, &rc, &pp, &NO).unwrap();
    let s = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let q = s.receipt().source;
    assert_eq!((q.nodes, q.devices, q.unknowns), (n, 4 * n - 1, 2 * n));
    let ord = job.import_u64(&o, &NO).unwrap().0;
    let (t0, end, hmin, h, hmax) = match mode {
        "odd_grid" => (9007199254740992., 9007199254740994., 1., 2., 4.),
        "neighbor" => (9007199254740992., 9007199254740996., 1., 2., 4.),
        "min_clip" => (0., 0.0625, 0.125, 0.5, 1.),
        "wide" => (0., 1., 0.125, 0.5, 1.),
        _ => panic!(),
    };
    let knots = job.import_f64(&[t0, end], &NO).unwrap().0;
    let table = job.import_f64(&vec![1.; 2 * n as usize], &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &knots, &table, &NO)
        .unwrap();
    let mut x = vec![1.; n as usize];
    x.resize(2 * n as usize, -0.);
    let guess = job.import_f64(&x, &NO).unwrap().0;
    let g = gm(2 * n);
    let (initial, _) = job
        .accept_native_mna_driven_initial_v1(
            permit.adaptive_mut().driven_mut(),
            &s,
            &guess,
            &program,
            t0,
            g,
            nonlinear(),
            &NO,
        )
        .unwrap();
    let id = initial.descriptor();
    // Begin rejection of invalid end must return exact original token.
    let p = control_policy(2 * n, t0, hmin, h, hmax, 0.5, 10, 3);
    let (initial, err) = job
        .begin_native_mna_adaptive_be_controller_v1(&mut permit, &s, &program, initial, p, &NO)
        .unwrap_err();
    assert_eq!(initial.descriptor(), id);
    assert!(matches!(
        err.cause,
        NativeMnaAdaptiveBeControllerCauseV1::Input {
            code: Code::InvalidEnd,
            ..
        }
    ));
    let (mut cursor, _) = job
        .begin_native_mna_adaptive_be_controller_v1(
            &mut permit,
            &s,
            &program,
            initial,
            control_policy(2 * n, end, hmin, h, hmax, 0.5, 10, 3),
            &NO,
        )
        .unwrap();
    let r = job
        .advance_native_mna_adaptive_be_controller_v1(&mut permit, &s, &program, &mut cursor, &NO)
        .unwrap();
    if mode == "odd_grid" || mode == "min_clip" {
        let c = if mode == "odd_grid" {
            Code::UnrepresentableGrid
        } else {
            Code::MinStep
        };
        assert_eq!(cursor.status(), Status::Stopped(c));
        assert_eq!(r.outcome, Some(Outcome::Stopped(c)));
        assert!(r.trial.is_none());
        assert_eq!(cursor.counters().issued, 0);
        assert_eq!(cursor.current().descriptor(), id);
        assert!(cursor.older().is_none());
        println!("actual {mode} stopped before lower trial: {c:?}");
        return;
    }
    assert_eq!(r.outcome, Some(Outcome::Accepted));
    let trial = r.trial.unwrap();
    assert_eq!(trial.checked_coordinates, 2 * n);
    let w = trial.worst.unwrap();
    assert_eq!((w.index, w.difference_upper_bits), (0, 0));
    for token in [cursor.older().unwrap(), cursor.current()] {
        let a = token.as_slice();
        assert_eq!(a.len(), 2 * n as usize);
        assert!(
            a[..n as usize].iter().all(|x| *x == 1.) && a[n as usize..].iter().all(|x| *x == 0.)
        );
    }
    if mode == "neighbor" {
        assert_eq!(r.candidates.iter().flatten().count(), 2);
        let g = trial.grid.unwrap();
        assert_eq!(g.target_time_bits, end.to_bits());
        assert_eq!(g.midpoint_time_bits, (t0 + 2.).to_bits());
        assert_eq!(cursor.status(), Status::Finished);
        assert_eq!(cursor.counters().issued, 1);
    } else {
        assert_eq!(
            cursor.current().descriptor().state.time_bits,
            0.5f64.to_bits()
        );
        assert_eq!(
            cursor.older().unwrap().descriptor().state.time_bits,
            0.25f64.to_bits()
        );
        assert_eq!(cursor.next_h(), 1.);
        assert_eq!(cursor.status(), Status::Ready);
        let r2 = job
            .advance_native_mna_adaptive_be_controller_v1(
                &mut permit,
                &s,
                &program,
                &mut cursor,
                &NO,
            )
            .unwrap();
        assert_eq!(r2.outcome, Some(Outcome::Accepted));
        assert_eq!(r2.trial.unwrap().checked_coordinates, 2 * n);
        assert_eq!(
            cursor.current().descriptor().state.time_bits,
            1f64.to_bits()
        );
        assert_eq!(cursor.status(), Status::Finished);
        assert_eq!(cursor.counters().issued, 2);
        assert_eq!(
            cursor.current().descriptor().state.predecessor_lineage_id,
            Some(cursor.older().unwrap().descriptor().state.lineage_id)
        );
    }
    println!(
        "actual equilibrium {mode} n={n} coordinates={} work={} peak={}",
        trial.checked_coordinates,
        ctx.snapshot().unwrap().work_spent,
        ctx.snapshot().unwrap().peak_resident_bytes
    );
}
#[test]
fn controller_cannot_split_one_ulp_endpoint() {
    equilibrium(1, "odd_grid")
}
#[test]
fn controller_neighbor_two_ulp_grid_progress() {
    equilibrium(1, "neighbor")
}
#[test]
fn controller_hmin_not_waived_at_end() {
    equilibrium(1, "min_clip")
}
#[test]
fn controller_connected_small() {
    equilibrium(3, "wide")
}
#[test]
#[ignore = "explicit real connected 100k equilibrium controller"]
fn controller_connected_100k() {
    equilibrium(100000, "wide")
}
