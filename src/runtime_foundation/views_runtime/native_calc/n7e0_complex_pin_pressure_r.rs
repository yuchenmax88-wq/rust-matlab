//! Actual second distinct plane pin pressure and rollback; child native_calc.rs.
use super::*;
use crate::resource_context_v1::ledger_v1::{ResourceLedgerHealthV1, create_resource_context_v1};
#[test]
fn n7e0_r_actual_second_plane_pin_fails_without_first_pin_leak() {
    let no = AtomicBool::new(false);
    let l = ResourceLimitsV1 {
        resident_bytes: 16,
        work_credits: 100,
        payload_bytes: 16,
        disk_bytes: 0,
        workers: 1,
    };
    let c = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 2,
            pins: 1,
            reservations: 1,
            metadata_bytes: u64::MAX,
        },
        &no,
    )
    .unwrap();
    let j = c.open_job(l, &no).unwrap();
    let a = j.import_f64(&[-0.], &no).unwrap().0;
    let ao = a.share();
    drop(a);
    let b = j.import_f64(&[-0.], &no).unwrap().0;
    let bo = b.share();
    drop(b);
    assert!(!ao.same_owner(&bo));
    let shape = Shape::new(&[1, 1], native_layout::POLICY).unwrap();
    let a = Value::dense(Dense::from_proven_tracked_f64(shape, ao.clone()));
    let b = Value::dense(Dense::from_proven_tracked_f64(shape, bo.clone()));
    let before = c.snapshot().unwrap();
    assert_eq!(
        (
            before.work_spent,
            before.payload_spent,
            before.allocator_attempts,
            before.committed_bytes,
            before.live_pin_slots
        ),
        (6, 16, 2, 16, 0)
    );
    let mut audit = GemmAudit::new(GemmExecutionProfileV2::OrdinaryF64V1);
    audit.dense = DenseAudit::Complex;
    let mut e = NativeExecution {
        job: &j,
        cancel: &no,
        failure: None,
        audit: &mut audit,
    };
    assert!(e.complex(&a, &b, shape, ROOT, 0).is_err());
    let after = c.snapshot().unwrap();
    assert_eq!(
        (
            after.work_spent,
            after.payload_spent,
            after.allocator_attempts,
            after.committed_bytes,
            after.pending_bytes,
            after.live_pin_slots,
            after.live_reservations
        ),
        (6, 16, 2, 16, 0, 0, 0)
    );
    assert_eq!(e.audit.dense_completed.factor, 0);
    e.failure = None;
    let z = e.complex(&a, &a, shape, ROOT, 0).unwrap();
    let pair = z.native_complex_owners().unwrap();
    assert!(pair[0].same_owner(&ao) && pair[1].same_owner(&ao));
    assert_eq!(e.audit.dense_completed.factor, 1);
    assert_eq!(c.snapshot().unwrap().live_pin_slots, 0);
    drop((e, z, a, b, ao, bo));
    drop(j);
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations,
            s.active_jobs
        ),
        (0, 0, 0, 0, 0, 0)
    );
    assert_eq!(s.health, ResourceLedgerHealthV1::Ready);
}
