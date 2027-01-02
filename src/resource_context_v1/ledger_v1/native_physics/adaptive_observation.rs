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
#[derive(Debug)]
pub struct NativePhysicsGeneralAdaptiveObservationPermitV1 {
    controller: NativeMnaGeneralAdaptiveBeControllerPermitV1,
}
impl NativePhysicsGeneralAdaptiveObservationPermitV1 {
    pub fn controller_mut(&mut self) -> &mut NativeMnaGeneralAdaptiveBeControllerPermitV1 {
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
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativePhysicsGeneralAdaptiveObservationCauseV1 {
    ObserveRange {
        start: u64,
        count: u64,
        unknowns: u64,
    },
    Ledger {
        error: ResourceLedgerErrorV1,
    },
    Initial {
        error: NativeMnaDrivenGeneralAcceptanceErrorV1,
    },
    Controller {
        error: NativeMnaGeneralAdaptiveBeControllerErrorV1,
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralAdaptiveObservationFrameV1 {
    Base {
        frame: NativePhysicsAdaptiveObservationFrameV1,
    },
    InitialProof,
    TrialProof {
        round: u64,
        step: u64,
    },
}
type GFrame = NativePhysicsGeneralAdaptiveObservationFrameV1;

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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativePhysicsGeneralAdaptiveObservationProgressV1 {
    pub common: NativePhysicsAdaptiveObservationProgressV1,
    pub initial_proof_emitted: bool,
    pub trial_proofs_flushed: u64,
    pub active_trial_proofs: u64,
}
type Gap = NativePhysicsGeneralAdaptiveObservationProgressV1;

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
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePhysicsGeneralAdaptiveObservationRunReceiptV1 {
    pub diode_devices: u64,
    pub progress: Gap,
    pub last_round: Option<NativeMnaGeneralAdaptiveBeControllerAdvanceReceiptV1>,
    /// Genuine snapshot while the last accepted pair is still retained.
    pub job: ResourceJobSnapshotV1,
}
#[derive(Debug, PartialEq)]
pub struct NativePhysicsGeneralAdaptiveObservationRunErrorV1 {
    pub stage: Stage,
    pub cause: NativePhysicsGeneralAdaptiveObservationCauseV1,
    pub frame: Option<GFrame>,
    pub progress: Gap,
    pub last_round: Option<NativeMnaGeneralAdaptiveBeControllerAdvanceReceiptV1>,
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
    GeneralText,
}
impl AdaptiveInputFormat {
    fn label(self) -> &'static str {
        match self {
            Self::AuthenticatedNative => "authenticated-native",
            Self::Binary => "NVMNA002",
            Self::Text => "NVMNATEXT2",
            Self::GeneralText => "NVMNATEXT7",
        }
    }
}

type GReceipt = NativePhysicsGeneralAdaptiveObservationRunReceiptV1;
type GError = NativePhysicsGeneralAdaptiveObservationRunErrorV1;
type GCause = NativePhysicsGeneralAdaptiveObservationCauseV1;
type GRound = NativeMnaGeneralAdaptiveBeControllerAdvanceReceiptV1;
type GPolicy = NativeMnaGeneralAdaptiveBeControllerPolicyV1;
type GCursor<'j> = NativeMnaGeneralAdaptiveBeControllerV1<'j>;
type GRun = Result<GReceipt, GError>;

trait CursorWire<'j> {
    fn current(&self) -> &Token<'j>;
    fn older(&self) -> Option<&Token<'j>>;
    fn status(&self) -> ControllerStatus;
    fn counters(&self) -> NativeMnaAdaptiveBeControllerCountersV1;
}
macro_rules! cursor_wire {
    ($c:ident) => {
        impl<'j> CursorWire<'j> for $c<'j> {
            fn current(&self) -> &Token<'j> {
                self.current()
            }
            fn older(&self) -> Option<&Token<'j>> {
                self.older()
            }
            fn status(&self) -> ControllerStatus {
                self.status()
            }
            fn counters(&self) -> NativeMnaAdaptiveBeControllerCountersV1 {
                self.counters()
            }
        }
    };
}
cursor_wire!(NativeMnaAdaptiveBeControllerV1);
cursor_wire!(NativeMnaGeneralAdaptiveBeControllerV1);
trait RoundWire: Copy {
    fn knot(&self) -> Option<&NativeMnaDriveNextKnotReceiptV1>;
    fn cap_time_bits(&self) -> Option<u64>;
    fn nominal_target_bits(&self) -> Option<u64>;
    fn plan(&self) -> Option<&WorkPrepayReceiptV1>;
    fn candidates(&self) -> &[Option<NativeMnaAdaptiveBeControllerGridCheckV1>; 3];
    fn trial(&self) -> Option<&NativeMnaAdaptiveBeTrialReceiptV1>;
    fn decision(&self) -> Option<&WorkPrepayReceiptV1>;
    fn outcome(&self) -> Option<ControllerOutcome>;
    fn counters(&self) -> NativeMnaAdaptiveBeControllerCountersV1;
    fn status(&self) -> ControllerStatus;
}
macro_rules! round_wire {
    ($r:ty,$trial:expr) => {
        impl RoundWire for $r {
            fn knot(&self) -> Option<&NativeMnaDriveNextKnotReceiptV1> {
                self.knot.as_ref()
            }
            fn cap_time_bits(&self) -> Option<u64> {
                self.cap_time_bits
            }
            fn nominal_target_bits(&self) -> Option<u64> {
                self.nominal_target_bits
            }
            fn plan(&self) -> Option<&WorkPrepayReceiptV1> {
                self.plan.as_ref()
            }
            fn candidates(&self) -> &[Option<NativeMnaAdaptiveBeControllerGridCheckV1>; 3] {
                &self.candidates
            }
            fn trial(&self) -> Option<&NativeMnaAdaptiveBeTrialReceiptV1> {
                ($trial)(self)
            }
            fn decision(&self) -> Option<&WorkPrepayReceiptV1> {
                self.decision.as_ref()
            }
            fn outcome(&self) -> Option<ControllerOutcome> {
                self.outcome
            }
            fn counters(&self) -> NativeMnaAdaptiveBeControllerCountersV1 {
                self.counters
            }
            fn status(&self) -> ControllerStatus {
                self.status
            }
        }
    };
}
fn legacy_trial(r: &RoundReceipt) -> Option<&NativeMnaAdaptiveBeTrialReceiptV1> {
    r.trial.as_ref()
}
fn general_trial(r: &GRound) -> Option<&NativeMnaAdaptiveBeTrialReceiptV1> {
    r.trial.as_ref().map(|t| &t.common)
}
round_wire!(RoundReceipt, legacy_trial);
round_wire!(GRound, general_trial);
trait PolicyWire: Copy {
    fn end_time(self) -> f64;
    fn minimum_h(self) -> f64;
    fn initial_h(self) -> f64;
    fn maximum_h(self) -> f64;
    fn tolerance(self) -> NativeMnaAdaptiveBeToleranceV1;
    fn max_total_attempts(self) -> u64;
    fn max_consecutive_rejections(self) -> u64;
    fn nonlinear(self) -> NativeMnaNonlinearPolicyV1;
    fn append_linear(self, line: &mut Line) -> fmt::Result;
}
macro_rules! policy_wire {
    ($p:ty,$append:ident) => {
        impl PolicyWire for $p {
            fn end_time(self) -> f64 {
                self.end_time
            }
            fn minimum_h(self) -> f64 {
                self.minimum_h
            }
            fn initial_h(self) -> f64 {
                self.initial_h
            }
            fn maximum_h(self) -> f64 {
                self.maximum_h
            }
            fn tolerance(self) -> NativeMnaAdaptiveBeToleranceV1 {
                self.tolerance
            }
            fn max_total_attempts(self) -> u64 {
                self.max_total_attempts
            }
            fn max_consecutive_rejections(self) -> u64 {
                self.max_consecutive_rejections
            }
            fn nonlinear(self) -> NativeMnaNonlinearPolicyV1 {
                self.nonlinear
            }
            fn append_linear(self, line: &mut Line) -> fmt::Result {
                $append(line, self)
            }
        }
    };
}
policy_wire!(Policy, legacy_linear);
policy_wire!(GPolicy, general_linear);
fn legacy_linear(line: &mut Line, p: Policy) -> fmt::Result {
    let g = p.gmres;
    write!(
        line,
        ",\"gmres\":{{\"restart\":{},\"max_iterations\":{},\"relative_tolerance\":{:.17e},\"absolute_tolerance\":{:.17e},\"orthogonality_tolerance\":{:.17e},\"breakdown_tolerance\":{:.17e},\"pivot_tolerance\":{:.17e}}}",
        g.restart,
        g.max_iterations,
        g.relative_tolerance,
        g.absolute_tolerance,
        g.orthogonality_tolerance,
        g.breakdown_tolerance,
        g.pivot_tolerance
    )
}
fn general_linear(line: &mut Line, p: GPolicy) -> fmt::Result {
    super::general_wire::policy_object(line, &p.linear)
}
#[derive(Clone, Copy, Default)]
struct GeneralExtra {
    initial_proof_emitted: bool,
    trial_proofs_flushed: u64,
    active_trial_proofs: u64,
}
impl GeneralExtra {
    fn progress(self, common: AP) -> Gap {
        Gap {
            common,
            initial_proof_emitted: self.initial_proof_emitted,
            trial_proofs_flushed: self.trial_proofs_flushed,
            active_trial_proofs: self.active_trial_proofs,
        }
    }
}
#[derive(Clone, Copy)]
struct InitialProof {
    factor_prepaid: u128,
    solve_prepaid: u128,
    gauge: NativeMnaVoltageGaugeOutcomeV1,
    open_devices: u64,
    checked_nodes: u64,
    gauge_work: WorkPrepayReceiptV1,
    canonical: NativeMnaOpenCanonicalReceiptV1,
    terminal_factor: NativeCscLuDescriptorV1,
    terminal_factor_work: WorkPrepayReceiptV1,
}
struct ProofWire<'a> {
    predecessor: Option<u64>,
    factor_prepaid: u128,
    solve_prepaid: u128,
    gauge: NativeMnaVoltageGaugeOutcomeV1,
    open_devices: u64,
    checked_nodes: u64,
    gauge_work: &'a WorkPrepayReceiptV1,
    canonical: &'a NativeMnaOpenCanonicalReceiptV1,
    terminal_factor: &'a NativeCscLuDescriptorV1,
    terminal_factor_work: &'a WorkPrepayReceiptV1,
}
impl InitialProof {
    fn wire(&self) -> ProofWire<'_> {
        ProofWire {
            predecessor: None,
            factor_prepaid: self.factor_prepaid,
            solve_prepaid: self.solve_prepaid,
            gauge: self.gauge,
            open_devices: self.open_devices,
            checked_nodes: self.checked_nodes,
            gauge_work: &self.gauge_work,
            canonical: &self.canonical,
            terminal_factor: &self.terminal_factor,
            terminal_factor_work: &self.terminal_factor_work,
        }
    }
}
fn step_proof_wire(p: &NativeMnaGeneralAdaptiveBeStepProofV1) -> ProofWire<'_> {
    ProofWire {
        predecessor: Some(p.previous_lineage_id),
        factor_prepaid: p.factor_prepaid,
        solve_prepaid: p.solve_prepaid,
        gauge: p.gauge,
        open_devices: p.open_devices,
        checked_nodes: p.checked_nodes,
        gauge_work: &p.gauge_work,
        canonical: &p.canonical,
        terminal_factor: &p.terminal_factor,
        terminal_factor_work: &p.terminal_factor_work,
    }
}
fn proof_valid(p: &ProofWire<'_>, n: u64, policy: NativeCscLuPolicyV1) -> bool {
    let m = &p.canonical.matrix;
    let d = p.terminal_factor;
    matches!(p.gauge, NativeMnaVoltageGaugeOutcomeV1::Referenced { .. })
        && m.shape.rows == n
        && m.shape.cols == n
        && d.source == *m
        && d.policy == policy
        && policy.profile == NativeCscLuProfileV1::CertifiedPivots
        && d.rank == (NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots: n })
        && d.pivots == n
        && m.nnz.checked_add(d.fill_insertions) == Some(d.placements)
        && d.placements <= policy.fill_slots
        && d.factor_owner_ids[0] != d.factor_owner_ids[1]
        && d.factor_owner_ids
            .iter()
            .all(|x| ![m.ptr_owner, m.row_owner, m.value_owner].contains(x))
}
fn proof_fields(line: &mut Line, p: &ProofWire<'_>, lineage: u64) -> fmt::Result {
    let NativeMnaVoltageGaugeOutcomeV1::Referenced { ground_root } = p.gauge else {
        return Err(fmt::Error);
    };
    write!(line, ",\"lineage\":{lineage},\"predecessor\":")?;
    optional(line, p.predecessor)?;
    write!(
        line,
        ",\"factor_prepaid\":{},\"solve_prepaid\":{},\"gauge\":{{\"ground_root\":{},\"open_devices\":{},\"checked_nodes\":{},\"work\":",
        p.factor_prepaid, p.solve_prepaid, ground_root, p.open_devices, p.checked_nodes
    )?;
    work(line, p.gauge_work)?;
    let m = &p.canonical.matrix;
    write!(
        line,
        "}},\"canonical\":{{\"source_nnz\":{},\"source_owners\":",
        m.nnz
    )?;
    owners(line, &[m.ptr_owner, m.row_owner, m.value_owner])?;
    write!(
        line,
        ",\"prepaid\":{}}},\"terminal_factor\":",
        p.canonical.prepaid
    )?;
    super::general_wire::factor_descriptor_line(line, p.terminal_factor, p.terminal_factor_work)?;
    line.write_str("}\n")
}
trait AdaptiveLane: Sized {
    type Policy: PolicyWire;
    type Permit;
    type Cursor<'j>: CursorWire<'j>;
    type Round: RoundWire;
    type InitialError;
    type ControllerError;
    type InitialReceipt;
    type InitialProof: Copy;
    type Extra: Copy + Default;
    type Frame: Copy;
    type Cause;
    type Error;
    type RunReceipt;
    const SCHEMA: u8;
    const SCOPE: &'static str;
    const GENERAL: bool;
    fn base(f: Frame) -> Self::Frame;
    fn simple(c: ASimple) -> Self::Cause;
    fn initial_cause(e: Self::InitialError) -> Self::Cause;
    fn controller_cause(e: Self::ControllerError) -> Self::Cause;
    fn observe_cause(start: u64, count: u64, unknowns: u64) -> Self::Cause;
    fn error(
        stage: Stage,
        cause: Self::Cause,
        frame: Option<Self::Frame>,
        p: AP,
        x: Self::Extra,
        last_round: Option<Self::Round>,
        job: Option<ResourceJobSnapshotV1>,
    ) -> Self::Error;
    fn run_receipt(
        diode_devices: u64,
        progress: AP,
        extra: Self::Extra,
        last_round: Option<Self::Round>,
        job: ResourceJobSnapshotV1,
    ) -> Self::RunReceipt;
    #[allow(clippy::too_many_arguments)]
    fn initial<'j>(
        job: &'j JobBudgetV1,
        permit: &mut Self::Permit,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        guess: &PinnedF64V1<'j>,
        time: f64,
        policy: Self::Policy,
        cancel: &AtomicBool,
    ) -> Result<(Token<'j>, Self::InitialReceipt), Self::InitialError>;
    fn project_initial(
        token: &Token<'_>,
        r: &Self::InitialReceipt,
        policy: Self::Policy,
    ) -> Option<(StateMeta, Self::InitialProof)>;
    fn start<'j>(
        job: &'j JobBudgetV1,
        permit: &mut Self::Permit,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        initial: Token<'j>,
        policy: Self::Policy,
        cancel: &AtomicBool,
    ) -> Result<(Self::Cursor<'j>, WorkPrepayReceiptV1), (Token<'j>, Self::ControllerError)>;
    fn advance<'j>(
        job: &'j JobBudgetV1,
        permit: &mut Self::Permit,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        cursor: &mut Self::Cursor<'j>,
        cancel: &AtomicBool,
    ) -> Result<Self::Round, Self::ControllerError>;
    fn progress(
        p: &mut AP,
        x: &mut Self::Extra,
        frame: Self::Frame,
        resolved: Resolved,
        r: Option<&Self::Round>,
        bytes: u64,
    ) -> Option<()>;
    fn emit_initial_proof(
        host: &mut Host<'_, '_, Self>,
        meta: &StateMeta,
        proof: &Self::InitialProof,
    ) -> SmallRun<()>;
    fn emit_trial_proof(
        host: &mut Host<'_, '_, Self>,
        r: &Self::Round,
        round: u64,
        step: u64,
        s: &NativeMnaAdaptiveBeStepSummaryV1,
        unknowns: u64,
    ) -> SmallRun<()>;
    fn round_extra(line: &mut Line, x: Self::Extra) -> fmt::Result;
    fn footer_extra(line: &mut Line, x: Self::Extra) -> fmt::Result;
    fn terminal_extra(x: Self::Extra) -> bool;
    #[cfg(test)]
    fn before_work(f: Self::Frame, w: u128, p: AP, x: Self::Extra);
    #[cfg(test)]
    fn after_work(f: Self::Frame, w: u128, p: AP, x: Self::Extra);
    #[cfg(test)]
    fn before_write(f: Self::Frame, b: u64, p: AP, x: Self::Extra);
    #[cfg(test)]
    fn after_write(f: Self::Frame, b: u64, p: AP, x: Self::Extra);
    #[cfg(test)]
    fn before_flush(f: Self::Frame, b: u64, p: AP, x: Self::Extra);
    #[cfg(test)]
    fn after_flush(f: Self::Frame, b: u64, p: AP, x: Self::Extra);
    #[cfg(test)]
    fn before_read(o: u64, i: u64, p: AP, x: Self::Extra);
    #[cfg(test)]
    fn after_read(o: u64, i: u64, bits: u64, p: AP, x: Self::Extra);
}
struct Legacy;
struct General;
macro_rules! simple_cause {
    ($c:ident,$cause:expr) => {
        match $cause {
            ASimple::Ledger { error } => $c::Ledger { error },
            ASimple::ResponseLimit { need, cap } => $c::ResponseLimit { need, cap },
            ASimple::OutputIo => $c::OutputIo,
            ASimple::OutputFormat => $c::OutputFormat,
            ASimple::Invariant => $c::Invariant,
        }
    };
}
impl AdaptiveLane for Legacy {
    type Policy = Policy;
    type Permit = NativePhysicsAdaptiveObservationPermitV1;
    type Cursor<'j> = Cursor<'j>;
    type Round = RoundReceipt;
    type InitialError = NativeMnaDrivenAcceptanceErrorV1;
    type ControllerError = NativeMnaAdaptiveBeControllerErrorV1;
    type InitialReceipt = NativeMnaDrivenAcceptanceReceiptV1;
    type InitialProof = ();
    type Extra = ();
    type Frame = Frame;
    type Cause = ACause;
    type Error = AError;
    type RunReceipt = NativePhysicsAdaptiveObservationRunReceiptV1;
    const SCHEMA: u8 = 4;
    const SCOPE: &'static str = SCOPE;
    const GENERAL: bool = false;
    fn base(f: Frame) -> Frame {
        f
    }
    fn simple(c: ASimple) -> ACause {
        simple_cause!(ACause, c)
    }
    fn initial_cause(error: Self::InitialError) -> ACause {
        ACause::Initial { error }
    }
    fn controller_cause(error: Self::ControllerError) -> ACause {
        ACause::Controller { error }
    }
    fn observe_cause(start: u64, count: u64, unknowns: u64) -> ACause {
        ACause::ObserveRange {
            start,
            count,
            unknowns,
        }
    }
    fn error(
        stage: Stage,
        cause: ACause,
        frame: Option<Frame>,
        progress: AP,
        _: (),
        last_round: Option<RoundReceipt>,
        job: Option<ResourceJobSnapshotV1>,
    ) -> AError {
        AError {
            stage,
            cause,
            frame,
            progress,
            last_round,
            job,
        }
    }
    fn run_receipt(
        diode_devices: u64,
        progress: AP,
        _: (),
        last_round: Option<RoundReceipt>,
        job: ResourceJobSnapshotV1,
    ) -> Self::RunReceipt {
        NativePhysicsAdaptiveObservationRunReceiptV1 {
            diode_devices,
            progress,
            last_round,
            job,
        }
    }
    fn initial<'j>(
        job: &'j JobBudgetV1,
        permit: &mut Self::Permit,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        guess: &PinnedF64V1<'j>,
        time: f64,
        policy: Policy,
        cancel: &AtomicBool,
    ) -> Result<(Token<'j>, Self::InitialReceipt), Self::InitialError> {
        job.accept_native_mna_driven_initial_v1(
            permit.controller.adaptive_mut().driven_mut(),
            structure,
            guess,
            program,
            time,
            policy.gmres,
            policy.nonlinear,
            cancel,
        )
    }
    fn project_initial(
        token: &Token<'_>,
        r: &Self::InitialReceipt,
        _: Policy,
    ) -> Option<(StateMeta, ())> {
        Some((initial_meta(token, r)?, ()))
    }
    fn start<'j>(
        job: &'j JobBudgetV1,
        permit: &mut Self::Permit,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        initial: Token<'j>,
        policy: Policy,
        cancel: &AtomicBool,
    ) -> Result<(Self::Cursor<'j>, WorkPrepayReceiptV1), (Token<'j>, Self::ControllerError)> {
        job.begin_native_mna_adaptive_be_controller_v1(
            &mut permit.controller,
            structure,
            program,
            initial,
            policy,
            cancel,
        )
    }
    fn advance<'j>(
        job: &'j JobBudgetV1,
        permit: &mut Self::Permit,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        cursor: &mut Self::Cursor<'j>,
        cancel: &AtomicBool,
    ) -> Result<Self::Round, Self::ControllerError> {
        job.advance_native_mna_adaptive_be_controller_v1(
            &mut permit.controller,
            structure,
            program,
            cursor,
            cancel,
        )
    }
    fn progress(
        p: &mut AP,
        _: &mut (),
        f: Frame,
        r: Resolved,
        last: Option<&RoundReceipt>,
        bytes: u64,
    ) -> Option<()> {
        frame_progress(p, f, r, last, bytes)
    }
    fn emit_initial_proof(_: &mut Host<'_, '_, Self>, _: &StateMeta, _: &()) -> SmallRun<()> {
        Ok(())
    }
    fn emit_trial_proof(
        _: &mut Host<'_, '_, Self>,
        _: &RoundReceipt,
        _: u64,
        _: u64,
        _: &NativeMnaAdaptiveBeStepSummaryV1,
        _: u64,
    ) -> SmallRun<()> {
        Ok(())
    }
    fn round_extra(_: &mut Line, _: ()) -> fmt::Result {
        Ok(())
    }
    fn footer_extra(_: &mut Line, _: ()) -> fmt::Result {
        Ok(())
    }
    fn terminal_extra(_: ()) -> bool {
        true
    }
    #[cfg(test)]
    fn before_work(frame: Frame, work: u128, progress: AP, _: ()) {
        checkpoint(
            TestPoint::NativePhysicsAdaptiveObservationBeforeOutputWork {
                frame,
                work,
                progress,
            },
        );
    }
    #[cfg(test)]
    fn after_work(frame: Frame, work: u128, progress: AP, _: ()) {
        checkpoint(TestPoint::NativePhysicsAdaptiveObservationAfterOutputWork {
            frame,
            work,
            progress,
        });
    }
    #[cfg(test)]
    fn before_write(frame: Frame, bytes: u64, progress: AP, _: ()) {
        checkpoint(
            TestPoint::NativePhysicsAdaptiveObservationBeforeOutputWrite {
                frame,
                bytes,
                progress,
            },
        );
    }
    #[cfg(test)]
    fn after_write(_: Frame, _: u64, _: AP, _: ()) {}
    #[cfg(test)]
    fn before_flush(_: Frame, _: u64, _: AP, _: ()) {}
    #[cfg(test)]
    fn after_flush(frame: Frame, bytes: u64, progress: AP, _: ()) {
        checkpoint(
            TestPoint::NativePhysicsAdaptiveObservationAfterOutputWrite {
                frame,
                bytes,
                progress,
            },
        );
    }
    #[cfg(test)]
    fn before_read(ordinal: u64, index: u64, _: AP, _: ()) {
        checkpoint(TestPoint::NativePhysicsAdaptiveObservationBeforeRead { ordinal, index });
    }
    #[cfg(test)]
    fn after_read(ordinal: u64, index: u64, bits: u64, _: AP, _: ()) {
        checkpoint(TestPoint::NativePhysicsAdaptiveObservationRead {
            ordinal,
            index,
            bits,
        });
    }
}
impl AdaptiveLane for General {
    type Policy = GPolicy;
    type Permit = NativePhysicsGeneralAdaptiveObservationPermitV1;
    type Cursor<'j> = GCursor<'j>;
    type Round = GRound;
    type InitialError = NativeMnaDrivenGeneralAcceptanceErrorV1;
    type ControllerError = NativeMnaGeneralAdaptiveBeControllerErrorV1;
    type InitialReceipt = NativeMnaDrivenGeneralAcceptanceReceiptV1;
    type InitialProof = InitialProof;
    type Extra = GeneralExtra;
    type Frame = GFrame;
    type Cause = GCause;
    type Error = GError;
    type RunReceipt = GReceipt;
    const SCHEMA: u8 = 9;
    const SCOPE: &'static str = "general-adaptive-knot-aligned-discrete";
    const GENERAL: bool = true;
    fn base(frame: Frame) -> GFrame {
        GFrame::Base { frame }
    }
    fn simple(c: ASimple) -> GCause {
        simple_cause!(GCause, c)
    }
    fn initial_cause(error: Self::InitialError) -> GCause {
        GCause::Initial { error }
    }
    fn controller_cause(error: Self::ControllerError) -> GCause {
        GCause::Controller { error }
    }
    fn observe_cause(start: u64, count: u64, unknowns: u64) -> GCause {
        GCause::ObserveRange {
            start,
            count,
            unknowns,
        }
    }
    fn error(
        stage: Stage,
        cause: GCause,
        frame: Option<GFrame>,
        p: AP,
        x: GeneralExtra,
        last_round: Option<GRound>,
        job: Option<ResourceJobSnapshotV1>,
    ) -> GError {
        GError {
            stage,
            cause,
            frame,
            progress: x.progress(p),
            last_round,
            job,
        }
    }
    fn run_receipt(
        diode_devices: u64,
        progress: AP,
        extra: GeneralExtra,
        last_round: Option<GRound>,
        job: ResourceJobSnapshotV1,
    ) -> Self::RunReceipt {
        GReceipt {
            diode_devices,
            progress: extra.progress(progress),
            last_round,
            job,
        }
    }
    fn initial<'j>(
        job: &'j JobBudgetV1,
        permit: &mut Self::Permit,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        guess: &PinnedF64V1<'j>,
        time: f64,
        policy: GPolicy,
        cancel: &AtomicBool,
    ) -> Result<(Token<'j>, Self::InitialReceipt), Self::InitialError> {
        job.accept_native_mna_driven_general_initial_v1(
            permit.controller.adaptive_mut().general_mut(),
            structure,
            guess,
            program,
            time,
            policy.linear,
            policy.nonlinear,
            cancel,
        )
    }
    fn project_initial(
        token: &Token<'_>,
        r: &Self::InitialReceipt,
        policy: GPolicy,
    ) -> Option<(StateMeta, InitialProof)> {
        let meta = initial_meta(token, &r.acceptance)?;
        let a = &r.acceptance.acceptance;
        if r.previous_lineage_id.is_some()
            || r.older_lineage_id.is_some()
            || r.linear != policy.linear
            || r.directions
                .factor_prepaid
                .checked_add(r.directions.solve_prepaid)
                != Some(a.nonlinear.work.solver)
        {
            return None;
        }
        let d = &a.nonlinear.final_eval_descriptor;
        let m = &r.canonical.matrix;
        if r.gauge.descriptor != *d
            || m.nnz != d.numeric_nnz
            || [m.ptr_owner, m.row_owner] != d.numeric_coordinate_owner_ids
            || m.value_owner != d.output_owner_ids[2]
        {
            return None;
        }
        let proof = InitialProof {
            factor_prepaid: r.directions.factor_prepaid,
            solve_prepaid: r.directions.solve_prepaid,
            gauge: r.gauge.outcome,
            open_devices: r.gauge.open_devices,
            checked_nodes: r.gauge.checked_nodes,
            gauge_work: r.gauge.work,
            canonical: r.canonical,
            terminal_factor: r.terminal_factor.descriptor,
            terminal_factor_work: r.terminal_factor.work,
        };
        if !proof_valid(
            &proof.wire(),
            meta.state.source.unknowns,
            policy.linear.terminal,
        ) {
            return None;
        }
        Some((meta, proof))
    }
    fn start<'j>(
        job: &'j JobBudgetV1,
        permit: &mut Self::Permit,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        initial: Token<'j>,
        policy: GPolicy,
        cancel: &AtomicBool,
    ) -> Result<(Self::Cursor<'j>, WorkPrepayReceiptV1), (Token<'j>, Self::ControllerError)> {
        job.begin_native_mna_general_adaptive_be_controller_v1(
            &mut permit.controller,
            structure,
            program,
            initial,
            policy,
            cancel,
        )
    }
    fn advance<'j>(
        job: &'j JobBudgetV1,
        permit: &mut Self::Permit,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        cursor: &mut Self::Cursor<'j>,
        cancel: &AtomicBool,
    ) -> Result<Self::Round, Self::ControllerError> {
        job.advance_native_mna_general_adaptive_be_controller_v1(
            &mut permit.controller,
            structure,
            program,
            cursor,
            cancel,
        )
    }
    fn progress(
        p: &mut AP,
        x: &mut GeneralExtra,
        f: GFrame,
        resolved: Resolved,
        last: Option<&GRound>,
        bytes: u64,
    ) -> Option<()> {
        match f {
            GFrame::Base { frame } => {
                match frame {
                    Frame::TrialStep { .. } if x.active_trial_proofs != p.trial_steps_emitted => {
                        return None;
                    }
                    Frame::RoundEnd { .. } if x.active_trial_proofs != p.trial_steps_emitted => {
                        return None;
                    }
                    Frame::Observations { ordinal: 0, .. } | Frame::StateEnd { ordinal: 0 }
                        if !x.initial_proof_emitted =>
                    {
                        return None;
                    }
                    Frame::End if !x.initial_proof_emitted || x.active_trial_proofs != 0 => {
                        return None;
                    }
                    _ => {}
                }
                frame_progress(p, frame, resolved, last, bytes)?;
                if matches!(frame, Frame::RoundEnd { .. }) {
                    x.active_trial_proofs = 0;
                }
            }
            GFrame::InitialProof => {
                if !p.header_emitted
                    || p.active_ordinal != Some(0)
                    || !p.state_begin_emitted
                    || p.observations_emitted != 0
                    || x.initial_proof_emitted
                {
                    return None;
                }
                p.response_bytes = p.response_bytes.checked_add(bytes)?;
                p.flushed_bytes = p.flushed_bytes.checked_add(bytes)?;
                x.initial_proof_emitted = true;
            }
            GFrame::TrialProof { round, step } => {
                if p.active_round != Some(round)
                    || !p.round_begin_emitted
                    || step != x.active_trial_proofs
                    || step.checked_add(1) != Some(p.trial_steps_emitted)
                    || step >= 3
                    || last?.trial.as_ref()?.proofs[step as usize].is_none()
                {
                    return None;
                }
                p.response_bytes = p.response_bytes.checked_add(bytes)?;
                p.flushed_bytes = p.flushed_bytes.checked_add(bytes)?;
                x.active_trial_proofs = x.active_trial_proofs.checked_add(1)?;
                x.trial_proofs_flushed = x.trial_proofs_flushed.checked_add(1)?;
            }
        }
        Some(())
    }
    fn emit_initial_proof(
        host: &mut Host<'_, '_, Self>,
        meta: &StateMeta,
        proof: &InitialProof,
    ) -> SmallRun<()> {
        host.line_wire(GFrame::InitialProof, 640, |line| {
            line.write_str("{\"schema\":9,\"kind\":\"initial_proof\",\"ordinal\":0")?;
            proof_fields(line, &proof.wire(), meta.state.lineage_id)
        })
    }
    fn emit_trial_proof(
        host: &mut Host<'_, '_, Self>,
        r: &GRound,
        round: u64,
        step: u64,
        s: &NativeMnaAdaptiveBeStepSummaryV1,
        unknowns: u64,
    ) -> SmallRun<()> {
        let frame = GFrame::TrialProof { round, step };
        host.begin_wire(frame, 640)?;
        let t = r
            .trial
            .as_ref()
            .ok_or_else(|| host.frame_fail_wire(frame, ASimple::Invariant))?;
        let p = t
            .proofs
            .get(step as usize)
            .and_then(Option::as_ref)
            .ok_or_else(|| host.frame_fail_wire(frame, ASimple::Invariant))?;
        let w = step_proof_wire(p);
        if w.predecessor != Some(s.predecessor_lineage_id)
            || !proof_valid(&w, unknowns, t.linear.terminal)
        {
            return Err(host.frame_fail_wire(frame, ASimple::Invariant));
        }
        let mut line = Line::new();
        write!(
            line,
            "{{\"schema\":9,\"kind\":\"trial_proof\",\"round\":{round},\"step\":{step}"
        )
        .and_then(|()| proof_fields(&mut line, &w, s.lineage_id))
        .map_err(|_| host.frame_fail_wire(frame, ASimple::OutputFormat))?;
        host.emit_wire(frame, &line)
    }
    fn round_extra(line: &mut Line, x: GeneralExtra) -> fmt::Result {
        write!(
            line,
            ",\"trial_proofs_flushed\":{},\"active_trial_proofs\":{}",
            x.trial_proofs_flushed, x.active_trial_proofs
        )
    }
    fn footer_extra(line: &mut Line, x: GeneralExtra) -> fmt::Result {
        write!(
            line,
            ",\"initial_proof_emitted\":{},\"trial_proofs_flushed\":{}",
            x.initial_proof_emitted, x.trial_proofs_flushed
        )
    }
    fn terminal_extra(x: GeneralExtra) -> bool {
        x.initial_proof_emitted && x.active_trial_proofs == 0
    }
    #[cfg(test)]
    fn before_work(frame: GFrame, work: u128, p: AP, x: GeneralExtra) {
        checkpoint(
            TestPoint::NativePhysicsGeneralAdaptiveObservationBeforeOutputWork {
                frame,
                work,
                progress: x.progress(p),
            },
        );
    }
    #[cfg(test)]
    fn after_work(frame: GFrame, work: u128, p: AP, x: GeneralExtra) {
        checkpoint(
            TestPoint::NativePhysicsGeneralAdaptiveObservationAfterOutputWork {
                frame,
                work,
                progress: x.progress(p),
            },
        );
    }
    #[cfg(test)]
    fn before_write(frame: GFrame, bytes: u64, p: AP, x: GeneralExtra) {
        checkpoint(
            TestPoint::NativePhysicsGeneralAdaptiveObservationBeforeOutputWrite {
                frame,
                bytes,
                progress: x.progress(p),
            },
        );
    }
    #[cfg(test)]
    fn after_write(frame: GFrame, bytes: u64, p: AP, x: GeneralExtra) {
        checkpoint(
            TestPoint::NativePhysicsGeneralAdaptiveObservationAfterOutputWrite {
                frame,
                bytes,
                progress: x.progress(p),
            },
        );
    }
    #[cfg(test)]
    fn before_flush(frame: GFrame, bytes: u64, p: AP, x: GeneralExtra) {
        checkpoint(
            TestPoint::NativePhysicsGeneralAdaptiveObservationBeforeOutputFlush {
                frame,
                bytes,
                progress: x.progress(p),
            },
        );
    }
    #[cfg(test)]
    fn after_flush(frame: GFrame, bytes: u64, p: AP, x: GeneralExtra) {
        checkpoint(
            TestPoint::NativePhysicsGeneralAdaptiveObservationAfterOutputFlush {
                frame,
                bytes,
                progress: x.progress(p),
            },
        );
    }
    #[cfg(test)]
    fn before_read(ordinal: u64, index: u64, p: AP, x: GeneralExtra) {
        checkpoint(
            TestPoint::NativePhysicsGeneralAdaptiveObservationBeforeRead {
                ordinal,
                index,
                progress: x.progress(p),
            },
        );
    }
    #[cfg(test)]
    fn after_read(ordinal: u64, index: u64, bits: u64, p: AP, x: GeneralExtra) {
        checkpoint(TestPoint::NativePhysicsGeneralAdaptiveObservationRead {
            ordinal,
            index,
            bits,
            progress: x.progress(p),
        });
    }
}

