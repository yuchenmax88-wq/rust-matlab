//! Explicit one coupled original-coordinate defect refinement. This is a
//! selected policy within the shared private solver, never a fallback.
use super::super::context_csc_defect::{
    BoundCsc, ExactRowMeter, OriginalRowPlan, build_original_row_plan, visit_exact_original_rows,
};
use super::super::context_mna_solve::accumulate_row_max_words;
use super::*;
use crate::physics::normalized_value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GmresDefectRatioWitnessV1 {
    pub row: u64,
    pub numerator_mantissa: u64,
    pub denominator_mantissa: u64,
    pub numerator_exponent: i32,
    pub denominator_exponent: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GmresDefectMeritBoundsV1 {
    pub lower: GmresDefectRatioWitnessV1,
    pub upper: GmresDefectRatioWitnessV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GmresExactDefectStatusV1 {
    AlreadyAdequate,
    Refined,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GmresExactDefectReceiptV1 {
    pub status: GmresExactDefectStatusV1,
    pub plan_length: u64,
    pub plan_requested_bytes: u128,
    pub plan_actual_capacity_bytes: u64,
    pub initial_progress: GmresProgressV1,
    pub correction_progress: Option<GmresProgressV1>,
    pub current_bounds: GmresDefectMeritBoundsV1,
    pub proposed_bounds: Option<GmresDefectMeritBoundsV1>,
    pub changed_columns: u64,
    pub rechecked: bool,
    pub final_normalized_residual_bits: u64,
    pub authorized_delta: u128,
    pub actions_delta: u128,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GmresExactDefectStageV1 {
    InitialRun,
    PlanAdmit,
    PlanAllocate,
    PlanBuild,
    CurrentProbe,
    Scale,
    DefectRhs,
    CorrectionRun,
    Proposal,
    ProposalProjection,
    ProposalCompare,
    ProposedProbe,
    Merit,
    Recheck,
    Adopt,
    PlanRelease,
    Seal,
    Finalize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GmresExactDefectRefusalV1 {
    NoRemainingIterations,
    NoRepresentableChange,
    MeritNotStrictlyImproved,
    NormalizedResidualRejected,
    DefectRhsArithmetic,
    Invariant,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GmresExactDefectLocalCauseV1 {
    Row {
        stage: NativeCscDefectStageV1,
        cause: NativeCscDefectCauseV1,
    },
    Native {
        role: Option<usize>,
        phase: GroupPhaseV1,
        error: ResourceLedgerErrorV1,
    },
    Ledger {
        site: NativeCscDefectSiteV1,
        error: ResourceLedgerErrorV1,
    },
    Refusal {
        code: GmresExactDefectRefusalV1,
        site: NativeCscDefectSiteV1,
        raw_word: Option<u64>,
        scale_or_tolerance_bits: Option<u64>,
    },
}
#[derive(Debug, PartialEq, Eq)]
pub enum GmresExactDefectFailureCauseV1 {
    Shared(GmresErrorV1),
    Local {
        cause: GmresExactDefectLocalCauseV1,
        progress: GmresProgressV1,
        work: WorkPrepayReceiptV1,
        actual_capacity_bytes: [u64; 2],
    },
}
/// Actual partial algebraic proof, independent of final normalized acceptance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GmresProjectedProofPartialV1 {
    pub sweeps: u64,
    pub proved_columns: u64,
    pub changed_columns: u64,
    pub authorized_delta: u128,
    pub actions_delta: u128,
    pub completed: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GmresExactDefectPartialV1 {
    pub plan_length: u64,
    pub plan_requested_bytes: u128,
    pub plan_actual_capacity_bytes: Option<u64>,
    pub initial_progress: Option<GmresProgressV1>,
    pub current_rows: u64,
    pub current_bounds: Option<GmresDefectMeritBoundsV1>,
    pub correction_progress: Option<GmresProgressV1>,
    pub proposal_columns_written: u64,
    pub projected_proof: Option<GmresProjectedProofPartialV1>,
    pub compared_columns: u64,
    pub changed_columns: u64,
    pub proposed_rows: u64,
    pub proposed_bounds: Option<GmresDefectMeritBoundsV1>,
    pub proposed_normalized_residual_bits: Option<u64>,
    pub adopted_columns: u64,
    pub authorized_delta: u128,
    pub actions_delta: u128,
    pub completed_status: Option<GmresExactDefectStatusV1>,
}
#[derive(Debug, PartialEq, Eq)]
pub struct GmresExactDefectErrorV1 {
    pub stage: GmresExactDefectStageV1,
    pub cause: GmresExactDefectFailureCauseV1,
    pub n: u64,
    pub nnz: u64,
    pub restart: u64,
    pub lengths: [u64; 2],
    pub requested_bytes: [u128; 2],
    pub distinct_input_bytes: u128,
    pub partial: GmresExactDefectPartialV1,
}
use GmresExactDefectLocalCauseV1 as Local;
use GmresExactDefectRefusalV1 as Refuse;
use GmresExactDefectStageV1 as St;
use GmresExactDefectStatusV1 as Status;
use NativeCscDefectSiteV1 as Site;
use NativeCscDefectStageV1 as RowSt;
#[derive(Clone, Copy)]
pub(super) struct DefectLayout {
    pub n: u64,
    pub nnz: u64,
    pub restart: u64,
    pub lengths: [u64; 2],
    pub requested: [u128; 2],
    pub distinct: u128,
    pub plan_length: u64,
    pub plan_requested: u128,
}
impl DefectLayout {
    fn partial(self) -> GmresExactDefectPartialV1 {
        GmresExactDefectPartialV1 {
            plan_length: self.plan_length,
            plan_requested_bytes: self.plan_requested,
            ..GmresExactDefectPartialV1::default()
        }
    }
    fn error(
        self,
        stage: St,
        cause: GmresExactDefectFailureCauseV1,
        partial: GmresExactDefectPartialV1,
    ) -> GmresExactDefectErrorV1 {
        GmresExactDefectErrorV1 {
            stage,
            cause,
            n: self.n,
            nnz: self.nnz,
            restart: self.restart,
            lengths: self.lengths,
            requested_bytes: self.requested,
            distinct_input_bytes: self.distinct,
            partial,
        }
    }
    pub(super) fn initial_error(self, e: GmresErrorV1) -> GmresExactDefectErrorV1 {
        self.error(
            St::InitialRun,
            GmresExactDefectFailureCauseV1::Shared(e),
            self.partial(),
        )
    }
    pub(super) fn late_error(
        self,
        stage: St,
        e: GmresErrorV1,
        r: GmresExactDefectReceiptV1,
        projection: Option<&GmresExactProjectionReceiptV1>,
    ) -> GmresExactDefectErrorV1 {
        let changed = r.status == Status::Refined;
        self.error(
            stage,
            GmresExactDefectFailureCauseV1::Shared(e),
            GmresExactDefectPartialV1 {
                plan_length: r.plan_length,
                plan_requested_bytes: r.plan_requested_bytes,
                plan_actual_capacity_bytes: Some(r.plan_actual_capacity_bytes),
                initial_progress: Some(r.initial_progress),
                current_rows: self.n,
                current_bounds: Some(r.current_bounds),
                correction_progress: r.correction_progress,
                proposal_columns_written: if changed { self.n } else { 0 },
                projected_proof: projection.map(|proof| GmresProjectedProofPartialV1 {
                    sweeps: proof.sweeps,
                    proved_columns: proof.proved_columns,
                    changed_columns: proof.changed_columns,
                    authorized_delta: proof.authorized_delta,
                    actions_delta: proof.actions_delta,
                    completed: true,
                }),
                compared_columns: if projection.is_some() { self.n } else { 0 },
                changed_columns: r.changed_columns,
                proposed_rows: if changed { self.n } else { 0 },
                proposed_bounds: r.proposed_bounds,
                proposed_normalized_residual_bits: if changed {
                    Some(r.final_normalized_residual_bits)
                } else {
                    None
                },
                adopted_columns: if changed { self.n } else { 0 },
                authorized_delta: r.authorized_delta,
                actions_delta: r.actions_delta,
                completed_status: Some(r.status),
            },
        )
    }
}
#[derive(Debug)]
#[allow(clippy::large_enum_variant)] // Actual typed shared error, no allocated envelope.
enum Issue {
    Shared { stage: St, error: GmresErrorV1 },
    Local { stage: St, cause: Local },
}
fn refusal(
    stage: St,
    code: Refuse,
    site: Site,
    raw_word: Option<u64>,
    scale_or_tolerance_bits: Option<u64>,
) -> Issue {
    Issue::Local {
        stage,
        cause: Local::Refusal {
            code,
            site,
            raw_word,
            scale_or_tolerance_bits,
        },
    }
}
fn row_site(row: usize) -> Site {
    Site {
        row: Some(row as u64),
        ..Site::default()
    }
}
fn index_site(index: usize) -> Site {
    Site {
        index: Some(index as u64),
        ..Site::default()
    }
}
fn shared(stage: St, error: GmresErrorV1) -> Issue {
    Issue::Shared { stage, error }
}
fn native_issue(stage: St, role: Option<usize>, phase: Phase, error: E) -> Issue {
    Issue::Local {
        stage,
        cause: Local::Native { role, phase, error },
    }
}
struct State {
    partial: GmresExactDefectPartialV1,
    before_authorized: u128,
    before_actions: u128,
}
impl State {
    fn new(l: DefectLayout, c: &Meter<'_, '_>) -> Self {
        let before = c.work.receipt();
        let mut partial = l.partial();
        partial.initial_progress = Some(c.progress);
        Self {
            partial,
            before_authorized: before.authorized,
            before_actions: before.actions,
        }
    }
    fn accrue(&mut self, c: &Meter<'_, '_>) {
        let w = c.work.receipt();
        self.partial.authorized_delta = w.authorized - self.before_authorized;
        self.partial.actions_delta = w.actions - self.before_actions;
    }
    fn failure(
        mut self,
        l: DefectLayout,
        c: &Meter<'_, '_>,
        issue: Issue,
    ) -> GmresExactDefectErrorV1 {
        self.accrue(c);
        let (stage, cause) = match issue {
            Issue::Shared { stage, error } => {
                (stage, GmresExactDefectFailureCauseV1::Shared(error))
            }
            Issue::Local { stage, cause } => (
                stage,
                GmresExactDefectFailureCauseV1::Local {
                    cause,
                    progress: c.progress,
                    work: c.work.receipt(),
                    actual_capacity_bytes: c.actual_capacity_bytes,
                },
            ),
        };
        l.error(stage, cause, self.partial)
    }
    fn completed(&mut self, c: &Meter<'_, '_>, status: Status) -> GmresExactDefectReceiptV1 {
        self.accrue(c);
        let d = &self.partial;
        GmresExactDefectReceiptV1 {
            status,
            plan_length: d.plan_length,
            plan_requested_bytes: d.plan_requested_bytes,
            plan_actual_capacity_bytes: d.plan_actual_capacity_bytes.expect("actual released plan"),
            initial_progress: d.initial_progress.expect("actual initial run"),
            correction_progress: d.correction_progress,
            current_bounds: d.current_bounds.expect("actual completed probe"),
            proposed_bounds: d.proposed_bounds,
            changed_columns: d.changed_columns,
            rechecked: status == Status::Refined,
            final_normalized_residual_bits: c
                .progress
                .residual_norm_bits
                .expect("actual normalized residual"),
            authorized_delta: d.authorized_delta,
            actions_delta: d.actions_delta,
        }
    }
}
// Exactly the real shared meter, no separate prepayment or floor debit.
struct Adapter<'m, 'j, 'c, 'a> {
    c: &'m mut Meter<'j, 'c>,
    cancel: &'a AtomicBool,
    stage: St,
}
impl Adapter<'_, '_, '_, '_> {
    fn action(&mut self, row_stage: Option<RowSt>, site: Site, cost: u64) -> Result<(), Issue> {
        #[cfg(test)]
        checkpoint(TestPoint::GmresDefectBeforeAction {
            stage: self.stage,
            row_stage,
            site,
            cost,
        });
        #[cfg(not(test))]
        let _ = row_stage;
        let stage = self.stage;
        let failure = |error| Issue::Local {
            stage,
            cause: match row_stage {
                Some(rs) => Local::Row {
                    stage: rs,
                    cause: NativeCscDefectCauseV1::Ledger {
                        role: None,
                        phase: None,
                        site,
                        error,
                    },
                },
                None => Local::Ledger { site, error },
            },
        };
        self.c.work.charge(cost).map_err(failure)?;
        #[cfg(test)]
        checkpoint(TestPoint::GmresDefectAfterAction {
            stage: self.stage,
            row_stage,
            site,
            cost,
            work: self.c.work.receipt(),
        });
        check_cancel(self.cancel).map_err(failure)?;
        #[cfg(test)]
        checkpoint(TestPoint::GmresDefectBeforeData {
            stage: self.stage,
            row_stage,
            site,
            cost,
        });
        Ok(())
    }
}
impl ExactRowMeter for Adapter<'_, '_, '_, '_> {
    type Error = Issue;
    fn pay(&mut self, stage: RowSt, site: Site, cost: u64) -> Result<(), Issue> {
        self.action(Some(stage), site, cost)
    }
    fn fail(&self, stage: RowSt, cause: NativeCscDefectCauseV1) -> Issue {
        Issue::Local {
            stage: self.stage,
            cause: Local::Row { stage, cause },
        }
    }
}
// Products of two canonical 53-bit terms fit in u128. Compare high bit
// plus exponent first; if tied, at most one-bit alignment is needed.
fn ratio_cmp(a: GmresDefectRatioWitnessV1, b: GmresDefectRatioWitnessV1) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match (a.numerator_mantissa == 0, b.numerator_mantissa == 0) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Less,
        (false, true) => return Ordering::Greater,
        _ => {}
    }
    let lhs = u128::from(a.numerator_mantissa) * u128::from(b.denominator_mantissa);
    let rhs = u128::from(b.numerator_mantissa) * u128::from(a.denominator_mantissa);
    let lh = 127 - lhs.leading_zeros();
    let rh = 127 - rhs.leading_zeros();
    let le = i64::from(a.numerator_exponent) + i64::from(b.denominator_exponent) + i64::from(lh);
    let re = i64::from(b.numerator_exponent) + i64::from(a.denominator_exponent) + i64::from(rh);
    le.cmp(&re).then_with(|| {
        if lh < rh {
            (lhs << (rh - lh)).cmp(&rhs)
        } else {
            lhs.cmp(&(rhs << (lh - rh)))
        }
    })
}
fn witness(row: usize, n: &[u64], d: &[u64]) -> Option<GmresDefectRatioWitnessV1> {
    let canonical = |m: u64, e: u64| {
        let i = e as i64;
        i32::try_from(i)
            .ok()
            .filter(|_| (m == 0 && e == 0) || ((1_u64 << 52)..(1_u64 << 53)).contains(&m))
    };
    let ne = canonical(n[0], n[1])?;
    let de = canonical(d[0], d[1])?;
    if n[0] != 0 && d[0] == 0 {
        return None;
    }
    Some(GmresDefectRatioWitnessV1 {
        row: row as u64,
        numerator_mantissa: n[0],
        denominator_mantissa: d[0],
        numerator_exponent: ne,
        denominator_exponent: de,
    })
}
fn bounds(row: usize, v: &[u64; 9]) -> Option<GmresDefectMeritBoundsV1> {
    Some(GmresDefectMeritBoundsV1 {
        lower: witness(row, &v[1..3], &v[7..9])?,
        upper: witness(row, &v[3..5], &v[5..7])?,
    })
}
fn merge(max: &mut Option<GmresDefectMeritBoundsV1>, next: GmresDefectMeritBoundsV1) {
    if let Some(m) = max.as_mut() {
        if ratio_cmp(next.lower, m.lower).is_gt() {
            m.lower = next.lower;
        }
        if ratio_cmp(next.upper, m.upper).is_gt() {
            m.upper = next.upper;
        }
    } else {
        *max = Some(next);
    }
}
const THRESHOLD: GmresDefectRatioWitnessV1 = GmresDefectRatioWitnessV1 {
    row: 0,
    numerator_mantissa: 1 << 52,
    denominator_mantissa: 1 << 52,
    numerator_exponent: -98,
    denominator_exponent: -52,
};

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GmresDefectProbePhaseV1 {
    Current,
    Proposed,
}
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GmresDefectObservationPhaseV1 {
    CurrentComplete,
    ScaleReady,
    DefectRhsReady,
    BeforeCorrection,
    AfterCorrection,
    ProposalReady,
    ProposedComplete,
    OriginalRecheckComplete,
    Adopted,
    Completed,
}
#[cfg(test)]
pub(crate) struct GmresDefectPlanObservationV1<'a> {
    pub original_csc_owner_ids: [ResourceOwnerIdV1; 3],
    pub original_rhs_owner_id: ResourceOwnerIdV1,
    pub original_ptr: &'a [u64],
    pub original_rows: &'a [u64],
    pub original_values: &'a [f64],
    pub original_rhs: &'a [f64],
    pub candidate: &'a [f64],
    pub scratch: &'a [u64],
    pub offsets: &'a [u64],
    pub cursor: &'a [u64],
    pub pairs: &'a [u64],
    pub plan_requested_bytes: u128,
    pub plan_actual_capacity_bytes: u64,
}
#[cfg(test)]
pub(crate) struct GmresDefectRowObservationV1<'a> {
    pub phase: GmresDefectProbePhaseV1,
    pub row: u64,
    pub pair_words: &'a [u64],
    pub row_words: &'a [u64; 9],
    pub candidate: &'a [f64],
    pub raw_defect_rhs: Option<&'a [f64]>,
}
#[cfg(test)]
pub(crate) struct GmresDefectPhaseObservationV1<'a> {
    pub phase: GmresDefectObservationPhaseV1,
    pub candidate: &'a [f64],
    pub rhs: Option<&'a [f64]>,
    pub scale: Option<&'a [f64]>,
    pub correction_or_proposal: Option<&'a [f64]>,
    pub initial_progress: &'a GmresProgressV1,
    pub correction_progress: Option<&'a GmresProgressV1>,
    pub progress: &'a GmresProgressV1,
    pub current_bounds: Option<&'a GmresDefectMeritBoundsV1>,
    pub proposed_bounds: Option<&'a GmresDefectMeritBoundsV1>,
    pub work: WorkPrepayReceiptV1,
    pub receipt: Option<&'a GmresExactDefectReceiptV1>,
}
#[cfg(test)]
type PlanProbe = Option<Box<dyn for<'a> FnMut(GmresDefectPlanObservationV1<'a>)>>;
#[cfg(test)]
type RowProbe = Option<Box<dyn for<'a> FnMut(GmresDefectRowObservationV1<'a>)>>;
#[cfg(test)]
type PhaseProbe = Option<Box<dyn for<'a> FnMut(GmresDefectPhaseObservationV1<'a>)>>;
#[cfg(test)]
thread_local! {
    pub(crate) static TEST_GMRES_DEFECT_PLAN_PROBE:std::cell::RefCell<PlanProbe>=const{std::cell::RefCell::new(None)};
    pub(crate) static TEST_GMRES_DEFECT_ROW_PROBE:std::cell::RefCell<RowProbe>=const{std::cell::RefCell::new(None)};
    pub(crate) static TEST_GMRES_DEFECT_PHASE_PROBE:std::cell::RefCell<PhaseProbe>=const{std::cell::RefCell::new(None)};
}
#[cfg(test)]
#[allow(clippy::too_many_arguments)] // Actual borrowed observation roles.
fn observe_phase(
    phase: GmresDefectObservationPhaseV1,
    c: &Meter<'_, '_>,
    p: &GmresExactDefectPartialV1,
    candidate: &[f64],
    rhs: Option<&[f64]>,
    scale: Option<&[f64]>,
    correction_or_proposal: Option<&[f64]>,
    receipt: Option<&GmresExactDefectReceiptV1>,
) {
    TEST_GMRES_DEFECT_PHASE_PROBE.with(|probe| {
        if let Some(f) = probe.borrow_mut().as_mut() {
            f(GmresDefectPhaseObservationV1 {
                phase,
                candidate,
                rhs,
                scale,
                correction_or_proposal,
                initial_progress: p
                    .initial_progress
                    .as_ref()
                    .expect("actual initial progress"),
                correction_progress: p.correction_progress.as_ref(),
                progress: &c.progress,
                current_bounds: p.current_bounds.as_ref(),
                proposed_bounds: p.proposed_bounds.as_ref(),
                work: c.work.receipt(),
                receipt,
            });
        }
    });
}
macro_rules! observe {
    ($phase:ident,$c:expr,$p:expr,$x:expr,$rhs:expr,$scale:expr,$tail:expr,$r:expr) => {
        #[cfg(test)]
        observe_phase(
            GmresDefectObservationPhaseV1::$phase,
            $c,
            $p,
            $x,
            $rhs,
            $scale,
            $tail,
            $r,
        );
    };
}
#[allow(clippy::too_many_arguments)] // Actual plan, caller meter and live borrowed numerical inputs.
fn probe(
    plan: &OriginalRowPlan<'_, '_>,
    b: &[f64],
    candidate: &[f64],
    mut raw: Option<&mut [f64]>,
    rows: &mut u64,
    c: &mut Meter<'_, '_>,
    cancel: &AtomicBool,
    stage: St,
) -> Result<GmresDefectMeritBoundsV1, Issue> {
    let mut max = None;
    let mut m = Adapter { c, cancel, stage };
    visit_exact_original_rows(plan, b, candidate, &mut m, |row, pairs, v, m| {
        m.action(None, row_site(row), 64)?;
        let next = bounds(row, &v.words)
            .ok_or_else(|| refusal(stage, Refuse::Invariant, row_site(row), None, None))?;
        merge(&mut max, next);
        if let Some(raw) = raw.as_deref_mut() {
            raw[row] = f64::from_bits(v.words[0]);
        }
        *rows += 1;
        #[cfg(test)]
        TEST_GMRES_DEFECT_ROW_PROBE.with(|p| {
            if let Some(f) = p.borrow_mut().as_mut() {
                f(GmresDefectRowObservationV1 {
                    phase: if raw.is_some() {
                        GmresDefectProbePhaseV1::Current
                    } else {
                        GmresDefectProbePhaseV1::Proposed
                    },
                    row: row as u64,
                    pair_words: pairs,
                    row_words: &v.words,
                    candidate,
                    raw_defect_rhs: raw.as_deref().map(|q| &q[..row + 1]),
                });
            }
        });
        #[cfg(not(test))]
        let _ = pairs;
        Ok(())
    })?;
    max.ok_or_else(|| refusal(stage, Refuse::Invariant, Site::default(), None, None))
}

