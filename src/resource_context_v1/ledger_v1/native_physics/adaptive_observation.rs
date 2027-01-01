//! Direct bounded schema-4 adaptive writer over the authentic native
//! controller. No synthetic schedule, second solver or input parser.
#![allow(clippy::result_large_err)]
use super::observation::Resolved;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsAdaptiveObservationOptionsV1 {
    pub selection: NativePhysicsObservationSelectionV2,
    pub response_bytes: u64,
}
#[derive(Debug)]
pub struct NativePhysicsAdaptiveObservationPermitV1 {
    controller: NativeMnaAdaptiveBeControllerPermitV1,
}
impl NativePhysicsAdaptiveObservationPermitV1 {
    pub fn controller_mut(&mut self) -> &mut NativeMnaAdaptiveBeControllerPermitV1 {
        &mut self.controller
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsAdaptiveObservationStageV1 {
    Options,
    Initial,
    Start,
    Advance,
    Output,
}
use NativePhysicsAdaptiveObservationStageV1 as Stage;
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativePhysicsAdaptiveObservationCauseV1 {
    ObserveRange {
        start: u64,
        count: u64,
        unknowns: u64,
    },
    Ledger {
        error: ResourceLedgerErrorV1,
    },
    Initial {
        error: NativeMnaDrivenAcceptanceErrorV1,
    },
    Controller {
        error: NativeMnaAdaptiveBeControllerErrorV1,
    },
    ResponseLimit {
        need: u64,
        cap: u64,
    },
    OutputIo,
    OutputFormat,
    Invariant,
}
use NativePhysicsAdaptiveObservationCauseV1 as ACause;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsAdaptiveObservationFrameV1 {
    Header,
    RoundBegin {
        round: u64,
    },
    TrialStep {
        round: u64,
        step: u64,
    },
    RoundEnd {
        round: u64,
    },
    StateBegin {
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
use NativePhysicsAdaptiveObservationFrameV1 as Frame;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativePhysicsAdaptiveObservationProgressV1 {
    pub accepted_prefix: u64,
    pub emitted_prefix: u64,
    pub emitted_macros: u64,
    pub completed_rounds: u64,
    pub emitted_rounds: u64,
    /// Authorized payload, even if a subsequent sink operation fails.
    pub response_bytes: u64,
    /// Only complete frames for which write_all and flush both succeeded.
    pub flushed_bytes: u64,
    pub controller_counters: NativeMnaAdaptiveBeControllerCountersV1,
    pub status: NativeMnaAdaptiveBeControllerStatusV1,
    pub header_emitted: bool,
    pub footer_emitted: bool,
    pub active_round: Option<u64>,
    pub round_begin_emitted: bool,
    pub trial_steps_emitted: u64,
    pub active_ordinal: Option<u64>,
    pub state_begin_emitted: bool,
    pub observations_emitted: u64,
}
use NativePhysicsAdaptiveObservationProgressV1 as AP;
type RoundReceipt = NativeMnaAdaptiveBeControllerAdvanceReceiptV1;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePhysicsAdaptiveObservationRunReceiptV1 {
    pub diode_devices: u64,
    pub progress: AP,
    pub last_round: Option<RoundReceipt>,
    /// Genuine snapshot while the last accepted pair is still retained.
    pub job: ResourceJobSnapshotV1,
}
#[derive(Debug, PartialEq)]
pub struct NativePhysicsAdaptiveObservationRunErrorV1 {
    pub stage: Stage,
    pub cause: ACause,
    pub frame: Option<Frame>,
    pub progress: AP,
    pub last_round: Option<RoundReceipt>,
    pub job: Option<ResourceJobSnapshotV1>,
}
type AError = NativePhysicsAdaptiveObservationRunErrorV1;
type ARun = Result<NativePhysicsAdaptiveObservationRunReceiptV1, AError>;
type AOptions = NativePhysicsAdaptiveObservationOptionsV1;
type Policy = NativeMnaAdaptiveBeControllerPolicyV1;
type Cursor<'j> = NativeMnaAdaptiveBeControllerV1<'j>;
type Token<'j> = NativeMnaDrivenAcceptedStateV1<'j>;
type ControllerStatus = NativeMnaAdaptiveBeControllerStatusV1;
type ControllerOutcome = NativeMnaAdaptiveBeControllerOutcomeV1;
type ControllerCode = NativeMnaAdaptiveBeControllerCodeV1;

// Output and invariant errors never need the much larger nested lower
// diagnostic representation on their ordinary hot stack frames.
#[derive(Clone, Copy)]
enum ASimple {
    Ledger { error: ResourceLedgerErrorV1 },
    ResponseLimit { need: u64, cap: u64 },
    OutputIo,
    OutputFormat,
    Invariant,
}
#[derive(Clone, Copy)]
pub(super) enum AdaptiveInputFormat {
    AuthenticatedNative,
    Binary,
    Text,
}
impl AdaptiveInputFormat {
    fn label(self) -> &'static str {
        match self {
            Self::AuthenticatedNative => "authenticated-native",
            Self::Binary => "NVMNA002",
            Self::Text => "NVMNATEXT2",
        }
    }
}
struct Host<'j, 'w> {
    format: AdaptiveInputFormat,
    job: &'j JobBudgetV1,
    options: AOptions,
    resolved: Resolved,
    writer: &'w mut dyn Write,
    cancel: &'w AtomicBool,
    progress: AP,
    last_round: Option<RoundReceipt>,
    failure: Option<AError>,
}
impl Host<'_, '_> {
    #[cold]
    #[inline(never)]
    fn fail(&mut self, stage: Stage, cause: ACause, frame: Option<Frame>) -> Stop {
        assert!(
            self.failure.is_none(),
            "adaptive host first failure already recorded"
        );
        self.failure = Some(AError {
            stage,
            cause,
            frame,
            progress: self.progress,
            last_round: self.last_round.take(),
            job: self.job.snapshot().ok(),
        });
        Stop
    }
    #[cold]
    #[inline(never)]
    fn simple(&mut self, stage: Stage, cause: ASimple, frame: Option<Frame>) -> Stop {
        let actual = match cause {
            ASimple::Ledger { error } => ACause::Ledger { error },
            ASimple::ResponseLimit { need, cap } => ACause::ResponseLimit { need, cap },
            ASimple::OutputIo => ACause::OutputIo,
            ASimple::OutputFormat => ACause::OutputFormat,
            ASimple::Invariant => ACause::Invariant,
        };
        self.fail(stage, actual, frame)
    }
    #[cold]
    #[inline(never)]
    fn initial_error(&mut self, error: NativeMnaDrivenAcceptanceErrorV1) -> Stop {
        self.fail(Stage::Initial, ACause::Initial { error }, None)
    }
    #[cold]
    #[inline(never)]
    fn controller_error(
        &mut self,
        stage: Stage,
        error: NativeMnaAdaptiveBeControllerErrorV1,
    ) -> Stop {
        self.fail(stage, ACause::Controller { error }, None)
    }
    #[cold]
    #[inline(never)]
    fn frame_fail(&mut self, frame: Frame, cause: ASimple) -> Stop {
        self.simple(Stage::Output, cause, Some(frame))
    }
    fn frame_ledger(&mut self, frame: Frame, error: E) -> Stop {
        self.frame_fail(frame, ASimple::Ledger { error })
    }
    fn begin(&mut self, frame: Frame, work: u128) -> SmallRun<()> {
        #[cfg(test)]
        checkpoint(
            TestPoint::NativePhysicsAdaptiveObservationBeforeOutputWork {
                frame,
                work,
                progress: self.progress,
            },
        );
        check_cancel(self.cancel).map_err(|e| self.frame_ledger(frame, e))?;
        self.job
            .debit_work(work, self.cancel)
            .map_err(|e| self.frame_ledger(frame, e))?;
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsAdaptiveObservationAfterOutputWork {
            frame,
            work,
            progress: self.progress,
        });
        check_cancel(self.cancel).map_err(|e| self.frame_ledger(frame, e))
    }
    fn line(
        &mut self,
        frame: Frame,
        work: u128,
        encode: impl FnOnce(&mut Line) -> fmt::Result,
    ) -> SmallRun<()> {
        self.begin(frame, work)?;
        let mut line = Line::new();
        encode(&mut line).map_err(|_| self.frame_fail(frame, ASimple::OutputFormat))?;
        self.emit(frame, &line)
    }
    fn emit(&mut self, frame: Frame, line: &Line) -> SmallRun<()> {
        let bytes = line.len as u64;
        let mut committed = self.progress;
        // Validate all future progress before any sink action. Actual
        // publication of these fields occurs only after complete flush.
        frame_progress(
            &mut committed,
            frame,
            self.resolved,
            self.last_round.as_ref(),
            bytes,
        )
        .ok_or_else(|| self.frame_fail(frame, ASimple::Invariant))?;
        let next = committed.response_bytes;
        if next > self.options.response_bytes {
            return Err(self.frame_fail(
                frame,
                ASimple::ResponseLimit {
                    need: next,
                    cap: self.options.response_bytes,
                },
            ));
        }
        self.job
            .debit_payload(bytes, self.cancel)
            .map_err(|e| self.frame_ledger(frame, e))?;
        self.progress.response_bytes = next;
        #[cfg(test)]
        checkpoint(
            TestPoint::NativePhysicsAdaptiveObservationBeforeOutputWrite {
                frame,
                bytes,
                progress: self.progress,
            },
        );
        check_cancel(self.cancel).map_err(|e| self.frame_ledger(frame, e))?;
        self.writer
            .write_all(line.bytes())
            .and_then(|()| self.writer.flush())
            .map_err(|_| self.frame_fail(frame, ASimple::OutputIo))?;
        self.progress = committed;
        #[cfg(test)]
        checkpoint(
            TestPoint::NativePhysicsAdaptiveObservationAfterOutputWrite {
                frame,
                bytes,
                progress: self.progress,
            },
        );
        check_cancel(self.cancel).map_err(|e| self.frame_ledger(frame, e))
    }
}
fn frame_progress(
    p: &mut AP,
    frame: Frame,
    resolved: Resolved,
    last_round: Option<&RoundReceipt>,
    bytes: u64,
) -> Option<()> {
    p.response_bytes = p.response_bytes.checked_add(bytes)?;
    p.flushed_bytes = p.flushed_bytes.checked_add(bytes)?;
    match frame {
        Frame::Header if !p.header_emitted => p.header_emitted = true,
        Frame::RoundBegin { round }
            if p.active_round == Some(round)
                && !p.round_begin_emitted
                && round == p.emitted_rounds =>
        {
            p.round_begin_emitted = true
        }
        Frame::TrialStep { round, step }
            if p.active_round == Some(round)
                && p.round_begin_emitted
                && p.trial_steps_emitted == step =>
        {
            p.trial_steps_emitted = p.trial_steps_emitted.checked_add(1)?;
        }
        Frame::RoundEnd { round }
            if p.active_round == Some(round)
                && p.round_begin_emitted
                && round == p.emitted_rounds =>
        {
            let expected = last_round?
                .trial
                .as_ref()
                .map_or(0, |trial| trial.steps.iter().flatten().count() as u64);
            if expected != p.trial_steps_emitted {
                return None;
            }
            p.emitted_rounds = p.emitted_rounds.checked_add(1)?;
            p.active_round = None;
            p.round_begin_emitted = false;
            p.trial_steps_emitted = 0;
        }
        Frame::StateBegin { ordinal }
            if p.active_ordinal == Some(ordinal)
                && ordinal == p.emitted_prefix
                && !p.state_begin_emitted =>
        {
            p.state_begin_emitted = true
        }
        Frame::Observations {
            ordinal,
            start,
            count,
        } if p.active_ordinal == Some(ordinal) && p.state_begin_emitted => {
            if count == 0
                || count > 32
                || resolved.start.checked_add(p.observations_emitted)? != start
            {
                return None;
            }
            p.observations_emitted = p.observations_emitted.checked_add(count)?;
            if p.observations_emitted > resolved.count {
                return None;
            }
        }
        Frame::StateEnd { ordinal }
            if p.active_ordinal == Some(ordinal)
                && p.state_begin_emitted
                && p.observations_emitted == resolved.count
                && ordinal == p.emitted_prefix =>
        {
            p.emitted_prefix = p.emitted_prefix.checked_add(1)?;
            if p.emitted_prefix > p.accepted_prefix {
                return None;
            }
            if ordinal != 0 && ordinal.is_multiple_of(2) {
                p.emitted_macros = p.emitted_macros.checked_add(1)?;
            }
            p.active_ordinal = None;
            p.state_begin_emitted = false;
            p.observations_emitted = 0;
        }
        Frame::End
            if p.active_ordinal.is_none()
                && p.active_round.is_none()
                && p.emitted_prefix == p.accepted_prefix
                && p.completed_rounds == p.emitted_rounds
                && !p.footer_emitted =>
        {
            p.footer_emitted = true
        }
        _ => return None,
    }
    Some(())
}

#[derive(Clone, Copy)]
pub(super) struct StateMeta {
    pub(super) state: NativeMnaAcceptedStateDescriptorV1,
    pub(super) sample: NativeMnaAdaptiveBeSampleKindV1,
    pub(super) lower_knot_index: u64,
    pub(super) upper_knot_index: u64,
    pub(super) disposition: NativeMnaInitialAcceptanceDispositionV1,
    pub(super) nonlinear: NativeMnaNonlinearCountsV1,
    pub(super) physical_authorized: u128,
    pub(super) physical: NativeMnaPhysicalReceiptV1,
}
fn initial_meta(token: &Token<'_>, r: &NativeMnaDrivenAcceptanceReceiptV1) -> Option<StateMeta> {
    instant_meta(token.descriptor(), r, NativeMnaEvaluationMethodV1::Initial)
}
pub(super) fn instant_meta(
    d: NativeMnaDrivenAcceptedStateDescriptorV1,
    r: &NativeMnaDrivenAcceptanceReceiptV1,
    method: NativeMnaEvaluationMethodV1,
) -> Option<StateMeta> {
    let a = &r.acceptance;
    if d.state != a.state
        || d.program != r.program
        || d.state.method != method
        || (method == NativeMnaEvaluationMethodV1::Initial && d.state.step_index != 0)
        || d.state.h_bits.is_some()
        || (d.state.predecessor_lineage_id.is_some()
            != (method == NativeMnaEvaluationMethodV1::Event))
        || a.physical.physical.energy.is_some()
    {
        return None;
    }
    Some(acceptance_meta(d, r))
}
// All formatting metadata comes from the real accepted receipt; the old
// instant and new timed elapsed paths share this extraction.
fn acceptance_meta(
    d: NativeMnaDrivenAcceptedStateDescriptorV1,
    r: &NativeMnaDrivenAcceptanceReceiptV1,
) -> StateMeta {
    let a = &r.acceptance;
    let (sample, lower_knot_index, upper_knot_index) = match &r.sample {
        NativeMnaDrivePwlReceiptV1::Exact(s) => (
            NativeMnaAdaptiveBeSampleKindV1::Exact,
            s.descriptor.knot_index,
            s.descriptor.knot_index,
        ),
        NativeMnaDrivePwlReceiptV1::Interpolated(s) => (
            NativeMnaAdaptiveBeSampleKindV1::Interpolated,
            s.descriptor.lower_knot_index,
            s.descriptor.upper_knot_index,
        ),
    };
    StateMeta {
        state: d.state,
        sample,
        lower_knot_index,
        upper_knot_index,
        disposition: a.disposition,
        nonlinear: a.nonlinear.counts,
        physical_authorized: a.physical.work.authorized,
        physical: a.physical.physical,
    }
}
pub(super) fn timed_acceptance_meta(
    d: NativeMnaDrivenAcceptedStateDescriptorV1,
    r: &NativeMnaDrivenAcceptanceReceiptV1,
) -> Option<StateMeta> {
    use NativeMnaEvaluationMethodV1 as M;
    let method = d.state.method;
    if d.state != r.acceptance.state || d.program != r.program {
        return None;
    }
    let sample_ok = match &r.sample {
        NativeMnaDrivePwlReceiptV1::Exact(s) => {
            s.descriptor.program == d.program && s.descriptor.target_time_bits == d.state.time_bits
        }
        NativeMnaDrivePwlReceiptV1::Interpolated(s) => {
            s.descriptor.program == d.program
                && s.descriptor.target_time_bits == d.state.time_bits
                && s.descriptor.lower_knot_index.checked_add(1)
                    == Some(s.descriptor.upper_knot_index)
        }
    };
    if !sample_ok {
        return None;
    }
    if matches!(method, M::Initial | M::Event) {
        return instant_meta(d, r, method);
    }
    if !d.state.h_bits.is_some_and(|bits| {
        let h = f64::from_bits(bits);
        h.is_finite() && h > 0.
    }) || d.state.predecessor_lineage_id.is_none()
    {
        return None;
    }
    match (method, r.acceptance.physical.physical.energy) {
        (M::BackwardEuler, Some(NativeRlcIntervalEnergyV1::BackwardEuler(_)))
        | (
            M::Bdf2,
            Some(NativeRlcIntervalEnergyV1::Bdf2(_) | NativeRlcIntervalEnergyV1::VariableBdf2(_)),
        ) => Some(acceptance_meta(d, r)),
        _ => None,
    }
}
fn step_meta(
    token: &Token<'_>,
    summary: &NativeMnaAdaptiveBeStepSummaryV1,
    program: &NativeMnaDriveProgramDescriptorV1,
) -> Option<StateMeta> {
    step_meta_descriptor(token.descriptor(), summary, program)
}
pub(super) fn step_meta_descriptor(
    d: NativeMnaDrivenAcceptedStateDescriptorV1,
    summary: &NativeMnaAdaptiveBeStepSummaryV1,
    program: &NativeMnaDriveProgramDescriptorV1,
) -> Option<StateMeta> {
    let p = &summary.physical;
    let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = p.energy else {
        return None;
    };
    if d.program != *program
        || d.state.method != NativeMnaEvaluationMethodV1::BackwardEuler
        || d.state.lineage_id != summary.lineage_id
        || d.state.predecessor_lineage_id != Some(summary.predecessor_lineage_id)
        || d.state.step_index != summary.step_index
        || d.state.time_bits != summary.time_bits
        || d.state.h_bits != Some(summary.h_bits)
        || d.state.x_owner_id != summary.x_owner_id
        || p.max_kcl_relative.to_bits() != summary.max_kcl_relative.to_bits()
        || p.max_voltage_source_relative.to_bits() != summary.max_voltage_source_relative.to_bits()
        || p.max_storage_relative.to_bits() != summary.max_storage_relative.to_bits()
        || p.power_balance_w.to_bits() != summary.power_balance_w.to_bits()
        || e.energy_balance_j.to_bits() != summary.energy_balance_j.to_bits()
    {
        return None;
    }
    Some(StateMeta {
        state: d.state,
        sample: summary.sample_kind,
        lower_knot_index: summary.lower_knot_index,
        upper_knot_index: summary.upper_knot_index,
        disposition: summary.disposition,
        nonlinear: summary.nonlinear_counts,
        physical_authorized: summary.physical_authorized,
        physical: summary.physical,
    })
}

// The raw schema is deliberately distinct from prescribed-time streams.
const SCOPE: &str = "adaptive-knot-aligned-discrete";
pub(super) fn bits(line: &mut Line, x: u64) -> fmt::Result {
    write!(line, "\"{x:016x}\"")
}
pub(super) fn optional_bits(line: &mut Line, x: Option<u64>) -> fmt::Result {
    match x {
        Some(x) => bits(line, x),
        None => line.write_str("null"),
    }
}
pub(super) fn owner(line: &mut Line, id: ResourceOwnerIdV1) -> fmt::Result {
    write!(line, "[{},{}]", id.slot, id.generation)
}
pub(super) fn owners(line: &mut Line, ids: &[ResourceOwnerIdV1]) -> fmt::Result {
    line.write_str("[")?;
    for (i, &id) in ids.iter().enumerate() {
        if i != 0 {
            line.write_str(",")?;
        }
        owner(line, id)?;
    }
    line.write_str("]")
}
pub(super) fn optional_owner(line: &mut Line, id: Option<ResourceOwnerIdV1>) -> fmt::Result {
    match id {
        Some(id) => owner(line, id),
        None => line.write_str("null"),
    }
}
pub(super) fn work(line: &mut Line, w: &WorkPrepayReceiptV1) -> fmt::Result {
    write!(
        line,
        "{{\"prepaid\":{},\"authorized\":{},\"unused\":{},\"actions\":{},\"refills\":{},\"barriers\":{}}}",
        w.prepaid, w.authorized, w.unused, w.actions, w.refills, w.barriers
    )
}
pub(super) fn optional_work(line: &mut Line, w: Option<&WorkPrepayReceiptV1>) -> fmt::Result {
    match w {
        Some(w) => work(line, w),
        None => line.write_str("null"),
    }
}
fn code_label(c: ControllerCode) -> &'static str {
    match c {
        ControllerCode::InvalidStepBounds => "invalid-step-bounds",
        ControllerCode::InvalidTolerance => "invalid-tolerance",
        ControllerCode::InvalidEnd => "invalid-end",
        ControllerCode::InvalidAttemptLimits => "invalid-attempt-limits",
        ControllerCode::ProgramExterior => "program-exterior",
        ControllerCode::MinStep => "min-step",
        ControllerCode::UnrepresentableGrid => "unrepresentable-grid",
        ControllerCode::AttemptLimit => "attempt-limit",
        ControllerCode::RejectLimit => "reject-limit",
        ControllerCode::LowerFailure => "lower-failure",
        ControllerCode::DecisionFailure => "decision-failure",
        ControllerCode::ControllerFailure => "controller-failure",
        ControllerCode::Invariant => "invariant",
        ControllerCode::InvalidGuardCoordinate => "invalid-guard-coordinate",
        ControllerCode::InvalidGuardUnit => "invalid-guard-unit",
        ControllerCode::InvalidGuardThreshold => "invalid-guard-threshold",
        ControllerCode::GuardCrossing => "guard-crossing",
        ControllerCode::GuardFailure => "guard-failure",
        ControllerCode::InvalidLocalizationWidth => "invalid-localization-width",
        ControllerCode::LocalizationLimit => "localization-limit",
        ControllerCode::LocalizationPlanFailure => "localization-plan-failure",
        ControllerCode::LocalizationDecisionFailure => "localization-decision-failure",
    }
}
fn optional_code(line: &mut Line, c: Option<ControllerCode>) -> fmt::Result {
    match c {
        Some(c) => write!(line, "\"{}\"", code_label(c)),
        None => line.write_str("null"),
    }
}
fn status_fields(line: &mut Line, status: ControllerStatus) -> fmt::Result {
    let (label, code) = match status {
        ControllerStatus::Ready => ("ready", None),
        ControllerStatus::Finished => ("finished", None),
        ControllerStatus::Stopped(c) => ("stopped", Some(c)),
    };
    write!(line, ",\"status\":\"{label}\",\"stop_code\":")?;
    optional_code(line, code)
}
fn counters(line: &mut Line, c: NativeMnaAdaptiveBeControllerCountersV1) -> fmt::Result {
    write!(
        line,
        "{{\"issued\":{},\"completed\":{},\"accepted\":{},\"rejected\":{},\"consecutive_rejections\":{}}}",
        c.issued, c.completed, c.accepted, c.rejected, c.consecutive_rejections
    )
}
pub(super) fn counts(line: &mut Line, n: NativeMnaNonlinearCountsV1) -> fmt::Result {
    write!(
        line,
        "{{\"directions_issued\":{},\"directions_completed\":{},\"trials_issued\":{},\"trials_completed\":{},\"accepted_iterations\":{},\"rejected_trials\":{}}}",
        n.directions_issued,
        n.directions_completed,
        n.trials_issued,
        n.trials_completed,
        n.accepted_iterations,
        n.rejected_trials
    )
}
pub(super) fn sample_label(s: NativeMnaAdaptiveBeSampleKindV1) -> &'static str {
    match s {
        NativeMnaAdaptiveBeSampleKindV1::Exact => "exact",
        NativeMnaAdaptiveBeSampleKindV1::Interpolated => "interpolated",
    }
}
pub(super) fn disposition_label(d: NativeMnaInitialAcceptanceDispositionV1) -> &'static str {
    match d {
        NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate => "repinned-adequate",
        NativeMnaInitialAcceptanceDispositionV1::MovedCorrected => "moved-corrected",
    }
}
fn grid(line: &mut Line, g: Option<NativeMnaAdaptiveBeGridV1>) -> fmt::Result {
    if let Some(g) = g {
        write!(
            line,
            "{{\"previous_time_bits\":\"{:016x}\",\"target_time_bits\":\"{:016x}\",\"midpoint_time_bits\":\"{:016x}\",\"full_h_bits\":\"{:016x}\",\"half_h_bits\":\"{:016x}\"}}",
            g.previous_time_bits,
            g.target_time_bits,
            g.midpoint_time_bits,
            g.full_h_bits,
            g.half_h_bits
        )
    } else {
        line.write_str("null")
    }
}
fn knot_word(line: &mut Line, k: NativeMnaDriveKnotV1) -> fmt::Result {
    write!(
        line,
        "{{\"index\":{},\"time_bits\":\"{:016x}\"}}",
        k.index, k.time_bits
    )
}
fn knot_line(line: &mut Line, k: Option<&NativeMnaDriveNextKnotReceiptV1>) -> fmt::Result {
    let Some(k) = k else {
        return Err(fmt::Error);
    };
    write!(
        line,
        "{{\"query_time_bits\":\"{:016x}\",\"relation\":\"{}\",\"lower\":",
        k.query_time_bits,
        match k.relation {
            NativeMnaDriveNextKnotRelationV1::Exact => "exact",
            NativeMnaDriveNextKnotRelationV1::Interior => "interior",
        }
    )?;
    knot_word(line, k.lower)?;
    line.write_str(",\"next\":")?;
    match k.next {
        Some(n) => knot_word(line, n)?,
        None => line.write_str("null")?,
    }
    write!(
        line,
        ",\"search_visits\":{},\"successor_read\":{},\"time_validation\":",
        k.search_visits, k.successor_read
    )?;
    work(line, &k.time_validation)?;
    line.write_str(",\"lookup_work\":")?;
    work(line, &k.lookup_work)?;
    line.write_str("}")
}
#[allow(clippy::too_many_arguments)]
fn header(
    line: &mut Line,
    structure: &NativeMnaStructureReceiptV1,
    program: &NativeMnaDriveProgramDescriptorV1,
    time_bits: u64,
    policy: Policy,
    opts: AOptions,
    resolved: Resolved,
    format: AdaptiveInputFormat,
) -> fmt::Result {
    let src = &structure.source;
    write!(
        line,
        "{{\"schema\":4,\"kind\":\"header\",\"scope\":\"{SCOPE}\",\"format\":\"{}\",\"nodes\":{},\"devices\":{},\"unknowns\":{},\"observe_start\":{},\"observe_count\":{},\"selection\":\"{}\"",
        format.label(),
        src.nodes,
        src.devices,
        src.unknowns,
        resolved.start,
        resolved.count,
        match opts.selection {
            NativePhysicsObservationSelectionV2::Range { .. } => "range",
            NativePhysicsObservationSelectionV2::All => "all",
        }
    )?;
    header_diode(line, src.devices, resolved.diode_devices)?;
    line.write_str(",\"source_owner_ids\":")?;
    owners(line, &src.source_owner_ids)?;
    line.write_str(",\"structure_owner_ids\":")?;
    owners(line, &structure.owner_ids)?;
    line.write_str(",\"branch_kind_owner_id\":")?;
    optional_owner(line, structure.branch_kind_owner_id)?;
    line.write_str(",\"drive_owner_ids\":")?;
    owners(line, &program.drive_owner_ids)?;
    write!(
        line,
        ",\"initial_time_bits\":\"{time_bits:016x}\",\"end_time_bits\":\"{:016x}\",\"policy\":{{\"minimum_h\":{:.17e},\"initial_h\":{:.17e},\"maximum_h\":{:.17e},\"absolute_v\":{:.17e},\"absolute_a\":{:.17e},\"relative\":{:.17e},\"max_total_attempts\":{},\"max_consecutive_rejections\":{},\"gmres\":{{",
        policy.end_time.to_bits(),
        policy.minimum_h,
        policy.initial_h,
        policy.maximum_h,
        policy.tolerance.absolute_v,
        policy.tolerance.absolute_a,
        policy.tolerance.relative,
        policy.max_total_attempts,
        policy.max_consecutive_rejections
    )?;
    let g = policy.gmres;
    let n = policy.nonlinear;
    writeln!(
        line,
        "\"restart\":{},\"max_iterations\":{},\"relative_tolerance\":{:.17e},\"absolute_tolerance\":{:.17e},\"orthogonality_tolerance\":{:.17e},\"breakdown_tolerance\":{:.17e},\"pivot_tolerance\":{:.17e}}},\"nonlinear\":{{\"direction_profile\":\"{}\",\"tolerance\":{{\"absolute_a\":{:.17e},\"absolute_v\":{:.17e}}},\"scales\":{{\"scale_a\":{:.17e},\"scale_v\":{:.17e}}},\"initial_damping\":{:.17e},\"minimum_damping\":{:.17e},\"max_accepted_iterations\":{},\"max_backtracks_per_direction\":{}}}}},\"lte\":false,\"verified_external\":false}}",
        g.restart,
        g.max_iterations,
        g.relative_tolerance,
        g.absolute_tolerance,
        g.orthogonality_tolerance,
        g.breakdown_tolerance,
        g.pivot_tolerance,
        direction_profile_label(n.direction_profile)?,
        n.tolerance.absolute_a,
        n.tolerance.absolute_v,
        n.scales.scale_a,
        n.scales.scale_v,
        n.initial_damping,
        n.minimum_damping,
        n.max_accepted_iterations,
        n.max_backtracks_per_direction
    )
}
fn round_begin(line: &mut Line, round: u64, r: &RoundReceipt) -> fmt::Result {
    write!(
        line,
        "{{\"schema\":4,\"kind\":\"round_begin\",\"round\":{round},\"knot\":"
    )?;
    knot_line(line, r.knot.as_ref())?;
    line.write_str(",\"cap_time_bits\":")?;
    optional_bits(line, r.cap_time_bits)?;
    line.write_str(",\"nominal_target_bits\":")?;
    optional_bits(line, r.nominal_target_bits)?;
    line.write_str(",\"plan_work\":")?;
    optional_work(line, r.plan.as_ref())?;
    line.write_str(",\"candidates\":[")?;
    for (i, c) in r.candidates.iter().flatten().enumerate() {
        if i != 0 {
            line.write_str(",")?;
        }
        write!(
            line,
            "{{\"target_bits\":\"{:016x}\",\"code\":",
            c.target_bits
        )?;
        optional_code(line, c.code)?;
        line.write_str(",\"grid\":")?;
        grid(line, c.grid)?;
        line.write_str(",\"work\":")?;
        work(line, &c.work)?;
        line.write_str("}")?;
    }
    writeln!(line, "],\"trial_present\":{}}}", r.trial.is_some())
}
fn trial_step(
    line: &mut Line,
    round: u64,
    step: u64,
    s: &NativeMnaAdaptiveBeStepSummaryV1,
    diodes: u64,
) -> fmt::Result {
    let role = match step {
        0 => "coarse",
        1 => "midpoint",
        2 => "fine",
        _ => return Err(fmt::Error),
    };
    write!(
        line,
        "{{\"schema\":4,\"kind\":\"trial_step\",\"round\":{round},\"step\":{step},\"role\":\"{role}\",\"lineage\":{},\"predecessor\":{},\"step_index\":{},\"time_bits\":\"{:016x}\",\"h_bits\":\"{:016x}\",\"x_owner_id\":",
        s.lineage_id, s.predecessor_lineage_id, s.step_index, s.time_bits, s.h_bits
    )?;
    owner(line, s.x_owner_id)?;
    write!(
        line,
        ",\"sample\":\"{}\",\"lower_knot_index\":{},\"upper_knot_index\":{},\"disposition\":\"{}\",\"nonlinear\":",
        sample_label(s.sample_kind),
        s.lower_knot_index,
        s.upper_knot_index,
        disposition_label(s.disposition)
    )?;
    counts(line, s.nonlinear_counts)?;
    write!(
        line,
        ",\"physical_authorized\":{},\"physical\":",
        s.physical_authorized
    )?;
    physical_object(line, &s.physical, diodes, false)?;
    line.write_str("}\n")
}
fn round_end(line: &mut Line, round: u64, r: &RoundReceipt, p: AP) -> fmt::Result {
    let outcome = match r.outcome.ok_or(fmt::Error)? {
        ControllerOutcome::Accepted => "accepted",
        ControllerOutcome::Rejected => "rejected",
        ControllerOutcome::Stopped(_) => "stopped",
        ControllerOutcome::Finished => "finished",
    };
    write!(
        line,
        "{{\"schema\":4,\"kind\":\"round_end\",\"round\":{round},\"outcome\":\"{outcome}\""
    )?;
    status_fields(line, r.status)?;
    line.write_str(",\"counters\":")?;
    counters(line, r.counters)?;
    let t = r.trial.as_ref();
    line.write_str(",\"trial_grid\":")?;
    grid(line, t.and_then(|t| t.grid))?;
    write!(
        line,
        ",\"checked_coordinates\":{},\"worst\":",
        t.map_or(0, |t| t.checked_coordinates)
    )?;
    if let Some(w) = t.and_then(|t| t.worst) {
        write!(
            line,
            "{{\"index\":{},\"unit\":\"{}\",\"coarse_bits\":\"{:016x}\",\"fine_bits\":\"{:016x}\",\"difference_upper_bits\":\"{:016x}\",\"threshold_lower_bits\":\"{:016x}\"}}",
            w.index,
            match w.unit {
                NativeMnaAdaptiveBeUnitV1::Voltage => "V",
                NativeMnaAdaptiveBeUnitV1::Ampere => "A",
            },
            w.coarse_bits,
            w.fine_bits,
            w.difference_upper_bits,
            w.threshold_lower_bits
        )?;
    } else {
        line.write_str("null")?;
    }
    line.write_str(",\"preflight_work\":")?;
    optional_work(line, t.and_then(|t| t.preflight.as_ref()))?;
    line.write_str(",\"comparison_work\":")?;
    optional_work(line, t.and_then(|t| t.comparison.as_ref()))?;
    line.write_str(",\"publication_work\":")?;
    optional_work(line, t.and_then(|t| t.publication.as_ref()))?;
    line.write_str(",\"decision_work\":")?;
    optional_work(line, r.decision.as_ref())?;
    writeln!(
        line,
        ",\"accepted_prefix\":{},\"emitted_prefix\":{}}}",
        p.accepted_prefix, p.emitted_prefix
    )
}
fn state_begin(
    line: &mut Line,
    round: Option<u64>,
    meta: &StateMeta,
    resolved: Resolved,
) -> fmt::Result {
    let d = &meta.state;
    let (phase, method) = if round.is_none() {
        ("initial", "initial")
    } else if !d.step_index.is_multiple_of(2) {
        ("midpoint", "be")
    } else {
        ("final", "be")
    };
    write!(
        line,
        "{{\"schema\":4,\"kind\":\"state_begin\",\"ordinal\":{},\"round\":",
        d.step_index
    )?;
    optional(line, round)?;
    write!(
        line,
        ",\"phase\":\"{phase}\",\"method\":\"{method}\",\"time_bits\":\"{:016x}\",\"time\":{:.17e},\"h_bits\":",
        d.time_bits,
        f64::from_bits(d.time_bits)
    )?;
    optional_bits(line, d.h_bits)?;
    write!(line, ",\"lineage\":{},\"predecessor\":", d.lineage_id)?;
    optional(line, d.predecessor_lineage_id)?;
    write!(line, ",\"step_index\":{},\"x_owner_id\":", d.step_index)?;
    owner(line, d.x_owner_id)?;
    write!(
        line,
        ",\"observe_start\":{},\"observe_count\":{},\"sample\":\"{}\",\"lower_knot_index\":{},\"upper_knot_index\":{},\"disposition\":\"{}\",\"nonlinear\":",
        resolved.start,
        resolved.count,
        sample_label(meta.sample),
        meta.lower_knot_index,
        meta.upper_knot_index,
        disposition_label(meta.disposition)
    )?;
    counts(line, meta.nonlinear)?;
    write!(
        line,
        ",\"physical_authorized\":{},\"physical\":",
        meta.physical_authorized
    )?;
    physical_object(
        line,
        &meta.physical,
        resolved.diode_devices,
        round.is_none(),
    )?;
    line.write_str("}\n")
}
fn end_line_adaptive(
    line: &mut Line,
    p: AP,
    job: ResourceJobSnapshotV1,
    time_bits: u64,
) -> fmt::Result {
    write!(
        line,
        "{{\"schema\":4,\"kind\":\"end\",\"scope\":\"{SCOPE}\""
    )?;
    status_fields(line, p.status)?;
    line.write_str(",\"counters\":")?;
    counters(line, p.controller_counters)?;
    writeln!(
        line,
        ",\"accepted_prefix\":{},\"emitted_prefix\":{},\"emitted_macros\":{},\"completed_rounds\":{},\"emitted_rounds\":{},\"response_before_end\":{},\"flushed_before_end\":{},\"work_spent\":{},\"payload_before_end\":{},\"peak_resident_bytes\":{},\"time_bits\":\"{time_bits:016x}\",\"lte\":false,\"verified_external\":false}}",
        p.accepted_prefix,
        p.emitted_prefix,
        p.emitted_macros,
        p.completed_rounds,
        p.emitted_rounds,
        p.response_bytes,
        p.flushed_bytes,
        job.work_spent,
        job.payload_spent,
        job.peak_resident_bytes
    )
}

