use super::super::ResourceLimitsV1;
use super::index_csc_reference_model as model;
use super::*;
use ResourceLedgerCodeV1 as Code;
use ResourceLedgerDimensionV1 as Dim;
use ResourceLedgerLayerV1 as Layer;
use model::*;
fn id(slot: u32, generation: u64) -> ResourceOwnerIdV1 {
    ResourceOwnerIdV1 { slot, generation }
}
fn pay_payload(c: &mut ResourceContextSnapshotV1, j: &mut ResourceJobSnapshotV1, n: u64) {
    c.payload_spent += n;
    j.payload_spent += n;
}
fn pay_work(c: &mut ResourceContextSnapshotV1, j: &mut ResourceJobSnapshotV1, n: u128) {
    c.work_spent += n;
    j.work_spent += n;
}
fn start(l: ResourceLimitsV1, s: LedgerSlotsV1) -> (ResourceContextV1, ResourceContextSnapshotV1) {
    let c = make(l, s);
    let cm = model_context(c.metadata_quote().metadata_bytes, 0);
    (c, cm)
}
fn uimport<'j>(
    j: &'j JobBudgetV1,
    input: &[u64],
    owner: ResourceOwnerIdV1,
) -> (PinnedU64V1<'j>, u64) {
    let (p, r) = j.import_u64(input, &NO).unwrap();
    let n = input.len() as u64;
    let a = r.allocation.actual_capacity_bytes;
    assert!(a >= 8 * n);
    assert_eq!(a, 8 * r.allocation.actual_capacity_elements);
    assert_eq!(p.capacity_bytes(), a);
    assert_eq!(p.owner_id(), owner);
    assert_eq!(r.allocation.requested_elements, n);
    assert_eq!(r.allocation.initialized_elements, n);
    assert_eq!(r.allocation.requested_bytes, 8 * n);
    assert_eq!(r.allocation.work_credits, 2 * u128::from(n));
    assert_eq!(r.payload_bytes, 8 * n);
    assert_eq!(p.as_slice(), input);
    (p, a)
}
fn fimport<'j>(
    j: &'j JobBudgetV1,
    input: &[f64],
    owner: ResourceOwnerIdV1,
) -> (PinnedF64V1<'j>, u64) {
    let (p, r) = j.import_f64(input, &NO).unwrap();
    let n = input.len() as u64;
    let a = r.allocation.actual_capacity_bytes;
    assert!(a >= 8 * n);
    assert_eq!(a, 8 * r.allocation.actual_capacity_elements);
    assert_eq!(p.capacity_bytes(), a);
    assert_eq!(p.owner_id(), owner);
    assert_eq!(r.allocation.requested_elements, n);
    assert_eq!(r.allocation.initialized_elements, n);
    assert_eq!(r.allocation.requested_bytes, 8 * n);
    assert_eq!(r.allocation.work_credits, 3 * u128::from(n));
    assert_eq!(r.payload_bytes, 8 * n);
    assert!(
        p.as_slice()
            .iter()
            .zip(input)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    (p, a)
}
fn check_view(
    view: &CanonicalCscViewV1<'_>,
    shape: CscShapeV1,
    ptr: &PinnedU64V1<'_>,
    row: &PinnedU64V1<'_>,
    value: &PinnedF64V1<'_>,
) {
    let n = u128::from(row.len());
    let a = ptr.capacity_bytes();
    let b = row.capacity_bytes();
    let d = value.capacity_bytes();
    let distinct = if ptr.share().same_owner(&row.share()) {
        a + d
    } else {
        a + b + d
    };
    assert_eq!(
        view.descriptor(),
        NativeCscDescriptorV1 {
            shape,
            logical_elements: u128::from(shape.rows) * u128::from(shape.cols),
            nnz: row.len(),
            logical_storage_bytes: 8 * (u128::from(ptr.len()) + 2 * n),
            ptr_owner: ptr.owner_id(),
            row_owner: row.owner_id(),
            value_owner: value.owner_id(),
            ptr_capacity_bytes: a,
            row_capacity_bytes: b,
            value_capacity_bytes: d,
            distinct_backing_bytes: distinct
        }
    );
    assert_eq!(view.col_ptr().as_ptr(), ptr.as_slice().as_ptr());
    assert_eq!(view.row_idx().as_ptr(), row.as_slice().as_ptr());
    assert_eq!(view.values().as_ptr(), value.as_slice().as_ptr());
}
struct Failure {
    op: SpmvArithmeticOpV1,
    row: u64,
    column: u64,
    slot: u64,
    raw: u64,
}
struct Case {
    m: u64,
    n: u64,
    ptr: &'static [u64],
    rows: &'static [u64],
    words: &'static [u64],
    x: &'static [u64],
    paid: u128,
    out: &'static [u64],
    err: Option<Failure>,
}
struct Large {
    n: u64,
    p: u64,
    total_work: u128,
    energy_num: u128,
    sha: &'static str,
}
include!("spmv-reference-table.rs");
fn output(
    g: &PinnedF64V1<'_>,
    r: F64AllocationReceiptV1,
    n: u64,
    w: u128,
    owner: ResourceOwnerIdV1,
) -> u64 {
    let a = r.actual_capacity_bytes;
    assert_eq!(r.owner, owner);
    assert_eq!(g.owner_id(), owner);
    assert_eq!(r.requested_elements, n);
    assert_eq!(r.requested_bytes, 8 * n);
    assert_eq!(r.initialized_elements, n);
    assert_eq!(r.work_credits, w);
    assert!(r.actual_capacity_elements >= n);
    assert_eq!(a, 8 * r.actual_capacity_elements);
    assert_eq!(g.capacity_bytes(), a);
    assert_eq!(g.capacity_elements(), r.actual_capacity_elements);
    assert_eq!(g.len(), n);
    assert_eq!(g.descriptor().shape, [n, 1]);
    a
}
fn check_bits(actual: &[f64], wanted: &[u64]) {
    assert_eq!(actual.len(), wanted.len());
    assert!(actual.iter().zip(wanted).all(|(v, b)| v.to_bits() == *b));
}
fn input(operand: SpmvOperandV1, code: SpmvInputCodeV1, m: u64) -> SpmvInputErrorV1 {
    SpmvInputErrorV1 {
        operand,
        code,
        operation: None,
        row: None,
        column: None,
        slot: None,
        raw_word: None,
        need: None,
        cap: None,
        requested_bytes: 8 * u128::from(m),
        actual_capacity_bytes: None,
    }
}
fn fail<T>(got: Result<T, SpmvErrorV1>, want: SpmvErrorV1) {
    match got {
        Err(e) => assert_eq!(e, want),
        Ok(_) => panic!("unexpected SpMV success"),
    }
}
fn err(e: ResourceLedgerErrorV1, m: u64) -> SpmvErrorV1 {
    SpmvErrorV1::Ledger(ResourceLedgerErrorV1 {
        requested_capacity: m.checked_mul(8),
        ..e
    })
}
#[test]
fn public_spmv_independent_rne_and_paid_prefix() {
    let mut counts = [0; 2];
    for case in CASES {
        let l = limits(1 << 20, 1 << 20, 1 << 20, 0, 1);
        let (c, mut cm) = start(l, slots(1, 5, 1, 5));
        let j = ok(c.open_job(l, &NO));
        opened(&mut cm, 1);
        let mut jm = model_job();
        let (ptr, a) = uimport(&j, case.ptr, id(0, 1));
        allocated(&mut cm, &mut jm, 2 * u128::from(ptr.len()), a, false);
        pay_payload(&mut cm, &mut jm, 8 * ptr.len());
        let (row, b) = uimport(&j, case.rows, id(1, 1));
        allocated(&mut cm, &mut jm, 2 * u128::from(row.len()), b, false);
        pay_payload(&mut cm, &mut jm, 8 * row.len());
        let values: Vec<_> = case.words.iter().copied().map(f64::from_bits).collect();
        let (value, d) = fimport(&j, &values, id(2, 1));
        allocated(&mut cm, &mut jm, 3 * u128::from(value.len()), d, false);
        pay_payload(&mut cm, &mut jm, 8 * value.len());
        let xvals: Vec<_> = case.x.iter().copied().map(f64::from_bits).collect();
        let (x, e) = fimport(&j, &xvals, id(3, 1));
        allocated(&mut cm, &mut jm, 3 * u128::from(x.len()), e, false);
        pay_payload(&mut cm, &mut jm, 8 * x.len());
        {
            let shape = CscShapeV1 {
                rows: case.m,
                cols: case.n,
            };
            let view = j.validate_csc(shape, &ptr, &row, &value, &NO).unwrap();
            check_view(&view, shape, &ptr, &row, &value);
            pay_work(
                &mut cm,
                &mut jm,
                2 * (u128::from(case.n) + 1) + u128::from(case.n) + 4 * u128::from(row.len()),
            );
            match (j.spmv_csc(&view, &x, &NO), &case.err) {
                (Ok((g, r)), None) => {
                    counts[0] += 1;
                    let a = output(&g, r, case.m, case.paid, id(4, 1));
                    allocated(&mut cm, &mut jm, case.paid, a, false);
                    check_bits(g.as_slice(), case.out);
                    assert_state(&c, &cm);
                    assert_job(&j, &jm);
                    drop(g);
                    unpinned(&mut cm, &mut jm, a);
                    released_owner(&mut cm, a);
                }
                (Err(SpmvErrorV1::Input(e)), Some(want)) => {
                    counts[1] += 1;
                    let a = e.actual_capacity_bytes.unwrap();
                    assert!(a >= 8 * case.m);
                    assert_eq!(a % 8, 0);
                    assert_eq!(
                        e,
                        SpmvInputErrorV1 {
                            operation: Some(want.op),
                            row: Some(want.row),
                            column: Some(want.column),
                            slot: Some(want.slot),
                            raw_word: Some(want.raw),
                            actual_capacity_bytes: Some(a),
                            ..input(SpmvOperandV1::Result, SpmvInputCodeV1::NonFinite, case.m)
                        }
                    );
                    cm.allocator_attempts += 1;
                    cm.allocator_returns += 1;
                    cm.accepted_allocations += 1;
                    cm.peak_resident_bytes = cm.peak_resident_bytes.max(cm.committed_bytes + a);
                    jm.peak_resident_bytes = jm.peak_resident_bytes.max(jm.pinned_bytes + a);
                    pay_work(&mut cm, &mut jm, case.paid);
                }
                _ => panic!("unexpected SpMV outcome"),
            }
            assert_state(&c, &cm);
            assert_job(&j, &jm);
            assert_eq!(view.col_ptr(), case.ptr);
            assert_eq!(view.row_idx(), case.rows);
            check_bits(view.values(), case.words);
            check_bits(x.as_slice(), case.x);
            check_view(&view, shape, &ptr, &row, &value);
        }
        drop(x);
        unpinned(&mut cm, &mut jm, e);
        released_owner(&mut cm, e);
        drop(value);
        unpinned(&mut cm, &mut jm, d);
        released_owner(&mut cm, d);
        drop(row);
        unpinned(&mut cm, &mut jm, b);
        released_owner(&mut cm, b);
        drop(ptr);
        unpinned(&mut cm, &mut jm, a);
        released_owner(&mut cm, a);
        assert_job(&j, &jm);
        drop(j);
        closed(&mut cm, 1);
        assert_state(&c, &cm);
    }
    assert_eq!(counts, [13, 7]);
}
#[test]
fn public_spmv_alias_origin_and_length() {
    let l = limits(1024, 1024, 1024, 0, 2);
    let (c, mut cm) = start(l, slots(2, 5, 1, 7));
    let child = limits(1024, 1024, 1024, 0, 1);
    let j = ok(c.open_job(child, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let (ptr, a) = uimport(&j, &[0, 1, 2], id(0, 1));
    allocated(&mut cm, &mut jm, 6, a, false);
    pay_payload(&mut cm, &mut jm, 24);
    let (row, b) = uimport(&j, &[0, 1], id(1, 1));
    allocated(&mut cm, &mut jm, 4, b, false);
    pay_payload(&mut cm, &mut jm, 16);
    let (v, d) = fimport(&j, &[2., -3.], id(2, 1));
    allocated(&mut cm, &mut jm, 6, d, false);
    pay_payload(&mut cm, &mut jm, 16);
    let shared = v.share();
    let x = ok(j.pin_f64(&shared, &NO)); // same physical owner
    let shape = CscShapeV1 { rows: 2, cols: 2 };
    {
        let view = j.validate_csc(shape, &ptr, &row, &v, &NO).unwrap();
        pay_work(&mut cm, &mut jm, 16);
        let (g, r) = j.spmv_csc(&view, &x, &NO).unwrap();
        let a = output(&g, r, 2, 22, id(3, 1));
        allocated(&mut cm, &mut jm, 22, a, false);
        assert_eq!(g.as_slice(), [4., 9.]);
        assert_state(&c, &cm);
        assert_job(&j, &jm);
        drop(g);
        unpinned(&mut cm, &mut jm, a);
        released_owner(&mut cm, a);
        let j2 = ok(c.open_job(child, &NO));
        opened(&mut cm, 1);
        let mut jm2 = model_job();
        let x2 = ok(j2.pin_f64(&shared, &NO));
        pinned(&mut cm, &mut jm2, d);
        fail(
            j2.spmv_csc(&view, &x2, &NO),
            SpmvErrorV1::Input(input(SpmvOperandV1::Matrix, SpmvInputCodeV1::WrongJob, 2)),
        );
        fail(
            j.spmv_csc(&view, &x2, &NO),
            SpmvErrorV1::Input(input(SpmvOperandV1::Vector, SpmvInputCodeV1::WrongJob, 2)),
        );
        fail(
            j2.spmv_csc(&view, &x2, &YES),
            err(plain(Code::Cancelled), 2),
        );
        let (q, a) = fimport(&j, &[0.], id(3, 2));
        allocated(&mut cm, &mut jm, 3, a, false);
        pay_payload(&mut cm, &mut jm, 8);
        fail(
            j.spmv_csc(&view, &q, &NO),
            SpmvErrorV1::Input(SpmvInputErrorV1 {
                need: Some(2),
                cap: Some(1),
                ..input(SpmvOperandV1::Vector, SpmvInputCodeV1::Length, 2)
            }),
        );
        let other = make(l, slots(1, 1, 1, 1));
        let oj = ok(other.open_job(child, &NO));
        let (ox, _) = fimport(&oj, &[1., 2.], id(0, 1));
        fail(
            j.spmv_csc(&view, &ox, &NO),
            SpmvErrorV1::Input(input(
                SpmvOperandV1::Vector,
                SpmvInputCodeV1::ForeignContext,
                2,
            )),
        );
        fail(
            oj.spmv_csc(&view, &ox, &NO),
            SpmvErrorV1::Input(input(
                SpmvOperandV1::Matrix,
                SpmvInputCodeV1::ForeignContext,
                2,
            )),
        );
        assert_state(&c, &cm);
        assert_job(&j, &jm);
        assert_job(&j2, &jm2);
        drop(q);
        unpinned(&mut cm, &mut jm, a);
        released_owner(&mut cm, a);
        drop(x2);
        unpinned(&mut cm, &mut jm2, d);
        drop(j2);
        closed(&mut cm, 1);
    }
    drop(x);
    assert_job(&j, &jm);
    drop(v);
    unpinned(&mut cm, &mut jm, d);
    drop(shared);
    released_owner(&mut cm, d);
    drop(row);
    unpinned(&mut cm, &mut jm, b);
    released_owner(&mut cm, b);
    drop(ptr);
    unpinned(&mut cm, &mut jm, a);
    released_owner(&mut cm, a);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
#[test]
fn public_spmv_representation_and_cap_floors() {
    // Valid empty sparse matrix with huge rows, no dense output possible.
    let l = limits(1024, 1024, 1024, 0, 1);
    let (c, mut cm) = start(l, slots(1, 4, 1, 4));
    let j = ok(c.open_job(l, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let (ptr, a) = uimport(&j, &[0, 0], id(0, 1));
    allocated(&mut cm, &mut jm, 4, a, false);
    pay_payload(&mut cm, &mut jm, 16);
    let (row, b) = uimport(&j, &[], id(1, 1));
    allocated(&mut cm, &mut jm, 0, b, false);
    let (v, d) = fimport(&j, &[], id(2, 1));
    allocated(&mut cm, &mut jm, 0, d, false);
    let (x, e) = fimport(&j, &[1.], id(3, 1));
    allocated(&mut cm, &mut jm, 3, e, false);
    pay_payload(&mut cm, &mut jm, 8);
    {
        let view = j
            .validate_csc(
                CscShapeV1 {
                    rows: u64::MAX,
                    cols: 1,
                },
                &ptr,
                &row,
                &v,
                &NO,
            )
            .unwrap();
        pay_work(&mut cm, &mut jm, 5);
        fail(
            j.spmv_csc(&view, &x, &NO),
            err(
                ResourceLedgerErrorV1 {
                    dimension: Some(Dim::ResidentBytes),
                    need: Some(8 * u128::from(u64::MAX)),
                    cap: Some(isize::MAX as u128),
                    ..plain(Code::Representation)
                },
                u64::MAX,
            ),
        );
        assert_state(&c, &cm);
        assert_job(&j, &jm);
    }
    drop(x);
    unpinned(&mut cm, &mut jm, e);
    released_owner(&mut cm, e);
    drop(v);
    unpinned(&mut cm, &mut jm, d);
    released_owner(&mut cm, d);
    drop(row);
    unpinned(&mut cm, &mut jm, b);
    released_owner(&mut cm, b);
    drop(ptr);
    unpinned(&mut cm, &mut jm, a);
    released_owner(&mut cm, a);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);

    // Same actual sources, context resident cap 100 bytes; source min72 + output32.
    let l = limits(100, 1024, 1024, 0, 1);
    let (c, mut cm) = start(l, slots(1, 5, 1, 5));
    let j = ok(c.open_job(l, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let (ptr, a) = uimport(&j, &[0, 1, 2], id(0, 1));
    allocated(&mut cm, &mut jm, 6, a, false);
    pay_payload(&mut cm, &mut jm, 24);
    let (row, b) = uimport(&j, &[0, 3], id(1, 1));
    allocated(&mut cm, &mut jm, 4, b, false);
    pay_payload(&mut cm, &mut jm, 16);
    let (v, d) = fimport(&j, &[2., 3.], id(2, 1));
    allocated(&mut cm, &mut jm, 6, d, false);
    pay_payload(&mut cm, &mut jm, 16);
    let (x, e) = fimport(&j, &[1., 2.], id(3, 1));
    allocated(&mut cm, &mut jm, 6, e, false);
    pay_payload(&mut cm, &mut jm, 16);
    {
        let view = j
            .validate_csc(CscShapeV1 { rows: 4, cols: 2 }, &ptr, &row, &v, &NO)
            .unwrap();
        pay_work(&mut cm, &mut jm, 16);
        fail(
            j.spmv_csc(&view, &x, &NO),
            err(
                bound(
                    Code::ResidentLimit,
                    Dim::ResidentBytes,
                    Layer::Context,
                    u128::from(a + b + d + e) + 32,
                    100,
                ),
                4,
            ),
        );
        assert_state(&c, &cm);
        assert_job(&j, &jm);
    }
    drop(x);
    unpinned(&mut cm, &mut jm, e);
    released_owner(&mut cm, e);
    drop(v);
    unpinned(&mut cm, &mut jm, d);
    released_owner(&mut cm, d);
    drop(row);
    unpinned(&mut cm, &mut jm, b);
    released_owner(&mut cm, b);
    drop(ptr);
    unpinned(&mut cm, &mut jm, a);
    released_owner(&mut cm, a);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
fn hex(bytes: [u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn large(r: &Large) {
    let l = limits(512 << 20, 350_000_000, 0, 0, 1);
    let (c, mut cm) = start(l, slots(1, 5, 1, 5));
    let j = ok(c.open_job(l, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let n = r.n;
    let p = r.p;
    let t = std::time::Instant::now();
    let (ptr, rr) = j.allocate_u64_progression(n + 1, 0, 1, &NO).unwrap();
    let ptr_ns = t.elapsed().as_nanos();
    let a = rr.actual_capacity_bytes;
    assert_eq!(rr.requested_elements, n + 1);
    assert_eq!(rr.work_credits, 3 * u128::from(n + 1));
    assert_eq!(ptr.capacity_bytes(), a);
    allocated(&mut cm, &mut jm, 3 * u128::from(n + 1), a, false);
    let t = std::time::Instant::now();
    let (row, rr) = j.allocate_u64_progression(n, 0, 1, &NO).unwrap();
    let row_ns = t.elapsed().as_nanos();
    let b = rr.actual_capacity_bytes;
    assert_eq!(rr.requested_elements, n);
    assert_eq!(rr.work_credits, 3 * u128::from(n));
    assert_eq!(row.capacity_bytes(), b);
    allocated(&mut cm, &mut jm, 3 * u128::from(n), b, false);
    let t = std::time::Instant::now();
    let (v, rr) = j.allocate_f64_fill(n, 2., &NO).unwrap();
    let value_ns = t.elapsed().as_nanos();
    let d = output(&v, rr, n, u128::from(n), id(2, 1));
    allocated(&mut cm, &mut jm, u128::from(n), d, false);
    let shape = CscShapeV1 { rows: n, cols: n };
    {
        let t = std::time::Instant::now();
        let view = j.validate_csc(shape, &ptr, &row, &v, &NO).unwrap();
        let validate_ns = t.elapsed().as_nanos();
        pay_work(&mut cm, &mut jm, 7 * u128::from(n) + 2);
        let t = std::time::Instant::now();
        let (original, rr) = j.allocate_f64_fill(n, 1.25, &NO).unwrap();
        let fill_ns = t.elapsed().as_nanos();
        let e = output(&original, rr, n, u128::from(n), id(3, 1));
        allocated(&mut cm, &mut jm, u128::from(n), e, false);
        let t = std::time::Instant::now();
        let (x, rr) = j
            .copy_f64_with_patch(
                &original,
                F64ElementRangeV1 { offset: 0, len: n },
                ScalarF64PatchV1 {
                    offset: p,
                    len: p,
                    value: -2.5,
                },
                &NO,
            )
            .unwrap();
        let patch_ns = t.elapsed().as_nanos();
        let xcap = output(&x, rr, n, 2 * u128::from(n) - u128::from(p), id(4, 1));
        allocated(
            &mut cm,
            &mut jm,
            2 * u128::from(n) - u128::from(p),
            xcap,
            false,
        );
        assert!(
            original
                .as_slice()
                .iter()
                .all(|v| v.to_bits() == 1.25f64.to_bits())
        );
        drop(original);
        unpinned(&mut cm, &mut jm, e);
        released_owner(&mut cm, e);
        let before_x = crate::content_digest::sha256_f64_le(x.as_slice()).unwrap();
        let t = std::time::Instant::now();
        let (y, rr) = j.spmv_csc(&view, &x, &NO).unwrap();
        let spmv_ns = t.elapsed().as_nanos();
        let ycap = output(&y, rr, n, 11 * u128::from(n), id(3, 2));
        allocated(&mut cm, &mut jm, 11 * u128::from(n), ycap, false);
        assert_eq!(
            crate::content_digest::sha256_f64_le(x.as_slice()).unwrap(),
            before_x
        );
        check_view(&view, shape, &ptr, &row, &v);
        assert!(
            view.col_ptr()
                .iter()
                .enumerate()
                .all(|(i, a)| *a == i as u64)
        );
        assert!(
            view.row_idx()
                .iter()
                .enumerate()
                .all(|(i, a)| *a == i as u64)
        );
        assert!(
            view.values()
                .iter()
                .all(|a| a.to_bits() == 2.0f64.to_bits())
        );
        let mut energy = 0u128;
        let mut residual = 0u64;
        for (i, value) in y.as_slice().iter().enumerate() {
            let replaced = (p..2 * p).contains(&(i as u64));
            let expected = if replaced { -5.0f64 } else { 2.5 };
            let expected_x = if replaced { -2.5f64 } else { 1.25 };
            assert_eq!(x.as_slice()[i].to_bits(), expected_x.to_bits());
            assert_eq!(value.to_bits(), expected.to_bits());
            let actual_num = if value.to_bits() == (-5.0f64).to_bits() {
                -10i64
            } else if value.to_bits() == 2.5f64.to_bits() {
                5
            } else {
                panic!("unexpected raw result")
            };
            let expected_num = if replaced { -10i64 } else { 5 };
            residual = residual.max((actual_num - expected_num).unsigned_abs());
            energy += u128::from(actual_num.unsigned_abs()).pow(2);
        }
        let digest = hex(crate::content_digest::sha256_f64_le(y.as_slice()).unwrap());
        assert_eq!(digest, r.sha);
        assert_eq!(residual, 0);
        assert_eq!(energy, r.energy_num);
        assert_eq!(cm.work_spent, r.total_work);
        assert_state(&c, &cm);
        assert_job(&j, &jm);
        println!(
            "SPMV_PROOF n={n} nnz={n} p={p} ptr_cap={a} row_cap={b} value_cap={d} x_fill_cap={e} x_patch_cap={xcap} y_cap={ycap} peak_numeric={} work_total={} spmv_work={} energy_num={energy} energy_den=4 residual_num={residual} digest={digest} ptr_ns={ptr_ns} row_ns={row_ns} value_ns={value_ns} validate_ns={validate_ns} fill_ns={fill_ns} patch_ns={patch_ns} spmv_ns={spmv_ns}",
            cm.peak_resident_bytes,
            cm.work_spent,
            11 * u128::from(n)
        );
        drop(y);
        unpinned(&mut cm, &mut jm, ycap);
        released_owner(&mut cm, ycap);
        drop(x);
        unpinned(&mut cm, &mut jm, xcap);
        released_owner(&mut cm, xcap);
        assert_state(&c, &cm);
    }
    drop(v);
    unpinned(&mut cm, &mut jm, d);
    released_owner(&mut cm, d);
    drop(row);
    unpinned(&mut cm, &mut jm, b);
    released_owner(&mut cm, b);
    drop(ptr);
    unpinned(&mut cm, &mut jm, a);
    released_owner(&mut cm, a);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
#[test]
#[ignore = "supervised explicit 1M generic sparse matvec"]
fn public_spmv_scale_1m() {
    large(&LARGE[0]);
}
#[test]
#[ignore = "supervised explicit 10M generic sparse matvec"]
fn public_spmv_scale_10m() {
    large(&LARGE[1]);
}
#[test]
fn public_spmv_job_work_floor_one_short() {
    let l = limits(1024, 1024, 1024, 0, 1);
    let (c, mut cm) = start(l, slots(1, 5, 1, 5));
    let j = ok(c.open_job(limits(1024, 61, 1024, 0, 1), &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let (ptr, a) = uimport(&j, &[0, 1, 2], id(0, 1));
    allocated(&mut cm, &mut jm, 6, a, false);
    pay_payload(&mut cm, &mut jm, 24);
    let (row, b) = uimport(&j, &[0, 3], id(1, 1));
    allocated(&mut cm, &mut jm, 4, b, false);
    pay_payload(&mut cm, &mut jm, 16);
    let (v, d) = fimport(&j, &[2., 3.], id(2, 1));
    allocated(&mut cm, &mut jm, 6, d, false);
    pay_payload(&mut cm, &mut jm, 16);
    let (x, e) = fimport(&j, &[1., 2.], id(3, 1));
    allocated(&mut cm, &mut jm, 6, e, false);
    pay_payload(&mut cm, &mut jm, 16);
    {
        let view = j
            .validate_csc(CscShapeV1 { rows: 4, cols: 2 }, &ptr, &row, &v, &NO)
            .unwrap();
        pay_work(&mut cm, &mut jm, 16);
        assert_eq!(jm.work_spent, 38);
        fail(
            j.spmv_csc(&view, &x, &NO),
            err(
                bound(Code::WorkLimit, Dim::WorkCredits, Layer::Job, 62, 61),
                4,
            ),
        );
        assert_state(&c, &cm);
        assert_job(&j, &jm);
    }
    drop(x);
    unpinned(&mut cm, &mut jm, e);
    released_owner(&mut cm, e);
    drop(v);
    unpinned(&mut cm, &mut jm, d);
    released_owner(&mut cm, d);
    drop(row);
    unpinned(&mut cm, &mut jm, b);
    released_owner(&mut cm, b);
    drop(ptr);
    unpinned(&mut cm, &mut jm, a);
    released_owner(&mut cm, a);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
