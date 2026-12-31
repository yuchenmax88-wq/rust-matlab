//! Bounded schema-5 writer, over the real scoped text-plan session.
#![allow(clippy::result_large_err)]
use super::*;
use crate::resource_context_v1::ledger_v1::native_physics::{
    adaptive_observation as shared, observation::Resolved,
};
use shared::{
    StateMeta, bits, counts, disposition_label, optional_bits, optional_owner, optional_work,
    owner, owners, sample_label, work,
};
type RS = RosterStatus;
type StepOutcome = NativeMnaAdaptiveBeGuardTransitionRosterStepOutcomeV1;
type StepCause = NativeMnaAdaptiveBeGuardTransitionRosterStepCauseV1;
type COutcome = NativeMnaAdaptiveBeControllerOutcomeV1;
type CCode = NativeMnaAdaptiveBeControllerCodeV1;
type ES = NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1;
type Bracket = NativeMnaAdaptiveBeGuardLocalizerBracketV1;
type Crossing = NativeMnaAdaptiveBeGuardCrossingV1;
type Work = WorkPrepayReceiptV1;
type Trial = NativeMnaAdaptiveBeTrialReceiptV1;
type EventReceipt = NativeMnaAdaptiveBeGuardEndpointEventReceiptV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsTextEventPlanObservationOptionsV1 {
    pub limits: ResourceLimitsV1,
    pub slots: LedgerSlotsV1,
    pub input_bytes: u64,
    pub response_bytes: u64,
    pub selection: NativePhysicsObservationSelectionV2,
}
type O = NativePhysicsTextEventPlanObservationOptionsV1;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativePhysicsTextEventPlanObservationProgressV1 {
    pub accepted_prefix: u64,
    pub retained_prefix: u64,
    pub emitted_accepted_prefix: u64,
    pub emitted_retained_prefix: u64,
    pub emitted_prefix: u64,
    pub completed_actions: u64,
    pub emitted_actions: u64,
    pub committed_event_prefix: u64,
    pub committed_begin_prefix: u64,
    pub emitted_event_prefix: u64,
    pub emitted_begin_prefix: u64,
    pub response_bytes: u64,
    pub flushed_bytes: u64,
    pub status: Option<RS>,
    pub next_ordinal: u64,
    pub header_emitted: bool,
    pub footer_emitted: bool,
    pub active_action: Option<u64>,
    pub active_ordinal: Option<u64>,
    pub state_begin_emitted: bool,
    pub observations_emitted: u64,
}
type P = NativePhysicsTextEventPlanObservationProgressV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsTextEventPlanObservationFrameV1 {
    Header,
    Action {
        action: u64,
    },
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
    End,
}
type F = NativePhysicsTextEventPlanObservationFrameV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsTextEventPlanObservationStageV1 {
    Options,
    Output,
}
type OS = NativePhysicsTextEventPlanObservationStageV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsTextEventPlanObservationCauseV1 {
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
type Caus = NativePhysicsTextEventPlanObservationCauseV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsTextEventPlanObservationOutputErrorV1 {
    pub stage: OS,
    pub cause: Caus,
    pub frame: Option<F>,
}
type OE = NativePhysicsTextEventPlanObservationOutputErrorV1;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePhysicsTextEventPlanObservationRunReceiptV1 {
    pub file: Receipt,
    pub progress: P,
}
#[derive(Debug)]
pub struct NativePhysicsTextEventPlanObservationRunErrorV1 {
    pub file: Option<RunError>,
    pub output: Option<OE>,
    pub progress: P,
}
type ResultRun = Result<
    NativePhysicsTextEventPlanObservationRunReceiptV1,
    NativePhysicsTextEventPlanObservationRunErrorV1,
>;
type Out<T> = Result<T, OE>;
const SCOPE: &str = "event-plan-discrete";
fn output(frame: F, cause: Caus) -> OE {
    OE {
        stage: OS::Output,
        cause,
        frame: Some(frame),
    }
}
fn invariant(frame: F) -> OE {
    output(frame, Caus::Invariant)
}
fn format(frame: F) -> OE {
    output(frame, Caus::OutputFormat)
}
fn opt(cause: Caus) -> OE {
    OE {
        stage: OS::Options,
        cause,
        frame: None,
    }
}
fn add(a: u64, b: u64, f: F) -> Out<u64> {
    a.checked_add(b).ok_or(invariant(f))
}
fn ledger(f: F, error: E) -> OE {
    output(f, Caus::Ledger { error })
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
            TestPoint::NativePhysicsEventPlanObservationBeforeOutputWork {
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
            TestPoint::NativePhysicsEventPlanObservationAfterOutputWork {
                frame,
                work,
                progress: self.observer.progress,
            },
        );
        check_cancel(self.cancel).map_err(|e| ledger(frame, e))
    }
    // All emission deltas are calculated before any sink action and
    // installed only after full flush. Payload authorization remains true.
    fn emit(&mut self, frame: F, line: &Line, mut next: P) -> Out<()> {
        let bytes = line.len as u64;
        let need = add(self.observer.progress.response_bytes, bytes, frame)?;
        next.response_bytes = need;
        next.flushed_bytes = add(self.observer.progress.flushed_bytes, bytes, frame)?;
        if need > self.observer.options.response_bytes {
            return Err(output(
                frame,
                Caus::ResponseLimit {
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
            TestPoint::NativePhysicsEventPlanObservationBeforeOutputWrite {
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
            .map_err(|_| output(frame, Caus::OutputIo))?;
        self.observer.progress = next;
        #[cfg(test)]
        checkpoint(
            TestPoint::NativePhysicsEventPlanObservationAfterOutputWrite {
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
}
fn label(s: RS) -> &'static str {
    match s {
        RS::SegmentReady => "segment_ready",
        RS::EndpointReady => "endpoint_ready",
        RS::RestartPending => "restart_pending",
        RS::Complete => "complete",
        RS::Stopped(_) => "stopped",
    }
}
fn code(c: CCode) -> &'static str {
    match c {
        CCode::InvalidStepBounds => "InvalidStepBounds",
        CCode::InvalidTolerance => "InvalidTolerance",
        CCode::InvalidEnd => "InvalidEnd",
        CCode::InvalidAttemptLimits => "InvalidAttemptLimits",
        CCode::ProgramExterior => "ProgramExterior",
        CCode::MinStep => "MinStep",
        CCode::UnrepresentableGrid => "UnrepresentableGrid",
        CCode::AttemptLimit => "AttemptLimit",
        CCode::RejectLimit => "RejectLimit",
        CCode::LowerFailure => "LowerFailure",
        CCode::DecisionFailure => "DecisionFailure",
        CCode::ControllerFailure => "ControllerFailure",
        CCode::Invariant => "Invariant",
        CCode::InvalidGuardCoordinate => "InvalidGuardCoordinate",
        CCode::InvalidGuardUnit => "InvalidGuardUnit",
        CCode::InvalidGuardThreshold => "InvalidGuardThreshold",
        CCode::GuardCrossing => "GuardCrossing",
        CCode::GuardFailure => "GuardFailure",
        CCode::InvalidLocalizationWidth => "InvalidLocalizationWidth",
        CCode::LocalizationLimit => "LocalizationLimit",
        CCode::LocalizationPlanFailure => "LocalizationPlanFailure",
        CCode::LocalizationDecisionFailure => "LocalizationDecisionFailure",
    }
}
fn reason(s: RS) -> Option<&'static str> {
    match s {
        RS::Stopped(ES::Finished) => Some("finished"),
        RS::Stopped(ES::RefinedIntervalClear) => Some("refined_interval_clear"),
        RS::Stopped(ES::Stopped(c)) => Some(code(c)),
        _ => None,
    }
}
fn outcome(o: COutcome) -> &'static str {
    match o {
        COutcome::Accepted => "accepted",
        COutcome::Rejected => "rejected",
        COutcome::Finished => "finished",
        COutcome::Stopped(_) => "stopped",
    }
}
fn string(l: &mut Line, v: Option<&str>) -> fmt::Result {
    match v {
        Some(v) => write!(l, "\"{v}\""),
        None => l.write_str("null"),
    }
}
fn status(l: &mut Line, s: RS) -> fmt::Result {
    write!(l, "\"status\":\"{}\",\"stop_reason\":", label(s))?;
    string(l, reason(s))
}
fn side(e: &Evidence, d: &Desc) -> Option<&'static str> {
    let s = &e.structure;
    if d.state.source != s.source
        || d.state.structure_owner_ids != s.owner_ids
        || d.state.branch_kind_owner_id != s.branch_kind_owner_id
    {
        return None;
    }
    if d.program == e.left.descriptor {
        Some("L")
    } else if d.program == e.right.descriptor {
        Some("R")
    } else {
        None
    }
}
fn header(l: &mut Line, e: &Evidence, r: Resolved) -> fmt::Result {
    let s = &e.structure;
    let a = &e.left.descriptor;
    let b = &e.right.descriptor;
    write!(
        l,
        "{{\"schema\":5,\"kind\":\"header\",\"scope\":\"{SCOPE}\",\"format\":\"NVMNATEXT3\",\"nodes\":{},\"devices\":{},\"unknowns\":{},\"diode_devices\":{},\"source_owner_ids\":",
        s.source.nodes, s.source.devices, s.source.unknowns, r.diode_devices
    )?;
    owners(l, &s.source.source_owner_ids)?;
    l.write_str(",\"structure_owner_ids\":")?;
    owners(l, &s.owner_ids)?;
    l.write_str(",\"branch_kind_owner_id\":")?;
    optional_owner(l, s.branch_kind_owner_id)?;
    l.write_str(",\"left_drive_owner_ids\":")?;
    owners(l, &a.drive_owner_ids)?;
    l.write_str(",\"right_drive_owner_ids\":")?;
    owners(l, &b.drive_owner_ids)?;
    write!(
        l,
        ",\"left_knots\":{},\"right_knots\":{},\"row_count\":{},\"initial_time_bits\":",
        a.knot_count, b.knot_count, e.roster.descriptor.row_count
    )?;
    bits(l, e.initial_time_bits)?;
    writeln!(
        l,
        ",\"observe_start\":{},\"observe_count\":{}}}",
        r.start, r.count
    )
}
#[derive(Default)]
struct Action<'a> {
    before: u64,
    after: u64,
    result: &'static str,
    controller: Option<COutcome>,
    crossing: Option<Crossing>,
    bracket: Option<&'a Bracket>,
    retained: bool,
    selection: Option<&'a Work>,
    active_selection: Option<&'a Work>,
    event: Option<&'a EventReceipt>,
    begin: Option<&'a LocalBeginReceipt>,
    failure: Option<&'static str>,
    pair: Option<&'a Trial>,
    committed_pair: bool,
}
fn bracket(l: &mut Line, b: Option<&Bracket>) -> fmt::Result {
    let Some(b) = b else {
        return l.write_str("null");
    };
    write!(
        l,
        "{{\"left_lineage\":{},\"right_lineage\":{},\"left_time_bits\":",
        b.left.lineage_id, b.right.lineage_id
    )?;
    bits(l, b.left.time_bits)?;
    l.write_str(",\"right_time_bits\":")?;
    bits(l, b.right.time_bits)?;
    l.write_str(",\"left_value_bits\":")?;
    bits(l, b.left.value_bits)?;
    l.write_str(",\"right_value_bits\":")?;
    bits(l, b.right.value_bits)?;
    l.write_str(",\"width_upper_bits\":")?;
    bits(l, b.width_upper_bits)?;
    l.write_str(",\"trial_midpoint_time_bits\":")?;
    bits(l, b.trial_midpoint_time_bits)?;
    l.write_str(",\"trial_target_time_bits\":")?;
    bits(l, b.trial_target_time_bits)?;
    l.write_str("}")
}
fn action_line(l: &mut Line, a: &Action<'_>, n: u64, s: RS) -> fmt::Result {
    write!(
        l,
        "{{\"schema\":5,\"kind\":\"action\",\"action\":{n},\"ordinal_before\":{},\"ordinal_after\":{},\"result\":\"{}\",",
        a.before, a.after, a.result
    )?;
    status(l, s)?;
    l.write_str(",\"controller_outcome\":")?;
    string(l, a.controller.map(outcome))?;
    l.write_str(",\"crossing\":")?;
    if let Some(c) = a.crossing {
        write!(l, "[{},{}]", c.left_sample, c.right_sample)?;
    } else {
        l.write_str("null")?;
    }
    l.write_str(",\"bracket\":")?;
    bracket(l, a.bracket)?;
    write!(l, ",\"retained\":{},\"selection\":", a.retained)?;
    optional_work(l, a.selection)?;
    l.write_str(",\"active_selection_work\":")?;
    optional_work(l, a.active_selection)?;
    write!(
        l,
        ",\"event_committed\":{},\"begin_committed\":{},\"event_lineage\":",
        a.event.is_some(),
        a.begin.is_some()
    )?;
    optional(
        l,
        a.event
            .map(|r| r.event.acceptance.acceptance.state.lineage_id),
    )?;
    l.write_str(",\"event_publication\":")?;
    optional_work(
        l,
        a.event.map(|r| &r.event.acceptance.acceptance.publication),
    )?;
    l.write_str(",\"begin_work\":")?;
    if let Some(b) = a.begin {
        l.write_str("[")?;
        work(l, &b.validation)?;
        l.write_str(",")?;
        work(l, &b.guarded.guard_validation)?;
        l.write_str(",")?;
        work(l, &b.guarded.start)?;
        l.write_str("]")?;
    } else {
        l.write_str("null")?;
    }
    l.write_str(",\"failure\":")?;
    string(l, a.failure)?;
    l.write_str("}\n")
}
#[derive(Clone, Copy)]
enum Role {
    Initial,
    Midpoint,
    Fine,
    RetainedMidpoint,
    RetainedFine,
    Event,
}
impl Role {
    fn label(self) -> &'static str {
        match self {
            Self::Initial => "initial",
            Self::Midpoint => "midpoint",
            Self::Fine => "fine",
            Self::RetainedMidpoint => "retained_midpoint",
            Self::RetainedFine => "retained_fine",
            Self::Event => "event",
        }
    }
    fn committed(self) -> bool {
        !matches!(self, Self::RetainedMidpoint | Self::RetainedFine)
    }
    fn method(self) -> &'static str {
        match self {
            Self::Initial => "initial",
            Self::Event => "event",
            _ => "be",
        }
    }
    fn instant(self) -> bool {
        matches!(self, Self::Initial | Self::Event)
    }
}
#[allow(clippy::too_many_arguments)]
fn state_begin(
    l: &mut Line,
    ordinal: u64,
    action: Option<u64>,
    role: Role,
    side: &str,
    meta: &StateMeta,
    r: Resolved,
) -> fmt::Result {
    let d = &meta.state;
    write!(
        l,
        "{{\"schema\":5,\"kind\":\"state_begin\",\"ordinal\":{ordinal},\"action\":"
    )?;
    optional(l, action)?;
    write!(
        l,
        ",\"role\":\"{}\",\"committed\":{},\"side\":\"{side}\",\"method\":\"{}\",\"time_bits\":",
        role.label(),
        role.committed(),
        role.method()
    )?;
    bits(l, d.time_bits)?;
    write!(
        l,
        ",\"time\":{:.17e},\"h_bits\":",
        f64::from_bits(d.time_bits)
    )?;
    optional_bits(l, d.h_bits)?;
    write!(l, ",\"lineage\":{},\"predecessor\":", d.lineage_id)?;
    optional(l, d.predecessor_lineage_id)?;
    write!(l, ",\"step_index\":{},\"x_owner_id\":", d.step_index)?;
    owner(l, d.x_owner_id)?;
    write!(
        l,
        ",\"observe_start\":{},\"observe_count\":{},\"sample\":\"{}\",\"lower_knot_index\":{},\"upper_knot_index\":{},\"disposition\":\"{}\",\"nonlinear\":",
        r.start,
        r.count,
        sample_label(meta.sample),
        meta.lower_knot_index,
        meta.upper_knot_index,
        disposition_label(meta.disposition)
    )?;
    counts(l, meta.nonlinear)?;
    write!(
        l,
        ",\"physical_authorized\":{},\"physical\":",
        meta.physical_authorized
    )?;
    physical_object(l, &meta.physical, r.diode_devices, role.instant())?;
    l.write_str("}\n")
}
fn validate_state(
    e: &Evidence,
    d: &Desc,
    values: &[f64],
    meta: &StateMeta,
    r: Resolved,
    f: F,
) -> Out<&'static str> {
    let checked_side = side(e, d).ok_or(invariant(f))?;
    if d.state != meta.state
        || u64::try_from(values.len()).map_err(|_| invariant(f))? != e.structure.source.unknowns
        || meta.physical.diode.map_or(0, |v| v.device_count) != r.diode_devices
    {
        return Err(invariant(f));
    }
    Ok(checked_side)
}
#[inline(never)]
fn state(
    host: &mut Host<'_, '_, '_, '_>,
    e: &Evidence,
    d: Desc,
    values: &[f64],
    action: Option<u64>,
    role: Role,
    meta: &StateMeta,
) -> Out<()> {
    let ordinal = host.observer.progress.emitted_prefix;
    let f = F::StateBegin { ordinal };
    let r = host.resolved;
    let side = validate_state(e, &d, values, meta, r, f)?;
    if host.observer.progress.active_ordinal.is_some() {
        return Err(invariant(f));
    }
    let mut next = host.observer.progress;
    next.active_ordinal = Some(ordinal);
    next.state_begin_emitted = true;
    next.observations_emitted = 0;
    host.line(f, if r.diode_devices == 0 { 192 } else { 256 }, next, |l| {
        state_begin(l, ordinal, action, role, side, meta, r)
    })?;
    while host.observer.progress.observations_emitted < r.count {
        let count = (r.count - host.observer.progress.observations_emitted).min(32);
        let start = add(r.start, host.observer.progress.observations_emitted, f)?;
        let frame = F::Observations {
            ordinal,
            start,
            count,
        };
        host.begin(frame, 128 + 8 * u128::from(count))?;
        let a = usize::try_from(start).map_err(|_| invariant(frame))?;
        let b = usize::try_from(add(start, count, frame)?).map_err(|_| invariant(frame))?;
        let selected = values.get(a..b).ok_or(invariant(frame))?;
        let mut l = Line::new();
        observation_prefix(&mut l, 5, ordinal, start, count).map_err(|_| format(frame))?;
        #[allow(clippy::needless_range_loop)]
        for i in 0..selected.len() {
            let index = add(start, i as u64, frame)?;
            #[cfg(test)]
            checkpoint(TestPoint::NativePhysicsEventPlanObservationBeforeRead { ordinal, index });
            check_cancel(host.cancel).map_err(|e| ledger(frame, e))?;
            let value = selected[i];
            #[cfg(test)]
            checkpoint(TestPoint::NativePhysicsEventPlanObservationRead {
                ordinal,
                index,
                bits: value.to_bits(),
            });
            check_cancel(host.cancel).map_err(|e| ledger(frame, e))?;
            observation_value(&mut l, index, r.nodes, value, i == 0).map_err(|_| format(frame))?;
        }
        l.write_str("]}\n").map_err(|_| format(frame))?;
        let mut next = host.observer.progress;
        next.observations_emitted = add(next.observations_emitted, count, frame)?;
        host.emit(frame, &l, next)?;
    }
    let f = F::StateEnd { ordinal };
    let mut next = host.observer.progress;
    next.emitted_prefix = add(next.emitted_prefix, 1, f)?;
    if role.committed() {
        next.emitted_accepted_prefix = add(next.emitted_accepted_prefix, 1, f)?;
    } else {
        next.emitted_retained_prefix = add(next.emitted_retained_prefix, 1, f)?;
    }
    next.active_ordinal = None;
    next.state_begin_emitted = false;
    next.observations_emitted = 0;
    host.line(f, 128, next, |l| {
        writeln!(
            l,
            "{{\"schema\":5,\"kind\":\"state_end\",\"ordinal\":{ordinal},\"observe_count\":{}}}",
            r.count
        )
    })
}

