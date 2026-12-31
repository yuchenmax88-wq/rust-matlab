//! Actual shared storage-mode evaluation of 100,000 grounded nodes and
//! 100,000 storage branch unknowns. Exact dyadic independent equations;
//! no convergence, time-controller, rank, elapsed-time or MATLAB claim.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);

#[test]
fn public_native_mna_storage_100k_nodes_shared_modes() {
    const N: u64 = 100_000;
    const U: u64 = 2 * N;
    const B: u64 = 96 << 20;
    const W: u128 = 400_000_000;
    const PAYLOAD: u64 = 104 * N;
    let limits = ResourceLimitsV1 {
        resident_bytes: B,
        work_credits: W,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let ctx = create_resource_context_v1(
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
    // Reverse original record ordering. For electrical node i the actual
    // branch unknown is b(i)=2N-1-i. Even i: C=2, v(0)=1;
    // odd i: L=1/2, i(0)=1. Each is oriented node -> ground.
    let (records, _) = {
        let mut data = Vec::with_capacity(5 * N as usize);
        for i in (0..N).rev() {
            data.extend([if i % 2 == 0 { 4 } else { 5 }, i, N, u64::MAX, u64::MAX]);
        }
        job.import_u64(&data, &NO).unwrap()
    };
    let (params, _) = {
        let mut data = Vec::with_capacity(2 * N as usize);
        for i in (0..N).rev() {
            data.extend([if i % 2 == 0 { 2.0 } else { 0.5 }, 1.0]);
        }
        job.import_f64(&data, &NO).unwrap()
    };
    // Actual history pins: current voltage/current (4,3), previous (2,1),
    // older (1,0). Both BE and equal-step BDF2 use h=1/2.
    let states = |voltage: f64, current: f64| {
        let mut data = vec![voltage; U as usize];
        data[N as usize..].fill(current);
        job.import_f64(&data, &NO).unwrap().0
    };
    let x = states(4., 3.);
    let previous = states(2., 1.);
    let older = states(1., 0.);
    let before = ctx.snapshot().unwrap();
    assert_eq!(before.payload_spent, PAYLOAD);
    let source = job
        .bind_native_mna_source_v1(N, &records, &params, &NO)
        .unwrap();
    let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let sr = structure.receipt();
    assert_eq!(
        (
            sr.source.nodes,
            sr.source.devices,
            sr.source.unknowns,
            sr.source.branch_unknowns,
            sr.source.storage_devices,
            sr.source.voltage_sources
        ),
        (N, N, U, N, N, 0)
    );
    assert_eq!(sr.source.family, NativeMnaStructureFamilyV1::Storage);
    assert_eq!(
        (sr.terms, sr.structural_nnz, sr.max_col_len),
        (3 * N, 3 * N, 2)
    );
    assert_eq!(sr.lengths, [3 * N, U + 1, 3 * N, N]);
    let kinds = structure.branch_kinds().unwrap();
    assert_eq!(sr.branch_kind_owner_id, Some(kinds.owner_id()));
    assert_eq!(
        sr.owner_ids,
        [
            structure.col_ptr().owner_id(),
            structure.row_idx().owner_id()
        ]
    );
    let ptr = structure.col_ptr().as_slice();
    let rows = structure.row_idx().as_slice();
    for i in 0..N as usize {
        let b = U as usize - 1 - i;
        assert_eq!(&rows[ptr[i] as usize..ptr[i + 1] as usize], &[b as u64]);
        assert_eq!(
            &rows[ptr[b] as usize..ptr[b + 1] as usize],
            &[i as u64, b as u64]
        );
        assert_eq!(
            kinds.as_slice()[b - N as usize],
            if i % 2 == 0 { 4 } else { 5 }
        );
    }
    let structural_bytes = [
        structure.col_ptr().capacity_bytes(),
        structure.row_idx().capacity_bytes(),
        kinds.capacity_bytes(),
    ]
    .into_iter()
    .sum::<u64>();
    let base = ctx.snapshot().unwrap();
    assert_eq!(
        base.committed_bytes,
        before.committed_bytes + structural_bytes
    );
    assert_eq!(base.live_owners, before.live_owners + 3);
    assert_eq!(base.live_pin_slots, before.live_pin_slots + 3);

    use NativeMnaEvaluationMethodV1 as M;
    use NativeMnaEvaluationModeV1 as Mode;
    use NativeMnaResidualUnitV1 as Unit;
    for (method, mode, hist, coefficient, input_state_bytes) in [
        (
            M::Initial,
            Mode::Initial,
            [None, None],
            None,
            x.capacity_bytes(),
        ),
        (
            M::BackwardEuler,
            Mode::BackwardEuler {
                h: 0.5,
                previous: &previous,
            },
            [Some(previous.owner_id()), None],
            Some(8),
            x.capacity_bytes() + previous.capacity_bytes(),
        ),
        (
            M::Bdf2,
            Mode::Bdf2 {
                h: 0.5,
                previous_h: 0.5,
                previous: &previous,
                older: &older,
            },
            [Some(previous.owner_id()), Some(older.owner_id())],
            Some(16),
            x.capacity_bytes() + previous.capacity_bytes() + older.capacity_bytes(),
        ),
    ] {
        let pre_mode = ctx.snapshot().unwrap();
        let ev = job
            .evaluate_native_mna_mode_v1(&structure, &x, mode, &NO)
            .unwrap();
        let er = ev.receipt();
        let d = er.descriptor;
        assert_eq!(d.source, sr.source);
        assert_eq!(d.structure_owner_ids, sr.owner_ids);
        assert_eq!(d.branch_kind_owner_id, sr.branch_kind_owner_id);
        assert_eq!(d.x_owner_id, x.owner_id());
        assert_eq!(d.mode, method);
        assert_eq!(d.history_owner_ids, hist);
        assert_eq!(er.coefficient_work.map(|w| w.prepaid), coefficient);
        match method {
            M::Initial => assert_eq!(d.discretization, None),
            M::BackwardEuler | M::Bdf2 => {
                let z = d.discretization.unwrap();
                assert_eq!(z.h_bits, 0.5f64.to_bits());
                assert_eq!(z.inv_h_bits, 2f64.to_bits());
                let bdf = method == M::Bdf2;
                assert_eq!(z.previous_h_bits, bdf.then_some(0.5f64.to_bits()));
                assert_eq!(z.ratio_bits, bdf.then_some(1f64.to_bits()));
                assert_eq!(z.a0_bits, (if bdf { 3f64 } else { 2f64 }).to_bits());
                assert_eq!(z.an_bits, (if bdf { 1.5f64 } else { 1f64 }).to_bits());
                assert_eq!(z.ap_bits, (if bdf { -0.5f64 } else { 0f64 }).to_bits());
            }
            M::Static | M::Event => unreachable!(),
        }
        assert_eq!(
            er.distinct_input_bytes,
            u128::from(
                records.capacity_bytes()
                    + params.capacity_bytes()
                    + structural_bytes
                    + input_state_bytes
            )
        );
        assert_eq!(d.structural_nnz, 3 * N);
        let initial = method == M::Initial;
        let bdf = method == M::Bdf2;
        let k = if initial { 2 * N } else { 3 * N };
        assert_eq!(d.numeric_nnz, k);
        assert_eq!(
            d.coordinate_storage,
            if initial {
                NativeMnaCoordinateStorageV1::Compacted
            } else {
                NativeMnaCoordinateStorageV1::BorrowedStructure
            }
        );
        if initial {
            assert_ne!(ev.col_ptr().owner_id(), structure.col_ptr().owner_id());
            assert_ne!(ev.row_idx().owner_id(), structure.row_idx().owner_id());
        } else {
            assert_eq!(d.numeric_coordinate_owner_ids, sr.owner_ids);
            assert_eq!(ev.col_ptr().as_slice().as_ptr(), ptr.as_ptr());
            assert_eq!(ev.row_idx().as_slice().as_ptr(), rows.as_ptr());
        }
        let p = ev.col_ptr().as_slice();
        let r = ev.row_idx().as_slice();
        let j = ev.jacobian_values().as_slice();
        let f = ev.residual().as_slice();
        let ferr = ev.residual_sum_error().as_slice();
        assert_eq!(p.len(), U as usize + 1);
        assert_eq!(p[U as usize], k);
        assert_eq!((r.len(), j.len()), (k as usize, k as usize));
        assert_eq!((f.len(), ferr.len()), (U as usize, U as usize));
        // Independent exact equations for each device:
        // KCL=I=3. Initial C F=V-1; Initial L F=I-1.
        // BE derivative=(4-2)/h=4 for C, (3-1)/h=4 for L.
        // BDF2 derivative=[3(new-prev)-(prev-older)]/(2h)=5.
        // C F=I-2*derivative, L F=V-(1/2)*derivative.
        // Thus all residuals and Jacobian entries are exactly dyadic.
        for i in 0..N as usize {
            let b = U as usize - 1 - i;
            let c = i % 2 == 0;
            assert_eq!(f[i], 3.);
            assert_eq!(
                f[b],
                match (initial, bdf, c) {
                    (true, _, true) => 3.,
                    (true, _, false) => 2.,
                    (false, false, true) => -5.,
                    (false, false, false) => 2.,
                    (false, true, true) => -7.,
                    (false, true, false) => 1.5,
                }
            );
            assert_eq!(ferr[i], 0.);
            assert_eq!(ferr[b], 0.);
            assert_eq!(ev.row_unit(i as u64), Some(Unit::Ampere));
            assert_eq!(
                ev.row_unit(b as u64),
                Some(if c == initial {
                    Unit::Volt
                } else {
                    Unit::Ampere
                })
            );
            let node = p[i] as usize..p[i + 1] as usize;
            let branch = p[b] as usize..p[b + 1] as usize;
            if initial && !c {
                assert!(node.is_empty());
            } else {
                assert_eq!(&r[node.clone()], &[b as u64]);
                assert_eq!(
                    &j[node],
                    &[if c && !initial {
                        if bdf { -6. } else { -4. }
                    } else {
                        1.
                    }]
                );
            }
            if initial && c {
                assert_eq!(&r[branch.clone()], &[i as u64]);
                assert_eq!(&j[branch], &[1.]);
            } else {
                assert_eq!(&r[branch.clone()], &[i as u64, b as u64]);
                assert_eq!(
                    &j[branch],
                    &[
                        1.,
                        if c || initial {
                            1.
                        } else if bdf {
                            -1.5
                        } else {
                            -1.
                        }
                    ]
                );
            }
        }
        assert_eq!(ev.row_unit(U), None);
        // Actual stamp-work pricing separate from coefficient work.
        // (Init+check+publish)=11U+12S+[compact]*(U+1),
        // S=3N; max structural col length 2 => 288+192/device.
        let expected_work = u128::from(if initial { 540 * N + 1 } else { 538 * N });
        assert_eq!(er.work.authorized, expected_work);
        let post = ctx.snapshot().unwrap();
        assert_eq!(
            post.work_spent - pre_mode.work_spent,
            er.work.prepaid + coefficient.unwrap_or(0)
        );
        let output_bytes = ev.residual().capacity_bytes()
            + ev.residual_sum_error().capacity_bytes()
            + ev.jacobian_values().capacity_bytes()
            + if initial {
                ev.col_ptr().capacity_bytes() + ev.row_idx().capacity_bytes()
            } else {
                0
            };
        let output_owners = if initial { 5 } else { 3 };
        assert_eq!(post.committed_bytes, base.committed_bytes + output_bytes);
        assert_eq!(post.live_owners, base.live_owners + output_owners);
        assert_eq!(post.live_pin_slots, base.live_pin_slots + output_owners);
        assert_eq!(post.pending_bytes, 0);
        assert_eq!(post.live_reservations, 0);
        assert_eq!(post.payload_spent, PAYLOAD);
        assert!(post.peak_resident_bytes <= B && post.work_spent <= W);
        println!(
            "N1a storage 100k nodes, 200k unknowns mode={method:?} S={} K={} eval_authorized={} eval_prepaid={} coefficient={coefficient:?} tracked_peak={} payload={}",
            d.structural_nnz,
            d.numeric_nnz,
            er.work.authorized,
            er.work.prepaid,
            post.peak_resident_bytes,
            post.payload_spent
        );
        drop(ev);
        let released = ctx.snapshot().unwrap();
        assert_eq!(released.committed_bytes, base.committed_bytes);
        assert_eq!(released.live_owners, base.live_owners);
        assert_eq!(released.live_pin_slots, base.live_pin_slots);
    }
    drop(structure);
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        before.committed_bytes
    );
    drop(x);
    drop(previous);
    drop(older);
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
