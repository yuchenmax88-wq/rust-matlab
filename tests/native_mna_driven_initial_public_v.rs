//! Public driven Initial acceptance; no time-advance or adaptive claim.
#![cfg(feature = "runtime-scalable-value-experimental")]

use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;

static NO: AtomicBool = AtomicBool::new(false);

fn exercise(n: u64) {
    let limits = ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 1_000_000_000,
        payload_bytes: 64 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let (ctx, mut permit) = create_native_mna_driven_context_v1(
        ResourceRequestV1::ExplicitV1(limits),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 96,
            reservations: 48,
            pins: 128,
            metadata_bytes: 1_000_000,
        },
        &NO,
    )
    .unwrap();
    println!(
        "Driven Initial metadata roles={:?}, dedicated shell={}",
        NATIVE_MNA_DRIVEN_METADATA_ROLES_V1, NATIVE_MNA_DRIVEN_METADATA_SHELL_BYTES_V1
    );
    let job = ctx.open_job(limits, &NO).unwrap();
    let x = u64::MAX;
    let mut records = Vec::with_capacity(10 * n as usize);
    let mut params = Vec::with_capacity(2 * n as usize);
    let mut ord = Vec::with_capacity(n as usize);
    for i in 0..n {
        records.extend([0, i, n, x, x, 2, n, i, x, x]);
        // R=2 ohm and deliberately different authored current source.
        params.extend([2., 7.]);
        ord.push(2 * i + 1);
    }
    let records = job.import_u64(&records, &NO).unwrap().0;
    let params = job.import_f64(&params, &NO).unwrap().0;
    let guess = job.import_f64(&vec![3.; n as usize], &NO).unwrap().0;
    let source = job
        .bind_native_mna_source_v1(n, &records, &params, &NO)
        .unwrap();
    let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let ord = job.import_u64(&ord, &NO).unwrap().0;
    let times = job.import_f64(&[0., 2.], &NO).unwrap().0;
    let mut values = vec![1.; n as usize];
    values.extend(vec![2.; n as usize]);
    let values = job.import_f64(&values, &NO).unwrap().0;
    let (p, _) = job
        .bind_native_mna_drive_program_v1(&structure, &ord, &times, &values, &NO)
        .unwrap();
    let gm = GmresPolicyV1 {
        restart: 1,
        max_iterations: 1,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    };
    let policy = NativeMnaNonlinearPolicyV1 {
        direction_profile: NativeMnaDirectionProfileV1::Unprojected,
        tolerance: NativeMnaCorrectionToleranceV1 {
            absolute_a: 0.,
            absolute_v: 0.,
        },
        scales: NativeMnaMeritScaleV1 {
            scale_a: 1.,
            scale_v: 1.,
        },
        initial_damping: 1.,
        minimum_damping: 0.5,
        max_accepted_iterations: 1,
        max_backtracks_per_direction: 0,
    };
    let before = ctx.snapshot().unwrap();
    let (state, r) = job
        .accept_native_mna_driven_initial_v1(
            &mut permit,
            &structure,
            &guess,
            &p,
            1.,
            gm,
            policy,
            &NO,
        )
        .unwrap();
    let NativeMnaDrivePwlReceiptV1::Interpolated(sample) = r.sample else {
        panic!("expected genuine PWL sample")
    };
    assert_eq!(sample.initialized_values, n);
    assert_eq!(sample.requested_bytes, 8 * n);
    assert_eq!(sample.interpolation_work.authorized, 512 * u128::from(n));
    assert_eq!(state.descriptor().program, p.descriptor());
    assert_eq!(state.descriptor().state, r.acceptance.state);
    assert_eq!(state.descriptor().state.lineage_id, 1);
    assert_eq!(state.descriptor().state.time_bits, 1f64.to_bits());
    assert_eq!(
        r.acceptance.disposition,
        NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
    );
    assert!(state.as_slice().iter().all(|&x| x == 3.));
    assert_eq!(
        r.acceptance.physical.physical.source_delivered_w,
        4.5 * n as f64
    );
    assert_eq!(
        r.acceptance.physical.physical.resistor_absorbed_w,
        4.5 * n as f64
    );
    assert_eq!(r.acceptance.physical.physical.max_kcl_a, 0.);
    assert_eq!(r.acceptance.physical.physical.power_balance_w, 0.);
    let (pairs, remainder) = params.as_slice().as_chunks::<2>();
    assert!(remainder.is_empty());
    assert!(pairs.iter().all(|v| *v == [2., 7.]));
    let after = ctx.snapshot().unwrap();
    assert_eq!(after.live_owners, before.live_owners);
    assert_eq!(after.committed_bytes, before.committed_bytes);
    // Actual ledger coalesces a same-owner repin into the existing pin slot.
    // The accepted token must keep it alive even when the caller drops guess.
    assert_eq!(after.live_pin_slots, before.live_pin_slots);
    assert_eq!(state.values().owner_id(), guess.owner_id());
    assert!(std::ptr::eq(state.as_slice(), guess.as_slice()));
    drop(guess);
    assert_eq!(
        ctx.snapshot().unwrap().live_pin_slots,
        before.live_pin_slots
    );
    assert!(state.as_slice().iter().all(|&x| x == 3.));
    drop(state);
    assert_eq!(
        ctx.snapshot().unwrap().live_pin_slots,
        before.live_pin_slots - 1
    );
    println!(
        "Driven Initial genuine {n} selected sources: sample used by F/J and physical audit, temporary row released, accepted x retained"
    );
}
#[test]
fn public_driven_initial_two_sources() {
    exercise(2);
}
#[test]
#[ignore = "explicit genuine 100k-node driven Initial diagnostic; run with --ignored"]
fn public_driven_initial_100k_sources() {
    exercise(100_000);
}
