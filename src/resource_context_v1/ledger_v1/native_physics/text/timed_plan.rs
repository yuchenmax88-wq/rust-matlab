//! NVMNATEXT4: arbitrary authored positive-conductance timed programs.
//! Every numeric table is an actual native pin; each typed carrier Vec
//! is separately admitted scratch with a real capacity and RAII lifetime.
#![allow(clippy::result_large_err)]
use super::*;
mod general_plan;
mod observation;
mod open_plan;
pub use general_plan::{
    NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_METADATA_ROLES_V1,
    NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_METADATA_SHELL_BYTES_V1,
    NativePhysicsTextGeneralTimedPlanCauseV1, NativePhysicsTextGeneralTimedPlanConsumerV1,
    NativePhysicsTextGeneralTimedPlanOptionsV1, NativePhysicsTextGeneralTimedPlanReceiptV1,
    NativePhysicsTextGeneralTimedPlanRunErrorV1, NativePhysicsTextGeneralTimedPlanSessionV1,
    quote_native_physics_text_general_timed_plan_context_v1,
    run_native_physics_text_general_timed_plan_v1,
};
use group_native::{ScopedPlanRows, scoped_plan_rows_role};
pub use observation::*;
pub use open_plan::{
    NATIVE_PHYSICS_TEXT_OPEN_TIMED_PLAN_METADATA_ROLES_V1,
    NATIVE_PHYSICS_TEXT_OPEN_TIMED_PLAN_METADATA_SHELL_BYTES_V1,
    NativePhysicsTextOpenTimedPlanCauseV1, NativePhysicsTextOpenTimedPlanConsumerV1,
    NativePhysicsTextOpenTimedPlanReceiptV1, NativePhysicsTextOpenTimedPlanRunErrorV1,
    NativePhysicsTextOpenTimedPlanSessionV1, quote_native_physics_text_open_timed_plan_context_v1,
    run_native_physics_text_open_timed_plan_v1,
};

