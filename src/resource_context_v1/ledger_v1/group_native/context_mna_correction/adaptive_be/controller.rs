//! Resumable adaptive rolling controller. Exactly one explicit, auditable
//! N3a trial per advance; no prediction or alternative numerical engine.
#![allow(clippy::result_large_err)]
use super::*;
mod guarded;
pub use guarded::*;
use guarded::{GuardPhase, NoGuard};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaAdaptiveBeControllerPolicyV1 {
    pub minimum_h: f64,
    pub initial_h: f64,
    pub maximum_h: f64,
    pub end_time: f64,
    pub max_total_attempts: u64,
    pub max_consecutive_rejections: u64,
    pub gmres: GmresPolicyV1,
    pub nonlinear: NativeMnaNonlinearPolicyV1,
    pub tolerance: NativeMnaAdaptiveBeToleranceV1,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaGeneralAdaptiveBeControllerPolicyV1 {
    pub minimum_h: f64,
    pub initial_h: f64,
    pub maximum_h: f64,
    pub end_time: f64,
    pub max_total_attempts: u64,
    pub max_consecutive_rejections: u64,
    pub linear: NativeMnaGeneralLinearPolicyV1,
    pub nonlinear: NativeMnaNonlinearPolicyV1,
    pub tolerance: NativeMnaAdaptiveBeToleranceV1,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeMnaAdaptiveBeControllerCountersV1 {
    pub issued: u64,
    pub completed: u64,
    pub accepted: u64,
    pub rejected: u64,
    pub consecutive_rejections: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaAdaptiveBeControllerCodeV1 {
    InvalidStepBounds,
    InvalidTolerance,
    InvalidEnd,
    InvalidAttemptLimits,
    ProgramExterior,
    MinStep,
    UnrepresentableGrid,
    AttemptLimit,
    RejectLimit,
    LowerFailure,
    DecisionFailure,
    ControllerFailure,
    Invariant,
    InvalidGuardCoordinate,
    InvalidGuardUnit,
    InvalidGuardThreshold,
    GuardCrossing,
    GuardFailure,
    InvalidLocalizationWidth,
    LocalizationLimit,
    LocalizationPlanFailure,
    LocalizationDecisionFailure,
}
use NativeMnaAdaptiveBeControllerCodeV1 as CCode;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NativeMnaAdaptiveBeControllerStatusV1 {
    #[default]
    Ready,
    Finished,
    Stopped(NativeMnaAdaptiveBeControllerCodeV1),
}
use NativeMnaAdaptiveBeControllerStatusV1 as Status;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaAdaptiveBeControllerOutcomeV1 {
    Accepted,
    Rejected,
    Finished,
    Stopped(NativeMnaAdaptiveBeControllerCodeV1),
}
use NativeMnaAdaptiveBeControllerOutcomeV1 as Outcome;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaAdaptiveBeControllerStageV1 {
    Entry,
    Bind,
    Start,
    Plan,
    Grid,
    Trial,
    Decision,
    Knot,
    GuardValidate,
    GuardRead,
    LocalizerValidate,
    LocalizationPlan,
    LocalizationDecision,
}
use NativeMnaAdaptiveBeControllerStageV1 as CStage;
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaAdaptiveBeControllerCauseV1 {
    Input {
        code: CCode,
        raw_bits: Option<u64>,
    },
    Ledger {
        error: ResourceLedgerErrorV1,
    },
    Trial {
        error: NativeMnaAdaptiveBeTrialErrorV1,
    },
    Drive {
        error: NativeMnaDrivePwlErrorV1,
    },
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaGeneralAdaptiveBeControllerCauseV1 {
    Input {
        code: CCode,
        raw_bits: Option<u64>,
    },
    Ledger {
        error: ResourceLedgerErrorV1,
    },
    Trial {
        error: NativeMnaGeneralAdaptiveBeTrialErrorV1,
    },
    Drive {
        error: NativeMnaDrivePwlErrorV1,
    },
}
use NativeMnaAdaptiveBeControllerCauseV1 as CCause;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaAdaptiveBeControllerGridCheckV1 {
    pub target_bits: u64,
    pub grid: Option<NativeMnaAdaptiveBeGridV1>,
    pub code: Option<CCode>,
    pub work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NativeMnaAdaptiveBeControllerAdvanceReceiptV1 {
    pub knot: Option<NativeMnaDriveNextKnotReceiptV1>,
    pub cap_time_bits: Option<u64>,
    pub plan: Option<WorkPrepayReceiptV1>,
    pub nominal_target_bits: Option<u64>,
    pub candidates: [Option<NativeMnaAdaptiveBeControllerGridCheckV1>; 3],
    pub trial: Option<NativeMnaAdaptiveBeTrialReceiptV1>,
    pub decision: Option<WorkPrepayReceiptV1>,
    pub outcome: Option<Outcome>,
    pub counters: NativeMnaAdaptiveBeControllerCountersV1,
    pub status: Status,
}
type CReceipt = NativeMnaAdaptiveBeControllerAdvanceReceiptV1;
#[derive(Debug, PartialEq)]
pub struct NativeMnaAdaptiveBeControllerErrorV1 {
    pub stage: CStage,
    pub cause: CCause,
    pub completed: CReceipt,
    pub active_work: Option<WorkPrepayReceiptV1>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NativeMnaGeneralAdaptiveBeControllerAdvanceReceiptV1 {
    pub knot: Option<NativeMnaDriveNextKnotReceiptV1>,
    pub cap_time_bits: Option<u64>,
    pub plan: Option<WorkPrepayReceiptV1>,
    pub nominal_target_bits: Option<u64>,
    pub candidates: [Option<NativeMnaAdaptiveBeControllerGridCheckV1>; 3],
    pub trial: Option<NativeMnaGeneralAdaptiveBeTrialReceiptV1>,
    pub decision: Option<WorkPrepayReceiptV1>,
    pub outcome: Option<Outcome>,
    pub counters: NativeMnaAdaptiveBeControllerCountersV1,
    pub status: Status,
}
#[derive(Debug, PartialEq)]
pub struct NativeMnaGeneralAdaptiveBeControllerErrorV1 {
    pub stage: CStage,
    pub cause: NativeMnaGeneralAdaptiveBeControllerCauseV1,
    pub completed: NativeMnaGeneralAdaptiveBeControllerAdvanceReceiptV1,
    pub active_work: Option<WorkPrepayReceiptV1>,
}
type CError = NativeMnaAdaptiveBeControllerErrorV1;
type CR<T> = Result<T, CError>;
impl CReceipt {
    #[cold]
    #[inline(never)]
    fn fail(
        &self,
        stage: CStage,
        cause: CCause,
        active_work: Option<WorkPrepayReceiptV1>,
    ) -> CError {
        CError {
            stage,
            cause,
            completed: *self,
            active_work,
        }
    }
    fn update(&mut self, cursor: &NativeMnaAdaptiveBeControllerV1<'_>) {
        self.counters = cursor.counters;
        self.status = cursor.status;
    }
}
// Ordinary phase errors stay compact. A full public nested diagnostic
// is assembled only on the failure path, never multiplied through each
// scalar, work grant, or successful planning Result.
#[derive(Clone, Copy)]
enum SmallCause {
    Input { code: CCode, raw_bits: Option<u64> },
    Ledger { error: ResourceLedgerErrorV1 },
}
fn cinput(code: CCode, raw_bits: Option<u64>) -> SmallCause {
    SmallCause::Input { code, raw_bits }
}
#[derive(Clone, Copy)]
struct PhaseFault {
    stage: CStage,
    cause: SmallCause,
    active_work: Option<WorkPrepayReceiptV1>,
}
impl PhaseFault {
    #[cold]
    #[inline(never)]
    fn public(self, receipt: &CReceipt) -> CError {
        let cause = match self.cause {
            SmallCause::Input { code, raw_bits } => CCause::Input { code, raw_bits },
            SmallCause::Ledger { error } => CCause::Ledger { error },
        };
        receipt.fail(self.stage, cause, self.active_work)
    }
}

#[derive(Debug)]
pub struct NativeMnaAdaptiveBeControllerPermitV1 {
    adaptive: NativeMnaAdaptiveBePermitV1,
}
impl NativeMnaAdaptiveBeControllerPermitV1 {
    pub fn adaptive_mut(&mut self) -> &mut NativeMnaAdaptiveBePermitV1 {
        &mut self.adaptive
    }
    /// Borrow the same genuine PWL authority; no new context or permit.
    pub fn drive_pwl(&self) -> &NativeMnaDrivePwlPermitV1 {
        &self.adaptive.driven.pwl
    }
}
#[derive(Debug)]
pub struct NativeMnaAdaptiveBeControllerV1<'j> {
    current: Token<'j>,
    older: Option<Token<'j>>,
    policy: NativeMnaAdaptiveBeControllerPolicyV1,
    counters: NativeMnaAdaptiveBeControllerCountersV1,
    next_h: f64,
    last_rejected_h: Option<f64>,
    status: Status,
}
impl<'j> NativeMnaAdaptiveBeControllerV1<'j> {
    pub fn current(&self) -> &Token<'j> {
        &self.current
    }
    pub fn older(&self) -> Option<&Token<'j>> {
        self.older.as_ref()
    }
    pub fn status(&self) -> Status {
        self.status
    }
    pub fn counters(&self) -> NativeMnaAdaptiveBeControllerCountersV1 {
        self.counters
    }
    pub fn next_h(&self) -> f64 {
        self.next_h
    }
    pub fn into_states(self) -> (Token<'j>, Option<Token<'j>>) {
        (self.current, self.older)
    }
}
#[derive(Debug)]
pub struct NativeMnaGeneralAdaptiveBeControllerPermitV1 {
    adaptive: NativeMnaGeneralAdaptiveBePermitV1,
}
impl NativeMnaGeneralAdaptiveBeControllerPermitV1 {
    pub fn adaptive_mut(&mut self) -> &mut NativeMnaGeneralAdaptiveBePermitV1 {
        &mut self.adaptive
    }
    /// Borrow the same genuine PWL authority; no new context or permit.
    pub fn drive_pwl(&self) -> &NativeMnaDrivePwlPermitV1 {
        &self.adaptive.driven_ref().pwl
    }
}
#[derive(Debug)]
pub struct NativeMnaGeneralAdaptiveBeControllerV1<'j> {
    current: Token<'j>,
    older: Option<Token<'j>>,
    policy: NativeMnaGeneralAdaptiveBeControllerPolicyV1,
    counters: NativeMnaAdaptiveBeControllerCountersV1,
    next_h: f64,
    last_rejected_h: Option<f64>,
    status: Status,
}
impl<'j> NativeMnaGeneralAdaptiveBeControllerV1<'j> {
    pub fn current(&self) -> &Token<'j> {
        &self.current
    }
    pub fn older(&self) -> Option<&Token<'j>> {
        self.older.as_ref()
    }
    pub fn status(&self) -> Status {
        self.status
    }
    pub fn counters(&self) -> NativeMnaAdaptiveBeControllerCountersV1 {
        self.counters
    }
    pub fn next_h(&self) -> f64 {
        self.next_h
    }
    pub fn into_states(self) -> (Token<'j>, Option<Token<'j>>) {
        (self.current, self.older)
    }
}

