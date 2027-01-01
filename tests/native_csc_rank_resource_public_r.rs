//! Independently frozen N5b1a authentic CSC resource/tariff proof.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
type Outcome = NativeCscRankOutcomeV1;
type Proof = NativeCscRankProofV1;
type Stage = NativeCscRankStageV1;
type Cause = NativeCscRankCauseV1;
type Input = NativeCscRankInputCodeV1;
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 12,
        pins: 16,
        reservations: 12,
        metadata_bytes: 1_000_000,
    }
}
fn limits(resident: u64, work: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: resident,
        work_credits: work,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn ring(n: u64) -> (Vec<u64>, Vec<u64>, Vec<f64>) {
    assert!(n >= 3);
    let mut p = vec![0];
    let mut rows = Vec::new();
    let mut v = Vec::new();
    for j in 0..n {
        let i = (j + n - 1) % n;
        let mut pair = [(j, if j == 0 { 2. } else { 1. }), (i, -1.)];
        pair.sort_unstable_by_key(|x| x.0);
        for (r, a) in pair {
            rows.push(r);
            v.push(a);
        }
        p.push(rows.len() as u64);
    }
    (p, rows, v)
}
fn diagonal(n: u64) -> (Vec<u64>, Vec<u64>, Vec<f64>) {
    ((0..=n).collect(), (0..n).collect(), vec![1.; n as usize])
}
fn inputs<'j>(
    j: &'j JobBudgetV1,
    data: &(Vec<u64>, Vec<u64>, Vec<f64>),
) -> (PinnedU64V1<'j>, PinnedU64V1<'j>, PinnedF64V1<'j>) {
    let (p, _) = j.import_u64(&data.0, &NO).unwrap();
    let (r, _) = j.import_u64(&data.1, &NO).unwrap();
    let (a, _) = j.import_f64(&data.2, &NO).unwrap();
    (p, r, a)
}
// Independent action stream; no algorithm reproduction, just the known
// structure's exact pass lengths and tariffs. Each grant tops up to one
// quantum and is capped by actual available budget and known ceiling.
fn tariff(n: u64, wcdd: bool, cap: u128) -> WorkPrepayReceiptV1 {
    let k = if wcdd { 2 * n } else { n };
    let ceiling = 64 + 50 * u128::from(n) + 24 * u128::from(k);
    let mut r = WorkPrepayReceiptV1::default();
    let mut action = |c: u64| {
        if r.unused < c {
            let grant = (4096 - r.unused) as u128;
            let grain = grant.min(cap - r.prepaid).min(ceiling - r.prepaid);
            assert!(grain >= u128::from(c - r.unused));
            r.prepaid += grain;
            r.unused += grain as u64;
            r.refills += 1;
        }
        r.unused -= c;
        r.authorized += u128::from(c);
        r.actions += 1;
    };
    action(64);
    for _ in 0..n {
        action(8);
    }
    for _ in 0..n {
        action(4);
        for _ in 0..if wcdd { 2 } else { 1 } {
            action(4);
        }
    }
    for _ in 0..n {
        action(4);
    }
    if wcdd {
        for _ in 0..n {
            action(4);
        }
        for _ in 0..n {
            action(2);
        }
        for _ in 0..n {
            action(4);
            action(8);
            action(8);
        }
        for _ in 0..n {
            action(4);
        }
        for _ in 0..n {
            action(4);
            action(4);
            action(4);
        }
        for _ in 0..n {
            action(4);
        }
    } else {
        for _ in 0..n {
            action(8);
            action(4);
            action(8);
        }
    }
    r.barriers = if wcdd { 3 } else { 2 };
    r
}
fn no_new(before: ResourceContextSnapshotV1, after: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            after.committed_bytes,
            after.pending_bytes,
            after.live_owners,
            after.live_pin_slots,
            after.live_reservations,
            after.payload_spent,
            after.active_jobs
        ),
        (
            before.committed_bytes,
            before.pending_bytes,
            before.live_owners,
            before.live_pin_slots,
            before.live_reservations,
            before.payload_spent,
            before.active_jobs
        )
    );
    assert_eq!(after.health, ResourceLedgerHealthV1::Ready);
}
#[derive(Clone, Copy)]
struct Baseline {
    ingress_work: u128,
    required_resident: u64,
    authorized: u128,
}
#[inline(never)]
fn actual(n: u64, wcdd: bool, resident: u64, rank_work: Option<u128>, ingress: u128) -> Baseline {
    let data = if wcdd { ring(n) } else { diagonal(n) };
    let l = limits(resident, rank_work.map_or(1_000_000_000, |w| ingress + w));
    let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let (p, r, a) = inputs(&job, &data);
    let matrix = job
        .validate_csc(CscShapeV1 { rows: n, cols: n }, &p, &r, &a, &NO)
        .unwrap();
    let d = matrix.descriptor();
    let before = ctx.snapshot().unwrap();
    let j0 = job.snapshot().unwrap();
    let result = job.certify_native_csc_rank_v1(&matrix, &NO).unwrap();
    let after = ctx.snapshot().unwrap();
    let j1 = job.snapshot().unwrap();
    assert_eq!(result.matrix, d);
    assert_eq!(
        result.outcome,
        Outcome::Proven {
            proof: if wcdd {
                Proof::WeaklyChainedDominant
            } else {
                Proof::Singleton
            }
        }
    );
    assert_eq!(
        (
            result.peeled,
            result.remaining,
            result.strict_rows,
            result.reached_rows
        ),
        if wcdd { (0, n, 1, n) } else { (n, 0, 0, 0) }
    );
    let want = tariff(
        n,
        wcdd,
        rank_work.unwrap_or(1_000_000_000 - before.work_spent),
    );
    assert_eq!(result.work, want);
    assert_eq!(j1.work_spent - j0.work_spent, want.prepaid);
    assert_eq!(after.work_spent - before.work_spent, want.prepaid);
    assert_eq!(
        result.requested_bytes,
        [8u64, 8, 8, 1, 1, 8, 8].map(|m| u128::from(m) * u128::from(n))
    );
    for (i, a) in result.actual_capacity_bytes.iter().enumerate() {
        if !wcdd && i >= 5 {
            assert_eq!(*a, None);
        } else {
            assert!(u128::from(a.unwrap()) >= result.requested_bytes[i]);
        }
    }
    let ac = result.actual_capacity_bytes.map(|v| v.unwrap_or(0));
    let first = ac[..5].iter().sum::<u64>();
    let second = ac[2..].iter().sum::<u64>();
    let max = if wcdd { first.max(second) } else { first };
    assert_eq!(
        after.peak_resident_bytes,
        before.peak_resident_bytes.max(before.committed_bytes + max)
    );
    assert_eq!(
        after.allocator_attempts - before.allocator_attempts,
        if wcdd { 7 } else { 5 }
    );
    assert_eq!(
        after.accepted_allocations - before.accepted_allocations,
        if wcdd { 7 } else { 5 }
    );
    no_new(before, after);
    assert_eq!(matrix.col_ptr(), data.0);
    assert_eq!(matrix.row_idx(), data.1);
    assert_eq!(matrix.values(), data.2);
    Baseline {
        ingress_work: before.work_spent,
        required_resident: before.committed_bytes + max,
        authorized: result.work.authorized,
    }
}
#[test]
fn n5b1a_r_actual_full_pass_and_100k_scale() {
    for n in [3, 100_000] {
        for wcdd in [false, true] {
            let b = actual(n, wcdd, 128 << 20, None, 0);
            assert_eq!(
                b.authorized,
                if wcdd {
                    64 + 70 * u128::from(n)
                } else {
                    64 + 40 * u128::from(n)
                }
            );
        }
    }
}
#[inline(never)]
fn short(n: u64, b: Baseline, resident_short: bool) {
    let data = ring(n);
    let l = limits(
        if resident_short {
            b.required_resident - 1
        } else {
            b.required_resident
        },
        b.ingress_work + b.authorized - u128::from(!resident_short),
    );
    let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let (p, r, a) = inputs(&job, &data);
    let m = job
        .validate_csc(CscShapeV1 { rows: n, cols: n }, &p, &r, &a, &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let e = job.certify_native_csc_rank_v1(&m, &NO).unwrap_err();
    let after = ctx.snapshot().unwrap();
    no_new(before, after);
    assert_eq!(after.work_spent - before.work_spent, e.work.prepaid);
    if resident_short {
        assert_eq!(e.stage, Stage::Admit);
        assert!(
            matches!(e.cause,Cause::Native{error,..}|Cause::Ledger{error} if error.code==ResourceLedgerCodeV1::ResidentLimit)
        );
        assert_eq!(e.work.authorized, 64);
        assert_eq!(e.actual_capacity_bytes, [None; 7]);
        assert_eq!(after.allocator_attempts, before.allocator_attempts);
    } else {
        assert_eq!(e.stage, Stage::Verify);
        assert!(
            matches!(e.cause,Cause::Ledger{error} if error.code==ResourceLedgerCodeV1::WorkLimit)
        );
        assert_eq!(e.site.row, Some(n - 1));
        assert_eq!(e.work.authorized, b.authorized - 4);
        assert_eq!(e.work.prepaid, b.authorized - 1);
        assert_eq!(e.work.unused, 3);
        assert_eq!(e.work.barriers, 2);
        assert_eq!((e.peeled, e.strict_rows, e.reached_rows), (0, 1, n));
    }
    assert_eq!(m.col_ptr(), data.0);
    assert_eq!(m.row_idx(), data.1);
    assert_eq!(m.values(), data.2);
}
#[test]
fn n5b1a_r_actual_exact_work_resident_one_short() {
    let n = 17;
    let b = actual(n, true, 128 << 20, None, 0);
    let exact = actual(
        n,
        true,
        b.required_resident,
        Some(b.authorized),
        b.ingress_work,
    );
    assert_eq!(exact.required_resident, b.required_resident);
    short(n, b, true);
    short(n, b, false);
}
#[test]
fn n5b1a_r_actual_foreign_job_context_and_shape_zero_charge() {
    let l = limits(1 << 20, 1_000_000);
    let mut global = l;
    global.workers = 2;
    let c =
        create_resource_context_v1(ResourceRequestV1::ExplicitV1(global), slots(), &NO).unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let data = diagonal(3);
    let (p, r, a) = inputs(&j, &data);
    let m = j
        .validate_csc(CscShapeV1 { rows: 3, cols: 3 }, &p, &r, &a, &NO)
        .unwrap();
    let other = create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let k = other.open_job(l, &NO).unwrap();
    let before = other.snapshot().unwrap();
    let e = k.certify_native_csc_rank_v1(&m, &NO).unwrap_err();
    assert!(matches!(
        e.cause,
        Cause::Input {
            code: Input::ForeignContext,
            ..
        }
    ));
    assert_eq!(e.work, WorkPrepayReceiptV1::default());
    assert_eq!(other.snapshot().unwrap(), before);
    // Same live context, distinct jobs; actual context holds two workers.
    let j2 = c.open_job(l, &NO).unwrap();
    let before = c.snapshot().unwrap();
    let e = j2.certify_native_csc_rank_v1(&m, &NO).unwrap_err();
    assert!(matches!(
        e.cause,
        Cause::Input {
            code: Input::WrongJob,
            ..
        }
    ));
    assert_eq!(e.work, WorkPrepayReceiptV1::default());
    assert_eq!(c.snapshot().unwrap(), before);
    let rect = j
        .validate_csc(CscShapeV1 { rows: 4, cols: 3 }, &p, &r, &a, &NO)
        .unwrap();
    let before = c.snapshot().unwrap();
    let e = j.certify_native_csc_rank_v1(&rect, &NO).unwrap_err();
    assert_eq!(e.stage, Stage::Validate);
    assert!(matches!(
        e.cause,
        Cause::Input {
            code: Input::InvalidShape,
            ..
        }
    ));
    assert_eq!(e.work, WorkPrepayReceiptV1::default());
    assert_eq!(c.snapshot().unwrap(), before);
}
