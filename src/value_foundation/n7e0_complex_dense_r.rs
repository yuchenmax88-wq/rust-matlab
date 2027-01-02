//! Actual two-plane Dense ownership/opaque access and size invariants. Child value_foundation.rs.
#![cfg(all(
    feature = "runtime-scalable-value-experimental",
    feature = "runtime-foundation-experimental"
))]
use super::*;
use crate::resource_context_v1::{
    ResourceLimitsV1, ResourceRequestV1,
    ledger_v1::{LedgerSlotsV1, TrackedF64V1, create_resource_context_v1},
};
use std::{
    mem::{align_of, size_of},
    sync::atomic::AtomicBool,
};
static NO: AtomicBool = AtomicBool::new(false);
#[allow(dead_code)]
#[derive(Clone)]
enum PriorStorage {
    F64(Vec<f64>),
    Wire(Vec<u8>),
    TrackedF64(TrackedF64V1),
}
#[allow(dead_code)]
struct PriorDense {
    shape: Shape,
    dtype: DType,
    storage: PriorStorage,
    float_policy: FloatPolicy,
    quote: Quote,
}
#[test]
fn n7e0_r_actual_complex_dense_storage_identity_exact_caps_no_implicit_reads() {
    let l = ResourceLimitsV1 {
        resident_bytes: 48,
        work_credits: 1000,
        payload_bytes: 48,
        disk_bytes: 0,
        workers: 1,
    };
    let c = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 3,
            pins: 3,
            reservations: 1,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&[-0., f64::from_bits(1)], &NO).unwrap().0;
    let b = j.import_f64(&[-0., f64::from_bits(1)], &NO).unwrap().0;
    assert_ne!(a.owner_id(), b.owner_id());
    let t = Shape::new(&[2, 1], Policy::default()).unwrap();
    let before = c.snapshot().unwrap();
    let x = Dense::from_proven_tracked_c64(t, [a.share(), b.share()]).unwrap();
    let y = Dense::from_proven_tracked_c64(t, [a.share(), b.share()]).unwrap();
    let reversed = Dense::from_proven_tracked_c64(t, [b.share(), a.share()]).unwrap();
    let diagonal = Dense::from_proven_tracked_c64(t, [a.share(), a.share()]).unwrap();
    assert_eq!(x, y);
    assert_ne!(x, reversed);
    assert_ne!(x, diagonal);
    assert_eq!(x.dtype(), DType::C64);
    assert_eq!(x.shape(), t);
    assert!(x.finite_policy());
    assert_eq!(
        (x.quote().payload_bytes, x.quote().validation_words),
        (32, 0)
    );
    assert_eq!(
        (
            x.storage.len_bytes().unwrap(),
            x.storage.capacity_bytes().unwrap()
        ),
        (32, 32)
    );
    assert_eq!(
        (
            diagonal.storage.len_bytes().unwrap(),
            diagonal.storage.capacity_bytes().unwrap()
        ),
        (32, 16)
    );
    let owners = x.tracked_c64_owners().unwrap();
    assert!(owners[0].same_owner(&a.share()));
    assert!(owners[1].same_owner(&b.share()));
    assert!(x.tracked_f64_owner().is_none());
    assert!(x.storage.wire_bytes().is_err());
    assert!(x.storage.zero_copy_f64().is_err());
    assert!(x.word(&[0, 0], 0).is_err());
    assert!(x.word(&[0, 0], 1).is_err());
    let v = Value::dense(x);
    assert!(v.native_parts().is_none());
    let after = c.snapshot().unwrap();
    assert_eq!(
        (
            after.work_spent,
            after.payload_spent,
            after.allocator_attempts,
            after.committed_bytes,
            after.pending_bytes,
            after.live_owners,
            after.live_pin_slots,
            after.live_reservations
        ),
        (
            before.work_spent,
            before.payload_spent,
            before.allocator_attempts,
            before.committed_bytes,
            before.pending_bytes,
            before.live_owners,
            before.live_pin_slots,
            before.live_reservations
        )
    );
    drop((v, y, reversed, diagonal, a, b));
    drop(j);
    let after = c.snapshot().unwrap();
    assert_eq!(
        (
            after.committed_bytes,
            after.pending_bytes,
            after.live_owners,
            after.live_pin_slots,
            after.live_reservations,
            after.active_jobs
        ),
        (0, 0, 0, 0, 0, 0)
    );
    assert_eq!(size_of::<DenseStorage>(), size_of::<PriorStorage>());
    assert_eq!(align_of::<DenseStorage>(), align_of::<PriorStorage>());
    assert_eq!(size_of::<Dense>(), size_of::<PriorDense>());
    assert_eq!(align_of::<Dense>(), align_of::<PriorDense>());
}
