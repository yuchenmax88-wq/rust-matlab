//! General authored Text6 file on the shared scopes and actual general automatic roster.
#![allow(clippy::result_large_err)]
use super::*;
type RosterPermit = NativeMnaDrivenGeneralTimedEventRosterPermitV1;
type Roster<'a, 'j> = NativeMnaDrivenGeneralTimedEventRosterV1<'a, 'j>;
type Runner<'r, 'a, 'j> = NativeMnaDrivenGeneralTimedEventRosterCursorV1<'r, 'a, 'j>;
type RosterError = NativeMnaDrivenGeneralTimedEventRosterErrorV1;
type Pull<'j> = NativeMnaDrivenGeneralTimedEventRosterPullV1<'j>;
type InitialReceipt = NativeMnaDrivenGeneralTimedEventInitialReceiptV1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsTextGeneralTimedPlanOptionsV1 {
    pub file: Options,
    pub linear: NativeMnaGeneralLinearPolicyV1,
}
type GeneralOptions = NativePhysicsTextGeneralTimedPlanOptionsV1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePhysicsTextGeneralTimedPlanReceiptV1 {
    pub evidence: Evidence,
    pub initial: InitialReceipt,
    pub summary: Summary,
    pub job: ResourceJobSnapshotV1,
}
type Receipt = NativePhysicsTextGeneralTimedPlanReceiptV1;
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum NativePhysicsTextGeneralTimedPlanCauseV1 {
    Ingress {
        cause: NativePhysicsCauseV1,
    },
    RosterBind {
        error: NativeMnaDrivenTimedEventRosterBindErrorV1,
    },
    Start {
        error: RosterError,
    },
    Consumer {
        stop_requested: bool,
        last_step_error: Option<RosterError>,
    },
}
type PlanCause = NativePhysicsTextGeneralTimedPlanCauseV1;
#[derive(Debug)]
pub struct NativePhysicsTextGeneralTimedPlanRunErrorV1 {
    pub stage: Stage,
    pub cause: PlanCause,
    pub program_index: Option<u64>,
    pub transition_index: Option<u64>,
    pub evidence: Option<Evidence>,
    pub initial: Option<InitialReceipt>,
    pub summary: Option<Summary>,
    pub job: Option<ResourceJobSnapshotV1>,
}
type RunError = NativePhysicsTextGeneralTimedPlanRunErrorV1;
pub trait NativePhysicsTextGeneralTimedPlanConsumerV1 {
    fn consume(
        &mut self,
        session: &mut NativePhysicsTextGeneralTimedPlanSessionV1<'_, '_, '_, '_, '_>,
    ) -> Result<(), NativePhysicsTextTimedPlanConsumerStopV1>;
}
pub(super) trait ScopedConsumer {
    fn consume_scoped(
        &mut self,
        session: &mut Session<'_, '_, '_, '_, '_>,
        fail: &Failure,
    ) -> Result<(), NativePhysicsTextTimedPlanConsumerStopV1>;
}
impl ScopedConsumer for dyn NativePhysicsTextGeneralTimedPlanConsumerV1 + '_ {
    fn consume_scoped(
        &mut self,
        session: &mut Session<'_, '_, '_, '_, '_>,
        _fail: &Failure,
    ) -> Result<(), NativePhysicsTextTimedPlanConsumerStopV1> {
        self.consume(session)
    }
}

pub struct NativePhysicsTextGeneralTimedPlanSessionV1<'s, 'r, 'a, 'j, 'c> {
    pub(super) job: &'j JobBudgetV1,
    permit: &'s mut RosterPermit,
    runner: Option<Runner<'r, 'a, 'j>>,
    programs: &'r [BoundProgram<'a, 'j>],
    evidence: &'s Evidence,
    linear: NativeMnaGeneralLinearPolicyV1,
    policy: NativeMnaNonlinearPolicyV1,
    pub(super) cancel: &'c AtomicBool,
    pub(super) last_step_error: Option<RosterError>,
    pub(super) terminal_confirmed: bool,
}
pub(super) type Session<'s, 'r, 'a, 'j, 'c> =
    NativePhysicsTextGeneralTimedPlanSessionV1<'s, 'r, 'a, 'j, 'c>;
