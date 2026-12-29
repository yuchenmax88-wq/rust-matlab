//! Public design examples only; independent protected V/R are separate.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
const X: u64 = u64::MAX;
fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 1_000_000,
        work_credits: 1_000_000,
        payload_bytes: 1_000_000,
        disk_bytes: 0,
        workers: 1,
    }
}
fn context(c: &AtomicBool) -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits()),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 48,
            reservations: 24,
            pins: 48,
            metadata_bytes: 1_000_000,
        },
        c,
    )
    .unwrap()
}
fn policy() -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: 4,
        max_iterations: 16,
        relative_tolerance: 1e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-8,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
// Numerical smoke (not the product's internal physical acceptance policy).
fn close(a: f64, b: f64) {
    assert!(
        a.is_finite() && (a - b).abs() <= 128. * f64::EPSILON * b.abs().max(1.),
        "actual {a:.17e} != rational reference {b:.17e}"
    );
}
fn vector(a: &[f64], b: [f64; 4]) {
    assert_eq!(a.len(), b.len());
    for (&a, b) in a.iter().zip(b) {
        close(a, b);
    }
}
fn public_series(kind: u64) {
    let cancel = AtomicBool::new(false);
    let ctx = context(&cancel);
    let job = ctx.open_job(limits(), &cancel).unwrap();
    // Source order fixes branch-current ordinals [V, storage].
    // 2 V independent source 0->g, 1 ohm 0->1, C=1 F or L=1 H 1->g.
    let record_words = [1, 0, 2, X, X, 0, 0, 1, X, X, kind, 1, 2, X, X];
    let (records, _) = job.import_u64(&record_words, &cancel).unwrap();
    let (params, _) = job.import_f64(&[2., 1., 1.], &cancel).unwrap();
    let (initials, _) = job.import_f64(&[0., 0., 0.], &cancel).unwrap();
    let base = ctx.snapshot().unwrap();
    let source = job
        .bind_native_rlc_source(2, &records, &params, &initials, &cancel)
        .unwrap();
    assert_eq!((source.receipt().nodes, source.receipt().unknowns), (2, 4));
    assert_eq!(source.receipt().work.authorized, 48);
    assert_eq!(source.receipt().work.prepaid, 48);
    assert_eq!(
        source.receipt().source_owner_ids,
        [records.owner_id(), params.owner_id(), initials.owner_id()]
    );
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        base.committed_bytes
    );
    let (x0, initial_receipt) = job
        .initialize_native_rlc(&source, policy(), &cancel)
        .unwrap_or_else(|e| panic!("public kind {kind} initial refused: {e:?}"));
    let expected0 = if kind == 4 {
        [2., 0., -2., 2.]
    } else {
        [2., 2., 0., 0.]
    };
    vector(x0.as_slice(), expected0);
    assert_eq!(x0.descriptor().phase, NativeRlcStatePhaseV1::Initial);
    assert_eq!(x0.descriptor().step_index, 0);
    assert_eq!(x0.descriptor().plan_owner_ids, None);
    assert_eq!(initial_receipt.physical.energy, None);
    assert_eq!(initial_receipt.state.owner_id, x0.values().owner_id());
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        base.committed_bytes + x0.values().capacity_bytes()
    );
    // Public same-owner, different bound dimension; the larger reference node
    // changes the ground sentinel. Refusal must precede even invalid h.
    let other = job
        .bind_native_rlc_source(3, &records, &params, &initials, &cancel)
        .unwrap();
    assert_eq!(
        source.receipt().source_owner_ids,
        other.receipt().source_owner_ids
    );
    assert_ne!(source.receipt().unknowns, other.receipt().unknowns);
    let snapshot = ctx.snapshot().unwrap();
    let stats = job.snapshot().unwrap();
    let raw0 = x0.as_slice().to_vec();
    for h in [0.5, f64::NAN] {
        let error = job
            .prepare_native_rlc_be(&other, &x0, h, &cancel)
            .err()
            .unwrap();
        assert_eq!(
            error,
            NativeRlcErrorV1::Input {
                phase: NativeRlcPhaseV1::BePlan,
                stage: NativeRlcStageV1::Validate,
                operand: NativeRlcOperandV1::PreviousState,
                code: NativeRlcInputCodeV1::WrongSource,
                index: None,
                field: None,
                raw_word: None,
                need: None,
                cap: None,
                work: WorkPrepayReceiptV1::default(),
            }
        );
        assert_eq!(ctx.snapshot().unwrap(), snapshot);
        assert_eq!(job.snapshot().unwrap(), stats);
        assert_eq!(x0.as_slice(), raw0);
    }
    let plan = job
        .prepare_native_rlc_be(&source, &x0, 0.5, &cancel)
        .unwrap_or_else(|e| panic!("public kind {kind} plan refused: {e:?}"));
    let pd = plan.descriptor();
    assert_eq!(pd.h_bits, 0.5_f64.to_bits());
    assert_eq!(pd.a0_bits, 2_f64.to_bits());
    assert_eq!(
        pd.plan_owner_ids,
        [
            plan.col_ptr().owner_id(),
            plan.row_idx().owner_id(),
            plan.values().owner_id(),
            plan.row_scale().owner_id(),
            plan.normalized_values().owner_id()
        ]
    );
    // Real canonical CSC assembled from the explicit four equations.
    assert_eq!(pd.nnz, 9);
    assert_eq!(plan.col_ptr().as_slice(), &[0, 3, 6, 7, 9]);
    assert_eq!(plan.row_idx().as_slice(), &[0, 1, 2, 0, 1, 3, 0, 1, 3]);
    let (original, normal) = if kind == 4 {
        (
            [1., -1., 1., -1., 1., -2., 1., 1., 1.],
            [1., -1., 1., -1., 1., -1., 1., 1., 0.5],
        )
    } else {
        (
            [1., -1., 1., -1., 1., 1., 1., 1., -2.],
            [1., -1., 1., -1., 1., 0.5, 1., 1., -1.],
        )
    };
    assert_eq!(plan.values().as_slice(), original);
    assert_eq!(plan.row_scale().as_slice(), &[1., 1., 1., 2.]);
    assert_eq!(plan.normalized_values().as_slice(), normal);
    let receipt = plan.receipt();
    assert_eq!(receipt.rank_normalize.actual_capacity_bytes[5], None);
    let plan_bytes: u64 = pd.capacity_bytes.into_iter().sum();
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        base.committed_bytes + x0.values().capacity_bytes() + plan_bytes
    );
    let (x1, r1) = job
        .step_native_rlc_be(&plan, &x0, policy(), &cancel)
        .unwrap_or_else(|e| panic!("public kind {kind} first step refused: {e:?}"));
    let expected1 = if kind == 4 {
        [2., 2. / 3., -4. / 3., 4. / 3.]
    } else {
        [2., 4. / 3., -2. / 3., 2. / 3.]
    };
    vector(x1.as_slice(), expected1);
    assert_eq!(x1.descriptor().step_index, 1);
    assert_eq!(x1.descriptor().plan_owner_ids, Some(pd.plan_owner_ids));
    let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = r1.physical.energy else {
        panic!("one elapsed BE interval")
    };
    close(e.energy_balance_j, 0.);
    close(r1.physical.power_balance_w, 0.);
    if kind == 4 {
        close(e.source_work_j, 4. / 3.);
        close(e.resistor_work_j, 8. / 9.);
        close(e.capacitor_change_j, 2. / 9.);
        close(e.capacitor_be_damping_j, 2. / 9.);
        close(e.inductor_change_j, 0.);
        close(e.inductor_be_damping_j, 0.);
    } else {
        close(e.source_work_j, 2. / 3.);
        close(e.resistor_work_j, 2. / 9.);
        close(e.inductor_change_j, 2. / 9.);
        close(e.inductor_be_damping_j, 2. / 9.);
        close(e.capacitor_change_j, 0.);
        close(e.capacitor_be_damping_j, 0.);
    }
    let raw1 = x1.as_slice().to_vec();
    let (x2, r2) = job
        .step_native_rlc_be(&plan, &x1, policy(), &cancel)
        .unwrap_or_else(|e| panic!("public kind {kind} second step refused: {e:?}"));
    let expected2 = if kind == 4 {
        [2., 10. / 9., -8. / 9., 8. / 9.]
    } else {
        [2., 8. / 9., -10. / 9., 10. / 9.]
    };
    vector(x2.as_slice(), expected2);
    assert_eq!(x2.descriptor().step_index, 2);
    assert_eq!(x2.descriptor().plan_owner_ids, Some(pd.plan_owner_ids));
    assert_ne!(x1.values().owner_id(), x2.values().owner_id());
    assert_eq!(x0.as_slice(), raw0);
    assert_eq!(x1.as_slice(), raw1);
    assert_eq!(plan.descriptor(), pd);
    assert_eq!(plan.values().as_slice(), original);
    assert_eq!(plan.normalized_values().as_slice(), normal);
    assert_eq!(records.as_slice(), record_words);
    assert_eq!(params.as_slice(), [2., 1., 1.]);
    assert_eq!(initials.as_slice(), [0., 0., 0.]);
    assert_eq!(ctx.snapshot().unwrap().pending_bytes, 0);
    println!(
        "T1 PUBLIC kind={kind} initial={initial_receipt:?} plan={receipt:?} first={r1:?} second={r2:?}"
    );
    println!(
        "T1 actual logical metadata roles {:?}",
        NATIVE_RLC_METADATA_ROLES_V1
    );
    assert!(
        NATIVE_RLC_METADATA_ROLES_V1
            .into_iter()
            .all(|bytes| bytes <= SCALABLE_CONTEXT_METADATA_SHELL_BYTES_V2 as usize)
    );
    drop(x2);
    drop(x1);
    drop(plan);
    drop(x0);
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        base.committed_bytes
    );
    assert_eq!(ctx.snapshot().unwrap().pending_bytes, 0);
}
#[test]
fn public_series_rc_zero_initial_rational() {
    public_series(4);
}
#[test]
fn public_series_rl_zero_initial_rational() {
    public_series(5);
}

