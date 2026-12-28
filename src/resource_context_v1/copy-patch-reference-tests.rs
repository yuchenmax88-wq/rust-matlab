//! Independent public-API sequence oracle. Actual capacity is observed from admitted receipt,
//! and not presumed equal to requested length. No private hooks or fabricated owner keys.
use super::super::{EnvironmentFactsV1, ResourceFactV1, ResourceLimitsV1, ResourceRequestV1};
use super::*;
use ResourceLedgerCodeV1 as Code;
use ResourceLedgerDimensionV1 as Dim;
use ResourceLedgerLayerV1 as Layer;
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
static YES: AtomicBool = AtomicBool::new(true);
fn limits(r: u64, w: u128, p: u64, d: u64, k: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: p,
        disk_bytes: d,
        workers: k,
    }
}
fn slots(j: u32, o: u32, r: u32, p: u32) -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: j,
        owners: o,
        reservations: r,
        pins: p,
        metadata_bytes: u64::MAX,
    }
}
fn plain(code: Code) -> ResourceLedgerErrorV1 {
    ResourceLedgerErrorV1 {
        code,
        dimension: None,
        layer: None,
        need: None,
        cap: None,
        requested_capacity: None,
        actual_capacity: None,
        policy_error: None,
    }
}
fn bound(code: Code, dim: Dim, layer: Layer, need: u128, cap: u128) -> ResourceLedgerErrorV1 {
    ResourceLedgerErrorV1 {
        dimension: Some(dim),
        layer: Some(layer),
        need: Some(need),
        cap: Some(cap),
        ..plain(code)
    }
}
fn request_error(e: ResourceLedgerErrorV1, n: u64) -> ResourceLedgerErrorV1 {
    ResourceLedgerErrorV1 {
        requested_capacity: Some(n),
        ..e
    }
}
fn bad<T>(got: Result<T, CopyPatchErrorV1>, want: CopyPatchErrorV1) {
    match got {
        Err(e) => assert_eq!(e, want),
        Ok(_) => panic!("unexpected success"),
    }
}
fn ok<T>(got: Result<T, ResourceLedgerErrorV1>) -> T {
    got.unwrap()
}
fn make(l: ResourceLimitsV1, s: LedgerSlotsV1) -> ResourceContextV1 {
    ok(create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        s,
        &NO,
    ))
}
fn model_context(meta: u64, materialized: u64) -> ResourceContextSnapshotV1 {
    ResourceContextSnapshotV1 {
        committed_bytes: 0,
        pending_bytes: 0,
        peak_resident_bytes: 0,
        work_spent: 0,
        payload_spent: 0,
        disk_reserved: 0,
        workers_held: 0,
        active_jobs: 0,
        live_owners: 0,
        live_reservations: 0,
        live_pin_slots: 0,
        metadata_bytes: meta,
        host_epoch_unmaterialized: 0,
        host_epoch_materialized: materialized,
        pressure_unknown: false,
        allocator_attempts: 0,
        allocator_returns: 0,
        accepted_allocations: 0,
        health: ResourceLedgerHealthV1::Ready,
        live_job_slots: 0,
        leaked_jobs: 0,
        retired_jobs: 0,
        retired_owners: 0,
        retired_reservations: 0,
        retired_pins: 0,
    }
}
fn model_job() -> ResourceJobSnapshotV1 {
    ResourceJobSnapshotV1 {
        pinned_bytes: 0,
        pending_bytes: 0,
        peak_resident_bytes: 0,
        work_spent: 0,
        payload_spent: 0,
        disk_reserved: 0,
        workers_held: 1,
        distinct_pins: 0,
        live_reservations: 0,
    }
}
fn assert_state(c: &ResourceContextV1, e: &ResourceContextSnapshotV1) {
    assert_eq!(ok(c.snapshot()), *e)
}
fn assert_job(j: &JobBudgetV1, e: &ResourceJobSnapshotV1) {
    assert_eq!(ok(j.snapshot()), *e)
}
fn opened(c: &mut ResourceContextSnapshotV1, k: u32) {
    c.active_jobs += 1;
    c.live_job_slots += 1;
    c.workers_held += k;
}
fn closed(c: &mut ResourceContextSnapshotV1, k: u32) {
    c.active_jobs -= 1;
    c.live_job_slots -= 1;
    c.workers_held -= k;
}
fn allocated(
    c: &mut ResourceContextSnapshotV1,
    j: &mut ResourceJobSnapshotV1,
    work: u128,
    a: u64,
    adaptive: bool,
) {
    c.committed_bytes += a;
    c.peak_resident_bytes = c.peak_resident_bytes.max(c.committed_bytes);
    c.live_owners += 1;
    c.live_pin_slots += 1;
    c.work_spent += work;
    c.allocator_attempts += 1;
    c.allocator_returns += 1;
    c.accepted_allocations += 1;
    if adaptive {
        c.host_epoch_materialized += a + 256;
    }
    j.pinned_bytes += a;
    j.peak_resident_bytes = j.peak_resident_bytes.max(j.pinned_bytes);
    j.distinct_pins += 1;
    j.work_spent += work;
}
fn released_owner(c: &mut ResourceContextSnapshotV1, a: u64) {
    c.live_owners -= 1;
    c.committed_bytes -= a;
}
fn pinned(c: &mut ResourceContextSnapshotV1, j: &mut ResourceJobSnapshotV1, a: u64) {
    c.live_pin_slots += 1;
    j.distinct_pins += 1;
    j.pinned_bytes += a;
    j.peak_resident_bytes = j.peak_resident_bytes.max(j.pinned_bytes);
}
fn unpinned(c: &mut ResourceContextSnapshotV1, j: &mut ResourceJobSnapshotV1, a: u64) {
    c.live_pin_slots -= 1;
    j.distinct_pins -= 1;
    j.pinned_bytes -= a;
}
fn range(offset: u64, len: u64) -> ByteRangeV1 {
    ByteRangeV1 { offset, len }
}
fn patch(offset: u64, len: u64, value: u8) -> ScalarBytePatchV1 {
    ScalarBytePatchV1 { offset, len, value }
}
fn id(slot: u32, generation: u64) -> ResourceOwnerIdV1 {
    ResourceOwnerIdV1 { slot, generation }
}
fn err(e: ResourceLedgerErrorV1, n: u64) -> CopyPatchErrorV1 {
    CopyPatchErrorV1::Ledger(request_error(e, n))
}
fn input(
    operand: CopyPatchInputOperandV1,
    code: CopyPatchInputCodeV1,
    need: Option<u128>,
    cap: Option<u128>,
    n: u64,
) -> CopyPatchErrorV1 {
    CopyPatchErrorV1::Input(CopyPatchInputErrorV1 {
        operand,
        code,
        need,
        cap,
        requested_capacity: n,
        actual_capacity: None,
    })
}
fn open(
    c: &ResourceContextV1,
    l: ResourceLimitsV1,
) -> (
    JobBudgetV1,
    ResourceContextSnapshotV1,
    ResourceJobSnapshotV1,
) {
    let j = ok(c.open_job(l, &NO));
    let mut cm = model_context(c.metadata_quote().metadata_bytes, 0);
    opened(&mut cm, 1);
    (j, cm, model_job())
}
fn zero<'j>(j: &'j JobBudgetV1, n: u64, owner: ResourceOwnerIdV1) -> (PinnedBytesV1<'j>, u64) {
    let (g, r) = ok(j.allocate_zeroed(n, &NO));
    let a = r.actual_capacity_bytes;
    assert_eq!(r.owner, owner);
    assert_eq!(g.owner_id(), owner);
    assert_eq!(r.requested_bytes, n);
    assert_eq!(r.initialized_bytes, n);
    assert_eq!(r.work_credits, u128::from(n));
    assert!(a >= n);
    assert_eq!(g.capacity_bytes(), a);
    assert_eq!(g.as_slice().len() as u64, n);
    assert!(g.as_slice().iter().all(|&b| b == 0));
    (g, a)
}
// Independent oracle uses original-coordinate direct indexing and scalar
// membership predicate, not the production prefix/fill/suffix algorithm.
fn reference(old: &[u8], r: ByteRangeV1, p: ScalarBytePatchV1) -> Vec<u8> {
    (0..r.len)
        .map(|i| {
            if i >= p.offset && i - p.offset < p.len {
                p.value
            } else {
                old[(r.offset + i) as usize]
            }
        })
        .collect()
}
fn work(r: ByteRangeV1, p: ScalarBytePatchV1) -> u128 {
    2 * u128::from(r.len) - u128::from(p.len)
}
fn copy<'j>(
    j: &'j JobBudgetV1,
    source: &PinnedBytesV1<'_>,
    old: &[u8],
    r: ByteRangeV1,
    p: ScalarBytePatchV1,
    owner: ResourceOwnerIdV1,
) -> (PinnedBytesV1<'j>, u64) {
    assert_eq!(source.as_slice(), old);
    let original_ptr = source.as_slice().as_ptr();
    let alias = source.share();
    let wanted = reference(old, r, p);
    let (g, receipt) = j.copy_with_patch(source, r, p, &NO).unwrap();
    let a = receipt.actual_capacity_bytes;
    assert_eq!(receipt.owner, owner);
    assert_eq!(g.owner_id(), owner);
    assert_eq!(receipt.requested_bytes, r.len);
    assert_eq!(receipt.initialized_bytes, r.len);
    assert_eq!(receipt.work_credits, work(r, p));
    assert!(a >= r.len);
    assert_eq!(g.capacity_bytes(), a);
    assert_eq!(g.as_slice(), wanted.as_slice());
    assert_eq!(source.as_slice(), old);
    assert_eq!(source.as_slice().as_ptr(), original_ptr);
    assert!(source.share().same_owner(&alias));
    assert!(!g.share().same_owner(&alias));
    (g, a)
}