type GCReceipt = NativeMnaGeneralAdaptiveBeControllerAdvanceReceiptV1;
type GCError = NativeMnaGeneralAdaptiveBeControllerErrorV1;
type GCCause = NativeMnaGeneralAdaptiveBeControllerCauseV1;
type GCCursor<'j> = NativeMnaGeneralAdaptiveBeControllerV1<'j>;
type GCPolicy = NativeMnaGeneralAdaptiveBeControllerPolicyV1;

trait ControllerPolicy: Copy {
    type Trial: TrialLane + Copy;
    fn minimum_h(&self) -> f64;
    fn initial_h(&self) -> f64;
    fn maximum_h(&self) -> f64;
    fn end_time(&self) -> f64;
    fn max_total_attempts(&self) -> u64;
    fn max_consecutive_rejections(&self) -> u64;
    fn trial_policy(&self) -> <Self::Trial as TrialLane>::Policy;
    fn nonlinear(&self) -> NativeMnaNonlinearPolicyV1;
    fn tolerance(&self) -> NativeMnaAdaptiveBeToleranceV1;
}
macro_rules! policy_fields {
    ($policy:ty, $trial:ty, $lower:ident) => {
        impl ControllerPolicy for $policy {
            type Trial = $trial;
            fn minimum_h(&self) -> f64 {
                self.minimum_h
            }
            fn initial_h(&self) -> f64 {
                self.initial_h
            }
            fn maximum_h(&self) -> f64 {
                self.maximum_h
            }
            fn end_time(&self) -> f64 {
                self.end_time
            }
            fn max_total_attempts(&self) -> u64 {
                self.max_total_attempts
            }
            fn max_consecutive_rejections(&self) -> u64 {
                self.max_consecutive_rejections
            }
            fn trial_policy(&self) -> <Self::Trial as TrialLane>::Policy {
                self.$lower
            }
            fn nonlinear(&self) -> NativeMnaNonlinearPolicyV1 {
                self.nonlinear
            }
            fn tolerance(&self) -> NativeMnaAdaptiveBeToleranceV1 {
                self.tolerance
            }
        }
    };
}
policy_fields!(CPolicy, Receipt, gmres);
policy_fields!(GCPolicy, GeneralReceipt, linear);

