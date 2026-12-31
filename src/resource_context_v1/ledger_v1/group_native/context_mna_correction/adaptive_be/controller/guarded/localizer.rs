//! Bounded localization of actual discrete guarded BE trials. The historical
//! bracket is only provenance and a search ceiling, never a live sign on a
//! different grid. Only the base controller can transfer accepted states.
#![allow(clippy::result_large_err)]
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaAdaptiveBeGuardLocalizerPolicyV1 {
    pub time_tolerance: f64,
    pub max_localization_attempts: u64,
}
type LocalPolicy = NativeMnaAdaptiveBeGuardLocalizerPolicyV1;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NativeMnaAdaptiveBeGuardLocalizerStatusV1 {
    #[default]
    Ready,
    Finished,
    Localized,
    RefinedIntervalClear,
    Stopped(CCode),
}
type LocalStatus = NativeMnaAdaptiveBeGuardLocalizerStatusV1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaAdaptiveBeGuardLocalizerBracketV1 {
    pub left: GuardSample,
    pub right: GuardSample,
    pub width_upper_bits: u64,
    pub trial_midpoint_time_bits: u64,
    pub trial_target_time_bits: u64,
}
type Bracket = NativeMnaAdaptiveBeGuardLocalizerBracketV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaAdaptiveBeGuardLocalizerPlanV1 {
    pub work: WorkPrepayReceiptV1,
    pub cap_time_bits: Option<u64>,
    pub resume: bool,
    pub stop_code: Option<CCode>,
}
type LocalPlan = NativeMnaAdaptiveBeGuardLocalizerPlanV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaAdaptiveBeGuardLocalizerDecisionV1 {
    pub work: WorkPrepayReceiptV1,
    pub bracket: Option<Bracket>,
    pub proposed_status: LocalStatus,
    pub ceiling_time_bits: Option<u64>,
    pub pending_mid_cap_bits: Option<u64>,
}
type LocalDecision = NativeMnaAdaptiveBeGuardLocalizerDecisionV1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeMnaAdaptiveBeGuardLocalizerProgressV1 {
    pub validation: Option<WorkPrepayReceiptV1>,
    pub plan: Option<LocalPlan>,
    pub decision: Option<LocalDecision>,
    pub status: LocalStatus,
    pub localization_attempts: u64,
    pub ceiling_time_bits: Option<u64>,
    pub pending_mid_cap_bits: Option<u64>,
}
type Progress = NativeMnaAdaptiveBeGuardLocalizerProgressV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaAdaptiveBeGuardLocalizerBeginReceiptV1 {
    pub validation: WorkPrepayReceiptV1,
    pub guarded: GuardBeginReceipt,
}
type LocalBeginReceipt = NativeMnaAdaptiveBeGuardLocalizerBeginReceiptV1;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NativeMnaAdaptiveBeGuardLocalizerAdvanceReceiptV1 {
    pub guarded: GuardAdvanceReceipt,
    pub localization: Progress,
}
type LocalAdvanceReceipt = NativeMnaAdaptiveBeGuardLocalizerAdvanceReceiptV1;
#[derive(Debug, PartialEq)]
pub struct NativeMnaAdaptiveBeGuardLocalizerErrorV1 {
    pub guarded: GuardError,
    pub localization: Progress,
}
type LocalError = NativeMnaAdaptiveBeGuardLocalizerErrorV1;

#[derive(Debug)]
pub struct NativeMnaAdaptiveBeGuardLocalizerPermitV1 {
    guarded: GuardPermit,
}
type LocalPermit = NativeMnaAdaptiveBeGuardLocalizerPermitV1;
impl LocalPermit {
    pub fn adaptive_mut(&mut self) -> &mut NativeMnaAdaptiveBePermitV1 {
        self.guarded.adaptive_mut()
    }
    pub fn drive_pwl(&self) -> &NativeMnaDrivePwlPermitV1 {
        self.guarded.drive_pwl()
    }
}

#[derive(Debug)]
struct LocalState {
    policy: LocalPolicy,
    status: LocalStatus,
    // A baseline, not a separate mutable count. The base issued counter
    // cannot decrease, even on a rollback, rejection or failure.
    first_crossing_issued: Option<u64>,
    last_bracket: Option<Bracket>,
    ceiling_time_bits: Option<u64>,
    pending_mid_cap_bits: Option<u64>,
}
impl LocalState {
    fn new(policy: LocalPolicy) -> Self {
        Self {
            policy,
            status: LocalStatus::Ready,
            first_crossing_issued: None,
            last_bracket: None,
            ceiling_time_bits: None,
            pending_mid_cap_bits: None,
        }
    }
    fn checked_attempts(&self, issued: u64) -> Result<u64, SmallCause> {
        self.first_crossing_issued.map_or(Ok(0), |first| {
            issued.checked_sub(first).ok_or_else(invariant)
        })
    }
    // Infallible transfer of an already-authorized base outcome. The
    // checked plan/baseline and monotonic base counter prove this invariant.
    fn attempts(&self, issued: u64) -> u64 {
        self.first_crossing_issued.map_or(0, |first| {
            issued
                .checked_sub(first)
                .expect("opaque localization baseline")
        })
    }
    fn update_progress(&self, issued: u64, progress: &mut Progress) {
        progress.status = self.status;
        progress.localization_attempts = self.attempts(issued);
        progress.ceiling_time_bits = self.ceiling_time_bits;
        progress.pending_mid_cap_bits = self.pending_mid_cap_bits;
    }
}

