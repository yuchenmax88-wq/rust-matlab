//! N4d3a independent, pre-code actual resource and callback test.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ledger_v1::*};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static ID: AtomicU64 = AtomicU64::new(0);
type Options = NativePhysicsTextEventPlanOptionsV1;
type Stage = NativePhysicsTextEventPlanStageV1;
type Cause = NativePhysicsTextEventPlanCauseV1;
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
fn receipt(text: &str, mode: u8) -> NativePhysicsTextEventPlanReceiptV1 {
    let t = Temp::new(text);
    let mut c = Inspect {
        mode,
        ..Default::default()
    };
    let r = run_native_physics_text_event_plan_v1(t.path(), options(), &mut c, &NO).unwrap();
    assert_eq!(c.calls, 1);
    r
}
#[test]
fn n4d3a_r_actual_row_fee_and_input_refills_and_empty() {
    let empty = deck("", 0);
    let one = deck(&format!("0 R {NEXT}\n"), 1);
    let a = receipt(&empty, 0);
    let b = receipt(&one, 1);
    assert!(a.evidence.roster.scan.is_none());
    assert_eq!(a.evidence.row_requested_bytes, 0);
    assert_eq!(a.evidence.row_actual_capacity_bytes, 0);
    assert_eq!(a.job.pending_bytes, 0);
    assert_eq!(
        b.evidence.row_requested_bytes,
        std::mem::size_of::<NativeMnaAdaptiveBeGuardTransitionRosterRowV1>() as u64
    );
    assert!(b.evidence.row_actual_capacity_bytes >= b.evidence.row_requested_bytes);
    assert_eq!(b.job.pending_bytes, b.evidence.row_actual_capacity_bytes);
    assert_eq!(b.job.distinct_pins, a.job.distinct_pins);
    assert_eq!(b.job.pinned_bytes, a.job.pinned_bytes);
    assert_eq!(b.evidence.roster.scan.unwrap().authorized, 64);
    assert_eq!(
        b.job.work_spent - a.job.work_spent,
        4865 + 64 + 2 * (one.len() - empty.len()) as u128
    );
    let padded = format!("#{}\n{one}", "x".repeat(2500));
    let c = receipt(&padded, 1);
    assert_eq!(
        c.job.work_spent - b.job.work_spent,
        2 * (padded.len() - one.len()) as u128
    );
    assert_eq!(c.job.payload_spent, padded.len() as u64);
    assert_eq!(c.job.pending_bytes, b.job.pending_bytes);
    assert_eq!(c.job.pinned_bytes, b.job.pinned_bytes);
}
#[test]
fn n4d3a_r_actual_consumer_stop_and_pending_event() {
    let one = deck(&format!("0 R {NEXT}\n"), 1);
    let t = Temp::new(&one);
    let mut c = Inspect {
        mode: 3,
        ..Default::default()
    };
    let e = run_native_physics_text_event_plan_v1(t.path(), options(), &mut c, &NO).unwrap_err();
    assert_eq!(c.calls, 1);
    assert_eq!(e.stage, Stage::Consumer);
    assert!(matches!(
        e.cause,
        Cause::Consumer {
            stop_requested: true,
            last_step_error: None
        }
    ));
    let summary = e.summary.unwrap();
    assert_eq!(
        (summary.status, summary.next_ordinal),
        (Status::Complete, 1)
    );
    assert_eq!(
        summary.current.state.method,
        NativeMnaEvaluationMethodV1::Event
    );
    assert_eq!(summary.current.state.time_bits, 0.125f64.to_bits());
    assert!(e.job.unwrap().work_spent > c.before.unwrap().work_spent);
    let invalid = deck(
        &format!("0 R {}\n", NEXT.replacen("0.015625 s", "0 s", 1)),
        1,
    );
    let t = Temp::new(&invalid);
    let mut c = Inspect {
        mode: 4,
        ..Default::default()
    };
    let e = run_native_physics_text_event_plan_v1(t.path(), options(), &mut c, &NO).unwrap_err();
    assert_eq!(e.stage, Stage::Consumer);
    assert_eq!(c.calls, 1);
    assert!(matches!(
        e.cause,
        Cause::Consumer {
            stop_requested: false,
            last_step_error: Some(_)
        }
    ));
    let s = e.summary.unwrap();
    assert_eq!((s.status, s.next_ordinal), (Status::RestartPending, 0));
    assert_eq!(s.current.state.method, NativeMnaEvaluationMethodV1::Event);
    assert_eq!(
        s.current.state,
        s.pending_event.unwrap().event.acceptance.acceptance.state
    );
    assert!(s.older.is_none() && s.pending_midpoint.is_none() && s.pending_endpoint.is_none());
    assert!(e.job.unwrap().work_spent > c.before.unwrap().work_spent);
}
#[test]
fn n4d3a_r_no_consumer_on_bad_row_or_true_bind_failure() {
    for (rows, stage) in [
        (format!("0 L {NEXT}\n"), Stage::RosterBind),
        (format!("1 R {NEXT}\n"), Stage::Rows),
    ] {
        let t = Temp::new(&deck(&rows, 1));
        let mut c = Inspect {
            mode: 1,
            ..Default::default()
        };
        let e =
            run_native_physics_text_event_plan_v1(t.path(), options(), &mut c, &NO).unwrap_err();
        assert_eq!(c.calls, 0);
        assert_eq!(e.stage, stage);
        assert!(e.evidence.is_none() && e.initial.is_none() && e.summary.is_none());
        assert!(e.job.is_some());
    }
}
#[test]
fn n4d3a_r_exact_metadata() {
    let mut o = options();
    let q = quote_native_physics_text_event_plan_context_v1(o).unwrap();
    assert_eq!(
        q.metadata.shell_bytes,
        NATIVE_PHYSICS_TEXT_EVENT_PLAN_METADATA_SHELL_BYTES_V1
    );
    assert!(
        q.metadata.shell_bytes
            >= NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_ROSTER_METADATA_SHELL_BYTES_V1
    );
    o.slots.metadata_bytes = q.metadata.metadata_bytes;
    let t = Temp::new(&deck("", 0));
    let mut c = Inspect::default();
    assert!(run_native_physics_text_event_plan_v1(t.path(), o, &mut c, &NO).is_ok());
    o.slots.metadata_bytes -= 1;
    let mut c = Inspect::default();
    let e = run_native_physics_text_event_plan_v1(t.path(), o, &mut c, &NO).unwrap_err();
    assert_eq!(e.stage, Stage::Context);
    assert_eq!(c.calls, 0);
    assert!(
        matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::Ledger{error}} if error.code==ResourceLedgerCodeV1::MetadataLimit)
    );
}
// Independent POST-CODE scale proof. Append to
// tests/native_physics_text_event_plan_resource_public_r.rs.
// This creates and actually parses 100,000 authored rows, but executes
// only the first genuine declared Event + fresh Begin.
struct ScaleInspect {
    count: u64,
    expected_file_bytes: u64,
    before: Option<ResourceJobSnapshotV1>,
    after: Option<ResourceJobSnapshotV1>,
    calls: u64,
}
impl NativePhysicsTextEventPlanConsumerV1 for ScaleInspect {
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        let e = *s.evidence();
        assert_eq!(e.file_bytes, self.expected_file_bytes);
        assert_eq!(e.roster.descriptor, s.roster().descriptor());
        assert_eq!(e.roster.descriptor.row_count, self.count);
        let row_bytes = self.count
            * std::mem::size_of::<NativeMnaAdaptiveBeGuardTransitionRosterRowV1>() as u64;
        assert_eq!(e.row_requested_bytes, row_bytes);
        assert_eq!(
            e.roster.descriptor.borrowed_row_bytes,
            u128::from(row_bytes)
        );
        assert!(e.row_actual_capacity_bytes >= row_bytes);
        assert_ne!(
            e.left.descriptor.drive_owner_ids,
            e.right.descriptor.drive_owner_ids
        );
        let scan = e.roster.scan.unwrap();
        let work = u128::from(self.count) * 64;
        assert_eq!(
            (
                scan.prepaid,
                scan.authorized,
                scan.unused,
                scan.actions,
                scan.refills,
                scan.barriers
            ),
            (
                work,
                work,
                0,
                u128::from(self.count),
                work.div_ceil(4096),
                1
            )
        );
        let meta = e.roster.metadata;
        assert_eq!(
            (
                meta.prepaid,
                meta.authorized,
                meta.unused,
                meta.actions,
                meta.refills,
                meta.barriers
            ),
            (64, 64, 0, 1, 1, 1)
        );
        let snap = s.job_snapshot().unwrap();
        assert_eq!(snap.pending_bytes, e.row_actual_capacity_bytes);
        assert_eq!(snap.live_reservations, 1);
        assert_eq!(snap.payload_spent, self.expected_file_bytes);
        self.before = Some(snap);
        assert_eq!(
            (s.runner().status(), s.runner().next_ordinal()),
            (Status::SegmentReady, 0)
        );
        let r = s.step().unwrap();
        assert!(r.selection.is_none());
        assert_eq!(
            (s.runner().status(), s.runner().next_ordinal()),
            (Status::EndpointReady, 0)
        );
        let fine = s
            .runner()
            .segment_cursor()
            .unwrap()
            .pending_endpoint()
            .unwrap()
            .endpoint_descriptor()
            .state;
        let r = s.step().unwrap();
        assert_eq!((r.ordinal_before, r.ordinal_after), (0, 1));
        let sel = r.selection.unwrap();
        assert_eq!(
            (
                sel.prepaid,
                sel.authorized,
                sel.unused,
                sel.actions,
                sel.refills,
                sel.barriers
            ),
            (64, 64, 0, 1, 1, 1)
        );
        let NativeMnaAdaptiveBeGuardTransitionRosterStepOutcomeV1::Transition { receipt } =
            r.outcome
        else {
            panic!("first actual selected transition")
        };
        assert_eq!(receipt.plan.restart_policy.end_time, 0.375);
        assert_eq!(receipt.plan.restart_policy.initial_h, 0.125);
        assert_eq!(receipt.plan.restart_guard.index, 2);
        assert_eq!(receipt.plan.restart_guard.threshold, 3.);
        assert_eq!(
            receipt.plan.restart_localization_policy.time_tolerance,
            0.0625
        );
        assert_eq!(
            (s.runner().status(), s.runner().next_ordinal()),
            (Status::SegmentReady, 1)
        );
        assert_eq!(s.runner().active_program(), e.right.descriptor);
        let current = s.runner().segment_cursor().unwrap().current();
        assert_eq!(
            current.descriptor().state.predecessor_lineage_id,
            Some(fine.lineage_id)
        );
        assert_eq!(current.descriptor().state.time_bits, fine.time_bits);
        assert_eq!(
            current.descriptor().state.method,
            NativeMnaEvaluationMethodV1::Event
        );
        assert!(std::ptr::eq(current.as_slice(), s.event_guess().as_slice()));
        let after = s.job_snapshot().unwrap();
        assert_eq!(after.pending_bytes, snap.pending_bytes);
        assert_eq!(after.live_reservations, 1);
        assert_eq!(after.payload_spent, snap.payload_spent);
        self.after = Some(after);
        Ok(())
    }
}
#[test]
fn n4d3a_r_actual_text_100k_rows_one_transition_not_100k_events() {
    use std::io::{BufWriter, Write};
    const N: u64 = 100_000;
    let empty = deck("", 0);
    let baseline = receipt(&empty, 0);
    let t = Temp::new("");
    // Caller-owned file creation, not a host-ingress code path. Stream
    // the actual test file without a second large caller string/row Vec.
    let mut writer = BufWriter::new(std::fs::File::create(t.path()).unwrap());
    let skeleton = deck("", N);
    let (head, end) = skeleton.rsplit_once("[end]").unwrap();
    writer.write_all(head.as_bytes()).unwrap();
    for i in 0..N {
        writeln!(writer, "{i} {} {NEXT}", if i % 2 == 0 { "R" } else { "L" }).unwrap();
    }
    writer.write_all(b"[end]").unwrap();
    writer.write_all(end.as_bytes()).unwrap();
    writer.flush().unwrap();
    drop(writer);
    let bytes = std::fs::metadata(t.path()).unwrap().len();
    assert!(bytes > 2048 * 4000);
    let mut opts = options();
    opts.input_bytes = bytes;
    let mut consumer = ScaleInspect {
        count: N,
        expected_file_bytes: bytes,
        before: None,
        after: None,
        calls: 0,
    };
    let r = run_native_physics_text_event_plan_v1(t.path(), opts, &mut consumer, &NO).unwrap();
    assert_eq!(consumer.calls, 1);
    let before = consumer.before.unwrap();
    // Same topology, actual source programs and initial state; only actual
    // byte ingress (2 per byte), each authored typed row (4865), and
    // genuine RosterBind per-row authentication (64) differ.
    assert_eq!(
        before.work_spent - baseline.job.work_spent,
        2 * u128::from(bytes - empty.len() as u64) + (4865 + 64) * u128::from(N)
    );
    assert_eq!(before.payload_spent, bytes);
    assert_eq!(before.distinct_pins, baseline.job.distinct_pins);
    assert_eq!(before.pinned_bytes, baseline.job.pinned_bytes);
    assert_eq!(r.job, consumer.after.unwrap());
    assert_eq!(
        (r.summary.status, r.summary.next_ordinal),
        (Status::SegmentReady, 1)
    );
    assert_eq!(r.evidence.roster.descriptor.row_count, N);
}
