//! Actual OpenGate phase authority/partial CSC/publish boundaries, precode.
use super::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
type C = NativeMnaOpenAcceptanceCauseV1;
type D = NativeMnaOpenDiagnosticCauseV1;
type E = NativeMnaOpenAcceptanceErrorV1;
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
fn err<T>(r: Result<T, E>) -> E {
    match r {
        Ok(_) => panic!("no token on actual refusal"),
        Err(e) => e,
    }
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
    let (c, mut permit) =
        create_native_mna_open_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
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
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            let mut cut_now = false;
            let marker = match pt {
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
                    assert_eq!(lineage_id, 1);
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
    let result = j.accept_native_mna_open_initial_v1(&mut permit, &st, &x, 0., gm, nl, &f);
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    let after = c.snapshot().unwrap();
    let trace = stages.borrow();
    if matches!(cut, Cut::None) {
        let (tok, r) = result.unwrap();
        assert_eq!(&*trace, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(r.gauge.descriptor, actual_desc.get().unwrap());
        assert_eq!(r.canonical.matrix, actual_matrix.get().unwrap());
        assert_eq!(r.rank.matrix, r.canonical.matrix);
        assert_eq!(r.canonical.prepaid, paid.get());
        assert_eq!(r.canonical.prepaid, 9);
        assert_eq!(
            r.acceptance.nonlinear.final_eval_descriptor,
            r.gauge.descriptor
        );
        assert_eq!(r.acceptance.physical.descriptor, r.gauge.descriptor);
        assert_eq!(tok.descriptor().lineage_id, 1);
        assert_eq!(tok.as_slice(), &[0.]);
        if corrected {
            assert_ne!(tok.values().owner_id(), x.owner_id());
            assert_eq!(
                r.acceptance.disposition,
                NativeMnaInitialAcceptanceDispositionV1::MovedCorrected
            );
        } else {
            assert_eq!(tok.values().owner_id(), x.owner_id());
            assert_eq!(
                r.acceptance.disposition,
                NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
            );
        }
        drop(tok);
        assert_eq!(live(&c), before);
        return Baseline {
            total: after.work_spent - base.work_spent,
            canonical_prefix: cp.get(),
            canonical: paid.get(),
        };
    }
    let e = err(result);
    assert_eq!(live(&c), before);
    assert_eq!(after.health, ResourceLedgerHealthV1::Ready);
    if let Some(at) = hit.get() {
        assert_eq!(after.work_spent, at.work_spent);
    }
    let p = e.diagnostics;
    match cut {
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
            let C::Lower(lower) = e.cause else {
                panic!("actual ordinary lower refusal")
            };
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
        let (tok, _) = j
            .accept_native_mna_open_initial_v1(&mut permit, &st, &x, 0., gm, nl, &f)
            .unwrap();
        assert_eq!(tok.descriptor().lineage_id, 1);
    }
    Baseline::default()
}
#[test]
fn n5b1b2_r_actual_gate_order_and_exact_partial_canonical_and_publication() {
    let base = lane(Cut::None, false);
    lane(Cut::None, true);
    for i in 0..10 {
        lane(Cut::Hook(i), false);
    }
    for cut in [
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
