//! N5a1 constant G1 resource proof from actual prior driven BDF2 analytic fixture.
//! No continuum integration, adaptive time or performance claim.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);

fn exercise(n: u64) {
    let limits = ResourceLimitsV1 {
        resident_bytes: 192 << 20,
        work_credits: 1_500_000_000,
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
        "BDF2 actual role proof {:?}; existing driven shell {}",
        NATIVE_MNA_DRIVEN_BDF2_METADATA_ROLES_V1, NATIVE_MNA_DRIVEN_METADATA_SHELL_BYTES_V1
    );
    let job = ctx.open_job(limits, &NO).unwrap();
    let x = u64::MAX;
    let mut records = Vec::with_capacity(15 * n as usize);
    let mut params = Vec::with_capacity(4 * n as usize);
    let mut ord = Vec::with_capacity(n as usize);
    for i in 0..n {
        records.extend([10, i, n, x, x, 4, i, n, x, x, 2, n, i, x, x]);
        params.extend([1., 1., 0., 7.]);
        ord.push(3 * i + 2);
    }
    let records = job.import_u64(&records, &NO).unwrap().0;
    let params = job.import_f64(&params, &NO).unwrap().0;
    let source = job
        .bind_native_mna_source_v2(n, &records, &params, &NO)
        .unwrap();
    let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let ord = job.import_u64(&ord, &NO).unwrap().0;
    let times = job.import_f64(&[0., 2.], &NO).unwrap().0;
    let mut table = vec![1.; n as usize];
    table.extend(vec![3.; n as usize]);
    let values = job.import_f64(&table, &NO).unwrap().0;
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
    let mut a = vec![0.; n as usize];
    a.extend(vec![1.; n as usize]);
    let a = job.import_f64(&a, &NO).unwrap().0;
    let b = job.import_f64(&vec![1.; 2 * n as usize], &NO).unwrap().0;
    let (initial, initial_receipt) = job
        .accept_native_mna_driven_initial_v1(&mut permit, &structure, &a, &p, 0., gm, policy, &NO)
        .unwrap();
    assert_eq!(initial.descriptor().state.lineage_id, 1);
    assert!(matches!(
        initial_receipt.sample,
        NativeMnaDrivePwlReceiptV1::Exact(_)
    ));
    let before = ctx.snapshot().unwrap();
    let (next, r) = job
        .accept_native_mna_driven_be_v1(
            &mut permit,
            &structure,
            &b,
            &p,
            &initial,
            1.,
            gm,
            policy,
            &NO,
        )
        .unwrap();
    assert_eq!(
        r.acceptance.state.method,
        NativeMnaEvaluationMethodV1::BackwardEuler
    );
    assert_eq!(r.acceptance.state.predecessor_lineage_id, Some(1));
    assert_eq!(next.descriptor().state.lineage_id, 2);
    assert_eq!(next.descriptor().state.h_bits, Some(1f64.to_bits()));
    assert_eq!(
        r.acceptance.initial_evaluation.descriptor.history_owner_ids,
        [Some(initial.values().owner_id()), None]
    );
    let NativeMnaDrivePwlReceiptV1::Interpolated(sample) = r.sample else {
        panic!("expected PWL midpoint")
    };
    assert_eq!(sample.initialized_values, n);
    assert_eq!(sample.interpolation_work.authorized, 512 * u128::from(n));
    assert!(next.as_slice().iter().all(|&v| v == 1.));
    let physical = r.acceptance.physical.physical;
    assert_eq!(physical.source_delivered_w, 2. * n as f64);
    assert_eq!(physical.resistor_absorbed_w, n as f64);
    assert_eq!(physical.capacitor_absorbed_w, n as f64);
    assert_eq!(physical.max_kcl_a, 0.);
    assert_eq!(physical.power_balance_w, 0.);
    let Some(NativeRlcIntervalEnergyV1::BackwardEuler(energy)) = physical.energy else {
        panic!("required BE energy")
    };
    assert_eq!(energy.source_work_j, 2. * n as f64);
    assert_eq!(energy.resistor_work_j, n as f64);
    assert_eq!(energy.capacitor_change_j, 0.5 * n as f64);
    assert_eq!(energy.capacitor_be_damping_j, 0.5 * n as f64);
    assert_eq!(energy.energy_balance_j, 0.);
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        before.committed_bytes
    );
    assert_eq!(ctx.snapshot().unwrap().live_owners, before.live_owners);
    let mut c = vec![2.; n as usize];
    c.extend(vec![1.; n as usize]);
    let c = job.import_f64(&c, &NO).unwrap().0;
    let (last, r2) = job
        .accept_native_mna_driven_bdf2_v1(
            &mut permit,
            &structure,
            &c,
            &p,
            &next,
            &initial,
            2.,
            gm,
            policy,
            &NO,
        )
        .unwrap();
    assert_eq!(r2.previous_lineage_id, 2);
    assert_eq!(r2.older_lineage_id, 1);
    let accepted = r2.acceptance;
    assert_eq!(last.descriptor().state.lineage_id, 3);
    assert_eq!(last.descriptor().state.predecessor_lineage_id, Some(2));
    assert_eq!(
        accepted.acceptance.state.method,
        NativeMnaEvaluationMethodV1::Bdf2
    );
    assert_eq!(
        accepted
            .acceptance
            .initial_evaluation
            .descriptor
            .history_owner_ids,
        [
            Some(next.values().owner_id()),
            Some(initial.values().owner_id())
        ]
    );
    assert_eq!(
        accepted.acceptance.physical.physical.source_delivered_w,
        6. * n as f64
    );
    assert!(matches!(
        accepted.sample,
        NativeMnaDrivePwlReceiptV1::Exact(_)
    ));
    assert_eq!(last.as_slice(), c.as_slice());
    let Some(NativeRlcIntervalEnergyV1::Bdf2(e)) = accepted.acceptance.physical.physical.energy
    else {
        panic!("fixed-grid G proof required")
    };
    assert_eq!(e.source_work_j, 6. * n as f64);
    assert_eq!(e.resistor_work_j, 4. * n as f64);
    assert_eq!(e.capacitor_change_j, 1.5 * n as f64);
    assert_eq!(e.capacitor_discrete_defect_j, 0.5 * n as f64);
    assert_eq!(e.capacitor_g_change_j, 2. * n as f64);
    assert_eq!(e.capacitor_g_dissipation_j, 0.);
    assert_eq!(e.energy_balance_j, 0.);

    assert_eq!(structure.source_records().as_slice()[0], 10);
    assert_eq!(structure.source_parameters().as_slice()[0], 1.);
    assert_eq!(last.values().owner_id(), c.owner_id());
    assert!(std::ptr::eq(last.as_slice(), c.as_slice()));
    drop(initial);
    drop(next);
    drop(a);
    drop(b);
    drop(c);
    assert!(last.as_slice().iter().take(n as usize).all(|&v| v == 2.));
    drop(last);
    drop(structure);
    drop(ord);
    drop(times);
    drop(values);
    drop(params);
    drop(records);
    let end = ctx.snapshot().unwrap();
    assert_eq!(
        (
            end.committed_bytes,
            end.pending_bytes,
            end.live_owners,
            end.live_pin_slots,
            end.live_reservations
        ),
        (0, 0, 0, 0, 0)
    );
}
#[test]
fn n5a1_r_constant_g_genuine_bdf2_history() {
    exercise(2);
}
