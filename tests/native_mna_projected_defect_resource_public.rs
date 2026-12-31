//! Public integration regression: actual driven unequal BDF2 VCCS history,
//! explicit old versus projected defect profiles, paid proof and cleanup.
//! The independent frozen R/V tests exercise finer action boundaries.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;

static NO: AtomicBool = AtomicBool::new(false);

fn live(c: &ResourceContextV1) -> (u64, u64, u32, u32, u32, u64) {
    let s = c.snapshot().unwrap();
    (
        s.committed_bytes,
        s.pending_bytes,
        s.live_owners,
        s.live_pin_slots,
        s.live_reservations,
        s.payload_spent,
    )
}

fn defect_failure(e: &NativeMnaDrivenAcceptanceErrorV1) -> &GmresExactDefectErrorV1 {
    let NativeMnaDrivenAcceptanceErrorV1::Acceptance { error, .. } = e else {
        panic!("actual driven failure {e:?}")
    };
    let NativeMnaInitialAcceptanceCauseV1::Nonlinear(n) = &error.cause else {
        panic!("actual acceptance failure {error:?}")
    };
    let NativeMnaNonlinearCauseV1::Correction(c) = &n.cause else {
        panic!("actual nonlinear failure {n:?}")
    };
    let NativeMnaCorrectionCauseV1::Defect(d) = &c.cause else {
        panic!("actual correction failure {c:?}")
    };
    d
}

fn near(actual: f64, expected: f64) {
    assert!(
        actual.is_finite() && (actual - expected).abs() <= 256. * f64::EPSILON * expected.abs(),
        "{actual:?} expected {expected:?}"
    );
}

// A successful old comparator is legal when the platform's actual
// normalized GMRES proposal already obeys the original-coordinate merit
// and physical gates. Validate the same independent physical solution in
// both policies; never infer proof work when there was no defect proposal.
fn check_solution(
    accepted: &NativeMnaDrivenAcceptedStateV1<'_>,
    r: &NativeMnaDrivenBdf2AcceptanceReceiptV1,
    previous: NativeMnaDrivenAcceptedStateDescriptorV1,
    initial: NativeMnaDrivenAcceptedStateDescriptorV1,
    policy: NativeMnaNonlinearPolicyV1,
) {
    assert_eq!(
        (r.previous_lineage_id, r.older_lineage_id),
        (previous.state.lineage_id, initial.state.lineage_id)
    );
    let a = r.acceptance.acceptance;
    assert_eq!(accepted.descriptor().state, a.state);
    assert_eq!(a.nonlinear.policy, policy);
    assert_eq!(a.nonlinear.final_x_owner_id, a.state.x_owner_id);
    assert_eq!(a.physical.descriptor.x_owner_id, a.state.x_owner_id);
    assert_eq!(
        a.nonlinear.final_decision.unwrap().outcome,
        NativeMnaNonlinearDecisionOutcomeV1::WithinRepresentedTolerance
    );
    assert!(a.nonlinear.counts.accepted_iterations > 0);
    assert_eq!(
        a.nonlinear.counts.directions_completed,
        a.nonlinear.counts.directions_issued
    );
    assert_eq!(
        a.nonlinear.counts.trials_completed,
        a.nonlinear.counts.trials_issued
    );
    assert_eq!(accepted.as_slice().len(), 4);
    // Independent R=C=G=1 BDF2 reference; h=1/2, predecessor 3/4.
    for (&v, want) in accepted
        .as_slice()
        .iter()
        .zip([9. / 8., 15. / 8., 0., 3. / 4.])
    {
        near(v, want);
    }
    let ph = a.physical.physical;
    for rel in [
        ph.max_kcl_relative,
        ph.max_voltage_source_relative,
        ph.max_storage_relative,
    ] {
        assert!(rel.is_finite() && (0. ..=64. * f64::EPSILON).contains(&rel));
    }
    near(ph.source_delivered_w, 135. / 64.);
    near(ph.resistor_absorbed_w, 81. / 64.);
    near(ph.capacitor_absorbed_w, 27. / 32.);
    let Some(NativeRlcIntervalEnergyV1::VariableBdf2(e)) = ph.energy else {
        panic!("actual unequal BDF2 energy audit missing");
    };
    near(e.source_work_j, 135. / 128.);
    near(e.resistor_work_j, 81. / 128.);
    near(e.capacitor_change_j, 45. / 128.);
    near(e.capacitor_discrete_defect_j, 9. / 128.);
    assert!(e.energy_balance_j.abs() <= e.energy_allowance_j);
    assert!(e.max_storage_energy_defect_j <= e.energy_allowance_j);
}