// Public dyadic equilibrium regression; newly authored from analytical equations,
// not derived from independent protected fixtures. Ground = node 1.
#[test]
fn public_grounded_rc_exact_prior_equilibrium() {
    let cancel = AtomicBool::new(false);
    let ctx = context(&cancel);
    let job = ctx.open_job(limits(), &cancel).unwrap();
    let v = 2_f64.powi(-9);
    let i = 2_f64.powi(-21);
    let c = 2_f64.powi(-15);
    let (records, _) = job
        .import_u64(&[0, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X], &cancel)
        .unwrap();
    let (parameters, _) = job.import_f64(&[4096., c, i], &cancel).unwrap();
    let (initials, _) = job.import_f64(&[0., v, 0.], &cancel).unwrap();
    let base = ctx.snapshot().unwrap();
    let source = job
        .bind_native_rlc_source(1, &records, &parameters, &initials, &cancel)
        .unwrap();
    let mut p = policy();
    p.restart = 2;
    p.relative_tolerance = 2e-15;
    let (mut state, init) = job.initialize_native_rlc(&source, p, &cancel).unwrap();
    assert_eq!(state.as_slice(), [v, 0.]);
    assert_eq!(init.prior, None);
    assert_eq!(init.physical.energy, None);
    let plan = job
        .prepare_native_rlc_be(&source, &state, 0.5, &cancel)
        .unwrap();
    assert_eq!(plan.col_ptr().as_slice(), &[0, 2, 4]);
    assert_eq!(plan.row_idx().as_slice(), &[0, 1, 0, 1]);
    assert_eq!(
        plan.values().as_slice(),
        &[2_f64.powi(-12), -2_f64.powi(-14), 1., 1.]
    );
    assert_eq!(plan.row_scale().as_slice(), &[1., 1.]);
    let descriptor = plan.descriptor();
    for k in 1..=3 {
        let prior_id = state.values().owner_id();
        let prior_words = state
            .as_slice()
            .iter()
            .map(|x| x.to_bits())
            .collect::<Vec<_>>();
        let (next, receipt) = job.step_native_rlc_be(&plan, &state, p, &cancel).unwrap();
        let prior = receipt
            .prior
            .expect("BE must expose the genuine prior proof");
        assert_eq!(
            prior.algorithm,
            NativeRlcPriorAlgorithmV1::ExactOriginalPriorV1
        );
        assert_eq!(prior.prior_owner_id, prior_id);
        assert!(prior.original_exact && prior.reused);
        assert_eq!(prior.normalized_residual_bits, Some(0.0_f64.to_bits()));
        assert_eq!(prior.authorized_delta, 90);
        assert_eq!(receipt.solver.progress.iterations, 0);
        assert_eq!(receipt.solver.progress.explicit_residuals, 1);
        assert_eq!(receipt.projection.proved_columns, 0);
        assert_eq!(receipt.projection.changed_columns, 0);
        assert!(!receipt.projection.rechecked);
        assert_eq!(
            receipt.projection.final_normalized_residual_bits,
            0.0_f64.to_bits()
        );
        assert_eq!(
            next.as_slice()
                .iter()
                .map(|x| x.to_bits())
                .collect::<Vec<_>>(),
            prior_words
        );
        assert_eq!(
            state
                .as_slice()
                .iter()
                .map(|x| x.to_bits())
                .collect::<Vec<_>>(),
            prior_words
        );
        assert_ne!(next.values().owner_id(), prior_id);
        assert_eq!(next.descriptor().step_index, k);
        assert_eq!(
            next.descriptor().plan_owner_ids,
            Some(descriptor.plan_owner_ids)
        );
        assert_eq!(receipt.physical.max_kcl_a, 0.);
        assert_eq!(receipt.physical.power_balance_w, 0.);
        assert_eq!(receipt.physical.source_delivered_w, 2_f64.powi(-30));
        assert_eq!(receipt.physical.resistor_absorbed_w, 2_f64.powi(-30));
        assert_eq!(receipt.physical.capacitor_stored_j, 2_f64.powi(-34));
        let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = receipt.physical.energy else {
            panic!("accepted elapsed BE interval")
        };
        assert_eq!(e.source_work_j, 2_f64.powi(-31));
        assert_eq!(e.resistor_work_j, 2_f64.powi(-31));
        assert_eq!(e.capacitor_change_j, 0.);
        assert_eq!(e.capacitor_be_damping_j, 0.);
        assert_eq!(e.energy_balance_j, 0.);
        assert_eq!(plan.descriptor(), descriptor);
        assert_eq!(ctx.snapshot().unwrap().pending_bytes, 0);
        state = next;
    }
    drop(state);
    drop(plan);
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        base.committed_bytes
    );
}
// Append within tests/native_rlc_public_smoke.rs, use existing fixture helpers.
#[test]
fn public_shared_residual_lc_reusable_be_plan() {
    let cancel = AtomicBool::new(false);
    let ctx = context(&cancel);
    let job = ctx.open_job(limits(), &cancel).unwrap();
    let (records, _) = job
        .import_u64(&[4, 0, 1, X, X, 5, 0, 1, X, X], &cancel)
        .unwrap();
    let (params, _) = job.import_f64(&[1., 1.], &cancel).unwrap();
    let (initials, _) = job.import_f64(&[1., 0.], &cancel).unwrap();
    let base = ctx.snapshot().unwrap();
    let src = job
        .bind_native_rlc_source(1, &records, &params, &initials, &cancel)
        .unwrap();
    let mut p = policy();
    p.restart = 3;
    let (mut state, initial) = job.initialize_native_rlc(&src, p, &cancel).unwrap();
    assert_eq!(state.as_slice(), &[1., 0., 0.]);
    assert!(initial.physical.energy.is_none() && initial.prior.is_none());
    let plan = job
        .prepare_native_rlc_be(&src, &state, 0.5, &cancel)
        .unwrap();
    let descriptor = plan.descriptor();
    // KCL iC+iL=0; iC - 2*v = -2*v_old; v - 2*iL = -2*iL_old.
    assert_eq!(plan.col_ptr().as_slice(), &[0, 2, 4, 6]);
    assert_eq!(plan.row_idx().as_slice(), &[1, 2, 0, 1, 0, 2]);
    assert_eq!(plan.values().as_slice(), &[-2., 1., 1., 1., 1., -2.]);
    let raw = plan
        .values()
        .as_slice()
        .iter()
        .map(|v| v.to_bits())
        .collect::<Vec<_>>();
    for (k, (expected, energy)) in [
        (
            [4. / 5., -2. / 5., 2. / 5.],
            [-9. / 50., 2. / 25., 1. / 50., 2. / 25.],
        ),
        (
            [12. / 25., -16. / 25., 16. / 25.],
            [-128. / 625., 78. / 625., 32. / 625., 18. / 625.],
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let old_id = state.values().owner_id();
        let old = state
            .as_slice()
            .iter()
            .map(|v| v.to_bits())
            .collect::<Vec<_>>();
        let (next, receipt) = job.step_native_rlc_be(&plan, &state, p, &cancel).unwrap();
        for (&x, y) in next.as_slice().iter().zip(expected) {
            close(x, y);
        }
        let prior = receipt.prior.unwrap();
        assert_eq!(prior.prior_owner_id, old_id);
        assert!(!prior.original_exact && !prior.reused);
        assert_eq!(next.descriptor().step_index, k as u64 + 1);
        assert_eq!(
            next.descriptor().plan_owner_ids,
            Some(descriptor.plan_owner_ids)
        );
        assert_ne!(next.values().owner_id(), old_id);
        assert_eq!(
            state
                .as_slice()
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            old
        );
        assert_eq!(plan.descriptor(), descriptor);
        assert_eq!(
            plan.values()
                .as_slice()
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            raw
        );
        close(receipt.physical.max_kcl_a, 0.);
        close(receipt.physical.power_balance_w, 0.);
        let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = receipt.physical.energy else {
            panic!("expected BE interval")
        };
        close(e.capacitor_change_j, energy[0]);
        close(e.inductor_change_j, energy[1]);
        close(e.capacitor_be_damping_j, energy[2]);
        close(e.inductor_be_damping_j, energy[3]);
        close(e.energy_balance_j, 0.);
        assert_eq!(ctx.snapshot().unwrap().pending_bytes, 0);
        state = next;
    }
    drop(state);
    drop(plan);
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        base.committed_bytes
    );
}

