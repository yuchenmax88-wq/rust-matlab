//! N4c2b independent actual private consumption cancellation.
use super::*;
use std::sync::atomic::AtomicBool;
use std::{cell::Cell, rc::Rc, sync::atomic::Ordering};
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
fn policy(reject: bool) -> NativeMnaAdaptiveBeControllerPolicyV1 {
    NativeMnaAdaptiveBeControllerPolicyV1 {
        minimum_h: 0.015625,
        initial_h: if reject { 1. } else { 0.5 },
        maximum_h: if reject { 1. } else { 0.5 },
        end_time: 1.,
        max_total_attempts: 8,
        max_consecutive_rejections: 4,
        gmres: GmresPolicyV1 {
            restart: 3,
            max_iterations: 128,
            relative_tolerance: 2e-14,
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
            absolute_a: if reject { 0.5 } else { 0.75 },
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
macro_rules! fixture {
    ($j:ident,$shape:ident,$program:ident,$guess:ident,$reject:expr) => {
        let na = u64::MAX;
        let records = $j
            .import_u64(&[1, 0, 1, na, na, 0, 0, 1, na, na, 5, 0, 1, na, na], &NO)
            .unwrap()
            .0;
        let params = $j.import_f64(&[99., 1., 1., 1.], &NO).unwrap().0;
        let src = $j
            .bind_native_mna_source_v1(1, &records, &params, &NO)
            .unwrap();
        let $shape = $j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ord = $j.import_u64(&[0], &NO).unwrap().0;
        let times = if $reject {
            &[0., 1., 2.][..]
        } else {
            &[0., 0.5, 1., 2.][..]
        };
        let table = if $reject {
            &[1., 5., 9.][..]
        } else {
            &[1., 5., 1., 1.][..]
        };
        let time = $j.import_f64(times, &NO).unwrap().0;
        let table = $j.import_f64(table, &NO).unwrap().0;
        let ($program, _) = $j
            .bind_native_mna_drive_program_v1(&$shape, &ord, &time, &table, &NO)
            .unwrap();
        let $guess = $j.import_f64(&[1., -2., 1.], &NO).unwrap().0;
    };
}
use NativeMnaAdaptiveBeGuardDirectionV1 as D;
use NativeMnaAdaptiveBeUnitV1 as U;
fn guard(index: u64, direction: D, threshold: f64) -> NativeMnaAdaptiveBeGuardV1 {
    NativeMnaAdaptiveBeGuardV1 {
        index,
        direction,
        threshold,
        unit: if index == 0 { U::Voltage } else { U::Ampere },
    }
}
use NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1 as LS;
type LP = NativeMnaAdaptiveBeGuardLocalizerPolicyV1;
fn loc(tol: f64, attempts: u64) -> LP {
    LP {
        time_tolerance: tol,
        max_localization_attempts: attempts,
    }
}

type Cursor<'j> = NativeMnaAdaptiveBeGuardEndpointLocalizerV1<'j>;
type Permit = NativeMnaAdaptiveBeGuardEndpointEventPermitV1;
type E = NativeMnaAdaptiveBeGuardEndpointEventErrorV1;
type AS = NativeMnaInitialAcceptanceStageV1;
fn epolicy() -> NativeMnaAdaptiveBeControllerPolicyV1 {
    let mut p = policy(false);
    p.initial_h = 0.125;
    p.maximum_h = 0.125;
    p.max_total_attempts = 1;
    p
}
macro_rules! right_fixture {
    ($j:ident,$shape:ident,$right:ident,$event_guess:ident,$interp:expr) => {
        let ro = $j.import_u64(&[0], &NO).unwrap().0;
        let rt = $j
            .import_f64(
                if $interp {
                    &[0., 2.][..]
                } else {
                    &[0., 0.125, 2.][..]
                },
                &NO,
            )
            .unwrap()
            .0;
        let rv = $j
            .import_f64(
                if $interp {
                    &[3., 3.][..]
                } else {
                    &[3., 3., 3.][..]
                },
                &NO,
            )
            .unwrap()
            .0;
        let ($right, _) = $j
            .bind_native_mna_drive_program_v1(&$shape, &ro, &rt, &rv, &NO)
            .unwrap();
        let $event_guess = $j.import_f64(&[3., -135. / 32., 39. / 32.], &NO).unwrap().0;
    };
}
fn begin<'j>(
    j: &'j JobBudgetV1,
    permit: &mut Permit,
    shape: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    advance: bool,
) -> Cursor<'j> {
    let p = epolicy();
    let (initial, _) = j
        .accept_native_mna_driven_initial_v1(
            permit.endpoint_mut().adaptive_mut().driven_mut(),
            shape,
            guess,
            program,
            0.,
            p.gmres,
            p.nonlinear,
            &NO,
        )
        .unwrap();
    let (mut c, _) = j
        .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            permit.endpoint_mut(),
            shape,
            program,
            initial,
            p,
            guard(0, D::Rising, 2.),
            loc(0.0625, 0),
            &NO,
        )
        .unwrap();
    if advance {
        let r = j
            .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                permit.endpoint_mut(),
                shape,
                program,
                &mut c,
                &NO,
            )
            .unwrap();
        assert_eq!(r.status, LS::EndpointReady);
        assert!(r.retained.is_some());
        assert_eq!(
            c.pending_endpoint().unwrap().endpoint_as_slice(),
            &[2., -103. / 32., 39. / 32.]
        );
    }
    c
}
#[derive(Debug, PartialEq)]
struct Saved {
    current: NativeMnaDrivenAcceptedStateDescriptorV1,
    older: Option<NativeMnaDrivenAcceptedStateDescriptorV1>,
    middle: Option<NativeMnaDrivenAcceptedStateDescriptorV1>,
    fine: Option<NativeMnaDrivenAcceptedStateDescriptorV1>,
    value: [u64; 3],
    middle_value: Option<[u64; 3]>,
    fine_value: Option<[u64; 3]>,
    older_value: Option<[u64; 3]>,
    status: LS,
    counters: NativeMnaAdaptiveBeControllerCountersV1,
    h: u64,
    attempts: u64,
    bracket: Option<NativeMnaAdaptiveBeGuardLocalizerBracketV1>,
    ceiling: Option<u64>,
    cap: Option<u64>,
}
fn raw3(x: &[f64]) -> [u64; 3] {
    assert_eq!(x.len(), 3);
    std::array::from_fn(|i| x[i].to_bits())
}
fn save(c: &Cursor<'_>) -> Saved {
    let pending = c.pending_endpoint();
    Saved {
        current: c.current().descriptor(),
        older: c.older().map(NativeMnaDrivenAcceptedStateV1::descriptor),
        middle: pending.map(NativeMnaAdaptiveBeGuardPendingEndpointV1::midpoint_descriptor),
        fine: pending.map(NativeMnaAdaptiveBeGuardPendingEndpointV1::endpoint_descriptor),
        value: raw3(c.current().as_slice()),
        older_value: c.older().map(|x| raw3(x.as_slice())),
        middle_value: pending.map(|x| raw3(x.midpoint_as_slice())),
        fine_value: pending.map(|x| raw3(x.endpoint_as_slice())),
        status: c.status(),
        counters: c.counters(),
        h: c.next_h().to_bits(),
        attempts: c.localization_attempts(),
        bracket: c.last_bracket(),
        ceiling: c.ceiling_time_bits(),
        cap: c.pending_mid_cap_bits(),
    }
}
#[test]
fn n4c2b_r_actual_consumed_cursor_failures_return_original() {
    for lane in 0..10 {
        let (ctx, mut permit) = create_native_mna_adaptive_be_guard_endpoint_event_context_v1(
            ResourceRequestV1::ExplicitV1(limits(1)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        let p = epolicy();
        {
            fixture!(j, shape, left, ig, false);
            right_fixture!(j, shape, right, eg, true);
            let c = begin(&j, &mut permit, &shape, &left, &ig, true);
            let saved = save(&c);
            let base = live(&ctx);
            let before = ctx.snapshot().unwrap();
            let fine = saved.fine.unwrap().state;
            let flag = Arc::new(AtomicBool::new(false));
            let f = flag.clone();
            let seen = Rc::new(Cell::new(false));
            let hit = seen.clone();
            let lookup = Rc::new(Cell::new(0usize));
            let count = lookup.clone();
            let data_reads = Rc::new(Cell::new(0usize));
            let reads = data_reads.clone();
            TEST_PROBE.with(|q| {
                *q.borrow_mut() = Some(Box::new(move |point| {
                    if matches!(point, TestPoint::MnaAdaptiveBeControllerBeforeAction { .. }) {
                        panic!("hidden adaptive trial/controller work during Event");
                    }
                    if matches!(
                        point,
                        TestPoint::MnaDriveBeforeAction {
                            stage: NativeMnaDriveStageV1::TimeValidation,
                            ..
                        }
                    ) {
                        count.set(count.get() + 1);
                    }
                    if let TestPoint::MnaEvaluationStorageBeforeStamp {
                        method: NativeMnaEvaluationMethodV1::Event,
                        previous_owner_id,
                        older_owner_id,
                        ..
                    } = point
                    {
                        assert_eq!(previous_owner_id, Some(fine.x_owner_id));
                        assert_eq!(older_owner_id, None);
                        reads.set(reads.get() + 1);
                    }
                    let cut = match point {
                        TestPoint::MnaInitialAcceptanceBeforeAction {
                            stage: AS::ValidateTime,
                            cost: 64,
                        } if lane == 0 => true,
                        TestPoint::MnaInitialAcceptanceAfterSeal {
                            stage: AS::ValidateTime,
                            ..
                        } if lane == 1 => true,
                        TestPoint::MnaDriveBeforeData {
                            stage: NativeMnaDriveStageV1::Lookup,
                            ..
                        } if lane == 2 => true,
                        TestPoint::MnaDrivePwlBeforeInterpolateData { .. } if lane == 3 => true,
                        TestPoint::MnaEvaluationStorageBeforeStamp {
                            method: NativeMnaEvaluationMethodV1::Event,
                            ..
                        } if lane == 4 => true,
                        TestPoint::MnaPhysicalBeforeData {
                            cost: 320,
                            index: Some(2),
                            ..
                        } if lane == 5 => true,
                        TestPoint::MnaInitialAcceptanceBeforeRepin { .. } if lane == 6 => true,
                        TestPoint::MnaInitialAcceptanceBeforeAction {
                            stage: AS::Publish,
                            cost: 64,
                        } if lane == 7 => true,
                        TestPoint::MnaInitialAcceptanceAfterSeal {
                            stage: AS::Publish, ..
                        } if lane == 8 => true,
                        TestPoint::MnaInitialAcceptanceBeforeFinalAdmission {
                            lineage_id, ..
                        } if lane == 9 => {
                            assert_eq!(lineage_id, fine.lineage_id + 1);
                            true
                        }
                        _ => false,
                    };
                    if cut {
                        hit.set(true);
                        f.store(true, Ordering::SeqCst);
                    }
                }))
            });
            let result = j.accept_native_mna_adaptive_be_guard_endpoint_event_v1(
                &mut permit,
                &shape,
                &eg,
                &left,
                &right,
                c,
                p.gmres,
                p.nonlinear,
                &flag,
            );
            TEST_PROBE.with(|q| *q.borrow_mut() = None);
            assert!(seen.get(), "missing actual lane {lane}");
            let (c, e) = result.unwrap_err();
            let E::Event { error } = e else {
                panic!("expected shared Event error")
            };
            assert_eq!(save(&c), saved);
            assert_eq!(live(&ctx), base);
            assert_eq!(lookup.get(), usize::from(lane >= 2));
            assert_eq!(data_reads.get(), usize::from(lane >= 4));
            let spent = ctx.snapshot().unwrap().work_spent - before.work_spent;
            let expected = match lane {
                0 | 1 => NativeMnaDrivenAcceptanceStageV1::ValidateTime,
                2 | 3 => NativeMnaDrivenAcceptanceStageV1::Sample,
                4 => NativeMnaDrivenAcceptanceStageV1::Evaluate,
                5 => NativeMnaDrivenAcceptanceStageV1::Physical,
                6 => NativeMnaDrivenAcceptanceStageV1::Repin,
                _ => NativeMnaDrivenAcceptanceStageV1::Publish,
            };
            assert_eq!(error.stage(), expected);
            if lane == 0 {
                assert_eq!(spent, 0);
            }
            if lane == 1 {
                assert_eq!(spent, 64);
            }
            if !(2..7).contains(&lane) {
                let NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                    error: NativeMnaDrivenAcceptanceErrorV1::Acceptance { error, sample },
                } = error
                else {
                    panic!("wrong sealed/lower envelope")
                };
                assert_eq!(sample.is_some(), lane >= 7);
                assert!(
                    matches!(error.cause,NativeMnaInitialAcceptanceCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
                );
                assert_eq!(
                    error.active_work.unwrap().authorized,
                    match lane {
                        0 | 7 => 0,
                        _ => 64,
                    }
                );
            }
            let (event, r) = j
                .accept_native_mna_adaptive_be_guard_endpoint_event_v1(
                    &mut permit,
                    &shape,
                    &eg,
                    &left,
                    &right,
                    c,
                    p.gmres,
                    p.nonlinear,
                    &NO,
                )
                .unwrap();
            assert_eq!(event.descriptor().state.lineage_id, fine.lineage_id + 1);
            assert_eq!(
                event.descriptor().state.predecessor_lineage_id,
                Some(fine.lineage_id)
            );
            assert_eq!(
                r.event.acceptance.acceptance.physical.history_owner_ids,
                [Some(fine.x_owner_id), None]
            );
            assert_eq!(event.values().owner_id(), eg.owner_id());
            assert!(std::ptr::eq(event.as_slice(), eg.as_slice()));
            let mid = saved.middle.unwrap().state;
            assert_eq!(
                live(&ctx),
                (
                    base.0 - mid.capacity_bytes - fine.capacity_bytes,
                    base.1,
                    base.2 - 2,
                    base.3 - 2,
                    base.4
                )
            );
            drop(event);
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