type RosterPermit = NativeMnaDrivenTimedEventRosterPermitV1;
type Roster<'a, 'j> = NativeMnaDrivenTimedEventRosterV1<'a, 'j>;
type Runner<'r, 'a, 'j> = NativeMnaDrivenTimedEventRosterCursorV1<'r, 'a, 'j>;
type Row<'a, 'j> = NativeMnaDrivenTimedEventRosterRowV1<'a, 'j>;
type RosterError = NativeMnaDrivenTimedEventRosterErrorV1;
type Pull<'j> = NativeMnaDrivenTimedEventRosterPullV1<'j>;
type InitialReceipt = NativeMnaDrivenScheduledInitialReceiptV1;
type Program<'a, 'j> = NativeMnaDriveProgramV1<'a, 'j>;
type Desc = NativeMnaDrivenAcceptedStateDescriptorV1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsTextTimedPlanOptionsV1 {
    pub limits: ResourceLimitsV1,
    pub slots: LedgerSlotsV1,
    pub input_bytes: u64,
}
type Options = NativePhysicsTextTimedPlanOptionsV1;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePhysicsTextTimedPlanEvidenceV1 {
    pub file_bytes: u64,
    pub structure: NativeMnaStructureReceiptV1,
    pub schedule: NativeMnaDrivenScheduleBindReceiptV1,
    pub roster: NativeMnaDrivenTimedEventRosterBindReceiptV1,
    pub program_count: u64,
    pub initial_program_index: u64,
    pub initial_program: NativeMnaDriveBindReceiptV1,
    pub initial_guess_owner_id: ResourceOwnerIdV1,
    pub guess_count: u64,
    pub program_pins_requested_bytes: u64,
    pub program_pins_actual_capacity_bytes: u64,
    pub bound_programs_requested_bytes: u64,
    pub bound_programs_actual_capacity_bytes: u64,
    pub rows_requested_bytes: u64,
    pub rows_actual_capacity_bytes: u64,
}
type Evidence = NativePhysicsTextTimedPlanEvidenceV1;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePhysicsTextTimedPlanSummaryV1 {
    pub schedule_count: u64,
    pub last_step_index: u64,
    pub exhausted: bool,
    pub terminal_confirmed: bool,
    pub active_program: NativeMnaDriveProgramDescriptorV1,
    pub current: Desc,
    pub older: Option<Desc>,
}
type Summary = NativePhysicsTextTimedPlanSummaryV1;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePhysicsTextTimedPlanReceiptV1 {
    pub evidence: Evidence,
    pub initial: InitialReceipt,
    pub summary: Summary,
    pub job: ResourceJobSnapshotV1,
}
type Receipt = NativePhysicsTextTimedPlanReceiptV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsTextTimedPlanStageV1 {
    Options,
    Context,
    Open,
    Header,
    Extent,
    Topology,
    Parameters,
    Source,
    Structure,
    ProgramPinsScratch,
    Programs,
    ProgramHeader,
    ProgramDriven,
    ProgramKnots,
    ProgramAmplitudes,
    ProgramPinsPush,
    BoundProgramsScratch,
    ProgramBind,
    BoundProgramsPush,
    Targets,
    Methods,
    ScheduleBind,
    RowsScratch,
    Rows,
    Guess,
    End,
    RosterBind,
    Start,
    Consumer,
}
type Stage = NativePhysicsTextTimedPlanStageV1;
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum NativePhysicsTextTimedPlanCauseV1 {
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
type PlanCause = NativePhysicsTextTimedPlanCauseV1;
#[derive(Debug)]
pub struct NativePhysicsTextTimedPlanRunErrorV1 {
    pub stage: Stage,
    pub cause: PlanCause,
    pub program_index: Option<u64>,
    pub transition_index: Option<u64>,
    pub evidence: Option<Evidence>,
    pub initial: Option<InitialReceipt>,
    pub summary: Option<Summary>,
    pub job: Option<ResourceJobSnapshotV1>,
}
type RunError = NativePhysicsTextTimedPlanRunErrorV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsTextTimedPlanConsumerStopV1;
pub trait NativePhysicsTextTimedPlanConsumerV1 {
    fn consume(
        &mut self,
        session: &mut NativePhysicsTextTimedPlanSessionV1<'_, '_, '_, '_, '_>,
    ) -> Result<(), NativePhysicsTextTimedPlanConsumerStopV1>;
}
trait ScopedConsumer {
    fn consume_scoped(
        &mut self,
        session: &mut Session<'_, '_, '_, '_, '_>,
        fail: &Failure,
    ) -> Result<(), NativePhysicsTextTimedPlanConsumerStopV1>;
}
impl ScopedConsumer for dyn NativePhysicsTextTimedPlanConsumerV1 + '_ {
    fn consume_scoped(
        &mut self,
        session: &mut Session<'_, '_, '_, '_, '_>,
        _fail: &Failure,
    ) -> Result<(), NativePhysicsTextTimedPlanConsumerStopV1> {
        self.consume(session)
    }
}

// Phase A owns actual native pins. They are frozen before Phase B borrows
// them. Phase B is frozen before the sparse row Vec borrows its programs.
struct ProgramPins<'j> {
    ordinals: PinnedU64V1<'j>,
    times: PinnedF64V1<'j>,
    values: PinnedF64V1<'j>,
}
struct BoundProgram<'a, 'j> {
    program: Program<'a, 'j>,
    receipt: NativeMnaDriveBindReceiptV1,
}
type PinRows<'j> = ScopedPlanRows<'j, ProgramPins<'j>>;
type BoundRows<'a, 'j> = ScopedPlanRows<'j, BoundProgram<'a, 'j>>;
type TimedRows<'a, 'j> = ScopedPlanRows<'j, Row<'a, 'j>>;

