use super::*;
use std::sync::atomic::AtomicUsize;
#[allow(dead_code)] // Shared independent fixture schema; solve tests use a subset.
struct Case {
    name: &'static str,
    n: u64,
    f: u64,
    u: u128,
    ptr: &'static [u64],
    rows: &'static [u64],
    values: &'static [f64],
    p: &'static [u64],
    q: &'static [u64],
    lptr: &'static [u64],
    lrows: &'static [u64],
    lengths: [u64; 10],
    stage_words: [u128; 4],
    live_words: [u64; 8],
    peak_words: u64,
    final_words: u64,
}
include!("case-table.rs");
struct RhsCase {
    name: &'static str,
    p: u64,
    w: u128,
    rhs: &'static [f64],
    x: &'static [f64],
}
include!("rhs-table.rs");
const WIDTHS: [ContextSparseIndexWidthV1; 2] = [
    ContextSparseIndexWidthV1::CompactU32,
    ContextSparseIndexWidthV1::WideU64,
];
fn z() -> AtomicBool {
    AtomicBool::new(false)
}
fn lim(r: u64, w: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: r,
        disk_bytes: 0,
        workers: 2,
    }
}
fn slots(pins: u32) -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 24,
        reservations: 12,
        pins,
        metadata_bytes: u64::MAX,
    }
}
fn ctx(r: u64, w: u128, pins: u32) -> ResourceContextV1 {
    create_resource_context_v1(ResourceRequestV1::ExplicitV1(lim(r, w)), slots(pins), &z()).unwrap()
}
fn job(c: &ResourceContextV1, r: u64, w: u128) -> JobBudgetV1 {
    let mut l = lim(r, w);
    l.workers = 1;
    c.open_job(l, &z()).unwrap()
}
fn shape(n: u64) -> CscShapeV1 {
    CscShapeV1 { rows: n, cols: n }
}
fn factor_raw(
    j: &JobBudgetV1,
    n: u64,
    ptr: &[u64],
    rows: &[u64],
    v: &[f64],
    perm: Option<&[u64]>,
    width: ContextSparseIndexWidthV1,
) -> TrackedContextSparseLltFactorV1 {
    let p = j.import_u64(ptr, &z()).unwrap().0;
    let r = j.import_u64(rows, &z()).unwrap().0;
    let v = j.import_f64(v, &z()).unwrap().0;
    let view = j.validate_csc(shape(n), &p, &r, &v, &z()).unwrap();
    let pl = if let Some(p) = perm {
        let q = j.import_u64(p, &z()).unwrap().0;
        j.analyze_sparse_symbolic(
            &view,
            ContextSparseOrderV1::Provided(&q),
            width,
            None,
            None,
            &z(),
        )
        .unwrap()
        .0
    } else {
        j.analyze_sparse_symbolic(
            &view,
            ContextSparseOrderV1::Natural,
            width,
            None,
            None,
            &z(),
        )
        .unwrap()
        .0
    };
    let pn = j.pin_sparse_symbolic(&pl, &z()).unwrap();
    j.factor_sparse_llt(&view, &pn, &z()).unwrap().0
}
fn factor(
    j: &JobBudgetV1,
    a: &Case,
    width: ContextSparseIndexWidthV1,
) -> TrackedContextSparseLltFactorV1 {
    factor_raw(
        j,
        a.n,
        a.ptr,
        a.rows,
        a.values,
        if a.name.contains("reorder") || a.name.contains("leaves") {
            Some(a.p)
        } else {
            None
        },
        width,
    )
}
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| {
            p.replace(None);
        });
        TEST_RESERVE_EXTRA.with(|q| q.set(0));
    }
}
fn probe(f: impl FnMut(TestPoint) + 'static) -> Guard {
    TEST_PROBE.with(|p| {
        assert!(p.borrow().is_none());
        p.replace(Some(Box::new(f)));
    });
    Guard
}
fn site(e: TestPoint) -> bool {
    matches!(
        e,
        TestPoint::AfterReservation
            | TestPoint::BeforeNative
            | TestPoint::F64AfterNative { .. }
            | TestPoint::AfterMaterialization
            | TestPoint::BeforeOwnerShell
            | TestPoint::BeforeCommit
            | TestPoint::AfterCommit
            | TestPoint::ContextSolveBeforeCoreCharge { .. }
            | TestPoint::ContextSolveAfterCoreCharge { .. }
            | TestPoint::ContextSolveAfterCoreWrite { .. }
    )
}
fn clean(c: &ResourceContextV1, b: ResourceContextSnapshotV1) {
    let a = c.snapshot().unwrap();
    assert_eq!(a.committed_bytes, b.committed_bytes);
    assert_eq!(a.live_owners, b.live_owners);
    assert_eq!(a.live_pin_slots, b.live_pin_slots);
    assert_eq!(a.live_reservations, 0);
    assert_eq!(a.pending_bytes, 0);
}
#[test]
fn s4_resource_public_actual_multi_rhs_and_output_owner() {
    for a in CASES {
        let q = RHS_CASES.iter().find(|x| x.name == a.name).unwrap();
        for width in WIDTHS {
            let c = ctx(300000, 1_000_000, 40);
            assert_eq!(c.metadata_quote().shell_bytes, 8192);
            let j = job(&c, 300000, 1_000_000);
            let f = factor(&j, a, width);
            let d = f.descriptor();
            let fp = j.pin_sparse_llt(&f, &z()).unwrap();
            let rhs = j.import_f64(q.rhs, &z()).unwrap().0;
            let wr = Arc::downgrade(&rhs.owner.inner);
            let b = c.snapshot().unwrap();
            assert_eq!(
                b.committed_bytes as u128,
                d.distinct_backing_bytes + rhs.owner.inner.capacity as u128
            );
            let trace = Arc::new(Mutex::new(Vec::new()));
            let t = Arc::clone(&trace);
            let c2 = c.clone();
            let g = probe(move |e| {
                if site(e) {
                    t.lock().unwrap().push((e, c2.snapshot().unwrap()));
                }
            });
            let (out, rr) = j.solve_sparse_llt(&fp, &rhs, [a.n, q.p], &z()).unwrap();
            drop(g);
            let n = a.n * q.p;
            assert_eq!(rr.shape, [a.n, q.p]);
            assert_eq!(rr.requested_elements, n);
            assert_eq!(rr.requested_bytes, n * 8);
            assert_eq!(rr.actual_capacity_elements, n);
            assert_eq!(rr.actual_capacity_bytes, n * 8);
            assert_eq!(rr.initialized_elements, n);
            assert_eq!(rr.owner, out.owner.inner.id);
            assert_eq!(rr.factor_backing_bytes, d.distinct_backing_bytes);
            assert_eq!(rr.rhs_backing_bytes, rhs.owner.inner.capacity);
            assert_eq!(rr.distinct_input_bytes, b.committed_bytes as u128);
            assert_eq!(rr.work.authorized, q.w);
            assert_eq!(rr.work.prepaid - rr.work.authorized, rr.work.unused as u128);
            assert_eq!(rr.work.barriers, 2);
            let p = rr.progress;
            assert_eq!(p.normalization_attempts, n);
            assert_eq!(p.normalized, n);
            assert_eq!(
                (
                    p.forward_setups,
                    p.forward_rows,
                    p.backward_setups,
                    p.backward_rows
                ),
                (n as u128, n as u128, n as u128, n as u128)
            );
            let terms = (a.f - a.n) as u128 * q.p as u128;
            assert_eq!(
                (p.forward_terms, p.backward_terms, p.columns),
                (terms, terms, q.p)
            );
            assert_eq!(rhs.as_slice(), q.rhs);
            for (x, y) in out.as_slice().iter().zip(q.x) {
                assert!((x - y).abs() < 1e-12);
            }
            let e = c.snapshot().unwrap();
            assert_eq!(e.allocator_attempts - b.allocator_attempts, 1);
            assert_eq!(e.committed_bytes, b.committed_bytes + n * 8);
            assert_eq!(
                e.peak_resident_bytes,
                b.peak_resident_bytes.max(b.committed_bytes + n * 8)
            );
            assert_eq!(e.work_spent - b.work_spent, rr.work.prepaid);
            assert_eq!(e.pending_bytes, 0);
            assert_eq!(e.live_owners, b.live_owners + 1);
            let mut nativeptr = None;
            let mut auth = 0;
            let mut writes = 0;
            for (ev, s) in trace.lock().unwrap().iter() {
                match *ev {
                    TestPoint::F64AfterNative {
                        requested_elements,
                        requested_bytes,
                        actual_capacity_elements,
                        actual_capacity_bytes,
                        ptr,
                    } => {
                        assert_eq!(
                            (
                                requested_elements,
                                requested_bytes,
                                actual_capacity_elements,
                                actual_capacity_bytes
                            ),
                            (n, n * 8, n, n * 8)
                        );
                        nativeptr = Some(ptr);
                    }
                    TestPoint::ContextSolveAfterCoreCharge {
                        authorized,
                        prepaid,
                        ..
                    } => {
                        assert!(nativeptr.is_some());
                        assert_eq!(s.work_spent - b.work_spent, prepaid);
                        assert!(prepaid >= authorized);
                        auth += 1;
                    }
                    TestPoint::ContextSolveAfterCoreWrite { .. } => {
                        assert!(auth > 0);
                        writes += 1;
                    }
                    _ => {}
                }
            }
            assert_eq!(nativeptr, Some(out.as_slice().as_ptr() as usize));
            assert_eq!(auth, q.w);
            assert_eq!(writes, 3 * n);
            drop(fp);
            drop(f);
            drop(rhs);
            assert!(wr.upgrade().is_none());
            assert_eq!(c.snapshot().unwrap().committed_bytes, n * 8);
            let wo = Arc::downgrade(&out.owner.inner);
            drop(out);
            assert!(wo.upgrade().is_none());
            assert_eq!(c.snapshot().unwrap().committed_bytes, 0);
            println!(
                "{} {:?} rows{} p{} work{} output bytes{}",
                a.name,
                width,
                a.n,
                q.p,
                q.w,
                n * 8
            );
        }
    }
}

