//! Explicit open-conductance authored roster. Same immutable actual rows,
//! one paid selector, and the existing preselected open timed transaction.
#![allow(clippy::result_large_err)]
use super::super::open_timed::{GeneralOpenTimedBackend, LegacyOpenTimedBackend, OpenTimedBackend};
use super::*;

#[derive(Debug)]
pub struct NativeMnaDrivenOpenTimedEventRosterPermitV1 {
    timed: NativeMnaDrivenOpenTimedEventPermitV1,
}
type OpenPermit = NativeMnaDrivenOpenTimedEventRosterPermitV1;
impl OpenPermit {
    pub fn timed_mut(&mut self) -> &mut NativeMnaDrivenOpenTimedEventPermitV1 {
        &mut self.timed
    }
}

#[derive(Debug)]
pub struct NativeMnaDrivenOpenTimedEventRosterV1<'a, 'j> {
    inner: Roster<'a, 'j>,
}
type OpenRoster<'a, 'j> = NativeMnaDrivenOpenTimedEventRosterV1<'a, 'j>;
impl OpenRoster<'_, '_> {
    pub fn descriptor(&self) -> NativeMnaDrivenTimedEventRosterDescriptorV1 {
        self.inner.descriptor()
    }
}

#[derive(Debug)]
pub struct NativeMnaDrivenOpenTimedEventRosterCursorV1<'r, 'a, 'j> {
    roster: &'r OpenRoster<'a, 'j>,
    timed: NativeMnaDrivenOpenTimedEventTrajectoryV1<'r, 'a, 'j>,
    active_program: &'a Program<'a, 'j>,
}
type OpenRunner<'r, 'a, 'j> = NativeMnaDrivenOpenTimedEventRosterCursorV1<'r, 'a, 'j>;
impl<'j> OpenRunner<'_, '_, 'j> {
    pub fn current_descriptor(&self) -> NativeMnaDrivenAcceptedStateDescriptorV1 {
        self.timed.current_descriptor()
    }
    pub fn older_descriptor(&self) -> Option<NativeMnaDrivenAcceptedStateDescriptorV1> {
        self.timed.older_descriptor()
    }
    pub fn current_values(&self) -> &PinnedF64V1<'j> {
        self.timed.current_values()
    }
    pub fn older_values(&self) -> Option<&PinnedF64V1<'j>> {
        self.timed.older_values()
    }
    pub fn current_as_slice(&self) -> &[f64] {
        self.timed.current_as_slice()
    }
    pub fn older_as_slice(&self) -> Option<&[f64]> {
        self.timed.older_as_slice()
    }
    pub fn schedule_descriptor(&self) -> NativeMnaDrivenScheduleDescriptorV1 {
        self.timed.schedule_descriptor()
    }
    pub fn roster_descriptor(&self) -> NativeMnaDrivenTimedEventRosterDescriptorV1 {
        self.roster.descriptor()
    }
    pub fn active_program(&self) -> NativeMnaDriveProgramDescriptorV1 {
        self.active_program.descriptor()
    }
}

#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenOpenTimedEventRosterErrorV1 {
    Auth {
        cause: NativeMnaDrivenTimedEventRosterCauseV1,
    },
    Timed {
        selection: Option<NativeMnaDrivenTimedEventRosterSelectionV1>,
        error: NativeMnaDrivenOpenTimedEventErrorV1,
    },
    Select {
        schedule_selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        active_work: Option<WorkPrepayReceiptV1>,
        cause: NativeMnaDrivenTimedEventRosterCauseV1,
    },
}
type OpenError = NativeMnaDrivenOpenTimedEventRosterErrorV1;
impl From<RosterFindError> for OpenError {
    fn from(error: RosterFindError) -> Self {
        Self::Select {
            schedule_selection: error.schedule_selection,
            active_work: error.active_work,
            cause: error.cause,
        }
    }
}
#[derive(Debug)]
pub struct NativeMnaDrivenOpenTimedEventRosterPullV1<'j> {
    pub selection: Option<NativeMnaDrivenTimedEventRosterSelectionV1>,
    pub outcome: NativeMnaDrivenOpenTimedEventPullV1<'j>,
}
type OpenPull<'j> = NativeMnaDrivenOpenTimedEventRosterPullV1<'j>;
type OpenResult<T> = Result<T, OpenError>;

