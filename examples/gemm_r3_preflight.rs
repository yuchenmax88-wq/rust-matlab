use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::*;
use std::sync::atomic::AtomicBool;
fn main() {
    let l = ResourceLimitsV1 {
        resident_bytes: 95,
        work_credits: 5000,
        payload_bytes: 64,
        disk_bytes: 0,
        workers: 1,
    };
    let slots = LedgerSlotsV1 {
        jobs: 1,
        owners: 3,
        reservations: 1,
        pins: 3,
        metadata_bytes: 32768,
    };
    let c = AtomicBool::new(false);
    let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots, &c).unwrap();
    let j = ctx.open_job(l, &c).unwrap();
    let a = j.import_f64(&[1., 2., 3., 4.], &c).unwrap().0;
    let b = j.import_f64(&[1., 2., 3., 4.], &c).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let e = j.gemm_f64(&a, [2, 2], &b, [2, 2], &c).err().unwrap();
    let after = ctx.snapshot().unwrap();
    assert_eq!(e.phase, NativeGemmPhaseV1::Admission);
    assert_eq!(e.work.prepaid, 0);
    assert_eq!(e.work.authorized, 0);
    assert_eq!(e.work.barriers, 1);
    assert_eq!(e.completed, [0; 5]);
    assert_eq!(e.requested_bytes, Some(32));
    assert_eq!(e.actual_capacity_bytes, None);
    assert_eq!(before, after);
    println!("early host preflight exact: {:?}", e);
}
