#![cfg(all(
    feature = "runtime-foundation-experimental",
    feature = "runtime-scalable-value-experimental"
))]
use ruat::resource_context_v1::ledger_v1::{
    F64ErrorV1, F64InputCodeV1, F64InputOperandV1, LedgerSlotsV1, ResourceContextV1,
    ResourceLedgerCodeV1, ResourceLedgerDimensionV1, ResourceLedgerLayerV1,
    create_resource_context_v1,
};
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use ruat::runtime_experimental::host::native_dense_v1::{NativeDenseErrorV1, NativeDenseHandleV1};
use std::sync::atomic::{AtomicBool, Ordering};

fn limits(bytes: u64, work: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: bytes,
        work_credits: work,
        payload_bytes: bytes,
        disk_bytes: 0,
        workers: 2,
    }
}
fn ctx(bytes: u64, work: u128, cancel: &AtomicBool) -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits(bytes, work)),
        LedgerSlotsV1 {
            jobs: 4,
            owners: 8,
            reservations: 4,
            pins: 8,
            metadata_bytes: 1_000_000,
        },
        cancel,
    )
    .unwrap()
}
fn job_limits(bytes: u64, work: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        workers: 1,
        ..limits(bytes, work)
    }
}
fn sample(i: u64) -> f64 {
    if i == 0 {
        -0.0
    } else if i == 1 {
        0.0
    } else {
        (i % 257) as f64 - 128.0
    }
}

#[test]
fn actual_large_nonconstant_native_dense_alias_scale_and_cross_job() {
    let c = AtomicBool::new(false);
    let n = 200_002_u64;
    let bytes = 8 * n;
    let context = ctx(16 * n + 1024, 20 * u128::from(n), &c);
    let handle = {
        let job = context
            .open_job(job_limits(16 * n + 1024, 20 * u128::from(n)), &c)
            .unwrap();
        let external = (0..n).map(sample).collect::<Vec<_>>();
        let (owner, ingress) = job.import_f64(&external, &c).unwrap();
        drop(external);
        let before = context.snapshot().unwrap();
        let h = NativeDenseHandleV1::from_pinned([100_001, 2], &owner).unwrap();
        let d = h.descriptor();
        assert_eq!(d.shape, [100_001, 2]);
        assert_eq!(d.logical_elements, n);
        assert_eq!(d.owner, owner.owner_id());
        assert_eq!(d.backing_bytes, owner.capacity_bytes());
        assert_eq!(ingress.allocation.work_credits, 3 * u128::from(n));
        assert_eq!(ingress.payload_bytes, bytes);
        assert_eq!(context.snapshot().unwrap(), before);
        let reshaped = h.reshape([2, 100_001]).unwrap();
        assert!(h.same_backing(&reshaped));
        assert_eq!(h.descriptor().owner, reshaped.descriptor().owner);
        assert_eq!(context.snapshot().unwrap(), before);
        let pinned = reshaped.pin(&job, &c).unwrap();
        assert_eq!(pinned.as_f64().as_ptr(), owner.as_slice().as_ptr());
        assert_eq!(pinned.at(1, 1).unwrap().to_bits(), (-0.0_f64).to_bits());
        assert_eq!(pinned.at(2, 1).unwrap().to_bits(), 0.0_f64.to_bits());
        assert_eq!(pinned.at(1, 2).unwrap(), sample(2));
        assert_eq!(job.snapshot().unwrap().distinct_pins, 1);
        h
    };
    let retained = context.snapshot().unwrap();
    assert_eq!(retained.live_owners, 1);
    assert_eq!(retained.live_pin_slots, 0);
    {
        let job = context
            .open_job(job_limits(16 * n + 1024, 20 * u128::from(n)), &c)
            .unwrap();
        let input = handle.pin(&job, &c).unwrap();
        let before = context.snapshot().unwrap();
        let (out, receipt) = handle.scale(&job, -2.0, &c).unwrap();
        assert_eq!(receipt.initialized_elements, n);
        assert_eq!(receipt.requested_bytes, bytes);
        assert_eq!(receipt.work_credits, 4 * u128::from(n));
        assert_eq!(out.descriptor().shape, [100_001, 2]);
        assert!(!out.same_backing(&handle));
        assert_eq!(
            context.snapshot().unwrap().committed_bytes,
            before.committed_bytes + receipt.actual_capacity_bytes
        );
        let result = out.pin(&job, &c).unwrap();
        assert_eq!(result.as_f64().len(), n as usize);
        for (i, (&x, &y)) in input.as_f64().iter().zip(result.as_f64()).enumerate() {
            assert_eq!(x.to_bits(), sample(i as u64).to_bits());
            assert_eq!(y.to_bits(), (sample(i as u64) * -2.0).to_bits());
        }
        assert_eq!(result.at(100_001, 2).unwrap(), sample(n - 1) * -2.0);
        assert_eq!(job.snapshot().unwrap().work_spent, 4 * u128::from(n));
        assert_eq!(context.snapshot().unwrap().payload_spent, bytes);
        assert_eq!(job.snapshot().unwrap().distinct_pins, 2);
        println!(
            "native_dense N={n} source_cap={} result_cap={} peak={} scale_work={} payload={bytes}",
            handle.descriptor().backing_bytes,
            receipt.actual_capacity_bytes,
            context.snapshot().unwrap().peak_resident_bytes,
            receipt.work_credits
        );
    }
    assert_eq!(context.snapshot().unwrap().live_owners, 1);
    drop(handle);
    assert_eq!(context.snapshot().unwrap().committed_bytes, 0);
    assert_eq!(context.snapshot().unwrap().live_owners, 0);
}

