//! One genuine, private step-doubling trial; all lower trajectories use the
//! existing driven BE acceptance transaction and its immutable current predictor.
use super::*;
mod controller;
pub use controller::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaAdaptiveBeToleranceV1 {
    pub absolute_v: f64,
    pub absolute_a: f64,
    pub relative: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaAdaptiveBeUnitV1 {
    Voltage,
    Ampere,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaAdaptiveBeSampleKindV1 {
    Exact,
    Interpolated,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaAdaptiveBeGridV1 {
    pub previous_time_bits: u64,
    pub target_time_bits: u64,
    pub midpoint_time_bits: u64,
    pub full_h_bits: u64,
    pub half_h_bits: u64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaAdaptiveBeStepSummaryV1 {
    pub lineage_id: u64,
    pub predecessor_lineage_id: u64,
    pub step_index: u64,
    pub time_bits: u64,
    pub h_bits: u64,
    pub x_owner_id: ResourceOwnerIdV1,
    pub disposition: NativeMnaInitialAcceptanceDispositionV1,
    pub nonlinear_counts: NativeMnaNonlinearCountsV1,
    pub sample_kind: NativeMnaAdaptiveBeSampleKindV1,
    pub lower_knot_index: u64,
    pub upper_knot_index: u64,
    pub max_kcl_relative: f64,
    pub max_voltage_source_relative: f64,
    pub max_storage_relative: f64,
    pub power_balance_w: f64,
    pub energy_balance_j: f64,
    pub physical_authorized: u128,
    /// Actual full endpoint audit, copied from the same accepted lower receipt.
    pub physical: NativeMnaPhysicalReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaAdaptiveBeWitnessV1 {
    pub index: u64,
    pub unit: NativeMnaAdaptiveBeUnitV1,
    pub coarse_bits: u64,
    pub fine_bits: u64,
    pub difference_upper_bits: u64,
    pub threshold_lower_bits: u64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NativeMnaAdaptiveBeTrialReceiptV1 {
    pub grid: Option<NativeMnaAdaptiveBeGridV1>,
    /// Actual completed coarse, midpoint, fine lower receipts (summarized).
    pub steps: [Option<NativeMnaAdaptiveBeStepSummaryV1>; 3],
    pub preflight: Option<WorkPrepayReceiptV1>,
    pub comparison: Option<WorkPrepayReceiptV1>,
    pub publication: Option<WorkPrepayReceiptV1>,
    pub checked_coordinates: u64,
    /// Greatest exact ratio of the two represented outward bounds; first tie.
    pub worst: Option<NativeMnaAdaptiveBeWitnessV1>,
}
#[derive(Debug)]
// Genuine inline tokens avoid unmetered boxed ownership.
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaAdaptiveBeOutcomeV1<'j> {
    Accepted {
        midpoint: NativeMnaDrivenAcceptedStateV1<'j>,
        final_state: NativeMnaDrivenAcceptedStateV1<'j>,
    },
    Rejected,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaAdaptiveBeStageV1 {
    Entry,
    Bind,
    Preflight,
    Coarse,
    Midpoint,
    Fine,
    Compare,
    Publish,
}
use NativeMnaAdaptiveBeStageV1 as Stage;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaAdaptiveBeCodeV1 {
    InvalidTolerance,
    NonFiniteTarget,
    NonIncreasingTarget,
    InvalidStep,
    UnequalHalfSteps,
    StepIndexExhausted,
    LineageExhausted,
    EstimateArithmetic,
    Invariant,
}
use NativeMnaAdaptiveBeCodeV1 as Code;
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaAdaptiveBeCauseV1 {
    Input {
        code: NativeMnaAdaptiveBeCodeV1,
        index: Option<u64>,
        raw_bits: Option<u64>,
    },
    Ledger {
        error: ResourceLedgerErrorV1,
    },
    Lower {
        error: NativeMnaDrivenAcceptanceErrorV1,
    },
}
use NativeMnaAdaptiveBeCauseV1 as Cause;
#[derive(Debug, PartialEq)]
pub struct NativeMnaAdaptiveBeTrialErrorV1 {
    pub stage: NativeMnaAdaptiveBeStageV1,
    pub cause: NativeMnaAdaptiveBeCauseV1,
    pub completed: NativeMnaAdaptiveBeTrialReceiptV1,
    pub active_work: Option<WorkPrepayReceiptV1>,
}
type Trial<T> = Result<T, NativeMnaAdaptiveBeTrialErrorV1>;
type Receipt = NativeMnaAdaptiveBeTrialReceiptV1;

#[derive(Debug)]
pub struct NativeMnaAdaptiveBePermitV1 {
    driven: NativeMnaDrivenPermitV1,
}
impl NativeMnaAdaptiveBePermitV1 {
    /// Initial or later BDF2 use the exact same lower authority/lineage.
    pub fn driven_mut(&mut self) -> &mut NativeMnaDrivenPermitV1 {
        &mut self.driven
    }
}
impl Receipt {
    fn fail(
        &self,
        stage: Stage,
        cause: Cause,
        active_work: Option<WorkPrepayReceiptV1>,
    ) -> NativeMnaAdaptiveBeTrialErrorV1 {
        NativeMnaAdaptiveBeTrialErrorV1 {
            stage,
            cause,
            completed: *self,
            active_work,
        }
    }
}
fn input(code: Code, index: Option<u64>, raw_bits: Option<u64>) -> Cause {
    Cause::Input {
        code,
        index,
        raw_bits,
    }
}

fn action(
    work: &mut WorkPrepayV1<'_, '_>,
    cancel: &AtomicBool,
    receipt: &Receipt,
    stage: Stage,
    index: Option<u64>,
    cost: u64,
) -> Trial<()> {
    #[cfg(test)]
    checkpoint(TestPoint::MnaAdaptiveBeBeforeAction { stage, index, cost });
    work.charge(cost)
        .map_err(|error| receipt.fail(stage, Cause::Ledger { error }, Some(work.receipt())))?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaAdaptiveBeAfterAction {
        stage,
        index,
        cost,
        work: work.receipt(),
    });
    check_cancel(cancel)
        .map_err(|error| receipt.fail(stage, Cause::Ledger { error }, Some(work.receipt())))?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaAdaptiveBeBeforeData { stage, index, cost });
    #[cfg(not(test))]
    let _ = index;
    check_cancel(cancel)
        .map_err(|error| receipt.fail(stage, Cause::Ledger { error }, Some(work.receipt())))
}

fn seal(
    work: WorkPrepayV1<'_, '_>,
    cancel: &AtomicBool,
    receipt: &Receipt,
    stage: Stage,
) -> Trial<WorkPrepayReceiptV1> {
    let before = work.receipt();
    #[cfg(test)]
    checkpoint(TestPoint::MnaAdaptiveBeBeforeSeal { stage });
    let paid = work
        .seal()
        .map_err(|error| receipt.fail(stage, Cause::Ledger { error }, Some(before)))?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaAdaptiveBeAfterSeal { stage, work: paid });
    check_cancel(cancel)
        .map_err(|error| receipt.fail(stage, Cause::Ledger { error }, Some(paid)))?;
    Ok(paid)
}

// Authentic borrowed input/pin/permit validation, no paid scalar read.
fn authenticate(
    job: &JobBudgetV1,
    permit: &NativeMnaAdaptiveBePermitV1,
    structure: &NativeMnaStructureV1<'_>,
    program: &NativeMnaDriveProgramV1<'_, '_>,
    previous: &NativeMnaDrivenAcceptedStateV1<'_>,
    cancel: &AtomicBool,
    receipt: &Receipt,
) -> Trial<()> {
    let completed = NativeMnaInitialAcceptanceCompletedV1::default();
    let mut guard = job
        .ctx
        .admission(cancel)
        .map_err(|error| receipt.fail(Stage::Entry, Cause::Ledger { error }, None))?;
    guard
        .job(job.key)
        .map_err(|error| receipt.fail(Stage::Entry, Cause::Ledger { error }, None))?;
    let lower = |stage, error| receipt.fail(stage, Cause::Lower { error }, None);
    if !Arc::ptr_eq(&job.ctx, &permit.driven.transient.nonlinear.context)
        || !Arc::ptr_eq(&job.ctx, &permit.driven.pwl.context)
    {
        return Err(lower(
            Stage::Entry,
            completed
                .fail(AS::Entry, AC::WrongPermitContext, None)
                .into(),
        ));
    }
    job.authenticate_mna_structure_pins(structure, &mut guard)
        .map_err(|(op, error)| {
            lower(
                Stage::Bind,
                completed
                    .fail(AS::Bind, initial_bind_error(op, error), None)
                    .into(),
            )
        })?;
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
        return Err(lower(
            Stage::Bind,
            completed
                .fail(
                    AS::Bind,
                    initial_input(AO::Structure, ACode::WrongSource, None),
                    None,
                )
                .into(),
        ));
    }
    job.authenticate_accepted_history(
        &mut guard,
        sr,
        &previous.state,
        AO::PreviousState,
        permit.driven.transient.next_lineage,
        &completed,
    )
    .map_err(|error| lower(Stage::Bind, error.into()))?;
    job.authenticate_driven_program(structure, program, &mut guard)
        .map_err(|error| {
            lower(
                Stage::Bind,
                NativeMnaDrivenAcceptanceErrorV1::Program { error },
            )
        })?;
    if &previous.program != program.descriptor_ref() {
        return Err(lower(
            Stage::Bind,
            completed
                .fail(
                    AS::Bind,
                    initial_input(AO::PreviousState, ACode::WrongSource, None),
                    None,
                )
                .into(),
        ));
    }
    Ok(())
}

const PREFLIGHT: u64 = 64;
const COORDINATE: u64 = 64;
const PUBLICATION: u64 = 64;

// Shared represented time geometry; N3a retains its prior paid validation
// order and the exact same error/raw witness. The controller separately pays
// every proposal it actually evaluates.
fn grid_geometry(
    previous_time_bits: u64,
    target: f64,
) -> Result<NativeMnaAdaptiveBeGridV1, (Code, Option<u64>)> {
    let t0 = f64::from_bits(previous_time_bits);
    if !target.is_finite() {
        return Err((Code::NonFiniteTarget, Some(target.to_bits())));
    }
    if target <= t0 {
        return Err((Code::NonIncreasingTarget, Some(target.to_bits())));
    }
    let h = target - t0;
    if !h.is_finite() || h <= 0. {
        return Err((Code::InvalidStep, Some(h.to_bits())));
    }
    let mid = t0 + h * 0.5;
    let left = mid - t0;
    let right = target - mid;
    if !mid.is_finite()
        || mid <= t0
        || mid >= target
        || !left.is_finite()
        || left <= 0.
        || left != right
        || !exact_product_equal(left, 2., h)
    {
        return Err((Code::UnequalHalfSteps, Some(mid.to_bits())));
    }
    Ok(NativeMnaAdaptiveBeGridV1 {
        previous_time_bits,
        target_time_bits: target.to_bits(),
        midpoint_time_bits: mid.to_bits(),
        full_h_bits: h.to_bits(),
        half_h_bits: left.to_bits(),
    })
}

fn preflight(
    job: &JobBudgetV1,
    permit: &NativeMnaAdaptiveBePermitV1,
    previous: &NativeMnaDrivenAcceptedStateV1<'_>,
    target: f64,
    tolerance: NativeMnaAdaptiveBeToleranceV1,
    cancel: &AtomicBool,
    receipt: &mut Receipt,
) -> Trial<NativeMnaAdaptiveBeGridV1> {
    let stage = Stage::Preflight;
    let mut work = WorkPrepayV1::with_ceiling(job, cancel, u128::from(PREFLIGHT));
    action(&mut work, cancel, receipt, stage, None, PREFLIGHT)?;
    let bad = |code, index, raw_bits| {
        receipt.fail(stage, input(code, index, raw_bits), Some(work.receipt()))
    };
    for (i, v) in [
        tolerance.absolute_v,
        tolerance.absolute_a,
        tolerance.relative,
    ]
    .into_iter()
    .enumerate()
    {
        if !v.is_finite() || (i < 2 && v <= 0.) || (i == 2 && v < 0.) {
            return Err(bad(
                Code::InvalidTolerance,
                Some(i as u64),
                Some(v.to_bits()),
            ));
        }
    }
    let d = &previous.state.descriptor;
    let grid =
        grid_geometry(d.time_bits, target).map_err(|(code, raw_bits)| bad(code, None, raw_bits))?;
    if d.step_index.checked_add(2).is_none() {
        return Err(bad(Code::StepIndexExhausted, None, Some(d.step_index)));
    }
    if permit
        .driven
        .transient
        .next_lineage
        .checked_add(3)
        .is_none()
    {
        return Err(bad(
            Code::LineageExhausted,
            None,
            Some(permit.driven.transient.next_lineage),
        ));
    }
    let paid = seal(work, cancel, receipt, stage)?;
    receipt.grid = Some(grid);
    receipt.preflight = Some(paid);
    Ok(grid)
}

fn summarize(r: &NativeMnaDrivenAcceptanceReceiptV1) -> Option<NativeMnaAdaptiveBeStepSummaryV1> {
    let d = &r.acceptance.state;
    let p = &r.acceptance.physical.physical;
    let NativeRlcIntervalEnergyV1::BackwardEuler(e) = p.energy.as_ref()? else {
        return None;
    };
    if d.method != NativeMnaEvaluationMethodV1::BackwardEuler {
        return None;
    }
    let (sample_kind, lower_knot_index, upper_knot_index) = match &r.sample {
        NativeMnaDrivePwlReceiptV1::Exact(s) => (
            NativeMnaAdaptiveBeSampleKindV1::Exact,
            s.descriptor.knot_index,
            s.descriptor.knot_index,
        ),
        NativeMnaDrivePwlReceiptV1::Interpolated(s) => (
            NativeMnaAdaptiveBeSampleKindV1::Interpolated,
            s.descriptor.lower_knot_index,
            s.descriptor.upper_knot_index,
        ),
    };
    Some(NativeMnaAdaptiveBeStepSummaryV1 {
        lineage_id: d.lineage_id,
        predecessor_lineage_id: d.predecessor_lineage_id?,
        step_index: d.step_index,
        time_bits: d.time_bits,
        h_bits: d.h_bits?,
        x_owner_id: d.x_owner_id,
        disposition: r.acceptance.disposition,
        nonlinear_counts: r.acceptance.nonlinear.counts,
        sample_kind,
        lower_knot_index,
        upper_knot_index,
        max_kcl_relative: p.max_kcl_relative,
        max_voltage_source_relative: p.max_voltage_source_relative,
        max_storage_relative: p.max_storage_relative,
        power_balance_w: p.power_balance_w,
        energy_balance_j: e.energy_balance_j,
        physical_authorized: r.acceptance.physical.work.authorized,
        physical: *p,
    })
}

// This short lifetime boundary owns at most one actual full lower receipt.
// It is summarized before returning; no copied coordinate vector or retry.
#[allow(clippy::too_many_arguments)]
fn lower_step<'j>(
    job: &'j JobBudgetV1,
    permit: &mut NativeMnaAdaptiveBePermitV1,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    previous: &NativeMnaDrivenAcceptedStateV1<'j>,
    target: f64,
    gmres: GmresPolicyV1,
    nonlinear: NativeMnaNonlinearPolicyV1,
    cancel: &AtomicBool,
    receipt: &mut Receipt,
    stage: Stage,
    ordinal: usize,
) -> Trial<NativeMnaDrivenAcceptedStateV1<'j>> {
    let (state, evidence) = job
        .accept_native_mna_driven_be_v1(
            &mut permit.driven,
            structure,
            previous.values(),
            program,
            previous,
            target,
            gmres,
            nonlinear,
            cancel,
        )
        .map_err(|error| receipt.fail(stage, Cause::Lower { error }, None))?;
    let summary = summarize(&evidence)
        .ok_or_else(|| receipt.fail(stage, input(Code::Invariant, None, None), None))?;
    receipt.steps[ordinal] = Some(summary);
    Ok(state)
}

