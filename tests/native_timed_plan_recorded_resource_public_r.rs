//! Independent N5a3b2c actual schema6 decoder resource & transactional proof.
use ruat::native_physics_series::*;
use std::sync::atomic::{AtomicBool, Ordering};
type FD = NativePhysicsTimedPlanRecordedFrameDecoderV1;
type D = NativePhysicsTimedPlanRecordedDecoderV1;
type O = NativePhysicsTimedPlanRecordedOptionsV1;
type C = NativePhysicsTimedPlanRecordedErrorCodeV1;
type E = NativePhysicsTimedPlanRecordedErrorV1;
type Ev<'a> = NativePhysicsTimedPlanRecordedEventV1<'a>;
type Prog = NativePhysicsTimedPlanRecordedProgressV1;
type Stop = NativePhysicsTimedPlanRecordedConsumerStopV1;
type Outcome = NativePhysicsTimedPlanRecordedOutcomeV1;
static NO: AtomicBool = AtomicBool::new(false);
const FULL: &[u8] =
    include_bytes!("../validation/native-text-timed-plan-observation-v/actual/full.ndjson");
const RANGE: &[u8] =
    include_bytes!("../validation/native-text-timed-plan-observation-v/actual/range.ndjson");
const INITIAL: &[u8] =
    include_bytes!("../validation/native-text-timed-plan-observation-v/actual/initial.ndjson");
const FAILURE: &[u8] =
    include_bytes!("../validation/native-text-timed-plan-observation-v/actual/failure.ndjson");
