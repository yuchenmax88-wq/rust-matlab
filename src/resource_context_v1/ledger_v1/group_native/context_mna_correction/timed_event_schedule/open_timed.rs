//! Explicit open-conductance authored timed trajectory. The same native
//! schedule, state tokens, solver and terminal proof remain authoritative.
#![allow(clippy::result_large_err)]
use super::*;

#[derive(Debug)]
pub struct NativeMnaDrivenOpenTimedEventPermitV1 {
    pub(super) scheduled: NativeMnaDrivenScheduledPermitV1,
}
type Permit = NativeMnaDrivenOpenTimedEventPermitV1;

#[derive(Debug)]
pub struct NativeMnaDrivenOpenTimedEventTrajectoryV1<'p, 'a, 'j> {
    pub(super) inner: NativeMnaDrivenScheduledTrajectoryV1<'p, 'a, 'j>,
}
type Cursor<'p, 'a, 'j> = NativeMnaDrivenOpenTimedEventTrajectoryV1<'p, 'a, 'j>;

impl<'j> Cursor<'_, '_, 'j> {
    pub fn current_descriptor(&self) -> NativeMnaDrivenAcceptedStateDescriptorV1 {
        self.inner.current_descriptor()
    }
    pub fn older_descriptor(&self) -> Option<NativeMnaDrivenAcceptedStateDescriptorV1> {
        self.inner.older_descriptor()
    }
    pub fn current_values(&self) -> &PinnedF64V1<'j> {
        self.inner.current_values()
    }
    pub fn older_values(&self) -> Option<&PinnedF64V1<'j>> {
        self.inner.older_values()
    }
    pub fn current_as_slice(&self) -> &[f64] {
        self.inner.current_as_slice()
    }
    pub fn older_as_slice(&self) -> Option<&[f64]> {
        self.inner.older_as_slice()
    }
    pub fn schedule_descriptor(&self) -> NativeMnaDrivenScheduleDescriptorV1 {
        self.inner.schedule_descriptor()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaDrivenOpenTimedEventInitialReceiptV1 {
    pub selection: NativeMnaDrivenScheduleSelectionReceiptV1,
    pub acceptance: NativeMnaDrivenOpenAcceptanceReceiptV1,
}
type Initial = NativeMnaDrivenOpenTimedEventInitialReceiptV1;

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenOpenTimedEventPullV1<'j> {
    Advanced {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        acceptance: NativeMnaDrivenOpenAcceptanceReceiptV1,
        retired: Option<NativeMnaDrivenRetiredStateV1<'j>>,
    },
    Event {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        acceptance: NativeMnaDrivenOpenEventAcceptanceReceiptV1,
        previous: NativeMnaDrivenRetiredStateV1<'j>,
        retired: Option<NativeMnaDrivenRetiredStateV1<'j>>,
    },
    Finished {
        last_step_index: u64,
    },
}
type Pull<'j> = NativeMnaDrivenOpenTimedEventPullV1<'j>;

#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenOpenTimedEventErrorV1 {
    Schedule {
        error: NativeMnaDrivenScheduleErrorV1,
    },
    Program {
        error: NativeMnaDriveErrorV1,
    },
    Initial {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        error: NativeMnaDrivenOpenAcceptanceErrorV1,
    },
    Input {
        selection: Option<NativeMnaDrivenScheduleSelectionReceiptV1>,
        code: NativeMnaDrivenTimedEventInputCodeV1,
    },
    Advance {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        error: NativeMnaDrivenOpenAcceptanceErrorV1,
    },
    Event {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        error: NativeMnaDrivenOpenEventAcceptanceErrorV1,
    },
}
type Error = NativeMnaDrivenOpenTimedEventErrorV1;
type TResult<T> = Result<T, Error>;

impl From<NativeMnaDrivenScheduleErrorV1> for Error {
    fn from(error: NativeMnaDrivenScheduleErrorV1) -> Self {
        Self::Schedule { error }
    }
}
impl From<TimedNextError> for Error {
    fn from(error: TimedNextError) -> Self {
        match error {
            TimedNextError::Schedule(error) => Self::Schedule { error },
            TimedNextError::Program(error) => Self::Program { error },
        }
    }
}

