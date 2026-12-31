// Diagnostic after genuine frozen CLI refusal: preserve current predictor
// error, then independently justified adequate candidate, SAME authentic history.
// Not an alternate product route or successful CLI result.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
fn near(a: f64, b: f64) {
    assert!(
        a.is_finite() && (a - b).abs() <= 256. * f64::EPSILON * b.abs(),
        "{a:?} expected {b:?}"
    );
}
fn exercise(signed: bool) {
    let limits = ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 1_000_000_000,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let (ctx, mut permit) = create_native_mna_driven_context_v1(
        ResourceRequestV1::ExplicitV1(limits),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 96,
            reservations: 48,
            pins: 128,
            metadata_bytes: 1_000_000,
        },
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(limits, &NO).unwrap();
    let z = u64::MAX;
    let (ci, rail, target, initial_x, prev_x, next_x) = if signed {
        (
            2.,
            [1., 1., -5. / 8.],
            2.,
            [2., 1., 0., -3.],
            [0.5, 1., 0., -1.5],
            [0.25, -5. / 8., 0., 3. / 8.],
        )
    } else {
        (
            0.,
            [1.5, 1.5, 15. / 8.],
            1.5,
            [0., 1.5, 0., 1.5],
            [3. / 4., 1.5, 0., 3. / 4.],
            [9. / 8., 15. / 8., 0., 3. / 4.],
        )
    };
    let mut raw = vec![1, 1, 2, z, z, 0, 0, 2, z, z, 4, 0, 2, z, z];
    raw.extend(if signed {
        [3, 0, 2, 1, 2]
    } else {
        [3, 2, 0, 1, 2]
    });
    let records = job.import_u64(&raw, &NO).unwrap().0;
    let params = job.import_f64(&[99., 1., 1., ci, 1.], &NO).unwrap().0;
    let src = job
        .bind_native_mna_source_v1(2, &records, &params, &NO)
        .unwrap();
    let shape = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = job.import_u64(&[0], &NO).unwrap().0;
    let times = job.import_f64(&[0., 1., target], &NO).unwrap().0;
    let amps = job.import_f64(&rail, &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&shape, &ord, &times, &amps, &NO)
        .unwrap();
    let gm = GmresPolicyV1 {
        restart: 4,
        max_iterations: 128,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    };
    let policy = NativeMnaNonlinearPolicyV1 {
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
        max_accepted_iterations: 8,
        max_backtracks_per_direction: 4,
    };
    let g = job.import_f64(&initial_x, &NO).unwrap().0;
    let (initial, _) = job
        .accept_native_mna_driven_initial_v1(&mut permit, &shape, &g, &program, 0., gm, policy, &NO)
        .unwrap();
    let (prev, _) = job
        .accept_native_mna_driven_be_v1(
            &mut permit,
            &shape,
            initial.values(),
            &program,
            &initial,
            1.,
            gm,
            policy,
            &NO,
        )
        .unwrap();
    assert_eq!(initial.as_slice(), initial_x.as_slice());
    for (&a, b) in prev.as_slice().iter().zip(prev_x) {
        near(a, b)
    }
    // Storage history is voltage, not previous current; preserve genuine states.
    assert_eq!(prev.as_slice()[0].to_bits(), prev_x[0].to_bits());
    println!(
        "actual signed={signed} initial {:?} prev {:?}",
        initial.as_slice(),
        prev.as_slice()
    );
    let first = job.accept_native_mna_driven_bdf2_v1(
        &mut permit,
        &shape,
        prev.values(),
        &program,
        &prev,
        &initial,
        target,
        gm,
        policy,
        &NO,
    );
    match first {
        Ok((actual, r)) => {
            println!(
                "direct current-predictor diagnostic unexpectedly succeeded: {:?} {:?}",
                actual.as_slice(),
                r.acceptance.acceptance.physical.physical
            );
        }
        Err(err) => {
            println!("actual direct current-predictor typed refusal signed={signed}: {err:#?}");
            match &err {
                NativeMnaDrivenAcceptanceErrorV1::Acceptance { error, .. } => match &error.cause {
                    NativeMnaInitialAcceptanceCauseV1::Nonlinear(e) => match &e.cause {
                        NativeMnaNonlinearCauseV1::Correction(c) => match &c.cause {
                            NativeMnaCorrectionCauseV1::Defect(d) => println!(
                                "actual nested Defect stage {:?} cause {:?}",
                                d.stage, d.cause
                            ),
                            other => panic!("wrong correction cause {other:?}"),
                        },
                        other => panic!("wrong nonlinear cause {other:?}"),
                    },
                    other => panic!("wrong acceptance cause {other:?}"),
                },
                other => panic!("wrong driven error {other:?}"),
            }
        }
    }
    // Explicit isolated physical acceptance, not hidden predictor fallback.
    let exact = job.import_f64(&next_x, &NO).unwrap().0;
    let (actual, r) = job
        .accept_native_mna_driven_bdf2_v1(
            &mut permit,
            &shape,
            &exact,
            &program,
            &prev,
            &initial,
            target,
            gm,
            policy,
            &NO,
        )
        .unwrap();
    assert_eq!(actual.as_slice(), exact.as_slice());
    assert_eq!(r.previous_lineage_id, prev.descriptor().state.lineage_id);
    assert_eq!(r.older_lineage_id, initial.descriptor().state.lineage_id);
    assert_eq!(
        r.acceptance.acceptance.disposition,
        NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
    );
    assert_eq!(
        r.acceptance.acceptance.nonlinear.counts.directions_issued,
        0
    );
    let ph = r.acceptance.acceptance.physical.physical;
    if signed {
        near(ph.source_delivered_w, 5. / 32.);
        near(ph.resistor_absorbed_w, 1. / 16.);
        near(ph.capacitor_absorbed_w, 3. / 32.);
        let Some(NativeRlcIntervalEnergyV1::Bdf2(e)) = ph.energy else {
            panic!("fixed")
        };
        near(e.capacitor_change_j, -3. / 32.);
        near(e.capacitor_discrete_defect_j, 3. / 16.);
        near(e.capacitor_g_change_j, -19. / 64.);
        near(e.capacitor_g_dissipation_j, 25. / 64.);
    } else {
        near(ph.source_delivered_w, 135. / 64.);
        near(ph.resistor_absorbed_w, 81. / 64.);
        near(ph.capacitor_absorbed_w, 27. / 32.);
        let Some(NativeRlcIntervalEnergyV1::VariableBdf2(e)) = ph.energy else {
            panic!("variable")
        };
        near(e.source_work_j, 135. / 128.);
        near(e.resistor_work_j, 81. / 128.);
        near(e.capacitor_change_j, 45. / 128.);
        near(e.capacitor_discrete_defect_j, 9. / 128.);
    }
    println!(
        "actual exact-candidate isolated physical acceptance signed={signed} {:?} {:?}",
        actual.as_slice(),
        ph
    );
}
#[test]
fn changing_rail_unequal_physical_isolation() {
    exercise(false)
}
#[test]
fn changing_rail_signed_physical_isolation() {
    exercise(true)
}