#[test]
fn s4_resource_public_source_alias_and_foreign_authority() {
    for width in WIDTHS {
        let c = ctx(300000, 1_000_000, 40);
        let d = ctx(300000, 1_000_000, 40);
        let j = job(&c, 300000, 1_000_000);
        let p = j.import_u64(&[0, 2, 4], &z()).unwrap().0;
        let r = j.import_u64(&[0, 1, 0, 1], &z()).unwrap().0;
        let v = j.import_f64(&[4., -1., -1., 4.], &z()).unwrap().0;
        let view = j.validate_csc(shape(2), &p, &r, &v, &z()).unwrap();
        let pl = j
            .analyze_sparse_symbolic(
                &view,
                ContextSparseOrderV1::Natural,
                width,
                None,
                None,
                &z(),
            )
            .unwrap()
            .0;
        let pp = j.pin_sparse_symbolic(&pl, &z()).unwrap();
        let f = j.factor_sparse_llt(&view, &pp, &z()).unwrap().0;
        let fp = j.pin_sparse_llt(&f, &z()).unwrap();
        let b = c.snapshot().unwrap();
        let fixed = f.descriptor().distinct_backing_bytes;
        assert_eq!(fixed, b.committed_bytes as u128);
        let (out, rr) = j.solve_sparse_llt(&fp, &v, [2, 2], &z()).unwrap();
        assert_eq!(rr.factor_backing_bytes, fixed);
        assert_eq!(rr.distinct_input_bytes, fixed);
        assert_eq!(rr.rhs_backing_bytes, v.owner.inner.capacity);
        assert_eq!(rr.work.authorized, 24);
        for (a, b) in out.as_slice().iter().zip([1., 0., 0., 1.]) {
            assert!((a - b).abs() < 1e-14);
        }
        drop(out);
        clean(&c, b);
        let k = job(&c, 300000, 1_000_000);
        let other = k.import_f64(&[4., -1., -1., 4.], &z()).unwrap().0;
        let before = c.snapshot().unwrap();
        assert!(j.solve_sparse_llt(&fp, &other, [2, 2], &z()).is_err());
        assert!(k.solve_sparse_llt(&fp, &other, [2, 2], &z()).is_err());
        assert_eq!(c.snapshot().unwrap(), before);
        let kf = k.pin_sparse_llt(&f, &z()).unwrap();
        let (o, rr) = k.solve_sparse_llt(&kf, &other, [2, 2], &z()).unwrap();
        assert_eq!(
            rr.distinct_input_bytes,
            fixed + other.owner.inner.capacity as u128
        );
        drop(o);
        drop(kf);
        drop(other);
        drop(k);
        let dj = job(&d, 300000, 1_000_000);
        let dr = dj.import_f64(&[4., -1., -1., 4.], &z()).unwrap().0;
        let before = c.snapshot().unwrap();
        assert!(j.solve_sparse_llt(&fp, &dr, [2, 2], &z()).is_err());
        assert_eq!(c.snapshot().unwrap(), before);
        let db = d.snapshot().unwrap();
        assert!(dj.solve_sparse_llt(&fp, &dr, [2, 2], &z()).is_err());
        assert_eq!(d.snapshot().unwrap(), db);
        for sh in [[1, 4], [2, 0], [2, 1], [2, u64::MAX]] {
            let old = c.snapshot().unwrap();
            assert!(j.solve_sparse_llt(&fp, &v, sh, &z()).is_err());
            assert_eq!(c.snapshot().unwrap(), old);
        }
    }
}
#[test]
fn s4_resource_public_cancel_tiny_all_hooks() {
    let a = CASES.iter().find(|x| x.name == "single").unwrap();
    for width in WIDTHS {
        let c = ctx(300000, 10_000_000, 40);
        let j = job(&c, 300000, 10_000_000);
        let f = factor(&j, a, width);
        let fp = j.pin_sparse_llt(&f, &z()).unwrap();
        let rhs = j.import_f64(&[8., 16.], &z()).unwrap().0;
        let mut total = 0;
        for cut in 0.. {
            let old = c.snapshot().unwrap();
            let flag = Arc::new(z());
            let f = Arc::clone(&flag);
            let n = Arc::new(AtomicUsize::new(0));
            let selected = Arc::new(Mutex::new(None));
            let s = Arc::clone(&selected);
            let g = probe(move |e| {
                if site(e) && n.fetch_add(1, Ordering::AcqRel) == cut {
                    *s.lock().unwrap() = Some(e);
                    f.store(true, Ordering::Release);
                }
            });
            let r = j.solve_sparse_llt(&fp, &rhs, [1, 2], &flag);
            drop(g);
            if !flag.load(Ordering::Acquire) {
                assert!(r.is_ok());
                drop(r);
                total = cut;
                break;
            }
            if let Ok((o, _)) = r {
                assert_eq!(*selected.lock().unwrap(), Some(TestPoint::AfterCommit));
                drop(o);
            }
            assert_eq!(rhs.as_slice(), &[8., 16.]);
            clean(&c, old);
            assert!(cut < 1000);
        }
        println!("solve {:?} all cancellation cuts {total}", width);
        assert!(total > 20);
    }
}