impl JobBudgetV1 {
    /// The same authored schedule-v2 validator; no new method tags.
    pub fn bind_native_mna_driven_open_timed_schedule_v1<'a, 'j>(
        &'j self,
        permit: &Permit,
        times: &'a PinnedF64V1<'j>,
        methods: &'a PinnedU64V1<'j>,
        cancel: &AtomicBool,
    ) -> SR<(
        NativeMnaDrivenScheduleV1<'a, 'j>,
        NativeMnaDrivenScheduleBindReceiptV1,
    )> {
        self.bind_driven_schedule_profile::<true>(&permit.scheduled, times, methods, cancel)
    }

    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn start_native_mna_driven_open_timed_event_trajectory_v1<'p, 'a, 'j>(
        &'j self,
        permit: &mut Permit,
        schedule: &'p NativeMnaDrivenScheduleV1<'a, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> TResult<(Cursor<'p, 'a, 'j>, Initial)> {
        let (inner, receipt) = self.start_open_timed_backend::<LegacyOpenTimedBackend>(
            &mut permit.scheduled,
            schedule,
            structure,
            guess,
            program,
            gmres,
            policy,
            cancel,
        )?;
        Ok((Cursor { inner }, receipt))
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn start_open_timed_backend<'p, 'a, 'j, B: OpenTimedBackend>(
        &'j self,
        permit: &mut NativeMnaDrivenScheduledPermitV1,
        schedule: &'p NativeMnaDrivenScheduleV1<'a, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        linear: B::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(NativeMnaDrivenScheduledTrajectoryV1<'p, 'a, 'j>, B::Initial), B::Error> {
        let mut guard = self.schedule_entry(permit, cancel)?;
        self.authenticate_schedule_profile::<true>(schedule, &mut guard)?;
        drop(guard);
        let selection = self.schedule_select_profile::<true>(schedule, 0, None, cancel)?;
        let (current, acceptance) = B::initial(
            self,
            &mut permit.trajectory.driven,
            structure,
            guess,
            program,
            f64::from_bits(selection.target_time_bits),
            linear,
            policy,
            cancel,
        )
        .map_err(|error| B::initial_error(selection, error))?;
        Ok((
            NativeMnaDrivenScheduledTrajectoryV1 {
                schedule,
                trajectory: NativeMnaDrivenTrajectoryV1 {
                    current,
                    older: None,
                },
            },
            B::initial_receipt(selection, acceptance),
        ))
    }

    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn pull_native_mna_driven_open_timed_event_trajectory_v1<'j>(
        &'j self,
        permit: &mut Permit,
        cursor: &mut Cursor<'_, '_, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        right_program: Option<&NativeMnaDriveProgramV1<'_, 'j>>,
        guess: Option<&PinnedF64V1<'j>>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> TResult<Pull<'j>> {
        self.pull_open_timed_backend::<LegacyOpenTimedBackend>(
            &mut permit.scheduled,
            &mut cursor.inner,
            structure,
            program,
            right_program,
            guess,
            gmres,
            policy,
            cancel,
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn pull_open_timed_backend<'j, B: OpenTimedBackend>(
        &'j self,
        permit: &mut NativeMnaDrivenScheduledPermitV1,
        cursor: &mut NativeMnaDrivenScheduledTrajectoryV1<'_, '_, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        right_program: Option<&NativeMnaDriveProgramV1<'_, 'j>>,
        guess: Option<&PinnedF64V1<'j>>,
        linear: B::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<B::Pull<'j>, B::Error> {
        let Some((ordinal, preceding)) =
            self.timed_next_profile::<true>(permit, cursor, structure, program, cancel)?
        else {
            if right_program.is_some() {
                return Err(B::input(None, TI::UnexpectedRightProgram));
            }
            return Ok(B::finished(
                cursor.trajectory.current.state.descriptor.step_index,
            ));
        };
        let selection = self.schedule_select_profile::<true>(
            cursor.schedule,
            ordinal,
            Some(preceding),
            cancel,
        )?;
        if selection.method_tag == 3 {
            let Some(right_program) = right_program else {
                return Err(B::input(Some(selection), TI::MissingRightProgram));
            };
            return self.open_timed_event_backend::<B>(
                permit,
                cursor,
                structure,
                program,
                right_program,
                guess,
                linear,
                policy,
                cancel,
                selection,
            );
        }
        if right_program.is_some() {
            return Err(B::input(Some(selection), TI::UnexpectedRightProgram));
        }
        self.open_timed_elapsed_backend::<B>(
            permit, cursor, structure, program, guess, linear, policy, cancel, selection,
        )
    }

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn open_timed_elapsed_pull<'j>(
        &'j self,
        permit: &mut Permit,
        cursor: &mut Cursor<'_, '_, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
    ) -> TResult<Pull<'j>> {
        self.open_timed_elapsed_backend::<LegacyOpenTimedBackend>(
            &mut permit.scheduled,
            &mut cursor.inner,
            structure,
            program,
            guess,
            gmres,
            policy,
            cancel,
            selection,
        )
    }
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn open_timed_elapsed_backend<'j, B: OpenTimedBackend>(
        &'j self,
        permit: &mut NativeMnaDrivenScheduledPermitV1,
        cursor: &mut NativeMnaDrivenScheduledTrajectoryV1<'_, '_, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        linear: B::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
    ) -> Result<B::Pull<'j>, B::Error> {
        let trajectory = &mut cursor.trajectory;
        let guess = guess.unwrap_or_else(|| trajectory.current.values());
        let target = f64::from_bits(selection.target_time_bits);
        let driven = &mut permit.trajectory.driven;
        let invariant = || {
            ScheduleProgress {
                ordinal: Some(selection.ordinal),
                target_time_bits: Some(selection.target_time_bits),
                method_tag: Some(selection.method_tag),
                metadata_work: None,
            }
            .fail(SS::Select, SC::Invariant, Some(selection.work))
        };
        let accepting = match selection.method_tag {
            1 => B::be(
                self,
                driven,
                structure,
                guess,
                program,
                &trajectory.current,
                target,
                linear,
                policy,
                cancel,
            ),
            2 => {
                let Some(older) = trajectory.older.as_ref() else {
                    return Err(invariant().into());
                };
                B::bdf2(
                    self,
                    driven,
                    structure,
                    guess,
                    program,
                    &trajectory.current,
                    older,
                    target,
                    linear,
                    policy,
                    cancel,
                )
            }
            _ => return Err(invariant().into()),
        };
        let (next, acceptance) = accepting.map_err(|error| B::advance_error(selection, error))?;
        // Publication committed. Exactly the shared old rolling move.
        let retired = commit_driven_elapsed(trajectory, next);
        Ok(B::advanced(selection, acceptance, retired))
    }

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn open_timed_event_pull<'j>(
        &'j self,
        permit: &mut Permit,
        cursor: &mut Cursor<'_, '_, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        right_program: &NativeMnaDriveProgramV1<'_, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
    ) -> TResult<Pull<'j>> {
        self.open_timed_event_backend::<LegacyOpenTimedBackend>(
            &mut permit.scheduled,
            &mut cursor.inner,
            structure,
            program,
            right_program,
            guess,
            gmres,
            policy,
            cancel,
            selection,
        )
    }
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn open_timed_event_backend<'j, B: OpenTimedBackend>(
        &'j self,
        permit: &mut NativeMnaDrivenScheduledPermitV1,
        cursor: &mut NativeMnaDrivenScheduledTrajectoryV1<'_, '_, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        right_program: &NativeMnaDriveProgramV1<'_, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        linear: B::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
    ) -> Result<B::Pull<'j>, B::Error> {
        let trajectory = &mut cursor.trajectory;
        let guess = guess.unwrap_or_else(|| trajectory.current.values());
        let (next, acceptance) = B::event(
            self,
            &mut permit.trajectory.driven,
            structure,
            guess,
            program,
            right_program,
            &trajectory.current,
            linear,
            policy,
            cancel,
        )
        .map_err(|error| B::event_error(selection, error))?;
        // Actual same-time publication has committed. Retire both old tokens;
        // the next valid authored elapsed method is BE.
        let (previous, retired) = commit_timed_event(trajectory, next);
        Ok(B::event_result(selection, acceptance, previous, retired))
    }
}