impl JobBudgetV1 {
    #[allow(clippy::too_many_arguments)]
    pub fn bind_native_mna_driven_open_timed_event_roster_v1<'a, 'j>(
        &'j self,
        permit: &OpenPermit,
        schedule: &'a NativeMnaDrivenScheduleV1<'a, 'j>,
        structure: &'a NativeMnaStructureV1<'j>,
        initial_program: &'a Program<'a, 'j>,
        rows: &'a [Row<'a, 'j>],
        cancel: &AtomicBool,
    ) -> Result<(OpenRoster<'a, 'j>, BR), BE> {
        let (inner, receipt) = self.bind_timed_roster_profile::<true>(
            &permit.timed.scheduled,
            schedule,
            structure,
            initial_program,
            rows,
            cancel,
        )?;
        Ok((OpenRoster { inner }, receipt))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn start_native_mna_driven_open_timed_event_roster_v1<'r, 'a, 'j>(
        &'j self,
        permit: &mut OpenPermit,
        roster: &'r OpenRoster<'a, 'j>,
        guess: &PinnedF64V1<'j>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> OpenResult<(
        OpenRunner<'r, 'a, 'j>,
        NativeMnaDrivenOpenTimedEventInitialReceiptV1,
    )> {
        let (inner, receipt) = self.start_open_roster_backend::<LegacyOpenRosterBackend>(
            &mut permit.timed.scheduled,
            &roster.inner,
            guess,
            gmres,
            policy,
            cancel,
        )?;
        Ok((
            OpenRunner {
                roster,
                timed: NativeMnaDrivenOpenTimedEventTrajectoryV1 { inner },
                active_program: roster.inner.initial_program,
            },
            receipt,
        ))
    }
    #[allow(clippy::too_many_arguments)]
    fn start_open_roster_backend<'r, 'a, 'j, B: OpenRosterBackend>(
        &'j self,
        permit: &mut NativeMnaDrivenScheduledPermitV1,
        roster: &'r Roster<'a, 'j>,
        guess: &PinnedF64V1<'j>,
        linear: <B::Timed as OpenTimedBackend>::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<
        (
            NativeMnaDrivenScheduledTrajectoryV1<'r, 'a, 'j>,
            <B::Timed as OpenTimedBackend>::Initial,
        ),
        B::Error,
    > {
        self.timed_roster_identity(roster).map_err(B::auth_error)?;
        self.timed_roster_inputs_profile::<true>(
            permit,
            roster.schedule,
            roster.structure,
            roster.initial_program,
            cancel,
        )
        .map_err(|(_, cause)| B::auth_error(cause))?;
        let (timed, receipt) = self
            .start_open_timed_backend::<B::Timed>(
                permit,
                roster.schedule,
                roster.structure,
                guess,
                roster.initial_program,
                linear,
                policy,
                cancel,
            )
            .map_err(|error| B::timed_error(None, error))?;
        Ok((timed, receipt))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn pull_native_mna_driven_open_timed_event_roster_v1<'j>(
        &'j self,
        permit: &mut OpenPermit,
        cursor: &mut OpenRunner<'_, '_, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> OpenResult<OpenPull<'j>> {
        self.pull_open_roster_backend::<LegacyOpenRosterBackend>(
            &mut permit.timed.scheduled,
            &cursor.roster.inner,
            &mut cursor.timed.inner,
            &mut cursor.active_program,
            guess,
            gmres,
            policy,
            cancel,
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn pull_open_roster_backend<'a, 'j, B: OpenRosterBackend>(
        &'j self,
        permit: &mut NativeMnaDrivenScheduledPermitV1,
        roster: &Roster<'a, 'j>,
        timed: &mut NativeMnaDrivenScheduledTrajectoryV1<'_, 'a, 'j>,
        active: &mut &'a Program<'a, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        linear: <B::Timed as OpenTimedBackend>::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<B::Pull<'j>, B::Error> {
        self.timed_roster_identity(roster).map_err(B::auth_error)?;
        if !std::ptr::eq(roster.schedule, timed.schedule) {
            return Err(B::auth_error(input(RCode::Invariant)));
        }
        let Some((ordinal, preceding)) = self
            .timed_next_profile::<true>(permit, timed, roster.structure, active, cancel)
            .map_err(|error| B::timed_error(None, error.into()))?
        else {
            return Ok(B::wrap(
                None,
                <B::Timed as OpenTimedBackend>::finished(
                    timed.trajectory.current.state.descriptor.step_index,
                ),
            ));
        };
        let selection = self
            .schedule_select_profile::<true>(roster.schedule, ordinal, Some(preceding), cancel)
            .map_err(|error| B::timed_error(None, error.into()))?;
        if selection.method_tag == 3 {
            self.open_roster_event_backend::<B>(
                permit, roster, timed, active, guess, linear, policy, cancel, selection,
            )
        } else {
            self.open_roster_elapsed_backend::<B>(
                permit, roster, timed, active, guess, linear, policy, cancel, selection,
            )
        }
    }

    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn open_roster_elapsed_backend<'a, 'j, B: OpenRosterBackend>(
        &'j self,
        permit: &mut NativeMnaDrivenScheduledPermitV1,
        roster: &Roster<'a, 'j>,
        timed: &mut NativeMnaDrivenScheduledTrajectoryV1<'_, 'a, 'j>,
        active: &Program<'a, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        linear: <B::Timed as OpenTimedBackend>::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
    ) -> Result<B::Pull<'j>, B::Error> {
        let outcome = self
            .open_timed_elapsed_backend::<B::Timed>(
                permit,
                timed,
                roster.structure,
                active,
                guess,
                linear,
                policy,
                cancel,
                selection,
            )
            .map_err(|error| B::timed_error(None, error))?;
        Ok(B::wrap(None, outcome))
    }

    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn open_roster_event_backend<'a, 'j, B: OpenRosterBackend>(
        &'j self,
        permit: &mut NativeMnaDrivenScheduledPermitV1,
        roster: &Roster<'a, 'j>,
        timed: &mut NativeMnaDrivenScheduledTrajectoryV1<'_, 'a, 'j>,
        active: &mut &'a Program<'a, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        linear: <B::Timed as OpenTimedBackend>::Linear,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        schedule_selection: NativeMnaDrivenScheduleSelectionReceiptV1,
    ) -> Result<B::Pull<'j>, B::Error> {
        let (right, selection) = self.timed_roster_find_profile::<true>(
            permit,
            roster,
            active,
            schedule_selection,
            cancel,
        )?;
        let outcome = self
            .open_timed_event_backend::<B::Timed>(
                permit,
                timed,
                roster.structure,
                active,
                right,
                guess,
                linear,
                policy,
                cancel,
                schedule_selection,
            )
            .map_err(|error| B::timed_error(Some(selection), error))?;
        // The actual Event has committed. Only the real active borrowed
        // program pointer and output envelope are moved after publication.
        *active = right;
        Ok(B::wrap(Some(selection), outcome))
    }
}