#[test]
fn public_copy_patch_nonzero_views_and_aliases() {
    let l = limits(1 << 20, 1 << 20, 0, 0, 1);
    let c = make(l, slots(1, 2, 1, 2));
    let (j, mut cm, mut jm) = open(&c, l);
    let (mut g, mut a) = zero(&j, 7, id(0, 1));
    allocated(&mut cm, &mut jm, 7, a, false);
    let mut original = [0; 7];
    for (i, v) in [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77]
        .into_iter()
        .enumerate()
    {
        let r = range(0, 7);
        let p = patch(i as u64, 1, v);
        let seq = i as u64 + 1;
        let owner = id((seq % 2) as u32, seq / 2 + 1);
        let (next, b) = copy(&j, &g, &original, r, p, owner);
        allocated(&mut cm, &mut jm, 13, b, false);
        assert_state(&c, &cm);
        assert_job(&j, &jm);
        original[i] = v;
        assert_eq!(next.as_slice(), original);
        drop(g);
        unpinned(&mut cm, &mut jm, a);
        released_owner(&mut cm, a);
        g = next;
        a = b;
        assert_state(&c, &cm);
        assert_job(&j, &jm);
    }
    let alias = g.share();
    let duplicate = ok(j.pin(&alias, &NO));
    assert_eq!(duplicate.as_slice().as_ptr(), g.as_slice().as_ptr());
    assert_job(&j, &jm);
    assert_state(&c, &cm);
    // Source retained. Every new view result uses slot0, with increasing generation.
    let valid = [
        (range(1, 5), patch(2, 2, 0xb2)),
        (range(0, 7), patch(0, 1, 0x11)), // same byte still distinct owner
        (range(0, 7), patch(6, 1, 0xff)),
        (range(1, 5), patch(0, 5, 0x90)),
        (range(2, 3), patch(3, 0, 0xff)),
        (range(3, 2), patch(0, 0, 0x00)),
        (range(7, 0), patch(0, 0, 0xff)),
    ];
    for (i, (r, p)) in valid.into_iter().enumerate() {
        let (next, b) = copy(&j, &duplicate, &original, r, p, id(0, 5 + i as u64));
        if i == 0 {
            assert_eq!(next.as_slice(), [0x22, 0x33, 0xb2, 0xb2, 0x66]);
        }
        allocated(&mut cm, &mut jm, work(r, p), b, false);
        assert_job(&j, &jm);
        assert_state(&c, &cm);
        drop(next);
        unpinned(&mut cm, &mut jm, b);
        released_owner(&mut cm, b);
        assert_eq!(g.as_slice(), original);
        assert_job(&j, &jm);
        assert_state(&c, &cm);
    }
    drop(duplicate);
    assert_job(&j, &jm);
    drop(g);
    unpinned(&mut cm, &mut jm, a);
    assert_state(&c, &cm);
    drop(alias);
    released_owner(&mut cm, a);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}