trait ControllerReceipt: Default {
    type Trial: TrialLane + Copy;
    type Error;
    fn knot_mut(&mut self) -> &mut Option<NativeMnaDriveNextKnotReceiptV1>;
    fn cap_time_mut(&mut self) -> &mut Option<u64>;
    fn plan_mut(&mut self) -> &mut Option<WorkPrepayReceiptV1>;
    fn nominal_target_mut(&mut self) -> &mut Option<u64>;
    fn candidates(&self) -> &[Option<NativeMnaAdaptiveBeControllerGridCheckV1>; 3];
    fn candidates_mut(&mut self) -> &mut [Option<NativeMnaAdaptiveBeControllerGridCheckV1>; 3];
    fn trial(&self) -> &Option<Self::Trial>;
    fn trial_mut(&mut self) -> &mut Option<Self::Trial>;
    fn decision_mut(&mut self) -> &mut Option<WorkPrepayReceiptV1>;
    fn outcome_mut(&mut self) -> &mut Option<Outcome>;
    fn counters_mut(&mut self) -> &mut NativeMnaAdaptiveBeControllerCountersV1;
    fn status_mut(&mut self) -> &mut Status;
    fn trial_stage(error: &<Self::Trial as TrialLane>::Error) -> Stage;
    fn fail_trial(&self, stage: CStage, error: <Self::Trial as TrialLane>::Error) -> Self::Error;
    fn fail_phase(&self, fault: PhaseFault) -> Self::Error;
    fn fail_drive(&self, error: NativeMnaDrivePwlErrorV1) -> Self::Error;
    fn update_state(&mut self, counters: NativeMnaAdaptiveBeControllerCountersV1, status: Status) {
        *self.counters_mut() = counters;
        *self.status_mut() = status;
    }
    fn trial_common(&self) -> &Receipt {
        // Only used after this very receipt has stored a genuine Ok trial.
        self.trial()
            .as_ref()
            .expect("controller missing actual trial")
            .common()
    }
}
macro_rules! receipt_fields {
    ($r:ty,$trial:ty,$e:ty,$cause:ident) => {
        impl ControllerReceipt for $r {
            type Trial = $trial;
            type Error = $e;
            fn knot_mut(&mut self) -> &mut Option<NativeMnaDriveNextKnotReceiptV1> {
                &mut self.knot
            }
            fn cap_time_mut(&mut self) -> &mut Option<u64> {
                &mut self.cap_time_bits
            }
            fn plan_mut(&mut self) -> &mut Option<WorkPrepayReceiptV1> {
                &mut self.plan
            }
            fn nominal_target_mut(&mut self) -> &mut Option<u64> {
                &mut self.nominal_target_bits
            }
            fn candidates(&self) -> &[Option<NativeMnaAdaptiveBeControllerGridCheckV1>; 3] {
                &self.candidates
            }
            fn candidates_mut(
                &mut self,
            ) -> &mut [Option<NativeMnaAdaptiveBeControllerGridCheckV1>; 3] {
                &mut self.candidates
            }
            fn trial(&self) -> &Option<Self::Trial> {
                &self.trial
            }
            fn trial_mut(&mut self) -> &mut Option<Self::Trial> {
                &mut self.trial
            }
            fn decision_mut(&mut self) -> &mut Option<WorkPrepayReceiptV1> {
                &mut self.decision
            }
            fn outcome_mut(&mut self) -> &mut Option<Outcome> {
                &mut self.outcome
            }
            fn counters_mut(&mut self) -> &mut NativeMnaAdaptiveBeControllerCountersV1 {
                &mut self.counters
            }
            fn status_mut(&mut self) -> &mut Status {
                &mut self.status
            }
            fn trial_stage(error: &<Self::Trial as TrialLane>::Error) -> Stage {
                error.stage
            }
            fn fail_trial(
                &self,
                stage: CStage,
                error: <Self::Trial as TrialLane>::Error,
            ) -> Self::Error {
                self.fail(stage, $cause::Trial { error }, None)
            }
            fn fail_phase(&self, fault: PhaseFault) -> Self::Error {
                let cause = match fault.cause {
                    SmallCause::Input { code, raw_bits } => $cause::Input { code, raw_bits },
                    SmallCause::Ledger { error } => $cause::Ledger { error },
                };
                self.fail(fault.stage, cause, fault.active_work)
            }
            fn fail_drive(&self, error: NativeMnaDrivePwlErrorV1) -> Self::Error {
                self.fail(CStage::Knot, $cause::Drive { error }, None)
            }
        }
    };
}
receipt_fields!(CReceipt, Receipt, CError, CCause);
receipt_fields!(GCReceipt, GeneralReceipt, GCError, GCCause);
impl GCReceipt {
    #[cold]
    #[inline(never)]
    fn fail(
        &self,
        stage: CStage,
        cause: GCCause,
        active_work: Option<WorkPrepayReceiptV1>,
    ) -> GCError {
        GCError {
            stage,
            cause,
            completed: *self,
            active_work,
        }
    }
}
trait ControllerCursor<'j>: Sized {
    type Policy: ControllerPolicy;
    type Receipt: ControllerReceipt<Trial = <Self::Policy as ControllerPolicy>::Trial>;
    fn from_previous(previous: Token<'j>, policy: Self::Policy) -> Self;
    fn policy(&self) -> &Self::Policy;
    fn current(&self) -> &Token<'j>;
    fn current_mut(&mut self) -> &mut Token<'j>;
    fn older_mut(&mut self) -> &mut Option<Token<'j>>;
    fn next_h(&self) -> f64;
    fn next_h_mut(&mut self) -> &mut f64;
    fn last_rejected_h(&self) -> Option<f64>;
    fn last_rejected_h_mut(&mut self) -> &mut Option<f64>;
    fn counters(&self) -> NativeMnaAdaptiveBeControllerCountersV1;
    fn counters_mut(&mut self) -> &mut NativeMnaAdaptiveBeControllerCountersV1;
    fn status(&self) -> Status;
    fn status_mut(&mut self) -> &mut Status;
}
macro_rules! cursor_fields {
    ($cursor:ident,$policy:ty,$r:ty) => {
        impl<'j> ControllerCursor<'j> for $cursor<'j> {
            type Policy = $policy;
            type Receipt = $r;
            fn from_previous(previous: Token<'j>, policy: Self::Policy) -> Self {
                Self {
                    current: previous,
                    older: None,
                    policy,
                    counters: NativeMnaAdaptiveBeControllerCountersV1::default(),
                    next_h: policy.initial_h(),
                    last_rejected_h: None,
                    status: Status::Ready,
                }
            }
            fn policy(&self) -> &Self::Policy {
                &self.policy
            }
            fn current(&self) -> &Token<'j> {
                &self.current
            }
            fn current_mut(&mut self) -> &mut Token<'j> {
                &mut self.current
            }
            fn older_mut(&mut self) -> &mut Option<Token<'j>> {
                &mut self.older
            }
            fn next_h(&self) -> f64 {
                self.next_h
            }
            fn next_h_mut(&mut self) -> &mut f64 {
                &mut self.next_h
            }
            fn last_rejected_h(&self) -> Option<f64> {
                self.last_rejected_h
            }
            fn last_rejected_h_mut(&mut self) -> &mut Option<f64> {
                &mut self.last_rejected_h
            }
            fn counters(&self) -> NativeMnaAdaptiveBeControllerCountersV1 {
                self.counters
            }
            fn counters_mut(&mut self) -> &mut NativeMnaAdaptiveBeControllerCountersV1 {
                &mut self.counters
            }
            fn status(&self) -> Status {
                self.status
            }
            fn status_mut(&mut self) -> &mut Status {
                &mut self.status
            }
        }
    };
}
cursor_fields!(NativeMnaAdaptiveBeControllerV1, CPolicy, CReceipt);
cursor_fields!(NativeMnaGeneralAdaptiveBeControllerV1, GCPolicy, GCReceipt);
type CursorReceipt<'j, C> = <C as ControllerCursor<'j>>::Receipt;
type CursorError<'j, C> = <CursorReceipt<'j, C> as ControllerReceipt>::Error;
type CursorTrial<'j, C> = <CursorReceipt<'j, C> as ControllerReceipt>::Trial;
type CursorTrialError<'j, C> = <CursorTrial<'j, C> as TrialLane>::Error;
type CursorStart<'j, C> = Result<(C, WorkPrepayReceiptV1), (Token<'j>, CursorError<'j, C>)>;
fn update_receipt<'j, C: ControllerCursor<'j>>(receipt: &mut CursorReceipt<'j, C>, cursor: &C) {
    receipt.update_state(cursor.counters(), cursor.status());
}

const START: u64 = 128;
const PLAN: u64 = 64;
const GRID: u64 = 32;
const DECISION: u64 = 64;

