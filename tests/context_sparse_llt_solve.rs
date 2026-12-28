#![cfg(all(
    feature = "runtime-scalable-value-experimental",
    feature = "runtime-sparse-llt-solve-experimental"
))]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use ruat::runtime_experimental::host::native_dense_v1::NativeDenseHandleV1;
use std::sync::atomic::{AtomicBool, Ordering};
fn limits(resident: u64, work: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: resident,
        work_credits: work,
        payload_bytes: 1_000_000,
        disk_bytes: 0,
        workers: 1,
    }
}
fn context(c: &AtomicBool) -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(ResourceLimitsV1 {
            workers: 4,
            ..limits(1_000_000, 1_000_000)
        }),
        LedgerSlotsV1 {
            jobs: 4,
            owners: 40,
            reservations: 16,
            pins: 40,
            metadata_bytes: 1_000_000,
        },
        c,
    )
    .unwrap()
}
fn factor(
    job: &JobBudgetV1,
    c: &AtomicBool,
    ptr: &[u64],
    rows: &[u64],
    values: &[f64],
    order: Option<&[u64]>,
    width: ContextSparseIndexWidthV1,
) -> TrackedContextSparseLltFactorV1 {
    let n = ptr.len() as u64 - 1;
    let (p, _) = job.import_u64(ptr, c).unwrap();
    let (r, _) = job.import_u64(rows, c).unwrap();
    let (v, _) = job.import_f64(values, c).unwrap();
    let view = job
        .validate_csc(CscShapeV1 { rows: n, cols: n }, &p, &r, &v, c)
        .unwrap();
    let provided = order.map(|x| job.import_u64(x, c).unwrap().0);
    let ord = provided.as_ref().map_or(
        ContextSparseOrderV1::Natural,
        ContextSparseOrderV1::Provided,
    );
    let (plan, _) = job
        .analyze_sparse_symbolic(&view, ord, width, None, None, c)
        .unwrap();
    let pinned = job.pin_sparse_symbolic(&plan, c).unwrap();
    job.factor_sparse_llt(&view, &pinned, c).unwrap().0
}
#[test]
fn actual_both_widths_permuted_cycle_multiple_rhs_native_dense() {
    let c = AtomicBool::new(false);
    for width in [
        ContextSparseIndexWidthV1::CompactU32,
        ContextSparseIndexWidthV1::WideU64,
    ] {
        let ctx = context(&c);
        let f = {
            let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
            factor(
                &j,
                &c,
                &[0, 3, 6, 9, 12],
                &[0, 1, 3, 0, 1, 2, 1, 2, 3, 0, 2, 3],
                &[4., -1., -1., -1., 4., -1., -1., 4., -1., -1., -1., 4.],
                Some(&[2, 0, 3, 1]),
                width,
            )
        };
        let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
        let fp = j.pin_sparse_llt(&f, &c).unwrap();
        let d = fp.descriptor();
        assert_eq!(d.f, 9);
        let fv = fp.factor_values().to_vec();
        let orig = fp.source_values().to_vec();
        // A is the 4-cycle SPD 4I-adjacency. Independently constructed b=A*x
        // for two exact integer columns, not a reference from the solver.
        let x = [1., 2., 3., 4., -1., 0., 2., -3.];
        let mut b = [0.; 8];
        for r in 0..2 {
            for i in 0..4 {
                b[r * 4 + i] = 4. * x[r * 4 + i] - x[r * 4 + (i + 1) % 4] - x[r * 4 + (i + 3) % 4];
            }
        }
        let (rhs, _) = j.import_f64(&b, &c).unwrap();
        let h = NativeDenseHandleV1::from_pinned([4, 2], &rhs).unwrap();
        let pin = h.pin(&j, &c).unwrap();
        let before = ctx.snapshot().unwrap();
        let (old, rec) = pin.solve_sparse_llt(&j, &fp, &c).unwrap();
        let out = old.pin(&j, &c).unwrap();
        for (a, z) in out.as_f64().iter().zip(x) {
            assert!((a - z).abs() < 1e-12, "{a} vs {z}");
        }
        assert_eq!(out.descriptor().shape, [4, 2]);
        assert_eq!(rec.work.authorized, 60);
        assert_eq!(rec.progress.normalized, 8);
        assert_eq!(rec.progress.forward_rows, 8);
        assert_eq!(rec.progress.backward_rows, 8);
        assert_eq!(rec.progress.forward_terms, 10);
        assert_eq!(rec.progress.backward_terms, 10);
        assert_eq!(rec.progress.columns, 2);
        assert_eq!(rec.work.barriers, 2);
        assert_eq!(rec.actual_capacity_bytes, 64);
        assert_eq!(
            ctx.snapshot().unwrap().committed_bytes,
            before.committed_bytes + 64
        );
        assert_eq!(
            ctx.snapshot().unwrap().accepted_allocations,
            before.accepted_allocations + 1
        );
        assert_eq!(fp.factor_values(), fv);
        assert_eq!(fp.source_values(), orig);
        assert_eq!(rhs.as_slice(), b);
        println!(
            "width={width:?} F={} n=4 p=2 authorized={} paid={} distinct_input={} output_cap={} metadata_roles={:?}",
            d.f,
            rec.work.authorized,
            rec.work.prepaid,
            rec.distinct_input_bytes,
            rec.actual_capacity_bytes,
            CONTEXT_SOLVE_METADATA_ROLES_V2
        );
    }
}
#[test]
fn shape_foreign_wrong_job_cap_cancel_and_true_arithmetic_failures() {
    let c = AtomicBool::new(false);
    let ctx = context(&c);
    let f = {
        let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
        factor(
            &j,
            &c,
            &[0, 1, 2],
            &[0, 1],
            &[1., 2_f64.powi(-20)],
            None,
            ContextSparseIndexWidthV1::CompactU32,
        )
    };
    let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    let fp = j.pin_sparse_llt(&f, &c).unwrap();
    let (rhs, _) = j.import_f64(&[0., f64::MAX], &c).unwrap();
    assert!(matches!(
        j.solve_sparse_llt(&fp, &rhs, [1, 2], &c),
        Err(ContextSparseLltSolveErrorV1::Ingress {
            operand: ContextSolveOperandV1::Rhs,
            code: ContextSolveIngressV1::Shape,
            ..
        })
    ));
    let j2 = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    assert!(matches!(
        j2.solve_sparse_llt(&fp, &rhs, [2, 1], &c),
        Err(ContextSparseLltSolveErrorV1::Ingress {
            operand: ContextSolveOperandV1::Factor,
            code: ContextSolveIngressV1::WrongJob,
            ..
        })
    ));
    c.store(true, Ordering::Release);
    let before = ctx.snapshot().unwrap();
    assert!(
        matches!(j.solve_sparse_llt(&fp,&rhs,[2,1],&c),Err(ContextSparseLltSolveErrorV1::Ingress{operand:ContextSolveOperandV1::Factor,code:ContextSolveIngressV1::Ledger(e),..}) if e.code==ResourceLedgerCodeV1::Cancelled)
    );
    assert_eq!(ctx.snapshot().unwrap(), before);
    c.store(false, Ordering::Release);
    let before = ctx.snapshot().unwrap();
    let e = j
        .solve_sparse_llt(&fp, &rhs, [2, 1], &c)
        .err()
        .expect("overflow");
    match e {
        ContextSparseLltSolveErrorV1::Core(x) => {
            assert_eq!(x.operation, Some("forward_divide"));
            assert_eq!(x.raw_word, Some(f64::INFINITY.to_bits()));
            assert_eq!(x.coords.original_row, Some(1));
            assert_eq!(x.output_actual_capacity_bytes, 16);
        }
        _ => panic!("unexpected {e:?}"),
    };
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        before.committed_bytes
    );
    assert_eq!(ctx.snapshot().unwrap().pending_bytes, 0);
    // A valid pinned factor/RHS in a fresh exact-small-work job, no hidden debit on failed reserve.
    let j3 = ctx.open_job(limits(1_000_000, 9), &c).unwrap();
    let fp3 = j3.pin_sparse_llt(&f, &c).unwrap();
    let b3 = j3.pin_f64(&rhs.share(), &c).unwrap();
    let before = ctx.snapshot().unwrap();
    let e = j3
        .solve_sparse_llt(&fp3, &b3, [2, 1], &c)
        .err()
        .expect("work cap");
    assert!(
        matches!(e,ContextSparseLltSolveErrorV1::Native{ledger,..} if ledger.code==ResourceLedgerCodeV1::WorkLimit && ledger.need==Some(10) && ledger.cap==Some(9))
    );
    assert_eq!(ctx.snapshot().unwrap(), before);
    let factor_bytes = fp.descriptor().distinct_backing_bytes as u64;
    let j4 = ctx
        .open_job(limits(factor_bytes + 31, 1_000_000), &c)
        .unwrap();
    let fp4 = j4.pin_sparse_llt(&f, &c).unwrap();
    let b4 = j4.pin_f64(&rhs.share(), &c).unwrap();
    let before = ctx.snapshot().unwrap();
    let e = j4
        .solve_sparse_llt(&fp4, &b4, [2, 1], &c)
        .err()
        .expect("resident cap");
    assert!(
        matches!(e,ContextSparseLltSolveErrorV1::Native{ledger,..} if ledger.code==ResourceLedgerCodeV1::ResidentLimit && ledger.need==Some(u128::from(factor_bytes+32)) && ledger.cap==Some(u128::from(factor_bytes+31)))
    );
    assert_eq!(ctx.snapshot().unwrap(), before);
}
#[test]
fn actual_normalization_erasure_and_nonfinite_before_row_store() {
    let c = AtomicBool::new(false);
    for (scale, b, op, raw) in [
        (
            2_f64.powi(500),
            f64::from_bits(1),
            "rhs_normalization_erasure",
            0,
        ),
        (
            2_f64.powi(-500),
            f64::MAX,
            "rhs_normalization_nonfinite",
            f64::INFINITY.to_bits(),
        ),
    ] {
        let ctx = context(&c);
        let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
        let f = factor(
            &j,
            &c,
            &[0, 1],
            &[0],
            &[scale],
            None,
            ContextSparseIndexWidthV1::WideU64,
        );
        let fp = j.pin_sparse_llt(&f, &c).unwrap();
        let (rhs, _) = j.import_f64(&[b], &c).unwrap();
        let before = ctx.snapshot().unwrap();
        let e = j
            .solve_sparse_llt(&fp, &rhs, [1, 1], &c)
            .err()
            .expect("normalization guard");
        match e {
            ContextSparseLltSolveErrorV1::Core(x) => {
                assert_eq!(x.operation, Some(op));
                assert_eq!(x.raw_word, Some(raw));
                assert_eq!(x.original_raw_word, Some(b.to_bits()));
                assert_eq!(x.progress.normalized, 0);
                assert_eq!(x.progress.normalization_attempts, 1);
                assert_eq!(x.work.authorized, 1);
                assert_eq!(x.output_actual_capacity_bytes, 8);
            }
            _ => panic!("unexpected {e:?}"),
        };
        assert_eq!(
            ctx.snapshot().unwrap().committed_bytes,
            before.committed_bytes
        );
        assert_eq!(ctx.snapshot().unwrap().pending_bytes, 0);
    }
}

