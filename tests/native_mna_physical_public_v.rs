//! Public authenticated physical diagnostic, not a solve or accepted time step.
//! All reference values follow analytic circuit laws on supplied raw states.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;

static NO: AtomicBool = AtomicBool::new(false);

fn context() -> (ResourceContextV1, ResourceLimitsV1) {
    let limits = ResourceLimitsV1 {
        resident_bytes: 512 << 20,
        work_credits: 2_000_000_000,
        payload_bytes: 64 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    (
        create_resource_context_v1(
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
        .unwrap(),
        limits,
    )
}

fn record(tag: u64, from: u64, to: u64) -> [u64; 5] {
    [tag, from, to, u64::MAX, u64::MAX]
}

fn unchanged_owners(pre: ResourceContextSnapshotV1, post: ResourceContextSnapshotV1) {
    assert_eq!(post.committed_bytes, pre.committed_bytes);
    assert_eq!(post.live_owners, pre.live_owners);
    assert_eq!(post.live_pin_slots, pre.live_pin_slots);
    assert_eq!(post.payload_spent, pre.payload_spent);
    assert_eq!(post.pending_bytes, 0);
    assert_eq!(post.live_reservations, 0);
    assert_eq!(post.allocator_attempts - pre.allocator_attempts, 2);
    assert_eq!(post.allocator_returns - pre.allocator_returns, 2);
    assert_eq!(post.accepted_allocations - pre.accepted_allocations, 2);
    assert_eq!(post.health, pre.health);
}

fn check_audit<'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    ev: &NativeMnaEvaluationV1<'j>,
    tariff: u64,
    history: [Option<&PinnedF64V1<'_>>; 2],
) -> NativeMnaPhysicalReceiptV1 {
    let pre = ctx.snapshot().unwrap();
    let job_pre = job.snapshot().unwrap();
    let audit = job.audit_native_mna_physical_v1(ev, &NO).unwrap();
    let post = ctx.snapshot().unwrap();
    let job_post = job.snapshot().unwrap();
    let descriptor = ev.receipt().descriptor;
    let p = descriptor.source.nodes;
    let d = descriptor.source.devices;
    assert_eq!(audit.descriptor, descriptor);
    assert_eq!(audit.lengths, [p, p]);
    assert!(audit.requested_bytes[0] > 0);
    assert_eq!(audit.requested_bytes[1], u128::from(p) * 8);
    for i in 0..2 {
        assert!(u128::from(audit.actual_capacity_bytes[i]) >= audit.requested_bytes[i]);
    }
    assert_eq!(
        audit.history_owner_ids,
        history.map(|pin| pin.map(|p| p.owner_id()))
    );
    let distinct = history[0].map_or(0, |p| u128::from(p.capacity_bytes()))
        + history[1].map_or(0, |p| {
            if history[0].is_some_and(|a| a.owner_id() == p.owner_id()) {
                0
            } else {
                u128::from(p.capacity_bytes())
            }
        });
    assert_eq!(audit.distinct_history_bytes, distinct);
    assert_eq!(
        audit.work.authorized,
        u128::from((16 + tariff) * d + 3 * p + 1)
    );
    assert_eq!(
        audit.work.actions,
        u128::from(2 * d + 2 * p.div_ceil(256) + p + 1)
    );
    assert_eq!(
        audit.work.prepaid,
        audit.work.authorized + u128::from(audit.work.unused)
    );
    assert_eq!(post.work_spent - pre.work_spent, audit.work.prepaid);
    assert_eq!(job_post.work_spent - job_pre.work_spent, audit.work.prepaid);
    assert_eq!(job_post.pinned_bytes, job_pre.pinned_bytes);
    assert_eq!(job_post.distinct_pins, job_pre.distinct_pins);
    assert_eq!(job_post.pending_bytes, 0);
    assert_eq!(job_post.live_reservations, 0);
    unchanged_owners(pre, post);
    let values = audit.physical;
    assert_eq!(values.max_kcl_a, 0.);
    assert_eq!(values.power_balance_w, 0.);
    for relative in [
        values.max_kcl_relative,
        values.max_voltage_source_relative,
        values.max_storage_relative,
    ] {
        assert!((0. ..=64. * f64::EPSILON).contains(&relative));
    }
    values
}

fn released(ctx: &ResourceContextV1) {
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
fn public_native_mna_physical_signed_source_and_three_modes() {
    let (ctx, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    // V=2, R=1, I=+1 (absorbing source), C=1, initial C voltage=2.
    // All positive terminals are node 0, negative terminals ground 1.
    // Branch order voltage source then capacitor. Supply current -4 A,
    // resistor +2 A, independent current source +1 A, capacitor +1 A.
    let mut raw = Vec::new();
    for tag in [1, 0, 2, 4] {
        raw.extend(record(tag, 0, 1));
    }
    let (records, _) = job.import_u64(&raw, &NO).unwrap();
    let (params, _) = job.import_f64(&[2., 1., 1., 1., 2.], &NO).unwrap();
    let source = job
        .bind_native_mna_source_v1(1, &records, &params, &NO)
        .unwrap();
    let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let (x, _) = job.import_f64(&[2., -4., 1.], &NO).unwrap();
    let (previous, _) = job.import_f64(&[1., -4., 1.], &NO).unwrap();
    let (older, _) = job.import_f64(&[0., -4., 1.], &NO).unwrap();
    use NativeMnaEvaluationModeV1 as Mode;
    for (mode, tariff, histories) in [
        (Mode::Initial, 256, [None, None]),
        (
            Mode::BackwardEuler {
                h: 1.,
                previous: &previous,
            },
            320,
            [Some(&previous), None],
        ),
        (
            Mode::Bdf2 {
                h: 1.,
                previous_h: 1.,
                previous: &previous,
                older: &older,
            },
            640,
            [Some(&previous), Some(&older)],
        ),
    ] {
        let ev = job
            .evaluate_native_mna_mode_v1(&structure, &x, mode, &NO)
            .unwrap();
        let a = check_audit(&ctx, &job, &ev, tariff, histories);
        // V delivers 8 W, I absorbs 2 W: net source delivered 6 W.
        assert_eq!(
            (
                a.source_delivered_w,
                a.resistor_absorbed_w,
                a.capacitor_absorbed_w,
                a.inductor_absorbed_w,
                a.capacitor_stored_j,
                a.inductor_stored_j
            ),
            (6., 4., 2., 0., 2., 0.)
        );
        match (tariff, a.energy) {
            (256, None) => {}
            (320, Some(NativeRlcIntervalEnergyV1::BackwardEuler(e))) => {
                assert_eq!(
                    (
                        e.source_work_j,
                        e.resistor_work_j,
                        e.capacitor_change_j,
                        e.inductor_change_j,
                        e.capacitor_be_damping_j,
                        e.inductor_be_damping_j,
                        e.energy_balance_j
                    ),
                    (6., 4., 1.5, 0., 0.5, 0., 0.)
                );
                assert_eq!(e.reciprocal_mismatch_bound, 0.);
                assert!(e.max_storage_energy_defect_j <= e.energy_allowance_j);
                assert!(e.energy_allowance_j.is_finite());
            }
            (640, Some(NativeRlcIntervalEnergyV1::Bdf2(e))) => {
                // y'=3/2(2−1)−1/2(1−0)=1. G=1/4(y²+(2y−old)²);
                // Gnew=13/4, Gold=5/4, difference=2, second difference=0.
                assert_eq!(
                    (
                        e.source_work_j,
                        e.resistor_work_j,
                        e.capacitor_change_j,
                        e.inductor_change_j,
                        e.capacitor_discrete_defect_j,
                        e.inductor_discrete_defect_j
                    ),
                    (6., 4., 1.5, 0., 0.5, 0.)
                );
                assert_eq!(
                    (
                        e.capacitor_g_change_j,
                        e.inductor_g_change_j,
                        e.capacitor_g_dissipation_j,
                        e.inductor_g_dissipation_j,
                        e.energy_balance_j,
                        e.reciprocal_mismatch_bound
                    ),
                    (2., 0., 0., 0., 0., 0.)
                );
                assert!(e.max_storage_energy_defect_j <= e.energy_allowance_j);
                assert!(e.max_g_identity_defect_j <= e.energy_allowance_j);
                assert!(e.energy_allowance_j.is_finite());
            }
            other => panic!("unexpected physical energy receipt: {other:?}"),
        }
    }
    // KCL deliberately still balances at V=3, but the authored ideal
    // source law demands 2 V. This is a diagnostic of the actual raw
    // trial, not a solver acceptance or fabricated linear residual.
    let (wrong, _) = job.import_f64(&[3., -5., 1.], &NO).unwrap();
    let ev = job
        .evaluate_native_mna_mode_v1(&structure, &wrong, Mode::Initial, &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let e = job.audit_native_mna_physical_v1(&ev, &NO).unwrap_err();
    let after = ctx.snapshot().unwrap();
    assert_eq!(e.stage, NativeMnaPhysicalAuditStageV1::Device);
    assert_eq!(e.index, Some(0));
    assert!(matches!(
        e.cause,
        NativeMnaPhysicalAuditCauseV1::VoltageSourceLaw { .. }
    ));
    assert_eq!(e.work.authorized, 4 * 16 + 2 + 256);
    assert_eq!(after.work_spent - before.work_spent, e.work.prepaid);
    unchanged_owners(before, after);
    drop(ev);
    drop(wrong);
    drop(older);
    drop(previous);
    drop(x);
    drop(structure);
    drop(params);
    drop(records);
    released(&ctx);
}

#[test]
#[ignore = "explicit 100k-node connected physical diagnostic gate; run with --ignored"]
fn public_native_mna_physical_connected_100k_rc() {
    const N: u64 = 100_000;
    const D: u64 = 3 * N - 1;
    const U: u64 = 2 * N;
    let (ctx, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    // One connected chain of 99,999 finite 1-ohm links, alternating
    // node voltages 1/2 V. Each grounded 1 F capacitor has zero current
    // at equilibrium; each grounded independent current source exactly
    // cancels the adjacent resistor currents. Unlike a diagonal matrix,
    // every interior node has two coupled offdiagonal resistor contacts.
    let mut topology = Vec::with_capacity((5 * D) as usize);
    let mut parameters = Vec::with_capacity((4 * N - 1) as usize);
    for i in 0..N - 1 {
        topology.extend(record(0, i, i + 1));
        parameters.push(1.);
    }
    for i in 0..N {
        let v = if i % 2 == 0 { 1. } else { 2. };
        let degree = if i == 0 || i == N - 1 { 1. } else { 2. };
        topology.extend(record(2, i, N));
        parameters.push(if i % 2 == 0 { degree } else { -degree });
        topology.extend(record(4, i, N));
        parameters.extend([1., v]);
    }
    let (records, _) = job.import_u64(&topology, &NO).unwrap();
    let (params, _) = job.import_f64(&parameters, &NO).unwrap();
    drop(topology);
    drop(parameters);
    let source = job
        .bind_native_mna_source_v1(N, &records, &params, &NO)
        .unwrap();
    let shape = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    assert_eq!(
        (
            shape.receipt().source.nodes,
            shape.receipt().source.unknowns,
            shape.receipt().source.devices
        ),
        (N, U, D)
    );
    let mut state = vec![0.; U as usize];
    for (i, v) in state[..N as usize].iter_mut().enumerate() {
        *v = if i % 2 == 0 { 1. } else { 2. };
    }
    let (x, _) = job.import_f64(&state, &NO).unwrap();
    let (history, _) = job.import_f64(&state, &NO).unwrap();
    drop(state);
    assert_ne!(x.owner_id(), history.owner_id());
    let ev = job
        .evaluate_native_mna_mode_v1(
            &shape,
            &x,
            NativeMnaEvaluationModeV1::Bdf2 {
                h: 1.,
                previous_h: 1.,
                previous: &history,
                older: &history,
            },
            &NO,
        )
        .unwrap();
    // True coupled Jacobian, and analytic exact equilibrium residuals.
    assert!(ev.residual().as_slice().iter().all(|&f| f == 0.));
    let ptr = ev.col_ptr().as_slice();
    let rows = ev.row_idx().as_slice();
    let values = ev.jacobian_values().as_slice();
    for i in 1..N as usize - 1 {
        let range = ptr[i] as usize..ptr[i + 1] as usize;
        let row_idx = &rows[range.clone()];
        let val = &values[range];
        for neighbor in [i - 1, i + 1] {
            let pos = row_idx.binary_search(&(neighbor as u64)).unwrap();
            assert_eq!(val[pos], -1.);
        }
    }
    let a = check_audit(&ctx, &job, &ev, 640, [Some(&history), Some(&history)]);
    // Each 1 V difference across 1 Ω dissipates 1 W. Each edge has
    // one 1 V endpoint absorbing 1 W from its local current source,
    // and one 2 V endpoint delivering 2 W. Net 1 W per edge.
    let power = (N - 1) as f64;
    let stored = (N / 2) as f64 * (0.5 + 2.);
    assert_eq!(
        (
            a.source_delivered_w,
            a.resistor_absorbed_w,
            a.capacitor_absorbed_w,
            a.inductor_absorbed_w,
            a.capacitor_stored_j,
            a.inductor_stored_j
        ),
        (power, power, 0., 0., stored, 0.)
    );
    let Some(NativeRlcIntervalEnergyV1::Bdf2(e)) = a.energy else {
        panic!("missing equal-BDF2 physical audit")
    };
    assert_eq!((e.source_work_j, e.resistor_work_j), (power, power));
    for v in [
        e.capacitor_change_j,
        e.inductor_change_j,
        e.capacitor_discrete_defect_j,
        e.inductor_discrete_defect_j,
        e.capacitor_g_change_j,
        e.inductor_g_change_j,
        e.capacitor_g_dissipation_j,
        e.inductor_g_dissipation_j,
        e.energy_balance_j,
        e.reciprocal_mismatch_bound,
    ] {
        assert_eq!(v, 0.);
    }
    assert!(e.max_storage_energy_defect_j <= e.energy_allowance_j);
    assert!(e.max_g_identity_defect_j <= e.energy_allowance_j);
    assert!(e.energy_allowance_j.is_finite());
    println!(
        "100k connected RC raw equilibrium: nodes={N} unknowns={U} devices={D} source=resistor={power} W stored={stored} J tracked_peak={} bytes, total_paid={} (not solver/time acceptance or performance benchmark)",
        ctx.snapshot().unwrap().peak_resident_bytes,
        ctx.snapshot().unwrap().work_spent
    );
    drop(ev);
    drop(history);
    drop(x);
    drop(shape);
    drop(params);
    drop(records);
    released(&ctx);
}
