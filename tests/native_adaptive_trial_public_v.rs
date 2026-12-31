//! Independent exact discrete BE step doubling model, not continuum LTE.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
include!("../validation/native-adaptive-trial/reference.rs");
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
fn check(x: &[f64], expected: &[u64]) {
    assert_eq!(x.len(), expected.len());
    for (&a, &b) in x.iter().zip(expected) {
        let w = f64::from_bits(b);
        assert!(
            a.is_finite() && (a - w).abs() <= 256. * f64::EPSILON * w.abs(),
            "{a:?} expected {w:?}"
        );
    }
}
fn f(bits: &[u64]) -> Vec<f64> {
    bits.iter().copied().map(f64::from_bits).collect()
}
include!("../validation/native-adaptive-trial/full_dyadic_oracle.rs");
include!("../validation/native-adaptive-trial/offset_reference.rs");
struct Fixture {
    nodes: u64,
    records: Vec<u64>,
    params: Vec<f64>,
    drive: Vec<f64>,
    reference: [&'static [u64]; 4],
}
fn fixture(name: &str) -> Fixture {
    let (nodes, records, params, drive, reference) = match name {
        "rc" => (
            1,
            vec![2, 1, 0, X, X, 0, 0, 1, X, X, 4, 0, 1, X, X],
            vec![99., 1., 1., 0.],
            vec![5., 1.],
            RC,
        ),
        "rl" => (
            2,
            vec![1, 0, 2, X, X, 0, 0, 1, X, X, 5, 1, 2, X, X],
            vec![99., 1., 1., 0.],
            vec![5., 1.],
            RL,
        ),
        "rcl" => (
            1,
            vec![1, 0, 1, X, X, 0, 0, 1, X, X, 4, 0, 1, X, X, 5, 0, 1, X, X],
            vec![99., 1., 1., 0., 1., 0.],
            vec![0., 2.],
            RCL,
        ),
        "diode_rc" => (
            1,
            vec![2, 1, 0, X, X, 0, 0, 1, X, X, 6, 0, 1, X, X, 4, 0, 1, X, X],
            vec![99., 1., 0.0625, 1., 1., 0.],
            vec![0., 0.25],
            DIODE_RC,
        ),
        "rc_offset" => (
            1,
            vec![2, 1, 0, X, X, 0, 0, 1, X, X, 4, 0, 1, X, X],
            vec![99., 1., 1., 1.],
            vec![8., 6.],
            RC_OFFSET,
        ),
        "rl_offset" => (
            2,
            vec![1, 0, 2, X, X, 0, 0, 1, X, X, 5, 1, 2, X, X],
            vec![99., 1., 1., 1.],
            vec![8., 6.],
            RL_OFFSET,
        ),
        _ => panic!(),
    };
    Fixture {
        nodes,
        records,
        params,
        drive,
        reference,
    }
}
fn validate_direct(p: &NativeMnaDrivenAcceptanceReceiptV1) {
    let q = p.acceptance.physical.physical;
    assert!(
        q.max_kcl_relative <= 64. * f64::EPSILON
            && q.max_voltage_source_relative <= 64. * f64::EPSILON
            && q.max_storage_relative <= 64. * f64::EPSILON
    );
    let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = q.energy else {
        panic!("genuine BE receipt expected")
    };
    assert!(
        e.energy_balance_j.abs() <= e.energy_allowance_j
            && e.max_storage_energy_defect_j <= e.energy_allowance_j
    );
}
fn witness(
    r: &NativeMnaAdaptiveBeTrialReceiptV1,
    coarse: &[f64],
    fine: &[f64],
    nodes: u64,
    t: NativeMnaAdaptiveBeToleranceV1,
    accepted: bool,
) {
    assert_eq!(r.checked_coordinates, coarse.len() as u64);
    let w = r.worst.as_ref().expect("actual worst witness");
    let i = w.index as usize;
    assert_eq!(w.coarse_bits, coarse[i].to_bits());
    assert_eq!(w.fine_bits, fine[i].to_bits());
    assert_eq!(
        w.unit,
        if w.index < nodes {
            NativeMnaAdaptiveBeUnitV1::Voltage
        } else {
            NativeMnaAdaptiveBeUnitV1::Ampere
        }
    );
    let upper = f64::from_bits(w.difference_upper_bits);
    let lower = f64::from_bits(w.threshold_lower_bits);
    assert_eq!(
        independent_worst(coarse, fine, nodes, t),
        (i, w.difference_upper_bits, w.threshold_lower_bits)
    );
    let at = if w.index < nodes {
        t.absolute_v
    } else {
        t.absolute_a
    };
    assert!(mag(upper) >= diff(coarse[i], fine[i]));
    assert!(mag(lower) <= mag(at).add(prod(coarse[i].abs().max(fine[i].abs()), t.relative)));
    if accepted {
        for (j, (&c, &f)) in coarse.iter().zip(fine).enumerate() {
            let a = if (j as u64) < nodes {
                t.absolute_v
            } else {
                t.absolute_a
            };
            assert!(diff(c, f) <= mag(a).add(prod(c.abs().max(f.abs()), t.relative)));
        }
    } else {
        assert!(upper > lower);
    }
    for (j, s) in r.steps.iter().enumerate() {
        let s = s.as_ref().expect("real three BE steps");
        assert_eq!(
            s.time_bits,
            if j == 1 {
                0.5f64.to_bits()
            } else {
                1f64.to_bits()
            }
        );
        assert_eq!(
            s.h_bits,
            if j == 0 {
                1f64.to_bits()
            } else {
                0.5f64.to_bits()
            }
        );
        assert_eq!(
            s.sample_kind,
            if j == 1 {
                NativeMnaAdaptiveBeSampleKindV1::Interpolated
            } else {
                NativeMnaAdaptiveBeSampleKindV1::Exact
            }
        );
        assert_eq!(s.lower_knot_index, if j == 1 { 0 } else { 1 });
        assert_eq!(s.upper_knot_index, 1);
        assert!(
            s.max_kcl_relative <= 64. * f64::EPSILON
                && s.max_voltage_source_relative <= 64. * f64::EPSILON
                && s.max_storage_relative <= 64. * f64::EPSILON
        );
    }
    let [Some(c), Some(m), Some(f)] = r.steps else {
        panic!("three summaries")
    };
    assert_eq!(c.predecessor_lineage_id, m.predecessor_lineage_id);
    assert_eq!(f.predecessor_lineage_id, m.lineage_id);
    assert_eq!(c.step_index, m.step_index);
    assert_eq!(f.step_index, m.step_index + 1);
    assert_ne!(c.lineage_id, m.lineage_id);
    assert_ne!(f.lineage_id, c.lineage_id);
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
fn run_model(name: &str) {
    let d = fixture(name);
    let l = caps(false);
    let (ctx, mut permit) =
        create_native_mna_adaptive_be_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let records = job.import_u64(&d.records, &NO).unwrap().0;
    let params = job.import_f64(&d.params, &NO).unwrap().0;
    let s = job
        .bind_native_mna_source_v1(d.nodes, &records, &params, &NO)
        .unwrap();
    let shape = job.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let ord = job.import_u64(&[0], &NO).unwrap().0;
    let knots = job.import_f64(&[0., 1.], &NO).unwrap().0;
    let table = job.import_f64(&d.drive, &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&shape, &ord, &knots, &table, &NO)
        .unwrap();
    let guess = job.import_f64(&f(d.reference[0]), &NO).unwrap().0;
    let g = gm(guess.as_slice().len() as u64);
    let p = policy();
    let (initial, _) = job
        .accept_native_mna_driven_initial_v1(
            permit.driven_mut(),
            &shape,
            &guess,
            &program,
            0.,
            g,
            p,
            &NO,
        )
        .unwrap();
    let id = initial.descriptor();
    // Independent actual existing lower invokes same authentic current predictor, no future guesses.
    let (coarse, cr) = job
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &shape,
            initial.values(),
            &program,
            &initial,
            1.,
            g,
            p,
            &NO,
        )
        .unwrap();
    let (mid, mr) = job
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &shape,
            initial.values(),
            &program,
            &initial,
            0.5,
            g,
            p,
            &NO,
        )
        .unwrap();
    let fr = job.accept_native_mna_driven_be_v1(
        permit.driven_mut(),
        &shape,
        mid.values(),
        &program,
        &mid,
        1.,
        g,
        p,
        &NO,
    );
    let (fine, fr) = match fr {
        Ok(ok) => ok,
        Err(e) if name == "rc" || name == "rl" => {
            assert!(storage_law(&e), "{e:?}");
            check(coarse.as_slice(), d.reference[1]);
            check(mid.as_slice(), d.reference[2]);
            validate_direct(&cr);
            validate_direct(&mr);
            println!("original {name} actual strict Direct Fine refusal: {e:?}");
            drop(coarse);
            drop(mid);
            let before = ctx.snapshot().unwrap().live_owners;
            let t = NativeMnaAdaptiveBeToleranceV1 {
                absolute_v: 2.,
                absolute_a: 2.,
                relative: 0.,
            };
            let error = job
                .trial_native_mna_adaptive_be_v1(
                    &mut permit,
                    &shape,
                    &program,
                    &initial,
                    1.,
                    g,
                    p,
                    t,
                    &NO,
                )
                .unwrap_err();
            assert_eq!(error.stage, NativeMnaAdaptiveBeStageV1::Fine);
            let NativeMnaAdaptiveBeCauseV1::Lower { error: lower } = &error.cause else {
                panic!("{error:?}")
            };
            assert!(storage_law(lower), "{error:?}");
            assert!(
                error.completed.steps[0].is_some()
                    && error.completed.steps[1].is_some()
                    && error.completed.steps[2].is_none()
            );
            assert!(error.completed.comparison.is_none() && error.completed.publication.is_none());
            assert_eq!(ctx.snapshot().unwrap().live_owners, before);
            assert_eq!(initial.descriptor(), id);
            println!("original {name} actual trial Fine refusal (not complete): {error:?}");
            return;
        }
        Err(e) => panic!("unexpected lower refusal {name}: {e:?}"),
    };
    check(coarse.as_slice(), d.reference[1]);
    check(mid.as_slice(), d.reference[2]);
    check(fine.as_slice(), d.reference[3]);
    for rr in [&cr, &mr, &fr] {
        validate_direct(rr);
    }
    let ca = coarse.as_slice().to_vec();
    let fa = fine.as_slice().to_vec();
    let ma = mid.as_slice().to_vec();
    drop(coarse);
    drop(mid);
    drop(fine);
    let t = NativeMnaAdaptiveBeToleranceV1 {
        absolute_v: 2.,
        absolute_a: 2.,
        relative: 0.,
    };
    let (o, r) = job
        .trial_native_mna_adaptive_be_v1(&mut permit, &shape, &program, &initial, 1., g, p, t, &NO)
        .unwrap();
    witness(&r, &ca, &fa, d.nodes, t, true);
    let NativeMnaAdaptiveBeOutcomeV1::Accepted {
        midpoint,
        final_state,
    } = o
    else {
        panic!("loose trial should accept")
    };
    assert_eq!(midpoint.as_slice(), ma);
    assert_eq!(final_state.as_slice(), fa);
    assert_eq!(
        midpoint.descriptor().state.lineage_id,
        r.steps[1].unwrap().lineage_id
    );
    assert_eq!(
        final_state.descriptor().state.lineage_id,
        r.steps[2].unwrap().lineage_id
    );
    assert_eq!(
        final_state.descriptor().state.predecessor_lineage_id,
        Some(midpoint.descriptor().state.lineage_id)
    );
    assert_eq!(
        midpoint.descriptor().state.predecessor_lineage_id,
        Some(id.state.lineage_id)
    );
    drop(midpoint);
    drop(final_state);
    // Equality and predecessor-ULP cases are determined from the actual
    // represented coarse/fine states, not by assuming rounded analytic values.
    let max = greatest_upper(&ca, &fa);
    assert!(max > 0.);
    if name != "diode_rc" {
        // The upper endpoint is exact for the maximum whenever representable;
        // no need for an arbitrary fixed-grid assumption if any other coordinate is tiny.
        for (abs, accept) in [(max, true), (f64::from_bits(max.to_bits() - 1), false)] {
            let t = NativeMnaAdaptiveBeToleranceV1 {
                absolute_v: abs,
                absolute_a: abs,
                relative: 0.,
            };
            let before = ctx.snapshot().unwrap().live_owners;
            let (o, r) = job
                .trial_native_mna_adaptive_be_v1(
                    &mut permit,
                    &shape,
                    &program,
                    &initial,
                    1.,
                    g,
                    p,
                    t,
                    &NO,
                )
                .unwrap();
            witness(&r, &ca, &fa, d.nodes, t, accept);
            assert_eq!(
                matches!(o, NativeMnaAdaptiveBeOutcomeV1::Accepted { .. }),
                accept
            );
            drop(o);
            assert_eq!(ctx.snapshot().unwrap().live_owners, before);
        }
    }
    // Strict rejection with the very same genuine immutable predecessor and target.
    let strict = NativeMnaAdaptiveBeToleranceV1 {
        absolute_v: 1. / 1024.,
        absolute_a: 1. / 1024.,
        relative: 0.,
    };
    let before = ctx.snapshot().unwrap().live_owners;
    let (o, r) = job
        .trial_native_mna_adaptive_be_v1(
            &mut permit,
            &shape,
            &program,
            &initial,
            1.,
            g,
            p,
            strict,
            &NO,
        )
        .unwrap();
    assert!(matches!(o, NativeMnaAdaptiveBeOutcomeV1::Rejected));
    witness(&r, &ca, &fa, d.nodes, strict, false);
    assert_eq!(ctx.snapshot().unwrap().live_owners, before);
    assert_eq!(initial.descriptor(), id);
    check(initial.as_slice(), d.reference[0]);
    println!(
        "adaptive {name}: coarse={ca:?} midpoint={ma:?} fine={fa:?} witness={:?}",
        r.worst
    );
    if name == "rc" || name == "rc_offset" {
        // Analytic threshold witness with exact represented values, if arithmetic
        // selected rounded displacements differ still score actual directed bound.
        let exact_atol = if name == "rc" { 7. / 16. } else { 0.25f64 };
        for a in [exact_atol, f64::from_bits(exact_atol.to_bits() - 1)] {
            let t = NativeMnaAdaptiveBeToleranceV1 {
                absolute_v: a,
                absolute_a: 2.,
                relative: 1. / 16.,
            };
            let (o, r) = job
                .trial_native_mna_adaptive_be_v1(
                    &mut permit,
                    &shape,
                    &program,
                    &initial,
                    1.,
                    g,
                    p,
                    t,
                    &NO,
                )
                .unwrap();
            let accepted = matches!(o, NativeMnaAdaptiveBeOutcomeV1::Accepted { .. });
            witness(&r, &ca, &fa, d.nodes, t, accepted);
            if (ca == [0.5, 0.5] && fa == [1., 0.]) || (ca == [3.5, 2.5] && fa == [4., 2.]) {
                assert_eq!(accepted, a == exact_atol);
            }
        }
    }
    for (target, code) in [
        (0., NativeMnaAdaptiveBeCodeV1::NonIncreasingTarget),
        (f64::NAN, NativeMnaAdaptiveBeCodeV1::NonFiniteTarget),
        (
            f64::from_bits(1),
            NativeMnaAdaptiveBeCodeV1::UnequalHalfSteps,
        ),
        (
            f64::from_bits(3),
            NativeMnaAdaptiveBeCodeV1::UnequalHalfSteps,
        ),
    ] {
        let e = job
            .trial_native_mna_adaptive_be_v1(
                &mut permit,
                &shape,
                &program,
                &initial,
                target,
                g,
                p,
                t,
                &NO,
            )
            .unwrap_err();
        assert!(
            matches!(e.cause,NativeMnaAdaptiveBeCauseV1::Input{code:c,..} if c==code|| (target>0.&&target<f64::MIN_POSITIVE&&c==NativeMnaAdaptiveBeCodeV1::InvalidStep)),
            "{e:?}"
        );
        assert!(e.completed.steps.iter().all(Option::is_none));
        assert_eq!(initial.descriptor(), id);
    }
}
#[test]
fn adaptive_rc_pwl_and_threshold() {
    run_model("rc");
}
#[test]
fn adaptive_rl_pwl_and_threshold() {
    run_model("rl");
}
#[test]
fn adaptive_rcl_voltage_source_and_current_threshold() {
    run_model("rcl");
}
#[test]
fn adaptive_genuine_nonlinear_diode_rc() {
    run_model("diode_rc");
}
fn wide(n: u64) {
    let l = caps(true);
    let (ctx, mut permit) =
        create_native_mna_adaptive_be_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let mut rr = Vec::new();
    let mut pp = Vec::new();
    let mut ord = Vec::new();
    for k in 0..n {
        rr.extend([0, k, n, X, X, 4, k, n, X, X, 2, n, k, X, X]);
        pp.extend([1., 1., 1., 99.]);
        ord.push(3 * k + 2);
    }
    for k in 1..n {
        rr.extend([0, k - 1, k, X, X]);
        pp.push(1.);
    }
    let records = job.import_u64(&rr, &NO).unwrap().0;
    drop(rr);
    let params = job.import_f64(&pp, &NO).unwrap().0;
    drop(pp);
    let src = job
        .bind_native_mna_source_v1(n, &records, &params, &NO)
        .unwrap();
    let shape = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let q = shape.receipt().source;
    assert_eq!((q.nodes, q.devices, q.unknowns), (n, 4 * n - 1, 2 * n));
    let ord = job.import_u64(&ord, &NO).unwrap().0;
    let knots = job.import_f64(&[0., 1.], &NO).unwrap().0;
    let table = job.import_f64(&vec![1.; 2 * n as usize], &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&shape, &ord, &knots, &table, &NO)
        .unwrap();
    let mut x = vec![1.; n as usize];
    x.resize(2 * n as usize, -0.);
    let g = gm(2 * n);
    let p = policy();
    let guess = job.import_f64(&x, &NO).unwrap().0;
    let (initial, _) = job
        .accept_native_mna_driven_initial_v1(
            permit.driven_mut(),
            &shape,
            &guess,
            &program,
            0.,
            g,
            p,
            &NO,
        )
        .unwrap();
    let prev = initial.descriptor();
    let before = ctx.snapshot().unwrap();
    let t = NativeMnaAdaptiveBeToleranceV1 {
        absolute_v: 1. / 1024.,
        absolute_a: 1. / 2048.,
        relative: 1. / 16.,
    };
    let (o, r) = job
        .trial_native_mna_adaptive_be_v1(&mut permit, &shape, &program, &initial, 1., g, p, t, &NO)
        .unwrap();
    let NativeMnaAdaptiveBeOutcomeV1::Accepted {
        midpoint,
        final_state,
    } = o
    else {
        panic!("equilibrium must pass")
    };
    assert_eq!(r.checked_coordinates, 2 * n);
    let w = r.worst.unwrap();
    assert_eq!(w.index, 0);
    assert_eq!(w.difference_upper_bits, 0);
    assert_eq!(
        w.threshold_lower_bits,
        (1. / 1024. + 1. / 16.0f64).to_bits()
    );
    for a in [midpoint.as_slice(), final_state.as_slice()] {
        assert_eq!(a.len(), 2 * n as usize);
        for (k, &v) in a.iter().enumerate() {
            assert_eq!(v, if k < n as usize { 1. } else { 0. });
        }
    }
    assert_eq!(initial.descriptor(), prev);
    assert_eq!(
        initial.as_slice().last().unwrap().to_bits(),
        (-0.0f64).to_bits()
    );
    assert_eq!(
        final_state.descriptor().state.predecessor_lineage_id,
        Some(midpoint.descriptor().state.lineage_id)
    );
    println!(
        "actual adaptive connected equilibrium n={n} checked={} work={} peak={} witness={w:?}",
        r.checked_coordinates,
        ctx.snapshot().unwrap().work_spent,
        ctx.snapshot().unwrap().peak_resident_bytes
    );
    drop(midpoint);
    drop(final_state);
    assert_eq!(ctx.snapshot().unwrap().live_owners, before.live_owners);
}
#[test]
fn adaptive_connected_small_equilibrium() {
    wide(3)
}
#[test]
#[ignore = "explicit connected 100k-node actual step-doubling equilibrium; not arbitrary nonlinear scaling"]
fn adaptive_connected_100k_equilibrium() {
    wide(100000)
}

#[test]
fn adaptive_offset_rc() {
    run_model("rc_offset");
}
#[test]
fn adaptive_offset_rl() {
    run_model("rl_offset");
}
