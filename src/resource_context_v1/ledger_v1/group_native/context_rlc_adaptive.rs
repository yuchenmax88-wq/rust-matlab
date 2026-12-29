//! One explicit adaptive native RLC advance. The actual prescribed
//! step/indicator/solve path remains the only numerical trial engine.
#![allow(clippy::result_large_err)]
#![allow(clippy::large_enum_variant)]
use super::*;

pub struct NativeRlcAdaptivePermitV1 {
    context: Arc<ContextInner>,
}
impl std::fmt::Debug for NativeRlcAdaptivePermitV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeRlcAdaptivePermitV1")
            .finish_non_exhaustive()
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeRlcAdaptivePolicyV1 {
    pub start_time: f64,
    pub stop_time: f64,
    pub h_initial: f64,
    pub h_min: f64,
    pub h_max: f64,
    pub max_accepted_steps: u64,
    pub max_attempts_per_step: u64,
    pub max_total_attempts: u64,
    pub solver: GmresPolicyV1,
}
enumeration!(NativeRlcAdaptivePhaseV1 { Bind, Advance });
enumeration!(NativeRlcAdaptiveStageV1 {
    Entry,
    Bind,
    Validate,
    Proposal,
    Stamp,
    Seal
});
enumeration!(NativeRlcAdaptiveBindInputCodeV1 {
    ForeignContext,
    WrongJob,
    WrongSource,
    WrongInitial,
    WrongTolerance,
    InvalidTime,
    InvalidIntervalPolicy,
    InvalidStepLimit
});
#[derive(Debug, PartialEq)]
pub enum NativeRlcAdaptiveBindErrorV1 {
    Ledger {
        stage: NativeRlcAdaptiveStageV1,
        error: ResourceLedgerErrorV1,
        work: WorkPrepayReceiptV1,
    },
    Input {
        stage: NativeRlcAdaptiveStageV1,
        code: NativeRlcAdaptiveBindInputCodeV1,
        field: Option<u8>,
        raw_word: Option<u64>,
        work: WorkPrepayReceiptV1,
    },
    SolverPolicy {
        error: GmresErrorV1,
        work: WorkPrepayReceiptV1,
    },
}
pub struct NativeRlcAdaptiveBindFailureV1<'j> {
    pub error: NativeRlcAdaptiveBindErrorV1,
    pub permit: NativeRlcAdaptivePermitV1,
    pub initial: NativeRlcStateV1<'j>,
}
impl std::fmt::Debug for NativeRlcAdaptiveBindFailureV1<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeRlcAdaptiveBindFailureV1")
            .field("error", &self.error)
            .field("initial", &self.initial.descriptor())
            .finish_non_exhaustive()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRlcAdaptiveEntryErrorV1 {
    Ledger(ResourceLedgerErrorV1),
    ForeignContext,
    WrongJob,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeRlcAdaptiveStatsV1 {
    pub accepted_steps: u64,
    pub attempts_started: u64,
    pub rejected_attempts: u64,
    pub attempts_since_accept: u64,
    pub rejected_prepaid: u128,
}
enumeration!(NativeRlcAdaptiveTerminalCodeV1 {
    StepLimit,
    PerStepAttemptLimit,
    TotalAttemptLimit,
    ScheduleLedger,
    InvalidState,
    TimeNonAdvancing,
    TimeIntervalInexact,
    TimeRepresentation,
    IntervalOutsidePolicy,
    RatioOutsidePolicy,
    TerminalMinimumInfeasible,
    ProposalNotRepresentable,
    NoSmallerAdmissibleProposal,
    PlanFailed,
    TrialFailed,
    AccountingInvariant
});
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRlcAdaptiveStatusV1 {
    Active,
    Completed,
    Terminal(NativeRlcAdaptiveTerminalCodeV1),
}
receipt!(NativeRlcAdaptiveAttemptV1,method:NativeRlcMethodV1,previous_owner_id:ResourceOwnerIdV1,
    current_time_bits:u64,requested_h_bits:u64,trial_time_bits:u64,actual_h_bits:u64,
    previous_h_bits:Option<u64>,attempt_index:u64,at_stop:bool,work:WorkPrepayReceiptV1);
#[derive(Debug, PartialEq)]
pub struct NativeRlcAdaptiveAcceptedReceiptV1 {
    pub attempt: NativeRlcAdaptiveAttemptV1,
    pub plan: NativeRlcPlanReceiptV1,
    pub solve: NativeRlcSolveReceiptV1,
    pub indicator: NativeRlcStorageIndicatorReceiptV1,
    pub stats: NativeRlcAdaptiveStatsV1,
}
#[derive(Debug, PartialEq)]
pub struct NativeRlcAdaptiveRejectedReceiptV1 {
    pub attempt: NativeRlcAdaptiveAttemptV1,
    pub plan: NativeRlcPlanReceiptV1,
    pub trial: NativeRlcAuditedTrialPrefixV1,
    pub indicator: NativeRlcStorageIndicatorReceiptV1,
    pub rejected_prepaid: u128,
    pub stats: NativeRlcAdaptiveStatsV1,
}
#[derive(Debug, PartialEq)]
pub enum NativeRlcAdaptiveTerminalEvidenceV1 {
    Schedule {
        stage: NativeRlcAdaptiveStageV1,
        raw_word: Option<u64>,
        error: Option<ResourceLedgerErrorV1>,
        work: WorkPrepayReceiptV1,
    },
    Plan {
        attempt: NativeRlcAdaptiveAttemptV1,
        error: NativeRlcErrorV1,
    },
    Trial {
        attempt: NativeRlcAdaptiveAttemptV1,
        plan: NativeRlcPlanReceiptV1,
        error: NativeRlcIndicatorTrialFailureV1,
    },
    Accounting {
        attempt: NativeRlcAdaptiveAttemptV1,
        plan: NativeRlcPlanReceiptV1,
        trial: NativeRlcAuditedTrialPrefixV1,
        indicator: NativeRlcStorageIndicatorReceiptV1,
    },
}
#[derive(Debug, PartialEq)]
pub enum NativeRlcAdaptiveAdvanceV1 {
    Accepted(NativeRlcAdaptiveAcceptedReceiptV1),
    RejectedThreshold(NativeRlcAdaptiveRejectedReceiptV1),
    RejectedUncertain(NativeRlcAdaptiveRejectedReceiptV1),
    Completed {
        time_bits: u64,
        stats: NativeRlcAdaptiveStatsV1,
    },
    Terminal {
        code: NativeRlcAdaptiveTerminalCodeV1,
        evidence: Option<NativeRlcAdaptiveTerminalEvidenceV1>,
        time_bits: u64,
        stats: NativeRlcAdaptiveStatsV1,
    },
}
use NativeRlcAdaptiveAdvanceV1 as Advance;
use NativeRlcAdaptiveBindErrorV1 as BindErr;
use NativeRlcAdaptiveBindInputCodeV1 as BC;
use NativeRlcAdaptiveEntryErrorV1 as EntryErr;
use NativeRlcAdaptivePhaseV1 as AP;
use NativeRlcAdaptiveStageV1 as AS;
use NativeRlcAdaptiveStatusV1 as Status;
use NativeRlcAdaptiveTerminalCodeV1 as TC;
use NativeRlcAdaptiveTerminalEvidenceV1 as TE;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NativeRlcAdaptiveProposalBasisV1 {
    Initial,
    Accepted {
        h_bits: u64,
        upper_bits: u64,
        storage_count: u64,
    },
    Rejected {
        h_bits: u64,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct NativeRlcAdaptiveProposalV1 {
    pub(super) requested_h_bits: u64,
    pub(super) trial_time_bits: u64,
    pub(super) actual_h_bits: u64,
    pub(super) at_stop: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct NativeRlcAdaptiveProposalErrorV1 {
    pub(super) code: TC,
    pub(super) raw_word: Option<u64>,
}
use NativeRlcAdaptiveProposalBasisV1 as Basis;
use NativeRlcAdaptiveProposalErrorV1 as PE;
fn proposal_error(code: TC, word: f64) -> PE {
    PE {
        code,
        raw_word: Some(word.to_bits()),
    }
}

struct AcceptedSample<'j> {
    time_bits: u64,
    state: NativeRlcStateV1<'j>,
}
pub struct NativeRlcAdaptiveControllerV1<'j> {
    permit: NativeRlcAdaptivePermitV1,
    job: Key,
    source: &'j NativeRlcSourceV1<'j>,
    tolerance: &'j NativeRlcStorageToleranceV1<'j>,
    policy: NativeRlcAdaptivePolicyV1,
    bind_work: WorkPrepayReceiptV1,
    ring: [Option<AcceptedSample<'j>>; 3],
    stats: NativeRlcAdaptiveStatsV1,
    status: Status,
    basis: Basis,
}
impl std::fmt::Debug for NativeRlcAdaptiveControllerV1<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeRlcAdaptiveControllerV1")
            .field("stats", &self.stats)
            .field("status", &self.status)
            .field("time_bits", &self.current_time_bits())
            .finish_non_exhaustive()
    }
}
impl<'j> NativeRlcAdaptiveControllerV1<'j> {
    fn current(&self) -> &AcceptedSample<'j> {
        self.ring[0].as_ref().expect("authenticated current")
    }
    pub fn current_state(&self) -> &NativeRlcStateV1<'j> {
        &self.current().state
    }
    pub fn current_time_bits(&self) -> u64 {
        self.current().time_bits
    }
    pub fn stats(&self) -> NativeRlcAdaptiveStatsV1 {
        self.stats
    }
    pub fn status(&self) -> Status {
        self.status
    }
    pub fn bind_work(&self) -> WorkPrepayReceiptV1 {
        self.bind_work
    }
    pub fn into_current_state(mut self) -> NativeRlcStateV1<'j> {
        self.ring[0].take().expect("authenticated current").state
    }
    fn terminal(&mut self, code: TC, evidence: Option<TE>) -> Advance {
        self.status = Status::Terminal(code);
        Advance::Terminal {
            code,
            evidence,
            time_bits: self.current_time_bits(),
            stats: self.stats,
        }
    }
    #[cfg(test)]
    fn history_ids(&self) -> [Option<ResourceOwnerIdV1>; 3] {
        self.ring
            .each_ref()
            .map(|s| s.as_ref().map(|v| v.state.values.owner_id()))
    }
}
pub fn quote_native_rlc_adaptive_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(request, slots, NATIVE_RLC_ADAPTIVE_METADATA_SHELL_BYTES_V1)
}
pub fn create_native_rlc_adaptive_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeRlcAdaptivePermitV1), E> {
    let context = create_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_RLC_ADAPTIVE_METADATA_SHELL_BYTES_V1,
    )?;
    let permit = NativeRlcAdaptivePermitV1 {
        context: Arc::clone(&context.inner),
    };
    Ok((context, permit))
}
// Exact positive ratio comparisons on finite represented binary64.
// Multipliers here are small positive integers, normalized widths <=55.
fn compare_scaled(a: f64, a_mul: u64, b: f64, b_mul: u64) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let (_, ma, ea) = crate::dyadic::parts(a);
    let (_, mb, eb) = crate::dyadic::parts(b);
    let ma = u128::from(ma) * u128::from(a_mul);
    let mb = u128::from(mb) * u128::from(b_mul);
    if ma == 0 || mb == 0 {
        return ma.cmp(&mb);
    }
    let na = 128 - ma.leading_zeros() as usize;
    let nb = 128 - mb.leading_zeros() as usize;
    match (ea + na).cmp(&(eb + nb)) {
        Ordering::Equal => {
            if na >= nb {
                ma.cmp(&(mb << (na - nb)))
            } else {
                (ma << (nb - na)).cmp(&mb)
            }
        }
        v => v,
    }
}
// Exact directed ratio limits. A single RN product followed by at most
// one adjacent correction, with exact dyadic comparison; MAX overflow
// is genuine overshoot of any finite positive upper cap.
fn ratio_upper(prior: f64) -> f64 {
    let q = prior * 1.5;
    if q.is_infinite() {
        return f64::MAX;
    }
    if compare_scaled(q, 2, prior, 3).is_gt() {
        q.next_down()
    } else {
        q
    }
}
fn ratio_lower(prior: f64) -> f64 {
    let q = prior * 0.5;
    if compare_scaled(q, 2, prior, 1).is_lt() {
        q.next_up()
    } else {
        q
    }
}
fn remaining_below(stop: f64, current: f64, min: f64) -> bool {
    let q = stop - current;
    if q < min {
        return true;
    }
    if q > min {
        return false;
    }
    // If RN equals the exact bound, the sign of the error-free residual
    // distinguishes which side. FastTwoSum magnitude order and gradual
    // underflow; no nonzero binary64 sum error is below minsub.
    let b = -current;
    let (hi, lo) = if stop.abs() >= b.abs() {
        (stop, b)
    } else {
        (b, stop)
    };
    let rem = lo - (q - hi);
    rem < 0.
}

