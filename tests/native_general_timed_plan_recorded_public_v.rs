//! Independent schema8 decoder V preregistration, exact real N6a7b producer bytes.
//! Full scale comes from the immutable raw corpus via NV_SCHEMA8_V_CORPUS.
use ruat::native_physics_series::*;
use std::{io::Read, path::PathBuf, sync::atomic::AtomicBool};
static NO: AtomicBool = AtomicBool::new(false);
type Frame = NativePhysicsGeneralTimedPlanRecordedFrameDecoderV1;
type Decoder = NativePhysicsGeneralTimedPlanRecordedDecoderV1;
type Event<'a> = NativePhysicsGeneralTimedPlanRecordedEventV1<'a>;
type Opt = NativePhysicsTimedPlanRecordedOptionsV1;
type Stop = NativePhysicsTimedPlanRecordedConsumerStopV1;
type State = NativePhysicsTimedPlanRecordedStateV1;
type Method = NativePhysicsTimedPlanRecordedMethodV1;
type Unit = NativePhysicsSeriesUnitV1;
const C: &str = "coupled-0-2-ordinary-f64-none-exact-componentwise.ndjson";
fn fixture(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("validation/native-general-timed-plan-recorded-v/fixtures");
    if name == "scale-0-100000.ndjson" {
        return std::env::var_os("NV_SCHEMA8_V_CORPUS")
            .map(PathBuf::from)
            .unwrap_or(d)
            .join(name);
    }
    d.join(name)
}
fn raw(name: &str) -> Vec<u8> {
    std::fs::read(fixture(name)).unwrap()
}
#[derive(Clone, Copy)]
struct Case {
    n: u64,
    devices: u64,
    start: u64,
    count: u64,
    times: &'static [f64],
    values: &'static [f64],
    tags: &'static [u8],
    directions: &'static [u8],
    nnz: u64,
    fill: u64,
    fail: &'static str,
}
impl Case {
    fn from_name(name: &str) -> Self {
        const T: &[f64] = &[0., 1., 1., 2., 2., 3., 4.];
        const G: &[u8] = &[0, 1, 3, 1, 3, 1, 2];
        let mut r = if name.starts_with("coupled-") {
            Self {
                n: 2,
                devices: 8,
                start: 0,
                count: 2,
                times: T,
                values: &[0., 0., 0., 2., 3., 3., 3.],
                tags: G,
                directions: &[0, 0, 0, 1, 1, 0, 0],
                nnz: 4,
                fill: 0,
                fail: "",
            }
        } else if name.starts_with("scale-") {
            Self {
                n: 100000,
                devices: 449999,
                start: 0,
                count: 100000,
                times: &T[..4],
                values: &[0., 0., 0., 2.],
                tags: &G[..4],
                directions: &[0, 0, 0, 1],
                nnz: 249999,
                fill: 49999,
                fail: "",
            }
        } else if name.starts_with("event_fill_control") {
            Self {
                n: 4,
                devices: 17,
                start: 0,
                count: 4,
                times: &T[..4],
                values: &[0., 0., 1., 2.],
                tags: &G[..4],
                directions: &[0, 0, 1, 1],
                nnz: 9,
                fill: 1,
                fail: "",
            }
        } else if name.starts_with("unproven-") {
            // Old schema7 rejected this non-singular system; native LU schema8 genuinely accepted it.
            Self {
                n: 2,
                devices: 6,
                start: 0,
                count: 2,
                times: &T[..3],
                values: &[0., 0., 0.],
                tags: &G[..3],
                directions: &[0, 0, 0],
                nnz: 4,
                fill: 0,
                fail: "",
            }
        } else {
            let (n, devices, nnz, fill, fail) = if name.starts_with("floating-") {
                (1, 1, 1, 0, "floating")
            } else if name.starts_with("singular-") {
                (1, 3, 1, 0, "singular")
            } else if name.starts_with("uncertified-") {
                (2, 5, 4, 0, "uncertified")
            } else if name.starts_with("event_fill-") {
                (4, 17, 9, 1, "fill")
            } else if name.starts_with("exact_solve_refusal-") {
                (1, 2, 1, 0, "residual")
            } else if name.starts_with("exterior-") {
                (1, 2, 1, 0, "exterior")
            } else {
                panic!("unknown actual corpus {name}")
            };
            let end = if fail == "residual" || fail == "exterior" {
                1
            } else {
                2
            };
            Self {
                n,
                devices,
                start: 0,
                count: n,
                times: &T[..end],
                values: &[0., 0.][..end],
                tags: &G[..end],
                directions: &[0, 0][..end],
                nnz,
                fill,
                fail,
            }
        };
        if name.starts_with("coupled-1-1-") {
            r.start = 1;
            r.count = 1;
        }
        if name == "scale-31-65.ndjson" {
            r.start = 31;
            r.count = 65;
        }
        if name == "scale-99999-1.ndjson" {
            r.start = 99999;
            r.count = 1;
        }
        r
    }
    fn states(self) -> u64 {
        self.times.len() as u64
    }
    fn events(self) -> u64 {
        self.tags.iter().filter(|&&t| t == 3).count() as u64
    }
    fn failed(self) -> bool {
        !self.fail.is_empty()
    }
    fn frames(self) -> u64 {
        2 + self.states() * (3 + self.count.div_ceil(32)) + if self.failed() { 3 } else { 0 }
    }
}
struct Check {
    c: Case,
    index: u64,
    states: u64,
    proofs: u64,
    points: u64,
    headers: u64,
    ends: u64,
    failures: u64,
    prefix: u64,
    active_failure: u64,
    active: Option<State>,
    // No uncontracted nested Proof type names: direct Frame tests check typed equality.
    // Stream event pair compares complete typed Debug representations as an additional consistency check.
    proof_debug: Option<String>,
}
impl Check {
    fn new(c: Case, index: u64) -> Self {
        assert!(index >= c.start && index < c.start + c.count);
        Self {
            c,
            index,
            states: 0,
            proofs: 0,
            points: 0,
            headers: 0,
            ends: 0,
            failures: 0,
            prefix: 0,
            active_failure: 0,
            active: None,
            proof_debug: None,
        }
    }
    fn accept(&mut self, e: Event<'_>) {
        match e {
            Event::Header { header, .. } => {
                assert_eq!(
                    (header.nodes, header.unknowns, header.devices),
                    (self.c.n, self.c.n, self.c.devices)
                );
                assert_eq!(
                    (header.index, header.observe_start, header.observe_count),
                    (self.index, self.c.start, self.c.count)
                );
                assert_eq!(header.unit, Unit::Volt);
                self.headers += 1;
            }
            Event::StateBegin {
                state,
                nonlinear_json,
                physical_json,
            } => {
                assert!(self.active.is_none() && self.proof_debug.is_none());
                let k = self.states as usize;
                assert_eq!(state.ordinal, self.states);
                assert_eq!(state.lineage, self.states + 1);
                assert_eq!(
                    state.predecessor,
                    if k == 0 { None } else { Some(self.states) }
                );
                assert_eq!(state.program_schema, 3);
                assert!(state.committed);
                assert_eq!(state.time_bits, self.c.times[k].to_bits());
                assert_eq!(
                    state.method,
                    [
                        Method::Initial,
                        Method::BackwardEuler,
                        Method::Bdf2,
                        Method::Event
                    ][self.c.tags[k] as usize]
                );
                assert_eq!(
                    state.older_lineage,
                    if self.c.tags[k] == 2 {
                        Some(self.states - 1)
                    } else {
                        None
                    }
                );
                assert_eq!(
                    state.h_bits,
                    if matches!(self.c.tags[k], 1 | 2) {
                        Some(1_f64.to_bits())
                    } else {
                        None
                    }
                );
                assert!(nonlinear_json.contains(&format!(
                    "\"directions_completed\":{}",
                    self.c.directions[k]
                )));
                assert!(physical_json.starts_with('{') && physical_json.ends_with('}'));
                self.active = Some(state);
                self.states += 1;
            }
            Event::LinearProof {
                ordinal,
                proof,
                proof_json,
            } => {
                assert_eq!(Some(ordinal), self.active.map(|s| s.ordinal));
                assert_eq!(ordinal, self.proofs);
                assert!(self.proof_debug.is_none());
                let expected = self.c.nnz + self.c.fill;
                assert!(proof_json.contains(&format!("\"source_nnz\":{}", self.c.nnz)));
                assert!(proof_json.contains(&format!(
                    "\"placements\":{expected},\"fill_insertions\":{},\"pivots\":{}",
                    self.c.fill, self.c.n
                )));
                assert!(proof_json.contains(&format!(
                    "\"rank\":\"proven_non_singular\",\"rank_pivots\":{}",
                    self.c.n
                )));
                if self.c.directions[ordinal as usize] == 0 {
                    assert!(proof_json.contains("\"factor_prepaid\":0,\"solve_prepaid\":0,\"solver_prepaid\":0,\"last_completed\":null"));
                } else {
                    assert!(proof_json.contains("\"last_completed\":{\"input_x_owner\":"));
                    assert!(proof_json.contains(&format!("\"checked_rows\":{}", self.c.n)));
                }
                self.proof_debug = Some(format!("{proof:?}"));
                self.proofs += 1;
            }
            Event::Point { point, proof } => {
                let s = self.active.take().expect("actual accepted group");
                assert_eq!(point.state, s);
                assert_eq!(point.index, self.index);
                assert_eq!(point.unit, Unit::Volt);
                assert_eq!(
                    f64::from_bits(point.value_bits),
                    self.c.values[self.points as usize]
                );
                assert_eq!(self.proof_debug.take().unwrap(), format!("{proof:?}"));
                self.points += 1;
            }
            Event::LinearFailurePrefix {
                attempted_ordinal,
                prefix_json,
                ..
            } => {
                assert!(self.c.failed() && self.active.is_none());
                assert_eq!(self.points, self.c.states());
                assert_eq!(attempted_ordinal, Some(self.points));
                assert_eq!(self.prefix, 0);
                if self.c.fail == "floating" {
                    assert!(
                        prefix_json.contains("\"outcome\":\"floating\"")
                            && prefix_json.contains("\"canonical\":null")
                    );
                }
                if self.c.fail == "singular" {
                    assert!(
                        prefix_json.contains("\"nnz\":0")
                            && prefix_json.contains("\"terminal_factor\":null")
                    );
                }
                if self.c.fail == "uncertified" {
                    assert!(
                        prefix_json.contains("\"nnz\":4")
                            && prefix_json.contains("\"terminal_factor\":null")
                    );
                }
                self.prefix += 1;
            }
            Event::LinearFailureActive {
                attempted_ordinal,
                active_json,
                ..
            } => {
                assert_eq!(attempted_ordinal, Some(self.points));
                assert_eq!(self.prefix, 1);
                let marker = match self.c.fail {
                    "floating" => "\"kind\":\"floating\"",
                    "singular" => "\"code\":\"SingularZeroColumn\"",
                    "uncertified" => "\"code\":\"UnprovenPivot\"",
                    "fill" => "\"code\":\"FillLimit\",\"raw_word\":null,\"need\":10,\"cap\":9",
                    "residual" => "\"kind\":\"residual\",\"evidence\":{\"kind\":\"exact\"",
                    "exterior" => "\"lane\":\"lower\",\"active_direction\":null,\"cause\":null",
                    _ => panic!("unexpected failure"),
                };
                assert!(active_json.contains(marker), "{active_json}");
                if self.c.fail == "residual" {
                    assert!(active_json.contains("\"stage\":\"AuditRows\""));
                }
                self.active_failure += 1;
            }
            Event::Failure(_) => {
                assert_eq!((self.prefix, self.active_failure), (1, 1));
                assert!(self.active.is_none());
                self.failures += 1;
            }
            Event::End(e) => {
                assert_eq!(e.accepted_prefix, self.c.states());
                assert_eq!(e.emitted_prefix, self.c.states());
                assert_eq!(e.committed_event_prefix, self.c.events());
                assert_eq!(e.emitted_event_prefix, self.c.events());
                assert_eq!(e.attempted_pulls, self.c.states());
                assert_eq!(e.complete, !self.c.failed());
                assert_eq!(e.terminal_confirmed, !self.c.failed());
                assert_eq!(e.failure_emitted, self.c.failed());
                self.ends += 1;
            }
        }
    }
    fn done(&self) {
        let n = self.c.states();
        let failed = u64::from(self.c.failed());
        assert_eq!((self.states, self.proofs, self.points), (n, n, n));
        assert_eq!((self.headers, self.ends), (1, 1));
        assert_eq!(
            (self.prefix, self.active_failure, self.failures),
            (failed, failed, failed)
        );
        assert!(self.active.is_none() && self.proof_debug.is_none());
    }
}
impl NativePhysicsGeneralTimedPlanRecordedConsumerV1 for Check {
    fn consume(&mut self, e: Event<'_>) -> Result<(), Stop> {
        self.accept(e);
        Ok(())
    }
}
const SMALL: &[&str] = &[
    "coupled-0-2-ordinary-f64-none-exact-componentwise.ndjson",
    "coupled-0-2-ordinary-f64-none-rounded-componentwise.ndjson",
    "coupled-0-2-certified-pivots-none-exact-componentwise.ndjson",
    "coupled-0-2-certified-pivots-none-rounded-componentwise.ndjson",
    "coupled-0-2-ordinary-f64-exact-power-of-two-rows-exact-componentwise.ndjson",
    "coupled-0-2-ordinary-f64-exact-power-of-two-rows-rounded-componentwise.ndjson",
    "coupled-0-2-certified-pivots-exact-power-of-two-rows-exact-componentwise.ndjson",
    "coupled-0-2-certified-pivots-exact-power-of-two-rows-rounded-componentwise.ndjson",
    "coupled-1-1-signed-zero-policy.ndjson",
    "floating-0-1.ndjson",
    "singular-0-1.ndjson",
    "uncertified-0-2.ndjson",
    "event_fill-0-4.ndjson",
    "exact_solve_refusal-0-1.ndjson",
    "exterior-0-1.ndjson",
    "unproven-0-2.ndjson",
    "event_fill_control-0-4.ndjson",
];
#[inline(never)]
fn direct(bytes: &[u8], c: Case, index: u64) {
    let mut d = Frame::new(index);
    let mut check = Check::new(c, index);
    assert!(d.last_proof().is_none() && d.linear_policy().is_none());
    for line in bytes.split_inclusive(|&x| x == b'\n') {
        let before = d.progress();
        let last = d.last_proof();
        if let Some(e) = d.consume_frame(line).unwrap() {
            match e {
                Event::Header { policy, .. } => assert_eq!(d.linear_policy(), Some(policy)),
                Event::StateBegin { .. } => {
                    assert_eq!(d.last_proof(), last);
                    assert_eq!(
                        d.progress().common.reported_accepted_prefix,
                        before.common.reported_accepted_prefix + 1
                    );
                    assert_eq!(
                        d.progress().common.complete_prefix,
                        before.common.complete_prefix
                    );
                    assert_eq!(d.progress().proof_frames, before.proof_frames);
                }
                Event::LinearProof { .. } => {
                    assert_eq!(d.last_proof(), last);
                    assert_eq!(d.progress().proof_frames, before.proof_frames + 1);
                    assert_eq!(
                        d.progress().common.complete_prefix,
                        before.common.complete_prefix
                    );
                }
                Event::Point { proof, .. } => {
                    assert_eq!(d.last_proof(), Some(proof));
                    assert_eq!(
                        d.progress().common.complete_prefix,
                        before.common.complete_prefix + 1
                    );
                }
                Event::LinearFailurePrefix { .. } => {
                    assert!(
                        d.progress().failure_prefix_seen
                            && !d.progress().failure_active_seen
                            && !d.progress().common.failure_seen
                    );
                    assert_eq!(d.last_proof(), last);
                }
                Event::LinearFailureActive { .. } => {
                    assert!(
                        d.progress().failure_prefix_seen
                            && d.progress().failure_active_seen
                            && !d.progress().common.failure_seen
                    );
                    assert_eq!(d.last_proof(), last);
                }
                Event::Failure(_) => assert!(d.progress().common.failure_seen),
                Event::End(_) => assert_eq!(d.last_proof(), last),
            }
            check.accept(e);
        } else {
            assert_eq!(d.last_proof(), last);
            assert_eq!(
                d.progress().common.complete_prefix,
                before.common.complete_prefix
            );
        }
    }
    check.done();
    let p = d.progress();
    assert_eq!(p.common.frames, c.frames());
    assert_eq!(p.common.frame_bytes, bytes.len() as u64);
    assert_eq!(p.proof_frames, c.states());
    assert_eq!(d.finish().unwrap().emitted_prefix, c.states());
}
#[inline(never)]
fn fragmented(bytes: &[u8], c: Case, index: u64, sizes: &[usize]) {
    for &size in sizes {
        let mut d = Decoder::new(Opt {
            index,
            input_bytes: bytes.len() as u64,
        })
        .unwrap();
        let mut check = Check::new(c, index);
        for chunk in bytes.chunks(size) {
            d.feed(chunk, &mut check, &NO).unwrap();
        }
        check.done();
        assert_eq!(d.finish(&NO).unwrap().emitted_prefix, c.states());
        let p = d.progress();
        assert_eq!(p.common.decoded.frames, c.frames());
        assert_eq!(p.common.delivered_points, c.states());
        assert_eq!(p.common.received_bytes, bytes.len() as u64);
        let delivered = 2 + 3 * c.states() + if c.failed() { 3 } else { 0 };
        assert_eq!(p.common.delivered_events, delivered);
        assert_eq!(p.proof_frames, c.states());
        assert!(d.first_error().is_none());
    }
}
#[test]
fn actual_schema8_all_policies_and_failures() {
    for &name in SMALL {
        let c = Case::from_name(name);
        let bytes = raw(name);
        for index in c.start..c.start + c.count {
            direct(&bytes, c, index);
            fragmented(&bytes, c, index, &[1, 127, 4096]);
        }
    }
}
#[test]
fn actual_schema8_scale_ranges_and_selected_indices() {
    for name in ["scale-31-65.ndjson", "scale-99999-1.ndjson"] {
        let c = Case::from_name(name);
        let bytes = raw(name);
        for index in [c.start, c.start + c.count / 2, c.start + c.count - 1] {
            direct(&bytes, c, index);
            fragmented(&bytes, c, index, &[7, 4096]);
        }
    }
}
#[test]
#[ignore = "Actual full scale 400,000 observations, 12,514 frames, each selected decoder emits exactly four points"]
fn actual_schema8_full_scale_streamed_selected_indices() {
    let name = "scale-0-100000.ndjson";
    let c = Case::from_name(name);
    let path = fixture(name);
    let size = std::fs::metadata(&path).unwrap().len();
    assert_eq!(size, 34278242);
    for index in [0, 50000, 99999] {
        let mut f = std::fs::File::open(&path).unwrap();
        let mut buf = vec![0; 65521];
        let mut d = Decoder::new(Opt {
            index,
            input_bytes: size,
        })
        .unwrap();
        let mut check = Check::new(c, index);
        loop {
            let n = f.read(&mut buf).unwrap();
            if n == 0 {
                break;
            }
            d.feed(&buf[..n], &mut check, &NO).unwrap();
        }
        check.done();
        assert_eq!(d.finish(&NO).unwrap().emitted_prefix, 4);
        let p = d.progress();
        assert_eq!(p.common.decoded.frames, 12514);
        assert_eq!(p.common.delivered_points, 4);
        assert_eq!(p.common.received_bytes, size);
        assert_eq!(p.proof_frames, 4);
        assert_eq!(p.common.decoded.complete_event_prefix, 1);
    }
}
#[inline(never)]
fn mutate(
    name: &str,
    kind: &str,
    ordinal: Option<u64>,
    needle: &str,
    replacement: &str,
    repeat: usize,
) {
    let bytes = raw(name);
    let mut d = Frame::new(0);
    let mut hit = false;
    for line in bytes.split_inclusive(|&x| x == b'\n') {
        let s = std::str::from_utf8(line).unwrap();
        if !hit
            && s.contains(&format!("\"kind\":\"{kind}\""))
            && ordinal.is_none_or(|o| s.contains(&format!("\"ordinal\":{o},")))
            && s.contains(needle)
        {
            assert!(s.matches(needle).count() >= repeat);
            let bad = s.replacen(needle, replacement, repeat);
            assert_ne!(bad, s);
            let p = d.progress();
            let h = d.header();
            let policy = d.linear_policy();
            let last = d.last_proof();
            let f = d.failure();
            let end = d.end();
            assert!(
                d.consume_frame(bad.as_bytes()).is_err(),
                "accepted altered actual frame: {bad}"
            );
            assert_eq!(d.progress(), p);
            assert_eq!(d.header(), h);
            assert_eq!(d.linear_policy(), policy);
            assert_eq!(d.last_proof(), last);
            assert_eq!(d.failure(), f);
            assert_eq!(d.end(), end);
            hit = true;
        }
        d.consume_frame(line).unwrap();
    }
    assert!(hit, "unexercised mutation {needle}");
    d.finish().unwrap();
}
#[test]
fn actual_numeric_and_temporal_proof_mutations_are_atomic() {
    // Actual ordinal3 has RHS [19,4] -> accepted x [19,5], solve [22,1] -> terminal F0 [22,2].
    // A false equal generation is invalid, while the untouched genuine later generation is admitted.
    for (needle, change, repeat) in [
        ("\"rhs_owner\":[19,4]", "\"rhs_owner\":[19,5]", 2),
        ("\"output_owner\":[22,1]", "\"output_owner\":[22,2]", 1),
        ("\"solver_prepaid\":12073", "\"solver_prepaid\":12072", 1),
        (
            "\"prepaid\":1104,\"authorized\":1104",
            "\"prepaid\":1104,\"authorized\":1103",
            1,
        ),
        (
            "\"factor_capacity_bytes\":[192,32]",
            "\"factor_capacity_bytes\":[184,32]",
            1,
        ),
        // Valid i32 extremes with positive normalized mantissas; avoid unrestricted exponent shifts.
        (
            "\"lower\":[0,0,6755399441055744,0,-49]",
            "\"lower\":[0,4503599627370496,4503599627370496,2147483647,-2147483648]",
            1,
        ),
        (
            "\"upper\":[0,0,6755399441055744,0,-49]",
            "\"upper\":[0,4503599627370496,4503599627370496,-2147483648,2147483647]",
            1,
        ),
        (
            "\"lower\":[0,0,6755399441055744,0,-49]",
            "\"lower\":[0,1,6755399441055744,0,-49]",
            1,
        ),
    ] {
        mutate(C, "linear_proof", Some(3), needle, change, repeat);
    }
    let name = "exact_solve_refusal-0-1.ndjson";
    for (old, new) in [
        (
            "\"lower\":[0,4503599627370496,4503599627370496,-106,-51]",
            "\"lower\":[1,4503599627370496,4503599627370496,-106,-51]",
        ),
        (
            "\"tolerance_bits\":\"0000000000000000\"",
            "\"tolerance_bits\":\"8000000000000000\"",
        ),
        (
            "\"lower\":[0,4503599627370496,4503599627370496,-106,-51],\"upper\":[0,4503599627370496,9007199254740991,-106,-52]",
            "\"lower\":[0,0,4503599627370496,0,-51],\"upper\":[0,0,9007199254740991,0,-52]",
        ),
    ] {
        mutate(name, "linear_failure_active", None, old, new, 1);
    }
    mutate(
        "uncertified-0-2.ndjson",
        "linear_failure_active",
        None,
        "\"operation\":\"factor\"",
        "\"operation\":\"solve\"",
        1,
    );
}
#[test]
fn actual_empty_ingress_and_legacy_schema_isolation() {
    for name in [
        "marker5.ndjson",
        "missing_end.ndjson",
        "terminal_fill.ndjson",
        "out_of_range.ndjson",
        "missing_policy.ndjson",
        "duplicate_policy.ndjson",
        "signed_fill.ndjson",
        "underflow_tolerance.ndjson",
    ] {
        assert!(raw(name).is_empty());
        assert!(Frame::new(0).finish().is_err());
    }
    let n = raw(C);
    let h = n.split_inclusive(|&x| x == b'\n').next().unwrap();
    let mut d6 = NativePhysicsTimedPlanRecordedFrameDecoderV1::new(0);
    assert!(d6.consume_frame(h).is_err());
    let mut d7 = NativePhysicsOpenTimedPlanRecordedFrameDecoderV1::new(0);
    assert!(d7.consume_frame(h).is_err());
    let old = raw("legacy-old_long.ndjson");
    let mut d6 = NativePhysicsTimedPlanRecordedFrameDecoderV1::new(0);
    for l in old.split_inclusive(|&x| x == b'\n') {
        d6.consume_frame(l).unwrap();
    }
    assert_eq!(d6.finish().unwrap().emitted_prefix, 49);
    assert!(
        Frame::new(0)
            .consume_frame(old.split_inclusive(|&x| x == b'\n').next().unwrap())
            .is_err()
    );
    for name in [
        "legacy-fixed_two_v-0-2.ndjson",
        "legacy-pure_g-0-1.ndjson",
        "legacy-unproven-0-2.ndjson",
    ] {
        let old = raw(name);
        let mut d7 = NativePhysicsOpenTimedPlanRecordedFrameDecoderV1::new(0);
        let mut g = Frame::new(0);
        assert!(
            g.consume_frame(old.split_inclusive(|&x| x == b'\n').next().unwrap())
                .is_err()
        );
        for l in old.split_inclusive(|&x| x == b'\n') {
            d7.consume_frame(l).unwrap();
        }
        let end = d7.finish().unwrap();
        assert_eq!(end.complete, !name.contains("unproven"));
        assert_eq!(
            end.emitted_prefix,
            if name.contains("unproven") { 2 } else { 6 }
        );
    }
}