pub fn quote_native_mna_driven_open_timed_event_roster_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_driven_open_timed_event_roster_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, OpenPermit), E> {
    create_native_mna_driven_open_timed_event_roster_context_with_shell_v1(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1,
    )
}
pub(in crate::resource_context_v1::ledger_v1) fn create_native_mna_driven_open_timed_event_roster_context_with_shell_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
    shell: u64,
) -> Result<(ResourceContextV1, OpenPermit), E> {
    let (context, scheduled) = create_scheduled_context_with_shell(request, slots, cancel, shell)?;
    Ok((
        context,
        OpenPermit {
            timed: NativeMnaDrivenOpenTimedEventPermitV1 { scheduled },
        },
    ))
}

const _: () = {
    assert!(size_of::<OpenPermit>() == size_of::<RP>());
    assert!(size_of::<OpenRoster>() == size_of::<Roster>());
    assert!(size_of::<OpenRunner>() == size_of::<Runner>());
    assert!(std::mem::align_of::<OpenPermit>() == std::mem::align_of::<RP>());
    assert!(std::mem::align_of::<OpenRoster>() == std::mem::align_of::<Roster>());
    assert!(std::mem::align_of::<OpenRunner>() == std::mem::align_of::<Runner>());
};
// These are the same borrowed row/cursor roles. The true open timed
// transaction runs after search work and its row references are released.
const OPEN_ROSTER_OVERLAY: usize = size_of::<OpenRoster>()
    + size_of::<&OpenRoster>()
    + size_of::<&Program>()
    + size_of::<&mut OpenRunner>();
