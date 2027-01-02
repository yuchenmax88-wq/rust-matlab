//! Actual calc-to-ledger CSC validation and SpMV paid hooks.
use super::*;
use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static SEQ: AtomicU64 = AtomicU64::new(0);
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n7a1-r-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn path(&self, n: &str) -> PathBuf {
        self.0.join(n)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
const PTR: [u64; 5] = [0, 2, 2, 3, 5];
const ROW: [u64; 5] = [0, 2, 1, 0, 2];
const VAL: [f64; 5] = [2., -1., 3., 4., 0.5];
fn csc(p: &Path, ptr: &[u64], row: &[u64], val: &[f64]) {
    let mut b = b"NVCSC001".to_vec();
    for x in [3, 4, 5]
        .into_iter()
        .chain(ptr.iter().copied())
        .chain(row.iter().copied())
        .chain(val.iter().map(|v| v.to_bits()))
    {
        b.extend(x.to_le_bytes());
    }
    std::fs::write(p, b).unwrap();
}
fn dense(p: &Path) {
    let mut b = b"NVDENSE1".to_vec();
    for x in [4u64, 1]
        .into_iter()
        .chain([1.0f64, 2., -1., 4.].map(f64::to_bits))
    {
        b.extend(x.to_le_bytes());
    }
    std::fs::write(p, b).unwrap();
}
fn limits(resident: u64, work: u128, payload: u64) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: resident,
        work_credits: work,
        payload_bytes: payload,
        disk_bytes: 0,
        workers: 1,
    }
}
thread_local! {static CAPTURE:RefCell<Option<ResourceContextV1>>=const{RefCell::new(None)};}
fn capture(c: &ResourceContextV1) {
    CAPTURE.with(|x| {
        assert!(x.borrow().is_none());
        *x.borrow_mut() = Some(c.clone());
    });
}
fn before() {
    TEST_NATIVE_CSC_CALC_CONTEXT_PROBE.with(|x| {
        assert!(x.borrow().is_none());
        *x.borrow_mut() = Some(capture);
    });
}
fn after() -> ResourceContextSnapshotV1 {
    TEST_NATIVE_CSC_CALC_CONTEXT_PROBE.with(|x| *x.borrow_mut() = None);
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    let c = CAPTURE.with(|x| x.borrow_mut().take().unwrap());
    let s = c.snapshot().unwrap();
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
fn work() -> u128 {
    CAPTURE.with(|x| x.borrow().as_ref().unwrap().snapshot().unwrap().work_spent)
}
// Exercise the exact typed public error, without an extra allocation.
#[allow(clippy::result_large_err)]
fn call(
    a: &Path,
    b: &Path,
    code: &str,
    flag: &AtomicBool,
) -> Result<String, crate::runtime_experimental::CalcDiagnostic> {
    crate::runtime_experimental::calc_native_inputs_json(
        code,
        Some("y"),
        &[("A", a), ("B", a), ("b", b)],
        None,
        limits(1024, 10000, 1024),
        flag,
    )
}
#[test]
fn n7a1_r_actual_vm_validation_reads_and_two_spmv() {
    let d = Dir::new();
    let (a, b) = (d.path("A"), d.path("b"));
    csc(&a, &PTR, &ROW, &VAL);
    dense(&b);
    let counts = Rc::new(RefCell::new([0u64; 10]));
    let c = counts.clone();
    let paid = Rc::new(RefCell::new([0u128; 2]));
    let w = paid.clone();
    before();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |point| match point {
            TestPoint::CscBeforeView => c.borrow_mut()[0] += 1,
            TestPoint::CscActualRead { .. } => c.borrow_mut()[1] += 1,
            TestPoint::CscBeforeData { work, .. } => w.borrow_mut()[0] += work,
            TestPoint::ActualSpmvInit { elems, .. } => c.borrow_mut()[2] += elems,
            TestPoint::ActualSpmvX { .. } => c.borrow_mut()[3] += 1,
            TestPoint::ActualSpmvPtr { .. } => c.borrow_mut()[4] += 1,
            TestPoint::ActualSpmvRow { .. } => c.borrow_mut()[5] += 1,
            TestPoint::ActualSpmvValue { .. } => c.borrow_mut()[6] += 1,
            TestPoint::ActualSpmvOutputRead { .. } => c.borrow_mut()[7] += 1,
            TestPoint::ActualSpmvOutputWrite { .. } => c.borrow_mut()[8] += 1,
            TestPoint::SpmvBeforeInitData { work, .. }
            | TestPoint::SpmvBeforeColumnData { work, .. }
            | TestPoint::SpmvBeforeEntriesData { work, .. } => w.borrow_mut()[1] += work,
            TestPoint::NativePhysicsBeforeFileEof { offset: 152 } => c.borrow_mut()[9] += 1,
            _ => {}
        }))
    });
    let t = call(&a, &b, "Alias=A;x=spmv(Alias,b);y=spmv(B,b);", &NO).unwrap();
    let s = after();
    assert!(t.contains("\"spmv_calls\":2"));
    assert_eq!(*counts.borrow(), [1, 19, 6, 8, 8, 10, 10, 10, 10, 1]);
    assert_eq!(*paid.borrow(), [34, 102]);
    assert_eq!(
        (
            s.accepted_allocations,
            s.peak_resident_bytes,
            s.work_spent,
            s.payload_spent
        ),
        (6, 200, 186, 152)
    );
}
#[derive(Clone, Copy)]
enum Cut {
    Ingress(u64),
    Eof,
    Validate(u64),
    View,
    SpInit(u64),
    SpColumn(u64, u64),
    SpEntries(u64, u64),
    Commit(u64),
}
// For cancellation before paid chunk, exact ledger work is the observed pre-cut value.
// For ingress callbacks already paid, no read or later authorization after flag.
#[inline(never)]
fn cut_case(a: &Path, b: &Path, cut: Cut) {
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    let hit = Rc::new(Cell::new(false));
    let h = hit.clone();
    let prefix = Rc::new(Cell::new(0u128));
    let p = prefix.clone();
    let later = Rc::new(Cell::new(0u64));
    let lt = later.clone();
    let v = Rc::new(Cell::new(0u64));
    let sc = Rc::new(Cell::new(0u64));
    let commits = Rc::new(Cell::new(0u64));
    before();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |point| {
            let mut found = false;
            match point {
                TestPoint::NativePhysicsBeforeFileRead { offset, .. } => {
                    found = matches!(cut,Cut::Ingress(k) if k==offset)
                }
                TestPoint::NativePhysicsBeforeFileEof { offset: 152 } => {
                    found = matches!(cut, Cut::Eof)
                }
                TestPoint::CscBeforeChunk { .. } => {
                    let n = v.get();
                    v.set(n + 1);
                    found = matches!(cut,Cut::Validate(k) if k==n)
                }
                TestPoint::CscBeforeView => found = matches!(cut, Cut::View),
                TestPoint::SpmvBeforeInit { .. } => {
                    let n = sc.get();
                    sc.set(n + 1);
                    found = matches!(cut,Cut::SpInit(k) if k==n)
                }
                TestPoint::SpmvBeforeColumn { column, .. } => {
                    found = matches!(cut,Cut::SpColumn(n,k) if n+1==sc.get()&&k==column)
                }
                TestPoint::SpmvBeforeEntries { first_slot, .. } => {
                    found = matches!(cut,Cut::SpEntries(n,k) if n+1==sc.get()&&k==first_slot)
                }
                TestPoint::BeforeCommit => {
                    let n = commits.get();
                    commits.set(n + 1);
                    found = matches!(cut,Cut::Commit(k) if k==n);
                }
                TestPoint::CscActualRead { .. }
                | TestPoint::ActualSpmvInit { .. }
                | TestPoint::ActualSpmvX { .. }
                | TestPoint::ActualSpmvPtr { .. }
                | TestPoint::ActualSpmvRow { .. }
                | TestPoint::ActualSpmvValue { .. }
                | TestPoint::ActualSpmvOutputRead { .. }
                | TestPoint::ActualSpmvOutputWrite { .. }
                    if f.load(Ordering::SeqCst) =>
                {
                    lt.set(lt.get() + 1);
                }
                _ => {}
            }
            if found && !h.get() {
                p.set(work());
                h.set(true);
                f.store(true, Ordering::SeqCst);
            }
        }))
    });
    let e = call(a, b, "Alias=A;x=spmv(Alias,b);y=spmv(B,b);", &flag).unwrap_err();
    let s = after();
    assert!(hit.get());
    assert_eq!(e.code, "R_CANCELLED");
    assert_eq!(later.get(), 0);
    assert_eq!(s.work_spent, prefix.get());
    // No synthetic successful JSON or retained owner; consumed real paid prefix remains.
}
#[test]
fn n7a1_r_real_ingress_validation_spmv_cancel_prefixes() {
    let d = Dir::new();
    let (a, b) = (d.path("A"), d.path("b"));
    csc(&a, &PTR, &ROW, &VAL);
    dense(&b);
    for cut in [
        Cut::Ingress(32),
        Cut::Ingress(72),
        Cut::Ingress(112),
        Cut::Eof,
        Cut::View,
    ] {
        cut_case(&a, &b, cut);
    }
    // 1 pointer chunk,4 column ends,3 occupied row chunks,1 value chunk =9 real paid chunks.
    for k in 0..9 {
        cut_case(&a, &b, Cut::Validate(k));
    }
    for n in 0..2 {
        cut_case(&a, &b, Cut::SpInit(n));
        for k in 0..4 {
            cut_case(&a, &b, Cut::SpColumn(n, k));
        }
        for k in [0, 2, 3] {
            cut_case(&a, &b, Cut::SpEntries(n, k));
        }
    }
    // Six real numeric owner commits, zero-based. Last two are the actual SpMV outputs.
    for k in 0..6 {
        cut_case(&a, &b, Cut::Commit(k));
    }
}
fn small_context(pins: u32) -> (ResourceContextV1, ResourceLimitsV1) {
    let l = limits(1024, 10000, 1024);
    let slots = LedgerSlotsV1 {
        jobs: 2,
        owners: 12,
        reservations: 4,
        pins,
        metadata_bytes: u64::MAX,
    };
    (
        create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(ResourceLimitsV1 { workers: 2, ..l }),
            slots,
            &NO,
        )
        .unwrap(),
        l,
    )
}
#[test]
fn n7a1_r_actual_sealed_csc_share_repin_auth_no_rescan() {
    let (c, l) = small_context(4);
    let j = c.open_job(l, &NO).unwrap();
    let other = c.open_job(l, &NO).unwrap();
    let (d, _) = small_context(4);
    let foreign = d.open_job(l, &NO).unwrap();
    let (tracked, desc, ptr, rows, vals) = {
        let p = j.import_u64(&PTR, &NO).unwrap().0;
        let r = j.import_u64(&ROW, &NO).unwrap().0;
        let v = j.import_f64(&VAL, &NO).unwrap().0;
        let view = j
            .validate_csc(CscShapeV1 { rows: 3, cols: 4 }, &p, &r, &v, &NO)
            .unwrap();
        (
            view.share(),
            view.descriptor(),
            view.col_ptr().as_ptr(),
            view.row_idx().as_ptr(),
            view.values().as_ptr(),
        )
    };
    let before = c.snapshot().unwrap();
    assert_eq!(
        (
            before.live_owners,
            before.live_pin_slots,
            before.committed_bytes
        ),
        (3, 0, 120)
    );
    assert_eq!(tracked.descriptor(), desc);
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(|point| {
            if matches!(
                point,
                TestPoint::CscActualRead { .. } | TestPoint::CscBeforeView
            ) {
                panic!("sealed re-pin must not revalidate")
            }
        }))
    });
    let same = j.pin_canonical_csc(&tracked, &NO).unwrap();
    let view = same.view();
    assert_eq!(view.descriptor(), desc);
    assert!(view.share().same_owner(&tracked));
    assert_eq!(
        (
            view.col_ptr().as_ptr(),
            view.row_idx().as_ptr(),
            view.values().as_ptr()
        ),
        (ptr, rows, vals)
    );
    assert_eq!(c.snapshot().unwrap().live_pin_slots, 3);
    drop(same);
    assert!(
        matches!(other.pin_canonical_csc(&tracked,&NO).err().unwrap(),CscErrorV1::Input(e)if e.code==CscInputCodeV1::WrongJob)
    );
    assert!(
        matches!(foreign.pin_canonical_csc(&tracked,&NO).err().unwrap(),CscErrorV1::Input(e)if e.code==CscInputCodeV1::ForeignContext)
    );
    assert!(
        matches!(j.pin_canonical_csc(&tracked,&AtomicBool::new(true)).err().unwrap(),CscErrorV1::Ledger(e)if e.code==ResourceLedgerCodeV1::Cancelled)
    );
    let after = c.snapshot().unwrap();
    assert_eq!(
        (
            after.work_spent,
            after.payload_spent,
            after.live_owners,
            after.live_pin_slots,
            after.committed_bytes
        ),
        (before.work_spent, before.payload_spent, 3, 0, 120)
    );
    let b = j.import_f64(&[1.], &NO).unwrap().0;
    let second = j.import_f64(&[2.], &NO).unwrap().0;
    let pressure = c.snapshot().unwrap();
    assert_eq!(pressure.live_pin_slots, 2);
    let e = j.pin_canonical_csc(&tracked, &NO).err().unwrap();
    assert!(
        matches!(e,CscErrorV1::Ledger(e)if e.code==ResourceLedgerCodeV1::MetadataLimit&&e.dimension==Some(ResourceLedgerDimensionV1::PinSlots))
    );
    let post = c.snapshot().unwrap();
    assert_eq!(
        (
            post.work_spent,
            post.payload_spent,
            post.live_pin_slots,
            post.live_owners,
            post.pending_bytes
        ),
        (
            pressure.work_spent,
            pressure.payload_spent,
            pressure.live_pin_slots,
            pressure.live_owners,
            pressure.pending_bytes
        )
    );
    drop(second);
    drop(b);
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    drop(tracked);
    assert_eq!(c.snapshot().unwrap().live_owners, 0);
}
#[test]
fn n7a1_r_old_dense_metadata_shell_exact() {
    let l = limits(1024, 1000, 1024);
    let slots = LedgerSlotsV1 {
        jobs: 1,
        owners: 2,
        reservations: 1,
        pins: 2,
        metadata_bytes: u64::MAX,
    };
    let q = quote_native_program_context_v1(ResourceRequestV1::ExplicitV1(l), slots).unwrap();
    assert_eq!(q.metadata.shell_bytes, 16384);
    assert_eq!(
        q.metadata.metadata_bytes,
        q.metadata.table_bytes + 16384 + 512
    );
}
