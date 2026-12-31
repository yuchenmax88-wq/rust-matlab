//! Independent private test-only hooks, actual Event not a mock.
use super::*;
use std::sync::atomic::AtomicBool;
use std::{cell::Cell, rc::Rc, sync::atomic::Ordering};
static NO: AtomicBool = AtomicBool::new(false);
const W: u128 = 1_000_000;
fn limits(w: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 2 << 20,
        work_credits: w,
        payload_bytes: 1 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 96,
        pins: 128,
        reservations: 48,
        metadata_bytes: 1_000_000,
    }
}
fn policy() -> (GmresPolicyV1, NativeMnaNonlinearPolicyV1) {
    (
        GmresPolicyV1 {
            restart: 5,
            max_iterations: 5,
            relative_tolerance: 2e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-10,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        },
        NativeMnaNonlinearPolicyV1 {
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
        },
    )
}
fn live(c: &ResourceContextV1) -> (u64, u64, u32, u32, u32, u64) {
    let s = c.snapshot().unwrap();
    (
        s.committed_bytes,
        s.pending_bytes,
        s.live_owners,
        s.live_pin_slots,
        s.live_reservations,
        s.payload_spent,
    )
}
macro_rules! fixture {
    ($j:ident,$a:ident,$left:ident,$right:ident,$same:ident,$gi:ident,$gb:ident,$ge:ident,$interp:expr) => {
        let na = u64::MAX;
        let records = $j
            .import_u64(
                &[
                    1, 0, 2, na, na, 0, 1, 2, na, na, 4, 0, 1, na, na, 5, 0, 2, na, na, 2, 2, 1,
                    na, na,
                ],
                &NO,
            )
            .unwrap()
            .0;
        let params = $j
            .import_f64(&[11., 1., 1., 0., 1., 0., 13.], &NO)
            .unwrap()
            .0;
        let src = $j
            .bind_native_mna_source_v1(2, &records, &params, &NO)
            .unwrap();
        let $a = $j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ord = $j.import_u64(&[0, 4], &NO).unwrap().0;
        let times = $j.import_f64(&[0., 1., 2.], &NO).unwrap().0;
        let values = $j.import_f64(&[2., 0., 2., 0., 2., 0.], &NO).unwrap().0;
        let ($left, _) = $j
            .bind_native_mna_drive_program_v1(&$a, &ord, &times, &values, &NO)
            .unwrap();
        let copy = $j.import_f64(&[2., 0., 2., 0., 2., 0.], &NO).unwrap().0;
        let ($same, _) = $j
            .bind_native_mna_drive_program_v1(&$a, &ord, &times, &copy, &NO)
            .unwrap();
        let rt = $j
            .import_f64(
                if $interp {
                    &[0., 2.][..]
                } else {
                    &[0., 1., 2.][..]
                },
                &NO,
            )
            .unwrap()
            .0;
        let rv = $j
            .import_f64(
                if $interp {
                    &[2., 0., 4., 2.][..]
                } else {
                    &[3., 1., 3., 1., 3., 1.][..]
                },
                &NO,
            )
            .unwrap()
            .0;
        let ($right, _) = $j
            .bind_native_mna_drive_program_v1(&$a, &ord, &rt, &rv, &NO)
            .unwrap();
        let $gi = $j.import_f64(&[2., 2., -2., 2., 0.], &NO).unwrap().0;
        let $gb = $j.import_f64(&[2., 1., -3., 1., 2.], &NO).unwrap().0;
        let $ge = $j.import_f64(&[3., 2., -3., 1., 2.], &NO).unwrap().0;
    };
}
type ES = NativeMnaInitialAcceptanceStageV1;
#[test]
fn n4c1_r_actual_event_cancel_paid_boundaries() {
    for lane in 0..13 {
        let (c, mut permit) = create_native_mna_driven_event_context_v1(
            ResourceRequestV1::ExplicitV1(limits(W)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = c.open_job(limits(W), &NO).unwrap();
        let (gm, p) = policy();
        fixture!(j, a, left, right, _same, gi, gb, ge, true);
        let (initial, _) = j
            .accept_native_mna_driven_initial_v1(
                permit.driven_mut(),
                &a,
                &gi,
                &left,
                0.,
                gm,
                p,
                &NO,
            )
            .unwrap();
        let (previous, _) = j
            .accept_native_mna_driven_be_v1(
                permit.driven_mut(),
                &a,
                &gb,
                &left,
                &initial,
                1.,
                gm,
                p,
                &NO,
            )
            .unwrap();
        let d = previous.descriptor();
        let owner = previous.values().owner_id();
        let base = live(&c);
        let before = j.snapshot().unwrap().work_spent;
        let flag = Arc::new(AtomicBool::new(false));
        let f = flag.clone();
        let seen = Rc::new(Cell::new(false));
        let seen2 = seen.clone();
        let lookup_count = Rc::new(Cell::new(0usize));
        let look = lookup_count.clone();
        let observed_storage = Rc::new(Cell::new(0usize));
        if lane == 10 {
            let counted = observed_storage.clone();
            group_native::TEST_MNA_STORAGE_STAMP_PROBE.with(|q| {
                *q.borrow_mut() = Some(Box::new(move |_| counted.set(counted.get() + 1)));
            });
        }
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |point| {
                if matches!(
                    point,
                    TestPoint::MnaDriveBeforeAction {
                        stage: NativeMnaDriveStageV1::TimeValidation,
                        ..
                    }
                ) {
                    look.set(look.get() + 1);
                }
                if let TestPoint::MnaEvaluationStorageStampInputs {
                    method: NativeMnaEvaluationMethodV1::Event,
                    previous_owner_id,
                    older_owner_id,
                    ..
                } = point
                {
                    assert_eq!(previous_owner_id, Some(owner));
                    assert_eq!(older_owner_id, None);
                }
                let hit = match point {
                    TestPoint::MnaInitialAcceptanceBeforeAction {
                        stage: ES::ValidateTime,
                        cost: 64,
                    } if lane == 0 => true,
                    TestPoint::MnaInitialAcceptanceBeforeData {
                        stage: ES::ValidateTime,
                        cost: 64,
                    } if lane == 1 => true,
                    TestPoint::MnaDriveBeforeData {
                        stage: NativeMnaDriveStageV1::Lookup,
                        ..
                    } if lane == 2 => true,
                    TestPoint::MnaDrivePwlBeforeInterpolateData { .. } if lane == 3 => true,
                    TestPoint::MnaEvaluationStorageBeforeStamp {
                        method: NativeMnaEvaluationMethodV1::Event,
                        previous_owner_id,
                        ..
                    } if lane == 4 => {
                        assert_eq!(previous_owner_id, Some(owner));
                        true
                    }
                    TestPoint::MnaPhysicalBeforeData {
                        index: Some(2),
                        cost,
                        ..
                    } if lane == 5 && cost >= 320 => true,
                    TestPoint::MnaInitialAcceptanceBeforeRepin { .. } if lane == 6 => true,
                    TestPoint::MnaInitialAcceptanceBeforeAction {
                        stage: ES::Publish,
                        cost: 64,
                    } if lane == 7 => true,
                    TestPoint::MnaInitialAcceptanceBeforeFinalAdmission {
                        lineage_id: 3, ..
                    } if lane == 8 => true,
                    TestPoint::MnaInitialAcceptanceAfterSeal {
                        stage: ES::ValidateTime,
                        ..
                    } if lane == 9 => true,
                    TestPoint::MnaEvaluationStorageStampInputs {
                        method: NativeMnaEvaluationMethodV1::Event,
                        ..
                    } if lane == 10 => true,
                    TestPoint::MnaPhysicalBeforeData {
                        index: Some(0),
                        cost: 16,
                        ..
                    } if lane == 11 => true,
                    TestPoint::MnaDrivenAfterCursorData {
                        phase: NativeMnaDrivenCursorPhaseV1::Physical,
                        record: 2,
                        ..
                    } if lane == 12 => true,
                    _ => false,
                };
                if hit {
                    seen2.set(true);
                    f.store(true, Ordering::SeqCst);
                }
            }))
        });
        let result = j.accept_native_mna_driven_event_v1(
            &mut permit,
            &a,
            &ge,
            &left,
            &right,
            &previous,
            gm,
            p,
            &flag,
        );
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        if lane == 10 {
            group_native::TEST_MNA_STORAGE_STAMP_PROBE.with(|q| *q.borrow_mut() = None);
            assert_eq!(
                observed_storage.get(),
                0,
                "cancelled stamp reached actual history observer"
            );
        }
        if lane == 9 {
            let Err(NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                error:
                    NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                        error,
                        sample: None,
                    },
            }) = &result
            else {
                panic!("sealed ValidateTime cancellation escaped its typed stage")
            };
            assert_eq!(error.stage, ES::ValidateTime);
            assert!(
                matches!(&error.cause, NativeMnaInitialAcceptanceCauseV1::Ledger { error } if error.code == ResourceLedgerCodeV1::Cancelled)
            );
            assert_eq!(
                error.completed,
                NativeMnaInitialAcceptanceCompletedV1::default()
            );
            let w = error.active_work.expect("actual sealed time receipt");
            assert_eq!(
                (
                    w.prepaid,
                    w.authorized,
                    w.unused,
                    w.actions,
                    w.refills,
                    w.barriers
                ),
                (64, 64, 0, 1, 1, 1)
            );
        }
        assert!(seen.get(), "missing actual lane {lane}");
        assert!(result.is_err(), "cancelled lane {lane} published");
        assert_eq!(previous.descriptor(), d);
        assert_eq!(previous.as_slice(), &[2., 1., -3., 1., 2.]);
        assert_eq!(live(&c), base);
        assert_eq!(
            lookup_count.get(),
            usize::from(lane >= 2 && lane != 9),
            "duplicate/no real right sample"
        );
        let spent = j.snapshot().unwrap().work_spent - before;
        if lane == 0 {
            assert_eq!(spent, 0);
        }
        if lane == 1 || lane == 9 {
            assert_eq!(spent, 64);
        }
        let (retry, r) = j
            .accept_native_mna_driven_event_v1(
                &mut permit,
                &a,
                &ge,
                &left,
                &right,
                &previous,
                gm,
                p,
                &NO,
            )
            .unwrap();
        assert_eq!(retry.descriptor().state.lineage_id, 3);
        let e = r.acceptance.acceptance;
        assert_eq!(e.physical.work.authorized, 1727);
        assert_eq!(e.physical.physical.energy, None);
        assert_eq!(r.previous_program, left.descriptor());
        assert_eq!(r.acceptance.program, right.descriptor());
        eprintln!("N4c1 cancelled actual lane {lane}, spent {spent}, retry lineage 3");
    }
}