#[test]
fn public_copy_patch_range_identity_and_precedence() {
    use CopyPatchInputCodeV1 as I;
    use CopyPatchInputOperandV1 as O;
    let l = limits(1024, 1024, 0, 0, 2);
    let c = make(l, slots(2, 2, 2, 3));
    let child = limits(1024, 1024, 0, 0, 1);
    let (j, mut cm, mut jm) = open(&c, child);
    let (g, a) = zero(&j, 8, id(0, 1));
    allocated(&mut cm, &mut jm, 8, a, false);
    let j2 = ok(c.open_job(child, &NO));
    opened(&mut cm, 1);
    let mut jm2 = model_job();
    let alias = g.share();
    let other = ok(j2.pin(&alias, &NO));
    pinned(&mut cm, &mut jm2, a);
    let c3 = make(l, slots(1, 1, 1, 1));
    let j3 = ok(c3.open_job(child, &NO));
    let (foreign, _) = zero(&j3, 8, id(0, 1));
    let r = range(u64::MAX, u64::MAX);
    let p = patch(u64::MAX, u64::MAX, 0x88);
    bad(
        j.copy_with_patch(&foreign, r, p, &YES),
        err(plain(Code::Cancelled), r.len),
    );
    bad(
        j.copy_with_patch(&foreign, r, p, &NO),
        input(O::Source, I::ForeignContext, None, None, r.len),
    );
    bad(
        j.copy_with_patch(&other, r, p, &NO),
        input(O::Source, I::WrongJob, None, None, r.len),
    );
    for (r, p, operand, need, cap) in [
        (r, p, O::Source, 2 * u128::from(u64::MAX), 8),
        (range(9, 0), p, O::Source, 9, 8),
        (range(7, 2), patch(0, 0, 0), O::Source, 9, 8),
        (range(0, 8), p, O::Destination, 2 * u128::from(u64::MAX), 8),
        (range(2, 3), patch(4, 0, 0), O::Destination, 4, 3),
        (range(8, 0), patch(0, 1, 0), O::Destination, 1, 0),
        (range(2, 3), patch(2, 2, 0), O::Destination, 4, 3),
    ] {
        bad(
            j.copy_with_patch(&g, r, p, &NO),
            input(operand, I::Range, Some(need), Some(cap), r.len),
        );
    }
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    assert_job(&j2, &jm2);
    drop(other);
    unpinned(&mut cm, &mut jm2, a);
    drop(j2);
    closed(&mut cm, 1);
    drop(g);
    unpinned(&mut cm, &mut jm, a);
    drop(alias);
    released_owner(&mut cm, a);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}