pub(super) fn adaptive_proposal(
    policy: &NativeRlcAdaptivePolicyV1,
    current_time_bits: u64,
    previous_h_bits: Option<u64>,
    basis: Basis,
) -> Result<NativeRlcAdaptiveProposalV1, PE> {
    let t = f64::from_bits(current_time_bits);
    let stop = policy.stop_time;
    if !t.is_finite() || !stop.is_finite() || t > stop {
        return Err(proposal_error(TC::TimeRepresentation, t));
    }
    let prior = previous_h_bits.map(f64::from_bits);
    if prior.is_some_and(|h| !h.is_finite() || h <= 0.) {
        return Err(proposal_error(TC::InvalidState, prior.expect("present")));
    }
    let lower = prior.map_or(policy.h_min, |h| policy.h_min.max(ratio_lower(h)));
    let upper = prior.map_or(policy.h_max, |h| policy.h_max.min(ratio_upper(h)));
    if remaining_below(stop, t, lower) {
        return Err(proposal_error(TC::TerminalMinimumInfeasible, lower));
    }
    if lower > upper {
        return Err(proposal_error(TC::IntervalOutsidePolicy, lower));
    }
    let mut rejected = None;
    let q = match basis {
        Basis::Initial => policy.h_initial,
        Basis::Accepted {
            h_bits,
            upper_bits,
            storage_count,
        } => {
            let h = f64::from_bits(h_bits);
            let u = f64::from_bits(upper_bits);
            if !h.is_finite() || h <= 0. || !u.is_finite() || u < 0. || storage_count == 0 {
                return Err(proposal_error(TC::InvalidState, h));
            }
            let cmp = |factor: f64| {
                storage_indicator::compare_count(u * factor, storage_count)
                    .map_err(|_| proposal_error(TC::ProposalNotRepresentable, u))
            };
            let factor = if !cmp(16.)?.is_gt() {
                1.5
            } else if !cmp(4.)?.is_gt() {
                1.25
            } else {
                1.
            };
            h * factor
        }
        Basis::Rejected { h_bits } => {
            let h = f64::from_bits(h_bits);
            if !h.is_finite() || h <= 0. {
                return Err(proposal_error(TC::InvalidState, h));
            }
            rejected = Some(h);
            if lower >= h {
                return Err(proposal_error(TC::NoSmallerAdmissibleProposal, lower));
            }
            h * 0.75
        }
    };
    if q.is_nan() || q < 0. {
        return Err(proposal_error(TC::ProposalNotRepresentable, q));
    }
    let requested = q.max(lower).min(upper);
    if !requested.is_finite() || requested <= 0. {
        return Err(proposal_error(TC::ProposalNotRepresentable, requested));
    }
    if rejected.is_some_and(|h| requested >= h) {
        return Err(proposal_error(TC::NoSmallerAdmissibleProposal, requested));
    }
    let summed = t + requested;
    if summed.is_nan() || summed == f64::NEG_INFINITY {
        return Err(proposal_error(TC::TimeRepresentation, summed));
    }
    // At exact numeric equality use the sealed stop word (including
    // signed zero), rather than an unspecified min tie selection.
    let trial = if summed >= stop { stop } else { summed };
    if !trial.is_finite() {
        return Err(proposal_error(TC::TimeRepresentation, trial));
    }
    if trial <= t {
        return Err(proposal_error(TC::TimeNonAdvancing, trial));
    }
    let rounded = trial - t;
    if !rounded.is_finite() || rounded <= 0. {
        return Err(proposal_error(TC::TimeRepresentation, rounded));
    }
    let actual = super::super::context_gmres::exact_subtract(trial, t)
        .ok_or_else(|| proposal_error(TC::TimeIntervalInexact, rounded))?;
    if actual < policy.h_min || actual > policy.h_max {
        return Err(proposal_error(TC::IntervalOutsidePolicy, actual));
    }
    if prior.is_some_and(|p| {
        compare_scaled(actual, 2, p, 1).is_lt() || compare_scaled(actual, 2, p, 3).is_gt()
    }) {
        return Err(proposal_error(TC::RatioOutsidePolicy, actual));
    }
    if rejected.is_some_and(|h| actual >= h) {
        return Err(proposal_error(TC::NoSmallerAdmissibleProposal, actual));
    }
    Ok(NativeRlcAdaptiveProposalV1 {
        requested_h_bits: requested.to_bits(),
        trial_time_bits: trial.to_bits(),
        actual_h_bits: actual.to_bits(),
        at_stop: trial == stop,
    })
}
struct ScheduleMeter<'j, 'c> {
    phase: AP,
    stage: AS,
    work: WorkPrepayV1<'j, 'c>,
}
impl<'j, 'c> ScheduleMeter<'j, 'c> {
    fn new(job: &'j JobBudgetV1, cancel: &'c AtomicBool, phase: AP, total: u128) -> Self {
        Self {
            phase,
            stage: AS::Validate,
            work: WorkPrepayV1::with_ceiling(job, cancel, total),
        }
    }
    fn floor(&mut self, total: u128) -> Result<(), E> {
        self.work.barrier(total)
    }
    fn pay(&mut self, stage: AS, cost: u64) -> Result<(), E> {
        self.stage = stage;
        #[cfg(test)]
        checkpoint(TestPoint::RlcAdaptiveBeforeAction {
            phase: self.phase,
            stage,
            cost,
            authorized: self.work.receipt().authorized,
            prepaid: self.work.receipt().prepaid,
        });
        self.work.charge(cost)?;
        #[cfg(test)]
        checkpoint(TestPoint::RlcAdaptiveAfterAction {
            phase: self.phase,
            stage,
            cost,
            authorized: self.work.receipt().authorized,
            prepaid: self.work.receipt().prepaid,
        });
        Ok(())
    }
    fn bind_ledger(&self, error: E) -> BindErr {
        BindErr::Ledger {
            stage: self.stage,
            error,
            work: self.work.receipt(),
        }
    }
    fn schedule_ledger(&self, error: E) -> (TC, TE) {
        (
            TC::ScheduleLedger,
            TE::Schedule {
                stage: self.stage,
                raw_word: None,
                error: Some(error),
                work: self.work.receipt(),
            },
        )
    }
    fn schedule_input(&self, code: TC, raw_word: Option<u64>) -> (TC, TE) {
        (
            code,
            TE::Schedule {
                stage: self.stage,
                raw_word,
                error: None,
                work: self.work.receipt(),
            },
        )
    }
}
fn bind_error(stage: AS, error: E) -> BindErr {
    BindErr::Ledger {
        stage,
        error,
        work: WorkPrepayReceiptV1::default(),
    }
}
fn bind_input(
    stage: AS,
    code: BC,
    field: Option<u8>,
    raw_word: Option<u64>,
    work: WorkPrepayReceiptV1,
) -> BindErr {
    BindErr::Input {
        stage,
        code,
        field,
        raw_word,
        work,
    }
}
fn map_binding(error: SourceBindingError) -> BindErr {
    match error {
        SourceBindingError::ForeignContext => bind_input(
            AS::Bind,
            BC::ForeignContext,
            None,
            None,
            WorkPrepayReceiptV1::default(),
        ),
        SourceBindingError::WrongJob => bind_input(
            AS::Bind,
            BC::WrongJob,
            None,
            None,
            WorkPrepayReceiptV1::default(),
        ),
        SourceBindingError::Ledger(e) => bind_error(AS::Bind, e),
    }
}
fn bind_controller(
    job: &JobBudgetV1,
    permit: &NativeRlcAdaptivePermitV1,
    source: &NativeRlcSourceV1<'_>,
    initial: &NativeRlcStateV1<'_>,
    tolerance: &NativeRlcStorageToleranceV1<'_>,
    policy: &NativeRlcAdaptivePolicyV1,
    cancel: &AtomicBool,
) -> Result<WorkPrepayReceiptV1, BindErr> {
    {
        let mut lock = job
            .ctx
            .admission(cancel)
            .map_err(|e| bind_error(AS::Entry, e))?;
        lock.job(job.key).map_err(|e| bind_error(AS::Entry, e))?;
        if !Arc::ptr_eq(&job.ctx, &permit.context) {
            return Err(bind_input(
                AS::Bind,
                BC::ForeignContext,
                None,
                None,
                WorkPrepayReceiptV1::default(),
            ));
        }
        let pins = &source.source;
        job.bind_source(
            &mut lock,
            pins.records.job,
            pins.records.key,
            &pins.records.owner.inner,
        )
        .map_err(map_binding)?;
        for p in [
            pins.parameters,
            pins.initials,
            &initial.values,
            tolerance.values,
        ] {
            job.bind_source(&mut lock, p.job, p.key, &p.owner.inner)
                .map_err(map_binding)?;
        }
    }
    let mut m = ScheduleMeter::new(job, cancel, AP::Bind, 256);
    m.floor(256).map_err(|e| m.bind_ledger(e))?;
    m.pay(AS::Validate, 256).map_err(|e| m.bind_ledger(e))?;
    let input =
        |code, field, raw_word| bind_input(AS::Validate, code, field, raw_word, m.work.receipt());
    let sr = &source.source.receipt;
    if !source.source.same_source(&initial.source) {
        return Err(input(BC::WrongSource, None, None));
    }
    if !state_invariant(initial) || initial.descriptor.phase != NativeRlcStatePhaseV1::Initial {
        return Err(input(BC::WrongInitial, None, None));
    }
    let t = tolerance.descriptor();
    if t.source_owner_ids != sr.source_owner_ids
        || t.nodes != sr.nodes
        || t.unknowns != sr.unknowns
        || t.devices != sr.devices
    {
        return Err(input(BC::WrongSource, None, None));
    }
    let n = sr
        .capacitors
        .checked_add(sr.inductors)
        .ok_or_else(|| input(BC::WrongTolerance, None, None))?;
    if n == 0
        || t.storage_count != n
        || n.checked_mul(2) != Some(tolerance.values.len())
        || t.tolerance_owner_id != tolerance.values.owner_id()
        || t.tolerance_capacity_bytes != tolerance.values.capacity_bytes()
    {
        return Err(input(BC::WrongTolerance, None, None));
    }
    if !policy.start_time.is_finite() {
        return Err(input(
            BC::InvalidTime,
            Some(0),
            Some(policy.start_time.to_bits()),
        ));
    }
    if !policy.stop_time.is_finite() || policy.stop_time < policy.start_time {
        return Err(input(
            BC::InvalidTime,
            Some(1),
            Some(policy.stop_time.to_bits()),
        ));
    }
    for (field, v) in [(2, policy.h_initial), (3, policy.h_min), (4, policy.h_max)] {
        if !v.is_finite() || v <= 0. {
            return Err(input(
                BC::InvalidIntervalPolicy,
                Some(field),
                Some(v.to_bits()),
            ));
        }
    }
    if policy.h_initial < policy.h_min || policy.h_initial > policy.h_max {
        return Err(input(
            BC::InvalidIntervalPolicy,
            Some(2),
            Some(policy.h_initial.to_bits()),
        ));
    }
    for (field, v) in [
        (5, policy.max_accepted_steps),
        (6, policy.max_attempts_per_step),
        (7, policy.max_total_attempts),
    ] {
        if v == 0 {
            return Err(input(BC::InvalidStepLimit, Some(field), Some(v)));
        }
    }
    super::super::context_gmres::policy(sr.unknowns, policy.solver).map_err(|error| {
        BindErr::SolverPolicy {
            error,
            work: m.work.receipt(),
        }
    })?;
    let prefix = m.work.receipt();
    let work = m.work.seal().map_err(|error| BindErr::Ledger {
        stage: AS::Seal,
        error,
        work: prefix,
    })?;
    #[cfg(test)]
    checkpoint(TestPoint::RlcAdaptiveAfterScheduleSeal {
        phase: AP::Bind,
        work,
    });
    Ok(work)
}
// The trusted controller owns the state ring. Validate the actual descriptor
// and timestamp chain, never read any numeric sample before primary trial.
fn validate_ring(c: &NativeRlcAdaptiveControllerV1<'_>) -> bool {
    let count = c.stats.accepted_steps;
    let expected_len = if count >= 2 { 3 } else { count as usize + 1 };
    for i in 0..3 {
        let Some(sample) = c.ring[i].as_ref() else {
            if i < expected_len {
                return false;
            } else {
                continue;
            }
        };
        if i >= expected_len {
            return false;
        }
        let desc = &sample.state.descriptor;
        let t = f64::from_bits(sample.time_bits);
        if !state_invariant(&sample.state)
            || !c.source.source.same_source(&sample.state.source)
            || count.checked_sub(i as u64) != Some(desc.step_index)
            || !t.is_finite()
            || t < c.policy.start_time
            || t > c.policy.stop_time
            || (desc.step_index == 0 && sample.time_bits != c.policy.start_time.to_bits())
        {
            return false;
        }
        if let Some(old) = c.ring.get(i + 1).and_then(Option::as_ref) {
            let older_t = f64::from_bits(old.time_bits);
            if desc.predecessor_owner_id != Some(old.state.values.owner_id())
                || super::super::context_gmres::exact_subtract(t, older_t).map(f64::to_bits)
                    != desc.h_bits
                || (desc.phase == NativeRlcStatePhaseV1::Bdf2
                    && desc.discretization.and_then(|v| v.previous_h_bits)
                        != old.state.descriptor.h_bits)
            {
                return false;
            }
        }
        if (desc.step_index == 0 && desc.phase != NativeRlcStatePhaseV1::Initial)
            || ((1..=2).contains(&desc.step_index)
                && desc.phase != NativeRlcStatePhaseV1::BackwardEuler)
            || (desc.step_index > 2 && desc.phase != NativeRlcStatePhaseV1::Bdf2)
        {
            return false;
        }
    }
    match c.basis {
        Basis::Initial => count == 0 && c.stats.attempts_since_accept == 0,
        Basis::Accepted {
            h_bits,
            storage_count,
            ..
        } => {
            c.current_state().descriptor.h_bits == Some(h_bits)
                && storage_count == c.tolerance.descriptor().storage_count
                && c.stats.attempts_since_accept == 0
        }
        Basis::Rejected { h_bits } => {
            c.stats.attempts_since_accept > 0
                && f64::from_bits(h_bits).is_finite()
                && f64::from_bits(h_bits) > 0.
        }
    }
}
struct ScheduledAttempt {
    attempt: NativeRlcAdaptiveAttemptV1,
    next_started: u64,
    next_per_step: u64,
    next_accepted: u64,
    next_rejected: u64,
}
fn schedule(
    job: &JobBudgetV1,
    c: &NativeRlcAdaptiveControllerV1<'_>,
    cancel: &AtomicBool,
) -> Result<ScheduledAttempt, (TC, TE)> {
    let mut m = ScheduleMeter::new(job, cancel, AP::Advance, 896);
    m.floor(896).map_err(|e| m.schedule_ledger(e))?;
    m.pay(AS::Validate, 256).map_err(|e| m.schedule_ledger(e))?;
    if !validate_ring(c) {
        return Err(m.schedule_input(TC::InvalidState, None));
    }
    m.pay(AS::Proposal, 512).map_err(|e| m.schedule_ledger(e))?;
    let current_time_bits = c.current_time_bits();
    let previous_h_bits = c.current_state().descriptor.h_bits;
    let proposal = adaptive_proposal(&c.policy, current_time_bits, previous_h_bits, c.basis)
        .map_err(|e| m.schedule_input(e.code, e.raw_word))?;
    m.pay(AS::Stamp, 128).map_err(|e| m.schedule_ledger(e))?;
    let invariant = || m.schedule_input(TC::InvalidState, None);
    let next_started = c
        .stats
        .attempts_started
        .checked_add(1)
        .ok_or_else(invariant)?;
    let next_per_step = c
        .stats
        .attempts_since_accept
        .checked_add(1)
        .ok_or_else(invariant)?;
    let next_accepted = c
        .stats
        .accepted_steps
        .checked_add(1)
        .ok_or_else(invariant)?;
    let next_rejected = c
        .stats
        .rejected_attempts
        .checked_add(1)
        .ok_or_else(invariant)?;
    let previous_owner_id = c.current_state().values.owner_id();
    let method = if c.stats.accepted_steps < 2 {
        NativeRlcMethodV1::BackwardEuler
    } else {
        NativeRlcMethodV1::Bdf2
    };
    let prefix = m.work.receipt();
    let work = m.work.seal().map_err(|error| {
        (
            TC::ScheduleLedger,
            TE::Schedule {
                stage: AS::Seal,
                raw_word: None,
                error: Some(error),
                work: prefix,
            },
        )
    })?;
    #[cfg(test)]
    checkpoint(TestPoint::RlcAdaptiveAfterScheduleSeal {
        phase: AP::Advance,
        work,
    });
    Ok(ScheduledAttempt {
        attempt: NativeRlcAdaptiveAttemptV1 {
            method,
            previous_owner_id,
            current_time_bits,
            requested_h_bits: proposal.requested_h_bits,
            trial_time_bits: proposal.trial_time_bits,
            actual_h_bits: proposal.actual_h_bits,
            previous_h_bits,
            attempt_index: next_started,
            at_stop: proposal.at_stop,
            work,
        },
        next_started,
        next_per_step,
        next_accepted,
        next_rejected,
    })
}
fn completed_reject_prepaid(
    attempt: &NativeRlcAdaptiveAttemptV1,
    plan: &NativeRlcPlanReceiptV1,
    trial: &NativeRlcAuditedTrialPrefixV1,
    indicator: &NativeRlcStorageIndicatorReceiptV1,
) -> Option<u128> {
    let a = trial.gmres.refinement.as_ref()?;
    let b = trial.gmres.row_projection.as_ref()?;
    [
        attempt.work.prepaid,
        plan.coefficient_work.prepaid,
        plan.compile.work.prepaid,
        plan.rank_normalize.work.prepaid,
        plan.csc_validation_prepaid,
        trial.csc_validation_prepaid,
        trial.rhs.work.prepaid,
        trial.gmres.work.prepaid,
        a.current.work.prepaid,
        a.proposed.as_ref().map_or(0, |p| p.work.prepaid),
        a.retained.as_ref().map_or(0, |p| p.work.prepaid),
        b.auxiliary_prepaid,
        trial.audit.work.prepaid,
        indicator.work.prepaid,
    ]
    .into_iter()
    .try_fold(0_u128, u128::checked_add)
}
impl JobBudgetV1 {
    #[allow(clippy::too_many_arguments)]
    pub fn bind_native_rlc_adaptive_controller<'j>(
        &'j self,
        permit: NativeRlcAdaptivePermitV1,
        source: &'j NativeRlcSourceV1<'j>,
        initial: NativeRlcStateV1<'j>,
        tolerance: &'j NativeRlcStorageToleranceV1<'j>,
        policy: NativeRlcAdaptivePolicyV1,
        cancel: &AtomicBool,
    ) -> Result<NativeRlcAdaptiveControllerV1<'j>, NativeRlcAdaptiveBindFailureV1<'j>> {
        let bind_work =
            match bind_controller(self, &permit, source, &initial, tolerance, &policy, cancel) {
                Ok(w) => w,
                Err(error) => {
                    return Err(NativeRlcAdaptiveBindFailureV1 {
                        error,
                        permit,
                        initial,
                    });
                }
            };
        Ok(NativeRlcAdaptiveControllerV1 {
            permit,
            job: self.key,
            source,
            tolerance,
            policy,
            bind_work,
            ring: [
                Some(AcceptedSample {
                    time_bits: policy.start_time.to_bits(),
                    state: initial,
                }),
                None,
                None,
            ],
            stats: NativeRlcAdaptiveStatsV1::default(),
            status: if policy.start_time == policy.stop_time {
                Status::Completed
            } else {
                Status::Active
            },
            basis: Basis::Initial,
        })
    }
    pub fn advance_native_rlc_adaptive<'j>(
        &'j self,
        c: &mut NativeRlcAdaptiveControllerV1<'j>,
        cancel: &AtomicBool,
    ) -> Result<NativeRlcAdaptiveAdvanceV1, NativeRlcAdaptiveEntryErrorV1> {
        {
            let lock = self.ctx.admission(cancel).map_err(EntryErr::Ledger)?;
            lock.job(self.key).map_err(EntryErr::Ledger)?;
            if !Arc::ptr_eq(&self.ctx, &c.permit.context) {
                return Err(EntryErr::ForeignContext);
            }
            if self.key != c.job {
                return Err(EntryErr::WrongJob);
            }
        }
        match c.status {
            Status::Completed => {
                return Ok(Advance::Completed {
                    time_bits: c.current_time_bits(),
                    stats: c.stats,
                });
            }
            Status::Terminal(code) => {
                return Ok(Advance::Terminal {
                    code,
                    evidence: None,
                    time_bits: c.current_time_bits(),
                    stats: c.stats,
                });
            }
            Status::Active => {}
        }
        let cap = if c.stats.accepted_steps >= c.policy.max_accepted_steps {
            Some(TC::StepLimit)
        } else if c.stats.attempts_since_accept >= c.policy.max_attempts_per_step {
            Some(TC::PerStepAttemptLimit)
        } else if c.stats.attempts_started >= c.policy.max_total_attempts {
            Some(TC::TotalAttemptLimit)
        } else {
            None
        };
        if let Some(code) = cap {
            return Ok(c.terminal(code, None));
        }
        let ScheduledAttempt {
            attempt,
            next_started,
            next_per_step,
            next_accepted,
            next_rejected,
        } = match schedule(self, c, cancel) {
            Ok(s) => s,
            Err((code, evidence)) => return Ok(c.terminal(code, Some(evidence))),
        };
        #[cfg(test)]
        checkpoint(TestPoint::RlcAdaptiveBeforeIssue { attempt });
        c.stats.attempts_started = next_started;
        c.stats.attempts_since_accept = next_per_step;
        #[cfg(test)]
        checkpoint(TestPoint::RlcAdaptiveAfterIssue { attempt });
        // Exactly one actual prepare and at most one actual manual trial.
        // History is borrowed from the actual ring, not copied or forged.
        let history = NativeRlcHistoryV1 {
            previous: c.current_state(),
            older: if attempt.method == NativeRlcMethodV1::Bdf2 {
                Some(&c.ring[1].as_ref().expect("authenticated older").state)
            } else {
                None
            },
        };
        let oldest = if attempt.method == NativeRlcMethodV1::Bdf2 {
            Some(&c.ring[2].as_ref().expect("authenticated oldest").state)
        } else {
            None
        };
        let plan = match self.prepare_native_rlc_step(
            c.source,
            attempt.method,
            f64::from_bits(attempt.actual_h_bits),
            history,
            cancel,
        ) {
            Ok(plan) => plan,
            Err(error) => return Ok(c.terminal(TC::PlanFailed, Some(TE::Plan { attempt, error }))),
        };
        let trial = self.step_native_rlc_with_storage_indicator(
            &plan,
            history,
            oldest,
            c.tolerance,
            c.policy.solver,
            cancel,
        );
        // The plan is genuine. Its pins are released even on rejection,
        // before any accepted-ring rotation. No extra resource operation.
        let plan_receipt = plan.receipt();
        drop(plan);
        match trial {
            Ok((state, solve, indicator)) => {
                let retired = c.ring[2].take();
                c.ring[2] = c.ring[1].take();
                c.ring[1] = c.ring[0].take();
                c.ring[0] = Some(AcceptedSample {
                    time_bits: attempt.trial_time_bits,
                    state,
                });
                c.stats.accepted_steps = next_accepted;
                c.stats.attempts_since_accept = 0;
                c.basis = Basis::Accepted {
                    h_bits: attempt.actual_h_bits,
                    upper_bits: indicator.squared_upper_bits,
                    storage_count: indicator.inputs.storage_count,
                };
                if attempt.at_stop {
                    c.status = Status::Completed;
                }
                drop(retired);
                #[cfg(test)]
                checkpoint(TestPoint::RlcAdaptiveAfterAccept {
                    time_bits: c.current_time_bits(),
                    history_owner_ids: c.history_ids(),
                    stats: c.stats,
                });
                Ok(Advance::Accepted(NativeRlcAdaptiveAcceptedReceiptV1 {
                    attempt,
                    plan: plan_receipt,
                    solve,
                    indicator,
                    stats: c.stats,
                }))
            }
            Err(NativeRlcIndicatorTrialFailureV1::RejectThreshold { trial, indicator })
            | Err(NativeRlcIndicatorTrialFailureV1::Uncertain { trial, indicator }) => {
                let paid = completed_reject_prepaid(&attempt, &plan_receipt, &trial, &indicator)
                    .and_then(|v| {
                        c.stats
                            .rejected_prepaid
                            .checked_add(v)
                            .map(|total| (v, total))
                    });
                let Some((rejected_prepaid, total)) = paid else {
                    return Ok(c.terminal(
                        TC::AccountingInvariant,
                        Some(TE::Accounting {
                            attempt,
                            plan: plan_receipt,
                            trial,
                            indicator,
                        }),
                    ));
                };
                c.stats.rejected_attempts = next_rejected;
                c.stats.rejected_prepaid = total;
                c.basis = Basis::Rejected {
                    h_bits: attempt.actual_h_bits,
                };
                #[cfg(test)]
                checkpoint(TestPoint::RlcAdaptiveAfterReject {
                    time_bits: c.current_time_bits(),
                    history_owner_ids: c.history_ids(),
                    stats: c.stats,
                });
                let is_threshold =
                    indicator.decision == NativeRlcStorageIndicatorDecisionV1::RejectThreshold;
                let receipt = NativeRlcAdaptiveRejectedReceiptV1 {
                    attempt,
                    plan: plan_receipt,
                    trial,
                    indicator,
                    rejected_prepaid,
                    stats: c.stats,
                };
                Ok(if is_threshold {
                    Advance::RejectedThreshold(receipt)
                } else {
                    Advance::RejectedUncertain(receipt)
                })
            }
            Err(error) => Ok(c.terminal(
                TC::TrialFailed,
                Some(TE::Trial {
                    attempt,
                    plan: plan_receipt,
                    error,
                }),
            )),
        }
    }
}
// Dedicated scoped controller shell. Existing native role array includes
// the one ContextInner and the actual manual call internals. Count only
// additional controller/caller/plan objects while those roles run.
const fn plan_native_role() -> usize {
    let r = NATIVE_RLC_METADATA_ROLES_V1;
    max_role(r[0], max_role(r[1], r[2]))
}
const fn trial_native_role() -> usize {
    let r = NATIVE_RLC_METADATA_ROLES_V1;
    max_role(r[1], max_role(r[3], r[4]))
}
const ADAPTIVE_PERSISTENT: usize = size_of::<NativeRlcAdaptiveControllerV1>();
const ADAPTIVE_CONTEXT: usize = size_of::<ContextInner>();
const ADAPTIVE_CALLER: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut NativeRlcAdaptiveControllerV1>()
    + size_of::<&AtomicBool>()
    + size_of::<[usize; 16]>();
