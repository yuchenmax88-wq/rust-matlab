//! Public resource/authority regression for explicit physical refinement.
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
fn context() -> (
    ResourceContextV1,
    NativeMnaDrivenPermitV1,
    NativeMnaPhysicalRefinementPermitV1,
) {
    create_native_mna_driven_physical_refinement_context_v1(request(), slots(), &NO).unwrap()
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
fn physical_refinement_public_exact_metadata_admission() {
    let m = quote_native_mna_driven_physical_refinement_context_v1(request(), slots())
        .unwrap()
        .metadata;
    let roles = NATIVE_MNA_DRIVEN_PHYSICAL_REFINEMENT_METADATA_ROLES_V1;
    assert_eq!(m.shell_bytes, *roles.iter().max().unwrap() as u64);
    assert_eq!(
        m.shell_bytes,
        NATIVE_MNA_DRIVEN_PHYSICAL_REFINEMENT_METADATA_SHELL_BYTES_V1
    );
    let mut s = slots();
    s.metadata_bytes = m.metadata_bytes;
    let (ctx, _, _) =
        create_native_mna_driven_physical_refinement_context_v1(request(), s, &NO).unwrap();
    assert_eq!(ctx.metadata_quote(), m);
    s.metadata_bytes -= 1;
    let error = quote_native_mna_driven_physical_refinement_context_v1(request(), s).unwrap_err();
    assert_eq!(error.code, ResourceLedgerCodeV1::MetadataLimit);
    assert_eq!(
        (error.need, error.cap),
        (
            Some(m.metadata_bytes as u128),
            Some(s.metadata_bytes as u128)
        )
    );
    assert!(
        matches!(create_native_mna_driven_physical_refinement_context_v1(request(), s, &NO), Err(e) if e.code == ResourceLedgerCodeV1::MetadataLimit)
    );
}
#[test]
fn physical_refinement_public_foreign_capability_and_adequate_no_repair() {
    let (ctx, mut permit, repair) = context();
    let (_other_ctx, _other_permit, foreign) = context();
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
    let times = job.import_f64(&[0., 2.], &NO).unwrap().0;
    let amplitudes = job.import_f64(&[1., 1.], &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&structure, &ord, &times, &amplitudes, &NO)
        .unwrap();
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
    let (initial, _) = job
        .accept_native_mna_driven_initial_v1(
            &mut permit,
            &structure,
            &guess,
            &program,
            0.,
            gm,
            policy,
            &NO,
        )
        .unwrap();
    let initial_descriptor = initial.descriptor();
    let original = job.snapshot().unwrap();
    let context_before = ctx.snapshot().unwrap();
    let err = job
        .accept_native_mna_driven_be_with_physical_refinement_v1(
            &mut permit,
            &foreign,
            &structure,
            &guess,
            &program,
            &initial,
            2.,
            gm,
            policy,
            &NO,
        )
        .unwrap_err();
    assert_eq!(
        err.refusal,
        NativeMnaPhysicalRefinementRefusalV1::WrongPermitContext
    );
    assert!(
        matches!(err.cause, NativeMnaPhysicalRefinementCauseV1::Lower {error: NativeMnaDrivenAcceptanceErrorV1::Acceptance {error, sample: None}} if error.stage == NativeMnaInitialAcceptanceStageV1::Entry && matches!(error.cause, NativeMnaInitialAcceptanceCauseV1::WrongPermitContext))
    );
    assert!(err.refinement.is_none() && err.first_failure.is_none());
    assert_eq!(original, job.snapshot().unwrap());
    assert_eq!(context_before, ctx.snapshot().unwrap());
    let (old, old_receipt) = job
        .accept_native_mna_driven_be_v1(
            &mut permit,
            &structure,
            &guess,
            &program,
            &initial,
            2.,
            gm,
            policy,
            &NO,
        )
        .unwrap();
    let before = job.snapshot().unwrap();
    assert_eq!(
        before.work_spent - original.work_spent,
        actual_paid(&old_receipt)
    );
    let context_before = ctx.snapshot().unwrap();
    let (new, receipt) = job
        .accept_native_mna_driven_be_with_physical_refinement_v1(
            &mut permit,
            &repair,
            &structure,
            &guess,
            &program,
            &initial,
            2.,
            gm,
            policy,
            &NO,
        )
        .unwrap();
    assert!(receipt.refinement.is_none());
    assert_eq!(
        receipt
            .acceptance
            .acceptance
            .nonlinear
            .counts
            .directions_issued,
        0
    );
    assert_eq!(
        receipt.acceptance.acceptance.nonlinear.work.initial_check,
        42
    );
    assert_eq!(
        actual_paid(&receipt.acceptance),
        actual_paid(&old_receipt) + 2
    );
    assert_eq!(new.as_slice(), &[1., 0.]);
    assert_eq!(new.values().owner_id(), old.values().owner_id());
    assert_eq!(
        new.descriptor().state.lineage_id,
        old.descriptor().state.lineage_id + 1
    );
    assert_eq!(
        new.descriptor().state.predecessor_lineage_id,
        Some(initial_descriptor.state.lineage_id)
    );
    assert_eq!(
        receipt.acceptance.acceptance.physical.descriptor.x_owner_id,
        new.values().owner_id()
    );
    drop(new);
    let after = job.snapshot().unwrap();
    let context_after = ctx.snapshot().unwrap();
    assert_eq!(
        after.work_spent - before.work_spent,
        actual_paid(&receipt.acceptance)
    );
    assert_eq!(
        (
            after.pinned_bytes,
            after.pending_bytes,
            after.distinct_pins,
            after.live_reservations
        ),
        (
            before.pinned_bytes,
            before.pending_bytes,
            before.distinct_pins,
            before.live_reservations
        )
    );
    assert_eq!(
        (
            context_after.committed_bytes,
            context_after.pending_bytes,
            context_after.live_owners,
            context_after.live_pin_slots,
            context_after.live_reservations
        ),
        (
            context_before.committed_bytes,
            context_before.pending_bytes,
            context_before.live_owners,
            context_before.live_pin_slots,
            context_before.live_reservations
        )
    );
    assert_eq!(initial.descriptor(), initial_descriptor);
    assert_eq!(initial.as_slice(), &[1., 0.]);
    assert_eq!(par.as_slice()[3], 99.);
}
