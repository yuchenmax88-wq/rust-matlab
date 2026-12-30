//! Public represented exact CSC defect: rectangular mixed cancellation and
//! a genuine 100k-row cyclic sparse band. Not a solve or a timing claim.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);

fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 16,
        reservations: 8,
        pins: 24,
        metadata_bytes: 1_000_000,
    }
}
fn exp(e: i64) -> u64 {
    e as u64
}
// Exact independent analytic endpoints for these small positive integers,
// built from each already-known integer's leading bit. No engine dyadic
// arithmetic, matrix traversal, or floating calculation of |b|+|Ax|.
fn integer_bounds(v: u64) -> [u64; 4] {
    if v == 0 {
        return [0; 4];
    }
    let h = 63 - v.leading_zeros();
    assert!(h <= 52);
    let m = v << (52 - h);
    let e = exp(i64::from(h) - 52);
    [m, e, m, e]
}
fn integer_row(d: i64, denominator: u64) -> [u64; 9] {
    let a = integer_bounds(d.unsigned_abs());
    let b = integer_bounds(denominator);
    [
        (d as f64).to_bits(),
        a[0],
        a[1],
        a[2],
        a[3],
        b[0],
        b[1],
        b[2],
        b[3],
    ]
}
// Independent pre-registered action sequence. A refill tops unused credit
// back up to 4096, rather than granting 4096 fresh credits. Thus each
// refill starts a maximal consecutive group of whole paid actions whose
// sum is at most one quantum. The final ceiling-limited grant cannot
// change the group count on a successful operation with exactly T work.
fn expected_refills(
    plan: u64,
    columns: impl Iterator<Item = u64> + Clone,
    rows: impl Iterator<Item = u64> + Clone,
) -> u128 {
    let mut groups = 0_u128;
    let mut used = 0_u64;
    let mut action = |cost: u64| {
        assert!(cost > 0 && cost <= 4096);
        if groups == 0 || used + cost > 4096 {
            groups += 1;
            used = 0;
        }
        used += cost;
    };
    for start in (0..plan).step_by(256) {
        action((plan - start).min(256));
    }
    for degree in columns.clone() {
        action(2);
        for _ in 0..degree {
            action(3);
        }
    }
    for _ in rows.clone() {
        action(4);
    }
    for degree in columns {
        action(2);
        for _ in 0..degree {
            action(6);
        }
    }
    for _ in rows.clone() {
        action(2);
    }
    for degree in rows {
        action(512);
        for _ in 0..degree {
            action(256);
        }
        action(2048);
        action(9);
    }
    groups
}

fn assert_receipt(
    receipt: &NativeCscDefectReceiptV1,
    source: NativeCscDescriptorV1,
    output: &PinnedU64V1<'_>,
    b: &PinnedF64V1<'_>,
    x: &PinnedF64V1<'_>,
    distinct: u128,
    refills: u128,
) {
    let (r, c, z) = (source.shape.rows, source.shape.cols, source.nnz);
    let plan = 2 * r + 1 + 2 * z;
    assert_eq!(receipt.source, source);
    assert_eq!(receipt.b_owner_id, b.owner_id());
    assert_eq!(receipt.x_owner_id, x.owner_id());
    assert_eq!(receipt.output_owner_id, output.owner_id());
    assert_eq!(receipt.distinct_input_bytes, distinct);
    assert_eq!(receipt.rows_written, r);
    assert_eq!(receipt.lengths, [plan, 9 * r]);
    assert_eq!(
        receipt.requested_bytes,
        [u128::from(8 * plan), u128::from(72 * r)]
    );
    assert!(receipt.actual_capacity_bytes[0] >= 8 * plan);
    assert_eq!(receipt.actual_capacity_bytes[1], output.capacity_bytes());
    assert_eq!(output.as_slice().len(), 9 * r as usize);
    let tariff = u128::from(plan) + 4 * u128::from(c) + 265 * u128::from(z) + 2575 * u128::from(r);
    let actions =
        u128::from(plan.div_ceil(256)) + 2 * u128::from(c) + 3 * u128::from(z) + 5 * u128::from(r);
    assert_eq!(receipt.work.prepaid, tariff);
    assert_eq!(receipt.work.authorized, tariff);
    assert_eq!(receipt.work.unused, 0);
    assert_eq!(receipt.work.actions, actions);
    assert_eq!(receipt.work.refills, refills);
    assert_eq!(receipt.work.barriers, 2);
}

