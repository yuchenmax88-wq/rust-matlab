#![cfg(feature = "runtime-resource-context-experimental")]
// Independent public API test adapter frozen before 01a2b implementation access.
// Basis: root refresh contract SHA256 ab82d4aec06e7ed8798c658303319b1b93b95b9526bac2098e61b6aef0dce35e.
use ResourceFactV1::{Known, NotApplicable, Unknown};
use ResourceLedgerCodeV1 as LC;
use ResourceLedgerDimensionV1 as D;
use ResourceLedgerLayerV1 as L;
use ResourceObservationErrorCodeV1 as OC;
use ruat::resource_context_v1::{ledger_v1::*, *};
use std::sync::atomic::AtomicBool;

static NO: AtomicBool = AtomicBool::new(false);
static YES: AtomicBool = AtomicBool::new(true);

fn limits(r: u64, w: u128, p: u64, d: u64, k: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: p,
        disk_bytes: d,
        workers: k,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 4,
        reservations: 4,
        pins: 4,
        metadata_bytes: 65536,
    }
}
fn facts(
    id: u64,
    host: u64,
    disk: ResourceFactV1<u64>,
    workers: ResourceFactV1<u32>,
) -> EnvironmentFactsV1 {
    EnvironmentFactsV1 {
        observation_id: id,
        address_remaining: Known(host),
        process_group_remaining: Known(host),
        commit_remaining: NotApplicable,
        physical_available: Known(host),
        disk_available: disk,
        workers_available: workers,
    }
}
fn request(l: ResourceLimitsV1, f: EnvironmentFactsV1) -> ResourceRequestV1 {
    ResourceRequestV1::AdaptiveLocalV1 {
        ceilings: l,
        host_headroom: 100,
        disk_headroom: 10,
        facts: f,
    }
}
// Keep the independently frozen piecewise reference, not the production reduction.
#[allow(clippy::implicit_saturating_sub)]
fn expected_headroom(value: u64, headroom: u64) -> ObservedHeadroomV1 {
    ObservedHeadroomV1 {
        minimum_remaining: value,
        requested_headroom: headroom,
        applied_headroom: if value < headroom { value } else { headroom },
        additional_bytes: if value < headroom {
            0
        } else {
            value - headroom
        },
    }
}
// This helper is deliberately fixture-oriented: supplied host facts in success
// controls all equal, with commit NA (mask 0b1011). No production resolver call.
fn expected_policy(
    l: ResourceLimitsV1,
    f: EnvironmentFactsV1,
    host: u64,
    disk: Option<u64>,
    workers: Option<u32>,
) -> ResolvedResourcePolicyV1 {
    ResolvedResourcePolicyV1 {
        profile: ResourceProfileV1::AdaptiveLocalV1,
        project_limits: l,
        effective_workers: workers.map_or(0, |w| w.min(l.workers)),
        adaptive: Some(AdaptiveResolutionV1 {
            facts: f,
            host: expected_headroom(host, 100),
            host_limiting_mask: 11,
            disk: disk.map(|x| expected_headroom(x, 10)),
            requested_disk_headroom: 10,
            workers_available: workers,
        }),
    }
}
fn epoch(seq: u64, id: Option<u64>) -> ResourceObservationEpochV1 {
    ResourceObservationEpochV1 {
        sequence: seq,
        observation_id: id,
    }
}
fn tag(
    e: ResourceObservationEpochV1,
    p: ResolvedResourcePolicyV1,
    l: ResourceContextSnapshotV1,
) -> ResourceObservationSnapshotV1 {
    ResourceObservationSnapshotV1 {
        epoch: e,
        policy: p,
        ledger: l,
    }
}
fn snap0(m: LedgerMetadataQuoteV1, adaptive: bool) -> ResourceContextSnapshotV1 {
    ResourceContextSnapshotV1 {
        committed_bytes: 0,
        pending_bytes: 0,
        peak_resident_bytes: 0,
        work_spent: 0,
        payload_spent: 0,
        disk_reserved: 0,
        workers_held: 0,
        active_jobs: 0,
        live_owners: 0,
        live_reservations: 0,
        live_pin_slots: 0,
        metadata_bytes: m.metadata_bytes,
        host_epoch_unmaterialized: 0,
        host_epoch_materialized: if adaptive {
            m.table_bytes + m.shell_bytes
        } else {
            0
        },
        pressure_unknown: false,
        allocator_attempts: 0,
        allocator_returns: 0,
        accepted_allocations: 0,
        health: ResourceLedgerHealthV1::Ready,
        live_job_slots: 0,
        leaked_jobs: 0,
        retired_jobs: 0,
        retired_owners: 0,
        retired_reservations: 0,
        retired_pins: 0,
    }
}
fn oe(
    code: OC,
    current: Option<u64>,
    supplied: Option<u64>,
    policy_error: Option<ResourcePolicyErrorV1>,
) -> ResourceObservationErrorV1 {
    ResourceObservationErrorV1 {
        code,
        current_observation_id: current,
        supplied_observation_id: supplied,
        policy_error,
    }
}
fn le(code: LC, dim: D, layer: L, need: u128, cap: u128) -> ResourceLedgerErrorV1 {
    ResourceLedgerErrorV1 {
        code,
        dimension: Some(dim),
        layer: Some(layer),
        need: Some(need),
        cap: Some(cap),
        requested_capacity: None,
        actual_capacity: None,
        policy_error: None,
    }
}
fn req(mut e: ResourceLedgerErrorV1, n: u64) -> ResourceLedgerErrorV1 {
    e.requested_capacity = Some(n);
    e
}
fn good<T, E: std::fmt::Debug>(r: Result<T, E>) -> T {
    match r {
        Ok(x) => x,
        Err(e) => panic!("unexpected error: {e:?}"),
    }
}
fn bad<T, E: std::fmt::Debug + PartialEq>(r: Result<T, E>, e: E) {
    match r {
        Ok(_) => panic!("unexpected success"),
        Err(x) => assert_eq!(x, e),
    }
}
fn observe(c: &ResourceContextV1, want: ResourceObservationSnapshotV1) {
    assert_eq!(good(c.current_policy()), want.policy);
    assert_eq!(good(c.snapshot_observation_v1()), want);
    assert_eq!(good(c.snapshot()), want.ledger);
}
fn refresh(
    c: &ResourceContextV1,
    f: EnvironmentFactsV1,
    prior: ResourceObservationSnapshotV1,
    current: ResourceObservationSnapshotV1,
) {
    let r = good(c.refresh_observation_v1(f, &NO));
    assert_eq!(
        r,
        ResourceObservationRefreshReceiptV1 {
            previous_epoch: prior.epoch,
            current,
            previous_pressure_unknown: prior.ledger.pressure_unknown
        }
    );
    observe(c, current);
}
fn reject_refresh(
    c: &ResourceContextV1,
    f: EnvironmentFactsV1,
    cancel: &AtomicBool,
    err: ResourceObservationErrorV1,
    before: ResourceObservationSnapshotV1,
) {
    bad(c.refresh_observation_v1(f, cancel), err);
    observe(c, before);
}

