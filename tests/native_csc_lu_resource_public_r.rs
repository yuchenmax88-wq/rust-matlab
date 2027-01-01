//! R preregistration: resource authority, exact action stream and actual sparse fill.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
type Pol = NativeCscLuPolicyV1;
type Profile = NativeCscLuProfileV1;
type Scale = NativeCscLuScalingV1;
type Audit = NativeCscLuAuditV1;
type SP = NativeCscLuSolvePolicyV1;
type Cause = NativeCscLuCauseV1;
type Code = NativeCscLuFailureCodeV1;
type Stage = NativeCscLuStageV1;
type FP = NativeCscLuFactorProgressV1;
type XP = NativeCscLuSolveProgressV1;
type Error = NativeCscLuErrorV1;
type Progress = NativeCscLuProgressV1;
type Data = (Vec<u64>, Vec<u64>, Vec<f64>);
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 16,
        pins: 24,
        reservations: 16,
        metadata_bytes: 1_000_000,
    }
}
fn limits(resident: u64, work: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: resident,
        work_credits: work,
        payload_bytes: 64 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn policy(cap: u64, cert: bool) -> Pol {
    Pol {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: if cert {
            Profile::CertifiedPivots
        } else {
            Profile::OrdinaryF64
        },
        scaling: Scale::None,
        fill_slots: cap,
    }
}
fn solve_policy(exact: bool) -> SP {
    SP {
        audit: if exact {
            Audit::ExactComponentwise
        } else {
            Audit::RoundedComponentwise
        },
        relative_tolerance_bits: 0,
    }
}
fn import<'j>(j: &'j JobBudgetV1, a: &Data) -> (PinnedU64V1<'j>, PinnedU64V1<'j>, PinnedF64V1<'j>) {
    (
        j.import_u64(&a.0, &NO).unwrap().0,
        j.import_u64(&a.1, &NO).unwrap().0,
        j.import_f64(&a.2, &NO).unwrap().0,
    )
}
fn chain(blocks: usize) -> Data {
    let mut p = vec![0];
    let mut r = vec![];
    let mut a = vec![];
    for col in 0..2 * blocks {
        if col % 2 == 0 {
            if col != 0 {
                r.push((col - 2) as u64);
                a.push(0.25);
            }
            r.extend([col as u64, (col + 1) as u64]);
            a.extend([1., 1.]);
        } else {
            r.extend([(col - 1) as u64, col as u64]);
            a.extend([2., 1.]);
        }
        p.push(r.len() as u64);
    }
    (p, r, a)
}
fn no_leak(b: ResourceContextSnapshotV1, a: ResourceContextSnapshotV1) {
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
fn bit_snap(m: &CanonicalCscViewV1<'_>, a: &Data) {
    assert_eq!(m.col_ptr(), a.0);
    assert_eq!(m.row_idx(), a.1);
    assert_eq!(
        m.values().iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
        a.2.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
    );
}
fn fp(e: &Error) -> FP {
    match e.progress {
        Progress::Factor(p) => p,
        _ => panic!("factor progress"),
    }
}
fn xp(e: &Error) -> XP {
    match e.progress {
        Progress::Solve(p) => p,
        _ => panic!("solve progress"),
    }
}
fn input(e: &Error, c: Code) {
    assert!(
        matches!(e.cause,Cause::Input{code,..}if code==c),
        "{:?}",
        e.cause
    );
}
fn ledger(e: &Error, c: ResourceLedgerCodeV1) {
    assert!(
        matches!(e.cause,Cause::Ledger{error,..}if error.code==c),
        "{:?}",
        e.cause
    );
}
fn numeric(e: &Error, c: Code) {
    assert!(
        matches!(e.cause,Cause::Numeric{code,..}if code==c),
        "{:?}",
        e.cause
    );
}
fn fail_factor(j: &JobBudgetV1, m: &CanonicalCscViewV1<'_>, p: Pol, flag: &AtomicBool) -> Error {
    j.factor_native_csc_lu_v1(m, p, flag)
        .err()
        .expect("no factor on refusal")
}
fn fail_solve(
    j: &JobBudgetV1,
    m: &CanonicalCscViewV1<'_>,
    f: &NativeCscLuFactorV1<'_>,
    b: &PinnedF64V1<'_>,
    p: SP,
    flag: &AtomicBool,
) -> Error {
    j.solve_native_csc_lu_v1(m, f, b, p, flag)
        .err()
        .expect("no output on refusal")
}
// Reference list order is independently represented by chronological Vec indices;
// reverse iteration is head-prepend. Only exact dyadic fixtures used.
#[derive(Clone, Copy)]
struct Slot {
    row: usize,
    col: usize,
    val: f64,
}
struct Oracle {
    actions: Vec<u64>,
    progress: FP,
    slots: Vec<Slot>,
    rows: Vec<Vec<usize>>,
    cols: Vec<Vec<usize>>,
    perm: Vec<usize>,
    pivot: Vec<usize>,
    filled: bool,
}
fn action(v: &mut Vec<u64>, cost: u64) {
    v.push(cost);
}
fn init(v: &mut Vec<u64>, n: u64) {
    let mut left = n;
    while left != 0 {
        let c = left.min(256);
        action(v, c);
        left -= c;
    }
}
fn reference(a: &Data, cap: u64, cert: bool) -> Oracle {
    let n = a.0.len() - 1;
    let z = a.1.len();
    let mut v = vec![64];
    let mut pr = FP::default();
    let lengths = [
        4 * n as u64 + 4 * cap,
        cap,
        4 * n as u64,
        if cert { 2 * cap } else { 0 },
    ];
    for d in lengths {
        init(&mut v, d);
    }
    pr.initialized = lengths;
    let mut slots = Vec::<Slot>::new();
    let mut rows = vec![vec![]; n];
    let mut cols = vec![vec![]; n];
    for (col, c) in cols.iter_mut().enumerate() {
        action(&mut v, 2);
        pr.ingest_columns += 1;
        for k in a.0[col] as usize..a.0[col + 1] as usize {
            action(&mut v, if cert { 24 } else { 16 });
            let row = a.1[k] as usize;
            rows[row].push(slots.len());
            c.push(slots.len());
            slots.push(Slot {
                row,
                col,
                val: a.2[k],
            });
            pr.ingested += 1;
        }
    }
    assert_eq!(slots.len(), z);
    let mut used = vec![false; n];
    let mut perm = vec![];
    let mut pivot = vec![];
    for k in 0..n {
        action(&mut v, 8);
        let mut pick: Option<usize> = None;
        for &i in cols[k].iter().rev() {
            action(&mut v, 8);
            pr.pivot_scans += 1;
            let s = slots[i];
            if !used[s.row]
                && s.val != 0.
                && pick.is_none_or(|j| {
                    s.val.abs() > slots[j].val.abs()
                        || (s.val.abs() == slots[j].val.abs() && s.row < slots[j].row)
                })
            {
                pick = Some(i);
            }
        }
        let i = pick.expect("exact nonsingular fixture");
        let row = slots[i].row;
        let pv = slots[i].val;
        action(&mut v, 8);
        used[row] = true;
        perm.push(row);
        pivot.push(i);
        // Actual column k unchanged while all new fill is at j>k.
        for &j in cols[k].clone().iter().rev() {
            action(&mut v, 8);
            pr.eliminate_scans += 1;
            let target = slots[j].row;
            if used[target] {
                continue;
            }
            action(&mut v, if cert { 64 } else { 16 });
            let mult = slots[j].val / pv;
            slots[j].val = mult;
            pr.multipliers += 1;
            for _ in &rows[target] {
                action(&mut v, 4);
                pr.map_visits += 1;
            }
            for &u in rows[row].clone().iter().rev() {
                action(&mut v, 4);
                pr.update_visits += 1;
                let term = slots[u];
                if term.col <= k || term.val == 0. {
                    continue;
                }
                action(&mut v, if cert { 128 } else { 16 });
                pr.updates += 1;
                if let Some(i) = rows[target]
                    .iter()
                    .copied()
                    .find(|&i| slots[i].col == term.col)
                {
                    slots[i].val -= mult * term.val;
                } else {
                    let val = 0. - mult * term.val;
                    if val != 0. {
                        action(&mut v, if cert { 24 } else { 16 });
                        if slots.len() as u64 == cap {
                            return Oracle {
                                actions: v,
                                progress: pr,
                                slots,
                                rows,
                                cols,
                                perm,
                                pivot,
                                filled: false,
                            };
                        }
                        let i = slots.len();
                        rows[target].push(i);
                        cols[term.col].push(i);
                        slots.push(Slot {
                            row: target,
                            col: term.col,
                            val,
                        });
                        pr.fill_insertions += 1;
                    }
                }
            }
        }
        pr.pivots += 1;
    }
    action(&mut v, 64);
    Oracle {
        actions: v,
        progress: pr,
        slots,
        rows,
        cols,
        perm,
        pivot,
        filled: true,
    }
}
fn receipt(actions: &[u64], cap: u128) -> WorkPrepayReceiptV1 {
    let mut r = WorkPrepayReceiptV1::default();
    for &c in actions {
        if r.unused < c {
            let add = u128::from(4096 - r.unused).min(cap - r.prepaid);
            if add < u128::from(c - r.unused) {
                break;
            }
            r.prepaid += add;
            r.unused += add as u64;
            r.refills += 1;
        }
        r.unused -= c;
        r.authorized += u128::from(c);
        r.actions += 1;
    }
    r
}
fn work(got: WorkPrepayReceiptV1, actions: &[u64], cap: u128) {
    let mut expected = receipt(actions, cap);
    expected.barriers = got.barriers;
    assert_eq!(got, expected);
}
fn layout(f: &NativeCscLuFactorV1<'_>, o: &Oracle, cap: u64) {
    let n = o.rows.len();
    let m = cap as usize;
    let idx = f.index_words();
    let val = f.factor_values();
    assert_eq!(idx.len(), 4 * n + 4 * m);
    assert_eq!(val.len(), m);
    let nil = u64::MAX;
    assert_eq!(
        idx[..n],
        o.rows
            .iter()
            .map(|x| x.last().map_or(nil, |i| *i as u64))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        idx[n..2 * n],
        o.perm.iter().map(|&i| i as u64).collect::<Vec<_>>()
    );
    assert_eq!(
        idx[2 * n..3 * n],
        o.pivot.iter().map(|&i| i as u64).collect::<Vec<_>>()
    );
    assert!(idx[3 * n..4 * n].iter().all(|&x| x == 0));
    for (i, s) in o.slots.iter().enumerate() {
        let prior = |v: &Vec<usize>| {
            v.iter()
                .position(|&x| x == i)
                .and_then(|k| k.checked_sub(1))
                .map_or(nil, |k| v[k] as u64)
        };
        assert_eq!(
            &idx[4 * n + 4 * i..4 * n + 4 * i + 4],
            &[
                s.row as u64,
                s.col as u64,
                prior(&o.rows[s.row]),
                prior(&o.cols[s.col])
            ]
        );
        assert_eq!(val[i], s.val);
    }
    assert!(idx[4 * n + 4 * o.slots.len()..].iter().all(|&x| x == nil));
    assert!(val[o.slots.len()..].iter().all(|x| x.to_bits() == 0));
}
fn solve_actions(a: &Data, o: &Oracle, exact: bool) -> (Vec<u64>, XP) {
    let n = o.rows.len();
    let z = a.1.len() as u64;
    let mut v = vec![64];
    let mut p = XP::default();
    for (k, &row) in o.perm.iter().enumerate() {
        action(&mut v, 8);
        for &i in o.rows[row].iter().rev() {
            action(&mut v, 4);
            p.forward_visits += 1;
            if o.slots[i].col < k {
                action(&mut v, 8);
                p.forward_terms += 1;
            }
        }
        action(&mut v, 2);
        p.forward_rows += 1;
    }
    for (k, &row) in o.perm.iter().enumerate().rev() {
        action(&mut v, 8);
        for &i in o.rows[row].iter().rev() {
            action(&mut v, 4);
            p.backward_visits += 1;
            if o.slots[i].col > k {
                action(&mut v, 8);
                p.backward_terms += 1;
            }
        }
        action(&mut v, 8);
        p.backward_rows += 1;
    }
    let len = 2 * n as u64 + 1 + 2 * z;
    init(&mut v, len);
    p.plan_initialized = len;
    for c in 0..n {
        action(&mut v, 2);
        p.plan_count_columns += 1;
        for _ in a.0[c]..a.0[c + 1] {
            action(&mut v, 3);
            p.plan_count_entries += 1;
        }
    }
    for _ in 0..n {
        action(&mut v, 4);
        p.plan_prefix_rows += 1;
    }
    for c in 0..n {
        action(&mut v, 2);
        p.plan_emit_columns += 1;
        for _ in a.0[c]..a.0[c + 1] {
            action(&mut v, 6);
            p.plan_emit_entries += 1;
        }
    }
    for _ in 0..n {
        action(&mut v, 2);
        p.plan_verify_rows += 1;
    }
    let mut counts = vec![0; n];
    for &r in &a.1 {
        counts[r as usize] += 1;
    }
    for c in counts {
        action(&mut v, if exact { 512 } else { 8 });
        for _ in 0..c {
            action(&mut v, if exact { 256 } else { 16 });
            p.audit_terms += 1;
        }
        action(&mut v, if exact { 2048 } else { 8 });
        if exact {
            action(&mut v, 64);
        }
        p.audited_rows += 1;
    }
    action(&mut v, 64);
    (v, p)
}
fn rhs(blocks: usize, second: bool) -> Vec<f64> {
    (0..blocks)
        .flat_map(|i| {
            if second {
                [if i + 1 == blocks { 0. } else { 0.5 }, 1.]
            } else {
                [if i + 1 == blocks { 3. } else { 3.25 }, 2.]
            }
        })
        .collect()
}
#[derive(Clone, Copy)]
struct Baseline {
    resident: u64,
    ingress: u128,
    authorized: u128,
}
#[inline(never)]
fn actual(
    blocks: usize,
    cert: bool,
    resident: u64,
    w: Option<u128>,
    ingress: u128,
    do_solves: bool,
) -> Baseline {
    let a = chain(blocks);
    let n = 2 * blocks as u64;
    let z = a.1.len() as u64;
    let cap = z + blocks as u64 - 1;
    let oracle = reference(&a, cap, cert);
    assert!(oracle.filled);
    let lim = limits(resident, w.map_or(1_000_000_000_000, |c| ingress + c));
    let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(lim), slots(), &NO).unwrap();
    let job = ctx.open_job(lim, &NO).unwrap();
    let (p, r, v) = import(&job, &a);
    let m = job
        .validate_csc(CscShapeV1 { rows: n, cols: n }, &p, &r, &v, &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let (f, fr) = job
        .factor_native_csc_lu_v1(&m, policy(cap, cert), &NO)
        .unwrap();
    let after = ctx.snapshot().unwrap();
    let d = f.descriptor();
    assert_eq!(fr.descriptor, d);
    assert_eq!(d.source, m.descriptor());
    assert_eq!(d.placements, cap);
    assert_eq!(d.fill_insertions, blocks as u64 - 1);
    assert_eq!(d.pivots, n);
    assert_eq!(
        d.rank,
        if cert {
            NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots: n }
        } else {
            NativeCscLuRankEvidenceV1::NumericalOnly { pivots: n }
        }
    );
    assert_eq!(fr.progress, oracle.progress);
    layout(&f, &oracle, cap);
    let lengths = [4 * n + 4 * cap, cap, 4 * n, if cert { 2 * cap } else { 0 }];
    assert_eq!(fr.lengths, lengths);
    assert_eq!(fr.requested_bytes, lengths.map(|x| u128::from(x) * 8));
    assert_eq!(fr.actual_capacity_bytes[3].is_some(), cert);
    let bytes = fr.actual_capacity_bytes.map(|x| x.unwrap_or(0));
    let final_bytes = bytes[0] + bytes[1];
    assert_eq!(d.factor_capacity_bytes, [bytes[0], bytes[1]]);
    assert_ne!(d.factor_owner_ids[0], d.factor_owner_ids[1]);
    for id in d.factor_owner_ids {
        assert!(
            ![
                m.descriptor().ptr_owner,
                m.descriptor().row_owner,
                m.descriptor().value_owner
            ]
            .contains(&id)
        );
    }
    assert_eq!(after.committed_bytes, before.committed_bytes + final_bytes);
    assert_eq!(after.pending_bytes, before.pending_bytes);
    assert_eq!(after.live_owners, before.live_owners + 2);
    assert_eq!(after.live_pin_slots, before.live_pin_slots + 2);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(after.payload_spent, before.payload_spent);
    assert_eq!(
        after.allocator_attempts - before.allocator_attempts,
        if cert { 4 } else { 3 }
    );
    let peak = before.committed_bytes + bytes.iter().sum::<u64>();
    assert_eq!(
        after.peak_resident_bytes,
        before.peak_resident_bytes.max(peak)
    );
    work(
        fr.work,
        &oracle.actions,
        lim.work_credits - before.work_spent,
    );
    assert_eq!(after.work_spent - before.work_spent, fr.work.prepaid);
    bit_snap(&m, &a);
    let baseline = Baseline {
        resident: peak,
        ingress: before.work_spent,
        authorized: fr.work.authorized,
    };
    if do_solves {
        for (second, exact) in [(false, cert), (true, true)] {
            let b = rhs(blocks, second);
            let bp = job.import_f64(&b, &NO).unwrap().0;
            let before = ctx.snapshot().unwrap();
            let (x, s) = job
                .solve_native_csc_lu_v1(&m, &f, &bp, solve_policy(exact), &NO)
                .unwrap();
            let after = ctx.snapshot().unwrap();
            assert_eq!(s.factor, d);
            assert_eq!(s.rhs_owner_id, bp.owner_id());
            assert_eq!(s.output_owner_id, x.owner_id());
            assert_eq!(s.output_capacity_bytes, x.capacity_bytes());
            assert_eq!(
                s.distinct_input_bytes,
                u128::from(d.source.distinct_backing_bytes + final_bytes + bp.capacity_bytes())
            );
            let len = 2 * n + 1 + 2 * z;
            assert_eq!(s.lengths, [n, len]);
            assert_eq!(s.requested_bytes, [8 * u128::from(n), 8 * u128::from(len)]);
            assert_eq!(s.actual_capacity_bytes[0], x.capacity_bytes());
            let (act, exp) = solve_actions(&a, &oracle, exact);
            assert_eq!(s.progress, exp);
            work(s.work, &act, lim.work_credits - before.work_spent);
            assert_eq!(after.work_spent - before.work_spent, s.work.prepaid);
            assert_eq!(
                after.committed_bytes,
                before.committed_bytes + x.capacity_bytes()
            );
            assert_eq!(after.live_owners, before.live_owners + 1);
            assert_eq!(after.live_pin_slots, before.live_pin_slots + 1);
            assert_eq!(after.pending_bytes, before.pending_bytes);
            assert_eq!(after.live_reservations, before.live_reservations);
            assert_eq!(after.allocator_attempts - before.allocator_attempts, 2);
            for pair in x.as_slice().as_chunks::<2>().0 {
                assert_eq!(pair, if second { &[2., -1.] } else { &[1., 1.] });
            }
            assert_eq!(bp.as_slice(), b);
            assert_eq!(f.descriptor(), d);
            layout(&f, &oracle, cap);
            bit_snap(&m, &a);
            drop(x);
            no_leak(before, ctx.snapshot().unwrap());
        }
    }
    drop(f);
    let mut end = ctx.snapshot().unwrap();
    assert_eq!(
        end.payload_spent - before.payload_spent,
        if do_solves { 16 * n } else { 0 }
    );
    end.payload_spent = before.payload_spent;
    no_leak(before, end);
    baseline
}
#[test]
fn n6a1_r_actual_fill_and_reuse() {
    for cert in [false, true] {
        actual(2, cert, 128 << 20, None, 0, true);
    }
}
#[test]
fn n6a1_r_actual_certified_100k_two_rhs() {
    actual(50_000, true, 128 << 20, None, 0, true);
}
#[test]
fn n6a1_r_actual_fill_limit_and_exact_resident_work() {
    for cert in [false, true] {
        let a = chain(2);
        let n = 4;
        let z = 9;
        let o = reference(&a, z, cert);
        assert!(!o.filled);
        let lim = limits(128 << 20, 1_000_000_000);
        let ctx =
            create_resource_context_v1(ResourceRequestV1::ExplicitV1(lim), slots(), &NO).unwrap();
        let job = ctx.open_job(lim, &NO).unwrap();
        let (p, r, v) = import(&job, &a);
        let m = job
            .validate_csc(CscShapeV1 { rows: n, cols: n }, &p, &r, &v, &NO)
            .unwrap();
        let before = ctx.snapshot().unwrap();
        let e = fail_factor(&job, &m, policy(z, cert), &NO);
        assert_eq!(e.stage, Stage::InsertFill);
        assert_eq!(e.site.row, Some(1));
        assert_eq!(e.site.column, Some(2));
        assert!(matches!(
            e.cause,
            Cause::Input {
                code: Code::FillLimit,
                need: Some(10),
                cap: Some(9),
                ..
            }
        ));
        assert_eq!(fp(&e), o.progress);
        work(e.work, &o.actions, lim.work_credits - before.work_spent);
        let after = ctx.snapshot().unwrap();
        no_leak(before, after);
        assert_eq!(after.work_spent - before.work_spent, e.work.prepaid);
        bit_snap(&m, &a);
        let b = actual(2, cert, 128 << 20, None, 0, false);
        actual(2, cert, b.resident, Some(b.authorized), b.ingress, false);
        for (res, credits, expected) in [
            (
                b.resident - 1,
                b.authorized,
                ResourceLedgerCodeV1::ResidentLimit,
            ),
            (
                b.resident,
                b.authorized - 1,
                ResourceLedgerCodeV1::WorkLimit,
            ),
        ] {
            let lim = limits(res, b.ingress + credits);
            let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(lim), slots(), &NO)
                .unwrap();
            let job = ctx.open_job(lim, &NO).unwrap();
            let (p, r, v) = import(&job, &a);
            let m = job
                .validate_csc(CscShapeV1 { rows: n, cols: n }, &p, &r, &v, &NO)
                .unwrap();
            let before = ctx.snapshot().unwrap();
            let e = fail_factor(&job, &m, policy(10, cert), &NO);
            ledger(&e, expected);
            no_leak(before, ctx.snapshot().unwrap());
            bit_snap(&m, &a);
            if expected == ResourceLedgerCodeV1::WorkLimit {
                assert_eq!(e.stage, Stage::Finalize);
                let o = reference(&a, 10, cert);
                assert_eq!(fp(&e), o.progress);
                work(e.work, &o.actions, credits);
            } else {
                assert_eq!(e.stage, Stage::Admit);
                assert_eq!(e.actual_capacity_bytes, [None; 4]);
                assert_eq!(
                    ctx.snapshot().unwrap().allocator_attempts,
                    before.allocator_attempts
                );
            }
        }
    }
}
#[test]
fn n6a1_r_actual_authority_and_scientific_refusal() {
    let lim = limits(128 << 20, 1_000_000_000);
    let mut global = lim;
    global.workers = 2;
    let ctx =
        create_resource_context_v1(ResourceRequestV1::ExplicitV1(global), slots(), &NO).unwrap();
    let job = ctx.open_job(lim, &NO).unwrap();
    let k = ctx.open_job(lim, &NO).unwrap();
    let a = chain(2);
    let (p, r, v) = import(&job, &a);
    let m = job
        .validate_csc(CscShapeV1 { rows: 4, cols: 4 }, &p, &r, &v, &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let e = fail_factor(&k, &m, policy(10, true), &NO);
    input(&e, Code::WrongJob);
    assert_eq!(e.work, WorkPrepayReceiptV1::default());
    assert_eq!(ctx.snapshot().unwrap(), before);
    let other =
        create_resource_context_v1(ResourceRequestV1::ExplicitV1(lim), slots(), &NO).unwrap();
    let j2 = other.open_job(lim, &NO).unwrap();
    let b = other.snapshot().unwrap();
    let e = fail_factor(&j2, &m, policy(10, true), &NO);
    input(&e, Code::ForeignContext);
    assert_eq!(e.work, WorkPrepayReceiptV1::default());
    assert_eq!(other.snapshot().unwrap(), b);
    for cap in [8, 17] {
        let b = ctx.snapshot().unwrap();
        let e = fail_factor(&job, &m, policy(cap, true), &NO);
        input(&e, Code::Capacity);
        assert_eq!(e.work, WorkPrepayReceiptV1::default());
        assert_eq!(ctx.snapshot().unwrap(), b);
    }
    let flag = AtomicBool::new(true);
    let b = ctx.snapshot().unwrap();
    let e = fail_factor(&job, &m, policy(10, true), &flag);
    assert_eq!(e.work, WorkPrepayReceiptV1::default());
    ledger(&e, ResourceLedgerCodeV1::Cancelled);
    no_leak(b, ctx.snapshot().unwrap());
    let (f, _) = job
        .factor_native_csc_lu_v1(&m, policy(10, true), &NO)
        .unwrap();
    let d = f.descriptor();
    let (p2, r2, v2) = import(&job, &a);
    let m2 = job
        .validate_csc(CscShapeV1 { rows: 4, cols: 4 }, &p2, &r2, &v2, &NO)
        .unwrap();
    let b = job.import_f64(&rhs(2, false), &NO).unwrap().0;
    let wrong = k.import_f64(&rhs(2, false), &NO).unwrap().0;
    let short = job.import_f64(&[1.], &NO).unwrap().0;
    for (mat, bp, pol, code) in [
        (&m2, &b, solve_policy(true), Code::WrongSource),
        (&m, &wrong, solve_policy(true), Code::WrongJob),
        (&m, &short, solve_policy(true), Code::Shape),
        (
            &m,
            &b,
            SP {
                audit: Audit::ExactComponentwise,
                relative_tolerance_bits: 2f64.to_bits(),
            },
            Code::InvalidTolerance,
        ),
    ] {
        let before = ctx.snapshot().unwrap();
        let e = fail_solve(&job, mat, &f, bp, pol, &NO);
        input(&e, code);
        assert_eq!(e.work, WorkPrepayReceiptV1::default());
        assert_eq!(ctx.snapshot().unwrap(), before);
        assert_eq!(f.descriptor(), d);
    }
    let before = ctx.snapshot().unwrap();
    let e = fail_solve(&job, &m, &f, &b, solve_policy(true), &flag);
    ledger(&e, ResourceLedgerCodeV1::Cancelled);
    assert_eq!(e.work, WorkPrepayReceiptV1::default());
    assert_eq!(xp(&e), XP::default());
    no_leak(before, ctx.snapshot().unwrap());
    let (x, _) = job
        .solve_native_csc_lu_v1(&m, &f, &b, solve_policy(true), &NO)
        .unwrap();
    assert_eq!(x.as_slice(), &[1., 1., 1., 1.]);
    assert_eq!(f.descriptor(), d);
    drop(x);
    drop(f);
    drop(b);
    drop(wrong);
    drop(short);
    drop(p2);
    drop(r2);
    drop(v2);
    let a = (vec![0, 2, 4], vec![0, 1, 0, 1], vec![1., 1., 2., 2.]);
    let (p, r, v) = import(&job, &a);
    let m = job
        .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &r, &v, &NO)
        .unwrap();
    for cert in [false, true] {
        let before = ctx.snapshot().unwrap();
        let e = fail_factor(&job, &m, policy(4, cert), &NO);
        numeric(
            &e,
            if cert {
                Code::SingularZeroColumn
            } else {
                Code::NumericalPivotUnavailable
            },
        );
        assert_eq!(e.stage, Stage::PivotScan);
        assert_eq!(e.site.column, Some(1));
        assert_eq!(fp(&e).pivots, 1);
        no_leak(before, ctx.snapshot().unwrap());
        bit_snap(&m, &a);
    }
}
#[test]
fn n6a1_r_metadata_shell() {
    let f = NATIVE_CSC_LU_FACTOR_METADATA_ROLES_V1;
    let s = NATIVE_CSC_LU_SOLVE_METADATA_ROLES_V1;
    assert_eq!(f.len(), 6);
    assert_eq!(s.len(), 6);
    assert!(f.iter().all(|x| *x > 0 && *x <= 8192));
    assert!(s.iter().all(|x| *x > 0 && *x <= 8192));
}
#[test]
fn n6a1_r_real_owner_pin_reservation_capacity() {
    use ResourceLedgerDimensionV1 as Dim;
    let a = chain(2);
    let lim = limits(128 << 20, 1_000_000_000);
    for (owners, pins, reservations, want) in [
        (5, 5, 4, None),
        (4, 5, 4, Some(Dim::OwnerSlots)),
        (5, 4, 4, Some(Dim::PinSlots)),
        (5, 5, 3, Some(Dim::ReservationSlots)),
    ] {
        let sl = LedgerSlotsV1 {
            jobs: 1,
            owners,
            pins,
            reservations,
            metadata_bytes: 1_000_000,
        };
        let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(lim), sl, &NO).unwrap();
        let job = ctx.open_job(lim, &NO).unwrap();
        let (p, r, v) = import(&job, &a);
        let m = job
            .validate_csc(CscShapeV1 { rows: 4, cols: 4 }, &p, &r, &v, &NO)
            .unwrap();
        let before = ctx.snapshot().unwrap();
        if let Some(dim) = want {
            let e = fail_factor(&job, &m, policy(10, true), &NO);
            assert_eq!(e.stage, Stage::Admit);
            assert!(
                matches!(e.cause,Cause::Ledger{error,..}if error.code==ResourceLedgerCodeV1::MetadataLimit&&error.dimension==Some(dim))
            );
            assert_eq!(e.actual_capacity_bytes, [None; 4]);
            assert_eq!(
                ctx.snapshot().unwrap().allocator_attempts,
                before.allocator_attempts
            );
        } else {
            let (f, _) = job
                .factor_native_csc_lu_v1(&m, policy(10, true), &NO)
                .unwrap();
            assert_eq!(ctx.snapshot().unwrap().live_owners, 5);
            assert_eq!(ctx.snapshot().unwrap().live_pin_slots, 5);
            drop(f);
        }
        no_leak(before, ctx.snapshot().unwrap());
        bit_snap(&m, &a);
    }
}
#[inline(never)]
fn solve_with_cap(cap: Option<(u128, u128)>, res: u64) -> (u128, u128, u64) {
    let lim = limits(res, cap.map_or(1_000_000_000, |(i, w)| i + w));
    let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(lim), slots(), &NO).unwrap();
    let job = ctx.open_job(lim, &NO).unwrap();
    let a = chain(2);
    let (p, r, v) = import(&job, &a);
    let m = job
        .validate_csc(CscShapeV1 { rows: 4, cols: 4 }, &p, &r, &v, &NO)
        .unwrap();
    let (f, _) = job
        .factor_native_csc_lu_v1(&m, policy(10, true), &NO)
        .unwrap();
    let b = job.import_f64(&rhs(2, false), &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let d = f.descriptor();
    let o = reference(&a, 10, true);
    let (actions, progress) = solve_actions(&a, &o, true);
    let authorized = actions.iter().map(|&c| u128::from(c)).sum::<u128>();
    let result = job.solve_native_csc_lu_v1(&m, &f, &b, solve_policy(true), &NO);
    let peak = match result {
        Ok((x, r)) => {
            assert!(cap.is_none_or(|(_, c)| c == authorized));
            assert_eq!(r.progress, progress);
            work(r.work, &actions, lim.work_credits - before.work_spent);
            let after = ctx.snapshot().unwrap();
            assert_eq!(after.work_spent - before.work_spent, r.work.prepaid);
            let peak = before
                .peak_resident_bytes
                .max(before.committed_bytes + r.actual_capacity_bytes.iter().sum::<u64>());
            assert_eq!(after.peak_resident_bytes, peak);
            drop(x);
            peak
        }
        Err(e) => {
            let (_, c) = cap.expect("actual missing work boundary");
            assert_eq!(c, authorized - 1);
            ledger(&e, ResourceLedgerCodeV1::WorkLimit);
            assert_eq!(e.stage, Stage::Finalize);
            assert_eq!(xp(&e), progress);
            work(e.work, &actions, c);
            assert_eq!(
                ctx.snapshot().unwrap().work_spent - before.work_spent,
                e.work.prepaid
            );
            ctx.snapshot().unwrap().peak_resident_bytes
        }
    };
    no_leak(before, ctx.snapshot().unwrap());
    assert_eq!(f.descriptor(), d);
    layout(&f, &o, 10);
    bit_snap(&m, &a);
    (before.work_spent, authorized, peak)
}
#[test]
fn n6a1_r_actual_solve_exact_work_and_one_short() {
    let (i, a, p) = solve_with_cap(None, 128 << 20);
    let (i2, a2, p2) = solve_with_cap(Some((i, a)), p);
    assert_eq!((i2, a2, p2), (i, a, p));
    solve_with_cap(Some((i, a - 1)), p);
}