impl<'r, 'a, 'j> Session<'_, 'r, 'a, 'j, '_> {
    pub fn evidence(&self) -> &Evidence {
        self.evidence
    }
    pub fn runner(&self) -> &Runner<'r, 'a, 'j> {
        self.runner.as_ref().expect("actual live timed runner")
    }
    pub fn program_bind_receipt(&self, index: u64) -> Option<&NativeMnaDriveBindReceiptV1> {
        self.programs
            .get(usize::try_from(index).ok()?)
            .map(|p| &p.receipt)
    }
    pub fn linear_policy(&self) -> NativeMnaGeneralLinearPolicyV1 {
        self.linear
    }
    pub fn job_snapshot(&self) -> R<ResourceJobSnapshotV1> {
        self.job.snapshot()
    }
    #[inline(never)]
    pub fn step(&mut self) -> Result<Pull<'j>, &RosterError> {
        self.last_step_error = None;
        match self.step_actual() {
            Ok(receipt) => Ok(receipt),
            Err(()) => Err(self.last_step_error.as_ref().expect("actual step error")),
        }
    }
    #[inline(never)]
    pub(super) fn step_actual(&mut self) -> Result<Pull<'j>, ()> {
        match self
            .job
            .pull_native_mna_driven_general_timed_event_roster_v1(
                self.permit,
                self.runner.as_mut().expect("actual timed runner"),
                None,
                self.linear,
                self.policy,
                self.cancel,
            ) {
            Ok(receipt) => {
                if matches!(
                    &receipt.outcome,
                    NativeMnaDrivenGeneralTimedEventPullV1::Finished { .. }
                ) {
                    self.terminal_confirmed = true;
                }
                Ok(receipt)
            }
            Err(error) => {
                self.last_step_error = Some(error);
                Err(())
            }
        }
    }
    pub fn terminal_confirmed(&self) -> bool {
        self.terminal_confirmed
    }
    pub fn summary(&self) -> Summary {
        let r = self.runner();
        let current = r.current_descriptor();
        let schedule_count = r.schedule_descriptor().count;
        let last_step_index = current.state.step_index;
        Summary {
            schedule_count,
            last_step_index,
            exhausted: last_step_index.checked_add(1) == Some(schedule_count),
            terminal_confirmed: self.terminal_confirmed,
            active_program: r.active_program(),
            current,
            older: r.older_descriptor(),
        }
    }
}