#[test]
fn public_copy_patch_full_owner_and_layered_caps() {
    let l = limits(100, 1000, 0, 0, 1);
    let c = make(l, slots(1, 2, 1, 2));
    let (j, mut cm, mut jm) = open(&c, l);
    let (g, a) = zero(&j, 80, id(0, 1));
    allocated(&mut cm, &mut jm, 80, a, false);
    let n = 100 - a + 1; // exact context one-short, selected view remains <=80.
    bad(
        j.copy_with_patch(&g, range(0, n), patch(0, n, 1), &NO),
        err(
            bound(
                Code::ResidentLimit,
                Dim::ResidentBytes,
                Layer::Context,
                101,
                100,
            ),
            n,
        ),
    );
    assert_job(&j, &jm);
    assert_state(&c, &cm);
    drop(g);
    unpinned(&mut cm, &mut jm, a);
    released_owner(&mut cm, a);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);

    let l = limits(4096, 4096, 0, 0, 2);
    let c = make(l, slots(2, 2, 1, 3));
    let child = limits(4096, 4096, 0, 0, 1);
    let (j, mut cm, mut jm) = open(&c, child);
    let (g, a) = zero(&j, 80, id(0, 1));
    allocated(&mut cm, &mut jm, 80, a, false);
    let alias = g.share();
    let j2 = ok(c.open_job(limits(a, 2, 0, 0, 1), &NO));
    opened(&mut cm, 1);
    let mut jm2 = model_job();
    let p2 = ok(j2.pin(&alias, &NO));
    pinned(&mut cm, &mut jm2, a);
    bad(
        j2.copy_with_patch(&p2, range(0, 1), patch(0, 1, 1), &NO),
        err(
            bound(
                Code::ResidentLimit,
                Dim::ResidentBytes,
                Layer::Job,
                u128::from(a) + 1,
                u128::from(a),
            ),
            1,
        ),
    );
    // Exact resident cap with zero result and retained full source.
    let (o, b) = copy(&j2, &p2, &[0; 80], range(80, 0), patch(0, 0, 1), id(1, 1));
    assert_eq!(b, 0);
    allocated(&mut cm, &mut jm2, 0, b, false);
    assert_state(&c, &cm);
    assert_job(&j2, &jm2);
    drop(o);
    unpinned(&mut cm, &mut jm2, b);
    released_owner(&mut cm, b);
    drop(p2);
    unpinned(&mut cm, &mut jm2, a);
    drop(j2);
    closed(&mut cm, 1);
    // Work floor one-short (copy1 W2; scalar full patch1 W1).
    let j2 = ok(c.open_job(limits(a + 32, 1, 0, 0, 1), &NO));
    opened(&mut cm, 1);
    let mut jm2 = model_job();
    let p2 = ok(j2.pin(&alias, &NO));
    pinned(&mut cm, &mut jm2, a);
    bad(
        j2.copy_with_patch(&p2, range(0, 1), patch(0, 0, 1), &NO),
        err(
            bound(Code::WorkLimit, Dim::WorkCredits, Layer::Job, 2, 1),
            1,
        ),
    );
    let (o, b) = copy(&j2, &p2, &[0; 80], range(0, 1), patch(0, 1, 0xa5), id(1, 2));
    allocated(&mut cm, &mut jm2, 1, b, false);
    assert_eq!(o.as_slice(), [0xa5]);
    assert_job(&j2, &jm2);
    assert_state(&c, &cm);
    drop(o);
    unpinned(&mut cm, &mut jm2, b);
    released_owner(&mut cm, b);
    drop(p2);
    unpinned(&mut cm, &mut jm2, a);
    drop(j2);
    closed(&mut cm, 1);
    // Hold second owner to force metadata refusal before any resource/bytes read.
    let (o, b) = copy(&j, &g, &[0; 80], range(0, 1), patch(0, 1, 7), id(1, 3));
    allocated(&mut cm, &mut jm, 1, b, false);
    bad(
        j.copy_with_patch(&g, range(0, 80), patch(0, 80, 0), &NO),
        err(
            bound(Code::MetadataLimit, Dim::OwnerSlots, Layer::Metadata, 3, 2),
            80,
        ),
    );
    drop(o);
    unpinned(&mut cm, &mut jm, b);
    released_owner(&mut cm, b);
    drop(g);
    unpinned(&mut cm, &mut jm, a);
    drop(alias);
    released_owner(&mut cm, a);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}