#[derive(Debug)]
pub struct NativeMnaAdaptiveBeGuardLocalizerV1<'j> {
    guarded: GuardCursor<'j>,
    local: LocalState,
}
type LocalCursor<'j> = NativeMnaAdaptiveBeGuardLocalizerV1<'j>;
impl<'j> LocalCursor<'j> {
    pub fn current(&self) -> &Token<'j> {
        self.guarded.current()
    }
    pub fn older(&self) -> Option<&Token<'j>> {
        self.guarded.older()
    }
    pub fn counters(&self) -> NativeMnaAdaptiveBeControllerCountersV1 {
        self.guarded.counters()
    }
    pub fn next_h(&self) -> f64 {
        self.guarded.next_h()
    }
    pub fn guard(&self) -> Guard {
        self.guarded.guard()
    }
    pub fn status(&self) -> LocalStatus {
        self.local.status
    }
    pub fn localization_attempts(&self) -> u64 {
        self.local.attempts(self.guarded.counters().issued)
    }
    pub fn last_bracket(&self) -> Option<Bracket> {
        self.local.last_bracket
    }
    pub fn ceiling_time_bits(&self) -> Option<u64> {
        self.local.ceiling_time_bits
    }
    pub fn pending_mid_cap_bits(&self) -> Option<u64> {
        self.local.pending_mid_cap_bits
    }
    pub fn into_states(self) -> (Token<'j>, Option<Token<'j>>) {
        self.guarded.into_states()
    }
}

/// Dedicated opt-in lane; it cannot be converted to a mutable ordinary
/// localizer or detached Event permit.
#[derive(Debug)]
pub struct NativeMnaAdaptiveBeGuardEndpointLocalizerPermitV1 {
    localizer: LocalPermit,
}
type EndpointPermit = NativeMnaAdaptiveBeGuardEndpointLocalizerPermitV1;
impl EndpointPermit {
    pub fn adaptive_mut(&mut self) -> &mut NativeMnaAdaptiveBePermitV1 {
        self.localizer.adaptive_mut()
    }
    pub fn drive_pwl(&self) -> &NativeMnaDrivePwlPermitV1 {
        self.localizer.drive_pwl()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1 {
    Ready,
    Finished,
    EndpointReady,
    RefinedIntervalClear,
    Stopped(CCode),
}
type EndpointStatus = NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1;

/// Both actual adjacent private accepted half-step states, through the
/// qualifying second-leg crossing. No public accepted-token extraction.
#[derive(Debug)]
pub struct NativeMnaAdaptiveBeGuardPendingEndpointV1<'j> {
    midpoint: Token<'j>,
    endpoint: Token<'j>,
}
type PendingEndpoint<'j> = NativeMnaAdaptiveBeGuardPendingEndpointV1<'j>;
impl<'j> PendingEndpoint<'j> {
    pub fn midpoint_descriptor(&self) -> NativeMnaDrivenAcceptedStateDescriptorV1 {
        self.midpoint.descriptor()
    }
    pub fn endpoint_descriptor(&self) -> NativeMnaDrivenAcceptedStateDescriptorV1 {
        self.endpoint.descriptor()
    }
    pub fn midpoint_values(&self) -> &PinnedF64V1<'j> {
        self.midpoint.values()
    }
    pub fn endpoint_values(&self) -> &PinnedF64V1<'j> {
        self.endpoint.values()
    }
    pub fn midpoint_as_slice(&self) -> &[f64] {
        self.midpoint.as_slice()
    }
    pub fn endpoint_as_slice(&self) -> &[f64] {
        self.endpoint.as_slice()
    }
}

