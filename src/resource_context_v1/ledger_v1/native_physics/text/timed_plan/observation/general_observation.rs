//! Schema8 real general-LU proof stream on the common metered timed writer.
#![allow(clippy::result_large_err)]
use super::super::general_plan;
use super::*;
use open_observation::{canonical_prefix, gauge_prefix};
use std::cell::Cell;
type GeneralSession<'s, 'r, 'a, 'j, 'c> = general_plan::Session<'s, 'r, 'a, 'j, 'c>;
type GeneralInitial = NativeMnaDrivenGeneralTimedEventInitialReceiptV1;
type GeneralPull<'j> = NativeMnaDrivenGeneralTimedEventRosterPullV1<'j>;
type GeneralRosterError = NativeMnaDrivenGeneralTimedEventRosterErrorV1;
type GeneralTimedError = NativeMnaDrivenGeneralTimedEventErrorV1;
type Acceptance = NativeMnaDrivenGeneralAcceptanceReceiptV1;
type GeneralCause = NativeMnaDrivenGeneralAcceptanceCauseV1;
type EventCause = NativeMnaDrivenGeneralEventAcceptanceCauseV1;
type Direction = NativeMnaGeneralDirectionReceiptV1;
type Directions = NativeMnaGeneralDirectionProgressV1;
type DirectionError = NativeMnaGeneralDirectionFailureV1;
type DirectionCause = NativeMnaGeneralDirectionCauseV1;
type DiagnosticCause = NativeMnaGeneralDiagnosticCauseV1;
type Linear = NativeMnaGeneralLinearPolicyV1;
use NativeMnaDrivenGeneralTimedEventPullV1 as GeneralOutcome;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsTextGeneralTimedPlanObservationOptionsV1 {
    pub observation: O,
    pub linear: Linear,
}
type GeneralOptions = NativePhysicsTextGeneralTimedPlanObservationOptionsV1;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativePhysicsTextGeneralTimedPlanObservationProgressV1 {
    pub common: P,
    pub linear_proofs_flushed: u64,
    pub failure_prefix_flushed: bool,
    pub failure_active_flushed: bool,
}
type GeneralProgress = NativePhysicsTextGeneralTimedPlanObservationProgressV1;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePhysicsTextGeneralTimedPlanObservationRunReceiptV1 {
    pub file: NativePhysicsTextGeneralTimedPlanReceiptV1,
    pub progress: GeneralProgress,
}
#[derive(Debug)]
pub struct NativePhysicsTextGeneralTimedPlanObservationRunErrorV1 {
    pub file: Option<NativePhysicsTextGeneralTimedPlanRunErrorV1>,
    pub output: Option<OE>,
    pub progress: GeneralProgress,
}
type GeneralResult = Result<
    NativePhysicsTextGeneralTimedPlanObservationRunReceiptV1,
    NativePhysicsTextGeneralTimedPlanObservationRunErrorV1,
>;