const ADAPTIVE_INNER_BIND: usize = ADAPTIVE_CONTEXT
    + size_of::<NativeRlcAdaptivePermitV1>()
    + size_of::<NativeRlcStateV1>()
    + size_of::<NativeRlcAdaptivePolicyV1>()
    + size_of::<&NativeRlcSourceV1>()
    + size_of::<&NativeRlcStorageToleranceV1>()
    + max_role(
        size_of::<std::sync::MutexGuard<'static, LedgerState>>()
            + size_of::<JobEntry>()
            + size_of::<PinEntry>()
            + size_of::<OwnerEntry>()
            + size_of::<SourceBindingError>()
            + size_of::<NativeRlcAdaptiveBindErrorV1>(),
        size_of::<ScheduleMeter>()
            + size_of::<NativeRlcSourceReceiptV1>()
            + size_of::<NativeRlcStorageToleranceDescriptorV1>()
            + size_of::<NativeRlcAdaptiveBindErrorV1>()
            + size_of::<WorkPrepayReceiptV1>()
            + size_of::<std::sync::MutexGuard<'static, LedgerState>>()
            + 2 * size_of::<JobEntry>()
            + size_of::<ResolvedResourcePolicyV1>()
            + size_of::<E>(),
    )
    + size_of::<[usize; 24]>();
