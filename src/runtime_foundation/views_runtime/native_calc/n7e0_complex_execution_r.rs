//! Actual NativeExecution identity, canonical shape and current-job authentication.
//! Child native_calc.rs. No alternate evaluator or fake ledger.
use super::*;
use crate::{
    resource_context_v1::ledger_v1::{
        ResourceContextSnapshotV1, ResourceContextV1, ResourceLedgerHealthV1,
        create_resource_context_v1,
    },
    value_foundation::views::StridedLayout,
};
static NO: AtomicBool = AtomicBool::new(false);
fn ctx() -> (ResourceContextV1, ResourceLimitsV1) {
    let l = ResourceLimitsV1 {
        resident_bytes: 256,
        work_credits: 1000,
        payload_bytes: 256,
        disk_bytes: 0,
        workers: 1,
    };
    (
        create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(ResourceLimitsV1 { workers: 2, ..l }),
            LedgerSlotsV1 {
                jobs: 2,
                owners: 8,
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
fn snap(c: &ResourceContextV1) -> (u128, u64, u64, u64, u64, u32, u32, u32) {
    let s = c.snapshot().unwrap();
    (
        s.work_spent,
        s.payload_spent,
        s.allocator_attempts,
        s.committed_bytes,
        s.pending_bytes,
        s.live_owners,
        s.live_pin_slots,
        s.live_reservations,
    )
}
fn clean(c: &ResourceContextV1) {
    let s: ResourceContextSnapshotV1 = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations,
            s.active_jobs,
            s.disk_reserved
        ),
        (0, 0, 0, 0, 0, 0, 0)
    );
    assert_eq!(s.health, ResourceLedgerHealthV1::Ready);
}
#[test]
fn n7e0_r_actual_complex_compose_project_current_pin_owner_shape() {
    let (c, l) = ctx();
    let j = c.open_job(l, &NO).unwrap();
    let (foreign, fl) = ctx();
    let fj = foreign.open_job(fl, &NO).unwrap();
    let a = j.import_f64(&[-0., 1., 2., 3., 4., 5.], &NO).unwrap().0;
    let b = j.import_f64(&[-0., 1., 2., 3., 4., 5.], &NO).unwrap().0;
    let other = fj.import_f64(&[-0., 1., 2., 3., 4., 5.], &NO).unwrap().0;
    let base = Shape::new(&[2, 3], native_layout::POLICY).unwrap();
    let resh = Shape::new(&[3, 2], native_layout::POLICY).unwrap();
    let va = Value::dense(Dense::from_proven_tracked_f64(base, a.share()));
    let vb = Value::dense(Dense::from_proven_tracked_f64(base, b.share()));
    let vf = Value::dense(Dense::from_proven_tracked_f64(base, other.share()));
    let layout = StridedLayout::canonical(base, 6).unwrap();
    let ar = va
        .native_view(layout.reshape(&[3, 2], native_layout::POLICY, 6).unwrap())
        .unwrap();
    let br = vb
        .native_view(layout.reshape(&[3, 2], native_layout::POLICY, 6).unwrap())
        .unwrap();
    let partial = va
        .native_view(layout.slice(1, 0, 1, 1, native_layout::POLICY, 6).unwrap())
        .unwrap();
    let reversed = va
        .native_view(layout.slice(0, 1, 2, -1, native_layout::POLICY, 6).unwrap())
        .unwrap();
    let broadcast = partial
        .native_view(
            partial
                .native_parts()
                .unwrap()
                .1
                .broadcast_to(&[2, 3], native_layout::POLICY, 6)
                .unwrap(),
        )
        .unwrap();
    let before = snap(&c);
    let mut audit = GemmAudit::new(GemmExecutionProfileV2::OrdinaryF64V1);
    audit.dense = DenseAudit::Complex;
    let mut e = NativeExecution {
        job: &j,
        cancel: &NO,
        failure: None,
        audit: &mut audit,
    };
    let z = e.complex(&ar, &br, resh, ROOT, 0).unwrap();
    let owners = z.native_complex_owners().unwrap();
    assert!(owners[0].same_owner(&a.share()));
    assert!(owners[1].same_owner(&b.share()));
    assert!(!owners[0].same_owner(&owners[1]));
    assert!(z.native_parts().is_none());
    let x = e.complex_project(&z, false, resh, ROOT, 0).unwrap();
    let y = e.complex_project(&z, true, resh, ROOT, 0).unwrap();
    for (v, o) in [(&x, a.share()), (&y, b.share())] {
        let (d, l) = v.native_parts().unwrap();
        assert_eq!(l.shape, resh);
        assert_eq!(d.shape(), resh);
        assert!(d.tracked_f64_owner().unwrap().same_owner(&o));
    }
    let zz = e.complex(&x, &y, resh, ROOT, 0).unwrap();
    let zs = e.complex(&x, &x, resh, ROOT, 0).unwrap();
    let zr = e.complex(&y, &x, resh, ROOT, 0).unwrap();
    let same = zz.native_complex_owners().unwrap();
    let diag = zs.native_complex_owners().unwrap();
    let rev = zr.native_complex_owners().unwrap();
    assert!(owners[0].same_owner(&same[0]) && owners[1].same_owner(&same[1]));
    assert!(diag[0].same_owner(&diag[1]));
    assert!(owners[0].same_owner(&rev[1]) && owners[1].same_owner(&rev[0]));
    assert!(!owners[0].same_owner(&rev[0]));
    assert_eq!(snap(&c), before);
    let counts = (
        e.audit.dense_completed.factor,
        e.audit.dense_completed.solution,
        e.audit.dense_completed.residual,
    );
    for (left, right, shape) in [
        (&va, &ar, base),
        (&partial, &partial, partial.shape()),
        (&reversed, &vb, base),
        (&broadcast, &vb, base),
        (&va, &vf, base),
    ] {
        assert!(e.complex(left, right, shape, ROOT, 0).is_err());
        assert_eq!(snap(&c), before);
        assert_eq!(
            (
                e.audit.dense_completed.factor,
                e.audit.dense_completed.solution,
                e.audit.dense_completed.residual
            ),
            counts
        );
        e.failure = None;
    }
    assert!(e.complex_project(&va, false, base, ROOT, 0).is_err());
    assert_eq!(snap(&c), before);
    drop(e);
    // Same context committed tracked handles can be authentically pinned to a
    // different active job. This is not transferring a stale source pin.
    let j2 = c.open_job(l, &NO).unwrap();
    let mut audit2 = GemmAudit::new(GemmExecutionProfileV2::OrdinaryF64V1);
    audit2.dense = DenseAudit::Complex;
    let before2 = snap(&c);
    let mut e2 = NativeExecution {
        job: &j2,
        cancel: &NO,
        failure: None,
        audit: &mut audit2,
    };
    let cross = e2.complex(&va, &vb, base, ROOT, 0).unwrap();
    let co = cross.native_complex_owners().unwrap();
    assert!(co[0].same_owner(&a.share()) && co[1].same_owner(&b.share()));
    assert_eq!(snap(&c), before2);
    drop(e2);
    drop(cross);
    drop(j2);
    // Cancellation must not publish completed counters or add any paid work.
    let cancel = AtomicBool::new(true);
    let mut audit3 = GemmAudit::new(GemmExecutionProfileV2::OrdinaryF64V1);
    audit3.dense = DenseAudit::Complex;
    let mut e3 = NativeExecution {
        job: &j,
        cancel: &cancel,
        failure: None,
        audit: &mut audit3,
    };
    assert!(e3.complex(&va, &vb, base, ROOT, 0).is_err());
    assert!(e3.complex_project(&z, false, resh, ROOT, 0).is_err());
    assert_eq!(
        (
            e3.audit.dense_completed.factor,
            e3.audit.dense_completed.solution,
            e3.audit.dense_completed.residual
        ),
        (0, 0, 0)
    );
    assert_eq!(snap(&c), before);
    drop(e3);
    drop((
        z, x, y, zz, zs, zr, ar, br, partial, reversed, broadcast, va, vb, vf, a, b, other,
    ));
    drop(j);
    drop(fj);
    clean(&c);
    clean(&foreign);
}