struct Host<'j, 'w, L: AdaptiveLane = Legacy> {
    format: AdaptiveInputFormat,
    job: &'j JobBudgetV1,
    options: AOptions,
    resolved: Resolved,
    writer: &'w mut dyn Write,
    cancel: &'w AtomicBool,
    progress: AP,
    extra: L::Extra,
    last_round: Option<L::Round>,
    failure: Option<L::Error>,
}
impl<L: AdaptiveLane> Host<'_, '_, L> {
    #[cold]
    #[inline(never)]
    fn fail(&mut self, stage: Stage, cause: L::Cause, frame: Option<L::Frame>) -> Stop {
        assert!(
            self.failure.is_none(),
            "adaptive host first failure already recorded"
        );
        self.failure = Some(L::error(
            stage,
            cause,
            frame,
            self.progress,
            self.extra,
            self.last_round.take(),
            self.job.snapshot().ok(),
        ));
        Stop
    }
    #[cold]
    #[inline(never)]
    fn simple(&mut self, stage: Stage, cause: ASimple, frame: Option<Frame>) -> Stop {
        self.fail(stage, L::simple(cause), frame.map(L::base))
    }
    #[cold]
    #[inline(never)]
    fn initial_error(&mut self, error: L::InitialError) -> Stop {
        self.fail(Stage::Initial, L::initial_cause(error), None)
    }
    #[cold]
    #[inline(never)]
    fn controller_error(&mut self, stage: Stage, error: L::ControllerError) -> Stop {
        self.fail(stage, L::controller_cause(error), None)
    }
    #[cold]
    #[inline(never)]
    fn frame_fail(&mut self, frame: Frame, cause: ASimple) -> Stop {
        self.frame_fail_wire(L::base(frame), cause)
    }
    fn frame_fail_wire(&mut self, frame: L::Frame, cause: ASimple) -> Stop {
        self.fail(Stage::Output, L::simple(cause), Some(frame))
    }
    fn frame_ledger(&mut self, frame: Frame, error: E) -> Stop {
        self.frame_ledger_wire(L::base(frame), error)
    }
    fn frame_ledger_wire(&mut self, frame: L::Frame, error: E) -> Stop {
        self.frame_fail_wire(frame, ASimple::Ledger { error })
    }
    fn begin(&mut self, frame: Frame, work: u128) -> SmallRun<()> {
        self.begin_wire(L::base(frame), work)
    }
    fn begin_wire(&mut self, frame: L::Frame, work: u128) -> SmallRun<()> {
        #[cfg(test)]
        L::before_work(frame, work, self.progress, self.extra);
        check_cancel(self.cancel).map_err(|e| self.frame_ledger_wire(frame, e))?;
        self.job
            .debit_work(work, self.cancel)
            .map_err(|e| self.frame_ledger_wire(frame, e))?;
        #[cfg(test)]
        L::after_work(frame, work, self.progress, self.extra);
        check_cancel(self.cancel).map_err(|e| self.frame_ledger_wire(frame, e))
    }
    fn line(
        &mut self,
        frame: Frame,
        work: u128,
        encode: impl FnOnce(&mut Line) -> fmt::Result,
    ) -> SmallRun<()> {
        self.line_wire(L::base(frame), work, encode)
    }
    fn line_wire(
        &mut self,
        frame: L::Frame,
        work: u128,
        encode: impl FnOnce(&mut Line) -> fmt::Result,
    ) -> SmallRun<()> {
        self.begin_wire(frame, work)?;
        let mut line = Line::new();
        encode(&mut line).map_err(|_| self.frame_fail_wire(frame, ASimple::OutputFormat))?;
        self.emit_wire(frame, &line)
    }
    fn emit(&mut self, frame: Frame, line: &Line) -> SmallRun<()> {
        self.emit_wire(L::base(frame), line)
    }
    fn emit_wire(&mut self, frame: L::Frame, line: &Line) -> SmallRun<()> {
        let bytes = line.len as u64;
        let mut committed = self.progress;
        let mut extra = self.extra;
        L::progress(
            &mut committed,
            &mut extra,
            frame,
            self.resolved,
            self.last_round.as_ref(),
            bytes,
        )
        .ok_or_else(|| self.frame_fail_wire(frame, ASimple::Invariant))?;
        let next = committed.response_bytes;
        if next > self.options.response_bytes {
            return Err(self.frame_fail_wire(
                frame,
                ASimple::ResponseLimit {
                    need: next,
                    cap: self.options.response_bytes,
                },
            ));
        }
        self.job
            .debit_payload(bytes, self.cancel)
            .map_err(|e| self.frame_ledger_wire(frame, e))?;
        self.progress.response_bytes = next;
        #[cfg(test)]
        L::before_write(frame, bytes, self.progress, self.extra);
        check_cancel(self.cancel).map_err(|e| self.frame_ledger_wire(frame, e))?;
        self.writer
            .write_all(line.bytes())
            .map_err(|_| self.frame_fail_wire(frame, ASimple::OutputIo))?;
        #[cfg(test)]
        L::after_write(frame, bytes, self.progress, self.extra);
        if L::GENERAL {
            check_cancel(self.cancel).map_err(|e| self.frame_ledger_wire(frame, e))?;
        }
        #[cfg(test)]
        L::before_flush(frame, bytes, self.progress, self.extra);
        if L::GENERAL {
            check_cancel(self.cancel).map_err(|e| self.frame_ledger_wire(frame, e))?;
        }
        self.writer
            .flush()
            .map_err(|_| self.frame_fail_wire(frame, ASimple::OutputIo))?;
        self.progress = committed;
        self.extra = extra;
        #[cfg(test)]
        L::after_flush(frame, bytes, self.progress, self.extra);
        check_cancel(self.cancel).map_err(|e| self.frame_ledger_wire(frame, e))
    }
}

