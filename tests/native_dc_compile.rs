#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
const X: u64 = u64::MAX;
fn limits(b: u64, w: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: b,
        work_credits: w,
        payload_bytes: 100_000_000,
        disk_bytes: 0,
        workers: 2,
    }
}
fn ctx(b: u64, w: u128, c: &AtomicBool) -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits(b, w)),
        LedgerSlotsV1 {
            jobs: 4,
            owners: 16,
            reservations: 12,
            pins: 16,
            metadata_bytes: 1_000_000,
        },
        c,
    )
    .unwrap()
}
const MIXED: [u64; 30] = [
    0, 0, 2, X, X, 0, 1, 2, X, X, 0, 0, 1, X, X, 1, 0, 2, X, X, 1, 1, 0, X, X, 2, 2, 1, X, X,
];
const PARAMS: [f64; 6] = [2., 4., 1., 10., 2., 1.];
#[test]
fn mixed_csc_exact_native_owners() {
    let c = AtomicBool::new(false);
    let ctx = ctx(1_000_000, 1_000_000, &c);
    let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    let (r, _) = j.import_u64(&MIXED, &c).unwrap();
    let (p, _) = j.import_f64(&PARAMS, &c).unwrap();
    let before = ctx.snapshot().unwrap();
    let a = j.compile_linear_dc_v2(2, &r, &p, &c).unwrap();
    let receipt = a.receipt();
    assert_eq!(receipt.lengths, [4, 4, 12, 5, 10, 10, 4]);
    assert_eq!(receipt.source_owner_ids, [r.owner_id(), p.owner_id()]);
    assert_eq!(
        a.source_records().as_slice().as_ptr(),
        r.as_slice().as_ptr()
    );
    let after = ctx.snapshot().unwrap();
    assert_eq!(after.pending_bytes, 0);
    assert_eq!(after.committed_bytes, before.committed_bytes + 232);
    assert_eq!(after.work_spent - before.work_spent, receipt.work.prepaid);
    let view = a.canonical_csc(&c).unwrap();
    assert_eq!(view.col_ptr(), [0, 4, 7, 8, 10]);
    assert_eq!(view.row_idx(), [0, 1, 2, 3, 0, 1, 3, 0, 0, 1]);
    assert_eq!(
        view.values(),
        [1.5, -1., 1., -1., -1., 1.25, 1., 1., -1., 1.]
    );
    assert_eq!(a.rhs().as_slice(), [0., 1., 10., 2.]);
    assert_eq!(
        receipt.owner_ids,
        [
            view.descriptor().ptr_owner,
            view.descriptor().row_owner,
            view.descriptor().value_owner,
            a.rhs().owner_id()
        ]
    );
    println!(
        "mixed actual {receipt:?} metadata {:?}",
        MNA_COMPILE_METADATA_ROLES_V2
    );
    drop(a);
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        before.committed_bytes
    );
}
#[test]
fn cancellation_and_nonsymmetric_csc() {
    let c = AtomicBool::new(false);
    let ctx = ctx(1_000_000, 1_000_000, &c);
    let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    let (r, _) = j.import_u64(&[0, 0, 1, X, X, 3, 0, 1, 0, 1], &c).unwrap();
    let (p, _) = j.import_f64(&[1., -1.], &c).unwrap();
    let a = j.compile_linear_dc_v2(1, &r, &p, &c).unwrap();
    let v = a.canonical_csc(&c).unwrap();
    assert_eq!(a.receipt().terms, 2);
    assert_eq!(a.receipt().nnz, 0);
    assert_eq!(v.col_ptr(), [0, 0]);
    assert!(v.values().is_empty());
    drop(a);
    let (r, _) = j
        .import_u64(
            &[0, 0, 2, X, X, 0, 1, 2, X, X, 3, 1, 2, 0, 2, 2, 2, 0, X, X],
            &c,
        )
        .unwrap();
    let (p, _) = j.import_f64(&[1., 1., 0.25, 1.], &c).unwrap();
    let a = j.compile_linear_dc_v2(2, &r, &p, &c).unwrap();
    let v = a.canonical_csc(&c).unwrap();
    assert_eq!(v.col_ptr(), [0, 2, 3]);
    assert_eq!(v.row_idx(), [0, 1, 1]);
    assert_eq!(v.values(), [1., 0.25, 1.]);
    assert_eq!(a.rhs().as_slice(), [1., 0.]);
}
#[test]
fn invalid_and_resident_one_short() {
    let c = AtomicBool::new(false);
    let context = ctx(1_000_000, 1_000_000, &c);
    let j = context.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    let (r, _) = j.import_u64(&[0, 0, 2, X, X], &c).unwrap();
    let (p, _) = j.import_f64(&[1.], &c).unwrap();
    let before = context.snapshot().unwrap();
    let e = j.compile_linear_dc_v2(1, &r, &p, &c).err().unwrap();
    assert!(matches!(
        e,
        NativeDcCompileErrorV2::Input {
            code: NativeDcCompileCodeV2::Port,
            index: Some(0),
            raw_word: Some(2),
            need: Some(2),
            cap: Some(1),
            ..
        }
    ));
    assert_eq!(
        context.snapshot().unwrap().allocator_attempts,
        before.allocator_attempts
    );
    let ctx = ctx(1319, 1_000_000, &c);
    let j = ctx.open_job(limits(1319, 1_000_000), &c).unwrap();
    let (r, _) = j.import_u64(&MIXED, &c).unwrap();
    let (p, _) = j.import_f64(&PARAMS, &c).unwrap();
    let before = ctx.snapshot().unwrap();
    let e = j.compile_linear_dc_v2(2, &r, &p, &c).err().unwrap();
    assert!(
        matches!(e,NativeDcCompileErrorV2::Native{stage:NativeDcCompileStageV2::Publish,phase:GroupPhaseV1::Admission,error,..} if error.code==ResourceLedgerCodeV1::ResidentLimit&&error.need==Some(1320)&&error.cap==Some(1319)),
        "{e:?}"
    );
    let after = ctx.snapshot().unwrap();
    assert_eq!(after.committed_bytes, before.committed_bytes);
    assert_eq!(after.pending_bytes, 0);
}

