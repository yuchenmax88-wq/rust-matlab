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
struct Case {
    shape: CscShapeV1,
    ptr: &'static [u64],
    rows: &'static [u64],
    words: &'static [u64],
    paid: u128,
    err: Option<CscInputErrorV1>,
}
struct Large {
    n: u64,
    ptr_sha: &'static str,
    row_sha: &'static str,
    value_sha: &'static str,
}
include!("csc-reference-table.rs");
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
#[test]
fn public_csc_canonical_independent_reference() {
    let mut counts = [0; 2];
    for case in CASES {
        let l = limits(1 << 20, 1 << 20, 1 << 20, 0, 1);
        let (c, mut cm) = start(l, slots(1, 3, 1, 3));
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
        match (
            j.validate_csc(case.shape, &ptr, &row, &value, &NO),
            case.err,
        ) {
            (Ok(view), None) => {
                counts[0] += 1;
                check_view(&view, case.shape, &ptr, &row, &value);
                assert_eq!(view.col_ptr(), case.ptr);
                assert_eq!(view.row_idx(), case.rows);
                assert!(
                    view.values()
                        .iter()
                        .zip(case.words)
                        .all(|(v, b)| v.to_bits() == *b)
                );
            }
            (Err(CscErrorV1::Input(e)), Some(want)) => {
                counts[1] += 1;
                assert_eq!(e, want);
            }
            _ => panic!("unexpected validation result"),
        }
        pay_work(&mut cm, &mut jm, case.paid);
        assert_state(&c, &cm);
        assert_job(&j, &jm);
        assert_eq!(ptr.as_slice(), case.ptr);
        assert_eq!(row.as_slice(), case.rows);
        assert!(
            value
                .as_slice()
                .iter()
                .zip(case.words)
                .all(|(v, b)| v.to_bits() == *b)
        );
        drop(ptr);
        unpinned(&mut cm, &mut jm, a);
        released_owner(&mut cm, a);
        drop(row);
        unpinned(&mut cm, &mut jm, b);
        released_owner(&mut cm, b);
        drop(value);
        unpinned(&mut cm, &mut jm, d);
        released_owner(&mut cm, d);
        assert_job(&j, &jm);
        drop(j);
        closed(&mut cm, 1);
        assert_state(&c, &cm);
    }
    assert_eq!(counts, [7, 16]);
}

