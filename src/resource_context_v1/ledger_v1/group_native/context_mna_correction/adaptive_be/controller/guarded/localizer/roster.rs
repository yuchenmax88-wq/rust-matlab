//! One explicit action over an immutable borrowed declared transition roster.
#![allow(clippy::result_large_err)]
use super::*;

type Program<'a, 'j> = NativeMnaDriveProgramV1<'a, 'j>;
type Plan = NativeMnaAdaptiveBeGuardTransitionPlanV1;
type TransitionPermit = NativeMnaAdaptiveBeGuardTransitionPermitV1;
type TransitionReceipt = NativeMnaAdaptiveBeGuardTransitionReceiptV1;
type TransitionFailure<'j> = NativeMnaAdaptiveBeGuardTransitionFailureV1<'j>;
type Pending<'j> = NativeMnaAdaptiveBeGuardTransitionPendingRestartV1<'j>;

#[derive(Debug)]
pub struct NativeMnaAdaptiveBeGuardTransitionRosterPermitV1 {
    transition: TransitionPermit,
}
type RosterPermit = NativeMnaAdaptiveBeGuardTransitionRosterPermitV1;
impl RosterPermit {
    pub fn transition_mut(&mut self) -> &mut TransitionPermit {
        &mut self.transition
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NativeMnaAdaptiveBeGuardTransitionRosterRowV1<'a, 'j> {
    pub right_program: &'a Program<'a, 'j>,
    pub plan: Plan,
}
type RosterRow<'a, 'j> = NativeMnaAdaptiveBeGuardTransitionRosterRowV1<'a, 'j>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaAdaptiveBeGuardTransitionRosterDescriptorV1 {
    pub source: NativeMnaSourceDescriptorV1,
    pub structure_owner_ids: [ResourceOwnerIdV1; 2],
    pub branch_kind_owner_id: Option<ResourceOwnerIdV1>,
    pub initial_program: NativeMnaDriveProgramDescriptorV1,
    pub row_count: u64,
    pub borrowed_row_bytes: u128,
}
type Descriptor = NativeMnaAdaptiveBeGuardTransitionRosterDescriptorV1;

/// Bound authority over exactly the caller's immutable borrowed roster.
/// No engine-owned copy of the row array or its numerical programs.
pub struct NativeMnaAdaptiveBeGuardTransitionRosterV1<'a, 'j> {
    origin_job: &'j JobBudgetV1,
    structure: &'a NativeMnaStructureV1<'j>,
    initial_program: &'a Program<'a, 'j>,
    rows: &'a [RosterRow<'a, 'j>],
    descriptor: Descriptor,
}
type Roster<'a, 'j> = NativeMnaAdaptiveBeGuardTransitionRosterV1<'a, 'j>;
impl std::fmt::Debug for Roster<'_, '_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaAdaptiveBeGuardTransitionRosterV1")
            .field("descriptor", &self.descriptor)
            .finish_non_exhaustive()
    }
}
impl Roster<'_, '_> {
    pub fn descriptor(&self) -> Descriptor {
        self.descriptor
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaAdaptiveBeGuardTransitionRosterStageV1 {
    Entry,
    Bind,
    Metadata,
    Rows,
    Begin,
    Select,
}
type RosterStage = NativeMnaAdaptiveBeGuardTransitionRosterStageV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaAdaptiveBeGuardTransitionRosterCodeV1 {
    WrongPermitContext,
    ForeignRoster,
    CountOverflow,
    BorrowedBytesOverflow,
    SameProgram,
    GuessRequired,
    UnexpectedGuess,
    Invariant,
}
type Code = NativeMnaAdaptiveBeGuardTransitionRosterCodeV1;
#[derive(Clone, Copy, Debug, PartialEq)]
// Retain the complete inline Drive error and Copy contract without untracked boxing.
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaAdaptiveBeGuardTransitionRosterBindCauseV1 {
    Ledger { error: ResourceLedgerErrorV1 },
    Drive { error: NativeMnaDriveErrorV1 },
    Input { code: Code },
}
type BindCause = NativeMnaAdaptiveBeGuardTransitionRosterBindCauseV1;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaAdaptiveBeGuardTransitionRosterBindReceiptV1 {
    pub descriptor: Descriptor,
    pub metadata: WorkPrepayReceiptV1,
    pub scan: Option<WorkPrepayReceiptV1>,
}
type BindReceipt = NativeMnaAdaptiveBeGuardTransitionRosterBindReceiptV1;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaAdaptiveBeGuardTransitionRosterBindErrorV1 {
    pub stage: RosterStage,
    pub index: Option<u64>,
    pub cause: BindCause,
    pub metadata: Option<WorkPrepayReceiptV1>,
    pub active_work: Option<WorkPrepayReceiptV1>,
    pub rows_validated: u64,
}
type BindError = NativeMnaAdaptiveBeGuardTransitionRosterBindErrorV1;

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
enum Phase<'a, 'j> {
    Segment {
        cursor: EndpointCursor<'j>,
        active_program: &'a Program<'a, 'j>,
    },
    RestartPending {
        pending: Pending<'j>,
        right_program: &'a Program<'a, 'j>,
    },
}
#[derive(Debug)]
pub struct NativeMnaAdaptiveBeGuardTransitionRosterCursorV1<'r, 'a, 'j> {
    roster: &'r Roster<'a, 'j>,
    next_ordinal: u64,
    phase: Phase<'a, 'j>,
}
type Runner<'r, 'a, 'j> = NativeMnaAdaptiveBeGuardTransitionRosterCursorV1<'r, 'a, 'j>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaAdaptiveBeGuardTransitionRosterStatusV1 {
    SegmentReady,
    EndpointReady,
    RestartPending,
    Complete,
    Stopped(EndpointStatus),
}
type Status = NativeMnaAdaptiveBeGuardTransitionRosterStatusV1;
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaAdaptiveBeGuardTransitionRosterOwnedPhaseV1<'j> {
    Segment { cursor: EndpointCursor<'j> },
    RestartPending { pending: Pending<'j> },
}
type OwnedPhase<'j> = NativeMnaAdaptiveBeGuardTransitionRosterOwnedPhaseV1<'j>;
impl<'r, 'a, 'j> Runner<'r, 'a, 'j> {
    pub fn next_ordinal(&self) -> u64 {
        self.next_ordinal
    }
    pub fn status(&self) -> Status {
        match &self.phase {
            Phase::RestartPending { .. } => Status::RestartPending,
            Phase::Segment { cursor, .. } => {
                if self.next_ordinal == self.roster.descriptor.row_count {
                    return Status::Complete;
                }
                match cursor.status() {
                    EndpointStatus::Ready => Status::SegmentReady,
                    EndpointStatus::EndpointReady => Status::EndpointReady,
                    status => Status::Stopped(status),
                }
            }
        }
    }
    pub fn roster_descriptor(&self) -> Descriptor {
        self.roster.descriptor
    }
    pub fn segment_cursor(&self) -> Option<&EndpointCursor<'j>> {
        match &self.phase {
            Phase::Segment { cursor, .. } => Some(cursor),
            _ => None,
        }
    }
    pub fn pending_restart(&self) -> Option<&Pending<'j>> {
        match &self.phase {
            Phase::RestartPending { pending, .. } => Some(pending),
            _ => None,
        }
    }
    pub fn active_program(&self) -> NativeMnaDriveProgramDescriptorV1 {
        match &self.phase {
            Phase::Segment { active_program, .. } => active_program.descriptor(),
            Phase::RestartPending { right_program, .. } => right_program.descriptor(),
        }
    }
    pub fn into_parts(self) -> (u64, OwnedPhase<'j>) {
        let phase = match self.phase {
            Phase::Segment { cursor, .. } => OwnedPhase::Segment { cursor },
            Phase::RestartPending { pending, .. } => OwnedPhase::RestartPending { pending },
        };
        (self.next_ordinal, phase)
    }
}

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaAdaptiveBeGuardTransitionRosterBeginErrorV1 {
    ForeignRoster,
    Auth { error: CError },
}
type BeginError = NativeMnaAdaptiveBeGuardTransitionRosterBeginErrorV1;
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaAdaptiveBeGuardTransitionRosterStepOutcomeV1 {
    Segment { receipt: EndpointAdvanceReceipt },
    Transition { receipt: TransitionReceipt },
    Restart { receipt: TransitionReceipt },
    Terminal,
}
type Outcome = NativeMnaAdaptiveBeGuardTransitionRosterStepOutcomeV1;
#[derive(Debug)]
pub struct NativeMnaAdaptiveBeGuardTransitionRosterStepReceiptV1 {
    pub ordinal_before: u64,
    pub ordinal_after: u64,
    pub status: Status,
    pub selection: Option<WorkPrepayReceiptV1>,
    pub outcome: Outcome,
}
type StepReceipt = NativeMnaAdaptiveBeGuardTransitionRosterStepReceiptV1;
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaAdaptiveBeGuardTransitionRosterStepCauseV1 {
    ForeignRoster,
    Auth { error: CError },
    Input { code: Code },
    Selection { cause: BindCause },
    Segment { error: EndpointError },
    Event { error: EndpointEventError },
    Restart { error: LocalError },
}
type StepCause = NativeMnaAdaptiveBeGuardTransitionRosterStepCauseV1;
#[derive(Debug)]
pub struct NativeMnaAdaptiveBeGuardTransitionRosterStepErrorV1 {
    pub ordinal: u64,
    pub status: Status,
    pub selection: Option<WorkPrepayReceiptV1>,
    pub active_selection_work: Option<WorkPrepayReceiptV1>,
    pub cause: StepCause,
}
type StepError = NativeMnaAdaptiveBeGuardTransitionRosterStepErrorV1;
type StepResult<'r, 'a, 'j> =
    Result<(Runner<'r, 'a, 'j>, StepReceipt), (Runner<'r, 'a, 'j>, StepError)>;