#[test]
#[ignore = "explicit supervised large dynamic topology proof"]
fn dynamic_band_100003_nodes_actual() {
    let n = 100_003_u64;
    let c = AtomicBool::new(false);
    let ctx = ctx(100_000_000, 120_000_000, &c);
    let j = ctx.open_job(limits(100_000_000, 120_000_000), &c).unwrap();
    let mut records = Vec::with_capacity((3 * n - 1) as usize * 5);
    let mut parameters = Vec::with_capacity((3 * n - 1) as usize);
    for i in 0..n {
        records.extend([0, i, n, X, X]);
        parameters.push(1.);
        if i + 1 < n {
            records.extend([0, i, i + 1, X, X]);
            parameters.push(2.);
        }
        records.extend([2, n, i, X, X]);
        parameters.push((i % 7 + 1) as f64);
    }
    let (r, _) = j.import_u64(&records, &c).unwrap();
    let (p, _) = j.import_f64(&parameters, &c).unwrap();
    drop(records);
    drop(parameters);
    let start = std::time::Instant::now();
    let a = j.compile_linear_dc_v2(n, &r, &p, &c).unwrap();
    let elapsed = start.elapsed();
    let receipt = a.receipt();
    assert_eq!(receipt.nodes, n);
    assert_eq!(receipt.terms, 5 * n - 4);
    assert_eq!(receipt.nnz, 3 * n - 2);
    let v = a.canonical_csc(&c).unwrap();
    for i in 0..n as usize {
        let lo = v.col_ptr()[i] as usize;
        let hi = v.col_ptr()[i + 1] as usize;
        let mut cursor = lo;
        if i > 0 {
            assert_eq!(v.row_idx()[cursor], (i - 1) as u64);
            assert_eq!(v.values()[cursor], -0.5);
            cursor += 1;
        }
        assert_eq!(v.row_idx()[cursor], i as u64);
        assert_eq!(
            v.values()[cursor],
            if i == 0 || i + 1 == n as usize {
                1.5
            } else {
                2.
            }
        );
        cursor += 1;
        if i + 1 < n as usize {
            assert_eq!(v.row_idx()[cursor], (i + 1) as u64);
            assert_eq!(v.values()[cursor], -0.5);
            cursor += 1;
        }
        assert_eq!(cursor, hi);
        assert_eq!(a.rhs().as_slice()[i], (i % 7 + 1) as f64);
    }
    println!(
        "dynamic actual n={n} devices={} terms={} nnz={} elapsed={elapsed:?} work={:?} caps={:?} peak={}",
        receipt.devices,
        receipt.terms,
        receipt.nnz,
        receipt.work,
        receipt.actual_capacity_bytes,
        j.snapshot().unwrap().peak_resident_bytes
    );
}