#[test]
fn shape_index_foreign_cancel_and_result_overflow() {
    let c = AtomicBool::new(false);
    let context = ctx(1024, 1000, &c);
    let job = context.open_job(job_limits(1024, 1000), &c).unwrap();
    let (pin, _) = job.import_f64(&[-0.0, 2.0, f64::MAX, 4.0], &c).unwrap();
    let before = context.snapshot().unwrap();
    assert_eq!(
        NativeDenseHandleV1::from_pinned([0, 0], &pin).unwrap_err(),
        NativeDenseErrorV1::ZeroAxis { axis: 1 }
    );
    assert_eq!(
        NativeDenseHandleV1::from_pinned([1, 0], &pin).unwrap_err(),
        NativeDenseErrorV1::ZeroAxis { axis: 2 }
    );
    assert_eq!(
        NativeDenseHandleV1::from_pinned([u64::MAX, 2], &pin).unwrap_err(),
        NativeDenseErrorV1::Extent {
            need: u128::from(u64::MAX) * 2,
            cap: u128::from(u64::MAX)
        }
    );
    assert_eq!(
        NativeDenseHandleV1::from_pinned([2, 3], &pin).unwrap_err(),
        NativeDenseErrorV1::Length { need: 6, cap: 4 }
    );
    let h = NativeDenseHandleV1::from_pinned([2, 2], &pin).unwrap();
    assert_eq!(
        h.reshape([3, 2]).unwrap_err(),
        NativeDenseErrorV1::Length { need: 6, cap: 4 }
    );
    assert_eq!(context.snapshot().unwrap(), before);
    let p = h.pin(&job, &c).unwrap();
    assert_eq!(p.at(1, 2).unwrap(), f64::MAX);
    assert_eq!(
        p.at(0, 0).unwrap_err(),
        NativeDenseErrorV1::Index {
            axis: 1,
            index: 0,
            extent: 2
        }
    );
    assert_eq!(
        p.at(1, 3).unwrap_err(),
        NativeDenseErrorV1::Index {
            axis: 2,
            index: 3,
            extent: 2
        }
    );
    let other = ctx(1024, 1000, &c);
    let j2 = other.open_job(job_limits(1024, 1000), &c).unwrap();
    let (other_pin, _) = j2.import_f64(&[-0.0, 2.0, f64::MAX, 4.0], &c).unwrap();
    let other_handle = NativeDenseHandleV1::from_pinned([2, 2], &other_pin).unwrap();
    assert_eq!(h.descriptor().owner, other_handle.descriptor().owner);
    assert!(!h.same_backing(&other_handle));
    assert!(
        matches!(h.pin(&j2,&c),Err(NativeDenseErrorV1::Ledger(e)) if e.code==ResourceLedgerCodeV1::ForeignOwner)
    );
    c.store(true, Ordering::Release);
    let before_cancel = context.snapshot().unwrap();
    assert!(
        matches!(h.scale(&job,1.0,&c),Err(NativeDenseErrorV1::Ledger(e)) if e.code==ResourceLedgerCodeV1::Cancelled)
    );
    assert_eq!(context.snapshot().unwrap(), before_cancel);
    c.store(false, Ordering::Release);
    assert!(
        matches!(h.scale(&job,f64::NAN,&c),Err(NativeDenseErrorV1::Arithmetic(F64ErrorV1::Input(e))) if e.operand==F64InputOperandV1::Scalar && e.code==F64InputCodeV1::NonFinite)
    );
    let e = h.scale(&job, 2.0, &c).unwrap_err();
    match e {
        NativeDenseErrorV1::Arithmetic(F64ErrorV1::Input(e)) => {
            assert_eq!(e.operand, F64InputOperandV1::Result);
            assert_eq!(e.code, F64InputCodeV1::NonFinite);
            assert_eq!(e.index, Some(2));
            assert_eq!(e.raw_word, Some(f64::INFINITY.to_bits()));
        }
        _ => panic!("unexpected {e:?}"),
    }
    assert_eq!(context.snapshot().unwrap().live_owners, 1);
    assert_eq!(p.as_f64()[2], f64::MAX);
}

