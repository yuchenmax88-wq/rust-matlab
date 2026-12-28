// Independent public synthetic mock refresh resource/race gate.
use super::*;
use crate::resource_context_v1::{
    EnvironmentFactsV1 as Facts, ResourceFactKindV1 as FKind, ResourceFactV1 as Fact,
    ResourcePolicyErrorCodeV1 as PCode,
};
use ResourceObservationErrorCodeV1 as O;
use std::sync::Barrier;
fn lim(resident: u64, work: u128, payload: u64, disk: u64, workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: resident,
        work_credits: work,
        payload_bytes: payload,
        disk_bytes: disk,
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
fn z() -> AtomicBool {
    AtomicBool::new(false)
}
fn facts(id: u64, host: u64, disk: u64, workers: u32) -> Facts {
    Facts {
        observation_id: id,
        address_remaining: Fact::Known(host),
        process_group_remaining: Fact::NotApplicable,
        commit_remaining: Fact::NotApplicable,
        physical_available: Fact::NotApplicable,
        disk_available: Fact::Known(disk),
        workers_available: Fact::Known(workers),
    }
}
fn req(l: ResourceLimitsV1, head: u64, f: Facts) -> ResourceRequestV1 {
    ResourceRequestV1::AdaptiveLocalV1 {
        ceilings: l,
        host_headroom: head,
        disk_headroom: 0,
        facts: f,
    }
}
fn metadata(l: ResourceLimitsV1) -> u64 {
    quote_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots())
        .unwrap()
        .metadata
        .metadata_bytes
}
fn make(l: ResourceLimitsV1, head: u64, id: u64, host: u64) -> ResourceContextV1 {
    create_resource_context_v1(
        req(l, head, facts(id, host, l.disk_bytes, l.workers)),
        slots(),
        &z(),
    )
    .unwrap()
}
fn job(c: &ResourceContextV1, l: ResourceLimitsV1) -> JobBudgetV1 {
    c.open_job(l, &z()).unwrap()
}
fn oe(code: O, current: Option<u64>, supplied: Option<u64>) -> ResourceObservationErrorV1 {
    ResourceObservationErrorV1 {
        code,
        current_observation_id: current,
        supplied_observation_id: supplied,
        policy_error: None,
    }
}
fn obs_err<T>(r: Result<T, ResourceObservationErrorV1>, x: ResourceObservationErrorV1) {
    assert_eq!(r.err().expect("expected observation error"), x);
}
fn le(
    code: C,
    dim: Option<D>,
    layer: Option<L>,
    need: Option<u128>,
    cap: Option<u128>,
    req: Option<u64>,
    actual: Option<u64>,
) -> E {
    E {
        code,
        dimension: dim,
        layer,
        need,
        cap,
        requested_capacity: req,
        actual_capacity: actual,
        policy_error: None,
    }
}
fn bound(
    code: C,
    dim: D,
    layer: L,
    need: u128,
    cap: u128,
    req: Option<u64>,
    actual: Option<u64>,
) -> E {
    le(
        code,
        Some(dim),
        Some(layer),
        Some(need),
        Some(cap),
        req,
        actual,
    )
}
fn err<T>(r: R<T>, x: E) {
    assert_eq!(r.err().expect("expected ledger error"), x);
}
fn epoch(sequence: u64, id: u64) -> ResourceObservationEpochV1 {
    ResourceObservationEpochV1 {
        sequence,
        observation_id: Some(id),
    }
}
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| {
            p.replace(None);
        });
        TEST_RESERVE_EXTRA.with(|x| x.set(0));
        TEST_REFRESH_CANCEL_BEFORE_COMMIT.with(|x| x.set(false));
    }
}
fn probe(f: impl FnMut(TestPoint) + 'static) -> Guard {
    TEST_PROBE.with(|p| {
        assert!(p.borrow().is_none());
        p.replace(Some(Box::new(f)));
    });
    Guard
}
fn only_refresh(
    c: &ResourceContextV1,
    f: Facts,
    prev: ResourceObservationEpochV1,
    seq: u64,
) -> ResourceObservationRefreshReceiptV1 {
    let before = c.snapshot_observation_v1().unwrap();
    let log = Arc::new(Mutex::new(Vec::new()));
    let v = log.clone();
    let g = probe(move |p| v.lock().unwrap().push(p));
    let r = c.refresh_observation_v1(f, &z()).unwrap();
    drop(g);
    assert_eq!(
        *log.lock().unwrap(),
        [TestPoint::BeforeRefreshLock, TestPoint::AfterRefreshCommit],
        "refresh must not allocate or touch buffers"
    );
    assert_eq!(r.previous_epoch, prev);
    assert_eq!(r.current.epoch, epoch(seq, f.observation_id));
    assert_eq!(r.current, c.snapshot_observation_v1().unwrap());
    assert_eq!(c.current_policy().unwrap(), r.current.policy);
    assert_eq!(r.previous_pressure_unknown, before.ledger.pressure_unknown);
    let mut expected = before.ledger;
    expected.host_epoch_materialized = 0;
    expected.host_epoch_unmaterialized = 0;
    expected.pressure_unknown = false;
    assert_eq!(
        r.current.ledger, expected,
        "refresh must preserve lifetime/owner counters"
    );
    assert_eq!(
        r.current.policy.project_limits,
        before.policy.project_limits
    );
    assert_eq!(r.current.policy.adaptive.unwrap().facts, f);
    r
}
#[test]
fn refresh_resource_public_retained_owner_and_epoch() {
    let l = lim(256, 1000, 1000, 100, 2);
    let m = metadata(l);
    let c = make(l, 100, 10, m + 8192 + 100);
    let creation = c.policy();
    let mq = c.metadata_quote();
    let j = job(&c, lim(256, 1000, 1000, 100, 1));
    let (x, _) = j.allocate_zeroed(64, &z()).unwrap();
    let ptr = x.as_slice().as_ptr();
    let id = x.owner_id();
    let share = x.share();
    let weak = Arc::downgrade(&share.inner);
    drop(x);
    drop(j);
    let before = c.snapshot_observation_v1().unwrap();
    assert_eq!(before.epoch, epoch(0, 10));
    assert_eq!(before.ledger.committed_bytes, 64);
    assert_eq!(before.ledger.host_epoch_materialized, m - 512 + 320);
    let r = only_refresh(&c, facts(11, 500, 100, 2), epoch(0, 10), 1);
    assert_eq!(
        r.current.policy.adaptive.unwrap().host.additional_bytes,
        400
    );
    assert_eq!(r.current.ledger.host_epoch_materialized, 0);
    assert_eq!(c.policy(), creation);
    assert_eq!(c.metadata_quote(), mq);
    assert_eq!(before.policy, creation);
    let j = job(&c, lim(256, 1000, 1000, 100, 1));
    let pin = j.pin(&share, &z()).unwrap();
    assert_eq!((pin.owner_id(), pin.as_slice().as_ptr()), (id, ptr));
    assert_eq!(c.snapshot().unwrap().host_epoch_materialized, 0);
    let (out, receipt) = j.allocate_zeroed(100, &z()).unwrap();
    assert_eq!(
        (receipt.actual_capacity_bytes, receipt.work_credits),
        (100, 100)
    );
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.host_epoch_materialized,
            s.work_spent,
            s.allocator_attempts
        ),
        (164, 356, 164, 2)
    );
    assert_eq!(j.snapshot().unwrap().pinned_bytes, 164);
    drop(out);
    drop(pin);
    drop(share);
    assert!(weak.upgrade().is_none());
    let s = c.snapshot().unwrap();
    assert_eq!(
        (s.committed_bytes, s.host_epoch_materialized, s.work_spent),
        (0, 356, 164)
    );
    err(
        j.allocate_zeroed(0, &z()),
        bound(
            C::HeadroomLimit,
            D::HostAdditionalBytes,
            L::Observed,
            612,
            400,
            Some(0),
            None,
        ),
    );
    assert_eq!(c.snapshot().unwrap().allocator_attempts, 2);
    // Target-specific actual compiled role proof, separate disjoint refresh frame.
    let ordinary = size_of::<ContextInner>()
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
        + size_of::<usize>() * 16
        + size_of::<AllocationStrategy<'static>>()
        + size_of::<PreparedCopyPatch<'static>>() * 2
        + size_of::<ByteRangeV1>()
        + size_of::<ScalarBytePatchV1>()
        + size_of::<CopyPatchErrorV1>() * 2
        + size_of::<u128>() * 4
        + size_of::<[usize; 8]>();
    let refresh = size_of::<ContextInner>()
        + size_of::<ResourceContextV1>()
        + size_of::<Facts>() * 2
        + size_of::<ResourceRequestV1>()
        + size_of::<ResolvedResourcePolicyV1>() * 3
        + size_of::<crate::resource_context_v1::AdaptiveResolutionV1>()
        + size_of::<ResourceObservationEpochV1>() * 2
        + size_of::<ResourceContextSnapshotV1>()
        + size_of::<ResourceObservationSnapshotV1>()
        + size_of::<ResourceObservationRefreshReceiptV1>()
        + size_of::<ResourceObservationErrorV1>() * 3
        + size_of::<ResourcePolicyErrorV1>()
        + size_of::<OwnerEntry>()
        + size_of::<u128>() * 2
        + size_of::<[usize; 24]>();
    let owner =
        size_of::<OwnerInner>() + 2 * size_of::<usize>() + std::mem::align_of::<OwnerInner>();
    assert!(ordinary <= 4096 && refresh <= 4096 && owner <= 256);
    eprintln!("REFRESH_ACTUAL_METADATA ordinary={ordinary} refresh={refresh} owner={owner}");
}
#[test]
fn refresh_resource_public_pressure_recovery() {
    let l = lim(128, 1000, 1000, 100, 2);
    let m = metadata(l);
    let base = m - 512;
    let c = make(l, 0, 20, m + 48);
    let j = job(&c, lim(128, 1000, 1000, 100, 1));
    let (x, _) = j.allocate_zeroed(8, &z()).unwrap();
    let share = x.share();
    let ptr = x.as_slice().as_ptr();
    TEST_RESERVE_EXTRA.with(|x| x.set(32));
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
    err(
        j.allocate_zeroed(32, &z()),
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
    drop(x);
    drop(j);
    let before = c.snapshot_observation_v1().unwrap();
    assert_eq!(
        (
            before.ledger.host_epoch_materialized,
            before.ledger.pressure_unknown,
            before.ledger.committed_bytes,
            before.ledger.work_spent,
            before.ledger.allocator_attempts,
            before.ledger.allocator_returns,
            before.ledger.accepted_allocations
        ),
        (base + 264, true, 8, 8, 2, 2, 1)
    );
    for id in [20, 19] {
        obs_err(
            c.refresh_observation_v1(facts(id, 0, 100, 2), &z()),
            oe(O::StaleObservation, Some(20), Some(id)),
        );
        assert_eq!(c.snapshot_observation_v1().unwrap(), before);
    }
    let mut bad = facts(21, 0, 100, 2);
    bad.address_remaining = Fact::Unknown;
    obs_err(
        c.refresh_observation_v1(bad, &z()),
        ResourceObservationErrorV1 {
            policy_error: Some(ResourcePolicyErrorV1 {
                code: PCode::UnknownFact,
                fact: Some(FKind::AddressRemaining),
            }),
            ..oe(O::Policy, Some(20), Some(21))
        },
    );
    assert_eq!(c.snapshot_observation_v1().unwrap(), before);
    obs_err(
        c.refresh_observation_v1(facts(21, 0, 100, 2), &AtomicBool::new(true)),
        oe(O::Cancelled, None, Some(21)),
    );
    assert_eq!(c.snapshot_observation_v1().unwrap(), before);
    let r = only_refresh(&c, facts(21, 0, 100, 2), epoch(0, 20), 1);
    assert!(r.previous_pressure_unknown);
    assert_eq!(r.current.policy.adaptive.unwrap().host.additional_bytes, 0);
    assert!(!r.current.ledger.pressure_unknown);
    let j = job(&c, lim(128, 1000, 1000, 100, 1));
    let pin = j.pin(&share, &z()).unwrap();
    assert_eq!(pin.as_slice().as_ptr(), ptr);
    err(
        j.allocate_zeroed(0, &z()),
        bound(
            C::HeadroomLimit,
            D::HostAdditionalBytes,
            L::Observed,
            256,
            0,
            Some(0),
            None,
        ),
    );
    drop(pin);
    drop(j);
    only_refresh(&c, facts(22, 512, 100, 2), epoch(1, 21), 2);
    let j = job(&c, lim(128, 1000, 1000, 100, 1));
    let (x, _) = j.allocate_zeroed(1, &z()).unwrap();
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.host_epoch_materialized,
            s.work_spent,
            s.allocator_attempts,
            s.accepted_allocations
        ),
        (9, 257, 9, 3, 2)
    );
    drop(x);
    drop(share);
    assert_eq!(c.snapshot().unwrap().host_epoch_materialized, 257);
}
#[test]
fn refresh_resource_public_cancellation_order() {
    let l = lim(64, 100, 100, 100, 1);
    let c = make(l, 0, 30, metadata(l) + 1000);
    let before = c.snapshot_observation_v1().unwrap();
    obs_err(
        c.refresh_observation_v1(facts(31, 0, 100, 1), &AtomicBool::new(true)),
        oe(O::Cancelled, None, Some(31)),
    );
    assert_eq!(c.snapshot_observation_v1().unwrap(), before);
    let flag = Arc::new(z());
    let f = flag.clone();
    let g = probe(move |p| {
        if p == TestPoint::BeforeRefreshLock {
            f.store(true, Ordering::Release);
        }
    });
    obs_err(
        c.refresh_observation_v1(facts(31, 0, 100, 1), &flag),
        oe(O::Cancelled, None, Some(31)),
    );
    drop(g);
    assert_eq!(c.snapshot_observation_v1().unwrap(), before);
    let flag = z();
    TEST_REFRESH_CANCEL_BEFORE_COMMIT.with(|x| x.set(true));
    obs_err(
        c.refresh_observation_v1(facts(31, 0, 100, 1), &flag),
        oe(O::Cancelled, Some(30), Some(31)),
    );
    TEST_REFRESH_CANCEL_BEFORE_COMMIT.with(|x| x.set(false));
    assert_eq!(c.snapshot_observation_v1().unwrap(), before);
    let mut bad = facts(30, 0, 100, 1);
    bad.address_remaining = Fact::Unknown;
    obs_err(
        c.refresh_observation_v1(bad, &z()),
        oe(O::StaleObservation, Some(30), Some(30)),
    );
    let flag = Arc::new(z());
    let f = flag.clone();
    let g = probe(move |p| {
        if p == TestPoint::AfterRefreshCommit {
            f.store(true, Ordering::Release);
        }
    });
    let r = c
        .refresh_observation_v1(facts(31, 0, 100, 1), &flag)
        .unwrap();
    drop(g);
    assert_eq!(r.current.epoch, epoch(1, 31));
    assert_eq!(c.snapshot_observation_v1().unwrap(), r.current);
    obs_err(
        c.refresh_observation_v1(facts(32, 0, 100, 1), &flag),
        oe(O::Cancelled, None, Some(32)),
    );
}
#[test]
fn refresh_resource_public_open_job_race() {
    let l = lim(64, 100, 100, 100, 2);
    let child = lim(64, 100, 100, 100, 1);
    let c = make(l, 0, 40, metadata(l) + 1000);
    let before = c.snapshot_observation_v1().unwrap();
    let gate = Arc::new(Barrier::new(2));
    std::thread::scope(|sc| {
        let q = gate.clone();
        let x = c.clone();
        let t = sc.spawn(move || {
            let g = probe(move |p| {
                if p == TestPoint::BeforeRefreshLock {
                    q.wait();
                    q.wait();
                }
            });
            let r = x.refresh_observation_v1(facts(41, 100, 100, 0), &z());
            drop(g);
            r
        });
        gate.wait();
        let j = job(&c, child);
        assert_eq!(c.snapshot_observation_v1().unwrap().epoch, epoch(0, 40));
        gate.wait();
        obs_err(t.join().unwrap(), oe(O::Busy, Some(40), Some(41)));
        drop(j);
    });
    assert_eq!(c.snapshot_observation_v1().unwrap(), before);
    let gate = Arc::new(Barrier::new(2));
    std::thread::scope(|sc| {
        let q = gate.clone();
        let x = c.clone();
        let t = sc.spawn(move || {
            let g = probe(move |p| {
                if p == TestPoint::AfterRefreshCommit {
                    q.wait();
                    q.wait();
                }
            });
            let r = x
                .refresh_observation_v1(facts(41, 100, 100, 0), &z())
                .unwrap();
            drop(g);
            r
        });
        gate.wait();
        let s = c.snapshot_observation_v1().unwrap();
        assert_eq!(s.epoch, epoch(1, 41));
        assert_eq!(s.policy.effective_workers, 0);
        assert_eq!(c.policy(), before.policy);
        err(
            c.open_job(child, &z()),
            bound(C::WorkerLimit, D::Workers, L::Observed, 1, 0, None, None),
        );
        gate.wait();
        assert_eq!(t.join().unwrap().current, s);
    });
    only_refresh(&c, facts(42, 100, 100, 2), epoch(1, 41), 2);
    let j = job(&c, child);
    drop(j);
}
#[test]
fn refresh_resource_public_owner_drop_race() {
    let l = lim(256, 1000, 1000, 100, 1);
    let c = make(l, 0, 50, metadata(l) + 1000);
    let j = job(&c, l);
    let (x, _) = j.allocate_zeroed(64, &z()).unwrap();
    let share = x.share();
    let weak = Arc::downgrade(&share.inner);
    drop(x);
    drop(j);
    let gate = Arc::new(Barrier::new(2));
    std::thread::scope(|sc| {
        let q = gate.clone();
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
        gate.wait();
        assert_eq!(c.snapshot().unwrap().committed_bytes, 64);
        let r = only_refresh(&c, facts(51, 400, 100, 1), epoch(0, 50), 1);
        assert_eq!(
            (
                r.current.ledger.committed_bytes,
                r.current.ledger.host_epoch_materialized
            ),
            (64, 0)
        );
        gate.wait();
        t.join().unwrap();
    });
    assert!(weak.upgrade().is_none());
    assert_eq!(
        (
            c.snapshot().unwrap().committed_bytes,
            c.snapshot().unwrap().host_epoch_materialized
        ),
        (0, 0)
    );
    let j = job(&c, l);
    let (x, _) = j.allocate_zeroed(100, &z()).unwrap();
    drop(x);
    assert_eq!(c.snapshot().unwrap().host_epoch_materialized, 356);
    err(
        j.allocate_zeroed(0, &z()),
        bound(
            C::HeadroomLimit,
            D::HostAdditionalBytes,
            L::Observed,
            612,
            400,
            Some(0),
            None,
        ),
    );
}
#[test]
fn refresh_resource_public_cumulative_health() {
    let l = lim(64, 100, 100, 100, 1);
    let c = make(l, 0, 60, metadata(l) + 1000);
    let j = job(&c, l);
    j.debit_work(90, &z()).unwrap();
    j.debit_payload(90, &z()).unwrap();
    let d = j.reserve_disk(80, &z()).unwrap();
    drop(d);
    drop(j);
    only_refresh(&c, facts(61, 400, 30, 1), epoch(0, 60), 1);
    let j = job(&c, l);
    err(
        j.debit_work(11, &z()),
        bound(
            C::WorkLimit,
            D::WorkCredits,
            L::Context,
            101,
            100,
            None,
            None,
        ),
    );
    err(
        j.debit_payload(11, &z()),
        bound(
            C::PayloadLimit,
            D::PayloadBytes,
            L::Context,
            101,
            100,
            None,
            None,
        ),
    );
    err(
        j.reserve_disk(31, &z()),
        bound(
            C::DiskLimit,
            D::DiskAdditionalBytes,
            L::Observed,
            31,
            30,
            None,
            None,
        ),
    );
    drop(j);
    for req in [
        ResourceRequestV1::ExplicitV1(l),
        ResourceRequestV1::LegacyV1,
    ] {
        let c = create_resource_context_v1(req, slots(), &z()).unwrap();
        let before = c.snapshot_observation_v1().unwrap();
        assert_eq!(
            before.epoch,
            ResourceObservationEpochV1 {
                sequence: 0,
                observation_id: None
            }
        );
        obs_err(
            c.refresh_observation_v1(facts(1, 0, 0, 0), &z()),
            oe(O::UnsupportedProfile, None, Some(1)),
        );
        obs_err(
            c.refresh_observation_v1(facts(1, 0, 0, 0), &AtomicBool::new(true)),
            oe(O::Cancelled, None, Some(1)),
        );
        assert_eq!(c.snapshot_observation_v1().unwrap(), before);
    }
    let c = make(l, 0, 60, metadata(l) + 1000);
    let j = job(&c, l);
    let (x, _) = j.allocate_zeroed(1, &z()).unwrap();
    std::mem::forget(x);
    drop(j);
    let before = c.snapshot_observation_v1().unwrap();
    assert_eq!(before.ledger.health, H::LeakedGuard);
    obs_err(
        c.refresh_observation_v1(facts(61, 0, 100, 1), &z()),
        oe(O::Unavailable, None, Some(61)),
    );
    assert_eq!(c.snapshot_observation_v1().unwrap(), before);
    let c = make(l, 0, 60, metadata(l) + 1000);
    let j = job(&c, l);
    let (x, _) = j.allocate_zeroed(1, &z()).unwrap();
    let y = x.share();
    drop(x);
    drop(j);
    let ctx = c.clone();
    let _ = std::panic::catch_unwind(move || {
        let _guard = ctx.inner.state.lock().unwrap();
        panic!("controlled refresh resource poison")
    });
    obs_err(c.snapshot_observation_v1(), oe(O::Unavailable, None, None));
    obs_err(
        c.refresh_observation_v1(facts(61, 0, 100, 1), &z()),
        oe(O::Unavailable, None, Some(61)),
    );
    let ctx = c.clone();
    let g = probe(move |p| {
        if matches!(p, TestPoint::AfterVecDrop { owner: Some(_) }) {
            assert_eq!(
                ctx.inner.state.lock().err().unwrap().into_inner().committed,
                1
            );
        }
    });
    drop(y);
    drop(g);
    assert_eq!(
        c.inner.state.lock().err().unwrap().into_inner().committed,
        0
    );
}
