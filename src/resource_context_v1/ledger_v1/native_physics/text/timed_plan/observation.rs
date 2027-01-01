//! Schema-6 committed timed-plan observation over the actual Text4 host.
#![allow(clippy::result_large_err)]
use super::*;
mod general_observation;
mod open_observation;
use crate::resource_context_v1::ledger_v1::native_physics::{
    adaptive_observation as shared, observation::Resolved,
};
pub use general_observation::*;
pub use open_observation::{
    NATIVE_PHYSICS_TEXT_OPEN_TIMED_PLAN_OBSERVATION_METADATA_ROLES_V1,
    NATIVE_PHYSICS_TEXT_OPEN_TIMED_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1,
    NativePhysicsTextOpenTimedPlanObservationRunErrorV1,
    NativePhysicsTextOpenTimedPlanObservationRunReceiptV1,
    quote_native_physics_text_open_timed_plan_observation_context_v1,
    run_native_physics_text_open_timed_plan_observation_v1,
};
use shared::{
    StateMeta, bits, counts, disposition_label, optional_bits, optional_owner, optional_work,
    owner, owners, sample_label, timed_acceptance_meta, work,
};

type Selection = NativeMnaDrivenScheduleSelectionReceiptV1;
type RSelection = NativeMnaDrivenTimedEventRosterSelectionV1;
use NativeMnaDrivenTimedEventPullV1 as TP;
type RE = NativeMnaDrivenTimedEventRosterErrorV1;
type TE = NativeMnaDrivenTimedEventErrorV1;
type RC = NativeMnaDrivenTimedEventRosterCauseV1;
type DE = NativeMnaDriveErrorV1;
type SE = NativeMnaDrivenScheduleErrorV1;
type AE = NativeMnaDrivenAcceptanceErrorV1;
type EE = NativeMnaDrivenEventAcceptanceErrorV1;
type LE = NativeMnaDrivenTrajectoryErrorV1;
type Method = NativeMnaEvaluationMethodV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsTextTimedPlanObservationOptionsV1 {
    pub limits: ResourceLimitsV1,
    pub slots: LedgerSlotsV1,
    pub input_bytes: u64,
    pub response_bytes: u64,
    pub selection: NativePhysicsObservationSelectionV2,
}
type O = NativePhysicsTextTimedPlanObservationOptionsV1;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativePhysicsTextTimedPlanObservationProgressV1 {
    pub accepted_prefix: u64,
    pub emitted_prefix: u64,
    pub committed_event_prefix: u64,
    pub emitted_event_prefix: u64,
    pub attempted_pulls: u64,
    pub response_bytes: u64,
    pub flushed_bytes: u64,
    pub current_step_index: Option<u64>,
    pub exhausted: bool,
    pub terminal_confirmed: bool,
    pub header_emitted: bool,
    pub failure_emitted: bool,
    pub footer_emitted: bool,
    pub active_ordinal: Option<u64>,
    pub state_begin_emitted: bool,
    pub observations_emitted: u64,
}
type P = NativePhysicsTextTimedPlanObservationProgressV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsTextTimedPlanObservationFrameV1 {
    Header,
    StateBegin {
        ordinal: u64,
    },
    Observations {
        ordinal: u64,
        start: u64,
        count: u64,
    },
    StateEnd {
        ordinal: u64,
    },
    Failure {
        attempted_ordinal: Option<u64>,
    },
    End,
    LinearProof {
        ordinal: u64,
    },
    LinearFailurePrefix {
        attempted_ordinal: Option<u64>,
    },
    LinearFailureActive {
        attempted_ordinal: Option<u64>,
    },
}
type F = NativePhysicsTextTimedPlanObservationFrameV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsTextTimedPlanObservationStageV1 {
    Options,
    Output,
}
type OS = NativePhysicsTextTimedPlanObservationStageV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsTextTimedPlanObservationCauseV1 {
    InvalidOptions,
    ObserveRange {
        start: u64,
        count: u64,
        unknowns: u64,
    },
    Ledger {
        error: E,
    },
    ResponseLimit {
        need: u64,
        cap: u64,
    },
    OutputIo,
    OutputFormat,
    Invariant,
}
type OC = NativePhysicsTextTimedPlanObservationCauseV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsTextTimedPlanObservationOutputErrorV1 {
    pub stage: OS,
    pub cause: OC,
    pub frame: Option<F>,
}
type OE = NativePhysicsTextTimedPlanObservationOutputErrorV1;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePhysicsTextTimedPlanObservationRunReceiptV1 {
    pub file: Receipt,
    pub progress: P,
}
#[derive(Debug)]
pub struct NativePhysicsTextTimedPlanObservationRunErrorV1 {
    pub file: Option<RunError>,
    pub output: Option<OE>,
    pub progress: P,
}
type RR = Result<
    NativePhysicsTextTimedPlanObservationRunReceiptV1,
    NativePhysicsTextTimedPlanObservationRunErrorV1,
>;
type Out<T> = Result<T, OE>;
const SCOPE: &str = "timed-plan-discrete";

