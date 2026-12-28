//! Independent authority model; genuine native CSC source, no symbolic algorithm claims.
use super::super::super::{ResourceLimitsV1, ResourceRequestV1};
use super::*;
use ResourceLedgerCodeV1 as Code;
use ResourceLedgerDimensionV1 as Dim;
use ResourceLedgerLayerV1 as Layer;
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
static YES: AtomicBool = AtomicBool::new(true);
fn l(r: u64, k: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: 65536,
        payload_bytes: 65536,
        disk_bytes: 0,
        workers: k,
    }
}
fn slots(owners: u32, pins: u32) -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners,
        reservations: 7,
        pins,
        metadata_bytes: u64::MAX,
    }
}
fn ctx(o: u32, p: u32) -> ResourceContextV1 {
    create_resource_context_v1(ResourceRequestV1::ExplicitV1(l(65536, 2)), slots(o, p), &NO)
        .unwrap()
}
fn id(slot: u32, generation: u64) -> ResourceOwnerIdV1 {
    ResourceOwnerIdV1 { slot, generation }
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
fn shape() -> CscShapeV1 {
    CscShapeV1 { rows: 4, cols: 2 }
}
const SRC: [u64; 3] = [0, 1, 3];
const VAL: [f64; 3] = [2., -3., 4.];
const FINAL_LEN: [usize; 6] = [3, 3, 4, 3, 4, 0];
const FINAL_VALUE: [u64; 6] = [1, 2, 7, 8, 9, 10];
fn make_plan(
    c: &ResourceContextV1,
    alias: bool,
    width: SymbolicGroupWidthV1,
    w: u64,
) -> TrackedSymbolicPlanPrototypeV1 {
    let j = c.open_job(l(65536, 1), &NO).unwrap();
    let (ptr, pr) = j.import_u64(&SRC, &NO).unwrap();
    let row = if alias {
        None
    } else {
        Some(j.import_u64(&SRC, &NO).unwrap().0)
    };
    let row_ref = row.as_ref().unwrap_or(&ptr);
    let (vals, vr) = j.import_f64(&VAL, &NO).unwrap();
    let view = j.validate_csc(shape(), &ptr, row_ref, &vals, &NO).unwrap();
    let before = c.snapshot().unwrap();
    let before_j = j.snapshot().unwrap();
    let source_bytes = ptr.capacity_bytes() + if alias { 0 } else { row_ref.capacity_bytes() };
    assert_eq!(pr.allocation.actual_capacity_bytes, ptr.capacity_bytes());
    assert_eq!(vr.allocation.actual_capacity_bytes, vals.capacity_bytes());
    assert_eq!(before.committed_bytes, source_bytes + vals.capacity_bytes());
    assert_eq!(
        before.work_spent,
        if alias { 6 + 9 + 20 } else { 12 + 9 + 20 }
    );
    assert_eq!(before.payload_spent, if alias { 48 } else { 72 });
    assert_eq!(before.live_owners, if alias { 2 } else { 3 });
    let p = j
        .run_symbolic_group_plan_prototype(&view, width, &NO)
        .unwrap();
    assert_eq!(p.source.shape, shape());
    assert_eq!(p.source.nnz, 3);
    let start = if alias { 2 } else { 3 };
    let ids = p.owner_ids();
    assert_eq!(
        ids,
        [
            id(0, 1),
            id(if alias { 0 } else { 1 }, 1),
            id(start, 1),
            id(start + 1, 1),
            id(start + 2, 1),
            id(start + 3, 1),
            id(start + 4, 1),
            id(start + 5, 1)
        ]
    );
    let retained = u64::try_from(p.distinct_backing_bytes()).unwrap();
    assert!(retained >= source_bytes + 17 * w);
    let final_bytes = retained - source_bytes;
    let got = c.snapshot().unwrap();
    let mut want = before;
    want.committed_bytes += final_bytes;
    assert!(got.peak_resident_bytes >= before.committed_bytes + 22 * w);
    want.peak_resident_bytes = got.peak_resident_bytes;
    want.work_spent += 29;
    want.live_owners += 6;
    want.allocator_attempts += 10;
    want.allocator_returns += 10;
    want.accepted_allocations += 10;
    assert_eq!(got, want);
    let mut jw = before_j;
    jw.work_spent += 29;
    jw.peak_resident_bytes = got.peak_resident_bytes;
    assert_eq!(j.snapshot().unwrap(), jw);
    assert_eq!(ptr.as_slice(), SRC);
    assert_eq!(row_ref.as_slice(), SRC);
    assert_eq!(vals.as_slice(), VAL);
    // The view borrow ends; the value owner must not be retained in plan.
    drop(vals);
    drop(row);
    drop(ptr);
    drop(j);
    let mut expect = want;
    expect.committed_bytes = retained;
    expect.live_owners = if alias { 7 } else { 8 };
    expect.live_pin_slots = 0;
    expect.active_jobs = 0;
    expect.live_job_slots = 0;
    expect.workers_held = 0;
    assert_eq!(c.snapshot().unwrap(), expect);
    p
}
macro_rules! check_typed {
    ($owners:expr,$ids:expr,$w:expr,$ty:ty) => {{
        let mut bytes = 0;
        for (k, v) in $owners.iter().enumerate() {
            assert_eq!(v.owner_id(), $ids[k + 2]);
            assert_eq!(v.as_slice().len(), FINAL_LEN[k]);
            assert!(v.as_slice().iter().all(|&x| x == FINAL_VALUE[k] as $ty));
            assert!(v.capacity_bytes() >= (FINAL_LEN[k] as u64) * $w);
            bytes += v.capacity_bytes();
        }
        bytes
    }};
}
fn check_pinned(
    p: &PinnedSymbolicPlanPrototypeV1<'_>,
    ids: [ResourceOwnerIdV1; 8],
    alias: bool,
    w: u64,
    total: u64,
) {
    assert_eq!(p.shape, shape());
    assert_eq!(p.nnz, 3);
    assert_eq!(p.source[0].as_slice(), SRC);
    assert_eq!(p.source[1].as_slice(), SRC);
    assert_eq!(p.source[0].owner_id(), ids[0]);
    assert_eq!(p.source[1].owner_id(), ids[1]);
    assert_eq!(p.source[0].share().same_owner(&p.source[1].share()), alias);
    let source = p.source[0].capacity_bytes()
        + if alias {
            0
        } else {
            p.source[1].capacity_bytes()
        };
    let finals = match &p.owners {
        PlanPinsV1::Compact(x) => {
            assert_eq!(w, 4);
            check_typed!(x, ids, w, u32)
        }
        PlanPinsV1::Wide(x) => {
            assert_eq!(w, 8);
            check_typed!(x, ids, w, u64)
        }
    };
    assert_eq!(source + finals, total);
}
fn fail<T>(r: Result<T, PinPlanErrorV1>, role: Option<PinRoleV1>, ledger: ResourceLedgerErrorV1) {
    match r {
        Err(e) => assert_eq!(e, PinPlanErrorV1 { role, ledger }),
        Ok(_) => panic!("unexpected plan pin"),
    }
}
#[test]
fn independent_plan_alias_or_equal_source_and_repin() {
    for (width, w) in [
        (SymbolicGroupWidthV1::CompactU32, 4u64),
        (SymbolicGroupWidthV1::WideU64, 8),
    ] {
        for alias in [false, true] {
            let n = if alias { 7 } else { 8 };
            let c = ctx(n + 1, n + 1);
            let p = make_plan(&c, alias, width, w);
            let ids = p.owner_ids();
            let total = u64::try_from(p.distinct_backing_bytes()).unwrap();
            let clone = p.clone();
            drop(p);
            let job = c.open_job(l(total, 1), &NO).unwrap();
            let before = c.snapshot().unwrap();
            let j0 = job.snapshot().unwrap();
            fail(
                job.pin_plan_prototype(&clone, &YES),
                None,
                plain(Code::Cancelled),
            );
            assert_eq!(c.snapshot().unwrap(), before);
            assert_eq!(job.snapshot().unwrap(), j0);
            let a = job.pin_plan_prototype(&clone, &NO).unwrap();
            check_pinned(&a, ids, alias, w, total);
            let mut cw = before;
            cw.live_pin_slots += n;
            let mut jw = j0;
            jw.distinct_pins += n;
            jw.pinned_bytes = total;
            jw.peak_resident_bytes = total;
            assert_eq!(c.snapshot().unwrap(), cw);
            assert_eq!(job.snapshot().unwrap(), jw);
            let b = job.pin_plan_prototype(&clone, &NO).unwrap();
            check_pinned(&b, ids, alias, w, total);
            assert_eq!(c.snapshot().unwrap(), cw);
            assert_eq!(job.snapshot().unwrap(), jw);
            drop(a);
            assert_eq!(c.snapshot().unwrap(), cw);
            assert_eq!(job.snapshot().unwrap(), jw);
            // Distinct current-job pins charged at most once; another job cannot
            // partially pin even the first source when the aggregate slots fail.
            let other = c.open_job(l(total, 1), &NO).unwrap();
            let c_other = c.snapshot().unwrap();
            let j_other = other.snapshot().unwrap();
            fail(
                other.pin_plan_prototype(&clone, &NO),
                None,
                bound(
                    Code::MetadataLimit,
                    Dim::PinSlots,
                    Layer::Metadata,
                    u128::from(2 * n),
                    u128::from(n + 1),
                ),
            );
            assert_eq!(c.snapshot().unwrap(), c_other);
            assert_eq!(other.snapshot().unwrap(), j_other);
            drop(other);
            drop(b);
            cw.live_pin_slots = 0;
            jw.distinct_pins = 0;
            jw.pinned_bytes = 0;
            assert_eq!(c.snapshot().unwrap(), cw);
            assert_eq!(job.snapshot().unwrap(), jw);
            drop(job);
            let short = c.open_job(l(total - 1, 1), &NO).unwrap();
            let cb = c.snapshot().unwrap();
            let jb = short.snapshot().unwrap();
            fail(
                short.pin_plan_prototype(&clone, &NO),
                None,
                bound(
                    Code::ResidentLimit,
                    Dim::ResidentBytes,
                    Layer::Job,
                    u128::from(total),
                    u128::from(total - 1),
                ),
            );
            assert_eq!(c.snapshot().unwrap(), cb);
            assert_eq!(short.snapshot().unwrap(), jb);
            drop(short);
            let foreign = ctx(n + 1, n + 1);
            let fj = foreign.open_job(l(total, 1), &NO).unwrap();
            let fc = foreign.snapshot().unwrap();
            let fs = fj.snapshot().unwrap();
            fail(
                fj.pin_plan_prototype(&clone, &NO),
                Some(PinRoleV1::SourcePtr),
                plain(Code::ForeignOwner),
            );
            assert_eq!(foreign.snapshot().unwrap(), fc);
            assert_eq!(fj.snapshot().unwrap(), fs);
            drop(fj);
            let last = c.snapshot().unwrap();
            drop(clone);
            let mut end = last;
            end.live_owners = 0;
            end.committed_bytes = 0;
            assert_eq!(c.snapshot().unwrap(), end);
        }
    }
}

#[test]
fn independent_source_authority_wrong_job_and_context() {
    let c = ctx(9, 9);
    let one = c.open_job(l(65536, 1), &NO).unwrap();
    let two = c.open_job(l(65536, 1), &NO).unwrap();
    let foreign = ctx(9, 9);
    let three = foreign.open_job(l(65536, 1), &NO).unwrap();
    let (ptr, _) = one.import_u64(&SRC, &NO).unwrap();
    let (row, _) = one.import_u64(&SRC, &NO).unwrap();
    let (val, _) = one.import_f64(&VAL, &NO).unwrap();
    let view = one.validate_csc(shape(), &ptr, &row, &val, &NO).unwrap();
    let before = c.snapshot().unwrap();
    let one_before = one.snapshot().unwrap();
    let two_before = two.snapshot().unwrap();
    let foreign_before = foreign.snapshot().unwrap();
    let three_before = three.snapshot().unwrap();
    for (job, cancel, expected) in [
        (&two, &NO, PlanAuthorityCodeV1::WrongJob),
        (&three, &NO, PlanAuthorityCodeV1::ForeignContext),
        (
            &one,
            &YES,
            PlanAuthorityCodeV1::Ledger(plain(Code::Cancelled)),
        ),
    ] {
        match job.retain_structure(&view, cancel) {
            Err(e) => {
                assert_eq!(e.role, None);
                assert_eq!(e.code, expected);
            }
            Ok(_) => panic!("unexpected source authority"),
        }
        assert_eq!(c.snapshot().unwrap(), before);
        assert_eq!(one.snapshot().unwrap(), one_before);
        assert_eq!(two.snapshot().unwrap(), two_before);
        assert_eq!(foreign.snapshot().unwrap(), foreign_before);
        assert_eq!(three.snapshot().unwrap(), three_before);
    }
    let retained = one.retain_structure(&view, &NO).unwrap();
    assert_eq!(retained.shape, shape());
    assert_eq!(retained.nnz, 3);
    assert_eq!(c.snapshot().unwrap(), before);
    assert_eq!(one.snapshot().unwrap(), one_before);
    let src_bytes = ptr.capacity_bytes() + row.capacity_bytes();
    drop(val);
    drop(row);
    drop(ptr);
    drop(one);
    let s = c.snapshot().unwrap();
    assert_eq!(s.live_owners, 2);
    assert_eq!(s.committed_bytes, src_bytes);
    drop(retained);
    let s = c.snapshot().unwrap();
    assert_eq!(s.live_owners, 0);
    assert_eq!(s.committed_bytes, 0);
}
