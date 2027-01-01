//! Schema7 on the one paid timed-plan writer and actual open file roster.
#![allow(clippy::result_large_err)]
use super::super::open_plan;
use super::*;
type OpenSession<'s, 'r, 'a, 'j, 'c> = open_plan::Session<'s, 'r, 'a, 'j, 'c>;
type OpenInitial = NativeMnaDrivenOpenTimedEventInitialReceiptV1;
type OpenPull<'j> = NativeMnaDrivenOpenTimedEventRosterPullV1<'j>;
type OpenRosterError = NativeMnaDrivenOpenTimedEventRosterErrorV1;
type OpenTimedError = NativeMnaDrivenOpenTimedEventErrorV1;
type OpenAcceptance = NativeMnaDrivenOpenAcceptanceReceiptV1;
type DiagnosticProgress = NativeMnaOpenDiagnosticProgressV1;
type DiagnosticCause = NativeMnaOpenDiagnosticCauseV1;
use NativeMnaDrivenOpenTimedEventPullV1 as OpenOutcome;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePhysicsTextOpenTimedPlanObservationRunReceiptV1 {
    pub file: NativePhysicsTextOpenTimedPlanReceiptV1,
    pub progress: P,
}
#[derive(Debug)]
pub struct NativePhysicsTextOpenTimedPlanObservationRunErrorV1 {
    pub file: Option<NativePhysicsTextOpenTimedPlanRunErrorV1>,
    pub output: Option<OE>,
    pub progress: P,
}
type OpenResult = Result<
    NativePhysicsTextOpenTimedPlanObservationRunReceiptV1,
    NativePhysicsTextOpenTimedPlanObservationRunErrorV1,
>;

#[derive(Clone, Copy)]
struct OpenWire<'a>(&'a OpenAcceptance);
fn rank_proof_label(p: NativeCscRankProofV1) -> &'static str {
    match p {
        NativeCscRankProofV1::Singleton => "singleton",
        NativeCscRankProofV1::WeaklyChainedDominant => "weakly_chained_dominant",
    }
}
impl StateWire for OpenWire<'_> {
    const SCHEMA: u8 = 7;
    const PROGRAM_SCHEMA: u64 = 3;
    const EXTRA_WORK: u128 = 128;
    fn validate(self, d: &Desc) -> bool {
        let q = self.0;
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
            && m.shape.rows == d.state.source.unknowns
            && m.shape.cols == d.state.source.unknowns
            && m.nnz == f.numeric_nnz
            && [m.ptr_owner, m.row_owner] == f.numeric_coordinate_owner_ids
            && m.value_owner == f.output_owner_ids[2]
            && q.rank.matrix == *m
            && matches!(q.rank.outcome, NativeCscRankOutcomeV1::Proven { .. })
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
    fn append_proof(self, l: &mut Line) -> fmt::Result {
        let q = self.0;
        let NativeMnaVoltageGaugeOutcomeV1::Referenced { ground_root } = q.gauge.outcome else {
            return Err(fmt::Error);
        };
        let NativeCscRankOutcomeV1::Proven { proof } = q.rank.outcome else {
            return Err(fmt::Error);
        };
        let m = &q.canonical.matrix;
        write!(
            l,
            ",\"open_proof\":{{\"gauge\":\"referenced\",\"ground_root\":{ground_root},\"open_devices\":{},\"gauge_authorized\":{},\"csc_nnz\":{},\"csc_ptr_owner\":",
            q.gauge.open_devices, q.gauge.work.authorized, m.nnz
        )?;
        owner(l, m.ptr_owner)?;
        l.write_str(",\"csc_row_owner\":")?;
        owner(l, m.row_owner)?;
        l.write_str(",\"csc_value_owner\":")?;
        owner(l, m.value_owner)?;
        write!(
            l,
            ",\"canonical_prepaid\":{},\"rank\":\"{}\",\"rank_authorized\":{}}}",
            q.canonical.prepaid,
            rank_proof_label(proof),
            q.rank.work.authorized
        )
    }
}