#[allow(clippy::too_many_arguments)]
fn profile_rows<P: DefectCarrier>(
    c: &mut Meter<'_, '_>,
    job: &JobBudgetV1,
    cancel: &AtomicBool,
    bound: &BoundCsc<'_>,
    original: &ExactOriginalInputs<'_>,
    original_rhs_owner: ResourceOwnerIdV1,
    normal: Matrix<'_>,
    normal_b: &[f64],
    candidate: &mut [f64],
    scratch: &mut [f64],
    base: usize,
    plan_words: &mut Vec<u64>,
    l: &DefectLayout,
    p: GmresPolicyV1,
    state: &mut State,
) -> Result<Status, Issue> {
    let plan = {
        let mut m = Adapter {
            c,
            cancel,
            stage: St::PlanBuild,
        };
        build_original_row_plan(bound, plan_words, &mut m)?
    };
    #[cfg(test)]
    TEST_GMRES_DEFECT_PLAN_PROBE.with(|p| {
        if let Some(f) = p.borrow_mut().as_mut() {
            let (offsets, cursor, pairs) = plan.segments();
            let d = bound.descriptor();
            f(GmresDefectPlanObservationV1 {
                original_csc_owner_ids: [d.ptr_owner, d.row_owner, d.value_owner],
                original_rhs_owner_id: original_rhs_owner,
                original_ptr: bound.ptr(),
                original_rows: bound.rows(),
                original_values: bound.values(),
                original_rhs: original.rhs,
                candidate,
                scratch: plan.scratch(),
                offsets,
                cursor,
                pairs,
                plan_requested_bytes: l.plan_requested,
                plan_actual_capacity_bytes: state
                    .partial
                    .plan_actual_capacity_bytes
                    .expect("actual plan"),
            });
        }
    });
    #[cfg(not(test))]
    let _ = (original_rhs_owner, l);
    let n = candidate.len();
    let (working, tails) = scratch.split_at_mut(base);
    let (q, correction) = tails.split_at_mut(n);
    let initial = state.partial.initial_progress.expect("genuine initial run");
    let current = probe(
        &plan,
        original.rhs,
        candidate,
        Some(q),
        &mut state.partial.current_rows,
        c,
        cancel,
        St::CurrentProbe,
    )?;
    state.partial.current_bounds = Some(current);
    observe!(
        CurrentComplete,
        c,
        &state.partial,
        candidate,
        Some(q),
        None,
        None,
        None
    );
    if !ratio_cmp(current.upper, THRESHOLD).is_gt() {
        return Ok(Status::AlreadyAdequate);
    }
    if c.progress.iterations >= p.max_iterations {
        return Err(refusal(
            St::CorrectionRun,
            Refuse::NoRemainingIterations,
            Site::default(),
            None,
            None,
        ));
    }
    {
        let scale = &mut working[..n];
        let mut m = Adapter {
            c,
            cancel,
            stage: St::Scale,
        };
        for start in (0..n).step_by(256) {
            let count = (n - start).min(256);
            m.action(None, index_site(start), count as u64)?;
            scale[start..start + count].fill(0.);
        }
        accumulate_row_max_words(
            bound.ptr(),
            bound.rows(),
            bound.values(),
            scale,
            |column, slot| {
                m.action(
                    None,
                    Site {
                        column: Some(column),
                        slot,
                        ..Site::default()
                    },
                    1,
                )
            },
        )?;
        for row in 0..n {
            m.action(None, row_site(row), 1)?;
            if scale[row] == 0. {
                if original.rhs[row] != 0. {
                    return Err(refusal(
                        St::Scale,
                        Refuse::Invariant,
                        row_site(row),
                        Some(original.rhs[row].to_bits()),
                        Some(0),
                    ));
                }
                scale[row] = 1.;
            }
        }
        observe!(
            ScaleReady,
            m.c,
            &state.partial,
            candidate,
            Some(q),
            Some(scale),
            None,
            None
        );
        m.stage = St::DefectRhs;
        for row in 0..n {
            m.action(None, row_site(row), 1)?;
            let raw = q[row];
            let s = scale[row];
            q[row] = normalized_value(raw, s, true).map_err(|_| {
                refusal(
                    St::DefectRhs,
                    Refuse::DefectRhsArithmetic,
                    row_site(row),
                    Some(raw.to_bits()),
                    Some(s.to_bits()),
                )
            })?;
        }
        observe!(
            DefectRhsReady,
            m.c,
            &state.partial,
            candidate,
            Some(q),
            Some(scale),
            None,
            None
        );
    }
    {
        let mut m = Adapter {
            c,
            cancel,
            stage: St::CorrectionRun,
        };
        for start in (0..n).step_by(256) {
            let count = (n - start).min(256);
            m.action(None, index_site(start), count as u64)?;
            correction[start..start + count].fill(0.);
        }
    }
    observe!(
        BeforeCorrection,
        c,
        &state.partial,
        candidate,
        Some(q),
        None,
        None,
        None
    );
    run(
        c,
        job,
        normal,
        q,
        correction,
        working,
        GmresPolicyV1 {
            absolute_tolerance: 0.,
            ..p
        },
    )
    .map_err(|e| shared(St::CorrectionRun, e))?;
    state.partial.correction_progress = Some(c.progress);
    observe!(
        AfterCorrection,
        c,
        &state.partial,
        candidate,
        Some(q),
        None,
        Some(correction),
        None
    );
    // This snapshot is not an original-system residual. Restore original
    // norms and withhold residual until actual original recheck completes.
    c.progress.rhs_norm_bits = initial.rhs_norm_bits;
    c.progress.tolerance_bits = initial.tolerance_bits;
    c.progress.residual_norm_bits = None;
    {
        let mut m = Adapter {
            c,
            cancel,
            stage: St::Proposal,
        };
        for col in 0..n {
            let site = Site {
                column: Some(col as u64),
                ..Site::default()
            };
            m.action(None, site, 1)?;
            let y =
                m.c.finite(candidate[col] + correction[col], "defect_proposal", ix(col))
                    .map_err(|error| shared(St::Proposal, error))?;
            if !P::PROJECTED {
                state.partial.changed_columns += u64::from(y != candidate[col]);
            }
            correction[col] = y;
            state.partial.proposal_columns_written += 1;
        }
    }
    observe!(
        ProposalReady,
        c,
        &state.partial,
        candidate,
        None,
        None,
        Some(correction),
        None
    );
    if P::PROJECTED {
        let prefix_len = n.checked_mul(3).ok_or_else(|| {
            refusal(
                St::ProposalProjection,
                Refuse::Invariant,
                Site::default(),
                None,
                None,
            )
        })?;
        if prefix_len > working.len() {
            return Err(refusal(
                St::ProposalProjection,
                Refuse::Invariant,
                Site::default(),
                None,
                None,
            ));
        }
        let before = c.work.receipt();
        let mut proof = ExactProjection::default();
        #[cfg(test)]
        {
            checkpoint(TestPoint::GmresBeforeExactProjection {
                candidate_ptr: correction.as_ptr() as usize,
                scratch_ptr: working.as_ptr() as usize,
                len: n as u64,
                scratch_prefix_elements: prefix_len as u64,
                workspace_elements: (base + 2 * n) as u64,
                scratch_capacity_bytes: c.actual_capacity_bytes[1],
            });
            observe_projection(
                GmresProjectionObservationPhaseV1::Before,
                correction,
                &working[..prefix_len],
            );
        }
        let result = exact_singleton_projection_into(
            c,
            original.matrix,
            original.rhs,
            correction,
            &mut working[..prefix_len],
            (n as u64).min(p.max_iterations),
            &mut proof,
        );
        let after = c.work.receipt();
        state.partial.projected_proof = Some(GmresProjectedProofPartialV1 {
            sweeps: proof.sweeps,
            proved_columns: proof.proved_columns,
            changed_columns: proof.changed_columns,
            authorized_delta: after.authorized - before.authorized,
            actions_delta: after.actions - before.actions,
            completed: result.is_ok(),
        });
        result.map_err(|error| shared(St::ProposalProjection, error))?;
        #[cfg(test)]
        {
            checkpoint(TestPoint::GmresAfterExactProjection {
                candidate_ptr: correction.as_ptr() as usize,
                scratch_ptr: working.as_ptr() as usize,
                len: n as u64,
                scratch_prefix_elements: prefix_len as u64,
                workspace_elements: (base + 2 * n) as u64,
                scratch_capacity_bytes: c.actual_capacity_bytes[1],
                sweeps: proof.sweeps,
                proved_columns: proof.proved_columns,
                changed_columns: proof.changed_columns,
            });
            observe_projection(
                GmresProjectionObservationPhaseV1::After,
                correction,
                &working[..prefix_len],
            );
        }
        let mut m = Adapter {
            c,
            cancel,
            stage: St::ProposalCompare,
        };
        for col in 0..n {
            let site = Site {
                column: Some(col as u64),
                ..Site::default()
            };
            m.action(None, site, 1)?;
            check_cancel(cancel).map_err(|error| Issue::Local {
                stage: St::ProposalCompare,
                cause: Local::Ledger { site, error },
            })?;
            state.partial.changed_columns += u64::from(correction[col] != candidate[col]);
            state.partial.compared_columns += 1;
        }
    }
    if state.partial.changed_columns == 0 {
        return Err(refusal(
            if P::PROJECTED {
                St::ProposalCompare
            } else {
                St::Proposal
            },
            Refuse::NoRepresentableChange,
            Site::default(),
            None,
            None,
        ));
    }
    let proposed = probe(
        &plan,
        original.rhs,
        correction,
        None,
        &mut state.partial.proposed_rows,
        c,
        cancel,
        St::ProposedProbe,
    )?;
    state.partial.proposed_bounds = Some(proposed);
    observe!(
        ProposedComplete,
        c,
        &state.partial,
        candidate,
        None,
        None,
        Some(correction),
        None
    );
    if !ratio_cmp(proposed.upper, current.lower).is_lt() {
        return Err(refusal(
            St::Merit,
            Refuse::MeritNotStrictlyImproved,
            Site::default(),
            None,
            None,
        ));
    }
    let beta =
        residual(c, job, normal, normal_b, correction, q).map_err(|e| shared(St::Recheck, e))?;
    state.partial.proposed_normalized_residual_bits = Some(beta.to_bits());
    observe!(
        OriginalRecheckComplete,
        c,
        &state.partial,
        candidate,
        None,
        None,
        Some(correction),
        None
    );
    let tolerance = initial
        .tolerance_bits
        .ok_or_else(|| refusal(St::Recheck, Refuse::Invariant, Site::default(), None, None))?;
    if beta > f64::from_bits(tolerance) {
        return Err(refusal(
            St::Recheck,
            Refuse::NormalizedResidualRejected,
            Site::default(),
            Some(beta.to_bits()),
            Some(tolerance),
        ));
    }
    {
        let mut m = Adapter {
            c,
            cancel,
            stage: St::Adopt,
        };
        for col in 0..n {
            m.action(
                None,
                Site {
                    column: Some(col as u64),
                    ..Site::default()
                },
                1,
            )?;
            candidate[col] = correction[col];
            state.partial.adopted_columns += 1;
        }
    }
    observe!(
        Adopted,
        c,
        &state.partial,
        candidate,
        None,
        None,
        Some(correction),
        None
    );
    Ok(Status::Refined)
}
#[allow(clippy::too_many_arguments)]
pub(super) fn execute_defect_profile<P: DefectCarrier>(
    c: &mut Meter<'_, '_>,
    job: &JobBudgetV1,
    cancel: &AtomicBool,
    res: &mut PhaseReservation<'_, 3>,
    raw: &mut Option<NativeBuffer<u64>>,
    bound: &BoundCsc<'_>,
    original: &ExactOriginalInputs<'_>,
    original_rhs_owner: ResourceOwnerIdV1,
    normal: Matrix<'_>,
    normal_b: &[f64],
    candidate: &mut [f64],
    scratch: &mut [f64],
    base: usize,
    l: &DefectLayout,
    p: GmresPolicyV1,
) -> Result<(GmresExactDefectReceiptV1, P::Projection), GmresExactDefectErrorV1> {
    let mut state = State::new(*l, c);
    let result = (|| -> Result<Status, Issue> {
        let floor = u128::from(l.plan_length) + 2634 * u128::from(l.n) + 265 * u128::from(l.nnz);
        res.admit_stage::<1, 0>(
            [2],
            [l.plan_length],
            c.work.additional_needed(floor),
            cancel,
        )
        .map_err(|e| native_issue(St::PlanAdmit, e.role, e.phase, e.error))?;
        #[cfg(test)]
        checkpoint(TestPoint::GmresDefectAfterPlanReservation);
        let (_, cap) = allocate_shared(res, RoleOp::iterative(2), raw, cancel).map_err(|e| {
            state.partial.plan_actual_capacity_bytes = e.actual;
            native_issue(St::PlanAllocate, Some(2), e.phase, e.error)
        })?;
        state.partial.plan_actual_capacity_bytes = Some(cap);
        let status = profile_rows::<P>(
            c,
            job,
            cancel,
            bound,
            original,
            original_rhs_owner,
            normal,
            normal_b,
            candidate,
            scratch,
            base,
            raw.as_mut().expect("actual plan").get_mut(),
            l,
            p,
            &mut state,
        )?;
        #[cfg(test)]
        checkpoint(TestPoint::GmresDefectBeforePlanRelease);
        release_scratch_shared(res, RoleOp::iterative(2), raw, Some(cap), cancel)
            .map_err(|e| native_issue(St::PlanRelease, Some(2), e.phase, e.error))?;
        #[cfg(test)]
        checkpoint(TestPoint::GmresDefectAfterPlanRelease);
        state.partial.completed_status = Some(status);
        Ok(status)
    })();
    match result {
        Err(issue) => Err(state.failure(*l, c, issue)),
        Ok(status) => {
            let receipt = state.completed(c, status);
            observe!(
                Completed,
                c,
                &state.partial,
                candidate,
                None,
                None,
                None,
                Some(&receipt)
            );
            let projected = if P::PROJECTED {
                if let Some(proof) = state.partial.projected_proof {
                    debug_assert!(proof.completed);
                    P::projection_completed(GmresExactProjectionReceiptV1 {
                        algorithm: GmresExactProjectionAlgorithmV1::ExactOriginalSingletonV1,
                        sweeps: proof.sweeps,
                        proved_columns: proof.proved_columns,
                        changed_columns: proof.changed_columns,
                        authorized_delta: proof.authorized_delta,
                        actions_delta: proof.actions_delta,
                        final_normalized_residual_bits: receipt.final_normalized_residual_bits,
                        rechecked: true,
                    })
                } else {
                    P::projection_absent()
                }
            } else {
                P::projection_absent()
            };
            Ok((receipt, projected))
        }
    }
}

