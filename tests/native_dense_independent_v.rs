//! Independent native dense handle bridge contract; synthetic input only.
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use ruat::runtime_experimental::host::native_dense_v1::*;
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
static YES: AtomicBool = AtomicBool::new(true);
fn l(r: u64, w: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: 8 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn make(r: u64, w: u128) -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l(r, w)),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 4,
            reservations: 1,
            pins: 4,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap()
}
fn exact_err<T>(r: Result<T, NativeDenseErrorV1>, e: NativeDenseErrorV1) {
    match r {
        Ok(_) => panic!("unexpected native handle result"),
        Err(got) => assert_eq!(got, e),
    }
}
fn plain(code: ResourceLedgerCodeV1) -> ResourceLedgerErrorV1 {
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
fn bound(
    code: ResourceLedgerCodeV1,
    dim: ResourceLedgerDimensionV1,
    layer: ResourceLedgerLayerV1,
    need: u128,
    cap: u128,
) -> ResourceLedgerErrorV1 {
    ResourceLedgerErrorV1 {
        dimension: Some(dim),
        layer: Some(layer),
        need: Some(need),
        cap: Some(cap),
        ..plain(code)
    }
}
fn id(slot: u32, generation: u64) -> ResourceOwnerIdV1 {
    ResourceOwnerIdV1 { slot, generation }
}
fn shape_desc(
    shape: [u64; 2],
    n: u64,
    owner: ResourceOwnerIdV1,
    cap: u64,
) -> NativeDenseDescriptorV1 {
    NativeDenseDescriptorV1 {
        shape,
        logical_elements: n,
        owner,
        backing_bytes: cap,
    }
}
#[test]
fn independent_native_dense_shape_alias_pin_and_scale() {
    let c = make(65536, 65536);
    let j = c.open_job(l(65536, 65536), &NO).unwrap();
    let src = [1., -0., 3., 4., 5., 6.];
    let (p, r) = j.import_f64(&src, &NO).unwrap();
    let cap = r.allocation.actual_capacity_bytes;
    let before = c.snapshot().unwrap();
    let jb = j.snapshot().unwrap();
    for (axes, e) in [
        ([0, 0], NativeDenseErrorV1::ZeroAxis { axis: 1 }),
        ([1, 0], NativeDenseErrorV1::ZeroAxis { axis: 2 }),
        (
            [u64::MAX, 2],
            NativeDenseErrorV1::Extent {
                need: u128::from(u64::MAX) * 2,
                cap: u128::from(u64::MAX),
            },
        ),
        (
            [u64::MAX, 1],
            NativeDenseErrorV1::Length {
                need: u128::from(u64::MAX),
                cap: 6,
            },
        ),
        ([2, 2], NativeDenseErrorV1::Length { need: 4, cap: 6 }),
    ] {
        exact_err(NativeDenseHandleV1::from_pinned(axes, &p), e);
    }
    let a = NativeDenseHandleV1::from_pinned([2, 3], &p).unwrap();
    let b = a.reshape([3, 2]).unwrap();
    assert_eq!(a.descriptor(), shape_desc([2, 3], 6, id(0, 1), cap));
    assert_eq!(b.descriptor(), shape_desc([3, 2], 6, id(0, 1), cap));
    assert!(a.same_backing(&b));
    exact_err(a.reshape([0, 0]), NativeDenseErrorV1::ZeroAxis { axis: 1 });
    exact_err(
        a.reshape([2, 4]),
        NativeDenseErrorV1::Length { need: 8, cap: 6 },
    );
    assert_eq!(c.snapshot().unwrap(), before);
    assert_eq!(j.snapshot().unwrap(), jb);
    let pa = a.pin(&j, &NO).unwrap();
    let pb = b.pin(&j, &NO).unwrap();
    assert_eq!(pa.descriptor(), a.descriptor());
    assert_eq!(pb.descriptor(), b.descriptor());
    assert_eq!(pa.as_f64().as_ptr(), p.as_slice().as_ptr());
    assert_eq!(pb.as_f64().as_ptr(), p.as_slice().as_ptr());
    assert_eq!(pa.at(2, 1).unwrap().to_bits(), (-0.0_f64).to_bits());
    assert_eq!(pa.at(1, 3).unwrap(), 5.);
    assert_eq!(pb.at(3, 1).unwrap(), 3.);
    assert_eq!(pb.at(1, 2).unwrap(), 4.);
    for (row, col, e) in [
        (
            0,
            0,
            NativeDenseErrorV1::Index {
                axis: 1,
                index: 0,
                extent: 2,
            },
        ),
        (
            3,
            9,
            NativeDenseErrorV1::Index {
                axis: 1,
                index: 3,
                extent: 2,
            },
        ),
        (
            2,
            0,
            NativeDenseErrorV1::Index {
                axis: 2,
                index: 0,
                extent: 3,
            },
        ),
        (
            1,
            4,
            NativeDenseErrorV1::Index {
                axis: 2,
                index: 4,
                extent: 3,
            },
        ),
    ] {
        exact_err(pa.at(row, col), e);
    }
    assert_eq!(j.snapshot().unwrap(), jb);
    assert_eq!(c.snapshot().unwrap(), before);
    drop(pa);
    drop(pb);
    exact_err(
        a.pin(&j, &YES),
        NativeDenseErrorV1::Ledger(plain(ResourceLedgerCodeV1::Cancelled)),
    );
    assert_eq!(c.snapshot().unwrap(), before);
    let (d, dr) = b.scale(&j, -2., &NO).unwrap();
    assert_eq!(
        d.descriptor(),
        shape_desc([3, 2], 6, id(1, 1), dr.actual_capacity_bytes)
    );
    assert_eq!(dr.work_credits, 24);
    assert_eq!(dr.requested_elements, 6);
    assert_eq!(dr.initialized_elements, 6);
    assert_eq!(dr.requested_bytes, 48);
    assert!(!a.same_backing(&d));
    let mut want = before;
    want.committed_bytes += dr.actual_capacity_bytes;
    want.peak_resident_bytes = want.peak_resident_bytes.max(want.committed_bytes);
    want.work_spent += 24;
    want.live_owners += 1;
    want.allocator_attempts += 1;
    want.allocator_returns += 1;
    want.accepted_allocations += 1;
    assert_eq!(c.snapshot().unwrap(), want);
    let mut jw = jb;
    jw.work_spent += 24;
    jw.peak_resident_bytes = jw.peak_resident_bytes.max(cap + dr.actual_capacity_bytes);
    assert_eq!(j.snapshot().unwrap(), jw);
    let pd = d.pin(&j, &NO).unwrap();
    assert!(
        pd.as_f64()
            .iter()
            .map(|x| x.to_bits())
            .eq([-2.0f64, 0., -6., -8., -10., -12.].map(f64::to_bits))
    );
    assert!(
        p.as_slice()
            .iter()
            .map(|x| x.to_bits())
            .eq(src.map(f64::to_bits))
    );
    drop(pd);
    // Equal content from a distinct real owner must not alias.
    let (q, _) = j.import_f64(&src, &NO).unwrap();
    let eq = NativeDenseHandleV1::from_pinned([2, 3], &q).unwrap();
    assert!(!a.same_backing(&eq));
    assert_ne!(a.descriptor().owner, eq.descriptor().owner);
    drop(q);
    drop(eq);
    drop(p);
    drop(j);
    let snap = c.snapshot().unwrap();
    assert_eq!(snap.live_owners, 2);
    assert_eq!(snap.live_pin_slots, 0);
    let foreign = make(65536, 65536);
    let f = foreign.open_job(l(65536, 65536), &NO).unwrap();
    let f0 = foreign.snapshot().unwrap();
    exact_err(
        a.pin(&f, &NO),
        NativeDenseErrorV1::Ledger(plain(ResourceLedgerCodeV1::ForeignOwner)),
    );
    exact_err(
        a.scale(&f, f64::NAN, &NO),
        NativeDenseErrorV1::Ledger(plain(ResourceLedgerCodeV1::ForeignOwner)),
    );
    assert_eq!(foreign.snapshot().unwrap(), f0);
    drop(f);
    let short = c.open_job(l(cap - 1, 65536), &NO).unwrap();
    let s0 = c.snapshot().unwrap();
    let sj = short.snapshot().unwrap();
    exact_err(
        a.pin(&short, &NO),
        NativeDenseErrorV1::Ledger(bound(
            ResourceLedgerCodeV1::ResidentLimit,
            ResourceLedgerDimensionV1::ResidentBytes,
            ResourceLedgerLayerV1::Job,
            u128::from(cap),
            u128::from(cap - 1),
        )),
    );
    assert_eq!(c.snapshot().unwrap(), s0);
    assert_eq!(short.snapshot().unwrap(), sj);
    drop(short);
    let next = c.open_job(l(cap, 65536), &NO).unwrap();
    let p2 = a.pin(&next, &NO).unwrap();
    assert!(
        p2.as_f64()
            .iter()
            .map(|v| v.to_bits())
            .eq(src.map(f64::to_bits))
    );
    drop(p2);
    drop(next);
    drop(a);
    assert_eq!(c.snapshot().unwrap().live_owners, 2);
    drop(b);
    assert_eq!(c.snapshot().unwrap().live_owners, 1);
    drop(d);
    assert_eq!(c.snapshot().unwrap().live_owners, 0);
    assert_eq!(c.snapshot().unwrap().committed_bytes, 0);
}
#[test]
fn independent_native_dense_scale_overflow_and_capacity_refusal() {
    let c = make(65536, 65536);
    let j = c.open_job(l(65536, 65536), &NO).unwrap();
    let (p, _) = j.import_f64(&[f64::MAX, 1.], &NO).unwrap();
    let a = NativeDenseHandleV1::from_pinned([1, 2], &p).unwrap();
    let before = c.snapshot().unwrap();
    let jb = j.snapshot().unwrap();
    let nan = f64::from_bits(0x7ff8000000000001);
    exact_err(
        a.scale(&j, nan, &NO),
        NativeDenseErrorV1::Arithmetic(F64ErrorV1::Input(F64InputErrorV1 {
            operand: F64InputOperandV1::Scalar,
            code: F64InputCodeV1::NonFinite,
            need: None,
            cap: None,
            index: None,
            raw_word: Some(nan.to_bits()),
            requested_bytes: 16,
            actual_capacity_bytes: None,
        })),
    );
    assert_eq!(j.snapshot().unwrap(), jb);
    assert_eq!(c.snapshot().unwrap(), before);
    let err = match a.scale(&j, 2., &NO) {
        Err(NativeDenseErrorV1::Arithmetic(F64ErrorV1::Input(e))) => e,
        Err(e) => panic!("{e:?}"),
        Ok(_) => panic!("overflow unexpectedly succeeded"),
    };
    let out_cap = err.actual_capacity_bytes.unwrap();
    assert!(out_cap >= 16);
    assert_eq!(
        err,
        F64InputErrorV1 {
            operand: F64InputOperandV1::Result,
            code: F64InputCodeV1::NonFinite,
            need: None,
            cap: None,
            index: Some(0),
            raw_word: Some(f64::INFINITY.to_bits()),
            requested_bytes: 16,
            actual_capacity_bytes: Some(out_cap)
        }
    );
    let after = c.snapshot().unwrap();
    let ja = j.snapshot().unwrap();
    assert_eq!(after.committed_bytes, before.committed_bytes);
    assert_eq!(after.live_owners, before.live_owners);
    assert_eq!(after.pending_bytes, 0);
    assert_eq!(after.work_spent - before.work_spent, 8);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 1);
    assert_eq!(after.accepted_allocations - before.accepted_allocations, 1);
    assert_eq!(ja.work_spent - jb.work_spent, 8);
    assert_eq!(ja.pinned_bytes, jb.pinned_bytes);
    assert_eq!(ja.pending_bytes, 0);
    assert_eq!(p.as_slice(), [f64::MAX, 1.]);
    let cap = p.capacity_bytes();
    drop(p);
    drop(j);
    let short = c.open_job(l(cap + 15, 65536), &NO).unwrap();
    let cb = c.snapshot().unwrap();
    let sj = short.snapshot().unwrap();
    match a.scale(&short, 0., &NO) {
        Err(NativeDenseErrorV1::Arithmetic(F64ErrorV1::Ledger(e))) => {
            assert_eq!(e.code, ResourceLedgerCodeV1::ResidentLimit);
            assert_eq!(e.layer, Some(ResourceLedgerLayerV1::Job));
            assert_eq!(e.need, Some(u128::from(cap + 16)));
            assert_eq!(e.cap, Some(u128::from(cap + 15)));
        }
        Err(e) => panic!("{e:?}"),
        Ok(_) => panic!("one-byte-short success"),
    }
    let ca = c.snapshot().unwrap();
    assert_eq!(ca.committed_bytes, cb.committed_bytes);
    assert_eq!(ca.live_owners, cb.live_owners);
    assert_eq!(ca.pending_bytes, 0);
    assert_eq!(ca.work_spent, cb.work_spent);
    assert_eq!(ca.allocator_attempts, cb.allocator_attempts);
    assert_eq!(ca.live_pin_slots, cb.live_pin_slots);
    let ja = short.snapshot().unwrap();
    assert_eq!(ja.pinned_bytes, 0);
    assert_eq!(ja.distinct_pins, 0);
    assert_eq!(ja.work_spent, sj.work_spent);
}
#[test]
fn independent_native_dense_above_old_axis_bound() {
    let n = 100003u64;
    let p = n / 3;
    let c = make(8 << 20, 2_000_000);
    let j = c.open_job(l(8 << 20, 2_000_000), &NO).unwrap();
    let (base, _) = j.allocate_f64_fill(n, 1.25, &NO).unwrap();
    let (source, r) = j
        .copy_f64_with_patch(
            &base,
            F64ElementRangeV1 { offset: 0, len: n },
            ScalarF64PatchV1 {
                offset: p,
                len: p,
                value: -2.5,
            },
            &NO,
        )
        .unwrap();
    assert_eq!(r.work_credits, u128::from(2 * n - p));
    drop(base);
    let a = NativeDenseHandleV1::from_pinned([n, 1], &source).unwrap();
    let b = a.reshape([1, n]).unwrap();
    assert!(a.same_backing(&b));
    let pin = b.pin(&j, &NO).unwrap();
    assert_eq!(pin.at(1, p + 1).unwrap(), -2.5);
    assert_eq!(pin.at(1, n).unwrap(), 1.25);
    drop(pin);
    let before = c.snapshot().unwrap();
    let (out, receipt) = b.scale(&j, 2., &NO).unwrap();
    assert_eq!(out.descriptor().shape, [1, n]);
    assert_eq!(receipt.work_credits, 4 * u128::from(n));
    assert!(!a.same_backing(&out));
    let pin = out.pin(&j, &NO).unwrap();
    let mut energy4 = 0u128;
    for (i, (&x, &y)) in source.as_slice().iter().zip(pin.as_f64()).enumerate() {
        let in_patch = (p..2 * p).contains(&(i as u64));
        let want_x = if in_patch { -2.5f64 } else { 1.25 };
        let want_y = if in_patch { -5.0f64 } else { 2.5 };
        assert_eq!(x.to_bits(), want_x.to_bits());
        assert_eq!(y.to_bits(), want_y.to_bits());
        energy4 += if in_patch { 100 } else { 25 };
    }
    assert_eq!(energy4, 5000125);
    assert_eq!(pin.as_f64().len(), n as usize);
    let after = c.snapshot().unwrap();
    assert_eq!(after.work_spent - before.work_spent, 4 * u128::from(n));
    assert_eq!(
        after.committed_bytes,
        before.committed_bytes + receipt.actual_capacity_bytes
    );
}
