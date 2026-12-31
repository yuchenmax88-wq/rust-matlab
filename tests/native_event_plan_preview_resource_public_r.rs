//! N4d3d independent pre-code actual preview resource/negative proof.
//! All successful file inputs are actual published producer records.
use ruat::{native_physics_preview::*, native_physics_series::*};
use std::{
    collections::BTreeMap,
    mem::size_of,
    sync::atomic::{AtomicBool, Ordering},
};
type P = NativePhysicsEventPlanPreviewV1;
type O = NativePhysicsEventPlanPreviewOptionsV1;
type S = NativePhysicsEventPlanPreviewStatusV1;
type E = NativePhysicsEventPlanPreviewErrorV1;
type C = NativePhysicsEventPlanPreviewErrorCodeV1;
type Q = NativePhysicsEventPlanRecordedPointV1;
type R = NativePhysicsEventPlanRecordedRoleV1;
type M = NativePhysicsPreviewModeV1;
type FD = NativePhysicsEventPlanRecordedFrameDecoderV1;
static NO: AtomicBool = AtomicBool::new(false);
const TWO: &[u8] =
    include_bytes!("../validation/native-event-plan-preview-r/fixtures/two_events.ndjson");
const EMPTY: &[u8] =
    include_bytes!("../validation/native-event-plan-preview-r/fixtures/empty.ndjson");
const MULTI: &[u8] =
    include_bytes!("../validation/native-event-plan-preview-r/fixtures/multichunk.ndjson");
const RANGE: &[u8] =
    include_bytes!("../validation/native-event-plan-preview-r/fixtures/multichunk_range.ndjson");
const PENDING: &[u8] =
    include_bytes!("../validation/native-event-plan-preview-r/fixtures/pending.ndjson");
const STOPPED: &[u8] =
    include_bytes!("../validation/native-event-plan-preview-r/fixtures/early_finished.ndjson");
