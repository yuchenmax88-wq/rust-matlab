//! NVMNATEXT3: authored immutable transition rows and scoped native service.
#![allow(clippy::result_large_err)]
use super::*;
use group_native::EventPlanRows;
mod observation;
pub use observation::*;
type RosterPermit = NativeMnaAdaptiveBeGuardTransitionRosterPermitV1;
type Roster<'a, 'j> = NativeMnaAdaptiveBeGuardTransitionRosterV1<'a, 'j>;
type Runner<'r, 'a, 'j> = NativeMnaAdaptiveBeGuardTransitionRosterCursorV1<'r, 'a, 'j>;
type RosterError = NativeMnaAdaptiveBeGuardTransitionRosterStepErrorV1;
type RosterReceipt = NativeMnaAdaptiveBeGuardTransitionRosterStepReceiptV1;
type RosterStatus = NativeMnaAdaptiveBeGuardTransitionRosterStatusV1;
type Row<'a, 'j> = NativeMnaAdaptiveBeGuardTransitionRosterRowV1<'a, 'j>;
type Program<'a, 'j> = NativeMnaDriveProgramV1<'a, 'j>;
type Desc = NativeMnaDrivenAcceptedStateDescriptorV1;
type InitialReceipt = NativeMnaDrivenAcceptanceReceiptV1;
type LocalBeginReceipt = NativeMnaAdaptiveBeGuardLocalizerBeginReceiptV1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsTextEventPlanOptionsV1 {
    pub limits: ResourceLimitsV1,
    pub slots: LedgerSlotsV1,
    pub input_bytes: u64,
}
type Options = NativePhysicsTextEventPlanOptionsV1;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePhysicsTextEventPlanSegmentV1 {
    pub policy: NativeMnaAdaptiveBeControllerPolicyV1,
    pub guard: NativeMnaAdaptiveBeGuardV1,
    pub localization_policy: NativeMnaAdaptiveBeGuardLocalizerPolicyV1,
}
type Segment = NativePhysicsTextEventPlanSegmentV1;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePhysicsTextEventPlanEvidenceV1 {
    pub file_bytes: u64,
    pub structure: NativeMnaStructureReceiptV1,
    pub left: NativeMnaDriveBindReceiptV1,
    pub right: NativeMnaDriveBindReceiptV1,
    pub initial_guess_owner_id: ResourceOwnerIdV1,
    pub event_guess_owner_id: ResourceOwnerIdV1,
    pub guess_count: u64,
    pub row_requested_bytes: u64,
    pub row_actual_capacity_bytes: u64,
    pub roster: NativeMnaAdaptiveBeGuardTransitionRosterBindReceiptV1,
    pub initial_time_bits: u64,
    pub initial_segment: Segment,
}
type Evidence = NativePhysicsTextEventPlanEvidenceV1;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePhysicsTextEventPlanSummaryV1 {
    pub status: RosterStatus,
    pub next_ordinal: u64,
    pub active_program: NativeMnaDriveProgramDescriptorV1,
    pub current: Desc,
    pub older: Option<Desc>,
    pub pending_midpoint: Option<Desc>,
    pub pending_endpoint: Option<Desc>,
    pub pending_event: Option<NativeMnaAdaptiveBeGuardEndpointEventReceiptV1>,
}
type Summary = NativePhysicsTextEventPlanSummaryV1;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePhysicsTextEventPlanReceiptV1 {
    pub evidence: Evidence,
    pub initial: InitialReceipt,
    pub local_begin: LocalBeginReceipt,
    pub summary: Summary,
    pub job: ResourceJobSnapshotV1,
}
type Receipt = NativePhysicsTextEventPlanReceiptV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsTextEventPlanStageV1 {
    Options,
    Context,
    Open,
    Header,
    Extent,
    Topology,
    Parameters,
    Source,
    Structure,
    Driven,
    LeftKnots,
    LeftAmplitudes,
    LeftDrive,
    RightKnots,
    RightAmplitudes,
    RightDrive,
    InitialGuess,
    EventGuess,
    InitialSegment,
    RowsScratch,
    Rows,
    End,
    RosterBind,
    Initial,
    Begin,
    RosterBegin,
    Consumer,
}
type Stage = NativePhysicsTextEventPlanStageV1;
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum NativePhysicsTextEventPlanCauseV1 {
    Ingress {
        cause: NativePhysicsCauseV1,
    },
    RosterBind {
        error: NativeMnaAdaptiveBeGuardTransitionRosterBindErrorV1,
    },
    Initial {
        error: NativeMnaDrivenAcceptanceErrorV1,
    },
    Begin {
        error: NativeMnaAdaptiveBeGuardLocalizerErrorV1,
    },
    RosterBegin {
        error: NativeMnaAdaptiveBeGuardTransitionRosterBeginErrorV1,
    },
    Consumer {
        stop_requested: bool,
        last_step_error: Option<RosterError>,
    },
}
type PlanCause = NativePhysicsTextEventPlanCauseV1;
#[derive(Debug)]
pub struct NativePhysicsTextEventPlanRunErrorV1 {
    pub stage: Stage,
    pub cause: PlanCause,
    pub evidence: Option<Evidence>,
    pub initial: Option<InitialReceipt>,
    pub local_begin: Option<LocalBeginReceipt>,
    pub summary: Option<Summary>,
    pub job: Option<ResourceJobSnapshotV1>,
}
type RunError = NativePhysicsTextEventPlanRunErrorV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsTextEventPlanConsumerStopV1;
pub trait NativePhysicsTextEventPlanConsumerV1 {
    fn consume(
        &mut self,
        session: &mut NativePhysicsTextEventPlanSessionV1<'_, '_, '_, '_, '_>,
    ) -> Result<(), NativePhysicsTextEventPlanConsumerStopV1>;
}
trait ScopedConsumer {
    fn consume_scoped(
        &mut self,
        session: &mut Session<'_, '_, '_, '_, '_>,
        fail: &Failure,
    ) -> Result<(), NativePhysicsTextEventPlanConsumerStopV1>;
}
impl ScopedConsumer for dyn NativePhysicsTextEventPlanConsumerV1 + '_ {
    fn consume_scoped(
        &mut self,
        session: &mut Session<'_, '_, '_, '_, '_>,
        _fail: &Failure,
    ) -> Result<(), NativePhysicsTextEventPlanConsumerStopV1> {
        self.consume(session)
    }
}
pub struct NativePhysicsTextEventPlanSessionV1<'s, 'r, 'a, 'j, 'c> {
    job: &'j JobBudgetV1,
    permit: &'s mut RosterPermit,
    roster: &'r Roster<'a, 'j>,
    runner: Option<Runner<'r, 'a, 'j>>,
    event_guess: &'a PinnedF64V1<'j>,
    evidence: &'s Evidence,
    cancel: &'c AtomicBool,
    last_step_error: Option<RosterError>,
}
type Session<'s, 'r, 'a, 'j, 'c> = NativePhysicsTextEventPlanSessionV1<'s, 'r, 'a, 'j, 'c>;
impl<'r, 'a, 'j> Session<'_, 'r, 'a, 'j, '_> {
    pub fn evidence(&self) -> &Evidence {
        self.evidence
    }
    pub fn roster(&self) -> &Roster<'a, 'j> {
        self.roster
    }
    pub fn runner(&self) -> &Runner<'r, 'a, 'j> {
        self.runner.as_ref().expect("actual live runner")
    }
    pub fn event_guess(&self) -> &PinnedF64V1<'j> {
        self.event_guess
    }
    pub fn job_snapshot(&self) -> R<ResourceJobSnapshotV1> {
        self.job.snapshot()
    }
    #[inline(never)]
    pub fn step(&mut self) -> Result<RosterReceipt, &RosterError> {
        self.last_step_error = None;
        match self.step_actual() {
            Ok(receipt) => Ok(receipt),
            Err(()) => Err(self.last_step_error.as_ref().expect("actual step error")),
        }
    }
    // One actual consuming lower result. Return only the small failure
    // discriminant to the public borrowing facade, never another error.
    #[inline(never)]
    fn step_actual(&mut self) -> Result<RosterReceipt, ()> {
        let guess =
            (self.runner().status() == RosterStatus::EndpointReady).then_some(self.event_guess);
        // Share the actual roster action core, including its single
        // owning runner and actual error slot. No extra owning StepResult.
        self.job.step_roster_slot(
            self.permit,
            &mut self.runner,
            guess,
            self.cancel,
            &mut self.last_step_error,
        )
    }
    fn summary(&self) -> Summary {
        let r = self.runner();
        let status = r.status();
        let next_ordinal = r.next_ordinal();
        let active_program = r.active_program();
        if let Some(c) = r.segment_cursor() {
            Summary {
                status,
                next_ordinal,
                active_program,
                current: c.current().descriptor(),
                older: c.older().map(|t| t.descriptor()),
                pending_midpoint: c.pending_endpoint().map(|p| p.midpoint_descriptor()),
                pending_endpoint: c.pending_endpoint().map(|p| p.endpoint_descriptor()),
                pending_event: None,
            }
        } else {
            let p = r.pending_restart().expect("actual pending restart");
            Summary {
                status,
                next_ordinal,
                active_program,
                current: p.event_descriptor(),
                older: None,
                pending_midpoint: None,
                pending_endpoint: None,
                pending_event: Some(*p.event_receipt()),
            }
        }
    }
}

