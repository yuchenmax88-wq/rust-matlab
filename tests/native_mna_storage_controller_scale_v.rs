//! Actual shared nonlinear controller on 131,072 grounded electrical nodes,
//! 131,072 C branches, 393,216 R/C/I devices and 262,144 unknowns.
//! The BE system here is a deliberately simple linear dyadic storage law,
//! not arbitrary nonlinear convergence, an accepted time state, or a
//! physical/energy audit. One real GMRES direction is analytically exact.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);

fn total(w: NativeMnaNonlinearWorkV1) -> u128 {
    [
        w.validate,
        w.initial_check,
        w.direction_schedule,
        w.original_csc,
        w.negative_rhs,
        w.normalization,
        w.normalized_csc,
        w.solver,
        w.original_audit,
        w.trial_schedule,
        w.candidate_scale,
        w.candidate_add,
        w.reevaluation_coefficient,
        w.reevaluation,
        w.decision,
    ]
    .into_iter()
    .sum()
}

#[test]
fn public_native_mna_storage_controller_131072_nodes_one_be_direction() {
    const N: u64 = 131_072;
    const U: u64 = 2 * N;
    const HIGH: u64 = N / 4;
    const PAYLOAD: u64 = 184 * N;
    const B: u64 = 256 << 20;
    const W: u128 = 2_000_000_000;
    let limits = ResourceLimitsV1 {
        resident_bytes: B,
        work_credits: W,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let slots = LedgerSlotsV1 {
        jobs: 2,
        owners: 96,
        reservations: 48,
        pins: 128,
        metadata_bytes: 1_000_000,
    };
    let (ctx, mut permit) =
        create_native_mna_nonlinear_context_v1(ResourceRequestV1::ExplicitV1(limits), slots, &NO)
            .unwrap();
    let job = ctx.open_job(limits, &NO).unwrap();

    // Two dyadic classes of isolated grounded capacitor circuits. At h=1/2
    // stamp residual F=[g*v+i-j, i-a*(v-v_prev)], where a=C/h.
    // Low class g=8,a=4,j=6,v_prev=1.5; high class g=16,a=2,j=12,v_prev=3.
    // Starting v=i=0 gives normalized RHS b=(3/4)*(1,-2 or -4).
    // The normalized Jacobian [[1,1/g],[-1,1/a]] has this direction
    // as eigenvector with eigenvalue 3/4 in BOTH classes. Moreover,
    // sum(1+r^2)=5*(3N/4)+17*(N/4)=1,048,576=1024^2, so ||b||=768.
    // Thus one GMRES iteration with exact binary64 basis and dot products
    // yields delta=(1,-2 or -4). All F rows initially nonzero: the original
    // relative center audit is not asked to accept an artificial zero-scale
    // row with tiny rounding error. Candidate F is exactly zero in all rows.
    let high = |i: u64| i < HIGH;
    let (records, _) = {
        let mut words = Vec::with_capacity(15 * N as usize);
        for i in (0..N).rev() {
            words.extend([0, i, N, u64::MAX, u64::MAX]);
            words.extend([4, i, N, u64::MAX, u64::MAX]);
            words.extend([2, N, i, u64::MAX, u64::MAX]);
        }
        job.import_u64(&words, &NO).unwrap()
    };
    let (parameters, _) = {
        let mut data = Vec::with_capacity(4 * N as usize);
        for i in (0..N).rev() {
            // Canonical packed params R, [C, initial voltage], I.
            data.extend(if high(i) {
                [0.0625, 1., 1., 12.]
            } else {
                [0.125, 2., 1., 6.]
            });
        }
        job.import_f64(&data, &NO).unwrap()
    };
    let (x, _) = job.import_f64(&vec![0.; U as usize], &NO).unwrap();
    let (previous, _) = {
        let mut words = vec![0.; U as usize];
        for (i, v) in words[..N as usize].iter_mut().enumerate() {
            *v = if high(i as u64) { 3. } else { 1.5 };
        }
        // Previous branch currents may be arbitrary immutable history
        // input; the physical capacitor law differentiates voltage only.
        words[N as usize..].fill(17.);
        job.import_f64(&words, &NO).unwrap()
    };
    let input = ctx.snapshot().unwrap();
    assert_eq!(input.payload_spent, PAYLOAD);
    let source = job
        .bind_native_mna_source_v1(N, &records, &parameters, &NO)
        .unwrap();
    let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let sr = structure.receipt();
    assert_eq!(
        (
            sr.source.nodes,
            sr.source.devices,
            sr.source.unknowns,
            sr.source.branch_unknowns,
            sr.source.storage_devices
        ),
        (N, 3 * N, U, N, N)
    );
    assert_eq!(sr.source.family, NativeMnaStructureFamilyV1::Storage);
    assert_eq!(
        (sr.terms, sr.structural_nnz, sr.max_col_len),
        (4 * N, 4 * N, 2)
    );
    let kinds = structure.branch_kinds().unwrap();
    assert_eq!(sr.branch_kind_owner_id, Some(kinds.owner_id()));
    assert!(kinds.as_slice().iter().all(|&x| x == 4));
    let topology = ctx.snapshot().unwrap();
    let initial = job
        .evaluate_native_mna_mode_v1(
            &structure,
            &x,
            NativeMnaEvaluationModeV1::BackwardEuler {
                h: 0.5,
                previous: &previous,
            },
            &NO,
        )
        .unwrap();
    let ir = initial.receipt();
    assert_eq!(ir.descriptor.numeric_nnz, 4 * N);
    assert_eq!(ir.descriptor.numeric_coordinate_owner_ids, sr.owner_ids);
    assert_eq!(
        ir.descriptor.history_owner_ids,
        [Some(previous.owner_id()), None]
    );
    assert_eq!(ir.coefficient_work.unwrap().prepaid, 8);
    assert_eq!(ir.work.authorized, 1126 * u128::from(N));
    let f = initial.residual().as_slice();
    let fp = initial.residual_sum_error().as_slice();
    let ptr = initial.col_ptr().as_slice();
    let rows = initial.row_idx().as_slice();
    let j = initial.jacobian_values().as_slice();
    for i in 0..N as usize {
        let b = U as usize - 1 - i;
        let (g, a, injection) = if high(i as u64) {
            (16., 2., 12.)
        } else {
            (8., 4., 6.)
        };
        assert_eq!((f[i], f[b]), (-injection, 6.));
        assert_eq!((fp[i], fp[b]), (0., 0.));
        let c = ptr[i] as usize..ptr[i + 1] as usize;
        assert_eq!(&rows[c.clone()], &[i as u64, b as u64]);
        assert_eq!(&j[c], &[g, -a]);
        let c = ptr[b] as usize..ptr[b + 1] as usize;
        assert_eq!(&rows[c.clone()], &[i as u64, b as u64]);
        assert_eq!(&j[c], &[1., 1.]);
        assert_eq!(
            initial.row_unit(i as u64),
            Some(NativeMnaResidualUnitV1::Ampere)
        );
        assert_eq!(
            initial.row_unit(b as u64),
            Some(NativeMnaResidualUnitV1::Ampere)
        );
    }
    let base = ctx.snapshot().unwrap();
    let gmres = GmresPolicyV1 {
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
            scale_v: 2.,
        },
        initial_damping: 1.,
        minimum_damping: 0.5,
        max_accepted_iterations: 1,
        max_backtracks_per_direction: 0,
    };
    let (iterate, receipt) = match job
        .solve_native_mna_v1(&mut permit, &initial, gmres, policy, &NO)
        .unwrap()
    {
        NativeMnaNonlinearOutcomeV1::WithinRepresentedTolerance { iterate, receipt } => {
            (iterate, receipt)
        }
        _ => panic!("real one-direction BE solution required"),
    };
    assert_eq!(
        receipt.counts,
        NativeMnaNonlinearCountsV1 {
            directions_issued: 1,
            directions_completed: 1,
            trials_issued: 1,
            trials_completed: 1,
            accepted_iterations: 1,
            rejected_trials: 0,
        }
    );
    assert_eq!(receipt.initial_x_owner_id, x.owner_id());
    assert_eq!(receipt.final_x_owner_id, iterate.owner_id());
    let fd = receipt.final_eval_descriptor;
    assert_eq!(fd.x_owner_id, iterate.owner_id());
    assert_eq!(fd.mode, NativeMnaEvaluationMethodV1::BackwardEuler);
    assert_eq!(fd.discretization, ir.descriptor.discretization);
    assert_eq!(fd.history_owner_ids, ir.descriptor.history_owner_ids);
    assert_eq!(fd.branch_kind_owner_id, sr.branch_kind_owner_id);
    assert_eq!(fd.structure_owner_ids, sr.owner_ids);
    assert_eq!(receipt.initial_check.max_ampere_upper_bits, 12f64.to_bits());
    assert_eq!(receipt.initial_check.max_volt_upper_bits, 0);
    let decision = receipt.final_decision.unwrap();
    assert_eq!(
        decision.outcome,
        NativeMnaNonlinearDecisionOutcomeV1::WithinRepresentedTolerance
    );
    assert_eq!(decision.bounds.old_upper_bits, [12f64.to_bits(), 0]);
    assert_eq!(decision.bounds.new_upper_bits, [0, 0]);
    for i in 0..N as usize {
        let b = U as usize - 1 - i;
        assert_eq!(iterate.as_slice()[i], 1.);
        assert_eq!(
            iterate.as_slice()[b],
            if high(i as u64) { -4. } else { -2. }
        );
        assert_eq!((x.as_slice()[i], x.as_slice()[b]), (0., 0.));
        assert_eq!(
            (previous.as_slice()[i], previous.as_slice()[b]),
            (if high(i as u64) { 3. } else { 1.5 }, 17.)
        );
    }
    let w = receipt.work;
    assert_eq!(w.validate, 128);
    assert_eq!(w.initial_check, 20 * u128::from(U));
    assert_eq!(w.direction_schedule, 64);
    assert_eq!(w.trial_schedule, 128);
    assert_eq!(
        w.original_audit,
        40 * u128::from(U) + 256 * u128::from(4 * N)
    );
    assert_eq!(w.candidate_scale, 0);
    assert_eq!(w.candidate_add, 7 * u128::from(U));
    assert_eq!(w.reevaluation_coefficient, 8);
    assert_eq!(w.reevaluation, ir.work.prepaid);
    assert_eq!(w.decision, 44 * u128::from(U) + 128);
    let solved = ctx.snapshot().unwrap();
    assert_eq!(solved.work_spent - base.work_spent, total(w));
    assert_eq!(
        solved.committed_bytes,
        base.committed_bytes + iterate.capacity_bytes()
    );
    assert_eq!(solved.live_owners, base.live_owners + 1);
    assert_eq!(solved.live_pin_slots, base.live_pin_slots + 1);
    assert_eq!((solved.pending_bytes, solved.live_reservations), (0, 0));
    assert_eq!(solved.payload_spent, PAYLOAD);
    assert!(solved.work_spent <= W && solved.peak_resident_bytes <= B);
    println!(
        "N1b BE actual nodes={N} unknowns={U} directions={} trials={} K={} coefficient_work={} controller_paid={} tracked_peak={} payload={}",
        receipt.counts.directions_completed,
        receipt.counts.trials_completed,
        fd.numeric_nnz,
        w.reevaluation_coefficient,
        total(w),
        solved.peak_resident_bytes,
        solved.payload_spent
    );

    // Same real structure and converged BE iterate also satisfy this
    // caller-specified Initial equation (C initial voltage=1). C branch
    // residual switches to Volt; KCL stays Ampere. No previous accepted
    // time is implied. An actual Initial tolerance-check uses zero solves.
    {
        let root = job
            .evaluate_native_mna_mode_v1(
                &structure,
                &iterate,
                NativeMnaEvaluationModeV1::Initial,
                &NO,
            )
            .unwrap();
        assert_eq!(root.receipt().descriptor.numeric_nnz, 3 * N);
        assert_eq!(root.receipt().descriptor.history_owner_ids, [None, None]);
        assert_eq!(root.receipt().coefficient_work, None);
        assert_eq!(root.receipt().descriptor.structure_owner_ids, sr.owner_ids);
        assert!(root.residual().as_slice().iter().all(|&v| v == 0.));
        for i in 0..N {
            assert_eq!(root.row_unit(i), Some(NativeMnaResidualUnitV1::Ampere));
            assert_eq!(
                root.row_unit(U - 1 - i),
                Some(NativeMnaResidualUnitV1::Volt)
            );
        }
        let before_root = ctx.snapshot().unwrap();
        let root_policy = NativeMnaNonlinearPolicyV1 {
            direction_profile: NativeMnaDirectionProfileV1::Unprojected,
            max_accepted_iterations: 0,
            ..policy
        };
        let evidence = match job
            .solve_native_mna_v1(&mut permit, &root, gmres, root_policy, &NO)
            .unwrap()
        {
            NativeMnaNonlinearOutcomeV1::InitialWithinRepresentedTolerance { receipt } => receipt,
            _ => panic!("already-within Initial must not allocate a direction"),
        };
        assert_eq!(evidence.counts, NativeMnaNonlinearCountsV1::default());
        assert_eq!(evidence.final_x_owner_id, iterate.owner_id());
        assert_eq!(evidence.final_eval_descriptor, root.receipt().descriptor);
        assert_eq!(evidence.work.validate, 128);
        assert_eq!(evidence.work.initial_check, 20 * u128::from(U));
        assert_eq!(total(evidence.work), 128 + 20 * u128::from(U));
        let after_root = ctx.snapshot().unwrap();
        assert_eq!(
            after_root.work_spent - before_root.work_spent,
            total(evidence.work)
        );
        assert_eq!(after_root.committed_bytes, before_root.committed_bytes);
        assert_eq!(after_root.live_owners, before_root.live_owners);
    }
    drop(iterate);
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        base.committed_bytes
    );
    drop(initial);
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        topology.committed_bytes
    );
    drop(structure);
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        input.committed_bytes
    );
    drop(previous);
    drop(x);
    drop(parameters);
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