fn cauthenticate(
    job: &JobBudgetV1,
    permit: &NativeMnaAdaptiveBeControllerPermitV1,
    structure: &NativeMnaStructureV1<'_>,
    program: &NativeMnaDriveProgramV1<'_, '_>,
    previous: &Token<'_>,
    cancel: &AtomicBool,
    receipt: &CReceipt,
) -> CR<()> {
    cauthenticate_inner(
        job,
        &permit.adaptive.driven,
        structure,
        program,
        previous,
        cancel,
        receipt,
        &Receipt::default(),
    )
}
#[allow(clippy::too_many_arguments)]
fn cauthenticate_inner<R: ControllerReceipt>(
    job: &JobBudgetV1,
    permit: &NativeMnaDrivenPermitV1,
    structure: &NativeMnaStructureV1<'_>,
    program: &NativeMnaDriveProgramV1<'_, '_>,
    previous: &Token<'_>,
    cancel: &AtomicBool,
    receipt: &R,
    empty_trial: &R::Trial,
) -> Result<(), R::Error> {
    match super::authenticate::<R::Trial>(job, permit, structure, program, previous, cancel) {
        Ok(()) => Ok(()),
        Err(fault) => {
            let error = fault.project(empty_trial);
            let stage = if R::trial_stage(&error) == Stage::Entry {
                CStage::Entry
            } else {
                CStage::Bind
            };
            Err(receipt.fail_trial(stage, error))
        }
    }
}

// Each phase is its own exact-cost pool. The computation occurs after
// actual charge and cancellation, and evidence is published only after seal.
#[allow(clippy::too_many_arguments)]
fn paid<T>(
    job: &JobBudgetV1,
    cancel: &AtomicBool,
    stage: CStage,
    index: Option<u64>,
    cost: u64,
    compute: impl FnOnce() -> Result<T, SmallCause>,
) -> Result<(T, WorkPrepayReceiptV1), PhaseFault> {
    let mut work = WorkPrepayV1::with_ceiling(job, cancel, u128::from(cost));
    #[cfg(test)]
    checkpoint(TestPoint::MnaAdaptiveBeControllerBeforeAction { stage, index, cost });
    work.charge(cost).map_err(|error| PhaseFault {
        stage,
        cause: SmallCause::Ledger { error },
        active_work: Some(work.receipt()),
    })?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaAdaptiveBeControllerAfterAction {
        stage,
        index,
        cost,
        work: work.receipt(),
    });
    check_cancel(cancel).map_err(|error| PhaseFault {
        stage,
        cause: SmallCause::Ledger { error },
        active_work: Some(work.receipt()),
    })?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaAdaptiveBeControllerBeforeData { stage, index, cost });
    #[cfg(not(test))]
    let _ = index;
    check_cancel(cancel).map_err(|error| PhaseFault {
        stage,
        cause: SmallCause::Ledger { error },
        active_work: Some(work.receipt()),
    })?;
    let result = compute().map_err(|cause| PhaseFault {
        stage,
        cause,
        active_work: Some(work.receipt()),
    })?;
    let before = work.receipt();
    #[cfg(test)]
    checkpoint(TestPoint::MnaAdaptiveBeControllerBeforeSeal { stage });
    let authorized = work.seal().map_err(|error| PhaseFault {
        stage,
        cause: SmallCause::Ledger { error },
        active_work: Some(before),
    })?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaAdaptiveBeControllerAfterSeal {
        stage,
        work: authorized,
    });
    check_cancel(cancel).map_err(|error| PhaseFault {
        stage,
        cause: SmallCause::Ledger { error },
        active_work: Some(authorized),
    })?;
    Ok((result, authorized))
}
fn validate_start<P: ControllerPolicy>(
    previous: &Token<'_>,
    program: &NativeMnaDriveProgramV1<'_, '_>,
    policy: P,
) -> Result<(), SmallCause> {
    for h in [policy.minimum_h(), policy.initial_h(), policy.maximum_h()] {
        if !h.is_finite() || h <= 0. {
            return Err(cinput(CCode::InvalidStepBounds, Some(h.to_bits())));
        }
    }
    if policy.initial_h() < policy.minimum_h() || policy.initial_h() > policy.maximum_h() {
        return Err(cinput(
            CCode::InvalidStepBounds,
            Some(policy.initial_h().to_bits()),
        ));
    }
    let time = f64::from_bits(previous.state.descriptor.time_bits);
    if !policy.end_time().is_finite() || policy.end_time() <= time {
        return Err(cinput(CCode::InvalidEnd, Some(policy.end_time().to_bits())));
    }
    if policy.max_total_attempts() == 0 || policy.max_consecutive_rejections() == 0 {
        return Err(cinput(CCode::InvalidAttemptLimits, Some(0)));
    }
    for (i, v) in [
        policy.tolerance().absolute_v,
        policy.tolerance().absolute_a,
        policy.tolerance().relative,
    ]
    .into_iter()
    .enumerate()
    {
        if !v.is_finite() || (i < 2 && v <= 0.) || (i == 2 && v < 0.) {
            return Err(cinput(CCode::InvalidTolerance, Some(v.to_bits())));
        }
    }
    let times = program.times();
    let (&first, &last) = times
        .first()
        .zip(times.last())
        .ok_or_else(|| cinput(CCode::Invariant, None))?;
    if time < first || time > last {
        return Err(cinput(CCode::ProgramExterior, Some(time.to_bits())));
    }
    if policy.end_time() < first || policy.end_time() > last {
        return Err(cinput(
            CCode::ProgramExterior,
            Some(policy.end_time().to_bits()),
        ));
    }
    Ok(())
}

type StartResult<'j> =
    Result<(NativeMnaAdaptiveBeControllerV1<'j>, WorkPrepayReceiptV1), (Token<'j>, CError)>;
impl JobBudgetV1 {
    pub fn begin_native_mna_adaptive_be_controller_v1<'j>(
        &'j self,
        permit: &mut NativeMnaAdaptiveBeControllerPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: Token<'j>,
        policy: NativeMnaAdaptiveBeControllerPolicyV1,
        cancel: &AtomicBool,
    ) -> StartResult<'j> {
        let receipt = CReceipt::default();
        if let Err(error) = cauthenticate(
            self, permit, structure, program, &previous, cancel, &receipt,
        ) {
            return Err((previous, error));
        }
        self.start_adaptive_authenticated(program, previous, policy, cancel, &receipt)
    }

    // Existing guarded and localizer entry paths borrow this same Start.
    fn start_adaptive_authenticated<'j>(
        &'j self,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: Token<'j>,
        policy: CPolicy,
        cancel: &AtomicBool,
        receipt: &CReceipt,
    ) -> StartResult<'j> {
        self.start_controller_authenticated::<CCursor<'j>>(
            program, previous, policy, cancel, receipt,
        )
    }

    pub fn begin_native_mna_general_adaptive_be_controller_v1<'j>(
        &'j self,
        permit: &mut NativeMnaGeneralAdaptiveBeControllerPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: Token<'j>,
        policy: NativeMnaGeneralAdaptiveBeControllerPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<
        (
            NativeMnaGeneralAdaptiveBeControllerV1<'j>,
            WorkPrepayReceiptV1,
        ),
        (Token<'j>, NativeMnaGeneralAdaptiveBeControllerErrorV1),
    > {
        let receipt = GCReceipt::default();
        if let Err(error) = cauthenticate_inner(
            self,
            permit.adaptive.driven_ref(),
            structure,
            program,
            &previous,
            cancel,
            &receipt,
            &GeneralReceipt::new(policy.linear),
        ) {
            return Err((previous, error));
        }
        self.start_controller_authenticated::<GCCursor<'j>>(
            program, previous, policy, cancel, &receipt,
        )
    }

    #[inline(never)]
    fn start_controller_authenticated<'j, C: ControllerCursor<'j>>(
        &'j self,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: Token<'j>,
        policy: C::Policy,
        cancel: &AtomicBool,
        receipt: &CursorReceipt<'j, C>,
    ) -> CursorStart<'j, C> {
        match paid(self, cancel, CStage::Start, None, START, || {
            validate_start(&previous, program, policy)
        }) {
            Ok(((), work)) => Ok((C::from_previous(previous, policy), work)),
            Err(error) => Err((previous, receipt.fail_phase(error))),
        }
    }
}

