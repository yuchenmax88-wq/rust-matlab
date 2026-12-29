//! Independent context native sparse multi-RHS solve, canonical original coordinates.
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use ruat::runtime_experimental::host::native_dense_v1::NativeDenseHandleV1;
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
static YES: AtomicBool = AtomicBool::new(true);
struct Coords {
    rhs: Option<u64>,
    original_row: Option<u64>,
    permuted_row: Option<u64>,
    prior_row: Option<u64>,
    term_slot: Option<u64>,
    csc_slot: Option<u64>,
}
enum Expected {
    Success(&'static [u64]),
    Error {
        code: &'static str,
        phase: &'static str,
        op: &'static str,
        coords: Coords,
        raw: Option<u64>,
        original_raw: Option<u64>,
    },
}
struct Case {
    label: &'static str,
    group: &'static str,
    n: u64,
    ptr: &'static [u64],
    rows: &'static [u64],
    raw: &'static [u64],
    provided: Option<&'static [u64]>,
    f: u64,
    u: u128,
    scale: u64,
    factor: &'static [u64],
    shape: [u64; 2],
    rhs: &'static [u64],
    progress: [u128; 9],
    expected: Expected,
}
const CASES: &[Case] = include!("fixtures/context-sparse-llt-solve-v1/small-table.rs");
fn l(r: u64, w: u128, workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: 16 << 20,
        disk_bytes: 0,
        workers,
    }
}
fn c(workers: u32) -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l(16 << 20, 10_000_000, workers)),
        LedgerSlotsV1 {
            jobs: workers,
            owners: 16,
            reservations: 7,
            pins: 32,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap()
}
fn f64s(xs: &[u64]) -> Vec<f64> {
    xs.iter().copied().map(f64::from_bits).collect()
}
fn pw(k: usize) -> ContextSparseIndexWidthV1 {
    if k == 0 {
        ContextSparseIndexWidthV1::CompactU32
    } else {
        ContextSparseIndexWidthV1::WideU64
    }
}
fn prep(
    j: &JobBudgetV1,
    base: &Case,
    width: ContextSparseIndexWidthV1,
) -> TrackedContextSparseLltFactorV1 {
    let (ptr, _) = j.import_u64(base.ptr, &NO).unwrap();
    let (rows, _) = j.import_u64(base.rows, &NO).unwrap();
    let (vals, _) = j.import_f64(&f64s(base.raw), &NO).unwrap();
    let perm = base.provided.map(|p| j.import_u64(p, &NO).unwrap().0);
    let order = match &perm {
        None => ContextSparseOrderV1::Natural,
        Some(p) => ContextSparseOrderV1::Provided(p),
    };
    let v = j
        .validate_csc(
            CscShapeV1 {
                rows: base.n,
                cols: base.n,
            },
            &ptr,
            &rows,
            &vals,
            &NO,
        )
        .unwrap();
    let (plan, _) = j
        .analyze_sparse_symbolic(&v, order, width, Some(base.f), Some(base.u), &NO)
        .unwrap();
    let pp = j.pin_sparse_symbolic(&plan, &NO).unwrap();
    let (f, _) = j.factor_sparse_llt(&v, &pp, &NO).unwrap();
    let d = f.descriptor();
    assert_eq!(
        (d.n, d.f, d.u, d.scale_bits, d.width),
        (base.n, base.f, base.u, base.scale, width)
    );
    f
}
fn progress(p: ContextSolveProgressV1) -> [u128; 9] {
    [
        u128::from(p.normalization_attempts),
        u128::from(p.normalized),
        p.forward_setups,
        p.forward_terms,
        p.forward_rows,
        p.backward_setups,
        p.backward_terms,
        p.backward_rows,
        u128::from(p.columns),
    ]
}
fn check_opt(a: Option<u64>, b: Option<u64>, label: &str) {
    if b.is_some() {
        assert_eq!(a, b, "{label}");
    }
}
fn check_words(a: &[f64], b: &[u64], label: &str) {
    assert_eq!(a.len(), b.len(), "{label}");
    for (i, (&x, &y)) in a.iter().zip(b).enumerate() {
        let z = f64::from_bits(y);
        assert!(x.is_finite(), "{label}");
        if z == 0. || z.abs() < f64::MIN_POSITIVE {
            assert_eq!(x.to_bits(), y, "{label} lane {i}");
        } else {
            assert!(
                (x - z).abs() <= 16. * f64::EPSILON * z.abs(),
                "{label} lane {i} {x} vs {z}"
            );
        }
    }
}
fn marker(c: &Case, k: usize, a: &[f64]) {
    let s = a
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",");
    // One framed print; a leading newline separates libtest progress.
    println!("\nSOLUTION {} {} {s}", c.label, k);
}
fn check_entry_cancel(
    j: &JobBudgetV1,
    p: &PinnedContextSparseLltFactorV1<'_>,
    rhs: &PinnedF64V1<'_>,
    shape: [u64; 2],
) {
    match j.solve_sparse_llt(p, rhs, shape, &YES) {
        Err(ContextSparseLltSolveErrorV1::Ingress {
            operand,
            code: ContextSolveIngressV1::Ledger(e),
            need,
            cap,
        }) => {
            assert_eq!(operand, ContextSolveOperandV1::Factor);
            assert_eq!(e.code, ResourceLedgerCodeV1::Cancelled);
            assert_eq!((need, cap), (None, None));
        }
        Err(e) => panic!("{e:?}"),
        Ok(_) => panic!("entry cancellation succeeded"),
    }
}
fn run_rhs(
    ctx: &ResourceContextV1,
    j: &JobBudgetV1,
    p: &PinnedContextSparseLltFactorV1<'_>,
    case: &Case,
    k: usize,
) {
    let (rhs, _) = j.import_f64(&f64s(case.rhs), &NO).unwrap();
    let before = ctx.snapshot().unwrap();
    let jb = j.snapshot().unwrap();
    let fd = p.descriptor();
    check_entry_cancel(j, p, &rhs, case.shape);
    assert_eq!(ctx.snapshot().unwrap(), before);
    assert_eq!(j.snapshot().unwrap(), jb);
    let got = j.solve_sparse_llt(p, &rhs, case.shape, &NO);
    match &case.expected {
        Expected::Success(want) => {
            let (out, r) = got.unwrap_or_else(|e| panic!("{} {e:?}", case.label));
            let n = case.n;
            let cols = case.shape[1];
            let count = n * cols;
            let w = u128::from(5 * n + 2 * (case.f - n)) * u128::from(cols);
            assert_eq!(
                (
                    r.shape,
                    r.requested_elements,
                    r.initialized_elements,
                    r.requested_bytes
                ),
                (case.shape, count, count, 8 * count)
            );
            assert_eq!(r.owner, out.owner_id());
            assert_eq!(r.actual_capacity_bytes, out.capacity_bytes());
            assert_eq!(r.actual_capacity_elements * 8, r.actual_capacity_bytes);
            assert!(r.actual_capacity_bytes >= 8 * count);
            assert_eq!(r.factor_backing_bytes, fd.distinct_backing_bytes);
            assert_eq!(r.rhs_backing_bytes, rhs.capacity_bytes());
            assert_eq!(
                r.distinct_input_bytes,
                fd.distinct_backing_bytes + u128::from(rhs.capacity_bytes())
            );
            assert_eq!(r.work.authorized, w);
            assert_eq!(
                r.work.prepaid,
                r.work.authorized + u128::from(r.work.unused)
            );
            assert!(r.work.unused <= 4095);
            assert_eq!(progress(r.progress), case.progress, "{}", case.label);
            check_words(out.as_slice(), want, case.label);
            marker(case, k, out.as_slice());
            let mut expected = before;
            expected.committed_bytes += r.actual_capacity_bytes;
            expected.peak_resident_bytes =
                expected.peak_resident_bytes.max(expected.committed_bytes);
            expected.live_owners += 1;
            expected.live_pin_slots += 1;
            expected.allocator_attempts += 1;
            expected.allocator_returns += 1;
            expected.accepted_allocations += 1;
            expected.work_spent += r.work.prepaid;
            assert_eq!(ctx.snapshot().unwrap(), expected, "{}", case.label);
            let mut ej = jb;
            ej.pinned_bytes += r.actual_capacity_bytes;
            ej.peak_resident_bytes = ej.peak_resident_bytes.max(ej.pinned_bytes);
            ej.distinct_pins += 1;
            ej.work_spent += r.work.prepaid;
            assert_eq!(j.snapshot().unwrap(), ej);
            drop(out);
            expected.committed_bytes -= r.actual_capacity_bytes;
            expected.live_owners -= 1;
            expected.live_pin_slots -= 1;
            assert_eq!(ctx.snapshot().unwrap(), expected);
        }
        Expected::Error {
            code,
            phase,
            op,
            coords,
            raw,
            original_raw,
        } => {
            let e = match got {
                Err(ContextSparseLltSolveErrorV1::Core(e)) => e,
                Err(e) => panic!("{} {e:?}", case.label),
                Ok(_) => panic!("{} unexpected success", case.label),
            };
            assert_eq!(
                e.code,
                ContextSolveCoreCodeV1::Numerical(code),
                "{}",
                case.label
            );
            assert_eq!(&format!("{:?}", e.phase), phase, "{}", case.label);
            assert_eq!(e.operation, Some(*op));
            for (a, b) in [
                (e.coords.rhs, coords.rhs),
                (e.coords.original_row, coords.original_row),
                (e.coords.permuted_row, coords.permuted_row),
                (e.coords.prior_row, coords.prior_row),
                (e.coords.term_slot, coords.term_slot),
                (e.coords.csc_slot, coords.csc_slot),
                (e.raw_word, *raw),
                (e.original_raw_word, *original_raw),
            ] {
                check_opt(a, b, case.label);
            }
            // Native canonical RHS has no separate affine physical coordinate.
            assert_eq!(e.coords.physical_word, None);
            assert_eq!(progress(e.progress), case.progress, "{}", case.label);
            assert_eq!(
                e.work.prepaid,
                e.work.authorized + u128::from(e.work.unused)
            );
            assert!(e.output_actual_capacity_bytes >= 8 * case.shape[0] * case.shape[1]);
            let after = ctx.snapshot().unwrap();
            assert_eq!(after.committed_bytes, before.committed_bytes);
            assert_eq!(after.live_owners, before.live_owners);
            assert_eq!(after.live_pin_slots, before.live_pin_slots);
            assert_eq!(after.pending_bytes, 0);
            assert_eq!(after.live_reservations, 0);
            assert_eq!(after.payload_spent, before.payload_spent);
            assert_eq!(after.work_spent - before.work_spent, e.work.prepaid);
            assert_eq!(after.allocator_attempts - before.allocator_attempts, 1);
            assert_eq!(after.accepted_allocations - before.accepted_allocations, 1);
        }
    }
    assert_eq!(p.descriptor(), fd);
    check_words(p.factor_values(), case.factor, case.label);
    assert!(
        rhs.as_slice()
            .iter()
            .map(|x| x.to_bits())
            .eq(case.rhs.iter().copied())
    );
}
#[test]
fn independent_context_native_multirhs() {
    assert_eq!(CASES.len(), 24);
    for k in 0..2 {
        for (i, base) in CASES.iter().enumerate() {
            if CASES[..i].iter().any(|c| c.group == base.group) {
                continue;
            }
            let ctx = c(1);
            let j = ctx.open_job(l(16 << 20, 10_000_000, 1), &NO).unwrap();
            let factor = prep(&j, base, pw(k));
            let p = j.pin_sparse_llt(&factor, &NO).unwrap();
            for case in CASES.iter().filter(|c| c.group == base.group) {
                assert_eq!(
                    (case.raw, case.ptr, case.rows, case.provided),
                    (base.raw, base.ptr, base.rows, base.provided)
                );
                run_rhs(&ctx, &j, &p, case, k);
            }
            drop(p);
            drop(factor);
            drop(j);
            assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
            assert_eq!(ctx.snapshot().unwrap().live_owners, 0);
        }
    }
}
fn ingress<T>(
    r: Result<T, ContextSparseLltSolveErrorV1>,
    op: ContextSolveOperandV1,
    code: ContextSolveIngressV1,
    need: Option<u128>,
    cap: Option<u128>,
) {
    match r {
        Err(ContextSparseLltSolveErrorV1::Ingress {
            operand,
            code: c,
            need: n,
            cap: p,
        }) => assert_eq!((operand, c, n, p), (op, code, need, cap)),
        Err(e) => panic!("{e:?}"),
        Ok(_) => panic!("unexpected ingress success"),
    }
}
#[test]
fn independent_context_native_shape_caps_and_host_bridge() {
    let base = CASES.iter().find(|c| c.label == "single-one").unwrap();
    for k in 0..2 {
        let ctx = c(2);
        let j = ctx.open_job(l(16 << 20, 10_000_000, 1), &NO).unwrap();
        let factor = prep(&j, base, pw(k));
        let p = j.pin_sparse_llt(&factor, &NO).unwrap();
        let (rhs, _) = j.import_f64(&[2., -3.], &NO).unwrap();
        let before = ctx.snapshot().unwrap();
        let jb = j.snapshot().unwrap();
        for (shape, code, need, cap) in [
            ([2, 1], ContextSolveIngressV1::Shape, 1, 2),
            ([1, 0], ContextSolveIngressV1::Shape, 1, 0),
            ([1, 1], ContextSolveIngressV1::Length, 1, 2),
        ] {
            ingress(
                j.solve_sparse_llt(&p, &rhs, shape, &NO),
                ContextSolveOperandV1::Rhs,
                code,
                Some(need),
                Some(cap),
            );
        }
        assert_eq!(ctx.snapshot().unwrap(), before);
        assert_eq!(j.snapshot().unwrap(), jb);
        let j2 = ctx.open_job(l(16 << 20, 10_000_000, 1), &NO).unwrap();
        let (r2, _) = j2.import_f64(&[1.], &NO).unwrap();
        let b = ctx.snapshot().unwrap();
        ingress(
            j.solve_sparse_llt(&p, &r2, [1, 1], &NO),
            ContextSolveOperandV1::Rhs,
            ContextSolveIngressV1::WrongJob,
            None,
            None,
        );
        ingress(
            j2.solve_sparse_llt(&p, &r2, [1, 1], &NO),
            ContextSolveOperandV1::Factor,
            ContextSolveIngressV1::WrongJob,
            None,
            None,
        );
        assert_eq!(ctx.snapshot().unwrap(), b);
        drop(r2);
        drop(j2);
        let fctx = c(1);
        let fj = fctx.open_job(l(16 << 20, 10_000_000, 1), &NO).unwrap();
        let (fr, _) = fj.import_f64(&[1.], &NO).unwrap();
        let b = fctx.snapshot().unwrap();
        ingress(
            j.solve_sparse_llt(&p, &fr, [1, 1], &NO),
            ContextSolveOperandV1::Rhs,
            ContextSolveIngressV1::ForeignContext,
            None,
            None,
        );
        ingress(
            fj.solve_sparse_llt(&p, &fr, [1, 1], &NO),
            ContextSolveOperandV1::Factor,
            ContextSolveIngressV1::ForeignContext,
            None,
            None,
        );
        assert_eq!(fctx.snapshot().unwrap(), b);
        drop(fr);
        drop(fj);
        let tracked = rhs.share();
        let df = factor.descriptor();
        let ic = u64::try_from(df.distinct_backing_bytes).unwrap() + rhs.capacity_bytes();
        let native = NativeDenseHandleV1::from_pinned([1, 2], &rhs).unwrap();
        let np = native.pin(&j, &NO).unwrap();
        let (out, r) = np.solve_sparse_llt(&j, &p, &NO).unwrap();
        assert_eq!(out.descriptor().shape, [1, 2]);
        assert_eq!(r.work.authorized, 10);
        let op = out.pin(&j, &NO).unwrap();
        assert_eq!(op.as_f64(), [2., -3.]);
        drop(op);
        drop(out);
        drop(np);
        drop(native);
        drop(rhs);
        drop(p);
        drop(j);
        for (resident, work, kind) in [
            (ic + 15, 10, ResourceLedgerCodeV1::ResidentLimit),
            (ic + 16, 9, ResourceLedgerCodeV1::WorkLimit),
        ] {
            let j = ctx.open_job(l(resident, work, 1), &NO).unwrap();
            let p = j.pin_sparse_llt(&factor, &NO).unwrap();
            let rhs = j.pin_f64(&tracked, &NO).unwrap();
            let b = ctx.snapshot().unwrap();
            let jb = j.snapshot().unwrap();
            match j.solve_sparse_llt(&p, &rhs, [1, 2], &NO) {
                Err(ContextSparseLltSolveErrorV1::Native {
                    ledger,
                    requested_bytes,
                    actual_capacity_bytes,
                    work,
                }) => {
                    assert_eq!(ledger.code, kind);
                    assert_eq!(requested_bytes, 16);
                    assert_eq!(actual_capacity_bytes, None);
                    assert_eq!(work, None);
                }
                Err(e) => panic!("{e:?}"),
                Ok(_) => panic!("one-short successful"),
            }
            assert_eq!(ctx.snapshot().unwrap(), b);
            assert_eq!(j.snapshot().unwrap(), jb);
        }
        let j = ctx.open_job(l(ic + 16, 10, 1), &NO).unwrap();
        let p = j.pin_sparse_llt(&factor, &NO).unwrap();
        let rhs = j.pin_f64(&tracked, &NO).unwrap();
        let (out, r) = j.solve_sparse_llt(&p, &rhs, [1, 2], &NO).unwrap();
        assert_eq!(out.as_slice(), [2., -3.]);
        assert_eq!(r.work.authorized, 10);
        assert_eq!(r.work.prepaid, 10);
        assert_eq!(r.work.unused, 0);
    }
}