const OPEN_ROSTER_SELECT: usize = SCHEDULED_CALLER
    + OPEN_ROSTER_OVERLAY
    + size_of::<WorkPrepayV1>()
    + size_of::<NativeMnaDrivenScheduleSelectionReceiptV1>()
    + size_of::<[u64; 3]>()
    + size_of::<&Row>()
    + max_roles([
        R_AUTH,
        max_role(size_of::<RosterFindError>(), size_of::<OpenError>()),
        size_of::<RSelection>() + size_of::<&Program>() + size_of::<WorkPrepayReceiptV1>(),
    ]);
const OPEN_ROSTER_RESULT: usize = SCHEDULED_CALLER
    + OPEN_ROSTER_OVERLAY
    + size_of::<ContextInner>()
    + max_roles([
        size_of::<OpenPull>(),
        size_of::<OpenError>(),
        size_of::<NativeMnaDrivenOpenTimedEventInitialReceiptV1>(),
    ]);
const OPEN_TIMED_ROLES: [usize; 9] = NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_METADATA_ROLES_V1;
pub const NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_ROSTER_METADATA_ROLES_V1: [usize; 10] = [
    NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_ROLES_V1[0],
    NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_ROLES_V1[1],
    NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_ROLES_V1[2],
    NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_ROLES_V1[3],
    OPEN_ROSTER_OVERLAY + max_role(OPEN_TIMED_ROLES[2], TIMED_AUTH + size_of::<RC>()),
    OPEN_TIMED_ROLES[3] + OPEN_ROSTER_OVERLAY,
    OPEN_ROSTER_SELECT,
    max_roles([
        OPEN_TIMED_ROLES[4],
        OPEN_TIMED_ROLES[5],
        OPEN_TIMED_ROLES[6],
        OPEN_TIMED_ROLES[7],
    ]) + OPEN_ROSTER_OVERLAY
        + size_of::<Option<RSelection>>(),
    OPEN_ROSTER_RESULT,
    size_of::<ResourceContextV1>() + size_of::<OpenPermit>() + size_of::<ResourceContextQuoteV1>(),
];
pub const NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1: u64 = {
    let bytes = max_role(
        max_role(
            NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_METADATA_SHELL_BYTES_V1 as usize,
            NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1 as usize,
        ),
        max_roles(NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_ROSTER_METADATA_ROLES_V1),
    );
    assert!(bytes as u128 <= u64::MAX as u128);
    bytes as u64
};

// Static dispatch wraps the same genuine immutable roster and preselected
// timed operation. No profile may select a second schedule row or retain a
// separate cursor/program history.
trait OpenRosterBackend {
    type Timed: OpenTimedBackend;
    type Error: From<RosterFindError>;
    type Pull<'j>;
    fn auth_error(cause: RC) -> Self::Error;
    fn timed_error(
        selection: Option<RSelection>,
        error: <Self::Timed as OpenTimedBackend>::Error,
    ) -> Self::Error;
    fn wrap<'j>(
        selection: Option<RSelection>,
        outcome: <Self::Timed as OpenTimedBackend>::Pull<'j>,
    ) -> Self::Pull<'j>;
}
struct LegacyOpenRosterBackend;
impl OpenRosterBackend for LegacyOpenRosterBackend {
    type Timed = LegacyOpenTimedBackend;
    type Error = OpenError;
    type Pull<'j> = OpenPull<'j>;
    fn auth_error(cause: RC) -> OpenError {
        OpenError::Auth { cause }
    }
    fn timed_error(
        selection: Option<RSelection>,
        error: NativeMnaDrivenOpenTimedEventErrorV1,
    ) -> OpenError {
        OpenError::Timed { selection, error }
    }
    fn wrap<'j>(
        selection: Option<RSelection>,
        outcome: <Self::Timed as OpenTimedBackend>::Pull<'j>,
    ) -> Self::Pull<'j> {
        OpenPull { selection, outcome }
    }
}