fn emit_state(
    host: &mut Host<'_, '_>,
    round: Option<u64>,
    token: &Token<'_>,
    meta: &StateMeta,
) -> SmallRun<()> {
    let ordinal = meta.state.step_index;
    if host.progress.active_ordinal.is_some()
        || host.progress.emitted_prefix != ordinal
        || ordinal >= host.progress.accepted_prefix
    {
        return Err(host.frame_fail(Frame::StateBegin { ordinal }, ASimple::Invariant));
    }
    host.progress.active_ordinal = Some(ordinal);
    let resolved = host.resolved;
    host.line(
        Frame::StateBegin { ordinal },
        state_work(resolved.diode_devices),
        |line| state_begin(line, round, meta, resolved),
    )?;
    while host.progress.observations_emitted < resolved.count {
        let count = (resolved.count - host.progress.observations_emitted).min(32);
        let start = resolved
            .start
            .checked_add(host.progress.observations_emitted)
            .ok_or_else(|| host.frame_fail(Frame::StateBegin { ordinal }, ASimple::Invariant))?;
        let frame = Frame::Observations {
            ordinal,
            start,
            count,
        };
        host.begin(frame, 128 + 8 * u128::from(count))?;
        let end = start
            .checked_add(count)
            .ok_or_else(|| host.frame_fail(frame, ASimple::Invariant))?;
        let a = usize::try_from(start).map_err(|_| host.frame_fail(frame, ASimple::Invariant))?;
        let b = usize::try_from(end).map_err(|_| host.frame_fail(frame, ASimple::Invariant))?;
        let values = token
            .as_slice()
            .get(a..b)
            .ok_or_else(|| host.frame_fail(frame, ASimple::Invariant))?;
        let mut line = Line::new();
        observation_prefix(&mut line, 4, ordinal, start, count)
            .map_err(|_| host.frame_fail(frame, ASimple::OutputFormat))?;
        #[allow(clippy::needless_range_loop)] // actual scalar access follows its cancellation hook
        for i in 0..values.len() {
            // The actual scalar read occurs only after the paid chunk
            // and the before-read cancellation boundary.
            let index = start
                .checked_add(i as u64)
                .ok_or_else(|| host.frame_fail(frame, ASimple::Invariant))?;
            #[cfg(test)]
            checkpoint(TestPoint::NativePhysicsAdaptiveObservationBeforeRead { ordinal, index });
            check_cancel(host.cancel).map_err(|e| host.frame_ledger(frame, e))?;
            // Read by index after the hook, not through a copied vector.
            let value = values[i];
            #[cfg(test)]
            checkpoint(TestPoint::NativePhysicsAdaptiveObservationRead {
                ordinal,
                index,
                bits: value.to_bits(),
            });
            check_cancel(host.cancel).map_err(|e| host.frame_ledger(frame, e))?;
            observation_value(&mut line, index, resolved.nodes, value, i == 0)
                .map_err(|_| host.frame_fail(frame, ASimple::OutputFormat))?;
        }
        line.write_str("]}\n")
            .map_err(|_| host.frame_fail(frame, ASimple::OutputFormat))?;
        host.emit(frame, &line)?;
    }
    host.line(Frame::StateEnd { ordinal }, 128, |line| {
        writeln!(
            line,
            "{{\"schema\":4,\"kind\":\"state_end\",\"ordinal\":{ordinal},\"observe_count\":{}}}",
            resolved.count
        )
    })
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn initial_and_begin<'j>(
    host: &mut Host<'j, '_>,
    permit: &mut NativePhysicsAdaptiveObservationPermitV1,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    initial_time: f64,
    policy: Policy,
) -> SmallRun<(Cursor<'j>, StateMeta)> {
    let job = host.job;
    let (initial, evidence) = job
        .accept_native_mna_driven_initial_v1(
            permit.controller.adaptive_mut().driven_mut(),
            structure,
            guess,
            program,
            initial_time,
            policy.gmres,
            policy.nonlinear,
            host.cancel,
        )
        .map_err(|error| host.initial_error(error))?;
    host.progress.accepted_prefix = 1;
    let meta = initial_meta(&initial, &evidence)
        .ok_or_else(|| host.simple(Stage::Initial, ASimple::Invariant, None))?;
    let diodes = meta.physical.diode.map_or(0, |d| d.device_count);
    if diodes > meta.state.source.devices || meta.physical.diode.is_some() != (diodes != 0) {
        return Err(host.simple(Stage::Initial, ASimple::Invariant, None));
    }
    host.resolved.diode_devices = diodes;
    let (cursor, _start) = match job.begin_native_mna_adaptive_be_controller_v1(
        &mut permit.controller,
        structure,
        program,
        initial,
        policy,
        host.cancel,
    ) {
        Ok(v) => v,
        Err((_original, error)) => {
            return Err(host.controller_error(Stage::Start, error));
        }
    };
    // Full lower receipt never crosses this lifetime boundary.
    Ok((cursor, meta))
}
#[inline(never)]
fn advance_and_emit<'j>(
    host: &mut Host<'j, '_>,
    permit: &mut NativePhysicsAdaptiveObservationPermitV1,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    cursor: &mut Cursor<'j>,
) -> SmallRun<()> {
    let r = match host.job.advance_native_mna_adaptive_be_controller_v1(
        &mut permit.controller,
        structure,
        program,
        cursor,
        host.cancel,
    ) {
        Ok(r) => r,
        Err(error) => {
            host.progress.controller_counters = cursor.counters();
            host.progress.status = cursor.status();
            return Err(host.controller_error(Stage::Advance, error));
        }
    };
    host.progress.controller_counters = cursor.counters();
    host.progress.status = cursor.status();
    host.last_round = Some(r);
    let round = host.progress.completed_rounds;
    host.progress.completed_rounds = round
        .checked_add(1)
        .ok_or_else(|| host.simple(Stage::Advance, ASimple::Invariant, None))?;
    let accepted = matches!(r.outcome, Some(ControllerOutcome::Accepted));
    if accepted {
        host.progress.accepted_prefix = host
            .progress
            .accepted_prefix
            .checked_add(2)
            .ok_or_else(|| host.simple(Stage::Advance, ASimple::Invariant, None))?;
    }
    let expected = r
        .counters
        .accepted
        .checked_mul(2)
        .and_then(|v| v.checked_add(1));
    if expected != Some(host.progress.accepted_prefix)
        || r.counters != cursor.counters()
        || r.status != cursor.status()
        || host.progress.active_round.is_some()
        || host.progress.active_ordinal.is_some()
        || round != host.progress.emitted_rounds
    {
        return Err(host.simple(Stage::Advance, ASimple::Invariant, None));
    }
    host.progress.active_round = Some(round);
    let frame = Frame::RoundBegin { round };
    let pair = {
        host.begin(frame, 256)?;
        // The actual pair is checked under the paid round role before any
        // round output. Never create a state from a public copied summary.
        let pair = if accepted {
            let Some(t) = r.trial.as_ref() else {
                return Err(host.frame_fail(frame, ASimple::Invariant));
            };
            let [Some(_), Some(m), Some(f)] = &t.steps else {
                return Err(host.frame_fail(frame, ASimple::Invariant));
            };
            let Some(older) = cursor.older() else {
                return Err(host.frame_fail(frame, ASimple::Invariant));
            };
            let pd = program.descriptor();
            let Some(mm) = step_meta(older, m, &pd) else {
                return Err(host.frame_fail(frame, ASimple::Invariant));
            };
            let Some(fm) = step_meta(cursor.current(), f, &pd) else {
                return Err(host.frame_fail(frame, ASimple::Invariant));
            };
            if t.publication.is_none()
                || mm.state.step_index != host.progress.emitted_prefix
                || mm.state.step_index.checked_add(1) != Some(fm.state.step_index)
                || fm.state.predecessor_lineage_id != Some(mm.state.lineage_id)
                || fm.state.step_index.checked_add(1) != Some(host.progress.accepted_prefix)
            {
                return Err(host.frame_fail(frame, ASimple::Invariant));
            }
            Some((mm, fm))
        } else {
            None
        };
        let mut line = Line::new();
        round_begin(&mut line, round, &r)
            .map_err(|_| host.frame_fail(frame, ASimple::OutputFormat))?;
        host.emit(frame, &line)?;
        pair
    };
    if let Some(t) = r.trial.as_ref() {
        for (i, s) in t.steps.iter().enumerate() {
            let Some(s) = s.as_ref() else {
                return Err(host.frame_fail(
                    Frame::TrialStep {
                        round,
                        step: i as u64,
                    },
                    ASimple::Invariant,
                ));
            };
            let diodes = host.resolved.diode_devices;
            host.line(
                Frame::TrialStep {
                    round,
                    step: i as u64,
                },
                state_work(diodes),
                |line| trial_step(line, round, i as u64, s, diodes),
            )?;
        }
    }
    let p = host.progress;
    host.line(Frame::RoundEnd { round }, 256, |line| {
        round_end(line, round, &r, p)
    })?;
    if let Some((mm, fm)) = pair {
        let older = cursor
            .older()
            .ok_or_else(|| host.simple(Stage::Advance, ASimple::Invariant, None))?;
        emit_state(host, Some(round), older, &mm)?;
        emit_state(host, Some(round), cursor.current(), &fm)?;
    }
    Ok(())
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn run_inner_adaptive<'j>(
    host: &mut Host<'j, '_>,
    permit: &mut NativePhysicsAdaptiveObservationPermitV1,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    initial_time: f64,
    policy: Policy,
) -> SmallRun<ResourceJobSnapshotV1> {
    let mut cursor = {
        let (cursor, meta) = initial_and_begin(
            host,
            permit,
            structure,
            program,
            guess,
            initial_time,
            policy,
        )?;
        let sr = structure.receipt();
        let pd = program.descriptor();
        let opts = host.options;
        let res = host.resolved;
        let format = host.format;
        host.line(Frame::Header, header_work(res.diode_devices), |line| {
            header(
                line,
                &sr,
                &pd,
                meta.state.time_bits,
                policy,
                opts,
                res,
                format,
            )
        })?;
        emit_state(host, None, cursor.current(), &meta)?;
        cursor
    };
    while cursor.status() == ControllerStatus::Ready {
        advance_and_emit(host, permit, structure, program, &mut cursor)?;
    }
    if host.progress.accepted_prefix != host.progress.emitted_prefix
        || host.progress.completed_rounds != host.progress.emitted_rounds
        || host.progress.emitted_macros != cursor.counters().accepted
        || (cursor.status() == ControllerStatus::Finished
            && f64::from_bits(cursor.current().descriptor().state.time_bits) != policy.end_time)
    {
        return Err(host.simple(Stage::Advance, ASimple::Invariant, None));
    }
    let frame = Frame::End;
    host.begin(frame, 128)?;
    let actual = host
        .job
        .snapshot()
        .map_err(|e| host.frame_ledger(frame, e))?;
    let mut line = Line::new();
    end_line_adaptive(
        &mut line,
        host.progress,
        actual,
        cursor.current().descriptor().state.time_bits,
    )
    .map_err(|_| host.frame_fail(frame, ASimple::OutputFormat))?;
    host.emit(frame, &line)?;
    // Snapshot with the genuine pair still live; actual Drop below is
    // separately observable to the caller of the direct host.
    host.job.snapshot().map_err(|e| host.frame_ledger(frame, e))
}

