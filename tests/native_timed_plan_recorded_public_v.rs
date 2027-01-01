//! N5a3b2c independent pre-code actual schema6 producer fixtures.
use ruat::native_physics_series::*;
use std::sync::atomic::{AtomicBool, Ordering};
static NO: AtomicBool = AtomicBool::new(false);
type Owner = NativePhysicsRecordedOwnerV1;
type Unit = NativePhysicsSeriesUnitV1;
type Header = NativePhysicsTimedPlanRecordedHeaderV1;
type Method = NativePhysicsTimedPlanRecordedMethodV1;
type Role = NativePhysicsTimedPlanRecordedRoleV1;
type Sample = NativePhysicsTimedPlanRecordedSampleV1;
type Disposition = NativePhysicsTimedPlanRecordedDispositionV1;
type Work = NativePhysicsTimedPlanRecordedWorkV1;
type ScheduleSelection = NativePhysicsTimedPlanRecordedScheduleSelectionV1;
type RosterSelection = NativePhysicsTimedPlanRecordedRosterSelectionV1;
type State = NativePhysicsTimedPlanRecordedStateV1;
type Failure = NativePhysicsTimedPlanRecordedFailureV1;
type FailureClass = NativePhysicsTimedPlanRecordedFailureClassV1;
type FailureCause = NativePhysicsTimedPlanRecordedFailureCauseV1;
type FailureCode = NativePhysicsTimedPlanRecordedFailureCodeV1;
type LowerStage = NativePhysicsTimedPlanRecordedLowerStageV1;
type End = NativePhysicsTimedPlanRecordedEndV1;
type Outcome = NativePhysicsTimedPlanRecordedOutcomeV1;
type Event<'a> = NativePhysicsTimedPlanRecordedEventV1<'a>;
type Frame = NativePhysicsTimedPlanRecordedFrameDecoderV1;
type Decoder = NativePhysicsTimedPlanRecordedDecoderV1;
type Opt = NativePhysicsTimedPlanRecordedOptionsV1;
type Code = NativePhysicsTimedPlanRecordedErrorCodeV1;
type Stop = NativePhysicsTimedPlanRecordedConsumerStopV1;
#[derive(Clone, Copy)]
#[allow(clippy::large_enum_variant)]
enum Ref {
    Header(Header),
    State(State, &'static str, &'static str),
    Point(State, &'static [u64]),
    Failure(Failure),
    End(End),
}
include!("../validation/native-timed-plan-recorded-v/reference.rs");
#[derive(Clone, Copy)]
struct Case {
    raw: &'static [u8],
    reference: &'static [Ref],
}
const CASES: [Case; 7] = [
    Case {
        raw: include_bytes!("../validation/native-timed-plan-recorded-v/fixtures/full.ndjson"),
        reference: FULL,
    },
    Case {
        raw: include_bytes!("../validation/native-timed-plan-recorded-v/fixtures/range.ndjson"),
        reference: RANGE,
    },
    Case {
        raw: include_bytes!("../validation/native-timed-plan-recorded-v/fixtures/initial.ndjson"),
        reference: INITIAL,
    },
    Case {
        raw: include_bytes!("../validation/native-timed-plan-recorded-v/fixtures/failure.ndjson"),
        reference: FAILURE,
    },
    Case {
        raw: include_bytes!(
            "../validation/native-timed-plan-recorded-v/fixtures/variable_bdf2.ndjson"
        ),
        reference: VARIABLE_BDF2,
    },
    Case {
        raw: include_bytes!("../validation/native-timed-plan-recorded-v/fixtures/exterior.ndjson"),
        reference: EXTERIOR,
    },
    Case {
        raw: include_bytes!(
            "../validation/native-timed-plan-recorded-v/fixtures/connected_scale_range.ndjson"
        ),
        reference: CONNECTED_SCALE_RANGE,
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
            }
            (Ref::Point(a, v), Event::Point(p)) => {
                assert_eq!(p.state, a);
                assert_eq!((p.index, p.unit), (self.index, unit));
                assert_eq!(p.value_bits, v[(self.index - h.observe_start) as usize]);
                let expect = if h.nodes == 100000 {
                    1. + (self.index % 2) as f64
                } else if h.nodes == 1 {
                    [1., -1., 0.][self.index as usize]
                } else {
                    let s = if end(self.case).time_bits == 3.5_f64.to_bits() {
                        [1., 2., 3., 4., 3., 4., 4.5, 4.5][a.ordinal as usize]
                    } else {
                        [1., 2., 3., 4., 3., 4., 5., 5.][a.ordinal as usize]
                    };
                    [s + 1., s, s + 1., s, 0., 0.][self.index as usize]
                };
                let actual = f64::from_bits(p.value_bits);
                assert!(
                    actual.is_finite()
                        && (actual - expect).abs() <= 64. * f64::EPSILON * expect.abs().max(1.)
                );
                self.points += 1;
            }
            (Ref::Failure(a), Event::Failure(b)) => assert_eq!(a, b),
            (Ref::End(a), Event::End(b)) => assert_eq!(a, b),
            _ => panic!("recorded callback mismatch {}", self.cursor),
        }
        self.cursor += 1;
    }
    fn done(&self) {
        assert_eq!(self.cursor, self.case.reference.len());
        assert_eq!(self.points, end(self.case).emitted_prefix);
    }
}
impl NativePhysicsTimedPlanRecordedConsumerV1 for Verify {
    fn consume(&mut self, e: Event<'_>) -> Result<(), Stop> {
        self.check(e);
        Ok(())
    }
}
fn direct(c: Case, index: u64) {
    let mut d = Frame::new(index);
    let mut v = Verify::new(c, index);
    for raw in c.raw.split_inclusive(|x| *x == b'\n') {
        let before = d.progress();
        let ev = d.consume_frame(raw).unwrap();
        let after = d.progress();
        assert_eq!(after.frame_bytes, before.frame_bytes + raw.len() as u64);
        assert_eq!(after.frames, before.frames + 1);
        match ev {
            Some(e) => {
                match e {
                    Event::Point(p) => {
                        assert_eq!(after.complete_prefix, before.complete_prefix + 1);
                        assert_eq!(
                            after.complete_event_prefix,
                            before.complete_event_prefix
                                + u64::from(p.state.method == Method::Event)
                        );
                        assert_eq!(after.last_committed_time_bits, Some(p.state.time_bits));
                        assert!(before.active_ordinal.is_some() && after.active_ordinal.is_none());
                    }
                    Event::StateBegin { state, .. } => {
                        assert_eq!(
                            after.reported_accepted_prefix,
                            before.reported_accepted_prefix + 1
                        );
                        assert_eq!(
                            after.reported_event_prefix,
                            before.reported_event_prefix + u64::from(state.method == Method::Event)
                        );
                        assert_eq!(after.complete_prefix, before.complete_prefix);
                        assert_eq!(after.active_ordinal, Some(state.ordinal));
                        assert_eq!(
                            after.last_committed_time_bits,
                            before.last_committed_time_bits
                        );
                    }
                    _ => assert_eq!(after.complete_prefix, before.complete_prefix),
                }
                v.check(e);
            }
            None => {
                assert_eq!(after.complete_prefix, before.complete_prefix);
                assert!(after.observations_in_active > before.observations_in_active);
            }
        }
    }
    v.done();
    let e = d.finish().unwrap();
    assert_eq!(e, end(c));
    assert_eq!(d.end(), Some(e));
    assert_eq!(
        d.failure(),
        c.reference.iter().find_map(|r| match r {
            Ref::Failure(f) => Some(*f),
            _ => None,
        })
    );
    let p = d.progress();
    assert!(p.ended);
    assert_eq!(p.frame_bytes, c.raw.len() as u64);
    assert_eq!(
        (
            p.reported_accepted_prefix,
            p.reported_event_prefix,
            p.complete_prefix,
            p.complete_event_prefix
        ),
        (
            e.accepted_prefix,
            e.committed_event_prefix,
            e.emitted_prefix,
            e.emitted_event_prefix
        )
    );
    assert_eq!(p.last_committed_time_bits, Some(e.time_bits));
    assert_eq!(p.failure_seen, e.failure_emitted);
    assert!(p.active_ordinal.is_none());
}
#[test]
fn actual_parent_all_coordinates_direct() {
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
    let mut at = 0;
    for len in chunks {
        let e = (at + len).min(c.raw.len());
        d.feed(&c.raw[at..e], &mut v, &NO).unwrap();
        at = e;
        if at == c.raw.len() {
            break;
        }
    }
    if at < c.raw.len() {
        d.feed(&c.raw[at..], &mut v, &NO).unwrap();
    }
    let e = d.finish(&NO).unwrap();
    assert_eq!(e, end(c));
    assert_eq!(d.finish(&NO).unwrap(), e);
    d.feed(b"", &mut v, &NO).unwrap();
    assert_eq!(d.end(), Some(e));
    assert!(d.first_error().is_none());
    let p = d.progress();
    assert!(p.finished);
    assert_eq!(
        (
            p.received_bytes,
            p.buffered_bytes,
            p.delivered_events,
            p.delivered_points
        ),
        (
            c.raw.len() as u64,
            0,
            c.reference.len() as u64,
            e.emitted_prefix
        )
    );
    assert_eq!(p.decoded.complete_prefix, e.emitted_prefix);
    v.done();
}
#[test]
fn actual_bytewise_every_frame_and_awkward_partitions() {
    for c in CASES {
        let i = header(c).observe_start;
        incremental(c, i, std::iter::repeat_n(1, c.raw.len()));
        let mut at = 0;
        for f in c.raw.split_inclusive(|b| *b == b'\n') {
            at += f.len();
            incremental(c, i, [at, c.raw.len() - at]);
        }
        let mut seed = 0x9182_u64;
        incremental(
            c,
            i,
            (0..c.raw.len()).map(|_| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                ((seed >> 32) % 257 + 1) as usize
            }),
        );
    }
    let c = CASES[2];
    for i in 0..=c.raw.len() {
        incremental(c, header(c).observe_start, [i, c.raw.len() - i]);
    }
}
#[inline(never)]
fn reject(c: Case, needle: &str, replacement: &str, code: Code) {
    let mut d = Frame::new(header(c).observe_start);
    let mut seen = false;
    for raw in c.raw.split_inclusive(|b| *b == b'\n') {
        let line = std::str::from_utf8(raw).unwrap();
        if !seen && line.contains(needle) {
            let bad = line.replacen(needle, replacement, 1);
            let p = d.progress();
            let h = d.header();
            let e = d.end();
            let f = d.failure();
            let err = d.consume_frame(bad.as_bytes()).unwrap_err();
            assert_eq!(err.code, code, "{needle} -> {replacement}");
            assert_eq!(err.offset, p.frame_bytes);
            assert_eq!(d.progress(), p);
            assert_eq!(d.header(), h);
            assert_eq!(d.end(), e);
            assert_eq!(d.failure(), f);
            seen = true;
        }
        d.consume_frame(raw).unwrap();
    }
    assert!(seen, "missing mutation target {needle}");
    assert_eq!(d.finish().unwrap(), end(c));
}
#[test]
fn strict_actual_header_grammar_and_owner_mutations() {
    let c = CASES[0];
    for schema in 1..=5 {
        reject(
            c,
            "\"schema\":6",
            &format!("\"schema\":{schema}"),
            Code::Protocol,
        );
    }
    for (a, b, code) in [
        ("\"nodes\":4", "\"nodes\":04", Code::FrameSyntax),
        (
            "\"nodes\":4",
            "\"nodes\":18446744073709551616",
            Code::FrameSyntax,
        ),
        ("\"nodes\":4", "\"nodes\":4,\"nodes\":4", Code::FrameSyntax),
        ("\"nodes\":4", "\"unrecognized\":4", Code::FrameSyntax),
        (
            "\"nodes\":4,\"devices\":12",
            "\"devices\":12,\"nodes\":4",
            Code::FrameSyntax,
        ),
        (
            "\"source_owner_ids\":[[0,1]",
            "\"source_owner_ids\":[[4294967296,1]",
            Code::FrameSyntax,
        ),
        (
            "\"source_owner_ids\":[[0,1]",
            "\"source_owner_ids\":[[0,0]",
            Code::Protocol,
        ),
        (
            "\"initial_drive_owner_ids\":[[8,1]",
            "\"initial_drive_owner_ids\":[[0,2]",
            Code::Protocol,
        ),
        ("\"event_rows\":3", "\"event_rows\":4", Code::Protocol),
        (
            "\"initial_program_index\":1",
            "\"initial_program_index\":4",
            Code::Protocol,
        ),
        ("\"observe_count\":6", "\"observe_count\":0", Code::Protocol),
    ] {
        reject(c, a, b, code);
    }
    let mut d = Frame::new(6);
    let raw = c.raw.split_inclusive(|b| *b == b'\n').next().unwrap();
    assert_eq!(d.consume_frame(raw).unwrap_err().code, Code::Selection);
    assert_eq!(d.progress().frames, 0);
}
#[test]
fn strict_actual_state_order_timing_and_unselected_values() {
    let c = CASES[0];
    for (a, b, code) in [
        ("\"role\":\"event\"", "\"role\":\"be\"", Code::Protocol),
        ("\"committed\":true", "\"committed\":false", Code::Protocol),
        ("\"lineage\":2", "\"lineage\":1", Code::Protocol),
        ("\"predecessor\":1", "\"predecessor\":2", Code::Protocol),
        ("\"older_lineage\":5", "\"older_lineage\":4", Code::Protocol),
        (
            "\"h_bits\":\"3ff0000000000000\"",
            "\"h_bits\":\"3fe0000000000000\"",
            Code::Protocol,
        ),
        (
            "\"time\":0.00000000000000000e0",
            "\"time\":-0.00000000000000000e0",
            Code::Value,
        ),
        (
            "\"x_owner_id\":[19,1]",
            "\"x_owner_id\":[8,2]",
            Code::Protocol,
        ),
        (
            "\"program_schema\":2",
            "\"program_schema\":1",
            Code::Protocol,
        ),
        (
            "\"drive_owner_ids\":[[5,1],[6,1],[7,1]]",
            "\"drive_owner_ids\":[[8,1],[6,1],[7,1]]",
            Code::Protocol,
        ),
        ("\"row_index\":0", "\"row_index\":1", Code::Protocol),
        (
            "\"prepaid\":128,\"authorized\":128,\"unused\":0,\"actions\":2",
            "\"prepaid\":128,\"authorized\":64,\"unused\":64,\"actions\":1",
            Code::Protocol,
        ),
        (
            "\"physical_authorized\":3373",
            "\"physical_authorized\":340282366920938463463374607431768211456",
            Code::FrameSyntax,
        ),
        (
            "\"index\":1,\"unit\":\"V\"",
            "\"index\":1,\"unit\":\"A\"",
            Code::Protocol,
        ),
        (
            "\"index\":1,\"unit\":\"V\",\"bits\":\"3ff0000000000000\"",
            "\"index\":1,\"unit\":\"V\",\"bits\":\"4000000000000000\"",
            Code::Value,
        ),
        ("\"first_index\":0", "\"first_index\":1", Code::Protocol),
        (
            "\"count\":6,\"values\"",
            "\"count\":5,\"values\"",
            Code::Protocol,
        ),
        (
            "\"index\":4,\"unit\":\"A\",\"bits\":\"0000000000000000\"",
            "\"index\":4,\"unit\":\"A\",\"bits\":\"8000000000000000\"",
            Code::Value,
        ),
    ] {
        reject(c, a, b, code);
    }
}
#[test]
fn strict_actual_failure_and_footer_mutations() {
    let c = CASES[3];
    for (a, b) in [
        ("\"class\":\"event\"", "\"class\":\"auth\""),
        ("\"cause\":\"acceptance\"", "\"cause\":\"missing_history\""),
        ("\"attempted_ordinal\":2", "\"attempted_ordinal\":3"),
        ("\"current_step_index\":1", "\"current_step_index\":0"),
        ("\"code\":null", "\"code\":\"SameProgram\""),
        ("\"failure_emitted\":true", "\"failure_emitted\":false"),
        ("\"accepted_prefix\":2", "\"accepted_prefix\":3"),
        (
            "\"response_before_end\":4876",
            "\"response_before_end\":4877",
        ),
    ] {
        reject(c, a, b, Code::Protocol);
    }
    let c = CASES[0];
    for (a, b) in [
        ("\"outcome\":\"complete\"", "\"outcome\":\"error\""),
        ("\"attempted_pulls\":8", "\"attempted_pulls\":7"),
        (
            "\"committed_event_prefix\":3",
            "\"committed_event_prefix\":2",
        ),
        ("\"verified_external\":false", "\"verified_external\":true"),
        ("\"lte\":false", "\"lte\":true"),
        ("\"work_spent\":418729", "\"work_spent\":0"),
    ] {
        reject(c, a, b, Code::Protocol);
    }
}
#[derive(Default)]
struct Count {
    events: u64,
    points: u64,
}
impl NativePhysicsTimedPlanRecordedConsumerV1 for Count {
    fn consume(&mut self, e: Event<'_>) -> Result<(), Stop> {
        self.events += 1;
        if matches!(e, Event::Point(_)) {
            self.points += 1;
        }
        Ok(())
    }
}
#[test]
fn genuine_partial_no_selected_point_and_sticky_error() {
    let c = CASES[0];
    let mut f = c.raw.split_inclusive(|b| *b == b'\n');
    let a = f.next().unwrap();
    let b = f.next().unwrap();
    let obs = f.next().unwrap();
    let end_frame = f.next().unwrap();
    let mut d = Frame::new(0);
    d.consume_frame(a).unwrap();
    d.consume_frame(b).unwrap();
    assert_eq!(d.progress().reported_accepted_prefix, 1);
    assert_eq!(d.progress().complete_prefix, 0);
    assert_eq!(d.consume_frame(end_frame).unwrap_err().code, Code::Protocol);
    assert!(d.consume_frame(obs).unwrap().is_none());
    assert_eq!(d.progress().complete_prefix, 0);
    assert_eq!(d.finish().unwrap_err().code, Code::Incomplete);
    assert!(matches!(
        d.consume_frame(end_frame).unwrap(),
        Some(Event::Point(_))
    ));
    let mut d = Decoder::new(Opt {
        index: 0,
        input_bytes: c.raw.len() as u64,
    })
    .unwrap();
    let mut count = Count::default();
    d.feed(&c.raw[..a.len() + b.len() + obs.len()], &mut count, &NO)
        .unwrap();
    assert_eq!(count.points, 0);
    let e = d.finish(&NO).unwrap_err();
    assert_eq!(e.code, Code::Incomplete);
    assert_eq!(d.first_error(), Some(e));
    assert_eq!(d.feed(end_frame, &mut count, &NO).unwrap_err(), e);
    assert_eq!(count.points, 0);
    let mut d = Decoder::new(Opt {
        index: 0,
        input_bytes: c.raw.len() as u64 + 1,
    })
    .unwrap();
    let mut count = Count::default();
    let mut data = c.raw.to_vec();
    data.push(b'x');
    let e = d.feed(&data, &mut count, &NO).unwrap_err();
    assert_eq!(e.code, Code::Protocol);
    assert_eq!(e.offset, c.raw.len() as u64);
    assert_eq!(count.points, 8);
    assert_eq!(d.first_error(), Some(e));
    let p = d.progress();
    assert_eq!(d.finish(&NO).unwrap_err(), e);
    assert_eq!(d.feed(b"", &mut count, &NO).unwrap_err(), e);
    assert_eq!(d.progress(), p);
}
struct Canceller<'a> {
    flag: &'a AtomicBool,
    stop: bool,
}
impl NativePhysicsTimedPlanRecordedConsumerV1 for Canceller<'_> {
    fn consume(&mut self, e: Event<'_>) -> Result<(), Stop> {
        if matches!(e, Event::Point(_)) {
            self.flag.store(true, Ordering::SeqCst);
            if self.stop {
                return Err(NativePhysicsTimedPlanRecordedConsumerStopV1);
            }
        }
        Ok(())
    }
}
#[test]
fn actual_callback_cancel_and_stop_counts() {
    let c = CASES[0];
    let offset: usize = c
        .raw
        .split_inclusive(|b| *b == b'\n')
        .take(3)
        .map(<[u8]>::len)
        .sum();
    let next = offset + c.raw[offset..].iter().position(|b| *b == b'\n').unwrap() + 1;
    for stop in [false, true] {
        let cancel = AtomicBool::new(false);
        let mut d = Decoder::new(Opt {
            index: 0,
            input_bytes: c.raw.len() as u64,
        })
        .unwrap();
        let mut consume = Canceller {
            flag: &cancel,
            stop,
        };
        let e = d.feed(c.raw, &mut consume, &cancel).unwrap_err();
        assert_eq!(
            e.code,
            if stop {
                Code::Consumer
            } else {
                Code::Cancelled
            }
        );
        assert_eq!(e.offset, if stop { offset as u64 } else { next as u64 });
        let p = d.progress();
        assert_eq!(p.decoded.complete_prefix, 1);
        assert_eq!(p.decoded.frame_bytes, next as u64);
        assert_eq!(p.delivered_points, u64::from(!stop));
        assert_eq!(p.delivered_events, 2 + u64::from(!stop));
        assert_eq!(d.first_error(), Some(e));
        assert_eq!(d.finish(&NO).unwrap_err(), e);
    }
}
#[test]
fn actual_whole_chunk_cap_and_frame_extent() {
    let c = CASES[0];
    let mut d = Decoder::new(Opt {
        index: 0,
        input_bytes: c.raw.len() as u64 - 1,
    })
    .unwrap();
    let mut count = Count::default();
    let e = d.feed(c.raw, &mut count, &NO).unwrap_err();
    assert_eq!(e.code, Code::InputLimit);
    assert_eq!(d.progress().received_bytes, 0);
    assert_eq!(d.progress().decoded.frames, 0);
    assert_eq!(count.events, 0);
    let mut frame = Frame::new(0);
    let first = c.raw.split_inclusive(|b| *b == b'\n').next().unwrap();
    assert_eq!(
        frame.consume_frame(b"\n").unwrap_err().code,
        Code::FrameExtent
    );
    let mut over = vec![b'x'; 4097];
    *over.last_mut().unwrap() = b'\n';
    assert_eq!(
        frame.consume_frame(&over).unwrap_err().code,
        Code::FrameExtent
    );
    let mut cr = first.to_vec();
    cr.insert(cr.len() - 1, b'\r');
    assert!(frame.consume_frame(&cr).is_err());
    assert_eq!(frame.progress().frames, 0);
    frame.consume_frame(first).unwrap();
}
struct Scale {
    index: u64,
    headers: u64,
    states: u64,
    points: u64,
    ends: u64,
    begins: [Option<State>; 4],
}
impl NativePhysicsTimedPlanRecordedConsumerV1 for Scale {
    fn consume(&mut self, event: Event<'_>) -> Result<(), Stop> {
        match event {
            Event::Header(h) => {
                assert_eq!(
                    (
                        h.nodes,
                        h.devices,
                        h.unknowns,
                        h.schedule_count,
                        h.event_rows,
                        h.index
                    ),
                    (100000, 300000, 100000, 4, 1, self.index)
                );
                assert_eq!(h.unit, Unit::Volt);
                assert_eq!((h.observe_start, h.observe_count), (0, 100000));
                self.headers += 1;
            }
            Event::StateBegin {
                state,
                nonlinear_json,
                physical_json,
            } => {
                let k = self.states as usize;
                assert_eq!(state.ordinal, k as u64);
                assert_eq!(state.time_bits, [0_f64, 1., 1., 2.][k].to_bits());
                assert_eq!(
                    state.method,
                    [
                        Method::Initial,
                        Method::BackwardEuler,
                        Method::Event,
                        Method::BackwardEuler
                    ][k]
                );
                assert_eq!(self.points, self.states);
                assert!(nonlinear_json.starts_with('{'));
                assert!(physical_json.contains(if k < 2 {
                    "3.00000000000000000e5"
                } else {
                    "1.75000000000000000e5"
                }));
                self.begins[k] = Some(state);
                self.states += 1;
            }
            Event::Point(p) => {
                assert_eq!(p.state, self.begins[self.points as usize].unwrap());
                assert_eq!((p.index, p.unit), (self.index, Unit::Volt));
                assert_eq!(
                    p.value_bits,
                    if self.index.is_multiple_of(2) {
                        1_f64.to_bits()
                    } else {
                        2_f64.to_bits()
                    }
                );
                self.points += 1;
            }
            Event::Failure(_) => panic!("actual connected producer succeeded before freeze"),
            Event::End(e) => {
                assert_eq!(
                    (
                        e.accepted_prefix,
                        e.emitted_prefix,
                        e.committed_event_prefix,
                        e.emitted_event_prefix,
                        e.attempted_pulls
                    ),
                    (4, 4, 1, 1, 4)
                );
                assert_eq!(e.outcome, Outcome::Complete);
                self.ends += 1;
            }
        }
        Ok(())
    }
}
#[test]
#[ignore = "requires actual published-parent 100k connected full wire, supplied by gate"]
fn actual_large_full_wire_stream_all_chunks() {
    use std::io::Read;
    let path = std::env::var_os("NUMVERIS_SCHEMA6_SCALE_FULL")
        .expect("actual producer file path, not synthesized raw records");
    let size = std::fs::metadata(&path).unwrap().len();
    for index in [0, 50001, 99999] {
        let mut f = std::fs::File::open(&path).unwrap();
        let mut d = Decoder::new(Opt {
            index,
            input_bytes: size,
        })
        .unwrap();
        let mut v = Scale {
            index,
            headers: 0,
            states: 0,
            points: 0,
            ends: 0,
            begins: [None; 4],
        };
        let mut buf = [0u8; 4093];
        loop {
            let n = f.read(&mut buf).unwrap();
            if n == 0 {
                break;
            }
            d.feed(&buf[..n], &mut v, &NO).unwrap();
        }
        let e = d.finish(&NO).unwrap();
        assert_eq!(e.outcome, Outcome::Complete);
        assert_eq!((v.headers, v.states, v.points, v.ends), (1, 4, 4, 1));
        let p = d.progress();
        assert_eq!(
            (p.decoded.frames, p.received_bytes, p.delivered_points),
            (12510, size, 4)
        );
        assert_eq!(p.decoded.frame_bytes, size);
    }
}
#[test]
fn actual_variable_bdf2_and_exterior_nested_receipts_mutated() {
    let c = CASES[4];
    reject(
        c,
        "\"kind\":\"bdf2-variable\"",
        "\"kind\":\"bdf2-fixed\"",
        Code::Protocol,
    );
    reject(
        c,
        "\"older_lineage\":5",
        "\"older_lineage\":4",
        Code::Protocol,
    );
    let c = CASES[5];
    reject(
        c,
        "\"code\":\"OutOfRange\"",
        "\"code\":\"SameProgram\"",
        Code::Protocol,
    );
    reject(
        c,
        "\"attempted_ordinal\":2",
        "\"attempted_ordinal\":1",
        Code::Protocol,
    );
}
#[test]
fn actual_multichunk_range_selected_first_chunk_not_published_early() {
    let c = CASES[6];
    let h = header(c);
    assert_eq!((h.observe_start, h.observe_count), (99967, 33));
    let mut frames = c.raw.split_inclusive(|b| *b == b'\n');
    let mut d = Frame::new(h.observe_start);
    d.consume_frame(frames.next().unwrap()).unwrap();
    d.consume_frame(frames.next().unwrap()).unwrap();
    assert!(d.consume_frame(frames.next().unwrap()).unwrap().is_none());
    assert_eq!(d.progress().observations_in_active, 32);
    assert_eq!(d.progress().complete_prefix, 0);
    let last = frames.next().unwrap();
    let raw = std::str::from_utf8(last).unwrap();
    let wrong = raw.replace(
        "\"bits\":\"4000000000000000\"",
        "\"bits\":\"3ff0000000000000\"",
    );
    assert_ne!(wrong, raw);
    let p = d.progress();
    assert_eq!(
        d.consume_frame(wrong.as_bytes()).unwrap_err().code,
        Code::Value
    );
    assert_eq!(d.progress(), p);
    assert!(d.consume_frame(last).unwrap().is_none());
    assert_eq!(d.progress().observations_in_active, 33);
    assert_eq!(d.progress().complete_prefix, 0);
    let Some(Event::Point(q)) = d.consume_frame(frames.next().unwrap()).unwrap() else {
        panic!("actual completed state only")
    };
    assert_eq!((q.index, q.value_bits), (99967, 2_f64.to_bits()));
    assert_eq!(d.progress().complete_prefix, 1);
    for f in frames {
        d.consume_frame(f).unwrap();
    }
    assert_eq!(d.finish().unwrap(), end(c));
}
// Post-code independent strict failure mutation supplement; no synthetic success.
#[test]
fn strict_sample_stage_uses_actual_producer_error_family() {
    reject(
        CASES[5],
        "\"lower_stage\":\"lookup\"",
        "\"lower_stage\":\"solve\"",
        Code::Protocol,
    );
    reject(
        CASES[3],
        "\"cause\":\"acceptance\"",
        "\"cause\":\"sample\"",
        Code::Protocol,
    );
    reject(
        CASES[3],
        "\"lower_stage\":\"solve\"",
        "\"lower_stage\":\"sample\"",
        Code::Protocol,
    );
    // A nonnested sample error at the outer Sample stage has no drive code.
    reject(
        CASES[5],
        "\"lower_stage\":\"lookup\"",
        "\"lower_stage\":\"sample\"",
        Code::Protocol,
    );
}