// Exact selected profile subframes, excluding the already separately
// charged shared caller/Draft/Meter retained frame. Real plan and F64 tails
// are numeric reservation roles, not copied arrays in metadata.
// The selected layout/original borrows stay in the shared caller.
// Both profile phases now receive references, not duplicate descriptors.
const PROFILE_BASE: usize = size_of::<Option<DefectLayout>>()
    + 2 * size_of::<&DefectLayout>()
    + size_of::<Option<BoundCsc>>()
    + 2 * size_of::<&BoundCsc>()
    + size_of::<Option<ExactOriginalInputs>>()
    + 2 * size_of::<&ExactOriginalInputs>()
    + size_of::<Matrix>()
    + size_of::<GmresPolicyV1>()
    + size_of::<Option<ResourceOwnerIdV1>>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut PhaseReservation<3>>()
    + size_of::<&mut Option<NativeBuffer<u64>>>()
    + size_of::<[&mut [f64]; 3]>()
    + size_of::<&[f64]>()
    + size_of::<[usize; 16]>();
const PROFILE_COMMON: usize = PROFILE_BASE + size_of::<State>();
const PROFILE_PLAN: usize = PROFILE_COMMON
    + size_of::<OriginalRowPlan>()
    + size_of::<[&mut [u64]; 3]>()
    + size_of::<Adapter>()
    + size_of::<NativeCscDefectSiteV1>()
    + size_of::<[usize; 16]>();
