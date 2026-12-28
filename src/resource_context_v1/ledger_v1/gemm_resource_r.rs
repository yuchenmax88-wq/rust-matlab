use super::*;
use std::sync::atomic::AtomicUsize;
fn z() -> AtomicBool {
    AtomicBool::new(false)
}
fn lim(r: u64, w: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: r,
        disk_bytes: 0,
        workers: 2,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 12,
        reservations: 8,
        pins: 16,
        metadata_bytes: u64::MAX,
    }
}
fn ctx(r: u64, w: u128) -> ResourceContextV1 {
    create_resource_context_v1(ResourceRequestV1::ExplicitV1(lim(r, w)), slots(), &z()).unwrap()
}
fn job(c: &ResourceContextV1, r: u64, w: u128) -> JobBudgetV1 {
    let mut l = lim(r, w);
    l.workers = 1;
    c.open_job(l, &z()).unwrap()
}
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| {
            p.replace(None);
        });
        TEST_RESERVE_EXTRA.with(|q| q.set(0));
    }
}
fn probe(f: impl FnMut(TestPoint) + 'static) -> Guard {
    TEST_PROBE.with(|p| {
        assert!(p.borrow().is_none());
        p.replace(Some(Box::new(f)));
    });
    Guard
}
fn clean(c: &ResourceContextV1, b: ResourceContextSnapshotV1) {
    let a = c.snapshot().unwrap();
    assert_eq!(a.committed_bytes, b.committed_bytes);
    assert_eq!(a.live_owners, b.live_owners);
    assert_eq!(a.live_pin_slots, b.live_pin_slots);
    assert_eq!(a.live_reservations, 0);
    assert_eq!(a.pending_bytes, 0);
}
fn site(e: TestPoint) -> bool {
    matches!(
        e,
        TestPoint::AfterReservation
            | TestPoint::BeforeNative
            | TestPoint::F64AfterNative { .. }
            | TestPoint::AfterMaterialization
            | TestPoint::BeforeOwnerShell
            | TestPoint::BeforeCommit
            | TestPoint::AfterCommit
            | TestPoint::GemmBeforeSpan { .. }
            | TestPoint::GemmAfterAuthorization { .. }
            | TestPoint::GemmAfterSpan { .. }
    )
}
fn a(m: usize, k: usize) -> Vec<f64> {
    (0..m * k).map(|i| (i % 7) as f64 - 3.).collect()
}
fn b(k: usize, n: usize) -> Vec<f64> {
    (0..k * n).map(|i| ((3 * i + 1) % 7) as f64 - 3.).collect()
}
fn exact(a: &[f64], b: &[f64], m: usize, k: usize, n: usize) -> Vec<f64> {
    let mut c = Vec::new();
    for j in 0..n {
        for i in 0..m {
            let mut out = 0_i64;
            for t in 0..k {
                out += (a[i + t * m] as i64) * (b[t + j * k] as i64);
            }
            c.push(out as f64);
        }
    }
    c
}
#[test]
fn gemm_resource_public_actual_owner_and_tile_edges() {
    for (m, k, n) in [
        (1, 1, 1),
        (3, 2, 4),
        (1, 5, 2),
        (65, 33, 33),
        (257, 2, 391),
        (2, 2, 2),
    ] {
        let av = a(m, k);
        let bv = b(k, n);
        let expected = exact(&av, &bv, m, k, n);
        let w = (m * k + k * n + 2 * m * n + 2 * m * k * n) as u128;
        let c = ctx(10_000_000, 10_000_000);
        assert_eq!(c.metadata_quote().shell_bytes, 8192);
        let j = job(&c, 10_000_000, 10_000_000);
        let a = j.import_f64(&av, &z()).unwrap().0;
        let b = j.import_f64(&bv, &z()).unwrap().0;
        let wa = Arc::downgrade(&a.owner.inner);
        let wb = Arc::downgrade(&b.owner.inner);
        let old = c.snapshot().unwrap();
        let trace = Arc::new(Mutex::new((None, 0_u128, 0_u128, 0_u128)));
        let t = Arc::clone(&trace);
        let c2 = c.clone();
        let g = probe(move |e| match e {
            TestPoint::F64AfterNative {
                ptr,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
            } => {
                assert_eq!(
                    (
                        requested_elements,
                        requested_bytes,
                        actual_capacity_elements,
                        actual_capacity_bytes
                    ),
                    (
                        (m * n) as u64,
                        (m * n * 8) as u64,
                        (m * n) as u64,
                        (m * n * 8) as u64
                    )
                );
                t.lock().unwrap().0 = Some(ptr);
            }
            TestPoint::GemmAfterAuthorization {
                authorized,
                prepaid,
                ..
            } => {
                assert_eq!(c2.snapshot().unwrap().work_spent - old.work_spent, prepaid);
                assert!(prepaid >= authorized);
                t.lock().unwrap().1 += 1;
            }
            TestPoint::GemmAfterSpan { .. } => t.lock().unwrap().2 += 1,
            TestPoint::GemmBeforeSpan { .. } => t.lock().unwrap().3 += 1,
            _ => {}
        });
        let (o, rr) = j
            .gemm_f64(&a, [m as u64, k as u64], &b, [k as u64, n as u64], &z())
            .unwrap();
        drop(g);
        assert_eq!(o.as_slice(), expected);
        assert_eq!(rr.shape, [m as u64, n as u64]);
        assert_eq!(rr.inner, k as u64);
        assert_eq!(rr.owner, o.owner.inner.id);
        assert_eq!(rr.requested_bytes, (m * n * 8) as u64);
        assert_eq!(rr.actual_capacity_bytes, rr.requested_bytes);
        assert_eq!(rr.work.authorized, w);
        assert_eq!(
            (rr.work.prepaid, rr.work.authorized, rr.work.unused),
            (w, w, 0)
        );
        assert_eq!(
            rr.completed,
            [
                (m * k) as u128,
                (k * n) as u128,
                (m * n) as u128,
                (m * n * k) as u128,
                (m * n) as u128
            ]
        );
        let (ptr, x, y, z) = *trace.lock().unwrap();
        assert_eq!(ptr, Some(o.as_slice().as_ptr() as usize));
        assert_eq!(x, y);
        assert_eq!(y, z);
        let after = c.snapshot().unwrap();
        assert_eq!(after.allocator_attempts - old.allocator_attempts, 1);
        assert_eq!(after.allocator_returns - old.allocator_returns, 1);
        assert_eq!(after.accepted_allocations - old.accepted_allocations, 1);
        assert_eq!(
            after.committed_bytes,
            old.committed_bytes + (m * n * 8) as u64
        );
        assert_eq!(
            after.peak_resident_bytes,
            old.peak_resident_bytes.max(after.committed_bytes)
        );
        assert_eq!(after.work_spent - old.work_spent, rr.work.prepaid);
        assert_eq!(a.as_slice(), av);
        assert_eq!(b.as_slice(), bv);
        drop(a);
        drop(b);
        assert!(wa.upgrade().is_none() && wb.upgrade().is_none());
        assert_eq!(c.snapshot().unwrap().committed_bytes, (m * n * 8) as u64);
        let wo = Arc::downgrade(&o.owner.inner);
        drop(o);
        assert!(wo.upgrade().is_none());
        assert_eq!(c.snapshot().unwrap().committed_bytes, 0);
        println!("gemm {m}x{k}x{n}, C{} W{w}, spans{x}", m * n);
    }
}