// Actual WorkPrepay charge and data boundary. No borrowed row read before
// cancellation has been checked on both sides of the data checkpoint.
fn roster_charge(
    meter: &mut WorkPrepayV1<'_, '_>,
    stage: RosterStage,
    index: Option<u64>,
    cancel: &AtomicBool,
) -> R<()> {
    #[cfg(test)]
    checkpoint(TestPoint::MnaAdaptiveBeGuardRosterBeforeAction {
        stage,
        index,
        cost: 64,
    });
    meter.charge(64)?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaAdaptiveBeGuardRosterAfterAction {
        stage,
        index,
        cost: 64,
        work: meter.receipt(),
    });
    check_cancel(cancel)?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaAdaptiveBeGuardRosterBeforeData {
        stage,
        index,
        cost: 64,
    });
    let _ = (stage, index);
    check_cancel(cancel)
}
fn roster_seal(
    meter: WorkPrepayV1<'_, '_>,
    stage: RosterStage,
    cancel: &AtomicBool,
) -> Result<WorkPrepayReceiptV1, (ResourceLedgerErrorV1, WorkPrepayReceiptV1)> {
    let before = meter.receipt();
    #[cfg(test)]
    checkpoint(TestPoint::MnaAdaptiveBeGuardRosterBeforeSeal { stage });
    let authorized = meter.seal().map_err(|error| (error, before))?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaAdaptiveBeGuardRosterAfterSeal {
        stage,
        work: authorized,
    });
    let _ = stage;
    check_cancel(cancel).map_err(|error| (error, authorized))?;
    Ok(authorized)
}
impl JobBudgetV1 {
    pub fn step_native_mna_adaptive_be_guard_transition_roster_v1<'r, 'a, 'j>(
        &'j self,
        permit: &mut RosterPermit,
        runner: Runner<'r, 'a, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        cancel: &AtomicBool,
    ) -> StepResult<'r, 'a, 'j> {
        let mut slot = Some(runner);
        let mut error_slot = None;
        let result = self.step_roster_slot(permit, &mut slot, guess, cancel, &mut error_slot);
        Self::finish_roster_step(&mut slot, &mut error_slot, result)
    }

    // The file session and the public consuming adapter enter the same
    // actual action core. A Ready step borrows its one real cursor;
    // Event/Restart move it only as required by their real transactions.
    // The actual returned runner is restored before any receipt/error.
    #[inline(never)]
    pub(in crate::resource_context_v1::ledger_v1) fn step_roster_slot<'r, 'a, 'j>(
        &'j self,
        permit: &mut RosterPermit,
        slot: &mut Option<Runner<'r, 'a, 'j>>,
        guess: Option<&PinnedF64V1<'j>>,
        cancel: &AtomicBool,
        error_slot: &mut Option<StepError>,
    ) -> Result<StepReceipt, ()> {
        let runner = slot.as_ref().expect("actual live runner");
        let status = runner.status();
        if let Err(cause) = self.roster_step_preflight(permit, runner, guess, cancel) {
            return Self::roster_fail_slot(runner, None, None, cause, error_slot);
        }
        match status {
            Status::SegmentReady => self.roster_step_segment(
                permit,
                slot.as_mut().expect("actual live segment"),
                cancel,
                error_slot,
            ),
            Status::EndpointReady => self.roster_step_event(
                permit,
                slot,
                guess.expect("preflight required guess"),
                cancel,
                error_slot,
            ),
            Status::RestartPending => self.roster_step_restart(permit, slot, cancel, error_slot),
            Status::Complete | Status::Stopped(_) => {
                Ok(Self::roster_receipt(runner, None, Outcome::Terminal, false))
            }
        }
    }

    // The public owning result is made only after all actual lower frames
    // unwind; the scoped file API needs no such owning return wrapper.
    #[inline(never)]
    fn finish_roster_step<'r, 'a, 'j>(
        slot: &mut Option<Runner<'r, 'a, 'j>>,
        error_slot: &mut Option<StepError>,
        result: Result<StepReceipt, ()>,
    ) -> StepResult<'r, 'a, 'j> {
        let runner = slot.take().expect("actual returned runner");
        match result {
            Ok(receipt) => Ok((runner, receipt)),
            Err(()) => Err((runner, error_slot.take().expect("actual step error"))),
        }
    }

    #[inline(never)]
    fn roster_step_preflight<'r, 'a, 'j>(
        &'j self,
        permit: &RosterPermit,
        runner: &Runner<'r, 'a, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        cancel: &AtomicBool,
    ) -> Result<(), StepCause> {
        if !std::ptr::eq(self, runner.roster.origin_job) {
            return Err(StepCause::ForeignRoster);
        }
        let status = runner.status();
        let needs_guess = status == Status::EndpointReady;
        let terminal = matches!(status, Status::Complete | Status::Stopped(_));
        if needs_guess || guess.is_some() || terminal {
            let (token, program) = match &runner.phase {
                Phase::Segment {
                    cursor,
                    active_program,
                } => (cursor.current(), *active_program),
                Phase::RestartPending {
                    pending,
                    right_program,
                } => (pending.event_token(), *right_program),
            };
            self.roster_auth(permit, runner.roster.structure, program, token, cancel)
                .map_err(|error| StepCause::Auth { error })?;
            if needs_guess && guess.is_none() {
                return Err(StepCause::Input {
                    code: Code::GuessRequired,
                });
            }
            if !needs_guess && guess.is_some() {
                return Err(StepCause::Input {
                    code: Code::UnexpectedGuess,
                });
            }
        }
        Ok(())
    }
    #[inline(never)]
    fn roster_step_segment<'r, 'a, 'j>(
        &'j self,
        permit: &mut RosterPermit,
        runner: &mut Runner<'r, 'a, 'j>,
        cancel: &AtomicBool,
        error_slot: &mut Option<StepError>,
    ) -> Result<StepReceipt, ()> {
        let Phase::Segment {
            cursor,
            active_program,
        } = &mut runner.phase
        else {
            unreachable!()
        };
        let result = self.advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            permit.transition_mut().endpoint_event_mut().endpoint_mut(),
            runner.roster.structure,
            active_program,
            cursor,
            cancel,
        );
        match result {
            Ok(receipt) => Ok(Self::roster_receipt(
                runner,
                None,
                Outcome::Segment { receipt },
                false,
            )),
            Err(error) => {
                Self::roster_fail_slot(runner, None, None, StepCause::Segment { error }, error_slot)
            }
        }
    }
    #[inline(never)]
    fn roster_step_event<'r, 'a, 'j>(
        &'j self,
        permit: &mut RosterPermit,
        slot: &mut Option<Runner<'r, 'a, 'j>>,
        guess: &PinnedF64V1<'j>,
        cancel: &AtomicBool,
        error_slot: &mut Option<StepError>,
    ) -> Result<StepReceipt, ()> {
        let runner = slot.as_ref().expect("actual endpoint runner");
        let (row, selection) = match self.roster_select(runner, cancel) {
            Ok(selected) => selected,
            Err((cause, active_work)) => {
                return Self::roster_fail_slot(
                    runner,
                    None,
                    active_work,
                    StepCause::Selection { cause },
                    error_slot,
                );
            }
        };
        let Runner {
            roster,
            next_ordinal,
            phase,
        } = slot.take().expect("actual selected runner");
        let Phase::Segment {
            cursor,
            active_program,
        } = phase
        else {
            unreachable!()
        };
        // Preserve the original N4d1 transaction. Only its genuine returned
        // cursor or pending Event enters the same one owning slot.
        match self.transition_native_mna_adaptive_be_guard_endpoint_event_v1(
            permit.transition_mut(),
            roster.structure,
            guess,
            active_program,
            row.right_program,
            cursor,
            row.plan,
            cancel,
        ) {
            Ok((cursor, receipt)) => {
                *slot = Some(Runner {
                    roster,
                    next_ordinal: next_ordinal + 1,
                    phase: Phase::Segment {
                        cursor,
                        active_program: row.right_program,
                    },
                });
                Ok(Self::roster_receipt(
                    slot.as_ref().expect("actual complete transition"),
                    Some(selection),
                    Outcome::Transition { receipt },
                    true,
                ))
            }
            Err(TransitionFailure::EventFailed { cursor, error }) => {
                *slot = Some(Runner {
                    roster,
                    next_ordinal,
                    phase: Phase::Segment {
                        cursor,
                        active_program,
                    },
                });
                Self::roster_fail_slot(
                    slot.as_ref().expect("actual preserved endpoint"),
                    Some(selection),
                    None,
                    StepCause::Event { error },
                    error_slot,
                )
            }
            Err(TransitionFailure::RestartFailed { pending, error }) => {
                *slot = Some(Runner {
                    roster,
                    next_ordinal,
                    phase: Phase::RestartPending {
                        pending,
                        right_program: row.right_program,
                    },
                });
                Self::roster_fail_slot(
                    slot.as_ref().expect("actual pending Event"),
                    Some(selection),
                    None,
                    StepCause::Restart { error },
                    error_slot,
                )
            }
        }
    }
    #[inline(never)]
    fn roster_step_restart<'r, 'a, 'j>(
        &'j self,
        permit: &mut RosterPermit,
        slot: &mut Option<Runner<'r, 'a, 'j>>,
        cancel: &AtomicBool,
        error_slot: &mut Option<StepError>,
    ) -> Result<StepReceipt, ()> {
        let Runner {
            roster,
            next_ordinal,
            phase,
        } = slot.take().expect("actual pending runner");
        let Phase::RestartPending {
            pending,
            right_program,
        } = phase
        else {
            unreachable!()
        };
        match self.retry_native_mna_adaptive_be_guard_transition_restart_v1(
            permit.transition_mut(),
            roster.structure,
            right_program,
            pending,
            cancel,
        ) {
            Ok((cursor, receipt)) => {
                *slot = Some(Runner {
                    roster,
                    next_ordinal: next_ordinal + 1,
                    phase: Phase::Segment {
                        cursor,
                        active_program: right_program,
                    },
                });
                Ok(Self::roster_receipt(
                    slot.as_ref().expect("actual restarted segment"),
                    None,
                    Outcome::Restart { receipt },
                    true,
                ))
            }
            Err((pending, error)) => {
                *slot = Some(Runner {
                    roster,
                    next_ordinal,
                    phase: Phase::RestartPending {
                        pending,
                        right_program,
                    },
                });
                Self::roster_fail_slot(
                    slot.as_ref().expect("actual preserved Event"),
                    None,
                    None,
                    StepCause::Restart { error },
                    error_slot,
                )
            }
        }
    }
    #[inline(never)]
    fn roster_receipt(
        runner: &Runner<'_, '_, '_>,
        selection: Option<WorkPrepayReceiptV1>,
        outcome: Outcome,
        incremented: bool,
    ) -> StepReceipt {
        StepReceipt {
            ordinal_before: runner.next_ordinal - u64::from(incremented),
            ordinal_after: runner.next_ordinal,
            status: runner.status(),
            selection,
            outcome,
        }
    }
    #[inline(never)]
    fn roster_fail_slot(
        runner: &Runner<'_, '_, '_>,
        selection: Option<WorkPrepayReceiptV1>,
        active_selection_work: Option<WorkPrepayReceiptV1>,
        cause: StepCause,
        error_slot: &mut Option<StepError>,
    ) -> Result<StepReceipt, ()> {
        *error_slot = Some(StepError {
            ordinal: runner.next_ordinal,
            status: runner.status(),
            selection,
            active_selection_work,
            cause,
        });
        Err(())
    }
}