#[test]
fn finite_caps_refuse_before_new_native_allocation() {
    let c = AtomicBool::new(false);
    // Actual source and result require 64 payload bytes; cap one short.
    let context = ctx(63, 1000, &c);
    let job = context.open_job(job_limits(63, 1000), &c).unwrap();
    let (pin, _) = job.import_f64(&[1.0, 2.0, 3.0, 4.0], &c).unwrap();
    let h = NativeDenseHandleV1::from_pinned([2, 2], &pin).unwrap();
    assert_eq!(h.descriptor().backing_bytes, 32);
    let before = context.snapshot().unwrap();
    let NativeDenseErrorV1::Arithmetic(F64ErrorV1::Ledger(e)) = h.scale(&job, 2.0, &c).unwrap_err()
    else {
        panic!("resource refusal")
    };
    assert_eq!(e.code, ResourceLedgerCodeV1::ResidentLimit);
    assert_eq!(e.dimension, Some(ResourceLedgerDimensionV1::ResidentBytes));
    assert_eq!(e.layer, Some(ResourceLedgerLayerV1::Context));
    assert_eq!(e.need, Some(64));
    assert_eq!(e.cap, Some(63));
    assert_eq!(context.snapshot().unwrap(), before);
    let context = ctx(64, 27, &c); // ingress12 + scale16 requires28
    let job = context.open_job(job_limits(64, 27), &c).unwrap();
    let (pin, _) = job.import_f64(&[1.0, 2.0, 3.0, 4.0], &c).unwrap();
    let h = NativeDenseHandleV1::from_pinned([2, 2], &pin).unwrap();
    let before = context.snapshot().unwrap();
    let NativeDenseErrorV1::Arithmetic(F64ErrorV1::Ledger(e)) = h.scale(&job, 2.0, &c).unwrap_err()
    else {
        panic!("work refusal")
    };
    assert_eq!(e.code, ResourceLedgerCodeV1::WorkLimit);
    assert_eq!(e.need, Some(28));
    assert_eq!(e.cap, Some(27));
    assert_eq!(context.snapshot().unwrap(), before);
}