fn ratio(w: GmresDefectRatioWitnessV1) -> f64 {
    if w.numerator_mantissa == 0 {
        return 0.;
    }
    assert!(w.denominator_mantissa > 0 && w.row < 4);
    (w.numerator_mantissa as f64 / w.denominator_mantissa as f64)
        * 2f64.powi(w.numerator_exponent - w.denominator_exponent)
}

fn check_defect(n: NativeMnaNonlinearReceiptV1, projected: bool) {
    let d = n
        .last_completed_defect_refinement
        .expect("actual original-coordinate defect receipt");
    assert!(d.authorized_delta > 0 && d.actions_delta > 0);
    let residual = f64::from_bits(d.final_normalized_residual_bits);
    let tolerance = f64::from_bits(d.initial_progress.tolerance_bits.unwrap());
    assert!(residual.is_finite() && tolerance.is_finite() && (0. ..=tolerance).contains(&residual));
    match d.status {
        GmresExactDefectStatusV1::AlreadyAdequate => {
            assert!(ratio(d.current_bounds.upper) <= 64. * f64::EPSILON);
            assert!(d.correction_progress.is_none() && d.proposed_bounds.is_none());
            assert_eq!(d.changed_columns, 0);
            assert!(!d.rechecked);
            assert_eq!(n.last_completed_projection, None);
        }
        GmresExactDefectStatusV1::Refined => {
            let proposed = d.proposed_bounds.unwrap();
            assert!(ratio(proposed.upper) < ratio(d.current_bounds.lower));
            assert!(d.correction_progress.is_some() && d.rechecked);
            assert!(d.changed_columns > 0);
            if projected {
                let proof = n.last_completed_projection.expect("actual projected proof");
                assert_eq!(
                    proof.algorithm,
                    GmresExactProjectionAlgorithmV1::ExactOriginalSingletonV1
                );
                assert!(proof.changed_columns <= proof.proved_columns);
                assert!(proof.authorized_delta > 0 && proof.actions_delta > 0 && proof.rechecked);
                assert_eq!(
                    proof.final_normalized_residual_bits,
                    d.final_normalized_residual_bits
                );
            } else {
                assert_eq!(n.last_completed_projection, None);
            }
        }
    }
}

