//! Independent public-API sequence oracle. Actual capacity is observed from admitted receipt,
//! and not presumed equal to requested length. No private hooks or fabricated owner keys.
use super::super::{
    EnvironmentFactsV1, ResourceFactKindV1, ResourceFactV1, ResourceLimitsV1,
    ResourcePolicyErrorCodeV1, ResourcePolicyErrorV1, ResourceRequestV1,
};
use super::*;
use ResourceLedgerCodeV1 as Code;
use ResourceLedgerDimensionV1 as Dim;
use ResourceLedgerLayerV1 as Layer;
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
fn slots(j: u32, o: u32, r: u32, p: u32) -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: j,
        owners: o,
        reservations: r,
        pins: p,
        metadata_bytes: u64::MAX,
    }
}
fn plain(code: Code) -> ResourceLedgerErrorV1 {
    ResourceLedgerErrorV1 {
        code,
        dimension: None,
        layer: None,
        need: None,
        cap: None,
        requested_capacity: None,
        actual_capacity: None,
        policy_error: None,
    }
}
fn bound(code: Code, dim: Dim, layer: Layer, need: u128, cap: u128) -> ResourceLedgerErrorV1 {
    ResourceLedgerErrorV1 {
        dimension: Some(dim),
        layer: Some(layer),
        need: Some(need),
        cap: Some(cap),
        ..plain(code)
    }
}
fn request_error(e: ResourceLedgerErrorV1, n: u64) -> ResourceLedgerErrorV1 {
    ResourceLedgerErrorV1 {
        requested_capacity: Some(n),
        ..e
    }
}
fn bad<T>(got: Result<T, ResourceLedgerErrorV1>, want: ResourceLedgerErrorV1) {
    match got {
        Err(e) => assert_eq!(e, want),
        Ok(_) => panic!("unexpected success"),
    }
}
fn ok<T>(got: Result<T, ResourceLedgerErrorV1>) -> T {
    got.unwrap()
}
fn make(l: ResourceLimitsV1, s: LedgerSlotsV1) -> ResourceContextV1 {
    ok(create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        s,
        &NO,
    ))
}
fn model_context(meta: u64, materialized: u64) -> ResourceContextSnapshotV1 {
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
        metadata_bytes: meta,
        host_epoch_unmaterialized: 0,
        host_epoch_materialized: materialized,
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
fn model_job() -> ResourceJobSnapshotV1 {
    ResourceJobSnapshotV1 {
        pinned_bytes: 0,
        pending_bytes: 0,
        peak_resident_bytes: 0,
        work_spent: 0,
        payload_spent: 0,
        disk_reserved: 0,
        workers_held: 1,
        distinct_pins: 0,
        live_reservations: 0,
    }
}
fn assert_state(c: &ResourceContextV1, e: &ResourceContextSnapshotV1) {
    assert_eq!(ok(c.snapshot()), *e)
}
fn assert_job(j: &JobBudgetV1, e: &ResourceJobSnapshotV1) {
    assert_eq!(ok(j.snapshot()), *e)
}
fn opened(c: &mut ResourceContextSnapshotV1, k: u32) {
    c.active_jobs += 1;
    c.live_job_slots += 1;
    c.workers_held += k;
}
fn closed(c: &mut ResourceContextSnapshotV1, k: u32) {
    c.active_jobs -= 1;
    c.live_job_slots -= 1;
    c.workers_held -= k;
}
fn allocated(
    c: &mut ResourceContextSnapshotV1,
    j: &mut ResourceJobSnapshotV1,
    n: u64,
    a: u64,
    adaptive: bool,
) {
    c.committed_bytes += a;
    c.peak_resident_bytes = c.peak_resident_bytes.max(c.committed_bytes);
    c.live_owners += 1;
    c.live_pin_slots += 1;
    c.work_spent += u128::from(n);
    c.allocator_attempts += 1;
    c.allocator_returns += 1;
    c.accepted_allocations += 1;
    if adaptive {
        c.host_epoch_materialized += a + 256;
    }
    j.pinned_bytes += a;
    j.peak_resident_bytes = j.peak_resident_bytes.max(j.pinned_bytes);
    j.distinct_pins += 1;
    j.work_spent += u128::from(n);
}
fn released_owner(c: &mut ResourceContextSnapshotV1, a: u64) {
    c.live_owners -= 1;
    c.committed_bytes -= a;
}
fn pinned(c: &mut ResourceContextSnapshotV1, j: &mut ResourceJobSnapshotV1, a: u64) {
    c.live_pin_slots += 1;
    j.distinct_pins += 1;
    j.pinned_bytes += a;
    j.peak_resident_bytes = j.peak_resident_bytes.max(j.pinned_bytes);
}
fn unpinned(c: &mut ResourceContextSnapshotV1, j: &mut ResourceJobSnapshotV1, a: u64) {
    c.live_pin_slots -= 1;
    j.distinct_pins -= 1;
    j.pinned_bytes -= a;
}
fn disk_add(c: &mut ResourceContextSnapshotV1, j: &mut ResourceJobSnapshotV1, b: u64) {
    c.disk_reserved += b;
    c.live_reservations += 1;
    j.disk_reserved += b;
    j.live_reservations += 1;
}
fn disk_drop(c: &mut ResourceContextSnapshotV1, j: &mut ResourceJobSnapshotV1, b: u64) {
    c.disk_reserved -= b;
    c.live_reservations -= 1;
    j.disk_reserved -= b;
    j.live_reservations -= 1;
}
fn admitted<'j>(j: &'j JobBudgetV1, n: u64, id: ResourceOwnerIdV1) -> (PinnedBytesV1<'j>, u64) {
    let (p, r) = ok(j.allocate_zeroed(n, &NO));
    let a = r.actual_capacity_bytes;
    assert!(a >= n);
    assert_eq!(r.owner, id);
    assert_eq!(p.owner_id(), id);
    assert_eq!(r.requested_bytes, n);
    assert_eq!(r.initialized_bytes, n);
    assert_eq!(r.work_credits, u128::from(n));
    assert_eq!(p.capacity_bytes(), a);
    assert_eq!(p.as_slice().len() as u64, n);
    assert!(p.as_slice().iter().all(|&v| v == 0));
    (p, a)
}
fn id(slot: u32, generation: u64) -> ResourceOwnerIdV1 {
    ResourceOwnerIdV1 { slot, generation }
}
fn adaptive(
    l: ResourceLimitsV1,
    host: u64,
    disk: ResourceFactV1<u64>,
    wk: ResourceFactV1<u32>,
) -> ResourceRequestV1 {
    ResourceRequestV1::AdaptiveLocalV1 {
        ceilings: l,
        host_headroom: 7,
        disk_headroom: 3,
        facts: EnvironmentFactsV1 {
            observation_id: u64::MAX,
            address_remaining: ResourceFactV1::Known(host),
            process_group_remaining: ResourceFactV1::NotApplicable,
            commit_remaining: ResourceFactV1::Known(host),
            physical_available: ResourceFactV1::NotApplicable,
            disk_available: disk,
            workers_available: wk,
        },
    }
}