pub fn quote_native_mna_driven_open_timed_event_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_driven_open_timed_event_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, Permit), E> {
    let (context, scheduled) = create_scheduled_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_METADATA_SHELL_BYTES_V1,
    )?;
    Ok((context, Permit { scheduled }))
}

// Time/selection work and proof run sequentially. The public new wrappers
// contain the same actual schedule and two-token trajectory as old ones.
const _: () = {
    assert!(size_of::<Permit>() == size_of::<NativeMnaDrivenTimedEventPermitV1>());
    assert!(size_of::<Cursor>() == size_of::<NativeMnaDrivenTimedEventTrajectoryV1>());
    assert!(
        std::mem::align_of::<Permit>() == std::mem::align_of::<NativeMnaDrivenTimedEventPermitV1>()
    );
    assert!(
        std::mem::align_of::<Cursor>()
            == std::mem::align_of::<NativeMnaDrivenTimedEventTrajectoryV1>()
    );
};
const OPEN_TIMED_SELECTION: usize = size_of::<NativeMnaDrivenScheduleSelectionReceiptV1>();
const OPEN_TIMED_START_RETAINED: usize =
    SCHEDULED_PLAN_RETAINED + size_of::<&mut Permit>() + OPEN_TIMED_SELECTION;
// Lower direct roles already contain the actual current borrowed history,
// structure, guess, programs and numerical transaction. The wrapper retains
// exactly the existing timed cursor/plan/selection/optional caller references.
const OPEN_TIMED_RETAINED: usize = TIMED_EVENT_RETAINED;
// All fourteen active direct roles retain the dedicated direct-open
// wrapper reference. The new timed caller supplies the raw private permit
// instead; its own actual wrapper is priced above. The constructor role
// (index 14) is not live during any lower operation.
const fn open_timed_lower_max(roles: [usize; 15]) -> usize {
    let mut i = 0;
    let mut max = 0;
    while i < 14 {
        max = max_role(
            max,
            roles[i] - size_of::<&mut NativeMnaDrivenOpenPermitV1>(),
        );
        i += 1;
    }
    max
}
const OPEN_TIMED_START: usize =
    OPEN_TIMED_START_RETAINED + open_timed_lower_max(NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1);
