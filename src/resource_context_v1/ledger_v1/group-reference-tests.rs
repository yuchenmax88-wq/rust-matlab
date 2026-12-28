//! Independent public-API sequence oracle. Actual capacity is observed from admitted receipt,
//! and not presumed equal to requested length. No private hooks or fabricated owner keys.
use super::super::super::{
    EnvironmentFactsV1, ResourceFactV1, ResourceLimitsV1, ResourceRequestV1,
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
    work: u128,
    a: u64,
    adaptive: bool,
) {
    c.committed_bytes += a;
    c.peak_resident_bytes = c.peak_resident_bytes.max(c.committed_bytes);
    c.live_owners += 1;
    c.live_pin_slots += 1;
    c.work_spent += work;
    c.allocator_attempts += 1;
    c.allocator_returns += 1;
    c.accepted_allocations += 1;
    if adaptive {
        c.host_epoch_materialized += a + 256;
    }
    j.pinned_bytes += a;
    j.peak_resident_bytes = j.peak_resident_bytes.max(j.pinned_bytes);
    j.distinct_pins += 1;
    j.work_spent += work;
}
fn released_owner(c: &mut ResourceContextSnapshotV1, a: u64) {
    c.live_owners -= 1;
    c.committed_bytes -= a;
}
fn unpinned(c: &mut ResourceContextSnapshotV1, j: &mut ResourceJobSnapshotV1, a: u64) {
    c.live_pin_slots -= 1;
    j.distinct_pins -= 1;
    j.pinned_bytes -= a;
}
fn lens(s: u64, i: u64, f: u64) -> GroupLengthsV1 {
    GroupLengthsV1 {
        scratch_u32: s,
        final_u64: i,
        final_f64: f,
    }
}
fn bytes(l: GroupLengthsV1) -> u128 {
    4 * u128::from(l.scratch_u32) + 8 * u128::from(l.final_u64) + 8 * u128::from(l.final_f64)
}
fn work(l: GroupLengthsV1) -> u128 {
    u128::from(l.scratch_u32) + u128::from(l.final_u64) + u128::from(l.final_f64)
}
fn id(slot: u32, generation: u64) -> ResourceOwnerIdV1 {
    ResourceOwnerIdV1 { slot, generation }
}
fn group_error(
    l: GroupLengthsV1,
    phase: GroupPhaseV1,
    role: Option<GroupRoleV1>,
    role_bytes: Option<u128>,
    e: ResourceLedgerErrorV1,
) -> GroupErrorV1 {
    let total = bytes(l);
    GroupErrorV1 {
        phase,
        role,
        group_requested_bytes: total,
        role_requested_bytes: role_bytes,
        role_actual_capacity_bytes: None,
        ledger: ResourceLedgerErrorV1 {
            requested_capacity: u64::try_from(role_bytes.unwrap_or(total)).ok(),
            ..e
        },
    }
}
fn fail<T>(x: Result<T, GroupErrorV1>, want: GroupErrorV1) {
    match x {
        Err(e) => assert_eq!(e, want),
        Ok(_) => panic!("unexpected group success"),
    }
}
struct AdmissionCase {
    lengths: GroupLengthsV1,
    ctx: u64,
    job: u64,
    work_ctx: u128,
    work_job: u128,
    slots: (u32, u32, u32),
    code: Code,
    dim: Dim,
    layer: Layer,
    need: u128,
    cap: u128,
}
include!("group-reference-table.rs");
fn grouped(
    c: &mut ResourceContextSnapshotV1,
    j: &mut ResourceJobSnapshotV1,
    l: GroupLengthsV1,
    cap: [u64; 3],
    adaptive: bool,
) {
    let peak = cap.iter().sum::<u64>();
    let final_bytes = cap[1] + cap[2];
    c.peak_resident_bytes = c.peak_resident_bytes.max(c.committed_bytes + peak);
    j.peak_resident_bytes = j.peak_resident_bytes.max(j.pinned_bytes + peak);
    c.committed_bytes += final_bytes;
    j.pinned_bytes += final_bytes;
    c.live_owners += 2;
    c.live_pin_slots += 2;
    j.distinct_pins += 2;
    c.work_spent += work(l);
    j.work_spent += work(l);
    c.allocator_attempts += 3;
    c.allocator_returns += 3;
    c.accepted_allocations += 3;
    if adaptive {
        c.host_epoch_materialized += peak + 512;
    }
}
fn check_pair(
    pair: &GroupPinnedPair<'_>,
    l: GroupLengthsV1,
    owners: [ResourceOwnerIdV1; 2],
) -> [u64; 3] {
    let r = &pair.receipt;
    assert_eq!(r.lengths, l);
    assert_eq!(r.group_requested_bytes, bytes(l));
    assert_eq!(r.work_credits, work(l));
    let lengths = [l.scratch_u32, l.final_u64, l.final_f64];
    for (k, w) in [4u64, 8, 8].into_iter().enumerate() {
        assert!(r.actual_capacity_elements[k] >= lengths[k]);
        assert_eq!(
            r.actual_capacity_bytes[k],
            w * r.actual_capacity_elements[k]
        );
    }
    assert_eq!(r.index_owner, owners[0]);
    assert_eq!(r.value_owner, owners[1]);
    assert_eq!(pair.indices.owner_id(), owners[0]);
    assert_eq!(pair.values.owner_id(), owners[1]);
    assert_eq!(pair.indices.len(), l.final_u64);
    assert_eq!(pair.values.len(), l.final_f64);
    assert_eq!(pair.indices.capacity_bytes(), r.actual_capacity_bytes[1]);
    assert_eq!(pair.values.capacity_bytes(), r.actual_capacity_bytes[2]);
    assert_eq!(
        pair.indices.capacity_elements(),
        r.actual_capacity_elements[1]
    );
    assert_eq!(
        pair.values.capacity_elements(),
        r.actual_capacity_elements[2]
    );
    assert!(
        pair.indices
            .as_slice()
            .iter()
            .all(|&v| v == 0x0123456789abcdef)
    );
    assert!(
        pair.values
            .as_slice()
            .iter()
            .all(|v| v.to_bits() == (-1.25f64).to_bits())
    );
    r.actual_capacity_bytes
}
#[test]
fn independent_group_admission_cases_and_representation() {
    for case in CASES {
        let s = slots(1, case.slots.1, case.slots.0, case.slots.2);
        let c = make(limits(case.ctx, case.work_ctx, 0, 0, 1), s);
        let mut cm = model_context(c.metadata_quote().metadata_bytes, 0);
        let j = ok(c.open_job(limits(case.job, case.work_job, 0, 0, 1), &NO));
        opened(&mut cm, 1);
        fail(
            j.run_group_prototype(case.lengths, &NO),
            group_error(
                case.lengths,
                GroupPhaseV1::Admission,
                None,
                None,
                bound(case.code, case.dim, case.layer, case.need, case.cap),
            ),
        );
        assert_state(&c, &cm);
        assert_job(&j, &model_job());
        drop(j);
        closed(&mut cm, 1);
        assert_state(&c, &cm);
    }
    let c = make(limits(1024, 1024, 0, 0, 1), slots(1, 2, 3, 2));
    let mut cm = model_context(c.metadata_quote().metadata_bytes, 0);
    let j = ok(c.open_job(limits(1024, 1024, 0, 0, 1), &NO));
    opened(&mut cm, 1);
    let cap = isize::MAX as u128;
    for (l, role, need) in [
        (
            lens(isize::MAX as u64 / 4 + 1, 0, 0),
            GroupRoleV1::ScratchU32,
            4 * (u128::from(isize::MAX as u64 / 4) + 1),
        ),
        (
            lens(0, isize::MAX as u64 / 8 + 1, 0),
            GroupRoleV1::FinalU64,
            8 * (u128::from(isize::MAX as u64 / 8) + 1),
        ),
        (
            lens(0, 0, u64::MAX),
            GroupRoleV1::FinalF64,
            8 * u128::from(u64::MAX),
        ),
    ] {
        let e = ResourceLedgerErrorV1 {
            dimension: Some(Dim::ResidentBytes),
            need: Some(need),
            cap: Some(cap),
            ..plain(Code::Representation)
        };
        fail(
            j.run_group_prototype(l, &NO),
            group_error(l, GroupPhaseV1::Admission, Some(role), Some(need), e),
        );
    }
    let l = lens(
        isize::MAX as u64 / 4,
        isize::MAX as u64 / 8,
        isize::MAX as u64 / 8,
    );
    if bytes(l) > u128::from(u64::MAX) {
        let e = ResourceLedgerErrorV1 {
            dimension: Some(Dim::ResidentBytes),
            need: Some(bytes(l)),
            cap: Some(u128::from(u64::MAX)),
            ..plain(Code::Representation)
        };
        fail(
            j.run_group_prototype(l, &NO),
            group_error(l, GroupPhaseV1::Admission, None, None, e),
        );
    }
    // Sum exceeds contiguous isize maximum but each independent Vec fits:
    // must be ordinary resident refusal, not a fabricated aggregate contiguous limit.
    let l = lens(isize::MAX as u64 / 4, 1, 0);
    assert!(bytes(l) > cap && bytes(l) <= u128::from(u64::MAX));
    fail(
        j.run_group_prototype(l, &NO),
        group_error(
            l,
            GroupPhaseV1::Admission,
            None,
            None,
            bound(
                Code::ResidentLimit,
                Dim::ResidentBytes,
                Layer::Context,
                bytes(l),
                1024,
            ),
        ),
    );
    let l = lens(u64::MAX, u64::MAX, u64::MAX);
    fail(
        j.run_group_prototype(l, &YES),
        group_error(l, GroupPhaseV1::Entry, None, None, plain(Code::Cancelled)),
    );
    assert_state(&c, &cm);
    assert_job(&j, &model_job());
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
#[test]
fn independent_group_actual_pair_and_owner_generation() {
    let l = limits(65536, 65536, 0, 0, 1);
    let c = make(l, slots(1, 3, 3, 3));
    let mut cm = model_context(c.metadata_quote().metadata_bytes, 0);
    let j = ok(c.open_job(l, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    // Genuine previous byte owner occupies one shared slot and is retained throughout group.
    let (old, r) = ok(j.allocate_zeroed(17, &NO));
    let a = r.actual_capacity_bytes;
    assert_eq!(old.owner_id(), id(0, 1));
    allocated(&mut cm, &mut jm, 17, a, false);
    let old_shared = old.share();
    let ptr = old.as_slice().as_ptr();
    for (k, lens) in [lens(5, 3, 2), lens(0, 0, 0), lens(513, 257, 256)]
        .into_iter()
        .enumerate()
    {
        let pair = j.run_group_prototype(lens, &NO).unwrap();
        let generation = k as u64 + 1;
        let cap = check_pair(&pair, lens, [id(1, generation), id(2, generation)]);
        grouped(&mut cm, &mut jm, lens, cap, false);
        assert_state(&c, &cm);
        assert_job(&j, &jm);
        assert_eq!(old.as_slice().as_ptr(), ptr);
        assert!(old_shared.same_owner(&old.share()));
        let GroupPinnedPair {
            indices,
            values,
            receipt: _,
        } = pair;
        let shared = indices.share();
        let duplicate = ok(j.pin_u64(&shared, &NO));
        assert_eq!(duplicate.as_slice().as_ptr(), indices.as_slice().as_ptr());
        assert_state(&c, &cm);
        assert_job(&j, &jm);
        drop(duplicate);
        drop(indices);
        unpinned(&mut cm, &mut jm, cap[1]);
        assert_state(&c, &cm);
        // Independent final release after atomic publication, not a composite yet.
        drop(values);
        unpinned(&mut cm, &mut jm, cap[2]);
        released_owner(&mut cm, cap[2]);
        drop(shared);
        released_owner(&mut cm, cap[1]);
        assert_state(&c, &cm);
        assert_job(&j, &jm);
    }
    drop(old);
    unpinned(&mut cm, &mut jm, a);
    drop(old_shared);
    released_owner(&mut cm, a);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}

#[test]
fn independent_group_refusal_does_not_consume_owner_generations() {
    let l = limits(128, 128, 0, 0, 1);
    let c = make(l, slots(1, 2, 3, 2));
    let mut cm = model_context(c.metadata_quote().metadata_bytes, 0);
    let j = ok(c.open_job(l, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let (old, r) = ok(j.allocate_zeroed(0, &NO));
    assert_eq!(old.owner_id(), id(0, 1));
    assert_eq!(r.actual_capacity_bytes, 0);
    allocated(&mut cm, &mut jm, 0, 0, false);
    let lengths = lens(5, 3, 2);
    fail(
        j.run_group_prototype(lengths, &NO),
        group_error(
            lengths,
            GroupPhaseV1::Admission,
            None,
            None,
            bound(Code::MetadataLimit, Dim::OwnerSlots, Layer::Metadata, 3, 2),
        ),
    );
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    drop(old);
    unpinned(&mut cm, &mut jm, 0);
    released_owner(&mut cm, 0);
    let pair = j.run_group_prototype(lengths, &NO).unwrap();
    let cap = check_pair(&pair, lengths, [id(0, 2), id(1, 1)]);
    grouped(&mut cm, &mut jm, lengths, cap, false);
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    drop(pair);
    for a in [cap[1], cap[2]] {
        unpinned(&mut cm, &mut jm, a);
        released_owner(&mut cm, a);
    }
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
fn adaptive(l: ResourceLimitsV1, host: u64) -> ResourceRequestV1 {
    ResourceRequestV1::AdaptiveLocalV1 {
        ceilings: l,
        host_headroom: 7,
        disk_headroom: 0,
        facts: EnvironmentFactsV1 {
            observation_id: 11,
            address_remaining: ResourceFactV1::Known(host),
            process_group_remaining: ResourceFactV1::NotApplicable,
            commit_remaining: ResourceFactV1::NotApplicable,
            physical_available: ResourceFactV1::NotApplicable,
            disk_available: ResourceFactV1::Unknown,
            workers_available: ResourceFactV1::Known(1),
        },
    }
}
#[test]
fn independent_group_adaptive_shell_and_scratch_epoch() {
    let l = limits(1024, 1024, 0, 0, 1);
    let s = slots(1, 2, 3, 2);
    let meta = ok(quote_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        s,
    ))
    .metadata
    .metadata_bytes;
    let c = ok(create_resource_context_v1(adaptive(l, meta + 7), s, &NO));
    let mut cm = model_context(meta, meta - 512);
    let j = ok(c.open_job(l, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let lengths = lens(0, 0, 0);
    let pair = j.run_group_prototype(lengths, &NO).unwrap();
    let cap = check_pair(&pair, lengths, [id(0, 1), id(1, 1)]);
    assert_eq!(cap, [0, 0, 0]);
    grouped(&mut cm, &mut jm, lengths, cap, true);
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    assert_eq!(cm.host_epoch_materialized, meta);
    drop(pair);
    for a in [cap[1], cap[2]] {
        unpinned(&mut cm, &mut jm, a);
        released_owner(&mut cm, a);
    }
    fail(
        j.run_group_prototype(lengths, &NO),
        group_error(
            lengths,
            GroupPhaseV1::Admission,
            None,
            None,
            bound(
                Code::HeadroomLimit,
                Dim::HostAdditionalBytes,
                Layer::Observed,
                u128::from(meta) + 512,
                u128::from(meta),
            ),
        ),
    );
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
    let c = ok(create_resource_context_v1(
        adaptive(l, meta + 7 + 1024),
        s,
        &NO,
    ));
    let mut cm = model_context(meta, meta - 512);
    let j = ok(c.open_job(l, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let lengths = lens(5, 3, 2);
    let pair = j.run_group_prototype(lengths, &NO).unwrap();
    let cap = check_pair(&pair, lengths, [id(0, 1), id(1, 1)]);
    grouped(&mut cm, &mut jm, lengths, cap, true);
    assert_eq!(cm.host_epoch_materialized, meta + cap.iter().sum::<u64>());
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    drop(pair);
    for a in [cap[1], cap[2]] {
        unpinned(&mut cm, &mut jm, a);
        released_owner(&mut cm, a);
    }
    // Scratch entire actual accepted capacity is cumulative, not subtracted after scratch or final owner drop.
    assert_eq!(cm.committed_bytes, 0);
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