#[cfg(test)]
std::thread_local! {
    pub(in crate::resource_context_v1::ledger_v1) static TEST_NATIVE_PHYSICS_EVENT_PLAN_CONTEXT_PROBE:
        std::cell::RefCell<Option<fn(&ResourceContextV1)>>=const{std::cell::RefCell::new(None)};
}
#[derive(Default)]
struct Failure {
    cause: Option<(Stage, PlanCause)>,
    evidence: Option<Evidence>,
    initial: Option<InitialReceipt>,
    local_begin: Option<LocalBeginReceipt>,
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
        let (stage, cause) = self.cause.take().expect("actual file failure");
        RunError {
            stage,
            cause,
            evidence: self.evidence,
            initial: self.initial,
            local_begin: self.local_begin,
            summary: self.summary,
            job: self.job,
        }
    }
}
type Run<T> = Result<T, Stop>;

#[derive(Clone, Copy)]
struct Header {
    nodes: u64,
    devices: u64,
    records: Section,
    parameters: Section,
    driven: Section,
    left_knots: Section,
    left_values: Section,
    right_knots: Section,
    right_values: Section,
    guess: Section,
    rows: u64,
}
fn header(
    c: &mut TextCursor,
    job: &JobBudgetV1,
    cancel: &AtomicBool,
    fail: &mut Failure,
) -> Run<Header> {
    c.marker(job, S::Header, b"NVMNATEXT3", cancel)
        .map_err(|e| fail.text(Stage::Header, e, job))?;
    let parsed = (|| {
        let mut n = [0u64; 8];
        let mut offsets = [0u64; 8];
        for i in 0..8 {
            (n[i], offsets[i]) = c.unsigned(job, S::Extent, TokenRole::Count, cancel)?;
        }
        let [nodes, devices, params, driven, kl, kr, guess, rows] = n;
        let bad = |i: usize| TextError::TextCount { offset: offsets[i] };
        if u128::from(nodes) > isize::MAX as u128 {
            return Err(bad(0));
        }
        let records = devices.checked_mul(5).ok_or_else(|| bad(1))?;
        let lv = driven.checked_mul(kl).ok_or_else(|| bad(4))?;
        let rv = driven.checked_mul(kr).ok_or_else(|| bad(5))?;
        if u128::from(rows) * size_of::<Row>() as u128
            > (isize::MAX as u128)
                .min(usize::MAX as u128)
                .min(u64::MAX as u128)
        {
            return Err(bad(7));
        }
        let sec = |words: u64, i: usize| {
            if u128::from(words) * 8 > (usize::MAX as u128).min(isize::MAX as u128) {
                return Err(bad(i));
            }
            Ok(Section {
                offset: offsets[i],
                words,
            })
        };
        Ok(Header {
            nodes,
            devices,
            records: sec(records, 1)?,
            parameters: sec(params, 2)?,
            driven: sec(driven, 3)?,
            left_knots: sec(kl, 4)?,
            left_values: sec(lv, 4)?,
            right_knots: sec(kr, 5)?,
            right_values: sec(rv, 5)?,
            guess: sec(guess, 6)?,
            rows,
        })
    })();
    parsed.map_err(|e| fail.text(Stage::Extent, e, job))
}

