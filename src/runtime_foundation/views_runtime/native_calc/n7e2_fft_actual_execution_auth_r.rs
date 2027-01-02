//! Direct shared NativeExecution authentic source and fresh output pair.
//! Child native_calc.rs; no alternate runtime.
use super::*;
use crate::resource_context_v1::ledger_v1::{ResourceContextV1, create_resource_context_v1};
use crate::value_foundation::views::StridedLayout;
static NO: AtomicBool = AtomicBool::new(false);
fn ctx() -> (ResourceContextV1, ResourceLimitsV1) {
    let l = ResourceLimitsV1 {
        resident_bytes: 512,
        work_credits: 10000,
        payload_bytes: 512,
        disk_bytes: 0,
        workers: 1,
    };
    (
        create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(ResourceLimitsV1 { workers: 2, ..l }),
            LedgerSlotsV1 {
                jobs: 2,
                owners: 12,
                pins: 8,
                reservations: 2,
                metadata_bytes: u64::MAX,
            },
            &NO,
        )
        .unwrap(),
        l,
    )
}
#[test]
fn n7e2_r_actual_execution_foreign_shape_canonical_and_fresh_pair() {
    let (c, l) = ctx();
    let j = c.open_job(l, &NO).unwrap();
    let j2 = c.open_job(l, &NO).unwrap();
    let (f, fl) = ctx();
    let fj = f.open_job(fl, &NO).unwrap();
    let a = j.import_f64(&[1., 0., 0., 0.], &NO).unwrap().0;
    let b = j2.import_f64(&[1., 0., 0., 0.], &NO).unwrap().0;
    let foreign = fj.import_f64(&[1., 0., 0., 0.], &NO).unwrap().0;
    let shape = Shape::new(&[4, 1], native_layout::POLICY).unwrap();
    let matrix = Shape::new(&[2, 2], native_layout::POLICY).unwrap();
    let va = Value::dense(Dense::from_proven_tracked_f64(shape, a.share()));
    let vb = Value::dense(Dense::from_proven_tracked_f64(shape, b.share()));
    let vf = Value::dense(Dense::from_proven_tracked_f64(shape, foreign.share()));
    let vm = Value::dense(Dense::from_proven_tracked_f64(matrix, a.share()));
    let reverse = va
        .native_view(
            StridedLayout::canonical(shape, 4)
                .unwrap()
                .slice(0, 3, 4, -1, native_layout::POLICY, 4)
                .unwrap(),
        )
        .unwrap();
    let mut audit = GemmAudit::new(GemmExecutionProfileV2::OrdinaryF64V1);
    let mut rows = Vec::new();
    rows.try_reserve_exact(2).unwrap();
    assert_eq!(rows.capacity(), 2);
    audit.dense = DenseAudit::ComplexFft(rows);
    let mut ex = NativeExecution {
        job: &j,
        cancel: &NO,
        failure: None,
        audit: &mut audit,
    };
    let before = c.snapshot().unwrap();
    for (v, s) in [(&vf, shape), (&vm, matrix), (&reverse, shape)] {
        let e = ex.fft(v, false, s, ROOT, 1).err().unwrap();
        assert_eq!(e.kind, "R_NATIVE_FFT_SOURCE");
        assert!(ex.failure.as_ref().unwrap().sparse.is_none());
        assert!(ex.audit.fft_operations().is_empty());
        ex.failure = None;
        let after = c.snapshot().unwrap();
        assert_eq!(
            (
                after.work_spent,
                after.allocator_attempts,
                after.pending_bytes,
                after.live_pin_slots
            ),
            (
                before.work_spent,
                before.allocator_attempts,
                before.pending_bytes,
                before.live_pin_slots
            )
        );
    }
    // Same-context owner from another job is legitimately re-pinned to
    // current job, rather than transferring a stale prior pin.
    let z = ex.fft(&vb, false, shape, ROOT, 1).unwrap();
    let owners = z.native_complex_owners().unwrap();
    assert!(!owners[0].same_owner(&owners[1]));
    assert!(!owners[0].same_owner(&b.share()) && !owners[1].same_owner(&b.share()));
    let r = ex.audit.fft_operations()[0];
    assert_eq!(r.source_owner_ids, [Some(b.owner_id()), None]);
    assert_eq!(
        r.output_owner_ids,
        [owners[0].owner_id(), owners[1].owner_id()]
    );
    assert_eq!(r.paid_work, 124);
    let w = ex.fft(&z, true, shape, ROOT, 2).unwrap();
    let ow = w.native_complex_owners().unwrap();
    assert!(!ow[0].same_owner(&ow[1]));
    for p in ow {
        assert!(!p.same_owner(&owners[0]) && !p.same_owner(&owners[1]));
    }
    assert_eq!(ex.audit.fft_counts().unwrap(), [1, 1]);
    let r2 = ex.audit.fft_operations()[1];
    assert_eq!(r2.source_owner_ids, r.output_owner_ids.map(Some));
    assert_eq!(r2.output_owner_ids, [ow[0].owner_id(), ow[1].owner_id()]);
    assert_eq!(r2.paid_work, 160);
    // Full prepaid audit vector is an invariant, not a source error, and
    // refuses before any new owner/work. Actual no extra receipt.
    let before = c.snapshot().unwrap();
    let e = ex.fft(&va, false, shape, ROOT, 3).err().unwrap();
    assert_eq!(e.kind, "R_NATIVE_RESOURCE");
    assert_eq!(ex.audit.fft_operations().len(), 2);
    let after = c.snapshot().unwrap();
    assert_eq!(
        (
            after.work_spent,
            after.allocator_attempts,
            after.pending_bytes
        ),
        (
            before.work_spent,
            before.allocator_attempts,
            before.pending_bytes
        )
    );
    drop(ex);
    drop((z, w, reverse, va, vb, vf, vm, a, b, foreign));
    drop((j, j2, fj));
    for c in [&c, &f] {
        let s = c.snapshot().unwrap();
        assert_eq!(
            (
                s.pending_bytes,
                s.committed_bytes,
                s.live_owners,
                s.live_pin_slots,
                s.live_reservations,
                s.active_jobs
            ),
            (0, 0, 0, 0, 0, 0)
        );
    }
}
