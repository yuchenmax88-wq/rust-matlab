//! G1 independently frozen resource/transaction tests.
//! Real accepted records come only from the actual explicit F2 CLI, not synthesized proof.
use ruat::native_physics_series::*;
use std::sync::atomic::AtomicBool;
type H = NativePhysicsTimedPlanRecordedHeaderV1;
type S = NativePhysicsTimedPlanRecordedStateV1;
type OldFailure = NativePhysicsTimedPlanRecordedFailureV1;
type End = NativePhysicsTimedPlanRecordedEndV1;
type Prog = NativePhysicsTimedPlanRecordedProgressV1;
type StreamProg = NativePhysicsTimedPlanRecordedStreamProgressV1;
#[cfg(feature = "runtime-scalable-value-experimental")]
type Code = NativePhysicsTimedPlanRecordedErrorCodeV1;
type Error = NativePhysicsTimedPlanRecordedErrorV1;
#[cfg(feature = "runtime-scalable-value-experimental")]
type Opt = NativePhysicsTimedPlanRecordedOptionsV1;
type Stop = NativePhysicsTimedPlanRecordedConsumerStopV1;
type Owner = NativePhysicsRecordedOwnerV1;
type FD = NativePhysicsOpenTimedPlanRecordedFrameDecoderV1;
type D = NativePhysicsOpenTimedPlanRecordedDecoderV1;
type Ev<'a> = NativePhysicsOpenTimedPlanRecordedEventV1<'a>;
#[cfg(feature = "runtime-scalable-value-experimental")]
type Proof = NativePhysicsOpenTimedPlanRecordedProofV1;
#[cfg(feature = "runtime-scalable-value-experimental")]
type Cause = NativePhysicsOpenTimedPlanRecordedDiagnosticCauseV1;
#[cfg(feature = "runtime-scalable-value-experimental")]
static NO: AtomicBool = AtomicBool::new(false);

