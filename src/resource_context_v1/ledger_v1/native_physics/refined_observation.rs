//! Explicit schema-3 native scheduled physical refinement stream.
use super::observation::{Resolved, observation_stream_functions};
use super::*;

#[cfg(test)]
use std::cell::RefCell;
#[cfg(test)]
thread_local! {
    pub(in crate::resource_context_v1::ledger_v1) static TEST_NATIVE_PHYSICS_REFINED_CONTEXT_PROBE:
        RefCell<Option<fn(&ResourceContextV1)>> = const { RefCell::new(None) };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsRefinedObservationFrameV3 {
    Header,
    StateBegin {
        ordinal: u64,
    },
    PhysicalRefinement {
        ordinal: u64,
    },
    Observations {
        ordinal: u64,
        start: u64,
        count: u64,
    },
    StateEnd {
        ordinal: u64,
    },
    End,
}
use NativePhysicsRefinedObservationFrameV3 as Frame;
impl Frame {
    fn stage(self) -> S {
        match self {
            Self::Header => S::OutputHeader,
            Self::End => S::OutputEnd,
            _ => S::OutputState,
        }
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct NativePhysicsRefinedObservationProgressV3 {
    pub accepted_prefix: u64,
    pub emitted_prefix: u64,
    pub response_bytes: u64,
    pub active_ordinal: Option<u64>,
    pub state_begin_emitted: bool,
    pub observations_emitted: u64,
    pub repair_expected: bool,
    pub repair_emitted: bool,
}
use NativePhysicsRefinedObservationProgressV3 as P;
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativePhysicsRefinedObservationCauseV3 {
    Native(NativePhysicsCauseV1),
    RefinedTrajectory {
        error: NativeMnaDrivenScheduledPhysicalRefinementErrorV1,
    },
    ObserveRange {
        start: u64,
        count: u64,
        unknowns: u64,
    },
}
use NativePhysicsRefinedObservationCauseV3 as OC;
#[derive(Debug, PartialEq)]
pub struct NativePhysicsRefinedObservationRunErrorV3 {
    pub stage: NativePhysicsStageV1,
    pub cause: NativePhysicsRefinedObservationCauseV3,
    pub progress: NativePhysicsRefinedObservationProgressV3,
    pub frame: Option<NativePhysicsRefinedObservationFrameV3>,
    pub job: Option<ResourceJobSnapshotV1>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsRefinedObservationRunReceiptV3 {
    pub diode_devices: u64,
    pub progress: NativePhysicsRefinedObservationProgressV3,
    pub job: ResourceJobSnapshotV1,
}
type ObsOptions = NativePhysicsObservationOptionsV2;
type ObsRun =
    Result<NativePhysicsRefinedObservationRunReceiptV3, NativePhysicsRefinedObservationRunErrorV3>;
pub(super) struct ObservationFailureSlot(Option<NativePhysicsRefinedObservationRunErrorV3>);
impl ObservationFailureSlot {
    #[cold]
    #[inline(never)]
    fn record(
        &mut self,
        p: P,
        stage: S,
        cause: OC,
        frame: Option<Frame>,
        job: Option<&JobBudgetV1>,
    ) -> Stop {
        assert!(
            self.0.is_none(),
            "native observation first failure already recorded"
        );
        self.0 = Some(NativePhysicsRefinedObservationRunErrorV3 {
            stage,
            cause,
            progress: p,
            frame,
            job: job.and_then(|j| j.snapshot().ok()),
        });
        #[cfg(test)]
        {
            let actual = self.0.as_ref().expect("recorded");
            checkpoint(TestPoint::NativePhysicsRefinedObservationFailureRecorded {
                stage: actual.stage,
                frame: actual.frame,
                progress: actual.progress,
                job: actual.job,
            });
        }
        Stop
    }
    #[cold]
    #[inline(never)]
    fn frame(&mut self, p: P, frame: Frame, cause: SimpleCause, job: &JobBudgetV1) -> Stop {
        self.record(
            p,
            frame.stage(),
            OC::Native(cause.into()),
            Some(frame),
            Some(job),
        )
    }
    #[cold]
    #[inline(never)]
    fn refined(
        &mut self,
        p: P,
        error: NativeMnaDrivenScheduledPhysicalRefinementErrorV1,
        job: &JobBudgetV1,
    ) -> Stop {
        self.record(
            p,
            S::Advance,
            OC::RefinedTrajectory { error },
            None,
            Some(job),
        )
    }
    fn frame_ledger(&mut self, p: P, frame: Frame, error: E, job: &JobBudgetV1) -> Stop {
        self.frame(p, frame, SimpleCause::Ledger { error }, job)
    }
}
impl HostFailure<P> for ObservationFailureSlot {
    #[cold]
    #[inline(never)]
    fn simple(&mut self, p: P, stage: S, cause: SimpleCause, job: Option<&JobBudgetV1>) -> Stop {
        self.record(p, stage, OC::Native(cause.into()), None, job)
    }
    #[cold]
    #[inline(never)]
    fn ingress(&mut self, cause: IngressFailure, job: &JobBudgetV1) -> Stop {
        self.simple(P::default(), cause.stage, cause.cause, Some(job))
    }
    #[cold]
    #[inline(never)]
    fn source(&mut self, p: P, stage: S, error: NativeMnaErrorV1, job: &JobBudgetV1) -> Stop {
        self.record(
            p,
            stage,
            OC::Native(Cause::Source { error }),
            None,
            Some(job),
        )
    }
    #[cold]
    #[inline(never)]
    fn drive(&mut self, p: P, error: NativeMnaDriveErrorV1, job: &JobBudgetV1) -> Stop {
        self.record(
            p,
            S::Drive,
            OC::Native(Cause::Drive { error }),
            None,
            Some(job),
        )
    }
    #[cold]
    #[inline(never)]
    fn schedule(&mut self, p: P, error: NativeMnaDrivenScheduleErrorV1, job: &JobBudgetV1) -> Stop {
        self.record(
            p,
            S::Schedule,
            OC::Native(Cause::Schedule { error }),
            None,
            Some(job),
        )
    }
    #[cold]
    #[inline(never)]
    fn trajectory(
        &mut self,
        p: P,
        stage: S,
        error: NativeMnaDrivenScheduledTrajectoryErrorV1,
        job: &JobBudgetV1,
    ) -> Stop {
        self.record(
            p,
            stage,
            OC::Native(Cause::Trajectory { error }),
            None,
            Some(job),
        )
    }
}
struct RefinedLane;
pub fn quote_native_physics_refined_observation_context_v3(
    options: ObsOptions,
) -> R<ResourceContextQuoteV1> {
    if !observation::valid(options) {
        return Err(error(C::InvalidRequest));
    }
    quote_context_with_shell(
        ResourceRequestV1::ExplicitV1(options.limits),
        options.slots,
        NATIVE_PHYSICS_REFINED_OBSERVATION_METADATA_SHELL_BYTES_V3,
    )
}
pub fn quote_native_physics_text_refined_observation_context_v3(
    options: ObsOptions,
) -> R<ResourceContextQuoteV1> {
    if !observation::valid(options) {
        return Err(error(C::InvalidRequest));
    }
    quote_context_with_shell(
        ResourceRequestV1::ExplicitV1(options.limits),
        options.slots,
        NATIVE_PHYSICS_TEXT_REFINED_OBSERVATION_METADATA_SHELL_BYTES_V3,
    )
}
pub fn run_native_physics_refined_observation_v3(
    path: &Path,
    options: ObsOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> ObsRun {
    run_observation::<BinaryCarrier, true>(path, options, writer, cancel)
}
/// Explicit original diagnostic comparator; never an automatic fallback.
pub fn run_native_physics_original_refined_observation_v3(
    path: &Path,
    options: ObsOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> ObsRun {
    run_observation::<BinaryCarrier, false>(path, options, writer, cancel)
}
pub fn run_native_physics_text_refined_observation_v3(
    path: &Path,
    options: ObsOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> ObsRun {
    run_observation::<text::TextCursor, true>(path, options, writer, cancel)
}
/// Text-carrier equivalent of the original diagnostic comparator.
pub fn run_native_physics_text_original_refined_observation_v3(
    path: &Path,
    options: ObsOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> ObsRun {
    run_observation::<text::TextCursor, false>(path, options, writer, cancel)
}
pub fn run_native_physics_projected_refined_observation_v3(
    path: &Path,
    options: ObsOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> ObsRun {
    run_native_physics_refined_observation_v3(path, options, writer, cancel)
}
pub fn run_native_physics_text_projected_refined_observation_v3(
    path: &Path,
    options: ObsOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> ObsRun {
    run_native_physics_text_refined_observation_v3(path, options, writer, cancel)
}
fn run_observation<T: Carrier, const PROJECTED: bool>(
    path: &Path,
    options: ObsOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> ObsRun {
    let mut failure = ObservationFailureSlot(None);
    match run_inner::<T, RefinedLane, PROJECTED>(path, options, writer, cancel, &mut failure) {
        Ok(receipt) => {
            assert!(
                failure.0.is_none(),
                "native observation success recorded failure"
            );
            Ok(receipt)
        }
        Err(Stop) => Err(failure
            .0
            .take()
            .expect("native observation missing first failure")),
    }
}

observation_stream_functions!("3", "native-scheduled-discrete-refined-observations-v3",
    ",\"physical_refinement\":\"one-full-strict-descent\"", ",\"repair_expected\":false,\"repair_emitted\":false";
    NativePhysicsRefinedObservationBeforeOutputWork, NativePhysicsRefinedObservationAfterOutputWork,
    NativePhysicsRefinedObservationRead, NativePhysicsRefinedObservationBeforeOutputWrite;
    [repair_expected, repair_emitted]);

fn repair_work(line: &mut Line, w: &WorkPrepayReceiptV1) -> fmt::Result {
    write!(
        line,
        r#"{{"prepaid":{},"authorized":{},"unused":{},"actions":{},"refills":{},"barriers":{}}}"#,
        w.prepaid, w.authorized, w.unused, w.actions, w.refills, w.barriers
    )
}
fn repair_counts(line: &mut Line, n: &NativeMnaNonlinearCountsV1) -> fmt::Result {
    write!(
        line,
        r#"{{"directions_issued":{},"directions_completed":{},"trials_issued":{},"trials_completed":{},"accepted_iterations":{},"rejected_trials":{}}}"#,
        n.directions_issued,
        n.directions_completed,
        n.trials_issued,
        n.trials_completed,
        n.accepted_iterations,
        n.rejected_trials
    )
}
fn evidence_line(
    line: &mut Line,
    ordinal: u64,
    ev: &NativeMnaPhysicalRefinementEvidenceV1,
) -> fmt::Result {
    let (Some(eligibility), Some(decision), Some(final_candidate)) = (
        &ev.eligibility_work,
        &ev.decision,
        &ev.final_candidate_descriptor,
    ) else {
        return Err(fmt::Error);
    };
    if ev.first_audit.stage != NativeMnaPhysicalAuditStageV1::Device
        || !ev.repair_direction_issued
        || ev.decision_within != Some(true)
        || ev.decision_strict_descent != Some(true)
        || decision.outcome != NativeMnaNonlinearDecisionOutcomeV1::WithinRepresentedTolerance
    {
        return Err(fmt::Error);
    }
    let first = ev.first_descriptor.x_owner_id;
    let final_owner = final_candidate.x_owner_id;
    let w = &ev.witness;
    let a = &ev.first_audit;
    let b = &decision.bounds;
    write!(
        line,
        r#"{{"schema":3,"kind":"physical_refinement","ordinal":{},"first_x_owner":[{},{}],"final_x_owner":[{},{}],"witness":{{"record":{},"branch_row":{},"signed_lower_bits":"{:016x}","signed_upper_bits":"{:016x}","defect_upper_bits":"{:016x}","local_scale_bits":"{:016x}","threshold_bits":"{:016x}"}},"first_audit":{{"stage":"Device","index":"#,
        ordinal,
        first.slot,
        first.generation,
        final_owner.slot,
        final_owner.generation,
        w.record,
        w.branch_row,
        w.signed_lower_bits,
        w.signed_upper_bits,
        w.defect_upper_bits,
        w.local_scale_bits,
        w.threshold_bits
    )?;
    optional(line, a.index)?;
    write!(
        line,
        r#","lengths":[{},{}],"requested_bytes":[{},{}],"actual_capacity_bytes":["#,
        a.lengths[0], a.lengths[1], a.requested_bytes[0], a.requested_bytes[1]
    )?;
    optional(line, a.actual_capacity_bytes[0])?;
    line.write_str(",")?;
    optional(line, a.actual_capacity_bytes[1])?;
    line.write_str(r#"],"work":"#)?;
    repair_work(line, &a.work)?;
    line.write_str(r#"},"first_counts":"#)?;
    repair_counts(line, &ev.first_counts)?;
    line.write_str(r#","eligibility_work":"#)?;
    repair_work(line, eligibility)?;
    write!(
        line,
        r#","repair_direction_issued":{},"decision":{{"checked_rows":{},"outcome":"WithinRepresentedTolerance","bounds":{{"old_lower_bits":["{:016x}","{:016x}"],"old_upper_bits":["{:016x}","{:016x}"],"new_lower_bits":["{:016x}","{:016x}"],"new_upper_bits":["{:016x}","{:016x}"]}},"work":"#,
        ev.repair_direction_issued,
        decision.checked_rows,
        b.old_lower_bits[0],
        b.old_lower_bits[1],
        b.old_upper_bits[0],
        b.old_upper_bits[1],
        b.new_lower_bits[0],
        b.new_lower_bits[1],
        b.new_upper_bits[0],
        b.new_upper_bits[1]
    )?;
    repair_work(line, &decision.work)?;
    writeln!(
        line,
        r#"}},"decision_within":{},"decision_strict_descent":{}}}"#,
        ev.decision_within.ok_or(fmt::Error)?,
        ev.decision_strict_descent.ok_or(fmt::Error)?
    )
}
#[allow(clippy::too_many_arguments)]
fn emit_refined_state(
    job: &JobBudgetV1,
    p: &mut P,
    cursor: &NativeMnaDrivenScheduledTrajectoryV1<'_, '_, '_>,
    selection: &NativeMnaDrivenScheduleSelectionReceiptV1,
    receipt: &NativeMnaDrivenAcceptanceReceiptV1,
    older: Option<u64>,
    evidence: Option<&NativeMnaPhysicalRefinementEvidenceV1>,
    opts: ObsOptions,
    resolved: Resolved,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
    fail: &mut ObservationFailureSlot,
) -> SmallRun<()> {
    let ordinal = selection.ordinal;
    {
        let frame = Frame::StateBegin { ordinal };
        begin(
            job,
            *p,
            frame,
            state_work(resolved.diode_devices),
            cancel,
            fail,
        )?;
        let mut line = Line::new();
        state_begin_line(
            &mut line,
            selection,
            receipt,
            older,
            resolved,
            p.repair_expected,
        )
        .map_err(|_| fail.frame(*p, frame, SimpleCause::OutputFormat, job))?;
        emit(job, p, frame, &line, opts, writer, cancel, fail)?;
    }
    if let Some(evidence) = evidence {
        let frame = Frame::PhysicalRefinement { ordinal };
        begin(job, *p, frame, 128, cancel, fail)?;
        let mut line = Line::new();
        evidence_line(&mut line, ordinal, evidence)
            .map_err(|_| fail.frame(*p, frame, SimpleCause::OutputFormat, job))?;
        emit(job, p, frame, &line, opts, writer, cancel, fail)?;
    }
    while p.observations_emitted < resolved.count {
        let start = resolved.start + p.observations_emitted;
        let count = (resolved.count - p.observations_emitted).min(32);
        observe_chunk(
            job, p, cursor, ordinal, start, count, resolved, opts, writer, cancel, fail,
        )?;
    }
    let frame = Frame::StateEnd { ordinal };
    if p.active_ordinal != Some(ordinal)
        || !p.state_begin_emitted
        || p.observations_emitted != resolved.count
        || p.repair_expected != p.repair_emitted
    {
        return Err(fail.frame(*p, frame, SimpleCause::Invariant, job));
    }
    begin(job, *p, frame, 128, cancel, fail)?;
    let mut line = Line::new();
    writeln!(
        &mut line,
        "{{\"schema\":3,\"kind\":\"state_end\",\"ordinal\":{ordinal},\"observe_count\":{}}}",
        resolved.count
    )
    .map_err(|_| fail.frame(*p, frame, SimpleCause::OutputFormat, job))?;
    emit(job, p, frame, &line, opts, writer, cancel, fail)
}
impl HostLane for RefinedLane {
    type Options = ObsOptions;
    type Capability = NativeMnaPhysicalRefinementPermitV1;
    const REFINED: bool = true;
    type Progress = P;
    type Slot = ObservationFailureSlot;
    type Resolved = Resolved;
    type Receipt = NativePhysicsRefinedObservationRunReceiptV3;
    fn valid(options: ObsOptions) -> bool {
        observation::valid(options)
    }
    fn limits(options: ObsOptions) -> ResourceLimitsV1 {
        options.limits
    }
    fn input_cap(options: ObsOptions) -> u64 {
        options.input_bytes
    }
    fn context<T: Carrier>(
        options: ObsOptions,
        cancel: &AtomicBool,
    ) -> R<(
        ResourceContextV1,
        NativeMnaDrivenScheduledPermitV1,
        NativeMnaPhysicalRefinementPermitV1,
    )> {
        let (context, permit, repair) =
            group_native::create_native_physics_refined_observation_scheduled_context_v3(
                ResourceRequestV1::ExplicitV1(options.limits),
                options.slots,
                cancel,
                if T::FORMAT == "NVMNATEXT1" {
                    NATIVE_PHYSICS_TEXT_REFINED_OBSERVATION_METADATA_SHELL_BYTES_V3
                } else {
                    NATIVE_PHYSICS_REFINED_OBSERVATION_METADATA_SHELL_BYTES_V3
                },
            )?;
        #[cfg(test)]
        super::TEST_NATIVE_PHYSICS_REFINED_CONTEXT_PROBE.with(|probe| {
            if let Some(probe) = *probe.borrow() {
                probe(&context);
            }
        });
        Ok((context, permit, repair))
    }
    fn resolve(
        options: ObsOptions,
        src: NativeMnaSourceDescriptorV1,
        diode_devices: u64,
        job: &JobBudgetV1,
        p: P,
        fail: &mut ObservationFailureSlot,
    ) -> SmallRun<Resolved> {
        let (start, count) = match options.selection {
            NativePhysicsObservationSelectionV2::Range { start, count } => (start, count),
            NativePhysicsObservationSelectionV2::All => (0, src.unknowns),
        };
        if count == 0
            || start
                .checked_add(count)
                .is_none_or(|end| end > src.unknowns || usize::try_from(end).is_err())
        {
            return Err(fail.record(
                p,
                S::Observe,
                OC::ObserveRange {
                    start,
                    count,
                    unknowns: src.unknowns,
                },
                None,
                Some(job),
            ));
        }
        Ok(Resolved {
            start,
            count,
            nodes: src.nodes,
            diode_devices,
        })
    }
    #[allow(clippy::too_many_arguments)]
    fn emit_header<T: Carrier>(
        job: &JobBudgetV1,
        p: &mut P,
        src: NativeMnaSourceDescriptorV1,
        structure: &NativeMnaStructureReceiptV1,
        plan: NativeMnaDrivenScheduleDescriptorV1,
        opts: ObsOptions,
        resolved: Resolved,
        gm: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        writer: &mut dyn Write,
        cancel: &AtomicBool,
        fail: &mut ObservationFailureSlot,
    ) -> SmallRun<()> {
        let frame = Frame::Header;
        begin(
            job,
            *p,
            frame,
            header_work(resolved.diode_devices),
            cancel,
            fail,
        )?;
        let mut line = Line::new();
        observation_header::<T>(&mut line, src, structure, plan, opts, resolved, gm, policy)
            .map_err(|_| fail.frame(*p, frame, SimpleCause::OutputFormat, job))?;
        emit(job, p, frame, &line, opts, writer, cancel, fail)
    }
    fn accept(p: &mut P, ordinal: u64) {
        p.accepted_prefix = ordinal + 1;
        p.active_ordinal = Some(ordinal);
        p.state_begin_emitted = false;
        p.observations_emitted = 0;
        p.repair_expected = false;
        p.repair_emitted = false;
    }
    #[cfg(test)]
    fn retired(owner: ResourceOwnerIdV1, p: P) {
        checkpoint(
            TestPoint::NativePhysicsRefinedObservationBeforeRetiredDrop { owner, progress: p },
        );
    }
    #[allow(clippy::too_many_arguments)]
    fn emit_state(
        job: &JobBudgetV1,
        p: &mut P,
        cursor: &NativeMnaDrivenScheduledTrajectoryV1<'_, '_, '_>,
        selection: &NativeMnaDrivenScheduleSelectionReceiptV1,
        receipt: &NativeMnaDrivenAcceptanceReceiptV1,
        older: Option<u64>,
        opts: ObsOptions,
        resolved: Resolved,
        writer: &mut dyn Write,
        cancel: &AtomicBool,
        fail: &mut ObservationFailureSlot,
    ) -> SmallRun<()> {
        emit_refined_state(
            job, p, cursor, selection, receipt, older, None, opts, resolved, writer, cancel, fail,
        )
    }

    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn pull_refined<'j>(
        job: &'j JobBudgetV1,
        permit: &mut NativeMnaDrivenScheduledPermitV1,
        capability: &NativeMnaPhysicalRefinementPermitV1,
        cursor: &mut NativeMnaDrivenScheduledTrajectoryV1<'_, '_, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        gm: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        p: &mut P,
        opts: ObsOptions,
        resolved: Resolved,
        writer: &mut dyn Write,
        cancel: &AtomicBool,
        fail: &mut ObservationFailureSlot,
    ) -> SmallRun<PullProgress> {
        let pull = match job
            .pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
                permit, capability, cursor, structure, program, None, gm, policy, cancel,
            ) {
            Ok(value) => value,
            Err(error) => return Err(fail.refined(*p, error, job)),
        };
        match pull {
            NativeMnaDrivenScheduledPhysicalRefinementPullV1::Finished { .. } => {
                Ok(PullProgress::Done)
            }
            NativeMnaDrivenScheduledPhysicalRefinementPullV1::Advanced { selection, advance } => {
                Self::accept(p, selection.ordinal);
                let (acceptance, older, evidence) = match &advance.receipt {
                    NativeMnaDrivenTrajectoryPhysicalRefinementStepReceiptV1::BackwardEuler(r) => {
                        (&r.acceptance, None, r.refinement.as_ref())
                    }
                    NativeMnaDrivenTrajectoryPhysicalRefinementStepReceiptV1::Bdf2(r) => (
                        &r.acceptance.acceptance,
                        Some(r.acceptance.older_lineage_id),
                        r.refinement.as_ref(),
                    ),
                };
                p.repair_expected = evidence.is_some();
                let result = emit_refined_state(
                    job, p, cursor, &selection, acceptance, older, evidence, opts, resolved,
                    writer, cancel, fail,
                );
                #[cfg(test)]
                if let Some(retired) = &advance.retired {
                    Self::retired(retired.values().owner_id(), *p);
                }
                drop(advance);
                result?;
                Ok(PullProgress::More)
            }
        }
    }

    #[inline(never)]
    fn footer(
        job: &JobBudgetV1,
        p: &mut P,
        options: ObsOptions,
        diode_devices: u64,
        writer: &mut dyn Write,
        cancel: &AtomicBool,
        fail: &mut ObservationFailureSlot,
    ) -> SmallRun<NativePhysicsRefinedObservationRunReceiptV3> {
        let frame = Frame::End;
        if p.active_ordinal.is_some()
            || p.accepted_prefix != p.emitted_prefix
            || p.state_begin_emitted
            || p.observations_emitted != 0
            || p.repair_expected
            || p.repair_emitted
        {
            return Err(fail.frame(*p, frame, SimpleCause::Invariant, job));
        }
        begin(job, *p, frame, 128, cancel, fail)?;
        let mut line = Line::new();
        let before = job
            .snapshot()
            .map_err(|e| fail.frame_ledger(*p, frame, e, job))?;
        observation_end_line(&mut line, *p, before, options)
            .map_err(|_| fail.frame(*p, frame, SimpleCause::OutputFormat, job))?;
        authorize(job, p, frame, &line, options, cancel, fail)?;
        let final_job = job
            .snapshot()
            .map_err(|e| fail.frame_ledger(*p, frame, e, job))?;
        write(job, p, frame, &line, writer, cancel, fail)?;
        Ok(NativePhysicsRefinedObservationRunReceiptV3 {
            diode_devices,
            progress: *p,
            job: final_job,
        })
    }
}

const V3_HOST_ARGS: usize = HOST_ARGS - size_of::<NativePhysicsOptionsV1>() - size_of::<Progress>()
    + size_of::<ObsOptions>()
    + size_of::<P>();
const V3_LOWER: usize = HOST_LOWER - HOST_ARGS + V3_HOST_ARGS + size_of::<Resolved>();
const V3_NONLOWER: usize = HOST_NONLOWER - HOST_ARGS + V3_HOST_ARGS + size_of::<Resolved>();
const V3_CAP: usize = size_of::<NativeMnaPhysicalRefinementPermitV1>();
const V3_CAP_REF: usize = size_of::<&NativeMnaPhysicalRefinementPermitV1>();
const V3_SLOT: usize = NATIVE_PHYSICS_REFINED_OBSERVATION_FAILURE_SLOT_BYTES_V3
    + size_of::<&mut ObservationFailureSlot>();
const V3_PHASE_REFS: usize = PHASE_COMMON_REFS
    - size_of::<&mut Progress>()
    - size_of::<NativePhysicsOptionsV1>()
    - size_of::<&mut FailureSlot>()
    + size_of::<&mut P>()
    + size_of::<ObsOptions>()
    + size_of::<&mut ObservationFailureSlot>()
    + size_of::<Resolved>();
const V3_INITIAL_REFS: usize =
    V3_PHASE_REFS + size_of::<&NativeMnaDrivenScheduleV1>() + size_of::<&PinnedF64V1>();
const V3_PULL_REFS: usize = V3_PHASE_REFS + size_of::<&mut NativeMnaDrivenScheduledTrajectoryV1>();
const V3_RECORD_ARGS: usize = size_of::<&mut ObservationFailureSlot>()
    + size_of::<P>()
    + size_of::<S>()
    + size_of::<Option<Frame>>()
    + size_of::<Option<&JobBudgetV1>>();
const V3_MAPPER_ARGS: usize = size_of::<&mut ObservationFailureSlot>()
    + size_of::<P>()
    + size_of::<S>()
    + size_of::<&JobBudgetV1>()
    + size_of::<Frame>();
const V3_FORWARDER_ARGS: usize = host_max([
    size_of::<&mut ObservationFailureSlot>() + size_of::<S>() + size_of::<&JobBudgetV1>(),
    size_of::<&mut ObservationFailureSlot>()
        + size_of::<P>()
        + size_of::<Frame>()
        + size_of::<&JobBudgetV1>(),
]);
const V3_COLD: usize = V3_RECORD_ARGS
    + V3_MAPPER_ARGS
    + V3_FORWARDER_ARGS
    + host_max([
        size_of::<OC>(),
        COLD_FORWARDED_PAYLOAD,
        size_of::<NativeMnaDrivenScheduledPhysicalRefinementErrorV1>(),
    ])
    + size_of::<NativePhysicsRefinedObservationRunErrorV3>()
    + size_of::<Option<ResourceJobSnapshotV1>>()
    + size_of::<Stop>();
const V3_BEGIN_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<P>()
    + size_of::<Frame>()
    + size_of::<u128>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut ObservationFailureSlot>();
const V3_BEGIN: usize =
    V3_BEGIN_ARGS + size_of::<SmallRun<()>>() + host_max([size_of::<Result<(), E>>(), V3_COLD]);
const V3_AUTH_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut P>()
    + size_of::<Frame>()
    + size_of::<&Line>()
    + size_of::<ObsOptions>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut ObservationFailureSlot>();
const V3_AUTH: usize = V3_AUTH_ARGS
    + 2 * size_of::<u64>()
    + size_of::<SmallRun<()>>()
    + host_max([size_of::<Result<(), E>>(), V3_COLD]);
const V3_WRITE_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut P>()
    + size_of::<Frame>()
    + size_of::<&Line>()
    + size_of::<&mut dyn Write>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut ObservationFailureSlot>();
const V3_WRITE: usize = V3_WRITE_ARGS
    + size_of::<&[u8]>()
    + size_of::<SmallRun<()>>()
    + host_max([size_of::<std::io::Result<()>>(), V3_COLD]);
const V3_EMIT_ARGS: usize = V3_AUTH_ARGS + size_of::<&mut dyn Write>();
const V3_EMIT: usize = V3_EMIT_ARGS + size_of::<SmallRun<()>>() + host_max([V3_AUTH, V3_WRITE]);
const V3_STATE_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut P>()
    + size_of::<&NativeMnaDrivenScheduledTrajectoryV1>()
    + size_of::<&NativeMnaDrivenScheduleSelectionReceiptV1>()
    + size_of::<&NativeMnaDrivenAcceptanceReceiptV1>()
    + size_of::<Option<u64>>()
    + size_of::<ObsOptions>()
    + size_of::<Resolved>()
    + size_of::<&mut dyn Write>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut ObservationFailureSlot>();
const V3_REPAIR_FORMAT: usize = size_of::<&mut Line>()
    + size_of::<u64>()
    + size_of::<&NativeMnaPhysicalRefinementEvidenceV1>()
    + size_of::<&WorkPrepayReceiptV1>()
    + size_of::<&NativeMnaNonlinearDecisionReceiptV1>()
    + size_of::<&NativeMnaEvaluationDescriptorV1>()
    + 2 * size_of::<ResourceOwnerIdV1>()
    + size_of::<&NativeMnaStorageLawViolationV1>()
    + size_of::<&NativeMnaPhysicalRefinementAuditPrefixV1>()
    + size_of::<&NativeMnaMeritBoundsV1>()
    + host_max([
        FORMAT_CALL,
        OPTIONAL_ROLE,
        size_of::<&mut Line>() + size_of::<&WorkPrepayReceiptV1>() + FORMAT_CALL,
        size_of::<&mut Line>() + size_of::<&NativeMnaNonlinearCountsV1>() + FORMAT_CALL,
        2 * size_of::<bool>() + size_of::<Result<bool, fmt::Error>>() + FORMAT_CALL,
    ]);
const V3_STATE_LINE: usize = STATE_LINE_ARGS - size_of::<f64>() - size_of::<u64>()
    + size_of::<Resolved>()
    + size_of::<bool>()
    + host_max([
        STATE_LINE_LOCALS + host_max([FORMAT_CALL + size_of::<f64>(), OPTIONAL_ROLE, FORMAT_CALL]),
        size_of::<&NativeMnaPhysicalReceiptV1>() + host_max([ENERGY_ROLE, DIODE_FORMAT_ROLE]),
    ]);
const V3_CHUNK_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut P>()
    + size_of::<&NativeMnaDrivenScheduledTrajectoryV1>()
    + 3 * size_of::<u64>()
    + size_of::<Resolved>()
    + size_of::<ObsOptions>()
    + size_of::<&mut dyn Write>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut ObservationFailureSlot>();
// Before the actual subrange is obtained, the invariant closure holds
// shared captures of progress/frame/job and forwards the actual slot on
// failure. The checked range result is not a second retained values slice.
const V3_RANGE_CLOSURE: usize = size_of::<&P>() + size_of::<&Frame>() + size_of::<&&JobBudgetV1>();
const V3_PRE_RANGE: usize = V3_RANGE_CLOSURE
    + size_of::<u64>()
    + 2 * size_of::<usize>()
    + host_max([
        size_of::<Option<u64>>(),
        size_of::<Result<usize, std::num::TryFromIntError>>(),
        size_of::<Option<&[f64]>>(),
    ])
    + host_max([0, size_of::<&mut ObservationFailureSlot>() + V3_COLD]);
const V3_CHUNK_FORMAT: usize = size_of::<&[f64]>()
    + 2 * size_of::<usize>()
    + 3 * size_of::<u64>()
    + size_of::<f64>()
    + size_of::<&str>()
    + FORMAT_CALL;
const V3_CHUNK_ROLE: usize = V3_CHUNK_ARGS
    + size_of::<Frame>()
    + size_of::<SmallRun<()>>()
    + host_max([
        V3_BEGIN,
        size_of::<Line>() + host_max([V3_PRE_RANGE, V3_CHUNK_FORMAT + V3_COLD, V3_EMIT]),
    ]);
const V3_STATE_ROLE: usize = size_of::<ContextInner>()
    + V3_STATE_ARGS
    + size_of::<Option<&NativeMnaPhysicalRefinementEvidenceV1>>()
    + size_of::<u64>()
    + size_of::<SmallRun<()>>()
    + host_max([
        size_of::<Frame>()
            + host_max([
                V3_BEGIN,
                size_of::<Line>() + host_max([V3_STATE_LINE, V3_COLD, V3_EMIT]),
            ]),
        size_of::<Frame>()
            + size_of::<&NativeMnaPhysicalRefinementEvidenceV1>()
            + host_max([
                V3_BEGIN,
                size_of::<Line>() + host_max([V3_REPAIR_FORMAT, V3_COLD, V3_EMIT]),
            ]),
        2 * size_of::<u64>() + V3_CHUNK_ROLE,
        size_of::<Frame>()
            + host_max([
                V3_BEGIN,
                size_of::<Line>() + host_max([FORMAT_CALL, V3_COLD, V3_EMIT]),
            ]),
    ]);
const V3_HEADER_ARGS: usize = V1_HEADER_ADAPTER_ARGS
    - size_of::<NativePhysicsOptionsV1>()
    - size_of::<&mut Progress>()
    - size_of::<&mut FailureSlot>()
    + size_of::<ObsOptions>()
    + size_of::<Resolved>()
    + size_of::<&mut P>()
    + size_of::<&mut ObservationFailureSlot>();
// Selection label and actual direction-policy label are formatted in
// separate calls: the same one &str role bounds either return.
const V3_HEADER_FORMAT: usize =
    HEADER_LINE_ARGS - size_of::<NativePhysicsOptionsV1>() - size_of::<&str>() - size_of::<u64>()
        + size_of::<ObsOptions>()
        + size_of::<Resolved>()
        + host_max([size_of::<&str>() + FORMAT_CALL, PAIR_ROLE]);
const V3_RESOLVE_ARGS: usize = size_of::<u64>()
    + size_of::<ObsOptions>()
    + size_of::<NativeMnaSourceDescriptorV1>()
    + size_of::<&JobBudgetV1>()
    + size_of::<P>()
    + size_of::<&mut ObservationFailureSlot>();
const V3_HEADER: usize = V3_LOWER
    + V3_CAP
    + V3_SLOT
    + RETAINED_PLAN
    + host_max([
        V3_HEADER_ARGS
            + size_of::<ContextInner>()
            + size_of::<Frame>()
            + host_max([
                V3_BEGIN,
                size_of::<Line>() + host_max([V3_HEADER_FORMAT, V3_COLD, V3_EMIT]),
            ]),
        V3_RESOLVE_ARGS + 2 * size_of::<u64>() + size_of::<SmallRun<Resolved>>() + V3_COLD,
    ]);
const V3_FOOTER_ARGS: usize = size_of::<u64>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&mut P>()
    + size_of::<ObsOptions>()
    + size_of::<&mut dyn Write>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut ObservationFailureSlot>();
const V3_END_FORMAT: usize = size_of::<&mut Line>()
    + size_of::<P>()
    + size_of::<ResourceJobSnapshotV1>()
    + size_of::<ObsOptions>()
    + FORMAT_CALL;
const V3_FOOTER: usize = V3_NONLOWER
    + V3_CAP
    + V3_SLOT
    + host_max([
        V3_FOOTER_ARGS
            + size_of::<Frame>()
            + size_of::<ContextInner>()
            + size_of::<SmallRun<NativePhysicsRefinedObservationRunReceiptV3>>()
            + host_max([
                V3_BEGIN,
                size_of::<Line>()
                    + host_max([
                        size_of::<Result<ResourceJobSnapshotV1, E>>() + V3_COLD,
                        size_of::<ResourceJobSnapshotV1>() + V3_END_FORMAT,
                        V3_AUTH,
                        size_of::<ResourceJobSnapshotV1>() + V3_WRITE,
                        size_of::<NativePhysicsRefinedObservationRunReceiptV3>(),
                    ]),
            ]),
        size_of::<ObsRun>(),
    ]);
// Context creation takes place before the context/job/permit/capability
// objects are retained in run_inner. The HostLane call and two genuine
// creator calls forward their own request/slot/cancel/shell arguments.
// Base context creation prices the one ContextInner; pair/triple Result
// envelopes are moved, not independent live contexts.
const V3_CONTEXT_ARGS: usize = size_of::<ObsOptions>() + size_of::<&AtomicBool>();
const V3_CREATE_ARGS: usize = size_of::<ResourceRequestV1>()
    + size_of::<LedgerSlotsV1>()
    + size_of::<&AtomicBool>()
    + size_of::<u64>();
const V3_CONTEXT_RETURN: usize = host_max([
    size_of::<R<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1)>>(),
    size_of::<
        R<(
            ResourceContextV1,
            NativeMnaDrivenScheduledPermitV1,
            NativeMnaPhysicalRefinementPermitV1,
        )>,
    >(),
]);
const V3_CREATE_PHASE: usize =
    V3_HOST_ARGS - size_of::<ResourceContextV1>() - size_of::<JobBudgetV1>()
        + V3_SLOT
        + host_max([
            V3_CONTEXT_ARGS
                + host_max([
                    2 * V3_CREATE_ARGS + SHELL_BYTES as usize,
                    V3_CREATE_ARGS + V3_CONTEXT_RETURN,
                    V3_CONTEXT_RETURN,
                ]),
            size_of::<E>() + V3_COLD,
        ]);
// After actual creation, the one context/job, ordinary permit, and
// capability are live. File metadata and read/header decoder work are
// sequential roles, not a second context construction.
const V3_ENTRY_LIVE: usize = V3_HOST_ARGS
    + V3_CAP
    + V3_SLOT
    + size_of::<ContextInner>()
    + size_of::<NativeMnaDrivenScheduledPermitV1>();
const V3_FILE_PHASE: usize = V3_ENTRY_LIVE
    + size_of::<std::fs::Metadata>()
    + size_of::<File>()
    + host_max([
        size_of::<std::io::Result<std::fs::Metadata>>(),
        size_of::<std::io::Result<File>>(),
        size_of::<u64>(),
        V3_COLD,
    ]);
const V3_INGRESS: usize = V3_LOWER + V3_CAP - size_of::<Resolved>() + V3_SLOT + RETAINED_PLAN;
const V3_STRUCTURE: usize = V3_LOWER + V3_CAP - size_of::<Resolved>()
    + V3_SLOT
    + size_of::<NativeMnaDrivenScheduledPermitV1>()
    + host_max([
        host_max(MNA_STRUCTURE_METADATA_ROLES_V1),
        SOURCE_RETURN + V3_COLD,
    ]);
const V3_DRIVE: usize = V3_LOWER + V3_CAP - size_of::<Resolved>()
    + V3_SLOT
    + host_max([
        host_max(NATIVE_MNA_DRIVE_METADATA_ROLES_V1)
            + size_of::<NativeMnaDrivenScheduledPermitV1>(),
        NATIVE_MNA_DRIVEN_SCHEDULED_PHYSICAL_REFINEMENT_METADATA_ROLES_V1[1],
        size_of::<NativeMnaDrivenScheduledPermitV1>() + DRIVE_RETURN + V3_COLD,
    ]);
const V3_INITIAL: usize = V3_LOWER
    + V3_SLOT
    + V3_INITIAL_REFS
    + size_of::<SmallRun<NativeMnaDrivenScheduledTrajectoryV1>>()
    + host_max([
        NATIVE_MNA_DRIVEN_SCHEDULED_PHYSICAL_REFINEMENT_METADATA_ROLES_V1[4],
        V3_CAP + RETAINED_PLAN + INITIAL_RETURN + V3_COLD,
        V3_CAP
            + RETAINED_PLAN
            + size_of::<NativeMnaDrivenScheduledTrajectoryV1>()
            + size_of::<NativeMnaDrivenScheduledInitialReceiptV1>()
            + V3_STATE_ARGS
            + V3_STATE_ROLE,
    ]);
const V3_PULL: usize = V3_LOWER
    + V3_SLOT
    + V3_PULL_REFS
    + V3_CAP_REF
    + size_of::<SmallRun<PullProgress>>()
    + host_max([
        host_max([
            NATIVE_MNA_DRIVEN_SCHEDULED_PHYSICAL_REFINEMENT_METADATA_ROLES_V1[2],
            NATIVE_MNA_DRIVEN_SCHEDULED_PHYSICAL_REFINEMENT_METADATA_ROLES_V1[3],
            NATIVE_MNA_DRIVEN_SCHEDULED_PHYSICAL_REFINEMENT_METADATA_ROLES_V1[5],
            NATIVE_MNA_DRIVEN_SCHEDULED_PHYSICAL_REFINEMENT_METADATA_ROLES_V1[6],
        ]),
        V3_CAP
            + RETAINED_PLAN
            + size_of::<NativeMnaDrivenScheduledTrajectoryV1>()
            + size_of::<
                Result<
                    NativeMnaDrivenScheduledPhysicalRefinementPullV1,
                    NativeMnaDrivenScheduledPhysicalRefinementErrorV1,
                >,
            >()
            + V3_COLD,
        V3_CAP
            + RETAINED_PLAN
            + size_of::<NativeMnaDrivenScheduledTrajectoryV1>()
            + size_of::<NativeMnaDrivenScheduledPhysicalRefinementPullV1>()
            + size_of::<(
                &NativeMnaDrivenAcceptanceReceiptV1,
                Option<u64>,
                Option<&NativeMnaPhysicalRefinementEvidenceV1>,
            )>()
            + V3_STATE_ROLE,
    ]);
pub const NATIVE_PHYSICS_REFINED_OBSERVATION_METADATA_ROLES_V3: [usize; 8] = [
    host_max([
        V3_CREATE_PHASE,
        V3_FILE_PHASE,
        V3_ENTRY_LIVE
            + CARRIER_BINARY
            + host_max([
                size_of::<[u8; 64]>() + size_of::<[u64; 8]>() + size_of::<IngressRun<DeckHeader>>(),
                V3_COLD,
            ]),
    ]),
    V3_INGRESS
        + CARRIER_BINARY
        + host_max([
            super::super::f64_file::FILE_SECTION_METADATA_ROLE - size_of::<File>(),
            INGRESS_RETURN + V3_COLD,
        ]),
    V3_STRUCTURE + CARRIER_BINARY,
    V3_DRIVE + CARRIER_BINARY,
    V3_INITIAL,
    V3_PULL,
    V3_HEADER,
    V3_FOOTER,
];
pub const NATIVE_PHYSICS_TEXT_REFINED_OBSERVATION_METADATA_ROLES_V3: [usize; 8] = [
    host_max([
        V3_CREATE_PHASE,
        V3_FILE_PHASE,
        V3_ENTRY_LIVE + CARRIER_TEXT + host_max([text::TEXT_HEADER_ROLE - CARRIER_TEXT, V3_COLD]),
    ]),
    V3_INGRESS
        + CARRIER_TEXT
        + host_max([
            text::TEXT_INGRESS_ROLE - CARRIER_TEXT,
            INGRESS_RETURN + V3_COLD,
        ]),
    V3_STRUCTURE + CARRIER_TEXT,
    V3_DRIVE + CARRIER_TEXT,
    V3_INITIAL,
    V3_PULL,
    V3_HEADER,
    V3_FOOTER,
];
pub const NATIVE_PHYSICS_REFINED_OBSERVATION_METADATA_SHELL_BYTES_V3: u64 = {
    let m = host_max([
        SHELL_BYTES as usize,
        host_max(NATIVE_PHYSICS_REFINED_OBSERVATION_METADATA_ROLES_V3),
    ]);
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
pub const NATIVE_PHYSICS_TEXT_REFINED_OBSERVATION_METADATA_SHELL_BYTES_V3: u64 = {
    let m = host_max([
        SHELL_BYTES as usize,
        host_max(NATIVE_PHYSICS_TEXT_REFINED_OBSERVATION_METADATA_ROLES_V3),
    ]);
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