#[derive(Debug)]
pub struct NativeMnaAdaptiveBeGuardEndpointLocalizerV1<'j> {
    localizer: LocalCursor<'j>,
    pending: Option<PendingEndpoint<'j>>,
}
type EndpointCursor<'j> = NativeMnaAdaptiveBeGuardEndpointLocalizerV1<'j>;
impl<'j> EndpointCursor<'j> {
    pub fn current(&self) -> &Token<'j> {
        self.localizer.current()
    }
    pub fn older(&self) -> Option<&Token<'j>> {
        self.localizer.older()
    }
    pub fn counters(&self) -> NativeMnaAdaptiveBeControllerCountersV1 {
        self.localizer.counters()
    }
    pub fn next_h(&self) -> f64 {
        self.localizer.next_h()
    }
    pub fn guard(&self) -> Guard {
        self.localizer.guard()
    }
    pub fn localization_attempts(&self) -> u64 {
        self.localizer.localization_attempts()
    }
    pub fn last_bracket(&self) -> Option<Bracket> {
        self.localizer.last_bracket()
    }
    pub fn ceiling_time_bits(&self) -> Option<u64> {
        self.localizer.ceiling_time_bits()
    }
    pub fn pending_mid_cap_bits(&self) -> Option<u64> {
        self.localizer.pending_mid_cap_bits()
    }
    pub fn status(&self) -> EndpointStatus {
        match self.localizer.status() {
            LocalStatus::Ready => EndpointStatus::Ready,
            LocalStatus::Finished => EndpointStatus::Finished,
            LocalStatus::Localized if self.pending.is_some() => EndpointStatus::EndpointReady,
            LocalStatus::Localized => EndpointStatus::Stopped(CCode::Invariant),
            LocalStatus::RefinedIntervalClear => EndpointStatus::RefinedIntervalClear,
            LocalStatus::Stopped(code) => EndpointStatus::Stopped(code),
        }
    }
    pub fn pending_endpoint(&self) -> Option<&PendingEndpoint<'j>> {
        self.pending.as_ref()
    }
    pub fn into_parts(self) -> (Token<'j>, Option<Token<'j>>, Option<PendingEndpoint<'j>>) {
        let (current, older) = self.localizer.into_states();
        (current, older, self.pending)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaAdaptiveBeGuardEndpointRetentionReceiptV1 {
    pub midpoint_lineage_id: u64,
    pub endpoint_lineage_id: u64,
    pub midpoint_owner_id: ResourceOwnerIdV1,
    pub endpoint_owner_id: ResourceOwnerIdV1,
}
type RetentionReceipt = NativeMnaAdaptiveBeGuardEndpointRetentionReceiptV1;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaAdaptiveBeGuardEndpointLocalizerAdvanceReceiptV1 {
    pub localizer: LocalAdvanceReceipt,
    pub status: EndpointStatus,
    pub retained: Option<RetentionReceipt>,
}
type EndpointAdvanceReceipt = NativeMnaAdaptiveBeGuardEndpointLocalizerAdvanceReceiptV1;
#[derive(Debug, PartialEq)]
pub struct NativeMnaAdaptiveBeGuardEndpointLocalizerErrorV1 {
    pub localizer: LocalError,
    pub status: EndpointStatus,
}
type EndpointError = NativeMnaAdaptiveBeGuardEndpointLocalizerErrorV1;
type EndpointStartResult<'j> =
    Result<(EndpointCursor<'j>, LocalBeginReceipt), (Token<'j>, LocalError)>;
type EndpointAdvanceResult = Result<EndpointAdvanceReceipt, EndpointError>;

const LOCALIZER_VALIDATE: u64 = 64;
const LOCALIZATION_PLAN: u64 = 64;
const LOCALIZATION_DECISION: u64 = 64;
type LocalStartResult<'j> = Result<(LocalCursor<'j>, LocalBeginReceipt), (Token<'j>, LocalError)>;
type LocalAdvanceResult = Result<LocalAdvanceReceipt, LocalError>;

#[cold]
#[inline(never)]
fn local_error(guarded: GuardError, localization: Progress) -> LocalError {
    LocalError {
        guarded,
        localization,
    }
}
#[cold]
#[inline(never)]
fn local_validation_error(fault: PhaseFault, receipt: &CReceipt) -> LocalError {
    local_error(
        guarded_error(fault.public(receipt), GuardReceipt::default()),
        Progress::default(),
    )
}

impl JobBudgetV1 {
    #[allow(clippy::too_many_arguments)]
    pub fn begin_native_mna_adaptive_be_guard_localizer_v1<'j>(
        &'j self,
        permit: &mut LocalPermit,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: Token<'j>,
        policy: NativeMnaAdaptiveBeControllerPolicyV1,
        guard: Guard,
        localization_policy: LocalPolicy,
        cancel: &AtomicBool,
    ) -> LocalStartResult<'j> {
        let receipt = CReceipt::default();
        if let Err(error) = cauthenticate(
            self,
            &permit.guarded.controller,
            structure,
            program,
            &previous,
            cancel,
            &receipt,
        ) {
            return Err((
                previous,
                local_error(
                    guarded_error(error, GuardReceipt::default()),
                    Progress::default(),
                ),
            ));
        }
        let (_, validation) = match paid(
            self,
            cancel,
            CStage::LocalizerValidate,
            None,
            LOCALIZER_VALIDATE,
            || {
                let width = localization_policy.time_tolerance;
                if !width.is_finite() || width <= 0. {
                    return Err(cinput(
                        CCode::InvalidLocalizationWidth,
                        Some(width.to_bits()),
                    ));
                }
                Ok(())
            },
        ) {
            Ok(value) => value,
            Err(fault) => return Err((previous, local_validation_error(fault, &receipt))),
        };
        match self.start_guarded_authenticated(
            structure, program, previous, policy, guard, cancel, &receipt,
        ) {
            Ok((guarded, begun)) => Ok((
                LocalCursor {
                    guarded,
                    local: LocalState::new(localization_policy),
                },
                LocalBeginReceipt {
                    validation,
                    guarded: begun,
                },
            )),
            Err((previous, error)) => Err((
                previous,
                local_error(
                    error,
                    Progress {
                        validation: Some(validation),
                        ..Progress::default()
                    },
                ),
            )),
        }
    }
}