// The correction's SOLVER_DEFECT_ACTIVE already prices the actual
// ContextInner shared by this Meter, JobBudget and PhaseReservation.
// These nested operations borrow that same Arc referent, never copy
// or create a second ContextInner. Their guard and ledger records are
// still charged in the respective phase.
const PAY_LOCAL: usize = size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<WorkPrepayReceiptV1>()
    + 2 * size_of::<E>()
    + size_of::<[u128; 12]>()
    + size_of::<[usize; 16]>();
// Plan builder's three mutable segment views have returned; only the
// borrowed original plan and actual row/probe views are retained.
const ROW_LOCAL: usize = PROFILE_COMMON
    + size_of::<OriginalRowPlan>()
    + size_of::<Adapter>()
    + size_of::<NativeCscDefectSiteV1>()
    + size_of::<Option<GmresDefectMeritBoundsV1>>()
    + size_of::<GmresDefectMeritBoundsV1>()
    + size_of::<[&[u64]; 3]>()
    + 2 * size_of::<&[f64]>()
    + size_of::<Option<&mut [f64]>>()
    + size_of::<GmresProgressV1>()
    + size_of::<[usize; 16]>();
const PROBE_ACCUMULATE: usize = ROW_LOCAL
    + size_of::<crate::dyadic::Bins<67>>()
    + trial_max_role(PAY_LOCAL, size_of::<Issue>());
