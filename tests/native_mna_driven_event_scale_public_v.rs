//! Post-prereg supplementary scale diagnostic. Exact analytic replicated
//! connected physical banks, not a general convergence/performance claim.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const N: u64 = 50_000;
const P: u64 = 2 * N;
const D: u64 = 6 * N - 1;
const U: u64 = 5 * N;
const X: u64 = u64::MAX;
fn record(tag: u64, from: u64, to: u64) -> [u64; 5] {
    [tag, from, to, X, X]
}
fn state(nodes: [f64; 2], branches: [f64; 3]) -> Vec<f64> {
    let mut x = Vec::with_capacity(U as usize);
    for _ in 0..N {
        x.extend(nodes);
    }
    for _ in 0..N {
        x.extend(branches);
    }
    x
}
fn assert_all(x: &[f64], nodes: [f64; 2], branches: [f64; 3]) {
    assert_eq!(x.len(), U as usize);
    let (pairs, remainder) = x[..P as usize].as_chunks::<2>();
    assert!(remainder.is_empty());
    for (i, pair) in pairs.iter().enumerate() {
        assert_eq!(*pair, nodes, "node bank {i}");
    }
    let (triples, remainder) = x[P as usize..].as_chunks::<3>();
    assert!(remainder.is_empty());
    for (i, triple) in triples.iter().enumerate() {
        assert_eq!(*triple, branches, "branch bank {i}");
    }
}
fn physical(p: NativeMnaPhysicalReceiptV1, per_bank: [f64; 6]) {
    let actual = [
        p.source_delivered_w,
        p.resistor_absorbed_w,
        p.capacitor_absorbed_w,
        p.inductor_absorbed_w,
        p.capacitor_stored_j,
        p.inductor_stored_j,
    ];
    assert_eq!(actual, per_bank.map(|v| v * N as f64));
    assert_eq!(p.max_kcl_a, 0.);
    assert_eq!(p.max_kcl_relative, 0.);
    assert_eq!(p.max_storage_relative, 0.);
    assert_eq!(p.max_voltage_source_relative, 0.);
    assert_eq!(p.power_balance_w, 0.);
}
#[test]
#[ignore = "explicit connected 100k real-node same-time Event gate"]
fn public_n4c1_scale_connected_100k_real_nodes() {
    let limits = ResourceLimitsV1 {
        resident_bytes: 1 << 30,
        work_credits: 20_000_000_000,
        payload_bytes: 256 << 20,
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
    let (ctx, mut permit) = create_native_mna_driven_event_context_v1(
        ResourceRequestV1::ExplicitV1(limits),
        slots,
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(limits, &NO).unwrap();
    let mut raw = Vec::with_capacity((5 * D) as usize);
    let mut par = Vec::with_capacity((8 * N - 1) as usize);
    let mut ord = Vec::with_capacity(P as usize);
    // Real 1Ω neighboring b-b resistors. All b nodes share voltage at each
    // endpoint, so these nonzero off-diagonal stamps carry zero current.
    for i in 0..N - 1 {
        raw.extend(record(0, 2 * i + 1, 2 * i + 3));
        par.push(1.);
    }
    for i in 0..N {
        let a = 2 * i;
        let b = a + 1;
        let k = N - 1 + 5 * i;
        raw.extend(record(1, a, P)); // ideal voltage
        raw.extend(record(0, b, P)); // resistor
        raw.extend(record(4, a, b)); // NON-ground capacitor
        raw.extend(record(5, a, P)); // inductor
        raw.extend(record(2, P, b)); // current into b
        par.extend([3., 1., 1., 0., 1., 0., 1.]);
        ord.extend([k, k + 4]);
    }
    let records = job.import_u64(&raw, &NO).unwrap().0;
    let params = job.import_f64(&par, &NO).unwrap().0;
    drop(raw);
    drop(par);
    let source = job
        .bind_native_mna_source_v1(P, &records, &params, &NO)
        .unwrap();
    let s = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let sr = s.receipt();
    assert_eq!(
        (sr.source.nodes, sr.source.devices, sr.source.unknowns),
        (P, D, U)
    );
    let ptr = s.col_ptr().as_slice();
    let rows = s.row_idx().as_slice();
    for i in 0..N - 1 {
        let b = 2 * i + 1;
        let next = b + 2;
        assert!(
            rows[ptr[b as usize] as usize..ptr[(b + 1) as usize] as usize]
                .binary_search(&next)
                .is_ok()
        );
        assert!(
            rows[ptr[next as usize] as usize..ptr[(next + 1) as usize] as usize]
                .binary_search(&b)
                .is_ok()
        );
    }
    assert_eq!(s.branch_kinds().unwrap().as_slice().len(), 3 * N as usize);
    let (branch_triplets, remainder) = s.branch_kinds().unwrap().as_slice().as_chunks::<3>();
    assert!(remainder.is_empty());
    assert!(branch_triplets.iter().all(|r| *r == [1, 4, 5]));
    let ord = job.import_u64(&ord, &NO).unwrap().0;
    let tl = job.import_f64(&[0., 1.], &NO).unwrap().0;
    let tr = job.import_f64(&[0., 2.], &NO).unwrap().0;
    let mut vl = Vec::with_capacity((2 * P) as usize);
    let mut vr = Vec::with_capacity((2 * P) as usize);
    for _ in 0..2 * N {
        vl.extend([2., 0.]);
    }
    for _ in 0..N {
        vr.extend([2., -1.]);
    }
    for _ in 0..N {
        vr.extend([4., 3.]);
    }
    let vl = job.import_f64(&vl, &NO).unwrap().0;
    let vr = job.import_f64(&vr, &NO).unwrap().0;
    let (left, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &tl, &vl, &NO)
        .unwrap();
    let (right, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &tr, &vr, &NO)
        .unwrap();
    let g0 = job
        .import_f64(&state([2., 2.], [-2., 2., 0.]), &NO)
        .unwrap()
        .0;
    let g1 = job
        .import_f64(&state([2., 1.], [-3., 1., 2.]), &NO)
        .unwrap()
        .0;
    let ge = job
        .import_f64(&state([3., 2.], [-3., 1., 2.]), &NO)
        .unwrap()
        .0;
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
    let (initial, ir) = job
        .accept_native_mna_driven_initial_v1(
            permit.driven_mut(),
            &s,
            &g0,
            &left,
            0.,
            gm,
            policy,
            &NO,
        )
        .unwrap();
    assert_all(initial.as_slice(), [2., 2.], [-2., 2., 0.]);
    physical(ir.acceptance.physical.physical, [4., 4., 0., 0., 0., 0.]);
    let (prior, br) = job
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &s,
            &g1,
            &left,
            &initial,
            1.,
            gm,
            policy,
            &NO,
        )
        .unwrap();
    assert_all(prior.as_slice(), [2., 1.], [-3., 1., 2.]);
    physical(br.acceptance.physical.physical, [6., 1., 1., 4., 0.5, 2.]);
    let prior_desc = prior.descriptor();
    let pre = ctx.snapshot().unwrap();
    let (ev, r) = job
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &s,
            &ge,
            &left,
            &right,
            &prior,
            gm,
            policy,
            &NO,
        )
        .unwrap();
    assert_all(ev.as_slice(), [3., 2.], [-3., 1., 2.]);
    assert_all(prior.as_slice(), [2., 1.], [-3., 1., 2.]);
    assert_eq!(prior.descriptor(), prior_desc);
    let proof = r.acceptance.acceptance;
    assert_eq!(ev.descriptor().state, proof.state);
    assert_eq!(proof.state.method, NativeMnaEvaluationMethodV1::Event);
    assert_eq!(proof.state.time_bits, prior_desc.state.time_bits);
    assert_eq!(proof.state.time_bits, 1f64.to_bits());
    assert_eq!(proof.state.h_bits, None);
    assert_eq!(proof.state.lineage_id, 3);
    assert_eq!(proof.state.predecessor_lineage_id, Some(2));
    assert_eq!(proof.state.step_index, 2);
    assert_eq!(r.previous_program, left.descriptor());
    assert_eq!(r.acceptance.program, right.descriptor());
    assert_eq!(ev.descriptor().program, right.descriptor());
    assert_ne!(
        left.descriptor().drive_owner_ids,
        right.descriptor().drive_owner_ids
    );
    let NativeMnaDrivePwlReceiptV1::Interpolated(sample) = r.acceptance.sample else {
        panic!("real full right PWL row required")
    };
    assert_eq!(sample.initialized_values, P);
    assert_eq!(sample.descriptor.target_time_bits, 1f64.to_bits());
    assert_eq!(sample.descriptor.program, right.descriptor());
    assert_eq!(proof.initial_evaluation.descriptor.discretization, None);
    assert_eq!(proof.initial_evaluation.coefficient_work, None);
    let hist = [Some(prior.values().owner_id()), None];
    assert_eq!(proof.initial_evaluation.descriptor.history_owner_ids, hist);
    assert_eq!(proof.physical.history_owner_ids, hist);
    assert_eq!(
        proof.physical.distinct_history_bytes,
        u128::from(prior.values().capacity_bytes())
    );
    assert_eq!(
        proof.physical.descriptor,
        proof.nonlinear.final_eval_descriptor
    );
    assert_eq!(proof.physical.physical.energy, None);
    physical(proof.physical.physical, [11., 4., 1., 6., 0.5, 2.]);
    assert_eq!(
        proof.physical.physical.capacitor_stored_j,
        br.acceptance.physical.physical.capacitor_stored_j
    );
    assert_eq!(
        proof.physical.physical.inductor_stored_j,
        br.acceptance.physical.physical.inductor_stored_j
    );
    assert_eq!(
        proof.disposition,
        NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
    );
    assert_eq!(proof.nonlinear.counts.directions_issued, 0);
    let post = ctx.snapshot().unwrap();
    assert_eq!(
        (
            pre.committed_bytes,
            pre.live_owners,
            pre.live_pin_slots,
            pre.live_reservations
        ),
        (
            post.committed_bytes,
            post.live_owners,
            post.live_pin_slots,
            post.live_reservations
        )
    );
    println!(
        "N4c1 scale result: nodes={P} banks={N} devices={D} unknowns={U} event source={}W resistor={}W capacitor={}W inductor={}W C={}J L={}J",
        proof.physical.physical.source_delivered_w,
        proof.physical.physical.resistor_absorbed_w,
        proof.physical.physical.capacitor_absorbed_w,
        proof.physical.physical.inductor_absorbed_w,
        proof.physical.physical.capacitor_stored_j,
        proof.physical.physical.inductor_stored_j
    );
}