fn estimate(coarse: f64, fine: f64, atol: f64, relative: f64) -> Option<(f64, f64)> {
    if !coarse.is_finite() || !fine.is_finite() {
        return None;
    }
    // Magnitude of the exact represented signed difference, rounded upward.
    let upper = if fine >= coarse {
        directed_add(fine, -coarse, true)?
    } else {
        directed_add(coarse, -fine, true)?
    }
    .max(0.);
    let scale = coarse.abs().max(fine.abs());
    let product = relative * scale;
    if !product.is_finite() {
        return None;
    }
    // Exact certificate preserves equality; an inexact rounded product is
    // stepped down once (a represented zero remains a safe lower endpoint).
    let lower_product = if exact_product_equal(relative, scale, product) {
        product
    } else {
        product.next_down().max(0.)
    };
    let lower = directed_add(atol, lower_product, false)?;
    (lower > 0.).then_some((upper, lower))
}

// Explicit borrowed roles and coordinate extent, with no temporary allocation.
#[allow(clippy::too_many_arguments)]
fn compare(
    job: &JobBudgetV1,
    nodes: u64,
    count: u64,
    coarse: &NativeMnaDrivenAcceptedStateV1<'_>,
    fine: &NativeMnaDrivenAcceptedStateV1<'_>,
    tolerance: NativeMnaAdaptiveBeToleranceV1,
    cancel: &AtomicBool,
    receipt: &mut Receipt,
) -> Trial<bool> {
    let stage = Stage::Compare;
    let floor = u128::from(COORDINATE) * u128::from(count);
    let mut work = WorkPrepayV1::with_ceiling(job, cancel, floor);
    work.barrier(floor)
        .map_err(|error| receipt.fail(stage, Cause::Ledger { error }, Some(work.receipt())))?;
    let (a, b) = (coarse.as_slice(), fine.as_slice());
    if count == 0
        || nodes > count
        || a.len() as u128 != u128::from(count)
        || b.len() as u128 != u128::from(count)
    {
        return Err(receipt.fail(
            stage,
            input(Code::Invariant, None, None),
            Some(work.receipt()),
        ));
    }
    for i in 0..count {
        action(&mut work, cancel, receipt, stage, Some(i), COORDINATE)?;
        let (av, bv) = (a[i as usize], b[i as usize]);
        let (unit, atol) = if i < nodes {
            (NativeMnaAdaptiveBeUnitV1::Voltage, tolerance.absolute_v)
        } else {
            (NativeMnaAdaptiveBeUnitV1::Ampere, tolerance.absolute_a)
        };
        let (du, tl) = estimate(av, bv, atol, tolerance.relative).ok_or_else(|| {
            receipt.fail(
                stage,
                input(Code::EstimateArithmetic, Some(i), None),
                Some(work.receipt()),
            )
        })?;
        let witness = NativeMnaAdaptiveBeWitnessV1 {
            index: i,
            unit,
            coarse_bits: av.to_bits(),
            fine_bits: bv.to_bits(),
            difference_upper_bits: du.to_bits(),
            threshold_lower_bits: tl.to_bits(),
        };
        let replace = match receipt.worst {
            None => true,
            Some(old) => compare_merit_ratios(
                du,
                tl,
                f64::from_bits(old.difference_upper_bits),
                f64::from_bits(old.threshold_lower_bits),
            )
            .ok_or_else(|| {
                receipt.fail(
                    stage,
                    input(Code::Invariant, Some(i), None),
                    Some(work.receipt()),
                )
            })?
            .is_gt(),
        };
        if replace {
            receipt.worst = Some(witness);
        }
        receipt.checked_coordinates += 1;
    }
    let worst = receipt.worst.ok_or_else(|| {
        receipt.fail(
            stage,
            input(Code::Invariant, None, None),
            Some(work.receipt()),
        )
    })?;
    let paid = seal(work, cancel, receipt, stage)?;
    receipt.comparison = Some(paid);
    Ok(f64::from_bits(worst.difference_upper_bits) <= f64::from_bits(worst.threshold_lower_bits))
}
impl JobBudgetV1 {
    /// One step-doubling indicator for represented discrete BE states.
    /// It is not a certified continuous/local-truncation or global ODE error.
    #[allow(clippy::too_many_arguments)]
    pub fn trial_native_mna_adaptive_be_v1<'j>(
        &'j self,
        permit: &mut NativeMnaAdaptiveBePermitV1,
        structure: &NativeMnaStructureV1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        target: f64,
        gmres: GmresPolicyV1,
        nonlinear: NativeMnaNonlinearPolicyV1,
        tolerance: NativeMnaAdaptiveBeToleranceV1,
        cancel: &AtomicBool,
    ) -> Trial<(
        NativeMnaAdaptiveBeOutcomeV1<'j>,
        NativeMnaAdaptiveBeTrialReceiptV1,
    )> {
        let mut receipt = Receipt::default();
        authenticate(self, permit, structure, program, previous, cancel, &receipt)?;
        let grid = preflight(
            self,
            permit,
            previous,
            target,
            tolerance,
            cancel,
            &mut receipt,
        )?;
        let mid = f64::from_bits(grid.midpoint_time_bits);
        let coarse = lower_step(
            self,
            permit,
            structure,
            program,
            previous,
            target,
            gmres,
            nonlinear,
            cancel,
            &mut receipt,
            Stage::Coarse,
            0,
        )?;
        let midpoint = lower_step(
            self,
            permit,
            structure,
            program,
            previous,
            mid,
            gmres,
            nonlinear,
            cancel,
            &mut receipt,
            Stage::Midpoint,
            1,
        )?;
        let final_state = lower_step(
            self,
            permit,
            structure,
            program,
            &midpoint,
            target,
            gmres,
            nonlinear,
            cancel,
            &mut receipt,
            Stage::Fine,
            2,
        )?;
        let src = &structure.receipt_ref().source;
        let accepted = compare(
            self,
            src.nodes,
            src.unknowns,
            &coarse,
            &final_state,
            tolerance,
            cancel,
            &mut receipt,
        )?;
        drop(coarse);
        if !accepted {
            drop((midpoint, final_state));
            return Ok((NativeMnaAdaptiveBeOutcomeV1::Rejected, receipt));
        }
        let stage = Stage::Publish;
        let mut work = WorkPrepayV1::with_ceiling(self, cancel, u128::from(PUBLICATION));
        action(&mut work, cancel, &receipt, stage, None, PUBLICATION)?;
        let paid = seal(work, cancel, &receipt, stage)?;
        receipt.publication = Some(paid);
        Ok((
            NativeMnaAdaptiveBeOutcomeV1::Accepted {
                midpoint,
                final_state,
            },
            receipt,
        ))
    }
}