fn output(frame: F, cause: OC) -> OE {
    OE {
        stage: OS::Output,
        cause,
        frame: Some(frame),
    }
}
fn invariant(frame: F) -> OE {
    output(frame, OC::Invariant)
}
fn format(frame: F) -> OE {
    output(frame, OC::OutputFormat)
}
fn ledger(frame: F, error: E) -> OE {
    output(frame, OC::Ledger { error })
}
fn opt(cause: OC) -> OE {
    OE {
        stage: OS::Options,
        cause,
        frame: None,
    }
}
fn add(a: u64, b: u64, frame: F) -> Out<u64> {
    a.checked_add(b).ok_or(invariant(frame))
}
fn valid_observation(o: O) -> bool {
    valid(Options {
        limits: o.limits,
        slots: o.slots,
        input_bytes: o.input_bytes,
    }) && !matches!(
        o.selection,
        NativePhysicsObservationSelectionV2::Range { count: 0, .. }
    )
}
struct Observer<'w> {
    options: O,
    writer: &'w mut dyn Write,
    progress: P,
    failure: Option<OE>,
}
struct Host<'h, 'j, 'w, 'c> {
    observer: &'h mut Observer<'w>,
    job: &'j JobBudgetV1,
    cancel: &'c AtomicBool,
    resolved: Resolved,
}
impl Host<'_, '_, '_, '_> {
    fn begin(&self, frame: F, work: u128) -> Out<()> {
        #[cfg(test)]
        checkpoint(
            TestPoint::NativePhysicsTimedPlanObservationBeforeOutputWork {
                frame,
                work,
                progress: self.observer.progress,
            },
        );
        check_cancel(self.cancel).map_err(|e| ledger(frame, e))?;
        self.job
            .debit_work(work, self.cancel)
            .map_err(|e| ledger(frame, e))?;
        #[cfg(test)]
        checkpoint(
            TestPoint::NativePhysicsTimedPlanObservationAfterOutputWork {
                frame,
                work,
                progress: self.observer.progress,
            },
        );
        check_cancel(self.cancel).map_err(|e| ledger(frame, e))
    }
    fn emit(&mut self, frame: F, line: &Line, next: P) -> Out<()> {
        self.emit_after_flush(frame, line, next, || {})
    }
    fn emit_after_flush(
        &mut self,
        frame: F,
        line: &Line,
        mut next: P,
        success: impl FnOnce(),
    ) -> Out<()> {
        let bytes = line.len as u64;
        let need = add(self.observer.progress.response_bytes, bytes, frame)?;
        next.response_bytes = need;
        next.flushed_bytes = add(self.observer.progress.flushed_bytes, bytes, frame)?;
        if need > self.observer.options.response_bytes {
            return Err(output(
                frame,
                OC::ResponseLimit {
                    need,
                    cap: self.observer.options.response_bytes,
                },
            ));
        }
        self.job
            .debit_payload(bytes, self.cancel)
            .map_err(|e| ledger(frame, e))?;
        self.observer.progress.response_bytes = need;
        #[cfg(test)]
        checkpoint(
            TestPoint::NativePhysicsTimedPlanObservationBeforeOutputWrite {
                frame,
                bytes,
                progress: self.observer.progress,
            },
        );
        check_cancel(self.cancel).map_err(|e| ledger(frame, e))?;
        self.observer
            .writer
            .write_all(line.bytes())
            .and_then(|()| self.observer.writer.flush())
            .map_err(|_| output(frame, OC::OutputIo))?;
        self.observer.progress = next;
        success();
        #[cfg(test)]
        checkpoint(
            TestPoint::NativePhysicsTimedPlanObservationAfterOutputWrite {
                frame,
                bytes,
                progress: self.observer.progress,
            },
        );
        check_cancel(self.cancel).map_err(|e| ledger(frame, e))
    }
    fn line(
        &mut self,
        frame: F,
        tariff: u128,
        next: P,
        encode: impl FnOnce(&mut Line) -> fmt::Result,
    ) -> Out<()> {
        self.begin(frame, tariff)?;
        let mut line = Line::new();
        encode(&mut line).map_err(|_| format(frame))?;
        self.emit(frame, &line, next)
    }
    fn line_after_flush(
        &mut self,
        frame: F,
        tariff: u128,
        next: P,
        encode: impl FnOnce(&mut Line) -> fmt::Result,
        success: impl FnOnce(),
    ) -> Out<()> {
        self.begin(frame, tariff)?;
        let mut line = Line::new();
        encode(&mut line).map_err(|_| format(frame))?;
        self.emit_after_flush(frame, &line, next, success)
    }
}

