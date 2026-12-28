// Independent frozen 01a1 resource verification. Private actual hooks only.
use super::*;
use crate::resource_context_v1::{EnvironmentFactsV1 as Facts, ResourceFactV1 as Fact};
use std::sync::Barrier;
fn lim(r: u64, w: u128, workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: 1024,
        disk_bytes: 1024,
        workers,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 2,
        reservations: 4,
        pins: 4,
        metadata_bytes: u64::MAX,
    }
}
fn explicit(l: ResourceLimitsV1) -> ResourceRequestV1 {
    ResourceRequestV1::ExplicitV1(l)
}
fn adaptive(l: ResourceLimitsV1, bytes: u64) -> ResourceRequestV1 {
    ResourceRequestV1::AdaptiveLocalV1 {
        ceilings: l,
        host_headroom: 0,
        disk_headroom: 0,
        facts: Facts {
            observation_id: 1,
            address_remaining: Fact::Known(bytes),
            process_group_remaining: Fact::NotApplicable,
            commit_remaining: Fact::NotApplicable,
            physical_available: Fact::NotApplicable,
            disk_available: Fact::Known(1024),
            workers_available: Fact::Known(l.workers),
        },
    }
}
fn zero() -> AtomicBool {
    AtomicBool::new(false)
}
fn e(
    code: C,
    d: Option<D>,
    l: Option<L>,
    need: Option<u128>,
    cap: Option<u128>,
    req: Option<u64>,
    actual: Option<u64>,
) -> E {
    E {
        code,
        dimension: d,
        layer: l,
        need,
        cap,
        requested_capacity: req,
        actual_capacity: actual,
        policy_error: None,
    }
}
fn simple(code: C, req: Option<u64>, actual: Option<u64>) -> E {
    e(code, None, None, None, None, req, actual)
}
fn bound(code: C, d: D, l: L, need: u128, cap: u128, req: Option<u64>, actual: Option<u64>) -> E {
    e(code, Some(d), Some(l), Some(need), Some(cap), req, actual)
}
fn assert_err<T>(r: R<T>, expected: E) {
    match r {
        Err(got) => assert_eq!(got, expected),
        Ok(_) => panic!("unexpected success, expected {expected:?}"),
    }
}
fn context(l: ResourceLimitsV1, s: LedgerSlotsV1) -> ResourceContextV1 {
    create_resource_context_v1(explicit(l), s, &zero()).unwrap()
}
fn job(c: &ResourceContextV1, l: ResourceLimitsV1) -> JobBudgetV1 {
    c.open_job(l, &zero()).unwrap()
}
fn snap(c: &ResourceContextV1, comm: u64, pending: u64, work: u128, a: u64, r: u64, accepted: u64) {
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.work_spent,
            s.allocator_attempts,
            s.allocator_returns,
            s.accepted_allocations
        ),
        (comm, pending, work, a, r, accepted)
    );
}
fn empty(c: &ResourceContextV1) {
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_reservations,
            s.live_pin_slots
        ),
        (0, 0, 0, 0, 0)
    );
}
struct ProbeGuard;
impl Drop for ProbeGuard {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| {
            p.replace(None);
        });
        TEST_RESERVE_EXTRA.with(|p| p.set(0));
        TEST_METADATA_EXTRA.with(|p| p.set((None, 0)));
    }
}
fn probe(f: impl FnMut(TestPoint) + 'static) -> ProbeGuard {
    TEST_PROBE.with(|p| {
        assert!(p.borrow().is_none());
        p.replace(Some(Box::new(f)));
    });
    ProbeGuard
}
fn log() -> (Arc<Mutex<Vec<TestPoint>>>, ProbeGuard) {
    let v = Arc::new(Mutex::new(Vec::new()));
    let q = v.clone();
    let g = probe(move |x| q.lock().unwrap().push(x));
    (v, g)
}
fn ptr_from(v: &[TestPoint], requested: u64, actual: u64) -> usize {
    let x: Vec<_> = v
        .iter()
        .filter_map(|e| match e {
            TestPoint::AfterNative {
                requested: r,
                actual: a,
                ptr,
            } => {
                assert_eq!((*r, *a), (requested, actual));
                Some(*ptr)
            }
            _ => None,
        })
        .collect();
    assert_eq!(x.len(), 1);
    x[0]
}
fn check_actual(
    p: &PinnedBytesV1<'_>,
    r: AllocationReceiptV1,
    n: u64,
    cap: u64,
    log: &[TestPoint],
) {
    assert_eq!(
        (
            r.requested_bytes,
            r.actual_capacity_bytes,
            r.initialized_bytes,
            r.work_credits
        ),
        (n, cap, n, n as u128)
    );
    assert_eq!(p.capacity_bytes(), cap);
    assert_eq!(p.owner_id(), r.owner);
    assert_eq!(p.as_slice().len() as u64, n);
    assert!(p.as_slice().iter().all(|&x| x == 0));
    let ptr = ptr_from(log, n, cap);
    if n > 0 {
        assert_eq!(ptr, p.as_slice().as_ptr() as usize);
    }
    assert_eq!(
        log.iter()
            .filter(|x| matches!(x, TestPoint::BeforeNative))
            .count(),
        1
    );
    let after: Vec<_> = log
        .iter()
        .filter_map(|e| match e {
            TestPoint::AfterChunk { initialized } => Some(*initialized),
            _ => None,
        })
        .collect();
    let expect: Vec<_> = (0..n.div_ceil(256))
        .map(|i| ((i + 1) * 256).min(n))
        .collect();
    assert_eq!(after, expect);
    let before: Vec<_> = log
        .iter()
        .filter_map(|e| match e {
            TestPoint::BeforeZeroWrite { initialized, chunk } => Some((*initialized, *chunk)),
            _ => None,
        })
        .collect();
    assert_eq!(
        before,
        (0..n.div_ceil(256))
            .map(|i| (i * 256, (n - i * 256).min(256)))
            .collect::<Vec<_>>()
    );
}
fn meta(l: ResourceLimitsV1, s: LedgerSlotsV1) -> LedgerMetadataQuoteV1 {
    quote_resource_context_v1(explicit(l), s).unwrap().metadata
}
#[test]
fn ledger_resource_public_metadata() {
    let l = lim(100, 100, 2);
    let s = slots();
    let (ev, g) = log();
    let m = meta(l, s);
    let expected = [
        s.jobs as u64 * size_of::<Slot<JobEntry>>() as u64,
        s.owners as u64 * size_of::<Slot<OwnerEntry>>() as u64,
        s.reservations as u64 * size_of::<Slot<ReservationEntry>>() as u64,
        s.pins as u64 * size_of::<Slot<PinEntry>>() as u64,
    ];
    assert_eq!(
        [
            m.jobs_bytes,
            m.owners_bytes,
            m.reservations_bytes,
            m.pins_bytes
        ],
        expected
    );
    assert_eq!(m.table_bytes, expected.into_iter().sum::<u64>());
    assert_eq!(m.shell_bytes, SHELL_BYTES);
    assert_eq!(m.owner_shell_bytes, 512);
    assert_eq!(m.metadata_bytes, m.table_bytes + SHELL_BYTES + 512);
    let owner_shell =
        size_of::<OwnerInner>() + 2 * size_of::<usize>() + std::mem::align_of::<OwnerInner>();
    assert!(owner_shell <= 256);
    let fixed = size_of::<ContextInner>()
        + size_of::<OwnerInner>()
        + size_of::<ResourceContextQuoteV1>() * 2
        + size_of::<ResourceContextSnapshotV1>()
        + size_of::<ResourceJobSnapshotV1>() * 2
        + size_of::<JobEntry>() * 2
        + size_of::<ReservationEntry>() * 2
        + size_of::<PinEntry>() * 2
        + size_of::<OwnerEntry>() * 2
        + size_of::<E>() * 3
        + size_of::<ResourceRequestV1>()
        + size_of::<ResourceContextV1>()
        + size_of::<JobBudgetV1>()
        + size_of::<Reservation<'static>>()
        + size_of::<DiskLeaseV1<'static>>()
        + size_of::<PinnedBytesV1<'static>>()
        + size_of::<AllocationReceiptV1>()
        + size_of::<Vec<u8>>() * 5
        + size_of::<usize>() * 16;
    assert!(fixed <= 4096);
    eprintln!(
        "ACTUAL_METADATA fixed_role={fixed} owner_shell={owner_shell} slots={expected:?} total={}",
        m.metadata_bytes
    );
    assert!(ev.lock().unwrap().is_empty());
    assert_err(
        create_resource_context_v1(
            explicit(l),
            LedgerSlotsV1 {
                metadata_bytes: m.metadata_bytes - 1,
                ..s
            },
            &zero(),
        ),
        bound(
            C::MetadataLimit,
            D::MetadataBytes,
            L::Metadata,
            m.metadata_bytes as u128,
            (m.metadata_bytes - 1) as u128,
            None,
            None,
        ),
    );
    assert_err(
        create_resource_context_v1(adaptive(l, m.metadata_bytes - 1), s, &zero()),
        bound(
            C::HeadroomLimit,
            D::HostAdditionalBytes,
            L::Observed,
            m.metadata_bytes as u128,
            (m.metadata_bytes - 1) as u128,
            None,
            None,
        ),
    );
    assert_err(
        create_resource_context_v1(adaptive(l, 0), s, &AtomicBool::new(true)),
        simple(C::Cancelled, None, None),
    );
    assert!(
        ev.lock().unwrap().is_empty(),
        "metadata preflight native reserve"
    );
    drop(g);
    let (ev, g) = log();
    let c = create_resource_context_v1(adaptive(l, m.metadata_bytes), s, &zero()).unwrap();
    assert_eq!(c.metadata_quote(), m);
    assert_eq!(
        c.snapshot().unwrap().host_epoch_materialized,
        m.metadata_bytes - 512
    );
    let seen: Vec<_> = ev
        .lock()
        .unwrap()
        .iter()
        .filter_map(|e| {
            if let TestPoint::AfterMetadataReserve {
                table,
                requested_bytes,
                actual_bytes,
                ..
            } = e
            {
                Some((*table, *requested_bytes, *actual_bytes))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        ev.lock()
            .unwrap()
            .iter()
            .filter(|p| matches!(p, TestPoint::BeforeMetadataReserve { .. }))
            .count(),
        4
    );
    assert_eq!(
        seen,
        [
            (TableKind::Jobs, expected[0], expected[0]),
            (TableKind::Owners, expected[1], expected[1]),
            (TableKind::Reservations, expected[2], expected[2]),
            (TableKind::Pins, expected[3], expected[3])
        ]
    );
    drop(g);
    drop(c);
    for (i, t) in [
        TableKind::Jobs,
        TableKind::Owners,
        TableKind::Reservations,
        TableKind::Pins,
    ]
    .into_iter()
    .enumerate()
    {
        let flag = Arc::new(zero());
        let f = flag.clone();
        let ev = Arc::new(Mutex::new(Vec::new()));
        let v = ev.clone();
        let g = probe(move |p| {
            if matches!(p, TestPoint::BeforeMetadataReserve { .. }) {
                v.lock().unwrap().push(p);
            }
            if let TestPoint::AfterMetadataReserve { table, .. } = p {
                v.lock().unwrap().push(p);
                if table == t {
                    f.store(true, Ordering::Release);
                }
            }
        });
        assert_err(
            create_resource_context_v1(explicit(l), s, &flag),
            simple(C::Cancelled, Some(expected[i]), Some(expected[i])),
        );
        assert_eq!(ev.lock().unwrap().len(), 2 * (i + 1));
        drop(g);
    }
}
#[test]
fn ledger_resource_public_admission() {
    for (global, local, code, dim, layer) in [
        (
            lim(63, 100, 1),
            lim(63, 100, 1),
            C::ResidentLimit,
            D::ResidentBytes,
            L::Context,
        ),
        (
            lim(64, 100, 1),
            lim(63, 100, 1),
            C::ResidentLimit,
            D::ResidentBytes,
            L::Job,
        ),
        (
            lim(64, 63, 1),
            lim(64, 63, 1),
            C::WorkLimit,
            D::WorkCredits,
            L::Context,
        ),
        (
            lim(64, 64, 1),
            lim(64, 63, 1),
            C::WorkLimit,
            D::WorkCredits,
            L::Job,
        ),
    ] {
        let c = context(global, slots());
        let j = job(&c, local);
        let (ev, g) = log();
        assert_err(
            j.allocate_zeroed(64, &zero()),
            bound(code, dim, layer, 64, 63, Some(64), None),
        );
        assert!(ev.lock().unwrap().is_empty());
        snap(&c, 0, 0, 0, 0, 0, 0);
        drop(g);
    }
    let l = lim(256, 256, 2);
    let c = context(
        l,
        LedgerSlotsV1 {
            owners: 1,
            ..slots()
        },
    );
    let j = job(&c, lim(128, 128, 1));
    let (x, _) = j.allocate_zeroed(1, &zero()).unwrap();
    let (ev, g) = log();
    assert_err(
        j.allocate_zeroed(64, &zero()),
        bound(
            C::MetadataLimit,
            D::OwnerSlots,
            L::Metadata,
            2,
            1,
            Some(64),
            None,
        ),
    );
    assert!(ev.lock().unwrap().is_empty());
    drop(g);
    drop(x);
    let c = context(
        l,
        LedgerSlotsV1 {
            reservations: 1,
            ..slots()
        },
    );
    let j = job(&c, lim(128, 128, 1));
    let d = j.reserve_disk(1, &zero()).unwrap();
    let (ev, g) = log();
    assert_err(
        j.allocate_zeroed(64, &zero()),
        bound(
            C::MetadataLimit,
            D::ReservationSlots,
            L::Metadata,
            2,
            1,
            Some(64),
            None,
        ),
    );
    assert!(ev.lock().unwrap().is_empty());
    drop(g);
    drop(d);
    let c = context(l, LedgerSlotsV1 { pins: 1, ..slots() });
    let j = job(&c, lim(128, 128, 1));
    let (x, _) = j.allocate_zeroed(1, &zero()).unwrap();
    let (ev, g) = log();
    assert_err(
        j.allocate_zeroed(64, &zero()),
        bound(
            C::MetadataLimit,
            D::PinSlots,
            L::Metadata,
            2,
            1,
            Some(64),
            None,
        ),
    );
    assert!(ev.lock().unwrap().is_empty());
    drop(g);
    drop(x);
}
#[test]
fn ledger_resource_public_owner_identity() {
    let c = context(lim(128, 128, 2), slots());
    let j = job(&c, lim(64, 64, 1));
    let (ev, g) = log();
    let (x, r) = j.allocate_zeroed(64, &zero()).unwrap();
    check_actual(&x, r, 64, 64, &ev.lock().unwrap());
    drop(g);
    let shared = x.share();
    let weak = Arc::downgrade(&shared.inner);
    let ptr = x.as_slice().as_ptr();
    let p = j.pin(&shared, &zero()).unwrap();
    assert_eq!(p.as_slice().as_ptr(), ptr);
    assert_eq!(j.snapshot().unwrap().pinned_bytes, 64);
    assert_eq!(c.snapshot().unwrap().live_pin_slots, 1);
    let j2 = job(&c, lim(64, 64, 1));
    let q = j2.pin(&shared, &zero()).unwrap();
    assert_eq!(q.as_slice().as_ptr(), ptr);
    assert_eq!(j2.snapshot().unwrap().pinned_bytes, 64);
    assert_eq!(c.snapshot().unwrap().live_pin_slots, 2);
    snap(&c, 64, 0, 64, 1, 1, 1);
    drop(p);
    drop(q);
    drop(x);
    drop(j);
    drop(j2);
    assert_eq!(c.snapshot().unwrap().workers_held, 0);
    assert_eq!(c.snapshot().unwrap().live_pin_slots, 0);
    snap(&c, 64, 0, 64, 1, 1, 1);
    let ctx = c.clone();
    let g = probe(move |e| {
        if matches!(e, TestPoint::AfterVecDrop { owner: Some(_) }) {
            snap(&ctx, 64, 0, 64, 1, 1, 1)
        }
    });
    drop(shared);
    drop(g);
    assert!(weak.upgrade().is_none());
    empty(&c);
    let c = context(lim(0, 0, 1), slots());
    let j = job(&c, lim(0, 0, 1));
    let (a, ar) = j.allocate_zeroed(0, &zero()).unwrap();
    let (b, br) = j.allocate_zeroed(0, &zero()).unwrap();
    assert_eq!((ar.actual_capacity_bytes, br.actual_capacity_bytes), (0, 0));
    assert_ne!(a.owner_id(), b.owner_id());
    assert!(!a.share().same_owner(&b.share()));
    snap(&c, 0, 0, 0, 2, 2, 2);
    drop(a);
    drop(b);
    empty(&c);
    let c = context(lim(1048576, 1048576, 1), slots());
    let j = job(&c, lim(1048576, 1048576, 1));
    let (ev, g) = log();
    let (x, r) = j.allocate_zeroed(1048576, &zero()).unwrap();
    check_actual(&x, r, 1048576, 1048576, &ev.lock().unwrap());
    snap(&c, 1048576, 0, 1048576, 1, 1, 1);
    drop(g);
    drop(x);
    empty(&c);
    let c = context(lim(64, 64, 1), slots());
    let j = job(&c, lim(64, 64, 1));
    let (x, _) = j.allocate_zeroed(1, &zero()).unwrap();
    let other = context(lim(64, 64, 1), slots());
    let j2 = job(&other, lim(64, 64, 1));
    assert_err(
        j2.pin(&x.share(), &zero()),
        simple(C::ForeignOwner, None, None),
    );
    snap(&other, 0, 0, 0, 0, 0, 0);
    drop(x);
    let c = context(
        lim(64, 64, 1),
        LedgerSlotsV1 {
            owners: 1,
            ..slots()
        },
    );
    let j = job(&c, lim(64, 64, 1));
    {
        let mut s = c.inner.state.lock().unwrap();
        s.owners[0].generation = u64::MAX - 1;
    }
    assert_err(
        j.allocate_zeroed(65, &zero()),
        bound(
            C::ResidentLimit,
            D::ResidentBytes,
            L::Context,
            65,
            64,
            Some(65),
            None,
        ),
    );
    assert_eq!(
        c.inner.state.lock().unwrap().owners[0].generation,
        u64::MAX - 1
    );
    let (x, r) = j.allocate_zeroed(1, &zero()).unwrap();
    assert_eq!(r.owner.generation, u64::MAX);
    drop(x);
    assert_eq!(c.snapshot().unwrap().retired_owners, 1);
    assert_err(
        j.allocate_zeroed(1, &zero()),
        bound(
            C::MetadataLimit,
            D::OwnerSlots,
            L::Metadata,
            2,
            1,
            Some(1),
            None,
        ),
    );
    snap(&c, 0, 0, 1, 1, 1, 1);
}
#[test]
fn ledger_resource_public_races() {
    let c = context(lim(100, 200, 2), slots());
    let a = job(&c, lim(80, 100, 1));
    let b = job(&c, lim(80, 100, 1));
    let barrier = Arc::new(Barrier::new(2));
    std::thread::scope(|sc| {
        let g1 = barrier.clone();
        let g2 = barrier.clone();
        let c2 = c.clone();
        let t = sc.spawn(move || {
            let g = probe(move |p| {
                if p == TestPoint::AfterReservation {
                    g1.wait();
                    g1.wait();
                }
            });
            let (x, _) = a.allocate_zeroed(60, &zero()).unwrap();
            drop(g);
            drop(x);
        });
        g2.wait();
        snap(&c2, 0, 60, 0, 0, 0, 0);
        assert_err(
            b.allocate_zeroed(60, &zero()),
            bound(
                C::ResidentLimit,
                D::ResidentBytes,
                L::Context,
                120,
                100,
                Some(60),
                None,
            ),
        );
        g2.wait();
        t.join().unwrap();
    });
    snap(&c, 0, 0, 60, 1, 1, 1);
    let (x, _) = b.allocate_zeroed(60, &zero()).unwrap();
    snap(&c, 60, 0, 120, 2, 2, 2);
    drop(x);
    let c = context(lim(100, 100, 2), slots());
    let a = job(&c, lim(80, 100, 1));
    let b = job(&c, lim(80, 100, 1));
    let barrier = Barrier::new(2);
    std::thread::scope(|sc| {
        let t = sc.spawn(|| {
            barrier.wait();
            a.debit_work(70, &zero())
        });
        barrier.wait();
        let r = b.debit_work(70, &zero());
        let a_result = t.join().unwrap();
        assert_ne!(a_result.is_ok(), r.is_ok());
        let err = a_result.err().or(r.err()).unwrap();
        assert_eq!(
            err,
            bound(
                C::WorkLimit,
                D::WorkCredits,
                L::Context,
                140,
                100,
                None,
                None
            )
        );
    });
    assert_eq!(
        a.snapshot().unwrap().work_spent + b.snapshot().unwrap().work_spent,
        70
    );
    snap(&c, 0, 0, 70, 0, 0, 0);
    let c = context(lim(1000, 600, 2), slots());
    let a = job(&c, lim(1000, 600, 1));
    let b = job(&c, lim(1000, 300, 1));
    let barrier = Arc::new(Barrier::new(2));
    std::thread::scope(|sc| {
        let q = barrier.clone();
        let a_ref = &a;
        let t = sc.spawn(move || {
            let g = probe(move |p| {
                if p == (TestPoint::BeforeChunk { initialized: 256 }) {
                    q.wait();
                    q.wait();
                }
            });
            let r = a_ref.allocate_zeroed(600, &zero());
            assert_err(
                r,
                bound(
                    C::WorkLimit,
                    D::WorkCredits,
                    L::Context,
                    812,
                    600,
                    Some(600),
                    Some(600),
                ),
            );
            drop(g);
        });
        barrier.wait();
        snap(&c, 0, 600, 256, 1, 1, 1);
        b.debit_work(300, &zero()).unwrap();
        barrier.wait();
        t.join().unwrap();
    });
    snap(&c, 0, 0, 556, 1, 1, 1);
    assert_eq!(a.snapshot().unwrap().work_spent, 256);
    assert_eq!(b.snapshot().unwrap().work_spent, 300);
    let c = context(lim(64, 128, 2), slots());
    let a = job(&c, lim(64, 64, 1));
    let (x, _) = a.allocate_zeroed(64, &zero()).unwrap();
    let share = x.share();
    drop(x);
    drop(a);
    let b = job(&c, lim(64, 64, 1));
    let barrier = Arc::new(Barrier::new(2));
    std::thread::scope(|sc| {
        let q = barrier.clone();
        let t = sc.spawn(move || {
            let g = probe(move |p| {
                if matches!(p, TestPoint::AfterVecDrop { owner: Some(_) }) {
                    q.wait();
                    q.wait();
                }
            });
            drop(share);
            drop(g);
        });
        barrier.wait();
        snap(&c, 64, 0, 64, 1, 1, 1);
        assert_err(
            b.allocate_zeroed(1, &zero()),
            bound(
                C::ResidentLimit,
                D::ResidentBytes,
                L::Context,
                65,
                64,
                Some(1),
                None,
            ),
        );
        barrier.wait();
        t.join().unwrap();
    });
    snap(&c, 0, 0, 64, 1, 1, 1);
    let (x, _) = b.allocate_zeroed(1, &zero()).unwrap();
    snap(&c, 1, 0, 65, 2, 2, 2);
    drop(x);
    // Supplemental exact logical worker/disk race, no claim actual worker or I/O.
    let c = context(lim(64, 64, 1), slots());
    let start = Barrier::new(2);
    let finish = Barrier::new(2);
    std::thread::scope(|sc| {
        let t = sc.spawn(|| {
            start.wait();
            let r = c.open_job(lim(64, 64, 1), &zero());
            let out = r.as_ref().err().copied();
            finish.wait();
            drop(r);
            out
        });
        start.wait();
        let r = c.open_job(lim(64, 64, 1), &zero());
        let out = r.as_ref().err().copied();
        finish.wait();
        drop(r);
        let other = t.join().unwrap();
        assert_ne!(other.is_some(), out.is_some());
        assert_eq!(
            other.or(out).unwrap(),
            bound(C::WorkerLimit, D::Workers, L::Context, 2, 1, None, None)
        );
    });
    assert_eq!(c.snapshot().unwrap().workers_held, 0);
    let l = ResourceLimitsV1 {
        disk_bytes: 100,
        ..lim(64, 64, 2)
    };
    let child = ResourceLimitsV1 {
        disk_bytes: 80,
        ..lim(64, 64, 1)
    };
    let c = context(l, slots());
    let a = job(&c, child);
    let b = job(&c, child);
    let start = Barrier::new(2);
    let finish = Barrier::new(2);
    std::thread::scope(|sc| {
        let t = sc.spawn(|| {
            start.wait();
            let r = a.reserve_disk(60, &zero());
            let out = r.as_ref().err().copied();
            finish.wait();
            drop(r);
            out
        });
        start.wait();
        let r = b.reserve_disk(60, &zero());
        let out = r.as_ref().err().copied();
        finish.wait();
        drop(r);
        let other = t.join().unwrap();
        assert_ne!(other.is_some(), out.is_some());
        assert_eq!(
            other.or(out).unwrap(),
            bound(C::DiskLimit, D::DiskBytes, L::Context, 120, 100, None, None)
        );
    });
    assert_eq!(c.snapshot().unwrap().disk_reserved, 0);
}
#[test]
fn ledger_resource_public_cancellation() {
    let l = lim(1000, 1000, 1);
    let n = 600;
    for (point, paid, allocated) in [
        (None, 0, false),
        (Some(TestPoint::AfterReservation), 0, false),
        (Some(TestPoint::AfterMaterialization), 0, true),
        (Some(TestPoint::BeforeChunk { initialized: 0 }), 0, true),
        (Some(TestPoint::BeforeChunk { initialized: 256 }), 256, true),
        (Some(TestPoint::BeforeChunk { initialized: 512 }), 512, true),
        (Some(TestPoint::BeforeCommit), 600, true),
    ] {
        let c = context(l, slots());
        let j = job(&c, l);
        let flag = Arc::new(AtomicBool::new(point.is_none()));
        let f = flag.clone();
        let ctx = c.clone();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let v = seen.clone();
        let g = probe(move |p| {
            v.lock().unwrap().push(p);
            if let TestPoint::BeforeZeroWrite { initialized, chunk } = p {
                let s = ctx.snapshot().unwrap();
                assert_eq!(s.work_spent, (initialized + chunk) as u128);
                assert_eq!(s.pending_bytes, n);
            }
            if let TestPoint::AfterChunk { initialized } = p {
                let s = ctx.snapshot().unwrap();
                assert_eq!(s.work_spent, initialized as u128);
                assert_eq!(s.pending_bytes, n);
            }
            if Some(p) == point {
                f.store(true, Ordering::Release);
            }
        });
        assert_err(
            j.allocate_zeroed(n, &flag),
            simple(C::Cancelled, Some(n), allocated.then_some(n)),
        );
        let count = u64::from(allocated);
        snap(&c, 0, 0, paid, count, count, count);
        empty(&c);
        let ev = seen.lock().unwrap();
        assert_eq!(
            ev.iter()
                .filter(|p| matches!(p, TestPoint::BeforeNative))
                .count(),
            allocated as usize
        );
        assert_eq!(
            ev.iter()
                .filter(|p| matches!(p, TestPoint::AfterNative { .. }))
                .count(),
            allocated as usize
        );
        let chunks: Vec<_> = ev
            .iter()
            .filter_map(|p| {
                if let TestPoint::AfterChunk { initialized } = p {
                    Some(*initialized as u128)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(chunks.last().copied().unwrap_or(0), paid);
        drop(ev);
        drop(g);
    }
    // Root precision: native actual Ok accepted despite concurrent cancellation, then no initialization.
    let m = meta(l, slots()).metadata_bytes;
    let base = m - 512;
    for (point, work, epoch) in [
        (
            TestPoint::AfterNative {
                requested: 600,
                actual: 600,
                ptr: 0,
            },
            0,
            base + 600,
        ),
        (TestPoint::BeforeOwnerShell, 600, base + 600),
        (TestPoint::BeforeCommit, 600, base + 856),
    ] {
        let c = create_resource_context_v1(adaptive(l, m + 600), slots(), &zero()).unwrap();
        let j = job(&c, l);
        let flag = Arc::new(zero());
        let f = flag.clone();
        let ctx = c.clone();
        let g = probe(move |p| {
            let choose = if matches!(point, TestPoint::AfterNative { .. }) {
                matches!(p, TestPoint::AfterNative { .. })
            } else {
                p == point
            };
            if choose {
                let s = ctx.snapshot().unwrap();
                if p == TestPoint::BeforeOwnerShell {
                    assert_eq!(
                        (s.host_epoch_materialized, s.host_epoch_unmaterialized),
                        (base + 600, 256)
                    );
                }
                if p == TestPoint::BeforeCommit {
                    assert_eq!(
                        (s.host_epoch_materialized, s.host_epoch_unmaterialized),
                        (base + 856, 0)
                    );
                }
                f.store(true, Ordering::Release);
            }
        });
        assert_err(
            j.allocate_zeroed(600, &flag),
            simple(C::Cancelled, Some(600), Some(600)),
        );
        snap(&c, 0, 0, work, 1, 1, 1);
        let s = c.snapshot().unwrap();
        assert_eq!(
            (s.host_epoch_materialized, s.host_epoch_unmaterialized),
            (epoch, 0)
        );
        drop(g);
    }
    let c = context(lim(48, 100, 1), slots());
    let j = job(&c, lim(48, 100, 1));
    let flag = Arc::new(zero());
    let f = flag.clone();
    TEST_RESERVE_EXTRA.with(|x| x.set(32));
    let g = probe(move |p| {
        if matches!(p, TestPoint::AfterNative { .. }) {
            f.store(true, Ordering::Release);
        }
    });
    assert_err(
        j.allocate_zeroed(32, &flag),
        bound(
            C::ResidentLimit,
            D::ResidentBytes,
            L::Context,
            64,
            48,
            Some(32),
            Some(64),
        ),
    );
    snap(&c, 0, 0, 0, 1, 1, 0);
    drop(g);
    let c = context(l, slots());
    let j = job(&c, l);
    let flag = Arc::new(zero());
    let f = flag.clone();
    TEST_RESERVE_EXTRA.with(|x| x.set(usize::MAX - 32));
    let g = probe(move |p| {
        if p == TestPoint::BeforeNative {
            f.store(true, Ordering::Release);
        }
    });
    assert_err(
        j.allocate_zeroed(32, &flag),
        e(
            C::Alloc,
            Some(D::ResidentBytes),
            None,
            None,
            None,
            Some(32),
            None,
        ),
    );
    snap(&c, 0, 0, 0, 1, 0, 0);
    drop(g);
    let c = context(l, slots());
    let j = job(&c, l);
    let flag = Arc::new(zero());
    let f = flag.clone();
    let g = probe(move |p| {
        if p == TestPoint::AfterCommit {
            f.store(true, Ordering::Release);
        }
    });
    let (x, r) = j.allocate_zeroed(600, &flag).unwrap();
    assert_eq!((r.initialized_bytes, r.work_credits), (600, 600));
    snap(&c, 600, 0, 600, 1, 1, 1);
    assert_err(j.debit_work(1, &flag), simple(C::Cancelled, None, None));
    drop(g);
    drop(x);
    empty(&c);
}
#[test]
fn ledger_resource_public_actual_capacity() {
    let c = context(lim(100, 100, 1), slots());
    let j = job(&c, lim(80, 100, 1));
    TEST_RESERVE_EXTRA.with(|x| x.set(32));
    let (ev, g) = log();
    let (x, r) = j.allocate_zeroed(32, &zero()).unwrap();
    check_actual(&x, r, 32, 64, &ev.lock().unwrap());
    snap(&c, 64, 0, 32, 1, 1, 1);
    assert_eq!(c.snapshot().unwrap().peak_resident_bytes, 64);
    drop(g);
    drop(x);
    empty(&c);
    for (global, local, layer) in [
        (lim(48, 100, 1), lim(48, 100, 1), L::Context),
        (lim(64, 100, 1), lim(48, 100, 1), L::Job),
    ] {
        let c = context(global, slots());
        let j = job(&c, local);
        TEST_RESERVE_EXTRA.with(|x| x.set(32));
        let ctx = c.clone();
        let g = probe(move |p| {
            if matches!(p, TestPoint::AfterVecDrop { .. }) {
                snap(&ctx, 0, 32, 0, 1, 1, 0)
            }
        });
        assert_err(
            j.allocate_zeroed(32, &zero()),
            bound(
                C::ResidentLimit,
                D::ResidentBytes,
                layer,
                64,
                48,
                Some(32),
                Some(64),
            ),
        );
        snap(&c, 0, 0, 0, 1, 1, 0);
        assert_eq!(c.snapshot().unwrap().peak_resident_bytes, 32);
        empty(&c);
        drop(g);
    }
    let c = context(lim(100, 100, 2), slots());
    let a = job(&c, lim(100, 100, 1));
    let b = job(&c, lim(100, 100, 1));
    let barrier = Arc::new(Barrier::new(2));
    std::thread::scope(|sc| {
        let q = barrier.clone();
        let ctx = c.clone();
        let t = sc.spawn(move || {
            TEST_RESERVE_EXTRA.with(|x| x.set(32));
            let g = probe(move |p| match p {
                TestPoint::AfterNative { actual, .. } => {
                    assert_eq!(actual, 64);
                    q.wait();
                    q.wait();
                }
                TestPoint::AfterVecDrop { .. } => snap(&ctx, 64, 32, 64, 2, 2, 1),
                _ => {}
            });
            assert_err(
                a.allocate_zeroed(32, &zero()),
                bound(
                    C::ResidentLimit,
                    D::ResidentBytes,
                    L::Context,
                    128,
                    100,
                    Some(32),
                    Some(64),
                ),
            );
            drop(g);
        });
        barrier.wait();
        assert_eq!(c.snapshot().unwrap().pending_bytes, 32);
        let (x, _) = b.allocate_zeroed(64, &zero()).unwrap();
        barrier.wait();
        t.join().unwrap();
        snap(&c, 64, 0, 64, 2, 2, 1);
        drop(x);
    });
}
#[test]
fn ledger_resource_public_adaptive_epoch() {
    let l = lim(512, 1024, 2);
    let m = meta(l, slots()).metadata_bytes;
    let base = m - 512;
    let c = create_resource_context_v1(adaptive(l, m), slots(), &zero()).unwrap();
    let j = job(&c, lim(512, 1024, 1));
    let (ev, g) = log();
    assert_err(
        j.allocate_zeroed(257, &zero()),
        bound(
            C::HeadroomLimit,
            D::HostAdditionalBytes,
            L::Observed,
            (m + 1) as u128,
            m as u128,
            Some(257),
            None,
        ),
    );
    assert!(ev.lock().unwrap().is_empty());
    snap(&c, 0, 0, 0, 0, 0, 0);
    drop(g);
    let c = create_resource_context_v1(adaptive(l, m), slots(), &zero()).unwrap();
    let j = job(&c, lim(512, 1024, 1));
    for i in 1..=2 {
        let (x, r) = j.allocate_zeroed(0, &zero()).unwrap();
        assert_eq!(r.actual_capacity_bytes, 0);
        drop(x);
        assert_eq!(
            c.snapshot().unwrap().host_epoch_materialized,
            base + 256 * i
        );
    }
    assert_err(
        j.allocate_zeroed(0, &zero()),
        bound(
            C::HeadroomLimit,
            D::HostAdditionalBytes,
            L::Observed,
            (m + 256) as u128,
            m as u128,
            Some(0),
            None,
        ),
    );
    snap(&c, 0, 0, 0, 2, 2, 2);
    let c = create_resource_context_v1(adaptive(l, m + 128), slots(), &zero()).unwrap();
    let j = job(&c, lim(512, 1024, 1));
    for i in 1..=2 {
        let (x, _) = j.allocate_zeroed(64, &zero()).unwrap();
        snap(&c, 64, 0, 64 * i as u128, i, i, i);
        drop(x);
        assert_eq!(
            c.snapshot().unwrap().host_epoch_materialized,
            base + 320 * i
        );
    }
    assert_err(
        j.allocate_zeroed(1, &zero()),
        bound(
            C::HeadroomLimit,
            D::HostAdditionalBytes,
            L::Observed,
            (m + 385) as u128,
            (m + 128) as u128,
            Some(1),
            None,
        ),
    );
    snap(&c, 0, 0, 128, 2, 2, 2);
    let c = create_resource_context_v1(adaptive(l, m + 48), slots(), &zero()).unwrap();
    let j = job(&c, lim(512, 1024, 1));
    let (x, _) = j.allocate_zeroed(8, &zero()).unwrap();
    let share = x.share();
    TEST_RESERVE_EXTRA.with(|p| p.set(32));
    let ctx = c.clone();
    let g = probe(move |p| {
        if matches!(p, TestPoint::AfterVecDrop { owner: None }) {
            let s = ctx.snapshot().unwrap();
            assert_eq!(
                (s.committed_bytes, s.pending_bytes, s.pressure_unknown),
                (8, 32, true)
            );
        }
    });
    assert_err(
        j.allocate_zeroed(32, &zero()),
        bound(
            C::HeadroomLimit,
            D::HostAdditionalBytes,
            L::Observed,
            (m + 72) as u128,
            (m + 48) as u128,
            Some(32),
            Some(64),
        ),
    );
    drop(g);
    snap(&c, 8, 0, 8, 2, 2, 1);
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.host_epoch_materialized,
            s.host_epoch_unmaterialized,
            s.pressure_unknown,
            s.health
        ),
        (base + 264, 0, true, H::Ready)
    );
    assert_err(
        j.allocate_zeroed(0, &zero()),
        e(
            C::Unavailable,
            Some(D::HostAdditionalBytes),
            Some(L::Observed),
            None,
            None,
            Some(0),
            None,
        ),
    );
    let p = j.pin(&share, &zero()).unwrap();
    assert_eq!(p.as_slice().len(), 8);
    j.debit_work(1, &zero()).unwrap();
    j.debit_payload(1, &zero()).unwrap();
    let d = j.reserve_disk(1, &zero()).unwrap();
    drop(d);
    drop(p);
    drop(x);
    drop(share);
    empty(&c);
    assert_eq!(c.snapshot().unwrap().host_epoch_materialized, base + 264);
}
#[test]
fn ledger_resource_public_health() {
    let c = context(lim(100, 100, 2), slots());
    let a = job(&c, lim(64, 64, 1));
    let b = job(&c, lim(64, 64, 1));
    let (x, _) = a.allocate_zeroed(1, &zero()).unwrap();
    let (y, _) = b.allocate_zeroed(2, &zero()).unwrap();
    let survivor = y.share();
    drop(y);
    drop(b);
    snap(&c, 3, 0, 3, 2, 2, 2);
    std::mem::forget(x);
    drop(a);
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.health,
            s.active_jobs,
            s.live_job_slots,
            s.leaked_jobs,
            s.workers_held,
            s.live_owners,
            s.live_pin_slots
        ),
        (H::LeakedGuard, 0, 1, 1, 1, 2, 1)
    );
    assert_err(
        c.open_job(lim(64, 64, 1), &zero()),
        simple(C::Unavailable, None, None),
    );
    let ctx = c.clone();
    let g = probe(move |p| {
        if matches!(p, TestPoint::AfterVecDrop { owner: Some(_) }) {
            snap(&ctx, 3, 0, 3, 2, 2, 2)
        }
    });
    drop(survivor);
    drop(g);
    snap(&c, 1, 0, 3, 2, 2, 2);
    assert_eq!(c.snapshot().unwrap().health, H::LeakedGuard);
    let c = context(lim(64, 64, 1), slots());
    let j = job(&c, lim(64, 64, 1));
    let (x, _) = j.allocate_zeroed(1, &zero()).unwrap();
    let y = x.share();
    drop(x);
    drop(j);
    let ctx = c.clone();
    let _ = std::panic::catch_unwind(move || {
        let _g = ctx.inner.state.lock().unwrap();
        panic!("controlled resource test poison")
    });
    assert_err(c.snapshot(), simple(C::Unavailable, None, None));
    let ctx = c.clone();
    let g = probe(move |p| {
        if matches!(p, TestPoint::AfterVecDrop { owner: Some(_) }) {
            let s = ctx.inner.state.lock().err().expect("poison").into_inner();
            assert_eq!(s.committed, 1);
        }
    });
    drop(y);
    drop(g);
    let s = c.inner.state.lock().err().expect("poison").into_inner();
    assert_eq!(s.committed, 0);
    assert_eq!(s.health, H::InvariantUnavailable);
}