const ADAPTIVE_BIND_RETURN: usize = ADAPTIVE_CONTEXT
    + size_of::<Result<NativeRlcAdaptiveControllerV1, NativeRlcAdaptiveBindFailureV1>>()
    + size_of::<[usize; 16]>();
// Ordinary context construction completes before the unique permit is
// minted. The dedicated wrapper then moves the actual context and its
// cloned Arc into one returned tuple. No fictitious second context.
const ADAPTIVE_CREATE_RETURN: usize = ADAPTIVE_CONTEXT
    + size_of::<(ResourceContextV1, NativeRlcAdaptivePermitV1)>()
    + size_of::<&Arc<ContextInner>>()
    + size_of::<[usize; 8]>();
const ADAPTIVE_QUOTE_CREATE: usize = max_role(SHELL_BYTES as usize, ADAPTIVE_CREATE_RETURN);
// Entry genuinely holds the context lock while verifying its JobEntry
// and the controller permit/job identity. The lock is gone before
// sticky status or O(1) limit evaluation and moved result construction.
const ADAPTIVE_ENTRY: usize = ADAPTIVE_CONTEXT
    + ADAPTIVE_PERSISTENT
    + ADAPTIVE_CALLER
    + max_role(
        size_of::<std::sync::MutexGuard<'static, LedgerState>>()
            + size_of::<JobEntry>()
            + size_of::<NativeRlcAdaptiveEntryErrorV1>(),
        size_of::<NativeRlcAdaptiveStatusV1>()
            + size_of::<NativeRlcAdaptiveStatsV1>()
            + size_of::<Option<NativeRlcAdaptiveTerminalCodeV1>>(),
    )
    + size_of::<[usize; 8]>();
