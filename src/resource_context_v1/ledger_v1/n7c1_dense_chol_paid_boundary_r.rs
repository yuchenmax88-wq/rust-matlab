//! Actual Cholesky lower ownership, one-time tariff and failure prefix tests.
use super::*;
use crate::matrix::chol_v1::{self as legacy, CholPhaseV1, CholStageV1};
use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static SEQ: AtomicU64 = AtomicU64::new(0);
const A: [f64; 4] = [4., 2., 2., 2.];
const B: [f64; 4] = [6., 4., 0., 2.];
const C: [f64; 4] = [8., 4., 6., 2.];
const CODE: &str =
    "F=dense_chol(A); G=F; A2=A; X=dense_chol_solve(A2,G,B); Y=dense_chol_solve(A,F,C); out=X+Y;";
fn limits(work: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 8192,
        work_credits: work,
        payload_bytes: 8192,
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
fn clean(b: ResourceContextSnapshotV1, a: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            a.committed_bytes,
            a.pending_bytes,
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations,
            a.payload_spent,
            a.active_jobs
        ),
        (
            b.committed_bytes,
            b.pending_bytes,
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.payload_spent,
            b.active_jobs
        )
    );
    assert_eq!(a.health, ResourceLedgerHealthV1::Ready);
}
#[test]
fn n7c1_r_direct_actual_storage_and_old_packed_witness() {
    let (ctx, l) = context(4, 1, 100_000);
    let j = ctx.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let trace = Rc::new(RefCell::new(Vec::new()));
    let tr = trace.clone();
    TEST_PROBE.with(|x| {
        *x.borrow_mut() = Some(Box::new(move |pt| {
            if let TestPoint::NativeDenseCholAfterNative {
                role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            } = pt
            {
                tr.borrow_mut().push((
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
    let before = ctx.snapshot().unwrap();
    let (f, r) = j.factor_native_dense_chol_v1(&a, 2, &NO).unwrap();
    let now = ctx.snapshot().unwrap();
    assert_eq!(
        (
            now.work_spent - before.work_spent,
            now.allocator_attempts - before.allocator_attempts,
            now.committed_bytes - before.committed_bytes
        ),
        (2278, 1, 24)
    );
    assert_eq!(
        (now.live_owners, now.live_pin_slots, now.live_reservations),
        (2, 2, 0)
    );
    assert_eq!(r.reserved_work, 2278);
    assert_eq!(r.requested_bytes, [24]);
    assert_eq!(r.actual_capacity_bytes, [24]);
    assert_eq!(r.descriptor, f.descriptor());
    assert_eq!(f.words(), &[1., 0.5, 0.5]);
    let affine = crate::matrix::factor_native::NativeAffine {
        owner: &A,
        rows: 2,
        cols: 2,
        offset: 0,
        strides: [1, 2],
    };
    let mut old = legacy::Context::<u32>::new(CholStageV1::Factor);
    let q = legacy::factor_price(&old, 2, 4).unwrap();
    let packed = legacy::factor_kernel(&affine, &q, &mut old, &mut |_, _| false).unwrap();
    assert_eq!(
        packed
            .witness()
            .iter()
            .map(|x| x.to_bits())
            .collect::<Vec<_>>(),
        f.words().iter().map(|x| x.to_bits()).collect::<Vec<_>>()
    );
    let desc = f.descriptor();
    assert_eq!(desc.source_digest, packed.source_digest());
    assert_eq!(desc.factor_digest, packed.factor_digest());
    assert_eq!(
        trace.borrow()[0],
        (
            NativeDenseCholRoleV1::Packed,
            3,
            24,
            3,
            24,
            f.words().as_ptr() as usize
        )
    );
    let ptr = f.words().as_ptr();
    let tracked = f.share();
    drop(f);
    for (i, (rhs, want)) in [(B, [1., 1., -1., 2.]), (C, [2., 0., 2., -1.])]
        .into_iter()
        .enumerate()
    {
        let f = j.pin_native_dense_chol_factor(&tracked, &NO).unwrap();
        assert_eq!(f.words().as_ptr(), ptr);
        assert_eq!(f.descriptor(), desc);
        let b = j.import_f64(&rhs, &NO).unwrap().0;
        let before = ctx.snapshot().unwrap();
        let (o, r) = j.solve_native_dense_chol_v1(&a, &f, &b, 2, &NO).unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(o.as_slice(), &want);
        assert_eq!(r.factor, desc);
        assert_eq!(r.output_owner_id, o.owner_id());
        assert_eq!(
            (
                after.work_spent - before.work_spent,
                after.allocator_attempts - before.allocator_attempts,
                after.committed_bytes - before.committed_bytes
            ),
            (1961, 1, 32)
        );
        assert_eq!((after.live_pin_slots, after.live_reservations), (4, 0));
        assert_eq!(r.requested_bytes, [32]);
        assert_eq!(r.actual_capacity_bytes, [32]);
        assert_eq!(r.distinct_input_bytes, 88);
        assert_eq!(
            trace.borrow()[i + 1],
            (
                NativeDenseCholRoleV1::Output,
                4,
                32,
                4,
                32,
                o.as_slice().as_ptr() as usize
            )
        );
        drop(o);
        drop(b);
        drop(f);
    }
    TEST_PROBE.with(|x| *x.borrow_mut() = None);
    assert_eq!(trace.borrow().len(), 3);
    drop(tracked);
    drop(a);
    assert_eq!(ctx.snapshot().unwrap().live_owners, 0);
}
#[test]
fn n7c1_r_sealed_factor_auth_no_numeric_rescan() {
    let (ctx, l) = context(2, 1, 100_000);
    let j = ctx.open_job(l, &NO).unwrap();
    let other = ctx.open_job(l, &NO).unwrap();
    let (foreign_ctx, _) = context(2, 1, 100_000);
    let foreign = foreign_ctx.open_job(l, &NO).unwrap();
    let (tracked, desc, ptr) = {
        let a = j.import_f64(&A, &NO).unwrap().0;
        let (f, _) = j.factor_native_dense_chol_v1(&a, 2, &NO).unwrap();
        (f.share(), f.descriptor(), f.words().as_ptr())
    };
    let alias = tracked.clone();
    assert!(alias.same_owner(&tracked));
    let pre = ctx.snapshot().unwrap();
    assert_eq!(
        (pre.live_owners, pre.live_pin_slots, pre.committed_bytes),
        (1, 0, 24)
    );
    TEST_PROBE.with(|x| {
        *x.borrow_mut() = Some(Box::new(|p| {
            assert!(!matches!(p, TestPoint::NativeDenseCholPoll { .. }))
        }))
    });
    let f = j.pin_native_dense_chol_factor(&alias, &NO).unwrap();
    assert_eq!(f.descriptor(), desc);
    assert_eq!(f.words().as_ptr(), ptr);
    drop(f);
    for (job, code) in [
        (&other, NativeDenseCholSourceCodeV1::WrongJob),
        (&foreign, NativeDenseCholSourceCodeV1::ForeignContext),
    ] {
        let e = job
            .pin_native_dense_chol_factor(&tracked, &NO)
            .err()
            .unwrap();
        assert!(matches!(e.cause,NativeDenseCholCauseV1::Source{code:c,..}if c==code));
        assert_eq!(e.reserved_work, 0);
    }
    let e = j
        .pin_native_dense_chol_factor(&tracked, &AtomicBool::new(true))
        .err()
        .unwrap();
    assert!(
        matches!(e.cause,NativeDenseCholCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::Cancelled)
    );
    clean(pre, ctx.snapshot().unwrap());
    assert_eq!(ctx.snapshot().unwrap().work_spent, pre.work_spent);
    let b = j.import_f64(&[1.], &NO).unwrap().0;
    let c = j.import_f64(&[2.], &NO).unwrap().0;
    let pressure = ctx.snapshot().unwrap();
    let e = j.pin_native_dense_chol_factor(&tracked, &NO).err().unwrap();
    assert!(
        matches!(e.cause,NativeDenseCholCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::MetadataLimit&&error.dimension==Some(ResourceLedgerDimensionV1::PinSlots))
    );
    clean(pressure, ctx.snapshot().unwrap());
    assert_eq!(ctx.snapshot().unwrap().work_spent, pressure.work_spent);
    TEST_PROBE.with(|x| *x.borrow_mut() = None);
    drop(b);
    drop(c);
    drop(alias);
    drop(tracked);
    assert_eq!(ctx.snapshot().unwrap().live_owners, 0);
}
#[inline(never)]
fn factor_cap(
    res: u64,
    w: u128,
    pins: u32,
    owners: u32,
    code: ResourceLedgerCodeV1,
    dim: ResourceLedgerDimensionV1,
) {
    let mut l = limits(w);
    l.resident_bytes = res;
    let ctx = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        LedgerSlotsV1 {
            jobs: 1,
            owners,
            pins,
            reservations: 1,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    TEST_PROBE.with(|x| {
        *x.borrow_mut() = Some(Box::new(|pt| {
            assert!(!matches!(
                pt,
                TestPoint::NativeDenseCholPoll {
                    phase: CholPhaseV1::ScanChunk
                        | CholPhaseV1::SourceColumnChunk
                        | CholPhaseV1::PackLowerChunk,
                    ..
                }
            ))
        }))
    });
    let e = j.factor_native_dense_chol_v1(&a, 2, &NO).err().unwrap();
    TEST_PROBE.with(|x| *x.borrow_mut() = None);
    assert!(
        matches!(e.cause,NativeDenseCholCauseV1::Ledger{error,..}if error.code==code&&error.dimension==Some(dim)),
        "{e:?}"
    );
    assert_eq!(e.reserved_work, 0);
    assert_eq!(e.actual_capacity_bytes, [None]);
    let a = ctx.snapshot().unwrap();
    clean(before, a);
    assert_eq!(
        (before.work_spent, before.allocator_attempts),
        (a.work_spent, a.allocator_attempts)
    );
}
#[test]
fn n7c1_r_direct_real_cap_one_short() {
    use ResourceLedgerCodeV1 as Code;
    use ResourceLedgerDimensionV1 as Dim;
    for (r, w, p, o, c, d) in [
        (55, 100_000, 2, 2, Code::ResidentLimit, Dim::ResidentBytes),
        (56, 2289, 2, 2, Code::WorkLimit, Dim::WorkCredits),
        (56, 100_000, 1, 2, Code::MetadataLimit, Dim::PinSlots),
        (56, 100_000, 2, 1, Code::MetadataLimit, Dim::OwnerSlots),
    ] {
        factor_cap(r, w, p, o, c, d);
    }
    let (ctx, l) = context(4, 1, 4262);
    let j = ctx.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let b = j.import_f64(&B, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_chol_v1(&a, 2, &NO).unwrap();
    let before = ctx.snapshot().unwrap();
    assert_eq!(before.work_spent, 2302);
    TEST_PROBE.with(|x| {
        *x.borrow_mut() = Some(Box::new(|pt| {
            assert!(!matches!(
                pt,
                TestPoint::NativeDenseCholPoll {
                    phase: CholPhaseV1::ScanChunk | CholPhaseV1::NormalizeChunk,
                    ..
                }
            ))
        }))
    });
    let e = j
        .solve_native_dense_chol_v1(&a, &f, &b, 2, &NO)
        .err()
        .unwrap();
    TEST_PROBE.with(|x| *x.borrow_mut() = None);
    assert!(
        matches!(e.cause,NativeDenseCholCauseV1::Ledger{error,..}if error.code==Code::WorkLimit&&error.dimension==Some(Dim::WorkCredits))
    );
    assert_eq!(e.reserved_work, 0);
    assert_eq!(e.actual_capacity_bytes, [None]);
    let after = ctx.snapshot().unwrap();
    clean(before, after);
    assert_eq!(
        (after.work_spent, after.allocator_attempts),
        (before.work_spent, before.allocator_attempts)
    );
}
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n7c1-private-r-{}-{}",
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
        for (name, x) in [
            ("matrix-A.dense", A),
            ("rhs-B.dense", B),
            ("rhs-C.dense", C),
        ] {
            file(&self.path(name), x);
        }
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn file(p: &Path, values: [f64; 4]) {
    let mut b = b"NVDENSE1".to_vec();
    for w in [2u64, 2].into_iter().chain(values.map(f64::to_bits)) {
        b.extend(w.to_le_bytes());
    }
    std::fs::write(p, b).unwrap();
}
thread_local! {static CAPTURE:RefCell<Option<ResourceContextV1>>=const{RefCell::new(None)};}
fn capture(c: &ResourceContextV1) {
    CAPTURE.with(|x| {
        assert!(x.borrow().is_none());
        *x.borrow_mut() = Some(c.clone());
    });
}
fn before() {
    TEST_NATIVE_DENSE_CHOL_CALC_CONTEXT_PROBE.with(|x| {
        assert!(x.borrow().is_none());
        *x.borrow_mut() = Some(capture);
    });
}
fn snap() -> ResourceContextSnapshotV1 {
    CAPTURE.with(|x| x.borrow().as_ref().unwrap().snapshot().unwrap())
}
fn after() -> ResourceContextSnapshotV1 {
    TEST_NATIVE_DENSE_CHOL_CALC_CONTEXT_PROBE.with(|x| *x.borrow_mut() = None);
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
    assert_eq!(s.health, ResourceLedgerHealthV1::Ready);
    s
}
#[allow(clippy::result_large_err)]
fn call(d: &Dir, flag: &AtomicBool) -> Result<String, crate::runtime_experimental::CalcDiagnostic> {
    crate::runtime_experimental::calc_native_inputs_json(
        CODE,
        Some("out"),
        &[
            ("A", &d.path("matrix-A.dense")),
            ("B", &d.path("rhs-B.dense")),
            ("C", &d.path("rhs-C.dense")),
        ],
        None,
        limits(100_000),
        flag,
    )
}
#[inline(never)]
fn cut(d: &Dir, ord: u64, phase: Option<CholPhaseV1>) {
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    let hit = Rc::new(Cell::new(None));
    let h = hit.clone();
    let commits = Rc::new(Cell::new(0u64));
    let cc = commits.clone();
    before();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |p| {
            let found = match p {
                TestPoint::NativeDenseCholPoll { phase: actual, .. } => {
                    cc.get() == ord && phase == Some(actual)
                }
                TestPoint::NativeDenseCholBeforeCommit { .. } => {
                    let k = cc.get();
                    cc.set(k + 1);
                    phase.is_none() && k == ord
                }
                _ => false,
            };
            if found && h.get().is_none() {
                h.set(Some(snap().work_spent));
                f.store(true, Ordering::SeqCst);
            }
        }))
    });
    let e = call(d, &flag).unwrap_err();
    let s = after();
    let paid = match (ord, phase) {
        (0, Some(CholPhaseV1::Entry)) => 36,
        (0, _) => 2314,
        (1, Some(CholPhaseV1::Entry)) => 2314,
        (1, _) => 4275,
        (2, Some(CholPhaseV1::Entry)) => 4275,
        (2, _) => 6236,
        _ => unreachable!(),
    };
    assert_eq!(hit.get(), Some(paid));
    assert_eq!(s.work_spent, paid);
    assert_eq!(commits.get(), ord + u64::from(phase.is_none()));
    let js = e.json();
    assert!(js.contains("\"chol_detail\":"), "{js}");
    assert!(
        js.contains(&format!("\"chol_factor_calls\":{}", u64::from(ord > 0))),
        "{js}"
    );
    assert!(
        js.contains(&format!("\"chol_solve_calls\":{}", ord.saturating_sub(1))),
        "{js}"
    );
    assert!(
        js.contains("\"code\":\"R_CANCELLED\"") || js.contains("\"code\":\"cancelled\""),
        "{js}"
    );
}
#[test]
fn n7c1_r_all_real_poll_and_commit_cuts() {
    use CholPhaseV1::*;
    let d = Dir::new();
    d.fixture();
    for p in [
        Entry,
        Admitted,
        ScanChunk,
        SourceHeader,
        SourceColumnChunk,
        SourceFinalize,
        BeforeAlloc,
        PackLowerChunk,
        FactorCell,
        FactorDotChunk,
        FactorHeader,
        PackedDigestColumnChunk,
        FactorFinalize,
        Commit,
    ] {
        cut(&d, 0, Some(p));
    }
    cut(&d, 0, None);
    for ord in 1..=2 {
        for p in [
            Entry,
            Admitted,
            ScanChunk,
            BeforeAlloc,
            NormalizeChunk,
            ForwardRow,
            ForwardDotChunk,
            BackwardRow,
            BackwardDotChunk,
            BeforeAdoptX,
            AfterAdoptX,
            Commit,
        ] {
            cut(&d, ord, Some(p));
        }
        cut(&d, ord, None);
    }
}
#[test]
fn n7c1_r_actual_vm_work_and_slot_tables_once() {
    let d = Dir::new();
    d.fixture();
    let tr = Rc::new(RefCell::new(Vec::new()));
    let t = tr.clone();
    before();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            if let TestPoint::NativeDenseCholBeforeCommit {
                stage,
                counts,
                reserved_work,
                actual_capacity_bytes,
            } = pt
            {
                let slots = CAPTURE.with(|x| x.borrow().as_ref().unwrap().inner.quote.slots);
                assert_eq!((slots.jobs, slots.pins, slots.reservations), (1, 4, 1));
                let s = snap();
                assert!(s.live_pin_slots <= 4 && s.live_reservations <= 1);
                t.borrow_mut().push((
                    stage,
                    counts,
                    reserved_work,
                    actual_capacity_bytes,
                    s.work_spent,
                ));
            }
        }))
    });
    let s = call(&d, &NO).unwrap();
    let end = after();
    let t = tr.borrow();
    assert_eq!(t.len(), 3);
    assert!(s.contains("\"chol_factor_calls\":1") && s.contains("\"chol_solve_calls\":2"));
    assert_eq!(
        [t[0].0, t[1].0, t[2].0],
        [CholStageV1::Factor, CholStageV1::Solve, CholStageV1::Solve]
    );
    assert_eq!([t[0].2, t[1].2, t[2].2], [2278, 1961, 1961]);
    assert_eq!([t[0].4, t[1].4, t[2].4], [2314, 4275, 6236]);
    assert_eq!(t[0].3, [Some(24)]);
    assert_eq!(t[0].1.polls, 19);
    assert_eq!(t[0].1.pivots_completed, 2);
    assert_eq!(t[0].1.factor_cells_completed, 3);
    for i in [1, 2] {
        assert_eq!(t[i].3, [Some(32)]);
        assert_eq!(
            (
                t[i].1.polls,
                t[i].1.output_adopt_scan_words,
                t[i].1.output_adoptions
            ),
            (21, 4, 1)
        );
    }
    assert_eq!(
        (
            end.work_spent,
            end.payload_spent,
            end.accepted_allocations,
            end.peak_resident_bytes
        ),
        (6276, 96, 7, 216)
    );
}
// Append to the existing independent private ledger child before product tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CholAllocationCut {
    BeforeNative,
    AfterNative,
    Materialized,
    BeforePrepare,
    AfterPrepare,
}
#[inline(never)]
fn allocation_cut(role: NativeDenseCholRoleV1, cut: CholAllocationCut) {
    let (ctx, l) = context(4, 1, 100_000);
    let j = ctx.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let prior = if role == NativeDenseCholRoleV1::Output {
        Some((
            j.factor_native_dense_chol_v1(&a, 2, &NO).unwrap().0,
            j.import_f64(&B, &NO).unwrap().0,
        ))
    } else {
        None
    };
    let base = ctx.snapshot().unwrap();
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    let hit = Rc::new(Cell::new(false));
    let h = hit.clone();
    let drops = Rc::new(RefCell::new(Vec::new()));
    let dr = drops.clone();
    let observe = ctx.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            let event = match pt {
                TestPoint::NativeDenseCholBeforeNative { role, .. } => {
                    Some((role, CholAllocationCut::BeforeNative))
                }
                TestPoint::NativeDenseCholAfterNative { role, .. } => {
                    Some((role, CholAllocationCut::AfterNative))
                }
                TestPoint::NativeDenseCholAfterMaterialization { role } => {
                    Some((role, CholAllocationCut::Materialized))
                }
                TestPoint::NativeDenseCholBeforePrepare { role } => {
                    Some((role, CholAllocationCut::BeforePrepare))
                }
                TestPoint::NativeDenseCholAfterPrepare { role } => {
                    Some((role, CholAllocationCut::AfterPrepare))
                }
                TestPoint::NativeDenseCholAfterVecDrop { role, prepared } => {
                    let s = observe.snapshot().unwrap();
                    assert!(
                        s.pending_bytes > base.pending_bytes
                            && s.live_reservations > base.live_reservations
                    );
                    dr.borrow_mut().push((role, prepared));
                    None
                }
                _ => None,
            };
            if event == Some((role, cut)) {
                assert!(!h.replace(true));
                f.store(true, Ordering::SeqCst);
            }
        }))
    });
    let e = if let Some((f, b)) = &prior {
        j.solve_native_dense_chol_v1(&a, f, b, 2, &flag)
            .err()
            .unwrap()
    } else {
        j.factor_native_dense_chol_v1(&a, 2, &flag).err().unwrap()
    };
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert!(hit.get(), "{role:?}/{cut:?}");
    assert!(
        matches!(e.cause,NativeDenseCholCauseV1::Lower(q)if q.code=="R_CANCELLED")
            || matches!(e.cause,NativeDenseCholCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::Cancelled)
    );
    let paid = if prior.is_some() { 1961 } else { 2278 };
    assert_eq!(e.reserved_work, paid);
    let end = ctx.snapshot().unwrap();
    clean(base, end);
    assert_eq!(end.work_spent - base.work_spent, u128::from(paid));
    if cut != CholAllocationCut::BeforeNative {
        assert!(
            drops
                .borrow()
                .iter()
                .any(|(r, prepared)| *r == role
                    && (cut != CholAllocationCut::AfterPrepare || *prepared)),
            "{role:?}/{cut:?}"
        );
    }
}
#[test]
fn n7c1_r_real_alloc_prepare_drop_before_release() {
    for role in [NativeDenseCholRoleV1::Packed, NativeDenseCholRoleV1::Output] {
        for c in [
            CholAllocationCut::BeforeNative,
            CholAllocationCut::AfterNative,
            CholAllocationCut::Materialized,
            CholAllocationCut::BeforePrepare,
            CholAllocationCut::AfterPrepare,
        ] {
            allocation_cut(role, c);
        }
    }
}
#[test]
fn n7c1_r_partial_actual_adoption_scan_256_prefix() {
    let (ctx, l) = context(4, 1, 100_000);
    let j = ctx.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_chol_v1(&a, 2, &NO).unwrap();
    let b = j.import_f64(&[6.0; 258], &NO).unwrap().0;
    let base = ctx.snapshot().unwrap();
    let flag = Arc::new(AtomicBool::new(false));
    let set = flag.clone();
    let trace = Rc::new(RefCell::new(Vec::new()));
    let t = trace.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            if let TestPoint::NativeDenseCholBeforeAdoptChunk {
                offset,
                elements,
                counts,
            } = pt
            {
                t.borrow_mut().push((
                    offset,
                    elements,
                    counts.output_adopt_scan_words,
                    counts.output_adoptions,
                    counts.polls,
                ));
                if offset == 256 {
                    set.store(true, Ordering::SeqCst);
                }
            }
        }))
    });
    let e = j
        .solve_native_dense_chol_v1(&a, &f, &b, 129, &flag)
        .err()
        .unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    let r = trace.borrow();
    assert_eq!(r.len(), 2);
    assert_eq!((r[0].0, r[0].1, r[0].2, r[0].3), (0, 256, 0, 0));
    assert_eq!((r[1].0, r[1].1, r[1].2, r[1].3), (256, 2, 256, 0));
    assert_eq!(r[0].4, r[1].4);
    let NativeDenseCholCauseV1::Lower(q) = e.cause else {
        panic!("actual lower partial adoption prefix: {e:?}")
    };
    assert_eq!(
        (q.code, q.stage, q.phase, q.physical_word),
        (
            "R_CANCELLED",
            CholStageV1::Solve,
            CholPhaseV1::BeforeAdoptX,
            Some(256)
        )
    );
    assert_eq!(
        (
            q.counts_prefix.output_adopt_scan_words,
            q.counts_prefix.output_adoptions,
            q.counts_prefix.polls
        ),
        (256, 0, r[1].4)
    );
    assert_eq!(e.reserved_work, 20377);
    let end = ctx.snapshot().unwrap();
    clean(base, end);
    assert_eq!(end.work_spent - base.work_spent, 20377);
}
#[test]
fn n7c1_r_actual_single_reservation_slot_pressure() {
    let (ctx, l) = context(4, 1, 100_000);
    let j = ctx.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let hold = j.reserve_host(8, 0, &NO).unwrap();
    let base = ctx.snapshot().unwrap();
    assert_eq!(base.live_reservations, 1);
    let e = j.factor_native_dense_chol_v1(&a, 2, &NO).err().unwrap();
    assert!(
        matches!(e.cause,NativeDenseCholCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::MetadataLimit&&error.dimension==Some(ResourceLedgerDimensionV1::ReservationSlots))
    );
    assert_eq!(e.reserved_work, 0);
    let end = ctx.snapshot().unwrap();
    clean(base, end);
    assert_eq!(
        (end.work_spent, end.allocator_attempts),
        (base.work_spent, base.allocator_attempts)
    );
    drop(hold);
    assert_eq!(ctx.snapshot().unwrap().live_reservations, 0);
}