const OPEN_TIMED_ELAPSED: usize =
    OPEN_TIMED_RETAINED + open_timed_lower_max(NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1);
const OPEN_TIMED_EVENT: usize =
    OPEN_TIMED_RETAINED + open_timed_lower_max(NATIVE_MNA_DRIVEN_OPEN_EVENT_METADATA_ROLES_V1);
const OPEN_TIMED_MOVE: usize = OPEN_TIMED_RETAINED
    + max_roles([
        size_of::<NativeMnaDrivenAcceptedStateV1>()
            + size_of::<NativeMnaDrivenOpenAcceptanceReceiptV1>(),
        size_of::<NativeMnaDrivenAcceptedStateV1>()
            + size_of::<NativeMnaDrivenOpenEventAcceptanceReceiptV1>(),
        size_of::<Pull>(),
        max_role(
            size_of::<NativeMnaDrivenOpenAcceptanceErrorV1>(),
            size_of::<NativeMnaDrivenOpenEventAcceptanceErrorV1>(),
        ),
        size_of::<Error>(),
    ]);
const OPEN_TIMED_RESULT: usize = SCHEDULED_CALLER
    + TIMED_RIGHT_REF
    + size_of::<ContextInner>()
    + max_roles([size_of::<Pull>(), size_of::<Initial>(), size_of::<Error>()]);
pub const NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_METADATA_ROLES_V1: [usize; 9] = [
    NATIVE_MNA_DRIVEN_TIMED_EVENT_METADATA_ROLES_V1[0],
    NATIVE_MNA_DRIVEN_TIMED_EVENT_METADATA_ROLES_V1[1],
    max_role(
        TIMED_AUTH,
        SCHEDULED_CALLER
            + TIMED_RIGHT_REF
            + max_role(size_of::<TimedNextError>(), size_of::<Error>()),
    ),
    max_role(
        TIMED_SELECTOR,
        SCHEDULED_CALLER + TIMED_RIGHT_REF + size_of::<Error>(),
    ),
    max_role(
        OPEN_TIMED_START,
        OPEN_TIMED_START_RETAINED
            + max_role(
                size_of::<Cursor>() + size_of::<Initial>(),
                size_of::<Error>(),
            ),
    ),
    OPEN_TIMED_ELAPSED,
    OPEN_TIMED_MOVE,
    max_role(OPEN_TIMED_EVENT, OPEN_TIMED_MOVE),
    max_role(
        OPEN_TIMED_RESULT,
        size_of::<ResourceContextV1>() + size_of::<Permit>() + size_of::<ResourceContextQuoteV1>(),
    ),
];
pub const NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_METADATA_SHELL_BYTES_V1: u64 = {
    let bytes = max_role(
        NATIVE_MNA_DRIVEN_TIMED_EVENT_METADATA_SHELL_BYTES_V1 as usize,
        max_roles(NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_METADATA_ROLES_V1),
    );
    assert!(bytes as u128 <= u64::MAX as u128);
    bytes as u64
};