/// Roster capability retains its sufficiently quoted timed authority without
/// exposing a mutable permit that could be swapped with a smaller context.
#[derive(Debug)]
pub struct NativeMnaDrivenGeneralTimedEventRosterPermitV1 {
    timed: NativeMnaDrivenGeneralTimedEventPermitV1,
}
type GeneralRosterPermit = NativeMnaDrivenGeneralTimedEventRosterPermitV1;
#[derive(Debug)]
pub struct NativeMnaDrivenGeneralTimedEventRosterV1<'a, 'j> {
    inner: Roster<'a, 'j>,
}
type GeneralRoster<'a, 'j> = NativeMnaDrivenGeneralTimedEventRosterV1<'a, 'j>;
impl GeneralRoster<'_, '_> {
    pub fn descriptor(&self) -> NativeMnaDrivenTimedEventRosterDescriptorV1 {
        self.inner.descriptor()
    }
}
#[derive(Debug)]
pub struct NativeMnaDrivenGeneralTimedEventRosterCursorV1<'r, 'a, 'j> {
    roster: &'r GeneralRoster<'a, 'j>,
    timed: NativeMnaDrivenGeneralTimedEventTrajectoryV1<'r, 'a, 'j>,
    active_program: &'a Program<'a, 'j>,
}
type GeneralRunner<'r, 'a, 'j> = NativeMnaDrivenGeneralTimedEventRosterCursorV1<'r, 'a, 'j>;
impl<'j> GeneralRunner<'_, '_, 'j> {
    pub fn current_descriptor(&self) -> NativeMnaDrivenAcceptedStateDescriptorV1 {
        self.timed.current_descriptor()
    }
    pub fn older_descriptor(&self) -> Option<NativeMnaDrivenAcceptedStateDescriptorV1> {
        self.timed.older_descriptor()
    }
    pub fn current_values(&self) -> &PinnedF64V1<'j> {
        self.timed.current_values()
    }
    pub fn older_values(&self) -> Option<&PinnedF64V1<'j>> {
        self.timed.older_values()
    }
    pub fn current_as_slice(&self) -> &[f64] {
        self.timed.current_as_slice()
    }
    pub fn older_as_slice(&self) -> Option<&[f64]> {
        self.timed.older_as_slice()
    }
    pub fn schedule_descriptor(&self) -> NativeMnaDrivenScheduleDescriptorV1 {
        self.timed.schedule_descriptor()
    }
    pub fn roster_descriptor(&self) -> NativeMnaDrivenTimedEventRosterDescriptorV1 {
        self.roster.descriptor()
    }
    pub fn active_program(&self) -> NativeMnaDriveProgramDescriptorV1 {
        self.active_program.descriptor()
    }
}

#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenGeneralTimedEventRosterErrorV1 {
    Auth {
        cause: NativeMnaDrivenTimedEventRosterCauseV1,
    },
    Timed {
        selection: Option<NativeMnaDrivenTimedEventRosterSelectionV1>,
        error: NativeMnaDrivenGeneralTimedEventErrorV1,
    },
    Select {
        schedule_selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        active_work: Option<WorkPrepayReceiptV1>,
        cause: NativeMnaDrivenTimedEventRosterCauseV1,
    },
}
type GeneralRosterError = NativeMnaDrivenGeneralTimedEventRosterErrorV1;
impl From<RosterFindError> for GeneralRosterError {
    fn from(error: RosterFindError) -> Self {
        Self::Select {
            schedule_selection: error.schedule_selection,
            active_work: error.active_work,
            cause: error.cause,
        }
    }
}
#[derive(Debug)]
pub struct NativeMnaDrivenGeneralTimedEventRosterPullV1<'j> {
    pub selection: Option<NativeMnaDrivenTimedEventRosterSelectionV1>,
    pub outcome: NativeMnaDrivenGeneralTimedEventPullV1<'j>,
}
type GeneralRosterPull<'j> = NativeMnaDrivenGeneralTimedEventRosterPullV1<'j>;
struct GeneralOpenRosterBackend;
impl OpenRosterBackend for GeneralOpenRosterBackend {
    type Timed = GeneralOpenTimedBackend;
    type Error = GeneralRosterError;
    type Pull<'j> = GeneralRosterPull<'j>;
    fn auth_error(cause: RC) -> GeneralRosterError {
        GeneralRosterError::Auth { cause }
    }
    fn timed_error(
        selection: Option<RSelection>,
        error: NativeMnaDrivenGeneralTimedEventErrorV1,
    ) -> GeneralRosterError {
        GeneralRosterError::Timed { selection, error }
    }
    fn wrap<'j>(
        selection: Option<RSelection>,
        outcome: <Self::Timed as OpenTimedBackend>::Pull<'j>,
    ) -> Self::Pull<'j> {
        GeneralRosterPull { selection, outcome }
    }
}