#[test]
fn independent_context_native_rhs_real_source_alias_and_wide_shape() {
    let ctx = c(1);
    let j = ctx.open_job(l(16 << 20, 10_000_000, 1), &NO).unwrap();
    let (ptr, _) = j.import_u64(&[0, 1, 2], &NO).unwrap();
    let (rows, _) = j.import_u64(&[0, 1], &NO).unwrap();
    let (values, _) = j.import_f64(&[2., 2.], &NO).unwrap();
    let v = j
        .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &ptr, &rows, &values, &NO)
        .unwrap();
    let (plan, _) = j
        .analyze_sparse_symbolic(
            &v,
            ContextSparseOrderV1::Natural,
            ContextSparseIndexWidthV1::CompactU32,
            Some(2),
            Some(0),
            &NO,
        )
        .unwrap();
    let pp = j.pin_sparse_symbolic(&plan, &NO).unwrap();
    let (f, _) = j.factor_sparse_llt(&v, &pp, &NO).unwrap();
    let p = j.pin_sparse_llt(&f, &NO).unwrap();
    let before = ctx.snapshot().unwrap();
    ingress(
        j.solve_sparse_llt(&p, &values, [2, u64::MAX], &NO),
        ContextSolveOperandV1::Rhs,
        ContextSolveIngressV1::Representation,
        Some(2 * u128::from(u64::MAX)),
        Some(u128::from(u64::MAX)),
    );
    assert_eq!(ctx.snapshot().unwrap(), before);
    let (out, r) = j.solve_sparse_llt(&p, &values, [2, 1], &NO).unwrap();
    assert_eq!(out.as_slice(), [1., 1.]);
    assert_eq!(
        r.distinct_input_bytes,
        p.descriptor().distinct_backing_bytes
    );
    assert_eq!(r.rhs_backing_bytes, values.capacity_bytes());
    assert_eq!(
        r.factor_backing_bytes,
        p.descriptor().distinct_backing_bytes
    );
    assert_eq!(r.work.authorized, 10);
    assert_eq!(values.as_slice(), [2., 2.]);
}
