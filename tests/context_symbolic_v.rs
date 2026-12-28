//! Independent context-aware graph-clique oracle. No candidate arithmetic or legacy pricing.
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
static YES: AtomicBool = AtomicBool::new(true);
struct WidthExpected {
    f: u64,
    u: u128,
    plan: [u8; 32],
    p: &'static [u64],
    q: &'static [u64],
    lp: &'static [u64],
    lr: &'static [u64],
    ip: &'static [u64],
    pairs: &'static [u64],
}
#[allow(clippy::large_enum_variant)] // frozen literal reference table; no heap indirection
enum Expected {
    Valid([WidthExpected; 2]),
    Shape,
    PermutationLength,
    Core {
        kind: &'static str,
        col: Option<u64>,
        row: Option<u64>,
        slot: Option<u64>,
        word: Option<u64>,
    },
}
struct Case {
    label: &'static str,
    n: u64,
    m: u64,
    ptr: &'static [u64],
    rows: &'static [u64],
    raw: &'static [u64],
    provided: Option<&'static [u64]>,
    pattern: [u8; 32],
    expected: Expected,
}
const CASES: &[Case] = include!("fixtures/context-symbolic-v1/context-symbolic-table.rs");
fn l(r: u64, w: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: 8 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn c(r: u64, w: u128) -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l(r, w)),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 10,
            reservations: 7,
            pins: 10,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap()
}
fn id(slot: u32) -> ResourceOwnerIdV1 {
    ResourceOwnerIdV1 {
        slot,
        generation: 1,
    }
}
fn w_width(k: usize) -> (ContextSparseIndexWidthV1, u64) {
    if k == 0 {
        (ContextSparseIndexWidthV1::CompactU32, 4)
    } else {
        (ContextSparseIndexWidthV1::WideU64, 8)
    }
}
fn stage_lengths(n: u64, f: u64) -> [u64; 10] {
    [n, n, n, n, n, n, n + 1, f, n + 1, 2 * (f - n)]
}
fn stage_bytes(l: [u64; 10], w: u64) -> [u128; 4] {
    [
        l[..4].iter().sum::<u64>(),
        l[4] + l[5],
        l[6] + l[7],
        l[8] + l[9],
    ]
    .map(|x| u128::from(x) * u128::from(w))
}
fn peak(a: [u64; 10]) -> u64 {
    [
        a[0] + a[1] + a[2] + a[3],
        a[0] + a[1] + a[2] + a[4] + a[5],
        a[0] + a[1] + a[2] + a[4] + a[5] + a[6] + a[7],
        a[0] + a[1] + a[5] + a[6] + a[7] + a[8] + a[9],
    ]
    .into_iter()
    .max()
    .unwrap()
}
const FINALS: [usize; 6] = [0, 1, 6, 7, 8, 9];
macro_rules! equal_arrays {
    ($p:expr,$q:expr,$lp:expr,$lr:expr,$ip:expr,$pairs:expr,$e:expr,$label:expr) => {{
        for (actual, expected) in [
            ($p, $e.p),
            ($q, $e.q),
            ($lp, $e.lp),
            ($lr, $e.lr),
            ($ip, $e.ip),
            ($pairs, $e.pairs),
        ] {
            assert!(
                actual
                    .iter()
                    .copied()
                    .map(u64::from)
                    .eq(expected.iter().copied()),
                "{}",
                $label
            );
        }
    }};
}
fn check_pinned(
    p: &PinnedSparseSymbolicPlanV1<'_>,
    desc: ContextSparseSymbolicDescriptorV1,
    c: &Case,
    e: &WidthExpected,
    w: u64,
) {
    assert_eq!(p.descriptor(), desc, "{}", c.label);
    assert_eq!(p.source_ptr(), c.ptr, "{}", c.label);
    assert_eq!(p.source_rows(), c.rows, "{}", c.label);
    match p.arrays() {
        ContextSparseArraysV1::Compact {
            p,
            q,
            lptr,
            lrows,
            incptr,
            pairs,
        } => {
            assert_eq!(w, 4);
            equal_arrays!(p, q, lptr, lrows, incptr, pairs, e, c.label);
        }
        ContextSparseArraysV1::Wide {
            p,
            q,
            lptr,
            lrows,
            incptr,
            pairs,
        } => {
            assert_eq!(w, 8);
            equal_arrays!(p, q, lptr, lrows, incptr, pairs, e, c.label);
        }
    }
}
fn check_success(case: &Case, width_index: usize, e: &WidthExpected) {
    let (width, w) = w_width(width_index);
    let ctx = c(8 << 20, 2_000_000);
    let j = ctx.open_job(l(8 << 20, 2_000_000), &NO).unwrap();
    let (ptr, _) = j.import_u64(case.ptr, &NO).unwrap();
    let (rows, _) = j.import_u64(case.rows, &NO).unwrap();
    let values: Vec<f64> = case.raw.iter().copied().map(f64::from_bits).collect();
    let (vals, _) = j.import_f64(&values, &NO).unwrap();
    let supplied = case.provided.map(|p| j.import_u64(p, &NO).unwrap().0);
    let order = match &supplied {
        None => ContextSparseOrderV1::Natural,
        Some(p) => ContextSparseOrderV1::Provided(p),
    };
    let kind = if supplied.is_none() {
        ContextSparseOrderKindV1::Natural
    } else {
        ContextSparseOrderKindV1::Provided
    };
    let view = j
        .validate_csc(
            CscShapeV1 {
                rows: case.n,
                cols: case.n,
            },
            &ptr,
            &rows,
            &vals,
            &NO,
        )
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let j_before = j.snapshot().unwrap();
    // Exact independently-known fill/update caps must admit, not broad caps.
    let (plan, r) = j
        .analyze_sparse_symbolic(&view, order, width, Some(e.f), Some(e.u), &NO)
        .unwrap_or_else(|x| panic!("{}: {x:?}", case.label));
    let d = plan.descriptor();
    assert_eq!(
        (d.n, d.m, d.f, d.u),
        (case.n, case.m, e.f, e.u),
        "{}",
        case.label
    );
    assert_eq!(
        (d.width, d.order, d.pattern_digest, d.plan_digest),
        (width, kind, case.pattern, e.plan),
        "{}",
        case.label
    );
    let lengths = stage_lengths(case.n, e.f);
    assert_eq!(r.lengths, lengths, "{}", case.label);
    assert_eq!(
        r.stage_requested_bytes,
        stage_bytes(lengths, w),
        "{}",
        case.label
    );
    let a = r.actual_capacity_bytes;
    for i in 0..10 {
        assert!(
            a[i] >= lengths[i] * w && a[i] % w == 0,
            "{} role {i}",
            case.label
        );
    }
    let start = if supplied.is_some() { 4 } else { 3 };
    assert_eq!(
        d.owner_ids,
        [
            id(0),
            id(1),
            id(start),
            id(start + 1),
            id(start + 2),
            id(start + 3),
            id(start + 4),
            id(start + 5)
        ]
    );
    assert_eq!(
        &d.capacity_bytes[..2],
        &[ptr.capacity_bytes(), rows.capacity_bytes()]
    );
    for (i, k) in FINALS.into_iter().enumerate() {
        assert_eq!(d.capacity_bytes[i + 2], a[k]);
    }
    let final_bytes = FINALS.into_iter().map(|k| a[k]).sum::<u64>();
    let retained = ptr.capacity_bytes() + rows.capacity_bytes() + final_bytes;
    assert_eq!(d.distinct_backing_bytes, u128::from(retained));
    let n = case.n;
    let off = e.f - n;
    assert_eq!(
        r.completed,
        [case.m - n, n, n, n, n, off, off, e.f, off, off, off],
        "{}",
        case.label
    );
    assert_eq!(
        r.work.prepaid,
        r.work.authorized + u128::from(r.work.unused)
    );
    assert!(
        r.work.unused <= 4095
            && r.work.authorized >= r.work.actions
            && r.work.actions > 0
            && r.work.refills > 0
    );
    let mut expected = before;
    expected.committed_bytes += final_bytes;
    expected.peak_resident_bytes = expected
        .peak_resident_bytes
        .max(before.committed_bytes + peak(a));
    expected.work_spent += r.work.prepaid;
    expected.live_owners += 6;
    expected.allocator_attempts += 10;
    expected.allocator_returns += 10;
    expected.accepted_allocations += 10;
    assert_eq!(ctx.snapshot().unwrap(), expected, "{}", case.label);
    let mut ej = j_before;
    ej.work_spent += r.work.prepaid;
    ej.peak_resident_bytes = ej.peak_resident_bytes.max(j_before.pinned_bytes + peak(a));
    assert_eq!(j.snapshot().unwrap(), ej);
    let pinned = j.pin_sparse_symbolic(&plan, &NO).unwrap();
    check_pinned(&pinned, d, case, e, w);
    expected.live_pin_slots += 6;
    ej.pinned_bytes += final_bytes;
    ej.distinct_pins += 6;
    assert_eq!(ctx.snapshot().unwrap(), expected);
    assert_eq!(j.snapshot().unwrap(), ej);
    drop(pinned);
    expected.live_pin_slots -= 6;
    ej.pinned_bytes -= final_bytes;
    ej.distinct_pins -= 6;
    assert_eq!(j.snapshot().unwrap(), ej);
    assert_eq!(ctx.snapshot().unwrap(), expected);
    assert!(
        vals.as_slice()
            .iter()
            .map(|v| v.to_bits())
            .eq(case.raw.iter().copied())
    );
    drop(supplied);
    drop(vals);
    drop(rows);
    drop(ptr);
    drop(j);
    expected.committed_bytes = retained;
    expected.live_owners = 8;
    expected.live_pin_slots = 0;
    expected.active_jobs = 0;
    expected.live_job_slots = 0;
    expected.workers_held = 0;
    assert_eq!(
        ctx.snapshot().unwrap(),
        expected,
        "{} source values/perm must not retain",
        case.label
    );
    let next = ctx.open_job(l(retained, 2_000_000), &NO).unwrap();
    let before = ctx.snapshot().unwrap();
    let p = next.pin_sparse_symbolic(&plan, &NO).unwrap();
    check_pinned(&p, d, case, e, w);
    let mut exp = before;
    exp.live_pin_slots += 8;
    assert_eq!(ctx.snapshot().unwrap(), exp);
    let jx = next.snapshot().unwrap();
    assert_eq!(jx.pinned_bytes, retained);
    assert_eq!(jx.distinct_pins, 8);
    assert_eq!(jx.work_spent, 0);
    assert_eq!(jx.payload_spent, 0);
    drop(p);
    assert_eq!(ctx.snapshot().unwrap(), before);
    drop(next);
    let mut exp = ctx.snapshot().unwrap();
    drop(plan);
    exp.live_owners = 0;
    exp.committed_bytes = 0;
    assert_eq!(ctx.snapshot().unwrap(), exp);
}
fn check_invalid(case: &Case) {
    let ctx = c(8 << 20, 2_000_000);
    let j = ctx.open_job(l(8 << 20, 2_000_000), &NO).unwrap();
    let (ptr, _) = j.import_u64(case.ptr, &NO).unwrap();
    let (rows, _) = j.import_u64(case.rows, &NO).unwrap();
    let values: Vec<f64> = case.raw.iter().copied().map(f64::from_bits).collect();
    let (vals, _) = j.import_f64(&values, &NO).unwrap();
    let supplied = case.provided.map(|p| j.import_u64(p, &NO).unwrap().0);
    let order = match &supplied {
        None => ContextSparseOrderV1::Natural,
        Some(p) => ContextSparseOrderV1::Provided(p),
    };
    let view = j
        .validate_csc(
            CscShapeV1 {
                rows: case.n,
                cols: case.n,
            },
            &ptr,
            &rows,
            &vals,
            &NO,
        )
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let jb = j.snapshot().unwrap();
    let err = match j.analyze_sparse_symbolic(
        &view,
        order,
        ContextSparseIndexWidthV1::CompactU32,
        None,
        None,
        &NO,
    ) {
        Err(e) => e,
        Ok(_) => panic!("{} unexpected", case.label),
    };
    match &case.expected {
        Expected::Shape => match err {
            ContextSparseSymbolicErrorV1::Core(e) => {
                assert_eq!(format!("{:?}", e.phase), "Admission");
                assert_eq!(e.code, ContextMeterCodeV1::Core("R_CONTEXT_SYMBOLIC_EMPTY"));
            }
            _ => panic!("{} {err:?}", case.label),
        },
        Expected::PermutationLength => assert!(
            matches!(
                err,
                ContextSparseSymbolicErrorV1::Ingress(
                    ContextSparseIngressCodeV1::PermutationLength
                )
            ),
            "{} {err:?}",
            case.label
        ),
        Expected::Core {
            kind,
            col,
            row,
            slot,
            word,
        } => match err {
            ContextSparseSymbolicErrorV1::Core(e) => {
                let (phase, code) = match *kind {
                    "MissingDiagonal" => ("Symmetry", "R_A04_SPS_MISSING_DIAGONAL"),
                    "PatternAsymmetry" => ("Symmetry", "R_A04_SPS_PATTERN_ASYMMETRY"),
                    "PermutationDuplicate" | "PermutationRange" => {
                        ("Permutation", "R_A04_SPS_PERMUTATION")
                    }
                    _ => unreachable!(),
                };
                assert_eq!(format!("{:?}", e.phase), phase, "{}", case.label);
                assert_eq!(e.code, ContextMeterCodeV1::Core(code), "{}", case.label);
                assert_eq!(e.coords.col, *col, "{}", case.label);
                assert_eq!(e.coords.row, *row, "{}", case.label);
                assert_eq!(e.coords.slot, *slot, "{}", case.label);
                assert_eq!(e.coords.word, *word, "{}", case.label);
                assert!(e.prepaid >= e.authorized);
            }
            _ => panic!("{} {err:?}", case.label),
        },
        _ => unreachable!(),
    }
    let after = ctx.snapshot().unwrap();
    let ja = j.snapshot().unwrap();
    assert_eq!(after.committed_bytes, before.committed_bytes);
    assert_eq!(after.live_owners, before.live_owners);
    assert_eq!(after.live_pin_slots, before.live_pin_slots);
    assert_eq!(after.pending_bytes, 0);
    assert_eq!(after.live_reservations, 0);
    assert_eq!(after.payload_spent, before.payload_spent);
    assert_eq!(ja.payload_spent, jb.payload_spent);
    assert_eq!(ja.pinned_bytes, jb.pinned_bytes);
    assert_eq!(ja.distinct_pins, jb.distinct_pins);
    assert_eq!(ja.pending_bytes, 0);
    assert_eq!(ja.live_reservations, 0);
    assert_eq!(
        after.work_spent - before.work_spent,
        ja.work_spent - jb.work_spent
    );
    assert!(
        vals.as_slice()
            .iter()
            .map(|v| v.to_bits())
            .eq(case.raw.iter().copied())
    );
}
#[test]
fn independent_context_symbolic_clique_corpus() {
    assert_eq!(CASES.len(), 36);
    let (mut ok, mut no) = (0, 0);
    for case in CASES {
        match &case.expected {
            Expected::Valid(w) => {
                for (i, e) in w.iter().enumerate() {
                    check_success(case, i, e);
                }
                ok += 1;
            }
            _ => {
                check_invalid(case);
                no += 1;
            }
        }
    }
    assert_eq!((ok, no), (27, 9));
}