// The plan validates retained history without rereading any scalar. If a
// candidate is from the second half its left sample is provisional, so the
// authentic current is identified by that sample's predecessor and step.
fn validate_pending_prior(bracket: &Bracket, cursor: &CCursor<'_>) -> Result<(), SmallCause> {
    let current = &cursor.current.state.descriptor;
    let mid = bracket.trial_midpoint_time_bits;
    if bracket.right.time_bits == mid {
        if bracket.left.time_bits != current.time_bits
            || bracket.left.lineage_id != current.lineage_id
            || bracket.left.step_index != current.step_index
            || bracket.left.x_owner_id != current.x_owner_id
        {
            return Err(invariant());
        }
    } else if bracket.left.time_bits != mid
        || bracket.left.predecessor_lineage_id != Some(current.lineage_id)
        || current.step_index.checked_add(1) != Some(bracket.left.step_index)
        || bracket.right.time_bits != bracket.trial_target_time_bits
    {
        return Err(invariant());
    }
    Ok(())
}
#[derive(Clone, Copy)]
struct PlanData {
    cap_time_bits: Option<u64>,
    resume: bool,
    stop_code: Option<CCode>,
}
fn prepare_plan(local: &LocalState, cursor: &CCursor<'_>) -> Result<PlanData, SmallCause> {
    let count = local.checked_attempts(cursor.counters.issued)?;
    let time = f64::from_bits(cursor.current.state.descriptor.time_bits);
    let cap_bits = local.pending_mid_cap_bits.or(local.ceiling_time_bits);
    if !time.is_finite() || local.status != LocalStatus::Ready {
        return Err(invariant());
    }
    match (
        local.first_crossing_issued,
        &local.last_bracket,
        local.ceiling_time_bits,
    ) {
        (None, None, None) if local.pending_mid_cap_bits.is_none() => {}
        (Some(_), Some(bracket), Some(ceiling_bits)) if ceiling_bits == bracket.right.time_bits => {
            let ceiling = f64::from_bits(ceiling_bits);
            let cap = f64::from_bits(cap_bits.ok_or_else(invariant)?);
            let remaining = cap - time;
            if !ceiling.is_finite()
                || !cap.is_finite()
                || cap > ceiling
                || cap <= time
                || !remaining.is_finite()
                || remaining <= 0.
            {
                return Err(invariant());
            }
            if let Some(pending) = local.pending_mid_cap_bits {
                let target = f64::from_bits(bracket.trial_target_time_bits);
                if pending != bracket.trial_midpoint_time_bits
                    || !target.is_finite()
                    || cap >= target
                {
                    return Err(invariant());
                }
                validate_pending_prior(bracket, cursor)?;
            }
        }
        _ => return Err(invariant()),
    }
    let resume = match cursor.status {
        Status::Ready => false,
        Status::Stopped(CCode::GuardCrossing) if local.pending_mid_cap_bits.is_some() => true,
        _ => return Err(invariant()),
    };
    let stop_code = if cursor.counters.issued >= cursor.policy.max_total_attempts {
        Some(CCode::AttemptLimit)
    } else if local.first_crossing_issued.is_some()
        && count >= local.policy.max_localization_attempts
    {
        Some(CCode::LocalizationLimit)
    } else if cap_bits.is_some_and(|bits| f64::from_bits(bits) - time < cursor.policy.minimum_h) {
        Some(CCode::MinStep)
    } else {
        None
    };
    Ok(PlanData {
        cap_time_bits: cap_bits,
        resume: resume && stop_code.is_none(),
        stop_code,
    })
}

#[derive(Clone, Copy)]
struct DecisionData {
    bracket: Option<Bracket>,
    status: LocalStatus,
    ceiling_time_bits: Option<u64>,
    pending_mid_cap_bits: Option<u64>,
}
fn make_bracket(evidence: &GuardReceipt, trial: &Receipt) -> Result<Bracket, SmallCause> {
    let crossing = evidence.crossing.ok_or_else(invariant)?;
    let (left_index, right_index) = (
        usize::from(crossing.left_sample),
        usize::from(crossing.right_sample),
    );
    if !matches!((left_index, right_index), (0, 1) | (1, 2)) {
        return Err(invariant());
    }
    let grid = trial.grid.as_ref().ok_or_else(invariant)?;
    let left = evidence.samples[left_index].ok_or_else(invariant)?;
    let right = evidence.samples[right_index].ok_or_else(invariant)?;
    let (expected_left, expected_right) = if left_index == 0 {
        (grid.previous_time_bits, grid.midpoint_time_bits)
    } else {
        (grid.midpoint_time_bits, grid.target_time_bits)
    };
    let a = f64::from_bits(left.time_bits);
    let b = f64::from_bits(right.time_bits);
    if left.time_bits != expected_left
        || right.time_bits != expected_right
        || !a.is_finite()
        || !b.is_finite()
        || a >= b
        || right.predecessor_lineage_id != Some(left.lineage_id)
        || left.step_index.checked_add(1) != Some(right.step_index)
    {
        return Err(invariant());
    }
    let width = directed_add(b, -a, true).ok_or_else(invariant)?;
    if !width.is_finite() || width <= 0. {
        return Err(invariant());
    }
    Ok(Bracket {
        left,
        right,
        width_upper_bits: width.to_bits(),
        trial_midpoint_time_bits: grid.midpoint_time_bits,
        trial_target_time_bits: grid.target_time_bits,
    })
}
fn prepare_decision(
    local: &LocalState,
    cursor: &CCursor<'_>,
    evidence: &GuardReceipt,
    trial: &Receipt,
    crossed: bool,
    require_fine_endpoint: bool,
) -> Result<DecisionData, SmallCause> {
    let count = local.checked_attempts(cursor.counters.issued)?;
    let inherited_exhausted = cursor.counters.issued >= cursor.policy.max_total_attempts;
    let grid = trial.grid.as_ref().ok_or_else(invariant)?;
    let target = f64::from_bits(grid.target_time_bits);
    let midpoint = f64::from_bits(grid.midpoint_time_bits);
    let current = f64::from_bits(cursor.current.state.descriptor.time_bits);
    if local.status != LocalStatus::Ready
        || cursor.status != Status::Ready
        || grid.previous_time_bits != cursor.current.state.descriptor.time_bits
        || !current.is_finite()
        || !midpoint.is_finite()
        || !target.is_finite()
        || current >= midpoint
        || midpoint >= target
        || local
            .ceiling_time_bits
            .is_some_and(|c| target > f64::from_bits(c))
        || local
            .pending_mid_cap_bits
            .is_some_and(|c| target > f64::from_bits(c))
        || crossed != evidence.crossing.is_some()
    {
        return Err(invariant());
    }
    if crossed {
        let bracket = make_bracket(evidence, trial)?;
        let ceiling = f64::from_bits(bracket.right.time_bits);
        if midpoint > ceiling
            || local
                .ceiling_time_bits
                .is_some_and(|c| ceiling > f64::from_bits(c))
        {
            return Err(invariant());
        }
        let fine_crossing = !require_fine_endpoint
            || evidence
                .crossing
                .is_some_and(|c| (c.left_sample, c.right_sample) == (1, 2));
        let status = if fine_crossing
            && f64::from_bits(bracket.width_upper_bits) <= local.policy.time_tolerance
        {
            LocalStatus::Localized
        } else if inherited_exhausted {
            LocalStatus::Stopped(CCode::AttemptLimit)
        } else if count >= local.policy.max_localization_attempts {
            LocalStatus::Stopped(CCode::LocalizationLimit)
        } else {
            LocalStatus::Ready
        };
        return Ok(DecisionData {
            bracket: Some(bracket),
            status,
            ceiling_time_bits: Some(bracket.right.time_bits),
            pending_mid_cap_bits: (status == LocalStatus::Ready).then_some(grid.midpoint_time_bits),
        });
    }
    if evidence.samples.iter().any(Option::is_none) {
        return Err(invariant());
    }
    let status = if local
        .ceiling_time_bits
        .is_some_and(|c| target == f64::from_bits(c))
    {
        LocalStatus::RefinedIntervalClear
    } else if target == cursor.policy.end_time {
        if local.ceiling_time_bits.is_some() {
            return Err(invariant());
        }
        LocalStatus::Finished
    } else if inherited_exhausted {
        LocalStatus::Stopped(CCode::AttemptLimit)
    } else if local.first_crossing_issued.is_some()
        && count >= local.policy.max_localization_attempts
    {
        LocalStatus::Stopped(CCode::LocalizationLimit)
    } else {
        LocalStatus::Ready
    };
    Ok(DecisionData {
        bracket: None,
        status,
        ceiling_time_bits: local.ceiling_time_bits,
        pending_mid_cap_bits: None,
    })
}

