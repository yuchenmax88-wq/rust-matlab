//! Real adaptive writer post-commit cancellations at output work/data/payload/flush.
use super::*;
use std::{
    cell::Cell,
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
const LIMIT: u128 = 1_000_000_000;
fn limits(workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: LIMIT,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 128,
        reservations: 64,
        pins: 256,
        metadata_bytes: 2_000_000,
    }
}
fn policy(atol: f64) -> NativeMnaAdaptiveBeControllerPolicyV1 {
    NativeMnaAdaptiveBeControllerPolicyV1 {
        minimum_h: 0.125,
        initial_h: 1.,
        maximum_h: 1.,
        end_time: 1.,
        max_total_attempts: 8,
        max_consecutive_rejections: 4,
        gmres: GmresPolicyV1 {
            restart: 3,
            max_iterations: 12,
            relative_tolerance: 1e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-10,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        },
        nonlinear: NativeMnaNonlinearPolicyV1 {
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
        },
        tolerance: NativeMnaAdaptiveBeToleranceV1 {
            absolute_v: 0.125,
            absolute_a: atol,
            relative: 0.,
        },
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
#[test]
fn n3d_r_real_committed_micro_pair_cancel_at_output_authority() {
    use NativePhysicsAdaptiveObservationFrameV1 as F;
    for lane in 0..5 {
        let flag = Arc::new(AtomicBool::new(false));
        let c = flag.clone();
        let seen = Rc::new(Cell::new(false));
        let sh = seen.clone();
        let reads = Rc::new(Cell::new(0));
        let rh = reads.clone();
        let subsequent = Rc::new(Cell::new(0));
        let sub = subsequent.clone();
        let (ctx, mut permit) = create_native_physics_adaptive_observation_context_v1(
            ResourceRequestV1::ExplicitV1(limits(1)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        {
            let na = u64::MAX;
            let rec = j
                .import_u64(&[1, 0, 1, na, na, 0, 0, 1, na, na, 5, 0, 1, na, na], &NO)
                .unwrap()
                .0;
            let par = j.import_f64(&[99., 1., 1., 1.], &NO).unwrap().0;
            let src = j.bind_native_mna_source_v1(1, &rec, &par, &NO).unwrap();
            let shape = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
            let ord = j.import_u64(&[0], &NO).unwrap().0;
            let times = j.import_f64(&[0., 1., 2.], &NO).unwrap().0;
            let table = j.import_f64(&[1., 5., 9.], &NO).unwrap().0;
            let (program, _) = j
                .bind_native_mna_drive_program_v1(&shape, &ord, &times, &table, &NO)
                .unwrap();
            let guess = j.import_f64(&[1., -2., 1.], &NO).unwrap().0;
            let old = live(&ctx);
            let before = ctx.snapshot().unwrap();
            let target = F::Observations {
                ordinal: 1,
                start: 0,
                count: 3,
            };
            TEST_PROBE.with(|probe| {
                assert!(probe.borrow().is_none());
                *probe.borrow_mut() = Some(Box::new(move |point| {
                    let mut trigger = false;
                    match point {
                        TestPoint::NativePhysicsAdaptiveObservationAfterOutputWork {
                            frame,
                            work,
                            progress,
                        } if frame == target && lane == 0 => {
                            assert_eq!(work, 152);
                            assert_eq!((progress.accepted_prefix, progress.emitted_prefix), (3, 1));
                            trigger = true;
                        }
                        TestPoint::NativePhysicsAdaptiveObservationBeforeRead {
                            ordinal: 1,
                            index: 0,
                        } if lane == 1 => {
                            trigger = true;
                        }
                        TestPoint::NativePhysicsAdaptiveObservationRead {
                            ordinal: 1,
                            index,
                            ..
                        } => {
                            rh.set(rh.get() + 1);
                            if lane == 2 && index == 0 {
                                trigger = true;
                            }
                        }
                        TestPoint::NativePhysicsAdaptiveObservationBeforeOutputWrite {
                            frame,
                            progress,
                            ..
                        } if frame == target && lane == 3 => {
                            assert!(progress.response_bytes > progress.flushed_bytes);
                            trigger = true;
                        }
                        TestPoint::NativePhysicsAdaptiveObservationAfterOutputWrite {
                            frame,
                            progress,
                            ..
                        } if frame == target && lane == 4 => {
                            assert_eq!(progress.observations_emitted, 3);
                            assert_eq!(progress.response_bytes, progress.flushed_bytes);
                            trigger = true;
                        }
                        TestPoint::NativePhysicsAdaptiveObservationBeforeOutputWork { .. }
                            if c.load(Ordering::SeqCst) =>
                        {
                            sub.set(sub.get() + 1)
                        }
                        _ => {}
                    }
                    if trigger {
                        sh.set(true);
                        c.store(true, Ordering::SeqCst);
                    }
                }));
            });
            let mut writer = Vec::new();
            let e = run_native_physics_adaptive_observation_v1(
                &j,
                &mut permit,
                &shape,
                &program,
                &guess,
                0.,
                policy(0.5),
                NativePhysicsAdaptiveObservationOptionsV1 {
                    selection: NativePhysicsObservationSelectionV2::All,
                    response_bytes: u64::MAX,
                },
                &mut writer,
                &flag,
            )
            .unwrap_err();
            TEST_PROBE.with(|p| *p.borrow_mut() = None);
            assert!(seen.get());
            assert_eq!(subsequent.get(), 0);
            assert_eq!(reads.get(), [0, 0, 1, 3, 3][lane]);
            assert_eq!(e.frame, Some(target));
            assert!(
                matches!(e.cause,NativePhysicsAdaptiveObservationCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            let p = e.progress;
            assert_eq!(
                (
                    p.accepted_prefix,
                    p.emitted_prefix,
                    p.emitted_macros,
                    p.completed_rounds,
                    p.emitted_rounds
                ),
                (3, 1, 0, 2, 2)
            );
            assert_eq!(p.controller_counters.issued, 2);
            assert_eq!(p.controller_counters.accepted, 1);
            assert_eq!(p.active_ordinal, Some(1));
            assert!(p.state_begin_emitted);
            assert_eq!(p.observations_emitted, if lane == 4 { 3 } else { 0 });
            assert_eq!(p.flushed_bytes, writer.len() as u64);
            assert_eq!(
                ctx.snapshot().unwrap().payload_spent - before.payload_spent,
                p.response_bytes
            );
            assert_eq!(p.response_bytes > p.flushed_bytes, lane == 3);
            let r = e.last_round.unwrap();
            assert_eq!(r.counters, p.controller_counters);
            assert!(r.trial.unwrap().publication.is_some());
            assert_eq!(live(&ctx), old);
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