#[derive(Clone, Copy)]
enum TargetPlan {
    Stop(CCode),
    Choose(f64),
}
fn plan_target<'j, C: ControllerCursor<'j>>(
    cursor: &C,
    next: f64,
    local_cap: Option<f64>,
) -> (f64, TargetPlan) {
    // Numeric equality selects the actual authored knot word, including
    // its signed zero, rather than manufacturing the policy endpoint bits.
    let mut cap = if next <= cursor.policy().end_time() {
        next
    } else {
        cursor.policy().end_time()
    };
    if let Some(extra) = local_cap
        && extra < cap
    {
        cap = extra;
    }
    if cursor.counters().issued >= cursor.policy().max_total_attempts() {
        return (cap, TargetPlan::Stop(CCode::AttemptLimit));
    }
    let time = f64::from_bits(cursor.current().state.descriptor.time_bits);
    let remaining = cap - time;
    if remaining < cursor.policy().minimum_h() {
        return (cap, TargetPlan::Stop(CCode::MinStep));
    }
    let proposed = time + cursor.next_h();
    let mut nominal = if remaining <= cursor.next_h() || proposed >= cap {
        cap
    } else {
        proposed
    };
    if nominal <= time {
        nominal = time.next_up();
    }
    (cap, TargetPlan::Choose(nominal))
}
fn check_grid<'j, C: ControllerCursor<'j>>(
    cursor: &C,
    target: f64,
) -> Result<NativeMnaAdaptiveBeGridV1, CCode> {
    let d = &cursor.current().state.descriptor;
    let h = target - f64::from_bits(d.time_bits);
    if h < cursor.policy().minimum_h() {
        return Err(CCode::MinStep);
    }
    if !h.is_finite()
        || h > cursor.policy().maximum_h()
        || cursor.last_rejected_h().is_some_and(|last| h >= last)
    {
        return Err(CCode::UnrepresentableGrid);
    }
    super::grid_geometry(d.time_bits, target).map_err(|_| CCode::UnrepresentableGrid)
}
fn stop<'j, C: ControllerCursor<'j>>(
    cursor: &mut C,
    receipt: &mut CursorReceipt<'j, C>,
    code: CCode,
) {
    *cursor.status_mut() = Status::Stopped(code);
    *receipt.outcome_mut() = Some(Outcome::Stopped(code));
    update_receipt(receipt, cursor);
}
struct ControllerStop;
type ControllerSmall<T> = Result<T, ControllerStop>;
#[cold]
#[inline(never)]
fn record_error<Err>(slot: &mut Option<Err>, error: Err) -> ControllerStop {
    debug_assert!(slot.is_none());
    *slot = Some(error);
    ControllerStop
}
#[cold]
#[inline(never)]
fn record_phase<'j, C: ControllerCursor<'j>>(
    slot: &mut Option<CursorError<'j, C>>,
    receipt: &mut CursorReceipt<'j, C>,
    cursor: &mut C,
    fault: PhaseFault,
    code: CCode,
) -> ControllerStop {
    *cursor.status_mut() = Status::Stopped(code);
    update_receipt(receipt, cursor);
    record_error(slot, receipt.fail_phase(fault))
}
#[cold]
#[inline(never)]
fn record_trial<'j, C: ControllerCursor<'j>>(
    slot: &mut Option<CursorError<'j, C>>,
    receipt: &mut CursorReceipt<'j, C>,
    cursor: &mut C,
    error: CursorTrialError<'j, C>,
) -> ControllerStop {
    *cursor.status_mut() = Status::Stopped(CCode::LowerFailure);
    update_receipt(receipt, cursor);
    record_error(slot, receipt.fail_trial(CStage::Trial, error))
}
#[cold]
#[inline(never)]
fn record_drive<'j, C: ControllerCursor<'j>>(
    slot: &mut Option<CursorError<'j, C>>,
    receipt: &mut CursorReceipt<'j, C>,
    cursor: &mut C,
    error: NativeMnaDrivePwlErrorV1,
) -> ControllerStop {
    *cursor.status_mut() = Status::Stopped(CCode::ControllerFailure);
    update_receipt(receipt, cursor);
    record_error(slot, receipt.fail_drive(error))
}
#[derive(Clone, Copy)]
struct Choice {
    next_h: f64,
    last_rejected_h: Option<f64>,
    status: Status,
    counters: NativeMnaAdaptiveBeControllerCountersV1,
    outcome: Outcome,
}
// Apply the already-sealed actual decision before the crossed private pair
// is consumed. No admission, numerical work or fallible operation follows.
#[inline(always)]
fn apply_choice<'j, C: ControllerCursor<'j>>(
    cursor: &mut C,
    receipt: &mut CursorReceipt<'j, C>,
    choice: Choice,
) {
    *cursor.next_h_mut() = choice.next_h;
    *cursor.last_rejected_h_mut() = choice.last_rejected_h;
    *cursor.status_mut() = choice.status;
    *cursor.counters_mut() = choice.counters;
    *receipt.outcome_mut() = Some(choice.outcome);
    update_receipt(receipt, cursor);
}
// Every persistent counter is checked even though the opaque controller's
// issued limit and completed-prefix invariants already bound it.
fn increment_count(count: u64) -> Result<u64, SmallCause> {
    count
        .checked_add(1)
        .ok_or_else(|| cinput(CCode::Invariant, None))
}
fn decide<'j, C: ControllerCursor<'j>>(
    cursor: &C,
    grid: NativeMnaAdaptiveBeGridV1,
    trial: &NativeMnaAdaptiveBeTrialReceiptV1,
    accepted: bool,
) -> Result<Choice, SmallCause> {
    let h = f64::from_bits(grid.full_h_bits);
    let mut counters = cursor.counters();
    let (next_h, last_rejected_h, status, outcome) = if accepted {
        let w = trial.worst.ok_or_else(|| cinput(CCode::Invariant, None))?;
        let grow = compare_merit_ratios(
            f64::from_bits(w.difference_upper_bits),
            f64::from_bits(w.threshold_lower_bits),
            1.,
            4.,
        )
        .ok_or_else(|| cinput(CCode::Invariant, None))?
        .is_le();
        let next = if grow {
            if h <= f64::MAX / 2. {
                (h * 2.).min(cursor.policy().maximum_h())
            } else {
                cursor.policy().maximum_h()
            }
        } else {
            h
        };
        counters.accepted = increment_count(counters.accepted)?;
        counters.consecutive_rejections = 0;
        let status = if f64::from_bits(grid.target_time_bits) == cursor.policy().end_time() {
            Status::Finished
        } else if counters.issued >= cursor.policy().max_total_attempts() {
            Status::Stopped(CCode::AttemptLimit)
        } else {
            Status::Ready
        };
        (next, None, status, Outcome::Accepted)
    } else {
        let next = (h * 0.5).max(cursor.policy().minimum_h());
        counters.rejected = increment_count(counters.rejected)?;
        counters.consecutive_rejections = increment_count(counters.consecutive_rejections)?;
        let status = if next >= h {
            Status::Stopped(CCode::MinStep)
        } else if counters.consecutive_rejections >= cursor.policy().max_consecutive_rejections() {
            Status::Stopped(CCode::RejectLimit)
        } else if counters.issued >= cursor.policy().max_total_attempts() {
            Status::Stopped(CCode::AttemptLimit)
        } else {
            Status::Ready
        };
        (next, Some(h), status, Outcome::Rejected)
    };
    Ok(Choice {
        next_h,
        last_rejected_h,
        status,
        counters,
        outcome,
    })
}
impl JobBudgetV1 {
    pub fn advance_native_mna_adaptive_be_controller_v1<'j>(
        &'j self,
        permit: &mut NativeMnaAdaptiveBeControllerPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        cursor: &mut NativeMnaAdaptiveBeControllerV1<'j>,
        cancel: &AtomicBool,
    ) -> CR<CReceipt> {
        let mut receipt = CReceipt::default();
        receipt.update(cursor);
        let mut failure = None;
        match self.advance_adaptive_inner(
            permit,
            structure,
            program,
            cursor,
            cancel,
            &mut receipt,
            &mut failure,
            &mut NoGuard,
        ) {
            Ok(()) => Ok(receipt),
            Err(ControllerStop) => Err(failure
                .take()
                .expect("adaptive controller missing first failure")),
        }
    }
    pub fn advance_native_mna_general_adaptive_be_controller_v1<'j>(
        &'j self,
        permit: &mut NativeMnaGeneralAdaptiveBeControllerPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        cursor: &mut NativeMnaGeneralAdaptiveBeControllerV1<'j>,
        cancel: &AtomicBool,
    ) -> Result<
        NativeMnaGeneralAdaptiveBeControllerAdvanceReceiptV1,
        NativeMnaGeneralAdaptiveBeControllerErrorV1,
    > {
        let mut receipt = GCReceipt::default();
        update_receipt(&mut receipt, cursor);
        let mut failure = None;
        match self.advance_controller_inner(
            permit.adaptive.driven_mut(),
            structure,
            program,
            cursor,
            cancel,
            &mut receipt,
            &mut failure,
            &mut NoGuard,
        ) {
            Ok(()) => Ok(receipt),
            Err(ControllerStop) => Err(failure
                .take()
                .expect("adaptive controller missing first failure")),
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn advance_adaptive_inner<'j, G: GuardPhase<'j>>(
        &'j self,
        permit: &mut NativeMnaAdaptiveBeControllerPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        cursor: &mut CCursor<'j>,
        cancel: &AtomicBool,
        receipt: &mut CReceipt,
        failure: &mut Option<CError>,
        guard: &mut G,
    ) -> ControllerSmall<()> {
        self.advance_controller_inner(
            &mut permit.adaptive.driven,
            structure,
            program,
            cursor,
            cancel,
            receipt,
            failure,
            guard,
        )
    }
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn advance_controller_inner<'j, C: ControllerCursor<'j>, G: GuardPhase<'j, C>>(
        &'j self,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        cursor: &mut C,
        cancel: &AtomicBool,
        receipt: &mut CursorReceipt<'j, C>,
        failure: &mut Option<CursorError<'j, C>>,
        guard: &mut G,
    ) -> ControllerSmall<()> {
        cauthenticate_inner(
            self,
            permit,
            structure,
            program,
            cursor.current(),
            cancel,
            receipt,
            &CursorTrial::<'j, C>::new(cursor.policy().trial_policy()),
        )
        .map_err(|error| record_error(failure, error))?;
        // Only the opaque localizer can supply a paid plan or rearm a
        // retained crossing. Ordinary phases are compile-time no-ops.
        if !guard
            .after_auth(self, cursor, cancel)
            .map_err(|fault| record_error(failure, receipt.fail_phase(fault)))?
        {
            return Ok(());
        }
        update_receipt(receipt, cursor);
        match cursor.status() {
            Status::Ready => {}
            Status::Finished => {
                *receipt.outcome_mut() = Some(Outcome::Finished);
                return Ok(());
            }
            Status::Stopped(code) => {
                *receipt.outcome_mut() = Some(Outcome::Stopped(code));
                return Ok(());
            }
        }
        // Ready is authenticated above. This is one actual shared PWL
        // time lookup, not a row sample or a second numerical trial.
        let knot = self
            .next_native_mna_drive_knot_v1(
                &permit.pwl,
                program,
                f64::from_bits(cursor.current().state.descriptor.time_bits),
                cancel,
            )
            .map_err(|error| record_drive(failure, receipt, cursor, error))?;
        *receipt.knot_mut() = Some(knot);
        let Some(next) = knot.next else {
            // A genuine ready cursor has current < end <= final authored
            // knot by Start. None here is therefore a typed invariant stop.
            return Err(record_phase(
                failure,
                receipt,
                cursor,
                PhaseFault {
                    stage: CStage::Knot,
                    cause: cinput(CCode::Invariant, None),
                    active_work: None,
                },
                CCode::ControllerFailure,
            ));
        };
        let ((cap, plan), work) = paid(self, cancel, CStage::Plan, None, PLAN, || {
            Ok(plan_target(
                cursor,
                f64::from_bits(next.time_bits),
                guard.extra_cap(),
            ))
        })
        .map_err(|e| record_phase(failure, receipt, cursor, e, CCode::ControllerFailure))?;
        *receipt.plan_mut() = Some(work);
        *receipt.cap_time_mut() = Some(cap.to_bits());
        let nominal = match plan {
            TargetPlan::Stop(code) => {
                stop(cursor, receipt, code);
                return Ok(());
            }
            TargetPlan::Choose(nominal) => nominal,
        };
        *receipt.nominal_target_mut() = Some(nominal.to_bits());
        let time = f64::from_bits(cursor.current().state.descriptor.time_bits);
        let mut chosen = None;
        let mut checked = 0;
        for candidate in [nominal, nominal.next_down(), nominal.next_up()] {
            if !candidate.is_finite()
                || candidate <= time
                || candidate > cap
                || receipt
                    .candidates()
                    .iter()
                    .flatten()
                    .any(|c| f64::from_bits(c.target_bits) == candidate)
            {
                continue;
            }
            let (grid, work) = paid(
                self,
                cancel,
                CStage::Grid,
                Some(checked as u64),
                GRID,
                || Ok(check_grid(cursor, candidate)),
            )
            .map_err(|e| record_phase(failure, receipt, cursor, e, CCode::ControllerFailure))?;
            receipt.candidates_mut()[checked] = Some(NativeMnaAdaptiveBeControllerGridCheckV1 {
                target_bits: candidate.to_bits(),
                grid: grid.ok(),
                code: grid.err(),
                work,
            });
            checked += 1;
            if let Ok(grid) = grid {
                chosen = Some(grid);
                break;
            }
        }
        let Some(grid) = chosen else {
            stop(cursor, receipt, CCode::UnrepresentableGrid);
            return Ok(());
        };
        // The only lower attempt. The issued counter is updated before the
        // real invocation; no later failure can pretend it did not occur.
        cursor.counters_mut().issued =
            increment_count(cursor.counters().issued).map_err(|cause| {
                record_phase(
                    failure,
                    receipt,
                    cursor,
                    PhaseFault {
                        stage: CStage::Trial,
                        cause,
                        active_work: None,
                    },
                    CCode::ControllerFailure,
                )
            })?;
        update_receipt(receipt, cursor);
        let (outcome, trial) = match self.trial_adaptive_be_inner::<CursorTrial<'j, C>>(
            permit,
            structure,
            program,
            cursor.current(),
            f64::from_bits(grid.target_time_bits),
            cursor.policy().trial_policy(),
            cursor.policy().nonlinear(),
            cursor.policy().tolerance(),
            cancel,
        ) {
            Ok(v) => v,
            Err(error) => {
                return Err(record_trial(failure, receipt, cursor, error));
            }
        };
        *receipt.trial_mut() = Some(trial);
        cursor.counters_mut().completed =
            increment_count(cursor.counters().completed).map_err(|cause| {
                record_phase(
                    failure,
                    receipt,
                    cursor,
                    PhaseFault {
                        stage: CStage::Decision,
                        cause,
                        active_work: None,
                    },
                    CCode::DecisionFailure,
                )
            })?;
        update_receipt(receipt, cursor);
        let accepted = matches!(&outcome, NativeMnaAdaptiveBeOutcomeV1::Accepted { .. });
        // Inspect the actual private accepted pair before any cursor transfer.
        // The ordinary phase is zero-sized and does not read or charge.
        let crossed = match &outcome {
            NativeMnaAdaptiveBeOutcomeV1::Accepted {
                midpoint,
                final_state,
            } => guard
                .check(
                    self,
                    cursor.current(),
                    midpoint,
                    final_state,
                    receipt.trial_common(),
                    cancel,
                )
                .map_err(|e| record_phase(failure, receipt, cursor, e, CCode::GuardFailure))?,
            NativeMnaAdaptiveBeOutcomeV1::Rejected => false,
        };
        if accepted {
            guard
                .before_decision(self, cursor, receipt.trial_common(), crossed, cancel)
                .map_err(|e| {
                    record_phase(
                        failure,
                        receipt,
                        cursor,
                        e,
                        CCode::LocalizationDecisionFailure,
                    )
                })?;
        }
        let (choice, work) = paid(self, cancel, CStage::Decision, None, DECISION, || {
            if crossed {
                Ok(Choice {
                    next_h: cursor.next_h(),
                    last_rejected_h: cursor.last_rejected_h(),
                    status: Status::Stopped(CCode::GuardCrossing),
                    counters: cursor.counters(),
                    outcome: Outcome::Stopped(CCode::GuardCrossing),
                })
            } else {
                decide(cursor, grid, receipt.trial_common(), accepted)
            }
        })
        .map_err(|e| record_phase(failure, receipt, cursor, e, CCode::DecisionFailure))?;
        *receipt.decision_mut() = Some(work);
        if crossed {
            apply_choice(cursor, receipt, choice);
            if let NativeMnaAdaptiveBeOutcomeV1::Accepted {
                midpoint,
                final_state,
            } = outcome
            {
                // The ordinary phase drops both at the original commit
                // boundary. Only the dedicated endpoint phase may retain
                // the genuine already-checked private accepted pair.
                guard.retain_crossed_pair(midpoint, final_state);
            }
            return Ok(());
        }
        if let NativeMnaAdaptiveBeOutcomeV1::Accepted {
            midpoint,
            final_state,
        } = outcome
        {
            let old_current = std::mem::replace(cursor.current_mut(), final_state);
            let old_older = cursor.older_mut().replace(midpoint);
            drop(old_current);
            drop(old_older);
        }
        apply_choice(cursor, receipt, choice);
        Ok(())
    }
}