// Shared sign_magnitude now copies only one larger side and borrows the
// other. At most two additional arrays (magnitude return/finite-domain
// bound) coexist; denominator and rounding are sequential. A returned
// refusal does not coexist with a completed numeric row.
const PROBE_FINALIZE: usize = ROW_LOCAL
    + size_of::<crate::dyadic::Bins<67>>()
    + trial_max_role(
        2 * size_of::<[u64; 67]>() + size_of::<[u64; 9]>() + size_of::<[[u64; 4]; 2]>(),
        size_of::<Issue>(),
    );
const PROBE_SINK: usize = ROW_LOCAL
    + size_of::<[u64; 9]>()
    + 2 * size_of::<GmresDefectMeritBoundsV1>()
    + size_of::<[u128; 2]>()
    + trial_max_role(PAY_LOCAL, size_of::<Issue>());
const PROFILE_RESERVATION_ACTIVE: usize = PROFILE_COMMON
    + size_of::<MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + size_of::<ReservationEntry>()
    + size_of::<RoleFailure>()
    + size_of::<StageFailure>()
    + size_of::<NativeBuffer<u64>>()
    + size_of::<[Option<(Key, Key)>; 3]>()
    + size_of::<[usize; 24]>();
const PROFILE_RELEASE: usize = PROFILE_COMMON
    + trial_max_role(
        size_of::<RoleOp>()
            + size_of::<NativeBuffer<u64>>()
            + size_of::<Option<Vec<u64>>>()
            + size_of::<[usize; 8]>(),
        size_of::<MutexGuard<'static, LedgerState>>()
            + size_of::<[Option<(Key, Key)>; 3]>()
            + size_of::<ReservationEntry>()
            + size_of::<RoleRecord>()
            + size_of::<RoleSpec>()
            + 2 * size_of::<JobEntry>()
            + size_of::<RoleFailure>()
            + size_of::<[usize; 16]>(),
    );