#[test]
fn public_ledger_quote_and_policy_precedence() {
    let l = limits(0, 0, 0, 0, 0);
    let req = ResourceRequestV1::ExplicitV1(l);
    let q0 = ok(quote_resource_context_v1(req, slots(0, 0, 0, 0)));
    assert_eq!(q0.metadata.shell_bytes, SHELL_BYTES);
    assert_eq!(q0.metadata.table_bytes, 0);
    assert_eq!(q0.metadata.owner_shell_bytes, 0);
    assert_eq!(q0.metadata.metadata_bytes, SHELL_BYTES);
    let q1 = ok(quote_resource_context_v1(req, slots(1, 1, 1, 1)));
    let q2 = ok(quote_resource_context_v1(req, slots(2, 3, 4, 5)));
    let a = [
        q1.metadata.jobs_bytes,
        q1.metadata.owners_bytes,
        q1.metadata.reservations_bytes,
        q1.metadata.pins_bytes,
    ];
    assert!(a.iter().all(|&n| n > 0));
    assert_eq!(
        [
            q2.metadata.jobs_bytes,
            q2.metadata.owners_bytes,
            q2.metadata.reservations_bytes,
            q2.metadata.pins_bytes
        ],
        [2 * a[0], 3 * a[1], 4 * a[2], 5 * a[3]]
    );
    for q in [q1, q2] {
        let m = q.metadata;
        assert_eq!(
            m.table_bytes,
            m.jobs_bytes + m.owners_bytes + m.reservations_bytes + m.pins_bytes
        );
        assert_eq!(m.owner_shell_bytes, u64::from(q.slots.owners) * 256);
        assert_eq!(
            m.metadata_bytes,
            m.table_bytes + SHELL_BYTES + m.owner_shell_bytes
        );
        assert_eq!(q.policy.project_limits, l);
    }
    let s = LedgerSlotsV1 {
        metadata_bytes: q2.metadata.metadata_bytes - 1,
        ..q2.slots
    };
    bad(
        quote_resource_context_v1(req, s),
        bound(
            Code::MetadataLimit,
            Dim::MetadataBytes,
            Layer::Metadata,
            u128::from(q2.metadata.metadata_bytes),
            u128::from(s.metadata_bytes),
        ),
    );
    bad(
        create_resource_context_v1(req, s, &YES),
        plain(Code::Cancelled),
    );
    bad(
        create_resource_context_v1(req, s, &NO),
        bound(
            Code::MetadataLimit,
            Dim::MetadataBytes,
            Layer::Metadata,
            u128::from(q2.metadata.metadata_bytes),
            u128::from(s.metadata_bytes),
        ),
    );
    let s = LedgerSlotsV1 {
        metadata_bytes: q2.metadata.metadata_bytes,
        ..q2.slots
    };
    let c = ok(create_resource_context_v1(req, s, &NO));
    assert_eq!(c.metadata_quote(), q2.metadata);
    assert_eq!(c.policy(), q2.policy);
    assert_state(&c, &model_context(q2.metadata.metadata_bytes, 0));
    bad(
        c.open_job(l, &NO),
        bound(Code::InvalidRequest, Dim::Workers, Layer::Job, 1, 0),
    );
    let mut adaptive_req = adaptive(l, 100, ResourceFactV1::Unknown, ResourceFactV1::Unknown);
    if let ResourceRequestV1::AdaptiveLocalV1 { facts, .. } = &mut adaptive_req {
        facts.address_remaining = ResourceFactV1::Unknown;
    }
    let er = ResourceLedgerErrorV1 {
        policy_error: Some(ResourcePolicyErrorV1 {
            code: ResourcePolicyErrorCodeV1::UnknownFact,
            fact: Some(ResourceFactKindV1::AddressRemaining),
        }),
        ..plain(Code::Policy)
    };
    bad(
        quote_resource_context_v1(adaptive_req, slots(0, 0, 0, 0)),
        er,
    );
    bad(
        create_resource_context_v1(adaptive_req, slots(0, 0, 0, 0), &NO),
        er,
    );
}

