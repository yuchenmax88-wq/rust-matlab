use super::*;
use crate::runtime_foundation::host::sparse_symbolic_v1::WorkGroupV1;
use crate::runtime_foundation::host::sparse_symbolic_v1::context_prepay_meter::ContextMeterCodeV1;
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
fn l(r: u64, w: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: r,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots(pins: u32) -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 20,
        reservations: 12,
        pins,
        metadata_bytes: u64::MAX,
    }
}
fn ctx(r: u64, pins: u32) -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l(r, 1_000_000)),
        slots(pins),
        &z(),
    )
    .unwrap()
}
fn job(c: &ResourceContextV1, r: u64) -> JobBudgetV1 {
    c.open_job(l(r, 1_000_000), &z()).unwrap()
}
fn source<'j>(j: &'j JobBudgetV1, a: &Case) -> (PinnedU64V1<'j>, PinnedU64V1<'j>, PinnedF64V1<'j>) {
    (
        j.import_u64(a.ptr, &z()).unwrap().0,
        j.import_u64(a.rows, &z()).unwrap().0,
        j.import_f64(a.values, &z()).unwrap().0,
    )
}
fn role(r: SymbolicRoleV1) -> usize {
    SymbolicRoleV1::ALL.iter().position(|&v| v == r).unwrap()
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
        TestPoint::SymbolicAfterStageReservation { .. }
            | TestPoint::SymbolicBeforeNative { .. }
            | TestPoint::SymbolicAfterNative { .. }
            | TestPoint::SymbolicAfterMaterialization { .. }
            | TestPoint::SymbolicBeforeScratchDrop { .. }
            | TestPoint::SymbolicAfterScratchDrop { .. }
            | TestPoint::SymbolicAfterScratchRelease { .. }
            | TestPoint::SymbolicBeforeShell { .. }
            | TestPoint::SymbolicAfterShell { .. }
            | TestPoint::SymbolicBeforeCommit
            | TestPoint::SymbolicAfterCommit
            | TestPoint::ContextSymbolicBeforeCoreCharge { .. }
            | TestPoint::ContextSymbolicAfterCoreCharge { .. }
            | TestPoint::ContextSymbolicBeforeAppend { .. }
            | TestPoint::ContextSymbolicAfterAppend { .. }
            | TestPoint::ContextSymbolicBeforeHashWord { .. }
    )
}
fn input_shape(a: &Case) -> CscShapeV1 {
    CscShapeV1 {
        rows: a.n,
        cols: a.n,
    }
}
fn widths(w: Width) -> u64 {
    match w {
        Width::CompactU32 => 4,
        Width::WideU64 => 8,
    }
}
fn assert_array<T: Copy + Into<u64>>(x: &[T], y: &[u64]) {
    assert_eq!(x.iter().copied().map(Into::into).collect::<Vec<u64>>(), y)
}
fn check_plan(p: &PinnedSparseSymbolicPlanV1<'_>, a: &Case) {
    assert_eq!(p.source_ptr(), a.ptr);
    assert_eq!(p.source_rows(), a.rows);
    match p.arrays() {
        ContextSparseArraysV1::Compact {
            p, q, lptr, lrows, ..
        } => {
            assert_array(p, a.p);
            assert_array(q, a.q);
            assert_array(lptr, a.lptr);
            assert_array(lrows, a.lrows);
        }
        ContextSparseArraysV1::Wide {
            p, q, lptr, lrows, ..
        } => {
            assert_array(p, a.p);
            assert_array(q, a.q);
            assert_array(lptr, a.lptr);
            assert_array(lrows, a.lrows);
        }
    }
}
#[test]
fn s2b_resource_public_actual_pattern_lifetimes() {
    for a in CASES {
        for width in WIDTHS {
            let w = widths(width);
            let c = ctx(100000, 24);
            assert_eq!(c.metadata_quote().shell_bytes, 8192);
            let j = job(&c, 100000);
            let (p, r, v) = source(&j, a);
            let perm = j.import_u64(a.p, &z()).unwrap().0;
            let order = if a.name.contains("reorder") || a.name.contains("leaves") {
                ContextSparseOrderV1::Provided(&perm)
            } else {
                ContextSparseOrderV1::Natural
            };
            let wp = Arc::downgrade(&p.owner.inner);
            let wr = Arc::downgrade(&r.owner.inner);
            let wv = Arc::downgrade(&v.owner.inner);
            let wo = Arc::downgrade(&perm.owner.inner);
            let view = j.validate_csc(input_shape(a), &p, &r, &v, &z()).unwrap();
            let b = c.snapshot().unwrap();
            let trace = Arc::new(Mutex::new(Vec::new()));
            let t = Arc::clone(&trace);
            let c2 = c.clone();
            let g = probe(move |e| {
                if site(e) {
                    t.lock().unwrap().push((e, c2.snapshot().unwrap()));
                }
            });
            let (plan, rr) = j
                .analyze_sparse_symbolic(&view, order, width, Some(a.f), Some(a.u), &z())
                .unwrap();
            drop(g);
            let d = plan.descriptor();
            assert_eq!((d.n, d.m, d.f, d.u), (a.n, a.rows.len() as u64, a.f, a.u));
            assert_eq!(rr.lengths, a.lengths);
            assert_eq!(
                rr.stage_requested_bytes,
                a.stage_words.map(|x| x * w as u128)
            );
            assert_eq!(
                rr.completed,
                [
                    a.rows.len() as u64 - a.n,
                    a.n,
                    a.n,
                    a.n,
                    a.n,
                    a.f - a.n,
                    a.f - a.n,
                    a.f,
                    a.f - a.n,
                    a.f - a.n,
                    a.f - a.n
                ]
            );
            let actual = rr.actual_capacity_bytes;
            assert_eq!(actual, a.lengths.map(|x| x * w));
            let end = c.snapshot().unwrap();
            assert_eq!(end.committed_bytes, b.committed_bytes + a.final_words * w);
            assert_eq!(
                end.peak_resident_bytes,
                b.committed_bytes + a.peak_words * w
            );
            assert_eq!(end.pending_bytes, 0);
            assert_eq!(end.live_owners, b.live_owners + 6);
            assert_eq!(end.live_reservations, 0);
            assert_eq!(end.work_spent - b.work_spent, rr.work.prepaid);
            assert_eq!(rr.work.prepaid - rr.work.authorized, rr.work.unused as u128);
            let tr = trace.lock().unwrap();
            let mut capacities = [0; 10];
            let mut pending = 0;
            let mut stages = 0;
            let mut drop_count = 0;
            let mut hash = 0;
            let mut core = 0;
            for (e, s) in tr.iter() {
                match *e {
                    TestPoint::SymbolicAfterStageReservation { stage: _ } => {
                        pending = a.live_words[[0, 2, 3, 6][stages]] * w;
                        assert_eq!(s.pending_bytes, pending);
                        stages += 1;
                    }
                    TestPoint::SymbolicAfterNative {
                        role: r,
                        requested_elements,
                        requested_bytes,
                        actual_capacity_elements,
                        actual_capacity_bytes,
                        ptr,
                        ..
                    } => {
                        let i = role(r);
                        assert_eq!(requested_elements, a.lengths[i]);
                        assert_eq!(requested_bytes, a.lengths[i] * w);
                        assert_eq!(actual_capacity_elements * w, actual_capacity_bytes);
                        assert_ne!(ptr, 0);
                        capacities[i] = actual_capacity_bytes;
                    }
                    TestPoint::SymbolicAfterScratchDrop { .. } => {
                        assert_eq!(s.pending_bytes, pending);
                    }
                    TestPoint::SymbolicAfterScratchRelease { role: r, .. } => {
                        pending -= capacities[role(r)];
                        assert_eq!(s.pending_bytes, pending);
                        drop_count += 1;
                    }
                    TestPoint::ContextSymbolicAfterCoreCharge {
                        authorized,
                        prepaid,
                        ..
                    } => {
                        assert!(prepaid >= authorized);
                        assert_eq!(s.work_spent - b.work_spent, prepaid);
                        core += 1;
                    }
                    TestPoint::ContextSymbolicBeforeHashWord { .. } => hash += 1,
                    TestPoint::ContextSymbolicBeforeAppend { role: r, .. } => {
                        assert!(capacities[role(r)] > 0)
                    }
                    _ => {}
                }
            }
            assert_eq!((stages, drop_count), (4, 4));
            assert_eq!(capacities, actual);
            assert_eq!(
                hash,
                a.ptr.len() as u128 + a.rows.len() as u128 + a.final_words as u128
            );
            assert_eq!(rr.work.authorized, core + hash + 37); // external native/stage/drop/shell/commit25, hash header/finish12
            if a.f == a.n {
                assert_eq!(core, 31 * a.n as u128 + 2);
                assert_eq!(rr.work.authorized, 38 * a.n as u128 + 42);
            }
            drop(tr);
            drop(p);
            drop(r);
            drop(v);
            drop(perm);
            assert!(wv.upgrade().is_none() && wo.upgrade().is_none());
            assert!(wp.upgrade().is_some() && wr.upgrade().is_some());
            let held = c.snapshot().unwrap().committed_bytes;
            assert_eq!(held as u128, d.distinct_backing_bytes);
            assert_eq!(
                held,
                8 * (a.ptr.len() + a.rows.len()) as u64 + a.final_words * w
            );
            let pp = j.pin_sparse_symbolic(&plan, &z()).unwrap();
            check_plan(&pp, a);
            drop(plan);
            assert_eq!(c.snapshot().unwrap().committed_bytes, held);
            drop(pp);
            assert_eq!(c.snapshot().unwrap().committed_bytes, 0);
            assert!(wp.upgrade().is_none() && wr.upgrade().is_none());
            println!(
                "{} width{w} F{} U{} core{core} paid{} authorized{} peak{}",
                a.name, a.f, a.u, rr.work.prepaid, rr.work.authorized, end.peak_resident_bytes
            );
        }
    }
}
#[test]
fn s2b_resource_public_fill_update_rollback() {
    let a = CASES.iter().find(|x| x.name == "star_center8").unwrap();
    for width in WIDTHS {
        for (f, u, code) in [
            (a.n - 1, a.u, ContextMeterCodeV1::FillLimit),
            (a.f - 1, a.u, ContextMeterCodeV1::FillLimit),
            (a.f, a.u - 1, ContextMeterCodeV1::UpdateLimit),
            (a.f - 1, a.u - 1, ContextMeterCodeV1::FillLimit),
        ] {
            let c = ctx(100000, 24);
            let j = job(&c, 100000);
            let (p, r, v) = source(&j, a);
            let view = j.validate_csc(input_shape(a), &p, &r, &v, &z()).unwrap();
            let old = c.snapshot().unwrap();
            let result = j.analyze_sparse_symbolic(
                &view,
                ContextSparseOrderV1::Natural,
                width,
                Some(f),
                Some(u),
                &z(),
            );
            let ContextSparseSymbolicErrorV1::Core(e) = result.err().unwrap() else {
                panic!("not core")
            };
            assert_eq!(e.code, code);
            let now = c.snapshot().unwrap();
            assert_eq!(now.pending_bytes, 0);
            assert_eq!(now.live_reservations, 0);
            assert_eq!(now.live_owners, old.live_owners);
            assert_eq!(now.committed_bytes, old.committed_bytes);
            assert_eq!(now.work_spent - old.work_spent, e.prepaid);
            if f < a.n {
                assert_eq!(now.allocator_attempts, old.allocator_attempts);
                assert_eq!(e.fill, 0);
            } else {
                assert_eq!(now.allocator_attempts - old.allocator_attempts, 6);
                assert_eq!(e.group, Some(WorkGroupV1::ReachCountUnique));
                assert_eq!(e.fill, a.f - 1);
                assert!(e.updates < a.u);
            }
        }
    }
}
#[test]
fn s2b_resource_public_cancel_cut_all_tiny() {
    let a = CASES.iter().find(|x| x.name == "single").unwrap();
    for width in WIDTHS {
        let count = Arc::new(AtomicUsize::new(0));
        let mut total = 0;
        for cut in 0.. {
            let c = ctx(100000, 24);
            let j = job(&c, 100000);
            let (p, r, v) = source(&j, a);
            let view = j.validate_csc(input_shape(a), &p, &r, &v, &z()).unwrap();
            let before = c.snapshot().unwrap();
            let cancel = Arc::new(z());
            let flag = Arc::clone(&cancel);
            let n = Arc::clone(&count);
            n.store(0, Ordering::Release);
            let selected = Arc::new(Mutex::new(None));
            let selected2 = Arc::clone(&selected);
            let g = probe(move |e| {
                if site(e) {
                    let i = n.fetch_add(1, Ordering::AcqRel);
                    if cut == i {
                        *selected2.lock().unwrap() = Some(e);
                        flag.store(true, Ordering::Release);
                    }
                }
            });
            let x = j.analyze_sparse_symbolic(
                &view,
                ContextSparseOrderV1::Natural,
                width,
                None,
                None,
                &cancel,
            );
            drop(g);
            if cut == 0 {
                assert!(x.is_err());
            }
            if !cancel.load(Ordering::Acquire) {
                total = cut;
                assert!(x.is_ok());
                drop(x);
                break;
            }
            if let Ok((p, _)) = x {
                assert_eq!(
                    *selected.lock().unwrap(),
                    Some(TestPoint::SymbolicAfterCommit)
                );
                drop(p);
            }
            let after = c.snapshot().unwrap();
            assert_eq!(after.committed_bytes, before.committed_bytes);
            assert_eq!(after.live_owners, before.live_owners);
            assert_eq!(after.pending_bytes, 0);
            assert_eq!(after.live_reservations, 0);
            assert_eq!(after.live_pin_slots, before.live_pin_slots);
            assert!(cut < 1000);
        }
        println!("width{} cancellation cuts {total}", widths(width));
        assert!(total > 100);
    }
}