// Explicit static backend dispatch only at the genuine direct acceptance
// boundary. The schedule selection, owned cursor and rolling commits above
// remain single implementations for both open proof profiles.
type Selection = NativeMnaDrivenScheduleSelectionReceiptV1;
type GeneralLinear = NativeMnaGeneralLinearPolicyV1;
#[allow(clippy::too_many_arguments)]
pub(super) trait OpenTimedBackend {
    type Linear: Copy;
    type Acceptance;
    type EventAcceptance;
    type AcceptanceError;
    type EventError;
    type Error: From<NativeMnaDrivenScheduleErrorV1> + From<TimedNextError>;
    type Initial;
    type Pull<'j>;
    fn initial<'j>(
        job: &'j JobBudgetV1,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        time: f64,
        linear: Self::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, Self::Acceptance), Self::AcceptanceError>;
    fn be<'j>(
        job: &'j JobBudgetV1,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        time: f64,
        linear: Self::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, Self::Acceptance), Self::AcceptanceError>;
    fn bdf2<'j>(
        job: &'j JobBudgetV1,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        older: &NativeMnaDrivenAcceptedStateV1<'j>,
        time: f64,
        linear: Self::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, Self::Acceptance), Self::AcceptanceError>;
    fn event<'j>(
        job: &'j JobBudgetV1,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        right: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        linear: Self::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, Self::EventAcceptance), Self::EventError>;
    fn initial_error(selection: Selection, error: Self::AcceptanceError) -> Self::Error;
    fn advance_error(selection: Selection, error: Self::AcceptanceError) -> Self::Error;
    fn event_error(selection: Selection, error: Self::EventError) -> Self::Error;
    fn input(selection: Option<Selection>, code: TI) -> Self::Error;
    fn initial_receipt(selection: Selection, acceptance: Self::Acceptance) -> Self::Initial;
    fn advanced<'j>(
        selection: Selection,
        acceptance: Self::Acceptance,
        retired: Option<NativeMnaDrivenRetiredStateV1<'j>>,
    ) -> Self::Pull<'j>;
    fn event_result<'j>(
        selection: Selection,
        acceptance: Self::EventAcceptance,
        previous: NativeMnaDrivenRetiredStateV1<'j>,
        retired: Option<NativeMnaDrivenRetiredStateV1<'j>>,
    ) -> Self::Pull<'j>;
    fn finished<'j>(last_step_index: u64) -> Self::Pull<'j>;
}
pub(super) struct LegacyOpenTimedBackend;
#[allow(clippy::too_many_arguments)]
impl OpenTimedBackend for LegacyOpenTimedBackend {
    type Linear = GmresPolicyV1;
    type Acceptance = NativeMnaDrivenOpenAcceptanceReceiptV1;
    type EventAcceptance = NativeMnaDrivenOpenEventAcceptanceReceiptV1;
    type AcceptanceError = NativeMnaDrivenOpenAcceptanceErrorV1;
    type EventError = NativeMnaDrivenOpenEventAcceptanceErrorV1;
    type Error = Error;
    type Initial = Initial;
    type Pull<'j> = Pull<'j>;
    fn initial<'j>(
        job: &'j JobBudgetV1,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        time: f64,
        linear: Self::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, Self::Acceptance), Self::AcceptanceError> {
        job.accept_driven_open_initial_inner(
            permit, structure, guess, program, time, linear, policy, cancel,
        )
    }
    fn be<'j>(
        job: &'j JobBudgetV1,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        time: f64,
        linear: Self::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, Self::Acceptance), Self::AcceptanceError> {
        job.accept_driven_open_be_inner(
            permit, structure, guess, program, previous, time, linear, policy, cancel,
        )
    }
    fn bdf2<'j>(
        job: &'j JobBudgetV1,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        older: &NativeMnaDrivenAcceptedStateV1<'j>,
        time: f64,
        linear: Self::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, Self::Acceptance), Self::AcceptanceError> {
        job.accept_driven_open_bdf2_inner(
            permit, structure, guess, program, previous, older, time, linear, policy, cancel,
        )
    }
    fn event<'j>(
        job: &'j JobBudgetV1,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        right: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        linear: Self::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, Self::EventAcceptance), Self::EventError> {
        job.accept_driven_open_event_inner(
            permit, structure, guess, program, right, previous, linear, policy, cancel,
        )
    }
    fn initial_error(selection: Selection, error: Self::AcceptanceError) -> Error {
        Error::Initial { selection, error }
    }
    fn advance_error(selection: Selection, error: Self::AcceptanceError) -> Error {
        Error::Advance { selection, error }
    }
    fn event_error(selection: Selection, error: Self::EventError) -> Error {
        Error::Event { selection, error }
    }
    fn input(selection: Option<Selection>, code: TI) -> Error {
        Error::Input { selection, code }
    }
    fn initial_receipt(selection: Selection, acceptance: Self::Acceptance) -> Initial {
        Initial {
            selection,
            acceptance,
        }
    }
    fn advanced<'j>(
        selection: Selection,
        acceptance: Self::Acceptance,
        retired: Option<NativeMnaDrivenRetiredStateV1<'j>>,
    ) -> Pull<'j> {
        Pull::Advanced {
            selection,
            acceptance,
            retired,
        }
    }
    fn event_result<'j>(
        selection: Selection,
        acceptance: Self::EventAcceptance,
        previous: NativeMnaDrivenRetiredStateV1<'j>,
        retired: Option<NativeMnaDrivenRetiredStateV1<'j>>,
    ) -> Pull<'j> {
        Pull::Event {
            selection,
            acceptance,
            previous,
            retired,
        }
    }
    fn finished<'j>(last_step_index: u64) -> Pull<'j> {
        Pull::Finished { last_step_index }
    }
}

