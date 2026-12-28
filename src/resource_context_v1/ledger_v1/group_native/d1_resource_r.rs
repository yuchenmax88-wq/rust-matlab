use super::*;
use std::sync::atomic::AtomicUsize;
struct Case {
    name: &'static str,
    nodes: u64,
    unknowns: u64,
    terms: u64,
    nnz: u64,
    records: &'static [u64],
    params: &'static [u64],
    ptr: &'static [u64],
    rows: &'static [u64],
    value_bits: &'static [u64],
    rhs_bits: &'static [u64],
    lengths: [u64; 7],
    requested_bytes: [u128; 7],
}
const CASES: &[Case] = include!("d1-cases.rs");
use NativeDcCompileErrorV2 as DCE;
use NativeDcCompileStageV2 as S;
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
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 4,
        owners: 32,
        reservations: 16,
        pins: 32,
        metadata_bytes: u64::MAX,
    }
}
fn ctx(r: u64, w: u128) -> ResourceContextV1 {
    create_resource_context_v1(ResourceRequestV1::ExplicitV1(lim(r, w)), slots(), &z()).unwrap()
}
fn job(c: &ResourceContextV1, r: u64, w: u128) -> JobBudgetV1 {
    let mut l = lim(r, w);
    l.workers = 1;
    c.open_job(l, &z()).unwrap()
}
fn params(c: &Case) -> Vec<f64> {
    c.params.iter().copied().map(f64::from_bits).collect()
}
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| {
            p.replace(None);
        });
        TEST_RESERVE_EXTRA.with(|x| x.set(0));
    }
}
fn probe(f: impl FnMut(TestPoint) + 'static) -> Guard {
    TEST_PROBE.with(|p| {
        assert!(p.borrow().is_none());
        p.replace(Some(Box::new(f)));
    });
    Guard
}
fn clean(c: &ResourceContextV1, b: ResourceContextSnapshotV1) {
    let q = c.snapshot().unwrap();
    assert_eq!(
        (
            q.committed_bytes,
            q.live_owners,
            q.live_pin_slots,
            q.pending_bytes,
            q.live_reservations,
            q.payload_spent,
            q.health
        ),
        (
            b.committed_bytes,
            b.live_owners,
            b.live_pin_slots,
            0,
            0,
            b.payload_spent,
            H::Ready
        )
    );
}
fn work(e: &DCE) -> WorkPrepayReceiptV1 {
    match e {
        DCE::Input { work, .. }
        | DCE::Ledger { work, .. }
        | DCE::Native { work, .. }
        | DCE::Physics { work, .. } => *work,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Site {
    BeforeAction(S, Option<u64>, u64),
    AfterAction(S, Option<u64>, u64, u128, u128),
    BeforeNative(usize),
    AfterNative(usize),
    Material(usize),
    BeforeDrop(usize),
    AfterDrop(usize),
    Release(usize),
    BeforeShell(usize),
    AfterShell(usize),
    BeforeCommit,
    AfterCommit,
}
fn site(e: TestPoint) -> Option<Site> {
    match e {
        TestPoint::MnaBeforeAction { stage, index, cost } => {
            Some(Site::BeforeAction(stage, index, cost))
        }
        TestPoint::MnaAfterAction {
            stage,
            index,
            cost,
            authorized,
            prepaid,
        } => Some(Site::AfterAction(stage, index, cost, authorized, prepaid)),
        TestPoint::MnaBeforeNative { role, .. } => Some(Site::BeforeNative(role)),
        TestPoint::MnaAfterNative { role, .. } => Some(Site::AfterNative(role)),
        TestPoint::MnaAfterMaterialization { role } => Some(Site::Material(role)),
        TestPoint::MnaBeforeScratchDrop { role } => Some(Site::BeforeDrop(role)),
        TestPoint::MnaAfterScratchDrop { role } => Some(Site::AfterDrop(role)),
        TestPoint::MnaAfterScratchRelease { role } => Some(Site::Release(role)),
        TestPoint::MnaBeforeShell { role } => Some(Site::BeforeShell(role)),
        TestPoint::MnaAfterShell { role } => Some(Site::AfterShell(role)),
        TestPoint::MnaBeforeCommit => Some(Site::BeforeCommit),
        TestPoint::MnaAfterCommit => Some(Site::AfterCommit),
        _ => None,
    }
}
fn ptrs(c: &NativeDcCompiledV2<'_>) -> [usize; 4] {
    let v = c.canonical_csc(&z()).unwrap();
    [
        v.col_ptr().as_ptr() as usize,
        v.row_idx().as_ptr() as usize,
        v.values().as_ptr() as usize,
        c.rhs().as_slice().as_ptr() as usize,
    ]
}
fn check_math(c: &NativeDcCompiledV2<'_>, f: &Case) {
    let v = c.canonical_csc(&z()).unwrap();
    assert_eq!(v.col_ptr(), f.ptr);
    assert_eq!(v.row_idx(), f.rows);
    assert_eq!(
        v.values().iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        f.value_bits
    );
    assert_eq!(
        c.rhs()
            .as_slice()
            .iter()
            .map(|v| v.to_bits())
            .collect::<Vec<_>>(),
        f.rhs_bits
    );
    let d = v.descriptor();
    assert_eq!(d.nnz, f.nnz);
    assert_eq!(d.ptr_owner, c.receipt().owner_ids[0]);
    assert_eq!(d.row_owner, c.receipt().owner_ids[1]);
    assert_eq!(d.value_owner, c.receipt().owner_ids[2]);
    assert_eq!(c.rhs().owner_id(), c.receipt().owner_ids[3]);
}
#[test]
fn d1_resource_public_actual_native_roles_and_math() {
    for f in CASES {
        let c = ctx(65536, 100000);
        let j = job(&c, 65536, 100000);
        let a = j.import_u64(f.records, &z()).unwrap().0;
        let b = j.import_f64(&params(f), &z()).unwrap().0;
        let before = c.snapshot().unwrap();
        let rec = Arc::new(Mutex::new(Vec::new()));
        let rr = Arc::clone(&rec);
        let native = Arc::new(Mutex::new(Vec::new()));
        let nr = Arc::clone(&native);
        let g = probe(move |e| {
            if let Some(x) = site(e) {
                rr.lock().unwrap().push(x);
            }
            if let TestPoint::MnaAfterNative {
                role,
                requested_bytes,
                actual_capacity_bytes,
                ptr,
                ..
            } = e
            {
                nr.lock()
                    .unwrap()
                    .push((role, requested_bytes, actual_capacity_bytes, ptr));
            }
        });
        let out = j.compile_linear_dc_v2(f.nodes, &a, &b, &z()).unwrap();
        drop(g);
        let r = out.receipt();
        let now = c.snapshot().unwrap();
        assert_eq!(
            (r.nodes, r.unknowns, r.terms, r.nnz),
            (f.nodes, f.unknowns, f.terms, f.nnz)
        );
        assert_eq!(r.lengths, f.lengths);
        assert_eq!(r.requested_bytes, f.requested_bytes);
        assert_eq!(r.source_owner_ids, [a.owner_id(), b.owner_id()]);
        assert_eq!(out.source_records().owner_id(), a.owner_id());
        assert_eq!(out.source_parameters().owner_id(), b.owner_id());
        assert_eq!(
            out.source_records().as_slice().as_ptr(),
            a.as_slice().as_ptr()
        );
        assert_eq!(
            out.source_parameters().as_slice().as_ptr(),
            b.as_slice().as_ptr()
        );
        assert_eq!(out.source_records().as_slice(), f.records);
        assert_eq!(
            out.source_parameters()
                .as_slice()
                .iter()
                .map(|x| x.to_bits())
                .collect::<Vec<_>>(),
            f.params
        );
        for i in 0..4 {
            for k in 0..i {
                assert_ne!(r.owner_ids[i], r.owner_ids[k]);
            }
        }
        let n = native.lock().unwrap();
        assert_eq!(n.len(), 7);
        for (i, &(role, requested, actual, _)) in n.iter().enumerate() {
            assert_eq!(role, i);
            assert_eq!(requested as u128, f.requested_bytes[i]);
            assert_eq!(actual, r.actual_capacity_bytes[i]);
            assert!(actual >= requested);
        }
        let ps = ptrs(&out);
        for i in 0..4 {
            assert_eq!(ps[i], n[3 + i].3);
        }
        check_math(&out, f);
        assert_eq!(
            now.committed_bytes - before.committed_bytes,
            r.actual_capacity_bytes[3..].iter().sum::<u64>()
        );
        assert_eq!(now.live_owners - before.live_owners, 4);
        assert_eq!(now.payload_spent, before.payload_spent);
        assert_eq!(now.work_spent - before.work_spent, r.work.prepaid);
        assert_eq!(now.allocator_attempts - before.allocator_attempts, 7);
        assert_eq!(now.allocator_returns - before.allocator_returns, 7);
        assert_eq!(now.accepted_allocations - before.accepted_allocations, 7);
        assert_eq!(now.pending_bytes, 0);
        let src = before.committed_bytes;
        let cap = r.actual_capacity_bytes;
        assert_eq!(
            now.peak_resident_bytes,
            src + [
                cap[0] + cap[1],
                cap[0] + cap[1] + cap[2],
                cap[0] + cap[2] + cap[3..].iter().sum::<u64>()
            ]
            .into_iter()
            .max()
            .unwrap()
        );
        let sites = rec.lock().unwrap();
        let pos = |x: Site| sites.iter().position(|&y| y == x).unwrap();
        assert!(pos(Site::Release(1)) < pos(Site::BeforeNative(3)));
        for role in [0, 2] {
            assert!(pos(Site::BeforeDrop(role)) < pos(Site::AfterDrop(role)));
            assert!(pos(Site::AfterDrop(role)) < pos(Site::Release(role)));
            assert!(pos(Site::Release(role)) < pos(Site::BeforeShell(3)));
        }
        for role in 3..7 {
            assert!(pos(Site::BeforeShell(role)) < pos(Site::AfterShell(role)));
            assert!(pos(Site::AfterShell(role)) < pos(Site::BeforeCommit));
        }
        assert!(pos(Site::BeforeCommit) < pos(Site::AfterCommit));
        let costs = |st: S| {
            sites
                .iter()
                .map(|e| match e {
                    Site::AfterAction(s, _, cost, _, _) if *s == st => *cost as u128,
                    _ => 0,
                })
                .sum::<u128>()
        };
        assert_eq!(costs(S::Validate), 16 * u128::from(r.devices));
        assert_eq!(
            costs(S::Count),
            2 * u128::from(f.unknowns) + 64 * u128::from(r.devices)
        );
        assert_eq!(
            costs(S::Emit),
            u128::from(f.unknowns) + 64 * u128::from(r.devices)
        );
        if f.name == "simple" {
            assert_eq!((r.work.authorized, r.work.actions), (298, 16));
        }
        drop(out);
        clean(&c, before);
    }
}
#[test]
fn d1_resource_public_real_stage_short_caps_and_spare() {
    let f = &CASES[0];
    let c = ctx(65536, 100000);
    let j = job(&c, 65536, 100000);
    let a = j.import_u64(f.records, &z()).unwrap().0;
    let b = j.import_f64(&params(f), &z()).unwrap().0;
    let source = a.capacity_bytes() + b.capacity_bytes();
    let out = j.compile_linear_dc_v2(f.nodes, &a, &b, &z()).unwrap();
    let obs = out.receipt().actual_capacity_bytes;
    drop(out);
    let req = f.requested_bytes.map(|x| x as u64);
    let bounds = [
        source + req[0] + req[1],
        source + obs[0] + obs[1] + req[2],
        source + obs[0] + obs[2] + req[3..].iter().sum::<u64>(),
    ];
    for (i, (stage, prev)) in [(S::Count, 0), (S::Emit, 2), (S::Publish, 3)]
        .into_iter()
        .enumerate()
    {
        let cap = bounds[i] - 1;
        let c = ctx(cap, 100000);
        let j = job(&c, cap, 100000);
        let a = j.import_u64(f.records, &z()).unwrap().0;
        let b = j.import_f64(&params(f), &z()).unwrap().0;
        assert_eq!(a.capacity_bytes() + b.capacity_bytes(), source);
        let before = c.snapshot().unwrap();
        let err = j.compile_linear_dc_v2(f.nodes, &a, &b, &z()).err().unwrap();
        match err {
            DCE::Native {
                stage: s,
                role,
                phase,
                error,
                ..
            } => {
                assert_eq!(s, stage);
                assert_eq!(role, None);
                assert_eq!(phase, GroupPhaseV1::Admission);
                assert_eq!(error.code, C::ResidentLimit);
                assert_eq!(error.cap, Some(cap as u128));
                assert_eq!(error.need, Some(bounds[i] as u128));
            }
            _ => panic!("stage cap: {err:?}"),
        }
        let now = c.snapshot().unwrap();
        assert_eq!(now.allocator_attempts - before.allocator_attempts, prev);
        assert_eq!(now.allocator_returns - before.allocator_returns, prev);
        assert_eq!(now.accepted_allocations - before.accepted_allocations, prev);
        assert_eq!(now.work_spent - before.work_spent, work(&err).prepaid);
        clean(&c, before);
    }
    for role in [0usize, 2, 4, 6] {
        let f = &CASES[1];
        let c = ctx(65536, 10000);
        let j = job(&c, 65536, 10000);
        let a = j.import_u64(f.records, &z()).unwrap().0;
        let b = j.import_f64(&params(f), &z()).unwrap().0;
        let before = c.snapshot().unwrap();
        let actual = Arc::new(Mutex::new(None));
        let aa = Arc::clone(&actual);
        let g = probe(move |e| match e {
            TestPoint::MnaBeforeNative { role: r, .. } if r == role => {
                TEST_RESERVE_EXTRA.with(|q| q.set(1))
            }
            TestPoint::MnaAfterNative {
                role: r,
                actual_capacity_bytes,
                ..
            } if r == role => {
                *aa.lock().unwrap() = Some(actual_capacity_bytes);
                TEST_RESERVE_EXTRA.with(|q| q.set(0));
            }
            _ => {}
        });
        let o = j.compile_linear_dc_v2(f.nodes, &a, &b, &z()).unwrap();
        drop(g);
        let r = o.receipt();
        assert_eq!(
            r.actual_capacity_bytes[role],
            actual.lock().unwrap().unwrap()
        );
        assert!(u128::from(r.actual_capacity_bytes[role]) > r.requested_bytes[role]);
        check_math(&o, f);
        assert_eq!(
            c.snapshot().unwrap().committed_bytes - before.committed_bytes,
            r.actual_capacity_bytes[3..].iter().sum::<u64>()
        );
        drop(o);
        clean(&c, before);
    }
    // True extra over global final stage cap on simple fixture, exact actual rejected before use.
    let f = &CASES[1];
    let c = ctx(224, 10000);
    let j = job(&c, 224, 10000);
    let a = j.import_u64(f.records, &z()).unwrap().0;
    let b = j.import_f64(&params(f), &z()).unwrap().0;
    assert_eq!(a.capacity_bytes() + b.capacity_bytes(), 96);
    let before = c.snapshot().unwrap();
    let g = probe(|e| {
        if let TestPoint::MnaBeforeNative { role: 6, .. } = e {
            TEST_RESERVE_EXTRA.with(|q| q.set(1));
        }
    });
    let err = j.compile_linear_dc_v2(f.nodes, &a, &b, &z()).err().unwrap();
    drop(g);
    match err {
        DCE::Native {
            stage,
            role,
            phase,
            error,
            actual_capacity_bytes,
            ..
        } => {
            assert_eq!(stage, S::Publish);
            assert_eq!(role, Some(NativeDcCompileRoleV2::Rhs));
            assert_eq!(phase, GroupPhaseV1::Actual);
            assert_eq!(error.code, C::ResidentLimit);
            assert!(actual_capacity_bytes[6].unwrap() > 8);
        }
        _ => panic!("real extra: {err:?}"),
    }
    assert_eq!(
        c.snapshot().unwrap().work_spent - before.work_spent,
        work(&err).prepaid
    );
    clean(&c, before);
}
#[test]
fn d1_resource_public_exact_public_work_floors() {
    let f = &CASES[1];
    for (cap, stage, authorized, attempts) in [
        (187, S::Count, 32, 0),
        (316, S::Emit, 162, 2),
        (323, S::Publish, 294, 3),
    ] {
        let c = ctx(4096, cap);
        let j = job(&c, 4096, cap);
        let a = j.import_u64(f.records, &z()).unwrap().0;
        let b = j.import_f64(&params(f), &z()).unwrap().0;
        let before = c.snapshot().unwrap();
        assert_eq!(before.work_spent, 26);
        let e = j.compile_linear_dc_v2(f.nodes, &a, &b, &z()).err().unwrap();
        match e {
            DCE::Native {
                stage: s,
                role,
                phase,
                error,
                ..
            } => {
                assert_eq!(s, stage);
                assert_eq!(role, None);
                assert_eq!(phase, GroupPhaseV1::Admission);
                assert_eq!(error.code, C::WorkLimit);
            }
            _ => panic!("work floor: {e:?}"),
        }
        assert_eq!(work(&e).authorized, authorized);
        assert_eq!(work(&e).prepaid, cap - 26);
        let now = c.snapshot().unwrap();
        assert_eq!(now.work_spent, cap);
        assert_eq!(now.allocator_attempts - before.allocator_attempts, attempts);
        clean(&c, before);
    }
    let c = ctx(4096, 324);
    let j = job(&c, 4096, 324);
    let a = j.import_u64(f.records, &z()).unwrap().0;
    let b = j.import_f64(&params(f), &z()).unwrap().0;
    let before = c.snapshot().unwrap();
    let o = j.compile_linear_dc_v2(f.nodes, &a, &b, &z()).unwrap();
    let r = o.receipt();
    assert_eq!(
        (
            r.work.prepaid,
            r.work.authorized,
            r.work.unused,
            r.work.actions
        ),
        (298, 298, 0, 16)
    );
    assert_eq!(c.snapshot().unwrap().work_spent, 324);
    drop(o);
    clean(&c, before);
}
#[test]
fn d1_resource_public_authority_and_shape_refusal() {
    let f = &CASES[1];
    let c = ctx(4096, 10000);
    let j = job(&c, 4096, 10000);
    let k = job(&c, 4096, 10000);
    let a = j.import_u64(f.records, &z()).unwrap().0;
    let b = j.import_f64(&params(f), &z()).unwrap().0;
    let ka = k.import_u64(f.records, &z()).unwrap().0;
    let kb = k.import_f64(&params(f), &z()).unwrap().0;
    let c2 = ctx(4096, 10000);
    let j2 = job(&c2, 4096, 10000);
    let fa = j2.import_u64(f.records, &z()).unwrap().0;
    let fb = j2.import_f64(&params(f), &z()).unwrap().0;
    let before = c.snapshot().unwrap();
    let before2 = c2.snapshot().unwrap();
    for (ar, pr, operand, code) in [
        (
            &ka,
            &b,
            NativeDcCompileOperandV2::Topology,
            NativeDcCompileCodeV2::WrongJob,
        ),
        (
            &a,
            &kb,
            NativeDcCompileOperandV2::Parameters,
            NativeDcCompileCodeV2::WrongJob,
        ),
        (
            &fa,
            &b,
            NativeDcCompileOperandV2::Topology,
            NativeDcCompileCodeV2::ForeignContext,
        ),
        (
            &a,
            &fb,
            NativeDcCompileOperandV2::Parameters,
            NativeDcCompileCodeV2::ForeignContext,
        ),
    ] {
        let e = j.compile_linear_dc_v2(f.nodes, ar, pr, &z()).err().unwrap();
        match e {
            DCE::Input {
                operand: o,
                code: c,
                work,
                ..
            } => {
                assert_eq!((o, c), (operand, code));
                assert_eq!(work.prepaid, 0);
            }
            _ => panic!("authority: {e:?}"),
        }
        assert_eq!(c.snapshot().unwrap(), before);
        assert_eq!(c2.snapshot().unwrap(), before2);
    }
    let malformed = j
        .import_u64(&f.records[..f.records.len() - 1], &z())
        .unwrap()
        .0;
    let before = c.snapshot().unwrap();
    let e = j
        .compile_linear_dc_v2(f.nodes, &malformed, &b, &z())
        .err()
        .unwrap();
    assert!(matches!(
        e,
        DCE::Input {
            code: NativeDcCompileCodeV2::Shape,
            ..
        }
    ));
    assert_eq!(work(&e).prepaid, 0);
    assert_eq!(c.snapshot().unwrap(), before);
}
#[test]
fn d1_resource_public_all_real_cancel_sites() {
    for f in [&CASES[1], &CASES[0]] {
        let mut baseline = Vec::new();
        for run in 0usize..1000 {
            let cut = run.checked_sub(1);
            let c = ctx(65536, 100000);
            let j = job(&c, 65536, 100000);
            let a = j.import_u64(f.records, &z()).unwrap().0;
            let b = j.import_f64(&params(f), &z()).unwrap().0;
            let before = c.snapshot().unwrap();
            let trace = Arc::new(Mutex::new(Vec::new()));
            let tr = Arc::clone(&trace);
            let i = Arc::new(AtomicUsize::new(0));
            let ii = Arc::clone(&i);
            let cancel = Arc::new(z());
            let fl = Arc::clone(&cancel);
            let rolled = Arc::new(AtomicBool::new(false));
            let rb = Arc::clone(&rolled);
            let g = probe(move |e| {
                if matches!(e, TestPoint::MnaAfterRollback) {
                    rb.store(true, Ordering::Release);
                }
                if let Some(s) = site(e) {
                    tr.lock().unwrap().push(s);
                    let ordinal = ii.fetch_add(1, Ordering::AcqRel);
                    if cut == Some(ordinal) {
                        fl.store(true, Ordering::Release);
                    }
                }
            });
            let result = j.compile_linear_dc_v2(f.nodes, &a, &b, &cancel);
            drop(g);
            let seq = trace.lock().unwrap();
            let Some(idx) = cut else {
                baseline = seq.clone();
                let o = result.unwrap();
                if f.name == "simple" {
                    assert_eq!(o.receipt().work.authorized, 298);
                }
                check_math(&o, f);
                drop(o);
                clean(&c, before);
                continue;
            };
            if !cancel.load(Ordering::Acquire) {
                assert_eq!(idx, baseline.len());
                drop(result.unwrap());
                clean(&c, before);
                break;
            }
            assert_eq!(&seq[..=idx], &baseline[..=idx]);
            let selected = baseline[idx];
            let paid = seq
                .iter()
                .filter_map(|s| {
                    if let Site::AfterAction(_, _, _, a, p) = s {
                        Some((*a, *p))
                    } else {
                        None
                    }
                })
                .next_back()
                .unwrap_or((0, 0));
            // Verify the reported authorized sum against the bounded action-cost
            // trace, not implementation outputs or an old exact artifact.
            let sum = seq
                .iter()
                .map(|s| {
                    if let Site::AfterAction(_, _, c, _, _) = s {
                        *c as u128
                    } else {
                        0
                    }
                })
                .sum::<u128>();
            assert_eq!(sum, paid.0);
            if selected == Site::AfterCommit {
                let o = result.unwrap();
                assert_eq!(
                    (o.receipt().work.authorized, o.receipt().work.prepaid),
                    paid
                );
                drop(o);
            } else {
                let e = result.err().unwrap();
                let w = work(&e);
                assert_eq!((w.authorized, w.prepaid), paid);
                match e {
                    DCE::Ledger { error, .. } | DCE::Native { error, .. } => {
                        assert_eq!(error.code, C::Cancelled)
                    }
                    _ => panic!("cancel failure: {e:?}"),
                }
                assert_eq!(
                    c.snapshot().unwrap().work_spent - before.work_spent,
                    w.prepaid
                );
                if c.snapshot().unwrap().allocator_attempts > before.allocator_attempts {
                    assert!(rolled.load(Ordering::Acquire));
                }
            }
            println!(
                "D1_CUT case={} idx={} phase={selected:?} auth={} paid={}",
                f.name, idx, paid.0, paid.1
            );
            clean(&c, before);
        }
        assert!(!baseline.is_empty());
        assert!(baseline.len() < 1000);
        if f.name == "mixed" {
            assert!(
                baseline
                    .iter()
                    .any(|x| matches!(x, Site::AfterAction(S::Sort, ..)))
            );
            assert!(
                baseline
                    .iter()
                    .any(|x| matches!(x, Site::AfterAction(S::Fold, ..)))
            );
        }
    }
}
#[test]
fn d1_resource_public_observed_excess_and_invalid_record_validation() {
    use crate::resource_context_v1::{EnvironmentFactsV1 as Facts, ResourceFactV1 as Fact};
    let f = &CASES[1];
    let c = create_resource_context_v1(
        ResourceRequestV1::AdaptiveLocalV1 {
            ceilings: lim(2_000_000, 100000),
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
        slots(),
        &z(),
    )
    .unwrap();
    let j = job(&c, 2_000_000, 100000);
    let a = j.import_u64(f.records, &z()).unwrap().0;
    let b = j.import_f64(&params(f), &z()).unwrap().0;
    let before = c.snapshot().unwrap();
    let g = probe(|e| {
        if let TestPoint::MnaBeforeNative { role: 0, .. } = e {
            TEST_RESERVE_EXTRA.with(|q| q.set(30000));
        }
    });
    let err = j.compile_linear_dc_v2(f.nodes, &a, &b, &z()).err().unwrap();
    drop(g);
    let w = work(&err);
    match err {
        DCE::Native {
            stage,
            role,
            phase,
            error,
            actual_capacity_bytes,
            ..
        } => {
            assert_eq!(
                (stage, role, phase),
                (
                    S::Count,
                    Some(NativeDcCompileRoleV2::Residual),
                    GroupPhaseV1::Actual
                )
            );
            assert_eq!(error.code, C::HeadroomLimit);
            assert!(actual_capacity_bytes[0].unwrap() > 200000);
        }
        _ => panic!("headroom: {err:?}"),
    }
    assert_eq!(w.authorized, 32);
    let q = c.snapshot().unwrap();
    assert!(q.pressure_unknown);
    assert_eq!(q.host_epoch_materialized, before.host_epoch_materialized);
    assert_eq!(q.host_epoch_unmaterialized, 0);
    assert_eq!(q.work_spent - before.work_spent, w.prepaid);
    clean(&c, before);
    let invalid = [
        (
            vec![9, 0, 1, u64::MAX, u64::MAX],
            vec![1.],
            NativeDcCompileCodeV2::Kind,
        ),
        (
            vec![0, 0, 0, u64::MAX, u64::MAX],
            vec![1.],
            NativeDcCompileCodeV2::Port,
        ),
        (
            vec![0, 0, 1, 0, u64::MAX],
            vec![1.],
            NativeDcCompileCodeV2::Sense,
        ),
        (
            vec![0, 0, 1, u64::MAX, u64::MAX],
            vec![0.],
            NativeDcCompileCodeV2::NonPositiveResistance,
        ),
        (
            vec![0, 0, 1, u64::MAX, u64::MAX],
            vec![-1.],
            NativeDcCompileCodeV2::NonPositiveResistance,
        ),
    ];
    for (r, p, expected) in invalid {
        let c = ctx(4096, 10000);
        let j = job(&c, 4096, 10000);
        let a = j.import_u64(&r, &z()).unwrap().0;
        let b = j.import_f64(&p, &z()).unwrap().0;
        let before = c.snapshot().unwrap();
        let e = j.compile_linear_dc_v2(1, &a, &b, &z()).err().unwrap();
        let w = work(&e);
        match e {
            DCE::Input { code, .. } => assert_eq!(code, expected),
            _ => panic!("validation: {e:?}"),
        }
        assert_eq!(w.authorized, 16);
        let now = c.snapshot().unwrap();
        assert_eq!(now.work_spent - before.work_spent, w.prepaid);
        assert_eq!(now.allocator_attempts, before.allocator_attempts);
        clean(&c, before);
    }
}
