//! One authenticated state-coordinate guard at the actual private accepted
//! pair boundary. A crossing is a discrete witness, not a continuous root.
#![allow(clippy::result_large_err)]
use super::*;
mod localizer;
pub use localizer::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaAdaptiveBeGuardDirectionV1 {
    Rising,
    Falling,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaAdaptiveBeGuardV1 {
    pub index: u64,
    pub unit: NativeMnaAdaptiveBeUnitV1,
    pub direction: NativeMnaAdaptiveBeGuardDirectionV1,
    pub threshold: f64,
}
type Guard = NativeMnaAdaptiveBeGuardV1;
#[derive(Debug)]
pub struct NativeMnaAdaptiveBeGuardedControllerPermitV1 {
    controller: NativeMnaAdaptiveBeControllerPermitV1,
}
type GuardPermit = NativeMnaAdaptiveBeGuardedControllerPermitV1;
impl GuardPermit {
    pub fn adaptive_mut(&mut self) -> &mut NativeMnaAdaptiveBePermitV1 {
        self.controller.adaptive_mut()
    }
    pub fn drive_pwl(&self) -> &NativeMnaDrivePwlPermitV1 {
        self.controller.drive_pwl()
    }
}
#[derive(Debug)]
pub struct NativeMnaAdaptiveBeGuardedControllerV1<'j> {
    controller: NativeMnaAdaptiveBeControllerV1<'j>,
    guard: Guard,
}
type GuardCursor<'j> = NativeMnaAdaptiveBeGuardedControllerV1<'j>;
impl<'j> GuardCursor<'j> {
    pub fn current(&self) -> &Token<'j> {
        self.controller.current()
    }
    pub fn older(&self) -> Option<&Token<'j>> {
        self.controller.older()
    }
    pub fn status(&self) -> Status {
        self.controller.status()
    }
    pub fn counters(&self) -> NativeMnaAdaptiveBeControllerCountersV1 {
        self.controller.counters()
    }
    pub fn next_h(&self) -> f64 {
        self.controller.next_h()
    }
    pub fn guard(&self) -> Guard {
        self.guard
    }
    pub fn into_states(self) -> (Token<'j>, Option<Token<'j>>) {
        self.controller.into_states()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaAdaptiveBeGuardedBeginReceiptV1 {
    pub guard_validation: WorkPrepayReceiptV1,
    pub start: WorkPrepayReceiptV1,
}
type GuardBeginReceipt = NativeMnaAdaptiveBeGuardedBeginReceiptV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaAdaptiveBeGuardSampleV1 {
    pub lineage_id: u64,
    pub predecessor_lineage_id: Option<u64>,
    pub step_index: u64,
    pub time_bits: u64,
    pub value_bits: u64,
    pub x_owner_id: ResourceOwnerIdV1,
    pub work: WorkPrepayReceiptV1,
}
type GuardSample = NativeMnaAdaptiveBeGuardSampleV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaAdaptiveBeGuardCrossingV1 {
    pub left_sample: u8,
    pub right_sample: u8,
}
type Crossing = NativeMnaAdaptiveBeGuardCrossingV1;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeMnaAdaptiveBeGuardReceiptV1 {
    pub validation: Option<WorkPrepayReceiptV1>,
    pub samples: [Option<GuardSample>; 3],
    pub crossing: Option<Crossing>,
}
type GuardReceipt = NativeMnaAdaptiveBeGuardReceiptV1;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NativeMnaAdaptiveBeGuardedAdvanceReceiptV1 {
    pub controller: CReceipt,
    pub guard: GuardReceipt,
}
type GuardAdvanceReceipt = NativeMnaAdaptiveBeGuardedAdvanceReceiptV1;
#[derive(Debug, PartialEq)]
pub struct NativeMnaAdaptiveBeGuardedControllerErrorV1 {
    pub controller: CError,
    pub guard: GuardReceipt,
}
type GuardError = NativeMnaAdaptiveBeGuardedControllerErrorV1;
type GuardStartResult<'j> = Result<(GuardCursor<'j>, GuardBeginReceipt), (Token<'j>, GuardError)>;
type GuardAdvanceResult = Result<GuardAdvanceReceipt, GuardError>;

const GUARD_VALIDATE: u64 = 64;
const GUARD_READ: u64 = 32;
fn coordinate_unit(nodes: u64, index: u64) -> NativeMnaAdaptiveBeUnitV1 {
    if index < nodes {
        NativeMnaAdaptiveBeUnitV1::Voltage
    } else {
        NativeMnaAdaptiveBeUnitV1::Ampere
    }
}
fn validate_guard(
    structure: &NativeMnaStructureV1<'_>,
    current: &Token<'_>,
    guard: Guard,
) -> Result<(), SmallCause> {
    let source = &structure.receipt_ref().source;
    // Authenticated shape contradictions are not mistaken for bad input.
    if &current.state.descriptor.source != source
        || u64::try_from(current.as_slice().len()).ok() != Some(source.unknowns)
        || current.state.descriptor.x_owner_id != current.values().owner_id()
    {
        return Err(cinput(CCode::Invariant, None));
    }
    if usize::try_from(guard.index).is_err() || guard.index >= source.unknowns {
        return Err(cinput(CCode::InvalidGuardCoordinate, Some(guard.index)));
    }
    if guard.unit != coordinate_unit(source.nodes, guard.index) {
        return Err(cinput(CCode::InvalidGuardUnit, None));
    }
    if !guard.threshold.is_finite() {
        return Err(cinput(
            CCode::InvalidGuardThreshold,
            Some(guard.threshold.to_bits()),
        ));
    }
    Ok(())
}

// Small data before the real seal. The stored public sample contains the
// genuine WorkPrepay receipt only after that seal and cancellation barrier.
#[derive(Clone, Copy)]
struct SampleData {
    lineage_id: u64,
    predecessor_lineage_id: Option<u64>,
    step_index: u64,
    time_bits: u64,
    value_bits: u64,
    x_owner_id: ResourceOwnerIdV1,
}
impl SampleData {
    fn sealed(self, work: WorkPrepayReceiptV1) -> GuardSample {
        GuardSample {
            lineage_id: self.lineage_id,
            predecessor_lineage_id: self.predecessor_lineage_id,
            step_index: self.step_index,
            time_bits: self.time_bits,
            value_bits: self.value_bits,
            x_owner_id: self.x_owner_id,
            work,
        }
    }
}
fn invariant() -> SmallCause {
    cinput(CCode::Invariant, None)
}
#[allow(clippy::too_many_arguments)]
fn read_sample(
    job: &JobBudgetV1,
    guard: &Guard,
    current: &Token<'_>,
    token: &Token<'_>,
    trial: &Receipt,
    position: usize,
    predecessor: Option<GuardSample>,
) -> Result<(SampleData, Option<Crossing>), SmallCause> {
    let d = &token.state.descriptor;
    let original = &current.state.descriptor;
    let grid = trial.grid.as_ref().ok_or_else(invariant)?;
    if !std::ptr::eq(token.state.origin_job, job)
        || !std::ptr::eq(token.values().job, job)
        || d.source != original.source
        || d.structure_owner_ids != original.structure_owner_ids
        || d.branch_kind_owner_id != original.branch_kind_owner_id
        || token.program != current.program
        || d.x_owner_id != token.values().owner_id()
        || u64::try_from(token.as_slice().len()).ok() != Some(d.source.unknowns)
        || guard.index >= d.source.unknowns
        || coordinate_unit(d.source.nodes, guard.index) != guard.unit
        || !guard.threshold.is_finite()
    {
        return Err(invariant());
    }
    match position {
        0 => {
            if predecessor.is_some()
                || !std::ptr::eq(token, current)
                || d.time_bits != grid.previous_time_bits
            {
                return Err(invariant());
            }
        }
        1 | 2 => {
            let prev = predecessor.ok_or_else(invariant)?;
            let summary = trial.steps[position].as_ref().ok_or_else(invariant)?;
            let time = if position == 1 {
                grid.midpoint_time_bits
            } else {
                grid.target_time_bits
            };
            if d.method != NativeMnaEvaluationMethodV1::BackwardEuler
                || d.lineage_id != summary.lineage_id
                || d.predecessor_lineage_id != Some(summary.predecessor_lineage_id)
                || d.predecessor_lineage_id != Some(prev.lineage_id)
                || original.step_index.checked_add(position as u64) != Some(d.step_index)
                || prev.step_index.checked_add(1) != Some(d.step_index)
                || d.step_index != summary.step_index
                || d.time_bits != summary.time_bits
                || d.time_bits != time
                || d.h_bits != Some(summary.h_bits)
                || d.h_bits != Some(grid.half_h_bits)
                || d.x_owner_id != summary.x_owner_id
                || d.lineage_id <= prev.lineage_id
                || f64::from_bits(d.time_bits) <= f64::from_bits(prev.time_bits)
            {
                return Err(invariant());
            }
        }
        _ => return Err(invariant()),
    }
    let index = usize::try_from(guard.index).map_err(|_| invariant())?;
    let value = *token.as_slice().get(index).ok_or_else(invariant)?;
    if !value.is_finite() {
        return Err(invariant());
    }
    let crossing = predecessor.and_then(|left| {
        let left_value = f64::from_bits(left.value_bits);
        let crossed = match guard.direction {
            NativeMnaAdaptiveBeGuardDirectionV1::Rising => {
                left_value < guard.threshold && value >= guard.threshold
            }
            NativeMnaAdaptiveBeGuardDirectionV1::Falling => {
                left_value > guard.threshold && value <= guard.threshold
            }
        };
        crossed.then_some(Crossing {
            left_sample: position as u8 - 1,
            right_sample: position as u8,
        })
    });
    Ok((
        SampleData {
            lineage_id: d.lineage_id,
            predecessor_lineage_id: d.predecessor_lineage_id,
            step_index: d.step_index,
            time_bits: d.time_bits,
            value_bits: value.to_bits(),
            x_owner_id: d.x_owner_id,
        },
        crossing,
    ))
}

pub(super) trait GuardPhase<'j, C = CCursor<'j>> {
    /// Paid localizer planning, only after the one authentic base bind.
    #[inline(always)]
    fn after_auth(
        &mut self,
        _: &JobBudgetV1,
        _: &mut C,
        _: &AtomicBool,
    ) -> Result<bool, PhaseFault> {
        Ok(true)
    }
    #[inline(always)]
    fn extra_cap(&self) -> Option<f64> {
        None
    }
    #[inline(always)]
    fn before_decision(
        &mut self,
        _: &JobBudgetV1,
        _: &C,
        _: &Receipt,
        _: bool,
        _: &AtomicBool,
    ) -> Result<(), PhaseFault> {
        Ok(())
    }
    /// Only after the actual base Decision64 has succeeded. Default
    /// disposition is the original ordinary crossed pair destruction.
    #[inline(always)]
    fn retain_crossed_pair(&mut self, midpoint: Token<'j>, final_state: Token<'j>) {
        drop(midpoint);
        drop(final_state);
    }
    fn check(
        &mut self,
        job: &JobBudgetV1,
        current: &Token<'_>,
        midpoint: &Token<'_>,
        final_state: &Token<'_>,
        trial: &Receipt,
        cancel: &AtomicBool,
    ) -> Result<bool, PhaseFault>;
}
pub(super) struct NoGuard;
impl<'j, C> GuardPhase<'j, C> for NoGuard {
    #[inline(always)]
    fn check(
        &mut self,
        _: &JobBudgetV1,
        _: &Token<'_>,
        _: &Token<'_>,
        _: &Token<'_>,
        _: &Receipt,
        _: &AtomicBool,
    ) -> Result<bool, PhaseFault> {
        Ok(false)
    }
}
struct GuardedPhase<'a> {
    guard: &'a Guard,
    evidence: &'a mut GuardReceipt,
}
impl<'j> GuardPhase<'j> for GuardedPhase<'_> {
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
        for (position, token) in [current, midpoint, final_state].into_iter().enumerate() {
            let predecessor = position
                .checked_sub(1)
                .and_then(|p| self.evidence.samples[p]);
            let ((sample, crossing), work) = paid(
                job,
                cancel,
                CStage::GuardRead,
                Some(position as u64),
                GUARD_READ,
                || {
                    read_sample(
                        job,
                        self.guard,
                        current,
                        token,
                        trial,
                        position,
                        predecessor,
                    )
                },
            )?;
            // The real seal and post-seal cancel check already succeeded.
            self.evidence.samples[position] = Some(sample.sealed(work));
            if let Some(crossing) = crossing {
                self.evidence.crossing = Some(crossing);
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[cold]
#[inline(never)]
fn guarded_error(controller: CError, guard: GuardReceipt) -> GuardError {
    GuardError { controller, guard }
}

impl JobBudgetV1 {
    #[allow(clippy::too_many_arguments)]
    pub fn begin_native_mna_adaptive_be_guarded_controller_v1<'j>(
        &'j self,
        permit: &mut GuardPermit,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: Token<'j>,
        policy: NativeMnaAdaptiveBeControllerPolicyV1,
        guard: Guard,
        cancel: &AtomicBool,
    ) -> GuardStartResult<'j> {
        let receipt = CReceipt::default();
        if let Err(error) = cauthenticate(
            self,
            &permit.controller,
            structure,
            program,
            &previous,
            cancel,
            &receipt,
        ) {
            return Err((previous, guarded_error(error, GuardReceipt::default())));
        }
        self.start_guarded_authenticated(
            structure, program, previous, policy, guard, cancel, &receipt,
        )
    }

    // Use the same actual guarded validation/start from localizer begin;
    // the calling entry must already have authenticated the original token.
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn start_guarded_authenticated<'j>(
        &'j self,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: Token<'j>,
        policy: NativeMnaAdaptiveBeControllerPolicyV1,
        guard: Guard,
        cancel: &AtomicBool,
        receipt: &CReceipt,
    ) -> GuardStartResult<'j> {
        let (_, guard_validation) = match paid(
            self,
            cancel,
            CStage::GuardValidate,
            None,
            GUARD_VALIDATE,
            || validate_guard(structure, &previous, guard),
        ) {
            Ok(value) => value,
            Err(fault) => {
                return Err((
                    previous,
                    guarded_error(fault.public(receipt), GuardReceipt::default()),
                ));
            }
        };
        match self.start_adaptive_authenticated(program, previous, policy, cancel, receipt) {
            Ok((controller, start)) => Ok((
                GuardCursor { controller, guard },
                GuardBeginReceipt {
                    guard_validation,
                    start,
                },
            )),
            Err((previous, error)) => Err((
                previous,
                guarded_error(
                    error,
                    GuardReceipt {
                        validation: Some(guard_validation),
                        ..Default::default()
                    },
                ),
            )),
        }
    }

    pub fn advance_native_mna_adaptive_be_guarded_controller_v1<'j>(
        &'j self,
        permit: &mut GuardPermit,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        cursor: &mut GuardCursor<'j>,
        cancel: &AtomicBool,
    ) -> GuardAdvanceResult {
        let mut receipt = GuardAdvanceReceipt::default();
        receipt.controller.update(&cursor.controller);
        let mut failure = None;
        let mut phase = GuardedPhase {
            guard: &cursor.guard,
            evidence: &mut receipt.guard,
        };
        match self.advance_adaptive_inner(
            &mut permit.controller,
            structure,
            program,
            &mut cursor.controller,
            cancel,
            &mut receipt.controller,
            &mut failure,
            &mut phase,
        ) {
            Ok(()) => Ok(receipt),
            Err(ControllerStop) => Err(guarded_error(
                failure
                    .take()
                    .expect("guarded controller missing first failure"),
                receipt.guard,
            )),
        }
    }
}