#[derive(Clone, Copy, Default)]
struct GeneralExtra {
    linear_proofs_flushed: u64,
    failure_prefix_flushed: bool,
    failure_active_flushed: bool,
}
struct GeneralObserver<'w> {
    observer: Observer<'w>,
    extra: Cell<GeneralExtra>,
}
impl GeneralObserver<'_> {
    fn progress(&self) -> GeneralProgress {
        let x = self.extra.get();
        GeneralProgress {
            common: self.observer.progress,
            linear_proofs_flushed: x.linear_proofs_flushed,
            failure_prefix_flushed: x.failure_prefix_flushed,
            failure_active_flushed: x.failure_active_flushed,
        }
    }
}
struct GeneralLane<'b, 's, 'r, 'a, 'j, 'c> {
    session: &'b mut GeneralSession<'s, 'r, 'a, 'j, 'c>,
    extra: &'b Cell<GeneralExtra>,
}
#[derive(Clone, Copy)]
struct GeneralWire<'a> {
    acceptance: &'a Acceptance,
    extra: &'a Cell<GeneralExtra>,
}
fn profile(p: NativeCscLuProfileV1) -> &'static str {
    match p {
        NativeCscLuProfileV1::OrdinaryF64 => "ordinary_f64",
        NativeCscLuProfileV1::CertifiedPivots => "certified_pivots",
    }
}
fn scaling(p: NativeCscLuScalingV1) -> &'static str {
    match p {
        NativeCscLuScalingV1::None => "none",
        NativeCscLuScalingV1::ExactPowerOfTwoRows => "exact_power_of_two_rows",
    }
}
fn audit_label(p: NativeCscLuAuditV1) -> &'static str {
    match p {
        NativeCscLuAuditV1::RoundedComponentwise => "rounded_componentwise",
        NativeCscLuAuditV1::ExactComponentwise => "exact_componentwise",
    }
}
fn policy_object(l: &mut Line, p: &Linear) -> fmt::Result {
    write!(
        l,
        ",\"linear_policy\":{{\"backend\":\"native_row_pivot_v1\",\"correction\":{{\"profile\":\"{}\",\"scaling\":\"{}\",\"fill_slots\":{}}},\"solve\":{{\"audit\":\"{}\",\"relative_tolerance_bits\":",
        profile(p.correction.profile),
        scaling(p.correction.scaling),
        p.correction.fill_slots,
        audit_label(p.solve.audit)
    )?;
    bits(l, p.solve.relative_tolerance_bits)?;
    write!(
        l,
        "}},\"terminal\":{{\"profile\":\"{}\",\"scaling\":\"{}\",\"fill_slots\":{}}}}}",
        profile(p.terminal.profile),
        scaling(p.terminal.scaling),
        p.terminal.fill_slots
    )
}
fn matrix_matches(d: &NativeMnaEvaluationDescriptorV1, m: &NativeCscDescriptorV1) -> bool {
    m.shape.rows == d.source.unknowns
        && m.shape.cols == d.source.unknowns
        && m.nnz == d.numeric_nnz
        && [m.ptr_owner, m.row_owner] == d.numeric_coordinate_owner_ids
        && m.value_owner == d.output_owner_ids[2]
}
fn rank_matches(r: NativeCscLuRankEvidenceV1, p: NativeCscLuProfileV1, n: u64) -> bool {
    match (p, r) {
        (
            NativeCscLuProfileV1::OrdinaryF64,
            NativeCscLuRankEvidenceV1::NumericalOnly { pivots },
        )
        | (
            NativeCscLuProfileV1::CertifiedPivots,
            NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots },
        ) => pivots == n,
        _ => false,
    }
}
fn factor_valid(
    f: &NativeCscLuFactorReceiptV1,
    m: &NativeCscDescriptorV1,
    p: NativeCscLuPolicyV1,
) -> bool {
    let d = &f.descriptor;
    d.source == *m
        && d.policy == p
        && d.pivots == m.shape.rows
        && rank_matches(d.rank, p.profile, m.shape.rows)
        && f.progress.pivots == d.pivots
        && f.progress.fill_insertions == d.fill_insertions
        && m.nnz.checked_add(d.fill_insertions) == Some(d.placements)
        && d.placements <= p.fill_slots
        && d.factor_owner_ids[0] != d.factor_owner_ids[1]
        && d.factor_owner_ids
            .iter()
            .all(|x| ![m.ptr_owner, m.row_owner, m.value_owner].contains(x))
}
fn direction_valid(d: &Direction, q: &Acceptance) -> bool {
    let m = &d.original_csc.matrix;
    let o = d.solve.output_owner_id;
    matrix_matches(&d.input,m) && factor_valid(&d.factor,m,q.linear.correction) &&
    d.solve.factor==d.factor.descriptor && d.solve.rhs_owner_id==d.negative_rhs.owner &&
    d.solve.policy==q.linear.solve && d.solve.progress.audited_rows==m.shape.rows &&
    d.original_audit.checked_rows==m.shape.rows &&
    o!=d.solve.rhs_owner_id && !d.factor.descriptor.factor_owner_ids.contains(&o) &&
    ![m.ptr_owner,m.row_owner,m.value_owner].contains(&o) &&
    // For a corrected accepted state, the last correction direction is not the accepted state itself.
    (q.acceptance.acceptance.disposition!=NativeMnaInitialAcceptanceDispositionV1::MovedCorrected
        || (d.input.x_owner_id!=q.acceptance.acceptance.state.x_owner_id &&
        m.value_owner!=q.canonical.matrix.value_owner &&
        o!=q.acceptance.acceptance.state.x_owner_id))
}
impl StateWire for GeneralWire<'_> {
    const SCHEMA: u8 = 8;
    const PROGRAM_SCHEMA: u64 = 3;
    const EXTRA_WORK: u128 = 0;
    fn validate(self, d: &Desc) -> bool {
        let q = self.acceptance;
        let a = &q.acceptance.acceptance;
        let f = &a.nonlinear.final_eval_descriptor;
        let m = &q.canonical.matrix;
        a.state == d.state
            && q.acceptance.program == d.program
            && a.physical.descriptor == *f
            && q.gauge.descriptor == *f
            && matches!(
                q.gauge.outcome,
                NativeMnaVoltageGaugeOutcomeV1::Referenced { .. }
            )
            && matrix_matches(f, m)
            && q.linear.terminal.profile == NativeCscLuProfileV1::CertifiedPivots
            && factor_valid(&q.terminal_factor, m, q.linear.terminal)
            && q.directions
                .factor_prepaid
                .checked_add(q.directions.solve_prepaid)
                == Some(a.nonlinear.work.solver)
            && (a.nonlinear.counts.directions_completed == 0)
                == q.directions.last_completed.is_none()
            && q.directions
                .last_completed
                .as_ref()
                .is_none_or(|v| direction_valid(v, q))
            && q.previous_lineage_id == d.state.predecessor_lineage_id
            && match d.state.method {
                Method::Initial => q.previous_lineage_id.is_none() && q.older_lineage_id.is_none(),
                Method::BackwardEuler | Method::Event => {
                    q.previous_lineage_id.is_some() && q.older_lineage_id.is_none()
                }
                Method::Bdf2 => q.previous_lineage_id.is_some() && q.older_lineage_id.is_some(),
                _ => false,
            }
    }
    fn append_proof(self, _: &mut Line) -> fmt::Result {
        Ok(())
    }
    fn emit_extra(self, host: &mut Host<'_, '_, '_, '_>, ordinal: u64) -> Out<()> {
        let f = F::LinearProof { ordinal };
        let p = host.observer.progress;
        let mut x = self.extra.get();
        if p.active_ordinal != Some(ordinal)
            || !p.state_begin_emitted
            || p.observations_emitted != 0
            || x.linear_proofs_flushed != ordinal
            || p.emitted_prefix != ordinal
            || x.failure_prefix_flushed
            || x.failure_active_flushed
        {
            return Err(invariant(f));
        }
        x.linear_proofs_flushed = add(x.linear_proofs_flushed, 1, f)?;
        host.line_after_flush(
            f,
            640,
            p,
            |l| proof_line(l, ordinal, self.acceptance),
            || self.extra.set(x),
        )
    }
}
fn factor_line(l: &mut Line, f: Option<&NativeCscLuFactorReceiptV1>) -> fmt::Result {
    let Some(f) = f else {
        return l.write_str("null");
    };
    let d = &f.descriptor;
    write!(l, "{{\"source_nnz\":{},\"source_owners\":", d.source.nnz)?;
    owners(
        l,
        &[d.source.ptr_owner, d.source.row_owner, d.source.value_owner],
    )?;
    let (rank, pivots) = match d.rank {
        NativeCscLuRankEvidenceV1::NumericalOnly { pivots } => ("numerical_only", pivots),
        NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots } => ("proven_non_singular", pivots),
    };
    write!(
        l,
        ",\"profile\":\"{}\",\"scaling\":\"{}\",\"fill_slots\":{},\"placements\":{},\"fill_insertions\":{},\"pivots\":{},\"rank\":\"{rank}\",\"rank_pivots\":{pivots},\"factor_owner_ids\":",
        profile(d.policy.profile),
        scaling(d.policy.scaling),
        d.policy.fill_slots,
        d.placements,
        d.fill_insertions,
        d.pivots
    )?;
    owners(l, &d.factor_owner_ids)?;
    write!(
        l,
        ",\"factor_capacity_bytes\":[{},{}],\"prepaid\":{},\"authorized\":{}}}",
        d.factor_capacity_bytes[0], d.factor_capacity_bytes[1], f.work.prepaid, f.work.authorized
    )
}
fn ratio_line(l: &mut Line, q: &NativeCscLuRatioV1) -> fmt::Result {
    write!(
        l,
        "[{},{},{},{},{}]",
        q.row,
        q.numerator_mantissa,
        q.denominator_mantissa,
        q.numerator_exponent,
        q.denominator_exponent
    )
}
fn audit_line(l: &mut Line, a: &NativeCscLuAuditEvidenceV1) -> fmt::Result {
    match a {
        NativeCscLuAuditEvidenceV1::Rounded { row, ratio_bits } => {
            write!(l, "{{\"kind\":\"rounded\",\"row\":{row},\"ratio_bits\":")?;
            bits(l, *ratio_bits)?;
        }
        NativeCscLuAuditEvidenceV1::Exact { lower, upper } => {
            l.write_str("{\"kind\":\"exact\",\"lower\":")?;
            ratio_line(l, lower)?;
            l.write_str(",\"upper\":")?;
            ratio_line(l, upper)?;
        }
    }
    l.write_str("}")
}
fn solve_line(l: &mut Line, s: Option<&NativeCscLuSolveReceiptV1>) -> fmt::Result {
    let Some(s) = s else {
        return l.write_str("null");
    };
    l.write_str("{\"rhs_owner\":")?;
    owner(l, s.rhs_owner_id)?;
    l.write_str(",\"output_owner\":")?;
    owner(l, s.output_owner_id)?;
    write!(
        l,
        ",\"output_capacity_bytes\":{},\"audit\":",
        s.output_capacity_bytes
    )?;
    audit_line(l, &s.audit)?;
    write!(
        l,
        ",\"prepaid\":{},\"authorized\":{}}}",
        s.work.prepaid, s.work.authorized
    )
}
fn original_line(l: &mut Line, a: Option<&NativeMnaCorrectionAuditReceiptV1>) -> fmt::Result {
    let Some(a) = a else {
        return l.write_str("null");
    };
    write!(
        l,
        "{{\"checked_rows\":{},\"prepaid\":{},\"authorized\":{}}}",
        a.checked_rows, a.work.prepaid, a.work.authorized
    )
}
fn directions_line(l: &mut Line, d: Option<&Directions>, solver: Option<u128>) -> fmt::Result {
    let Some(d) = d else {
        return l.write_str("null");
    };
    write!(
        l,
        "{{\"factor_prepaid\":{},\"solve_prepaid\":{},\"solver_prepaid\":",
        d.factor_prepaid, d.solve_prepaid
    )?;
    opt_num(l, solver)?;
    l.write_str(",\"last_completed\":")?;
    if let Some(r) = d.last_completed.as_ref() {
        l.write_str("{\"input_x_owner\":")?;
        owner(l, r.input.x_owner_id)?;
        l.write_str(",\"canonical\":")?;
        canonical_prefix(l, Some(&r.original_csc))?;
        l.write_str(",\"rhs_owner\":")?;
        owner(l, r.negative_rhs.owner)?;
        l.write_str(",\"factor\":")?;
        factor_line(l, Some(&r.factor))?;
        l.write_str(",\"solve\":")?;
        solve_line(l, Some(&r.solve))?;
        l.write_str(",\"original_audit\":")?;
        original_line(l, Some(&r.original_audit))?;
        l.write_str("}")?;
    } else {
        l.write_str("null")?;
    }
    l.write_str("}")
}
fn proof_line(l: &mut Line, ordinal: u64, q: &Acceptance) -> fmt::Result {
    write!(
        l,
        "{{\"schema\":8,\"kind\":\"linear_proof\",\"ordinal\":{ordinal},\"gauge\":"
    )?;
    gauge_prefix(l, Some(&q.gauge))?;
    l.write_str(",\"canonical\":")?;
    canonical_prefix(l, Some(&q.canonical))?;
    l.write_str(",\"terminal_factor\":")?;
    factor_line(l, Some(&q.terminal_factor))?;
    l.write_str(",\"directions\":")?;
    directions_line(
        l,
        Some(&q.directions),
        Some(q.acceptance.acceptance.nonlinear.work.solver),
    )?;
    l.write_str("}\n")
}
fn opt_num<T: fmt::Display>(l: &mut Line, x: Option<T>) -> fmt::Result {
    match x {
        Some(v) => write!(l, "{v}"),
        None => l.write_str("null"),
    }
}
fn opt_debug<T: fmt::Debug>(l: &mut Line, x: Option<T>) -> fmt::Result {
    match x {
        Some(v) => write!(l, "\"{v:?}\""),
        None => l.write_str("null"),
    }
}

