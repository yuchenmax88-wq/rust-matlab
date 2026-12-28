use super::*;
use std::sync::atomic::AtomicUsize;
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
const WIDTHS: [Width; 2] = [Width::CompactU32, Width::WideU64];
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
fn source<'j>(j: &'j JobBudgetV1, a: &Case) -> (PinnedU64V1<'j>, PinnedU64V1<'j>, PinnedF64V1<'j>) {
    (
        j.import_u64(a.ptr, &z()).unwrap().0,
        j.import_u64(a.rows, &z()).unwrap().0,
        j.import_f64(a.values, &z()).unwrap().0,
    )
}
fn w(w: Width) -> u64 {
    match w {
        Width::CompactU32 => 4,
        Width::WideU64 => 8,
    }
}
fn shape(n: u64) -> CscShapeV1 {
    CscShapeV1 { rows: n, cols: n }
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
        TestPoint::ContextLltAfterReservation
            | TestPoint::ContextLltBeforeNative { .. }
            | TestPoint::ContextLltAfterNative { .. }
            | TestPoint::ContextLltAfterMaterialization { .. }
            | TestPoint::ContextLltBeforeWrite { .. }
            | TestPoint::ContextLltAfterWrite { .. }
            | TestPoint::ContextLltBeforeScratchDrop { .. }
            | TestPoint::ContextLltAfterScratchDrop { .. }
            | TestPoint::ContextLltAfterScratchRelease { .. }
            | TestPoint::ContextLltBeforeShell { .. }
            | TestPoint::ContextLltAfterShell { .. }
            | TestPoint::ContextLltBeforeCommit
            | TestPoint::ContextLltAfterCommit
            | TestPoint::ContextLltBeforeCoreCharge { .. }
            | TestPoint::ContextLltAfterCoreCharge { .. }
    )
}
fn analyze(
    j: &JobBudgetV1,
    a: &Case,
    p: &PinnedU64V1<'_>,
    r: &PinnedU64V1<'_>,
    v: &PinnedF64V1<'_>,
    width: Width,
) -> TrackedSparseSymbolicPlanV1 {
    let view = j.validate_csc(shape(a.n), p, r, v, &z()).unwrap();
    if a.name.contains("reorder") || a.name.contains("leaves") {
        let perm = j.import_u64(a.p, &z()).unwrap().0;
        j.analyze_sparse_symbolic(
            &view,
            ContextSparseOrderV1::Provided(&perm),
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
    }
}
fn unique_ids(d: ContextSparseLltDescriptorV1) -> usize {
    let mut out = Vec::new();
    for x in d.owner_ids {
        if !out.contains(&x) {
            out.push(x);
        }
    }
    out.len()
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
fn s3_resource_public_actual_patterns_and_owner_identity() {
    for a in CASES {
        for width in WIDTHS {
            for distinct in [false, true] {
                let word = w(width);
                let c = ctx(200000, 1_000_000, 32);
                assert_eq!(c.metadata_quote().shell_bytes, 8192);
                let j = job(&c, 200000, 1_000_000);
                let (p, r, v) = source(&j, a);
                let wp = Arc::downgrade(&p.owner.inner);
                let wr = Arc::downgrade(&r.owner.inner);
                let oldv = Arc::downgrade(&v.owner.inner);
                let plan = analyze(&j, a, &p, &r, &v, width);
                drop(v);
                assert!(oldv.upgrade().is_none());
                let pd = plan.descriptor();
                let pp = j.pin_sparse_symbolic(&plan, &z()).unwrap();
                let fresh = distinct.then(|| {
                    (
                        j.import_u64(a.ptr, &z()).unwrap().0,
                        j.import_u64(a.rows, &z()).unwrap().0,
                    )
                });
                let (cp, cr) = fresh.as_ref().map_or((&p, &r), |(x, y)| (x, y));
                let wc = Arc::downgrade(&cp.owner.inner);
                let wcr = Arc::downgrade(&cr.owner.inner);
                let vv: Vec<f64> = a.values.iter().map(|x| x * 2.).collect();
                let cv = j.import_f64(&vv, &z()).unwrap().0;
                let wv = Arc::downgrade(&cv.owner.inner);
                let view = j.validate_csc(shape(a.n), cp, cr, &cv, &z()).unwrap();
                let b = c.snapshot().unwrap();
                let trace = Arc::new(Mutex::new(Vec::new()));
                let t = Arc::clone(&trace);
                let c2 = c.clone();
                let g = probe(move |e| {
                    if site(e) {
                        t.lock().unwrap().push((e, c2.snapshot().unwrap()));
                    }
                });
                let (f, rr) = j.factor_sparse_llt(&view, &pp, &z()).unwrap();
                drop(g);
                let d = f.descriptor();
                assert_eq!((d.n, d.m, d.f, d.u), (a.n, a.rows.len() as u64, a.f, a.u));
                assert_eq!(d.plan_digest, pd.plan_digest);
                assert_eq!(d.owner_ids[..8], pd.owner_ids);
                assert_eq!(
                    (d.owner_ids[8], d.owner_ids[9], d.owner_ids[10]),
                    (cp.owner.inner.id, cr.owner.inner.id, cv.owner.inner.id)
                );
                assert_eq!(d.owner_ids[11], f.factor.inner.id);
                assert_eq!(unique_ids(d), if distinct { 12 } else { 10 });
                let cap = [a.f * 8, a.n * 8, a.n * word];
                assert_eq!(rr.lengths, [a.f, a.n, a.n]);
                assert_eq!(rr.initialized, rr.lengths);
                assert_eq!(rr.requested_bytes, cap.map(u128::from));
                assert_eq!(rr.actual_capacity_bytes, cap);
                let total = cap.iter().sum::<u64>();
                let end = c.snapshot().unwrap();
                assert_eq!(end.committed_bytes, b.committed_bytes + cap[0]);
                assert_eq!(
                    end.peak_resident_bytes,
                    b.peak_resident_bytes.max(b.committed_bytes + total)
                );
                assert_eq!(end.live_owners, b.live_owners + 1);
                assert_eq!(end.pending_bytes, 0);
                assert_eq!(end.work_spent - b.work_spent, rr.work.prepaid);
                assert_eq!(rr.work.prepaid - rr.work.authorized, rr.work.unused as u128);
                use NumericCounterV1 as N;
                let get = |x: N| rr.completed[x as usize];
                assert_eq!(get(N::RebindPtrCompleted), a.n as u128 + 1);
                assert_eq!(get(N::RebindRowCompleted), a.rows.len() as u128);
                assert_eq!(get(N::RawWordsChecked), a.rows.len() as u128);
                assert_eq!(get(N::OriginalDiagonalsChecked), a.n as u128);
                assert_eq!(
                    get(N::MirrorComparisonsCompleted),
                    ((a.rows.len() as u64 - a.n) / 2) as u128
                );
                assert_eq!(get(N::UpdatesCompleted), a.u);
                assert_eq!(get(N::ColumnsCompleted), a.n as u128);
                let mut actual = [0; 3];
                let mut init = [0; 3];
                let mut pending = total;
                let mut core = 0;
                let mut drops = Vec::new();
                let mut materialized = 0;
                for (e, s) in trace.lock().unwrap().iter() {
                    match *e {
                        TestPoint::ContextLltAfterReservation => assert_eq!(s.pending_bytes, total),
                        TestPoint::ContextLltAfterNative {
                            role,
                            requested_elements,
                            requested_bytes,
                            actual_capacity_elements,
                            actual_capacity_bytes,
                            ptr,
                        } => {
                            assert_eq!(requested_elements, rr.lengths[role]);
                            assert_eq!(requested_bytes, cap[role]);
                            assert_eq!(actual_capacity_elements, rr.lengths[role]);
                            assert_ne!(ptr, 0);
                            actual[role] = actual_capacity_bytes;
                        }
                        TestPoint::ContextLltAfterMaterialization { .. } => materialized += 1,
                        TestPoint::ContextLltBeforeWrite {
                            role,
                            offset,
                            elements,
                            work,
                        } => {
                            assert_eq!(materialized, 3);
                            assert_eq!(offset, init[role]);
                            assert_eq!((elements, work), (1, 1));
                        }
                        TestPoint::ContextLltAfterWrite { role, offset, .. } => {
                            assert_eq!(offset, init[role]);
                            init[role] += 1;
                        }
                        TestPoint::ContextLltAfterCoreCharge {
                            authorized,
                            prepaid,
                            ..
                        } => {
                            assert!(prepaid >= authorized);
                            assert_eq!(s.work_spent - b.work_spent, prepaid);
                            core += 1;
                        }
                        TestPoint::ContextLltAfterScratchDrop { .. } => {
                            assert_eq!(s.pending_bytes, pending)
                        }
                        TestPoint::ContextLltAfterScratchRelease { role } => {
                            pending -= actual[role];
                            assert_eq!(s.pending_bytes, pending);
                            drops.push(role);
                        }
                        _ => {}
                    }
                }
                assert_eq!(actual, cap);
                assert_eq!(init, rr.lengths);
                assert_eq!(drops, [1, 2]);
                assert_eq!(
                    rr.work.authorized,
                    core + (a.rows.len() as u128) + (a.f as u128) + 23
                );
                if a.f == a.n {
                    assert_eq!(core, 14 * a.n as u128 + 1);
                    assert_eq!(rr.work.authorized, 16 * a.n as u128 + 24);
                }
                let fw = Arc::downgrade(&f.factor.inner);
                drop(pp);
                drop(plan);
                drop(p);
                drop(r);
                drop(fresh);
                drop(cv);
                assert!(
                    wp.upgrade().is_some()
                        && wr.upgrade().is_some()
                        && wc.upgrade().is_some()
                        && wcr.upgrade().is_some()
                        && wv.upgrade().is_some()
                );
                assert_eq!(
                    c.snapshot().unwrap().committed_bytes as u128,
                    d.distinct_backing_bytes
                );
                let pinned = j.pin_sparse_llt(&f, &z()).unwrap();
                assert_eq!(pinned.source_values(), vv);
                assert_eq!(pinned.source_ptr(), a.ptr);
                assert_eq!(pinned.source_rows(), a.rows);
                assert_eq!(pinned.factor_values().len(), a.f as usize);
                drop(f);
                assert!(fw.upgrade().is_some());
                drop(pinned);
                assert!(
                    fw.upgrade().is_none()
                        && wp.upgrade().is_none()
                        && wr.upgrade().is_none()
                        && wc.upgrade().is_none()
                        && wcr.upgrade().is_none()
                        && wv.upgrade().is_none()
                );
                assert_eq!(c.snapshot().unwrap().committed_bytes, 0);
                println!(
                    "{} width{word} distinct{distinct} F{} U{} core{core} authorized{} peak{}",
                    a.name, a.f, a.u, rr.work.authorized, end.peak_resident_bytes
                );
            }
        }
    }
}
#[test]
fn s3_resource_public_raw_guards_rebind_and_pivot() {
    for width in WIDTHS {
        let c = ctx(200000, 1_000_000, 32);
        let j = job(&c, 200000, 1_000_000);
        let p = j.import_u64(&[0, 2, 4], &z()).unwrap().0;
        let r = j.import_u64(&[0, 1, 0, 1], &z()).unwrap().0;
        let v = j.import_f64(&[4., -1., -1., 4.], &z()).unwrap().0;
        let view = j.validate_csc(shape(2), &p, &r, &v, &z()).unwrap();
        let plan = j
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
        let pp = j.pin_sparse_symbolic(&plan, &z()).unwrap();
        for (vals, code, native) in [
            ([-4., -1., -1., 4.], "R_A04_SPLLT_DIAGONAL_NONPOSITIVE", 0),
            (
                [4., -1., f64::from_bits((-1.0_f64).to_bits() - 1), 4.],
                "R_A04_SPLLT_NOT_SYMMETRIC",
                0,
            ),
            ([2., 2., 2., 2.], "R_A04_SPLLT_NOT_SPD", 3),
            ([1., 2., 2., 1.], "R_A04_SPLLT_NOT_SPD", 3),
        ] {
            let a = j.import_f64(&vals, &z()).unwrap().0;
            let view = j.validate_csc(shape(2), &p, &r, &a, &z()).unwrap();
            let b = c.snapshot().unwrap();
            let ContextSparseLltErrorV1::Core(e) =
                j.factor_sparse_llt(&view, &pp, &z()).err().unwrap()
            else {
                panic!("core refusal")
            };
            assert_eq!(e.code, ContextLltCoreCodeV1::Numerical(code));
            assert_eq!(
                c.snapshot().unwrap().allocator_attempts - b.allocator_attempts,
                native
            );
            assert_eq!(
                c.snapshot().unwrap().work_spent - b.work_spent,
                e.work.prepaid
            );
            assert_eq!(a.as_slice(), vals);
            clean(&c, b);
            if native == 0 {
                assert_eq!(e.phase, Ph::OriginalSymmetry);
                assert_eq!(e.initialized, [0, 0, 0]);
            } else {
                assert_eq!(e.phase, Ph::Numeric);
                assert_eq!(e.initialized, [3, 2, 2]);
            }
        }
        // Same n/m, canonical row pattern changed with same ptr sizes (two distinct 4-cycles).
        let ptr = j.import_u64(&[0, 3, 6, 9, 12], &z()).unwrap().0;
        let ra = j
            .import_u64(&[0, 1, 3, 0, 1, 2, 1, 2, 3, 0, 2, 3], &z())
            .unwrap()
            .0;
        let rb = j
            .import_u64(&[0, 2, 3, 1, 2, 3, 0, 1, 2, 0, 1, 3], &z())
            .unwrap()
            .0;
        let vv = j
            .import_f64(
                &[4., -1., -1., -1., 4., -1., -1., 4., -1., -1., -1., 4.],
                &z(),
            )
            .unwrap()
            .0;
        let va = j.validate_csc(shape(4), &ptr, &ra, &vv, &z()).unwrap();
        let pl = j
            .analyze_sparse_symbolic(&va, ContextSparseOrderV1::Natural, width, None, None, &z())
            .unwrap()
            .0;
        let pn = j.pin_sparse_symbolic(&pl, &z()).unwrap();
        let vb = j.validate_csc(shape(4), &ptr, &rb, &vv, &z()).unwrap();
        let b = c.snapshot().unwrap();
        let ContextSparseLltErrorV1::Core(e) = j.factor_sparse_llt(&vb, &pn, &z()).err().unwrap()
        else {
            panic!("structure refusal")
        };
        assert_eq!(e.phase, Ph::RebindRows);
        assert_eq!((e.expected, e.actual), (Some(1), Some(2)));
        assert_eq!(e.coords.original_slot, Some(1));
        assert_eq!(e.initialized, [0; 3]);
        assert_eq!(
            c.snapshot().unwrap().allocator_attempts,
            b.allocator_attempts
        );
        clean(&c, b);
    }
}
#[test]
fn s3_resource_public_cancel_tiny_all_hooks() {
    let a = CASES.iter().find(|x| x.name == "single").unwrap();
    for width in WIDTHS {
        let c = ctx(200000, 10_000_000, 32);
        let j = job(&c, 200000, 10_000_000);
        let (p, r, v) = source(&j, a);
        let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
        let pl = analyze(&j, a, &p, &r, &v, width);
        let pp = j.pin_sparse_symbolic(&pl, &z()).unwrap();
        let mut total = 0;
        for cut in 0.. {
            let b = c.snapshot().unwrap();
            let count = Arc::new(AtomicUsize::new(0));
            let n = Arc::clone(&count);
            let flag = Arc::new(z());
            let f = Arc::clone(&flag);
            let selected = Arc::new(Mutex::new(None));
            let s = Arc::clone(&selected);
            let g = probe(move |e| {
                if site(e) && n.fetch_add(1, Ordering::AcqRel) == cut {
                    *s.lock().unwrap() = Some(e);
                    f.store(true, Ordering::Release);
                }
            });
            let out = j.factor_sparse_llt(&view, &pp, &flag);
            drop(g);
            if !flag.load(Ordering::Acquire) {
                assert!(out.is_ok());
                drop(out);
                total = cut;
                break;
            }
            if let Ok((p, _)) = out {
                assert_eq!(
                    *selected.lock().unwrap(),
                    Some(TestPoint::ContextLltAfterCommit)
                );
                drop(p);
            }
            clean(&c, b);
            assert!(cut < 1000);
        }
        println!("factor width{} cancellation cuts {total}", w(width));
        assert!(total > 50);
    }
}

#[test]
fn s3_resource_public_actual_extra_caps_and_pressure() {
    use crate::resource_context_v1::{EnvironmentFactsV1 as Facts, ResourceFactV1 as Fact};
    let a = CASES.iter().find(|x| x.name == "band7").unwrap();
    for width in WIDTHS {
        let word = w(width);
        let extra = [1usize, 2, 1];
        let c = ctx(200000, 1_000_000, 32);
        let j = job(&c, 200000, 1_000_000);
        let (p, r, v) = source(&j, a);
        let plan = analyze(&j, a, &p, &r, &v, width);
        let pp = j.pin_sparse_symbolic(&plan, &z()).unwrap();
        let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
        let b = c.snapshot().unwrap();
        let g = probe(move |e| {
            if let TestPoint::ContextLltBeforeNative { role, .. } = e {
                TEST_RESERVE_EXTRA.with(|q| q.set(extra[role]));
            }
        });
        let (f, rr) = j.factor_sparse_llt(&view, &pp, &z()).unwrap();
        drop(g);
        let actual = [(a.f + 1) * 8, (a.n + 2) * 8, (a.n + 1) * word];
        assert_eq!(rr.actual_capacity_bytes, actual);
        assert_eq!(
            c.snapshot().unwrap().committed_bytes,
            b.committed_bytes + actual[0]
        );
        let peak = b.committed_bytes + actual.iter().sum::<u64>();
        assert_eq!(
            c.snapshot().unwrap().peak_resident_bytes,
            b.peak_resident_bytes.max(peak)
        );
        drop(f);
        clean(&c, b);
        for (cap, is_extra) in [
            (b.committed_bytes + 8 * a.f + (8 + word) * a.n - 1, false),
            (peak - 1, true),
        ] {
            let c = ctx(cap, 1_000_000, 32);
            let j = job(&c, cap, 1_000_000);
            let (p, r, v) = source(&j, a);
            let plan = analyze(&j, a, &p, &r, &v, width);
            let pp = j.pin_sparse_symbolic(&plan, &z()).unwrap();
            let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
            let old = c.snapshot().unwrap();
            let g = probe(move |e| {
                if is_extra && let TestPoint::ContextLltBeforeNative { role, .. } = e {
                    TEST_RESERVE_EXTRA.with(|q| q.set(extra[role]));
                }
            });
            let out = j.factor_sparse_llt(&view, &pp, &z());
            drop(g);
            let ContextSparseLltErrorV1::Native(e) = out.err().unwrap() else {
                panic!("native cap")
            };
            assert_eq!(e.ledger.code, C::ResidentLimit);
            assert_eq!(e.ledger.need, Some((cap + 1) as u128));
            assert_eq!(e.ledger.cap, Some(cap as u128));
            assert_eq!(
                e.phase,
                if is_extra {
                    Phase::Actual
                } else {
                    Phase::Admission
                }
            );
            if is_extra {
                assert_eq!(e.role, Some(2));
                assert_eq!(e.role_actual_capacity_bytes, Some(actual[2]));
            } else {
                assert_eq!(e.role, None);
                assert_eq!(
                    c.snapshot().unwrap().allocator_attempts,
                    old.allocator_attempts
                );
            }
            clean(&c, old);
        }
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
            slots(32),
            &z(),
        )
        .unwrap();
        let j = job(&c, 500000, 1_000_000);
        let (p, r, v) = source(&j, a);
        let plan = analyze(&j, a, &p, &r, &v, width);
        let pp = j.pin_sparse_symbolic(&plan, &z()).unwrap();
        let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
        let old = c.snapshot().unwrap();
        let g = probe(|e| {
            if let TestPoint::ContextLltBeforeNative { role: 0, .. } = e {
                TEST_RESERVE_EXTRA.with(|q| q.set(30000));
            }
        });
        let out = j.factor_sparse_llt(&view, &pp, &z());
        drop(g);
        let ContextSparseLltErrorV1::Native(e) = out.err().unwrap() else {
            panic!("native pressure")
        };
        assert_eq!(
            (e.phase, e.role, e.ledger.code),
            (Phase::Actual, Some(0), C::HeadroomLimit)
        );
        assert_eq!(e.role_actual_capacity_bytes, Some((a.f + 30000) * 8));
        let now = c.snapshot().unwrap();
        assert!(now.pressure_unknown);
        assert_eq!(now.accepted_allocations, old.accepted_allocations);
        assert_eq!(now.host_epoch_materialized, old.host_epoch_materialized);
        assert_eq!(now.host_epoch_unmaterialized, 0);
        assert_eq!(now.allocator_attempts - old.allocator_attempts, 1);
        assert_eq!(now.allocator_returns - old.allocator_returns, 1);
        clean(&c, old);
    }
}
#[test]
fn s3_resource_public_atomic_pin_and_provenance() {
    let a = CASES.iter().find(|x| x.name == "band7").unwrap();
    for width in WIDTHS {
        for distinct in [false, true] {
            let c = ctx(200000, 1_000_000, 13);
            let other = ctx(200000, 1_000_000, 13);
            let factor = {
                let j = job(&c, 200000, 1_000_000);
                let (p, r, v) = source(&j, a);
                let pl = analyze(&j, a, &p, &r, &v, width);
                let pp = j.pin_sparse_symbolic(&pl, &z()).unwrap();
                let fresh = distinct.then(|| {
                    (
                        j.import_u64(a.ptr, &z()).unwrap().0,
                        j.import_u64(a.rows, &z()).unwrap().0,
                    )
                });
                let (cp, cr) = fresh.as_ref().map_or((&p, &r), |(x, y)| (x, y));
                let view = j.validate_csc(shape(a.n), cp, cr, &v, &z()).unwrap();
                let second = job(&c, 200000, 1_000_000);
                let e = second.factor_sparse_llt(&view, &pp, &z()).err().unwrap();
                assert!(matches!(e, ContextSparseLltErrorV1::Authority(_)));
                let foreign = job(&other, 200000, 1_000_000);
                assert!(matches!(
                    foreign.factor_sparse_llt(&view, &pp, &z()).err().unwrap(),
                    ContextSparseLltErrorV1::Authority(_)
                ));
                j.factor_sparse_llt(&view, &pp, &z()).unwrap().0
            };
            let d = factor.descriptor();
            let b = d.distinct_backing_bytes as u64;
            let expected = if distinct { 12 } else { 10 };
            assert_eq!(unique_ids(d), expected);
            assert_eq!(c.snapshot().unwrap().committed_bytes, b);
            {
                let j = job(&other, 200000, 1_000_000);
                let before = other.snapshot().unwrap();
                let e = j.pin_sparse_llt(&factor, &z()).err().unwrap();
                assert_eq!(e.ledger.code, C::ForeignOwner);
                assert_eq!(other.snapshot().unwrap(), before);
            }
            {
                let j = job(&c, b - 1, 1_000_000);
                let before = c.snapshot().unwrap();
                let e = j.pin_sparse_llt(&factor, &z()).err().unwrap();
                assert_eq!(e.ledger.code, C::ResidentLimit);
                assert_eq!(e.ledger.need, Some(b as u128));
                assert_eq!(e.ledger.cap, Some((b - 1) as u128));
                assert_eq!(c.snapshot().unwrap(), before);
            }
            {
                let j = job(&c, b, 1_000_000);
                let p = j.pin_sparse_llt(&factor, &z()).unwrap();
                assert_eq!(j.snapshot().unwrap().distinct_pins, expected as u32);
                assert_eq!(j.snapshot().unwrap().pinned_bytes, b);
                drop(p);
                let extra: Vec<_> = (0..(14 - expected))
                    .map(|_| j.import_u64(&[], &z()).unwrap().0)
                    .collect();
                let before = c.snapshot().unwrap();
                let e = j.pin_sparse_llt(&factor, &z()).err().unwrap();
                assert_eq!(e.ledger.code, C::MetadataLimit);
                assert_eq!(e.ledger.dimension, Some(D::PinSlots));
                assert_eq!(e.ledger.need, Some(14));
                assert_eq!(e.ledger.cap, Some(13));
                assert_eq!(c.snapshot().unwrap(), before);
                drop(extra);
                let p = j.pin_sparse_llt(&factor, &z()).unwrap();
                drop(factor);
                assert_eq!(c.snapshot().unwrap().committed_bytes, b);
                drop(p);
                assert_eq!(c.snapshot().unwrap().committed_bytes, 0);
            }
        }
    }
}

#[test]
fn s3_resource_public_work_floor_and_commit_cap() {
    let a = CASES.iter().find(|x| x.name == "single").unwrap();
    for width in WIDTHS {
        let baseline = {
            let c = ctx(200000, 1_000_000, 32);
            let j = job(&c, 200000, 1_000_000);
            let (p, r, v) = source(&j, a);
            let pl = analyze(&j, a, &p, &r, &v, width);
            let pp = j.pin_sparse_symbolic(&pl, &z()).unwrap();
            let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
            assert_eq!(pp.descriptor().f, view.descriptor().nnz);
            c.snapshot().unwrap().work_spent
        };
        for allowed in [24_u128, 39, 40] {
            let cap = baseline + allowed;
            let c = ctx(200000, cap, 32);
            let j = job(&c, 200000, cap);
            let (p, r, v) = source(&j, a);
            let pl = analyze(&j, a, &p, &r, &v, width);
            let pp = j.pin_sparse_symbolic(&pl, &z()).unwrap();
            let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
            let before = c.snapshot().unwrap();
            assert_eq!(before.work_spent, baseline);
            let out = j.factor_sparse_llt(&view, &pp, &z());
            if allowed == 40 {
                let (f, rr) = out.unwrap();
                assert_eq!(
                    (rr.work.prepaid, rr.work.authorized, rr.work.unused),
                    (40, 40, 0)
                );
                drop(f);
            } else {
                let ContextSparseLltErrorV1::Core(e) = out.err().unwrap() else {
                    panic!("work refusal")
                };
                let ContextLltCoreCodeV1::Ledger(err) = e.code else {
                    panic!("ledger work refusal")
                };
                assert_eq!(err.code, C::WorkLimit);
                assert_eq!(err.layer, Some(L::Context));
                assert_eq!(err.need, Some(cap + 1));
                assert_eq!(err.cap, Some(cap));
                assert_eq!(e.work.prepaid, allowed);
                if allowed == 24 {
                    assert_eq!(e.phase, Ph::Numeric);
                    assert_eq!(e.work.authorized, 12);
                    assert_eq!(e.initialized, [0; 3]);
                    assert_eq!(
                        c.snapshot().unwrap().allocator_attempts,
                        before.allocator_attempts
                    );
                } else {
                    assert_eq!(e.phase, Ph::Commit);
                    assert_eq!(e.work.authorized, 39);
                    assert_eq!(e.initialized, [1, 1, 1]);
                    assert_eq!(
                        c.snapshot().unwrap().allocator_attempts - before.allocator_attempts,
                        3
                    );
                }
            }
            assert_eq!(c.snapshot().unwrap().work_spent, cap);
            clean(&c, before);
        }
    }
}