#[test]
fn public_fixed_bdf2_rc_authenticated_history_signed_defect() {
    let cancel = AtomicBool::new(false);
    let ctx = context(&cancel);
    let job = ctx.open_job(limits(), &cancel).unwrap();
    let (records, _) = job
        .import_u64(&[0, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X], &cancel)
        .unwrap();
    let (params, _) = job.import_f64(&[1., 1., 1.], &cancel).unwrap();
    let (initials, _) = job.import_f64(&[0., 0., 0.], &cancel).unwrap();
    let src = job
        .bind_native_rlc_source(1, &records, &params, &initials, &cancel)
        .unwrap();
    let mut p = policy();
    p.restart = 2;
    let (x0, _) = job.initialize_native_rlc(&src, p, &cancel).unwrap();
    let h0 = NativeRlcHistoryV1 {
        previous: &x0,
        older: None,
    };
    let be = job
        .prepare_native_rlc_step(&src, NativeRlcMethodV1::BackwardEuler, 1., h0, &cancel)
        .unwrap();
    assert_eq!(be.receipt().coefficient_work.authorized, 8);
    let (x1, _) = job.step_native_rlc(&be, h0, p, &cancel).unwrap();
    let h1 = NativeRlcHistoryV1 {
        previous: &x1,
        older: Some(&x0),
    };
    let bdf = job
        .prepare_native_rlc_step(&src, NativeRlcMethodV1::Bdf2, 1., h1, &cancel)
        .unwrap();
    assert_eq!(bdf.receipt().coefficient_work.authorized, 16);
    assert_eq!(bdf.descriptor().discretization.a0_bits, 1.5_f64.to_bits());
    assert_eq!(bdf.values().as_slice(), &[1., -1.5, 1., 1.]);
    let (x2, r) = job.step_native_rlc(&bdf, h1, p, &cancel).unwrap();
    close(x2.as_slice()[0], 4. / 5.);
    close(x2.as_slice()[1], 1. / 5.);
    assert_eq!(
        x2.descriptor().predecessor_owner_id,
        Some(x1.values().owner_id())
    );
    let Some(NativeRlcIntervalEnergyV1::Bdf2(e)) = r.physical.energy else {
        panic!("expected BDF2 actual interval")
    };
    close(e.source_work_j, 4. / 5.);
    close(e.resistor_work_j, 16. / 25.);
    close(e.capacitor_change_j, 39. / 200.);
    close(e.capacitor_discrete_defect_j, -7. / 200.);
    close(e.capacitor_g_change_j, 3. / 20.);
    close(e.capacitor_g_dissipation_j, 1. / 100.);
    close(e.energy_balance_j, 0.);
    assert!(e.capacitor_discrete_defect_j < 0.);
    let h2 = NativeRlcHistoryV1 {
        previous: &x2,
        older: Some(&x1),
    };
    let (x3, _) = job.step_native_rlc(&bdf, h2, p, &cancel).unwrap();
    close(x3.as_slice()[0], 47. / 50.);
    assert_eq!(
        x3.descriptor().predecessor_owner_id,
        Some(x2.values().owner_id())
    );
    assert_eq!(
        x3.descriptor().plan_owner_ids,
        Some(bdf.descriptor().plan_owner_ids)
    );
    assert_eq!(ctx.snapshot().unwrap().pending_bytes, 0);
}