#[test]
fn s4_resource_public_genuine_normalization_and_arithmetic_refusal() {
    for width in WIDTHS {
        let cases = [
            (
                f64::from_bits(1),
                f64::MAX,
                "R_A04_SPLLTS_B_NORMALIZATION_NONFINITE",
                "rhs_normalization_nonfinite",
                f64::INFINITY.to_bits(),
            ),
            (
                f64::MAX,
                f64::from_bits(1),
                "R_A04_SPLLTS_B_NORMALIZATION_ERASURE",
                "rhs_normalization_erasure",
                0,
            ),
            (
                f64::MAX,
                -f64::from_bits(1),
                "R_A04_SPLLTS_B_NORMALIZATION_ERASURE",
                "rhs_normalization_erasure",
                (-0.0_f64).to_bits(),
            ),
        ];
        for (a, b, code, op, raw) in cases {
            let c = ctx(200000, 1_000_000, 40);
            let j = job(&c, 200000, 1_000_000);
            let f = factor_raw(&j, 1, &[0, 1], &[0], &[a], None, width);
            let fp = j.pin_sparse_llt(&f, &z()).unwrap();
            let rhs = j.import_f64(&[b], &z()).unwrap().0;
            let old = c.snapshot().unwrap();
            let Error::Core(e) = j.solve_sparse_llt(&fp, &rhs, [1, 1], &z()).err().unwrap() else {
                panic!("normalization core error")
            };
            assert_eq!(e.code, ContextSolveCoreCodeV1::Numerical(code));
            assert_eq!(e.phase, Ph::NormalizeColumn);
            assert_eq!(e.group, Some(G::NormalizeWord));
            assert_eq!(e.operation, Some(op));
            assert_eq!(e.raw_word, Some(raw));
            assert_eq!(e.original_raw_word, Some(b.to_bits()));
            assert_eq!((e.coords.rhs, e.coords.original_row), (Some(0), Some(0)));
            assert_eq!(
                (e.progress.normalization_attempts, e.progress.normalized),
                (1, 0)
            );
            assert_eq!(e.work.authorized, 1);
            assert_eq!(e.output_actual_capacity_bytes, 8);
            assert_eq!(
                c.snapshot().unwrap().allocator_attempts - old.allocator_attempts,
                1
            );
            assert_eq!(rhs.as_slice(), &[b]);
            clean(&c, old);
        }
        let c = ctx(200000, 1_000_000, 40);
        let j = job(&c, 200000, 1_000_000);
        let f = factor_raw(&j, 2, &[0, 1, 2], &[0, 1], &[1., 1e-12], None, width);
        let fp = j.pin_sparse_llt(&f, &z()).unwrap();
        for (b, phase, group, op) in [
            (f64::MAX, Ph::Forward, G::ForwardCell, "forward_divide"),
            (1e302, Ph::Backward, G::BackwardCell, "backward_divide"),
        ] {
            let rhs = j.import_f64(&[0., b], &z()).unwrap().0;
            let old = c.snapshot().unwrap();
            let Error::Core(e) = j.solve_sparse_llt(&fp, &rhs, [2, 1], &z()).err().unwrap() else {
                panic!("arithmetic core error")
            };
            assert_eq!(
                e.code,
                ContextSolveCoreCodeV1::Numerical("R_A04_SPLLTS_ARITHMETIC_NONFINITE")
            );
            assert_eq!(e.phase, phase);
            assert_eq!(e.group, Some(group));
            assert_eq!(e.operation, Some(op));
            assert_eq!(e.raw_word, Some(f64::INFINITY.to_bits()));
            assert_eq!(
                (
                    e.coords.rhs,
                    e.coords.original_row,
                    e.coords.permuted_row,
                    e.coords.csc_slot
                ),
                (Some(0), Some(1), Some(1), Some(1))
            );
            assert_eq!(e.progress.normalized, 2);
            assert_eq!(e.output_actual_capacity_bytes, 16);
            assert_eq!(rhs.as_slice(), &[0., b]);
            clean(&c, old);
        }
    }
}
#[test]
fn s4_resource_public_actual_capacity_and_materialization_cancel() {
    let a = CASES.iter().find(|x| x.name == "single").unwrap();
    for width in WIDTHS {
        let c = ctx(200000, 1_000_000, 40);
        let j = job(&c, 200000, 1_000_000);
        let f = factor(&j, a, width);
        let fp = j.pin_sparse_llt(&f, &z()).unwrap();
        let rhs = j.import_f64(&[8., 16.], &z()).unwrap().0;
        let old = c.snapshot().unwrap();
        let cancel = Arc::new(z());
        let ff = Arc::clone(&cancel);
        let obs = Arc::new(Mutex::new(None));
        let o2 = Arc::clone(&obs);
        let g = probe(move |e| match e {
            TestPoint::BeforeNative => TEST_RESERVE_EXTRA.with(|q| q.set(1)),
            TestPoint::F64AfterNative {
                ptr,
                actual_capacity_bytes,
                ..
            } => {
                *o2.lock().unwrap() = Some((ptr, actual_capacity_bytes));
            }
            TestPoint::AfterMaterialization => ff.store(true, Ordering::Release),
            _ => {}
        });
        let Error::Native {
            ledger,
            actual_capacity_bytes,
            requested_bytes,
            work,
        } = j
            .solve_sparse_llt(&fp, &rhs, [1, 2], &cancel)
            .err()
            .unwrap()
        else {
            panic!("native cancel")
        };
        drop(g);
        assert_eq!(ledger.code, C::Cancelled);
        assert_eq!(
            (requested_bytes, actual_capacity_bytes, work),
            (16, Some(24), None)
        );
        assert_eq!(obs.lock().unwrap().unwrap().1, 24);
        let end = c.snapshot().unwrap();
        assert_eq!(end.work_spent, old.work_spent);
        assert_eq!(end.accepted_allocations - old.accepted_allocations, 1);
        clean(&c, old);
        let trace = Arc::new(Mutex::new(None));
        let t = Arc::clone(&trace);
        let g = probe(move |e| match e {
            TestPoint::BeforeNative => TEST_RESERVE_EXTRA.with(|q| q.set(1)),
            TestPoint::F64AfterNative { ptr, .. } => {
                *t.lock().unwrap() = Some(ptr);
            }
            _ => {}
        });
        let (out, rr) = j.solve_sparse_llt(&fp, &rhs, [1, 2], &z()).unwrap();
        drop(g);
        assert_eq!(rr.actual_capacity_elements, 3);
        assert_eq!(rr.actual_capacity_bytes, 24);
        assert_eq!(
            trace.lock().unwrap().unwrap(),
            out.as_slice().as_ptr() as usize
        );
        assert_eq!(out.as_slice(), &[1., 2.]);
        drop(out);
        clean(&c, old);
        let input = old.committed_bytes;
        // Context creation cap must also accommodate prior symbolic/factor peak; for singleton source, factor peak ≤ input+output cap24 (input=68), so genuine refusal feasible.
        for (cap, extra) in [(input + 15, false), (input + 23, true)] {
            let c = ctx(cap, 1_000_000, 40);
            let j = job(&c, cap, 1_000_000);
            let f = factor(&j, a, width);
            let fp = j.pin_sparse_llt(&f, &z()).unwrap();
            let rhs = j.import_f64(&[8., 16.], &z()).unwrap().0;
            let b = c.snapshot().unwrap();
            let g = probe(move |e| {
                if extra && matches!(e, TestPoint::BeforeNative) {
                    TEST_RESERVE_EXTRA.with(|q| q.set(1));
                }
            });
            let Error::Native {
                ledger,
                actual_capacity_bytes,
                work,
                ..
            } = j.solve_sparse_llt(&fp, &rhs, [1, 2], &z()).err().unwrap()
            else {
                panic!("native cap")
            };
            drop(g);
            assert_eq!(ledger.code, C::ResidentLimit);
            assert_eq!(ledger.need, Some((cap + 1) as u128));
            assert_eq!(ledger.cap, Some(cap as u128));
            assert_eq!(actual_capacity_bytes, if extra { Some(24) } else { None });
            assert!(work.is_none());
            let end = c.snapshot().unwrap();
            assert_eq!(end.work_spent, b.work_spent);
            assert_eq!(
                end.allocator_attempts - b.allocator_attempts,
                u64::from(extra)
            );
            clean(&c, b);
        }
    }
}

