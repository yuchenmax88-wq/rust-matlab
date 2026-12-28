//! Independent public-API sequence oracle. Actual capacity is observed from admitted receipt,
//! and not presumed equal to requested length. No private hooks or fabricated owner keys.
use super::super::{ResourceLimitsV1, ResourceRequestV1};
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
fn bad<T>(got: Result<T, F64ErrorV1>, want: F64ErrorV1) {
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
fn range(offset: u64, len: u64) -> F64ElementRangeV1 {
    F64ElementRangeV1 { offset, len }
}
fn patch(offset: u64, len: u64, value: f64) -> ScalarF64PatchV1 {
    ScalarF64PatchV1 { offset, len, value }
}
fn id(slot: u32, generation: u64) -> ResourceOwnerIdV1 {
    ResourceOwnerIdV1 { slot, generation }
}
fn failure(e: ResourceLedgerErrorV1, n: u64) -> F64ErrorV1 {
    F64ErrorV1::Ledger(ResourceLedgerErrorV1 {
        requested_capacity: n.checked_mul(8),
        ..e
    })
}
fn input(operand: F64InputOperandV1, code: F64InputCodeV1, n: u64) -> F64InputErrorV1 {
    F64InputErrorV1 {
        operand,
        code,
        need: None,
        cap: None,
        index: None,
        raw_word: None,
        requested_bytes: u128::from(n) * 8,
        actual_capacity_bytes: None,
    }
}
fn check_receipt(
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
    assert_eq!(g.capacity_elements(), r.actual_capacity_elements);
    assert_eq!(g.capacity_bytes(), a);
    assert_eq!(g.len(), n);
    assert_eq!(g.as_slice().len() as u64, n);
    assert_eq!(
        g.descriptor(),
        F64VectorDescriptorV1 {
            owner,
            shape: [n, 1],
            logical_elements: n,
            capacity_elements: r.actual_capacity_elements,
            capacity_bytes: a
        }
    );
    a
}
fn fill<'j>(
    j: &'j JobBudgetV1,
    n: u64,
    value: f64,
    owner: ResourceOwnerIdV1,
) -> (PinnedF64V1<'j>, u64) {
    let (g, r) = j.allocate_f64_fill(n, value, &NO).unwrap();
    let a = check_receipt(&g, r, n, u128::from(n), owner);
    assert!(g.as_slice().iter().all(|v| v.to_bits() == value.to_bits()));
    (g, a)
}
fn setup(l: ResourceLimitsV1, s: LedgerSlotsV1) -> (ResourceContextV1, ResourceContextSnapshotV1) {
    let c = make(l, s);
    let cm = model_context(c.metadata_quote().metadata_bytes, 0);
    (c, cm)
}
struct LargeReference {
    n: u64,
    p: u64,
    total_work: u128,
    energy_num: u128,
    fill_sha: &'static str,
    patch_sha: &'static str,
    scale_sha: &'static str,
}
include!("f64-reference-table.rs");

