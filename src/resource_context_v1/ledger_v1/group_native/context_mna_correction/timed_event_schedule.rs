//! Explicit authored same-time Event schedule, on the existing genuine
//! fixed schedule / rolling trajectory / driven nonlinear authority.
//! No guard, root inference, topology replacement, or second numerical path.
use super::*;

mod roster;
pub use roster::*;
mod open_timed;
pub use open_timed::*;

#[derive(Debug)]
pub struct NativeMnaDrivenTimedEventPermitV1 {
    scheduled: NativeMnaDrivenScheduledPermitV1,
}
#[derive(Debug)]
pub struct NativeMnaDrivenTimedEventTrajectoryV1<'p, 'a, 'j> {
    inner: NativeMnaDrivenScheduledTrajectoryV1<'p, 'a, 'j>,
}
impl<'j> NativeMnaDrivenTimedEventTrajectoryV1<'_, '_, 'j> {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDrivenTimedEventInputCodeV1 {
    MissingRightProgram,
    UnexpectedRightProgram,
}
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenTimedEventPullV1<'j> {
    Advanced {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        advance: NativeMnaDrivenTrajectoryAdvanceV1<'j>,
    },
    Event {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        acceptance: NativeMnaDrivenEventAcceptanceReceiptV1,
        previous: NativeMnaDrivenRetiredStateV1<'j>,
        retired: Option<NativeMnaDrivenRetiredStateV1<'j>>,
    },
    Finished {
        last_step_index: u64,
    },
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenTimedEventErrorV1 {
    Schedule {
        error: NativeMnaDrivenScheduleErrorV1,
    },
    Program {
        error: NativeMnaDriveErrorV1,
    },
    Initial {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        error: NativeMnaDrivenAcceptanceErrorV1,
    },
    Input {
        selection: Option<NativeMnaDrivenScheduleSelectionReceiptV1>,
        code: NativeMnaDrivenTimedEventInputCodeV1,
    },
    Advance {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        error: NativeMnaDrivenTrajectoryErrorV1,
    },
    Event {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        error: NativeMnaDrivenEventAcceptanceErrorV1,
    },
}
use NativeMnaDrivenTimedEventErrorV1 as TE;
use NativeMnaDrivenTimedEventInputCodeV1 as TI;
use NativeMnaDrivenTimedEventPullV1 as TP;
type T<Ty> = Result<Ty, TE>;

impl From<NativeMnaDrivenScheduleErrorV1> for TE {
    fn from(error: NativeMnaDrivenScheduleErrorV1) -> Self {
        Self::Schedule { error }
    }
}

// Only these errors can occur before a timed selector. The shared
// authentication profile maps them to the actual strict/open envelope.
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
enum TimedNextError {
    Schedule(NativeMnaDrivenScheduleErrorV1),
    Program(NativeMnaDriveErrorV1),
}
type TimedNext = Option<(u64, (u64, u64))>;

impl From<NativeMnaDrivenScheduleErrorV1> for TimedNextError {
    fn from(error: NativeMnaDrivenScheduleErrorV1) -> Self {
        Self::Schedule(error)
    }
}
impl From<TimedNextError> for TE {
    fn from(error: TimedNextError) -> Self {
        match error {
            TimedNextError::Schedule(error) => Self::Schedule { error },
            TimedNextError::Program(error) => Self::Program { error },
        }
    }
}

pub(super) fn validate_timed_pair(
    progress: ScheduleProgress,
    preceding: Option<(u64, u64)>,
    stage: SS,
    work: WorkPrepayReceiptV1,
) -> SR<()> {
    let inv = || progress.fail(stage, SC::Invariant, Some(work));
    let bad = |operand, code| progress.fail(stage, SC::Input { operand, code }, Some(work));
    let bits = progress.target_time_bits.ok_or_else(inv)?;
    let target = f64::from_bits(bits);
    if !target.is_finite() {
        return Err(bad(SO::Times, SCode::NonFinite));
    }
    let tag = progress.method_tag.ok_or_else(inv)?;
    let index = progress.ordinal.ok_or_else(inv)?;
    if !matches!(tag, 0..=3) {
        return Err(bad(SO::Methods, SCode::InvalidMethodTag));
    }
    if index == 0 {
        if preceding.is_some() {
            return Err(inv());
        }
        if tag != 0 {
            return Err(bad(SO::Methods, SCode::InvalidMethodPhase));
        }
        return Ok(());
    }
    let (old_bits, old_tag) = preceding.ok_or_else(inv)?;
    if (index == 1 && tag != 1) || tag == 0 || (matches!(tag, 2 | 3) && !matches!(old_tag, 1 | 2)) {
        return Err(bad(SO::Methods, SCode::InvalidMethodPhase));
    }
    if tag == 3 {
        if bits != old_bits {
            return Err(bad(SO::Times, SCode::EventTimeMismatch));
        }
    } else if target <= f64::from_bits(old_bits) {
        return Err(bad(SO::Times, SCode::NotIncreasing));
    }
    Ok(())
}

fn method_tag(method: NativeMnaEvaluationMethodV1) -> Option<u64> {
    use NativeMnaEvaluationMethodV1 as M;
    match method {
        M::Initial => Some(0),
        M::BackwardEuler => Some(1),
        M::Bdf2 => Some(2),
        M::Event => Some(3),
        _ => None,
    }
}
fn invariant() -> NativeMnaDrivenScheduleErrorV1 {
    ScheduleProgress::default().fail(SS::Bind, SC::Invariant, None)
}
fn wrong_program() -> TimedNextError {
    TimedNextError::Program(NativeMnaDriveErrorV1 {
        stage: NativeMnaDriveStageV1::Bind,
        cause: NativeMnaDriveCauseV1::Input {
            operand: NativeMnaDriveOperandV1::Program,
            code: NativeMnaDriveCodeV1::WrongSource,
            index: None,
            raw_word: None,
        },
        completed: NativeMnaDriveCompletedV1::default(),
        active_work: None,
    })
}

impl JobBudgetV1 {
    pub fn bind_native_mna_driven_schedule_v2<'a, 'j>(
        &'j self,
        permit: &NativeMnaDrivenTimedEventPermitV1,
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
    pub fn start_native_mna_driven_timed_event_trajectory_v1<'p, 'a, 'j>(
        &'j self,
        permit: &mut NativeMnaDrivenTimedEventPermitV1,
        schedule: &'p NativeMnaDrivenScheduleV1<'a, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> T<(
        NativeMnaDrivenTimedEventTrajectoryV1<'p, 'a, 'j>,
        NativeMnaDrivenScheduledInitialReceiptV1,
    )> {
        let mut guard = self.schedule_entry(&permit.scheduled, cancel)?;
        self.authenticate_schedule_profile::<true>(schedule, &mut guard)?;
        drop(guard);
        let selection = self.schedule_select_profile::<true>(schedule, 0, None, cancel)?;
        let (trajectory, acceptance) = self
            .start_native_mna_driven_trajectory_v1(
                &mut permit.scheduled.trajectory,
                structure,
                guess,
                program,
                f64::from_bits(selection.target_time_bits),
                gmres,
                policy,
                cancel,
            )
            .map_err(|error| TE::Initial { selection, error })?;
        Ok((
            NativeMnaDrivenTimedEventTrajectoryV1 {
                inner: NativeMnaDrivenScheduledTrajectoryV1 {
                    schedule,
                    trajectory,
                },
            },
            NativeMnaDrivenScheduledInitialReceiptV1 {
                selection,
                acceptance,
            },
        ))
    }

    // Authenticate the actual owned state pin and its immutable descriptor.
    // No numerical value is read, no extra lineage or token is manufactured.
    fn timed_auth_token(
        &self,
        permit: &NativeMnaDrivenScheduledPermitV1,
        token: &NativeMnaDrivenAcceptedStateV1<'_>,
        sr: &NativeMnaStructureReceiptV1,
        guard: &mut LedgerState,
    ) -> SR<()> {
        let state = &token.state;
        self.schedule_origin(state.origin_job, SO::Current)?;
        let d = &state.descriptor;
        let x = &state.x;
        if !std::ptr::eq(x.job, state.origin_job)
            || d.source != sr.source
            || d.structure_owner_ids != sr.owner_ids
            || d.branch_kind_owner_id != sr.branch_kind_owner_id
            || d.lineage_id == 0
            || d.lineage_id >= permit.trajectory.driven.transient.next_lineage
            || !f64::from_bits(d.time_bits).is_finite()
            || d.x_owner_id != x.owner_id()
            || d.capacity_bytes != x.capacity_bytes()
            || method_tag(d.method).is_none()
        {
            return Err(invariant());
        }
        let values = self
            .bind_source(guard, x.job, x.key, &x.owner.inner)
            .map_err(|e| {
                ScheduleProgress::default().fail(
                    SS::Bind,
                    schedule_binding_error(SO::Current, e),
                    None,
                )
            })?;
        if values.len() as u128 != u128::from(d.source.unknowns) {
            return Err(invariant());
        }
        Ok(())
    }

    fn timed_next(
        &self,
        permit: &NativeMnaDrivenTimedEventPermitV1,
        cursor: &NativeMnaDrivenTimedEventTrajectoryV1<'_, '_, '_>,
        structure: &NativeMnaStructureV1<'_>,
        program: &NativeMnaDriveProgramV1<'_, '_>,
        cancel: &AtomicBool,
    ) -> T<Option<(u64, (u64, u64))>> {
        self.timed_next_profile::<false>(
            &permit.scheduled,
            &cursor.inner,
            structure,
            program,
            cancel,
        )
        .map_err(TE::from)
    }

    fn timed_next_profile<const OPEN: bool>(
        &self,
        permit: &NativeMnaDrivenScheduledPermitV1,
        cursor: &NativeMnaDrivenScheduledTrajectoryV1<'_, '_, '_>,
        structure: &NativeMnaStructureV1<'_>,
        program: &NativeMnaDriveProgramV1<'_, '_>,
        cancel: &AtomicBool,
    ) -> Result<TimedNext, TimedNextError> {
        let mut guard = self.schedule_entry(permit, cancel)?;
        self.authenticate_schedule_profile::<true>(cursor.schedule, &mut guard)?;
        self.authenticate_mna_structure_pins(structure, &mut guard)
            .map_err(|(_, error)| {
                ScheduleProgress::default().fail(
                    SS::Bind,
                    schedule_binding_error(SO::Current, error),
                    None,
                )
            })?;
        let trajectory = &cursor.trajectory;
        let current = &trajectory.current;
        let d = &current.state.descriptor;
        let sr = structure.receipt_ref();
        self.timed_auth_token(permit, current, sr, &mut guard)?;
        let tag = method_tag(d.method).ok_or_else(invariant)?;
        if d.step_index >= cursor.schedule.descriptor.count {
            return Err(invariant().into());
        }
        let phase_ok = match trajectory.older.as_ref() {
            None => match tag {
                0 => d.step_index == 0 && d.h_bits.is_none() && d.predecessor_lineage_id.is_none(),
                3 => {
                    d.step_index >= 2
                        && d.h_bits.is_none()
                        && d.predecessor_lineage_id
                            .is_some_and(|id| id != 0 && id < d.lineage_id)
                }
                _ => false,
            },
            Some(older) => {
                self.timed_auth_token(permit, older, sr, &mut guard)?;
                let old = &older.state.descriptor;
                let old_tag = method_tag(old.method).ok_or_else(invariant)?;
                let method_ok = match tag {
                    1 => d.step_index >= 1,
                    2 => d.step_index >= 2 && matches!(old_tag, 1 | 2),
                    _ => false,
                };
                method_ok
                    && older.program == current.program
                    && d.h_bits.is_some_and(|bits| {
                        let h = f64::from_bits(bits);
                        h.is_finite() && h > 0.
                    })
                    && old.step_index.checked_add(1) == Some(d.step_index)
                    && d.predecessor_lineage_id == Some(old.lineage_id)
                    && old.lineage_id < d.lineage_id
                    && f64::from_bits(old.time_bits) < f64::from_bits(d.time_bits)
            }
        };
        if !phase_ok {
            return Err(invariant().into());
        }
        if OPEN {
            self.authenticate_driven_program_open(structure, program, &mut guard)
        } else {
            self.authenticate_driven_program(structure, program, &mut guard)
        }
        .map_err(TimedNextError::Program)?;
        if &current.program != program.descriptor_ref() {
            return Err(wrong_program());
        }
        let next = d.step_index.checked_add(1).ok_or_else(invariant)?;
        if next == cursor.schedule.descriptor.count {
            if d.time_bits != cursor.schedule.descriptor.last_time_bits {
                return Err(invariant().into());
            }
            return Ok(None);
        }
        Ok(Some((next, (d.time_bits, tag))))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn pull_native_mna_driven_timed_event_trajectory_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenTimedEventPermitV1,
        cursor: &mut NativeMnaDrivenTimedEventTrajectoryV1<'_, '_, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        right_program: Option<&NativeMnaDriveProgramV1<'_, 'j>>,
        guess: Option<&PinnedF64V1<'j>>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> T<TP<'j>> {
        let Some((ordinal, preceding)) =
            self.timed_next(permit, cursor, structure, program, cancel)?
        else {
            if right_program.is_some() {
                return Err(TE::Input {
                    selection: None,
                    code: TI::UnexpectedRightProgram,
                });
            }
            return Ok(TP::Finished {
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
                return Err(TE::Input {
                    selection: Some(selection),
                    code: TI::MissingRightProgram,
                });
            };
            return self.timed_event_pull(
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
            return Err(TE::Input {
                selection: Some(selection),
                code: TI::UnexpectedRightProgram,
            });
        }
        self.timed_elapsed_pull(
            permit, cursor, structure, program, guess, gmres, policy, cancel, selection,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn timed_elapsed_pull<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenTimedEventPermitV1,
        cursor: &mut NativeMnaDrivenTimedEventTrajectoryV1<'_, '_, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
    ) -> T<TP<'j>> {
        let method = match selection.method_tag {
            1 => NativeMnaDrivenTrajectoryMethodV1::BackwardEuler,
            2 => NativeMnaDrivenTrajectoryMethodV1::Bdf2,
            _ => {
                return Err(ScheduleProgress {
                    ordinal: Some(selection.ordinal),
                    target_time_bits: Some(selection.target_time_bits),
                    method_tag: Some(selection.method_tag),
                    metadata_work: None,
                }
                .fail(SS::Select, SC::Invariant, Some(selection.work))
                .into());
            }
        };
        let advance = self
            .advance_native_mna_driven_trajectory_v1(
                &mut permit.scheduled.trajectory,
                &mut cursor.inner.trajectory,
                structure,
                program,
                guess,
                method,
                f64::from_bits(selection.target_time_bits),
                gmres,
                policy,
                cancel,
            )
            .map_err(|error| TE::Advance { selection, error })?;
        Ok(TP::Advanced { selection, advance })
    }

    #[allow(clippy::too_many_arguments)]
    fn timed_event_pull<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenTimedEventPermitV1,
        cursor: &mut NativeMnaDrivenTimedEventTrajectoryV1<'_, '_, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        right_program: &NativeMnaDriveProgramV1<'_, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
    ) -> T<TP<'j>> {
        let trajectory = &mut cursor.inner.trajectory;
        let guess = guess.unwrap_or_else(|| trajectory.current.values());
        let (next, acceptance) = self
            .accept_driven_event_inner(
                &mut permit.scheduled.trajectory.driven,
                structure,
                guess,
                program,
                right_program,
                &trajectory.current,
                gmres,
                policy,
                cancel,
                |_, _| Ok(()),
            )
            .map_err(|error| TE::Event { selection, error })?;
        // Actual Event publication has committed. Only infallible moves
        // follow: no attempted next BE, cancellation or second payment.
        let (previous, retired) = commit_timed_event(trajectory, next);
        Ok(TP::Event {
            selection,
            acceptance,
            previous,
            retired,
        })
    }
}

// The lower Event has irrevocably published; no possible failure follows.
#[inline]
fn commit_timed_event<'j>(
    trajectory: &mut NativeMnaDrivenTrajectoryV1<'j>,
    next: NativeMnaDrivenAcceptedStateV1<'j>,
) -> (
    NativeMnaDrivenRetiredStateV1<'j>,
    Option<NativeMnaDrivenRetiredStateV1<'j>>,
) {
    let previous = NativeMnaDrivenRetiredStateV1 {
        state: std::mem::replace(&mut trajectory.current, next),
    };
    let retired = trajectory
        .older
        .take()
        .map(|state| NativeMnaDrivenRetiredStateV1 { state });
    (previous, retired)
}

pub fn quote_native_mna_driven_timed_event_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_DRIVEN_TIMED_EVENT_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_driven_timed_event_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaDrivenTimedEventPermitV1), E> {
    let (context, scheduled) = create_scheduled_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVEN_TIMED_EVENT_METADATA_SHELL_BYTES_V1,
    )?;
    Ok((context, NativeMnaDrivenTimedEventPermitV1 { scheduled }))
}