#[test]
fn s2b_resource_public_true_extra_and_cap() {
    let a = CASES.iter().find(|x| x.name == "band7").unwrap();
    for width in WIDTHS {
        let w = widths(width);
        let extras = [1_u64, 0, 0, 2, 1, 0, 0, 2, 0, 1];
        let c = ctx(100000, 24);
        let j = job(&c, 100000);
        let (p, r, v) = source(&j, a);
        let view = j.validate_csc(input_shape(a), &p, &r, &v, &z()).unwrap();
        let b = c.snapshot().unwrap();
        let g = probe(move |e| {
            if let TestPoint::SymbolicBeforeNative { role: r, .. } = e {
                TEST_RESERVE_EXTRA.with(|q| q.set(extras[role(r)] as usize));
            }
        });
        let (plan, rr) = j
            .analyze_sparse_symbolic(
                &view,
                ContextSparseOrderV1::Natural,
                width,
                None,
                None,
                &z(),
            )
            .unwrap();
        drop(g);
        let actual = rr.actual_capacity_bytes;
        assert_eq!(
            actual,
            std::array::from_fn(|i| (a.lengths[i] + extras[i]) * w)
        );
        let finalb: [usize; 6] = [0, 1, 6, 7, 8, 9];
        let finalb = finalb.into_iter().map(|i| actual[i]).sum::<u64>();
        assert_eq!(
            c.snapshot().unwrap().committed_bytes,
            b.committed_bytes + finalb
        );
        assert_eq!(
            plan.descriptor().distinct_backing_bytes,
            8 * (a.ptr.len() + a.rows.len()) as u128 + finalb as u128
        );
        let live = [
            &[0usize, 1, 2, 3][..],
            &[0, 1, 2],
            &[0, 1, 2, 4, 5],
            &[0, 1, 2, 4, 5, 6, 7],
            &[0, 1, 4, 5, 6, 7],
            &[0, 1, 5, 6, 7],
            &[0, 1, 5, 6, 7, 8, 9],
            &[0, 1, 6, 7, 8, 9],
        ];
        let peak = live
            .iter()
            .map(|set| set.iter().map(|&i| actual[i]).sum::<u64>())
            .max()
            .unwrap();
        assert_eq!(
            c.snapshot().unwrap().peak_resident_bytes,
            b.committed_bytes + peak
        );
        drop(plan);
        assert_eq!(c.snapshot().unwrap().committed_bytes, b.committed_bytes);
        // Legal explicit context/job cap chosen from measured live peak; nominal requests fit but final actual extra may refuse.
        let cap = b.committed_bytes + peak - 1;
        let c = ctx(cap, 24);
        let j = job(&c, cap);
        let (p, r, v) = source(&j, a);
        let view = j.validate_csc(input_shape(a), &p, &r, &v, &z()).unwrap();
        let before = c.snapshot().unwrap();
        let g = probe(move |e| {
            if let TestPoint::SymbolicBeforeNative { role: r, .. } = e {
                TEST_RESERVE_EXTRA.with(|q| q.set(extras[role(r)] as usize));
            }
        });
        let result = j.analyze_sparse_symbolic(
            &view,
            ContextSparseOrderV1::Natural,
            width,
            None,
            None,
            &z(),
        );
        drop(g);
        let ContextSparseSymbolicErrorV1::Native(e) = result.err().unwrap() else {
            panic!("native cap")
        };
        assert_eq!(e.ledger.code, C::ResidentLimit);
        assert_eq!(e.ledger.cap, Some(cap as u128));
        assert_eq!(e.ledger.need, Some((cap + 1) as u128));
        let after = c.snapshot().unwrap();
        assert_eq!(after.live_owners, before.live_owners);
        assert_eq!(after.committed_bytes, before.committed_bytes);
        assert_eq!(after.pending_bytes, 0);
        assert_eq!(after.live_reservations, 0);
    }
}