pub(super) struct Failure {
    linear: NativeMnaGeneralLinearPolicyV1,
    cause: Option<(Stage, PlanCause)>,
    program_index: Option<u64>,
    transition_index: Option<u64>,
    pub(super) evidence: Option<Evidence>,
    pub(super) initial: Option<InitialReceipt>,
    pub(super) summary: Option<Summary>,
    job: Option<ResourceJobSnapshotV1>,
}
impl Failure {
    pub(super) fn new(linear: NativeMnaGeneralLinearPolicyV1) -> Self {
        Self {
            linear,
            cause: None,
            program_index: None,
            transition_index: None,
            evidence: None,
            initial: None,
            summary: None,
            job: None,
        }
    }
    #[cold]
    #[inline(never)]
    fn record(&mut self, stage: Stage, cause: PlanCause, job: Option<&JobBudgetV1>) -> Stop {
        assert!(self.cause.is_none());
        self.cause = Some((stage, cause));
        self.job = job.and_then(|j| j.snapshot().ok());
        Stop
    }
    #[cold]
    #[inline(never)]
    fn simple(&mut self, stage: Stage, cause: SimpleCause, job: Option<&JobBudgetV1>) -> Stop {
        self.record(
            stage,
            PlanCause::Ingress {
                cause: cause.into(),
            },
            job,
        )
    }
    #[cold]
    #[inline(never)]
    fn text(&mut self, stage: Stage, cause: TextError, job: &JobBudgetV1) -> Stop {
        self.simple(stage, cause.into(), Some(job))
    }
    #[cold]
    #[inline(never)]
    fn ingress(&mut self, stage: Stage, cause: IngressFailure, job: &JobBudgetV1) -> Stop {
        self.simple(stage, cause.cause, Some(job))
    }
    #[cold]
    #[inline(never)]
    fn ledger(&mut self, stage: Stage, error: E, job: Option<&JobBudgetV1>) -> Stop {
        self.simple(stage, SimpleCause::Ledger { error }, job)
    }
    #[cold]
    #[inline(never)]
    fn finish(&mut self) -> RunError {
        let (stage, cause) = self.cause.take().expect("actual timed file failure");
        RunError {
            stage,
            cause,
            program_index: self.program_index,
            transition_index: self.transition_index,
            evidence: self.evidence,
            initial: self.initial,
            summary: self.summary,
            job: self.job,
        }
    }
}
impl IngressJournal for Failure {
    fn set_program_index(&mut self, index: Option<u64>) {
        self.program_index = index;
    }
    fn set_transition_index(&mut self, index: Option<u64>) {
        self.transition_index = index;
    }
    fn set_evidence(&mut self, evidence: Evidence) {
        self.evidence = Some(evidence);
    }
    fn record_ingress(
        &mut self,
        stage: Stage,
        cause: NativePhysicsCauseV1,
        job: Option<&JobBudgetV1>,
    ) -> Stop {
        self.record(stage, PlanCause::Ingress { cause }, job)
    }
    fn record_roster(
        &mut self,
        error: NativeMnaDrivenTimedEventRosterBindErrorV1,
        job: &JobBudgetV1,
    ) -> Stop {
        self.record(
            Stage::RosterBind,
            PlanCause::RosterBind { error },
            Some(job),
        )
    }
    fn simple(&mut self, stage: Stage, cause: SimpleCause, job: Option<&JobBudgetV1>) -> Stop {
        Failure::simple(self, stage, cause, job)
    }
    fn text(&mut self, stage: Stage, cause: TextError, job: &JobBudgetV1) -> Stop {
        Failure::text(self, stage, cause, job)
    }
    fn ingress(&mut self, stage: Stage, cause: IngressFailure, job: &JobBudgetV1) -> Stop {
        Failure::ingress(self, stage, cause, job)
    }
    fn ledger(&mut self, stage: Stage, error: E, job: Option<&JobBudgetV1>) -> Stop {
        Failure::ledger(self, stage, error, job)
    }
}

struct GeneralFile;
impl<C: ScopedConsumer + ?Sized> FileProfile<C> for GeneralFile {
    const OPEN: bool = true;
    const MARKER: &'static [u8] = b"NVMNATEXT6";
    type Permit = RosterPermit;
    type Failure = Failure;
    type Roster<'a, 'j>
        = Roster<'a, 'j>
    where
        'j: 'a;
    fn create(
        request: ResourceRequestV1,
        slots: LedgerSlotsV1,
        cancel: &AtomicBool,
        shell: u64,
    ) -> Result<(ResourceContextV1, Self::Permit), E> {
        group_native::create_native_mna_driven_general_timed_event_roster_context_with_shell_v1(
            request, slots, cancel, shell,
        )
    }
    fn bind_schedule<'a, 'j>(
        job: &'j JobBudgetV1,
        permit: &mut Self::Permit,
        times: &'a PinnedF64V1<'j>,
        methods: &'a PinnedU64V1<'j>,
        cancel: &AtomicBool,
    ) -> Result<
        (
            NativeMnaDrivenScheduleV1<'a, 'j>,
            NativeMnaDrivenScheduleBindReceiptV1,
        ),
        NativeMnaDrivenScheduleErrorV1,
    > {
        job.bind_native_mna_driven_general_timed_event_roster_schedule_v1(
            permit, times, methods, cancel,
        )
    }
    fn bind_roster<'a, 'j>(
        job: &'j JobBudgetV1,
        permit: &Self::Permit,
        schedule: &'a NativeMnaDrivenScheduleV1<'a, 'j>,
        structure: &'a NativeMnaStructureV1<'j>,
        initial: &'a Program<'a, 'j>,
        rows: &'a [Row<'a, 'j>],
        cancel: &AtomicBool,
    ) -> Result<
        (
            Self::Roster<'a, 'j>,
            NativeMnaDrivenTimedEventRosterBindReceiptV1,
        ),
        NativeMnaDrivenTimedEventRosterBindErrorV1,
    >
    where
        'j: 'a,
    {
        job.bind_native_mna_driven_general_timed_event_roster_v1(
            permit, schedule, structure, initial, rows, cancel,
        )
    }
    fn consume_bound<'r, 'a, 'j>(
        job: &'j JobBudgetV1,
        permit: &mut Self::Permit,
        roster: &'r Self::Roster<'a, 'j>,
        programs: &'r [BoundProgram<'a, 'j>],
        guess: &PinnedF64V1<'j>,
        evidence: &Evidence,
        consumer: &mut C,
        cancel: &AtomicBool,
        fail: &mut Self::Failure,
    ) -> Run<()>
    where
        'j: 'a,
        'a: 'r,
    {
        run_bound(
            job, permit, roster, programs, guess, evidence, consumer, cancel, fail,
        )
    }
}