#[test]
fn public_copy_patch_chunk_boundaries_large_and_noop() {
    let l = limits(8 << 20, 16 << 20, 0, 0, 1);
    let c = make(l, slots(1, 2, 1, 2));
    let (j, mut cm, mut jm) = open(&c, l);
    let n = 1u64 << 20;
    let (g, a) = zero(&j, n, id(0, 1));
    allocated(&mut cm, &mut jm, u128::from(n), a, false);
    let mut expected = vec![0; n as usize];
    // Populate a genuine nonzero 1MiB source with middle constant segment.
    let r = range(0, n);
    let p = patch(257, n - 514, 0x6d);
    let (g1, b) = copy(&j, &g, &expected, r, p, id(1, 1));
    allocated(&mut cm, &mut jm, work(r, p), b, false);
    expected[257..n as usize - 257].fill(0x6d);
    assert_eq!(g1.as_slice(), expected);
    assert_job(&j, &jm);
    assert_state(&c, &cm);
    drop(g);
    unpinned(&mut cm, &mut jm, a);
    released_owner(&mut cm, a);
    let cases = [
        (range(0, 770), patch(257, 257, 0x9c)),
        (range(1, 513), patch(255, 256, 0x22)),
        (range(257, 513), patch(256, 1, 0xff)),
        (range(n - 1025, 1025), patch(256, 513, 0x44)),
        (range(0, n), patch(256, n - 512, 0x99)),
        (range(0, n), patch(n, 0, 0xff)),
    ];
    for (i, (r, p)) in cases.into_iter().enumerate() {
        let (o, a) = copy(&j, &g1, &expected, r, p, id(0, 2 + i as u64));
        allocated(&mut cm, &mut jm, work(r, p), a, false);
        if i == 0 {
            assert_eq!(work(r, p), 1283);
        }
        assert_job(&j, &jm);
        assert_state(&c, &cm);
        drop(o);
        unpinned(&mut cm, &mut jm, a);
        released_owner(&mut cm, a);
        assert_eq!(g1.as_slice(), expected);
        assert_state(&c, &cm);
    }
    drop(g1);
    unpinned(&mut cm, &mut jm, b);
    released_owner(&mut cm, b);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
fn adaptive(l: ResourceLimitsV1, host: u64) -> ResourceRequestV1 {
    ResourceRequestV1::AdaptiveLocalV1 {
        ceilings: l,
        host_headroom: 7,
        disk_headroom: 0,
        facts: EnvironmentFactsV1 {
            observation_id: 19,
            address_remaining: ResourceFactV1::Known(host),
            process_group_remaining: ResourceFactV1::NotApplicable,
            commit_remaining: ResourceFactV1::NotApplicable,
            physical_available: ResourceFactV1::NotApplicable,
            disk_available: ResourceFactV1::Unknown,
            workers_available: ResourceFactV1::Known(1),
        },
    }
}
#[test]
fn public_copy_patch_adaptive_epoch_and_max_work() {
    let l = limits(4096, u128::MAX, 0, 0, 1);
    let s = slots(1, 2, 1, 2);
    let meta = ok(quote_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        s,
    ))
    .metadata
    .metadata_bytes;
    let c = ok(create_resource_context_v1(adaptive(l, meta + 7), s, &NO));
    let j = ok(c.open_job(l, &NO));
    let mut cm = model_context(meta, meta - 512);
    opened(&mut cm, 1);
    let mut jm = model_job();
    let (g, a) = zero(&j, 0, id(0, 1));
    assert_eq!(a, 0);
    allocated(&mut cm, &mut jm, 0, a, true);
    let r = range(0, 0);
    let p = patch(0, 0, 0x77);
    let (o, b) = copy(&j, &g, &[], r, p, id(1, 1));
    assert_eq!(b, 0);
    allocated(&mut cm, &mut jm, 0, b, true);
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    drop(o);
    unpinned(&mut cm, &mut jm, b);
    released_owner(&mut cm, b);
    bad(
        j.copy_with_patch(&g, r, p, &NO),
        err(
            bound(
                Code::HeadroomLimit,
                Dim::HostAdditionalBytes,
                Layer::Observed,
                u128::from(meta) + 256,
                u128::from(meta),
            ),
            0,
        ),
    );
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    drop(g);
    unpinned(&mut cm, &mut jm, a);
    released_owner(&mut cm, a);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);

    let c = ok(create_resource_context_v1(
        adaptive(l, meta + 7 + 4096),
        s,
        &NO,
    ));
    let j = ok(c.open_job(l, &NO));
    let mut cm = model_context(meta, meta - 512);
    opened(&mut cm, 1);
    let mut jm = model_job();
    let (g, a) = zero(&j, 8, id(0, 1));
    allocated(&mut cm, &mut jm, 8, a, true);
    let r = range(2, 5);
    let p = patch(1, 3, 0xcd);
    let (o, b) = copy(&j, &g, &[0; 8], r, p, id(1, 1));
    allocated(&mut cm, &mut jm, 7, b, true);
    assert_eq!(o.as_slice(), [0, 0xcd, 0xcd, 0xcd, 0]);
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    drop(o);
    unpinned(&mut cm, &mut jm, b);
    released_owner(&mut cm, b);
    ok(j.debit_work(u128::MAX - 15, &NO));
    cm.work_spent = u128::MAX;
    jm.work_spent = u128::MAX;
    let overflow = ResourceLedgerErrorV1 {
        dimension: Some(Dim::WorkCredits),
        layer: Some(Layer::Context),
        ..plain(Code::Overflow)
    };
    bad(
        j.copy_with_patch(&g, range(0, 1), patch(0, 1, 0x88), &NO),
        err(overflow, 1),
    );
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    let (z, b) = copy(&j, &g, &[0; 8], range(8, 0), patch(0, 0, 0), id(1, 2));
    assert_eq!(b, 0);
    allocated(&mut cm, &mut jm, 0, b, true);
    assert_state(&c, &cm);
    drop(z);
    unpinned(&mut cm, &mut jm, b);
    released_owner(&mut cm, b);
    drop(g);
    unpinned(&mut cm, &mut jm, a);
    released_owner(&mut cm, a);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