#[test]
fn public_grounded_rc_twenty_step_shared_implicit_row_projection() {
    let cancel = AtomicBool::new(false);
    let ctx = context(&cancel);
    let job = ctx.open_job(limits(), &cancel).unwrap();
    // One grounded node, R=2 ohm and C=0.5 F in parallel; I=0.75 A
    // is directed from ground to the node. Initial capacitor voltage 1 V.
    let words = [0, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X];
    let (records, _) = job.import_u64(&words, &cancel).unwrap();
    let (params, _) = job.import_f64(&[2., 0.5, 0.75], &cancel).unwrap();
    let (initials, _) = job.import_f64(&[0., 1., 0.], &cancel).unwrap();
    let base = ctx.snapshot().unwrap();
    let src = job
        .bind_native_rlc_source(1, &records, &params, &initials, &cancel)
        .unwrap();
    let p = GmresPolicyV1 {
        restart: 2,
        max_iterations: 100,
        relative_tolerance: 1e-12,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    };
    let (mut previous, initial) = job.initialize_native_rlc(&src, p, &cancel).unwrap();
    assert!(initial.refinement.is_none() && initial.row_projection.is_none());
    close(previous.as_slice()[0], 1.);
    close(previous.as_slice()[1], 0.25);
    let mut older = None;
    let mut retained_plan = None;
    let mut retained_key = None;
    let mut expected_v = 1.0_f64;
    let mut expected_older = 1.0_f64;
    let mut accepted_sweeps = 0_u32;

    for k in 1..=20 {
        // BE startup and explicit restart after the change in h. Reuse
        // each method/step-size plan for its entire fixed-step interval.
        let (method, h): (NativeRlcMethodV1, f64) = match k {
            1 => (NativeRlcMethodV1::BackwardEuler, 0.25),
            19 => (NativeRlcMethodV1::BackwardEuler, 0.5),
            20 => (NativeRlcMethodV1::Bdf2, 0.5),
            _ => (NativeRlcMethodV1::Bdf2, 0.25),
        };
        let bdf = method == NativeRlcMethodV1::Bdf2;
        let history = NativeRlcHistoryV1 {
            previous: &previous,
            older: if bdf { older.as_ref() } else { None },
        };
        let key = (method, h.to_bits());
        if retained_key != Some(key) {
            drop(retained_plan.take());
            retained_plan = Some(
                job.prepare_native_rlc_step(&src, method, h, history, &cancel)
                    .unwrap(),
            );
            retained_key = Some(key);
        }
        let plan = retained_plan.as_ref().unwrap();
        let pd = plan.descriptor();
        let plan_bytes = pd.capacity_bytes.iter().sum::<u64>();
        let old_raw = previous.as_slice().to_vec();
        let older_raw = older.as_ref().map(|x| x.as_slice().to_vec());
        let old_id = previous.descriptor().owner_id;
        let before = ctx.snapshot().unwrap();
        let (next, receipt) = job
            .step_native_rlc(plan, history, p, &cancel)
            .unwrap_or_else(|e| panic!("grounded RC step {k} refused: {e:?}"));

        // Independent scalar discretization of C*dv/dt + v/R = I.
        let ch = 0.5 / h;
        let v = if bdf {
            (0.75 + ch * (2. * expected_v - 0.5 * expected_older)) / (0.5 + 1.5 * ch)
        } else {
            (0.75 + ch * expected_v) / (0.5 + ch)
        };
        close(next.as_slice()[0], v);
        close(next.as_slice()[1], 0.75 - 0.5 * v);
        expected_older = expected_v;
        expected_v = v;

        assert_eq!(receipt.state, next.descriptor());
        assert_eq!(next.descriptor().step_index, k);
        assert_eq!(next.descriptor().predecessor_owner_id, Some(old_id));
        assert_eq!(next.descriptor().plan_owner_ids, Some(pd.plan_owner_ids));
        assert_ne!(next.descriptor().owner_id, old_id);
        assert_eq!(plan.descriptor(), pd);
        assert_eq!(previous.as_slice(), old_raw);
        assert_eq!(older.as_ref().map(|x| x.as_slice().to_vec()), older_raw);
        assert!(receipt.refinement.is_some());
        let row = receipt
            .row_projection
            .expect("implicit row projection receipt");
        assert_eq!(row.max_sweeps, 4);
        assert!(row.sweeps <= row.max_sweeps && row.accepted_sweeps <= row.sweeps);
        accepted_sweeps += u32::from(row.accepted_sweeps);
        assert!(receipt.physical.max_storage_relative <= 64. * f64::EPSILON);
        assert!(receipt.physical.max_row_relative <= 64. * f64::EPSILON);
        assert!(receipt.physical.capacitor_stored_j.is_finite());
        close(receipt.physical.capacitor_stored_j, 0.25 * v * v);
        match receipt.physical.energy.expect("elapsed implicit interval") {
            NativeRlcIntervalEnergyV1::BackwardEuler(e) if !bdf => {
                assert!(e.capacitor_be_damping_j >= 0.);
                assert!(e.energy_allowance_j.is_finite());
                assert!(e.energy_balance_j.is_finite());
                close(e.energy_balance_j, 0.);
            }
            NativeRlcIntervalEnergyV1::Bdf2(e) if bdf => {
                assert!(e.capacitor_g_dissipation_j >= 0.);
                assert!(e.inductor_g_dissipation_j >= 0.);
                assert!(e.capacitor_g_change_j.is_finite());
                assert!(e.max_g_identity_defect_j.is_finite());
                assert!(e.energy_allowance_j.is_finite());
                close(e.energy_balance_j, 0.);
            }
            _ => panic!("implicit interval energy method mismatch"),
        }
        let after = ctx.snapshot().unwrap();
        assert_eq!(
            after.committed_bytes,
            before.committed_bytes + next.values().capacity_bytes()
        );
        assert_eq!(after.live_owners, before.live_owners + 1);
        assert_eq!((after.pending_bytes, after.live_reservations), (0, 0));

        // Retire the older storage owner, retaining precisely two states and
        // the one plan. No hidden numeric owner survives the step.
        older = Some(previous);
        previous = next;
        let rolled = ctx.snapshot().unwrap();
        assert_eq!(
            rolled.committed_bytes,
            base.committed_bytes
                + plan_bytes
                + previous.values().capacity_bytes()
                + older.as_ref().unwrap().values().capacity_bytes()
        );
        assert_eq!(rolled.live_owners, base.live_owners + 5 + 2);
        assert_eq!((rolled.pending_bytes, rolled.live_reservations), (0, 0));
    }
    assert!(accepted_sweeps > 0, "exercise actual accepted row proposal");
    assert_eq!(records.as_slice(), words);
    assert_eq!(params.as_slice(), [2., 0.5, 0.75]);
    assert_eq!(initials.as_slice(), [0., 1., 0.]);
    drop(previous);
    drop(older);
    drop(retained_plan);
    let end = ctx.snapshot().unwrap();
    assert_eq!(end.committed_bytes, base.committed_bytes);
    assert_eq!(end.live_owners, base.live_owners);
    assert_eq!((end.pending_bytes, end.live_reservations), (0, 0));
}