#[test]
fn gemm_resource_public_alias_shape_authority_and_cancel() {
    let c = ctx(100000, 1_000_000);
    let j = job(&c, 100000, 1_000_000);
    let a = j.import_f64(&[1., 2., 3., 4.], &z()).unwrap().0;
    let b = c.snapshot().unwrap();
    let (o, r) = j.gemm_f64(&a, [2, 2], &a, [2, 2], &z()).unwrap();
    assert_eq!(o.as_slice(), &[7., 10., 15., 22.]);
    assert_eq!(r.completed, [4, 4, 4, 8, 4]);
    assert_eq!(r.work.authorized, 32);
    assert_eq!(
        c.snapshot().unwrap().committed_bytes - b.committed_bytes,
        32
    );
    drop(o);
    clean(&c, b);
    let k = job(&c, 100000, 1_000_000);
    let d = k.import_f64(&[1., 2., 3., 4.], &z()).unwrap().0;
    let before = c.snapshot().unwrap();
    assert!(j.gemm_f64(&a, [2, 2], &d, [2, 2], &z()).is_err());
    assert!(k.gemm_f64(&a, [2, 2], &d, [2, 2], &z()).is_err());
    assert_eq!(c.snapshot().unwrap(), before);
    let other = ctx(100000, 1_000_000);
    let oj = job(&other, 100000, 1_000_000);
    let oa = oj.import_f64(&[1., 2., 3., 4.], &z()).unwrap().0;
    let old = c.snapshot().unwrap();
    assert!(j.gemm_f64(&a, [2, 2], &oa, [2, 2], &z()).is_err());
    assert_eq!(c.snapshot().unwrap(), old);
    for (ls, rs) in [
        ([0, 2], [2, 2]),
        ([2, 3], [2, 2]),
        ([3, 2], [2, 2]),
        ([u64::MAX, 2], [2, 2]),
    ] {
        let before = c.snapshot().unwrap();
        assert!(j.gemm_f64(&a, ls, &a, rs, &z()).is_err());
        assert_eq!(c.snapshot().unwrap(), before);
    }
    drop(d);
    drop(k);
    let mut total = 0;
    for cut in 0.. {
        let before = c.snapshot().unwrap();
        let cancel = Arc::new(z());
        let f = Arc::clone(&cancel);
        let n = Arc::new(AtomicUsize::new(0));
        let selected = Arc::new(Mutex::new(None));
        let s = Arc::clone(&selected);
        let g = probe(move |e| {
            if site(e) && n.fetch_add(1, Ordering::AcqRel) == cut {
                *s.lock().unwrap() = Some(e);
                f.store(true, Ordering::Release);
            }
        });
        let out = j.gemm_f64(&a, [2, 2], &a, [2, 2], &cancel);
        drop(g);
        if !cancel.load(Ordering::Acquire) {
            assert!(out.is_ok());
            drop(out);
            total = cut;
            break;
        }
        if let Ok((o, _)) = out {
            assert_eq!(*selected.lock().unwrap(), Some(TestPoint::AfterCommit));
            drop(o);
        }
        clean(&c, before);
        assert!(cut < 1000);
    }
    println!("gemm tiny all cancellation cuts {total}");
    assert!(total > 20);
}