#[test]
fn unsupported_and_cancelled_creation_policies() {
    let l = limits(800, 99, 33, 17, 2);
    let f = facts(9, 1000000, Known(90), Known(2));
    for (r, p) in [
        (
            ResourceRequestV1::LegacyV1,
            ResolvedResourcePolicyV1 {
                profile: ResourceProfileV1::LegacyV1,
                project_limits: limits(8388608, 40000000, 16777216, 0, 1),
                effective_workers: 1,
                adaptive: None,
            },
        ),
        (
            ResourceRequestV1::ExplicitV1(l),
            ResolvedResourcePolicyV1 {
                profile: ResourceProfileV1::ExplicitV1,
                project_limits: l,
                effective_workers: 2,
                adaptive: None,
            },
        ),
    ] {
        let c = good(create_resource_context_v1(r, slots(), &NO));
        let m = c.metadata_quote();
        let v = tag(epoch(0, None), p, snap0(m, false));
        assert_eq!(c.policy(), p);
        observe(&c, v);
        reject_refresh(
            &c,
            f,
            &NO,
            oe(OC::UnsupportedProfile, None, Some(9), None),
            v,
        );
        reject_refresh(&c, f, &YES, oe(OC::Cancelled, None, Some(9), None), v);
        assert_eq!(c.metadata_quote(), m);
        assert_eq!(c.policy(), p);
    }
}

