//! Existing actual paid schedule hooks inside sparse roster binder/runner.
//! Additional private roster-specific cuts may use actual hooks once named.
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
fn n5b2e_r_actual_schedule_paid_boundaries_in_roster() {
    for lane in 0..4 {
        let no = AtomicBool::new(false);
        let flag = Arc::new(AtomicBool::new(false));
        let l = ResourceLimitsV1 {
            resident_bytes: 2 << 20,
            work_credits: 1_000_000,
            payload_bytes: 1 << 20,
            disk_bytes: 0,
            workers: 1,
        };
        let (c, mut p) = create_native_mna_driven_open_timed_event_roster_context_v1(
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
        let (plan, _) = j
            .bind_native_mna_driven_open_timed_schedule_v1(p.timed_mut(), &t, &m, &no)
            .unwrap();
        let raw = j
            .import_u64(&[1, 0, 1, X, X, 10, 0, 1, X, X], &no)
            .unwrap()
            .0;
        let par = j.import_f64(&[99., 1.], &no).unwrap().0;
        let src = j.bind_native_mna_source_v2(1, &raw, &par, &no).unwrap();
        let a = j.compile_native_mna_structure_v1(&src, &no).unwrap();
        let o = j.import_u64(&[0, 1], &no).unwrap().0;
        let ts = j.import_f64(&[0., 1.], &no).unwrap().0;
        let lv = j.import_f64(&[2., 1., 2., 1.], &no).unwrap().0;
        let rv = j.import_f64(&[3., 2., 3., 2.], &no).unwrap().0;
        let (left, _) = j
            .bind_native_mna_drive_program_v2(&a, &o, &ts, &lv, &no)
            .unwrap();
        let (right, _) = j
            .bind_native_mna_drive_program_v2(&a, &o, &ts, &rv, &no)
            .unwrap();
        let rows = [NativeMnaDrivenTimedEventRosterRowV1 {
            schedule_ordinal: 2,
            right_program: &right,
        }];
        if lane < 2 {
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
            let r = j.bind_native_mna_driven_open_timed_event_roster_v1(
                &p, &plan, &a, &left, &rows, &flag,
            );
            TEST_PROBE.with(|q| *q.borrow_mut() = None);
            let e = r.unwrap_err();
            assert_eq!(
                e.stage,
                NativeMnaDrivenTimedEventRosterStageV1::ScheduleScan
            );
            assert_eq!(
                (
                    e.schedule_ordinal,
                    e.schedule_rows_validated,
                    e.roster_rows_validated
                ),
                (Some(2), 2, 0)
            );
            assert!(
                matches!(e.cause,NativeMnaDrivenTimedEventRosterCauseV1::Schedule{error}if error.stage==NativeMnaDrivenScheduleStageV1::Scan&&matches!(error.cause,NativeMnaDrivenScheduleCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled))
            );
            let work = e.active_work.unwrap();
            assert_eq!(
                (work.authorized, work.prepaid),
                (if lane == 0 { 32 } else { 48 }, 112)
            );
            assert_eq!(j.snapshot().unwrap().work_spent - w, 176);
            assert_eq!(live(&c), b);
            continue;
        }
        let (roster, _) = j
            .bind_native_mna_driven_open_timed_event_roster_v1(&p, &plan, &a, &left, &rows, &no)
            .unwrap();
        let ga = j.import_f64(&[2., -2.], &no).unwrap().0;
        let gb = j.import_f64(&[3., -6.], &no).unwrap().0;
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
            .start_native_mna_driven_open_timed_event_roster_v1(&mut p, &roster, &ga, gm, pol, &no)
            .unwrap();
        assert!(matches!(
            j.pull_native_mna_driven_open_timed_event_roster_v1(
                &mut p,
                &mut tr,
                Some(&ga),
                gm,
                pol,
                &no
            )
            .unwrap()
            .outcome,
            NativeMnaDrivenOpenTimedEventPullV1::Advanced { .. }
        ));
        let prev = tr.current_descriptor();
        let older = tr.older_descriptor();
        let active = tr.active_program();
        let b = live(&c);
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
        let r = j.pull_native_mna_driven_open_timed_event_roster_v1(
            &mut p,
            &mut tr,
            Some(&gb),
            gm,
            pol,
            &flag,
        );
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        let NativeMnaDrivenOpenTimedEventRosterErrorV1::Timed {
            selection: None,
            error: NativeMnaDrivenOpenTimedEventErrorV1::Schedule { error: e },
        } = r.unwrap_err()
        else {
            panic!("before roster lookup and Event lower")
        };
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
        assert_eq!(e.active_work.unwrap().authorized, 16);
        assert_eq!(lower.get(), 0);
        assert_eq!(j.snapshot().unwrap().work_spent - w, 16);
        assert_eq!(live(&c), b);
        assert_eq!(tr.current_descriptor(), prev);
        assert_eq!(tr.older_descriptor(), older);
        assert_eq!(tr.active_program(), active);
        let r = j
            .pull_native_mna_driven_open_timed_event_roster_v1(
                &mut p,
                &mut tr,
                Some(&gb),
                gm,
                pol,
                &no,
            )
            .unwrap();
        assert!(matches!(
            r.outcome,
            NativeMnaDrivenOpenTimedEventPullV1::Event { .. }
        ));
        assert_eq!(r.selection.unwrap().work.authorized, 64);
        assert_eq!(tr.current_descriptor().state.lineage_id, 3);
        assert_eq!(tr.active_program(), right.descriptor());
        assert!(tr.older_descriptor().is_none());
    }
}
// Actual newly supplied row hooks. Additive test independent of original prereg.
type RStage = NativeMnaDrivenTimedEventRosterStageV1;
type RCause = NativeMnaDrivenTimedEventRosterCauseV1;
#[test]
fn n5b2e_r_actual_paid_bind_row_access_cancel() {
    for lane in 0..4 {
        let no = AtomicBool::new(false);
        let flag = Arc::new(AtomicBool::new(false));
        let l = ResourceLimitsV1 {
            resident_bytes: 2 << 20,
            work_credits: 1_000_000,
            payload_bytes: 1 << 20,
            disk_bytes: 0,
            workers: 1,
        };
        let (c, mut p) = create_native_mna_driven_open_timed_event_roster_context_v1(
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
        let (plan, _) = j
            .bind_native_mna_driven_open_timed_schedule_v1(p.timed_mut(), &t, &m, &no)
            .unwrap();
        let raw = j
            .import_u64(&[1, 0, 1, X, X, 10, 0, 1, X, X], &no)
            .unwrap()
            .0;
        let par = j.import_f64(&[99., 1.], &no).unwrap().0;
        let src = j.bind_native_mna_source_v2(1, &raw, &par, &no).unwrap();
        let a = j.compile_native_mna_structure_v1(&src, &no).unwrap();
        let o = j.import_u64(&[0, 1], &no).unwrap().0;
        let ts = j.import_f64(&[0., 1.], &no).unwrap().0;
        let lv = j.import_f64(&[2., 1., 2., 1.], &no).unwrap().0;
        let rv = j.import_f64(&[3., 2., 3., 2.], &no).unwrap().0;
        let (left, _) = j
            .bind_native_mna_drive_program_v2(&a, &o, &ts, &lv, &no)
            .unwrap();
        let (right, _) = j
            .bind_native_mna_drive_program_v2(&a, &o, &ts, &rv, &no)
            .unwrap();
        let rows = [NativeMnaDrivenTimedEventRosterRowV1 {
            schedule_ordinal: 2,
            right_program: &right,
        }];
        let b = live(&c);
        let w = j.snapshot().unwrap().work_spent;
        let sig = flag.clone();
        let counts = Rc::new(Cell::new([0u64; 4]));
        let seen = counts.clone();
        TEST_PROBE.with(|q| {
            assert!(q.borrow().is_none());
            *q.borrow_mut() = Some(Box::new(move |point| {
                let phase = match point {
                    TestPoint::MnaTimedEventRosterBeforeAction {
                        stage: RStage::RowScan,
                        row_index: Some(0),
                        cost: 64,
                        work,
                    } => {
                        assert_eq!((work.authorized, work.prepaid), (48, 112));
                        0
                    }
                    TestPoint::MnaTimedEventRosterAfterAction {
                        stage: RStage::RowScan,
                        row_index: Some(0),
                        cost: 64,
                        work,
                    } => {
                        assert_eq!((work.authorized, work.prepaid), (112, 112));
                        1
                    }
                    TestPoint::MnaTimedEventRosterBeforeRowRead {
                        stage: RStage::RowScan,
                        row_index: 0,
                    } => 2,
                    TestPoint::MnaTimedEventRosterAfterRowRead {
                        stage: RStage::RowScan,
                        row_index: 0,
                        schedule_ordinal: 2,
                    } => 3,
                    _ => return,
                };
                assert!(
                    !sig.load(Ordering::SeqCst),
                    "row observed after cancellation"
                );
                let mut n = seen.get();
                assert_eq!(n[phase], 0);
                n[phase] += 1;
                seen.set(n);
                if phase == lane {
                    sig.store(true, Ordering::SeqCst);
                }
            }));
        });
        let r =
            j.bind_native_mna_driven_open_timed_event_roster_v1(&p, &plan, &a, &left, &rows, &flag);
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        let e = r.unwrap_err();
        assert_eq!(e.stage, RStage::RowScan);
        assert!(
            matches!(e.cause,RCause::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
        );
        assert_eq!(
            (e.schedule_ordinal, e.row_index, e.actual_row_ordinal),
            (Some(2), Some(0), if lane == 3 { Some(2) } else { None })
        );
        assert_eq!((e.schedule_rows_validated, e.roster_rows_validated), (2, 0));
        let a = e.active_work.unwrap();
        assert_eq!(
            (a.authorized, a.prepaid, a.actions, a.refills, a.unused),
            (
                if lane == 0 { 48 } else { 112 },
                112,
                if lane == 0 { 3 } else { 4 },
                1,
                if lane == 0 { 64 } else { 0 }
            )
        );
        assert_eq!(e.metadata.unwrap().authorized, 64);
        assert_eq!(
            counts.get(),
            match lane {
                0 => [1, 0, 0, 0],
                1 => [1, 1, 0, 0],
                2 => [1, 1, 1, 0],
                _ => [1, 1, 1, 1],
            }
        );
        assert_eq!(j.snapshot().unwrap().work_spent - w, 176);
        assert_eq!(live(&c), b);
    }
}
#[test]
fn n5b2e_r_actual_lookup_two_comparisons_cancel() {
    for lane in 0..8 {
        let no = AtomicBool::new(false);
        let flag = Arc::new(AtomicBool::new(false));
        let l = ResourceLimitsV1 {
            resident_bytes: 2 << 20,
            work_credits: 1_000_000,
            payload_bytes: 1 << 20,
            disk_bytes: 0,
            workers: 1,
        };
        let (c, mut p) = create_native_mna_driven_open_timed_event_roster_context_v1(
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
        let t = j
            .import_f64(&[0., 1., 1., 2., 2., 3., 4., 4.], &no)
            .unwrap()
            .0;
        let m = j.import_u64(&[0, 1, 3, 1, 3, 1, 2, 3], &no).unwrap().0;
        let (plan, _) = j
            .bind_native_mna_driven_open_timed_schedule_v1(p.timed_mut(), &t, &m, &no)
            .unwrap();
        let raw = j
            .import_u64(&[1, 0, 1, X, X, 10, 0, 1, X, X], &no)
            .unwrap()
            .0;
        let par = j.import_f64(&[99., 1.], &no).unwrap().0;
        let src = j.bind_native_mna_source_v2(1, &raw, &par, &no).unwrap();
        let a = j.compile_native_mna_structure_v1(&src, &no).unwrap();
        let o = j.import_u64(&[0, 1], &no).unwrap().0;
        let ts = j.import_f64(&[0., 4.], &no).unwrap().0;
        let lv = j.import_f64(&[2., 1., 2., 1.], &no).unwrap().0;
        let rv = j.import_f64(&[3., 2., 3., 2.], &no).unwrap().0;
        let cv = j.import_f64(&[2., 1., 2., 1.], &no).unwrap().0;
        let (left, _) = j
            .bind_native_mna_drive_program_v2(&a, &o, &ts, &lv, &no)
            .unwrap();
        let (right, _) = j
            .bind_native_mna_drive_program_v2(&a, &o, &ts, &rv, &no)
            .unwrap();
        let (again, _) = j
            .bind_native_mna_drive_program_v2(&a, &o, &ts, &cv, &no)
            .unwrap();
        let rows = [
            NativeMnaDrivenTimedEventRosterRowV1 {
                schedule_ordinal: 2,
                right_program: &right,
            },
            NativeMnaDrivenTimedEventRosterRowV1 {
                schedule_ordinal: 4,
                right_program: &left,
            },
            NativeMnaDrivenTimedEventRosterRowV1 {
                schedule_ordinal: 7,
                right_program: &again,
            },
        ];
        let (roster, _) = j
            .bind_native_mna_driven_open_timed_event_roster_v1(&p, &plan, &a, &left, &rows, &no)
            .unwrap();
        let ga = j.import_f64(&[2., -2.], &no).unwrap().0;
        let gb = j.import_f64(&[3., -6.], &no).unwrap().0;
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
            .start_native_mna_driven_open_timed_event_roster_v1(&mut p, &roster, &ga, gm, pol, &no)
            .unwrap();
        assert!(matches!(
            j.pull_native_mna_driven_open_timed_event_roster_v1(
                &mut p,
                &mut tr,
                Some(&ga),
                gm,
                pol,
                &no
            )
            .unwrap()
            .outcome,
            NativeMnaDrivenOpenTimedEventPullV1::Advanced { .. }
        ));
        let prev = tr.current_descriptor();
        let older = tr.older_descriptor();
        let active = tr.active_program();
        let b = live(&c);
        let w = j.snapshot().unwrap().work_spent;
        let sig = flag.clone();
        let count = Rc::new(Cell::new(0usize));
        let seen = count.clone();
        let lower = Rc::new(Cell::new(0u32));
        let lseen = lower.clone();
        TEST_PROBE.with(|q| {
            assert!(q.borrow().is_none());
            *q.borrow_mut() = Some(Box::new(move |point| {
                let (phase, index) = match point {
                    TestPoint::MnaTimedEventRosterBeforeAction {
                        stage: RStage::Select,
                        row_index: Some(i),
                        cost: 64,
                        work,
                    } => {
                        assert_eq!(work.authorized, if i == 1 { 0 } else { 64 });
                        (0, i)
                    }
                    TestPoint::MnaTimedEventRosterAfterAction {
                        stage: RStage::Select,
                        row_index: Some(i),
                        cost: 64,
                        work,
                    } => {
                        assert_eq!(
                            (work.authorized, work.prepaid),
                            (if i == 1 { 64 } else { 128 }, 128)
                        );
                        (1, i)
                    }
                    TestPoint::MnaTimedEventRosterBeforeRowRead {
                        stage: RStage::Select,
                        row_index: i,
                    } => (2, i),
                    TestPoint::MnaTimedEventRosterAfterRowRead {
                        stage: RStage::Select,
                        row_index: i,
                        schedule_ordinal,
                    } => {
                        assert_eq!(schedule_ordinal, if i == 1 { 4 } else { 2 });
                        (3, i)
                    }
                    TestPoint::MnaDrivenEventAcceptanceAfterBind { .. } => {
                        lseen.set(lseen.get() + 1);
                        return;
                    }
                    _ => return,
                };
                assert!(
                    !sig.load(Ordering::SeqCst),
                    "real lookup after cancellation"
                );
                let n = seen.get();
                assert_eq!(index, if n < 4 { 1 } else { 0 });
                assert_eq!(phase, n % 4);
                seen.set(n + 1);
                if n == lane {
                    sig.store(true, Ordering::SeqCst);
                }
            }));
        });
        let r = j.pull_native_mna_driven_open_timed_event_roster_v1(
            &mut p,
            &mut tr,
            Some(&gb),
            gm,
            pol,
            &flag,
        );
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        let NativeMnaDrivenOpenTimedEventRosterErrorV1::Select {
            schedule_selection: s,
            active_work,
            cause,
        } = r.unwrap_err()
        else {
            panic!("lookup cancellation before lower")
        };
        assert_eq!((s.ordinal, s.method_tag, s.work.authorized), (2, 3, 16));
        assert!(
            matches!(cause,RCause::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
        );
        let a = active_work.unwrap();
        let (auth, paid, actions, refills, unused) = match lane {
            0 => (0, 0, 0, 0, 0),
            1..=4 => (64, 128, 1, 1, 64),
            _ => (128, 128, 2, 1, 0),
        };
        assert_eq!(
            (a.authorized, a.prepaid, a.actions, a.refills, a.unused),
            (auth, paid, actions, refills, unused)
        );
        assert_eq!(count.get(), lane + 1);
        assert_eq!(lower.get(), 0);
        assert_eq!(j.snapshot().unwrap().work_spent - w, 16 + paid);
        assert_eq!(live(&c), b);
        assert_eq!(tr.current_descriptor(), prev);
        assert_eq!(tr.older_descriptor(), older);
        assert_eq!(tr.active_program(), active);
    }
}
// Real metadata/scan and lookup seal cuts, separate from paid row/read lanes.
#[test]
fn n5b2e_r_actual_roster_metadata_scan_lookup_seal_cancel() {
    for lane in 0..6 {
        let no = AtomicBool::new(false);
        let flag = Arc::new(AtomicBool::new(false));
        let l = ResourceLimitsV1 {
            resident_bytes: 2 << 20,
            work_credits: 1_000_000,
            payload_bytes: 1 << 20,
            disk_bytes: 0,
            workers: 1,
        };
        let (c, mut p) = create_native_mna_driven_open_timed_event_roster_context_v1(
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
        let (plan, _) = j
            .bind_native_mna_driven_open_timed_schedule_v1(p.timed_mut(), &t, &m, &no)
            .unwrap();
        let raw = j
            .import_u64(&[1, 0, 1, X, X, 10, 0, 1, X, X], &no)
            .unwrap()
            .0;
        let par = j.import_f64(&[99., 1.], &no).unwrap().0;
        let src = j.bind_native_mna_source_v2(1, &raw, &par, &no).unwrap();
        let a = j.compile_native_mna_structure_v1(&src, &no).unwrap();
        let o = j.import_u64(&[0, 1], &no).unwrap().0;
        let ts = j.import_f64(&[0., 1.], &no).unwrap().0;
        let lv = j.import_f64(&[2., 1., 2., 1.], &no).unwrap().0;
        let rv = j.import_f64(&[3., 2., 3., 2.], &no).unwrap().0;
        let (left, _) = j
            .bind_native_mna_drive_program_v2(&a, &o, &ts, &lv, &no)
            .unwrap();
        let (right, _) = j
            .bind_native_mna_drive_program_v2(&a, &o, &ts, &rv, &no)
            .unwrap();
        let rows = [NativeMnaDrivenTimedEventRosterRowV1 {
            schedule_ordinal: 2,
            right_program: &right,
        }];
        if lane < 4 {
            let phase = if lane < 2 {
                RStage::Metadata
            } else {
                RStage::Seal
            };
            let expected = if lane < 2 { 64 } else { 112 };
            let sig = flag.clone();
            let count = Rc::new(Cell::new(0u32));
            let seen = count.clone();
            let b = live(&c);
            let w = j.snapshot().unwrap().work_spent;
            TEST_PROBE.with(|q| {
                assert!(q.borrow().is_none());
                *q.borrow_mut() = Some(Box::new(move |point| match point {
                    TestPoint::MnaTimedEventRosterBeforeSeal { stage, work }
                        if stage == phase && lane % 2 == 0 =>
                    {
                        assert_eq!(
                            (work.authorized, work.prepaid, work.barriers),
                            (expected, expected, 0)
                        );
                        seen.set(seen.get() + 1);
                        sig.store(true, Ordering::SeqCst);
                    }
                    TestPoint::MnaTimedEventRosterAfterSeal { stage, work }
                        if stage == phase && lane % 2 == 1 =>
                    {
                        assert_eq!(
                            (work.authorized, work.prepaid, work.barriers),
                            (expected, expected, 1)
                        );
                        seen.set(seen.get() + 1);
                        sig.store(true, Ordering::SeqCst);
                    }
                    _ => {}
                }));
            });
            let r = j.bind_native_mna_driven_open_timed_event_roster_v1(
                &p, &plan, &a, &left, &rows, &flag,
            );
            TEST_PROBE.with(|q| *q.borrow_mut() = None);
            let e = r.unwrap_err();
            assert_eq!(e.stage, RStage::Seal);
            assert!(
                matches!(e.cause,RCause::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            assert_eq!(count.get(), 1);
            assert_eq!(
                (e.schedule_ordinal, e.row_index, e.actual_row_ordinal),
                (None, None, None)
            );
            assert_eq!(
                (e.schedule_rows_validated, e.roster_rows_validated),
                if lane < 2 { (0, 0) } else { (3, 1) }
            );
            if lane < 2 {
                assert_eq!(e.metadata, None);
            } else {
                assert_eq!(e.metadata.unwrap().authorized, 64);
            }
            let a = e.active_work.unwrap();
            assert_eq!(
                (a.authorized, a.prepaid, a.barriers),
                (expected, expected, (lane % 2) as u128)
            );
            assert_eq!(
                j.snapshot().unwrap().work_spent - w,
                if lane < 2 { 64 } else { 176 }
            );
            assert_eq!(live(&c), b);
            continue;
        }
        let (roster, _) = j
            .bind_native_mna_driven_open_timed_event_roster_v1(&p, &plan, &a, &left, &rows, &no)
            .unwrap();
        let ga = j.import_f64(&[2., -2.], &no).unwrap().0;
        let gb = j.import_f64(&[3., -6.], &no).unwrap().0;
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
            .start_native_mna_driven_open_timed_event_roster_v1(&mut p, &roster, &ga, gm, pol, &no)
            .unwrap();
        assert!(matches!(
            j.pull_native_mna_driven_open_timed_event_roster_v1(
                &mut p,
                &mut tr,
                Some(&ga),
                gm,
                pol,
                &no
            )
            .unwrap()
            .outcome,
            NativeMnaDrivenOpenTimedEventPullV1::Advanced { .. }
        ));
        let prev = tr.current_descriptor();
        let older = tr.older_descriptor();
        let active = tr.active_program();
        let b = live(&c);
        let w = j.snapshot().unwrap().work_spent;
        let sig = flag.clone();
        let count = Rc::new(Cell::new(0u32));
        let seen = count.clone();
        let lower = Rc::new(Cell::new(0u32));
        let lseen = lower.clone();
        TEST_PROBE.with(|q| {
            assert!(q.borrow().is_none());
            *q.borrow_mut() = Some(Box::new(move |point| match point {
                TestPoint::MnaTimedEventRosterBeforeSeal {
                    stage: RStage::Select,
                    work,
                } if lane == 4 => {
                    assert_eq!((work.authorized, work.prepaid, work.barriers), (64, 64, 0));
                    seen.set(seen.get() + 1);
                    sig.store(true, Ordering::SeqCst);
                }
                TestPoint::MnaTimedEventRosterAfterSeal {
                    stage: RStage::Select,
                    work,
                } if lane == 5 => {
                    assert_eq!((work.authorized, work.prepaid, work.barriers), (64, 64, 1));
                    seen.set(seen.get() + 1);
                    sig.store(true, Ordering::SeqCst);
                }
                TestPoint::MnaDrivenEventAcceptanceAfterBind { .. } => lseen.set(lseen.get() + 1),
                _ => {}
            }));
        });
        let r = j.pull_native_mna_driven_open_timed_event_roster_v1(
            &mut p,
            &mut tr,
            Some(&gb),
            gm,
            pol,
            &flag,
        );
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        let NativeMnaDrivenOpenTimedEventRosterErrorV1::Select {
            schedule_selection: s,
            active_work,
            cause,
        } = r.unwrap_err()
        else {
            panic!("lookup seal must refuse before Event lower")
        };
        assert_eq!((s.ordinal, s.method_tag, s.work.authorized), (2, 3, 16));
        assert!(
            matches!(cause,RCause::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
        );
        let a = active_work.unwrap();
        assert_eq!(
            (a.authorized, a.prepaid, a.barriers),
            (64, 64, (lane % 2) as u128)
        );
        assert_eq!(count.get(), 1);
        assert_eq!(lower.get(), 0);
        assert_eq!(j.snapshot().unwrap().work_spent - w, 80);
        assert_eq!(live(&c), b);
        assert_eq!(tr.current_descriptor(), prev);
        assert_eq!(tr.older_descriptor(), older);
        assert_eq!(tr.active_program(), active);
    }
}