const INCOMPATIBLE: &[u8] =
    include_bytes!("../validation/native-event-plan-preview-r/fixtures/incompatible.ndjson");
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
fn actual_points(x: &[u8], index: u64) -> Vec<Q> {
    let mut d = FD::new(index);
    let mut points = Vec::new();
    for l in lines(x) {
        if let Some(NativePhysicsEventPlanRecordedEventV1::Point(p)) = d.consume_frame(l).unwrap() {
            points.push(p);
        }
    }
    d.finish().unwrap();
    points
}
fn stored(p: &P) -> Vec<Q> {
    let n = p.progress().retained_points;
    assert!(p.point(n).is_none());
    (0..n).map(|i| p.point(i).unwrap()).collect()
}
fn class(q: &Q) -> u8 {
    match q.state.role {
        R::Initial | R::Midpoint | R::Fine => 0,
        R::RetainedMidpoint | R::RetainedFine => 1,
        R::Event => 2,
    }
}
fn oracle(points: &[Q], shift: u8) -> Vec<Q> {
    let mut bins: BTreeMap<(u64, u8), Vec<Q>> = BTreeMap::new();
    for q in points {
        let bin = if shift == 64 {
            0
        } else {
            q.state.ordinal >> shift
        };
        bins.entry((bin, class(q))).or_default().push(*q);
    }
    let mut out = Vec::new();
    for (_, q) in bins {
        let mut lo = q[0];
        let mut hi = q[0];
        for p in &q[1..] {
            if f64::from_bits(p.value_bits) < f64::from_bits(lo.value_bits) {
                lo = *p;
            }
            if f64::from_bits(p.value_bits) > f64::from_bits(hi.value_bits) {
                hi = *p;
            }
        }
        out.extend([q[0], *q.last().unwrap(), lo, hi]);
    }
    out.sort_unstable_by_key(|p| p.state.ordinal);
    out.dedup_by_key(|p| p.state.ordinal);
    out
}
fn feed_all(p: &mut P, x: &[u8]) {
    for c in x.chunks(65536) {
        assert_eq!(p.feed(c, &NO), S::Reading);
    }
}
fn verify_counts(p: &P, all: &[Q], budget: u32) {
    let x = p.progress();
    let kept = stored(p);
    assert!(x.bin_shift <= 64 && x.retained_points <= budget);
    assert_eq!(x.retained_points, kept.len() as u32);
    let n = |c| all.iter().filter(|q| class(q) == c).count() as u64;
    let k = |c| kept.iter().filter(|q| class(q) == c).count() as u32;
    assert_eq!(
        (
            x.delivered_ordinary_points,
            x.delivered_candidate_points,
            x.delivered_event_points
        ),
        (n(0), n(1), n(2))
    );
    assert_eq!(
        (
            x.sampled_ordinary_points,
            x.sampled_candidate_points,
            x.sampled_event_points
        ),
        (k(0), k(1), k(2))
    );
    assert_eq!(kept, oracle(all, x.bin_shift));
    assert_eq!(
        x.mode,
        if kept.len() == all.len() {
            M::Exact
        } else {
            M::Extrema
        }
    );
}
#[test]
fn n4d3d_r_actual_fixed_decoder_and_viewport_roles() {
    assert_eq!(
        NATIVE_PHYSICS_EVENT_PLAN_PREVIEW_POINT_BYTES_V1,
        size_of::<Q>()
    );
    assert_eq!(
        NATIVE_PHYSICS_EVENT_PLAN_PREVIEW_INLINE_BYTES_V1,
        size_of::<P>()
    );
    let d = size_of::<NativePhysicsEventPlanRecordedDecoderV1>();
    assert!(size_of::<P>() >= d + size_of::<Vec<Q>>());
    assert!(
        size_of::<P>() < d + 4096,
        "must not duplicate decoder's frame array"
    );
    let r = NATIVE_PHYSICS_EVENT_PLAN_PREVIEW_METADATA_ROLES_V1;
    let base = NATIVE_PHYSICS_EVENT_PLAN_RECORDED_METADATA_ROLES_V1;
    assert_eq!(r.len(), 4);
    assert!(r[0] >= size_of::<P>());
    assert!(r[1] >= size_of::<P>() + base[1] - d);
    assert!(r[2] >= size_of::<P>() + base[2] - d + size_of::<Vec<Q>>());
    assert!(r[3] >= size_of::<P>() + base[2] - d + 24 * size_of::<Q>());
    assert_eq!(
        NATIVE_PHYSICS_EVENT_PLAN_PREVIEW_METADATA_BYTES_V1,
        r.into_iter().max().unwrap() as u64
    );
}
#[test]
fn n4d3d_r_actual_header_capacity_one_byte_short_and_malformed_no_allocation() {
    let h = lines(TWO)[0];
    let mut o = opts(TWO, 0, 12);
    o.viewport_bytes -= 1;
    let mut p = P::new(o);
    assert_eq!(p.status(), S::Reading);
    assert_eq!(p.progress().capacity_bytes, 0);
    assert_eq!(p.feed(h, &NO), S::Invalid);
    assert_eq!(p.error(), Some(err(C::ViewportLimit, 0)));
    let q = p.progress();
    assert_eq!(
        (
            q.decoded.frames,
            q.decoded.frame_bytes,
            q.decoded.complete_prefix,
            q.delivered_events,
            q.received_bytes,
            q.buffered_bytes
        ),
        (1, h.len() as u64, 0, 0, h.len() as u64, 0)
    );
    assert_eq!(
        (q.retained_points, q.capacity_bytes, q.mode),
        (0, 0, M::Unknown)
    );
    assert!(p.point(0).is_none());
    assert!(p.header().is_some());
    assert!(p.end().is_none());
    assert_eq!(p.feed(TWO, &NO), S::Invalid);
    assert_eq!(p.finish(&NO), S::Invalid);
    assert_eq!(p.cancel(), S::Invalid);
    assert_eq!(p.progress(), q);
    let mut p = P::new(opts(TWO, 0, 12));
    let malformed = std::str::from_utf8(h).unwrap().replacen(
        "\"kind\":\"header\"",
        "\"schema\":5,\"kind\":\"header\"",
        1,
    );
    assert_eq!(p.feed(malformed.as_bytes(), &NO), S::Invalid);
    assert_eq!(p.error(), Some(err(C::FrameSyntax, 0)));
    assert_eq!(
        (
            p.progress().decoded.frames,
            p.progress().delivered_events,
            p.progress().capacity_bytes
        ),
        (0, 0, 0)
    );
    assert!(p.header().is_none());
    let mut p = P::new(opts(TWO, 0, 12));
    assert_eq!(p.feed(h, &NO), S::Reading);
    let b = p.progress();
    assert_eq!(b.capacity_bytes, 12 * size_of::<Q>() as u64);
    assert_eq!(b.delivered_events, 1);
    assert_eq!(b.mode, M::Exact);
    for l in lines(TWO).iter().skip(1) {
        assert_eq!(p.feed(l, &NO), S::Reading);
        assert_eq!(p.progress().capacity_bytes, b.capacity_bytes);
    }
    assert_eq!(p.finish(&NO), S::CompleteRecorded);
    verify_counts(&p, &actual_points(TWO, 0), 12);
}
#[test]
fn n4d3d_r_actual_extent_limits_and_cancel_sticky() {
    let mut o = opts(TWO, 0, 12);
    o.point_budget = 11;
    let p = P::new(o);
    assert_eq!(p.status(), S::Invalid);
    assert_eq!(p.error(), Some(err(C::InvalidOptions, 0)));
    assert_eq!(p.progress().capacity_bytes, 0);
    let mut o = opts(TWO, 0, 12);
    o.input_bytes -= 1;
    let p = P::new(o);
    assert_eq!(p.status(), S::Invalid);
    assert_eq!(p.error(), Some(err(C::InputLimit, 0)));
    let mut o = opts(TWO, 0, 12);
    o.file_bytes -= 1;
    let mut p = P::new(o);
    assert_eq!(p.feed(TWO, &NO), S::Invalid);
    assert_eq!(p.error(), Some(err(C::FileExtent, 0)));
    assert_eq!(p.progress().received_bytes, 0);
    let mut p = P::new(opts(MULTI, 0, 12));
    let b = p.progress();
    assert_eq!(p.feed(&MULTI[..65537], &NO), S::Invalid);
    assert_eq!(p.error(), Some(err(C::FrameExtent, 0)));
    assert_eq!(p.progress(), b);
    let mut p = P::new(opts(MULTI, 0, 12));
    assert_eq!(p.refuse_oversized_chunk(65537), S::Invalid);
    assert_eq!(p.error(), Some(err(C::FrameExtent, 0)));
    let mut p = P::new(opts(TWO, 0, 12));
    let flag = AtomicBool::new(true);
    assert_eq!(p.feed(TWO, &flag), S::Cancelled);
    let b = p.progress();
    assert_eq!(b.received_bytes, 0);
    assert_eq!(p.error(), Some(err(C::Cancelled, 0)));
    flag.store(false, Ordering::SeqCst);
    assert_eq!(p.feed(TWO, &flag), S::Cancelled);
    assert_eq!(p.finish(&flag), S::Cancelled);
    assert_eq!(p.progress(), b);
    let mut p = P::new(opts(TWO, 0, 12));
    let l = lines(TWO);
    for line in &l[..4] {
        assert_eq!(p.feed(line, &NO), S::Reading);
    }
    let b = p.progress();
    assert_eq!(b.decoded.complete_prefix, 1);
    let kept = stored(&p);
    assert_eq!(p.cancel(), S::Cancelled);
    assert_eq!(p.error(), Some(err(C::Cancelled, b.decoded.frame_bytes)));
    assert_eq!(p.progress(), b);
    assert_eq!(stored(&p), kept);
    let mut o = opts(EMPTY, 0, 12);
    o.file_bytes += 1;
    o.input_bytes += 1;
    let mut p = P::new(o);
    feed_all(&mut p, EMPTY);
    assert!(p.end().is_some());
    assert_eq!(p.status(), S::Reading);
    let b = p.progress();
    assert!(b.decoded.ended && !b.finished);
    assert_eq!(p.finish(&NO), S::Incomplete);
    assert_eq!(p.error(), Some(err(C::FileExtent, b.decoded.frame_bytes)));
    assert_eq!(p.progress(), b);
    let mut x = EMPTY.to_vec();
    x.push(b'x');
    let mut p = P::new(opts(&x, 0, 12));
    assert_eq!(p.feed(&x, &NO), S::Invalid);
    assert_eq!(p.error(), Some(err(C::Protocol, EMPTY.len() as u64)));
    assert!(p.end().is_some());
    assert!(!p.progress().finished);
    assert_eq!(p.progress().decoded.complete_prefix, 1);
}
#[test]
fn n4d3d_r_actual_unselected_bad_chunk_partial_and_legacy_mode_isolation() {
    let l = lines(MULTI);
    let mut p = P::new(opts(MULTI, 0, 12));
    for line in &l[..3] {
        assert_eq!(p.feed(line, &NO), S::Reading);
    }
    let b = p.progress();
    assert_eq!(b.decoded.observations_in_active, 32);
    assert_eq!(b.retained_points, 0);
    let bad = std::str::from_utf8(l[3]).unwrap().replacen(
        "\"bits\":\"4000000000000000\"",
        "\"bits\":\"0000000000000000\"",
        1,
    );
    assert_eq!(p.feed(bad.as_bytes(), &NO), S::Invalid);
    assert_eq!(p.error(), Some(err(C::Value, b.decoded.frame_bytes)));
    let a = p.progress();
    assert_eq!(a.decoded, b.decoded);
    assert_eq!(a.delivered_events, b.delivered_events);
    assert_eq!(a.capacity_bytes, b.capacity_bytes);
    assert!(p.point(0).is_none());
    let mut p = P::new(opts(TWO, 0, 12));
    let partial = &TWO[..TWO.len() - 1];
    assert_eq!(p.feed(partial, &NO), S::Reading);
    let b = p.progress();
    let kept = stored(&p);
    assert_eq!(b.decoded.complete_prefix, 7);
    assert_eq!(p.finish(&NO), S::Incomplete);
    assert_eq!(p.error(), Some(err(C::FileExtent, b.decoded.frame_bytes)));
    assert_eq!(stored(&p), kept);
    for x in [LEGACY, REFINED] {
        let mut new = P::new(opts(x, 0, 12));
        assert_eq!(new.feed(x, &NO), S::Invalid);
        assert_eq!(new.progress().capacity_bytes, 0);
        let mut old = NativePhysicsRecordedPreviewV2::new(NativePhysicsPreviewOptionsV1 {
            index: 0,
            point_budget: 32,
            file_bytes: x.len() as u64,
            input_bytes: x.len() as u64,
            viewport_bytes: 32 * size_of::<NativePhysicsSeriesPointV1>() as u64,
        });
        for c in x.chunks(65536) {
            assert_eq!(old.feed(c), NativePhysicsPreviewStatusV1::Reading);
        }
        assert_eq!(old.finish(), NativePhysicsPreviewStatusV1::CompleteRecorded);
    }
    let mut old = NativePhysicsRecordedPreviewV2::new(NativePhysicsPreviewOptionsV1 {
        index: 0,
        point_budget: 32,
        file_bytes: TWO.len() as u64,
        input_bytes: TWO.len() as u64,
        viewport_bytes: 32 * size_of::<NativePhysicsSeriesPointV1>() as u64,
    });
    assert_eq!(old.feed(TWO), NativePhysicsPreviewStatusV1::Invalid);
    assert_eq!(old.progress().capacity_bytes, 0);
}
#[test]
fn n4d3d_r_actual_small_multichunk_and_recorded_error_not_complete() {
    for (x, index, status) in [
        (EMPTY, 0, S::CompleteRecorded),
        (TWO, 0, S::CompleteRecorded),
        (MULTI, 95, S::CompleteRecorded),
        (RANGE, 64, S::CompleteRecorded),
        (PENDING, 0, S::ErrorRecorded),
        (STOPPED, 0, S::StoppedRecorded),
        (INCOMPATIBLE, 0, S::ErrorRecorded),
    ] {
        let all = actual_points(x, index);
        let mut p = P::new(opts(x, index, 12));
        feed_all(&mut p, x);
        let b = p.progress();
        assert!(b.decoded.ended && !b.finished);
        assert_eq!(b.received_bytes, x.len() as u64);
        assert_eq!(b.decoded.frame_bytes, x.len() as u64);
        assert_eq!(b.buffered_bytes, 0);
        assert_eq!(p.status(), S::Reading);
        assert_eq!(p.finish(&NO), status);
        assert!(p.progress().finished);
        assert!(p.error().is_none());
        verify_counts(&p, &all, 12);
        let b = p.progress();
        assert_eq!(p.cancel(), status);
        assert_eq!(p.feed(b"x", &NO), status);
        assert_eq!(p.progress(), b);
    }
}
#[test]
fn n4d3d_r_actual_truncated_extent_known_and_long_bounded_compaction() {
    let partial = &TWO[..TWO.len() - 1];
    let mut p = P::new(opts(partial, 0, 12));
    feed_all(&mut p, partial);
    let b = p.progress();
    let kept = stored(&p);
    assert_eq!(p.finish(&NO), S::Incomplete);
    assert_eq!(p.error(), Some(err(C::Incomplete, b.decoded.frame_bytes)));
    assert_eq!(stored(&p), kept);
    // Genuine published-parent executed 24-transition source. This actual
    // output fixture is supplied by the parent run, never synthesized.
    let x = include_bytes!(
        "../validation/native-event-plan-preview-r/fixtures/twentyfour_events.ndjson"
    );
    let all = actual_points(x, 0);
    assert_eq!(all.len(), 73);
    assert_eq!(all.iter().filter(|q| class(q) == 2).count(), 24);
    assert_eq!(all.iter().filter(|q| class(q) == 1).count(), 48);
    for budget in [12u32, 13, 32, 73] {
        let mut p = P::new(opts(x, 0, budget));
        let mut cap = None;
        let mut shift = 0;
        let mut delivered = 0u64;
        for chunk in x.chunks(1024) {
            assert_eq!(p.feed(chunk, &NO), S::Reading);
            let b = p.progress();
            if b.capacity_bytes != 0 {
                assert_eq!(b.capacity_bytes, u64::from(budget) * size_of::<Q>() as u64);
                if let Some(c) = cap {
                    assert_eq!(b.capacity_bytes, c);
                } else {
                    cap = Some(b.capacity_bytes);
                }
            }
            assert!(b.bin_shift >= shift);
            shift = b.bin_shift;
            let n = b.delivered_ordinary_points
                + b.delivered_candidate_points
                + b.delivered_event_points;
            assert!(n >= delivered);
            delivered = n;
            if n > 0 {
                verify_counts(&p, &all[..n as usize], budget);
            }
        }
        assert_eq!(p.finish(&NO), S::CompleteRecorded);
        verify_counts(&p, &all, budget);
        if budget < 73 {
            assert!(p.progress().bin_shift > 0);
            assert_eq!(p.progress().mode, M::Extrema);
        } else {
            assert_eq!(p.progress().mode, M::Exact);
        }
    }
}