const ADAPTIVE_SCHEDULE_BASE: usize =
    ADAPTIVE_CONTEXT + ADAPTIVE_PERSISTENT + ADAPTIVE_CALLER + size_of::<ScheduleMeter>();
// Actual policy/job accounting during floor, paid boundaries and seal;
// the unformed terminal evidence is not live during this lock.
const ADAPTIVE_SCHEDULE_PAID: usize = ADAPTIVE_SCHEDULE_BASE
    + size_of::<std::sync::MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<JobEntry>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<WorkPrepayReceiptV1>()
    + size_of::<E>()
    + size_of::<NativeRlcAdaptiveProposalV1>()
    + size_of::<[usize; 24]>();
// The exact dyadic comparisons use two finite raw parts, widened
// mantissas, shifts and scalar residual; no heap and no ledger lock.
const ADAPTIVE_SCHEDULE_MATH: usize = ADAPTIVE_SCHEDULE_BASE
    + 2 * size_of::<(bool, u64, usize)>()
    + size_of::<[u128; 4]>()
    + size_of::<[f64; 16]>()
    + size_of::<[usize; 16]>()
    + size_of::<NativeRlcAdaptiveProposalV1>()
    + size_of::<NativeRlcAdaptiveProposalErrorV1>();
// On failure the actual returned typed envelope is formed after the
// lower accounting/pure-math call. On success the actual stamp and
// sealed work are moved into ScheduledAttempt.
const ADAPTIVE_SCHEDULE_RETURN: usize = ADAPTIVE_SCHEDULE_BASE
    + size_of::<Result<ScheduledAttempt, (TC, TE)>>()
    + size_of::<WorkPrepayReceiptV1>()
    + max_role(
        size_of::<E>(),
        size_of::<NativeRlcAdaptiveProposalErrorV1>(),
    )
    + size_of::<[usize; 16]>();