#[test]
fn public_csc_alias_authority_and_work_floor() {
    let l = limits(1000, 1000, 1000, 0, 2);
    let (c, mut cm) = start(l, slots(2, 2, 1, 4));
    let child = limits(1000, 1000, 1000, 0, 1);
    let j = ok(c.open_job(child, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let (ptr, a) = uimport(&j, &[0, 1, 3], id(0, 1));
    allocated(&mut cm, &mut jm, 6, a, false);
    pay_payload(&mut cm, &mut jm, 24);
    let alias = ptr.share();
    let row = ok(j.pin_u64(&alias, &NO)); // actual same full owner, no second distinct pin
    let (value, b) = fimport(&j, &[1., 2., 3.], id(1, 1));
    allocated(&mut cm, &mut jm, 9, b, false);
    pay_payload(&mut cm, &mut jm, 24);
    let shape = CscShapeV1 { rows: 4, cols: 2 };
    {
        let view = j.validate_csc(shape, &ptr, &row, &value, &NO).unwrap();
        check_view(&view, shape, &ptr, &row, &value);
        assert_eq!(view.descriptor().distinct_backing_bytes, a + b);
    }
    pay_work(&mut cm, &mut jm, 20);
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    let j2 = ok(c.open_job(limits(1000, 19, 1000, 0, 1), &NO));
    opened(&mut cm, 1);
    let mut jm2 = model_job();
    let p2 = ok(j2.pin_u64(&alias, &NO));
    pinned(&mut cm, &mut jm2, a);
    let v_alias = value.share();
    let v2 = ok(j2.pin_f64(&v_alias, &NO));
    pinned(&mut cm, &mut jm2, b);
    match j2.validate_csc(shape, &ptr, &p2, &v2, &NO) {
        Err(CscErrorV1::Input(e)) => assert_eq!(
            e,
            CscInputErrorV1 {
                operand: CscOperandV1::Pointer,
                code: CscInputCodeV1::WrongJob,
                index: None,
                column: None,
                raw_word: None,
                need: None,
                cap: None
            }
        ),
        _ => panic!("expected wrong job"),
    }
    match j2.validate_csc(shape, &p2, &p2, &v2, &NO) {
        Err(CscErrorV1::Ledger(e)) => assert_eq!(
            e,
            bound(Code::WorkLimit, Dim::WorkCredits, Layer::Job, 20, 19)
        ),
        _ => panic!("expected work floor"),
    }
    match j2.validate_csc(shape, &ptr, &p2, &v2, &YES) {
        Err(CscErrorV1::Ledger(e)) => assert_eq!(e, plain(Code::Cancelled)),
        _ => panic!("expected cancellation"),
    }
    assert_state(&c, &cm);
    assert_job(&j2, &jm2);
    drop(v2);
    unpinned(&mut cm, &mut jm2, b);
    drop(p2);
    unpinned(&mut cm, &mut jm2, a);
    drop(v_alias);
    drop(j2);
    closed(&mut cm, 1);
    drop(row);
    assert_job(&j, &jm);
    drop(ptr);
    unpinned(&mut cm, &mut jm, a);
    drop(alias);
    released_owner(&mut cm, a);
    drop(value);
    unpinned(&mut cm, &mut jm, b);
    released_owner(&mut cm, b);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
fn hex(bytes: [u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn sha_u64(v: &[u64]) -> String {
    let mut h = crate::content_digest::StreamSha::new();
    let mut buf = [0u8; 8192];
    for chunk in v.chunks(1024) {
        for (dst, x) in buf.as_chunks_mut::<8>().0.iter_mut().zip(chunk) {
            dst.copy_from_slice(&x.to_le_bytes());
        }
        h.update(&buf[..chunk.len() * 8]).unwrap();
    }
    hex(h.finish())
}
fn large(r: &Large) {
    let l = limits(384 << 20, 200_000_000, 0, 0, 1);
    let (c, mut cm) = start(l, slots(1, 3, 1, 3));
    let j = ok(c.open_job(l, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let n = r.n;
    let t = std::time::Instant::now();
    let (ptr, receipt) = j.allocate_u64_progression(n + 1, 0, 1, &NO).unwrap();
    let ptr_ns = t.elapsed().as_nanos();
    let a = receipt.actual_capacity_bytes;
    assert_eq!(receipt.requested_elements, n + 1);
    assert_eq!(receipt.requested_bytes, 8 * (n + 1));
    assert_eq!(receipt.work_credits, 3 * u128::from(n + 1));
    assert_eq!(ptr.capacity_bytes(), a);
    allocated(&mut cm, &mut jm, 3 * u128::from(n + 1), a, false);
    let t = std::time::Instant::now();
    let (row, receipt) = j.allocate_u64_progression(n, 0, 1, &NO).unwrap();
    let row_ns = t.elapsed().as_nanos();
    let b = receipt.actual_capacity_bytes;
    assert_eq!(receipt.requested_elements, n);
    assert_eq!(receipt.requested_bytes, 8 * n);
    assert_eq!(receipt.work_credits, 3 * u128::from(n));
    assert_eq!(row.capacity_bytes(), b);
    allocated(&mut cm, &mut jm, 3 * u128::from(n), b, false);
    let t = std::time::Instant::now();
    let (value, receipt) = j.allocate_f64_fill(n, 2., &NO).unwrap();
    let value_ns = t.elapsed().as_nanos();
    let d = receipt.actual_capacity_bytes;
    assert_eq!(receipt.requested_elements, n);
    assert_eq!(receipt.requested_bytes, 8 * n);
    assert_eq!(receipt.work_credits, u128::from(n));
    assert_eq!(value.capacity_bytes(), d);
    allocated(&mut cm, &mut jm, u128::from(n), d, false);
    {
        let shape = CscShapeV1 { rows: n, cols: n };
        let t = std::time::Instant::now();
        let view = j.validate_csc(shape, &ptr, &row, &value, &NO).unwrap();
        let validate_ns = t.elapsed().as_nanos();
        check_view(&view, shape, &ptr, &row, &value);
        pay_work(&mut cm, &mut jm, 7 * u128::from(n) + 2);
        assert!(
            view.col_ptr()
                .iter()
                .enumerate()
                .all(|(i, x)| *x == i as u64)
        );
        assert!(
            view.row_idx()
                .iter()
                .enumerate()
                .all(|(i, x)| *x == i as u64)
        );
        assert!(
            view.values()
                .iter()
                .all(|x| x.to_bits() == 2.0f64.to_bits())
        );
        let pa = sha_u64(view.col_ptr());
        let ra = sha_u64(view.row_idx());
        let va = hex(crate::content_digest::sha256_f64_le(view.values()).unwrap());
        assert_eq!(pa, r.ptr_sha);
        assert_eq!(ra, r.row_sha);
        assert_eq!(va, r.value_sha);
        assert_eq!(cm.work_spent, 14 * u128::from(n) + 5);
        assert_state(&c, &cm);
        assert_job(&j, &jm);
        println!(
            "CSC_AUTHORITY_PROOF n={n} nnz={n} ptr_cap={a} row_cap={b} value_cap={d} peak_numeric={} work={} ptr_sha={pa} row_sha={ra} value_sha={va} ptr_ns={ptr_ns} row_ns={row_ns} value_ns={value_ns} validate_ns={validate_ns}",
            cm.peak_resident_bytes, cm.work_spent
        );
    }
    drop(ptr);
    unpinned(&mut cm, &mut jm, a);
    released_owner(&mut cm, a);
    drop(row);
    unpinned(&mut cm, &mut jm, b);
    released_owner(&mut cm, b);
    drop(value);
    unpinned(&mut cm, &mut jm, d);
    released_owner(&mut cm, d);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
#[test]
#[ignore = "supervised explicit 1M canonical CSC authority"]
fn public_csc_authority_1m() {
    large(&LARGE[0]);
}
#[test]
#[ignore = "supervised explicit 10M canonical CSC authority"]
fn public_csc_authority_10m() {
    large(&LARGE[1]);
}
