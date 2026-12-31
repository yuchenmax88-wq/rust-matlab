//! A caller-declared, bounded two-commit transition. The real Event and
//! fresh Begin remain separate transactions, with truthful partial success.
#![allow(clippy::result_large_err)]
use super::*;

#[derive(Debug)]
pub struct NativeMnaAdaptiveBeGuardTransitionPermitV1 {
    endpoint_event: EndpointEventPermit,
}
type TransitionPermit = NativeMnaAdaptiveBeGuardTransitionPermitV1;
impl TransitionPermit {
    pub(super) fn endpoint_event_ref(&self) -> &EndpointEventPermit {
        &self.endpoint_event
    }
    pub(super) fn from_endpoint_event(endpoint_event: EndpointEventPermit) -> Self {
        Self { endpoint_event }
    }
    pub fn endpoint_event_mut(&mut self) -> &mut EndpointEventPermit {
        &mut self.endpoint_event
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaAdaptiveBeGuardTransitionPlanV1 {
    pub event_gmres: GmresPolicyV1,
    pub event_nonlinear: NativeMnaNonlinearPolicyV1,
    pub restart_policy: NativeMnaAdaptiveBeControllerPolicyV1,
    pub restart_guard: NativeMnaAdaptiveBeGuardV1,
    pub restart_localization_policy: NativeMnaAdaptiveBeGuardLocalizerPolicyV1,
}
type Plan = NativeMnaAdaptiveBeGuardTransitionPlanV1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaAdaptiveBeGuardTransitionReceiptV1 {
    pub event: EndpointEventReceipt,
    pub restart: LocalBeginReceipt,
    pub plan: Plan,
}
type TransitionReceipt = NativeMnaAdaptiveBeGuardTransitionReceiptV1;

/// A real completed Event, not an uncommitted endpoint or guessed Initial.
/// The right program identity and saved policy cannot be changed on retry.
#[derive(Debug)]
pub struct NativeMnaAdaptiveBeGuardTransitionPendingRestartV1<'j> {
    event: Token<'j>,
    receipt: EndpointEventReceipt,
    plan: Plan,
}
type PendingRestart<'j> = NativeMnaAdaptiveBeGuardTransitionPendingRestartV1<'j>;
impl<'j> PendingRestart<'j> {
    pub(super) fn event_token(&self) -> &Token<'j> {
        &self.event
    }
    pub fn event_descriptor(&self) -> NativeMnaDrivenAcceptedStateDescriptorV1 {
        self.event.descriptor()
    }
    pub fn event_values(&self) -> &PinnedF64V1<'j> {
        self.event.values()
    }
    pub fn event_as_slice(&self) -> &[f64] {
        self.event.as_slice()
    }
    pub fn event_receipt(&self) -> &EndpointEventReceipt {
        &self.receipt
    }
    pub fn plan(&self) -> Plan {
        self.plan
    }
    pub fn right_program(&self) -> NativeMnaDriveProgramDescriptorV1 {
        self.event.program
    }
    /// Explicitly leave orchestration while preserving the actual
    /// accepted Event and all evidence, including the original plan.
    pub fn into_event(self) -> (Token<'j>, EndpointEventReceipt, Plan) {
        (self.event, self.receipt, self.plan)
    }
}

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaAdaptiveBeGuardTransitionFailureV1<'j> {
    EventFailed {
        cursor: EndpointCursor<'j>,
        error: EndpointEventError,
    },
    RestartFailed {
        pending: PendingRestart<'j>,
        error: LocalError,
    },
}
type TransitionFailure<'j> = NativeMnaAdaptiveBeGuardTransitionFailureV1<'j>;
type TransitionResult<'j> = Result<(EndpointCursor<'j>, TransitionReceipt), TransitionFailure<'j>>;
type RestartResult<'j> =
    Result<(EndpointCursor<'j>, TransitionReceipt), (PendingRestart<'j>, LocalError)>;

// One actual phase result slot. An Event error owns its original cursor;
// success owns the actual Event alone, plus its receipt and plan. These
// variants are exclusive. The heavy Event frame returns before Begin.
#[allow(clippy::large_enum_variant)]
enum FirstPhase<'j> {
    Committed(PendingRestart<'j>),
    Failed {
        cursor: EndpointCursor<'j>,
        error: EndpointEventError,
    },
}