#[test]
fn rhs_alias_of_retained_original_owner_charged_once() {
    let c = AtomicBool::new(false);
    let ctx = context(&c);
    let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    let (ptr, _) = j.import_u64(&[0, 1, 2], &c).unwrap();
    let (rows, _) = j.import_u64(&[0, 1], &c).unwrap();
    let (values, _) = j.import_f64(&[2., 3.], &c).unwrap();
    let view = j
        .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &ptr, &rows, &values, &c)
        .unwrap();
    let (plan, _) = j
        .analyze_sparse_symbolic(
            &view,
            ContextSparseOrderV1::Natural,
            ContextSparseIndexWidthV1::CompactU32,
            None,
            None,
            &c,
        )
        .unwrap();
    let pp = j.pin_sparse_symbolic(&plan, &c).unwrap();
    let (f, _) = j.factor_sparse_llt(&view, &pp, &c).unwrap();
    let fp = j.pin_sparse_llt(&f, &c).unwrap();
    let before = ctx.snapshot().unwrap();
    let (out, receipt) = j.solve_sparse_llt(&fp, &values, [2, 1], &c).unwrap();
    assert_eq!(
        receipt.distinct_input_bytes,
        fp.descriptor().distinct_backing_bytes
    );
    assert_eq!(receipt.rhs_backing_bytes, values.capacity_bytes());
    assert_eq!(receipt.work.authorized, 10);
    assert!(out.as_slice().iter().all(|&x| (x - 1.).abs() < 1e-15));
    assert_eq!(values.as_slice(), [2., 3.]);
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        before.committed_bytes + 16
    );
}
