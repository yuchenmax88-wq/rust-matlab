//! Independent N5a3b2d actual preview resource and before-witness proof.
use ruat::{native_physics_preview::*, native_physics_series::*};
use std::{
    collections::BTreeMap,
    sync::atomic::{AtomicBool, Ordering},
};
type P = NativePhysicsTimedPlanPreviewV1;
type O = NativePhysicsTimedPlanPreviewOptionsV1;
type Q = NativePhysicsTimedPlanPreviewPointV1;
type B = NativePhysicsTimedPlanPreviewBeforeV1;
type S = NativePhysicsTimedPlanPreviewStatusV1;
type C = NativePhysicsTimedPlanPreviewErrorCodeV1;
type E = NativePhysicsTimedPlanPreviewErrorV1;
type M = NativePhysicsPreviewModeV1;
type Method = NativePhysicsTimedPlanRecordedMethodV1;
type FD = NativePhysicsTimedPlanRecordedFrameDecoderV1;
static NO: AtomicBool = AtomicBool::new(false);
const FULL: &[u8] =
    include_bytes!("../validation/native-timed-plan-recorded-v/fixtures/full.ndjson");
const RANGE: &[u8] =
    include_bytes!("../validation/native-timed-plan-recorded-v/fixtures/range.ndjson");
const INIT: &[u8] =
    include_bytes!("../validation/native-timed-plan-recorded-v/fixtures/initial.ndjson");
const FAIL: &[u8] =
    include_bytes!("../validation/native-timed-plan-recorded-v/fixtures/failure.ndjson");
const EXT: &[u8] =
    include_bytes!("../validation/native-timed-plan-recorded-v/fixtures/exterior.ndjson");
const VAR: &[u8] =
    include_bytes!("../validation/native-timed-plan-recorded-v/fixtures/variable_bdf2.ndjson");
const SCALE: &[u8] = include_bytes!(
    "../validation/native-timed-plan-recorded-v/fixtures/connected_scale_range.ndjson"
);
const LONG: &[u8] = include_bytes!(
    "../validation/native-timed-plan-preview-r/fixtures/twentyfour_timed_events.ndjson"
);
const OLD: &[u8] =
    include_bytes!("../validation/native-event-plan-preview-r/fixtures/two_events.ndjson");
const LEGACY: &[u8] =
    include_bytes!("../validation/native-event-plan-preview-r/fixtures/rc.ndjson");
const REFINED: &[u8] =
    include_bytes!("../validation/native-event-plan-preview-r/fixtures/refined-rc.ndjson");
