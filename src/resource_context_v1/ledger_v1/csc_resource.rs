// Independent native CSC paid read + owner resource fixtures.
#![allow(clippy::result_large_err)]
use super::*;
use std::sync::Barrier;
fn z() -> AtomicBool {
    AtomicBool::new(false)
}
fn lim(r: u64, w: u128, p: u64, k: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: p,
        disk_bytes: 100,
        workers: k,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 8,
        reservations: 4,
        pins: 12,
        metadata_bytes: u64::MAX,
    }
}
fn ctx(l: ResourceLimitsV1) -> ResourceContextV1 {
    create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &z()).unwrap()
}
fn job(c: &ResourceContextV1, l: ResourceLimitsV1) -> JobBudgetV1 {
    c.open_job(l, &z()).unwrap()
}
fn shape(rows: u64, cols: u64) -> CscShapeV1 {
    CscShapeV1 { rows, cols }
}
fn owners<'j>(
    j: &'j JobBudgetV1,
    p: &[u64],
    r: &[u64],
    v: &[f64],
) -> (PinnedU64V1<'j>, PinnedU64V1<'j>, PinnedF64V1<'j>) {
    (
        j.import_u64(p, &z()).unwrap().0,
        j.import_u64(r, &z()).unwrap().0,
        j.import_f64(v, &z()).unwrap().0,
    )
}
fn sample(j: &JobBudgetV1) -> (PinnedU64V1<'_>, PinnedU64V1<'_>, PinnedF64V1<'_>) {
    owners(j, &[0, 2, 2, 4], &[0, 3, 1, 2], &[2.0, -1.0, 3.0, 4.0])
}
fn input(operand: CscOperandV1, code: CscInputCodeV1) -> CscInputErrorV1 {
    CscInputErrorV1 {
        operand,
        code,
        index: None,
        column: None,
        raw_word: None,
        need: None,
        cap: None,
    }
}
fn structural(
    operand: CscOperandV1,
    code: CscInputCodeV1,
    index: u64,
    column: Option<u64>,
    raw: u64,
) -> CscErrorV1 {
    CscErrorV1::Input(CscInputErrorV1 {
        index: Some(index),
        column,
        raw_word: Some(raw),
        ..input(operand, code)
    })
}
fn counts(operand: CscOperandV1, code: CscInputCodeV1, need: u128, cap: u128) -> CscErrorV1 {
    CscErrorV1::Input(CscInputErrorV1 {
        need: Some(need),
        cap: Some(cap),
        ..input(operand, code)
    })
}
fn fail<T>(r: Result<T, CscErrorV1>, want: CscErrorV1) {
    assert_eq!(r.err().expect("expected refusal"), want)
}
fn ledger(
    code: C,
    dimension: Option<D>,
    layer: Option<L>,
    need: Option<u128>,
    cap: Option<u128>,
) -> CscErrorV1 {
    CscErrorV1::Ledger(E {
        code,
        dimension,
        layer,
        need,
        cap,
        requested_capacity: None,
        actual_capacity: None,
        policy_error: None,
    })
}
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| {
            p.replace(None);
        });
        TEST_RESERVE_EXTRA.with(|x| x.set(0));
    }
}
fn probe(f: impl FnMut(TestPoint) + 'static) -> Guard {
    TEST_PROBE.with(|p| {
        assert!(p.borrow().is_none());
        p.replace(Some(Box::new(f)));
    });
    Guard
}
type Log = Arc<Mutex<Vec<(TestPoint, u128, u64)>>>;
fn history(c: &ResourceContextV1) -> (Log, Guard) {
    let a = Arc::new(Mutex::new(Vec::new()));
    let b = a.clone();
    let c = c.clone();
    let g = probe(move |e| {
        let s = c.snapshot().unwrap();
        b.lock().unwrap().push((e, s.work_spent, s.payload_spent));
    });
    (a, g)
}
type Chunk = (CscScanPhase, u64, Option<u64>, u64, u128);
const SMALL: [Chunk; 7] = [
    (CscScanPhase::PointerChunk, 0, None, 4, 8),
    (CscScanPhase::ColumnEnd, 1, Some(0), 1, 1),
    (CscScanPhase::RowChunk, 0, Some(0), 2, 4),
    (CscScanPhase::ColumnEnd, 2, Some(1), 1, 1),
    (CscScanPhase::ColumnEnd, 3, Some(2), 1, 1),
    (CscScanPhase::RowChunk, 2, Some(2), 2, 4),
    (CscScanPhase::ValueChunk, 0, None, 4, 8),
];
fn trace(l: &[(TestPoint, u128, u64)], base: u128, p: u64, chunks: &[Chunk], final_view: bool) {
    let mut w = base;
    let mut want = Vec::new();
    for &(phase, index, column, elements, work) in chunks {
        want.push((
            TestPoint::CscBeforeChunk {
                phase,
                index,
                column,
                elements,
                work,
            },
            w,
            p,
        ));
        w += work;
        want.push((
            TestPoint::CscBeforeData {
                phase,
                index,
                column,
                elements,
                work,
            },
            w,
            p,
        ));
        for i in index..index + elements {
            want.push((
                TestPoint::CscActualRead {
                    phase,
                    index: i,
                    column,
                },
                w,
                p,
            ));
        }
        want.push((
            TestPoint::CscAfterChunk {
                phase,
                index,
                column,
                elements,
                work,
            },
            w,
            p,
        ));
    }
    if final_view {
        want.push((TestPoint::CscBeforeView, w, p));
    }
    assert_eq!(l, want);
}
fn only_work(c: &ResourceContextV1, mut before: ResourceContextSnapshotV1, w: u128) {
    before.work_spent += w;
    assert_eq!(c.snapshot().unwrap(), before);
}
#[test]
fn csc_resource_public_authority() {
    let l = lim(1000, 10000, 10000, 1);
    let c = ctx(l);
    let j = job(&c, l);
    let (p, r, v) = sample(&j);
    let before = c.snapshot().unwrap();
    assert_eq!(
        (
            before.committed_bytes,
            before.work_spent,
            before.payload_spent
        ),
        (96, 28, 96)
    );
    let refs = (
        Arc::strong_count(&p.owner.inner),
        Arc::strong_count(&r.owner.inner),
        Arc::strong_count(&v.owner.inner),
    );
    let (lg, g) = history(&c);
    {
        let view = j.validate_csc(shape(4, 3), &p, &r, &v, &z()).unwrap();
        let d = view.descriptor();
        assert_eq!(d.shape, shape(4, 3));
        assert_eq!(
            (
                d.logical_elements,
                d.nnz,
                d.logical_storage_bytes,
                d.distinct_backing_bytes
            ),
            (12, 4, 96, 96)
        );
        assert_eq!(
            (d.ptr_owner, d.row_owner, d.value_owner),
            (p.owner_id(), r.owner_id(), v.owner_id())
        );
        assert_eq!(
            (
                view.col_ptr().as_ptr(),
                view.row_idx().as_ptr(),
                view.values().as_ptr()
            ),
            (
                p.as_slice().as_ptr(),
                r.as_slice().as_ptr(),
                v.as_slice().as_ptr()
            )
        );
        assert_eq!(
            refs,
            (
                Arc::strong_count(&p.owner.inner),
                Arc::strong_count(&r.owner.inner),
                Arc::strong_count(&v.owner.inner)
            )
        );
        only_work(&c, before, 27);
    }
    drop(g);
    trace(&lg.lock().unwrap(), 28, 96, &SMALL, true);
    drop(p);
    drop(r);
    drop(v);
    let p = j.import_u64(&[0, 1, 3], &z()).unwrap().0;
    let v = j.import_f64(&[2.0, -1.0, 3.0], &z()).unwrap().0;
    let before = c.snapshot().unwrap();
    let d = j
        .validate_csc(shape(4, 2), &p, &p, &v, &z())
        .unwrap()
        .descriptor();
    assert_eq!(
        (
            d.logical_storage_bytes,
            d.distinct_backing_bytes,
            d.ptr_capacity_bytes,
            d.row_capacity_bytes,
            d.value_capacity_bytes
        ),
        (72, 48, 24, 24, 24)
    );
    assert_eq!(d.ptr_owner, d.row_owner);
    only_work(&c, before, 20);
    let q = j.import_u64(&[0, 1, 3], &z()).unwrap().0;
    let before = c.snapshot().unwrap();
    let d = j
        .validate_csc(shape(4, 2), &p, &q, &v, &z())
        .unwrap()
        .descriptor();
    assert_eq!(d.distinct_backing_bytes, 72);
    assert_ne!(d.ptr_owner, d.row_owner);
    only_work(&c, before, 20);
}
#[test]
fn csc_resource_public_metadata() {
    let c = ctx(lim(1000, 10000, 10000, 2));
    let j = job(&c, lim(1000, 10000, 10000, 1));
    let j2 = job(&c, lim(1000, 10000, 10000, 1));
    let (p, r, v) = sample(&j);
    let d = ctx(lim(1000, 10000, 10000, 1));
    let f = job(&d, lim(1000, 10000, 10000, 1));
    let (fp, _, _) = sample(&f);
    let before = c.snapshot().unwrap();
    fail(
        j.validate_csc(shape(0, u64::MAX), &fp, &r, &v, &AtomicBool::new(true)),
        ledger(C::Cancelled, None, None, None, None),
    );
    fail(
        j.validate_csc(shape(0, u64::MAX), &fp, &r, &v, &z()),
        CscErrorV1::Input(input(CscOperandV1::Pointer, CscInputCodeV1::ForeignContext)),
    );
    fail(
        j2.validate_csc(shape(0, u64::MAX), &p, &r, &v, &z()),
        CscErrorV1::Input(input(CscOperandV1::Pointer, CscInputCodeV1::WrongJob)),
    );
    fail(
        j.validate_csc(shape(0, u64::MAX), &p, &r, &v, &z()),
        counts(
            CscOperandV1::Pointer,
            CscInputCodeV1::CountOverflow,
            1u128 << 64,
            u64::MAX as u128,
        ),
    );
    fail(
        j.validate_csc(shape(4, 2), &p, &r, &v, &z()),
        counts(CscOperandV1::Pointer, CscInputCodeV1::Length, 3, 4),
    );
    fail(
        j.validate_csc(shape(1, 3), &p, &r, &v, &z()),
        counts(
            CscOperandV1::Shape,
            CscInputCodeV1::StoredExceedsLogical,
            4,
            3,
        ),
    );
    assert_eq!(c.snapshot().unwrap(), before);
    for (rows, cols, ptr, w) in [
        (u64::MAX, 2, vec![0; 3], 8),
        (0, 0, vec![0], 2),
        (0, 3, vec![0; 4], 11),
        (u64::MAX, 0, vec![0], 2),
    ] {
        let (p, r, v) = owners(&j, &ptr, &[], &[]);
        let before = c.snapshot().unwrap();
        let d = j
            .validate_csc(shape(rows, cols), &p, &r, &v, &z())
            .unwrap()
            .descriptor();
        assert_eq!(d.logical_elements, rows as u128 * cols as u128);
        only_work(&c, before, w);
    }
    let l = lim(1000, 54, 10000, 1);
    let c = ctx(l);
    let j = job(&c, l);
    let (p, r, v) = sample(&j);
    let before = c.snapshot().unwrap();
    fail(
        j.validate_csc(shape(4, 3), &p, &r, &v, &z()),
        ledger(
            C::WorkLimit,
            Some(D::WorkCredits),
            Some(L::Context),
            Some(55),
            Some(54),
        ),
    );
    assert_eq!(c.snapshot().unwrap(), before);
}
#[test]
fn csc_resource_public_failures() {
    use CscInputCodeV1 as I;
    use CscOperandV1 as O;
    let l = lim(1000, 10000, 10000, 1);
    for (ptr, row, val, o, code, i, col, raw, w) in [
        (
            [1, 2, 2, 4],
            [0, 3, 1, 2],
            [2.0, -1.0, 3.0, 4.0],
            O::Pointer,
            I::PointerStart,
            0,
            None,
            1,
            8,
        ),
        (
            [0, 5, 2, 4],
            [0, 3, 1, 2],
            [2.0, -1.0, 3.0, 4.0],
            O::Pointer,
            I::PointerRange,
            1,
            None,
            5,
            8,
        ),
        (
            [0, 3, 2, 4],
            [0, 3, 1, 2],
            [2.0, -1.0, 3.0, 4.0],
            O::Pointer,
            I::PointerOrder,
            2,
            None,
            2,
            8,
        ),
        (
            [0, 2, 2, 3],
            [0, 3, 1, 2],
            [2.0, -1.0, 3.0, 4.0],
            O::Pointer,
            I::PointerEnd,
            3,
            None,
            3,
            8,
        ),
        (
            [0, 2, 2, 4],
            [0, 3, 1, 4],
            [2.0, -1.0, 3.0, 4.0],
            O::RowIndex,
            I::RowRange,
            3,
            Some(2),
            4,
            19,
        ),
        (
            [0, 2, 2, 4],
            [0, 3, 2, 2],
            [2.0, -1.0, 3.0, 4.0],
            O::RowIndex,
            I::RowOrder,
            3,
            Some(2),
            2,
            19,
        ),
        (
            [0, 2, 2, 4],
            [0, 3, 1, 2],
            [2.0, -1.0, -0.0, 4.0],
            O::Values,
            I::ExplicitZero,
            2,
            None,
            0x8000000000000000,
            27,
        ),
    ] {
        let c = ctx(l);
        let j = job(&c, l);
        let (p, r, v) = owners(&j, &ptr, &row, &val);
        let before = c.snapshot().unwrap();
        let (lg, g) = history(&c);
        fail(
            j.validate_csc(shape(4, 3), &p, &r, &v, &z()),
            structural(o, code, i, col, raw),
        );
        drop(g);
        only_work(&c, before, w);
        let lg = lg.lock().unwrap();
        assert!(
            !lg.iter()
                .any(|(e, _, _)| matches!(e, TestPoint::CscBeforeView))
        );
        let phase = match o {
            O::Pointer => CscScanPhase::PointerChunk,
            O::RowIndex => CscScanPhase::RowChunk,
            _ => CscScanPhase::ValueChunk,
        };
        assert_eq!(
            lg.last(),
            Some(&(
                TestPoint::CscActualRead {
                    phase,
                    index: i,
                    column: col
                },
                28 + w,
                96
            ))
        );
    }
}
#[test]
fn csc_resource_public_chunks() {
    let l = lim(20000, 20000, 20000, 1);
    let c = ctx(l);
    let j = job(&c, l);
    let p = j.import_u64(&[0, 513], &z()).unwrap().0;
    let r = j.allocate_u64_progression(513, 0, 1, &z()).unwrap().0;
    let v = j.allocate_f64_fill(513, 2.0, &z()).unwrap().0;
    let before = c.snapshot().unwrap();
    let (lg, g) = history(&c);
    let view = j.validate_csc(shape(513, 1), &p, &r, &v, &z()).unwrap();
    drop(g);
    assert_eq!(view.descriptor().nnz, 513);
    only_work(&c, before, 2057);
    let chunks = [
        (CscScanPhase::PointerChunk, 0, None, 2, 4),
        (CscScanPhase::ColumnEnd, 1, Some(0), 1, 1),
        (CscScanPhase::RowChunk, 0, Some(0), 256, 512),
        (CscScanPhase::RowChunk, 256, Some(0), 256, 512),
        (CscScanPhase::RowChunk, 512, Some(0), 1, 2),
        (CscScanPhase::ValueChunk, 0, None, 256, 512),
        (CscScanPhase::ValueChunk, 256, None, 256, 512),
        (CscScanPhase::ValueChunk, 512, None, 1, 2),
    ];
    trace(
        &lg.lock().unwrap(),
        before.work_spent,
        before.payload_spent,
        &chunks,
        true,
    );
    drop(p);
    drop(r);
    drop(v);
    let (p, r, v) = owners(&j, &[0; 258], &[], &[]);
    let before = c.snapshot().unwrap();
    let (lg, g) = history(&c);
    let d = j
        .validate_csc(shape(1, 257), &p, &r, &v, &z())
        .unwrap()
        .descriptor();
    drop(g);
    assert_eq!(d.nnz, 0);
    only_work(&c, before, 773);
    let mut chunks = vec![
        (CscScanPhase::PointerChunk, 0, None, 256, 512),
        (CscScanPhase::PointerChunk, 256, None, 2, 4),
    ];
    chunks.extend((0..257).map(|i| (CscScanPhase::ColumnEnd, i + 1, Some(i), 1, 1)));
    trace(
        &lg.lock().unwrap(),
        before.work_spent,
        before.payload_spent,
        &chunks,
        true,
    );
}
#[test]
fn csc_resource_public_cancel_and_race() {
    let l = lim(1000, 10000, 10000, 1);
    let c = ctx(l);
    let j = job(&c, l);
    let (p, r, v) = sample(&j);
    for (pos, w) in [0, 8, 9, 13, 14, 15, 19].into_iter().enumerate() {
        let (phase, index, column, elements, work) = SMALL[pos];
        let before = c.snapshot().unwrap();
        let f = Arc::new(z());
        let f2 = f.clone();
        let target = TestPoint::CscBeforeChunk {
            phase,
            index,
            column,
            elements,
            work,
        };
        let g = probe(move |e| {
            if e == target {
                f2.store(true, Ordering::Release)
            }
        });
        fail(
            j.validate_csc(shape(4, 3), &p, &r, &v, &f),
            ledger(C::Cancelled, None, None, None, None),
        );
        drop(g);
        only_work(&c, before, w);
    }
    let before = c.snapshot().unwrap();
    let f = Arc::new(z());
    let f2 = f.clone();
    let g = probe(move |e| {
        if e == TestPoint::CscBeforeView {
            f2.store(true, Ordering::Release)
        }
    });
    fail(
        j.validate_csc(shape(4, 3), &p, &r, &v, &f),
        ledger(C::Cancelled, None, None, None, None),
    );
    drop(g);
    only_work(&c, before, 27);
    let c = ctx(lim(1000, 55, 10000, 2));
    let j = job(&c, lim(1000, 55, 10000, 1));
    let other = job(&c, lim(1000, 55, 10000, 1));
    let (p, r, v) = sample(&j);
    let b = Arc::new(Barrier::new(2));
    let b2 = b.clone();
    std::thread::scope(|s| {
        s.spawn(|| {
            b.wait();
            other.debit_work(19, &z()).unwrap();
            b.wait();
        });
        let g = probe(move |e| {
            if matches!(
                e,
                TestPoint::CscBeforeChunk {
                    phase: CscScanPhase::ColumnEnd,
                    index: 1,
                    ..
                }
            ) {
                b2.wait();
                b2.wait();
            }
        });
        fail(
            j.validate_csc(shape(4, 3), &p, &r, &v, &z()),
            ledger(
                C::WorkLimit,
                Some(D::WorkCredits),
                Some(L::Context),
                Some(56),
                Some(55),
            ),
        );
        drop(g);
    });
    assert_eq!(
        (
            c.snapshot().unwrap().work_spent,
            j.snapshot().unwrap().work_spent
        ),
        (55, 36)
    );
}