pub fn quote_native_physics_text_general_timed_plan_context_v1(
    options: GeneralOptions,
) -> R<ResourceContextQuoteV1> {
    if !valid(options.file) {
        return Err(error(C::InvalidRequest));
    }
    quote_context_with_shell(
        ResourceRequestV1::ExplicitV1(options.file.limits),
        options.file.slots,
        NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_METADATA_SHELL_BYTES_V1,
    )
}
pub fn run_native_physics_text_general_timed_plan_v1(
    path: &Path,
    options: GeneralOptions,
    consumer: &mut dyn NativePhysicsTextGeneralTimedPlanConsumerV1,
    cancel: &AtomicBool,
) -> Result<Receipt, RunError> {
    let mut fail = Failure::new(options.linear);
    let completed = run_file::<NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_METADATA_SHELL_BYTES_V1>(
        path,
        options.file,
        consumer,
        cancel,
        &mut fail,
    )
    .is_ok();
    finish(&mut fail, completed)
}
#[inline(never)]
pub(super) fn finish(fail: &mut Failure, completed: bool) -> Result<Receipt, RunError> {
    if !completed {
        return Err(fail.finish());
    }
    Ok(Receipt {
        evidence: fail.evidence.expect("actual timed file binding"),
        initial: fail.initial.expect("actual Initial"),
        summary: fail.summary.expect("actual timed final phase"),
        job: fail.job.expect("actual live success snapshot"),
    })
}

