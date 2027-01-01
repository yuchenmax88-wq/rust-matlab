//! Private actual shared one-sample endpoint and real cancellation boundaries.
use super::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
const X: u64 = u64::MAX;
static NO: AtomicBool = AtomicBool::new(false);
type C = NativeMnaDrivenGeneralTimedEventErrorV1;
type RE = NativeMnaDrivenGeneralTimedEventRosterErrorV1;
type RS = NativeMnaDrivenTimedEventRosterStageV1;
type D = NativeMnaGeneralDiagnosticCauseV1;
type DC = NativeMnaGeneralDirectionCauseV1;
type St = NativeCscLuStageV1;
fn lim() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 16 << 20,
        work_credits: 1_000_000_000,
        payload_bytes: 1 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 1,
        owners: 96,
        pins: 128,
        reservations: 64,
        metadata_bytes: 4_000_000,
    }
}
fn policies() -> (NativeMnaGeneralLinearPolicyV1, NativeMnaNonlinearPolicyV1) {
    let p = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::CertifiedPivots,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: 4,
    };
    (
        NativeMnaGeneralLinearPolicyV1 {
            correction: p,
            terminal: p,
            solve: NativeCscLuSolvePolicyV1 {
                audit: NativeCscLuAuditV1::ExactComponentwise,
                relative_tolerance_bits: 0,
            },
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
fn clean(b: ResourceContextSnapshotV1, a: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            a.committed_bytes,
            a.pending_bytes,
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations,
            a.payload_spent
        ),
        (
            b.committed_bytes,
            b.pending_bytes,
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.payload_spent
        )
    );
    assert_eq!(a.health, ResourceLedgerHealthV1::Ready);
}
macro_rules! setup {
    ($j:ident,$st:ident,$left:ident,$right:ident,$g:ident) => {
        let t = $j
            .import_u64(
                &[
                    10, 0, 2, X, X, 10, 1, 2, X, X, 3, 0, 2, 1, 2, 3, 1, 2, 0, 2, 2, 2, 0, X, X, 2,
                    2, 1, X, X, 10, 0, 2, X, X, 10, 1, 2, X, X,
                ],
                &NO,
            )
            .unwrap()
            .0;
        let p = $j
            .import_f64(&[1., 1., 2., 1., 0., 0., 2., 2.], &NO)
            .unwrap()
            .0;
        let src = $j.bind_native_mna_source_v3(2, &t, &p, &NO).unwrap();
        let $st = $j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ol = $j.import_u64(&[4, 5, 6, 7], &NO).unwrap().0;
        let tl = $j.import_f64(&[0., 2.], &NO).unwrap().0;
        let vl = $j
            .import_f64(&[0., 0., 2., 2., 0., 0., 2., 2.], &NO)
            .unwrap()
            .0;
        let $left = $j
            .bind_native_mna_drive_program_v3(&$st, &ol, &tl, &vl, &NO)
            .unwrap()
            .0;
        let or = $j.import_u64(&[4, 5, 6, 7], &NO).unwrap().0;
        let tr = $j.import_f64(&[0., 2.], &NO).unwrap().0;
        let vr = $j
            .import_f64(&[0., 0., -0., -0., 6., 4., -0., -0.], &NO)
            .unwrap()
            .0;
        let $right = $j
            .bind_native_mna_drive_program_v3(&$st, &or, &tr, &vr, &NO)
            .unwrap()
            .0;
        let $g = $j.import_f64(&[0.; 2], &NO).unwrap().0;
    };
}
struct Probe;
impl Drop for Probe {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| *p.borrow_mut() = None);
        TEST_MNA_DRIVEN_ENDPOINT_PROBE.with(|p| *p.borrow_mut() = None);
        TEST_MNA_DRIVE_PWL_BRACKET_PROBE.with(|p| *p.borrow_mut() = None);
        TEST_MNA_DRIVE_SAMPLE_PROBE.with(|p| *p.borrow_mut() = None);
    }
}
type Pull<'j> = NativeMnaDrivenGeneralTimedEventPullV1<'j>;
type EC = NativeMnaDrivenGeneralEventAcceptanceCauseV1;
#[derive(Clone, Copy)]
enum Cut {
    None,
    Selector,
    SelectorSeal,
    LookupBefore,
    LookupPaid,
    LookupRead,
    LookupSeal,
    Sample,
    Correction,
    Solve,
    Terminal,
    Publish,
}
#[inline(never)]
fn lane(cut: Cut) {
    let l = lim();
    let (c, mut permit) = create_native_mna_driven_general_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, st, left, right, g);
    let (lp, nl) = policies();
    let times = j.import_f64(&[0., 1., 1., 2.], &NO).unwrap().0;
    let tags = j.import_u64(&[0, 1, 3, 1], &NO).unwrap().0;
    let (schedule, _) = j
        .bind_native_mna_driven_general_timed_event_roster_schedule_v1(&permit, &times, &tags, &NO)
        .unwrap();
    let rows = [NativeMnaDrivenTimedEventRosterRowV1 {
        schedule_ordinal: 2,
        right_program: &right,
    }];
    let (roster, _) = j
        .bind_native_mna_driven_general_timed_event_roster_v1(
            &permit, &schedule, &st, &left, &rows, &NO,
        )
        .unwrap();
    let (mut cur, _) = j
        .start_native_mna_driven_general_timed_event_roster_v1(
            &mut permit,
            &roster,
            &g,
            lp,
            nl,
            &NO,
        )
        .unwrap();
    assert!(matches!(
        j.pull_native_mna_driven_general_timed_event_roster_v1(
            &mut permit,
            &mut cur,
            None,
            lp,
            nl,
            &NO
        )
        .unwrap()
        .outcome,
        Pull::Advanced { .. }
    ));
    let current = cur.current_descriptor();
    let older = cur.older_descriptor();
    let b = c.snapshot().unwrap();
    let rpd = right.descriptor();
    let lpd = left.descriptor();
    let po = cur.current_values().owner_id();
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    let cc = c.clone();
    let hit = Rc::new(Cell::new(
        None::<(ResourceContextSnapshotV1, Option<WorkPrepayReceiptV1>)>,
    ));
    let h = hit.clone();
    let done = Rc::new(RefCell::new(Vec::<bool>::new()));
    let tr = done.clone();
    let selection = Rc::new(Cell::new(0));
    let ss = selection.clone();
    let binds = Rc::new(Cell::new(0));
    let bb = binds.clone();
    let rows_seen = Rc::new(Cell::new(0));
    let rr = rows_seen.clone();
    let samples = Rc::new(Cell::new(0));
    let sa = samples.clone();
    let publish = Rc::new(Cell::new(None::<ResourceContextSnapshotV1>));
    let pp = publish.clone();
    let seen = Rc::new(Cell::new(None::<(NativeMnaDrivePwlDescriptorV1, usize)>));
    let sp = seen.clone();
    let phases = Rc::new(Cell::new([0u64; 3]));
    let ph = phases.clone();
    TEST_MNA_DRIVEN_ENDPOINT_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |o| {
            let NativeMnaDrivePwlDescriptorV1::Interpolated(d) = *o.sample else {
                panic!("right interior")
            };
            assert_eq!(d.program, rpd);
            assert_eq!(d.target_time_bits, 1f64.to_bits());
            assert_eq!(&o.row[..2], &[3., 2.]);
            assert_eq!(o.row[2].to_bits(), (-0f64).to_bits());
            assert_eq!(o.row[3].to_bits(), (-0f64).to_bits());
            let now = (*o.sample, o.row.as_ptr() as usize);
            if let Some(old) = sp.get() {
                assert_eq!(old, now);
            } else {
                sp.set(Some(now));
            }
            let mut v = ph.get();
            v[match o.phase {
                NativeMnaDrivenEndpointPhaseV1::EvaluationBound => 0,
                NativeMnaDrivenEndpointPhaseV1::ConvergedTerminal => 1,
                NativeMnaDrivenEndpointPhaseV1::PhysicalBound => 2,
            }] += 1;
            ph.set(v);
        }))
    });
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            let (sel, w) = match pt {
                TestPoint::MnaScheduleAfterAuthorization {
                    stage: NativeMnaDrivenScheduleStageV1::Select,
                    ordinal,
                    work,
                } => {
                    assert_eq!(ordinal, 2);
                    assert_eq!(work.authorized, 16);
                    ss.set(ss.get() + 1);
                    (matches!(cut, Cut::Selector), Some(work))
                }
                TestPoint::MnaScheduleBeforeSeal {
                    stage: NativeMnaDrivenScheduleStageV1::Select,
                } => (matches!(cut, Cut::SelectorSeal), None),
                TestPoint::MnaTimedEventRosterBeforeAction {
                    stage: RS::Select,
                    row_index: Some(0),
                    cost: 64,
                    work,
                } => {
                    assert_eq!(work.authorized, 0);
                    (matches!(cut, Cut::LookupBefore), Some(work))
                }
                TestPoint::MnaTimedEventRosterAfterAction {
                    stage: RS::Select,
                    row_index: Some(0),
                    cost: 64,
                    work,
                } => {
                    assert_eq!((work.authorized, work.prepaid), (64, 64));
                    (matches!(cut, Cut::LookupPaid), Some(work))
                }
                TestPoint::MnaTimedEventRosterAfterRowRead {
                    stage: RS::Select,
                    row_index: 0,
                    schedule_ordinal: 2,
                } => {
                    rr.set(rr.get() + 1);
                    (matches!(cut, Cut::LookupRead), None)
                }
                TestPoint::MnaTimedEventRosterBeforeSeal {
                    stage: RS::Select,
                    work,
                } => (matches!(cut, Cut::LookupSeal), Some(work)),
                TestPoint::MnaDrivenEventAcceptanceAfterBind {
                    old_program_owner_ids,
                    right_program_owner_ids,
                    previous_lineage_id,
                    previous_owner_id,
                    guess_owner_id,
                    ..
                } => {
                    assert_eq!(old_program_owner_ids, lpd.drive_owner_ids);
                    assert_eq!(right_program_owner_ids, rpd.drive_owner_ids);
                    assert_eq!(previous_lineage_id, 2);
                    assert_eq!(previous_owner_id, po);
                    assert_eq!(guess_owner_id, po);
                    bb.set(bb.get() + 1);
                    (false, None)
                }
                TestPoint::MnaDrivePwlAfterInterpolateAction { index, cost, work } => {
                    assert_eq!(cost, 512);
                    sa.set(sa.get() + 1);
                    (index == 0 && matches!(cut, Cut::Sample), Some(work))
                }
                TestPoint::NativeCscLuAfterAction {
                    stage, cost, work, ..
                } => {
                    let v = tr.borrow();
                    (
                        match cut {
                            Cut::Correction => v.is_empty() && stage == St::PivotScan && cost == 8,
                            Cut::Solve => {
                                v.as_slice() == [true] && stage == St::Forward && cost == 8
                            }
                            Cut::Terminal => {
                                v.as_slice() == [true, false] && stage == St::PivotScan && cost == 8
                            }
                            _ => false,
                        },
                        Some(work),
                    )
                }
                TestPoint::NativeCscLuBeforeCommit { factor, .. } => {
                    tr.borrow_mut().push(factor);
                    (false, None)
                }
                TestPoint::MnaInitialAcceptanceBeforeFinalAdmission { lineage_id, .. } => {
                    assert_eq!(lineage_id, 3);
                    pp.set(Some(cc.snapshot().unwrap()));
                    (matches!(cut, Cut::Publish), None)
                }
                _ => (false, None),
            };
            if sel {
                assert!(h.get().is_none());
                h.set(Some((cc.snapshot().unwrap(), w)));
                f.store(true, Ordering::SeqCst);
            }
        }))
    });
    let probe = Probe;
    let result = j.pull_native_mna_driven_general_timed_event_roster_v1(
        &mut permit,
        &mut cur,
        None,
        lp,
        nl,
        &flag,
    );
    drop(probe);
    if matches!(cut, Cut::None) {
        let r = result.unwrap();
        assert_eq!(r.selection.unwrap().work.authorized, 64);
        let Pull::Event {
            selection: s,
            acceptance,
            previous,
            retired,
        } = r.outcome
        else {
            panic!("one real Event")
        };
        assert_eq!(s.ordinal, 2);
        assert_eq!(selection.get(), 1);
        assert_eq!(rows_seen.get(), 1);
        assert_eq!(binds.get(), 1);
        assert_eq!(samples.get(), 4);
        assert_eq!(done.borrow().as_slice(), &[true, false, true]);
        assert_eq!(phases.get(), [2, 1, 1]);
        assert_eq!(previous.descriptor(), current);
        assert_eq!(retired.unwrap().descriptor(), older.unwrap());
        assert_eq!(acceptance.previous_program, lpd);
        let ss = match acceptance.acceptance.acceptance.sample {
            NativeMnaDrivePwlReceiptV1::Interpolated(s) => {
                NativeMnaDrivePwlDescriptorV1::Interpolated(s.descriptor)
            }
            _ => panic!("actual right sample"),
        };
        assert_eq!(seen.get().unwrap().0, ss);
        let at = publish.get().expect("actual final admission");
        assert_eq!(at.pending_bytes, b.pending_bytes);
        assert_eq!(at.live_reservations, b.live_reservations);
        assert_eq!(at.committed_bytes, b.committed_bytes + 16);
        assert_eq!(at.live_owners, b.live_owners + 1);
        assert_eq!(cur.current_as_slice(), &[1.; 2]);
        assert_eq!(cur.current_descriptor().state.lineage_id, 3);
        assert_eq!(cur.active_program(), rpd);
        assert!(cur.older_descriptor().is_none());
        drop(previous);
        return;
    }
    let e = match result {
        Ok(_) => panic!("no cancelled cursor commit"),
        Err(e) => e,
    };
    let (at, w) = hit.get().expect("actual paid boundary");
    let a = c.snapshot().unwrap();
    clean(b, a);
    assert_eq!(a.work_spent, at.work_spent);
    assert_eq!(cur.current_descriptor(), current);
    assert_eq!(cur.active_program(), lpd);
    assert_eq!(cur.older_descriptor(), older);
    assert_eq!(selection.get(), 1);
    if matches!(cut, Cut::Selector | Cut::SelectorSeal) {
        let RE::Timed {
            selection: None,
            error: C::Schedule { error },
        } = e
        else {
            panic!("actual selected refusal")
        };
        assert_eq!(
            error.stage,
            if matches!(cut, Cut::Selector) {
                NativeMnaDrivenScheduleStageV1::Select
            } else {
                NativeMnaDrivenScheduleStageV1::Seal
            }
        );
        assert_eq!(a.work_spent - b.work_spent, 16);
        assert_eq!(binds.get(), 0);
        assert_eq!(samples.get(), 0);
        assert!(done.borrow().is_empty());
    } else if matches!(
        cut,
        Cut::LookupBefore | Cut::LookupPaid | Cut::LookupRead | Cut::LookupSeal
    ) {
        let RE::Select {
            schedule_selection,
            active_work: Some(w),
            cause: NativeMnaDrivenTimedEventRosterCauseV1::Ledger { error },
        } = e
        else {
            panic!("actual paid roster refusal")
        };
        assert_eq!(error.code, ResourceLedgerCodeV1::Cancelled);
        assert_eq!(schedule_selection.ordinal, 2);
        assert_eq!(
            w.authorized,
            if matches!(cut, Cut::LookupBefore) {
                0
            } else {
                64
            }
        );
        assert_eq!(a.work_spent - b.work_spent, 16 + w.prepaid);
        assert_eq!(
            rows_seen.get(),
            if matches!(cut, Cut::LookupRead | Cut::LookupSeal) {
                1
            } else {
                0
            }
        );
        assert_eq!(binds.get(), 0);
        assert_eq!(samples.get(), 0);
    } else {
        assert_eq!(rows_seen.get(), 1);
        assert_eq!(binds.get(), 1);
        let RE::Timed {
            selection: Some(rs),
            error: C::Event { selection, error },
        } = e
        else {
            panic!("actual selected lower refusal")
        };
        assert_eq!(rs.right_program, rpd);
        assert_eq!(rs.work.authorized, 64);
        assert_eq!(selection.ordinal, 2);
        assert_eq!(selection.work.authorized, 16);
        match cut {
            Cut::Sample => {
                assert_eq!(samples.get(), 1);
                assert!(error.directions.last_completed.is_none());
                let EC::Lower(NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                    error:
                        NativeMnaDrivenAcceptanceErrorV1::Sample {
                            error: NativeMnaDrivePwlErrorV1::Interpolation(e),
                            ..
                        },
                }) = error.cause
                else {
                    panic!("actual sample cancel")
                };
                assert_eq!(e.initialized_values, 0);
                assert_eq!(e.interpolation_work, w.unwrap());
            }
            Cut::Correction | Cut::Solve => {
                assert_eq!(samples.get(), 4);
                assert!(
                    error.directions.last_completed.is_none()
                        && error.gauge.is_none()
                        && error.terminal_factor.is_none()
                );
                let EC::Direction {
                    sample, progress, ..
                } = error.cause
                else {
                    panic!("actual direction cancel")
                };
                assert!(
                    matches!(sample,NativeMnaDrivePwlReceiptV1::Interpolated(r)if r.descriptor.program==rpd)
                );
                let e = match progress.cause {
                    DC::Factor(e) => e,
                    DC::Solve(e) => e,
                    _ => panic!("actual LU cancel"),
                };
                assert_eq!(e.work, w.unwrap());
            }
            Cut::Terminal => {
                assert_eq!(samples.get(), 4);
                assert!(
                    error.directions.last_completed.is_some()
                        && error.canonical.is_some()
                        && error.gauge.is_some()
                        && error.terminal_factor.is_none()
                );
                let EC::Diagnostic {
                    sample,
                    cause: D::Factor(e),
                    ..
                } = error.cause
                else {
                    panic!("actual terminal cancel")
                };
                assert!(
                    matches!(sample,NativeMnaDrivePwlReceiptV1::Interpolated(r)if r.descriptor.program==rpd)
                );
                assert_eq!(e.work, w.unwrap());
            }
            Cut::Publish => {
                assert_eq!(samples.get(), 4);
                assert!(
                    error.terminal_factor.is_some() && error.directions.last_completed.is_some()
                );
                assert_eq!(at.pending_bytes, b.pending_bytes);
                assert_eq!(at.committed_bytes, b.committed_bytes + 16);
                let EC::Lower(NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                    error:
                        NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                            error,
                            sample: Some(s),
                        },
                }) = error.cause
                else {
                    panic!("actual publish cancel")
                };
                assert!(
                    matches!(s,NativeMnaDrivePwlReceiptV1::Interpolated(r)if r.descriptor.program==rpd)
                );
                assert_eq!(error.stage, NativeMnaInitialAcceptanceStageV1::Publish);
            }
            _ => panic!("unexpected cut"),
        }
    }
    flag.store(false, Ordering::SeqCst);
    let Pull::Event {
        previous, retired, ..
    } = j
        .pull_native_mna_driven_general_timed_event_roster_v1(
            &mut permit,
            &mut cur,
            None,
            lp,
            nl,
            &flag,
        )
        .unwrap()
        .outcome
    else {
        panic!("real retry event")
    };
    assert_eq!(previous.descriptor(), current);
    assert_eq!(retired.unwrap().descriptor(), older.unwrap());
    assert_eq!(cur.current_descriptor().state.lineage_id, 3);
    assert_eq!(cur.active_program(), rpd);
    assert_eq!(cur.current_as_slice(), &[1.; 2]);
    drop(previous);
    let event = cur.current_descriptor();
    let before = c.snapshot().unwrap();
    flag.store(true, Ordering::SeqCst);
    let e = match j.pull_native_mna_driven_general_timed_event_roster_v1(
        &mut permit,
        &mut cur,
        None,
        lp,
        nl,
        &flag,
    ) {
        Ok(_) => panic!("no next cancelled operation"),
        Err(e) => e,
    };
    assert!(matches!(
        e,
        RE::Timed {
            selection: None,
            error: C::Schedule { .. }
        }
    ));
    assert_eq!(c.snapshot().unwrap(), before);
    assert_eq!(cur.current_descriptor(), event);
}
#[test]
fn n6a6_r_private_actual_single_selector_right_sample_and_cancel() {
    for cut in [
        Cut::None,
        Cut::Selector,
        Cut::SelectorSeal,
        Cut::LookupBefore,
        Cut::LookupPaid,
        Cut::LookupRead,
        Cut::LookupSeal,
        Cut::Sample,
        Cut::Correction,
        Cut::Solve,
        Cut::Terminal,
        Cut::Publish,
    ] {
        lane(cut);
    }
}
