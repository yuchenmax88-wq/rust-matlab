//! N5a3b2a independent frozen exact SI Text4 host and actual predictor.
#![cfg(feature = "runtime-scalable-value-experimental")]
#![allow(clippy::result_large_err)]
use ruat::resource_context_v1::{ResourceLimitsV1, ledger_v1::*};
use std::{path::PathBuf, sync::atomic::AtomicBool};
static NO: AtomicBool = AtomicBool::new(false);
type Session<'s, 'r, 'a, 'j, 'c> = NativePhysicsTextTimedPlanSessionV1<'s, 'r, 'a, 'j, 'c>;
type Opt = NativePhysicsTextTimedPlanOptionsV1;
type Stage = NativePhysicsTextTimedPlanStageV1;
type Cause = NativePhysicsTextTimedPlanCauseV1;
type Stop = NativePhysicsTextTimedPlanConsumerStopV1;
type Receipt = NativePhysicsTextTimedPlanReceiptV1;
type Error = NativePhysicsTextTimedPlanRunErrorV1;
type Desc = NativeMnaDrivenAcceptedStateDescriptorV1;
const T: [f64; 8] = [0., 1., 1., 2., 2., 3., 4., 4.];
const TAG: [u64; 8] = [0, 1, 3, 1, 3, 1, 2, 3];
const S: [f64; 8] = [1., 2., 3., 4., 3., 4., 5., 5.];
const P: [u64; 8] = [1, 1, 0, 0, 1, 1, 1, 2];
const W: [f64; 8] = [10., 26., 25., 41., 50., 82., 122., 122.];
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
        input_bytes: 4 << 20,
    }
}
fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("validation/native-text-timed-plan-v/fixtures")
        .join(format!("{name}.txt"))
}
fn run(name: &str, c: &mut dyn NativePhysicsTextTimedPlanConsumerV1) -> Result<Receipt, Error> {
    run_native_physics_text_timed_plan_v1(&path(name), opts(), c, &NO)
}
fn near(a: f64, b: f64) {
    assert!(
        a.is_finite() && (a - b).abs() <= 64. * f64::EPSILON * b.abs().max(1.),
        "{a:?} != {b:?}"
    );
}
fn state(v: &[f64], s: f64) {
    assert_eq!(v.len(), 6);
    for (a, b) in v.iter().zip([s + 1., s, s + 1., s, 0., 0.]) {
        near(*a, b);
    }
}
fn power(p: NativeMnaPhysicalReceiptV1, w: f64, tag: u64) {
    near(p.source_delivered_w, w);
    near(p.resistor_absorbed_w, w);
    near(p.capacitor_absorbed_w, 0.);
    near(p.inductor_absorbed_w, 0.);
    near(p.capacitor_stored_j, 1.);
    near(p.power_balance_w, 0.);
    assert!(
        p.max_storage_relative <= 64. * f64::EPSILON && p.max_kcl_relative <= 64. * f64::EPSILON
    );
    match tag {
        0 | 3 => assert_eq!(p.energy, None),
        1 => {
            let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = p.energy else {
                panic!("real BE")
            };
            near(e.source_work_j, w);
            near(e.resistor_work_j, w);
            near(e.capacitor_change_j, 0.);
            near(e.capacitor_be_damping_j, 0.);
        }
        2 => {
            let Some(NativeRlcIntervalEnergyV1::Bdf2(e)) = p.energy else {
                panic!("real BDF2")
            };
            near(e.source_work_j, w);
            near(e.resistor_work_j, w);
            near(e.capacitor_change_j, 0.);
            near(e.capacitor_discrete_defect_j, 0.);
        }
        _ => unreachable!(),
    }
}
fn check_programs(
    s: &Session<'_, '_, '_, '_, '_>,
    count: u64,
    initial: u64,
    rows: u64,
    schedule_count: u64,
) {
    let e = s.evidence();
    assert_eq!(e.program_count, count);
    assert_eq!(e.initial_program_index, initial);
    assert_eq!(e.initial_program, *s.program_bind_receipt(initial).unwrap());
    assert_eq!(e.guess_count, 6);
    assert_eq!(e.structure.source.nodes, 4);
    assert_eq!(e.structure.source.devices, 12);
    assert_eq!(e.structure.source.unknowns, 6);
    assert_eq!(e.schedule.descriptor.count, schedule_count);
    assert_eq!(e.schedule.descriptor.schema_version, 2);
    assert_eq!(e.roster.descriptor.schedule, e.schedule.descriptor);
    assert_eq!(e.roster.descriptor.row_count, rows);
    assert_eq!(
        e.roster.descriptor.initial_program,
        e.initial_program.descriptor
    );
    assert_eq!(
        e.schedule.scan_work.authorized,
        16 * u128::from(schedule_count)
    );
    assert_eq!(
        e.roster.scan.authorized,
        16 * u128::from(schedule_count) + 64 * u128::from(rows)
    );
    let mut owners = Vec::new();
    for i in 0..count {
        let r = s.program_bind_receipt(i).unwrap();
        let (d, k) = if count == 1 {
            (4, 2)
        } else {
            [(8, 3), (4, 2), (4, 2), (1, 1)][i as usize]
        };
        assert_eq!(
            (
                r.descriptor.schema_version,
                r.descriptor.source_count,
                r.descriptor.knot_count,
                r.descriptor.value_count
            ),
            (2, d, k, d * k)
        );
        assert_eq!(r.descriptor.source, e.structure.source);
        assert_eq!(r.metadata_work.authorized, 64);
        assert_eq!(
            r.scan_work.authorized,
            u128::from(16 * d + 8 * k + 9 * d * k)
        );
        for id in r.descriptor.drive_owner_ids {
            assert!(!owners.contains(&id));
            owners.push(id);
        }
    }
    assert!(s.program_bind_receipt(count).is_none());
    assert!(e.program_pins_actual_capacity_bytes >= e.program_pins_requested_bytes);
    assert!(e.bound_programs_actual_capacity_bytes >= e.bound_programs_requested_bytes);
    assert_eq!(
        u128::from(e.rows_requested_bytes),
        e.roster.descriptor.borrowed_row_bytes
    );
    assert!(e.rows_actual_capacity_bytes >= e.rows_requested_bytes);
    assert!(
        s.job_snapshot().unwrap().pending_bytes
            >= e.program_pins_actual_capacity_bytes
                + e.bound_programs_actual_capacity_bytes
                + e.rows_actual_capacity_bytes
    );
    assert_eq!(
        s.runner().current_descriptor().state.x_owner_id,
        e.initial_guess_owner_id
    );
    assert_eq!(s.runner().current_descriptor().state.step_index, 0);
    assert_eq!(s.runner().active_program(), e.initial_program.descriptor);
    assert!(s.runner().older_descriptor().is_none());
    state(s.runner().current_as_slice(), 1.);
}
#[inline(never)]
fn step(s: &mut Session<'_, '_, '_, '_, '_>, k: usize, one: bool) {
    let prev = s.runner().current_descriptor();
    let older = s.runner().older_descriptor();
    let expected_p = if one { 0 } else { P[k] };
    let expected = s.program_bind_receipt(expected_p).unwrap().descriptor;
    let (tag, t, sv, w) = if one {
        (
            [0, 1, 2][k],
            k as f64,
            k as f64 + 1.,
            2. * ((k as f64 + 2.).powi(2) + (k as f64 + 1.).powi(2)),
        )
    } else {
        (TAG[k], T[k], S[k], W[k])
    };
    let r = s.step().unwrap();
    let now = s.runner().current_descriptor();
    assert_eq!(now.state.step_index, k as u64);
    assert_eq!(now.state.time_bits, t.to_bits());
    assert_eq!(
        now.state.predecessor_lineage_id,
        Some(prev.state.lineage_id)
    );
    assert_eq!(now.state.lineage_id, prev.state.lineage_id + 1);
    assert_eq!(now.program, expected);
    assert_eq!(s.runner().active_program(), expected);
    assert_eq!(now.state.x_owner_id, s.runner().current_values().owner_id());
    state(s.runner().current_as_slice(), sv);
    match r.outcome {
        NativeMnaDrivenTimedEventPullV1::Event {
            selection,
            acceptance,
            previous,
            retired,
        } => {
            let q = r.selection.unwrap();
            let (i, work) = match k {
                2 => (0, 128),
                4 => (1, 64),
                7 => (2, 128),
                _ => unreachable!(),
            };
            assert_eq!(
                (
                    q.row_index,
                    q.schedule_ordinal,
                    q.work.authorized,
                    q.right_program
                ),
                (i, k as u64, work, expected)
            );
            assert_eq!(
                (
                    selection.ordinal,
                    selection.target_time_bits,
                    selection.method_tag,
                    selection.work.authorized
                ),
                (k as u64, t.to_bits(), 3, 16)
            );
            assert_eq!(tag, 3);
            assert_eq!(now.state.time_bits, prev.state.time_bits);
            assert_eq!(now.state.h_bits, None);
            assert_eq!(now.state.method, NativeMnaEvaluationMethodV1::Event);
            assert_eq!(previous.descriptor(), prev);
            assert_eq!(previous.values().owner_id(), prev.state.x_owner_id);
            state(previous.as_slice(), S[k - 1]);
            assert_eq!(
                retired
                    .as_ref()
                    .map(NativeMnaDrivenRetiredStateV1::descriptor),
                older
            );
            assert!(s.runner().older_descriptor().is_none());
            assert_eq!(acceptance.previous_program, prev.program);
            assert_eq!(acceptance.acceptance.program, expected);
            let ar = acceptance.acceptance.acceptance;
            assert_eq!(ar.state, now.state);
            assert_eq!(
                ar.initial_evaluation.descriptor.x_owner_id,
                prev.state.x_owner_id
            );
            assert_eq!(
                ar.physical.history_owner_ids,
                [Some(prev.state.x_owner_id), None]
            );
            near(
                s.runner().current_as_slice()[0] - s.runner().current_as_slice()[1],
                previous.as_slice()[0] - previous.as_slice()[1],
            );
            if k != 7 {
                assert!(ar.nonlinear.counts.directions_completed > 0);
            }
            power(ar.physical.physical, w, tag);
        }
        NativeMnaDrivenTimedEventPullV1::Advanced { selection, advance } => {
            assert!(r.selection.is_none());
            assert_eq!(
                (
                    selection.ordinal,
                    selection.target_time_bits,
                    selection.method_tag,
                    selection.work.authorized
                ),
                (k as u64, t.to_bits(), tag, 16)
            );
            assert_eq!(s.runner().older_descriptor(), Some(prev));
            assert_eq!(
                advance
                    .retired
                    .as_ref()
                    .map(NativeMnaDrivenRetiredStateV1::descriptor),
                older
            );
            let ar = match advance.receipt {
                NativeMnaDrivenTrajectoryStepReceiptV1::BackwardEuler(r) => {
                    assert_eq!(tag, 1);
                    assert_eq!(
                        r.acceptance.physical.history_owner_ids,
                        [Some(prev.state.x_owner_id), None]
                    );
                    r.acceptance
                }
                NativeMnaDrivenTrajectoryStepReceiptV1::Bdf2(r) => {
                    assert_eq!(tag, 2);
                    assert_eq!(
                        r.acceptance.acceptance.physical.history_owner_ids,
                        [
                            Some(prev.state.x_owner_id),
                            older.map(|x| x.state.x_owner_id)
                        ]
                    );
                    r.acceptance.acceptance
                }
            };
            assert_eq!(ar.state, now.state);
            assert_eq!(
                ar.initial_evaluation.descriptor.x_owner_id,
                prev.state.x_owner_id
            );
            assert!(ar.nonlinear.counts.directions_completed > 0);
            power(ar.physical.physical, w, tag);
        }
        _ => panic!("actual step before terminal"),
    }
}
struct Consumer {
    calls: u64,
    steps: usize,
    confirmed: bool,
    one: bool,
    large: bool,
    stop: bool,
    last: Option<Desc>,
}
impl NativePhysicsTextTimedPlanConsumerV1 for Consumer {
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        check_programs(
            s,
            if self.one { 1 } else { 4 },
            if self.one { 0 } else { 1 },
            if self.one { 0 } else { 3 },
            if self.one {
                3
            } else if self.large {
                100_000
            } else {
                8
            },
        );
        for k in 1..=self.steps {
            step(s, k, self.one);
        }
        self.last = Some(s.runner().current_descriptor());
        if self.confirmed {
            let before = s.job_snapshot().unwrap();
            for _ in 0..2 {
                let r = s.step().unwrap();
                assert!(r.selection.is_none());
                assert!(
                    matches!(r.outcome,NativeMnaDrivenTimedEventPullV1::Finished{last_step_index} if last_step_index==self.steps as u64)
                );
                assert_eq!(s.job_snapshot().unwrap().work_spent, before.work_spent);
            }
        }
        if self.stop {
            Err(NativePhysicsTextTimedPlanConsumerStopV1)
        } else {
            Ok(())
        }
    }
}
fn consumer(steps: usize, confirmed: bool) -> Consumer {
    Consumer {
        calls: 0,
        steps,
        confirmed,
        one: false,
        large: false,
        stop: false,
        last: None,
    }
}
#[test]
fn independent_p4_real_current_predictor_three_events() {
    let mut c = consumer(7, true);
    let r = run("four_programs", &mut c).unwrap();
    assert_eq!(c.calls, 1);
    assert_eq!(r.summary.current, c.last.unwrap());
    assert_eq!(r.summary.last_step_index, 7);
    assert_eq!(r.summary.schedule_count, 8);
    assert!(r.summary.exhausted && r.summary.terminal_confirmed);
    assert!(r.summary.older.is_none());
    assert_eq!(r.summary.active_program, r.summary.current.program);
    assert_eq!(
        r.evidence.file_bytes,
        std::fs::metadata(path("four_programs")).unwrap().len()
    );
    power(r.initial.acceptance.acceptance.physical.physical, 10., 0);
}
#[test]
fn truthful_early_and_terminal_without_confirm() {
    for (k, exhausted) in [(0, false), (4, false), (7, true)] {
        let mut c = consumer(k, false);
        let r = run("four_programs", &mut c).unwrap();
        assert_eq!(r.summary.last_step_index, k as u64);
        assert_eq!(r.summary.exhausted, exhausted);
        assert!(!r.summary.terminal_confirmed);
        assert_eq!(r.summary.current, c.last.unwrap());
    }
}
#[test]
fn one_program_no_event_and_real_finished() {
    let mut c = consumer(2, true);
    c.one = true;
    let r = run("one_program", &mut c).unwrap();
    assert_eq!(r.evidence.program_count, 1);
    assert_eq!(r.evidence.roster.descriptor.row_count, 0);
    assert_eq!(r.evidence.rows_actual_capacity_bytes, 0);
    assert_eq!(r.summary.last_step_index, 2);
    assert!(r.summary.exhausted && r.summary.terminal_confirmed);
    assert!(r.summary.older.is_some());
}
#[test]
#[ignore = "actual 100k authored rows, only first four genuine steps"]
fn actual_large_plan_early_return() {
    let mut c = consumer(4, false);
    c.large = true;
    let r = run("large_rows", &mut c).unwrap();
    assert_eq!(r.summary.schedule_count, 100_000);
    assert_eq!(r.summary.last_step_index, 4);
    assert!(!r.summary.exhausted && !r.summary.terminal_confirmed);
    assert_eq!(r.summary.current, c.last.unwrap());
}
#[test]
fn typed_consumer_stop() {
    let mut c = consumer(2, false);
    c.stop = true;
    let e = run("four_programs", &mut c).unwrap_err();
    assert_eq!(e.stage, Stage::Consumer);
    assert!(matches!(
        e.cause,
        Cause::Consumer {
            stop_requested: true,
            last_step_error: None
        }
    ));
    let s = e.summary.unwrap();
    assert_eq!(s.current, c.last.unwrap());
    assert_eq!(s.last_step_index, 2);
    assert!(!s.exhausted && !s.terminal_confirmed);
    assert!(e.evidence.is_some() && e.initial.is_some() && e.job.is_some());
}
struct BadConsumer {
    calls: u64,
    retries: u64,
    prior: Option<Desc>,
}
impl NativePhysicsTextTimedPlanConsumerV1 for BadConsumer {
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        assert_eq!(s.evidence().program_count, 2);
        assert_eq!(s.runner().current_as_slice(), [1., -1., 0.]);
        let r = s.step().unwrap();
        assert!(matches!(
            r.outcome,
            NativeMnaDrivenTimedEventPullV1::Advanced { .. }
        ));
        drop(r);
        let prev = s.runner().current_descriptor();
        let old = s.runner().older_descriptor();
        let active = s.runner().active_program();
        self.prior = Some(prev);
        for _ in 0..2 {
            let e = s.step().unwrap_err();
            let NativeMnaDrivenTimedEventRosterErrorV1::Timed {
                selection: Some(q),
                error:
                    NativeMnaDrivenTimedEventErrorV1::Event {
                        selection,
                        error:
                            NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                                error:
                                    NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                                        error,
                                        sample: Some(_),
                                    },
                            },
                    },
            } = e
            else {
                panic!("actual physical contradiction")
            };
            assert_eq!(
                (q.row_index, q.schedule_ordinal, q.work.authorized),
                (0, 2, 64)
            );
            assert_eq!(
                (
                    selection.ordinal,
                    selection.method_tag,
                    selection.work.authorized
                ),
                (2, 3, 16)
            );
            assert!(matches!(
                error.stage,
                NativeMnaInitialAcceptanceStageV1::Solve
                    | NativeMnaInitialAcceptanceStageV1::Physical
            ));
            self.retries += 1;
            assert_eq!(s.runner().current_descriptor(), prev);
            assert_eq!(s.runner().older_descriptor(), old);
            assert_eq!(s.runner().active_program(), active);
        }
        Ok(())
    }
}
#[test]
fn immutable_physical_refusal_stored_no_false_complete() {
    let mut c = BadConsumer {
        calls: 0,
        retries: 0,
        prior: None,
    };
    let e = run("incompatible", &mut c).unwrap_err();
    assert_eq!((c.calls, c.retries), (1, 2));
    assert_eq!(e.stage, Stage::Consumer);
    assert!(matches!(
        e.cause,
        Cause::Consumer {
            stop_requested: false,
            last_step_error: Some(NativeMnaDrivenTimedEventRosterErrorV1::Timed {
                selection: Some(_),
                ..
            })
        }
    ));
    let s = e.summary.unwrap();
    assert_eq!(s.current, c.prior.unwrap());
    assert_eq!(s.last_step_index, 1);
    assert_eq!(s.schedule_count, 3);
    assert!(!s.exhausted && !s.terminal_confirmed);
}
#[derive(Default)]
struct Never(u64);
impl NativePhysicsTextTimedPlanConsumerV1 for Never {
    fn consume(&mut self, _: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.0 += 1;
        panic!("invalid file reached consumer")
    }
}
#[test]
fn malformed_no_callback_before_eof_and_real_bind() {
    let cases = [
        ("p0", Stage::Extent, None, None),
        ("initial_out", Stage::Extent, None, None),
        ("wrong_program_ordinal", Stage::ProgramHeader, Some(0), None),
        ("d0", Stage::ProgramHeader, Some(0), None),
        ("k0", Stage::ProgramHeader, Some(0), None),
        ("large_dk", Stage::ProgramHeader, Some(0), None),
        ("wrong_g_unit", Stage::Parameters, None, None),
        ("zero_g", Stage::Source, None, None),
        ("negative_g_drive", Stage::ProgramBind, Some(0), None),
        (
            "wrong_g_drive_unit",
            Stage::ProgramAmplitudes,
            Some(0),
            None,
        ),
        ("unknown_transition", Stage::Rows, None, Some(0)),
        ("event_time", Stage::ScheduleBind, None, None),
        ("missing_row", Stage::RosterBind, None, None),
        ("extra_row", Stage::RosterBind, None, None),
        ("misaligned", Stage::RosterBind, None, None),
        ("alias", Stage::RosterBind, None, None),
        ("bad_eof", Stage::End, None, None),
        ("extra_eof", Stage::End, None, None),
        ("old_magic", Stage::Header, None, None),
    ];
    for (name, stage, pi, ti) in cases {
        let mut c = Never::default();
        let e = run(name, &mut c).unwrap_err();
        assert_eq!(
            (e.stage, e.program_index, e.transition_index),
            (stage, pi, ti),
            "{name}: {e:?}"
        );
        assert_eq!(c.0, 0);
        assert!(
            e.evidence.is_none() && e.initial.is_none() && e.summary.is_none(),
            "{name}"
        );
        // Offsets from actual authored raw tokens, not parser-generated expected data.
        let bytes = std::fs::read_to_string(path(name)).unwrap();
        let offset = match name {
            "p0" => Some(bytes.find("14 0 8").unwrap() + 3),
            "initial_out" => Some(bytes.find("8 3 6 4\n").unwrap() + 6),
            "unknown_transition" => Some(bytes.find("[transitions]\n2 4").unwrap() + 16),
            "wrong_g_unit" => Some(bytes.find("4 1 A\n").unwrap() + 4),
            _ => None,
        };
        if let Some(offset) = offset {
            let expected = offset as u64;
            match &e.cause {
                Cause::Ingress {
                    cause: NativePhysicsCauseV1::TextCount { offset },
                } if name != "wrong_g_unit" => assert_eq!(*offset, expected),
                Cause::Ingress {
                    cause: NativePhysicsCauseV1::TextUnit { offset },
                } if name == "wrong_g_unit" => assert_eq!(*offset, expected),
                _ => panic!("{name}: raw token offset refusal expected"),
            }
        }
        match (name, e.cause) {
            (
                "negative_g_drive",
                Cause::Ingress {
                    cause: NativePhysicsCauseV1::Drive { error },
                },
            ) => assert!(matches!(
                error.cause,
                NativeMnaDriveCauseV1::Input {
                    code: NativeMnaDriveCodeV1::NonPositiveConductance,
                    ..
                }
            )),
            ("missing_row" | "extra_row" | "misaligned" | "alias", Cause::RosterBind { error }) => {
                let code = match name {
                    "missing_row" => NativeMnaDrivenTimedEventRosterCodeV1::MissingRow,
                    "extra_row" => NativeMnaDrivenTimedEventRosterCodeV1::ExtraRow,
                    "misaligned" => NativeMnaDrivenTimedEventRosterCodeV1::MisalignedRow,
                    _ => NativeMnaDrivenTimedEventRosterCodeV1::SameProgram,
                };
                assert_eq!(
                    error.cause,
                    NativeMnaDrivenTimedEventRosterCauseV1::Input { code }
                );
            }
            (_, Cause::Ingress { .. }) => {}
            (_, other) => panic!("{name}: {other:?}"),
        }
    }
    for name in ["short", "unsupported_ordinal"] {
        let mut c = Never::default();
        let e = run(name, &mut c).unwrap_err();
        assert_eq!(c.0, 0);
        assert!(e.evidence.is_none() && e.initial.is_none());
        assert!(matches!(e.cause, Cause::Ingress { .. }));
    }
}
#[inline(never)]
fn direct_step<'j>(
    j: &'j JobBudgetV1,
    p: &mut NativeMnaDrivenTimedEventRosterPermitV1,
    c: &mut NativeMnaDrivenTimedEventRosterCursorV1<'_, '_, 'j>,
    k: usize,
) {
    let previous = c.current_descriptor();
    let out = j
        .pull_native_mna_driven_timed_event_roster_v1(p, c, None, gm(), pol(), &NO)
        .unwrap();
    state(c.current_as_slice(), S[k]);
    assert_eq!(c.current_descriptor().state.time_bits, T[k].to_bits());
    let ar = match out.outcome {
        NativeMnaDrivenTimedEventPullV1::Event { acceptance, .. } => {
            acceptance.acceptance.acceptance
        }
        NativeMnaDrivenTimedEventPullV1::Advanced { advance, .. } => match advance.receipt {
            NativeMnaDrivenTrajectoryStepReceiptV1::BackwardEuler(r) => r.acceptance,
            NativeMnaDrivenTrajectoryStepReceiptV1::Bdf2(r) => r.acceptance.acceptance,
        },
        _ => panic!("actual direct step"),
    };
    assert_eq!(
        ar.initial_evaluation.descriptor.x_owner_id,
        previous.state.x_owner_id
    );
    power(ar.physical.physical, W[k], TAG[k]);
}
fn gm() -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: 6,
        max_iterations: 128,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn pol() -> NativeMnaNonlinearPolicyV1 {
    NativeMnaNonlinearPolicyV1 {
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
    }
}
#[test]
fn independent_actual_direct_roster_comparison() {
    use ruat::resource_context_v1::ResourceRequestV1;
    let o = opts();
    let (ctx, mut permit) = create_native_mna_driven_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(o.limits),
        o.slots,
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(o.limits, &NO).unwrap();
    let x = u64::MAX;
    let mut raw = Vec::new();
    for k in 0..4 {
        raw.extend([2, 4, k, x, x]);
    }
    for k in 0..4 {
        raw.extend([10, k, 4, x, x]);
    }
    raw.extend([10, 0, 2, x, x, 10, 1, 3, x, x, 4, 0, 1, x, x, 4, 2, 3, x, x]);
    let r = j.import_u64(&raw, &NO).unwrap().0;
    let p = j
        .import_f64(
            &[99., 99., 99., 99., 1., 1., 1., 1., 1., 1., 1., 1., 1., 1.],
            &NO,
        )
        .unwrap()
        .0;
    let src = j.bind_native_mna_source_v2(4, &r, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ao = j.import_u64(&[0, 1, 2, 3], &NO).unwrap().0;
    let at = j.import_f64(&[0., 4.], &NO).unwrap().0;
    let av = j
        .import_f64(&[2., 1., 2., 1., 6., 5., 6., 5.], &NO)
        .unwrap()
        .0;
    let a = j
        .bind_native_mna_drive_program_v2(&s, &ao, &at, &av, &NO)
        .unwrap()
        .0;
    let bo = j.import_u64(&[0, 1, 2, 3, 4, 5, 6, 7], &NO).unwrap().0;
    let bt = j.import_f64(&[0., 2., 4.], &NO).unwrap().0;
    let bv = j
        .import_f64(
            &[
                1.5, 1., 1.5, 1., 0.5, 0.5, 0.5, 0.5, 2.5, 2., 2.5, 2., 0.5, 0.5, 0.5, 0.5, 3.5,
                3., 3.5, 3., 0.5, 0.5, 0.5, 0.5,
            ],
            &NO,
        )
        .unwrap()
        .0;
    let b = j
        .bind_native_mna_drive_program_v2(&s, &bo, &bt, &bv, &NO)
        .unwrap()
        .0;
    let co = j.import_u64(&[0, 1, 2, 3], &NO).unwrap().0;
    let ct = j.import_f64(&[0., 4.], &NO).unwrap().0;
    let cv = j
        .import_f64(&[2., 1., 2., 1., 6., 5., 6., 5.], &NO)
        .unwrap()
        .0;
    let c = j
        .bind_native_mna_drive_program_v2(&s, &co, &ct, &cv, &NO)
        .unwrap()
        .0;
    let ts = j.import_f64(&T, &NO).unwrap().0;
    let tags = j.import_u64(&TAG, &NO).unwrap().0;
    let plan = j
        .bind_native_mna_driven_schedule_v2(permit.timed_mut(), &ts, &tags, &NO)
        .unwrap()
        .0;
    let rr = [
        NativeMnaDrivenTimedEventRosterRowV1 {
            schedule_ordinal: 2,
            right_program: &b,
        },
        NativeMnaDrivenTimedEventRosterRowV1 {
            schedule_ordinal: 4,
            right_program: &a,
        },
        NativeMnaDrivenTimedEventRosterRowV1 {
            schedule_ordinal: 7,
            right_program: &c,
        },
    ];
    let (roster, _) = j
        .bind_native_mna_driven_timed_event_roster_v1(&permit, &plan, &s, &a, &rr, &NO)
        .unwrap();
    let g = j.import_f64(&[2., 1., 2., 1., 0., 0.], &NO).unwrap().0;
    let (mut cur, i) = j
        .start_native_mna_driven_timed_event_roster_v1(&mut permit, &roster, &g, gm(), pol(), &NO)
        .unwrap();
    power(i.acceptance.acceptance.physical.physical, 10., 0);
    for k in 1..8 {
        direct_step(&j, &mut permit, &mut cur, k);
    }
    let done = j
        .pull_native_mna_driven_timed_event_roster_v1(&mut permit, &mut cur, None, gm(), pol(), &NO)
        .unwrap();
    assert!(matches!(
        done.outcome,
        NativeMnaDrivenTimedEventPullV1::Finished { last_step_index: 7 }
    ));
}

struct LegacyNever;
impl NativePhysicsTextEventPlanConsumerV1 for LegacyNever {
    fn consume(
        &mut self,
        _: &mut NativePhysicsTextEventPlanSessionV1<'_, '_, '_, '_, '_>,
    ) -> Result<(), NativePhysicsTextEventPlanConsumerStopV1> {
        panic!("old syntax must not reach consumer")
    }
}
#[test]
fn old_text3_positive_g_and_text4_magic_stay_rejected() {
    let o = opts();
    let opt = NativePhysicsTextEventPlanOptionsV1 {
        limits: o.limits,
        slots: o.slots,
        input_bytes: o.input_bytes,
    };
    let e = run_native_physics_text_event_plan_v1(&path("legacy_g"), opt, &mut LegacyNever, &NO)
        .unwrap_err();
    assert_eq!(e.stage, NativePhysicsTextEventPlanStageV1::Topology);
    let e =
        run_native_physics_text_event_plan_v1(&path("four_programs"), opt, &mut LegacyNever, &NO)
            .unwrap_err();
    assert_eq!(e.stage, NativePhysicsTextEventPlanStageV1::Header);
}
