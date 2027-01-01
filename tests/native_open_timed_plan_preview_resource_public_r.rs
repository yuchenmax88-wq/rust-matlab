//! Independent R admission, retention and provenance tests for actual schema7 previews.
use ruat::{native_physics_preview::*, native_physics_series::*};
use std::sync::atomic::AtomicBool;
type P = NativePhysicsOpenTimedPlanPreviewV1;
type Q = NativePhysicsOpenTimedPlanPreviewPointV1;
type OP = NativePhysicsTimedPlanPreviewV1;
type OQ = NativePhysicsTimedPlanPreviewPointV1;
type B = NativePhysicsTimedPlanPreviewBeforeV1;
type O = NativePhysicsTimedPlanPreviewOptionsV1;
type S = NativePhysicsTimedPlanPreviewStatusV1;
type C = NativePhysicsTimedPlanPreviewErrorCodeV1;
type E = NativePhysicsTimedPlanPreviewErrorV1;
type D = NativePhysicsOpenTimedPlanRecordedDecoderV1;
type OD = NativePhysicsTimedPlanRecordedDecoderV1;
type Proof = NativePhysicsOpenTimedPlanRecordedProofV1;
type DE = NativePhysicsTimedPlanRecordedErrorV1;
type SP = NativePhysicsTimedPlanRecordedStreamProgressV1;
type H = NativePhysicsTimedPlanRecordedHeaderV1;
type DP = NativePhysicsTimedPlanRecordedPointV1;
#[allow(dead_code)]
struct OldSampler {
    options: O,
    points: Vec<OQ>,
    requested: usize,
    capacity_bytes: u64,
    shift: u8,
    delivered: [u64; 2],
    seen: u64,
    sampled: [u32; 2],
    last: Option<B>,
    failure: Option<C>,
}
#[allow(dead_code)]
struct OldPreview {
    options: O,
    decoder: Option<OD>,
    sampler: OldSampler,
    status: S,
    error: Option<E>,
}
#[allow(dead_code)]
struct OldBucket {
    bin: (),
    first: OQ,
    last: OQ,
    min: OQ,
    max: OQ,
}
#[allow(dead_code)]
struct OldGroup {
    lanes: [Option<OldBucket>; 2],
}
#[allow(dead_code)]
struct OldSamples {
    points: [Option<OQ>; 8],
    len: usize,
    counts: [u32; 2],
}
#[test]
fn g2_r_exact_old_layout_and_new_actual_roles() {
    assert_eq!(size_of::<OP>(), size_of::<OldPreview>());
    assert_eq!(align_of::<OP>(), align_of::<OldPreview>());
    assert_eq!(
        NATIVE_PHYSICS_TIMED_PLAN_PREVIEW_POINT_BYTES_V1,
        size_of::<OQ>()
    );
    let p = size_of::<OP>();
    let d = size_of::<OD>();
    let r = size_of::<&mut OP>() + size_of::<&[u8]>() + size_of::<&AtomicBool>();
    let roles = NATIVE_PHYSICS_TIMED_PLAN_RECORDED_METADATA_ROLES_V1;
    let stream = roles[1] - d;
    let delivery = roles[2] - d;
    let cb = size_of::<OldGroup>()
        + size_of::<OldSamples>()
        + 3 * size_of::<OQ>()
        + size_of::<DP>()
        + size_of::<B>()
        + size_of::<Option<B>>()
        + size_of::<[OQ; 4]>()
        + 3 * size_of::<[u32; 2]>()
        + 4 * size_of::<usize>()
        + 4 * size_of::<u64>();
    assert_eq!(
        NATIVE_PHYSICS_TIMED_PLAN_PREVIEW_METADATA_ROLES_V1,
        [
            p + size_of::<O>() + d + size_of::<E>(),
            p + stream + r + size_of::<DE>() + size_of::<SP>(),
            p + delivery
                + r
                + size_of::<Vec<OQ>>()
                + size_of::<H>()
                + 3 * size_of::<usize>()
                + size_of::<u64>(),
            p + delivery + r + cb
        ]
    );
    assert_eq!(
        NATIVE_PHYSICS_OPEN_TIMED_PLAN_PREVIEW_POINT_BYTES_V1,
        size_of::<Q>()
    );
    assert_eq!(
        NATIVE_PHYSICS_OPEN_TIMED_PLAN_PREVIEW_INLINE_BYTES_V1,
        size_of::<P>()
    );
    assert!(size_of::<Q>() >= size_of::<OQ>() + 2 * size_of::<Proof>());
    let p = size_of::<P>();
    let d = size_of::<D>();
    assert!(p >= d + size_of::<Vec<Q>>() && p < d + 4096);
    let roles = NATIVE_PHYSICS_OPEN_TIMED_PLAN_PREVIEW_METADATA_ROLES_V1;
    let dec = NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_METADATA_ROLES_V1;
    assert_eq!(roles.len(), 4);
    assert!(roles[0] >= p);
    assert!(roles[1] >= p + dec[1] - d);
    assert!(roles[2] >= p + dec[2] - d + size_of::<Vec<Q>>());
    assert!(roles[3] >= p + dec[2] - d + 20 * size_of::<Q>());
    assert_eq!(
        NATIVE_PHYSICS_OPEN_TIMED_PLAN_PREVIEW_METADATA_BYTES_V1,
        *roles.iter().max().unwrap() as u64
    );
}
#[cfg(feature = "runtime-scalable-value-experimental")]
mod actual {
    use super::*;
    use std::{
        collections::BTreeMap,
        path::{Path, PathBuf},
        process::Command,
        sync::atomic::Ordering,
    };
    type FD = NativePhysicsOpenTimedPlanRecordedFrameDecoderV1;
    type EV<'a> = NativePhysicsOpenTimedPlanRecordedEventV1<'a>;
    type Method = NativePhysicsTimedPlanRecordedMethodV1;
    type Mode = NativePhysicsPreviewModeV1;
    type DC = NativePhysicsOpenTimedPlanRecordedDiagnosticCauseV1;
    static NO: AtomicBool = AtomicBool::new(false);
    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("validation/native-text-open-timed-plan-observation-v/fixtures")
            .join(name)
    }
    fn long_fixture() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("validation/native-open-timed-plan-preview-r/fixtures/long_open_v.txt")
    }
    fn cli(path: &Path, start: u64, count: u64, status: i32) -> Vec<u8> {
        let mut c = Command::new(env!("CARGO_BIN_EXE_ruat"));
        c.arg("native-physics-open-timed-plan")
            .arg(path)
            .arg("--observe-range")
            .arg(format!("{start}:{count}"));
        for (k, v) in [
            ("--resident-bytes", 256u64 << 20),
            ("--work-credits", 1_000_000_000_000),
            ("--payload-bytes", 256 << 20),
            ("--metadata-bytes", 8_000_000),
            ("--owner-slots", 512),
            ("--pin-slots", 512),
            ("--reservation-slots", 512),
            ("--input-bytes", std::fs::metadata(path).unwrap().len()),
            ("--response-bytes", 128 << 20),
        ] {
            c.arg(k).arg(v.to_string());
        }
        let out = c.output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(status),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(!out.stdout.is_empty());
        out.stdout
    }
    fn lines(x: &[u8]) -> Vec<&[u8]> {
        x.split_inclusive(|b| *b == b'\n').collect()
    }
    fn opts(x: &[u8], i: u64, b: u32) -> O {
        O {
            index: i,
            point_budget: b,
            file_bytes: x.len() as u64,
            input_bytes: x.len().max(1) as u64,
            viewport_bytes: u64::from(b) * size_of::<Q>() as u64,
        }
    }
    fn err(code: C, offset: u64) -> E {
        E { code, offset }
    }
    fn actual(x: &[u8], i: u64) -> Vec<Q> {
        let mut d = FD::new(i);
        let mut all = vec![];
        let mut previous: Option<(B, Proof)> = None;
        for line in lines(x) {
            if let Some(EV::Point(p)) = d.consume_frame(line).unwrap() {
                let s = p.point.state;
                let event = s.method == Method::Event;
                let before = if event { Some(previous.unwrap()) } else { None };
                let q = OQ {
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
                    event_before: before.map(|b| b.0),
                };
                previous = Some((
                    B {
                        ordinal: q.ordinal,
                        time_bits: q.time_bits,
                        value_bits: q.value_bits,
                        lineage: q.lineage,
                        method: q.method,
                        x_owner_id: q.x_owner_id,
                        drive_owner_ids: q.drive_owner_ids,
                    },
                    p.proof,
                ));
                all.push(Q {
                    point: q,
                    proof: p.proof,
                    event_before_proof: before.map(|b| b.1),
                });
            }
        }
        d.finish().unwrap();
        all
    }
    fn retained(p: &P) -> Vec<Q> {
        let n = p.progress().retained_points;
        assert!(p.point(n).is_none());
        (0..n).map(|i| p.point(i).unwrap()).collect()
    }
    fn class(p: &Q) -> bool {
        p.point.method == Method::Event
    }
    fn oracle(all: &[Q], shift: u8) -> Vec<Q> {
        let mut bins = BTreeMap::<(u64, bool), Vec<Q>>::new();
        for p in all {
            let bin = if shift == 64 {
                0
            } else {
                p.point.ordinal >> shift
            };
            bins.entry((bin, class(p))).or_default().push(*p);
        }
        let mut out = vec![];
        for (_, v) in bins {
            let mut lo = v[0];
            let mut hi = v[0];
            for p in &v[1..] {
                if f64::from_bits(p.point.value_bits) < f64::from_bits(lo.point.value_bits) {
                    lo = *p;
                }
                if f64::from_bits(p.point.value_bits) > f64::from_bits(hi.point.value_bits) {
                    hi = *p;
                }
            }
            out.extend([v[0], *v.last().unwrap(), lo, hi]);
        }
        out.sort_unstable_by_key(|p| p.point.ordinal);
        out.dedup_by_key(|p| p.point.ordinal);
        out
    }
    fn verify(p: &P, all: &[Q], budget: u32) {
        let b = p.progress();
        let kept = retained(p);
        assert!(b.bin_shift <= 64 && b.retained_points <= budget);
        assert_eq!(kept, oracle(all, b.bin_shift));
        assert_eq!(b.delivered_points, all.len() as u64);
        assert_eq!(
            b.delivered_event_points,
            all.iter().filter(|p| class(p)).count() as u64
        );
        assert_eq!(
            b.delivered_event_points + b.delivered_ordinary_points,
            b.delivered_points
        );
        assert_eq!(
            b.sampled_event_points,
            kept.iter().filter(|p| class(p)).count() as u32
        );
        assert_eq!(
            b.sampled_event_points + b.sampled_ordinary_points,
            b.retained_points
        );
        assert_eq!(
            b.mode,
            if kept.len() == all.len() {
                Mode::Exact
            } else {
                Mode::Extrema
            }
        );
        for q in kept {
            assert_eq!(q.event_before_proof.is_some(), class(&q));
            if class(&q) {
                let prev = all[q.point.ordinal as usize - 1];
                assert_eq!(q.event_before_proof, Some(prev.proof));
                assert_eq!(q.point.event_before.unwrap().ordinal, prev.point.ordinal);
            }
        }
    }
    fn feed(p: &mut P, x: &[u8], chunk: usize) {
        for b in x.chunks(chunk) {
            assert_eq!(p.feed(b, &NO), S::Reading);
        }
    }
    #[test]
    fn g2_r_actual_long_extrema_and_ephemeral_before_proof() {
        let x = cli(&long_fixture(), 0, 2, 0);
        for index in [0, 1] {
            let a = actual(&x, index);
            assert_eq!(a.len(), 49);
            assert_eq!(a.iter().filter(|p| class(p)).count(), 24);
            for budget in [8, 9, 13, 32, 49] {
                let mut p = P::new(opts(&x, index, budget));
                let mut shift = 0;
                for b in x.chunks(1024) {
                    assert_eq!(p.feed(b, &NO), S::Reading);
                    let v = p.progress();
                    assert!(v.bin_shift >= shift);
                    shift = v.bin_shift;
                    if v.capacity_bytes != 0 {
                        assert_eq!(v.capacity_bytes, u64::from(budget) * size_of::<Q>() as u64);
                        verify(&p, &a[..v.delivered_points as usize], budget);
                    }
                }
                assert_eq!(p.finish(&NO), S::CompleteRecorded);
                verify(&p, &a, budget);
                if budget == 8 {
                    assert_eq!(p.progress().mode, Mode::Extrema);
                    let v = retained(&p);
                    assert!(
                        v.iter()
                            .filter_map(|q| q.point.event_before)
                            .any(|b| !v.iter().any(|q| q.point.ordinal == b.ordinal))
                    );
                }
            }
        }
    }
    #[test]
    fn g2_r_actual_header_extent_cancel_and_incomplete() {
        let x = cli(&fixture("fixed_two_v.txt"), 0, 2, 0);
        let l = lines(&x);
        let h = l[0];
        let mut o = opts(&x, 0, 8);
        o.viewport_bytes -= 1;
        let mut p = P::new(o);
        assert_eq!(p.status(), S::Reading);
        assert_eq!(p.feed(h, &NO), S::Invalid);
        assert_eq!(p.error(), Some(err(C::ViewportLimit, 0)));
        let b = p.progress();
        assert_eq!(
            (
                b.decoded.frames,
                b.delivered_events,
                b.capacity_bytes,
                b.retained_points
            ),
            (1, 0, 0, 0)
        );
        assert!(p.header().is_some());
        assert_eq!(p.cancel(), S::Invalid);
        assert_eq!(p.progress(), b);
        let mut p = P::new(opts(&x, 2, 8));
        assert_eq!(p.feed(h, &NO), S::Invalid);
        assert_eq!(p.error(), Some(err(C::Selection, 0)));
        assert!(p.header().is_none());
        assert_eq!(p.progress().capacity_bytes, 0);
        let mut o = opts(&x, 0, 7);
        assert_eq!(P::new(o).error(), Some(err(C::InvalidOptions, 0)));
        o.point_budget = 8;
        o.input_bytes -= 1;
        assert_eq!(P::new(o).error(), Some(err(C::InputLimit, 0)));
        let mut o = opts(&x, 0, 8);
        o.file_bytes -= 1;
        let mut p = P::new(o);
        assert_eq!(p.feed(&x, &NO), S::Invalid);
        assert_eq!(p.error(), Some(err(C::FileExtent, 0)));
        assert_eq!(p.progress().received_bytes, 0);
        let mut p = P::new(opts(&x, 0, 8));
        assert_eq!(p.refuse_oversized_chunk(65537), S::Invalid);
        assert_eq!(p.error(), Some(err(C::FrameExtent, 0)));
        assert_eq!(p.progress().received_bytes, 0);
        let flag = AtomicBool::new(true);
        let mut p = P::new(opts(&x, 0, 8));
        assert_eq!(p.feed(h, &flag), S::Cancelled);
        let b = p.progress();
        flag.store(false, Ordering::SeqCst);
        assert_eq!(p.feed(h, &flag), S::Cancelled);
        assert_eq!(p.progress(), b);
        let n = l
            .iter()
            .position(|b| {
                std::str::from_utf8(b).unwrap().contains("\"ordinal\":2")
                    && std::str::from_utf8(b)
                        .unwrap()
                        .contains("\"kind\":\"state_begin\"")
            })
            .unwrap();
        let mut p = P::new(opts(&x, 0, 8));
        for line in &l[..=n] {
            assert_eq!(p.feed(line, &NO), S::Reading);
        }
        let b = p.progress();
        assert_eq!(
            (
                b.decoded.reported_accepted_prefix,
                b.decoded.complete_prefix,
                b.delivered_points
            ),
            (3, 2, 2)
        );
        let v = retained(&p);
        assert!(v.iter().all(|q| q.event_before_proof.is_none()));
        assert_eq!(p.cancel(), S::Cancelled);
        assert_eq!(p.progress(), b);
        assert_eq!(retained(&p), v);
        let mut p = P::new(opts(&x, 0, 8));
        for line in &l[..n] {
            assert_eq!(p.feed(line, &NO), S::Reading);
        }
        let b = p.progress();
        let bad = std::str::from_utf8(l[n]).unwrap().replacen(
            "\"rank\":\"singleton\"",
            "\"rank\":\"nonsense\"",
            1,
        );
        assert_ne!(bad.as_bytes(), l[n]);
        assert_eq!(p.feed(bad.as_bytes(), &NO), S::Invalid);
        assert_eq!(p.progress().decoded, b.decoded);
        assert_eq!(p.progress().delivered_points, b.delivered_points);
        assert_eq!(retained(&p), v);
        let part = &x[..x.len() - 1];
        let mut p = P::new(opts(part, 0, 8));
        feed(&mut p, part, 37);
        let b = p.progress();
        let v = retained(&p);
        assert_eq!(p.finish(&NO), S::Incomplete);
        assert_eq!(p.error(), Some(err(C::Incomplete, b.decoded.frame_bytes)));
        assert_eq!(retained(&p), v);
    }
    #[test]
    fn g2_r_actual_failures_scale_and_old_cross_refusal() {
        for (name, count, status, cause) in [
            ("floating.txt", 1, 2, DC::Floating),
            ("singular.txt", 1, 2, DC::SingularWitness),
            ("unproven.txt", 2, 2, DC::Unproven),
        ] {
            let x = cli(&fixture(name), 0, count, status);
            let a = actual(&x, 0);
            let mut p = P::new(opts(&x, 0, 8));
            feed(&mut p, &x, 37);
            assert_eq!(p.finish(&NO), S::ErrorRecorded);
            assert_eq!(p.failure().unwrap().open_diagnostic.unwrap().cause, cause);
            verify(&p, &a, 8);
            let b = p.progress();
            assert_eq!(p.cancel(), S::ErrorRecorded);
            assert_eq!(p.progress(), b);
        }
        let x = cli(&fixture("scale_100k.txt"), 99999, 1, 0);
        let a = actual(&x, 99999);
        assert_eq!(a.len(), 4);
        let mut p = P::new(opts(&x, 99999, 8));
        feed(&mut p, &x, 31);
        assert_eq!(p.finish(&NO), S::CompleteRecorded);
        verify(&p, &a, 8);
        assert_eq!(p.header().unwrap().nodes, 100000);
        let old = std::fs::read(fixture("old_long.ndjson")).unwrap();
        let mut p = P::new(opts(&old, 0, 8));
        assert_eq!(p.feed(lines(&old)[0], &NO), S::Invalid);
        assert_eq!(p.progress().capacity_bytes, 0);
        let mut o = opts(&x, 99999, 8);
        o.viewport_bytes = 8 * size_of::<OQ>() as u64;
        let mut p = OP::new(o);
        assert_eq!(p.feed(lines(&x)[0], &NO), S::Invalid);
        assert_eq!(p.progress().capacity_bytes, 0);
    }
}
