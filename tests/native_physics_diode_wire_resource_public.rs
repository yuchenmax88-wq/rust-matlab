//! Independently preregistered public host integration gates for N2d10.
//! Real files, default/alias equality, actual admitted and rejected prefixes.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::{
    native_physics::*,
    native_physics_series::*,
    resource_context_v1::{ResourceLimitsV1, ledger_v1::*},
};
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};
const PROFILE: &str = "\"direction_profile\":\"exact-original-projected-defect-refinement\"";
fn fixture(text: bool) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("validation/native-diode-wire-r/fixtures")
        .join(if text {
            "resource.txt"
        } else {
            "resource.nvmna"
        })
}
fn opts() -> NativePhysicsObservationOptionsV2 {
    NativePhysicsObservationOptionsV2 {
        limits: ResourceLimitsV1 {
            resident_bytes: 128 << 20,
            work_credits: 1_000_000_000,
            payload_bytes: 32 << 20,
            disk_bytes: 0,
            workers: 1,
        },
        slots: LedgerSlotsV1 {
            jobs: 1,
            owners: 96,
            reservations: 48,
            pins: 128,
            metadata_bytes: 1_000_000,
        },
        input_bytes: 65536,
        response_bytes: 1048576,
        selection: NativePhysicsObservationSelectionV2::All,
    }
}
fn single() -> NativePhysicsOptionsV1 {
    let o = opts();
    NativePhysicsOptionsV1 {
        limits: o.limits,
        slots: o.slots,
        input_bytes: o.input_bytes,
        response_bytes: o.response_bytes,
        observe: 0,
    }
}
fn lines(out: &[u8]) -> Vec<&[u8]> {
    out.split_inclusive(|&b| b == b'\n').collect()
}
fn check_job(job: ResourceJobSnapshotV1, path: &Path, paid: u64) {
    assert_eq!(
        job.payload_spent,
        std::fs::metadata(path).unwrap().len() + paid
    );
    assert_eq!((job.pending_bytes, job.live_reservations), (0, 0));
    assert!(job.work_spent > 0 && job.peak_resident_bytes > 0);
}
struct Partial {
    bytes: Vec<u8>,
    prefix: usize,
    part: bool,
}
impl Write for Partial {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        if self.part {
            return Err(io::Error::from(io::ErrorKind::BrokenPipe));
        }
        if self.bytes.len() == self.prefix {
            self.part = true;
            let n = b.len().min(7);
            self.bytes.extend_from_slice(&b[..n]);
            return Ok(n);
        }
        self.bytes.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
struct CancelAfter<'a> {
    bytes: Vec<u8>,
    prefix: usize,
    flag: &'a AtomicBool,
}
impl Write for CancelAfter<'_> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        assert!(!self.flag.load(Ordering::SeqCst));
        self.bytes.extend_from_slice(b);
        if self.bytes.len() == self.prefix {
            self.flag.store(true, Ordering::SeqCst);
        }
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
fn selection() -> NativePhysicsSeriesOptionsV1 {
    NativePhysicsSeriesOptionsV1 {
        index: 0,
        input_bytes: 1048576,
        output_bytes: 1048576,
    }
}
fn schedule_cancelled(error: &NativeMnaDrivenScheduleErrorV1) -> bool {
    matches!(&error.cause,NativeMnaDrivenScheduleCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
}
fn strict_cancelled(cause: &NativePhysicsObservationCauseV2) -> bool {
    matches!(cause, NativePhysicsObservationCauseV2::Native(NativePhysicsCauseV1::Trajectory {
        error:NativeMnaDrivenScheduledTrajectoryErrorV1::Schedule{error}
    }) if schedule_cancelled(error))
}
fn refined_cancelled(cause: &NativePhysicsRefinedObservationCauseV3) -> bool {
    matches!(cause,NativePhysicsRefinedObservationCauseV3::RefinedTrajectory{
        error:NativeMnaDrivenScheduledPhysicalRefinementErrorV1::Schedule{error}
    } if schedule_cancelled(error))
}
macro_rules! check_observation {
    ($test:ident; $binary:path,$text:path; $binary_alias:path,$text_alias:path;
        $qb:path,$qt:path; $cause:ident,$frame:ident,$cancelled:ident) => {
        #[test]
        fn $test() {
            for text in [false,true] {
                let path = fixture(text);
                let nope = AtomicBool::new(false);
                let run = if text { $text } else { $binary };
                let alias = if text { $text_alias } else { $binary_alias };
                let quote = if text { $qt } else { $qb };
                let o = opts();
                let mut out = Vec::new();
                let full = run(&path,o,&mut out,&nope).unwrap();
                assert_eq!((full.progress.accepted_prefix,full.progress.emitted_prefix,full.progress.response_bytes),(3,3,out.len() as u64));
                check_job(full.job,&path,full.progress.response_bytes);
                let line=lines(&out);
                assert_eq!(line.len(),11);
                assert!(std::str::from_utf8(line[0]).unwrap().contains(PROFILE));
                assert!(std::str::from_utf8(line[0]).unwrap().contains("\"diode_devices\":1,\"source_owner_ids\":"));
                check_diode_line(line[1],false); check_diode_line(line[4],true); check_diode_line(line[7],true);
                let mut alias_out=Vec::new();
                assert_eq!(alias(&path,o,&mut alias_out,&nope).unwrap(),full);
                assert_eq!(alias_out,out);
                let q=quote(o).unwrap().metadata;
                let mut small=o;
                small.slots.metadata_bytes=q.metadata_bytes-1;
                let qerr=quote(small).unwrap_err();
                assert_eq!(qerr.code,ResourceLedgerCodeV1::MetadataLimit);
                let mut no_bytes=Vec::new();
                let e=run(&path,small,&mut no_bytes,&nope).unwrap_err();
                assert_eq!(e.stage,NativePhysicsStageV1::Context);
                assert!(matches!(e.cause,$cause::Native(NativePhysicsCauseV1::Ledger{error}) if error.code==ResourceLedgerCodeV1::MetadataLimit));
                assert!(no_bytes.is_empty()&&e.job.is_none()&&e.frame.is_none());
                assert_eq!((e.progress.accepted_prefix,e.progress.emitted_prefix,e.progress.response_bytes),(0,0,0));

                // Actual cap one byte short of first observations frame; previously
                // metered state_begin is emitted but no state_end can be claimed.
                let begin=line[0].len();
                let need=begin+line[1].len();
                small=o;
                small.response_bytes=need as u64-1;
                let mut bytes=Vec::new();
                let e=run(&path,small,&mut bytes,&nope).unwrap_err();
                assert_eq!(e.stage,NativePhysicsStageV1::OutputState);
                assert_eq!(e.frame,Some($frame::StateBegin{ordinal:0}));
                assert_eq!(e.cause,$cause::Native(NativePhysicsCauseV1::ResponseLimit{need:need as u64,cap:small.response_bytes}));
                assert_eq!(bytes,&out[..begin]);
                assert_eq!((e.progress.accepted_prefix,e.progress.emitted_prefix,e.progress.response_bytes,e.progress.active_ordinal,e.progress.state_begin_emitted,e.progress.observations_emitted),(1,0,begin as u64,Some(0),false,0));
                check_job(e.job.unwrap(),&path,begin as u64);

                // Actual payload ledger one short at the same frame, not a synthetic quota.
                small=o;
                small.limits.payload_bytes=std::fs::metadata(&path).unwrap().len()+need as u64-1;
                let mut bytes=Vec::new();
                let e=run(&path,small,&mut bytes,&nope).unwrap_err();
                assert_eq!(e.stage,NativePhysicsStageV1::OutputState);
                assert!(matches!(e.cause,$cause::Native(NativePhysicsCauseV1::Ledger{error}) if error.code==ResourceLedgerCodeV1::PayloadLimit));
                assert_eq!(bytes,&out[..begin]);
                assert_eq!((e.progress.accepted_prefix,e.progress.emitted_prefix,e.progress.response_bytes),(1,0,begin as u64));
                check_job(e.job.unwrap(),&path,begin as u64);

                // Actual writer accepts 7 bytes then fails. The entire authorized
                // frame is charged, but complete prefix must remain zero.
                let mut sink=Partial{bytes:Vec::new(),prefix:begin,part:false};
                let e=run(&path,o,&mut sink,&nope).unwrap_err();
                assert!(sink.part);
                assert_eq!(e.frame,Some($frame::StateBegin{ordinal:0}));
                assert_eq!(e.cause,$cause::Native(NativePhysicsCauseV1::OutputIo));
                assert_eq!(sink.bytes,&out[..begin+7]);
                assert_eq!((e.progress.accepted_prefix,e.progress.emitted_prefix,e.progress.response_bytes),(1,0,need as u64));
                check_job(e.job.unwrap(),&path,need as u64);

                // Actual cancellation after flush of first complete state. No
                // duplicate advance or accepted future state can be emitted.
                let prefix=need+line[2].len()+line[3].len();
                let flag=AtomicBool::new(false);
                let mut sink=CancelAfter{bytes:Vec::new(),prefix,flag:&flag};
                let e=run(&path,o,&mut sink,&flag).unwrap_err();
                assert!(flag.load(Ordering::SeqCst));
                assert_eq!(e.stage,NativePhysicsStageV1::Advance);
                assert!($cancelled(&e.cause),"{:?}",e.cause);
                assert_eq!(sink.bytes,&out[..prefix]);
                assert_eq!((e.progress.accepted_prefix,e.progress.emitted_prefix,e.progress.response_bytes,e.progress.active_ordinal),(1,1,prefix as u64,None));
                check_job(e.job.unwrap(),&path,prefix as u64);
            }
        }
    }
}
check_observation!(diode_wire_strict_public_boundaries;
    run_native_physics_observation_v2,run_native_physics_text_observation_v2;
    run_native_physics_projected_observation_v2,run_native_physics_text_projected_observation_v2;
    quote_native_physics_observation_context_v2,quote_native_physics_text_observation_context_v2;
    NativePhysicsObservationCauseV2,NativePhysicsObservationFrameV2,strict_cancelled);
check_observation!(diode_wire_refined_public_boundaries;
    run_native_physics_refined_observation_v3,run_native_physics_text_refined_observation_v3;
    run_native_physics_projected_refined_observation_v3,run_native_physics_text_projected_refined_observation_v3;
    quote_native_physics_refined_observation_context_v3,quote_native_physics_text_refined_observation_context_v3;
    NativePhysicsRefinedObservationCauseV3,NativePhysicsRefinedObservationFrameV3,refined_cancelled);

#[test]
fn diode_wire_single_public_boundaries() {
    for text in [false, true] {
        let path = fixture(text);
        let flag = AtomicBool::new(false);
        let run = if text {
            run_native_physics_text_v1
        } else {
            run_native_physics_v1
        };
        let o = single();
        let mut out = Vec::new();
        let full = run(&path, o, &mut out, &flag).unwrap();
        assert_eq!(
            (
                full.accepted_prefix,
                full.emitted_prefix,
                full.response_bytes
            ),
            (3, 3, out.len() as u64)
        );
        check_job(full.job, &path, full.response_bytes);
        let line = lines(&out);
        assert_eq!(line.len(), 5);
        assert!(
            std::str::from_utf8(line[0])
                .unwrap()
                .contains("\"diode_devices\":1,\"source_owner_ids\":")
        );
        check_diode_line(line[1], false);
        check_diode_line(line[2], true);
        check_diode_line(line[3], true);
        assert!(std::str::from_utf8(line[0]).unwrap().contains(PROFILE));
        assert!(
            std::str::from_utf8(line[0])
                .unwrap()
                .contains("\"diode_devices\":1,\"source_owner_ids\":")
        );
        check_diode_line(line[1], false);
        let begin = line[0].len();
        let need = begin + line[1].len();
        let mut limited = o;
        limited.response_bytes = need as u64 - 1;
        let mut bytes = Vec::new();
        let e = run(&path, limited, &mut bytes, &flag).unwrap_err();
        assert_eq!(e.stage, NativePhysicsStageV1::OutputState);
        assert_eq!(
            e.cause,
            NativePhysicsCauseV1::ResponseLimit {
                need: need as u64,
                cap: limited.response_bytes
            }
        );
        assert_eq!(bytes, &out[..begin]);
        assert_eq!(
            (e.accepted_prefix, e.emitted_prefix, e.response_bytes),
            (1, 0, begin as u64)
        );
        check_job(e.job.unwrap(), &path, begin as u64);
        let mut sink = Partial {
            bytes: Vec::new(),
            prefix: begin,
            part: false,
        };
        let e = run(&path, o, &mut sink, &flag).unwrap_err();
        assert_eq!(e.cause, NativePhysicsCauseV1::OutputIo);
        assert_eq!(sink.bytes, &out[..begin + 7]);
        assert_eq!(
            (e.accepted_prefix, e.emitted_prefix, e.response_bytes),
            (1, 0, need as u64)
        );
        check_job(e.job.unwrap(), &path, need as u64);
    }
}

#[test]
fn diode_wire_live_receipts_reuse_default_native() {
    for text in [false, true] {
        let path = fixture(text);
        let flag = AtomicBool::new(false);
        let o = opts();
        let mut raw = Vec::new();
        let native = if text {
            run_native_physics_text_observation_v2
        } else {
            run_native_physics_observation_v2
        };
        let direct = native(&path, o, &mut raw, &flag).unwrap();
        let live = if text {
            run_native_physics_text_series_v1
        } else {
            run_native_physics_series_v1
        };
        let mut out = Vec::new();
        let actual = live(&path, o, selection(), &mut out, &flag);
        assert_eq!(direct.diode_devices, 1);
        assert_eq!(actual.native, Some(Ok(direct)));
        assert_eq!(actual.error, None);
        assert!(
            std::str::from_utf8(lines(&out)[0])
                .unwrap()
                .contains("\"diode_devices\":1,\"physical_scope\":\"selected-va-only\"")
        );
        assert!(actual.receipt.end_emitted);
        assert_eq!(
            (
                actual.receipt.projected_complete_prefix,
                actual.receipt.received_bytes,
                actual.receipt.projected_bytes
            ),
            (3, raw.len() as u64, out.len() as u64)
        );
        let mut input = selection();
        input.input_bytes = raw.len() as u64 - 1;
        let mut short = Vec::new();
        let input_refusal = live(&path, o, input, &mut short, &flag);
        assert!(matches!(
            input_refusal.error,
            Some(NativePhysicsSeriesErrorV1 {
                code: NativePhysicsSeriesErrorCodeV1::InputLimit,
                ..
            })
        ));
        assert!(
            !std::str::from_utf8(&short)
                .unwrap()
                .contains("\"kind\":\"end\"")
        );
        let mut cap = selection();
        cap.output_bytes = out.len() as u64 - 1;
        let mut bytes = Vec::new();
        let refuse = live(&path, o, cap, &mut bytes, &flag);
        assert_eq!(refuse.native, Some(Ok(direct)));
        assert!(matches!(
            refuse.error,
            Some(NativePhysicsSeriesErrorV1 {
                code: NativePhysicsSeriesErrorCodeV1::OutputLimit,
                ..
            })
        ));
        assert!(!refuse.receipt.end_emitted);
        assert_eq!(refuse.receipt.projected_complete_prefix, 3);
        assert_eq!(bytes, &out[..out.len() - lines(&out).last().unwrap().len()]);
        let mut raw = Vec::new();
        let native = if text {
            run_native_physics_text_refined_observation_v3
        } else {
            run_native_physics_refined_observation_v3
        };
        let direct = native(&path, o, &mut raw, &flag).unwrap();
        let live = if text {
            run_native_physics_text_refined_series_v2
        } else {
            run_native_physics_refined_series_v2
        };
        let mut out = Vec::new();
        let actual = live(&path, o, selection(), &mut out, &flag);
        assert_eq!(direct.diode_devices, 1);
        assert_eq!(actual.native, Some(Ok(direct)));
        assert_eq!(actual.error, None);
        assert!(
            std::str::from_utf8(lines(&out)[0])
                .unwrap()
                .contains("\"diode_devices\":1,\"physical_scope\":\"selected-va-only\"")
        );
        assert!(actual.receipt.series.end_emitted);
        assert_eq!(actual.receipt.refinement.completed_repairs, 0);
        assert_eq!(
            (
                actual.receipt.series.projected_complete_prefix,
                actual.receipt.series.received_bytes,
                actual.receipt.series.projected_bytes
            ),
            (3, raw.len() as u64, out.len() as u64)
        );
        let mut input = selection();
        input.input_bytes = raw.len() as u64 - 1;
        let mut short = Vec::new();
        let input_refusal = live(&path, o, input, &mut short, &flag);
        assert!(matches!(
            input_refusal.error,
            Some(NativePhysicsSeriesErrorV1 {
                code: NativePhysicsSeriesErrorCodeV1::InputLimit,
                ..
            })
        ));
        assert!(
            !std::str::from_utf8(&short)
                .unwrap()
                .contains("\"kind\":\"end\"")
        );
        let mut cap = selection();
        cap.output_bytes = out.len() as u64 - 1;
        let mut bytes = Vec::new();
        let refuse = live(&path, o, cap, &mut bytes, &flag);
        assert_eq!(refuse.native, Some(Ok(direct)));
        assert!(matches!(
            refuse.error,
            Some(NativePhysicsSeriesErrorV1 {
                code: NativePhysicsSeriesErrorCodeV1::OutputLimit,
                ..
            })
        ));
        assert!(!refuse.receipt.series.end_emitted);
        assert_eq!(refuse.receipt.series.projected_complete_prefix, 3);
        assert_eq!(bytes, &out[..out.len() - lines(&out).last().unwrap().len()]);
    }
}

fn check_diode_line(line: &[u8], history: bool) {
    let line = std::str::from_utf8(line).unwrap();
    let (_, piece) = line
        .split_once("\"diode\":{\"device_count\":1,\"absorbed_w\":")
        .unwrap();
    let (w, rest) = piece.split_once(",\"interval_work_j\":").unwrap();
    assert_eq!(w.parse::<f64>().unwrap(), 64.);
    let j = rest.split('}').next().unwrap();
    if history {
        assert_eq!(j.parse::<f64>().unwrap(), 64.);
    } else {
        assert_eq!(j, "null");
    }
}
fn replace_line(line: &[u8], old: &str, new: &str) -> Vec<u8> {
    let s = std::str::from_utf8(line).unwrap();
    assert!(s.contains(old));
    s.replacen(old, new, 1).into_bytes()
}
fn refuse_frame_v2(
    d: &NativePhysicsSeriesDecoderV2,
    bytes: &[u8],
    want: Option<NativePhysicsSeriesErrorCodeV1>,
) {
    let mut attempt = *d;
    let old = attempt.progress();
    let e = attempt.consume_frame(bytes).unwrap_err();
    if let Some(w) = want {
        assert_eq!(e.code, w, "{:?}", String::from_utf8_lossy(bytes));
    }
    assert_eq!(attempt.progress(), old);
}
#[test]
fn diode_recorded_decoder_actual_strict_and_refined_malformed_frames_transactional() {
    use NativePhysicsSeriesErrorCodeV1 as C;
    for refined in [false, true] {
        let path = fixture(true);
        let no = AtomicBool::new(false);
        let mut raw = Vec::new();
        if refined {
            run_native_physics_text_refined_observation_v3(&path, opts(), &mut raw, &no).unwrap();
        } else {
            run_native_physics_text_observation_v2(&path, opts(), &mut raw, &no).unwrap();
        }
        let frames = lines(&raw);
        let mut d = NativePhysicsSeriesDecoderV2::new(0);
        let h = frames[0];
        for bad in ["0", "4", "18446744073709551616"] {
            refuse_frame_v2(
                &d,
                &replace_line(
                    h,
                    "\"diode_devices\":1",
                    &format!("\"diode_devices\":{bad}"),
                ),
                if bad.len() < 2 {
                    Some(C::Protocol)
                } else {
                    None
                },
            );
        }
        refuse_frame_v2(
            &d,
            &replace_line(
                h,
                "\"diode_devices\":1",
                "\"diode_devices\":1,\"diode_devices\":1",
            ),
            Some(C::FrameSyntax),
        );
        let no_count = replace_line(h, ",\"diode_devices\":1", "");
        let mut missing_header = d;
        missing_header.consume_frame(&no_count).unwrap();
        refuse_frame_v2(&missing_header, frames[1], Some(C::Protocol));
        let header = d.consume_frame(h).unwrap().unwrap();
        match header {
            NativePhysicsSeriesEventV1::Header(h) => assert_eq!(h.diode_devices, 1),
            _ => panic!("header event"),
        }
        for i in [1usize, 4, 7] {
            while d.progress().frames < i as u64 {
                let ix = d.progress().frames as usize;
                d.consume_frame(frames[ix]).unwrap();
            }
            let frame = frames[i];
            let s = std::str::from_utf8(frame).unwrap();
            let (_, rest) = s.split_once(",\"diode\":{").unwrap();
            let body = rest.split('}').next().unwrap();
            let obj = format!(",\"diode\":{{{body}}}");
            let (_, w) = body.split_once(",\"absorbed_w\":").unwrap();
            let (w, j) = w.split_once(",\"interval_work_j\":").unwrap();
            refuse_frame_v2(&d, &replace_line(frame, &obj, ""), Some(C::Protocol));
            refuse_frame_v2(
                &d,
                &replace_line(frame, "\"device_count\":1", "\"device_count\":2"),
                Some(C::Protocol),
            );
            let wp = format!("\"absorbed_w\":{w}");
            for bad in ["-1.0", "1e400"] {
                refuse_frame_v2(
                    &d,
                    &replace_line(frame, &wp, &format!("\"absorbed_w\":{bad}")),
                    Some(C::Value),
                );
            }
            refuse_frame_v2(&d, &replace_line(frame, &wp, "\"absorbed_w\":NaN"), None);
            refuse_frame_v2(
                &d,
                &replace_line(
                    frame,
                    &obj,
                    &format!(
                        ",\"diode\":{{\"absorbed_w\":{w},\"device_count\":1,\"interval_work_j\":{j}}}"
                    ),
                ),
                Some(C::FrameSyntax),
            );
            let jp = format!("\"interval_work_j\":{j}");
            refuse_frame_v2(
                &d,
                &replace_line(
                    frame,
                    &jp,
                    if i == 1 {
                        "\"interval_work_j\":0.0"
                    } else {
                        "\"interval_work_j\":null"
                    },
                ),
                Some(C::Protocol),
            );
            if i > 1 {
                refuse_frame_v2(
                    &d,
                    &replace_line(frame, &jp, "\"interval_work_j\":-1.0"),
                    Some(C::Value),
                );
            }
            refuse_frame_v2(&d, &frame[..frame.len() - 1], Some(C::FrameExtent));
            let huge = vec![b'x'; NATIVE_PHYSICS_SERIES_FRAME_BYTES_V1 + 1];
            refuse_frame_v2(&d, &huge, Some(C::FrameExtent));
            d.consume_frame(frame).unwrap();
        }
        while !d.progress().ended {
            let ix = d.progress().frames as usize;
            d.consume_frame(frames[ix]).unwrap();
        }
        d.finish().unwrap();
        assert_eq!(d.progress().complete_prefix, 3);
        refuse_frame_v2(&d, frames[0], None);
    }
}
