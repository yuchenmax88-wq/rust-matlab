//! Independent context sparse LLT numerical and owner authority oracle.
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
static YES: AtomicBool = AtomicBool::new(true);
struct Source {
    n: u64,
    m: u64,
    ptr: &'static [u64],
    rows: &'static [u64],
    raw: &'static [u64],
}
struct ExpectedCoords {
    original_col: Option<u64>,
    original_row: Option<u64>,
    original_slot: Option<u64>,
    mirror_slot: Option<u64>,
    col: Option<u64>,
    row: Option<u64>,
    prior_col: Option<u64>,
    prior_slot: Option<u64>,
    target_slot: Option<u64>,
    word: Option<u64>,
}
enum Expected {
    Valid {
        scale: u64,
        threshold: u64,
        words: &'static [u64],
        source_hash: [[u8; 32]; 2],
        factor_hash: [[u8; 32]; 2],
        simple: bool,
    },
    Core {
        code: &'static str,
        phase: &'static str,
        coords: ExpectedCoords,
        op: Option<&'static str>,
        raw: Option<u64>,
        mirror_raw: Option<u64>,
        original_raw: Option<u64>,
        expected: Option<u64>,
        actual: Option<u64>,
    },
    Ingress(&'static str),
}
struct Case {
    label: &'static str,
    base: Source,
    source: Source,
    provided: Option<&'static [u64]>,
    f: u64,
    u: u128,
    pattern: [u8; 32],
    plan: [[u8; 32]; 2],
    expected: Expected,
}
const CASES: &[Case] = include!("fixtures/context-sparse-llt-v1/context-llt-v-table.rs");
fn limits(r: u64, w: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: 16 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn c() -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits(16 << 20, 10_000_000)),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 16,
            reservations: 7,
            pins: 16,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap()
}
fn shape(s: &Source) -> CscShapeV1 {
    CscShapeV1 {
        rows: s.n,
        cols: s.m,
    }
}
fn pwidth(k: usize) -> (ContextSparseIndexWidthV1, u64) {
    if k == 0 {
        (ContextSparseIndexWidthV1::CompactU32, 4)
    } else {
        (ContextSparseIndexWidthV1::WideU64, 8)
    }
}
fn check_optional<T: core::fmt::Debug + PartialEq>(
    actual: Option<T>,
    expected: Option<T>,
    label: &str,
) {
    if expected.is_some() {
        assert_eq!(actual, expected, "{label}");
    }
}
fn marker(label: &str, w: u64, hash: [u8; 32], x: &[f64]) {
    let dg = hash.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let words = x
        .iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",");
    println!("FACTOR {label} {w} {dg} {words}");
}
fn check_factor_bits(actual: &[f64], want: &[u64], simple: bool, label: &str) {
    assert_eq!(actual.len(), want.len(), "{label}");
    for (i, (&a, &b)) in actual.iter().zip(want).enumerate() {
        let x = f64::from_bits(b);
        assert!(a.is_finite(), "nonfinite {label} {i}");
        if simple || x == 0. || x.abs() < f64::MIN_POSITIVE {
            assert_eq!(a.to_bits(), b, "{label} {i}");
        } else {
            assert!(
                (a - x).abs() <= 16. * f64::EPSILON * x.abs(),
                "{label} {i} {a} vs {x}"
            );
        }
    }
}
fn check_error(case: &Case, e: ContextSparseLltErrorV1) {
    match (&case.expected, e) {
        (Expected::Ingress(want), ContextSparseLltErrorV1::Ingress(got)) => {
            assert_eq!(&format!("{got:?}"), want, "{}", case.label)
        }
        (
            Expected::Core {
                code,
                phase,
                coords,
                op,
                raw,
                mirror_raw,
                original_raw,
                expected,
                actual,
            },
            ContextSparseLltErrorV1::Core(e),
        ) => {
            assert_eq!(
                e.code,
                ContextLltCoreCodeV1::Numerical(code),
                "{}",
                case.label
            );
            assert_eq!(&format!("{:?}", e.phase), phase, "{}", case.label);
            for (g, w) in [
                (e.coords.original_col, coords.original_col),
                (e.coords.original_row, coords.original_row),
                (e.coords.original_slot, coords.original_slot),
                (e.coords.mirror_slot, coords.mirror_slot),
                (e.coords.col, coords.col),
                (e.coords.row, coords.row),
                (e.coords.prior_col, coords.prior_col),
                (e.coords.prior_slot, coords.prior_slot),
                (e.coords.target_slot, coords.target_slot),
                (e.coords.word, coords.word),
            ] {
                check_optional(g, w, case.label);
            }
            check_optional(e.operation, *op, case.label);
            check_optional(e.raw_word, *raw, case.label);
            check_optional(e.mirror_raw_word, *mirror_raw, case.label);
            check_optional(e.original_raw_word, *original_raw, case.label);
            check_optional(e.expected, *expected, case.label);
            check_optional(e.actual, *actual, case.label);
            assert_eq!(
                e.work.prepaid,
                e.work.authorized + u128::from(e.work.unused)
            );
        }
        (_, e) => panic!("{} unexpected {e:?}", case.label),
    }
}
fn run(case: &Case, k: usize, force_distinct: bool) {
    let (width, w) = pwidth(k);
    let ctx = c();
    let j = ctx.open_job(limits(16 << 20, 10_000_000), &NO).unwrap();
    let (ptr, _) = j.import_u64(case.base.ptr, &NO).unwrap();
    let (rows, _) = j.import_u64(case.base.rows, &NO).unwrap();
    let bv: Vec<f64> = case.base.raw.iter().copied().map(f64::from_bits).collect();
    let (base_values, _) = j.import_f64(&bv, &NO).unwrap();
    let supplied = case.provided.map(|p| j.import_u64(p, &NO).unwrap().0);
    let order = match &supplied {
        None => ContextSparseOrderV1::Natural,
        Some(p) => ContextSparseOrderV1::Provided(p),
    };
    let view = j
        .validate_csc(shape(&case.base), &ptr, &rows, &base_values, &NO)
        .unwrap();
    let (plan, _) = j
        .analyze_sparse_symbolic(&view, order, width, Some(case.f), Some(case.u), &NO)
        .unwrap();
    let pd = plan.descriptor();
    assert_eq!(
        (pd.n, pd.m, pd.f, pd.u),
        (case.base.n, case.base.rows.len() as u64, case.f, case.u)
    );
    assert_eq!(
        (pd.pattern_digest, pd.plan_digest),
        (case.pattern, case.plan[k])
    );
    let pp = j.pin_sparse_symbolic(&plan, &NO).unwrap();
    drop(supplied);
    drop(base_values);
    let source_same = !force_distinct
        && case.base.n == case.source.n
        && case.base.m == case.source.m
        && case.base.ptr == case.source.ptr
        && case.base.rows == case.source.rows;
    let np = if source_same {
        None
    } else {
        Some(j.import_u64(case.source.ptr, &NO).unwrap().0)
    };
    let nr = if source_same {
        None
    } else {
        Some(j.import_u64(case.source.rows, &NO).unwrap().0)
    };
    let p = np.as_ref().unwrap_or(&ptr);
    let rr = nr.as_ref().unwrap_or(&rows);
    let vv: Vec<f64> = case
        .source
        .raw
        .iter()
        .copied()
        .map(f64::from_bits)
        .collect();
    let (values, _) = j.import_f64(&vv, &NO).unwrap();
    let v = j
        .validate_csc(shape(&case.source), p, rr, &values, &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let jb = j.snapshot().unwrap();
    // Entry cancellation before any authority mutation.
    match j.factor_sparse_llt(&v, &pp, &YES) {
        Err(ContextSparseLltErrorV1::Authority(e)) => {
            assert_eq!(e.role, None);
            match e.code {
                PlanAuthorityCodeV1::Ledger(x) => {
                    assert_eq!(x.code, ResourceLedgerCodeV1::Cancelled)
                }
                _ => panic!("{e:?}"),
            }
        }
        Err(e) => panic!("{e:?}"),
        Ok(_) => panic!("cancelled factor unexpectedly succeeded"),
    }
    assert_eq!(ctx.snapshot().unwrap(), before);
    assert_eq!(j.snapshot().unwrap(), jb);
    let got = j.factor_sparse_llt(&v, &pp, &NO);
    match &case.expected {
        Expected::Valid {
            scale,
            threshold,
            words,
            source_hash,
            factor_hash,
            simple,
        } => {
            let (factor, r) = got.unwrap_or_else(|e| panic!("{} {e:?}", case.label));
            let d = factor.descriptor();
            let n = case.base.n;
            let m = case.base.rows.len() as u64;
            assert_eq!(
                (d.n, d.m, d.f, d.u, d.width, d.scale_bits, d.threshold_bits),
                (n, m, case.f, case.u, width, *scale, *threshold),
                "{}",
                case.label
            );
            assert_eq!(
                (d.pattern_digest, d.plan_digest, d.source_digest),
                (case.pattern, case.plan[k], source_hash[k]),
                "{}",
                case.label
            );
            if *simple {
                assert_eq!(d.factor_digest, factor_hash[k], "{}", case.label);
            }
            assert_eq!(r.lengths, [case.f, n, n]);
            assert_eq!(r.initialized, [case.f, n, n]);
            assert_eq!(
                r.requested_bytes,
                [
                    8 * u128::from(case.f),
                    8 * u128::from(n),
                    u128::from(w) * u128::from(n)
                ]
            );
            let a = r.actual_capacity_bytes;
            for (i, req) in r.requested_bytes.into_iter().enumerate() {
                assert!(u128::from(a[i]) >= req);
            }
            assert_eq!(
                r.work.prepaid,
                r.work.authorized + u128::from(r.work.unused)
            );
            assert!(r.work.unused <= 4095);
            for (i, x) in [
                (0, u128::from(n + 1)),
                (1, u128::from(m)),
                (2, u128::from(m)),
                (3, u128::from(n)),
                (5, u128::from((m - n) / 2)),
                (6, u128::from(m)),
                (7, u128::from(case.f)),
                (8, u128::from(m)),
                (9, u128::from((m + n) / 2)),
                (10, u128::from((m + n) / 2)),
                (11, u128::from(case.f - n)),
                (12, case.u),
                (13, case.u),
                (14, case.u),
                (15, case.u),
                (16, case.u),
                (17, u128::from(case.f)),
                (18, u128::from(case.f)),
                (19, u128::from(n)),
                (20, u128::from(n)),
                (21, u128::from(n)),
                (22, u128::from(n)),
                (23, u128::from(n)),
                (24, u128::from(n)),
                (25, u128::from(case.f - n)),
                (26, u128::from(case.f - n)),
                (27, u128::from(case.f)),
                (28, u128::from(n)),
            ] {
                assert_eq!(r.completed[i], x, "{} counter {i}", case.label);
            }
            assert_eq!(&d.owner_ids[..8], &pd.owner_ids);
            assert_eq!(
                &d.owner_ids[8..11],
                &[p.owner_id(), rr.owner_id(), values.owner_id()]
            );
            assert!(!d.owner_ids[..11].contains(&d.owner_ids[11]));
            assert_eq!(&d.capacity_bytes[..8], &pd.capacity_bytes);
            assert_eq!(
                &d.capacity_bytes[8..],
                &[
                    p.capacity_bytes(),
                    rr.capacity_bytes(),
                    values.capacity_bytes(),
                    a[0]
                ]
            );
            let mut distinct = Vec::new();
            let mut bytes = 0u128;
            for (id, cap) in d.owner_ids.into_iter().zip(d.capacity_bytes) {
                if !distinct.contains(&id) {
                    distinct.push(id);
                    bytes += u128::from(cap);
                }
            }
            assert_eq!(bytes, d.distinct_backing_bytes);
            assert_eq!(distinct.len(), if source_same { 10 } else { 12 });
            let mut expected = before;
            expected.committed_bytes += a[0];
            expected.live_owners += 1;
            expected.allocator_attempts += 3;
            expected.allocator_returns += 3;
            expected.accepted_allocations += 3;
            expected.work_spent += r.work.prepaid;
            expected.peak_resident_bytes = expected
                .peak_resident_bytes
                .max(before.committed_bytes + a.iter().sum::<u64>());
            assert_eq!(ctx.snapshot().unwrap(), expected, "{}", case.label);
            let mut ej = jb;
            ej.work_spent += r.work.prepaid;
            ej.peak_resident_bytes = ej
                .peak_resident_bytes
                .max(jb.pinned_bytes + a.iter().sum::<u64>());
            assert_eq!(j.snapshot().unwrap(), ej, "{}", case.label);
            let pf = j.pin_sparse_llt(&factor, &NO).unwrap();
            assert_eq!(pf.descriptor(), d);
            assert_eq!(pf.source_ptr(), case.source.ptr);
            assert_eq!(pf.source_rows(), case.source.rows);
            assert!(
                pf.source_values()
                    .iter()
                    .map(|v| v.to_bits())
                    .eq(case.source.raw.iter().copied())
            );
            check_factor_bits(pf.factor_values(), words, *simple, case.label);
            marker(case.label, w, d.factor_digest, pf.factor_values());
            expected.live_pin_slots += 1;
            ej.distinct_pins += 1;
            ej.pinned_bytes += a[0];
            assert_eq!(ctx.snapshot().unwrap(), expected);
            assert_eq!(j.snapshot().unwrap(), ej);
            drop(pf);
            drop(pp);
            drop(plan);
            drop(values);
            drop(nr);
            drop(np);
            drop(rows);
            drop(ptr);
            drop(j);
            let end = ctx.snapshot().unwrap();
            assert_eq!(end.committed_bytes, u64::try_from(bytes).unwrap());
            assert_eq!(end.live_owners, distinct.len() as u32);
            assert_eq!(end.live_pin_slots, 0);
            let next = ctx
                .open_job(limits(u64::try_from(bytes).unwrap(), 10_000_000), &NO)
                .unwrap();
            let p = next.pin_sparse_llt(&factor, &NO).unwrap();
            assert_eq!(p.descriptor(), d);
            check_factor_bits(p.factor_values(), words, *simple, case.label);
            assert_eq!(
                next.snapshot().unwrap().pinned_bytes,
                u64::try_from(bytes).unwrap()
            );
            assert_eq!(
                next.snapshot().unwrap().distinct_pins,
                distinct.len() as u32
            );
            assert_eq!(next.snapshot().unwrap().work_spent, 0);
            drop(p);
            drop(next);
            drop(factor);
            assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
            assert_eq!(ctx.snapshot().unwrap().live_owners, 0);
        }
        _ => {
            let err = match got {
                Err(e) => e,
                Ok(_) => panic!("{} unexpected success", case.label),
            };
            check_error(case, err);
            let a = ctx.snapshot().unwrap();
            let ja = j.snapshot().unwrap();
            assert_eq!(a.committed_bytes, before.committed_bytes);
            assert_eq!(a.live_owners, before.live_owners);
            assert_eq!(a.live_pin_slots, before.live_pin_slots);
            assert_eq!(a.pending_bytes, 0);
            assert_eq!(a.live_reservations, 0);
            assert_eq!(ja.pinned_bytes, jb.pinned_bytes);
            assert_eq!(ja.distinct_pins, jb.distinct_pins);
            assert_eq!(ja.pending_bytes, 0);
            assert_eq!(ja.live_reservations, 0);
            assert_eq!(
                ja.work_spent - jb.work_spent,
                a.work_spent - before.work_spent
            );
            assert!(
                values
                    .as_slice()
                    .iter()
                    .map(|v| v.to_bits())
                    .eq(case.source.raw.iter().copied())
            );
        }
    }
}
#[test]
fn independent_context_sparse_llt_numeric_and_authority() {
    assert_eq!(CASES.len(), 34);
    for c in CASES {
        run(c, 0, false);
        run(c, 1, false);
    }
    // Repeat a genuine SPD case with equal-valued but distinct actual structure
    // owners. Hash equality alone must not deduplicate physical owners.
    let c = CASES
        .iter()
        .find(|c| c.label == "noninvolution-provided")
        .unwrap();
    run(c, 0, true);
}
