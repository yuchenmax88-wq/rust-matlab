// Independent scalar-copy-patch actual synthetic resource gate.
use super::*;
use crate::resource_context_v1::{EnvironmentFactsV1 as Facts, ResourceFactV1 as Fact};
use std::sync::Barrier;
#[derive(Clone, Copy, Debug)]
struct Chunk {
    kind: CopyPatchChunkKind,
    start: u64,
    len: u64,
    source: Option<u64>,
    before: u128,
    after: u128,
}
#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    source_len: u64,
    range: ByteRangeV1,
    patch: ScalarBytePatchV1,
    work: u128,
    chunks: &'static [Chunk],
}
include!("copy_patch_resource_data.rs");
fn lim(r: u64, w: u128, workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: 100,
        disk_bytes: 100,
        workers,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 2,
        reservations: 4,
        pins: 4,
        metadata_bytes: u64::MAX,
    }
}
fn ctx(l: ResourceLimitsV1, s: LedgerSlotsV1) -> ResourceContextV1 {
    create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), s, &AtomicBool::new(false))
        .unwrap()
}
fn job(c: &ResourceContextV1, l: ResourceLimitsV1) -> JobBudgetV1 {
    c.open_job(l, &AtomicBool::new(false)).unwrap()
}
fn z() -> AtomicBool {
    AtomicBool::new(false)
}
fn range(offset: u64, len: u64) -> ByteRangeV1 {
    ByteRangeV1 { offset, len }
}
fn patch(offset: u64, len: u64, value: u8) -> ScalarBytePatchV1 {
    ScalarBytePatchV1 { offset, len, value }
}
fn le(
    code: C,
    dim: Option<D>,
    layer: Option<L>,
    need: Option<u128>,
    cap: Option<u128>,
    req: u64,
    actual: Option<u64>,
) -> CopyPatchErrorV1 {
    CopyPatchErrorV1::Ledger(E {
        code,
        dimension: dim,
        layer,
        need,
        cap,
        requested_capacity: Some(req),
        actual_capacity: actual,
        policy_error: None,
    })
}
fn cancel(req: u64, actual: Option<u64>) -> CopyPatchErrorV1 {
    le(C::Cancelled, None, None, None, None, req, actual)
}
fn bound(
    code: C,
    dim: D,
    layer: L,
    need: u128,
    cap: u128,
    req: u64,
    actual: Option<u64>,
) -> CopyPatchErrorV1 {
    le(
        code,
        Some(dim),
        Some(layer),
        Some(need),
        Some(cap),
        req,
        actual,
    )
}
fn inputerr(
    code: CopyPatchInputCodeV1,
    operand: CopyPatchInputOperandV1,
    need: Option<u128>,
    cap: Option<u128>,
    req: u64,
) -> CopyPatchErrorV1 {
    CopyPatchErrorV1::Input(CopyPatchInputErrorV1 {
        code,
        operand,
        need,
        cap,
        requested_capacity: req,
        actual_capacity: None,
    })
}
type CP<'j> = Result<(PinnedBytesV1<'j>, AllocationReceiptV1), CopyPatchErrorV1>;
fn err(r: CP<'_>, e: CopyPatchErrorV1) {
    assert_eq!(r.err().expect("expected refusal"), e);
}
fn snap(c: &ResourceContextV1, comm: u64, pend: u64, w: u128, a: u64, r: u64, accepted: u64) {
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.work_spent,
            s.allocator_attempts,
            s.allocator_returns,
            s.accepted_allocations
        ),
        (comm, pend, w, a, r, accepted)
    );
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
    let out = Arc::new(Mutex::new(Vec::new()));
    let x = out.clone();
    let c = c.clone();
    let g = probe(move |p| {
        x.lock()
            .unwrap()
            .push((p, c.snapshot().unwrap().work_spent))
    });
    (out, g)
}
fn zero_source(j: &JobBudgetV1, n: u64) -> PinnedBytesV1<'_> {
    j.allocate_zeroed(n, &z()).unwrap().0
}
fn nonzero(j: &JobBudgetV1, n: u64, value: u8) -> PinnedBytesV1<'_> {
    let x = zero_source(j, n);
    let (y, _) = j
        .copy_with_patch(&x, range(0, n), patch(0, n, value), &z())
        .unwrap();
    drop(x);
    y
}
fn genuine(j: &JobBudgetV1) -> PinnedBytesV1<'_> {
    let mut x = zero_source(j, 7);
    for (i, value) in [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77]
        .into_iter()
        .enumerate()
    {
        let (y, r) = j
            .copy_with_patch(&x, range(0, 7), patch(i as u64, 1, value), &z())
            .unwrap();
        assert_eq!(r.work_credits, 13);
        drop(x);
        x = y;
    }
    x
}
fn expected(src: &[u8], r: ByteRangeV1, p: ScalarBytePatchV1) -> Vec<u8> {
    (0..r.len)
        .map(|i| {
            if i >= p.offset && i - p.offset < p.len {
                p.value
            } else {
                src[(r.offset + i) as usize]
            }
        })
        .collect()
}
fn check_trace(
    c: &Case,
    base: u128,
    events: &[(TestPoint, u128)],
    receipt: AllocationReceiptV1,
    out: &PinnedBytesV1<'_>,
    src: &PinnedBytesV1<'_>,
) {
    assert_eq!(
        (
            receipt.requested_bytes,
            receipt.initialized_bytes,
            receipt.work_credits
        ),
        (c.range.len, c.range.len, c.work)
    );
    assert_eq!(receipt.actual_capacity_bytes, out.capacity_bytes());
    assert_ne!(out.owner_id(), src.owner_id());
    assert_eq!(out.as_slice(), expected(src.as_slice(), c.range, c.patch));
    let got: Vec<_> = events
        .iter()
        .filter_map(|(e, w)| match e {
            TestPoint::BeforeCopyPatchChunk {
                kind,
                initialized,
                chunk,
                source_offset,
            } => Some((0, *kind, *initialized, *chunk, *source_offset, *w)),
            TestPoint::BeforeCopyPatchWrite {
                kind,
                initialized,
                chunk,
                source_offset,
            } => Some((1, *kind, *initialized, *chunk, *source_offset, *w)),
            TestPoint::AfterCopyPatchChunk {
                kind,
                initialized,
                chunk,
                source_offset,
            } => Some((2, *kind, *initialized, *chunk, *source_offset, *w)),
            _ => None,
        })
        .collect();
    let mut exp = Vec::new();
    for ch in c.chunks {
        exp.extend([
            (0, ch.kind, ch.start, ch.len, ch.source, base + ch.before),
            (1, ch.kind, ch.start, ch.len, ch.source, base + ch.after),
            (2, ch.kind, ch.start, ch.len, ch.source, base + ch.after),
        ]);
    }
    assert_eq!(got, exp, "{}", c.name);
    let reads: Vec<_> = events
        .iter()
        .filter_map(|(p, w)| match p {
            TestPoint::ActualCopyPatchRead { offset, chunk } => Some((*offset, *chunk, *w)),
            _ => None,
        })
        .collect();
    assert_eq!(
        reads,
        c.chunks
            .iter()
            .filter_map(|ch| ch.source.map(|o| (o, ch.len, base + ch.after)))
            .collect::<Vec<_>>()
    );
    let fills: Vec<_> = events
        .iter()
        .filter_map(|(p, w)| match p {
            TestPoint::ActualCopyPatchFill { initialized, chunk } => {
                Some((*initialized, *chunk, *w))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        fills,
        c.chunks
            .iter()
            .filter(|ch| ch.kind == CopyPatchChunkKind::Fill)
            .map(|ch| (ch.start, ch.len, base + ch.after))
            .collect::<Vec<_>>()
    );
    assert!(!events.iter().any(|(p, _)| matches!(
        p,
        TestPoint::BeforeChunk { .. }
            | TestPoint::BeforeZeroWrite { .. }
            | TestPoint::AfterChunk { .. }
    )));
    let native: Vec<_> = events
        .iter()
        .filter_map(|(p, _)| {
            if let TestPoint::AfterNative {
                requested,
                actual,
                ptr,
            } = p
            {
                Some((*requested, *actual, *ptr))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(native.len(), 1);
    assert_eq!(
        (native[0].0, native[0].1),
        (c.range.len, out.capacity_bytes())
    );
    if c.range.len > 0 {
        assert_eq!(native[0].2, out.as_slice().as_ptr() as usize);
    }
}
#[test]
fn copy_patch_resource_public_genuine() {
    let fixed = size_of::<ContextInner>()
        + size_of::<OwnerInner>()
        + size_of::<ResourceContextQuoteV1>() * 2
        + size_of::<ResourceContextSnapshotV1>()
        + size_of::<ResourceJobSnapshotV1>() * 2
        + size_of::<JobEntry>() * 2
        + size_of::<ReservationEntry>() * 2
        + size_of::<PinEntry>() * 2
        + size_of::<OwnerEntry>() * 2
        + size_of::<E>() * 3
        + size_of::<ResourceRequestV1>()
        + size_of::<ResourceContextV1>()
        + size_of::<JobBudgetV1>()
        + size_of::<Reservation<'static>>()
        + size_of::<DiskLeaseV1<'static>>()
        + size_of::<PinnedBytesV1<'static>>()
        + size_of::<AllocationReceiptV1>()
        + size_of::<Vec<u8>>() * 5
        + size_of::<usize>() * 16
        + size_of::<AllocationStrategy<'static>>()
        + size_of::<PreparedCopyPatch<'static>>() * 2
        + size_of::<ByteRangeV1>()
        + size_of::<ScalarBytePatchV1>()
        + size_of::<CopyPatchErrorV1>() * 2
        + size_of::<u128>() * 4
        + size_of::<[usize; 8]>();
    let shell =
        size_of::<OwnerInner>() + 2 * size_of::<usize>() + std::mem::align_of::<OwnerInner>();
    assert!(fixed <= 4096 && shell <= 256);
    eprintln!("COPY_PATCH_ACTUAL_METADATA fixed_role={fixed} owner_shell={shell}");
    let l = lim(64, 1000, 1);
    let c = ctx(l, slots());
    let j = job(&c, l);
    let source = genuine(&j);
    snap(&c, 7, 0, 98, 8, 8, 8);
    assert_eq!(
        source.as_slice(),
        &[0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77]
    );
    let old = source.share();
    let oldweak = Arc::downgrade(&old.inner);
    let duplicate = j.pin(&old, &z()).unwrap();
    let ptr = source.as_slice().as_ptr();
    assert_eq!(j.snapshot().unwrap().pinned_bytes, 7);
    for case in &CASES[..5] {
        let base = c.snapshot().unwrap().work_spent;
        let (ev, g) = log(&c);
        let (out, r) = j
            .copy_with_patch(&source, case.range, case.patch, &z())
            .unwrap();
        check_trace(case, base, &ev.lock().unwrap(), r, &out, &source);
        assert_eq!(source.as_slice().as_ptr(), ptr);
        assert_eq!(
            duplicate.as_slice(),
            &[0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77]
        );
        assert_eq!(
            c.snapshot().unwrap().committed_bytes,
            7 + out.capacity_bytes()
        );
        assert_eq!(j.snapshot().unwrap().pinned_bytes, 7 + out.capacity_bytes());
        drop(g);
        drop(out);
        assert_eq!(c.snapshot().unwrap().committed_bytes, 7);
    }
    drop(duplicate);
    drop(source);
    drop(j);
    assert_eq!(c.snapshot().unwrap().committed_bytes, 7);
    let context = c.clone();
    let g = probe(move |p| {
        if matches!(p, TestPoint::AfterVecDrop { owner: Some(_) }) {
            assert_eq!(context.snapshot().unwrap().committed_bytes, 7)
        }
    });
    drop(old);
    drop(g);
    assert!(oldweak.upgrade().is_none());
    assert_eq!(c.snapshot().unwrap().committed_bytes, 0);
}
#[test]
fn copy_patch_resource_public_chunks() {
    for case in &CASES[5..] {
        let l = lim(4096, 100000, 1);
        let c = ctx(l, slots());
        let j = job(&c, l);
        let src = nonzero(&j, case.source_len, 0x5a);
        let baseline = c.snapshot().unwrap().work_spent;
        let (ev, g) = log(&c);
        let (out, r) = j
            .copy_with_patch(&src, case.range, case.patch, &z())
            .unwrap();
        check_trace(case, baseline, &ev.lock().unwrap(), r, &out, &src);
        assert_eq!(
            c.snapshot().unwrap().committed_bytes,
            case.source_len + out.capacity_bytes()
        );
        drop(g);
        drop(out);
        drop(src);
    }
    let n = 1048576;
    let l = lim(2 * n, 2 * n as u128, 1);
    let c = ctx(l, slots());
    let j = job(&c, l);
    let src = zero_source(&j, n);
    let (ev, g) = log(&c);
    let (out, r) = j
        .copy_with_patch(&src, range(0, n), patch(0, n, 0x7f), &z())
        .unwrap();
    assert_eq!(r.work_credits, n as u128);
    assert_eq!(out.as_slice().len() as u64, n);
    assert!(out.as_slice().iter().all(|&v| v == 0x7f));
    let v = ev.lock().unwrap();
    assert_eq!(
        v.iter()
            .filter(|(p, _)| matches!(p, TestPoint::ActualCopyPatchFill { .. }))
            .count(),
        4096
    );
    assert!(
        !v.iter()
            .any(|(p, _)| matches!(p, TestPoint::ActualCopyPatchRead { .. }))
    );
    drop(v);
    drop(g);
    drop(out);
}
#[test]
fn copy_patch_resource_public_refusals() {
    use CopyPatchInputCodeV1 as I;
    use CopyPatchInputOperandV1 as O;
    let l = lim(128, 128, 2);
    let c = ctx(l, slots());
    let j = job(&c, lim(128, 128, 1));
    let src = zero_source(&j, 10);
    let c2 = ctx(l, slots());
    let j2 = job(&c2, lim(128, 128, 1));
    let shared = src.share();
    let j3 = job(&c, lim(128, 128, 1));
    let _same = j3.pin(&shared, &z()).unwrap();
    let (v, g) = log(&c);
    err(
        j2.copy_with_patch(
            &src,
            range(u64::MAX, 5),
            patch(99, 9, 1),
            &AtomicBool::new(true),
        ),
        cancel(5, None),
    );
    err(
        j2.copy_with_patch(&src, range(u64::MAX, 5), patch(99, 9, 1), &z()),
        inputerr(I::ForeignContext, O::Source, None, None, 5),
    );
    err(
        j3.copy_with_patch(&src, range(0, 5), patch(0, 0, 1), &z()),
        inputerr(I::WrongJob, O::Source, None, None, 5),
    );
    err(
        j.copy_with_patch(
            &src,
            range(u64::MAX, u64::MAX),
            patch(u64::MAX, u64::MAX, 1),
            &z(),
        ),
        inputerr(
            I::Range,
            O::Source,
            Some(2 * u64::MAX as u128),
            Some(10),
            u64::MAX,
        ),
    );
    err(
        j.copy_with_patch(&src, range(0, 5), patch(u64::MAX, u64::MAX, 1), &z()),
        inputerr(
            I::Range,
            O::Destination,
            Some(2 * u64::MAX as u128),
            Some(5),
            5,
        ),
    );
    err(
        j.copy_with_patch(&src, range(11, 0), patch(0, 0, 1), &z()),
        inputerr(I::Range, O::Source, Some(11), Some(10), 0),
    );
    err(
        j.copy_with_patch(&src, range(10, 0), patch(1, 0, 1), &z()),
        inputerr(I::Range, O::Destination, Some(1), Some(0), 0),
    );
    assert!(v.lock().unwrap().is_empty());
    drop(g);
    drop(_same);
    drop(j3);
    let l = lim(64, 1000, 1);
    let c = ctx(l, slots());
    let j = job(&c, l);
    let src = zero_source(&j, 64);
    let (v, g) = log(&c);
    err(
        j.copy_with_patch(&src, range(0, 1), patch(0, 1, 2), &z()),
        bound(
            C::ResidentLimit,
            D::ResidentBytes,
            L::Context,
            65,
            64,
            1,
            None,
        ),
    );
    assert!(v.lock().unwrap().is_empty());
    drop(g);
    let c = ctx(lim(100, 1000, 2), slots());
    let a = job(&c, lim(100, 1000, 1));
    let src = zero_source(&a, 40);
    let share = src.share();
    drop(src);
    drop(a);
    let j = job(&c, lim(49, 1000, 1));
    let src = j.pin(&share, &z()).unwrap();
    let (v, g) = log(&c);
    err(
        j.copy_with_patch(&src, range(0, 10), patch(0, 0, 2), &z()),
        bound(C::ResidentLimit, D::ResidentBytes, L::Job, 50, 49, 10, None),
    );
    assert!(v.lock().unwrap().is_empty());
    drop(g);
    let l = lim(64, 17, 1);
    let c = ctx(l, slots());
    let j = job(&c, l);
    let src = zero_source(&j, 10);
    let (v, g) = log(&c);
    err(
        j.copy_with_patch(&src, range(0, 5), patch(1, 2, 2), &z()),
        bound(C::WorkLimit, D::WorkCredits, L::Context, 18, 17, 5, None),
    );
    assert!(v.lock().unwrap().is_empty());
    drop(g);
    let c = ctx(lim(100, 100, 2), slots());
    let a = job(&c, lim(100, 100, 1));
    let src = zero_source(&a, 10);
    let share = src.share();
    drop(src);
    drop(a);
    let j = job(&c, lim(100, 7, 1));
    let src = j.pin(&share, &z()).unwrap();
    let (v, g) = log(&c);
    err(
        j.copy_with_patch(&src, range(0, 5), patch(1, 2, 2), &z()),
        bound(C::WorkLimit, D::WorkCredits, L::Job, 8, 7, 5, None),
    );
    assert!(v.lock().unwrap().is_empty());
    drop(g);
    let l = lim(100, 100, 1);
    let c = ctx(l, LedgerSlotsV1 { pins: 1, ..slots() });
    let j = job(&c, l);
    let src = zero_source(&j, 10);
    let (v, g) = log(&c);
    err(
        j.copy_with_patch(&src, range(0, 5), patch(0, 0, 2), &z()),
        bound(C::MetadataLimit, D::PinSlots, L::Metadata, 2, 1, 5, None),
    );
    assert!(v.lock().unwrap().is_empty());
    drop(g);
}
#[test]
fn copy_patch_resource_public_cancellation() {
    let case = &CASES[5];
    let l = lim(2000, 5000, 1);
    // 13 frozen points; selector includes actual native Ok, and paid-before-write cancel.
    for cut in 0..13 {
        let c = ctx(l, slots());
        let j = job(&c, l);
        let src = zero_source(&j, 1024);
        let original = src.as_slice().as_ptr();
        let flag = Arc::new(AtomicBool::new(cut == 0));
        let f = flag.clone();
        let ev = Arc::new(Mutex::new(Vec::new()));
        let v = ev.clone();
        let ctx = c.clone();
        let chunks = case.chunks;
        let g = probe(move |p| {
            let s = ctx.snapshot().unwrap();
            let w = s.work_spent;
            v.lock().unwrap().push((p, w));
            if matches!(p, TestPoint::AfterVecDrop { .. }) && (2..12).contains(&cut) {
                assert_eq!(
                    (s.committed_bytes, s.pending_bytes),
                    (1024, 770),
                    "actual canceled target released before scalar accounting"
                );
            }
            let chosen = match cut {
                1 => p == TestPoint::AfterReservation,
                2 => matches!(p, TestPoint::AfterNative { .. }),
                3 => p == TestPoint::AfterMaterialization,
                4..=8 => {
                    matches!(p,TestPoint::BeforeCopyPatchChunk{initialized,..} if initialized==chunks[cut-4].start)
                }
                9 => matches!(p, TestPoint::BeforeCopyPatchWrite { initialized: 0, .. }),
                10 => p == TestPoint::BeforeOwnerShell,
                11 => p == TestPoint::BeforeCommit,
                12 => p == TestPoint::AfterCommit,
                _ => false,
            };
            if chosen {
                f.store(true, Ordering::Release);
            }
        });
        let r = j.copy_with_patch(&src, case.range, case.patch, &flag);
        let paid = match cut {
            0..=3 => 0,
            4..=8 => case.chunks[cut - 4].before,
            9 => 512,
            _ => 1283,
        };
        let actual = (cut >= 2).then_some(770);
        if cut == 12 {
            let (out, receipt) = r.unwrap();
            check_trace(case, 1024, &ev.lock().unwrap(), receipt, &out, &src);
            drop(out);
        } else {
            err(r, cancel(770, actual));
        }
        let a = u64::from(cut >= 2);
        snap(&c, 1024, 0, 1024 + paid, 1 + a, 1 + a, 1 + a);
        let v = ev.lock().unwrap();
        let writes: Vec<_> = v
            .iter()
            .filter_map(|(p, w)| {
                if let TestPoint::BeforeCopyPatchWrite {
                    initialized, chunk, ..
                } = p
                {
                    Some((*initialized, *chunk, *w))
                } else {
                    None
                }
            })
            .collect();
        let exp: Vec<_> = case
            .chunks
            .iter()
            .filter(|ch| ch.after <= paid)
            .map(|ch| (ch.start, ch.len, 1024 + ch.after))
            .collect();
        assert_eq!(writes, exp, "cancel cut {cut}");
        assert_eq!(
            v.iter()
                .filter(|(p, _)| matches!(
                    p,
                    TestPoint::ActualCopyPatchRead { .. } | TestPoint::ActualCopyPatchFill { .. }
                ))
                .count(),
            exp.len()
        );
        assert_eq!(
            v.iter()
                .filter(|(p, _)| matches!(p, TestPoint::AfterCopyPatchChunk { .. }))
                .count(),
            exp.len()
        );
        drop(v);
        drop(g);
        assert_eq!(src.as_slice().as_ptr(), original);
        assert!(src.as_slice().iter().all(|&x| x == 0));
    }
    let c = ctx(l, slots());
    let j = job(&c, l);
    let src = zero_source(&j, 1024);
    let flag = Arc::new(z());
    let f = flag.clone();
    TEST_RESERVE_EXTRA.with(|x| x.set(usize::MAX - 770));
    let g = probe(move |p| {
        if p == TestPoint::BeforeNative {
            f.store(true, Ordering::Release);
        }
    });
    err(
        j.copy_with_patch(&src, case.range, case.patch, &flag),
        le(
            C::Alloc,
            Some(D::ResidentBytes),
            None,
            None,
            None,
            770,
            None,
        ),
    );
    snap(&c, 1024, 0, 1024, 2, 1, 1);
    drop(g);
}
#[test]
fn copy_patch_resource_public_races() {
    let case = &CASES[5];
    let c = ctx(lim(2000, 2307, 2), slots());
    let a = job(&c, lim(2000, 2307, 1));
    let b = job(&c, lim(2000, 700, 1));
    let src = zero_source(&a, 1024);
    let q = Arc::new(Barrier::new(2));
    let ar = &a;
    let sr = &src;
    std::thread::scope(|sc| {
        let gate = q.clone();
        let t = sc.spawn(move || {
            let g = probe(move |p| {
                if matches!(
                    p,
                    TestPoint::BeforeCopyPatchChunk {
                        initialized: 257,
                        ..
                    }
                ) {
                    gate.wait();
                    gate.wait();
                }
            });
            err(
                ar.copy_with_patch(sr, case.range, case.patch, &z()),
                bound(
                    C::WorkLimit,
                    D::WorkCredits,
                    L::Context,
                    2494,
                    2307,
                    770,
                    Some(770),
                ),
            );
            drop(g);
        });
        q.wait();
        snap(&c, 1024, 770, 1538, 2, 2, 2);
        b.debit_work(700, &z()).unwrap();
        q.wait();
        t.join().unwrap();
    });
    snap(&c, 1024, 0, 2238, 2, 2, 2);
    assert_eq!(
        (
            a.snapshot().unwrap().work_spent,
            b.snapshot().unwrap().work_spent
        ),
        (1538, 700)
    );
    assert!(src.as_slice().iter().all(|&v| v == 0));
    let l = lim(1794, 10000, 1);
    let c = ctx(
        l,
        LedgerSlotsV1 {
            owners: 3,
            ..slots()
        },
    );
    let a = job(&c, l);
    let src = zero_source(&a, 1024);
    let q = Arc::new(Barrier::new(2));
    let ar = &a;
    let sr = &src;
    std::thread::scope(|sc| {
        let gate = q.clone();
        let t = sc.spawn(move || {
            let g = probe(move |p| {
                if p == TestPoint::AfterReservation {
                    gate.wait();
                    gate.wait();
                }
            });
            let (out, r) = ar
                .copy_with_patch(sr, case.range, case.patch, &z())
                .unwrap();
            assert_eq!(r.work_credits, 1283);
            drop(g);
            drop(out);
        });
        q.wait();
        snap(&c, 1024, 770, 1024, 1, 1, 1);
        err(
            a.copy_with_patch(&src, case.range, case.patch, &z()),
            bound(
                C::ResidentLimit,
                D::ResidentBytes,
                L::Context,
                2564,
                1794,
                770,
                None,
            ),
        );
        q.wait();
        t.join().unwrap();
    });
    snap(&c, 1024, 0, 2307, 2, 2, 2);
}
#[test]
fn copy_patch_resource_public_actual_capacity() {
    let l = lim(112, 1000, 1);
    let c = ctx(l, slots());
    let j = job(&c, l);
    let src = zero_source(&j, 64);
    let flag = Arc::new(z());
    let f = flag.clone();
    let ct = c.clone();
    TEST_RESERVE_EXTRA.with(|x| x.set(32));
    let g = probe(move |p| match p {
        TestPoint::AfterNative {
            requested, actual, ..
        } => {
            assert_eq!((requested, actual), (32, 64));
            f.store(true, Ordering::Release);
        }
        TestPoint::AfterVecDrop { owner: None } => snap(&ct, 64, 32, 64, 2, 2, 1),
        TestPoint::BeforeCopyPatchChunk { .. } => panic!("unexpected data read"),
        _ => {}
    });
    err(
        j.copy_with_patch(&src, range(0, 32), patch(0, 32, 3), &flag),
        bound(
            C::ResidentLimit,
            D::ResidentBytes,
            L::Context,
            128,
            112,
            32,
            Some(64),
        ),
    );
    snap(&c, 64, 0, 64, 2, 2, 1);
    drop(g);
    let l = lim(128, 1000, 1);
    let c = ctx(l, slots());
    let j = job(&c, l);
    let src = zero_source(&j, 64);
    TEST_RESERVE_EXTRA.with(|x| x.set(32));
    let (ev, g) = log(&c);
    let (out, r) = j
        .copy_with_patch(&src, range(0, 32), patch(0, 32, 3), &z())
        .unwrap();
    assert_eq!(
        (r.actual_capacity_bytes, r.initialized_bytes, r.work_credits),
        (64, 32, 32)
    );
    assert_eq!(out.as_slice(), &[3; 32]);
    assert_eq!(src.as_slice(), &[0; 64]);
    snap(&c, 128, 0, 96, 2, 2, 2);
    let v = ev.lock().unwrap();
    assert!(v.iter().any(|(p,_)|matches!(p,TestPoint::AfterNative{requested:32,actual:64,ptr} if *ptr==out.as_slice().as_ptr()as usize)));
    assert!(
        !v.iter()
            .any(|(p, _)| matches!(p, TestPoint::ActualCopyPatchRead { .. }))
    );
    drop(v);
    drop(g);
    drop(out);
    snap(&c, 64, 0, 96, 2, 2, 2);
}
#[test]
fn copy_patch_resource_public_adaptive() {
    let l = lim(1794, 5000, 1);
    let m = quote_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots())
        .unwrap()
        .metadata;
    let base = m.table_bytes + SHELL_BYTES;
    assert_eq!(m.metadata_bytes, base + 512);
    let case = &CASES[5];
    for stage in 0..3 {
        let c = create_resource_context_v1(
            ResourceRequestV1::AdaptiveLocalV1 {
                ceilings: l,
                host_headroom: 0,
                disk_headroom: 0,
                facts: Facts {
                    observation_id: 1,
                    address_remaining: Fact::Known(base + 2306),
                    process_group_remaining: Fact::NotApplicable,
                    commit_remaining: Fact::NotApplicable,
                    physical_available: Fact::NotApplicable,
                    disk_available: Fact::Known(100),
                    workers_available: Fact::Known(1),
                },
            },
            slots(),
            &z(),
        )
        .unwrap();
        let j = job(&c, l);
        let src = zero_source(&j, 1024);
        assert_eq!(c.snapshot().unwrap().host_epoch_materialized, base + 1280);
        let flag = Arc::new(z());
        let f = flag.clone();
        let ctx = c.clone();
        let g = probe(move |p| {
            if p == TestPoint::AfterMaterialization {
                let s = ctx.snapshot().unwrap();
                assert_eq!(
                    (s.host_epoch_materialized, s.host_epoch_unmaterialized),
                    (base + 2050, 256)
                );
            }
            if p == TestPoint::BeforeOwnerShell && stage == 0 {
                f.store(true, Ordering::Release);
            }
            if p == TestPoint::BeforeCommit {
                let s = ctx.snapshot().unwrap();
                assert_eq!(
                    (s.host_epoch_materialized, s.host_epoch_unmaterialized),
                    (base + 2306, 0)
                );
                if stage == 1 {
                    f.store(true, Ordering::Release);
                }
            }
        });
        let r = j.copy_with_patch(&src, case.range, case.patch, &flag);
        if stage < 2 {
            err(r, cancel(770, Some(770)));
        } else {
            let (out, r) = r.unwrap();
            assert_eq!(r.work_credits, 1283);
            drop(out);
        }
        drop(g);
        snap(&c, 1024, 0, 2307, 2, 2, 2);
        let e = if stage == 0 { base + 2050 } else { base + 2306 };
        assert_eq!(
            (
                c.snapshot().unwrap().host_epoch_materialized,
                c.snapshot().unwrap().host_epoch_unmaterialized
            ),
            (e, 0)
        );
        if stage != 0 {
            err(
                j.copy_with_patch(&src, range(0, 0), patch(0, 0, 0), &z()),
                bound(
                    C::HeadroomLimit,
                    D::HostAdditionalBytes,
                    L::Observed,
                    (base + 2562) as u128,
                    (base + 2306) as u128,
                    0,
                    None,
                ),
            );
        }
        drop(src);
        assert_eq!(c.snapshot().unwrap().host_epoch_materialized, e);
    }
}