fn quantity(
    c: &mut TextCursor,
    job: &JobBudgetV1,
    stage: S,
    want: &str,
    cancel: &AtomicBool,
) -> Parse<f64> {
    let t = c.required(job, stage, TokenRole::Number, cancel)?;
    c.quantity(t, job, stage, want, cancel)
}
fn segment(
    c: &mut TextCursor,
    job: &JobBudgetV1,
    stage: S,
    gmres: GmresPolicyV1,
    nonlinear: NativeMnaNonlinearPolicyV1,
    cancel: &AtomicBool,
) -> Parse<Segment> {
    let minimum_h = quantity(c, job, stage, "s", cancel)?;
    let initial_h = quantity(c, job, stage, "s", cancel)?;
    let maximum_h = quantity(c, job, stage, "s", cancel)?;
    let end_time = quantity(c, job, stage, "s", cancel)?;
    let absolute_v = quantity(c, job, stage, "V", cancel)?;
    let absolute_a = quantity(c, job, stage, "A", cancel)?;
    let relative = quantity(c, job, stage, "1", cancel)?;
    let (max_total_attempts, _) = c.unsigned(job, stage, TokenRole::Count, cancel)?;
    let (max_consecutive_rejections, _) = c.unsigned(job, stage, TokenRole::Count, cancel)?;
    let (index, _) = c.unsigned(job, stage, TokenRole::Count, cancel)?;
    let t = c.named(job, stage, cancel)?;
    let (unit, want) = match t.raw() {
        b"V" => (NativeMnaAdaptiveBeUnitV1::Voltage, "V"),
        b"A" => (NativeMnaAdaptiveBeUnitV1::Ampere, "A"),
        _ => return Err(TextError::TextSyntax { offset: t.offset }),
    };
    let t = c.named(job, stage, cancel)?;
    let direction = match t.raw() {
        b"rising" => NativeMnaAdaptiveBeGuardDirectionV1::Rising,
        b"falling" => NativeMnaAdaptiveBeGuardDirectionV1::Falling,
        _ => return Err(TextError::TextSyntax { offset: t.offset }),
    };
    let threshold = quantity(c, job, stage, want, cancel)?;
    let time_tolerance = quantity(c, job, stage, "s", cancel)?;
    let (max_localization_attempts, _) = c.unsigned(job, stage, TokenRole::Count, cancel)?;
    Ok(Segment {
        policy: NativeMnaAdaptiveBeControllerPolicyV1 {
            minimum_h,
            initial_h,
            maximum_h,
            end_time,
            max_total_attempts,
            max_consecutive_rejections,
            gmres,
            nonlinear,
            tolerance: NativeMnaAdaptiveBeToleranceV1 {
                absolute_v,
                absolute_a,
                relative,
            },
        },
        guard: NativeMnaAdaptiveBeGuardV1 {
            index,
            unit,
            direction,
            threshold,
        },
        localization_policy: NativeMnaAdaptiveBeGuardLocalizerPolicyV1 {
            time_tolerance,
            max_localization_attempts,
        },
    })
}
fn initial_segment(
    c: &mut TextCursor,
    job: &JobBudgetV1,
    gmres: GmresPolicyV1,
    nonlinear: NativeMnaNonlinearPolicyV1,
    cancel: &AtomicBool,
) -> Parse<(f64, Segment)> {
    c.marker(job, S::Guess, b"[initial-segment]", cancel)?;
    let time = quantity(c, job, S::Guess, "s", cancel)?;
    Ok((time, segment(c, job, S::Guess, gmres, nonlinear, cancel)?))
}
#[allow(clippy::too_many_arguments)]
fn read_rows<'a, 'j>(
    c: &mut TextCursor,
    job: &'j JobBudgetV1,
    count: u64,
    left: &'a Program<'a, 'j>,
    right: &'a Program<'a, 'j>,
    gmres: GmresPolicyV1,
    nonlinear: NativeMnaNonlinearPolicyV1,
    cancel: &AtomicBool,
    fail: &mut Failure,
) -> Run<EventPlanRows<'a, 'j>> {
    c.marker(job, S::Guess, b"[transitions]", cancel)
        .map_err(|e| fail.text(Stage::Rows, e, job))?;
    let mut rows = EventPlanRows::new(job, count, cancel)
        .map_err(|e| fail.ledger(Stage::RowsScratch, e, Some(job)))?;
    for i in 0..count {
        let (ordinal, offset) = c
            .unsigned(job, S::Guess, TokenRole::Count, cancel)
            .map_err(|e| fail.text(Stage::Rows, e, job))?;
        if ordinal != i {
            return Err(fail.text(Stage::Rows, TextError::TextCount { offset }, job));
        }
        let t = c
            .named(job, S::Guess, cancel)
            .map_err(|e| fail.text(Stage::Rows, e, job))?;
        let program = match t.raw() {
            b"L" => left,
            b"R" => right,
            _ => {
                return Err(fail.text(
                    Stage::Rows,
                    TextError::TextSyntax { offset: t.offset },
                    job,
                ));
            }
        };
        let seg = segment(c, job, S::Guess, gmres, nonlinear, cancel)
            .map_err(|e| fail.text(Stage::Rows, e, job))?;
        let row = Row {
            right_program: program,
            plan: NativeMnaAdaptiveBeGuardTransitionPlanV1 {
                event_gmres: gmres,
                event_nonlinear: nonlinear,
                restart_policy: seg.policy,
                restart_guard: seg.guard,
                restart_localization_policy: seg.localization_policy,
            },
        };
        rows.push(row, cancel)
            .map_err(|e| fail.ledger(Stage::Rows, e, Some(job)))?;
    }
    Ok(rows)
}

