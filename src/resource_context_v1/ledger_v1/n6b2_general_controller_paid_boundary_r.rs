//! Independent actual controller and nested general trial cuts.
use super::*;
use std::{
    cell::Cell,
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
const X: u64 = u64::MAX;
static NO: AtomicBool = AtomicBool::new(false);
type CP = NativeMnaGeneralAdaptiveBeControllerPolicyV1;
type C = NativeMnaGeneralAdaptiveBeControllerCauseV1;
type St = NativeMnaAdaptiveBeControllerStageV1;
type Status = NativeMnaAdaptiveBeControllerStatusV1;
type Code = NativeMnaAdaptiveBeControllerCodeV1;
type Counters = NativeMnaAdaptiveBeControllerCountersV1;
type Receipt = NativeMnaGeneralAdaptiveBeControllerAdvanceReceiptV1;
fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 1_000_000_000,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 192,
        pins: 256,
        reservations: 128,
        metadata_bytes: 8_000_000,
    }
}
fn policy() -> CP {
    let lu = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::CertifiedPivots,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: 25,
    };
    CP {
        minimum_h: 0.125,
        initial_h: 0.5,
        maximum_h: 0.5,
        end_time: 0.5,
        max_total_attempts: 8,
        max_consecutive_rejections: 4,
        linear: NativeMnaGeneralLinearPolicyV1 {
            correction: lu,
            terminal: lu,
            solve: NativeCscLuSolvePolicyV1 {
                audit: NativeCscLuAuditV1::ExactComponentwise,
                relative_tolerance_bits: 0,
            },
        },
        nonlinear: NativeMnaNonlinearPolicyV1 {
            direction_profile: NativeMnaDirectionProfileV1::Unprojected,
            tolerance: NativeMnaCorrectionToleranceV1 {
                absolute_v: 0.,
                absolute_a: 0.,
            },
            scales: NativeMnaMeritScaleV1 {
                scale_a: 1.,
                scale_v: 1.,
            },
            initial_damping: 1.,
            minimum_damping: 0.5,
            max_accepted_iterations: 2,
            max_backtracks_per_direction: 0,
        },
        tolerance: NativeMnaAdaptiveBeToleranceV1 {
            absolute_v: 0.25,
            absolute_a: 0.25,
            relative: 0.,
        },
    }
}
fn live(s: ResourceContextSnapshotV1) -> (u64, u64, u32, u32, u32, u64) {
    (
        s.committed_bytes,
        s.pending_bytes,
        s.live_owners,
        s.live_pin_slots,
        s.live_reservations,
        s.payload_spent,
    )
}
macro_rules! setup {
    ($j:ident,$st:ident,$pr:ident,$x:ident,$o:ident,$times:ident) => {
        let t = $j
            .import_u64(
                &[
                    10, 0, 3, X, X, 10, 1, 3, X, X, 3, 0, 3, 1, 3, 3, 1, 3, 0, 3, 3, 0, 3, 2, 3, 3,
                    1, 3, 2, 3, 1, 2, 3, X, X, 0, 2, 3, X, X, 5, 2, 3, X, X,
                ],
                &NO,
            )
            .unwrap()
            .0;
        let p = $j
            .import_f64(&[1., 1., 2., 1., -3., -2., 1., 1., 1., 1.], &NO)
            .unwrap()
            .0;
        let src = $j.bind_native_mna_source_v3(3, &t, &p, &NO).unwrap();
        let $st = $j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let $o = $j.import_u64(&[6], &NO).unwrap().0;
        let $times = $j.import_f64(&[0., 0.5, 1., 2.], &NO).unwrap().0;
        let v = $j.import_f64(&[1., 5., 1., 1.], &NO).unwrap().0;
        let $pr = $j
            .bind_native_mna_drive_program_v3(&$st, &$o, &$times, &v, &NO)
            .unwrap()
            .0;
        let $x = $j.import_f64(&[1., 1., 1., -2., 1.], &NO).unwrap().0;
    };
}
struct ResetProbe;
impl Drop for ResetProbe {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| *p.borrow_mut() = None);
    }
}
#[derive(Clone, Copy)]
enum Cut {
    Phase(St, u8),
    Knot(u8),
    Nested(NativeMnaAdaptiveBeStageV1),
    Lower(u32),
}
#[inline(never)]
fn actual_cut(cut: Cut) {
    let l = limits();
    let (c, mut permit) = create_native_mna_general_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, st, pr, x, o, times);
    let mut policy = policy();
    policy.tolerance.absolute_a = 1.;
    let i = initial_token(&j, &mut permit, &st, &pr, &x, policy);
    let initial_desc = i.descriptor();
    let initial_ptr = i.as_slice().as_ptr();
    let flag = Arc::new(AtomicBool::new(false));
    let base = c.snapshot().unwrap();
    let seen = Rc::new(Cell::new(false));
    let paid = Rc::new(Cell::new(None::<u128>));
    let binds = Rc::new(Cell::new(0u32));
    let later = Rc::new(Cell::new(0u32));
    let s = seen.clone();
    let a = paid.clone();
    let b = binds.clone();
    let f = flag.clone();
    let t = later.clone();
    let install = move || {
        TEST_PROBE.with(|p|{assert!(p.borrow().is_none());*p.borrow_mut()=Some(Box::new(move |point|{
  let hit=match point{
   TestPoint::MnaAdaptiveBeControllerBeforeAction{stage,..}=>matches!(cut,Cut::Phase(st,0) if st==stage),
   TestPoint::MnaAdaptiveBeControllerAfterAction{stage,work,..}=>{
    let h=matches!(cut,Cut::Phase(st,1) if st==stage);if h{a.set(Some(work.authorized));}h
   },
   TestPoint::MnaAdaptiveBeControllerBeforeData{stage,..}=>{
    if f.load(Ordering::SeqCst){t.set(t.get()+1);}
    matches!(cut,Cut::Phase(st,2) if st==stage)
   },
   TestPoint::MnaAdaptiveBeControllerBeforeSeal{stage}=>matches!(cut,Cut::Phase(st,3) if st==stage),
   TestPoint::MnaAdaptiveBeControllerAfterSeal{stage,work}=>{let h=matches!(cut,Cut::Phase(st,4) if st==stage);if h{a.set(Some(work.authorized));}h},
   TestPoint::MnaDriveAfterAction{stage,work,..}=>{let h=matches!(cut,Cut::Knot(0))&&stage==NativeMnaDriveStageV1::NextKnot;if h{a.set(Some(work.authorized));}h},
   TestPoint::MnaDriveAfterSeal{stage,work}=>{let h=matches!(cut,Cut::Knot(1))&&stage==NativeMnaDriveStageV1::NextKnot;if h{a.set(Some(work.authorized));}h},
   TestPoint::MnaDrivenBeAcceptanceAfterBind{guess_owner_id,previous_owner_id,previous_lineage_id,..}=>{
    assert_eq!(guess_owner_id,previous_owner_id);assert_eq!(previous_lineage_id,if b.get()==2{3}else{1});b.set(b.get()+1);false
   },
   TestPoint::NativeCscLuAfterAction{stage,work,..}=>{
    let h=matches!(cut,Cut::Lower(n) if n==b.get()&&stage==NativeCscLuStageV1::PivotScan);
    if h{a.set(Some(work.authorized));}h
   },
   TestPoint::MnaAdaptiveBeAfterAction{stage,index,work,..}=>{let h=matches!(cut,Cut::Nested(st) if st==stage&&(stage!=NativeMnaAdaptiveBeStageV1::Compare||index==Some(1)));if h{a.set(Some(work.authorized));}h},
   _=>false
  };
  if hit&&!s.get(){s.set(true);f.store(true,Ordering::SeqCst);}
 }))})
    };
    if let Cut::Phase(St::Start, at) = cut {
        install();
        start_cut(
            &j,
            &mut permit,
            &st,
            &pr,
            i,
            policy,
            &flag,
            &c,
            base,
            initial_desc,
            initial_ptr,
            at,
            &seen,
            &later,
        );
        return;
    }
    let mut cursor = begin_cursor(&j, &mut permit, &st, &pr, i, policy);
    let before = c.snapshot().unwrap();
    install();
    advance_cut(
        &j,
        &mut permit,
        &st,
        &pr,
        &mut cursor,
        &flag,
        &c,
        before,
        initial_desc,
        initial_ptr,
        cut,
        &seen,
        &paid,
        &binds,
        &later,
    );
    stopped_retry(&j, &mut permit, &st, &pr, &mut cursor, &c);
    next_lineage(
        &j,
        &mut permit,
        &st,
        &pr,
        cursor,
        policy,
        &c,
        before,
        initial_desc,
        cut,
        binds.get(),
    );
}