#[test]
fn s4_resource_public_work_floor_competition_and_pressure() {
    use crate::resource_context_v1::{EnvironmentFactsV1 as Facts, ResourceFactV1 as Fact};
    let a = CASES.iter().find(|x| x.name == "single").unwrap();
    for width in WIDTHS {
        let baseline = {
            let c = ctx(200000, 1_000_000, 40);
            let j = job(&c, 200000, 1_000_000);
            let f = factor(&j, a, width);
            let fp = j.pin_sparse_llt(&f, &z()).unwrap();
            let rhs = j.import_f64(&[8., 16.], &z()).unwrap().0;
            assert_eq!(fp.descriptor().n, 1);
            assert_eq!(rhs.as_slice().len(), 2);
            c.snapshot().unwrap().work_spent
        };
        for allowed in [9_u128, 10] {
            let cap = baseline + allowed;
            let c = ctx(200000, cap, 40);
            let j = job(&c, 200000, cap);
            let f = factor(&j, a, width);
            let fp = j.pin_sparse_llt(&f, &z()).unwrap();
            let rhs = j.import_f64(&[8., 16.], &z()).unwrap().0;
            let old = c.snapshot().unwrap();
            assert_eq!(old.work_spent, baseline);
            let out = j.solve_sparse_llt(&fp, &rhs, [1, 2], &z());
            if allowed == 9 {
                let Error::Native {
                    ledger,
                    actual_capacity_bytes,
                    work,
                    ..
                } = out.err().unwrap()
                else {
                    panic!("floor work refusal")
                };
                assert_eq!(ledger.code, C::WorkLimit);
                assert_eq!(ledger.need, Some(cap + 1));
                assert_eq!(ledger.cap, Some(cap));
                assert_eq!(actual_capacity_bytes, None);
                assert_eq!(work, None);
                assert_eq!(
                    c.snapshot().unwrap().allocator_attempts,
                    old.allocator_attempts
                );
                assert_eq!(c.snapshot().unwrap().work_spent, baseline);
            } else {
                let (o, rr) = out.unwrap();
                assert_eq!(
                    (rr.work.authorized, rr.work.prepaid, rr.work.unused),
                    (10, 10, 0)
                );
                drop(o);
                assert_eq!(c.snapshot().unwrap().work_spent, cap);
            }
            clean(&c, old);
        }
        let cap = baseline + 10;
        let c = ctx(200000, cap, 40);
        let j = job(&c, 200000, cap);
        let f = factor(&j, a, width);
        let fp = j.pin_sparse_llt(&f, &z()).unwrap();
        let rhs = j.import_f64(&[8., 16.], &z()).unwrap().0;
        let competitor = job(&c, 200000, cap);
        let old = c.snapshot().unwrap();
        let mut spent = false;
        let g = probe(move |e| {
            if !spent && matches!(e, TestPoint::ContextSolveBeforeCoreCharge { .. }) {
                competitor.debit_work(1, &z()).unwrap();
                spent = true;
            }
        });
        let Error::Core(e) = j.solve_sparse_llt(&fp, &rhs, [1, 2], &z()).err().unwrap() else {
            panic!("dynamic work refusal")
        };
        drop(g);
        let ContextSolveCoreCodeV1::Ledger(err) = e.code else {
            panic!("work error")
        };
        assert_eq!(err.code, C::WorkLimit);
        assert_eq!(err.need, Some(cap + 1));
        assert_eq!(err.cap, Some(cap));
        assert_eq!(
            (e.work.prepaid, e.work.authorized, e.work.unused),
            (9, 9, 0)
        );
        assert_eq!(c.snapshot().unwrap().work_spent, cap);
        assert_eq!(e.output_actual_capacity_bytes, 16);
        clean(&c, old);
        let c = create_resource_context_v1(
            ResourceRequestV1::AdaptiveLocalV1 {
                ceilings: lim(500000, 1_000_000),
                host_headroom: 0,
                disk_headroom: 0,
                facts: Facts {
                    observation_id: 1,
                    address_remaining: Fact::Known(200000),
                    process_group_remaining: Fact::NotApplicable,
                    commit_remaining: Fact::NotApplicable,
                    physical_available: Fact::NotApplicable,
                    disk_available: Fact::Known(0),
                    workers_available: Fact::Known(2),
                },
            },
            slots(40),
            &z(),
        )
        .unwrap();
        let j = job(&c, 500000, 1_000_000);
        let f = factor(&j, a, width);
        let fp = j.pin_sparse_llt(&f, &z()).unwrap();
        let rhs = j.import_f64(&[8., 16.], &z()).unwrap().0;
        let old = c.snapshot().unwrap();
        let g = probe(|e| {
            if matches!(e, TestPoint::BeforeNative) {
                TEST_RESERVE_EXTRA.with(|q| q.set(30000));
            }
        });
        let Error::Native {
            ledger,
            actual_capacity_bytes,
            work,
            ..
        } = j.solve_sparse_llt(&fp, &rhs, [1, 2], &z()).err().unwrap()
        else {
            panic!("pressure")
        };
        drop(g);
        assert_eq!(ledger.code, C::HeadroomLimit);
        assert_eq!(actual_capacity_bytes, Some(30002 * 8));
        assert_eq!(work, None);
        let a = c.snapshot().unwrap();
        assert!(a.pressure_unknown);
        assert_eq!(a.work_spent, old.work_spent);
        assert_eq!(a.accepted_allocations, old.accepted_allocations);
        assert_eq!(a.host_epoch_materialized, old.host_epoch_materialized);
        assert_eq!(a.host_epoch_unmaterialized, 0);
        clean(&c, old);
    }
}