#[test]
fn public_nonuniform_bdf2_rc_authenticated_interval_and_signed_energy() {
    let cancel = AtomicBool::new(false);
    let ctx = context(&cancel);
    let job = ctx.open_job(limits(), &cancel).unwrap();
    let (records, _) = job
        .import_u64(&[0, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X], &cancel)
        .unwrap();
    let (params, _) = job.import_f64(&[1., 1., 1.], &cancel).unwrap();
    let (initials, _) = job.import_f64(&[0., 0., 0.], &cancel).unwrap();
    let src = job
        .bind_native_rlc_source(1, &records, &params, &initials, &cancel)
        .unwrap();
    let mut p = policy();
    p.restart = 2;
    let (x0, _) = job.initialize_native_rlc(&src, p, &cancel).unwrap();
    let h0 = NativeRlcHistoryV1 {
        previous: &x0,
        older: None,
    };
    let be = job
        .prepare_native_rlc_step(&src, NativeRlcMethodV1::BackwardEuler, 1., h0, &cancel)
        .unwrap();
    assert_eq!(be.descriptor().discretization.previous_h_bits, None);
    let (x1, _) = job.step_native_rlc(&be, h0, p, &cancel).unwrap();
    drop(be);
    let h1 = NativeRlcHistoryV1 {
        previous: &x1,
        older: Some(&x0),
    };
    let invalid = job.prepare_native_rlc_step(&src, NativeRlcMethodV1::Bdf2, 0.25, h1, &cancel);
    assert!(
        matches!(invalid,Err(NativeRlcErrorV1::Input {phase:NativeRlcPhaseV1::Bdf2Plan,stage:NativeRlcStageV1::StepSize,code:NativeRlcInputCodeV1::StepRatioOutOfRange,raw_word:Some(w),work,..}) if w==0.25_f64.to_bits() && work.authorized==24)
    );
    let plan = job
        .prepare_native_rlc_step(&src, NativeRlcMethodV1::Bdf2, 0.5, h1, &cancel)
        .unwrap();
    let d = plan.descriptor().discretization;
    assert_eq!(d.previous_h_bits, Some(1.0_f64.to_bits()));
    assert_eq!(d.ratio_bits, Some(0.5_f64.to_bits()));
    assert_eq!(d.an_bits, (4.0_f64 / 3.).to_bits());
    assert_eq!(d.ap_bits, (-1.0_f64 / 6.).to_bits());
    assert_eq!(plan.receipt().coefficient_work.authorized, 24);
    let (x2, r) = job.step_native_rlc(&plan, h1, p, &cancel).unwrap();
    assert_eq!(
        r.audit.work.authorized,
        4 * 2 + 3 + u128::from(plan.descriptor().nnz) + 512 * 3 + 1
    );
    close(x2.as_slice()[0], 15. / 22.);
    close(x2.as_slice()[1], 7. / 22.);
    assert_eq!(x2.descriptor().discretization, Some(d));
    let Some(NativeRlcIntervalEnergyV1::VariableBdf2(e)) = r.physical.energy else {
        panic!("unequal interval requires signed variable BDF2 evidence")
    };
    close(e.source_work_j, 15. / 44.);
    close(e.resistor_work_j, 225. / 968.);
    close(e.capacitor_change_j, 104. / 968.);
    close(e.capacitor_discrete_defect_j, 1. / 968.);
    close(e.energy_balance_j, 0.);
    let h2 = NativeRlcHistoryV1 {
        previous: &x2,
        older: Some(&x1),
    };
    let invalid = job.step_native_rlc(&plan, h2, p, &cancel);
    assert!(
        matches!(invalid,Err(NativeRlcErrorV1::Input {phase:NativeRlcPhaseV1::Bdf2Step,stage:NativeRlcStageV1::Validate,code:NativeRlcInputCodeV1::IntervalMismatch,work,..}) if work.authorized==0)
    );
    assert_eq!(ctx.snapshot().unwrap().pending_bytes, 0);
}