#[test]
fn retained_actual_bytes_cross_epoch_no_double_charge() {
    let l = limits(256, 300, 100, 100, 2);
    let j1 = limits(256, 300, 100, 100, 1);
    let f0 = facts(10, 1000000, Known(1000), Known(2));
    let r = request(l, f0);
    let q = good(quote_resource_context_v1(r, slots()));
    let c = good(create_resource_context_v1(r, slots(), &NO));
    let p0 = expected_policy(l, f0, 1000000, Some(1000), Some(2));
    assert_eq!(q.policy, p0);
    assert_eq!(c.policy(), p0);
    let m = c.metadata_quote();
    assert_eq!(m, q.metadata);
    assert!(m.metadata_bytes > 400);
    let initial = tag(epoch(0, Some(10)), p0, snap0(m, true));
    observe(&c, initial);

    let j = good(c.open_job(j1, &NO));
    let (pin, a) = good(j.allocate_zeroed(64, &NO));
    // Accepted physical buffer identity, actual capacity read from public receipt.
    // On this frozen exact target expected requested=actual. A different allocator
    // is a platform evidence discrepancy, not a reason to fabricate a result.
    assert_eq!(a.requested_bytes, 64);
    assert_eq!(a.actual_capacity_bytes, 64);
    assert_eq!(a.initialized_bytes, 64);
    assert_eq!(a.work_credits, 64);
    assert_eq!(pin.as_slice(), &[0u8; 64]);
    let ptr = pin.as_slice().as_ptr() as usize;
    let oid = pin.owner_id();
    let kept = pin.share();
    assert_eq!(kept.owner_id(), oid);
    good(j.debit_payload(17, &NO));
    let lease = good(j.reserve_disk(20, &NO));
    assert_eq!(lease.bytes(), 20);
    drop(lease);
    drop(pin);
    drop(j);
    let mut ledger = initial.ledger;
    ledger.committed_bytes = 64;
    ledger.peak_resident_bytes = 64;
    ledger.work_spent = 64;
    ledger.payload_spent = 17;
    ledger.live_owners = 1;
    ledger.host_epoch_materialized += 64 + 256;
    ledger.allocator_attempts = 1;
    ledger.allocator_returns = 1;
    ledger.accepted_allocations = 1;
    let old = tag(initial.epoch, p0, ledger);
    observe(&c, old);

    let f1 = facts(11, 500, Known(80), Known(1));
    let p1 = expected_policy(l, f1, 500, Some(80), Some(1));
    let mut fresh = ledger;
    fresh.host_epoch_materialized = 0;
    let new = tag(epoch(1, Some(11)), p1, fresh);
    refresh(&c, f1, old, new);
    assert_eq!(old.epoch, epoch(0, Some(10)));
    assert_eq!(old.policy, p0);
    assert_eq!(old.ledger, ledger);
    assert_eq!(c.policy(), p0);
    assert_eq!(c.metadata_quote(), m);
    assert_eq!(kept.owner_id(), oid);
    assert_eq!(kept.capacity_bytes(), 64);
    bad(
        c.open_job(l, &NO),
        le(LC::WorkerLimit, D::Workers, L::Observed, 2, 1),
    );
    observe(&c, new);

    let j = good(c.open_job(j1, &NO));
    let pin = good(j.pin(&kept, &NO));
    assert_eq!(pin.owner_id(), oid);
    assert_eq!(pin.as_slice().as_ptr() as usize, ptr);
    assert_eq!(pin.as_slice(), &[0u8; 64]);
    assert!(pin.share().same_owner(&kept));
    assert_eq!(good(c.snapshot()).host_epoch_materialized, 0);
    assert_eq!(good(j.snapshot()).pinned_bytes, 64);
    bad(
        j.reserve_disk(71, &NO),
        le(LC::DiskLimit, D::DiskAdditionalBytes, L::Observed, 71, 70),
    );
    let disk = good(j.reserve_disk(70, &NO));
    drop(disk);
    let (np, b) = good(j.allocate_zeroed(100, &NO));
    assert_eq!(b.actual_capacity_bytes, 100);
    assert_eq!(b.initialized_bytes, 100);
    assert_eq!(b.work_credits, 100);
    assert_ne!(np.owner_id(), oid);
    assert_eq!(np.as_slice(), &[0u8; 100]);
    assert_eq!(good(j.snapshot()).pinned_bytes, 164);
    let kept2 = np.share();
    drop(np);
    drop(pin);
    drop(j);
    let mut both = fresh;
    both.committed_bytes = 164;
    both.peak_resident_bytes = 164;
    both.work_spent = 164;
    both.live_owners = 2;
    both.host_epoch_materialized = 356;
    both.allocator_attempts = 2;
    both.allocator_returns = 2;
    both.accepted_allocations = 2;
    observe(&c, tag(new.epoch, p1, both));

    drop(kept2);
    both.committed_bytes = 64;
    both.live_owners = 1;
    observe(&c, tag(new.epoch, p1, both));
    drop(kept);
    both.committed_bytes = 0;
    both.live_owners = 0;
    observe(&c, tag(new.epoch, p1, both));
    let j = good(c.open_job(j1, &NO));
    let before = good(c.snapshot_observation_v1());
    bad(
        j.allocate_zeroed(0, &NO),
        req(
            le(
                LC::HeadroomLimit,
                D::HostAdditionalBytes,
                L::Observed,
                612,
                400,
            ),
            0,
        ),
    );
    observe(&c, before);
    drop(j);
    observe(&c, tag(new.epoch, p1, both));
    let f2 = facts(19, 1000, Known(80), Known(1));
    let p2 = expected_policy(l, f2, 1000, Some(80), Some(1));
    let mut fresh2 = both;
    fresh2.host_epoch_materialized = 0;
    let n2 = tag(epoch(2, Some(19)), p2, fresh2);
    refresh(&c, f2, tag(new.epoch, p1, both), n2);
    let j = good(c.open_job(j1, &NO));
    let (p, a) = good(j.allocate_zeroed(0, &NO));
    assert_eq!(a.actual_capacity_bytes, 0);
    assert_eq!(p.owner_id().slot, oid.slot);
    assert!(p.owner_id().generation > oid.generation);
    assert_eq!(good(c.snapshot()).host_epoch_materialized, 256);
    drop(p);
    drop(j);
    fresh2.host_epoch_materialized = 256;
    fresh2.allocator_attempts += 1;
    fresh2.allocator_returns += 1;
    fresh2.accepted_allocations += 1;
    observe(&c, tag(n2.epoch, p2, fresh2));
    assert_eq!(c.policy(), p0);
}

