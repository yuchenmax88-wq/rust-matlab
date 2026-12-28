// Independent actual resource tests (public synthetic).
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
        owners: 6,
        reservations: 4,
        pins: 10,
        metadata_bytes: u64::MAX,
    }
}
fn ctx(l: ResourceLimitsV1) -> ResourceContextV1 {
    create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &z()).unwrap()
}
fn job(c: &ResourceContextV1, l: ResourceLimitsV1) -> JobBudgetV1 {
    c.open_job(l, &z()).unwrap()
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
fn e(
    code: C,
    dim: Option<D>,
    layer: Option<L>,
    need: Option<u128>,
    cap: Option<u128>,
    req: Option<u64>,
    actual: Option<u64>,
) -> E {
    E {
        code,
        dimension: dim,
        layer,
        need,
        cap,
        requested_capacity: req,
        actual_capacity: actual,
        policy_error: None,
    }
}
fn bound(
    code: C,
    dim: D,
    layer: L,
    need: u128,
    cap: u128,
    req: u64,
    actual: Option<u64>,
) -> U64ErrorV1 {
    U64ErrorV1::Ledger(e(
        code,
        Some(dim),
        Some(layer),
        Some(need),
        Some(cap),
        Some(req),
        actual,
    ))
}
fn cancel(req: u64, actual: Option<u64>) -> E {
    e(C::Cancelled, None, None, None, None, Some(req), actual)
}
fn fail<T, E: std::fmt::Debug + PartialEq>(r: Result<T, E>, want: E) {
    assert_eq!(r.err().expect("expected refusal"), want)
}
fn urec(x: &PinnedU64V1<'_>, r: U64AllocationReceiptV1, n: u64, c: u64, w: u128) {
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
        (x.owner_id(), n, n * 8, c, c * 8, n, w)
    );
    assert_eq!(
        (
            x.capacity_elements(),
            x.capacity_bytes(),
            x.descriptor().shape
        ),
        (c, c * 8, [n, 1])
    );
}
fn trace_u(l: &[(TestPoint, u128, u64)], kind: U64ChunkKind, w0: u128, p0: u64) {
    let mut expected = Vec::new();
    let mut w = w0;
    let mut p = p0;
    let k = if kind == U64ChunkKind::Progression {
        3
    } else {
        2
    };
    for (i, n) in [(0, 256), (256, 256), (512, 1)] {
        let work = n as u128 * k;
        let payload = if kind == U64ChunkKind::Ingress {
            n * 8
        } else {
            0
        };
        let source_offset = (kind == U64ChunkKind::Ingress).then_some(i);
        let output_offset = i;
        let elements = n;
        expected.push((
            TestPoint::U64BeforeChunk {
                kind,
                output_offset,
                elements,
                source_offset,
                work,
                payload,
            },
            w,
            p,
        ));
        w += work;
        p += payload;
        expected.push((
            TestPoint::U64BeforeData {
                kind,
                output_offset,
                elements,
                source_offset,
                work,
                payload,
            },
            w,
            p,
        ));
        if kind == U64ChunkKind::Ingress {
            expected.push((
                TestPoint::ActualU64IngressCopy {
                    offset: i,
                    elements: n,
                },
                w,
                p,
            ));
        } else {
            for index in i..i + n {
                expected.push((TestPoint::ActualU64ProgressionWrite { index }, w, p));
            }
        }
        expected.push((
            TestPoint::U64AfterChunk {
                kind,
                output_offset,
                elements,
                source_offset,
                work,
                payload,
            },
            w,
            p,
        ));
    }
    let got: Vec<_> = l
        .iter()
        .filter(|(e, _, _)| {
            matches!(
                e,
                TestPoint::U64BeforeChunk { .. }
                    | TestPoint::U64BeforeData { .. }
                    | TestPoint::U64AfterChunk { .. }
                    | TestPoint::ActualU64IngressCopy { .. }
                    | TestPoint::ActualU64ProgressionWrite { .. }
            )
        })
        .copied()
        .collect();
    assert_eq!(got, expected);
}
#[test]
fn u64_ingress_resource_public_progression() {
    let l = lim(20000, 10000, 10000, 1);
    let c = ctx(l);
    let j = job(&c, l);
    let b = j.allocate_zeroed(7, &z()).unwrap().0;
    let f = j.allocate_f64_fill(7, -0.0, &z()).unwrap().0;
    let (lg, g) = history(&c);
    let (x, r) = j.allocate_u64_progression(513, 10, 3, &z()).unwrap();
    drop(g);
    urec(&x, r, 513, 513, 1539);
    assert_eq!(snap(&c), (4167, 0, 1553, 0));
    assert!(
        x.as_slice()
            .iter()
            .enumerate()
            .all(|(i, v)| *v == 10 + 3 * i as u64)
    );
    assert_ne!(b.owner_id(), x.owner_id());
    assert_ne!(f.owner_id(), x.owner_id());
    let lg = lg.lock().unwrap();
    trace_u(&lg, U64ChunkKind::Progression, 14, 0);
    assert!(lg.contains(&(
        TestPoint::U64AfterNative {
            requested_elements: 513,
            requested_bytes: 4104,
            actual_capacity_elements: 513,
            actual_capacity_bytes: 4104,
            ptr: x.as_slice().as_ptr() as usize
        },
        14,
        0
    )));
    assert!(!lg.iter().any(|(e, _, _)| matches!(
        e,
        TestPoint::AfterNative { .. } | TestPoint::F64AfterNative { .. }
    )));
    let a = x.share();
    let weak = Arc::downgrade(&a.inner);
    let y = j.pin_u64(&a, &z()).unwrap();
    assert!(a.same_owner(&y.share()));
    assert_eq!(snap(&c).0, 4167);
    drop(x);
    drop(y);
    assert!(weak.upgrade().is_some());
    drop(a);
    assert!(weak.upgrade().is_none());
    assert_eq!(snap(&c).0, 63);
    let (x, r) = j
        .allocate_u64_progression(0, u64::MAX, u64::MAX, &z())
        .unwrap();
    urec(&x, r, 0, 0, 0);
    assert!(x.is_empty());
}
#[test]
fn u64_ingress_resource_public_refusal() {
    let l = lim(10000, 10000, 10000, 1);
    let c = ctx(l);
    let j = job(&c, l);
    let before = c.snapshot().unwrap();
    for (n, start, step, index, need) in [
        (4, u64::MAX - 4, 3, 2, u64::MAX as u128 + 2),
        (2, u64::MAX, 1, 1, 1u128 << 64),
        (u64::MAX, 0, u64::MAX, 2, 2 * u64::MAX as u128),
    ] {
        fail(
            j.allocate_u64_progression(n, start, step, &z()),
            U64ErrorV1::Progression(U64ProgressionErrorV1 {
                index,
                need,
                cap: u64::MAX as u128,
                requested_bytes: n as u128 * 8,
                actual_capacity_bytes: None,
            }),
        );
    }
    fail(
        j.allocate_u64_progression(4, u64::MAX - 4, 3, &AtomicBool::new(true)),
        U64ErrorV1::Ledger(cancel(32, None)),
    );
    for n in [u64::MAX, isize::MAX as u64 / 8 + 1] {
        let wide = n as u128 * 8;
        fail(
            j.allocate_u64_progression(n, 0, 0, &z()),
            U64ErrorV1::Ledger(e(
                C::Representation,
                Some(D::ResidentBytes),
                None,
                Some(wide),
                Some(isize::MAX as u128),
                u64::try_from(wide).ok(),
                None,
            )),
        );
    }
    assert_eq!(c.snapshot().unwrap(), before);
    for cap in [896, 1024] {
        let l = lim(cap, 10000, 1000, 1);
        let c = ctx(l);
        let j = job(&c, l);
        let old = j.allocate_f64_fill(64, 1.0, &z()).unwrap().0;
        TEST_RESERVE_EXTRA.with(|x| x.set(32));
        let f = Arc::new(z());
        let f2 = f.clone();
        let cc = c.clone();
        let saw = Arc::new(AtomicBool::new(false));
        let saw2 = saw.clone();
        let g = probe(move |e| {
            if cap == 896 && matches!(e, TestPoint::U64AfterNative { .. }) {
                f2.store(true, Ordering::Release)
            }
            if cap == 896 && e == (TestPoint::AfterVecDrop { owner: None }) {
                assert_eq!(snap(&cc), (512, 256, 64, 0));
                saw2.store(true, Ordering::Release);
            }
        });
        let r = j.allocate_u64_progression(32, 1, 2, &f);
        if cap == 896 {
            fail(
                r,
                bound(
                    C::ResidentLimit,
                    D::ResidentBytes,
                    L::Context,
                    1024,
                    896,
                    256,
                    Some(512),
                ),
            );
            assert!(saw.load(Ordering::Acquire));
        } else {
            let (x, r) = r.unwrap();
            urec(&x, r, 32, 64, 96);
            assert_eq!(snap(&c).0, 1024);
        }
        drop(g);
        drop(old);
    }
    let c = ctx(l);
    let j = job(&c, l);
    TEST_RESERVE_EXTRA.with(|x| x.set(usize::MAX - 32));
    let g = probe(|_| {});
    let r = j.allocate_u64_progression(32, 1, 2, &z());
    assert!(matches!(
        r.err().unwrap(),
        U64ErrorV1::Ledger(E {
            code: C::Alloc,
            requested_capacity: Some(256),
            actual_capacity: None,
            ..
        })
    ));
    drop(g);
}
#[test]
fn u64_ingress_resource_public_arbitrary() {
    let l = lim(4104, 2000, 4104, 1);
    let c = ctx(l);
    let j = job(&c, l);
    let mut ext = (0..1024u64)
        .map(|i| i.wrapping_mul(0xfedcba9876543210))
        .collect::<Vec<_>>();
    ext[34] = u64::MAX;
    let raw = &ext[17..530];
    let (lg, g) = history(&c);
    let (x, r) = j.import_u64(raw, &z()).unwrap();
    drop(g);
    urec(&x, r.allocation, 513, 513, 1026);
    assert_eq!(r.payload_bytes, 4104);
    assert_eq!(x.as_slice(), raw);
    assert_ne!(x.as_slice().as_ptr(), raw.as_ptr());
    assert_eq!(snap(&c), (4104, 0, 1026, 4104));
    trace_u(&lg.lock().unwrap(), U64ChunkKind::Ingress, 0, 0);
    drop(x);
    let c = ctx(l);
    let j = job(&c, l);
    let parent = (0..1024)
        .map(|i| [0.0, -0.0, f64::from_bits(1), -f64::MAX, f64::MAX][i % 5])
        .collect::<Vec<_>>();
    let source = &parent[17..530];
    let (lg, g) = history(&c);
    let (y, r) = j.import_f64(source, &z()).unwrap();
    drop(g);
    assert_eq!(
        (
            r.allocation.work_credits,
            r.payload_bytes,
            r.allocation.actual_capacity_elements,
            r.allocation.actual_capacity_bytes
        ),
        (1539, 4104, 513, 4104)
    );
    assert_eq!(snap(&c), (4104, 0, 1539, 4104));
    assert!(
        source
            .iter()
            .zip(y.as_slice())
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    assert_ne!(source.as_ptr(), y.as_slice().as_ptr());
    let mut expect = Vec::new();
    let (mut w, mut p) = (0, 0);
    for (i, n) in [(0, 256), (256, 256), (512, 1)] {
        let work = 3 * n as u128;
        let payload = 8 * n;
        let output_offset = i;
        let elements = n;
        let source_offset = i;
        expect.push((
            TestPoint::F64IngressBeforeChunk {
                output_offset,
                elements,
                source_offset,
                work,
                payload,
            },
            w,
            p,
        ));
        w += work;
        p += payload;
        expect.push((
            TestPoint::F64IngressBeforeData {
                output_offset,
                elements,
                source_offset,
                work,
                payload,
            },
            w,
            p,
        ));
        for index in i..i + n {
            expect.push((TestPoint::ActualF64IngressRead { index }, w, p));
            expect.push((TestPoint::ActualF64IngressPush { index }, w, p));
        }
        expect.push((
            TestPoint::F64IngressAfterChunk {
                output_offset,
                elements,
                source_offset,
                work,
                payload,
            },
            w,
            p,
        ));
    }
    let got: Vec<_> = lg
        .lock()
        .unwrap()
        .iter()
        .filter(|(e, _, _)| {
            matches!(
                e,
                TestPoint::F64IngressBeforeChunk { .. }
                    | TestPoint::F64IngressBeforeData { .. }
                    | TestPoint::F64IngressAfterChunk { .. }
                    | TestPoint::ActualF64IngressRead { .. }
                    | TestPoint::ActualF64IngressPush { .. }
            )
        })
        .copied()
        .collect();
    assert_eq!(got, expect);
}
#[test]
fn u64_ingress_resource_public_atomic() {
    let x = [7u64; 513];
    for (cw, cp, jw, jp, code, dim, layer, need, cap) in [
        (
            1025,
            4103,
            1025,
            4103,
            C::WorkLimit,
            D::WorkCredits,
            L::Context,
            1026,
            1025,
        ),
        (
            2000,
            4103,
            1025,
            4103,
            C::WorkLimit,
            D::WorkCredits,
            L::Job,
            1026,
            1025,
        ),
        (
            2000,
            4103,
            2000,
            4103,
            C::PayloadLimit,
            D::PayloadBytes,
            L::Context,
            4104,
            4103,
        ),
        (
            2000,
            5000,
            2000,
            4103,
            C::PayloadLimit,
            D::PayloadBytes,
            L::Job,
            4104,
            4103,
        ),
    ] {
        let c = ctx(lim(4104, cw, cp, 1));
        let j = job(&c, lim(4104, jw, jp, 1));
        let before = c.snapshot().unwrap();
        fail(
            j.import_u64(&x, &z()),
            bound(code, dim, layer, need, cap, 4104, None),
        );
        assert_eq!(c.snapshot().unwrap(), before);
    }
    for compete_work in [false, true] {
        let l = lim(4104, 1026, 4104, 2);
        let c = ctx(l);
        let j = job(&c, lim(4104, 1026, 4104, 1));
        let other = job(&c, lim(4104, 1026, 4104, 1));
        let b = Arc::new(Barrier::new(2));
        let b2 = b.clone();
        std::thread::scope(|s| {
            s.spawn(|| {
                b.wait();
                if compete_work {
                    other.debit_work(500, &z()).unwrap();
                    other.debit_payload(1048, &z()).unwrap();
                } else {
                    other.debit_payload(1024, &z()).unwrap();
                }
                b.wait();
            });
            let g = probe(move |e| {
                if matches!(
                    e,
                    TestPoint::U64BeforeChunk {
                        output_offset: 256,
                        ..
                    }
                ) {
                    b2.wait();
                    b2.wait();
                }
            });
            let r = j.import_u64(&x, &z());
            if compete_work {
                fail(
                    r,
                    bound(
                        C::WorkLimit,
                        D::WorkCredits,
                        L::Context,
                        1524,
                        1026,
                        4104,
                        Some(4104),
                    ),
                );
                assert_eq!(snap(&c), (0, 0, 1012, 3096));
            } else {
                fail(
                    r,
                    bound(
                        C::PayloadLimit,
                        D::PayloadBytes,
                        L::Context,
                        5120,
                        4104,
                        4104,
                        Some(4104),
                    ),
                );
                assert_eq!(snap(&c), (0, 0, 512, 3072));
            }
            drop(g);
        });
        let s = j.snapshot().unwrap();
        assert_eq!((s.work_spent, s.payload_spent), (512, 2048));
    }
}
#[test]
fn u64_ingress_resource_public_nonfinite() {
    for (i, raw, w, p, cw, cp) in [
        (0, 0x7ff0000000000000, 768, 2048, 768, 2048),
        (260, 0x7ff8000000001234, 1536, 4096, 768, 2048),
        (512, 0xfff0000000000000, 1539, 4104, 3, 8),
    ] {
        let l = lim(4104, 2000, 4104, 1);
        let c = ctx(l);
        let j = job(&c, l);
        let mut x = [1.25; 513];
        x[i as usize] = f64::from_bits(raw);
        if i == 260 {
            x[512] = f64::INFINITY;
        }
        let (lg, g) = history(&c);
        fail(
            j.import_f64(&x, &z()),
            F64ErrorV1::Input(F64InputErrorV1 {
                operand: F64InputOperandV1::Source,
                code: F64InputCodeV1::NonFinite,
                need: None,
                cap: None,
                index: Some(i),
                raw_word: Some(raw),
                requested_bytes: 4104,
                actual_capacity_bytes: Some(4104),
            }),
        );
        drop(g);
        assert_eq!(snap(&c), (0, 0, w, p));
        let lg = lg.lock().unwrap();
        assert!(lg.contains(&(
            TestPoint::F64IngressNonFinite {
                index: i,
                raw_word: raw,
                initialized: i,
                paid_chunk_work: cw,
                paid_chunk_payload: cp
            },
            w,
            p
        )));
        let reads: Vec<_> = lg
            .iter()
            .filter_map(|(e, _, _)| {
                if let TestPoint::ActualF64IngressRead { index } = e {
                    Some(*index)
                } else {
                    None
                }
            })
            .collect();
        let writes: Vec<_> = lg
            .iter()
            .filter_map(|(e, _, _)| {
                if let TestPoint::ActualF64IngressPush { index } = e {
                    Some(*index)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(reads, (0..=i).collect::<Vec<_>>());
        assert_eq!(writes, (0..i).collect::<Vec<_>>());
        assert_eq!(x[i as usize].to_bits(), raw);
    }
}
#[test]
fn u64_ingress_resource_public_cancellation() {
    for kind in [U64ChunkKind::Progression, U64ChunkKind::Ingress] {
        for (idx, w, p) in [
            (0, 0, 0),
            (
                256,
                if kind == U64ChunkKind::Progression {
                    768
                } else {
                    512
                },
                if kind == U64ChunkKind::Ingress {
                    2048
                } else {
                    0
                },
            ),
            (
                512,
                if kind == U64ChunkKind::Progression {
                    1536
                } else {
                    1024
                },
                if kind == U64ChunkKind::Ingress {
                    4096
                } else {
                    0
                },
            ),
        ] {
            let l = lim(4104, 2000, 4104, 1);
            let c = ctx(l);
            let j = job(&c, l);
            let f = Arc::new(z());
            let f2 = f.clone();
            let g = probe(move |e| {
                if matches!(e,TestPoint::U64BeforeChunk{output_offset,..} if output_offset==idx) {
                    f2.store(true, Ordering::Release)
                }
            });
            let e = if kind == U64ChunkKind::Progression {
                j.allocate_u64_progression(513, 10, 3, &f).err().unwrap()
            } else {
                j.import_u64(&[7; 513], &f).err().unwrap()
            };
            assert_eq!(e, U64ErrorV1::Ledger(cancel(4104, Some(4104))));
            drop(g);
            assert_eq!(snap(&c), (0, 0, w, p));
        }
    }
    for (t, w, p, actual) in [
        (0, 0, 0, None),
        (1, 0, 0, Some(4104)),
        (2, 768, 2048, Some(4104)),
        (3, 1539, 4104, Some(4104)),
        (4, 1539, 4104, Some(4104)),
    ] {
        let l = lim(4104, 2000, 4104, 1);
        let c = ctx(l);
        let j = job(&c, l);
        let f = Arc::new(z());
        let f2 = f.clone();
        let g = probe(move |e| {
            if (t == 0 && e == TestPoint::AfterReservation)
                || (t == 1 && matches!(e, TestPoint::F64AfterNative { .. }))
                || (t == 2
                    && matches!(
                        e,
                        TestPoint::F64IngressBeforeData {
                            output_offset: 0,
                            ..
                        }
                    ))
                || (t == 3 && e == TestPoint::BeforeOwnerShell)
                || (t == 4 && e == TestPoint::BeforeCommit)
            {
                f2.store(true, Ordering::Release)
            }
        });
        fail(
            j.import_f64(&[1.25; 513], &f),
            F64ErrorV1::Ledger(cancel(4104, actual)),
        );
        drop(g);
        assert_eq!(snap(&c), (0, 0, w, p));
    }
}