// Frozen exact prior layout formulas, from the actual old decoder fields.
// No private API access or fabricated old size number, valid across ABIs.
#[allow(dead_code)]
struct OldActive {
    state: S,
    selected: Option<u64>,
}
#[allow(dead_code)]
struct OldFrame {
    index: u64,
    header: Option<H>,
    end: Option<End>,
    progress: Prog,
    active: Option<OldActive>,
    current: Option<S>,
    older: Option<S>,
    failure: Option<OldFailure>,
    output_work: u128,
}
#[allow(dead_code)]
struct OldStream {
    core: OldFrame,
    input_bytes: u64,
    frame: [u8; 4096],
    len: usize,
    received: u64,
    delivered: u64,
    delivered_points: u64,
    finished: bool,
    error: Option<Error>,
}
#[allow(dead_code)]
struct OldParser<'a> {
    raw: &'a [u8],
    at: usize,
}
#[test]
fn g1_r_old_exact_layout_and_new_role_bound() {
    type OldFD = NativePhysicsTimedPlanRecordedFrameDecoderV1;
    type OldD = NativePhysicsTimedPlanRecordedDecoderV1;
    type OldEv<'a> = NativePhysicsTimedPlanRecordedEventV1<'a>;
    type Work = NativePhysicsTimedPlanRecordedWorkV1;
    type Sch = NativePhysicsTimedPlanRecordedScheduleSelectionV1;
    type Rost = NativePhysicsTimedPlanRecordedRosterSelectionV1;
    type SE = NativePhysicsTimedPlanRecordedScheduleErrorV1;
    type OldC = dyn NativePhysicsTimedPlanRecordedConsumerV1;
    assert_eq!(size_of::<OldFD>(), size_of::<OldFrame>());
    assert_eq!(size_of::<OldD>(), size_of::<OldStream>());
    assert_eq!(align_of::<OldFD>(), align_of::<OldFrame>());
    assert_eq!(align_of::<OldD>(), align_of::<OldStream>());
    let frame = 2 * size_of::<OldFD>()
        + size_of::<Option<OldEv>>()
        + size_of::<OldParser>()
        + size_of::<&mut OldFD>()
        + size_of::<&[u8]>()
        + size_of::<Error>()
        + 2 * size_of::<u64>();
    let stream = size_of::<OldD>()
        + size_of::<OldFD>()
        + size_of::<Option<OldEv>>()
        + size_of::<OldParser>()
        + size_of::<&mut OldD>()
        + size_of::<&mut OldFD>()
        + 2 * size_of::<&[u8]>()
        + size_of::<&mut OldC>()
        + size_of::<&AtomicBool>()
        + size_of::<StreamProg>()
        + size_of::<Error>()
        + 4 * size_of::<u64>();
    let delivery = size_of::<OldD>()
        + size_of::<OldEv>()
        + size_of::<&mut OldD>()
        + size_of::<&mut OldC>()
        + size_of::<&AtomicBool>()
        + size_of::<&[u8]>()
        + size_of::<Result<(), Stop>>()
        + size_of::<Error>()
        + 2 * size_of::<u64>();
    let data = [
        size_of::<H>()
            + size_of::<[Option<Owner>; 7]>()
            + 2 * size_of::<[Owner; 3]>()
            + size_of::<Option<S>>(),
        2 * size_of::<S>()
            + size_of::<H>()
            + size_of::<Sch>()
            + size_of::<Rost>()
            + size_of::<Option<S>>()
            + size_of::<[Option<Owner>; 7]>()
            + 2 * size_of::<[Owner; 3]>()
            + 2 * size_of::<&str>()
            + size_of::<f64>()
            + size_of::<[u64; 8]>(),
        2 * size_of::<OldFailure>()
            + size_of::<H>()
            + size_of::<S>()
            + size_of::<SE>()
            + size_of::<Sch>()
            + size_of::<Rost>()
            + size_of::<Work>()
            + size_of::<Option<S>>()
            + size_of::<[Option<Owner>; 7]>()
            + 2 * size_of::<[Owner; 3]>()
            + size_of::<[u64; 8]>(),
        size_of::<End>() + size_of::<Prog>() + size_of::<H>() + size_of::<S>(),
    ]
    .into_iter()
    .max()
    .unwrap();
    assert_eq!(
        NATIVE_PHYSICS_TIMED_PLAN_RECORDED_METADATA_ROLES_V1,
        [frame + data, stream + data, delivery]
    );
    assert_eq!(NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_FRAME_BYTES_V1, 4096);
    assert_eq!(
        NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_FRAME_DECODER_INLINE_BYTES_V1,
        size_of::<FD>()
    );
    assert_eq!(
        NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_DECODER_INLINE_BYTES_V1,
        size_of::<D>()
    );
    assert!(size_of::<FD>() > size_of::<OldFD>());
    assert!(size_of::<D>() >= size_of::<FD>() + 4096);
    assert!(size_of::<D>() < size_of::<FD>() + 8192);
    let roles = NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_METADATA_ROLES_V1;
    assert_eq!(roles.len(), 3);
    assert!(roles[0] >= 2 * size_of::<FD>() + size_of::<Ev>());
    assert!(roles[1] >= size_of::<D>() + size_of::<FD>() + size_of::<Ev>());
    assert!(roles[2] >= size_of::<D>() + size_of::<Ev>());
    assert_eq!(
        NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_METADATA_BYTES_V1,
        *roles.iter().max().unwrap() as u64
    );
}