const ADAPTIVE_SCHEDULE: usize = max_role(
    ADAPTIVE_SCHEDULE_PAID,
    max_role(ADAPTIVE_SCHEDULE_MATH, ADAPTIVE_SCHEDULE_RETURN),
);
// The scheduled value is destructured once. Exactly one Attempt and
// four prechecked counters remain, no duplicate Copy receipt.
const ADAPTIVE_ISSUED: usize = size_of::<NativeRlcAdaptiveAttemptV1>() + size_of::<[u64; 4]>();
const ADAPTIVE_PLAN_OUTER: usize = ADAPTIVE_PERSISTENT
    + ADAPTIVE_CALLER
    + ADAPTIVE_ISSUED
    + size_of::<NativeRlcHistoryV1>()
    + size_of::<Option<&NativeRlcStateV1>>();
const ADAPTIVE_PLAN_RETURN: usize = ADAPTIVE_CONTEXT
    + ADAPTIVE_PLAN_OUTER
    + size_of::<Result<NativeRlcStepPlanV1, NativeRlcErrorV1>>();
const ADAPTIVE_PLAN: usize = max_role(
    plan_native_role() + ADAPTIVE_PLAN_OUTER,
    ADAPTIVE_PLAN_RETURN,
);
const ADAPTIVE_TRIAL: usize = trial_native_role()
    + ADAPTIVE_PERSISTENT
    + ADAPTIVE_CALLER
    + ADAPTIVE_ISSUED
    + size_of::<NativeRlcStepPlanV1>()
    + size_of::<NativeRlcHistoryV1>()
    + size_of::<Option<&NativeRlcStateV1>>();
