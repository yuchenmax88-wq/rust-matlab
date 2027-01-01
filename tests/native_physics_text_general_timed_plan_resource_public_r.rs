//! N5a3b2a independently frozen actual heterogeneous Text4 host resource proof.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ledger_v1::*};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static ID: AtomicU64 = AtomicU64::new(0);
type Opt = NativePhysicsTextGeneralTimedPlanOptionsV1;
type Stage = NativePhysicsTextTimedPlanStageV1;
type Cause = NativePhysicsTextGeneralTimedPlanCauseV1;
type Session<'s, 'r, 'a, 'j, 'c> = NativePhysicsTextGeneralTimedPlanSessionV1<'s, 'r, 'a, 'j, 'c>;
type Stop = NativePhysicsTextTimedPlanConsumerStopV1;
type Pull<'j> = NativeMnaDrivenGeneralTimedEventPullV1<'j>;
fn deck(extra: bool) -> String {
    let p = if extra { 5 } else { 4 };
    format!(
        "NVMNATEXT6 1 2 2 {p} 8 3 2 1\n[topology]\nV 0 gnd\nG 0 gnd\n[parameters]\n0 2 V\n1 1 S\n[programs]\n0 2 3\n[driven]\n0 1\n[knots]\n0 s 2 s 4 s\n[amplitudes]\n2 V 2 S 2 V 2 S 2 V 2 S\n1 1 2\n[driven]\n1\n[knots]\n0 s 4 s\n[amplitudes]\n1 S 1 S\n2 1 1\n[driven]\n0\n[knots]\n0 s\n[amplitudes]\n2 V\n3 1 4\n[driven]\n1\n[knots]\n0 s 1 s 2 s 4 s\n[amplitudes]\n1 S 1 S 1 S 1 S\n{}[targets]\n0 s 1 s 1 s 2 s 2 s 3 s 4 s 4 s\n[methods]\nInitial BE Event BE Event BE BDF2 Event\n[transitions]\n2 0\n4 1\n7 3\n[guess]\n2 V -2 A\n[end]\n",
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
            "ruat-n6a7a-r-{}-{}",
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
        file: NativePhysicsTextTimedPlanOptionsV1 {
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
        },
        linear: linear(4),
    }
}

fn linear(cap: u64) -> NativeMnaGeneralLinearPolicyV1 {
    let terminal = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::CertifiedPivots,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: cap,
    };
    NativeMnaGeneralLinearPolicyV1 {
        correction: NativeCscLuPolicyV1 {
            profile: NativeCscLuProfileV1::OrdinaryF64,
            ..terminal
        },
        terminal,
        solve: NativeCscLuSolvePolicyV1 {
            audit: NativeCscLuAuditV1::ExactComponentwise,
            relative_tolerance_bits: 0,
        },
    }
}

fn work(w: NativeMnaNonlinearWorkV1) -> u128 {
    w.validate
        + w.initial_check
        + w.direction_schedule
        + w.original_csc
        + w.negative_rhs
        + w.normalization
        + w.normalized_csc
        + w.solver
        + w.original_audit
        + w.trial_schedule
        + w.candidate_scale
        + w.candidate_add
        + w.reevaluation_coefficient
        + w.reevaluation
        + w.decision
}
fn paid_sample(s: NativeMnaDrivePwlReceiptV1) -> u128 {
    match s {
        NativeMnaDrivePwlReceiptV1::Exact(r) => r.time_validation.prepaid + r.lookup_work.prepaid,
        NativeMnaDrivePwlReceiptV1::Interpolated(r) => {
            r.time_validation.prepaid + r.lookup_work.prepaid + r.interpolation_work.prepaid
        }
    }
}
fn total(q: &NativeMnaDrivenGeneralAcceptanceReceiptV1) -> u128 {
    let a = &q.acceptance.acceptance;
    a.time_validation.prepaid
        + paid_sample(q.acceptance.sample)
        + a.initial_evaluation.work.prepaid
        + a.initial_evaluation
            .coefficient_work
            .map_or(0, |w| w.prepaid)
        + work(a.nonlinear.work)
        + q.gauge.work.prepaid
        + q.canonical.prepaid
        + q.terminal_factor.work.prepaid
        + a.physical.work.prepaid
        + a.publication.prepaid
}