impl JobBudgetV1 {
    /// Declare one Event and one fresh segment. No automatic retry or
    /// advance. Both genuine commits use the same nested driven permit.
    #[allow(clippy::too_many_arguments)]
    pub fn transition_native_mna_adaptive_be_guard_endpoint_event_v1<'j>(
        &'j self,
        permit: &mut TransitionPermit,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        old_program: &NativeMnaDriveProgramV1<'_, 'j>,
        right_program: &NativeMnaDriveProgramV1<'_, 'j>,
        cursor: EndpointCursor<'j>,
        plan: Plan,
        cancel: &AtomicBool,
    ) -> TransitionResult<'j> {
        let mut first = None;
        self.transition_commit_event(
            permit,
            structure,
            guess,
            old_program,
            right_program,
            cursor,
            plan,
            cancel,
            &mut first,
        );
        self.transition_finish_first(permit, structure, right_program, cancel, &mut first)
    }

    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn transition_commit_event<'j>(
        &'j self,
        permit: &mut TransitionPermit,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        old_program: &NativeMnaDriveProgramV1<'_, 'j>,
        right_program: &NativeMnaDriveProgramV1<'_, 'j>,
        cursor: EndpointCursor<'j>,
        plan: Plan,
        cancel: &AtomicBool,
        first: &mut Option<FirstPhase<'j>>,
    ) {
        // Exactly the original consuming handoff. A failure still owns
        // the true cursor; success has already consumed it and published
        // a genuine Event. No speculative restart-policy validation.
        match self.accept_native_mna_adaptive_be_guard_endpoint_event_v1(
            &mut permit.endpoint_event,
            structure,
            guess,
            old_program,
            right_program,
            cursor,
            plan.event_gmres,
            plan.event_nonlinear,
            cancel,
        ) {
            Ok((event, receipt)) => {
                *first = Some(FirstPhase::Committed(PendingRestart {
                    event,
                    receipt,
                    plan,
                }));
            }
            Err((cursor, error)) => {
                *first = Some(FirstPhase::Failed { cursor, error });
            }
        }
    }

    #[inline(never)]
    fn transition_finish_first<'j>(
        &'j self,
        permit: &mut TransitionPermit,
        structure: &NativeMnaStructureV1<'j>,
        right_program: &NativeMnaDriveProgramV1<'_, 'j>,
        cancel: &AtomicBool,
        first: &mut Option<FirstPhase<'j>>,
    ) -> TransitionResult<'j> {
        // Exactly one owning phase result was emitted. No context or
        // numerical lower transaction from Event remains in this frame.
        match first
            .take()
            .expect("declared transition emitted actual phase")
        {
            FirstPhase::Failed { cursor, error } => {
                Err(TransitionFailure::EventFailed { cursor, error })
            }
            FirstPhase::Committed(pending) => {
                // Actual physical Event already committed: a cancellation
                // injected here is handled by the ordinary Begin Entry.
                #[cfg(test)]
                checkpoint(TestPoint::MnaAdaptiveBeGuardTransitionBeforeRestart {
                    event_lineage_id: pending.event.state.descriptor.lineage_id,
                    event_owner_id: pending.event.values().owner_id(),
                    event_time_bits: pending.event.state.descriptor.time_bits,
                    event_publication: pending.receipt.event.acceptance.acceptance.publication,
                });
                self.retry_native_mna_adaptive_be_guard_transition_restart_v1(
                    permit,
                    structure,
                    right_program,
                    pending,
                    cancel,
                )
                .map_err(|(pending, error)| TransitionFailure::RestartFailed { pending, error })
            }
        }
    }

    /// Retry only the genuine fresh Begin, with the original completed
    /// Event and saved immutable caller policy. Never re-publish Event.
    #[inline(never)]
    pub fn retry_native_mna_adaptive_be_guard_transition_restart_v1<'j>(
        &'j self,
        permit: &mut TransitionPermit,
        structure: &NativeMnaStructureV1<'j>,
        right_program: &NativeMnaDriveProgramV1<'_, 'j>,
        pending: PendingRestart<'j>,
        cancel: &AtomicBool,
    ) -> RestartResult<'j> {
        let PendingRestart {
            event,
            receipt,
            plan,
        } = pending;
        // Existing Begin authenticates this actual Event against the
        // actual live program and permits only the genuine right identity.
        // It moves the token to new current on success, returns it on
        // every failure. Only its original 64+64+128 pools are used.
        match self.begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            permit.endpoint_event.endpoint_mut(),
            structure,
            right_program,
            event,
            plan.restart_policy,
            plan.restart_guard,
            plan.restart_localization_policy,
            cancel,
        ) {
            Ok((cursor, restart)) => Ok((
                cursor,
                TransitionReceipt {
                    event: receipt,
                    restart,
                    plan,
                },
            )),
            Err((event, error)) => Err((
                PendingRestart {
                    event,
                    receipt,
                    plan,
                },
                error,
            )),
        }
    }
}

