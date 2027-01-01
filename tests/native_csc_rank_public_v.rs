//! Independent proof classification and exact represented rank; no numeric solver.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
type Receipt = NativeCscRankReceiptV1;
type Outcome = NativeCscRankOutcomeV1;
type Proof = NativeCscRankProofV1;
type Singular = NativeCscRankSingularCodeV1;
type Unproven = NativeCscRankUnprovenCodeV1;
type Site = NativeCscRankSiteV1;
struct Case {
    name: &'static str,
    n: u64,
    rank: u64,
    ptr: &'static [u64],
    rows: &'static [u64],
    bits: &'static [u64],
    code: &'static str,
    row: Option<u64>,
    col: Option<u64>,
    slot: Option<u64>,
    peeled: u64,
    remaining: u64,
    strict: u64,
    reached: u64,
    work: u128,
    actions: u128,
    dominance: bool,
}
include!("../validation/native-csc-rank-v/reference.rs");
fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 64 << 20,
        work_credits: 512_000_000,
        payload_bytes: 16 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 1,
        owners: 16,
        reservations: 16,
        pins: 24,
        metadata_bytes: 1_000_000,
    }
}
fn site_actual(s: Site, row: Option<u64>, col: Option<u64>, slot: Option<u64>) {
    if let Some(i) = row {
        assert_eq!(s.row, Some(i));
    }
    if let Some(i) = col {
        assert_eq!(s.column, Some(i));
    }
    if let Some(i) = slot {
        assert_eq!(s.slot, Some(i));
    }
}
fn score_outcome(o: Outcome, c: &Case) {
    match o {
        Outcome::Proven { proof } => {
            assert_eq!(c.rank, c.n, "{}", c.name);
            assert_eq!(
                c.code,
                match proof {
                    Proof::Singleton => "Singleton",
                    Proof::WeaklyChainedDominant => "WeaklyChainedDominant",
                },
                "{}",
                c.name
            );
        }
        Outcome::SingularWitness { code, site } => {
            assert!(c.rank < c.n, "{}", c.name);
            assert_eq!(
                c.code,
                match code {
                    Singular::EmptyColumn => "EmptyColumn",
                    Singular::EmptyRow => "EmptyRow",
                    Singular::ReducedEmptyRow => "ReducedEmptyRow",
                },
                "{}",
                c.name
            );
            site_actual(site, c.row, c.col, c.slot);
        }
        Outcome::Unproven { code, site } => {
            assert_eq!(
                c.code,
                match code {
                    Unproven::ActiveSetMismatch => "ActiveSetMismatch",
                    Unproven::MissingDiagonal => "MissingDiagonal",
                    Unproven::DominanceBoundOverflow => "DominanceBoundOverflow",
                    Unproven::NotWeaklyDominant => "NotWeaklyDominant",
                    Unproven::UnreachableStrictRow => "UnreachableStrictRow",
                },
                "{}",
                c.name
            );
            site_actual(site, c.row, c.col, c.slot);
        }
    }
}
fn clean(
    before: ResourceContextSnapshotV1,
    after: ResourceContextSnapshotV1,
    rc: &Receipt,
    n: u64,
    dominance: bool,
) {
    let role = [8, 8, 8, 1, 1, 8, 8];
    for (i, mul) in role.into_iter().enumerate() {
        let allocated = i < 5 || dominance;
        assert_eq!(rc.actual_capacity_bytes[i].is_some(), allocated);
        if allocated {
            let size = mul * n;
            assert_eq!(rc.requested_bytes[i], u128::from(size));
            assert!(rc.actual_capacity_bytes[i].unwrap() >= size);
        }
    }
    let phase1 = rc.actual_capacity_bytes[..5].iter().flatten().sum::<u64>();
    let phase2 = rc.actual_capacity_bytes[2..].iter().flatten().sum::<u64>();
    assert_eq!(after.committed_bytes, before.committed_bytes);
    assert_eq!(after.pending_bytes, before.pending_bytes);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(after.live_owners, before.live_owners);
    assert_eq!(after.live_pin_slots, before.live_pin_slots);
    assert_eq!(after.payload_spent, before.payload_spent);
    assert_eq!(
        after.accepted_allocations,
        before.accepted_allocations + if dominance { 7 } else { 5 }
    );
    assert_eq!(after.work_spent, before.work_spent + rc.work.prepaid);
    assert_eq!(
        rc.work.prepaid,
        rc.work.authorized + u128::from(rc.work.unused)
    );
    assert!(after.peak_resident_bytes >= before.committed_bytes + phase1.max(phase2));
}
#[inline(never)]
fn case(c: &Case) {
    let l = limits();
    let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let p = j.import_u64(c.ptr, &NO).unwrap().0;
    let rows = j.import_u64(c.rows, &NO).unwrap().0;
    let values = c
        .bits
        .iter()
        .copied()
        .map(f64::from_bits)
        .collect::<Vec<_>>();
    let a = j.import_f64(&values, &NO).unwrap().0;
    let matrix = j
        .validate_csc(
            CscShapeV1 {
                rows: c.n,
                cols: c.n,
            },
            &p,
            &rows,
            &a,
            &NO,
        )
        .unwrap();
    let source = matrix.descriptor();
    let before = ctx.snapshot().unwrap();
    let rc = j.certify_native_csc_rank_v1(&matrix, &NO).unwrap();
    assert_eq!(rc.matrix, source);
    score_outcome(rc.outcome, c);
    assert_eq!(
        (rc.peeled, rc.remaining, rc.strict_rows, rc.reached_rows),
        (c.peeled, c.remaining, c.strict, c.reached),
        "{}",
        c.name
    );
    assert_eq!(
        (rc.work.authorized, rc.work.actions),
        (c.work, c.actions),
        "{}",
        c.name
    );
    clean(before, ctx.snapshot().unwrap(), &rc, c.n, c.dominance);
    assert_eq!(matrix.descriptor(), source);
    assert_eq!(matrix.col_ptr(), c.ptr);
    assert_eq!(matrix.row_idx(), c.rows);
    assert!(
        matrix
            .values()
            .iter()
            .zip(c.bits)
            .all(|(x, b)| x.to_bits() == *b)
    );
}
#[test]
fn represented_fraction_rank_and_conservative_certificate_cases() {
    assert_eq!(CASES.len(), 118);
    for c in CASES {
        case(c);
    }
}
#[test]
fn actual_canonical_shape_and_entry_cancel_are_no_rank_charge() {
    let l = limits();
    let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let p = j.import_u64(&[0, 1], &NO).unwrap().0;
    let r = j.import_u64(&[0], &NO).unwrap().0;
    let a = j.import_f64(&[1.], &NO).unwrap().0;
    let rect = j
        .validate_csc(CscShapeV1 { rows: 2, cols: 1 }, &p, &r, &a, &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let error = j.certify_native_csc_rank_v1(&rect, &NO).unwrap_err();
    assert!(matches!(
        error.cause,
        NativeCscRankCauseV1::Input {
            operand: NativeCscRankOperandV1::Shape,
            code: NativeCscRankInputCodeV1::InvalidShape
        }
    ));
    assert_eq!(error.work.authorized, 0);
    assert_eq!(ctx.snapshot().unwrap(), before);
    let sq = j
        .validate_csc(CscShapeV1 { rows: 1, cols: 1 }, &p, &r, &a, &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let error = j
        .certify_native_csc_rank_v1(&sq, &AtomicBool::new(true))
        .unwrap_err();
    assert_eq!(error.stage, NativeCscRankStageV1::Entry);
    assert_eq!(error.work.authorized, 0);
    assert_eq!(ctx.snapshot().unwrap(), before);
}
#[derive(Clone, Copy)]
enum Scale {
    Symmetric,
    Directed,
    Triangular,
}
#[inline(never)]
fn scale(kind: Scale) {
    const N: u64 = 100_000;
    let l = limits();
    let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let k = match kind {
        Scale::Symmetric => 3 * N - 2,
        Scale::Directed => 2 * N,
        Scale::Triangular => 2 * N - 1,
    };
    let mut ptr = Vec::with_capacity(N as usize + 1);
    let mut row = Vec::with_capacity(k as usize);
    let mut val = Vec::with_capacity(k as usize);
    ptr.push(0);
    for col in 0..N {
        if col > 0 && matches!(kind, Scale::Symmetric | Scale::Directed) {
            row.push(col - 1);
            val.push(-1.);
        }
        row.push(col);
        val.push(if matches!(kind, Scale::Symmetric) {
            2.
        } else {
            1.
        });
        if col + 1 < N {
            match kind {
                Scale::Symmetric | Scale::Triangular => {
                    row.push(col + 1);
                    val.push(-1.);
                }
                Scale::Directed if col + 2 == N => {
                    row.push(N - 1);
                    val.push(-0.5);
                }
                Scale::Directed => (),
            }
        }
        ptr.push(row.len() as u64);
    }
    assert_eq!(row.len() as u64, k);
    let p = j.import_u64(&ptr, &NO).unwrap().0;
    let r = j.import_u64(&row, &NO).unwrap().0;
    let a = j.import_f64(&val, &NO).unwrap().0;
    let matrix = j
        .validate_csc(CscShapeV1 { rows: N, cols: N }, &p, &r, &a, &NO)
        .unwrap();
    let descriptor = matrix.descriptor();
    let before = ctx.snapshot().unwrap();
    let rc = j.certify_native_csc_rank_v1(&matrix, &NO).unwrap();
    let (peeled, remaining, strict, reached, proof, work, actions, dominance) = match kind {
        Scale::Symmetric => (
            0,
            N,
            2,
            N,
            Proof::WeaklyChainedDominant,
            64 + 38 * N + 16 * k,
            1 + 9 * N + 3 * k,
            true,
        ),
        Scale::Directed => (
            0,
            N,
            1,
            N,
            Proof::WeaklyChainedDominant,
            64 + 38 * N + 16 * k,
            1 + 9 * N + 3 * k,
            true,
        ),
        Scale::Triangular => (
            N,
            0,
            0,
            0,
            Proof::Singleton,
            64 + 28 * N + 12 * k,
            1 + 5 * N + 2 * k,
            false,
        ),
    };
    assert_eq!(rc.matrix, descriptor);
    assert_eq!(rc.outcome, Outcome::Proven { proof });
    assert_eq!(
        (rc.peeled, rc.remaining, rc.strict_rows, rc.reached_rows),
        (peeled, remaining, strict, reached)
    );
    assert_eq!(
        (rc.work.authorized, rc.work.actions),
        (u128::from(work), u128::from(actions))
    );
    clean(before, ctx.snapshot().unwrap(), &rc, N, dominance);
    assert_eq!(matrix.descriptor(), descriptor);
    assert_eq!(matrix.col_ptr(), ptr);
    assert_eq!(matrix.row_idx(), row);
    assert!(
        matrix
            .values()
            .iter()
            .zip(val)
            .all(|(x, y)| x.to_bits() == y.to_bits())
    );
}
#[test]
#[ignore = "actual 100k sparse SPD connected chain; explicit scale gate"]
fn actual_connected_100k_anchored_chain() {
    scale(Scale::Symmetric);
}
#[test]
#[ignore = "actual 100k directed chain with strict terminal row; explicit scale gate"]
fn actual_directed_100k_reverse_flood() {
    scale(Scale::Directed);
}
#[test]
#[ignore = "actual 100k triangular lower bidiagonal; explicit scale gate"]
fn actual_triangular_100k_singleton_peeling() {
    scale(Scale::Triangular);
}