fn roster_controller(permit: &RosterPermit) -> &NativeMnaAdaptiveBeControllerPermitV1 {
    &permit
        .transition
        .endpoint_event_ref()
        .endpoint
        .localizer
        .guarded
        .controller
}

impl JobBudgetV1 {
    #[inline(never)]
    fn roster_auth(
        &self,
        permit: &RosterPermit,
        structure: &NativeMnaStructureV1<'_>,
        program: &Program<'_, '_>,
        token: &Token<'_>,
        cancel: &AtomicBool,
    ) -> Result<(), CError> {
        cauthenticate(
            self,
            roster_controller(permit),
            structure,
            program,
            token,
            cancel,
            &CReceipt::default(),
        )
    }

    // The actual live program authenticates all its source and structure
    // pins, and the supplied structure generation must match it exactly.
    // The admission guard is never retained across a work-pool charge.
    #[inline(never)]
    fn roster_program_auth(
        &self,
        permit: &RosterPermit,
        structure: &NativeMnaStructureV1<'_>,
        program: &Program<'_, '_>,
        cancel: &AtomicBool,
    ) -> Result<(), (RosterStage, BindCause)> {
        let ledger = |error| (RosterStage::Entry, BindCause::Ledger { error });
        let mut guard = self.ctx.admission(cancel).map_err(ledger)?;
        guard.job(self.key).map_err(ledger)?;
        let adaptive = &roster_controller(permit).adaptive;
        if !Arc::ptr_eq(&self.ctx, &adaptive.driven.transient.nonlinear.context)
            || !Arc::ptr_eq(&self.ctx, &adaptive.driven.pwl.context)
        {
            return Err((
                RosterStage::Entry,
                BindCause::Input {
                    code: Code::WrongPermitContext,
                },
            ));
        }
        self.authenticate_driven_program(structure, program, &mut guard)
            .map_err(|error| (RosterStage::Bind, BindCause::Drive { error }))
    }

