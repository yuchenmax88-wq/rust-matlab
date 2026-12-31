//! Independent exact pre-code recorded schema5 resource/transaction proof.
//! Fixture bytes are actual published N4d3b producer outputs; negative cases
//! explicitly mutate caller data and do not claim producer-generated errors.
use ruat::native_physics_series::*;
use std::sync::atomic::{AtomicBool, Ordering};
type D = NativePhysicsEventPlanRecordedDecoderV1;
type FD = NativePhysicsEventPlanRecordedFrameDecoderV1;
type Options = NativePhysicsEventPlanRecordedOptionsV1;
type Error = NativePhysicsEventPlanRecordedErrorV1;
type Code = NativePhysicsEventPlanRecordedErrorCodeV1;
type Event<'a> = NativePhysicsEventPlanRecordedEventV1<'a>;
type Stop = NativePhysicsEventPlanRecordedConsumerStopV1;
type Progress = NativePhysicsEventPlanRecordedProgressV1;
const TWO: &[u8] =
    include_bytes!("../validation/native-event-plan-recorded-r/fixtures/two_events.ndjson");
const EMPTY: &[u8] =
    include_bytes!("../validation/native-event-plan-recorded-r/fixtures/empty.ndjson");
const MULTI: &[u8] =
    include_bytes!("../validation/native-event-plan-recorded-r/fixtures/multichunk.ndjson");
const MULTI_RANGE: &[u8] =
    include_bytes!("../validation/native-event-plan-recorded-r/fixtures/multichunk_range.ndjson");
const PENDING: &[u8] =
    include_bytes!("../validation/native-event-plan-recorded-r/fixtures/pending.ndjson");
const STOPPED: &[u8] =
    include_bytes!("../validation/native-event-plan-recorded-r/fixtures/early_finished.ndjson");
const INCOMPATIBLE: &[u8] =
    include_bytes!("../validation/native-event-plan-recorded-r/fixtures/incompatible.ndjson");
const RANGE: &[u8] =
    include_bytes!("../validation/native-event-plan-recorded-r/fixtures/two_events_range.ndjson");