#[test]
fn projected_defect_public_unequal_vccs_history_ledger() {
    let limits = ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 1_000_000_000,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let request = ResourceRequestV1::ExplicitV1(limits);
    let mut slots = LedgerSlotsV1 {
        jobs: 1,
        owners: 96,
        reservations: 48,
        pins: 128,
        metadata_bytes: 1_000_000,
    };
    let quote = quote_native_mna_driven_context_v1(request, slots).unwrap();
    slots.metadata_bytes = quote.metadata.metadata_bytes;
    let mut denied = slots;
    denied.metadata_bytes -= 1;
    let err = quote_native_mna_driven_context_v1(request, denied).unwrap_err();
    assert_eq!(err.code, ResourceLedgerCodeV1::MetadataLimit);
    assert_eq!(
        (err.need, err.cap),
        (
            Some(slots.metadata_bytes as u128),
            Some(denied.metadata_bytes as u128)
        )
    );
    assert!(
        matches!(create_native_mna_driven_context_v1(request, denied, &NO),
        Err(e) if e.code == ResourceLedgerCodeV1::MetadataLimit)
    );
    let (ctx, mut permit) = create_native_mna_driven_context_v1(request, slots, &NO).unwrap();
    assert_eq!(ctx.metadata_quote(), quote.metadata);
    let job = ctx.open_job(limits, &NO).unwrap();
    {
        let na = u64::MAX;
        // Voltage source rail to ground, grounded R and C, VCCS sensing rail.
        let records = job
            .import_u64(
                &[
                    1, 1, 2, na, na, 0, 0, 2, na, na, 4, 0, 2, na, na, 3, 2, 0, 1, 2,
                ],
                &NO,
            )
            .unwrap()
            .0;
        let params = job.import_f64(&[99., 1., 1., 0., 1.], &NO).unwrap().0;
        let source = job
            .bind_native_mna_source_v1(2, &records, &params, &NO)
            .unwrap();
        let shape = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
        let ord = job.import_u64(&[0], &NO).unwrap().0;
        let times = job.import_f64(&[0., 1., 1.5], &NO).unwrap().0;
        let amps = job.import_f64(&[1.5, 1.5, 1.875], &NO).unwrap().0;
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
        let old = NativeMnaNonlinearPolicyV1 {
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
        let projected = NativeMnaNonlinearPolicyV1 {
            direction_profile: NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement,
            ..old
        };
        let guess = job.import_f64(&[0., 1.5, 0., 1.5], &NO).unwrap().0;
        let (initial, _) = job
            .accept_native_mna_driven_initial_v1(
                &mut permit,
                &shape,
                &guess,
                &program,
                0.,
                gm,
                old,
                &NO,
            )
            .unwrap();
        let (previous, _) = job
            .accept_native_mna_driven_be_v1(
                &mut permit,
                &shape,
                initial.values(),
                &program,
                &initial,
                1.,
                gm,
                old,
                &NO,
            )
            .unwrap();
        assert_eq!(initial.as_slice(), [0., 1.5, 0., 1.5]);
        let initial_descriptor = initial.descriptor();
        let previous_descriptor = previous.descriptor();
        let previous_values = previous.as_slice().to_vec();
        let baseline = live(&ctx);
        let pre_old_work = ctx.snapshot().unwrap().work_spent;

        let old_result = job.accept_native_mna_driven_bdf2_v1(
            &mut permit,
            &shape,
            previous.values(),
            &program,
            &previous,
            &initial,
            1.5,
            gm,
            old,
            &NO,
        );
        match old_result {
            Ok((accepted_old, receipt_old)) => {
                check_solution(
                    &accepted_old,
                    &receipt_old,
                    previous_descriptor,
                    initial_descriptor,
                    old,
                );
                check_defect(receipt_old.acceptance.acceptance.nonlinear, false);
                drop(accepted_old);
            }
            Err(old_error) => {
                let d = defect_failure(&old_error);
                assert_eq!(d.stage, GmresExactDefectStageV1::Merit);
                assert!(matches!(
                    d.cause,
                    GmresExactDefectFailureCauseV1::Local {
                        cause: GmresExactDefectLocalCauseV1::Refusal {
                            code: GmresExactDefectRefusalV1::MeritNotStrictlyImproved,
                            ..
                        },
                        ..
                    }
                ));
                assert_eq!(d.partial.projected_proof, None);
                assert_eq!(
                    (d.partial.compared_columns, d.partial.adopted_columns),
                    (0, 0)
                );
            }
        };
        assert_eq!(live(&ctx), baseline);
        let pre_projected_work = ctx.snapshot().unwrap().work_spent;
        assert!(pre_projected_work > pre_old_work);

        // SAME authentic history AND predictor; only direction profile changes.
        let (accepted, r) = job
            .accept_native_mna_driven_bdf2_v1(
                &mut permit,
                &shape,
                previous.values(),
                &program,
                &previous,
                &initial,
                1.5,
                gm,
                projected,
                &NO,
            )
            .unwrap();
        check_solution(
            &accepted,
            &r,
            previous_descriptor,
            initial_descriptor,
            projected,
        );
        // Projected must honor genuinely issued proof or genuinely adequate
        // no-proof path. The distinct carrier specializations need not take
        // the same GMRES trajectory as the old comparator.
        check_defect(r.acceptance.acceptance.nonlinear, true);
        assert!(ctx.snapshot().unwrap().work_spent > pre_projected_work);
        assert_eq!(
            ctx.snapshot().unwrap().work_spent,
            job.snapshot().unwrap().work_spent
        );
        assert_eq!(
            (initial.descriptor(), previous.descriptor()),
            (initial_descriptor, previous_descriptor)
        );
        assert_eq!(initial.as_slice(), [0., 1.5, 0., 1.5]);
        assert_eq!(previous.as_slice(), previous_values.as_slice());
        drop(accepted);
        assert_eq!(live(&ctx), baseline);
    }
    let end = ctx.snapshot().unwrap();
    assert_eq!(
        (
            end.committed_bytes,
            end.pending_bytes,
            end.live_owners,
            end.live_pin_slots,
            end.live_reservations
        ),
        (0, 0, 0, 0, 0)
    );
    let job_end = job.snapshot().unwrap();
    assert_eq!(
        (end.work_spent, end.payload_spent),
        (job_end.work_spent, job_end.payload_spent)
    );
}
