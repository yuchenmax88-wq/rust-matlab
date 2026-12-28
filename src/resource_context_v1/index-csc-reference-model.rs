#![allow(dead_code)]
//! Independent public-API sequence oracle. Actual capacity is observed from admitted receipt,
//! and not presumed equal to requested length. No private hooks or fabricated owner keys.
use super::super::{ResourceLimitsV1, ResourceRequestV1};
use super::*;
use ResourceLedgerCodeV1 as Code;
use ResourceLedgerDimensionV1 as Dim;
use ResourceLedgerLayerV1 as Layer;
use std::sync::atomic::AtomicBool;
pub(super) static NO: AtomicBool = AtomicBool::new(false);
pub(super) static YES: AtomicBool = AtomicBool::new(true);
pub(super) fn limits(r: u64, w: u128, p: u64, d: u64, k: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: p,
        disk_bytes: d,
        workers: k,
    }
}
pub(super) fn slots(j: u32, o: u32, r: u32, p: u32) -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: j,
        owners: o,
        reservations: r,
        pins: p,
        metadata_bytes: u64::MAX,
    }
}
pub(super) fn plain(code: Code) -> ResourceLedgerErrorV1 {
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
pub(super) fn bound(
    code: Code,
    dim: Dim,
    layer: Layer,
    need: u128,
    cap: u128,
) -> ResourceLedgerErrorV1 {
    ResourceLedgerErrorV1 {
        dimension: Some(dim),
        layer: Some(layer),
        need: Some(need),
        cap: Some(cap),
        ..plain(code)
    }
}
pub(super) fn ok<T>(got: Result<T, ResourceLedgerErrorV1>) -> T {
    got.unwrap()
}
pub(super) fn make(l: ResourceLimitsV1, s: LedgerSlotsV1) -> ResourceContextV1 {
    ok(create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        s,
        &NO,
    ))
}
pub(super) fn model_context(meta: u64, materialized: u64) -> ResourceContextSnapshotV1 {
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
pub(super) fn model_job() -> ResourceJobSnapshotV1 {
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
pub(super) fn assert_state(c: &ResourceContextV1, e: &ResourceContextSnapshotV1) {
    assert_eq!(ok(c.snapshot()), *e)
}
pub(super) fn assert_job(j: &JobBudgetV1, e: &ResourceJobSnapshotV1) {
    assert_eq!(ok(j.snapshot()), *e)
}
pub(super) fn opened(c: &mut ResourceContextSnapshotV1, k: u32) {
    c.active_jobs += 1;
    c.live_job_slots += 1;
    c.workers_held += k;
}
pub(super) fn closed(c: &mut ResourceContextSnapshotV1, k: u32) {
    c.active_jobs -= 1;
    c.live_job_slots -= 1;
    c.workers_held -= k;
}
pub(super) fn allocated(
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
pub(super) fn released_owner(c: &mut ResourceContextSnapshotV1, a: u64) {
    c.live_owners -= 1;
    c.committed_bytes -= a;
}
pub(super) fn pinned(c: &mut ResourceContextSnapshotV1, j: &mut ResourceJobSnapshotV1, a: u64) {
    c.live_pin_slots += 1;
    j.distinct_pins += 1;
    j.pinned_bytes += a;
    j.peak_resident_bytes = j.peak_resident_bytes.max(j.pinned_bytes);
}
pub(super) fn unpinned(c: &mut ResourceContextSnapshotV1, j: &mut ResourceJobSnapshotV1, a: u64) {
    c.live_pin_slots -= 1;
    j.distinct_pins -= 1;
    j.pinned_bytes -= a;
}
