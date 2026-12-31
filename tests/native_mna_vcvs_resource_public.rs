//! N2d7 public resource contract, preregistered from the parent and central
//! component plan. A negative-gain feedback VCVS has output/sense overlap.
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
fn negative() -> [u64; 15] {
    [7, 0, 2, 0, 1, 1, 1, 2, X, X, 0, 0, 2, X, X]
}
fn source_err<T>(r: Result<T, NativeMnaErrorV1>) -> NativeMnaErrorV1 {
    match r {
        Ok(_) => panic!("expected typed source refusal"),
        Err(e) => e,
    }
}
#[test]
fn vcvs_public_actual_structure_eval_ownership_and_old_tariff() {
    for (tag, gain) in [(1, 1.), (7, -1.), (7, -0.)] {
        let c = create_resource_context_v1(ResourceRequestV1::ExplicitV1(limits(1)), slots(), &NO)
            .unwrap();
        let j = c.open_job(limits(1), &NO).unwrap();
        {
            let mut rec = negative();
            if tag == 1 {
                rec[..5].copy_from_slice(&[1, 0, 2, X, X]);
            }
            let r = j.import_u64(&rec, &NO).unwrap().0;
            let p = j.import_f64(&[gain, 2., 1.], &NO).unwrap().0;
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
                (2, 3, 4, 2, 2, 0)
            );
            assert_eq!(sr.descriptor.source_owner_ids, [r.owner_id(), p.owner_id()]);
            assert_eq!(sr.work.authorized, 48);
            assert_eq!(sr.work.actions, 3);
            assert_eq!(
                sr.distinct_input_bytes,
                u128::from(r.capacity_bytes() + p.capacity_bytes())
            );
            assert_eq!(
                c.snapshot().unwrap().accepted_allocations,
                before.accepted_allocations
            );
            assert_eq!(live(&c), base);
            let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
            let s = a.receipt();
            let (terms, nnz, work, actions) = if tag == 7 {
                (7, 6, 233, 49)
            } else {
                (5, 5, 198, 36)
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
            assert_eq!(a.branch_kinds().unwrap().as_slice(), &[tag, 1]);
            assert_eq!(a.source_records().owner_id(), r.owner_id());
            assert_eq!(a.source_parameters().owner_id(), p.owner_id());
            assert_eq!(
                a.source_parameters().as_slice()[0].to_bits(),
                gain.to_bits()
            );
            if tag == 7 {
                assert_eq!(a.col_ptr().as_slice(), &[0, 2, 4, 5, 6]);
                assert_eq!(a.row_idx().as_slice(), &[0, 2, 2, 3, 0, 1]);
            } else {
                assert_eq!(a.col_ptr().as_slice(), &[0, 2, 3, 4, 5]);
                assert_eq!(a.row_idx().as_slice(), &[0, 2, 3, 0, 1]);
            }
            assert_eq!(c.snapshot().unwrap().live_owners, base.2 + 3);
            let after_structure = live(&c);
            let voltage = if gain == 0. { 0. } else { 1. };
            let x = j.import_f64(&[voltage, 2., -voltage, 0.], &NO).unwrap().0;
            let base_eval = live(&c);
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
                let compact = tag == 7 && gain == 0.;
                let (ew, ea) = if tag == 1 {
                    (968, 23)
                } else if compact {
                    (1049, 31)
                } else {
                    (1044, 26)
                };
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
                assert_eq!(
                    er.descriptor.numeric_coordinate_owner_ids,
                    [e.col_ptr().owner_id(), e.row_idx().owner_id()]
                );
                assert_eq!(
                    er.descriptor.coordinate_storage,
                    if compact {
                        NativeMnaCoordinateStorageV1::Compacted
                    } else {
                        NativeMnaCoordinateStorageV1::BorrowedStructure
                    }
                );
                assert_eq!(e.residual().as_slice(), &[0., 0., 0., 0.]);
                assert!(
                    e.residual_sum_error()
                        .as_slice()
                        .iter()
                        .all(|x| x.is_finite() && *x >= 0.)
                );
                if tag == 7 && !compact {
                    assert_eq!(e.jacobian_values().as_slice(), &[1., 2., -1., 1., 1., 1.]);
                } else {
                    assert_eq!(e.jacobian_values().as_slice(), &[1., 1., 1., 1., 1.]);
                    assert_eq!(e.col_ptr().as_slice(), &[0, 2, 3, 4, 5]);
                    assert_eq!(e.row_idx().as_slice(), &[0, 2, 3, 0, 1]);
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
                assert_eq!(
                    c.snapshot().unwrap().live_owners,
                    base_eval.2 + if compact { 5 } else { 3 }
                );
                drop(e);
                assert_eq!(live(&c), base_eval);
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
fn vcvs_public_actual_physical_exact_budget_one_short() {
    for (tag, short) in [(1, 0u128), (7, 0), (7, 1)] {
        let c = create_resource_context_v1(ResourceRequestV1::ExplicitV1(limits(2)), slots(), &NO)
            .unwrap();
        let j = c.open_job(limits(1), &NO).unwrap();
        let other = c.open_job(limits(1), &NO).unwrap();
        {
            let mut rec = negative();
            if tag == 1 {
                rec[..5].copy_from_slice(&[1, 0, 2, X, X]);
            }
            let r = j.import_u64(&rec, &NO).unwrap().0;
            let p = j
                .import_f64(&[if tag == 7 { -1. } else { 1. }, 2., 1.], &NO)
                .unwrap()
                .0;
            let src = j.bind_native_mna_source_v1(2, &r, &p, &NO).unwrap();
            let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
            let x = j.import_f64(&[1., 2., -1., 0.], &NO).unwrap().0;
            let e = j
                .evaluate_native_mna_mode_v1(&a, &x, NativeMnaEvaluationModeV1::Initial, &NO)
                .unwrap();
            // Source 3*16, init/KCL 3*2, body 3*256, VCVS 64, balance1.
            let total = 823 + if tag == 7 { 64 } else { 0 };
            other
                .debit_work(WORK - c.snapshot().unwrap().work_spent - total + short, &NO)
                .unwrap();
            let before = c.snapshot().unwrap();
            let jbefore = j.snapshot().unwrap();
            let baseline = live(&c);
            let paid = match j.audit_native_mna_physical_v1(&e, &NO) {
                Ok(r) => {
                    assert_eq!(short, 0);
                    assert_eq!(
                        (
                            r.work.authorized,
                            r.work.prepaid,
                            r.work.actions,
                            r.work.barriers
                        ),
                        (total, total, if tag == 7 { 12 } else { 11 }, 1)
                    );
                    assert_eq!(r.requested_bytes, [64, 16]);
                    assert_eq!(r.actual_capacity_bytes, [64, 16]);
                    assert_eq!(r.physical.source_delivered_w, 1.);
                    assert_eq!(r.physical.resistor_absorbed_w, 1.);
                    assert_eq!(r.physical.power_balance_w, 0.);
                    assert_eq!(r.physical.max_kcl_a, 0.);
                    assert_eq!(r.physical.max_voltage_source_relative, 0.);
                    r.work.prepaid
                }
                Err(e) => {
                    assert_eq!(short, 1);
                    assert_eq!(e.stage, NativeMnaPhysicalAuditStageV1::AuditAdmit);
                    assert!(
                        matches!(e.cause,NativeMnaPhysicalAuditCauseV1::Native{error,..} if error.code==ResourceLedgerCodeV1::WorkLimit)
                    );
                    assert_eq!(e.work.authorized, 48);
                    assert_eq!(e.actual_capacity_bytes, [None, None]);
                    assert_eq!(e.requested_bytes, [64, 16]);
                    e.work.prepaid
                }
            };
            assert_eq!(live(&c), baseline);
            let after = c.snapshot().unwrap();
            assert_eq!(
                after.allocator_attempts - before.allocator_attempts,
                if short == 0 { 2 } else { 0 }
            );
            assert_eq!(after.work_spent - before.work_spent, paid);
            assert_eq!(j.snapshot().unwrap().work_spent - jbefore.work_spent, paid);
        }
        assert_eq!(live(&c), (0, 0, 0, 0, 0));
    }
}
#[test]
fn vcvs_public_invalid_overflow_and_gain_drive_do_not_publish() {
    let c =
        create_resource_context_v1(ResourceRequestV1::ExplicitV1(limits(1)), slots(), &NO).unwrap();
    let j = c.open_job(limits(1), &NO).unwrap();
    {
        let p = j.import_f64(&[-1.], &NO).unwrap().0;
        for (node, rec, code, field) in [
            (2, [7, 0, 2, 1, 1], NativeMnaInputCodeV1::Sense, Some(4)),
            (2, [7, 0, 2, 1, 3], NativeMnaInputCodeV1::Sense, Some(4)),
            (2, [7, 0, 0, 1, 2], NativeMnaInputCodeV1::Port, Some(2)),
            (
                u64::MAX,
                [7, 0, 1, 2, 3],
                NativeMnaInputCodeV1::Representation,
                None,
            ),
            (
                u64::MAX - 1,
                [7, 0, 1, 2, 3],
                NativeMnaInputCodeV1::Representation,
                None,
            ),
        ] {
            let r = j.import_u64(&rec, &NO).unwrap().0;
            let baseline = live(&c);
            let before = c.snapshot().unwrap();
            let err = source_err(j.bind_native_mna_source_v1(node, &r, &p, &NO));
            assert!(
                matches!(err,NativeMnaErrorV1::Input{code:actual,field:f,work,..} if actual==code&&f==field&&work.authorized==16)
            );
            assert_eq!(live(&c), baseline);
            assert_eq!(
                c.snapshot().unwrap().allocator_attempts,
                before.allocator_attempts
            );
        }
        let r = j.import_u64(&negative(), &NO).unwrap().0;
        let p = j.import_f64(&[-1., 2., 1.], &NO).unwrap().0;
        let a = j.bind_native_mna_source_v1(2, &r, &p, &NO).unwrap();
        let a = j.compile_native_mna_structure_v1(&a, &NO).unwrap();
        let ord = j.import_u64(&[0], &NO).unwrap().0;
        let knots = j.import_f64(&[0., 1.], &NO).unwrap().0;
        let values = j.import_f64(&[-1., -2.], &NO).unwrap().0;
        let baseline = live(&c);
        let before = c.snapshot().unwrap();
        let e = match j.bind_native_mna_drive_program_v1(&a, &ord, &knots, &values, &NO) {
            Err(e) => e,
            Ok(_) => panic!("gain drive not admitted"),
        };
        assert_eq!(e.stage, NativeMnaDriveStageV1::Ordinals);
        assert_eq!(
            e.cause,
            NativeMnaDriveCauseV1::Input {
                operand: NativeMnaDriveOperandV1::Ordinals,
                code: NativeMnaDriveCodeV1::UnsupportedDevice,
                index: Some(0),
                raw_word: Some(7)
            }
        );
        assert_eq!(e.completed.metadata_work.unwrap().authorized, 64);
        assert_eq!(e.active_work.unwrap().authorized, 16);
        assert_eq!(live(&c), baseline);
        assert_eq!(
            c.snapshot().unwrap().allocator_attempts,
            before.allocator_attempts
        );
        let cancel = AtomicBool::new(true);
        let err = source_err(j.compile_native_mna_structure_v1(
            &j.bind_native_mna_source_v1(2, &r, &p, &NO).unwrap(),
            &cancel,
        ));
        assert!(
            matches!(err,NativeMnaErrorV1::Ledger{stage:NativeMnaStageV1::Entry,error,work,..} if error.code==ResourceLedgerCodeV1::Cancelled&&work.authorized==0)
        );
        assert_eq!(live(&c), baseline);
    }
    assert_eq!(live(&c), (0, 0, 0, 0, 0));
}