// Actual inline lifetime roles, not a claim about compiler stack/RSS.
// No lower receipt is retained across another lower transaction.
type Token<'j> = NativeMnaDrivenAcceptedStateV1<'j>;
type LowerResult<'j> =
    Result<(Token<'j>, NativeMnaDrivenAcceptanceReceiptV1), NativeMnaDrivenAcceptanceErrorV1>;
const OUTER: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut NativeMnaAdaptiveBePermitV1>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&NativeMnaDriveProgramV1>()
    + size_of::<&Token>()
    + size_of::<&AtomicBool>()
    + size_of::<f64>()
    + size_of::<GmresPolicyV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>()
    + size_of::<NativeMnaAdaptiveBeToleranceV1>()
    + size_of::<Receipt>()
    + size_of::<NativeMnaAdaptiveBeGridV1>()
    + size_of::<f64>()
    + size_of::<&NativeMnaSourceDescriptorV1>();
const STEP_OUTER: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut NativeMnaAdaptiveBePermitV1>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&NativeMnaDriveProgramV1>()
    + size_of::<&Token>()
    + size_of::<f64>()
    + size_of::<GmresPolicyV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut Receipt>()
    + size_of::<Stage>()
    + size_of::<usize>();
// The meter and its actual borrow/copy arguments remain live during both
// the ordinary refill/seal and the mapped error return. The temporary
// ledger lock belongs only to the ordinary paid operation.
const METER_LIVE: usize = size_of::<ContextInner>()
    + size_of::<WorkPrepayV1>()
    + size_of::<&mut WorkPrepayV1>()
    + size_of::<&AtomicBool>()
    + size_of::<&Receipt>()
    + size_of::<Stage>()
    + size_of::<Option<u64>>()
    + size_of::<u64>()
    + 2 * size_of::<WorkPrepayReceiptV1>();
const PREPAY: usize = METER_LIVE
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<E>()
    + size_of::<[u128; 12]>()
    + size_of::<[usize; 16]>();
const ERROR_RETURN: usize = size_of::<&Receipt>()
    + size_of::<Stage>()
    + size_of::<Cause>()
    + size_of::<Option<WorkPrepayReceiptV1>>()
    + size_of::<NativeMnaAdaptiveBeTrialErrorV1>();
const METER_ERROR: usize = METER_LIVE + ERROR_RETURN;
// Authentication runs before any paid preflight. On error, the actual
// native acceptance completion, guard and adaptive error coexist; the
// existing BE bind role bounds the ordinary shared authentication path.
const AUTH_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&NativeMnaAdaptiveBePermitV1>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&NativeMnaDriveProgramV1>()
    + size_of::<&Token>()
    + size_of::<&AtomicBool>()
    + size_of::<&Receipt>();
const AUTH_ERROR: usize = AUTH_ARGS
    + size_of::<ContextInner>()
    + size_of::<NativeMnaInitialAcceptanceCompletedV1>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<&NativeMnaStructureReceiptV1>()
    + size_of::<&JobEntry>()
    + size_of::<(Op, SourceBindingError)>()
    + size_of::<&Receipt>() // lower mapping closure captures this borrow
    + ERROR_RETURN;
// Actual three-tolerance iterator, sealed previous descriptor borrow,
// time/half scalars, returned small grid and the closure's live borrows
// coexist with the preflight work pool; no new full lower receipt.
const PREFLIGHT_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&NativeMnaAdaptiveBePermitV1>()
    + size_of::<&Token>()
    + size_of::<f64>()
    + size_of::<NativeMnaAdaptiveBeToleranceV1>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut Receipt>()
    + size_of::<&NativeMnaAcceptedStateDescriptorV1>()
    + size_of::<[f64; 8]>()
    + size_of::<std::array::IntoIter<f64, 3>>()
    + size_of::<usize>()
    + size_of::<NativeMnaAdaptiveBeGridV1>()
    + size_of::<&Receipt>()
    + size_of::<&WorkPrepayV1>()
    + size_of::<Stage>()
    + size_of::<Option<u64>>() * 2;
const COMPARE_ROWS: usize = size_of::<&JobBudgetV1>()
    + 2 * size_of::<u64>()
    + 2 * size_of::<&Token>()
    + size_of::<NativeMnaAdaptiveBeToleranceV1>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut Receipt>()
    + 2 * size_of::<&[f64]>()
    + size_of::<NativeMnaAdaptiveBeWitnessV1>()
    + size_of::<Option<NativeMnaAdaptiveBeWitnessV1>>()
    + size_of::<[f64; 12]>()
    + size_of::<[u128; 4]>()
    + size_of::<[usize; 8]>();
// Returned errors and still-live scratch pins are separate in the
// caller's unwind path. The three actual token drops are sequential,
// so only one ordinary cleanup role is required.
const ERROR_DROP: usize = OUTER
    + 3 * size_of::<Token>()
    + size_of::<ContextInner>()
    + NORMAL_PIN_CLEANUP
    + size_of::<NativeMnaAdaptiveBeTrialErrorV1>();
pub const NATIVE_MNA_ADAPTIVE_BE_METADATA_ROLES_V1: [usize; 8] = [
    OUTER
        + max_role(
            NATIVE_MNA_DRIVEN_BE_METADATA_ROLES_V1[0]
                + size_of::<&Receipt>()
                + size_of::<&NativeMnaAdaptiveBePermitV1>(),
            AUTH_ERROR,
        ),
    OUTER + PREFLIGHT_ARGS + max_role(PREPAY, METER_ERROR),
    OUTER + STEP_OUTER + 2 * size_of::<Token>() + max_roles(NATIVE_MNA_DRIVEN_BE_METADATA_ROLES_V1),
    OUTER
        + STEP_OUTER
        + 2 * size_of::<Token>()
        + size_of::<ContextInner>()
        + size_of::<LowerResult>()
        + max_role(
            size_of::<NativeMnaAdaptiveBeStepSummaryV1>()
                + size_of::<&NativeMnaDrivenAcceptanceReceiptV1>(),
            ERROR_RETURN,
        ),
    OUTER + 3 * size_of::<Token>() + COMPARE_ROWS + max_role(PREPAY, METER_ERROR),
    OUTER + 2 * size_of::<Token>() + max_role(PREPAY, METER_ERROR),
    ERROR_DROP,
    OUTER
        + size_of::<ContextInner>()
        + max_role(
            size_of::<Trial<(NativeMnaAdaptiveBeOutcomeV1, Receipt)>>(),
            ERROR_RETURN,
        ),
];
pub const NATIVE_MNA_ADAPTIVE_BE_METADATA_SHELL_BYTES_V1: u64 = {
    let m = max_role(
        SHELL_BYTES as usize,
        max_roles(NATIVE_MNA_ADAPTIVE_BE_METADATA_ROLES_V1),
    );
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};

pub fn quote_native_mna_adaptive_be_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_ADAPTIVE_BE_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_adaptive_be_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaAdaptiveBePermitV1), E> {
    let context = create_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_ADAPTIVE_BE_METADATA_SHELL_BYTES_V1,
    )?;
    let permit = adaptive_permit(&context);
    Ok((context, permit))
}

fn adaptive_permit(context: &ResourceContextV1) -> NativeMnaAdaptiveBePermitV1 {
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
    NativeMnaAdaptiveBePermitV1 { driven }
}