#[inline(never)]
fn reject_failure_with_actual_prior(complete: u64, mutation: &str) {
    let c = CASES[0];
    let mut d = Frame::new(0);
    let mut frames = c.raw.split_inclusive(|b| *b == b'\n');
    while d.progress().complete_prefix < complete {
        d.consume_frame(frames.next().unwrap()).unwrap();
    }
    let p = d.progress();
    let h = d.header();
    assert_eq!(p.complete_prefix, complete);
    assert_eq!(p.active_ordinal, None);
    let err = d.consume_frame(mutation.as_bytes()).unwrap_err();
    assert_eq!(err.code, Code::Protocol);
    assert_eq!(err.offset, p.frame_bytes);
    assert_eq!(d.progress(), p);
    assert_eq!(d.header(), h);
    assert_eq!(d.failure(), None);
    assert_eq!(d.end(), None);
    for raw in frames {
        d.consume_frame(raw).unwrap();
    }
    assert_eq!(d.finish().unwrap(), end(c));
}

#[test]
fn strict_successful_failure_selection_requires_actual_prior_phase() {
    // Exact genuine full stream prefix ends at Initial (1) or Event (3).
    // Mutation only: actual failure form and paid schedule shape from exterior or
    // incompatible stream, with next ordinal and row evidence adjusted from
    // the genuine full stream. No mutation purports to be a solver output.
    reject_failure_with_actual_prior(
        1,
        concat!(
            r#"{"schema":6,"kind":"failure","attempted_ordinal":1,"current_step_index":0,"class":"advance","cause":"sample","code":"OutOfRange","lower_stage":"lookup","schedule_selection":{"ordinal":1,"target_time_bits":"4000000000000000","method_tag":2,"work":{"prepaid":16,"authorized":16,"unused":0,"actions":1,"refills":1,"barriers":1}},"roster_selection":null,"lookup_active_work":null,"schedule_error":null}"#,
            "\n"
        ),
    );
    reject_failure_with_actual_prior(
        1,
        concat!(
            r#"{"schema":6,"kind":"failure","attempted_ordinal":1,"current_step_index":0,"class":"event","cause":"acceptance","code":null,"lower_stage":"solve","schedule_selection":{"ordinal":1,"target_time_bits":"0000000000000000","method_tag":3,"work":{"prepaid":16,"authorized":16,"unused":0,"actions":1,"refills":1,"barriers":1}},"roster_selection":{"row_index":0,"schedule_ordinal":1,"right_drive_owner_ids":[[5,1],[6,1],[7,1]],"work":{"prepaid":128,"authorized":128,"unused":0,"actions":2,"refills":1,"barriers":1}},"lookup_active_work":null,"schedule_error":null}"#,
            "\n"
        ),
    );
    reject_failure_with_actual_prior(
        3,
        concat!(
            r#"{"schema":6,"kind":"failure","attempted_ordinal":3,"current_step_index":2,"class":"advance","cause":"sample","code":"OutOfRange","lower_stage":"lookup","schedule_selection":{"ordinal":3,"target_time_bits":"4000000000000000","method_tag":2,"work":{"prepaid":16,"authorized":16,"unused":0,"actions":1,"refills":1,"barriers":1}},"roster_selection":null,"lookup_active_work":null,"schedule_error":null}"#,
            "\n"
        ),
    );
    reject_failure_with_actual_prior(
        3,
        concat!(
            r#"{"schema":6,"kind":"failure","attempted_ordinal":3,"current_step_index":2,"class":"event","cause":"acceptance","code":null,"lower_stage":"solve","schedule_selection":{"ordinal":3,"target_time_bits":"3ff0000000000000","method_tag":3,"work":{"prepaid":16,"authorized":16,"unused":0,"actions":1,"refills":1,"barriers":1}},"roster_selection":{"row_index":1,"schedule_ordinal":3,"right_drive_owner_ids":[[8,1],[9,1],[10,1]],"work":{"prepaid":128,"authorized":64,"unused":64,"actions":1,"refills":1,"barriers":1}},"lookup_active_work":null,"schedule_error":null}"#,
            "\n"
        ),
    );
}