#[cfg(feature = "runtime-scalable-value-experimental")]
mod actual {
    use super::*;
    use std::sync::atomic::Ordering;
    use std::{
        path::{Path, PathBuf},
        process::Command,
    };
    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("validation/native-text-open-timed-plan-observation-v/fixtures")
            .join(name)
    }
    fn cli(path: &Path, index: Option<(u64, u64)>, status: i32) -> Vec<u8> {
        let mut c = Command::new(env!("CARGO_BIN_EXE_ruat"));
        c.arg("native-physics-open-timed-plan").arg(path);
        match index {
            Some((a, b)) => {
                c.arg("--observe-range").arg(format!("{a}:{b}"));
            }
            None => {
                c.arg("--observe-all");
            }
        }
        let bytes = std::fs::metadata(path).unwrap().len();
        for (k, v) in [
            ("--resident-bytes", 256u64 << 20),
            ("--work-credits", 1_000_000_000_000),
            ("--payload-bytes", 256 << 20),
            ("--metadata-bytes", 8_000_000),
            ("--owner-slots", 512),
            ("--pin-slots", 512),
            ("--reservation-slots", 512),
            ("--input-bytes", bytes),
            ("--response-bytes", 128 << 20),
        ] {
            c.arg(k).arg(v.to_string());
        }
        let o = c.output().unwrap();
        assert_eq!(
            o.status.code(),
            Some(status),
            "{}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert!(!o.stdout.is_empty());
        o.stdout
    }
    fn lines(b: &[u8]) -> Vec<&[u8]> {
        b.split_inclusive(|x| *x == b'\n').collect()
    }
    fn contains(b: &[u8], needle: &str) -> bool {
        std::str::from_utf8(b).unwrap().contains(needle)
    }
    fn err(code: Code, offset: u64) -> Error {
        Error { code, offset }
    }
    fn dec(i: u64, b: &[u8]) -> D {
        D::new(Opt {
            index: i,
            input_bytes: b.len() as u64,
        })
        .unwrap()
    }
    fn field<'a>(l: &'a str, key: &str) -> &'a str {
        l.split_once(&format!("\"{key}\":")).unwrap().1
    }
    fn int(l: &str, key: &str) -> u128 {
        let p = field(l, key);
        p[..p.bytes().take_while(u8::is_ascii_digit).count()]
            .parse()
            .unwrap()
    }
    fn owner(l: &str, key: &str) -> Owner {
        let p = field(l, key);
        let p = p.strip_prefix('[').unwrap();
        let (a, b) = p.split_once(',').unwrap();
        let (b, _) = b.split_once(']').unwrap();
        Owner {
            slot: a.parse().unwrap(),
            generation: b.parse().unwrap(),
        }
    }
    fn replace_field(l: &[u8], key: &str, old: &str, new: &str) -> Vec<u8> {
        let s = std::str::from_utf8(l).unwrap();
        let a = format!("\"{key}\":{old}");
        let b = format!("\"{key}\":{new}");
        assert!(s.contains(&a), "{a}");
        s.replacen(&a, &b, 1).into_bytes()
    }
    fn change(b: &[u8], old: &str, new: &str) -> Vec<u8> {
        let s = std::str::from_utf8(b).unwrap();
        assert!(s.contains(old));
        s.replacen(old, new, 1).into_bytes()
    }
    fn before(input: &[u8], i: usize, index: u64) -> FD {
        let mut d = FD::new(index);
        for l in &lines(input)[..i] {
            d.consume_frame(l).unwrap();
        }
        d
    }
    fn refused(input: &[u8], i: usize, bad: &[u8], expected: Option<Code>) {
        let mut d = before(input, i, 0);
        let p = d.progress();
        let h = d.header();
        let en = d.end();
        let f = d.failure();
        let proof = d.last_proof();
        let e = d.consume_frame(bad).expect_err("bad mutated recording");
        assert_eq!(e.offset, p.frame_bytes);
        if let Some(code) = expected {
            assert_eq!(e.code, code)
        } else {
            assert!(matches!(e.code, Code::Protocol | Code::FrameSyntax));
        }
        assert_eq!(d.progress(), p);
        assert_eq!(d.header(), h);
        assert_eq!(d.end(), en);
        assert_eq!(d.failure(), f);
        assert_eq!(d.last_proof(), proof);
        d.consume_frame(lines(input)[i]).unwrap();
        assert_eq!(d.progress().frames, p.frames + 1);
    }
    fn score_proof(raw: &[u8], q: Proof, h: H) {
        let s = std::str::from_utf8(raw)
            .unwrap()
            .split_once("\"open_proof\":{")
            .unwrap()
            .1;
        assert_eq!(q.ground_root, int(s, "ground_root") as u64);
        assert_eq!(q.open_devices, int(s, "open_devices") as u64);
        assert_eq!(q.gauge_authorized, int(s, "gauge_authorized"));
        assert_eq!(q.csc_nnz, int(s, "csc_nnz") as u64);
        assert_eq!(q.csc_ptr_owner, owner(s, "csc_ptr_owner"));
        assert_eq!(q.csc_row_owner, owner(s, "csc_row_owner"));
        assert_eq!(q.csc_value_owner, owner(s, "csc_value_owner"));
        assert_eq!(q.canonical_prepaid, int(s, "canonical_prepaid"));
        assert_eq!(q.rank_authorized, int(s, "rank_authorized"));
        assert_eq!(
            q.canonical_prepaid,
            2 * (u128::from(h.unknowns) + 1) + u128::from(h.unknowns) + 4 * u128::from(q.csc_nnz)
        );
        let label = match q.rank {
            NativePhysicsOpenTimedPlanRecordedRankProofV1::Singleton => "singleton",
            NativePhysicsOpenTimedPlanRecordedRankProofV1::WeaklyChainedDominant => {
                "weakly_chained_dominant"
            }
        };
        assert!(s.contains(&format!("\"rank\":\"{label}\"")));
    }
    #[test]
    fn g1_r_real_borrowed_and_compact_coordinates_atomic_proof() {
        let input = cli(&fixture("fixed_two_v.txt"), None, 0);
        let l = lines(&input);
        let mut d = FD::new(1);
        let mut h = None;
        let mut pending = None;
        let mut borrowed = false;
        let mut compact = false;
        let mut actual = Vec::new();
        for raw in &l {
            let previous = d.last_proof();
            match d.consume_frame(raw).unwrap() {
                Some(Ev::Header(v)) => h = Some(v),
                Some(Ev::StateBegin { state, proof, .. }) => {
                    let h = h.unwrap();
                    score_proof(raw, proof, h);
                    assert_eq!(state.program_schema, 3);
                    let q = [proof.csc_ptr_owner, proof.csc_row_owner];
                    if q == h.structure_owner_ids {
                        borrowed = true
                    } else {
                        compact = true;
                        assert!(q.iter().all(|o| !h.structure_owner_ids.contains(o)));
                    }
                    assert_eq!(d.last_proof(), previous);
                    pending = Some(proof);
                    actual.push(proof);
                }
                Some(Ev::Point(v)) => {
                    assert_eq!(Some(v.proof), pending.take());
                    assert_eq!(d.last_proof(), Some(v.proof));
                    assert_eq!(v.point.index, 1);
                    assert_eq!(v.point.state.ordinal, actual.len() as u64 - 1);
                }
                _ => {}
            }
        }
        assert!(
            borrowed && compact,
            "actual fixture must expose both genuine owner paths"
        );
        assert_eq!(actual.len(), 6);
        assert!(d.finish().is_ok());
        for (i, raw) in l
            .iter()
            .enumerate()
            .filter(|(_, r)| contains(r, "\"kind\":\"state_begin\""))
        {
            let s = std::str::from_utf8(raw)
                .unwrap()
                .split_once("\"open_proof\":{")
                .unwrap()
                .1;
            for (key, value) in [
                ("ground_root", 2),
                ("open_devices", 3),
                ("csc_nnz", 0),
                ("canonical_prepaid", 0),
                ("gauge_authorized", 0),
                ("rank_authorized", 0),
            ] {
                let old = int(s, key);
                let new = value as u128;
                refused(
                    &input,
                    i,
                    &replace_field(raw, key, &old.to_string(), &new.to_string()),
                    Some(Code::Protocol),
                );
            }
            let q = owner(s, "csc_ptr_owner");
            let r = owner(s, "csc_row_owner");
            let v = owner(s, "csc_value_owner");
            let fmt = |o: Owner| format!("[{},{}]", o.slot, o.generation);
            refused(
                &input,
                i,
                &replace_field(raw, "csc_ptr_owner", &fmt(q), &fmt(r)),
                Some(Code::Protocol),
            );
            refused(
                &input,
                i,
                &replace_field(raw, "csc_value_owner", &fmt(v), &fmt(q)),
                Some(Code::Protocol),
            );
            refused(
                &input,
                i,
                &replace_field(raw, "csc_row_owner", &fmt(r), &format!("[{},0]", r.slot)),
                None,
            );
            let hp = h.unwrap().structure_owner_ids;
            if [q, r] == hp {
                let both = replace_field(raw, "csc_ptr_owner", &fmt(q), &fmt(r));
                let both = replace_field(&both, "csc_row_owner", &fmt(r), &fmt(q));
                refused(&input, i, &both, Some(Code::Protocol));
            } else {
                refused(
                    &input,
                    i,
                    &replace_field(raw, "csc_ptr_owner", &fmt(q), &fmt(hp[0])),
                    Some(Code::Protocol),
                );
            }
            for k in ["gauge_authorized", "rank_authorized"] {
                let prev = int(s, k);
                refused(
                    &input,
                    i,
                    &replace_field(raw, k, &prev.to_string(), &u128::MAX.to_string()),
                    Some(Code::Protocol),
                );
            }
        }
        refused(
            &input,
            0,
            &change(l[0], "\"schema\":7", "\"schema\":6"),
            Some(Code::Protocol),
        );
        refused(
            &input,
            0,
            &change(l[0], "NVMNATEXT5", "NVMNATEXT4"),
            Some(Code::Protocol),
        );
        refused(
            &input,
            0,
            &change(l[0], "timed-plan-open-discrete", "timed-plan-discrete"),
            Some(Code::Protocol),
        );
        let i = 1;
        for (a, b) in [
            (
                "\"gauge\":\"referenced\"",
                "\"gauge\":\"referenced\",\"gauge\":\"referenced\"",
            ),
            ("\"rank\":\"singleton\"", "\"rank\":\"forged\""),
            ("\"program_schema\":3", "\"program_schema\":2"),
        ] {
            refused(&input, i, &change(l[i], a, b), None);
        }
        let i = l.len() - 1;
        let footer = std::str::from_utf8(l[i]).unwrap();
        let work = int(footer, "work_spent");
        let visible = 256 + 6 * (384 + 128 + 128 + 8 * 2) + 2 * 64 + 192;
        let proof_floor = actual
            .iter()
            .map(|q| q.gauge_authorized + q.canonical_prepaid + q.rank_authorized)
            .sum::<u128>();
        assert!(proof_floor > 0 && work >= visible + proof_floor);
        refused(
            &input,
            i,
            &replace_field(
                l[i],
                "work_spent",
                &work.to_string(),
                &(visible + proof_floor - 1).to_string(),
            ),
            Some(Code::Protocol),
        );
    }
    #[derive(Default)]
    struct Collector<'a> {
        proof: Vec<Proof>,
        events: u64,
        points: u64,
        seen: Vec<u8>,
        stop: Option<u64>,
        cancel_at: Option<u64>,
        flag: Option<&'a AtomicBool>,
    }
    impl NativePhysicsOpenTimedPlanRecordedConsumerV1 for Collector<'_> {
        fn consume(&mut self, e: Ev<'_>) -> Result<(), Stop> {
            let i = self.events;
            self.events += 1;
            let mark = match e {
                Ev::Header(_) => 0,
                Ev::StateBegin { .. } => 1,
                Ev::Point(p) => {
                    self.points += 1;
                    self.proof.push(p.proof);
                    2
                }
                Ev::Failure(_) => 3,
                Ev::End(_) => 4,
            };
            self.seen.push(mark);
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
    #[test]
    fn g1_r_actual_fragmentation_complete_vs_delivered_and_sticky() {
        let b = cli(&fixture("pure_g.txt"), None, 0);
        let ls = lines(&b);
        let mut core = FD::new(0);
        let mut seq = Vec::new();
        for l in &ls {
            let offset = core.progress().frame_bytes;
            if let Some(e) = core.consume_frame(l).unwrap() {
                let kind = match e {
                    Ev::Header(_) => 0,
                    Ev::StateBegin { .. } => 1,
                    Ev::Point(_) => 2,
                    Ev::Failure(_) => 3,
                    Ev::End(_) => 4,
                };
                seq.push((offset, core.progress(), kind));
            }
        }
        let end = core.finish().unwrap();
        assert_eq!(end.accepted_prefix, 6);
        for size in [1, 7, 31, 4096] {
            let mut d = dec(0, &b);
            let mut c = Collector::default();
            for chunk in b.chunks(size) {
                d.feed(chunk, &mut c, &NO).unwrap();
                assert!(d.progress().buffered_bytes <= 4096)
            }
            assert_eq!(d.finish(&NO), Ok(end));
            assert_eq!(d.progress().decoded, core.progress());
            assert_eq!(c.points, 6);
            assert_eq!(d.progress().delivered_points, 6);
            assert_eq!(d.last_proof(), core.last_proof());
            assert_eq!(c.events, seq.len() as u64);
            assert_eq!(c.seen, seq.iter().map(|s| s.2).collect::<Vec<_>>());
        }
        for (i, (offset, decoded, _)) in seq.iter().enumerate() {
            for lane in 0..3 {
                let flag = AtomicBool::new(false);
                let mut d = dec(0, &b);
                let mut c = Collector {
                    stop: if lane == 1 { None } else { Some(i as u64) },
                    cancel_at: if lane == 0 { None } else { Some(i as u64) },
                    flag: Some(&flag),
                    ..Collector::default()
                };
                let exact = if lane == 1 {
                    err(Code::Cancelled, decoded.frame_bytes)
                } else {
                    err(Code::Consumer, *offset)
                };
                assert_eq!(d.feed(&b, &mut c, &flag), Err(exact));
                let p = d.progress();
                assert_eq!(p.decoded, *decoded);
                assert_eq!(p.received_bytes, b.len() as u64);
                assert_eq!(p.delivered_events, i as u64 + u64::from(lane == 1));
                assert_eq!(
                    p.delivered_points,
                    seq[..p.delivered_events as usize]
                        .iter()
                        .filter(|v| v.2 == 2)
                        .count() as u64
                );
                assert_eq!(d.first_error(), Some(exact));
                flag.store(false, Ordering::SeqCst);
                assert_eq!(d.feed(&[], &mut c, &flag), Err(exact));
                assert_eq!(d.finish(&flag), Err(exact));
                assert_eq!(d.progress(), p);
            }
        }
        let mut c = Collector::default();
        let mut d = D::new(Opt {
            index: 0,
            input_bytes: b.len() as u64 - 1,
        })
        .unwrap();
        assert_eq!(d.feed(&b, &mut c, &NO), Err(err(Code::InputLimit, 0)));
        assert_eq!(d.progress().decoded, Prog::default());
        assert!(c.seen.is_empty());
        let mut d = dec(0, &b);
        let mut c = Collector::default();
        d.feed(ls[0], &mut c, &NO).unwrap();
        d.feed(ls[1], &mut c, &NO).unwrap();
        assert!(d.last_proof().is_none());
        assert_eq!(d.progress().decoded.reported_accepted_prefix, 1);
        assert_eq!(d.progress().decoded.complete_prefix, 0);
        assert_eq!(
            d.finish(&NO),
            Err(err(Code::Incomplete, d.progress().decoded.frame_bytes))
        );
        let mut d = D::new(Opt {
            index: 0,
            input_bytes: 4097,
        })
        .unwrap();
        let mut c = Collector::default();
        let too_long = vec![b'x'; 4097];
        assert_eq!(
            d.feed(&too_long, &mut c, &NO),
            Err(err(Code::FrameExtent, 0))
        );
        assert_eq!(d.progress().buffered_bytes, 4096);
        assert_eq!(d.progress().received_bytes, 4097);
        let mut d = dec(0, &b);
        let mut c = Collector::default();
        let flag = AtomicBool::new(true);
        assert_eq!(d.feed(&b, &mut c, &flag), Err(err(Code::Cancelled, 0)));
        assert_eq!(d.progress().decoded, Prog::default());
        assert!(d.last_proof().is_none());
        let mut d = dec(0, &b);
        let mut c = Collector::default();
        let bad = change(ls[0], "\"nodes\"", "\"nödes\"");
        let pos = bad.iter().position(|v| *v == 0xc3).unwrap();
        d.feed(&bad[..=pos], &mut c, &NO).unwrap();
        assert_eq!(d.progress().decoded, Prog::default());
        assert_eq!(
            d.feed(&bad[pos + 1..], &mut c, &NO),
            Err(err(Code::FrameSyntax, 0))
        );
        assert!(c.seen.is_empty());
    }
    #[test]
    fn g1_r_actual_distinct_failure_prefixes_and_atomic_mutations() {
        for (name, expected) in [
            ("floating.txt", Cause::Floating),
            ("singular.txt", Cause::SingularWitness),
            ("unproven.txt", Cause::Unproven),
        ] {
            let input = cli(&fixture(name), None, 2);
            let l = lines(&input);
            let i = l
                .iter()
                .position(|r| contains(r, "\"kind\":\"failure\""))
                .unwrap();
            let mut d = before(&input, i, 0);
            let prev = d.last_proof();
            let before = d.progress();
            let Some(Ev::Failure(f)) = d.consume_frame(l[i]).unwrap() else {
                panic!("actual typed failure")
            };
            let detail = f.open_diagnostic.unwrap();
            assert_eq!(detail.cause, expected);
            assert_eq!(f.attempted_ordinal, Some(2));
            assert_eq!(f.current_step_index, 1);
            assert!(detail.gauge.is_some());
            assert!(detail.active.is_none());
            if expected == Cause::Floating {
                assert!(detail.canonical.is_none() && detail.rank.is_none());
            } else {
                assert!(detail.canonical.is_some() && detail.rank.is_some());
            }
            assert_eq!(d.last_proof(), prev);
            assert_eq!(d.progress().complete_prefix, before.complete_prefix);
            assert_eq!(
                d.progress().reported_accepted_prefix,
                before.reported_accepted_prefix
            );
            assert_eq!(d.progress().complete_event_prefix, 0);
            d.consume_frame(l[i + 1]).unwrap();
            assert_eq!(
                d.finish().unwrap().outcome,
                NativePhysicsTimedPlanRecordedOutcomeV1::Error
            );
            let s = std::str::from_utf8(l[i]).unwrap();
            let raw = s.split_once("\"open_diagnostic\":").unwrap().1.trim_end();
            let raw = raw.strip_suffix('}').unwrap();
            refused(
                &input,
                i,
                &change(
                    l[i],
                    &format!("\"open_diagnostic\":{raw}"),
                    "\"open_diagnostic\":null",
                ),
                Some(Code::Protocol),
            );
            refused(
                &input,
                i,
                &change(l[i], "\"code\":null", "\"code\":\"OutOfRange\""),
                Some(Code::Protocol),
            );
            let label = match expected {
                Cause::Floating => "floating",
                Cause::SingularWitness => "singular_witness",
                _ => "unproven",
            };
            let x = format!("\"cause\":\"{label}\"");
            refused(&input, i, &change(l[i], &x, "\"cause\":\"unknown\""), None);
            refused(
                &input,
                i,
                &change(l[i], &x, "\"cause\":\"lower\""),
                Some(Code::Protocol),
            );
            if expected == Cause::Floating {
                refused(
                    &input,
                    i,
                    &change(
                        l[i],
                        "\"lower_stage\":\"gauge\"",
                        "\"lower_stage\":\"rank\"",
                    ),
                    Some(Code::Protocol),
                );
            } else {
                let z = if expected == Cause::SingularWitness {
                    "singular_witness"
                } else {
                    "unproven"
                };
                refused(
                    &input,
                    i,
                    &change(
                        l[i],
                        &format!("\"outcome\":\"{z}\""),
                        "\"outcome\":\"proven\"",
                    ),
                    None,
                );
            }
            // Stream refuses mutation atomically, sticky offset and prior delivered prefix.
            let bad = change(l[i], &x, "\"cause\":\"unknown\"");
            let prefix = l[..i].concat();
            let mut d = D::new(Opt {
                index: 0,
                input_bytes: (prefix.len() + bad.len()) as u64,
            })
            .unwrap();
            let mut c = Collector::default();
            d.feed(&prefix, &mut c, &NO).unwrap();
            let prior = d.progress();
            let proof = d.last_proof();
            let e = d.feed(&bad, &mut c, &NO).unwrap_err();
            assert_eq!(e.offset, prefix.len() as u64);
            assert_eq!(d.progress().decoded, prior.decoded);
            assert_eq!(d.progress().delivered_points, prior.delivered_points);
            assert_eq!(d.last_proof(), proof);
            assert!(d.failure().is_none());
            assert_eq!(d.finish(&NO), Err(e));
        }
    }
    #[test]
    fn g1_r_actual_large_selection_and_old_schema_cross_refusal() {
        let input = cli(&fixture("scale_100k.txt"), Some((99_999, 1)), 0);
        let mut d = dec(99_999, &input);
        let mut c = Collector::default();
        d.feed(&input, &mut c, &NO).unwrap();
        let end = d.finish(&NO).unwrap();
        assert_eq!(end.accepted_prefix, 4);
        assert_eq!(c.points, 4);
        assert_eq!(
            c.proof.iter().map(|p| p.open_devices).collect::<Vec<_>>(),
            vec![0, 0, 100_000, 100_000]
        );
        assert!(c.proof.iter().all(|p| p.csc_nnz == 299_998
            && p.rank == NativePhysicsOpenTimedPlanRecordedRankProofV1::WeaklyChainedDominant));
        // Real old 49-state/24-Event producer bytes copied by F2 release.
        let old = std::fs::read(fixture("old_long.ndjson")).unwrap();
        let mut strict = NativePhysicsTimedPlanRecordedFrameDecoderV1::new(0);
        for l in lines(&old) {
            strict.consume_frame(l).unwrap();
        }
        assert_eq!(strict.finish().unwrap().accepted_prefix, 49);
        let mut strict = NativePhysicsTimedPlanRecordedFrameDecoderV1::new(99_999);
        assert_eq!(
            strict.consume_frame(lines(&input)[0]).err(),
            Some(err(Code::Protocol, 0))
        );
        let mut open = FD::new(0);
        assert_eq!(
            open.consume_frame(lines(&old)[0]).err(),
            Some(err(Code::Protocol, 0))
        );
        assert_eq!(open.progress(), Prog::default());
        assert!(open.last_proof().is_none());
    }
}