pub struct NativePhysicsTextTimedPlanSessionV1<'s, 'r, 'a, 'j, 'c> {
    job: &'j JobBudgetV1,
    permit: &'s mut RosterPermit,
    runner: Option<Runner<'r, 'a, 'j>>,
    programs: &'r [BoundProgram<'a, 'j>],
    evidence: &'s Evidence,
    gmres: GmresPolicyV1,
    policy: NativeMnaNonlinearPolicyV1,
    cancel: &'c AtomicBool,
    last_step_error: Option<RosterError>,
    terminal_confirmed: bool,
}
type Session<'s, 'r, 'a, 'j, 'c> = NativePhysicsTextTimedPlanSessionV1<'s, 'r, 'a, 'j, 'c>;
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
    fn step_actual(&mut self) -> Result<Pull<'j>, ()> {
        match self.job.pull_native_mna_driven_timed_event_roster_v1(
            self.permit,
            self.runner.as_mut().expect("actual timed runner"),
            None,
            self.gmres,
            self.policy,
            self.cancel,
        ) {
            Ok(receipt) => {
                if matches!(
                    &receipt.outcome,
                    NativeMnaDrivenTimedEventPullV1::Finished { .. }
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
    fn summary(&self) -> Summary {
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

#[cfg(test)]
std::thread_local! {
    pub(in crate::resource_context_v1::ledger_v1) static TEST_NATIVE_PHYSICS_TIMED_PLAN_CONTEXT_PROBE:
        std::cell::RefCell<Option<fn(&ResourceContextV1)>> = const { std::cell::RefCell::new(None) };
}

#[derive(Default)]
struct Failure {
    cause: Option<(Stage, PlanCause)>,
    program_index: Option<u64>,
    transition_index: Option<u64>,
    evidence: Option<Evidence>,
    initial: Option<InitialReceipt>,
    summary: Option<Summary>,
    job: Option<ResourceJobSnapshotV1>,
}
impl Failure {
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
// Shared ingress never needs to carry a trajectory-specific error. Both
// concrete journals retain their actual typed public failure envelope.
trait IngressJournal {
    fn set_program_index(&mut self, index: Option<u64>);
    fn set_transition_index(&mut self, index: Option<u64>);
    fn set_evidence(&mut self, evidence: Evidence);
    fn record_ingress(
        &mut self,
        stage: Stage,
        cause: NativePhysicsCauseV1,
        job: Option<&JobBudgetV1>,
    ) -> Stop;
    fn record_roster(
        &mut self,
        error: NativeMnaDrivenTimedEventRosterBindErrorV1,
        job: &JobBudgetV1,
    ) -> Stop;
    fn simple(&mut self, stage: Stage, cause: SimpleCause, job: Option<&JobBudgetV1>) -> Stop;
    fn text(&mut self, stage: Stage, cause: TextError, job: &JobBudgetV1) -> Stop;
    fn ingress(&mut self, stage: Stage, cause: IngressFailure, job: &JobBudgetV1) -> Stop;
    fn ledger(&mut self, stage: Stage, error: E, job: Option<&JobBudgetV1>) -> Stop;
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

type Run<T> = Result<T, Stop>;

#[derive(Clone, Copy)]
struct Header {
    nodes: u64,
    devices: u64,
    records: Section,
    parameters: Section,
    programs: u64,
    schedule: Section,
    rows: u64,
    guess: Section,
    initial: u64,
}
fn section(words: u64, offset: u64) -> Parse<Section> {
    check_extent(words, 8, offset)?;
    Ok(Section { words, offset })
}
fn check_extent(count: u64, width: usize, offset: u64) -> Parse<()> {
    let extent = u128::from(count)
        .checked_mul(width as u128)
        .ok_or(TextError::TextCount { offset })?;
    if extent
        > (usize::MAX as u128)
            .min(isize::MAX as u128)
            .min(u64::MAX as u128)
    {
        return Err(TextError::TextCount { offset });
    }
    Ok(())
}
fn header(
    c: &mut TextCursor,
    job: &JobBudgetV1,
    cancel: &AtomicBool,
    fail: &mut impl IngressJournal,
    marker: &[u8],
) -> Run<Header> {
    c.marker(job, S::Header, marker, cancel)
        .map_err(|e| fail.text(Stage::Header, e, job))?;
    let parsed = (|| {
        let mut n = [0u64; 8];
        let mut offsets = [0u64; 8];
        for i in 0..8 {
            (n[i], offsets[i]) = c.unsigned(job, S::Extent, TokenRole::Count, cancel)?;
        }
        let [
            nodes,
            devices,
            parameters,
            programs,
            schedule,
            rows,
            guess,
            initial,
        ] = n;
        let bad = |i: usize| TextError::TextCount { offset: offsets[i] };
        if u128::from(nodes) > (isize::MAX as u128).min(usize::MAX as u128) {
            return Err(bad(0));
        }
        if programs == 0 {
            return Err(bad(3));
        }
        if schedule == 0 {
            return Err(bad(4));
        }
        if initial >= programs {
            return Err(bad(7));
        }
        check_extent(programs, size_of::<ProgramPins>(), offsets[3])?;
        check_extent(programs, size_of::<BoundProgram>(), offsets[3])?;
        check_extent(rows, size_of::<Row>(), offsets[5])?;
        let records = devices.checked_mul(5).ok_or_else(|| bad(1))?;
        Ok(Header {
            nodes,
            devices,
            records: section(records, offsets[1])?,
            parameters: section(parameters, offsets[2])?,
            programs,
            schedule: section(schedule, offsets[4])?,
            rows,
            guess: section(guess, offsets[6])?,
            initial,
        })
    })();
    parsed.map_err(|e| fail.text(Stage::Extent, e, job))
}

#[derive(Clone, Copy)]
struct ProgramHeader {
    driven: Section,
    knots: Section,
    amplitudes: Section,
}
fn program_header(
    c: &mut TextCursor,
    job: &JobBudgetV1,
    index: u64,
    cancel: &AtomicBool,
) -> Parse<ProgramHeader> {
    let (ordinal, off) = c.unsigned(job, S::Extent, TokenRole::Count, cancel)?;
    if ordinal != index {
        return Err(TextError::TextCount { offset: off });
    }
    let (d, doff) = c.unsigned(job, S::Extent, TokenRole::Count, cancel)?;
    let (k, koff) = c.unsigned(job, S::Extent, TokenRole::Count, cancel)?;
    if d == 0 {
        return Err(TextError::TextCount { offset: doff });
    }
    if k == 0 {
        return Err(TextError::TextCount { offset: koff });
    }
    let values = d
        .checked_mul(k)
        .ok_or(TextError::TextCount { offset: koff })?;
    Ok(ProgramHeader {
        driven: section(d, doff)?,
        knots: section(k, koff)?,
        amplitudes: section(values, koff)?,
    })
}

#[inline(never)]
fn read_program_pins<'j>(
    c: &mut TextCursor,
    job: &'j JobBudgetV1,
    h: Header,
    records: &PinnedU64V1<'j>,
    cancel: &AtomicBool,
    fail: &mut impl IngressJournal,
) -> Run<PinRows<'j>> {
    let mut pins = PinRows::new(job, h.programs, cancel)
        .map_err(|e| fail.ledger(Stage::ProgramPinsScratch, e, Some(job)))?;
    c.marker(job, S::Extent, b"[programs]", cancel)
        .map_err(|e| fail.text(Stage::Programs, e, job))?;
    for program_index in 0..h.programs {
        fail.set_program_index(Some(program_index));
        let ph = program_header(c, job, program_index, cancel)
            .map_err(|e| fail.text(Stage::ProgramHeader, e, job))?;
        let ordinals = c
            .u64s_profile::<true>(job, ph.driven, S::Ordinals, h.nodes, cancel)
            .map_err(|e| fail.ingress(Stage::ProgramDriven, e, job))?;
        let times = c
            .f64s_named_profile::<false, true>(
                job,
                ph.knots,
                S::Knots,
                b"[knots]",
                h.nodes,
                None,
                None,
                cancel,
            )
            .map_err(|e| fail.ingress(Stage::ProgramKnots, e, job))?;
        let values = c
            .f64s_named_profile::<false, true>(
                job,
                ph.amplitudes,
                S::Table,
                b"[amplitudes]",
                h.nodes,
                Some(records),
                Some(&ordinals),
                cancel,
            )
            .map_err(|e| fail.ingress(Stage::ProgramAmplitudes, e, job))?;
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsTimedPlanBeforeProgramPinsPush { program_index });
        check_cancel(cancel).map_err(|e| fail.ledger(Stage::ProgramPinsPush, e, Some(job)))?;
        pins.push(
            ProgramPins {
                ordinals,
                times,
                values,
            },
            cancel,
        )
        .map_err(|e| fail.ledger(Stage::ProgramPinsPush, e, Some(job)))?;
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsTimedPlanAfterProgramPinsPush { program_index });
        check_cancel(cancel).map_err(|e| fail.ledger(Stage::ProgramPinsPush, e, Some(job)))?;
    }
    fail.set_program_index(None);
    Ok(pins)
}

#[inline(never)]
fn bind_programs<'a, 'j>(
    job: &'j JobBudgetV1,
    structure: &'a NativeMnaStructureV1<'j>,
    pins: &'a PinRows<'j>,
    count: u64,
    cancel: &AtomicBool,
    fail: &mut impl IngressJournal,
    open: bool,
) -> Run<BoundRows<'a, 'j>> {
    let mut bound = BoundRows::new(job, count, cancel)
        .map_err(|e| fail.ledger(Stage::BoundProgramsScratch, e, Some(job)))?;
    for program_index in 0..count {
        fail.set_program_index(Some(program_index));
        let p = pins
            .as_slice()
            .get(program_index as usize)
            .ok_or_else(|| fail.simple(Stage::ProgramBind, SimpleCause::Invariant, Some(job)))?;
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsTimedPlanBeforeProgramBind { program_index });
        check_cancel(cancel).map_err(|e| fail.ledger(Stage::ProgramBind, e, Some(job)))?;
        let (program, receipt) = if open {
            job.bind_native_mna_drive_program_v3(
                structure,
                &p.ordinals,
                &p.times,
                &p.values,
                cancel,
            )
        } else {
            job.bind_native_mna_drive_program_v2(
                structure,
                &p.ordinals,
                &p.times,
                &p.values,
                cancel,
            )
        }
        .map_err(|error| {
            fail.record_ingress(
                Stage::ProgramBind,
                NativePhysicsCauseV1::Drive { error },
                Some(job),
            )
        })?;
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsTimedPlanAfterProgramBind { program_index });
        check_cancel(cancel).map_err(|e| fail.ledger(Stage::ProgramBind, e, Some(job)))?;
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsTimedPlanBeforeBoundProgramPush { program_index });
        check_cancel(cancel).map_err(|e| fail.ledger(Stage::BoundProgramsPush, e, Some(job)))?;
        bound
            .push(BoundProgram { program, receipt }, cancel)
            .map_err(|e| fail.ledger(Stage::BoundProgramsPush, e, Some(job)))?;
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsTimedPlanAfterBoundProgramPush { program_index });
        check_cancel(cancel).map_err(|e| fail.ledger(Stage::BoundProgramsPush, e, Some(job)))?;
    }
    fail.set_program_index(None);
    Ok(bound)
}