#[test]
fn public_f64_exact_product_reference() {
    let mut counts = [0; 2];
    for &(x, alpha, want) in PRODUCTS {
        let l = limits(4096, 4096, 0, 0, 1);
        let (c, mut cm) = setup(l, slots(1, 2, 1, 2));
        let j = ok(c.open_job(l, &NO));
        opened(&mut cm, 1);
        let mut jm = model_job();
        let (g, a) = fill(&j, 1, f64::from_bits(x), id(0, 1));
        allocated(&mut cm, &mut jm, 1, a, false);
        let ptr = g.as_slice().as_ptr();
        let alias = g.share();
        let result = j.scale_f64(&g, f64::from_bits(alpha), &NO);
        if want & 0x7ff0000000000000 == 0x7ff0000000000000 {
            counts[1] += 1;
            let e = match result {
                Err(F64ErrorV1::Input(e)) => e,
                _ => panic!("expected nonfinite product"),
            };
            drop(result);
            let actual = e.actual_capacity_bytes.unwrap();
            assert_eq!(
                e,
                F64InputErrorV1 {
                    index: Some(0),
                    raw_word: Some(want),
                    actual_capacity_bytes: Some(actual),
                    ..input(F64InputOperandV1::Result, F64InputCodeV1::NonFinite, 1)
                }
            );
            assert!(actual >= 8);
            assert_eq!(actual % 8, 0);
            // Re-run against the same independently expected typed error; first
            // failure was accepted native cap with exactly one prepaid chunk.
            cm.allocator_attempts += 1;
            cm.allocator_returns += 1;
            cm.accepted_allocations += 1;
            cm.peak_resident_bytes = cm.peak_resident_bytes.max(a + actual);
            jm.peak_resident_bytes = jm.peak_resident_bytes.max(a + actual);
            cm.work_spent += 4;
            jm.work_spent += 4;
            assert_state(&c, &cm);
            assert_job(&j, &jm);
            let result = j.scale_f64(&g, f64::from_bits(alpha), &NO);
            let e = match result {
                Err(F64ErrorV1::Input(e)) => e,
                _ => panic!("expected repeat nonfinite product"),
            };
            let actual = e.actual_capacity_bytes.unwrap();
            assert!(actual >= 8);
            assert_eq!(actual % 8, 0);
            assert_eq!(
                e,
                F64InputErrorV1 {
                    index: Some(0),
                    raw_word: Some(want),
                    actual_capacity_bytes: Some(actual),
                    ..input(F64InputOperandV1::Result, F64InputCodeV1::NonFinite, 1)
                }
            );
            cm.allocator_attempts += 1;
            cm.allocator_returns += 1;
            cm.accepted_allocations += 1;
            cm.peak_resident_bytes = cm.peak_resident_bytes.max(a + actual);
            jm.peak_resident_bytes = jm.peak_resident_bytes.max(a + actual);
            cm.work_spent += 4;
            jm.work_spent += 4;
        } else {
            counts[0] += 1;
            let (o, r) = result.unwrap();
            let b = check_receipt(&o, r, 1, 4, id(1, 1));
            allocated(&mut cm, &mut jm, 4, b, false);
            assert_eq!(o.as_slice()[0].to_bits(), want);
            assert!(!alias.same_owner(&o.share()));
            assert_state(&c, &cm);
            assert_job(&j, &jm);
            drop(o);
            unpinned(&mut cm, &mut jm, b);
            released_owner(&mut cm, b);
        }
        assert_eq!(g.as_slice()[0].to_bits(), x);
        assert_eq!(g.as_slice().as_ptr(), ptr);
        assert!(alias.same_owner(&g.share()));
        assert_job(&j, &jm);
        assert_state(&c, &cm);
        drop(g);
        unpinned(&mut cm, &mut jm, a);
        drop(alias);
        released_owner(&mut cm, a);
        drop(j);
        closed(&mut cm, 1);
        assert_state(&c, &cm);
    }
    assert_eq!(counts, [78, 9]);
}