impl JobBudgetV1 {
    /// Authored schedule-v2 using the actual roster context's authority; no
    /// mutable access to the lower permit and no separate plan format.
    pub fn bind_native_mna_driven_general_timed_event_roster_schedule_v1<'a, 'j>(
        &'j self,
        permit: &GeneralRosterPermit,
        times: &'a PinnedF64V1<'j>,
        methods: &'a PinnedU64V1<'j>,
        cancel: &AtomicBool,
    ) -> SR<(
        NativeMnaDrivenScheduleV1<'a, 'j>,
        NativeMnaDrivenScheduleBindReceiptV1,
    )> {
        self.bind_driven_schedule_profile::<true>(&permit.timed.scheduled, times, methods, cancel)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn bind_native_mna_driven_general_timed_event_roster_v1<'a, 'j>(
        &'j self,
        permit: &GeneralRosterPermit,
        schedule: &'a NativeMnaDrivenScheduleV1<'a, 'j>,
        structure: &'a NativeMnaStructureV1<'j>,
        initial_program: &'a Program<'a, 'j>,
        rows: &'a [Row<'a, 'j>],
        cancel: &AtomicBool,
    ) -> Result<(GeneralRoster<'a, 'j>, BR), BE> {
        let (inner, receipt) = self.bind_timed_roster_profile::<true>(
            &permit.timed.scheduled,
            schedule,
            structure,
            initial_program,
            rows,
            cancel,
        )?;
        Ok((GeneralRoster { inner }, receipt))
    }
    #[allow(clippy::too_many_arguments)]
    pub fn start_native_mna_driven_general_timed_event_roster_v1<'r, 'a, 'j>(
        &'j self,
        permit: &mut GeneralRosterPermit,
        roster: &'r GeneralRoster<'a, 'j>,
        guess: &PinnedF64V1<'j>,
        linear: NativeMnaGeneralLinearPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<
        (
            GeneralRunner<'r, 'a, 'j>,
            NativeMnaDrivenGeneralTimedEventInitialReceiptV1,
        ),
        GeneralRosterError,
    > {
        let (inner, receipt) = self.start_open_roster_backend::<GeneralOpenRosterBackend>(
            &mut permit.timed.scheduled,
            &roster.inner,
            guess,
            linear,
            policy,
            cancel,
        )?;
        Ok((
            GeneralRunner {
                roster,
                timed: NativeMnaDrivenGeneralTimedEventTrajectoryV1 { inner },
                active_program: roster.inner.initial_program,
            },
            receipt,
        ))
    }
    #[allow(clippy::too_many_arguments)]
    pub fn pull_native_mna_driven_general_timed_event_roster_v1<'j>(
        &'j self,
        permit: &mut GeneralRosterPermit,
        cursor: &mut GeneralRunner<'_, '_, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        linear: NativeMnaGeneralLinearPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<GeneralRosterPull<'j>, GeneralRosterError> {
        self.pull_open_roster_backend::<GeneralOpenRosterBackend>(
            &mut permit.timed.scheduled,
            &cursor.roster.inner,
            &mut cursor.timed.inner,
            &mut cursor.active_program,
            guess,
            linear,
            policy,
            cancel,
        )
    }
}
pub fn quote_native_mna_driven_general_timed_event_roster_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_driven_general_timed_event_roster_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, GeneralRosterPermit), E> {
    create_native_mna_driven_general_timed_event_roster_context_with_shell_v1(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1,
    )
}
pub(in crate::resource_context_v1::ledger_v1) fn create_native_mna_driven_general_timed_event_roster_context_with_shell_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
    shell: u64,
) -> Result<(ResourceContextV1, GeneralRosterPermit), E> {
    let need = NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1;
    if shell < need {
        return Err(limit(
            ResourceLedgerCodeV1::MetadataLimit,
            ResourceLedgerDimensionV1::MetadataBytes,
            Some(ResourceLedgerLayerV1::Metadata),
            u128::from(need),
            u128::from(shell),
        ));
    }
    let (context, scheduled) = create_scheduled_context_with_shell(request, slots, cancel, shell)?;
    Ok((
        context,
        GeneralRosterPermit {
            timed: NativeMnaDrivenGeneralTimedEventPermitV1 { scheduled },
        },
    ))
}

