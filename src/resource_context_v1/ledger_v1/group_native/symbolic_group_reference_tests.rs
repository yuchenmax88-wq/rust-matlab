//! Independent fixed-stage synthetic group oracle. No source or symbolic computation.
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
const LENGTHS: [u64; 10] = [3, 3, 3, 3, 3, 3, 4, 3, 4, 0];
const FINAL: [usize; 6] = [0, 1, 6, 7, 8, 9];
fn id(slot: u32, generation: u64) -> ResourceOwnerIdV1 {
    ResourceOwnerIdV1 { slot, generation }
}
fn stage_bytes(w: u64) -> [u128; 4] {
    [12, 6, 7, 4].map(|x| x * u128::from(w))
}
macro_rules! check_typed {
    ($b:expr,$width:expr,$w:expr,$ids:expr,$ty:ty) => {{
        let b = $b;
        let width = $width;
        let w = $w;
        let ids = $ids;
        let r = &b.receipt;
        assert_eq!(r.width, width);
        assert_eq!(r.lengths, LENGTHS);
        assert_eq!(r.stage_requested_bytes, stage_bytes(w));
        assert_eq!(r.final_owner_ids, ids);
        assert_eq!(r.work_credits, 29);
        for k in 0..10 {
            assert!(r.actual_capacity_elements[k] >= LENGTHS[k]);
            assert_eq!(
                r.actual_capacity_bytes[k],
                r.actual_capacity_elements[k] * w
            );
        }
        for (i, k) in FINAL.into_iter().enumerate() {
            let v = &b.owners[i];
            assert_eq!(v.owner_id(), ids[i]);
            assert_eq!(v.capacity_bytes(), r.actual_capacity_bytes[k]);
            assert_eq!(v.as_slice().len(), LENGTHS[k] as usize);
            assert!(v.as_slice().iter().all(|&x| x == (k + 1) as $ty));
        }
        r.actual_capacity_bytes
    }};
}
fn check_bundle(
    b: &SymbolicGroupBundleV1<'_>,
    width: SymbolicGroupWidthV1,
    w: u64,
    ids: [ResourceOwnerIdV1; 6],
) -> [u64; 10] {
    match b {
        SymbolicGroupBundleV1::Compact(v) => {
            assert_eq!(w, 4);
            check_typed!(v, width, w, ids, u32)
        }
        SymbolicGroupBundleV1::Wide(v) => {
            assert_eq!(w, 8);
            check_typed!(v, width, w, ids, u64)
        }
    }
}
fn grouped(
    c: &mut ResourceContextSnapshotV1,
    j: &mut ResourceJobSnapshotV1,
    a: [u64; 10],
    adaptive: bool,
) {
    // Independent live sets at the peaks of each phase, after all stage acquisitions.
    let peak = [
        a[0] + a[1] + a[2] + a[3],
        a[0] + a[1] + a[2] + a[4] + a[5],
        a[0] + a[1] + a[2] + a[4] + a[5] + a[6] + a[7],
        a[0] + a[1] + a[5] + a[6] + a[7] + a[8] + a[9],
    ]
    .into_iter()
    .max()
    .unwrap();
    let final_bytes = FINAL.into_iter().map(|k| a[k]).sum::<u64>();
    c.peak_resident_bytes = c.peak_resident_bytes.max(c.committed_bytes + peak);
    j.peak_resident_bytes = j.peak_resident_bytes.max(j.pinned_bytes + peak);
    c.committed_bytes += final_bytes;
    j.pinned_bytes += final_bytes;
    c.live_owners += 6;
    c.live_pin_slots += 6;
    j.distinct_pins += 6;
    c.work_spent += 29;
    j.work_spent += 29;
    c.allocator_attempts += 10;
    c.allocator_returns += 10;
    c.accepted_allocations += 10;
    if adaptive {
        c.host_epoch_materialized += a.iter().sum::<u64>() + 6 * 256;
    }
}
#[test]
fn independent_staged_group_final_receipt_and_reuse() {
    let l = limits(65536, 65536, 0, 0, 1);
    let c = make(l, slots(1, 7, 7, 7));
    let mut cm = model_context(c.metadata_quote().metadata_bytes, 0);
    let j = ok(c.open_job(l, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let (old, r) = ok(j.allocate_zeroed(80, &NO));
    let a = r.actual_capacity_bytes;
    assert_eq!(old.owner_id(), id(0, 1));
    allocated(&mut cm, &mut jm, 80, a, false);
    let shared = old.share();
    for (k, (width, w)) in [
        (SymbolicGroupWidthV1::CompactU32, 4),
        (SymbolicGroupWidthV1::WideU64, 8),
        (SymbolicGroupWidthV1::CompactU32, 4),
    ]
    .into_iter()
    .enumerate()
    {
        let b = j.run_symbolic_group_prototype(width, &NO).unwrap();
        let caps = check_bundle(
            &b,
            width,
            w,
            core::array::from_fn(|i| id(i as u32 + 1, k as u64 + 1)),
        );
        grouped(&mut cm, &mut jm, caps, false);
        assert_state(&c, &cm);
        assert_job(&j, &jm);
        assert!(old.as_slice().iter().all(|&v| v == 0));
        assert!(shared.same_owner(&old.share()));
        drop(b);
        for k in FINAL {
            unpinned(&mut cm, &mut jm, caps[k]);
            released_owner(&mut cm, caps[k]);
        }
        assert_state(&c, &cm);
        assert_job(&j, &jm);
    }
    drop(old);
    unpinned(&mut cm, &mut jm, a);
    drop(shared);
    released_owner(&mut cm, a);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
#[test]
fn independent_staged_group_adaptive_epoch() {
    let l = limits(65536, 65536, 0, 0, 1);
    let s = slots(1, 6, 7, 6);
    let meta = ok(quote_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        s,
    ))
    .metadata
    .metadata_bytes;
    let c = ok(create_resource_context_v1(
        adaptive(l, meta + 7 + 65536),
        s,
        &NO,
    ));
    let mut cm = model_context(meta, meta - 1536);
    let j = ok(c.open_job(l, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    for (k, (width, w)) in [
        (SymbolicGroupWidthV1::CompactU32, 4),
        (SymbolicGroupWidthV1::WideU64, 8),
    ]
    .into_iter()
    .enumerate()
    {
        let b = j.run_symbolic_group_prototype(width, &NO).unwrap();
        let caps = check_bundle(
            &b,
            width,
            w,
            core::array::from_fn(|i| id(i as u32, k as u64 + 1)),
        );
        grouped(&mut cm, &mut jm, caps, true);
        assert_state(&c, &cm);
        assert_job(&j, &jm);
        drop(b);
        for k in FINAL {
            unpinned(&mut cm, &mut jm, caps[k]);
            released_owner(&mut cm, caps[k]);
        }
        assert_state(&c, &cm);
        assert_job(&j, &jm);
    }
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
#[test]
fn independent_staged_group_atomic_late_admission_errors() {
    use SymbolicStageV1 as S;
    struct Case {
        stage: S,
        slots: (u32, u32, u32), // owners, reservations, pins
        wc: u128,
        wj: u128,
        code: Code,
        dim: Dim,
        layer: Layer,
        need: u128,
        cap: u128,
    }
    let cases = [
        Case {
            stage: S::Tree,
            slots: (6, 3, 6),
            wc: 100,
            wj: 100,
            code: Code::MetadataLimit,
            dim: Dim::ReservationSlots,
            layer: Layer::Metadata,
            need: 4,
            cap: 3,
        },
        Case {
            stage: S::Count,
            slots: (6, 4, 6),
            wc: 100,
            wj: 100,
            code: Code::MetadataLimit,
            dim: Dim::ReservationSlots,
            layer: Layer::Metadata,
            need: 5,
            cap: 4,
        },
        Case {
            stage: S::Emit,
            slots: (6, 6, 6),
            wc: 100,
            wj: 100,
            code: Code::MetadataLimit,
            dim: Dim::ReservationSlots,
            layer: Layer::Metadata,
            need: 7,
            cap: 6,
        },
        Case {
            stage: S::Tree,
            slots: (1, 7, 6),
            wc: 100,
            wj: 100,
            code: Code::MetadataLimit,
            dim: Dim::OwnerSlots,
            layer: Layer::Metadata,
            need: 2,
            cap: 1,
        },
        Case {
            stage: S::Emit,
            slots: (3, 7, 6),
            wc: 100,
            wj: 100,
            code: Code::MetadataLimit,
            dim: Dim::OwnerSlots,
            layer: Layer::Metadata,
            need: 4,
            cap: 3,
        },
        Case {
            stage: S::Incidence,
            slots: (5, 7, 6),
            wc: 100,
            wj: 100,
            code: Code::MetadataLimit,
            dim: Dim::OwnerSlots,
            layer: Layer::Metadata,
            need: 6,
            cap: 5,
        },
        Case {
            stage: S::Tree,
            slots: (6, 7, 1),
            wc: 100,
            wj: 100,
            code: Code::MetadataLimit,
            dim: Dim::PinSlots,
            layer: Layer::Metadata,
            need: 2,
            cap: 1,
        },
        Case {
            stage: S::Emit,
            slots: (6, 7, 3),
            wc: 100,
            wj: 100,
            code: Code::MetadataLimit,
            dim: Dim::PinSlots,
            layer: Layer::Metadata,
            need: 4,
            cap: 3,
        },
        Case {
            stage: S::Incidence,
            slots: (6, 7, 5),
            wc: 100,
            wj: 100,
            code: Code::MetadataLimit,
            dim: Dim::PinSlots,
            layer: Layer::Metadata,
            need: 6,
            cap: 5,
        },
        Case {
            stage: S::Tree,
            slots: (6, 7, 6),
            wc: 11,
            wj: 11,
            code: Code::WorkLimit,
            dim: Dim::WorkCredits,
            layer: Layer::Context,
            need: 12,
            cap: 11,
        },
        Case {
            stage: S::Count,
            slots: (6, 7, 6),
            wc: 17,
            wj: 17,
            code: Code::WorkLimit,
            dim: Dim::WorkCredits,
            layer: Layer::Context,
            need: 18,
            cap: 17,
        },
        Case {
            stage: S::Emit,
            slots: (6, 7, 6),
            wc: 24,
            wj: 24,
            code: Code::WorkLimit,
            dim: Dim::WorkCredits,
            layer: Layer::Context,
            need: 25,
            cap: 24,
        },
        Case {
            stage: S::Incidence,
            slots: (6, 7, 6),
            wc: 28,
            wj: 28,
            code: Code::WorkLimit,
            dim: Dim::WorkCredits,
            layer: Layer::Context,
            need: 29,
            cap: 28,
        },
        Case {
            stage: S::Incidence,
            slots: (6, 7, 6),
            wc: 100,
            wj: 28,
            code: Code::WorkLimit,
            dim: Dim::WorkCredits,
            layer: Layer::Job,
            need: 29,
            cap: 28,
        },
    ];
    for (width, w) in [
        (SymbolicGroupWidthV1::CompactU32, 4),
        (SymbolicGroupWidthV1::WideU64, 8),
    ] {
        for x in &cases {
            let c = make(
                limits(65536, x.wc, 0, 0, 1),
                slots(1, x.slots.0, x.slots.1, x.slots.2),
            );
            let mut cm = model_context(c.metadata_quote().metadata_bytes, 0);
            let j = ok(c.open_job(limits(65536, x.wj, 0, 0, 1), &NO));
            opened(&mut cm, 1);
            let mut jm = model_job();
            let (i, attempts, spent, min_peak) = match x.stage {
                S::Tree => (0, 0, 0, 0),
                S::Count => (1, 4, 12, 12),
                S::Emit => (2, 6, 18, 15),
                S::Incidence => (3, 8, 25, 22),
                S::Commit => unreachable!(),
            };
            let total = stage_bytes(w)[i];
            let expected = SymbolicGroupErrorV1 {
                stage: x.stage,
                phase: GroupPhaseV1::Admission,
                role: None,
                group_requested_bytes: total,
                role_requested_bytes: None,
                role_actual_capacity_bytes: None,
                ledger: ResourceLedgerErrorV1 {
                    requested_capacity: u64::try_from(total).ok(),
                    ..bound(x.code, x.dim, x.layer, x.need, x.cap)
                },
            };
            match j.run_symbolic_group_prototype(width, &NO) {
                Err(e) => assert_eq!(e, expected),
                Ok(_) => panic!("unexpected stage success"),
            }
            let observed = ok(c.snapshot());
            // No failed result carries earlier actual capacities. Don't claim an exact
            // physical allocation from requested values; check bounded observed peak.
            assert!(observed.peak_resident_bytes >= min_peak * w);
            if attempts == 0 {
                assert_eq!(observed.peak_resident_bytes, 0);
            }
            cm.peak_resident_bytes = observed.peak_resident_bytes;
            cm.allocator_attempts = attempts;
            cm.allocator_returns = attempts;
            cm.accepted_allocations = attempts;
            cm.work_spent = spent;
            jm.work_spent = spent;
            jm.peak_resident_bytes = observed.peak_resident_bytes;
            assert_state(&c, &cm);
            assert_job(&j, &jm);
            drop(j);
            closed(&mut cm, 1);
            assert_state(&c, &cm);
        }
    }
}

#[test]
fn independent_staged_group_entry_and_initial_resident_refusal() {
    for (width, w) in [
        (SymbolicGroupWidthV1::CompactU32, 4u64),
        (SymbolicGroupWidthV1::WideU64, 8),
    ] {
        let l = limits(w * 12 - 1, 100, 0, 0, 1);
        let c = make(l, slots(1, 6, 7, 6));
        let mut cm = model_context(c.metadata_quote().metadata_bytes, 0);
        let j = ok(c.open_job(l, &NO));
        opened(&mut cm, 1);
        for (cancel, phase, e) in [
            (&YES, GroupPhaseV1::Entry, plain(Code::Cancelled)),
            (
                &NO,
                GroupPhaseV1::Admission,
                bound(
                    Code::ResidentLimit,
                    Dim::ResidentBytes,
                    Layer::Context,
                    u128::from(w * 12),
                    u128::from(w * 12 - 1),
                ),
            ),
        ] {
            let total = stage_bytes(w)[0];
            match j.run_symbolic_group_prototype(width, cancel) {
                Err(got) => assert_eq!(
                    got,
                    SymbolicGroupErrorV1 {
                        stage: SymbolicStageV1::Tree,
                        phase,
                        role: None,
                        group_requested_bytes: total,
                        role_requested_bytes: None,
                        role_actual_capacity_bytes: None,
                        ledger: ResourceLedgerErrorV1 {
                            requested_capacity: u64::try_from(total).ok(),
                            ..e
                        }
                    }
                ),
                Ok(_) => panic!("unexpected initial admission"),
            }
            assert_state(&c, &cm);
            assert_job(&j, &model_job());
        }
        drop(j);
        closed(&mut cm, 1);
        assert_state(&c, &cm);
    }
}