#[derive(Debug)]
pub struct NativeMnaDrivenGeneralTimedEventPermitV1 {
    pub(super) scheduled: NativeMnaDrivenScheduledPermitV1,
}
type GeneralTimedPermit = NativeMnaDrivenGeneralTimedEventPermitV1;
#[derive(Debug)]
pub struct NativeMnaDrivenGeneralTimedEventTrajectoryV1<'p, 'a, 'j> {
    pub(super) inner: NativeMnaDrivenScheduledTrajectoryV1<'p, 'a, 'j>,
}
type GeneralTimedCursor<'p, 'a, 'j> = NativeMnaDrivenGeneralTimedEventTrajectoryV1<'p, 'a, 'j>;
impl<'j> GeneralTimedCursor<'_, '_, 'j> {
    pub fn current_descriptor(&self) -> NativeMnaDrivenAcceptedStateDescriptorV1 {
        self.inner.current_descriptor()
    }
    pub fn older_descriptor(&self) -> Option<NativeMnaDrivenAcceptedStateDescriptorV1> {
        self.inner.older_descriptor()
    }
    pub fn current_values(&self) -> &PinnedF64V1<'j> {
        self.inner.current_values()
    }
    pub fn older_values(&self) -> Option<&PinnedF64V1<'j>> {
        self.inner.older_values()
    }
    pub fn current_as_slice(&self) -> &[f64] {
        self.inner.current_as_slice()
    }
    pub fn older_as_slice(&self) -> Option<&[f64]> {
        self.inner.older_as_slice()
    }
    pub fn schedule_descriptor(&self) -> NativeMnaDrivenScheduleDescriptorV1 {
        self.inner.schedule_descriptor()
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaDrivenGeneralTimedEventInitialReceiptV1 {
    pub selection: NativeMnaDrivenScheduleSelectionReceiptV1,
    pub acceptance: NativeMnaDrivenGeneralAcceptanceReceiptV1,
}
type GeneralTimedInitial = NativeMnaDrivenGeneralTimedEventInitialReceiptV1;
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenGeneralTimedEventPullV1<'j> {
    Advanced {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        acceptance: NativeMnaDrivenGeneralAcceptanceReceiptV1,
        retired: Option<NativeMnaDrivenRetiredStateV1<'j>>,
    },
    Event {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        acceptance: NativeMnaDrivenGeneralEventAcceptanceReceiptV1,
        previous: NativeMnaDrivenRetiredStateV1<'j>,
        retired: Option<NativeMnaDrivenRetiredStateV1<'j>>,
    },
    Finished {
        last_step_index: u64,
    },
}
type GeneralTimedPull<'j> = NativeMnaDrivenGeneralTimedEventPullV1<'j>;
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenGeneralTimedEventErrorV1 {
    Schedule {
        error: NativeMnaDrivenScheduleErrorV1,
    },
    Program {
        error: NativeMnaDriveErrorV1,
    },
    Initial {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        error: NativeMnaDrivenGeneralAcceptanceErrorV1,
    },
    Input {
        selection: Option<NativeMnaDrivenScheduleSelectionReceiptV1>,
        code: NativeMnaDrivenTimedEventInputCodeV1,
    },
    Advance {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        error: NativeMnaDrivenGeneralAcceptanceErrorV1,
    },
    Event {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        error: NativeMnaDrivenGeneralEventAcceptanceErrorV1,
    },
}
type GeneralTimedError = NativeMnaDrivenGeneralTimedEventErrorV1;
impl From<NativeMnaDrivenScheduleErrorV1> for GeneralTimedError {
    fn from(error: NativeMnaDrivenScheduleErrorV1) -> Self {
        Self::Schedule { error }
    }
}
impl From<TimedNextError> for GeneralTimedError {
    fn from(error: TimedNextError) -> Self {
        match error {
            TimedNextError::Schedule(error) => Self::Schedule { error },
            TimedNextError::Program(error) => Self::Program { error },
        }
    }
}
pub(super) struct GeneralOpenTimedBackend;
#[allow(clippy::too_many_arguments)]
impl OpenTimedBackend for GeneralOpenTimedBackend {
    type Linear = GeneralLinear;
    type Acceptance = NativeMnaDrivenGeneralAcceptanceReceiptV1;
    type EventAcceptance = NativeMnaDrivenGeneralEventAcceptanceReceiptV1;
    type AcceptanceError = NativeMnaDrivenGeneralAcceptanceErrorV1;
    type EventError = NativeMnaDrivenGeneralEventAcceptanceErrorV1;
    type Error = GeneralTimedError;
    type Initial = GeneralTimedInitial;
    type Pull<'j> = GeneralTimedPull<'j>;
    fn initial<'j>(
        job: &'j JobBudgetV1,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        time: f64,
        linear: Self::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, Self::Acceptance), Self::AcceptanceError> {
        job.accept_driven_general_initial_inner(
            permit, structure, guess, program, time, linear, policy, cancel,
        )
    }
    fn be<'j>(
        job: &'j JobBudgetV1,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        time: f64,
        linear: Self::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, Self::Acceptance), Self::AcceptanceError> {
        job.accept_driven_general_be_inner(
            permit, structure, guess, program, previous, time, linear, policy, cancel,
        )
    }
    fn bdf2<'j>(
        job: &'j JobBudgetV1,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        older: &NativeMnaDrivenAcceptedStateV1<'j>,
        time: f64,
        linear: Self::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, Self::Acceptance), Self::AcceptanceError> {
        job.accept_driven_general_bdf2_inner(
            permit, structure, guess, program, previous, older, time, linear, policy, cancel,
        )
    }
    fn event<'j>(
        job: &'j JobBudgetV1,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        right: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        linear: Self::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, Self::EventAcceptance), Self::EventError> {
        job.accept_driven_general_event_inner(
            permit, structure, guess, program, right, previous, linear, policy, cancel,
        )
    }
    fn initial_error(selection: Selection, error: Self::AcceptanceError) -> GeneralTimedError {
        GeneralTimedError::Initial { selection, error }
    }
    fn advance_error(selection: Selection, error: Self::AcceptanceError) -> GeneralTimedError {
        GeneralTimedError::Advance { selection, error }
    }
    fn event_error(selection: Selection, error: Self::EventError) -> GeneralTimedError {
        GeneralTimedError::Event { selection, error }
    }
    fn input(selection: Option<Selection>, code: TI) -> GeneralTimedError {
        GeneralTimedError::Input { selection, code }
    }
    fn initial_receipt(selection: Selection, acceptance: Self::Acceptance) -> GeneralTimedInitial {
        GeneralTimedInitial {
            selection,
            acceptance,
        }
    }
    fn advanced<'j>(
        selection: Selection,
        acceptance: Self::Acceptance,
        retired: Option<NativeMnaDrivenRetiredStateV1<'j>>,
    ) -> GeneralTimedPull<'j> {
        GeneralTimedPull::Advanced {
            selection,
            acceptance,
            retired,
        }
    }
    fn event_result<'j>(
        selection: Selection,
        acceptance: Self::EventAcceptance,
        previous: NativeMnaDrivenRetiredStateV1<'j>,
        retired: Option<NativeMnaDrivenRetiredStateV1<'j>>,
    ) -> GeneralTimedPull<'j> {
        GeneralTimedPull::Event {
            selection,
            acceptance,
            previous,
            retired,
        }
    }
    fn finished<'j>(last_step_index: u64) -> GeneralTimedPull<'j> {
        GeneralTimedPull::Finished { last_step_index }
    }
}

