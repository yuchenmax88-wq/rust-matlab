//! Public resource/authority regression for explicit rolling and scheduled physical refinement.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);

fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 2_000_000_000,
        payload_bytes: 128 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 1,
        owners: 128,
        reservations: 64,
        pins: 160,
        metadata_bytes: 2_000_000,
    }
}
fn request() -> ResourceRequestV1 {
    ResourceRequestV1::ExplicitV1(limits())
}
fn controller_work(w: NativeMnaNonlinearWorkV1) -> u128 {
    w.validate
        + w.initial_check
        + w.direction_schedule
        + w.original_csc
        + w.negative_rhs
        + w.normalization
        + w.normalized_csc
        + w.solver
        + w.original_audit
        + w.trial_schedule
        + w.candidate_scale
        + w.candidate_add
        + w.reevaluation_coefficient
        + w.reevaluation
        + w.decision
}
fn actual_paid(r: &NativeMnaDrivenAcceptanceReceiptV1) -> u128 {
    let a = &r.acceptance;
    let sample = match r.sample {
        NativeMnaDrivePwlReceiptV1::Exact(s) => s.time_validation.prepaid + s.lookup_work.prepaid,
        _ => panic!("expected genuine exact-knot borrowed sample"),
    };
    sample
        + a.time_validation.prepaid
        + a.initial_evaluation.work.prepaid
        + a.initial_evaluation
            .coefficient_work
            .map_or(0, |w| w.prepaid)
        + controller_work(a.nonlinear.work)
        + a.physical.work.prepaid
        + a.publication.prepaid
}
#[test]
fn rolling_refinement_public_exact_metadata_admission() {
    let t = quote_native_mna_driven_trajectory_physical_refinement_context_v1(request(), slots())
        .unwrap()
        .metadata;
    let s = quote_native_mna_driven_scheduled_physical_refinement_context_v1(request(), slots())
        .unwrap()
        .metadata;
    let tr = NATIVE_MNA_DRIVEN_TRAJECTORY_PHYSICAL_REFINEMENT_METADATA_ROLES_V1;
    let sr = NATIVE_MNA_DRIVEN_SCHEDULED_PHYSICAL_REFINEMENT_METADATA_ROLES_V1;
    assert_eq!(t.shell_bytes, *tr.iter().max().unwrap() as u64);
    assert_eq!(s.shell_bytes, *sr.iter().max().unwrap() as u64);
    assert_eq!(
        t.shell_bytes,
        NATIVE_MNA_DRIVEN_TRAJECTORY_PHYSICAL_REFINEMENT_METADATA_SHELL_BYTES_V1
    );
    assert_eq!(
        s.shell_bytes,
        NATIVE_MNA_DRIVEN_SCHEDULED_PHYSICAL_REFINEMENT_METADATA_SHELL_BYTES_V1
    );
    assert_eq!(
        tr[0],
        NATIVE_MNA_DRIVEN_TRAJECTORY_METADATA_ROLES_V1[0]
            + std::mem::size_of::<NativeMnaPhysicalRefinementPermitV1>()
    );
    assert_eq!(
        sr[4],
        NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[4]
            + std::mem::size_of::<NativeMnaPhysicalRefinementPermitV1>()
    );
    let mut ts = slots();
    ts.metadata_bytes = t.metadata_bytes;
    assert_eq!(
        create_native_mna_driven_trajectory_physical_refinement_context_v1(request(), ts, &NO)
            .unwrap()
            .0
            .metadata_quote(),
        t
    );
    ts.metadata_bytes -= 1;
    let e = quote_native_mna_driven_trajectory_physical_refinement_context_v1(request(), ts)
        .unwrap_err();
    assert_eq!(e.code, ResourceLedgerCodeV1::MetadataLimit);
    assert_eq!(
        (e.need, e.cap),
        (
            Some(t.metadata_bytes as u128),
            Some(ts.metadata_bytes as u128)
        )
    );
    assert!(
        matches!(create_native_mna_driven_trajectory_physical_refinement_context_v1(request(), ts, &NO), Err(e) if e.code == ResourceLedgerCodeV1::MetadataLimit)
    );
    let mut ss = slots();
    ss.metadata_bytes = s.metadata_bytes;
    assert_eq!(
        create_native_mna_driven_scheduled_physical_refinement_context_v1(request(), ss, &NO)
            .unwrap()
            .0
            .metadata_quote(),
        s
    );
    ss.metadata_bytes -= 1;
    let e = quote_native_mna_driven_scheduled_physical_refinement_context_v1(request(), ss)
        .unwrap_err();
    assert_eq!(e.code, ResourceLedgerCodeV1::MetadataLimit);
    assert_eq!(
        (e.need, e.cap),
        (
            Some(s.metadata_bytes as u128),
            Some(ss.metadata_bytes as u128)
        )
    );
    assert!(
        matches!(create_native_mna_driven_scheduled_physical_refinement_context_v1(request(), ss, &NO), Err(e) if e.code == ResourceLedgerCodeV1::MetadataLimit)
    );
}
#[test]
fn rolling_refinement_public_foreign_active_done_and_aliased_retirement() {
    let (ctx, mut permit, repair) =
        create_native_mna_driven_scheduled_physical_refinement_context_v1(request(), slots(), &NO)
            .unwrap();
    let (_foreign_ctx, _foreign_permit, foreign) =
        create_native_mna_driven_scheduled_physical_refinement_context_v1(request(), slots(), &NO)
            .unwrap();
    let job = ctx.open_job(limits(), &NO).unwrap();
    let x = u64::MAX;
    let rec = job
        .import_u64(&[0, 0, 1, x, x, 4, 0, 1, x, x, 2, 1, 0, x, x], &NO)
        .unwrap()
        .0;
    let par = job.import_f64(&[1., 1., 1., 99.], &NO).unwrap().0;
    let source = job.bind_native_mna_source_v1(1, &rec, &par, &NO).unwrap();
    let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let ord = job.import_u64(&[2], &NO).unwrap().0;
    let times = job.import_f64(&[0., 1., 2.], &NO).unwrap().0;
    let amplitudes = job.import_f64(&[1., 1., 1.], &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&structure, &ord, &times, &amplitudes, &NO)
        .unwrap();
    let methods = job.import_u64(&[0, 1, 2], &NO).unwrap().0;
    let before = job.snapshot().unwrap();
    let (schedule, plan_receipt) = job
        .bind_native_mna_driven_schedule_v1(&permit, &times, &methods, &NO)
        .unwrap();
    assert_eq!(plan_receipt.metadata_work.prepaid, 64);
    assert_eq!(plan_receipt.scan_work.prepaid, 48);
    assert_eq!(job.snapshot().unwrap().work_spent - before.work_spent, 112);
    let guess = job.import_f64(&[1., 0.], &NO).unwrap().0;
    let gm = GmresPolicyV1 {
        restart: 2,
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
    let (mut cursor, initial) = job
        .start_native_mna_driven_scheduled_trajectory_v1(
            &mut permit,
            &schedule,
            &structure,
            &guess,
            &program,
            gm,
            policy,
            &NO,
        )
        .unwrap();
    assert_eq!(
        (
            initial.selection.ordinal,
            initial.selection.method_tag,
            initial.selection.work.prepaid
        ),
        (0, 0, 16)
    );
    let first = cursor.current_descriptor();
    let base = ctx.snapshot().unwrap();
    let error = job
        .pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
            &mut permit,
            &foreign,
            &mut cursor,
            &structure,
            &program,
            None,
            gm,
            policy,
            &NO,
        )
        .unwrap_err();
    assert!(
        matches!(error, NativeMnaDrivenScheduledPhysicalRefinementErrorV1::Schedule {error} if error.stage==NativeMnaDrivenScheduleStageV1::Entry && matches!(error.cause,NativeMnaDrivenScheduleCauseV1::WrongPermitContext) && error.ordinal.is_none() && error.active_work.is_none())
    );
    assert_eq!(ctx.snapshot().unwrap(), base);
    assert_eq!(cursor.current_descriptor(), first);
    let mut previous = first;
    for i in 1..=2 {
        let before = job.snapshot().unwrap();
        let NativeMnaDrivenScheduledPhysicalRefinementPullV1::Advanced { selection, advance } = job
            .pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
                &mut permit,
                &repair,
                &mut cursor,
                &structure,
                &program,
                None,
                gm,
                policy,
                &NO,
            )
            .unwrap()
        else {
            panic!("early Finished")
        };
        assert_eq!(
            (
                selection.owner_ids,
                selection.ordinal,
                selection.target_time_bits,
                selection.method_tag,
                selection.work.prepaid
            ),
            (
                plan_receipt.descriptor.owner_ids,
                i,
                (i as f64).to_bits(),
                i,
                16
            )
        );
        let paid = match advance.receipt {
            NativeMnaDrivenTrajectoryPhysicalRefinementStepReceiptV1::BackwardEuler(r)
                if i == 1 =>
            {
                assert!(r.refinement.is_none());
                actual_paid(&r.acceptance)
            }
            NativeMnaDrivenTrajectoryPhysicalRefinementStepReceiptV1::Bdf2(r) if i == 2 => {
                assert!(r.refinement.is_none());
                assert_eq!(
                    (
                        r.acceptance.previous_lineage_id,
                        r.acceptance.older_lineage_id
                    ),
                    (previous.state.lineage_id, first.state.lineage_id)
                );
                actual_paid(&r.acceptance.acceptance)
            }
            _ => panic!("unexpected actual method"),
        };
        assert_eq!(
            job.snapshot().unwrap().work_spent - before.work_spent,
            16 + paid
        );
        assert_eq!(cursor.current_as_slice(), &[1., 0.]);
        assert_eq!(cursor.older_descriptor(), Some(previous));
        assert_eq!(
            cursor.current_descriptor().state.predecessor_lineage_id,
            Some(previous.state.lineage_id)
        );
        previous = cursor.current_descriptor();
        if i == 1 {
            assert!(advance.retired.is_none());
        } else {
            let retired = advance.retired.unwrap();
            assert_eq!(retired.descriptor(), first);
            assert_eq!(
                retired.as_slice().as_ptr(),
                cursor.current_as_slice().as_ptr()
            );
            assert_eq!(
                retired.as_slice().as_ptr(),
                cursor.older_as_slice().unwrap().as_ptr()
            );
            let b = ctx.snapshot().unwrap();
            drop(retired);
            assert_eq!(ctx.snapshot().unwrap(), b); // Distinct pin slot remains genuinely aliased.
        }
    }
    let base = ctx.snapshot().unwrap();
    assert!(
        matches!(job.pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(&mut permit,&foreign,&mut cursor,&structure,&program,None,gm,policy,&NO),Err(NativeMnaDrivenScheduledPhysicalRefinementErrorV1::Schedule{error}) if error.stage==NativeMnaDrivenScheduleStageV1::Entry && matches!(error.cause,NativeMnaDrivenScheduleCauseV1::WrongPermitContext))
    );
    assert!(matches!(
        job.pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
            &mut permit,
            &repair,
            &mut cursor,
            &structure,
            &program,
            None,
            gm,
            policy,
            &NO
        ),
        Ok(NativeMnaDrivenScheduledPhysicalRefinementPullV1::Finished { last_step_index: 2 })
    ));
    assert_eq!(ctx.snapshot().unwrap(), base);
}