#[test]
fn gemm_resource_public_actual_nonfinite_final_prefix() {
    for (m, raw, first) in [
        (1, f64::INFINITY.to_bits(), 0),
        (1, f64::NEG_INFINITY.to_bits(), 0),
        (257, f64::INFINITY.to_bits(), 256),
    ] {
        let c = ctx(200000, 1_000_000);
        let j = job(&c, 200000, 1_000_000);
        let mut av = vec![1.; m];
        av[first] = if raw == f64::NEG_INFINITY.to_bits() {
            -f64::MAX
        } else {
            f64::MAX
        };
        let a = j.import_f64(&av, &z()).unwrap().0;
        let b = j.import_f64(&[2.], &z()).unwrap().0;
        let old = c.snapshot().unwrap();
        let e = j
            .gemm_f64(&a, [m as u64, 1], &b, [1, 1], &z())
            .err()
            .unwrap();
        assert_eq!(
            e.kind,
            NativeGemmErrorKindV1::Kernel(GemmCoreRejectV1::NonFinite {
                phase: GemmCorePhaseV1::Finalize,
                offset: first,
                row: first,
                col: 0,
                raw_word: raw
            })
        );
        assert_eq!(e.phase, NativeGemmPhaseV1::Core(GemmCorePhaseV1::Finalize));
        let span = e.span.unwrap();
        assert_eq!((span.offset, span.elements), (first, 1));
        assert_eq!(
            e.completed,
            [m as u128, 1, m as u128, m as u128, first as u128]
        );
        let w = 5 * m as u128 + 1;
        assert_eq!(e.work.authorized, w);
        assert_eq!(e.requested_bytes, Some(m as u64 * 8));
        assert_eq!(e.actual_capacity_bytes, Some(m as u64 * 8));
        assert_eq!(a.as_slice(), av);
        assert_eq!(b.as_slice(), &[2.]);
        assert_eq!(
            c.snapshot().unwrap().allocator_attempts - old.allocator_attempts,
            1
        );
        clean(&c, old);
    }
    let c = ctx(200000, 1_000_000);
    let j = job(&c, 200000, 1_000_000);
    let a = j.import_f64(&[-0.], &z()).unwrap().0;
    let b = j.import_f64(&[2.], &z()).unwrap().0;
    let (o, _) = j.gemm_f64(&a, [1, 1], &b, [1, 1], &z()).unwrap();
    assert_eq!(o.as_slice()[0].to_bits(), 0);
}
#[test]
fn gemm_resource_public_actual_extra_pressure_and_cancel() {
    let c = ctx(100000, 1_000_000);
    let j = job(&c, 100000, 1_000_000);
    let a = j.import_f64(&[2., 3.], &z()).unwrap().0;
    let b = j.import_f64(&[4.], &z()).unwrap().0;
    let before = c.snapshot().unwrap();
    let cancel = Arc::new(z());
    let f = Arc::clone(&cancel);
    let g = probe(move |e| match e {
        TestPoint::BeforeNative => TEST_RESERVE_EXTRA.with(|q| q.set(1)),
        TestPoint::AfterMaterialization => f.store(true, Ordering::Release),
        _ => {}
    });
    let e = j.gemm_f64(&a, [2, 1], &b, [1, 1], &cancel).err().unwrap();
    drop(g);
    let NativeGemmErrorKindV1::Ledger(err) = e.kind else {
        panic!("native cancel")
    };
    assert_eq!(
        (e.phase, err.code),
        (NativeGemmPhaseV1::Native, C::Cancelled)
    );
    assert_eq!(e.actual_capacity_bytes, Some(24));
    assert_eq!(e.requested_bytes, Some(16));
    assert_eq!(e.work.authorized, 3);
    assert_eq!(e.completed, [2, 1, 0, 0, 0]);
    assert_eq!(
        c.snapshot().unwrap().work_spent - before.work_spent,
        e.work.prepaid
    );
    assert_eq!(
        c.snapshot().unwrap().accepted_allocations - before.accepted_allocations,
        1
    );
    clean(&c, before);
    let tr = Arc::new(Mutex::new(None));
    let t = Arc::clone(&tr);
    let g = probe(move |e| match e {
        TestPoint::BeforeNative => TEST_RESERVE_EXTRA.with(|q| q.set(1)),
        TestPoint::F64AfterNative { ptr, .. } => {
            *t.lock().unwrap() = Some(ptr);
        }
        _ => {}
    });
    let (o, rr) = j.gemm_f64(&a, [2, 1], &b, [1, 1], &z()).unwrap();
    drop(g);
    assert_eq!(rr.actual_capacity_bytes, 24);
    assert_eq!(tr.lock().unwrap().unwrap(), o.as_slice().as_ptr() as usize);
    assert_eq!(o.as_slice(), &[8., 12.]);
    drop(o);
    clean(&c, before);
    for (cap, extra) in [(39, false), (47, true)] {
        let c = ctx(cap, 1_000_000);
        let j = job(&c, cap, 1_000_000);
        let a = j.import_f64(&[2., 3.], &z()).unwrap().0;
        let b = j.import_f64(&[4.], &z()).unwrap().0;
        let before = c.snapshot().unwrap();
        let g = probe(move |e| {
            if extra && matches!(e, TestPoint::BeforeNative) {
                TEST_RESERVE_EXTRA.with(|q| q.set(1));
            }
        });
        let e = j.gemm_f64(&a, [2, 1], &b, [1, 1], &z()).err().unwrap();
        drop(g);
        let NativeGemmErrorKindV1::Ledger(err) = e.kind else {
            panic!("resident cap")
        };
        assert_eq!(err.code, C::ResidentLimit);
        assert_eq!(err.need, Some(cap as u128 + 1));
        assert_eq!(err.cap, Some(cap as u128));
        assert_eq!(e.actual_capacity_bytes, if extra { Some(24) } else { None });
        if extra {
            assert_eq!(e.completed, [2, 1, 0, 0, 0]);
            assert_eq!(e.work.authorized, 3);
        } else {
            assert_eq!(e.phase, NativeGemmPhaseV1::Admission);
            assert_eq!(e.completed, [0; 5]);
            assert_eq!(e.work.prepaid, 0);
            assert_eq!(e.work.authorized, 0);
            assert_eq!(e.work.barriers, 1);
            assert_eq!(c.snapshot().unwrap(), before);
        }
        assert_eq!(
            c.snapshot().unwrap().allocator_attempts - before.allocator_attempts,
            u64::from(extra)
        );
        clean(&c, before);
    }
    use crate::resource_context_v1::{EnvironmentFactsV1 as Facts, ResourceFactV1 as Fact};
    let c = create_resource_context_v1(
        ResourceRequestV1::AdaptiveLocalV1 {
            ceilings: lim(500000, 1_000_000),
            host_headroom: 0,
            disk_headroom: 0,
            facts: Facts {
                observation_id: 1,
                address_remaining: Fact::Known(200000),
                process_group_remaining: Fact::NotApplicable,
                commit_remaining: Fact::NotApplicable,
                physical_available: Fact::NotApplicable,
                disk_available: Fact::Known(0),
                workers_available: Fact::Known(2),
            },
        },
        slots(),
        &z(),
    )
    .unwrap();
    let j = job(&c, 500000, 1_000_000);
    let a = j.import_f64(&[2., 3.], &z()).unwrap().0;
    let b = j.import_f64(&[4.], &z()).unwrap().0;
    let before = c.snapshot().unwrap();
    let g = probe(|e| {
        if matches!(e, TestPoint::BeforeNative) {
            TEST_RESERVE_EXTRA.with(|q| q.set(30000));
        }
    });
    let e = j.gemm_f64(&a, [2, 1], &b, [1, 1], &z()).err().unwrap();
    drop(g);
    let NativeGemmErrorKindV1::Ledger(err) = e.kind else {
        panic!("pressure")
    };
    assert_eq!(err.code, C::HeadroomLimit);
    assert_eq!(e.actual_capacity_bytes, Some(240016));
    assert_eq!(e.work.authorized, 3);
    let end = c.snapshot().unwrap();
    assert!(end.pressure_unknown);
    assert_eq!(end.host_epoch_materialized, before.host_epoch_materialized);
    assert_eq!(end.host_epoch_unmaterialized, 0);
    assert_eq!(end.accepted_allocations, before.accepted_allocations);
    clean(&c, before);
    let current = c.snapshot().unwrap();
    let again = j.gemm_f64(&a, [2, 1], &b, [1, 1], &z()).err().unwrap();
    let NativeGemmErrorKindV1::Ledger(err) = again.kind else {
        panic!("pressure")
    };
    assert_eq!(
        (err.code, err.dimension, err.layer),
        (
            C::Unavailable,
            Some(D::HostAdditionalBytes),
            Some(L::Observed)
        )
    );
    assert_eq!(again.phase, NativeGemmPhaseV1::Admission);
    assert_eq!(again.work.authorized, 0);
    assert_eq!(again.work.prepaid, 0);
    assert_eq!(again.work.barriers, 1);
    assert_eq!(again.completed, [0; 5]);
    assert_eq!(again.actual_capacity_bytes, None);
    assert_eq!(c.snapshot().unwrap(), current);
}
#[test]
fn gemm_resource_public_work_floor_competing_job() {
    let baseline = {
        let c = ctx(100000, 1_000_000);
        let j = job(&c, 100000, 1_000_000);
        let a = j.import_f64(&[2., 3.], &z()).unwrap().0;
        let b = j.import_f64(&[4.], &z()).unwrap().0;
        assert_eq!(a.as_slice().len() + b.as_slice().len(), 3);
        c.snapshot().unwrap().work_spent
    };
    for allowed in [10_u128, 11] {
        let cap = baseline + allowed;
        let c = ctx(100000, cap);
        let j = job(&c, 100000, cap);
        let a = j.import_f64(&[2., 3.], &z()).unwrap().0;
        let b = j.import_f64(&[4.], &z()).unwrap().0;
        let before = c.snapshot().unwrap();
        assert_eq!(before.work_spent, baseline);
        let out = j.gemm_f64(&a, [2, 1], &b, [1, 1], &z());
        if allowed == 10 {
            let e = out.err().unwrap();
            let NativeGemmErrorKindV1::Ledger(err) = e.kind else {
                panic!("floor")
            };
            assert_eq!(err.code, C::WorkLimit);
            assert_eq!(e.phase, NativeGemmPhaseV1::Admission);
            assert_eq!(err.need, Some(cap + 1));
            assert_eq!(err.cap, Some(cap));
            assert_eq!(e.work.authorized, 0);
            assert_eq!(
                c.snapshot().unwrap().allocator_attempts,
                before.allocator_attempts
            );
            assert_eq!(c.snapshot().unwrap().work_spent, baseline);
        } else {
            let (o, rr) = out.unwrap();
            assert_eq!(
                (rr.work.authorized, rr.work.prepaid, rr.work.unused),
                (11, 11, 0)
            );
            drop(o);
            assert_eq!(c.snapshot().unwrap().work_spent, cap);
        }
        clean(&c, before);
    }
    let cap = baseline + 11;
    let c = ctx(100000, cap);
    let j = job(&c, 100000, cap);
    let a = j.import_f64(&[2., 3.], &z()).unwrap().0;
    let b = j.import_f64(&[4.], &z()).unwrap().0;
    let other = job(&c, 100000, cap);
    let before = c.snapshot().unwrap();
    let mut used = false;
    let g = probe(move |e| {
        if !used && matches!(e, TestPoint::GemmBeforeSpan { .. }) {
            other.debit_work(1, &z()).unwrap();
            used = true;
        }
    });
    let e = j.gemm_f64(&a, [2, 1], &b, [1, 1], &z()).err().unwrap();
    drop(g);
    let NativeGemmErrorKindV1::Ledger(err) = e.kind else {
        panic!("dynamic work")
    };
    assert_eq!(err.code, C::WorkLimit);
    assert_eq!(e.phase, NativeGemmPhaseV1::Native);
    assert_eq!(e.work.authorized, 3);
    assert_eq!(e.work.prepaid, 10);
    assert_eq!(e.completed, [2, 1, 0, 0, 0]);
    assert_eq!(
        c.snapshot().unwrap().allocator_attempts,
        before.allocator_attempts
    );
    clean(&c, before);
}

