//! Independently frozen actual rank shared allocation and paid boundaries.
use super::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
type S = NativeCscRankStageV1;
type R = NativeCscRankRoleV1;
type Cause = NativeCscRankCauseV1;
type Site = NativeCscRankSiteV1;
static NO: AtomicBool = AtomicBool::new(false);
fn ring(n: u64) -> (Vec<u64>, Vec<u64>, Vec<f64>) {
    let mut p = vec![0];
    let mut r = Vec::new();
    let mut a = Vec::new();
    for j in 0..n {
        let mut pair = [(j, if j == 0 { 2. } else { 1. }), ((j + n - 1) % n, -1.)];
        pair.sort_unstable_by_key(|x| x.0);
        for (i, v) in pair {
            r.push(i);
            a.push(v);
        }
        p.push(r.len() as u64);
    }
    (p, r, a)
}
fn make() -> ResourceContextV1 {
    let l = lim();
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 4,
            pins: 6,
            reservations: 8,
            metadata_bytes: 1_000_000,
        },
        &NO,
    )
    .unwrap()
}
fn lim() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 1 << 20,
        work_credits: 1_000_000,
        payload_bytes: 1 << 20,
        disk_bytes: 0,
        workers: 1,
    }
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
fn bank<'j>(
    j: &'j JobBudgetV1,
    wcdd: bool,
    n: u64,
) -> (PinnedU64V1<'j>, PinnedU64V1<'j>, PinnedF64V1<'j>) {
    let x = if wcdd {
        ring(n)
    } else {
        ((0..=n).collect(), (0..n).collect(), vec![1.; n as usize])
    };
    (
        j.import_u64(&x.0, &NO).unwrap().0,
        j.import_u64(&x.1, &NO).unwrap().0,
        j.import_f64(&x.2, &NO).unwrap().0,
    )
}
#[test]
fn n5b1a_r_actual_allocation_release_order_and_phased_peak() {
    let ctx = make();
    let j = ctx.open_job(lim(), &NO).unwrap();
    let n = 17;
    let (p, r, a) = bank(&j, true, n);
    let m = j
        .validate_csc(CscShapeV1 { rows: n, cols: n }, &p, &r, &a, &NO)
        .unwrap();
    let base = ctx.snapshot().unwrap();
    let cc = ctx.clone();
    let events = Rc::new(RefCell::new(
        Vec::<(u8, R, u64, ResourceContextSnapshotV1)>::new(),
    ));
    let ev = events.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |p| {
            let e = match p {
                TestPoint::NativeCscRankBeforeNative {
                    role,
                    requested_elements,
                    requested_bytes,
                } => {
                    assert_eq!(requested_elements, n);
                    assert_eq!(
                        requested_bytes,
                        if matches!(role, R::RowState | R::ColumnState) {
                            n
                        } else {
                            8 * n
                        }
                    );
                    Some((0, role, requested_bytes))
                }
                TestPoint::NativeCscRankAfterNative {
                    role,
                    requested_elements,
                    requested_bytes,
                    actual_capacity_elements,
                    actual_capacity_bytes,
                    ptr,
                } => {
                    assert_eq!(requested_elements, n);
                    assert!(
                        actual_capacity_elements >= n
                            && actual_capacity_bytes >= requested_bytes
                            && ptr != 0
                    );
                    Some((1, role, actual_capacity_bytes))
                }
                TestPoint::NativeCscRankBeforeScratchDrop { role } => Some((2, role, 0)),
                TestPoint::NativeCscRankAfterScratchDrop { role } => Some((3, role, 0)),
                TestPoint::NativeCscRankAfterScratchRelease { role } => Some((4, role, 0)),
                _ => None,
            };
            if let Some((k, r, b)) = e {
                ev.borrow_mut().push((k, r, b, cc.snapshot().unwrap()));
            }
        }))
    });
    let got = j.certify_native_csc_rank_v1(&m, &NO).unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    let end = ctx.snapshot().unwrap();
    clean(base, end);
    let e = events.borrow();
    let roles = [
        R::Degree,
        R::ColumnXor,
        R::Queue,
        R::RowState,
        R::ColumnState,
        R::Diagonal,
        R::OffDiagonalUpper,
    ];
    for (i, role) in roles.into_iter().enumerate() {
        let pos = |k| e.iter().position(|x| x.0 == k && x.1 == role).unwrap();
        let q = [pos(0), pos(1), pos(2), pos(3), pos(4)];
        assert!(q.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(e[q[1]].2, got.actual_capacity_bytes[i].unwrap());
        assert_eq!(e[q[2]].3.pending_bytes, e[q[3]].3.pending_bytes);
        assert_eq!(e[q[3]].3.pending_bytes - e[q[4]].3.pending_bytes, e[q[1]].2);
    }
    let release_xor = e
        .iter()
        .position(|x| x.0 == 4 && x.1 == R::ColumnXor)
        .unwrap();
    let release_degree = e.iter().position(|x| x.0 == 4 && x.1 == R::Degree).unwrap();
    let start_diag = e
        .iter()
        .position(|x| x.0 == 0 && x.1 == R::Diagonal)
        .unwrap();
    assert!(release_degree < start_diag && release_xor < start_diag);
    assert_eq!(e.iter().filter(|x| x.0 == 0).count(), 7);
    assert_eq!(e.iter().filter(|x| x.0 == 4).count(), 7);
    assert!(e.iter().all(|x| x.3.live_owners == base.live_owners
        && x.3.live_pin_slots == base.live_pin_slots
        && x.3.committed_bytes == base.committed_bytes));
}
#[derive(Clone, Copy)]
enum Cut {
    Before(S),
    AfterPay(S),
    AfterActual(S),
    BeforeNative(R),
    AfterNative(R),
    BeforeDrop(R),
    BeforeSeal,
}
#[inline(never)]
fn cancel_lane(cut: Cut, wcdd: bool) {
    let ctx = make();
    let j = ctx.open_job(lim(), &NO).unwrap();
    let n = 17;
    let (p, r, a) = bank(&j, wcdd, n);
    let m = j
        .validate_csc(CscShapeV1 { rows: n, cols: n }, &p, &r, &a, &NO)
        .unwrap();
    let base = ctx.snapshot().unwrap();
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    let cc = ctx.clone();
    let hit = Rc::new(Cell::new(
        None::<(ResourceContextSnapshotV1, Option<WorkPrepayReceiptV1>)>,
    ));
    let h = hit.clone();
    let actions = Rc::new(RefCell::new(Vec::<(u8, S, Site, u64)>::new()));
    let acts = actions.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            let mut receipt = None;
            let selected = match pt {
                TestPoint::NativeCscRankBeforeAction { stage, site, cost } => {
                    acts.borrow_mut().push((0, stage, site, cost));
                    matches!(cut,Cut::Before(s) if stage==s)
                }
                TestPoint::NativeCscRankAfterAction {
                    stage,
                    site,
                    cost,
                    work,
                } => {
                    acts.borrow_mut().push((1, stage, site, cost));
                    receipt = Some(work);
                    matches!(cut,Cut::AfterPay(s) if stage==s)
                }
                TestPoint::NativeCscRankActualAction { stage, site } => {
                    acts.borrow_mut().push((2, stage, site, 0));
                    matches!(cut,Cut::AfterActual(s) if stage==s)
                }
                TestPoint::NativeCscRankBeforeNative { role, .. } => {
                    matches!(cut,Cut::BeforeNative(r) if role==r)
                }
                TestPoint::NativeCscRankAfterNative { role, .. } => {
                    matches!(cut,Cut::AfterNative(r) if role==r)
                }
                TestPoint::NativeCscRankBeforeScratchDrop { role } => {
                    matches!(cut,Cut::BeforeDrop(r) if role==r)
                }
                TestPoint::NativeCscRankBeforeSeal { work } => {
                    receipt = Some(work);
                    matches!(cut, Cut::BeforeSeal)
                }
                _ => false,
            };
            if selected && h.get().is_none() {
                h.set(Some((cc.snapshot().unwrap(), receipt)));
                f.store(true, Ordering::SeqCst);
            }
        }))
    });
    let e = j.certify_native_csc_rank_v1(&m, &flag).unwrap_err();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    let end = ctx.snapshot().unwrap();
    clean(base, end);
    let (at, receipt) = hit.get().expect("genuine selected rank boundary");
    assert!(
        matches!(e.cause,Cause::Ledger{error}|Cause::Native{error,..} if error.code==ResourceLedgerCodeV1::Cancelled)
    );
    assert_eq!(end.work_spent, at.work_spent);
    assert_eq!(end.work_spent - base.work_spent, e.work.prepaid);
    if let Some(w) = receipt {
        assert_eq!(e.work, w);
    }
    let trace = actions.borrow();
    let actual = trace.iter().filter(|x| x.0 == 2).count() as u128;
    let paid = trace.iter().filter(|x| x.0 == 1).count() as u128;
    assert_eq!(paid, e.work.actions);
    if let Cut::AfterPay(s) | Cut::Before(s) = cut {
        assert_eq!(e.stage, s);
        assert_eq!(
            trace.last().unwrap().0,
            if matches!(cut, Cut::AfterPay(_)) {
                1
            } else {
                0
            }
        );
        assert_eq!(actual + u128::from(matches!(cut, Cut::AfterPay(_))), paid);
    }
    if let Cut::BeforeSeal = cut {
        assert_eq!(e.stage, S::Seal);
        assert_eq!(actual, paid);
        assert_eq!(at.pending_bytes, 0);
        assert_eq!(e.work.barriers, if wcdd { 2 } else { 1 });
    }
    assert_eq!(m.row_idx(), r.as_slice());
    assert_eq!(m.values(), a.as_slice());
    assert_eq!(m.col_ptr(), p.as_slice());
}
#[test]
fn n5b1a_r_actual_paid_cancellation_across_phases() {
    for stage in [
        S::Metadata,
        S::Initialize,
        S::Count,
        S::Seed,
        S::ActiveSet,
        S::DominanceInit,
        S::DominanceScan,
        S::DominanceCheck,
        S::Reach,
        S::Verify,
    ] {
        cancel_lane(Cut::Before(stage), true);
        cancel_lane(Cut::AfterPay(stage), true);
        cancel_lane(Cut::AfterActual(stage), true);
    }
    for cut in [
        Cut::Before(S::Peel),
        Cut::AfterPay(S::Peel),
        Cut::AfterActual(S::Peel),
        Cut::BeforeSeal,
    ] {
        cancel_lane(cut, false);
    }
    for role in [R::Degree, R::Queue, R::Diagonal, R::OffDiagonalUpper] {
        cancel_lane(Cut::BeforeNative(role), true);
        cancel_lane(Cut::AfterNative(role), true);
        cancel_lane(Cut::BeforeDrop(role), true);
    }
    cancel_lane(Cut::BeforeSeal, true);
}
// Independent source-audit regression. Test-only private view reconstruction
// changes only descriptive metadata, while actual original pins and slices
// remain borrowed. All alternate owners really exist and remain live.
#[test]
fn n5b1a_r_actual_descriptor_owner_and_capacity_identity_before_rank_work() {
    let ctx = make();
    let j = ctx.open_job(lim(), &NO).unwrap();
    let n = 17;
    let (p, r, a) = bank(&j, true, n);
    let m = j
        .validate_csc(CscShapeV1 { rows: n, cols: n }, &p, &r, &a, &NO)
        .unwrap();
    let orig = m.descriptor();
    for role in [R::Degree, R::ColumnXor, R::Diagonal] {
        // make() has four actual owner slots: exactly three source owners
        // plus this real same-capacity alternate; it drops each iteration.
        let mut bad_desc = orig;
        let alternate_u64;
        let alternate_f64;
        match role {
            R::Degree => {
                alternate_u64 = j.import_u64(p.as_slice(), &NO).unwrap().0;
                assert_eq!(alternate_u64.capacity_bytes(), orig.ptr_capacity_bytes);
                assert_ne!(alternate_u64.owner_id(), orig.ptr_owner);
                bad_desc.ptr_owner = alternate_u64.owner_id();
            }
            R::ColumnXor => {
                alternate_u64 = j.import_u64(r.as_slice(), &NO).unwrap().0;
                assert_eq!(alternate_u64.capacity_bytes(), orig.row_capacity_bytes);
                assert_ne!(alternate_u64.owner_id(), orig.row_owner);
                bad_desc.row_owner = alternate_u64.owner_id();
            }
            R::Diagonal => {
                alternate_f64 = j.import_f64(a.as_slice(), &NO).unwrap().0;
                assert_eq!(alternate_f64.capacity_bytes(), orig.value_capacity_bytes);
                assert_ne!(alternate_f64.owner_id(), orig.value_owner);
                bad_desc.value_owner = alternate_f64.owner_id();
            }
            _ => unreachable!(),
        }
        assert_bad_rank_identity(&j, &m, bad_desc, &ctx);
    }
    for i in 0..3 {
        let mut bad = orig;
        match i {
            0 => bad.ptr_capacity_bytes += 8,
            1 => bad.row_capacity_bytes += 8,
            _ => bad.value_capacity_bytes += 8,
        }
        bad.distinct_backing_bytes += 8;
        assert_bad_rank_identity(&j, &m, bad, &ctx);
    }
    // Real original view still authentic and healthy, and can execute the
    // actual certificate after all six rejected metadata collisions.
    let ok = j.certify_native_csc_rank_v1(&m, &NO).unwrap();
    assert_eq!(ok.matrix, orig);
    assert_eq!(
        ok.outcome,
        NativeCscRankOutcomeV1::Proven {
            proof: NativeCscRankProofV1::WeaklyChainedDominant
        }
    );
}
#[inline(never)]
fn assert_bad_rank_identity(
    j: &JobBudgetV1,
    m: &CanonicalCscViewV1<'_>,
    descriptor: NativeCscDescriptorV1,
    ctx: &ResourceContextV1,
) {
    let forged = CanonicalCscViewV1 {
        _job: m._job,
        descriptor,
        ptr: m.ptr,
        rows: m.rows,
        values: m.values,
        ptr_pin: m.ptr_pin,
        row_pin: m.row_pin,
        value_pin: m.value_pin,
    };
    let before = ctx.snapshot().unwrap();
    let j0 = j.snapshot().unwrap();
    let e = j.certify_native_csc_rank_v1(&forged, &NO).unwrap_err();
    assert_eq!(e.stage, S::Bind);
    assert!(matches!(
        e.cause,
        Cause::Input {
            code: NativeCscRankInputCodeV1::WrongSource,
            ..
        }
    ));
    assert_eq!(e.work, WorkPrepayReceiptV1::default());
    assert_eq!(e.actual_capacity_bytes, [None; 7]);
    assert_eq!(e.requested_bytes, [0; 7]);
    assert_eq!(ctx.snapshot().unwrap(), before);
    assert_eq!(j.snapshot().unwrap(), j0);
    assert_eq!(
        ctx.snapshot().unwrap().health,
        ResourceLedgerHealthV1::Ready
    );
}