#[inline]
pub(super) fn run_file<const SHELL: u64>(
    path: &Path,
    options: Options,
    consumer: &mut (impl ScopedConsumer + ?Sized),
    cancel: &AtomicBool,
    fail: &mut Failure,
) -> Run<()> {
    run_file_profile::<GeneralFile, _, SHELL>(path, options, consumer, cancel, fail)
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn run_bound<'r, 'a, 'j>(
    job: &'j JobBudgetV1,
    permit: &mut RosterPermit,
    roster: &'r Roster<'a, 'j>,
    programs: &'r [BoundProgram<'a, 'j>],
    guess: &PinnedF64V1<'j>,
    evidence: &Evidence,
    consumer: &mut (impl ScopedConsumer + ?Sized),
    cancel: &AtomicBool,
    fail: &mut Failure,
) -> Run<()> {
    let (_, mut policy) = policies(evidence.structure.source.unknowns);
    policy.direction_profile = NativeMnaDirectionProfileV1::Unprojected;
    let linear = fail.linear;
    let mut session = Session {
        job,
        permit,
        runner: None,
        programs,
        evidence,
        linear,
        policy,
        cancel,
        last_step_error: None,
        terminal_confirmed: false,
    };
    prepare_runner(
        job,
        session.permit,
        roster,
        guess,
        linear,
        policy,
        cancel,
        fail,
        &mut session.runner,
    )?;
    let stopped = invoke_consumer(&mut session, consumer, fail)?;
    finish_consumer(&mut session, stopped, fail)
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn prepare_runner<'r, 'a, 'j>(
    job: &'j JobBudgetV1,
    permit: &mut RosterPermit,
    roster: &'r Roster<'a, 'j>,
    guess: &PinnedF64V1<'j>,
    linear: NativeMnaGeneralLinearPolicyV1,
    policy: NativeMnaNonlinearPolicyV1,
    cancel: &AtomicBool,
    fail: &mut Failure,
    slot: &mut Option<Runner<'r, 'a, 'j>>,
) -> Run<()> {
    let (runner, initial) = job
        .start_native_mna_driven_general_timed_event_roster_v1(
            permit, roster, guess, linear, policy, cancel,
        )
        .map_err(|error| fail.record(Stage::Start, PlanCause::Start { error }, Some(job)))?;
    fail.initial = Some(initial);
    *slot = Some(runner);
    Ok(())
}
#[inline(never)]
fn invoke_consumer(
    session: &mut Session<'_, '_, '_, '_, '_>,
    consumer: &mut (impl ScopedConsumer + ?Sized),
    fail: &mut Failure,
) -> Run<bool> {
    #[cfg(test)]
    checkpoint(TestPoint::NativePhysicsTimedPlanBeforeConsumer);
    if let Err(error) = check_cancel(session.cancel) {
        fail.summary = Some(session.summary());
        return Err(fail.ledger(Stage::Consumer, error, Some(session.job)));
    }
    Ok(consumer.consume_scoped(session, fail).is_err())
}
#[inline(never)]
fn finish_consumer(
    session: &mut Session<'_, '_, '_, '_, '_>,
    stopped: bool,
    fail: &mut Failure,
) -> Run<()> {
    fail.summary = Some(session.summary());
    if stopped || session.last_step_error.is_some() {
        return Err(fail.record(
            Stage::Consumer,
            PlanCause::Consumer {
                stop_requested: stopped,
                last_step_error: session.last_step_error.take(),
            },
            Some(session.job),
        ));
    }
    fail.job = Some(
        session
            .job
            .snapshot()
            .map_err(|e| fail.ledger(Stage::Consumer, e, Some(session.job)))?,
    );
    Ok(())
}

pub(super) const FILE_OUTER: usize = size_of::<Failure>()
    + size_of::<GeneralOptions>()
    + size_of::<Options>()
    + size_of::<&Path>()
    + size_of::<&mut dyn NativePhysicsTextGeneralTimedPlanConsumerV1>()
    + size_of::<&AtomicBool>()
    + size_of::<ResourceContextV1>()
    + size_of::<JobBudgetV1>()
    + size_of::<RosterPermit>();
const SOURCE_HANDLES: usize = size_of::<PinnedU64V1>()
    + size_of::<PinnedF64V1>()
    + size_of::<NativeMnaSourceV1>()
    + size_of::<NativeMnaStructureV1>();
const COLLECTOR_HANDLES: usize =
    size_of::<PinRows>() + size_of::<BoundRows>() + size_of::<TimedRows>();
const SCHEDULE_HANDLES: usize = size_of::<PinnedF64V1>() * 2
    + size_of::<PinnedU64V1>()
    + size_of::<NativeMnaDrivenScheduleV1>()
    + size_of::<NativeMnaDrivenScheduleBindReceiptV1>();
pub(super) const FILE_BOUND: usize = FILE_OUTER
    + SOURCE_HANDLES
    + COLLECTOR_HANDLES
    + SCHEDULE_HANDLES
    + size_of::<Roster>()
    + size_of::<Evidence>();
pub(super) const SESSION_OUTER: usize =
    FILE_BOUND + size_of::<Session>() + size_of::<&mut Session>() + size_of::<&mut Failure>();
const PREP_REFS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut RosterPermit>()
    + size_of::<&Roster>()
    + size_of::<&PinnedF64V1>()
    + size_of::<NativeMnaGeneralLinearPolicyV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut Failure>()
    + size_of::<&mut Option<Runner>>();