#[test]
fn gemm_r2_resource_public_direct_operation_ceiling() {
    let c = ctx(100000, 1_000_000);
    let j = job(&c, 100000, 1_000_000);
    let f = z();
    let b = c.snapshot().unwrap();
    let mut p = WorkPrepayV1::with_ceiling(&j, &f, 10);
    p.barrier(10).unwrap();
    let e = p.barrier(11).unwrap_err();
    assert_eq!(e.code, C::Unavailable);
    assert_eq!(c.snapshot().unwrap(), b);
    p.charge(3).unwrap();
    let r = p.receipt();
    assert_eq!(
        (r.prepaid, r.authorized, r.unused, r.refills),
        (10, 3, 7, 1)
    );
    let e = p.charge(8).unwrap_err();
    assert_eq!(e.code, C::Unavailable);
    assert_eq!(p.receipt(), r);
    assert_eq!(p.barrier(8).unwrap_err().code, C::Unavailable);
    assert_eq!(p.receipt(), r);
    p.charge(7).unwrap();
    let r = p.receipt();
    assert_eq!(
        (r.prepaid, r.authorized, r.unused, r.refills),
        (10, 10, 0, 1)
    );
    assert_eq!(p.charge(1).unwrap_err().code, C::Unavailable);
    assert_eq!(p.barrier(1).unwrap_err().code, C::Unavailable);
    assert_eq!(p.receipt(), r);
    let r = p.seal().unwrap();
    assert_eq!(r.barriers, 2);
    assert_eq!(c.snapshot().unwrap().work_spent, b.work_spent + 10);
    let mut empty = WorkPrepayV1::with_ceiling(&j, &f, 0);
    empty.barrier(0).unwrap();
    assert_eq!(empty.charge(1).unwrap_err().code, C::Unavailable);
    assert_eq!(empty.barrier(1).unwrap_err().code, C::Unavailable);
    assert_eq!(empty.seal().unwrap().prepaid, 0);
    assert_eq!(c.snapshot().unwrap().work_spent, b.work_spent + 10);
    assert_eq!(c.snapshot().unwrap().health, H::Ready);
}
#[test]
fn gemm_r2_resource_public_two_exact_known_operations() {
    let baseline = {
        let c = ctx(100000, 1_000_000);
        let j = job(&c, 100000, 1_000_000);
        let a = j.import_f64(&[2., 3.], &z()).unwrap().0;
        let b = j.import_f64(&[4.], &z()).unwrap().0;
        assert_eq!(a.as_slice().len() + b.as_slice().len(), 3);
        c.snapshot().unwrap().work_spent
    };
    let cap = baseline + 22;
    let c = ctx(100000, cap);
    let j = job(&c, 100000, cap);
    let a = j.import_f64(&[2., 3.], &z()).unwrap().0;
    let b = j.import_f64(&[4.], &z()).unwrap().0;
    assert_eq!(c.snapshot().unwrap().work_spent, baseline);
    for i in 1..=2 {
        let (o, r) = j.gemm_f64(&a, [2, 1], &b, [1, 1], &z()).unwrap();
        assert_eq!(o.as_slice(), &[8., 12.]);
        assert_eq!(
            (r.work.authorized, r.work.prepaid, r.work.unused),
            (11, 11, 0)
        );
        drop(o);
        assert_eq!(c.snapshot().unwrap().work_spent, baseline + 11 * i);
    }
    let old = c.snapshot().unwrap();
    let e = j.gemm_f64(&a, [2, 1], &b, [1, 1], &z()).err().unwrap();
    let NativeGemmErrorKindV1::Ledger(err) = e.kind else {
        panic!("floor")
    };
    assert_eq!(err.code, C::WorkLimit);
    assert_eq!(e.work.authorized, 0);
    assert_eq!(c.snapshot().unwrap(), old);
}