#[test]
fn s2b_resource_public_native_pressure_and_pin_set() {
    use crate::resource_context_v1::{EnvironmentFactsV1 as Facts, ResourceFactV1 as Fact};
    let a = CASES.iter().find(|x| x.name == "band7").unwrap();
    for width in WIDTHS {
        let w = widths(width);
        let c = create_resource_context_v1(
            ResourceRequestV1::AdaptiveLocalV1 {
                ceilings: l(500000, 1_000_000),
                host_headroom: 0,
                disk_headroom: 0,
                facts: Facts {
                    observation_id: 1,
                    address_remaining: Fact::Known(100000),
                    process_group_remaining: Fact::NotApplicable,
                    commit_remaining: Fact::NotApplicable,
                    physical_available: Fact::NotApplicable,
                    disk_available: Fact::Known(0),
                    workers_available: Fact::Known(1),
                },
            },
            slots(24),
            &z(),
        )
        .unwrap();
        let j = job(&c, 500000);
        let (p, r, v) = source(&j, a);
        let view = j.validate_csc(input_shape(a), &p, &r, &v, &z()).unwrap();
        let before = c.snapshot().unwrap();
        let g = probe(|e| {
            if let TestPoint::SymbolicBeforeNative {
                role: SymbolicRoleV1::P,
                ..
            } = e
            {
                TEST_RESERVE_EXTRA.with(|q| q.set(30000));
            }
        });
        let result = j.analyze_sparse_symbolic(
            &view,
            ContextSparseOrderV1::Natural,
            width,
            None,
            None,
            &z(),
        );
        drop(g);
        let ContextSparseSymbolicErrorV1::Native(e) = result.err().unwrap() else {
            panic!("native pressure")
        };
        assert_eq!(
            (e.stage, e.phase, e.role, e.ledger.code),
            (
                Stage::Tree,
                Phase::Actual,
                Some(SymbolicRoleV1::P),
                C::HeadroomLimit
            )
        );
        assert_eq!(e.role_actual_capacity_bytes, Some((a.n + 30000) * w));
        assert_eq!(e.ledger.cap, Some(100000));
        let after = c.snapshot().unwrap();
        assert!(after.pressure_unknown);
        assert_eq!(after.committed_bytes, before.committed_bytes);
        assert_eq!(after.live_owners, before.live_owners);
        assert_eq!(after.pending_bytes, 0);
        assert_eq!(after.live_reservations, 0);
        assert_eq!(after.host_epoch_unmaterialized, 0);
        assert_eq!(
            after.host_epoch_materialized,
            before.host_epoch_materialized
        );
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 1);
        assert_eq!(after.allocator_returns - before.allocator_returns, 1);
        assert_eq!(after.accepted_allocations, before.accepted_allocations);
        let c = ctx(100000, 10);
        let plan = {
            let j = job(&c, 100000);
            let (p, r, v) = source(&j, a);
            let view = j.validate_csc(input_shape(a), &p, &r, &v, &z()).unwrap();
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
        let b = plan.descriptor().distinct_backing_bytes as u64;
        assert_eq!(c.snapshot().unwrap().committed_bytes, b);
        {
            let j = job(&c, b - 1);
            let before = c.snapshot().unwrap();
            let e = j.pin_sparse_symbolic(&plan, &z()).err().unwrap();
            assert_eq!(e.ledger.code, C::ResidentLimit);
            assert_eq!(e.ledger.need, Some(b as u128));
            assert_eq!(e.ledger.cap, Some((b - 1) as u128));
            assert_eq!(c.snapshot().unwrap(), before);
        }
        {
            let j = job(&c, b);
            let pins = j.pin_sparse_symbolic(&plan, &z()).unwrap();
            check_plan(&pins, a);
            assert_eq!(j.snapshot().unwrap().pinned_bytes, b);
            assert_eq!(j.snapshot().unwrap().distinct_pins, 8);
            drop(pins);
            assert_eq!(j.snapshot().unwrap().distinct_pins, 0);
            let x = j.import_u64(&[], &z()).unwrap().0;
            let y = j.import_u64(&[], &z()).unwrap().0;
            let z0 = j.import_u64(&[], &z()).unwrap().0;
            let before = c.snapshot().unwrap();
            let e = j.pin_sparse_symbolic(&plan, &z()).err().unwrap();
            assert_eq!(e.ledger.code, C::MetadataLimit);
            assert_eq!(e.ledger.dimension, Some(D::PinSlots));
            assert_eq!(e.ledger.need, Some(11));
            assert_eq!(e.ledger.cap, Some(10));
            assert_eq!(c.snapshot().unwrap(), before);
            drop((x, y, z0));
            drop(plan);
            assert_eq!(c.snapshot().unwrap().committed_bytes, 0);
        }
    }
}