#[derive(Clone, Copy)]
enum FailureLane<'a> {
    None,
    Lower,
    Policy(&'a NativeMnaGeneralPolicyErrorV1),
    Direction(&'a DirectionError),
    Diagnostic(&'a DiagnosticCause),
}
struct GeneralFailureMeta<'a> {
    base: FailureMeta<'a>,
    gauge: Option<&'a NativeMnaVoltageGaugeReceiptV1>,
    canonical: Option<&'a NativeMnaOpenCanonicalReceiptV1>,
    terminal_factor: Option<&'a NativeCscLuFactorReceiptV1>,
    directions: Option<&'a Directions>,
    solver: Option<u128>,
    lane: FailureLane<'a>,
}
fn nonlinear_work(c: &NativeMnaInitialAcceptanceCompletedV1) -> Option<u128> {
    c.nonlinear.as_ref().map(|r| r.work.solver)
}
fn lower_work(e: &AE) -> Option<u128> {
    match e {
        AE::Acceptance { error, .. } => nonlinear_work(&error.completed).or(match &error.cause {
            NativeMnaInitialAcceptanceCauseV1::Nonlinear(e) => Some(e.work.solver),
            _ => None,
        }),
        _ => None,
    }
}
impl<'a> GeneralFailureMeta<'a> {
    fn new(class: &'static str) -> Self {
        Self {
            base: FailureMeta::new(class),
            gauge: None,
            canonical: None,
            terminal_factor: None,
            directions: None,
            solver: None,
            lane: FailureLane::None,
        }
    }
    fn diagnostic(
        &mut self,
        c: &'a DiagnosticCause,
        completed: &NativeMnaInitialAcceptanceCompletedV1,
    ) {
        self.base.cause = "general_diagnostic";
        self.base.lower_stage = Some(match c {
            DiagnosticCause::Gauge(_) | DiagnosticCause::Floating => "gauge",
            DiagnosticCause::Canonical { .. } => "canonical",
            DiagnosticCause::Factor(_) => "factor",
            DiagnosticCause::Invariant => "invariant",
        });
        self.lane = FailureLane::Diagnostic(c);
        self.solver = nonlinear_work(completed);
    }
    fn direction(
        &mut self,
        p: &'a DirectionError,
        completed: &NativeMnaInitialAcceptanceCompletedV1,
    ) {
        self.base.cause = "general_direction";
        self.base.lower_stage = Some("direction");
        self.lane = FailureLane::Direction(p);
        self.solver = nonlinear_work(completed);
    }
    fn policy(
        &mut self,
        p: &'a NativeMnaGeneralPolicyErrorV1,
        completed: &NativeMnaInitialAcceptanceCompletedV1,
    ) {
        self.base.cause = "general_policy";
        self.base.lower_stage = Some("policy");
        self.lane = FailureLane::Policy(p);
        self.solver = nonlinear_work(completed);
    }
    fn acceptance(&mut self, e: &'a NativeMnaDrivenGeneralAcceptanceErrorV1) {
        self.gauge = e.gauge.as_ref();
        self.canonical = e.canonical.as_ref();
        self.terminal_factor = e.terminal_factor.as_ref();
        self.directions = Some(&e.directions);
        match &e.cause {
            GeneralCause::Lower(error) => {
                self.base.acceptance(error);
                self.lane = FailureLane::Lower;
                self.solver = lower_work(error);
            }
            GeneralCause::Policy {
                completed, error, ..
            } => self.policy(error, completed),
            GeneralCause::Direction {
                completed,
                progress,
                ..
            } => self.direction(progress, completed),
            GeneralCause::Diagnostic {
                completed, cause, ..
            } => self.diagnostic(cause, completed),
        }
    }
    fn event(&mut self, e: &'a NativeMnaDrivenGeneralEventAcceptanceErrorV1) {
        self.gauge = e.gauge.as_ref();
        self.canonical = e.canonical.as_ref();
        self.terminal_factor = e.terminal_factor.as_ref();
        self.directions = Some(&e.directions);
        match &e.cause {
            EventCause::Lower(error) => {
                self.lane = FailureLane::Lower;
                match error {
                    EE::OldProgram { error } => {
                        self.base.cause = "old_program";
                        self.base.drive_cause(error, true);
                    }
                    EE::RightProgram { error } => {
                        self.base.cause = "right_program";
                        self.base.drive_cause(error, true);
                    }
                    EE::Lower { error } => {
                        self.base.acceptance(error);
                        self.solver = lower_work(error);
                    }
                }
            }
            EventCause::Policy {
                completed, error, ..
            } => self.policy(error, completed),
            EventCause::Direction {
                completed,
                progress,
                ..
            } => self.direction(progress, completed),
            EventCause::Diagnostic {
                completed, cause, ..
            } => self.diagnostic(cause, completed),
        }
    }
    fn from_error(e: &'a GeneralRosterError) -> Self {
        match e {
            GeneralRosterError::Auth { cause } => {
                let mut m = Self::new("auth");
                m.base.roster_cause(cause);
                m
            }
            GeneralRosterError::Select {
                schedule_selection,
                active_work,
                cause,
            } => {
                let mut m = Self::new("roster_select");
                m.base.schedule = Some(schedule_selection);
                m.base.lookup = active_work.as_ref();
                m.base.roster_cause(cause);
                m
            }
            GeneralRosterError::Timed { selection, error } => {
                let mut m = match error {
                    GeneralTimedError::Schedule { error } => {
                        let mut m = Self::new("schedule");
                        m.base.schedule_cause(error, false);
                        m
                    }
                    GeneralTimedError::Program { error } => {
                        let mut m = Self::new("program");
                        m.base.drive_cause(error, false);
                        m
                    }
                    GeneralTimedError::Initial { selection, error } => {
                        let mut m = Self::new("initial");
                        m.base.schedule = Some(selection);
                        m.acceptance(error);
                        m
                    }
                    GeneralTimedError::Input { selection, code } => {
                        let mut m = Self::new("input");
                        m.base.schedule = selection.as_ref();
                        m.base.cause = "input";
                        m.base.code = Some(Code::Timed(*code));
                        m
                    }
                    GeneralTimedError::Advance { selection, error } => {
                        let mut m = Self::new("advance");
                        m.base.schedule = Some(selection);
                        m.acceptance(error);
                        m
                    }
                    GeneralTimedError::Event { selection, error } => {
                        let mut m = Self::new("event");
                        m.base.schedule = Some(selection);
                        m.event(error);
                        m
                    }
                };
                m.base.roster = selection.as_ref();
                m
            }
        }
    }
}
struct GeneralPrefixWire<'a>(&'a GeneralFailureMeta<'a>);
impl GeneralPrefixWire<'_> {
    fn encode(&self, l: &mut Line, attempted: Option<u64>) -> fmt::Result {
        let m = self.0;
        l.write_str("{\"schema\":8,\"kind\":\"linear_failure_prefix\",\"attempted_ordinal\":")?;
        optional(l, attempted)?;
        l.write_str(",\"gauge\":")?;
        gauge_prefix(l, m.gauge)?;
        l.write_str(",\"canonical\":")?;
        canonical_prefix(l, m.canonical)?;
        l.write_str(",\"terminal_factor\":")?;
        factor_line(l, m.terminal_factor)?;
        l.write_str(",\"directions\":")?;
        directions_line(l, m.directions, m.solver)?;
        l.write_str("}\n")
    }
}
struct GeneralActiveWire<'a>(&'a GeneralFailureMeta<'a>);
impl GeneralActiveWire<'_> {
    fn encode(&self, l: &mut Line, attempted: Option<u64>) -> fmt::Result {
        l.write_str("{\"schema\":8,\"kind\":\"linear_failure_active\",\"attempted_ordinal\":")?;
        optional(l, attempted)?;
        let lane = match self.0.lane {
            FailureLane::None => "none",
            FailureLane::Lower => "lower",
            FailureLane::Policy(_) => "policy",
            FailureLane::Direction(_) => "direction",
            FailureLane::Diagnostic(_) => "diagnostic",
        };
        write!(l, ",\"lane\":\"{lane}\",\"active_direction\":")?;
        if let FailureLane::Direction(r) = self.0.lane {
            l.write_str("{\"input_x_owner\":")?;
            owner(l, r.input.x_owner_id)?;
            l.write_str(",\"canonical\":")?;
            canonical_prefix(l, r.original_csc.as_ref())?;
            l.write_str(",\"rhs_owner\":")?;
            optional_owner(l, r.negative_rhs.as_ref().map(|r| r.owner))?;
            l.write_str(",\"factor\":")?;
            factor_line(l, r.factor.as_ref())?;
            l.write_str(",\"solve\":")?;
            solve_line(l, r.solve.as_ref())?;
            l.write_str(",\"original_audit\":")?;
            original_line(l, r.original_audit.as_ref())?;
            l.write_str("}")?;
        } else {
            l.write_str("null")?;
        }
        l.write_str(",\"cause\":")?;
        match self.0.lane {
            FailureLane::None | FailureLane::Lower => l.write_str("null")?,
            FailureLane::Policy(e) => {
                write!(
                    l,
                    "{{\"kind\":\"policy\",\"code\":\"{:?}\",\"raw_word\":",
                    e.code
                )?;
                optional_bits(l, e.raw_word)?;
                write!(
                    l,
                    ",\"prepaid\":{},\"authorized\":{}}}",
                    e.work.prepaid, e.work.authorized
                )?;
            }
            FailureLane::Direction(e) => direction_cause(l, &e.cause)?,
            FailureLane::Diagnostic(e) => diagnostic_cause(l, e)?,
        }
        l.write_str("}\n")
    }
}
struct GeneralFailureWire;
impl FailureWire for GeneralFailureWire {
    const SCHEMA: u8 = 8;
    fn append_diagnostic(self, _: &mut Line) -> fmt::Result {
        Ok(())
    }
}
fn csc_error(l: &mut Line, e: &CscErrorV1, prepaid: u128) -> fmt::Result {
    l.write_str("{\"kind\":\"canonical\",\"class\":")?;
    match e {
        CscErrorV1::Input(v) => {
            write!(
                l,
                "\"input\",\"code\":\"{:?}\",\"operand\":\"{:?}\",\"index\":",
                v.code, v.operand
            )?;
            optional(l, v.index)?;
            l.write_str(",\"column\":")?;
            optional(l, v.column)?;
            l.write_str(",\"raw_word\":")?;
            optional_bits(l, v.raw_word)?;
            l.write_str(",\"need\":")?;
            opt_num(l, v.need)?;
            l.write_str(",\"cap\":")?;
            opt_num(l, v.cap)?;
        }
        CscErrorV1::Ledger(v) => {
            write!(
                l,
                "\"ledger\",\"code\":\"{:?}\",\"operand\":null,\"index\":null,\"column\":null,\"raw_word\":null,\"need\":",
                v.code
            )?;
            opt_num(l, v.need)?;
            l.write_str(",\"cap\":")?;
            opt_num(l, v.cap)?;
        }
    }
    write!(l, ",\"prepaid\":{prepaid}}}")
}
fn f64_error(l: &mut Line, e: &F64ErrorV1) -> fmt::Result {
    l.write_str("{\"kind\":\"negative_rhs\",\"class\":")?;
    match e {
        F64ErrorV1::Input(v) => {
            write!(
                l,
                "\"input\",\"code\":\"{:?}\",\"operand\":\"{:?}\",\"index\":",
                v.code, v.operand
            )?;
            optional(l, v.index)?;
            l.write_str(",\"raw_word\":")?;
            optional_bits(l, v.raw_word)?;
            l.write_str(",\"need\":")?;
            opt_num(l, v.need)?;
            l.write_str(",\"cap\":")?;
            opt_num(l, v.cap)?;
        }
        F64ErrorV1::Ledger(v) => {
            write!(
                l,
                "\"ledger\",\"code\":\"{:?}\",\"operand\":null,\"index\":null,\"raw_word\":null,\"need\":",
                v.code
            )?;
            opt_num(l, v.need)?;
            l.write_str(",\"cap\":")?;
            opt_num(l, v.cap)?;
        }
    }
    l.write_str("}")
}
fn site_line(
    l: &mut Line,
    row: Option<u64>,
    column: Option<u64>,
    slot: Option<u64>,
    index: Option<u64>,
) -> fmt::Result {
    l.write_str("{\"row\":")?;
    optional(l, row)?;
    l.write_str(",\"column\":")?;
    optional(l, column)?;
    l.write_str(",\"slot\":")?;
    optional(l, slot)?;
    l.write_str(",\"index\":")?;
    optional(l, index)?;
    l.write_str("}")
}
fn defect_cause(l: &mut Line, e: &NativeCscDefectCauseV1) -> fmt::Result {
    match e {
        NativeCscDefectCauseV1::Input {
            operand,
            code,
            site,
            raw_word,
            need,
            cap,
        } => {
            write!(
                l,
                ",\"cause\":\"input\",\"code\":\"{code:?}\",\"operand\":\"{operand:?}\",\"role\":null,\"phase\":null,\"site\":"
            )?;
            site_line(l, site.row, site.column, site.slot, site.index)?;
            l.write_str(",\"raw_word\":")?;
            optional_bits(l, *raw_word)?;
            l.write_str(",\"need\":")?;
            opt_num(l, *need)?;
            l.write_str(",\"cap\":")?;
            opt_num(l, *cap)
        }
        NativeCscDefectCauseV1::Ledger {
            role,
            phase,
            site,
            error,
        } => {
            write!(
                l,
                ",\"cause\":\"ledger\",\"code\":\"{:?}\",\"operand\":null,\"role\":",
                error.code
            )?;
            opt_debug(l, *role)?;
            l.write_str(",\"phase\":")?;
            opt_debug(l, *phase)?;
            l.write_str(",\"site\":")?;
            site_line(l, site.row, site.column, site.slot, site.index)?;
            l.write_str(",\"raw_word\":null,\"need\":")?;
            opt_num(l, error.need)?;
            l.write_str(",\"cap\":")?;
            opt_num(l, error.cap)
        }
        NativeCscDefectCauseV1::Numeric { code, site } => {
            write!(
                l,
                ",\"cause\":\"numeric\",\"code\":\"{code:?}\",\"operand\":null,\"role\":null,\"phase\":null,\"site\":"
            )?;
            site_line(l, site.row, site.column, site.slot, site.index)?;
            l.write_str(",\"raw_word\":null,\"need\":null,\"cap\":null")
        }
    }
}
fn lu_error(l: &mut Line, e: &NativeCscLuErrorV1) -> fmt::Result {
    write!(l, "{{\"stage\":\"{:?}\",\"site\":", e.stage)?;
    site_line(l, e.site.row, e.site.column, e.site.slot, e.site.index)?;
    let op = match e.progress {
        NativeCscLuProgressV1::Factor(_) => "factor",
        NativeCscLuProgressV1::Solve(_) => "solve",
    };
    write!(l, ",\"operation\":\"{op}\",\"cause\":")?;
    match &e.cause {
        NativeCscLuCauseV1::Input {
            code,
            raw_word,
            need,
            cap,
        } => {
            write!(
                l,
                "{{\"kind\":\"input\",\"code\":\"{code:?}\",\"raw_word\":"
            )?;
            optional_bits(l, *raw_word)?;
            l.write_str(",\"need\":")?;
            opt_num(l, *need)?;
            l.write_str(",\"cap\":")?;
            opt_num(l, *cap)?;
        }
        NativeCscLuCauseV1::Numeric {
            code,
            raw_word,
            bound_bits,
        } => {
            write!(
                l,
                "{{\"kind\":\"numeric\",\"code\":\"{code:?}\",\"raw_word\":"
            )?;
            optional_bits(l, *raw_word)?;
            l.write_str(",\"bound_bits\":")?;
            if let Some(b) = bound_bits {
                l.write_str("[")?;
                bits(l, b[0])?;
                l.write_str(",")?;
                bits(l, b[1])?;
                l.write_str("]")?;
            } else {
                l.write_str("null")?;
            }
        }
        NativeCscLuCauseV1::Ledger { role, phase, error } => {
            l.write_str("{\"kind\":\"ledger\",\"role\":")?;
            opt_debug(l, *role)?;
            l.write_str(",\"phase\":")?;
            opt_debug(l, *phase)?;
            write!(l, ",\"code\":\"{:?}\",\"need\":", error.code)?;
            opt_num(l, error.need)?;
            l.write_str(",\"cap\":")?;
            opt_num(l, error.cap)?;
        }
        NativeCscLuCauseV1::Defect { stage, cause } => {
            write!(l, "{{\"kind\":\"defect\",\"stage\":\"{stage:?}\"")?;
            defect_cause(l, cause)?;
        }
        NativeCscLuCauseV1::Residual {
            evidence,
            tolerance_bits,
        } => {
            l.write_str("{\"kind\":\"residual\",\"evidence\":")?;
            audit_line(l, evidence)?;
            l.write_str(",\"tolerance_bits\":")?;
            bits(l, *tolerance_bits)?;
        }
    }
    write!(
        l,
        "}},\"prepaid\":{},\"authorized\":{}}}",
        e.work.prepaid, e.work.authorized
    )
}
fn lu_failure(l: &mut Line, kind: &str, e: &NativeCscLuErrorV1) -> fmt::Result {
    write!(l, "{{\"kind\":\"{kind}\",\"error\":")?;
    lu_error(l, e)?;
    l.write_str("}")
}