#[cold]
#[inline(never)]
fn observe_range_error(job: &JobBudgetV1, start: u64, count: u64, unknowns: u64) -> AError {
    AError {
        stage: Stage::Options,
        cause: ACause::ObserveRange {
            start,
            count,
            unknowns,
        },
        frame: None,
        progress: AP::default(),
        last_round: None,
        job: job.snapshot().ok(),
    }
}
#[allow(clippy::too_many_arguments)]
pub fn run_native_physics_adaptive_observation_v1<'j>(
    job: &'j JobBudgetV1,
    permit: &mut NativePhysicsAdaptiveObservationPermitV1,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    initial_time: f64,
    policy: Policy,
    options: AOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> ARun {
    run_adaptive_observation_with_format(
        job,
        permit,
        structure,
        program,
        guess,
        initial_time,
        policy,
        options,
        writer,
        cancel,
        AdaptiveInputFormat::AuthenticatedNative,
    )
}
#[allow(clippy::too_many_arguments)]
pub(super) fn run_adaptive_observation_with_format<'j>(
    job: &'j JobBudgetV1,
    permit: &mut NativePhysicsAdaptiveObservationPermitV1,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    initial_time: f64,
    policy: Policy,
    options: AOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
    format: AdaptiveInputFormat,
) -> ARun {
    let src = structure.receipt().source;
    let (start, count) = match options.selection {
        NativePhysicsObservationSelectionV2::Range { start, count } => (start, count),
        NativePhysicsObservationSelectionV2::All => (0, src.unknowns),
    };
    if count == 0
        || start
            .checked_add(count)
            .is_none_or(|end| end > src.unknowns || usize::try_from(end).is_err())
    {
        return Err(observe_range_error(job, start, count, src.unknowns));
    }
    let mut host = Host {
        format,
        job,
        options,
        resolved: Resolved {
            start,
            count,
            nodes: src.nodes,
            diode_devices: 0,
        },
        writer,
        cancel,
        progress: AP::default(),
        last_round: None,
        failure: None,
    };
    match run_inner_adaptive(
        &mut host,
        permit,
        structure,
        program,
        guess,
        initial_time,
        policy,
    ) {
        Ok(job) => Ok(NativePhysicsAdaptiveObservationRunReceiptV1 {
            diode_devices: host.resolved.diode_devices,
            progress: host.progress,
            last_round: host.last_round,
            job,
        }),
        Err(Stop) => Err(host
            .failure
            .take()
            .expect("adaptive host missing first failure")),
    }
}