fn valid(options: Options) -> bool {
    options.slots.jobs == 1 && options.limits.workers == 1 && options.limits.disk_bytes == 0
}
pub fn quote_native_physics_text_event_plan_context_v1(
    options: Options,
) -> R<ResourceContextQuoteV1> {
    if !valid(options) {
        return Err(error(C::InvalidRequest));
    }
    quote_context_with_shell(
        ResourceRequestV1::ExplicitV1(options.limits),
        options.slots,
        NATIVE_PHYSICS_TEXT_EVENT_PLAN_METADATA_SHELL_BYTES_V1,
    )
}
pub fn run_native_physics_text_event_plan_v1(
    path: &Path,
    options: Options,
    consumer: &mut dyn NativePhysicsTextEventPlanConsumerV1,
    cancel: &AtomicBool,
) -> Result<Receipt, RunError> {
    run_with_shell::<NATIVE_PHYSICS_TEXT_EVENT_PLAN_METADATA_SHELL_BYTES_V1>(
        path, options, consumer, cancel,
    )
}
#[inline(never)]
fn run_with_shell<const SHELL: u64>(
    path: &Path,
    options: Options,
    consumer: &mut (impl ScopedConsumer + ?Sized),
    cancel: &AtomicBool,
) -> Result<Receipt, RunError> {
    let mut fail = Failure {
        cause: None,
        evidence: None,
        initial: None,
        local_begin: None,
        summary: None,
        job: None,
    };
    let completed = run_file::<SHELL>(path, options, consumer, cancel, &mut fail).is_ok();
    finish_result(&mut fail, completed)
}