// Actual sequential phases; no simultaneous selector and auth lock.
// Existing scheduled roles price the one ContextInner, real plan/pin
// metadata, old rolling authority and ordinary numerical result.
const TIMED_RIGHT_REF: usize = size_of::<Option<&NativeMnaDriveProgramV1>>();
const TIMED_PRECEDING: usize = size_of::<Option<(u64, u64)>>();
const TIMED_AUTH: usize = SCHEDULED_CALLER
    + TIMED_RIGHT_REF
    + SCHEDULED_PIN_BIND
    + max_roles([
        SCHEDULED_CURRENT_AUTH
            + size_of::<&NativeMnaDrivenAcceptedStateV1>()
            + size_of::<&NativeMnaStructureReceiptV1>()
            + size_of::<SourceBindingError>()
            + size_of::<NativeMnaDrivenScheduleErrorV1>(),
        DRIVEN_AUTH + size_of::<NativeMnaDriveErrorV1>(),
        DRIVEN_AUTH
            + size_of::<(NativeMnaCorrectionOperandV1, SourceBindingError)>()
            + size_of::<NativeMnaDrivenScheduleErrorV1>(),
    ])
    + size_of::<Option<(u64, (u64, u64))>>();
const TIMED_SELECTOR: usize = SCHEDULED_SELECTOR + TIMED_RIGHT_REF + TIMED_PRECEDING;
// Direct Event lower charges its existing borrowed previous, old/right
// program and actual numeric draft. This wrapper still owns one real
// rolling cursor (both old tokens), authored plan and selection.
const TIMED_EVENT_RETAINED: usize = size_of::<NativeMnaDrivenTimedEventTrajectoryV1>()
    + SCHEDULED_PLAN_RETAINED
    + size_of::<&mut NativeMnaDrivenTimedEventTrajectoryV1>()
    + size_of::<&mut NativeMnaDrivenTimedEventPermitV1>()
    + size_of::<NativeMnaDrivenScheduleSelectionReceiptV1>()
    + TIMED_RIGHT_REF
    + size_of::<Option<&PinnedF64V1>>();