#[test]
fn lifetime_work_payload_and_worker_disk_changed_caps() {
    let l = limits(128, 100, 100, 100, 3);
    let child = limits(128, 100, 100, 100, 1);
    let f0 = facts(1, 1000000, Known(100), Known(3));
    let c = good(create_resource_context_v1(request(l, f0), slots(), &NO));
    let p0 = expected_policy(l, f0, 1000000, Some(100), Some(3));
    let mut b = snap0(c.metadata_quote(), true);
    let j = good(c.open_job(child, &NO));
    good(j.debit_work(90, &NO));
    good(j.debit_payload(90, &NO));
    drop(j);
    b.work_spent = 90;
    b.payload_spent = 90;
    let old = tag(epoch(0, Some(1)), p0, b);
    observe(&c, old);
    let f1 = facts(2, 0, Known(20), Known(0));
    let p1 = expected_policy(l, f1, 0, Some(20), Some(0));
    let mut b1 = b;
    b1.host_epoch_materialized = 0;
    let t1 = tag(epoch(1, Some(2)), p1, b1);
    refresh(&c, f1, old, t1);
    bad(
        c.open_job(child, &NO),
        le(LC::WorkerLimit, D::Workers, L::Observed, 1, 0),
    );
    observe(&c, t1);
    let f2 = facts(3, 0, Known(20), Known(1));
    let p2 = expected_policy(l, f2, 0, Some(20), Some(1));
    let t2 = tag(epoch(2, Some(3)), p2, b1);
    refresh(&c, f2, t1, t2);
    let j = good(c.open_job(child, &NO));
    let before = good(c.snapshot_observation_v1());
    bad(
        j.allocate_zeroed(0, &NO),
        req(
            le(
                LC::HeadroomLimit,
                D::HostAdditionalBytes,
                L::Observed,
                256,
                0,
            ),
            0,
        ),
    );
    bad(
        j.reserve_disk(11, &NO),
        le(LC::DiskLimit, D::DiskAdditionalBytes, L::Observed, 11, 10),
    );
    bad(
        j.debit_work(11, &NO),
        le(LC::WorkLimit, D::WorkCredits, L::Context, 101, 100),
    );
    bad(
        j.debit_payload(11, &NO),
        le(LC::PayloadLimit, D::PayloadBytes, L::Context, 101, 100),
    );
    observe(&c, before);
    good(j.debit_work(10, &NO));
    good(j.debit_payload(10, &NO));
    let d = good(j.reserve_disk(10, &NO));
    drop(d);
    drop(j);
    b1.work_spent = 100;
    b1.payload_spent = 100;
    observe(&c, tag(t2.epoch, p2, b1));
    let f3 = facts(4, 1000, Known(100), Known(1));
    let p3 = expected_policy(l, f3, 1000, Some(100), Some(1));
    let t3 = tag(epoch(3, Some(4)), p3, b1);
    refresh(&c, f3, tag(t2.epoch, p2, b1), t3);
    let j = good(c.open_job(child, &NO));
    let (pin, a) = good(j.allocate_zeroed(0, &NO));
    assert_eq!(a.actual_capacity_bytes, 0);
    drop(pin);
    drop(j);
    b1.host_epoch_materialized = 256;
    b1.allocator_attempts = 1;
    b1.allocator_returns = 1;
    b1.accepted_allocations = 1;
    observe(&c, tag(t3.epoch, p3, b1));
}

