//! Actual OpenGate phase authority/partial CSC/publish boundaries, precode.
use super::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
type C = NativeMnaDrivenOpenEventAcceptanceCauseV1;
type D = NativeMnaOpenDiagnosticCauseV1;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
fn lim() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 8 << 20,
        work_credits: 10_000_000,
        payload_bytes: 1 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 1,
        owners: 64,
        pins: 96,
        reservations: 32,
        metadata_bytes: 3_000_000,
    }
}
fn pol() -> (GmresPolicyV1, NativeMnaNonlinearPolicyV1) {
    (
        GmresPolicyV1 {
            restart: 1,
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
#[derive(Clone, Copy, Default)]
struct Baseline {
    total: u128,
    canonical_prefix: u128,
    canonical: u128,
}
#[derive(Clone, Copy)]
enum Cut {
    None,
    Hook(u8),
    AfterBind,
    SampleAction,
    CscBeforeChunk,
    CscBeforeData,
    CscRead,
    CscBeforeView,
    CanonicalFloor(Baseline),
    PublishOneShort(Baseline),
}
#[inline(never)]
fn lane(cut: Cut, corrected: bool) -> Baseline {
    let l = lim();
    let (c, mut permit) = create_native_mna_driven_open_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let t = j
        .import_u64(&[10, 0, 1, X, X, 10, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[1., -0.], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j
        .import_f64(&[if corrected { 1. } else { 0. }], &NO)
        .unwrap()
        .0;
    let ord = j.import_u64(&[1], &NO).unwrap().0;
    let knots = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let vals = j.import_f64(&[-0., -0.], &NO).unwrap().0;
    let (program, _) = j
        .bind_native_mna_drive_program_v3(&st, &ord, &knots, &vals, &NO)
        .unwrap();
    let program_descriptor = program.descriptor();
    let left_values = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let (left, _) = j
        .bind_native_mna_drive_program_v3(&st, &ord, &knots, &left_values, &NO)
        .unwrap();
    let x0 = j.import_f64(&[0.], &NO).unwrap().0;
    let (g0, n0) = pol();
    let times = j.import_f64(&[0., 1., 1.], &NO).unwrap().0;
    let methods = j.import_u64(&[0, 1, 3], &NO).unwrap().0;
    let (plan, _) = j
        .bind_native_mna_driven_open_timed_schedule_v1(permit.timed_mut(), &times, &methods, &NO)
        .unwrap();
    let rows = [NativeMnaDrivenTimedEventRosterRowV1 {
        schedule_ordinal: 2,
        right_program: &program,
    }];
    let (roster, _) = j
        .bind_native_mna_driven_open_timed_event_roster_v1(&permit, &plan, &st, &left, &rows, &NO)
        .unwrap();
    let (mut cursor, _) = j
        .start_native_mna_driven_open_timed_event_roster_v1(&mut permit, &roster, &x0, g0, n0, &NO)
        .unwrap();
    let advanced = j
        .pull_native_mna_driven_open_timed_event_roster_v1(
            &mut permit,
            &mut cursor,
            Some(&x0),
            g0,
            n0,
            &NO,
        )
        .unwrap();
    assert!(matches!(
        advanced.outcome,
        NativeMnaDrivenOpenTimedEventPullV1::Advanced { .. }
    ));
    drop(advanced);
    let previous_desc = cursor.current_descriptor();
    let previous_ptr = cursor.current_as_slice().as_ptr();
    let older_desc = cursor.older_descriptor();
    let older_ptr = cursor.older_as_slice().unwrap().as_ptr();
    let left_desc = left.descriptor();
    let structure_desc = st.receipt();
    let guess_id = x.owner_id();
    let previous_id = cursor.current_values().owner_id();
    let (gm, nl) = pol();
    let cap = match cut {
        Cut::CanonicalFloor(b) => Some(b.canonical_prefix + b.canonical - 1),
        Cut::PublishOneShort(b) => Some(b.total - 1),
        _ => None,
    };
    if let Some(w) = cap {
        j.debit_work(l.work_credits - j.snapshot().unwrap().work_spent - w, &NO)
            .unwrap();
    }
    let base = c.snapshot().unwrap();
    let before = live(&c);
    let cc = c.clone();
    let f = Arc::new(AtomicBool::new(false));
    let fc = f.clone();
    let hit = Rc::new(Cell::new(None::<ResourceContextSnapshotV1>));
    let hc = hit.clone();
    let stages = Rc::new(RefCell::new(Vec::<u8>::new()));
    let sc = stages.clone();
    let canonical_active = Rc::new(Cell::new(false));
    let ca = canonical_active.clone();
    let paid = Rc::new(Cell::new(0u128));
    let pd = paid.clone();
    let reads = Rc::new(Cell::new(0u64));
    let rd = reads.clone();
    let cp = Rc::new(Cell::new(0u128));
    let cpc = cp.clone();
    let actual_desc = Rc::new(Cell::new(None::<NativeMnaEvaluationDescriptorV1>));
    let dc = actual_desc.clone();
    let actual_matrix = Rc::new(Cell::new(None::<NativeCscDescriptorV1>));
    let mc = actual_matrix.clone();
    let sample_desc = Rc::new(Cell::new(None::<NativeMnaDrivePwlDescriptorV1>));
    let sample_ptr = Rc::new(Cell::new(None::<usize>));
    let phase_counts = Rc::new(Cell::new([0u64; 3]));
    let sd = sample_desc.clone();
    let sp = sample_ptr.clone();
    let pc = phase_counts.clone();
    TEST_MNA_DRIVEN_ENDPOINT_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |o| {
            let NativeMnaDrivePwlDescriptorV1::Interpolated(d) = *o.sample else {
                panic!("actual interpolated row")
            };
            assert_eq!(d.program, program_descriptor);
            assert_eq!(d.target_time_bits, 1f64.to_bits());
            assert_eq!(d.actual_capacity_bytes, 8);
            assert_eq!(o.ordinals, &[1]);
            assert_eq!(o.row.len(), 1);
            assert_eq!(o.row[0].to_bits(), (-0f64).to_bits());
            match sd.get() {
                None => {
                    sd.set(Some(*o.sample));
                    sp.set(Some(o.row.as_ptr() as usize));
                }
                Some(old) => {
                    assert_eq!(old, *o.sample);
                    assert_eq!(sp.get(), Some(o.row.as_ptr() as usize));
                }
            }
            let mut counts = pc.get();
            counts[match o.phase {
                NativeMnaDrivenEndpointPhaseV1::EvaluationBound => 0,
                NativeMnaDrivenEndpointPhaseV1::ConvergedTerminal => 1,
                NativeMnaDrivenEndpointPhaseV1::PhysicalBound => 2,
            }] += 1;
            pc.set(counts);
        }));
    });
    let sample_actions = Rc::new(Cell::new(0u64));
    let sa = sample_actions.clone();
    let sample_values = Rc::new(Cell::new(0u64));
    let sv = sample_values.clone();
    let bind_hits = Rc::new(Cell::new(0u64));
    let bh = bind_hits.clone();
    let selected = Rc::new(Cell::new(0u32));
    let selected_hook = selected.clone();
    let lookup_hits = Rc::new(Cell::new(0u32));
    let lookup_hook = lookup_hits.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            let mut cut_now = false;
            let marker = match pt {
                TestPoint::MnaTimedEventRosterAfterRowRead {
                    stage: NativeMnaDrivenTimedEventRosterStageV1::Select,
                    row_index: 0,
                    schedule_ordinal: 2,
                } => {
                    lookup_hook.set(lookup_hook.get() + 1);
                    None
                }
                TestPoint::MnaScheduleAfterAuthorization {
                    stage: NativeMnaDrivenScheduleStageV1::Select,
                    ordinal: 2,
                    work,
                } => {
                    assert_eq!(work.authorized, 16);
                    selected_hook.set(selected_hook.get() + 1);
                    None
                }
                TestPoint::MnaDrivenEventAcceptanceAfterBind {
                    old_program_owner_ids,
                    right_program_owner_ids,
                    structure_owner_ids,
                    branch_kind_owner_id,
                    guess_owner_id,
                    previous_lineage_id,
                    previous_owner_id,
                } => {
                    assert_eq!(old_program_owner_ids, left_desc.drive_owner_ids);
                    assert_eq!(right_program_owner_ids, program_descriptor.drive_owner_ids);
                    assert_eq!(structure_owner_ids, structure_desc.owner_ids);
                    assert_eq!(branch_kind_owner_id, structure_desc.branch_kind_owner_id);
                    assert_eq!(guess_owner_id, guess_id);
                    assert_eq!(previous_lineage_id, 2);
                    assert_eq!(previous_owner_id, previous_id);
                    bh.set(bh.get() + 1);
                    cut_now = matches!(cut, Cut::AfterBind);
                    None
                }
                TestPoint::MnaDrivePwlAfterInterpolateAction {
                    index: 0,
                    cost: 512,
                    work,
                } => {
                    assert_eq!(work.authorized, 512);
                    sa.set(sa.get() + 1);
                    cut_now = matches!(cut, Cut::SampleAction);
                    None
                }
                TestPoint::MnaDrivePwlAfterInterpolateValue {
                    index: 0,
                    result_bits,
                    initialized: 1,
                    ..
                } => {
                    assert_eq!(result_bits, (-0f64).to_bits());
                    sv.set(sv.get() + 1);
                    None
                }
                TestPoint::NativeMnaOpenBeforeGauge { descriptor } => {
                    dc.set(Some(descriptor));
                    Some(0)
                }
                TestPoint::NativeMnaOpenAfterGauge { outcome } => {
                    assert!(matches!(
                        outcome,
                        NativeMnaVoltageGaugeOutcomeV1::Referenced { .. }
                    ));
                    Some(1)
                }
                TestPoint::NativeMnaOpenBeforeCanonical { descriptor } => {
                    assert_eq!(dc.get(), Some(descriptor));
                    ca.set(true);
                    cpc.set(cc.snapshot().unwrap().work_spent - base.work_spent);
                    Some(2)
                }
                TestPoint::NativeMnaOpenAfterCanonical { matrix, prepaid } => {
                    ca.set(false);
                    mc.set(Some(matrix));
                    assert_eq!(prepaid, pd.get());
                    let d = dc.get().unwrap();
                    assert_eq!(
                        [matrix.ptr_owner, matrix.row_owner],
                        d.numeric_coordinate_owner_ids
                    );
                    assert_eq!(matrix.value_owner, d.output_owner_ids[2]);
                    Some(3)
                }
                TestPoint::NativeMnaOpenBeforeRank { matrix } => {
                    assert_eq!(mc.get(), Some(matrix));
                    Some(4)
                }
                TestPoint::NativeMnaOpenAfterRank { outcome } => {
                    assert!(matches!(outcome, NativeCscRankOutcomeV1::Proven { .. }));
                    Some(5)
                }
                TestPoint::NativeMnaOpenBeforePhysical { descriptor } => {
                    assert_eq!(dc.get(), Some(descriptor));
                    Some(6)
                }
                TestPoint::NativeMnaOpenAfterPhysical { passed, owner_id } => {
                    assert_eq!(passed, !matches!(cut, Cut::Hook(5 | 6)));
                    assert_eq!(owner_id, dc.get().unwrap().x_owner_id);
                    Some(7)
                }
                TestPoint::MnaInitialAcceptanceBeforeRepin { owner_id } => {
                    assert!(!corrected);
                    assert_eq!(owner_id, dc.get().unwrap().x_owner_id);
                    Some(8)
                }
                TestPoint::MnaInitialAcceptanceAfterMove { owner_id, .. } => {
                    assert!(corrected);
                    assert_eq!(owner_id, dc.get().unwrap().x_owner_id);
                    Some(8)
                }
                TestPoint::MnaInitialAcceptanceBeforeFinalAdmission {
                    lineage_id,
                    owner_id,
                } => {
                    assert_eq!(lineage_id, 3);
                    let now = live(&cc);
                    // Existing real final admission only sees accepted x;
                    // temporary interpolation owner and all evaluation pins gone.
                    assert_eq!(now.0, before.0 + 8 * u64::from(corrected));
                    assert_eq!(now.2, before.2 + u32::from(corrected));
                    assert_eq!(now.3, before.3 + u32::from(corrected));
                    assert_eq!(owner_id, dc.get().unwrap().x_owner_id);
                    Some(9)
                }
                TestPoint::CscBeforeChunk { .. } if ca.get() => {
                    cut_now = matches!(cut, Cut::CscBeforeChunk);
                    None
                }
                TestPoint::CscBeforeData { work, .. } if ca.get() => {
                    pd.set(pd.get() + work);
                    cut_now = matches!(cut, Cut::CscBeforeData);
                    None
                }
                TestPoint::CscActualRead { .. } if ca.get() => {
                    rd.set(rd.get() + 1);
                    cut_now = matches!(cut, Cut::CscRead);
                    None
                }
                TestPoint::CscBeforeView if ca.get() => {
                    cut_now = matches!(cut, Cut::CscBeforeView);
                    None
                }
                _ => None,
            };
            if let Some(k) = marker {
                sc.borrow_mut().push(k);
                cut_now |= matches!(cut,Cut::Hook(i)if k==i);
            }
            if cut_now && hc.get().is_none() {
                hc.set(Some(cc.snapshot().unwrap()));
                fc.store(true, Ordering::SeqCst);
            }
        }))
    });
    let result = j.pull_native_mna_driven_open_timed_event_roster_v1(
        &mut permit,
        &mut cursor,
        Some(&x),
        gm,
        nl,
        &f,
    );
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    TEST_MNA_DRIVEN_ENDPOINT_PROBE.with(|q| *q.borrow_mut() = None);
    assert_eq!(selected.get(), 1);
    assert_eq!(lookup_hits.get(), 1);
    assert_eq!(bind_hits.get(), 1);
    assert_eq!(
        sample_actions.get(),
        u64::from(!matches!(cut, Cut::AfterBind))
    );

    assert_eq!(
        sample_values.get(),
        u64::from(!matches!(cut, Cut::SampleAction | Cut::AfterBind))
    );
    let after = c.snapshot().unwrap();
    let trace = stages.borrow();
    if matches!(cut, Cut::None) {
        let roster_result = result.unwrap();
        let ls = roster_result.selection.unwrap();
        assert_eq!(ls.row_index, 0);
        assert_eq!(ls.work.authorized, 64);
        assert_eq!(ls.right_program, program_descriptor);
        let NativeMnaDrivenOpenTimedEventPullV1::Event {
            selection,
            acceptance: r,
            previous,
            retired,
        } = roster_result.outcome
        else {
            panic!("actual timed Event")
        };
        assert_eq!(selection.ordinal, 2);
        assert_eq!(selection.work.authorized, 16);
        assert_eq!(previous.descriptor(), previous_desc);
        assert_eq!(previous.as_slice().as_ptr(), previous_ptr);
        assert_eq!(retired.as_ref().unwrap().descriptor(), older_desc.unwrap());
        assert_eq!(retired.as_ref().unwrap().as_slice().as_ptr(), older_ptr);
        assert!(cursor.older_descriptor().is_none());
        assert_eq!(cursor.active_program(), program_descriptor);
        let tok = &cursor;
        assert_eq!(r.previous_program, left_desc);
        let r = r.acceptance;
        assert_eq!(r.previous_lineage_id, Some(2));
        assert_eq!(r.older_lineage_id, None);
        assert_eq!(&*trace, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(phase_counts.get(), [if corrected { 2 } else { 1 }, 1, 1]);
        assert!(
            matches!(r.acceptance.sample,NativeMnaDrivePwlReceiptV1::Interpolated(s)if sample_desc.get()==Some(NativeMnaDrivePwlDescriptorV1::Interpolated(s.descriptor)))
        );
        assert_eq!(r.gauge.descriptor, actual_desc.get().unwrap());
        assert_eq!(r.canonical.matrix, actual_matrix.get().unwrap());
        assert_eq!(r.rank.matrix, r.canonical.matrix);
        assert_eq!(r.canonical.prepaid, paid.get());
        assert_eq!(r.canonical.prepaid, 9);
        assert_eq!(
            r.acceptance.acceptance.nonlinear.final_eval_descriptor,
            r.gauge.descriptor
        );
        assert_eq!(
            r.acceptance.acceptance.physical.descriptor,
            r.gauge.descriptor
        );
        assert_eq!(tok.current_descriptor().state.lineage_id, 3);
        assert_eq!(tok.current_as_slice(), &[0.]);
        if corrected {
            assert_ne!(tok.current_values().owner_id(), x.owner_id());
            assert_eq!(
                r.acceptance.acceptance.disposition,
                NativeMnaInitialAcceptanceDispositionV1::MovedCorrected
            );
        } else {
            assert_eq!(tok.current_values().owner_id(), x.owner_id());
            assert_eq!(
                r.acceptance.acceptance.disposition,
                NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
            );
        }
        drop(previous);
        drop(retired);
        drop(cursor);
        assert_eq!(live(&c), before);
        return Baseline {
            total: after.work_spent - base.work_spent,
            canonical_prefix: cp.get(),
            canonical: paid.get(),
        };
    }
    let NativeMnaDrivenOpenTimedEventRosterErrorV1::Timed {
        selection: Some(ls),
        error:
            NativeMnaDrivenOpenTimedEventErrorV1::Event {
                selection,
                error: e,
            },
    } = result.unwrap_err()
    else {
        panic!("actual lower Event failure")
    };
    assert_eq!(selection.ordinal, 2);
    assert_eq!(selection.work.authorized, 16);
    assert_eq!(ls.row_index, 0);
    assert_eq!(ls.work.authorized, 64);
    assert_eq!(ls.right_program, program_descriptor);
    assert_eq!(cursor.active_program(), left_desc);
    assert_eq!(cursor.current_descriptor(), previous_desc);
    assert_eq!(cursor.current_as_slice().as_ptr(), previous_ptr);
    assert_eq!(cursor.older_descriptor(), older_desc);
    assert_eq!(cursor.older_as_slice().unwrap().as_ptr(), older_ptr);
    assert_eq!(live(&c), before);
    assert_eq!(after.health, ResourceLedgerHealthV1::Ready);
    if let Some(at) = hit.get() {
        assert_eq!(after.work_spent, at.work_spent);
    }
    let p = e.diagnostics;
    if let C::Diagnostic {
        completed,
        sample: NativeMnaDrivePwlReceiptV1::Interpolated(sample),
        ..
    } = &e.cause
    {
        assert_eq!(
            sample_desc.get(),
            Some(NativeMnaDrivePwlDescriptorV1::Interpolated(
                sample.descriptor
            ))
        );
        assert!(completed.nonlinear.is_some() && completed.physical.is_none());
    }
    match cut {
        Cut::AfterBind => {
            assert_eq!(p, NativeMnaOpenDiagnosticProgressV1::default());
            assert!(matches!(
                e.cause,
                C::Lower(NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                    error: NativeMnaDrivenAcceptanceErrorV1::Acceptance { sample: None, .. }
                })
            ));
            assert_eq!(phase_counts.get(), [0, 0, 0]);
            assert_eq!(after.work_spent, base.work_spent + 80);
        }
        Cut::SampleAction => {
            assert!(p.gauge.is_none() && p.canonical.is_none() && p.rank.is_none());
            assert_eq!(phase_counts.get(), [0, 0, 0]);
            assert!(
                matches!(e.cause,C::Lower(NativeMnaDrivenEventAcceptanceErrorV1::Lower{error:NativeMnaDrivenAcceptanceErrorV1::Sample{time_validation,error:NativeMnaDrivePwlErrorV1::Interpolation(e)}})if time_validation.authorized==64&&e.stage==NativeMnaDrivePwlStageV1::Initialize&&e.initialized_values==0&&e.interpolation_work.authorized==512&&matches!(e.cause,NativeMnaDrivePwlCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled))
            );
        }
        Cut::Hook(0) => {
            assert!(p.gauge.is_none() && p.canonical.is_none() && p.rank.is_none());
            assert!(matches!(
                e.cause,
                C::Diagnostic {
                    cause: D::Gauge(_),
                    ..
                }
            ));
        }
        Cut::Hook(1 | 2) | Cut::CscBeforeChunk | Cut::CanonicalFloor(_) => {
            assert!(p.gauge.is_some() && p.canonical.is_none() && p.rank.is_none());
            assert!(
                matches!(e.cause,C::Diagnostic{cause:D::Canonical{error:CscErrorV1::Ledger(error),prepaid:0},..}if error.code==if matches!(cut,Cut::CanonicalFloor(_)){ResourceLedgerCodeV1::WorkLimit}else{ResourceLedgerCodeV1::Cancelled})
            );
            assert_eq!(paid.get(), 0);
            assert_eq!(reads.get(), 0);
        }
        Cut::CscBeforeData | Cut::CscRead | Cut::CscBeforeView => {
            assert!(p.gauge.is_some() && p.canonical.is_none() && p.rank.is_none());
            assert!(
                matches!(e.cause,C::Diagnostic{cause:D::Canonical{error:CscErrorV1::Ledger(error),prepaid},..}if error.code==ResourceLedgerCodeV1::Cancelled&&prepaid==paid.get())
            );
            assert!(paid.get() > 0);
            if matches!(cut, Cut::CscBeforeView) {
                assert_eq!(paid.get(), 9);
            }
        }
        Cut::Hook(3 | 4) => {
            assert!(p.gauge.is_some() && p.canonical.is_some() && p.rank.is_none());
            assert!(matches!(
                e.cause,
                C::Diagnostic {
                    cause: D::Rank(_),
                    ..
                }
            ));
        }
        Cut::Hook(5..=9) | Cut::PublishOneShort(_) => {
            assert!(p.gauge.is_some() && p.canonical.is_some() && p.rank.is_some());
            let C::Lower(NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                error:
                    NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                        error: lower,
                        sample: Some(NativeMnaDrivePwlReceiptV1::Interpolated(sample)),
                    },
            }) = e.cause
            else {
                panic!("actual ordinary lower refusal")
            };
            assert_eq!(
                sample_desc.get(),
                Some(NativeMnaDrivePwlDescriptorV1::Interpolated(
                    sample.descriptor
                ))
            );
            if matches!(cut, Cut::Hook(5 | 6)) {
                assert_eq!(lower.stage, NativeMnaInitialAcceptanceStageV1::Physical);
                let NativeMnaInitialAcceptanceCauseV1::Physical(ref physical) = lower.cause else {
                    panic!("actual cancelled physical entry")
                };
                assert!(
                    matches!(&physical.cause, NativeMnaPhysicalAuditCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
                );
                assert_eq!(physical.work, WorkPrepayReceiptV1::default());
                assert!(lower.completed.nonlinear.is_some() && lower.completed.physical.is_none());
                assert_eq!(&*trace, &[0, 1, 2, 3, 4, 5, 6, 7]);
            }
            if matches!(cut, Cut::Hook(9) | Cut::PublishOneShort(_)) {
                assert_eq!(lower.stage, NativeMnaInitialAcceptanceStageV1::Publish);
            }
        }
        _ => unreachable!(),
    }
    if cap.is_none() {
        f.store(false, Ordering::SeqCst);
        let retry = j
            .pull_native_mna_driven_open_timed_event_roster_v1(
                &mut permit,
                &mut cursor,
                Some(&x),
                gm,
                nl,
                &f,
            )
            .unwrap();
        assert!(matches!(
            retry.outcome,
            NativeMnaDrivenOpenTimedEventPullV1::Event { .. }
        ));
        assert_eq!(cursor.current_descriptor().state.lineage_id, 3);
        assert_eq!(cursor.active_program(), program_descriptor);
    }
    Baseline::default()
}
#[test]
fn n5b2e_r_actual_gate_order_and_exact_partial_canonical_and_publication() {
    let base = lane(Cut::None, false);
    lane(Cut::None, true);
    for i in 0..10 {
        lane(Cut::Hook(i), false);
    }
    for cut in [
        Cut::AfterBind,
        Cut::SampleAction,
        Cut::CscBeforeChunk,
        Cut::CscBeforeData,
        Cut::CscRead,
        Cut::CscBeforeView,
        Cut::CanonicalFloor(base),
        Cut::PublishOneShort(base),
    ] {
        lane(cut, false);
    }
}
