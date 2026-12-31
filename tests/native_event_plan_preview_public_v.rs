//! Independent V: actual parent recorded decoder + independent offline sampler oracle.
use ruat::{native_physics_preview::*, native_physics_series::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
type View = NativePhysicsEventPlanPreviewV1;
type Opt = NativePhysicsEventPlanPreviewOptionsV1;
type Status = NativePhysicsEventPlanPreviewStatusV1;
type Code = NativePhysicsEventPlanPreviewErrorCodeV1;
type Mode = NativePhysicsPreviewModeV1;
type Point = NativePhysicsEventPlanRecordedPointV1;
type Role = NativePhysicsEventPlanRecordedRoleV1;
type Header = NativePhysicsEventPlanRecordedHeaderV1;
type Action = NativePhysicsEventPlanRecordedActionV1;
type End = NativePhysicsEventPlanRecordedEndV1;
type Frame = NativePhysicsEventPlanRecordedFrameDecoderV1;
type Event<'a> = NativePhysicsEventPlanRecordedEventV1<'a>;
const PATH: &str = "validation/native-event-plan-preview-v/fixtures";
fn raw(name: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(PATH)
            .join(format!("{name}.ndjson")),
    )
    .unwrap()
}
fn opt(index: u64, budget: u32, len: usize) -> Opt {
    Opt {
        index,
        point_budget: budget,
        file_bytes: len as u64,
        input_bytes: len.max(1) as u64,
        viewport_bytes: 1 << 20,
    }
}
fn class(p: Point) -> usize {
    match p.state.role {
        Role::Initial | Role::Midpoint | Role::Fine => 0,
        Role::RetainedMidpoint | Role::RetainedFine => 1,
        Role::Event => 2,
    }
}
fn counts(points: &[Point]) -> [u64; 3] {
    let mut n = [0; 3];
    for p in points {
        n[class(*p)] += 1;
    }
    n
}
fn points(v: &View) -> Vec<Point> {
    (0..v.progress().retained_points)
        .map(|i| v.point(i).unwrap())
        .collect()
}
type Expected = (Header, Option<Action>, End, Vec<Point>);
fn reference(bytes: &[u8], index: u64) -> Expected {
    let mut d = Frame::new(index);
    let mut last = None;
    let mut points = Vec::new();
    for f in bytes.split_inclusive(|b| *b == b'\n') {
        match d.consume_frame(f).unwrap() {
            Some(Event::Action(a)) => last = Some(a),
            Some(Event::Point(p)) => points.push(p),
            _ => (),
        }
    }
    (d.header().unwrap(), last, d.finish().unwrap(), points)
}
// Independent full-history exhaustive oracle, not incremental sampler logic.
// Each bin/class receives *all* actual points, picks strict min/max first
// tie and actual first/last; then chronological unique ordinal.
fn representatives(full: &[Point], shift: u8) -> Vec<Point> {
    let bin = |p: Point| {
        if shift == 64 {
            0
        } else {
            p.state.ordinal >> shift
        }
    };
    let mut selected = Vec::new();
    let mut start = 0;
    while start < full.len() {
        let b = bin(full[start]);
        let end = full[start..]
            .iter()
            .position(|p| bin(*p) != b)
            .map_or(full.len(), |i| start + i);
        for role in 0..3 {
            let a = full[start..end]
                .iter()
                .copied()
                .filter(|p| class(*p) == role)
                .collect::<Vec<_>>();
            if a.is_empty() {
                continue;
            }
            let mut min = a[0];
            let mut max = a[0];
            for p in &a {
                let x = f64::from_bits(p.value_bits);
                if x < f64::from_bits(min.value_bits) {
                    min = *p;
                }
                if x > f64::from_bits(max.value_bits) {
                    max = *p;
                }
            }
            selected.extend([a[0], *a.last().unwrap(), min, max]);
        }
        start = end;
    }
    selected.sort_by_key(|p| p.state.ordinal);
    selected.dedup_by_key(|p| p.state.ordinal);
    selected
}
fn reference_sample(full: &[Point], budget: u32) -> (u8, Vec<Point>) {
    // Never contract an already widened bin even if a later extremum merges
    // with its last representative. Independently recompute from every full
    // prefix, not from the implementation's prior compacted representatives.
    let mut shift = 0u8;
    let mut selected = Vec::new();
    for end in 1..=full.len() {
        loop {
            selected = representatives(&full[..end], shift);
            if selected.len() <= budget as usize {
                break;
            }
            shift = shift.checked_add(1).expect("shift representable");
            assert!(shift <= 64);
        }
    }
    (shift, selected)
}