#[test]
fn disabled_facts_never_enable_disk_or_workers_and_max_id_terminal() {
    let l = limits(0, 0, 0, 0, 0);
    let f0 = facts(0, 1000000, Unknown, NotApplicable);
    let c = good(create_resource_context_v1(request(l, f0), slots(), &NO));
    let p0 = expected_policy(l, f0, 1000000, None, None);
    let old = tag(epoch(0, Some(0)), p0, snap0(c.metadata_quote(), true));
    observe(&c, old);
    let f1 = facts(7, 40, Known(9000), Known(99));
    let p1 = expected_policy(l, f1, 40, None, None);
    let mut a = old.ledger;
    a.host_epoch_materialized = 0;
    let t1 = tag(epoch(1, Some(7)), p1, a);
    refresh(&c, f1, old, t1);
    assert_eq!(p1.adaptive.unwrap().host.applied_headroom, 40);
    assert_eq!(p1.adaptive.unwrap().host.additional_bytes, 0);
    assert_eq!(p1.effective_workers, 0);
    bad(
        c.open_job(limits(0, 0, 0, 0, 1), &NO),
        le(LC::InvalidRequest, D::Workers, L::Context, 1, 0),
    );
    let f2 = facts(u64::MAX, u64::MAX, Unknown, Unknown);
    let p2 = expected_policy(l, f2, u64::MAX, None, None);
    let t2 = tag(epoch(2, Some(u64::MAX)), p2, a);
    refresh(&c, f2, t1, t2);
    for id in [0, 7, u64::MAX - 1, u64::MAX] {
        let mut f = facts(id, 0, Unknown, Unknown);
        f.address_remaining = Unknown;
        reject_refresh(
            &c,
            f,
            &NO,
            oe(OC::StaleObservation, Some(u64::MAX), Some(id), None),
            t2,
        );
    }
    assert_eq!(c.policy(), p0);
}

