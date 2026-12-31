//! Independent pulse-discrimination and type-correct actual next-knot tests.
// The independently generated Decimal/Fraction reference retains its source RN literals.
#![allow(clippy::excessive_precision)]
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
struct Ref {
    from: f64,
    h: f64,
    mid: f64,
    target: f64,
    knot: f64,
    coarse: [f64; 3],
    midpoint: [f64; 3],
    fine: [f64; 3],
    error: f64,
}
include!("../validation/native-adaptive-knot/reference.rs");
type Status = NativeMnaAdaptiveBeControllerStatusV1;
type Outcome = NativeMnaAdaptiveBeControllerOutcomeV1;
type Code = NativeMnaAdaptiveBeControllerCodeV1;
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
fn tol(a: f64) -> NativeMnaAdaptiveBeToleranceV1 {
    NativeMnaAdaptiveBeToleranceV1 {
        absolute_v: 1. / 8.,
        absolute_a: a,
        relative: 0.,
    }
}
fn policy(
    n: u64,
    end: f64,
    hmin: f64,
    h: f64,
    hmax: f64,
    a: f64,
) -> NativeMnaAdaptiveBeControllerPolicyV1 {
    NativeMnaAdaptiveBeControllerPolicyV1 {
        minimum_h: hmin,
        initial_h: h,
        maximum_h: hmax,
        end_time: end,
        max_total_attempts: 100,
        max_consecutive_rejections: 8,
        gmres: gm(n),
        nonlinear: nonlinear(),
        tolerance: tol(a),
    }
}
fn near(a: f64, b: f64) {
    assert!(
        a.is_finite() && (a - b).abs() <= 256. * f64::EPSILON * b.abs(),
        "{a:?} expected {b:?}"
    )
}
fn state(a: &[f64], b: &[f64]) {
    assert_eq!(a.len(), b.len());
    for (&a, &b) in a.iter().zip(b) {
        near(a, b)
    }
}
fn check_trial(r: &NativeMnaAdaptiveBeTrialReceiptV1, q: &Ref, previous: u64, a: f64) {
    let g = r.grid.unwrap();
    assert_eq!(
        (
            g.previous_time_bits,
            g.target_time_bits,
            g.midpoint_time_bits,
            g.full_h_bits,
            g.half_h_bits
        ),
        (
            q.from.to_bits(),
            q.target.to_bits(),
            q.mid.to_bits(),
            q.h.to_bits(),
            (q.h / 2.).to_bits()
        )
    );
    let [Some(c), Some(m), Some(f)] = r.steps else {
        panic!("three true physical steps")
    };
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
    assert_eq!(r.checked_coordinates, 3);
    let w = r.worst.unwrap();
    let i = w.index as usize;
    near(f64::from_bits(w.coarse_bits), q.coarse[i]);
    near(f64::from_bits(w.fine_bits), q.fine[i]);
    let d = f64::from_bits(w.difference_upper_bits);
    let lower = f64::from_bits(w.threshold_lower_bits);
    // All same-sign coordinates of physical example are within factor2;
    // Sterbenz exactly subtracts actual represented values (including equal zero).
    assert_eq!(
        d,
        (f64::from_bits(w.coarse_bits) - f64::from_bits(w.fine_bits)).abs()
    );
    assert_eq!(lower, if i == 0 { 1. / 8. } else { a });
    let expected = if i == 0 { 0. } else { q.error };
    assert!((d - expected).abs() <= 256. * f64::EPSILON * q.coarse[i].abs());
    assert!(d <= lower);
    assert!(r.publication.is_some());
}
fn check_knot(
    r: &NativeMnaDriveNextKnotReceiptV1,
    t: f64,
    lower: u64,
    word: f64,
    next: Option<(u64, f64)>,
    exact: bool,
    k: u64,
) {
    assert_eq!(r.query_time_bits, t.to_bits());
    assert_eq!(
        r.relation,
        if exact {
            NativeMnaDriveNextKnotRelationV1::Exact
        } else {
            NativeMnaDriveNextKnotRelationV1::Interior
        }
    );
    assert_eq!((r.lower.index, r.lower.time_bits), (lower, word.to_bits()));
    assert_eq!(
        r.next.map(|n| (n.index, n.time_bits)),
        next.map(|(i, w)| (i, w.to_bits()))
    );
    assert_eq!(r.time_validation.authorized, 64);
    assert_eq!(
        r.lookup_work.authorized,
        8 * u128::from(r.search_visits + u64::from(r.successor_read) + 1)
    );
    let bitlen = 64 - k.leading_zeros();
    assert!(r.lookup_work.authorized <= u128::from(8 * bitlen + 16));
    if !exact || next.is_none() {
        assert!(!r.successor_read);
    }
}
fn pulse(mode: &str) {
    let l = caps();
    let (ctx, mut permit) = create_native_mna_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let diode = mode == "diode";
    let mut rr = vec![1, 0, 1, X, X, 0, 0, 1, X, X, 5, 0, 1, X, X];
    let mut pp = vec![99., 1., 1., 1.];
    if diode {
        rr.extend([6, 0, 1, X, X]);
        pp.extend([0.0625, 1.]);
    }
    let records = job.import_u64(&rr, &NO).unwrap().0;
    let params = job.import_f64(&pp, &NO).unwrap().0;
    let src = job
        .bind_native_mna_source_v1(1, &records, &params, &NO)
        .unwrap();
    let s = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = job.import_u64(&[0], &NO).unwrap().0;
    let knots = job.import_f64(&[0., 0.5, 1., 2.], &NO).unwrap().0;
    let values = if diode {
        [0.25, 0.5, 0.25, 0.25]
    } else {
        [1., 5., 1., 1.]
    };
    let table = job.import_f64(&values, &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &knots, &table, &NO)
        .unwrap();
    let (t0, end, refs, init, a) = match mode {
        "aligned" => (0., 2., ALIGNED.as_slice(), [1., -2., 1.], 0.75),
        "before" => (0., 0.375, END_BEFORE_KNOT.as_slice(), [1., -2., 1.], 0.75),
        "exact" => (0., 0.5, END_EXACT_KNOT.as_slice(), [1., -2., 1.], 0.75),
        "inside" => (
            0.125,
            2.,
            START_INSIDE_SEGMENT.as_slice(),
            [2., -3., 1.],
            0.75,
        ),
        "diode" => (
            0.,
            2.,
            DIODE_ALIGNED.as_slice(),
            [0.25, -1.26775158854298375, 1.],
            0.0625,
        ),
        _ => panic!(),
    };
    let guess = job.import_f64(&init, &NO).unwrap().0;
    let (initial, _) = job
        .accept_native_mna_driven_initial_v1(
            permit.adaptive_mut().driven_mut(),
            &s,
            &guess,
            &program,
            t0,
            gm(3),
            nonlinear(),
            &NO,
        )
        .unwrap();
    let id = initial.descriptor();
    if mode == "aligned" || mode == "diode" {
        // Authentic previous N3a direct step remains callable; no legacy controller.
        // Direct H2 coarse/fine endpoint=2 and midpoint=1 miss the interior kink.
        let q = if diode {
            &DIODE_UNALIGNED[0]
        } else {
            &UNALIGNED_NO_PULSE_SEEN[0]
        };
        match job.trial_native_mna_adaptive_be_v1(
            permit.adaptive_mut(),
            &s,
            &program,
            &initial,
            2.,
            gm(3),
            nonlinear(),
            tol(a),
            &NO,
        ) {
            Ok((o, r)) => {
                check_trial(&r, q, id.state.lineage_id, a);
                let NativeMnaAdaptiveBeOutcomeV1::Accepted {
                    midpoint,
                    final_state,
                } = o
                else {
                    panic!("actual unaligned trial unexpectedly estimator rejected")
                };
                state(midpoint.as_slice(), &q.midpoint);
                state(final_state.as_slice(), &q.fine);
                println!(
                    "actual old direct {mode} H2 witness {:?}, midpoint {:?}, final {:?}",
                    r.worst,
                    midpoint.as_slice(),
                    final_state.as_slice()
                );
            }
            Err(e) if diode => {
                assert!(matches!(e.cause, NativeMnaAdaptiveBeCauseV1::Lower { .. }));
                println!(
                    "actual diode direct comparator lower refusal, not a zero estimate: {e:?}"
                );
            }
            Err(e) => panic!("actual unaligned direct lower refusal, not a zero estimate: {e:?}"),
        }
    }
    let (mut cursor, _) = job
        .begin_native_mna_adaptive_be_controller_v1(
            &mut permit,
            &s,
            &program,
            initial,
            policy(3, end, 0.125, 2., 2., a),
            &NO,
        )
        .unwrap();
    let mut previous = id.state.lineage_id;
    for (i, q) in refs.iter().enumerate() {
        let before = cursor.current().descriptor();
        let r = match job.advance_native_mna_adaptive_be_controller_v1(
            &mut permit,
            &s,
            &program,
            &mut cursor,
            &NO,
        ) {
            Ok(r) => r,
            Err(e) if diode => {
                assert_eq!(e.stage, NativeMnaAdaptiveBeControllerStageV1::Trial);
                assert!(matches!(
                    e.cause,
                    NativeMnaAdaptiveBeControllerCauseV1::Trial { .. }
                ));
                assert_eq!(cursor.status(), Status::Stopped(Code::LowerFailure));
                assert_eq!(cursor.current().descriptor(), before);
                assert_eq!(cursor.counters().accepted, i as u64);
                println!(
                    "actual optional nonlinear diode aligned lower refusal at prefix {i}: {e:?}"
                );
                return;
            }
            Err(e) => panic!("mandatory actual aligned lower refusal at prefix {i}: {e:?}"),
        };
        assert_eq!(r.outcome, Some(Outcome::Accepted));
        let k = r.knot.unwrap();
        let actual = [0., 0.5, 1., 2.];
        let lower = if q.from < 0.5 {
            0
        } else if q.from < 1. {
            1
        } else {
            2
        };
        check_knot(
            &k,
            q.from,
            lower,
            actual[lower as usize],
            Some((lower + 1, q.knot)),
            q.from == actual[lower as usize],
            4,
        );
        assert_eq!(k.program, program.descriptor());
        assert_eq!(r.cap_time_bits, Some(end.min(q.knot).to_bits()));
        assert_eq!(r.nominal_target_bits, Some(q.target.to_bits()));
        assert!(
            r.candidates
                .iter()
                .flatten()
                .all(|c| f64::from_bits(c.target_bits) <= end.min(q.knot))
        );
        let trial = r.trial.unwrap();
        check_trial(&trial, q, previous, a);
        let mid = cursor.older().unwrap();
        let last = cursor.current();
        state(mid.as_slice(), &q.midpoint);
        state(last.as_slice(), &q.fine);
        assert_eq!(
            mid.descriptor().state.x_owner_id,
            trial.steps[1].unwrap().x_owner_id
        );
        assert_eq!(
            last.descriptor().state.x_owner_id,
            trial.steps[2].unwrap().x_owner_id
        );
        assert_eq!(
            mid.descriptor().state.predecessor_lineage_id,
            Some(previous)
        );
        assert_eq!(
            last.descriptor().state.predecessor_lineage_id,
            Some(mid.descriptor().state.lineage_id)
        );
        previous = last.descriptor().state.lineage_id;
        assert_eq!(cursor.counters().issued, (i + 1) as u64);
        assert_eq!(cursor.counters().accepted, (i + 1) as u64);
        assert_eq!(cursor.counters().rejected, 0);
        println!(
            "actual knot-aligned {mode} t={} cap={} estimate={:?} state={:?}",
            q.target,
            f64::from_bits(r.cap_time_bits.unwrap()),
            trial.worst,
            last.as_slice()
        );
    }
    assert_eq!(cursor.status(), Status::Finished);
    let before = ctx.snapshot().unwrap();
    let r = job
        .advance_native_mna_adaptive_be_controller_v1(&mut permit, &s, &program, &mut cursor, &NO)
        .unwrap();
    assert_eq!(r.outcome, Some(Outcome::Finished));
    assert!(r.knot.is_none() && r.plan.is_none() && r.trial.is_none());
    assert_eq!(ctx.snapshot().unwrap().work_spent, before.work_spent);
}
#[test]
fn knot_pulse_discrimination() {
    pulse("aligned")
}
#[test]
fn knot_end_before() {
    pulse("before")
}
#[test]
fn knot_end_exact() {
    pulse("exact")
}
#[test]
fn knot_initial_inside_segment() {
    pulse("inside")
}
#[test]
fn knot_diode_mild_actual() {
    pulse("diode")
}
fn lookup(large: bool) {
    let l = caps();
    let (ctx, permit) =
        create_native_mna_drive_pwl_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let rc = job
        .import_u64(&[0, 0, 1, X, X, 2, 1, 0, X, X], &NO)
        .unwrap()
        .0;
    let pp = job.import_f64(&[1., 99.], &NO).unwrap().0;
    let src = job.bind_native_mna_source_v1(1, &rc, &pp, &NO).unwrap();
    let s = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = job.import_u64(&[1], &NO).unwrap().0;
    let times = if large {
        (0..100000).map(|i| i as f64).collect::<Vec<_>>()
    } else {
        vec![-2., -0., 0.5, 2.]
    };
    let k = times.len() as u64;
    let knots = job.import_f64(&times, &NO).unwrap().0;
    let table = job.import_f64(&vec![1.; times.len()], &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &knots, &table, &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let qs: Vec<(f64, u64, bool)> = if large {
        vec![
            (0., 0, true),
            (1., 1, true),
            (49151., 49151, true),
            (49151.75, 49151, false),
            (99998.5, 99998, false),
            (99999., 99999, true),
        ]
    } else {
        vec![
            (-2., 0, true),
            (-0.125, 0, false),
            (0., 1, true),
            (-0., 1, true),
            (0.25, 1, false),
            (0.5, 2, true),
            (1.25, 2, false),
            (2., 3, true),
        ]
    };
    for (t, i, exact) in qs {
        let r = job
            .next_native_mna_drive_knot_v1(&permit, &program, t, &NO)
            .unwrap();
        assert_eq!(r.program, program.descriptor());
        check_knot(
            &r,
            t,
            i,
            times[i as usize],
            times.get(i as usize + 1).map(|&v| (i + 1, v)),
            exact,
            k,
        );
        println!(
            "actual next knot k={k} time={t:?} lower={:?} next={:?} visits={} successor_read={} authorized={}",
            r.lower, r.next, r.search_visits, r.successor_read, r.lookup_work.authorized
        );
    }
    for t in [times[0] - 1., times[times.len() - 1] + 1.] {
        let e = job
            .next_native_mna_drive_knot_v1(&permit, &program, t, &NO)
            .unwrap_err();
        let NativeMnaDrivePwlErrorV1::Drive(e) = e else {
            panic!("{e:?}")
        };
        assert_eq!(e.stage, NativeMnaDriveStageV1::NextKnot);
        assert!(matches!(
            e.cause,
            NativeMnaDriveCauseV1::Input {
                operand: NativeMnaDriveOperandV1::TargetTime,
                code: NativeMnaDriveCodeV1::OutOfRange,
                ..
            }
        ));
    }
    let after = ctx.snapshot().unwrap();
    assert_eq!(before.live_owners, after.live_owners);
    assert_eq!(before.live_pin_slots, after.live_pin_slots);
    assert_eq!(before.committed_bytes, after.committed_bytes);
}
#[test]
fn knot_query_exact_interior_last_exterior_signed_zero() {
    lookup(false)
}
#[test]
#[ignore = "actual 100k genuine authored knots logarithmic query"]
fn knot_query_100k() {
    lookup(true)
}
fn grid(mode: &str) {
    let l = caps();
    let (ctx, mut permit) = create_native_mna_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let rc = job
        .import_u64(&[0, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X], &NO)
        .unwrap()
        .0;
    let pp = job.import_f64(&[1., 1., 1., 99.], &NO).unwrap().0;
    let src = job.bind_native_mna_source_v1(1, &rc, &pp, &NO).unwrap();
    let s = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = job.import_u64(&[2], &NO).unwrap().0;
    let big = 9007199254740992.;
    let (sub, times, hmin, h, hmax, end) = match mode {
        "odd" => (
            false,
            vec![big, big + 2., big + 4., big + 8.],
            1.,
            4.,
            8.,
            big + 8.,
        ),
        "even" => (false, vec![big, big + 4., big + 8.], 1., 2., 8., big + 8.),
        "min" => (false, vec![0., 0.0625, 0.5, 1.], 0.125, 0.5, 1., 1.),
        "signedzero" => (false, vec![-1., -0., 1.], 0.125, 1., 1., 0.),
        "minsub" => (
            true,
            vec![0., f64::from_bits(1), 1.],
            f64::from_bits(1),
            0.5,
            1.,
            1.,
        ),
        "oddsub" => (
            true,
            vec![0., f64::from_bits(3), 1.],
            f64::from_bits(1),
            0.5,
            1.,
            1.,
        ),
        _ => panic!(),
    };
    let knots = job.import_f64(&times, &NO).unwrap().0;
    let table = job.import_f64(&vec![1.; times.len()], &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &knots, &table, &NO)
        .unwrap();
    let guess = job.import_f64(&[1., -0.], &NO).unwrap().0;
    let t0 = times[0];
    let (initial, _) = job
        .accept_native_mna_driven_initial_v1(
            permit.adaptive_mut().driven_mut(),
            &s,
            &guess,
            &program,
            t0,
            gm(2),
            nonlinear(),
            &NO,
        )
        .unwrap();
    let id = initial.descriptor();
    let (mut cursor, _) = job
        .begin_native_mna_adaptive_be_controller_v1(
            &mut permit,
            &s,
            &program,
            initial,
            policy(2, end, hmin, h, hmax, 0.5),
            &NO,
        )
        .unwrap();
    let result = job.advance_native_mna_adaptive_be_controller_v1(
        &mut permit,
        &s,
        &program,
        &mut cursor,
        &NO,
    );
    if mode == "oddsub" {
        // Nominal three minsub is unsplittable, but legal downward neighbor
        // two minsub is a true grid within the knot; reciprocal/sample lower
        // failure must surface as actual LowerFailure, not a fictitious Grid stop.
        let e = result.unwrap_err();
        assert_eq!(e.stage, NativeMnaAdaptiveBeControllerStageV1::Trial);
        assert_eq!(e.completed.cap_time_bits, Some(times[1].to_bits()));
        let NativeMnaAdaptiveBeControllerCauseV1::Trial { error } = &e.cause else {
            panic!("{e:?}")
        };
        assert_eq!(error.stage, NativeMnaAdaptiveBeStageV1::Coarse);
        let g = error.completed.grid.unwrap();
        assert_eq!(g.target_time_bits, 2);
        assert_eq!(g.midpoint_time_bits, 1);
        assert!(matches!(
            error.cause,
            NativeMnaAdaptiveBeCauseV1::Lower { .. }
        ));
        assert_eq!(cursor.status(), Status::Stopped(Code::LowerFailure));
        assert_eq!(cursor.counters().issued, 1);
        assert_eq!(cursor.current().descriptor(), id);
        assert!(cursor.older().is_none());
        println!("actual odd subnormal neighbor lower refusal: {e:?}");
        return;
    }
    let r = result.unwrap();
    check_knot(
        &r.knot.unwrap(),
        t0,
        0,
        t0,
        Some((1, times[1])),
        true,
        times.len() as u64,
    );
    assert_eq!(r.cap_time_bits, Some(times[1].to_bits()));
    assert!(
        r.candidates
            .iter()
            .flatten()
            .all(|c| f64::from_bits(c.target_bits) <= times[1])
    );
    if mode == "signedzero" {
        assert_eq!(r.outcome, Some(Outcome::Accepted));
        assert_eq!(cursor.status(), Status::Finished);
        assert_eq!(
            cursor.current().descriptor().state.time_bits,
            (-0.0f64).to_bits()
        );
        assert_eq!(
            cursor.older().unwrap().descriptor().state.time_bits,
            (-0.5f64).to_bits()
        );
        assert_eq!(cursor.counters().issued, 1);
    } else if mode == "even" {
        assert_eq!(r.outcome, Some(Outcome::Accepted));
        assert_eq!(
            cursor.current().descriptor().state.time_bits,
            times[1].to_bits()
        );
        assert_eq!(
            cursor.older().unwrap().descriptor().state.time_bits,
            (big + 2.).to_bits()
        );
        assert_eq!(r.candidates.iter().flatten().count(), 2);
        assert_eq!(cursor.counters().issued, 1);
        state(cursor.current().as_slice(), &[1., 0.]);
        assert_eq!(cursor.status(), Status::Ready);
    } else {
        let code = if mode == "min" {
            Code::MinStep
        } else {
            Code::UnrepresentableGrid
        };
        assert_eq!(r.outcome, Some(Outcome::Stopped(code)));
        assert_eq!(cursor.status(), Status::Stopped(code));
        assert!(r.trial.is_none() && r.decision.is_none());
        assert_eq!(cursor.counters().issued, 0);
        assert_eq!(cursor.current().descriptor(), id);
        assert!(cursor.older().is_none());
        if mode == "min" {
            assert!(r.candidates.iter().all(Option::is_none));
        }
        if !sub && mode == "odd" {
            assert_eq!(r.candidates.iter().flatten().count(), 1);
        }
    }
    println!(
        "actual capped grid {mode} outcome {:?} candidates {:?}",
        r.outcome, r.candidates
    );
}
#[test]
fn knot_odd_ulp_cannot_cross() {
    grid("odd")
}
#[test]
fn knot_even_ulp_progress() {
    grid("even")
}
#[test]
fn knot_min_step_not_waived() {
    grid("min")
}
#[test]
fn knot_minsub_unsplittable() {
    grid("minsub")
}
#[test]
fn knot_odd_subnormal_grid() {
    grid("oddsub")
}

#[test]
fn knot_signed_zero_authored_endpoint_bits() {
    grid("signedzero")
}