#[test]
fn public_f64_typed_preflight_and_shared_byte_ledger() {
    use F64InputCodeV1 as I;
    use F64InputOperandV1 as O;
    let l = limits(128, 1000, 0, 0, 2);
    let (c, mut cm) = setup(l, slots(2, 3, 1, 4));
    let child = limits(128, 1000, 0, 0, 1);
    let j = ok(c.open_job(child, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let (bytes, br) = ok(j.allocate_zeroed(16, &NO));
    let ba = br.actual_capacity_bytes;
    assert_eq!(br.owner, id(0, 1));
    allocated(&mut cm, &mut jm, 16, ba, false);
    let (g, a) = fill(&j, 8, -0.0, id(1, 1));
    allocated(&mut cm, &mut jm, 8, a, false);
    assert_eq!(g.as_slice().len(), 8);
    assert_ne!(bytes.owner_id(), g.owner_id());
    let alias = g.share();
    assert_eq!(alias.descriptor(), g.descriptor());
    let dup = ok(j.pin_f64(&alias, &NO));
    assert_eq!(dup.as_slice().as_ptr(), g.as_slice().as_ptr());
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    let nan = f64::from_bits(0x7ff8000000000042);
    bad(
        j.allocate_f64_fill(0, nan, &NO),
        F64ErrorV1::Input(F64InputErrorV1 {
            raw_word: Some(nan.to_bits()),
            ..input(O::Scalar, I::NonFinite, 0)
        }),
    );
    bad(
        j.allocate_f64_fill(u64::MAX, nan, &YES),
        failure(plain(Code::Cancelled), u64::MAX),
    );
    bad(
        j.allocate_f64_fill(u64::MAX, nan, &NO),
        F64ErrorV1::Input(F64InputErrorV1 {
            raw_word: Some(nan.to_bits()),
            ..input(O::Scalar, I::NonFinite, u64::MAX)
        }),
    );
    for n in [u64::MAX, (isize::MAX as u64) / 8 + 1] {
        bad(
            j.allocate_f64_fill(n, 1.0, &NO),
            failure(
                ResourceLedgerErrorV1 {
                    dimension: Some(Dim::ResidentBytes),
                    need: Some(u128::from(n) * 8),
                    cap: Some(isize::MAX as u128),
                    ..plain(Code::Representation)
                },
                n,
            ),
        );
    }
    for (r, p, op, need, cap) in [
        (
            range(u64::MAX, u64::MAX),
            patch(u64::MAX, u64::MAX, nan),
            O::Source,
            2 * u128::from(u64::MAX),
            8,
        ),
        (range(9, 0), patch(0, 0, nan), O::Source, 9, 8),
        (
            range(0, 8),
            patch(u64::MAX, u64::MAX, nan),
            O::Destination,
            2 * u128::from(u64::MAX),
            8,
        ),
        (range(8, 0), patch(1, 0, nan), O::Destination, 1, 0),
    ] {
        bad(
            j.copy_f64_with_patch(&g, r, p, &NO),
            F64ErrorV1::Input(F64InputErrorV1 {
                need: Some(need),
                cap: Some(cap),
                ..input(op, I::Range, r.len)
            }),
        );
    }
    bad(
        j.copy_f64_with_patch(&g, range(8, 0), patch(0, 0, nan), &NO),
        F64ErrorV1::Input(F64InputErrorV1 {
            raw_word: Some(nan.to_bits()),
            ..input(O::Scalar, I::NonFinite, 0)
        }),
    );
    let j2 = ok(c.open_job(child, &NO));
    opened(&mut cm, 1);
    let mut jm2 = model_job();
    let other = ok(j2.pin_f64(&alias, &NO));
    pinned(&mut cm, &mut jm2, a);
    bad(
        j.scale_f64(&other, nan, &NO),
        F64ErrorV1::Input(input(O::Source, I::WrongJob, 8)),
    );
    let cc = make(l, slots(1, 1, 1, 1));
    let jj = ok(cc.open_job(child, &NO));
    let (foreign, _) = fill(&jj, 8, 1.0, id(0, 1));
    bad(
        j.scale_f64(&foreign, nan, &NO),
        F64ErrorV1::Input(input(O::Source, I::ForeignContext, 8)),
    );
    // Both primitive types share the same numeric resident cap.
    let need = ba + a + 64;
    if need > 128 {
        bad(
            j.scale_f64(&g, 1.0, &NO),
            failure(
                bound(
                    Code::ResidentLimit,
                    Dim::ResidentBytes,
                    Layer::Context,
                    u128::from(need),
                    128,
                ),
                8,
            ),
        );
    } else {
        panic!("initial byte + f64 owners should consume at least 80 bytes");
    }
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    assert_job(&j2, &jm2);
    drop(other);
    unpinned(&mut cm, &mut jm2, a);
    drop(j2);
    closed(&mut cm, 1);
    drop(dup);
    assert_job(&j, &jm);
    drop(g);
    unpinned(&mut cm, &mut jm, a);
    drop(alias);
    released_owner(&mut cm, a);
    drop(bytes);
    unpinned(&mut cm, &mut jm, ba);
    released_owner(&mut cm, ba);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}

#[test]
fn public_f64_nonuniform_patch_and_mid_chunk_overflow() {
    let l = limits(1 << 20, 1 << 20, 0, 0, 1);
    let (c, mut cm) = setup(l, slots(1, 2, 1, 2));
    let j = ok(c.open_job(l, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let (g, a) = fill(&j, 513, -0.0, id(0, 1));
    allocated(&mut cm, &mut jm, 513, a, false);
    let (p, r) = j
        .copy_f64_with_patch(&g, range(0, 513), patch(257, 1, f64::MAX), &NO)
        .unwrap();
    let b = check_receipt(&p, r, 513, 1025, id(1, 1));
    allocated(&mut cm, &mut jm, 1025, b, false);
    assert!(
        g.as_slice()
            .iter()
            .all(|v| v.to_bits() == (-0.0f64).to_bits())
    );
    for (i, v) in p.as_slice().iter().enumerate() {
        assert_eq!(
            v.to_bits(),
            if i == 257 {
                f64::MAX.to_bits()
            } else {
                (-0.0f64).to_bits()
            }
        );
    }
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    drop(g);
    unpinned(&mut cm, &mut jm, a);
    released_owner(&mut cm, a);
    let e = match j.scale_f64(&p, 2.0, &NO) {
        Err(F64ErrorV1::Input(e)) => e,
        _ => panic!("expected nonfinite index"),
    };
    let actual = e.actual_capacity_bytes.unwrap();
    assert!(actual >= 4104);
    assert_eq!(actual % 8, 0);
    assert_eq!(
        e,
        F64InputErrorV1 {
            index: Some(257),
            raw_word: Some(f64::INFINITY.to_bits()),
            actual_capacity_bytes: Some(actual),
            ..input(F64InputOperandV1::Result, F64InputCodeV1::NonFinite, 513)
        }
    );
    cm.allocator_attempts += 1;
    cm.allocator_returns += 1;
    cm.accepted_allocations += 1;
    cm.peak_resident_bytes = cm.peak_resident_bytes.max(b + actual);
    jm.peak_resident_bytes = jm.peak_resident_bytes.max(b + actual);
    cm.work_spent += 2048;
    jm.work_spent += 2048; // two paid chunks, index257 failed
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    // Retry with a valid full-copy range excluding the overflow value; generation consumed by failed native output.
    let (q, r) = j
        .copy_f64_with_patch(&p, range(256, 3), patch(1, 1, f64::from_bits(1)), &NO)
        .unwrap();
    let a = check_receipt(&q, r, 3, 5, id(0, 3));
    allocated(&mut cm, &mut jm, 5, a, false);
    assert_eq!(
        q.as_slice().iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        [1 << 63, 1, 1 << 63]
    );
    assert_eq!(p.as_slice()[257].to_bits(), f64::MAX.to_bits());
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    drop(q);
    unpinned(&mut cm, &mut jm, a);
    released_owner(&mut cm, a);
    drop(p);
    unpinned(&mut cm, &mut jm, b);
    released_owner(&mut cm, b);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}

fn hex_digest(v: &[f64]) -> String {
    crate::content_digest::sha256_f64_le(v)
        .unwrap()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn large_case(r: &LargeReference) {
    // Finite explicit budget, no OS capacity assumption. This test is separately
    // invoked only on a supervised worker approved for the actual size.
    let l = limits(256 << 20, 100_000_000, 0, 0, 1);
    let (c, mut cm) = setup(l, slots(1, 2, 1, 2));
    let j = ok(c.open_job(l, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let n = r.n;
    let p = r.p;
    let t = std::time::Instant::now();
    let (g, receipt) = j.allocate_f64_fill(n, 1.25, &NO).unwrap();
    let fill_ns = t.elapsed().as_nanos();
    let a = check_receipt(&g, receipt, n, u128::from(n), id(0, 1));
    allocated(&mut cm, &mut jm, u128::from(n), a, false);
    assert_eq!(hex_digest(g.as_slice()), r.fill_sha);
    let t = std::time::Instant::now();
    let (o, rr) = j
        .copy_f64_with_patch(&g, range(0, n), patch(p, p, -2.5), &NO)
        .unwrap();
    let patch_ns = t.elapsed().as_nanos();
    let b = check_receipt(&o, rr, n, 2 * u128::from(n) - u128::from(p), id(1, 1));
    allocated(
        &mut cm,
        &mut jm,
        2 * u128::from(n) - u128::from(p),
        b,
        false,
    );
    assert_eq!(hex_digest(g.as_slice()), r.fill_sha);
    assert_eq!(hex_digest(o.as_slice()), r.patch_sha);
    for (i, v) in o.as_slice().iter().enumerate() {
        assert_eq!(
            v.to_bits(),
            if (p..2 * p).contains(&(i as u64)) {
                (-2.5f64).to_bits()
            } else {
                1.25f64.to_bits()
            }
        );
    }
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    drop(g);
    unpinned(&mut cm, &mut jm, a);
    released_owner(&mut cm, a);
    let t = std::time::Instant::now();
    let (z, rr) = j.scale_f64(&o, 0.5, &NO).unwrap();
    let scale_ns = t.elapsed().as_nanos();
    let d = check_receipt(&z, rr, n, 4 * u128::from(n), id(0, 2));
    allocated(&mut cm, &mut jm, 4 * u128::from(n), d, false);
    assert_eq!(hex_digest(o.as_slice()), r.patch_sha);
    let mut energy = 0u128;
    let mut max_residual = 0u64;
    for (i, x) in z.as_slice().iter().enumerate() {
        let patched = (p..2 * p).contains(&(i as u64));
        let expected = if patched {
            0xbff4000000000000
        } else {
            0x3fe4000000000000
        };
        assert_eq!(x.to_bits(), expected);
        // Actual observed value mapped to its exact integer numerator in units of 1/8.
        let actual_num = if x.to_bits() == 0xbff4000000000000 {
            -10i64
        } else if x.to_bits() == 0x3fe4000000000000 {
            5
        } else {
            panic!("unexpected raw bits")
        };
        let expected_num = if patched { -10i64 } else { 5 };
        max_residual = max_residual.max((actual_num - expected_num).unsigned_abs());
        energy += u128::from(actual_num.unsigned_abs()).pow(2);
    }
    let digest = hex_digest(z.as_slice());
    assert_eq!(digest, r.scale_sha);
    assert_eq!(energy, r.energy_num);
    assert_eq!(max_residual, 0);
    assert_eq!(cm.work_spent, r.total_work);
    assert_job(&j, &jm);
    assert_state(&c, &cm);
    println!(
        "F64_SCALE_PROOF n={n} p={p} fill_cap={a} patch_cap={b} scale_cap={d} peak_numeric={} work={} energy_num={energy} energy_den=64 residual_num={max_residual} digest={digest} elapsed_fill_ns={fill_ns} elapsed_patch_ns={patch_ns} elapsed_scale_ns={scale_ns}",
        cm.peak_resident_bytes, cm.work_spent
    );
    drop(z);
    unpinned(&mut cm, &mut jm, d);
    released_owner(&mut cm, d);
    drop(o);
    unpinned(&mut cm, &mut jm, b);
    released_owner(&mut cm, b);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
#[test]
#[ignore = "supervised explicit 1M native vector proof"]
fn public_f64_scale_1m() {
    large_case(&LARGE[0]);
}
#[test]
#[ignore = "supervised explicit 10M native vector proof"]
fn public_f64_scale_10m() {
    large_case(&LARGE[1]);
}