#[inline(never)]
fn read_rows<'a, 'j>(
    c: &mut TextCursor,
    job: &'j JobBudgetV1,
    count: u64,
    programs: &'a [BoundProgram<'a, 'j>],
    cancel: &AtomicBool,
    fail: &mut impl IngressJournal,
) -> Run<TimedRows<'a, 'j>> {
    c.marker(job, S::Guess, b"[transitions]", cancel)
        .map_err(|e| fail.text(Stage::Rows, e, job))?;
    let mut rows = TimedRows::new(job, count, cancel)
        .map_err(|e| fail.ledger(Stage::RowsScratch, e, Some(job)))?;
    for transition_index in 0..count {
        fail.set_transition_index(Some(transition_index));
        let (schedule_ordinal, _) = c
            .unsigned(job, S::Guess, TokenRole::Count, cancel)
            .map_err(|e| fail.text(Stage::Rows, e, job))?;
        let (index, offset) = c
            .unsigned(job, S::Guess, TokenRole::Count, cancel)
            .map_err(|e| fail.text(Stage::Rows, e, job))?;
        let right_program = &programs
            .get(
                usize::try_from(index)
                    .map_err(|_| fail.text(Stage::Rows, TextError::TextCount { offset }, job))?,
            )
            .ok_or_else(|| fail.text(Stage::Rows, TextError::TextCount { offset }, job))?
            .program;
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsTimedPlanBeforeRowPush { transition_index });
        check_cancel(cancel).map_err(|e| fail.ledger(Stage::Rows, e, Some(job)))?;
        rows.push(
            Row {
                schedule_ordinal,
                right_program,
            },
            cancel,
        )
        .map_err(|e| fail.ledger(Stage::Rows, e, Some(job)))?;
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsTimedPlanAfterRowPush { transition_index });
        check_cancel(cancel).map_err(|e| fail.ledger(Stage::Rows, e, Some(job)))?;
    }
    fail.set_transition_index(None);
    Ok(rows)
}