fn gate(q: &NativeMnaDrivenGeneralAcceptanceReceiptV1) {
    let d = q.acceptance.acceptance.nonlinear.final_eval_descriptor;
    assert_eq!(q.gauge.descriptor, d);
    assert_eq!(q.acceptance.acceptance.physical.descriptor, d);
    let m = q.canonical.matrix;
    assert_eq!(m, q.terminal_factor.descriptor.source);
    assert_eq!([m.ptr_owner, m.row_owner], d.numeric_coordinate_owner_ids);
    assert_eq!(m.value_owner, d.output_owner_ids[2]);
    assert_eq!(
        q.canonical.prepaid,
        2 * (u128::from(m.shape.cols) + 1) + u128::from(m.shape.cols) + 4 * u128::from(m.nnz)
    );
    assert_eq!(
        q.terminal_factor.descriptor.rank,
        NativeCscLuRankEvidenceV1::ProvenNonSingular {
            pivots: m.shape.rows
        }
    );
    assert_eq!(q.terminal_factor.descriptor.policy, q.linear.terminal);
    assert_eq!(q.acceptance.acceptance.nonlinear.work.normalization, 0);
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
impl NativePhysicsTextGeneralTimedPlanConsumerV1 for Inspect {
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        assert_eq!(self.calls, 1);
        assert_eq!(s.linear_policy(), linear(4));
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
fn run(s: &str, count: u64, mode: u8) -> NativePhysicsTextGeneralTimedPlanReceiptV1 {
    let t = Temp::new(s);
    let mut c = Inspect {
        calls: 0,
        count,
        mode,
        before: None,
    };
    let r = run_native_physics_text_general_timed_plan_v1(t.path(), opt(), &mut c, &NO).unwrap();
    assert_eq!(c.calls, 1);
    r
}
#[test]
fn n6a7a_r_actual_heterogeneous_programs_and_extra_unused_fee() {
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
fn n6a7a_r_true_event_and_actual_terminal_confirmation() {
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
impl NativePhysicsTextGeneralTimedPlanConsumerV1 for Counter {
    fn consume(&mut self, _: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        Ok(())
    }
}
#[test]
fn n6a7a_r_consumer_stop_invalid_ingress_no_callback() {
    let text = deck(false);
    let t = Temp::new(&text);
    let mut c = Inspect {
        calls: 0,
        count: 4,
        mode: 1,
        before: None,
    };
    let e = fail(run_native_physics_text_general_timed_plan_v1(
        t.path(),
        opt(),
        &mut c,
        &NO,
    ));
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
            text.replace("NVMNATEXT6", "NVMNATEXT4"),
            Stage::Header,
            None,
            None,
        ),
        (
            text.replace("NVMNATEXT6", "NVMNATEXT5"),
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
        let e = fail(run_native_physics_text_general_timed_plan_v1(
            t.path(),
            opt(),
            &mut c,
            &NO,
        ));
        assert_eq!(c.calls, 0);
        assert_eq!(e.stage, stage);
        if stage == Stage::Header {
            assert!(matches!(
                e.cause,
                Cause::Ingress {
                    cause: NativePhysicsCauseV1::TextSyntax { offset: 0 }
                }
            ));
        }
        assert_eq!(
            (e.program_index, e.transition_index),
            (program_index, transition_index)
        );
        assert!(e.evidence.is_none() && e.initial.is_none() && e.summary.is_none());
    }
    let mut o = opt();
    o.file.input_bytes = text.len() as u64 - 1;
    let mut c = Counter::default();
    let e = fail(run_native_physics_text_general_timed_plan_v1(
        t.path(),
        o,
        &mut c,
        &NO,
    ));
    assert_eq!(c.calls, 0);
    assert!(
        matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::InputLimit{need,cap}} if need==text.len() as u64&&cap+1==need)
    );
    assert!(e.evidence.is_none() && e.initial.is_none() && e.summary.is_none());
}
#[test]
fn n6a7a_r_exact_metadata_quote() {
    let mut o = opt();
    let q = quote_native_physics_text_general_timed_plan_context_v1(o).unwrap();
    assert_eq!(
        NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_METADATA_ROLES_V1.len(),
        13
    );
    assert_eq!(
        q.metadata.shell_bytes,
        (*NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_METADATA_ROLES_V1
            .iter()
            .max()
            .unwrap() as u64)
            .max(NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1)
    );
    assert!(
        NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_METADATA_ROLES_V1
            .into_iter()
            .all(|v| v as u64 <= q.metadata.shell_bytes)
    );
    assert_eq!(
        q.metadata.shell_bytes,
        NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_METADATA_SHELL_BYTES_V1
    );
    o.file.slots.metadata_bytes = q.metadata.metadata_bytes;
    let t = Temp::new(&deck(false));
    let mut c = Counter::default();
    assert!(run_native_physics_text_general_timed_plan_v1(t.path(), o, &mut c, &NO).is_ok());
    assert_eq!(c.calls, 1);
    o.file.slots.metadata_bytes -= 1;
    let mut c = Counter::default();
    let e = fail(run_native_physics_text_general_timed_plan_v1(
        t.path(),
        o,
        &mut c,
        &NO,
    ));
    assert_eq!(e.stage, Stage::Context);
    assert_eq!(c.calls, 0);
    assert!(
        matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::Ledger{error}}if error.code==ResourceLedgerCodeV1::MetadataLimit)
    );
}

