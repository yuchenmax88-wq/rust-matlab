//! Independent V: actual schema8 parent stream compared with exhaustive per-prefix bin oracle.
use ruat::{native_physics_preview::*, native_physics_series::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
type View = NativePhysicsGeneralTimedPlanPreviewV1;
type Opt = NativePhysicsTimedPlanPreviewOptionsV1;
type Status = NativePhysicsTimedPlanPreviewStatusV1;
type Point = NativePhysicsGeneralTimedPlanPreviewPointV1;
type Base = NativePhysicsTimedPlanPreviewPointV1;
type Before = NativePhysicsTimedPlanPreviewBeforeV1;
type Method = NativePhysicsTimedPlanRecordedMethodV1;
type Frame = NativePhysicsGeneralTimedPlanRecordedFrameDecoderV1;
type Event<'a> = NativePhysicsGeneralTimedPlanRecordedEventV1<'a>;
fn raw(name: &str) -> Vec<u8> {
    std::fs::read(
        std::env::var_os("NV_SCHEMA8_VIEW_V_CORPUS")
            .filter(|_| name == "general_long")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("validation/native-general-timed-plan-preview-v/fixtures")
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
        if let Some(Event::Point {
            point: decoded,
            proof,
        }) = d.consume_frame(line).unwrap()
        {
            let s = decoded.state;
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
                    index: decoded.index,
                    unit: decoded.unit,
                    value_bits: decoded.value_bits,
                    method: s.method,
                    lineage: s.lineage,
                    predecessor: s.predecessor,
                    older_lineage: s.older_lineage,
                    x_owner_id: s.x_owner_id,
                    drive_owner_ids: s.drive_owner_ids,
                    h_bits: s.h_bits,
                    event_before,
                },
                proof,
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
    (0..v.progress().common.retained_points)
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
fn valid(name: &str, index: u64, budget: u32) {
    let b = raw(name);
    let (d, full) = reference(&b, index);
    let mut v = View::new(opt(index, budget, b.len()));
    let mut completed = 0;
    for line in b.split_inclusive(|x| *x == b'\n') {
        for chunk in line.chunks(127) {
            assert_eq!(v.feed(chunk, &NO), Status::Reading, "{name}");
        }
        if line
            .windows(b"\"kind\":\"linear_proof\"".len())
            .any(|x| x == b"\"kind\":\"linear_proof\"")
        {
            assert!(v.active_proof_ref().is_some());
            assert_eq!(v.progress().common.delivered_points, completed as u64);
        }
        if line
            .windows(b"\"kind\":\"state_end\"".len())
            .any(|x| x == b"\"kind\":\"state_end\"")
        {
            completed += 1;
            let (shift, expected) = sample(&full[..completed], budget);
            assert_eq!(points(&v), expected);
            assert_eq!(v.progress().common.bin_shift, shift);
            assert!(v.active_proof_ref().is_none());
            assert_eq!(v.last_proof_ref(), Some(&full[completed - 1].proof));
        }
    }
    assert_eq!(completed, full.len());
    assert_eq!(v.linear_policy_ref(), d.linear_policy_ref());
    assert_eq!(v.failure_prefix_ref(), d.failure_prefix_ref());
    assert_eq!(v.failure_active_ref(), d.failure_active_ref());
    assert_eq!(v.failure_detail_ref(), d.failure_detail_ref());
    assert_eq!(v.failure(), d.failure());
    assert_eq!(v.end(), d.end());
    let status = if d.failure().is_some() {
        Status::ErrorRecorded
    } else {
        Status::CompleteRecorded
    };
    assert_eq!(v.finish(&NO), status);
    let p = v.progress();
    let q = points(&v);
    assert_eq!(p.proof_frames, full.len() as u64);
    assert!(p.common.finished && p.common.decoded.ended);
    assert_eq!(p.common.received_bytes, b.len() as u64);
    assert_eq!(v.cancel(), status);
    assert_eq!(v.progress(), p);
    assert_eq!(points(&v), q);
}
#[test]
fn actual_general_recorded_proof_prefixes() {
    for (n, i) in [
        ("coupled-0-2-certified-pivots-none-exact-componentwise", 0),
        ("coupled-1-1-signed-zero-policy", 1),
        ("event_fill-0-4", 0),
        ("exact_solve_refusal-0-1", 0),
        ("uncertified-0-2", 0),
        ("singular-0-1", 0),
        ("floating-0-1", 0),
        ("exterior-0-1", 0),
        ("scale-31-65", 31),
        ("scale-99999-1", 99999),
    ] {
        valid(n, i, 8);
    }
}
#[test]
#[ignore = "requires actual generated long Text6 recording"]
fn actual_general_long_compaction() {
    for i in [0, 1] {
        for budget in [8, 9, 16, 49] {
            valid("general_long", i, budget);
        }
    }
}
