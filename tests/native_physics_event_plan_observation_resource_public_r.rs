//! N4d3b independent, pre-code actual resource and writer tests.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ledger_v1::*};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static ID: AtomicU64 = AtomicU64::new(0);
type Options = NativePhysicsTextEventPlanOptionsV1;
type Session<'s, 'r, 'a, 'j, 'c> = NativePhysicsTextEventPlanSessionV1<'s, 'r, 'a, 'j, 'c>;
type Stop = NativePhysicsTextEventPlanConsumerStopV1;
type Status = NativeMnaAdaptiveBeGuardTransitionRosterStatusV1;
const FIRST: &str =
    "0.015625 s 0.125 s 0.125 s 1 s 0.125 V 0.75 A 0 1 1 4 0 V rising 2 V 0.0625 s 0";
const NEXT: &str =
    "0.015625 s 0.125 s 0.125 s 0.375 s 0.125 V 0.75 A 0 1 2 4 2 A rising 3 A 0.0625 s 0";
fn deck(rows: &str, count: u64) -> String {
    format!(
        "NVMNATEXT3 1 3 4 1 4 3 3 {count}\n[topology]\nV 0 gnd\nR 0 gnd\nL 0 gnd\n[parameters]\n0 99 V\n1 1 ohm\n2 1 H 1 A\n[driven]\n0\n[left-knots]\n0 s\n0.5 s\n1 s\n2 s\n[left-amplitudes]\n1 V\n5 V\n1 V\n1 V\n[right-knots]\n0 s\n0.125 s\n2 s\n[right-amplitudes]\n3 V\n3 V\n3 V\n[initial-guess]\n1 V\n-2 A\n1 A\n[event-guess]\n3 V\n-4.21875 A\n1.21875 A\n[initial-segment]\n0 s {FIRST}\n[transitions]\n{rows}[end]\n"
    )
}
struct Temp(PathBuf);
impl Temp {
    fn new(text: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n4d3a-r-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&p, text).unwrap();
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
fn options() -> Options {
    Options {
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
            reservations: 64,
            pins: 256,
            metadata_bytes: 2_000_000,
        },
        input_bytes: 65536,
    }
}
#[derive(Default)]
struct Inspect {
    calls: u64,
    mode: u8,
    before: Option<ResourceJobSnapshotV1>,
}
impl NativePhysicsTextEventPlanConsumerV1 for Inspect {
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        assert_eq!(self.calls, 1);
        let e = s.evidence();
        assert_eq!(e.roster.descriptor, s.roster().descriptor());
        assert_eq!(
            e.roster.descriptor.row_count,
            if self.mode == 0 { 0 } else { 1 }
        );
        assert_ne!(
            e.left.descriptor.drive_owner_ids,
            e.right.descriptor.drive_owner_ids
        );
        assert_ne!(e.initial_guess_owner_id, e.event_guess_owner_id);
        assert_eq!(e.event_guess_owner_id, s.event_guess().owner_id());
        assert_eq!(s.event_guess().as_slice(), &[3., -135. / 32., 39. / 32.]);
        let snap = s.job_snapshot().unwrap();
        assert_eq!(snap.pending_bytes, e.row_actual_capacity_bytes);
        assert_eq!(
            snap.live_reservations,
            u32::from(e.row_requested_bytes != 0)
        );
        assert_eq!(snap.payload_spent, e.file_bytes);
        self.before = Some(snap);
        if self.mode == 0 {
            assert_eq!(s.runner().status(), Status::Complete);
            let r = s.step().unwrap();
            assert!(matches!(
                r.outcome,
                NativeMnaAdaptiveBeGuardTransitionRosterStepOutcomeV1::Terminal
            ));
            assert_eq!(s.job_snapshot().unwrap(), snap);
        } else if self.mode >= 2 {
            let r = s.step().unwrap();
            assert!(r.selection.is_none());
            assert_eq!(s.runner().status(), Status::EndpointReady);
            let fine = s
                .runner()
                .segment_cursor()
                .unwrap()
                .pending_endpoint()
                .unwrap()
                .endpoint_descriptor()
                .state;
            if self.mode == 4 {
                let err = match s.step() {
                    Err(error) => error,
                    Ok(_) => panic!("invalid immutable restart policy"),
                };
                assert!(matches!(
                    &err.cause,
                    NativeMnaAdaptiveBeGuardTransitionRosterStepCauseV1::Restart { .. }
                ));
                assert_eq!(s.runner().next_ordinal(), 0);
                assert_eq!(s.runner().status(), Status::RestartPending);
                let p = s.runner().pending_restart().unwrap();
                assert_eq!(
                    p.event_descriptor().state.predecessor_lineage_id,
                    Some(fine.lineage_id)
                );
                assert_eq!(p.event_descriptor().state.time_bits, fine.time_bits);
                assert_eq!(
                    p.event_descriptor().state.method,
                    NativeMnaEvaluationMethodV1::Event
                );
                assert!(std::ptr::eq(p.event_as_slice(), s.event_guess().as_slice()));
            } else {
                let r = s.step().unwrap();
                assert_eq!(r.selection.unwrap().authorized, 64);
                assert_eq!(s.runner().next_ordinal(), 1);
                assert_eq!(s.runner().status(), Status::Complete);
            }
        }
        if self.mode == 3 {
            Err(NativePhysicsTextEventPlanConsumerStopV1)
        } else {
            Ok(())
        }
    }
}
#[inline(never)]
fn receipt(text: &str, mode: u8) -> ResourceJobSnapshotV1 {
    let t = Temp::new(text);
    let mut c = Inspect {
        mode,
        ..Default::default()
    };
    let result = run_native_physics_text_event_plan_v1(t.path(), options(), &mut c, &NO);
    let r = result.as_ref().unwrap();
    assert_eq!(c.calls, 1);
    r.job
}
type O = NativePhysicsTextEventPlanObservationOptionsV1;
type P = NativePhysicsTextEventPlanObservationProgressV1;
type OS = NativePhysicsTextEventPlanObservationStageV1;
type OC = NativePhysicsTextEventPlanObservationCauseV1;
type F = NativePhysicsTextEventPlanObservationFrameV1;
fn obs_options() -> O {
    let o = options();
    O {
        limits: o.limits,
        slots: o.slots,
        input_bytes: o.input_bytes,
        response_bytes: 1 << 20,
        selection: NativePhysicsObservationSelectionV2::All,
    }
}
fn ordinary() -> String {
    deck(&format!("0 R {NEXT}\n"), 1)
}
fn counts(p: P) -> (u64, u64, u64, u64, u64, u64, u64, u64, u64, u64, u64) {
    (
        p.accepted_prefix,
        p.retained_prefix,
        p.emitted_accepted_prefix,
        p.emitted_retained_prefix,
        p.emitted_prefix,
        p.completed_actions,
        p.emitted_actions,
        p.committed_event_prefix,
        p.committed_begin_prefix,
        p.emitted_event_prefix,
        p.emitted_begin_prefix,
    )
}
#[inline(never)]
fn output_success(t: &Temp, o: O) -> (ResourceJobSnapshotV1, P, Vec<u8>) {
    let mut out = Vec::new();
    let result = run_native_physics_text_event_plan_observation_v1(t.path(), o, &mut out, &NO);
    let r = result.as_ref().unwrap();
    (r.file.job, r.progress, out)
}
#[test]
fn n4d3b_r_actual_file_comparator_output_fee_and_schema5_prefix() {
    let text = ordinary();
    let baseline = receipt(&text, 2);
    let t = Temp::new(&text);
    let (job, progress, out) = output_success(&t, obs_options());
    assert_eq!(counts(progress), (2, 2, 2, 2, 4, 2, 2, 1, 1, 1, 1));
    assert_eq!(progress.status, Some(Status::Complete));
    assert_eq!(progress.next_ordinal, 1);
    assert!(progress.header_emitted && progress.footer_emitted);
    assert_eq!(progress.response_bytes, out.len() as u64);
    assert_eq!(progress.flushed_bytes, out.len() as u64);
    assert_eq!(
        job.work_spent - baseline.work_spent,
        256 + 2 * 256 + 4 * (192 + 128 + 8 * 3 + 128) + 192
    );
    assert_eq!(job.payload_spent - baseline.payload_spent, out.len() as u64);
    assert_eq!(job.pinned_bytes, baseline.pinned_bytes);
    assert_eq!(job.pending_bytes, baseline.pending_bytes);
    assert_eq!(job.distinct_pins, baseline.distinct_pins);
    let wire = std::str::from_utf8(&out).unwrap();
    assert_eq!(wire.lines().count(), 16);
    assert!(
        wire.lines()
            .all(|l| l.starts_with("{\"schema\":5,") && l.len() < 4096)
    );
    assert_eq!(wire.matches("\"committed\":false").count(), 2);
    assert_eq!(wire.matches("\"committed\":true").count(), 2);
    assert_eq!(wire.matches("\"role\":\"event\"").count(), 1);
    assert_eq!(wire.matches("\"role\":\"retained_midpoint\"").count(), 1);
    assert_eq!(wire.matches("\"role\":\"retained_fine\"").count(), 1);
}
struct CapEvidence {
    progress: P,
    output: Option<NativePhysicsTextEventPlanObservationOutputErrorV1>,
    job: Option<ResourceJobSnapshotV1>,
    metadata_limit: bool,
}
#[inline(never)]
fn cap_case(text: &str, option: O) -> CapEvidence {
    let t = Temp::new(text);
    let mut out = Vec::new();
    let result = run_native_physics_text_event_plan_observation_v1(t.path(), option, &mut out, &NO);
    let e = result.as_ref().unwrap_err();
    assert!(out.is_empty());
    // Every original cap case required an actual file error. Retain the
    // exact nested metadata error discriminant and actual job snapshot only.
    let f = e.file.as_ref().unwrap();
    CapEvidence {
        progress: e.progress,
        output: e.output,
        job: f.job,
        metadata_limit: matches!(&f.cause,NativePhysicsTextEventPlanCauseV1::Ingress{cause:NativePhysicsCauseV1::Ledger{error}} if error.code==ResourceLedgerCodeV1::MetadataLimit),
    }
}
#[test]
fn n4d3b_r_one_short_header_and_exact_metadata_and_range() {
    let text = ordinary();
    let baseline = receipt(&deck("", 0), 0);
    let one_before = receipt(&text, 1);
    let t = Temp::new(&text);
    let (_, _, out) = output_success(&t, obs_options());
    let header_len = out.iter().position(|b| *b == b'\n').unwrap() as u64 + 1;
    let mut o = obs_options();
    o.response_bytes = header_len - 1;
    let e = cap_case(&text, o);
    assert_eq!(counts(e.progress), (1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0));
    assert_eq!(
        e.output.unwrap().cause,
        OC::ResponseLimit {
            need: header_len,
            cap: header_len - 1
        }
    );
    assert_eq!(e.job.unwrap().work_spent, one_before.work_spent + 256);
    assert_eq!(e.progress.response_bytes, 0);
    let mut o = obs_options();
    o.limits.payload_bytes = text.len() as u64 + header_len - 1;
    let e = cap_case(&text, o);
    assert!(
        matches!(e.output.unwrap().cause,OC::Ledger{error} if error.code==ResourceLedgerCodeV1::PayloadLimit)
    );
    assert_eq!(e.job.unwrap().work_spent, one_before.work_spent + 256);
    let mut o = obs_options();
    o.limits.work_credits = one_before.work_spent + 255;
    let e = cap_case(&text, o);
    assert!(
        matches!(e.output.unwrap().cause,OC::Ledger{error} if error.code==ResourceLedgerCodeV1::WorkLimit)
    );
    assert_eq!(e.job.unwrap().work_spent, one_before.work_spent);
    assert_eq!(e.progress.accepted_prefix, 1);
    let mut o = obs_options();
    o.selection = NativePhysicsObservationSelectionV2::Range { start: 2, count: 2 };
    let e = cap_case(&text, o);
    let x = e.output.unwrap();
    assert_eq!(
        (x.stage, x.cause),
        (
            OS::Options,
            OC::ObserveRange {
                start: 2,
                count: 2,
                unknowns: 3
            }
        )
    );
    assert_eq!(e.job.unwrap().work_spent, one_before.work_spent);
    let mut o = obs_options();
    let q = quote_native_physics_text_event_plan_observation_context_v1(o).unwrap();
    assert_eq!(
        q.metadata.shell_bytes,
        NATIVE_PHYSICS_TEXT_EVENT_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1
    );
    assert!(q.metadata.shell_bytes >= NATIVE_PHYSICS_TEXT_EVENT_PLAN_METADATA_SHELL_BYTES_V1);
    o.slots.metadata_bytes = q.metadata.metadata_bytes;
    let empty = Temp::new(&deck("", 0));
    let (job, _, _) = output_success(&empty, o);
    assert_eq!(
        job.work_spent - baseline.work_spent,
        256 + 192 + 152 + 128 + 192
    );
    o.slots.metadata_bytes -= 1;
    let e = cap_case(&deck("", 0), o);
    assert!(e.output.is_none());
    assert_eq!(e.progress, P::default());
    assert!(e.metadata_limit);
}
struct Sink {
    all: Vec<u8>,
    trigger: &'static str,
    partial: bool,
    tripped: bool,
    flushed: u64,
}
impl std::io::Write for Sink {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        if self.tripped && self.partial {
            return Err(std::io::Error::other("actual partial write"));
        }
        let cut = std::str::from_utf8(b).unwrap_or("").contains(self.trigger);
        let n = if cut && self.partial {
            b.len() / 2
        } else {
            b.len()
        };
        if cut {
            self.tripped = true;
        }
        self.all.extend_from_slice(&b[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        if self.tripped && !self.partial {
            return Err(std::io::Error::other("actual flush failure"));
        }
        self.flushed = self.all.len() as u64;
        Ok(())
    }
}
fn sink(trigger: &'static str, partial: bool) -> Sink {
    Sink {
        all: Vec::new(),
        trigger,
        partial,
        tripped: false,
        flushed: 0,
    }
}
fn no_footer(s: &Sink) {
    assert!(
        !std::str::from_utf8(&s.all)
            .unwrap()
            .contains("\"kind\":\"end\"")
    );
}
#[test]
fn n4d3b_r_event_action_flush_failure_real_commit_not_emission() {
    let t = Temp::new(&ordinary());
    let mut s = sink("\"event_committed\":true", false);
    let result =
        run_native_physics_text_event_plan_observation_v1(t.path(), obs_options(), &mut s, &NO);
    let e = result.as_ref().unwrap_err();
    assert!(s.tripped);
    no_footer(&s);
    assert_eq!(e.output.unwrap().frame, Some(F::Action { action: 1 }));
    assert_eq!(counts(e.progress), (2, 2, 1, 2, 3, 2, 1, 1, 1, 0, 0));
    assert_eq!(e.progress.next_ordinal, 1);
    assert_eq!(e.progress.active_action, Some(1));
    assert_eq!(e.progress.flushed_bytes, s.flushed);
    assert_eq!(e.progress.response_bytes, s.all.len() as u64);
    assert!(e.progress.response_bytes > e.progress.flushed_bytes);
    let f = e.file.as_ref().unwrap();
    assert!(matches!(
        &f.cause,
        NativePhysicsTextEventPlanCauseV1::Consumer {
            stop_requested: true,
            last_step_error: None
        }
    ));
    assert_eq!(f.summary.as_ref().unwrap().status, Status::Complete);
}
fn multichunk() -> String {
    use std::fmt::Write;
    // Actual 12 independent V/R/L branches. 12 voltage + 24
    // branch-current unknowns, exact initial voltages1 and V/L currents -2/+1, no Event authored.
    let n = 12u64;
    let mut s = format!(
        "NVMNATEXT3 {n} {} {} 1 2 2 {} 0\n[topology]\n",
        3 * n,
        4 * n,
        3 * n
    );
    for i in 0..n {
        writeln!(s, "V {i} gnd\nR {i} gnd\nL {i} gnd").unwrap();
    }
    s.push_str("[parameters]\n");
    for i in 0..n {
        writeln!(
            s,
            "{} 1 V\n{} 1 ohm\n{} 1 H 1 A",
            3 * i,
            3 * i + 1,
            3 * i + 2
        )
        .unwrap();
    }
    s.push_str("[driven]\n0\n[left-knots]\n0 s\n2 s\n[left-amplitudes]\n1 V\n1 V\n[right-knots]\n0 s\n2 s\n[right-amplitudes]\n2 V\n2 V\n[initial-guess]\n");
    for _ in 0..n {
        s.push_str("1 V\n");
    }
    for _ in 0..n {
        s.push_str("-2 A\n1 A\n");
    }
    s.push_str("[event-guess]\n");
    for _ in 0..n {
        s.push_str("1 V\n");
    }
    for _ in 0..n {
        s.push_str("-2 A\n1 A\n");
    }
    writeln!(s, "[initial-segment]\n0 s {FIRST}\n[transitions]\n[end]").unwrap();
    s
}
#[test]
fn n4d3b_r_actual_second_chunk_partial_write_no_false_group() {
    let text = multichunk();
    let t = Temp::new(&text);
    let mut s = sink("\"first_index\":32", true);
    let e = run_native_physics_text_event_plan_observation_v1(t.path(), obs_options(), &mut s, &NO)
        .unwrap_err();
    assert!(s.tripped);
    no_footer(&s);
    let x = e.output.unwrap();
    assert_eq!(x.cause, OC::OutputIo);
    assert_eq!(
        x.frame,
        Some(F::Observations {
            ordinal: 0,
            start: 32,
            count: 4
        })
    );
    assert_eq!(counts(e.progress), (1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0));
    assert_eq!(
        (e.progress.active_ordinal, e.progress.observations_emitted),
        (Some(0), 32)
    );
    assert!(e.progress.state_begin_emitted);
    assert_eq!(e.progress.flushed_bytes, s.flushed);
    assert!(e.progress.response_bytes > s.all.len() as u64);
    assert_eq!(
        e.file.unwrap().job.unwrap().payload_spent,
        text.len() as u64 + e.progress.response_bytes
    );
}
#[test]
fn n4d3b_r_real_pending_event_failure_stream_and_coexisting_sink_failure() {
    let text = deck(
        &format!("0 R {}\n", NEXT.replacen("0.015625 s", "0 s", 1)),
        1,
    );
    let t = Temp::new(&text);
    assert_pending_stream(&t);
    assert_pending_sink_failure(&t);
}
#[inline(never)]
fn assert_pending_stream(t: &Temp) {
    let mut out = Vec::new();
    let result =
        run_native_physics_text_event_plan_observation_v1(t.path(), obs_options(), &mut out, &NO);
    let e = result.as_ref().unwrap_err();
    assert!(e.output.is_none());
    assert_eq!(counts(e.progress), (2, 2, 2, 2, 4, 2, 2, 1, 0, 1, 0));
    assert!(e.progress.footer_emitted);
    assert_eq!(
        (e.progress.status, e.progress.next_ordinal),
        (Some(Status::RestartPending), 0)
    );
    let wire = std::str::from_utf8(&out).unwrap();
    assert!(wire.contains("\"failure\":\"restart\""));
    assert!(wire.contains("\"outcome\":\"error\""));
    let f = e.file.as_ref().unwrap();
    assert!(matches!(
        &f.cause,
        NativePhysicsTextEventPlanCauseV1::Consumer {
            last_step_error: Some(_),
            ..
        }
    ));
    assert_eq!(
        f.summary.as_ref().unwrap().current.state.method,
        NativeMnaEvaluationMethodV1::Event
    );
}
#[inline(never)]
fn assert_pending_sink_failure(t: &Temp) {
    let mut s = sink("\"event_committed\":true", false);
    let result =
        run_native_physics_text_event_plan_observation_v1(t.path(), obs_options(), &mut s, &NO);
    let e = result.as_ref().unwrap_err();
    assert!(e.output.is_some());
    assert!(s.tripped);
    no_footer(&s);
    assert_eq!(counts(e.progress), (2, 2, 1, 2, 3, 2, 1, 1, 0, 0, 0));
    assert!(matches!(
        &e.file.as_ref().unwrap().cause,
        NativePhysicsTextEventPlanCauseV1::Consumer {
            last_step_error: Some(_),
            ..
        }
    ));
}
