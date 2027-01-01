//! Actual existing schedule paid read hooks, no fake numerical authority.
use super::*;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
const X: u64 = u64::MAX;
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
#[test]
fn n5b2d_r_actual_scan_and_event_selector_cancel() {
    for lane in 0..5 {
        let no = AtomicBool::new(false);
        let flag = Arc::new(AtomicBool::new(false));
        let l = ResourceLimitsV1 {
            resident_bytes: 2 << 20,
            work_credits: 1_000_000,
            payload_bytes: 1 << 20,
            disk_bytes: 0,
            workers: 1,
        };
        let (c, mut p) = create_native_mna_driven_open_timed_event_context_v1(
            ResourceRequestV1::ExplicitV1(l),
            LedgerSlotsV1 {
                jobs: 1,
                owners: 96,
                pins: 128,
                reservations: 48,
                metadata_bytes: 1_000_000,
            },
            &no,
        )
        .unwrap();
        let j = c.open_job(l, &no).unwrap();
        let t = j.import_f64(&[0., 1., 1.], &no).unwrap().0;
        let m = j.import_u64(&[0, 1, 3], &no).unwrap().0;
        if lane <= 1 {
            let b = live(&c);
            let w = j.snapshot().unwrap().work_spent;
            let sig = flag.clone();
            TEST_PROBE.with(|q| {
                assert!(q.borrow().is_none());
                *q.borrow_mut() = Some(Box::new(move |point| match point {
                    TestPoint::MnaScheduleBeforePair {
                        stage: NativeMnaDrivenScheduleStageV1::Scan,
                        ordinal: 2,
                        work,
                    } if lane == 0 => {
                        assert_eq!(work.authorized, 32);
                        sig.store(true, Ordering::SeqCst);
                    }
                    TestPoint::MnaScheduleAfterAuthorization {
                        stage: NativeMnaDrivenScheduleStageV1::Scan,
                        ordinal: 2,
                        work,
                    } if lane == 1 => {
                        assert_eq!(work.authorized, 48);
                        sig.store(true, Ordering::SeqCst);
                    }
                    _ => {}
                }));
            });
            let r = j.bind_native_mna_driven_open_timed_schedule_v1(&p, &t, &m, &flag);
            TEST_PROBE.with(|q| *q.borrow_mut() = None);
            let e = r.unwrap_err();
            assert_eq!(e.stage, NativeMnaDrivenScheduleStageV1::Scan);
            assert!(
                matches!(e.cause,NativeMnaDrivenScheduleCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            assert_eq!(e.ordinal, Some(2));
            assert_eq!(
                e.target_time_bits,
                if lane == 0 {
                    None
                } else {
                    Some(1f64.to_bits())
                }
            );
            assert_eq!(e.method_tag, if lane == 0 { None } else { Some(3) });
            let work = e.active_work.unwrap();
            assert_eq!(
                (work.authorized, work.prepaid),
                (if lane == 0 { 32 } else { 48 }, 48)
            );
            assert_eq!(j.snapshot().unwrap().work_spent - w, 112);
            assert_eq!(live(&c), b);
            continue;
        }
        let (plan, _) = j
            .bind_native_mna_driven_open_timed_schedule_v1(&p, &t, &m, &no)
            .unwrap();
        let raw = j
            .import_u64(&[10, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X], &no)
            .unwrap()
            .0;
        let par = j.import_f64(&[1., 0.5, 0., 99.], &no).unwrap().0;
        let src = j.bind_native_mna_source_v2(1, &raw, &par, &no).unwrap();
        let a = j.compile_native_mna_structure_v1(&src, &no).unwrap();
        let o = j.import_u64(&[0, 2], &no).unwrap().0;
        let ts = j.import_f64(&[0., 1.], &no).unwrap().0;
        let lv = j.import_f64(&[2., 2.5, 2., 2.5], &no).unwrap().0;
        let rv = j.import_f64(&[2., 4., 2., 4.], &no).unwrap().0;
        let (left, _) = j
            .bind_native_mna_drive_program_v2(&a, &o, &ts, &lv, &no)
            .unwrap();
        let (right, _) = j
            .bind_native_mna_drive_program_v2(&a, &o, &ts, &rv, &no)
            .unwrap();
        let gi = j.import_f64(&[0., 2.5], &no).unwrap().0;
        let gb = j.import_f64(&[1., 0.5], &no).unwrap().0;
        let ge = j.import_f64(&[1., 2.], &no).unwrap().0;
        let gm = GmresPolicyV1 {
            restart: 2,
            max_iterations: 2,
            relative_tolerance: 2e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-10,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        };
        let pol = NativeMnaNonlinearPolicyV1 {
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
        let (mut tr, _) = j
            .start_native_mna_driven_open_timed_event_trajectory_v1(
                &mut p, &plan, &a, &gi, &left, gm, pol, &no,
            )
            .unwrap();
        assert!(matches!(
            j.pull_native_mna_driven_open_timed_event_trajectory_v1(
                &mut p,
                &mut tr,
                &a,
                &left,
                None,
                Some(&gb),
                gm,
                pol,
                &no
            )
            .unwrap(),
            NativeMnaDrivenOpenTimedEventPullV1::Advanced { .. }
        ));
        let prev = tr.current_descriptor();
        let older = tr.older_descriptor();
        let b = live(&c);
        let w = j.snapshot().unwrap().work_spent;
        if lane == 4 {
            j.debit_work(l.work_credits - w - 15, &no).unwrap();
        }
        let w = j.snapshot().unwrap().work_spent;
        let sig = flag.clone();
        let lower = Rc::new(Cell::new(0u32));
        let seen = lower.clone();
        TEST_PROBE.with(|q| {
            assert!(q.borrow().is_none());
            *q.borrow_mut() = Some(Box::new(move |point| match point {
                TestPoint::MnaScheduleAfterAuthorization {
                    stage: NativeMnaDrivenScheduleStageV1::Select,
                    ordinal: 2,
                    work,
                } if lane == 2 => {
                    assert_eq!(work.authorized, 16);
                    sig.store(true, Ordering::SeqCst);
                }
                TestPoint::MnaScheduleBeforeSeal {
                    stage: NativeMnaDrivenScheduleStageV1::Select,
                } if lane == 3 => sig.store(true, Ordering::SeqCst),
                TestPoint::MnaDrivenEventAcceptanceAfterBind { .. } => seen.set(seen.get() + 1),
                _ => {}
            }));
        });
        let r = j.pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut p,
            &mut tr,
            &a,
            &left,
            Some(&right),
            Some(&ge),
            gm,
            pol,
            &flag,
        );
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        let NativeMnaDrivenOpenTimedEventErrorV1::Schedule { error: e } = r.unwrap_err() else {
            panic!("must refuse before Event lower")
        };
        if lane == 4 {
            assert_eq!(e.stage, NativeMnaDrivenScheduleStageV1::Select);
            assert!(
                matches!(e.cause,NativeMnaDrivenScheduleCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit)
            );
            assert_eq!(lower.get(), 0);
            assert_eq!(j.snapshot().unwrap().work_spent, w);
            assert_eq!(live(&c), b);
            assert_eq!(tr.current_descriptor(), prev);
            assert_eq!(tr.older_descriptor(), older);
            continue;
        }
        assert_eq!(
            e.stage,
            if lane == 2 {
                NativeMnaDrivenScheduleStageV1::Select
            } else {
                NativeMnaDrivenScheduleStageV1::Seal
            }
        );
        assert!(
            matches!(e.cause,NativeMnaDrivenScheduleCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
        );
        assert_eq!(e.ordinal, Some(2));
        assert_eq!(e.target_time_bits, Some(1f64.to_bits()));
        assert_eq!(e.method_tag, Some(3));
        assert_eq!(e.active_work.unwrap().authorized, 16);
        assert_eq!(lower.get(), 0);
        assert_eq!(j.snapshot().unwrap().work_spent - w, 16);
        assert_eq!(live(&c), b);
        assert_eq!(tr.current_descriptor(), prev);
        assert_eq!(tr.older_descriptor(), older);
        let r = j
            .pull_native_mna_driven_open_timed_event_trajectory_v1(
                &mut p,
                &mut tr,
                &a,
                &left,
                Some(&right),
                Some(&ge),
                gm,
                pol,
                &no,
            )
            .unwrap();
        assert!(matches!(
            r,
            NativeMnaDrivenOpenTimedEventPullV1::Event { .. }
        ));
        assert_eq!(tr.current_descriptor().state.lineage_id, 3);
        assert_eq!(tr.current_descriptor().state.step_index, 2);
        assert_eq!(tr.older_descriptor(), None);
    }
}