// Actual typed collector release shares one ledger guard. The live holder
// is already included in FILE_BOUND. Typed Vec drop (including numeric pins
// in ProgramPins) precedes its reservation release, so these are disjoint
// cleanup maxima, not two simultaneously live guards or duplicate holders.
const COLLECTOR_RELEASE: usize = host_max([
    scoped_plan_rows_role::<ProgramPins>() - size_of::<PinRows>(),
    scoped_plan_rows_role::<BoundProgram>() - size_of::<BoundRows>(),
    scoped_plan_rows_role::<Row>() - size_of::<TimedRows>(),
]);
const FILE_CLEANUP: usize = FILE_BOUND
    + size_of::<ContextInner>()
    + host_max([
        size_of::<MutexGuard<'static, LedgerState>>()
            + size_of::<PinEntry>()
            + size_of::<OwnerEntry>()
            + size_of::<JobEntry>(),
        COLLECTOR_RELEASE,
    ]);
pub const NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_METADATA_ROLES_V1: [usize; 13] = [
    FILE_OUTER + TEXT_HEADER_ROLE + size_of::<Header>() + 2 * size_of::<[u64; 8]>(),
    FILE_OUTER + SOURCE_HANDLES + TEXT_INGRESS_ROLE + size_of::<Header>(),
    // Actual source bind / structure compile separate from the lexer.
    // The real TextCursor and source handles remain live.
    FILE_OUTER
        + SOURCE_HANDLES
        + size_of::<TextCursor>()
        + size_of::<Header>()
        + host_max(MNA_STRUCTURE_METADATA_ROLES_V1),
    FILE_OUTER
        + SOURCE_HANDLES
        + size_of::<Header>()
        + TEXT_INGRESS_ROLE
        + size_of::<ProgramHeader>()
        + scoped_plan_rows_role::<ProgramPins>(),
    // V3's actual typed-cell scan has its own proven existing SHELL_BYTES
    // bound; do not use only a V1 drive role.
    FILE_OUTER
        + SOURCE_HANDLES
        + size_of::<Header>()
        + size_of::<TextCursor>()
        + size_of::<PinRows>()
        + scoped_plan_rows_role::<BoundProgram>()
        + SHELL_BYTES as usize,
    FILE_OUTER
        + SOURCE_HANDLES
        + size_of::<Header>()
        + size_of::<PinRows>()
        + size_of::<BoundRows>()
        + SCHEDULE_HANDLES
        + TEXT_INGRESS_ROLE
        + scoped_plan_rows_role::<Row>(),
    // Actual schedule bind while both real program collections, actual
    // target/method pins and TextCursor are retained, before row/guess
    // collection. Use genuine timed profile plan-bind and scan roles.
    FILE_OUTER
        + SOURCE_HANDLES
        + size_of::<Header>()
        + size_of::<TextCursor>()
        + size_of::<PinRows>()
        + size_of::<BoundRows>()
        + size_of::<PinnedF64V1>()
        + size_of::<PinnedU64V1>()
        + host_max([
            NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_METADATA_ROLES_V1[0],
            NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_METADATA_ROLES_V1[1],
        ]),
    FILE_BOUND + NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1 as usize,
    SESSION_OUTER
        + PREP_REFS
        + NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1 as usize,
    SESSION_OUTER
        + size_of::<Result<Pull, ()>>()
        + size_of::<&mut Session>()
        + NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1 as usize,
    SESSION_OUTER
        + size_of::<Summary>()
        + size_of::<ResourceJobSnapshotV1>()
        + size_of::<PlanCause>(),
    FILE_CLEANUP,
    FILE_OUTER
        + size_of::<Result<Receipt, RunError>>()
        + size_of::<&mut Failure>()
        + size_of::<bool>(),
];
pub const NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_METADATA_SHELL_BYTES_V1: u64 = {
    let bytes = host_max(NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_METADATA_ROLES_V1);
    assert!(bytes as u128 <= u64::MAX as u128);
    bytes as u64
};
