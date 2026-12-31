//! N4c2c actual private paid restart proof; no product modification.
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
use NativeMnaAdaptiveBeControllerStageV1 as S;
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

#[inline(never)]
fn actual_event<'j>(
    j: &'j JobBudgetV1,
    permit: &mut Permit,
    shape: &NativeMnaStructureV1<'j>,
    left: &NativeMnaDriveProgramV1<'_, 'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    ig: &PinnedF64V1<'j>,
    eg: &PinnedF64V1<'j>,
) -> NativeMnaDrivenAcceptedStateV1<'j> {
    let c = begin(j, permit, shape, left, ig, true);
    let fine = c.pending_endpoint().unwrap().endpoint_descriptor().state;
    let p = epolicy();
    let (e, r) = j
        .accept_native_mna_adaptive_be_guard_endpoint_event_v1(
            permit,
            shape,
            eg,
            left,
            right,
            c,
            p.gmres,
            p.nonlinear,
            &NO,
        )
        .unwrap();
    assert_eq!(
        r.event.acceptance.acceptance.state.predecessor_lineage_id,
        Some(fine.lineage_id)
    );
    assert_eq!(
        e.descriptor().state.method,
        NativeMnaEvaluationMethodV1::Event
    );
    assert_eq!(e.descriptor().state.time_bits, 0.125f64.to_bits());
    assert_eq!(e.descriptor().state.h_bits, None);
    assert_eq!(e.values().owner_id(), eg.owner_id());
    assert!(std::ptr::eq(e.as_slice(), eg.as_slice()));
    e
}
fn fresh_policy() -> NativeMnaAdaptiveBeControllerPolicyV1 {
    let mut p = epolicy();
    p.end_time = 0.375;
    p.max_total_attempts = 2;
    p
}
fn same_event(
    e: &NativeMnaDrivenAcceptedStateV1<'_>,
    desc: NativeMnaDrivenAcceptedStateDescriptorV1,
    ptr: usize,
) {
    assert_eq!(e.descriptor(), desc);
    assert_eq!(e.as_slice(), &[3., -135. / 32., 39. / 32.]);
    assert_eq!(e.as_slice().as_ptr() as usize, ptr);
    assert_eq!(e.values().owner_id(), desc.state.x_owner_id);
}
fn check_no_new(c: &ResourceContextV1, b: ResourceContextSnapshotV1, paid: u128) {
    let a = c.snapshot().unwrap();
    assert_eq!(
        (
            a.committed_bytes,
            a.pending_bytes,
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations,
            a.payload_spent,
            a.allocator_attempts,
            a.allocator_returns,
            a.health
        ),
        (
            b.committed_bytes,
            b.pending_bytes,
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.payload_spent,
            b.allocator_attempts,
            b.allocator_returns,
            b.health
        )
    );
    assert_eq!(a.work_spent - b.work_spent, paid);
}
#[inline(never)]
fn fresh_begin<'j>(
    ctx: &ResourceContextV1,
    j: &'j JobBudgetV1,
    permit: &mut Permit,
    shape: &NativeMnaStructureV1<'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    event: NativeMnaDrivenAcceptedStateV1<'j>,
    g: NativeMnaAdaptiveBeGuardV1,
) -> Cursor<'j> {
    let desc = event.descriptor();
    let ptr = event.as_slice().as_ptr() as usize;
    let before = ctx.snapshot().unwrap();
    let jb = j.snapshot().unwrap();
    let (c, r) = j
        .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            permit.endpoint_mut(),
            shape,
            right,
            event,
            fresh_policy(),
            g,
            loc(0.0625, 0),
            &NO,
        )
        .unwrap();
    for (w, n) in [
        (r.validation, 64),
        (r.guarded.guard_validation, 64),
        (r.guarded.start, 128),
    ] {
        assert_eq!(
            (
                w.prepaid,
                w.authorized,
                w.unused,
                w.actions,
                w.refills,
                w.barriers
            ),
            (n, n, 0, 1, 1, 1)
        );
    }
    check_no_new(ctx, before, 256);
    assert_eq!(j.snapshot().unwrap().work_spent - jb.work_spent, 256);
    same_event(c.current(), desc, ptr);
    assert_eq!(c.status(), LS::Ready);
    assert_eq!(
        c.counters(),
        NativeMnaAdaptiveBeControllerCountersV1::default()
    );
    assert_eq!(c.next_h(), 0.125);
    assert_eq!(c.localization_attempts(), 0);
    assert!(
        c.older().is_none()
            && c.pending_endpoint().is_none()
            && c.last_bracket().is_none()
            && c.ceiling_time_bits().is_none()
            && c.pending_mid_cap_bits().is_none()
    );
    c
}
#[test]
fn n4c2c_r_actual_three_stage_cancel_receipts_and_true_restart() {
    for (wanted, cost, prefix) in [
        (S::LocalizerValidate, 64, 0),
        (S::GuardValidate, 64, 64),
        (S::Start, 128, 128),
    ] {
        for lane in 0..5 {
            let (ctx, mut permit) = create_native_mna_adaptive_be_guard_endpoint_event_context_v1(
                ResourceRequestV1::ExplicitV1(limits(1)),
                slots(),
                &NO,
            )
            .unwrap();
            let j = ctx.open_job(limits(1), &NO).unwrap();
            {
                fixture!(j, shape, left, ig, false);
                right_fixture!(j, shape, right, eg, false);
                let event = actual_event(&j, &mut permit, &shape, &left, &right, &ig, &eg);
                let d = event.descriptor();
                let ptr = event.as_slice().as_ptr() as usize;
                // Actual Event and caller guess share same distinct pin slot.
                assert_eq!(event.values().key, eg.key);
                let pin_count = || {
                    let g = j.ctx.state.lock().unwrap();
                    item(&g.pins, eg.key).unwrap().ref_count
                };
                let refs = pin_count();
                assert_eq!(refs, 2);
                let before = ctx.snapshot().unwrap();
                let jb = j.snapshot().unwrap().work_spent;
                let flag = Arc::new(AtomicBool::new(false));
                let f = flag.clone();
                let seen = Rc::new(Cell::new(false));
                let hit = seen.clone();
                let later = Rc::new(Cell::new(0usize));
                let count = later.clone();
                TEST_PROBE.with(|q| {
                    *q.borrow_mut() = Some(Box::new(move |pt| {
                        if matches!(
                            pt,
                            TestPoint::MnaDriveBeforeAction { .. }
                                | TestPoint::MnaAdaptiveBeBeforeAction { .. }
                        ) {
                            panic!("hidden numerical sample/trial during fresh Start");
                        }
                        if f.load(Ordering::SeqCst)
                            && matches!(pt, TestPoint::MnaAdaptiveBeControllerBeforeAction { .. })
                        {
                            count.set(count.get() + 1);
                        }
                        let cut = match pt {
                            TestPoint::MnaAdaptiveBeControllerBeforeAction { stage, .. }
                                if lane == 0 =>
                            {
                                stage == wanted
                            }
                            TestPoint::MnaAdaptiveBeControllerAfterAction { stage, .. }
                                if lane == 1 =>
                            {
                                stage == wanted
                            }
                            TestPoint::MnaAdaptiveBeControllerBeforeData { stage, .. }
                                if lane == 2 =>
                            {
                                stage == wanted
                            }
                            TestPoint::MnaAdaptiveBeControllerBeforeSeal { stage } if lane == 3 => {
                                stage == wanted
                            }
                            TestPoint::MnaAdaptiveBeControllerAfterSeal { stage, .. }
                                if lane == 4 =>
                            {
                                stage == wanted
                            }
                            _ => false,
                        };
                        if cut {
                            hit.set(true);
                            f.store(true, Ordering::SeqCst);
                        }
                    }))
                });
                let (event, e) = j
                    .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                        permit.endpoint_mut(),
                        &shape,
                        &right,
                        event,
                        fresh_policy(),
                        guard(2, D::Rising, 3.),
                        loc(0.0625, 0),
                        &flag,
                    )
                    .unwrap_err();
                TEST_PROBE.with(|q| *q.borrow_mut() = None);
                assert!(seen.get());
                assert_eq!(later.get(), 0);
                assert_eq!(e.guarded.controller.stage, wanted);
                assert!(
                    matches!(e.guarded.controller.cause,NativeMnaAdaptiveBeControllerCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
                );
                let w = e.guarded.controller.active_work.unwrap();
                let active = if lane == 0 { 0 } else { cost };
                assert_eq!(
                    (
                        w.prepaid,
                        w.authorized,
                        w.unused,
                        w.actions,
                        w.refills,
                        w.barriers
                    ),
                    (
                        active,
                        active,
                        0,
                        u128::from(lane != 0),
                        u128::from(lane != 0),
                        u128::from(lane == 4)
                    )
                );
                assert_eq!(
                    e.localization.validation.is_some(),
                    wanted != S::LocalizerValidate
                );
                assert_eq!(e.guarded.guard.validation.is_some(), wanted == S::Start);
                let spent = prefix + active;
                check_no_new(&ctx, before, spent);
                assert_eq!(j.snapshot().unwrap().work_spent - jb, spent);
                same_event(&event, d, ptr);
                assert_eq!(event.values().key, eg.key);
                assert_eq!(pin_count(), refs);
                let mut c = fresh_begin(
                    &ctx,
                    &j,
                    &mut permit,
                    &shape,
                    &right,
                    event,
                    guard(2, D::Rising, 3.),
                );
                assert_eq!(pin_count(), refs);
                // One actual following trial verifies both genuine BE lower
                // siblings start from Event, third from actual midpoint.
                if wanted == S::Start && lane == 4 {
                    let seen = Rc::new(Cell::new(0usize));
                    let count = seen.clone();
                    let mid = Rc::new(Cell::new(None));
                    let m = mid.clone();
                    let right_ids = right.descriptor().drive_owner_ids;
                    TEST_PROBE.with(|q| {
                        *q.borrow_mut() = Some(Box::new(move |pt| {
                            if let TestPoint::MnaDrivenBeAcceptanceAfterBind {
                                previous_lineage_id,
                                previous_owner_id,
                                program_owner_ids,
                                ..
                            } = pt
                            {
                                let i = count.get();
                                assert_eq!(program_owner_ids, right_ids);
                                if i < 2 {
                                    assert_eq!(previous_lineage_id, d.state.lineage_id);
                                    assert_eq!(previous_owner_id, d.state.x_owner_id);
                                } else {
                                    assert_eq!(i, 2);
                                    assert_ne!(previous_owner_id, d.state.x_owner_id);
                                    m.set(Some((previous_lineage_id, previous_owner_id)));
                                }
                                count.set(i + 1);
                            }
                            if matches!(
                                pt,
                                TestPoint::MnaDrivenAcceptanceAfterBind { .. }
                                    | TestPoint::MnaDrivenEventAcceptanceAfterBind { .. }
                            ) {
                                panic!("unexpected Initial/Event re-evaluation");
                            }
                        }))
                    });
                    let r = j
                        .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                            permit.endpoint_mut(),
                            &shape,
                            &right,
                            &mut c,
                            &NO,
                        )
                        .unwrap();
                    TEST_PROBE.with(|q| *q.borrow_mut() = None);
                    assert_eq!(seen.get(), 3);
                    let steps = r
                        .localizer
                        .guarded
                        .controller
                        .trial
                        .unwrap()
                        .steps
                        .map(Option::unwrap);
                    assert_eq!(mid.get(), Some((steps[1].lineage_id, steps[1].x_owner_id)));
                    assert_eq!(steps[0].lineage_id, d.state.lineage_id + 1);
                    assert_eq!(steps[2].lineage_id, d.state.lineage_id + 3);
                    assert_eq!(pin_count(), refs - 1);
                    assert_eq!(c.current().as_slice(), &[3., -147. / 32., 51. / 32.]);
                }
                drop(c);
                assert_eq!(pin_count(), 1);
            }
            assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
        }
    }
}