// Explicit inline lifetime roles; not a stack/RSS estimate. The cursor
// retains the two actual history tokens. Nested N3a already includes its
// ContextInner, so the controller adds only its own simultaneously live
// cursor, arguments, and evidence in that role.
type CCursor<'j> = NativeMnaAdaptiveBeControllerV1<'j>;
type CPolicy = NativeMnaAdaptiveBeControllerPolicyV1;
type LowerTrial<'j> =
    Result<(NativeMnaAdaptiveBeOutcomeV1<'j>, Receipt), NativeMnaAdaptiveBeTrialErrorV1>;
const COMMON_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut NativeMnaAdaptiveBeControllerPermitV1>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&NativeMnaDriveProgramV1>()
    + size_of::<&AtomicBool>();
const START_OUTER: usize =
    COMMON_ARGS + size_of::<Token>() + size_of::<CPolicy>() + size_of::<CReceipt>();
const ADV_OUTER: usize = COMMON_ARGS
    + size_of::<&mut CCursor>()
    + size_of::<CCursor>()
    + size_of::<CReceipt>()
    + size_of::<Option<CError>>()
    + size_of::<TargetPlan>()
    + size_of::<NativeMnaDriveKnotV1>()
    + size_of::<f64>() // actual cap
    + size_of::<[f64; 3]>()
    + size_of::<std::array::IntoIter<f64, 3>>()
    + size_of::<[f64; 4]>()
    + size_of::<usize>()
    + size_of::<Option<NativeMnaAdaptiveBeGridV1>>();
const MAP_ERROR: usize = size_of::<&CReceipt>()
    + size_of::<CStage>()
    + size_of::<CCause>()
    + size_of::<Option<WorkPrepayReceiptV1>>()
    + size_of::<CError>();
const AUTH_MAP: usize = size_of::<ContextInner>()
    + size_of::<Receipt>()
    + size_of::<NativeMnaAdaptiveBeTrialErrorV1>()
    + size_of::<&Token>()
    + size_of::<&CReceipt>()
    + size_of::<&NativeMnaAdaptiveBePermitV1>()
    + MAP_ERROR;
const C_AUTH: usize = max_role(NATIVE_MNA_ADAPTIVE_BE_METADATA_ROLES_V1[0], AUTH_MAP);
const METER_COMMON: usize = size_of::<ContextInner>()
    + size_of::<WorkPrepayV1>()
    + size_of::<&mut WorkPrepayV1>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + size_of::<&CReceipt>()
    + size_of::<CStage>()
    + size_of::<Option<u64>>()
    + size_of::<u64>()
    + 2 * size_of::<WorkPrepayReceiptV1>();
const METER: usize = METER_COMMON
    + max_role(
        size_of::<MutexGuard<'static, LedgerState>>()
            + size_of::<ResolvedResourcePolicyV1>()
            + 2 * size_of::<JobEntry>()
            + 2 * size_of::<E>()
            + size_of::<[u128; 12]>()
            + size_of::<[usize; 16]>(),
        size_of::<PhaseFault>() + size_of::<SmallCause>(),
    );
const START_DATA: usize = size_of::<&Token>()
    + size_of::<&NativeMnaDriveProgramV1>()
    + size_of::<CPolicy>()
    + size_of::<&[f64]>()
    + size_of::<[f64; 6]>()
    + size_of::<std::array::IntoIter<f64, 3>>()
    + size_of::<usize>()
    + size_of::<Option<(&f64, &f64)>>()
    + size_of::<Result<(), SmallCause>>();
const PLAN_DATA: usize = size_of::<&CCursor>()
    + size_of::<[f64; 4]>()
    + size_of::<f64>()
    + size_of::<Result<(f64, TargetPlan), SmallCause>>();
const GRID_DATA: usize = size_of::<&CCursor>()
    + size_of::<f64>()
    + size_of::<&NativeMnaAcceptedStateDescriptorV1>()
    + size_of::<[f64; 8]>()
    + size_of::<Result<Result<NativeMnaAdaptiveBeGridV1, CCode>, SmallCause>>()
    + size_of::<NativeMnaAdaptiveBeControllerGridCheckV1>();
const DECISION_DATA: usize = size_of::<&CCursor>()
    + size_of::<NativeMnaAdaptiveBeGridV1>()
    + size_of::<&Receipt>()
    + size_of::<bool>()
    + size_of::<NativeMnaAdaptiveBeWitnessV1>()
    + size_of::<NativeMnaAdaptiveBeControllerCountersV1>()
    + size_of::<[f64; 4]>()
    + size_of::<Result<Choice, SmallCause>>()
    + size_of::<[u128; 4]>();
pub const NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1: [usize; 13] = [
    START_OUTER + C_AUTH,
    START_OUTER + START_DATA + METER,
    START_OUTER + size_of::<StartResult>() + size_of::<ContextInner>(),
    ADV_OUTER + C_AUTH,
    ADV_OUTER
        + size_of::<&NativeMnaDrivePwlPermitV1>()
        + max_roles(NATIVE_MNA_DRIVE_NEXT_KNOT_METADATA_ROLES_V1),
    ADV_OUTER
        + size_of::<ContextInner>()
        + size_of::<Result<NativeMnaDriveNextKnotReceiptV1, NativeMnaDrivePwlErrorV1>>()
        + MAP_ERROR,
    ADV_OUTER + size_of::<ContextInner>() + size_of::<PhaseFault>() + MAP_ERROR,
    ADV_OUTER + PLAN_DATA + METER,
    ADV_OUTER + GRID_DATA + METER,
    ADV_OUTER + max_roles(NATIVE_MNA_ADAPTIVE_BE_METADATA_ROLES_V1),
    ADV_OUTER + size_of::<ContextInner>() + size_of::<LowerTrial>() + MAP_ERROR,
    ADV_OUTER
        + size_of::<NativeMnaAdaptiveBeOutcomeV1>()
        + size_of::<Receipt>()
        + DECISION_DATA
        + METER,
    ADV_OUTER
        + size_of::<ContextInner>()
        + size_of::<Choice>()
        + size_of::<Receipt>()
        + max_role(
            size_of::<NativeMnaAdaptiveBeOutcomeV1>(),
            size_of::<Token>() + size_of::<Option<Token>>(),
        )
        + NORMAL_PIN_CLEANUP
        + max_role(size_of::<CR<CReceipt>>(), MAP_ERROR),
];
pub const NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1: u64 = {
    let m = max_role(
        NATIVE_MNA_ADAPTIVE_BE_METADATA_SHELL_BYTES_V1 as usize,
        max_roles(NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1),
    );
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
pub fn quote_native_mna_adaptive_be_controller_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_adaptive_be_controller_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaAdaptiveBeControllerPermitV1), E> {
    create_native_mna_adaptive_be_controller_context_with_shell_v1(
        request,
        slots,
        cancel,
        NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1,
    )
}
pub(crate) fn create_native_mna_adaptive_be_controller_context_with_shell_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
    shell: u64,
) -> Result<(ResourceContextV1, NativeMnaAdaptiveBeControllerPermitV1), E> {
    let context = create_context_with_shell(
        request,
        slots,
        cancel,
        shell.max(NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1),
    )?;
    let adaptive = super::adaptive_permit(&context);
    Ok((context, NativeMnaAdaptiveBeControllerPermitV1 { adaptive }))
}