fn exact_math(h: Header, p: Point) {
    let t = f64::from_bits(p.state.time_bits);
    let s = (if p.state.side == NativePhysicsEventPlanRecordedSideV1::Left {
        1.
    } else {
        2.
    }) + 8. * t;
    let expected = if h.nodes == 2 {
        [1., 1. + 8. * t, -1., 0.][h.index as usize]
    } else if h.index < h.nodes {
        s + 1. - (h.index % 2) as f64
    } else {
        0.
    };
    let actual = f64::from_bits(p.value_bits);
    assert!(
        actual.is_finite()
            && (actual - expected).abs() <= 64. * f64::EPSILON * expected.abs().max(1.)
    );
    assert_eq!(p.index, h.index);
    assert_eq!(p.unit, h.unit);
    assert_eq!(p.state.committed, class(p) != 1);
}
#[inline(never)]
fn compare(v: &View, expect: &Expected, budget: u32) {
    let (h, a, e, full) = expect;
    assert_eq!(v.header(), Some(*h));
    assert_eq!(v.end(), Some(*e));
    assert_eq!(v.last_action(), *a);
    assert_eq!(
        v.status(),
        match e.outcome {
            NativePhysicsEventPlanRecordedOutcomeV1::Complete => Status::CompleteRecorded,
            NativePhysicsEventPlanRecordedOutcomeV1::Stopped => Status::StoppedRecorded,
            NativePhysicsEventPlanRecordedOutcomeV1::Error => Status::ErrorRecorded,
        }
    );
    let p = v.progress();
    let (shift, sampled) = reference_sample(full, budget);
    assert_eq!(p.bin_shift, shift);
    assert_eq!(points(v), sampled);
    assert_eq!(p.retained_points as usize, sampled.len());
    assert_eq!(
        p.mode,
        if sampled.len() == full.len() {
            Mode::Exact
        } else {
            Mode::Extrema
        }
    );
    let d = counts(full);
    let c = counts(&sampled);
    assert_eq!(
        [
            p.delivered_ordinary_points,
            p.delivered_candidate_points,
            p.delivered_event_points
        ],
        d
    );
    assert_eq!(
        [
            p.sampled_ordinary_points as u64,
            p.sampled_candidate_points as u64,
            p.sampled_event_points as u64
        ],
        c
    );
    assert_eq!(p.decoded.complete_prefix, full.len() as u64);
    assert_eq!(p.decoded.complete_accepted_prefix, d[0] + d[2]);
    assert_eq!(p.decoded.complete_retained_prefix, d[1]);
    assert_eq!(p.decoded.actions, e.completed_actions);
    assert_eq!(p.decoded.reported_event_prefix, e.committed_event_prefix);
    assert_eq!(p.decoded.reported_begin_prefix, e.committed_begin_prefix);
    assert_eq!(p.decoded.last_committed_time_bits, Some(e.time_bits));
    assert!(p.finished && p.decoded.ended);
    assert!(
        p.capacity_bytes >= budget as u64 * NATIVE_PHYSICS_EVENT_PLAN_PREVIEW_POINT_BYTES_V1 as u64
            && p.capacity_bytes <= 1 << 20
    );
    assert_eq!(p.received_bytes, p.decoded.frame_bytes);
    assert_eq!(p.buffered_bytes, 0);
    assert!(v.error().is_none());
    for p in full {
        exact_math(*h, *p);
    }
    assert!(v.point(p.retained_points).is_none());
}
#[inline(never)]
fn valid(name: &str, index: u64, budget: u32, chunk: usize) {
    let b = raw(name);
    let e = reference(&b, index);
    let mut v = View::new(opt(index, budget, b.len()));
    assert_eq!(v.status(), Status::Reading);
    assert_eq!(v.progress().capacity_bytes, 0);
    for s in b.chunks(chunk) {
        assert_eq!(v.feed(s, &NO), Status::Reading);
    }
    assert!(v.progress().decoded.ended);
    assert_eq!(v.status(), Status::Reading);
    v.finish(&NO);
    compare(&v, &e, budget);
    let p = v.progress();
    let s = v.status();
    let q = points(&v);
    assert_eq!(v.feed(b"garbage", &NO), s);
    assert_eq!(v.cancel(), s);
    assert_eq!(v.finish(&NO), s);
    assert_eq!(v.progress(), p);
    assert_eq!(points(&v), q);
}
#[test]
fn real_all_selected_exact_and_stopped_error() {
    for (name, start, n) in [
        ("two_events", 0, 6),
        ("two_events_range", 2, 3),
        ("multichunk", 0, 96),
        ("multichunk_range", 31, 34),
        ("empty", 0, 6),
        ("early_finished", 0, 6),
        ("pending", 0, 6),
        ("incompatible", 0, 4),
    ] {
        for i in start..start + n {
            valid(name, i, 12, 65536);
        }
    }
    valid("two_events", 1, 12, 1);
    let b = raw("two_events");
    let e = reference(&b, 1);
    let p = e.3;
    for (a, z) in [(2, 3), (5, 6)] {
        assert_eq!(p[a].state.time_bits, p[z].state.time_bits);
        assert_ne!(p[a].state.ordinal, p[z].state.ordinal);
        assert_ne!(class(p[a]), class(p[z]));
    }
}
#[test]
fn real_long_all_three_class_decimation() {
    for i in [0, 1, 4, 5] {
        for budget in [12, 13, 24, 1024] {
            valid("twentyfour_events", i, budget, 65536);
        }
    }
    let b = raw("twentyfour_events");
    let e = reference(&b, 1);
    assert_eq!(e.3.len(), 73);
    assert_eq!(counts(&e.3), [1, 48, 24]);
    let (shift, samples) = reference_sample(&e.3, 12);
    assert!(shift >= 2);
    assert!(samples.len() <= 12);
}
#[test]
fn real_incomplete_invalid_group_and_suffix() {
    let b = raw("two_events");
    let lines = b.split_inclusive(|c| *c == b'\n').collect::<Vec<_>>();
    let cut = lines[..3]
        .iter()
        .flat_map(|x| x.iter().copied())
        .collect::<Vec<_>>();
    let mut v = View::new(opt(1, 12, cut.len()));
    assert_eq!(v.feed(&cut, &NO), Status::Reading);
    assert_eq!(v.finish(&NO), Status::Incomplete);
    assert_eq!(v.error().unwrap().code, Code::Incomplete);
    assert_eq!(v.progress().retained_points, 0);
    let raw = String::from_utf8(b.clone()).unwrap();
    let bad = raw.replacen(
        "\"ordinal\":1,\"first_index\":0,\"count\":6",
        "\"ordinal\":1,\"first_index\":1,\"count\":6",
        1,
    );
    assert_ne!(raw, bad);
    let mut v = View::new(opt(1, 12, bad.len()));
    for s in bad.as_bytes().chunks(7) {
        if v.feed(s, &NO) != Status::Reading {
            break;
        }
    }
    assert_eq!(v.status(), Status::Invalid);
    assert_eq!(v.error().unwrap().code, Code::Protocol);
    assert_eq!(v.progress().retained_points, 1);
    assert_eq!(points(&v), reference(&b, 1).3[..1]);
    let mut suffix = b.clone();
    suffix.push(b'x');
    let mut v = View::new(opt(1, 12, suffix.len()));
    assert_eq!(v.feed(&suffix, &NO), Status::Invalid);
    assert!(v.end().is_some());
    assert_eq!(v.progress().retained_points, 7);
    assert_eq!(v.finish(&NO), Status::Invalid);
    let mut v = View::new(opt(1, 12, b.len() + 1));
    assert_eq!(v.feed(&b, &NO), Status::Reading);
    assert_eq!(v.finish(&NO), Status::Incomplete);
    assert_eq!(v.error().unwrap().code, Code::FileExtent);
    assert_eq!(v.progress().retained_points, 7);
}
#[test]
fn real_cancel_and_schema_mismatch_no_false_completion() {
    let b = raw("two_events");
    let lines = b.split_inclusive(|c| *c == b'\n').collect::<Vec<_>>();
    let cut = lines[..7]
        .iter()
        .flat_map(|x| x.iter().copied())
        .collect::<Vec<_>>();
    let mut v = View::new(opt(1, 12, b.len()));
    assert_eq!(v.feed(&cut, &NO), Status::Reading);
    let actual = points(&v);
    assert_eq!(actual.len(), 1);
    assert_eq!(v.cancel(), Status::Cancelled);
    assert_eq!(v.error().unwrap().code, Code::Cancelled);
    assert_eq!(points(&v), actual);
    assert_eq!(v.feed(&b, &NO), Status::Cancelled);
    let legacy = include_bytes!("../validation/native-physics-viewer/rc.ndjson");
    let mut v = View::new(opt(0, 12, legacy.len()));
    assert_eq!(v.feed(legacy, &NO), Status::Invalid);
    assert_eq!(v.progress().retained_points, 0);
}