// Explicit metadata roles, not a claim about process RSS or the compiler's
// stack-frame layout. Add bounded distinct guard wrapper/local objects to
// already priced native controller roles. No large public error is threaded
// through the read loop; that path uses the shared compact PhaseFault.
const GUARD_DELTA: usize = size_of::<GuardCursor>() - size_of::<CCursor>()
    + size_of::<GuardPermit>()
    - size_of::<NativeMnaAdaptiveBeControllerPermitV1>();
const GUARD_EVIDENCE: usize =
    size_of::<GuardReceipt>() + size_of::<GuardedPhase>() + size_of::<&mut GuardedPhase>();
const GUARD_RETURN: usize = size_of::<GuardError>()
    + size_of::<&mut Option<CError>>()
    + size_of::<CError>()
    + size_of::<GuardReceipt>()
    + size_of::<ContextInner>();
const GUARD_START_DATA: usize = size_of::<Guard>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&Token>()
    + size_of::<&NativeMnaSourceDescriptorV1>()
    + size_of::<Result<(), SmallCause>>()
    + size_of::<GuardReceipt>()
    + size_of::<Option<WorkPrepayReceiptV1>>();
const GUARD_READ_DATA: usize = size_of::<[&Token; 3]>()
    + size_of::<std::array::IntoIter<&Token, 3>>()
    + size_of::<&Token>()
    + size_of::<&Receipt>()
    + size_of::<&Guard>()
    + size_of::<&NativeMnaAcceptedStateDescriptorV1>()
    + size_of::<&NativeMnaAdaptiveBeGridV1>()
    + size_of::<&NativeMnaAdaptiveBeStepSummaryV1>()
    + size_of::<Option<GuardSample>>()
    + size_of::<SampleData>()
    + size_of::<Option<Crossing>>()
    + size_of::<[usize; 4]>()
    + size_of::<[f64; 4]>()
    + size_of::<Result<(SampleData, Option<Crossing>), SmallCause>>();