type ActualManualResult<'j> = Result<
    (
        NativeRlcStateV1<'j>,
        NativeRlcSolveReceiptV1,
        NativeRlcStorageIndicatorReceiptV1,
    ),
    NativeRlcIndicatorTrialFailureV1,
>;
const ADAPTIVE_PIN_DROP: usize = RLC_RHS_PIN_CLEANUP_BYTES_V1;
const ADAPTIVE_PLAN_DROP: usize = ADAPTIVE_CONTEXT
    + ADAPTIVE_PERSISTENT
    + ADAPTIVE_CALLER
    + ADAPTIVE_ISSUED
    + size_of::<NativeRlcStepPlanV1>()
    + size_of::<NativeRlcPlanReceiptV1>()
    + size_of::<ActualManualResult>()
    + ADAPTIVE_PIN_DROP;
const ADAPTIVE_ACCEPT_ROTATE: usize = ADAPTIVE_CONTEXT+ADAPTIVE_PERSISTENT+ADAPTIVE_CALLER
    +ADAPTIVE_ISSUED+size_of::<NativeRlcPlanReceiptV1>()
    +size_of::<NativeRlcSolveReceiptV1>()+size_of::<NativeRlcStorageIndicatorReceiptV1>()
    +size_of::<Option<AcceptedSample>>() // moved oldest while actual new state is in newest
    +ADAPTIVE_PIN_DROP+size_of::<[usize;16]>();