#[test]
fn gemm_r3_resource_public_early_slots_and_no_phantom_progress() {
    for (owners, pins, dim) in [(2, 4, D::OwnerSlots), (4, 2, D::PinSlots)] {
        let c = create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(lim(100000, 1_000_000)),
            LedgerSlotsV1 {
                jobs: 2,
                owners,
                reservations: 4,
                pins,
                metadata_bytes: u64::MAX,
            },
            &z(),
        )
        .unwrap();
        let j = job(&c, 100000, 1_000_000);
        let a = j.import_f64(&[2., 3.], &z()).unwrap().0;
        let b = j.import_f64(&[4.], &z()).unwrap().0;
        let old = c.snapshot().unwrap();
        let generations = || {
            let s = c.inner.state.lock().unwrap();
            (
                s.owners
                    .iter()
                    .map(|q| (q.generation, q.retired))
                    .collect::<Vec<_>>(),
                s.pins
                    .iter()
                    .map(|q| (q.generation, q.retired))
                    .collect::<Vec<_>>(),
                s.reservations
                    .iter()
                    .map(|q| (q.generation, q.retired))
                    .collect::<Vec<_>>(),
            )
        };
        let keys = generations();
        let calls = Arc::new(AtomicUsize::new(0));
        let c2 = Arc::clone(&calls);
        let g = probe(move |e| {
            if site(e) {
                c2.fetch_add(1, Ordering::Relaxed);
            }
        });
        let e = j.gemm_f64(&a, [2, 1], &b, [1, 1], &z()).err().unwrap();
        drop(g);
        let NativeGemmErrorKindV1::Ledger(err) = e.kind else {
            panic!("slot")
        };
        assert_eq!(
            (err.code, err.dimension, err.need, err.cap),
            (C::MetadataLimit, Some(dim), Some(3), Some(2))
        );
        assert_eq!(e.phase, NativeGemmPhaseV1::Admission);
        assert_eq!(e.requested_bytes, Some(16));
        assert_eq!(e.actual_capacity_bytes, None);
        assert_eq!(e.completed, [0; 5]);
        assert_eq!(
            (e.work.authorized, e.work.prepaid, e.work.barriers),
            (0, 0, 1)
        );
        assert_eq!(calls.load(Ordering::Relaxed), 0);
        assert_eq!(c.snapshot().unwrap(), old);
        assert_eq!(generations(), keys);
    }
}
#[test]
fn gemm_r3_resource_public_actual_recheck_after_prospective_admission() {
    use std::sync::mpsc;
    let c = ctx(40, 1_000_000);
    let j = job(&c, 40, 1_000_000);
    let a = j.import_f64(&[2., 3.], &z()).unwrap().0;
    let b = j.import_f64(&[4.], &z()).unwrap().0;
    let other = job(&c, 40, 1_000_000);
    let old = c.snapshot().unwrap();
    let (go, go_rx) = mpsc::channel();
    let (done, done_rx) = mpsc::channel();
    let (release, release_rx) = mpsc::channel();
    std::thread::scope(|scope| {
        let h = scope.spawn(move || {
            go_rx.recv().unwrap();
            let o = other.allocate_zeroed(1, &z()).unwrap().0;
            done.send(()).unwrap();
            release_rx.recv().unwrap();
            drop(o);
        });
        let mut spent = false;
        let g = probe(move |e| {
            if !spent && matches!(e, TestPoint::GemmBeforeSpan { .. }) {
                go.send(()).unwrap();
                done_rx.recv().unwrap();
                spent = true;
            }
        });
        let e = j.gemm_f64(&a, [2, 1], &b, [1, 1], &z()).err().unwrap();
        drop(g);
        let NativeGemmErrorKindV1::Ledger(err) = e.kind else {
            panic!("real recheck")
        };
        assert_eq!(
            (err.code, err.need, err.cap),
            (C::ResidentLimit, Some(41), Some(40))
        );
        assert_eq!(e.phase, NativeGemmPhaseV1::Native);
        assert_eq!(e.actual_capacity_bytes, None);
        assert_eq!(e.completed, [2, 1, 0, 0, 0]);
        assert_eq!(e.work.authorized, 3);
        assert_eq!(e.work.prepaid, 11);
        let s = c.snapshot().unwrap();
        assert_eq!(s.committed_bytes, old.committed_bytes + 1);
        assert_eq!(s.allocator_attempts - old.allocator_attempts, 1);
        assert_eq!(s.live_owners, old.live_owners + 1);
        assert_eq!(s.live_reservations, 0);
        release.send(()).unwrap();
        h.join().unwrap();
    });
    assert_eq!(c.snapshot().unwrap().committed_bytes, old.committed_bytes);
}