// A zero-sized ordinary lane preserves the original role and behavior.
// Only the opt-in phase can move the actual crossed pair, following the
// paid shared decision; never return or reconstruct a discarded token.
trait EndpointRetention<'j> {
    const REQUIRE_FINE: bool;
    fn transfer(&mut self, keep: bool, midpoint: Token<'j>, final_state: Token<'j>);
}
struct NoEndpoint;
impl<'j> EndpointRetention<'j> for NoEndpoint {
    const REQUIRE_FINE: bool = false;
    #[inline(always)]
    fn transfer(&mut self, _: bool, midpoint: Token<'j>, final_state: Token<'j>) {
        drop(midpoint);
        drop(final_state);
    }
}
struct RetainEndpoint<'a, 'j> {
    pending: &'a mut Option<PendingEndpoint<'j>>,
    receipt: &'a mut Option<RetentionReceipt>,
}
impl<'j> EndpointRetention<'j> for RetainEndpoint<'_, 'j> {
    const REQUIRE_FINE: bool = true;
    #[inline(always)]
    fn transfer(&mut self, keep: bool, midpoint: Token<'j>, endpoint: Token<'j>) {
        if keep {
            // The genuine local decision was sealed and the actual base
            // Decision64 applied. Only a second-leg qualifying proposal
            // can get here with keep=true; the pending slot was empty.
            *self.receipt = Some(RetentionReceipt {
                midpoint_lineage_id: midpoint.state.descriptor.lineage_id,
                endpoint_lineage_id: endpoint.state.descriptor.lineage_id,
                midpoint_owner_id: midpoint.values().owner_id(),
                endpoint_owner_id: endpoint.values().owner_id(),
            });
            *self.pending = Some(PendingEndpoint { midpoint, endpoint });
        } else {
            drop(midpoint);
            drop(endpoint);
        }
    }
}
struct LocalPhase<'a, T = NoEndpoint> {
    guarded: GuardedPhase<'a>,
    local: &'a mut LocalState,
    progress: &'a mut Progress,
    retention: T,
}
impl<'j, T: EndpointRetention<'j>> GuardPhase<'j> for LocalPhase<'_, T> {
    #[inline(never)]
    fn after_auth(
        &mut self,
        job: &JobBudgetV1,
        cursor: &mut CCursor<'_>,
        cancel: &AtomicBool,
    ) -> Result<bool, PhaseFault> {
        if self.local.status != LocalStatus::Ready {
            return Ok(false);
        }
        let (plan, work) = paid(
            job,
            cancel,
            CStage::LocalizationPlan,
            None,
            LOCALIZATION_PLAN,
            || prepare_plan(self.local, cursor),
        )?;
        self.progress.plan = Some(LocalPlan {
            work,
            cap_time_bits: plan.cap_time_bits,
            resume: plan.resume,
            stop_code: plan.stop_code,
        });
        if let Some(code) = plan.stop_code {
            self.local.status = LocalStatus::Stopped(code);
            return Ok(false);
        }
        if plan.resume {
            // This is the only internal transition from an authentic
            // GuardCrossing. The sealed plan authorizes it without changing
            // the history, counters, h, or source/program authority.
            cursor.status = Status::Ready;
        }
        Ok(true)
    }
    #[inline(always)]
    fn extra_cap(&self) -> Option<f64> {
        self.progress
            .plan
            .and_then(|p| p.cap_time_bits)
            .map(f64::from_bits)
    }
    #[inline(never)]
    fn check(
        &mut self,
        job: &JobBudgetV1,
        current: &Token<'_>,
        midpoint: &Token<'_>,
        final_state: &Token<'_>,
        trial: &Receipt,
        cancel: &AtomicBool,
    ) -> Result<bool, PhaseFault> {
        self.guarded
            .check(job, current, midpoint, final_state, trial, cancel)
    }
    #[inline(never)]
    fn before_decision(
        &mut self,
        job: &JobBudgetV1,
        cursor: &CCursor<'_>,
        trial: &Receipt,
        crossed: bool,
        cancel: &AtomicBool,
    ) -> Result<(), PhaseFault> {
        let (d, work) = paid(
            job,
            cancel,
            CStage::LocalizationDecision,
            None,
            LOCALIZATION_DECISION,
            || {
                prepare_decision(
                    self.local,
                    cursor,
                    self.guarded.evidence,
                    trial,
                    crossed,
                    T::REQUIRE_FINE,
                )
            },
        )?;
        // Proposed evidence is real after seal, but only the genuine base
        // Decision64 authorizes transfer of localizer persistent state.
        self.progress.decision = Some(LocalDecision {
            work,
            bracket: d.bracket,
            proposed_status: d.status,
            ceiling_time_bits: d.ceiling_time_bits,
            pending_mid_cap_bits: d.pending_mid_cap_bits,
        });
        Ok(())
    }
    #[inline(always)]
    fn retain_crossed_pair(&mut self, midpoint: Token<'j>, final_state: Token<'j>) {
        let keep = self
            .progress
            .decision
            .is_some_and(|d| d.proposed_status == LocalStatus::Localized);
        self.retention.transfer(keep, midpoint, final_state);
    }
}