impl JobBudgetV1 {
    pub fn bind_native_mna_driven_general_timed_schedule_v1<'a, 'j>(
        &'j self,
        permit: &GeneralTimedPermit,
        times: &'a PinnedF64V1<'j>,
        methods: &'a PinnedU64V1<'j>,
        cancel: &AtomicBool,
    ) -> SR<(
        NativeMnaDrivenScheduleV1<'a, 'j>,
        NativeMnaDrivenScheduleBindReceiptV1,
    )> {
        self.bind_driven_schedule_profile::<true>(&permit.scheduled, times, methods, cancel)
    }
    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn start_native_mna_driven_general_timed_event_trajectory_v1<'p, 'a, 'j>(
        &'j self,
        permit: &mut GeneralTimedPermit,
        schedule: &'p NativeMnaDrivenScheduleV1<'a, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        linear: GeneralLinear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(GeneralTimedCursor<'p, 'a, 'j>, GeneralTimedInitial), GeneralTimedError> {
        let (inner, receipt) = self.start_open_timed_backend::<GeneralOpenTimedBackend>(
            &mut permit.scheduled,
            schedule,
            structure,
            guess,
            program,
            linear,
            policy,
            cancel,
        )?;
        Ok((GeneralTimedCursor { inner }, receipt))
    }
    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn pull_native_mna_driven_general_timed_event_trajectory_v1<'j>(
        &'j self,
        permit: &mut GeneralTimedPermit,
        cursor: &mut GeneralTimedCursor<'_, '_, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        right_program: Option<&NativeMnaDriveProgramV1<'_, 'j>>,
        guess: Option<&PinnedF64V1<'j>>,
        linear: GeneralLinear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<GeneralTimedPull<'j>, GeneralTimedError> {
        self.pull_open_timed_backend::<GeneralOpenTimedBackend>(
            &mut permit.scheduled,
            &mut cursor.inner,
            structure,
            program,
            right_program,
            guess,
            linear,
            policy,
            cancel,
        )
    }
}
pub fn quote_native_mna_driven_general_timed_event_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_driven_general_timed_event_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, GeneralTimedPermit), E> {
    let (context, scheduled) = create_scheduled_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_METADATA_SHELL_BYTES_V1,
    )?;
    Ok((context, GeneralTimedPermit { scheduled }))
}

