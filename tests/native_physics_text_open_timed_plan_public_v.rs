//! N5b2f1 independent actual open Text5 scoped consumer. No F2 CLI assumption.
#![cfg(feature = "runtime-scalable-value-experimental")]
#![allow(clippy::result_large_err)]
use ruat::resource_context_v1::{ResourceLimitsV1, ledger_v1::*};
use std::{path::PathBuf, sync::atomic::AtomicBool};
static NO: AtomicBool = AtomicBool::new(false);
type Session<'s, 'r, 'a, 'j, 'c> = NativePhysicsTextOpenTimedPlanSessionV1<'s, 'r, 'a, 'j, 'c>;
type Opt = NativePhysicsTextTimedPlanOptionsV1;
type Stop = NativePhysicsTextTimedPlanConsumerStopV1;
type Stage = NativePhysicsTextTimedPlanStageV1;
type Cause = NativePhysicsTextOpenTimedPlanCauseV1;
type Receipt = NativePhysicsTextOpenTimedPlanReceiptV1;
type Error = NativePhysicsTextOpenTimedPlanRunErrorV1;
type Pull<'j> = NativeMnaDrivenOpenTimedEventPullV1<'j>;
type Gauge = NativeMnaVoltageGaugeOutcomeV1;
type Rank = NativeCscRankOutcomeV1;
type Proof = NativeCscRankProofV1;
type Desc = NativeMnaDrivenAcceptedStateDescriptorV1;
fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("validation/native-text-open-timed-plan-v/fixtures")
        .join(format!("{name}.txt"))
}
fn opts(name: &str) -> Opt {
    Opt {
        limits: ResourceLimitsV1 {
            resident_bytes: 256 << 20,
            work_credits: 1_000_000_000_000,
            payload_bytes: 256 << 20,
            disk_bytes: 0,
            workers: 1,
        },
        slots: LedgerSlotsV1 {
            jobs: 1,
            owners: 512,
            reservations: 512,
            pins: 512,
            metadata_bytes: 1_000_000,
        },
        input_bytes: std::fs::metadata(path(name)).unwrap().len(),
    }
}
fn run(name: &str, c: &mut dyn NativePhysicsTextOpenTimedPlanConsumerV1) -> Result<Receipt, Error> {
    run_native_physics_text_open_timed_plan_v1(&path(name), opts(name), c, &NO)
}
fn proof(r: &NativeMnaDrivenOpenAcceptanceReceiptV1, d: Desc, open: u64) {
    let a = &r.acceptance.acceptance;
    assert_eq!(r.acceptance.program, d.program);
    assert_eq!(a.state, d.state);
    assert_eq!(r.gauge.descriptor, a.nonlinear.final_eval_descriptor);
    assert_eq!(a.physical.descriptor, a.nonlinear.final_eval_descriptor);
    assert!(matches!(r.gauge.outcome, Gauge::Referenced { .. }));
    assert_eq!(r.gauge.open_devices, open);
    assert_eq!(r.canonical.matrix, r.rank.matrix);
    assert!(matches!(r.rank.outcome, Rank::Proven { .. }));
    let e = a.nonlinear.final_eval_descriptor;
    assert_eq!(r.canonical.matrix.nnz, e.numeric_nnz);
    assert_eq!(r.canonical.matrix.value_owner, e.output_owner_ids[2]);
    assert_eq!(r.previous_lineage_id, d.state.predecessor_lineage_id);
    assert_eq!(a.time_validation.authorized, 64);
    assert_eq!(a.publication.authorized, 64);
    assert_eq!(
        r.canonical.prepaid,
        2 * (u128::from(d.state.source.unknowns) + 1)
            + u128::from(d.state.source.unknowns)
            + 4 * u128::from(e.numeric_nnz)
    );
}
fn near(a: f64, b: f64) {
    assert!(a.is_finite() && (a - b).abs() <= 64. * f64::EPSILON * b.abs().max(1.));
}
struct Score {
    fixed: bool,
    large: bool,
    positive: bool,
    steps: usize,
    confirm: bool,
    last: Option<Desc>,
    calls: u64,
}
impl NativePhysicsTextOpenTimedPlanConsumerV1 for Score {
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        let n = if self.large { 100_000 } else { 1 };
        let count = if self.large { 2 } else { 3 };
        let schedule = if self.large { 4 } else { 6 };
        let e = s.evidence();
        assert_eq!(e.structure.source.nodes, n);
        assert_eq!(e.structure.source.devices, 2 * n);
        assert_eq!(e.guess_count, if self.fixed { 2 } else { n });
        assert_eq!(e.program_count, count);
        assert_eq!(e.initial_program_index, 0);
        assert_eq!(e.schedule.descriptor.schema_version, 2);
        assert_eq!(e.schedule.descriptor.count, schedule);
        assert_eq!(e.roster.descriptor.schedule, e.schedule.descriptor);
        assert_eq!(e.roster.descriptor.row_count, count - 1);
        assert_eq!(
            e.roster.scan.authorized,
            16 * u128::from(schedule) + 64 * u128::from(count - 1)
        );
        assert_eq!(e.initial_program, *s.program_bind_receipt(0).unwrap());
        for i in 0..count {
            let r = s.program_bind_receipt(i).unwrap();
            assert_eq!(r.descriptor.schema_version, 3);
            assert_eq!(r.descriptor.source, e.structure.source);
            assert_eq!(r.descriptor.source_count, n);
            assert_eq!(r.descriptor.knot_count, 2);
            for k in 0..i {
                let prior = s.program_bind_receipt(k).unwrap();
                assert_ne!(
                    prior.descriptor.drive_owner_ids,
                    r.descriptor.drive_owner_ids
                );
            }
        }
        assert!(s.program_bind_receipt(count).is_none());
        assert!(e.program_pins_actual_capacity_bytes >= e.program_pins_requested_bytes);
        assert!(e.bound_programs_actual_capacity_bytes >= e.bound_programs_requested_bytes);
        assert!(e.rows_actual_capacity_bytes >= e.rows_requested_bytes);
        assert_eq!(
            u128::from(e.rows_requested_bytes),
            e.roster.descriptor.borrowed_row_bytes
        );
        assert!(
            s.job_snapshot().unwrap().pending_bytes
                >= e.program_pins_actual_capacity_bytes
                    + e.bound_programs_actual_capacity_bytes
                    + e.rows_actual_capacity_bytes
        );
        let first = s.runner().current_descriptor();
        assert_eq!(first.state.x_owner_id, e.initial_guess_owner_id);
        assert_eq!(first.state.lineage_id, 1);
        assert!(s.runner().older_descriptor().is_none());
        if self.fixed {
            assert_eq!(s.runner().current_as_slice(), [2., -2.]);
        } else {
            assert!(s.runner().current_as_slice().iter().all(|x| *x == 0.));
        }
        for k in 1..=self.steps {
            self.step(s, k, n);
        }
        self.last = Some(s.runner().current_descriptor());
        if self.confirm {
            let before = s.job_snapshot().unwrap();
            for _ in 0..2 {
                let r = s.step().unwrap();
                assert!(
                    r.selection.is_none()
                        && matches!(r.outcome,Pull::Finished{last_step_index}if last_step_index==self.steps as u64)
                );
                assert_eq!(s.job_snapshot().unwrap().work_spent, before.work_spent);
            }
        }
        Ok(())
    }
}
impl Score {
    #[inline(never)]
    fn step(&mut self, s: &mut Session<'_, '_, '_, '_, '_>, k: usize, n: u64) {
        let old = s.runner().current_descriptor();
        let older = s.runner().older_descriptor();
        let target = [0., 1., 1., 2., 2., 3.][k];
        let p = if k < 2 {
            0
        } else if k < 4 {
            1
        } else {
            2
        };
        let program = s.program_bind_receipt(p).unwrap().descriptor;
        let open = if p == 1 && !self.positive { n } else { 0 };
        let r = s.step().unwrap();
        let now = s.runner().current_descriptor();
        assert_eq!(now.state.time_bits, f64::to_bits(target));
        assert_eq!(now.state.lineage_id, old.state.lineage_id + 1);
        assert_eq!(now.state.step_index, k as u64);
        assert_eq!(now.state.predecessor_lineage_id, Some(old.state.lineage_id));
        assert_eq!(now.program, program);
        assert_eq!(s.runner().active_program(), program);
        if self.fixed {
            near(s.runner().current_as_slice()[0], 2.);
            near(
                s.runner().current_as_slice()[1],
                if open == 0 { -2. } else { 0. },
            );
        } else {
            assert!(s.runner().current_as_slice().iter().all(|v| *v == 0.));
        }
        match r.outcome {
            Pull::Event {
                selection,
                acceptance,
                previous,
                retired,
            } => {
                let q = r.selection.unwrap();
                assert_eq!(
                    (
                        q.row_index,
                        q.schedule_ordinal,
                        q.right_program,
                        q.work.authorized
                    ),
                    (
                        if k == 2 { 0 } else { 1 },
                        k as u64,
                        program,
                        if k == 2 && !self.large { 128 } else { 64 }
                    )
                );
                assert_eq!(
                    (
                        selection.ordinal,
                        selection.method_tag,
                        selection.target_time_bits,
                        selection.work.authorized
                    ),
                    (k as u64, 3, target.to_bits(), 16)
                );
                assert_eq!(now.state.time_bits, old.state.time_bits);
                assert_eq!(now.state.h_bits, None);
                assert_eq!(previous.descriptor(), old);
                assert_eq!(
                    retired
                        .as_ref()
                        .map(NativeMnaDrivenRetiredStateV1::descriptor),
                    older
                );
                assert!(s.runner().older_descriptor().is_none());
                assert_eq!(acceptance.previous_program, old.program);
                proof(&acceptance.acceptance, now, open);
                let phy = acceptance
                    .acceptance
                    .acceptance
                    .acceptance
                    .physical
                    .physical;
                assert_eq!(phy.energy, None);
                if self.fixed {
                    near(phy.source_delivered_w, if open == 0 { 4. } else { 0. });
                    near(phy.resistor_absorbed_w, if open == 0 { 4. } else { 0. });
                }
                if k == 2 {
                    assert!(
                        matches!(acceptance.acceptance.acceptance.sample,NativeMnaDrivePwlReceiptV1::Interpolated(q) if q.initialized_values==n&&q.interpolation_work.authorized==512*u128::from(n))
                    );
                } else {
                    assert!(
                        matches!(acceptance.acceptance.acceptance.sample,NativeMnaDrivePwlReceiptV1::Exact(q) if q.descriptor.knot_index==0)
                    );
                }
                if self.large {
                    assert_eq!(acceptance.acceptance.canonical.matrix.nnz, 3 * n - 2);
                    assert_eq!(
                        acceptance.acceptance.rank.outcome,
                        Rank::Proven {
                            proof: Proof::WeaklyChainedDominant
                        }
                    );
                    assert_eq!(acceptance.acceptance.rank.reached_rows, n);
                    assert_eq!(acceptance.acceptance.rank.strict_rows, 1);
                }
            }
            Pull::Advanced {
                selection,
                acceptance,
                retired,
            } => {
                assert!(r.selection.is_none());
                assert_eq!(
                    (
                        selection.ordinal,
                        selection.method_tag,
                        selection.work.authorized
                    ),
                    (k as u64, 1, 16)
                );
                proof(&acceptance, now, open);
                assert_eq!(s.runner().older_descriptor(), Some(old));
                assert_eq!(
                    retired
                        .as_ref()
                        .map(NativeMnaDrivenRetiredStateV1::descriptor),
                    older
                );
            }
            _ => panic!("actual physical transition"),
        }
    }
}
fn score(fixed: bool, large: bool, positive: bool, steps: usize, confirm: bool) -> Score {
    Score {
        fixed,
        large,
        positive,
        steps,
        confirm,
        last: None,
        calls: 0,
    }
}
#[test]
fn actual_two_events_fixed_voltage_and_pure_conductance() {
    for (name, fixed, positive) in [
        ("fixed_two_v", true, false),
        ("pure_g", false, false),
        ("positive_text5", false, true),
    ] {
        let mut s = score(fixed, false, positive, 5, true);
        let r = run(name, &mut s).unwrap();
        assert_eq!(s.calls, 1);
        assert_eq!(r.summary.current, s.last.unwrap());
        assert_eq!(r.summary.last_step_index, 5);
        assert!(r.summary.exhausted && r.summary.terminal_confirmed);
        assert_eq!(r.evidence.file_bytes, opts(name).input_bytes);
        proof(
            &r.initial.acceptance,
            NativeMnaDrivenAcceptedStateDescriptorV1 {
                state: r.initial.acceptance.acceptance.acceptance.state,
                program: r.initial.acceptance.acceptance.program,
            },
            0,
        );
    }
}
#[test]
fn early_return_is_not_terminal_confirmation() {
    for (steps, exhausted) in [(0, false), (2, false), (5, true)] {
        let mut s = score(false, false, false, steps, false);
        let r = run("pure_g", &mut s).unwrap();
        assert_eq!(r.summary.last_step_index, steps as u64);
        assert_eq!(r.summary.exhausted, exhausted);
        assert!(!r.summary.terminal_confirmed);
        assert_eq!(r.summary.current, s.last.unwrap());
    }
}
#[test]
#[ignore = "actual connected 100k authored file, 200k devices"]
fn actual_100k_text5_automatic_open_event() {
    let mut s = score(false, true, false, 3, true);
    let r = run("scale_100k", &mut s).unwrap();
    assert_eq!(s.calls, 1);
    assert_eq!(r.summary.last_step_index, 3);
    assert!(r.summary.exhausted && r.summary.terminal_confirmed);
    assert_eq!(r.evidence.structure.source.nodes, 100_000);
    assert_eq!(r.evidence.structure.source.devices, 200_000);
    assert_eq!(r.evidence.file_bytes, opts("scale_100k").input_bytes);
}
#[derive(Default)]
struct Never(u64);
impl NativePhysicsTextOpenTimedPlanConsumerV1 for Never {
    fn consume(&mut self, _: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.0 += 1;
        panic!("invalid file reached real consumer")
    }
}
#[test]
fn malformed_text5_and_exact_old_marker_no_callback() {
    for (name, stage, pi, ti) in [
        ("old_marker", Stage::Header, None, None),
        ("negative_base", Stage::Source, None, None),
        ("negative_drive", Stage::ProgramBind, Some(1), None),
        ("wrong_unit", Stage::Parameters, None, None),
        ("wrong_drive_unit", Stage::ProgramAmplitudes, Some(1), None),
        ("nonfinite", Stage::Parameters, None, None),
        ("bad_eof", Stage::End, None, None),
        ("extra_eof", Stage::End, None, None),
        ("missing_row", Stage::RosterBind, None, None),
        ("extra_row", Stage::RosterBind, None, None),
        ("misaligned", Stage::RosterBind, None, None),
        ("same_program", Stage::RosterBind, None, None),
        ("unknown_transition", Stage::Rows, None, Some(0)),
        ("unknown_driven", Stage::ProgramAmplitudes, Some(0), None),
        ("event_time", Stage::ScheduleBind, None, None),
        ("event_phase", Stage::ScheduleBind, None, None),
        ("initial_out", Stage::Extent, None, None),
    ] {
        let mut c = Never::default();
        let e = run(name, &mut c).unwrap_err();
        assert_eq!(
            (e.stage, e.program_index, e.transition_index),
            (stage, pi, ti),
            "{name}: {e:?}"
        );
        assert_eq!(c.0, 0);
        assert!(e.evidence.is_none() && e.initial.is_none() && e.summary.is_none());
        match name {
            "negative_drive" => assert!(
                matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::Drive{error}} if matches!(error.cause,NativeMnaDriveCauseV1::Input{code:NativeMnaDriveCodeV1::NegativeConductance,..}))
            ),
            "missing_row" | "extra_row" | "misaligned" | "same_program" => {
                let wanted = match name {
                    "missing_row" => NativeMnaDrivenTimedEventRosterCodeV1::MissingRow,
                    "extra_row" => NativeMnaDrivenTimedEventRosterCodeV1::ExtraRow,
                    "misaligned" => NativeMnaDrivenTimedEventRosterCodeV1::MisalignedRow,
                    _ => NativeMnaDrivenTimedEventRosterCodeV1::SameProgram,
                };
                assert!(
                    matches!(e.cause,Cause::RosterBind{error}if matches!(error.cause,NativeMnaDrivenTimedEventRosterCauseV1::Input{code}if code==wanted))
                );
            }
            _ => assert!(matches!(e.cause, Cause::Ingress { .. })),
        }
    }
    let mut c = Never::default();
    let e = run("overflow_counts", &mut c).unwrap_err();
    assert!(matches!(
        e.stage,
        Stage::Extent | Stage::Header | Stage::Source
    ));
    assert_eq!(c.0, 0);
    let mut c = Never::default();
    let mut o = opts("pure_g");
    o.input_bytes -= 1;
    let e =
        run_native_physics_text_open_timed_plan_v1(&path("pure_g"), o, &mut c, &NO).unwrap_err();
    assert!(matches!(
        e.cause,
        Cause::Ingress {
            cause: NativePhysicsCauseV1::InputLimit { .. }
        }
    ));
    assert_eq!(c.0, 0);
}
#[derive(Default)]
struct Floating {
    prior: Option<Desc>,
    older: Option<Desc>,
    calls: u64,
}
impl NativePhysicsTextOpenTimedPlanConsumerV1 for Floating {
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        assert!(matches!(s.step().unwrap().outcome, Pull::Advanced { .. }));
        self.prior = Some(s.runner().current_descriptor());
        self.older = s.runner().older_descriptor();
        let active = s.runner().active_program();
        for _ in 0..2 {
            let e = s.step().unwrap_err();
            assert!(
                matches!(e,NativeMnaDrivenOpenTimedEventRosterErrorV1::Timed{selection:Some(q),error:NativeMnaDrivenOpenTimedEventErrorV1::Event{selection,error}} if q.schedule_ordinal==2 && q.row_index==0 && selection.ordinal==2 && matches!(error.cause,NativeMnaDrivenOpenEventAcceptanceCauseV1::Diagnostic{cause:NativeMnaOpenDiagnosticCauseV1::Floating,..}) && matches!(error.diagnostics.gauge.unwrap().outcome,Gauge::Floating{..}) && error.diagnostics.rank.is_none())
            );
            assert_eq!(Some(s.runner().current_descriptor()), self.prior);
            assert_eq!(s.runner().older_descriptor(), self.older);
            assert_eq!(s.runner().active_program(), active);
        }
        Ok(())
    }
}
#[test]
fn actual_floating_event_failure_keeps_last_committed_prefix() {
    let mut c = Floating::default();
    let e = run("floating", &mut c).unwrap_err();
    assert_eq!(c.calls, 1);
    assert_eq!(e.stage, Stage::Consumer);
    assert!(matches!(
        e.cause,
        Cause::Consumer {
            stop_requested: false,
            last_step_error: Some(NativeMnaDrivenOpenTimedEventRosterErrorV1::Timed {
                selection: Some(_),
                ..
            })
        }
    ));
    let summary = e.summary.unwrap();
    assert_eq!(Some(summary.current), c.prior);
    assert_eq!(summary.older, c.older);
    assert_eq!(summary.last_step_index, 1);
    assert!(!summary.exhausted && !summary.terminal_confirmed);
    assert!(e.evidence.is_some() && e.initial.is_some() && e.job.is_some());
}
#[derive(Default)]
struct StrictPositive {
    last: Option<Desc>,
    calls: u64,
}
impl NativePhysicsTextTimedPlanConsumerV1 for StrictPositive {
    fn consume(
        &mut self,
        s: &mut NativePhysicsTextTimedPlanSessionV1<'_, '_, '_, '_, '_>,
    ) -> Result<(), Stop> {
        self.calls += 1;
        assert_eq!(s.evidence().initial_program.descriptor.schema_version, 2);
        for _ in 1..6 {
            let _ = s.step().unwrap();
            assert_eq!(s.runner().current_as_slice(), [0.]);
        }
        self.last = Some(s.runner().current_descriptor());
        assert!(matches!(
            s.step().unwrap().outcome,
            NativeMnaDrivenTimedEventPullV1::Finished { last_step_index: 5 }
        ));
        Ok(())
    }
}
#[test]
fn strict4_remains_distinct_and_positive_equivalent() {
    let mut old = StrictPositive::default();
    let r = run_native_physics_text_timed_plan_v1(
        &path("positive_text4"),
        opts("positive_text4"),
        &mut old,
        &NO,
    )
    .unwrap();
    assert_eq!(old.calls, 1);
    assert!(r.summary.exhausted && r.summary.terminal_confirmed);
    let before = old.calls;
    let e = run_native_physics_text_timed_plan_v1(
        &path("positive_text5"),
        opts("positive_text5"),
        &mut old,
        &NO,
    )
    .unwrap_err();
    assert_eq!(e.stage, Stage::Header);
    assert_eq!(old.calls, before);
    let mut new = score(false, false, true, 5, true);
    let n = run("positive_text5", &mut new).unwrap();
    assert_eq!(n.summary.last_step_index, r.summary.last_step_index);
    assert_eq!(
        n.summary.current.state.time_bits,
        r.summary.current.state.time_bits
    );
    assert_eq!(
        n.summary.current.state.method,
        r.summary.current.state.method
    );
    assert_eq!(
        n.summary.current.state.lineage_id,
        r.summary.current.state.lineage_id
    );
}
