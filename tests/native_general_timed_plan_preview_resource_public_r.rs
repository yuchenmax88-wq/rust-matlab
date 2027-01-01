//! N6a7d independent source-free R resource and genuine partial-data gates.
use ruat::{native_physics_preview::*, native_physics_series::*};
use std::sync::atomic::AtomicBool;
type P = NativePhysicsGeneralTimedPlanPreviewV1;
type Q = NativePhysicsGeneralTimedPlanPreviewPointV1;
type O = NativePhysicsTimedPlanPreviewOptionsV1;
type S = NativePhysicsTimedPlanPreviewStatusV1;
type C = NativePhysicsTimedPlanPreviewErrorCodeV1;
type E = NativePhysicsTimedPlanPreviewErrorV1;
type F = NativePhysicsGeneralTimedPlanRecordedFrameDecoderV1;
type Event<'a> = NativePhysicsGeneralTimedPlanRecordedEventV1<'a>;
type GP = NativePhysicsGeneralTimedPlanRecordedProofV1;
const PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/validation/native-general-timed-plan-preview-r/fixtures/"
);
const CASES: &[&str] = &[
    "coupled-0-2-certified-pivots-none-exact-componentwise.ndjson",
    "event_fill-0-4.ndjson",
    "exact_solve_refusal-0-1.ndjson",
    "exterior-0-1.ndjson",
    "floating-0-1.ndjson",
    "uncertified-0-2.ndjson",
    "singular-0-1.ndjson",
];
static NO: AtomicBool = AtomicBool::new(false);
fn actual(name: &str) -> Vec<u8> {
    std::fs::read(format!("{PATH}{name}")).unwrap()
}
fn opts(n: usize, budget: u32, index: u64) -> O {
    O {
        index,
        point_budget: budget,
        file_bytes: n as u64,
        input_bytes: n.max(1) as u64,
        viewport_bytes: 16 * u64::from(budget) * size_of::<Q>() as u64,
    }
}
fn kind(line: &[u8]) -> &str {
    std::str::from_utf8(line)
        .unwrap()
        .split_once("\"kind\":\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap()
}
fn frames(input: &[u8]) -> impl Iterator<Item = &[u8]> {
    input.split_inclusive(|b| *b == b'\n')
}
fn error(code: C, offset: u64) -> Option<E> {
    Some(E { code, offset })
}
fn snapshot(p: &P) -> Vec<Q> {
    let n = p.progress().common.retained_points;
    assert!(p.point(n).is_none());
    (0..n).map(|i| p.point(i).unwrap()).collect()
}
fn same_read(p: &P, d: &F) {
    assert_eq!(p.header(), d.header());
    assert_eq!(p.end(), d.end());
    assert_eq!(p.failure(), d.failure());
    assert_eq!(p.linear_policy_ref(), d.linear_policy_ref());
    assert_eq!(p.last_proof_ref(), d.last_proof_ref());
    assert_eq!(p.active_proof_ref(), d.active_proof_ref());
    assert_eq!(p.failure_prefix_ref(), d.failure_prefix_ref());
    assert_eq!(p.failure_active_ref(), d.failure_active_ref());
    assert_eq!(p.failure_detail_ref(), d.failure_detail_ref());
    let v = p.progress();
    let f = d.progress();
    assert_eq!(v.common.decoded, f.common);
    assert_eq!(v.proof_frames, f.proof_frames);
    assert_eq!(v.failure_prefix_seen, f.failure_prefix_seen);
    assert_eq!(v.failure_active_seen, f.failure_active_seen);
}
#[test]
fn n6a7d_r_actual_every_frame_partial_and_late_malformed() {
    for name in CASES {
        let input = actual(name);
        let mut p = P::new(opts(input.len(), 16, 0));
        let mut d = F::new(0);
        let mut prefix = 0usize;
        let mut points = 0u64;
        let mut delivered = 0u64;
        let mut prior: Option<GP> = None;
        for line in frames(&input) {
            // Every actual frame, including header, proof, observations, state_end, distinct failure details and footer.
            let mut bad = P::new(opts(input.len() + 1, 16, 0));
            for chunk in input[..prefix].chunks(65536) {
                assert_eq!(bad.feed(chunk, &NO), S::Reading);
            }
            let prior_progress = bad.progress();
            let prior_samples = snapshot(&bad);
            same_read(&bad, &d);
            let mut malformed = line[..line.len() - 1].to_vec();
            malformed.extend_from_slice(b"0\n");
            assert_eq!(bad.feed(&malformed, &NO), S::Invalid);
            let e = bad.error().unwrap();
            assert_eq!(e.offset, prefix as u64);
            assert!(matches!(e.code, C::FrameSyntax | C::Protocol));
            same_read(&bad, &d);
            assert_eq!(snapshot(&bad), prior_samples);
            let now = bad.progress();
            assert_eq!(
                now.common.delivered_events,
                prior_progress.common.delivered_events
            );
            assert_eq!(
                now.common.delivered_points,
                prior_progress.common.delivered_points
            );
            assert_eq!(now.common.received_bytes, (prefix + malformed.len()) as u64);
            assert_eq!(now.common.buffered_bytes, malformed.len() as u64);
            assert_eq!(bad.feed(line, &NO), S::Invalid);
            assert_eq!(bad.finish(&NO), S::Invalid);
            assert_eq!(bad.error(), Some(e));
            assert_eq!(bad.progress(), now);
            // Actual file truncated at every frame boundary must never be CompleteRecorded if no End.
            if kind(line) != "end" {
                let end = prefix + line.len();
                let mut cut = P::new(opts(end, 16, 0));
                for chunk in input[..end].chunks(65536) {
                    assert_eq!(cut.feed(chunk, &NO), S::Reading);
                }
                let before = cut.progress();
                let saved = snapshot(&cut);
                assert_eq!(cut.finish(&NO), S::Incomplete);
                assert_eq!(cut.error(), error(C::Incomplete, end as u64));
                assert_eq!(cut.progress(), before);
                assert_eq!(snapshot(&cut), saved);
            }
            let event = d.consume_frame(line).unwrap();
            assert_eq!(p.feed(line, &NO), S::Reading);
            prefix += line.len();
            same_read(&p, &d);
            delivered += u64::from(event.is_some());
            if let Some(Event::Point { point, proof }) = event {
                let q = p.point(points as u32).unwrap();
                assert_eq!(q.proof, proof);
                assert_eq!(q.point.ordinal, point.state.ordinal);
                assert_eq!(q.point.value_bits, point.value_bits);
                assert_eq!(
                    q.event_before_proof,
                    if q.point.event_before.is_some() {
                        prior
                    } else {
                        None
                    }
                );
                prior = Some(proof);
                points += 1;
            }
            let v = p.progress();
            assert_eq!(v.common.delivered_points, points);
            assert_eq!(v.common.delivered_events, delivered);
            assert!(v.common.capacity_bytes <= opts(input.len(), 16, 0).viewport_bytes);
            assert_eq!(v.common.received_bytes, prefix as u64);
            assert_eq!(v.common.buffered_bytes, 0);
            assert_eq!(v.common.retained_points, u32::try_from(points).unwrap());
        }
        let outcome = d.finish().unwrap().outcome;
        assert_eq!(
            p.finish(&NO),
            if outcome == NativePhysicsTimedPlanRecordedOutcomeV1::Complete {
                S::CompleteRecorded
            } else {
                S::ErrorRecorded
            }
        );
        assert!(p.progress().common.finished);
    }
}
#[test]
fn n6a7d_r_real_caps_cancel_and_header_allocation_failure() {
    let input = actual(CASES[0]);
    let first = frames(&input).next().unwrap();
    let mut p = P::new(opts(input.len(), 8, 0));
    assert_eq!(p.feed(first, &NO), S::Reading);
    let capacity = p.progress().common.capacity_bytes;
    let bytes = 8 * size_of::<Q>() as u64;
    assert!(capacity >= bytes);
    assert_eq!(capacity % size_of::<Q>() as u64, 0);
    for cap in [bytes - 1, capacity - 1] {
        let mut o = opts(input.len(), 8, 0);
        o.viewport_bytes = cap;
        let mut p = P::new(o);
        assert_eq!(p.feed(&input, &NO), S::Invalid);
        assert_eq!(p.error(), error(C::ViewportLimit, 0));
        let v = p.progress();
        assert_eq!(v.common.decoded.frames, 1);
        assert_eq!(v.common.received_bytes, input.len() as u64);
        assert_eq!(v.common.delivered_events, 0);
        assert_eq!(v.common.delivered_points, 0);
        assert_eq!(v.common.capacity_bytes, 0);
        assert!(p.header().is_some());
        assert!(p.linear_policy_ref().is_some());
        assert!(p.last_proof_ref().is_none());
        assert!(p.point(0).is_none());
    }
    let mut o = opts(input.len(), 8, 0);
    o.viewport_bytes = capacity;
    let mut p = P::new(o);
    assert_eq!(p.feed(&input, &NO), S::Reading);
    assert_eq!(p.finish(&NO), S::CompleteRecorded);
    assert_eq!(p.progress().common.capacity_bytes, capacity);
    let mut o = opts(input.len(), 8, 0);
    o.input_bytes -= 1;
    let p = P::new(o);
    assert_eq!(p.status(), S::Invalid);
    assert_eq!(p.error(), error(C::InputLimit, 0));
    assert!(p.header().is_none());
    let mut o = opts(input.len() - 1, 8, 0);
    o.input_bytes = input.len() as u64;
    let mut p = P::new(o);
    assert_eq!(p.feed(&input, &NO), S::Invalid);
    assert_eq!(p.error(), error(C::FileExtent, 0));
    assert_eq!(p.progress().common.received_bytes, 0);
    let mut p = P::new(opts(input.len(), 8, 0));
    assert_eq!(p.refuse_oversized_chunk(65537), S::Invalid);
    assert_eq!(p.error(), error(C::FrameExtent, 0));
    let mut p = P::new(opts(input.len(), 8, 0));
    let cancel = AtomicBool::new(true);
    assert_eq!(p.feed(first, &cancel), S::Cancelled);
    assert_eq!(p.error(), error(C::Cancelled, 0));
    assert_eq!(p.progress().common.received_bytes, 0);
    let mut p = P::new(opts(input.len() + 1, 8, 0));
    assert_eq!(p.feed(&input, &NO), S::Reading);
    assert!(p.end().is_some());
    assert!(!p.progress().common.finished);
    assert_eq!(p.finish(&NO), S::Incomplete);
    assert_eq!(p.error(), error(C::FileExtent, input.len() as u64));
    // Every genuine partial boundary, cancel before admitting following chunk.
    for name in CASES {
        let input = actual(name);
        let mut n = 0usize;
        for line in frames(&input) {
            n += line.len();
            if kind(line) == "end" {
                continue;
            }
            let mut p = P::new(opts(input.len(), 16, 0));
            p.feed(&input[..n], &NO);
            let prior = p.progress();
            let points = snapshot(&p);
            assert_eq!(p.feed(&input[n..], &cancel), S::Cancelled);
            assert_eq!(p.error(), error(C::Cancelled, n as u64));
            assert_eq!(p.progress(), prior);
            assert_eq!(snapshot(&p), points);
            assert_eq!(p.cancel(), S::Cancelled);
            assert_eq!(p.finish(&NO), S::Cancelled);
        }
    }
}
#[test]
fn n6a7d_r_wrong_schema_selection_and_clean_new_instances() {
    let general = actual(CASES[0]);
    let strict = actual("legacy-old_long.ndjson");
    let open = actual("legacy-pure_g-0-1.ndjson");
    for bytes in [&strict, &open] {
        let mut p = P::new(opts(bytes.len(), 8, 0));
        assert_eq!(p.feed(frames(bytes).next().unwrap(), &NO), S::Invalid);
        assert_eq!(p.error(), error(C::Protocol, 0));
        assert!(p.header().is_none());
        assert!(p.linear_policy_ref().is_none());
        assert_eq!(p.progress().common.capacity_bytes, 0);
    }
    let mut p = P::new(opts(general.len(), 8, 2));
    assert_eq!(p.feed(frames(&general).next().unwrap(), &NO), S::Invalid);
    assert_eq!(p.error(), error(C::Selection, 0));
    assert_eq!(p.progress().common.capacity_bytes, 0);
    assert!(p.header().is_none());
    let mut p = NativePhysicsTimedPlanPreviewV1::new(opts(general.len(), 8, 0));
    assert_eq!(p.feed(frames(&general).next().unwrap(), &NO), S::Invalid);
    let mut p = NativePhysicsOpenTimedPlanPreviewV1::new(opts(general.len(), 8, 0));
    assert_eq!(p.feed(frames(&general).next().unwrap(), &NO), S::Invalid);
}
/// Actual independently produced long deck; pass exact V raw path, no synthetic accepted fixtures.
#[test]
#[ignore = "requires exact actual V long raw path"]
fn n6a7d_r_actual_long_retained_single_capacity() {
    let file = std::env::var("NV_N6A7D_LONG_RAW").unwrap();
    let input = std::fs::read(file).unwrap();
    let no = AtomicBool::new(false);
    let mut d = F::new(0);
    let mut prev: Option<GP> = None;
    let mut all = Vec::<(u64, GP, Option<GP>)>::new();
    let mut ps = [
        P::new(opts(input.len(), 8, 0)),
        P::new(opts(input.len(), 9, 0)),
        P::new(opts(input.len(), 16, 0)),
    ];
    let mut caps = [0; 3];
    let mut shifts = [0; 3];
    for line in frames(&input) {
        if let Some(Event::Point { point, proof }) = d.consume_frame(line).unwrap() {
            let event = point.state.method == NativePhysicsTimedPlanRecordedMethodV1::Event;
            all.push((point.state.ordinal, proof, if event { prev } else { None }));
            prev = Some(proof);
        }
        for (i, p) in ps.iter_mut().enumerate() {
            assert_eq!(p.feed(line, &no), S::Reading);
            let q = p.progress().common;
            assert!(q.retained_points <= [8, 9, 16][i]);
            assert!(q.bin_shift >= shifts[i]);
            shifts[i] = q.bin_shift;
            if caps[i] != 0 {
                assert_eq!(q.capacity_bytes, caps[i]);
            } else {
                caps[i] = q.capacity_bytes;
            }
            assert_eq!(q.delivered_points, all.len() as u64);
            for v in snapshot(p) {
                let expect = all[v.point.ordinal as usize];
                assert_eq!((v.point.ordinal, v.proof, v.event_before_proof), expect);
            }
        }
    }
    assert!(all.len() > 16);
    assert!(shifts.into_iter().all(|s| s > 0));
    for p in &mut ps {
        assert_eq!(p.finish(&no), S::CompleteRecorded);
    }
}