    pub fn bind_native_mna_adaptive_be_guard_transition_roster_v1<'a, 'j>(
        &'j self,
        permit: &RosterPermit,
        structure: &'a NativeMnaStructureV1<'j>,
        initial_program: &'a Program<'a, 'j>,
        rows: &'a [RosterRow<'a, 'j>],
        cancel: &AtomicBool,
    ) -> Result<(Roster<'a, 'j>, BindReceipt), BindError> {
        self.roster_program_auth(permit, structure, initial_program, cancel)
            .map_err(|(stage, cause)| BindError {
                stage,
                index: None,
                cause,
                metadata: None,
                active_work: None,
                rows_validated: 0,
            })?;
        let mut work = WorkPrepayV1::with_ceiling(self, cancel, 64);
        let fail = |cause, active_work| BindError {
            stage: RosterStage::Metadata,
            index: None,
            cause,
            metadata: None,
            active_work: Some(active_work),
            rows_validated: 0,
        };
        roster_charge(&mut work, RosterStage::Metadata, None, cancel)
            .map_err(|error| fail(BindCause::Ledger { error }, work.receipt()))?;
        let row_count = u64::try_from(rows.len()).map_err(|_| {
            fail(
                BindCause::Input {
                    code: Code::CountOverflow,
                },
                work.receipt(),
            )
        })?;
        let borrowed_row_bytes = (rows.len() as u128)
            .checked_mul(size_of::<RosterRow>() as u128)
            .ok_or_else(|| {
                fail(
                    BindCause::Input {
                        code: Code::BorrowedBytesOverflow,
                    },
                    work.receipt(),
                )
            })?;
        let sr = structure.receipt_ref();
        let descriptor = Descriptor {
            source: sr.source,
            structure_owner_ids: sr.owner_ids,
            branch_kind_owner_id: sr.branch_kind_owner_id,
            initial_program: initial_program.descriptor(),
            row_count,
            borrowed_row_bytes,
        };
        let metadata = roster_seal(work, RosterStage::Metadata, cancel)
            .map_err(|(error, prefix)| fail(BindCause::Ledger { error }, prefix))?;
        let scan = if row_count == 0 {
            None
        } else {
            Some(self.roster_scan(
                permit,
                structure,
                initial_program,
                rows,
                row_count,
                metadata,
                cancel,
            )?)
        };
        Ok((
            Roster {
                origin_job: self,
                structure,
                initial_program,
                rows,
                descriptor,
            },
            BindReceipt {
                descriptor,
                metadata,
                scan,
            },
        ))
    }

    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn roster_scan<'a, 'j>(
        &'j self,
        permit: &RosterPermit,
        structure: &NativeMnaStructureV1<'j>,
        initial: &Program<'a, 'j>,
        rows: &'a [RosterRow<'a, 'j>],
        row_count: u64,
        metadata: WorkPrepayReceiptV1,
        cancel: &AtomicBool,
    ) -> Result<WorkPrepayReceiptV1, BindError> {
        // Multiplication of a checked u64 count by 64 fits u128.
        let mut work = WorkPrepayV1::with_ceiling(self, cancel, u128::from(row_count) * 64);
        let fail = |index, cause, active_work, rows_validated| BindError {
            stage: RosterStage::Rows,
            index,
            cause,
            metadata: Some(metadata),
            active_work: Some(active_work),
            rows_validated,
        };
        let mut prior = initial;
        for ordinal in 0..row_count {
            roster_charge(&mut work, RosterStage::Rows, Some(ordinal), cancel).map_err(
                |error| {
                    fail(
                        Some(ordinal),
                        BindCause::Ledger { error },
                        work.receipt(),
                        ordinal,
                    )
                },
            )?;
            // One genuine row read after its authorization, with no
            // speculative plan inspection or next-row access.
            let right = rows[ordinal as usize].right_program;
            self.roster_program_auth(permit, structure, right, cancel)
                .map_err(|(_, cause)| fail(Some(ordinal), cause, work.receipt(), ordinal))?;
            if prior.descriptor_ref().drive_owner_ids == right.descriptor_ref().drive_owner_ids {
                return Err(fail(
                    Some(ordinal),
                    BindCause::Input {
                        code: Code::SameProgram,
                    },
                    work.receipt(),
                    ordinal,
                ));
            }
            prior = right;
        }
        roster_seal(work, RosterStage::Rows, cancel)
            .map_err(|(error, prefix)| fail(None, BindCause::Ledger { error }, prefix, row_count))
    }

