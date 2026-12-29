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
                operand: NativeRlcOperandV1::InitialState,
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
    let e = r1.physical.energy.expect("one elapsed BE interval");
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
        let e = receipt
            .physical
            .energy
            .expect("accepted elapsed BE interval");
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
        let e = receipt.physical.energy.unwrap();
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
