//! Independent V: actual schema6 parent stream compared with exhaustive per-prefix bin oracle.
use ruat::{native_physics_preview::*, native_physics_series::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
type View = NativePhysicsTimedPlanPreviewV1;
type Opt = NativePhysicsTimedPlanPreviewOptionsV1;
type Status = NativePhysicsTimedPlanPreviewStatusV1;
type Code = NativePhysicsTimedPlanPreviewErrorCodeV1;
type Point = NativePhysicsTimedPlanPreviewPointV1;
type Before = NativePhysicsTimedPlanPreviewBeforeV1;
type Method = NativePhysicsTimedPlanRecordedMethodV1;
type Frame = NativePhysicsTimedPlanRecordedFrameDecoderV1;
type Event<'a> = NativePhysicsTimedPlanRecordedEventV1<'a>;
fn raw(name: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("validation/native-timed-plan-preview-v/fixtures")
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
fn prior(p: Point) -> Before {
    Before {
        ordinal: p.ordinal,
        time_bits: p.time_bits,
        value_bits: p.value_bits,
        lineage: p.lineage,
        method: p.method,
        x_owner_id: p.x_owner_id,
        drive_owner_ids: p.drive_owner_ids,
    }
}
fn reference(b: &[u8], index: u64) -> (Frame, Vec<Point>) {
    let mut d = Frame::new(index);
    let mut out: Vec<Point> = Vec::new();
    for line in b.split_inclusive(|x| *x == b'\n') {
        if let Some(Event::Point(p)) = d.consume_frame(line).unwrap() {
            let s = p.state;
            let event_before = if s.method == Method::Event {
                let prev = *out.last().unwrap();
                assert_eq!(prev.ordinal + 1, s.ordinal);
                assert_eq!(prev.time_bits, s.time_bits);
                assert_eq!(Some(prev.lineage), s.predecessor);
                assert_ne!(prev.drive_owner_ids, s.drive_owner_ids);
                Some(prior(prev))
            } else {
                None
            };
            out.push(Point {
                ordinal: s.ordinal,
                time_bits: s.time_bits,
                index: p.index,
                unit: p.unit,
                value_bits: p.value_bits,
                method: s.method,
                lineage: s.lineage,
                predecessor: s.predecessor,
                older_lineage: s.older_lineage,
                x_owner_id: s.x_owner_id,
                drive_owner_ids: s.drive_owner_ids,
                h_bits: s.h_bits,
                event_before,
            });
        }
    }
    d.finish().unwrap();
    (d, out)
}
fn event(p: Point) -> bool {
    p.method == Method::Event
}
fn points(v: &View) -> Vec<Point> {
    (0..v.progress().retained_points)
        .map(|i| v.point(i).unwrap())
        .collect()
}
fn representatives(full: &[Point], shift: u8) -> Vec<Point> {
    let bin = |p: Point| if shift == 64 { 0 } else { p.ordinal >> shift };
    let mut out = Vec::new();
    let mut start = 0;
    while start < full.len() {
        let b = bin(full[start]);
        let end = full[start..]
            .iter()
            .position(|p| bin(*p) != b)
            .map_or(full.len(), |i| start + i);
        for lane in [false, true] {
            let a = full[start..end]
                .iter()
                .copied()
                .filter(|p| event(*p) == lane)
                .collect::<Vec<_>>();
            if a.is_empty() {
                continue;
            }
            let (mut min, mut max) = (a[0], a[0]);
            for p in &a {
                let x = f64::from_bits(p.value_bits);
                if x < f64::from_bits(min.value_bits) {
                    min = *p;
                }
                if x > f64::from_bits(max.value_bits) {
                    max = *p;
                }
            }
            out.extend([a[0], *a.last().unwrap(), min, max]);
        }
        start = end;
    }
    out.sort_by_key(|p| p.ordinal);
    out.dedup_by_key(|p| p.ordinal);
    out
}
fn sample(full: &[Point], budget: u32) -> (u8, Vec<Point>) {
    let mut shift = 0u8;
    let mut out = Vec::new();
    for end in 1..=full.len() {
        loop {
            out = representatives(&full[..end], shift);
            if out.len() <= budget as usize {
                break;
            }
            shift = shift.checked_add(1).unwrap();
            assert!(shift <= 64);
        }
    }
    (shift, out)
}
#[inline(never)]
fn compare(v: &View, d: &Frame, full: &[Point], budget: u32) {
    let p = v.progress();
    let (shift, expected) = sample(full, budget);
    assert_eq!(v.header(), d.header());
    assert_eq!(v.end(), d.end());
    assert_eq!(v.failure(), d.failure());
    assert_eq!(p.decoded, d.progress());
    assert_eq!(p.bin_shift, shift);
    assert_eq!(points(v), expected);
    assert_eq!(p.retained_points as usize, expected.len());
    assert_eq!(
        p.mode,
        if expected.len() == full.len() {
            NativePhysicsPreviewModeV1::Exact
        } else {
            NativePhysicsPreviewModeV1::Extrema
        }
    );
    let events = full.iter().filter(|x| event(**x)).count();
    let sampled = expected.iter().filter(|x| event(**x)).count();
    assert_eq!(p.delivered_event_points, events as u64);
    assert_eq!(p.delivered_ordinary_points, (full.len() - events) as u64);
    assert_eq!(p.sampled_event_points, sampled as u32);
    assert_eq!(p.sampled_ordinary_points, (expected.len() - sampled) as u32);
    assert_eq!(p.delivered_points, full.len() as u64);
    assert_eq!(
        p.delivered_events,
        2 + 2 * full.len() as u64 + u64::from(v.failure().is_some())
    );
    assert!(p.finished && p.decoded.ended);
    assert_eq!(p.received_bytes, p.decoded.frame_bytes);
    assert_eq!(p.buffered_bytes, 0);
    assert!(
        p.capacity_bytes
            >= u64::from(budget) * NATIVE_PHYSICS_TIMED_PLAN_PREVIEW_POINT_BYTES_V1 as u64
            && p.capacity_bytes <= 1 << 20
    );
    assert!(v.error().is_none());
    assert!(v.point(p.retained_points).is_none());
    for x in expected {
        if event(x) {
            let q = full[(x.ordinal - 1) as usize];
            assert_eq!(x.event_before, Some(prior(q)));
        } else {
            assert_eq!(x.event_before, None);
        }
    }
}
#[inline(never)]
fn valid(name: &str, index: u64, budget: u32, chunk: usize) {
    let b = raw(name);
    let (d, full) = reference(&b, index);
    let mut v = View::new(opt(index, budget, b.len()));
    assert_eq!(v.status(), Status::Reading);
    assert_eq!(v.progress().capacity_bytes, 0);
    for bytes in b.chunks(chunk) {
        assert_eq!(v.feed(bytes, &NO), Status::Reading, "{name}");
    }
    assert!(v.progress().decoded.ended);
    assert_eq!(v.status(), Status::Reading);
    let status = if d.failure().is_some() {
        Status::ErrorRecorded
    } else {
        Status::CompleteRecorded
    };
    assert_eq!(v.finish(&NO), status);
    compare(&v, &d, &full, budget);
    let p = v.progress();
    let q = points(&v);
    assert_eq!(v.feed(b"trailing", &NO), status);
    assert_eq!(v.cancel(), status);
    assert_eq!(v.finish(&NO), status);
    assert_eq!(v.progress(), p);
    assert_eq!(points(&v), q);
}
#[test]
fn real_full_range_initial_error_variable_and_scale() {
    for (name, start, count) in [
        ("full", 0, 6),
        ("range", 3, 3),
        ("initial", 0, 6),
        ("failure", 0, 3),
        ("variable_bdf2", 0, 6),
        ("exterior", 0, 6),
        ("connected_scale_range", 99967, 33),
    ] {
        for i in start..start + count {
            valid(name, i, 8, 65536);
        }
    }
    valid("full", 1, 9, 1);
    valid("failure", 0, 8, 7);
}
#[test]
fn real_long_two_class_extrema_and_true_before() {
    let b = raw("twentyfour_timed_events");
    let (_, full) = reference(&b, 0);
    assert_eq!(full.len(), 49);
    assert_eq!(full.iter().filter(|p| event(**p)).count(), 24);
    for i in [0, 1, 4, 5] {
        for budget in [8, 9, 16, 17, 49] {
            valid("twentyfour_timed_events", i, budget, 65536);
        }
    }
    let (shift, kept) = sample(&full, 8);
    assert!(shift >= 2);
    assert!(
        kept.iter()
            .any(|p| event(*p) && !kept.iter().any(|q| q.ordinal == p.ordinal - 1))
    );
}
#[test]
fn actual_partial_invalid_extent_and_cancel() {
    let b = raw("full");
    let (_, full) = reference(&b, 1);
    let frames = b.split_inclusive(|x| *x == b'\n').collect::<Vec<_>>();
    let cut = frames[..6].concat(); // first complete state + next StateBegin and observation; no second point
    let mut v = View::new(opt(1, 8, cut.len()));
    assert_eq!(v.feed(&cut, &NO), Status::Reading);
    assert_eq!(v.finish(&NO), Status::Incomplete);
    assert_eq!(v.error().unwrap().code, Code::Incomplete);
    assert_eq!(points(&v), full[..1]);
    assert_eq!(v.progress().decoded.reported_accepted_prefix, 2);
    assert_eq!(v.progress().decoded.complete_prefix, 1);
    let mut v = View::new(opt(1, 8, b.len()));
    assert_eq!(v.feed(&cut, &NO), Status::Reading);
    assert_eq!(v.cancel(), Status::Cancelled);
    assert_eq!(points(&v), full[..1]);
    let bad = String::from_utf8(b.clone()).unwrap().replacen(
        "\"ordinal\":1,\"first_index\":0,\"count\":6",
        "\"ordinal\":1,\"first_index\":1,\"count\":6",
        1,
    );
    let mut v = View::new(opt(1, 8, bad.len()));
    assert_eq!(v.feed(bad.as_bytes(), &NO), Status::Invalid);
    assert_eq!(v.error().unwrap().code, Code::Protocol);
    assert_eq!(points(&v), full[..1]);
    let mut v = View::new(opt(1, 8, b.len() + 1));
    assert_eq!(v.feed(&b, &NO), Status::Reading);
    assert_eq!(v.finish(&NO), Status::Incomplete);
    assert_eq!(v.error().unwrap().code, Code::FileExtent);
    assert_eq!(points(&v), full);
    let mut suffix = b.clone();
    suffix.push(b'x');
    let mut v = View::new(opt(1, 8, suffix.len()));
    assert_eq!(v.feed(&suffix, &NO), Status::Invalid);
    assert_eq!(points(&v), full);
}