type GCLowerTrial<'j> = Result<(NativeMnaAdaptiveBeOutcomeV1<'j>, GeneralReceipt), GeneralError>;
type GCStartResult<'j> = CursorStart<'j, GCCursor<'j>>;
const GC_START_OUTER: usize = START_OUTER - size_of::<CPolicy>() - size_of::<CReceipt>()
    + size_of::<GCPolicy>()
    + size_of::<GCReceipt>();
const GC_ADV_OUTER: usize =
    ADV_OUTER - size_of::<CCursor>() - size_of::<CReceipt>() - size_of::<Option<CError>>()
        + size_of::<GCCursor>()
        + size_of::<GCReceipt>()
        + size_of::<Option<GCError>>();
const GC_MAP_ERROR: usize = MAP_ERROR - size_of::<CCause>() - size_of::<CError>()
    + size_of::<GCCause>()
    + size_of::<GCError>();
const GC_AUTH_MAP: usize =
    AUTH_MAP - size_of::<Receipt>() - size_of::<NativeMnaAdaptiveBeTrialErrorV1>() - MAP_ERROR
        + size_of::<GeneralReceipt>()
        + size_of::<GeneralError>()
        + GC_MAP_ERROR;
const GC_AUTH: usize = max_role(
    NATIVE_MNA_GENERAL_ADAPTIVE_BE_METADATA_ROLES_V1[0],
    GC_AUTH_MAP,
);
const GC_START_DATA: usize = START_DATA - size_of::<CPolicy>() + size_of::<GCPolicy>();
// General successful trial evidence resides in the single controller receipt;
// decision/guard borrow its common evidence. No second general receipt lives.
const GC_TRIAL_BORROW: usize = size_of::<&GeneralReceipt>(); // common borrow is in DECISION_DATA
pub const NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1: [usize; 13] = [
    GC_START_OUTER + GC_AUTH,
    GC_START_OUTER + GC_START_DATA + METER,
    GC_START_OUTER + size_of::<GCStartResult>() + size_of::<ContextInner>(),
    GC_ADV_OUTER + GC_AUTH,
    GC_ADV_OUTER
        + size_of::<&NativeMnaDrivePwlPermitV1>()
        + max_roles(NATIVE_MNA_DRIVE_NEXT_KNOT_METADATA_ROLES_V1),
    GC_ADV_OUTER
        + size_of::<ContextInner>()
        + size_of::<Result<NativeMnaDriveNextKnotReceiptV1, NativeMnaDrivePwlErrorV1>>()
        + GC_MAP_ERROR,
    GC_ADV_OUTER + size_of::<ContextInner>() + size_of::<PhaseFault>() + GC_MAP_ERROR,
    GC_ADV_OUTER + PLAN_DATA + METER,
    GC_ADV_OUTER + GRID_DATA + METER,
    GC_ADV_OUTER + max_roles(NATIVE_MNA_GENERAL_ADAPTIVE_BE_METADATA_ROLES_V1),
    GC_ADV_OUTER + size_of::<ContextInner>() + size_of::<GCLowerTrial>() + GC_MAP_ERROR,
    GC_ADV_OUTER
        + size_of::<NativeMnaAdaptiveBeOutcomeV1>()
        + GC_TRIAL_BORROW
        + DECISION_DATA
        + METER,
    GC_ADV_OUTER
        + size_of::<ContextInner>()
        + size_of::<Choice>()
        + max_role(
            size_of::<NativeMnaAdaptiveBeOutcomeV1>(),
            size_of::<Token>() + size_of::<Option<Token>>(),
        )
        + NORMAL_PIN_CLEANUP
        + max_role(size_of::<Result<GCReceipt, GCError>>(), GC_MAP_ERROR),
];
pub const NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1: u64 = {
    let m = max_role(
        max_role(
            NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1 as usize,
            NATIVE_MNA_GENERAL_ADAPTIVE_BE_METADATA_SHELL_BYTES_V1 as usize,
        ),
        max_roles(NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1),
    );
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
pub fn quote_native_mna_general_adaptive_be_controller_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_general_adaptive_be_controller_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<
    (
        ResourceContextV1,
        NativeMnaGeneralAdaptiveBeControllerPermitV1,
    ),
    E,
> {
    create_native_mna_general_adaptive_be_controller_context_with_shell_v1(
        request,
        slots,
        cancel,
        NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1,
    )
}
pub(crate) fn create_native_mna_general_adaptive_be_controller_context_with_shell_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
    shell: u64,
) -> Result<
    (
        ResourceContextV1,
        NativeMnaGeneralAdaptiveBeControllerPermitV1,
    ),
    E,
> {
    let (context, adaptive) = super::create_general_adaptive_be_with_shell(
        request,
        slots,
        cancel,
        shell.max(NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1),
    )?;
    Ok((
        context,
        NativeMnaGeneralAdaptiveBeControllerPermitV1 { adaptive },
    ))
}

#[cfg(test)]
mod n6b2_exact_role_actual;
