//! N5a3b2b independent pre-code actual Text4 schema6 wire.
#![cfg(feature = "runtime-scalable-value-experimental")]
#![allow(clippy::result_large_err, clippy::too_many_arguments)]
use ruat::resource_context_v1::{ResourceLimitsV1, ledger_v1::*};
use std::{
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::AtomicBool,
};
static NO: AtomicBool = AtomicBool::new(false);
type Opt = NativePhysicsTextTimedPlanObservationOptionsV1;
type Sel = NativePhysicsObservationSelectionV2;
type R = NativePhysicsTextTimedPlanObservationRunReceiptV1;
type E = NativePhysicsTextTimedPlanObservationRunErrorV1;
fn options(selection: Sel) -> Opt {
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
        response_bytes: 1 << 20,
        selection,
    }
}
fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("validation/native-text-timed-plan-v/fixtures")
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
const HDR: &[&str] = &[
    "schema",
    "kind",
    "scope",
    "format",
    "nodes",
    "devices",
    "unknowns",
    "diode_devices",
    "source_owner_ids",
    "structure_owner_ids",
    "branch_kind_owner_id",
    "schedule_owner_ids",
    "program_count",
    "initial_program_index",
    "initial_drive_owner_ids",
    "schedule_count",
    "event_rows",
    "initial_time_bits",
    "observe_start",
    "observe_count",
];
const BEGIN: &[&str] = &[
    "schema",
    "kind",
    "ordinal",
    "role",
    "committed",
    "method",
    "time_bits",
    "time",
    "h_bits",
    "lineage",
    "predecessor",
    "older_lineage",
    "step_index",
    "x_owner_id",
    "program_schema",
    "drive_owner_ids",
    "schedule_selection",
    "roster_selection",
    "observe_start",
    "observe_count",
    "sample",
    "lower_knot_index",
    "upper_knot_index",
    "disposition",
    "nonlinear",
    "physical_authorized",
    "physical",
];
const OBS: &[&str] = &[
    "schema",
    "kind",
    "ordinal",
    "first_index",
    "count",
    "values",
];
const STATE_END: &[&str] = &["schema", "kind", "ordinal", "observe_count"];
const FAILURE: &[&str] = &[
    "schema",
    "kind",
    "attempted_ordinal",
    "current_step_index",
    "class",
    "cause",
    "code",
    "lower_stage",
    "schedule_selection",
    "roster_selection",
    "lookup_active_work",
    "schedule_error",
];
const END: &[&str] = &[
    "schema",
    "kind",
    "scope",
    "outcome",
    "complete",
    "exhausted",
    "terminal_confirmed",
    "last_step_index",
    "accepted_prefix",
    "emitted_prefix",
    "committed_event_prefix",
    "emitted_event_prefix",
    "attempted_pulls",
    "failure_emitted",
    "response_before_end",
    "flushed_before_end",
    "work_spent",
    "payload_before_end",
    "peak_resident_bytes",
    "time_bits",
    "lte",
    "verified_external",
];
const WORK: &[&str] = &[
    "prepaid",
    "authorized",
    "unused",
    "actions",
    "refills",
    "barriers",
];
fn keys(s: &str, want: &[&str]) {
    let mut rest = s.strip_prefix('{').unwrap();
    for (i, key) in want.iter().enumerate() {
        let prefix = format!("\"{key}\":");
        assert!(rest.starts_with(&prefix), "key order {key} {rest}");
        let v = field(rest, key);
        rest = &rest[prefix.len() + v.len()..];
        if i + 1 < want.len() {
            rest = rest.strip_prefix(',').unwrap();
        }
    }
    assert_eq!(rest, "}");
}
fn work(s: &str, auth: u64) {
    keys(s, WORK);
    assert_eq!(integer(s, "authorized"), auth);
    assert_eq!(integer(s, "prepaid"), auth + integer(s, "unused"));
}
fn owner(id: ResourceOwnerIdV1) -> String {
    format!("[{},{}]", id.slot, id.generation)
}
fn owners<const N: usize>(ids: [ResourceOwnerIdV1; N]) -> String {
    format!(
        "[{}]",
        ids.into_iter().map(owner).collect::<Vec<_>>().join(",")
    )
}
const T: [f64; 8] = [0., 1., 1., 2., 2., 3., 4., 4.];
const TAG: [u64; 8] = [0, 1, 3, 1, 3, 1, 2, 3];
const S: [f64; 8] = [1., 2., 3., 4., 3., 4., 5., 5.];
const W: [f64; 8] = [10., 26., 25., 41., 50., 82., 122., 122.];
const PROGRAM: [usize; 8] = [1, 1, 0, 0, 1, 1, 1, 2];
const LABEL: [&str; 4] = ["initial", "be", "bdf2", "event"];
#[derive(Clone)]
struct Actual {
    d: NativeMnaDrivenAcceptedStateDescriptorV1,
    raw: Vec<u64>,
    physical: Option<NativeMnaPhysicalReceiptV1>,
    older: Option<u64>,
    physical_work: Option<u128>,
    corrected: Option<bool>,
}
struct Capture {
    states: Vec<Actual>,
}
impl NativePhysicsTextTimedPlanConsumerV1 for Capture {
    fn consume(
        &mut self,
        s: &mut NativePhysicsTextTimedPlanSessionV1<'_, '_, '_, '_, '_>,
    ) -> Result<(), NativePhysicsTextTimedPlanConsumerStopV1> {
        let d = s.runner().current_descriptor();
        self.states.push(Actual {
            d,
            raw: s
                .runner()
                .current_as_slice()
                .iter()
                .map(|v| v.to_bits())
                .collect(),
            physical: None,
            older: None,
            physical_work: None,
            corrected: None,
        });
        loop {
            let older = s.runner().older_descriptor();
            let r = s.step().unwrap();
            let (tag, ar) = match r.outcome {
                NativeMnaDrivenTimedEventPullV1::Finished { .. } => break,
                NativeMnaDrivenTimedEventPullV1::Event { acceptance, .. } => {
                    (3, acceptance.acceptance.acceptance)
                }
                NativeMnaDrivenTimedEventPullV1::Advanced { advance, .. } => {
                    match advance.receipt {
                        NativeMnaDrivenTrajectoryStepReceiptV1::BackwardEuler(r) => {
                            (1, r.acceptance)
                        }
                        NativeMnaDrivenTrajectoryStepReceiptV1::Bdf2(r) => {
                            (2, r.acceptance.acceptance)
                        }
                    }
                }
            };
            let d = s.runner().current_descriptor();
            assert_eq!(ar.state, d.state);
            self.states.push(Actual {
                d,
                raw: s
                    .runner()
                    .current_as_slice()
                    .iter()
                    .map(|v| v.to_bits())
                    .collect(),
                physical: Some(ar.physical.physical),
                older: if tag == 2 {
                    older.map(|x| x.state.lineage_id)
                } else {
                    None
                },
                physical_work: Some(ar.physical.work.authorized),
                corrected: Some(ar.nonlinear.counts.directions_completed > 0),
            });
        }
        Ok(())
    }
}
#[inline(never)]
fn actual(name: &str) -> Vec<Actual> {
    let mut c = Capture { states: Vec::new() };
    let op = options(Sel::All);
    let r = run_native_physics_text_timed_plan_v1(
        &path(name),
        NativePhysicsTextTimedPlanOptionsV1 {
            limits: op.limits,
            slots: op.slots,
            input_bytes: op.input_bytes,
        },
        &mut c,
        &NO,
    )
    .unwrap();
    c.states[0].physical = Some(r.initial.acceptance.acceptance.physical.physical);
    c.states[0].physical_work = Some(r.initial.acceptance.acceptance.physical.work.authorized);
    c.states[0].corrected = Some(false);
    assert!(r.summary.terminal_confirmed);
    c.states
}
fn physical(s: &str, p: f64, stored: f64, tag: u64, actual: Option<NativeMnaPhysicalReceiptV1>) {
    for (k, w) in [
        ("source_delivered_w", p),
        ("resistor_absorbed_w", p),
        ("capacitor_stored_j", stored),
        ("capacitor_absorbed_w", 0.),
        ("inductor_absorbed_w", 0.),
        ("inductor_stored_j", 0.),
        ("power_balance_w", 0.),
    ] {
        near(number(s, k), w);
    }
    for key in [
        "max_kcl_relative",
        "max_storage_relative",
        "max_voltage_source_relative",
    ] {
        assert!((0. ..=64. * f64::EPSILON).contains(&number(s, key)));
    }
    if let Some(a) = actual {
        for (k, v) in [
            ("max_kcl_a", a.max_kcl_a),
            ("max_kcl_relative", a.max_kcl_relative),
            ("max_voltage_source_relative", a.max_voltage_source_relative),
            ("max_storage_relative", a.max_storage_relative),
            ("source_delivered_w", a.source_delivered_w),
            ("resistor_absorbed_w", a.resistor_absorbed_w),
            ("capacitor_absorbed_w", a.capacitor_absorbed_w),
            ("inductor_absorbed_w", a.inductor_absorbed_w),
            ("power_balance_w", a.power_balance_w),
            ("capacitor_stored_j", a.capacitor_stored_j),
            ("inductor_stored_j", a.inductor_stored_j),
        ] {
            assert_eq!(number(s, k).to_bits(), v.to_bits(), "{k}");
        }
    }
    let e = field(s, "energy");
    match tag {
        0 | 3 => assert_eq!(e, "null"),
        1 | 2 => {
            assert_eq!(text(e, "kind"), if tag == 1 { "be" } else { "bdf2-fixed" });
            near(number(e, "source_work_j"), p);
            near(number(e, "resistor_work_j"), p);
            near(number(e, "capacitor_change_j"), 0.);
            if tag == 1 {
                near(number(e, "capacitor_be_damping_j"), 0.);
            } else {
                near(number(e, "capacitor_discrete_defect_j"), 0.);
            }
        }
        _ => unreachable!(),
    }
}
fn rows(line: &str, mut visit: impl FnMut(&str)) {
    let values = field(line, "values");
    let mut v = values.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
    while !v.is_empty() {
        assert!(v.starts_with('{'));
        let end = v.find('}').unwrap() + 1;
        visit(&v[..end]);
        v = &v[end..];
        if !v.is_empty() {
            v = v.strip_prefix(',').unwrap();
        }
    }
}
fn score(wire: &str, start: u64, count: u64, scale: bool, actual: Option<&[Actual]>) {
    let lines: Vec<_> = wire.lines().collect();
    assert!(wire.ends_with('\n'));
    let hd = lines[0];
    keys(hd, HDR);
    assert_eq!(integer(hd, "schema"), 6);
    assert_eq!(text(hd, "kind"), "header");
    assert_eq!(text(hd, "scope"), "timed-plan-discrete");
    assert_eq!(text(hd, "format"), "NVMNATEXT4");
    let (nodes, devices, unknowns, programs, initial, states, events) = if scale {
        (100000, 300000, 100000, 2, 0, 4, 1)
    } else {
        (4, 12, 6, 4, 1, 8, 3)
    };
    for (k, n) in [
        ("nodes", nodes),
        ("devices", devices),
        ("unknowns", unknowns),
        ("diode_devices", 0),
        ("program_count", programs),
        ("initial_program_index", initial),
        ("schedule_count", states),
        ("event_rows", events),
        ("observe_start", start),
        ("observe_count", count),
    ] {
        assert_eq!(integer(hd, k), n, "{k}");
    }
    assert_eq!(bits(hd, "initial_time_bits"), 0_f64.to_bits());
    let mut pos = 1;
    let mut program_by_index: std::collections::BTreeMap<usize, String> =
        std::collections::BTreeMap::new();
    let mut initial_drive = None;
    let mut prior_drive = String::new();
    let mut prior_lineage = None;
    let mut lineage = Vec::new();
    for k in 0..states as usize {
        let (tag, t, p, prog, lower, upper) = if scale {
            (
                [0, 1, 3, 1][k],
                [0., 1., 1., 2.][k],
                if k < 2 { 300000. } else { 175000. },
                if k < 2 { 0 } else { 1 },
                if k == 3 { 1 } else { 0 },
                if k == 0 || k == 3 { None } else { Some(1) },
            )
        } else {
            (
                TAG[k],
                T[k],
                W[k],
                PROGRAM[k],
                [0, 0, 0, 1, 0, 0, 1, 1][k],
                [None, Some(1), Some(1), None, Some(1), Some(1), None, None][k],
            )
        };
        let q = lines[pos];
        pos += 1;
        keys(q, BEGIN);
        assert_eq!(integer(q, "schema"), 6);
        assert_eq!(text(q, "kind"), "state_begin");
        assert_eq!(
            (
                integer(q, "ordinal"),
                integer(q, "step_index"),
                integer(q, "program_schema")
            ),
            (k as u64, k as u64, 2)
        );
        assert_eq!(text(q, "role"), LABEL[tag as usize]);
        assert_eq!(text(q, "method"), LABEL[tag as usize]);
        assert!(flag(q, "committed"));
        assert_eq!(bits(q, "time_bits"), t.to_bits());
        assert_eq!(number(q, "time").to_bits(), t.to_bits());
        assert_eq!(optional(q, "predecessor"), prior_lineage);
        let lin = integer(q, "lineage");
        if let Some(old) = prior_lineage {
            assert_eq!(lin, old + 1);
        }
        lineage.push(lin);
        assert_eq!(
            optional(q, "older_lineage"),
            if tag == 2 { Some(lineage[k - 2]) } else { None }
        );
        prior_lineage = Some(lin);
        if matches!(tag, 0 | 3) {
            assert_eq!(field(q, "h_bits"), "null");
        } else {
            assert_eq!(bits(q, "h_bits"), 1_f64.to_bits());
        }
        assert_eq!(integer(q, "observe_start"), start);
        assert_eq!(integer(q, "observe_count"), count);
        let drive = field(q, "drive_owner_ids").to_string();
        if k == 0 {
            assert_eq!(drive, field(hd, "initial_drive_owner_ids"));
            initial_drive = Some(drive.clone());
        }
        if let Some(old) = program_by_index.get(&prog) {
            assert_eq!(&drive, old);
        } else {
            for v in program_by_index.values() {
                assert_ne!(&drive, v);
            }
            program_by_index.insert(prog, drive.clone());
        }
        if k > 0 {
            assert_eq!(drive != prior_drive, tag == 3);
        }
        if !scale && k == 4 {
            assert_eq!(Some(&drive), initial_drive.as_ref());
        }
        prior_drive = drive.clone();
        let a = actual.map(|a| &a[k]);
        if let Some(a) = a {
            assert_eq!(lin, a.d.state.lineage_id);
            assert_eq!(field(q, "x_owner_id"), owner(a.d.state.x_owner_id));
            assert_eq!(drive, owners(a.d.program.drive_owner_ids));
            assert_eq!(optional(q, "older_lineage"), a.older);
            assert_eq!(
                integer(q, "physical_authorized") as u128,
                a.physical_work.unwrap()
            );
            assert_eq!(
                text(q, "disposition"),
                if a.corrected.unwrap() {
                    "moved-corrected"
                } else {
                    "repinned-adequate"
                }
            );
        }
        let sc = field(q, "schedule_selection");
        keys(sc, &["ordinal", "target_time_bits", "method_tag", "work"]);
        assert_eq!(
            (
                integer(sc, "ordinal"),
                bits(sc, "target_time_bits"),
                integer(sc, "method_tag")
            ),
            (k as u64, t.to_bits(), tag)
        );
        work(field(sc, "work"), 16);
        let rr = field(q, "roster_selection");
        if tag == 3 {
            keys(
                rr,
                &[
                    "row_index",
                    "schedule_ordinal",
                    "right_drive_owner_ids",
                    "work",
                ],
            );
            let (i, w) = if scale {
                (0, 64)
            } else {
                match k {
                    2 => (0, 128),
                    4 => (1, 64),
                    7 => (2, 128),
                    _ => unreachable!(),
                }
            };
            assert_eq!(
                (integer(rr, "row_index"), integer(rr, "schedule_ordinal")),
                (i, k as u64)
            );
            assert_eq!(field(rr, "right_drive_owner_ids"), drive);
            work(field(rr, "work"), w);
        } else {
            assert_eq!(rr, "null");
        }
        assert_eq!(
            text(q, "sample"),
            if upper.is_some() {
                "interpolated"
            } else {
                "exact"
            }
        );
        assert_eq!(integer(q, "lower_knot_index"), lower);
        assert_eq!(integer(q, "upper_knot_index"), upper.unwrap_or(lower));
        physical(
            field(q, "physical"),
            p,
            if scale { 0. } else { 1. },
            tag,
            a.and_then(|a| a.physical),
        );
        let mut index = start;
        while index < start + count {
            let ob = lines[pos];
            pos += 1;
            keys(ob, OBS);
            assert_eq!(integer(ob, "schema"), 6);
            assert_eq!(text(ob, "kind"), "observations");
            assert_eq!(integer(ob, "ordinal"), k as u64);
            assert_eq!(integer(ob, "first_index"), index);
            let n = (start + count - index).min(32);
            assert_eq!(integer(ob, "count"), n);
            let before = index;
            rows(ob, |v| {
                keys(v, &["index", "unit", "bits", "value"]);
                assert_eq!(integer(v, "index"), index);
                assert_eq!(text(v, "unit"), if index < nodes { "V" } else { "A" });
                let raw = bits(v, "bits");
                assert_eq!(number(v, "value").to_bits(), raw);
                if scale {
                    assert_eq!(
                        raw,
                        if index.is_multiple_of(2) {
                            1_f64.to_bits()
                        } else {
                            2_f64.to_bits()
                        }
                    );
                } else {
                    let expected = [S[k] + 1., S[k], S[k] + 1., S[k], 0., 0.][index as usize];
                    near(f64::from_bits(raw), expected);
                    if let Some(a) = a {
                        assert_eq!(raw, a.raw[index as usize]);
                    }
                }
                index += 1;
            });
            assert_eq!(index - before, n);
        }
        let e = lines[pos];
        pos += 1;
        keys(e, STATE_END);
        assert_eq!(text(e, "kind"), "state_end");
        assert_eq!(
            (integer(e, "ordinal"), integer(e, "observe_count")),
            (k as u64, count)
        );
    }
    assert_eq!(pos + 1, lines.len());
    let e = lines[pos];
    keys(e, END);
    assert_eq!(text(e, "kind"), "end");
    assert_eq!(text(e, "scope"), "timed-plan-discrete");
    assert_eq!(text(e, "outcome"), "complete");
    for key in ["complete", "exhausted", "terminal_confirmed"] {
        assert!(flag(e, key));
    }
    for key in ["failure_emitted", "lte", "verified_external"] {
        assert!(!flag(e, key));
    }
    for (key, n) in [
        ("last_step_index", states - 1),
        ("accepted_prefix", states),
        ("emitted_prefix", states),
        ("committed_event_prefix", events),
        ("emitted_event_prefix", events),
        ("attempted_pulls", states),
    ] {
        assert_eq!(integer(e, key), n);
    }
    let before = wire.len() - e.len() - 1;
    assert_eq!(integer(e, "response_before_end"), before as u64);
    assert_eq!(integer(e, "flushed_before_end"), before as u64);
    assert_eq!(
        bits(e, "time_bits"),
        if scale {
            2_f64.to_bits()
        } else {
            4_f64.to_bits()
        }
    );
}
fn cli(p: &Path, o: Opt) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_ruat"));
    c.arg("native-physics-timed-plan").arg(p);
    match o.selection {
        Sel::All => {
            c.arg("--observe-all");
        }
        Sel::Range { start, count } => {
            c.arg("--observe-range").arg(format!("{start}:{count}"));
        }
    }
    for (k, v) in [
        ("--resident-bytes", o.limits.resident_bytes.to_string()),
        ("--work-credits", o.limits.work_credits.to_string()),
        ("--payload-bytes", o.limits.payload_bytes.to_string()),
        ("--metadata-bytes", o.slots.metadata_bytes.to_string()),
        ("--owner-slots", o.slots.owners.to_string()),
        ("--pin-slots", o.slots.pins.to_string()),
        ("--reservation-slots", o.slots.reservations.to_string()),
        ("--input-bytes", o.input_bytes.to_string()),
        ("--response-bytes", o.response_bytes.to_string()),
    ] {
        c.arg(k).arg(v);
    }
    c.output().unwrap()
}
#[inline(never)]
fn emit(p: &Path, o: Opt) -> (Result<R, E>, Vec<u8>) {
    let mut buf = Vec::new();
    let r = run_native_physics_text_timed_plan_observation_v1(p, o, &mut buf, &NO);
    (r, buf)
}
fn good_progress(r: &R, bytes: usize, n: u64, events: u64) {
    let p = r.progress;
    assert_eq!(
        (
            p.accepted_prefix,
            p.emitted_prefix,
            p.committed_event_prefix,
            p.emitted_event_prefix,
            p.attempted_pulls
        ),
        (n, n, events, events, n)
    );
    assert_eq!(
        (p.response_bytes, p.flushed_bytes),
        (bytes as u64, bytes as u64)
    );
    assert_eq!(p.current_step_index, Some(n - 1));
    assert!(p.exhausted && p.terminal_confirmed && p.header_emitted && p.footer_emitted);
    assert!(!p.failure_emitted && !p.state_begin_emitted);
    assert_eq!(p.active_ordinal, None);
    assert_eq!(r.file.summary.last_step_index, n - 1);
}
#[test]
fn real_cli_and_host_full_range_against_actual_direct() {
    let a = actual("four_programs");
    assert_eq!(a.len(), 8);
    for (start, count, selection) in [(0, 6, Sel::All), (3, 3, Sel::Range { start: 3, count: 3 })] {
        let o = options(selection);
        let (r, buf) = emit(&path("four_programs"), o);
        let r = r.unwrap();
        good_progress(&r, buf.len(), 8, 3);
        score(
            std::str::from_utf8(&buf).unwrap(),
            start,
            count,
            false,
            Some(&a),
        );
        let out = cli(&path("four_programs"), o);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.stderr.is_empty());
        assert_eq!(out.stdout, buf);
    }
}
#[test]
fn real_cli_contradiction_failure_and_end_no_fake_commit() {
    let o = options(Sel::All);
    let (r, buf) = emit(&path("incompatible"), o);
    let e = r.unwrap_err();
    assert!(e.output.is_none() && e.file.is_some());
    let p = e.progress;
    assert_eq!(
        (
            p.accepted_prefix,
            p.emitted_prefix,
            p.committed_event_prefix,
            p.emitted_event_prefix,
            p.attempted_pulls
        ),
        (2, 2, 0, 0, 2)
    );
    assert_eq!(p.current_step_index, Some(1));
    assert!(!p.exhausted && !p.terminal_confirmed);
    assert!(p.failure_emitted && p.footer_emitted);
    let wire = std::str::from_utf8(&buf).unwrap();
    let l: Vec<_> = wire.lines().collect();
    assert_eq!(l.len(), 9);
    keys(l[0], HDR);
    for k in 0..2 {
        let q = l[1 + k * 3];
        keys(q, BEGIN);
        assert_eq!(integer(q, "ordinal"), k as u64);
        assert_eq!(text(q, "role"), if k == 0 { "initial" } else { "be" });
        let mut i = 0;
        rows(l[2 + k * 3], |v| {
            assert_eq!(integer(v, "index"), i);
            assert_eq!(number(v, "value"), [1., -1., 0.][i as usize]);
            i += 1;
        });
        assert_eq!(i, 3);
        keys(l[3 + k * 3], STATE_END);
    }
    let f = l[7];
    keys(f, FAILURE);
    assert_eq!(text(f, "kind"), "failure");
    assert_eq!(optional(f, "attempted_ordinal"), Some(2));
    assert_eq!(integer(f, "current_step_index"), 1);
    assert_eq!(text(f, "class"), "event");
    assert_eq!(text(f, "cause"), "acceptance");
    assert!(matches!(text(f, "lower_stage"), "solve" | "physical"));
    assert_eq!(field(f, "code"), "null");
    let sc = field(f, "schedule_selection");
    assert_eq!((integer(sc, "ordinal"), integer(sc, "method_tag")), (2, 3));
    work(field(sc, "work"), 16);
    let rr = field(f, "roster_selection");
    assert_eq!(
        (integer(rr, "row_index"), integer(rr, "schedule_ordinal")),
        (0, 2)
    );
    work(field(rr, "work"), 64);
    assert_eq!(field(f, "lookup_active_work"), "null");
    assert_eq!(field(f, "schedule_error"), "null");
    let e = l[8];
    keys(e, END);
    assert_eq!(text(e, "outcome"), "error");
    assert!(!flag(e, "complete") && !flag(e, "exhausted") && !flag(e, "terminal_confirmed"));
    assert!(flag(e, "failure_emitted"));
    assert_eq!(
        (
            integer(e, "accepted_prefix"),
            integer(e, "emitted_prefix"),
            integer(e, "attempted_pulls")
        ),
        (2, 2, 2)
    );
    assert_eq!(
        integer(e, "response_before_end"),
        (wire.len() - e.len() - 1) as u64
    );
    let out = cli(&path("incompatible"), o);
    assert_eq!(out.status.code(), Some(2));
    assert!(!out.stderr.is_empty());
    assert_eq!(out.stdout, buf);
}
#[test]
fn actual_malformed_range_and_response_cap() {
    for name in [
        "bad_eof",
        "zero_g",
        "wrong_g_drive_unit",
        "alias",
        "old_magic",
    ] {
        let o = options(Sel::All);
        let (r, buf) = emit(&path(name), o);
        let e = r.unwrap_err();
        assert!(e.file.is_some() && e.output.is_none());
        assert_eq!(e.progress.accepted_prefix, 0);
        assert!(buf.is_empty());
        let out = cli(&path(name), o);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
    }
    let o = options(Sel::Range { start: 6, count: 1 });
    let (r, buf) = emit(&path("four_programs"), o);
    let e = r.unwrap_err();
    assert!(matches!(
        e.output.unwrap().cause,
        NativePhysicsTextTimedPlanObservationCauseV1::ObserveRange {
            start: 6,
            count: 1,
            unknowns: 6
        }
    ));
    assert_eq!(e.progress.accepted_prefix, 1);
    assert_eq!(e.progress.attempted_pulls, 0);
    assert!(buf.is_empty());
    let mut o = options(Sel::All);
    o.response_bytes = 0;
    let (r, buf) = emit(&path("four_programs"), o);
    let e = r.unwrap_err();
    assert!(matches!(
        e.output.unwrap().cause,
        NativePhysicsTextTimedPlanObservationCauseV1::ResponseLimit { cap: 0, .. }
    ));
    assert_eq!(e.progress.accepted_prefix, 1);
    assert_eq!(e.progress.emitted_prefix, 0);
    assert!(buf.is_empty());
}
struct TempDeck(PathBuf);
impl Drop for TempDeck {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
fn large_deck() -> TempDeck {
    const N: u64 = 100000;
    let path = std::env::temp_dir().join(format!(
        "numveris-n5a3b2b-connected-{}.txt",
        std::process::id()
    ));
    let mut f = BufWriter::new(std::fs::File::create(&path).unwrap());
    writeln!(
        f,
        "NVMNATEXT4 {N} {} {} 2 4 1 {N} 0\n[topology]",
        3 * N,
        3 * N
    )
    .unwrap();
    for k in 0..N {
        writeln!(f, "G {k} gnd").unwrap();
    }
    for k in 0..N {
        writeln!(f, "I gnd {k}").unwrap();
    }
    for k in 0..N {
        writeln!(f, "G {k} {}", (k + 1) % N).unwrap();
    }
    writeln!(f, "[parameters]").unwrap();
    for k in 0..N {
        writeln!(f, "{k} 1 S").unwrap();
    }
    for k in 0..N {
        writeln!(f, "{} {} A", N + k, if k % 2 == 0 { 0 } else { 3 }).unwrap();
    }
    for k in 0..N {
        writeln!(f, "{} 0.5 S", 2 * N + k).unwrap();
    }
    writeln!(f, "[programs]\n0 {N} 2\n[driven]").unwrap();
    for k in N..2 * N {
        writeln!(f, "{k}").unwrap();
    }
    writeln!(f, "[knots]\n0 s 2 s\n[amplitudes]").unwrap();
    for _ in 0..2 {
        for k in 0..N {
            writeln!(f, "{} A", if k % 2 == 0 { 0 } else { 3 }).unwrap();
        }
    }
    writeln!(f, "1 {} 2\n[driven]", 2 * N).unwrap();
    for k in 0..2 * N {
        writeln!(f, "{k}").unwrap();
    }
    writeln!(f, "[knots]\n0 s 2 s\n[amplitudes]").unwrap();
    for _ in 0..2 {
        for _ in 0..N {
            writeln!(f, "0.5 S").unwrap();
        }
        for k in 0..N {
            writeln!(f, "{} A", if k % 2 == 0 { "-0.5" } else { "2" }).unwrap();
        }
    }
    writeln!(
        f,
        "[targets]\n0 s 1 s 1 s 2 s\n[methods]\nInitial BE Event BE\n[transitions]\n2 1\n[guess]"
    )
    .unwrap();
    for k in 0..N {
        writeln!(f, "{} V", if k % 2 == 0 { 1 } else { 2 }).unwrap();
    }
    writeln!(f, "[end]").unwrap();
    f.flush().unwrap();
    TempDeck(path)
}
#[test]
#[ignore = "actual connected 100k nodes, 400k observed scalars, then actual 33-value range"]
fn actual_connected_scale_all_raw_values() {
    let d = large_deck();
    for (start, count, selection) in [
        (0, 100000, Sel::All),
        (
            99967,
            33,
            Sel::Range {
                start: 99967,
                count: 33,
            },
        ),
    ] {
        let mut o = options(selection);
        o.limits.resident_bytes = 1 << 30;
        o.limits.payload_bytes = 256 << 20;
        o.limits.work_credits = 12_000_000_000;
        o.input_bytes = 64 << 20;
        o.response_bytes = 128 << 20;
        let (r, buf) = emit(&d.0, o);
        let r = r.unwrap();
        good_progress(&r, buf.len(), 4, 1);
        score(std::str::from_utf8(&buf).unwrap(), start, count, true, None);
        assert_eq!(
            std::str::from_utf8(&buf).unwrap().lines().count(),
            if count == 100000 { 12510 } else { 18 }
        );
    }
}
#[test]
fn real_initial_only_terminal_confirmation() {
    let o = options(Sel::Range { start: 5, count: 1 });
    let (r, buf) = emit(&path("initial_only"), o);
    let r = r.unwrap();
    good_progress(&r, buf.len(), 1, 0);
    let wire = std::str::from_utf8(&buf).unwrap();
    let lines: Vec<_> = wire.lines().collect();
    assert_eq!(lines.len(), 5);
    keys(lines[0], HDR);
    assert_eq!(integer(lines[0], "schedule_count"), 1);
    assert_eq!(integer(lines[0], "event_rows"), 0);
    keys(lines[1], BEGIN);
    assert_eq!(text(lines[1], "role"), "initial");
    assert_eq!(field(lines[1], "older_lineage"), "null");
    physical(field(lines[1], "physical"), 10., 1., 0, None);
    let mut n = 0;
    rows(lines[2], |v| {
        assert_eq!(integer(v, "index"), 5);
        assert_eq!(text(v, "unit"), "A");
        assert_eq!(number(v, "value"), 0.);
        n += 1;
    });
    assert_eq!(n, 1);
    keys(lines[3], STATE_END);
    keys(lines[4], END);
    assert_eq!(integer(lines[4], "attempted_pulls"), 1);
    assert!(flag(lines[4], "terminal_confirmed"));
    let out = cli(&path("initial_only"), o);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout, buf);
}