    pub fn begin_native_mna_adaptive_be_guard_transition_roster_v1<'r, 'a, 'j>(
        &'j self,
        permit: &RosterPermit,
        roster: &'r Roster<'a, 'j>,
        cursor: EndpointCursor<'j>,
        cancel: &AtomicBool,
    ) -> Result<Runner<'r, 'a, 'j>, (EndpointCursor<'j>, BeginError)> {
        if !std::ptr::eq(self, roster.origin_job) {
            return Err((cursor, BeginError::ForeignRoster));
        }
        if let Err(error) = self.roster_auth(
            permit,
            roster.structure,
            roster.initial_program,
            cursor.current(),
            cancel,
        ) {
            return Err((cursor, BeginError::Auth { error }));
        }
        Ok(Runner {
            roster,
            next_ordinal: 0,
            phase: Phase::Segment {
                cursor,
                active_program: roster.initial_program,
            },
        })
    }

    #[inline(never)]
    fn roster_select<'r, 'a, 'j>(
        &'j self,
        runner: &Runner<'r, 'a, 'j>,
        cancel: &AtomicBool,
    ) -> Result<(RosterRow<'a, 'j>, WorkPrepayReceiptV1), (BindCause, Option<WorkPrepayReceiptV1>)>
    {
        let ordinal = runner.next_ordinal;
        let mut work = WorkPrepayV1::with_ceiling(self, cancel, 64);
        roster_charge(&mut work, RosterStage::Select, Some(ordinal), cancel)
            .map_err(|error| (BindCause::Ledger { error }, Some(work.receipt())))?;
        let row = runner
            .roster
            .rows
            .get(ordinal as usize)
            .copied()
            .ok_or_else(|| {
                (
                    BindCause::Input {
                        code: Code::Invariant,
                    },
                    Some(work.receipt()),
                )
            })?;
        let Phase::Segment { active_program, .. } = &runner.phase else {
            return Err((
                BindCause::Input {
                    code: Code::Invariant,
                },
                Some(work.receipt()),
            ));
        };
        if active_program.descriptor_ref().drive_owner_ids
            == row.right_program.descriptor_ref().drive_owner_ids
        {
            return Err((
                BindCause::Input {
                    code: Code::SameProgram,
                },
                Some(work.receipt()),
            ));
        }
        let selection = roster_seal(work, RosterStage::Select, cancel)
            .map_err(|(error, prefix)| (BindCause::Ledger { error }, Some(prefix)))?;
        Ok((row, selection))
    }
}