// Static backend selected at one actual lower. The new scope adds only its
// larger policy and actual result envelopes to the real existing cursor,
// plan and selector roles; all legacy role arrays stay unchanged.
const _: () = {
    assert!(size_of::<GeneralTimedPermit>() == size_of::<NativeMnaDrivenTimedEventPermitV1>());
    assert!(size_of::<GeneralTimedCursor>() == size_of::<NativeMnaDrivenTimedEventTrajectoryV1>());
    assert!(
        std::mem::align_of::<GeneralTimedPermit>()
            == std::mem::align_of::<NativeMnaDrivenTimedEventPermitV1>()
    );
    assert!(
        std::mem::align_of::<GeneralTimedCursor>()
            == std::mem::align_of::<NativeMnaDrivenTimedEventTrajectoryV1>()
    );
};
const fn general_timed_lower_max(roles: [usize; 19]) -> usize {
    let mut i = 0;
    let mut max = 0;
    while i < 18 {
        max = max_role(
            max,
            roles[i] - size_of::<&mut NativeMnaDrivenGeneralPermitV1>(),
        );
        i += 1;
    }
    max
}
const GT_G: usize = general_timed_lower_max(NATIVE_MNA_DRIVEN_GENERAL_METADATA_ROLES_V1);
const GT_GE: usize = general_timed_lower_max(NATIVE_MNA_DRIVEN_GENERAL_EVENT_METADATA_ROLES_V1);
const GT_P: usize = size_of::<GeneralLinear>();
const GT_D: usize = GT_P.saturating_sub(size_of::<GmresPolicyV1>());
const GT_START: usize =
    SCHEDULED_PLAN_RETAINED + size_of::<&mut GeneralTimedPermit>() + size_of::<Selection>() + GT_P;
const GT_RETAINED: usize = TIMED_EVENT_RETAINED + GT_P;
const GT_MOVE: usize = GT_RETAINED
    + max_roles([
        size_of::<NativeMnaDrivenAcceptedStateV1>()
            + size_of::<NativeMnaDrivenGeneralAcceptanceReceiptV1>(),
        size_of::<NativeMnaDrivenAcceptedStateV1>()
            + size_of::<NativeMnaDrivenGeneralEventAcceptanceReceiptV1>(),
        size_of::<GeneralTimedPull>(),
        max_role(
            size_of::<NativeMnaDrivenGeneralAcceptanceErrorV1>(),
            size_of::<NativeMnaDrivenGeneralEventAcceptanceErrorV1>(),
        ),
        size_of::<GeneralTimedError>(),
    ]);
pub const NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_METADATA_ROLES_V1: [usize; 9] = [
    NATIVE_MNA_DRIVEN_TIMED_EVENT_METADATA_ROLES_V1[0],
    NATIVE_MNA_DRIVEN_TIMED_EVENT_METADATA_ROLES_V1[1],
    max_role(
        TIMED_AUTH + GT_D,
        SCHEDULED_CALLER
            + GT_D
            + TIMED_RIGHT_REF
            + max_role(size_of::<TimedNextError>(), size_of::<GeneralTimedError>()),
    ),
    max_role(
        TIMED_SELECTOR + GT_D,
        SCHEDULED_CALLER + GT_D + TIMED_RIGHT_REF + size_of::<GeneralTimedError>(),
    ),
    max_role(
        GT_START + GT_G,
        GT_START
            + max_role(
                size_of::<GeneralTimedCursor>() + size_of::<GeneralTimedInitial>(),
                size_of::<GeneralTimedError>(),
            ),
    ),
    GT_RETAINED + GT_G,
    GT_MOVE,
    max_role(GT_RETAINED + GT_GE, GT_MOVE),
    max_role(
        SCHEDULED_CALLER
            + GT_D
            + TIMED_RIGHT_REF
            + size_of::<ContextInner>()
            + max_roles([
                size_of::<GeneralTimedPull>(),
                size_of::<GeneralTimedInitial>(),
                size_of::<GeneralTimedError>(),
            ]),
        size_of::<ResourceContextV1>()
            + size_of::<GeneralTimedPermit>()
            + size_of::<ResourceContextQuoteV1>(),
    ),
];
pub const NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_METADATA_SHELL_BYTES_V1: u64 = {
    let max = max_role(
        max_role(
            SHELL_BYTES as usize,
            NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_METADATA_SHELL_BYTES_V1 as usize,
        ),
        max_role(
            NATIVE_MNA_DRIVEN_GENERAL_EVENT_METADATA_SHELL_BYTES_V1 as usize,
            max_role(
                NATIVE_MNA_DRIVEN_GENERAL_METADATA_SHELL_BYTES_V1 as usize,
                max_roles(NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_METADATA_ROLES_V1),
            ),
        ),
    );
    assert!(max as u128 <= u64::MAX as u128);
    max as u64
};