const GUARD_ADVANCE: usize = ADV_OUTER + GUARD_DELTA + GUARD_EVIDENCE;
const GUARD_BEGIN: usize = START_OUTER + GUARD_DELTA + GUARD_START_DATA;
pub const NATIVE_MNA_ADAPTIVE_BE_GUARDED_CONTROLLER_METADATA_ROLES_V1: [usize; 6] = [
    GUARD_BEGIN + C_AUTH,
    // The paid validation and its cold public mapping run sequentially.
    GUARD_BEGIN + max_role(METER, GUARD_RETURN),
    // The shared authenticated Start already includes START_OUTER.
    GUARD_DELTA
        + GUARD_START_DATA
        + max_role(
            NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1[1],
            NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1[2],
        )
        + size_of::<GuardStartResult>(),
    GUARD_DELTA + GUARD_EVIDENCE + max_roles(NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1),
    GUARD_ADVANCE
        + size_of::<NativeMnaAdaptiveBeOutcomeV1>()
        + size_of::<Receipt>()
        + GUARD_READ_DATA
        + METER,
    // Inner mapping/cleanup precede the public guarded error envelope.
    max_role(
        GUARD_ADVANCE
            + size_of::<NativeMnaAdaptiveBeOutcomeV1>()
            + size_of::<Receipt>()
            + size_of::<ContextInner>()
            + max_role(MAP_ERROR + size_of::<PhaseFault>(), NORMAL_PIN_CLEANUP),
        GUARD_ADVANCE + GUARD_RETURN + size_of::<GuardAdvanceResult>(),
    ),
];
pub const NATIVE_MNA_ADAPTIVE_BE_GUARDED_CONTROLLER_METADATA_SHELL_BYTES_V1: u64 = {
    let m = max_role(
        NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1 as usize,
        max_roles(NATIVE_MNA_ADAPTIVE_BE_GUARDED_CONTROLLER_METADATA_ROLES_V1),
    );
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
pub fn quote_native_mna_adaptive_be_guarded_controller_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> R<ResourceContextQuoteV1> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_ADAPTIVE_BE_GUARDED_CONTROLLER_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_adaptive_be_guarded_controller_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> R<(ResourceContextV1, GuardPermit)> {
    create_guarded_context_with_shell_v1(
        request,
        slots,
        cancel,
        NATIVE_MNA_ADAPTIVE_BE_GUARDED_CONTROLLER_METADATA_SHELL_BYTES_V1,
    )
}
fn create_guarded_context_with_shell_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
    shell: u64,
) -> R<(ResourceContextV1, GuardPermit)> {
    let (context, controller) = create_native_mna_adaptive_be_controller_context_with_shell_v1(
        request, slots, cancel, shell,
    )?;
    Ok((context, GuardPermit { controller }))
}
