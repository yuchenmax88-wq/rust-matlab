use super::super::shared_kernel as kernel;
use super::*;
use crate::resource_context_v1::ledger_v1::{
    LedgerSlotsV1, ResourceContextV1, create_resource_context_v1,
};
use crate::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};

fn limits(work: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 128 * 1024 * 1024,
        work_credits: work,
        payload_bytes: 128 * 1024 * 1024,
        disk_bytes: 0,
        workers: 1,
    }
}
fn ctx(cancel: &AtomicBool) -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits(200_000_000)),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 8,
            reservations: 8,
            pins: 8,
            metadata_bytes: 1_000_000,
        },
        cancel,
    )
    .unwrap()
}

// Integration seam only: the source is genuinely validated native CSC and all
// shared-core actions use the real prepaid ledger. Test-local Vecs are NOT a
// context-managed symbolic plan; S1b/S1c supply final ownership in a later E.
type TraversalArrays<W> = (Vec<W>, Vec<W>, Vec<W>, Vec<W>, Vec<W>, Vec<[W; 2]>);
#[allow(clippy::result_large_err)] // fixed allocation-free diagnostic
fn execute<W: IndexWord>(
    c: &mut ContextPrepayMeterV1<'_, '_, W>,
    input: kernel::Structure<'_>,
    n: usize,
    order: kernel::Order<'_>,
) -> Result<TraversalArrays<W>, ContextMeterErrorV1> {
    kernel::symmetry(input, n, c)?;
    let (mut p, mut q, mut parent, mut ancestor) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    c.begin(Ph::Permutation)?;
    kernel::permutation(order, n, &mut p, &mut q, c)?;
    c.begin(Ph::Tree)?;
    kernel::tree(input, &p, &q, &mut parent, &mut ancestor, c)?;
    drop(ancestor);
    let (mut mark, mut count) = (Vec::new(), Vec::new());
    c.begin(Ph::Count)?;
    let u = kernel::count(input, &p, &q, &parent, &mut mark, &mut count, c)?;
    let r = c.receipt();
    assert_eq!(r.updates, u);
    let f = r.fill as usize;
    let (mut lp, mut lr) = (Vec::new(), Vec::new());
    c.begin(Ph::Emit)?;
    kernel::emit_prefix_diag(n, f, &mut lp, &mut lr, &mut mark, &mut count, c)?;
    kernel::emit_reach_finish(
        input, &p, &q, &parent, &mut mark, &mut count, &lp, &mut lr, c,
    )?;
    drop(parent);
    drop(mark);
    kernel::l_verify(&lp, &lr, n, c)?;
    let (mut ip, mut pairs) = (Vec::new(), Vec::new());
    c.begin(Ph::Incidence)?;
    kernel::incidence_count(&lp, &lr, &mut count, c)?;
    kernel::incidence_prefix(&mut ip, &count, f - n, c)?;
    kernel::incidence_emit_verify(&lp, &lr, &ip, &mut pairs, &mut count, f - n, c)?;
    Ok((p, q, lp, lr, ip, pairs))
}