fn audit_error(l: &mut Line, e: &NativeMnaCorrectionAuditErrorV1) -> fmt::Result {
    use NativeMnaCorrectionAuditErrorV1 as A;
    l.write_str("{\"kind\":\"original_audit\",\"class\":")?;
    let w = match e {
        A::Ledger { index, error, work } => {
            write!(
                l,
                "\"ledger\",\"code\":\"{:?}\",\"row\":null,\"column\":null,\"slot\":null,\"index\":",
                error.code
            )?;
            optional(l, *index)?;
            l.write_str(",\"role\":null,\"phase\":null,\"unit\":null,\"lower_bits\":null,\"upper_bits\":null,\"scale_lower_bits\":null,\"threshold_bits\":null,\"requested_bytes\":null,\"actual_capacity_bytes\":null")?;
            work
        }
        A::Native {
            role,
            native_phase,
            error,
            requested_bytes,
            actual_capacity_bytes,
            work,
        } => {
            write!(
                l,
                "\"native\",\"code\":\"{:?}\",\"row\":null,\"column\":null,\"slot\":null,\"index\":null,\"role\":",
                error.code
            )?;
            opt_debug(l, *role)?;
            write!(
                l,
                ",\"phase\":\"{native_phase:?}\",\"unit\":null,\"lower_bits\":null,\"upper_bits\":null,\"scale_lower_bits\":null,\"threshold_bits\":null,\"requested_bytes\":{requested_bytes},\"actual_capacity_bytes\":"
            )?;
            optional(l, *actual_capacity_bytes)?;
            work
        }
        A::Arithmetic {
            row,
            column,
            slot,
            work,
        } => {
            l.write_str("\"arithmetic\",\"code\":null,\"row\":")?;
            optional(l, *row)?;
            l.write_str(",\"column\":")?;
            optional(l, *column)?;
            l.write_str(",\"slot\":")?;
            optional(l, *slot)?;
            l.write_str(",\"index\":null,\"role\":null,\"phase\":null,\"unit\":null,\"lower_bits\":null,\"upper_bits\":null,\"scale_lower_bits\":null,\"threshold_bits\":null,\"requested_bytes\":null,\"actual_capacity_bytes\":null")?;
            work
        }
        A::RowUnit { row, work } => {
            write!(
                l,
                "\"row_unit\",\"code\":null,\"row\":{row},\"column\":null,\"slot\":null,\"index\":null,\"role\":null,\"phase\":null,\"unit\":null,\"lower_bits\":null,\"upper_bits\":null,\"scale_lower_bits\":null,\"threshold_bits\":null,\"requested_bytes\":null,\"actual_capacity_bytes\":null"
            )?;
            work
        }
        A::Residual {
            row,
            unit,
            lower_bits,
            upper_bits,
            scale_lower_bits,
            threshold_bits,
            work,
        } => {
            let u = match unit {
                NativeMnaResidualUnitV1::Ampere => "A",
                NativeMnaResidualUnitV1::Volt => "V",
            };
            write!(
                l,
                "\"residual\",\"code\":null,\"row\":{row},\"column\":null,\"slot\":null,\"index\":null,\"role\":null,\"phase\":null,\"unit\":\"{u}\",\"lower_bits\":"
            )?;
            bits(l, *lower_bits)?;
            l.write_str(",\"upper_bits\":")?;
            bits(l, *upper_bits)?;
            l.write_str(",\"scale_lower_bits\":")?;
            bits(l, *scale_lower_bits)?;
            l.write_str(",\"threshold_bits\":")?;
            bits(l, *threshold_bits)?;
            l.write_str(",\"requested_bytes\":null,\"actual_capacity_bytes\":null")?;
            work
        }
    };
    write!(
        l,
        ",\"prepaid\":{},\"authorized\":{}}}",
        w.prepaid, w.authorized
    )
}
fn gauge_error(l: &mut Line, e: &NativeMnaVoltageGaugeErrorV1) -> fmt::Result {
    use NativeMnaVoltageGaugeCauseV1 as G;
    write!(
        l,
        "{{\"kind\":\"gauge\",\"error\":{{\"stage\":\"{:?}\",\"record\":",
        e.stage
    )?;
    optional(l, e.site.record)?;
    l.write_str(",\"node\":")?;
    optional(l, e.site.node)?;
    l.write_str(",\"index\":")?;
    // The receipt's site takes precedence; authentication may also supply an index.
    let auth_index = match e.cause {
        G::AuthenticationInput { index, .. } => index,
        _ => None,
    };
    optional(l, e.site.index.or(auth_index))?;
    l.write_str(",\"class\":")?;
    match e.cause {
        G::AuthenticationInput {
            code,
            operand,
            raw_word,
            need,
            cap,
            ..
        } => {
            write!(
                l,
                "\"authentication_input\",\"code\":\"{code:?}\",\"operand\":\"{operand:?}\",\"role\":null,\"phase\":null,\"raw_word\":"
            )?;
            optional_bits(l, raw_word)?;
            l.write_str(",\"need\":")?;
            opt_num(l, need)?;
            l.write_str(",\"cap\":")?;
            opt_num(l, cap)?;
        }
        G::Ledger { error } => {
            write!(
                l,
                "\"ledger\",\"code\":\"{:?}\",\"operand\":null,\"role\":null,\"phase\":null,\"raw_word\":null,\"need\":",
                error.code
            )?;
            opt_num(l, error.need)?;
            l.write_str(",\"cap\":")?;
            opt_num(l, error.cap)?;
        }
        G::Native { role, phase, error } => {
            write!(
                l,
                "\"native\",\"code\":\"{:?}\",\"operand\":null,\"role\":",
                error.code
            )?;
            opt_debug(l, role)?;
            write!(l, ",\"phase\":\"{phase:?}\",\"raw_word\":null,\"need\":")?;
            opt_num(l, error.need)?;
            l.write_str(",\"cap\":")?;
            opt_num(l, error.cap)?;
        }
        G::Representation | G::Invariant => {
            let class = if matches!(e.cause, G::Representation) {
                "representation"
            } else {
                "invariant"
            };
            write!(
                l,
                "\"{class}\",\"code\":null,\"operand\":null,\"role\":null,\"phase\":null,\"raw_word\":null,\"need\":null,\"cap\":null"
            )?;
        }
    }
    write!(
        l,
        ",\"open_devices\":{},\"prepaid\":{},\"authorized\":{}}}}}",
        e.open_devices, e.work.prepaid, e.work.authorized
    )
}
fn direction_cause(l: &mut Line, e: &DirectionCause) -> fmt::Result {
    match e {
        DirectionCause::Canonical { error, prepaid } => csc_error(l, error, *prepaid),
        DirectionCause::NegativeRhs(e) => f64_error(l, e),
        DirectionCause::Factor(e) => lu_failure(l, "factor", e),
        DirectionCause::Solve(e) => lu_failure(l, "solve", e),
        DirectionCause::OriginalAudit(e) => audit_error(l, e),
        DirectionCause::Invariant => l.write_str("{\"kind\":\"invariant\"}"),
        DirectionCause::Ledger(e) => {
            write!(
                l,
                "{{\"kind\":\"ledger\",\"code\":\"{:?}\",\"need\":",
                e.code
            )?;
            opt_num(l, e.need)?;
            l.write_str(",\"cap\":")?;
            opt_num(l, e.cap)?;
            l.write_str("}")
        }
    }
}
fn diagnostic_cause(l: &mut Line, e: &DiagnosticCause) -> fmt::Result {
    match e {
        DiagnosticCause::Gauge(e) => gauge_error(l, e),
        DiagnosticCause::Floating => l.write_str("{\"kind\":\"floating\"}"),
        DiagnosticCause::Canonical { error, prepaid } => csc_error(l, error, *prepaid),
        DiagnosticCause::Factor(e) => lu_failure(l, "factor", e),
        DiagnosticCause::Invariant => l.write_str("{\"kind\":\"invariant\"}"),
    }
}
fn failure_scope(host: &Host<'_, '_, '_, '_>, extra: &Cell<GeneralExtra>, f: F) -> Out<()> {
    let p = host.observer.progress;
    let x = extra.get();
    if p.active_ordinal.is_some()
        || p.state_begin_emitted
        || p.accepted_prefix != p.emitted_prefix
        || p.committed_event_prefix != p.emitted_event_prefix
        || p.failure_emitted
        || p.footer_emitted
        || x.linear_proofs_flushed != p.emitted_prefix
    {
        return Err(invariant(f));
    }
    Ok(())
}
#[inline(never)]
fn general_failure(
    host: &mut Host<'_, '_, '_, '_>,
    session: &GeneralSession<'_, '_, '_, '_, '_>,
    extra: &Cell<GeneralExtra>,
    attempted: Option<u64>,
) -> Out<()> {
    let base = F::Failure {
        attempted_ordinal: attempted,
    };
    let e = session.last_step_error.as_ref().ok_or(invariant(base))?;
    let meta = GeneralFailureMeta::from_error(e);
    let f = F::LinearFailurePrefix {
        attempted_ordinal: attempted,
    };
    failure_scope(host, extra, f)?;
    let mut x = extra.get();
    if x.failure_prefix_flushed || x.failure_active_flushed {
        return Err(invariant(f));
    }
    x.failure_prefix_flushed = true;
    host.line_after_flush(
        f,
        640,
        host.observer.progress,
        |l| GeneralPrefixWire(&meta).encode(l, attempted),
        || extra.set(x),
    )?;
    let f = F::LinearFailureActive {
        attempted_ordinal: attempted,
    };
    failure_scope(host, extra, f)?;
    let mut x = extra.get();
    if !x.failure_prefix_flushed || x.failure_active_flushed {
        return Err(invariant(f));
    }
    x.failure_active_flushed = true;
    host.line_after_flush(
        f,
        768,
        host.observer.progress,
        |l| GeneralActiveWire(&meta).encode(l, attempted),
        || extra.set(x),
    )?;
    failure_scope(host, extra, base)?;
    let x = extra.get();
    if !x.failure_prefix_flushed || !x.failure_active_flushed {
        return Err(invariant(base));
    }
    let mut next = host.observer.progress;
    next.failure_emitted = true;
    let current = session.runner().current_descriptor().state.step_index;
    host.line(base, 256, next, |l| {
        failure_line(l, attempted, current, &meta.base, GeneralFailureWire)
    })
}