fn method(m: Method) -> Option<(&'static str, u64)> {
    Some(match m {
        Method::Initial => ("initial", 0),
        Method::BackwardEuler => ("be", 1),
        Method::Bdf2 => ("bdf2", 2),
        Method::Event => ("event", 3),
        _ => return None,
    })
}
fn string(l: &mut Line, v: Option<&str>) -> fmt::Result {
    match v {
        Some(v) => write!(l, "\"{v}\""),
        None => l.write_str("null"),
    }
}
fn schedule_selection(l: &mut Line, selection: Option<&Selection>) -> fmt::Result {
    let Some(s) = selection else {
        return l.write_str("null");
    };
    write!(l, "{{\"ordinal\":{},\"target_time_bits\":", s.ordinal)?;
    bits(l, s.target_time_bits)?;
    write!(l, ",\"method_tag\":{},\"work\":", s.method_tag)?;
    work(l, &s.work)?;
    l.write_str("}")
}
fn roster_selection(l: &mut Line, selection: Option<&RSelection>) -> fmt::Result {
    let Some(s) = selection else {
        return l.write_str("null");
    };
    write!(
        l,
        "{{\"row_index\":{},\"schedule_ordinal\":{},\"right_drive_owner_ids\":",
        s.row_index, s.schedule_ordinal
    )?;
    owners(l, &s.right_program.drive_owner_ids)?;
    l.write_str(",\"work\":")?;
    work(l, &s.work)?;
    l.write_str("}")
}
trait StateWire: Copy {
    const SCHEMA: u8;
    const PROGRAM_SCHEMA: u64;
    const EXTRA_WORK: u128;
    fn validate(self, d: &Desc) -> bool;
    fn append_proof(self, l: &mut Line) -> fmt::Result;
    fn emit_extra(self, _: &mut Host<'_, '_, '_, '_>, _: u64) -> Out<()> {
        Ok(())
    }
}
#[derive(Clone, Copy)]
struct StrictWire;
impl StateWire for StrictWire {
    const SCHEMA: u8 = 6;
    const PROGRAM_SCHEMA: u64 = 2;
    const EXTRA_WORK: u128 = 0;
    fn validate(self, _: &Desc) -> bool {
        true
    }
    fn append_proof(self, _: &mut Line) -> fmt::Result {
        Ok(())
    }
}
const fn schema_fields<const SCHEMA: u8>() -> (u8, &'static str, &'static str) {
    match SCHEMA {
        6 => (6, SCOPE, "NVMNATEXT4"),
        7 => (7, "timed-plan-open-discrete", "NVMNATEXT5"),
        8 => (8, "timed-plan-general-discrete", "NVMNATEXT6"),
        _ => panic!("unknown timed observation schema"),
    }
}
fn header<const SCHEMA: u8>(
    l: &mut Line,
    e: &Evidence,
    d: &Desc,
    r: Resolved,
    append: impl FnOnce(&mut Line) -> fmt::Result,
) -> fmt::Result {
    let s = &e.structure;
    let (schema, scope, format_name) = schema_fields::<SCHEMA>();
    write!(
        l,
        "{{\"schema\":{schema},\"kind\":\"header\",\"scope\":\"{scope}\",\"format\":\"{format_name}\",\"nodes\":{},\"devices\":{},\"unknowns\":{},\"diode_devices\":{},\"source_owner_ids\":",
        s.source.nodes, s.source.devices, s.source.unknowns, r.diode_devices
    )?;
    owners(l, &s.source.source_owner_ids)?;
    l.write_str(",\"structure_owner_ids\":")?;
    owners(l, &s.owner_ids)?;
    l.write_str(",\"branch_kind_owner_id\":")?;
    optional_owner(l, s.branch_kind_owner_id)?;
    l.write_str(",\"schedule_owner_ids\":")?;
    owners(l, &e.schedule.descriptor.owner_ids)?;
    write!(
        l,
        ",\"program_count\":{},\"initial_program_index\":{},\"initial_drive_owner_ids\":",
        e.program_count, e.initial_program_index
    )?;
    owners(l, &e.initial_program.descriptor.drive_owner_ids)?;
    write!(
        l,
        ",\"schedule_count\":{},\"event_rows\":{},\"initial_time_bits\":",
        e.schedule.descriptor.count, e.roster.descriptor.row_count
    )?;
    bits(l, d.state.time_bits)?;
    write!(
        l,
        ",\"observe_start\":{},\"observe_count\":{}",
        r.start, r.count
    )?;
    append(l)?;
    l.write_str("}\n")
}
#[allow(clippy::too_many_arguments)]
fn state_begin<W: StateWire>(
    l: &mut Line,
    d: &Desc,
    m: &StateMeta,
    label: &str,
    older: Option<u64>,
    schedule: &Selection,
    roster: Option<&RSelection>,
    r: Resolved,
    wire: W,
) -> fmt::Result {
    let s = &d.state;
    let schema = W::SCHEMA;
    write!(
        l,
        "{{\"schema\":{schema},\"kind\":\"state_begin\",\"ordinal\":{},\"role\":\"{label}\",\"committed\":true,\"method\":\"{label}\",\"time_bits\":",
        s.step_index
    )?;
    bits(l, s.time_bits)?;
    write!(
        l,
        ",\"time\":{:.17e},\"h_bits\":",
        f64::from_bits(s.time_bits)
    )?;
    optional_bits(l, s.h_bits)?;
    write!(l, ",\"lineage\":{},\"predecessor\":", s.lineage_id)?;
    optional(l, s.predecessor_lineage_id)?;
    l.write_str(",\"older_lineage\":")?;
    optional(l, older)?;
    write!(l, ",\"step_index\":{},\"x_owner_id\":", s.step_index)?;
    owner(l, s.x_owner_id)?;
    write!(
        l,
        ",\"program_schema\":{},\"drive_owner_ids\":",
        d.program.schema_version
    )?;
    owners(l, &d.program.drive_owner_ids)?;
    l.write_str(",\"schedule_selection\":")?;
    schedule_selection(l, Some(schedule))?;
    l.write_str(",\"roster_selection\":")?;
    roster_selection(l, roster)?;
    write!(
        l,
        ",\"observe_start\":{},\"observe_count\":{},\"sample\":\"{}\",\"lower_knot_index\":{},\"upper_knot_index\":{},\"disposition\":\"{}\",\"nonlinear\":",
        r.start,
        r.count,
        sample_label(m.sample),
        m.lower_knot_index,
        m.upper_knot_index,
        disposition_label(m.disposition)
    )?;
    counts(l, m.nonlinear)?;
    write!(
        l,
        ",\"physical_authorized\":{},\"physical\":",
        m.physical_authorized
    )?;
    physical_object(
        l,
        &m.physical,
        r.diode_devices,
        matches!(s.method, Method::Initial | Method::Event),
    )?;
    wire.append_proof(l)?;
    l.write_str("}\n")
}
#[allow(clippy::too_many_arguments)] // Explicit authentic validation inputs.
fn validate_common<W: StateWire>(
    e: &Evidence,
    d: &Desc,
    values: &[f64],
    m: &StateMeta,
    selection: &Selection,
    roster: Option<&RSelection>,
    r: Resolved,
    frame: F,
    wire: W,
) -> Out<&'static str> {
    let s = &e.structure;
    let (label, tag) = method(d.state.method).ok_or(invariant(frame))?;
    if d.state != m.state
        || d.state.source != s.source
        || d.state.structure_owner_ids != s.owner_ids
        || d.state.branch_kind_owner_id != s.branch_kind_owner_id
        || d.program.schema_version != W::PROGRAM_SCHEMA
        || !wire.validate(d)
        || d.program.source != s.source
        || d.program.structure_owner_ids != s.owner_ids
        || d.program.branch_kind_owner_id != s.branch_kind_owner_id
        || values.len() as u128 != u128::from(s.source.unknowns)
        || m.physical.diode.map_or(0, |v| v.device_count) != r.diode_devices
        || selection.owner_ids != e.schedule.descriptor.owner_ids
        || selection.ordinal != d.state.step_index
        || selection.target_time_bits != d.state.time_bits
        || selection.method_tag != tag
        || roster.is_some() != (tag == 3)
        || roster.is_some_and(|x| {
            x.schedule_ordinal != selection.ordinal || x.right_program != d.program
        })
    {
        return Err(invariant(frame));
    }
    Ok(label)
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn state<W: StateWire>(
    host: &mut Host<'_, '_, '_, '_>,
    e: &Evidence,
    d: Desc,
    values: &[f64],
    m: &StateMeta,
    older: Option<u64>,
    schedule: &Selection,
    roster: Option<&RSelection>,
    wire: W,
) -> Out<()> {
    let ordinal = d.state.step_index;
    let frame = F::StateBegin { ordinal };
    let r = host.resolved;
    let label = validate_common(e, &d, values, m, schedule, roster, r, frame, wire)?;
    if host.observer.progress.active_ordinal.is_some()
        || host.observer.progress.emitted_prefix != ordinal
    {
        return Err(invariant(frame));
    }
    let mut next = host.observer.progress;
    next.active_ordinal = Some(ordinal);
    next.state_begin_emitted = true;
    next.observations_emitted = 0;
    let tariff = 256
        + W::EXTRA_WORK
        + if r.diode_devices != 0 { 64 } else { 0 }
        + if d.state.method == Method::Event {
            64
        } else {
            0
        };
    host.line(frame, tariff, next, |l| {
        state_begin(l, &d, m, label, older, schedule, roster, r, wire)
    })?;
    wire.emit_extra(host, ordinal)?;
    while host.observer.progress.observations_emitted < r.count {
        let count = (r.count - host.observer.progress.observations_emitted).min(32);
        let start = add(r.start, host.observer.progress.observations_emitted, frame)?;
        let f = F::Observations {
            ordinal,
            start,
            count,
        };
        host.begin(f, 128 + 8 * u128::from(count))?;
        let a = usize::try_from(start).map_err(|_| invariant(f))?;
        let b = usize::try_from(add(start, count, f)?).map_err(|_| invariant(f))?;
        let selected = values.get(a..b).ok_or(invariant(f))?;
        let mut l = Line::new();
        observation_prefix(&mut l, W::SCHEMA, ordinal, start, count).map_err(|_| format(f))?;
        #[allow(clippy::needless_range_loop)]
        for i in 0..selected.len() {
            let index = add(start, i as u64, f)?;
            #[cfg(test)]
            checkpoint(TestPoint::NativePhysicsTimedPlanObservationBeforeRead { ordinal, index });
            check_cancel(host.cancel).map_err(|e| ledger(f, e))?;
            let value = selected[i];
            #[cfg(test)]
            checkpoint(TestPoint::NativePhysicsTimedPlanObservationRead {
                ordinal,
                index,
                bits: value.to_bits(),
            });
            check_cancel(host.cancel).map_err(|e| ledger(f, e))?;
            observation_value(&mut l, index, r.nodes, value, i == 0).map_err(|_| format(f))?;
        }
        l.write_str("]}\n").map_err(|_| format(f))?;
        let mut next = host.observer.progress;
        next.observations_emitted = add(next.observations_emitted, count, f)?;
        host.emit(f, &l, next)?;
    }
    let f = F::StateEnd { ordinal };
    let mut next = host.observer.progress;
    next.emitted_prefix = add(next.emitted_prefix, 1, f)?;
    if d.state.method == Method::Event {
        next.emitted_event_prefix = add(next.emitted_event_prefix, 1, f)?;
    }
    next.active_ordinal = None;
    next.state_begin_emitted = false;
    next.observations_emitted = 0;
    host.line(f, 128, next, |l| {
        writeln!(
            l,
            "{{\"schema\":{},\"kind\":\"state_end\",\"ordinal\":{ordinal},\"observe_count\":{}}}",
            W::SCHEMA,
            r.count
        )
    })
}