// Explicit actual inline role accounting. FirstPhase is the one bounded
// inline outcome slot. The Event call has not completed while its slot is
// empty; Begin retains only the real completed Event receipt and plan.
// No two numerical engines or owning rolling/pending cursors coexist.
const TRANSITION_PERMIT_DELTA: usize =
    size_of::<TransitionPermit>() - size_of::<EndpointEventPermit>();
const TRANSITION_EVENT_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut TransitionPermit>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&PinnedF64V1>()
    + 2 * size_of::<&NativeMnaDriveProgramV1>()
    + size_of::<&AtomicBool>()
    + size_of::<Plan>();
const TRANSITION_FIRST_SLOT: usize =
    size_of::<Option<FirstPhase>>() + size_of::<&mut Option<FirstPhase>>();
const TRANSITION_EVENT_OUTER: usize = TRANSITION_EVENT_ARGS + TRANSITION_FIRST_SLOT;
const TRANSITION_BEGIN_REF: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut TransitionPermit>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&NativeMnaDriveProgramV1>()
    + size_of::<&AtomicBool>();
// Existing Begin owns the actual Event token. The retained evidence and
// policy remain outside it, not another state pin or active Event solver.
const TRANSITION_BEGIN_RETAINED: usize = size_of::<EndpointEventReceipt>() + size_of::<Plan>();
const TRANSITION_BEGIN_OUTER: usize =
    TRANSITION_BEGIN_REF + TRANSITION_BEGIN_RETAINED + TRANSITION_FIRST_SLOT;
const TRANSITION_FINAL: usize = max_role(size_of::<TransitionResult>(), size_of::<RestartResult>());
pub const NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_METADATA_ROLES_V1: [usize; 6] = [
    NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_EVENT_METADATA_SHELL_BYTES_V1 as usize
        + TRANSITION_PERMIT_DELTA,
    max_roles(NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_EVENT_METADATA_ROLES_V1)
        + TRANSITION_EVENT_OUTER,
    // Transition from the returned actual handoff result into the single
    // phase slot, with one actual cursor or one authentic Event.
    TRANSITION_EVENT_OUTER + size_of::<EndpointEventResult>(),
    max_roles(NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_LOCALIZER_METADATA_ROLES_V1)
        + TRANSITION_BEGIN_OUTER,
    // Existing Begin returned its actual token/cursor plus a single typed
    // result; at this boundary no lower arithmetic is simultaneously live.
    TRANSITION_BEGIN_OUTER + size_of::<EndpointStartResult>(),
    max_role(TRANSITION_EVENT_OUTER, TRANSITION_BEGIN_OUTER)
        + TRANSITION_FINAL
        + size_of::<ContextInner>()
        + NORMAL_PIN_CLEANUP,
];
pub const NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_METADATA_SHELL_BYTES_V1: u64 = {
    let max = max_role(
        NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_EVENT_METADATA_SHELL_BYTES_V1 as usize,
        max_roles(NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_METADATA_ROLES_V1),
    );
    assert!(max as u128 <= u64::MAX as u128);
    max as u64
};

pub fn quote_native_mna_adaptive_be_guard_transition_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> R<ResourceContextQuoteV1> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_adaptive_be_guard_transition_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> R<(ResourceContextV1, TransitionPermit)> {
    let (context, guarded) = create_guarded_context_with_shell_v1(
        request,
        slots,
        cancel,
        NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_METADATA_SHELL_BYTES_V1,
    )?;
    Ok((
        context,
        TransitionPermit {
            endpoint_event: EndpointEventPermit {
                endpoint: EndpointPermit {
                    localizer: LocalPermit { guarded },
                },
            },
        },
    ))
}