// Actual inline live roles. The host's failure slot and latest round
// receipt are retained explicitly; nested lower roles already contain
// ContextInner, so no second ledger/context is charged there.
type InitialResult<'j> =
    Result<(Token<'j>, NativeMnaDrivenAcceptanceReceiptV1), NativeMnaDrivenAcceptanceErrorV1>;
type BeginResult<'j> =
    Result<(Cursor<'j>, WorkPrepayReceiptV1), (Token<'j>, NativeMnaAdaptiveBeControllerErrorV1)>;
type RoundResult = Result<RoundReceipt, NativeMnaAdaptiveBeControllerErrorV1>;
const fn host_max(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}
const fn host_roles<const N: usize>(roles: [usize; N]) -> usize {
    let mut max = 0;
    let mut i = 0;
    while i < N {
        max = host_max(max, roles[i]);
        i += 1;
    }
    max
}
const HOST_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut NativePhysicsAdaptiveObservationPermitV1>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&NativeMnaDriveProgramV1>()
    + size_of::<&PinnedF64V1>()
    + size_of::<f64>()
    + size_of::<Policy>()
    + size_of::<AOptions>()
    + size_of::<&mut dyn Write>()
    + size_of::<&AtomicBool>();
const HOST_OUTER: usize = HOST_ARGS
    + size_of::<Host>()
    + size_of::<NativeMnaSourceDescriptorV1>()
    + size_of::<[u64; 2]>()
    + size_of::<Resolved>();
const HOST_ERROR: usize = size_of::<ASimple>()
    + size_of::<Stage>()
    + size_of::<ACause>()
    + size_of::<Option<Frame>>()
    + size_of::<AError>()
    + size_of::<Option<ResourceJobSnapshotV1>>();
const HOST_LEDGER: usize = size_of::<ContextInner>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<E>()
    + size_of::<[u128; 12]>()
    + size_of::<[usize; 16]>();
const HOST_FRAME: usize = size_of::<Frame>()
    + size_of::<u128>()
    + size_of::<Line>()
    + size_of::<AP>()
    + size_of::<[u64; 6]>()
    + size_of::<&[u8]>()
    + size_of::<&[f64]>()
    + size_of::<[usize; 6]>()
    + host_max(HOST_LEDGER, size_of::<ContextInner>() + HOST_ERROR);
const HEADER_DATA: usize = size_of::<AdaptiveInputFormat>()
    + size_of::<NativeMnaStructureReceiptV1>()
    + size_of::<NativeMnaDriveProgramDescriptorV1>()
    + size_of::<Policy>()
    + size_of::<AOptions>()
    + size_of::<Resolved>()
    + size_of::<[u64; 4]>();
const ROUND_DATA: usize = size_of::<RoundReceipt>()
    + size_of::<Option<(StateMeta, StateMeta)>>()
    + size_of::<NativeMnaDriveProgramDescriptorV1>()
    + size_of::<AP>()
    + size_of::<[u64; 6]>()
    + size_of::<&NativeMnaAdaptiveBeStepSummaryV1>()
    + size_of::<&RoundReceipt>();
const EMIT_STATE_DATA: usize = size_of::<&Token>()
    + size_of::<&StateMeta>()
    + size_of::<Option<u64>>()
    + size_of::<Resolved>()
    + size_of::<[u64; 6]>()
    + size_of::<[usize; 4]>()
    + size_of::<f64>();
pub const NATIVE_PHYSICS_ADAPTIVE_OBSERVATION_METADATA_ROLES_V1: [usize; 10] = [
    HOST_OUTER + host_roles(NATIVE_MNA_DRIVEN_METADATA_ROLES_V1),
    HOST_OUTER
        + size_of::<ContextInner>()
        + size_of::<InitialResult>()
        + size_of::<StateMeta>()
        + HOST_ERROR,
    HOST_OUTER
        + size_of::<Token>()
        + size_of::<StateMeta>()
        + host_roles(NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1),
    HOST_OUTER
        + size_of::<ContextInner>()
        + size_of::<BeginResult>()
        + size_of::<StateMeta>()
        + HOST_ERROR,
    HOST_OUTER + size_of::<Cursor>() + size_of::<StateMeta>() + HEADER_DATA + HOST_FRAME,
    HOST_OUTER
        + size_of::<Cursor>()
        + host_roles(NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1),
    HOST_OUTER
        + size_of::<Cursor>()
        + size_of::<ContextInner>()
        + size_of::<RoundResult>()
        + HOST_ERROR,
    HOST_OUTER + size_of::<Cursor>() + ROUND_DATA + HOST_FRAME + EMIT_STATE_DATA,
    HOST_OUTER + size_of::<Cursor>() + size_of::<ResourceJobSnapshotV1>() + HOST_FRAME,
    HOST_OUTER
        + size_of::<Cursor>()
        + size_of::<ContextInner>()
        + HOST_ERROR
        + host_max(size_of::<ARun>(), size_of::<RoundResult>())
        + size_of::<MutexGuard<'static, LedgerState>>()
        + size_of::<PinEntry>()
        + size_of::<OwnerEntry>()
        + size_of::<JobEntry>()
        + size_of::<[u64; 8]>(),
];
pub const NATIVE_PHYSICS_ADAPTIVE_OBSERVATION_METADATA_SHELL_BYTES_V1: u64 = {
    let m = host_max(
        NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1 as usize,
        host_roles(NATIVE_PHYSICS_ADAPTIVE_OBSERVATION_METADATA_ROLES_V1),
    );
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
pub fn quote_native_physics_adaptive_observation_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_PHYSICS_ADAPTIVE_OBSERVATION_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_physics_adaptive_observation_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativePhysicsAdaptiveObservationPermitV1), E> {
    create_adaptive_observation_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_PHYSICS_ADAPTIVE_OBSERVATION_METADATA_SHELL_BYTES_V1,
    )
}
pub(super) fn create_adaptive_observation_context_with_shell(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
    shell: u64,
) -> Result<(ResourceContextV1, NativePhysicsAdaptiveObservationPermitV1), E> {
    let (ctx, controller) =
        group_native::create_native_mna_adaptive_be_controller_context_with_shell_v1(
            request,
            slots,
            cancel,
            shell.max(NATIVE_PHYSICS_ADAPTIVE_OBSERVATION_METADATA_SHELL_BYTES_V1),
        )?;
    Ok((ctx, NativePhysicsAdaptiveObservationPermitV1 { controller }))
}
