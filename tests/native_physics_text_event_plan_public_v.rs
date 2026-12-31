//! N4d3a independent pre-code authored NVMNATEXT3 and Fraction oracle.
#![cfg(feature = "runtime-scalable-value-experimental")]
#![allow(clippy::result_large_err)]
use ruat::resource_context_v1::{ResourceLimitsV1, ledger_v1::*};
use std::{path::PathBuf, sync::atomic::AtomicBool};
static NO: AtomicBool = AtomicBool::new(false);
type Session<'s, 'r, 'a, 'j, 'c> = NativePhysicsTextEventPlanSessionV1<'s, 'r, 'a, 'j, 'c>;
type Opt = NativePhysicsTextEventPlanOptionsV1;
type RS = NativeMnaAdaptiveBeGuardTransitionRosterStatusV1;
type ES = NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1;
type Stage = NativePhysicsTextEventPlanStageV1;
type Cause = NativePhysicsTextEventPlanCauseV1;
type Outcome = NativeMnaAdaptiveBeGuardTransitionRosterStepOutcomeV1;
type Desc = NativeMnaDrivenAcceptedStateDescriptorV1;
type Stop = NativePhysicsTextEventPlanConsumerStopV1;
type Receipt = NativePhysicsTextEventPlanReceiptV1;
type Error = NativePhysicsTextEventPlanRunErrorV1;
fn opts() -> Opt {
    Opt {
        limits: ResourceLimitsV1 {
            resident_bytes: 128 << 20,
            work_credits: 1_000_000_000,
            payload_bytes: 64 << 20,
            disk_bytes: 0,
            workers: 1,
        },
        slots: LedgerSlotsV1 {
            jobs: 1,
            owners: 96,
            reservations: 48,
            pins: 128,
            metadata_bytes: 1_000_000,
        },
        input_bytes: 1 << 20,
    }
}
fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("validation/native-text-event-plan-v/fixtures")
        .join(format!("{name}.txt"))
}
fn near(a: f64, b: f64) {
    assert!(
        (a - b).abs() <= 64. * f64::EPSILON * b.abs().max(1.),
        "{a:?} != {b:?}"
    );
}
fn values(v: &[f64], s: f64) {
    assert_eq!(v.len(), 6);
    for (a, b) in v.iter().zip([s + 1., s, s + 1., s, 0., 0.]) {
        near(*a, b);
    }
}
fn powers(p: NativeMnaPhysicalReceiptV1, s: f64, interval: bool) {
    let w = 2. * ((s + 1.).powi(2) + s.powi(2));
    near(p.source_delivered_w, w);
    near(p.resistor_absorbed_w, w);
    near(p.capacitor_absorbed_w, 0.);
    near(p.capacitor_stored_j, 1.);
    near(p.power_balance_w, 0.);
    assert!(
        p.max_storage_relative <= 64. * f64::EPSILON && p.max_kcl_relative <= 64. * f64::EPSILON
    );
    assert_eq!(p.energy.is_some(), interval);
}
fn start(s: &Session<'_, '_, '_, '_, '_>, rows: u64) -> Desc {
    let e = s.evidence();
    let r = s.runner();
    let c = r.segment_cursor().unwrap();
    assert_eq!(e.guess_count, 6);
    assert_eq!(e.roster.descriptor.row_count, rows);
    assert_eq!(s.roster().descriptor(), e.roster.descriptor);
    assert_eq!(e.roster.metadata.authorized, 64);
    if rows == 0 {
        assert!(e.roster.scan.is_none());
        assert_eq!(e.row_actual_capacity_bytes, 0);
    } else {
        assert_eq!(e.roster.scan.unwrap().authorized, 64 * u128::from(rows));
        assert_eq!(
            u128::from(e.row_requested_bytes),
            e.roster.descriptor.borrowed_row_bytes
        );
        assert!(e.row_actual_capacity_bytes >= e.row_requested_bytes);
        assert!(s.job_snapshot().unwrap().pending_bytes >= e.row_actual_capacity_bytes);
    }
    assert_ne!(
        e.left.descriptor.drive_owner_ids,
        e.right.descriptor.drive_owner_ids
    );
    assert_ne!(e.initial_guess_owner_id, e.event_guess_owner_id);
    assert_eq!(s.event_guess().owner_id(), e.event_guess_owner_id);
    values(s.event_guess().as_slice(), 3.);
    assert_eq!(r.next_ordinal(), 0);
    assert_eq!(r.active_program(), e.left.descriptor);
    let d = c.current().descriptor();
    assert_eq!(d.state.method, NativeMnaEvaluationMethodV1::Initial);
    assert_eq!(d.state.time_bits, 0f64.to_bits());
    assert_eq!(d.state.x_owner_id, e.initial_guess_owner_id);
    assert!(c.older().is_none() && c.pending_endpoint().is_none());
    values(c.current().as_slice(), 1.);
    d
}
#[inline(never)]
fn segment(
    s: &mut Session<'_, '_, '_, '_, '_>,
    n: u64,
    prior: Desc,
    m: f64,
    f: f64,
    ready: bool,
) -> Desc {
    let r = s.step().unwrap();
    assert_eq!((r.ordinal_before, r.ordinal_after), (n, n));
    assert!(r.selection.is_none());
    let Outcome::Segment { receipt } = r.outcome else {
        panic!("actual segment")
    };
    let trial = receipt.localizer.guarded.controller.trial.unwrap();
    assert!(trial.publication.is_some() && trial.comparison.is_some());
    let [coarse, mid, fine] = trial.steps.map(Option::unwrap);
    assert_eq!(
        (
            coarse.predecessor_lineage_id,
            mid.predecessor_lineage_id,
            fine.predecessor_lineage_id
        ),
        (
            prior.state.lineage_id,
            prior.state.lineage_id,
            mid.lineage_id
        )
    );
    assert_eq!(
        (coarse.lineage_id, mid.lineage_id, fine.lineage_id),
        (
            prior.state.lineage_id + 1,
            prior.state.lineage_id + 2,
            prior.state.lineage_id + 3
        )
    );
    let t = f64::from_bits(prior.state.time_bits);
    assert_eq!(
        (mid.time_bits, fine.time_bits),
        ((t + 1. / 16.).to_bits(), (t + 1. / 8.).to_bits())
    );
    powers(coarse.physical, f, true);
    powers(mid.physical, m, true);
    powers(fine.physical, f, true);
    let c = s.runner().segment_cursor().unwrap();
    if ready {
        assert_eq!(s.runner().status(), RS::EndpointReady);
        assert_eq!(
            receipt
                .localizer
                .guarded
                .guard
                .crossing
                .map(|g| (g.left_sample, g.right_sample)),
            Some((1, 2))
        );
        let p = c.pending_endpoint().unwrap();
        assert_eq!(c.current().descriptor(), prior);
        values(p.midpoint_as_slice(), m);
        values(p.endpoint_as_slice(), f);
        assert_eq!(
            (
                p.midpoint_descriptor().state.x_owner_id,
                p.endpoint_descriptor().state.x_owner_id
            ),
            (mid.x_owner_id, fine.x_owner_id)
        );
        let retained = receipt.retained.unwrap();
        assert_eq!(
            (retained.midpoint_lineage_id, retained.endpoint_lineage_id),
            (mid.lineage_id, fine.lineage_id)
        );
        p.endpoint_descriptor()
    } else {
        assert_eq!(s.runner().status(), RS::Stopped(ES::Finished));
        assert!(receipt.retained.is_none() && c.pending_endpoint().is_none());
        values(c.current().as_slice(), f);
        values(c.older().unwrap().as_slice(), m);
        assert_eq!(c.current().descriptor().state.x_owner_id, fine.x_owner_id);
        c.current().descriptor()
    }
}
#[inline(never)]
fn event(s: &mut Session<'_, '_, '_, '_, '_>, n: u64, fine: Desc) -> Desc {
    let expected = if n == 0 {
        RS::SegmentReady
    } else {
        RS::Complete
    };
    let old = s.runner().active_program();
    let right = if n == 0 {
        s.evidence().right.descriptor
    } else {
        s.evidence().left.descriptor
    };
    let guess = s.event_guess().owner_id();
    let r = s.step().unwrap();
    assert_eq!((r.ordinal_before, r.ordinal_after), (n, n + 1));
    assert_eq!(r.selection.unwrap().authorized, 64);
    assert_eq!(r.status, expected);
    let Outcome::Transition { receipt } = r.outcome else {
        panic!("actual event and begin")
    };
    assert_eq!(
        (
            receipt.restart.validation.authorized,
            receipt.restart.guarded.guard_validation.authorized,
            receipt.restart.guarded.start.authorized
        ),
        (64, 64, 128)
    );
    assert_eq!(receipt.event.event.previous_program, old);
    assert_eq!(receipt.event.event.acceptance.program, right);
    assert_eq!(
        receipt.event.bracket.right.x_owner_id,
        fine.state.x_owner_id
    );
    let a = receipt.event.event.acceptance.acceptance;
    assert_eq!(
        a.initial_evaluation.descriptor.history_owner_ids,
        [Some(fine.state.x_owner_id), None]
    );
    assert_eq!(
        a.physical.history_owner_ids,
        [Some(fine.state.x_owner_id), None]
    );
    assert_eq!(a.initial_evaluation.coefficient_work, None);
    powers(a.physical.physical, 3., false);
    let r = s.runner();
    let c = r.segment_cursor().unwrap();
    let d = c.current().descriptor();
    assert_eq!(r.status(), expected);
    assert_eq!(r.active_program(), right);
    assert_eq!(c.status(), ES::Ready);
    assert!(c.older().is_none() && c.pending_endpoint().is_none() && c.last_bracket().is_none());
    assert_eq!(d.state, a.state);
    assert_eq!(d.state.method, NativeMnaEvaluationMethodV1::Event);
    assert_eq!(d.state.time_bits, fine.state.time_bits);
    assert_eq!(d.state.h_bits, None);
    assert_eq!(d.state.lineage_id, fine.state.lineage_id + 1);
    assert_eq!(d.state.predecessor_lineage_id, Some(fine.state.lineage_id));
    assert_eq!(d.state.step_index, fine.state.step_index + 1);
    assert_eq!(d.state.x_owner_id, guess);
    values(c.current().as_slice(), 3.);
    d
}
#[inline(never)]
fn terminal(s: &mut Session<'_, '_, '_, '_, '_>, d: Desc) {
    let before = s.job_snapshot().unwrap();
    let n = s.runner().next_ordinal();
    let r = s.step().unwrap();
    assert_eq!((r.ordinal_before, r.ordinal_after), (n, n));
    assert!(matches!(r.outcome, Outcome::Terminal) && r.selection.is_none());
    assert_eq!(
        s.runner().segment_cursor().unwrap().current().descriptor(),
        d
    );
    assert_eq!(s.job_snapshot().unwrap(), before);
}
#[derive(Default)]
struct Two {
    calls: usize,
    last: Option<Desc>,
}
impl NativePhysicsTextEventPlanConsumerV1 for Two {
    #[inline(never)]
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        let init = start(s, 2);
        let fine = segment(s, 0, init, 1.5, 2., true);
        let e1 = event(s, 0, fine);
        let fine = segment(s, 1, e1, 3.5, 4., true);
        let e2 = event(s, 1, fine);
        assert_eq!(e2.state.time_bits, 0.25f64.to_bits());
        assert_eq!(e1.state.x_owner_id, e2.state.x_owner_id);
        assert_ne!(e1.state.lineage_id, e2.state.lineage_id);
        terminal(s, e2);
        self.last = Some(e2);
        Ok(())
    }
}
#[inline(never)]
fn run(
    name: &str,
    consumer: &mut dyn NativePhysicsTextEventPlanConsumerV1,
) -> Result<Receipt, Error> {
    run_native_physics_text_event_plan_v1(&path(name), opts(), consumer, &NO)
}
#[test]
fn text3_two_true_events_same_authored_guess() {
    let mut c = Two::default();
    let r = run("two_events", &mut c).unwrap();
    assert_eq!(c.calls, 1);
    assert_eq!(r.summary.current, c.last.unwrap());
    assert_eq!(r.summary.status, RS::Complete);
    assert_eq!(r.summary.next_ordinal, 2);
    assert_eq!(r.summary.active_program, r.evidence.left.descriptor);
    assert!(
        r.summary.older.is_none()
            && r.summary.pending_midpoint.is_none()
            && r.summary.pending_endpoint.is_none()
            && r.summary.pending_event.is_none()
    );
    assert_eq!(
        r.evidence.file_bytes,
        std::fs::metadata(path("two_events")).unwrap().len()
    );
    powers(r.initial.acceptance.physical.physical, 1., false);
}
#[derive(Default)]
struct Empty {
    calls: usize,
}
impl NativePhysicsTextEventPlanConsumerV1 for Empty {
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        let d = start(s, 0);
        assert_eq!(s.runner().status(), RS::Complete);
        terminal(s, d);
        Ok(())
    }
}
#[test]
fn text3_empty_actual_initial() {
    let mut c = Empty::default();
    let r = run("empty", &mut c).unwrap();
    assert_eq!(c.calls, 1);
    assert_eq!(r.summary.status, RS::Complete);
    assert_eq!(r.summary.next_ordinal, 0);
    assert_eq!(
        r.summary.current.state.method,
        NativeMnaEvaluationMethodV1::Initial
    );
    assert_eq!(r.evidence.row_requested_bytes, 0);
    assert_eq!(r.job.pending_bytes, 0);
}
#[derive(Default)]
struct Early {
    calls: usize,
}
impl NativePhysicsTextEventPlanConsumerV1 for Early {
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        let d = start(s, 2);
        let f = segment(s, 0, d, 1.5, 2., false);
        terminal(s, f);
        Ok(())
    }
}
#[test]
fn text3_early_terminal_no_inferred_switch() {
    let mut c = Early::default();
    let r = run("early_finished", &mut c).unwrap();
    assert_eq!(c.calls, 1);
    assert_eq!(r.summary.status, RS::Stopped(ES::Finished));
    assert_eq!(r.summary.next_ordinal, 0);
    assert_eq!(r.summary.active_program, r.evidence.left.descriptor);
    assert_eq!(r.summary.current.state.time_bits, 0.125f64.to_bits());
}
#[derive(Default)]
struct Pending {
    calls: usize,
    stop: bool,
    last: Option<Desc>,
}
impl NativePhysicsTextEventPlanConsumerV1 for Pending {
    #[inline(never)]
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        let d = start(s, 2);
        let f = segment(s, 0, d, 1.5, 2., true);
        let right = s.evidence().right.descriptor;
        let guess = s.event_guess().owner_id();
        let e = s.step().unwrap_err();
        assert_eq!(e.ordinal, 0);
        assert_eq!(e.status, RS::RestartPending);
        assert_eq!(e.selection.unwrap().authorized, 64);
        assert!(matches!(
            &e.cause,
            NativeMnaAdaptiveBeGuardTransitionRosterStepCauseV1::Restart { .. }
        ));
        let p = s.runner().pending_restart().unwrap();
        let d = p.event_descriptor();
        assert_eq!(d.program, right);
        assert_eq!(d.state.x_owner_id, guess);
        assert_eq!(d.state.time_bits, f.state.time_bits);
        assert_eq!(d.state.predecessor_lineage_id, Some(f.state.lineage_id));
        assert_eq!(d.state.method, NativeMnaEvaluationMethodV1::Event);
        values(p.event_as_slice(), 3.);
        powers(
            p.event_receipt()
                .event
                .acceptance
                .acceptance
                .physical
                .physical,
            3.,
            false,
        );
        let before = s.job_snapshot().unwrap();
        let e = s.step().unwrap_err();
        assert_eq!(e.ordinal, 0);
        assert_eq!(e.status, RS::RestartPending);
        assert!(e.selection.is_none() && e.active_selection_work.is_none());
        assert!(matches!(
            &e.cause,
            NativeMnaAdaptiveBeGuardTransitionRosterStepCauseV1::Restart { .. }
        ));
        let after = s.job_snapshot().unwrap();
        assert_eq!(after.work_spent - before.work_spent, 256);
        assert_eq!(s.runner().pending_restart().unwrap().event_descriptor(), d);
        self.last = Some(d);
        if self.stop {
            Err(NativePhysicsTextEventPlanConsumerStopV1)
        } else {
            Ok(())
        }
    }
}
#[inline(never)]
fn pending_case(stop: bool) {
    let mut c = Pending {
        stop,
        ..Default::default()
    };
    let e = run("pending", &mut c).unwrap_err();
    assert_eq!(c.calls, 1);
    assert_eq!(e.stage, Stage::Consumer);
    let Cause::Consumer {
        stop_requested,
        last_step_error: Some(last),
    } = e.cause
    else {
        panic!("actual consumer error")
    };
    assert_eq!(stop_requested, stop);
    assert_eq!(last.status, RS::RestartPending);
    assert_eq!(last.ordinal, 0);
    let s = e.summary.unwrap();
    assert_eq!(s.current, c.last.unwrap());
    assert_eq!(s.status, RS::RestartPending);
    assert_eq!(s.next_ordinal, 0);
    assert!(s.pending_event.is_some());
    assert!(s.older.is_none() && s.pending_midpoint.is_none() && s.pending_endpoint.is_none());
    assert!(
        e.evidence.is_some() && e.initial.is_some() && e.local_begin.is_some() && e.job.is_some()
    );
}
#[test]
fn text3_pending_consumer_ok_preserves_real_error() {
    pending_case(false);
}
#[test]
fn text3_pending_consumer_stop_preserves_real_error() {
    pending_case(true);
}
#[derive(Default)]
struct Count(usize);
impl NativePhysicsTextEventPlanConsumerV1 for Count {
    fn consume(&mut self, _: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.0 += 1;
        Err(NativePhysicsTextEventPlanConsumerStopV1)
    }
}
#[test]
fn text3_explicit_stop_without_hidden_step() {
    let mut c = Count::default();
    let e = run("two_events", &mut c).unwrap_err();
    assert_eq!(c.0, 1);
    assert_eq!(e.stage, Stage::Consumer);
    assert!(matches!(
        e.cause,
        Cause::Consumer {
            stop_requested: true,
            last_step_error: None
        }
    ));
    let s = e.summary.unwrap();
    assert_eq!(s.status, RS::SegmentReady);
    assert_eq!(s.next_ordinal, 0);
    assert_eq!(s.current.state.method, NativeMnaEvaluationMethodV1::Initial);
    assert!(s.pending_event.is_none() && s.pending_endpoint.is_none());
}
#[inline(never)]
fn bad(name: &str, stage: Stage, kind: u8) {
    let mut c = Count::default();
    let e = run(name, &mut c).unwrap_err();
    assert_eq!(c.0, 0, "{name}");
    assert_eq!(e.stage, stage, "{name}: {e:?}");
    assert!(e.evidence.is_none() && e.summary.is_none() && e.initial.is_none());
    match kind {
        0 => assert!(matches!(
            e.cause,
            Cause::Ingress {
                cause: NativePhysicsCauseV1::TextSyntax { .. }
            }
        )),
        1 => assert!(matches!(
            e.cause,
            Cause::Ingress {
                cause: NativePhysicsCauseV1::TextUnit { .. }
            }
        )),
        2 => assert!(matches!(
            e.cause,
            Cause::Ingress {
                cause: NativePhysicsCauseV1::TextCount { .. }
            }
        )),
        3 => assert!(matches!(
            e.cause,
            Cause::Ingress {
                cause: NativePhysicsCauseV1::Drive { .. }
            }
        )),
        4 => assert!(matches!(
            e.cause,
            Cause::RosterBind {
                error: NativeMnaAdaptiveBeGuardTransitionRosterBindErrorV1 {
                    cause: NativeMnaAdaptiveBeGuardTransitionRosterBindCauseV1::Input {
                        code: NativeMnaAdaptiveBeGuardTransitionRosterCodeV1::SameProgram
                    },
                    ..
                }
            }
        )),
        _ => panic!("unknown fixture"),
    }
}
#[test]
fn text3_invalid_ingress_never_calls_consumer() {
    bad("bad_selector", Stage::Rows, 0);
    bad("bad_threshold_unit", Stage::InitialSegment, 1);
    bad("bad_ordinal", Stage::Rows, 2);
    bad("bad_surplus", Stage::End, 0);
    bad("bad_eof", Stage::End, 0);
    bad("bad_right_program", Stage::RightDrive, 3);
    bad("bad_adjacent", Stage::RosterBind, 4);
    bad("bad_guess_unit", Stage::EventGuess, 1);
}
