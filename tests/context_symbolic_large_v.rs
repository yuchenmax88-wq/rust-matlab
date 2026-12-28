//! Supervised actual native diagonal scale; no dense materialization, no solver claim.
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
use std::time::Instant;
static NO: AtomicBool = AtomicBool::new(false);
struct Large {
    n: u64,
    pattern: [u8; 32],
    plan: [u8; 32],
}
const CASES: &[Large] = include!("fixtures/context-symbolic-v1/context-symbolic-large-table.rs");
fn limits(r: u64, w: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: 8 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn run(x: &Large) {
    let n = x.n;
    let l = limits(768 * 1024 * 1024, 1_000_000_000);
    let c = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 9,
            reservations: 7,
            pins: 9,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let t0 = Instant::now();
    let (ptr, pr) = j.allocate_u64_progression(n + 1, 0, 1, &NO).unwrap();
    let (rows, rr) = j.allocate_u64_progression(n, 0, 1, &NO).unwrap();
    let (values, vr) = j.allocate_f64_fill(n, 2., &NO).unwrap();
    let view = j
        .validate_csc(CscShapeV1 { rows: n, cols: n }, &ptr, &rows, &values, &NO)
        .unwrap();
    let before = c.snapshot().unwrap();
    assert_eq!(before.work_spent, 14 * u128::from(n) + 5);
    let t1 = Instant::now();
    let (plan, r) = j
        .analyze_sparse_symbolic(
            &view,
            ContextSparseOrderV1::Natural,
            ContextSparseIndexWidthV1::CompactU32,
            Some(n),
            Some(0),
            &NO,
        )
        .unwrap();
    let t2 = Instant::now();
    let d = plan.descriptor();
    assert_eq!((d.n, d.m, d.f, d.u), (n, n, n, 0));
    assert_eq!(d.pattern_digest, x.pattern);
    assert_eq!(d.plan_digest, x.plan);
    assert_eq!(r.lengths, [n, n, n, n, n, n, n + 1, n, n + 1, 0]);
    assert_eq!(
        r.stage_requested_bytes,
        [
            16 * u128::from(n),
            8 * u128::from(n),
            4 * u128::from(2 * n + 1),
            4 * u128::from(n + 1)
        ]
    );
    assert_eq!(r.completed, [0, n, n, n, n, 0, 0, n, 0, 0, 0]);
    let a = r.actual_capacity_bytes;
    for i in 0..10 {
        assert!(a[i] >= 4 * r.lengths[i] && a[i] % 4 == 0);
    }
    let fbytes = [0, 1, 6, 7, 8, 9].into_iter().map(|i| a[i]).sum::<u64>();
    let peak = [
        a[0] + a[1] + a[2] + a[3],
        a[0] + a[1] + a[2] + a[4] + a[5],
        a[0] + a[1] + a[2] + a[4] + a[5] + a[6] + a[7],
        a[0] + a[1] + a[5] + a[6] + a[7] + a[8] + a[9],
    ]
    .into_iter()
    .max()
    .unwrap();
    assert_eq!(
        d.distinct_backing_bytes,
        u128::from(pr.actual_capacity_bytes + rr.actual_capacity_bytes + fbytes)
    );
    assert_eq!(
        d.capacity_bytes,
        [
            pr.actual_capacity_bytes,
            rr.actual_capacity_bytes,
            a[0],
            a[1],
            a[6],
            a[7],
            a[8],
            a[9]
        ]
    );
    assert_eq!(
        r.work.prepaid,
        r.work.authorized + u128::from(r.work.unused)
    );
    assert!(r.work.unused <= 4095 && r.work.authorized >= r.work.actions);
    let after = c.snapshot().unwrap();
    assert_eq!(after.work_spent - before.work_spent, r.work.prepaid);
    assert_eq!(after.committed_bytes, before.committed_bytes + fbytes);
    assert_eq!(after.peak_resident_bytes, before.committed_bytes + peak);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 10);
    assert_eq!(after.live_owners, 9);
    assert_eq!(after.live_pin_slots, 3);
    let pinned = j.pin_sparse_symbolic(&plan, &NO).unwrap();
    assert_eq!(pinned.descriptor(), d);
    assert!(pinned.source_ptr().iter().copied().eq(0..=n));
    assert!(pinned.source_rows().iter().copied().eq(0..n));
    assert!(
        values
            .as_slice()
            .iter()
            .all(|v| v.to_bits() == 2.0f64.to_bits())
    );
    match pinned.arrays() {
        ContextSparseArraysV1::Compact {
            p,
            q,
            lptr,
            lrows,
            incptr,
            pairs,
        } => {
            for v in [p, q, lrows] {
                assert!(v.iter().copied().map(u64::from).eq(0..n));
            }
            assert!(lptr.iter().copied().map(u64::from).eq(0..=n));
            assert_eq!(incptr.len(), (n + 1) as usize);
            assert!(incptr.iter().all(|&v| v == 0));
            assert!(pairs.is_empty());
        }
        _ => panic!("wrong index width"),
    }
    let t3 = Instant::now();
    drop(pinned);
    drop(values);
    drop(rows);
    drop(ptr);
    drop(j);
    let retained = c.snapshot().unwrap();
    assert_eq!(retained.live_owners, 8);
    assert_eq!(retained.live_pin_slots, 0);
    assert_eq!(
        retained.committed_bytes,
        u64::try_from(d.distinct_backing_bytes).unwrap()
    );
    drop(plan);
    let end = c.snapshot().unwrap();
    assert_eq!(end.committed_bytes, 0);
    assert_eq!(end.live_owners, 0);
    println!(
        "S2B_SCALE n={n} source_cap={:?} role_caps={:?} peak={} retained={} w_total={} w_symbolic={:?} input_validate_ms={} analyze_ms={} verify_ms={} pattern={:02x?} plan={:02x?}",
        [
            pr.actual_capacity_bytes,
            rr.actual_capacity_bytes,
            vr.actual_capacity_bytes
        ],
        a,
        after.peak_resident_bytes,
        retained.committed_bytes,
        after.work_spent,
        r.work,
        t1.duration_since(t0).as_millis(),
        t2.duration_since(t1).as_millis(),
        t3.duration_since(t2).as_millis(),
        d.pattern_digest,
        d.plan_digest
    );
}
#[test]
#[ignore = "supervised native scale"]
fn actual_context_symbolic_diag_100001() {
    run(&CASES[0]);
}
#[test]
#[ignore = "supervised native scale"]
fn actual_context_symbolic_diag_1m() {
    run(&CASES[1]);
}
#[test]
#[ignore = "supervised native scale"]
fn actual_context_symbolic_diag_10m() {
    run(&CASES[2]);
}