#[test]
fn public_exact_defect_rectangular_large_denominator() {
    let limits = ResourceLimitsV1 {
        resident_bytes: 8 << 20,
        work_credits: 1_000_000,
        payload_bytes: 4096,
        disk_bytes: 0,
        workers: 1,
    };
    let ctx =
        create_resource_context_v1(ResourceRequestV1::ExplicitV1(limits), slots(), &NO).unwrap();
    let job = ctx.open_job(limits, &NO).unwrap();
    let minsub = f64::from_bits(1);
    let (p, _) = job.import_u64(&[0, 1, 2, 4, 5, 6], &NO).unwrap();
    let (rows, _) = job.import_u64(&[0, 0, 1, 2, 1, 2], &NO).unwrap();
    let (a, _) = job
        .import_f64(&[f64::MAX, -f64::MAX, 4., -2., 5., 4.], &NO)
        .unwrap();
    let (b, _) = job.import_f64(&[minsub, 7., -5., 0.], &NO).unwrap();
    let (x, _) = job
        .import_f64(&[f64::MAX, f64::MAX, 3., -2., 0.5], &NO)
        .unwrap();
    let matrix = job
        .validate_csc(CscShapeV1 { rows: 4, cols: 5 }, &p, &rows, &a, &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let (packed, rc) = job.exact_csc_row_defect_v1(&matrix, &b, &x, &NO).unwrap();
    let distinct = [
        p.capacity_bytes(),
        rows.capacity_bytes(),
        a.capacity_bytes(),
        b.capacity_bytes(),
        x.capacity_bytes(),
    ]
    .into_iter()
    .map(u128::from)
    .sum();
    let refills = expected_refills(21, [1, 1, 2, 1, 1].into_iter(), [2, 2, 2, 0].into_iter());
    assert_eq!(refills, 4);
    assert_receipt(&rc, matrix.descriptor(), &packed, &b, &x, distinct, refills);
    // row0: minsub - MAX² + MAX² = minsub; denominator
    // 2 MAX² + minsub. MAX=(2^53−1)*2^971, hence 2 MAX² =
    // (2^106−2^54+1)*2^1943. Top 53-bit truncation has m=2^53−2,
    // exponent 1996, nonzero remainder; directed upper is m+1.
    let m = 1_u64 << 52;
    let huge = (1_u64 << 53) - 2;
    let want0 = [
        1,
        m,
        exp(-1126),
        m,
        exp(-1126),
        huge,
        exp(1996),
        huge + 1,
        exp(1996),
    ];
    // row1: 7−(12−10)=5, D=7+12+10=29
    // row2: −5−(−6+2)=−1, D=5+6+2=13; row3 empty.
    assert_eq!(
        packed.as_slice(),
        &[want0, integer_row(5, 29), integer_row(-1, 13), [0; 9]].concat()
    );
    assert_eq!(b.as_slice(), &[minsub, 7., -5., 0.]);
    assert_eq!(x.as_slice(), &[f64::MAX, f64::MAX, 3., -2., 0.5]);
    assert_eq!(a.as_slice(), &[f64::MAX, -f64::MAX, 4., -2., 5., 4.]);
    let after = ctx.snapshot().unwrap();
    assert_eq!(after.accepted_allocations, before.accepted_allocations + 2);
    assert_eq!(after.work_spent, before.work_spent + rc.work.prepaid);
    assert_eq!(after.payload_spent, before.payload_spent);
    assert_eq!(after.live_owners, before.live_owners + 1);
    assert_eq!(after.live_pin_slots, before.live_pin_slots + 1);
    assert_eq!(
        after.committed_bytes,
        before.committed_bytes + packed.capacity_bytes()
    );
    assert_eq!(
        (after.pending_bytes, after.live_reservations),
        (before.pending_bytes, before.live_reservations)
    );
    drop(packed);
    let done = ctx.snapshot().unwrap();
    assert_eq!(
        (done.committed_bytes, done.live_owners, done.live_pin_slots),
        (
            before.committed_bytes,
            before.live_owners,
            before.live_pin_slots
        )
    );
    drop(x);
    drop(b);
    drop(a);
    drop(rows);
    drop(p);
    let end = ctx.snapshot().unwrap();
    assert_eq!(
        (
            end.committed_bytes,
            end.pending_bytes,
            end.live_owners,
            end.live_reservations,
            end.live_pin_slots
        ),
        (0, 0, 0, 0, 0)
    );
}

#[test]
fn public_exact_defect_100k_cyclic_band() {
    const N: u64 = 100_000;
    const Z: u64 = 2 * N;
    // Actual same owner b=x. Payload counts it only once.
    const PAYLOAD: u64 = 8 * (6 * N + 1);
    let limits = ResourceLimitsV1 {
        resident_bytes: 64 << 20,
        work_credits: 512_000_000,
        payload_bytes: 8 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let ctx =
        create_resource_context_v1(ResourceRequestV1::ExplicitV1(limits), slots(), &NO).unwrap();
    let job = ctx.open_job(limits, &NO).unwrap();
    // A[i,i]=2, A[i,(i-1)%N]=-1. True wrap coupling prevents a
    // diagonal-only shortcut. Build canonical sorted CSC columns.
    let (p, rows, a) = {
        let mut ptr = Vec::with_capacity(N as usize + 1);
        let mut rows = Vec::with_capacity(Z as usize);
        let mut vals = Vec::with_capacity(Z as usize);
        ptr.push(0);
        for j in 0..N {
            if j + 1 == N {
                rows.extend([0, j]);
                vals.extend([-1., 2.]);
            } else {
                rows.extend([j, j + 1]);
                vals.extend([2., -1.]);
            }
            ptr.push(rows.len() as u64);
        }
        (
            job.import_u64(&ptr, &NO).unwrap().0,
            job.import_u64(&rows, &NO).unwrap().0,
            job.import_f64(&vals, &NO).unwrap().0,
        )
    };
    let x = {
        let words = (0..N)
            .map(|i| if i % 2 == 0 { 1. } else { 2. })
            .collect::<Vec<_>>();
        job.import_f64(&words, &NO).unwrap().0
    };
    let matrix = job
        .validate_csc(CscShapeV1 { rows: N, cols: N }, &p, &rows, &a, &NO)
        .unwrap();
    assert_eq!(matrix.descriptor().nnz, Z);
    let before = ctx.snapshot().unwrap();
    assert_eq!(before.payload_spent, PAYLOAD);
    let (packed, rc) = job.exact_csc_row_defect_v1(&matrix, &x, &x, &NO).unwrap();
    let distinct = [
        p.capacity_bytes(),
        rows.capacity_bytes(),
        a.capacity_bytes(),
        x.capacity_bytes(),
    ]
    .into_iter()
    .map(u128::from)
    .sum();
    let refills = expected_refills(
        6 * N + 1,
        std::iter::repeat_n(2, N as usize),
        std::iter::repeat_n(2, N as usize),
    );
    assert_eq!(refills, 100_830);
    assert_receipt(&rc, matrix.descriptor(), &packed, &x, &x, distinct, refills);
    assert_eq!(rc.b_owner_id, rc.x_owner_id);
    // Even rows b=1, terms (2,-2), d=1, D=5. Odd rows
    // b=2, terms (4,-1), d=−1, D=7. Both exact integers.
    // Independent row oracle, no output used to infer its expected value.
    let even = integer_row(1, 5);
    let odd = integer_row(-1, 7);
    let (packed_rows, remainder) = packed
        .as_slice()
        .as_chunks::<NATIVE_CSC_DEFECT_ROW_STRIDE_V1>();
    assert!(remainder.is_empty());
    for (i, actual) in packed_rows.iter().enumerate() {
        assert_eq!(actual, if i % 2 == 0 { &even } else { &odd }, "row {i}");
        assert_eq!(x.as_slice()[i], if i % 2 == 0 { 1. } else { 2. });
    }
    let after = ctx.snapshot().unwrap();
    assert_eq!(after.accepted_allocations, before.accepted_allocations + 2);
    assert_eq!(after.work_spent, before.work_spent + 311_500_001);
    assert_eq!(after.payload_spent, PAYLOAD);
    assert_eq!(after.live_owners, before.live_owners + 1);
    assert_eq!(after.live_pin_slots, before.live_pin_slots + 1);
    assert_eq!(
        after.committed_bytes,
        before.committed_bytes + packed.capacity_bytes()
    );
    assert_eq!(
        (after.pending_bytes, after.live_reservations),
        (before.pending_bytes, before.live_reservations)
    );
    assert!(after.peak_resident_bytes <= limits.resident_bytes);
    drop(packed);
    let done = ctx.snapshot().unwrap();
    assert_eq!(
        (done.committed_bytes, done.live_owners, done.live_pin_slots),
        (
            before.committed_bytes,
            before.live_owners,
            before.live_pin_slots
        )
    );
    drop(x);
    drop(a);
    drop(rows);
    drop(p);
    let end = ctx.snapshot().unwrap();
    assert_eq!(
        (
            end.committed_bytes,
            end.pending_bytes,
            end.live_owners,
            end.live_reservations,
            end.live_pin_slots
        ),
        (0, 0, 0, 0, 0)
    );
    assert_eq!(end.payload_spent, PAYLOAD);
}
