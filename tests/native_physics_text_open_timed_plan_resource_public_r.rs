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
type Cause = NativePhysicsTextOpenTimedPlanCauseV1;
type Session<'s, 'r, 'a, 'j, 'c> = NativePhysicsTextOpenTimedPlanSessionV1<'s, 'r, 'a, 'j, 'c>;
type Stop = NativePhysicsTextTimedPlanConsumerStopV1;
type Pull<'j> = NativeMnaDrivenOpenTimedEventPullV1<'j>;
fn deck(extra: bool) -> String {
    let p = if extra { 5 } else { 4 };
    format!(
        "NVMNATEXT5 1 2 2 {p} 8 3 2 1\n[topology]\nV 0 gnd\nG 0 gnd\n[parameters]\n0 2 V\n1 1 S\n[programs]\n0 2 3\n[driven]\n0 1\n[knots]\n0 s 2 s 4 s\n[amplitudes]\n2 V 2 S 2 V 2 S 2 V 2 S\n1 1 2\n[driven]\n1\n[knots]\n0 s 4 s\n[amplitudes]\n1 S 1 S\n2 1 1\n[driven]\n0\n[knots]\n0 s\n[amplitudes]\n2 V\n3 1 4\n[driven]\n1\n[knots]\n0 s 1 s 2 s 4 s\n[amplitudes]\n1 S 1 S 1 S 1 S\n{}[targets]\n0 s 1 s 1 s 2 s 2 s 3 s 4 s 4 s\n[methods]\nInitial BE Event BE Event BE BDF2 Event\n[transitions]\n2 0\n4 1\n7 3\n[guess]\n2 V -2 A\n[end]\n",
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
            "ruat-n5b2f1-r-{}-{}",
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
fn gate(q: &NativeMnaDrivenOpenAcceptanceReceiptV1) {
    assert_eq!(
        q.gauge.descriptor,
        q.acceptance.acceptance.nonlinear.final_eval_descriptor
    );
    assert_eq!(q.rank.matrix, q.canonical.matrix);
    assert_eq!(
        q.canonical.prepaid,
        2 * (u128::from(q.rank.matrix.shape.cols) + 1)
            + u128::from(q.rank.matrix.shape.cols)
            + 4 * u128::from(q.rank.matrix.nnz)
    );
    assert!(matches!(
        q.rank.outcome,
        NativeCscRankOutcomeV1::Proven { .. }
    ));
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
impl NativePhysicsTextOpenTimedPlanConsumerV1 for Inspect {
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
            assert_eq!(r.descriptor.schema_version, 3);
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
            gate(&acceptance.acceptance);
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
                    .acceptance
                    .physical
                    .physical
                    .resistor_absorbed_w,
                8.
            );
            assert_eq!(
                acceptance
                    .acceptance
                    .acceptance
                    .acceptance
                    .physical
                    .physical
                    .energy,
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
fn run(s: &str, count: u64, mode: u8) -> NativePhysicsTextOpenTimedPlanReceiptV1 {
    let t = Temp::new(s);
    let mut c = Inspect {
        calls: 0,
        count,
        mode,
        before: None,
    };
    let r = run_native_physics_text_open_timed_plan_v1(t.path(), opt(), &mut c, &NO).unwrap();
    assert_eq!(c.calls, 1);
    r
}
#[test]
fn n5b2f1_r_actual_heterogeneous_programs_and_extra_unused_fee() {
    let text = deck(false);
    let a = run(&text, 4, 0);
    gate(&a.initial.acceptance);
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
fn n5b2f1_r_true_event_and_actual_terminal_confirmation() {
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
impl NativePhysicsTextOpenTimedPlanConsumerV1 for Counter {
    fn consume(&mut self, _: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        Ok(())
    }
}
#[test]
fn n5b2f1_r_consumer_stop_invalid_ingress_no_callback() {
    let text = deck(false);
    let t = Temp::new(&text);
    let mut c = Inspect {
        calls: 0,
        count: 4,
        mode: 1,
        before: None,
    };
    let e = run_native_physics_text_open_timed_plan_v1(t.path(), opt(), &mut c, &NO).unwrap_err();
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
            text.replace("NVMNATEXT5", "NVMNATEXT4"),
            Stage::Header,
            None,
            None,
        ),
        (text.replace("1 1 S", "1 -1 S"), Stage::Source, None, None),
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
            text.replace("2 V 2 S 2 V 2 S 2 V 2 S", "2 V -1 S 2 V 2 S 2 V 2 S"),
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
        let e =
            run_native_physics_text_open_timed_plan_v1(t.path(), opt(), &mut c, &NO).unwrap_err();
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
    let e = run_native_physics_text_open_timed_plan_v1(t.path(), o, &mut c, &NO).unwrap_err();
    assert_eq!(c.calls, 0);
    assert!(
        matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::InputLimit{need,cap}} if need==text.len() as u64&&cap+1==need)
    );
    assert!(e.evidence.is_none() && e.initial.is_none() && e.summary.is_none());
}
#[test]
fn n5b2f1_r_exact_metadata_quote() {
    let mut o = opt();
    let q = quote_native_physics_text_open_timed_plan_context_v1(o).unwrap();
    assert_eq!(
        NATIVE_PHYSICS_TEXT_OPEN_TIMED_PLAN_METADATA_ROLES_V1.len(),
        13
    );
    assert!(
        NATIVE_PHYSICS_TEXT_OPEN_TIMED_PLAN_METADATA_ROLES_V1
            .into_iter()
            .all(|v| v as u64 <= q.metadata.shell_bytes)
    );
    assert_eq!(
        q.metadata.shell_bytes,
        NATIVE_PHYSICS_TEXT_OPEN_TIMED_PLAN_METADATA_SHELL_BYTES_V1
    );
    o.slots.metadata_bytes = q.metadata.metadata_bytes;
    let t = Temp::new(&deck(false));
    let mut c = Counter::default();
    assert!(run_native_physics_text_open_timed_plan_v1(t.path(), o, &mut c, &NO).is_ok());
    assert_eq!(c.calls, 1);
    o.slots.metadata_bytes -= 1;
    let mut c = Counter::default();
    let e = run_native_physics_text_open_timed_plan_v1(t.path(), o, &mut c, &NO).unwrap_err();
    assert_eq!(e.stage, Stage::Context);
    assert_eq!(c.calls, 0);
    assert!(
        matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::Ledger{error}}if error.code==ResourceLedgerCodeV1::MetadataLimit)
    );
}

use std::io::{BufWriter, Write};
fn chain_file(n: u64, floating: bool) -> Temp {
    let temp = Temp::new("");
    let mut w = BufWriter::new(std::fs::File::create(temp.path()).unwrap());
    let devices = if floating { n } else { 2 * n };
    let first = if floating { 0 } else { n };
    writeln!(w, "NVMNATEXT5 {n} {devices} {devices} 2 4 1 {n} 0").unwrap();
    writeln!(w, "[topology]").unwrap();
    if !floating {
        for i in 0..n {
            if i + 1 == n {
                writeln!(w, "G {i} gnd").unwrap()
            } else {
                writeln!(w, "G {i} {}", i + 1).unwrap()
            }
        }
    }
    for i in 0..n {
        writeln!(w, "G {i} gnd").unwrap()
    }
    writeln!(w, "[parameters]").unwrap();
    for i in 0..devices {
        writeln!(w, "{i} 1 S").unwrap()
    }
    writeln!(w, "[programs]").unwrap();
    for p in 0..2 {
        writeln!(w, "{p} {n} 2\n[driven]").unwrap();
        for i in first..first + n {
            writeln!(w, "{i}").unwrap()
        }
        writeln!(w, "[knots]\n0 s 2 s\n[amplitudes]").unwrap();
        for _ in 0..2 * n {
            writeln!(w, "{} S", if p == 0 { "1" } else { "-0" }).unwrap()
        }
    }
    writeln!(
        w,
        "[targets]\n0 s 1 s 1 s 2 s\n[methods]\nInitial BE Event BE\n[transitions]\n2 1\n[guess]"
    )
    .unwrap();
    for _ in 0..n {
        writeln!(w, "0 V").unwrap()
    }
    writeln!(w, "[end]").unwrap();
    w.flush().unwrap();
    drop(w);
    temp
}
struct ChainConsumer {
    n: u64,
    floating: bool,
    calls: u64,
    finished: bool,
}
impl NativePhysicsTextOpenTimedPlanConsumerV1 for ChainConsumer {
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        let e = *s.evidence();
        assert_eq!(e.program_count, 2);
        assert_eq!(e.guess_count, self.n);
        assert_eq!(e.structure.source.nodes, self.n);
        assert_eq!(
            e.structure.source.devices,
            if self.floating { self.n } else { 2 * self.n }
        );
        let initial = s.program_bind_receipt(0).unwrap().descriptor;
        let right = s.program_bind_receipt(1).unwrap().descriptor;
        assert_eq!(initial.schema_version, 3);
        assert_eq!(right.schema_version, 3);
        assert_ne!(initial.drive_owner_ids, right.drive_owner_ids);
        let baseline = s.job_snapshot().unwrap();
        assert_eq!(baseline.payload_spent, e.file_bytes);
        assert_eq!(baseline.live_reservations, 3);
        assert_eq!(
            baseline.pending_bytes,
            e.program_pins_actual_capacity_bytes
                + e.bound_programs_actual_capacity_bytes
                + e.rows_actual_capacity_bytes
        );
        assert!(s.runner().current_as_slice().iter().all(|x| *x == 0.));
        let b = s.step().unwrap();
        assert!(b.selection.is_none());
        let Pull::Advanced {
            selection,
            acceptance,
            retired,
        } = b.outcome
        else {
            panic!("actual BE")
        };
        assert_eq!(selection.ordinal, 1);
        fixed(selection.work, 16);
        gate(&acceptance);
        assert!(retired.is_none());
        let previous = s.runner().current_descriptor();
        let old = s.runner().older_descriptor().unwrap();
        let pptr = s.runner().current_as_slice().as_ptr();
        let optr = s.runner().older_as_slice().unwrap().as_ptr();
        if self.floating {
            for _ in 0..2 {
                let err = s.step().unwrap_err();
                let NativeMnaDrivenOpenTimedEventRosterErrorV1::Timed {
                    selection: Some(row),
                    error: NativeMnaDrivenOpenTimedEventErrorV1::Event { selection, error },
                } = err
                else {
                    panic!("real Event diagnostic")
                };
                assert_eq!(row.row_index, 0);
                assert_eq!(row.right_program, right);
                fixed(row.work, 64);
                fixed(selection.work, 16);
                assert!(matches!(
                    error.diagnostics.gauge.unwrap().outcome,
                    NativeMnaVoltageGaugeOutcomeV1::Floating { .. }
                ));
                assert!(error.diagnostics.rank.is_none() && error.diagnostics.canonical.is_none());
                assert!(
                    matches!(error.cause,NativeMnaDrivenOpenEventAcceptanceCauseV1::Diagnostic{cause:NativeMnaOpenDiagnosticCauseV1::Floating,sample:NativeMnaDrivePwlReceiptV1::Interpolated(q),..}if q.descriptor.program==right&&q.initialized_values==self.n)
                );
                assert_eq!(s.runner().current_descriptor(), previous);
                assert_eq!(s.runner().older_descriptor(), Some(old));
                assert_eq!(s.runner().active_program(), initial);
                assert_eq!(s.runner().current_as_slice().as_ptr(), pptr);
                assert_eq!(s.runner().older_as_slice().unwrap().as_ptr(), optr);
                let now = s.job_snapshot().unwrap();
                assert_eq!(now.pinned_bytes, baseline.pinned_bytes);
                assert_eq!(now.pending_bytes, baseline.pending_bytes);
                assert_eq!(now.distinct_pins, baseline.distinct_pins);
                assert_eq!(now.payload_spent, baseline.payload_spent);
            }
            return Err(NativePhysicsTextTimedPlanConsumerStopV1);
        }
        let r = s.step().unwrap();
        let row = r.selection.unwrap();
        assert_eq!(row.row_index, 0);
        fixed(row.work, 64);
        assert_eq!(row.right_program, right);
        let Pull::Event {
            selection,
            acceptance,
            previous: a,
            retired: b,
        } = r.outcome
        else {
            panic!("actual open Event")
        };
        fixed(selection.work, 16);
        assert_eq!(selection.ordinal, 2);
        assert_eq!(a.descriptor(), previous);
        assert_eq!(a.as_slice().as_ptr(), pptr);
        assert_eq!(b.as_ref().unwrap().descriptor(), old);
        assert_eq!(b.as_ref().unwrap().as_slice().as_ptr(), optr);
        assert_eq!(acceptance.previous_program, initial);
        let q = acceptance.acceptance;
        gate(&q);
        assert_eq!(q.gauge.open_devices, self.n);
        assert_eq!(q.canonical.matrix.nnz, 3 * self.n - 2);
        assert_eq!(q.rank.strict_rows, 1);
        assert_eq!(q.rank.reached_rows, self.n);
        assert!(
            matches!(q.acceptance.sample,NativeMnaDrivePwlReceiptV1::Interpolated(z)if z.descriptor.program==right&&z.initialized_values==self.n&&z.actual_capacity_bytes==8*self.n)
        );
        assert!(q.acceptance.acceptance.physical.physical.energy.is_none());
        assert_eq!(s.runner().active_program(), right);
        assert!(s.runner().older_descriptor().is_none());
        assert_eq!(s.runner().current_descriptor().state.lineage_id, 3);
        drop(a);
        drop(b);
        let r = s.step().unwrap();
        assert!(r.selection.is_none());
        let Pull::Advanced {
            selection,
            acceptance,
            retired,
        } = r.outcome
        else {
            panic!("right BE restart")
        };
        fixed(selection.work, 16);
        assert_eq!(selection.ordinal, 3);
        gate(&acceptance);
        assert!(retired.is_none());
        assert_eq!(s.runner().older_descriptor().unwrap().state.lineage_id, 3);
        assert_eq!(s.runner().current_descriptor().state.lineage_id, 4);
        assert!(s.runner().current_as_slice().iter().all(|v| *v == 0.));
        let before = s.job_snapshot().unwrap();
        assert!(matches!(
            s.step().unwrap().outcome,
            Pull::Finished { last_step_index: 3 }
        ));
        assert_eq!(s.job_snapshot().unwrap(), before);
        assert!(s.terminal_confirmed());
        self.finished = true;
        Ok(())
    }
}
fn chain_options(path: &Path) -> Opt {
    let mut o = opt();
    let bytes = std::fs::metadata(path).unwrap().len();
    o.input_bytes = bytes;
    // Actual full file ingress only, no observation output in f1.
    o.limits.payload_bytes = bytes;
    o.limits.resident_bytes = 256 << 20;
    o.limits.work_credits = 1_000_000_000_000;
    o.slots.owners = 512;
    o.slots.pins = 512;
    o.slots.reservations = 512;
    o.slots.metadata_bytes = quote_native_physics_text_open_timed_plan_context_v1(o)
        .unwrap()
        .metadata
        .metadata_bytes;
    o
}
#[test]
fn n5b2f1_r_real_hundred_thousand_open_file_and_exact_ingress() {
    let n = 100_000;
    let t = chain_file(n, false);
    let mut c = ChainConsumer {
        n,
        floating: false,
        calls: 0,
        finished: false,
    };
    let o = chain_options(t.path());
    let r = run_native_physics_text_open_timed_plan_v1(t.path(), o, &mut c, &NO).unwrap();
    assert_eq!(r.evidence.file_bytes, o.input_bytes);
    assert_eq!(r.job.payload_spent, o.input_bytes);
    assert_eq!(r.summary.last_step_index, 3);
    assert!(r.summary.exhausted && r.summary.terminal_confirmed);
    assert_eq!(c.calls, 1);
    assert!(c.finished);
    gate(&r.initial.acceptance);
}
#[test]
fn n5b2f1_r_real_floating_file_and_consumer_error_history() {
    let t = chain_file(1, true);
    let mut c = ChainConsumer {
        n: 1,
        floating: true,
        calls: 0,
        finished: false,
    };
    let e =
        run_native_physics_text_open_timed_plan_v1(t.path(), chain_options(t.path()), &mut c, &NO)
            .unwrap_err();
    assert_eq!(e.stage, Stage::Consumer);
    assert!(matches!(
        e.cause,
        Cause::Consumer {
            stop_requested: true,
            last_step_error: Some(NativeMnaDrivenOpenTimedEventRosterErrorV1::Timed {
                error: NativeMnaDrivenOpenTimedEventErrorV1::Event { .. },
                ..
            })
        }
    ));
    let summary = e.summary.unwrap();
    assert_eq!(summary.last_step_index, 1);
    assert_eq!(summary.current.state.lineage_id, 2);
    assert!(!summary.terminal_confirmed);
    assert!(e.initial.is_some() && e.evidence.is_some());
    assert_eq!(c.calls, 1);
}
#[test]
fn n5b2f1_r_exact_file_payload_and_work_one_short_before_initial() {
    let text = deck(false);
    let t = Temp::new(&text);
    let mut o = opt();
    o.input_bytes = text.len() as u64;
    o.limits.payload_bytes = o.input_bytes;
    let mut c = Counter::default();
    let actual = run_native_physics_text_open_timed_plan_v1(t.path(), o, &mut c, &NO).unwrap();
    assert_eq!(actual.job.payload_spent, text.len() as u64);
    assert_eq!(c.calls, 1);
    o.limits.work_credits = actual.job.work_spent;
    let mut c = Counter::default();
    let exact = run_native_physics_text_open_timed_plan_v1(t.path(), o, &mut c, &NO).unwrap();
    assert_eq!(exact.job.work_spent, actual.job.work_spent);
    assert_eq!(c.calls, 1);
    o.limits.work_credits -= 1;
    let mut c = Counter::default();
    let e = run_native_physics_text_open_timed_plan_v1(t.path(), o, &mut c, &NO).unwrap_err();
    assert_eq!(e.stage, Stage::Start);
    assert_eq!(c.calls, 0);
    assert!(e.evidence.is_some() && e.initial.is_none() && e.summary.is_none());
    assert!(
        matches!(e.cause,Cause::Start{error:NativeMnaDrivenOpenTimedEventRosterErrorV1::Timed{selection:None,error:NativeMnaDrivenOpenTimedEventErrorV1::Initial{error:NativeMnaDrivenOpenAcceptanceErrorV1{cause:NativeMnaDrivenOpenAcceptanceCauseV1::Lower(NativeMnaDrivenAcceptanceErrorV1::Acceptance{error,..}),..},..}}}if error.stage==NativeMnaInitialAcceptanceStageV1::Publish&&matches!(error.cause,NativeMnaInitialAcceptanceCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit))
    );
    o.limits.work_credits = opt().limits.work_credits;
    o.limits.payload_bytes -= 1;
    let mut c = Counter::default();
    let e = run_native_physics_text_open_timed_plan_v1(t.path(), o, &mut c, &NO).unwrap_err();
    assert_eq!(e.stage, Stage::Header);
    assert_eq!(c.calls, 0);
    assert!(
        matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::Ledger{error}}if error.code==ResourceLedgerCodeV1::PayloadLimit&&error.need==Some(text.len() as u128)&&error.cap==Some((text.len()-1) as u128))
    );
    assert!(e.evidence.is_none() && e.initial.is_none() && e.summary.is_none());
}
struct OldCounter {
    calls: u64,
}
impl NativePhysicsTextTimedPlanConsumerV1 for OldCounter {
    fn consume(
        &mut self,
        _: &mut NativePhysicsTextTimedPlanSessionV1<'_, '_, '_, '_, '_>,
    ) -> Result<(), Stop> {
        self.calls += 1;
        Ok(())
    }
}
#[test]
fn n5b2f1_r_marker_profiles_do_not_fallback() {
    let text = deck(false);
    let t = Temp::new(&text);
    let mut c = OldCounter { calls: 0 };
    let e = run_native_physics_text_timed_plan_v1(t.path(), opt(), &mut c, &NO).unwrap_err();
    assert_eq!(c.calls, 0);
    assert_eq!(e.stage, Stage::Header);
    let old = Temp::new(&text.replace("NVMNATEXT5", "NVMNATEXT4"));
    let (mut c, mut o) = (OldCounter { calls: 0 }, opt());
    o.input_bytes = std::fs::metadata(old.path()).unwrap().len();
    let r = run_native_physics_text_timed_plan_v1(old.path(), o, &mut c, &NO).unwrap();
    let open = run(&text, 4, 0);
    assert_eq!(
        r.summary.current.state.time_bits,
        open.summary.current.state.time_bits
    );
    assert_eq!(
        r.summary.current.state.x_owner_id,
        open.summary.current.state.x_owner_id
    );
    assert_eq!(r.summary.current.program.schema_version, 2);
    assert_eq!(open.summary.current.program.schema_version, 3);
    assert_eq!(r.job.payload_spent, open.job.payload_spent);
}