fn opts(x: &[u8], index: u64, budget: u32) -> O {
    O {
        index,
        point_budget: budget,
        file_bytes: x.len() as u64,
        input_bytes: x.len().max(1) as u64,
        viewport_bytes: u64::from(budget) * size_of::<Q>() as u64,
    }
}
fn err(code: C, offset: u64) -> E {
    E { code, offset }
}
fn lines(x: &[u8]) -> Vec<&[u8]> {
    x.split_inclusive(|b| *b == b'\n').collect()
}
fn actual(x: &[u8], index: u64) -> Vec<Q> {
    let mut d = FD::new(index);
    let mut all = Vec::new();
    let mut before = None;
    for l in lines(x) {
        if let Some(NativePhysicsTimedPlanRecordedEventV1::Point(p)) = d.consume_frame(l).unwrap() {
            let s = p.state;
            let event = s.method == Method::Event;
            let q = Q {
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
                event_before: if event { before } else { None },
            };
            if let Some(b) = q.event_before {
                assert_eq!(b.ordinal + 1, q.ordinal);
                assert_eq!(Some(b.lineage), q.predecessor);
                assert_eq!(b.time_bits, q.time_bits);
                assert_ne!(b.drive_owner_ids, q.drive_owner_ids);
            } else {
                assert!(!event);
            }
            before = Some(B {
                ordinal: q.ordinal,
                time_bits: q.time_bits,
                value_bits: q.value_bits,
                lineage: q.lineage,
                method: q.method,
                x_owner_id: q.x_owner_id,
                drive_owner_ids: q.drive_owner_ids,
            });
            all.push(q);
        }
    }
    d.finish().unwrap();
    all
}
fn kept(p: &P) -> Vec<Q> {
    let n = p.progress().retained_points;
    assert!(p.point(n).is_none());
    (0..n).map(|i| p.point(i).unwrap()).collect()
}
fn class(p: &Q) -> bool {
    p.method == Method::Event
}
fn oracle(points: &[Q], shift: u8) -> Vec<Q> {
    let mut bins = BTreeMap::<(u64, bool), Vec<Q>>::new();
    for p in points {
        let bin = if shift == 64 { 0 } else { p.ordinal >> shift };
        bins.entry((bin, class(p))).or_default().push(*p);
    }
    let mut out = Vec::new();
    for (_, v) in bins {
        let mut lo = v[0];
        let mut hi = v[0];
        for p in &v[1..] {
            if f64::from_bits(p.value_bits) < f64::from_bits(lo.value_bits) {
                lo = *p;
            }
            if f64::from_bits(p.value_bits) > f64::from_bits(hi.value_bits) {
                hi = *p;
            }
        }
        out.extend([v[0], *v.last().unwrap(), lo, hi]);
    }
    out.sort_unstable_by_key(|p| p.ordinal);
    out.dedup_by_key(|p| p.ordinal);
    out
}
fn verify(p: &P, all: &[Q], budget: u32) {
    let b = p.progress();
    let v = kept(p);
    assert!(b.bin_shift <= 64 && b.retained_points <= budget);
    assert_eq!(v, oracle(all, b.bin_shift));
    assert_eq!(b.delivered_points, all.len() as u64);
    assert_eq!(
        b.delivered_event_points,
        all.iter().filter(|p| class(p)).count() as u64
    );
    assert_eq!(
        b.delivered_ordinary_points + b.delivered_event_points,
        b.delivered_points
    );
    assert_eq!(
        b.sampled_event_points,
        v.iter().filter(|p| class(p)).count() as u32
    );
    assert_eq!(
        b.sampled_ordinary_points + b.sampled_event_points,
        b.retained_points
    );
    assert_eq!(
        v.iter().filter(|p| p.event_before.is_some()).count(),
        b.sampled_event_points as usize
    );
    assert_eq!(
        b.mode,
        if v.len() == all.len() {
            M::Exact
        } else {
            M::Extrema
        }
    );
}
fn feed_all(p: &mut P, x: &[u8]) {
    for c in x.chunks(65536) {
        assert_eq!(p.feed(c, &NO), S::Reading);
    }
}
#[test]
fn n5a3b2d_r_actual_fixed_metadata_and_no_duplicate_buffer() {
    assert_eq!(
        NATIVE_PHYSICS_TIMED_PLAN_PREVIEW_POINT_BYTES_V1,
        size_of::<Q>()
    );
    assert_eq!(
        NATIVE_PHYSICS_TIMED_PLAN_PREVIEW_INLINE_BYTES_V1,
        size_of::<P>()
    );
    let d = size_of::<NativePhysicsTimedPlanRecordedDecoderV1>();
    assert!(size_of::<P>() >= d + size_of::<Vec<Q>>());
    assert!(size_of::<P>() < d + 4096);
    let roles = NATIVE_PHYSICS_TIMED_PLAN_PREVIEW_METADATA_ROLES_V1;
    let base = NATIVE_PHYSICS_TIMED_PLAN_RECORDED_METADATA_ROLES_V1;
    assert_eq!(roles.len(), 4);
    assert!(roles[0] >= size_of::<P>());
    assert!(roles[1] >= size_of::<P>() + base[1] - d);
    assert!(roles[2] >= size_of::<P>() + base[2] - d + size_of::<Vec<Q>>());
    assert!(roles[3] >= size_of::<P>() + base[2] - d + 20 * size_of::<Q>());
    assert_eq!(
        NATIVE_PHYSICS_TIMED_PLAN_PREVIEW_METADATA_BYTES_V1,
        roles.into_iter().max().unwrap() as u64
    );
}
#[test]
fn n5a3b2d_r_actual_header_capacity_and_selection() {
    let h = lines(FULL)[0];
    let mut o = opts(FULL, 0, 8);
    o.viewport_bytes -= 1;
    let mut p = P::new(o);
    assert_eq!(p.status(), S::Reading);
    assert_eq!(p.progress().capacity_bytes, 0);
    assert_eq!(p.feed(h, &NO), S::Invalid);
    assert_eq!(p.error(), Some(err(C::ViewportLimit, 0)));
    let b = p.progress();
    assert_eq!(
        (
            b.decoded.frames,
            b.decoded.frame_bytes,
            b.delivered_events,
            b.received_bytes,
            b.buffered_bytes
        ),
        (1, h.len() as u64, 0, h.len() as u64, 0)
    );
    assert_eq!(
        (b.retained_points, b.capacity_bytes, b.mode),
        (0, 0, M::Unknown)
    );
    assert!(p.header().is_some());
    assert!(p.point(0).is_none());
    assert_eq!(p.cancel(), S::Invalid);
    assert_eq!(p.finish(&NO), S::Invalid);
    assert_eq!(p.progress(), b);
    let mut p = P::new(opts(RANGE, 0, 8));
    assert_eq!(p.feed(lines(RANGE)[0], &NO), S::Invalid);
    assert_eq!(p.error(), Some(err(C::Selection, 0)));
    assert!(p.header().is_none());
    assert_eq!(p.progress().capacity_bytes, 0);
    let mut p = P::new(opts(FULL, 0, 8));
    let malformed = std::str::from_utf8(h).unwrap().replacen(
        "\"kind\":\"header\"",
        "\"schema\":6,\"kind\":\"header\"",
        1,
    );
    assert_eq!(p.feed(malformed.as_bytes(), &NO), S::Invalid);
    assert_eq!(p.error(), Some(err(C::FrameSyntax, 0)));
    assert_eq!(p.progress().capacity_bytes, 0);
    assert!(p.header().is_none());
}
#[test]
fn n5a3b2d_r_actual_long_bounded_bins_and_before_witnesses() {
    for index in [0, 4] {
        let all = actual(LONG, index);
        assert_eq!(all.len(), 49);
        assert_eq!(all.iter().filter(|p| class(p)).count(), 24);
        for budget in [8, 9, 13, 32, 49] {
            let mut p = P::new(opts(LONG, index, budget));
            let mut shift = 0;
            let mut cap = 0;
            for chunk in LONG.chunks(1024) {
                assert_eq!(p.feed(chunk, &NO), S::Reading);
                let b = p.progress();
                assert!(b.bin_shift >= shift);
                shift = b.bin_shift;
                if b.capacity_bytes != 0 {
                    assert_eq!(b.capacity_bytes, u64::from(budget) * size_of::<Q>() as u64);
                    if cap == 0 {
                        cap = b.capacity_bytes;
                    } else {
                        assert_eq!(b.capacity_bytes, cap);
                    }
                    verify(&p, &all[..b.delivered_points as usize], budget);
                }
            }
            assert!(p.end().is_some());
            assert!(!p.progress().finished);
            assert_eq!(p.finish(&NO), S::CompleteRecorded);
            verify(&p, &all, budget);
            if budget == 8 {
                assert!(p.progress().mode == M::Extrema);
                let v = kept(&p);
                assert!(
                    v.iter()
                        .filter_map(|q| q.event_before)
                        .any(|b| !v.iter().any(|q| q.ordinal == b.ordinal)),
                    "actual lost ordinary predecessor witness retained"
                );
            }
        }
    }
}
#[test]
fn n5a3b2d_r_actual_extent_and_terminal_immutable() {
    let mut o = opts(FULL, 0, 8);
    o.point_budget = 7;
    let p = P::new(o);
    assert_eq!(p.error(), Some(err(C::InvalidOptions, 0)));
    assert_eq!(p.progress().capacity_bytes, 0);
    let mut o = opts(FULL, 0, 8);
    o.input_bytes -= 1;
    let p = P::new(o);
    assert_eq!(p.error(), Some(err(C::InputLimit, 0)));
    let mut o = opts(FULL, 0, 8);
    o.file_bytes -= 1;
    let mut p = P::new(o);
    assert_eq!(p.feed(FULL, &NO), S::Invalid);
    assert_eq!(p.error(), Some(err(C::FileExtent, 0)));
    assert_eq!(p.progress().received_bytes, 0);
    for direct in [true, false] {
        let mut p = P::new(opts(LONG, 0, 8));
        let b = p.progress();
        let s = if direct {
            p.feed(&LONG[..65537], &NO)
        } else {
            p.refuse_oversized_chunk(65537)
        };
        assert_eq!(s, S::Invalid);
        assert_eq!(p.error(), Some(err(C::FrameExtent, 0)));
        assert_eq!(p.progress(), b);
    }
    let mut p = P::new(opts(FULL, 0, 8));
    let flag = AtomicBool::new(true);
    assert_eq!(p.feed(FULL, &flag), S::Cancelled);
    let b = p.progress();
    assert_eq!(p.error(), Some(err(C::Cancelled, 0)));
    flag.store(false, Ordering::SeqCst);
    assert_eq!(p.feed(FULL, &flag), S::Cancelled);
    assert_eq!(p.finish(&flag), S::Cancelled);
    assert_eq!(p.progress(), b);
    let mut o = opts(INIT, 0, 8);
    o.file_bytes += 1;
    o.input_bytes += 1;
    let mut p = P::new(o);
    feed_all(&mut p, INIT);
    assert!(p.end().is_some());
    let b = p.progress();
    assert!(b.decoded.ended && !b.finished);
    assert_eq!(p.finish(&NO), S::Incomplete);
    assert_eq!(p.error(), Some(err(C::FileExtent, b.decoded.frame_bytes)));
    assert_eq!(p.progress(), b);
    let mut x = INIT.to_vec();
    x.push(b'x');
    let mut p = P::new(opts(&x, 0, 8));
    assert_eq!(p.feed(&x, &NO), S::Invalid);
    assert_eq!(p.error(), Some(err(C::Protocol, INIT.len() as u64)));
    assert_eq!(p.progress().delivered_points, 1);
    assert!(!p.progress().finished);
}
#[test]
fn n5a3b2d_r_actual_partial_unselected_error_and_cancel() {
    let l = lines(SCALE);
    let h = std::str::from_utf8(l[0]).unwrap();
    assert!(h.contains("\"observe_start\":99967,\"observe_count\":33"));
    let mut p = P::new(opts(SCALE, 99967, 8));
    for line in &l[..3] {
        assert_eq!(p.feed(line, &NO), S::Reading);
    }
    let b = p.progress();
    assert_eq!(
        (
            b.decoded.observations_in_active,
            b.decoded.reported_accepted_prefix,
            b.decoded.complete_prefix,
            b.delivered_points,
            b.retained_points
        ),
        (32, 1, 0, 0, 0)
    );
    let s = std::str::from_utf8(l[3]).unwrap();
    let bad = s.replacen(
        "\"bits\":\"4000000000000000\"",
        "\"bits\":\"3ff0000000000000\"",
        1,
    );
    assert_ne!(bad, s);
    assert_eq!(p.feed(bad.as_bytes(), &NO), S::Invalid);
    assert_eq!(p.error(), Some(err(C::Value, b.decoded.frame_bytes)));
    let a = p.progress();
    assert_eq!(a.decoded, b.decoded);
    assert_eq!(a.delivered_events, b.delivered_events);
    assert_eq!(a.capacity_bytes, b.capacity_bytes);
    assert!(p.point(0).is_none());
    let l = lines(FULL);
    let mut p = P::new(opts(FULL, 0, 8));
    for line in &l[..9] {
        assert_eq!(p.feed(line, &NO), S::Reading);
    }
    let b = p.progress();
    assert_eq!(
        (
            b.decoded.reported_accepted_prefix,
            b.decoded.complete_prefix,
            b.decoded.reported_event_prefix,
            b.decoded.complete_event_prefix,
            b.delivered_points
        ),
        (3, 2, 1, 0, 2)
    );
    let v = kept(&p);
    assert_eq!(p.cancel(), S::Cancelled);
    assert_eq!(p.error(), Some(err(C::Cancelled, b.decoded.frame_bytes)));
    assert_eq!(p.progress(), b);
    assert_eq!(kept(&p), v);
    let part = &FULL[..FULL.len() - 1];
    let mut p = P::new(opts(part, 0, 8));
    feed_all(&mut p, part);
    let b = p.progress();
    let v = kept(&p);
    assert_eq!(p.finish(&NO), S::Incomplete);
    assert_eq!(p.error(), Some(err(C::Incomplete, b.decoded.frame_bytes)));
    assert_eq!(kept(&p), v);
}
#[test]
fn n5a3b2d_r_actual_all_carriers_and_old_modes() {
    for (x, index, status) in [
        (FULL, 0, S::CompleteRecorded),
        (RANGE, 4, S::CompleteRecorded),
        (INIT, 0, S::CompleteRecorded),
        (FAIL, 0, S::ErrorRecorded),
        (EXT, 0, S::ErrorRecorded),
        (VAR, 0, S::CompleteRecorded),
        (SCALE, 99967, S::CompleteRecorded),
    ] {
        let all = actual(x, index);
        let mut p = P::new(opts(x, index, 8));
        feed_all(&mut p, x);
        let b = p.progress();
        assert!(b.decoded.ended && !b.finished);
        assert_eq!(b.received_bytes, x.len() as u64);
        assert_eq!(b.decoded.frame_bytes, b.received_bytes);
        assert_eq!(p.finish(&NO), status);
        assert!(p.error().is_none());
        assert!(p.progress().finished);
        verify(&p, &all, 8);
        let b = p.progress();
        assert_eq!(p.cancel(), status);
        assert_eq!(p.feed(b"x", &NO), status);
        assert_eq!(p.progress(), b);
    }
    for x in [OLD, LEGACY, REFINED] {
        let mut p = P::new(opts(x, 0, 8));
        for c in x.chunks(65536) {
            if p.feed(c, &NO) != S::Reading {
                break;
            }
        }
        assert_eq!(p.status(), S::Invalid);
        assert_eq!(p.progress().capacity_bytes, 0);
    }
    let mut old = NativePhysicsEventPlanPreviewV1::new(NativePhysicsEventPlanPreviewOptionsV1 {
        index: 0,
        point_budget: 12,
        file_bytes: OLD.len() as u64,
        input_bytes: OLD.len() as u64,
        viewport_bytes: 12 * size_of::<NativePhysicsEventPlanRecordedPointV1>() as u64,
    });
    for c in OLD.chunks(65536) {
        assert_eq!(
            old.feed(c, &NO),
            NativePhysicsEventPlanPreviewStatusV1::Reading
        );
    }
    assert_eq!(
        old.finish(&NO),
        NativePhysicsEventPlanPreviewStatusV1::CompleteRecorded
    );
}
