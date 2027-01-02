//! Independent actual factor reuse/paid cuts, preregistered against N7a1.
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
            "ruat-n7a2-r-{}-{}",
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
const PTR: [u64; 3] = [0, 2, 4];
const ROW: [u64; 4] = [0, 1, 0, 1];
const VAL: [f64; 4] = [1., 1., 2., 1.];
const CODE: &str =
    "F=csc_lu(A,4,1,0); G=F; A2=A; x=csc_solve(A2,G,b,1,0); y=csc_solve(A,F,c,1,0); out=x+y;";
fn file(p: &Path, tag: &[u8], words: impl IntoIterator<Item = u64>) {
    let mut bytes = tag.to_vec();
    for w in words {
        bytes.extend(w.to_le_bytes());
    }
    std::fs::write(p, bytes).unwrap();
}
fn fixture(d: &Dir) {
    file(
        &d.path("A"),
        b"NVCSC001",
        [2, 2, 4]
            .into_iter()
            .chain(PTR)
            .chain(ROW)
            .chain(VAL.map(f64::to_bits)),
    );
    for (name, a) in [("b", [3.0f64, 2.]), ("c", [0.0f64, 1.])] {
        file(
            &d.path(name),
            b"NVDENSE1",
            [2, 1].into_iter().chain(a.map(f64::to_bits)),
        );
    }
}
fn limits(work: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 4096,
        work_credits: work,
        payload_bytes: 1024,
        disk_bytes: 0,
        workers: 1,
    }
}
fn context(pins: u32, reservations: u32, work: u128) -> (ResourceContextV1, ResourceLimitsV1) {
    let l = limits(work);
    let c = create_resource_context_v1(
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
    .unwrap();
    (c, l)
}
fn policy(cert: bool) -> NativeCscLuPolicyV1 {
    NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: if cert {
            NativeCscLuProfileV1::CertifiedPivots
        } else {
            NativeCscLuProfileV1::OrdinaryF64
        },
        scaling: NativeCscLuScalingV1::None,
        fill_slots: 4,
    }
}
fn sp() -> NativeCscLuSolvePolicyV1 {
    NativeCscLuSolvePolicyV1 {
        audit: NativeCscLuAuditV1::ExactComponentwise,
        relative_tolerance_bits: 0,
    }
}
thread_local! { static CAPTURE:RefCell<Option<ResourceContextV1>>=const{RefCell::new(None)}; }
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
fn snap() -> ResourceContextSnapshotV1 {
    CAPTURE.with(|x| x.borrow().as_ref().unwrap().snapshot().unwrap())
}
fn after() -> ResourceContextSnapshotV1 {
    TEST_NATIVE_CSC_CALC_CONTEXT_PROBE.with(|x| *x.borrow_mut() = None);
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
    work: u128,
    flag: &AtomicBool,
) -> Result<String, crate::runtime_experimental::CalcDiagnostic> {
    crate::runtime_experimental::calc_native_inputs_json(
        code,
        Some("out"),
        &[
            ("A", &d.path("A")),
            ("b", &d.path("b")),
            ("c", &d.path("c")),
        ],
        None,
        limits(work),
        flag,
    )
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Seen {
    factor: bool,
    work: crate::resource_context_v1::ledger_v1::work_prepay::WorkPrepayReceiptV1,
}
fn trace(c: Rc<RefCell<Vec<Seen>>>) {
    TEST_PROBE.with(|x| {
        *x.borrow_mut() = Some(Box::new(move |p| {
            if let TestPoint::NativeCscLuBeforeCommit { factor, work } = p {
                c.borrow_mut().push(Seen { factor, work });
            }
        }))
    });
}
#[inline(never)]
fn direct(cert: bool) -> Vec<Seen> {
    let (c, l) = context(7, if cert { 4 } else { 3 }, 100_000);
    let j = c.open_job(l, &NO).unwrap();
    let out = Rc::new(RefCell::new(Vec::new()));
    trace(out.clone());
    let p = j.import_u64(&PTR, &NO).unwrap().0;
    let r = j.import_u64(&ROW, &NO).unwrap().0;
    let v = j.import_f64(&VAL, &NO).unwrap().0;
    let a = j
        .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &r, &v, &NO)
        .unwrap();
    let b = j.import_f64(&[3., 2.], &NO).unwrap().0;
    let c_rhs = j.import_f64(&[0., 1.], &NO).unwrap().0;
    // Release the second RHS pin while the first solve is active.
    let c_shared = c_rhs.share();
    drop(c_rhs);
    let (f, fr) = j.factor_native_csc_lu_v1(&a, policy(cert), &NO).unwrap();
    assert_eq!(fr.lengths, [24, 4, 8, if cert { 8 } else { 0 }]);
    let f_shared = f.share();
    let d = f.descriptor();
    drop(f);
    let f = j.pin_native_csc_lu_factor(&f_shared, &NO).unwrap();
    let (x, xr) = j.solve_native_csc_lu_v1(&a, &f, &b, sp(), &NO).unwrap();
    assert_eq!(x.as_slice(), &[1., 1.]);
    assert_eq!(xr.factor, d);
    assert_eq!(xr.lengths, [2, 13]);
    drop(x);
    drop(b);
    drop(f);
    let f = j.pin_native_csc_lu_factor(&f_shared, &NO).unwrap();
    let rhs = j.pin_f64(&c_shared, &NO).unwrap();
    let (y, yr) = j.solve_native_csc_lu_v1(&a, &f, &rhs, sp(), &NO).unwrap();
    assert_eq!(y.as_slice(), &[2., -1.]);
    assert_eq!(yr.factor, d);
    TEST_PROBE.with(|x| *x.borrow_mut() = None);
    out.borrow().clone()
}
#[test]
fn n7a2_r_actual_lower_same_three_paid_receipts_and_cleanup() {
    let d = Dir::new();
    fixture(&d);
    for cert in [false, true] {
        let expected = direct(cert);
        assert_eq!(expected.len(), 3);
        assert_eq!(
            expected.iter().map(|w| w.factor).collect::<Vec<_>>(),
            [true, false, false]
        );
        let out = Rc::new(RefCell::new(Vec::new()));
        before();
        trace(out.clone());
        let code = if cert {
            CODE.to_string()
        } else {
            CODE.replace("A,4,1,0", "A,4,0,0")
        };
        let s = call(&d, &code, 100_000, &NO).unwrap();
        let end = after();
        assert_eq!(*out.borrow(), expected);
        assert!(s.contains("\"factor_calls\":1"));
        assert!(s.contains("\"solve_calls\":2"));
        let paid = expected.iter().map(|x| x.work.prepaid).sum::<u128>();
        // Input+semantic source work is 50+12; 2-element add and presentation paid separately.
        assert!(end.work_spent > paid);
        assert_eq!(end.payload_spent, 120);
        assert_eq!(end.accepted_allocations, if cert { 14 } else { 13 });
    }
}
#[inline(never)]
fn cut(d: &Dir, target_commit: u64, at_action: bool) {
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    let hit = Rc::new(Cell::new(None));
    let h = hit.clone();
    let commits = Rc::new(Cell::new(0u64));
    let cc = commits.clone();
    before();
    TEST_PROBE.with(|x| {
        *x.borrow_mut() = Some(Box::new(move |p| {
            let found = match p {
                TestPoint::NativeCscLuBeforeCommit { .. } => {
                    let k = cc.get();
                    cc.set(k + 1);
                    !at_action && k == target_commit
                }
                TestPoint::NativeCscLuAfterAction {
                    stage: NativeCscLuStageV1::Metadata,
                    ..
                } => at_action && cc.get() == target_commit,
                _ => false,
            };
            if found && h.get().is_none() {
                h.set(Some(snap().work_spent));
                f.store(true, Ordering::SeqCst);
            }
        }))
    });
    let e = call(d, CODE, 100_000, &flag).unwrap_err();
    let s = after();
    assert_eq!(e.code, "R_CANCELLED");
    assert_eq!(s.work_spent, hit.get().unwrap());
    assert_eq!(commits.get(), target_commit + u64::from(!at_action));
    let js = e.json();
    assert!(js.contains("\"lu_detail\":"));
    assert!(js.contains(&format!(
        "\"factor_calls\":{}",
        u64::from(target_commit > 0)
    )));
    assert!(js.contains(&format!(
        "\"solve_calls\":{}",
        target_commit.saturating_sub(1)
    )));
}
#[test]
fn n7a2_r_actual_six_paid_cuts() {
    let d = Dir::new();
    fixture(&d);
    for i in 0..3 {
        for action in [true, false] {
            cut(&d, i, action);
        }
    }
}
#[test]
fn n7a2_r_actual_sealed_factor_repin_and_partial_pressure() {
    let (c, l) = context(5, 4, 100_000);
    let j = c.open_job(l, &NO).unwrap();
    let other = c.open_job(l, &NO).unwrap();
    let (foreign_ctx, _) = context(5, 4, 100_000);
    let foreign = foreign_ctx.open_job(l, &NO).unwrap();
    let (source, tracked, desc, ip, vp) = {
        let p = j.import_u64(&PTR, &NO).unwrap().0;
        let r = j.import_u64(&ROW, &NO).unwrap().0;
        let v = j.import_f64(&VAL, &NO).unwrap().0;
        let a = j
            .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &r, &v, &NO)
            .unwrap();
        let (f, _) = j.factor_native_csc_lu_v1(&a, policy(true), &NO).unwrap();
        (
            a.share(),
            f.share(),
            f.descriptor(),
            f.index_words().as_ptr(),
            f.factor_values().as_ptr(),
        )
    };
    let alias = tracked.clone();
    assert!(alias.same_owner(&tracked));
    let before = c.snapshot().unwrap();
    assert_eq!(
        (
            before.live_owners,
            before.live_pin_slots,
            before.committed_bytes
        ),
        (5, 0, 312)
    );
    TEST_PROBE.with(|x| {
        *x.borrow_mut() = Some(Box::new(|p| {
            assert!(!matches!(
                p,
                TestPoint::NativeCscLuAfterAction { .. }
                    | TestPoint::CscActualRead { .. }
                    | TestPoint::CscBeforeView
            ));
        }))
    });
    let t = j.pin_native_csc_lu_factor(&alias, &NO).unwrap();
    assert_eq!(t.descriptor(), desc);
    assert_eq!(
        (t.index_words().as_ptr(), t.factor_values().as_ptr()),
        (ip, vp)
    );
    assert_eq!(c.snapshot().unwrap().live_pin_slots, 2);
    drop(t);
    for (job, kind) in [
        (&other, NativeCscLuFailureCodeV1::WrongJob),
        (&foreign, NativeCscLuFailureCodeV1::ForeignContext),
    ] {
        let e = job.pin_native_csc_lu_factor(&tracked, &NO).err().unwrap();
        assert!(matches!(e.cause,NativeCscLuCauseV1::Input{code,..}if code==kind));
        assert_eq!(e.work, WorkPrepayReceiptV1::default());
    }
    let e = j
        .pin_native_csc_lu_factor(&tracked, &AtomicBool::new(true))
        .err()
        .unwrap();
    assert!(
        matches!(e.cause,NativeCscLuCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::Cancelled)
    );
    assert_eq!(c.snapshot().unwrap(), before);
    let a = j.pin_canonical_csc(&source, &NO).unwrap();
    let b = j.import_f64(&[1.], &NO).unwrap().0;
    let pressure = c.snapshot().unwrap();
    assert_eq!(pressure.live_pin_slots, 4);
    let e = j.pin_native_csc_lu_factor(&tracked, &NO).err().unwrap();
    assert!(
        matches!(e.cause,NativeCscLuCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::MetadataLimit&&error.dimension==Some(ResourceLedgerDimensionV1::PinSlots))
    );
    assert_eq!(c.snapshot().unwrap(), pressure);
    drop(b);
    drop(a);
    drop(alias);
    drop(tracked);
    drop(source);
    TEST_PROBE.with(|x| *x.borrow_mut() = None);
    assert_eq!(c.snapshot().unwrap().live_owners, 0);
}
#[test]
fn n7a2_r_actual_wrong_source_after_first_solve_and_work_cut() {
    let d = Dir::new();
    fixture(&d);
    std::fs::copy(d.path("A"), d.path("B-distinct-source.csc")).unwrap();
    before();
    let e = crate::runtime_experimental::calc_native_inputs_json(
        "F=csc_lu(A,4,1,0); x=csc_solve(A,F,b,1,0); out=csc_solve(B,F,c,1,0);",
        Some("out"),
        &[
            ("A", &d.path("A")),
            ("B", &d.path("B-distinct-source.csc")),
            ("b", &d.path("b")),
            ("c", &d.path("c")),
        ],
        None,
        limits(100_000),
        &NO,
    )
    .unwrap_err();
    let end = after();
    assert_eq!(e.code, "R_NATIVE_CSC_LU");
    let js = e.json();
    for needle in [
        "\"operation\":\"solve\"",
        "\"factor_calls\":1",
        "\"solve_calls\":1",
        "\"stage\":\"bind\"",
        "\"code\":\"wrong_source\"",
        "\"prepaid\":0",
        "\"authorized\":0",
    ] {
        assert!(js.contains(needle), "{needle}: {js}");
    }
    assert_eq!(end.accepted_allocations, 14); // 8 inputs + 4 factor + 2 first solve
    // Actual factor and first solve paid prefix determined from direct operation;
    // a deliberately short remaining allowance cannot finish second solve.
    let tr = direct(true);
    let source_paid = 62u128;
    let full_prefix = source_paid + tr[0].work.prepaid + tr[1].work.prepaid;
    let cap = full_prefix + tr[2].work.authorized - 1;
    before();
    let e = call(&d, CODE, cap, &NO).unwrap_err();
    let end = after();
    let js = e.json();
    assert!(js.contains("\"operation\":\"solve\""), "{js}");
    assert!(
        js.contains("\"factor_calls\":1") && js.contains("\"solve_calls\":1"),
        "{js}"
    );
    assert!(end.work_spent <= cap && end.work_spent >= full_prefix);
    assert!(js.contains("\"kind\":\"ledger\""), "{js}");
}
// Append inside n7a2_primary_lu_paid_boundary_r.rs (same actual context probe).
#[test]
fn n7a2_r_actual_vm_reservation_and_pin_tables() {
    let d = Dir::new();
    fixture(&d);
    for cert in [false, true] {
        let max = Rc::new(RefCell::new([0u32; 3]));
        let m = max.clone();
        let ordinal = Rc::new(Cell::new(0usize));
        let o = ordinal.clone();
        let seen_slots = Rc::new(Cell::new(None));
        let actual = seen_slots.clone();
        before();
        TEST_PROBE.with(|p| {
            *p.borrow_mut() = Some(Box::new(move |pt| {
                if matches!(pt, TestPoint::NativeCscLuAfterAction { .. }) {
                    let (slots, s) = CAPTURE.with(|x| {
                        let c = x.borrow();
                        let c = c.as_ref().unwrap();
                        (c.inner.quote.slots, c.snapshot().unwrap())
                    });
                    actual.set(Some(slots));
                    let k = o.get();
                    assert!(k < 3);
                    let mut m = m.borrow_mut();
                    m[k] = m[k].max(s.live_reservations);
                    assert!(s.live_pin_slots <= slots.pins);
                } else if matches!(pt, TestPoint::NativeCscLuBeforeCommit { .. }) {
                    o.set(o.get() + 1);
                }
            }))
        });
        let code = if cert {
            CODE.to_string()
        } else {
            CODE.replace("A,4,1,0", "A,4,0,0")
        };
        let r = call(&d, &code, 100_000, &NO);
        assert!(r.is_ok(), "{r:?}");
        after();
        let slots = seen_slots.get().unwrap();
        assert_eq!(
            (slots.jobs, slots.pins, slots.reservations),
            (1, 7, if cert { 4 } else { 3 })
        );
        assert_eq!(*max.borrow(), [if cert { 4 } else { 3 }, 2, 2]);
        assert_eq!(ordinal.get(), 3);
    }
}