static NO: AtomicBool = AtomicBool::new(false);
fn lines(x: &[u8]) -> Vec<&[u8]> {
    x.split_inclusive(|b| *b == b'\n').collect()
}
fn err(code: Code, offset: u64) -> Error {
    Error { code, offset }
}
fn dec(index: u64, cap: u64) -> D {
    D::new(Options {
        index,
        input_bytes: cap,
    })
    .expect("valid options")
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Mark {
    kind: u8,
    ordinal: u64,
    bits: u64,
}
fn mark(e: Event<'_>) -> Mark {
    match e {
        Event::Header(h) => Mark {
            kind: 0,
            ordinal: h.index,
            bits: h.initial_time_bits,
        },
        Event::Action(a) => Mark {
            kind: 1,
            ordinal: a.action,
            bits: a.event_lineage.unwrap_or(0),
        },
        Event::StateBegin {
            state,
            nonlinear_json,
            physical_json,
        } => {
            assert!(nonlinear_json.starts_with('{') && nonlinear_json.ends_with('}'));
            assert!(physical_json.starts_with('{') && physical_json.ends_with('}'));
            Mark {
                kind: 2,
                ordinal: state.ordinal,
                bits: state.time_bits,
            }
        }
        Event::Point(p) => Mark {
            kind: 3,
            ordinal: p.state.ordinal,
            bits: p.value_bits,
        },
        Event::End(e) => Mark {
            kind: 4,
            ordinal: e.emitted_prefix,
            bits: e.time_bits,
        },
    }
}
#[derive(Default)]
struct Collector<'a> {
    events: Vec<Mark>,
    stop: Option<usize>,
    cancel_after: Option<usize>,
    flag: Option<&'a AtomicBool>,
}
impl NativePhysicsEventPlanRecordedConsumerV1 for Collector<'_> {
    fn consume(&mut self, e: Event<'_>) -> Result<(), Stop> {
        let i = self.events.len();
        self.events.push(mark(e));
        if self.cancel_after == Some(i) {
            self.flag.unwrap().store(true, Ordering::SeqCst);
        }
        if self.stop == Some(i) {
            Err(NativePhysicsEventPlanRecordedConsumerStopV1)
        } else {
            Ok(())
        }
    }
}
fn mutate(line: &[u8], from: &str, to: &str) -> Vec<u8> {
    let s = std::str::from_utf8(line).unwrap();
    assert!(s.contains(from));
    s.replacen(from, to, 1).into_bytes()
}
#[test]
fn n4d3c_r_fixed_inline_and_actual_metadata_role_bounds() {
    use std::mem::size_of;
    assert_eq!(NATIVE_PHYSICS_EVENT_PLAN_RECORDED_FRAME_BYTES_V1, 4096);
    assert_eq!(
        NATIVE_PHYSICS_EVENT_PLAN_RECORDED_FRAME_DECODER_INLINE_BYTES_V1,
        size_of::<FD>()
    );
    assert_eq!(
        NATIVE_PHYSICS_EVENT_PLAN_RECORDED_DECODER_INLINE_BYTES_V1,
        size_of::<D>()
    );
    assert!(size_of::<D>() >= size_of::<FD>() + 4096);
    let roles = NATIVE_PHYSICS_EVENT_PLAN_RECORDED_METADATA_ROLES_V1;
    assert_eq!(roles.len(), 3);
    assert!(roles[0] >= 2 * size_of::<FD>() + size_of::<Event>());
    assert!(roles[1] >= size_of::<D>() + size_of::<FD>() + size_of::<Event>());
    assert!(roles[2] >= size_of::<D>() + size_of::<Event>());
    assert_eq!(
        NATIVE_PHYSICS_EVENT_PLAN_RECORDED_METADATA_BYTES_V1,
        roles.into_iter().max().unwrap() as u64
    );
    assert_eq!(
        D::new(Options {
            index: 0,
            input_bytes: 0
        })
        .err(),
        Some(err(Code::InvalidOptions, 0))
    );
}
#[test]
fn n4d3c_r_direct_frame_transaction_bad_then_exact_original() {
    let l = lines(MULTI);
    let mut d = FD::new(0);
    let p = d.progress();
    for wrong in [
        mutate(
            l[0],
            "\"kind\":\"header\"",
            "\"unexpected\":0,\"kind\":\"header\"",
        ),
        mutate(
            l[0],
            "\"kind\":\"header\"",
            "\"schema\":5,\"kind\":\"header\"",
        ),
        mutate(l[0], "\"nodes\":64", "\"nodes\":18446744073709551616"),
    ] {
        assert_eq!(
            d.consume_frame(&wrong).err(),
            Some(err(Code::FrameSyntax, 0))
        );
        assert_eq!(d.progress(), p);
        assert!(d.header().is_none() && d.end().is_none());
    }
    let wrong = mutate(l[0], "\"schema\":5", "\"schema\":4");
    assert_eq!(d.consume_frame(&wrong).err(), Some(err(Code::Protocol, 0)));
    assert_eq!(d.progress(), p);
    assert!(matches!(
        d.consume_frame(l[0]).unwrap(),
        Some(Event::Header(_))
    ));
    assert!(matches!(
        d.consume_frame(l[1]).unwrap(),
        Some(Event::StateBegin { .. })
    ));
    assert!(d.consume_frame(l[2]).unwrap().is_none());
    let b = d.progress();
    assert_eq!(
        (
            b.complete_prefix,
            b.observations_in_active,
            b.active_ordinal
        ),
        (0, 32, Some(0))
    );
    // The selected coordinate 0 already appeared in chunk1. Mutate a
    // different actual coordinate in chunk2; no Point can leak early.
    let bad = mutate(
        l[3],
        "\"bits\":\"4000000000000000\"",
        "\"bits\":\"0000000000000000\"",
    );
    assert_eq!(
        d.consume_frame(&bad).err(),
        Some(err(Code::Value, b.frame_bytes))
    );
    assert_eq!(d.progress(), b);
    assert!(d.consume_frame(l[3]).unwrap().is_none());
    assert!(d.consume_frame(l[4]).unwrap().is_none());
    let e = d.consume_frame(l[5]).unwrap().unwrap();
    assert_eq!(
        mark(e),
        Mark {
            kind: 3,
            ordinal: 0,
            bits: 2f64.to_bits()
        }
    );
    assert_eq!(d.progress().complete_prefix, 1);
    assert_eq!(d.progress().active_ordinal, None);
    for line in &l[6..] {
        d.consume_frame(line).unwrap();
    }
    assert!(d.finish().is_ok());
    let final_p = d.progress();
    assert_eq!(final_p.frame_bytes, MULTI.len() as u64);
    assert_eq!(
        d.consume_frame(l[0]).err(),
        Some(err(Code::Protocol, final_p.frame_bytes))
    );
    assert_eq!(d.progress(), final_p);
}
#[test]
fn n4d3c_r_exact_input_cap_and_sticky_one_short_front_and_tail() {
    let cap = EMPTY.len() as u64;
    let mut d = dec(0, cap);
    let mut c = Collector::default();
    d.feed(EMPTY, &mut c, &NO).unwrap();
    let end = d.finish(&NO).unwrap();
    let p = d.progress();
    assert_eq!(p.received_bytes, cap);
    assert_eq!(p.buffered_bytes, 0);
    assert!(p.finished);
    assert_eq!(p.decoded.frame_bytes, cap);
    assert_eq!(p.decoded.frames, 5);
    assert_eq!(p.decoded.complete_prefix, 1);
    assert_eq!(p.delivered_events, 4);
    assert_eq!(
        c.events.iter().map(|e| e.kind).collect::<Vec<_>>(),
        [0, 2, 3, 4]
    );
    let cancelled = AtomicBool::new(true);
    assert_eq!(d.finish(&cancelled).unwrap(), end);
    d.feed(&[], &mut c, &cancelled).unwrap();
    assert_eq!(d.progress(), p);
    let e = err(Code::Protocol, cap);
    assert_eq!(d.feed(b"x", &mut c, &cancelled), Err(e));
    assert_eq!(d.first_error(), Some(e));
    assert_eq!(d.progress(), p);
    assert_eq!(d.finish(&NO), Err(e));
    let mut d = dec(0, cap - 1);
    let mut c = Collector::default();
    let b = d.progress();
    assert_eq!(d.feed(EMPTY, &mut c, &NO), Err(err(Code::InputLimit, 0)));
    assert_eq!(d.progress(), b);
    assert!(c.events.is_empty());
    assert_eq!(d.feed(&[], &mut c, &NO), Err(err(Code::InputLimit, 0)));
    let mut d = dec(0, cap - 1);
    let mut c = Collector::default();
    d.feed(&EMPTY[..EMPTY.len() - 1], &mut c, &NO).unwrap();
    let p = d.progress();
    assert_eq!(p.received_bytes, cap - 1);
    let tail = lines(EMPTY).last().unwrap().len() as u64;
    assert_eq!(p.decoded.frame_bytes, cap - tail);
    assert_eq!(p.buffered_bytes, tail - 1);
    assert_eq!(p.decoded.complete_prefix, 1);
    assert_eq!(
        d.feed(b"\n", &mut c, &NO),
        Err(err(Code::InputLimit, cap - tail))
    );
    assert_eq!(d.progress(), p);
    assert_eq!(d.first_error(), Some(err(Code::InputLimit, cap - tail)));
}
#[test]
fn n4d3c_r_frame_4096_inclusive_and_partial_incomplete() {
    let l = lines(EMPTY);
    let h = l[0];
    let mut direct = FD::new(0);
    // Actual header padded with invalid trailing spaces, explicitly negative.
    let mut exact = h[..h.len() - 1].to_vec();
    exact.resize(4095, b' ');
    exact.push(b'\n');
    assert_eq!(exact.len(), 4096);
    assert_eq!(
        direct.consume_frame(&exact).err(),
        Some(err(Code::FrameSyntax, 0))
    );
    let mut over = exact.clone();
    over.insert(4095, b' ');
    assert_eq!(
        direct.consume_frame(&over).err(),
        Some(err(Code::FrameExtent, 0))
    );
    assert_eq!(
        direct.consume_frame(&h[..h.len() - 1]).err(),
        Some(err(Code::FrameExtent, 0))
    );
    assert_eq!(direct.progress(), Progress::default());
    assert!(direct.header().is_none());
    let mut d = dec(0, 8192);
    let mut c = Collector::default();
    d.feed(&exact[..4095], &mut c, &NO).unwrap();
    assert_eq!(d.progress().buffered_bytes, 4095);
    d.feed(b" ", &mut c, &NO).unwrap();
    let b = d.progress();
    assert_eq!(b.buffered_bytes, 4096);
    assert_eq!(b.received_bytes, 4096);
    assert_eq!(d.feed(b"\n", &mut c, &NO), Err(err(Code::FrameExtent, 0)));
    assert_eq!(d.progress().buffered_bytes, 4096);
    assert_eq!(d.progress().received_bytes, 4097);
    assert_eq!(d.progress().decoded, Progress::default());
    assert!(c.events.is_empty());
    assert_eq!(d.finish(&NO), Err(err(Code::FrameExtent, 0)));
    // A genuine valid frame missing only its newline remains incomplete,
    // never advances decoded progress or invokes a callback.
    let mut d = dec(0, cap_len(h));
    let mut c = Collector::default();
    d.feed(&h[..h.len() - 1], &mut c, &NO).unwrap();
    let b = d.progress();
    assert_eq!(d.finish(&NO), Err(err(Code::Incomplete, 0)));
    assert_eq!(d.progress(), b);
    assert!(c.events.is_empty());
}
fn cap_len(x: &[u8]) -> u64 {
    x.len() as u64
}
#[test]
fn n4d3c_r_utf8_split_invalid_at_actual_frame_offset_and_unknown_unselected() {
    let l = lines(MULTI);
    let mut d = dec(0, cap_len(MULTI) * 2);
    let mut c = Collector::default();
    d.feed(l[0], &mut c, &NO).unwrap();
    let mut invalid = l[1].to_vec();
    let i = invalid
        .windows(b"initial".len())
        .position(|w| w == b"initial")
        .unwrap();
    invalid[i] = 0xc3;
    invalid[i + 1] = b'(';
    d.feed(&invalid[..i + 1], &mut c, &NO).unwrap();
    assert_eq!(d.progress().buffered_bytes, (i + 1) as u64);
    assert_eq!(d.progress().decoded.frame_bytes, cap_len(l[0]));
    let e = err(Code::FrameSyntax, cap_len(l[0]));
    assert_eq!(d.feed(&invalid[i + 1..], &mut c, &NO), Err(e));
    assert_eq!(d.progress().decoded.frames, 1);
    assert_eq!(c.events.len(), 1);
    assert_eq!(d.first_error(), Some(e));
    assert_eq!(d.finish(&NO), Err(e));
    let mut d = dec(0, cap_len(MULTI) * 2);
    let mut c = Collector::default();
    for line in &l[..3] {
        d.feed(line, &mut c, &NO).unwrap();
    }
    let b = d.progress();
    let bad = mutate(
        l[3],
        "\"bits\":\"4000000000000000\"",
        "\"bits\":\"0000000000000000\"",
    );
    assert_eq!(
        d.feed(&bad, &mut c, &NO),
        Err(err(Code::Value, b.decoded.frame_bytes))
    );
    assert_eq!(d.progress().decoded, b.decoded);
    assert_eq!(c.events.iter().map(|m| m.kind).collect::<Vec<_>>(), [0, 2]);
    assert_eq!(
        d.feed(l[3], &mut c, &NO),
        Err(err(Code::Value, b.decoded.frame_bytes))
    );
    assert_eq!(d.progress().decoded.complete_prefix, 0);
}
#[test]
fn n4d3c_r_every_event_consumer_stop_and_cancel_exact_decoded_vs_delivered() {
    let mut direct = FD::new(0);
    let mut expected = Vec::new();
    for l in lines(TWO) {
        let start = direct.progress().frame_bytes;
        if let Some(e) = direct.consume_frame(l).unwrap() {
            expected.push((start, direct.progress(), mark(e)));
        }
    }
    assert_eq!(expected.len(), 20);
    assert!(direct.finish().is_ok());
    for (ordinal, (offset, decoded, _)) in expected.iter().enumerate() {
        for lane in 0..3 {
            // Lane0 consumer stop; lane1 successful consumer then cancels;
            // lane2 consumer stop and cancellation simultaneously (actual
            // consumer refusal takes precedence, no delivered increment).
            let flag = AtomicBool::new(false);
            let mut c = Collector {
                stop: if lane == 1 { None } else { Some(ordinal) },
                cancel_after: if lane == 0 { None } else { Some(ordinal) },
                flag: Some(&flag),
                ..Default::default()
            };
            let mut d = dec(0, cap_len(TWO));
            let code = if lane == 1 {
                Code::Cancelled
            } else {
                Code::Consumer
            };
            let exact = err(
                code,
                if lane == 1 {
                    decoded.frame_bytes
                } else {
                    *offset
                },
            );
            assert_eq!(
                d.feed(TWO, &mut c, &flag),
                Err(exact),
                "lane {lane} event {ordinal}"
            );
            let p = d.progress();
            assert_eq!(p.decoded, *decoded);
            assert_eq!(p.received_bytes, cap_len(TWO));
            assert_eq!(p.buffered_bytes, 0);
            assert_eq!(p.delivered_events, ordinal as u64 + u64::from(lane == 1));
            assert!(!p.finished);
            assert_eq!(
                c.events,
                expected[..=ordinal].iter().map(|v| v.2).collect::<Vec<_>>()
            );
            assert_eq!(d.first_error(), Some(exact));
            flag.store(false, Ordering::SeqCst);
            assert_eq!(d.feed(&[], &mut c, &flag), Err(exact));
            assert_eq!(d.feed(TWO, &mut c, &flag), Err(exact));
            assert_eq!(d.finish(&flag), Err(exact));
            assert_eq!(d.progress(), p);
            assert_eq!(c.events.len(), ordinal + 1);
        }
    }
}
#[test]
fn n4d3c_r_cancel_before_chunk_partial_finish_and_suffix_after_valid_end() {
    let flag = AtomicBool::new(true);
    let mut c = Collector::default();
    let mut d = dec(0, cap_len(EMPTY));
    let p = d.progress();
    assert_eq!(d.feed(EMPTY, &mut c, &flag), Err(err(Code::Cancelled, 0)));
    assert_eq!(d.progress(), p);
    assert!(c.events.is_empty());
    flag.store(false, Ordering::SeqCst);
    assert_eq!(d.finish(&flag), Err(err(Code::Cancelled, 0)));
    let mut d = dec(0, cap_len(EMPTY));
    let mut c = Collector::default();
    let before = d.progress();
    flag.store(true, Ordering::SeqCst);
    assert_eq!(d.feed(&[], &mut c, &flag), Err(err(Code::Cancelled, 0)));
    assert_eq!(d.progress(), before);
    flag.store(false, Ordering::SeqCst);
    let mut d = dec(0, cap_len(EMPTY));
    let mut c = Collector::default();
    let h = lines(EMPTY)[0];
    d.feed(&h[..8], &mut c, &flag).unwrap();
    let p = d.progress();
    flag.store(true, Ordering::SeqCst);
    assert_eq!(d.finish(&flag), Err(err(Code::Cancelled, 0)));
    assert_eq!(d.progress(), p);
    assert!(c.events.is_empty());
    let mut extra = EMPTY.to_vec();
    extra.extend_from_slice(b"X");
    let mut d = dec(0, cap_len(&extra));
    let mut c = Collector::default();
    let e = err(Code::Protocol, cap_len(EMPTY));
    assert_eq!(d.feed(&extra, &mut c, &NO), Err(e));
    let p = d.progress();
    assert_eq!(p.decoded.frame_bytes, cap_len(EMPTY));
    assert!(p.decoded.ended);
    assert_eq!(p.received_bytes, cap_len(&extra));
    assert_eq!(p.buffered_bytes, 0);
    assert_eq!(p.delivered_events, 4);
    assert_eq!(c.events.last().unwrap().kind, 4);
    assert!(!p.finished);
    assert_eq!(d.finish(&NO), Err(e));
    assert_eq!(d.progress(), p);
}
#[test]
fn n4d3c_r_actual_frames_all_split_bytes_and_large_range_projection() {
    use NativePhysicsEventPlanRecordedOutcomeV1 as Outcome;
    for (input, index, groups, accepted, retained, actions, outcome) in [
        (EMPTY, 0, 1, 1, 0, 0, Outcome::Complete),
        (TWO, 0, 7, 3, 4, 4, Outcome::Complete),
        (RANGE, 2, 7, 3, 4, 4, Outcome::Complete),
        (MULTI, 95, 7, 3, 4, 4, Outcome::Complete),
        (MULTI_RANGE, 64, 7, 3, 4, 4, Outcome::Complete),
        (PENDING, 0, 4, 2, 2, 2, Outcome::Error),
        (STOPPED, 0, 3, 3, 0, 1, Outcome::Stopped),
        (INCOMPATIBLE, 0, 3, 1, 2, 2, Outcome::Error),
    ] {
        let mut fd = FD::new(index);
        let mut expected = Vec::new();
        for l in lines(input) {
            if let Some(e) = fd.consume_frame(l).unwrap() {
                expected.push(mark(e));
            }
        }
        let end = fd.finish().unwrap();
        assert_eq!(end.outcome, outcome);
        assert_eq!(
            (
                end.emitted_prefix,
                end.emitted_accepted_prefix,
                end.emitted_retained_prefix,
                end.completed_actions
            ),
            (groups, accepted, retained, actions)
        );
        let mut d = dec(index, cap_len(input));
        let mut c = Collector::default();
        // Genuine caller-sized fragments, one byte per accepted feed; every
        // frame boundary and individual raw decimal/hex input split is real.
        for b in input {
            d.feed(std::slice::from_ref(b), &mut c, &NO).unwrap();
            assert!(d.progress().buffered_bytes <= 4096);
        }
        assert_eq!(d.progress().decoded, fd.progress());
        assert_eq!(c.events, expected);
        assert_eq!(d.progress().received_bytes, cap_len(input));
        assert_eq!(d.progress().buffered_bytes, 0);
        assert_eq!(d.progress().delivered_events, (2 + actions + 2 * groups));
        assert_eq!(d.finish(&NO).unwrap(), end);
        assert!(d.progress().finished);
    }
}
// Independent post-code negative supplement; append to the R public test.
// The mutation uses the actual producer's incompatible Event failure frame,
// changes only status/ordinal/selector evidence to otherwise canonical
// selection failure fields, and presents it while actual SegmentReady.
#[test]
fn n4d3c_r_selector_failure_requires_actual_endpoint_ready() {
    use NativePhysicsEventPlanRecordedStatusV1 as Status;
    let actual = lines(TWO);
    let action_at = actual
        .iter()
        .position(|line| {
            std::str::from_utf8(line)
                .unwrap()
                .contains("\"kind\":\"action\"")
        })
        .unwrap();
    let mut d = FD::new(0);
    for line in &actual[..action_at] {
        d.consume_frame(line).unwrap();
    }
    let prior = d.progress();
    assert_eq!(prior.status, Some(Status::SegmentReady));
    assert_eq!(
        (prior.complete_prefix, prior.actions, prior.next_ordinal),
        (1, 0, 0)
    );
    let fail = lines(INCOMPATIBLE)
        .into_iter()
        .find(|l| {
            std::str::from_utf8(l)
                .unwrap()
                .contains("\"failure\":\"event\"")
        })
        .unwrap();
    let bad=std::str::from_utf8(fail).unwrap()
        .replacen("\"action\":1","\"action\":0",1)
        .replacen("\"status\":\"endpoint_ready\"","\"status\":\"segment_ready\"",1)
        .replacen("\"selection\":{\"prepaid\":64,\"authorized\":64,\"unused\":0,\"actions\":1,\"refills\":1,\"barriers\":1}","\"selection\":null",1)
        .replacen("\"active_selection_work\":null","\"active_selection_work\":{\"prepaid\":0,\"authorized\":0,\"unused\":0,\"actions\":0,\"refills\":0,\"barriers\":0}",1)
        .replacen("\"failure\":\"event\"","\"failure\":\"selection\"",1);
    assert!(bad.contains("\"action\":0,\"ordinal_before\":0,\"ordinal_after\":0"));
    assert!(bad.contains("\"selection\":null,\"active_selection_work\":{\"prepaid\":0"));
    assert!(bad.contains("\"failure\":\"selection\""));
    assert_eq!(
        d.consume_frame(bad.as_bytes()).err(),
        Some(err(Code::Protocol, prior.frame_bytes))
    );
    assert_eq!(d.progress(), prior);
    assert!(matches!(
        d.consume_frame(actual[action_at]).unwrap(),
        Some(Event::Action(_))
    ));
    assert_eq!(d.progress().status, Some(Status::EndpointReady));
    assert_eq!(
        (
            d.progress().complete_prefix,
            d.progress().actions,
            d.progress().expected_groups
        ),
        (1, 1, 2)
    );
}