fn lines(b: &[u8]) -> Vec<&[u8]> {
    b.split_inclusive(|x| *x == b'\n').collect()
}
fn cap(b: &[u8]) -> u64 {
    b.len() as u64
}
fn err(code: C, offset: u64) -> E {
    E { code, offset }
}
fn dec(index: u64, input_bytes: u64) -> D {
    D::new(O { index, input_bytes }).unwrap()
}
fn patch(l: &[u8], old: &str, new: &str) -> Vec<u8> {
    let s = std::str::from_utf8(l).unwrap();
    assert!(s.contains(old), "{old}");
    let t = s.replacen(old, new, 1);
    assert_ne!(s, t);
    t.into_bytes()
}
fn before(input: &[u8], i: usize, index: u64) -> FD {
    let mut d = FD::new(index);
    for l in &lines(input)[..i] {
        d.consume_frame(l).unwrap();
    }
    d
}
fn refuses(input: &[u8], i: usize, bad: &[u8], code: C) {
    let mut d = before(input, i, 0);
    let p = d.progress();
    let h = d.header();
    let en = d.end();
    let f = d.failure();
    let exact = err(code, p.frame_bytes);
    assert_eq!(d.consume_frame(bad).err(), Some(exact));
    assert_eq!(d.progress(), p);
    assert_eq!(d.header(), h);
    assert_eq!(d.end(), en);
    assert_eq!(d.failure(), f);
    d.consume_frame(lines(input)[i]).unwrap();
    assert_eq!(d.progress().frames, p.frames + 1);
}
#[test]
fn n5a3b2c_r_actual_atomic_frame_mutations() {
    let l = lines(FULL);
    for (i, old, new, c) in [
        (0, "\"schema\":6", "\"schema\":5", C::Protocol),
        (
            0,
            "\"kind\":\"header\"",
            "\"kind\":\"unknown\"",
            C::Protocol,
        ),
        (0, "\"nodes\":4", "\"nodes\":4,\"nodes\":4", C::FrameSyntax),
        (0, "\"nodes\":4", "\"unknown\":4", C::FrameSyntax),
        (
            0,
            "\"nodes\":4,\"devices\":12",
            "\"devices\":12,\"nodes\":4",
            C::FrameSyntax,
        ),
        (
            0,
            "\"nodes\":4",
            "\"nodes\":18446744073709551616",
            C::FrameSyntax,
        ),
        (
            0,
            "\"initial_program_index\":1",
            "\"initial_program_index\":4",
            C::Protocol,
        ),
        (
            0,
            "\"source_owner_ids\":[[0,1],[1,1]]",
            "\"source_owner_ids\":[[0,1],[0,2]]",
            C::Protocol,
        ),
        (
            0,
            "\"initial_drive_owner_ids\":[[8,1],[9,1],[10,1]]",
            "\"initial_drive_owner_ids\":[[0,2],[9,1],[10,1]]",
            C::Protocol,
        ),
        (
            1,
            "\"x_owner_id\":[19,1]",
            "\"x_owner_id\":[8,1]",
            C::Protocol,
        ),
        (1, "\"committed\":true", "\"committed\":false", C::Protocol),
        (1, "\"lineage\":1", "\"lineage\":2", C::Protocol),
        (
            1,
            "\"program_schema\":2",
            "\"program_schema\":1",
            C::Protocol,
        ),
        (
            2,
            "\"index\":1,\"unit\":\"V\",\"bits\":\"3ff0000000000000\"",
            "\"index\":1,\"unit\":\"V\",\"bits\":\"4000000000000000\"",
            C::Value,
        ),
        (
            2,
            "\"index\":1,\"unit\":\"V\"",
            "\"index\":1,\"unit\":\"A\"",
            C::Protocol,
        ),
        (2, "\"index\":1", "\"index\":0", C::Protocol),
        (
            2,
            "\"bits\":\"0000000000000000\",\"value\":0.00000000000000000e0",
            "\"bits\":\"8000000000000000\",\"value\":0.00000000000000000e0",
            C::Value,
        ),
        (7, "\"row_index\":0", "\"row_index\":1", C::Protocol),
        (
            7,
            "\"prepaid\":128,\"authorized\":128",
            "\"prepaid\":64,\"authorized\":64",
            C::Protocol,
        ),
        (
            7,
            "\"time_bits\":\"3ff0000000000000\",\"time\":1.00000000000000000e0",
            "\"time_bits\":\"4000000000000000\",\"time\":2.00000000000000000e0",
            C::Protocol,
        ),
        (
            7,
            "\"h_bits\":null",
            "\"h_bits\":\"3ff0000000000000\"",
            C::Protocol,
        ),
        (
            7,
            "\"drive_owner_ids\":[[5,1],[6,1],[7,1]]",
            "\"drive_owner_ids\":[[8,1],[9,1],[10,1]]",
            C::Protocol,
        ),
        (
            19,
            "\"older_lineage\":5",
            "\"older_lineage\":4",
            C::Protocol,
        ),
        (
            19,
            "\"h_bits\":\"3ff0000000000000\"",
            "\"h_bits\":\"4000000000000000\"",
            C::Protocol,
        ),
        (
            25,
            "\"accepted_prefix\":8",
            "\"accepted_prefix\":9",
            C::Protocol,
        ),
        (
            25,
            "\"attempted_pulls\":8",
            "\"attempted_pulls\":9",
            C::Protocol,
        ),
        (
            25,
            "\"flushed_before_end\":18520",
            "\"flushed_before_end\":18519",
            C::Protocol,
        ),
        (25, "\"work_spent\":418729", "\"work_spent\":0", C::Protocol),
        (
            25,
            "\"verified_external\":false",
            "\"verified_external\":true",
            C::Protocol,
        ),
    ] {
        refuses(FULL, i, &patch(l[i], old, new), c);
    }
    let l = lines(FAILURE);
    for (old, new) in [
        ("\"class\":\"event\"", "\"class\":\"auth\""),
        ("\"cause\":\"acceptance\"", "\"cause\":\"missing_history\""),
        ("\"attempted_ordinal\":2", "\"attempted_ordinal\":3"),
        ("\"current_step_index\":1", "\"current_step_index\":2"),
        ("\"code\":null", "\"code\":\"OutOfRange\""),
        ("\"row_index\":0", "\"row_index\":1"),
    ] {
        refuses(FAILURE, 7, &patch(l[7], old, new), C::Protocol);
    }
}
#[test]
fn n5a3b2c_r_frame_extent_utf8_and_selection() {
    let h = lines(FULL)[0];
    for b in [b"".as_slice(), b"\n\n", &h[..h.len() - 1], b"\n\n\n"] {
        refuses(FULL, 0, b, C::FrameExtent);
    }
    let mut malformed = h.to_vec();
    malformed[2] = 0xff;
    refuses(FULL, 0, &malformed, C::FrameSyntax);
    let mut cr = h[..h.len() - 1].to_vec();
    cr.extend_from_slice(b"\r\n");
    refuses(FULL, 0, &cr, C::FrameSyntax);
    let mut multi = h.to_vec();
    multi.extend_from_slice(h);
    refuses(FULL, 0, &multi, C::FrameExtent);
    let mut oversized = vec![b'x'; 4097];
    oversized[4096] = b'\n';
    refuses(FULL, 0, &oversized, C::FrameExtent);
    oversized.pop();
    oversized[4095] = b'\n';
    let mut d = FD::new(0);
    assert_eq!(
        d.consume_frame(&oversized).err(),
        Some(err(C::FrameSyntax, 0))
    );
    assert_eq!(d.progress(), Prog::default());
    let mut d = FD::new(0);
    assert_eq!(
        d.consume_frame(lines(RANGE)[0]).err(),
        Some(err(C::Selection, 0))
    );
    assert_eq!(d.progress(), Prog::default());
    assert_eq!(
        D::new(O {
            index: 0,
            input_bytes: 0
        })
        .err(),
        Some(err(C::InvalidOptions, 0))
    );
    assert_eq!(NATIVE_PHYSICS_TIMED_PLAN_RECORDED_FRAME_BYTES_V1, 4096);
    assert_eq!(
        NATIVE_PHYSICS_TIMED_PLAN_RECORDED_FRAME_DECODER_INLINE_BYTES_V1,
        size_of::<FD>()
    );
    assert_eq!(
        NATIVE_PHYSICS_TIMED_PLAN_RECORDED_DECODER_INLINE_BYTES_V1,
        size_of::<D>()
    );
    assert_eq!(
        NATIVE_PHYSICS_TIMED_PLAN_RECORDED_METADATA_ROLES_V1.len(),
        3
    );
    let roles = NATIVE_PHYSICS_TIMED_PLAN_RECORDED_METADATA_ROLES_V1;
    assert_eq!(
        NATIVE_PHYSICS_TIMED_PLAN_RECORDED_METADATA_BYTES_V1,
        *roles.iter().max().unwrap() as u64
    );
    assert!(roles[0] >= 2 * size_of::<FD>() + size_of::<Ev>());
    assert!(roles[1] >= size_of::<D>() + size_of::<FD>() + size_of::<Ev>());
    assert!(roles[2] >= size_of::<D>() + size_of::<Ev>());
    assert!(size_of::<D>() >= size_of::<FD>() + 4096);
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Mark {
    kind: u8,
    ordinal: u64,
}
fn mark(e: Ev<'_>) -> Mark {
    match e {
        Ev::Header(_) => Mark {
            kind: 0,
            ordinal: 0,
        },
        Ev::StateBegin { state, .. } => Mark {
            kind: 1,
            ordinal: state.ordinal,
        },
        Ev::Point(p) => Mark {
            kind: 2,
            ordinal: p.state.ordinal,
        },
        Ev::Failure(f) => Mark {
            kind: 3,
            ordinal: f.current_step_index,
        },
        Ev::End(e) => Mark {
            kind: 4,
            ordinal: e.last_step_index,
        },
    }
}
#[derive(Default)]
struct Collect<'a> {
    got: Vec<Mark>,
    stop: Option<usize>,
    cancel_at: Option<usize>,
    flag: Option<&'a AtomicBool>,
}
impl NativePhysicsTimedPlanRecordedConsumerV1 for Collect<'_> {
    fn consume(&mut self, e: Ev<'_>) -> Result<(), Stop> {
        let i = self.got.len();
        self.got.push(mark(e));
        if self.cancel_at == Some(i) {
            self.flag.unwrap().store(true, Ordering::SeqCst);
        }
        if self.stop == Some(i) {
            Err(NativePhysicsTimedPlanRecordedConsumerStopV1)
        } else {
            Ok(())
        }
    }
}
fn events(input: &[u8], index: u64) -> Vec<(u64, Prog, Mark)> {
    let mut d = FD::new(index);
    let mut es = Vec::new();
    for l in lines(input) {
        let start = d.progress().frame_bytes;
        if let Some(e) = d.consume_frame(l).unwrap() {
            es.push((start, d.progress(), mark(e)));
        }
    }
    d.finish().unwrap();
    es
}
#[test]
fn n5a3b2c_r_actual_callback_stop_cancel_and_sticky() {
    let expected = events(FULL, 0);
    assert_eq!(expected.len(), 18);
    for i in 0..expected.len() {
        for lane in 0..3 {
            let flag = AtomicBool::new(false);
            let mut d = dec(0, cap(FULL));
            let mut c = Collect {
                stop: if lane == 1 { None } else { Some(i) },
                cancel_at: if lane == 0 { None } else { Some(i) },
                flag: Some(&flag),
                ..Default::default()
            };
            let (offset, decoded, _) = expected[i];
            let exact = if lane == 1 {
                err(C::Cancelled, decoded.frame_bytes)
            } else {
                err(C::Consumer, offset)
            };
            assert_eq!(d.feed(FULL, &mut c, &flag), Err(exact));
            let p = d.progress();
            assert_eq!(p.decoded, decoded);
            assert_eq!(p.received_bytes, cap(FULL));
            assert_eq!(p.buffered_bytes, 0);
            assert!(!p.finished);
            let delivered = i + usize::from(lane == 1);
            assert_eq!(p.delivered_events, delivered as u64);
            assert_eq!(
                p.delivered_points,
                expected[..delivered]
                    .iter()
                    .filter(|x| x.2.kind == 2)
                    .count() as u64
            );
            assert_eq!(
                c.got,
                expected[..=i].iter().map(|x| x.2).collect::<Vec<_>>()
            );
            assert_eq!(d.first_error(), Some(exact));
            flag.store(false, Ordering::SeqCst);
            assert_eq!(d.feed(&[], &mut c, &flag), Err(exact));
            assert_eq!(d.feed(FULL, &mut c, &flag), Err(exact));
            assert_eq!(d.finish(&flag), Err(exact));
            assert_eq!(d.progress(), p);
            assert_eq!(c.got.len(), i + 1);
        }
    }
}
#[test]
fn n5a3b2c_r_actual_split_every_byte_exact_cap_and_error_footer() {
    for (input, index, count, ev, oc) in [
        (FULL, 0, 8, 3, Outcome::Complete),
        (RANGE, 4, 8, 3, Outcome::Complete),
        (INITIAL, 0, 1, 0, Outcome::Complete),
        (FAILURE, 0, 2, 0, Outcome::Error),
    ] {
        let es = events(input, index);
        let mut core = FD::new(index);
        for l in lines(input) {
            core.consume_frame(l).unwrap();
        }
        let end = core.finish().unwrap();
        assert_eq!(
            (end.outcome, end.accepted_prefix, end.emitted_event_prefix),
            (oc, count, ev)
        );
        let mut d = dec(index, cap(input));
        let mut c = Collect::default();
        for b in input {
            d.feed(std::slice::from_ref(b), &mut c, &NO).unwrap();
            assert!(d.progress().buffered_bytes <= 4096);
        }
        assert_eq!(d.progress().decoded, core.progress());
        assert_eq!(d.progress().delivered_points, count);
        assert_eq!(d.progress().received_bytes, cap(input));
        assert_eq!(c.got, es.iter().map(|x| x.2).collect::<Vec<_>>());
        assert_eq!(d.finish(&NO), Ok(end));
        assert_eq!(d.finish(&NO), Ok(end));
        assert!(d.progress().finished);
        assert!(d.feed(&[], &mut c, &NO).is_ok());
        let mut d = dec(index, cap(input) - 1);
        let mut c = Collect::default();
        let p = d.progress();
        assert_eq!(d.feed(input, &mut c, &NO), Err(err(C::InputLimit, 0)));
        assert_eq!(d.progress(), p);
        assert!(c.got.is_empty());
    }
}
#[test]
fn n5a3b2c_r_actual_partial_group_input_limit_extent_and_trailing() {
    let l = lines(FULL);
    let mut d = dec(0, cap(FULL));
    let mut c = Collect::default();
    for f in &l[..3] {
        d.feed(f, &mut c, &NO).unwrap();
    }
    let p = d.progress();
    assert_eq!(
        (
            p.decoded.reported_accepted_prefix,
            p.decoded.complete_prefix,
            p.decoded.active_ordinal,
            p.delivered_points
        ),
        (1, 0, Some(0), 0)
    );
    assert_eq!(p.decoded.observations_in_active, 6);
    assert_eq!(p.decoded.last_committed_time_bits, None);
    d.feed(&l[3][..7], &mut c, &NO).unwrap();
    let p = d.progress();
    assert_eq!(p.buffered_bytes, 7);
    assert_eq!(
        d.finish(&NO),
        Err(err(C::Incomplete, p.decoded.frame_bytes))
    );
    assert_eq!(d.progress(), p);
    let mut d = dec(0, cap(FULL));
    let mut c = Collect::default();
    d.feed(l[0], &mut c, &NO).unwrap();
    let p = d.progress();
    assert_eq!(
        d.feed(FULL, &mut c, &NO),
        Err(err(C::InputLimit, p.decoded.frame_bytes))
    );
    assert_eq!(d.progress(), p);
    let mut d = dec(0, 5000);
    let mut c = Collect::default();
    let b = vec![b'x'; 4097];
    assert_eq!(d.feed(&b, &mut c, &NO), Err(err(C::FrameExtent, 0)));
    assert_eq!(d.progress().buffered_bytes, 4096);
    assert_eq!(d.progress().received_bytes, 4097);
    assert_eq!(d.progress().decoded, Prog::default());
    let mut extra = INITIAL.to_vec();
    extra.push(b'x');
    let mut d = dec(0, cap(&extra));
    let mut c = Collect::default();
    assert_eq!(
        d.feed(&extra, &mut c, &NO),
        Err(err(C::Protocol, cap(INITIAL)))
    );
    assert!(d.progress().decoded.ended);
    assert!(!d.progress().finished);
    assert_eq!(d.progress().decoded.frame_bytes, cap(INITIAL));
    assert_eq!(d.progress().buffered_bytes, 0);
    let flag = AtomicBool::new(true);
    let mut d = dec(0, cap(FULL));
    let mut c = Collect::default();
    let p = d.progress();
    assert_eq!(d.feed(FULL, &mut c, &flag), Err(err(C::Cancelled, 0)));
    assert_eq!(d.progress(), p);
    assert!(c.got.is_empty());
}
#[test]
fn n5a3b2c_r_actual_cap_missing_final_lf_signed_zero_and_utf8_atomic() {
    let mut d = dec(0, cap(INITIAL) - 1);
    let mut c = Collect::default();
    d.feed(&INITIAL[..INITIAL.len() - 1], &mut c, &NO).unwrap();
    let p = d.progress();
    let tail = lines(INITIAL).last().unwrap().len() as u64;
    assert_eq!(p.decoded.frame_bytes, cap(INITIAL) - tail);
    assert_eq!(p.buffered_bytes, tail - 1);
    assert_eq!(p.decoded.complete_prefix, 1);
    assert_eq!(
        d.feed(b"\n", &mut c, &NO),
        Err(err(C::InputLimit, p.decoded.frame_bytes))
    );
    assert_eq!(d.progress(), p);
    // Negative-zero raw bits/decimal agree on actual unselected original frame;
    // the caller's chosen coordinate stays exactly the original zero.
    let l = lines(FULL);
    let mut f = before(FULL, 2, 4);
    let bad = patch(
        l[2],
        "\"index\":5,\"unit\":\"A\",\"bits\":\"0000000000000000\",\"value\":0.00000000000000000e0",
        "\"index\":5,\"unit\":\"A\",\"bits\":\"8000000000000000\",\"value\":-0.00000000000000000e0",
    );
    assert!(f.consume_frame(&bad).unwrap().is_none());
    let Some(Ev::Point(point)) = f.consume_frame(l[3]).unwrap() else {
        panic!("actual full group")
    };
    assert_eq!(point.value_bits, 0);
    assert_eq!(point.index, 4);
    // Real two-byte UTF8 split within malformed key, no callback or
    // fractional frame commit; reject only on complete frame.
    let malformed = patch(l[0], "\"nodes\"", "\"nödes\"");
    let pos = malformed.iter().position(|b| *b == 0xc3).unwrap();
    let mut d = dec(0, cap(&malformed));
    let mut c = Collect::default();
    d.feed(&malformed[..=pos], &mut c, &NO).unwrap();
    assert_eq!(d.progress().buffered_bytes, (pos + 1) as u64);
    assert_eq!(d.progress().decoded, Prog::default());
    assert_eq!(
        d.feed(&malformed[pos + 1..], &mut c, &NO),
        Err(err(C::FrameSyntax, 0))
    );
    assert!(c.got.is_empty());
    assert_eq!(d.progress().decoded, Prog::default());
}
// Independent post-code supplement; append to exact original public R.
#[test]
fn n5a3b2c_r_actual_exterior_sample_stage_family_and_stream_atomicity() {
    const EXT: &[u8] =
        include_bytes!("../validation/native-timed-plan-recorded-v/fixtures/exterior.ndjson");
    let lines_ext = lines(EXT);
    let i = lines_ext
        .iter()
        .position(|l| {
            std::str::from_utf8(l)
                .unwrap()
                .contains("\"kind\":\"failure\"")
        })
        .unwrap();
    let actual = lines_ext[i];
    let malformed = [
        patch(
            actual,
            "\"lower_stage\":\"lookup\"",
            "\"lower_stage\":\"physical\"",
        ),
        patch(
            actual,
            "\"lower_stage\":\"lookup\"",
            "\"lower_stage\":\"sample\"",
        ),
        patch(
            actual,
            "\"lower_stage\":\"lookup\"",
            "\"lower_stage\":\"solve\"",
        ),
    ];
    for bad in malformed {
        refuses(EXT, i, &bad, C::Protocol);
        let mut input = lines_ext[..i].concat();
        let offset = cap(&input);
        input.extend_from_slice(&bad);
        let mut d = dec(0, cap(&input));
        let mut c = Collect::default();
        d.feed(&input[..offset as usize], &mut c, &NO).unwrap();
        let pre = d.progress();
        let delivered = c.got.len();
        assert_eq!(d.feed(&bad, &mut c, &NO), Err(err(C::Protocol, offset)));
        let after = d.progress();
        assert_eq!(after.decoded, pre.decoded);
        assert_eq!(after.delivered_events, pre.delivered_events);
        assert_eq!(after.delivered_points, pre.delivered_points);
        assert_eq!(after.buffered_bytes, cap(&bad));
        assert_eq!(after.received_bytes, cap(&input));
        assert_eq!(c.got.len(), delivered);
        assert!(d.failure().is_none());
        assert_eq!(d.first_error(), Some(err(C::Protocol, offset)));
        assert_eq!(d.feed(actual, &mut c, &NO), Err(err(C::Protocol, offset)));
        assert_eq!(d.finish(&NO), Err(err(C::Protocol, offset)));
        assert_eq!(d.progress(), after);
    }
    // A nonnested genuine Sample category has no Drive code. This altered
    // frame is intentionally not a producer claim; test only rejection above.
    // A genuine successful BDF2 selector cannot follow an Event. Use the
    // real exterior failure's paid selector and reshape only its ordinal
    // to the next ordinal after the actual complete Event group.
    let forged = std::str::from_utf8(actual)
        .unwrap()
        .replacen("\"attempted_ordinal\":2", "\"attempted_ordinal\":3", 1)
        .replacen("\"current_step_index\":1", "\"current_step_index\":2", 1)
        .replacen(
            "\"schedule_selection\":{\"ordinal\":2",
            "\"schedule_selection\":{\"ordinal\":3",
            1,
        );
    let prior = before(FULL, 10, 0);
    assert_eq!(prior.progress().complete_prefix, 3);
    assert_eq!(prior.progress().complete_event_prefix, 1);
    assert!(forged.contains("\"method_tag\":2"));
    refuses(FULL, 10, forged.as_bytes(), C::Protocol);
    // A second genuine Event selector immediately following that Event
    // is forbidden before any lower; copy actual incompatible Event failure
    // metadata but give it the correct next ordinal, raw same time, row1,
    // right initial program, and actual binary lookup work64 for center row.
    let original = lines(FAILURE)[7];
    let fake = std::str::from_utf8(original)
        .unwrap()
        .replacen("\"attempted_ordinal\":2", "\"attempted_ordinal\":3", 1)
        .replacen("\"current_step_index\":1", "\"current_step_index\":2", 1)
        .replacen(
            "\"schedule_selection\":{\"ordinal\":2",
            "\"schedule_selection\":{\"ordinal\":3",
            1,
        )
        .replacen(
            "\"row_index\":0,\"schedule_ordinal\":2",
            "\"row_index\":1,\"schedule_ordinal\":3",
            1,
        );
    refuses(FULL, 10, fake.as_bytes(), C::Protocol);
}