#[test]
fn public_nonuniform_two_capacitor_network() {
    // Independently derived from C=[[2,-1],[-1,1]], G=I, b=[1,0].
    // BE h=1 gives v=[2/5,1/5]. BDF2 h=1/2, r=1/2:
    // (I+8/3*C)v=b+3*C*v_old, hence v=[78/145,33/145].
    let cancel = AtomicBool::new(false);
    let ctx = context(&cancel);
    let job = ctx.open_job(limits(), &cancel).unwrap();
    let (records, _) = job
        .import_u64(
            &[
                0, 0, 2, X, X, 0, 1, 2, X, X, 4, 0, 2, X, X, 4, 1, 0, X, X, 2, 2, 0, X, X,
            ],
            &cancel,
        )
        .unwrap();
    let (params, _) = job.import_f64(&[1., 1., 1., 1., 1.], &cancel).unwrap();
    let (initials, _) = job.import_f64(&[0., 0., 0., 0., 0.], &cancel).unwrap();
    let src = job
        .bind_native_rlc_source(2, &records, &params, &initials, &cancel)
        .unwrap();
    let p = policy();
    let (x0, _) = job.initialize_native_rlc(&src, p, &cancel).unwrap();
    let h0 = NativeRlcHistoryV1 {
        previous: &x0,
        older: None,
    };
    let be = job
        .prepare_native_rlc_step(&src, NativeRlcMethodV1::BackwardEuler, 1., h0, &cancel)
        .unwrap();
    let (x1, _) = job.step_native_rlc(&be, h0, p, &cancel).unwrap();
    vector(x1.as_slice(), [2. / 5., 1. / 5., 2. / 5., -1. / 5.]);
    drop(be);
    let h1 = NativeRlcHistoryV1 {
        previous: &x1,
        older: Some(&x0),
    };
    let plan = job
        .prepare_native_rlc_step(&src, NativeRlcMethodV1::Bdf2, 0.5, h1, &cancel)
        .unwrap();
    let (x2, r) = job.step_native_rlc(&plan, h1, p, &cancel).unwrap();
    vector(
        x2.as_slice(),
        [78. / 145., 33. / 145., 34. / 145., -33. / 145.],
    );
    assert!(r.physical.max_storage_relative <= 64. * f64::EPSILON);
    let Some(NativeRlcIntervalEnergyV1::VariableBdf2(e)) = r.physical.energy else {
        panic!("genuine variable interval")
    };
    close(e.energy_balance_j, 0.);
    assert_eq!(
        r.audit.work.authorized,
        4 * 4 + 3 * 2 + u128::from(plan.descriptor().nnz) + 512 * 5 + 1
    );
    assert_eq!(ctx.snapshot().unwrap().pending_bytes, 0);
}