#[test]
fn independent_context_symbolic_first_fill_update_and_work_refusals() {
    // Genuine tri(3): edges 0--1--2. F=5, U=2; first counted offdiag
    // k1,j0 then k2,j1 (second unique source slot5).
    let ptr_data = [0, 2, 5, 7];
    let row_data = [0, 1, 0, 1, 2, 1, 2];
    let raw = [2., -1., -1., 2., -1., -1., 2.];
    for (wi, (max_fill, max_updates, work, entry_cancel)) in [
        (Some(2), None, 2_000_000, false),
        (Some(4), None, 2_000_000, false),
        (None, Some(1), 2_000_000, false),
        (None, None, 82, false),
        (None, None, 2_000_000, true),
    ]
    .into_iter()
    .enumerate()
    {
        for k in 0..2 {
            let (width, _) = w_width(k);
            let ctx = c(8 << 20, work);
            let j = ctx.open_job(l(8 << 20, work), &NO).unwrap();
            let (ptr, _) = j.import_u64(&ptr_data, &NO).unwrap();
            let (rows, _) = j.import_u64(&row_data, &NO).unwrap();
            let (values, _) = j.import_f64(&raw, &NO).unwrap();
            let view = j
                .validate_csc(CscShapeV1 { rows: 3, cols: 3 }, &ptr, &rows, &values, &NO)
                .unwrap();
            let before = ctx.snapshot().unwrap();
            let jb = j.snapshot().unwrap();
            assert_eq!(before.work_spent, 82);
            let err = match j.analyze_sparse_symbolic(
                &view,
                ContextSparseOrderV1::Natural,
                width,
                max_fill,
                max_updates,
                if entry_cancel { &YES } else { &NO },
            ) {
                Ok(_) => panic!("unexpected cap/refusal success {wi}"),
                Err(e) => e,
            };
            match wi {
                0 => match err {
                    ContextSparseSymbolicErrorV1::Core(e) => {
                        assert_eq!(e.code, ContextMeterCodeV1::FillLimit);
                        assert_eq!(format!("{:?}", e.phase), "Admission");
                        assert_eq!(e.group, None);
                        assert_eq!(e.need, Some(3));
                        assert_eq!(e.cap, Some(2));
                        assert_eq!((e.fill, e.updates), (0, 0));
                        assert_eq!((e.prepaid, e.authorized), (0, 0));
                    }
                    _ => panic!("{err:?}"),
                },
                1 | 2 => match err {
                    ContextSparseSymbolicErrorV1::Core(e) => {
                        assert_eq!(
                            e.code,
                            if wi == 1 {
                                ContextMeterCodeV1::FillLimit
                            } else {
                                ContextMeterCodeV1::UpdateLimit
                            }
                        );
                        assert_eq!(format!("{:?}", e.phase), "Count");
                        assert_eq!(format!("{:?}", e.group), "Some(ReachCountUnique)");
                        assert_eq!(
                            (e.coords.col, e.coords.row, e.coords.slot),
                            (Some(2), Some(1), Some(5))
                        );
                        assert_eq!((e.fill, e.updates), (4, 1));
                        assert_eq!(
                            (e.need, e.cap),
                            if wi == 1 {
                                (Some(5), Some(4))
                            } else {
                                (Some(2), Some(1))
                            }
                        );
                    }
                    _ => panic!("{err:?}"),
                },
                3 => match err {
                    ContextSparseSymbolicErrorV1::Core(e) => {
                        match e.code {
                            ContextMeterCodeV1::Ledger(x) => {
                                assert_eq!(x.code, ResourceLedgerCodeV1::WorkLimit)
                            }
                            _ => panic!("{e:?}"),
                        }
                        assert_eq!(format!("{:?}", e.phase), "Symmetry");
                        assert_eq!(format!("{:?}", e.group), "Some(SymCol)");
                        assert_eq!(e.coords.col, Some(0));
                        assert_eq!((e.prepaid, e.authorized), (0, 0));
                    }
                    _ => panic!("{err:?}"),
                },
                4 => match err {
                    ContextSparseSymbolicErrorV1::Authority(e) => {
                        assert_eq!(e.role, None);
                        match e.code {
                            PlanAuthorityCodeV1::Ledger(x) => {
                                assert_eq!(x.code, ResourceLedgerCodeV1::Cancelled)
                            }
                            _ => panic!("{e:?}"),
                        }
                    }
                    _ => panic!("{err:?}"),
                },
                _ => unreachable!(),
            }
            let a = ctx.snapshot().unwrap();
            let ja = j.snapshot().unwrap();
            if matches!(wi, 0 | 3 | 4) {
                assert_eq!(a, before);
                assert_eq!(ja, jb);
            } else {
                assert_eq!(a.committed_bytes, before.committed_bytes);
                assert_eq!(a.live_owners, before.live_owners);
                assert_eq!(a.live_pin_slots, before.live_pin_slots);
                assert_eq!(a.pending_bytes, 0);
                assert_eq!(a.live_reservations, 0);
                assert_eq!(a.allocator_attempts - before.allocator_attempts, 6);
                assert_eq!(a.accepted_allocations - before.accepted_allocations, 6);
                assert_eq!(ja.pinned_bytes, jb.pinned_bytes);
                assert_eq!(ja.distinct_pins, jb.distinct_pins);
                assert_eq!(ja.pending_bytes, 0);
                assert_eq!(ja.live_reservations, 0);
                assert_eq!(
                    a.work_spent - before.work_spent,
                    ja.work_spent - jb.work_spent
                );
                assert!(a.work_spent > before.work_spent);
            }
            assert_eq!(values.as_slice(), raw);
        }
    }
}