// New general-roster result envelopes are quoted independently. The actual
// borrowed roster scan and immutable row search retain their existing
// authority and work; the actual general timed numerical operation is
// sequential with row lookup, never retaining duplicate numerical state.
const _: () = {
    assert!(size_of::<GeneralRosterPermit>() == size_of::<RP>());
    assert!(size_of::<GeneralRoster>() == size_of::<Roster>());
    assert!(size_of::<GeneralRunner>() == size_of::<Runner>());
    assert!(std::mem::align_of::<GeneralRosterPermit>() == std::mem::align_of::<RP>());
    assert!(std::mem::align_of::<GeneralRoster>() == std::mem::align_of::<Roster>());
    assert!(std::mem::align_of::<GeneralRunner>() == std::mem::align_of::<Runner>());
};
const GR_GT: [usize; 9] = NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_METADATA_ROLES_V1;
const GR_OVERLAY: usize = size_of::<GeneralRoster>()
    + size_of::<&GeneralRoster>()
    + size_of::<&Program>()
    + size_of::<&mut GeneralRunner>();
const GR_D: usize =
    size_of::<NativeMnaGeneralLinearPolicyV1>().saturating_sub(size_of::<GmresPolicyV1>());
const GR_AUTH: usize = max_role(GR_GT[2], TIMED_AUTH + GR_D + size_of::<RC>());
const GR_LOOKUP: usize = SCHEDULED_CALLER
    + GR_D
    + GR_OVERLAY
    + size_of::<WorkPrepayV1>()
    + size_of::<NativeMnaDrivenScheduleSelectionReceiptV1>()
    + size_of::<[u64; 3]>()
    + size_of::<&Row>()
    + max_roles([
        R_AUTH,
        max_role(
            size_of::<RosterFindError>(),
            size_of::<GeneralRosterError>(),
        ),
        size_of::<RSelection>() + size_of::<&Program>() + size_of::<WorkPrepayReceiptV1>(),
    ]);
const GR_RESULT: usize = SCHEDULED_CALLER
    + GR_D
    + GR_OVERLAY
    + size_of::<ContextInner>()
    + max_roles([
        size_of::<GeneralRosterPull>(),
        size_of::<GeneralRosterError>(),
        size_of::<NativeMnaDrivenGeneralTimedEventInitialReceiptV1>(),
    ]);
pub const NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_ROSTER_METADATA_ROLES_V1: [usize; 10] = [
    NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_ROLES_V1[0],
    NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_ROLES_V1[1],
    NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_ROLES_V1[2],
    NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_ROLES_V1[3],
    GR_OVERLAY + GR_AUTH,
    GR_GT[3] + GR_OVERLAY,
    GR_LOOKUP,
    max_roles([GR_GT[4], GR_GT[5], GR_GT[6], GR_GT[7]])
        + GR_OVERLAY
        + size_of::<Option<RSelection>>(),
    GR_RESULT,
    size_of::<ResourceContextV1>()
        + size_of::<GeneralRosterPermit>()
        + size_of::<ResourceContextQuoteV1>(),
];
pub const NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1: u64 = {
    let max = max_role(
        max_role(
            SHELL_BYTES as usize,
            NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_METADATA_SHELL_BYTES_V1 as usize,
        ),
        max_role(
            NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1 as usize,
            max_role(
                NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1 as usize,
                max_roles(NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_ROSTER_METADATA_ROLES_V1),
            ),
        ),
    );
    assert!(max as u128 <= u64::MAX as u128);
    max as u64
};
