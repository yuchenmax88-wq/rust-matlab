//! Independent actual adaptive cancellation hooks, genuine lower guesses.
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
fn n3a_adaptive_paid_compare_publish_cancellation_and_actual_predictors() {
    use NativeMnaAdaptiveBeStageV1 as S;
    for (target_stage, at) in [
        (S::Compare, 0),
        (S::Compare, 1),
        (S::Compare, 2),
        (S::Compare, 3),
        (S::Publish, 0),
        (S::Publish, 3),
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
        let (c, mut permit) = create_native_mna_adaptive_be_context_v1(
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
            let records = j
                .import_u64(&[0, 0, 1, na, na, 4, 0, 1, na, na, 2, 1, 0, na, na], &no)
                .unwrap()
                .0;
            let params = j.import_f64(&[1., 1., 0., 99.], &no).unwrap().0;
            let source = j
                .bind_native_mna_source_v1(1, &records, &params, &no)
                .unwrap();
            let structure = j.compile_native_mna_structure_v1(&source, &no).unwrap();
            let ord = j.import_u64(&[2], &no).unwrap().0;
            let times = j.import_f64(&[0., 2.], &no).unwrap().0;
            let table = j.import_f64(&[0., 0.], &no).unwrap().0;
            let (program, _) = j
                .bind_native_mna_drive_program_v1(&structure, &ord, &times, &table, &no)
                .unwrap();
            let guess = j.import_f64(&[0., 0.], &no).unwrap().0;
            let gm = GmresPolicyV1 {
                restart: 2,
                max_iterations: 8,
                relative_tolerance: 1e-14,
                absolute_tolerance: 0.,
                orthogonality_tolerance: 1e-10,
                breakdown_tolerance: 1e-14,
                pivot_tolerance: 1e-14,
            };
            let policy = NativeMnaNonlinearPolicyV1 {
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
            let (previous, _) = j
                .accept_native_mna_driven_initial_v1(
                    permit.driven_mut(),
                    &structure,
                    &guess,
                    &program,
                    0.,
                    gm,
                    policy,
                    &no,
                )
                .unwrap();
            let base = live(&c);
            let old = c.snapshot().unwrap();
            let desc = previous.descriptor();
            let calls = Rc::new(Cell::new(0u32));
            let seen = Rc::new(Cell::new(false));
            let auth = Rc::new(Cell::new(0u128));
            let later = Rc::new(Cell::new(0u32));
            let ch = calls.clone();
            let sh = seen.clone();
            let ah = auth.clone();
            let lh = later.clone();
            let f = flag.clone();
            TEST_PROBE.with(|p| {
                assert!(p.borrow().is_none());
                *p.borrow_mut() = Some(Box::new(move |point| match point {
                    TestPoint::MnaDrivenBeAcceptanceAfterBind {
                        guess_owner_id,
                        previous_owner_id,
                        previous_lineage_id,
                        ..
                    } => {
                        assert_eq!(guess_owner_id, previous_owner_id);
                        let n = ch.get();
                        assert_eq!(previous_lineage_id, if n == 2 { 3 } else { 1 });
                        ch.set(n + 1);
                    }
                    TestPoint::MnaAdaptiveBeAfterAction {
                        stage,
                        index,
                        cost,
                        work,
                        ..
                    } if stage == target_stage && (stage == S::Publish || index == Some(1)) => {
                        assert_eq!(cost, 64);
                        ah.set(work.authorized);
                        if at == 0 {
                            sh.set(true);
                            f.store(true, Ordering::SeqCst);
                        }
                    }
                    TestPoint::MnaAdaptiveBeBeforeData { stage, index, .. }
                        if stage == target_stage && (stage == S::Publish || index == Some(1)) =>
                    {
                        if f.load(Ordering::SeqCst) {
                            lh.set(lh.get() + 1);
                        }
                        if at == 1 {
                            sh.set(true);
                            f.store(true, Ordering::SeqCst);
                        }
                    }
                    TestPoint::MnaAdaptiveBeBeforeSeal { stage, .. }
                        if stage == target_stage && at == 2 =>
                    {
                        sh.set(true);
                        f.store(true, Ordering::SeqCst);
                    }
                    TestPoint::MnaAdaptiveBeAfterSeal { stage, work, .. }
                        if stage == target_stage && at == 3 =>
                    {
                        ah.set(work.authorized);
                        sh.set(true);
                        f.store(true, Ordering::SeqCst);
                    }
                    _ => {}
                }));
            });
            let e = j
                .trial_native_mna_adaptive_be_v1(
                    &mut permit,
                    &structure,
                    &program,
                    &previous,
                    2.,
                    gm,
                    policy,
                    NativeMnaAdaptiveBeToleranceV1 {
                        absolute_v: 1.,
                        absolute_a: 1.,
                        relative: 0.,
                    },
                    &flag,
                )
                .unwrap_err();
            TEST_PROBE.with(|p| *p.borrow_mut() = None);
            assert!(seen.get() && flag.load(Ordering::SeqCst));
            assert_eq!(calls.get(), 3);
            assert_eq!(later.get(), 0);
            assert_eq!(e.stage, target_stage);
            assert!(
                matches!(e.cause,NativeMnaAdaptiveBeCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            assert!(e.completed.steps.iter().all(Option::is_some));
            assert!(e.completed.publication.is_none());
            let expected = if target_stage == S::Compare { 128 } else { 64 };
            assert_eq!(auth.get(), expected);
            assert_eq!(e.active_work.unwrap().authorized, expected);
            if target_stage == S::Compare {
                assert!(e.completed.comparison.is_none());
                assert_eq!(e.completed.checked_coordinates, if at <= 1 { 1 } else { 2 });
            } else {
                assert_eq!(e.completed.comparison.unwrap().authorized, 128);
                assert_eq!(e.completed.checked_coordinates, 2);
            }
            assert_eq!(live(&c), base);
            assert!(c.snapshot().unwrap().work_spent > old.work_spent);
            assert_eq!(previous.descriptor(), desc);
            // All lower accepted branches consumed real lineage, regardless of outer cancelled transfer.
            let (next, r) = j
                .accept_native_mna_driven_be_v1(
                    permit.driven_mut(),
                    &structure,
                    previous.values(),
                    &program,
                    &previous,
                    2.,
                    gm,
                    policy,
                    &no,
                )
                .unwrap();
            assert_eq!(r.acceptance.state.lineage_id, 5);
            drop(next);
            assert_eq!(live(&c), base);
        }
        assert_eq!(live(&c), (0, 0, 0, 0, 0));
    }
}