#[test]
fn public_ledger_alias_owner_and_local_global_pins() {
    let l = limits(1 << 20, 1 << 20, 200, 200, 2);
    let c = make(l, slots(2, 2, 2, 2));
    let cc = c.clone();
    let mut cm = model_context(c.metadata_quote().metadata_bytes, 0);
    let child = limits(l.resident_bytes, l.work_credits, 100, 100, 1);
    let j1 = ok(c.open_job(child, &NO));
    opened(&mut cm, 1);
    let mut m1 = model_job();
    let j2 = ok(cc.open_job(child, &NO));
    opened(&mut cm, 1);
    let mut m2 = model_job();
    assert_state(&c, &cm);
    let (p, a) = admitted(&j1, 257, id(0, 1));
    allocated(&mut cm, &mut m1, 257, a, false);
    let owner = p.share();
    let alias = owner.clone();
    assert!(owner.same_owner(&alias));
    assert_eq!(owner.capacity_bytes(), a);
    assert_eq!(owner.len(), 257);
    assert_eq!(owner.owner_id(), id(0, 1));
    let pdup = ok(j1.pin(&alias, &NO));
    assert_eq!(pdup.as_slice().as_ptr(), p.as_slice().as_ptr());
    assert_job(&j1, &m1);
    assert_state(&c, &cm);
    let p2 = ok(j2.pin(&owner, &NO));
    pinned(&mut cm, &mut m2, a);
    assert_eq!(p2.as_slice().as_ptr(), p.as_slice().as_ptr());
    assert_job(&j2, &m2);
    assert_state(&c, &cm);
    bad(
        j2.allocate_zeroed(0, &NO),
        request_error(
            bound(Code::MetadataLimit, Dim::PinSlots, Layer::Metadata, 3, 2),
            0,
        ),
    );
    drop(pdup);
    assert_job(&j1, &m1);
    drop(p);
    unpinned(&mut cm, &mut m1, a);
    assert_job(&j1, &m1);
    drop(j1);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
    drop(c); // owner and outstanding pin stay valid through other context clone.
    drop(p2);
    unpinned(&mut cm, &mut m2, a);
    drop(alias);
    assert_state(&cc, &cm);
    drop(owner);
    released_owner(&mut cm, a);
    assert_state(&cc, &cm);
    let (q, b) = admitted(&j2, 0, id(0, 2));
    allocated(&mut cm, &mut m2, 0, b, false);
    assert_eq!(b, 0);
    let z1 = q.share();
    let (q2, b2) = admitted(&j2, 0, id(1, 1));
    allocated(&mut cm, &mut m2, 0, b2, false);
    assert_eq!(b2, 0);
    let z2 = q2.share();
    assert!(!z1.same_owner(&z2));
    drop(q2);
    unpinned(&mut cm, &mut m2, b2);
    drop(z2);
    released_owner(&mut cm, b2);
    drop(q);
    unpinned(&mut cm, &mut m2, b);
    drop(z1);
    released_owner(&mut cm, b);
    assert_job(&j2, &m2);
    drop(j2);
    closed(&mut cm, 1);
    assert_state(&cc, &cm);
}

