// Independent actual native F64 resource fixtures.
#![allow(clippy::result_large_err)]
use super::*;
use crate::resource_context_v1::{EnvironmentFactsV1 as Facts, ResourceFactV1 as Fact};
use std::sync::Barrier;
fn lim(r: u64, w: u128, k: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: 100,
        disk_bytes: 100,
        workers: k,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 4,
        reservations: 4,
        pins: 8,
        metadata_bytes: u64::MAX,
    }
}
fn z() -> AtomicBool {
    AtomicBool::new(false)
}
fn ctx(l: ResourceLimitsV1) -> ResourceContextV1 {
    create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &z()).unwrap()
}
fn job(c: &ResourceContextV1, l: ResourceLimitsV1) -> JobBudgetV1 {
    c.open_job(l, &z()).unwrap()
}
fn rg(offset: u64, len: u64) -> F64ElementRangeV1 {
    F64ElementRangeV1 { offset, len }
}
fn p(offset: u64, len: u64, value: f64) -> ScalarF64PatchV1 {
    ScalarF64PatchV1 { offset, len, value }
}
fn fill(j: &JobBudgetV1, n: u64, v: f64) -> PinnedF64V1<'_> {
    j.allocate_f64_fill(n, v, &z()).unwrap().0
}
fn words(x: &PinnedF64V1<'_>) -> Vec<u64> {
    x.as_slice().iter().map(|v| v.to_bits()).collect()
}
fn bounded(
    code: C,
    dimension: D,
    layer: Option<L>,
    need: u128,
    cap: u128,
    req: Option<u64>,
    actual: Option<u64>,
) -> F64ErrorV1 {
    F64ErrorV1::Ledger(E {
        code,
        dimension: Some(dimension),
        layer,
        need: Some(need),
        cap: Some(cap),
        requested_capacity: req,
        actual_capacity: actual,
        policy_error: None,
    })
}
fn cancelled(req: u64, actual: Option<u64>) -> F64ErrorV1 {
    F64ErrorV1::Ledger(E {
        code: C::Cancelled,
        dimension: None,
        layer: None,
        need: None,
        cap: None,
        requested_capacity: Some(req),
        actual_capacity: actual,
        policy_error: None,
    })
}
fn inp(operand: F64InputOperandV1, code: F64InputCodeV1, req: u128) -> F64InputErrorV1 {
    F64InputErrorV1 {
        operand,
        code,
        need: None,
        cap: None,
        index: None,
        raw_word: None,
        requested_bytes: req,
        actual_capacity_bytes: None,
    }
}
fn err<T>(r: Result<T, F64ErrorV1>, e: F64ErrorV1) {
    assert_eq!(r.err().expect("refusal"), e)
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
type Log = Arc<Mutex<Vec<(TestPoint, u128)>>>;
fn log(c: &ResourceContextV1) -> (Log, Guard) {
    let l = Arc::new(Mutex::new(Vec::new()));
    let a = l.clone();
    let c = c.clone();
    let g = probe(move |p| {
        a.lock()
            .unwrap()
            .push((p, c.snapshot().unwrap().work_spent))
    });
    (l, g)
}
fn snap(c: &ResourceContextV1) -> (u64, u64, u128) {
    let s = c.snapshot().unwrap();
    (s.committed_bytes, s.pending_bytes, s.work_spent)
}
fn assert_receipt(x: &PinnedF64V1<'_>, r: F64AllocationReceiptV1, n: u64, cap: u64, w: u128) {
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
        (x.owner_id(), n, 8 * n, cap, 8 * cap, n, w)
    );
    assert_eq!(
        (x.len(), x.capacity_elements(), x.capacity_bytes()),
        (n, cap, cap * 8)
    );
    assert_eq!(x.descriptor().shape, [n, 1]);
    assert_eq!(x.descriptor().logical_elements, n);
}
fn observe_native(l: &[(TestPoint, u128)], x: &PinnedF64V1<'_>, n: u64, c: u64) {
    let native: Vec<_> = l
        .iter()
        .filter_map(|(e, _)| {
            if let TestPoint::F64AfterNative {
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            } = e
            {
                Some((
                    *requested_elements,
                    *requested_bytes,
                    *actual_capacity_elements,
                    *actual_capacity_bytes,
                    *ptr,
                ))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        native,
        [(n, n * 8, c, c * 8, x.as_slice().as_ptr() as usize)]
    );
    assert!(!l.iter().any(|(e, _)| matches!(
        e,
        TestPoint::BeforeZeroWrite { .. }
            | TestPoint::BeforeCopyPatchWrite { .. }
            | TestPoint::AfterNative { .. }
    )));
}
type Trace = (F64ChunkKind, u64, u64, Option<u64>, u128);
fn trace(l: &[(TestPoint, u128)], base: u128, expected: &[Trace]) {
    let mut got = Vec::new();
    let mut paid = base;
    for &(kind, output_offset, elements, source_offset, work) in expected {
        got.push((
            TestPoint::F64BeforeChunk {
                kind,
                output_offset,
                elements,
                source_offset,
                work,
            },
            paid,
        ));
        paid += work;
        got.push((
            TestPoint::F64BeforeData {
                kind,
                output_offset,
                elements,
                source_offset,
                work,
            },
            paid,
        ));
        got.push((
            TestPoint::F64AfterChunk {
                kind,
                output_offset,
                elements,
                source_offset,
                work,
            },
            paid,
        ));
    }
    let observed: Vec<_> = l
        .iter()
        .filter(|(e, _)| {
            matches!(
                e,
                TestPoint::F64BeforeChunk { .. }
                    | TestPoint::F64BeforeData { .. }
                    | TestPoint::F64AfterChunk { .. }
            )
        })
        .cloned()
        .collect();
    assert_eq!(observed, got);
    let mut physical = Vec::new();
    let mut paid = base;
    for &(kind, offset, len, source, w) in expected {
        paid += w;
        if kind == F64ChunkKind::Scale {
            for i in offset..offset + len {
                physical.push((TestPoint::ActualF64Read { index: i }, paid));
                physical.push((TestPoint::ActualF64Push { index: i }, paid));
            }
        } else {
            physical.push((
                TestPoint::ActualF64Bulk {
                    kind,
                    offset,
                    len,
                    source,
                },
                paid,
            ));
        }
    }
    let actual: Vec<_> = l
        .iter()
        .filter(|(e, _)| {
            matches!(
                e,
                TestPoint::ActualF64Read { .. }
                    | TestPoint::ActualF64Push { .. }
                    | TestPoint::ActualF64Bulk { .. }
            )
        })
        .cloned()
        .collect();
    assert_eq!(actual, physical);
}
const COPY: [Trace; 5] = [
    (F64ChunkKind::Copy, 0, 256, Some(17), 512),
    (F64ChunkKind::Copy, 256, 1, Some(273), 2),
    (F64ChunkKind::Patch, 257, 256, None, 256),
    (F64ChunkKind::Patch, 513, 1, None, 1),
    (F64ChunkKind::Copy, 514, 256, Some(531), 512),
];
#[test]
fn f64_resource_public_shared_owner() {
    let (owner, typed) = f64_native::resource_actual_typed_roles();
    assert!(owner <= 256 && typed <= 4096);
    let (byte_owner, byte_role, source_bind, refresh) = resource_actual_common_roles();
    assert!(byte_owner <= 256 && byte_role <= 4096 && source_bind <= 4096 && refresh <= 4096);
    eprintln!(
        "F64_ACTUAL_METADATA typed={typed} owner={owner} byte_role={byte_role} source_bind={source_bind} refresh={refresh}"
    );
    let l = lim(4096, 10000, 1);
    let c = ctx(l);
    let j = job(&c, l);
    let b = j.allocate_zeroed(7, &z()).unwrap().0;
    let (x, r) = j.allocate_f64_fill(7, -0.0, &z()).unwrap();
    assert_receipt(&x, r, 7, 7, 7);
    assert_ne!(b.owner_id(), x.owner_id());
    assert_eq!(words(&x), [0x8000000000000000; 7]);
    assert_eq!(snap(&c), (63, 0, 14));
    let mut x = x;
    for (i, v) in [
        1.25,
        -2.5,
        -0.0,
        0.0,
        f64::from_bits(1),
        f64::from_bits(0x8000000000000001),
        3.5,
    ]
    .into_iter()
    .enumerate()
    {
        let (y, r) = j
            .copy_f64_with_patch(&x, rg(0, 7), p(i as u64, 1, v), &z())
            .unwrap();
        assert_receipt(&y, r, 7, 7, 13);
        drop(x);
        x = y;
    }
    let a = x.share();
    let weak = Arc::downgrade(&a.inner);
    let dup = j.pin_f64(&a, &z()).unwrap();
    assert!(a.same_owner(&dup.share()));
    assert_eq!(snap(&c), (63, 0, 105));
    let old = words(&x);
    let ptr = x.as_slice().as_ptr();
    let (log, g) = log(&c);
    let (y, r) = j
        .copy_f64_with_patch(&x, rg(1, 5), p(2, 2, -0.0), &z())
        .unwrap();
    drop(g);
    assert_receipt(&y, r, 5, 5, 8);
    let log = log.lock().unwrap();
    observe_native(&log, &y, 5, 5);
    trace(
        &log,
        105,
        &[
            (F64ChunkKind::Copy, 0, 2, Some(1), 4),
            (F64ChunkKind::Patch, 2, 2, None, 2),
            (F64ChunkKind::Copy, 4, 1, Some(5), 2),
        ],
    );
    assert_eq!(
        words(&y),
        [
            (-2.5f64).to_bits(),
            0x8000000000000000,
            0x8000000000000000,
            0x8000000000000000,
            0x8000000000000001
        ]
    );
    assert_eq!(x.as_slice().as_ptr(), ptr);
    assert_eq!(words(&x), old);
    assert_eq!(snap(&c), (103, 0, 113));
    drop(dup);
    drop(x);
    assert!(weak.upgrade().is_some());
    drop(a);
    assert!(weak.upgrade().is_none());
    drop(y);
    drop(b);
    assert_eq!(snap(&c), (0, 0, 113));
    let (x, r) = j.allocate_f64_fill(0, -0.0, &z()).unwrap();
    assert_receipt(&x, r, 0, 0, 0);
    assert!(x.is_empty());
}
#[test]
fn f64_resource_public_chunks() {
    let l = lim(40000, 20000, 1);
    let c = ctx(l);
    let j = job(&c, l);
    let x = fill(&j, 1024, 1.25);
    let (lg, g) = log(&c);
    let (y, r) = j
        .copy_f64_with_patch(&x, rg(17, 770), p(257, 257, -2.5), &z())
        .unwrap();
    drop(g);
    assert_receipt(&y, r, 770, 770, 1283);
    let lv = lg.lock().unwrap();
    observe_native(&lv, &y, 770, 770);
    trace(&lv, 1024, &COPY);
    assert_eq!(snap(&c), (14352, 0, 2307));
    assert!(
        y.as_slice()
            .iter()
            .enumerate()
            .all(|(i, v)| *v == if (257..514).contains(&i) { -2.5 } else { 1.25 })
    );
    drop(lv);
    drop(x);
    let (lg, g) = log(&c);
    let (s, r) = j.scale_f64(&y, 0.5, &z()).unwrap();
    drop(g);
    assert_receipt(&s, r, 770, 770, 3080);
    let lv = lg.lock().unwrap();
    observe_native(&lv, &s, 770, 770);
    trace(
        &lv,
        2307,
        &[
            (F64ChunkKind::Scale, 0, 256, Some(0), 1024),
            (F64ChunkKind::Scale, 256, 256, Some(256), 1024),
            (F64ChunkKind::Scale, 512, 256, Some(512), 1024),
            (F64ChunkKind::Scale, 768, 2, Some(768), 8),
        ],
    );
    assert!(s.as_slice().iter().enumerate().all(|(i, v)| *v
        == if (257..514).contains(&i) {
            -1.25
        } else {
            0.625
        }));
    drop(s);
    drop(y);
    for k in [F64ChunkKind::Fill, F64ChunkKind::Copy, F64ChunkKind::Patch] {
        let x = fill(&j, 513, 1.25);
        let base = snap(&c).2;
        let (lg, g) = log(&c);
        let (y, r) = match k {
            F64ChunkKind::Fill => j.allocate_f64_fill(513, -0.0, &z()),
            F64ChunkKind::Copy => j.copy_f64_with_patch(&x, rg(0, 513), p(257, 0, -0.0), &z()),
            _ => j.copy_f64_with_patch(&x, rg(0, 513), p(0, 513, -0.0), &z()),
        }
        .unwrap();
        drop(g);
        let factor = if k == F64ChunkKind::Copy { 2 } else { 1 };
        assert_receipt(&y, r, 513, 513, 513 * factor);
        let ex: Vec<_> = [(0, 256), (256, 256), (512, 1)]
            .into_iter()
            .map(|(i, n)| {
                (
                    k,
                    i,
                    n,
                    (k == F64ChunkKind::Copy).then_some(i),
                    n as u128 * factor,
                )
            })
            .collect();
        trace(&lg.lock().unwrap(), base, &ex);
    }
}
#[test]
fn f64_resource_public_admission() {
    let l = lim(10000, 10000, 2);
    let c = ctx(l);
    let j = job(&c, lim(10000, 10000, 1));
    let x = fill(&j, 7, 1.25);
    let j2 = job(&c, lim(10000, 10000, 1));
    let d = ctx(l);
    let j3 = job(&d, lim(10000, 10000, 1));
    err(
        j3.copy_f64_with_patch(
            &x,
            rg(u64::MAX, 2),
            p(9, 1, f64::NAN),
            &AtomicBool::new(true),
        ),
        cancelled(16, None),
    );
    err(
        j3.copy_f64_with_patch(&x, rg(u64::MAX, 2), p(9, 1, f64::NAN), &z()),
        F64ErrorV1::Input(inp(
            F64InputOperandV1::Source,
            F64InputCodeV1::ForeignContext,
            16,
        )),
    );
    err(
        j2.copy_f64_with_patch(&x, rg(u64::MAX, 2), p(9, 1, f64::NAN), &z()),
        F64ErrorV1::Input(inp(F64InputOperandV1::Source, F64InputCodeV1::WrongJob, 16)),
    );
    let before = c.snapshot().unwrap();
    err(
        j.copy_f64_with_patch(&x, rg(u64::MAX, 2), p(9, 1, f64::NAN), &z()),
        F64ErrorV1::Input(F64InputErrorV1 {
            need: Some((1u128 << 64) + 1),
            cap: Some(7),
            ..inp(F64InputOperandV1::Source, F64InputCodeV1::Range, 16)
        }),
    );
    err(
        j.copy_f64_with_patch(&x, rg(0, 2), p(u64::MAX, 2, f64::NAN), &z()),
        F64ErrorV1::Input(F64InputErrorV1 {
            need: Some((1u128 << 64) + 1),
            cap: Some(2),
            ..inp(F64InputOperandV1::Destination, F64InputCodeV1::Range, 16)
        }),
    );
    for raw in [0x7ff8000000001234, 0x7ff0000000000000, 0xfff0000000000000] {
        let v = f64::from_bits(raw);
        err(
            j.allocate_f64_fill(0, v, &z()),
            F64ErrorV1::Input(F64InputErrorV1 {
                raw_word: Some(raw),
                ..inp(F64InputOperandV1::Scalar, F64InputCodeV1::NonFinite, 0)
            }),
        );
        err(
            j.copy_f64_with_patch(&x, rg(0, 2), p(2, 0, v), &z()),
            F64ErrorV1::Input(F64InputErrorV1 {
                raw_word: Some(raw),
                ..inp(F64InputOperandV1::Scalar, F64InputCodeV1::NonFinite, 16)
            }),
        );
    }
    for n in [u64::MAX, (isize::MAX as u64) / 8 + 1] {
        let wide = n as u128 * 8;
        err(
            j.allocate_f64_fill(n, 1.0, &z()),
            bounded(
                C::Representation,
                D::ResidentBytes,
                None,
                wide,
                isize::MAX as u128,
                u64::try_from(wide).ok(),
                None,
            ),
        );
    }
    assert_eq!(c.snapshot().unwrap(), before);
    let _ = j3;
    let l = lim(519, 1000, 1);
    let c = ctx(l);
    let j = job(&c, l);
    let x = fill(&j, 64, 1.0);
    err(
        j.copy_f64_with_patch(&x, rg(0, 1), p(0, 1, 2.0), &z()),
        bounded(
            C::ResidentLimit,
            D::ResidentBytes,
            Some(L::Context),
            520,
            519,
            Some(8),
            None,
        ),
    );
    let l = lim(1000, 17, 1);
    let c = ctx(l);
    let j = job(&c, l);
    let x = fill(&j, 10, 1.0);
    err(
        j.copy_f64_with_patch(&x, rg(0, 5), p(0, 2, 2.0), &z()),
        bounded(
            C::WorkLimit,
            D::WorkCredits,
            Some(L::Context),
            18,
            17,
            Some(40),
            None,
        ),
    );
}
#[test]
fn f64_resource_public_cancel() {
    let cases = [
        (TestPoint::AfterReservation, 0, None),
        (TestPoint::AfterMaterialization, 0, Some(6160)),
        (TestPoint::BeforeOwnerShell, 1283, Some(6160)),
        (TestPoint::BeforeCommit, 1283, Some(6160)),
    ];
    for (i, n, cap) in cases {
        let l = lim(20000, 10000, 1);
        let c = ctx(l);
        let j = job(&c, l);
        let x = fill(&j, 1024, 1.25);
        let f = Arc::new(z());
        let f2 = f.clone();
        let g = probe(move |e| {
            if e == i {
                f2.store(true, Ordering::Release)
            }
        });
        err(
            j.copy_f64_with_patch(&x, rg(17, 770), p(257, 257, -2.5), &f),
            cancelled(6160, cap),
        );
        drop(g);
        assert_eq!(snap(&c), (8192, 0, 1024 + n));
    }
    for (k, paid) in [0, 512, 514, 770, 771].into_iter().enumerate() {
        let l = lim(20000, 10000, 1);
        let c = ctx(l);
        let j = job(&c, l);
        let x = fill(&j, 1024, 1.25);
        let f = Arc::new(z());
        let f2 = f.clone();
        let at = COPY[k].1;
        let g = probe(move |e| {
            if matches!(e,TestPoint::F64BeforeChunk{output_offset,..} if output_offset==at) {
                f2.store(true, Ordering::Release)
            }
        });
        err(
            j.copy_f64_with_patch(&x, rg(17, 770), p(257, 257, -2.5), &f),
            cancelled(6160, Some(6160)),
        );
        drop(g);
        assert_eq!(snap(&c), (8192, 0, 1024 + paid));
    }
    for (at, paid) in [(0, 0), (256, 1024), (512, 2048)] {
        let l = lim(20000, 10000, 1);
        let c = ctx(l);
        let j = job(&c, l);
        let x = fill(&j, 513, 1.25);
        let f = Arc::new(z());
        let f2 = f.clone();
        let g = probe(move |e| {
            if matches!(e,TestPoint::F64BeforeChunk{output_offset,..} if output_offset==at) {
                f2.store(true, Ordering::Release)
            }
        });
        err(j.scale_f64(&x, 0.5, &f), cancelled(4104, Some(4104)));
        drop(g);
        assert_eq!(snap(&c), (4104, 0, 513 + paid));
    }
    for (at, paid, ok) in [(0, 1024, false), (1, 0, false), (2, 2052, true)] {
        let l = lim(20000, 10000, 1);
        let c = ctx(l);
        let j = job(&c, l);
        let x = fill(&j, 513, 1.25);
        let f = Arc::new(z());
        let f2 = f.clone();
        let g = probe(move |e| {
            if (at == 0
                && matches!(
                    e,
                    TestPoint::F64BeforeData {
                        output_offset: 0,
                        ..
                    }
                ))
                || (at == 1 && matches!(e, TestPoint::F64AfterNative { .. }))
                || (at == 2 && e == TestPoint::AfterCommit)
            {
                f2.store(true, Ordering::Release)
            }
        });
        let r = j.scale_f64(&x, 0.5, &f);
        if ok {
            assert_eq!(r.unwrap().1.work_credits, paid)
        } else {
            err(r, cancelled(4104, Some(4104)))
        }
        drop(g);
        assert_eq!(snap(&c), (4104, 0, 513 + paid));
    }
}
#[test]
fn f64_resource_public_partial_and_underflow() {
    for (i, paid, raw) in [
        (0, 1024, 0x7ff0000000000000),
        (260, 2048, 0x7ff0000000000000),
        (512, 2052, 0xfff0000000000000),
    ] {
        let l = lim(20000, 10000, 1);
        let c = ctx(l);
        let j = job(&c, l);
        let x = fill(&j, 513, 1.25);
        let (y, _) = j
            .copy_f64_with_patch(
                &x,
                rg(0, 513),
                p(i, 1, if i == 512 { -f64::MAX } else { f64::MAX }),
                &z(),
            )
            .unwrap();
        drop(x);
        let ptr = y.as_slice().as_ptr();
        let old = words(&y);
        let (lg, g) = log(&c);
        err(
            j.scale_f64(&y, 2.0, &z()),
            F64ErrorV1::Input(F64InputErrorV1 {
                index: Some(i),
                raw_word: Some(raw),
                actual_capacity_bytes: Some(4104),
                ..inp(F64InputOperandV1::Result, F64InputCodeV1::NonFinite, 4104)
            }),
        );
        drop(g);
        let l = lg.lock().unwrap();
        assert!(l.contains(&(
            TestPoint::F64NonFinite {
                index: i,
                raw_word: raw,
                initialized: i,
                paid_chunk_work: if i == 512 { 4 } else { 1024 }
            },
            1538 + paid
        )));
        assert_eq!(snap(&c), (4104, 0, 1538 + paid));
        assert_eq!(y.as_slice().as_ptr(), ptr);
        assert_eq!(words(&y), old);
        let reads: Vec<_> = l
            .iter()
            .filter_map(|(e, _)| {
                if let TestPoint::ActualF64Read { index } = e {
                    Some(*index)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(reads, (0..=i).collect::<Vec<_>>());
        let writes: Vec<_> = l
            .iter()
            .filter_map(|(e, _)| {
                if let TestPoint::ActualF64Push { index } = e {
                    Some(*index)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(writes, (0..i).collect::<Vec<_>>());
    }
    for (raw, a, expect) in [
        (1, 0.5, 0),
        (0x8000000000000001, 0.5, 0x8000000000000000),
        (0x8000000000000000, -1.0, 0),
        (0, -1.0, 0x8000000000000000),
    ] {
        let l = lim(1000, 100, 1);
        let c = ctx(l);
        let j = job(&c, l);
        let x = fill(&j, 1, f64::from_bits(raw));
        let (y, r) = j.scale_f64(&x, a, &z()).unwrap();
        assert_eq!(r.work_credits, 4);
        assert_eq!(words(&y), [expect]);
    }
}
#[test]
fn f64_resource_public_competing() {
    let c = ctx(lim(20000, 3850, 2));
    let j = job(&c, lim(20000, 3850, 1));
    let j2 = job(&c, lim(20000, 3850, 1));
    let x = fill(&j, 770, 1.25);
    let sync = Arc::new(Barrier::new(2));
    let s = sync.clone();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            sync.wait();
            j2.debit_work(600, &z()).unwrap();
            sync.wait();
        });
        let g = probe(move |e| {
            if matches!(
                e,
                TestPoint::F64BeforeChunk {
                    output_offset: 512,
                    ..
                }
            ) {
                s.wait();
                s.wait();
            }
        });
        err(
            j.scale_f64(&x, 0.5, &z()),
            bounded(
                C::WorkLimit,
                D::WorkCredits,
                Some(L::Context),
                4442,
                3850,
                Some(6160),
                Some(6160),
            ),
        );
        drop(g);
    });
    assert_eq!(snap(&c), (6160, 0, 3418));
    let l = lim(14352, 10000, 1);
    let c = ctx(l);
    let j = job(&c, l);
    let x = fill(&j, 1024, 1.25);
    let sync = Arc::new(Barrier::new(2));
    let s = sync.clone();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            sync.wait();
            err(
                j.copy_f64_with_patch(&x, rg(17, 770), p(257, 257, -2.5), &z()),
                bounded(
                    C::ResidentLimit,
                    D::ResidentBytes,
                    Some(L::Context),
                    20512,
                    14352,
                    Some(6160),
                    None,
                ),
            );
            sync.wait();
        });
        let g = probe(move |e| {
            if e == TestPoint::AfterReservation {
                s.wait();
                s.wait();
            }
        });
        let (y, _) = j
            .copy_f64_with_patch(&x, rg(17, 770), p(257, 257, -2.5), &z())
            .unwrap();
        drop(g);
        assert_eq!(snap(&c), (14352, 0, 2307));
        drop(y);
    });
}
#[test]
fn f64_resource_public_capacity() {
    let l = lim(1024, 1000, 1);
    let c = ctx(l);
    let j = job(&c, l);
    let x = fill(&j, 64, 1.25);
    TEST_RESERVE_EXTRA.with(|q| q.set(usize::MAX - 32));
    let (lg, g) = log(&c);
    let result = j.allocate_f64_fill(32, 2.0, &z());
    let e = result.err().expect("actual native capacity overflow");
    assert!(matches!(
        e,
        F64ErrorV1::Ledger(E {
            code: C::Alloc,
            requested_capacity: Some(256),
            actual_capacity: None,
            ..
        })
    ));
    drop(g);
    assert_eq!(snap(&c), (512, 0, 64));
    assert!(!lg.lock().unwrap().iter().any(|(p, _)| matches!(
        p,
        TestPoint::F64AfterNative { .. } | TestPoint::F64BeforeData { .. }
    )));
    let owner = x.owner_id();
    let cc = c.clone();
    let drop_seen = Arc::new(AtomicBool::new(false));
    let seen = drop_seen.clone();
    let g = probe(move |e| {
        if e == (TestPoint::AfterVecDrop { owner: Some(owner) }) {
            assert_eq!(snap(&cc).0, 512);
            seen.store(true, Ordering::Release);
        }
    });
    drop(x);
    drop(g);
    assert!(drop_seen.load(Ordering::Acquire));
    assert_eq!(snap(&c).0, 0);

    for cap in [896, 1024] {
        let l = lim(cap, 1000, 1);
        let c = ctx(l);
        let j = job(&c, l);
        let x = fill(&j, 64, 1.25);
        TEST_RESERVE_EXTRA.with(|q| q.set(32));
        let f = Arc::new(z());
        let f2 = f.clone();
        let g = probe(move |e| {
            if cap == 896 && matches!(e, TestPoint::F64AfterNative { .. }) {
                f2.store(true, Ordering::Release)
            }
        });
        let r = j.copy_f64_with_patch(&x, rg(0, 32), p(0, 32, -2.5), &f);
        if cap == 896 {
            err(
                r,
                bounded(
                    C::ResidentLimit,
                    D::ResidentBytes,
                    Some(L::Context),
                    1024,
                    896,
                    Some(256),
                    Some(512),
                ),
            );
            assert_eq!(snap(&c), (512, 0, 64));
        } else {
            let (y, r) = r.unwrap();
            assert_receipt(&y, r, 32, 64, 32);
            assert_eq!(snap(&c), (1024, 0, 96));
            assert_eq!(y.as_slice(), [-2.5; 32]);
        }
        drop(g);
    }
}
fn facts(id: u64, host: u64) -> Facts {
    Facts {
        observation_id: id,
        address_remaining: Fact::Known(host),
        process_group_remaining: Fact::NotApplicable,
        commit_remaining: Fact::NotApplicable,
        physical_available: Fact::NotApplicable,
        disk_available: Fact::Known(100),
        workers_available: Fact::Known(2),
    }
}
#[test]
fn f64_resource_public_epoch() {
    let l = lim(1024, 10000, 2);
    let mut s = slots();
    s.owners = 2;
    let base = create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), s, &z())
        .unwrap()
        .metadata_quote()
        .metadata_bytes
        - 512;
    let req = ResourceRequestV1::AdaptiveLocalV1 {
        ceilings: l,
        host_headroom: 0,
        disk_headroom: 0,
        facts: facts(1, base + 832),
    };
    let c = create_resource_context_v1(req, s, &z()).unwrap();
    let j = job(&c, lim(1024, 10000, 1));
    let x = fill(&j, 8, 1.25);
    let a = x.share();
    let ptr = x.as_slice().as_ptr();
    TEST_RESERVE_EXTRA.with(|q| q.set(32));
    let f = Arc::new(z());
    let f2 = f.clone();
    let cc = c.clone();
    let drop_seen = Arc::new(AtomicBool::new(false));
    let seen = drop_seen.clone();
    let g = probe(move |e| {
        if matches!(e, TestPoint::F64AfterNative { .. }) {
            f2.store(true, Ordering::Release)
        }
        if e == (TestPoint::AfterVecDrop { owner: None }) {
            let snap = cc.snapshot().unwrap();
            assert_eq!(
                (
                    snap.committed_bytes,
                    snap.pending_bytes,
                    snap.pressure_unknown
                ),
                (64, 256, true)
            );
            seen.store(true, Ordering::Release);
        }
    });
    err(
        j.allocate_f64_fill(32, 1.25, &f),
        bounded(
            C::HeadroomLimit,
            D::HostAdditionalBytes,
            Some(L::Observed),
            (base + 1088) as u128,
            (base + 832) as u128,
            Some(256),
            Some(512),
        ),
    );
    drop(g);
    assert!(drop_seen.load(Ordering::Acquire));
    assert!(c.snapshot().unwrap().pressure_unknown);
    drop(x);
    drop(j);
    for (id, cut, expected) in [
        (2, Some(TestPoint::BeforeOwnerShell), 512),
        (3, Some(TestPoint::BeforeCommit), 768),
        (4, None, 768),
    ] {
        c.refresh_observation_v1(facts(id, 768), &z()).unwrap();
        assert_eq!(c.snapshot().unwrap().host_epoch_materialized, 0);
        let j = job(&c, lim(1024, 10000, 1));
        let pin = j.pin_f64(&a, &z()).unwrap();
        assert_eq!(pin.as_slice().as_ptr(), ptr);
        let f = Arc::new(z());
        let f2 = f.clone();
        TEST_RESERVE_EXTRA.with(|q| q.set(32));
        let cc = c.clone();
        let drop_seen = Arc::new(AtomicBool::new(false));
        let seen = drop_seen.clone();
        let g = probe(move |e| {
            if Some(e) == cut {
                f2.store(true, Ordering::Release)
            }
            if let TestPoint::AfterVecDrop { owner } = e
                && cut.is_some()
            {
                assert_eq!(
                    owner.is_some(),
                    matches!(cut, Some(TestPoint::BeforeCommit))
                );
                let snap = cc.snapshot().unwrap();
                assert_eq!(
                    (
                        snap.committed_bytes,
                        snap.pending_bytes,
                        snap.host_epoch_materialized
                    ),
                    (64, 512, expected)
                );
                seen.store(true, Ordering::Release);
            }
        });
        let r = j.allocate_f64_fill(32, -2.5, &f);
        if cut.is_some() {
            err(r, cancelled(256, Some(512)))
        } else {
            let (y, r) = r.unwrap();
            assert_receipt(&y, r, 32, 64, 32);
            assert_eq!(snap(&c).0, 576);
            drop(y);
        }
        drop(g);
        if cut.is_some() {
            assert!(drop_seen.load(Ordering::Acquire));
        }
        assert_eq!(c.snapshot().unwrap().host_epoch_materialized, expected);
        assert_eq!(snap(&c).0, 64);
        if cut.is_none() {
            err(
                j.allocate_f64_fill(0, 1.0, &z()),
                bounded(
                    C::HeadroomLimit,
                    D::HostAdditionalBytes,
                    Some(L::Observed),
                    1024,
                    768,
                    Some(0),
                    None,
                ),
            );
        }
    }
    drop(a);
    assert_eq!(snap(&c).0, 0);
}
