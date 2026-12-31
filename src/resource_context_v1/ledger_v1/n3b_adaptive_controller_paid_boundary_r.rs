//! Actual controller cancel boundaries and private accepted N3a cleanup.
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
fn n3b_paid_plan_grid_and_private_accepted_decision_cancellation() {
    use NativeMnaAdaptiveBeControllerCodeV1 as Code;
    use NativeMnaAdaptiveBeControllerStageV1 as S;
    use NativeMnaAdaptiveBeControllerStatusV1 as Status;
    let mut decision_before = None;
    for (stage, at) in [
        (S::Plan, 1),
        (S::Grid, 2),
        (S::Decision, 0),
        (S::Decision, 1),
        (S::Decision, 3),
    ] {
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
                owners: 128,
                reservations: 64,
                pins: 256,
                metadata_bytes: 2_000_000,
            },
            &no,
        )
        .unwrap();
        let j = c.open_job(l, &no).unwrap();
        {
            let na = u64::MAX;
            let rec = j
                .import_u64(&[1, 0, 1, na, na, 0, 0, 1, na, na, 5, 0, 1, na, na], &no)
                .unwrap()
                .0;
            let par = j.import_f64(&[99., 1., 1., 1.], &no).unwrap().0;
            let src = j.bind_native_mna_source_v1(1, &rec, &par, &no).unwrap();
            let shape = j.compile_native_mna_structure_v1(&src, &no).unwrap();
            let ord = j.import_u64(&[0], &no).unwrap().0;
            let times = j.import_f64(&[0., 1.], &no).unwrap().0;
            let table = j.import_f64(&[1., 5.], &no).unwrap().0;
            let (program, _) = j
                .bind_native_mna_drive_program_v1(&shape, &ord, &times, &table, &no)
                .unwrap();
            let guess = j.import_f64(&[1., -2., 1.], &no).unwrap().0;
            let gm = GmresPolicyV1 {
                restart: 3,
                max_iterations: 12,
                relative_tolerance: 1e-14,
                absolute_tolerance: 0.,
                orthogonality_tolerance: 1e-10,
                breakdown_tolerance: 1e-14,
                pivot_tolerance: 1e-14,
            };
            let nonlinear = NativeMnaNonlinearPolicyV1 {
                direction_profile:
                    NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement,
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
                    absolute_v: 0.125,
                    absolute_a: 2.,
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
            let calls = Rc::new(Cell::new(0u32));
            let seen = Rc::new(Cell::new(false));
            let later = Rc::new(Cell::new(0u32));
            let ch = calls.clone();
            let sh = seen.clone();
            let lh = later.clone();
            let f = flag.clone();
            let cost = if stage == S::Grid { 32 } else { 64 };
            TEST_PROBE.with(|p| {
                assert!(p.borrow().is_none());
                *p.borrow_mut() = Some(Box::new(move |point| match point {
                    TestPoint::MnaDrivenBeAcceptanceAfterBind {
                        guess_owner_id,
                        previous_owner_id,
                        ..
                    } => {
                        assert_eq!(guess_owner_id, previous_owner_id);
                        ch.set(ch.get() + 1);
                    }
                    TestPoint::MnaAdaptiveBeControllerBeforeAction {
                        stage: got,
                        cost: actual,
                        ..
                    } if got == stage && at == 0 => {
                        assert_eq!(actual, cost);
                        sh.set(true);
                        f.store(true, Ordering::SeqCst);
                    }
                    TestPoint::MnaAdaptiveBeControllerAfterAction {
                        stage: got,
                        cost: actual,
                        work,
                        ..
                    } if got == stage => {
                        assert_eq!(actual, cost);
                        assert_eq!(work.authorized, u128::from(cost));
                        if at == 1 {
                            sh.set(true);
                            f.store(true, Ordering::SeqCst);
                        }
                    }
                    TestPoint::MnaAdaptiveBeControllerBeforeData { stage: got, .. }
                        if got == stage =>
                    {
                        if f.load(Ordering::SeqCst) {
                            lh.set(lh.get() + 1);
                        }
                        if at == 2 {
                            sh.set(true);
                            f.store(true, Ordering::SeqCst);
                        }
                    }
                    TestPoint::MnaAdaptiveBeControllerAfterSeal {
                        stage: got, work, ..
                    } if got == stage && at == 3 => {
                        assert_eq!(work.authorized, u128::from(cost));
                        sh.set(true);
                        f.store(true, Ordering::SeqCst);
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
            TEST_PROBE.with(|p| *p.borrow_mut() = None);
            assert!(seen.get() && flag.load(Ordering::SeqCst));
            assert_eq!(later.get(), 0);
            assert_eq!(e.stage, stage);
            assert_eq!(
                e.completed.knot.unwrap().next.unwrap().time_bits,
                1f64.to_bits()
            );
            assert!(
                matches!(e.cause,NativeMnaAdaptiveBeControllerCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            assert_eq!(
                e.active_work.unwrap().authorized,
                if at == 0 { 0 } else { u128::from(cost) }
            );
            assert_eq!(cursor.current().descriptor(), desc);
            assert!(cursor.older().is_none());
            assert_eq!(live(&c), base);
            assert_eq!(cursor.next_h(), 1.);
            assert_eq!(e.completed.counters, cursor.counters());
            assert_eq!(e.completed.status, cursor.status());
            assert_eq!(
                (cursor.counters().accepted, cursor.counters().rejected),
                (0, 0)
            );
            if stage == S::Decision {
                assert_eq!(calls.get(), 3);
                assert_eq!(cursor.status(), Status::Stopped(Code::DecisionFailure));
                assert_eq!(
                    (cursor.counters().issued, cursor.counters().completed),
                    (1, 1)
                );
                let trial = e.completed.trial.unwrap();
                assert_eq!(trial.publication.unwrap().authorized, 64);
                assert!(trial.steps.iter().all(Option::is_some));
                assert!(e.completed.decision.is_none());
                let spent = c.snapshot().unwrap().work_spent - old.work_spent;
                if at == 0 {
                    decision_before = Some((spent, trial));
                } else {
                    let (want, ref prior) = decision_before.unwrap();
                    assert_eq!(spent, want + 64);
                    assert_eq!(&trial, prior);
                }
            } else {
                assert_eq!(calls.get(), 0);
                assert_eq!(cursor.status(), Status::Stopped(Code::ControllerFailure));
                assert_eq!(
                    (cursor.counters().issued, cursor.counters().completed),
                    (0, 0)
                );
                assert!(e.completed.trial.is_none());
            }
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
            assert!(terminal.knot.is_none() && terminal.plan.is_none() && terminal.trial.is_none());
            assert_eq!(c.snapshot().unwrap(), before);
            let (previous, older) = cursor.into_states();
            assert!(older.is_none());
            if stage == S::Decision {
                let (next, r) = j
                    .accept_native_mna_driven_be_v1(
                        permit.adaptive_mut().driven_mut(),
                        &shape,
                        previous.values(),
                        &program,
                        &previous,
                        1.,
                        gm,
                        nonlinear,
                        &no,
                    )
                    .unwrap();
                assert_eq!(r.acceptance.state.lineage_id, 5);
                drop(next);
            }
            drop(previous);
        }
        assert_eq!(live(&c), (0, 0, 0, 0, 0));
    }
}