#[test]
fn actual_shared_core_non_diagonal_and_limit_first_refusal() {
    let cancel = AtomicBool::new(false);
    let context = ctx(&cancel);
    let j = context.open_job(limits(200_000_000), &cancel).unwrap();
    // 3x3 full canonical tridiagonal; actual structural source authority.
    let (ptr, _) = j.import_u64(&[0, 2, 5, 7], &cancel).unwrap();
    let (rows, _) = j.import_u64(&[0, 1, 0, 1, 2, 1, 2], &cancel).unwrap();
    let (values, _) = j
        .import_f64(&[4.0, -1.0, -1.0, 4.0, -1.0, -1.0, 4.0], &cancel)
        .unwrap();
    let view = j
        .validate_csc(
            crate::resource_context_v1::ledger_v1::CscShapeV1 { rows: 3, cols: 3 },
            &ptr,
            &rows,
            &values,
            &cancel,
        )
        .unwrap();
    let input = kernel::Structure {
        ptr: view.col_ptr(),
        rows: view.row_idx(),
    };
    let before = j.snapshot().unwrap().work_spent;
    let mut c = ContextPrepayMeterV1::<u32>::new(&j, &cancel, 3, 100, None).unwrap();
    let (p, q, lp, lr, ip, pairs) = execute(&mut c, input, 3, kernel::Order::Natural).unwrap();
    assert_eq!(p, [0, 1, 2]);
    assert_eq!(q, [0, 1, 2]);
    assert_eq!(lp, [0, 2, 4, 5]);
    assert_eq!(lr, [0, 1, 1, 2, 2]);
    assert_eq!(ip, [0, 0, 1, 2]);
    assert_eq!(pairs, [[0, 1], [1, 3]]);
    let r = c.seal().unwrap();
    assert_eq!(r.fill, 5);
    assert_eq!(r.updates, 2);
    assert_eq!(r.work.authorized, 160);
    assert_eq!(r.work.actions, 160);
    assert_eq!(r.work.refills, 1);
    assert_eq!(j.snapshot().unwrap().work_spent - before, r.work.prepaid);
    let mut wide = ContextPrepayMeterV1::<u64>::new(&j, &cancel, 3, 100, None).unwrap();
    let (_, _, lp, lr, _, _) = execute(&mut wide, input, 3, kernel::Order::Natural).unwrap();
    assert_eq!(lp, [0, 2, 4, 5]);
    assert_eq!(lr, [0, 1, 1, 2, 2]);
    assert_eq!(wide.seal().unwrap().work.authorized, 160);
    let mut limited = ContextPrepayMeterV1::<u32>::new(&j, &cancel, 3, 4, None).unwrap();
    let err = execute(&mut limited, input, 3, kernel::Order::Natural).unwrap_err();
    assert_eq!(err.code, ContextMeterCodeV1::FillLimit);
    assert_eq!(err.fill, 4);
    assert_eq!(err.updates, 1);
    assert_eq!(err.need, Some(5));
    assert_eq!(err.cap, Some(4));
    assert_eq!(err.group, Some(G::ReachCountUnique));
    let mut limited = ContextPrepayMeterV1::<u32>::new(&j, &cancel, 3, 100, Some(1)).unwrap();
    let err = execute(&mut limited, input, 3, kernel::Order::Natural).unwrap_err();
    assert_eq!(err.code, ContextMeterCodeV1::UpdateLimit);
    assert_eq!(err.fill, 4);
    assert_eq!(err.updates, 1);
    assert_eq!(err.need, Some(2));
    assert_eq!(err.cap, Some(1));
}

#[test]
fn actual_shared_core_million_diagonal_meter_only() {
    let cancel = AtomicBool::new(false);
    let context = ctx(&cancel);
    let j = context.open_job(limits(200_000_000), &cancel).unwrap();
    let n = 1_000_000_u64;
    let (ptr, _) = j.allocate_u64_progression(n + 1, 0, 1, &cancel).unwrap();
    let (rows, _) = j.allocate_u64_progression(n, 0, 1, &cancel).unwrap();
    let (values, _) = j.allocate_f64_fill(n, 2.0, &cancel).unwrap();
    let view = j
        .validate_csc(
            crate::resource_context_v1::ledger_v1::CscShapeV1 { rows: n, cols: n },
            &ptr,
            &rows,
            &values,
            &cancel,
        )
        .unwrap();
    let input = kernel::Structure {
        ptr: view.col_ptr(),
        rows: view.row_idx(),
    };
    let before = j.snapshot().unwrap().work_spent;
    let mut c = ContextPrepayMeterV1::<u32>::new(&j, &cancel, n, n, None).unwrap();
    let start = std::time::Instant::now();
    let (p, q, lp, lr, ip, pairs) =
        execute(&mut c, input, n as usize, kernel::Order::Natural).unwrap();
    let r = c.seal().unwrap();
    assert_eq!(r.fill, n);
    assert_eq!(r.updates, 0);
    assert_eq!(r.work.authorized, 31 * u128::from(n) + 2);
    assert_eq!(r.work.actions, r.work.authorized);
    assert!(r.work.refills < 10_000);
    assert!(pairs.is_empty());
    assert!(p.iter().enumerate().all(|(i, &x)| x == i as u32));
    assert!(q.iter().enumerate().all(|(i, &x)| x == i as u32));
    assert!(lp.iter().enumerate().all(|(i, &x)| x == i as u32));
    assert!(lr.iter().enumerate().all(|(i, &x)| x == i as u32));
    assert!(ip.iter().all(|&x| x == 0));
    assert_eq!(j.snapshot().unwrap().work_spent - before, r.work.prepaid);
    println!(
        "actual_generic_core_n={n} authorized={} refills={} barriers={} elapsed_ms={} (test-local scratch, no published plan)",
        r.work.authorized,
        r.work.refills,
        r.work.barriers,
        start.elapsed().as_millis()
    );
}