// The one public owning result is constructed only when every nested
// file, numerical, scratch and consumer frame has returned. The success
// snapshot was captured with the real state and scratch still retained.
#[inline(never)]
fn finish_result(fail: &mut Failure, completed: bool) -> Result<Receipt, RunError> {
    if !completed {
        return Err(fail.finish());
    }
    Ok(finish_success(fail))
}

// Shared success materialization; actual live snapshot was already set by
// finish_consumer before file-owned owners and the runner were released.
#[inline(never)]
fn finish_success(fail: &Failure) -> Receipt {
    assert!(fail.cause.is_none(), "successful file has no failure");
    Receipt {
        evidence: fail.evidence.expect("actual file binding"),
        initial: fail.initial.expect("actual Initial"),
        local_begin: fail.local_begin.expect("actual Begin"),
        summary: fail.summary.expect("actual final phase"),
        job: fail.job.expect("actual live success snapshot"),
    }
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn run_file<const SHELL: u64>(
    path: &Path,
    options: Options,
    consumer: &mut (impl ScopedConsumer + ?Sized),
    cancel: &AtomicBool,
    fail: &mut Failure,
) -> Run<()> {
    if !valid(options) {
        return Err(fail.simple(Stage::Options, SimpleCause::InvalidOptions, None));
    }
    let (ctx, mut permit) =
        group_native::create_native_mna_adaptive_be_guard_transition_roster_context_with_shell_v1(
            ResourceRequestV1::ExplicitV1(options.limits),
            options.slots,
            cancel,
            SHELL,
        )
        .map_err(|e| fail.ledger(Stage::Context, e, None))?;
    #[cfg(test)]
    TEST_NATIVE_PHYSICS_EVENT_PLAN_CONTEXT_PROBE.with(|probe| {
        if let Some(probe) = *probe.borrow() {
            probe(&ctx);
        }
    });
    let job = ctx
        .open_job(options.limits, cancel)
        .map_err(|e| fail.ledger(Stage::Context, e, None))?;
    run_ingress(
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
fn run_ingress(
    job: &JobBudgetV1,
    permit: &mut RosterPermit,
    path: &Path,
    input_cap: u64,
    consumer: &mut (impl ScopedConsumer + ?Sized),
    cancel: &AtomicBool,
    fail: &mut Failure,
) -> Run<()> {
    let mut c = open_carrier::<TextCursor>(path, input_cap)
        .map_err(|e| fail.ingress(Stage::Open, e, job))?;
    let h = header(&mut c, job, cancel, fail)?;
    let records = c
        .u64s(job, h.records, S::Topology, h.nodes, cancel)
        .map_err(|e| fail.ingress(Stage::Topology, e, job))?;
    let params = c
        .f64s(
            job,
            h.parameters,
            S::Parameters,
            h.nodes,
            Some(&records),
            None,
            cancel,
        )
        .map_err(|e| fail.ingress(Stage::Parameters, e, job))?;
    let source = job
        .bind_native_mna_source_v1(h.nodes, &records, &params, cancel)
        .map_err(|error| {
            fail.record(
                Stage::Source,
                PlanCause::Ingress {
                    cause: NativePhysicsCauseV1::Source { error },
                },
                Some(job),
            )
        })?;
    let structure = job
        .compile_native_mna_structure_v1(&source, cancel)
        .map_err(|error| {
            fail.record(
                Stage::Structure,
                PlanCause::Ingress {
                    cause: NativePhysicsCauseV1::Source { error },
                },
                Some(job),
            )
        })?;
    if structure.receipt().source.devices != h.devices {
        return Err(fail.simple(Stage::Structure, SimpleCause::Invariant, Some(job)));
    }
    let ordinals = c
        .u64s(job, h.driven, S::Ordinals, h.nodes, cancel)
        .map_err(|e| fail.ingress(Stage::Driven, e, job))?;
    let lk = c
        .f64s_named::<false>(
            job,
            h.left_knots,
            S::Knots,
            b"[left-knots]",
            h.nodes,
            None,
            None,
            cancel,
        )
        .map_err(|e| fail.ingress(Stage::LeftKnots, e, job))?;
    let lv = c
        .f64s_named::<false>(
            job,
            h.left_values,
            S::Table,
            b"[left-amplitudes]",
            h.nodes,
            Some(&records),
            Some(&ordinals),
            cancel,
        )
        .map_err(|e| fail.ingress(Stage::LeftAmplitudes, e, job))?;
    let (left, left_receipt) = job
        .bind_native_mna_drive_program_v1(&structure, &ordinals, &lk, &lv, cancel)
        .map_err(|error| {
            fail.record(
                Stage::LeftDrive,
                PlanCause::Ingress {
                    cause: NativePhysicsCauseV1::Drive { error },
                },
                Some(job),
            )
        })?;
    let rk = c
        .f64s_named::<false>(
            job,
            h.right_knots,
            S::Knots,
            b"[right-knots]",
            h.nodes,
            None,
            None,
            cancel,
        )
        .map_err(|e| fail.ingress(Stage::RightKnots, e, job))?;
    let rv = c
        .f64s_named::<false>(
            job,
            h.right_values,
            S::Table,
            b"[right-amplitudes]",
            h.nodes,
            Some(&records),
            Some(&ordinals),
            cancel,
        )
        .map_err(|e| fail.ingress(Stage::RightAmplitudes, e, job))?;
    let (right, right_receipt) = job
        .bind_native_mna_drive_program_v1(&structure, &ordinals, &rk, &rv, cancel)
        .map_err(|error| {
            fail.record(
                Stage::RightDrive,
                PlanCause::Ingress {
                    cause: NativePhysicsCauseV1::Drive { error },
                },
                Some(job),
            )
        })?;
    let initial_guess = c
        .f64s_named::<false>(
            job,
            h.guess,
            S::Guess,
            b"[initial-guess]",
            h.nodes,
            None,
            None,
            cancel,
        )
        .map_err(|e| fail.ingress(Stage::InitialGuess, e, job))?;
    let event_guess = c
        .f64s_named::<false>(
            job,
            h.guess,
            S::Guess,
            b"[event-guess]",
            h.nodes,
            None,
            None,
            cancel,
        )
        .map_err(|e| fail.ingress(Stage::EventGuess, e, job))?;
    let (gmres, mut nonlinear) = policies(structure.receipt().source.unknowns);
    nonlinear.direction_profile =
        NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement;
    let (initial_time, initial_segment) = initial_segment(&mut c, job, gmres, nonlinear, cancel)
        .map_err(|e| fail.text(Stage::InitialSegment, e, job))?;
    let rows = read_rows(
        &mut c, job, h.rows, &left, &right, gmres, nonlinear, cancel, fail,
    )?;
    c.eof(job, cancel)
        .map_err(|e| fail.text(Stage::End, e, job))?;
    let file_bytes = c.actual;
    drop(c);
    let (roster, roster_receipt) = job
        .bind_native_mna_adaptive_be_guard_transition_roster_v1(
            permit,
            &structure,
            &left,
            rows.as_slice(),
            cancel,
        )
        .map_err(|error| {
            fail.record(
                Stage::RosterBind,
                PlanCause::RosterBind { error },
                Some(job),
            )
        })?;
    let evidence = Evidence {
        file_bytes,
        structure: structure.receipt(),
        left: left_receipt,
        right: right_receipt,
        initial_guess_owner_id: initial_guess.owner_id(),
        event_guess_owner_id: event_guess.owner_id(),
        guess_count: h.guess.words,
        row_requested_bytes: rows.requested_bytes(),
        row_actual_capacity_bytes: rows.actual_capacity_bytes(),
        roster: roster_receipt,
        initial_time_bits: initial_time.to_bits(),
        initial_segment,
    };
    fail.evidence = Some(evidence);
    run_bound(
        job,
        permit,
        &structure,
        &left,
        &roster,
        &initial_guess,
        &event_guess,
        &evidence,
        consumer,
        cancel,
        fail,
    )
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn run_bound<'a, 'j>(
    job: &'j JobBudgetV1,
    permit: &mut RosterPermit,
    structure: &'a NativeMnaStructureV1<'j>,
    left: &'a Program<'a, 'j>,
    roster: &Roster<'a, 'j>,
    initial_guess: &PinnedF64V1<'j>,
    event_guess: &'a PinnedF64V1<'j>,
    evidence: &Evidence,
    consumer: &mut (impl ScopedConsumer + ?Sized),
    cancel: &AtomicBool,
    fail: &mut Failure,
) -> Run<()> {
    let mut session = Session {
        job,
        permit,
        roster,
        runner: None,
        event_guess,
        evidence,
        cancel,
        last_step_error: None,
    };
    prepare_runner(
        job,
        session.permit,
        structure,
        left,
        roster,
        initial_guess,
        evidence,
        cancel,
        fail,
        &mut session.runner,
    )?;
    let stopped = invoke_consumer(&mut session, consumer, fail)?;
    finish_consumer(&mut session, stopped, fail)
}

// Complete the three genuine lower admissions before invoking a consumer.
// No heavy Initial/Begin results or their error temporaries survive the
// real callback frame. The sole owning runner slot is in Session.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn prepare_runner<'r, 'a, 'j>(
    job: &'j JobBudgetV1,
    permit: &mut RosterPermit,
    structure: &'a NativeMnaStructureV1<'j>,
    left: &'a Program<'a, 'j>,
    roster: &'r Roster<'a, 'j>,
    initial_guess: &PinnedF64V1<'j>,
    evidence: &Evidence,
    cancel: &AtomicBool,
    fail: &mut Failure,
    runner_slot: &mut Option<Runner<'r, 'a, 'j>>,
) -> Run<()> {
    let seg = evidence.initial_segment;
    let (initial, receipt) = job
        .accept_native_mna_driven_initial_v1(
            permit
                .transition_mut()
                .endpoint_event_mut()
                .endpoint_mut()
                .adaptive_mut()
                .driven_mut(),
            structure,
            initial_guess,
            left,
            f64::from_bits(evidence.initial_time_bits),
            seg.policy.gmres,
            seg.policy.nonlinear,
            cancel,
        )
        .map_err(|error| fail.record(Stage::Initial, PlanCause::Initial { error }, Some(job)))?;
    fail.initial = Some(receipt);
    let (cursor, local_begin) = job
        .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            permit.transition_mut().endpoint_event_mut().endpoint_mut(),
            structure,
            left,
            initial,
            seg.policy,
            seg.guard,
            seg.localization_policy,
            cancel,
        )
        .map_err(|(_initial, error)| {
            fail.record(Stage::Begin, PlanCause::Begin { error }, Some(job))
        })?;
    fail.local_begin = Some(local_begin);
    let runner = job
        .begin_native_mna_adaptive_be_guard_transition_roster_v1(permit, roster, cursor, cancel)
        .map_err(|(_cursor, error)| {
            fail.record(
                Stage::RosterBegin,
                PlanCause::RosterBegin { error },
                Some(job),
            )
        })?;
    *runner_slot = Some(runner);
    Ok(())
}

#[inline(never)]
fn invoke_consumer(
    session: &mut Session<'_, '_, '_, '_, '_>,
    consumer: &mut (impl ScopedConsumer + ?Sized),
    fail: &mut Failure,
) -> Run<bool> {
    if let Err(error) = check_cancel(session.cancel) {
        return Err(cancel_consumer(session, error, fail));
    }
    Ok(consumer.consume_scoped(session, fail).is_err())
}

#[cold]
#[inline(never)]
fn cancel_consumer(session: &Session<'_, '_, '_, '_, '_>, error: E, fail: &mut Failure) -> Stop {
    fail.summary = Some(session.summary());
    fail.ledger(Stage::Consumer, error, Some(session.job))
}

// No consumer stack is active during construction of the final owning
// receipt or typed Consumer error. Borrow the same one actual session.
#[inline(never)]
fn finish_consumer(
    session: &mut Session<'_, '_, '_, '_, '_>,
    stopped: bool,
    fail: &mut Failure,
) -> Run<()> {
    let summary = session.summary();
    fail.summary = Some(summary);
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
    let job = session
        .job
        .snapshot()
        .map_err(|e| fail.ledger(Stage::Consumer, e, Some(session.job)))?;
    // This is the actual snapshot while the one real session and all
    // file-owned numeric pins and admitted row scratch are still alive.
    // No full success receipt is propagated through the nested frames.
    fail.job = Some(job);
    Ok(())
}

// Price real fixed handles and metadata; the row Vec capacity is separately
// charged as actual scratch, never as a repeated numeric owner.
const INPUT_HANDLES: usize = 2 * size_of::<PinnedU64V1>()
    + 7 * size_of::<PinnedF64V1>()
    + size_of::<NativeMnaSourceV1>()
    + size_of::<NativeMnaStructureV1>()
    + 2 * size_of::<Program>()
    + 2 * size_of::<NativeMnaDriveBindReceiptV1>();
const FILE_OUTER: usize = size_of::<Failure>()
    + size_of::<Options>()
    + size_of::<&Path>()
    + size_of::<&mut dyn NativePhysicsTextEventPlanConsumerV1>()
    + size_of::<&AtomicBool>()
    + size_of::<ResourceContextV1>()
    + size_of::<JobBudgetV1>()
    + size_of::<RosterPermit>();
const BOUND_OUTER: usize = FILE_OUTER
    + INPUT_HANDLES
    + size_of::<Evidence>()
    + size_of::<Roster>()
    + group_native::EVENT_PLAN_ROWS_ROLE;
const SESSION_OUTER: usize =
    BOUND_OUTER + size_of::<Session>() + size_of::<&mut Session>() + size_of::<&mut Failure>();
const PREP_REFS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut RosterPermit>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&Program>()
    + size_of::<&Roster>()
    + size_of::<&PinnedF64V1>()
    + size_of::<&Evidence>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut Failure>()
    + size_of::<&mut Option<Runner>>();
pub const NATIVE_PHYSICS_TEXT_EVENT_PLAN_METADATA_ROLES_V1: [usize; 9] = [
    FILE_OUTER + TEXT_HEADER_ROLE + size_of::<Header>() + size_of::<[u64; 8]>() * 2,
    FILE_OUTER + INPUT_HANDLES + TEXT_INGRESS_ROLE + size_of::<Header>(),
    BOUND_OUTER
        + TEXT_INGRESS_ROLE
        + size_of::<Segment>()
        + size_of::<Row>()
        + size_of::<Token>()
        + size_of::<Parse<Segment>>(),
    BOUND_OUTER + NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_ROSTER_METADATA_SHELL_BYTES_V1 as usize,
    SESSION_OUTER
        + PREP_REFS
        + NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_ROSTER_METADATA_SHELL_BYTES_V1 as usize,
    SESSION_OUTER
        + size_of::<Result<RosterReceipt, ()>>()
        + size_of::<&mut Session>()
        + NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_ROSTER_METADATA_SHELL_BYTES_V1 as usize,
    SESSION_OUTER
        + size_of::<Summary>()
        + size_of::<ResourceJobSnapshotV1>()
        + size_of::<PlanCause>(),
    BOUND_OUTER
        + size_of::<ContextInner>()
        + size_of::<MutexGuard<'static, LedgerState>>()
        + size_of::<PinEntry>()
        + size_of::<OwnerEntry>()
        + size_of::<JobEntry>(),
    FILE_OUTER
        + size_of::<Result<Receipt, RunError>>()
        + size_of::<&mut Failure>()
        + size_of::<bool>(),
];
// Ordinary scoped dispatch carries the same actual fat consumer reference,
// one session reborrow, and one Failure reborrow. No OrdinaryConsumer wrapper,
// runtime shell field, or Initial/Begin copy survives into the old callback.
const ORDINARY_SCOPED_CALLBACK_ROLE: usize =
    BOUND_OUTER + size_of::<Session>() + size_of::<&mut Session>() + size_of::<&Failure>();
pub const NATIVE_PHYSICS_TEXT_EVENT_PLAN_METADATA_SHELL_BYTES_V1: u64 = {
    let m = host_max(NATIVE_PHYSICS_TEXT_EVENT_PLAN_METADATA_ROLES_V1);
    assert!(m as u128 <= u64::MAX as u128);
    assert!(ORDINARY_SCOPED_CALLBACK_ROLE <= SESSION_OUTER);
    assert!(ORDINARY_SCOPED_CALLBACK_ROLE <= m);
    m as u64
};
