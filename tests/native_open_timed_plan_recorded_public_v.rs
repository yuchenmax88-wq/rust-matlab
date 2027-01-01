//! Independent B2g1 canonical wire consumer of actual F2 producer corpus.
//! Copy actual scored F2 records into validation/native-open-timed-plan-recorded-v/fixtures.
//! The ignored 100k file may instead be provided by NV_SCHEMA7_V_CORPUS.
use ruat::native_physics_series::*;
use std::{path::PathBuf, sync::atomic::AtomicBool};
static NO: AtomicBool = AtomicBool::new(false);
type Proof = NativePhysicsOpenTimedPlanRecordedProofV1;
type Event<'a> = NativePhysicsOpenTimedPlanRecordedEventV1<'a>;
type Frame = NativePhysicsOpenTimedPlanRecordedFrameDecoderV1;
type Decoder = NativePhysicsOpenTimedPlanRecordedDecoderV1;
type Opt = NativePhysicsTimedPlanRecordedOptionsV1;
type Stop = NativePhysicsTimedPlanRecordedConsumerStopV1;
type Code = NativePhysicsTimedPlanRecordedErrorCodeV1;
type Method = NativePhysicsTimedPlanRecordedMethodV1;
type State = NativePhysicsTimedPlanRecordedStateV1;
type Rank = NativePhysicsOpenTimedPlanRecordedRankProofV1;
type Diagnostic = NativePhysicsOpenTimedPlanRecordedDiagnosticCauseV1;
fn path(name: &str) -> PathBuf {
    let base = std::env::var_os("NV_SCHEMA7_V_CORPUS")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("validation/native-open-timed-plan-recorded-v/fixtures")
        });
    base.join(name)
}
fn raw(name: &str) -> Vec<u8> {
    std::fs::read(path(name)).unwrap()
}
fn verify_proof(p: Proof, n: u64, z: u64, open: u64) {
    assert_eq!(p.csc_nnz, z);
    assert_eq!(p.open_devices, open);
    assert_eq!(
        p.canonical_prepaid,
        2 * (u128::from(n) + 1) + u128::from(n) + 4 * u128::from(z)
    );
    assert!(p.gauge_authorized > 0 && p.rank_authorized > 0);
    assert_ne!(p.csc_ptr_owner, p.csc_row_owner);
    assert_ne!(p.csc_value_owner, p.csc_ptr_owner);
    assert_ne!(p.csc_value_owner, p.csc_row_owner);
}
#[derive(Default)]
struct Check {
    case: u8,
    index: u64,
    states: u64,
    points: u64,
    events: u64,
    headers: u64,
    ends: u64,
    failures: u64,
    active: Option<(State, Proof)>,
    last: Option<Proof>,
    saw_borrowed: bool,
    saw_compact: bool,
    structure: Option<[NativePhysicsRecordedOwnerV1; 2]>,
}
impl Check {
    fn new(case: u8, index: u64) -> Self {
        Self {
            case,
            index,
            ..Self::default()
        }
    }
    fn failure(&self) -> Option<Diagnostic> {
        match self.case {
            3 => Some(Diagnostic::Floating),
            4 => Some(Diagnostic::SingularWitness),
            5 => Some(Diagnostic::Unproven),
            _ => None,
        }
    }
    fn n(&self) -> u64 {
        match self.case {
            0 | 5 => 2,
            6 => 100_000,
            _ => 1,
        }
    }
    fn nodes(&self) -> u64 {
        if self.case == 0 { 1 } else { self.n() }
    }
    fn count(&self) -> u64 {
        if self.failure().is_some() {
            2
        } else if self.case == 6 {
            4
        } else {
            6
        }
    }
    fn expect(&self, k: u64) -> f64 {
        if self.case == 0 {
            if self.index == 0 {
                2.
            } else if matches!(k, 2 | 3) {
                0.
            } else {
                -2.
            }
        } else {
            0.
        }
    }
    fn accept(&mut self, e: Event<'_>) {
        match e {
            Event::Header(h) => {
                assert_eq!(h.index, self.index);
                assert_eq!(h.nodes, self.nodes());
                assert_eq!(h.unknowns, self.n());
                self.structure = Some(h.structure_owner_ids);
                self.headers += 1;
            }
            Event::StateBegin {
                state,
                nonlinear_json,
                physical_json,
                proof,
            } => {
                assert!(self.active.is_none());
                assert_eq!(state.ordinal, self.states);
                assert_eq!(state.program_schema, 3);
                let k = self.states;
                assert_eq!(
                    state.time_bits,
                    [0_f64, 1., 1., 2., 2., 3.][k as usize].to_bits()
                );
                assert_eq!(
                    state.method,
                    [
                        Method::Initial,
                        Method::BackwardEuler,
                        Method::Event,
                        Method::BackwardEuler,
                        Method::Event,
                        Method::BackwardEuler
                    ][k as usize]
                );
                assert_eq!(state.predecessor, k.checked_sub(1).map(|x| x + 1));
                assert_eq!(state.lineage, k + 1);
                if matches!(state.method, Method::Initial | Method::Event) {
                    assert_eq!(state.h_bits, None);
                }
                let open = if self.case == 2 || self.failure().is_some() {
                    0
                } else if matches!(k, 2 | 3) {
                    if self.case == 6 { 100_000 } else { 1 }
                } else {
                    0
                };
                let z = match self.case {
                    0 => {
                        if open > 0 {
                            2
                        } else {
                            3
                        }
                    }
                    5 => 4,
                    6 => 299_998,
                    _ => 1,
                };
                verify_proof(proof, self.n(), z, open);
                if self.case == 6 {
                    assert_eq!(proof.rank, Rank::WeaklyChainedDominant);
                } else if self.case != 5 {
                    assert_eq!(proof.rank, Rank::Singleton);
                }
                let pair = [proof.csc_ptr_owner, proof.csc_row_owner];
                if Some(pair) == self.structure {
                    self.saw_borrowed = true;
                } else {
                    self.saw_compact = true;
                    let s = self.structure.unwrap();
                    assert!(pair.iter().all(|x| !s.contains(x)));
                }
                assert!(nonlinear_json.starts_with('{') && physical_json.starts_with('{'));
                self.active = Some((state, proof));
                self.states += 1;
            }
            Event::Point(p) => {
                let (state, proof) = self.active.take().unwrap();
                assert_eq!(p.point.state, state);
                assert_eq!(p.proof, proof);
                assert_eq!(p.point.index, self.index);
                let value = f64::from_bits(p.point.value_bits);
                assert!(
                    value.is_finite()
                        && (value - self.expect(self.points)).abs() <= 64. * f64::EPSILON * 2.
                );
                if state.method == Method::Event {
                    self.events += 1;
                }
                self.last = Some(p.proof);
                self.points += 1;
            }
            Event::Failure(f) => {
                assert_eq!(f.attempted_ordinal, Some(2));
                assert_eq!(f.current_step_index, 1);
                let d = f.open_diagnostic.unwrap();
                assert_eq!(Some(d.cause), self.failure());
                assert!(d.gauge.is_some());
                assert!(d.active.is_none());
                if self.case == 3 {
                    assert!(d.canonical.is_none() && d.rank.is_none())
                } else {
                    assert!(d.canonical.is_some() && d.rank.is_some())
                }
                self.failures += 1;
            }
            Event::End(e) => {
                assert_eq!(e.accepted_prefix, self.count());
                assert_eq!(e.emitted_prefix, self.count());
                assert_eq!(e.emitted_event_prefix, self.events);
                assert_eq!(e.complete, self.failure().is_none());
                assert_eq!(e.terminal_confirmed, self.failure().is_none());
                self.ends += 1;
            }
        }
    }
    fn done(&self) {
        assert_eq!(self.points, self.count());
        assert_eq!(self.states, self.count());
        assert_eq!(self.headers, 1);
        assert_eq!(self.ends, 1);
        assert_eq!(self.failures, u64::from(self.failure().is_some()));
    }
}
impl NativePhysicsOpenTimedPlanRecordedConsumerV1 for Check {
    fn consume(&mut self, event: Event<'_>) -> Result<(), Stop> {
        self.accept(event);
        Ok(())
    }
}
const CASES: [(&str, u8, u64); 6] = [
    ("fixed_two_v-0-2.ndjson", 0, 2),
    ("pure_g-0-1.ndjson", 1, 1),
    ("positive_text5-0-1.ndjson", 2, 1),
    ("floating-0-1.ndjson", 3, 1),
    ("singular-0-1.ndjson", 4, 1),
    ("unproven-0-2.ndjson", 5, 2),
];
fn direct(bytes: &[u8], case: u8, index: u64) {
    let mut d = Frame::new(index);
    let mut c = Check::new(case, index);
    for line in bytes.split_inclusive(|x| *x == b'\n') {
        let before = d.progress();
        let last = d.last_proof();
        match d.consume_frame(line).unwrap() {
            Some(e) => {
                if let Event::StateBegin { .. } = e {
                    assert_eq!(d.last_proof(), last);
                    assert_eq!(d.progress().complete_prefix, before.complete_prefix);
                }
                if let Event::Point(p) = e {
                    assert_eq!(d.last_proof(), Some(p.proof));
                    assert_eq!(d.progress().complete_prefix, before.complete_prefix + 1);
                }
                c.accept(e);
            }
            None => {
                assert_eq!(d.last_proof(), last);
                assert_eq!(d.progress().complete_prefix, before.complete_prefix);
            }
        }
    }
    c.done();
    assert_eq!(d.last_proof(), c.last);
    assert_eq!(d.finish().unwrap().emitted_prefix, c.count());
    assert_eq!(d.progress().frame_bytes, bytes.len() as u64);
    if case == 0 {
        assert!(
            c.saw_borrowed && c.saw_compact,
            "actual CSC storage variants"
        );
    }
}
#[test]
fn actual_parent_complete_proofs_and_fragments() {
    for (name, case, n) in CASES {
        let bytes = raw(name);
        for index in 0..n {
            direct(&bytes, case, index);
            for size in [1, 7, 127, 4096] {
                let mut d = Decoder::new(Opt {
                    index,
                    input_bytes: bytes.len() as u64,
                })
                .unwrap();
                let mut c = Check::new(case, index);
                for chunk in bytes.chunks(size) {
                    d.feed(chunk, &mut c, &NO).unwrap();
                }
                c.done();
                assert_eq!(d.last_proof(), c.last);
                assert_eq!(d.finish(&NO).unwrap().emitted_prefix, c.count());
                assert_eq!(d.progress().delivered_points, c.count());
                assert_eq!(d.progress().received_bytes, bytes.len() as u64);
                assert!(d.first_error().is_none());
            }
        }
    }
}
#[test]
fn actual_scale_complete_and_range() {
    // These actual outputs are copied from the scored F2 producer gate.
    // Range corpus is small; full 400k actual values are separately explicitly run.
    let bytes = raw("scale_100k-31-65.ndjson");
    direct(&bytes, 6, 31);
    direct(&bytes, 6, 95);
    let bytes = raw("scale_100k-99999-1.ndjson");
    direct(&bytes, 6, 99999);
}
#[test]
#[ignore = "actual producer full 400k recorded observations"]
fn actual_full_scale_canonical_decoder() {
    let bytes = raw("scale_100k-0-100000.ndjson");
    let mut d = Decoder::new(Opt {
        index: 99999,
        input_bytes: bytes.len() as u64,
    })
    .unwrap();
    let mut c = Check::new(6, 99999);
    for chunk in bytes.chunks(65521) {
        d.feed(chunk, &mut c, &NO).unwrap();
    }
    c.done();
    assert_eq!(d.finish(&NO).unwrap().emitted_prefix, 4);
    assert_eq!(d.progress().delivered_points, 4);
}
fn field<'a>(line: &'a str, key: &str) -> &'a str {
    let mark = format!("\"{key}\":");
    let s = line.split_once(&mark).unwrap().1;
    if s.starts_with('[') {
        let mut depth = 0;
        for (i, ch) in s.bytes().enumerate() {
            if ch == b'[' {
                depth += 1
            } else if ch == b']' {
                depth -= 1;
                if depth == 0 {
                    return &s[..=i];
                }
            }
        }
        panic!("array extent")
    }
    let end = s.find([',', '}']).unwrap_or(s.len());
    &s[..end]
}
fn changed(line: &str, key: &str, v: &str) -> String {
    let old = field(line, key);
    line.replacen(&format!("\"{key}\":{old}"), &format!("\"{key}\":{v}"), 1)
}
#[inline(never)]
fn transactional_mutation(name: &str, kind: &str, needle: &str, replacement: &str, index: u64) {
    let bytes = raw(name);
    let mut d = Frame::new(index);
    let mut hit = false;
    for line in bytes.split_inclusive(|b| *b == b'\n') {
        let s = std::str::from_utf8(line).unwrap();
        if !hit && s.contains(&format!("\"kind\":\"{kind}\"")) && s.contains(needle) {
            let bad = s.replacen(needle, replacement, 1);
            let p = d.progress();
            let h = d.header();
            let last = d.last_proof();
            let f = d.failure();
            let en = d.end();
            assert!(d.consume_frame(bad.as_bytes()).is_err(), "{bad}");
            assert_eq!(d.progress(), p);
            assert_eq!(d.header(), h);
            assert_eq!(d.last_proof(), last);
            assert_eq!(d.failure(), f);
            assert_eq!(d.end(), en);
            hit = true;
        }
        d.consume_frame(line).unwrap();
    }
    assert!(hit);
    d.finish().unwrap();
}
#[test]
fn proof_corruption_transaction_and_old_schema_isolation() {
    let name = "fixed_two_v-0-2.ndjson";
    for (needle, replacement) in [
        ("\"program_schema\":3", "\"program_schema\":2"),
        ("\"gauge\":\"referenced\"", "\"gauge\":\"floating\""),
        ("\"ground_root\":0", "\"ground_root\":18446744073709551615"),
        ("\"open_devices\":0", "\"open_devices\":3"),
        (
            "\"gauge_authorized\":",
            "\"gauge_authorized\":0,\"unknown\":",
        ),
        ("\"csc_nnz\":3", "\"csc_nnz\":1"),
        ("\"canonical_prepaid\":20", "\"canonical_prepaid\":19"),
        ("\"rank\":\"singleton\"", "\"rank\":\"unproven\""),
        (
            "\"rank_authorized\":",
            "\"rank_authorized\":0,\"rank_authorized\":",
        ),
    ] {
        transactional_mutation(name, "state_begin", needle, replacement, 0);
    }
    // Use actual owner literals, not guessed generation numbers.
    let bytes = raw(name);
    let text = std::str::from_utf8(&bytes).unwrap();
    let first = text
        .lines()
        .find(|l| l.contains("\"kind\":\"state_begin\""))
        .unwrap();
    let p = field(first, "csc_ptr_owner");
    let x = field(first, "x_owner_id");
    for (key, v) in [
        ("csc_value_owner", p),
        ("csc_ptr_owner", x),
        ("csc_row_owner", p),
    ] {
        let needle = format!("\"{key}\":{}", field(first, key));
        let repl = format!("\"{key}\":{v}");
        transactional_mutation(name, "state_begin", &needle, &repl, 0);
    }
    let old = raw("old_long.ndjson");
    let first = old.split_inclusive(|x| *x == b'\n').next().unwrap();
    assert!(Frame::new(0).consume_frame(first).is_err());
    let first = bytes.split_inclusive(|x| *x == b'\n').next().unwrap();
    assert!(
        NativePhysicsTimedPlanRecordedFrameDecoderV1::new(0)
            .consume_frame(first)
            .is_err()
    );
}
#[test]
fn failure_prefix_and_aggregate_work_floor_are_transactional() {
    for (name, needle, replacement) in [
        (
            "floating-0-1.ndjson",
            "\"cause\":\"floating\"",
            "\"cause\":\"singular_witness\"",
        ),
        (
            "singular-0-1.ndjson",
            "\"cause\":\"singular_witness\"",
            "\"cause\":\"unproven\"",
        ),
        (
            "unproven-0-2.ndjson",
            "\"cause\":\"unproven\"",
            "\"cause\":\"invented\"",
        ),
        (
            "floating-0-1.ndjson",
            "\"canonical\":null",
            "\"canonical\":{},\"canonical\":null",
        ),
    ] {
        transactional_mutation(name, "failure", needle, replacement, 0);
    }
    let bytes = raw("fixed_two_v-0-2.ndjson");
    let mut d = Frame::new(0);
    for line in bytes.split_inclusive(|b| *b == b'\n') {
        let s = std::str::from_utf8(line).unwrap();
        if s.contains("\"kind\":\"end\"") {
            let p = d.progress();
            let before = d.last_proof();
            // Output-only valid floor: header+6*(state_begin/chunk/end)+Event extra+footer.
            // Actual accepted proof work greatly exceeds this, so must refuse.
            let floor = 256 + 6 * (384 + 128 + 16 + 128) + 2 * 64 + 192;
            let bad = changed(s, "work_spent", &floor.to_string());
            assert!(d.consume_frame(bad.as_bytes()).is_err());
            assert_eq!(d.progress(), p);
            assert_eq!(d.last_proof(), before);
        }
        d.consume_frame(line).unwrap();
    }
    d.finish().unwrap();
}
#[test]
fn incomplete_group_and_sticky_consumer_stop() {
    let bytes = raw("fixed_two_v-0-2.ndjson");
    let lines = bytes.split_inclusive(|b| *b == b'\n').collect::<Vec<_>>();
    let take = lines[0].len() + lines[1].len() + lines[2].len();
    let mut d = Decoder::new(Opt {
        index: 0,
        input_bytes: bytes.len() as u64,
    })
    .unwrap();
    let mut c = Check::new(0, 0);
    d.feed(&bytes[..take], &mut c, &NO).unwrap();
    assert_eq!(c.points, 0);
    assert_eq!(d.last_proof(), None);
    let e = d.finish(&NO).unwrap_err();
    assert_eq!(e.code, Code::Incomplete);
    assert_eq!(d.first_error(), Some(e));
    assert_eq!(d.feed(&bytes[take..], &mut c, &NO).unwrap_err(), e);
    struct Refuse;
    impl NativePhysicsOpenTimedPlanRecordedConsumerV1 for Refuse {
        fn consume(&mut self, event: Event<'_>) -> Result<(), Stop> {
            if matches!(event, Event::Point(_)) {
                Err(NativePhysicsTimedPlanRecordedConsumerStopV1)
            } else {
                Ok(())
            }
        }
    }
    let mut d = Decoder::new(Opt {
        index: 0,
        input_bytes: bytes.len() as u64,
    })
    .unwrap();
    let mut refuse = Refuse;
    let e = d.feed(&bytes, &mut refuse, &NO).unwrap_err();
    assert_eq!(e.code, Code::Consumer);
    assert_eq!(d.progress().decoded.complete_prefix, 1);
    assert_eq!(d.progress().delivered_points, 0);
    assert!(d.last_proof().is_some());
    assert_eq!(d.feed(b"", &mut refuse, &NO).unwrap_err(), e);
}