#[derive(Clone, Copy)]
enum Code {
    Roster(NativeMnaDrivenTimedEventRosterCodeV1),
    Schedule(NativeMnaDrivenScheduleCodeV1),
    Drive(NativeMnaDriveCodeV1),
    Timed(NativeMnaDrivenTimedEventInputCodeV1),
}
fn input_code(l: &mut Line, code: Option<Code>) -> fmt::Result {
    match code {
        Some(Code::Roster(c)) => write!(l, "\"{c:?}\""),
        Some(Code::Schedule(c)) => write!(l, "\"{c:?}\""),
        Some(Code::Drive(c)) => write!(l, "\"{c:?}\""),
        Some(Code::Timed(c)) => write!(l, "\"{c:?}\""),
        None => l.write_str("null"),
    }
}
fn schedule_stage(s: NativeMnaDrivenScheduleStageV1) -> &'static str {
    use NativeMnaDrivenScheduleStageV1 as S;
    match s {
        S::Entry => "entry",
        S::Bind => "bind",
        S::Metadata => "metadata",
        S::Scan => "scan",
        S::Select => "select",
        S::Seal => "seal",
    }
}
fn drive_stage(s: NativeMnaDriveStageV1) -> &'static str {
    use NativeMnaDriveStageV1 as S;
    match s {
        S::Entry => "entry",
        S::Bind => "bind",
        S::Metadata => "metadata",
        S::Ordinals => "ordinals",
        S::Times => "times",
        S::Values => "values",
        S::TimeValidation => "time_validation",
        S::Lookup => "lookup",
        S::Row => "row",
        S::Bracket => "bracket",
        S::NextKnot => "next_knot",
    }
}
fn acceptance_stage(s: NativeMnaDrivenAcceptanceStageV1) -> &'static str {
    use NativeMnaDrivenAcceptanceStageV1 as S;
    match s {
        S::Entry => "entry",
        S::Bind => "bind",
        S::ValidateTime => "validate_time",
        S::Sample => "sample",
        S::Evaluate => "evaluate",
        S::Solve => "solve",
        S::Physical => "physical",
        S::Repin => "repin",
        S::Publish => "publish",
    }
}
struct FailureMeta<'a> {
    class: &'static str,
    cause: &'static str,
    code: Option<Code>,
    lower_stage: Option<&'static str>,
    schedule: Option<&'a Selection>,
    roster: Option<&'a RSelection>,
    lookup: Option<&'a WorkPrepayReceiptV1>,
    schedule_error: Option<&'a SE>,
}
impl<'a> FailureMeta<'a> {
    fn new(class: &'static str) -> Self {
        Self {
            class,
            cause: "invariant",
            code: None,
            lower_stage: None,
            schedule: None,
            roster: None,
            lookup: None,
            schedule_error: None,
        }
    }
    fn schedule_cause(&mut self, e: &'a SE, categorical: bool) {
        use NativeMnaDrivenScheduleCauseV1 as C;
        self.schedule_error = Some(e);
        self.lower_stage = Some(schedule_stage(e.stage));
        let (cause, code) = match &e.cause {
            C::Ledger { .. } => ("ledger", None),
            C::WrongPermitContext => ("wrong_permit_context", None),
            C::Input { code, .. } => ("input", Some(Code::Schedule(*code))),
            C::Invariant => ("invariant", None),
        };
        self.cause = if categorical { "schedule" } else { cause };
        self.code = code;
    }
    fn drive_cause(&mut self, e: &DE, categorical: bool) {
        use NativeMnaDriveCauseV1 as C;
        self.lower_stage = Some(drive_stage(e.stage));
        let (cause, code) = match &e.cause {
            C::Ledger { .. } => ("ledger", None),
            C::Input { code, .. } => ("input", Some(Code::Drive(*code))),
            C::Invariant => ("invariant", None),
        };
        if !categorical {
            self.cause = cause;
        }
        self.code = code;
    }
    fn roster_cause(&mut self, cause: &'a RC) {
        match cause {
            RC::Ledger { .. } => self.cause = "ledger",
            RC::Schedule { error } => self.schedule_cause(error, true),
            RC::Drive { error } => {
                self.cause = "drive";
                self.drive_cause(error, true);
            }
            RC::Input { code } => {
                self.cause = "input";
                self.code = Some(Code::Roster(*code));
            }
        }
    }
    fn acceptance(&mut self, e: &AE) {
        self.lower_stage = Some(acceptance_stage(e.stage()));
        self.cause = match e {
            AE::Acceptance { .. } => "acceptance",
            AE::Program { .. } => "program",
            AE::Sample { .. } => "sample",
        };
        match e {
            AE::Program { error } => self.drive_cause(error, true),
            AE::Sample {
                error: NativeMnaDrivePwlErrorV1::Drive(error),
                ..
            } => self.drive_cause(error, true),
            _ => {}
        }
    }
    fn from_error(e: &'a RE) -> Self {
        match e {
            RE::Auth { cause } => {
                let mut m = Self::new("auth");
                m.roster_cause(cause);
                m
            }
            RE::Select {
                schedule_selection,
                active_work,
                cause,
            } => {
                let mut m = Self::new("roster_select");
                m.schedule = Some(schedule_selection);
                m.lookup = active_work.as_ref();
                m.roster_cause(cause);
                m
            }
            RE::Timed { selection, error } => {
                let mut m = match error {
                    TE::Schedule { error } => {
                        let mut m = Self::new("schedule");
                        m.schedule_cause(error, false);
                        m
                    }
                    TE::Program { error } => {
                        let mut m = Self::new("program");
                        m.drive_cause(error, false);
                        m
                    }
                    TE::Initial { selection, error } => {
                        let mut m = Self::new("initial");
                        m.schedule = Some(selection);
                        m.acceptance(error);
                        m
                    }
                    TE::Input { selection, code } => {
                        let mut m = Self::new("input");
                        m.schedule = selection.as_ref();
                        m.cause = "input";
                        m.code = Some(Code::Timed(*code));
                        m
                    }
                    TE::Advance { selection, error } => {
                        let mut m = Self::new("advance");
                        m.schedule = Some(selection);
                        match error {
                            LE::MissingHistory => m.cause = "missing_history",
                            LE::Lower { error, .. } => m.acceptance(error),
                        }
                        m
                    }
                    TE::Event { selection, error } => {
                        let mut m = Self::new("event");
                        m.schedule = Some(selection);
                        match error {
                            EE::OldProgram { error } => {
                                m.cause = "old_program";
                                m.drive_cause(error, true);
                            }
                            EE::RightProgram { error } => {
                                m.cause = "right_program";
                                m.drive_cause(error, true);
                            }
                            EE::Lower { error } => m.acceptance(error),
                        }
                        m
                    }
                };
                m.roster = selection.as_ref();
                m
            }
        }
    }
}
fn schedule_error_line(l: &mut Line, error: Option<&SE>) -> fmt::Result {
    let Some(e) = error else {
        return l.write_str("null");
    };
    l.write_str("{\"ordinal\":")?;
    optional(l, e.ordinal)?;
    l.write_str(",\"target_time_bits\":")?;
    optional_bits(l, e.target_time_bits)?;
    l.write_str(",\"method_tag\":")?;
    optional(l, e.method_tag)?;
    l.write_str(",\"metadata_work\":")?;
    optional_work(l, e.metadata_work.as_ref())?;
    l.write_str(",\"active_work\":")?;
    optional_work(l, e.active_work.as_ref())?;
    l.write_str("}")
}
trait FailureWire {
    const SCHEMA: u8;
    fn append_diagnostic(self, l: &mut Line) -> fmt::Result;
}
impl FailureWire for StrictWire {
    const SCHEMA: u8 = 6;
    fn append_diagnostic(self, _: &mut Line) -> fmt::Result {
        Ok(())
    }
}
fn failure_line<W: FailureWire>(
    l: &mut Line,
    attempted: Option<u64>,
    current: u64,
    m: &FailureMeta<'_>,
    wire: W,
) -> fmt::Result {
    write!(
        l,
        "{{\"schema\":{},\"kind\":\"failure\",\"attempted_ordinal\":",
        W::SCHEMA
    )?;
    optional(l, attempted)?;
    write!(
        l,
        ",\"current_step_index\":{current},\"class\":\"{}\",\"cause\":\"{}\",\"code\":",
        m.class, m.cause
    )?;
    input_code(l, m.code)?;
    l.write_str(",\"lower_stage\":")?;
    string(l, m.lower_stage)?;
    l.write_str(",\"schedule_selection\":")?;
    schedule_selection(l, m.schedule)?;
    l.write_str(",\"roster_selection\":")?;
    roster_selection(l, m.roster)?;
    l.write_str(",\"lookup_active_work\":")?;
    optional_work(l, m.lookup)?;
    l.write_str(",\"schedule_error\":")?;
    schedule_error_line(l, m.schedule_error)?;
    wire.append_diagnostic(l)?;
    l.write_str("}\n")
}
#[inline(never)]
fn emit_failure(
    host: &mut Host<'_, '_, '_, '_>,
    session: &Session<'_, '_, '_, '_, '_>,
    attempted: Option<u64>,
) -> Out<()> {
    let f = F::Failure {
        attempted_ordinal: attempted,
    };
    let e = session.last_step_error.as_ref().ok_or(invariant(f))?;
    let meta = FailureMeta::from_error(e);
    let mut next = host.observer.progress;
    if next.active_ordinal.is_some()
        || next.accepted_prefix != next.emitted_prefix
        || next.failure_emitted
    {
        return Err(invariant(f));
    }
    next.failure_emitted = true;
    let current = session.runner().current_descriptor().state.step_index;
    host.line(f, 256, next, |l| {
        failure_line(l, attempted, current, &meta, StrictWire)
    })
}
fn end_line<const SCHEMA: u8>(
    l: &mut Line,
    p: P,
    j: ResourceJobSnapshotV1,
    d: Desc,
    failed: bool,
) -> fmt::Result {
    let (schema, scope, _) = schema_fields::<SCHEMA>();
    let outcome = if failed { "error" } else { "complete" };
    writeln!(
        l,
        "{{\"schema\":{schema},\"kind\":\"end\",\"scope\":\"{scope}\",\"outcome\":\"{outcome}\",\"complete\":{},\"exhausted\":{},\"terminal_confirmed\":{},\"last_step_index\":{},\"accepted_prefix\":{},\"emitted_prefix\":{},\"committed_event_prefix\":{},\"emitted_event_prefix\":{},\"attempted_pulls\":{},\"failure_emitted\":{},\"response_before_end\":{},\"flushed_before_end\":{},\"work_spent\":{},\"payload_before_end\":{},\"peak_resident_bytes\":{},\"time_bits\":\"{:016x}\",\"lte\":false,\"verified_external\":false}}",
        !failed,
        p.exhausted,
        p.terminal_confirmed,
        d.state.step_index,
        p.accepted_prefix,
        p.emitted_prefix,
        p.committed_event_prefix,
        p.emitted_event_prefix,
        p.attempted_pulls,
        p.failure_emitted,
        p.response_bytes,
        p.flushed_bytes,
        j.work_spent,
        j.payload_spent,
        j.peak_resident_bytes,
        d.state.time_bits
    )
}
#[inline(never)]
fn footer<const SCHEMA: u8>(
    host: &mut Host<'_, '_, '_, '_>,
    current: Desc,
    failed: bool,
) -> Out<()> {
    let p = host.observer.progress;
    let f = F::End;
    if p.active_ordinal.is_some()
        || p.accepted_prefix != p.emitted_prefix
        || p.committed_event_prefix != p.emitted_event_prefix
        || p.failure_emitted != failed
        || (!failed && (!p.exhausted || !p.terminal_confirmed))
    {
        return Err(invariant(f));
    }
    host.begin(f, 192)?;
    let j = host.job.snapshot().map_err(|e| ledger(f, e))?;
    let mut l = Line::new();
    end_line::<SCHEMA>(&mut l, p, j, current, failed).map_err(|_| format(f))?;
    let mut next = p;
    next.footer_emitted = true;
    host.emit(f, &l, next)
}