const TIMED_RESULT: usize = SCHEDULED_CALLER
    + TIMED_RIGHT_REF
    + size_of::<ContextInner>()
    + max_roles([
        size_of::<NativeMnaDrivenTimedEventPullV1>(),
        size_of::<NativeMnaDrivenScheduledInitialReceiptV1>(),
        size_of::<NativeMnaDrivenTimedEventErrorV1>(),
    ]);
pub const NATIVE_MNA_DRIVEN_TIMED_EVENT_METADATA_ROLES_V1: [usize; 9] = [
    NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[0],
    SCHEDULED_PLAN_SCAN + TIMED_PRECEDING,
    TIMED_AUTH,
    TIMED_SELECTOR,
    NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[4],
    NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[5] + TIMED_RIGHT_REF,
    NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[6] + TIMED_RIGHT_REF,
    max_roles(NATIVE_MNA_DRIVEN_EVENT_METADATA_ROLES_V1) + TIMED_EVENT_RETAINED,
    max_role(
        TIMED_RESULT,
        size_of::<ResourceContextV1>()
            + size_of::<NativeMnaDrivenTimedEventPermitV1>()
            + size_of::<ResourceContextQuoteV1>(),
    ),
];
pub const NATIVE_MNA_DRIVEN_TIMED_EVENT_METADATA_SHELL_BYTES_V1: u64 = {
    let bytes = max_role(
        NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_SHELL_BYTES_V1 as usize,
        max_roles(NATIVE_MNA_DRIVEN_TIMED_EVENT_METADATA_ROLES_V1),
    );
    assert!(bytes as u128 <= u64::MAX as u128);
    bytes as u64
};
const _: () = {
    assert!(
        size_of::<NativeMnaDrivenTimedEventPermitV1>()
            == size_of::<NativeMnaDrivenScheduledPermitV1>()
    );
    assert!(
        size_of::<NativeMnaDrivenTimedEventTrajectoryV1>()
            == size_of::<NativeMnaDrivenScheduledTrajectoryV1>()
    );
};