fn current(r: &Runner<'_, '_, '_>) -> Desc {
    if let Some(c) = r.segment_cursor() {
        c.current().descriptor()
    } else {
        r.pending_restart()
            .expect("actual live phase")
            .event_descriptor()
    }
}
fn fill_segment<'a>(
    a: &mut Action<'a>,
    c: &'a NativeMnaAdaptiveBeControllerAdvanceReceiptV1,
    g: &NativeMnaAdaptiveBeGuardReceiptV1,
    p: &'a NativeMnaAdaptiveBeGuardLocalizerProgressV1,
) {
    a.controller = c.outcome;
    a.crossing = g.crossing;
    a.bracket = p.decision.as_ref().and_then(|v| v.bracket.as_ref());
    a.pair = c.trial.as_ref();
}
fn make_success<'a>(
    r: &'a RosterReceipt,
    runner: &'a Runner<'_, '_, '_>,
    before: Desc,
    ordinal_before: u64,
    n: u64,
) -> Out<Action<'a>> {
    let f = F::Action { action: n };
    if r.ordinal_before != ordinal_before
        || r.ordinal_after != runner.next_ordinal()
        || r.status != runner.status()
    {
        return Err(invariant(f));
    }
    let mut a = Action {
        before: ordinal_before,
        after: r.ordinal_after,
        selection: r.selection.as_ref(),
        ..Action::default()
    };
    match &r.outcome {
        StepOutcome::Segment { receipt } => {
            a.result = "segment";
            let loc = &receipt.localizer;
            fill_segment(
                &mut a,
                &loc.guarded.controller,
                &loc.guarded.guard,
                &loc.localization,
            );
            let c = runner.segment_cursor().ok_or(invariant(f))?;
            if let Some(ret) = receipt.retained {
                let p = c.pending_endpoint().ok_or(invariant(f))?;
                let m = p.midpoint_descriptor();
                let d = p.endpoint_descriptor();
                if m.state.lineage_id != ret.midpoint_lineage_id
                    || d.state.lineage_id != ret.endpoint_lineage_id
                    || m.state.x_owner_id != ret.midpoint_owner_id
                    || d.state.x_owner_id != ret.endpoint_owner_id
                    || current(runner) != before
                {
                    return Err(invariant(f));
                }
                a.retained = true;
            } else if current(runner) != before {
                if a.controller != Some(COutcome::Accepted) || c.older().is_none() {
                    return Err(invariant(f));
                }
                a.committed_pair = true;
            }
            if a.after != a.before || (a.retained && a.committed_pair) {
                return Err(invariant(f));
            }
        }
        StepOutcome::Transition { receipt } => {
            a.result = "transition";
            a.event = Some(&receipt.event);
            a.begin = Some(&receipt.restart);
            a.bracket = Some(&receipt.event.bracket);
            if a.after != add(a.before, 1, f)?
                || current(runner).state != receipt.event.event.acceptance.acceptance.state
            {
                return Err(invariant(f));
            }
        }
        _ => return Err(invariant(f)),
    }
    Ok(a)
}
fn make_failure<'a>(
    err: &'a RosterError,
    runner: &'a Runner<'_, '_, '_>,
    before: Desc,
    ordinal_before: u64,
    n: u64,
) -> Out<Action<'a>> {
    let f = F::Action { action: n };
    if err.ordinal != ordinal_before
        || err.status != runner.status()
        || runner.next_ordinal() != ordinal_before
    {
        return Err(invariant(f));
    }
    let mut a = Action {
        before: ordinal_before,
        after: ordinal_before,
        result: "failure",
        selection: err.selection.as_ref(),
        active_selection: err.active_selection_work.as_ref(),
        ..Action::default()
    };
    a.failure = Some(match &err.cause {
        StepCause::ForeignRoster => "foreign_roster",
        StepCause::Auth { .. } => "auth",
        StepCause::Input { .. } => "input",
        StepCause::Selection { .. } => "selection",
        StepCause::Segment { error } => {
            let loc = &error.localizer;
            fill_segment(
                &mut a,
                &loc.guarded.controller.completed,
                &loc.guarded.guard,
                &loc.localization,
            );
            "segment"
        }
        StepCause::Event { .. } => "event",
        StepCause::Restart { .. } => "restart",
    });
    if let Some(p) = runner.pending_restart() {
        if !matches!(&err.cause, StepCause::Restart { .. }) {
            return Err(invariant(f));
        }
        a.event = Some(p.event_receipt());
        a.bracket = Some(&p.event_receipt().bracket);
    } else if matches!(&err.cause, StepCause::Restart { .. }) {
        return Err(invariant(f));
    } else if current(runner) != before {
        // A failed segment is not allowed to invent a published half-pair.
        // Only the actual completed lower receipt and changed genuine pair qualify.
        if a.failure != Some("segment")
            || a.controller != Some(COutcome::Accepted)
            || runner.segment_cursor().and_then(|c| c.older()).is_none()
        {
            return Err(invariant(f));
        }
        a.committed_pair = true;
    }
    Ok(a)
}
#[inline(never)]
fn emit_action(host: &mut Host<'_, '_, '_, '_>, n: u64, a: &Action<'_>, s: RS) -> Out<()> {
    let f = F::Action { action: n };
    let mut next = host.observer.progress;
    next.emitted_actions = add(next.emitted_actions, 1, f)?;
    if a.event.is_some() {
        next.emitted_event_prefix = add(next.emitted_event_prefix, 1, f)?;
    }
    if a.begin.is_some() {
        next.emitted_begin_prefix = add(next.emitted_begin_prefix, 1, f)?;
    }
    next.active_action = None;
    host.line(f, 256, next, |l| action_line(l, a, n, s))
}
#[inline(never)]
fn pair_groups(
    host: &mut Host<'_, '_, '_, '_>,
    e: &Evidence,
    runner: &Runner<'_, '_, '_>,
    a: &Action<'_>,
    n: u64,
    before: Desc,
    validate_only: bool,
) -> Out<()> {
    let f = F::Action { action: n };
    let trial = a.pair.ok_or(invariant(f))?;
    let m = trial.steps[1].as_ref().ok_or(invariant(f))?;
    let q = trial.steps[2].as_ref().ok_or(invariant(f))?;
    let c = runner.segment_cursor().ok_or(invariant(f))?;
    let (md, fd, mv, fv, rm, rf) = if a.retained {
        let p = c.pending_endpoint().ok_or(invariant(f))?;
        (
            p.midpoint_descriptor(),
            p.endpoint_descriptor(),
            p.midpoint_as_slice(),
            p.endpoint_as_slice(),
            Role::RetainedMidpoint,
            Role::RetainedFine,
        )
    } else {
        let p = c.older().ok_or(invariant(f))?;
        let q = c.current();
        (
            p.descriptor(),
            q.descriptor(),
            p.as_slice(),
            q.as_slice(),
            Role::Midpoint,
            Role::Fine,
        )
    };
    if md.state.predecessor_lineage_id != Some(before.state.lineage_id)
        || fd.state.predecessor_lineage_id != Some(md.state.lineage_id)
    {
        return Err(invariant(f));
    }
    let program = runner.active_program();
    // Validate both actual pair witnesses before emitting either.
    let mm = shared::step_meta_descriptor(md, m, &program).ok_or(invariant(f))?;
    let fm = shared::step_meta_descriptor(fd, q, &program).ok_or(invariant(f))?;
    validate_state(e, &md, mv, &mm, host.resolved, f)?;
    validate_state(e, &fd, fv, &fm, host.resolved, f)?;
    if validate_only {
        return Ok(());
    }
    state(host, e, md, mv, Some(n), rm, &mm)?;
    state(host, e, fd, fv, Some(n), rf, &fm)
}
#[inline(never)]
fn event_group(
    host: &mut Host<'_, '_, '_, '_>,
    e: &Evidence,
    r: &Runner<'_, '_, '_>,
    a: &Action<'_>,
    n: u64,
    before: Desc,
    validate_only: bool,
) -> Out<()> {
    let f = F::Action { action: n };
    let ev = a.event.ok_or(invariant(f))?;
    let (d, values) = if let Some(p) = r.pending_restart() {
        (p.event_descriptor(), p.event_as_slice())
    } else {
        let t = r.segment_cursor().ok_or(invariant(f))?.current();
        (t.descriptor(), t.as_slice())
    };
    if d.state.time_bits != ev.bracket.right.time_bits
        || d.state.predecessor_lineage_id != Some(ev.bracket.right.lineage_id)
        || d.state.step_index != add(ev.bracket.right.step_index, 1, f)?
        || ev.event.previous_program != before.program
        || d.program == before.program
    {
        return Err(invariant(f));
    }
    let meta = shared::instant_meta(d, &ev.event.acceptance, NativeMnaEvaluationMethodV1::Event)
        .ok_or(invariant(f))?;
    validate_state(e, &d, values, &meta, host.resolved, f)?;
    if validate_only {
        return Ok(());
    }
    state(host, e, d, values, Some(n), Role::Event, &meta)
}
#[inline(never)]
fn report(
    host: &mut Host<'_, '_, '_, '_>,
    session: &Session<'_, '_, '_, '_, '_>,
    n: u64,
    a: &Action<'_>,
    before: Desc,
) -> Out<()> {
    let f = F::Action { action: n };
    let r = session.runner();
    let e = session.evidence();
    // Actual counts committed before any paid output. Candidate and committed
    // roles are disjoint. A later Event never promotes old retained states.
    let mut p = host.observer.progress;
    if a.retained {
        p.retained_prefix = add(p.retained_prefix, 2, f)?;
    }
    if a.committed_pair {
        p.accepted_prefix = add(p.accepted_prefix, 2, f)?;
    }
    if a.event.is_some() {
        p.accepted_prefix = add(p.accepted_prefix, 1, f)?;
        p.committed_event_prefix = add(p.committed_event_prefix, 1, f)?;
    }
    if a.begin.is_some() {
        p.committed_begin_prefix = add(p.committed_begin_prefix, 1, f)?;
    }
    host.observer.progress = p;
    // Authenticate both real state witnesses before Action work; no scalar
    // read, solve, sampling or physical-law recomputation occurs here.
    if a.retained || a.committed_pair {
        pair_groups(host, e, r, a, n, before, true)?;
    }
    if a.event.is_some() {
        event_group(host, e, r, a, n, before, true)?;
    }
    emit_action(host, n, a, r.status())?;
    if a.retained || a.committed_pair {
        pair_groups(host, e, r, a, n, before, false)?;
    }
    if a.event.is_some() {
        event_group(host, e, r, a, n, before, false)?;
    }
    Ok(())
}
#[inline(never)]
fn advance(
    host: &mut Host<'_, '_, '_, '_>,
    session: &mut Session<'_, '_, '_, '_, '_>,
) -> Out<bool> {
    let before = current(session.runner());
    let ob = session.runner().next_ordinal();
    let n = host.observer.progress.completed_actions;
    let f = F::Action { action: n };
    let next_count = add(n, 1, f)?;
    // Exactly one real lower call; failure stays in the original session slot.
    let result = session.step().map_err(|_| ());
    let mut p = host.observer.progress;
    p.completed_actions = next_count;
    p.active_action = Some(n);
    p.status = Some(session.runner().status());
    p.next_ordinal = session.runner().next_ordinal();
    host.observer.progress = p;
    match result {
        Ok(r) => {
            let a = make_success(&r, session.runner(), before, ob, n)?;
            report(host, session, n, &a, before)?;
            Ok(false)
        }
        Err(()) => {
            let err = session.last_step_error.as_ref().ok_or(invariant(f))?;
            let a = make_failure(err, session.runner(), before, ob, n)?;
            report(host, session, n, &a, before)?;
            Ok(true)
        }
    }
}
fn end_line(l: &mut Line, p: P, j: ResourceJobSnapshotV1, d: Desc, failed: bool) -> fmt::Result {
    let s = p.status.ok_or(fmt::Error)?;
    let o = if failed {
        "error"
    } else if s == RS::Complete {
        "complete"
    } else {
        "stopped"
    };
    write!(
        l,
        "{{\"schema\":5,\"kind\":\"end\",\"scope\":\"{SCOPE}\",\"outcome\":\"{o}\",\"complete\":{},",
        s == RS::Complete && !failed
    )?;
    status(l, s)?;
    writeln!(
        l,
        ",\"next_ordinal\":{},\"accepted_prefix\":{},\"retained_prefix\":{},\"emitted_accepted_prefix\":{},\"emitted_retained_prefix\":{},\"emitted_prefix\":{},\"completed_actions\":{},\"emitted_actions\":{},\"committed_event_prefix\":{},\"committed_begin_prefix\":{},\"emitted_event_prefix\":{},\"emitted_begin_prefix\":{},\"response_before_end\":{},\"flushed_before_end\":{},\"work_spent\":{},\"payload_before_end\":{},\"peak_resident_bytes\":{},\"time_bits\":\"{:016x}\",\"lte\":false,\"verified_external\":false}}",
        p.next_ordinal,
        p.accepted_prefix,
        p.retained_prefix,
        p.emitted_accepted_prefix,
        p.emitted_retained_prefix,
        p.emitted_prefix,
        p.completed_actions,
        p.emitted_actions,
        p.committed_event_prefix,
        p.committed_begin_prefix,
        p.emitted_event_prefix,
        p.emitted_begin_prefix,
        p.response_bytes,
        p.flushed_bytes,
        j.work_spent,
        j.payload_spent,
        j.peak_resident_bytes,
        d.state.time_bits
    )
}
#[inline(never)]
fn footer(
    host: &mut Host<'_, '_, '_, '_>,
    session: &Session<'_, '_, '_, '_, '_>,
    failed: bool,
) -> Out<()> {
    let p = host.observer.progress;
    let f = F::End;
    if p.accepted_prefix != p.emitted_accepted_prefix
        || p.retained_prefix != p.emitted_retained_prefix
        || add(p.accepted_prefix, p.retained_prefix, f)? != p.emitted_prefix
        || p.completed_actions != p.emitted_actions
        || p.committed_event_prefix != p.emitted_event_prefix
        || p.committed_begin_prefix != p.emitted_begin_prefix
        || p.active_action.is_some()
        || p.active_ordinal.is_some()
    {
        return Err(invariant(f));
    }
    if !failed && !matches!(p.status, Some(RS::Complete | RS::Stopped(_))) {
        return Err(invariant(f));
    }
    host.begin(f, 192)?;
    let j = host.job.snapshot().map_err(|e| ledger(f, e))?;
    let mut l = Line::new();
    end_line(&mut l, p, j, current(session.runner()), failed).map_err(|_| format(f))?;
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
    let c = session
        .runner()
        .segment_cursor()
        .ok_or(invariant(F::Header))?;
    let t = c.current();
    let d = t.descriptor();
    let e = session.evidence();
    if side(e, &d) != Some("L") || d.state.time_bits != e.initial_time_bits {
        return Err(invariant(F::Header));
    }
    let meta = shared::instant_meta(d, initial, NativeMnaEvaluationMethodV1::Initial)
        .ok_or(invariant(F::Header))?;
    let mut next = host.observer.progress;
    next.header_emitted = true;
    let r = host.resolved;
    host.line(F::Header, 256, next, |l| header(l, e, r))?;
    state(host, e, d, t.as_slice(), None, Role::Initial, &meta)
}
impl ScopedConsumer for Observer<'_> {
    fn consume_scoped(
        &mut self,
        session: &mut Session<'_, '_, '_, '_, '_>,
        fail: &Failure,
    ) -> Result<(), NativePhysicsTextEventPlanConsumerStopV1> {
        let initial = fail.initial.as_ref().expect("actual Initial");
        let _begin = fail.local_begin.as_ref().expect("actual Begin");
        // Return the compact output error, never an owning duplicate of file error.
        match self.consume_actual(session, initial) {
            Ok(false) => Ok(()),
            Ok(true) => Err(NativePhysicsTextEventPlanConsumerStopV1),
            Err(e) => {
                self.failure = Some(e);
                Err(NativePhysicsTextEventPlanConsumerStopV1)
            }
        }
    }
}
impl Observer<'_> {
    #[inline(never)]
    fn consume_actual(
        &mut self,
        session: &mut Session<'_, '_, '_, '_, '_>,
        initial: &InitialReceipt,
    ) -> Out<bool> {
        self.progress.accepted_prefix = 1;
        self.progress.status = Some(session.runner().status());
        self.progress.next_ordinal = session.runner().next_ordinal();
        let source = session.evidence().structure.source;
        let unknowns = source.unknowns;
        let (start, count) = match self.options.selection {
            NativePhysicsObservationSelectionV2::All => (0, unknowns),
            NativePhysicsObservationSelectionV2::Range { start, count } => (start, count),
        };
        if count == 0 || start.checked_add(count).is_none_or(|n| n > unknowns) {
            return Err(opt(Caus::ObserveRange {
                start,
                count,
                unknowns,
            }));
        }
        let diode_devices = initial
            .acceptance
            .physical
            .physical
            .diode
            .map_or(0, |d| d.device_count);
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
            job: session.job,
            cancel: session.cancel,
            resolved,
        };
        initial_group(&mut host, session, initial)?;
        let mut failed = false;
        while matches!(
            session.runner().status(),
            RS::SegmentReady | RS::EndpointReady
        ) {
            if advance(&mut host, session)? {
                failed = true;
                break;
            }
        }
        footer(&mut host, session, failed)?;
        Ok(failed)
    }
}
pub const NATIVE_PHYSICS_TEXT_EVENT_PLAN_OBSERVATION_METADATA_ROLES_V1: [usize; 4] = [
    NATIVE_PHYSICS_TEXT_EVENT_PLAN_METADATA_SHELL_BYTES_V1 as usize
        + size_of::<Observer>()
        + size_of::<O>()
        + size_of::<&mut Observer>()
        + size_of::<&Failure>()
        + size_of::<&InitialReceipt>()
        + size_of::<&LocalBeginReceipt>(),
    NATIVE_PHYSICS_TEXT_EVENT_PLAN_METADATA_SHELL_BYTES_V1 as usize
        + size_of::<Observer>()
        + size_of::<Host>()
        + size_of::<Result<RosterReceipt, ()>>()
        + size_of::<Desc>()
        + size_of::<&mut Session>()
        + size_of::<P>(),
    NATIVE_PHYSICS_TEXT_EVENT_PLAN_METADATA_SHELL_BYTES_V1 as usize
        + size_of::<Observer>()
        + size_of::<Host>()
        + size_of::<Result<RosterReceipt, ()>>()
        + size_of::<Action>()
        + 3 * size_of::<Desc>()
        + 2 * size_of::<StateMeta>()
        + size_of::<Line>()
        + 3 * size_of::<P>()
        + size_of::<F>()
        + size_of::<OE>()
        + 2 * size_of::<&[f64]>()
        + size_of::<ContextInner>()
        + size_of::<MutexGuard<'static, LedgerState>>()
        + size_of::<ResourceJobSnapshotV1>(),
    // Final materialization after all nested engine frames return.
    // This one actual Failure slot is no longer duplicated by a live
    // Result<Receipt, RunError> while the solver/consumer is active.
    size_of::<Failure>()
        + size_of::<Observer>()
        + size_of::<&Observer>()
        + size_of::<&mut Failure>()
        + size_of::<bool>()
        + size_of::<P>()
        + size_of::<ResultRun>()
        + (if size_of::<Receipt>() > size_of::<RunError>() {
            size_of::<Receipt>()
        } else {
            size_of::<RunError>()
        }),
];
pub const NATIVE_PHYSICS_TEXT_EVENT_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1: u64 = {
    let m = host_max(NATIVE_PHYSICS_TEXT_EVENT_PLAN_OBSERVATION_METADATA_ROLES_V1);
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
pub fn quote_native_physics_text_event_plan_observation_context_v1(
    options: O,
) -> R<ResourceContextQuoteV1> {
    if !valid_observation(options) {
        return Err(error(C::InvalidRequest));
    }
    quote_context_with_shell(
        ResourceRequestV1::ExplicitV1(options.limits),
        options.slots,
        NATIVE_PHYSICS_TEXT_EVENT_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1,
    )
}
// Build the one large public result only after the shared actual file
// execution has returned. No owning nested file result is live in the
// lower-call frame; the only actual file evidence/error slot is Failure.
#[inline(never)]
fn complete_result(observer: &Observer<'_>, fail: &mut Failure, completed: bool) -> ResultRun {
    let mut p = observer.progress;
    if completed {
        return Ok(NativePhysicsTextEventPlanObservationRunReceiptV1 {
            file: finish_success(fail),
            progress: p,
        });
    }
    if p.accepted_prefix == 0 && fail.initial.is_some() {
        p.accepted_prefix = 1;
    }
    if p.status.is_none()
        && let Some(s) = fail.summary.as_ref()
    {
        p.status = Some(s.status);
        p.next_ordinal = s.next_ordinal;
    }
    Err(NativePhysicsTextEventPlanObservationRunErrorV1 {
        file: Some(fail.finish()),
        output: observer.failure,
        progress: p,
    })
}

#[cold]
#[inline(never)]
fn invalid_options() -> ResultRun {
    Err(NativePhysicsTextEventPlanObservationRunErrorV1 {
        file: None,
        output: Some(opt(Caus::InvalidOptions)),
        progress: P::default(),
    })
}

pub fn run_native_physics_text_event_plan_observation_v1(
    path: &Path,
    options: O,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> ResultRun {
    if !valid_observation(options) {
        return invalid_options();
    }
    let mut observer = Observer {
        options,
        writer,
        progress: P::default(),
        failure: None,
    };
    let mut fail = Failure {
        cause: None,
        evidence: None,
        initial: None,
        local_begin: None,
        summary: None,
        job: None,
    };
    let completed = run_file::<NATIVE_PHYSICS_TEXT_EVENT_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1>(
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
