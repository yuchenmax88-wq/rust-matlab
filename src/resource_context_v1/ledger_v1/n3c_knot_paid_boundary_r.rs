//! Direct authentic next-knot cancellation before actual read/after seal and controller no-plan proof.
use super::*;
use std::{
    cell::Cell,
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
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
#[test]
fn n3c_actual_next_knot_read_seal_cancel_prefix_no_owner() {
    use NativeMnaDriveStageV1 as S;
    for lane in 0..4 {
        let flag = Arc::new(AtomicBool::new(false));
        let no = AtomicBool::new(false);
        let l = ResourceLimitsV1 {
            resident_bytes: 128 << 20,
            work_credits: 1_000_000_000,
            payload_bytes: 32 << 20,
            disk_bytes: 0,
            workers: 1,
        };
        let (c, permit) = create_native_mna_drive_pwl_context_v1(
            ResourceRequestV1::ExplicitV1(l),
            LedgerSlotsV1 {
                jobs: 1,
                owners: 96,
                reservations: 48,
                pins: 128,
                metadata_bytes: 1_000_000,
            },
            &no,
        )
        .unwrap();
        let j = c.open_job(l, &no).unwrap();
        {
            let na = u64::MAX;
            let rec = j
                .import_u64(&[1, 0, 1, na, na, 0, 0, 1, na, na], &no)
                .unwrap()
                .0;
            let par = j.import_f64(&[99., 1.], &no).unwrap().0;
            let src = j.bind_native_mna_source_v1(1, &rec, &par, &no).unwrap();
            let shape = j.compile_native_mna_structure_v1(&src, &no).unwrap();
            let ord = j.import_u64(&[0], &no).unwrap().0;
            let times = j.import_f64(&[-2., -0., 0.5, 2., 4.], &no).unwrap().0;
            let table = j.import_f64(&[1., 1., 1., 1., 1.], &no).unwrap().0;
            let (program, _) = j
                .bind_native_mna_drive_program_v1(&shape, &ord, &times, &table, &no)
                .unwrap();
            let base = live(&c);
            let old = c.snapshot().unwrap();
            let f = flag.clone();
            let seen = Rc::new(Cell::new(false));
            let sh = seen.clone();
            let later = Rc::new(Cell::new(0));
            let lh = later.clone();
            TEST_PROBE.with(|probe| {
                assert!(probe.borrow().is_none());
                *probe.borrow_mut() = Some(Box::new(move |point| match point {
                    TestPoint::MnaDriveBeforeAction { .. } if f.load(Ordering::SeqCst) => {
                        lh.set(lh.get() + 1)
                    }
                    TestPoint::MnaDriveBeforeData {
                        stage: S::Lookup,
                        index: Some(2),
                        cost: 8,
                    } if lane == 0 => {
                        sh.set(true);
                        f.store(true, Ordering::SeqCst);
                    }
                    TestPoint::MnaDriveBeforeData {
                        stage: S::NextKnot,
                        index: Some(3),
                        cost: 8,
                    } if lane == 1 => {
                        sh.set(true);
                        f.store(true, Ordering::SeqCst);
                    }
                    TestPoint::MnaDriveBeforeData {
                        stage: S::NextKnot,
                        index: None,
                        cost: 8,
                    } if lane == 2 => {
                        sh.set(true);
                        f.store(true, Ordering::SeqCst);
                    }
                    TestPoint::MnaDriveAfterSeal {
                        stage: S::NextKnot,
                        work,
                    } if lane == 3 => {
                        assert_eq!(work.authorized, 24);
                        sh.set(true);
                        f.store(true, Ordering::SeqCst);
                    }
                    TestPoint::MnaDriveBeforeData {
                        stage: S::Row | S::Bracket,
                        ..
                    } => panic!("next-knot acquired numerical row"),
                    _ => {}
                }));
            });
            let e = j
                .next_native_mna_drive_knot_v1(&permit, &program, 0.5, &flag)
                .unwrap_err();
            TEST_PROBE.with(|probe| *probe.borrow_mut() = None);
            assert!(seen.get() && flag.load(Ordering::SeqCst));
            assert_eq!(later.get(), 0);
            let NativeMnaDrivePwlErrorV1::Drive(error) = e else {
                panic!("actual drive cancel")
            };
            assert_eq!(error.stage, if lane == 0 { S::Lookup } else { S::NextKnot });
            assert!(
                matches!(error.cause,NativeMnaDriveCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            assert_eq!(error.completed.time_validation.unwrap().authorized, 64);
            let work = error.active_work.unwrap();
            assert_eq!(
                work.authorized,
                if lane == 0 {
                    8
                } else if lane == 1 {
                    16
                } else {
                    24
                }
            );
            assert_eq!(work.prepaid, 40);
            assert_eq!(c.snapshot().unwrap().work_spent - old.work_spent, 104);
            assert_eq!(
                c.snapshot().unwrap().allocator_attempts,
                old.allocator_attempts
            );
            assert_eq!(live(&c), base);
            let next = j
                .next_native_mna_drive_knot_v1(&permit, &program, 0.5, &no)
                .unwrap();
            assert_eq!(next.next.unwrap().time_bits, 2f64.to_bits());
            assert_eq!(live(&c), base);
        }
        assert_eq!(live(&c), (0, 0, 0, 0, 0));
    }
}
#[test]
fn n3c_controller_cancel_knot_before_plan_grid_no_attempt() {
    use NativeMnaAdaptiveBeControllerStageV1 as CS;
    use NativeMnaDriveStageV1 as DS;
    let flag = Arc::new(AtomicBool::new(false));
    let no = AtomicBool::new(false);
    let l = ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 1_000_000_000,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let (c, mut permit) = create_native_mna_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 96,
            reservations: 48,
            pins: 128,
            metadata_bytes: 2_000_000,
        },
        &no,
    )
    .unwrap();
    let j = c.open_job(l, &no).unwrap();
    {
        let na = u64::MAX;
        let rec = j
            .import_u64(&[1, 0, 1, na, na, 0, 0, 1, na, na], &no)
            .unwrap()
            .0;
        let par = j.import_f64(&[99., 1.], &no).unwrap().0;
        let src = j.bind_native_mna_source_v1(1, &rec, &par, &no).unwrap();
        let shape = j.compile_native_mna_structure_v1(&src, &no).unwrap();
        let ord = j.import_u64(&[0], &no).unwrap().0;
        let times = j.import_f64(&[0., 0.5, 1.], &no).unwrap().0;
        let table = j.import_f64(&[1., 1., 1.], &no).unwrap().0;
        let (program, _) = j
            .bind_native_mna_drive_program_v1(&shape, &ord, &times, &table, &no)
            .unwrap();
        let guess = j.import_f64(&[1., -1.], &no).unwrap().0;
        let gm = GmresPolicyV1 {
            restart: 2,
            max_iterations: 8,
            relative_tolerance: 1e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-10,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        };
        let nonlinear = NativeMnaNonlinearPolicyV1 {
            direction_profile: NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement,
            tolerance: NativeMnaCorrectionToleranceV1 {
                absolute_a: 1e-14,
                absolute_v: 1e-14,
            },
            scales: NativeMnaMeritScaleV1 {
                scale_a: 1.,
                scale_v: 1.,
            },
            initial_damping: 1.,
            minimum_damping: 0.5,
            max_accepted_iterations: 8,
            max_backtracks_per_direction: 4,
        };
        let p = NativeMnaAdaptiveBeControllerPolicyV1 {
            minimum_h: 0.125,
            initial_h: 1.,
            maximum_h: 1.,
            end_time: 1.,
            max_total_attempts: 8,
            max_consecutive_rejections: 4,
            gmres: gm,
            nonlinear,
            tolerance: NativeMnaAdaptiveBeToleranceV1 {
                absolute_v: 1.,
                absolute_a: 1.,
                relative: 0.,
            },
        };
        let (initial, _) = j
            .accept_native_mna_driven_initial_v1(
                permit.adaptive_mut().driven_mut(),
                &shape,
                &guess,
                &program,
                0.,
                gm,
                nonlinear,
                &no,
            )
            .unwrap();
        let desc = initial.descriptor();
        let (mut cursor, _) = j
            .begin_native_mna_adaptive_be_controller_v1(
                &mut permit,
                &shape,
                &program,
                initial,
                p,
                &no,
            )
            .unwrap();
        let base = live(&c);
        let old = c.snapshot().unwrap();
        let f = flag.clone();
        let seen = Rc::new(Cell::new(false));
        let sh = seen.clone();
        TEST_PROBE.with(|probe| {
            assert!(probe.borrow().is_none());
            *probe.borrow_mut() = Some(Box::new(move |point| match point {
                TestPoint::MnaDriveBeforeData {
                    stage: DS::NextKnot,
                    index: None,
                    cost: 8,
                } => {
                    sh.set(true);
                    f.store(true, Ordering::SeqCst);
                }
                TestPoint::MnaAdaptiveBeControllerBeforeAction {
                    stage: CS::Plan | CS::Grid,
                    ..
                } => panic!("cancelled next-knot query entered Plan/Grid"),
                TestPoint::MnaDrivenBeAcceptanceAfterBind { .. } => {
                    panic!("cancelled next-knot query started lower trial")
                }
                _ => {}
            }));
        });
        let e = j
            .advance_native_mna_adaptive_be_controller_v1(
                &mut permit,
                &shape,
                &program,
                &mut cursor,
                &flag,
            )
            .unwrap_err();
        TEST_PROBE.with(|probe| *probe.borrow_mut() = None);
        assert!(seen.get());
        assert_eq!(e.stage, CS::Knot);
        assert!(
            matches!(e.cause,NativeMnaAdaptiveBeControllerCauseV1::Drive{error:NativeMnaDrivePwlErrorV1::Drive(error)} if error.stage==DS::NextKnot&&matches!(error.cause,NativeMnaDriveCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)&&error.active_work.unwrap().authorized==24)
        );
        assert!(
            e.active_work.is_none()
                && e.completed.knot.is_none()
                && e.completed.plan.is_none()
                && e.completed.candidates.iter().all(Option::is_none)
                && e.completed.trial.is_none()
        );
        assert_eq!(cursor.counters().issued, 0);
        assert_eq!(cursor.current().descriptor(), desc);
        assert!(cursor.older().is_none());
        assert_eq!(live(&c), base);
        assert_eq!(c.snapshot().unwrap().work_spent - old.work_spent, 96);
        let before = c.snapshot().unwrap();
        let terminal = j
            .advance_native_mna_adaptive_be_controller_v1(
                &mut permit,
                &shape,
                &program,
                &mut cursor,
                &no,
            )
            .unwrap();
        assert!(terminal.knot.is_none() && terminal.plan.is_none());
        assert_eq!(c.snapshot().unwrap(), before);
        drop(cursor);
    }
    assert_eq!(live(&c), (0, 0, 0, 0, 0));
}
