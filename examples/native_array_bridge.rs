//! Actual nonconstant rank-four resource-backed view and explicit materialization.
#[cfg(all(
    feature = "runtime-foundation-experimental",
    feature = "runtime-scalable-value-experimental"
))]
fn main() {
    use ruat::resource_context_v1::ledger_v1::{
        LedgerSlotsV1, NativeArrayMaterializeKindV1, ResourceLedgerCodeV1,
        create_resource_context_v1,
    };
    use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
    use ruat::runtime_experimental::host::native_array_v1::*;
    use std::sync::atomic::AtomicBool;
    let cancel = AtomicBool::new(false);
    let limits = ResourceLimitsV1 {
        resident_bytes: 8_000_000,
        work_credits: 10_000_000,
        payload_bytes: 3_000_000,
        disk_bytes: 0,
        workers: 1,
    };
    let context = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(ResourceLimitsV1 {
            workers: 2,
            ..limits
        }),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 8,
            reservations: 2,
            pins: 8,
            metadata_bytes: 65536,
        },
        &cancel,
    )
    .unwrap();
    let job = context.open_job(limits, &cancel).unwrap();
    let n = 41 * 37 * 79;
    fn value(i: u64) -> f64 {
        if i == 0 {
            -0.0
        } else {
            (i % 1021) as f64 - 510.0
        }
    }
    let input = (0..n).map(value).collect::<Vec<_>>();
    let (source, _) = job.import_f64(&input, &cancel).unwrap();
    drop(input);
    let a = NativeArrayHandleV1::from_pinned(&[41, 37, 79, 1], &source).unwrap();
    drop(source);
    let old = context.snapshot().unwrap();
    let v = a
        .slice(0, 40, 41, -1)
        .unwrap()
        .permute(&[2, 0, 3, 1])
        .unwrap()
        .broadcast_to(&[79, 41, 2, 37])
        .unwrap();
    assert_eq!(old, context.snapshot().unwrap());
    assert!(a.same_backing(&v));
    assert_eq!(v.descriptor().strides, [1517, -1, 0, 41, 0, 0, 0, 0]);
    assert_eq!(v.descriptor().offset, 40);
    assert_eq!(
        v.word_at(&[0, 0, 0, 0]),
        Err(NativeArrayErrorV1::Layout(
            NativeArrayLayoutCodeV1::Unpinned
        ))
    );
    assert!(v.reshape(&[79, 41 * 2 * 37]).is_err());
    assert!(v.as_dense().is_err());
    let pin = v.pin(&job, &cancel).unwrap();
    let other = context.open_job(limits, &cancel).unwrap();
    assert!(
        matches!(pin.materialize(&other,&cancel),Err(NativeArrayErrorV1::Materialize(e)) if e.kind==NativeArrayMaterializeKindV1::WrongJob)
    );
    drop(other);
    assert_eq!(pin.word_at(&[0, 40, 1, 0]).unwrap(), (-0.0f64).to_bits());
    let (m, receipt) = pin.materialize(&job, &cancel).unwrap();
    assert!(!v.same_backing(&m));
    assert_eq!(
        m.descriptor().strides,
        [1, 79, 79 * 41, 79 * 41 * 2, 0, 0, 0, 0]
    );
    assert_eq!(receipt.logical_elements, 2 * n);
    assert_eq!(receipt.work.prepaid, 12 * n as u128);
    assert_eq!(receipt.work.authorized, 12 * n as u128);
    assert_eq!(receipt.work.unused, 0);
    assert_eq!(receipt.work.barriers, 2);
    let materialized = m.pin(&job, &cancel).unwrap();
    for d in 0..37 {
        for c in 0..2 {
            for b in 0..41 {
                for f in 0..79 {
                    let i = 40 - b + 41 * d + 1517 * f;
                    assert_eq!(
                        materialized.word_at(&[f, b, c, d]).unwrap(),
                        value(i).to_bits()
                    );
                }
            }
        }
    }
    drop(materialized);
    drop(pin);
    let dense = m.reshape(&[79, 41 * 2 * 37]).unwrap().as_dense().unwrap();
    let array = dense.as_array();
    assert!(array.same_backing(&m));
    let (scaled, _) = dense.scale(&job, 2.0, &cancel).unwrap();
    let p = scaled.pin(&job, &cancel).unwrap();
    assert_eq!(p.as_f64()[0], 2.0 * value(40));
    drop(p);
    drop(scaled);
    let scalar = m.slice(0, 0, 0, 1).unwrap();
    assert_eq!(scalar.descriptor().logical_elements, 0);
    let (empty, empty_receipt) = scalar.materialize(&job, &cancel).unwrap();
    assert_eq!(empty_receipt.requested_bytes, 0);
    assert_eq!(empty_receipt.work.authorized, 0);
    assert_eq!(empty.descriptor().logical_elements, 0);
    assert!(scalar.word_at(&[0; 4]).is_err());
    drop(empty);
    let (single, _) = job.allocate_f64_fill(1, -0.0, &cancel).unwrap();
    let rank0 = NativeArrayHandleV1::from_pinned(&[], &single).unwrap();
    let r0 = rank0.pin(&job, &cancel).unwrap();
    assert_eq!(r0.word_at(&[]).unwrap(), (-0.0f64).to_bits());
    drop(r0);
    let giant = rank0
        .reshape(&[1])
        .unwrap()
        .broadcast_to(&[u64::MAX])
        .unwrap();
    assert!(
        matches!(giant.materialize(&job,&cancel),Err(NativeArrayErrorV1::Materialize(e)) if e.kind==NativeArrayMaterializeKindV1::Representation)
    );
    drop(giant);
    drop(rank0);
    drop(single);
    cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        matches!(v.materialize(&job,&cancel),Err(NativeArrayErrorV1::Ledger(e)) if e.code==ResourceLedgerCodeV1::Cancelled)
    );
    cancel.store(false, std::sync::atomic::Ordering::Relaxed);
    println!(
        "N-D exact output={} bytes={} work={} actions={} capacity={} role={} peak={}",
        receipt.logical_elements,
        receipt.requested_bytes,
        receipt.work.authorized,
        receipt.work.actions,
        receipt.actual_capacity_bytes,
        NATIVE_ARRAY_HOST_METADATA_ROLE_BYTES_V1,
        context.snapshot().unwrap().peak_resident_bytes
    );
}
#[cfg(not(all(
    feature = "runtime-foundation-experimental",
    feature = "runtime-scalable-value-experimental"
)))]
fn main() {
    eprintln!("enable native runtime");
}