#[inline(never)]
fn initial_group(
    host: &mut Host<'_, '_, '_, '_>,
    session: &Session<'_, '_, '_, '_, '_>,
    initial: &InitialReceipt,
) -> Out<()> {
    let d = session.runner().current_descriptor();
    let e = session.evidence();
    if d.state.step_index != 0
        || d.state.time_bits != e.schedule.descriptor.first_time_bits
        || d.program != e.initial_program.descriptor
        || d.state.method != Method::Initial
    {
        return Err(invariant(F::Header));
    }
    let m = timed_acceptance_meta(d, &initial.acceptance).ok_or(invariant(F::Header))?;
    validate_common(
        e,
        &d,
        session.runner().current_as_slice(),
        &m,
        &initial.selection,
        None,
        host.resolved,
        F::Header,
        StrictWire,
    )?;
    let mut next = host.observer.progress;
    next.header_emitted = true;
    let r = host.resolved;
    host.line(F::Header, 256, next, |l| {
        header::<6>(l, e, &d, r, |_| Ok(()))
    })?;
    state(
        host,
        e,
        d,
        session.runner().current_as_slice(),
        &m,
        None,
        &initial.selection,
        None,
        StrictWire,
    )
}

#[inline(never)]
fn advanced_group(
    host: &mut Host<'_, '_, '_, '_>,
    session: &Session<'_, '_, '_, '_, '_>,
    before: Desc,
    older_before: Option<Desc>,
    pull: &Pull<'_>,
) -> Out<()> {
    let d = session.runner().current_descriptor();
    let f = F::StateBegin {
        ordinal: d.state.step_index,
    };
    // Publication is already real. Record progress before validation or
    // any output tariff. A malformed receipt must not erase actual commit.
    let p = &mut host.observer.progress;
    p.accepted_prefix = add(d.state.step_index, 1, f)?;
    p.current_step_index = Some(d.state.step_index);
    p.exhausted = p.accepted_prefix == session.evidence().schedule.descriptor.count;
    if d.state.method == Method::Event {
        p.committed_event_prefix = add(p.committed_event_prefix, 1, f)?;
    }
    if before.state.step_index.checked_add(1) != Some(d.state.step_index)
        || d.state.predecessor_lineage_id != Some(before.state.lineage_id)
        || before.state.lineage_id >= d.state.lineage_id
    {
        return Err(invariant(f));
    }
    let (selection, acceptance, older) = match &pull.outcome {
        TP::Advanced { selection, advance } => {
            if pull.selection.is_some()
                || d.program != before.program
                || f64::from_bits(d.state.time_bits) <= f64::from_bits(before.state.time_bits)
                || session.runner().older_descriptor() != Some(before)
                || advance.retired.as_ref().map(|v| v.descriptor()) != older_before
            {
                return Err(invariant(f));
            }
            match &advance.receipt {
                NativeMnaDrivenTrajectoryStepReceiptV1::BackwardEuler(r) => {
                    if d.state.method != Method::BackwardEuler {
                        return Err(invariant(f));
                    }
                    (selection, r, None)
                }
                NativeMnaDrivenTrajectoryStepReceiptV1::Bdf2(r) => {
                    if d.state.method != Method::Bdf2
                        || r.previous_lineage_id != before.state.lineage_id
                        || older_before.map(|v| v.state.lineage_id) != Some(r.older_lineage_id)
                    {
                        return Err(invariant(f));
                    }
                    (selection, &r.acceptance, Some(r.older_lineage_id))
                }
            }
        }
        TP::Event {
            selection,
            acceptance,
            previous,
            retired,
        } => {
            if d.state.method != Method::Event
                || d.state.time_bits != before.state.time_bits
                || acceptance.previous_program != before.program
                || d.program.drive_owner_ids == before.program.drive_owner_ids
                || previous.descriptor() != before
                || retired.as_ref().map(|v| v.descriptor()) != older_before
                || session.runner().older_descriptor().is_some()
                || pull.selection.is_none()
            {
                return Err(invariant(f));
            }
            (selection, &acceptance.acceptance, None)
        }
        TP::Finished { .. } => return Err(invariant(f)),
    };
    let m = timed_acceptance_meta(d, acceptance).ok_or(invariant(f))?;
    state(
        host,
        session.evidence(),
        d,
        session.runner().current_as_slice(),
        &m,
        older,
        selection,
        pull.selection.as_ref(),
        StrictWire,
    )
}
impl ScopedConsumer for Observer<'_> {
    fn consume_scoped(
        &mut self,
        session: &mut Session<'_, '_, '_, '_, '_>,
        fail: &Failure,
    ) -> Result<(), NativePhysicsTextTimedPlanConsumerStopV1> {
        let initial = fail.initial.as_ref().expect("actual Initial");
        match self.consume_actual(session, initial) {
            Ok(false) => Ok(()),
            Ok(true) => Err(NativePhysicsTextTimedPlanConsumerStopV1),
            Err(e) => {
                self.failure = Some(e);
                Err(NativePhysicsTextTimedPlanConsumerStopV1)
            }
        }
    }
}
trait ObservationLane<'j, 'c> {
    type Initial;
    type Pull;
    fn live_job(&self) -> &'j JobBudgetV1;
    fn live_cancel(&self) -> &'c AtomicBool;
    fn evidence(&self) -> &Evidence;
    fn current(&self) -> Desc;
    fn older(&self) -> Option<Desc>;
    fn confirmed(&self) -> bool;
    fn active_matches(&self, _: &NativeMnaDriveProgramDescriptorV1) -> bool {
        true
    }
    fn diode_devices(initial: &Self::Initial) -> u64;
    fn step_lane(&mut self) -> Result<Self::Pull, ()>;
    fn finished(pull: &Self::Pull) -> Option<(u64, bool)>;
    fn emit_initial(&self, host: &mut Host<'_, '_, '_, '_>, initial: &Self::Initial) -> Out<()>;
    fn emit_advanced(
        &self,
        host: &mut Host<'_, '_, '_, '_>,
        before: Desc,
        older: Option<Desc>,
        pull: &Self::Pull,
    ) -> Out<()>;
    fn emit_lane_failure(&self, host: &mut Host<'_, '_, '_, '_>, attempted: Option<u64>)
    -> Out<()>;
    fn emit_footer(&self, host: &mut Host<'_, '_, '_, '_>, failed: bool) -> Out<()>;
}
impl<'s, 'r, 'a, 'j, 'c> ObservationLane<'j, 'c> for Session<'s, 'r, 'a, 'j, 'c> {
    type Initial = InitialReceipt;
    type Pull = Pull<'j>;
    fn live_job(&self) -> &'j JobBudgetV1 {
        self.job
    }
    fn live_cancel(&self) -> &'c AtomicBool {
        self.cancel
    }
    fn evidence(&self) -> &Evidence {
        Session::evidence(self)
    }
    fn current(&self) -> Desc {
        self.runner().current_descriptor()
    }
    fn older(&self) -> Option<Desc> {
        self.runner().older_descriptor()
    }
    fn confirmed(&self) -> bool {
        self.terminal_confirmed
    }
    fn diode_devices(i: &Self::Initial) -> u64 {
        i.acceptance
            .acceptance
            .physical
            .physical
            .diode
            .map_or(0, |d| d.device_count)
    }
    fn step_lane(&mut self) -> Result<Self::Pull, ()> {
        self.step_actual()
    }
    fn finished(p: &Self::Pull) -> Option<(u64, bool)> {
        match &p.outcome {
            TP::Finished { last_step_index } => Some((*last_step_index, p.selection.is_some())),
            _ => None,
        }
    }
    fn emit_initial(&self, h: &mut Host<'_, '_, '_, '_>, i: &Self::Initial) -> Out<()> {
        initial_group(h, self, i)
    }
    fn emit_advanced(
        &self,
        h: &mut Host<'_, '_, '_, '_>,
        b: Desc,
        o: Option<Desc>,
        p: &Self::Pull,
    ) -> Out<()> {
        advanced_group(h, self, b, o, p)
    }
    fn emit_lane_failure(&self, h: &mut Host<'_, '_, '_, '_>, a: Option<u64>) -> Out<()> {
        emit_failure(h, self, a)
    }
    fn emit_footer(&self, h: &mut Host<'_, '_, '_, '_>, f: bool) -> Out<()> {
        footer::<6>(h, self.current(), f)
    }
}
impl Observer<'_> {
    #[inline]
    fn consume_actual(
        &mut self,
        session: &mut Session<'_, '_, '_, '_, '_>,
        initial: &InitialReceipt,
    ) -> Out<bool> {
        self.consume_actual_profile(session, initial)
    }
}
impl Observer<'_> {
    #[inline(never)]
    fn consume_actual_profile<'j, 'c, L: ObservationLane<'j, 'c>>(
        &mut self,
        session: &mut L,
        initial: &L::Initial,
    ) -> Out<bool> {
        self.progress.accepted_prefix = 1;
        self.progress.current_step_index = Some(0);
        self.progress.exhausted = session.evidence().schedule.descriptor.count == 1;
        let source = session.evidence().structure.source;
        let (start, count) = match self.options.selection {
            NativePhysicsObservationSelectionV2::All => (0, source.unknowns),
            NativePhysicsObservationSelectionV2::Range { start, count } => (start, count),
        };
        if count == 0 || start.checked_add(count).is_none_or(|n| n > source.unknowns) {
            return Err(opt(OC::ObserveRange {
                start,
                count,
                unknowns: source.unknowns,
            }));
        }
        let diode_devices = L::diode_devices(initial);
        if diode_devices > source.devices {
            return Err(invariant(F::Header));
        }
        let resolved = Resolved {
            start,
            count,
            nodes: source.nodes,
            diode_devices,
        };
        let mut host = Host {
            observer: self,
            job: session.live_job(),
            cancel: session.live_cancel(),
            resolved,
        };
        session.emit_initial(&mut host, initial)?;
        loop {
            let before = session.current();
            let older = session.older();
            let next = before
                .state
                .step_index
                .checked_add(1)
                .ok_or(invariant(F::End))?;
            let attempted = (next < session.evidence().schedule.descriptor.count).then_some(next);
            let p = &mut host.observer.progress;
            p.attempted_pulls = add(
                p.attempted_pulls,
                1,
                F::Failure {
                    attempted_ordinal: attempted,
                },
            )?;
            match session.step_lane() {
                Ok(pull) => {
                    if let Some((last_step_index, has_row)) = L::finished(&pull) {
                        if attempted.is_some()
                            || last_step_index != before.state.step_index
                            || has_row
                            || session.current() != before
                            || session.older() != older
                            || !session.confirmed()
                            || !session.active_matches(&before.program)
                        {
                            return Err(invariant(F::End));
                        }
                        host.observer.progress.terminal_confirmed = true;
                        host.observer.progress.exhausted = true;
                        return session.emit_footer(&mut host, false).map(|()| false);
                    }
                    session.emit_advanced(&mut host, before, older, &pull)?;
                }
                Err(()) => {
                    if session.current() != before
                        || session.older() != older
                        || !session.active_matches(&before.program)
                    {
                        return Err(invariant(F::Failure {
                            attempted_ordinal: attempted,
                        }));
                    }
                    session.emit_lane_failure(&mut host, attempted)?;
                    return session.emit_footer(&mut host, true).map(|()| true);
                }
            }
        }
    }
}

