use super::*;
use crate::runtime_experimental::host::native_array_v1::{
    NativeArrayErrorV1 as AErr, NativeArrayHandleV1 as A, NativeArrayLayoutCodeV1 as LC,
};
use std::sync::atomic::AtomicUsize;
fn z() -> AtomicBool {
    AtomicBool::new(false)
}
fn limits(r: u64, w: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: r,
        disk_bytes: 0,
        workers: 2,
    }
}
fn ctx(r: u64, w: u128) -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits(r, w)),
        LedgerSlotsV1 {
            jobs: 4,
            owners: 32,
            reservations: 8,
            pins: 24,
            metadata_bytes: u64::MAX,
        },
        &z(),
    )
    .unwrap()
}
fn job(c: &ResourceContextV1, r: u64, w: u128) -> JobBudgetV1 {
    let mut l = limits(r, w);
    l.workers = 1;
    c.open_job(l, &z()).unwrap()
}
struct ProbeGuard;
impl Drop for ProbeGuard {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| {
            p.replace(None);
        });
        TEST_RESERVE_EXTRA.with(|x| x.set(0));
    }
}
fn probe(f: impl FnMut(TestPoint) + 'static) -> ProbeGuard {
    TEST_PROBE.with(|p| {
        assert!(p.borrow().is_none());
        p.replace(Some(Box::new(f)));
    });
    ProbeGuard
}
fn clean(c: &ResourceContextV1, b: ResourceContextSnapshotV1) {
    let a = c.snapshot().unwrap();
    assert_eq!(
        (
            a.committed_bytes,
            a.live_owners,
            a.live_pin_slots,
            a.pending_bytes,
            a.live_reservations,
            a.payload_spent,
            a.health
        ),
        (
            b.committed_bytes,
            b.live_owners,
            b.live_pin_slots,
            0,
            0,
            b.payload_spent,
            H::Ready
        )
    );
}
fn src(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| {
            if i == 0 {
                -0.0
            } else {
                (i as i64 - if n == 24 { 11 } else { 256 }) as f64 / if n == 24 { 8. } else { 16. }
            }
        })
        .collect()
}
fn materialize_err(e: AErr) -> NativeArrayMaterializeErrorV1 {
    match e {
        AErr::Materialize(x) => x,
        _ => panic!("expected materialization diagnostic"),
    }
}
fn is_ledger(e: NativeArrayMaterializeErrorV1, code: ResourceLedgerCodeV1) {
    match e.kind {
        NativeArrayMaterializeKindV1::Ledger(x) => assert_eq!(x.code, code),
        _ => panic!("expected actual ledger refusal"),
    }
}
fn view_words(h: &A, j: &JobBudgetV1, shape: &[u64], raw: &[u64]) {
    let p = h.pin(j, &z()).unwrap();
    let n = raw.len();
    for (idx, &word) in raw.iter().enumerate() {
        let mut t = idx as u64;
        let mut coord = [0u64; 8];
        for (i, &a) in shape.iter().enumerate() {
            coord[i] = t % a;
            t /= a;
        }
        assert_eq!(p.word_at(&coord[..shape.len()]).unwrap(), word);
    }
    assert_eq!(h.descriptor().logical_elements, n as u64);
}
#[test]
fn array_resource_public_actual_view_alias_and_materialize() {
    let c = ctx(8192, 8192);
    let j = job(&c, 8192, 8192);
    let v = src(24);
    let pin = j.import_f64(&v, &z()).unwrap().0;
    let h = A::from_pinned(&[2, 3, 4], &pin).unwrap();
    let d = h.descriptor();
    assert_eq!(d.rank, 3);
    assert_eq!(d.axes, [2, 3, 4, 0, 0, 0, 0, 0]);
    assert_eq!(d.strides, [1, 2, 6, 0, 0, 0, 0, 0]);
    assert_eq!(d.offset, 0);
    assert_eq!(d.owner, pin.owner_id());
    assert_eq!(d.backing_bytes, pin.capacity_bytes());
    let before = c.snapshot().unwrap();
    assert!(matches!(
        h.word_at(&[0, 0, 0]),
        Err(AErr::Layout(LC::Unpinned))
    ));
    let x = h
        .permute(&[2, 0, 1])
        .unwrap()
        .slice(0, 3, 4, -1)
        .unwrap()
        .slice(2, 1, 1, 1)
        .unwrap()
        .broadcast_to(&[4, 2, 5])
        .unwrap();
    let dx = x.descriptor();
    assert_eq!(dx.axes, [4, 2, 5, 0, 0, 0, 0, 0]);
    assert_eq!(dx.strides, [-6, 1, 0, 0, 0, 0, 0, 0]);
    assert_eq!(dx.offset, 20);
    assert_eq!(dx.logical_elements, 40);
    assert_eq!(dx.owner, d.owner);
    assert_eq!(dx.backing_bytes, d.backing_bytes);
    assert!(h.same_backing(&x));
    assert!(x.reshape(&[40]).is_err());
    assert!(x.as_dense().is_err());
    assert!(x.permute(&[0, 0, 1]).is_err());
    assert!(x.broadcast_to(&[4, 3, 5]).is_err());
    assert!(x.slice(0, 0, 2, 0).is_err());
    assert!(x.slice(0, 0, 5, 1).is_err());
    assert_eq!(c.snapshot().unwrap(), before);
    let expected: Vec<u64> = (0..5)
        .flat_map(|_| (0..2).flat_map(|i| (0..4).map(move |k| (i + 2 + 6 * (3 - k)) as usize)))
        .map(|i| v[i].to_bits())
        .collect();
    view_words(&x, &j, &[4, 2, 5], &expected);
    assert_eq!(c.snapshot().unwrap(), before);
    let p = x.pin(&j, &z()).unwrap();
    assert!(p.word_at(&[4, 0, 0]).is_err());
    let b = c.snapshot().unwrap();
    let (out, r) = p.materialize(&j, &z()).unwrap();
    let q = c.snapshot().unwrap();
    assert_eq!(r.logical_elements, 40);
    assert_eq!(r.requested_bytes, 320);
    assert_eq!(r.completed, 40);
    assert_eq!(
        (
            r.work.prepaid,
            r.work.authorized,
            r.work.unused,
            r.work.barriers
        ),
        (200, 200, 0, 2)
    );
    assert_eq!(r.owner, out.descriptor().owner);
    assert!(r.actual_capacity_bytes >= 320);
    assert_eq!(out.descriptor().backing_bytes, r.actual_capacity_bytes);
    assert_ne!(r.owner, d.owner);
    assert_eq!(
        q.committed_bytes - b.committed_bytes,
        r.actual_capacity_bytes
    );
    assert_eq!(q.live_owners - b.live_owners, 1);
    assert_eq!(q.work_spent - b.work_spent, 200);
    assert_eq!(q.payload_spent, b.payload_spent);
    assert_eq!(q.allocator_attempts - b.allocator_attempts, 1);
    assert_eq!(q.allocator_returns - b.allocator_returns, 1);
    assert_eq!(q.accepted_allocations - b.accepted_allocations, 1);
    assert_eq!(q.pending_bytes, 0);
    assert_eq!(q.live_reservations, 0);
    assert_eq!(out.descriptor().strides, [1, 4, 8, 0, 0, 0, 0, 0]);
    view_words(&out, &j, &[4, 2, 5], &expected);
    let reshaped = out.reshape(&[4, 10]).unwrap();
    assert!(out.same_backing(&reshaped));
    assert!(reshaped.as_dense().is_ok());
    let (other, rr) = p.materialize(&j, &z()).unwrap();
    assert_ne!(rr.owner, r.owner);
    view_words(&other, &j, &[4, 2, 5], &expected);
    drop(other);
    drop(reshaped);
    drop(out);
    clean(&c, b);
    drop(p);
    drop(x);
    drop(h);
    drop(pin);
    assert_eq!(c.snapshot().unwrap().committed_bytes, 0);
}
#[test]
fn array_resource_public_rank_extremes_empty_and_reverse() {
    for (axes, raw, w) in [
        (vec![], vec![(-0.0f64).to_bits()], 2u128),
        (
            vec![1, 1, 1, 1, 1, 1, 1, 2],
            vec![(-0.0f64).to_bits(), 1.25f64.to_bits()],
            20,
        ),
        (vec![0, 7, 1], vec![], 0),
    ] {
        let c = ctx(8192, 8192);
        let j = job(&c, 8192, 8192);
        let v: Vec<_> = raw.iter().map(|&x| f64::from_bits(x)).collect();
        let pin = j.import_f64(&v, &z()).unwrap().0;
        let h = A::from_pinned(&axes, &pin).unwrap();
        let b = c.snapshot().unwrap();
        let (o, r) = h.materialize(&j, &z()).unwrap();
        let q = c.snapshot().unwrap();
        assert_eq!(
            (
                r.work.prepaid,
                r.work.authorized,
                r.work.unused,
                r.work.barriers
            ),
            (w, w, 0, 2)
        );
        assert_eq!(r.logical_elements, raw.len() as u64);
        assert_eq!(r.requested_bytes, raw.len() as u64 * 8);
        assert_ne!(r.owner, h.descriptor().owner);
        assert_eq!(q.live_owners, b.live_owners + 1);
        assert_eq!(q.payload_spent, b.payload_spent);
        assert_eq!(
            q.committed_bytes - b.committed_bytes,
            r.actual_capacity_bytes
        );
        if raw.is_empty() {
            assert_eq!(r.actual_capacity_bytes, 0);
            assert_eq!(o.descriptor().offset, 0);
            assert_eq!(o.descriptor().strides, [0; 8]);
            assert!(o.as_dense().is_err());
        }
        view_words(&o, &j, &axes, &raw);
        drop(o);
        clean(&c, b);
    }
    let c = ctx(16384, 8192);
    let j = job(&c, 16384, 8192);
    let v = src(513);
    let pin = j.import_f64(&v, &z()).unwrap().0;
    let h = A::from_pinned(&[513, 1], &pin)
        .unwrap()
        .slice(0, 512, 513, -1)
        .unwrap();
    let expected: Vec<_> = v.iter().rev().map(|x| x.to_bits()).collect();
    let (o, r) = h.materialize(&j, &z()).unwrap();
    assert_eq!(
        (
            r.work.prepaid,
            r.work.authorized,
            r.work.unused,
            r.work.barriers
        ),
        (2052, 2052, 0, 2)
    );
    view_words(&o, &j, &[513, 1], &expected);
}
#[test]
fn array_resource_public_authority_and_real_pressure() {
    let c = ctx(4096, 10000);
    let a = job(&c, 4096, 10000);
    let b = job(&c, 4096, 10000);
    let f = ctx(4096, 10000);
    let fj = job(&f, 4096, 10000);
    let p = a.import_f64(&[1., -0.], &z()).unwrap().0;
    let h = A::from_pinned(&[2, 1], &p).unwrap();
    let pv = h.pin(&a, &z()).unwrap();
    let cb = c.snapshot().unwrap();
    let fb = f.snapshot().unwrap();
    let e = materialize_err(pv.materialize(&b, &z()).err().unwrap());
    assert!(matches!(e.kind, NativeArrayMaterializeKindV1::WrongJob));
    assert_eq!(e.phase, NativeArrayMaterializePhaseV1::Entry);
    let e = materialize_err(pv.materialize(&fj, &z()).err().unwrap());
    assert!(matches!(
        e.kind,
        NativeArrayMaterializeKindV1::ForeignContext
    ));
    assert_eq!(c.snapshot().unwrap(), cb);
    assert_eq!(f.snapshot().unwrap(), fb);
    assert!(h.pin(&fj, &z()).is_err());
    assert_eq!(f.snapshot().unwrap(), fb);
    let repin = h.pin(&b, &z()).unwrap();
    let (o, r) = repin.materialize(&b, &z()).unwrap();
    assert_eq!(r.work.authorized, 8);
    view_words(&o, &b, &[2, 1], &[1f64.to_bits(), (-0.0f64).to_bits()]);
    drop(o);
    drop(repin);
    let c = ctx(64, 10000);
    let a = job(&c, 64, 10000);
    let b = job(&c, 64, 10000);
    let p = a.import_f64(&[1., 2.], &z()).unwrap().0;
    let h = A::from_pinned(&[2, 1], &p)
        .unwrap()
        .broadcast_to(&[2, 2])
        .unwrap();
    let q = b.import_f64(&[3., 4., 5.], &z()).unwrap().0;
    let before = c.snapshot().unwrap();
    let e = materialize_err(h.materialize(&a, &z()).err().unwrap());
    is_ledger(e, C::ResidentLimit);
    assert_eq!(e.work.prepaid, 0);
    clean(&c, before);
    drop(q);
    let (o, r) = h.materialize(&a, &z()).unwrap();
    assert_eq!(r.work.authorized, 16);
    view_words(
        &o,
        &a,
        &[2, 2],
        &[
            1f64.to_bits(),
            2f64.to_bits(),
            1f64.to_bits(),
            2f64.to_bits(),
        ],
    );
}
#[test]
fn array_resource_public_work_resident_actual_extra_and_rollback() {
    // Source import2*3=6, output broadcast four rank2 elements W=16.
    for (cap, work, extra, code) in [
        (47, 1000, false, C::ResidentLimit),
        (48, 21, false, C::WorkLimit),
        (48, 1000, true, C::ResidentLimit),
    ] {
        let c = ctx(cap, work);
        let j = job(&c, cap, work);
        let p = j.import_f64(&[1., -0.], &z()).unwrap().0;
        assert_eq!(p.capacity_bytes(), 16);
        let h = A::from_pinned(&[2, 1], &p)
            .unwrap()
            .broadcast_to(&[2, 2])
            .unwrap();
        let ph = h.pin(&j, &z()).unwrap();
        let b = c.snapshot().unwrap();
        let actual = Arc::new(Mutex::new(None));
        let a = Arc::clone(&actual);
        let g = probe(move |e| match e {
            TestPoint::BeforeNative if extra => TEST_RESERVE_EXTRA.with(|q| q.set(1)),
            TestPoint::F64AfterNative {
                actual_capacity_bytes,
                ..
            } => *a.lock().unwrap() = Some(actual_capacity_bytes),
            _ => {}
        });
        let e = materialize_err(ph.materialize(&j, &z()).err().unwrap());
        drop(g);
        is_ledger(e, code);
        assert_eq!(e.completed, 0);
        assert_eq!(e.work.prepaid, 0);
        assert_eq!(e.work.authorized, 0);
        let q = c.snapshot().unwrap();
        assert_eq!(q.work_spent, b.work_spent);
        if extra {
            assert!(actual.lock().unwrap().unwrap() > 32);
            assert_eq!(e.actual_capacity_bytes, *actual.lock().unwrap());
            assert_eq!(q.allocator_attempts - b.allocator_attempts, 1);
            assert_eq!(q.allocator_returns - b.allocator_returns, 1);
            assert_eq!(q.accepted_allocations, b.accepted_allocations);
        } else {
            assert_eq!(e.phase, NativeArrayMaterializePhaseV1::Admission);
            assert_eq!(q.allocator_attempts, b.allocator_attempts);
            assert_eq!(q.allocator_returns, b.allocator_returns);
            assert_eq!(q.accepted_allocations, b.accepted_allocations);
        }
        clean(&c, b);
    }
    let c = ctx(64, 100);
    let j = job(&c, 64, 100);
    let p = j.import_f64(&[1., 2.], &z()).unwrap().0;
    let h = A::from_pinned(&[2, 1], &p)
        .unwrap()
        .broadcast_to(&[2, 2])
        .unwrap();
    let actual = Arc::new(Mutex::new(None));
    let ar = Arc::clone(&actual);
    let g = probe(move |e| match e {
        TestPoint::BeforeNative => TEST_RESERVE_EXTRA.with(|q| q.set(1)),
        TestPoint::F64AfterNative {
            actual_capacity_bytes,
            ..
        } => *ar.lock().unwrap() = Some(actual_capacity_bytes),
        _ => {}
    });
    let b = c.snapshot().unwrap();
    let (o, r) = h.materialize(&j, &z()).unwrap();
    drop(g);
    assert!(r.actual_capacity_bytes > r.requested_bytes);
    assert_eq!(
        r.actual_capacity_bytes,
        *actual.lock().unwrap().as_ref().unwrap()
    );
    assert_eq!(o.descriptor().backing_bytes, r.actual_capacity_bytes);
    assert_eq!(
        c.snapshot().unwrap().committed_bytes - b.committed_bytes,
        r.actual_capacity_bytes
    );
    assert_eq!(r.work.authorized, 16);
    drop(o);
    clean(&c, b);
}
fn phase(e: TestPoint) -> Option<u8> {
    match e {
        TestPoint::AfterReservation => Some(0),
        TestPoint::BeforeNative => Some(1),
        TestPoint::F64AfterNative { .. } => Some(2),
        TestPoint::AfterMaterialization => Some(3),
        TestPoint::ArrayBeforeSpan { .. } => Some(4),
        TestPoint::ArrayAfterAuthorization { .. } => Some(5),
        TestPoint::ArrayAfterSpan { .. } => Some(6),
        TestPoint::BeforeOwnerShell => Some(7),
        TestPoint::BeforeCommit => Some(8),
        TestPoint::AfterCommit => Some(9),
        _ => None,
    }
}
#[test]
fn array_resource_public_all_actual_cancel_cuts() {
    for n in [1usize, 513] {
        let chunks = n.div_ceil(256);
        let mut schedule = vec![0, 1, 2, 3];
        for _ in 0..chunks {
            schedule.extend([4, 5, 6]);
        }
        schedule.extend([7, 8, 9]);
        for (cut, &expected_phase) in schedule.iter().enumerate() {
            let c = ctx(16384, 16384);
            let j = job(&c, 16384, 16384);
            let v = src(n);
            let source = j.import_f64(&v, &z()).unwrap().0;
            let h = A::from_pinned(&[n as u64, 1], &source).unwrap();
            let h = h.slice(0, (n - 1) as u64, n as u64, -1).unwrap();
            let p = h.pin(&j, &z()).unwrap();
            let b = c.snapshot().unwrap();
            let flag = Arc::new(z());
            let fl = Arc::clone(&flag);
            let i = Arc::new(AtomicUsize::new(0));
            let nidx = Arc::clone(&i);
            let got = Arc::new(Mutex::new(Vec::new()));
            let ggot = Arc::clone(&got);
            let drop_seen = Arc::new(AtomicBool::new(false));
            let ds = Arc::clone(&drop_seen);
            let g = probe(move |e| {
                if matches!(e, TestPoint::AfterVecDrop { .. }) {
                    ds.store(true, Ordering::Release);
                }
                if let Some(ph) = phase(e) {
                    ggot.lock().unwrap().push(ph);
                    if nidx.fetch_add(1, Ordering::AcqRel) == cut {
                        fl.store(true, Ordering::Release);
                    }
                }
            });
            let result = p.materialize(&j, &flag);
            drop(g);
            assert!(flag.load(Ordering::Acquire));
            let seq = got.lock().unwrap();
            assert_eq!(seq[cut], expected_phase);
            assert_eq!(&seq[..=cut], &schedule[..=cut]);
            let q = c.snapshot().unwrap();
            let w = (4 * n) as u128;
            if expected_phase == 9 {
                let (o, r) = result.unwrap();
                assert_eq!(r.work.authorized, w);
                assert_eq!(r.work.prepaid, w);
                assert_eq!(r.completed, n as u64);
                assert_ne!(r.owner, h.descriptor().owner);
                println!(
                    "ND_CANCEL n={n} cut={cut} stage={expected_phase} prepaid={} authorized={} completed={} success=true",
                    r.work.prepaid, r.work.authorized, r.completed
                );
                drop(o);
            } else {
                let e = materialize_err(result.err().unwrap());
                is_ledger(e, C::Cancelled);
                let expected_paid = if cut <= 4 { 0 } else { w };
                assert_eq!(e.work.prepaid, expected_paid);
                assert_eq!(q.work_spent - b.work_spent, expected_paid);
                let authorized = if cut <= 4 {
                    0
                } else if expected_phase >= 7 {
                    w
                } else {
                    let k = (cut - 4) / 3;
                    let current = (4 * ((k + 1) * 256).min(n)) as u128;
                    let prior = (4 * (k * 256).min(n)) as u128;
                    if expected_phase == 4 { prior } else { current }
                };
                assert_eq!(e.work.authorized, authorized);
                assert!(e.completed <= n as u64);
                println!(
                    "ND_CANCEL n={n} cut={cut} stage={expected_phase} prepaid={} authorized={} completed={} success=false",
                    e.work.prepaid, e.work.authorized, e.completed
                );
                if cut >= 1 {
                    assert!(drop_seen.load(Ordering::Acquire));
                }
            }
            clean(&c, b);
        }
    }
}
#[test]
fn array_resource_public_observed_pressure_and_global_work_floor() {
    use crate::resource_context_v1::{EnvironmentFactsV1 as Facts, ResourceFactV1 as Fact};
    let l = limits(500000, 1000000);
    let c = create_resource_context_v1(
        ResourceRequestV1::AdaptiveLocalV1 {
            ceilings: l,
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
        LedgerSlotsV1 {
            jobs: 4,
            owners: 32,
            reservations: 8,
            pins: 24,
            metadata_bytes: u64::MAX,
        },
        &z(),
    )
    .unwrap();
    let j = job(&c, 500000, 1000000);
    let p = j.import_f64(&[1., -0.], &z()).unwrap().0;
    let h = A::from_pinned(&[2, 1], &p)
        .unwrap()
        .broadcast_to(&[2, 2])
        .unwrap();
    let ph = h.pin(&j, &z()).unwrap();
    let b = c.snapshot().unwrap();
    let seen = Arc::new(Mutex::new(None));
    let a = Arc::clone(&seen);
    let g = probe(move |e| match e {
        TestPoint::BeforeNative => TEST_RESERVE_EXTRA.with(|q| q.set(30000)),
        TestPoint::F64AfterNative {
            actual_capacity_bytes,
            ..
        } => *a.lock().unwrap() = Some(actual_capacity_bytes),
        _ => {}
    });
    let e = materialize_err(ph.materialize(&j, &z()).err().unwrap());
    drop(g);
    is_ledger(e, C::HeadroomLimit);
    assert_eq!(e.actual_capacity_bytes, *seen.lock().unwrap());
    assert!(e.actual_capacity_bytes.unwrap() >= 240032);
    assert_eq!(e.work.prepaid, 0);
    assert_eq!(e.work.authorized, 0);
    assert_eq!(e.completed, 0);
    let q = c.snapshot().unwrap();
    assert!(q.pressure_unknown);
    assert_eq!(q.host_epoch_materialized, b.host_epoch_materialized);
    assert_eq!(q.host_epoch_unmaterialized, 0);
    assert_eq!(q.accepted_allocations, b.accepted_allocations);
    clean(&c, b);
    let before = c.snapshot().unwrap();
    let e = materialize_err(ph.materialize(&j, &z()).err().unwrap());
    match e.kind {
        NativeArrayMaterializeKindV1::Ledger(x) => assert_eq!(
            (x.code, x.dimension, x.layer),
            (
                C::Unavailable,
                Some(D::HostAdditionalBytes),
                Some(L::Observed)
            )
        ),
        _ => panic!("unknown pressure"),
    };
    assert_eq!(e.work.prepaid, 0);
    assert_eq!(e.work.authorized, 0);
    assert_eq!(c.snapshot().unwrap(), before);
    // Separate exact global work cap: source6 + competing ingress3 leaves15 < W16.
    let c = ctx(4096, 24);
    let a = job(&c, 4096, 24);
    let b = job(&c, 4096, 24);
    let p = a.import_f64(&[1., 2.], &z()).unwrap().0;
    let h = A::from_pinned(&[2, 1], &p)
        .unwrap()
        .broadcast_to(&[2, 2])
        .unwrap();
    let _other = b.import_f64(&[9.], &z()).unwrap();
    let ph = h.pin(&a, &z()).unwrap();
    let before = c.snapshot().unwrap();
    let e = materialize_err(ph.materialize(&a, &z()).err().unwrap());
    match e.kind {
        NativeArrayMaterializeKindV1::Ledger(x) => {
            assert_eq!((x.code, x.layer), (C::WorkLimit, Some(L::Context)))
        }
        _ => panic!("global work"),
    };
    assert_eq!(e.work.prepaid, 0);
    assert_eq!(e.work.authorized, 0);
    assert_eq!(c.snapshot().unwrap(), before);
}