type Token<'j> = NativeMnaDrivenAcceptedStateV1<'j>;
type Cursor<'j> = NativeMnaGeneralAdaptiveBeControllerV1<'j>;
type Permit = NativeMnaGeneralAdaptiveBeControllerPermitV1;
type Desc = NativeMnaDrivenAcceptedStateDescriptorV1;

#[inline(never)]
fn initial_token<'j>(
    j: &'j JobBudgetV1,
    permit: &mut Permit,
    st: &NativeMnaStructureV1<'j>,
    pr: &NativeMnaDriveProgramV1<'_, 'j>,
    x: &PinnedF64V1<'j>,
    policy: CP,
) -> Token<'j> {
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(
            permit.adaptive_mut().general_mut(),
            st,
            x,
            pr,
            0.,
            policy.linear,
            policy.nonlinear,
            &NO,
        )
        .unwrap();
    i
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn start_cut<'j>(
    j: &'j JobBudgetV1,
    permit: &mut Permit,
    st: &NativeMnaStructureV1<'j>,
    pr: &NativeMnaDriveProgramV1<'_, 'j>,
    i: Token<'j>,
    policy: CP,
    flag: &AtomicBool,
    c: &ResourceContextV1,
    base: ResourceContextSnapshotV1,
    initial_desc: Desc,
    initial_ptr: *const f64,
    at: u8,
    seen: &Cell<bool>,
    later: &Cell<u32>,
) {
    let probe = ResetProbe;
    let (i, e) = j
        .begin_native_mna_general_adaptive_be_controller_v1(permit, st, pr, i, policy, flag)
        .unwrap_err();
    drop(probe);
    assert!(seen.get());
    assert_eq!(e.stage, St::Start);
    assert!(matches!(&e.cause,C::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled));
    assert_eq!(e.completed, Receipt::default());
    assert_eq!(
        e.active_work.unwrap().authorized,
        if at == 0 { 0 } else { 128 }
    );
    assert_eq!(i.descriptor(), initial_desc);
    assert_eq!(i.as_slice().as_ptr(), initial_ptr);
    assert_eq!(live(c.snapshot().unwrap()), live(base));
    assert_eq!(later.get(), 0);
}
#[inline(never)]
fn begin_cursor<'j>(
    j: &'j JobBudgetV1,
    permit: &mut Permit,
    st: &NativeMnaStructureV1<'j>,
    pr: &NativeMnaDriveProgramV1<'_, 'j>,
    i: Token<'j>,
    policy: CP,
) -> Cursor<'j> {
    let (cursor, _) = j
        .begin_native_mna_general_adaptive_be_controller_v1(permit, st, pr, i, policy, &NO)
        .unwrap();
    cursor
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn advance_cut<'j>(
    j: &'j JobBudgetV1,
    permit: &mut Permit,
    st: &NativeMnaStructureV1<'j>,
    pr: &NativeMnaDriveProgramV1<'_, 'j>,
    cursor: &mut Cursor<'j>,
    flag: &AtomicBool,
    c: &ResourceContextV1,
    before: ResourceContextSnapshotV1,
    initial_desc: Desc,
    initial_ptr: *const f64,
    cut: Cut,
    seen: &Cell<bool>,
    paid: &Cell<Option<u128>>,
    binds: &Cell<u32>,
    later: &Cell<u32>,
) {
    let probe = ResetProbe;
    let e = j
        .advance_native_mna_general_adaptive_be_controller_v1(permit, st, pr, cursor, flag)
        .unwrap_err();
    drop(probe);
    assert!(seen.get());
    assert_eq!(later.get(), 0);
    assert_eq!(cursor.current().descriptor(), initial_desc);
    assert_eq!(cursor.current().as_slice().as_ptr(), initial_ptr);
    assert!(cursor.older().is_none());
    assert_eq!(live(c.snapshot().unwrap()), live(before));
    assert_eq!(cursor.counters(), e.completed.counters);
    assert_eq!(cursor.status(), e.completed.status);
    match cut {
        Cut::Phase(stage, at) => {
            assert_eq!(e.stage, stage);
            assert!(
                matches!(&e.cause,C::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            let cost = if stage == St::Grid { 32 } else { 64 };
            assert_eq!(
                e.active_work.unwrap().authorized,
                if at == 0 { 0 } else { cost }
            );
            if stage == St::Decision {
                assert_eq!(cursor.status(), Status::Stopped(Code::DecisionFailure));
                assert_eq!(
                    cursor.counters(),
                    Counters {
                        issued: 1,
                        completed: 1,
                        ..Counters::default()
                    }
                );
                assert!(
                    e.completed
                        .trial
                        .as_ref()
                        .unwrap()
                        .common
                        .publication
                        .is_some()
                );
                assert_eq!(binds.get(), 3);
            } else {
                assert_eq!(cursor.status(), Status::Stopped(Code::ControllerFailure));
                assert_eq!(cursor.counters(), Counters::default());
                assert!(e.completed.trial.is_none());
                assert_eq!(binds.get(), 0);
            }
            assert!(e.completed.decision.is_none());
        }
        Cut::Knot(_) => {
            assert_eq!(e.stage, St::Knot);
            assert!(e.active_work.is_none());
            assert!(
                e.completed.knot.is_none()
                    && e.completed.plan.is_none()
                    && e.completed.trial.is_none()
            );
            assert_eq!(cursor.status(), Status::Stopped(Code::ControllerFailure));
            assert_eq!(cursor.counters(), Counters::default());
            let C::Drive {
                error: NativeMnaDrivePwlErrorV1::Drive(error),
            } = &e.cause
            else {
                panic!("actual knot drive error")
            };
            assert_eq!(error.stage, NativeMnaDriveStageV1::NextKnot);
            assert!(
                matches!(&error.cause,NativeMnaDriveCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            assert_eq!(error.active_work.unwrap().authorized, paid.get().unwrap());
            assert_eq!(binds.get(), 0);
        }
        Cut::Lower(n) => {
            assert_eq!(e.stage, St::Trial);
            assert!(e.active_work.is_none() && e.completed.trial.is_none());
            assert_eq!(cursor.status(), Status::Stopped(Code::LowerFailure));
            assert_eq!(
                cursor.counters(),
                Counters {
                    issued: 1,
                    ..Counters::default()
                }
            );
            let C::Trial { error } = &e.cause else {
                panic!("actual nested N6b1 lower error")
            };
            assert_eq!(
                error.stage,
                [
                    NativeMnaAdaptiveBeStageV1::Coarse,
                    NativeMnaAdaptiveBeStageV1::Midpoint,
                    NativeMnaAdaptiveBeStageV1::Fine
                ][n as usize - 1]
            );
            assert!(error.active_work.is_none());
            for k in 0..3 {
                assert_eq!(error.completed.proofs[k].is_some(), k < n as usize - 1);
                assert_eq!(
                    error.completed.common.steps[k].is_some(),
                    k < n as usize - 1
                );
            }
            let NativeMnaGeneralAdaptiveBeCauseV1::Lower { error } = &error.cause else {
                panic!("actual nested general lower")
            };
            let lu = match &error.cause {
                NativeMnaDrivenGeneralAcceptanceCauseV1::Direction { progress, .. } => {
                    match &progress.cause {
                        NativeMnaGeneralDirectionCauseV1::Factor(e) => e,
                        _ => panic!("actual factor"),
                    }
                }
                NativeMnaDrivenGeneralAcceptanceCauseV1::Diagnostic {
                    cause: NativeMnaGeneralDiagnosticCauseV1::Factor(e),
                    ..
                } => e,
                _ => panic!("actual typed LU failure"),
            };
            assert!(
                matches!(&lu.cause,NativeCscLuCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            assert_eq!(lu.work.authorized, paid.get().unwrap());
            assert_eq!(binds.get(), n);
        }
        Cut::Nested(stage) => {
            assert_eq!(e.stage, St::Trial);
            assert!(e.active_work.is_none() && e.completed.trial.is_none());
            assert_eq!(cursor.status(), Status::Stopped(Code::LowerFailure));
            assert_eq!(
                cursor.counters(),
                Counters {
                    issued: 1,
                    ..Counters::default()
                }
            );
            let C::Trial { error } = &e.cause else {
                panic!("actual nested N6b1 error")
            };
            assert_eq!(error.stage, stage);
            assert!(
                matches!(&error.cause,NativeMnaGeneralAdaptiveBeCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            assert_eq!(error.active_work.unwrap().authorized, paid.get().unwrap());
            assert!(error.completed.proofs.iter().all(Option::is_some));
            assert_eq!(binds.get(), 3);
        }
    }
}
#[inline(never)]
fn stopped_retry<'j>(
    j: &'j JobBudgetV1,
    permit: &mut Permit,
    st: &NativeMnaStructureV1<'j>,
    pr: &NativeMnaDriveProgramV1<'_, 'j>,
    cursor: &mut Cursor<'j>,
    c: &ResourceContextV1,
) {
    // Repeating a stopped valid cursor authenticates but must spend no work.
    let w = c.snapshot().unwrap().work_spent;
    let r = j
        .advance_native_mna_general_adaptive_be_controller_v1(permit, st, pr, cursor, &NO)
        .unwrap();
    assert!(r.knot.is_none() && r.trial.is_none() && r.plan.is_none() && r.decision.is_none());
    assert_eq!(c.snapshot().unwrap().work_spent, w);
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn next_lineage<'j>(
    j: &'j JobBudgetV1,
    permit: &mut Permit,
    st: &NativeMnaStructureV1<'j>,
    pr: &NativeMnaDriveProgramV1<'_, 'j>,
    cursor: Cursor<'j>,
    policy: CP,
    c: &ResourceContextV1,
    before: ResourceContextSnapshotV1,
    initial_desc: Desc,
    cut: Cut,
    binds: u32,
) {
    let (old, older) = cursor.into_states();
    assert!(older.is_none());
    assert_eq!(old.descriptor(), initial_desc);
    let (next, _) = j
        .accept_native_mna_driven_general_be_v1(
            permit.adaptive_mut().general_mut(),
            st,
            old.values(),
            pr,
            &old,
            0.5,
            policy.linear,
            policy.nonlinear,
            &NO,
        )
        .unwrap();
    assert_eq!(
        next.descriptor().state.lineage_id,
        match cut {
            Cut::Lower(n) => 1 + u64::from(n),
            _ =>
                if binds == 3 {
                    5
                } else {
                    2
                },
        }
    );
    drop(next);
    assert_eq!(live(c.snapshot().unwrap()), live(before));
}
#[test]
fn n6b2_r_actual_start_plan_grid_decision_knot_nested_cuts() {
    for st in [St::Start, St::Plan, St::Grid, St::Decision] {
        for at in 0..5 {
            actual_cut(Cut::Phase(st, at));
        }
    }
    for at in 0..2 {
        actual_cut(Cut::Knot(at));
    }
    for st in [
        NativeMnaAdaptiveBeStageV1::Compare,
        NativeMnaAdaptiveBeStageV1::Publish,
    ] {
        actual_cut(Cut::Nested(st));
    }
    for n in 1..=3 {
        actual_cut(Cut::Lower(n));
    }
}
