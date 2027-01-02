//! Actual dense LU fixture, independent resource boundaries frozen before E.
use super::*;
use crate::matrix::factor_v1::{self as legacy, Affine, LuCountsPrefixV1, LuPhaseV1, LuStageV1};
use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static SEQ: AtomicU64 = AtomicU64::new(0);
const A: [f64; 4] = [0., 1., 2., 1.];
const B: [f64; 4] = [2., 2., 4., 1.];
const C: [f64; 4] = [0., 2., -2., 1.];
const CODE: &str =
    "F=dense_lu(A); G=F; A2=A; X=dense_solve(A2,G,B); Y=dense_solve(A,F,C); out=X+Y;";
fn limits(work: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 4096,
        work_credits: work,
        payload_bytes: 4096,
        disk_bytes: 0,
        workers: 1,
    }
}
fn context(pins: u32, reservations: u32, work: u128) -> (ResourceContextV1, ResourceLimitsV1) {
    let l = limits(work);
    (
        create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(ResourceLimitsV1 { workers: 2, ..l }),
            LedgerSlotsV1 {
                jobs: 2,
                owners: 16,
                pins,
                reservations,
                metadata_bytes: u64::MAX,
            },
            &NO,
        )
        .unwrap(),
        l,
    )
}
fn clean(before: ResourceContextSnapshotV1, after: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            after.committed_bytes,
            after.pending_bytes,
            after.live_owners,
            after.live_pin_slots,
            after.live_reservations,
            after.payload_spent,
            after.active_jobs
        ),
        (
            before.committed_bytes,
            before.pending_bytes,
            before.live_owners,
            before.live_pin_slots,
            before.live_reservations,
            before.payload_spent,
            before.active_jobs
        )
    );
    assert_eq!(after.health, ResourceLedgerHealthV1::Ready);
}
#[test]
fn n7b1_r_direct_actual_packed_witness_and_two_true_solves() {
    let (ctx, l) = context(5, 2, 100_000);
    let j = ctx.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let base = ctx.snapshot().unwrap();
    let (f, fr) = j.factor_native_dense_lu_v1(&a, 2, &NO).unwrap();
    let after = ctx.snapshot().unwrap();
    assert_eq!(after.work_spent - base.work_spent, 1595);
    assert_eq!(after.allocator_attempts - base.allocator_attempts, 2);
    assert_eq!(after.committed_bytes - base.committed_bytes, 48);
    assert_eq!(after.live_owners - base.live_owners, 2);
    assert_eq!(after.live_pin_slots, 3);
    assert_eq!(after.live_reservations, 0);
    assert_eq!(fr.requested_bytes, [32, 16]);
    assert_eq!(fr.actual_capacity_bytes, [32, 16]);
    assert_eq!(fr.descriptor, f.descriptor());
    assert_eq!(fr.reserved_work, 1595);
    assert_eq!(f.pivots(), &[1, 1]);
    let actual = Affine {
        owner: &A,
        rows: 2,
        cols: 2,
        offset: 0,
        strides: [1, 2],
    };
    let mut core = legacy::Context::new(LuStageV1::Factor);
    let q = legacy::factor_price(&core, 2, 4).unwrap();
    let old = legacy::factor_kernel(&actual, &q, &mut core, &mut |_, _| false).unwrap();
    assert_eq!(
        f.words().iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
        old.witness()
            .0
            .iter()
            .map(|x| x.to_bits())
            .collect::<Vec<_>>()
    );
    assert_eq!(f.pivots(), old.witness().1);
    assert_eq!(fr.descriptor.source_digest, old.source_digest());
    assert_eq!(fr.descriptor.factor_digest, old.factor_digest());
    assert_eq!(fr.descriptor.scale_bits, old.scale().to_bits());
    assert_eq!(fr.descriptor.eps_bits, old.eps().to_bits());
    // The legacy public factor/solve wrapper checks exact full counts in independent integration test.
    let tracked = f.share();
    let desc = f.descriptor();
    let ptr = (f.words().as_ptr(), f.pivots().as_ptr());
    drop(f);
    assert_eq!(ctx.snapshot().unwrap().live_pin_slots, 1);
    for (rhs, want) in [(B, [1., 1., -1., 2.]), (C, [2., 0., 2., -1.])] {
        let f = j.pin_native_dense_lu_factor(&tracked, &NO).unwrap();
        assert_eq!(f.descriptor(), desc);
        assert_eq!((f.words().as_ptr(), f.pivots().as_ptr()), ptr);
        let b = j.import_f64(&rhs, &NO).unwrap().0;
        let base = ctx.snapshot().unwrap();
        let (out, r) = j.solve_native_dense_lu_v1(&a, &f, &b, 2, &NO).unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(out.as_slice(), &want);
        assert_eq!(r.factor, desc);
        assert_eq!(r.reserved_work, 1661);
        assert_eq!(r.requested_bytes, [32]);
        assert_eq!(r.actual_capacity_bytes, [32]);
        assert_eq!(
            (
                after.work_spent - base.work_spent,
                after.allocator_attempts - base.allocator_attempts,
                after.committed_bytes - base.committed_bytes
            ),
            (1661, 1, 32)
        );
        assert_eq!(after.live_pin_slots, 5);
        assert_eq!(after.live_reservations, 0);
        assert_eq!(r.output_owner_id, out.owner_id());
        assert_eq!(r.output_capacity_bytes, out.capacity_bytes());
        assert_eq!(r.distinct_input_bytes, 112);
        assert!(!r.rhs_owner_shared_with_retained_a);
        drop(out);
        drop(b);
        drop(f);
    }
    drop(tracked);
    drop(a);
    assert_eq!(ctx.snapshot().unwrap().live_owners, 0);
}
#[test]
fn n7b1_r_actual_sealed_factor_auth_and_partial_pin() {
    let (ctx, l) = context(3, 2, 100_000);
    let j = ctx.open_job(l, &NO).unwrap();
    let other = ctx.open_job(l, &NO).unwrap();
    let (foreign_ctx, _) = context(3, 2, 100_000);
    let foreign = foreign_ctx.open_job(l, &NO).unwrap();
    let (tracked, desc, ptr) = {
        let a = j.import_f64(&A, &NO).unwrap().0;
        let (f, _) = j.factor_native_dense_lu_v1(&a, 2, &NO).unwrap();
        (
            f.share(),
            f.descriptor(),
            (f.words().as_ptr(), f.pivots().as_ptr()),
        )
    };
    let alias = tracked.clone();
    assert!(tracked.same_owner(&alias));
    let base = ctx.snapshot().unwrap();
    assert_eq!(
        (base.live_owners, base.live_pin_slots, base.committed_bytes),
        (2, 0, 48)
    );
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(|pt| {
            assert!(!matches!(pt, TestPoint::NativeDenseLuPoll { .. }))
        }))
    });
    let f = j.pin_native_dense_lu_factor(&alias, &NO).unwrap();
    assert_eq!(f.descriptor(), desc);
    assert_eq!((f.words().as_ptr(), f.pivots().as_ptr()), ptr);
    drop(f);
    clean(base, ctx.snapshot().unwrap());
    for (job, kind) in [
        (&other, NativeDenseLuSourceCodeV1::WrongJob),
        (&foreign, NativeDenseLuSourceCodeV1::ForeignContext),
    ] {
        let e = job.pin_native_dense_lu_factor(&tracked, &NO).err().unwrap();
        assert!(matches!(e.cause,NativeDenseLuCauseV1::Source{code,..}if code==kind));
        assert_eq!(e.reserved_work, 0);
    }
    let e = j
        .pin_native_dense_lu_factor(&tracked, &AtomicBool::new(true))
        .err()
        .unwrap();
    assert!(
        matches!(e.cause,NativeDenseLuCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::Cancelled)
    );
    let b = j.import_f64(&[1.], &NO).unwrap().0;
    let c = j.import_f64(&[2.], &NO).unwrap().0;
    let pressure = ctx.snapshot().unwrap();
    assert_eq!(pressure.live_pin_slots, 2);
    let e = j.pin_native_dense_lu_factor(&tracked, &NO).err().unwrap();
    assert!(
        matches!(e.cause,NativeDenseLuCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::MetadataLimit&&error.dimension==Some(ResourceLedgerDimensionV1::PinSlots))
    );
    clean(pressure, ctx.snapshot().unwrap());
    assert_eq!(ctx.snapshot().unwrap().work_spent, pressure.work_spent);
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    drop(b);
    drop(c);
    drop(alias);
    drop(tracked);
    assert_eq!(ctx.snapshot().unwrap().live_owners, 0);
}
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n7b1-private-r-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn path(&self, n: &str) -> PathBuf {
        self.0.join(n)
    }
    fn fixture(&self) {
        for (name, x) in [("A", A), ("B", B), ("C", C)] {
            file(&self.path(name), x);
        }
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn file(path: &Path, values: [f64; 4]) {
    let mut v = b"NVDENSE1".to_vec();
    for w in [2u64, 2].into_iter().chain(values.map(f64::to_bits)) {
        v.extend(w.to_le_bytes());
    }
    std::fs::write(path, v).unwrap();
}
thread_local! {static CAPTURE:RefCell<Option<ResourceContextV1>>=const{RefCell::new(None)};}
fn capture(c: &ResourceContextV1) {
    CAPTURE.with(|x| {
        assert!(x.borrow().is_none());
        *x.borrow_mut() = Some(c.clone());
    });
}
fn before() {
    TEST_NATIVE_DENSE_LU_CALC_CONTEXT_PROBE.with(|x| {
        assert!(x.borrow().is_none());
        *x.borrow_mut() = Some(capture);
    });
}
fn snap() -> ResourceContextSnapshotV1 {
    CAPTURE.with(|x| x.borrow().as_ref().unwrap().snapshot().unwrap())
}
fn after() -> ResourceContextSnapshotV1 {
    TEST_NATIVE_DENSE_LU_CALC_CONTEXT_PROBE.with(|x| *x.borrow_mut() = None);
    TEST_PROBE.with(|x| *x.borrow_mut() = None);
    let s = CAPTURE.with(|x| x.borrow_mut().take().unwrap().snapshot().unwrap());
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations,
            s.active_jobs,
            s.disk_reserved
        ),
        (0, 0, 0, 0, 0, 0, 0)
    );
    s
}
#[allow(clippy::result_large_err)]
fn call(
    d: &Dir,
    code: &str,
    flag: &AtomicBool,
) -> Result<String, crate::runtime_experimental::CalcDiagnostic> {
    crate::runtime_experimental::calc_native_inputs_json(
        code,
        Some("out"),
        &[
            ("A", &d.path("A")),
            ("B", &d.path("B")),
            ("C", &d.path("C")),
        ],
        None,
        limits(100_000),
        flag,
    )
}
#[inline(never)]
fn cut(d: &Dir, ordinal: u64, phase: Option<LuPhaseV1>) {
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    let hit = Rc::new(Cell::new(None));
    let h = hit.clone();
    let commits = Rc::new(Cell::new(0u64));
    let cc = commits.clone();
    before();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            let found = match pt {
                TestPoint::NativeDenseLuPoll { phase: p, .. } => {
                    cc.get() == ordinal && phase == Some(p)
                }
                TestPoint::NativeDenseLuBeforeCommit { .. } => {
                    let k = cc.get();
                    cc.set(k + 1);
                    phase.is_none() && k == ordinal
                }
                _ => false,
            };
            if found && h.get().is_none() {
                h.set(Some(snap().work_spent));
                f.store(true, Ordering::SeqCst);
            }
        }))
    });
    let e = call(d, CODE, &flag).unwrap_err();
    let s = after();
    let want = 36 + 1595 + u128::from(ordinal) * 1661;
    assert_eq!(hit.get(), Some(want));
    assert_eq!(s.work_spent, want);
    assert_eq!(commits.get(), ordinal + u64::from(phase.is_none()));
    let js = e.json();
    assert!(js.contains("\"dense_lu_detail\":"), "{js}");
    assert!(
        js.contains(&format!(
            "\"dense_factor_calls\":{}",
            u64::from(ordinal > 0)
        )),
        "{js}"
    );
    assert!(
        js.contains(&format!(
            "\"dense_solve_calls\":{}",
            ordinal.saturating_sub(1)
        )),
        "{js}"
    );
    assert!(
        js.contains("\"code\":\"R_CANCELLED\"") || js.contains("\"code\":\"cancelled\""),
        "{js}"
    );
}
#[test]
fn n7b1_r_real_poll_and_commit_cuts_no_refund_no_publication() {
    let d = Dir::new();
    d.fixture();
    for p in [
        LuPhaseV1::ScanChunk,
        LuPhaseV1::SourceColumn,
        LuPhaseV1::PackRow,
        LuPhaseV1::Pivot,
        LuPhaseV1::Eliminate,
        LuPhaseV1::DigestRow,
        LuPhaseV1::Commit,
    ] {
        cut(&d, 0, Some(p));
    }
    cut(&d, 0, None);
    for ordinal in 1..=2 {
        for p in [
            LuPhaseV1::ScanChunk,
            LuPhaseV1::NormalizeColumn,
            LuPhaseV1::ForwardPivot,
            LuPhaseV1::BackRow,
            LuPhaseV1::BeforeAdopt,
            LuPhaseV1::Commit,
        ] {
            cut(&d, ordinal, Some(p));
        }
        cut(&d, ordinal, None);
    }
}
#[test]
fn n7b1_r_real_vm_provisioned_tables_and_paid_tariff_once() {
    let d = Dir::new();
    d.fixture();
    let ticks = Rc::new(RefCell::new(Vec::new()));
    let t = ticks.clone();
    before();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            if let TestPoint::NativeDenseLuBeforeCommit {
                stage,
                counts,
                reserved_work,
                actual_capacity_bytes,
            } = pt
            {
                let c = CAPTURE.with(|x| x.borrow().as_ref().unwrap().inner.quote.slots);
                assert_eq!((c.jobs, c.pins, c.reservations), (1, 5, 2));
                let s = snap();
                assert!(s.live_pin_slots <= 5 && s.live_reservations <= 2);
                let w = s.work_spent;
                t.borrow_mut()
                    .push((stage, counts, reserved_work, actual_capacity_bytes, w));
            }
        }))
    });
    let s = call(&d, CODE, &NO).unwrap();
    let end = after();
    assert!(s.contains("\"dense_factor_calls\":1") && s.contains("\"dense_solve_calls\":2"));
    let t = ticks.borrow();
    assert_eq!(t.len(), 3);
    assert_eq!(
        [t[0].0, t[1].0, t[2].0],
        [LuStageV1::Factor, LuStageV1::Solve, LuStageV1::Solve]
    );
    assert_eq!([t[0].2, t[1].2, t[2].2], [1595, 1661, 1661]);
    assert_eq!([t[0].4, t[1].4, t[2].4], [1631, 3292, 4953]);
    assert_eq!(t[0].3, [Some(32), Some(16)]);
    for i in [1, 2] {
        assert_eq!(t[i].3, [Some(32), None]);
        assert!(
            matches!(t[i].1,LuCountsPrefixV1::Solve(q)if q.output_adopt_finite_scan==4&&q.output_adoptions==1)
        );
    }
    assert_eq!(
        (
            end.work_spent,
            end.payload_spent,
            end.accepted_allocations,
            end.peak_resident_bytes
        ),
        (4993, 96, 8, 240)
    );
}
// Append inside the prereg private ledger child; additive frozen direct cap checks.
#[inline(never)]
fn factor_cap_case(
    resident: u64,
    work: u128,
    pins: u32,
    reservations: u32,
    owners: u32,
    code: ResourceLedgerCodeV1,
    dim: ResourceLedgerDimensionV1,
) {
    let mut l = limits(work);
    l.resident_bytes = resident;
    let ctx = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        LedgerSlotsV1 {
            jobs: 1,
            owners,
            pins,
            reservations,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let pre = ctx.snapshot().unwrap();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(|pt| {
            assert!(
                !matches!(
                    pt,
                    TestPoint::NativeDenseLuPoll {
                        phase: LuPhaseV1::ScanChunk | LuPhaseV1::SourceColumn | LuPhaseV1::PackRow,
                        ..
                    }
                ),
                "no actual data read after rejected admission"
            );
        }))
    });
    let e = j.factor_native_dense_lu_v1(&a, 2, &NO).err().unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert!(
        matches!(e.cause,NativeDenseLuCauseV1::Ledger{error,..}if error.code==code&&error.dimension==Some(dim)),
        "{e:?}"
    );
    assert_eq!(e.reserved_work, 0);
    assert_eq!(e.actual_capacity_bytes, [None, None]);
    let after = ctx.snapshot().unwrap();
    clean(pre, after);
    assert_eq!(
        (after.work_spent, after.allocator_attempts),
        (pre.work_spent, pre.allocator_attempts)
    );
}
#[test]
fn n7b1_r_direct_actual_factor_and_solve_one_short() {
    use ResourceLedgerCodeV1 as Code;
    use ResourceLedgerDimensionV1 as Dim;
    for (r, w, p, s, o, code, dim) in [
        (
            79,
            100_000,
            3,
            2,
            3,
            Code::ResidentLimit,
            Dim::ResidentBytes,
        ),
        (80, 1606, 3, 2, 3, Code::WorkLimit, Dim::WorkCredits),
        (80, 100_000, 2, 2, 3, Code::MetadataLimit, Dim::PinSlots),
        (
            80,
            100_000,
            3,
            1,
            3,
            Code::MetadataLimit,
            Dim::ReservationSlots,
        ),
        (80, 100_000, 3, 2, 2, Code::MetadataLimit, Dim::OwnerSlots),
    ] {
        factor_cap_case(r, w, p, s, o, code, dim);
    }
    let (ctx, l) = context(5, 2, 3279);
    let j = ctx.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let b = j.import_f64(&B, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_lu_v1(&a, 2, &NO).unwrap();
    let pre = ctx.snapshot().unwrap();
    assert_eq!(pre.work_spent, 1619);
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(|pt| {
            assert!(!matches!(
                pt,
                TestPoint::NativeDenseLuPoll {
                    phase: LuPhaseV1::ScanChunk | LuPhaseV1::NormalizeColumn,
                    ..
                }
            ));
        }))
    });
    let e = j
        .solve_native_dense_lu_v1(&a, &f, &b, 2, &NO)
        .err()
        .unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert!(
        matches!(e.cause,NativeDenseLuCauseV1::Ledger{error,..}if error.code==Code::WorkLimit&&error.dimension==Some(Dim::WorkCredits))
    );
    assert_eq!(e.reserved_work, 0);
    assert_eq!(e.actual_capacity_bytes, [None, None]);
    let after = ctx.snapshot().unwrap();
    clean(pre, after);
    assert_eq!(
        (after.work_spent, after.allocator_attempts),
        (pre.work_spent, pre.allocator_attempts)
    );
}
// Append inside the existing n7b1_dense_lu_paid_boundary_r.rs child.
// Actual allocation addresses must survive factor packing, preparation and publication.
#[test]
fn n7b1_r_actual_allocation_addresses_commit_same_storage() {
    let (ctx, l) = context(5, 2, 100_000);
    let j = ctx.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let seen = Rc::new(RefCell::new(Vec::new()));
    let save = seen.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            if let TestPoint::NativeDenseLuAfterNative {
                role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            } = pt
            {
                save.borrow_mut().push((
                    role,
                    requested_elements,
                    requested_bytes,
                    actual_capacity_elements,
                    actual_capacity_bytes,
                    ptr,
                ));
            }
        }))
    });
    let (f, fr) = j.factor_native_dense_lu_v1(&a, 2, &NO).unwrap();
    let b = j.import_f64(&B, &NO).unwrap().0;
    let (out, sr) = j.solve_native_dense_lu_v1(&a, &f, &b, 2, &NO).unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    let r = seen.borrow();
    assert_eq!(r.len(), 3);
    assert_eq!(
        r[0],
        (
            NativeDenseLuRoleV1::Packed,
            4,
            32,
            4,
            fr.actual_capacity_bytes[0],
            f.words().as_ptr() as usize
        )
    );
    assert_eq!(
        r[1],
        (
            NativeDenseLuRoleV1::Pivots,
            2,
            16,
            2,
            fr.actual_capacity_bytes[1],
            f.pivots().as_ptr() as usize
        )
    );
    assert_eq!(
        r[2],
        (
            NativeDenseLuRoleV1::Output,
            4,
            32,
            4,
            sr.actual_capacity_bytes[0],
            out.as_slice().as_ptr() as usize
        )
    );
    assert_eq!(
        (
            ctx.snapshot().unwrap().live_owners,
            ctx.snapshot().unwrap().live_pin_slots
        ),
        (5, 5)
    );
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AllocationCut {
    BeforeNative,
    AfterNative,
    Materialized,
    BeforePrepare,
    AfterPrepare,
}
#[inline(never)]
fn actual_allocation_cut(role: NativeDenseLuRoleV1, cut: AllocationCut) {
    let (ctx, l) = context(5, 2, 100_000);
    let j = ctx.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let existing = if role == NativeDenseLuRoleV1::Output {
        Some((
            j.factor_native_dense_lu_v1(&a, 2, &NO).unwrap().0,
            j.import_f64(&B, &NO).unwrap().0,
        ))
    } else {
        None
    };
    let base = ctx.snapshot().unwrap();
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    let found = Rc::new(Cell::new(false));
    let seen = found.clone();
    let drops = Rc::new(RefCell::new(Vec::new()));
    let dr = drops.clone();
    let observe = ctx.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            let event = match pt {
                TestPoint::NativeDenseLuBeforeNative { role, .. } => {
                    Some((role, AllocationCut::BeforeNative))
                }
                TestPoint::NativeDenseLuAfterNative { role, .. } => {
                    Some((role, AllocationCut::AfterNative))
                }
                TestPoint::NativeDenseLuAfterMaterialization { role } => {
                    Some((role, AllocationCut::Materialized))
                }
                TestPoint::NativeDenseLuBeforePrepare { role } => {
                    Some((role, AllocationCut::BeforePrepare))
                }
                TestPoint::NativeDenseLuAfterPrepare { role } => {
                    Some((role, AllocationCut::AfterPrepare))
                }
                TestPoint::NativeDenseLuAfterVecDrop { role, prepared } => {
                    let live = observe.snapshot().unwrap();
                    assert!(
                        live.pending_bytes > base.pending_bytes
                            && live.live_reservations > base.live_reservations
                    );
                    dr.borrow_mut().push((role, prepared));
                    None
                }
                _ => None,
            };
            if event == Some((role, cut)) {
                assert!(!seen.replace(true));
                f.store(true, Ordering::SeqCst);
            }
        }))
    });
    let e = if let Some((factor, b)) = &existing {
        j.solve_native_dense_lu_v1(&a, factor, b, 2, &flag)
            .err()
            .unwrap()
    } else {
        j.factor_native_dense_lu_v1(&a, 2, &flag).err().unwrap()
    };
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert!(found.get(), "{role:?}/{cut:?}");
    assert!(
        matches!(e.cause,NativeDenseLuCauseV1::Lower(q)if q.code=="R_CANCELLED")
            || matches!(e.cause,NativeDenseLuCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::Cancelled)
    );
    let paid = if existing.is_some() { 1661 } else { 1595 };
    assert_eq!(e.reserved_work, paid);
    let end = ctx.snapshot().unwrap();
    clean(base, end);
    assert_eq!(end.work_spent - base.work_spent, u128::from(paid));
    // If allocation occurred, actual holder is dropped before return. At least one
    // actual role drop must be witnessed after native allocation or preparation,
    // and a prepared owner drop is required after this selected prepare hook.
    if cut != AllocationCut::BeforeNative {
        assert!(
            drops.borrow().iter().any(
                |(r, prepared)| *r == role && (cut != AllocationCut::AfterPrepare || *prepared)
            ),
            "{role:?}/{cut:?}"
        );
    }
}
#[test]
fn n7b1_r_actual_native_allocate_prepare_cut_prefixes() {
    for role in [
        NativeDenseLuRoleV1::Packed,
        NativeDenseLuRoleV1::Pivots,
        NativeDenseLuRoleV1::Output,
    ] {
        for cut in [
            AllocationCut::BeforeNative,
            AllocationCut::AfterNative,
            AllocationCut::Materialized,
            AllocationCut::BeforePrepare,
            AllocationCut::AfterPrepare,
        ] {
            actual_allocation_cut(role, cut);
        }
    }
}
// Append after actual NativeDenseLuBeforeAdoptChunk hook integrated.
#[test]
fn n7b1_r_actual_partial_adoption_scan_cancellation_prefix() {
    let mut l = limits(100_000);
    l.resident_bytes = 8192;
    let ctx = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 8,
            pins: 5,
            reservations: 2,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (factor, _) = j.factor_native_dense_lu_v1(&a, 2, &NO).unwrap();
    let b = j.import_f64(&[2.0; 258], &NO).unwrap().0;
    let base = ctx.snapshot().unwrap();
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let s = seen.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            if let TestPoint::NativeDenseLuBeforeAdoptChunk {
                offset,
                elements,
                counts,
            } = pt
            {
                let LuCountsPrefixV1::Solve(c) = counts else {
                    panic!("actual solve adoption")
                };
                s.borrow_mut().push((
                    offset,
                    elements,
                    c.output_adopt_finite_scan,
                    c.output_adoptions,
                    c.polls,
                ));
                if offset == 256 {
                    f.store(true, Ordering::SeqCst);
                }
            }
        }))
    });
    let e = j
        .solve_native_dense_lu_v1(&a, &factor, &b, 129, &flag)
        .err()
        .unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    let r = seen.borrow();
    assert_eq!(r.len(), 2);
    assert_eq!((r[0].0, r[0].1, r[0].2, r[0].3), (0, 256, 0, 0));
    assert_eq!((r[1].0, r[1].1, r[1].2, r[1].3), (256, 2, 256, 0));
    assert_eq!(r[0].4, r[1].4); // chunk hook does not invent A04 polls
    let NativeDenseLuCauseV1::Lower(q) = e.cause else {
        panic!("actual lower cancellation prefix: {e:?}")
    };
    assert_eq!(
        (q.code, q.stage, q.phase, q.physical_word),
        (
            "R_CANCELLED",
            LuStageV1::Solve,
            LuPhaseV1::BeforeAdopt,
            Some(256)
        )
    );
    let LuCountsPrefixV1::Solve(c) = q.counts_prefix else {
        panic!("actual solve prefix")
    };
    assert_eq!(
        (c.output_adopt_finite_scan, c.output_adoptions, c.polls),
        (256, 0, r[1].4)
    );
    assert_eq!(e.reserved_work, 9282);
    let end = ctx.snapshot().unwrap();
    clean(base, end);
    assert_eq!(end.work_spent - base.work_spent, 9282);
}
