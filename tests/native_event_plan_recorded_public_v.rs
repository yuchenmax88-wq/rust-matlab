//! Independent pre-code V: actual parent streams and separately derived Fraction oracle.
use ruat::native_physics_series::*;
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
type Owner = NativePhysicsRecordedOwnerV1;
type Unit = NativePhysicsSeriesUnitV1;
type Header = NativePhysicsEventPlanRecordedHeaderV1;
type Side = NativePhysicsEventPlanRecordedSideV1;
type Method = NativePhysicsEventPlanRecordedMethodV1;
type Role = NativePhysicsEventPlanRecordedRoleV1;
type Sample = NativePhysicsEventPlanRecordedSampleV1;
type Disposition = NativePhysicsEventPlanRecordedDispositionV1;
type StopReason = NativePhysicsEventPlanRecordedStopReasonV1;
type Status = NativePhysicsEventPlanRecordedStatusV1;
type ActionResult = NativePhysicsEventPlanRecordedActionResultV1;
type ControllerOutcome = NativePhysicsEventPlanRecordedControllerOutcomeV1;
type Failure = NativePhysicsEventPlanRecordedFailureV1;
type Outcome = NativePhysicsEventPlanRecordedOutcomeV1;
type Work = NativePhysicsEventPlanRecordedWorkV1;
type Bracket = NativePhysicsEventPlanRecordedBracketV1;
type Action = NativePhysicsEventPlanRecordedActionV1;
type State = NativePhysicsEventPlanRecordedStateV1;
type End = NativePhysicsEventPlanRecordedEndV1;
type Event<'a> = NativePhysicsEventPlanRecordedEventV1<'a>;
type Frame = NativePhysicsEventPlanRecordedFrameDecoderV1;
type Decoder = NativePhysicsEventPlanRecordedDecoderV1;
type Opt = NativePhysicsEventPlanRecordedOptionsV1;
type Code = NativePhysicsEventPlanRecordedErrorCodeV1;
type Stop = NativePhysicsEventPlanRecordedConsumerStopV1;
// Frozen static reference holds the complete actual inline Action record
// without heap allocation or changing captured evidence.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy)]
enum Ref {
    Header(Header),
    Action(Action),
    State(State, &'static str, &'static str),
    Point(State, &'static [u64]),
    End(End),
}
include!("../validation/native-event-plan-recorded-v/reference.rs");
#[derive(Clone, Copy)]
struct Case {
    raw: &'static [u8],
    reference: &'static [Ref],
}
const CASES: [Case; 8] = [
    Case {
        raw: include_bytes!(
            "../validation/native-event-plan-recorded-v/fixtures/two_events.ndjson"
        ),
        reference: TWO_EVENTS,
    },
    Case {
        raw: include_bytes!(
            "../validation/native-event-plan-recorded-v/fixtures/two_events_range.ndjson"
        ),
        reference: TWO_EVENTS_RANGE,
    },
    Case {
        raw: include_bytes!(
            "../validation/native-event-plan-recorded-v/fixtures/multichunk.ndjson"
        ),
        reference: MULTICHUNK,
    },
    Case {
        raw: include_bytes!(
            "../validation/native-event-plan-recorded-v/fixtures/multichunk_range.ndjson"
        ),
        reference: MULTICHUNK_RANGE,
    },
    Case {
        raw: include_bytes!("../validation/native-event-plan-recorded-v/fixtures/empty.ndjson"),
        reference: EMPTY,
    },
    Case {
        raw: include_bytes!(
            "../validation/native-event-plan-recorded-v/fixtures/early_finished.ndjson"
        ),
        reference: EARLY_FINISHED,
    },
    Case {
        raw: include_bytes!("../validation/native-event-plan-recorded-v/fixtures/pending.ndjson"),
        reference: PENDING,
    },
    Case {
        raw: include_bytes!(
            "../validation/native-event-plan-recorded-v/fixtures/incompatible.ndjson"
        ),
        reference: INCOMPATIBLE,
    },
];
fn header(c: Case) -> Header {
    match c.reference[0] {
        Ref::Header(h) => h,
        _ => unreachable!(),
    }
}
fn end(c: Case) -> End {
    match c.reference[c.reference.len() - 1] {
        Ref::End(e) => e,
        _ => unreachable!(),
    }
}
struct Verify {
    case: Case,
    index: u64,
    cursor: usize,
    points: u64,
}
impl Verify {
    fn new(case: Case, index: u64) -> Self {
        Self {
            case,
            index,
            cursor: 0,
            points: 0,
        }
    }
    fn check(&mut self, e: Event<'_>) {
        let h = header(self.case);
        let unit = if self.index < h.nodes {
            Unit::Volt
        } else {
            Unit::Ampere
        };
        match (self.case.reference[self.cursor], e) {
            (Ref::Header(mut a), Event::Header(b)) => {
                a.index = self.index;
                a.unit = unit;
                assert_eq!(a, b);
            }
            (Ref::Action(a), Event::Action(b)) => assert_eq!(a, b),
            (
                Ref::State(a, n, p),
                Event::StateBegin {
                    state,
                    nonlinear_json,
                    physical_json,
                },
            ) => {
                assert_eq!(a, state);
                assert_eq!(nonlinear_json, n);
                assert_eq!(physical_json, p);
                assert!(nonlinear_json.starts_with('{') && physical_json.ends_with('}'));
            }
            (Ref::Point(a, b), Event::Point(p)) => {
                assert_eq!(p.state, a);
                assert_eq!((p.index, p.unit), (self.index, unit));
                assert_eq!(p.value_bits, b[(self.index - h.observe_start) as usize]);
                // Actual parent reference above is raw bits; independent analytic
                // oracle here checks true common-mode trajectories and contradiction.
                let t = f64::from_bits(a.time_bits);
                let actual = f64::from_bits(p.value_bits);
                let expected = if h.nodes == 2 {
                    [1., 1. + 8. * t, -1., 0.][self.index as usize]
                } else {
                    let s = (if a.side == Side::Left { 1. } else { 2. }) + 8. * t;
                    if self.index < h.nodes {
                        s + 1. - (self.index % 2) as f64
                    } else {
                        0.
                    }
                };
                assert!(
                    actual.is_finite()
                        && (actual - expected).abs() <= 64. * f64::EPSILON * expected.abs().max(1.)
                );
                self.points += 1;
            }
            (Ref::End(a), Event::End(b)) => assert_eq!(a, b),
            _ => panic!("event sequence mismatch at {}", self.cursor),
        }
        self.cursor += 1;
    }
    fn done(&self) {
        assert_eq!(self.cursor, self.case.reference.len());
        assert_eq!(self.points, end(self.case).emitted_prefix);
    }
}
impl NativePhysicsEventPlanRecordedConsumerV1 for Verify {
    fn consume(&mut self, e: Event<'_>) -> Result<(), Stop> {
        self.check(e);
        Ok(())
    }
}
fn direct(c: Case, index: u64) {
    let mut d = Frame::new(index);
    let mut v = Verify::new(c, index);
    for line in c.raw.split_inclusive(|b| *b == b'\n') {
        let before = d.progress();
        let event = d.consume_frame(line).unwrap();
        let after = d.progress();
        assert_eq!(after.frame_bytes, before.frame_bytes + line.len() as u64);
        assert_eq!(after.frames, before.frames + 1);
        if let Some(e) = event {
            if matches!(e, Event::Point(_)) {
                assert_eq!(after.complete_prefix, before.complete_prefix + 1);
                assert!(before.active_ordinal.is_some() && after.active_ordinal.is_none());
            } else {
                assert_eq!(after.complete_prefix, before.complete_prefix);
            }
            v.check(e);
        } else {
            assert_eq!(after.complete_prefix, before.complete_prefix);
            assert!(after.observations_in_active > before.observations_in_active);
        }
    }
    v.done();
    let e = d.finish().unwrap();
    assert_eq!(e, end(c));
    assert_eq!(d.end(), Some(e));
    let p = d.progress();
    assert!(p.ended);
    assert_eq!(p.frame_bytes, c.raw.len() as u64);
    assert_eq!(
        (
            p.complete_prefix,
            p.complete_accepted_prefix,
            p.complete_retained_prefix,
            p.actions,
            p.reported_event_prefix,
            p.reported_begin_prefix
        ),
        (
            e.emitted_prefix,
            e.accepted_prefix,
            e.retained_prefix,
            e.completed_actions,
            e.committed_event_prefix,
            e.committed_begin_prefix
        )
    );
    assert_eq!(
        (p.status, p.next_ordinal, p.last_committed_time_bits),
        (Some(e.status), e.next_ordinal, Some(e.time_bits))
    );
    assert_eq!(p.expected_groups, 0);
    assert!(p.active_ordinal.is_none());
}
#[test]
fn actual_parent_all_selected_coordinates_direct() {
    for c in CASES {
        let h = header(c);
        for index in h.observe_start..h.observe_start + h.observe_count {
            direct(c, index);
        }
    }
}
fn incremental(c: Case, index: u64, chunks: impl IntoIterator<Item = usize>) {
    let mut d = Decoder::new(Opt {
        index,
        input_bytes: c.raw.len() as u64,
    })
    .unwrap();
    let mut v = Verify::new(c, index);
    let mut i = 0;
    for len in chunks {
        let end = (i + len).min(c.raw.len());
        d.feed(&c.raw[i..end], &mut v, &NO).unwrap();
        i = end;
        if i == c.raw.len() {
            break;
        }
    }
    if i < c.raw.len() {
        d.feed(&c.raw[i..], &mut v, &NO).unwrap();
    }
    assert_eq!(d.finish(&NO).unwrap(), end(c));
    assert_eq!(d.finish(&NO).unwrap(), end(c));
    assert_eq!(d.end(), Some(end(c)));
    assert!(d.first_error().is_none());
    let p = d.progress();
    assert!(p.finished);
    assert_eq!(p.received_bytes, c.raw.len() as u64);
    assert_eq!(p.buffered_bytes, 0);
    assert_eq!(p.delivered_events, c.reference.len() as u64);
    assert_eq!(p.decoded.complete_prefix, end(c).emitted_prefix);
    v.done();
}
#[test]
fn actual_parent_incremental_bytewise_and_every_boundary() {
    for c in CASES {
        let i = header(c).observe_start;
        incremental(c, i, std::iter::repeat_n(1, c.raw.len()));
        // Every actual boundary split in two chunks.
        let mut pos = 0;
        for line in c.raw.split_inclusive(|b| *b == b'\n') {
            pos += line.len();
            incremental(c, i, [pos, c.raw.len() - pos]);
        }
    }
    // Split at every byte boundary, including interior token/float/owner/raw object.
    let c = CASES[4];
    for i in 0..=c.raw.len() {
        incremental(c, 3, [i, c.raw.len() - i]);
    }
}
#[test]
fn actual_multichunk_random_partitions() {
    for c in [CASES[2], CASES[3]] {
        let h = header(c);
        let mut seed = 0x1234_5678_u64;
        let chunks = (0..c.raw.len()).map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((seed >> 32) % 257 + 1) as usize
        });
        incremental(c, h.observe_start + h.observe_count - 1, chunks);
    }
}
#[inline(never)]
fn reject(needle: &str, replacement: &str, code: Code) {
    let c = CASES[0];
    let mut d = Frame::new(1);
    let mut mutated = false;
    for frame in c.raw.split_inclusive(|b| *b == b'\n') {
        let raw = std::str::from_utf8(frame).unwrap();
        if !mutated && raw.contains(needle) {
            let bad = raw.replacen(needle, replacement, 1);
            let p = d.progress();
            let h = d.header();
            let end = d.end();
            let e = d.consume_frame(bad.as_bytes()).unwrap_err();
            assert_eq!(e.code, code, "mutation {needle} -> {replacement}");
            assert_eq!(e.offset, p.frame_bytes);
            assert_eq!(d.progress(), p);
            assert_eq!(d.header(), h);
            assert_eq!(d.end(), end);
            mutated = true;
        }
        d.consume_frame(frame).unwrap();
    }
    assert!(mutated, "mutation target absent {needle}");
    assert_eq!(d.finish().unwrap(), end(c)); // transactional retry exact actual frame
}
#[test]
fn actual_mutations_strict_lexical_and_geometry() {
    let mut out_of_range = Frame::new(6);
    let first = CASES[0]
        .raw
        .split_inclusive(|b| *b == b'\n')
        .next()
        .unwrap();
    assert_eq!(
        out_of_range.consume_frame(first).unwrap_err().code,
        Code::Selection
    );
    for schema in 1..=4 {
        reject(
            "\"schema\":5",
            &format!("\"schema\":{schema}"),
            Code::Protocol,
        );
    }
    reject("\"nodes\":4", "\"nodes\":4,\"nodes\":4", Code::FrameSyntax);
    reject("\"nodes\":4", "\"unknown\":4", Code::FrameSyntax);
    reject(
        "\"nodes\":4,\"devices\":12",
        "\"devices\":12,\"nodes\":4",
        Code::FrameSyntax,
    );
    reject(
        "\"nodes\":4",
        "\"nodes\":18446744073709551616",
        Code::FrameSyntax,
    );
    reject("\"nodes\":4", "\"nodes\":04", Code::FrameSyntax);
    reject(
        "\"source_owner_ids\":[[0,1]",
        "\"source_owner_ids\":[[4294967296,1]",
        Code::FrameSyntax,
    );
    reject(
        "\"source_owner_ids\":[[0,1]",
        "\"source_owner_ids\":[[0,0]",
        Code::Protocol,
    );
    reject(
        "\"right_drive_owner_ids\":[[5,1]",
        "\"right_drive_owner_ids\":[[15,1]",
        Code::Protocol,
    );
    reject("\"observe_count\":6", "\"observe_count\":0", Code::Protocol);
}
#[test]
fn actual_mutations_state_temporal_and_unselected_values() {
    reject(
        "\"role\":\"retained_midpoint\"",
        "\"role\":\"midpoint\"",
        Code::Protocol,
    );
    reject("\"committed\":false", "\"committed\":true", Code::Protocol);
    reject("\"side\":\"L\"", "\"side\":\"R\"", Code::Protocol);
    reject("\"lineage\":3", "\"lineage\":1", Code::Protocol);
    reject("\"predecessor\":1", "\"predecessor\":2", Code::Protocol);
    reject(
        "\"h_bits\":\"3fb0000000000000\"",
        "\"h_bits\":\"3fc0000000000000\"",
        Code::Protocol,
    );
    reject(
        "\"time\":0.00000000000000000e0",
        "\"time\":-0.00000000000000000e0",
        Code::Value,
    );
    reject(
        "\"physical_authorized\":3373",
        "\"physical_authorized\":340282366920938463463374607431768211456",
        Code::FrameSyntax,
    );
    reject(
        "\"index\":0,\"unit\":\"V\"",
        "\"index\":0,\"unit\":\"A\"",
        Code::Protocol,
    );
    reject(
        "\"index\":0,\"unit\":\"V\",\"bits\":\"4000000000000000\"",
        "\"index\":0,\"unit\":\"V\",\"bits\":\"3ff0000000000000\"",
        Code::Value,
    );
    reject("\"first_index\":0", "\"first_index\":1", Code::Protocol);
    reject(
        "\"count\":6,\"values\"",
        "\"count\":5,\"values\"",
        Code::Protocol,
    );
}
#[test]
fn actual_mutations_commit_bracket_and_footer() {
    reject("\"crossing\":[1,2]", "\"crossing\":[0,1]", Code::Protocol);
    reject(
        "\"width_upper_bits\":\"3fb0000000000000\"",
        "\"width_upper_bits\":\"3fa0000000000000\"",
        Code::Protocol,
    );
    reject(
        "\"event_committed\":true",
        "\"event_committed\":false",
        Code::Protocol,
    );
    reject("\"ordinal_after\":1", "\"ordinal_after\":2", Code::Protocol);
    reject("\"event_lineage\":5", "\"event_lineage\":4", Code::Protocol);
    reject(
        "\"outcome\":\"complete\"",
        "\"outcome\":\"error\"",
        Code::Protocol,
    );
    reject(
        "\"accepted_prefix\":3",
        "\"accepted_prefix\":7",
        Code::Protocol,
    );
    reject(
        "\"response_before_end\":17660",
        "\"response_before_end\":17661",
        Code::Protocol,
    );
    reject(
        "\"verified_external\":false",
        "\"verified_external\":true",
        Code::Protocol,
    );
}
#[derive(Default)]
struct Count {
    events: u64,
    points: u64,
}
impl NativePhysicsEventPlanRecordedConsumerV1 for Count {
    fn consume(&mut self, e: Event<'_>) -> Result<(), Stop> {
        self.events += 1;
        if matches!(e, Event::Point(_)) {
            self.points += 1;
        }
        Ok(())
    }
}
#[test]
fn actual_incomplete_no_point_and_sticky_trailing() {
    let c = CASES[0];
    let mut frames = c.raw.split_inclusive(|b| *b == b'\n');
    let mut d = Frame::new(1);
    let first = frames.next().unwrap();
    let second = frames.next().unwrap();
    let third = frames.next().unwrap();
    let fourth = frames.next().unwrap();
    d.consume_frame(first).unwrap();
    d.consume_frame(second).unwrap();
    assert_eq!(d.progress().complete_prefix, 0);
    assert_eq!(d.finish().unwrap_err().code, Code::Incomplete);
    assert_eq!(d.consume_frame(fourth).unwrap_err().code, Code::Protocol);
    assert_eq!(d.progress().complete_prefix, 0);
    assert!(d.consume_frame(third).unwrap().is_none());
    assert_eq!(d.progress().complete_prefix, 0);
    assert!(matches!(
        d.consume_frame(fourth).unwrap(),
        Some(Event::Point(_))
    ));
    let mut partial = Decoder::new(Opt {
        index: 1,
        input_bytes: c.raw.len() as u64,
    })
    .unwrap();
    let mut incomplete = Count::default();
    partial
        .feed(&c.raw[..first.len() + second.len()], &mut incomplete, &NO)
        .unwrap();
    assert_eq!(incomplete.points, 0);
    let err = partial.finish(&NO).unwrap_err();
    assert_eq!(err.code, Code::Incomplete);
    assert_eq!(partial.first_error(), Some(err));
    assert_eq!(partial.feed(third, &mut incomplete, &NO).unwrap_err(), err);
    assert_eq!(incomplete.points, 0);
    let mut stream = Decoder::new(Opt {
        index: 1,
        input_bytes: c.raw.len() as u64 + 1,
    })
    .unwrap();
    let mut count = Count::default();
    let mut data = c.raw.to_vec();
    data.push(b'x');
    let first = stream.feed(&data, &mut count, &NO).unwrap_err();
    assert_eq!(first.code, Code::Protocol);
    assert_eq!(first.offset, c.raw.len() as u64);
    assert_eq!(count.points, 7);
    assert_eq!(stream.first_error(), Some(first));
    let p = stream.progress();
    assert_eq!(stream.finish(&NO).unwrap_err(), first);
    assert_eq!(stream.feed(b"", &mut count, &NO).unwrap_err(), first);
    assert_eq!(stream.progress(), p);
}
