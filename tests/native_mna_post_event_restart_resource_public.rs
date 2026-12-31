//! N4c2c independent verification-only resource proof on actual parent API.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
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
fn n4c2c_r_fresh_actual_256_and_real_be_clear_or_retained() {
    for crossing in [false, true] {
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
            // Caller drops guess: genuine Event now sole reference of this owner.
            drop(eg);
            let mut c = fresh_begin(
                &ctx,
                &j,
                &mut permit,
                &shape,
                &right,
                event,
                guard(2, D::Rising, if crossing { 1.5 } else { 3. }),
            );
            let before = ctx.snapshot().unwrap();
            let r = j
                .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                    permit.endpoint_mut(),
                    &shape,
                    &right,
                    &mut c,
                    &NO,
                )
                .unwrap();
            let trial = r.localizer.guarded.controller.trial.unwrap();
            let steps = trial.steps.map(Option::unwrap);
            assert_eq!(steps[0].predecessor_lineage_id, d.state.lineage_id);
            assert_eq!(steps[1].predecessor_lineage_id, d.state.lineage_id);
            assert_eq!(steps[2].predecessor_lineage_id, steps[1].lineage_id);
            assert_eq!(
                (
                    steps[0].lineage_id,
                    steps[1].lineage_id,
                    steps[2].lineage_id
                ),
                (
                    d.state.lineage_id + 1,
                    d.state.lineage_id + 2,
                    d.state.lineage_id + 3
                )
            );
            assert_eq!(
                (steps[1].time_bits, steps[2].time_bits),
                (0.1875f64.to_bits(), 0.25f64.to_bits())
            );
            assert_eq!(
                (steps[0].h_bits, steps[1].h_bits, steps[2].h_bits),
                (0.125f64.to_bits(), 0.0625f64.to_bits(), 0.0625f64.to_bits())
            );
            assert!(steps.iter().all(|s| matches!(
                s.physical.energy,
                Some(NativeRlcIntervalEnergyV1::BackwardEuler(_))
            )));
            let after = ctx.snapshot().unwrap();
            assert_eq!(before.live_reservations, after.live_reservations);
            assert_eq!(before.pending_bytes, after.pending_bytes);
            assert_eq!(after.payload_spent, before.payload_spent);
            if crossing {
                let pp = c.pending_endpoint().unwrap();
                assert_eq!(c.status(), LS::EndpointReady);
                assert_eq!(c.current().descriptor(), d);
                assert!(c.older().is_none());
                assert_eq!(pp.midpoint_as_slice(), &[3., -141. / 32., 45. / 32.]);
                assert_eq!(pp.endpoint_as_slice(), &[3., -147. / 32., 51. / 32.]);
                assert_eq!(pp.midpoint_values().owner_id(), steps[1].x_owner_id);
                assert_eq!(pp.endpoint_values().owner_id(), steps[2].x_owner_id);
                assert_eq!(
                    r.localizer.guarded.guard.samples[0].unwrap().x_owner_id,
                    d.state.x_owner_id
                );
                assert_eq!(after.live_owners, before.live_owners + 2);
                assert_eq!(after.live_pin_slots, before.live_pin_slots + 2);
                assert_eq!(
                    after.committed_bytes,
                    before.committed_bytes
                        + pp.midpoint_values().capacity_bytes()
                        + pp.endpoint_values().capacity_bytes()
                );
            } else {
                assert_eq!(c.status(), LS::Ready);
                assert!(c.pending_endpoint().is_none());
                assert_eq!(c.current().as_slice(), &[3., -147. / 32., 51. / 32.]);
                assert_eq!(c.older().unwrap().as_slice(), &[3., -141. / 32., 45. / 32.]);
                assert_eq!(c.current().values().owner_id(), steps[2].x_owner_id);
                assert_eq!(c.older().unwrap().values().owner_id(), steps[1].x_owner_id);
                assert_eq!(after.live_owners, before.live_owners + 1);
                assert_eq!(after.live_pin_slots, before.live_pin_slots + 1);
                assert_eq!(
                    after.committed_bytes + d.state.capacity_bytes,
                    before.committed_bytes
                        + c.current().values().capacity_bytes()
                        + c.older().unwrap().values().capacity_bytes()
                );
                let r = j
                    .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                        permit.endpoint_mut(),
                        &shape,
                        &right,
                        &mut c,
                        &NO,
                    )
                    .unwrap();
                assert_eq!(r.status, LS::Finished);
                assert_eq!(c.current().as_slice(), &[3., -159. / 32., 63. / 32.]);
                assert_eq!(c.older().unwrap().as_slice(), &[3., -153. / 32., 57. / 32.]);
                assert_eq!(c.counters().accepted, 2);
            }
            let before = ctx.snapshot().unwrap();
            let r = j
                .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                    permit.endpoint_mut(),
                    &shape,
                    &right,
                    &mut c,
                    &NO,
                )
                .unwrap();
            assert!(r.retained.is_none() && r.localizer.guarded.controller.trial.is_none());
            assert_eq!(ctx.snapshot().unwrap(), before);
            drop(c);
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn refuse<'j>(
    ctx: &ResourceContextV1,
    j: &'j JobBudgetV1,
    permit: &mut Permit,
    shape: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    event: NativeMnaDrivenAcceptedStateV1<'j>,
    p: NativeMnaAdaptiveBeControllerPolicyV1,
    g: NativeMnaAdaptiveBeGuardV1,
    loc: LP,
    cancel: &AtomicBool,
    stage: S,
    paid: u128,
    active: u128,
) -> NativeMnaDrivenAcceptedStateV1<'j> {
    let d = event.descriptor();
    let ptr = event.as_slice().as_ptr() as usize;
    let before = ctx.snapshot().unwrap();
    let (event, e) = j
        .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            permit.endpoint_mut(),
            shape,
            program,
            event,
            p,
            g,
            loc,
            cancel,
        )
        .unwrap_err();
    same_event(&event, d, ptr);
    check_no_new(ctx, before, paid);
    assert_eq!(e.guarded.controller.stage, stage);
    if stage == S::Entry || stage == S::Bind {
        assert!(e.guarded.controller.active_work.is_none());
    } else {
        assert_eq!(e.guarded.controller.active_work.unwrap().authorized, active);
    }
    assert_eq!(
        e.localization.validation.is_some(),
        matches!(stage, S::GuardValidate | S::Start)
    );
    assert_eq!(e.guarded.guard.validation.is_some(), stage == S::Start);
    event
}
#[test]
fn n4c2c_r_post_event_wrong_live_program_domain_context_and_retry() {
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
        let e = actual_event(&j, &mut permit, &shape, &left, &right, &ig, &eg);
        let g = guard(2, D::Rising, 3.);
        let p = fresh_policy();
        let l = loc(0.0625, 0);
        let e = refuse(
            &ctx,
            &j,
            &mut permit,
            &shape,
            &left,
            e,
            p,
            g,
            l,
            &NO,
            S::Bind,
            0,
            0,
        );
        let flag = AtomicBool::new(true);
        let e = refuse(
            &ctx,
            &j,
            &mut permit,
            &shape,
            &right,
            e,
            p,
            g,
            l,
            &flag,
            S::Entry,
            0,
            0,
        );
        let (_, mut foreign) = create_native_mna_adaptive_be_guard_endpoint_event_context_v1(
            ResourceRequestV1::ExplicitV1(limits(1)),
            slots(),
            &NO,
        )
        .unwrap();
        let e = refuse(
            &ctx,
            &j,
            &mut foreign,
            &shape,
            &right,
            e,
            p,
            g,
            l,
            &NO,
            S::Entry,
            0,
            0,
        );
        let e = refuse(
            &ctx,
            &j,
            &mut permit,
            &shape,
            &right,
            e,
            p,
            g,
            loc(0., 0),
            &NO,
            S::LocalizerValidate,
            64,
            64,
        );
        let bad_guard = NativeMnaAdaptiveBeGuardV1 {
            unit: U::Voltage,
            ..g
        };
        let e = refuse(
            &ctx,
            &j,
            &mut permit,
            &shape,
            &right,
            e,
            p,
            bad_guard,
            l,
            &NO,
            S::GuardValidate,
            128,
            64,
        );
        let bad = NativeMnaAdaptiveBeControllerPolicyV1 {
            end_time: 0.125,
            ..p
        };
        let e = refuse(
            &ctx,
            &j,
            &mut permit,
            &shape,
            &right,
            e,
            bad,
            g,
            l,
            &NO,
            S::Start,
            256,
            128,
        );
        let bad = NativeMnaAdaptiveBeControllerPolicyV1 {
            end_time: 2.25,
            ..p
        };
        let e = refuse(
            &ctx,
            &j,
            &mut permit,
            &shape,
            &right,
            e,
            bad,
            g,
            l,
            &NO,
            S::Start,
            256,
            128,
        );
        drop(fresh_begin(&ctx, &j, &mut permit, &shape, &right, e, g));
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
}
#[test]
fn n4c2c_r_each_real_start_one_short() {
    for (remaining, stage, prefix) in [
        (63, S::LocalizerValidate, 0),
        (127, S::GuardValidate, 64),
        (255, S::Start, 128),
    ] {
        let (ctx, mut permit) = create_native_mna_adaptive_be_guard_endpoint_event_context_v1(
            ResourceRequestV1::ExplicitV1(limits(2)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        let other = ctx.open_job(limits(1), &NO).unwrap();
        {
            fixture!(j, shape, left, ig, false);
            right_fixture!(j, shape, right, eg, false);
            let event = actual_event(&j, &mut permit, &shape, &left, &right, &ig, &eg);
            let d = event.descriptor();
            let ptr = event.as_slice().as_ptr() as usize;
            other
                .debit_work(LIMIT - ctx.snapshot().unwrap().work_spent - remaining, &NO)
                .unwrap();
            let before = ctx.snapshot().unwrap();
            let (event, e) = j
                .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                    permit.endpoint_mut(),
                    &shape,
                    &right,
                    event,
                    fresh_policy(),
                    guard(2, D::Rising, 3.),
                    loc(0.0625, 0),
                    &NO,
                )
                .unwrap_err();
            assert_eq!(e.guarded.controller.stage, stage);
            assert!(
                matches!(e.guarded.controller.cause,NativeMnaAdaptiveBeControllerCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit)
            );
            assert_eq!(
                e.guarded.controller.active_work.unwrap(),
                WorkPrepayReceiptV1::default()
            );
            assert_eq!(
                e.localization.validation.is_some(),
                stage != S::LocalizerValidate
            );
            assert_eq!(e.guarded.guard.validation.is_some(), stage == S::Start);
            same_event(&event, d, ptr);
            check_no_new(&ctx, before, prefix);
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
#[test]
fn n4c2c_r_unchanged_combined_scope_quote_exact_and_one_short() {
    let req = ResourceRequestV1::ExplicitV1(limits(1));
    let q = quote_native_mna_adaptive_be_guard_endpoint_event_context_v1(req, slots()).unwrap();
    let old =
        quote_native_mna_adaptive_be_guard_endpoint_localizer_context_v1(req, slots()).unwrap();
    assert!(q.metadata.shell_bytes >= old.metadata.shell_bytes);
    assert_eq!(
        q.metadata.shell_bytes,
        NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_EVENT_METADATA_SHELL_BYTES_V1
    );
    let mut s = slots();
    s.metadata_bytes = q.metadata.metadata_bytes;
    assert!(create_native_mna_adaptive_be_guard_endpoint_event_context_v1(req, s, &NO).is_ok());
    s.metadata_bytes -= 1;
    assert!(
        matches!(create_native_mna_adaptive_be_guard_endpoint_event_context_v1(req,s,&NO),Err(e)if e.code==ResourceLedgerCodeV1::MetadataLimit)
    );
}