#[test]
fn busy_stale_invalid_and_cancellation_precedence_exact() {
    let l = limits(256, 100, 100, 100, 2);
    let f0 = facts(10, 1000000, Known(100), Known(2));
    let c = good(create_resource_context_v1(request(l, f0), slots(), &NO));
    let p0 = expected_policy(l, f0, 1000000, Some(100), Some(2));
    let t0 = tag(epoch(0, Some(10)), p0, snap0(c.metadata_quote(), true));
    observe(&c, t0);
    let mut invalid = facts(9, 0, Unknown, Unknown);
    invalid.address_remaining = Unknown;
    let f_new = facts(11, 2000, Known(100), Known(2));
    let j = good(c.open_job(limits(256, 100, 100, 100, 1), &NO));
    let busy = good(c.snapshot_observation_v1());
    // Idle job alone is busy; cancellation outranks profile, busy and stale.
    reject_refresh(
        &c,
        invalid,
        &YES,
        oe(OC::Cancelled, None, Some(9), None),
        busy,
    );
    reject_refresh(
        &c,
        invalid,
        &NO,
        oe(OC::Busy, Some(10), Some(9), None),
        busy,
    );
    reject_refresh(&c, f_new, &NO, oe(OC::Busy, Some(10), Some(11), None), busy);
    let (p, _) = good(j.allocate_zeroed(1, &NO));
    let disk = good(j.reserve_disk(1, &NO));
    let b2 = good(c.snapshot_observation_v1());
    reject_refresh(&c, f_new, &NO, oe(OC::Busy, Some(10), Some(11), None), b2);
    drop(disk);
    drop(p);
    drop(j);
    let mut end = t0.ledger;
    end.peak_resident_bytes = 1;
    end.work_spent = 1;
    end.host_epoch_materialized += 257;
    end.allocator_attempts = 1;
    end.allocator_returns = 1;
    end.accepted_allocations = 1;
    let te = tag(t0.epoch, p0, end);
    observe(&c, te);
    reject_refresh(
        &c,
        invalid,
        &NO,
        oe(OC::StaleObservation, Some(10), Some(9), None),
        te,
    );
    invalid.observation_id = 10;
    reject_refresh(
        &c,
        invalid,
        &NO,
        oe(OC::StaleObservation, Some(10), Some(10), None),
        te,
    );
    let unk = ResourcePolicyErrorCodeV1::UnknownFact;
    let na = ResourcePolicyErrorCodeV1::RequiredFactNotApplicable;
    let err_cases = [
        (
            EnvironmentFactsV1 {
                observation_id: 11,
                address_remaining: Unknown,
                ..f_new
            },
            unk,
            Some(ResourceFactKindV1::AddressRemaining),
        ),
        (
            EnvironmentFactsV1 {
                observation_id: 11,
                process_group_remaining: Unknown,
                ..f_new
            },
            unk,
            Some(ResourceFactKindV1::ProcessGroupRemaining),
        ),
        (
            EnvironmentFactsV1 {
                observation_id: 11,
                commit_remaining: Unknown,
                ..f_new
            },
            unk,
            Some(ResourceFactKindV1::CommitRemaining),
        ),
        (
            EnvironmentFactsV1 {
                observation_id: 11,
                physical_available: Unknown,
                ..f_new
            },
            unk,
            Some(ResourceFactKindV1::PhysicalAvailable),
        ),
        (
            EnvironmentFactsV1 {
                observation_id: 11,
                address_remaining: NotApplicable,
                process_group_remaining: NotApplicable,
                commit_remaining: NotApplicable,
                physical_available: NotApplicable,
                ..f_new
            },
            ResourcePolicyErrorCodeV1::NoApplicableHostFact,
            None,
        ),
        (
            EnvironmentFactsV1 {
                observation_id: 11,
                disk_available: Unknown,
                workers_available: NotApplicable,
                ..f_new
            },
            unk,
            Some(ResourceFactKindV1::DiskAvailable),
        ),
        (
            EnvironmentFactsV1 {
                observation_id: 11,
                disk_available: NotApplicable,
                ..f_new
            },
            na,
            Some(ResourceFactKindV1::DiskAvailable),
        ),
        (
            EnvironmentFactsV1 {
                observation_id: 11,
                workers_available: Unknown,
                ..f_new
            },
            unk,
            Some(ResourceFactKindV1::WorkersAvailable),
        ),
        (
            EnvironmentFactsV1 {
                observation_id: 11,
                workers_available: NotApplicable,
                ..f_new
            },
            na,
            Some(ResourceFactKindV1::WorkersAvailable),
        ),
    ];
    for (f, code, fact) in err_cases {
        reject_refresh(
            &c,
            f,
            &NO,
            oe(
                OC::Policy,
                Some(10),
                Some(11),
                Some(ResourcePolicyErrorV1 { code, fact }),
            ),
            te,
        );
    }
    reject_refresh(&c, f_new, &YES, oe(OC::Cancelled, None, Some(11), None), te);
    end.host_epoch_materialized = 0;
    let p1 = expected_policy(l, f_new, 2000, Some(100), Some(2));
    refresh(&c, f_new, te, tag(epoch(1, Some(11)), p1, end));
    assert_eq!(c.policy(), p0);
}

#[test]
fn leaked_guard_is_not_pressure_recovery() {
    let l = limits(128, 100, 100, 100, 2);
    let f0 = facts(30, 1000000, Known(100), Known(2));
    let c = good(create_resource_context_v1(request(l, f0), slots(), &NO));
    let j = good(c.open_job(limits(128, 100, 100, 100, 1), &NO));
    let d = good(j.reserve_disk(3, &NO));
    std::mem::forget(d);
    drop(j);
    let tagged = good(c.snapshot_observation_v1());
    assert_eq!(tagged.epoch, epoch(0, Some(30)));
    assert_eq!(
        tagged.policy,
        expected_policy(l, f0, 1000000, Some(100), Some(2))
    );
    assert_eq!(tagged.ledger.health, ResourceLedgerHealthV1::LeakedGuard);
    assert_eq!(tagged.ledger.leaked_jobs, 1);
    assert_eq!(tagged.ledger.disk_reserved, 3);
    let f1 = facts(31, 1000000, Known(100), Known(2));
    reject_refresh(
        &c,
        f1,
        &NO,
        oe(OC::Unavailable, None, Some(31), None),
        tagged,
    );
    reject_refresh(
        &c,
        f1,
        &YES,
        oe(OC::Cancelled, None, Some(31), None),
        tagged,
    );
}
