//! N4d2 independent exact borrowed roster resource prereg.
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

fn fresh_policy() -> NativeMnaAdaptiveBeControllerPolicyV1 {
    let mut p = epolicy();
    p.end_time = 0.375;
    p.max_total_attempts = 2;
    p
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

type Plan = NativeMnaAdaptiveBeGuardTransitionPlanV1;
fn plan() -> Plan {
    let p = fresh_policy();
    Plan {
        event_gmres: p.gmres,
        event_nonlinear: p.nonlinear,
        restart_policy: p,
        restart_guard: guard(2, D::Rising, 3.),
        restart_localization_policy: loc(0.0625, 0),
    }
}
fn event_fee(r: &NativeMnaAdaptiveBeGuardEndpointEventReceiptV1) -> u128 {
    let a = r.event.acceptance.acceptance;
    let sample = match r.event.acceptance.sample {
        NativeMnaDrivePwlReceiptV1::Exact(s) => s.time_validation.prepaid + s.lookup_work.prepaid,
        NativeMnaDrivePwlReceiptV1::Interpolated(s) => {
            s.time_validation.prepaid + s.lookup_work.prepaid + s.interpolation_work.prepaid
        }
    };
    let n = a.nonlinear.work;
    assert_eq!(
        n,
        NativeMnaNonlinearWorkV1 {
            validate: n.validate,
            initial_check: n.initial_check,
            ..Default::default()
        }
    );
    assert_eq!(a.physical.work.authorized, 1036);
    a.time_validation.prepaid
        + sample
        + a.initial_evaluation.work.prepaid
        + n.validate
        + n.initial_check
        + a.physical.work.prepaid
        + a.publication.prepaid
}
fn assert_restart(r: &NativeMnaAdaptiveBeGuardTransitionReceiptV1, p: Plan, c: &Cursor<'_>) {
    assert_eq!(r.plan, p);
    for (w, n) in [
        (r.restart.validation, 64),
        (r.restart.guarded.guard_validation, 64),
        (r.restart.guarded.start, 128),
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
    assert_eq!(c.status(), LS::Ready);
    assert_eq!(
        c.counters(),
        NativeMnaAdaptiveBeControllerCountersV1::default()
    );
    assert_eq!(c.next_h(), p.restart_policy.initial_h);
    assert_eq!(c.localization_attempts(), 0);
    assert!(
        c.older().is_none()
            && c.pending_endpoint().is_none()
            && c.last_bracket().is_none()
            && c.ceiling_time_bits().is_none()
            && c.pending_mid_cap_bits().is_none()
    );
    assert_eq!(
        c.current().descriptor().state,
        r.event.event.acceptance.acceptance.state
    );
    assert_eq!(
        c.current().descriptor().program,
        r.event.event.acceptance.program
    );
    assert_eq!(c.current().as_slice(), &[3., -135. / 32., 39. / 32.]);
}
#[derive(Debug, PartialEq)]
struct Prior {
    current: NativeMnaDrivenAcceptedStateDescriptorV1,
    middle: NativeMnaDrivenAcceptedStateDescriptorV1,
    fine: NativeMnaDrivenAcceptedStateDescriptorV1,
    bracket: NativeMnaAdaptiveBeGuardLocalizerBracketV1,
    counters: NativeMnaAdaptiveBeControllerCountersV1,
    h: u64,
    status: LS,
    attempts: u64,
    cap: Option<u64>,
    ceiling: Option<u64>,
}
fn saved(c: &Cursor<'_>) -> Prior {
    let p = c.pending_endpoint().unwrap();
    assert_eq!(c.current().as_slice(), &[1., -2., 1.]);
    assert!(c.older().is_none());
    assert_eq!(p.midpoint_as_slice(), &[1.5, -83. / 32., 35. / 32.]);
    assert_eq!(p.endpoint_as_slice(), &[2., -103. / 32., 39. / 32.]);
    Prior {
        current: c.current().descriptor(),
        middle: p.midpoint_descriptor(),
        fine: p.endpoint_descriptor(),
        bracket: c.last_bracket().unwrap(),
        counters: c.counters(),
        h: c.next_h().to_bits(),
        status: c.status(),
        attempts: c.localization_attempts(),
        cap: c.pending_mid_cap_bits(),
        ceiling: c.ceiling_time_bits(),
    }
}
#[inline(never)]
fn independent_event_fee(interp: bool) -> u128 {
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_endpoint_event_context_v1(
        ResourceRequestV1::ExplicitV1(limits(1)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    fixture!(j, shape, left, ig, false);
    right_fixture!(j, shape, right, eg, interp);
    let c = begin(&j, &mut permit, &shape, &left, &ig, true);
    let p = plan();
    let b = ctx.snapshot().unwrap();
    let (e, r) = j
        .accept_native_mna_adaptive_be_guard_endpoint_event_v1(
            &mut permit,
            &shape,
            &eg,
            &left,
            &right,
            c,
            p.event_gmres,
            p.event_nonlinear,
            &NO,
        )
        .unwrap();
    assert_eq!(e.as_slice(), eg.as_slice());
    let fee = event_fee(&r);
    assert_eq!(ctx.snapshot().unwrap().work_spent - b.work_spent, fee);
    fee
}
type RS = NativeMnaAdaptiveBeGuardTransitionRosterStatusV1;
type Stage = NativeMnaAdaptiveBeGuardTransitionRosterStageV1;
type Cause = NativeMnaAdaptiveBeGuardTransitionRosterStepCauseV1;
type BindCause = NativeMnaAdaptiveBeGuardTransitionRosterBindCauseV1;
type Code = NativeMnaAdaptiveBeGuardTransitionRosterCodeV1;
type Row<'a, 'j> = NativeMnaAdaptiveBeGuardTransitionRosterRowV1<'a, 'j>;
type Outcome = NativeMnaAdaptiveBeGuardTransitionRosterStepOutcomeV1;
fn fee(w: WorkPrepayReceiptV1, n: u128, actions: u128) {
    assert_eq!(
        (
            w.prepaid,
            w.authorized,
            w.unused,
            w.actions,
            w.refills,
            w.barriers
        ),
        (n, n, 0, actions, 1, 1)
    );
}
#[test]
fn n4d2_r_bind_free_terminal_and_adjacent_owner_identity() {
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_transition_roster_context_v1(
        ResourceRequestV1::ExplicitV1(limits(1)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    {
        fixture!(j, shape, left, ig, false);
        right_fixture!(j, shape, right, eg, false);
        let _ = eg;
        let p = plan();
        let rows = [
            Row {
                right_program: &right,
                plan: p,
            },
            Row {
                right_program: &left,
                plan: p,
            },
            Row {
                right_program: &right,
                plan: p,
            },
        ];
        let b = ctx.snapshot().unwrap();
        let (roster, r) = j
            .bind_native_mna_adaptive_be_guard_transition_roster_v1(
                &permit, &shape, &left, &rows, &NO,
            )
            .unwrap();
        check_no_new(&ctx, b, 256);
        fee(r.metadata, 64, 1);
        fee(r.scan.unwrap(), 192, 3);
        assert_eq!(r.descriptor, roster.descriptor());
        assert_eq!(r.descriptor.initial_program, left.descriptor());
        assert_eq!(r.descriptor.row_count, 3);
        assert_eq!(
            r.descriptor.borrowed_row_bytes,
            std::mem::size_of_val(&rows) as u128
        );
        let dup = [rows[0], rows[0]];
        let b = ctx.snapshot().unwrap();
        let Err(e) = j.bind_native_mna_adaptive_be_guard_transition_roster_v1(
            &permit, &shape, &left, &dup, &NO,
        ) else {
            panic!("duplicate adjacent authority")
        };
        assert_eq!(
            (e.stage, e.index, e.rows_validated),
            (Stage::Rows, Some(1), 1)
        );
        assert!(matches!(
            e.cause,
            BindCause::Input {
                code: Code::SameProgram
            }
        ));
        fee(e.metadata.unwrap(), 64, 1);
        let w = e.active_work.unwrap();
        assert_eq!(
            (w.prepaid, w.authorized, w.actions, w.barriers),
            (128, 128, 2, 0)
        );
        check_no_new(&ctx, b, 192);
        let c = begin(
            &j,
            permit.transition_mut().endpoint_event_mut(),
            &shape,
            &left,
            &ig,
            false,
        );
        let d = c.current().descriptor();
        let ptr = c.current().as_slice().as_ptr();
        let b = ctx.snapshot().unwrap();
        let (empty, r) = j
            .bind_native_mna_adaptive_be_guard_transition_roster_v1(
                &permit,
                &shape,
                &left,
                &[],
                &NO,
            )
            .unwrap();
        fee(r.metadata, 64, 1);
        assert!(r.scan.is_none());
        assert_eq!(r.descriptor.borrowed_row_bytes, 0);
        let run = j
            .begin_native_mna_adaptive_be_guard_transition_roster_v1(&permit, &empty, c, &NO)
            .unwrap_or_else(|_| panic!("begin"));
        assert_eq!((run.status(), run.next_ordinal()), (RS::Complete, 0));
        let (run, r) = j
            .step_native_mna_adaptive_be_guard_transition_roster_v1(&mut permit, run, None, &NO)
            .unwrap_or_else(|_| panic!("terminal"));
        assert!(matches!(r.outcome, Outcome::Terminal));
        assert!(r.selection.is_none());
        assert_eq!((r.ordinal_before, r.ordinal_after), (0, 0));
        check_no_new(&ctx, b, 64);
        let (_, phase) = run.into_parts();
        let NativeMnaAdaptiveBeGuardTransitionRosterOwnedPhaseV1::Segment { cursor } = phase else {
            panic!("segment")
        };
        assert_eq!(cursor.current().descriptor(), d);
        assert_eq!(cursor.current().as_slice().as_ptr(), ptr);
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
}
#[test]
fn n4d2_r_one_real_ready_then_select_and_actual_fresh_final() {
    let expected = independent_event_fee(false);
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_transition_roster_context_v1(
        ResourceRequestV1::ExplicitV1(limits(1)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    {
        fixture!(j, shape, left, ig, false);
        right_fixture!(j, shape, right, eg, false);
        let p = plan();
        let rows = [Row {
            right_program: &right,
            plan: p,
        }];
        let (roster, _) = j
            .bind_native_mna_adaptive_be_guard_transition_roster_v1(
                &permit, &shape, &left, &rows, &NO,
            )
            .unwrap();
        let c = begin(
            &j,
            permit.transition_mut().endpoint_event_mut(),
            &shape,
            &left,
            &ig,
            false,
        );
        let run = j
            .begin_native_mna_adaptive_be_guard_transition_roster_v1(&permit, &roster, c, &NO)
            .unwrap_or_else(|_| panic!("begin"));
        assert_eq!(run.status(), RS::SegmentReady);
        let (run, r) = j
            .step_native_mna_adaptive_be_guard_transition_roster_v1(&mut permit, run, None, &NO)
            .unwrap_or_else(|_| panic!("advance"));
        assert!(matches!(r.outcome, Outcome::Segment { .. }));
        assert!(r.selection.is_none());
        assert_eq!((run.status(), run.next_ordinal()), (RS::EndpointReady, 0));
        let prior = saved(run.segment_cursor().unwrap());
        let b = ctx.snapshot().unwrap();
        let (run, e) = j
            .step_native_mna_adaptive_be_guard_transition_roster_v1(&mut permit, run, None, &NO)
            .err()
            .unwrap_or_else(|| panic!("expected typed failure"));
        assert!(matches!(
            e.cause,
            Cause::Input {
                code: Code::GuessRequired
            }
        ));
        assert!(e.selection.is_none() && e.active_selection_work.is_none());
        assert_eq!(saved(run.segment_cursor().unwrap()), prior);
        assert_eq!(ctx.snapshot().unwrap(), b);
        let (run, r) = j
            .step_native_mna_adaptive_be_guard_transition_roster_v1(
                &mut permit,
                run,
                Some(&eg),
                &NO,
            )
            .unwrap_or_else(|_| panic!("transition"));
        fee(r.selection.unwrap(), 64, 1);
        let Outcome::Transition { receipt } = r.outcome else {
            panic!("true transition")
        };
        assert_restart(&receipt, p, run.segment_cursor().unwrap());
        assert_eq!(event_fee(&receipt.event), expected);
        assert_eq!(
            ctx.snapshot().unwrap().work_spent - b.work_spent,
            expected + 320
        );
        assert_eq!((run.status(), run.next_ordinal()), (RS::Complete, 1));
        assert_eq!(run.active_program(), right.descriptor());
        assert_eq!(
            run.segment_cursor()
                .unwrap()
                .current()
                .descriptor()
                .state
                .predecessor_lineage_id,
            Some(prior.fine.state.lineage_id)
        );
        assert!(std::ptr::eq(
            run.segment_cursor().unwrap().current().as_slice(),
            eg.as_slice()
        ));
        let b = ctx.snapshot().unwrap();
        let (run, r) = j
            .step_native_mna_adaptive_be_guard_transition_roster_v1(&mut permit, run, None, &NO)
            .unwrap_or_else(|_| panic!("terminal"));
        assert!(matches!(r.outcome, Outcome::Terminal));
        assert!(r.selection.is_none());
        assert_eq!(ctx.snapshot().unwrap(), b);
        assert_eq!(run.segment_cursor().unwrap().status(), LS::Ready);
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
}
#[test]
fn n4d2_r_actual_work_one_short_at_bind_or_select() {
    for remaining in [63u128, 127, 191] {
        let (ctx, mut permit) = create_native_mna_adaptive_be_guard_transition_roster_context_v1(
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
            let p = plan();
            let rows = [
                Row {
                    right_program: &right,
                    plan: p,
                },
                Row {
                    right_program: &left,
                    plan: p,
                },
            ];
            other
                .debit_work(LIMIT - ctx.snapshot().unwrap().work_spent - remaining, &NO)
                .unwrap();
            let b = ctx.snapshot().unwrap();
            let Err(e) = j.bind_native_mna_adaptive_be_guard_transition_roster_v1(
                &permit, &shape, &left, &rows, &NO,
            ) else {
                panic!("one short")
            };
            assert!(
                matches!(e.cause,BindCause::Ledger{error} if error.code==ResourceLedgerCodeV1::WorkLimit)
            );
            match remaining {
                63 => {
                    assert_eq!(
                        (e.stage, e.index, e.rows_validated),
                        (Stage::Metadata, None, 0)
                    );
                    check_no_new(&ctx, b, 0);
                }
                127 => {
                    assert_eq!(
                        (e.stage, e.index, e.rows_validated),
                        (Stage::Rows, Some(0), 0)
                    );
                    check_no_new(&ctx, b, 64);
                }
                191 => {
                    assert_eq!(
                        (e.stage, e.index, e.rows_validated),
                        (Stage::Rows, Some(1), 1)
                    );
                    let w = e.active_work.unwrap();
                    assert_eq!((w.prepaid, w.authorized, w.unused), (127, 64, 63));
                    check_no_new(&ctx, b, 191);
                }
                _ => unreachable!(),
            }
            let _ = (&mut permit, ig, eg);
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_transition_roster_context_v1(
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
        let rows = [Row {
            right_program: &right,
            plan: plan(),
        }];
        let (roster, _) = j
            .bind_native_mna_adaptive_be_guard_transition_roster_v1(
                &permit, &shape, &left, &rows, &NO,
            )
            .unwrap();
        let c = begin(
            &j,
            permit.transition_mut().endpoint_event_mut(),
            &shape,
            &left,
            &ig,
            true,
        );
        let prior = saved(&c);
        let run = j
            .begin_native_mna_adaptive_be_guard_transition_roster_v1(&permit, &roster, c, &NO)
            .unwrap_or_else(|_| panic!("begin"));
        other
            .debit_work(LIMIT - ctx.snapshot().unwrap().work_spent - 63, &NO)
            .unwrap();
        let b = ctx.snapshot().unwrap();
        let (run, e) = j
            .step_native_mna_adaptive_be_guard_transition_roster_v1(
                &mut permit,
                run,
                Some(&eg),
                &NO,
            )
            .err()
            .unwrap_or_else(|| panic!("expected typed failure"));
        assert!(
            matches!(e.cause,Cause::Selection{cause:BindCause::Ledger{error}} if error.code==ResourceLedgerCodeV1::WorkLimit)
        );
        assert!(e.selection.is_none());
        assert_eq!((run.status(), run.next_ordinal()), (RS::EndpointReady, 0));
        assert_eq!(saved(run.segment_cursor().unwrap()), prior);
        assert_eq!(ctx.snapshot().unwrap(), b);
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
}
#[test]
fn n4d2_r_quote_exact_one_short() {
    let req = ResourceRequestV1::ExplicitV1(limits(1));
    let q = quote_native_mna_adaptive_be_guard_transition_roster_context_v1(req, slots()).unwrap();
    let old = quote_native_mna_adaptive_be_guard_transition_context_v1(req, slots()).unwrap();
    assert!(q.metadata.shell_bytes >= old.metadata.shell_bytes);
    assert_eq!(
        q.metadata.shell_bytes,
        NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_ROSTER_METADATA_SHELL_BYTES_V1
    );
    let mut s = slots();
    s.metadata_bytes = q.metadata.metadata_bytes;
    assert!(create_native_mna_adaptive_be_guard_transition_roster_context_v1(req, s, &NO).is_ok());
    s.metadata_bytes -= 1;
    assert!(
        matches!(create_native_mna_adaptive_be_guard_transition_roster_context_v1(req,s,&NO),Err(e)if e.code==ResourceLedgerCodeV1::MetadataLimit)
    );
}