#[derive(Clone, Copy)]
struct DiagnosticView<'a> {
    progress: &'a DiagnosticProgress,
    cause: Option<&'a DiagnosticCause>,
}
fn diagnostic_label(c: Option<&DiagnosticCause>) -> &'static str {
    match c {
        Some(DiagnosticCause::Gauge(_)) => "gauge_error",
        Some(DiagnosticCause::Floating) => "floating",
        Some(DiagnosticCause::Canonical { .. }) => "canonical_error",
        Some(DiagnosticCause::Rank(_)) => "rank_error",
        Some(DiagnosticCause::SingularWitness) => "singular_witness",
        Some(DiagnosticCause::Unproven) => "unproven",
        Some(DiagnosticCause::Invariant) => "invariant",
        None => "lower",
    }
}
fn diagnostic_stage(c: &DiagnosticCause) -> &'static str {
    match c {
        DiagnosticCause::Gauge(_) | DiagnosticCause::Floating => "gauge",
        DiagnosticCause::Canonical { .. } => "canonical",
        DiagnosticCause::Rank(_) | DiagnosticCause::SingularWitness | DiagnosticCause::Unproven => {
            "rank"
        }
        DiagnosticCause::Invariant => "invariant",
    }
}
fn actual_prefix(p: &DiagnosticProgress) -> bool {
    p.gauge.is_some() || p.canonical.is_some() || p.rank.is_some()
}
pub(super) fn gauge_prefix(
    l: &mut Line,
    q: Option<&NativeMnaVoltageGaugeReceiptV1>,
) -> fmt::Result {
    let Some(q) = q else {
        return l.write_str("null");
    };
    match q.outcome {
        NativeMnaVoltageGaugeOutcomeV1::Referenced { ground_root } => write!(
            l,
            "{{\"outcome\":\"referenced\",\"ground_root\":{ground_root}"
        )?,
        NativeMnaVoltageGaugeOutcomeV1::Floating {
            node,
            component_root,
            ground_root,
        } => write!(
            l,
            "{{\"outcome\":\"floating\",\"node\":{node},\"component_root\":{component_root},\"ground_root\":{ground_root}"
        )?,
    }
    write!(
        l,
        ",\"open_devices\":{},\"authorized\":{}}}",
        q.open_devices, q.work.authorized
    )
}
pub(super) fn canonical_prefix(
    l: &mut Line,
    q: Option<&NativeMnaOpenCanonicalReceiptV1>,
) -> fmt::Result {
    let Some(q) = q else {
        return l.write_str("null");
    };
    write!(
        l,
        "{{\"nnz\":{},\"prepaid\":{},\"ptr_owner\":",
        q.matrix.nnz, q.prepaid
    )?;
    owner(l, q.matrix.ptr_owner)?;
    l.write_str(",\"row_owner\":")?;
    owner(l, q.matrix.row_owner)?;
    l.write_str(",\"value_owner\":")?;
    owner(l, q.matrix.value_owner)?;
    l.write_str("}")
}
fn rank_site(l: &mut Line, s: NativeCscRankSiteV1) -> fmt::Result {
    l.write_str("{\"row\":")?;
    optional(l, s.row)?;
    l.write_str(",\"column\":")?;
    optional(l, s.column)?;
    l.write_str(",\"slot\":")?;
    optional(l, s.slot)?;
    l.write_str(",\"index\":")?;
    optional(l, s.index)?;
    l.write_str("}")
}
fn rank_prefix(l: &mut Line, q: Option<&NativeCscRankReceiptV1>) -> fmt::Result {
    let Some(q) = q else {
        return l.write_str("null");
    };
    match q.outcome {
        NativeCscRankOutcomeV1::Proven { proof } => write!(
            l,
            "{{\"outcome\":\"proven\",\"proof\":\"{}\"",
            rank_proof_label(proof)
        )?,
        NativeCscRankOutcomeV1::SingularWitness { code, site } => {
            write!(
                l,
                "{{\"outcome\":\"singular_witness\",\"code\":\"{code:?}\",\"site\":"
            )?;
            rank_site(l, site)?;
        }
        NativeCscRankOutcomeV1::Unproven { code, site } => {
            write!(
                l,
                "{{\"outcome\":\"unproven\",\"code\":\"{code:?}\",\"site\":"
            )?;
            rank_site(l, site)?;
        }
    }
    write!(l, ",\"authorized\":{}}}", q.work.authorized)
}
fn gauge_error(l: &mut Line, e: &NativeMnaVoltageGaugeErrorV1) -> fmt::Result {
    use NativeMnaVoltageGaugeCauseV1 as C;
    write!(l, "{{\"stage\":\"{:?}\",\"record\":", e.stage)?;
    optional(l, e.site.record)?;
    l.write_str(",\"node\":")?;
    optional(l, e.site.node)?;
    l.write_str(",\"index\":")?;
    optional(l, e.site.index)?;
    l.write_str(",\"cause\":")?;
    match &e.cause {
        C::AuthenticationInput { code, .. } => write!(l, "\"{code:?}\"")?,
        C::Ledger { error } | C::Native { error, .. } => write!(l, "\"{:?}\"", error.code)?,
        C::Representation => l.write_str("\"representation\"")?,
        C::Invariant => l.write_str("\"invariant\"")?,
    }
    write!(
        l,
        ",\"open_devices\":{},\"authorized\":{}}}",
        e.open_devices, e.work.authorized
    )
}
fn rank_error(l: &mut Line, e: &NativeCscRankErrorV1) -> fmt::Result {
    use NativeCscRankCauseV1 as C;
    write!(l, "{{\"stage\":\"{:?}\",\"site\":", e.stage)?;
    rank_site(l, e.site)?;
    l.write_str(",\"cause\":")?;
    match &e.cause {
        C::Input { code, .. } => write!(l, "\"{code:?}\"")?,
        C::Ledger { error } | C::Native { error, .. } => write!(l, "\"{:?}\"", error.code)?,
    }
    write!(l, ",\"authorized\":{}}}", e.work.authorized)
}
fn diagnostic_active(l: &mut Line, c: Option<&DiagnosticCause>) -> fmt::Result {
    match c {
        Some(DiagnosticCause::Gauge(e)) => gauge_error(l, e),
        Some(DiagnosticCause::Rank(e)) => rank_error(l, e),
        Some(DiagnosticCause::Canonical { error, prepaid }) => {
            write!(l, "{{\"prepaid\":{prepaid},\"cause\":")?;
            match error {
                CscErrorV1::Ledger(e) => write!(l, "\"{:?}\"", e.code)?,
                CscErrorV1::Input(e) => write!(l, "\"{:?}\"", e.code)?,
            }
            l.write_str("}")
        }
        _ => l.write_str("null"),
    }
}
struct OpenFailureWire<'a>(Option<DiagnosticView<'a>>);
impl FailureWire for OpenFailureWire<'_> {
    const SCHEMA: u8 = 7;
    fn append_diagnostic(self, l: &mut Line) -> fmt::Result {
        l.write_str(",\"open_diagnostic\":")?;
        let Some(v) = self.0 else {
            return l.write_str("null");
        };
        write!(
            l,
            "{{\"cause\":\"{}\",\"gauge\":",
            diagnostic_label(v.cause)
        )?;
        gauge_prefix(l, v.progress.gauge.as_ref())?;
        l.write_str(",\"canonical\":")?;
        canonical_prefix(l, v.progress.canonical.as_ref())?;
        l.write_str(",\"rank\":")?;
        rank_prefix(l, v.progress.rank.as_ref())?;
        l.write_str(",\"active\":")?;
        diagnostic_active(l, v.cause)?;
        l.write_str("}")
    }
}
struct OpenFailureMeta<'a> {
    base: FailureMeta<'a>,
    diagnostic: Option<DiagnosticView<'a>>,
}
impl<'a> OpenFailureMeta<'a> {
    fn new(class: &'static str) -> Self {
        Self {
            base: FailureMeta::new(class),
            diagnostic: None,
        }
    }
    fn lower_diagnostic(&mut self, p: &'a DiagnosticProgress) {
        if actual_prefix(p) {
            self.diagnostic = Some(DiagnosticView {
                progress: p,
                cause: None,
            });
        }
    }
    fn diagnostic(&mut self, p: &'a DiagnosticProgress, c: &'a DiagnosticCause) {
        self.base.cause = "open_diagnostic";
        self.base.lower_stage = Some(diagnostic_stage(c));
        self.diagnostic = Some(DiagnosticView {
            progress: p,
            cause: Some(c),
        });
    }
    fn acceptance(&mut self, e: &'a NativeMnaDrivenOpenAcceptanceErrorV1) {
        match &e.cause {
            NativeMnaDrivenOpenAcceptanceCauseV1::Lower(error) => {
                self.base.acceptance(error);
                self.lower_diagnostic(&e.diagnostics);
            }
            NativeMnaDrivenOpenAcceptanceCauseV1::Diagnostic { cause, .. } => {
                self.diagnostic(&e.diagnostics, cause)
            }
        }
    }
    fn event(&mut self, e: &'a NativeMnaDrivenOpenEventAcceptanceErrorV1) {
        match &e.cause {
            NativeMnaDrivenOpenEventAcceptanceCauseV1::Lower(error) => {
                match error {
                    EE::OldProgram { error } => {
                        self.base.cause = "old_program";
                        self.base.drive_cause(error, true);
                    }
                    EE::RightProgram { error } => {
                        self.base.cause = "right_program";
                        self.base.drive_cause(error, true);
                    }
                    EE::Lower { error } => self.base.acceptance(error),
                }
                self.lower_diagnostic(&e.diagnostics);
            }
            NativeMnaDrivenOpenEventAcceptanceCauseV1::Diagnostic { cause, .. } => {
                self.diagnostic(&e.diagnostics, cause)
            }
        }
    }
    fn from_error(e: &'a OpenRosterError) -> Self {
        match e {
            OpenRosterError::Auth { cause } => {
                let mut m = Self::new("auth");
                m.base.roster_cause(cause);
                m
            }
            OpenRosterError::Select {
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
            OpenRosterError::Timed { selection, error } => {
                let mut m = match error {
                    OpenTimedError::Schedule { error } => {
                        let mut m = Self::new("schedule");
                        m.base.schedule_cause(error, false);
                        m
                    }
                    OpenTimedError::Program { error } => {
                        let mut m = Self::new("program");
                        m.base.drive_cause(error, false);
                        m
                    }
                    OpenTimedError::Initial { selection, error } => {
                        let mut m = Self::new("initial");
                        m.base.schedule = Some(selection);
                        m.acceptance(error);
                        m
                    }
                    OpenTimedError::Input { selection, code } => {
                        let mut m = Self::new("input");
                        m.base.schedule = selection.as_ref();
                        m.base.cause = "input";
                        m.base.code = Some(Code::Timed(*code));
                        m
                    }
                    OpenTimedError::Advance { selection, error } => {
                        let mut m = Self::new("advance");
                        m.base.schedule = Some(selection);
                        m.acceptance(error);
                        m
                    }
                    OpenTimedError::Event { selection, error } => {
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

#[inline(never)]
fn open_initial_group(
    host: &mut Host<'_, '_, '_, '_>,
    session: &OpenSession<'_, '_, '_, '_, '_>,
    initial: &OpenInitial,
) -> Out<()> {
    let d = session.runner().current_descriptor();
    let e = session.evidence();
    if d.state.step_index != 0
        || d.state.time_bits != e.schedule.descriptor.first_time_bits
        || d.program != e.initial_program.descriptor
        || d.state.method != Method::Initial
        || session.runner().active_program() != d.program
        || session.runner().older_descriptor().is_some()
    {
        return Err(invariant(F::Header));
    }
    let m = timed_acceptance_meta(d, &initial.acceptance.acceptance).ok_or(invariant(F::Header))?;
    let wire = OpenWire(&initial.acceptance);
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
    host.line(F::Header, 256, next, |l| {
        header::<7>(l, e, &d, r, |_| Ok(()))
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
fn open_advanced_group(
    host: &mut Host<'_, '_, '_, '_>,
    session: &OpenSession<'_, '_, '_, '_, '_>,
    before: Desc,
    older_before: Option<Desc>,
    pull: &OpenPull<'_>,
) -> Out<()> {
    let d = session.runner().current_descriptor();
    let f = F::StateBegin {
        ordinal: d.state.step_index,
    };
    // Committed publication is genuine. Record it before any output validation.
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
        OpenOutcome::Advanced {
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
        OpenOutcome::Event {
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
        OpenOutcome::Finished { .. } => return Err(invariant(f)),
    };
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
        OpenWire(acceptance),
    )
}
#[inline(never)]
fn open_emit_failure(
    host: &mut Host<'_, '_, '_, '_>,
    session: &OpenSession<'_, '_, '_, '_, '_>,
    attempted: Option<u64>,
) -> Out<()> {
    let f = F::Failure {
        attempted_ordinal: attempted,
    };
    let e = session.last_step_error.as_ref().ok_or(invariant(f))?;
    let meta = OpenFailureMeta::from_error(e);
    let mut next = host.observer.progress;
    if next.active_ordinal.is_some()
        || next.accepted_prefix != next.emitted_prefix
        || next.failure_emitted
    {
        return Err(invariant(f));
    }
    next.failure_emitted = true;
    let current = session.runner().current_descriptor().state.step_index;
    host.line(f, 384, next, |l| {
        failure_line(
            l,
            attempted,
            current,
            &meta.base,
            OpenFailureWire(meta.diagnostic),
        )
    })
}
impl<'s, 'r, 'a, 'j, 'c> ObservationLane<'j, 'c> for OpenSession<'s, 'r, 'a, 'j, 'c> {
    type Initial = OpenInitial;
    type Pull = OpenPull<'j>;
    fn live_job(&self) -> &'j JobBudgetV1 {
        self.job
    }
    fn live_cancel(&self) -> &'c AtomicBool {
        self.cancel
    }
    fn evidence(&self) -> &Evidence {
        OpenSession::evidence(self)
    }
    fn current(&self) -> Desc {
        self.runner().current_descriptor()
    }
    fn older(&self) -> Option<Desc> {
        self.runner().older_descriptor()
    }
    fn confirmed(&self) -> bool {
        self.terminal_confirmed()
    }
    fn active_matches(&self, p: &NativeMnaDriveProgramDescriptorV1) -> bool {
        &self.runner().active_program() == p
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
        self.step_actual()
    }
    fn finished(p: &Self::Pull) -> Option<(u64, bool)> {
        match &p.outcome {
            OpenOutcome::Finished { last_step_index } => {
                Some((*last_step_index, p.selection.is_some()))
            }
            _ => None,
        }
    }
    fn emit_initial(&self, h: &mut Host<'_, '_, '_, '_>, i: &Self::Initial) -> Out<()> {
        open_initial_group(h, self, i)
    }
    fn emit_advanced(
        &self,
        h: &mut Host<'_, '_, '_, '_>,
        b: Desc,
        o: Option<Desc>,
        p: &Self::Pull,
    ) -> Out<()> {
        open_advanced_group(h, self, b, o, p)
    }
    fn emit_lane_failure(&self, h: &mut Host<'_, '_, '_, '_>, a: Option<u64>) -> Out<()> {
        open_emit_failure(h, self, a)
    }
    fn emit_footer(&self, h: &mut Host<'_, '_, '_, '_>, f: bool) -> Out<()> {
        footer::<7>(h, self.current(), f)
    }
}
impl open_plan::ScopedConsumer for Observer<'_> {
    fn consume_scoped(
        &mut self,
        session: &mut OpenSession<'_, '_, '_, '_, '_>,
        fail: &open_plan::Failure,
    ) -> Result<(), NativePhysicsTextTimedPlanConsumerStopV1> {
        let initial = fail.initial.as_ref().expect("actual open Initial");
        match self.consume_actual_profile(session, initial) {
            Ok(false) => Ok(()),
            Ok(true) => Err(NativePhysicsTextTimedPlanConsumerStopV1),
            Err(e) => {
                self.failure = Some(e);
                Err(NativePhysicsTextTimedPlanConsumerStopV1)
            }
        }
    }
}

pub fn quote_native_physics_text_open_timed_plan_observation_context_v1(
    options: O,
) -> R<ResourceContextQuoteV1> {
    if !valid_observation(options) {
        return Err(error(C::InvalidRequest));
    }
    quote_context_with_shell(
        ResourceRequestV1::ExplicitV1(options.limits),
        options.slots,
        NATIVE_PHYSICS_TEXT_OPEN_TIMED_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1,
    )
}
#[cold]
#[inline(never)]
fn invalid_open_options() -> OpenResult {
    Err(NativePhysicsTextOpenTimedPlanObservationRunErrorV1 {
        file: None,
        output: Some(opt(OC::InvalidOptions)),
        progress: P::default(),
    })
}
#[inline(never)]
fn complete_open_result(
    observer: &Observer<'_>,
    fail: &mut open_plan::Failure,
    completed: bool,
) -> OpenResult {
    let mut p = observer.progress;
    if p.accepted_prefix == 0 && fail.initial.is_some() {
        p.accepted_prefix = 1;
        p.current_step_index = Some(0);
        if let Some(s) = fail.summary.as_ref() {
            p.exhausted = s.exhausted;
        }
    }
    if completed {
        let file = open_plan::finish(fail, true).expect("actual successful open file");
        return Ok(NativePhysicsTextOpenTimedPlanObservationRunReceiptV1 { file, progress: p });
    }
    Err(NativePhysicsTextOpenTimedPlanObservationRunErrorV1 {
        file: Some(open_plan::finish(fail, false).expect_err("actual open file failure")),
        output: observer.failure,
        progress: p,
    })
}
pub fn run_native_physics_text_open_timed_plan_observation_v1(
    path: &Path,
    options: O,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> OpenResult {
    if !valid_observation(options) {
        return invalid_open_options();
    }
    let mut observer = Observer {
        options,
        writer,
        progress: P::default(),
        failure: None,
    };
    let mut fail = open_plan::Failure::default();
    let completed = open_plan::run_file::<
        NATIVE_PHYSICS_TEXT_OPEN_TIMED_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1,
    >(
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
    complete_open_result(&observer, &mut fail, completed)
}
const OPEN_OBSERVER_ROLE: usize =
    size_of::<Observer>() + size_of::<&mut Observer>() + size_of::<&open_plan::Failure>();
// During actual failure serialization the caller retains OpenFailureMeta;
// its closure passes the borrowed base metadata and the separate two-ref
// diagnostic view. Success serialization holds only the actual proof ref.
const OPEN_FAILURE_FORMAT: usize =
    size_of::<OpenFailureMeta>() + size_of::<OpenFailureWire>() + size_of::<&FailureMeta>();
const OPEN_OUTPUT_ROLE: usize =
    OUTPUT_ROLE - size_of::<FailureMeta>() + host_max([OPEN_FAILURE_FORMAT, size_of::<OpenWire>()]);
pub const NATIVE_PHYSICS_TEXT_OPEN_TIMED_PLAN_OBSERVATION_METADATA_ROLES_V1: [usize; 4] = [
    NATIVE_PHYSICS_TEXT_OPEN_TIMED_PLAN_METADATA_SHELL_BYTES_V1 as usize + OPEN_OBSERVER_ROLE,
    open_plan::SESSION_OUTER
        + OPEN_OBSERVER_ROLE
        + size_of::<Result<OpenPull, ()>>()
        + size_of::<Host>()
        + size_of::<Desc>()
        + size_of::<Option<Desc>>()
        + NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1 as usize,
    open_plan::SESSION_OUTER + OPEN_OBSERVER_ROLE + size_of::<OpenPull>() + OPEN_OUTPUT_ROLE,
    open_plan::FILE_OUTER
        + OPEN_OBSERVER_ROLE
        + size_of::<OpenResult>()
        + size_of::<&mut open_plan::Failure>()
        + size_of::<bool>(),
];
pub const NATIVE_PHYSICS_TEXT_OPEN_TIMED_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1: u64 = {
    let n = host_max(NATIVE_PHYSICS_TEXT_OPEN_TIMED_PLAN_OBSERVATION_METADATA_ROLES_V1);
    assert!(n as u128 <= u64::MAX as u128);
    n as u64
};
