// Independent actual generic CSC SpMV resource proof.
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
    x: &[f64],
) -> (
    PinnedU64V1<'j>,
    PinnedU64V1<'j>,
    PinnedF64V1<'j>,
    PinnedF64V1<'j>,
) {
    (
        j.import_u64(p, &z()).unwrap().0,
        j.import_u64(r, &z()).unwrap().0,
        j.import_f64(v, &z()).unwrap().0,
        j.import_f64(x, &z()).unwrap().0,
    )
}
fn sample(
    j: &JobBudgetV1,
) -> (
    PinnedU64V1<'_>,
    PinnedU64V1<'_>,
    PinnedF64V1<'_>,
    PinnedF64V1<'_>,
) {
    owners(
        j,
        &[0, 2, 2, 5],
        &[0, 3, 0, 1, 3],
        &[1.0, -1.0, 2.0, 1.0, -1.0],
        &[1.25, -2.5, 0.5],
    )
}
fn snap(c: &ResourceContextV1) -> (u64, u64, u128, u64) {
    let s = c.snapshot().unwrap();
    (
        s.committed_bytes,
        s.pending_bytes,
        s.work_spent,
        s.payload_spent,
    )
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
fn inp(operand: SpmvOperandV1, code: SpmvInputCodeV1, requested_bytes: u128) -> SpmvInputErrorV1 {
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
        requested_bytes,
        actual_capacity_bytes: None,
    }
}
fn fail<T>(r: Result<T, SpmvErrorV1>, want: SpmvErrorV1) {
    assert_eq!(r.err().expect("refusal"), want)
}
fn ledger(
    code: C,
    dim: Option<D>,
    layer: Option<L>,
    need: Option<u128>,
    cap: Option<u128>,
    req: Option<u64>,
    actual: Option<u64>,
) -> SpmvErrorV1 {
    SpmvErrorV1::Ledger(E {
        code,
        dimension: dim,
        layer,
        need,
        cap,
        requested_capacity: req,
        actual_capacity: actual,
        policy_error: None,
    })
}
fn cancel(req: u64, actual: Option<u64>) -> SpmvErrorV1 {
    ledger(C::Cancelled, None, None, None, None, Some(req), actual)
}
fn nonfinite(
    op: SpmvArithmeticOpV1,
    row: u64,
    column: u64,
    slot: u64,
    raw: u64,
    bytes: u64,
) -> SpmvErrorV1 {
    SpmvErrorV1::Input(SpmvInputErrorV1 {
        operation: Some(op),
        row: Some(row),
        column: Some(column),
        slot: Some(slot),
        raw_word: Some(raw),
        actual_capacity_bytes: Some(bytes),
        ..inp(
            SpmvOperandV1::Result,
            SpmvInputCodeV1::NonFinite,
            bytes as u128,
        )
    })
}
fn words(a: &PinnedF64V1<'_>) -> Vec<u64> {
    a.as_slice().iter().map(|v| v.to_bits()).collect()
}
fn receipt(y: &PinnedF64V1<'_>, r: F64AllocationReceiptV1, n: u64, cap: u64, w: u128) {
    assert_eq!(
        (
            r.owner,
            r.requested_elements,
            r.requested_bytes,
            r.actual_capacity_elements,
            r.actual_capacity_bytes,
            r.initialized_elements,
            r.work_credits
        ),
        (y.owner_id(), n, 8 * n, cap, 8 * cap, n, w)
    );
}
fn data(e: TestPoint) -> bool {
    matches!(
        e,
        TestPoint::SpmvBeforeInit { .. }
            | TestPoint::SpmvBeforeInitData { .. }
            | TestPoint::SpmvAfterInit { .. }
            | TestPoint::SpmvBeforeColumn { .. }
            | TestPoint::SpmvBeforeColumnData { .. }
            | TestPoint::SpmvAfterColumnRead { .. }
            | TestPoint::SpmvBeforeEntries { .. }
            | TestPoint::SpmvBeforeEntriesData { .. }
            | TestPoint::SpmvAfterEntries { .. }
            | TestPoint::SpmvNonFinite { .. }
            | TestPoint::ActualSpmvInit { .. }
            | TestPoint::ActualSpmvX { .. }
            | TestPoint::ActualSpmvPtr { .. }
            | TestPoint::ActualSpmvRow { .. }
            | TestPoint::ActualSpmvValue { .. }
            | TestPoint::ActualSpmvOutputRead { .. }
            | TestPoint::ActualSpmvOutputWrite { .. }
    )
}
#[test]
fn spmv_resource_public_generic() {
    let (a, b) = spmv_native::actual_spmv_roles();
    assert!(a <= 4096 && b <= 4096);
    eprintln!("SPMV_ACTUAL_METADATA preflight={a} compute={b}");
    let l = lim(1000, 10000, 10000, 1);
    let c = ctx(l);
    let j = job(&c, l);
    let (p, r, v, x) = sample(&j);
    let m = j.validate_csc(shape(4, 3), &p, &r, &v, &z()).unwrap();
    assert_eq!(snap(&c), (136, 0, 73, 136));
    let refs = (
        Arc::strong_count(&p.owner.inner),
        Arc::strong_count(&r.owner.inner),
        Arc::strong_count(&v.owner.inner),
        Arc::strong_count(&x.owner.inner),
    );
    let (lg, g) = history(&c);
    let (y, rc) = j.spmv_csc(&m, &x, &z()).unwrap();
    drop(g);
    receipt(&y, rc, 4, 4, 50);
    assert_eq!(
        words(&y),
        [2.25f64.to_bits(), 0.5f64.to_bits(), 0, (-1.75f64).to_bits()]
    );
    assert_eq!(snap(&c), (168, 0, 123, 136));
    assert_eq!(
        refs,
        (
            Arc::strong_count(&p.owner.inner),
            Arc::strong_count(&r.owner.inner),
            Arc::strong_count(&v.owner.inner),
            Arc::strong_count(&x.owner.inner)
        )
    );
    let lg = lg.lock().unwrap();
    let mut ex = Vec::new();
    let mut w = 73;
    let pay = 136;
    ex.push((
        TestPoint::SpmvBeforeInit {
            start: 0,
            elems: 4,
            work: 4,
        },
        w,
        pay,
    ));
    w += 4;
    for e in [
        TestPoint::SpmvBeforeInitData {
            start: 0,
            elems: 4,
            work: 4,
        },
        TestPoint::ActualSpmvInit { start: 0, elems: 4 },
        TestPoint::SpmvAfterInit {
            start: 0,
            elems: 4,
            work: 4,
        },
    ] {
        ex.push((e, w, pay));
    }
    for (column, start, end, x_word) in [
        (0, 0, 2, 1.25f64.to_bits()),
        (1, 2, 2, (-2.5f64).to_bits()),
        (2, 2, 5, 0.5f64.to_bits()),
    ] {
        ex.push((TestPoint::SpmvBeforeColumn { column, work: 2 }, w, pay));
        w += 2;
        for e in [
            TestPoint::SpmvBeforeColumnData { column, work: 2 },
            TestPoint::ActualSpmvX { column },
            TestPoint::ActualSpmvPtr { index: column + 1 },
            TestPoint::SpmvAfterColumnRead {
                column,
                start,
                end,
                x_word,
            },
        ] {
            ex.push((e, w, pay));
        }
        if start < end {
            let work = (end - start) as u128 * 8;
            let entries = end - start;
            let first_slot = start;
            ex.push((
                TestPoint::SpmvBeforeEntries {
                    column,
                    first_slot,
                    entries,
                    work,
                },
                w,
                pay,
            ));
            w += work;
            ex.push((
                TestPoint::SpmvBeforeEntriesData {
                    column,
                    first_slot,
                    entries,
                    work,
                },
                w,
                pay,
            ));
            for slot in start..end {
                let row = [0, 3, 0, 1, 3][slot as usize];
                for e in [
                    TestPoint::ActualSpmvRow { slot },
                    TestPoint::ActualSpmvValue { slot },
                    TestPoint::ActualSpmvOutputRead { row, slot },
                    TestPoint::ActualSpmvOutputWrite { row, slot },
                ] {
                    ex.push((e, w, pay));
                }
            }
            ex.push((
                TestPoint::SpmvAfterEntries {
                    column,
                    first_slot,
                    entries,
                    work,
                },
                w,
                pay,
            ));
        }
    }
    let got: Vec<_> = lg.iter().filter(|(e, _, _)| data(*e)).copied().collect();
    assert_eq!(got, ex);
    assert!(lg.contains(&(
        TestPoint::F64AfterNative {
            requested_elements: 4,
            requested_bytes: 32,
            actual_capacity_elements: 4,
            actual_capacity_bytes: 32,
            ptr: y.as_slice().as_ptr() as usize
        },
        73,
        136
    )));
    assert!(!lg.iter().any(|(e, _, _)| matches!(
        e,
        TestPoint::CscActualRead { .. }
            | TestPoint::F64BeforeChunk { .. }
            | TestPoint::U64AfterNative { .. }
    )));
    let (y2, rc) = j.spmv_csc(&m, &x, &z()).unwrap();
    receipt(&y2, rc, 4, 4, 50);
    assert_ne!(y.owner_id(), y2.owner_id());
    assert_eq!(words(&y), words(&y2));
    assert_eq!(m.col_ptr(), [0, 2, 2, 5]);
    assert_eq!(m.row_idx(), [0, 3, 0, 1, 3]);
    assert_eq!(m.values(), [1.0, -1.0, 2.0, 1.0, -1.0]);
}
#[test]
fn spmv_resource_public_alias_and_empty() {
    let l = lim(1000, 10000, 10000, 1);
    let c = ctx(l);
    let j = job(&c, l);
    let p = j.import_u64(&[0, 1, 2], &z()).unwrap().0;
    let r = j.import_u64(&[0, 1], &z()).unwrap().0;
    let v = j.import_f64(&[2.0, -3.0], &z()).unwrap().0;
    let m = j.validate_csc(shape(2, 2), &p, &r, &v, &z()).unwrap();
    assert_eq!(snap(&c).0, 56);
    let (y, rc) = j.spmv_csc(&m, &v, &z()).unwrap();
    receipt(&y, rc, 2, 2, 22);
    assert_eq!(y.as_slice(), [4.0, 9.0]);
    assert_eq!(snap(&c).0, 72);
    drop(y);
    drop(p);
    drop(r);
    drop(v);
    for (rows, cols, w) in [(0, 3, 6), (4, 0, 4)] {
        let (p, r, v, x) = owners(
            &j,
            &vec![0; cols as usize + 1],
            &[],
            &[],
            &vec![1.25; cols as usize],
        );
        let m = j.validate_csc(shape(rows, cols), &p, &r, &v, &z()).unwrap();
        let (y, rc) = j.spmv_csc(&m, &x, &z()).unwrap();
        receipt(&y, rc, rows, rows, w);
        assert!(words(&y).iter().all(|v| *v == 0));
    }
}
#[test]
fn spmv_resource_public_admission() {
    let l = lim(1000, 10000, 10000, 2);
    let c = ctx(l);
    let j = job(&c, lim(1000, 10000, 10000, 1));
    let other = job(&c, lim(1000, 10000, 10000, 1));
    let (p, r, v, x) = sample(&j);
    let m = j.validate_csc(shape(4, 3), &p, &r, &v, &z()).unwrap();
    let before = c.snapshot().unwrap();
    fail(
        other.spmv_csc(&m, &x, &AtomicBool::new(true)),
        cancel(32, None),
    );
    fail(
        other.spmv_csc(&m, &x, &z()),
        SpmvErrorV1::Input(inp(SpmvOperandV1::Matrix, SpmvInputCodeV1::WrongJob, 32)),
    );
    assert_eq!(c.snapshot().unwrap(), before);
    let short = j.allocate_f64_fill(2, 1.0, &z()).unwrap().0;
    fail(
        j.spmv_csc(&m, &short, &z()),
        SpmvErrorV1::Input(SpmvInputErrorV1 {
            need: Some(3),
            cap: Some(2),
            ..inp(SpmvOperandV1::Vector, SpmvInputCodeV1::Length, 32)
        }),
    );
    drop(short);
    drop(p);
    drop(r);
    drop(v);
    drop(x);
    let (p, r, v, x) = owners(&j, &[0], &[], &[], &[]);
    let m = j
        .validate_csc(shape(u64::MAX, 0), &p, &r, &v, &z())
        .unwrap();
    fail(
        j.spmv_csc(&m, &x, &z()),
        ledger(
            C::Representation,
            Some(D::ResidentBytes),
            None,
            Some(u64::MAX as u128 * 8),
            Some(isize::MAX as u128),
            None,
            None,
        ),
    );
    for (r_cap, w_cap, code, dim, need, cap) in [
        (167, 10000, C::ResidentLimit, D::ResidentBytes, 168, 167),
        (1000, 122, C::WorkLimit, D::WorkCredits, 123, 122),
    ] {
        let l = lim(r_cap, w_cap, 10000, 1);
        let c = ctx(l);
        let j = job(&c, l);
        let (p, r, v, x) = sample(&j);
        let m = j.validate_csc(shape(4, 3), &p, &r, &v, &z()).unwrap();
        let before = c.snapshot().unwrap();
        fail(
            j.spmv_csc(&m, &x, &z()),
            ledger(
                code,
                Some(dim),
                Some(L::Context),
                Some(need),
                Some(cap),
                Some(32),
                None,
            ),
        );
        assert_eq!(c.snapshot().unwrap(), before);
    }
}
#[test]
fn spmv_resource_public_nonfinite() {
    for (i, paid, raw) in [
        (0, 2563, 0x7ff0000000000000),
        (260, 4611, 0x7ff0000000000000),
        (512, 4619, 0xfff0000000000000),
    ] {
        let l = lim(20000, 20000, 20000, 1);
        let c = ctx(l);
        let j = job(&c, l);
        let p = j.import_u64(&[0, 513], &z()).unwrap().0;
        let r = j.allocate_u64_progression(513, 0, 1, &z()).unwrap().0;
        let mut val = [1.25; 513];
        val[i as usize] = if i == 512 { -f64::MAX } else { f64::MAX };
        let v = j.import_f64(&val, &z()).unwrap().0;
        let x = j.allocate_f64_fill(1, 2.0, &z()).unwrap().0;
        let m = j.validate_csc(shape(513, 1), &p, &r, &v, &z()).unwrap();
        let before = snap(&c);
        let (lg, g) = history(&c);
        fail(
            j.spmv_csc(&m, &x, &z()),
            nonfinite(SpmvArithmeticOpV1::Product, i, 0, i, raw, 4104),
        );
        drop(g);
        assert_eq!(snap(&c), (before.0, 0, before.2 + paid, before.3));
        let lg = lg.lock().unwrap();
        assert!(lg.contains(&(
            TestPoint::SpmvNonFinite {
                op: SpmvArithmeticOpV1::Product,
                row: i,
                column: 0,
                slot: i,
                raw_word: raw,
                paid_chunk_work: if i == 512 { 8 } else { 2048 }
            },
            before.2 + paid,
            before.3
        )));
        let reads: Vec<_> = lg
            .iter()
            .filter_map(|(e, _, _)| {
                if let TestPoint::ActualSpmvRow { slot } = e {
                    Some(*slot)
                } else {
                    None
                }
            })
            .collect();
        let yr: Vec<_> = lg
            .iter()
            .filter_map(|(e, _, _)| {
                if let TestPoint::ActualSpmvOutputRead { slot, .. } = e {
                    Some(*slot)
                } else {
                    None
                }
            })
            .collect();
        let yw: Vec<_> = lg
            .iter()
            .filter_map(|(e, _, _)| {
                if let TestPoint::ActualSpmvOutputWrite { slot, .. } = e {
                    Some(*slot)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(reads, (0..=i).collect::<Vec<_>>());
        assert_eq!(yr, (0..i).collect::<Vec<_>>());
        assert_eq!(yw, yr);
    }
    for (value, raw) in [
        (f64::MAX, 0x7ff0000000000000),
        (-f64::MAX, 0xfff0000000000000),
    ] {
        let l = lim(1000, 10000, 10000, 1);
        let c = ctx(l);
        let j = job(&c, l);
        let (p, r, v, x) = owners(&j, &[0, 1, 2], &[0, 0], &[value, value], &[1.0, 1.0]);
        let m = j.validate_csc(shape(1, 2), &p, &r, &v, &z()).unwrap();
        let before = snap(&c);
        let (lg, g) = history(&c);
        fail(
            j.spmv_csc(&m, &x, &z()),
            nonfinite(SpmvArithmeticOpV1::Add, 0, 1, 1, raw, 8),
        );
        drop(g);
        assert_eq!(snap(&c), (before.0, 0, before.2 + 21, before.3));
        let lg = lg.lock().unwrap();
        assert!(lg.contains(&(
            TestPoint::SpmvNonFinite {
                op: SpmvArithmeticOpV1::Add,
                row: 0,
                column: 1,
                slot: 1,
                raw_word: raw,
                paid_chunk_work: 8
            },
            before.2 + 21,
            before.3
        )));
        assert!(
            lg.iter()
                .any(|(e, _, _)| *e == TestPoint::ActualSpmvOutputRead { row: 0, slot: 1 })
        );
        assert!(
            !lg.iter()
                .any(|(e, _, _)| *e == TestPoint::ActualSpmvOutputWrite { row: 0, slot: 1 })
        );
    }
}
#[test]
fn spmv_resource_public_capacity_race() {
    for cap in [184, 200] {
        let l = lim(cap, 10000, 10000, 1);
        let c = ctx(l);
        let j = job(&c, l);
        let (p, r, v, x) = sample(&j);
        let m = j.validate_csc(shape(4, 3), &p, &r, &v, &z()).unwrap();
        TEST_RESERVE_EXTRA.with(|q| q.set(4));
        let f = Arc::new(z());
        let f2 = f.clone();
        let cc = c.clone();
        let seen = Arc::new(AtomicBool::new(false));
        let seen2 = seen.clone();
        let g = probe(move |e| {
            if cap == 184 && matches!(e, TestPoint::F64AfterNative { .. }) {
                f2.store(true, Ordering::Release)
            }
            if cap == 184 && e == (TestPoint::AfterVecDrop { owner: None }) {
                assert_eq!(snap(&cc), (136, 32, 73, 136));
                seen2.store(true, Ordering::Release);
            }
        });
        let result = j.spmv_csc(&m, &x, &f);
        if cap == 184 {
            fail(
                result,
                ledger(
                    C::ResidentLimit,
                    Some(D::ResidentBytes),
                    Some(L::Context),
                    Some(200),
                    Some(184),
                    Some(32),
                    Some(64),
                ),
            );
            assert!(seen.load(Ordering::Acquire));
            assert_eq!(snap(&c), (136, 0, 73, 136));
        } else {
            let (y, rc) = result.unwrap();
            receipt(&y, rc, 4, 8, 50);
            assert_eq!(snap(&c).0, 200);
        }
        drop(g);
    }
    let c = ctx(lim(1000, 123, 10000, 2));
    let j = job(&c, lim(1000, 123, 10000, 1));
    let other = job(&c, lim(1000, 123, 10000, 1));
    let (p, r, v, x) = sample(&j);
    let m = j.validate_csc(shape(4, 3), &p, &r, &v, &z()).unwrap();
    let b = Arc::new(Barrier::new(2));
    let b2 = b.clone();
    std::thread::scope(|s| {
        s.spawn(|| {
            b.wait();
            other.debit_work(28, &z()).unwrap();
            b.wait();
        });
        let g = probe(move |e| {
            if e == (TestPoint::SpmvBeforeColumn { column: 1, work: 2 }) {
                b2.wait();
                b2.wait();
            }
        });
        fail(
            j.spmv_csc(&m, &x, &z()),
            ledger(
                C::WorkLimit,
                Some(D::WorkCredits),
                Some(L::Context),
                Some(125),
                Some(123),
                Some(32),
                Some(32),
            ),
        );
        drop(g);
    });
    assert_eq!(snap(&c), (136, 0, 123, 136));
    assert_eq!(j.snapshot().unwrap().work_spent, 95);
}
#[test]
fn spmv_resource_public_cancel() {
    let cuts = [
        (TestPoint::AfterReservation, 0, None),
        (TestPoint::AfterMaterialization, 0, Some(32)),
        (
            TestPoint::SpmvBeforeInit {
                start: 0,
                elems: 4,
                work: 4,
            },
            0,
            Some(32),
        ),
        (
            TestPoint::SpmvBeforeColumn { column: 0, work: 2 },
            4,
            Some(32),
        ),
        (
            TestPoint::SpmvBeforeEntries {
                column: 0,
                first_slot: 0,
                entries: 2,
                work: 16,
            },
            6,
            Some(32),
        ),
        (
            TestPoint::SpmvBeforeColumn { column: 1, work: 2 },
            22,
            Some(32),
        ),
        (
            TestPoint::SpmvBeforeColumn { column: 2, work: 2 },
            24,
            Some(32),
        ),
        (
            TestPoint::SpmvBeforeEntries {
                column: 2,
                first_slot: 2,
                entries: 3,
                work: 24,
            },
            26,
            Some(32),
        ),
        (
            TestPoint::SpmvBeforeInitData {
                start: 0,
                elems: 4,
                work: 4,
            },
            4,
            Some(32),
        ),
        (
            TestPoint::SpmvBeforeEntriesData {
                column: 0,
                first_slot: 0,
                entries: 2,
                work: 16,
            },
            22,
            Some(32),
        ),
        (TestPoint::BeforeOwnerShell, 50, Some(32)),
        (TestPoint::BeforeCommit, 50, Some(32)),
    ];
    for (cut, paid, actual) in cuts {
        let l = lim(1000, 10000, 10000, 1);
        let c = ctx(l);
        let j = job(&c, l);
        let (p, r, v, x) = sample(&j);
        let m = j.validate_csc(shape(4, 3), &p, &r, &v, &z()).unwrap();
        let f = Arc::new(z());
        let f2 = f.clone();
        let g = probe(move |e| {
            if e == cut {
                f2.store(true, Ordering::Release)
            }
        });
        fail(j.spmv_csc(&m, &x, &f), cancel(32, actual));
        drop(g);
        assert_eq!(snap(&c), (136, 0, 73 + paid, 136));
    }
}

#[test]
fn spmv_resource_public_adaptive_and_parallel() {
    use crate::resource_context_v1::{EnvironmentFactsV1 as Facts, ResourceFactV1 as Fact};
    let fact = |id, host| Facts {
        observation_id: id,
        address_remaining: Fact::Known(host),
        process_group_remaining: Fact::NotApplicable,
        commit_remaining: Fact::NotApplicable,
        physical_available: Fact::NotApplicable,
        disk_available: Fact::Known(100),
        workers_available: Fact::Known(2),
    };
    let l = lim(1000, 10000, 10000, 2);
    let mut s = slots();
    s.owners = 5;
    let base = quote_resource_context_v1(ResourceRequestV1::ExplicitV1(l), s)
        .unwrap()
        .metadata
        .metadata_bytes
        - 1280;
    let c = create_resource_context_v1(
        ResourceRequestV1::AdaptiveLocalV1 {
            ceilings: l,
            host_headroom: 0,
            disk_headroom: 0,
            facts: fact(1, base + 1448),
        },
        s,
        &z(),
    )
    .unwrap();
    let retained = {
        let j = job(&c, lim(1000, 10000, 10000, 1));
        let (p, r, v, x) = sample(&j);
        let m = j.validate_csc(shape(4, 3), &p, &r, &v, &z()).unwrap();
        assert_eq!(c.snapshot().unwrap().host_epoch_materialized, base + 1160);
        TEST_RESERVE_EXTRA.with(|q| q.set(4));
        let f = Arc::new(z());
        let f2 = f.clone();
        let cc = c.clone();
        let seen = Arc::new(AtomicBool::new(false));
        let seen2 = seen.clone();
        let g = probe(move |e| {
            if matches!(e, TestPoint::F64AfterNative { .. }) {
                f2.store(true, Ordering::Release)
            }
            if e == (TestPoint::AfterVecDrop { owner: None }) {
                let ss = cc.snapshot().unwrap();
                assert_eq!(
                    (ss.committed_bytes, ss.pending_bytes, ss.pressure_unknown),
                    (136, 32, true)
                );
                seen2.store(true, Ordering::Release);
            }
        });
        fail(
            j.spmv_csc(&m, &x, &f),
            ledger(
                C::HeadroomLimit,
                Some(D::HostAdditionalBytes),
                Some(L::Observed),
                Some((base + 1480) as u128),
                Some((base + 1448) as u128),
                Some(32),
                Some(64),
            ),
        );
        drop(g);
        assert!(seen.load(Ordering::Acquire));
        (p.share(), r.share(), v.share(), x.share())
    };
    for (id, cut, epoch) in [
        (2, TestPoint::BeforeOwnerShell, 64),
        (3, TestPoint::BeforeCommit, 320),
    ] {
        c.refresh_observation_v1(fact(id, 320), &z()).unwrap();
        let j = job(&c, lim(1000, 10000, 10000, 1));
        let p = j.pin_u64(&retained.0, &z()).unwrap();
        let r = j.pin_u64(&retained.1, &z()).unwrap();
        let v = j.pin_f64(&retained.2, &z()).unwrap();
        let x = j.pin_f64(&retained.3, &z()).unwrap();
        let m = j.validate_csc(shape(4, 3), &p, &r, &v, &z()).unwrap();
        let f = Arc::new(z());
        let f2 = f.clone();
        let cc = c.clone();
        let saw = Arc::new(AtomicBool::new(false));
        let saw2 = saw.clone();
        TEST_RESERVE_EXTRA.with(|q| q.set(4));
        let g = probe(move |e| {
            if e == cut {
                f2.store(true, Ordering::Release)
            }
            if let TestPoint::AfterVecDrop { owner } = e {
                assert_eq!(owner.is_some(), cut == TestPoint::BeforeCommit);
                let ss = cc.snapshot().unwrap();
                assert_eq!(
                    (
                        ss.committed_bytes,
                        ss.pending_bytes,
                        ss.host_epoch_materialized
                    ),
                    (136, 64, epoch)
                );
                saw2.store(true, Ordering::Release);
            }
        });
        fail(j.spmv_csc(&m, &x, &f), cancel(32, Some(64)));
        drop(g);
        assert!(saw.load(Ordering::Acquire));
        assert_eq!(c.snapshot().unwrap().host_epoch_materialized, epoch);
    }
    drop(retained);
    assert_eq!(snap(&c).0, 0);
    let l = lim(168, 10000, 10000, 1);
    let c = ctx(l);
    let j = job(&c, l);
    let (p, r, v, x) = sample(&j);
    let m = j.validate_csc(shape(4, 3), &p, &r, &v, &z()).unwrap();
    let b = Arc::new(Barrier::new(2));
    let b2 = b.clone();
    std::thread::scope(|s| {
        s.spawn(|| {
            b.wait();
            fail(
                j.spmv_csc(&m, &x, &z()),
                ledger(
                    C::ResidentLimit,
                    Some(D::ResidentBytes),
                    Some(L::Context),
                    Some(200),
                    Some(168),
                    Some(32),
                    None,
                ),
            );
            b.wait();
        });
        let g = probe(move |e| {
            if e == TestPoint::AfterReservation {
                b2.wait();
                b2.wait();
            }
        });
        let (y, rc) = j.spmv_csc(&m, &x, &z()).unwrap();
        drop(g);
        receipt(&y, rc, 4, 4, 50);
        assert_eq!(snap(&c), (168, 0, 123, 136));
    });
}
