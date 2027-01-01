//! Independently frozen actual Text4/schema6 resource and sink proof.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ledger_v1::*};
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
type O = NativePhysicsTextTimedPlanObservationOptionsV1;
type F = NativePhysicsTextTimedPlanObservationFrameV1;
type C = NativePhysicsTextTimedPlanObservationCauseV1;
type P = NativePhysicsTextTimedPlanObservationProgressV1;
type Pull<'j> = NativeMnaDrivenTimedEventPullV1<'j>;
type Session<'s, 'r, 'a, 'j, 'c> = NativePhysicsTextTimedPlanSessionV1<'s, 'r, 'a, 'j, 'c>;
type Stop = NativePhysicsTextTimedPlanConsumerStopV1;
static ID: AtomicU64 = AtomicU64::new(0);
static NO: AtomicBool = AtomicBool::new(false);
fn deck(nodes: u64, exterior: bool) -> String {
    let mut s = format!(
        "NVMNATEXT4 {nodes} {} {} 2 3 1 {} 0\n[topology]\n",
        2 * nodes,
        2 * nodes,
        2 * nodes
    );
    for n in 0..nodes {
        s += &format!("V {n} gnd\nG {n} gnd\n");
    }
    s += "[parameters]\n";
    for n in 0..nodes {
        s += &format!("{} 2 V\n{} 1 S\n", 2 * n, 2 * n + 1);
    }
    s += "[programs]\n0 1 2\n[driven]\n1\n[knots]\n0 s 1 s\n[amplitudes]\n1 S 1 S\n1 1 2\n[driven]\n1\n[knots]\n0 s 1 s\n[amplitudes]\n2 S 2 S\n[targets]\n";
    s += if exterior {
        "0 s 2 s 2 s\n"
    } else {
        "0 s 1 s 1 s\n"
    };
    s += "[methods]\nInitial BE Event\n[transitions]\n2 1\n[guess]\n";
    for _ in 0..nodes {
        s += "2 V\n";
    }
    for _ in 0..nodes {
        s += "-2 A\n";
    }
    s += "[end]\n";
    s
}
struct Temp(PathBuf);
impl Temp {
    fn new(s: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n5a3b2b-r-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&p, s).unwrap();
        Self(p)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
fn opt() -> O {
    O {
        limits: ResourceLimitsV1 {
            resident_bytes: 128 << 20,
            work_credits: 1_000_000_000,
            payload_bytes: 32 << 20,
            disk_bytes: 0,
            workers: 1,
        },
        slots: LedgerSlotsV1 {
            jobs: 1,
            owners: 128,
            pins: 256,
            reservations: 64,
            metadata_bytes: 8_000_000,
        },
        input_bytes: 65536,
        response_bytes: 1 << 20,
        selection: NativePhysicsObservationSelectionV2::All,
    }
}
fn direct_opt(o: O) -> NativePhysicsTextTimedPlanOptionsV1 {
    NativePhysicsTextTimedPlanOptionsV1 {
        limits: o.limits,
        slots: o.slots,
        input_bytes: o.input_bytes,
    }
}
struct Direct {
    nodes: u64,
}
impl NativePhysicsTextTimedPlanConsumerV1 for Direct {
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        assert_eq!(s.runner().current_as_slice().len(), 2 * self.nodes as usize);
        assert!(matches!(s.step().unwrap().outcome, Pull::Advanced { .. }));
        let p = s.runner().current_descriptor();
        let r = s.step().unwrap();
        assert!(r.selection.is_some());
        assert!(matches!(r.outcome, Pull::Event { .. }));
        assert_eq!(
            s.runner().current_descriptor().state.time_bits,
            p.state.time_bits
        );
        let j = s.job_snapshot().unwrap();
        assert!(matches!(
            s.step().unwrap().outcome,
            Pull::Finished { last_step_index: 2 }
        ));
        assert_eq!(s.job_snapshot().unwrap(), j);
        Ok(())
    }
}
#[derive(Clone, Copy)]
struct Base {
    job: ResourceJobSnapshotV1,
    current: NativeMnaDrivenAcceptedStateDescriptorV1,
    scratch: u64,
}
#[inline(never)]
fn baseline(t: &Temp, nodes: u64) -> Base {
    let r = run_native_physics_text_timed_plan_v1(
        t.path(),
        direct_opt(opt()),
        &mut Direct { nodes },
        &NO,
    )
    .unwrap();
    Base {
        job: r.job,
        current: r.summary.current,
        scratch: r.evidence.program_pins_actual_capacity_bytes
            + r.evidence.bound_programs_actual_capacity_bytes
            + r.evidence.rows_actual_capacity_bytes,
    }
}
#[inline(never)]
fn success(t: &Temp, o: O, out: &mut Vec<u8>) -> NativePhysicsTextTimedPlanObservationRunReceiptV1 {
    run_native_physics_text_timed_plan_observation_v1(t.path(), o, out, &NO).unwrap()
}
fn fee(nodes: u64) -> u128 {
    let n = 2 * nodes as u128;
    256 + 3 * (256 + 128 + 128 * n.div_ceil(32) + 8 * n) + 64 + 192
}
#[test]
fn n5a3b2b_r_actual_wide_output_exact_work_and_payload() {
    let text = deck(17, false);
    let t = Temp::new(&text);
    let direct = baseline(&t, 17);
    let mut out = Vec::new();
    let r = success(&t, opt(), &mut out);
    let p = r.progress;
    assert_eq!(r.file.summary.current, direct.current);
    assert_eq!(r.file.job.work_spent - direct.job.work_spent, fee(17));
    assert_eq!(
        r.file.job.payload_spent - direct.job.payload_spent,
        out.len() as u64
    );
    assert_eq!(r.file.job.pending_bytes, direct.scratch);
    assert_eq!(
        (
            r.file.job.pinned_bytes,
            r.file.job.distinct_pins,
            r.file.job.live_reservations
        ),
        (
            direct.job.pinned_bytes,
            direct.job.distinct_pins,
            direct.job.live_reservations
        )
    );
    assert_eq!(
        (
            p.accepted_prefix,
            p.emitted_prefix,
            p.committed_event_prefix,
            p.emitted_event_prefix,
            p.attempted_pulls
        ),
        (3, 3, 1, 1, 3)
    );
    assert!(p.terminal_confirmed && p.exhausted && p.footer_emitted);
    assert_eq!(p.response_bytes, out.len() as u64);
    assert_eq!(p.flushed_bytes, p.response_bytes);
    let s = std::str::from_utf8(&out).unwrap();
    assert_eq!(s.lines().count(), 14);
    assert_eq!(s.matches("\"kind\":\"observations\"").count(), 6);
    assert_eq!(s.matches("\"count\":32,\"values\":").count(), 3);
    assert_eq!(
        s.matches("\"first_index\":32,\"count\":2,\"values\":")
            .count(),
        3
    );
}
#[derive(Clone, Copy)]
struct Cut {
    start: u64,
    end: u64,
    frame: F,
    accepted: u64,
    emitted: u64,
    events: u64,
    active: Option<u64>,
    observed: u64,
}
fn cuts(out: &[u8]) -> Vec<Cut> {
    let mut offset = 0u64;
    let mut cuts = Vec::new();
    let mut ordinal = 0u64;
    let mut emitted = 0;
    let mut active = None;
    let mut observed = 0;
    for (i, raw) in out.split_inclusive(|b| *b == b'\n').enumerate() {
        let line = std::str::from_utf8(raw).unwrap();
        let f = if i == 0 {
            F::Header
        } else if line.contains("\"kind\":\"state_begin\"") {
            F::StateBegin { ordinal }
        } else if line.contains("\"kind\":\"observations\"") {
            F::Observations {
                ordinal,
                start: observed,
                count: if observed == 0 { 32 } else { 2 },
            }
        } else if line.contains("\"kind\":\"state_end\"") {
            F::StateEnd { ordinal }
        } else {
            assert!(line.contains("\"kind\":\"end\""));
            F::End
        };
        let accepted = if matches!(f, F::End) { 3 } else { ordinal + 1 };
        let events = u64::from(accepted == 3);
        let end = offset + raw.len() as u64;
        cuts.push(Cut {
            start: offset,
            end,
            frame: f,
            accepted,
            emitted,
            events,
            active,
            observed,
        });
        match f {
            F::StateBegin { .. } => active = Some(ordinal),
            F::Observations { count, .. } => observed += count,
            F::StateEnd { .. } => {
                emitted += 1;
                ordinal += 1;
                active = None;
                observed = 0;
            }
            _ => {}
        }
        offset = end;
    }
    cuts
}
fn assert_cut(p: P, c: Cut) {
    assert_eq!(
        (
            p.accepted_prefix,
            p.emitted_prefix,
            p.committed_event_prefix,
            p.emitted_event_prefix
        ),
        (c.accepted, c.emitted, c.events, u64::from(c.emitted == 3))
    );
    assert_eq!(p.active_ordinal, c.active);
    assert_eq!(p.observations_emitted, c.observed);
    assert_eq!(p.state_begin_emitted, c.active.is_some());
    assert!(!p.footer_emitted);
}
#[inline(never)]
fn cap_case(t: &Temp, c: Cut, cap: u64, expected: &[u8]) {
    let mut o = opt();
    o.response_bytes = cap;
    let mut out = Vec::new();
    let e =
        run_native_physics_text_timed_plan_observation_v1(t.path(), o, &mut out, &NO).unwrap_err();
    let err = e.output.unwrap();
    assert_eq!(err.frame, Some(c.frame));
    assert_eq!(err.cause, C::ResponseLimit { need: c.end, cap });
    assert_eq!(e.progress.response_bytes, c.start);
    assert_eq!(e.progress.flushed_bytes, c.start);
    assert_eq!(out, &expected[..c.start as usize]);
    assert_cut(e.progress, c);
    let file = e.file.as_ref().unwrap();
    assert_eq!(
        file.job.unwrap().payload_spent,
        std::fs::metadata(t.path()).unwrap().len() + c.start
    );
}
#[test]
fn n5a3b2b_r_actual_caps_every_frame() {
    let t = Temp::new(&deck(17, false));
    let mut out = Vec::new();
    let full = success(&t, opt(), &mut out).progress;
    let cs = cuts(&out);
    assert_eq!(cs.len(), 14);
    for c in cs {
        cap_case(&t, c, c.start, &out);
        cap_case(&t, c, c.end - 1, &out);
    }
    let mut exact = opt();
    exact.response_bytes = full.response_bytes;
    let mut again = Vec::new();
    assert_eq!(success(&t, exact, &mut again).progress, full);
    assert_eq!(again, out);
}
struct Sink {
    data: Vec<u8>,
    limit: usize,
    flush_failure: bool,
}
impl Write for Sink {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        let n = if self.flush_failure {
            b.len()
        } else {
            b.len().min(self.limit.saturating_sub(self.data.len()))
        };
        if n == 0 {
            return Err(io::Error::other("actual partial write"));
        }
        self.data.extend_from_slice(&b[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        if self.flush_failure && self.data.len() > self.limit {
            Err(io::Error::other("actual flush refusal"))
        } else {
            Ok(())
        }
    }
}
#[inline(never)]
fn sink_case(t: &Temp, c: Cut, bytes: &[u8], flush: bool) {
    let mut sink = Sink {
        data: Vec::new(),
        limit: c.start as usize + if flush { 0 } else { 7 },
        flush_failure: flush,
    };
    let e = run_native_physics_text_timed_plan_observation_v1(t.path(), opt(), &mut sink, &NO)
        .unwrap_err();
    let err = e.output.unwrap();
    assert_eq!((err.frame, err.cause), (Some(c.frame), C::OutputIo));
    assert_eq!(e.progress.response_bytes, c.end);
    assert_eq!(e.progress.flushed_bytes, c.start);
    assert_cut(e.progress, c);
    let actual = if flush {
        c.end as usize
    } else {
        c.start as usize + 7
    };
    assert_eq!(sink.data, &bytes[..actual]);
    assert_eq!(
        e.file.as_ref().unwrap().job.unwrap().payload_spent,
        std::fs::metadata(t.path()).unwrap().len() + c.end
    );
}
#[test]
fn n5a3b2b_r_actual_partial_second_chunk_and_event_flush() {
    let t = Temp::new(&deck(17, false));
    let mut out = Vec::new();
    let _ = success(&t, opt(), &mut out).progress;
    let c = cuts(&out);
    for cut in c {
        if matches!(
            cut.frame,
            F::Observations {
                ordinal: 0,
                start: 32,
                ..
            } | F::StateBegin { ordinal: 2 }
                | F::StateEnd { ordinal: 2 }
                | F::End
        ) {
            sink_case(&t, cut, &out, false);
            sink_case(&t, cut, &out, true);
        }
    }
}
#[test]
fn n5a3b2b_r_invalid_range_eof_and_actual_failed_pull() {
    let t = Temp::new(&deck(1, false));
    let mut o = opt();
    o.selection = NativePhysicsObservationSelectionV2::Range { start: 1, count: 2 };
    let mut out = Vec::new();
    let e =
        run_native_physics_text_timed_plan_observation_v1(t.path(), o, &mut out, &NO).unwrap_err();
    assert!(out.is_empty());
    assert_eq!(
        e.output.unwrap().cause,
        C::ObserveRange {
            start: 1,
            count: 2,
            unknowns: 2
        }
    );
    assert_eq!(e.progress.accepted_prefix, 1);
    assert_eq!(e.progress.current_step_index, Some(0));
    assert_eq!(e.progress.attempted_pulls, 0);
    assert!(!e.progress.header_emitted);
    let t = Temp::new(&format!("{}trailing", deck(1, false)));
    let e = run_native_physics_text_timed_plan_observation_v1(t.path(), opt(), &mut out, &NO)
        .unwrap_err();
    assert!(out.is_empty());
    assert_eq!(e.progress, P::default());
    assert!(e.output.is_none());
    assert_eq!(
        e.file.unwrap().stage,
        NativePhysicsTextTimedPlanStageV1::End
    );
    let t = Temp::new(&deck(1, true));
    let e = run_native_physics_text_timed_plan_observation_v1(t.path(), opt(), &mut out, &NO)
        .unwrap_err();
    assert!(e.output.is_none());
    let p = e.progress;
    assert_eq!(
        (
            p.accepted_prefix,
            p.emitted_prefix,
            p.attempted_pulls,
            p.committed_event_prefix
        ),
        (1, 1, 1, 0)
    );
    assert!(p.failure_emitted && p.footer_emitted && !p.exhausted && !p.terminal_confirmed);
    let s = std::str::from_utf8(&out).unwrap();
    assert_eq!(s.matches("\"kind\":\"failure\"").count(), 1);
    assert!(s.contains("\"attempted_ordinal\":1"));
    assert!(s.contains("\"outcome\":\"error\",\"complete\":false"));
    assert!(matches!(
        e.file.unwrap().cause,
        NativePhysicsTextTimedPlanCauseV1::Consumer {
            last_step_error: Some(_),
            ..
        }
    ));
}
#[inline(never)]
fn metadata_run(t: &Temp, o: O, ok: bool) {
    let mut out = Vec::new();
    let r = run_native_physics_text_timed_plan_observation_v1(t.path(), o, &mut out, &NO);
    if ok {
        assert!(r.unwrap().progress.footer_emitted);
    } else {
        let e = r.unwrap_err();
        assert!(out.is_empty());
        assert_eq!(e.progress, P::default());
        assert!(e.output.is_none());
        assert!(
            matches!(e.file.unwrap().cause,NativePhysicsTextTimedPlanCauseV1::Ingress{cause:NativePhysicsCauseV1::Ledger{error}} if error.code==ResourceLedgerCodeV1::MetadataLimit)
        );
    }
}
#[test]
fn n5a3b2b_r_actual_metadata_quote_exact_one_short() {
    let t = Temp::new(&deck(1, false));
    let mut o = opt();
    let q = quote_native_physics_text_timed_plan_observation_context_v1(o).unwrap();
    assert_eq!(
        q.metadata.shell_bytes,
        NATIVE_PHYSICS_TEXT_TIMED_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1
    );
    o.slots.metadata_bytes = q.metadata.metadata_bytes;
    metadata_run(&t, o, true);
    o.slots.metadata_bytes -= 1;
    metadata_run(&t, o, false);
}
// Independent post-code regression for source audit HOLD, appended to
// exact frozen public R fixture, without changing any original assertion.
#[test]
fn n5a3b2b_r_actual_exterior_sample_preserves_nested_drive_metadata() {
    let t = Temp::new(&deck(1, true));
    let mut out = Vec::new();
    let e = run_native_physics_text_timed_plan_observation_v1(t.path(), opt(), &mut out, &NO)
        .unwrap_err();
    assert!(e.output.is_none());
    assert_eq!(
        (
            e.progress.accepted_prefix,
            e.progress.emitted_prefix,
            e.progress.attempted_pulls
        ),
        (1, 1, 1)
    );
    let f = e.file.as_ref().unwrap();
    let NativePhysicsTextTimedPlanCauseV1::Consumer {
        last_step_error:
            Some(NativeMnaDrivenTimedEventRosterErrorV1::Timed {
                selection: None,
                error:
                    NativeMnaDrivenTimedEventErrorV1::Advance {
                        selection,
                        error:
                            NativeMnaDrivenTrajectoryErrorV1::Lower {
                                error:
                                    NativeMnaDrivenAcceptanceErrorV1::Sample {
                                        error: NativeMnaDrivePwlErrorV1::Drive(drive),
                                        ..
                                    },
                                ..
                            },
                    },
            }),
        ..
    } = &f.cause
    else {
        panic!("actual exterior sample Drive failure required");
    };
    assert_eq!(selection.ordinal, 1);
    assert_eq!(selection.target_time_bits, 2f64.to_bits());
    assert_eq!(drive.stage, NativeMnaDriveStageV1::Lookup);
    assert!(
        matches!(drive.cause,NativeMnaDriveCauseV1::Input{code:NativeMnaDriveCodeV1::OutOfRange,raw_word:Some(w),..} if w==2f64.to_bits())
    );
    let s = std::str::from_utf8(&out).unwrap();
    let failure = s
        .lines()
        .find(|l| l.contains("\"kind\":\"failure\""))
        .unwrap();
    assert!(failure.contains("\"class\":\"advance\",\"cause\":\"sample\",\"code\":\"OutOfRange\",\"lower_stage\":\"lookup\""));
    assert!(failure.contains("\"schedule_selection\":{\"ordinal\":1,\"target_time_bits\":\"4000000000000000\",\"method_tag\":1,\"work\":"));
    assert!(failure.ends_with(
        "\"roster_selection\":null,\"lookup_active_work\":null,\"schedule_error\":null}"
    ));
    assert!(
        e.progress.failure_emitted && e.progress.footer_emitted && !e.progress.terminal_confirmed
    );
}