impl LocalState {
    // Called exclusively after the authentic base advance returns success.
    // No fee/cancel check/fallible operation may follow the actual commit.
    fn transfer_success(&mut self, base: &CCursor<'_>, progress: &Progress) {
        if let Some(d) = progress.decision {
            if let Some(bracket) = d.bracket {
                self.first_crossing_issued
                    .get_or_insert(base.counters.issued);
                self.last_bracket = Some(bracket);
            }
            self.ceiling_time_bits = d.ceiling_time_bits;
            self.pending_mid_cap_bits = d.pending_mid_cap_bits;
            self.status = d.proposed_status;
        } else if self.status == LocalStatus::Ready {
            // No local decision: real rejected trial or no-trial base stop.
            self.status = match base.status {
                Status::Ready
                    if self.first_crossing_issued.is_some()
                        && self.attempts(base.counters.issued)
                            >= self.policy.max_localization_attempts =>
                {
                    LocalStatus::Stopped(CCode::LocalizationLimit)
                }
                Status::Ready => LocalStatus::Ready,
                Status::Finished => LocalStatus::Finished,
                Status::Stopped(code) => LocalStatus::Stopped(code),
            };
        }
    }
    fn transfer_failure(&mut self, base: &CCursor<'_>, stage: CStage) {
        self.status = match stage {
            // Auth errors, including terminal repeat, do not alter cursor.
            CStage::Entry | CStage::Bind => self.status,
            CStage::LocalizationPlan => LocalStatus::Stopped(CCode::LocalizationPlanFailure),
            CStage::LocalizationDecision => {
                LocalStatus::Stopped(CCode::LocalizationDecisionFailure)
            }
            _ => match base.status {
                Status::Stopped(code) => LocalStatus::Stopped(code),
                _ => self.status,
            },
        };
    }
}
impl JobBudgetV1 {
    pub fn advance_native_mna_adaptive_be_guard_localizer_v1<'j>(
        &'j self,
        permit: &mut LocalPermit,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        cursor: &mut LocalCursor<'j>,
        cancel: &AtomicBool,
    ) -> LocalAdvanceResult {
        self.advance_localizer_inner(permit, structure, program, cursor, cancel, NoEndpoint)
    }

    #[allow(clippy::too_many_arguments)]
    fn advance_localizer_inner<'j, T: EndpointRetention<'j>>(
        &'j self,
        permit: &mut LocalPermit,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        cursor: &mut LocalCursor<'j>,
        cancel: &AtomicBool,
        retention: T,
    ) -> LocalAdvanceResult {
        let mut receipt = LocalAdvanceReceipt::default();
        receipt
            .guarded
            .controller
            .update(&cursor.guarded.controller);
        let mut failure = None;
        let mut phase = LocalPhase {
            guarded: GuardedPhase {
                guard: &cursor.guarded.guard,
                evidence: &mut receipt.guarded.guard,
            },
            local: &mut cursor.local,
            progress: &mut receipt.localization,
            retention,
        };
        match self.advance_adaptive_inner(
            &mut permit.guarded.controller,
            structure,
            program,
            &mut cursor.guarded.controller,
            cancel,
            &mut receipt.guarded.controller,
            &mut failure,
            &mut phase,
        ) {
            Ok(()) => {
                cursor
                    .local
                    .transfer_success(&cursor.guarded.controller, &receipt.localization);
                cursor.local.update_progress(
                    cursor.guarded.controller.counters.issued,
                    &mut receipt.localization,
                );
                Ok(receipt)
            }
            Err(ControllerStop) => {
                let error = failure
                    .take()
                    .expect("native localizer missing first failure");
                cursor
                    .local
                    .transfer_failure(&cursor.guarded.controller, error.stage);
                cursor.local.update_progress(
                    cursor.guarded.controller.counters.issued,
                    &mut receipt.localization,
                );
                Err(local_error(
                    guarded_error(error, receipt.guarded.guard),
                    receipt.localization,
                ))
            }
        }
    }
}

