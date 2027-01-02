//! One actual generic private correction, original center-equation enclosure,
//! same authored evaluator and explicit unit-qualified represented tolerance.
//! No rank, unique solution, full physical-law certificate or fallback.
#![allow(clippy::result_large_err)]
use super::super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use super::context_gmres::{
    GmresCheckedFailure, GmresTrialFailure, exact_product_equal, finite_sum_with_roundoff,
    policy as gmres_policy,
};
use super::context_mna_drive::{DriveEndpoint, DriveLane, DrivenSeal, UndrivenSeal};
use super::context_mna_solve::accumulate_row_max;
use super::context_mna_structure::{NativeMnaEvaluationParts, NativeMnaEvaluationView, RowUnits};
use super::*;
mod adaptive_be;
mod general_acceptance;
mod open_acceptance;
mod timed_event_schedule;
use crate::physics::normalized_value;
use crate::value_foundation::{
    Shape,
    views::{NativeBinaryF64, StridedLayout},
};
pub use adaptive_be::*;
pub use general_acceptance::*;
pub use open_acceptance::*;
pub use timed_event_schedule::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaCorrectionToleranceV1 {
    pub absolute_a: f64,
    pub absolute_v: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaMeritScaleV1 {
    pub scale_a: f64,
    pub scale_v: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NativeMnaCorrectionAcceptanceV1 {
    RepresentedTolerance(NativeMnaCorrectionToleranceV1),
    StrictRepresentedDescent(NativeMnaMeritScaleV1),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NativeMnaDirectionProfileV1 {
    #[default]
    Unprojected,
    ExactOriginalSingleton,
    ExactOriginalDefectRefinement,
    ExactOriginalProjectedDefectRefinement,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaCorrectionPolicyV1 {
    pub direction_profile: NativeMnaDirectionProfileV1,
    pub damping: f64,
    pub acceptance: NativeMnaCorrectionAcceptanceV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDampingReceiptV1 {
    pub owner_id: ResourceOwnerIdV1,
    pub actual_capacity_bytes: u64,
    pub prepaid: u128,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaMeritBoundsV1 {
    pub old_lower_bits: [u64; 2],
    pub old_upper_bits: [u64; 2],
    pub new_lower_bits: [u64; 2],
    pub new_upper_bits: [u64; 2],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaMeritReceiptV1 {
    pub checked_rows: u64,
    pub bounds: NativeMnaMeritBoundsV1,
    pub work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaTrialAcceptanceReceiptV1 {
    WithinRepresentedTolerance(NativeMnaCorrectionVerifyReceiptV1),
    AcceptedForContinuation(NativeMnaMeritReceiptV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaMeritSideV1 {
    Old,
    New,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaCorrectionStageV1 {
    Entry,
    Bind,
    Validate,
    OriginalCsc,
    NegativeRhs,
    Normalize,
    NormalizedCsc,
    Solve,
    OriginalAudit,
    CandidateScale,
    CandidateAdd,
    Reevaluate,
    Verify,
    Seal,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaCorrectionRoleV1 {
    RowScale,
    NormalizedValues,
    NormalizedRhs,
    OriginalAuditRows,
}
impl NativeMnaCorrectionRoleV1 {
    const ALL: [Self; 4] = [
        Self::RowScale,
        Self::NormalizedValues,
        Self::NormalizedRhs,
        Self::OriginalAuditRows,
    ];
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaCorrectionOperandV1 {
    Topology,
    Parameters,
    Structure,
    Iterate,
    Residual,
    ResidualSumError,
    JacobianValue,
    NumericCoordinates,
    BranchKinds,
    Previous,
    Older,
    AmpereTolerance,
    VoltTolerance,
    Damping,
    AmpereMeritScale,
    VoltMeritScale,
    Evaluation,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaCorrectionCodeV1 {
    ForeignContext,
    WrongJob,
    WrongSource,
    Shape,
    InvalidTolerance,
    UnsupportedMode,
    InvalidDamping,
    InvalidMeritScale,
    MeritNotDecreased,
    MeritUncertain,
    InconsistentZeroRow,
    NormalizationArithmetic,
    ResidualArithmetic,
    ToleranceExceeded,
    Invariant,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct NativeMnaCorrectionPaidV1 {
    pub original_csc: Option<u128>,
    pub negative_rhs: Option<u128>,
    pub normalization: Option<u128>,
    pub normalized_csc: Option<u128>,
    pub solver: Option<u128>,
    pub original_audit: Option<u128>,
    pub candidate_scale: Option<u128>,
    pub candidate_add: Option<u128>,
    pub reevaluation_coefficient: Option<u128>,
    pub reevaluation: Option<u128>,
    pub verification: Option<u128>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaNormalizationReceiptV1 {
    pub owner_ids: [ResourceOwnerIdV1; 2],
    pub lengths: [u64; 3],
    pub requested_bytes: [u128; 3],
    pub actual_capacity_bytes: [u64; 3],
    pub work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaCorrectionAuditReceiptV1 {
    pub checked_rows: u64,
    pub requested_bytes: u128,
    pub actual_capacity_bytes: u64,
    pub work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaCorrectionVerifyReceiptV1 {
    pub checked_rows: u64,
    pub max_ampere_upper_bits: u64,
    pub max_volt_upper_bits: u64,
    pub work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaCorrectionSolverPrefixV1 {
    pub n: u64,
    pub nnz: u64,
    pub restart: u64,
    pub progress: GmresProgressV1,
    pub work: WorkPrepayReceiptV1,
    pub lengths: [u64; 2],
    pub requested_bytes: [u128; 2],
    pub actual_capacity_bytes: [u64; 2],
    pub distinct_input_bytes: u128,
    pub projection: Option<GmresExactProjectionReceiptV1>,
    pub defect_refinement: Option<GmresExactDefectReceiptV1>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaCorrectionReceiptV1 {
    pub input: NativeMnaEvaluationDescriptorV1,
    pub candidate_owner_id: ResourceOwnerIdV1,
    pub policy: NativeMnaCorrectionPolicyV1,
    pub original_csc_prepaid: u128,
    pub negative_rhs: F64AllocationReceiptV1,
    pub normalization: NativeMnaNormalizationReceiptV1,
    pub normalized_csc_prepaid: u128,
    pub solver: GmresReceiptV1,
    pub projection: Option<GmresExactProjectionReceiptV1>,
    pub defect_refinement: Option<GmresExactDefectReceiptV1>,
    pub original_audit: NativeMnaCorrectionAuditReceiptV1,
    pub candidate_scale: Option<NativeMnaDampingReceiptV1>,
    pub candidate_add: F64AllocationReceiptV1,
    pub reevaluation: NativeMnaEvaluationReceiptV1,
    pub acceptance: NativeMnaTrialAcceptanceReceiptV1,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaCorrectionAuditErrorV1 {
    Ledger {
        index: Option<u64>,
        error: E,
        work: WorkPrepayReceiptV1,
    },
    Native {
        role: Option<NativeMnaCorrectionRoleV1>,
        native_phase: Phase,
        error: E,
        requested_bytes: u128,
        actual_capacity_bytes: Option<u64>,
        work: WorkPrepayReceiptV1,
    },
    Arithmetic {
        row: Option<u64>,
        column: Option<u64>,
        slot: Option<u64>,
        work: WorkPrepayReceiptV1,
    },
    RowUnit {
        row: u64,
        work: WorkPrepayReceiptV1,
    },
    Residual {
        row: u64,
        unit: NativeMnaResidualUnitV1,
        lower_bits: u64,
        upper_bits: u64,
        scale_lower_bits: u64,
        threshold_bits: u64,
        work: WorkPrepayReceiptV1,
    },
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaCorrectionCauseV1 {
    Input {
        operand: NativeMnaCorrectionOperandV1,
        code: NativeMnaCorrectionCodeV1,
        index: Option<u64>,
        raw_word: Option<u64>,
        need: Option<u128>,
        cap: Option<u128>,
    },
    Ledger {
        index: Option<u64>,
        error: E,
        work: WorkPrepayReceiptV1,
    },
    Native {
        role: Option<NativeMnaCorrectionRoleV1>,
        native_phase: Phase,
        error: E,
        lengths: [u64; 4],
        requested_bytes: [u128; 4],
        actual_capacity_bytes: [Option<u64>; 4],
        work: WorkPrepayReceiptV1,
    },
    Csc(CscErrorV1),
    F64(F64ErrorV1),
    Gmres(GmresErrorV1),
    Defect(GmresExactDefectErrorV1),
    OriginalAudit {
        error: NativeMnaCorrectionAuditErrorV1,
        solver_prefix: NativeMnaCorrectionSolverPrefixV1,
    },
    TrialLedger {
        when: GmresTrialCheckBoundaryV1,
        error: E,
        solver_prefix: NativeMnaCorrectionSolverPrefixV1,
        audit: Option<Result<NativeMnaCorrectionAuditReceiptV1, NativeMnaCorrectionAuditErrorV1>>,
    },
    Evaluation(NativeMnaModeEvaluationErrorV1),
    RowUnit {
        row: u64,
        work: WorkPrepayReceiptV1,
    },
    FinalResidual {
        code: NativeMnaCorrectionCodeV1,
        row: u64,
        unit: NativeMnaResidualUnitV1,
        center_bits: u64,
        error_bits: u64,
        bound_bits: Option<u64>,
        tolerance_bits: u64,
        work: WorkPrepayReceiptV1,
    },
    MeritRejected {
        code: NativeMnaCorrectionCodeV1,
        receipt: NativeMnaMeritReceiptV1,
    },
    MeritArithmetic {
        side: NativeMnaMeritSideV1,
        row: u64,
        unit: NativeMnaResidualUnitV1,
        center_bits: u64,
        error_bits: u64,
        work: WorkPrepayReceiptV1,
    },
    Normalize {
        code: NativeMnaCorrectionCodeV1,
        row: Option<u64>,
        slot: Option<u64>,
        raw_word: Option<u64>,
        work: WorkPrepayReceiptV1,
    },
}
#[derive(Debug, PartialEq)]
pub struct NativeMnaCorrectionErrorV1 {
    pub stage: NativeMnaCorrectionStageV1,
    pub completed: NativeMnaCorrectionPaidV1,
    pub cause: NativeMnaCorrectionCauseV1,
}
use NativeMnaCorrectionAuditErrorV1 as AuditError;
use NativeMnaCorrectionCauseV1 as Cause;
use NativeMnaCorrectionCodeV1 as Code;
use NativeMnaCorrectionOperandV1 as Op;
use NativeMnaCorrectionRoleV1 as RoleC;
use NativeMnaCorrectionStageV1 as St;
type A<T> = Result<T, NativeMnaCorrectionErrorV1>;
type CResult<T> = Result<T, Cause>;
fn input(
    operand: Op,
    code: Code,
    raw_word: Option<u64>,
    need: Option<u128>,
    cap: Option<u128>,
) -> Cause {
    Cause::Input {
        operand,
        code,
        index: None,
        raw_word,
        need,
        cap,
    }
}
fn bind(op: Op, e: SourceBindingError) -> Cause {
    match e {
        SourceBindingError::ForeignContext => input(op, Code::ForeignContext, None, None, None),
        SourceBindingError::WrongJob => input(op, Code::WrongJob, None, None, None),
        SourceBindingError::Ledger(error) => Cause::Ledger {
            index: None,
            error,
            work: WorkPrepayReceiptV1::default(),
        },
    }
}
fn prefix(
    p: super::context_gmres::TrialPrefix<Option<GmresExactDefectReceiptV1>>,
) -> NativeMnaCorrectionSolverPrefixV1 {
    NativeMnaCorrectionSolverPrefixV1 {
        n: p.n,
        nnz: p.nnz,
        restart: p.restart,
        progress: p.progress,
        work: p.work,
        lengths: p.lengths,
        requested_bytes: p.requested_bytes,
        actual_capacity_bytes: p.actual_capacity_bytes,
        distinct_input_bytes: p.distinct_input_bytes,
        projection: p.projection,
        defect_refinement: p.defect_refinement,
    }
}
struct Meter<'j, 'c> {
    stage: St,
    work: Option<WorkPrepayV1<'j, 'c>>,
    sealed: Option<WorkPrepayReceiptV1>,
}
impl<'j, 'c> Meter<'j, 'c> {
    fn new(job: &'j JobBudgetV1, cancel: &'c AtomicBool, stage: St, work: u128) -> Self {
        Self {
            stage,
            work: Some(WorkPrepayV1::with_ceiling(job, cancel, work)),
            sealed: None,
        }
    }
    fn receipt(&self) -> WorkPrepayReceiptV1 {
        self.sealed
            .unwrap_or_else(|| self.work.as_ref().expect("live correction meter").receipt())
    }
    fn barrier(&mut self, floor: u128) -> R<()> {
        self.work.as_mut().unwrap().barrier(floor)
    }
    fn additional(&self, floor: u128) -> u128 {
        self.work.as_ref().unwrap().additional_needed(floor)
    }
    fn pay(&mut self, index: Option<u64>, cost: u64) -> R<()> {
        #[cfg(test)]
        checkpoint(TestPoint::MnaCorrectionBeforeAction {
            stage: self.stage,
            index,
            cost,
            authorized: self.receipt().authorized,
            prepaid: self.receipt().prepaid,
        });
        self.work.as_mut().unwrap().charge(cost)?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaCorrectionAfterAction {
            stage: self.stage,
            index,
            cost,
            authorized: self.receipt().authorized,
            prepaid: self.receipt().prepaid,
        });
        #[cfg(not(test))]
        let _ = index;
        Ok(())
    }
    fn seal(&mut self) -> R<WorkPrepayReceiptV1> {
        // On failure retain the actual already-accrued work prefix.
        let prior = self.receipt();
        self.sealed = Some(prior);
        let work = self.work.take().unwrap().seal()?;
        self.sealed = Some(work);
        Ok(work)
    }
    fn ledger(&self, index: Option<u64>, error: E) -> Cause {
        Cause::Ledger {
            index,
            error,
            work: self.receipt(),
        }
    }
    fn audit_ledger(&self, index: Option<u64>, error: E) -> AuditError {
        AuditError::Ledger {
            index,
            error,
            work: self.receipt(),
        }
    }
    fn paid(&mut self, index: u64, cost: u64) -> CResult<()> {
        self.pay(Some(index), cost)
            .map_err(|e| self.ledger(Some(index), e))
    }
}
const NORMAL_TABLE: [RoleSpec; 3] = [
    RoleSpec::new(NativePrimitive::F64, false),
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::F64, true),
];
struct NormalDraft<'j> {
    res: PhaseReservation<'j, 3>,
    lengths: [u64; 3],
    requested: [u128; 3],
    actual: [Option<u64>; 3],
    scale: Option<NativeBuffer<f64>>,
    values: Option<NativeBuffer<f64>>,
    rhs: Option<NativeBuffer<f64>>,
    vv: Option<Arc<OwnerInner<f64>>>,
    bb: Option<Arc<OwnerInner<f64>>>,
}
impl Drop for NormalDraft<'_> {
    fn drop(&mut self) {
        if self.res.active == 0 {
            return;
        }
        drop_shared(norm_op(0), &mut self.scale, &mut None);
        drop_shared(norm_op(1), &mut self.values, &mut self.vv);
        drop_shared(norm_op(2), &mut self.rhs, &mut self.bb);
        if self.res.release_roles(self.res.active).is_ok() {
            #[cfg(test)]
            checkpoint(TestPoint::MnaCorrectionAfterRollback);
        }
    }
}
fn norm_op(role: usize) -> RoleOp {
    RoleOp::mna_correction(RoleC::ALL[role], role)
}
impl NormalDraft<'_> {
    fn error(
        &self,
        m: &Meter<'_, '_>,
        role: Option<usize>,
        native_phase: Phase,
        error: E,
        cap: Option<u64>,
    ) -> Cause {
        let mut actual = [self.actual[0], self.actual[1], self.actual[2], None];
        if let Some(r) = role
            && cap.is_some()
        {
            actual[r] = cap;
        }
        Cause::Native {
            role: role.map(|r| RoleC::ALL[r]),
            native_phase,
            error,
            lengths: [self.lengths[0], self.lengths[1], self.lengths[2], 0],
            requested_bytes: [self.requested[0], self.requested[1], self.requested[2], 0],
            actual_capacity_bytes: actual,
            work: m.receipt(),
        }
    }
    fn admit<const N: usize, const F: usize>(
        &mut self,
        m: &Meter<'_, '_>,
        roles: [usize; N],
        lengths: [u64; N],
        floor: u128,
        cancel: &AtomicBool,
    ) -> CResult<()> {
        for (r, n) in roles.into_iter().zip(lengths) {
            self.lengths[r] = n;
            self.requested[r] = NORMAL_TABLE[r].bytes(n);
        }
        self.res
            .admit_stage::<N, F>(roles, lengths, m.additional(floor), cancel)
            .map_err(|e| self.error(m, e.role, e.phase, e.error, None))
    }
}
struct Normalized<'j> {
    values: PinnedF64V1<'j>,
    rhs: PinnedF64V1<'j>,
    receipt: NativeMnaNormalizationReceiptV1,
}
fn normalize<'j>(
    job: &'j JobBudgetV1,
    a: &CanonicalCscViewV1<'_>,
    rhs: &PinnedF64V1<'_>,
    cancel: &AtomicBool,
) -> CResult<Normalized<'j>> {
    let n = a.descriptor().shape.rows;
    let k = a.descriptor().nnz;
    let floor = 4 * u128::from(n) + 2 * u128::from(k);
    let mut m = Meter::new(job, cancel, St::Normalize, floor);
    m.barrier(floor).map_err(|e| m.ledger(None, e))?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaCorrectionAfterScratchFloor {
        stage: m.stage,
        work: m.receipt(),
    });
    let mut d = NormalDraft {
        res: PhaseReservation::new(job, &NORMAL_TABLE),
        lengths: [0; 3],
        requested: [0; 3],
        actual: [None; 3],
        scale: None,
        values: None,
        rhs: None,
        vv: None,
        bb: None,
    };
    macro_rules! alloc {
        ($r:literal,$f:ident) => {{
            let (_, cap) = allocate_shared(&d.res, norm_op($r), &mut d.$f, cancel)
                .map_err(|e| d.error(&m, Some($r), e.phase, e.error, e.actual))?;
            d.actual[$r] = Some(cap);
        }};
    }
    d.admit::<1, 0>(&m, [0], [n], floor, cancel)?;
    alloc!(0, scale);
    let upper = d.scale.as_mut().unwrap().get_mut();
    let mut start = 0usize;
    while start < n as usize {
        let count = (n as usize - start).min(256);
        m.paid(start as u64, count as u64)?;
        upper.resize(start + count, 0.);
        start += count;
    }
    accumulate_row_max(a, upper, |idx| m.paid(idx, 1))?;
    let b = rhs.as_slice();
    for (row, s) in upper.iter_mut().enumerate() {
        m.paid(row as u64, 1)?;
        if *s == 0. {
            let raw = b[row];
            if raw != 0. {
                return Err(Cause::Normalize {
                    code: Code::InconsistentZeroRow,
                    row: Some(row as u64),
                    slot: None,
                    raw_word: Some(raw.to_bits()),
                    work: m.receipt(),
                });
            }
            // Identity scaling only; the true numerical row is still empty.
            *s = 1.;
        }
    }
    d.admit::<2, 2>(&m, [1, 2], [k, n], u128::from(k) + u128::from(n), cancel)?;
    alloc!(1, values);
    alloc!(2, rhs);
    let upper = d.scale.as_mut().unwrap().get_mut();
    let values = d.values.as_mut().unwrap().get_mut();
    let out_rhs = d.rhs.as_mut().unwrap().get_mut();
    for slot in 0..k as usize {
        m.paid(slot as u64, 1)?;
        let row = a.row_idx()[slot] as usize;
        let raw = a.values()[slot];
        values.push(
            normalized_value(raw, upper[row], false).map_err(|_| Cause::Normalize {
                code: Code::NormalizationArithmetic,
                row: Some(row as u64),
                slot: Some(slot as u64),
                raw_word: Some(raw.to_bits()),
                work: m.receipt(),
            })?,
        );
    }
    for (row, s) in upper.iter().enumerate() {
        m.paid(row as u64, 1)?;
        let raw = b[row];
        out_rhs.push(
            normalized_value(raw, *s, true).map_err(|_| Cause::Normalize {
                code: Code::NormalizationArithmetic,
                row: Some(row as u64),
                slot: None,
                raw_word: Some(raw.to_bits()),
                work: m.receipt(),
            })?,
        );
    }
    let work = m.seal().map_err(|e| m.ledger(None, e))?;
    release_scratch_shared(&mut d.res, norm_op(0), &mut d.scale, d.actual[0], cancel)
        .map_err(|e| d.error(&m, Some(0), e.phase, e.error, e.actual))?;
    prepare_shared(
        &d.res,
        norm_op(1),
        &mut d.values,
        &mut d.vv,
        d.actual[1],
        cancel,
    )
    .map_err(|e| d.error(&m, Some(1), e.phase, e.error, e.actual))?;
    prepare_shared(
        &d.res,
        norm_op(2),
        &mut d.rhs,
        &mut d.bb,
        d.actual[2],
        cancel,
    )
    .map_err(|e| d.error(&m, Some(2), e.phase, e.error, e.actual))?;
    let vv = Arc::get_mut(d.vv.as_mut().unwrap()).unwrap();
    let bb = Arc::get_mut(d.bb.as_mut().unwrap()).unwrap();
    let ids = [vv.id, bb.id];
    #[cfg(test)]
    checkpoint(TestPoint::MnaCorrectionBeforeCommit);
    let keys = d
        .res
        .commit_set(
            [
                PendingCommitMember::from_unique(1, vv),
                PendingCommitMember::from_unique(2, bb),
            ],
            cancel,
        )
        .map_err(|e| d.error(&m, None, Phase::Commit, e, None))?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaCorrectionAfterCommit);
    Ok(Normalized {
        values: PinnedF64V1 {
            job,
            key: keys[0],
            owner: TrackedF64V1 {
                inner: d.vv.take().unwrap(),
            },
        },
        rhs: PinnedF64V1 {
            job,
            key: keys[1],
            owner: TrackedF64V1 {
                inner: d.bb.take().unwrap(),
            },
        },
        receipt: NativeMnaNormalizationReceiptV1 {
            owner_ids: ids,
            lengths: d.lengths,
            requested_bytes: d.requested,
            actual_capacity_bytes: d.actual.map(|x| x.expect("accepted normalization role")),
            work,
        },
    })
}
// Directed endpoints use the shared represented addition error and exact
// dyadic product equality; no gratuitous widening of an exact point.
fn directed_add(a: f64, b: f64, up: bool) -> Option<f64> {
    let (q, rem) = finite_sum_with_roundoff(a, b)?;
    let out = if up && rem > 0. {
        q.next_up()
    } else if !up && rem < 0. {
        q.next_down()
    } else {
        q
    };
    out.is_finite().then_some(out)
}
fn product_interval(a: f64, b: f64) -> Option<(f64, f64)> {
    let q = a * b;
    if !q.is_finite() {
        return None;
    }
    if exact_product_equal(a, b, q) {
        return Some((q, q));
    }
    let lo = q.next_down();
    let hi = q.next_up();
    (lo.is_finite() && hi.is_finite()).then_some((lo, hi))
}
fn audit_threshold(scale: f64) -> Option<f64> {
    if !scale.is_finite() || scale < 0. {
        return None;
    }
    let t = 64. * f64::EPSILON;
    let q = t * scale;
    if !q.is_finite() {
        return None;
    }
    if exact_product_equal(t, scale, q) {
        Some(q)
    } else {
        Some(q.next_down().max(0.))
    }
}
fn final_bound(center: f64, error: f64) -> Option<f64> {
    if !center.is_finite() || !error.is_finite() || error < 0. {
        return None;
    }
    directed_add(center.abs(), error, true)
}
const AUDIT_TABLE: [RoleSpec; 1] = [RoleSpec::new(NativePrimitive::MnaAuditRow, false)];
const _: () = assert!(size_of::<AuditRow>() == 24);
fn audit_op() -> RoleOp {
    RoleOp::mna_correction(RoleC::OriginalAuditRows, 0)
}
struct AuditDraft<'j> {
    res: PhaseReservation<'j, 1>,
    rows: Option<NativeBuffer<AuditRow>>,
    requested: u128,
    actual: Option<u64>,
}
impl Drop for AuditDraft<'_> {
    fn drop(&mut self) {
        if self.res.active == 0 {
            return;
        }
        drop_shared(audit_op(), &mut self.rows, &mut None);
        if self.res.release_roles(self.res.active).is_ok() {
            #[cfg(test)]
            checkpoint(TestPoint::MnaCorrectionAfterRollback);
        }
    }
}
impl AuditDraft<'_> {
    fn error(
        &self,
        m: &Meter<'_, '_>,
        role: Option<RoleC>,
        native_phase: Phase,
        error: E,
        cap: Option<u64>,
    ) -> AuditError {
        AuditError::Native {
            role,
            native_phase,
            error,
            requested_bytes: self.requested,
            actual_capacity_bytes: cap.or(self.actual),
            work: m.receipt(),
        }
    }
}
#[cfg(test)]
pub(crate) struct MnaOriginalProjectionBindObservationV1<'a> {
    pub original_csc_owner_ids: [ResourceOwnerIdV1; 3],
    pub original_ptr: &'a [u64],
    pub original_rows: &'a [u64],
    pub original_values: &'a [f64],
    pub original_rhs_owner_id: Option<ResourceOwnerIdV1>,
    pub original_rhs: Option<&'a [f64]>,
    pub normalized_csc_owner_ids: [ResourceOwnerIdV1; 3],
    pub normalized_ptr: &'a [u64],
    pub normalized_rows: &'a [u64],
    pub normalized_values: &'a [f64],
    pub normalized_rhs_owner_id: ResourceOwnerIdV1,
    pub normalized_rhs: &'a [f64],
}
#[cfg(test)]
type OriginalProjectionBindObserver =
    Option<Box<dyn for<'a> FnMut(MnaOriginalProjectionBindObservationV1<'a>)>>;
#[cfg(test)]
thread_local! {
    pub(crate) static TEST_MNA_ORIGINAL_PROJECTION_BIND_PROBE:
        std::cell::RefCell<OriginalProjectionBindObserver> = const { std::cell::RefCell::new(None) };
}
#[cfg(test)]
pub(crate) struct MnaCorrectionAuditObservationV1<'a> {
    pub candidate: &'a [f64],
    pub rows: &'a [AuditRow],
}
#[cfg(test)]
type AuditObserver = Option<Box<dyn for<'a> FnMut(MnaCorrectionAuditObservationV1<'a>)>>;
#[cfg(test)]
thread_local! {pub(crate) static TEST_MNA_CORRECTION_AUDIT_PROBE:std::cell::RefCell<AuditObserver>=const{std::cell::RefCell::new(None)};}
#[cfg(test)]
pub(crate) struct MnaCorrectionCandidateObservationV1<'a> {
    pub direction: &'a [f64],
    pub candidate: &'a [f64],
}
#[cfg(test)]
type CandidateObserver = Option<Box<dyn for<'a> FnMut(MnaCorrectionCandidateObservationV1<'a>)>>;
#[cfg(test)]
thread_local! {pub(crate) static TEST_MNA_CORRECTION_CANDIDATE_PROBE:std::cell::RefCell<CandidateObserver>=const{std::cell::RefCell::new(None)};}
fn unit_index(unit: NativeMnaResidualUnitV1) -> usize {
    usize::from(unit == NativeMnaResidualUnitV1::Volt)
}
fn audit(
    job: &JobBudgetV1,
    a: &CanonicalCscViewV1<'_>,
    f: &[f64],
    delta: &[f64],
    units: RowUnits<'_>,
    cancel: &AtomicBool,
) -> Result<NativeMnaCorrectionAuditReceiptV1, AuditError> {
    let n = a.descriptor().shape.rows;
    let k = a.descriptor().nnz;
    let floor = 40 * u128::from(n) + 256 * u128::from(k);
    let mut m = Meter::new(job, cancel, St::OriginalAudit, floor);
    m.barrier(floor).map_err(|e| m.audit_ledger(None, e))?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaCorrectionAfterScratchFloor {
        stage: m.stage,
        work: m.receipt(),
    });
    let mut d = AuditDraft {
        res: PhaseReservation::new(job, &AUDIT_TABLE),
        rows: None,
        requested: 24 * u128::from(n),
        actual: None,
    };
    d.res
        .admit_stage::<1, 0>([0], [n], m.additional(floor), cancel)
        .map_err(|e| {
            d.error(
                &m,
                e.role.map(|_| RoleC::OriginalAuditRows),
                e.phase,
                e.error,
                None,
            )
        })?;
    let (_, cap) = allocate_shared(&d.res, audit_op(), &mut d.rows, cancel).map_err(|e| {
        d.error(
            &m,
            Some(RoleC::OriginalAuditRows),
            e.phase,
            e.error,
            e.actual,
        )
    })?;
    d.actual = Some(cap);
    let rows = d.rows.as_mut().unwrap().get_mut();
    macro_rules! pay {
        ($idx:expr,$cost:expr) => {{
            let idx = $idx;
            m.pay(Some(idx), $cost)
                .map_err(|e| m.audit_ledger(Some(idx), e))?;
        }};
    }
    let mut start = 0usize;
    while start < n as usize {
        let count = (n as usize - start).min(256);
        pay!(start as u64, 3 * count as u64);
        for &v in &f[start..start + count] {
            rows.push(AuditRow {
                lo: v,
                hi: v,
                scale_lower: v.abs(),
            });
        }
        start += count;
    }
    // The shared checked solver returns exactly the canonical column count.
    for (col, delta_value) in delta[..n as usize].iter().enumerate() {
        pay!(col as u64, 1);
        for slot in a.col_ptr()[col] as usize..a.col_ptr()[col + 1] as usize {
            pay!(slot as u64, 256);
            let row = a.row_idx()[slot] as usize;
            let fail = || AuditError::Arithmetic {
                row: Some(row as u64),
                column: Some(col as u64),
                slot: Some(slot as u64),
                work: m.receipt(),
            };
            let (lo, hi) = product_interval(a.values()[slot], *delta_value).ok_or_else(fail)?;
            let r = &mut rows[row];
            let lower = directed_add(r.lo, lo, false).ok_or_else(fail)?;
            let upper = directed_add(r.hi, hi, true).ok_or_else(fail)?;
            let min_abs = lo.max(-hi).max(0.);
            let scale_lower = directed_add(r.scale_lower, min_abs, false)
                .ok_or_else(fail)?
                .max(0.);
            *r = AuditRow {
                lo: lower,
                hi: upper,
                scale_lower,
            };
        }
    }
    #[cfg(test)]
    TEST_MNA_CORRECTION_AUDIT_PROBE.with(|p| {
        if let Some(probe) = p.borrow_mut().as_mut() {
            probe(MnaCorrectionAuditObservationV1 {
                candidate: delta,
                rows,
            });
        }
    });
    for (row, r) in rows.iter().enumerate() {
        pay!(row as u64, 36);
        let unit = units
            .row_unit(row as u64)
            .ok_or_else(|| AuditError::RowUnit {
                row: row as u64,
                work: m.receipt(),
            })?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaCorrectionAuditUnitRow {
            row: row as u64,
            unit,
        });
        let threshold = audit_threshold(r.scale_lower).ok_or_else(|| AuditError::Arithmetic {
            row: Some(row as u64),
            column: None,
            slot: None,
            work: m.receipt(),
        })?;
        if r.lo.abs().max(r.hi.abs()) > threshold {
            return Err(AuditError::Residual {
                row: row as u64,
                unit,
                lower_bits: r.lo.to_bits(),
                upper_bits: r.hi.to_bits(),
                scale_lower_bits: r.scale_lower.to_bits(),
                threshold_bits: threshold.to_bits(),
                work: m.receipt(),
            });
        }
    }
    let work = m.seal().map_err(|e| m.audit_ledger(None, e))?;
    release_scratch_shared(&mut d.res, audit_op(), &mut d.rows, d.actual, cancel).map_err(|e| {
        d.error(
            &m,
            Some(RoleC::OriginalAuditRows),
            e.phase,
            e.error,
            e.actual,
        )
    })?;
    Ok(NativeMnaCorrectionAuditReceiptV1 {
        checked_rows: n,
        requested_bytes: d.requested,
        actual_capacity_bytes: cap,
        work,
    })
}
fn verify<D: DriveLane>(
    job: &JobBudgetV1,
    evaluation: NativeMnaEvaluationView<'_, '_, D>,
    tolerance: NativeMnaCorrectionToleranceV1,
    cancel: &AtomicBool,
    completed: NativeMnaCorrectionPaidV1,
) -> A<NativeMnaCorrectionVerifyReceiptV1> {
    let desc = evaluation.descriptor().source;
    let n = desc.unknowns;
    let units = evaluation.row_units();
    let floor = 20 * u128::from(n);
    let mut m = Meter::new(job, cancel, St::Verify, floor);
    let wrap = |stage, cause| NativeMnaCorrectionErrorV1 {
        stage,
        completed,
        cause,
    };
    m.barrier(floor)
        .map_err(|e| wrap(St::Verify, m.ledger(None, e)))?;
    let f = evaluation.residual().as_slice();
    let e = evaluation.residual_sum_error().as_slice();
    let (mut max_kcl, mut max_branch) = (0f64, 0f64);
    for row in 0..n as usize {
        m.paid(row as u64, 20)
            .map_err(|cause| wrap(St::Verify, cause))?;
        let unit = units.row_unit(row as u64).ok_or_else(|| {
            wrap(
                St::Verify,
                Cause::RowUnit {
                    row: row as u64,
                    work: m.receipt(),
                },
            )
        })?;
        let (center, error) = (f[row], e[row]);
        #[cfg(test)]
        checkpoint(TestPoint::MnaCorrectionVerifyRow {
            row: row as u64,
            center_bits: center.to_bits(),
            error_bits: error.to_bits(),
            unit,
        });
        let tol = if unit_index(unit) == 0 {
            tolerance.absolute_a
        } else {
            tolerance.absolute_v
        };
        let bound = final_bound(center, error);
        if bound.is_none_or(|b| b > tol) {
            return Err(wrap(
                St::Verify,
                Cause::FinalResidual {
                    code: if bound.is_some() {
                        Code::ToleranceExceeded
                    } else {
                        Code::ResidualArithmetic
                    },
                    row: row as u64,
                    unit,
                    center_bits: center.to_bits(),
                    error_bits: error.to_bits(),
                    bound_bits: bound.map(f64::to_bits),
                    tolerance_bits: tol.to_bits(),
                    work: m.receipt(),
                },
            ));
        }
        if unit_index(unit) == 0 {
            max_kcl = max_kcl.max(bound.unwrap());
        } else {
            max_branch = max_branch.max(bound.unwrap());
        }
    }
    #[cfg(test)]
    checkpoint(TestPoint::MnaCorrectionBeforeVerifySeal);
    let work = m.seal().map_err(|e| wrap(St::Seal, m.ledger(None, e)))?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaCorrectionAfterVerifySeal);
    Ok(NativeMnaCorrectionVerifyReceiptV1 {
        checked_rows: n,
        max_ampere_upper_bits: max_kcl.to_bits(),
        max_volt_upper_bits: max_branch.to_bits(),
        work,
    })
}
fn compare_merit_ratios(a: f64, s: f64, b: f64, t: f64) -> Option<std::cmp::Ordering> {
    if !a.is_finite()
        || a < 0.
        || !b.is_finite()
        || b < 0.
        || !s.is_finite()
        || s <= 0.
        || !t.is_finite()
        || t <= 0.
    {
        return None;
    }
    let product = |x: f64, y: f64| {
        let (_, m, e) = crate::dyadic::parts(x);
        let (_, n, f) = crate::dyadic::parts(y);
        (u128::from(m) * u128::from(n), e + f)
    };
    let (l, le) = product(a, t);
    let (r, re) = product(b, s);
    if l == 0 || r == 0 {
        return Some(l.cmp(&r));
    }
    let lh = 127 - l.leading_zeros();
    let rh = 127 - r.leading_zeros();
    Some(
        (le + lh as usize)
            .cmp(&(re + rh as usize))
            .then_with(|| (l << l.leading_zeros()).cmp(&(r << r.leading_zeros()))),
    )
}
fn merit_abs_interval(center: f64, error: f64) -> Option<(f64, f64)> {
    let upper = final_bound(center, error)?.max(0.);
    let lower = if center.abs() <= error {
        0.
    } else {
        directed_add(center.abs(), -error, false)?.max(0.)
    };
    Some((lower, upper))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MeritClassification {
    AcceptedForContinuation,
    MeritNotDecreased,
    MeritUncertain,
}
fn classify_merit(
    bounds: NativeMnaMeritBoundsV1,
    scales: NativeMnaMeritScaleV1,
) -> Option<MeritClassification> {
    let s = [scales.scale_a, scales.scale_v];
    if s.iter().any(|v| !v.is_finite() || *v <= 0.) {
        return None;
    }
    let ol = bounds.old_lower_bits.map(f64::from_bits);
    let ou = bounds.old_upper_bits.map(f64::from_bits);
    let nl = bounds.new_lower_bits.map(f64::from_bits);
    let nu = bounds.new_upper_bits.map(f64::from_bits);
    for (lo, hi) in [(ol, ou), (nl, nu)] {
        for (a, b) in lo.into_iter().zip(hi) {
            if !a.is_finite() || !b.is_finite() || a < 0. || a > b {
                return None;
            }
        }
    }
    let winner = |x: [f64; 2]| -> Option<usize> {
        Some(usize::from(
            compare_merit_ratios(x[0], s[0], x[1], s[1])?.is_lt(),
        ))
    };
    let oi = winner(ol)?;
    let ni = winner(nu)?;
    if compare_merit_ratios(nu[ni], s[ni], ol[oi], s[oi])?.is_lt() {
        return Some(MeritClassification::AcceptedForContinuation);
    }
    let oi = winner(ou)?;
    let ni = winner(nl)?;
    Some(
        if compare_merit_ratios(nl[ni], s[ni], ou[oi], s[oi])?.is_lt() {
            MeritClassification::MeritUncertain
        } else {
            MeritClassification::MeritNotDecreased
        },
    )
}
#[derive(Default)]
struct MeritAccumulator {
    old_lower: [f64; 2],
    old_upper: [f64; 2],
    new_lower: [f64; 2],
    new_upper: [f64; 2],
}
impl MeritAccumulator {
    fn record(
        &mut self,
        g: usize,
        old: (f64, f64),
        new: (f64, f64),
    ) -> Result<f64, NativeMnaMeritSideV1> {
        let (l, h) = merit_abs_interval(old.0, old.1).ok_or(NativeMnaMeritSideV1::Old)?;
        self.old_lower[g] = self.old_lower[g].max(l);
        self.old_upper[g] = self.old_upper[g].max(h);
        let (l, h) = merit_abs_interval(new.0, new.1).ok_or(NativeMnaMeritSideV1::New)?;
        self.new_lower[g] = self.new_lower[g].max(l);
        self.new_upper[g] = self.new_upper[g].max(h);
        Ok(h)
    }
    fn bounds(&self) -> NativeMnaMeritBoundsV1 {
        NativeMnaMeritBoundsV1 {
            old_lower_bits: self.old_lower.map(f64::to_bits),
            old_upper_bits: self.old_upper.map(f64::to_bits),
            new_lower_bits: self.new_lower.map(f64::to_bits),
            new_upper_bits: self.new_upper.map(f64::to_bits),
        }
    }
}
fn verify_merit<D: DriveLane>(
    job: &JobBudgetV1,
    old: NativeMnaEvaluationView<'_, '_, D>,
    new: NativeMnaEvaluationView<'_, '_, D>,
    scales: NativeMnaMeritScaleV1,
    cancel: &AtomicBool,
    completed: NativeMnaCorrectionPaidV1,
) -> A<NativeMnaMeritReceiptV1> {
    if !same_equation(job, old, new) {
        return Err(NativeMnaCorrectionErrorV1 {
            stage: St::Verify,
            completed,
            cause: input(Op::Evaluation, Code::WrongSource, None, None, None),
        });
    }
    let n = old.descriptor().source.unknowns;
    let units = old.row_units();
    let floor = 36 * u128::from(n) + 128;
    let mut m = Meter::new(job, cancel, St::Verify, floor);
    let wrap = |stage, cause| NativeMnaCorrectionErrorV1 {
        stage,
        completed,
        cause,
    };
    m.barrier(floor)
        .map_err(|e| wrap(St::Verify, m.ledger(None, e)))?;
    let mut accumulator = MeritAccumulator::default();
    let of = old.residual().as_slice();
    let oe = old.residual_sum_error().as_slice();
    let nf = new.residual().as_slice();
    let ne = new.residual_sum_error().as_slice();
    for row in 0..n as usize {
        m.paid(row as u64, 36).map_err(|e| wrap(St::Verify, e))?;
        check_cancel(cancel).map_err(|e| wrap(St::Verify, m.ledger(Some(row as u64), e)))?;
        let unit = units.row_unit(row as u64).ok_or_else(|| {
            wrap(
                St::Verify,
                Cause::RowUnit {
                    row: row as u64,
                    work: m.receipt(),
                },
            )
        })?;
        let (a, b, c, d) = (of[row], oe[row], nf[row], ne[row]);
        #[cfg(test)]
        checkpoint(TestPoint::MnaCorrectionMeritRow {
            row: row as u64,
            old_center_bits: a.to_bits(),
            old_error_bits: b.to_bits(),
            new_center_bits: c.to_bits(),
            new_error_bits: d.to_bits(),
            unit,
        });
        let fail = |side, center: f64, error: f64| {
            wrap(
                St::Verify,
                Cause::MeritArithmetic {
                    side,
                    row: row as u64,
                    unit,
                    center_bits: center.to_bits(),
                    error_bits: error.to_bits(),
                    work: m.receipt(),
                },
            )
        };
        let g = unit_index(unit);
        accumulator
            .record(g, (a, b), (c, d))
            .map_err(|side| match side {
                NativeMnaMeritSideV1::Old => fail(side, a, b),
                NativeMnaMeritSideV1::New => fail(side, c, d),
            })?;
    }
    m.pay(None, 128)
        .map_err(|e| wrap(St::Verify, m.ledger(None, e)))?;
    check_cancel(cancel).map_err(|e| wrap(St::Verify, m.ledger(None, e)))?;
    let bounds = accumulator.bounds();
    let classification = classify_merit(bounds, scales).ok_or_else(|| {
        wrap(
            St::Verify,
            input(Op::Evaluation, Code::Invariant, None, None, None),
        )
    })?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaCorrectionBeforeVerifySeal);
    let work = m.seal().map_err(|e| wrap(St::Seal, m.ledger(None, e)))?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaCorrectionAfterVerifySeal);
    let receipt = NativeMnaMeritReceiptV1 {
        checked_rows: n,
        bounds,
        work,
    };
    match classification {
        MeritClassification::AcceptedForContinuation => Ok(receipt),
        MeritClassification::MeritNotDecreased | MeritClassification::MeritUncertain => {
            Err(NativeMnaCorrectionErrorV1 {
                stage: St::Verify,
                completed: NativeMnaCorrectionPaidV1 {
                    verification: Some(work.prepaid),
                    ..completed
                },
                cause: Cause::MeritRejected {
                    code: if classification == MeritClassification::MeritNotDecreased {
                        Code::MeritNotDecreased
                    } else {
                        Code::MeritUncertain
                    },
                    receipt,
                },
            })
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct EquationKey<D: DriveLane = UndrivenSeal> {
    drive: D,
    method: NativeMnaEvaluationMethodV1,
    history_owner_ids: [Option<ResourceOwnerIdV1>; 2],
    h_bits: Option<u64>,
    previous_h_bits: Option<u64>,
    branch_kind_owner_id: Option<ResourceOwnerIdV1>,
}
impl<D: DriveLane> EquationKey<D> {
    fn from_desc(d: &NativeMnaEvaluationDescriptorV1, drive: D) -> Self {
        Self {
            drive,
            method: d.mode,
            history_owner_ids: d.history_owner_ids,
            h_bits: d.discretization.as_ref().map(|c| c.h_bits),
            previous_h_bits: d.discretization.as_ref().and_then(|c| c.previous_h_bits),
            branch_kind_owner_id: d.branch_kind_owner_id,
        }
    }
}
fn sealed_coefficient(work: &Option<WorkPrepayReceiptV1>, w: u128) -> bool {
    work.as_ref().is_some_and(|r| {
        r.prepaid == w
            && r.authorized == w
            && r.unused == 0
            && r.actions == 1
            && r.refills == 1
            && r.barriers == 2
    })
}
fn mode_matches<D: DriveLane>(
    evaluation: NativeMnaEvaluationView<'_, '_, D>,
    desc: &NativeMnaEvaluationDescriptorV1,
) -> bool {
    let mode = evaluation.mode();
    let coeff = evaluation.coefficient_work_ref();
    if desc.mode != mode.method()
        || desc.history_owner_ids != mode.history().map(|p| p.map(PinnedF64V1::owner_id))
        || desc.branch_kind_owner_id
            != evaluation
                .structure()
                .branch_kinds()
                .map(PinnedU64V1::owner_id)
    {
        return false;
    }
    match (mode, desc.discretization.as_ref()) {
        (NativeMnaEvaluationModeV1::Static, None) => {
            desc.source.family == NativeMnaStructureFamilyV1::Static && coeff.is_none()
        }
        (NativeMnaEvaluationModeV1::Initial | NativeMnaEvaluationModeV1::Event { .. }, None) => {
            coeff.is_none()
        }
        (NativeMnaEvaluationModeV1::BackwardEuler { h, .. }, Some(d)) => {
            h.is_finite()
                && h > 0.
                && d.h_bits == h.to_bits()
                && d.previous_h_bits.is_none()
                && d.ratio_bits.is_none()
                && sealed_coefficient(coeff, 8)
        }
        (NativeMnaEvaluationModeV1::Bdf2 { h, previous_h, .. }, Some(d)) => {
            let equal = h.to_bits() == previous_h.to_bits();
            h.is_finite()
                && h > 0.
                && previous_h.is_finite()
                && previous_h > 0.
                && d.h_bits == h.to_bits()
                && d.previous_h_bits == Some(previous_h.to_bits())
                && d.ratio_bits.is_some_and(|r| {
                    (0.5..=1.5).contains(&f64::from_bits(r)) && (!equal || r == 1f64.to_bits())
                })
                && sealed_coefficient(coeff, if equal { 16 } else { 24 })
        }
        _ => false,
    }
}
fn view_matches<D: DriveLane>(
    evaluation: NativeMnaEvaluationView<'_, '_, D>,
    input_desc: &NativeMnaEvaluationDescriptorV1,
) -> bool {
    let structure = evaluation.structure();
    let sr = structure.receipt_ref();
    let n = input_desc.source.unknowns;
    let source = &input_desc.source;
    !(!mode_matches(evaluation, input_desc)
        || source.nodes.checked_add(source.branch_unknowns) != Some(n)
        || source.voltage_sources.checked_add(source.storage_devices)
            != Some(source.branch_unknowns)
        || source.storage_devices > source.devices
        || source.branch_unknowns > source.devices
        || (source.family == NativeMnaStructureFamilyV1::Static) != (source.storage_devices == 0)
        || structure.branch_kinds().is_none() != (source.branch_unknowns == 0)
        || input_desc.branch_kind_owner_id != sr.branch_kind_owner_id
        || input_desc.source != sr.source
        || input_desc.structure_owner_ids != sr.owner_ids
        || sr.owner_ids
            != [
                structure.col_ptr().owner_id(),
                structure.row_idx().owner_id(),
            ]
        || n.checked_add(1) != Some(structure.col_ptr().len())
        || structure.row_idx().len() != sr.structural_nnz
        || input_desc.structural_nnz != sr.structural_nnz
        || input_desc.x_owner_id != evaluation.iterate().owner_id()
        || input_desc.output_owner_ids
            != [
                evaluation.residual().owner_id(),
                evaluation.residual_sum_error().owner_id(),
                evaluation.jacobian_values().owner_id(),
            ]
        || input_desc.numeric_coordinate_owner_ids
            != [
                evaluation.col_ptr().owner_id(),
                evaluation.row_idx().owner_id(),
            ]
        || input_desc.source.source_owner_ids
            != [
                structure.source_records().owner_id(),
                structure.source_parameters().owner_id(),
            ]
        || input_desc.numeric_nnz > input_desc.structural_nnz
        || (input_desc.coordinate_storage == NativeMnaCoordinateStorageV1::BorrowedStructure)
            != (input_desc.numeric_coordinate_owner_ids == input_desc.structure_owner_ids)
        || input_desc.numeric_nnz != evaluation.jacobian_values().len()
        || evaluation.row_idx().len() != input_desc.numeric_nnz
        || evaluation.iterate().len() != n
        || evaluation.residual().len() != n
        || evaluation.residual_sum_error().len() != n
        || n.checked_add(1) != Some(evaluation.col_ptr().len())
        || input_desc.source.branch_unknowns
            != structure.branch_kinds().map_or(0, PinnedU64V1::len)
        || evaluation
            .mode()
            .history()
            .into_iter()
            .flatten()
            .any(|p| p.len() != n))
}
fn view_local<D: DriveLane>(
    job: &JobBudgetV1,
    evaluation: NativeMnaEvaluationView<'_, '_, D>,
) -> bool {
    macro_rules! local {
        ($pin:expr) => {{
            let pin = $pin;
            Arc::ptr_eq(&job.ctx, &pin.job.ctx)
                && job.key == pin.job.key
                && Arc::ptr_eq(&job.ctx, &pin.owner.inner.ctx)
        }};
    }
    evaluation.drive().local(job, evaluation.structure())
        && local!(evaluation.iterate())
        && local!(evaluation.residual())
        && local!(evaluation.residual_sum_error())
        && local!(evaluation.jacobian_values())
        && local!(evaluation.structure().source_records())
        && local!(evaluation.structure().source_parameters())
        && local!(evaluation.structure().col_ptr())
        && local!(evaluation.structure().row_idx())
        && evaluation
            .structure()
            .branch_kinds()
            .is_none_or(|pin| local!(pin))
        && evaluation
            .mode()
            .history()
            .into_iter()
            .flatten()
            .all(|pin| local!(pin))
        && local!(evaluation.col_ptr())
        && local!(evaluation.row_idx())
}
fn same_equation<D: DriveLane>(
    job: &JobBudgetV1,
    old: NativeMnaEvaluationView<'_, '_, D>,
    new: NativeMnaEvaluationView<'_, '_, D>,
) -> bool {
    let a = old.descriptor_ref();
    let b = new.descriptor_ref();
    std::ptr::eq(old.structure(), new.structure())
        && view_local(job, old)
        && view_local(job, new)
        && view_matches(old, a)
        && view_matches(new, b)
        && EquationKey::from_desc(a, old.drive()) == EquationKey::from_desc(b, new.drive())
}
struct SolvedReceiptPrefix<'j, D: DriveLane = UndrivenSeal> {
    origin_job: &'j JobBudgetV1,
    origin_x_owner_id: ResourceOwnerIdV1,
    origin_f_owner_id: ResourceOwnerIdV1,
    equation: EquationKey<D>,
    receipts: CompletedSolveReceipts,
}
struct CompletedSolveReceipts {
    original_csc_prepaid: u128,
    negative_rhs: F64AllocationReceiptV1,
    normalization: NativeMnaNormalizationReceiptV1,
    normalized_csc_prepaid: u128,
    solver: GmresReceiptV1,
    projection: Option<GmresExactProjectionReceiptV1>,
    defect_refinement: Option<GmresExactDefectReceiptV1>,
    original_audit: NativeMnaCorrectionAuditReceiptV1,
}
impl<D: DriveLane> std::ops::Deref for SolvedReceiptPrefix<'_, D> {
    type Target = CompletedSolveReceipts;
    fn deref(&self) -> &Self::Target {
        &self.receipts
    }
}
impl CompletedSolveReceipts {
    fn paid(&self) -> NativeMnaCorrectionPaidV1 {
        NativeMnaCorrectionPaidV1 {
            original_csc: Some(self.original_csc_prepaid),
            negative_rhs: Some(self.negative_rhs.work_credits),
            normalization: Some(self.normalization.work.prepaid),
            normalized_csc: Some(self.normalized_csc_prepaid),
            solver: Some(self.solver.work.prepaid),
            original_audit: Some(self.original_audit.work.prepaid),
            ..NativeMnaCorrectionPaidV1::default()
        }
    }
    fn paid_after_scale(
        &self,
        scale: Option<NativeMnaDampingReceiptV1>,
    ) -> NativeMnaCorrectionPaidV1 {
        NativeMnaCorrectionPaidV1 {
            candidate_scale: scale.map(|r| r.prepaid),
            ..self.paid()
        }
    }
    fn paid_after_add(
        &self,
        scale: Option<NativeMnaDampingReceiptV1>,
        add: &F64AllocationReceiptV1,
    ) -> NativeMnaCorrectionPaidV1 {
        NativeMnaCorrectionPaidV1 {
            candidate_add: Some(add.work_credits),
            ..self.paid_after_scale(scale)
        }
    }
}
/// Private direction identity and actual paid evidence shared by both backends.
trait DirectionPrefix<D: DriveLane> {
    fn origin_job(&self) -> &JobBudgetV1;
    fn origin_x_owner_id(&self) -> ResourceOwnerIdV1;
    fn origin_f_owner_id(&self) -> ResourceOwnerIdV1;
    fn equation(&self) -> EquationKey<D>;
    fn direction_owner(&self) -> ResourceOwnerIdV1;
    fn paid(&self) -> NativeMnaCorrectionPaidV1;
    fn projection(&self) -> Option<GmresExactProjectionReceiptV1> {
        None
    }
    fn defect(&self) -> Option<GmresExactDefectReceiptV1> {
        None
    }
    fn paid_after_scale(
        &self,
        scale: Option<NativeMnaDampingReceiptV1>,
    ) -> NativeMnaCorrectionPaidV1 {
        NativeMnaCorrectionPaidV1 {
            candidate_scale: scale.map(|r| r.prepaid),
            ..self.paid()
        }
    }
}
impl<D: DriveLane> DirectionPrefix<D> for SolvedReceiptPrefix<'_, D> {
    fn origin_job(&self) -> &JobBudgetV1 {
        self.origin_job
    }
    fn origin_x_owner_id(&self) -> ResourceOwnerIdV1 {
        self.origin_x_owner_id
    }
    fn origin_f_owner_id(&self) -> ResourceOwnerIdV1 {
        self.origin_f_owner_id
    }
    fn equation(&self) -> EquationKey<D> {
        self.equation
    }
    fn direction_owner(&self) -> ResourceOwnerIdV1 {
        self.solver.owner
    }
    fn paid(&self) -> NativeMnaCorrectionPaidV1 {
        self.receipts.paid()
    }
    fn projection(&self) -> Option<GmresExactProjectionReceiptV1> {
        self.projection
    }
    fn defect(&self) -> Option<GmresExactDefectReceiptV1> {
        self.defect_refinement
    }
}
/// Actual ownership or a short borrow of a previously solved direction.
/// No extra pin or Arc is acquired for the borrowed variant.
enum DirectionLease<'a, 'j> {
    Owned(PinnedF64V1<'j>),
    Borrowed(&'a PinnedF64V1<'j>),
}
impl<'j> DirectionLease<'_, 'j> {
    fn pin(&self) -> &PinnedF64V1<'j> {
        match self {
            Self::Owned(value) => value,
            Self::Borrowed(value) => value,
        }
    }
}
impl JobBudgetV1 {
    // Authentication, normalization, both real CSC validations, generic
    // private trial and its original audit end in this scoped function.
    // The temporary pins, policy, source descriptor copy and partial paid
    // summary do not cross its return into a new evaluator transaction.
    pub(super) fn authenticate_mna_structure_pins(
        &self,
        structure: &NativeMnaStructureV1<'_>,
        state: &mut LedgerState,
    ) -> Result<(), (Op, SourceBindingError)> {
        macro_rules! auth {
            ($pin:expr,$operand:expr) => {{
                let pin = $pin;
                self.bind_source(state, pin.job, pin.key, &pin.owner.inner)
                    .map_err(|e| ($operand, e))?;
            }};
        }
        auth!(structure.source_records(), Op::Topology);
        auth!(structure.source_parameters(), Op::Parameters);
        auth!(structure.col_ptr(), Op::Structure);
        auth!(structure.row_idx(), Op::Structure);
        if let Some(pin) = structure.branch_kinds() {
            auth!(pin, Op::BranchKinds);
        }
        Ok(())
    }
    fn authenticate_mna_input_pins(
        &self,
        structure: &NativeMnaStructureV1<'_>,
        iterate: &PinnedF64V1<'_>,
        state: &mut LedgerState,
    ) -> Result<(), (Op, SourceBindingError)> {
        self.authenticate_mna_structure_pins(structure, state)?;
        self.bind_source(state, iterate.job, iterate.key, &iterate.owner.inner)
            .map_err(|e| (Op::Iterate, e))?;
        Ok(())
    }
    pub(super) fn authenticate_mna_evaluation<D: DriveLane>(
        &self,
        evaluation: NativeMnaEvaluationView<'_, '_, D>,
        mut state: MutexGuard<'_, LedgerState>,
    ) -> A<NativeMnaEvaluationDescriptorV1> {
        let completed = NativeMnaCorrectionPaidV1::default();
        macro_rules! wrap {
            ($stage:expr,$cause:expr) => {
                NativeMnaCorrectionErrorV1 {
                    stage: $stage,
                    completed,
                    cause: $cause,
                }
            };
        }
        let structure = evaluation.structure();
        macro_rules! authenticate {
            ($pin:expr,$operand:expr) => {{
                let pin = $pin;
                self.bind_source(&mut state, pin.job, pin.key, &pin.owner.inner)
                    .map_err(|e| wrap!(St::Bind, bind($operand, e)))?;
            }};
        }
        self.authenticate_mna_input_pins(structure, evaluation.iterate(), &mut state)
            .map_err(|(operand, error)| wrap!(St::Bind, bind(operand, error)))?;
        for (pin, operand) in evaluation
            .mode()
            .history()
            .into_iter()
            .zip([Op::Previous, Op::Older])
        {
            if let Some(pin) = pin {
                authenticate!(pin, operand);
            }
        }

        if !evaluation.drive().bind(self, structure, &mut state) {
            return Err(wrap!(
                St::Bind,
                input(Op::Evaluation, Code::WrongSource, None, None, None)
            ));
        }
        authenticate!(evaluation.residual(), Op::Residual);
        authenticate!(evaluation.residual_sum_error(), Op::ResidualSumError);
        authenticate!(evaluation.jacobian_values(), Op::JacobianValue);
        if evaluation.col_ptr().owner_id() != structure.col_ptr().owner_id() {
            authenticate!(evaluation.col_ptr(), Op::NumericCoordinates);
        }
        if evaluation.row_idx().owner_id() != structure.row_idx().owner_id() {
            authenticate!(evaluation.row_idx(), Op::NumericCoordinates);
        }
        drop(state);
        let input_desc = evaluation.descriptor_ref();
        if !view_matches(evaluation, input_desc) {
            return Err(wrap!(
                St::Validate,
                input(Op::Evaluation, Code::WrongSource, None, None, None)
            ));
        }
        Ok(*input_desc)
    }
    fn correct_mna_solve_prefix<'j, D: DriveLane>(
        &'j self,
        evaluation: NativeMnaEvaluationView<'_, 'j, D>,
        policy: GmresPolicyV1,
        trial_policy: &NativeMnaCorrectionPolicyV1,
        cancel: &AtomicBool,
    ) -> A<(PinnedF64V1<'j>, SolvedReceiptPrefix<'j, D>)> {
        let entry = |error| NativeMnaCorrectionErrorV1 {
            stage: St::Entry,
            completed: NativeMnaCorrectionPaidV1::default(),
            cause: Cause::Ledger {
                index: None,
                error,
                work: WorkPrepayReceiptV1::default(),
            },
        };
        let state = self.ctx.admission(cancel).map_err(entry)?;
        state.job(self.key).map_err(entry)?;
        // The shared authority helper owns its own zero paid prefix.
        // Do not retain a second completed table until it returns.
        let (n, origin_x_owner_id, origin_f_owner_id, equation) = {
            let d = self.authenticate_mna_evaluation(evaluation, state)?;
            (
                d.source.unknowns,
                d.x_owner_id,
                d.output_owner_ids[0],
                EquationKey::from_desc(&d, evaluation.drive()),
            )
        };
        let mut completed = NativeMnaCorrectionPaidV1::default();
        macro_rules! wrap {
            ($stage:expr,$cause:expr) => {
                NativeMnaCorrectionErrorV1 {
                    stage: $stage,
                    completed,
                    cause: $cause,
                }
            };
        }
        if !(trial_policy.damping > 0. && trial_policy.damping <= 1.) {
            return Err(wrap!(
                St::Validate,
                input(
                    Op::Damping,
                    Code::InvalidDamping,
                    Some(trial_policy.damping.to_bits()),
                    None,
                    None
                )
            ));
        }
        let (operands, values, strict, code) = match trial_policy.acceptance {
            NativeMnaCorrectionAcceptanceV1::RepresentedTolerance(t) => (
                [Op::AmpereTolerance, Op::VoltTolerance],
                [t.absolute_a, t.absolute_v],
                false,
                Code::InvalidTolerance,
            ),
            NativeMnaCorrectionAcceptanceV1::StrictRepresentedDescent(t) => (
                [Op::AmpereMeritScale, Op::VoltMeritScale],
                [t.scale_a, t.scale_v],
                true,
                Code::InvalidMeritScale,
            ),
        };
        for (op, value) in operands.into_iter().zip(values) {
            if !value.is_finite() || value < 0. || (strict && value == 0.) {
                return Err(wrap!(
                    St::Validate,
                    input(op, code, Some(value.to_bits()), None, None)
                ));
            }
        }
        gmres_policy(n, policy).map_err(|e| wrap!(St::Validate, Cause::Gmres(e)))?;
        let shape = CscShapeV1 { rows: n, cols: n };
        let (original, original_csc_prepaid) = self
            .validate_csc_accounted(
                shape,
                evaluation.col_ptr(),
                evaluation.row_idx(),
                evaluation.jacobian_values(),
                cancel,
            )
            .map_err(|e| wrap!(St::OriginalCsc, Cause::Csc(e)))?;
        completed.original_csc = Some(original_csc_prepaid);
        let (negative, negative_rhs) = self
            .scale_f64(evaluation.residual(), -1., cancel)
            .map_err(|e| wrap!(St::NegativeRhs, Cause::F64(e)))?;
        completed.negative_rhs = Some(negative_rhs.work_credits);
        let Normalized {
            values,
            rhs,
            receipt: normalization,
        } = normalize(self, &original, &negative, cancel).map_err(|e| wrap!(St::Normalize, e))?;
        completed.normalization = Some(normalization.work.prepaid);
        // Only the explicit original-coordinate proof keeps this genuine
        // immutable negative RHS owner alive. Ordinary release stays early.
        let negative = match trial_policy.direction_profile {
            NativeMnaDirectionProfileV1::Unprojected => {
                drop(negative);
                None
            }
            NativeMnaDirectionProfileV1::ExactOriginalSingleton
            | NativeMnaDirectionProfileV1::ExactOriginalDefectRefinement
            | NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement => Some(negative),
        };
        let (normal, normalized_csc_prepaid) = self
            .validate_csc_accounted(
                shape,
                evaluation.col_ptr(),
                evaluation.row_idx(),
                &values,
                cancel,
            )
            .map_err(|e| wrap!(St::NormalizedCsc, Cause::Csc(e)))?;
        completed.normalized_csc = Some(normalized_csc_prepaid);
        // Completed audit prepaid may survive a subsequent real solver
        // cancellation or native commit failure. Never invent solver success.
        let audited_paid = std::cell::Cell::new(None);
        let solved = {
            let f = evaluation.residual().as_slice();
            let units = evaluation.row_units();
            #[cfg(test)]
            TEST_MNA_ORIGINAL_PROJECTION_BIND_PROBE.with(|p| {
                if let Some(probe) = p.borrow_mut().as_mut() {
                    probe(MnaOriginalProjectionBindObservationV1 {
                        original_csc_owner_ids: [
                            original.ptr_pin.owner_id(),
                            original.row_pin.owner_id(),
                            original.value_pin.owner_id(),
                        ],
                        original_ptr: original.col_ptr(),
                        original_rows: original.row_idx(),
                        original_values: original.values(),
                        original_rhs_owner_id: negative.as_ref().map(|v| v.owner_id()),
                        original_rhs: negative.as_ref().map(|v| v.as_slice()),
                        normalized_csc_owner_ids: [
                            normal.ptr_pin.owner_id(),
                            normal.row_pin.owner_id(),
                            normal.value_pin.owner_id(),
                        ],
                        normalized_ptr: normal.col_ptr(),
                        normalized_rows: normal.row_idx(),
                        normalized_values: normal.values(),
                        normalized_rhs_owner_id: rhs.owner_id(),
                        normalized_rhs: rhs.as_slice(),
                    });
                }
            });
            let decide = |delta: &[f64], _: &()| {
                let result = audit(self, &original, f, delta, units, cancel);
                if let Ok(r) = &result {
                    audited_paid.set(Some(r.work.prepaid));
                }
                result
            };
            if trial_policy.direction_profile
                == NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement
            {
                self.gmres_csc_checked_projected_trial(
                    &normal,
                    &rhs,
                    negative.as_ref().map(|v| (&original, v)),
                    policy,
                    cancel,
                    decide,
                )
            } else {
                self.gmres_csc_checked_trial(
                    &normal,
                    &rhs,
                    negative.as_ref().map(|v| (&original, v)),
                    trial_policy.direction_profile
                        == NativeMnaDirectionProfileV1::ExactOriginalDefectRefinement,
                    policy,
                    cancel,
                    decide,
                )
            }
        };
        drop(negative);
        completed.original_audit = audited_paid.get();
        let (delta, solver, projection, defect_refinement, original_audit) = match solved {
            Ok(result) => result,
            Err(GmresTrialFailure::DefectFailed(e)) => {
                return Err(wrap!(St::Solve, Cause::Defect(e)));
            }
            Err(GmresTrialFailure::Failed(GmresCheckedFailure::Solve(e))) => {
                return Err(wrap!(St::Solve, Cause::Gmres(e)));
            }
            Err(GmresTrialFailure::Failed(GmresCheckedFailure::Check(never))) => match never {},
            Err(GmresTrialFailure::CheckRejected {
                reason, prefix: p, ..
            }) => {
                return Err(wrap!(
                    St::OriginalAudit,
                    Cause::OriginalAudit {
                        error: reason,
                        solver_prefix: prefix(p)
                    }
                ));
            }
            Err(GmresTrialFailure::TrialCheckLedger {
                when,
                error,
                prefix: p,
                decision,
                ..
            }) => {
                return Err(wrap!(
                    St::OriginalAudit,
                    Cause::TrialLedger {
                        when,
                        error,
                        solver_prefix: prefix(p),
                        audit: decision
                    }
                ));
            }
        };
        drop(values);
        drop(rhs);
        Ok((
            delta,
            SolvedReceiptPrefix {
                origin_job: self,
                origin_x_owner_id,
                origin_f_owner_id,
                equation,
                receipts: CompletedSolveReceipts {
                    original_csc_prepaid,
                    negative_rhs,
                    normalization,
                    normalized_csc_prepaid,
                    solver,
                    projection,
                    defect_refinement,
                    original_audit,
                },
            },
        ))
    }
    fn apply_direction<'j, D: DriveLane>(
        &'j self,
        evaluation: NativeMnaEvaluationView<'_, 'j, D>,
        delta: DirectionLease<'_, 'j>,
        damping: f64,
        prefix: &impl DirectionPrefix<D>,
        cancel: &AtomicBool,
    ) -> A<(
        PinnedF64V1<'j>,
        Option<NativeMnaDampingReceiptV1>,
        F64AllocationReceiptV1,
    )> {
        // The solve prefix has already authenticated the real input and
        // the actual backend output, and paid its full disjoint work. Refuse accidental
        // stale/wrong reuse without scans, admission or new allocations.
        {
            // Owner IDs are context-local. First bind genuine job/owner
            // provenance in constant space; a borrowed origin job prevents
            // identity reuse while a solved prefix is still alive.
            macro_rules! local {
                ($pin:expr) => {{
                    let pin = $pin;
                    Arc::ptr_eq(&self.ctx, &pin.job.ctx)
                        && self.key == pin.job.key
                        && Arc::ptr_eq(&self.ctx, &pin.owner.inner.ctx)
                }};
            }
            let desc = evaluation.descriptor_ref();
            if !std::ptr::eq(self, prefix.origin_job())
                || !local!(delta.pin())
                || !view_local(self, evaluation)
                || !view_matches(evaluation, desc)
                || EquationKey::from_desc(desc, evaluation.drive()) != prefix.equation()
                || delta.pin().owner_id() != prefix.direction_owner()
                || evaluation.iterate().owner_id() != prefix.origin_x_owner_id()
                || evaluation.residual().owner_id() != prefix.origin_f_owner_id()
                || evaluation.structure().receipt_ref().owner_ids != desc.structure_owner_ids
                || desc.x_owner_id != prefix.origin_x_owner_id()
                || desc.output_owner_ids[0] != prefix.origin_f_owner_id()
            {
                return Err(NativeMnaCorrectionErrorV1 {
                    stage: St::Validate,
                    completed: prefix.paid(),
                    cause: input(Op::Evaluation, Code::WrongSource, None, None, None),
                });
            }
        }
        if !(damping > 0. && damping <= 1.) {
            return Err(NativeMnaCorrectionErrorV1 {
                stage: St::Validate,
                completed: prefix.paid(),
                cause: input(
                    Op::Damping,
                    Code::InvalidDamping,
                    Some(damping.to_bits()),
                    None,
                    None,
                ),
            });
        }
        let (direction, candidate_scale) = if damping == 1. {
            (delta, None)
        } else {
            #[cfg(test)]
            checkpoint(TestPoint::MnaCorrectionBeforeCandidateScale {
                damping_bits: damping.to_bits(),
                delta_owner_id: delta.pin().owner_id(),
            });
            let (direction, scale) = self.scale_f64(delta.pin(), damping, cancel).map_err(|e| {
                NativeMnaCorrectionErrorV1 {
                    stage: St::CandidateScale,
                    completed: prefix.paid(),
                    cause: Cause::F64(e),
                }
            })?;
            let receipt = NativeMnaDampingReceiptV1 {
                owner_id: scale.owner,
                actual_capacity_bytes: scale.actual_capacity_bytes,
                prepaid: scale.work_credits,
            };
            drop(delta);
            #[cfg(test)]
            checkpoint(TestPoint::MnaCorrectionAfterCandidateScale { receipt });
            (DirectionLease::Owned(direction), Some(receipt))
        };
        let n = evaluation.iterate().len();
        macro_rules! wrap {
            ($stage:expr,$cause:expr) => {
                NativeMnaCorrectionErrorV1 {
                    stage: $stage,
                    completed: prefix.paid_after_scale(candidate_scale),
                    cause: $cause,
                }
            };
        }
        let rank1 = Shape::new(&[n], super::super::f64_native::BINARY_POLICY).map_err(|_| {
            wrap!(
                St::CandidateAdd,
                input(Op::Iterate, Code::Shape, None, None, None)
            )
        })?;
        let layout = StridedLayout::canonical(rank1, n).map_err(|_| {
            wrap!(
                St::CandidateAdd,
                input(Op::Iterate, Code::Shape, None, None, None)
            )
        })?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaCorrectionBeforeCandidateAdd {
            damping_bits: damping.to_bits(),
            direction_owner_id: direction.pin().owner_id(),
        });
        let (candidate, candidate_add) = self
            .binary_strided_f64(
                evaluation.iterate(),
                layout,
                direction.pin(),
                layout,
                NativeBinaryF64::Add,
                cancel,
            )
            .map_err(|e| wrap!(St::CandidateAdd, Cause::F64(e)))?;
        #[cfg(test)]
        TEST_MNA_CORRECTION_CANDIDATE_PROBE.with(|p| {
            if let Some(probe) = p.borrow_mut().as_mut() {
                probe(MnaCorrectionCandidateObservationV1 {
                    direction: direction.pin().as_slice(),
                    candidate: candidate.as_slice(),
                });
            }
        });
        drop(direction);
        Ok((candidate, candidate_scale, candidate_add))
    }
    pub fn correct_native_mna_once_v1<'j>(
        &'j self,
        evaluation: &NativeMnaEvaluationV1<'j>,
        policy: GmresPolicyV1,
        trial_policy: NativeMnaCorrectionPolicyV1,
        cancel: &AtomicBool,
    ) -> A<(PinnedF64V1<'j>, NativeMnaCorrectionReceiptV1)> {
        let (delta, prefix) =
            self.correct_mna_solve_prefix(evaluation.view(), policy, &trial_policy, cancel)?;
        let (candidate, candidate_scale, candidate_add) = self.apply_direction(
            evaluation.view(),
            DirectionLease::Owned(delta),
            trial_policy.damping,
            &prefix,
            cancel,
        )?;
        // The owned direction was consumed by apply_direction. Its
        // origin job/key are no longer live in reevaluation; retain only
        // the actual completed receipts needed for the final result.
        let prefix = prefix.receipts;
        let (reevaluation, verification) = {
            let evaluated = match self.evaluate_parts_mode(
                evaluation.view().structure(),
                &candidate,
                evaluation.mode(),
                cancel,
            ) {
                Ok(value) => value,
                Err(e) => {
                    return Err(NativeMnaCorrectionErrorV1 {
                        stage: St::Reevaluate,
                        completed: prefix.paid_after_add(candidate_scale, &candidate_add),
                        cause: Cause::Evaluation(e),
                    });
                }
            };
            let new_view =
                evaluated.view(evaluation.view().structure(), &candidate, evaluation.mode());
            let re = new_view.receipt();
            let completed = NativeMnaCorrectionPaidV1 {
                reevaluation_coefficient: re.coefficient_work.map(|w| w.prepaid),
                reevaluation: Some(re.work.prepaid),
                ..prefix.paid_after_add(candidate_scale, &candidate_add)
            };
            let verification = match trial_policy.acceptance {
                NativeMnaCorrectionAcceptanceV1::RepresentedTolerance(t) => {
                    NativeMnaTrialAcceptanceReceiptV1::WithinRepresentedTolerance(verify(
                        self, new_view, t, cancel, completed,
                    )?)
                }
                NativeMnaCorrectionAcceptanceV1::StrictRepresentedDescent(t) => {
                    NativeMnaTrialAcceptanceReceiptV1::AcceptedForContinuation(verify_merit(
                        self,
                        evaluation.view(),
                        new_view,
                        t,
                        cancel,
                        completed,
                    )?)
                }
            };
            (re, verification)
        };
        let receipt = NativeMnaCorrectionReceiptV1 {
            input: evaluation.receipt().descriptor,
            candidate_owner_id: candidate.owner_id(),
            policy: trial_policy,
            original_csc_prepaid: prefix.original_csc_prepaid,
            negative_rhs: prefix.negative_rhs,
            normalization: prefix.normalization,
            normalized_csc_prepaid: prefix.normalized_csc_prepaid,
            solver: prefix.solver,
            projection: prefix.projection,
            defect_refinement: prefix.defect_refinement,
            original_audit: prefix.original_audit,
            candidate_scale,
            candidate_add,
            reevaluation,
            acceptance: verification,
        };
        Ok((candidate, receipt))
    }
}

// Price actual simultaneous roles, not the sum of sequential numerical
// operations. Error envelopes form only when their active ledger call has
// returned; the callback sees the already retained private GMRES frame.
const fn max_role(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}
const fn max3(a: [usize; 3]) -> usize {
    max_role(a[0], max_role(a[1], a[2]))
}
const fn max4(a: [usize; 4]) -> usize {
    max_role(a[0], max_role(a[1], max_role(a[2], a[3])))
}
const OUTER: usize = size_of::<&NativeMnaEvaluationV1>()
    + size_of::<NativeMnaEvaluationView>()
    + size_of::<u64>()
    + size_of::<[ResourceOwnerIdV1; 2]>()
    + size_of::<EquationKey>()
    + size_of::<&NativeMnaCorrectionPolicyV1>()
    + size_of::<NativeMnaCorrectionPolicyV1>()
    + size_of::<NativeMnaCorrectionPaidV1>()
    + size_of::<GmresPolicyV1>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>();
const NORMAL_OUTER: usize = OUTER
    + size_of::<CanonicalCscViewV1>()
    + size_of::<PinnedF64V1>()
    + size_of::<F64AllocationReceiptV1>()
    + size_of::<u128>();
const NORMAL_ACTIVE: usize = NORMAL_OUTER
    + size_of::<NormalDraft>()
    + size_of::<Meter>()
    + size_of::<ContextInner>()
    + size_of::<[usize; 24]>();
const NORM_ADMIT: usize = NORMAL_ACTIVE
    + max_role(size_of::<RoleFailure>(), size_of::<StageFailure>())
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 3 * size_of::<ReservationEntry>()
    + 2 * size_of::<OwnerEntry>()
    + 2 * size_of::<PinEntry>()
    + size_of::<OwnerInner<f64>>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<[usize; 24]>();
const NORM_COMMIT: usize = NORMAL_ACTIVE
    + 2 * size_of::<PendingCommitMember>()
    + 2 * size_of::<CommitKeyRecord>()
    + 2 * size_of::<RoleRecord>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<ReservationEntry>()
    + 2 * size_of::<OwnerEntry>()
    + 2 * size_of::<PinEntry>()
    + size_of::<Normalized>()
    + size_of::<[usize; 24]>();
const SOLVE_OUTER: usize = OUTER
    + size_of::<NativeMnaNormalizationReceiptV1>()
    + size_of::<F64AllocationReceiptV1>()
    + 2 * size_of::<u128>()
    + size_of::<CanonicalCscViewV1>()
    + size_of::<std::cell::Cell<Option<u128>>>();
// The caller's real f slice and RowUnits survive through the inner
// GMRES call, borrowed by its already-priced decider closure. Their
// scope ends before mapping the returned trial or dropping the pins.
const ORIGINAL_PROOF_PIN: usize = size_of::<Option<PinnedF64V1>>();
const ORIGINAL_PROOF_ARGUMENT: usize = size_of::<Option<(&CanonicalCscViewV1, &PinnedF64V1)>>();
// Existing canonical validator runs with both normalized owners and the
// selected borrowed original proof authority live; it does not allocate.
const NORMALIZED_VALIDATION: usize = SOLVE_OUTER
    + 2 * size_of::<PinnedF64V1>()
    + ORIGINAL_PROOF_PIN
    + super::super::csc_native::CSC_VALIDATION_METADATA_BYTES_V1;
const SOLVE_TRIAL_OUTER: usize = SOLVE_OUTER
    + size_of::<&[f64]>()
    + size_of::<RowUnits>()
    + ORIGINAL_PROOF_PIN
    + ORIGINAL_PROOF_ARGUMENT;
const SOLVER_ORDINARY_ACTIVE: usize = SOLVE_TRIAL_OUTER
    + size_of::<PinnedF64V1>()
    + max3(super::context_gmres::GMRES_METADATA_ROLES_V2);
// Proof runs only after ordinary GMRES, while its Draft, Meter,
// controls and actual caller pins remain. Do not also retain allocation,
// reservation/prepare and independent SpMV subframes of ordinary active.
const SOLVER_PROJECTION_ACTIVE: usize = size_of::<ContextInner>()
    + TRIAL_CALLER
    + super::context_gmres::GMRES_CALLBACK_RETAINED_ROLE_BYTES_V2
    + super::context_gmres::GMRES_EXACT_PROJECTION_EXTRA_BYTES_V1
    // Parent polish inputs remain borrowed during the proof. The actual
    // prepaid ledger transaction holds one guard at a time.
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<&[f64]>()
    + 2 * size_of::<&mut [f64]>()
    + size_of::<GmresPolicyV1>();
// A changed private candidate receives the real normalized residual
// only after the proof's row-scan frame is dead. Retain its actual compact
// completed proof and copied input/slice roles, not the proof's pay frame.
const SOLVER_RECHECK_ACTIVE: usize = SOLVE_TRIAL_OUTER
    + size_of::<PinnedF64V1>()
    + super::context_gmres::GMRES_METADATA_ROLES_V2[1]
    + super::context_gmres::GMRES_EXACT_RECHECK_EXTRA_BYTES_V1;
const SOLVER_DEFECT_ACTIVE: usize = size_of::<ContextInner>()
    + TRIAL_CALLER
    + super::context_gmres::GMRES_DEFECT_EXECUTION_RETAINED_BYTES_V1
    + super::context_gmres::GMRES_EXACT_DEFECT_EXTRA_BYTES_V1;
const SOLVER_ACTIVE: usize = max_role(
    SOLVER_ORDINARY_ACTIVE,
    max_role(
        SOLVER_DEFECT_ACTIVE,
        max_role(SOLVER_PROJECTION_ACTIVE, SOLVER_RECHECK_ACTIVE),
    ),
);
// Audit additionally receives copied f and candidate delta slices and
// one copied RowUnits (actual borrowed tag slice and scalar dimensions).
const AUDIT_OUTER: usize = SOLVE_TRIAL_OUTER
    + size_of::<CanonicalCscViewV1>()
    + 2 * size_of::<PinnedF64V1>()
    + super::context_gmres::GMRES_DEFECT_CALLBACK_RETAINED_ROLE_BYTES_V1
    + super::context_gmres::GMRES_TRIAL_DECIDER_BYTES_V1
    + 2 * size_of::<&[f64]>()
    + size_of::<RowUnits>();
const AUDIT_ACTIVE: usize = AUDIT_OUTER
    + size_of::<AuditDraft>()
    + size_of::<Meter>()
    + size_of::<ContextInner>()
    + size_of::<std::iter::Enumerate<std::slice::Iter<'static, f64>>>()
    + size_of::<[usize; 24]>();
const AUDIT_ADMIT: usize = AUDIT_ACTIVE
    + max_role(size_of::<RoleFailure>(), size_of::<StageFailure>())
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + size_of::<ReservationEntry>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<[usize; 24]>();
const AUDIT_ERROR: usize = AUDIT_ACTIVE
    + size_of::<NativeMnaCorrectionAuditErrorV1>()
    + size_of::<RoleFailure>()
    + size_of::<ReservationEntry>()
    + size_of::<[usize; 24]>();
// The returned trial enum is constructed while the actual private
// GMRES draft/meter is still live; the meter then ends before rollback.
// Its caller keeps both normalized pins and actual canonical views, not
// a second already-formed correction error. Generic inner proof constants
// account the real distinct retained or cleanup phases.
type CorrectionTrialFailure = GmresTrialFailure<
    std::convert::Infallible,
    NativeMnaCorrectionAuditErrorV1,
    (),
    NativeMnaCorrectionAuditReceiptV1,
>;
const TRIAL_CALLER: usize = SOLVE_TRIAL_OUTER
    + size_of::<CanonicalCscViewV1>()
    + 2 * size_of::<PinnedF64V1>()
    + super::context_gmres::GMRES_TRIAL_DECIDER_BYTES_V1;
const TRIAL_TERMINAL: usize = size_of::<ContextInner>()
    + TRIAL_CALLER
    + max_role(
        super::context_gmres::GMRES_TRIAL_TERMINAL_RETAINED_BYTES_V1,
        super::context_gmres::GMRES_TRIAL_TERMINAL_DROP_BYTES_V1,
    )
    + size_of::<CorrectionTrialFailure>()
    + size_of::<[usize; 16]>();
const TRIAL_ACCEPT: usize = size_of::<ContextInner>()
    + TRIAL_CALLER
    + max_role(
        max_role(
            super::context_gmres::GMRES_TRIAL_ACCEPT_SEAL_BYTES_V1,
            super::context_gmres::GMRES_TRIAL_ACCEPT_FINAL_BYTES_V1,
        ),
        // The actual ledger/native guard has returned before mapping a
        // late shared error. The retained private Draft/Meter/caller
        // coexist with copied layout/receipt and typed error construction.
        super::context_gmres::GMRES_TRIAL_TERMINAL_RETAINED_BYTES_V1
            // Shared GmresError has moved into the actual cause/return.
            - size_of::<GmresErrorV1>()
            + super::context_gmres::GMRES_DEFECT_LATE_ERROR_BYTES_V1,
    )
    + size_of::<NativeMnaCorrectionAuditReceiptV1>()
    + size_of::<Option<GmresExactProjectionReceiptV1>>()
    + size_of::<Option<GmresExactDefectReceiptV1>>()
    + super::context_gmres::GMRES_DEFECT_FINAL_LAYOUT_BYTES_V1
    + size_of::<[usize; 16]>();
// Actual F64 pin cleanup: the pin ledger pass finishes before the
// last-owner destructor. Its owner shell was already accounted at the
// genuine allocation; here price the moved vector/control frame, not
// a second numerical owner or simultaneous duplicate lock.
const NORMAL_PIN_CLEANUP: usize = max_role(
    size_of::<Option<Vec<f64>>>() + size_of::<&mut OwnerInner<f64>>(),
    size_of::<MutexGuard<'static, LedgerState>>()
        + max_role(
            size_of::<PinEntry>()
                + size_of::<&mut JobEntry>()
                + 2 * size_of::<Key>()
                + size_of::<[u64; 3]>(),
            size_of::<&OwnerEntry>() + size_of::<&mut OwnerInner<f64>>() + size_of::<[u64; 2]>(),
        )
        + size_of::<[usize; 8]>(),
);
// After private rollback the returned error moves into a domain envelope,
// then the two normalized pins drop sequentially. Count the greater true
// phase rather than add two envelopes that do not coexist.
const DOMAIN_TERMINAL_INPUT: usize = size_of::<ContextInner>()
    + SOLVE_OUTER
    + 2 * size_of::<PinnedF64V1>()
    + size_of::<CorrectionTrialFailure>()
    + size_of::<[usize; 24]>();
const DOMAIN_TERMINAL_DROP: usize = size_of::<ContextInner>()
    + size_of::<NativeMnaCorrectionErrorV1>()
    + 2 * size_of::<PinnedF64V1>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + NORMAL_PIN_CLEANUP
    + size_of::<[usize; 16]>();
// Normalized CSC validation fails before the generic trial or the explicit
// negative-owner drop. Its mapped error coexists with all three live pins
// for the selected profile, released sequentially through the same cleanup.
const EARLY_VALIDATION_DROP: usize = size_of::<ContextInner>()
    + size_of::<NativeMnaCorrectionErrorV1>()
    + 2 * size_of::<PinnedF64V1>()
    + ORIGINAL_PROOF_PIN
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + size_of::<CanonicalCscViewV1>()
    + NORMAL_PIN_CLEANUP
    + size_of::<[usize; 16]>();
// At generic wrapper return the real f/units and two normalized owners and
// optional negative are still caller-live. The private solver frame/decider
// has ended; use the sequential full/narrow return sizing, not a second
// already-formed correction error or duplicate audit/solver envelopes.
// The original Option argument was moved to the wrapper; its actual
// single role is included by the wrapper return helper.
const GENERIC_TRIAL_RETURN: usize = SOLVE_OUTER
    + size_of::<&[f64]>()
    + size_of::<RowUnits>()
    + ORIGINAL_PROOF_PIN
    + size_of::<CanonicalCscViewV1>()
    + 2 * size_of::<PinnedF64V1>()
    + super::context_gmres::gmres_generic_trial_return_role_v1::<
        NativeMnaCorrectionAuditErrorV1,
        NativeMnaCorrectionAuditReceiptV1,
    >();
const DOMAIN_SUCCESS_DROP: usize = size_of::<ContextInner>()
    + SOLVE_OUTER
    + 3 * size_of::<PinnedF64V1>()
    + size_of::<GmresReceiptV1>()
    + size_of::<Option<GmresExactProjectionReceiptV1>>()
    + size_of::<Option<GmresExactDefectReceiptV1>>()
    + size_of::<NativeMnaCorrectionAuditReceiptV1>()
    + NORMAL_PIN_CLEANUP
    + size_of::<[usize; 16]>();
// The selected negative owner is dropped after the shared solver returned;
// the callback and private draft are dead. Its cleanup overlaps the real
// returned trial tuple/error and two normalized owners, not mapped errors.
const ORIGINAL_PROOF_DROP: usize = size_of::<ContextInner>()
    + SOLVE_OUTER
    + 2 * size_of::<PinnedF64V1>()
    + ORIGINAL_PROOF_PIN
    + size_of::<
        Result<
            (
                PinnedF64V1,
                GmresReceiptV1,
                Option<GmresExactProjectionReceiptV1>,
                Option<GmresExactDefectReceiptV1>,
                NativeMnaCorrectionAuditReceiptV1,
            ),
            CorrectionTrialFailure,
        >,
    >()
    + NORMAL_PIN_CLEANUP
    + size_of::<[usize; 16]>();
const AFTER_SOLVE: usize = size_of::<CompletedSolveReceipts>()
    + size_of::<F64AllocationReceiptV1>()
    + size_of::<PinnedF64V1>()
    + size_of::<NativeMnaCorrectionPolicyV1>()
    + size_of::<Option<NativeMnaDampingReceiptV1>>()
    + size_of::<&NativeMnaEvaluationV1>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>();
const VERIFY_ACTIVE: usize = AFTER_SOLVE
    + size_of::<NativeMnaCorrectionPaidV1>()
    + size_of::<NativeMnaEvaluationParts>()
    + 2 * size_of::<NativeMnaEvaluationView>()
    + size_of::<NativeMnaEvaluationReceiptV1>()
    + size_of::<NativeMnaTrialAcceptanceReceiptV1>()
    + size_of::<Option<NativeMnaDampingReceiptV1>>()
    + size_of::<[f64; 12]>()
    + size_of::<[u128; 4]>()
    + size_of::<RowUnits>()
    + size_of::<NativeMnaResidualUnitV1>()
    + size_of::<Meter>()
    + size_of::<[usize; 32]>()
    + size_of::<ContextInner>()
    + size_of::<JobEntry>()
    + size_of::<ResolvedResourcePolicyV1>()
    + size_of::<MutexGuard<'static, LedgerState>>();
const REEVALUATION_OUTER: usize = size_of::<CompletedSolveReceipts>()
    + size_of::<F64AllocationReceiptV1>()
    + size_of::<PinnedF64V1>()
    + size_of::<NativeMnaCorrectionPolicyV1>()
    + size_of::<Option<NativeMnaDampingReceiptV1>>()
    + size_of::<&NativeMnaEvaluationV1>()
    + size_of::<NativeMnaEvaluationModeV1>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>();
// Actual controller-independent application scope. The solved prefix
// remains in its caller, and is only borrowed by this body. During scale
// and Add both variants retain the same policy/source references; only a
// Borrowed original remains after the new scaled Owned lease forms.
const APPLICATION_COMMON: usize = size_of::<SolvedReceiptPrefix>()
    + size_of::<&SolvedReceiptPrefix>()
    + size_of::<NativeMnaCorrectionPolicyV1>()
    + size_of::<&NativeMnaEvaluationV1>()
    + size_of::<NativeMnaEvaluationView>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + size_of::<f64>()
    + size_of::<DirectionLease>();
const APPLICATION_BORROWED_EXTRA: usize = size_of::<PinnedF64V1>();
// Genuine descriptor and structure receipt are borrowed from the
// existing parts, not copied to nested validation frames. Mode is the
// actual copied small enum; coefficient/discretization fields borrowed.
const VIEW_MODE_CHECK: usize = size_of::<NativeMnaEvaluationView>()
    + size_of::<&NativeMnaEvaluationDescriptorV1>()
    + size_of::<NativeMnaEvaluationModeV1>()
    + size_of::<&Option<WorkPrepayReceiptV1>>()
    + size_of::<Option<&NativeMnaDiscretizationV1>>()
    + size_of::<[Option<&PinnedF64V1>; 2]>()
    + size_of::<[Option<ResourceOwnerIdV1>; 2]>()
    + size_of::<[usize; 8]>();
const VIEW_SELF_CHECK: usize = size_of::<NativeMnaEvaluationView>()
    + size_of::<&NativeMnaEvaluationDescriptorV1>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&NativeMnaStructureReceiptV1>()
    + size_of::<&NativeMnaSourceDescriptorV1>()
    + size_of::<u64>()
    + max_role(
        VIEW_MODE_CHECK,
        3 * size_of::<ResourceOwnerIdV1>()
            + size_of::<[Option<&PinnedF64V1>; 2]>()
            + size_of::<[usize; 8]>(),
    );
const VIEW_LOCAL_CHECK: usize = size_of::<&JobBudgetV1>()
    + size_of::<NativeMnaEvaluationView>()
    + size_of::<[Option<&PinnedF64V1>; 2]>()
    + size_of::<NativeMnaEvaluationModeV1>()
    + size_of::<[usize; 8]>();
// One actual caller holds both borrowed descriptors while validating
// old/new views in sequence. Only two compact keys coexist during final
// EqKey comparison, after the nested self-checks have returned.
const SAME_EQUATION_CHECK: usize = size_of::<&JobBudgetV1>()
    + 2 * size_of::<NativeMnaEvaluationView>()
    + 2 * size_of::<&NativeMnaEvaluationDescriptorV1>()
    + max_role(
        max_role(VIEW_LOCAL_CHECK, VIEW_SELF_CHECK),
        2 * size_of::<EquationKey>() + size_of::<[usize; 4]>(),
    );
const APPLICATION_GUARD: usize = APPLICATION_COMMON
    + APPLICATION_BORROWED_EXTRA
    + size_of::<&NativeMnaEvaluationDescriptorV1>()
    + max_role(
        max_role(VIEW_LOCAL_CHECK, VIEW_SELF_CHECK),
        max_role(
            size_of::<EquationKey>() + size_of::<[usize; 8]>(),
            size_of::<NativeMnaCorrectionErrorV1>(),
        ),
    );
const APPLICATION_SCALE: usize =
    APPLICATION_COMMON + APPLICATION_BORROWED_EXTRA + super::super::F64_NATIVE_ROLE_BYTES_V1;
const APPLICATION_ADD: usize = APPLICATION_COMMON
    + APPLICATION_BORROWED_EXTRA
    + size_of::<Option<NativeMnaDampingReceiptV1>>()
    + super::super::F64_BINARY_ROLE_BYTES_V1
    + 2 * size_of::<StridedLayout>()
    + size_of::<Shape>();
// Scale returns the actual new owner and full receipt before the
// original owned lease can drop. In the borrowed path that original is
// still caller-owned and no drop ledger runs for it.
const APPLICATION_SCALE_RESULT: usize = APPLICATION_COMMON
    + size_of::<PinnedF64V1>()
    + size_of::<F64AllocationReceiptV1>()
    + size_of::<NativeMnaDampingReceiptV1>()
    + size_of::<[usize; 8]>();
const APPLICATION_SCALE_RETURN: usize = APPLICATION_SCALE_RESULT
    + max_role(
        size_of::<ContextInner>() + NORMAL_PIN_CLEANUP,
        APPLICATION_BORROWED_EXTRA,
    );
// Add success has an actual candidate owner and receipt, compact scale
// evidence and direction lease. In borrowed damped mode both the caller's
// original pin and the scaled owned direction survive until actual cleanup.
const APPLICATION_RETURN: usize = APPLICATION_COMMON
    + APPLICATION_BORROWED_EXTRA
    + size_of::<PinnedF64V1>()
    + size_of::<F64AllocationReceiptV1>()
    + size_of::<Option<NativeMnaDampingReceiptV1>>()
    + size_of::<ContextInner>()
    + NORMAL_PIN_CLEANUP
    + size_of::<[usize; 8]>();
// Actual native failure has already returned before domain error mapping
// and lease RAII cleanup. Includes guard failure, same no-allocation path.
const APPLICATION_ERROR: usize = APPLICATION_COMMON
    + APPLICATION_BORROWED_EXTRA
    + size_of::<Option<NativeMnaDampingReceiptV1>>()
    + size_of::<NativeMnaCorrectionErrorV1>()
    + size_of::<F64ErrorV1>()
    + size_of::<ContextInner>()
    + NORMAL_PIN_CLEANUP
    + size_of::<[usize; 16]>();
const AUTH_ENTRY: usize = size_of::<&JobBudgetV1>()
    + size_of::<NativeMnaEvaluationView>()
    + size_of::<&NativeMnaEvaluationV1>()
    + size_of::<GmresPolicyV1>()
    + size_of::<NativeMnaCorrectionPolicyV1>()
    + size_of::<&NativeMnaCorrectionPolicyV1>()
    + size_of::<&AtomicBool>()
    + size_of::<NativeMnaCorrectionPaidV1>()
    + size_of::<&NativeMnaStructureV1>();
const AUTH_BIND: usize = AUTH_ENTRY
    + size_of::<ContextInner>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<JobEntry>()
    + size_of::<SourceBindingError>()
    + size_of::<PinEntry>()
    + size_of::<OwnerEntry>()
    + size_of::<NativeMnaCorrectionErrorV1>()
    + size_of::<[Option<&PinnedF64V1>; 2]>()
    + size_of::<[usize; 32]>();
const AUTH_VALIDATE: usize = AUTH_ENTRY
    + size_of::<&NativeMnaEvaluationDescriptorV1>()
    + max_role(
        VIEW_SELF_CHECK,
        max_role(
            size_of::<NativeMnaEvaluationDescriptorV1>(),
            size_of::<NativeMnaCorrectionErrorV1>(),
        ),
    );
pub const MNA_CORRECTION_METADATA_ROLES_V1: [usize; 8] = [
    max_role(AUTH_BIND, AUTH_VALIDATE),
    max_role(
        NORM_ADMIT,
        max_role(
            NORM_COMMIT,
            NORMAL_ACTIVE
                + size_of::<NativeMnaCorrectionCauseV1>()
                + size_of::<RoleFailure>()
                + size_of::<[usize; 24]>(),
        ),
    ),
    max_role(
        max_role(NORMALIZED_VALIDATION, SOLVER_ACTIVE),
        max_role(
            GENERIC_TRIAL_RETURN,
            max_role(
                TRIAL_ACCEPT,
                max_role(DOMAIN_SUCCESS_DROP, ORIGINAL_PROOF_DROP),
            ),
        ),
    ),
    max_role(
        AUDIT_ADMIT,
        max_role(
            AUDIT_ERROR,
            AUDIT_ACTIVE
                + size_of::<[AuditRow; 2]>()
                + size_of::<[f64; 8]>()
                + size_of::<NativeMnaResidualUnitV1>()
                + size_of::<NativeMnaCorrectionAuditReceiptV1>(),
        ),
    ),
    max_role(
        TRIAL_TERMINAL,
        max_role(
            DOMAIN_TERMINAL_INPUT,
            max_role(
                EARLY_VALIDATION_DROP,
                max_role(DOMAIN_TERMINAL_DROP, ORIGINAL_PROOF_DROP),
            ),
        ),
    ),
    max_role(
        max_role(
            APPLICATION_GUARD,
            max_role(APPLICATION_SCALE, APPLICATION_SCALE_RETURN),
        ),
        max_role(
            APPLICATION_ADD,
            max_role(APPLICATION_RETURN, APPLICATION_ERROR),
        ),
    ),
    max_role(
        REEVALUATION_OUTER + max4(MNA_EVALUATION_METADATA_ROLES_V1),
        REEVALUATION_OUTER
            + size_of::<NativeMnaModeEvaluationErrorV1>()
            + size_of::<NativeMnaCorrectionErrorV1>()
            + size_of::<ContextInner>()
            + NORMAL_PIN_CLEANUP,
    ),
    max_role(
        max_role(
            VERIFY_ACTIVE + size_of::<NativeMnaCorrectionCauseV1>(),
            AFTER_SOLVE
                + size_of::<NativeMnaEvaluationParts>()
                + size_of::<NativeMnaCorrectionPaidV1>()
                + size_of::<NativeMnaEvaluationReceiptV1>()
                + 2 * size_of::<NativeMnaEvaluationView>()
                + max_role(SAME_EQUATION_CHECK, size_of::<NativeMnaCorrectionErrorV1>()),
        ),
        AFTER_SOLVE
            + size_of::<NativeMnaEvaluationReceiptV1>()
            + size_of::<NativeMnaCorrectionReceiptV1>(),
    ),
];
const _: () = {
    let roles = MNA_CORRECTION_METADATA_ROLES_V1;
    let mut i = 0;
    while i < roles.len() {
        assert!(roles[i] <= SHELL_BYTES as usize);
        i += 1;
    }
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaNonlinearPolicyV1 {
    pub direction_profile: NativeMnaDirectionProfileV1,
    pub tolerance: NativeMnaCorrectionToleranceV1,
    pub scales: NativeMnaMeritScaleV1,
    pub initial_damping: f64,
    pub minimum_damping: f64,
    pub max_accepted_iterations: u64,
    pub max_backtracks_per_direction: u64,
}
pub struct NativeMnaNonlinearPermitV1 {
    context: Arc<ContextInner>,
}
impl std::fmt::Debug for NativeMnaNonlinearPermitV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaNonlinearPermitV1")
            .finish_non_exhaustive()
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeMnaNonlinearCountsV1 {
    pub directions_issued: u64,
    pub directions_completed: u64,
    pub trials_issued: u64,
    pub trials_completed: u64,
    pub accepted_iterations: u64,
    pub rejected_trials: u64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeMnaNonlinearWorkV1 {
    pub validate: u128,
    pub initial_check: u128,
    pub direction_schedule: u128,
    pub original_csc: u128,
    pub negative_rhs: u128,
    pub normalization: u128,
    pub normalized_csc: u128,
    pub solver: u128,
    pub original_audit: u128,
    pub trial_schedule: u128,
    pub candidate_scale: u128,
    pub candidate_add: u128,
    pub reevaluation_coefficient: u128,
    pub reevaluation: u128,
    pub decision: u128,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaInitialCheckReceiptV1 {
    pub checked_rows: u64,
    pub max_ampere_upper_bits: u64,
    pub max_volt_upper_bits: u64,
    pub within_tolerance: bool,
    pub work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaNonlinearDecisionOutcomeV1 {
    WithinRepresentedTolerance,
    AcceptedForContinuation,
    MeritNotDecreased,
    MeritUncertain,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaNonlinearDecisionReceiptV1 {
    pub checked_rows: u64,
    pub bounds: NativeMnaMeritBoundsV1,
    pub outcome: NativeMnaNonlinearDecisionOutcomeV1,
    pub work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaNonlinearReceiptV1 {
    pub last_completed_projection: Option<GmresExactProjectionReceiptV1>,
    pub last_completed_defect_refinement: Option<GmresExactDefectReceiptV1>,
    pub source: NativeMnaSourceDescriptorV1,
    pub structure_owner_ids: [ResourceOwnerIdV1; 2],
    pub initial_x_owner_id: ResourceOwnerIdV1,
    pub final_x_owner_id: ResourceOwnerIdV1,
    pub policy: NativeMnaNonlinearPolicyV1,
    pub counts: NativeMnaNonlinearCountsV1,
    pub work: NativeMnaNonlinearWorkV1,
    pub initial_check: NativeMnaInitialCheckReceiptV1,
    pub final_decision: Option<NativeMnaNonlinearDecisionReceiptV1>,
    pub final_eval_descriptor: NativeMnaEvaluationDescriptorV1,
}
pub enum NativeMnaNonlinearOutcomeV1<'j> {
    InitialWithinRepresentedTolerance {
        receipt: NativeMnaNonlinearReceiptV1,
    },
    WithinRepresentedTolerance {
        iterate: PinnedF64V1<'j>,
        receipt: NativeMnaNonlinearReceiptV1,
    },
}
impl std::fmt::Debug for NativeMnaNonlinearOutcomeV1<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InitialWithinRepresentedTolerance { receipt } => f
                .debug_struct("InitialWithinRepresentedTolerance")
                .field("receipt", receipt)
                .finish(),
            Self::WithinRepresentedTolerance { iterate, receipt } => f
                .debug_struct("WithinRepresentedTolerance")
                .field("owner_id", &iterate.owner_id())
                .field("receipt", receipt)
                .finish(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaNonlinearStageV1 {
    Entry,
    Bind,
    Validate,
    InitialCheck,
    DirectionSchedule,
    Direction,
    TrialSchedule,
    Candidate,
    Reevaluate,
    Decision,
    Seal,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaNonlinearLimitCodeV1 {
    IterationLimit,
    BacktrackLimit,
    DampingExhausted,
    CounterOverflow,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaNonlinearInputOperandV1 {
    InitialDamping,
    MinimumDamping,
    AmpereTolerance,
    VoltTolerance,
    AmpereMeritScale,
    VoltMeritScale,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaNonlinearCauseV1 {
    WrongPermitContext,
    Input {
        operand: NativeMnaNonlinearInputOperandV1,
        raw_word: u64,
        work: WorkPrepayReceiptV1,
    },
    GmresPolicy {
        error: GmresErrorV1,
        work: WorkPrepayReceiptV1,
    },
    Ledger {
        index: Option<u64>,
        error: E,
        work: WorkPrepayReceiptV1,
    },
    Correction(NativeMnaCorrectionErrorV1),
    Evaluation(NativeMnaModeEvaluationErrorV1),
    WrongEquation,
    RowUnit {
        row: u64,
        work: WorkPrepayReceiptV1,
    },
    RowArithmetic {
        side: NativeMnaMeritSideV1,
        row: u64,
        unit: NativeMnaResidualUnitV1,
        center_bits: u64,
        error_bits: u64,
        work: WorkPrepayReceiptV1,
    },
    Limit {
        code: NativeMnaNonlinearLimitCodeV1,
        lambda_bits: Option<u64>,
        work: Option<WorkPrepayReceiptV1>,
    },
    Invariant,
}
#[derive(Debug, PartialEq)]
pub struct NativeMnaNonlinearErrorV1 {
    pub last_completed_projection: Option<GmresExactProjectionReceiptV1>,
    pub last_completed_defect_refinement: Option<GmresExactDefectReceiptV1>,
    pub stage: NativeMnaNonlinearStageV1,
    pub counts: NativeMnaNonlinearCountsV1,
    pub work: NativeMnaNonlinearWorkV1,
    pub initial_check: Option<NativeMnaInitialCheckReceiptV1>,
    pub last_completed_decision: Option<NativeMnaNonlinearDecisionReceiptV1>,
    pub cause: NativeMnaNonlinearCauseV1,
}
use NativeMnaNonlinearCauseV1 as NCause;
use NativeMnaNonlinearDecisionOutcomeV1 as NDecision;
use NativeMnaNonlinearInputOperandV1 as NInput;
use NativeMnaNonlinearLimitCodeV1 as NLimit;
use NativeMnaNonlinearStageV1 as NSt;
type NA<T> = Result<T, NativeMnaNonlinearErrorV1>;
#[derive(Default)]
struct NonlinearProgress {
    last_completed_projection: Option<GmresExactProjectionReceiptV1>,
    last_completed_defect_refinement: Option<GmresExactDefectReceiptV1>,
    counts: NativeMnaNonlinearCountsV1,
    work: NativeMnaNonlinearWorkV1,
    initial_check: Option<NativeMnaInitialCheckReceiptV1>,
    last_completed_decision: Option<NativeMnaNonlinearDecisionReceiptV1>,
}
impl NonlinearProgress {
    fn fail(&self, stage: NSt, cause: NCause) -> NativeMnaNonlinearErrorV1 {
        NativeMnaNonlinearErrorV1 {
            last_completed_projection: self.last_completed_projection,
            last_completed_defect_refinement: self.last_completed_defect_refinement,
            stage,
            counts: self.counts,
            work: self.work,
            initial_check: self.initial_check,
            last_completed_decision: self.last_completed_decision,
            cause,
        }
    }
    fn limit(
        &self,
        stage: NSt,
        code: NLimit,
        lambda: Option<f64>,
        work: Option<WorkPrepayReceiptV1>,
    ) -> NativeMnaNonlinearErrorV1 {
        self.fail(
            stage,
            NCause::Limit {
                code,
                lambda_bits: lambda.map(f64::to_bits),
                work,
            },
        )
    }
    fn add(&self, stage: NSt, prior: u128, value: u128) -> NA<u128> {
        prior
            .checked_add(value)
            .ok_or_else(|| self.fail(stage, NCause::Invariant))
    }
    fn final_receipt(
        &self,
        initial: NativeMnaEvaluationDescriptorV1,
        final_eval: NativeMnaEvaluationDescriptorV1,
        policy: NativeMnaNonlinearPolicyV1,
        initial_check: NativeMnaInitialCheckReceiptV1,
        final_decision: Option<NativeMnaNonlinearDecisionReceiptV1>,
    ) -> NativeMnaNonlinearReceiptV1 {
        NativeMnaNonlinearReceiptV1 {
            last_completed_projection: self.last_completed_projection,
            last_completed_defect_refinement: self.last_completed_defect_refinement,
            source: initial.source,
            structure_owner_ids: initial.structure_owner_ids,
            initial_x_owner_id: initial.x_owner_id,
            final_x_owner_id: final_eval.x_owner_id,
            policy,
            counts: self.counts,
            work: self.work,
            initial_check,
            final_decision,
            final_eval_descriptor: final_eval,
        }
    }
}
struct NonlinearMeter<'j, 'c> {
    stage: NSt,
    work: WorkPrepayV1<'j, 'c>,
    cancel: &'c AtomicBool,
}
impl<'j, 'c> NonlinearMeter<'j, 'c> {
    fn new(
        job: &'j JobBudgetV1,
        cancel: &'c AtomicBool,
        stage: NSt,
        floor: u128,
        p: &NonlinearProgress,
    ) -> NA<Self> {
        let mut m = Self {
            stage,
            work: WorkPrepayV1::with_ceiling(job, cancel, floor),
            cancel,
        };
        m.work
            .barrier(floor)
            .map_err(|e| m.error(p, stage, None, e))?;
        Ok(m)
    }
    fn receipt(&self) -> WorkPrepayReceiptV1 {
        self.work.receipt()
    }
    fn error(
        &self,
        p: &NonlinearProgress,
        stage: NSt,
        index: Option<u64>,
        error: E,
    ) -> NativeMnaNonlinearErrorV1 {
        p.fail(
            stage,
            NCause::Ledger {
                index,
                error,
                work: self.receipt(),
            },
        )
    }
    fn pay(&mut self, p: &NonlinearProgress, index: Option<u64>, cost: u64) -> NA<()> {
        #[cfg(test)]
        checkpoint(TestPoint::MnaNonlinearBeforeAction {
            stage: self.stage,
            index,
            cost,
            authorized: self.receipt().authorized,
            prepaid: self.receipt().prepaid,
        });
        self.work
            .charge(cost)
            .map_err(|e| self.error(p, self.stage, index, e))?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaNonlinearAfterAction {
            stage: self.stage,
            index,
            cost,
            authorized: self.receipt().authorized,
            prepaid: self.receipt().prepaid,
        });
        check_cancel(self.cancel).map_err(|e| self.error(p, self.stage, index, e))
    }
    fn seal(self, p: &NonlinearProgress) -> NA<WorkPrepayReceiptV1> {
        let work = self.receipt();
        self.work.seal().map_err(|error| {
            p.fail(
                NSt::Seal,
                NCause::Ledger {
                    index: None,
                    error,
                    work,
                },
            )
        })
    }
}
fn nonlinear_policy<S>(
    job: &JobBudgetV1,
    n: u64,
    policy: NativeMnaNonlinearPolicyV1,
    cancel: &AtomicBool,
    p: &mut NonlinearProgress,
    check_backend: impl FnOnce(
        u64,
        &NonlinearProgress,
        WorkPrepayReceiptV1,
    ) -> Result<(), ControllerStop<S>>,
) -> Result<(), ControllerStop<S>> {
    let mut m = NonlinearMeter::new(job, cancel, NSt::Validate, 128, p)?;
    m.pay(p, None, 128)?;
    let invalid = |operand, raw: f64| {
        p.fail(
            NSt::Validate,
            NCause::Input {
                operand,
                raw_word: raw.to_bits(),
                work: m.receipt(),
            },
        )
    };
    if !(policy.initial_damping > 0. && policy.initial_damping <= 1.) {
        return Err(invalid(NInput::InitialDamping, policy.initial_damping).into());
    }
    if !(policy.minimum_damping > 0. && policy.minimum_damping <= policy.initial_damping) {
        return Err(invalid(NInput::MinimumDamping, policy.minimum_damping).into());
    }
    for (operand, value, strict) in [
        (NInput::AmpereTolerance, policy.tolerance.absolute_a, false),
        (NInput::VoltTolerance, policy.tolerance.absolute_v, false),
        (NInput::AmpereMeritScale, policy.scales.scale_a, true),
        (NInput::VoltMeritScale, policy.scales.scale_v, true),
    ] {
        if !value.is_finite() || value < 0. || (strict && value == 0.) {
            return Err(invalid(operand, value).into());
        }
    }
    check_backend(n, p, m.receipt())?;
    let total = p.add(NSt::Validate, p.work.validate, m.receipt().prepaid)?;
    m.seal(p)?;
    p.work.validate = total;
    Ok(())
}
fn nonlinear_initial<D: DriveLane, G: TerminalGate<D>>(
    job: &JobBudgetV1,
    view: NativeMnaEvaluationView<'_, '_, D>,
    tolerance: NativeMnaCorrectionToleranceV1,
    cancel: &AtomicBool,
    p: &mut NonlinearProgress,
) -> NA<(NativeMnaInitialCheckReceiptV1, G::Center)> {
    let desc = view.descriptor().source;
    let n = desc.unknowns;
    let units = view.row_units();
    let cost = if G::TRACK_REPAIR { 21 } else { 20 };
    let mut m = NonlinearMeter::new(
        job,
        cancel,
        NSt::InitialCheck,
        u128::from(cost) * u128::from(n),
        p,
    )?;
    let f = view.residual().as_slice();
    let e = view.residual_sum_error().as_slice();
    let mut maxima = [0f64; 2];
    let mut within = true;
    let mut nonzero = G::Center::default();
    for row in 0..n as usize {
        m.pay(p, Some(row as u64), cost)?;
        let unit = units.row_unit(row as u64).ok_or_else(|| {
            p.fail(
                NSt::InitialCheck,
                NCause::RowUnit {
                    row: row as u64,
                    work: m.receipt(),
                },
            )
        })?;
        let (center, error) = (f[row], e[row]);
        if G::TRACK_REPAIR {
            nonzero.observe(center);
        }
        #[cfg(test)]
        checkpoint(TestPoint::MnaNonlinearInitialRow {
            row: row as u64,
            center_bits: center.to_bits(),
            error_bits: error.to_bits(),
            unit,
        });
        let bound = final_bound(center, error).ok_or_else(|| {
            p.fail(
                NSt::InitialCheck,
                NCause::RowArithmetic {
                    side: NativeMnaMeritSideV1::Old,
                    row: row as u64,
                    unit,
                    center_bits: center.to_bits(),
                    error_bits: error.to_bits(),
                    work: m.receipt(),
                },
            )
        })?;
        let g = unit_index(unit);
        maxima[g] = maxima[g].max(bound);
        let tol = if g == 0 {
            tolerance.absolute_a
        } else {
            tolerance.absolute_v
        };
        within &= bound <= tol;
    }
    let total = p.add(NSt::InitialCheck, p.work.initial_check, m.receipt().prepaid)?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaNonlinearInitialBeforeSeal);
    let work = m.seal(p)?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaNonlinearInitialAfterSeal);
    let receipt = NativeMnaInitialCheckReceiptV1 {
        checked_rows: n,
        max_ampere_upper_bits: maxima[0].to_bits(),
        max_volt_upper_bits: maxima[1].to_bits(),
        within_tolerance: within,
        work,
    };
    p.work.initial_check = total;
    p.initial_check = Some(receipt);
    Ok((receipt, nonzero))
}
fn nonlinear_direction_schedule(
    job: &JobBudgetV1,
    cancel: &AtomicBool,
    p: &mut NonlinearProgress,
) -> NA<u64> {
    let mut m = NonlinearMeter::new(job, cancel, NSt::DirectionSchedule, 64, p)?;
    m.pay(p, None, 64)?;
    let index = p.counts.directions_issued;
    let next = index.checked_add(1).ok_or_else(|| {
        p.limit(
            NSt::DirectionSchedule,
            NLimit::CounterOverflow,
            None,
            Some(m.receipt()),
        )
    })?;
    let total = p.add(
        NSt::DirectionSchedule,
        p.work.direction_schedule,
        m.receipt().prepaid,
    )?;
    m.seal(p)?;
    p.work.direction_schedule = total;
    p.counts.directions_issued = next;
    Ok(index)
}
fn nonlinear_trial_schedule<M: RepairTracking>(
    job: &JobBudgetV1,
    policy: NativeMnaNonlinearPolicyV1,
    previous: Option<f64>,
    backtracks: u64,
    cancel: &AtomicBool,
    p: &mut NonlinearProgress,
    repair: M,
) -> NA<(u64, f64, u64)> {
    let mut m = NonlinearMeter::new(job, cancel, NSt::TrialSchedule, 128, p)?;
    m.pay(p, None, 128)?;
    let lambda = if repair.enabled() {
        1.
    } else {
        previous.map_or(policy.initial_damping, |old| {
            (old * 0.5).max(policy.minimum_damping)
        })
    };
    let total = p.add(
        NSt::TrialSchedule,
        p.work.trial_schedule,
        m.receipt().prepaid,
    )?;
    if previous.is_some_and(|old| !(lambda > 0. && lambda < old)) {
        let work = m.seal(p)?;
        p.work.trial_schedule = total;
        return Err(p.limit(
            NSt::TrialSchedule,
            NLimit::DampingExhausted,
            previous,
            Some(work),
        ));
    }
    let index = p.counts.trials_issued;
    let next = index.checked_add(1).ok_or_else(|| {
        p.limit(
            NSt::TrialSchedule,
            NLimit::CounterOverflow,
            Some(lambda),
            Some(m.receipt()),
        )
    })?;
    let backtracks = if previous.is_some() {
        backtracks.checked_add(1).ok_or_else(|| {
            p.limit(
                NSt::TrialSchedule,
                NLimit::CounterOverflow,
                Some(lambda),
                Some(m.receipt()),
            )
        })?
    } else {
        0
    };
    m.seal(p)?;
    p.work.trial_schedule = total;
    p.counts.trials_issued = next;
    Ok((index, lambda, backtracks))
}
fn nonlinear_direction_completed<D: DriveLane>(
    prefix: &impl DirectionPrefix<D>,
    p: &mut NonlinearProgress,
) -> NA<()> {
    let stage = NSt::Direction;
    let prior = p.work;
    let paid = prefix.paid();
    let required = |v: Option<u128>| v.ok_or_else(|| p.fail(stage, NCause::Invariant));
    let work = NativeMnaNonlinearWorkV1 {
        original_csc: p.add(stage, prior.original_csc, required(paid.original_csc)?)?,
        negative_rhs: p.add(stage, prior.negative_rhs, required(paid.negative_rhs)?)?,
        normalization: p.add(stage, prior.normalization, paid.normalization.unwrap_or(0))?,
        normalized_csc: p.add(
            stage,
            prior.normalized_csc,
            paid.normalized_csc.unwrap_or(0),
        )?,
        solver: p.add(stage, prior.solver, required(paid.solver)?)?,
        original_audit: p.add(stage, prior.original_audit, required(paid.original_audit)?)?,
        ..prior
    };
    let count = p
        .counts
        .directions_completed
        .checked_add(1)
        .ok_or_else(|| p.fail(stage, NCause::Invariant))?;
    p.work = work;
    p.counts.directions_completed = count;
    p.last_completed_projection = prefix.projection();
    p.last_completed_defect_refinement = prefix.defect();
    Ok(())
}
fn nonlinear_application_completed(
    scale: Option<NativeMnaDampingReceiptV1>,
    add: F64AllocationReceiptV1,
    p: &mut NonlinearProgress,
) -> NA<()> {
    let prior = p.work;
    p.work = NativeMnaNonlinearWorkV1 {
        candidate_scale: p.add(
            NSt::Candidate,
            prior.candidate_scale,
            scale.map_or(0, |v| v.prepaid),
        )?,
        candidate_add: p.add(NSt::Candidate, prior.candidate_add, add.work_credits)?,
        ..prior
    };
    Ok(())
}
fn nonlinear_decision<D: DriveLane, G: TerminalGate<D>>(
    job: &JobBudgetV1,
    old: NativeMnaEvaluationView<'_, '_, D>,
    new: NativeMnaEvaluationView<'_, '_, D>,
    policy: NativeMnaNonlinearPolicyV1,
    cancel: &AtomicBool,
    p: &mut NonlinearProgress,
    repair: G::Repair,
) -> NA<(NativeMnaNonlinearDecisionReceiptV1, G::Center, G::Flags)> {
    if !same_equation(job, old, new) {
        return Err(p.fail(NSt::Decision, NCause::WrongEquation));
    }
    let n = old.descriptor().source.unknowns;
    let units = old.row_units();
    let cost = if G::TRACK_REPAIR { 45 } else { 44 };
    let mut m = NonlinearMeter::new(
        job,
        cancel,
        NSt::Decision,
        u128::from(cost) * u128::from(n) + 128,
        p,
    )?;
    let of = old.residual().as_slice();
    let oe = old.residual_sum_error().as_slice();
    let nf = new.residual().as_slice();
    let ne = new.residual_sum_error().as_slice();
    let mut accumulator = MeritAccumulator::default();
    let mut within = true;
    let mut nonzero = G::Center::default();
    for row in 0..n as usize {
        m.pay(p, Some(row as u64), cost)?;
        let unit = units.row_unit(row as u64).ok_or_else(|| {
            p.fail(
                NSt::Decision,
                NCause::RowUnit {
                    row: row as u64,
                    work: m.receipt(),
                },
            )
        })?;
        let (a, b, c, d) = (of[row], oe[row], nf[row], ne[row]);
        if G::TRACK_REPAIR {
            nonzero.observe(c);
        }
        #[cfg(test)]
        checkpoint(TestPoint::MnaNonlinearDecisionRow {
            row: row as u64,
            old_center_bits: a.to_bits(),
            old_error_bits: b.to_bits(),
            new_center_bits: c.to_bits(),
            new_error_bits: d.to_bits(),
            unit,
        });
        let fail = |side, center: f64, error: f64| {
            p.fail(
                NSt::Decision,
                NCause::RowArithmetic {
                    side,
                    row: row as u64,
                    unit,
                    center_bits: center.to_bits(),
                    error_bits: error.to_bits(),
                    work: m.receipt(),
                },
            )
        };
        let g = unit_index(unit);
        let h = accumulator
            .record(g, (a, b), (c, d))
            .map_err(|side| match side {
                NativeMnaMeritSideV1::Old => fail(side, a, b),
                NativeMnaMeritSideV1::New => fail(side, c, d),
            })?;
        within &= h
            <= if g == 0 {
                policy.tolerance.absolute_a
            } else {
                policy.tolerance.absolute_v
            };
    }
    m.pay(p, None, 128)?;
    let bounds = accumulator.bounds();
    let mut flags = G::Flags::default();
    let outcome = if within && !repair.enabled() {
        if G::TRACK_REPAIR {
            flags.record(within, false);
        }
        NDecision::WithinRepresentedTolerance
    } else {
        match classify_merit(bounds, policy.scales)
            .ok_or_else(|| p.fail(NSt::Decision, NCause::Invariant))?
        {
            MeritClassification::AcceptedForContinuation => {
                if G::TRACK_REPAIR {
                    flags.record(within, true);
                }
                if within {
                    NDecision::WithinRepresentedTolerance
                } else {
                    NDecision::AcceptedForContinuation
                }
            }
            MeritClassification::MeritNotDecreased => {
                if G::TRACK_REPAIR {
                    flags.record(within, false);
                }
                NDecision::MeritNotDecreased
            }
            MeritClassification::MeritUncertain => {
                if G::TRACK_REPAIR {
                    flags.record(within, false);
                }
                NDecision::MeritUncertain
            }
        }
    };
    let mut counts = p.counts;
    counts.trials_completed = counts
        .trials_completed
        .checked_add(1)
        .ok_or_else(|| p.fail(NSt::Decision, NCause::Invariant))?;
    // The opt-in repair requires both gates. Strict-descent-only is a
    // numerical classification, but a rejected repair trial, never an
    // accepted controller iteration or a new current state.
    if outcome == NDecision::WithinRepresentedTolerance
        || (!repair.enabled() && outcome == NDecision::AcceptedForContinuation)
    {
        counts.accepted_iterations = counts
            .accepted_iterations
            .checked_add(1)
            .ok_or_else(|| p.fail(NSt::Decision, NCause::Invariant))?;
    } else {
        counts.rejected_trials = counts
            .rejected_trials
            .checked_add(1)
            .ok_or_else(|| p.fail(NSt::Decision, NCause::Invariant))?;
    }
    let total = p.add(NSt::Decision, p.work.decision, m.receipt().prepaid)?;
    #[cfg(test)]
    let candidate_owner_id = new.iterate().owner_id();
    #[cfg(test)]
    checkpoint(TestPoint::MnaNonlinearBeforeDecisionSeal);
    let work = m.seal(p)?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaNonlinearAfterDecisionSeal {
        candidate_owner_id,
        outcome,
    });
    let receipt = NativeMnaNonlinearDecisionReceiptV1 {
        checked_rows: n,
        bounds,
        outcome,
        work,
    };
    p.counts = counts;
    p.work.decision = total;
    p.last_completed_decision = Some(receipt);
    Ok((receipt, nonzero, flags))
}
struct OwnedCurrent<'j, D: DriveLane = UndrivenSeal> {
    parts: NativeMnaEvaluationParts<'j, D>,
    x: PinnedF64V1<'j>,
}
#[allow(clippy::large_enum_variant)] // Inline genuine owned state, no invisible heap.
enum Current<'a, 'j, D: DriveLane = UndrivenSeal> {
    Initial(NativeMnaEvaluationView<'a, 'j, D>),
    Owned(OwnedCurrent<'j, D>),
}
impl<'a, 'j, D: DriveLane> Current<'a, 'j, D> {
    fn view<'b>(
        &'b self,
        structure: &'b NativeMnaStructureV1<'j>,
        mode: NativeMnaEvaluationModeV1<'b>,
    ) -> NativeMnaEvaluationView<'b, 'j, D> {
        match self {
            Self::Initial(view) => *view,
            Self::Owned(current) => current.parts.view(structure, &current.x, mode),
        }
    }
}
enum GateAction<S> {
    Accept,
    Repair,
    Stop(S),
}
#[allow(clippy::large_enum_variant)]
enum ControllerStop<S> {
    Nonlinear(NativeMnaNonlinearErrorV1),
    Gate(S),
}
impl<S> From<NativeMnaNonlinearErrorV1> for ControllerStop<S> {
    fn from(error: NativeMnaNonlinearErrorV1) -> Self {
        Self::Nonlinear(error)
    }
}
trait CenterTracking: Default {
    fn observe(&mut self, center: f64);
    fn nonzero(&self) -> bool;
}
trait RepairTracking: Copy + Default {
    fn enable(&mut self);
    fn enabled(self) -> bool;
}
trait DecisionTracking: Default {
    fn record(&mut self, within: bool, strict: bool);
    fn flags(self) -> (bool, bool);
}
#[derive(Clone, Copy, Default)]
struct NoTracking;
impl CenterTracking for NoTracking {
    fn observe(&mut self, _: f64) {}
    fn nonzero(&self) -> bool {
        false
    }
}
impl RepairTracking for NoTracking {
    fn enable(&mut self) {}
    fn enabled(self) -> bool {
        false
    }
}
impl DecisionTracking for NoTracking {
    fn record(&mut self, _: bool, _: bool) {}
    fn flags(self) -> (bool, bool) {
        (false, false)
    }
}
#[derive(Default)]
struct ActualCenter(bool);
impl CenterTracking for ActualCenter {
    fn observe(&mut self, center: f64) {
        self.0 |= center != 0.;
    }
    fn nonzero(&self) -> bool {
        self.0
    }
}
#[derive(Clone, Copy, Default)]
struct ActualRepair(bool);
impl RepairTracking for ActualRepair {
    fn enable(&mut self) {
        self.0 = true;
    }
    fn enabled(self) -> bool {
        self.0
    }
}
#[derive(Default)]
struct ActualDecisionFlags {
    within: bool,
    strict: bool,
}
impl DecisionTracking for ActualDecisionFlags {
    fn record(&mut self, within: bool, strict: bool) {
        self.within = within;
        self.strict = strict;
    }
    fn flags(self) -> (bool, bool) {
        (self.within, self.strict)
    }
}
trait TerminalGate<D: DriveLane> {
    type Stop;
    type Center: CenterTracking;
    type Repair: RepairTracking;
    type Flags: DecisionTracking;
    const ACTIVE: bool;
    // Physical refinement tracks nonzero centers and merit decisions. Other
    // terminal admission gates must not pay for or perform that extra work.
    const TRACK_REPAIR: bool = Self::ACTIVE;
    fn terminal(
        &mut self,
        job: &JobBudgetV1,
        view: NativeMnaEvaluationView<'_, '_, D>,
        receipt: &NativeMnaNonlinearReceiptV1,
        nonzero: Self::Center,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> GateAction<Self::Stop>;
    fn configure(&mut self, _time: &AcceptanceTime<'_>) {}
    fn direction_issued(&mut self) {}
    fn candidate(&mut self, _descriptor: NativeMnaEvaluationDescriptorV1) {}
    fn decision(
        &mut self,
        _progress: &NonlinearProgress,
        _decision: NativeMnaNonlinearDecisionReceiptV1,
        _flags: Self::Flags,
    ) -> Result<(), Self::Stop> {
        Ok(())
    }
    fn take_physical(&mut self) -> Option<NativeMnaPhysicalAuditReceiptV1> {
        None
    }
    fn take_failure(&mut self) -> Option<NativeMnaPhysicalAuditErrorV1> {
        None
    }
    fn failed_terminal(&self) -> Option<NativeMnaNonlinearReceiptV1> {
        None
    }
}
/// A static direction provider; legacy APIs instantiate only the original GMRES lane.
trait DirectionBackend<D: DriveLane, G: TerminalGate<D>> {
    type Policy: Copy;
    type Prefix<'j>: DirectionPrefix<D>;
    fn validate(
        gate: &mut G,
        n: u64,
        linear: Self::Policy,
        policy: NativeMnaNonlinearPolicyV1,
        p: &NonlinearProgress,
        work: WorkPrepayReceiptV1,
    ) -> Result<(), ControllerStop<G::Stop>>;
    fn solve<'j>(
        gate: &mut G,
        job: &'j JobBudgetV1,
        view: NativeMnaEvaluationView<'_, 'j, D>,
        linear: Self::Policy,
        trial: &NativeMnaCorrectionPolicyV1,
        p: &NonlinearProgress,
        cancel: &AtomicBool,
    ) -> Result<(PinnedF64V1<'j>, Self::Prefix<'j>), ControllerStop<G::Stop>>;
}
struct LegacyDirectionBackend;
impl<D: DriveLane, G: TerminalGate<D>> DirectionBackend<D, G> for LegacyDirectionBackend {
    type Policy = GmresPolicyV1;
    type Prefix<'j> = SolvedReceiptPrefix<'j, D>;
    fn validate(
        _: &mut G,
        n: u64,
        linear: Self::Policy,
        _: NativeMnaNonlinearPolicyV1,
        p: &NonlinearProgress,
        work: WorkPrepayReceiptV1,
    ) -> Result<(), ControllerStop<G::Stop>> {
        gmres_policy(n, linear)
            .map_err(|error| p.fail(NSt::Validate, NCause::GmresPolicy { error, work }))?;
        Ok(())
    }
    fn solve<'j>(
        _: &mut G,
        job: &'j JobBudgetV1,
        view: NativeMnaEvaluationView<'_, 'j, D>,
        linear: Self::Policy,
        trial: &NativeMnaCorrectionPolicyV1,
        p: &NonlinearProgress,
        cancel: &AtomicBool,
    ) -> Result<(PinnedF64V1<'j>, Self::Prefix<'j>), ControllerStop<G::Stop>> {
        job.correct_mna_solve_prefix(view, linear, trial, cancel)
            .map_err(|e| p.fail(NSt::Direction, NCause::Correction(e)).into())
    }
}
struct NoTerminalGate;
impl<D: DriveLane> TerminalGate<D> for NoTerminalGate {
    type Stop = std::convert::Infallible;
    type Center = NoTracking;
    type Repair = NoTracking;
    type Flags = NoTracking;
    const ACTIVE: bool = false;
    fn terminal(
        &mut self,
        _: &JobBudgetV1,
        _: NativeMnaEvaluationView<'_, '_, D>,
        _: &NativeMnaNonlinearReceiptV1,
        _: Self::Center,
        _: NativeMnaNonlinearPolicyV1,
        _: &AtomicBool,
    ) -> GateAction<Self::Stop> {
        GateAction::Accept
    }
}
struct PhysicalRepairGate {
    evidence: Option<NativeMnaPhysicalRefinementEvidenceV1>,
    first_failure: Option<NativeMnaPhysicalAuditErrorV1>,
    terminal_failure: Option<NativeMnaPhysicalAuditErrorV1>,
    eligibility_failure: Option<(E, WorkPrepayReceiptV1)>,
    failed_terminal: Option<NativeMnaNonlinearReceiptV1>,
    physical: Option<NativeMnaPhysicalAuditReceiptV1>,
    refusal: RepairRefusal,
    decision_counts: Option<NativeMnaNonlinearCountsV1>,
    decision_work: Option<NativeMnaNonlinearWorkV1>,
    #[cfg(test)]
    lineages: [Option<u64>; 2],
}
impl PhysicalRepairGate {
    fn new() -> Self {
        Self {
            evidence: None,
            first_failure: None,
            terminal_failure: None,
            eligibility_failure: None,
            failed_terminal: None,
            physical: None,
            refusal: RepairRefusal::Lower,
            decision_counts: None,
            decision_work: None,
            #[cfg(test)]
            lineages: [None; 2],
        }
    }
    fn eligibility(
        &mut self,
        job: &JobBudgetV1,
        nonzero: bool,
        iterations: u64,
        max_iterations: u64,
        cancel: &AtomicBool,
    ) -> GateAction<()> {
        let evidence = self.evidence.as_mut().expect("actual storage witness");
        #[cfg(test)]
        checkpoint(TestPoint::MnaPhysicalRefinementBeforeEligibility {
            witness: evidence.witness,
            first_x_owner_id: evidence.first_descriptor.x_owner_id,
        });
        let mut work = WorkPrepayV1::with_ceiling(job, cancel, 64);
        let paid = work.charge(64).and_then(|()| check_cancel(cancel));
        if let Err(error) = paid {
            let receipt = work.receipt();
            evidence.eligibility_work = Some(receipt);
            self.eligibility_failure = Some((error, receipt));
            self.refusal = RepairRefusal::Eligibility;
            return GateAction::Stop(());
        }
        let reason = if !nonzero {
            Some(RepairRefusal::ZeroResidualCenter)
        } else if iterations >= max_iterations {
            Some(RepairRefusal::IterationLimit)
        } else {
            None
        };
        let before = work.receipt();
        let receipt = match work.seal() {
            Ok(receipt) => receipt,
            Err(error) => {
                evidence.eligibility_work = Some(before);
                self.eligibility_failure = Some((error, before));
                self.refusal = RepairRefusal::Eligibility;
                return GateAction::Stop(());
            }
        };
        evidence.eligibility_work = Some(receipt);
        #[cfg(test)]
        checkpoint(TestPoint::MnaPhysicalRefinementAfterEligibility {
            witness: evidence.witness,
            eligible: reason.is_none(),
            work: receipt,
        });
        if let Some(reason) = reason {
            self.refusal = reason;
            GateAction::Stop(())
        } else {
            GateAction::Repair
        }
    }
    fn finish_error(
        self,
        lower: Option<NativeMnaDrivenAcceptanceErrorV1>,
        prior: Option<(
            NativeMnaInitialAcceptanceCompletedV1,
            NativeMnaDrivePwlReceiptV1,
        )>,
    ) -> NativeMnaPhysicalRefinementErrorV1 {
        let cause = match self.eligibility_failure {
            Some((error, work)) => NativeMnaPhysicalRefinementCauseV1::Eligibility { error, work },
            None => NativeMnaPhysicalRefinementCauseV1::Lower {
                error: lower.expect("actual lower refusal"),
            },
        };
        NativeMnaPhysicalRefinementErrorV1 {
            refusal: self.refusal,
            cause,
            first_failure: self.first_failure,
            refinement: self.evidence,
            decision_counts: self.decision_counts,
            decision_work: self.decision_work,
            eligibility_completed: prior.map(|(completed, _)| completed),
            eligibility_sample: prior.map(|(_, sample)| sample),
        }
    }
}
impl<D: DriveLane> TerminalGate<D> for PhysicalRepairGate {
    type Stop = ();
    type Center = ActualCenter;
    type Repair = ActualRepair;
    type Flags = ActualDecisionFlags;
    const ACTIVE: bool = true;
    fn configure(&mut self, _time: &AcceptanceTime<'_>) {
        #[cfg(test)]
        {
            self.lineages = [_time.predecessor_lineage_id, _time.older_lineage_id];
        }
    }
    fn terminal(
        &mut self,
        job: &JobBudgetV1,
        view: NativeMnaEvaluationView<'_, '_, D>,
        receipt: &NativeMnaNonlinearReceiptV1,
        nonzero: Self::Center,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> GateAction<Self::Stop> {
        let first = self.evidence.is_none();
        #[cfg(test)]
        observe_acceptance_terminal(
            view,
            receipt,
            self.lineages,
            if receipt.initial_x_owner_id == receipt.final_x_owner_id {
                AD::RepinnedAdequate
            } else {
                AD::MovedCorrected
            },
        );
        let witness = std::cell::Cell::new(None);
        let result = if first {
            job.audit_mna_physical_capture(view, &witness, cancel)
        } else {
            job.audit_mna_physical_view(view, cancel)
        };
        #[cfg(test)]
        checkpoint(TestPoint::MnaPhysicalRefinementAfterAudit {
            first,
            passed: result.is_ok(),
            owner: view.iterate().owner_id(),
        });
        match result {
            Ok(physical) => {
                self.physical = Some(physical);
                GateAction::Accept
            }
            Err(error) => {
                self.failed_terminal = Some(*receipt);
                if first && let Some(witness) = witness.get() {
                    self.evidence = Some(NativeMnaPhysicalRefinementEvidenceV1 {
                        first_descriptor: receipt.final_eval_descriptor,
                        witness,
                        first_audit: (&error).into(),
                        first_counts: receipt.counts,
                        eligibility_work: None,
                        repair_direction_issued: false,
                        decision: None,
                        decision_within: None,
                        decision_strict_descent: None,
                        final_candidate_descriptor: None,
                    });
                    self.first_failure = Some(error);
                    self.eligibility(
                        job,
                        nonzero.nonzero(),
                        receipt.counts.accepted_iterations,
                        policy.max_accepted_iterations,
                        cancel,
                    )
                } else {
                    self.terminal_failure = Some(error);
                    GateAction::Stop(())
                }
            }
        }
    }
    fn direction_issued(&mut self) {
        self.evidence
            .as_mut()
            .expect("real eligibility")
            .repair_direction_issued = true;
    }
    fn candidate(&mut self, descriptor: NativeMnaEvaluationDescriptorV1) {
        self.evidence
            .as_mut()
            .expect("real eligibility")
            .final_candidate_descriptor = Some(descriptor);
    }
    fn decision(
        &mut self,
        p: &NonlinearProgress,
        decision: NativeMnaNonlinearDecisionReceiptV1,
        flags: Self::Flags,
    ) -> Result<(), Self::Stop> {
        let (within, strict) = flags.flags();
        let e = self.evidence.as_mut().expect("real eligibility");
        e.decision = Some(decision);
        e.decision_within = Some(within);
        e.decision_strict_descent = Some(strict);
        self.decision_counts = Some(p.counts);
        self.decision_work = Some(p.work);
        #[cfg(test)]
        checkpoint(TestPoint::MnaPhysicalRefinementDecision {
            candidate_owner_id: e
                .final_candidate_descriptor
                .expect("actual reevaluation")
                .x_owner_id,
            within,
            strict_descent: strict,
            decision,
        });
        if !strict {
            self.refusal = match decision.outcome {
                NDecision::MeritUncertain => RepairRefusal::MeritUncertain,
                _ => RepairRefusal::MeritNotDecreased,
            };
            Err(())
        } else if !within {
            self.refusal = RepairRefusal::AbsoluteTolerance;
            Err(())
        } else {
            Ok(())
        }
    }
    fn take_physical(&mut self) -> Option<NativeMnaPhysicalAuditReceiptV1> {
        self.physical.take()
    }
    fn take_failure(&mut self) -> Option<NativeMnaPhysicalAuditErrorV1> {
        if self.eligibility_failure.is_some() {
            return None;
        }
        self.terminal_failure
            .take()
            .or_else(|| self.first_failure.take())
    }
    fn failed_terminal(&self) -> Option<NativeMnaNonlinearReceiptV1> {
        self.failed_terminal
    }
}
struct Converged<'a, 'j, D: DriveLane = UndrivenSeal> {
    current: Current<'a, 'j, D>,
    receipt: NativeMnaNonlinearReceiptV1,
}
impl JobBudgetV1 {
    pub fn solve_native_mna_v1<'j>(
        &'j self,
        permit: &mut NativeMnaNonlinearPermitV1,
        initial: &NativeMnaEvaluationV1<'j>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> NA<NativeMnaNonlinearOutcomeV1<'j>> {
        let terminal = self.solve_mna_terminal(permit, initial.view(), gmres, policy, cancel)?;
        let Converged { current, receipt } = terminal;
        Ok(match current {
            Current::Initial(_) => {
                NativeMnaNonlinearOutcomeV1::InitialWithinRepresentedTolerance { receipt }
            }
            Current::Owned(OwnedCurrent { parts, x }) => {
                drop(parts);
                NativeMnaNonlinearOutcomeV1::WithinRepresentedTolerance {
                    iterate: x,
                    receipt,
                }
            }
        })
    }
    fn solve_mna_terminal<'a, 'j, D: DriveLane>(
        &'j self,
        permit: &mut NativeMnaNonlinearPermitV1,
        initial: NativeMnaEvaluationView<'a, 'j, D>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> NA<Converged<'a, 'j, D>> {
        self.solve_mna_terminal_gated(permit, initial, gmres, policy, cancel, &mut NoTerminalGate)
            .map_err(|e| match e {
                ControllerStop::Nonlinear(error) => error,
                ControllerStop::Gate(never) => match never {},
            })
    }
    #[allow(clippy::too_many_arguments)]
    fn solve_mna_terminal_gated<'a, 'j, D: DriveLane, G: TerminalGate<D>>(
        &'j self,
        permit: &mut NativeMnaNonlinearPermitV1,
        initial: NativeMnaEvaluationView<'a, 'j, D>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        gate: &mut G,
    ) -> Result<Converged<'a, 'j, D>, ControllerStop<G::Stop>> {
        self.solve_mna_terminal_backend::<D, G, LegacyDirectionBackend>(
            permit, initial, gmres, policy, cancel, gate,
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn solve_mna_terminal_backend<
        'a,
        'j,
        D: DriveLane,
        G: TerminalGate<D>,
        B: DirectionBackend<D, G>,
    >(
        &'j self,
        permit: &mut NativeMnaNonlinearPermitV1,
        initial: NativeMnaEvaluationView<'a, 'j, D>,
        linear: B::Policy,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        gate: &mut G,
    ) -> Result<Converged<'a, 'j, D>, ControllerStop<G::Stop>> {
        let mut p = NonlinearProgress::default();
        let entry = |error| {
            p.fail(
                NSt::Entry,
                NCause::Ledger {
                    index: None,
                    error,
                    work: WorkPrepayReceiptV1::default(),
                },
            )
        };
        let state = self.ctx.admission(cancel).map_err(entry)?;
        state.job(self.key).map_err(entry)?;
        if !Arc::ptr_eq(&self.ctx, &permit.context) {
            return Err(p.fail(NSt::Entry, NCause::WrongPermitContext).into());
        }
        let desc = self
            .authenticate_mna_evaluation(initial, state)
            .map_err(|e| {
                p.fail(
                    if e.stage == St::Bind {
                        NSt::Bind
                    } else {
                        NSt::Validate
                    },
                    NCause::Correction(e),
                )
            })?;
        let structure = initial.structure();
        let mode = initial.mode();
        nonlinear_policy(
            self,
            desc.source.unknowns,
            policy,
            cancel,
            &mut p,
            |n, p, work| B::validate(gate, n, linear, policy, p, work),
        )?;
        let (initial_check, first_nonzero) =
            nonlinear_initial::<D, G>(self, initial, policy.tolerance, cancel, &mut p)?;
        let mut current = Current::Initial(initial);
        let mut repair = G::Repair::default();
        if initial_check.within_tolerance {
            let receipt = p.final_receipt(desc, desc, policy, initial_check, None);
            if !G::ACTIVE {
                return Ok(Converged { current, receipt });
            }
            match gate.terminal(self, initial, &receipt, first_nonzero, policy, cancel) {
                GateAction::Accept => return Ok(Converged { current, receipt }),
                GateAction::Repair => repair.enable(),
                GateAction::Stop(stop) => return Err(ControllerStop::Gate(stop)),
            }
        }
        loop {
            if p.counts.accepted_iterations >= policy.max_accepted_iterations {
                return Err(p
                    .limit(NSt::DirectionSchedule, NLimit::IterationLimit, None, None)
                    .into());
            }
            let index = nonlinear_direction_schedule(self, cancel, &mut p)?;
            if repair.enabled() {
                gate.direction_issued();
            }
            let trial_policy = NativeMnaCorrectionPolicyV1 {
                direction_profile: policy.direction_profile,
                damping: if repair.enabled() {
                    1.
                } else {
                    policy.initial_damping
                },
                acceptance: NativeMnaCorrectionAcceptanceV1::RepresentedTolerance(policy.tolerance),
            };
            #[cfg(test)]
            checkpoint(TestPoint::MnaNonlinearBeforeDirection {
                direction_index: index,
                current_x_owner_id: current.view(structure, mode).iterate().owner_id(),
            });
            #[cfg(not(test))]
            let _ = index;
            let (delta, prefix) = B::solve(
                gate,
                self,
                current.view(structure, mode),
                linear,
                &trial_policy,
                &p,
                cancel,
            )?;
            nonlinear_direction_completed::<D>(&prefix, &mut p)?;
            let mut previous = None;
            let mut backtracks = 0;
            loop {
                if let Some(old) = previous {
                    if backtracks >= policy.max_backtracks_per_direction {
                        return Err(p
                            .limit(NSt::TrialSchedule, NLimit::BacktrackLimit, Some(old), None)
                            .into());
                    }
                    if old <= policy.minimum_damping {
                        return Err(p
                            .limit(
                                NSt::TrialSchedule,
                                NLimit::DampingExhausted,
                                Some(old),
                                None,
                            )
                            .into());
                    }
                }
                let (index, lambda, next_backtracks) = nonlinear_trial_schedule(
                    self, policy, previous, backtracks, cancel, &mut p, repair,
                )?;
                backtracks = next_backtracks;
                #[cfg(test)]
                checkpoint(TestPoint::MnaNonlinearBeforeTrial {
                    trial_index: index,
                    delta_owner_id: delta.owner_id(),
                    damping_bits: lambda.to_bits(),
                });
                #[cfg(not(test))]
                let _ = index;
                let (candidate, scale, add) = self
                    .apply_direction(
                        current.view(structure, mode),
                        DirectionLease::Borrowed(&delta),
                        lambda,
                        &prefix,
                        cancel,
                    )
                    .map_err(|e| p.fail(NSt::Candidate, NCause::Correction(e)))?;
                nonlinear_application_completed(scale, add, &mut p)?;
                let parts = self
                    .evaluate_parts_lane(structure, &candidate, mode, initial.drive(), cancel)
                    .map_err(|e| p.fail(NSt::Reevaluate, NCause::Evaluation(e)))?;
                let new = parts.view(structure, &candidate, mode);
                let re = new.receipt();
                let final_desc = re.descriptor;
                let reevaluation = p.add(NSt::Reevaluate, p.work.reevaluation, re.work.prepaid)?;
                let reevaluation_coefficient = p.add(
                    NSt::Reevaluate,
                    p.work.reevaluation_coefficient,
                    re.coefficient_work.map_or(0, |w| w.prepaid),
                )?;
                p.work = NativeMnaNonlinearWorkV1 {
                    reevaluation,
                    reevaluation_coefficient,
                    ..p.work
                };
                if repair.enabled() {
                    gate.candidate(final_desc);
                }
                let (decision, nonzero, flags) = nonlinear_decision::<D, G>(
                    self,
                    current.view(structure, mode),
                    new,
                    policy,
                    cancel,
                    &mut p,
                    repair,
                )?;
                if repair.enabled() {
                    gate.decision(&p, decision, flags)
                        .map_err(ControllerStop::Gate)?;
                }
                match decision.outcome {
                    NDecision::WithinRepresentedTolerance => {
                        drop(delta);
                        drop(current);
                        current = Current::Owned(OwnedCurrent {
                            parts,
                            x: candidate,
                        });
                        let receipt = p.final_receipt(
                            desc,
                            final_desc,
                            policy,
                            initial_check,
                            Some(decision),
                        );
                        if !G::ACTIVE {
                            return Ok(Converged { current, receipt });
                        }
                        match gate.terminal(
                            self,
                            current.view(structure, mode),
                            &receipt,
                            nonzero,
                            policy,
                            cancel,
                        ) {
                            GateAction::Accept => return Ok(Converged { current, receipt }),
                            GateAction::Repair => {
                                repair.enable();
                                break;
                            }
                            GateAction::Stop(stop) => return Err(ControllerStop::Gate(stop)),
                        }
                    }
                    NDecision::AcceptedForContinuation => {
                        drop(delta);
                        current = Current::Owned(OwnedCurrent {
                            parts,
                            x: candidate,
                        });
                        break;
                    }
                    NDecision::MeritNotDecreased | NDecision::MeritUncertain => {
                        drop(parts);
                        drop(candidate);
                        previous = Some(lambda);
                    }
                }
            }
        }
    }
}
pub fn quote_native_mna_nonlinear_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(request, slots, NATIVE_MNA_NONLINEAR_METADATA_SHELL_BYTES_V1)
}
pub fn create_native_mna_nonlinear_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaNonlinearPermitV1), E> {
    let context = create_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_NONLINEAR_METADATA_SHELL_BYTES_V1,
    )?;
    let permit = NativeMnaNonlinearPermitV1 {
        context: Arc::clone(&context.inner),
    };
    Ok((context, permit))
}
/// Explicit same-context capability for one extra paid physical correction.
pub struct NativeMnaPhysicalRefinementPermitV1 {
    context: Arc<ContextInner>,
}
impl std::fmt::Debug for NativeMnaPhysicalRefinementPermitV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaPhysicalRefinementPermitV1")
            .finish_non_exhaustive()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaStorageLawViolationV1 {
    pub record: u64,
    pub branch_row: u64,
    pub signed_lower_bits: u64,
    pub signed_upper_bits: u64,
    pub defect_upper_bits: u64,
    pub local_scale_bits: u64,
    pub threshold_bits: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaPhysicalRefinementAuditPrefixV1 {
    pub stage: NativeMnaPhysicalAuditStageV1,
    pub index: Option<u64>,
    pub lengths: [u64; 2],
    pub requested_bytes: [u128; 2],
    pub actual_capacity_bytes: [Option<u64>; 2],
    pub work: WorkPrepayReceiptV1,
}
impl From<&NativeMnaPhysicalAuditErrorV1> for NativeMnaPhysicalRefinementAuditPrefixV1 {
    fn from(e: &NativeMnaPhysicalAuditErrorV1) -> Self {
        Self {
            stage: e.stage,
            index: e.index,
            lengths: e.lengths,
            requested_bytes: e.requested_bytes,
            actual_capacity_bytes: e.actual_capacity_bytes,
            work: e.work,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaPhysicalRefinementEvidenceV1 {
    pub first_descriptor: NativeMnaEvaluationDescriptorV1,
    pub witness: NativeMnaStorageLawViolationV1,
    pub first_audit: NativeMnaPhysicalRefinementAuditPrefixV1,
    pub first_counts: NativeMnaNonlinearCountsV1,
    pub eligibility_work: Option<WorkPrepayReceiptV1>,
    pub repair_direction_issued: bool,
    pub decision: Option<NativeMnaNonlinearDecisionReceiptV1>,
    pub decision_within: Option<bool>,
    pub decision_strict_descent: Option<bool>,
    pub final_candidate_descriptor: Option<NativeMnaEvaluationDescriptorV1>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaPhysicalRefinementReceiptV1<R> {
    pub acceptance: R,
    pub refinement: Option<NativeMnaPhysicalRefinementEvidenceV1>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaPhysicalRefinementRefusalV1 {
    WrongPermitContext,
    Lower,
    Eligibility,
    ZeroResidualCenter,
    IterationLimit,
    AbsoluteTolerance,
    MeritNotDecreased,
    MeritUncertain,
}
use NativeMnaPhysicalRefinementRefusalV1 as RepairRefusal;
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)] // genuine typed lower error, no untracked heap
pub enum NativeMnaPhysicalRefinementCauseV1 {
    Lower {
        error: NativeMnaDrivenAcceptanceErrorV1,
    },
    Eligibility {
        error: ResourceLedgerErrorV1,
        work: WorkPrepayReceiptV1,
    },
}
#[derive(Debug, PartialEq)]
pub struct NativeMnaPhysicalRefinementErrorV1 {
    pub refusal: NativeMnaPhysicalRefinementRefusalV1,
    pub cause: NativeMnaPhysicalRefinementCauseV1,
    pub first_failure: Option<NativeMnaPhysicalAuditErrorV1>,
    pub refinement: Option<NativeMnaPhysicalRefinementEvidenceV1>,
    pub decision_counts: Option<NativeMnaNonlinearCountsV1>,
    pub decision_work: Option<NativeMnaNonlinearWorkV1>,
    pub eligibility_completed: Option<NativeMnaInitialAcceptanceCompletedV1>,
    pub eligibility_sample: Option<NativeMnaDrivePwlReceiptV1>,
}
// Dedicated accepted-state authority, one private serialized lineage.
// Initial, single-history BE and adjacent two-history BDF2; no adaptive/event stepping.
pub struct NativeMnaTransientPermitV1 {
    nonlinear: NativeMnaNonlinearPermitV1,
    next_lineage: u64,
}
impl std::fmt::Debug for NativeMnaTransientPermitV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaTransientPermitV1")
            .finish_non_exhaustive()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaAcceptedStateDescriptorV1 {
    pub lineage_id: u64,
    pub source: NativeMnaSourceDescriptorV1,
    pub structure_owner_ids: [ResourceOwnerIdV1; 2],
    pub branch_kind_owner_id: Option<ResourceOwnerIdV1>,
    pub method: NativeMnaEvaluationMethodV1,
    pub step_index: u64,
    pub time_bits: u64,
    pub h_bits: Option<u64>,
    pub predecessor_lineage_id: Option<u64>,
    pub x_owner_id: ResourceOwnerIdV1,
    pub capacity_bytes: u64,
}
pub struct NativeMnaAcceptedStateV1<'j> {
    origin_job: &'j JobBudgetV1,
    x: PinnedF64V1<'j>,
    descriptor: NativeMnaAcceptedStateDescriptorV1,
}
impl<'j> NativeMnaAcceptedStateV1<'j> {
    pub fn descriptor(&self) -> NativeMnaAcceptedStateDescriptorV1 {
        self.descriptor
    }
    pub fn values(&self) -> &PinnedF64V1<'j> {
        debug_assert!(std::ptr::eq(self.origin_job, self.x.job));
        &self.x
    }
    pub fn as_slice(&self) -> &[f64] {
        self.values().as_slice()
    }
}
impl std::fmt::Debug for NativeMnaAcceptedStateV1<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaAcceptedStateV1")
            .field("descriptor", &self.descriptor)
            .finish_non_exhaustive()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaInitialAcceptanceDispositionV1 {
    RepinnedAdequate,
    MovedCorrected,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaInitialAcceptanceStageV1 {
    Entry,
    Bind,
    ValidateTime,
    Evaluate,
    Solve,
    Physical,
    Repin,
    Publish,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaInitialAcceptanceOperandV1 {
    Topology,
    Parameters,
    Structure,
    BranchKinds,
    Guess,
    InitialTime,
    Lineage,
    PreviousState,
    TargetTime,
    StepSize,
    StepIndex,
    OlderState,
    RightProgram,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaInitialAcceptanceCodeV1 {
    ForeignContext,
    WrongJob,
    WrongSource,
    Shape,
    NonFiniteTime,
    LineageExhausted,
    NonIncreasingTime,
    InvalidStepSize,
    StepIndexExhausted,
    InvalidHistoryPhase,
    WrongPredecessor,
    SameProgram,
    OpenAdmissionRequired,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)] // actual typed lower result, no untracked heap
pub enum NativeMnaInitialAcceptanceCauseV1 {
    WrongPermitContext,
    Input {
        operand: NativeMnaInitialAcceptanceOperandV1,
        code: NativeMnaInitialAcceptanceCodeV1,
        raw_bits: Option<u64>,
    },
    Ledger {
        error: E,
    },
    Evaluation(NativeMnaModeEvaluationErrorV1),
    Nonlinear(NativeMnaNonlinearErrorV1),
    Physical(NativeMnaPhysicalAuditErrorV1),
    Invariant,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NativeMnaInitialAcceptanceCompletedV1 {
    pub time_validation: Option<WorkPrepayReceiptV1>,
    pub initial_evaluation: Option<NativeMnaEvaluationReceiptV1>,
    pub nonlinear: Option<NativeMnaNonlinearReceiptV1>,
    pub physical: Option<NativeMnaPhysicalAuditReceiptV1>,
}
#[derive(Debug, PartialEq)]
pub struct NativeMnaInitialAcceptanceErrorV1 {
    pub stage: NativeMnaInitialAcceptanceStageV1,
    pub cause: NativeMnaInitialAcceptanceCauseV1,
    pub completed: NativeMnaInitialAcceptanceCompletedV1,
    pub active_work: Option<WorkPrepayReceiptV1>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaInitialAcceptanceReceiptV1 {
    pub state: NativeMnaAcceptedStateDescriptorV1,
    pub initial_evaluation: NativeMnaEvaluationReceiptV1,
    pub nonlinear: NativeMnaNonlinearReceiptV1,
    pub physical: NativeMnaPhysicalAuditReceiptV1,
    pub disposition: NativeMnaInitialAcceptanceDispositionV1,
    pub time_validation: WorkPrepayReceiptV1,
    pub publication: WorkPrepayReceiptV1,
}
/// Shared Initial/BE evidence; initial_evaluation is the actual pre-controller
/// guess evaluation for either mode.
pub type NativeMnaTransientAcceptanceReceiptV1 = NativeMnaInitialAcceptanceReceiptV1;
pub type NativeMnaTransientAcceptanceErrorV1 = NativeMnaInitialAcceptanceErrorV1;
/// Actual accepted two-history lineage evidence, disambiguated even when
/// both immutable histories share the same genuine numerical owner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaBdf2AcceptanceReceiptV1 {
    pub acceptance: NativeMnaTransientAcceptanceReceiptV1,
    pub previous_lineage_id: u64,
    pub older_lineage_id: u64,
}
// The only generic in the common transaction is its final inline
// result envelope; all numerical/provider work calls the same functions.
// Form the envelope before sequence mutation, never unwrap a projection
// or fabricate missing lineage after publication.
trait AcceptanceEnvelope: Sized {
    fn assemble(
        acceptance: NativeMnaTransientAcceptanceReceiptV1,
        previous: Option<u64>,
        older: Option<u64>,
    ) -> Option<Self>;
}
impl AcceptanceEnvelope for NativeMnaTransientAcceptanceReceiptV1 {
    fn assemble(
        acceptance: NativeMnaTransientAcceptanceReceiptV1,
        _previous: Option<u64>,
        older: Option<u64>,
    ) -> Option<Self> {
        older.is_none().then_some(acceptance)
    }
}
impl AcceptanceEnvelope for NativeMnaBdf2AcceptanceReceiptV1 {
    fn assemble(
        acceptance: NativeMnaTransientAcceptanceReceiptV1,
        previous: Option<u64>,
        older: Option<u64>,
    ) -> Option<Self> {
        Some(Self {
            acceptance,
            previous_lineage_id: previous?,
            older_lineage_id: older?,
        })
    }
}

trait RepairBindAuthority {
    const ACTIVE: bool;
    const OPEN: bool = false;
    fn local(&self, context: &Arc<ContextInner>) -> bool;
}
struct NoRepairAuthority;
const _: () = assert!(size_of::<NoRepairAuthority>() == 0);
impl RepairBindAuthority for NoRepairAuthority {
    const ACTIVE: bool = false;
    fn local(&self, _: &Arc<ContextInner>) -> bool {
        true
    }
}
impl RepairBindAuthority for &NativeMnaPhysicalRefinementPermitV1 {
    const ACTIVE: bool = true;
    fn local(&self, context: &Arc<ContextInner>) -> bool {
        Arc::ptr_eq(context, &self.context)
    }
}
#[derive(Clone, Copy)]
enum AcceptanceRequest<'a, 'j> {
    Initial {
        time: f64,
    },
    BackwardEuler {
        previous: &'a NativeMnaAcceptedStateV1<'j>,
        target_time: f64,
    },
    Bdf2 {
        previous: &'a NativeMnaAcceptedStateV1<'j>,
        older: &'a NativeMnaAcceptedStateV1<'j>,
        target_time: f64,
    },
    Event {
        previous: &'a NativeMnaAcceptedStateV1<'j>,
    },
}
impl<'a, 'j> AcceptanceRequest<'a, 'j> {
    fn histories(self) -> [Option<&'a NativeMnaAcceptedStateV1<'j>>; 2] {
        match self {
            Self::Initial { .. } => [None, None],
            Self::BackwardEuler { previous, .. } | Self::Event { previous } => {
                [Some(previous), None]
            }
            Self::Bdf2 {
                previous, older, ..
            } => [Some(previous), Some(older)],
        }
    }
}
struct AcceptanceTime<'a> {
    mode: NativeMnaEvaluationModeV1<'a>,
    time_bits: u64,
    step_index: u64,
    predecessor_lineage_id: Option<u64>,
    older_lineage_id: Option<u64>,
}
use NativeMnaInitialAcceptanceCauseV1 as AC;
use NativeMnaInitialAcceptanceCodeV1 as ACode;
use NativeMnaInitialAcceptanceDispositionV1 as AD;
use NativeMnaInitialAcceptanceOperandV1 as AO;
use NativeMnaInitialAcceptanceStageV1 as AS;
type IA<T> = Result<T, NativeMnaInitialAcceptanceErrorV1>;
#[allow(clippy::large_enum_variant)]
enum ReadyStop<S> {
    Lower(NativeMnaInitialAcceptanceErrorV1),
    Eligibility(S, NativeMnaInitialAcceptanceCompletedV1),
}
#[allow(clippy::large_enum_variant)]
enum DrivenStop<S> {
    Lower(NativeMnaDrivenAcceptanceErrorV1),
    Eligibility(
        S,
        NativeMnaInitialAcceptanceCompletedV1,
        NativeMnaDrivePwlReceiptV1,
    ),
}
impl<S> From<NativeMnaDrivenAcceptanceErrorV1> for DrivenStop<S> {
    fn from(error: NativeMnaDrivenAcceptanceErrorV1) -> Self {
        Self::Lower(error)
    }
}

impl<S> From<NativeMnaInitialAcceptanceErrorV1> for ReadyStop<S> {
    fn from(error: NativeMnaInitialAcceptanceErrorV1) -> Self {
        Self::Lower(error)
    }
}

impl NativeMnaInitialAcceptanceCompletedV1 {
    fn fail(
        &self,
        stage: AS,
        cause: AC,
        active_work: Option<WorkPrepayReceiptV1>,
    ) -> NativeMnaInitialAcceptanceErrorV1 {
        NativeMnaInitialAcceptanceErrorV1 {
            stage,
            cause,
            completed: *self,
            active_work,
        }
    }
}
fn initial_input(operand: AO, code: ACode, raw_bits: Option<u64>) -> AC {
    AC::Input {
        operand,
        code,
        raw_bits,
    }
}
// The early shared acceptance phases cannot produce evaluation/nonlinear/physical
// errors. Carry only the real small cause until the existing public envelope is
// constructed; avoid repeatedly reserving a full nested error on debug stacks.
enum SmallAcceptanceCause {
    WrongPermitContext,
    Input {
        operand: AO,
        code: ACode,
        raw_bits: Option<u64>,
    },
    Ledger {
        error: E,
    },
    Invariant,
}
impl SmallAcceptanceCause {
    fn input(operand: AO, code: ACode, raw_bits: Option<u64>) -> Self {
        Self::Input {
            operand,
            code,
            raw_bits,
        }
    }
    fn into_cause(self) -> AC {
        match self {
            Self::WrongPermitContext => AC::WrongPermitContext,
            Self::Input {
                operand,
                code,
                raw_bits,
            } => initial_input(operand, code, raw_bits),
            Self::Ledger { error } => AC::Ledger { error },
            Self::Invariant => AC::Invariant,
        }
    }
}
struct SmallAcceptanceFault {
    stage: AS,
    cause: SmallAcceptanceCause,
    active: Option<WorkPrepayReceiptV1>,
}
impl SmallAcceptanceFault {
    fn new(stage: AS, cause: SmallAcceptanceCause, active: Option<WorkPrepayReceiptV1>) -> Self {
        Self {
            stage,
            cause,
            active,
        }
    }
    #[cold]
    #[inline(never)]
    fn project(
        self,
        completed: &NativeMnaInitialAcceptanceCompletedV1,
    ) -> NativeMnaInitialAcceptanceErrorV1 {
        completed.fail(self.stage, self.cause.into_cause(), self.active)
    }
}
fn small_initial_bind_error(op: Op, error: SourceBindingError) -> SmallAcceptanceCause {
    let operand = match op {
        Op::Topology => AO::Topology,
        Op::Parameters => AO::Parameters,
        Op::Structure => AO::Structure,
        Op::BranchKinds => AO::BranchKinds,
        Op::Iterate => AO::Guess,
        _ => return SmallAcceptanceCause::Invariant,
    };
    match error {
        SourceBindingError::ForeignContext => {
            SmallAcceptanceCause::input(operand, ACode::ForeignContext, None)
        }
        SourceBindingError::WrongJob => SmallAcceptanceCause::input(operand, ACode::WrongJob, None),
        SourceBindingError::Ledger(error) => SmallAcceptanceCause::Ledger { error },
    }
}
fn initial_bind_error(op: Op, error: SourceBindingError) -> AC {
    small_initial_bind_error(op, error).into_cause()
}
// One actual bounded pool per wrapper stage; no speculative Publish debit.
fn acceptance_paid_small<'j, 'c>(
    job: &'j JobBudgetV1,
    cancel: &'c AtomicBool,
    stage: AS,
) -> Result<WorkPrepayV1<'j, 'c>, SmallAcceptanceFault> {
    let mut work = WorkPrepayV1::with_ceiling(job, cancel, 64);
    #[cfg(test)]
    checkpoint(TestPoint::MnaInitialAcceptanceBeforeAction { stage, cost: 64 });
    work.charge(64).map_err(|error| {
        SmallAcceptanceFault::new(
            stage,
            SmallAcceptanceCause::Ledger { error },
            Some(work.receipt()),
        )
    })?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaInitialAcceptanceAfterAction {
        stage,
        cost: 64,
        work: work.receipt(),
    });
    check_cancel(cancel).map_err(|error| {
        SmallAcceptanceFault::new(
            stage,
            SmallAcceptanceCause::Ledger { error },
            Some(work.receipt()),
        )
    })?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaInitialAcceptanceBeforeData { stage, cost: 64 });
    Ok(work)
}
fn acceptance_seal_small(
    work: WorkPrepayV1<'_, '_>,
    stage: AS,
) -> Result<WorkPrepayReceiptV1, SmallAcceptanceFault> {
    let before = work.receipt();
    #[cfg(test)]
    checkpoint(TestPoint::MnaInitialAcceptanceBeforeSeal { stage });
    let receipt = work.seal().map_err(|error| {
        SmallAcceptanceFault::new(stage, SmallAcceptanceCause::Ledger { error }, Some(before))
    })?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaInitialAcceptanceAfterSeal {
        stage,
        work: receipt,
    });
    Ok(receipt)
}
fn acceptance_paid<'j, 'c>(
    job: &'j JobBudgetV1,
    cancel: &'c AtomicBool,
    stage: AS,
    completed: &NativeMnaInitialAcceptanceCompletedV1,
) -> IA<WorkPrepayV1<'j, 'c>> {
    acceptance_paid_small(job, cancel, stage).map_err(|fault| fault.project(completed))
}
fn acceptance_seal(
    work: WorkPrepayV1<'_, '_>,
    stage: AS,
    completed: &NativeMnaInitialAcceptanceCompletedV1,
) -> IA<WorkPrepayReceiptV1> {
    acceptance_seal_small(work, stage).map_err(|fault| fault.project(completed))
}
#[cfg(test)]
pub(crate) struct MnaInitialAcceptanceTerminalObservationV1<'a> {
    pub disposition: NativeMnaInitialAcceptanceDispositionV1,
    pub previous_lineage_id: Option<u64>,
    pub history: Option<&'a [f64]>,
    pub older_lineage_id: Option<u64>,
    pub older_history: Option<&'a [f64]>,
    pub nonlinear: &'a NativeMnaNonlinearReceiptV1,
    pub descriptor: &'a NativeMnaEvaluationDescriptorV1,
    pub records: &'a [u64],
    pub parameters: &'a [f64],
    pub structural_ptr: &'a [u64],
    pub structural_rows: &'a [u64],
    pub branch_kinds: Option<&'a [u64]>,
    pub x: &'a [f64],
    pub f: &'a [f64],
    pub ferr: &'a [f64],
    pub j: &'a [f64],
    pub numeric_ptr: &'a [u64],
    pub numeric_rows: &'a [u64],
}
#[cfg(test)]
type InitialAcceptanceTerminalProbe =
    Box<dyn for<'a> FnMut(MnaInitialAcceptanceTerminalObservationV1<'a>)>;
#[cfg(test)]
std::thread_local! {
    pub(crate) static TEST_MNA_INITIAL_ACCEPTANCE_TERMINAL_PROBE: std::cell::RefCell<Option<InitialAcceptanceTerminalProbe>> = std::cell::RefCell::new(None);
}
#[cfg(test)]
fn observe_acceptance_terminal<D: DriveLane>(
    view: NativeMnaEvaluationView<'_, '_, D>,
    receipt: &NativeMnaNonlinearReceiptV1,
    lineages: [Option<u64>; 2],
    disposition: NativeMnaInitialAcceptanceDispositionV1,
) {
    let structure = view.structure();
    let [predecessor_lineage_id, older_lineage_id] = lineages;
    view.drive().observe(
        NativeMnaDrivenEndpointPhaseV1::ConvergedTerminal,
        structure.source_records().as_slice(),
        structure.source_parameters().as_slice(),
        view.iterate().as_slice(),
        Some((
            view.descriptor_ref(),
            view.residual().as_slice(),
            view.residual_sum_error().as_slice(),
            view.jacobian_values().as_slice(),
            view.col_ptr().as_slice(),
            view.row_idx().as_slice(),
        )),
    );
    TEST_MNA_INITIAL_ACCEPTANCE_TERMINAL_PROBE.with(|probe| {
        if let Some(callback) = probe.borrow_mut().as_mut() {
            callback(MnaInitialAcceptanceTerminalObservationV1 {
                disposition,
                previous_lineage_id: predecessor_lineage_id,
                history: view.mode().history()[0].map(PinnedF64V1::as_slice),
                older_lineage_id,
                older_history: view.mode().history()[1].map(PinnedF64V1::as_slice),
                nonlinear: receipt,
                descriptor: view.descriptor_ref(),
                records: structure.source_records().as_slice(),
                parameters: structure.source_parameters().as_slice(),
                structural_ptr: structure.col_ptr().as_slice(),
                structural_rows: structure.row_idx().as_slice(),
                branch_kinds: structure.branch_kinds().map(PinnedU64V1::as_slice),
                x: view.iterate().as_slice(),
                f: view.residual().as_slice(),
                ferr: view.residual_sum_error().as_slice(),
                j: view.jacobian_values().as_slice(),
                numeric_ptr: view.col_ptr().as_slice(),
                numeric_rows: view.row_idx().as_slice(),
            });
        }
    });
}

impl JobBudgetV1 {
    #[allow(clippy::too_many_arguments)] // explicit actual permit, caller time and policies
    pub fn accept_native_mna_initial_v1<'j>(
        &'j self,
        permit: &mut NativeMnaTransientPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        initial_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> IA<(
        NativeMnaAcceptedStateV1<'j>,
        NativeMnaInitialAcceptanceReceiptV1,
    )> {
        self.accept_mna_state(
            permit,
            structure,
            guess,
            AcceptanceRequest::Initial { time: initial_time },
            gmres,
            policy,
            cancel,
        )
    }
    /// Advance one immutable genuinely accepted state by Backward Euler to an
    /// explicit target time. A parent may branch, and can drop after return.
    #[allow(clippy::too_many_arguments)] // explicit parent, target, actual permit and policies
    pub fn accept_native_mna_be_v1<'j>(
        &'j self,
        permit: &mut NativeMnaTransientPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        previous: &NativeMnaAcceptedStateV1<'j>,
        target_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<
        (
            NativeMnaAcceptedStateV1<'j>,
            NativeMnaTransientAcceptanceReceiptV1,
        ),
        NativeMnaTransientAcceptanceErrorV1,
    > {
        self.accept_mna_state(
            permit,
            structure,
            guess,
            AcceptanceRequest::BackwardEuler {
                previous,
                target_time,
            },
            gmres,
            policy,
            cancel,
        )
    }
    /// Advance a genuine accepted adjacent pair by BDF2 to the supplied
    /// target. Neither predecessor is consumed or retained by the child.
    #[allow(clippy::too_many_arguments)] // explicit two genuine predecessor tokens and policies
    pub fn accept_native_mna_bdf2_v1<'j>(
        &'j self,
        permit: &mut NativeMnaTransientPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        previous: &NativeMnaAcceptedStateV1<'j>,
        older: &NativeMnaAcceptedStateV1<'j>,
        target_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<
        (
            NativeMnaAcceptedStateV1<'j>,
            NativeMnaBdf2AcceptanceReceiptV1,
        ),
        NativeMnaTransientAcceptanceErrorV1,
    > {
        self.accept_mna_state(
            permit,
            structure,
            guess,
            AcceptanceRequest::Bdf2 {
                previous,
                older,
                target_time,
            },
            gmres,
            policy,
            cancel,
        )
    }

    fn authenticate_accepted_history(
        &self,
        state: &mut LedgerState,
        sr: &NativeMnaStructureReceiptV1,
        token: &NativeMnaAcceptedStateV1<'_>,
        operand: AO,
        next_lineage: u64,
        completed: &NativeMnaInitialAcceptanceCompletedV1,
    ) -> IA<()> {
        self.authenticate_accepted_history_small(state, sr, token, operand, next_lineage)
            .map_err(|cause| SmallAcceptanceFault::new(AS::Bind, cause, None).project(completed))
    }
    fn authenticate_accepted_history_small(
        &self,
        state: &mut LedgerState,
        sr: &NativeMnaStructureReceiptV1,
        token: &NativeMnaAcceptedStateV1<'_>,
        operand: AO,
        next_lineage: u64,
    ) -> Result<(), SmallAcceptanceCause> {
        let bad = |code| SmallAcceptanceCause::input(operand, code, None);
        if !Arc::ptr_eq(&self.ctx, &token.origin_job.ctx) {
            return Err(bad(ACode::ForeignContext));
        }
        if self.key != token.origin_job.key || !std::ptr::eq(self, token.origin_job) {
            return Err(bad(ACode::WrongJob));
        }
        let x = &token.x;
        if !std::ptr::eq(x.job, token.origin_job) {
            return Err(SmallAcceptanceCause::Invariant);
        }
        let values = self
            .bind_source(state, x.job, x.key, &x.owner.inner)
            .map_err(|e| match e {
                SourceBindingError::ForeignContext => bad(ACode::ForeignContext),
                SourceBindingError::WrongJob => bad(ACode::WrongJob),
                SourceBindingError::Ledger(error) => SmallAcceptanceCause::Ledger { error },
            })?;
        let d = &token.descriptor;
        if d.source != sr.source
            || d.structure_owner_ids != sr.owner_ids
            || d.branch_kind_owner_id != sr.branch_kind_owner_id
        {
            return Err(bad(ACode::WrongSource));
        }
        // A genuine immutable private descriptor plus the actual live pin,
        // without copying the state or inspecting any numerical entry.
        let phase_ok = match d.method {
            NativeMnaEvaluationMethodV1::Initial => {
                d.step_index == 0 && d.h_bits.is_none() && d.predecessor_lineage_id.is_none()
            }
            NativeMnaEvaluationMethodV1::Event => {
                d.step_index >= 1
                    && d.h_bits.is_none()
                    && d.predecessor_lineage_id
                        .is_some_and(|lineage| lineage > 0 && lineage < d.lineage_id)
            }
            NativeMnaEvaluationMethodV1::BackwardEuler | NativeMnaEvaluationMethodV1::Bdf2 => {
                let min_step = if d.method == NativeMnaEvaluationMethodV1::Bdf2 {
                    2
                } else {
                    1
                };
                d.step_index >= min_step
                    && d.h_bits.is_some_and(|bits| {
                        let h = f64::from_bits(bits);
                        h.is_finite() && h > 0.
                    })
                    && d.predecessor_lineage_id
                        .is_some_and(|lineage| lineage > 0 && lineage < d.lineage_id)
            }
            _ => false,
        };
        if !phase_ok
            || d.lineage_id == 0
            || d.lineage_id >= next_lineage
            || !f64::from_bits(d.time_bits).is_finite()
            || d.x_owner_id != x.owner_id()
            || d.capacity_bytes != x.capacity_bytes()
            || values.len() as u128 != u128::from(d.source.unknowns)
        {
            return Err(SmallAcceptanceCause::Invariant);
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)] // one shared transaction; only final inline envelope differs
    fn accept_mna_state<'j, R: AcceptanceEnvelope>(
        &'j self,
        permit: &mut NativeMnaTransientPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        request: AcceptanceRequest<'_, 'j>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> IA<(NativeMnaAcceptedStateV1<'j>, R)> {
        let (time, completed) = self
            .bind_mna_acceptance::<NativeMnaInitialAcceptanceErrorV1, _, _, _>(
                permit,
                structure,
                guess,
                request,
                NoRepairAuthority,
                cancel,
                |_| Ok(()),
                |_| false,
            )?;
        let (x, disposition, completed) = self.solve_acceptance_ready(
            permit,
            structure,
            guess,
            &time,
            completed,
            UndrivenSeal,
            gmres,
            policy,
            cancel,
        )?;
        self.publish_mna_acceptance(
            permit,
            structure,
            time,
            x,
            disposition,
            completed,
            cancel,
            R::assemble,
            |state, r| (state, r),
        )
    }
    // Avoid an additional generic Try/FromResidual temporary containing the rich error.
    #[allow(clippy::too_many_arguments, clippy::question_mark)]
    fn bind_mna_acceptance<
        'a,
        'j,
        Err: From<NativeMnaInitialAcceptanceErrorV1>,
        B: FnOnce(&mut LedgerState) -> Result<(), Err>,
        H: FnOnce(&NativeMnaStructureReceiptV1) -> bool,
        A: RepairBindAuthority,
    >(
        &'j self,
        permit: &NativeMnaTransientPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        request: AcceptanceRequest<'a, 'j>,
        authority: A,
        cancel: &AtomicBool,
        bind_program: B,
        after_bind: H,
    ) -> Result<(AcceptanceTime<'a>, NativeMnaInitialAcceptanceCompletedV1), Err> {
        if let Err(error) = self.bind_mna_acceptance_identity(
            permit,
            structure,
            guess,
            request,
            authority,
            cancel,
            bind_program,
            after_bind,
        ) {
            return Err(error);
        }
        self.validate_mna_acceptance_time(permit, request, cancel)
            .map_err(|fault| {
                Err::from(fault.project(&NativeMnaInitialAcceptanceCompletedV1::default()))
            })
    }
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn bind_mna_acceptance_identity<
        'a,
        'j,
        Err: From<NativeMnaInitialAcceptanceErrorV1>,
        B: FnOnce(&mut LedgerState) -> Result<(), Err>,
        H: FnOnce(&NativeMnaStructureReceiptV1) -> bool,
        A: RepairBindAuthority,
    >(
        &'j self,
        permit: &NativeMnaTransientPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        request: AcceptanceRequest<'a, 'j>,
        authority: A,
        cancel: &AtomicBool,
        bind_program: B,
        after_bind: H,
    ) -> Result<(), Err> {
        let completed = NativeMnaInitialAcceptanceCompletedV1::default();
        let entry = |error| completed.fail(AS::Entry, AC::Ledger { error }, None);
        let mut guard = self.ctx.admission(cancel).map_err(entry)?;
        guard.job(self.key).map_err(entry)?;
        if !Arc::ptr_eq(&self.ctx, &permit.nonlinear.context) || !authority.local(&self.ctx) {
            return Err(completed
                .fail(AS::Entry, AC::WrongPermitContext, None)
                .into());
        }
        self.authenticate_mna_input_pins(structure, guess, &mut guard)
            .map_err(|(op, e)| completed.fail(AS::Bind, initial_bind_error(op, e), None))?;
        let sr = structure.receipt_ref();
        if sr.source.source_owner_ids
            != [
                structure.source_records().owner_id(),
                structure.source_parameters().owner_id(),
            ]
            || sr.owner_ids
                != [
                    structure.col_ptr().owner_id(),
                    structure.row_idx().owner_id(),
                ]
            || sr.branch_kind_owner_id != structure.branch_kinds().map(PinnedU64V1::owner_id)
        {
            return Err(completed
                .fail(
                    AS::Bind,
                    initial_input(AO::Structure, ACode::WrongSource, None),
                    None,
                )
                .into());
        }
        if sr.source.has_open_conductance && !A::OPEN {
            return Err(completed
                .fail(
                    AS::Bind,
                    initial_input(AO::Structure, ACode::OpenAdmissionRequired, None),
                    None,
                )
                .into());
        }
        // Current source/guess authentication above precedes each genuine
        // predecessor auth, and previous precedes older. Pair checks only
        // after both individual pins and source generations are authentic.
        for (token, operand) in request
            .histories()
            .into_iter()
            .zip([AO::PreviousState, AO::OlderState])
        {
            if let Some(token) = token {
                self.authenticate_accepted_history(
                    &mut guard,
                    sr,
                    token,
                    operand,
                    permit.next_lineage,
                    &completed,
                )?;
            }
        }
        if let AcceptanceRequest::Bdf2 {
            previous, older, ..
        } = request
        {
            let p = &previous.descriptor;
            let o = &older.descriptor;
            if matches!(
                p.method,
                NativeMnaEvaluationMethodV1::Initial | NativeMnaEvaluationMethodV1::Event
            ) {
                return Err(completed
                    .fail(
                        AS::Bind,
                        initial_input(AO::PreviousState, ACode::InvalidHistoryPhase, None),
                        None,
                    )
                    .into());
            }
            if p.predecessor_lineage_id != Some(o.lineage_id)
                || o.step_index.checked_add(1) != Some(p.step_index)
                || f64::from_bits(o.time_bits) >= f64::from_bits(p.time_bits)
            {
                return Err(completed
                    .fail(
                        AS::Bind,
                        initial_input(AO::OlderState, ACode::WrongPredecessor, None),
                        None,
                    )
                    .into());
            }
        }
        bind_program(&mut guard)?;
        drop(guard);
        #[cfg(test)]
        if !after_bind(sr) {
            match request {
                AcceptanceRequest::Initial { .. } => {
                    checkpoint(TestPoint::MnaInitialAcceptanceAfterBind {
                        guess_owner_id: guess.owner_id(),
                        structure_owner_ids: sr.owner_ids,
                        branch_kind_owner_id: sr.branch_kind_owner_id,
                    })
                }
                AcceptanceRequest::BackwardEuler { previous, .. } => {
                    checkpoint(TestPoint::MnaBeAcceptanceAfterBind {
                        guess_owner_id: guess.owner_id(),
                        structure_owner_ids: sr.owner_ids,
                        branch_kind_owner_id: sr.branch_kind_owner_id,
                        previous_lineage_id: previous.descriptor.lineage_id,
                        previous_owner_id: previous.x.owner_id(),
                    })
                }
                AcceptanceRequest::Event { previous } => {
                    checkpoint(TestPoint::MnaEventAcceptanceAfterBind {
                        guess_owner_id: guess.owner_id(),
                        structure_owner_ids: sr.owner_ids,
                        branch_kind_owner_id: sr.branch_kind_owner_id,
                        previous_lineage_id: previous.descriptor.lineage_id,
                        previous_owner_id: previous.x.owner_id(),
                    })
                }
                AcceptanceRequest::Bdf2 {
                    previous, older, ..
                } => checkpoint(TestPoint::MnaBdf2AcceptanceAfterBind {
                    guess_owner_id: guess.owner_id(),
                    structure_owner_ids: sr.owner_ids,
                    branch_kind_owner_id: sr.branch_kind_owner_id,
                    previous_lineage_id: previous.descriptor.lineage_id,
                    previous_owner_id: previous.x.owner_id(),
                    older_lineage_id: older.descriptor.lineage_id,
                    older_owner_id: older.x.owner_id(),
                }),
            }
        }
        #[cfg(not(test))]
        let _ = after_bind;
        Ok(())
    }
    #[inline(never)]
    fn validate_mna_acceptance_time<'a, 'j>(
        &'j self,
        permit: &NativeMnaTransientPermitV1,
        request: AcceptanceRequest<'a, 'j>,
        cancel: &AtomicBool,
    ) -> Result<(AcceptanceTime<'a>, NativeMnaInitialAcceptanceCompletedV1), SmallAcceptanceFault>
    {
        let mut completed = NativeMnaInitialAcceptanceCompletedV1::default();
        let time_work = acceptance_paid_small(self, cancel, AS::ValidateTime)?;
        let time = match request {
            AcceptanceRequest::Initial { time } => {
                if !time.is_finite() {
                    return Err(SmallAcceptanceFault::new(
                        AS::ValidateTime,
                        SmallAcceptanceCause::input(
                            AO::InitialTime,
                            ACode::NonFiniteTime,
                            Some(time.to_bits()),
                        ),
                        Some(time_work.receipt()),
                    ));
                }
                AcceptanceTime {
                    mode: NativeMnaEvaluationModeV1::Initial,
                    time_bits: time.to_bits(),
                    step_index: 0,
                    predecessor_lineage_id: None,
                    older_lineage_id: None,
                }
            }
            AcceptanceRequest::Event { previous } => {
                check_cancel(cancel).map_err(|error| {
                    SmallAcceptanceFault::new(
                        AS::ValidateTime,
                        SmallAcceptanceCause::Ledger { error },
                        Some(time_work.receipt()),
                    )
                })?;
                let time_bits = previous.descriptor.time_bits;
                if !f64::from_bits(time_bits).is_finite() {
                    return Err(SmallAcceptanceFault::new(
                        AS::ValidateTime,
                        SmallAcceptanceCause::Invariant,
                        Some(time_work.receipt()),
                    ));
                }
                let step_index =
                    previous
                        .descriptor
                        .step_index
                        .checked_add(1)
                        .ok_or_else(|| {
                            SmallAcceptanceFault::new(
                                AS::ValidateTime,
                                SmallAcceptanceCause::input(
                                    AO::StepIndex,
                                    ACode::StepIndexExhausted,
                                    Some(previous.descriptor.step_index),
                                ),
                                Some(time_work.receipt()),
                            )
                        })?;
                AcceptanceTime {
                    mode: NativeMnaEvaluationModeV1::Event {
                        previous: &previous.x,
                    },
                    time_bits,
                    step_index,
                    predecessor_lineage_id: Some(previous.descriptor.lineage_id),
                    older_lineage_id: None,
                }
            }
            AcceptanceRequest::BackwardEuler {
                previous,
                target_time,
            }
            | AcceptanceRequest::Bdf2 {
                previous,
                target_time,
                ..
            } => {
                let fail = |operand, code, bits| {
                    SmallAcceptanceFault::new(
                        AS::ValidateTime,
                        SmallAcceptanceCause::input(operand, code, Some(bits)),
                        Some(time_work.receipt()),
                    )
                };
                if !target_time.is_finite() {
                    return Err(fail(
                        AO::TargetTime,
                        ACode::NonFiniteTime,
                        target_time.to_bits(),
                    ));
                }
                let prior_time = f64::from_bits(previous.descriptor.time_bits);
                if !prior_time.is_finite() {
                    return Err(SmallAcceptanceFault::new(
                        AS::ValidateTime,
                        SmallAcceptanceCause::Invariant,
                        Some(time_work.receipt()),
                    ));
                }
                if target_time <= prior_time {
                    return Err(fail(
                        AO::TargetTime,
                        ACode::NonIncreasingTime,
                        target_time.to_bits(),
                    ));
                }
                // Exactly one represented subtraction. No recomputation from
                // decimal or inverse step, no lower reciprocal preflight.
                let h = target_time - prior_time;
                if !h.is_finite() || h <= 0. {
                    return Err(fail(AO::StepSize, ACode::InvalidStepSize, h.to_bits()));
                }
                let step_index =
                    previous
                        .descriptor
                        .step_index
                        .checked_add(1)
                        .ok_or_else(|| {
                            fail(
                                AO::StepIndex,
                                ACode::StepIndexExhausted,
                                previous.descriptor.step_index,
                            )
                        })?;
                let (mode, older_lineage_id) = match request {
                    AcceptanceRequest::Bdf2 { older, .. } => {
                        // Only authenticated sealed prior h, never a second
                        // subtraction or any caller step override.
                        let previous_h =
                            f64::from_bits(previous.descriptor.h_bits.ok_or_else(|| {
                                SmallAcceptanceFault::new(
                                    AS::ValidateTime,
                                    SmallAcceptanceCause::Invariant,
                                    Some(time_work.receipt()),
                                )
                            })?);
                        (
                            NativeMnaEvaluationModeV1::Bdf2 {
                                h,
                                previous_h,
                                previous: &previous.x,
                                older: &older.x,
                            },
                            Some(older.descriptor.lineage_id),
                        )
                    }
                    _ => (
                        NativeMnaEvaluationModeV1::BackwardEuler {
                            h,
                            previous: &previous.x,
                        },
                        None,
                    ),
                };
                AcceptanceTime {
                    mode,
                    time_bits: target_time.to_bits(),
                    step_index,
                    predecessor_lineage_id: Some(previous.descriptor.lineage_id),
                    older_lineage_id,
                }
            }
        };
        if permit.next_lineage.checked_add(1).is_none() {
            return Err(SmallAcceptanceFault::new(
                AS::ValidateTime,
                SmallAcceptanceCause::input(
                    AO::Lineage,
                    ACode::LineageExhausted,
                    Some(permit.next_lineage),
                ),
                Some(time_work.receipt()),
            ));
        }
        let sealed = acceptance_seal_small(time_work, AS::ValidateTime)?;
        if time.mode.method() == NativeMnaEvaluationMethodV1::Event {
            check_cancel(cancel).map_err(|error| {
                SmallAcceptanceFault::new(
                    AS::ValidateTime,
                    SmallAcceptanceCause::Ledger { error },
                    Some(sealed),
                )
            })?;
        }
        completed.time_validation = Some(sealed);

        Ok((time, completed))
    }
    #[allow(clippy::too_many_arguments)]
    fn solve_acceptance_ready<'j, D: DriveLane>(
        &'j self,
        permit: &mut NativeMnaTransientPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        time: &AcceptanceTime<'_>,
        completed: NativeMnaInitialAcceptanceCompletedV1,
        drive: D,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> IA<(
        PinnedF64V1<'j>,
        NativeMnaInitialAcceptanceDispositionV1,
        NativeMnaInitialAcceptanceCompletedV1,
    )> {
        self.solve_acceptance_ready_gated(
            permit,
            structure,
            guess,
            time,
            completed,
            drive,
            gmres,
            policy,
            cancel,
            &mut NoTerminalGate,
        )
        .map_err(|e| match e {
            ReadyStop::Lower(error) => error,
            ReadyStop::Eligibility(never, _) => match never {},
        })
    }
    #[allow(clippy::too_many_arguments)]
    fn solve_acceptance_ready_gated<'j, D: DriveLane, G: TerminalGate<D>>(
        &'j self,
        permit: &mut NativeMnaTransientPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        time: &AcceptanceTime<'_>,
        completed: NativeMnaInitialAcceptanceCompletedV1,
        drive: D,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        gate: &mut G,
    ) -> Result<
        (
            PinnedF64V1<'j>,
            NativeMnaInitialAcceptanceDispositionV1,
            NativeMnaInitialAcceptanceCompletedV1,
        ),
        ReadyStop<G::Stop>,
    > {
        self.solve_acceptance_ready_backend::<D, G, LegacyDirectionBackend>(
            permit, structure, guess, time, completed, drive, gmres, policy, cancel, gate,
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn solve_acceptance_ready_backend<
        'j,
        D: DriveLane,
        G: TerminalGate<D>,
        B: DirectionBackend<D, G>,
    >(
        &'j self,
        permit: &mut NativeMnaTransientPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        time: &AcceptanceTime<'_>,
        mut completed: NativeMnaInitialAcceptanceCompletedV1,
        drive: D,
        linear: B::Policy,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        gate: &mut G,
    ) -> Result<
        (
            PinnedF64V1<'j>,
            NativeMnaInitialAcceptanceDispositionV1,
            NativeMnaInitialAcceptanceCompletedV1,
        ),
        ReadyStop<G::Stop>,
    > {
        let mode = time.mode;
        #[cfg(test)]
        let predecessor_lineage_id = time.predecessor_lineage_id;
        #[cfg(test)]
        let older_lineage_id = time.older_lineage_id;
        let initial = self
            .evaluate_parts_lane(structure, guess, mode, drive, cancel)
            .map_err(|e| completed.fail(AS::Evaluate, AC::Evaluation(e), None))?;
        let initial_view = initial.view(structure, guess, mode);
        completed.initial_evaluation = Some(initial_view.receipt());
        if G::ACTIVE {
            gate.configure(time);
        }
        let terminal = match self.solve_mna_terminal_backend::<D, G, B>(
            &mut permit.nonlinear,
            initial_view,
            linear,
            policy,
            cancel,
            gate,
        ) {
            Ok(terminal) => terminal,
            Err(ControllerStop::Nonlinear(error)) => {
                if G::ACTIVE {
                    completed.nonlinear = gate.failed_terminal();
                }
                return Err(completed.fail(AS::Solve, AC::Nonlinear(error), None).into());
            }
            Err(ControllerStop::Gate(stop)) => {
                completed.nonlinear = gate.failed_terminal();
                return Err(match gate.take_failure() {
                    Some(error) => completed
                        .fail(AS::Physical, AC::Physical(error), None)
                        .into(),
                    None => ReadyStop::Eligibility(stop, completed),
                });
            }
        };
        completed.nonlinear = Some(terminal.receipt);
        let disposition = match &terminal.current {
            Current::Initial(_) => AD::RepinnedAdequate,
            Current::Owned(_) => AD::MovedCorrected,
        };
        let view = terminal.current.view(structure, mode);
        if D::COST != 0 && view.drive() != drive {
            return Err(completed.fail(AS::Solve, AC::Invariant, None).into());
        }
        #[cfg(test)]
        if !G::ACTIVE {
            observe_acceptance_terminal(
                view,
                &terminal.receipt,
                [predecessor_lineage_id, older_lineage_id],
                disposition,
            );
        }
        completed.physical = Some(if G::ACTIVE {
            gate.take_physical()
                .ok_or_else(|| completed.fail(AS::Physical, AC::Invariant, None))?
        } else {
            self.audit_mna_physical_view(view, cancel)
                .map_err(|e| completed.fail(AS::Physical, AC::Physical(e), None))?
        });
        let Converged {
            current,
            receipt: _,
        } = terminal;
        let x = match current {
            Current::Initial(_) => {
                drop(initial);
                #[cfg(test)]
                checkpoint(TestPoint::MnaInitialAcceptanceBeforeRepin {
                    owner_id: guess.owner_id(),
                });
                let pin = self
                    .pin_f64(&guess.share(), cancel)
                    .map_err(|error| completed.fail(AS::Repin, AC::Ledger { error }, None))?;
                #[cfg(test)]
                checkpoint(TestPoint::MnaInitialAcceptanceAfterRepin {
                    owner_id: pin.owner_id(),
                    capacity_bytes: pin.capacity_bytes(),
                    ptr: pin.as_slice().as_ptr() as usize,
                });
                pin
            }
            Current::Owned(OwnedCurrent { parts, x }) => {
                drop(parts);
                drop(initial);
                x
            }
        };
        #[cfg(test)]
        if disposition == AD::MovedCorrected {
            checkpoint(TestPoint::MnaInitialAcceptanceAfterMove {
                owner_id: x.owner_id(),
                capacity_bytes: x.capacity_bytes(),
                ptr: x.as_slice().as_ptr() as usize,
            });
        }
        Ok((x, disposition, completed))
    }
    #[allow(clippy::too_many_arguments)]
    fn publish_mna_acceptance<
        'j,
        T,
        R,
        F: FnOnce(NativeMnaTransientAcceptanceReceiptV1, Option<u64>, Option<u64>) -> Option<R>,
        W: FnOnce(NativeMnaAcceptedStateV1<'j>, R) -> T,
    >(
        &'j self,
        permit: &mut NativeMnaTransientPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        time: AcceptanceTime<'_>,
        x: PinnedF64V1<'j>,
        disposition: NativeMnaInitialAcceptanceDispositionV1,
        completed: NativeMnaInitialAcceptanceCompletedV1,
        cancel: &AtomicBool,
        assemble: F,
        wrap_state: W,
    ) -> IA<T> {
        let AcceptanceTime {
            mode,
            time_bits,
            step_index,
            predecessor_lineage_id,
            older_lineage_id,
        } = time;
        let sr = structure.receipt_ref();
        let work = acceptance_paid(self, cancel, AS::Publish, &completed)?;
        if mode.method() == NativeMnaEvaluationMethodV1::Event {
            check_cancel(cancel).map_err(|error| {
                completed.fail(AS::Publish, AC::Ledger { error }, Some(work.receipt()))
            })?;
        }
        let final_desc = &completed
            .physical
            .as_ref()
            .expect("sealed physical diagnostic")
            .descriptor;
        if final_desc
            != &completed
                .nonlinear
                .as_ref()
                .expect("converged represented tolerance")
                .final_eval_descriptor
            || final_desc.x_owner_id != x.owner_id()
            || final_desc.mode != mode.method()
            || final_desc.source != sr.source
            || final_desc.structure_owner_ids != sr.owner_ids
            || final_desc.branch_kind_owner_id != sr.branch_kind_owner_id
            || final_desc.history_owner_ids
                != mode.history().map(|pin| pin.map(PinnedF64V1::owner_id))
            || match (mode.steps(), final_desc.discretization.as_ref()) {
                (None, None) => false,
                (Some((h, None)), Some(d)) => {
                    d.h_bits != h.to_bits() || d.previous_h_bits.is_some() || d.ratio_bits.is_some()
                }
                (Some((h, Some(prior))), Some(d)) => {
                    d.h_bits != h.to_bits()
                        || d.previous_h_bits != Some(prior.to_bits())
                        || d.ratio_bits.is_none()
                }
                _ => true,
            }
            || match (
                mode,
                completed
                    .physical
                    .as_ref()
                    .expect("sealed physical")
                    .physical
                    .energy
                    .as_ref(),
            ) {
                (
                    NativeMnaEvaluationModeV1::Initial | NativeMnaEvaluationModeV1::Event { .. },
                    None,
                )
                | (
                    NativeMnaEvaluationModeV1::BackwardEuler { .. },
                    Some(NativeRlcIntervalEnergyV1::BackwardEuler(_)),
                ) => false,
                (
                    NativeMnaEvaluationModeV1::Bdf2 { h, previous_h, .. },
                    Some(NativeRlcIntervalEnergyV1::Bdf2(_)),
                ) => h.to_bits() != previous_h.to_bits(),
                (
                    NativeMnaEvaluationModeV1::Bdf2 { h, previous_h, .. },
                    Some(NativeRlcIntervalEnergyV1::VariableBdf2(_)),
                ) => h.to_bits() == previous_h.to_bits(),
                _ => true,
            }
        {
            return Err(completed.fail(AS::Publish, AC::Invariant, Some(work.receipt())));
        }
        let lineage_id = permit.next_lineage;
        let next = lineage_id.checked_add(1).ok_or_else(|| {
            completed.fail(
                AS::Publish,
                initial_input(AO::Lineage, ACode::LineageExhausted, Some(lineage_id)),
                Some(work.receipt()),
            )
        })?;
        let descriptor = NativeMnaAcceptedStateDescriptorV1 {
            lineage_id,
            source: final_desc.source,
            structure_owner_ids: final_desc.structure_owner_ids,
            branch_kind_owner_id: final_desc.branch_kind_owner_id,
            method: mode.method(),
            step_index,
            time_bits,
            h_bits: final_desc.discretization.map(|d| d.h_bits),
            predecessor_lineage_id,
            x_owner_id: x.owner_id(),
            capacity_bytes: x.capacity_bytes(),
        };
        let publication = acceptance_seal(work, AS::Publish, &completed)?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaInitialAcceptanceBeforeFinalAdmission {
            lineage_id,
            owner_id: x.owner_id(),
        });
        let fail = |error| completed.fail(AS::Publish, AC::Ledger { error }, Some(publication));
        let mut guard = self.ctx.admission(cancel).map_err(fail)?;
        guard.job(self.key).map_err(fail)?;
        self.bind_source(&mut guard, x.job, x.key, &x.owner.inner)
            .map_err(|e| {
                completed.fail(
                    AS::Publish,
                    initial_bind_error(Op::Iterate, e),
                    Some(publication),
                )
            })?;
        // Consume the genuine committed evidence before the linearization point.
        // All assertions on the completed variants are internal invariants, no
        // fallible work or callback after mutation.
        let receipt = NativeMnaInitialAcceptanceReceiptV1 {
            state: descriptor,
            initial_evaluation: completed.initial_evaluation.expect("sealed evaluation"),
            nonlinear: completed.nonlinear.expect("sealed nonlinear tolerance"),
            physical: completed.physical.expect("sealed physical diagnostic"),
            disposition,
            time_validation: completed.time_validation.expect("sealed time validation"),
            publication,
        };
        let receipt = assemble(receipt, predecessor_lineage_id, older_lineage_id)
            .ok_or_else(|| completed.fail(AS::Publish, AC::Invariant, Some(publication)))?;
        let state = NativeMnaAcceptedStateV1 {
            origin_job: self,
            x,
            descriptor,
        };
        let result = wrap_state(state, receipt);
        permit.next_lineage = next;
        drop(guard);
        Ok(result)
    }
}

pub struct NativeMnaDrivenPermitV1 {
    transient: NativeMnaTransientPermitV1,
    pwl: NativeMnaDrivePwlPermitV1,
}
impl std::fmt::Debug for NativeMnaDrivenPermitV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaDrivenPermitV1")
            .finish_non_exhaustive()
    }
}
/// Dedicated direct Event scope. The ordinary driven operations borrow the
/// exact same lineage authority and PWL permit; there is no second solver.
#[derive(Debug)]
pub struct NativeMnaDrivenEventPermitV1 {
    driven: NativeMnaDrivenPermitV1,
}
impl NativeMnaDrivenEventPermitV1 {
    pub fn driven_mut(&mut self) -> &mut NativeMnaDrivenPermitV1 {
        &mut self.driven
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDrivenAcceptedStateDescriptorV1 {
    pub state: NativeMnaAcceptedStateDescriptorV1,
    pub program: NativeMnaDriveProgramDescriptorV1,
}
#[derive(Debug)]
pub struct NativeMnaDrivenAcceptedStateV1<'j> {
    state: NativeMnaAcceptedStateV1<'j>,
    program: NativeMnaDriveProgramDescriptorV1,
}
impl<'j> NativeMnaDrivenAcceptedStateV1<'j> {
    pub fn descriptor(&self) -> NativeMnaDrivenAcceptedStateDescriptorV1 {
        NativeMnaDrivenAcceptedStateDescriptorV1 {
            state: self.state.descriptor(),
            program: self.program,
        }
    }
    pub fn values(&self) -> &PinnedF64V1<'j> {
        self.state.values()
    }
    pub fn as_slice(&self) -> &[f64] {
        self.values().as_slice()
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaDrivenAcceptanceReceiptV1 {
    pub acceptance: NativeMnaTransientAcceptanceReceiptV1,
    pub program: NativeMnaDriveProgramDescriptorV1,
    pub sample: NativeMnaDrivePwlReceiptV1,
}
/// Direct same-time Event evidence. The right descriptor is carried once in
/// the full genuine driven acceptance receipt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaDrivenEventAcceptanceReceiptV1 {
    pub previous_program: NativeMnaDriveProgramDescriptorV1,
    pub acceptance: NativeMnaDrivenAcceptanceReceiptV1,
}
/// Accepted driven BDF2 evidence includes the two genuine lineage keys,
/// even when their immutable numerical owners alias.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaDrivenBdf2AcceptanceReceiptV1 {
    pub acceptance: NativeMnaDrivenAcceptanceReceiptV1,
    pub previous_lineage_id: u64,
    pub older_lineage_id: u64,
}
/// Authenticate compact receipt identity after the one actual driven sample died.
fn driven_sample_matches(
    acceptance: &NativeMnaTransientAcceptanceReceiptV1,
    previous: Option<u64>,
    program: &NativeMnaDriveProgramDescriptorV1,
    sample: &NativeMnaDrivePwlReceiptV1,
) -> bool {
    let (sample_program, target) = match sample {
        NativeMnaDrivePwlReceiptV1::Exact(r) => {
            (&r.descriptor.program, r.descriptor.target_time_bits)
        }
        NativeMnaDrivePwlReceiptV1::Interpolated(r) => {
            (&r.descriptor.program, r.descriptor.target_time_bits)
        }
    };
    sample_program == program
        && target == acceptance.state.time_bits
        && program.source == acceptance.state.source
        && program.structure_owner_ids == acceptance.state.structure_owner_ids
        && program.branch_kind_owner_id == acceptance.state.branch_kind_owner_id
        && acceptance.state.predecessor_lineage_id == previous
}
// Only the final inline envelope differs. All actual source sampling,
// nonlinear/physical work and publication use the same transaction.
// A publication assembler borrows only its actual live operands. Old paths
// capture exactly the two refs already used by their former inline closure;
// new gated receipts may additionally borrow a real proof slot.
trait DrivenAcceptanceEnvelope<G>: Sized {
    fn assembler<'a>(
        _gate: &'a mut G,
        program: &'a NativeMnaDriveProgramDescriptorV1,
        sample: &'a NativeMnaDrivePwlReceiptV1,
    ) -> impl FnOnce(NativeMnaTransientAcceptanceReceiptV1, Option<u64>, Option<u64>) -> Option<Self> + 'a
    where
        G: 'a,
        Self: 'a;
}
fn driven_assembler_capture<F, const N: usize>(f: F) -> F {
    const {
        assert!(size_of::<F>() == size_of::<[usize; N]>());
    }
    f
}
impl<G> DrivenAcceptanceEnvelope<G> for NativeMnaDrivenAcceptanceReceiptV1 {
    fn assembler<'a>(
        _gate: &'a mut G,
        program: &'a NativeMnaDriveProgramDescriptorV1,
        sample: &'a NativeMnaDrivePwlReceiptV1,
    ) -> impl FnOnce(NativeMnaTransientAcceptanceReceiptV1, Option<u64>, Option<u64>) -> Option<Self> + 'a
    where
        G: 'a,
        Self: 'a,
    {
        driven_assembler_capture::<_, 2>(
            move |acceptance: NativeMnaTransientAcceptanceReceiptV1,
                  previous: Option<u64>,
                  older: Option<u64>| {
                if older.is_some()
                    || acceptance.state.predecessor_lineage_id != previous
                    || match acceptance.state.method {
                        NativeMnaEvaluationMethodV1::Initial => previous.is_some(),
                        NativeMnaEvaluationMethodV1::BackwardEuler
                        | NativeMnaEvaluationMethodV1::Event => previous.is_none(),
                        _ => true,
                    }
                {
                    return None;
                }
                Some(Self {
                    acceptance,
                    program: *program,
                    sample: *sample,
                })
            },
        )
    }
}
impl<G> DrivenAcceptanceEnvelope<G> for NativeMnaDrivenBdf2AcceptanceReceiptV1 {
    fn assembler<'a>(
        _gate: &'a mut G,
        program: &'a NativeMnaDriveProgramDescriptorV1,
        sample: &'a NativeMnaDrivePwlReceiptV1,
    ) -> impl FnOnce(NativeMnaTransientAcceptanceReceiptV1, Option<u64>, Option<u64>) -> Option<Self> + 'a
    where
        G: 'a,
        Self: 'a,
    {
        driven_assembler_capture::<_, 2>(
            move |acceptance: NativeMnaTransientAcceptanceReceiptV1,
                  previous: Option<u64>,
                  older: Option<u64>| {
                if acceptance.state.method != NativeMnaEvaluationMethodV1::Bdf2
                    || acceptance.state.predecessor_lineage_id != previous
                {
                    return None;
                }
                let previous_lineage_id = previous?;
                let older_lineage_id = older?;
                Some(Self {
                    acceptance: NativeMnaDrivenAcceptanceReceiptV1 {
                        acceptance,
                        program: *program,
                        sample: *sample,
                    },
                    previous_lineage_id,
                    older_lineage_id,
                })
            },
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDrivenAcceptanceStageV1 {
    Entry,
    Bind,
    ValidateTime,
    Sample,
    Evaluate,
    Solve,
    Physical,
    Repin,
    Publish,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenAcceptanceErrorV1 {
    Acceptance {
        error: NativeMnaInitialAcceptanceErrorV1,
        sample: Option<NativeMnaDrivePwlReceiptV1>,
    },
    Program {
        error: NativeMnaDriveErrorV1,
    },
    Sample {
        time_validation: WorkPrepayReceiptV1,
        error: NativeMnaDrivePwlErrorV1,
    },
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenEventAcceptanceErrorV1 {
    OldProgram {
        error: NativeMnaDriveErrorV1,
    },
    RightProgram {
        error: NativeMnaDriveErrorV1,
    },
    Lower {
        error: NativeMnaDrivenAcceptanceErrorV1,
    },
}
impl From<NativeMnaInitialAcceptanceErrorV1> for NativeMnaDrivenEventAcceptanceErrorV1 {
    fn from(error: NativeMnaInitialAcceptanceErrorV1) -> Self {
        Self::Lower {
            error: error.into(),
        }
    }
}
impl NativeMnaDrivenEventAcceptanceErrorV1 {
    pub fn stage(&self) -> NativeMnaDrivenAcceptanceStageV1 {
        match self {
            Self::OldProgram { .. } | Self::RightProgram { .. } => {
                NativeMnaDrivenAcceptanceStageV1::Bind
            }
            Self::Lower { error } => error.stage(),
        }
    }
}
impl From<NativeMnaInitialAcceptanceErrorV1> for NativeMnaDrivenAcceptanceErrorV1 {
    fn from(error: NativeMnaInitialAcceptanceErrorV1) -> Self {
        Self::Acceptance {
            error,
            sample: None,
        }
    }
}
impl NativeMnaDrivenAcceptanceErrorV1 {
    pub fn stage(&self) -> NativeMnaDrivenAcceptanceStageV1 {
        use NativeMnaDrivenAcceptanceStageV1 as T;
        match self {
            Self::Program { .. } => T::Bind,
            Self::Sample { .. } => T::Sample,
            Self::Acceptance { error, .. } => match error.stage {
                AS::Entry => T::Entry,
                AS::Bind => T::Bind,
                AS::ValidateTime => T::ValidateTime,
                AS::Evaluate => T::Evaluate,
                AS::Solve => T::Solve,
                AS::Physical => T::Physical,
                AS::Repin => T::Repin,
                AS::Publish => T::Publish,
            },
        }
    }
}
impl JobBudgetV1 {
    /// Explicit same-time right-program change with genuine C/L continuity.
    /// No topology/reset/impulse or root-location semantics are implied.
    #[allow(clippy::too_many_arguments)]
    pub fn accept_native_mna_driven_event_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenEventPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        old_program: &NativeMnaDriveProgramV1<'_, 'j>,
        right_program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<
        (
            NativeMnaDrivenAcceptedStateV1<'j>,
            NativeMnaDrivenEventAcceptanceReceiptV1,
        ),
        NativeMnaDrivenEventAcceptanceErrorV1,
    > {
        self.accept_driven_event_inner(
            &mut permit.driven,
            structure,
            guess,
            old_program,
            right_program,
            previous,
            gmres,
            policy,
            cancel,
            |_, _| Ok(()),
        )
    }

    // One shared Event transaction. The direct public API has a zero-sized
    // extra bind; the endpoint handoff authenticates its auxiliary real
    // held pins here, before the sole right program sample.
    #[allow(clippy::too_many_arguments)]
    fn accept_driven_event_inner<'j, B>(
        &'j self,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        old_program: &NativeMnaDriveProgramV1<'_, 'j>,
        right_program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        bind_extra: B,
    ) -> Result<
        (
            NativeMnaDrivenAcceptedStateV1<'j>,
            NativeMnaDrivenEventAcceptanceReceiptV1,
        ),
        NativeMnaDrivenEventAcceptanceErrorV1,
    >
    where
        B: FnOnce(
            &mut LedgerState,
            &NativeMnaStructureReceiptV1,
        ) -> Result<(), NativeMnaDrivenEventAcceptanceErrorV1>,
    {
        use NativeMnaDrivenEventAcceptanceErrorV1 as EE;
        let (time, completed) = self.bind_driven_event(
            permit,
            structure,
            guess,
            old_program,
            right_program,
            previous,
            NoRepairAuthority,
            cancel,
            bind_extra,
        )?;
        let previous_program = old_program.descriptor();
        let (state, acceptance) = self
            .finish_driven_acceptance::<NativeMnaDrivenAcceptanceReceiptV1>(
                permit,
                structure,
                guess,
                right_program,
                time,
                completed,
                gmres,
                policy,
                cancel,
            )
            .map_err(|error| EE::Lower { error })?;
        Ok((
            state,
            NativeMnaDrivenEventAcceptanceReceiptV1 {
                previous_program,
                acceptance,
            },
        ))
    }

    // Both explicit direct Event admissions and the existing pending endpoint
    // handoff use this same bind. Only the private admission authority selects
    // strict versus explicit open conductance authentication.
    #[allow(clippy::too_many_arguments)]
    fn bind_driven_event<'a, 'j, A: RepairBindAuthority, B>(
        &'j self,
        permit: &NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        old_program: &NativeMnaDriveProgramV1<'_, 'j>,
        right_program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &'a NativeMnaDrivenAcceptedStateV1<'j>,
        authority: A,
        cancel: &AtomicBool,
        bind_extra: B,
    ) -> Result<
        (AcceptanceTime<'a>, NativeMnaInitialAcceptanceCompletedV1),
        NativeMnaDrivenEventAcceptanceErrorV1,
    >
    where
        B: FnOnce(
            &mut LedgerState,
            &NativeMnaStructureReceiptV1,
        ) -> Result<(), NativeMnaDrivenEventAcceptanceErrorV1>,
    {
        use NativeMnaDrivenEventAcceptanceErrorV1 as EE;
        self.bind_mna_acceptance::<EE, _, _, _>(
            &permit.transient,
            structure,
            guess,
            AcceptanceRequest::Event {
                previous: &previous.state,
            },
            authority,
            cancel,
            |guard| {
                if A::OPEN {
                    self.authenticate_driven_program_open(structure, old_program, guard)
                } else {
                    self.authenticate_driven_program(structure, old_program, guard)
                }
                .map_err(|error| EE::OldProgram { error })?;
                if &previous.program != old_program.descriptor_ref() {
                    return Err(NativeMnaInitialAcceptanceCompletedV1::default()
                        .fail(
                            AS::Bind,
                            initial_input(AO::PreviousState, ACode::WrongSource, None),
                            None,
                        )
                        .into());
                }
                bind_extra(guard, structure.receipt_ref())?;
                if A::OPEN {
                    self.authenticate_driven_program_open(structure, right_program, guard)
                } else {
                    self.authenticate_driven_program(structure, right_program, guard)
                }
                .map_err(|error| EE::RightProgram { error })?;
                if old_program.descriptor_ref().drive_owner_ids
                    == right_program.descriptor_ref().drive_owner_ids
                {
                    return Err(NativeMnaInitialAcceptanceCompletedV1::default()
                        .fail(
                            AS::Bind,
                            initial_input(AO::RightProgram, ACode::SameProgram, None),
                            None,
                        )
                        .into());
                }
                Ok(())
            },
            |_sr| {
                #[cfg(test)]
                checkpoint(TestPoint::MnaDrivenEventAcceptanceAfterBind {
                    old_program_owner_ids: old_program.descriptor_ref().drive_owner_ids,
                    right_program_owner_ids: right_program.descriptor_ref().drive_owner_ids,
                    structure_owner_ids: _sr.owner_ids,
                    branch_kind_owner_id: _sr.branch_kind_owner_id,
                    guess_owner_id: guess.owner_id(),
                    previous_lineage_id: previous.state.descriptor.lineage_id,
                    previous_owner_id: previous.state.x.owner_id(),
                });
                true
            },
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn accept_native_mna_driven_initial_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        initial_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<
        (
            NativeMnaDrivenAcceptedStateV1<'j>,
            NativeMnaDrivenAcceptanceReceiptV1,
        ),
        NativeMnaDrivenAcceptanceErrorV1,
    > {
        let (time, completed) = self.bind_driven_initial(
            permit,
            structure,
            guess,
            program,
            initial_time,
            NoRepairAuthority,
            cancel,
        )?;
        self.finish_driven_acceptance(
            permit, structure, guess, program, time, completed, gmres, policy, cancel,
        )
    }

    /// One explicit backward Euler step from a genuine driven parent.
    /// The same program is sampled once at the sealed target. Reported
    /// source work is discrete endpoint work, not continuous PWL energy.
    #[allow(clippy::too_many_arguments)]
    pub fn accept_native_mna_driven_be_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        target_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<
        (
            NativeMnaDrivenAcceptedStateV1<'j>,
            NativeMnaDrivenAcceptanceReceiptV1,
        ),
        NativeMnaDrivenAcceptanceErrorV1,
    > {
        let (time, completed) = self.bind_driven_be(
            permit,
            structure,
            guess,
            program,
            previous,
            target_time,
            NoRepairAuthority,
            cancel,
        )?;
        self.finish_driven_acceptance(
            permit, structure, guess, program, time, completed, gmres, policy, cancel,
        )
    }

    /// One explicit BDF2 step from two genuine adjacent driven states.
    /// Both histories must belong to the same bound source program. The
    /// reported source work is discrete endpoint work, not a continuum
    /// PWL integral or an adaptive-error guarantee.
    #[allow(clippy::too_many_arguments)]
    pub fn accept_native_mna_driven_bdf2_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        older: &NativeMnaDrivenAcceptedStateV1<'j>,
        target_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<
        (
            NativeMnaDrivenAcceptedStateV1<'j>,
            NativeMnaDrivenBdf2AcceptanceReceiptV1,
        ),
        NativeMnaDrivenAcceptanceErrorV1,
    > {
        let (time, completed) = self.bind_driven_bdf2(
            permit,
            structure,
            guess,
            program,
            previous,
            older,
            target_time,
            NoRepairAuthority,
            cancel,
        )?;
        self.finish_driven_acceptance(
            permit, structure, guess, program, time, completed, gmres, policy, cancel,
        )
    }

    /// Explicit one-repair driven acceptance. The old permit retains the only lineage.
    #[allow(clippy::too_many_arguments)]
    pub fn accept_native_mna_driven_be_with_physical_refinement_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenPermitV1,
        repair: &NativeMnaPhysicalRefinementPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        target_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<
        (
            NativeMnaDrivenAcceptedStateV1<'j>,
            NativeMnaPhysicalRefinementReceiptV1<NativeMnaDrivenAcceptanceReceiptV1>,
        ),
        NativeMnaPhysicalRefinementErrorV1,
    > {
        let mut gate = PhysicalRepairGate::new();
        let (time, completed) = match self.bind_driven_be(
            permit,
            structure,
            guess,
            program,
            previous,
            target_time,
            repair,
            cancel,
        ) {
            Ok(bound) => bound,
            Err(error) => {
                if !Arc::ptr_eq(&self.ctx, &repair.context)
                    && matches!(&error,
                    NativeMnaDrivenAcceptanceErrorV1::Acceptance{error,..} if matches!(&error.cause,AC::WrongPermitContext))
                {
                    gate.refusal = RepairRefusal::WrongPermitContext;
                }
                return Err(gate.finish_error(Some(error), None));
            }
        };
        match self.finish_driven_acceptance_gated::<NativeMnaDrivenAcceptanceReceiptV1, _, _>(
            permit, structure, guess, program, time, completed, gmres, policy, cancel, &mut gate,
        ) {
            Ok((state, acceptance)) => Ok((
                state,
                NativeMnaPhysicalRefinementReceiptV1 {
                    acceptance,
                    refinement: gate.evidence,
                },
            )),
            Err(DrivenStop::Lower(error)) => Err(gate.finish_error(Some(error), None)),
            Err(DrivenStop::Eligibility((), completed, sample)) => {
                Err(gate.finish_error(None, Some((completed, sample))))
            }
        }
    }
    /// Explicit one-repair driven acceptance. The old permit retains the only lineage.
    #[allow(clippy::too_many_arguments)]
    pub fn accept_native_mna_driven_bdf2_with_physical_refinement_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenPermitV1,
        repair: &NativeMnaPhysicalRefinementPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        older: &NativeMnaDrivenAcceptedStateV1<'j>,
        target_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<
        (
            NativeMnaDrivenAcceptedStateV1<'j>,
            NativeMnaPhysicalRefinementReceiptV1<NativeMnaDrivenBdf2AcceptanceReceiptV1>,
        ),
        NativeMnaPhysicalRefinementErrorV1,
    > {
        let mut gate = PhysicalRepairGate::new();
        let (time, completed) = match self.bind_driven_bdf2(
            permit,
            structure,
            guess,
            program,
            previous,
            older,
            target_time,
            repair,
            cancel,
        ) {
            Ok(bound) => bound,
            Err(error) => {
                if !Arc::ptr_eq(&self.ctx, &repair.context)
                    && matches!(&error,
                    NativeMnaDrivenAcceptanceErrorV1::Acceptance{error,..} if matches!(&error.cause,AC::WrongPermitContext))
                {
                    gate.refusal = RepairRefusal::WrongPermitContext;
                }
                return Err(gate.finish_error(Some(error), None));
            }
        };
        match self.finish_driven_acceptance_gated::<NativeMnaDrivenBdf2AcceptanceReceiptV1, _, _>(
            permit, structure, guess, program, time, completed, gmres, policy, cancel, &mut gate,
        ) {
            Ok((state, acceptance)) => Ok((
                state,
                NativeMnaPhysicalRefinementReceiptV1 {
                    acceptance,
                    refinement: gate.evidence,
                },
            )),
            Err(DrivenStop::Lower(error)) => Err(gate.finish_error(Some(error), None)),
            Err(DrivenStop::Eligibility((), completed, sample)) => {
                Err(gate.finish_error(None, Some((completed, sample))))
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn bind_driven_initial<'j, A: RepairBindAuthority>(
        &'j self,
        permit: &NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        initial_time: f64,
        authority: A,
        cancel: &AtomicBool,
    ) -> Result<
        (AcceptanceTime<'j>, NativeMnaInitialAcceptanceCompletedV1),
        NativeMnaDrivenAcceptanceErrorV1,
    > {
        use NativeMnaDrivenAcceptanceErrorV1 as DE;
        self.bind_mna_acceptance::<DE, _, _, _>(
            &permit.transient,
            structure,
            guess,
            AcceptanceRequest::Initial { time: initial_time },
            authority,
            cancel,
            |guard| {
                if A::OPEN {
                    self.authenticate_driven_program_open(structure, program, guard)
                } else {
                    self.authenticate_driven_program(structure, program, guard)
                }
                .map_err(|error| DE::Program { error })
            },
            |_sr| {
                #[cfg(test)]
                checkpoint(TestPoint::MnaDrivenAcceptanceAfterBind {
                    program_owner_ids: program.descriptor().drive_owner_ids,
                    structure_owner_ids: _sr.owner_ids,
                    branch_kind_owner_id: _sr.branch_kind_owner_id,
                });
                true
            },
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn bind_driven_be<'a, 'j, A: RepairBindAuthority>(
        &'j self,
        permit: &NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &'a NativeMnaDrivenAcceptedStateV1<'j>,
        target_time: f64,
        authority: A,
        cancel: &AtomicBool,
    ) -> Result<
        (AcceptanceTime<'a>, NativeMnaInitialAcceptanceCompletedV1),
        NativeMnaDrivenAcceptanceErrorV1,
    > {
        use NativeMnaDrivenAcceptanceErrorV1 as DE;
        // The private base token is genuinely authenticated by the same
        // existing request. Only a short descriptor borrow is retained
        // for the additional source-program identity check.
        let previous_program = &previous.program;
        self.bind_mna_acceptance::<DE, _, _, _>(
            &permit.transient,
            structure,
            guess,
            AcceptanceRequest::BackwardEuler {
                previous: &previous.state,
                target_time,
            },
            authority,
            cancel,
            move |guard| {
                if A::OPEN {
                    self.authenticate_driven_program_open(structure, program, guard)
                } else {
                    self.authenticate_driven_program(structure, program, guard)
                }
                .map_err(|error| DE::Program { error })?;
                if previous_program != program.descriptor_ref() {
                    return Err(DE::Acceptance {
                        error: NativeMnaInitialAcceptanceErrorV1 {
                            stage: AS::Bind,
                            cause: initial_input(AO::PreviousState, ACode::WrongSource, None),
                            // The common bind has not performed any paid
                            // time, evaluation, nonlinear or physical work.
                            completed: NativeMnaInitialAcceptanceCompletedV1::default(),
                            active_work: None,
                        },
                        sample: None,
                    });
                }
                Ok(())
            },
            |_sr| {
                #[cfg(test)]
                checkpoint(TestPoint::MnaDrivenBeAcceptanceAfterBind {
                    program_owner_ids: program.descriptor().drive_owner_ids,
                    structure_owner_ids: _sr.owner_ids,
                    branch_kind_owner_id: _sr.branch_kind_owner_id,
                    guess_owner_id: guess.owner_id(),
                    previous_lineage_id: previous.state.descriptor.lineage_id,
                    previous_owner_id: previous.state.x.owner_id(),
                });
                true
            },
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn bind_driven_bdf2<'a, 'j, A: RepairBindAuthority>(
        &'j self,
        permit: &NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &'a NativeMnaDrivenAcceptedStateV1<'j>,
        older: &'a NativeMnaDrivenAcceptedStateV1<'j>,
        target_time: f64,
        authority: A,
        cancel: &AtomicBool,
    ) -> Result<
        (AcceptanceTime<'a>, NativeMnaInitialAcceptanceCompletedV1),
        NativeMnaDrivenAcceptanceErrorV1,
    > {
        use NativeMnaDrivenAcceptanceErrorV1 as DE;
        let previous_program = &previous.program;
        let older_program = &older.program;
        self.bind_mna_acceptance::<DE, _, _, _>(
            &permit.transient,
            structure,
            guess,
            AcceptanceRequest::Bdf2 {
                previous: &previous.state,
                older: &older.state,
                target_time,
            },
            authority,
            cancel,
            move |guard| {
                // The common bind has already authenticated both actual
                // base histories and their genuine adjacent pair. Authenticate
                // current program, then compare both private wrapper identities
                // in the same previous-before-older order; no numeric reads.
                if A::OPEN {
                    self.authenticate_driven_program_open(structure, program, guard)
                } else {
                    self.authenticate_driven_program(structure, program, guard)
                }
                .map_err(|error| DE::Program { error })?;
                let wrong_program = |operand| DE::Acceptance {
                    error: NativeMnaInitialAcceptanceErrorV1 {
                        stage: AS::Bind,
                        cause: initial_input(operand, ACode::WrongSource, None),
                        completed: NativeMnaInitialAcceptanceCompletedV1::default(),
                        active_work: None,
                    },
                    sample: None,
                };
                if previous_program != program.descriptor_ref() {
                    return Err(wrong_program(AO::PreviousState));
                }
                if older_program != program.descriptor_ref() {
                    return Err(wrong_program(AO::OlderState));
                }
                Ok(())
            },
            |_sr| {
                #[cfg(test)]
                checkpoint(TestPoint::MnaDrivenBdf2AcceptanceAfterBind {
                    program_owner_ids: program.descriptor().drive_owner_ids,
                    structure_owner_ids: _sr.owner_ids,
                    branch_kind_owner_id: _sr.branch_kind_owner_id,
                    guess_owner_id: guess.owner_id(),
                    previous_lineage_id: previous.state.descriptor.lineage_id,
                    previous_owner_id: previous.state.x.owner_id(),
                    older_lineage_id: older.state.descriptor.lineage_id,
                    older_owner_id: older.state.x.owner_id(),
                });
                true
            },
        )
    }
    // The common validated transaction retains only the authentic contained
    // history pin in AcceptanceTime, never an extra accepted wrapper or
    // old sample. All driven entry points execute this one body.
    #[allow(clippy::too_many_arguments)]
    fn finish_driven_acceptance<'j, R: DrivenAcceptanceEnvelope<NoTerminalGate>>(
        &'j self,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        time: AcceptanceTime<'_>,
        completed: NativeMnaInitialAcceptanceCompletedV1,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, R), NativeMnaDrivenAcceptanceErrorV1> {
        self.finish_driven_acceptance_gated(
            permit,
            structure,
            guess,
            program,
            time,
            completed,
            gmres,
            policy,
            cancel,
            &mut NoTerminalGate,
        )
        .map_err(|e| match e {
            DrivenStop::Lower(error) => error,
            DrivenStop::Eligibility(never, _, _) => match never {},
        })
    }
    #[allow(clippy::too_many_arguments)]
    fn finish_driven_acceptance_gated<'j, R: DrivenAcceptanceEnvelope<G>, G, S>(
        &'j self,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        time: AcceptanceTime<'_>,
        completed: NativeMnaInitialAcceptanceCompletedV1,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        gate: &mut G,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, R), DrivenStop<S>>
    where
        for<'e, 's, 'p, 'a, 'k> G: TerminalGate<DrivenSeal<'e, 's, 'p, 'a, 'k>, Stop = S>,
    {
        self.finish_driven_acceptance_backend::<R, G, S, LegacyDirectionBackend, GmresPolicyV1>(
            permit, structure, guess, program, time, completed, gmres, policy, cancel, gate,
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn finish_driven_acceptance_backend<'j, R: DrivenAcceptanceEnvelope<G>, G, S, B, P: Copy>(
        &'j self,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        time: AcceptanceTime<'_>,
        completed: NativeMnaInitialAcceptanceCompletedV1,
        linear: P,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        gate: &mut G,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, R), DrivenStop<S>>
    where
        for<'e, 's, 'p, 'a, 'k> G: TerminalGate<DrivenSeal<'e, 's, 'p, 'a, 'k>, Stop = S>,
        for<'e, 's, 'p, 'a, 'k> B: DirectionBackend<DrivenSeal<'e, 's, 'p, 'a, 'k>, G, Policy = P>,
    {
        use NativeMnaDrivenAcceptanceErrorV1 as DE;
        let (sample, sample_receipt) = self
            .sample_native_mna_drive_pwl_v1(
                &permit.pwl,
                program,
                f64::from_bits(time.time_bits),
                cancel,
            )
            .map_err(|error| DE::Sample {
                time_validation: completed.time_validation.expect("sealed acceptance time"),
                error,
            })?;
        let wrap = |error| DE::Acceptance {
            error,
            sample: Some(sample_receipt),
        };
        let prepared = {
            let endpoint = DriveEndpoint::new(&sample);
            self.solve_acceptance_ready_backend::<_, G, B>(
                &mut permit.transient,
                structure,
                guess,
                &time,
                completed,
                DrivenSeal(&endpoint),
                linear,
                policy,
                cancel,
                gate,
            )
        };
        // The sample row is a temporary genuine owner, released before any
        // irreversible publication or final admission, including on failure.
        drop(sample);
        let (x, disposition, completed) = prepared.map_err(|e| match e {
            ReadyStop::Lower(error) => DrivenStop::Lower(wrap(error)),
            ReadyStop::Eligibility(stop, completed) => {
                DrivenStop::Eligibility(stop, completed, sample_receipt)
            }
        })?;
        let program = program.descriptor();
        self.publish_mna_acceptance(
            &mut permit.transient,
            structure,
            time,
            x,
            disposition,
            completed,
            cancel,
            R::assembler(gate, &program, &sample_receipt),
            |state, receipt| (NativeMnaDrivenAcceptedStateV1 { state, program }, receipt),
        )
        .map_err(|e| DrivenStop::Lower(wrap(e)))
    }
}
/// Dedicated rolling trajectory authority. The inner permit is never
/// exposed: every step consumes exactly one genuine lower lineage sequence.
pub struct NativeMnaDrivenTrajectoryPermitV1 {
    driven: NativeMnaDrivenPermitV1,
}
impl std::fmt::Debug for NativeMnaDrivenTrajectoryPermitV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaDrivenTrajectoryPermitV1")
            .finish_non_exhaustive()
    }
}

/// At most two authenticated state tokens. Clock, method and lineage live
/// only in the actual accepted descriptors; the cursor has no second clock.
#[derive(Debug)]
pub struct NativeMnaDrivenTrajectoryV1<'j> {
    current: NativeMnaDrivenAcceptedStateV1<'j>,
    older: Option<NativeMnaDrivenAcceptedStateV1<'j>>,
}
impl<'j> NativeMnaDrivenTrajectoryV1<'j> {
    pub fn current_descriptor(&self) -> NativeMnaDrivenAcceptedStateDescriptorV1 {
        self.current.descriptor()
    }
    pub fn older_descriptor(&self) -> Option<NativeMnaDrivenAcceptedStateDescriptorV1> {
        self.older
            .as_ref()
            .map(NativeMnaDrivenAcceptedStateV1::descriptor)
    }
    pub fn current_values(&self) -> &PinnedF64V1<'j> {
        self.current.values()
    }
    pub fn older_values(&self) -> Option<&PinnedF64V1<'j>> {
        self.older
            .as_ref()
            .map(NativeMnaDrivenAcceptedStateV1::values)
    }
    pub fn current_as_slice(&self) -> &[f64] {
        self.current.as_slice()
    }
    pub fn older_as_slice(&self) -> Option<&[f64]> {
        self.older
            .as_ref()
            .map(NativeMnaDrivenAcceptedStateV1::as_slice)
    }
}

/// One genuine obsolete state, owned by the caller until dropped.
/// No conversion to an accepted solver history token is exposed.
#[derive(Debug)]
pub struct NativeMnaDrivenRetiredStateV1<'j> {
    state: NativeMnaDrivenAcceptedStateV1<'j>,
}
impl<'j> NativeMnaDrivenRetiredStateV1<'j> {
    pub fn descriptor(&self) -> NativeMnaDrivenAcceptedStateDescriptorV1 {
        self.state.descriptor()
    }
    pub fn values(&self) -> &PinnedF64V1<'j> {
        self.state.values()
    }
    pub fn as_slice(&self) -> &[f64] {
        self.state.as_slice()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDrivenTrajectoryMethodV1 {
    BackwardEuler,
    Bdf2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NativeMnaDrivenTrajectoryStepReceiptV1 {
    BackwardEuler(NativeMnaDrivenAcceptanceReceiptV1),
    Bdf2(NativeMnaDrivenBdf2AcceptanceReceiptV1),
}

#[derive(Debug)]
pub struct NativeMnaDrivenTrajectoryAdvanceV1<'j> {
    pub receipt: NativeMnaDrivenTrajectoryStepReceiptV1,
    pub retired: Option<NativeMnaDrivenRetiredStateV1<'j>>,
}

#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenTrajectoryErrorV1 {
    MissingHistory,
    Lower {
        method: NativeMnaDrivenTrajectoryMethodV1,
        error: NativeMnaDrivenAcceptanceErrorV1,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NativeMnaDrivenTrajectoryPhysicalRefinementStepReceiptV1 {
    BackwardEuler(NativeMnaPhysicalRefinementReceiptV1<NativeMnaDrivenAcceptanceReceiptV1>),
    Bdf2(NativeMnaPhysicalRefinementReceiptV1<NativeMnaDrivenBdf2AcceptanceReceiptV1>),
}

#[derive(Debug)]
pub struct NativeMnaDrivenTrajectoryPhysicalRefinementAdvanceV1<'j> {
    pub receipt: NativeMnaDrivenTrajectoryPhysicalRefinementStepReceiptV1,
    pub retired: Option<NativeMnaDrivenRetiredStateV1<'j>>,
}

#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenTrajectoryPhysicalRefinementErrorV1 {
    MissingHistory,
    Prework {
        method: NativeMnaDrivenTrajectoryMethodV1,
        error: NativeMnaDrivenAcceptanceErrorV1,
    },
    Lower {
        method: NativeMnaDrivenTrajectoryMethodV1,
        error: NativeMnaPhysicalRefinementErrorV1,
    },
}

#[inline]
fn commit_driven_elapsed<'j>(
    trajectory: &mut NativeMnaDrivenTrajectoryV1<'j>,
    next: NativeMnaDrivenAcceptedStateV1<'j>,
) -> Option<NativeMnaDrivenRetiredStateV1<'j>> {
    let previous = std::mem::replace(&mut trajectory.current, next);
    trajectory
        .older
        .replace(previous)
        .map(|state| NativeMnaDrivenRetiredStateV1 { state })
}

// Shared direct orchestration only. The lower methods perform all numeric work;
// the ordinary expansion has no repair argument and no forwarding function.
macro_rules! driven_trajectory_advance {
    ($self:ident, $permit:ident, $trajectory:ident, $structure:ident, $program:ident,
     $guess:ident, $method:ident, $target_time:ident, $gmres:ident, $policy:ident,
     $cancel:ident; $authority:expr; [$($repair:ident)?];
     $be:ident, $bdf:ident, $receipt:ident, $advance:ident, $error:ident, $prework:ident) => {{
        use $error as TE;
        use NativeMnaDrivenTrajectoryMethodV1 as TM;
        use $receipt as TR;
        let (next, receipt) = match $method {
            TM::BackwardEuler => {
                let guess = $guess.unwrap_or_else(|| $trajectory.current.values());
                let (next, receipt) = $self
                    .$be(
                        &mut $permit.driven,
                        $($repair,)?
                        $structure,
                        guess,
                        $program,
                        &$trajectory.current,
                        $target_time,
                        $gmres,
                        $policy,
                        $cancel,
                    )
                    .map_err(|error| TE::Lower { method: $method, error })?;
                (next, TR::BackwardEuler(receipt))
            }
            TM::Bdf2 => {
                let Some(older) = $trajectory.older.as_ref() else {
                    $self.authenticate_trajectory_missing_history(
                        $permit,
                        &$trajectory.current,
                        $authority,
                        $cancel,
                    )
                    .map_err(|error| TE::$prework {
                        method: $method,
                        error: error.into(),
                    })?;
                    return Err(TE::MissingHistory);
                };
                let guess = $guess.unwrap_or_else(|| $trajectory.current.values());
                let (next, receipt) = $self
                    .$bdf(
                        &mut $permit.driven,
                        $($repair,)?
                        $structure,
                        guess,
                        $program,
                        &$trajectory.current,
                        older,
                        $target_time,
                        $gmres,
                        $policy,
                        $cancel,
                    )
                    .map_err(|error| TE::Lower { method: $method, error })?;
                (next, TR::Bdf2(receipt))
            }
        };
        // The lower lineage is now irrevocably committed. Only genuine
        // ownership moves follow. The old older stays alive in the returned
        // retired wrapper, never dropped inside this transaction.
        let retired = commit_driven_elapsed($trajectory, next);
        Ok($advance { receipt, retired })
        }};
}

impl JobBudgetV1 {
    /// Begin only with a true, independently accepted native Initial state.
    #[allow(clippy::too_many_arguments)]
    pub fn start_native_mna_driven_trajectory_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenTrajectoryPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        initial_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<
        (
            NativeMnaDrivenTrajectoryV1<'j>,
            NativeMnaDrivenAcceptanceReceiptV1,
        ),
        NativeMnaDrivenAcceptanceErrorV1,
    > {
        let (current, receipt) = self.accept_native_mna_driven_initial_v1(
            &mut permit.driven,
            structure,
            guess,
            program,
            initial_time,
            gmres,
            policy,
            cancel,
        )?;
        Ok((
            NativeMnaDrivenTrajectoryV1 {
                current,
                older: None,
            },
            receipt,
        ))
    }

    // On the sole branch where no valid lower step exists, preserve actual
    // admission precedence and authenticate the real current pin without
    // reading values, an external guess, a program or a structure.
    fn authenticate_trajectory_missing_history<A: RepairBindAuthority>(
        &self,
        permit: &NativeMnaDrivenTrajectoryPermitV1,
        current: &NativeMnaDrivenAcceptedStateV1<'_>,
        authority: A,
        cancel: &AtomicBool,
    ) -> IA<()> {
        let completed = NativeMnaInitialAcceptanceCompletedV1::default();
        let entry = |error| completed.fail(AS::Entry, AC::Ledger { error }, None);
        let mut guard = self.ctx.admission(cancel).map_err(entry)?;
        guard.job(self.key).map_err(entry)?;
        if !Arc::ptr_eq(&self.ctx, &permit.driven.transient.nonlinear.context) {
            return Err(completed.fail(AS::Entry, AC::WrongPermitContext, None));
        }
        if A::ACTIVE && !authority.local(&self.ctx) {
            return Err(completed.fail(AS::Entry, AC::WrongPermitContext, None));
        }
        let token = &current.state;
        let bad =
            |code| completed.fail(AS::Bind, initial_input(AO::PreviousState, code, None), None);
        if !Arc::ptr_eq(&self.ctx, &token.origin_job.ctx) {
            return Err(bad(ACode::ForeignContext));
        }
        if self.key != token.origin_job.key || !std::ptr::eq(self, token.origin_job) {
            return Err(bad(ACode::WrongJob));
        }
        let x = &token.x;
        if !std::ptr::eq(x.job, token.origin_job) {
            return Err(completed.fail(AS::Bind, AC::Invariant, None));
        }
        let values = self
            .bind_source(&mut guard, x.job, x.key, &x.owner.inner)
            .map_err(|e| match e {
                SourceBindingError::ForeignContext => bad(ACode::ForeignContext),
                SourceBindingError::WrongJob => bad(ACode::WrongJob),
                SourceBindingError::Ledger(error) => {
                    completed.fail(AS::Bind, AC::Ledger { error }, None)
                }
            })?;
        let d = &token.descriptor;
        if d.method != NativeMnaEvaluationMethodV1::Initial
            || d.step_index != 0
            || d.h_bits.is_some()
            || d.predecessor_lineage_id.is_some()
            || d.lineage_id == 0
            || d.lineage_id >= permit.driven.transient.next_lineage
            || !f64::from_bits(d.time_bits).is_finite()
            || d.x_owner_id != x.owner_id()
            || d.capacity_bytes != x.capacity_bytes()
            || values.len() as u128 != u128::from(d.source.unknowns)
        {
            return Err(completed.fail(AS::Bind, AC::Invariant, None));
        }
        Ok(())
    }

    /// Advance one explicit discrete endpoint using the same lower solver
    /// and physical acceptance. Failure leaves genuine history untouched.
    /// The caller owns and releases any retired token outside this step.
    #[allow(clippy::too_many_arguments)]
    pub fn advance_native_mna_driven_trajectory_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenTrajectoryPermitV1,
        trajectory: &mut NativeMnaDrivenTrajectoryV1<'j>,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        method: NativeMnaDrivenTrajectoryMethodV1,
        target_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<NativeMnaDrivenTrajectoryAdvanceV1<'j>, NativeMnaDrivenTrajectoryErrorV1> {
        driven_trajectory_advance!(
            self, permit, trajectory, structure, program, guess, method, target_time, gmres,
            policy, cancel; NoRepairAuthority; [];
            accept_native_mna_driven_be_v1, accept_native_mna_driven_bdf2_v1, NativeMnaDrivenTrajectoryStepReceiptV1, NativeMnaDrivenTrajectoryAdvanceV1, NativeMnaDrivenTrajectoryErrorV1, Lower
        )
    }

    /// Explicitly opt into genuine post-absolute physical refinement.
    #[allow(clippy::too_many_arguments)]
    pub fn advance_native_mna_driven_trajectory_with_physical_refinement_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenTrajectoryPermitV1,
        repair: &NativeMnaPhysicalRefinementPermitV1,
        trajectory: &mut NativeMnaDrivenTrajectoryV1<'j>,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        method: NativeMnaDrivenTrajectoryMethodV1,
        target_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<
        NativeMnaDrivenTrajectoryPhysicalRefinementAdvanceV1<'j>,
        NativeMnaDrivenTrajectoryPhysicalRefinementErrorV1,
    > {
        driven_trajectory_advance!(
            self, permit, trajectory, structure, program, guess, method, target_time, gmres,
            policy, cancel; repair; [repair];
            accept_native_mna_driven_be_with_physical_refinement_v1, accept_native_mna_driven_bdf2_with_physical_refinement_v1, NativeMnaDrivenTrajectoryPhysicalRefinementStepReceiptV1, NativeMnaDrivenTrajectoryPhysicalRefinementAdvanceV1, NativeMnaDrivenTrajectoryPhysicalRefinementErrorV1, Prework
        )
    }
}

pub fn quote_native_mna_driven_trajectory_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_DRIVEN_TRAJECTORY_METADATA_SHELL_BYTES_V1,
    )
}

pub fn create_native_mna_driven_trajectory_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaDrivenTrajectoryPermitV1), E> {
    let context = create_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVEN_TRAJECTORY_METADATA_SHELL_BYTES_V1,
    )?;
    let driven = NativeMnaDrivenPermitV1 {
        transient: NativeMnaTransientPermitV1 {
            nonlinear: NativeMnaNonlinearPermitV1 {
                context: Arc::clone(&context.inner),
            },
            next_lineage: 1,
        },
        pwl: NativeMnaDrivePwlPermitV1 {
            context: Arc::clone(&context.inner),
        },
    };
    Ok((context, NativeMnaDrivenTrajectoryPermitV1 { driven }))
}

pub fn quote_native_mna_driven_trajectory_physical_refinement_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_DRIVEN_TRAJECTORY_PHYSICAL_REFINEMENT_METADATA_SHELL_BYTES_V1,
    )
}

pub fn create_native_mna_driven_trajectory_physical_refinement_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<
    (
        ResourceContextV1,
        NativeMnaDrivenTrajectoryPermitV1,
        NativeMnaPhysicalRefinementPermitV1,
    ),
    E,
> {
    let context = create_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVEN_TRAJECTORY_PHYSICAL_REFINEMENT_METADATA_SHELL_BYTES_V1,
    )?;
    let driven = NativeMnaDrivenPermitV1 {
        transient: NativeMnaTransientPermitV1 {
            nonlinear: NativeMnaNonlinearPermitV1 {
                context: Arc::clone(&context.inner),
            },
            next_lineage: 1,
        },
        pwl: NativeMnaDrivePwlPermitV1 {
            context: Arc::clone(&context.inner),
        },
    };
    let repair = NativeMnaPhysicalRefinementPermitV1 {
        context: Arc::clone(&context.inner),
    };
    Ok((
        context,
        NativeMnaDrivenTrajectoryPermitV1 { driven },
        repair,
    ))
}

/// Dedicated schedule authority, with exactly the genuine rolling permit.
pub struct NativeMnaDrivenScheduledPermitV1 {
    trajectory: NativeMnaDrivenTrajectoryPermitV1,
}
impl std::fmt::Debug for NativeMnaDrivenScheduledPermitV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaDrivenScheduledPermitV1")
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDrivenScheduleDescriptorV1 {
    pub schema_version: u64,
    pub owner_ids: [ResourceOwnerIdV1; 2],
    pub capacity_bytes: [u64; 2],
    pub count: u64,
    pub first_time_bits: u64,
    pub last_time_bits: u64,
}

/// Immutable structural plan; no model or numerical validity claim.
pub struct NativeMnaDrivenScheduleV1<'a, 'j> {
    origin_job: &'j JobBudgetV1,
    times: &'a PinnedF64V1<'j>,
    methods: &'a PinnedU64V1<'j>,
    descriptor: NativeMnaDrivenScheduleDescriptorV1,
}
impl NativeMnaDrivenScheduleV1<'_, '_> {
    pub fn descriptor(&self) -> NativeMnaDrivenScheduleDescriptorV1 {
        self.descriptor
    }
    pub fn times(&self) -> &[f64] {
        self.times.as_slice()
    }
    pub fn methods(&self) -> &[u64] {
        self.methods.as_slice()
    }
}
impl std::fmt::Debug for NativeMnaDrivenScheduleV1<'_, '_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaDrivenScheduleV1")
            .field("descriptor", &self.descriptor)
            .finish_non_exhaustive()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDrivenScheduleBindReceiptV1 {
    pub descriptor: NativeMnaDrivenScheduleDescriptorV1,
    pub metadata_work: WorkPrepayReceiptV1,
    pub scan_work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDrivenScheduleStageV1 {
    Entry,
    Bind,
    Metadata,
    Scan,
    Select,
    Seal,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDrivenScheduleOperandV1 {
    Times,
    Methods,
    Schedule,
    Current,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDrivenScheduleCodeV1 {
    ForeignContext,
    WrongJob,
    Empty,
    LengthMismatch,
    NonFinite,
    NotIncreasing,
    InvalidMethodTag,
    InvalidMethodPhase,
    EventTimeMismatch,
}
#[derive(Debug, PartialEq)]
pub enum NativeMnaDrivenScheduleCauseV1 {
    Ledger {
        error: E,
    },
    WrongPermitContext,
    Input {
        operand: NativeMnaDrivenScheduleOperandV1,
        code: NativeMnaDrivenScheduleCodeV1,
    },
    Invariant,
}
#[derive(Debug, PartialEq)]
pub struct NativeMnaDrivenScheduleErrorV1 {
    pub stage: NativeMnaDrivenScheduleStageV1,
    pub cause: NativeMnaDrivenScheduleCauseV1,
    pub ordinal: Option<u64>,
    pub target_time_bits: Option<u64>,
    pub method_tag: Option<u64>,
    pub metadata_work: Option<WorkPrepayReceiptV1>,
    pub active_work: Option<WorkPrepayReceiptV1>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDrivenScheduleSelectionReceiptV1 {
    pub owner_ids: [ResourceOwnerIdV1; 2],
    pub ordinal: u64,
    pub target_time_bits: u64,
    pub method_tag: u64,
    pub work: WorkPrepayReceiptV1,
}
#[derive(Debug)]
pub struct NativeMnaDrivenScheduledTrajectoryV1<'p, 'a, 'j> {
    schedule: &'p NativeMnaDrivenScheduleV1<'a, 'j>,
    trajectory: NativeMnaDrivenTrajectoryV1<'j>,
}
impl<'j> NativeMnaDrivenScheduledTrajectoryV1<'_, '_, 'j> {
    pub fn current_descriptor(&self) -> NativeMnaDrivenAcceptedStateDescriptorV1 {
        self.trajectory.current_descriptor()
    }
    pub fn older_descriptor(&self) -> Option<NativeMnaDrivenAcceptedStateDescriptorV1> {
        self.trajectory.older_descriptor()
    }
    pub fn current_values(&self) -> &PinnedF64V1<'j> {
        self.trajectory.current_values()
    }
    pub fn older_values(&self) -> Option<&PinnedF64V1<'j>> {
        self.trajectory.older_values()
    }
    pub fn current_as_slice(&self) -> &[f64] {
        self.trajectory.current_as_slice()
    }
    pub fn older_as_slice(&self) -> Option<&[f64]> {
        self.trajectory.older_as_slice()
    }
    pub fn schedule_descriptor(&self) -> NativeMnaDrivenScheduleDescriptorV1 {
        self.schedule.descriptor()
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaDrivenScheduledInitialReceiptV1 {
    pub selection: NativeMnaDrivenScheduleSelectionReceiptV1,
    pub acceptance: NativeMnaDrivenAcceptanceReceiptV1,
}
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenScheduledPullV1<'j> {
    Advanced {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        advance: NativeMnaDrivenTrajectoryAdvanceV1<'j>,
    },
    Finished {
        last_step_index: u64,
    },
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenScheduledTrajectoryErrorV1 {
    Schedule {
        error: NativeMnaDrivenScheduleErrorV1,
    },
    Initial {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        error: NativeMnaDrivenAcceptanceErrorV1,
    },
    Advance {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        error: NativeMnaDrivenTrajectoryErrorV1,
    },
}
impl From<NativeMnaDrivenScheduleErrorV1> for NativeMnaDrivenScheduledTrajectoryErrorV1 {
    fn from(error: NativeMnaDrivenScheduleErrorV1) -> Self {
        Self::Schedule { error }
    }
}

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenScheduledPhysicalRefinementPullV1<'j> {
    Advanced {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        advance: NativeMnaDrivenTrajectoryPhysicalRefinementAdvanceV1<'j>,
    },
    Finished {
        last_step_index: u64,
    },
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenScheduledPhysicalRefinementErrorV1 {
    Schedule {
        error: NativeMnaDrivenScheduleErrorV1,
    },
    Advance {
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        error: NativeMnaDrivenTrajectoryPhysicalRefinementErrorV1,
    },
}
impl From<NativeMnaDrivenScheduleErrorV1> for NativeMnaDrivenScheduledPhysicalRefinementErrorV1 {
    fn from(error: NativeMnaDrivenScheduleErrorV1) -> Self {
        Self::Schedule { error }
    }
}

// Identical selection and infallible return for both public pull lanes.
// There is no second cursor position or solver call.
macro_rules! driven_scheduled_pull {
    ($self:ident, $permit:ident, $cursor:ident, $structure:ident, $program:ident,
     $guess:ident, $gmres:ident, $policy:ident, $cancel:ident;
     $authority:expr; [$($repair:ident)?]; $advance:ident, $pull:ident, $error:ident) => {{
        let Some(ordinal) = $self.scheduled_next($permit, $cursor, $authority, $cancel)? else {
            return Ok($pull::Finished {
                last_step_index: $cursor.trajectory.current.state.descriptor.step_index,
            });
        };
        let selection = $self.schedule_select($cursor.schedule, ordinal, $cancel)?;
        let method = match selection.method_tag {
            1 => NativeMnaDrivenTrajectoryMethodV1::BackwardEuler,
            2 => NativeMnaDrivenTrajectoryMethodV1::Bdf2,
            _ => {
                return Err(ScheduleProgress {
                    ordinal: Some(ordinal),
                    target_time_bits: Some(selection.target_time_bits),
                    method_tag: Some(selection.method_tag),
                    metadata_work: None,
                }
                .fail(SS::Select, SC::Invariant, Some(selection.work))
                .into());
            }
        };
        let advance = $self
            .$advance(
                &mut $permit.trajectory,
                $($repair,)?
                &mut $cursor.trajectory,
                $structure,
                $program,
                $guess,
                method,
                f64::from_bits(selection.target_time_bits),
                $gmres,
                $policy,
                $cancel,
            )
            .map_err(|error| $error::Advance {
                selection,
                error,
            })?;
        // The actual lower commit is complete; move the genuine retired
        // owner and receipt directly to the caller without any further work.
        Ok($pull::Advanced { selection, advance })
        }};
}

use NativeMnaDrivenScheduleCauseV1 as SC;
use NativeMnaDrivenScheduleCodeV1 as SCode;
use NativeMnaDrivenScheduleOperandV1 as SO;
use NativeMnaDrivenScheduleStageV1 as SS;
type SR<T> = Result<T, NativeMnaDrivenScheduleErrorV1>;

#[derive(Clone, Copy, Default)]
struct ScheduleProgress {
    ordinal: Option<u64>,
    target_time_bits: Option<u64>,
    method_tag: Option<u64>,
    metadata_work: Option<WorkPrepayReceiptV1>,
}
impl ScheduleProgress {
    fn fail(
        self,
        stage: SS,
        cause: SC,
        active_work: Option<WorkPrepayReceiptV1>,
    ) -> NativeMnaDrivenScheduleErrorV1 {
        NativeMnaDrivenScheduleErrorV1 {
            stage,
            cause,
            ordinal: self.ordinal,
            target_time_bits: self.target_time_bits,
            method_tag: self.method_tag,
            metadata_work: self.metadata_work,
            active_work,
        }
    }
}
fn schedule_binding_error(operand: SO, error: SourceBindingError) -> SC {
    match error {
        SourceBindingError::ForeignContext => SC::Input {
            operand,
            code: SCode::ForeignContext,
        },
        SourceBindingError::WrongJob => SC::Input {
            operand,
            code: SCode::WrongJob,
        },
        SourceBindingError::Ledger(error) => SC::Ledger { error },
    }
}
fn schedule_validate_pair(
    progress: ScheduleProgress,
    prior: Option<f64>,
    stage: SS,
    work: WorkPrepayReceiptV1,
) -> SR<()> {
    let bad = |operand, code| progress.fail(stage, SC::Input { operand, code }, Some(work));
    let target = f64::from_bits(
        progress
            .target_time_bits
            .ok_or_else(|| progress.fail(stage, SC::Invariant, Some(work)))?,
    );
    if !target.is_finite() {
        return Err(bad(SO::Times, SCode::NonFinite));
    }
    if prior.is_some_and(|p| target <= p) {
        return Err(bad(SO::Times, SCode::NotIncreasing));
    }
    let tag = progress
        .method_tag
        .ok_or_else(|| progress.fail(stage, SC::Invariant, Some(work)))?;
    let index = progress
        .ordinal
        .ok_or_else(|| progress.fail(stage, SC::Invariant, Some(work)))?;
    if !matches!(tag, 0..=2) {
        return Err(bad(SO::Methods, SCode::InvalidMethodTag));
    }
    if (index == 0 && tag != 0) || (index == 1 && tag != 1) || (index > 1 && tag == 0) {
        return Err(bad(SO::Methods, SCode::InvalidMethodPhase));
    }
    Ok(())
}

// One actual bounded pair action. Cancellation after authorization
// permits that actual paired read only, then returns the spent raw prefix.
fn schedule_read_pair(
    times: &PinnedF64V1<'_>,
    methods: &PinnedU64V1<'_>,
    ordinal: u64,
    stage: SS,
    metadata_work: Option<WorkPrepayReceiptV1>,
    meter: &mut WorkPrepayV1<'_, '_>,
    cancel: &AtomicBool,
) -> SR<ScheduleProgress> {
    let mut p = ScheduleProgress {
        ordinal: Some(ordinal),
        metadata_work,
        ..ScheduleProgress::default()
    };
    let index = usize::try_from(ordinal)
        .map_err(|_| p.fail(stage, SC::Invariant, Some(meter.receipt())))?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaScheduleBeforePair {
        stage,
        ordinal,
        work: meter.receipt(),
    });
    meter
        .charge(16)
        .map_err(|error| p.fail(stage, SC::Ledger { error }, Some(meter.receipt())))?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaScheduleAfterAuthorization {
        stage,
        ordinal,
        work: meter.receipt(),
    });
    let target = *times
        .as_slice()
        .get(index)
        .ok_or_else(|| p.fail(stage, SC::Invariant, Some(meter.receipt())))?;
    p.target_time_bits = Some(target.to_bits());
    let tag = *methods
        .as_slice()
        .get(index)
        .ok_or_else(|| p.fail(stage, SC::Invariant, Some(meter.receipt())))?;
    p.method_tag = Some(tag);
    check_cancel(cancel)
        .map_err(|error| p.fail(stage, SC::Ledger { error }, Some(meter.receipt())))?;
    Ok(p)
}
fn schedule_seal(
    stage: SS,
    progress: ScheduleProgress,
    meter: WorkPrepayV1<'_, '_>,
) -> SR<WorkPrepayReceiptV1> {
    let work = meter.receipt();
    #[cfg(test)]
    checkpoint(TestPoint::MnaScheduleBeforeSeal { stage });
    let _ = stage;
    meter
        .seal()
        .map_err(|error| progress.fail(SS::Seal, SC::Ledger { error }, Some(work)))
}

impl JobBudgetV1 {
    fn schedule_entry<'s>(
        &'s self,
        permit: &NativeMnaDrivenScheduledPermitV1,
        cancel: &AtomicBool,
    ) -> SR<MutexGuard<'s, LedgerState>> {
        let p = ScheduleProgress::default();
        let entry = |error| p.fail(SS::Entry, SC::Ledger { error }, None);
        let guard = self.ctx.admission(cancel).map_err(entry)?;
        guard.job(self.key).map_err(entry)?;
        if !Arc::ptr_eq(
            &self.ctx,
            &permit.trajectory.driven.transient.nonlinear.context,
        ) {
            return Err(p.fail(SS::Entry, SC::WrongPermitContext, None));
        }
        Ok(guard)
    }
    fn schedule_origin(&self, job: &JobBudgetV1, operand: SO) -> SR<()> {
        let bad =
            |code| ScheduleProgress::default().fail(SS::Bind, SC::Input { operand, code }, None);
        if !Arc::ptr_eq(&self.ctx, &job.ctx) {
            return Err(bad(SCode::ForeignContext));
        }
        if self.key != job.key || !std::ptr::eq(self, job) {
            return Err(bad(SCode::WrongJob));
        }
        Ok(())
    }
    fn schedule_bind_pins(
        &self,
        times: &PinnedF64V1<'_>,
        methods: &PinnedU64V1<'_>,
        guard: &mut LedgerState,
    ) -> SR<(usize, usize)> {
        let p = ScheduleProgress::default();
        let t = self
            .bind_source(guard, times.job, times.key, &times.owner.inner)
            .map_err(|e| p.fail(SS::Bind, schedule_binding_error(SO::Times, e), None))?;
        let m = self
            .bind_source(guard, methods.job, methods.key, &methods.owner.inner)
            .map_err(|e| p.fail(SS::Bind, schedule_binding_error(SO::Methods, e), None))?;
        Ok((t.len(), m.len()))
    }
    pub fn bind_native_mna_driven_schedule_v1<'a, 'j>(
        &'j self,
        permit: &NativeMnaDrivenScheduledPermitV1,
        times: &'a PinnedF64V1<'j>,
        methods: &'a PinnedU64V1<'j>,
        cancel: &AtomicBool,
    ) -> SR<(
        NativeMnaDrivenScheduleV1<'a, 'j>,
        NativeMnaDrivenScheduleBindReceiptV1,
    )> {
        self.bind_driven_schedule_profile::<false>(permit, times, methods, cancel)
    }
    fn bind_driven_schedule_profile<'a, 'j, const TIMED: bool>(
        &'j self,
        permit: &NativeMnaDrivenScheduledPermitV1,
        times: &'a PinnedF64V1<'j>,
        methods: &'a PinnedU64V1<'j>,
        cancel: &AtomicBool,
    ) -> SR<(
        NativeMnaDrivenScheduleV1<'a, 'j>,
        NativeMnaDrivenScheduleBindReceiptV1,
    )> {
        let mut guard = self.schedule_entry(permit, cancel)?;
        let (nt, nm) = self.schedule_bind_pins(times, methods, &mut guard)?;
        drop(guard);
        let p = ScheduleProgress::default();
        let bad = |operand, code| p.fail(SS::Metadata, SC::Input { operand, code }, None);
        if nt == 0 {
            return Err(bad(SO::Times, SCode::Empty));
        }
        if nt != nm {
            return Err(bad(SO::Methods, SCode::LengthMismatch));
        }
        let count = u64::try_from(nt).map_err(|_| p.fail(SS::Metadata, SC::Invariant, None))?;
        let mut metadata = WorkPrepayV1::with_ceiling(self, cancel, 64);
        metadata.charge(64).map_err(|error| {
            p.fail(SS::Metadata, SC::Ledger { error }, Some(metadata.receipt()))
        })?;
        let owner_ids = [times.owner_id(), methods.owner_id()];
        let capacity_bytes = [times.capacity_bytes(), methods.capacity_bytes()];
        let work = metadata.receipt();
        let metadata_work = metadata
            .seal()
            .map_err(|error| p.fail(SS::Seal, SC::Ledger { error }, Some(work)))?;
        let mut scan = WorkPrepayV1::with_ceiling(self, cancel, 16 * u128::from(count));
        let mut prior = None;
        let mut first_time_bits = None;
        let mut last = ScheduleProgress {
            metadata_work: Some(metadata_work),
            ..p
        };
        for ordinal in 0..count {
            // The timed profile uses the preceding already-paid raw pair;
            // the ordinary profile retains its exact original validation.
            let preceding = if TIMED {
                last.target_time_bits.zip(last.method_tag)
            } else {
                None
            };
            last = schedule_read_pair(
                times,
                methods,
                ordinal,
                SS::Scan,
                Some(metadata_work),
                &mut scan,
                cancel,
            )?;
            if TIMED {
                timed_event_schedule::validate_timed_pair(
                    last,
                    preceding,
                    SS::Scan,
                    scan.receipt(),
                )?;
            } else {
                schedule_validate_pair(last, prior, SS::Scan, scan.receipt())?;
            }
            if ordinal == 0 {
                first_time_bits = last.target_time_bits;
            }
            prior = last.target_time_bits.map(f64::from_bits);
        }
        let first_time_bits = first_time_bits
            .ok_or_else(|| last.fail(SS::Scan, SC::Invariant, Some(scan.receipt())))?;
        let last_time_bits = last
            .target_time_bits
            .ok_or_else(|| last.fail(SS::Scan, SC::Invariant, Some(scan.receipt())))?;
        let scan_work = schedule_seal(SS::Scan, last, scan)?;
        let descriptor = NativeMnaDrivenScheduleDescriptorV1 {
            schema_version: if TIMED { 2 } else { 1 },
            owner_ids,
            capacity_bytes,
            count,
            first_time_bits,
            last_time_bits,
        };
        Ok((
            NativeMnaDrivenScheduleV1 {
                origin_job: self,
                times,
                methods,
                descriptor,
            },
            NativeMnaDrivenScheduleBindReceiptV1 {
                descriptor,
                metadata_work,
                scan_work,
            },
        ))
    }
    fn authenticate_schedule(
        &self,
        schedule: &NativeMnaDrivenScheduleV1<'_, '_>,
        guard: &mut LedgerState,
    ) -> SR<()> {
        self.authenticate_schedule_profile::<false>(schedule, guard)
    }
    fn authenticate_schedule_profile<const TIMED: bool>(
        &self,
        schedule: &NativeMnaDrivenScheduleV1<'_, '_>,
        guard: &mut LedgerState,
    ) -> SR<()> {
        self.schedule_origin(schedule.origin_job, SO::Schedule)?;
        let (nt, nm) = self.schedule_bind_pins(schedule.times, schedule.methods, guard)?;
        let d = &schedule.descriptor;
        if d.schema_version != if TIMED { 2 } else { 1 }
            || d.count == 0
            || nt as u128 != u128::from(d.count)
            || nt != nm
            || d.owner_ids != [schedule.times.owner_id(), schedule.methods.owner_id()]
            || d.capacity_bytes
                != [
                    schedule.times.capacity_bytes(),
                    schedule.methods.capacity_bytes(),
                ]
        {
            return Err(ScheduleProgress::default().fail(SS::Bind, SC::Invariant, None));
        }
        Ok(())
    }
    fn schedule_select(
        &self,
        schedule: &NativeMnaDrivenScheduleV1<'_, '_>,
        ordinal: u64,
        cancel: &AtomicBool,
    ) -> SR<NativeMnaDrivenScheduleSelectionReceiptV1> {
        self.schedule_select_profile::<false>(schedule, ordinal, None, cancel)
    }
    fn schedule_select_profile<const TIMED: bool>(
        &self,
        schedule: &NativeMnaDrivenScheduleV1<'_, '_>,
        ordinal: u64,
        preceding: Option<(u64, u64)>,
        cancel: &AtomicBool,
    ) -> SR<NativeMnaDrivenScheduleSelectionReceiptV1> {
        let mut meter = WorkPrepayV1::with_ceiling(self, cancel, 16);
        let p = schedule_read_pair(
            schedule.times,
            schedule.methods,
            ordinal,
            SS::Select,
            None,
            &mut meter,
            cancel,
        )?;
        if TIMED {
            timed_event_schedule::validate_timed_pair(p, preceding, SS::Select, meter.receipt())?;
        } else {
            schedule_validate_pair(p, None, SS::Select, meter.receipt())?;
        }
        let target_time_bits = p
            .target_time_bits
            .ok_or_else(|| p.fail(SS::Select, SC::Invariant, Some(meter.receipt())))?;
        let method_tag = p
            .method_tag
            .ok_or_else(|| p.fail(SS::Select, SC::Invariant, Some(meter.receipt())))?;
        if (ordinal == 0 && target_time_bits != schedule.descriptor.first_time_bits)
            || (ordinal == schedule.descriptor.count - 1
                && target_time_bits != schedule.descriptor.last_time_bits)
        {
            return Err(p.fail(SS::Select, SC::Invariant, Some(meter.receipt())));
        }
        let work = schedule_seal(SS::Select, p, meter)?;
        Ok(NativeMnaDrivenScheduleSelectionReceiptV1 {
            owner_ids: schedule.descriptor.owner_ids,
            ordinal,
            target_time_bits,
            method_tag,
            work,
        })
    }
    #[allow(clippy::too_many_arguments)]
    pub fn start_native_mna_driven_scheduled_trajectory_v1<'p, 'a, 'j>(
        &'j self,
        permit: &mut NativeMnaDrivenScheduledPermitV1,
        schedule: &'p NativeMnaDrivenScheduleV1<'a, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<
        (
            NativeMnaDrivenScheduledTrajectoryV1<'p, 'a, 'j>,
            NativeMnaDrivenScheduledInitialReceiptV1,
        ),
        NativeMnaDrivenScheduledTrajectoryErrorV1,
    > {
        let mut guard = self.schedule_entry(permit, cancel)?;
        self.authenticate_schedule(schedule, &mut guard)?;
        drop(guard);
        let selection = self.schedule_select(schedule, 0, cancel)?;
        let (trajectory, acceptance) = self
            .start_native_mna_driven_trajectory_v1(
                &mut permit.trajectory,
                structure,
                guess,
                program,
                f64::from_bits(selection.target_time_bits),
                gmres,
                policy,
                cancel,
            )
            .map_err(|error| NativeMnaDrivenScheduledTrajectoryErrorV1::Initial {
                selection,
                error,
            })?;
        Ok((
            NativeMnaDrivenScheduledTrajectoryV1 {
                schedule,
                trajectory,
            },
            NativeMnaDrivenScheduledInitialReceiptV1 {
                selection,
                acceptance,
            },
        ))
    }

    // The actual accepted descriptor is the only mutable position; no time
    // or ordinal cache exists in the schedule-run wrapper. A Done operation
    // genuinely authenticates the live current pin without reading numbers.
    fn scheduled_next<A: RepairBindAuthority>(
        &self,
        permit: &NativeMnaDrivenScheduledPermitV1,
        cursor: &NativeMnaDrivenScheduledTrajectoryV1<'_, '_, '_>,
        authority: A,
        cancel: &AtomicBool,
    ) -> SR<Option<u64>> {
        let mut guard = self.schedule_entry(permit, cancel)?;
        if A::ACTIVE && !authority.local(&self.ctx) {
            return Err(ScheduleProgress::default().fail(SS::Entry, SC::WrongPermitContext, None));
        }
        self.authenticate_schedule(cursor.schedule, &mut guard)?;
        let token = &cursor.trajectory.current.state;
        self.schedule_origin(token.origin_job, SO::Current)?;
        let d = &token.descriptor;
        let x = &token.x;
        let p = ScheduleProgress::default();
        let invariant = || p.fail(SS::Bind, SC::Invariant, None);
        if !std::ptr::eq(x.job, token.origin_job)
            || d.lineage_id == 0
            || d.lineage_id >= permit.trajectory.driven.transient.next_lineage
            || d.step_index >= cursor.schedule.descriptor.count
            || !f64::from_bits(d.time_bits).is_finite()
            || d.x_owner_id != x.owner_id()
            || d.capacity_bytes != x.capacity_bytes()
        {
            return Err(invariant());
        }
        let phase_ok = match cursor.trajectory.older.as_ref() {
            None => {
                d.method == NativeMnaEvaluationMethodV1::Initial
                    && d.step_index == 0
                    && d.h_bits.is_none()
                    && d.predecessor_lineage_id.is_none()
            }
            Some(older) => {
                let old = &older.state.descriptor;
                let method_ok = match d.method {
                    NativeMnaEvaluationMethodV1::BackwardEuler => d.step_index >= 1,
                    NativeMnaEvaluationMethodV1::Bdf2 => d.step_index >= 2,
                    _ => false,
                };
                method_ok
                    && d.h_bits.is_some_and(|bits| {
                        f64::from_bits(bits).is_finite() && f64::from_bits(bits) > 0.
                    })
                    && old.step_index.checked_add(1) == Some(d.step_index)
                    && d.predecessor_lineage_id == Some(old.lineage_id)
                    && old.lineage_id < d.lineage_id
            }
        };
        if !phase_ok {
            return Err(invariant());
        }
        let next = d.step_index.checked_add(1).ok_or_else(invariant)?;
        if next == cursor.schedule.descriptor.count {
            let values = self
                .bind_source(&mut guard, x.job, x.key, &x.owner.inner)
                .map_err(|e| p.fail(SS::Bind, schedule_binding_error(SO::Current, e), None))?;
            if values.len() as u128 != u128::from(d.source.unknowns)
                || d.time_bits != cursor.schedule.descriptor.last_time_bits
            {
                return Err(invariant());
            }
            return Ok(None);
        }
        Ok(Some(next))
    }
    #[allow(clippy::too_many_arguments)]
    pub fn pull_native_mna_driven_scheduled_trajectory_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenScheduledPermitV1,
        cursor: &mut NativeMnaDrivenScheduledTrajectoryV1<'_, '_, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<NativeMnaDrivenScheduledPullV1<'j>, NativeMnaDrivenScheduledTrajectoryErrorV1> {
        driven_scheduled_pull!(
            self, permit, cursor, structure, program, guess, gmres, policy, cancel;
            NoRepairAuthority; []; advance_native_mna_driven_trajectory_v1, NativeMnaDrivenScheduledPullV1, NativeMnaDrivenScheduledTrajectoryErrorV1
        )
    }

    /// Select one genuine endpoint and explicitly permit its physical refinement.
    #[allow(clippy::too_many_arguments)]
    pub fn pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenScheduledPermitV1,
        repair: &NativeMnaPhysicalRefinementPermitV1,
        cursor: &mut NativeMnaDrivenScheduledTrajectoryV1<'_, '_, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<
        NativeMnaDrivenScheduledPhysicalRefinementPullV1<'j>,
        NativeMnaDrivenScheduledPhysicalRefinementErrorV1,
    > {
        driven_scheduled_pull!(
            self, permit, cursor, structure, program, guess, gmres, policy, cancel;
            repair; [repair]; advance_native_mna_driven_trajectory_with_physical_refinement_v1, NativeMnaDrivenScheduledPhysicalRefinementPullV1, NativeMnaDrivenScheduledPhysicalRefinementErrorV1
        )
    }
}
pub fn quote_native_mna_driven_scheduled_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_driven_scheduled_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1), E> {
    create_scheduled_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_SHELL_BYTES_V1,
    )
}
pub fn quote_native_mna_driven_scheduled_physical_refinement_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_DRIVEN_SCHEDULED_PHYSICAL_REFINEMENT_METADATA_SHELL_BYTES_V1,
    )
}

pub fn create_native_mna_driven_scheduled_physical_refinement_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<
    (
        ResourceContextV1,
        NativeMnaDrivenScheduledPermitV1,
        NativeMnaPhysicalRefinementPermitV1,
    ),
    E,
> {
    let (context, permit) = create_scheduled_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVEN_SCHEDULED_PHYSICAL_REFINEMENT_METADATA_SHELL_BYTES_V1,
    )?;
    let repair = NativeMnaPhysicalRefinementPermitV1 {
        context: Arc::clone(&context.inner),
    };
    Ok((context, permit, repair))
}
pub(crate) fn create_native_physics_scheduled_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1), E> {
    create_scheduled_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_PHYSICS_METADATA_SHELL_BYTES_V1,
    )
}
pub(crate) fn create_native_physics_text_scheduled_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1), E> {
    create_scheduled_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_PHYSICS_TEXT_METADATA_SHELL_BYTES_V1,
    )
}
pub(crate) fn create_native_physics_observation_scheduled_context_v2(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1), E> {
    create_scheduled_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_PHYSICS_OBSERVATION_METADATA_SHELL_BYTES_V2,
    )
}
pub(crate) fn create_native_physics_text_observation_scheduled_context_v2(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1), E> {
    create_scheduled_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_PHYSICS_TEXT_OBSERVATION_METADATA_SHELL_BYTES_V2,
    )
}
pub(crate) fn create_native_physics_refined_observation_scheduled_context_v3(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
    shell: u64,
) -> Result<
    (
        ResourceContextV1,
        NativeMnaDrivenScheduledPermitV1,
        NativeMnaPhysicalRefinementPermitV1,
    ),
    E,
> {
    let (context, permit) = create_scheduled_context_with_shell(request, slots, cancel, shell)?;
    let repair = NativeMnaPhysicalRefinementPermitV1 {
        context: Arc::clone(&context.inner),
    };
    Ok((context, permit, repair))
}

fn create_scheduled_context_with_shell(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
    shell: u64,
) -> Result<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1), E> {
    let context = create_context_with_shell(request, slots, cancel, shell)?;
    let driven = NativeMnaDrivenPermitV1 {
        transient: NativeMnaTransientPermitV1 {
            nonlinear: NativeMnaNonlinearPermitV1 {
                context: Arc::clone(&context.inner),
            },
            next_lineage: 1,
        },
        pwl: NativeMnaDrivePwlPermitV1 {
            context: Arc::clone(&context.inner),
        },
    };
    Ok((
        context,
        NativeMnaDrivenScheduledPermitV1 {
            trajectory: NativeMnaDrivenTrajectoryPermitV1 { driven },
        },
    ))
}

pub fn quote_native_mna_driven_event_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_DRIVEN_EVENT_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_driven_event_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaDrivenEventPermitV1), E> {
    let context = create_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVEN_EVENT_METADATA_SHELL_BYTES_V1,
    )?;
    let driven = NativeMnaDrivenPermitV1 {
        transient: NativeMnaTransientPermitV1 {
            nonlinear: NativeMnaNonlinearPermitV1 {
                context: Arc::clone(&context.inner),
            },
            next_lineage: 1,
        },
        pwl: NativeMnaDrivePwlPermitV1 {
            context: Arc::clone(&context.inner),
        },
    };
    Ok((context, NativeMnaDrivenEventPermitV1 { driven }))
}

pub fn quote_native_mna_driven_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(request, slots, NATIVE_MNA_DRIVEN_METADATA_SHELL_BYTES_V1)
}
pub fn create_native_mna_driven_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaDrivenPermitV1), E> {
    let context = create_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVEN_METADATA_SHELL_BYTES_V1,
    )?;
    let permit = NativeMnaDrivenPermitV1 {
        transient: NativeMnaTransientPermitV1 {
            nonlinear: NativeMnaNonlinearPermitV1 {
                context: Arc::clone(&context.inner),
            },
            next_lineage: 1,
        },
        pwl: NativeMnaDrivePwlPermitV1 {
            context: Arc::clone(&context.inner),
        },
    };
    Ok((context, permit))
}

pub fn quote_native_mna_driven_physical_refinement_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_DRIVEN_PHYSICAL_REFINEMENT_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_driven_physical_refinement_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<
    (
        ResourceContextV1,
        NativeMnaDrivenPermitV1,
        NativeMnaPhysicalRefinementPermitV1,
    ),
    E,
> {
    let context = create_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVEN_PHYSICAL_REFINEMENT_METADATA_SHELL_BYTES_V1,
    )?;
    let driven = NativeMnaDrivenPermitV1 {
        transient: NativeMnaTransientPermitV1 {
            nonlinear: NativeMnaNonlinearPermitV1 {
                context: Arc::clone(&context.inner),
            },
            next_lineage: 1,
        },
        pwl: NativeMnaDrivePwlPermitV1 {
            context: Arc::clone(&context.inner),
        },
    };
    let repair = NativeMnaPhysicalRefinementPermitV1 {
        context: Arc::clone(&context.inner),
    };
    Ok((context, driven, repair))
}
pub fn quote_native_mna_transient_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(request, slots, NATIVE_MNA_TRANSIENT_METADATA_SHELL_BYTES_V1)
}
pub fn create_native_mna_transient_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaTransientPermitV1), E> {
    let context = create_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_TRANSIENT_METADATA_SHELL_BYTES_V1,
    )?;
    let permit = NativeMnaTransientPermitV1 {
        nonlinear: NativeMnaNonlinearPermitV1 {
            context: Arc::clone(&context.inner),
        },
        next_lineage: 1,
    };
    Ok((context, permit))
}

// Actual dedicated controller shell. Each phase includes retained state,
// only its actual simultaneous core role, and real sequential cleanup.
const NONLINEAR_COMMON: usize = size_of::<NonlinearProgress>()
    + size_of::<Current>()
    + size_of::<NativeMnaEvaluationModeV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>()
    + size_of::<GmresPolicyV1>()
    + size_of::<NativeMnaEvaluationDescriptorV1>()
    + size_of::<NativeMnaInitialCheckReceiptV1>()
    + size_of::<&mut NativeMnaNonlinearPermitV1>()
    + size_of::<&NativeMnaEvaluationV1>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + size_of::<[usize; 16]>();
// WorkPrepay's real refill/charge/seal subframes. NonlinearMeter already
// contains the actual WorkPrepay; add only its active nested role, including
// copied jobs, receipt/error temporaries and checked ledger scalar operands
// (same explicit sizing as the shared work_prepay.rs role).
const NONLINEAR_METER_BASE: usize = size_of::<NonlinearMeter>();
const NONLINEAR_METER_LOCK: usize = size_of::<ContextInner>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<JobEntry>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<WorkPrepayReceiptV1>()
    + 2 * size_of::<E>()
    + size_of::<[u128; 12]>()
    + size_of::<[usize; 16]>();
const NONLINEAR_METER_ACTIVE: usize = NONLINEAR_METER_BASE + NONLINEAR_METER_LOCK;
// Paid local scheduling arithmetic and true meter release are disjoint
// subphases. Actual policy copies / previously computed counters survive
// until seal; domain error forms only when the lower call has returned.
const NONLINEAR_VALIDATE_LOCALS: usize = size_of::<NativeMnaNonlinearPolicyV1>()
    + size_of::<GmresPolicyV1>()
    + size_of::<[(NativeMnaNonlinearInputOperandV1, f64, bool); 4]>()
    + size_of::<u64>()
    + size_of::<u128>()
    + size_of::<[usize; 8]>();
const NONLINEAR_VALIDATE: usize = max_role(
    NONLINEAR_VALIDATE_LOCALS + NONLINEAR_METER_ACTIVE,
    NONLINEAR_VALIDATE_LOCALS + NONLINEAR_METER_BASE + size_of::<NativeMnaNonlinearErrorV1>(),
);
const NONLINEAR_INITIAL_ROW_STATE: usize = size_of::<NativeMnaEvaluationView>()
    + size_of::<NativeMnaSourceDescriptorV1>()
    + size_of::<NativeMnaCorrectionToleranceV1>()
    + size_of::<[&[f64]; 2]>()
    + size_of::<RowUnits>()
    + size_of::<NativeMnaResidualUnitV1>()
    + size_of::<[f64; 2]>()
    + size_of::<bool>()
    + size_of::<[usize; 8]>();
const NONLINEAR_INITIAL_ROW: usize = NONLINEAR_INITIAL_ROW_STATE
    + max_role(
        NONLINEAR_METER_ACTIVE,
        NONLINEAR_METER_BASE + size_of::<[f64; 4]>() + size_of::<[usize; 8]>(),
    );
const NONLINEAR_INITIAL_SEAL: usize = NONLINEAR_METER_ACTIVE
    + size_of::<NativeMnaSourceDescriptorV1>()
    + size_of::<[f64; 2]>()
    + size_of::<bool>()
    + size_of::<u128>()
    + size_of::<u64>();
const NONLINEAR_INITIAL_RETURN: usize = max_role(
    size_of::<NativeMnaInitialCheckReceiptV1>()
        + size_of::<WorkPrepayReceiptV1>()
        + size_of::<u128>(),
    NONLINEAR_INITIAL_ROW_STATE + NONLINEAR_METER_BASE + size_of::<NativeMnaNonlinearErrorV1>(),
);
const NONLINEAR_INITIAL: usize = max_role(
    NONLINEAR_INITIAL_ROW,
    max_role(NONLINEAR_INITIAL_SEAL, NONLINEAR_INITIAL_RETURN),
);
const NONLINEAR_SCHEDULE_LOCALS: usize = size_of::<NativeMnaNonlinearPolicyV1>()
    + size_of::<Option<f64>>()
    + size_of::<[u64; 4]>()
    + size_of::<u128>()
    + size_of::<[usize; 8]>();
const NONLINEAR_SCHEDULE: usize = max_role(
    NONLINEAR_SCHEDULE_LOCALS + NONLINEAR_METER_ACTIVE,
    NONLINEAR_SCHEDULE_LOCALS
        + max_role(
            size_of::<NativeMnaNonlinearErrorV1>() + NONLINEAR_METER_BASE,
            size_of::<WorkPrepayReceiptV1>() + size_of::<(u64, f64, u64)>(),
        ),
);
const NONLINEAR_DIRECTION_RETAINED: usize = size_of::<PinnedF64V1>()
    + size_of::<SolvedReceiptPrefix>()
    + size_of::<[u64; 4]>()
    + size_of::<Option<f64>>();
const NONLINEAR_CANDIDATE_RETAINED: usize = size_of::<PinnedF64V1>()
    + size_of::<NativeMnaEvaluationParts>()
    + size_of::<NativeMnaEvaluationDescriptorV1>();
// The four borrowed word slices, accumulator and descriptor survive
// through genuine row pay/refill. Interval arithmetic occurs only after
// the lower ledger call returned and the real cancellation check passed.
const NONLINEAR_DECISION_ROW_STATE: usize = 2 * size_of::<NativeMnaEvaluationView>()
    + size_of::<NativeMnaSourceDescriptorV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>()
    + size_of::<[&[f64]; 4]>()
    + size_of::<RowUnits>()
    + size_of::<NativeMnaResidualUnitV1>()
    + size_of::<MeritAccumulator>()
    + size_of::<bool>()
    + size_of::<[usize; 12]>();
const NONLINEAR_DECISION_ROW: usize = NONLINEAR_DECISION_ROW_STATE
    + max_role(
        NONLINEAR_METER_ACTIVE,
        NONLINEAR_METER_BASE + size_of::<[f64; 8]>() + size_of::<[usize; 8]>(),
    );
// Final exact classification uses the actual four unitful bound arrays
// and scales, small dyadic products/shifts and selected indices. No
// receipt has been formed and no ledger lock is held while comparing.
const NONLINEAR_DECISION_CLASSIFY: usize = NONLINEAR_METER_BASE
    + size_of::<MeritAccumulator>()
    + size_of::<NativeMnaMeritBoundsV1>()
    + size_of::<[[f64; 2]; 5]>()
    + size_of::<[u128; 4]>()
    + size_of::<[usize; 12]>()
    + size_of::<NativeMnaNonlinearDecisionOutcomeV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>();
// Complete counts and disjoint aggregate are computed before seal. The
// actual final bounds/decision/candidate ID survive that no-debit lock.
const NONLINEAR_DECISION_SEAL: usize = NONLINEAR_METER_ACTIVE
    + size_of::<NativeMnaNonlinearCountsV1>()
    + size_of::<u128>()
    + size_of::<NativeMnaMeritBoundsV1>()
    + size_of::<NativeMnaNonlinearDecisionOutcomeV1>()
    + size_of::<ResourceOwnerIdV1>()
    + size_of::<u64>()
    + size_of::<[usize; 8]>();
// The returned actual receipt (or typed mapped error) forms only after
// the relevant inner lock returned; never price it as a formed result
// simultaneously with the refill/seal frame.
const NONLINEAR_DECISION_RETURN: usize = max_role(
    size_of::<NativeMnaNonlinearDecisionReceiptV1>()
        + size_of::<NativeMnaNonlinearCountsV1>()
        + size_of::<u128>()
        + size_of::<WorkPrepayReceiptV1>(),
    NONLINEAR_DECISION_ROW_STATE + NONLINEAR_METER_BASE + size_of::<NativeMnaNonlinearErrorV1>(),
);
const NONLINEAR_DECISION: usize = max_role(
    NONLINEAR_DECISION_ROW,
    max_role(
        NONLINEAR_DECISION_CLASSIFY,
        max_role(NONLINEAR_DECISION_SEAL, NONLINEAR_DECISION_RETURN),
    ),
);
pub const NATIVE_MNA_NONLINEAR_METADATA_ROLES_V1: [usize; 9] = [
    NONLINEAR_COMMON
        + MNA_CORRECTION_METADATA_ROLES_V1[0]
        + size_of::<NativeMnaNonlinearPermitV1>(),
    NONLINEAR_COMMON + max_role(NONLINEAR_VALIDATE, NONLINEAR_INITIAL),
    NONLINEAR_COMMON
        + max_role(
            MNA_CORRECTION_METADATA_ROLES_V1[0],
            max_role(
                MNA_CORRECTION_METADATA_ROLES_V1[1],
                max_role(
                    MNA_CORRECTION_METADATA_ROLES_V1[2],
                    max_role(
                        MNA_CORRECTION_METADATA_ROLES_V1[3],
                        MNA_CORRECTION_METADATA_ROLES_V1[4],
                    ),
                ),
            ),
        ),
    NONLINEAR_COMMON + NONLINEAR_DIRECTION_RETAINED + NONLINEAR_SCHEDULE,
    // D3b application role already prices actual prefix and borrowed δ.
    NONLINEAR_COMMON + MNA_CORRECTION_METADATA_ROLES_V1[5] + size_of::<[u64; 4]>(),
    NONLINEAR_COMMON
        + NONLINEAR_DIRECTION_RETAINED
        + size_of::<PinnedF64V1>()
        + max_role(
            max4(MNA_EVALUATION_METADATA_ROLES_V1),
            max_role(
                size_of::<NativeMnaModeEvaluationErrorV1>()
                    + size_of::<NativeMnaNonlinearErrorV1>()
                    + size_of::<ContextInner>()
                    + NORMAL_PIN_CLEANUP,
                size_of::<NativeMnaEvaluationParts>()
                    + size_of::<NativeMnaEvaluationView>()
                    + size_of::<NativeMnaEvaluationReceiptV1>()
                    + size_of::<NativeMnaEvaluationDescriptorV1>()
                    + size_of::<NativeMnaNonlinearWorkV1>()
                    + size_of::<[u128; 2]>(),
            ),
        ),
    NONLINEAR_COMMON
        + NONLINEAR_DIRECTION_RETAINED
        + NONLINEAR_CANDIDATE_RETAINED
        + max_role(
            NONLINEAR_DECISION,
            2 * size_of::<NativeMnaEvaluationView>()
                + max_role(SAME_EQUATION_CHECK, size_of::<NativeMnaNonlinearErrorV1>()),
        ),
    // A mapped terminal error and final successful receipt never coexist.
    // Private states/delta/candidate may still be releasing on either
    // terminal path; the successful receipt itself forms only afterward.
    max_role(
        NONLINEAR_COMMON
            + NONLINEAR_DIRECTION_RETAINED
            + NONLINEAR_CANDIDATE_RETAINED
            + size_of::<NativeMnaNonlinearErrorV1>()
            + size_of::<ContextInner>()
            + NORMAL_PIN_CLEANUP
            + size_of::<[usize; 16]>(),
        max_role(
            NONLINEAR_COMMON
                + NONLINEAR_DIRECTION_RETAINED
                + NONLINEAR_CANDIDATE_RETAINED
                + size_of::<NativeMnaNonlinearDecisionReceiptV1>()
                + size_of::<ContextInner>()
                + NORMAL_PIN_CLEANUP
                + size_of::<[usize; 16]>(),
            NONLINEAR_COMMON
                + size_of::<NativeMnaNonlinearOutcomeV1>()
                + size_of::<NativeMnaEvaluationDescriptorV1>()
                + size_of::<[usize; 8]>(),
        ),
    ),
    size_of::<ResourceContextV1>()
        + size_of::<NativeMnaNonlinearPermitV1>()
        + size_of::<ResourceContextQuoteV1>()
        + size_of::<[usize; 16]>(),
];
const fn nonlinear_shell() -> u64 {
    let roles = NATIVE_MNA_NONLINEAR_METADATA_ROLES_V1;
    let mut i = 0;
    let mut max = SHELL_BYTES as usize;
    while i < roles.len() {
        if roles[i] > max {
            max = roles[i];
        }
        i += 1;
    }
    assert!(max as u128 <= u64::MAX as u128);
    max as u64
}
pub const NATIVE_MNA_NONLINEAR_METADATA_SHELL_BYTES_V1: u64 = nonlinear_shell();
// Keep the existing nonlinear scope exactly as quoted. On successful return
// the core has already dropped current/delta; the moved Converged owns the
// actual final parts until the legacy wrapper projects the old receipt and
// drops those parts. No numerical role or locked ledger from the solve is
// live then.
const NONLINEAR_TERMINAL_PROJECTION_BYTES: usize = size_of::<ContextInner>()
    + size_of::<Converged>()
    + size_of::<NativeMnaNonlinearOutcomeV1>()
    + size_of::<&NativeMnaEvaluationV1>()
    + size_of::<&mut NativeMnaNonlinearPermitV1>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + NORMAL_PIN_CLEANUP;
const _: () = assert!(
    NONLINEAR_TERMINAL_PROJECTION_BYTES <= NATIVE_MNA_NONLINEAR_METADATA_SHELL_BYTES_V1 as usize
);

// Genuine shared Initial/BE/BDF2 wrapper retained roles. The nested core role tables
// already account for ContextInner; the wrapper retains only its actual
// references/permit/partial receipts (one ContextInner on nonnested paths).
const TRANSIENT_OUTER: usize = size_of::<NativeMnaInitialAcceptanceCompletedV1>()
    + size_of::<NativeMnaTransientPermitV1>()
    + size_of::<&mut NativeMnaTransientPermitV1>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&PinnedF64V1>()
    + size_of::<&AtomicBool>()
    + size_of::<&NativeMnaStructureReceiptV1>()
    + size_of::<GmresPolicyV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>();
// The request retains up to two short predecessor references, not extra
// numerical owners or accepted descriptor copies. After validation the
// request is dead; mode + scalars are destructured from AcceptanceTime.
const TRANSIENT_REQUEST: usize = size_of::<AcceptanceRequest>();
const TRANSIENT_VALIDATED: usize = size_of::<AcceptanceTime>();
const TRANSIENT_PREVIOUS_BIND: usize = size_of::<&NativeMnaAcceptedStateV1>()
    + size_of::<&NativeMnaAcceptedStateDescriptorV1>()
    + size_of::<&PinnedF64V1>()
    + size_of::<&[f64]>()
    + size_of::<Option<u64>>()
    + size_of::<f64>()
    + size_of::<SourceBindingError>();
// The actual two-element history iterator retains both refs, but each
// authentic pin binding executes sequentially. The subsequent pair check
// has only short descriptor refs and checked scalar time/lineage operands.
const TRANSIENT_HISTORY_ITER: usize = size_of::<
    std::iter::Zip<
        std::array::IntoIter<Option<&NativeMnaAcceptedStateV1>, 2>,
        std::array::IntoIter<AO, 2>,
    >,
>();
const TRANSIENT_PAIR_BIND: usize = 2 * size_of::<&NativeMnaAcceptedStateV1>()
    + 2 * size_of::<&NativeMnaAcceptedStateDescriptorV1>()
    + size_of::<Option<u64>>()
    + size_of::<[f64; 2]>();
const TRANSIENT_HISTORY_BIND: usize = max_role(
    TRANSIENT_HISTORY_ITER + TRANSIENT_PREVIOUS_BIND + size_of::<AO>() + size_of::<u64>(),
    TRANSIENT_PAIR_BIND,
);
const TRANSIENT_TIME_VALIDATE: usize = 2 * size_of::<&NativeMnaAcceptedStateV1>()
    + size_of::<[f64; 4]>() // target, sealed prior, one represented h, sealed previous_h
    + size_of::<u64>() // checked step increment
    + size_of::<Option<u64>>() // actual older key
    + size_of::<WorkPrepayReceiptV1>();
const TRANSIENT_BIND: usize = size_of::<ContextInner>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<&JobEntry>()
    + size_of::<&OwnerEntry>()
    + size_of::<&PinEntry>()
    + size_of::<&OwnerInner<f64>>()
    + size_of::<&NativeMnaStructureReceiptV1>()
    + size_of::<(Op, SourceBindingError)>()
    + size_of::<[Key; 2]>()
    + size_of::<[u128; 2]>();
const TRANSIENT_METER: usize = size_of::<ContextInner>()
    + size_of::<WorkPrepayV1>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<WorkPrepayReceiptV1>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<E>()
    + size_of::<[u128; 12]>()
    + size_of::<[usize; 16]>();
const TRANSIENT_INITIAL_PARTS: usize =
    size_of::<NativeMnaEvaluationParts>() + size_of::<NativeMnaEvaluationView>();
const TRANSIENT_EVAL: usize = max_role(
    max4(MNA_EVALUATION_METADATA_ROLES_V1),
    size_of::<NativeMnaEvaluationParts>() + size_of::<NativeMnaModeEvaluationErrorV1>(),
);
const TRANSIENT_SOLVE: usize = TRANSIENT_INITIAL_PARTS
    + max_role(
        NATIVE_MNA_NONLINEAR_METADATA_SHELL_BYTES_V1 as usize,
        NONLINEAR_TERMINAL_PROJECTION_BYTES,
    );
const fn max_roles<const N: usize>(roles: [usize; N]) -> usize {
    let mut i = 0;
    let mut m = 0;
    while i < N {
        if roles[i] > m {
            m = roles[i];
        }
        i += 1;
    }
    m
}
const TRANSIENT_PHYSICAL: usize = TRANSIENT_INITIAL_PARTS
    + size_of::<Converged>()
    + size_of::<NativeMnaInitialAcceptanceDispositionV1>()
    + max_roles(NATIVE_MNA_PHYSICAL_METADATA_ROLES_V1);
// Actual adequate pin_f64 share is an Arc clone of the original owner,
// not another owner shell. Pin_owner has a real locked refcount update;
// price defensive alternate ordinary pin ledger branch and moved key/Arc.
const TRANSIENT_REPIN: usize = size_of::<ContextInner>()
    + size_of::<TrackedF64V1>()
    + size_of::<PinnedF64V1>()
    + size_of::<NativeMnaInitialAcceptanceDispositionV1>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<PinEntry>()
    + size_of::<&mut JobEntry>()
    + size_of::<&OwnerEntry>()
    + size_of::<(Key, Arc<OwnerInner<f64>>)>()
    + size_of::<ResolvedResourcePolicyV1>()
    + size_of::<E>();
// On an error, the actual lower error moves into its one typed acceptance
// envelope before initial/terminal pins release. Account the wrapper and
// one sequential pin destructor, not a second lower error referent.
const TRANSIENT_ERROR_DROP: usize = size_of::<ContextInner>()
    + TRANSIENT_INITIAL_PARTS
    + size_of::<Converged>()
    + size_of::<NativeMnaInitialAcceptanceErrorV1>()
    + NORMAL_PIN_CLEANUP;
// After real move/repin the initial/final temporary evaluation parts are
// gone; publication retains only x and actual compact completed evidence.
const TRANSIENT_PUBLISH_MODE_CHECK: usize = size_of::<&NativeMnaEvaluationDescriptorV1>()
    + max_role(
        size_of::<[Option<&PinnedF64V1>; 2]>() + size_of::<[Option<ResourceOwnerIdV1>; 2]>(),
        size_of::<Option<(f64, Option<f64>)>>() + size_of::<Option<&NativeMnaDiscretizationV1>>(),
    )
    + size_of::<Option<&NativeRlcIntervalEnergyV1>>();
// Inline BDF2 receipt carries two additional authentic keys; during
// assembly it replaces the moved common receipt rather than copying an
// extra complete numerical evidence wrapper.
const TRANSIENT_ENVELOPE: usize = max_role(
    size_of::<NativeMnaBdf2AcceptanceReceiptV1>(),
    size_of::<Option<NativeMnaBdf2AcceptanceReceiptV1>>(),
);
const TRANSIENT_PUBLISH: usize = size_of::<PinnedF64V1>()
    + size_of::<NativeMnaAcceptedStateDescriptorV1>()
    + size_of::<NativeMnaInitialAcceptanceDispositionV1>()
    + size_of::<[u64; 2]>()
    + max_role(
        TRANSIENT_METER + TRANSIENT_PUBLISH_MODE_CHECK,
        TRANSIENT_BIND + size_of::<WorkPrepayReceiptV1>() + TRANSIENT_ENVELOPE,
    );
const TRANSIENT_RETURN: usize = size_of::<NativeMnaAcceptedStateV1>()
    + TRANSIENT_ENVELOPE
    + size_of::<NativeMnaAcceptedStateDescriptorV1>()
    + size_of::<NativeMnaInitialAcceptanceDispositionV1>()
    + size_of::<WorkPrepayReceiptV1>();
pub const NATIVE_MNA_TRANSIENT_METADATA_ROLES_V1: [usize; 9] = [
    TRANSIENT_OUTER
        + TRANSIENT_REQUEST
        + max_role(
            TRANSIENT_BIND + TRANSIENT_HISTORY_BIND,
            TRANSIENT_METER + TRANSIENT_TIME_VALIDATE + TRANSIENT_VALIDATED,
        ),
    TRANSIENT_OUTER + TRANSIENT_VALIDATED + TRANSIENT_EVAL,
    TRANSIENT_OUTER + TRANSIENT_VALIDATED + TRANSIENT_SOLVE,
    TRANSIENT_OUTER + TRANSIENT_VALIDATED + TRANSIENT_PHYSICAL,
    TRANSIENT_OUTER
        + TRANSIENT_VALIDATED
        + max_role(
            TRANSIENT_REPIN,
            size_of::<ContextInner>() + NORMAL_PIN_CLEANUP,
        ),
    TRANSIENT_OUTER + TRANSIENT_VALIDATED + TRANSIENT_ERROR_DROP,
    TRANSIENT_OUTER + TRANSIENT_VALIDATED + TRANSIENT_PUBLISH,
    TRANSIENT_OUTER
        + TRANSIENT_VALIDATED
        + max_role(
            TRANSIENT_RETURN,
            size_of::<NativeMnaInitialAcceptanceErrorV1>()
                + size_of::<PinnedF64V1>()
                + size_of::<ContextInner>()
                + NORMAL_PIN_CLEANUP,
        ),
    size_of::<ResourceContextV1>()
        + size_of::<NativeMnaTransientPermitV1>()
        + size_of::<ResourceContextQuoteV1>(),
];
pub const NATIVE_MNA_TRANSIENT_METADATA_SHELL_BYTES_V1: u64 = {
    let max = max_role(
        SHELL_BYTES as usize,
        max_roles(NATIVE_MNA_TRANSIENT_METADATA_ROLES_V1),
    );
    assert!(max as u128 <= u64::MAX as u128);
    max as u64
};

type SizedDrivenSeal = DrivenSeal<'static, 'static, 'static, 'static, 'static>;
const DRIVEN_PARTS_DELTA: usize =
    size_of::<NativeMnaEvaluationParts<SizedDrivenSeal>>() - size_of::<NativeMnaEvaluationParts>();
const DRIVEN_VIEW_DELTA: usize =
    size_of::<NativeMnaEvaluationView<SizedDrivenSeal>>() - size_of::<NativeMnaEvaluationView>();
const DRIVEN_PREFIX_DELTA: usize =
    size_of::<SolvedReceiptPrefix<SizedDrivenSeal>>() - size_of::<SolvedReceiptPrefix>();
const DRIVEN_KEY_DELTA: usize =
    size_of::<EquationKey<SizedDrivenSeal>>() - size_of::<EquationKey>();
const DRIVEN_CURRENT_DELTA: usize = size_of::<Current<SizedDrivenSeal>>() - size_of::<Current>();
const DRIVEN_TERMINAL_DELTA: usize =
    size_of::<Converged<SizedDrivenSeal>>() - size_of::<Converged>();
// Real cursor, bounded owner roster, temporary source generation descriptor and
// sample-referent authentication; never another numerical buffer or ContextInner.
const DRIVEN_AUTH: usize = super::context_mna_drive::DRIVEN_AUTH_ROLE;
const DRIVEN_CURSOR: usize =
    size_of::<super::context_mna_drive::DrivenCursor>() + size_of::<(Option<u64>, Option<f64>)>();
const DRIVEN_ROSTER: usize = size_of::<[Option<ResourceOwnerIdV1>; 8]>()
    + size_of::<[Option<(ResourceOwnerIdV1, u64)>; 4]>()
    + size_of::<(ResourceOwnerIdV1, u64)>();
const DRIVEN_EVAL: usize = max_roles([
    MNA_EVALUATION_METADATA_ROLES_V1[0]
        + size_of::<SizedDrivenSeal>()
        + max_role(DRIVEN_AUTH, DRIVEN_ROSTER),
    MNA_EVALUATION_METADATA_ROLES_V1[1] + size_of::<SizedDrivenSeal>(),
    MNA_EVALUATION_METADATA_ROLES_V1[2] + size_of::<SizedDrivenSeal>() + DRIVEN_CURSOR,
    MNA_EVALUATION_METADATA_ROLES_V1[3] + size_of::<SizedDrivenSeal>() + DRIVEN_PARTS_DELTA,
]);
const DRIVEN_SOLVE: usize = max_role(
    NATIVE_MNA_NONLINEAR_METADATA_SHELL_BYTES_V1 as usize
        + DRIVEN_CURRENT_DELTA
        + DRIVEN_PREFIX_DELTA
        + DRIVEN_PARTS_DELTA
        + 2 * DRIVEN_VIEW_DELTA
        + 2 * DRIVEN_KEY_DELTA
        + size_of::<SizedDrivenSeal>()
        + max_role(DRIVEN_AUTH, max_role(DRIVEN_CURSOR, DRIVEN_ROSTER)),
    NONLINEAR_TERMINAL_PROJECTION_BYTES + DRIVEN_TERMINAL_DELTA,
);
const DRIVEN_PHYSICAL: usize = max_roles(NATIVE_MNA_PHYSICAL_METADATA_ROLES_V1)
    + max_role(DRIVEN_AUTH, DRIVEN_CURSOR)
    + DRIVEN_VIEW_DELTA;
const DRIVEN_OUTER: usize = TRANSIENT_OUTER
    + size_of::<NativeMnaDrivePwlPermitV1>()
    + size_of::<&mut NativeMnaDrivenPermitV1>()
    + size_of::<&NativeMnaDriveProgramV1>();
const DRIVEN_RETAINED_SAMPLE: usize = size_of::<NativeMnaDrivePwlSampleV1>()
    + size_of::<NativeMnaDrivePwlReceiptV1>()
    + size_of::<DriveEndpoint>()
    + size_of::<&NativeMnaDrivePwlReceiptV1>();
// Provider wide arithmetic/draft roles die before the solver. The active
// endpoint retains only the actual row carrier, descriptor and sample receipt.
pub const NATIVE_MNA_DRIVEN_METADATA_ROLES_V1: [usize; 8] = [
    DRIVEN_OUTER
        + TRANSIENT_REQUEST
        + max_role(
            TRANSIENT_BIND + DRIVEN_AUTH,
            TRANSIENT_METER + TRANSIENT_TIME_VALIDATE + TRANSIENT_VALIDATED,
        ),
    DRIVEN_OUTER + TRANSIENT_VALIDATED + NATIVE_MNA_DRIVE_PWL_METADATA_SHELL_BYTES_V1 as usize,
    DRIVEN_OUTER + TRANSIENT_VALIDATED + DRIVEN_RETAINED_SAMPLE + DRIVEN_EVAL,
    DRIVEN_OUTER
        + TRANSIENT_VALIDATED
        + DRIVEN_RETAINED_SAMPLE
        + TRANSIENT_INITIAL_PARTS
        + DRIVEN_PARTS_DELTA
        + DRIVEN_VIEW_DELTA
        + DRIVEN_SOLVE,
    DRIVEN_OUTER
        + TRANSIENT_VALIDATED
        + DRIVEN_RETAINED_SAMPLE
        + TRANSIENT_INITIAL_PARTS
        + DRIVEN_PARTS_DELTA
        + DRIVEN_VIEW_DELTA
        + size_of::<Converged>()
        + DRIVEN_TERMINAL_DELTA
        + size_of::<NativeMnaInitialAcceptanceDispositionV1>()
        + DRIVEN_PHYSICAL,
    // Adequate terminal repin/real predecessor evaluation pin cleanup
    // precedes the destruction of the temporary sampling owner. The
    // endpoint, sample and exact receipt still remain in the caller.
    max_role(
        DRIVEN_OUTER
            + TRANSIENT_VALIDATED
            + DRIVEN_RETAINED_SAMPLE
            + max_role(
                TRANSIENT_REPIN,
                size_of::<ContextInner>() + NORMAL_PIN_CLEANUP,
            ),
        // After prepare returns, its actual terminal evaluation pins
        // and endpoint are dead. Only the sample owner/receipt and the
        // successful x/disposition/completed evidence remain while the
        // one real sample owner is released.
        DRIVEN_OUTER
            + TRANSIENT_VALIDATED
            + size_of::<NativeMnaDrivePwlSampleV1>()
            + size_of::<NativeMnaDrivePwlReceiptV1>()
            + size_of::<PinnedF64V1>()
            + size_of::<ContextInner>()
            + NORMAL_PIN_CLEANUP
            + size_of::<NativeMnaInitialAcceptanceDispositionV1>(),
    ),
    DRIVEN_OUTER
        + TRANSIENT_VALIDATED
        + size_of::<NativeMnaDriveProgramDescriptorV1>()
        + size_of::<NativeMnaDrivePwlReceiptV1>()
        + size_of::<PinnedF64V1>()
        + size_of::<NativeMnaAcceptedStateDescriptorV1>()
        + size_of::<NativeMnaInitialAcceptanceDispositionV1>()
        + size_of::<[u64; 2]>()
        + max_role(
            TRANSIENT_METER + TRANSIENT_PUBLISH_MODE_CHECK,
            TRANSIENT_BIND
                + size_of::<WorkPrepayReceiptV1>()
                + max_role(
                    size_of::<Option<NativeMnaDrivenAcceptanceReceiptV1>>(),
                    size_of::<NativeMnaDrivenAcceptedStateV1>()
                        + size_of::<NativeMnaDrivenAcceptanceReceiptV1>(),
                ),
        ),
    max_role(
        // A failing lower evaluator/controller/audit maps the actual
        // acceptance error while its earlier evaluation, terminal and
        // pins may still be releasing. Endpoint/sample authority remains
        // live through that entire unwind. The old shared error-drop role
        // already prices the actual lower error and one sequential pin
        // destructor, so only the new typed deltas are added here.
        DRIVEN_OUTER
            + TRANSIENT_VALIDATED
            + DRIVEN_RETAINED_SAMPLE
            + TRANSIENT_ERROR_DROP
            + DRIVEN_PARTS_DELTA
            + DRIVEN_VIEW_DELTA
            + DRIVEN_TERMINAL_DELTA,
        max_role(
            // The real endpoint and lower evaluation pins are gone
            // before the sample destructor; afterward only the moved
            // inline error envelope remains (no second live owner).
            DRIVEN_OUTER
                + TRANSIENT_VALIDATED
                + max_role(
                    size_of::<NativeMnaInitialAcceptanceErrorV1>()
                        + size_of::<NativeMnaDrivePwlSampleV1>()
                        + size_of::<NativeMnaDrivePwlReceiptV1>()
                        + size_of::<ContextInner>()
                        + NORMAL_PIN_CLEANUP,
                    size_of::<NativeMnaDrivenAcceptanceErrorV1>()
                        + size_of::<PinnedF64V1>()
                        + size_of::<ContextInner>()
                        + NORMAL_PIN_CLEANUP,
                ),
            size_of::<ResourceContextV1>()
                + size_of::<NativeMnaDrivenPermitV1>()
                + size_of::<ResourceContextQuoteV1>(),
        ),
    ),
];
pub const NATIVE_MNA_DRIVEN_METADATA_SHELL_BYTES_V1: u64 = {
    let m = max_role(
        SHELL_BYTES as usize,
        max_roles(NATIVE_MNA_DRIVEN_METADATA_ROLES_V1),
    );
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
// The right program and active lower receipt are already accounted by the
// eight genuine driven roles. Retain only the dedicated outer references,
// the authenticated left descriptor, and actual wrapper deltas.
const EVENT_OUTER: usize =
    size_of::<&mut NativeMnaDrivenEventPermitV1>() + size_of::<&NativeMnaDriveProgramV1>();
const EVENT_BIND: usize = 2 * size_of::<&NativeMnaDriveProgramDescriptorV1>();
const EVENT_PREVIOUS_DESCRIPTOR: usize = size_of::<NativeMnaDriveProgramDescriptorV1>();
const EVENT_ERROR_DELTA: usize = size_of::<NativeMnaDrivenEventAcceptanceErrorV1>()
    - size_of::<NativeMnaDrivenAcceptanceErrorV1>();
const EVENT_WRAP_DELTA: usize = size_of::<NativeMnaDrivenEventAcceptanceReceiptV1>()
    - size_of::<NativeMnaDrivenAcceptanceReceiptV1>();
pub const NATIVE_MNA_DRIVEN_EVENT_METADATA_ROLES_V1: [usize; 8] = [
    NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[0] + EVENT_OUTER + EVENT_BIND + EVENT_ERROR_DELTA,
    NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[1] + EVENT_OUTER + EVENT_PREVIOUS_DESCRIPTOR,
    NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[2] + EVENT_OUTER + EVENT_PREVIOUS_DESCRIPTOR,
    NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[3] + EVENT_OUTER + EVENT_PREVIOUS_DESCRIPTOR,
    NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[4] + EVENT_OUTER + EVENT_PREVIOUS_DESCRIPTOR,
    NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[5] + EVENT_OUTER + EVENT_PREVIOUS_DESCRIPTOR,
    NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[6]
        + EVENT_OUTER
        + max_role(EVENT_PREVIOUS_DESCRIPTOR, EVENT_WRAP_DELTA),
    NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[7]
        + EVENT_OUTER
        + EVENT_PREVIOUS_DESCRIPTOR
        + EVENT_ERROR_DELTA,
];
pub const NATIVE_MNA_DRIVEN_EVENT_METADATA_SHELL_BYTES_V1: u64 = {
    let max = max_role(
        NATIVE_MNA_DRIVEN_METADATA_SHELL_BYTES_V1 as usize,
        max_roles(NATIVE_MNA_DRIVEN_EVENT_METADATA_ROLES_V1),
    );
    assert!(max as u128 <= u64::MAX as u128);
    max as u64
};
const _: () = {
    assert!(size_of::<NoTerminalGate>() == 0);
    assert!(size_of::<NoTracking>() == 0);
    assert!(
        size_of::<(NativeMnaInitialCheckReceiptV1, NoTracking)>()
            == size_of::<NativeMnaInitialCheckReceiptV1>()
    );
    assert!(
        size_of::<(NativeMnaNonlinearDecisionReceiptV1, NoTracking, NoTracking)>()
            == size_of::<NativeMnaNonlinearDecisionReceiptV1>()
    );

    assert!(
        size_of::<ControllerStop<std::convert::Infallible>>()
            == size_of::<NativeMnaNonlinearErrorV1>()
    );
    assert!(
        size_of::<ReadyStop<std::convert::Infallible>>()
            == size_of::<NativeMnaInitialAcceptanceErrorV1>()
    );
    assert!(
        size_of::<DrivenStop<std::convert::Infallible>>()
            == size_of::<NativeMnaDrivenAcceptanceErrorV1>()
    );
};
// Opt-in-only controller gate retains the first genuine failed audit and
// typed evidence while the same nonlinear progress is active. No second
// context or witness vector is charged; the CaptureWitness referent is
// the one inline Cell during the first physical audit.
const REPAIR_CAPABILITY: usize = size_of::<NativeMnaPhysicalRefinementPermitV1>()
    + size_of::<&NativeMnaPhysicalRefinementPermitV1>();
const REPAIR_GATE: usize = size_of::<PhysicalRepairGate>() + size_of::<&mut PhysicalRepairGate>();
// Extra gate flags and typed row-check return fields live only in the
// opted-in controller. The returned failure envelope is a cold path.
const REPAIR_CONTROLLER: usize = REPAIR_GATE
    + size_of::<ActualRepair>()
    + size_of::<ActualCenter>()
    + size_of::<ActualDecisionFlags>()
    + size_of::<GateAction<()>>();
// Additional actual reborrowed gate call args distinct from the live
// controller's own current/receipt/policy. In particular, the nested
// physical audit's ContextInner is already in DRIVEN_PHYSICAL.
const REPAIR_TERMINAL_ARGS: usize = size_of::<&mut PhysicalRepairGate>()
    + size_of::<&JobBudgetV1>()
    + size_of::<NativeMnaEvaluationView<SizedDrivenSeal>>()
    + size_of::<&NativeMnaNonlinearReceiptV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>()
    + size_of::<&AtomicBool>()
    + 2 * size_of::<bool>(); // nonzero center (ActualCenter) and first
const REPAIR_AUDIT_OUTER: usize = DRIVEN_OUTER
    + TRANSIENT_VALIDATED
    + DRIVEN_RETAINED_SAMPLE
    + TRANSIENT_INITIAL_PARTS
    + DRIVEN_PARTS_DELTA
    + DRIVEN_VIEW_DELTA
    + NONLINEAR_COMMON
    + DRIVEN_CURRENT_DELTA
    + size_of::<NativeMnaNonlinearReceiptV1>()
    + REPAIR_CONTROLLER
    + REPAIR_TERMINAL_ARGS;
// The active lower audit and its actual returned result do not coexist.
const REPAIR_CAPTURE_EXEC: usize = REPAIR_AUDIT_OUTER
    + size_of::<std::cell::Cell<Option<NativeMnaStorageLawViolationV1>>>()
    + size_of::<&std::cell::Cell<Option<NativeMnaStorageLawViolationV1>>>()
    + super::context_rlc::MNA_PHYSICAL_CAPTURE_EXTRA_BYTES_V1
    + DRIVEN_PHYSICAL;
const REPAIR_POST_AUDIT: usize = REPAIR_AUDIT_OUTER
    + size_of::<std::cell::Cell<Option<NativeMnaStorageLawViolationV1>>>()
    + max_role(
        size_of::<Result<NativeMnaPhysicalAuditReceiptV1, NativeMnaPhysicalAuditErrorV1>>(),
        max_role(
            size_of::<NativeMnaPhysicalAuditReceiptV1>(),
            size_of::<NativeMnaPhysicalAuditErrorV1>()
                + max_role(
                    size_of::<Option<NativeMnaNonlinearReceiptV1>>(),
                    max_role(
                        size_of::<Option<NativeMnaStorageLawViolationV1>>(),
                        size_of::<NativeMnaStorageLawViolationV1>(),
                    ) + size_of::<&NativeMnaPhysicalAuditErrorV1>()
                        + size_of::<NativeMnaPhysicalRefinementAuditPrefixV1>()
                        + size_of::<Option<NativeMnaPhysicalRefinementEvidenceV1>>(),
                ),
        ),
    );
// First physical error/witness moved into the gate before eligibility.
// WorkPrepay's active lock and returned error/receipt are disjoint.
const REPAIR_ELIGIBILITY_ARGS: usize = size_of::<&mut PhysicalRepairGate>()
    + size_of::<&mut NativeMnaPhysicalRefinementEvidenceV1>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + size_of::<bool>()
    + size_of::<[u64; 2]>();
const REPAIR_ELIGIBILITY_ACTIVE: usize =
    TRANSIENT_METER + size_of::<Option<RepairRefusal>>() + size_of::<WorkPrepayReceiptV1>(); // separate actual before-seal copy
const REPAIR_ELIGIBILITY_POST: usize = max_role(
    size_of::<WorkPrepayV1>()
        + max_role(
            size_of::<Result<(), E>>(),
            size_of::<E>()
                + size_of::<WorkPrepayReceiptV1>()
                + size_of::<(E, WorkPrepayReceiptV1)>(),
        ),
    size_of::<Option<RepairRefusal>>()
        + size_of::<WorkPrepayReceiptV1>()
        + max_role(
            size_of::<Result<WorkPrepayReceiptV1, E>>(),
            max_role(
                size_of::<WorkPrepayReceiptV1>(),
                size_of::<E>() + size_of::<(E, WorkPrepayReceiptV1)>(),
            ),
        ),
);
const REPAIR_ELIGIBILITY_LIVE: usize = REPAIR_AUDIT_OUTER
    + REPAIR_ELIGIBILITY_ARGS
    + max_role(REPAIR_ELIGIBILITY_ACTIVE, REPAIR_ELIGIBILITY_POST);
const REPAIR_RETURN: usize = max_role(
    size_of::<NativeMnaPhysicalRefinementReceiptV1<NativeMnaDrivenBdf2AcceptanceReceiptV1>>(),
    size_of::<NativeMnaPhysicalRefinementReceiptV1<NativeMnaDrivenAcceptanceReceiptV1>>(),
);
const REPAIR_API_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut NativeMnaDrivenPermitV1>()
    + size_of::<&NativeMnaPhysicalRefinementPermitV1>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&PinnedF64V1>()
    + size_of::<&NativeMnaDriveProgramV1>()
    + 2 * size_of::<&NativeMnaDrivenAcceptedStateV1>()
    + size_of::<f64>()
    + size_of::<GmresPolicyV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>()
    + size_of::<&AtomicBool>();
const REPAIR_PRIOR: usize = size_of::<
    Option<(
        NativeMnaInitialAcceptanceCompletedV1,
        NativeMnaDrivePwlReceiptV1,
    )>,
>();
const REPAIR_FINISH_ERROR_ENTRY: usize = size_of::<PhysicalRepairGate>()
    + REPAIR_PRIOR
    + size_of::<Option<NativeMnaDrivenAcceptanceErrorV1>>();
const REPAIR_FINISH_CAUSE: usize = size_of::<PhysicalRepairGate>()
    + REPAIR_PRIOR
    + max_role(
        size_of::<Option<NativeMnaDrivenAcceptanceErrorV1>>(),
        max_role(
            size_of::<NativeMnaDrivenAcceptanceErrorV1>(),
            size_of::<NativeMnaPhysicalRefinementCauseV1>(),
        ),
    );
// Gate fields and actual cause move into one new error; no second full
// copy of that error or old lower owner. Prior is read to form the two
// optional eligibility receipts only in the eligibility route.
const REPAIR_FINISH_BUILD: usize = REPAIR_PRIOR
    + max_role(
        size_of::<NativeMnaPhysicalRefinementErrorV1>(),
        size_of::<NativeMnaPhysicalRefinementCauseV1>()
            + size_of::<RepairRefusal>()
            + size_of::<Option<NativeMnaPhysicalAuditErrorV1>>()
            + size_of::<Option<NativeMnaPhysicalRefinementEvidenceV1>>()
            + size_of::<Option<NativeMnaNonlinearCountsV1>>()
            + size_of::<Option<NativeMnaNonlinearWorkV1>>()
            + size_of::<Option<NativeMnaInitialAcceptanceCompletedV1>>()
            + size_of::<Option<NativeMnaDrivePwlReceiptV1>>(),
    );
const REPAIR_FINISH_ERROR: usize = REPAIR_API_ARGS
    + max_role(
        REPAIR_FINISH_ERROR_ENTRY,
        max_role(REPAIR_FINISH_CAUSE, REPAIR_FINISH_BUILD),
    );
const REPAIR_QUOTE_ARGS: usize = size_of::<ResourceRequestV1>() + size_of::<LedgerSlotsV1>();
const REPAIR_CREATE_ARGS: usize = REPAIR_QUOTE_ARGS + size_of::<&AtomicBool>();
const REPAIR_CREATE_RETURN: usize = max_role(
    size_of::<ResourceContextV1>()
        + size_of::<NativeMnaDrivenPermitV1>()
        + size_of::<NativeMnaPhysicalRefinementPermitV1>(),
    size_of::<
        Result<
            (
                ResourceContextV1,
                NativeMnaDrivenPermitV1,
                NativeMnaPhysicalRefinementPermitV1,
            ),
            E,
        >,
    >(),
);
const REPAIR_QUOTE_CREATE: usize = max_role(
    REPAIR_QUOTE_ARGS
        + max_role(
            SHELL_BYTES as usize,
            size_of::<Result<ResourceContextQuoteV1, E>>(),
        ),
    REPAIR_CREATE_ARGS + max_role(SHELL_BYTES as usize, REPAIR_CREATE_RETURN),
);
pub const NATIVE_MNA_DRIVEN_PHYSICAL_REFINEMENT_METADATA_ROLES_V1: [usize; 6] = [
    max_role(
        REPAIR_QUOTE_CREATE,
        REPAIR_CAPABILITY
            + REPAIR_GATE
            + max_role(
                max_role(
                    NATIVE_MNA_DRIVEN_BE_METADATA_ROLES_V1[0],
                    NATIVE_MNA_DRIVEN_BDF2_METADATA_ROLES_V1[0],
                ),
                NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[1],
            ),
    ),
    REPAIR_CAPABILITY
        + REPAIR_CONTROLLER
        + max_role(
            NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[2],
            NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[3],
        ),
    REPAIR_CAPABILITY
        + max_role(
            REPAIR_CAPTURE_EXEC,
            max_role(REPAIR_POST_AUDIT, REPAIR_ELIGIBILITY_LIVE),
        ),
    REPAIR_CAPABILITY + REPAIR_CONTROLLER + NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[3],
    REPAIR_CAPABILITY
        + REPAIR_GATE
        + max_role(
            max_role(
                NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[5],
                NATIVE_MNA_DRIVEN_BDF2_METADATA_ROLES_V1[6],
            ),
            size_of::<NativeMnaDrivenAcceptedStateV1>() + REPAIR_RETURN,
        ),
    REPAIR_CAPABILITY
        + max_role(
            REPAIR_CONTROLLER
                + size_of::<ControllerStop<()>>()
                + max_role(
                    NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[7],
                    size_of::<DrivenStop<()>>() + NORMAL_PIN_CLEANUP + size_of::<ContextInner>(),
                ),
            REPAIR_FINISH_ERROR,
        ),
];
pub const NATIVE_MNA_DRIVEN_PHYSICAL_REFINEMENT_METADATA_SHELL_BYTES_V1: u64 = {
    let m = max_role(
        SHELL_BYTES as usize,
        max_roles(NATIVE_MNA_DRIVEN_PHYSICAL_REFINEMENT_METADATA_ROLES_V1),
    );
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};

// The BE bind callback adds precisely the borrowed previous program
// descriptor. Its second descriptor reference lives only during the
// comparison; mapped Bind errors form sequentially, not while both
// successful carrier/previous-auth workspaces are active. All subsequent
// roles use the same validated AcceptanceTime and shared driven finish.
const DRIVEN_BE_PROGRAM_COMPARE: usize = max_role(
    size_of::<&NativeMnaDriveProgramDescriptorV1>(),
    max_role(
        size_of::<NativeMnaInitialAcceptanceErrorV1>(),
        size_of::<NativeMnaDrivenAcceptanceErrorV1>(),
    ),
);
const DRIVEN_BE_BIND: usize = DRIVEN_OUTER
    + TRANSIENT_REQUEST
    + size_of::<&NativeMnaDriveProgramDescriptorV1>()
    + max_role(
        TRANSIENT_BIND
            + max_role(
                TRANSIENT_HISTORY_BIND,
                max_role(DRIVEN_AUTH, DRIVEN_BE_PROGRAM_COMPARE),
            ),
        TRANSIENT_METER + TRANSIENT_TIME_VALIDATE + TRANSIENT_VALIDATED,
    );
pub const NATIVE_MNA_DRIVEN_BE_METADATA_ROLES_V1: [usize; 8] = {
    let mut roles = NATIVE_MNA_DRIVEN_METADATA_ROLES_V1;
    roles[0] = DRIVEN_BE_BIND;
    roles
};
const _: () = assert!(
    max_roles(NATIVE_MNA_DRIVEN_BE_METADATA_ROLES_V1)
        <= NATIVE_MNA_DRIVEN_METADATA_SHELL_BYTES_V1 as usize
);

// Both private program descriptor borrows survive only the genuine
// BDF2 bind. The existing history role already prices both actual
// base pins, sequential per-token auth and their adjacency check.
const DRIVEN_BDF2_BIND: usize = DRIVEN_OUTER
    + TRANSIENT_REQUEST
    + 2 * size_of::<&NativeMnaDriveProgramDescriptorV1>()
    + max_role(
        TRANSIENT_BIND
            + max_role(
                TRANSIENT_HISTORY_BIND,
                max_role(DRIVEN_AUTH, DRIVEN_BE_PROGRAM_COMPARE),
            ),
        TRANSIENT_METER + TRANSIENT_TIME_VALIDATE + TRANSIENT_VALIDATED,
    );
// Exactly the new inline dual-key envelope at actual publication. No
// other successful envelope exists during lower numerical or drop work.
const DRIVEN_BDF2_PUBLISH: usize = DRIVEN_OUTER
    + TRANSIENT_VALIDATED
    + size_of::<NativeMnaDriveProgramDescriptorV1>()
    + size_of::<NativeMnaDrivePwlReceiptV1>()
    + size_of::<PinnedF64V1>()
    + size_of::<NativeMnaAcceptedStateDescriptorV1>()
    + size_of::<NativeMnaInitialAcceptanceDispositionV1>()
    + size_of::<[u64; 2]>()
    + max_role(
        TRANSIENT_METER + TRANSIENT_PUBLISH_MODE_CHECK,
        TRANSIENT_BIND
            + size_of::<WorkPrepayReceiptV1>()
            + max_role(
                size_of::<Option<NativeMnaDrivenBdf2AcceptanceReceiptV1>>(),
                size_of::<NativeMnaDrivenAcceptedStateV1>()
                    + size_of::<NativeMnaDrivenBdf2AcceptanceReceiptV1>(),
            ),
    );
pub const NATIVE_MNA_DRIVEN_BDF2_METADATA_ROLES_V1: [usize; 8] = {
    let mut roles = NATIVE_MNA_DRIVEN_METADATA_ROLES_V1;
    roles[0] = DRIVEN_BDF2_BIND;
    roles[6] = DRIVEN_BDF2_PUBLISH;
    roles
};
const _: () = assert!(
    max_roles(NATIVE_MNA_DRIVEN_BDF2_METADATA_ROLES_V1)
        <= NATIVE_MNA_DRIVEN_METADATA_SHELL_BYTES_V1 as usize
);

// The native lower tables already cover the shared ContextInner, inner
// permit, common arguments and the actual lower workspaces. Add only the
// live outer cursor, unique outer argument references and method selector.
const TRAJECTORY_ADVANCE_OUTER: usize = size_of::<NativeMnaDrivenTrajectoryV1>()
    + size_of::<&mut NativeMnaDrivenTrajectoryV1>()
    + size_of::<&mut NativeMnaDrivenTrajectoryPermitV1>()
    + size_of::<Option<&PinnedF64V1>>()
    + size_of::<NativeMnaDrivenTrajectoryMethodV1>()
    + size_of::<f64>();

// Sequential non-lower roles use one ContextInner and one actual permit.
// The retained common entry arguments are priced here, not again during
// the lower calls where they are already included by the old role tables.
const TRAJECTORY_STANDALONE: usize = TRAJECTORY_ADVANCE_OUTER
    + size_of::<ContextInner>()
    + size_of::<NativeMnaDrivenTrajectoryPermitV1>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&NativeMnaDriveProgramV1>()
    + size_of::<&AtomicBool>()
    + size_of::<GmresPolicyV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>();

// Missing-history admission authenticates only the live current state.
// No program/source/guess numeric bind or request workspace exists.
const TRAJECTORY_MISSING_BIND: usize = TRAJECTORY_STANDALONE
    + size_of::<NativeMnaInitialAcceptanceCompletedV1>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<&JobEntry>()
    + size_of::<&OwnerEntry>()
    + size_of::<&PinEntry>()
    + size_of::<&OwnerInner<f64>>()
    + size_of::<[Key; 2]>()
    + size_of::<[u128; 2]>()
    + size_of::<&NativeMnaDrivenTrajectoryPermitV1>()
    + size_of::<&NativeMnaDrivenAcceptedStateV1>()
    + size_of::<&NativeMnaAcceptedStateV1>()
    + size_of::<&NativeMnaAcceptedStateDescriptorV1>()
    + size_of::<&PinnedF64V1>()
    + size_of::<&[f64]>()
    + max_role(
        size_of::<SourceBindingError>(),
        size_of::<NativeMnaInitialAcceptanceErrorV1>(),
    );

// Price the real successful result after moves or the immediately
// preceding accepted state and receipt, never both as duplicate owners.
const TRAJECTORY_MOVE_RETURN: usize = TRAJECTORY_STANDALONE
    + max_role(
        size_of::<NativeMnaDrivenAcceptedStateV1>()
            + size_of::<NativeMnaDrivenTrajectoryStepReceiptV1>(),
        size_of::<NativeMnaDrivenTrajectoryAdvanceV1>(),
    );

pub const NATIVE_MNA_DRIVEN_TRAJECTORY_METADATA_ROLES_V1: [usize; 7] = [
    max_role(
        max_roles(NATIVE_MNA_DRIVEN_METADATA_ROLES_V1)
            + size_of::<&mut NativeMnaDrivenTrajectoryPermitV1>(),
        size_of::<ContextInner>()
            + size_of::<NativeMnaDrivenTrajectoryPermitV1>()
            + size_of::<&mut NativeMnaDrivenTrajectoryPermitV1>()
            + size_of::<NativeMnaDrivenTrajectoryV1>()
            + size_of::<NativeMnaDrivenAcceptanceReceiptV1>()
            + size_of::<&JobBudgetV1>()
            + size_of::<&NativeMnaStructureV1>()
            + size_of::<&PinnedF64V1>()
            + size_of::<&NativeMnaDriveProgramV1>()
            + size_of::<&AtomicBool>()
            + size_of::<f64>()
            + size_of::<GmresPolicyV1>()
            + size_of::<NativeMnaNonlinearPolicyV1>(),
    ),
    TRAJECTORY_MISSING_BIND,
    max_roles(NATIVE_MNA_DRIVEN_BE_METADATA_ROLES_V1) + TRAJECTORY_ADVANCE_OUTER,
    max_roles(NATIVE_MNA_DRIVEN_BDF2_METADATA_ROLES_V1) + TRAJECTORY_ADVANCE_OUTER,
    TRAJECTORY_MOVE_RETURN,
    TRAJECTORY_STANDALONE + size_of::<NativeMnaDrivenTrajectoryErrorV1>(),
    size_of::<ResourceContextV1>()
        + size_of::<NativeMnaDrivenTrajectoryPermitV1>()
        + size_of::<ResourceContextQuoteV1>(),
];
pub const NATIVE_MNA_DRIVEN_TRAJECTORY_METADATA_SHELL_BYTES_V1: u64 = {
    let m = max_role(
        SHELL_BYTES as usize,
        max_roles(NATIVE_MNA_DRIVEN_TRAJECTORY_METADATA_ROLES_V1),
    );
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};

// New capability is caller-owned, sharing the same ContextInner as the
// ordinary permit. During the actual lower repair call it is already in
// REPAIR_CAPABILITY; the rolling wrapper forwards one additional live ref.
const TRAJECTORY_REPAIR_OUTER_REF: usize = size_of::<&NativeMnaPhysicalRefinementPermitV1>();
const TRAJECTORY_REPAIR_STANDALONE: usize = TRAJECTORY_STANDALONE + REPAIR_CAPABILITY;
// The new borrowed authority lives in missing-history authentication,
// not in any numerical lower call. Its local() pointer check receives
// references to that reference and to the same context Arc.
const REPAIR_AUTH_CALL: usize = size_of::<&NativeMnaPhysicalRefinementPermitV1>()
    + size_of::<&&NativeMnaPhysicalRefinementPermitV1>()
    + size_of::<&Arc<ContextInner>>();
const TRAJECTORY_REPAIR_MISSING: usize =
    TRAJECTORY_MISSING_BIND + REPAIR_CAPABILITY + REPAIR_AUTH_CALL;
const TRAJECTORY_REPAIR_LOWER: usize =
    max_roles(NATIVE_MNA_DRIVEN_PHYSICAL_REFINEMENT_METADATA_ROLES_V1)
        + TRAJECTORY_ADVANCE_OUTER
        + TRAJECTORY_REPAIR_OUTER_REF;
const TRAJECTORY_REPAIR_MOVE: usize = TRAJECTORY_REPAIR_STANDALONE
    + max_role(
        size_of::<NativeMnaDrivenAcceptedStateV1>()
            + size_of::<NativeMnaDrivenTrajectoryPhysicalRefinementStepReceiptV1>(),
        size_of::<NativeMnaDrivenTrajectoryPhysicalRefinementAdvanceV1>(),
    );
const TRAJECTORY_REPAIR_ERROR: usize = TRAJECTORY_REPAIR_STANDALONE
    + max_roles([
        size_of::<NativeMnaDrivenTrajectoryPhysicalRefinementErrorV1>(),
        size_of::<NativeMnaDrivenAcceptanceErrorV1>()
            + size_of::<&NativeMnaDrivenTrajectoryMethodV1>(),
        size_of::<NativeMnaPhysicalRefinementErrorV1>()
            + size_of::<&NativeMnaDrivenTrajectoryMethodV1>(),
    ]);
const TRAJECTORY_REPAIR_CREATE: usize = max_role(
    REPAIR_QUOTE_ARGS
        + max_role(
            SHELL_BYTES as usize,
            size_of::<Result<ResourceContextQuoteV1, E>>(),
        ),
    REPAIR_CREATE_ARGS
        + max_role(
            SHELL_BYTES as usize,
            max_role(
                size_of::<(
                    ResourceContextV1,
                    NativeMnaDrivenTrajectoryPermitV1,
                    NativeMnaPhysicalRefinementPermitV1,
                )>(),
                size_of::<
                    Result<
                        (
                            ResourceContextV1,
                            NativeMnaDrivenTrajectoryPermitV1,
                            NativeMnaPhysicalRefinementPermitV1,
                        ),
                        E,
                    >,
                >(),
            ),
        ),
);
pub const NATIVE_MNA_DRIVEN_TRAJECTORY_PHYSICAL_REFINEMENT_METADATA_ROLES_V1: [usize; 7] = [
    NATIVE_MNA_DRIVEN_TRAJECTORY_METADATA_ROLES_V1[0]
        + size_of::<NativeMnaPhysicalRefinementPermitV1>(),
    TRAJECTORY_REPAIR_MISSING,
    TRAJECTORY_REPAIR_LOWER,
    TRAJECTORY_REPAIR_LOWER,
    TRAJECTORY_REPAIR_MOVE,
    TRAJECTORY_REPAIR_ERROR,
    TRAJECTORY_REPAIR_CREATE,
];
pub const NATIVE_MNA_DRIVEN_TRAJECTORY_PHYSICAL_REFINEMENT_METADATA_SHELL_BYTES_V1: u64 = {
    let m = max_role(
        SHELL_BYTES as usize,
        max_roles(NATIVE_MNA_DRIVEN_TRAJECTORY_PHYSICAL_REFINEMENT_METADATA_ROLES_V1),
    );
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};

// Actual schedule-plan authentication/scan roles. Pin numeric owners are
// already tracked by the ledger; only short pin/owner refs, scalar progress
// and the genuine operation-local work pool live here.
const SCHEDULED_PLAN_ARGS: usize = size_of::<NativeMnaDrivenScheduledPermitV1>()
    + size_of::<&NativeMnaDrivenScheduledPermitV1>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&PinnedF64V1>()
    + size_of::<&PinnedU64V1>()
    + size_of::<&AtomicBool>();
const SCHEDULED_PIN_BIND: usize = size_of::<ContextInner>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<&JobEntry>()
    + size_of::<&OwnerEntry>()
    + size_of::<&PinEntry>()
    + max_role(size_of::<&OwnerInner<f64>>(), size_of::<&OwnerInner<u64>>())
    + size_of::<[Key; 2]>()
    + size_of::<[u128; 2]>()
    + size_of::<&[f64]>()
    + size_of::<&[u64]>()
    + size_of::<SourceBindingError>()
    + size_of::<(usize, usize)>();
const SCHEDULED_PLAN_SCAN: usize = SCHEDULED_PLAN_ARGS
    + max_role(
        TRANSIENT_METER
            + size_of::<ScheduleProgress>()
            + size_of::<[ResourceOwnerIdV1; 2]>()
            + size_of::<[u64; 2]>()
            + size_of::<Option<f64>>()
            + size_of::<Option<u64>>()
            + size_of::<u64>() * 4
            + size_of::<usize>()
            + size_of::<NativeMnaDrivenScheduleErrorV1>(),
        size_of::<ContextInner>()
            + size_of::<NativeMnaDrivenScheduleV1>()
            + size_of::<NativeMnaDrivenScheduleBindReceiptV1>(),
    );

// Lower trajectory roles already hold the genuine rolling cursor, inner
// permit/context, normal lower arguments and accepted numerical owner
// references. The scheduled wrapper adds only its plan/selection metadata.
const SCHEDULED_PLAN_RETAINED: usize =
    size_of::<NativeMnaDrivenScheduleV1>() + size_of::<&NativeMnaDrivenScheduleV1>();
const SCHEDULED_CURSOR_DELTA: usize =
    size_of::<NativeMnaDrivenScheduledTrajectoryV1>() - size_of::<NativeMnaDrivenTrajectoryV1>();
const SCHEDULED_PULL_EXTRA: usize = SCHEDULED_PLAN_RETAINED
    + SCHEDULED_CURSOR_DELTA
    + size_of::<&mut NativeMnaDrivenScheduledTrajectoryV1>()
    + size_of::<&mut NativeMnaDrivenScheduledPermitV1>()
    + size_of::<NativeMnaDrivenScheduleSelectionReceiptV1>();
const SCHEDULED_START_EXTRA: usize = SCHEDULED_PLAN_RETAINED
    + size_of::<&mut NativeMnaDrivenScheduledPermitV1>()
    + size_of::<NativeMnaDrivenScheduleSelectionReceiptV1>();

// Before selecting, no lower invocation is live. Account for the real
// scheduled caller roles and one sequential auth or work pool, not both
// contexts. Done uniquely binds the live current pin with no selector.
const SCHEDULED_CALLER: usize = size_of::<NativeMnaDrivenScheduledTrajectoryV1>()
    + size_of::<&mut NativeMnaDrivenScheduledTrajectoryV1>()
    + size_of::<NativeMnaDrivenScheduledPermitV1>()
    + size_of::<&mut NativeMnaDrivenScheduledPermitV1>()
    + SCHEDULED_PLAN_RETAINED
    + size_of::<&JobBudgetV1>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&NativeMnaDriveProgramV1>()
    + size_of::<Option<&PinnedF64V1>>()
    + size_of::<&AtomicBool>()
    + size_of::<GmresPolicyV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>();
const SCHEDULED_CURRENT_AUTH: usize = size_of::<&NativeMnaAcceptedStateV1>()
    + size_of::<&NativeMnaAcceptedStateDescriptorV1>() * 2
    + size_of::<&PinnedF64V1>()
    + size_of::<Option<&NativeMnaDrivenAcceptedStateV1>>()
    + size_of::<u64>()
    + size_of::<Option<u64>>();
const SCHEDULED_SELECTOR: usize = SCHEDULED_CALLER
    + max_role(
        SCHEDULED_PIN_BIND + SCHEDULED_CURRENT_AUTH + size_of::<NativeMnaDrivenScheduleErrorV1>(),
        TRANSIENT_METER
            + size_of::<ScheduleProgress>()
            + size_of::<u64>() * 3
            + size_of::<usize>()
            + max_role(
                size_of::<NativeMnaDrivenScheduleErrorV1>(),
                size_of::<NativeMnaDrivenScheduleSelectionReceiptV1>(),
            ),
    );
const SCHEDULED_DONE_AUTH: usize = SCHEDULED_CALLER
    + SCHEDULED_PIN_BIND
    + SCHEDULED_CURRENT_AUTH
    + size_of::<NativeMnaDrivenScheduleErrorV1>();
const SCHEDULED_RESULT: usize = SCHEDULED_CALLER
    + size_of::<ContextInner>()
    + max_roles([
        size_of::<NativeMnaDrivenScheduledPullV1>(),
        size_of::<NativeMnaDrivenScheduledInitialReceiptV1>(),
        size_of::<NativeMnaDrivenScheduledTrajectoryErrorV1>(),
    ]);
pub const NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1: [usize; 9] = [
    SCHEDULED_PLAN_ARGS + SCHEDULED_PIN_BIND + size_of::<NativeMnaDrivenScheduleErrorV1>(),
    SCHEDULED_PLAN_SCAN,
    SCHEDULED_SELECTOR,
    SCHEDULED_DONE_AUTH,
    NATIVE_MNA_DRIVEN_TRAJECTORY_METADATA_ROLES_V1[0] + SCHEDULED_START_EXTRA,
    NATIVE_MNA_DRIVEN_TRAJECTORY_METADATA_ROLES_V1[2] + SCHEDULED_PULL_EXTRA,
    NATIVE_MNA_DRIVEN_TRAJECTORY_METADATA_ROLES_V1[3] + SCHEDULED_PULL_EXTRA,
    SCHEDULED_RESULT,
    size_of::<ResourceContextV1>()
        + size_of::<NativeMnaDrivenScheduledPermitV1>()
        + size_of::<ResourceContextQuoteV1>(),
];
pub const NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_SHELL_BYTES_V1: u64 = {
    let m = max_role(
        SHELL_BYTES as usize,
        max_roles(NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1),
    );
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};

// Entry auth and selector are sequential: the capability-call reborrow
// is never held during the paid selector. Underlying numeric permits and
// context are already priced in the trajectory/lower table.
const SCHEDULED_REPAIR_SELECTOR: usize = REPAIR_CAPABILITY
    + SCHEDULED_CALLER
    + max_role(
        SCHEDULED_PIN_BIND
            + SCHEDULED_CURRENT_AUTH
            + size_of::<NativeMnaDrivenScheduleErrorV1>()
            + REPAIR_AUTH_CALL,
        TRANSIENT_METER
            + size_of::<ScheduleProgress>()
            + size_of::<u64>() * 3
            + size_of::<usize>()
            + max_role(
                size_of::<NativeMnaDrivenScheduleErrorV1>(),
                size_of::<NativeMnaDrivenScheduleSelectionReceiptV1>(),
            ),
    );
const SCHEDULED_REPAIR_DONE: usize = SCHEDULED_DONE_AUTH + REPAIR_CAPABILITY + REPAIR_AUTH_CALL;
const SCHEDULED_REPAIR_LOWER: usize = TRAJECTORY_REPAIR_LOWER
    + SCHEDULED_PULL_EXTRA
    + size_of::<&NativeMnaPhysicalRefinementPermitV1>();
const SCHEDULED_REPAIR_RESULT: usize = SCHEDULED_CALLER
    + size_of::<ContextInner>()
    + REPAIR_CAPABILITY
    + max_roles([
        size_of::<NativeMnaDrivenScheduledPhysicalRefinementPullV1>(),
        size_of::<NativeMnaDrivenScheduledPhysicalRefinementErrorV1>(),
        size_of::<NativeMnaDrivenTrajectoryPhysicalRefinementAdvanceV1>()
            + size_of::<NativeMnaDrivenScheduleSelectionReceiptV1>(),
        size_of::<NativeMnaDrivenTrajectoryPhysicalRefinementErrorV1>()
            + size_of::<NativeMnaDrivenScheduleSelectionReceiptV1>()
            + size_of::<&NativeMnaDrivenScheduleSelectionReceiptV1>(),
        size_of::<NativeMnaDrivenScheduleErrorV1>(),
    ]);
const SCHEDULED_REPAIR_CREATE: usize = max_role(
    REPAIR_QUOTE_ARGS
        + max_role(
            SHELL_BYTES as usize,
            size_of::<Result<ResourceContextQuoteV1, E>>(),
        ),
    REPAIR_CREATE_ARGS
        + max_roles([
            SHELL_BYTES as usize + REPAIR_CREATE_ARGS + size_of::<u64>(),
            size_of::<Result<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1), E>>(),
            size_of::<
                Result<
                    (
                        ResourceContextV1,
                        NativeMnaDrivenScheduledPermitV1,
                        NativeMnaPhysicalRefinementPermitV1,
                    ),
                    E,
                >,
            >(),
        ]),
);
pub const NATIVE_MNA_DRIVEN_SCHEDULED_PHYSICAL_REFINEMENT_METADATA_ROLES_V1: [usize; 9] = [
    NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[0],
    NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[1],
    SCHEDULED_REPAIR_SELECTOR,
    SCHEDULED_REPAIR_DONE,
    NATIVE_MNA_DRIVEN_TRAJECTORY_PHYSICAL_REFINEMENT_METADATA_ROLES_V1[0] + SCHEDULED_START_EXTRA,
    SCHEDULED_REPAIR_LOWER,
    SCHEDULED_REPAIR_LOWER,
    max_role(SCHEDULED_RESULT, SCHEDULED_REPAIR_RESULT),
    SCHEDULED_REPAIR_CREATE,
];
pub const NATIVE_MNA_DRIVEN_SCHEDULED_PHYSICAL_REFINEMENT_METADATA_SHELL_BYTES_V1: u64 = {
    let m = max_role(
        SHELL_BYTES as usize,
        max_roles(NATIVE_MNA_DRIVEN_SCHEDULED_PHYSICAL_REFINEMENT_METADATA_ROLES_V1),
    );
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_mna_nonlinear_public_scope_smoke() {
        let cancel = AtomicBool::new(false);
        let limits = ResourceLimitsV1 {
            resident_bytes: 1_000_000,
            work_credits: 1_000_000,
            payload_bytes: 1_000_000,
            disk_bytes: 0,
            workers: 1,
        };
        let request = ResourceRequestV1::ExplicitV1(limits);
        let slots = LedgerSlotsV1 {
            jobs: 2,
            owners: 64,
            reservations: 24,
            pins: 64,
            metadata_bytes: 1_000_000,
        };
        let (ctx, mut permit) =
            create_native_mna_nonlinear_context_v1(request, slots, &cancel).unwrap();
        let job = ctx.open_job(limits, &cancel).unwrap();
        let na = u64::MAX;
        let (r, _) = job
            .import_u64(&[0, 0, 1, na, na, 2, 0, 1, na, na], &cancel)
            .unwrap();
        let (p, _) = job.import_f64(&[1., -2.], &cancel).unwrap();
        let (x, _) = job.import_f64(&[0.], &cancel).unwrap();
        let src = job.bind_native_mna_source_v1(1, &r, &p, &cancel).unwrap();
        let st = job.compile_native_mna_structure_v1(&src, &cancel).unwrap();
        let ev = job.evaluate_native_mna_v1(&st, &x, &cancel).unwrap();
        let gmres = GmresPolicyV1 {
            restart: 1,
            max_iterations: 2,
            relative_tolerance: 2e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-10,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        };
        let policy = NativeMnaNonlinearPolicyV1 {
            direction_profile: NativeMnaDirectionProfileV1::Unprojected,
            tolerance: NativeMnaCorrectionToleranceV1 {
                absolute_a: 0.5,
                absolute_v: 0.,
            },
            scales: NativeMnaMeritScaleV1 {
                scale_a: 1.,
                scale_v: 1.,
            },
            initial_damping: 0.5,
            minimum_damping: 0.125,
            max_accepted_iterations: 2,
            max_backtracks_per_direction: 0,
        };
        let before = ctx.snapshot().unwrap();
        let outcome = job
            .solve_native_mna_v1(&mut permit, &ev, gmres, policy, &cancel)
            .unwrap();
        let NativeMnaNonlinearOutcomeV1::WithinRepresentedTolerance { iterate, receipt } = outcome
        else {
            panic!("expected actual corrected state")
        };
        assert_eq!(iterate.as_slice(), &[1.5]);
        assert_eq!(receipt.counts.directions_completed, 2);
        assert_eq!(receipt.counts.accepted_iterations, 2);
        assert_eq!(receipt.counts.trials_completed, 2);
        assert_eq!(receipt.work.candidate_scale, 8);
        assert_eq!(receipt.work.candidate_add, 14);
        assert_eq!(
            receipt.final_decision.unwrap().outcome,
            NativeMnaNonlinearDecisionOutcomeV1::WithinRepresentedTolerance
        );
        assert_eq!(x.as_slice(), &[0.]);
        drop(iterate);
        assert_eq!(
            ctx.snapshot().unwrap().committed_bytes,
            before.committed_bytes
        );
        let (solved, _) = job.import_f64(&[2.], &cancel).unwrap();
        let ev2 = job.evaluate_native_mna_v1(&st, &solved, &cancel).unwrap();
        let result = job
            .solve_native_mna_v1(&mut permit, &ev2, gmres, policy, &cancel)
            .unwrap();
        let NativeMnaNonlinearOutcomeV1::InitialWithinRepresentedTolerance { receipt } = result
        else {
            panic!("expected zero direction")
        };
        assert_eq!(receipt.counts, NativeMnaNonlinearCountsV1::default());
        assert_eq!(receipt.final_x_owner_id, solved.owner_id());
        assert_eq!(receipt.work.initial_check, 20);
    }

    #[test]
    fn native_mna_correction_public_smoke() {
        let cancel = AtomicBool::new(false);
        let limits = ResourceLimitsV1 {
            resident_bytes: 1_000_000,
            work_credits: 1_000_000,
            payload_bytes: 1_000_000,
            disk_bytes: 0,
            workers: 1,
        };
        let ctx = create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(limits),
            LedgerSlotsV1 {
                jobs: 2,
                owners: 64,
                reservations: 24,
                pins: 64,
                metadata_bytes: 1_000_000,
            },
            &cancel,
        )
        .unwrap();
        let job = ctx.open_job(limits, &cancel).unwrap();
        // Mixed source with independent branch current and nonsymmetric VCCS.
        let na = u64::MAX;
        let (r, _) = job
            .import_u64(
                &[
                    0, 0, 1, na, na, 0, 1, 2, na, na, 1, 0, 2, na, na, 3, 1, 2, 0, 2, 2, 2, 1, na,
                    na,
                ],
                &cancel,
            )
            .unwrap();
        let (p, _) = job.import_f64(&[2., 1., 2., 0.25, 0.25], &cancel).unwrap();
        let (x, _) = job.import_f64(&[1., 1., 0.125], &cancel).unwrap();
        let source = job.bind_native_mna_source_v1(2, &r, &p, &cancel).unwrap();
        let structure = job
            .compile_native_mna_structure_v1(&source, &cancel)
            .unwrap();
        let evaluation = job.evaluate_native_mna_v1(&structure, &x, &cancel).unwrap();
        let before = ctx.snapshot().unwrap();
        let policy = GmresPolicyV1 {
            restart: 3,
            max_iterations: 9,
            relative_tolerance: 1e-15,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-6,
            breakdown_tolerance: 0.,
            pivot_tolerance: 0.,
        };
        let tolerance = NativeMnaCorrectionToleranceV1 {
            absolute_a: 2f64.powi(-38),
            absolute_v: 2f64.powi(-38),
        };
        // An explicitly zero breakdown threshold requires an exactly zero
        // fourth Arnoldi vector in dimension three. A rounded nonzero vector
        // must not be accepted when it fails the basis orthogonality check.
        let error = job
            .correct_native_mna_once_v1(
                &evaluation,
                policy,
                NativeMnaCorrectionPolicyV1 {
                    direction_profile: NativeMnaDirectionProfileV1::Unprojected,
                    damping: 1.,
                    acceptance: NativeMnaCorrectionAcceptanceV1::RepresentedTolerance(tolerance),
                },
                &cancel,
            )
            .err()
            .expect("zero breakdown policy must refuse rounded nonorthogonal basis");
        assert_eq!(error.stage, NativeMnaCorrectionStageV1::Solve);
        assert!(matches!(
            error.cause,
            NativeMnaCorrectionCauseV1::Gmres(GmresErrorV1::Numerical {
                code: GmresNumericalCodeV1::Orthogonality,
                operation: "basis_dot",
                ..
            })
        ));
        assert_eq!(error.completed.solver, None);
        assert_eq!(error.completed.original_audit, None);
        assert_eq!(error.completed.candidate_add, None);
        assert_eq!(error.completed.reevaluation, None);
        assert_eq!(x.as_slice(), &[1., 1., 0.125]);
        let refused = ctx.snapshot().unwrap();
        assert_eq!(refused.committed_bytes, before.committed_bytes);
        assert_eq!(refused.live_owners, before.live_owners);
        assert_eq!(refused.live_reservations, before.live_reservations);
        assert_eq!(refused.live_pin_slots, before.live_pin_slots);
        // Separate explicit caller policy from the independently preregistered
        // numerical case: positive relative breakdown threshold handles
        // rounding-scale happy breakdown. No automatic solver retry/fallback.
        let policy = GmresPolicyV1 {
            restart: 3,
            max_iterations: 100,
            relative_tolerance: 2e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-10,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        };
        let (candidate, receipt) = job
            .correct_native_mna_once_v1(
                &evaluation,
                policy,
                NativeMnaCorrectionPolicyV1 {
                    direction_profile: NativeMnaDirectionProfileV1::Unprojected,
                    damping: 1.,
                    acceptance: NativeMnaCorrectionAcceptanceV1::RepresentedTolerance(tolerance),
                },
                &cancel,
            )
            .unwrap();
        for (&actual, want) in candidate.as_slice().iter().zip([2., 0.5, -0.75]) {
            assert!((actual - want).abs() < 1e-12);
        }
        assert_eq!(receipt.candidate_owner_id, candidate.owner_id());
        assert_eq!(receipt.original_audit.checked_rows, 3);
        assert_eq!(receipt.candidate_scale, None);
        let NativeMnaTrialAcceptanceReceiptV1::WithinRepresentedTolerance(verification) =
            receipt.acceptance
        else {
            panic!("wrong acceptance")
        };
        assert!(f64::from_bits(verification.max_ampere_upper_bits) <= tolerance.absolute_a);
        assert!(f64::from_bits(verification.max_volt_upper_bits) <= tolerance.absolute_v);
        assert_eq!(x.as_slice(), &[1., 1., 0.125]);
        drop(candidate);
        // Separate explicit half-damped trial against the same actual model.
        TEST_MNA_CORRECTION_CANDIDATE_PROBE.with(|p| {
            *p.borrow_mut() = Some(Box::new(|o| {
                assert_eq!(o.direction.len(), 3);
                assert_eq!(o.candidate.len(), 3);
                assert!(o.direction.iter().chain(o.candidate).all(|v| v.is_finite()));
            }))
        });
        let (candidate, receipt) = job
            .correct_native_mna_once_v1(
                &evaluation,
                policy,
                NativeMnaCorrectionPolicyV1 {
                    direction_profile: NativeMnaDirectionProfileV1::Unprojected,
                    damping: 0.5,
                    acceptance: NativeMnaCorrectionAcceptanceV1::StrictRepresentedDescent(
                        NativeMnaMeritScaleV1 {
                            scale_a: 1.,
                            scale_v: 1.,
                        },
                    ),
                },
                &cancel,
            )
            .unwrap();
        TEST_MNA_CORRECTION_CANDIDATE_PROBE.with(|p| *p.borrow_mut() = None);
        let compact = receipt.candidate_scale.unwrap();
        assert_eq!(compact.prepaid, 12);
        let NativeMnaTrialAcceptanceReceiptV1::AcceptedForContinuation(merit) = receipt.acceptance
        else {
            panic!("wrong acceptance")
        };
        assert_eq!(merit.work.authorized, 36 * 3 + 128);
        for (&actual, want) in candidate.as_slice().iter().zip([1.5, 0.75, -0.3125]) {
            assert!((actual - want).abs() < 1e-12);
        }
        assert_eq!(x.as_slice(), &[1., 1., 0.125]);
        drop(candidate);
        let trial_policy = NativeMnaCorrectionPolicyV1 {
            direction_profile: NativeMnaDirectionProfileV1::Unprojected,
            damping: 1.,
            acceptance: NativeMnaCorrectionAcceptanceV1::RepresentedTolerance(tolerance),
        };
        let (delta, prefix) = job
            .correct_mna_solve_prefix(evaluation.view(), policy, &trial_policy, &cancel)
            .unwrap();
        let id = delta.owner_id();
        assert_eq!(id, prefix.solver.owner);
        let retained = ctx.snapshot().unwrap();
        for (damping, want) in [(1., [2., 0.5, -0.75]), (0.5, [1.5, 0.75, -0.3125])] {
            let (candidate, scale, add) = job
                .apply_direction(
                    evaluation.view(),
                    DirectionLease::Borrowed(&delta),
                    damping,
                    &prefix,
                    &cancel,
                )
                .unwrap();
            assert_eq!(
                scale.map(|r| r.prepaid),
                if damping == 1. { None } else { Some(12) }
            );
            assert_eq!(add.work_credits, 21);
            for (&actual, expected) in candidate.as_slice().iter().zip(want) {
                assert!((actual - expected).abs() < 1e-12);
            }
            assert_eq!(delta.owner_id(), id);
            assert_eq!(x.as_slice(), &[1., 1., 0.125]);
            drop(candidate);
            assert_eq!(
                ctx.snapshot().unwrap().committed_bytes,
                retained.committed_bytes
            );
        }
        drop(delta);
        assert_eq!(
            ctx.snapshot().unwrap().committed_bytes,
            before.committed_bytes
        );
    }
}

#[cfg(test)]
mod retained_scale_v {
    //! Real 100k mixed nonlinear network, one actual solve, two borrowed trials.
    //! Private test only: no new controller/public API or performance claim.
    use super::*;
    use crate::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
    use std::sync::atomic::AtomicBool;
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };
    static NO: AtomicBool = AtomicBool::new(false);
    fn live(c: &ResourceContextV1) -> (u64, u64, u32, u32, u32) {
        let a = c.snapshot().unwrap();
        (
            a.committed_bytes,
            a.pending_bytes,
            a.live_owners,
            a.live_reservations,
            a.live_pin_slots,
        )
    }
    struct Clear;
    impl Drop for Clear {
        fn drop(&mut self) {
            TEST_PROBE.with(|p| {
                p.replace(None);
            });
            TEST_MNA_CORRECTION_AUDIT_PROBE.with(|p| {
                p.replace(None);
            });
            TEST_MNA_CORRECTION_CANDIDATE_PROBE.with(|p| {
                p.replace(None);
            });
        }
    }
    #[test]
    fn independent_d3b_100k_retained_direction_v() {
        const N: u64 = 100_000;
        const HIGH: u64 = 54_048;
        const PAYLOAD: u64 = 16_000_000;
        let lim = ResourceLimitsV1 {
            resident_bytes: 64 << 20,
            work_credits: 800_000_000,
            payload_bytes: 32 << 20,
            disk_bytes: 0,
            workers: 1,
        };
        let c = create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(lim),
            LedgerSlotsV1 {
                jobs: 2,
                owners: 96,
                reservations: 48,
                pins: 128,
                metadata_bytes: u64::MAX,
            },
            &NO,
        )
        .unwrap();
        let j = c.open_job(lim, &NO).unwrap();
        let inj = |i: u64| if i < HIGH { 10.0f64 } else { 5.0 };
        let mut rr = Vec::with_capacity(15 * N as usize);
        let mut pp = Vec::with_capacity(4 * N as usize);
        for i in (0..N).rev() {
            rr.extend([
                0,
                i,
                N,
                u64::MAX,
                u64::MAX,
                6,
                i,
                N,
                u64::MAX,
                u64::MAX,
                2,
                N,
                i,
                u64::MAX,
                u64::MAX,
            ]);
            pp.extend([1., 1., 1., inj(i)]);
        }
        let (t, _) = j.import_u64(&rr, &NO).unwrap();
        let (m, _) = j.import_f64(&pp, &NO).unwrap();
        drop(rr);
        drop(pp);
        let (x, _) = j.import_f64(&vec![0.; N as usize], &NO).unwrap();
        assert_eq!(c.snapshot().unwrap().payload_spent, PAYLOAD);
        let src = j.bind_native_mna_source_v1(N, &t, &m, &NO).unwrap();
        let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ar = a.receipt();
        assert_eq!(
            (
                ar.source.nodes,
                ar.source.devices,
                ar.terms,
                ar.structural_nnz,
                ar.max_col_len
            ),
            (N, 3 * N, 2 * N, N, 1)
        );
        let ev = j.evaluate_native_mna_v1(&a, &x, &NO).unwrap();
        let er = ev.receipt();
        assert_eq!(
            er.descriptor.coordinate_storage,
            NativeMnaCoordinateStorageV1::BorrowedStructure
        );
        assert_eq!(er.descriptor.numeric_coordinate_owner_ids, ar.owner_ids);
        for i in 0..N as usize {
            assert_eq!(ev.col_ptr().as_slice()[i], i as u64);
            assert_eq!(ev.row_idx().as_slice()[i], i as u64);
            assert_eq!(
                ev.residual().as_slice()[i].to_bits(),
                (-inj(i as u64)).to_bits()
            );
            assert_eq!(ev.residual_sum_error().as_slice()[i].to_bits(), 0);
            assert_eq!(ev.jacobian_values().as_slice()[i].to_bits(), 2f64.to_bits());
        }
        assert_eq!(ev.col_ptr().as_slice()[N as usize], N);
        // Independent exact norm proof: 4*54048+45952=262144=512².
        // b normalized is 5 or2.5 and Jnormalized=I, so norm1280 and
        // exact binary64 basis entries 1/256,1/512. One actual iteration.
        let solver = GmresPolicyV1 {
            restart: 1,
            max_iterations: 1,
            relative_tolerance: 2e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-10,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        };
        let scales = NativeMnaMeritScaleV1 {
            scale_a: 1.,
            scale_v: 1.,
        };
        let policy = NativeMnaCorrectionPolicyV1 {
            direction_profile: NativeMnaDirectionProfileV1::Unprojected,
            damping: 1.,
            acceptance: NativeMnaCorrectionAcceptanceV1::StrictRepresentedDescent(scales),
        };
        let seen = Rc::new(Cell::new(0));
        let s = seen.clone();
        TEST_MNA_CORRECTION_AUDIT_PROBE.with(|p| {
            p.replace(Some(Box::new(
                move |o: MnaCorrectionAuditObservationV1<'_>| {
                    s.set(s.get() + 1);
                    assert_eq!(o.candidate.len(), N as usize);
                    for (i, v) in o.candidate.iter().enumerate() {
                        assert_eq!(
                            v.to_bits(),
                            (if i < HIGH as usize { 5f64 } else { 2.5f64 }).to_bits()
                        );
                    }
                },
            )));
        });
        let app = Rc::new(Cell::new(0u64));
        let u = app.clone();
        TEST_MNA_CORRECTION_CANDIDATE_PROBE.with(|p| {
            p.replace(Some(Box::new(
                move |o: MnaCorrectionCandidateObservationV1<'_>| {
                    let k = u.get();
                    u.set(k + 1);
                    assert!(k < 2);
                    assert_eq!(o.direction.len(), N as usize);
                    assert_eq!(o.candidate.len(), N as usize);
                    for i in 0..N as usize {
                        let d = if i < HIGH as usize { 5f64 } else { 2.5f64 };
                        let e = if k == 0 { d } else { 0.5 * d };
                        assert_eq!(o.direction[i].to_bits(), e.to_bits());
                        assert_eq!(o.candidate[i].to_bits(), e.to_bits());
                    }
                },
            )));
        });
        let adds = Rc::new(RefCell::new(Vec::new()));
        let v = adds.clone();
        let scale_ids = Rc::new(RefCell::new(Vec::new()));
        let r = scale_ids.clone();
        TEST_PROBE.with(|p| {
            p.replace(Some(Box::new(move |e| match e {
                TestPoint::MnaCorrectionBeforeCandidateAdd {
                    damping_bits,
                    direction_owner_id,
                } => v.borrow_mut().push((damping_bits, direction_owner_id)),
                TestPoint::MnaCorrectionBeforeCandidateScale {
                    damping_bits,
                    delta_owner_id,
                } => r.borrow_mut().push((damping_bits, delta_owner_id)),
                _ => {}
            })));
        });
        let guard = Clear;
        let before = live(&c);
        let (delta, prefix) = j
            .correct_mna_solve_prefix(ev.view(), solver, &policy, &NO)
            .unwrap();
        let id = delta.owner_id();
        assert_eq!(prefix.solver.owner, id);
        assert_eq!(prefix.solver.progress.iterations, 1);
        assert_eq!(
            prefix.solver.progress.rhs_norm_bits,
            Some(1280f64.to_bits())
        );
        assert_eq!(prefix.solver.progress.residual_norm_bits, Some(0));
        let held = live(&c);
        assert_eq!(held.0, before.0 + delta.capacity_bytes());
        assert_eq!(held.2, before.2 + 1);
        assert_eq!(held.4, before.4 + 1);
        assert_eq!(seen.get(), 1);
        let mut candidate_ids = Vec::new();
        // MP150 independently computed F(v)=v+exp(v)-1-I and J=1+exp(v)
        // rounded once; ordinary D1a law tolerance plus actual F sum error.
        const F: [[u64; 2]; 2] = [
            [0x4061cd389970338f, 0x40215d6fd931e0bb],
            [0x400d75bf64c782ec, 0xbff4278e249e0a20],
        ];
        const J: [[u64; 2]; 2] = [
            [0x4062ad389970338f, 0x402a5d6fd931e0bb],
            [0x402a5d6fd931e0bb, 0x4011f61c76d87d78],
        ];
        for (k, lambda) in [1f64, 0.5f64].into_iter().enumerate() {
            let p = c.snapshot().unwrap();
            let (candidate, scale, add) = j
                .apply_direction(
                    ev.view(),
                    DirectionLease::Borrowed(&delta),
                    lambda,
                    &prefix,
                    &NO,
                )
                .unwrap();
            let b = c.snapshot().unwrap();
            assert_eq!(
                b.work_spent - p.work_spent,
                if k == 0 {
                    7 * u128::from(N)
                } else {
                    11 * u128::from(N)
                }
            );
            assert_eq!(
                b.allocator_attempts - p.allocator_attempts,
                if k == 0 { 1 } else { 2 }
            );
            assert_eq!(
                b.accepted_allocations - p.accepted_allocations,
                if k == 0 { 1 } else { 2 }
            );
            assert_eq!(b.payload_spent, p.payload_spent);
            assert_eq!(add.owner, candidate.owner_id());
            assert_eq!(add.work_credits, 7 * u128::from(N));
            assert_ne!(candidate.owner_id(), id);
            assert!(!candidate_ids.contains(&candidate.owner_id()));
            candidate_ids.push(candidate.owner_id());
            if k == 0 {
                assert!(scale.is_none());
                assert_eq!(adds.borrow()[k], (lambda.to_bits(), id));
                assert!(scale_ids.borrow().is_empty());
            } else {
                let sc = scale.expect("actual Scale");
                assert_eq!(sc.prepaid, 4 * u128::from(N));
                assert_eq!(adds.borrow()[k], (lambda.to_bits(), sc.owner_id));
                assert_ne!(sc.owner_id, id);
                assert_eq!(*scale_ids.borrow(), vec![(lambda.to_bits(), id)]);
            }
            assert_eq!(b.committed_bytes, held.0 + candidate.capacity_bytes());
            assert_eq!(b.live_owners, held.2 + 1);
            assert_eq!(b.live_pin_slots, held.4 + 1);
            for i in 0..N as usize {
                assert_eq!(
                    delta.as_slice()[i].to_bits(),
                    (inj(i as u64) * 0.5).to_bits()
                );
                assert_eq!(
                    candidate.as_slice()[i].to_bits(),
                    (inj(i as u64) * 0.5 * lambda).to_bits()
                );
                assert_eq!(x.as_slice()[i].to_bits(), 0);
            }
            assert_eq!(seen.get(), 1);
            assert_eq!(app.get(), (k + 1) as u64);
            assert_eq!(ev.receipt(), er);
            // Genuine explicit evaluation, separate from shared apply helper.
            let re = j.evaluate_parts(&a, &candidate, &NO).unwrap();
            let view = re.view(&a, &candidate, NativeMnaEvaluationModeV1::Static);
            let receipt = view.receipt();
            assert_eq!(receipt.descriptor.x_owner_id, candidate.owner_id());
            assert_eq!(
                receipt.descriptor.numeric_coordinate_owner_ids,
                ar.owner_ids
            );
            for i in 0..N as usize {
                let q = usize::from(i >= HIGH as usize);
                let f = view.residual().as_slice()[i];
                let e = view.residual_sum_error().as_slice()[i];
                let g = view.jacobian_values().as_slice()[i];
                let expect = f64::from_bits(F[k][q]);
                let gj = f64::from_bits(J[k][q]);
                let allowance = 128.
                    * f64::EPSILON
                    * (f.abs() + 2. * inj(i as u64) + candidate.as_slice()[i].abs())
                    + e;
                assert!((f - expect).abs() <= allowance, "actual row {i}");
                assert!((g - gj).abs() <= 128. * f64::EPSILON * gj);
            }
            let completed = NativeMnaCorrectionPaidV1 {
                reevaluation: Some(receipt.work.prepaid),
                ..prefix.paid_after_add(scale, &add)
            };
            let merit = match verify_merit(&j, ev.view(), view, scales, &NO, completed) {
                Err(e) if k == 0 => match e.cause {
                    NativeMnaCorrectionCauseV1::MeritRejected {
                        code: NativeMnaCorrectionCodeV1::MeritNotDecreased,
                        receipt,
                    } => receipt,
                    other => panic!("unexpected actual overshoot refusal {other:?}"),
                },
                Ok(r) if k == 1 => r,
                other => panic!("expected full reject/half descend, got {other:?}"),
            };
            assert_eq!(merit.checked_rows, N);
            assert_eq!(merit.work.prepaid, 36 * u128::from(N) + 128);
            assert_eq!(merit.bounds.old_lower_bits, [10f64.to_bits(), 0]);
            assert_eq!(merit.bounds.old_upper_bits, [10f64.to_bits(), 0]);
            let lo = f64::from_bits(merit.bounds.new_lower_bits[0]);
            let hi = f64::from_bits(merit.bounds.new_upper_bits[0]);
            if k == 0 {
                assert!(142. < lo && lo <= hi && hi < 143.)
            } else {
                assert!(3.6 < lo && lo <= hi && hi < 4.)
            }
            println!("D3b 100k actual retained direction trial lambda={lambda} merit={lo}..{hi}");
            drop(re);
            drop(candidate);
            assert_eq!(live(&c), held);
            assert_eq!(delta.owner_id(), id);
        }
        assert_eq!(seen.get(), 1);
        assert_eq!(app.get(), 2);
        drop(guard);
        drop(delta);
        assert_eq!(live(&c), before);
        let done = c.snapshot().unwrap();
        assert_eq!(done.payload_spent, PAYLOAD);
        assert!(done.peak_resident_bytes <= lim.resident_bytes);
        println!(
            "D3b 100k actual one solve / two trials, peak={} work={} payload={}",
            done.peak_resident_bytes, done.work_spent, done.payload_spent
        );
        drop(ev);
        drop(a); /* source only borrows pins; its final use ended above. */
        drop(x);
        drop(m);
        drop(t);
        assert_eq!(live(&c), (0, 0, 0, 0, 0));
    }
}