#[test]
fn actual_shared_core_star_order_and_width_preserves_general_reach() {
    let cancel = AtomicBool::new(false);
    let context = ctx(&cancel);
    let j = context.open_job(limits(200_000_000), &cancel).unwrap();
    let n = 8_usize;
    // Center column rows 0..7; each leaf column has center and its diagonal.
    let mut ptr = vec![0_u64, n as u64];
    let mut rows = (0..n as u64).collect::<Vec<_>>();
    for i in 1..n {
        rows.extend([0, i as u64]);
        ptr.push(rows.len() as u64);
    }
    let values = vec![1.0; rows.len()];
    let (ptr, _) = j.import_u64(&ptr, &cancel).unwrap();
    let (rows, _) = j.import_u64(&rows, &cancel).unwrap();
    let (values, _) = j.import_f64(&values, &cancel).unwrap();
    let view = j
        .validate_csc(
            crate::resource_context_v1::ledger_v1::CscShapeV1 {
                rows: n as u64,
                cols: n as u64,
            },
            &ptr,
            &rows,
            &values,
            &cancel,
        )
        .unwrap();
    let input = kernel::Structure {
        ptr: view.col_ptr(),
        rows: view.row_idx(),
    };
    let mut first = ContextPrepayMeterV1::<u32>::new(&j, &cancel, n as u64, 100, None).unwrap();
    let (_, _, lp, lr, _, _) = execute(&mut first, input, n, kernel::Order::Natural).unwrap();
    assert_eq!(lp, [0, 8, 15, 21, 26, 30, 33, 35, 36]);
    for col in 0..n {
        assert!(
            lr[lp[col] as usize..lp[col + 1] as usize]
                .iter()
                .copied()
                .eq(col as u32..n as u32)
        );
    }
    let first = first.seal().unwrap();
    assert_eq!(first.fill, 36);
    assert_eq!(first.updates, 84);
    assert_eq!(first.work.authorized, 748);
    let (provided, _) = j.import_u64(&[1, 2, 3, 4, 5, 6, 7, 0], &cancel).unwrap();
    let mut last = ContextPrepayMeterV1::<u64>::new(&j, &cancel, n as u64, 100, None).unwrap();
    let (_, _, lp, lr, _, _) =
        execute(&mut last, input, n, kernel::Order::U64(provided.as_slice())).unwrap();
    assert_eq!(lp, [0, 2, 4, 6, 8, 10, 12, 14, 15]);
    assert_eq!(lr, [0, 7, 1, 7, 2, 7, 3, 7, 4, 7, 5, 7, 6, 7, 7]);
    let last = last.seal().unwrap();
    assert_eq!(last.fill, 15);
    assert_eq!(last.updates, 7);
    assert_eq!(last.work.authorized, 484);
    println!(
        "adapter_bytes={} diagnostic_bytes={} lease_receipt_bytes={}",
        size_of::<ContextPrepayMeterV1<'static, 'static, u64>>(),
        size_of::<ContextMeterErrorV1>(),
        size_of::<WorkPrepayReceiptV1>()
    );
}