#[test]
fn n6a1_r_spare_slots_initialized_and_scaled_shift_actual() {
    let lim = limits(128 << 20, 1_000_000_000);
    let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(lim), slots(), &NO).unwrap();
    let j = ctx.open_job(lim, &NO).unwrap();
    let a = chain(2);
    let (p, r, v) = import(&j, &a);
    let m = j
        .validate_csc(CscShapeV1 { rows: 4, cols: 4 }, &p, &r, &v, &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let (f, receipt) = j
        .factor_native_csc_lu_v1(&m, policy(11, true), &NO)
        .unwrap();
    let o = reference(&a, 11, true);
    layout(&f, &o, 11);
    assert_eq!(f.descriptor().placements, 10);
    assert_eq!(receipt.progress, o.progress);
    work(
        receipt.work,
        &o.actions,
        lim.work_credits - before.work_spent,
    );
    drop(f);
    no_leak(before, ctx.snapshot().unwrap());
    let a = (
        vec![0, 2, 4],
        vec![0, 1, 0, 1],
        vec![
            2f64.powi(600),
            2f64.powi(-600),
            2f64.powi(601),
            2f64.powi(-600),
        ],
    );
    let (p, r, v) = import(&j, &a);
    let m = j
        .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &r, &v, &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let mut pol = policy(4, true);
    pol.scaling = Scale::ExactPowerOfTwoRows;
    let (f, fr) = j.factor_native_csc_lu_v1(&m, pol, &NO).unwrap();
    assert_eq!(fr.lengths, [24, 4, 12, 8]);
    assert_eq!(fr.progress.scaling_columns, 2);
    assert_eq!(fr.progress.scaling_entries, 4);
    assert_eq!(fr.progress.scaled_rows, 2);
    assert_eq!(f.index_words()[6] as i64, -601);
    assert_eq!(f.index_words()[7] as i64, 600);
    assert_eq!(&f.index_words()[2..4], &[1, 0]);
    bit_snap(&m, &a);
    let b = j
        .import_f64(&[3. * 2f64.powi(600), 2. * 2f64.powi(-600)], &NO)
        .unwrap()
        .0;
    let (x, _) = j
        .solve_native_csc_lu_v1(&m, &f, &b, solve_policy(true), &NO)
        .unwrap();
    assert_eq!(x.as_slice(), &[1., 1.]);
    drop(x);
    drop(b);
    assert_eq!(
        ctx.snapshot().unwrap().payload_spent - before.payload_spent,
        16
    );
    drop(f);
    let mut end = ctx.snapshot().unwrap();
    end.payload_spent = before.payload_spent;
    no_leak(before, end);
}
