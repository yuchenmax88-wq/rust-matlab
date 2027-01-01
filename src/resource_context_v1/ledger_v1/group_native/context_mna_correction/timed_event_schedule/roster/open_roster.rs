//! Explicit open-conductance authored roster. Same immutable actual rows,
//! one paid selector, and the existing preselected open timed transaction.
#![allow(clippy::result_large_err)]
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
        self.timed_roster_identity(&roster.inner)
            .map_err(|cause| OpenError::Auth { cause })?;
        self.timed_roster_inputs_profile::<true>(
            &permit.timed.scheduled,
            roster.inner.schedule,
            roster.inner.structure,
            roster.inner.initial_program,
            cancel,
        )
        .map_err(|(_, cause)| OpenError::Auth { cause })?;
        let (timed, receipt) = self
            .start_native_mna_driven_open_timed_event_trajectory_v1(
                &mut permit.timed,
                roster.inner.schedule,
                roster.inner.structure,
                guess,
                roster.inner.initial_program,
                gmres,
                policy,
                cancel,
            )
            .map_err(|error| OpenError::Timed {
                selection: None,
                error,
            })?;
        Ok((
            OpenRunner {
                roster,
                timed,
                active_program: roster.inner.initial_program,
            },
            receipt,
        ))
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
        self.timed_roster_identity(&cursor.roster.inner)
            .map_err(|cause| OpenError::Auth { cause })?;
        if !std::ptr::eq(cursor.roster.inner.schedule, cursor.timed.inner.schedule) {
            return Err(OpenError::Auth {
                cause: input(RCode::Invariant),
            });
        }
        let Some((ordinal, preceding)) = self
            .timed_next_profile::<true>(
                &permit.timed.scheduled,
                &cursor.timed.inner,
                cursor.roster.inner.structure,
                cursor.active_program,
                cancel,
            )
            .map_err(|error| OpenError::Timed {
                selection: None,
                error: error.into(),
            })?
        else {
            return Ok(OpenPull {
                selection: None,
                outcome: NativeMnaDrivenOpenTimedEventPullV1::Finished {
                    last_step_index: cursor
                        .timed
                        .inner
                        .trajectory
                        .current
                        .state
                        .descriptor
                        .step_index,
                },
            });
        };
        let selection = self
            .schedule_select_profile::<true>(
                cursor.roster.inner.schedule,
                ordinal,
                Some(preceding),
                cancel,
            )
            .map_err(|error| OpenError::Timed {
                selection: None,
                error: error.into(),
            })?;
        if selection.method_tag == 3 {
            self.open_roster_pull_event(permit, cursor, guess, gmres, policy, cancel, selection)
        } else {
            self.open_roster_pull_elapsed(permit, cursor, guess, gmres, policy, cancel, selection)
        }
    }

    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn open_roster_pull_elapsed<'j>(
        &'j self,
        permit: &mut OpenPermit,
        cursor: &mut OpenRunner<'_, '_, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
    ) -> OpenResult<OpenPull<'j>> {
        let outcome = self
            .open_timed_elapsed_pull(
                &mut permit.timed,
                &mut cursor.timed,
                cursor.roster.inner.structure,
                cursor.active_program,
                guess,
                gmres,
                policy,
                cancel,
                selection,
            )
            .map_err(|error| OpenError::Timed {
                selection: None,
                error,
            })?;
        Ok(OpenPull {
            selection: None,
            outcome,
        })
    }

    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn open_roster_pull_event<'a, 'j>(
        &'j self,
        permit: &mut OpenPermit,
        cursor: &mut OpenRunner<'_, 'a, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        schedule_selection: NativeMnaDrivenScheduleSelectionReceiptV1,
    ) -> OpenResult<OpenPull<'j>> {
        let (right, selection) = self.timed_roster_find_profile::<true>(
            &permit.timed.scheduled,
            &cursor.roster.inner,
            cursor.active_program,
            schedule_selection,
            cancel,
        )?;
        let outcome = self
            .open_timed_event_pull(
                &mut permit.timed,
                &mut cursor.timed,
                cursor.roster.inner.structure,
                cursor.active_program,
                right,
                guess,
                gmres,
                policy,
                cancel,
                schedule_selection,
            )
            .map_err(|error| OpenError::Timed {
                selection: Some(selection),
                error,
            })?;
        // The actual Event has committed. Only the real active borrowed
        // program pointer and output envelope are moved after publication.
        cursor.active_program = right;
        Ok(OpenPull {
            selection: Some(selection),
            outcome,
        })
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