#[test]
fn public_adaptive_rc_single_advance_rejection_and_retry() {
    let cancel = AtomicBool::new(false);
    let request = ResourceRequestV1::ExplicitV1(limits());
    let slots = LedgerSlotsV1 {
        jobs: 2,
        owners: 48,
        reservations: 24,
        pins: 48,
        metadata_bytes: 1_000_000,
    };
    let quote = quote_native_rlc_adaptive_context_v1(request, slots).unwrap();
    let ordinary = quote_resource_context_v1(request, slots).unwrap();
    assert_eq!(ordinary.metadata.shell_bytes, 8192);
    assert!(quote.metadata.shell_bytes >= ordinary.metadata.shell_bytes);
    let exact = LedgerSlotsV1 {
        metadata_bytes: quote.metadata.metadata_bytes,
        ..slots
    };
    let (ctx, permit) = create_native_rlc_adaptive_context_v1(request, exact, &cancel).unwrap();
    let job = ctx.open_job(limits(), &cancel).unwrap();
    let (records, _) = job
        .import_u64(&[0, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X], &cancel)
        .unwrap();
    let (params, _) = job.import_f64(&[1., 1., 1.], &cancel).unwrap();
    let (initials, _) = job.import_f64(&[0., 0., 0.], &cancel).unwrap();
    let source = job
        .bind_native_rlc_source(1, &records, &params, &initials, &cancel)
        .unwrap();
    let (tolerances, _) = job.import_f64(&[1. / 16., 0.], &cancel).unwrap();
    let tolerance = job
        .bind_native_rlc_storage_tolerances(&source, &tolerances, &cancel)
        .unwrap();
    let p = GmresPolicyV1 {
        restart: 2,
        max_iterations: 100,
        relative_tolerance: 1e-12,
        orthogonality_tolerance: 1e-10,
        ..policy()
    };
    let (initial, _) = job.initialize_native_rlc(&source, p, &cancel).unwrap();
    let initial_id = initial.values().owner_id();
    let base = ctx.snapshot().unwrap();
    let mut ctl = job
        .bind_native_rlc_adaptive_controller(
            permit,
            &source,
            initial,
            &tolerance,
            NativeRlcAdaptivePolicyV1 {
                start_time: 0.,
                stop_time: 0.75,
                h_initial: 0.5,
                h_min: 0.125,
                h_max: 0.5,
                max_accepted_steps: 4,
                max_attempts_per_step: 4,
                max_total_attempts: 8,
                solver: p,
            },
            &cancel,
        )
        .unwrap();
    assert_eq!(ctl.bind_work().prepaid, 256);
    let b = job.snapshot().unwrap().work_spent;
    let NativeRlcAdaptiveAdvanceV1::RejectedThreshold(r) =
        job.advance_native_rlc_adaptive(&mut ctl, &cancel).unwrap()
    else {
        panic!("expected genuine threshold rejection at h=0.5");
    };
    assert_eq!(r.attempt.actual_h_bits, 0.5_f64.to_bits());
    let a = r.trial.gmres.refinement.unwrap();
    let row = r.trial.gmres.row_projection.unwrap();
    let paid = r.attempt.work.prepaid
        + r.plan.coefficient_work.prepaid
        + r.plan.compile.work.prepaid
        + r.plan.rank_normalize.work.prepaid
        + r.plan.csc_validation_prepaid
        + r.trial.csc_validation_prepaid
        + r.trial.rhs.work.prepaid
        + r.trial.gmres.work.prepaid
        + a.current.work.prepaid
        + a.proposed.map_or(0, |p| p.work.prepaid)
        + a.retained.map_or(0, |p| p.work.prepaid)
        + row.auxiliary_prepaid
        + r.trial.audit.work.prepaid
        + r.indicator.work.prepaid;
    assert_eq!(r.rejected_prepaid, paid);
    assert_eq!(job.snapshot().unwrap().work_spent - b, paid);
    assert_eq!(ctl.stats().rejected_prepaid, paid);
    assert_eq!(ctl.stats().attempts_started, 1);
    assert_eq!(ctl.stats().accepted_steps, 0);
    assert_eq!(ctl.current_state().values().owner_id(), initial_id);
    assert_eq!(ctl.current_time_bits(), 0_f64.to_bits());
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        base.committed_bytes
    );
    for (i, t) in [0.375_f64, 0.75].into_iter().enumerate() {
        let predecessor = ctl.current_state().values().owner_id();
        let NativeRlcAdaptiveAdvanceV1::Accepted(a) =
            job.advance_native_rlc_adaptive(&mut ctl, &cancel).unwrap()
        else {
            panic!("expected one accepted smaller BE interval");
        };
        assert_eq!(a.attempt.method, NativeRlcMethodV1::BackwardEuler);
        assert_eq!(a.attempt.actual_h_bits, 0.375_f64.to_bits());
        assert_eq!(a.attempt.trial_time_bits, t.to_bits());
        assert_eq!(a.solve.state.predecessor_owner_id, Some(predecessor));
        assert_eq!(a.solve.state, ctl.current_state().descriptor());
        assert_eq!(ctl.stats().attempts_started, i as u64 + 2);
        assert_eq!(ctl.stats().accepted_steps, i as u64 + 1);
        assert_eq!(ctl.stats().rejected_prepaid, paid);
        assert_eq!(ctl.stats().attempts_since_accept, 0);
        close(
            ctl.current_state().as_slice()[0],
            1. - (1.375_f64).powi(-(i as i32 + 1)),
        );
        let s = ctx.snapshot().unwrap();
        assert_eq!(
            s.committed_bytes,
            base.committed_bytes + 16 * (i as u64 + 1)
        );
        assert_eq!((s.pending_bytes, s.live_reservations), (0, 0));
    }
    let before = ctx.snapshot().unwrap();
    assert!(
        matches!(job.advance_native_rlc_adaptive(&mut ctl, &cancel).unwrap(),
        NativeRlcAdaptiveAdvanceV1::Completed { time_bits, .. } if time_bits == 0.75_f64.to_bits())
    );
    assert_eq!(ctx.snapshot().unwrap(), before);
    let id = ctl.current_state().values().owner_id();
    let state = ctl.into_current_state();
    assert_eq!(state.values().owner_id(), id);
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        base.committed_bytes
    );
    assert_eq!(
        ctx.snapshot().unwrap().metadata_bytes,
        quote.metadata.metadata_bytes
    );
}
