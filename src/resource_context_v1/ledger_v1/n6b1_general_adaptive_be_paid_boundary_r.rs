//! N6b1 independent actual cancellation and nested general lower boundaries.
use super::*;
use std::{
    cell::Cell,
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
const NA: u64 = u64::MAX;
type LP = NativeMnaGeneralLinearPolicyV1;
type NP = NativeMnaNonlinearPolicyV1;
type C = NativeMnaGeneralAdaptiveBeCauseV1;
type St = NativeMnaAdaptiveBeStageV1;
fn lim() -> ResourceLimitsV1 {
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
        metadata_bytes: 4_000_000,
    }
}
fn policies() -> (LP, NP) {
    let p = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::CertifiedPivots,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: 16,
    };
    (
        LP {
            correction: p,
            terminal: p,
            solve: NativeCscLuSolvePolicyV1 {
                audit: NativeCscLuAuditV1::ExactComponentwise,
                relative_tolerance_bits: 0,
            },
        },
        NP {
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
            max_accepted_iterations: 2,
            max_backtracks_per_direction: 0,
        },
    )
}
fn tol(a: f64) -> NativeMnaAdaptiveBeToleranceV1 {
    NativeMnaAdaptiveBeToleranceV1 {
        absolute_a: a,
        absolute_v: a,
        relative: 0.,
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
                    0, 0, 3, NA, NA, 0, 1, 3, NA, NA, 0, 2, 3, NA, NA, 4, 2, 3, NA, NA, 3, 0, 3, 1,
                    3, 3, 0, 3, 2, 3, 3, 1, 3, 0, 3, 3, 1, 3, 2, 3, 2, 3, 2, NA, NA,
                ],
                &NO,
            )
            .unwrap()
            .0;
        let p = $j
            .import_f64(&[1., 1., 1., 2., 9., 2., -3., 1., -2., 0.], &NO)
            .unwrap()
            .0;
        let source = $j.bind_native_mna_source_v3(3, &t, &p, &NO).unwrap();
        let $st = $j.compile_native_mna_structure_v1(&source, &NO).unwrap();
        let $o = $j.import_u64(&[8], &NO).unwrap().0;
        let $times = $j.import_f64(&[0., 2., 4.], &NO).unwrap().0;
        let v = $j.import_f64(&[0., 0., 0.], &NO).unwrap().0;
        let $pr = $j
            .bind_native_mna_drive_program_v3(&$st, &$o, &$times, &v, &NO)
            .unwrap()
            .0;
        let $x = $j.import_f64(&[9., 9., 9., -9.], &NO).unwrap().0;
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
    Outer(St, u8),
    Lower(u32, u8),
}
#[inline(never)]
fn cut_case(cut: Cut) {
    let l = lim();
    let (c, mut p) = create_native_mna_general_adaptive_be_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, st, pr, x, o, times);
    let (lp, nl) = policies();
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(p.general_mut(), &st, &x, &pr, 0., lp, nl, &NO)
        .unwrap();
    let baseline = c.snapshot().unwrap();
    let old = i.descriptor();
    let flag = Arc::new(AtomicBool::new(false));
    let binds = Rc::new(Cell::new(0u32));
    let seen = Rc::new(Cell::new(false));
    let paid = Rc::new(Cell::new(None::<u128>));
    let later = Rc::new(Cell::new(0u32));
    let b = binds.clone();
    let s = seen.clone();
    let f = flag.clone();
    let a = paid.clone();
    let t = later.clone();
    TEST_PROBE.with(|p|{assert!(p.borrow().is_none());*p.borrow_mut()=Some(Box::new(move |point|{
  let selected=match point {
   TestPoint::MnaDrivenBeAcceptanceAfterBind{guess_owner_id,previous_owner_id,previous_lineage_id,..}=>{
    assert_eq!(guess_owner_id,previous_owner_id);assert_eq!(previous_lineage_id,if b.get()==2{3}else{1});b.set(b.get()+1);false
   }
   TestPoint::MnaAdaptiveBeAfterAction{stage,index,cost,work,..}=>{
    let hit=matches!(cut,Cut::Outer(st,0) if st==stage&&(stage!=St::Compare||index==Some(1)));
    if hit{assert_eq!(cost,64);a.set(Some(work.authorized));}hit
   }
   TestPoint::MnaAdaptiveBeBeforeData{stage,index,..}=>{
    if f.load(Ordering::SeqCst){t.set(t.get()+1);}
    matches!(cut,Cut::Outer(st,1) if st==stage&&(stage!=St::Compare||index==Some(1)))
   }
   TestPoint::MnaAdaptiveBeBeforeSeal{stage}=>matches!(cut,Cut::Outer(st,2) if st==stage),
   TestPoint::MnaAdaptiveBeAfterSeal{stage,work}=>{
    let hit=matches!(cut,Cut::Outer(st,3) if st==stage);if hit{a.set(Some(work.authorized));}hit
   }
   TestPoint::MnaDrivePwlAfterInterpolateAction{cost,work,..}=>{let hit=matches!(cut,Cut::Lower(n,0) if n==b.get()&&cost>0);if hit{a.set(Some(work.authorized));}hit},
   TestPoint::NativeCscLuAfterAction{stage,work,..}=>{
    let hit=matches!(cut,Cut::Lower(n,1) if n==b.get()&&stage==NativeCscLuStageV1::PivotScan);
    if hit{a.set(Some(work.authorized));}hit
   }
   TestPoint::NativeCscLuBeforeCommit{factor,work}=>{
    let hit=matches!(cut,Cut::Lower(n,2) if n==b.get()&&factor);
    if hit{a.set(Some(work.authorized));}hit
   }
   TestPoint::MnaInitialAcceptanceBeforeFinalAdmission{..}=>matches!(cut,Cut::Lower(n,3) if n==b.get()),
   _=>false
  };
  if selected&&!s.get(){s.set(true);f.store(true,Ordering::SeqCst);}
 }))});
    let probe = ResetProbe;
    let err = j
        .trial_native_mna_general_adaptive_be_v1(&mut p, &st, &pr, &i, 2., lp, nl, tol(1.), &flag)
        .unwrap_err();
    drop(probe);
    assert!(seen.get());
    assert!(flag.load(Ordering::SeqCst));
    assert_eq!(later.get(), 0);
    let expect_completed = match cut {
        Cut::Outer(St::Preflight, _) => 0,
        Cut::Outer(_, _) => 3,
        Cut::Lower(n, _) => n as usize - 1,
    };
    assert_eq!(
        err.completed.proofs.iter().filter(|p| p.is_some()).count(),
        expect_completed
    );
    assert_eq!(
        err.completed
            .common
            .steps
            .iter()
            .filter(|p| p.is_some())
            .count(),
        expect_completed
    );
    for k in 0..3 {
        assert_eq!(err.completed.proofs[k].is_some(), k < expect_completed);
        assert_eq!(
            err.completed.common.steps[k].is_some(),
            k < expect_completed
        );
    }
    assert!(err.completed.common.publication.is_none());
    assert_eq!(live(c.snapshot().unwrap()), live(baseline));
    assert_eq!(i.descriptor(), old);
    match cut {
        Cut::Outer(stage, at) => {
            assert_eq!(err.stage, stage);
            assert!(
                matches!(err.cause,C::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            let work = err.active_work.unwrap();
            let n = if stage == St::Compare && at <= 1 {
                128
            } else if stage == St::Compare {
                256
            } else {
                64
            };
            assert_eq!(work.authorized, n);
            if let Some(v) = paid.get() {
                assert_eq!(v, n);
            }
            if stage == St::Compare {
                assert!(err.completed.common.comparison.is_none());
                assert_eq!(
                    err.completed.common.checked_coordinates,
                    if at <= 1 { 1 } else { 4 }
                );
            }
            if stage == St::Publish {
                assert_eq!(err.completed.common.comparison.unwrap().authorized, 256);
            }
            assert_eq!(binds.get(), if stage == St::Preflight { 0 } else { 3 });
        }
        Cut::Lower(n, _) => {
            assert_eq!(
                err.stage,
                [St::Coarse, St::Midpoint, St::Fine][n as usize - 1]
            );
            assert_eq!(binds.get(), n);
            assert!(err.active_work.is_none());
            let C::Lower { error } = err.cause else {
                panic!("actual nested general lower failure")
            };
            // Keep actual nested error, never classify it as an outer ledger error.
            match (cut, error.cause) {
                (
                    Cut::Lower(_, 0),
                    NativeMnaDrivenGeneralAcceptanceCauseV1::Lower(
                        NativeMnaDrivenAcceptanceErrorV1::Sample {
                            error: NativeMnaDrivePwlErrorV1::Interpolation(e),
                            ..
                        },
                    ),
                ) => {
                    assert!(
                        matches!(e.cause,NativeMnaDrivePwlCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
                    );
                    assert!(
                        error.gauge.is_none()
                            && error.canonical.is_none()
                            && error.terminal_factor.is_none()
                    );
                    assert_eq!(e.interpolation_work.authorized, paid.get().unwrap());
                }
                (
                    Cut::Lower(_, 1 | 2),
                    NativeMnaDrivenGeneralAcceptanceCauseV1::Direction {
                        completed,
                        progress,
                        ..
                    },
                ) => {
                    assert!(
                        completed.initial_evaluation.is_some() && completed.nonlinear.is_none()
                    );
                    assert!(progress.original_csc.is_some() && progress.factor.is_none());
                    let NativeMnaGeneralDirectionCauseV1::Factor(e) = progress.cause else {
                        panic!("real correction factor refusal")
                    };
                    assert!(
                        matches!(e.cause,NativeCscLuCauseV1::Ledger{error,..} if error.code==ResourceLedgerCodeV1::Cancelled)
                    );
                    assert_eq!(e.work.authorized, paid.get().unwrap());
                    assert!(error.gauge.is_none() && error.terminal_factor.is_none());
                }
                (
                    Cut::Lower(_, 1 | 2),
                    NativeMnaDrivenGeneralAcceptanceCauseV1::Diagnostic {
                        completed,
                        cause: NativeMnaGeneralDiagnosticCauseV1::Factor(e),
                        ..
                    },
                ) => {
                    assert!(completed.nonlinear.is_some() && completed.physical.is_none());
                    assert!(
                        error.gauge.is_some()
                            && error.canonical.is_some()
                            && error.terminal_factor.is_none()
                    );
                    assert!(
                        matches!(e.cause,NativeCscLuCauseV1::Ledger{error,..} if error.code==ResourceLedgerCodeV1::Cancelled)
                    );
                    assert_eq!(e.work.authorized, paid.get().unwrap());
                }
                (
                    Cut::Lower(_, 3),
                    NativeMnaDrivenGeneralAcceptanceCauseV1::Lower(
                        NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                            error: e,
                            sample: Some(_),
                        },
                    ),
                ) => {
                    assert_eq!(e.stage, NativeMnaInitialAcceptanceStageV1::Publish);
                    assert!(e.completed.nonlinear.is_some() && e.completed.physical.is_some());
                    assert!(
                        error.gauge.is_some()
                            && error.canonical.is_some()
                            && error.terminal_factor.is_some()
                    );
                }
                _ => panic!("unexpected precise lower cause"),
            }
        }
    }
    // Prior successful levels consume lineage even though outer cancellation never publishes a pair.
    let (next, r) = j
        .accept_native_mna_driven_general_be_v1(
            p.general_mut(),
            &st,
            i.values(),
            &pr,
            &i,
            2.,
            lp,
            nl,
            &NO,
        )
        .unwrap();
    assert_eq!(
        r.acceptance.acceptance.state.lineage_id,
        2 + expect_completed as u64
    );
    drop(next);
    assert_eq!(live(c.snapshot().unwrap()), live(baseline));
}
#[test]
fn n6b1_r_actual_all_outer_and_nested_paid_cuts() {
    for stage in [St::Preflight, St::Compare, St::Publish] {
        for at in 0..4 {
            cut_case(Cut::Outer(stage, at));
        }
    }
    // midpoint target=1 is genuinely interpolated; other full targets2 exact.
    cut_case(Cut::Lower(2, 0));
    for n in 1..=3 {
        for at in 1..=3 {
            cut_case(Cut::Lower(n, at));
        }
    }
}