/// Real public undriven Event numerical path, fed a genuine preceding driven BE
/// token of the exact same compiled source, not a synthetic evaluation receipt.
/// Source authored V=11 and I=13; previous accepted V=2,I=0; current C voltage
/// drop remains 1, L current remains 2, algebraic currents change.
#[test]
fn n4c1_r_undriven_event_physical_before_actual_source_and_storage_data() {
    use NativeMnaPhysicalAuditStageV1 as PS;
    for (cut_stage, cut_index, cut_cost, authorized, actions, allocations) in [
        (PS::SourceCheck, 0, 16, 16, 1, 0),
        (PS::Device, 2, 320, 1044, 10, 2),
    ] {
        let (c, mut permit) = create_native_mna_driven_event_context_v1(
            ResourceRequestV1::ExplicitV1(limits(W)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = c.open_job(limits(W), &NO).unwrap();
        let (gm, p) = policy();
        fixture!(j, a, left, _right, _same, gi, gb, _ge, false);
        let (initial, _) = j
            .accept_native_mna_driven_initial_v1(
                permit.driven_mut(),
                &a,
                &gi,
                &left,
                0.,
                gm,
                p,
                &NO,
            )
            .unwrap();
        let (previous, _) = j
            .accept_native_mna_driven_be_v1(
                permit.driven_mut(),
                &a,
                &gb,
                &left,
                &initial,
                1.,
                gm,
                p,
                &NO,
            )
            .unwrap();
        let original = previous.descriptor();
        let x = j.import_f64(&[11., 10., 1., -3., 2.], &NO).unwrap().0;
        let ev = j
            .evaluate_native_mna_mode_v1(
                &a,
                &x,
                NativeMnaEvaluationModeV1::Event {
                    previous: previous.values(),
                },
                &NO,
            )
            .unwrap();
        assert_eq!(ev.residual().as_slice(), &[0.; 5]);
        let e = ev.receipt().descriptor;
        assert_eq!(e.mode, NativeMnaEvaluationMethodV1::Event);
        assert_eq!(
            e.history_owner_ids,
            [Some(previous.values().owner_id()), None]
        );
        let base = live(&c);
        let before_c = c.snapshot().unwrap();
        let before_j = j.snapshot().unwrap();
        let flag = Arc::new(AtomicBool::new(false));
        let f = flag.clone();
        let hit = Rc::new(Cell::new(false));
        let h = hit.clone();
        let physical_bind = Rc::new(Cell::new(0usize));
        let bound = physical_bind.clone();
        let history_ptr = previous.as_slice().as_ptr() as usize;
        TEST_MNA_PHYSICAL_BIND_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |o| {
                assert_eq!(*o.descriptor, e);
                assert_eq!(o.previous.unwrap(), &[2., 1., -3., 1., 2.]);
                assert_eq!(o.previous.unwrap().as_ptr() as usize, history_ptr);
                assert!(o.older.is_none());
                assert_eq!(o.x, &[11., 10., 1., -3., 2.]);
                bound.set(bound.get() + 1);
            }));
        });
        TEST_PROBE.with(|q| {
            *q.borrow_mut()=Some(Box::new(move|point| {
                if h.get() && matches!(point,
                    TestPoint::MnaPhysicalBeforeAction{..} |
                    TestPoint::MnaPhysicalAfterAction{..} |
                    TestPoint::MnaPhysicalBeforeData{..} |
                    TestPoint::MnaPhysicalBeforeNative{..} |
                    TestPoint::MnaPhysicalAfterNative{..} |
                    TestPoint::MnaPhysicalBeforeSeal |
                    TestPoint::MnaPhysicalAfterSeal{..}
                ) {
                    panic!("physical paid/read/allocate/seal continued after cancelled data hook: {point:?}");
                }
                if matches!(point,TestPoint::MnaPhysicalBeforeData {stage,index:Some(i),cost,..} if stage==cut_stage&&i==cut_index&&cost==cut_cost) {
                    h.set(true); f.store(true,Ordering::SeqCst);
                }
            }));
        });
        let error = j.audit_native_mna_physical_v1(&ev, &flag).unwrap_err();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        TEST_MNA_PHYSICAL_BIND_PROBE.with(|q| *q.borrow_mut() = None);
        assert!(hit.get());
        assert_eq!(physical_bind.get(), 1);
        assert_eq!((error.stage, error.index), (cut_stage, Some(cut_index)));
        assert!(
            matches!(error.cause,NativeMnaPhysicalAuditCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
        );
        // Unsealed pool pays one real 4096 grant then actions debit locally.
        let w = error.work;
        assert_eq!(
            (
                w.prepaid,
                w.authorized,
                w.unused,
                w.actions,
                w.refills,
                w.barriers
            ),
            (4096, authorized, 4096 - authorized as u64, actions, 1, 0)
        );
        if cut_stage == PS::SourceCheck {
            assert_eq!(error.lengths, [0, 0]);
            assert_eq!(error.actual_capacity_bytes, [None, None]);
        } else {
            assert_eq!(error.lengths, [2, 2]);
            assert_eq!(error.actual_capacity_bytes, [Some(64), Some(16)]);
        }
        let after = c.snapshot().unwrap();
        assert_eq!(after.work_spent - before_c.work_spent, 4096);
        assert_eq!(j.snapshot().unwrap().work_spent - before_j.work_spent, 4096);
        assert_eq!(
            (
                after.allocator_attempts - before_c.allocator_attempts,
                after.allocator_returns - before_c.allocator_returns
            ),
            (allocations, allocations)
        );
        assert_eq!(after.health, before_c.health);
        assert_eq!(live(&c), base);
        assert_eq!(previous.descriptor(), original);
        assert_eq!(previous.as_slice(), &[2., 1., -3., 1., 2.]);
        assert_eq!(ev.residual().as_slice(), &[0.; 5]);
        let receipt = j.audit_native_mna_physical_v1(&ev, &NO).unwrap();
        assert_eq!(receipt.descriptor, e);
        assert_eq!(receipt.work.authorized, 1687);
        assert_eq!(receipt.physical.energy, None);
        assert_eq!(
            (
                receipt.physical.capacitor_stored_j,
                receipt.physical.inductor_stored_j
            ),
            (0.5, 2.)
        );
        assert_eq!(live(&c), base);
    }
}