#[inline(never)]
fn general_initial_group(
    host: &mut Host<'_, '_, '_, '_>,
    session: &GeneralSession<'_, '_, '_, '_, '_>,
    extra: &Cell<GeneralExtra>,
    initial: &GeneralInitial,
) -> Out<()> {
    let d = session.runner().current_descriptor();
    let e = session.evidence();
    let linear = session.linear_policy();
    if d.state.step_index != 0
        || d.state.time_bits != e.schedule.descriptor.first_time_bits
        || d.program != e.initial_program.descriptor
        || d.state.method != Method::Initial
        || session.runner().active_program() != d.program
        || session.runner().older_descriptor().is_some()
        || initial.acceptance.linear != linear
    {
        return Err(invariant(F::Header));
    }
    let m = timed_acceptance_meta(d, &initial.acceptance.acceptance).ok_or(invariant(F::Header))?;
    let wire = GeneralWire {
        acceptance: &initial.acceptance,
        extra,
    };
    validate_common(
        e,
        &d,
        session.runner().current_as_slice(),
        &m,
        &initial.selection,
        None,
        host.resolved,
        F::Header,
        wire,
    )?;
    let mut next = host.observer.progress;
    next.header_emitted = true;
    let r = host.resolved;
    host.line(F::Header, 384, next, |l| {
        header::<8>(l, e, &d, r, |l| policy_object(l, &linear))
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
        wire,
    )
}
#[inline(never)]
fn general_advanced_group(
    host: &mut Host<'_, '_, '_, '_>,
    session: &GeneralSession<'_, '_, '_, '_, '_>,
    extra: &Cell<GeneralExtra>,
    before: Desc,
    older_before: Option<Desc>,
    pull: &GeneralPull<'_>,
) -> Out<()> {
    let d = session.runner().current_descriptor();
    let f = F::StateBegin {
        ordinal: d.state.step_index,
    };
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
        || session.runner().active_program() != d.program
    {
        return Err(invariant(f));
    }
    let (selection, acceptance, older) = match &pull.outcome {
        GeneralOutcome::Advanced {
            selection,
            acceptance,
            retired,
        } => {
            if pull.selection.is_some()
                || d.program != before.program
                || f64::from_bits(d.state.time_bits) <= f64::from_bits(before.state.time_bits)
                || session.runner().older_descriptor() != Some(before)
                || retired.as_ref().map(|v| v.descriptor()) != older_before
                || acceptance.previous_lineage_id != Some(before.state.lineage_id)
            {
                return Err(invariant(f));
            }
            match d.state.method {
                Method::BackwardEuler if acceptance.older_lineage_id.is_none() => {
                    (selection, acceptance, None)
                }
                Method::Bdf2
                    if older_before.map(|v| v.state.lineage_id) == acceptance.older_lineage_id
                        && acceptance.older_lineage_id.is_some() =>
                {
                    (selection, acceptance, acceptance.older_lineage_id)
                }
                _ => return Err(invariant(f)),
            }
        }
        GeneralOutcome::Event {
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
                || acceptance.acceptance.previous_lineage_id != Some(before.state.lineage_id)
                || acceptance.acceptance.older_lineage_id.is_some()
            {
                return Err(invariant(f));
            }
            (selection, &acceptance.acceptance, None)
        }
        GeneralOutcome::Finished { .. } => return Err(invariant(f)),
    };
    let linear = session.linear_policy();
    if acceptance.linear != linear {
        return Err(invariant(f));
    }
    let m = timed_acceptance_meta(d, &acceptance.acceptance).ok_or(invariant(f))?;
    state(
        host,
        session.evidence(),
        d,
        session.runner().current_as_slice(),
        &m,
        older,
        selection,
        pull.selection.as_ref(),
        GeneralWire { acceptance, extra },
    )
}
impl<'s, 'r, 'a, 'j, 'c> ObservationLane<'j, 'c> for GeneralLane<'_, 's, 'r, 'a, 'j, 'c> {
    type Initial = GeneralInitial;
    type Pull = GeneralPull<'j>;
    fn live_job(&self) -> &'j JobBudgetV1 {
        self.session.job
    }
    fn live_cancel(&self) -> &'c AtomicBool {
        self.session.cancel
    }
    fn evidence(&self) -> &Evidence {
        self.session.evidence()
    }
    fn current(&self) -> Desc {
        self.session.runner().current_descriptor()
    }
    fn older(&self) -> Option<Desc> {
        self.session.runner().older_descriptor()
    }
    fn confirmed(&self) -> bool {
        self.session.terminal_confirmed()
    }
    fn active_matches(&self, p: &NativeMnaDriveProgramDescriptorV1) -> bool {
        &self.session.runner().active_program() == p
    }
    fn diode_devices(i: &Self::Initial) -> u64 {
        i.acceptance
            .acceptance
            .acceptance
            .physical
            .physical
            .diode
            .map_or(0, |d| d.device_count)
    }
    fn step_lane(&mut self) -> Result<Self::Pull, ()> {
        self.session.step_actual()
    }
    fn finished(p: &Self::Pull) -> Option<(u64, bool)> {
        match &p.outcome {
            GeneralOutcome::Finished { last_step_index } => {
                Some((*last_step_index, p.selection.is_some()))
            }
            _ => None,
        }
    }
    fn emit_initial(&self, h: &mut Host<'_, '_, '_, '_>, i: &Self::Initial) -> Out<()> {
        general_initial_group(h, self.session, self.extra, i)
    }
    fn emit_advanced(
        &self,
        h: &mut Host<'_, '_, '_, '_>,
        b: Desc,
        o: Option<Desc>,
        p: &Self::Pull,
    ) -> Out<()> {
        general_advanced_group(h, self.session, self.extra, b, o, p)
    }
    fn emit_lane_failure(&self, h: &mut Host<'_, '_, '_, '_>, a: Option<u64>) -> Out<()> {
        general_failure(h, self.session, self.extra, a)
    }
    fn emit_footer(&self, h: &mut Host<'_, '_, '_, '_>, failed: bool) -> Out<()> {
        let p = h.observer.progress;
        let x = self.extra.get();
        if x.linear_proofs_flushed != p.emitted_prefix
            || x.failure_prefix_flushed != failed
            || x.failure_active_flushed != failed
        {
            return Err(invariant(F::End));
        }
        footer::<8>(h, self.current(), failed)
    }
}
impl general_plan::ScopedConsumer for GeneralObserver<'_> {
    fn consume_scoped(
        &mut self,
        session: &mut GeneralSession<'_, '_, '_, '_, '_>,
        fail: &general_plan::Failure,
    ) -> Result<(), NativePhysicsTextTimedPlanConsumerStopV1> {
        let initial = fail.initial.as_ref().expect("actual general Initial");
        let mut lane = GeneralLane {
            session,
            extra: &self.extra,
        };
        match self.observer.consume_actual_profile(&mut lane, initial) {
            Ok(false) => Ok(()),
            Ok(true) => Err(NativePhysicsTextTimedPlanConsumerStopV1),
            Err(e) => {
                self.observer.failure = Some(e);
                Err(NativePhysicsTextTimedPlanConsumerStopV1)
            }
        }
    }
}
pub fn quote_native_physics_text_general_timed_plan_observation_context_v1(
    options: GeneralOptions,
) -> R<ResourceContextQuoteV1> {
    let o = options.observation;
    if !valid_observation(o) {
        return Err(error(C::InvalidRequest));
    }
    quote_context_with_shell(
        ResourceRequestV1::ExplicitV1(o.limits),
        o.slots,
        NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1,
    )
}
#[inline(never)]
fn complete_general(
    observer: &GeneralObserver<'_>,
    fail: &mut general_plan::Failure,
    completed: bool,
) -> GeneralResult {
    let mut p = observer.progress();
    if p.common.accepted_prefix == 0 && fail.initial.is_some() {
        p.common.accepted_prefix = 1;
        p.common.current_step_index = Some(0);
        if let Some(s) = fail.summary.as_ref() {
            p.common.exhausted = s.exhausted;
        }
    }
    if completed {
        return Ok(NativePhysicsTextGeneralTimedPlanObservationRunReceiptV1 {
            file: general_plan::finish(fail, true).expect("actual successful general file"),
            progress: p,
        });
    }
    Err(NativePhysicsTextGeneralTimedPlanObservationRunErrorV1 {
        file: Some(general_plan::finish(fail, false).expect_err("actual general file failure")),
        output: observer.observer.failure,
        progress: p,
    })
}
pub fn run_native_physics_text_general_timed_plan_observation_v1(
    path: &Path,
    options: GeneralOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> GeneralResult {
    let o = options.observation;
    if !valid_observation(o) {
        return Err(NativePhysicsTextGeneralTimedPlanObservationRunErrorV1 {
            file: None,
            output: Some(opt(OC::InvalidOptions)),
            progress: GeneralProgress::default(),
        });
    }
    let mut observer = GeneralObserver {
        observer: Observer {
            options: o,
            writer,
            progress: P::default(),
            failure: None,
        },
        extra: Cell::new(GeneralExtra::default()),
    };
    let mut fail = general_plan::Failure::new(options.linear);
    let completed = general_plan::run_file::<
        NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1,
    >(
        path,
        Options {
            limits: o.limits,
            slots: o.slots,
            input_bytes: o.input_bytes,
        },
        &mut observer,
        cancel,
        &mut fail,
    )
    .is_ok();
    complete_general(&observer, &mut fail, completed)
}
const GENERAL_H: usize = size_of::<GeneralOptions>()
    + size_of::<GeneralObserver>()
    + size_of::<&mut GeneralObserver>()
    + size_of::<&general_plan::Failure>()
    + size_of::<O>();
const GENERAL_LANE: usize =
    size_of::<GeneralLane>() + size_of::<&mut GeneralLane>() + size_of::<&mut Observer>();
const GENERAL_STATE: usize = 2 * size_of::<GeneralWire>()
    + size_of::<Linear>()
    + size_of::<&Linear>()
    + 2 * size_of::<GeneralExtra>();
const GENERAL_FORM: usize = size_of::<GeneralFailureMeta>()
    + host_max([
        size_of::<GeneralPrefixWire>(),
        size_of::<GeneralActiveWire>(),
        size_of::<GeneralFailureWire>(),
    ])
    + size_of::<&FailureMeta>()
    + size_of::<&Cell<GeneralExtra>>()
    + 2 * size_of::<GeneralExtra>()
    + size_of::<Option<u128>>();
const GENERAL_OUT: usize = OUTPUT_ROLE - size_of::<FailureMeta>()
    + host_max([GENERAL_FORM, GENERAL_STATE])
    + 2 * size_of::<NativeCscLuRatioV1>()
    + size_of::<NativeCscLuSiteV1>()
    + size_of::<Option<u128>>()
    + 2 * size_of::<Option<u64>>();
pub const NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_OBSERVATION_METADATA_ROLES_V1: [usize; 4] = [
    NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_METADATA_SHELL_BYTES_V1 as usize + GENERAL_H,
    general_plan::SESSION_OUTER
        + GENERAL_H
        + GENERAL_LANE
        + size_of::<Result<GeneralPull, ()>>()
        + size_of::<Host>()
        + size_of::<Desc>()
        + size_of::<Option<Desc>>()
        + NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1 as usize,
    general_plan::SESSION_OUTER + GENERAL_H + GENERAL_LANE + size_of::<GeneralPull>() + GENERAL_OUT,
    general_plan::FILE_OUTER
        + GENERAL_H
        + size_of::<GeneralResult>()
        + size_of::<&mut general_plan::Failure>()
        + size_of::<bool>(),
];
pub const NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1: u64 = {
    let n = host_max(NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_OBSERVATION_METADATA_ROLES_V1);
    assert!(n as u128 <= u64::MAX as u128);
    n as u64
};

#[cfg(test)]
mod r_layout;