const PROFILE_RESERVATION: usize = trial_max_role(PROFILE_RESERVATION_ACTIVE, PROFILE_RELEASE);
// The same shared run retains the original plan, actual prior bounds,
// working/q/correction reborrows and nested run workspace slices. No
// native allocation/prepare frames coexist with this numerical work.
const PROFILE_RUN: usize = PROFILE_COMMON
    + size_of::<OriginalRowPlan>()
    + size_of::<GmresDefectMeritBoundsV1>()
    + size_of::<[&mut [f64]; 3]>()
    + size_of::<GmresProgressV1>()
    + size_of::<Matrix>()
    + size_of::<SpmvStrategy>()
    + size_of::<[&mut [f64]; 7]>()
    + size_of::<[usize; 40]>()
    + trial_max_role(
        PAY_LOCAL,
        size_of::<SpmvErrorV1>() + size_of::<GmresErrorV1>(),
    );
// A completed status observer retains State and one compact receipt;
// the failure consumes State and moves its partial into the error.
const PROFILE_RETURN: usize = PROFILE_BASE
    + trial_max_role(
        size_of::<State>() + size_of::<GmresExactDefectReceiptV1>(),
        trial_max_role(
            size_of::<State>() + size_of::<Issue>(),
            size_of::<GmresExactDefectErrorV1>(),
        ),
    )
    + size_of::<[usize; 12]>();