const ADAPTIVE_REJECT_ACCOUNT: usize = ADAPTIVE_CONTEXT
    + ADAPTIVE_PERSISTENT
    + ADAPTIVE_CALLER
    + ADAPTIVE_ISSUED
    + size_of::<NativeRlcPlanReceiptV1>()
    + size_of::<NativeRlcAuditedTrialPrefixV1>()
    + size_of::<NativeRlcStorageIndicatorReceiptV1>()
    + size_of::<[u128; 14]>()
    + size_of::<[usize; 16]>();
const ADAPTIVE_RETURN: usize = ADAPTIVE_CONTEXT
    + ADAPTIVE_PERSISTENT
    + ADAPTIVE_CALLER
    + size_of::<Result<NativeRlcAdaptiveAdvanceV1, NativeRlcAdaptiveEntryErrorV1>>()
    + size_of::<[usize; 16]>();
const ADAPTIVE_EXTRACT: usize = ADAPTIVE_CONTEXT
    + ADAPTIVE_PERSISTENT
    + size_of::<NativeRlcStateV1>()
    + ADAPTIVE_PIN_DROP
    + size_of::<[usize; 8]>();
pub const NATIVE_RLC_ADAPTIVE_METADATA_ROLES_V1: [usize; 11] = [
    max_role(ADAPTIVE_QUOTE_CREATE, ADAPTIVE_ENTRY),
    ADAPTIVE_INNER_BIND,
    ADAPTIVE_BIND_RETURN,
    ADAPTIVE_SCHEDULE,
    ADAPTIVE_PLAN,
    ADAPTIVE_TRIAL,
    ADAPTIVE_PLAN_DROP,
    ADAPTIVE_ACCEPT_ROTATE,
    ADAPTIVE_REJECT_ACCOUNT,
    ADAPTIVE_RETURN,
    ADAPTIVE_EXTRACT,
];
const fn adaptive_shell_bytes() -> u64 {
    let roles = NATIVE_RLC_ADAPTIVE_METADATA_ROLES_V1;
    let mut n = 0;
    let mut i = 0;
    while i < roles.len() {
        n = max_role(n, roles[i]);
        i += 1;
    }
    assert!(n as u128 <= u64::MAX as u128);
    n as u64
}
pub const NATIVE_RLC_ADAPTIVE_METADATA_SHELL_BYTES_V1: u64 = adaptive_shell_bytes();

#[cfg(test)]
mod endpoint_regression {
    use super::*;
    #[test]
    fn represented_stop_word_preserved_at_signed_zero_crossing() {
        let policy = NativeRlcAdaptivePolicyV1 {
            start_time: -1.,
            stop_time: -0.,
            h_initial: 1.,
            h_min: 1.,
            h_max: 1.,
            max_accepted_steps: 1,
            max_attempts_per_step: 1,
            max_total_attempts: 1,
            solver: GmresPolicyV1 {
                restart: 1,
                max_iterations: 1,
                relative_tolerance: 1e-14,
                absolute_tolerance: 0.,
                orthogonality_tolerance: 1e-8,
                breakdown_tolerance: 1e-14,
                pivot_tolerance: 1e-14,
            },
        };
        assert_eq!((-1_f64 + 1.).to_bits(), 0_f64.to_bits());
        let out =
            adaptive_proposal(&policy, policy.start_time.to_bits(), None, Basis::Initial).unwrap();
        assert!(out.at_stop);
        assert_eq!(out.trial_time_bits, (-0_f64).to_bits());
        assert_eq!(out.actual_h_bits, 1_f64.to_bits());
        assert_eq!(out.requested_h_bits, 1_f64.to_bits());
        let positive = NativeRlcAdaptivePolicyV1 {
            stop_time: 0.,
            ..policy
        };
        let out = adaptive_proposal(
            &positive,
            positive.start_time.to_bits(),
            None,
            Basis::Initial,
        )
        .unwrap();
        assert_eq!(out.trial_time_bits, 0_f64.to_bits());
        assert!(out.at_stop);
    }
}
