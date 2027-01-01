//! Independent V: actual schema7 parent stream compared with exhaustive per-prefix bin oracle.
use ruat::{native_physics_preview::*, native_physics_series::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
type View = NativePhysicsOpenTimedPlanPreviewV1;
type Opt = NativePhysicsTimedPlanPreviewOptionsV1;
type Status = NativePhysicsTimedPlanPreviewStatusV1;
type Code = NativePhysicsTimedPlanPreviewErrorCodeV1;
type Point = NativePhysicsOpenTimedPlanPreviewPointV1;
type Base = NativePhysicsTimedPlanPreviewPointV1;
type Before = NativePhysicsTimedPlanPreviewBeforeV1;
type Method = NativePhysicsTimedPlanRecordedMethodV1;
type Frame = NativePhysicsOpenTimedPlanRecordedFrameDecoderV1;
type Event<'a> = NativePhysicsOpenTimedPlanRecordedEventV1<'a>;
fn raw(name: &str) -> Vec<u8> {
    std::fs::read(
        std::env::var_os("NV_SCHEMA7_V_CORPUS")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("validation/native-open-timed-plan-recorded-v/fixtures")
            })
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
fn prior(p: Base) -> Before {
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
            let s = p.point.state;
            let event_before = if s.method == Method::Event {
                let prev = *out.last().unwrap();
                assert_eq!(prev.point.ordinal + 1, s.ordinal);
                assert_eq!(prev.point.time_bits, s.time_bits);
                assert_eq!(Some(prev.point.lineage), s.predecessor);
                assert_ne!(prev.point.drive_owner_ids, s.drive_owner_ids);
                Some(prior(prev.point))
            } else {
                None
            };
            out.push(Point {
                point: Base {
                    ordinal: s.ordinal,
                    time_bits: s.time_bits,
                    index: p.point.index,
                    unit: p.point.unit,
                    value_bits: p.point.value_bits,
                    method: s.method,
                    lineage: s.lineage,
                    predecessor: s.predecessor,
                    older_lineage: s.older_lineage,
                    x_owner_id: s.x_owner_id,
                    drive_owner_ids: s.drive_owner_ids,
                    h_bits: s.h_bits,
                    event_before,
                },
                proof: p.proof,
                event_before_proof: if s.method == Method::Event {
                    Some(out.last().unwrap().proof)
                } else {
                    None
                },
            });
        }
    }
    d.finish().unwrap();
    (d, out)
}
fn event(p: Point) -> bool {
    p.point.method == Method::Event
}
fn points(v: &View) -> Vec<Point> {
    (0..v.progress().retained_points)
        .map(|i| v.point(i).unwrap())
        .collect()
}
fn representatives(full: &[Point], shift: u8) -> Vec<Point> {
    let bin = |p: Point| {
        if shift == 64 {
            0
        } else {
            p.point.ordinal >> shift
        }
    };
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
                let x = f64::from_bits(p.point.value_bits);
                if x < f64::from_bits(min.point.value_bits) {
                    min = *p;
                }
                if x > f64::from_bits(max.point.value_bits) {
                    max = *p;
                }
            }
            out.extend([a[0], *a.last().unwrap(), min, max]);
        }
        start = end;
    }
    out.sort_by_key(|p| p.point.ordinal);
    out.dedup_by_key(|p| p.point.ordinal);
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
        p.capacity_bytes >= u64::from(budget) * std::mem::size_of::<Point>() as u64
            && p.capacity_bytes <= 1 << 20
    );
    assert!(v.error().is_none());
    assert!(v.point(p.retained_points).is_none());
    for x in expected {
        if event(x) {
            let q = full[(x.point.ordinal - 1) as usize];
            assert_eq!(x.point.event_before, Some(prior(q.point)));
            assert_eq!(x.event_before_proof, Some(q.proof));
        } else {
            assert_eq!(x.point.event_before, None);
            assert_eq!(x.event_before_proof, None);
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
fn actual_open_recordings_and_fragments() {
    for (name, index) in [
        ("fixed_two_v-0-2", 0),
        ("fixed_two_v-0-2", 1),
        ("pure_g-0-1", 0),
        ("positive_text5-0-1", 0),
        ("floating-0-1", 0),
        ("singular-0-1", 0),
        ("unproven-0-2", 1),
        ("scale_100k-31-65", 31),
        ("scale_100k-31-65", 95),
        ("scale_100k-99999-1", 99999),
    ] {
        valid(name, index, 8, 65536);
        valid(name, index, 9, 7);
    }
}
#[test]
fn actual_long_open_two_lane_extrema_and_discarded_before() {
    let b = raw("open_long");
    let (_, full) = reference(&b, 1);
    assert_eq!(full.len(), 49);
    assert_eq!(full.iter().filter(|x| event(**x)).count(), 24);
    for i in [0, 1] {
        for budget in [8, 9, 16, 17, 49] {
            valid("open_long", i, budget, 65536);
        }
    }
    let (shift, kept) = sample(&full, 8);
    assert!(shift >= 2);
    assert!(
        kept.iter()
            .any(|x| event(*x) && !kept.iter().any(|q| q.point.ordinal + 1 == x.point.ordinal))
    );
}
#[test]
fn actual_partial_bad_proof_cancel_and_explicit_old_mode() {
    let b = raw("fixed_two_v-0-2");
    let (_, full) = reference(&b, 1);
    let lines = b.split_inclusive(|x| *x == b'\n').collect::<Vec<_>>();
    let prefix = lines[..6].concat();
    let mut v = View::new(opt(1, 8, prefix.len()));
    assert_eq!(v.feed(&prefix, &NO), Status::Reading);
    assert_eq!(v.finish(&NO), Status::Incomplete);
    assert_eq!(v.error().unwrap().code, Code::Incomplete);
    assert_eq!(points(&v), full[..1]);
    assert_eq!(v.progress().decoded.reported_accepted_prefix, 2);
    assert_eq!(v.progress().decoded.complete_prefix, 1);
    let mut v = View::new(opt(1, 8, b.len()));
    assert_eq!(v.feed(&prefix, &NO), Status::Reading);
    assert_eq!(v.cancel(), Status::Cancelled);
    assert_eq!(points(&v), full[..1]);
    let bad = String::from_utf8(b.clone()).unwrap().replacen(
        "\"rank\":\"singleton\"",
        "\"rank\":\"invalid\"",
        1,
    );
    let mut v = View::new(opt(1, 8, bad.len()));
    assert_eq!(v.feed(bad.as_bytes(), &NO), Status::Invalid);
    assert!(points(&v).is_empty());
    let old = raw("old_long");
    let mut v = View::new(opt(0, 8, old.len()));
    assert_eq!(v.feed(&old[..old.len().min(65536)], &NO), Status::Invalid);
    assert!(points(&v).is_empty());
    let mut v = NativePhysicsTimedPlanPreviewV1::new(opt(0, 8, b.len()));
    assert_eq!(v.feed(&b, &NO), Status::Invalid);
    assert_eq!(v.progress().retained_points, 0);
}
