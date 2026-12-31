//! N4c2b independent consuming endpoint Event resource prereg.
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
// Independent direct ordinary N4c1 Event path, real equivalent BE fine state.
fn direct_event(interp: bool) -> u128 {
    let (ctx, mut permit) = create_native_mna_driven_event_context_v1(
        ResourceRequestV1::ExplicitV1(limits(1)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    let p = epolicy();
    fixture!(j, shape, left, initial_guess, false);
    right_fixture!(j, shape, right, eg, interp);
    let mid = j.import_f64(&[1.5, -83. / 32., 35. / 32.], &NO).unwrap().0;
    let fine = j.import_f64(&[2., -103. / 32., 39. / 32.], &NO).unwrap().0;
    let (initial, _) = j
        .accept_native_mna_driven_initial_v1(
            permit.driven_mut(),
            &shape,
            &initial_guess,
            &left,
            0.,
            p.gmres,
            p.nonlinear,
            &NO,
        )
        .unwrap();
    let (m, _) = j
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &shape,
            &mid,
            &left,
            &initial,
            0.0625,
            p.gmres,
            p.nonlinear,
            &NO,
        )
        .unwrap();
    let (f, _) = j
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &shape,
            &fine,
            &left,
            &m,
            0.125,
            p.gmres,
            p.nonlinear,
            &NO,
        )
        .unwrap();
    let before = j.snapshot().unwrap().work_spent;
    let (event, r) = j
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &shape,
            &eg,
            &left,
            &right,
            &f,
            p.gmres,
            p.nonlinear,
            &NO,
        )
        .unwrap();
    assert_eq!(event.as_slice(), eg.as_slice());
    assert_eq!(r.acceptance.acceptance.physical.work.authorized, 1036);
    j.snapshot().unwrap().work_spent - before
}
#[test]
fn n4c2b_r_public_consumption_fee_alias_and_failed_preflight() {
    for interp in [false, true] {
        let direct = direct_event(interp);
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
            right_fixture!(j, shape, right, eg, interp);
            let c = begin(&j, &mut permit, &shape, &left, &ig, false);
            let ready = save(&c);
            let before = ctx.snapshot().unwrap();
            let (mut c, e) = j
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
                .unwrap_err();
            assert!(matches!(e, E::NotEndpointReady { status: LS::Ready }));
            assert_eq!(save(&c), ready);
            assert_eq!(ctx.snapshot().unwrap(), before);
            j.advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                permit.endpoint_mut(),
                &shape,
                &left,
                &mut c,
                &NO,
            )
            .unwrap();
            let saved = save(&c);
            let base = live(&ctx);
            let before = ctx.snapshot().unwrap();
            let (c, e) = j
                .accept_native_mna_adaptive_be_guard_endpoint_event_v1(
                    &mut permit,
                    &shape,
                    &eg,
                    &right,
                    &left,
                    c,
                    p.gmres,
                    p.nonlinear,
                    &NO,
                )
                .unwrap_err();
            assert!(matches!(e,E::Preflight{error}if error.stage==S::Bind));
            assert_eq!(save(&c), saved);
            assert_eq!(ctx.snapshot().unwrap(), before);
            let (c, e) = j
                .accept_native_mna_adaptive_be_guard_endpoint_event_v1(
                    &mut permit,
                    &shape,
                    &eg,
                    &left,
                    &left,
                    c,
                    p.gmres,
                    p.nonlinear,
                    &NO,
                )
                .unwrap_err();
            assert!(
                matches!(e,E::Event{error:NativeMnaDrivenEventAcceptanceErrorV1::Lower{error:NativeMnaDrivenAcceptanceErrorV1::Acceptance{error,sample:None}}}if error.stage==AS::Bind && matches!(error.cause,NativeMnaInitialAcceptanceCauseV1::Input{code:NativeMnaInitialAcceptanceCodeV1::SameProgram,..}))
            );
            assert_eq!(save(&c), saved);
            assert_eq!(ctx.snapshot().unwrap(), before);
            let flag = AtomicBool::new(true);
            let (c, e) = j
                .accept_native_mna_adaptive_be_guard_endpoint_event_v1(
                    &mut permit,
                    &shape,
                    &eg,
                    &left,
                    &right,
                    c,
                    p.gmres,
                    p.nonlinear,
                    &flag,
                )
                .unwrap_err();
            assert!(matches!(e,E::Preflight{error}if error.stage==S::Entry));
            assert_eq!(save(&c), saved);
            assert_eq!(ctx.snapshot().unwrap(), before);
            let fine = saved.fine.unwrap();
            let mid = saved.middle.unwrap();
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
            assert_eq!(r.bracket, saved.bracket.unwrap());
            let e = r.event.acceptance.acceptance;
            assert_eq!(r.event.previous_program, left.descriptor());
            assert_eq!(r.event.acceptance.program, right.descriptor());
            assert_eq!(e.state.predecessor_lineage_id, Some(fine.state.lineage_id));
            assert_eq!(e.state.lineage_id, fine.state.lineage_id + 1);
            assert_eq!(e.state.step_index, fine.state.step_index + 1);
            assert_eq!(
                (e.state.time_bits, e.state.method, e.state.h_bits),
                (
                    fine.state.time_bits,
                    NativeMnaEvaluationMethodV1::Event,
                    None
                )
            );
            assert_eq!(
                e.initial_evaluation.descriptor.history_owner_ids,
                [Some(fine.state.x_owner_id), None]
            );
            assert_eq!(e.initial_evaluation.coefficient_work, None);
            assert_eq!(e.initial_evaluation.descriptor.discretization, None);
            assert_eq!(
                e.physical.history_owner_ids,
                [Some(fine.state.x_owner_id), None]
            );
            assert_eq!(e.physical.work.authorized, 1036);
            assert_eq!(e.physical.physical.energy, None);
            assert_eq!(e.physical.physical.inductor_stored_j, 1521. / 2048.);
            assert_eq!(
                (
                    e.physical.physical.source_delivered_w,
                    e.physical.physical.resistor_absorbed_w,
                    e.physical.physical.inductor_absorbed_w
                ),
                (405. / 32., 9., 117. / 32.)
            );
            assert_eq!(e.nonlinear.counts, NativeMnaNonlinearCountsV1::default());
            let sample = match r.event.acceptance.sample {
                NativeMnaDrivePwlReceiptV1::Exact(s) => {
                    assert!(!interp);
                    assert_eq!(s.descriptor.target_time_bits, fine.state.time_bits);
                    assert_eq!(s.descriptor.program, right.descriptor());
                    s.time_validation.prepaid + s.lookup_work.prepaid
                }
                NativeMnaDrivePwlReceiptV1::Interpolated(s) => {
                    assert!(interp);
                    assert_eq!(s.descriptor.target_time_bits, fine.state.time_bits);
                    assert_eq!(s.descriptor.program, right.descriptor());
                    assert_eq!(s.interpolation_work.authorized, 512);
                    s.time_validation.prepaid + s.lookup_work.prepaid + s.interpolation_work.prepaid
                }
            };
            let after = ctx.snapshot().unwrap();
            let fees = 64
                + sample
                + e.initial_evaluation.work.prepaid
                + e.nonlinear.work.validate
                + e.nonlinear.work.initial_check
                + e.physical.work.prepaid
                + 64;
            assert_eq!(after.work_spent - before.work_spent, fees);
            assert_eq!(fees, direct);
            assert_eq!(after.payload_spent, before.payload_spent);
            assert_eq!(event.values().owner_id(), eg.owner_id());
            assert!(std::ptr::eq(event.as_slice(), eg.as_slice()));
            // Caller retains Initial guess, so exactly the opaque pending pair
            // disappears, no spare context, no new numerical result owner.
            assert_eq!(
                live(&ctx),
                (
                    base.0 - mid.state.capacity_bytes - fine.state.capacity_bytes,
                    base.1,
                    base.2 - 2,
                    base.3 - 2,
                    base.4
                )
            );
            let base2 = live(&ctx);
            let cap = eg.capacity_bytes();
            drop(eg);
            assert_eq!(live(&ctx), base2);
            assert_eq!(event.as_slice(), &[3., -135. / 32., 39. / 32.]);
            let bg = j.import_f64(&[3., -147. / 32., 51. / 32.], &NO).unwrap().0;
            let (be, b) = j
                .accept_native_mna_driven_be_v1(
                    permit.endpoint_mut().adaptive_mut().driven_mut(),
                    &shape,
                    &bg,
                    &right,
                    &event,
                    0.25,
                    p.gmres,
                    p.nonlinear,
                    &NO,
                )
                .unwrap();
            assert_eq!(
                b.acceptance.state.predecessor_lineage_id,
                Some(e.state.lineage_id)
            );
            assert_eq!(be.as_slice(), bg.as_slice());
            drop(be);
            drop(bg);
            drop(event);
            assert_eq!(
                live(&ctx),
                (base2.0 - cap, base2.1, base2.2 - 1, base2.3 - 1, base2.4)
            );
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
#[test]
fn n4c2b_r_event_publish_one_short_returns_full_cursor() {
    let due = direct_event(false);
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_endpoint_event_context_v1(
        ResourceRequestV1::ExplicitV1(limits(2)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    let other = ctx.open_job(limits(1), &NO).unwrap();
    let p = epolicy();
    {
        fixture!(j, shape, left, ig, false);
        right_fixture!(j, shape, right, eg, false);
        let c = begin(&j, &mut permit, &shape, &left, &ig, true);
        let saved = save(&c);
        let base = live(&ctx);
        other
            .debit_work(LIMIT - ctx.snapshot().unwrap().work_spent - due + 1, &NO)
            .unwrap();
        let before = ctx.snapshot().unwrap();
        let (c, e) = j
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
            .unwrap_err();
        let E::Event {
            error:
                NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                    error:
                        NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                            error,
                            sample: Some(_),
                        },
                },
        } = e
        else {
            panic!("expected true Publish failure")
        };
        assert_eq!(error.stage, AS::Publish);
        assert!(
            matches!(error.cause,NativeMnaInitialAcceptanceCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit)
        );
        assert!(error.completed.physical.is_some());
        assert_eq!(
            ctx.snapshot().unwrap().work_spent - before.work_spent,
            due - 64
        );
        assert_eq!(save(&c), saved);
        assert_eq!(live(&ctx), base);
        drop(c);
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
}
#[test]
fn n4c2b_r_exact_metadata_and_one_short() {
    let req = ResourceRequestV1::ExplicitV1(limits(1));
    let q = quote_native_mna_adaptive_be_guard_endpoint_event_context_v1(req, slots()).unwrap();
    let mut s = slots();
    s.metadata_bytes = q.metadata.metadata_bytes;
    assert!(create_native_mna_adaptive_be_guard_endpoint_event_context_v1(req, s, &NO).is_ok());
    s.metadata_bytes -= 1;
    assert!(
        matches!(create_native_mna_adaptive_be_guard_endpoint_event_context_v1(req,s,&NO),Err(e)if e.code==ResourceLedgerCodeV1::MetadataLimit)
    );
}