// Projection and the coupled run are disjoint. The existing plan and
// private candidate/working/q/proposal borrows remain, but no extra
// numeric allocation or second ContextInner enters this actual phase.
const PROJECTED_OUTER: usize = PROFILE_COMMON
    + size_of::<OriginalRowPlan>()
    + size_of::<GmresDefectMeritBoundsV1>() // actual current baseline copy
    + size_of::<GmresProgressV1>() // actual initial progress copy
    + 3 * size_of::<&mut [f64]>()
    + size_of::<&mut [f64]>() // proposal and original candidate views are separate
    + size_of::<usize>() // proof prefix length
    + size_of::<WorkPrepayReceiptV1>(); // proof start
const PROJECTED_HELPER: usize = size_of::<ExactProjection>()
    + SHARED_PROOF_FORWARD_BYTES
    + 3 * size_of::<&mut [f64]>() // known/state/remaining
    + size_of::<u64>() // newly
    + 2 * size_of::<usize>() // column and slot
    + size_of::<Option<f64>>() // proposal
    + size_of::<bool>() // known
    + 3 * size_of::<f64>() // coefficient, term, sum
    + trial_max_role(
        PAY_LOCAL,
        // exact represented product equality or exact subtraction,
        // actual mantissa/exponent triples and integer product.
        trial_max_role(
            3 * size_of::<(bool,u64,usize)>() + size_of::<u128>() + 2 * size_of::<u32>(),
            6 * size_of::<f64>() + size_of::<Option<(f64,f64)>>(),
        ),
    );