type RE = NativeMnaDrivenGeneralTimedEventRosterErrorV1;
type TE = NativeMnaDrivenGeneralTimedEventErrorV1;
type AC = NativeMnaDrivenGeneralAcceptanceCauseV1;
type EC = NativeMnaDrivenGeneralEventAcceptanceCauseV1;
type RunError = NativePhysicsTextGeneralTimedPlanRunErrorV1;
fn fail<T>(r: Result<T, RunError>) -> RunError {
    match r {
        Ok(_) => panic!("actual scope must refuse"),
        Err(e) => e,
    }
}
#[test]
fn n6a7a_r_exact_file_payload_and_work_one_short() {
    let text = deck(false);
    let t = Temp::new(&text);
    let mut o = opt();
    o.file.input_bytes = text.len() as u64;
    o.file.limits.payload_bytes = o.file.input_bytes;
    let mut c = Counter::default();
    let actual = run_native_physics_text_general_timed_plan_v1(t.path(), o, &mut c, &NO).unwrap();
    assert_eq!(actual.job.payload_spent, o.file.input_bytes);
    assert_eq!(c.calls, 1);
    o.file.limits.work_credits = actual.job.work_spent;
    let mut c = Counter::default();
    let exact = run_native_physics_text_general_timed_plan_v1(t.path(), o, &mut c, &NO).unwrap();
    assert_eq!(exact.job.work_spent, actual.job.work_spent);
    assert_eq!(c.calls, 1);
    o.file.limits.work_credits -= 1;
    let mut c = Counter::default();
    let e = fail(run_native_physics_text_general_timed_plan_v1(
        t.path(),
        o,
        &mut c,
        &NO,
    ));
    assert_eq!(e.stage, Stage::Start);
    assert_eq!(c.calls, 0);
    assert!(e.evidence.is_some() && e.initial.is_none() && e.summary.is_none());
    let Cause::Start {
        error:
            RE::Timed {
                selection: None,
                error: TE::Initial { error, .. },
            },
    } = e.cause
    else {
        panic!("actual selected initial")
    };
    assert!(error.terminal_factor.is_some());
    let AC::Lower(NativeMnaDrivenAcceptanceErrorV1::Acceptance { error, .. }) = error.cause else {
        panic!("actual publish")
    };
    assert_eq!(error.stage, NativeMnaInitialAcceptanceStageV1::Publish);
    assert!(
        matches!(error.cause,NativeMnaInitialAcceptanceCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit)
    );
    o.file.limits.work_credits = opt().file.limits.work_credits;
    o.file.limits.payload_bytes -= 1;
    let mut c = Counter::default();
    let e = fail(run_native_physics_text_general_timed_plan_v1(
        t.path(),
        o,
        &mut c,
        &NO,
    ));
    assert_eq!(e.stage, Stage::Header);
    assert_eq!(c.calls, 0);
    assert!(
        matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::Ledger{error}}if error.code==ResourceLedgerCodeV1::PayloadLimit&&error.need==Some(text.len()as u128)&&error.cap==Some((text.len()-1)as u128))
    );
}
struct OC(u64);
impl NativePhysicsTextTimedPlanConsumerV1 for OC {
    fn consume(
        &mut self,
        _: &mut NativePhysicsTextTimedPlanSessionV1<'_, '_, '_, '_, '_>,
    ) -> Result<(), Stop> {
        self.0 += 1;
        Ok(())
    }
}
impl NativePhysicsTextOpenTimedPlanConsumerV1 for OC {
    fn consume(
        &mut self,
        _: &mut NativePhysicsTextOpenTimedPlanSessionV1<'_, '_, '_, '_, '_>,
    ) -> Result<(), Stop> {
        self.0 += 1;
        Ok(())
    }
}
#[test]
fn n6a7a_r_no_marker_fallback() {
    let t = Temp::new(&deck(false));
    let mut c = OC(0);
    let o = opt();
    let a = match run_native_physics_text_timed_plan_v1(t.path(), o.file, &mut c, &NO) {
        Ok(_) => panic!("Text4 rejects Text6"),
        Err(e) => e,
    };
    let b = match run_native_physics_text_open_timed_plan_v1(t.path(), o.file, &mut c, &NO) {
        Ok(_) => panic!("Text5 rejects Text6"),
        Err(e) => e,
    };
    assert_eq!(a.stage, Stage::Header);
    assert_eq!(b.stage, Stage::Header);
    assert_eq!(c.0, 0);
    assert!(matches!(
        a.cause,
        NativePhysicsTextTimedPlanCauseV1::Ingress {
            cause: NativePhysicsCauseV1::TextSyntax { offset: 0 }
        }
    ));
    assert!(matches!(
        b.cause,
        NativePhysicsTextOpenTimedPlanCauseV1::Ingress {
            cause: NativePhysicsCauseV1::TextSyntax { offset: 0 }
        }
    ));
}
#[test]
fn n6a7a_r_explicit_policy_charged_lower_not_quote() {
    let t = Temp::new(&deck(false));
    let mut o = opt();
    o.linear.terminal.profile = NativeCscLuProfileV1::OrdinaryF64;
    assert!(quote_native_physics_text_general_timed_plan_context_v1(o).is_ok());
    let mut c = Counter::default();
    let e = fail(run_native_physics_text_general_timed_plan_v1(
        t.path(),
        o,
        &mut c,
        &NO,
    ));
    assert_eq!(e.stage, Stage::Start);
    assert_eq!(c.calls, 0);
    assert!(e.evidence.is_some() && e.initial.is_none() && e.summary.is_none());
    let Cause::Start {
        error:
            RE::Timed {
                selection: None,
                error: TE::Initial { error, .. },
            },
    } = e.cause
    else {
        panic!("actual initial")
    };
    assert_eq!(error.linear, o.linear);
    assert!(error.terminal_factor.is_none() && error.gauge.is_none());
    let AC::Policy {
        completed,
        sample,
        error,
    } = error.cause
    else {
        panic!("actual charged validation")
    };
    assert!(completed.initial_evaluation.is_some());
    assert_eq!(
        error.code,
        NativeMnaGeneralPolicyCodeV1::TerminalMustCertified
    );
    assert_eq!(error.work.authorized, 128);
    assert!(matches!(sample, NativeMnaDrivePwlReceiptV1::Exact(_)));
}
use std::io::{BufWriter, Write};
fn chain_file(n: u64) -> Temp {
    let t = Temp::new("");
    let mut w = BufWriter::new(std::fs::File::create(t.path()).unwrap());
    let b = n / 2;
    let z = 9 * b - 1;
    let sources = 2 * n;
    writeln!(w, "NVMNATEXT6 {n} {z} {z} 2 4 1 {n} 0\n[topology]").unwrap();
    // Same actual N6a6 topology ordering, but the old diagonal extra G=1 for exact half pivots.
    for i in 0..n {
        writeln!(w, "G {i} gnd").unwrap();
    }
    for k in 0..b {
        let i = 2 * k;
        writeln!(w, "VCCS {i} gnd {} gnd\nVCCS {} gnd {i} gnd", i + 1, i + 1).unwrap();
        if k + 1 < b {
            writeln!(w, "VCCS {i} gnd {} gnd", i + 2).unwrap();
        }
        writeln!(w, "I gnd {i}\nI gnd {}", i + 1).unwrap();
    }
    for i in 0..n {
        writeln!(w, "G {i} gnd").unwrap();
    }
    writeln!(w, "[parameters]").unwrap();
    let mut at = 0;
    let mut ord = Vec::new();
    for _ in 0..n {
        writeln!(w, "{at} 1 S").unwrap();
        at += 1;
    }
    for k in 0..b {
        writeln!(w, "{at} 2 S\n{} 1 S", at + 1).unwrap();
        at += 2;
        if k + 1 < b {
            writeln!(w, "{at} 0.25 S").unwrap();
            at += 1;
        }
        ord.extend([at, at + 1]);
        writeln!(w, "{at} 0 A\n{} 0 A", at + 1).unwrap();
        at += 2;
    }
    for _ in 0..n {
        ord.push(at);
        writeln!(w, "{at} 1 S").unwrap();
        at += 1;
    }
    assert_eq!(at, z);
    assert_eq!(ord.len() as u64, sources);
    writeln!(w, "[programs]").unwrap();
    for p in 0..2 {
        writeln!(w, "{p} {sources} 2\n[driven]").unwrap();
        for i in &ord {
            writeln!(w, "{i}").unwrap();
        }
        writeln!(w, "[knots]\n0 s 2 s\n[amplitudes]").unwrap();
        for knot in 0..2 {
            for k in 0..b {
                let first = if p == 0 || knot == 0 {
                    "0"
                } else if k + 1 < b {
                    "6.5"
                } else {
                    "6"
                };
                let second = if p == 0 || knot == 0 { "0" } else { "4" };
                writeln!(w, "{first} A {second} A").unwrap();
            }
            for _ in 0..n {
                writeln!(w, "{} S", if p == 0 { "1" } else { "-0" }).unwrap();
            }
        }
    }
    writeln!(
        w,
        "[targets]\n0 s 1 s 1 s 2 s\n[methods]\nInitial BE Event BE\n[transitions]\n2 1\n[guess]"
    )
    .unwrap();
    for _ in 0..n {
        writeln!(w, "0 V").unwrap();
    }
    writeln!(w, "[end]").unwrap();
    w.flush().unwrap();
    drop(w);
    t
}
fn chain_options(t: &Temp, n: u64, short: bool) -> Opt {
    let mut o = opt();
    let bytes = std::fs::metadata(t.path()).unwrap().len();
    o.file.input_bytes = bytes;
    o.file.limits.payload_bytes = bytes;
    o.file.limits.resident_bytes = 512 << 20;
    o.file.limits.work_credits = 1_000_000_000_000;
    o.file.slots.owners = 512;
    o.file.slots.pins = 512;
    o.file.slots.reservations = 512;
    o.linear = linear(3 * n - 2);
    if short {
        o.linear.correction.fill_slots -= 1;
    }
    o.file.slots.metadata_bytes = quote_native_physics_text_general_timed_plan_context_v1(o)
        .unwrap()
        .metadata
        .metadata_bytes;
    o
}
struct Chain {
    n: u64,
    short: bool,
    calls: u64,
    policy: NativeMnaGeneralLinearPolicyV1,
}
impl NativePhysicsTextGeneralTimedPlanConsumerV1 for Chain {
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        assert_eq!(s.linear_policy(), self.policy);
        let e = *s.evidence();
        assert_eq!(e.structure.source.nodes, self.n);
        assert_eq!(e.program_count, 2);
        assert_eq!(e.roster.descriptor.row_count, 1);
        assert_eq!(e.guess_count, self.n);
        let left = s.program_bind_receipt(0).unwrap().descriptor;
        let right = s.program_bind_receipt(1).unwrap().descriptor;
        assert_ne!(left.drive_owner_ids, right.drive_owner_ids);
        assert_eq!(right.source_count, 2 * self.n);
        let before = s.job_snapshot().unwrap();
        assert_eq!(before.payload_spent, e.file_bytes);
        assert_eq!(before.live_reservations, 3);
        assert!(s.runner().current_as_slice().iter().all(|v| *v == 0.));
        let r = s.step().unwrap();
        assert!(r.selection.is_none());
        let Pull::Advanced {
            selection,
            acceptance,
            retired,
        } = r.outcome
        else {
            panic!("initial BE")
        };
        fixed(selection.work, 16);
        gate(&acceptance);
        assert!(retired.is_none());
        assert_eq!(
            s.job_snapshot().unwrap().work_spent - before.work_spent,
            total(&acceptance) + 16
        );
        let prev = s.runner().current_descriptor();
        let old = s.runner().older_descriptor();
        let now = s.job_snapshot().unwrap();
        if self.short {
            for _ in 0..2 {
                let err = match s.step() {
                    Ok(_) => panic!("fixed policy cannot fill"),
                    Err(e) => e,
                };
                let RE::Timed {
                    selection: Some(row),
                    error: TE::Event { selection, error },
                } = err
                else {
                    panic!("actual selected failure")
                };
                fixed(row.work, 64);
                fixed(selection.work, 16);
                assert_eq!(row.right_program, right);
                let EC::Direction {
                    sample, progress, ..
                } = &error.cause
                else {
                    panic!("actual correction fill")
                };
                assert!(
                    matches!(sample,NativeMnaDrivePwlReceiptV1::Interpolated(q)if q.descriptor.program==right)
                );
                let NativeMnaGeneralDirectionCauseV1::Factor(err) = &progress.cause else {
                    panic!("actual factor")
                };
                assert!(matches!(
                    err.cause,
                    NativeCscLuCauseV1::Input {
                        code: NativeCscLuFailureCodeV1::FillLimit,
                        need: Some(10),
                        cap: Some(9),
                        ..
                    }
                ));
                assert_eq!(s.runner().active_program(), left);
                assert_eq!(s.runner().current_descriptor(), prev);
                assert_eq!(s.runner().older_descriptor(), old);
                let a = s.job_snapshot().unwrap();
                assert_eq!(
                    (
                        a.pinned_bytes,
                        a.pending_bytes,
                        a.distinct_pins,
                        a.payload_spent
                    ),
                    (
                        now.pinned_bytes,
                        now.pending_bytes,
                        now.distinct_pins,
                        now.payload_spent
                    )
                );
            }
            return Err(NativePhysicsTextTimedPlanConsumerStopV1);
        }
        let r = s.step().unwrap();
        let row = r.selection.unwrap();
        fixed(row.work, 64);
        assert_eq!(row.right_program, right);
        let Pull::Event {
            selection,
            acceptance,
            previous,
            retired,
        } = r.outcome
        else {
            panic!("actual Event")
        };
        fixed(selection.work, 16);
        assert_eq!(selection.ordinal, 2);
        assert_eq!(previous.descriptor(), prev);
        assert_eq!(retired.unwrap().descriptor(), old.unwrap());
        drop(previous);
        gate(&acceptance.acceptance);
        let q = acceptance.acceptance;
        assert_eq!(
            s.job_snapshot().unwrap().work_spent - now.work_spent,
            total(&q) + 80
        );
        assert_eq!(q.linear, self.policy);
        assert_eq!(q.terminal_factor.descriptor.source.nnz, 5 * self.n / 2 - 1);
        assert_eq!(q.terminal_factor.descriptor.fill_insertions, self.n / 2 - 1);
        assert_eq!(
            q.acceptance
                .acceptance
                .physical
                .physical
                .resistor_absorbed_w,
            self.n as f64
        );
        assert_eq!(
            q.acceptance.acceptance.physical.physical.power_balance_w,
            0.
        );
        assert!(
            matches!(q.acceptance.sample,NativeMnaDrivePwlReceiptV1::Interpolated(z)if z.descriptor.program==right&&z.initialized_values==2*self.n&&z.actual_capacity_bytes==16*self.n)
        );
        assert_eq!(s.runner().active_program(), right);
        assert!(s.runner().older_descriptor().is_none());
        assert!(s.runner().current_as_slice().iter().all(|v| *v == 1.));
        let b = s.job_snapshot().unwrap();
        let r = s.step().unwrap();
        assert!(r.selection.is_none());
        let Pull::Advanced {
            selection,
            acceptance,
            retired,
        } = r.outcome
        else {
            panic!("actual restart")
        };
        assert_eq!(
            s.job_snapshot().unwrap().work_spent - b.work_spent,
            total(&acceptance) + 16
        );
        fixed(selection.work, 16);
        gate(&acceptance);
        assert!(retired.is_none());
        assert_eq!(acceptance.linear, self.policy);
        assert_eq!(s.runner().older_descriptor().unwrap().state.lineage_id, 3);
        assert_eq!(s.runner().current_descriptor().state.lineage_id, 4);
        assert!(s.runner().current_as_slice().iter().all(|v| *v == 2.));
        assert!(!s.terminal_confirmed());
        assert!(s.summary().exhausted);
        let b = s.job_snapshot().unwrap();
        assert!(matches!(
            s.step().unwrap().outcome,
            Pull::Finished { last_step_index: 3 }
        ));
        assert_eq!(s.job_snapshot().unwrap(), b);
        assert!(s.terminal_confirmed());
        Ok(())
    }
}
#[test]
fn n6a7a_r_actual_connected_100k_and_fill_refusal() {
    for (n, short) in [(4, true), (100_000, false)] {
        let t = chain_file(n);
        let o = chain_options(&t, n, short);
        let mut c = Chain {
            n,
            short,
            calls: 0,
            policy: o.linear,
        };
        let r = run_native_physics_text_general_timed_plan_v1(t.path(), o, &mut c, &NO);
        assert_eq!(c.calls, 1);
        if short {
            let e = fail(r);
            assert_eq!(e.stage, Stage::Consumer);
            assert!(matches!(
                e.cause,
                Cause::Consumer {
                    stop_requested: true,
                    last_step_error: Some(RE::Timed {
                        selection: Some(_),
                        error: TE::Event { .. }
                    })
                }
            ));
            assert_eq!(e.summary.unwrap().current.state.lineage_id, 2);
        } else {
            let q = r.unwrap();
            assert_eq!(q.job.payload_spent, o.file.input_bytes);
            assert!(q.summary.exhausted && q.summary.terminal_confirmed);
            gate(&q.initial.acceptance);
        }
    }
}
#[test]
fn n6a7a_r_actual_owner_slot_short_before_callback() {
    let t = Temp::new(&deck(false));
    let mut o = opt();
    o.file.slots.owners = 1;
    let mut c = Counter::default();
    let e = fail(run_native_physics_text_general_timed_plan_v1(
        t.path(),
        o,
        &mut c,
        &NO,
    ));
    assert_eq!(c.calls, 0);
    assert!(e.evidence.is_none() && e.initial.is_none() && e.summary.is_none());
    assert!(
        matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::Ledger{error}}if error.dimension==Some(ResourceLedgerDimensionV1::OwnerSlots))
    );
}