impl JobBudgetV1 {
    #[allow(clippy::too_many_arguments)]
    pub fn begin_native_mna_adaptive_be_guard_endpoint_localizer_v1<'j>(
        &'j self,
        permit: &mut EndpointPermit,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: Token<'j>,
        policy: NativeMnaAdaptiveBeControllerPolicyV1,
        guard: Guard,
        localization_policy: LocalPolicy,
        cancel: &AtomicBool,
    ) -> EndpointStartResult<'j> {
        self.begin_native_mna_adaptive_be_guard_localizer_v1(
            &mut permit.localizer,
            structure,
            program,
            previous,
            policy,
            guard,
            localization_policy,
            cancel,
        )
        .map(|(localizer, receipt)| {
            (
                EndpointCursor {
                    localizer,
                    pending: None,
                },
                receipt,
            )
        })
    }

    pub fn advance_native_mna_adaptive_be_guard_endpoint_localizer_v1<'j>(
        &'j self,
        permit: &mut EndpointPermit,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        cursor: &mut EndpointCursor<'j>,
        cancel: &AtomicBool,
    ) -> EndpointAdvanceResult {
        let mut retained = None;
        let result = self.advance_localizer_inner(
            &mut permit.localizer,
            structure,
            program,
            &mut cursor.localizer,
            cancel,
            RetainEndpoint {
                pending: &mut cursor.pending,
                receipt: &mut retained,
            },
        );
        let status = cursor.status();
        match result {
            Ok(localizer) => Ok(EndpointAdvanceReceipt {
                localizer,
                status,
                retained,
            }),
            Err(localizer) => Err(EndpointError { localizer, status }),
        }
    }
}

// Phase-separated real inline lifetime roles. The nested guard roles already
// account for their ContextInner, retained base tokens and private pair;
// layer only the localizer delta, immutable policy and bounded progress.
const LOCAL_DELTA: usize = size_of::<LocalCursor>() - size_of::<GuardCursor>()
    + size_of::<LocalPermit>()
    - size_of::<GuardPermit>();
const LOCAL_PROGRESS: usize =
    size_of::<Progress>() + size_of::<LocalPhase>() + size_of::<&mut LocalPhase>();
const LOCAL_BEGIN_DATA: usize =
    size_of::<LocalPolicy>() + size_of::<Progress>() + size_of::<Option<WorkPrepayReceiptV1>>();
const LOCAL_PLAN_DATA: usize = size_of::<PlanData>()
    + size_of::<Result<PlanData, SmallCause>>()
    + size_of::<&LocalState>()
    + size_of::<&CCursor>()
    + size_of::<&Bracket>()
    + size_of::<[f64; 5]>()
    + size_of::<Option<u64>>()
    + size_of::<u64>();
const LOCAL_DECISION_DATA: usize = size_of::<DecisionData>()
    + size_of::<Result<DecisionData, SmallCause>>()
    + size_of::<Bracket>()
    + size_of::<Option<Bracket>>()
    + size_of::<GuardSample>() * 2
    + size_of::<&GuardReceipt>()
    + size_of::<&LocalState>()
    + size_of::<&CCursor>()
    + size_of::<&Receipt>()
    + size_of::<&NativeMnaAdaptiveBeGridV1>()
    + size_of::<[f64; 8]>()
    + size_of::<[usize; 2]>();
const LOCAL_COLD_RETURN: usize = size_of::<LocalError>()
    + size_of::<GuardError>()
    + size_of::<Progress>()
    + size_of::<Option<CError>>()
    + size_of::<ContextInner>();