// Actual phase role overlays. The complete caller-owned roster is not
// priced as engine memory; only its borrowed slice and one read row are.
// Existing numerical roles remain unchanged.
type BeginResult<'r, 'a, 'j> = Result<Runner<'r, 'a, 'j>, (EndpointCursor<'j>, BeginError)>;
type BindResult<'a, 'j> = Result<(Roster<'a, 'j>, BindReceipt), BindError>;
type SelectionResult<'a, 'j> =
    Result<(RosterRow<'a, 'j>, WorkPrepayReceiptV1), (BindCause, Option<WorkPrepayReceiptV1>)>;
const ROSTER_REFS: usize =
    size_of::<&JobBudgetV1>() + size_of::<&RosterPermit>() + size_of::<&AtomicBool>();
const BIND_REFS: usize = ROSTER_REFS
    + size_of::<&NativeMnaStructureV1>()
    + 2 * size_of::<&Program>()
    + size_of::<&[RosterRow]>();
const BIND_METER: usize = size_of::<WorkPrepayV1>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<BindError>()
    + size_of::<&mut WorkPrepayV1>()
    + size_of::<Option<u64>>()
    + size_of::<RosterStage>();
const BIND_SCAN: usize = BIND_REFS
    + BIND_METER
    + size_of::<Descriptor>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<u64>() * 2
    + size_of::<&RosterRow>();
const ROSTER_OVERLAY: usize =
    size_of::<&Roster>() + size_of::<&Program>() + size_of::<u64>() + size_of::<Status>();
const RUNNER_SLOT: usize = size_of::<Option<Runner>>() + size_of::<Option<StepError>>();
const RUNNER_SLOT_REFS: usize =
    size_of::<&mut Option<Runner>>() + size_of::<&mut Option<StepError>>();
const RUNNER_SELECTOR: usize = ROSTER_REFS
    + RUNNER_SLOT
    + RUNNER_SLOT_REFS
    + size_of::<RosterRow>()
    + BIND_METER
    + size_of::<SelectionResult>();
const RUNNER_ARGS: usize =
    ROSTER_REFS + ROSTER_OVERLAY + size_of::<Option<&PinnedF64V1>>() + size_of::<&Runner>();
const CORE_ARGS: usize = RUNNER_ARGS + RUNNER_SLOT + RUNNER_SLOT_REFS;
const CORE_RETURN: usize = size_of::<Result<StepReceipt, ()>>();
const RUNNER_RETURN: usize =
    size_of::<StepResult>() + size_of::<ContextInner>() + NORMAL_PIN_CLEANUP;
pub const NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_ROSTER_METADATA_ROLES_V1: [usize; 11] = [
    NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_METADATA_SHELL_BYTES_V1 as usize
        + size_of::<RosterPermit>()
        - size_of::<TransitionPermit>(),
    BIND_SCAN + C_AUTH + size_of::<NativeMnaDriveErrorV1>(),
    BIND_SCAN + size_of::<BindResult>(),
    C_AUTH + RUNNER_ARGS + size_of::<Runner>() + size_of::<CReceipt>(),
    RUNNER_SELECTOR,
    CORE_ARGS + C_AUTH + size_of::<CReceipt>() + size_of::<StepCause>(),
    max_roles(NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_LOCALIZER_METADATA_ROLES_V1)
        + CORE_ARGS
        + size_of::<EndpointAdvanceResult>(),
    max_roles(NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_METADATA_ROLES_V1)
        + CORE_ARGS
        + size_of::<RosterRow>()
        + size_of::<WorkPrepayReceiptV1>(),
    max_roles(NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_METADATA_ROLES_V1) + CORE_ARGS,
    CORE_ARGS + CORE_RETURN + size_of::<StepCause>() + size_of::<Outcome>(),
    RUNNER_ARGS
        + max_role(
            RUNNER_RETURN + RUNNER_SLOT + RUNNER_SLOT_REFS + CORE_RETURN,
            size_of::<BeginResult>() + size_of::<ContextInner>() + NORMAL_PIN_CLEANUP,
        ),
];
pub const NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_ROSTER_METADATA_SHELL_BYTES_V1: u64 = {
    let n = max_roles(NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_ROSTER_METADATA_ROLES_V1);
    assert!(n as u128 <= u64::MAX as u128);
    n as u64
};
pub fn quote_native_mna_adaptive_be_guard_transition_roster_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> R<ResourceContextQuoteV1> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_ROSTER_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_adaptive_be_guard_transition_roster_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> R<(ResourceContextV1, RosterPermit)> {
    create_native_mna_adaptive_be_guard_transition_roster_context_with_shell_v1(
        request,
        slots,
        cancel,
        NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_ROSTER_METADATA_SHELL_BYTES_V1,
    )
}
pub(in crate::resource_context_v1::ledger_v1) fn create_native_mna_adaptive_be_guard_transition_roster_context_with_shell_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
    shell: u64,
) -> R<(ResourceContextV1, RosterPermit)> {
    let (context, guarded) = create_guarded_context_with_shell_v1(
        request,
        slots,
        cancel,
        shell.max(NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_ROSTER_METADATA_SHELL_BYTES_V1),
    )?;
    Ok((
        context,
        RosterPermit {
            transition: TransitionPermit::from_endpoint_event(EndpointEventPermit {
                endpoint: EndpointPermit {
                    localizer: LocalPermit { guarded },
                },
            }),
        },
    ))
}
