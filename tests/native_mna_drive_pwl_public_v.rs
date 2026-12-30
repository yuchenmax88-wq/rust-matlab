//! Public authenticated drive sampling; no solver or extrapolation claim.
#![cfg(feature = "runtime-scalable-value-experimental")]

use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;

static NO: AtomicBool = AtomicBool::new(false);

fn exercise(n: u64) {
    println!(
        "PWL metadata roles={:?}, dedicated shell={}",
        NATIVE_MNA_DRIVE_PWL_METADATA_ROLES_V1, NATIVE_MNA_DRIVE_PWL_METADATA_SHELL_BYTES_V1
    );
    let limits = ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 300_000_000,
        payload_bytes: 64 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let (ctx, permit) = create_native_mna_drive_pwl_context_v1(
        ResourceRequestV1::ExplicitV1(limits),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 64,
            reservations: 32,
            pins: 64,
            metadata_bytes: 1_000_000,
        },
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(limits, &NO).unwrap();
    let x = u64::MAX;
    let mut records = Vec::with_capacity((n as usize + 1) * 5);
    records.extend([0, 0, 1, x, x]);
    for _ in 0..n {
        records.extend([2, 1, 0, x, x]);
    }
    let records = job.import_u64(&records, &NO).unwrap().0;
    let mut params = vec![0.; n as usize + 1];
    params[0] = 1.;
    let params = job.import_f64(&params, &NO).unwrap().0;
    let source = job
        .bind_native_mna_source_v1(1, &records, &params, &NO)
        .unwrap();
    let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let ord: Vec<_> = (1..=n).collect();
    let ord = job.import_u64(&ord, &NO).unwrap().0;
    let times = job.import_f64(&[-4., 4.], &NO).unwrap().0;
    let mut table = Vec::with_capacity(2 * n as usize);
    for factor in [1., 5.] {
        for i in 0..n {
            table.push(factor * (i + 1) as f64);
        }
    }
    let table = job.import_f64(&table, &NO).unwrap().0;
    let (p, _) = job
        .bind_native_mna_drive_program_v1(&structure, &ord, &times, &table, &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let (s, r) = job
        .sample_native_mna_drive_pwl_v1(&permit, &p, 0., &NO)
        .unwrap();
    let (NativeMnaDrivePwlSampleV1::Interpolated(s), NativeMnaDrivePwlReceiptV1::Interpolated(r)) =
        (s, r)
    else {
        panic!("expected tracked interpolated row")
    };
    assert_eq!(s.descriptor(), r.descriptor);
    assert_eq!(r.initialized_values, n);
    assert_eq!(r.requested_bytes, 8 * n);
    assert_eq!(r.interpolation_work.authorized, 512 * u128::from(n));
    assert_eq!(r.interpolation_work.actions, u128::from(n));
    assert!(std::ptr::eq(s.record_ordinals(), ord.as_slice()));
    for (i, &y) in s.values().iter().enumerate() {
        assert_eq!(y, 3. * (i + 1) as f64);
    }
    let live = ctx.snapshot().unwrap();
    assert_eq!(live.live_owners, before.live_owners + 1);
    assert_eq!(live.live_pin_slots, before.live_pin_slots + 1);
    assert_eq!(
        live.committed_bytes,
        before.committed_bytes + r.actual_capacity_bytes
    );
    drop(s);
    let after = ctx.snapshot().unwrap();
    assert_eq!(after.live_owners, before.live_owners);
    assert_eq!(after.live_pin_slots, before.live_pin_slots);
    assert_eq!(after.committed_bytes, before.committed_bytes);
    let (s, r) = job
        .sample_native_mna_drive_pwl_v1(&permit, &p, 4., &NO)
        .unwrap();
    let (NativeMnaDrivePwlSampleV1::Exact(s), NativeMnaDrivePwlReceiptV1::Exact(r)) = (s, r) else {
        panic!("expected original borrowed row")
    };
    assert_eq!(r.descriptor.row_start, n);
    assert!(std::ptr::eq(s.values(), &table.as_slice()[n as usize..]));
    assert_eq!(ctx.snapshot().unwrap().live_owners, before.live_owners);
    println!(
        "PWL genuine {n} sources: tracked interpolation, released row, borrowed exact endpoint"
    );
}

#[test]
fn public_drive_pwl_two_sources() {
    exercise(2);
}

#[test]
#[ignore = "explicit real 100k source interpolation diagnostic; run with --ignored"]
fn public_drive_pwl_100k_sources() {
    exercise(100_000);
}