pub const NATIVE_MNA_ADAPTIVE_BE_GUARD_LOCALIZER_METADATA_ROLES_V1: [usize; 6] = [
    GUARD_BEGIN + LOCAL_DELTA + LOCAL_BEGIN_DATA + max_role(C_AUTH, METER),
    LOCAL_DELTA
        + LOCAL_BEGIN_DATA
        + max_roles(NATIVE_MNA_ADAPTIVE_BE_GUARDED_CONTROLLER_METADATA_ROLES_V1),
    GUARD_BEGIN
        + LOCAL_DELTA
        + LOCAL_BEGIN_DATA
        + LOCAL_COLD_RETURN
        + size_of::<LocalStartResult>(),
    LOCAL_DELTA
        + LOCAL_PROGRESS
        + max_roles(NATIVE_MNA_ADAPTIVE_BE_GUARDED_CONTROLLER_METADATA_ROLES_V1),
    GUARD_ADVANCE + LOCAL_DELTA + LOCAL_PROGRESS + LOCAL_PLAN_DATA + METER,
    max_role(
        GUARD_ADVANCE
            + LOCAL_DELTA
            + LOCAL_PROGRESS
            + size_of::<NativeMnaAdaptiveBeOutcomeV1>()
            + size_of::<Receipt>()
            + LOCAL_DECISION_DATA
            + METER,
        GUARD_ADVANCE
            + LOCAL_DELTA
            + LOCAL_PROGRESS
            + LOCAL_COLD_RETURN
            + size_of::<LocalAdvanceResult>(),
    ),
];
pub const NATIVE_MNA_ADAPTIVE_BE_GUARD_LOCALIZER_METADATA_SHELL_BYTES_V1: u64 = {
    let m = max_role(
        NATIVE_MNA_ADAPTIVE_BE_GUARDED_CONTROLLER_METADATA_SHELL_BYTES_V1 as usize,
        max_roles(NATIVE_MNA_ADAPTIVE_BE_GUARD_LOCALIZER_METADATA_ROLES_V1),
    );
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
// Actual opaque pair slot is inline, empty during a new lower trial and
// populated only at terminal transfer. A terminal call authenticates
// without another trial. Account for the slot once, not another solver.
const ENDPOINT_DELTA: usize = size_of::<EndpointCursor>() - size_of::<LocalCursor>()
    + size_of::<EndpointPermit>()
    - size_of::<LocalPermit>();
const ENDPOINT_BEGIN_RETURN_DELTA: usize =
    size_of::<EndpointStartResult>() - size_of::<LocalStartResult>();
const ENDPOINT_ARGUMENTS: usize =
    size_of::<&mut EndpointPermit>() + size_of::<&mut EndpointCursor>();
const ENDPOINT_PHASE_DELTA: usize =
    size_of::<LocalPhase<'static, RetainEndpoint<'static, 'static>>>() - size_of::<LocalPhase>();
const ENDPOINT_RETURN_DELTA: usize =
    size_of::<EndpointAdvanceResult>() - size_of::<LocalAdvanceResult>();
const ENDPOINT_STATUS_RECEIPT: usize =
    size_of::<EndpointStatus>() + size_of::<Option<RetentionReceipt>>();
const ENDPOINT_ADVANCE: usize =
    ENDPOINT_DELTA + ENDPOINT_ARGUMENTS + ENDPOINT_PHASE_DELTA + ENDPOINT_STATUS_RECEIPT;
pub const NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_LOCALIZER_METADATA_ROLES_V1: [usize; 7] = [
    NATIVE_MNA_ADAPTIVE_BE_GUARD_LOCALIZER_METADATA_ROLES_V1[0] + size_of::<&mut EndpointPermit>(),
    NATIVE_MNA_ADAPTIVE_BE_GUARD_LOCALIZER_METADATA_ROLES_V1[1] + size_of::<&mut EndpointPermit>(),
    NATIVE_MNA_ADAPTIVE_BE_GUARD_LOCALIZER_METADATA_ROLES_V1[2]
        + size_of::<&mut EndpointPermit>()
        + ENDPOINT_BEGIN_RETURN_DELTA,
    NATIVE_MNA_ADAPTIVE_BE_GUARD_LOCALIZER_METADATA_ROLES_V1[3] + ENDPOINT_ADVANCE,
    NATIVE_MNA_ADAPTIVE_BE_GUARD_LOCALIZER_METADATA_ROLES_V1[4] + ENDPOINT_ADVANCE,
    NATIVE_MNA_ADAPTIVE_BE_GUARD_LOCALIZER_METADATA_ROLES_V1[5]
        + ENDPOINT_ADVANCE
        + ENDPOINT_RETURN_DELTA,
    // Terminal return/cleanup: the pair is already in the priced slot;
    // no further lower arithmetic, and only one actual pin destructor.
    size_of::<EndpointCursor>()
        + size_of::<EndpointPermit>()
        + ENDPOINT_ARGUMENTS
        + size_of::<EndpointAdvanceResult>()
        + size_of::<ContextInner>()
        + NORMAL_PIN_CLEANUP,
];
pub const NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_LOCALIZER_METADATA_SHELL_BYTES_V1: u64 = {
    let max = max_role(
        NATIVE_MNA_ADAPTIVE_BE_GUARD_LOCALIZER_METADATA_SHELL_BYTES_V1 as usize,
        max_roles(NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_LOCALIZER_METADATA_ROLES_V1),
    );
    assert!(max as u128 <= u64::MAX as u128);
    max as u64
};
pub fn quote_native_mna_adaptive_be_guard_endpoint_localizer_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> R<ResourceContextQuoteV1> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_LOCALIZER_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_adaptive_be_guard_endpoint_localizer_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> R<(ResourceContextV1, EndpointPermit)> {
    let (context, guarded) = create_guarded_context_with_shell_v1(
        request,
        slots,
        cancel,
        NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_LOCALIZER_METADATA_SHELL_BYTES_V1,
    )?;
    Ok((
        context,
        EndpointPermit {
            localizer: LocalPermit { guarded },
        },
    ))
}

pub fn quote_native_mna_adaptive_be_guard_localizer_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> R<ResourceContextQuoteV1> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_ADAPTIVE_BE_GUARD_LOCALIZER_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_adaptive_be_guard_localizer_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> R<(ResourceContextV1, LocalPermit)> {
    let (context, guarded) = create_guarded_context_with_shell_v1(
        request,
        slots,
        cancel,
        NATIVE_MNA_ADAPTIVE_BE_GUARD_LOCALIZER_METADATA_SHELL_BYTES_V1,
    )?;
    Ok((context, LocalPermit { guarded }))
}