#[test]
fn public_ledger_exact_limit_order_and_cumulative_totals() {
    let l = limits(100, 100, 100, 100, 2);
    let c = make(l, slots(2, 2, 1, 2));
    let mut cm = model_context(c.metadata_quote().metadata_bytes, 0);
    let bad_child = limits(101, 101, 101, 101, 3);
    bad(
        c.open_job(bad_child, &NO),
        bound(
            Code::InvalidRequest,
            Dim::ResidentBytes,
            Layer::Context,
            101,
            100,
        ),
    );
    bad(
        c.open_job(limits(101, 101, 101, 101, 0), &NO),
        bound(Code::InvalidRequest, Dim::Workers, Layer::Job, 1, 0),
    );
    for (req, dim, need, cap) in [
        (limits(100, 101, 101, 101, 3), Dim::WorkCredits, 101, 100),
        (limits(100, 100, 101, 101, 3), Dim::PayloadBytes, 101, 100),
        (limits(100, 100, 100, 101, 3), Dim::DiskBytes, 101, 100),
        (limits(100, 100, 100, 100, 3), Dim::Workers, 3, 2),
    ] {
        bad(
            c.open_job(req, &NO),
            bound(Code::InvalidRequest, dim, Layer::Context, need, cap),
        );
    }
    bad(c.open_job(bad_child, &YES), plain(Code::Cancelled));
    let child = limits(60, 60, 60, 60, 1);
    let j1 = ok(c.open_job(child, &NO));
    opened(&mut cm, 1);
    let mut m1 = model_job();
    let j2 = ok(c.open_job(child, &NO));
    opened(&mut cm, 1);
    let mut m2 = model_job();
    bad(
        c.open_job(child, &NO),
        bound(Code::MetadataLimit, Dim::JobSlots, Layer::Metadata, 3, 2),
    );
    bad(
        j1.allocate_zeroed(u64::MAX, &YES),
        request_error(plain(Code::Cancelled), u64::MAX),
    );
    if u128::from(u64::MAX) > (isize::MAX as u128) {
        let e = ResourceLedgerErrorV1 {
            dimension: Some(Dim::ResidentBytes),
            need: Some(u128::from(u64::MAX)),
            cap: Some(isize::MAX as u128),
            ..plain(Code::Representation)
        };
        bad(
            j1.allocate_zeroed(u64::MAX, &NO),
            request_error(e, u64::MAX),
        );
    }
    bad(
        j1.allocate_zeroed(101, &NO),
        request_error(
            bound(
                Code::ResidentLimit,
                Dim::ResidentBytes,
                Layer::Context,
                101,
                100,
            ),
            101,
        ),
    );
    bad(
        j1.allocate_zeroed(61, &NO),
        request_error(
            bound(Code::ResidentLimit, Dim::ResidentBytes, Layer::Job, 61, 60),
            61,
        ),
    );
    ok(j1.debit_work(60, &NO));
    cm.work_spent += 60;
    m1.work_spent += 60;
    bad(
        j1.allocate_zeroed(1, &NO),
        request_error(
            bound(Code::WorkLimit, Dim::WorkCredits, Layer::Job, 61, 60),
            1,
        ),
    );
    bad(
        j1.debit_work(41, &NO),
        bound(Code::WorkLimit, Dim::WorkCredits, Layer::Context, 101, 100),
    );
    bad(
        j2.allocate_zeroed(41, &NO),
        request_error(
            bound(Code::WorkLimit, Dim::WorkCredits, Layer::Context, 101, 100),
            41,
        ),
    );
    ok(j2.debit_work(40, &NO));
    cm.work_spent += 40;
    m2.work_spent += 40;
    bad(
        j2.debit_work(1, &NO),
        bound(Code::WorkLimit, Dim::WorkCredits, Layer::Context, 101, 100),
    );
    ok(j1.debit_payload(60, &NO));
    cm.payload_spent += 60;
    m1.payload_spent += 60;
    bad(
        j1.debit_payload(1, &NO),
        bound(Code::PayloadLimit, Dim::PayloadBytes, Layer::Job, 61, 60),
    );
    bad(
        j2.debit_payload(41, &NO),
        bound(
            Code::PayloadLimit,
            Dim::PayloadBytes,
            Layer::Context,
            101,
            100,
        ),
    );
    ok(j2.debit_payload(40, &NO));
    cm.payload_spent += 40;
    m2.payload_spent += 40;
    bad(j2.debit_payload(1, &YES), plain(Code::Cancelled));
    bad(
        j1.reserve_disk(101, &NO),
        bound(Code::DiskLimit, Dim::DiskBytes, Layer::Context, 101, 100),
    );
    bad(
        j1.reserve_disk(61, &NO),
        bound(Code::DiskLimit, Dim::DiskBytes, Layer::Job, 61, 60),
    );
    let d = ok(j1.reserve_disk(60, &NO));
    disk_add(&mut cm, &mut m1, 60);
    assert_eq!(d.bytes(), 60);
    bad(
        j2.reserve_disk(41, &NO),
        bound(
            Code::MetadataLimit,
            Dim::ReservationSlots,
            Layer::Metadata,
            2,
            1,
        ),
    );
    bad(
        j2.allocate_zeroed(0, &NO),
        request_error(
            bound(
                Code::MetadataLimit,
                Dim::ReservationSlots,
                Layer::Metadata,
                2,
                1,
            ),
            0,
        ),
    );
    assert_job(&j1, &m1);
    assert_job(&j2, &m2);
    assert_state(&c, &cm);
    drop(d);
    disk_drop(&mut cm, &mut m1, 60);
    let d = ok(j2.reserve_disk(0, &NO));
    disk_add(&mut cm, &mut m2, 0);
    assert_eq!(d.bytes(), 0);
    drop(d);
    disk_drop(&mut cm, &mut m2, 0);
    assert_state(&c, &cm);
    drop(j1);
    closed(&mut cm, 1);
    drop(j2);
    closed(&mut cm, 1);
    let j = ok(c.open_job(child, &NO));
    opened(&mut cm, 1);
    assert_job(&j, &model_job());
    bad(
        j.debit_work(1, &NO),
        bound(Code::WorkLimit, Dim::WorkCredits, Layer::Context, 101, 100),
    );
    bad(
        j.debit_payload(1, &NO),
        bound(
            Code::PayloadLimit,
            Dim::PayloadBytes,
            Layer::Context,
            101,
            100,
        ),
    );
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}