pub fn quote_native_physics_text_timed_plan_observation_context_v1(
    options: O,
) -> R<ResourceContextQuoteV1> {
    if !valid_observation(options) {
        return Err(error(C::InvalidRequest));
    }
    quote_context_with_shell(
        ResourceRequestV1::ExplicitV1(options.limits),
        options.slots,
        NATIVE_PHYSICS_TEXT_TIMED_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1,
    )
}
#[cold]
#[inline(never)]
fn invalid_options() -> RR {
    Err(NativePhysicsTextTimedPlanObservationRunErrorV1 {
        file: None,
        output: Some(opt(OC::InvalidOptions)),
        progress: P::default(),
    })
}
#[inline(never)]
fn complete_result(observer: &Observer<'_>, fail: &mut Failure, completed: bool) -> RR {
    let mut p = observer.progress;
    if p.accepted_prefix == 0 && fail.initial.is_some() {
        p.accepted_prefix = 1;
        p.current_step_index = Some(0);
        if let Some(s) = fail.summary.as_ref() {
            p.exhausted = s.exhausted;
        }
    }
    if completed {
        let file = finish(fail, true).expect("actual successful file");
        return Ok(NativePhysicsTextTimedPlanObservationRunReceiptV1 { file, progress: p });
    }
    Err(NativePhysicsTextTimedPlanObservationRunErrorV1 {
        file: Some(fail.finish()),
        output: observer.failure,
        progress: p,
    })
}
pub fn run_native_physics_text_timed_plan_observation_v1(
    path: &Path,
    options: O,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> RR {
    if !valid_observation(options) {
        return invalid_options();
    }
    let mut observer = Observer {
        options,
        writer,
        progress: P::default(),
        failure: None,
    };
    let mut fail = Failure::default();
    let completed = run_file::<NATIVE_PHYSICS_TEXT_TIMED_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1>(
        path,
        Options {
            limits: options.limits,
            slots: options.slots,
            input_bytes: options.input_bytes,
        },
        &mut observer,
        cancel,
        &mut fail,
    )
    .is_ok();
    complete_result(&observer, &mut fail, completed)
}

const OBSERVER_ROLE: usize =
    size_of::<Observer>() + size_of::<&mut Observer>() + size_of::<&Failure>();
const OUTPUT_ROLE: usize = size_of::<Host>()
    + size_of::<Line>()
    + size_of::<[P; 2]>()
    + size_of::<StateMeta>()
    + size_of::<[Desc; 2]>()
    + size_of::<Option<Desc>>()
    + size_of::<&[f64]>()
    + size_of::<[u64; 4]>()
    + size_of::<f64>()
    + size_of::<&Selection>()
    + size_of::<Option<&RSelection>>()
    + size_of::<FailureMeta>()
    + size_of::<OE>()
    + size_of::<std::io::Result<()>>();
pub const NATIVE_PHYSICS_TEXT_TIMED_PLAN_OBSERVATION_METADATA_ROLES_V1: [usize; 4] = [
    NATIVE_PHYSICS_TEXT_TIMED_PLAN_METADATA_SHELL_BYTES_V1 as usize + OBSERVER_ROLE,
    SESSION_OUTER
        + OBSERVER_ROLE
        + size_of::<Result<Pull, ()>>()
        + size_of::<Host>()
        + size_of::<Desc>()
        + size_of::<Option<Desc>>()
        + NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1 as usize,
    SESSION_OUTER + OBSERVER_ROLE + size_of::<Pull>() + OUTPUT_ROLE,
    FILE_OUTER + OBSERVER_ROLE + size_of::<RR>() + size_of::<&mut Failure>() + size_of::<bool>(),
];
pub const NATIVE_PHYSICS_TEXT_TIMED_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1: u64 = {
    let n = host_max(NATIVE_PHYSICS_TEXT_TIMED_PLAN_OBSERVATION_METADATA_ROLES_V1);
    assert!(n as u128 <= u64::MAX as u128);
    n as u64
};