fn valid(options: Options) -> bool {
    options.slots.jobs == 1 && options.limits.workers == 1 && options.limits.disk_bytes == 0
}
pub fn quote_native_physics_text_timed_plan_context_v1(
    options: Options,
) -> R<ResourceContextQuoteV1> {
    if !valid(options) {
        return Err(error(C::InvalidRequest));
    }
    quote_context_with_shell(
        ResourceRequestV1::ExplicitV1(options.limits),
        options.slots,
        NATIVE_PHYSICS_TEXT_TIMED_PLAN_METADATA_SHELL_BYTES_V1,
    )
}
pub fn run_native_physics_text_timed_plan_v1(
    path: &Path,
    options: Options,
    consumer: &mut dyn NativePhysicsTextTimedPlanConsumerV1,
    cancel: &AtomicBool,
) -> Result<Receipt, RunError> {
    let mut fail = Failure::default();
    let completed = run_file::<NATIVE_PHYSICS_TEXT_TIMED_PLAN_METADATA_SHELL_BYTES_V1>(
        path, options, consumer, cancel, &mut fail,
    )
    .is_ok();
    finish(&mut fail, completed)
}
#[inline(never)]
fn finish(fail: &mut Failure, completed: bool) -> Result<Receipt, RunError> {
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

trait FileProfile<C: ?Sized> {
    const OPEN: bool;
    const MARKER: &'static [u8];
    type Permit;
    type Failure: IngressJournal;
    type Roster<'a, 'j>
    where
        'j: 'a;
    fn create(
        request: ResourceRequestV1,
        slots: LedgerSlotsV1,
        cancel: &AtomicBool,
        shell: u64,
    ) -> Result<(ResourceContextV1, Self::Permit), E>;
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
    >;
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
        'j: 'a;
    #[allow(clippy::too_many_arguments)]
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
        'a: 'r;
}
struct StrictFile;
impl<C: ScopedConsumer + ?Sized> FileProfile<C> for StrictFile {
    const OPEN: bool = false;
    const MARKER: &'static [u8] = b"NVMNATEXT4";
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
        group_native::create_native_mna_driven_timed_event_roster_context_with_shell_v1(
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
        job.bind_native_mna_driven_schedule_v2(permit.timed_mut(), times, methods, cancel)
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
        job.bind_native_mna_driven_timed_event_roster_v1(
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

#[inline]
fn run_file<const SHELL: u64>(
    path: &Path,
    options: Options,
    consumer: &mut (impl ScopedConsumer + ?Sized),
    cancel: &AtomicBool,
    fail: &mut Failure,
) -> Run<()> {
    run_file_profile::<StrictFile, _, SHELL>(path, options, consumer, cancel, fail)
}

#[inline(never)]
fn run_file_profile<P: FileProfile<C>, C: ?Sized, const SHELL: u64>(
    path: &Path,
    options: Options,
    consumer: &mut C,
    cancel: &AtomicBool,
    fail: &mut P::Failure,
) -> Run<()> {
    if !valid(options) {
        return Err(fail.simple(Stage::Options, SimpleCause::InvalidOptions, None));
    }
    let (ctx, mut permit) = P::create(
        ResourceRequestV1::ExplicitV1(options.limits),
        options.slots,
        cancel,
        SHELL,
    )
    .map_err(|e| fail.ledger(Stage::Context, e, None))?;
    #[cfg(test)]
    TEST_NATIVE_PHYSICS_TIMED_PLAN_CONTEXT_PROBE.with(|probe| {
        if let Some(probe) = *probe.borrow() {
            probe(&ctx);
        }
    });
    let job = ctx
        .open_job(options.limits, cancel)
        .map_err(|e| fail.ledger(Stage::Context, e, None))?;
    run_ingress_profile::<P, C>(
        &job,
        &mut permit,
        path,
        options.input_bytes,
        consumer,
        cancel,
        fail,
    )
}

#[inline(never)]
fn run_ingress_profile<P: FileProfile<C>, C: ?Sized>(
    job: &JobBudgetV1,
    permit: &mut P::Permit,
    path: &Path,
    input_cap: u64,
    consumer: &mut C,
    cancel: &AtomicBool,
    fail: &mut P::Failure,
) -> Run<()> {
    let mut c = open_carrier::<TextCursor>(path, input_cap)
        .map_err(|e| fail.ingress(Stage::Open, e, job))?;
    let h = header(&mut c, job, cancel, fail, P::MARKER)?;
    let records = c
        .u64s_profile::<true>(job, h.records, S::Topology, h.nodes, cancel)
        .map_err(|e| fail.ingress(Stage::Topology, e, job))?;
    let parameters = c
        .f64s_named_profile::<false, true>(
            job,
            h.parameters,
            S::Parameters,
            b"[parameters]",
            h.nodes,
            Some(&records),
            None,
            cancel,
        )
        .map_err(|e| fail.ingress(Stage::Parameters, e, job))?;
    let source = if P::OPEN {
        job.bind_native_mna_source_v3(h.nodes, &records, &parameters, cancel)
    } else {
        job.bind_native_mna_source_v2(h.nodes, &records, &parameters, cancel)
    }
    .map_err(|error| {
        fail.record_ingress(
            Stage::Source,
            NativePhysicsCauseV1::Source { error },
            Some(job),
        )
    })?;
    let structure = job
        .compile_native_mna_structure_v1(&source, cancel)
        .map_err(|error| {
            fail.record_ingress(
                Stage::Structure,
                NativePhysicsCauseV1::Source { error },
                Some(job),
            )
        })?;
    if structure.receipt().source.devices != h.devices {
        return Err(fail.simple(Stage::Structure, SimpleCause::Invariant, Some(job)));
    }
    if h.guess.words != structure.receipt().source.unknowns {
        return Err(fail.text(
            Stage::Extent,
            TextError::TextCount {
                offset: h.guess.offset,
            },
            job,
        ));
    }
    let pins = read_program_pins(&mut c, job, h, &records, cancel, fail)?;
    let bound = bind_programs(job, &structure, &pins, h.programs, cancel, fail, P::OPEN)?;
    run_schedule_profile::<P, C>(
        c, h, job, permit, &structure, &pins, &bound, consumer, cancel, fail,
    )
}

// Scope separation: only real immutable carrier handles cross from the
// program phase. All actual numerical program pins stay live.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn run_schedule_profile<'a, 'j, P: FileProfile<C>, C: ?Sized>(
    mut c: TextCursor,
    h: Header,
    job: &'j JobBudgetV1,
    permit: &mut P::Permit,
    structure: &'a NativeMnaStructureV1<'j>,
    pins: &PinRows<'j>,
    bound: &'a BoundRows<'a, 'j>,
    consumer: &mut C,
    cancel: &AtomicBool,
    fail: &mut P::Failure,
) -> Run<()> {
    let targets = c
        .f64s_named_profile::<false, true>(
            job,
            h.schedule,
            S::Targets,
            b"[targets]",
            h.nodes,
            None,
            None,
            cancel,
        )
        .map_err(|e| fail.ingress(Stage::Targets, e, job))?;
    let methods = c
        .u64s_profile::<true>(job, h.schedule, S::Methods, h.nodes, cancel)
        .map_err(|e| fail.ingress(Stage::Methods, e, job))?;
    let (schedule, schedule_receipt) = P::bind_schedule(job, permit, &targets, &methods, cancel)
        .map_err(|error| {
            fail.record_ingress(
                Stage::ScheduleBind,
                NativePhysicsCauseV1::Schedule { error },
                Some(job),
            )
        })?;
    let rows = read_rows(&mut c, job, h.rows, bound.as_slice(), cancel, fail)?;
    let guess = c
        .f64s_named_profile::<false, true>(
            job,
            h.guess,
            S::Guess,
            b"[guess]",
            h.nodes,
            None,
            None,
            cancel,
        )
        .map_err(|e| fail.ingress(Stage::Guess, e, job))?;
    c.eof(job, cancel)
        .map_err(|e| fail.text(Stage::End, e, job))?;
    let file_bytes = c.actual;
    drop(c);
    let initial = bound
        .as_slice()
        .get(h.initial as usize)
        .ok_or_else(|| fail.simple(Stage::RosterBind, SimpleCause::Invariant, Some(job)))?;
    let (roster, roster_receipt) = P::bind_roster(
        job,
        permit,
        &schedule,
        structure,
        &initial.program,
        rows.as_slice(),
        cancel,
    )
    .map_err(|error| fail.record_roster(error, job))?;
    let evidence = Evidence {
        file_bytes,
        structure: structure.receipt(),
        schedule: schedule_receipt,
        roster: roster_receipt,
        program_count: h.programs,
        initial_program_index: h.initial,
        initial_program: initial.receipt,
        initial_guess_owner_id: guess.owner_id(),
        guess_count: h.guess.words,
        program_pins_requested_bytes: pins.requested_bytes(),
        program_pins_actual_capacity_bytes: pins.actual_capacity_bytes(),
        bound_programs_requested_bytes: bound.requested_bytes(),
        bound_programs_actual_capacity_bytes: bound.actual_capacity_bytes(),
        rows_requested_bytes: rows.requested_bytes(),
        rows_actual_capacity_bytes: rows.actual_capacity_bytes(),
    };
    fail.set_evidence(evidence);
    P::consume_bound(
        job,
        permit,
        &roster,
        bound.as_slice(),
        &guess,
        &evidence,
        consumer,
        cancel,
        fail,
    )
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
    let (gmres, mut policy) = policies(evidence.structure.source.unknowns);
    policy.direction_profile = NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement;
    let mut session = Session {
        job,
        permit,
        runner: None,
        programs,
        evidence,
        gmres,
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
        gmres,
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
    gmres: GmresPolicyV1,
    policy: NativeMnaNonlinearPolicyV1,
    cancel: &AtomicBool,
    fail: &mut Failure,
    slot: &mut Option<Runner<'r, 'a, 'j>>,
) -> Run<()> {
    let (runner, initial) = job
        .start_native_mna_driven_timed_event_roster_v1(permit, roster, guess, gmres, policy, cancel)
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

// The three typed Vec capacities are real admitted scratch. Only fixed
// handles and one transient typed element/receipt enter these shell roles.
const FILE_OUTER: usize = size_of::<Failure>()
    + size_of::<Options>()
    + size_of::<&Path>()
    + size_of::<&mut dyn NativePhysicsTextTimedPlanConsumerV1>()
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
const FILE_BOUND: usize = FILE_OUTER
    + SOURCE_HANDLES
    + COLLECTOR_HANDLES
    + SCHEDULE_HANDLES
    + size_of::<Roster>()
    + size_of::<Evidence>();
const SESSION_OUTER: usize =
    FILE_BOUND + size_of::<Session>() + size_of::<&mut Session>() + size_of::<&mut Failure>();
const PREP_REFS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut RosterPermit>()
    + size_of::<&Roster>()
    + size_of::<&PinnedF64V1>()
    + size_of::<GmresPolicyV1>()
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
pub const NATIVE_PHYSICS_TEXT_TIMED_PLAN_METADATA_ROLES_V1: [usize; 13] = [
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
    // V2's actual typed-cell scan has its own proven existing SHELL_BYTES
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
            NATIVE_MNA_DRIVEN_TIMED_EVENT_METADATA_ROLES_V1[0],
            NATIVE_MNA_DRIVEN_TIMED_EVENT_METADATA_ROLES_V1[1],
        ]),
    FILE_BOUND + NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1 as usize,
    SESSION_OUTER
        + PREP_REFS
        + NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1 as usize,
    SESSION_OUTER
        + size_of::<Result<Pull, ()>>()
        + size_of::<&mut Session>()
        + NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1 as usize,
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
pub const NATIVE_PHYSICS_TEXT_TIMED_PLAN_METADATA_SHELL_BYTES_V1: u64 = {
    let bytes = host_max(NATIVE_PHYSICS_TEXT_TIMED_PLAN_METADATA_ROLES_V1);
    assert!(bytes as u128 <= u64::MAX as u128);
    bytes as u64
};
