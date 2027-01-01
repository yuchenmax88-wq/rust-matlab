//! N5a3b2a independently frozen actual heterogeneous Text4 host resource proof.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ledger_v1::*};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static ID: AtomicU64 = AtomicU64::new(0);
type Opt = NativePhysicsTextTimedPlanOptionsV1;
type Stage = NativePhysicsTextTimedPlanStageV1;
type Cause = NativePhysicsTextTimedPlanCauseV1;
type Session<'s, 'r, 'a, 'j, 'c> = NativePhysicsTextTimedPlanSessionV1<'s, 'r, 'a, 'j, 'c>;
type Stop = NativePhysicsTextTimedPlanConsumerStopV1;
type Pull<'j> = NativeMnaDrivenTimedEventPullV1<'j>;
fn deck(extra: bool) -> String {
    let p = if extra { 5 } else { 4 };
    format!(
        "NVMNATEXT4 1 2 2 {p} 8 3 2 1\n[topology]\nV 0 gnd\nG 0 gnd\n[parameters]\n0 2 V\n1 1 S\n[programs]\n0 2 3\n[driven]\n0 1\n[knots]\n0 s 2 s 4 s\n[amplitudes]\n2 V 2 S 2 V 2 S 2 V 2 S\n1 1 2\n[driven]\n1\n[knots]\n0 s 4 s\n[amplitudes]\n1 S 1 S\n2 1 1\n[driven]\n0\n[knots]\n0 s\n[amplitudes]\n2 V\n3 1 4\n[driven]\n1\n[knots]\n0 s 1 s 2 s 4 s\n[amplitudes]\n1 S 1 S 1 S 1 S\n{}[targets]\n0 s 1 s 1 s 2 s 2 s 3 s 4 s 4 s\n[methods]\nInitial BE Event BE Event BE BDF2 Event\n[transitions]\n2 0\n4 1\n7 3\n[guess]\n2 V -2 A\n[end]\n",
        if extra {
            "4 1 1\n[driven]\n0\n[knots]\n0 s\n[amplitudes]\n2 V\n"
        } else {
            ""
        }
    )
}
struct Temp(PathBuf);
impl Temp {
    fn new(s: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n5a3b2a-r-{}-{}",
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
fn opt() -> Opt {
    Opt {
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
            metadata_bytes: 4_000_000,
        },
        input_bytes: 65536,
    }
}
fn fixed(w: WorkPrepayReceiptV1, n: u128) {
    assert_eq!(
        (
            w.authorized,
            w.prepaid,
            w.actions,
            w.refills,
            w.unused,
            w.barriers
        ),
        (n, n, 1, 1, 0, 1)
    );
}
struct Inspect {
    calls: u64,
    count: u64,
    mode: u8,
    before: Option<ResourceJobSnapshotV1>,
}
impl NativePhysicsTextTimedPlanConsumerV1 for Inspect {
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        assert_eq!(self.calls, 1);
        let e = *s.evidence();
        assert_eq!(e.program_count, self.count);
        assert_eq!(e.initial_program_index, 1);
        assert_eq!(e.guess_count, 2);
        assert_eq!(e.schedule.descriptor.count, 8);
        assert_eq!(e.roster.descriptor.row_count, 3);
        assert_eq!(e.roster.descriptor, s.runner().roster_descriptor());
        assert_eq!(e.schedule.descriptor, s.runner().schedule_descriptor());
        assert_eq!(e.initial_program.descriptor, s.runner().active_program());
        assert_eq!(s.runner().current_as_slice(), &[2., -2.]);
        assert_eq!(
            s.runner().current_values().owner_id(),
            e.initial_guess_owner_id
        );
        assert_eq!(
            e.rows_requested_bytes,
            3 * size_of::<NativeMnaDrivenTimedEventRosterRowV1>() as u64
        );
        assert_eq!(
            e.roster.descriptor.borrowed_row_bytes,
            e.rows_requested_bytes as u128
        );
        for (req, actual) in [
            (
                e.program_pins_requested_bytes,
                e.program_pins_actual_capacity_bytes,
            ),
            (
                e.bound_programs_requested_bytes,
                e.bound_programs_actual_capacity_bytes,
            ),
            (e.rows_requested_bytes, e.rows_actual_capacity_bytes),
        ] {
            assert!(req > 0 && actual >= req);
        }
        assert_eq!(e.program_pins_requested_bytes % self.count, 0);
        assert_eq!(e.bound_programs_requested_bytes % self.count, 0);
        let b = s.job_snapshot().unwrap();
        assert_eq!(
            b.pending_bytes,
            e.program_pins_actual_capacity_bytes
                + e.bound_programs_actual_capacity_bytes
                + e.rows_actual_capacity_bytes
        );
        assert_eq!(b.live_reservations, 3);
        assert_eq!(b.payload_spent, e.file_bytes);
        assert_eq!(b.distinct_pins, 8 + 3 * self.count as u32);
        self.before = Some(b);
        let mut ids = Vec::new();
        for i in 0..self.count {
            let r = s.program_bind_receipt(i).unwrap();
            assert_eq!(r.descriptor.schema_version, 2);
            let (d, k) = match i {
                0 => (2, 3),
                1 => (1, 2),
                2 => (1, 1),
                3 => (1, 4),
                _ => (1, 1),
            };
            assert_eq!(
                (
                    r.descriptor.source_count,
                    r.descriptor.knot_count,
                    r.descriptor.value_count
                ),
                (d, k, d * k)
            );
            fixed(r.metadata_work, 64);
            assert_eq!(r.scan_work.authorized, (16 * d + 8 * k + 9 * d * k) as u128);
            assert_eq!(r.scan_work.prepaid, r.scan_work.authorized);
            assert_eq!(r.scan_work.actions, (d + k + (d * k).div_ceil(256)) as u128);
            for id in r.descriptor.drive_owner_ids {
                assert!(!ids.contains(&id));
                ids.push(id);
            }
        }
        assert!(s.program_bind_receipt(self.count).is_none());
        assert_eq!(s.program_bind_receipt(1), Some(&e.initial_program));
        if self.mode == 1 {
            return Err(NativePhysicsTextTimedPlanConsumerStopV1);
        }
        if self.mode == 2 || self.mode == 3 {
            let previous = s.runner().current_descriptor();
            let old = s.step().unwrap();
            assert!(old.selection.is_none());
            assert!(matches!(old.outcome, Pull::Advanced { .. }));
            assert_eq!(s.runner().older_descriptor(), Some(previous));
            let prior = s.runner().current_descriptor();
            let older = s.runner().older_descriptor();
            let right = s.program_bind_receipt(0).unwrap().descriptor;
            let event = s.step().unwrap();
            let sel = event.selection.unwrap();
            assert_eq!(
                (sel.row_index, sel.schedule_ordinal, sel.right_program),
                (0, 2, right)
            );
            assert_eq!(
                (sel.work.authorized, sel.work.prepaid, sel.work.actions),
                (128, 128, 2)
            );
            let Pull::Event {
                acceptance,
                previous,
                retired,
                ..
            } = event.outcome
            else {
                panic!("actual Event required")
            };
            assert_eq!(previous.descriptor(), prior);
            assert_eq!(
                retired
                    .as_ref()
                    .map(NativeMnaDrivenRetiredStateV1::descriptor),
                older
            );
            assert_eq!(s.runner().active_program(), right);
            assert_eq!(s.runner().current_as_slice(), &[2., -4.]);
            assert!(s.runner().older_descriptor().is_none());
            assert_eq!(
                acceptance
                    .acceptance
                    .acceptance
                    .physical
                    .physical
                    .resistor_absorbed_w,
                8.
            );
            assert_eq!(
                acceptance.acceptance.acceptance.physical.physical.energy,
                None
            );
            drop(previous);
            drop(retired);
            if self.mode == 3 {
                for i in 3..8 {
                    let r = s.step().unwrap();
                    if i == 4 || i == 7 {
                        assert!(r.selection.is_some());
                        assert!(matches!(r.outcome, Pull::Event { .. }));
                    } else {
                        assert!(r.selection.is_none());
                        assert!(matches!(r.outcome, Pull::Advanced { .. }));
                    }
                    assert_eq!(s.runner().current_descriptor().state.step_index, i);
                }
                assert_eq!(
                    s.runner().active_program(),
                    s.program_bind_receipt(3).unwrap().descriptor
                );
                let b = s.job_snapshot().unwrap();
                assert!(matches!(
                    s.step().unwrap().outcome,
                    Pull::Finished { last_step_index: 7 }
                ));
                assert_eq!(s.job_snapshot().unwrap(), b);
            }
        }
        Ok(())
    }
}
fn run(s: &str, count: u64, mode: u8) -> NativePhysicsTextTimedPlanReceiptV1 {
    let t = Temp::new(s);
    let mut c = Inspect {
        calls: 0,
        count,
        mode,
        before: None,
    };
    let r = run_native_physics_text_timed_plan_v1(t.path(), opt(), &mut c, &NO).unwrap();
    assert_eq!(c.calls, 1);
    r
}
#[test]
fn n5a3b2a_r_actual_heterogeneous_programs_and_extra_unused_fee() {
    let text = deck(false);
    let a = run(&text, 4, 0);
    assert!(!a.summary.exhausted && !a.summary.terminal_confirmed);
    assert_eq!(a.summary.last_step_index, 0);
    let padded = format!("#{}\n{text}", "x".repeat(5000));
    let b = run(&padded, 4, 0);
    assert_eq!(b.job.payload_spent, padded.len() as u64);
    assert_eq!(
        b.job.work_spent - a.job.work_spent,
        2 * (padded.len() - text.len()) as u128
    );
    assert_eq!(b.job.pinned_bytes, a.job.pinned_bytes);
    assert_eq!(b.job.pending_bytes, a.job.pending_bytes);
    let extra = deck(true);
    let c = run(&extra, 5, 0);
    assert_eq!(
        c.job.work_spent - a.job.work_spent,
        1382 + 2 * (extra.len() - text.len()) as u128
    );
    assert_eq!(c.job.distinct_pins, a.job.distinct_pins + 3);
    assert_eq!(
        c.evidence.program_pins_requested_bytes * 4,
        a.evidence.program_pins_requested_bytes * 5
    );
    assert_eq!(
        c.evidence.bound_programs_requested_bytes * 4,
        a.evidence.bound_programs_requested_bytes * 5
    );
}
#[test]
fn n5a3b2a_r_true_event_and_actual_terminal_confirmation() {
    let text = deck(false);
    let e = run(&text, 4, 2);
    assert_eq!(e.summary.last_step_index, 2);
    assert!(!e.summary.exhausted && !e.summary.terminal_confirmed);
    let full = run(&text, 4, 3);
    assert_eq!(full.summary.last_step_index, 7);
    assert!(full.summary.exhausted && full.summary.terminal_confirmed);
}
#[derive(Default)]
struct Counter {
    calls: u64,
}
impl NativePhysicsTextTimedPlanConsumerV1 for Counter {
    fn consume(&mut self, _: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        Ok(())
    }
}
#[test]
fn n5a3b2a_r_consumer_stop_invalid_ingress_no_callback() {
    let text = deck(false);
    let t = Temp::new(&text);
    let mut c = Inspect {
        calls: 0,
        count: 4,
        mode: 1,
        before: None,
    };
    let e = run_native_physics_text_timed_plan_v1(t.path(), opt(), &mut c, &NO).unwrap_err();
    assert_eq!(c.calls, 1);
    assert_eq!(e.stage, Stage::Consumer);
    assert!(matches!(
        e.cause,
        Cause::Consumer {
            stop_requested: true,
            last_step_error: None
        }
    ));
    assert_eq!(e.summary.unwrap().last_step_index, 0);
    assert!(e.evidence.is_some() && e.initial.is_some());
    for (bad, stage, program_index, transition_index) in [
        (
            text.replace("1 2 2 4 8 3 2 1", "1 2 2 0 8 3 2 1"),
            Stage::Extent,
            None,
            None,
        ),
        (
            text.replace("1 2 2 4 8 3 2 1", "1 2 2 4 8 3 2 4"),
            Stage::Extent,
            None,
            None,
        ),
        (
            text.replace("0 2 3\n[driven]", "0 0 3\n[driven]"),
            Stage::ProgramHeader,
            Some(0),
            None,
        ),
        (
            text.replace("2 V 2 S 2 V 2 S 2 V 2 S", "2 V 2 A 2 V 2 S 2 V 2 S"),
            Stage::ProgramAmplitudes,
            Some(0),
            None,
        ),
        (
            text.replace("2 V 2 S 2 V 2 S 2 V 2 S", "2 V -0 S 2 V 2 S 2 V 2 S"),
            Stage::ProgramBind,
            Some(0),
            None,
        ),
        (
            text.replace("2 0\n4 1", "2 4\n4 1"),
            Stage::Rows,
            None,
            Some(0),
        ),
        (
            text.replace("2 0\n4 1", "2 1\n4 1"),
            Stage::RosterBind,
            None,
            None,
        ),
        (format!("{text}trailing"), Stage::End, None, None),
    ] {
        let t = Temp::new(&bad);
        let mut c = Counter::default();
        let e = run_native_physics_text_timed_plan_v1(t.path(), opt(), &mut c, &NO).unwrap_err();
        assert_eq!(c.calls, 0);
        assert_eq!(e.stage, stage);
        assert_eq!(
            (e.program_index, e.transition_index),
            (program_index, transition_index)
        );
        assert!(e.evidence.is_none() && e.initial.is_none() && e.summary.is_none());
    }
    let mut o = opt();
    o.input_bytes = text.len() as u64 - 1;
    let mut c = Counter::default();
    let e = run_native_physics_text_timed_plan_v1(t.path(), o, &mut c, &NO).unwrap_err();
    assert_eq!(c.calls, 0);
    assert!(
        matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::InputLimit{need,cap}} if need==text.len() as u64&&cap+1==need)
    );
    assert!(e.evidence.is_none() && e.initial.is_none() && e.summary.is_none());
}
#[test]
fn n5a3b2a_r_exact_metadata_quote() {
    let mut o = opt();
    let q = quote_native_physics_text_timed_plan_context_v1(o).unwrap();
    assert_eq!(
        q.metadata.shell_bytes,
        NATIVE_PHYSICS_TEXT_TIMED_PLAN_METADATA_SHELL_BYTES_V1
    );
    o.slots.metadata_bytes = q.metadata.metadata_bytes;
    let t = Temp::new(&deck(false));
    let mut c = Counter::default();
    assert!(run_native_physics_text_timed_plan_v1(t.path(), o, &mut c, &NO).is_ok());
    assert_eq!(c.calls, 1);
    o.slots.metadata_bytes -= 1;
    let mut c = Counter::default();
    let e = run_native_physics_text_timed_plan_v1(t.path(), o, &mut c, &NO).unwrap_err();
    assert_eq!(e.stage, Stage::Context);
    assert_eq!(c.calls, 0);
    assert!(
        matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::Ledger{error}}if error.code==ResourceLedgerCodeV1::MetadataLimit)
    );
}