#[test]
fn public_ledger_wide_max_and_foreign_identity() {
    let l = limits(u64::MAX, u128::MAX, u64::MAX, u64::MAX, u32::MAX);
    let c = make(l, slots(2, 1, 2, 2));
    let child = limits(u64::MAX, u128::MAX, u64::MAX, u64::MAX, u32::MAX);
    let mut cm = model_context(c.metadata_quote().metadata_bytes, 0);
    let j = ok(c.open_job(child, &NO));
    opened(&mut cm, u32::MAX);
    let mut jm = ResourceJobSnapshotV1 {
        workers_held: u32::MAX,
        ..model_job()
    };
    bad(
        c.open_job(limits(0, 0, 0, 0, 1), &NO),
        bound(
            Code::WorkerLimit,
            Dim::Workers,
            Layer::Context,
            u128::from(u32::MAX) + 1,
            u128::from(u32::MAX),
        ),
    );
    ok(j.debit_work(u128::MAX, &NO));
    cm.work_spent = u128::MAX;
    jm.work_spent = u128::MAX;
    let overflow = ResourceLedgerErrorV1 {
        dimension: Some(Dim::WorkCredits),
        layer: Some(Layer::Context),
        ..plain(Code::Overflow)
    };
    bad(j.debit_work(1, &NO), overflow);
    ok(j.debit_work(0, &NO));
    ok(j.debit_payload(u64::MAX, &NO));
    cm.payload_spent = u64::MAX;
    jm.payload_spent = u64::MAX;
    bad(
        j.debit_payload(1, &NO),
        bound(
            Code::PayloadLimit,
            Dim::PayloadBytes,
            Layer::Context,
            u128::from(u64::MAX) + 1,
            u128::from(u64::MAX),
        ),
    );
    let d = ok(j.reserve_disk(u64::MAX, &NO));
    disk_add(&mut cm, &mut jm, u64::MAX);
    bad(
        j.reserve_disk(1, &NO),
        bound(
            Code::DiskLimit,
            Dim::DiskBytes,
            Layer::Context,
            u128::from(u64::MAX) + 1,
            u128::from(u64::MAX),
        ),
    );
    drop(d);
    disk_drop(&mut cm, &mut jm, u64::MAX);
    let (p, a) = admitted(&j, 0, id(0, 1));
    allocated(&mut cm, &mut jm, 0, a, false);
    let owner = p.share();
    let c2 = make(l, slots(1, 0, 0, 0));
    let j2 = ok(c2.open_job(limits(0, 0, 0, 0, 1), &NO));
    bad(j2.pin(&owner, &YES), plain(Code::Cancelled));
    bad(j2.pin(&owner, &NO), plain(Code::ForeignOwner));
    bad(
        j.allocate_zeroed(0, &NO),
        request_error(
            bound(Code::MetadataLimit, Dim::OwnerSlots, Layer::Metadata, 2, 1),
            0,
        ),
    );
    drop(p);
    unpinned(&mut cm, &mut jm, a);
    drop(owner);
    released_owner(&mut cm, a);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, u32::MAX);
    assert_state(&c, &cm);
}

