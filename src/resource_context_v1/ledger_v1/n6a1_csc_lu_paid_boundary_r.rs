//! Independent private R tests using real post-authorize and pre-commit hooks.
use super::*;
use std::{
    cell::RefCell,
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
type St = NativeCscLuStageV1;
type Site = NativeCscLuSiteV1;
type FP = NativeCscLuFactorProgressV1;
type XP = NativeCscLuSolveProgressV1;
type Progress = NativeCscLuProgressV1;
type Cause = NativeCscLuCauseV1;
type Error = NativeCscLuErrorV1;
static NO: AtomicBool = AtomicBool::new(false);
const PTR: [u64; 5] = [0, 2, 4, 7, 9];
const ROW: [u64; 9] = [0, 1, 0, 1, 0, 2, 3, 2, 3];
const VAL: [f64; 9] = [1., 1., 2., 1., 0.25, 1., 1., 2., 1.];
const RHS: [f64; 4] = [3.25, 2., 3., 2.];
const FACTOR_BYTES: u64 = 8 * (56 + 10 + 16 + 20);
const FINAL_BYTES: u64 = 8 * (56 + 10);
const SOLVE_BYTES: u64 = 8 * (4 + 27);
fn lim() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 1 << 20,
        work_credits: 1_000_000_000,
        payload_bytes: 1 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn make() -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(lim()),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 12,
            pins: 16,
            reservations: 12,
            metadata_bytes: 1_000_000,
        },
        &NO,
    )
    .unwrap()
}
fn pol() -> NativeCscLuPolicyV1 {
    NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::CertifiedPivots,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: 10,
    }
}
fn sp() -> NativeCscLuSolvePolicyV1 {
    NativeCscLuSolvePolicyV1 {
        audit: NativeCscLuAuditV1::ExactComponentwise,
        relative_tolerance_bits: 0,
    }
}
fn bank<'j>(j: &'j JobBudgetV1) -> (PinnedU64V1<'j>, PinnedU64V1<'j>, PinnedF64V1<'j>) {
    (
        j.import_u64(&PTR, &NO).unwrap().0,
        j.import_u64(&ROW, &NO).unwrap().0,
        j.import_f64(&VAL, &NO).unwrap().0,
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
fn src(m: &CanonicalCscViewV1<'_>) {
    assert_eq!(m.col_ptr(), PTR);
    assert_eq!(m.row_idx(), ROW);
    assert_eq!(m.values(), VAL);
}
fn factor_progress(e: &Error) -> FP {
    match e.progress {
        Progress::Factor(p) => p,
        _ => panic!("factor progress"),
    }
}
fn solve_progress(e: &Error) -> XP {
    match e.progress {
        Progress::Solve(p) => p,
        _ => panic!("solve progress"),
    }
}
#[derive(Clone, Copy, Debug)]
enum Cut {
    Action { stage: St, cost: u64, skip: u64 },
    Commit { factor: bool },
}
fn cut(stage: St, cost: u64) -> Cut {
    Cut::Action {
        stage,
        cost,
        skip: 0,
    }
}
#[derive(Clone, Copy)]
struct Hit {
    stage: St,
    site: Option<Site>,
    work: WorkPrepayReceiptV1,
    snapshot: ResourceContextSnapshotV1,
}
#[derive(Default)]
struct Trace {
    hit: Option<Hit>,
    costs: Vec<u64>,
    matches: u64,
}
struct Probe;
impl Drop for Probe {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| *p.borrow_mut() = None);
    }
}
fn install(
    ctx: &ResourceContextV1,
    flag: &Arc<AtomicBool>,
    cut: Cut,
) -> (Probe, Rc<RefCell<Trace>>) {
    let state = Rc::new(RefCell::new(Trace::default()));
    let data = state.clone();
    let c = ctx.clone();
    let b = flag.clone();
    TEST_PROBE.with(|p| {
        assert!(p.borrow().is_none());
        *p.borrow_mut() = Some(Box::new(move |pt| {
            let mut t = data.borrow_mut();
            let candidate = match pt {
                TestPoint::NativeCscLuAfterAction {
                    stage,
                    site,
                    cost,
                    work,
                } => {
                    t.costs.push(cost);
                    let selected = if let Cut::Action {
                        stage: s,
                        cost: k,
                        skip,
                    } = cut
                    {
                        if stage == s && cost == k {
                            let count = t.matches;
                            t.matches += 1;
                            count == skip
                        } else {
                            false
                        }
                    } else {
                        false
                    };
                    selected.then_some((stage, Some(site), work))
                }
                TestPoint::NativeCscLuBeforeCommit { factor, work } => {
                    matches!(cut,Cut::Commit{factor:f}if f==factor).then_some((
                        St::Commit,
                        None,
                        work,
                    ))
                }
                _ => None,
            };
            if let Some((stage, site, work)) = candidate {
                assert!(t.hit.is_none());
                t.hit = Some(Hit {
                    stage,
                    site,
                    work,
                    snapshot: c.snapshot().unwrap(),
                });
                b.store(true, Ordering::SeqCst);
            }
        }));
    });
    (Probe, state)
}
fn compare_failure(
    ctx: &ResourceContextV1,
    base: ResourceContextSnapshotV1,
    trace: &Rc<RefCell<Trace>>,
    e: &Error,
) -> Hit {
    let t = trace.borrow();
    let h = t.hit.expect("actual selected post-charge/pre-commit hook");
    let end = ctx.snapshot().unwrap();
    assert_eq!(e.stage, h.stage);
    if let Some(site) = h.site {
        assert_eq!(e.site, site);
    }
    assert!(
        matches!(e.cause,Cause::Ledger{error,..}if error.code==ResourceLedgerCodeV1::Cancelled)
    );
    assert_eq!(e.work, h.work);
    assert_eq!(e.work.actions, t.costs.len() as u128);
    assert_eq!(
        e.work.authorized,
        t.costs.iter().map(|&x| u128::from(x)).sum::<u128>()
    );
    assert_eq!(end.work_spent, h.snapshot.work_spent);
    assert_eq!(end.work_spent - base.work_spent, e.work.prepaid);
    assert_eq!(
        h.snapshot.committed_bytes, base.committed_bytes,
        "no published owner at actual hook"
    );
    assert_eq!(h.snapshot.payload_spent, base.payload_spent);
    clean(base, end);
    h
}
#[inline(never)]
fn factor_cancel(cut: Cut) {
    let ctx = make();
    let j = ctx.open_job(lim(), &NO).unwrap();
    let (p, r, v) = bank(&j);
    let m = j
        .validate_csc(CscShapeV1 { rows: 4, cols: 4 }, &p, &r, &v, &NO)
        .unwrap();
    let base = ctx.snapshot().unwrap();
    let flag = Arc::new(AtomicBool::new(false));
    let (probe, trace) = install(&ctx, &flag, cut);
    let e = j
        .factor_native_csc_lu_v1(&m, pol(), &flag)
        .err()
        .expect("never publish cancelled factor");
    drop(probe);
    let h = compare_failure(&ctx, base, &trace, &e);
    let p = factor_progress(&e);
    match cut {
        Cut::Action {
            stage: St::Metadata,
            ..
        } => {
            assert_eq!(p, FP::default());
            assert_eq!(h.snapshot.pending_bytes, base.pending_bytes);
        }
        Cut::Action {
            stage: St::Initialize,
            cost,
            ..
        } => {
            assert_eq!(cost, 56);
            assert_eq!(p.initialized, [0; 4]);
        }
        Cut::Action {
            stage: St::Ingest,
            cost,
            ..
        } => {
            assert_eq!(p.initialized, [56, 10, 16, 20]);
            assert_eq!(p.ingested, 0);
            assert_eq!(p.ingest_columns, u64::from(cost == 24));
        }
        Cut::Action {
            stage: St::PivotStart | St::PivotScan,
            ..
        } => {
            assert_eq!(p.ingested, 9);
            assert_eq!(p.pivot_scans, 0);
            assert_eq!(p.pivots, 0);
        }
        Cut::Action {
            stage: St::PivotRecord,
            ..
        } => {
            assert_eq!(p.pivot_scans, 2);
            assert_eq!(p.pivots, 0);
        }
        Cut::Action {
            stage: St::EliminateScan,
            ..
        } => {
            assert_eq!(p.eliminate_scans, 0);
            assert_eq!(p.multipliers, 0);
        }
        Cut::Action {
            stage: St::Multiplier,
            ..
        } => {
            assert_eq!(p.eliminate_scans, 1);
            assert_eq!(p.multipliers, 0);
        }
        Cut::Action {
            stage: St::MapRow, ..
        } => {
            assert_eq!(p.multipliers, 1);
            assert_eq!(p.map_visits, 0);
        }
        Cut::Action {
            stage: St::UpdateVisit,
            ..
        } => {
            assert_eq!(p.map_visits, 2);
            assert_eq!(p.update_visits, 0);
        }
        Cut::Action {
            stage: St::UpdateValue,
            ..
        } => {
            assert_eq!(p.update_visits, 1);
            assert_eq!(p.updates, 0);
        }
        Cut::Action {
            stage: St::InsertFill,
            ..
        } => {
            assert_eq!(h.site.unwrap().row, Some(1));
            assert_eq!(h.site.unwrap().column, Some(2));
            assert_eq!(p.updates, 1);
            assert_eq!(p.fill_insertions, 0);
        }
        Cut::Action {
            stage: St::Finalize,
            ..
        }
        | Cut::Commit { factor: true } => {
            assert_eq!(p.pivots, 4);
            assert_eq!(p.fill_insertions, 1);
        }
        _ => panic!("unexpected factor cut"),
    }
    let pending = match cut {
        Cut::Action {
            stage: St::Metadata,
            ..
        } => 0,
        Cut::Commit { factor: true } => FINAL_BYTES,
        _ => FACTOR_BYTES,
    };
    assert_eq!(h.snapshot.pending_bytes - base.pending_bytes, pending);
    src(&m);
    // Cancellation retained no factor; fresh real factor on same original source still succeeds.
    flag.store(false, Ordering::SeqCst);
    let (f, r) = j.factor_native_csc_lu_v1(&m, pol(), &flag).unwrap();
    assert_eq!(r.progress.pivots, 4);
    assert_eq!(r.progress.fill_insertions, 1);
    assert_eq!(f.descriptor().placements, 10);
    drop(f);
    clean(base, ctx.snapshot().unwrap());
}
#[test]
fn n6a1_r_private_paid_factor_prefix_and_precommit_cancel() {
    for c in [
        cut(St::Metadata, 64),
        cut(St::Initialize, 56),
        cut(St::Ingest, 2),
        cut(St::Ingest, 24),
        cut(St::PivotStart, 8),
        cut(St::PivotScan, 8),
        cut(St::PivotRecord, 8),
        cut(St::EliminateScan, 8),
        cut(St::Multiplier, 64),
        cut(St::MapRow, 4),
        cut(St::UpdateVisit, 4),
        cut(St::UpdateValue, 128),
        cut(St::InsertFill, 24),
        cut(St::Finalize, 64),
        Cut::Commit { factor: true },
    ] {
        factor_cancel(c);
    }
}
#[inline(never)]
fn solve_cancel(cut: Cut) {
    let ctx = make();
    let j = ctx.open_job(lim(), &NO).unwrap();
    let (p, r, v) = bank(&j);
    let m = j
        .validate_csc(CscShapeV1 { rows: 4, cols: 4 }, &p, &r, &v, &NO)
        .unwrap();
    let (f, _) = j.factor_native_csc_lu_v1(&m, pol(), &NO).unwrap();
    let b = j.import_f64(&RHS, &NO).unwrap().0;
    let d = f.descriptor();
    let iw = f.index_words().to_vec();
    let fv = f.factor_values().to_vec();
    let base = ctx.snapshot().unwrap();
    let flag = Arc::new(AtomicBool::new(false));
    let (probe, trace) = install(&ctx, &flag, cut);
    let e = j
        .solve_native_csc_lu_v1(&m, &f, &b, sp(), &flag)
        .err()
        .expect("never publish cancelled solution");
    drop(probe);
    let h = compare_failure(&ctx, base, &trace, &e);
    let p = solve_progress(&e);
    match cut {
        Cut::Action {
            stage: St::Metadata,
            ..
        } => assert_eq!(p, XP::default()),
        Cut::Action {
            stage: St::Forward,
            cost: 8,
            skip: 0,
        } => assert_eq!(p, XP::default()),
        Cut::Action {
            stage: St::Forward,
            cost: 4,
            ..
        } => {
            assert_eq!(p.forward_visits, 0);
            assert_eq!(p.forward_rows, 0);
        }
        Cut::Action {
            stage: St::Forward,
            cost: 2,
            ..
        } => {
            assert_eq!(p.forward_visits, 3);
            assert_eq!(p.forward_rows, 0);
            assert_eq!(p.forward_terms, 0);
        }
        Cut::Action {
            stage: St::Backward,
            cost: 8,
            skip: 0,
        } => {
            assert_eq!(
                (p.forward_rows, p.forward_visits, p.forward_terms),
                (4, 10, 2)
            );
            assert_eq!(p.backward_rows, 0);
            assert_eq!(p.backward_visits, 0);
        }
        Cut::Action {
            stage: St::Backward,
            cost: 4,
            ..
        } => {
            assert_eq!(p.backward_visits, 0);
            assert_eq!(p.backward_rows, 0);
        }
        Cut::Action {
            stage: St::AuditPlan,
            cost: 27,
            ..
        } => {
            assert_eq!(
                (p.backward_rows, p.backward_visits, p.backward_terms),
                (4, 10, 4)
            );
            assert_eq!(p.plan_initialized, 0);
        }
        Cut::Action {
            stage: St::AuditPlan,
            cost: 2,
            ..
        } => {
            assert_eq!(p.plan_initialized, 27);
            assert_eq!(p.plan_count_columns, 0);
        }
        Cut::Action {
            stage: St::AuditPlan,
            cost: 3,
            ..
        } => {
            assert_eq!(p.plan_count_columns, 1);
            assert_eq!(p.plan_count_entries, 0);
        }
        Cut::Action {
            stage: St::AuditPlan,
            cost: 4,
            ..
        } => {
            assert_eq!(p.plan_count_columns, 4);
            assert_eq!(p.plan_count_entries, 9);
            assert_eq!(p.plan_prefix_rows, 0);
        }
        Cut::Action {
            stage: St::AuditPlan,
            cost: 6,
            ..
        } => {
            assert_eq!(p.plan_emit_columns, 1);
            assert_eq!(p.plan_emit_entries, 0);
        }
        Cut::Action {
            stage: St::AuditRows,
            cost: 512 | 256,
            ..
        } => {
            assert_eq!(p.plan_verify_rows, 4);
            assert_eq!(p.audit_terms, 0);
            assert_eq!(p.audited_rows, 0);
        }
        Cut::Action {
            stage: St::AuditRows,
            cost: 2048 | 64,
            ..
        } => {
            assert_eq!(p.audit_terms, 3);
            assert_eq!(p.audited_rows, 0);
        }
        Cut::Action {
            stage: St::Finalize,
            ..
        }
        | Cut::Commit { factor: false } => {
            assert_eq!(p.audit_terms, 9);
            assert_eq!(p.audited_rows, 4);
        }
        _ => panic!("unexpected solve cut"),
    }
    let pending = match cut {
        Cut::Action {
            stage: St::Metadata,
            ..
        } => 0,
        Cut::Action {
            stage: St::Forward | St::Backward,
            ..
        }
        | Cut::Commit { factor: false } => 32,
        _ => SOLVE_BYTES,
    };
    assert_eq!(h.snapshot.pending_bytes - base.pending_bytes, pending);
    assert_eq!(f.descriptor(), d);
    assert_eq!(f.index_words(), iw);
    assert_eq!(f.factor_values(), fv);
    assert_eq!(b.as_slice(), RHS);
    src(&m);
    // Same authentic factor and source reused, no repeated factorization.
    flag.store(false, Ordering::SeqCst);
    let (x, r) = j.solve_native_csc_lu_v1(&m, &f, &b, sp(), &flag).unwrap();
    assert_eq!(r.factor, d);
    assert_eq!(x.as_slice(), &[1., 1., 1., 1.]);
    drop(x);
    clean(base, ctx.snapshot().unwrap());
}
#[test]
fn n6a1_r_private_paid_solve_prefix_and_precommit_cancel() {
    for c in [
        cut(St::Metadata, 64),
        cut(St::Forward, 8),
        cut(St::Forward, 4),
        cut(St::Forward, 2),
        cut(St::Backward, 8),
        cut(St::Backward, 4),
        cut(St::AuditPlan, 27),
        cut(St::AuditPlan, 2),
        cut(St::AuditPlan, 3),
        cut(St::AuditPlan, 4),
        cut(St::AuditPlan, 6),
        cut(St::AuditRows, 512),
        cut(St::AuditRows, 256),
        cut(St::AuditRows, 2048),
        cut(St::AuditRows, 64),
        cut(St::Finalize, 64),
        Cut::Commit { factor: false },
    ] {
        solve_cancel(c);
    }
}
