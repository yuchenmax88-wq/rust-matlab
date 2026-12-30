//! Public real rolling trajectory: explicit endpoint choice, accepted history,
//! and caller-side retirement. No adaptive-error or continuum guarantee.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);

fn exercise(n: u64) {
    let limits = ResourceLimitsV1 {
        resident_bytes: 1 << 30,
        work_credits: 10_000_000_000,
        payload_bytes: 256 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let (ctx, mut permit) = create_native_mna_driven_trajectory_context_v1(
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
        "Trajectory actual role proof {:?}; shell {}",
        NATIVE_MNA_DRIVEN_TRAJECTORY_METADATA_ROLES_V1,
        NATIVE_MNA_DRIVEN_TRAJECTORY_METADATA_SHELL_BYTES_V1
    );
    let job = ctx.open_job(limits, &NO).unwrap();
    let i = u64::MAX;
    let mut records = Vec::with_capacity((4 * n - 1) as usize * 5);
    let mut params = Vec::with_capacity((5 * n - 1) as usize);
    let mut ord = Vec::with_capacity(n as usize);
    for k in 0..n {
        records.extend([0, k, n, i, i, 4, k, n, i, i, 2, n, k, i, i]);
        params.extend([1., 1., 0., 99.]);
        ord.push(3 * k + 2);
    }
    for k in 1..n {
        records.extend([0, k - 1, k, i, i]);
        params.push(1.);
    }
    let records = job.import_u64(&records, &NO).unwrap().0;
    let params = job.import_f64(&params, &NO).unwrap().0;
    let source = job
        .bind_native_mna_source_v1(n, &records, &params, &NO)
        .unwrap();
    let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let ord = job.import_u64(&ord, &NO).unwrap().0;
    let times = job.import_f64(&[0., 4.], &NO).unwrap().0;
    let mut table = vec![1.; n as usize];
    table.extend(vec![5.; n as usize]);
    let values = job.import_f64(&table, &NO).unwrap().0;
    let (program, _) = job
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
    let pin = |v: f64| {
        let mut a = vec![v; n as usize];
        a.extend(vec![1.; n as usize]);
        job.import_f64(&a, &NO).unwrap().0
    };
    let x = pin(0.);
    let (mut trajectory, initial) = job
        .start_native_mna_driven_trajectory_v1(
            &mut permit,
            &structure,
            &x,
            &program,
            0.,
            gm,
            policy,
            &NO,
        )
        .unwrap();
    assert_eq!(
        trajectory.current_descriptor().state,
        initial.acceptance.state
    );
    assert!(trajectory.older_descriptor().is_none());
    drop(x);
    let baseline = ctx.snapshot().unwrap();
    let err = job
        .advance_native_mna_driven_trajectory_v1(
            &mut permit,
            &mut trajectory,
            &structure,
            &program,
            None,
            NativeMnaDrivenTrajectoryMethodV1::Bdf2,
            1.,
            gm,
            policy,
            &NO,
        )
        .unwrap_err();
    assert!(matches!(
        err,
        NativeMnaDrivenTrajectoryErrorV1::MissingHistory
    ));
    assert_eq!(ctx.snapshot().unwrap().work_spent, baseline.work_spent);
    let methods = [
        (1., NativeMnaDrivenTrajectoryMethodV1::BackwardEuler),
        (2., NativeMnaDrivenTrajectoryMethodV1::Bdf2),
        (2.5, NativeMnaDrivenTrajectoryMethodV1::Bdf2),
        (4., NativeMnaDrivenTrajectoryMethodV1::BackwardEuler),
    ];
    for (k, (t, method)) in methods.into_iter().enumerate() {
        let previous = trajectory.current_descriptor();
        let older = trajectory.older_descriptor();
        let guess = pin(t);
        let next = job
            .advance_native_mna_driven_trajectory_v1(
                &mut permit,
                &mut trajectory,
                &structure,
                &program,
                Some(&guess),
                method,
                t,
                gm,
                policy,
                &NO,
            )
            .unwrap();
        let now = trajectory.current_descriptor();
        assert_eq!(now.state.lineage_id, k as u64 + 2);
        assert_eq!(
            now.state.predecessor_lineage_id,
            Some(previous.state.lineage_id)
        );
        assert_eq!(now.state.time_bits, t.to_bits());
        assert_eq!(trajectory.current_as_slice(), guess.as_slice());
        assert_eq!(trajectory.older_descriptor(), Some(previous));
        assert_eq!(
            next.retired
                .as_ref()
                .map(NativeMnaDrivenRetiredStateV1::descriptor),
            older
        );
        match next.receipt {
            NativeMnaDrivenTrajectoryStepReceiptV1::BackwardEuler(r) => assert_eq!(
                r.acceptance.physical.physical.source_delivered_w,
                n as f64 * t * (1. + t)
            ),
            NativeMnaDrivenTrajectoryStepReceiptV1::Bdf2(r) => {
                assert_eq!(
                    (r.previous_lineage_id, r.older_lineage_id),
                    (previous.state.lineage_id, older.unwrap().state.lineage_id)
                );
                assert_eq!(
                    r.acceptance.acceptance.physical.physical.source_delivered_w,
                    n as f64 * t * (1. + t)
                );
            }
        }
        drop(next.retired);
        drop(guess);
        assert_eq!(
            ctx.snapshot().unwrap().live_owners,
            baseline.live_owners + 1
        );
    }
    println!(
        "Connected {n} nodes, explicit BE/fixed and variable BDF2/BE, genuine caller retirement and bounded rolling owners"
    );
}
#[test]
fn public_driven_trajectory_two_nodes() {
    exercise(2);
}
#[test]
#[ignore = "supervised explicit connected 100k-node rolling trajectory"]
fn public_driven_trajectory_100k_nodes() {
    exercise(100_000);
}