fn frame_progress<R: RoundWire>(
    p: &mut AP,
    frame: Frame,
    resolved: Resolved,
    last_round: Option<&R>,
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
                .trial()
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
fn header<L: AdaptiveLane>(
    line: &mut Line,
    structure: &NativeMnaStructureReceiptV1,
    program: &NativeMnaDriveProgramDescriptorV1,
    time_bits: u64,
    policy: L::Policy,
    opts: AOptions,
    resolved: Resolved,
    format: AdaptiveInputFormat,
) -> fmt::Result {
    let src = &structure.source;
    let schema = L::SCHEMA;
    let scope = L::SCOPE;
    write!(
        line,
        "{{\"schema\":{schema},\"kind\":\"header\",\"scope\":\"{scope}\",\"format\":\"{}\",\"nodes\":{},\"devices\":{},\"unknowns\":{},\"observe_start\":{},\"observe_count\":{},\"selection\":\"{}\"",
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
        ",\"initial_time_bits\":\"{time_bits:016x}\",\"end_time_bits\":\"{:016x}\",\"policy\":{{\"minimum_h\":{:.17e},\"initial_h\":{:.17e},\"maximum_h\":{:.17e},\"absolute_v\":{:.17e},\"absolute_a\":{:.17e},\"relative\":{:.17e},\"max_total_attempts\":{},\"max_consecutive_rejections\":{}",
        policy.end_time().to_bits(),
        policy.minimum_h(),
        policy.initial_h(),
        policy.maximum_h(),
        policy.tolerance().absolute_v,
        policy.tolerance().absolute_a,
        policy.tolerance().relative,
        policy.max_total_attempts(),
        policy.max_consecutive_rejections()
    )?;
    policy.append_linear(line)?;
    let n = policy.nonlinear();
    writeln!(
        line,
        ",\"nonlinear\":{{\"direction_profile\":\"{}\",\"tolerance\":{{\"absolute_a\":{:.17e},\"absolute_v\":{:.17e}}},\"scales\":{{\"scale_a\":{:.17e},\"scale_v\":{:.17e}}},\"initial_damping\":{:.17e},\"minimum_damping\":{:.17e},\"max_accepted_iterations\":{},\"max_backtracks_per_direction\":{}}}}},\"lte\":false,\"verified_external\":false}}",
        if L::GENERAL && n.direction_profile == NativeMnaDirectionProfileV1::Unprojected {
            "unprojected"
        } else {
            direction_profile_label(n.direction_profile)?
        },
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
fn round_begin<L: AdaptiveLane>(line: &mut Line, round: u64, r: &L::Round) -> fmt::Result {
    let schema = L::SCHEMA;
    write!(
        line,
        "{{\"schema\":{schema},\"kind\":\"round_begin\",\"round\":{round},\"knot\":"
    )?;
    knot_line(line, r.knot())?;
    line.write_str(",\"cap_time_bits\":")?;
    optional_bits(line, r.cap_time_bits())?;
    line.write_str(",\"nominal_target_bits\":")?;
    optional_bits(line, r.nominal_target_bits())?;
    line.write_str(",\"plan_work\":")?;
    optional_work(line, r.plan())?;
    line.write_str(",\"candidates\":[")?;
    for (i, c) in r.candidates().iter().flatten().enumerate() {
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
    writeln!(line, "],\"trial_present\":{}}}", r.trial().is_some())
}
fn trial_step<L: AdaptiveLane>(
    line: &mut Line,
    round: u64,
    step: u64,
    s: &NativeMnaAdaptiveBeStepSummaryV1,
    diodes: u64,
) -> fmt::Result {
    let schema = L::SCHEMA;
    let role = match step {
        0 => "coarse",
        1 => "midpoint",
        2 => "fine",
        _ => return Err(fmt::Error),
    };
    write!(
        line,
        "{{\"schema\":{schema},\"kind\":\"trial_step\",\"round\":{round},\"step\":{step},\"role\":\"{role}\",\"lineage\":{},\"predecessor\":{},\"step_index\":{},\"time_bits\":\"{:016x}\",\"h_bits\":\"{:016x}\",\"x_owner_id\":",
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
fn round_end<L: AdaptiveLane>(
    line: &mut Line,
    round: u64,
    r: &L::Round,
    p: AP,
    x: L::Extra,
) -> fmt::Result {
    let schema = L::SCHEMA;
    let outcome = match r.outcome().ok_or(fmt::Error)? {
        ControllerOutcome::Accepted => "accepted",
        ControllerOutcome::Rejected => "rejected",
        ControllerOutcome::Stopped(_) => "stopped",
        ControllerOutcome::Finished => "finished",
    };
    write!(
        line,
        "{{\"schema\":{schema},\"kind\":\"round_end\",\"round\":{round},\"outcome\":\"{outcome}\""
    )?;
    status_fields(line, r.status())?;
    line.write_str(",\"counters\":")?;
    counters(line, r.counters())?;
    let t = r.trial();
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
    optional_work(line, r.decision())?;
    write!(
        line,
        ",\"accepted_prefix\":{},\"emitted_prefix\":{}",
        p.accepted_prefix, p.emitted_prefix
    )?;
    L::round_extra(line, x)?;
    line.write_str("}\n")
}
fn state_begin<L: AdaptiveLane>(
    line: &mut Line,
    round: Option<u64>,
    meta: &StateMeta,
    resolved: Resolved,
) -> fmt::Result {
    let schema = L::SCHEMA;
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
        "{{\"schema\":{schema},\"kind\":\"state_begin\",\"ordinal\":{},\"round\":",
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
fn end_line_adaptive<L: AdaptiveLane>(
    line: &mut Line,
    p: AP,
    job: ResourceJobSnapshotV1,
    time_bits: u64,
    x: L::Extra,
) -> fmt::Result {
    let schema = L::SCHEMA;
    let scope = L::SCOPE;
    write!(
        line,
        "{{\"schema\":{schema},\"kind\":\"end\",\"scope\":\"{scope}\""
    )?;
    status_fields(line, p.status)?;
    line.write_str(",\"counters\":")?;
    counters(line, p.controller_counters)?;
    write!(
        line,
        ",\"accepted_prefix\":{},\"emitted_prefix\":{},\"emitted_macros\":{},\"completed_rounds\":{},\"emitted_rounds\":{},\"response_before_end\":{},\"flushed_before_end\":{},\"work_spent\":{},\"payload_before_end\":{},\"peak_resident_bytes\":{},\"time_bits\":\"{time_bits:016x}\"",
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
    )?;
    L::footer_extra(line, x)?;
    line.write_str(",\"lte\":false,\"verified_external\":false}\n")
}

fn emit_state<L: AdaptiveLane>(
    host: &mut Host<'_, '_, L>,
    round: Option<u64>,
    token: &Token<'_>,
    meta: &StateMeta,
    initial_proof: Option<&L::InitialProof>,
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
        |line| state_begin::<L>(line, round, meta, resolved),
    )?;
    if let Some(proof) = initial_proof {
        L::emit_initial_proof(host, meta, proof)?;
    }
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
        observation_prefix(&mut line, L::SCHEMA, ordinal, start, count)
            .map_err(|_| host.frame_fail(frame, ASimple::OutputFormat))?;
        #[allow(clippy::needless_range_loop)] // actual scalar access follows its cancellation hook
        for i in 0..values.len() {
            // The actual scalar read occurs only after the paid chunk
            // and the before-read cancellation boundary.
            let index = start
                .checked_add(i as u64)
                .ok_or_else(|| host.frame_fail(frame, ASimple::Invariant))?;
            #[cfg(test)]
            L::before_read(ordinal, index, host.progress, host.extra);
            check_cancel(host.cancel).map_err(|e| host.frame_ledger(frame, e))?;
            // Read by index after the hook, not through a copied vector.
            let value = values[i];
            #[cfg(test)]
            L::after_read(ordinal, index, value.to_bits(), host.progress, host.extra);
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
            "{{\"schema\":{},\"kind\":\"state_end\",\"ordinal\":{ordinal},\"observe_count\":{}}}",
            L::SCHEMA,
            resolved.count
        )
    })
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn initial_and_project<'j, L: AdaptiveLane>(
    host: &mut Host<'j, '_, L>,
    permit: &mut L::Permit,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    initial_time: f64,
    policy: L::Policy,
) -> SmallRun<(Token<'j>, StateMeta, L::InitialProof)> {
    let (initial, evidence) = L::initial(
        host.job,
        permit,
        structure,
        program,
        guess,
        initial_time,
        policy,
        host.cancel,
    )
    .map_err(|error| host.initial_error(error))?;
    host.progress.accepted_prefix = 1;
    let (meta, proof) = L::project_initial(&initial, &evidence, policy)
        .ok_or_else(|| host.simple(Stage::Initial, ASimple::Invariant, None))?;
    let diodes = meta.physical.diode.map_or(0, |d| d.device_count);
    if diodes > meta.state.source.devices || meta.physical.diode.is_some() != (diodes != 0) {
        return Err(host.simple(Stage::Initial, ASimple::Invariant, None));
    }
    host.resolved.diode_devices = diodes;
    Ok((initial, meta, proof))
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn initial_and_begin<'j, L: AdaptiveLane>(
    host: &mut Host<'j, '_, L>,
    permit: &mut L::Permit,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    initial_time: f64,
    policy: L::Policy,
) -> SmallRun<(L::Cursor<'j>, StateMeta, L::InitialProof)> {
    let (initial, meta, proof) = initial_and_project(
        host,
        permit,
        structure,
        program,
        guess,
        initial_time,
        policy,
    )?;
    let (cursor, _start) = match L::start(
        host.job,
        permit,
        structure,
        program,
        initial,
        policy,
        host.cancel,
    ) {
        Ok(v) => v,
        Err((_original, error)) => return Err(host.controller_error(Stage::Start, error)),
    };
    Ok((cursor, meta, proof))
}
#[inline(never)]
fn advance_and_emit<'j, L: AdaptiveLane>(
    host: &mut Host<'j, '_, L>,
    permit: &mut L::Permit,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    cursor: &mut L::Cursor<'j>,
) -> SmallRun<()> {
    let (round, accepted) = advance_and_record(host, permit, structure, program, cursor)?;
    emit_recorded_round(host, structure, program, cursor, round, accepted)
}
#[inline(never)]
fn advance_and_record<'j, L: AdaptiveLane>(
    host: &mut Host<'j, '_, L>,
    permit: &mut L::Permit,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    cursor: &mut L::Cursor<'j>,
) -> SmallRun<(u64, bool)> {
    let r = match L::advance(host.job, permit, structure, program, cursor, host.cancel) {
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
    let accepted = matches!(r.outcome(), Some(ControllerOutcome::Accepted));
    if accepted {
        host.progress.accepted_prefix = host
            .progress
            .accepted_prefix
            .checked_add(2)
            .ok_or_else(|| host.simple(Stage::Advance, ASimple::Invariant, None))?;
    }
    let expected = r
        .counters()
        .accepted
        .checked_mul(2)
        .and_then(|v| v.checked_add(1));
    if expected != Some(host.progress.accepted_prefix)
        || r.counters() != cursor.counters()
        || r.status() != cursor.status()
        || host.progress.active_round.is_some()
        || host.progress.active_ordinal.is_some()
        || round != host.progress.emitted_rounds
    {
        return Err(host.simple(Stage::Advance, ASimple::Invariant, None));
    }
    host.progress.active_round = Some(round);
    Ok((round, accepted))
}
#[inline(never)]
fn emit_recorded_round<'j, L: AdaptiveLane>(
    host: &mut Host<'j, '_, L>,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    cursor: &L::Cursor<'j>,
    round: u64,
    accepted: bool,
) -> SmallRun<()> {
    let r = host
        .last_round
        .expect("adaptive host missing recorded round");
    let frame = Frame::RoundBegin { round };
    let pair = {
        host.begin(frame, 256)?;
        // The actual pair is checked under the paid round role before any
        // round output. Never create a state from a public copied summary.
        let pair = if accepted {
            let Some(t) = r.trial() else {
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
        round_begin::<L>(&mut line, round, &r)
            .map_err(|_| host.frame_fail(frame, ASimple::OutputFormat))?;
        host.emit(frame, &line)?;
        pair
    };
    if let Some(t) = r.trial() {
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
                |line| trial_step::<L>(line, round, i as u64, s, diodes),
            )?;
            L::emit_trial_proof(
                host,
                &r,
                round,
                i as u64,
                s,
                structure.receipt().source.unknowns,
            )?;
        }
    }
    let p = host.progress;
    let x = host.extra;
    host.line(Frame::RoundEnd { round }, 256, |line| {
        round_end::<L>(line, round, &r, p, x)
    })?;
    if let Some((mm, fm)) = pair {
        let older = cursor
            .older()
            .ok_or_else(|| host.simple(Stage::Advance, ASimple::Invariant, None))?;
        emit_state(host, Some(round), older, &mm, None)?;
        emit_state(host, Some(round), cursor.current(), &fm, None)?;
    }
    Ok(())
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn run_inner_adaptive<'j, L: AdaptiveLane>(
    host: &mut Host<'j, '_, L>,
    permit: &mut L::Permit,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    initial_time: f64,
    policy: L::Policy,
) -> SmallRun<ResourceJobSnapshotV1> {
    let mut cursor = {
        let (cursor, meta, proof) = initial_and_begin(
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
        host.line(
            Frame::Header,
            header_work(res.diode_devices) + if L::GENERAL { 128 } else { 0 },
            |line| {
                header::<L>(
                    line,
                    &sr,
                    &pd,
                    meta.state.time_bits,
                    policy,
                    opts,
                    res,
                    format,
                )
            },
        )?;
        emit_state(host, None, cursor.current(), &meta, Some(&proof))?;
        cursor
    };
    while cursor.status() == ControllerStatus::Ready {
        advance_and_emit(host, permit, structure, program, &mut cursor)?;
    }
    if !L::terminal_extra(host.extra)
        || host.progress.accepted_prefix != host.progress.emitted_prefix
        || host.progress.completed_rounds != host.progress.emitted_rounds
        || host.progress.emitted_macros != cursor.counters().accepted
        || (cursor.status() == ControllerStatus::Finished
            && f64::from_bits(cursor.current().descriptor().state.time_bits) != policy.end_time())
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
    end_line_adaptive::<L>(
        &mut line,
        host.progress,
        actual,
        cursor.current().descriptor().state.time_bits,
        host.extra,
    )
    .map_err(|_| host.frame_fail(frame, ASimple::OutputFormat))?;
    host.emit(frame, &line)?;
    // Snapshot with the genuine pair still live; actual Drop below is
    // separately observable to the caller of the direct host.
    host.job.snapshot().map_err(|e| host.frame_ledger(frame, e))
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
    run_shared::<Legacy>(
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
        format,
    )
}
#[allow(clippy::too_many_arguments)]
pub fn run_native_physics_general_adaptive_observation_v1<'j>(
    job: &'j JobBudgetV1,
    permit: &mut NativePhysicsGeneralAdaptiveObservationPermitV1,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    initial_time: f64,
    policy: GPolicy,
    options: AOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> GRun {
    run_general_adaptive_observation_with_format(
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
pub(super) fn run_general_adaptive_observation_with_format<'j>(
    job: &'j JobBudgetV1,
    permit: &mut NativePhysicsGeneralAdaptiveObservationPermitV1,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    initial_time: f64,
    policy: GPolicy,
    options: AOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
    format: AdaptiveInputFormat,
) -> GRun {
    run_shared::<General>(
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
        format,
    )
}
type SharedRun<L> = Result<<L as AdaptiveLane>::RunReceipt, <L as AdaptiveLane>::Error>;
#[allow(clippy::too_many_arguments)]
fn run_shared<'j, L: AdaptiveLane>(
    job: &'j JobBudgetV1,
    permit: &mut L::Permit,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    initial_time: f64,
    policy: L::Policy,
    options: AOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
    format: AdaptiveInputFormat,
) -> SharedRun<L> {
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
        return Err(L::error(
            Stage::Options,
            L::observe_cause(start, count, src.unknowns),
            None,
            AP::default(),
            L::Extra::default(),
            None,
            job.snapshot().ok(),
        ));
    }
    let mut host = Host::<L> {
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
        extra: L::Extra::default(),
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
        Ok(job) => Ok(L::run_receipt(
            host.resolved.diode_devices,
            host.progress,
            host.extra,
            host.last_round,
            job,
        )),
        Err(Stop) => Err(host.failure.expect("adaptive host missing first failure")),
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

type GInitialResult<'j> = Result<
    (Token<'j>, NativeMnaDrivenGeneralAcceptanceReceiptV1),
    NativeMnaDrivenGeneralAcceptanceErrorV1,
>;
type GBeginResult<'j> = Result<
    (GCursor<'j>, WorkPrepayReceiptV1),
    (Token<'j>, NativeMnaGeneralAdaptiveBeControllerErrorV1),
>;
type GRoundResult = Result<GRound, NativeMnaGeneralAdaptiveBeControllerErrorV1>;
const GH_ARGS: usize = HOST_ARGS - size_of::<Policy>() + size_of::<GPolicy>();
const GH_OUTER: usize = GH_ARGS
    + size_of::<Host<General>>()
    + size_of::<NativeMnaSourceDescriptorV1>()
    + size_of::<[u64; 2]>()
    + size_of::<Resolved>();
const GH_ERROR: usize = HOST_ERROR - size_of::<ACause>() - size_of::<Option<Frame>>() - size_of::<AError>()
        + size_of::<GCause>()
        + size_of::<Option<GFrame>>()
        + size_of::<GError>()
        // Actual moved mapper arguments, separate from retained Host slots.
        + size_of::<Option<GRound>>()
        + size_of::<AP>()
        + size_of::<GeneralExtra>();
const GH_FRAME: usize =
    HOST_FRAME - size_of::<Frame>() - host_max(HOST_LEDGER, size_of::<ContextInner>() + HOST_ERROR)
        + size_of::<GFrame>()
        + size_of::<GeneralExtra>()
        + host_max(HOST_LEDGER, size_of::<ContextInner>() + GH_ERROR);
const GH_HEADER: usize = HEADER_DATA - size_of::<Policy>() + size_of::<GPolicy>();
const GH_ROUND: usize = ROUND_DATA - size_of::<RoundReceipt>() - size_of::<&RoundReceipt>()
    + size_of::<GRound>()
    + size_of::<&GRound>()
    + size_of::<GeneralExtra>()
    + size_of::<&NativeMnaGeneralAdaptiveBeStepProofV1>()
    + size_of::<ProofWire>();
const GH_STATE: usize = EMIT_STATE_DATA + size_of::<Option<&InitialProof>>();
const GH_PROJECT: usize = host_max(
    size_of::<StateMeta>() + size_of::<InitialProof>() + size_of::<ProofWire>(),
    size_of::<Option<(StateMeta, InitialProof)>>(),
);
pub const NATIVE_PHYSICS_GENERAL_ADAPTIVE_OBSERVATION_METADATA_ROLES_V1: [usize; 10] = [
    GH_OUTER + host_roles(NATIVE_MNA_DRIVEN_GENERAL_METADATA_ROLES_V1),
    GH_OUTER + size_of::<ContextInner>() + size_of::<GInitialResult>() + GH_PROJECT + GH_ERROR,
    GH_OUTER
        + size_of::<Token>()
        + size_of::<StateMeta>()
        + size_of::<InitialProof>()
        + host_roles(NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1),
    GH_OUTER
        + size_of::<ContextInner>()
        + size_of::<GBeginResult>()
        + size_of::<StateMeta>()
        + size_of::<InitialProof>()
        + GH_ERROR,
    GH_OUTER
        + size_of::<GCursor>()
        + size_of::<StateMeta>()
        + size_of::<InitialProof>()
        + host_max(GH_HEADER, GH_STATE + size_of::<ProofWire>())
        + GH_FRAME,
    GH_OUTER
        + size_of::<GCursor>()
        + host_roles(NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1),
    GH_OUTER
        + size_of::<GCursor>()
        + size_of::<ContextInner>()
        + size_of::<GRoundResult>()
        + GH_ERROR,
    GH_OUTER + size_of::<GCursor>() + GH_ROUND + GH_FRAME + GH_STATE,
    GH_OUTER + size_of::<GCursor>() + size_of::<ResourceJobSnapshotV1>() + GH_FRAME,
    GH_OUTER
        + size_of::<GCursor>()
        + size_of::<ContextInner>()
        + GH_ERROR
        + host_max(
            size_of::<SharedRun<General>>(),
            host_max(size_of::<GRun>(), size_of::<GRoundResult>()),
        )
        + size_of::<MutexGuard<'static, LedgerState>>()
        + size_of::<PinEntry>()
        + size_of::<OwnerEntry>()
        + size_of::<JobEntry>()
        + size_of::<[u64; 8]>(),
];
pub const NATIVE_PHYSICS_GENERAL_ADAPTIVE_OBSERVATION_METADATA_SHELL_BYTES_V1: u64 = {
    let m = host_max(
        NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1 as usize,
        host_roles(NATIVE_PHYSICS_GENERAL_ADAPTIVE_OBSERVATION_METADATA_ROLES_V1),
    );
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
pub fn quote_native_physics_general_adaptive_observation_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_PHYSICS_GENERAL_ADAPTIVE_OBSERVATION_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_physics_general_adaptive_observation_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<
    (
        ResourceContextV1,
        NativePhysicsGeneralAdaptiveObservationPermitV1,
    ),
    E,
> {
    create_general_adaptive_observation_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_PHYSICS_GENERAL_ADAPTIVE_OBSERVATION_METADATA_SHELL_BYTES_V1,
    )
}
pub(super) fn create_general_adaptive_observation_context_with_shell(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
    shell: u64,
) -> Result<
    (
        ResourceContextV1,
        NativePhysicsGeneralAdaptiveObservationPermitV1,
    ),
    E,
> {
    let (ctx, controller) =
        group_native::create_native_mna_general_adaptive_be_controller_context_with_shell_v1(
            request,
            slots,
            cancel,
            shell.max(NATIVE_PHYSICS_GENERAL_ADAPTIVE_OBSERVATION_METADATA_SHELL_BYTES_V1),
        )?;
    Ok((
        ctx,
        NativePhysicsGeneralAdaptiveObservationPermitV1 { controller },
    ))
}

#[cfg(test)]
#[path = "n6b3_general_host_roles_r.rs"]
mod n6b3_general_host_roles_r;
