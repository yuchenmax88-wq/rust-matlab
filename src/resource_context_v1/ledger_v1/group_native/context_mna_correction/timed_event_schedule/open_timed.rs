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
        let mut guard = self.schedule_entry(&permit.scheduled, cancel)?;
        self.authenticate_schedule_profile::<true>(schedule, &mut guard)?;
        drop(guard);
        let selection = self.schedule_select_profile::<true>(schedule, 0, None, cancel)?;
        let (current, acceptance) = self
            .accept_driven_open_initial_inner(
                &mut permit.scheduled.trajectory.driven,
                structure,
                guess,
                program,
                f64::from_bits(selection.target_time_bits),
                gmres,
                policy,
                cancel,
            )
            .map_err(|error| Error::Initial { selection, error })?;
        Ok((
            Cursor {
                inner: NativeMnaDrivenScheduledTrajectoryV1 {
                    schedule,
                    trajectory: NativeMnaDrivenTrajectoryV1 {
                        current,
                        older: None,
                    },
                },
            },
            Initial {
                selection,
                acceptance,
            },
        ))
    }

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
        let Some((ordinal, preceding)) = self.timed_next_profile::<true>(
            &permit.scheduled,
            &cursor.inner,
            structure,
            program,
            cancel,
        )?
        else {
            if right_program.is_some() {
                return Err(Error::Input {
                    selection: None,
                    code: TI::UnexpectedRightProgram,
                });
            }
            return Ok(Pull::Finished {
                last_step_index: cursor.inner.trajectory.current.state.descriptor.step_index,
            });
        };
        let selection = self.schedule_select_profile::<true>(
            cursor.inner.schedule,
            ordinal,
            Some(preceding),
            cancel,
        )?;
        if selection.method_tag == 3 {
            let Some(right_program) = right_program else {
                return Err(Error::Input {
                    selection: Some(selection),
                    code: TI::MissingRightProgram,
                });
            };
            return self.open_timed_event_pull(
                permit,
                cursor,
                structure,
                program,
                right_program,
                guess,
                gmres,
                policy,
                cancel,
                selection,
            );
        }
        if right_program.is_some() {
            return Err(Error::Input {
                selection: Some(selection),
                code: TI::UnexpectedRightProgram,
            });
        }
        self.open_timed_elapsed_pull(
            permit, cursor, structure, program, guess, gmres, policy, cancel, selection,
        )
    }

    #[inline(never)]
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
        let trajectory = &mut cursor.inner.trajectory;
        let guess = guess.unwrap_or_else(|| trajectory.current.values());
        let target = f64::from_bits(selection.target_time_bits);
        let driven = &mut permit.scheduled.trajectory.driven;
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
            1 => self.accept_driven_open_be_inner(
                driven,
                structure,
                guess,
                program,
                &trajectory.current,
                target,
                gmres,
                policy,
                cancel,
            ),
            2 => {
                let Some(older) = trajectory.older.as_ref() else {
                    return Err(invariant().into());
                };
                self.accept_driven_open_bdf2_inner(
                    driven,
                    structure,
                    guess,
                    program,
                    &trajectory.current,
                    older,
                    target,
                    gmres,
                    policy,
                    cancel,
                )
            }
            _ => return Err(invariant().into()),
        };
        let (next, acceptance) = accepting.map_err(|error| Error::Advance { selection, error })?;
        // Publication committed. Exactly the shared old rolling move.
        let retired = commit_driven_elapsed(trajectory, next);
        Ok(Pull::Advanced {
            selection,
            acceptance,
            retired,
        })
    }

    #[inline(never)]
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
        let trajectory = &mut cursor.inner.trajectory;
        let guess = guess.unwrap_or_else(|| trajectory.current.values());
        let (next, acceptance) = self
            .accept_driven_open_event_inner(
                &mut permit.scheduled.trajectory.driven,
                structure,
                guess,
                program,
                right_program,
                &trajectory.current,
                gmres,
                policy,
                cancel,
            )
            .map_err(|error| Error::Event { selection, error })?;
        // Actual same-time publication has committed. Retire both old tokens;
        // the next valid authored elapsed method is BE.
        let (previous, retired) = commit_timed_event(trajectory, next);
        Ok(Pull::Event {
            selection,
            acceptance,
            previous,
            retired,
        })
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