const PROJECTED_PROOF: usize = PROJECTED_OUTER
    + trial_max_role(
        PROJECTED_HELPER,
        size_of::<ExactProjection>()
            + size_of::<WorkPrepayReceiptV1>()
            + size_of::<A<()>>()
            + size_of::<GmresProjectedProofPartialV1>(),
    );
const PROJECTED_COMPARE: usize = PROFILE_COMMON
    + size_of::<OriginalRowPlan>()
    + size_of::<GmresDefectMeritBoundsV1>()
    + size_of::<GmresProgressV1>()
    + 3 * size_of::<&mut [f64]>()
    + size_of::<&mut [f64]>()
    + size_of::<Adapter>()
    + size_of::<Site>()
    + size_of::<usize>()
    + trial_max_role(PAY_LOCAL, size_of::<Issue>() + size_of::<E>());
const PROJECTED_RETURN: usize = PROFILE_BASE
    + trial_max_role(
        size_of::<State>()
            + trial_max_role(
                size_of::<GmresExactDefectReceiptV1>()
                    + size_of::<GmresProjectedProofPartialV1>()
                    + size_of::<GmresExactProjectionReceiptV1>(),
                // The real receipt moves into the returned pair.
                size_of::<(
                    GmresExactDefectReceiptV1,
                    Option<GmresExactProjectionReceiptV1>,
                )>(),
            ),
        // No completed proof construction when consuming the typed issue.
        trial_max_role(
            size_of::<State>() + size_of::<Issue>(),
            size_of::<GmresExactDefectErrorV1>(),
        ),
    );
pub(super) const DEFECT_EXTRA_BYTES_V1: usize = trial_max_role(
    trial_max_role(
        PROFILE_RESERVATION,
        PROFILE_PLAN + PAY_LOCAL + size_of::<Issue>(),
    ),
    trial_max_role(
        trial_max_role(PROBE_ACCUMULATE, PROBE_FINALIZE),
        trial_max_role(
            PROBE_SINK,
            trial_max_role(
                PROFILE_RUN,
                trial_max_role(
                    PROFILE_RETURN,
                    trial_max_role(
                        PROJECTED_PROOF,
                        trial_max_role(PROJECTED_COMPARE, PROJECTED_RETURN),
                    ),
                ),
            ),
        ),
    ),
);
