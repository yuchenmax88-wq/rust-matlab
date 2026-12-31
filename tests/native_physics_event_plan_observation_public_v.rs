//! N4d3b independent pre-code schema5 numerical/CLI proof.
#![cfg(feature = "runtime-scalable-value-experimental")]
#![allow(clippy::too_many_arguments, clippy::result_large_err)]
use ruat::resource_context_v1::{ResourceLimitsV1, ledger_v1::*};
use std::{
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::AtomicBool,
};
static NO: AtomicBool = AtomicBool::new(false);
type Options = NativePhysicsTextEventPlanObservationOptionsV1;
type Progress = NativePhysicsTextEventPlanObservationProgressV1;
type R = NativePhysicsTextEventPlanObservationRunReceiptV1;
type E = NativePhysicsTextEventPlanObservationRunErrorV1;
type RS = NativeMnaAdaptiveBeGuardTransitionRosterStatusV1;
type ES = NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1;
type Sel = NativePhysicsObservationSelectionV2;
fn options(selection: Sel) -> Options {
    Options {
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
        response_bytes: 1 << 20,
        selection,
    }
}
fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("validation/native-event-plan-observation-v/fixtures")
        .join(format!("{name}.txt"))
}
fn near(a: f64, b: f64) {
    assert!(
        a.is_finite() && (a - b).abs() <= 64. * f64::EPSILON * b.abs().max(1.),
        "{a:?} != {b:?}"
    );
}
fn field<'a>(s: &'a str, key: &str) -> &'a str {
    let marker = format!("\"{key}\":");
    let x = s
        .split_once(&marker)
        .unwrap_or_else(|| panic!("missing {key} in {s}"))
        .1;
    let b = x.as_bytes();
    match b[0] {
        b'{' | b'[' => {
            let mut depth = 0;
            let mut quoted = false;
            let mut escape = false;
            for (i, &c) in b.iter().enumerate() {
                if quoted {
                    if escape {
                        escape = false
                    } else if c == b'\\' {
                        escape = true
                    } else if c == b'"' {
                        quoted = false
                    }
                } else {
                    match c {
                        b'"' => quoted = true,
                        b'{' | b'[' => depth += 1,
                        b'}' | b']' => {
                            depth -= 1;
                            if depth == 0 {
                                return &x[..=i];
                            }
                        }
                        _ => {}
                    }
                }
            }
            panic!("unterminated {key}")
        }
        b'"' => {
            let mut escaped = false;
            for (i, &c) in b.iter().enumerate().skip(1) {
                if escaped {
                    escaped = false
                } else if c == b'\\' {
                    escaped = true
                } else if c == b'"' {
                    return &x[..=i];
                }
            }
            panic!("unterminated string")
        }
        _ => {
            let end = x.find([',', '}', ']']).unwrap_or(x.len());
            &x[..end]
        }
    }
}
fn text<'a>(s: &'a str, key: &str) -> &'a str {
    let v = field(s, key);
    v.strip_prefix('"').unwrap().strip_suffix('"').unwrap()
}
fn number(s: &str, key: &str) -> f64 {
    field(s, key).parse::<f64>().unwrap()
}
fn integer(s: &str, key: &str) -> u64 {
    field(s, key).parse::<u64>().unwrap()
}
fn bits(s: &str, key: &str) -> u64 {
    u64::from_str_radix(text(s, key), 16).unwrap()
}
fn optional(s: &str, key: &str) -> Option<u64> {
    match field(s, key) {
        "null" => None,
        x => Some(x.parse().unwrap()),
    }
}
fn flag(s: &str, key: &str) -> bool {
    field(s, key).parse().unwrap()
}
fn physical(s: &str, p: f64, storage: f64, interval: bool) {
    near(number(s, "source_delivered_w"), p);
    near(number(s, "resistor_absorbed_w"), p);
    near(number(s, "capacitor_stored_j"), storage);
    near(number(s, "capacitor_absorbed_w"), 0.);
    near(number(s, "inductor_stored_j"), 0.);
    near(number(s, "inductor_absorbed_w"), 0.);
    near(number(s, "power_balance_w"), 0.);
    for key in [
        "max_kcl_relative",
        "max_voltage_source_relative",
        "max_storage_relative",
    ] {
        assert!((0. ..=64. * f64::EPSILON).contains(&number(s, key)));
    }
    let e = field(s, "energy");
    if interval {
        assert_eq!(text(e, "kind"), "be");
        near(number(e, "source_work_j"), p / 16.);
        near(number(e, "resistor_work_j"), p / 16.);
        near(number(e, "capacitor_change_j"), 0.);
        near(number(e, "capacitor_be_damping_j"), 0.);
    } else {
        assert_eq!(e, "null");
    }
}
#[derive(Clone, Copy)]
struct State {
    t: f64,
    s: f64,
    side: &'static str,
    role: &'static str,
    lineage: u64,
    pred: Option<u64>,
    step: u64,
    action: Option<u64>,
}
const STATES: [State; 7] = [
    State {
        t: 0.,
        s: 1.,
        side: "L",
        role: "initial",
        lineage: 1,
        pred: None,
        step: 0,
        action: None,
    },
    State {
        t: 1. / 16.,
        s: 1.5,
        side: "L",
        role: "retained_midpoint",
        lineage: 3,
        pred: Some(1),
        step: 1,
        action: Some(0),
    },
    State {
        t: 1. / 8.,
        s: 2.,
        side: "L",
        role: "retained_fine",
        lineage: 4,
        pred: Some(3),
        step: 2,
        action: Some(0),
    },
    State {
        t: 1. / 8.,
        s: 3.,
        side: "R",
        role: "event",
        lineage: 5,
        pred: Some(4),
        step: 3,
        action: Some(1),
    },
    State {
        t: 3. / 16.,
        s: 3.5,
        side: "R",
        role: "retained_midpoint",
        lineage: 7,
        pred: Some(5),
        step: 4,
        action: Some(2),
    },
    State {
        t: 1. / 4.,
        s: 4.,
        side: "R",
        role: "retained_fine",
        lineage: 8,
        pred: Some(7),
        step: 5,
        action: Some(2),
    },
    State {
        t: 1. / 4.,
        s: 3.,
        side: "L",
        role: "event",
        lineage: 9,
        pred: Some(8),
        step: 6,
        action: Some(3),
    },
];
#[inline(never)]
fn group<'a>(
    lines: &mut impl Iterator<Item = &'a str>,
    state: State,
    ordinal: u64,
    n: u64,
    start: u64,
    count: u64,
) -> String {
    let b = lines.next().expect("state begin");
    assert_eq!(text(b, "kind"), "state_begin");
    assert_eq!(integer(b, "ordinal"), ordinal);
    assert_eq!(optional(b, "action"), state.action);
    assert_eq!(text(b, "role"), state.role);
    let retained = state.role.starts_with("retained");
    assert_eq!(flag(b, "committed"), !retained);
    assert_eq!(text(b, "side"), state.side);
    assert_eq!(
        text(b, "method"),
        if retained || state.role == "midpoint" || state.role == "fine" {
            "be"
        } else {
            state.role
        }
    );
    assert_eq!(bits(b, "time_bits"), state.t.to_bits());
    near(number(b, "time"), state.t);
    let interval = retained || state.role == "midpoint" || state.role == "fine";
    if interval {
        assert_eq!(bits(b, "h_bits"), (1f64 / 16.).to_bits());
    } else {
        assert_eq!(field(b, "h_bits"), "null");
    }
    assert_eq!(integer(b, "lineage"), state.lineage);
    assert_eq!(optional(b, "predecessor"), state.pred);
    assert_eq!(integer(b, "step_index"), state.step);
    assert_eq!(
        (integer(b, "observe_start"), integer(b, "observe_count")),
        (start, count)
    );
    assert_eq!(
        text(b, "sample"),
        if state.t == 0. {
            "exact"
        } else {
            "interpolated"
        }
    );
    assert_eq!(integer(b, "lower_knot_index"), 0);
    assert_eq!(integer(b, "upper_knot_index"), u64::from(state.t != 0.));
    assert!(integer(b, "physical_authorized") > 0);
    let p = 2. * ((state.s + 1.).powi(2) + state.s.powi(2)) * (n as f64 / 4.);
    physical(field(b, "physical"), p, n as f64 / 4., interval);
    let owner = field(b, "x_owner_id").to_owned();
    assert_ne!(owner, "null");
    let mut offset = start;
    while offset < start + count {
        let line = lines.next().expect("observations");
        assert_eq!(text(line, "kind"), "observations");
        assert_eq!(integer(line, "ordinal"), ordinal);
        assert_eq!(integer(line, "first_index"), offset);
        let k = (start + count - offset).min(32);
        assert_eq!(integer(line, "count"), k);
        let values = field(line, "values");
        let mut seen = 0;
        for raw in values[1..values.len() - 1].split("},{") {
            let index = offset + seen;
            assert_eq!(integer(raw, "index"), index);
            assert_eq!(text(raw, "unit"), if index < n { "V" } else { "A" });
            let actual = number(raw, "value");
            assert_eq!(bits(raw, "bits"), actual.to_bits());
            let expected = if index < n {
                state.s + 1. - (index % 2) as f64
            } else {
                0.
            };
            near(actual, expected);
            seen += 1;
        }
        assert_eq!(seen, k);
        offset += k;
    }
    let e = lines.next().expect("state end");
    assert_eq!(text(e, "kind"), "state_end");
    assert_eq!(integer(e, "ordinal"), ordinal);
    assert_eq!(integer(e, "observe_count"), count);
    owner
}
#[inline(never)]
fn action(
    line: &str,
    a: u64,
    before: u64,
    after: u64,
    result: &str,
    status: &str,
    retained: bool,
    event: bool,
    begin: bool,
    failure: Option<&str>,
) {
    assert_eq!(text(line, "kind"), "action");
    assert_eq!(integer(line, "action"), a);
    assert_eq!(
        (
            integer(line, "ordinal_before"),
            integer(line, "ordinal_after")
        ),
        (before, after)
    );
    assert_eq!(text(line, "result"), result);
    assert_eq!(text(line, "status"), status);
    assert_eq!(flag(line, "retained"), retained);
    assert_eq!(flag(line, "event_committed"), event);
    assert_eq!(flag(line, "begin_committed"), begin);
    if let Some(x) = failure {
        assert_eq!(text(line, "failure"), x)
    } else {
        assert_eq!(field(line, "failure"), "null");
    }
    if event || failure == Some("event") {
        assert_eq!(integer(field(line, "selection"), "authorized"), 64);
    } else {
        assert_eq!(field(line, "selection"), "null");
    }
    if event {
        assert!(optional(line, "event_lineage").is_some());
        assert!(integer(field(line, "event_publication"), "authorized") > 0);
    } else {
        assert_eq!(field(line, "event_lineage"), "null");
        assert_eq!(field(line, "event_publication"), "null");
    }
    if begin {
        let w = field(line, "begin_work");
        let v = w[1..w.len() - 1]
            .split("},{")
            .map(|q| integer(q, "authorized"))
            .collect::<Vec<_>>();
        assert_eq!(v, [64, 64, 128]);
    } else {
        assert_eq!(field(line, "begin_work"), "null");
    }
    if retained {
        assert_eq!(field(line, "crossing"), "[1,2]");
    }
    if retained || event {
        let b = field(line, "bracket");
        assert_eq!(bits(b, "width_upper_bits"), (1f64 / 16.).to_bits());
        let t = if a < 2 { 1f64 / 8. } else { 1f64 / 4. };
        assert_eq!(bits(b, "right_time_bits"), t.to_bits());
        assert_eq!(bits(b, "left_time_bits"), (t - 1. / 16.).to_bits());
        assert_eq!(bits(b, "trial_target_time_bits"), t.to_bits());
        assert_eq!(
            bits(b, "trial_midpoint_time_bits"),
            (t - 1. / 16.).to_bits()
        );
        let r = if a < 2 { 4 } else { 8 };
        assert_eq!(integer(b, "left_lineage"), r - 1);
        assert_eq!(integer(b, "right_lineage"), r);
    }
}
fn header(line: &str, n: u64, rows: u64, start: u64, count: u64) {
    assert_eq!(text(line, "kind"), "header");
    assert_eq!(text(line, "scope"), "event-plan-discrete");
    assert_eq!(text(line, "format"), "NVMNATEXT3");
    assert_eq!(integer(line, "nodes"), n);
    assert_eq!(integer(line, "devices"), 3 * n);
    assert_eq!(integer(line, "unknowns"), 3 * n / 2);
    assert_eq!(integer(line, "diode_devices"), 0);
    assert_ne!(
        field(line, "left_drive_owner_ids"),
        field(line, "right_drive_owner_ids")
    );
    assert_eq!(integer(line, "left_knots"), 2);
    assert_eq!(integer(line, "right_knots"), 2);
    assert_eq!(integer(line, "row_count"), rows);
    assert_eq!(bits(line, "initial_time_bits"), 0f64.to_bits());
    assert_eq!(
        (
            integer(line, "observe_start"),
            integer(line, "observe_count")
        ),
        (start, count)
    );
}
fn progress(
    p: &Progress,
    accepted: u64,
    retained: u64,
    actions: u64,
    events: u64,
    begins: u64,
    status: RS,
    bytes: u64,
) {
    assert_eq!(
        (
            p.accepted_prefix,
            p.retained_prefix,
            p.emitted_accepted_prefix,
            p.emitted_retained_prefix,
            p.emitted_prefix
        ),
        (accepted, retained, accepted, retained, accepted + retained)
    );
    assert_eq!(
        (
            p.completed_actions,
            p.emitted_actions,
            p.committed_event_prefix,
            p.committed_begin_prefix,
            p.emitted_event_prefix,
            p.emitted_begin_prefix
        ),
        (actions, actions, events, begins, events, begins)
    );
    assert_eq!(p.status, Some(status));
    assert_eq!(p.next_ordinal, begins);
    assert!(p.header_emitted && p.footer_emitted);
    assert!(p.active_action.is_none() && p.active_ordinal.is_none() && !p.state_begin_emitted);
    assert_eq!((p.response_bytes, p.flushed_bytes), (bytes, bytes));
}
fn footer(line: &str, all: &str, p: &Progress, outcome: &str, t: f64) {
    assert_eq!(text(line, "kind"), "end");
    assert_eq!(text(line, "scope"), "event-plan-discrete");
    assert_eq!(text(line, "outcome"), outcome);
    assert_eq!(flag(line, "complete"), outcome == "complete");
    assert!(!flag(line, "lte") && !flag(line, "verified_external"));
    assert_eq!(bits(line, "time_bits"), t.to_bits());
    for (key, value) in [
        ("next_ordinal", p.next_ordinal),
        ("accepted_prefix", p.accepted_prefix),
        ("retained_prefix", p.retained_prefix),
        ("emitted_accepted_prefix", p.emitted_accepted_prefix),
        ("emitted_retained_prefix", p.emitted_retained_prefix),
        ("emitted_prefix", p.emitted_prefix),
        ("completed_actions", p.completed_actions),
        ("emitted_actions", p.emitted_actions),
        ("committed_event_prefix", p.committed_event_prefix),
        ("committed_begin_prefix", p.committed_begin_prefix),
        ("emitted_event_prefix", p.emitted_event_prefix),
        ("emitted_begin_prefix", p.emitted_begin_prefix),
    ] {
        assert_eq!(integer(line, key), value);
    }
    let before = (all.len() - line.len() - 1) as u64;
    assert_eq!(
        (
            integer(line, "response_before_end"),
            integer(line, "flushed_before_end")
        ),
        (before, before)
    );
}
fn cli(name: &str, selection: Sel) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_ruat"));
    c.arg("native-physics-event-plan").arg(path(name));
    match selection {
        Sel::All => {
            c.arg("--observe-all");
        }
        Sel::Range { start, count } => {
            c.arg("--observe-range").arg(format!("{start}:{count}"));
        }
    }
    c.args([
        "--resident-bytes",
        "134217728",
        "--work-credits",
        "1000000000",
        "--payload-bytes",
        "67108864",
        "--metadata-bytes",
        "1000000",
        "--owner-slots",
        "96",
        "--pin-slots",
        "128",
        "--reservation-slots",
        "48",
        "--input-bytes",
        "1048576",
        "--response-bytes",
        "1048576",
    ]);
    c.output().unwrap()
}
#[inline(never)]
fn inspect(name: &str, selection: Sel, expected: i32, score: impl FnOnce(&Result<R, E>, &str)) {
    let mut buf = Vec::new();
    let result = run_native_physics_text_event_plan_observation_v1(
        &path(name),
        options(selection),
        &mut buf,
        &NO,
    );
    let wire = std::str::from_utf8(&buf).unwrap();
    for line in wire.lines() {
        assert_eq!(integer(line, "schema"), 5);
        assert!(line.len() < 4096);
    }
    assert!(wire.is_empty() || wire.ends_with('\n'));
    score(&result, wire);
    let out = cli(name, selection);
    assert_eq!(
        out.status.code(),
        Some(expected),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.stdout, buf, "direct API/CLI bytes differ");
}
#[inline(never)]
fn complete_case(name: &str, n: u64, selection: Sel, start: u64, count: u64) {
    inspect(name, selection, 0, |result, wire| {
        let r = result.as_ref().unwrap();
        let p = &r.progress;
        progress(p, 3, 4, 4, 2, 2, RS::Complete, wire.len() as u64);
        assert_eq!(r.file.summary.current.state.lineage_id, 9);
        assert_eq!(
            r.file.summary.current.state.time_bits,
            (1f64 / 4.).to_bits()
        );
        assert_eq!(
            r.file.summary.current.program,
            r.file.evidence.left.descriptor
        );
        assert_eq!(
            r.file.summary.current.state.x_owner_id,
            r.file.evidence.event_guess_owner_id
        );
        let mut lines = wire.lines();
        header(lines.next().unwrap(), n, 2, start, count);
        group(&mut lines, STATES[0], 0, n, start, count);
        action(
            lines.next().unwrap(),
            0,
            0,
            0,
            "segment",
            "endpoint_ready",
            true,
            false,
            false,
            None,
        );
        group(&mut lines, STATES[1], 1, n, start, count);
        group(&mut lines, STATES[2], 2, n, start, count);
        action(
            lines.next().unwrap(),
            1,
            0,
            1,
            "transition",
            "segment_ready",
            false,
            true,
            true,
            None,
        );
        let a = group(&mut lines, STATES[3], 3, n, start, count);
        action(
            lines.next().unwrap(),
            2,
            1,
            1,
            "segment",
            "endpoint_ready",
            true,
            false,
            false,
            None,
        );
        group(&mut lines, STATES[4], 4, n, start, count);
        group(&mut lines, STATES[5], 5, n, start, count);
        action(
            lines.next().unwrap(),
            3,
            1,
            2,
            "transition",
            "complete",
            false,
            true,
            true,
            None,
        );
        let b = group(&mut lines, STATES[6], 6, n, start, count);
        assert_eq!(a, b);
        footer(lines.next().unwrap(), wire, p, "complete", 0.25);
        assert!(lines.next().is_none());
    })
}
#[test]
fn event_plan_complete_all_and_range() {
    complete_case("two_events", 4, Sel::All, 0, 6);
    complete_case("two_events", 4, Sel::Range { start: 2, count: 3 }, 2, 3);
}
#[test]
fn event_plan_multichunk_actual_coordinates() {
    complete_case("multichunk", 64, Sel::All, 0, 96);
    complete_case(
        "multichunk",
        64,
        Sel::Range {
            start: 31,
            count: 34,
        },
        31,
        34,
    );
}
#[test]
fn event_plan_empty_and_early_stopped() {
    inspect("empty", Sel::All, 0, |result, wire| {
        let r = result.as_ref().unwrap();
        let p = &r.progress;
        progress(p, 1, 0, 0, 0, 0, RS::Complete, wire.len() as u64);
        let mut l = wire.lines();
        header(l.next().unwrap(), 4, 0, 0, 6);
        group(&mut l, STATES[0], 0, 4, 0, 6);
        footer(l.next().unwrap(), wire, p, "complete", 0.);
        assert!(l.next().is_none());
    });
    inspect("early_finished", Sel::All, 3, |result, wire| {
        let r = result.as_ref().unwrap();
        let p = &r.progress;
        progress(
            p,
            3,
            0,
            1,
            0,
            0,
            RS::Stopped(ES::Finished),
            wire.len() as u64,
        );
        let mut l = wire.lines();
        header(l.next().unwrap(), 4, 2, 0, 6);
        group(&mut l, STATES[0], 0, 4, 0, 6);
        let a = l.next().unwrap();
        action(a, 0, 0, 0, "segment", "stopped", false, false, false, None);
        assert_eq!(text(a, "stop_reason"), "finished");
        group(
            &mut l,
            State {
                role: "midpoint",
                ..STATES[1]
            },
            1,
            4,
            0,
            6,
        );
        group(
            &mut l,
            State {
                role: "fine",
                ..STATES[2]
            },
            2,
            4,
            0,
            6,
        );
        footer(l.next().unwrap(), wire, p, "stopped", 0.125);
        assert!(l.next().is_none());
    });
}
#[test]
fn event_plan_true_pending_event_not_begin() {
    inspect("pending", Sel::All, 2, |result, wire| {
        let e = result.as_ref().unwrap_err();
        assert!(e.output.is_none());
        let f = e.file.as_ref().unwrap();
        let p = &e.progress;
        progress(p, 2, 2, 2, 1, 0, RS::RestartPending, wire.len() as u64);
        assert_eq!(f.summary.unwrap().current.state.lineage_id, 5);
        assert!(f.summary.unwrap().pending_event.is_some());
        let mut l = wire.lines();
        header(l.next().unwrap(), 4, 2, 0, 6);
        group(&mut l, STATES[0], 0, 4, 0, 6);
        action(
            l.next().unwrap(),
            0,
            0,
            0,
            "segment",
            "endpoint_ready",
            true,
            false,
            false,
            None,
        );
        group(&mut l, STATES[1], 1, 4, 0, 6);
        group(&mut l, STATES[2], 2, 4, 0, 6);
        action(
            l.next().unwrap(),
            1,
            0,
            0,
            "failure",
            "restart_pending",
            false,
            true,
            false,
            Some("restart"),
        );
        group(&mut l, STATES[3], 3, 4, 0, 6);
        footer(l.next().unwrap(), wire, p, "error", 0.125);
        assert!(l.next().is_none());
    })
}
#[test]
fn event_plan_incompatible_event_no_false_commit() {
    inspect("incompatible", Sel::All, 2, |result, wire| {
        let e = result.as_ref().unwrap_err();
        assert!(e.output.is_none());
        let p = &e.progress;
        progress(p, 1, 2, 2, 0, 0, RS::EndpointReady, wire.len() as u64);
        let mut states = wire.lines().filter(|l| text(l, "kind") == "state_begin");
        for (i, (v, lineage)) in [(1., 1), (1.5, 3), (2., 4)].into_iter().enumerate() {
            let b = states.next().unwrap();
            assert_eq!(integer(b, "lineage"), lineage);
            assert_eq!(integer(b, "ordinal"), i as u64);
            assert_eq!(flag(b, "committed"), i == 0);
            assert_eq!(text(b, "side"), "L");
            let w = wire
                .lines()
                .find(|l| text(l, "kind") == "observations" && integer(l, "ordinal") == i as u64)
                .unwrap();
            for (raw, val) in field(w, "values")[1..field(w, "values").len() - 1]
                .split("},{")
                .zip([1., v, -1., 0.])
            {
                near(number(raw, "value"), val);
            }
        }
        assert!(states.next().is_none());
        let a = wire.lines().rfind(|l| text(l, "kind") == "action").unwrap();
        action(
            a,
            1,
            0,
            0,
            "failure",
            "endpoint_ready",
            false,
            false,
            false,
            Some("event"),
        );
        footer(wire.lines().last().unwrap(), wire, p, "error", 0.);
    })
}
#[test]
fn event_plan_bad_input_and_range_no_false_output() {
    for name in ["bad_selector", "bad_eof", "old_magic"] {
        inspect(name, Sel::All, 2, |result, wire| {
            let e = result.as_ref().unwrap_err();
            assert!(e.file.is_some() && e.output.is_none());
            assert_eq!(e.progress.accepted_prefix, 0);
            assert_eq!(e.progress.emitted_prefix, 0);
            assert!(wire.is_empty());
        });
    }
    inspect(
        "two_events",
        Sel::Range { start: 6, count: 1 },
        2,
        |result, wire| {
            let e = result.as_ref().unwrap_err();
            assert!(e.file.is_some() && e.output.is_some());
            assert_eq!(e.progress.accepted_prefix, 1);
            assert_eq!(e.progress.emitted_prefix, 0);
            assert!(wire.is_empty());
            assert!(matches!(
                e.output.as_ref().unwrap().cause,
                NativePhysicsTextEventPlanObservationCauseV1::ObserveRange {
                    start: 6,
                    count: 1,
                    unknowns: 6
                }
            ));
        },
    );
}