#[test]
fn public_ledger_adaptive_observation_separate_from_project() {
    let l = limits(8192, 8192, 0, 10, 2);
    let s = slots(2, 2, 2, 2);
    let meta = ok(quote_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        s,
    ))
    .metadata
    .metadata_bytes;
    let req = adaptive(
        l,
        meta + 7 + 4096,
        ResourceFactV1::Known(9),
        ResourceFactV1::Known(1),
    );
    let too_short = adaptive(
        l,
        meta + 6,
        ResourceFactV1::Known(9),
        ResourceFactV1::Known(1),
    );
    bad(
        quote_resource_context_v1(too_short, s),
        bound(
            Code::HeadroomLimit,
            Dim::HostAdditionalBytes,
            Layer::Observed,
            u128::from(meta),
            u128::from(meta - 1),
        ),
    );
    let c = ok(create_resource_context_v1(req, s, &NO));
    let mut cm = model_context(meta, meta - 256 * u64::from(s.owners));
    let child = limits(8192, 8192, 0, 10, 1);
    let j = ok(c.open_job(child, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    bad(
        c.open_job(child, &NO),
        bound(Code::WorkerLimit, Dim::Workers, Layer::Observed, 2, 1),
    );
    bad(
        j.reserve_disk(7, &NO),
        bound(
            Code::DiskLimit,
            Dim::DiskAdditionalBytes,
            Layer::Observed,
            7,
            6,
        ),
    );
    let d = ok(j.reserve_disk(6, &NO));
    disk_add(&mut cm, &mut jm, 6);
    drop(d);
    disk_drop(&mut cm, &mut jm, 6);
    let (p, a) = admitted(&j, 257, id(0, 1));
    allocated(&mut cm, &mut jm, 257, a, true);
    assert_state(&c, &cm);
    drop(p);
    unpinned(&mut cm, &mut jm, a);
    released_owner(&mut cm, a);
    // No fresh observation or refund of accepted materialization on owner drop.
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    let observed_cap = meta + 4096;
    let remaining = observed_cap - cm.host_epoch_materialized;
    let fail = if remaining >= 256 {
        remaining - 256 + 1
    } else {
        0
    };
    let need = cm.host_epoch_materialized + 256 + fail;
    bad(
        j.allocate_zeroed(fail, &NO),
        request_error(
            bound(
                Code::HeadroomLimit,
                Dim::HostAdditionalBytes,
                Layer::Observed,
                u128::from(need),
                u128::from(observed_cap),
            ),
            fail,
        ),
    );
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
    // Full quote preflight is conservative, but only fixed table/shell bytes
    // materialize initially. Two zero-byte owners reusing the same slot
    // consume two owner shell charges, and neither is refunded on Drop.
    let c3 = ok(create_resource_context_v1(
        adaptive(
            l,
            meta + 7,
            ResourceFactV1::Known(9),
            ResourceFactV1::Known(1),
        ),
        s,
        &NO,
    ));
    let mut m3 = model_context(meta, meta - 256 * u64::from(s.owners));
    assert_state(&c3, &m3);
    let j3 = ok(c3.open_job(child, &NO));
    opened(&mut m3, 1);
    let mut jm3 = model_job();
    for generation in [1, 2] {
        let (p, actual) = admitted(&j3, 0, id(0, generation));
        assert_eq!(actual, 0);
        allocated(&mut m3, &mut jm3, 0, actual, true);
        assert_state(&c3, &m3);
        drop(p);
        unpinned(&mut m3, &mut jm3, actual);
        released_owner(&mut m3, actual);
        assert_state(&c3, &m3);
        assert_job(&j3, &jm3);
    }
    bad(
        j3.allocate_zeroed(0, &NO),
        request_error(
            bound(
                Code::HeadroomLimit,
                Dim::HostAdditionalBytes,
                Layer::Observed,
                u128::from(meta) + 256,
                u128::from(meta),
            ),
            0,
        ),
    );
    assert_state(&c3, &m3);
    drop(j3);
    closed(&mut m3, 1);
    assert_state(&c3, &m3);
    let disabled = limits(1, 1, 1, 0, 0);
    let c2 = ok(create_resource_context_v1(
        adaptive(
            disabled,
            meta + 7,
            ResourceFactV1::Unknown,
            ResourceFactV1::NotApplicable,
        ),
        s,
        &NO,
    ));
    assert_state(&c2, &model_context(meta, meta - 256 * u64::from(s.owners)));
    bad(
        c2.open_job(disabled, &NO),
        bound(Code::InvalidRequest, Dim::Workers, Layer::Job, 1, 0),
    );
}

#[test]
fn public_ledger_forget_retains_charge_and_diagnoses_leaked_job() {
    // Logical disk guard, no actual allocation leaked; deliberately retain three logical disk bytes.
    let l = limits(8, 8, 8, 8, 2);
    let c = make(l, slots(2, 1, 2, 1));
    let mut cm = model_context(c.metadata_quote().metadata_bytes, 0);
    let child = limits(8, 8, 8, 8, 1);
    let j = ok(c.open_job(child, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let peer = ok(c.open_job(child, &NO));
    opened(&mut cm, 1);
    let mut pm = model_job();
    let (p, a) = admitted(&peer, 0, id(0, 1));
    allocated(&mut cm, &mut pm, 0, a, false);
    let d = ok(j.reserve_disk(3, &NO));
    disk_add(&mut cm, &mut jm, 3);
    std::mem::forget(d);
    drop(j);
    cm.active_jobs -= 1;
    cm.leaked_jobs += 1;
    cm.health = ResourceLedgerHealthV1::LeakedGuard;
    assert_state(&c, &cm);
    assert_job(&peer, &pm);
    bad(peer.debit_work(0, &NO), plain(Code::Unavailable));
    bad(
        peer.allocate_zeroed(0, &YES),
        request_error(plain(Code::Cancelled), 0),
    );
    bad(c.open_job(child, &NO), plain(Code::Unavailable));
    drop(p);
    unpinned(&mut cm, &mut pm, a);
    released_owner(&mut cm, a);
    assert_job(&peer, &pm);
    drop(peer);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}

#[test]
fn public_ledger_slot_caps_and_large_byte_carrier() {
    let l = limits(4 << 20, 2 << 20, 0, 0, 2);
    for (s, dim, cap) in [
        (slots(1, 1, 0, 1), Dim::ReservationSlots, 0),
        (slots(1, 0, 1, 1), Dim::OwnerSlots, 0),
        (slots(1, 1, 1, 0), Dim::PinSlots, 0),
    ] {
        let c = make(l, s);
        let j = ok(c.open_job(limits(l.resident_bytes, l.work_credits, 0, 0, 1), &NO));
        let mut cm = model_context(c.metadata_quote().metadata_bytes, 0);
        opened(&mut cm, 1);
        bad(
            j.allocate_zeroed(0, &NO),
            request_error(bound(Code::MetadataLimit, dim, Layer::Metadata, 1, cap), 0),
        );
        assert_state(&c, &cm);
        assert_job(&j, &model_job());
    }
    let c = make(l, slots(0, 1, 1, 1));
    bad(
        c.open_job(limits(0, 0, 0, 0, 1), &NO),
        bound(Code::MetadataLimit, Dim::JobSlots, Layer::Metadata, 1, 0),
    );
    let c = make(l, slots(2, 2, 2, 2));
    let mut cm = model_context(c.metadata_quote().metadata_bytes, 0);
    let j = ok(c.open_job(limits(l.resident_bytes, l.work_credits, 0, 0, 1), &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let (p, a) = admitted(&j, 1 << 20, id(0, 1));
    allocated(&mut cm, &mut jm, 1 << 20, a, false);
    let owner = p.share();
    let small = ok(c.open_job(limits(a - 1, 0, 0, 0, 1), &NO));
    opened(&mut cm, 1);
    bad(
        small.pin(&owner, &NO),
        bound(
            Code::ResidentLimit,
            Dim::ResidentBytes,
            Layer::Job,
            u128::from(a),
            u128::from(a - 1),
        ),
    );
    assert_job(&small, &model_job());
    bad(
        j.allocate_zeroed(l.resident_bytes - a + 1, &NO),
        request_error(
            bound(
                Code::ResidentLimit,
                Dim::ResidentBytes,
                Layer::Context,
                u128::from(l.resident_bytes) + 1,
                u128::from(l.resident_bytes),
            ),
            l.resident_bytes - a + 1,
        ),
    );
    bad(
        j.reserve_disk(1, &NO),
        bound(Code::DiskLimit, Dim::DiskBytes, Layer::Context, 1, 0),
    );
    let d = ok(j.reserve_disk(0, &NO));
    disk_add(&mut cm, &mut jm, 0);
    drop(d);
    disk_drop(&mut cm, &mut jm, 0);
    let d = ok(j.reserve_disk(0, &NO));
    disk_add(&mut cm, &mut jm, 0);
    drop(d);
    disk_drop(&mut cm, &mut jm, 0);
    assert_state(&c, &cm);
    drop(small);
    closed(&mut cm, 1);
    drop(p);
    unpinned(&mut cm, &mut jm, a);
    drop(owner);
    released_owner(&mut cm, a);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
