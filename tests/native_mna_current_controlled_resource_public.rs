//! N2d8 independent public resource contract: forward branch reference and
//! same-output overlap of CCCS with the independent sensed V-source branch.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
const WORK: u128 = 1_000_000;
fn limits(workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 2 << 20,
        work_credits: WORK,
        payload_bytes: 1 << 20,
        disk_bytes: 0,
        workers,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 64,
        reservations: 32,
        pins: 64,
        metadata_bytes: 1_000_000,
    }
}
fn live(c: &ResourceContextV1) -> (u64, u64, u32, u32, u32) {
    let s = c.snapshot().unwrap();
    (
        s.committed_bytes,
        s.pending_bytes,
        s.live_owners,
        s.live_pin_slots,
        s.live_reservations,
    )
}
fn records() -> [u64; 25] {
    [
        8, 1, 2, 1, X, 9, 0, 2, 1, X, 1, 1, 2, X, X, 0, 0, 2, X, X, 0, 1, 2, X, X,
    ]
}
fn old_records() -> [u64; 25] {
    [
        2, 1, 2, X, X, 1, 0, 2, X, X, 1, 1, 2, X, X, 0, 0, 2, X, X, 0, 1, 2, X, X,
    ]
}
fn take_err<T, E>(r: Result<T, E>) -> E {
    match r {
        Ok(_) => panic!("expected typed refusal"),
        Err(e) => e,
    }
}
#[test]
fn current_controlled_forward_shared_geometry_and_exact_old_tariff() {
    for controlled in [false, true] {
        let c = create_resource_context_v1(ResourceRequestV1::ExplicitV1(limits(1)), slots(), &NO)
            .unwrap();
        let j = c.open_job(limits(1), &NO).unwrap();
        {
            let r = j
                .import_u64(&if controlled { records() } else { old_records() }, &NO)
                .unwrap()
                .0;
            let p = j
                .import_f64(
                    &if controlled {
                        [1., -2., 1., 1., 1.]
                    } else {
                        [-0.5, 1., 1., 1., 1.]
                    },
                    &NO,
                )
                .unwrap()
                .0;
            let base = live(&c);
            let before = c.snapshot().unwrap();
            let src = j.bind_native_mna_source_v1(2, &r, &p, &NO).unwrap();
            let sr = src.receipt();
            assert_eq!(
                (
                    sr.descriptor.nodes,
                    sr.descriptor.devices,
                    sr.descriptor.unknowns,
                    sr.descriptor.voltage_sources,
                    sr.descriptor.branch_unknowns,
                    sr.descriptor.storage_devices
                ),
                (2, 5, 4, 2, 2, 0)
            );
            assert_eq!(sr.descriptor.source_owner_ids, [r.owner_id(), p.owner_id()]);
            let sw = if controlled { 112 } else { 80 };
            assert_eq!(
                (
                    sr.work.prepaid,
                    sr.work.authorized,
                    sr.work.actions,
                    sr.work.unused
                ),
                (sw, sw, if controlled { 7 } else { 5 }, 0)
            );
            assert_eq!(
                sr.distinct_input_bytes,
                u128::from(r.capacity_bytes() + p.capacity_bytes())
            );
            assert_eq!(c.snapshot().unwrap().work_spent - before.work_spent, sw);
            assert_eq!(
                c.snapshot().unwrap().accepted_allocations,
                before.accepted_allocations
            );
            assert_eq!(live(&c), base);
            let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
            let s = a.receipt();
            let (terms, nnz, work, actions) = if controlled {
                (8, 7, 377, 63)
            } else {
                (6, 6, 317, 47)
            };
            assert_eq!((s.terms, s.structural_nnz, s.max_col_len), (terms, nnz, 2));
            assert_eq!((s.work.authorized, s.work.actions), (work, actions));
            assert_eq!(s.lengths, [terms, 5, nnz, 2]);
            assert_eq!(
                s.requested_bytes,
                [u128::from(terms) * 16, 40, u128::from(nnz) * 8, 16]
            );
            assert_eq!(
                s.owner_ids,
                [a.col_ptr().owner_id(), a.row_idx().owner_id()]
            );
            assert_eq!(
                s.branch_kind_owner_id,
                Some(a.branch_kinds().unwrap().owner_id())
            );
            assert_eq!(
                a.branch_kinds().unwrap().as_slice(),
                if controlled { &[9, 1] } else { &[1, 1] }
            );
            assert_eq!(a.source_records().owner_id(), r.owner_id());
            assert_eq!(a.source_parameters().owner_id(), p.owner_id());
            if controlled {
                assert_eq!(a.col_ptr().as_slice(), &[0, 2, 4, 5, 7]);
                assert_eq!(a.row_idx().as_slice(), &[0, 2, 1, 3, 0, 1, 2]);
            } else {
                assert_eq!(a.col_ptr().as_slice(), &[0, 2, 4, 5, 6]);
                assert_eq!(a.row_idx().as_slice(), &[0, 2, 1, 3, 0, 1]);
            }
            assert_eq!(live(&c).2, base.2 + 3);
            let after_structure = live(&c);
            let x = j.import_f64(&[1., 1., -1., -0.5], &NO).unwrap().0;
            let baseline = live(&c);
            for mode in [
                NativeMnaEvaluationModeV1::Static,
                NativeMnaEvaluationModeV1::Initial,
                NativeMnaEvaluationModeV1::BackwardEuler {
                    h: 1.,
                    previous: &x,
                },
                NativeMnaEvaluationModeV1::Bdf2 {
                    h: 1.,
                    previous_h: 1.,
                    previous: &x,
                    older: &x,
                },
            ] {
                let e = j.evaluate_native_mna_mode_v1(&a, &x, mode, &NO).unwrap();
                let er = e.receipt();
                let (ew, ea) = if controlled { (1696, 31) } else { (1556, 27) };
                assert_eq!((er.work.authorized, er.work.actions), (ew, ea));
                assert_eq!(er.descriptor.structure_owner_ids, s.owner_ids);
                assert_eq!(er.descriptor.branch_kind_owner_id, s.branch_kind_owner_id);
                assert_eq!(er.descriptor.x_owner_id, x.owner_id());
                assert_eq!(
                    er.descriptor.output_owner_ids,
                    [
                        e.residual().owner_id(),
                        e.residual_sum_error().owner_id(),
                        e.jacobian_values().owner_id()
                    ]
                );
                assert_eq!(er.descriptor.numeric_coordinate_owner_ids, s.owner_ids);
                assert_eq!(
                    er.descriptor.coordinate_storage,
                    NativeMnaCoordinateStorageV1::BorrowedStructure
                );
                assert_eq!(e.residual().as_slice(), &[0., 0., 0., 0.]);
                assert!(
                    e.residual_sum_error()
                        .as_slice()
                        .iter()
                        .all(|x| x.is_finite() && *x >= 0.)
                );
                if controlled {
                    assert_eq!(
                        e.jacobian_values().as_slice(),
                        &[1., 1., 1., 1., 1., 2., 2.]
                    );
                } else {
                    assert_eq!(e.jacobian_values().as_slice(), &[1.; 6]);
                }
                for r in 0..4 {
                    assert_eq!(
                        e.row_unit(r),
                        Some(if r < 2 {
                            NativeMnaResidualUnitV1::Ampere
                        } else {
                            NativeMnaResidualUnitV1::Volt
                        })
                    );
                }
                assert_eq!(e.row_unit(4), None);
                assert_eq!(live(&c).2, baseline.2 + 3);
                drop(e);
                assert_eq!(live(&c), baseline);
            }
            drop(x);
            assert_eq!(live(&c), after_structure);
            drop(a);
            assert_eq!(live(&c), base);
        }
        assert_eq!(live(&c), (0, 0, 0, 0, 0));
    }
}
#[test]
fn current_controlled_physical_exact_budget_one_short() {
    for (controlled, short) in [(false, 0u128), (true, 0), (true, 1)] {
        let c = create_resource_context_v1(ResourceRequestV1::ExplicitV1(limits(2)), slots(), &NO)
            .unwrap();
        let j = c.open_job(limits(1), &NO).unwrap();
        let other = c.open_job(limits(1), &NO).unwrap();
        {
            let r = j
                .import_u64(&if controlled { records() } else { old_records() }, &NO)
                .unwrap()
                .0;
            let p = j
                .import_f64(
                    &if controlled {
                        [1., -2., 1., 1., 1.]
                    } else {
                        [-0.5, 1., 1., 1., 1.]
                    },
                    &NO,
                )
                .unwrap()
                .0;
            let src = j.bind_native_mna_source_v1(2, &r, &p, &NO).unwrap();
            let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
            let x = j.import_f64(&[1., 1., -1., -0.5], &NO).unwrap().0;
            let e = j
                .evaluate_native_mna_mode_v1(&a, &x, NativeMnaEvaluationModeV1::Initial, &NO)
                .unwrap();
            let total = 1367 + if controlled { 96 } else { 0 };
            other
                .debit_work(WORK - c.snapshot().unwrap().work_spent - total + short, &NO)
                .unwrap();
            let base = live(&c);
            let before = c.snapshot().unwrap();
            let jb = j.snapshot().unwrap();
            let paid = match j.audit_native_mna_physical_v1(&e, &NO) {
                Ok(r) => {
                    assert_eq!(short, 0);
                    assert_eq!(
                        (
                            r.work.prepaid,
                            r.work.authorized,
                            r.work.actions,
                            r.work.barriers
                        ),
                        (total, total, if controlled { 17 } else { 15 }, 1)
                    );
                    assert_eq!(r.requested_bytes, [64, 16]);
                    assert_eq!(r.actual_capacity_bytes, [64, 16]);
                    assert_eq!(
                        (
                            r.physical.source_delivered_w,
                            r.physical.resistor_absorbed_w,
                            r.physical.power_balance_w,
                            r.physical.max_kcl_a,
                            r.physical.max_voltage_source_relative
                        ),
                        (2., 2., 0., 0., 0.)
                    );
                    r.work.prepaid
                }
                Err(e) => {
                    assert_eq!(short, 1);
                    assert_eq!(e.stage, NativeMnaPhysicalAuditStageV1::AuditAdmit);
                    assert!(
                        matches!(e.cause,NativeMnaPhysicalAuditCauseV1::Native{error,..} if error.code==ResourceLedgerCodeV1::WorkLimit)
                    );
                    assert_eq!(e.work.authorized, 80);
                    assert_eq!(e.actual_capacity_bytes, [None, None]);
                    assert_eq!(e.requested_bytes, [64, 16]);
                    e.work.prepaid
                }
            };
            let after = c.snapshot().unwrap();
            assert_eq!(after.work_spent - before.work_spent, paid);
            assert_eq!(j.snapshot().unwrap().work_spent - jb.work_spent, paid);
            assert_eq!(
                after.allocator_attempts - before.allocator_attempts,
                if short == 0 { 2 } else { 0 }
            );
            assert_eq!(live(&c), base);
        }
        assert_eq!(live(&c), (0, 0, 0, 0, 0));
    }
}
#[test]
fn current_controlled_catalog_validation_source_one_short_and_no_gain_drive() {
    for short in [false, true] {
        let c = create_resource_context_v1(ResourceRequestV1::ExplicitV1(limits(2)), slots(), &NO)
            .unwrap();
        let j = c.open_job(limits(1), &NO).unwrap();
        let other = c.open_job(limits(1), &NO).unwrap();
        {
            let raw = records();
            let r = j.import_u64(&raw, &NO).unwrap().0;
            let p = j.import_f64(&[1., -2., 1., 1., 1.], &NO).unwrap().0;
            if short {
                other
                    .debit_work(WORK - c.snapshot().unwrap().work_spent - 111, &NO)
                    .unwrap();
                let base = live(&c);
                let before = c.snapshot().unwrap();
                let jb = j.snapshot().unwrap();
                let e = take_err(j.bind_native_mna_source_v1(2, &r, &p, &NO));
                assert!(
                    matches!(e,NativeMnaErrorV1::Ledger{phase:NativeMnaPhaseV1::SourceBind,stage:NativeMnaStageV1::Validate,index:Some(4),error,work} if error.code==ResourceLedgerCodeV1::WorkLimit&&work.prepaid==111&&work.authorized==96&&work.actions==6)
                );
                let after = c.snapshot().unwrap();
                assert_eq!(live(&c), base);
                assert_eq!(after.work_spent - before.work_spent, 111);
                assert_eq!(j.snapshot().unwrap().work_spent - jb.work_spent, 111);
                assert_eq!(after.allocator_attempts, before.allocator_attempts);
            } else {
                for (slot, bad, field, need, cap) in [
                    (3, 2, 3, Some(3), Some(2)),
                    (3, X, 3, Some(u128::from(X) + 1), Some(2)),
                    (4, 0, 4, None, None),
                ] {
                    let mut badraw = raw;
                    badraw[slot] = bad;
                    let r = j.import_u64(&badraw, &NO).unwrap().0;
                    let base = live(&c);
                    let before = c.snapshot().unwrap();
                    let e = take_err(j.bind_native_mna_source_v1(2, &r, &p, &NO));
                    assert!(
                        matches!(e,NativeMnaErrorV1::Input{phase:NativeMnaPhaseV1::SourceBind,stage:NativeMnaStageV1::Validate,operand:NativeMnaOperandV1::Record,code:NativeMnaInputCodeV1::Sense,index:Some(0),field:Some(actual),raw_word:Some(word),need:n,cap:c,..} if actual==field&&word==bad&&n==need&&c==cap)
                    );
                    assert_eq!(live(&c), base);
                    assert_eq!(
                        c.snapshot().unwrap().allocator_attempts,
                        before.allocator_attempts
                    );
                }
                let only = j.import_u64(&[8, 0, 1, 0, X], &NO).unwrap().0;
                let gain = j.import_f64(&[1.], &NO).unwrap().0;
                let e = take_err(j.bind_native_mna_source_v1(1, &only, &gain, &NO));
                assert!(matches!(
                    e,
                    NativeMnaErrorV1::Input {
                        operand: NativeMnaOperandV1::Record,
                        code: NativeMnaInputCodeV1::Sense,
                        index: Some(0),
                        field: Some(3),
                        raw_word: Some(0),
                        need: Some(1),
                        cap: Some(0),
                        ..
                    }
                ));
                let giant = j.import_u64(&[9, 0, 1, 0, X], &NO).unwrap().0;
                for nodes in [u64::MAX, u64::MAX - 1] {
                    let base = live(&c);
                    let before = c.snapshot().unwrap();
                    let e = take_err(j.bind_native_mna_source_v1(nodes, &giant, &gain, &NO));
                    assert!(matches!(
                        e,
                        NativeMnaErrorV1::Input {
                            code: NativeMnaInputCodeV1::Representation,
                            ..
                        }
                    ));
                    assert_eq!(live(&c), base);
                    assert_eq!(
                        c.snapshot().unwrap().allocator_attempts,
                        before.allocator_attempts
                    );
                }
                let src = j.bind_native_mna_source_v1(2, &r, &p, &NO).unwrap();
                let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
                let knots = j.import_f64(&[0., 1.], &NO).unwrap().0;
                let vals = j.import_f64(&[1., 2.], &NO).unwrap().0;
                for (ordinal, tag) in [(0, 8), (1, 9)] {
                    let ord = j.import_u64(&[ordinal], &NO).unwrap().0;
                    let base = live(&c);
                    let before = c.snapshot().unwrap();
                    let e =
                        take_err(j.bind_native_mna_drive_program_v1(&a, &ord, &knots, &vals, &NO));
                    assert_eq!(e.stage, NativeMnaDriveStageV1::Ordinals);
                    assert_eq!(
                        e.cause,
                        NativeMnaDriveCauseV1::Input {
                            operand: NativeMnaDriveOperandV1::Ordinals,
                            code: NativeMnaDriveCodeV1::UnsupportedDevice,
                            index: Some(0),
                            raw_word: Some(tag)
                        }
                    );
                    assert_eq!(e.completed.metadata_work.unwrap().authorized, 64);
                    assert_eq!(e.active_work.unwrap().authorized, 16);
                    assert_eq!(live(&c), base);
                    assert_eq!(
                        c.snapshot().unwrap().allocator_attempts,
                        before.allocator_attempts
                    );
                }
                // KCL is balanced but CCVS voltage law is deliberately false.
                let x = j.import_f64(&[2., 1., -2., -0.5], &NO).unwrap().0;
                let e = j
                    .evaluate_native_mna_mode_v1(&a, &x, NativeMnaEvaluationModeV1::Initial, &NO)
                    .unwrap();
                assert_eq!(e.residual().as_slice(), &[0., 0., 1., 0.]);
                let base = live(&c);
                let before = c.snapshot().unwrap();
                let error = j.audit_native_mna_physical_v1(&e, &NO).unwrap_err();
                assert_eq!(
                    (error.stage, error.index),
                    (NativeMnaPhysicalAuditStageV1::Device, Some(1))
                );
                assert!(matches!(
                    error.cause,
                    NativeMnaPhysicalAuditCauseV1::VoltageSourceLaw { .. }
                ));
                assert_eq!(error.work.authorized, 692);
                assert_eq!(live(&c), base);
                assert_eq!(
                    c.snapshot().unwrap().allocator_attempts - before.allocator_attempts,
                    2
                );
            }
        }
        assert_eq!(live(&c), (0, 0, 0, 0, 0));
    }
}
#[test]
#[ignore = "real 100k current-branch references; run in explicit scale gate"]
fn current_controlled_100k_source_bound_forward_last_ordinal_no_copy() {
    const N: u64 = 100_000;
    let l = ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 100_000_000,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let c = create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let j = c.open_job(l, &NO).unwrap();
    {
        let raw: Vec<u64> = (0..N).flat_map(|i| [9, i, N, N - 1, X]).collect();
        let r = j.import_u64(&raw, &NO).unwrap().0;
        let p = j.import_f64(&vec![1.; N as usize], &NO).unwrap().0;
        let base = live(&c);
        let before = c.snapshot().unwrap();
        let src = j.bind_native_mna_source_v1(N, &r, &p, &NO).unwrap();
        let sr = src.receipt();
        assert_eq!(
            (
                sr.descriptor.nodes,
                sr.descriptor.devices,
                sr.descriptor.unknowns,
                sr.descriptor.branch_unknowns,
                sr.descriptor.voltage_sources
            ),
            (N, N, 2 * N, N, N)
        );
        assert_eq!(
            (sr.work.prepaid, sr.work.authorized, sr.work.actions),
            (32 * u128::from(N), 32 * u128::from(N), 2 * u128::from(N))
        );
        assert_eq!(sr.descriptor.source_owner_ids, [r.owner_id(), p.owner_id()]);
        assert_eq!(live(&c), base);
        assert_eq!(
            c.snapshot().unwrap().allocator_attempts,
            before.allocator_attempts
        );
        assert_eq!(
            c.snapshot().unwrap().work_spent - before.work_spent,
            32 * u128::from(N)
        );
    }
    assert_eq!(live(&c), (0, 0, 0, 0, 0));
}
