//! Explicit general native MNA admission, backed by the shared CSC LU lower.
#![allow(clippy::result_large_err, clippy::too_many_arguments)]
use super::super::super::csc_native::CSC_VALIDATION_METADATA_BYTES_V1;
use super::open_acceptance::{
    CSC_LOCAL, CSC_RETURN, GAUGE_RESULT, OpenAuthority, PHY_RETURN, STOP_RETURN, actual_matrix,
    prove_open_prefix,
};
use super::*;

pub struct NativeMnaGeneralPermitV1 {
    transient: NativeMnaTransientPermitV1,
}
impl std::fmt::Debug for NativeMnaGeneralPermitV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaGeneralPermitV1")
            .finish_non_exhaustive()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaGeneralLinearPolicyV1 {
    pub correction: NativeCscLuPolicyV1,
    pub solve: NativeCscLuSolvePolicyV1,
    pub terminal: NativeCscLuPolicyV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaGeneralPolicyCodeV1 {
    TerminalMustCertified,
    UnsupportedDirectionProfile,
    InvalidSolveTolerance,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaGeneralPolicyErrorV1 {
    pub code: NativeMnaGeneralPolicyCodeV1,
    pub raw_word: Option<u64>,
    pub work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaGeneralDirectionReceiptV1 {
    pub input: NativeMnaEvaluationDescriptorV1,
    pub original_csc: NativeMnaOpenCanonicalReceiptV1,
    pub negative_rhs: F64AllocationReceiptV1,
    pub factor: NativeCscLuFactorReceiptV1,
    pub solve: NativeCscLuSolveReceiptV1,
    pub original_audit: NativeMnaCorrectionAuditReceiptV1,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NativeMnaGeneralDirectionProgressV1 {
    pub last_completed: Option<NativeMnaGeneralDirectionReceiptV1>,
    pub factor_prepaid: u128,
    pub solve_prepaid: u128,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaGeneralDirectionCauseV1 {
    Canonical { error: CscErrorV1, prepaid: u128 },
    NegativeRhs(F64ErrorV1),
    Factor(NativeCscLuErrorV1),
    Solve(NativeCscLuErrorV1),
    OriginalAudit(NativeMnaCorrectionAuditErrorV1),
    Invariant,
    Ledger(E),
}
#[derive(Debug, PartialEq)]
pub struct NativeMnaGeneralDirectionFailureV1 {
    pub input: NativeMnaEvaluationDescriptorV1,
    pub original_csc: Option<NativeMnaOpenCanonicalReceiptV1>,
    pub negative_rhs: Option<F64AllocationReceiptV1>,
    pub factor: Option<NativeCscLuFactorReceiptV1>,
    pub solve: Option<NativeCscLuSolveReceiptV1>,
    pub original_audit: Option<NativeMnaCorrectionAuditReceiptV1>,
    pub cause: NativeMnaGeneralDirectionCauseV1,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaGeneralDiagnosticCauseV1 {
    Gauge(NativeMnaVoltageGaugeErrorV1),
    Floating,
    Canonical { error: CscErrorV1, prepaid: u128 },
    Factor(NativeCscLuErrorV1),
    Invariant,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaGeneralAcceptanceCauseV1 {
    Lower(NativeMnaInitialAcceptanceErrorV1),
    Policy(NativeMnaGeneralPolicyErrorV1),
    Direction {
        completed: NativeMnaInitialAcceptanceCompletedV1,
        progress: NativeMnaGeneralDirectionFailureV1,
    },
    Diagnostic {
        completed: NativeMnaInitialAcceptanceCompletedV1,
        cause: NativeMnaGeneralDiagnosticCauseV1,
    },
}
#[derive(Debug, PartialEq)]
pub struct NativeMnaGeneralAcceptanceErrorV1 {
    pub linear: NativeMnaGeneralLinearPolicyV1,
    pub directions: NativeMnaGeneralDirectionProgressV1,
    pub gauge: Option<NativeMnaVoltageGaugeReceiptV1>,
    pub canonical: Option<NativeMnaOpenCanonicalReceiptV1>,
    pub terminal_factor: Option<NativeCscLuFactorReceiptV1>,
    pub cause: NativeMnaGeneralAcceptanceCauseV1,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaGeneralAcceptanceReceiptV1 {
    pub acceptance: NativeMnaTransientAcceptanceReceiptV1,
    pub previous_lineage_id: Option<u64>,
    pub older_lineage_id: Option<u64>,
    pub linear: NativeMnaGeneralLinearPolicyV1,
    pub directions: NativeMnaGeneralDirectionProgressV1,
    pub gauge: NativeMnaVoltageGaugeReceiptV1,
    pub canonical: NativeMnaOpenCanonicalReceiptV1,
    pub terminal_factor: NativeCscLuFactorReceiptV1,
}

use NativeMnaGeneralAcceptanceCauseV1 as GeneralCause;
use NativeMnaGeneralAcceptanceErrorV1 as GeneralError;
use NativeMnaGeneralAcceptanceReceiptV1 as GeneralReceipt;
use NativeMnaGeneralDiagnosticCauseV1 as GeneralDiagnostic;
use NativeMnaGeneralDirectionCauseV1 as DirectionCause;
use NativeMnaGeneralDirectionFailureV1 as DirectionFailure;
use NativeMnaGeneralDirectionReceiptV1 as DirectionReceipt;
use NativeMnaGeneralLinearPolicyV1 as LinearPolicy;
use NativeMnaGeneralPolicyCodeV1 as PolicyCode;

pub fn quote_native_mna_general_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(request, slots, NATIVE_MNA_GENERAL_METADATA_SHELL_BYTES_V1)
}
pub fn create_native_mna_general_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaGeneralPermitV1), E> {
    let context = create_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_GENERAL_METADATA_SHELL_BYTES_V1,
    )?;
    let permit = NativeMnaGeneralPermitV1 {
        transient: NativeMnaTransientPermitV1 {
            nonlinear: NativeMnaNonlinearPermitV1 {
                context: Arc::clone(&context.inner),
            },
            next_lineage: 1,
        },
    };
    Ok((context, permit))
}

struct DirectionOrigin<'j, D: DriveLane = UndrivenSeal> {
    job: &'j JobBudgetV1,
    x: ResourceOwnerIdV1,
    f: ResourceOwnerIdV1,
    equation: EquationKey<D>,
    delta: ResourceOwnerIdV1,
}
struct GeneralPrefix<'j, D: DriveLane = UndrivenSeal> {
    origin: DirectionOrigin<'j, D>,
    paid: NativeMnaCorrectionPaidV1,
}
impl<D: DriveLane> DirectionPrefix<D> for GeneralPrefix<'_, D> {
    fn origin_job(&self) -> &JobBudgetV1 {
        self.origin.job
    }
    fn origin_x_owner_id(&self) -> ResourceOwnerIdV1 {
        self.origin.x
    }
    fn origin_f_owner_id(&self) -> ResourceOwnerIdV1 {
        self.origin.f
    }
    fn equation(&self) -> EquationKey<D> {
        self.origin.equation
    }
    fn direction_owner(&self) -> ResourceOwnerIdV1 {
        self.origin.delta
    }
    fn paid(&self) -> NativeMnaCorrectionPaidV1 {
        self.paid
    }
}

// Only completed evidence is retained, not the factor arenas or RHS.
struct GeneralPublicationBundle {
    linear: LinearPolicy,
    directions: NativeMnaGeneralDirectionProgressV1,
    gauge: Option<NativeMnaVoltageGaugeReceiptV1>,
    canonical: Option<NativeMnaOpenCanonicalReceiptV1>,
    terminal_factor: Option<NativeCscLuFactorReceiptV1>,
}
impl GeneralPublicationBundle {
    fn new(linear: LinearPolicy) -> Self {
        Self {
            linear,
            directions: NativeMnaGeneralDirectionProgressV1::default(),
            gauge: None,
            canonical: None,
            terminal_factor: None,
        }
    }
    fn error(self, cause: GeneralCause) -> GeneralError {
        GeneralError {
            linear: self.linear,
            directions: self.directions,
            gauge: self.gauge,
            canonical: self.canonical,
            terminal_factor: self.terminal_factor,
            cause,
        }
    }
    fn checked_proof(
        &self,
        acceptance: &NativeMnaTransientAcceptanceReceiptV1,
        previous: Option<u64>,
        older: Option<u64>,
    ) -> Option<()> {
        let d = &acceptance.nonlinear.final_eval_descriptor;
        let (g, c, f) = (
            self.gauge.as_ref()?,
            self.canonical.as_ref()?,
            self.terminal_factor.as_ref()?,
        );
        if g.descriptor != *d
            || !matches!(g.outcome, NativeMnaVoltageGaugeOutcomeV1::Referenced { .. })
            || !actual_matrix(d, &c.matrix)
            || !factor_matches(f.descriptor, c.matrix, self.linear.terminal)
            || f.descriptor.rank
                != (NativeCscLuRankEvidenceV1::ProvenNonSingular {
                    pivots: d.source.unknowns,
                })
            || acceptance.nonlinear.work.solver
                != self
                    .directions
                    .factor_prepaid
                    .checked_add(self.directions.solve_prepaid)?
            || (acceptance.nonlinear.counts.directions_completed == 0)
                != self.directions.last_completed.is_none()
            || acceptance.state.predecessor_lineage_id != previous
            || match acceptance.state.method {
                NativeMnaEvaluationMethodV1::Initial => previous.is_some() || older.is_some(),
                NativeMnaEvaluationMethodV1::BackwardEuler => previous.is_none() || older.is_some(),
                NativeMnaEvaluationMethodV1::Event => {
                    previous.is_none() || older.is_some() || acceptance.state.h_bits.is_some()
                }
                NativeMnaEvaluationMethodV1::Bdf2 => previous.is_none() || older.is_none(),
                _ => true,
            }
        {
            return None;
        }
        Some(())
    }
    fn assemble(
        &mut self,
        acceptance: NativeMnaTransientAcceptanceReceiptV1,
        previous: Option<u64>,
        older: Option<u64>,
    ) -> Option<GeneralReceipt> {
        self.checked_proof(&acceptance, previous, older)?;
        Some(GeneralReceipt {
            acceptance,
            previous_lineage_id: previous,
            older_lineage_id: older,
            linear: self.linear,
            directions: self.directions,
            gauge: self.gauge?,
            canonical: self.canonical?,
            terminal_factor: self.terminal_factor?,
        })
    }
}
fn factor_matches(
    d: NativeCscLuDescriptorV1,
    matrix: NativeCscDescriptorV1,
    policy: NativeCscLuPolicyV1,
) -> bool {
    let ids = [matrix.ptr_owner, matrix.row_owner, matrix.value_owner];
    d.source == matrix
        && d.policy == policy
        && d.pivots == matrix.shape.rows
        && d.factor_owner_ids[0] != d.factor_owner_ids[1]
        && d.factor_owner_ids.iter().all(|id| !ids.contains(id))
        && d.rank
            == match policy.profile {
                NativeCscLuProfileV1::OrdinaryF64 => NativeCscLuRankEvidenceV1::NumericalOnly {
                    pivots: matrix.shape.rows,
                },
                NativeCscLuProfileV1::CertifiedPivots => {
                    NativeCscLuRankEvidenceV1::ProvenNonSingular {
                        pivots: matrix.shape.rows,
                    }
                }
            }
}

#[allow(clippy::large_enum_variant)]
enum GateResult {
    Empty,
    Policy(NativeMnaGeneralPolicyErrorV1),
    Direction(DirectionFailure),
    Diagnostic(GeneralDiagnostic),
    Physical(Result<NativeMnaPhysicalAuditReceiptV1, NativeMnaPhysicalAuditErrorV1>),
}
struct GeneralGate {
    evidence: GeneralPublicationBundle,
    result: GateResult,
    failed_terminal: Option<NativeMnaNonlinearReceiptV1>,
    #[cfg(test)]
    lineages: [Option<u64>; 2],
}
impl GeneralGate {
    fn new(linear: LinearPolicy) -> Self {
        Self {
            evidence: GeneralPublicationBundle::new(linear),
            result: GateResult::Empty,
            failed_terminal: None,
            #[cfg(test)]
            lineages: [None; 2],
        }
    }
    #[inline(never)]
    fn error(self, stop: ReadyStop<()>) -> GeneralError {
        let cause = match stop {
            ReadyStop::Lower(error) => GeneralCause::Lower(error),
            ReadyStop::Eligibility((), completed) => match self.result {
                GateResult::Policy(e) => GeneralCause::Policy(e),
                GateResult::Direction(progress) => GeneralCause::Direction {
                    completed,
                    progress,
                },
                GateResult::Diagnostic(cause) => GeneralCause::Diagnostic { completed, cause },
                _ => GeneralCause::Diagnostic {
                    completed,
                    cause: GeneralDiagnostic::Invariant,
                },
            },
        };
        self.evidence.error(cause)
    }
    #[inline(never)]
    fn prove<D: DriveLane>(
        &mut self,
        job: &JobBudgetV1,
        view: NativeMnaEvaluationView<'_, '_, D>,
        receipt: &NativeMnaNonlinearReceiptV1,
        cancel: &AtomicBool,
    ) -> Result<(), GeneralDiagnostic> {
        let canonical = prove_open_prefix(
            job,
            view,
            receipt,
            cancel,
            &mut self.evidence.gauge,
            &mut self.evidence.canonical,
        )
        .map_err(|e| match e {
            NativeMnaOpenDiagnosticCauseV1::Gauge(e) => GeneralDiagnostic::Gauge(e),
            NativeMnaOpenDiagnosticCauseV1::Floating => GeneralDiagnostic::Floating,
            NativeMnaOpenDiagnosticCauseV1::Canonical { error, prepaid } => {
                GeneralDiagnostic::Canonical { error, prepaid }
            }
            _ => GeneralDiagnostic::Invariant,
        })?;
        let policy = self.evidence.linear.terminal;
        let (factor, proof) = job
            .factor_native_csc_lu_v1(&canonical, policy, cancel)
            .map_err(GeneralDiagnostic::Factor)?;
        self.evidence.terminal_factor = Some(proof);
        if !factor_matches(proof.descriptor, canonical.descriptor(), policy)
            || factor.descriptor() != proof.descriptor
            || proof.descriptor.rank
                != (NativeCscLuRankEvidenceV1::ProvenNonSingular {
                    pivots: canonical.descriptor().shape.rows,
                })
        {
            return Err(GeneralDiagnostic::Invariant);
        }
        drop(factor);
        Ok(())
    }
}
impl<D: DriveLane> TerminalGate<D> for GeneralGate {
    type Stop = ();
    type Center = NoTracking;
    type Repair = NoTracking;
    type Flags = NoTracking;
    const ACTIVE: bool = true;
    const TRACK_REPAIR: bool = false;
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
        _: NoTracking,
        _: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> GateAction<()> {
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
        if let Err(cause) = self.prove(job, view, receipt, cancel) {
            self.failed_terminal = Some(*receipt);
            self.result = GateResult::Diagnostic(cause);
            return GateAction::Stop(());
        }
        #[cfg(test)]
        checkpoint(TestPoint::NativeMnaOpenBeforePhysical {
            descriptor: *view.descriptor_ref(),
        });
        let physical = job.audit_mna_physical_view(view, cancel);
        let passed = physical.is_ok();
        #[cfg(test)]
        checkpoint(TestPoint::NativeMnaOpenAfterPhysical {
            passed,
            owner_id: view.iterate().owner_id(),
        });
        self.result = GateResult::Physical(physical);
        if passed {
            GateAction::Accept
        } else {
            self.failed_terminal = Some(*receipt);
            GateAction::Stop(())
        }
    }
    fn take_physical(&mut self) -> Option<NativeMnaPhysicalAuditReceiptV1> {
        match std::mem::replace(&mut self.result, GateResult::Empty) {
            GateResult::Physical(Ok(p)) => Some(p),
            result => {
                self.result = result;
                None
            }
        }
    }
    fn take_failure(&mut self) -> Option<NativeMnaPhysicalAuditErrorV1> {
        if matches!(&self.result, GateResult::Physical(Err(_)))
            && let GateResult::Physical(Err(e)) =
                std::mem::replace(&mut self.result, GateResult::Empty)
        {
            Some(e)
        } else {
            None
        }
    }
    fn failed_terminal(&self) -> Option<NativeMnaNonlinearReceiptV1> {
        self.failed_terminal
    }
}

// A single explicit native LU direction on actual original J and -F.
#[inline(never)]
fn general_direction<'j, D: DriveLane>(
    job: &'j JobBudgetV1,
    view: NativeMnaEvaluationView<'_, 'j, D>,
    linear: LinearPolicy,
    cancel: &AtomicBool,
) -> Result<(PinnedF64V1<'j>, DirectionReceipt), DirectionFailure> {
    let input = *view.descriptor_ref();
    let mut original_csc = None;
    let mut negative_rhs = None;
    let mut factor_receipt = None;
    let mut solve_receipt = None;
    let mut original_audit = None;
    macro_rules! fail {
        ($cause:expr) => {
            DirectionFailure {
                input,
                original_csc,
                negative_rhs,
                factor: factor_receipt,
                solve: solve_receipt,
                original_audit,
                cause: $cause,
            }
        };
    }
    let mut prepaid = 0;
    let n = input.source.unknowns;
    let canonical = job
        .validate_csc_accounted_into(
            CscShapeV1 { rows: n, cols: n },
            view.col_ptr(),
            view.row_idx(),
            view.jacobian_values(),
            cancel,
            &mut prepaid,
        )
        .map_err(|error| fail!(DirectionCause::Canonical { error, prepaid }))?;
    let matrix = canonical.descriptor();
    original_csc = Some(NativeMnaOpenCanonicalReceiptV1 { matrix, prepaid });
    if !actual_matrix(&input, &matrix) {
        return Err(fail!(DirectionCause::Invariant));
    }
    let (negative, rhs) = job
        .scale_f64(view.residual(), -1., cancel)
        .map_err(|e| fail!(DirectionCause::NegativeRhs(e)))?;
    negative_rhs = Some(rhs);
    if negative.owner_id() != rhs.owner {
        return Err(fail!(DirectionCause::Invariant));
    }
    let (factor, f) = job
        .factor_native_csc_lu_v1(&canonical, linear.correction, cancel)
        .map_err(|e| fail!(DirectionCause::Factor(e)))?;
    factor_receipt = Some(f);
    if !factor_matches(f.descriptor, matrix, linear.correction)
        || factor.descriptor() != f.descriptor
    {
        return Err(fail!(DirectionCause::Invariant));
    }
    let (delta, solve) = job
        .solve_native_csc_lu_v1(&canonical, &factor, &negative, linear.solve, cancel)
        .map_err(|e| fail!(DirectionCause::Solve(e)))?;
    solve_receipt = Some(solve);
    if solve.factor != f.descriptor
        || solve.rhs_owner_id != negative.owner_id()
        || solve.output_owner_id != delta.owner_id()
        || solve.policy != linear.solve
    {
        return Err(fail!(DirectionCause::Invariant));
    }
    drop(factor);
    drop(negative);
    let a = audit(
        job,
        &canonical,
        view.residual().as_slice(),
        delta.as_slice(),
        view.row_units(),
        cancel,
    )
    .map_err(|e| fail!(DirectionCause::OriginalAudit(e)))?;
    original_audit = Some(a);
    if a.checked_rows != n || f.work.prepaid.checked_add(solve.work.prepaid).is_none() {
        return Err(fail!(DirectionCause::Invariant));
    }
    Ok((
        delta,
        DirectionReceipt {
            input,
            original_csc: original_csc.expect("actual original"),
            negative_rhs: rhs,
            factor: f,
            solve,
            original_audit: a,
        },
    ))
}
struct GeneralBackend;
impl<D: DriveLane> DirectionBackend<D, GeneralGate> for GeneralBackend {
    type Policy = LinearPolicy;
    type Prefix<'j> = GeneralPrefix<'j, D>;
    fn validate(
        gate: &mut GeneralGate,
        _: u64,
        linear: LinearPolicy,
        policy: NativeMnaNonlinearPolicyV1,
        _: &NonlinearProgress,
        work: WorkPrepayReceiptV1,
    ) -> Result<(), ControllerStop<()>> {
        let problem = if linear.terminal.profile != NativeCscLuProfileV1::CertifiedPivots {
            Some((PolicyCode::TerminalMustCertified, None))
        } else if policy.direction_profile != NativeMnaDirectionProfileV1::Unprojected {
            Some((PolicyCode::UnsupportedDirectionProfile, None))
        } else if !(0. ..=1.).contains(&f64::from_bits(linear.solve.relative_tolerance_bits)) {
            Some((
                PolicyCode::InvalidSolveTolerance,
                Some(linear.solve.relative_tolerance_bits),
            ))
        } else {
            None
        };
        if let Some((code, raw_word)) = problem {
            gate.result = GateResult::Policy(NativeMnaGeneralPolicyErrorV1 {
                code,
                raw_word,
                work,
            });
            return Err(ControllerStop::Gate(()));
        }
        Ok(())
    }
    #[inline(never)]
    fn solve<'j>(
        gate: &mut GeneralGate,
        job: &'j JobBudgetV1,
        view: NativeMnaEvaluationView<'_, 'j, D>,
        linear: LinearPolicy,
        _: &NativeMnaCorrectionPolicyV1,
        p: &NonlinearProgress,
        cancel: &AtomicBool,
    ) -> Result<(PinnedF64V1<'j>, GeneralPrefix<'j, D>), ControllerStop<()>> {
        let state = job.ctx.admission(cancel).map_err(|error| {
            p.fail(
                NSt::Direction,
                NCause::Ledger {
                    index: None,
                    error,
                    work: WorkPrepayReceiptV1::default(),
                },
            )
        })?;
        state.job(job.key).map_err(|error| {
            p.fail(
                NSt::Direction,
                NCause::Ledger {
                    index: None,
                    error,
                    work: WorkPrepayReceiptV1::default(),
                },
            )
        })?;
        let input = job
            .authenticate_mna_evaluation(view, state)
            .map_err(|e| p.fail(NSt::Direction, NCause::Correction(e)))?;
        let (delta, r) = general_direction(job, view, linear, cancel).map_err(|e| {
            gate.result = GateResult::Direction(e);
            ControllerStop::Gate(())
        })?;
        let old = gate.evidence.directions;
        let factor_prepaid = p.add(NSt::Direction, old.factor_prepaid, r.factor.work.prepaid)?;
        let solve_prepaid = p.add(NSt::Direction, old.solve_prepaid, r.solve.work.prepaid)?;
        let solver = p.add(NSt::Direction, r.factor.work.prepaid, r.solve.work.prepaid)?;
        let prefix = GeneralPrefix {
            origin: DirectionOrigin {
                job,
                x: input.x_owner_id,
                f: input.output_owner_ids[0],
                equation: EquationKey::from_desc(&input, view.drive()),
                delta: delta.owner_id(),
            },
            paid: NativeMnaCorrectionPaidV1 {
                original_csc: Some(r.original_csc.prepaid),
                negative_rhs: Some(r.negative_rhs.work_credits),
                solver: Some(solver),
                original_audit: Some(r.original_audit.work.prepaid),
                ..Default::default()
            },
        };
        gate.evidence.directions = NativeMnaGeneralDirectionProgressV1 {
            last_completed: Some(r),
            factor_prepaid,
            solve_prepaid,
        };
        Ok((delta, prefix))
    }
}

type GeneralAccepted<'j> = (NativeMnaAcceptedStateV1<'j>, GeneralReceipt);
impl JobBudgetV1 {
    pub fn accept_native_mna_general_initial_v1<'j>(
        &'j self,
        permit: &mut NativeMnaGeneralPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        initial_time: f64,
        linear: LinearPolicy,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<GeneralAccepted<'j>, GeneralError> {
        self.accept_mna_general_state(
            permit,
            structure,
            guess,
            AcceptanceRequest::Initial { time: initial_time },
            linear,
            policy,
            cancel,
        )
    }
    pub fn accept_native_mna_general_be_v1<'j>(
        &'j self,
        permit: &mut NativeMnaGeneralPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        previous: &NativeMnaAcceptedStateV1<'j>,
        target_time: f64,
        linear: LinearPolicy,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<GeneralAccepted<'j>, GeneralError> {
        self.accept_mna_general_state(
            permit,
            structure,
            guess,
            AcceptanceRequest::BackwardEuler {
                previous,
                target_time,
            },
            linear,
            policy,
            cancel,
        )
    }
    pub fn accept_native_mna_general_bdf2_v1<'j>(
        &'j self,
        permit: &mut NativeMnaGeneralPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        previous: &NativeMnaAcceptedStateV1<'j>,
        older: &NativeMnaAcceptedStateV1<'j>,
        target_time: f64,
        linear: LinearPolicy,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<GeneralAccepted<'j>, GeneralError> {
        self.accept_mna_general_state(
            permit,
            structure,
            guess,
            AcceptanceRequest::Bdf2 {
                previous,
                older,
                target_time,
            },
            linear,
            policy,
            cancel,
        )
    }
    #[inline(never)]
    fn accept_mna_general_state<'j>(
        &'j self,
        permit: &mut NativeMnaGeneralPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        request: AcceptanceRequest<'_, 'j>,
        linear: LinearPolicy,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<GeneralAccepted<'j>, GeneralError> {
        let permit = &mut permit.transient;
        let (time, completed) = self
            .bind_mna_acceptance::<NativeMnaInitialAcceptanceErrorV1, _, _, _>(
                permit,
                structure,
                guess,
                request,
                OpenAuthority,
                cancel,
                |_| Ok(()),
                |_| false,
            )
            .map_err(|error| {
                GeneralPublicationBundle::new(linear).error(GeneralCause::Lower(error))
            })?;
        let (x, disposition, completed, mut evidence) = {
            let mut gate = GeneralGate::new(linear);
            match self.solve_acceptance_ready_backend::<UndrivenSeal, GeneralGate, GeneralBackend>(
                permit,
                structure,
                guess,
                &time,
                completed,
                UndrivenSeal,
                linear,
                policy,
                cancel,
                &mut gate,
            ) {
                Ok((x, disposition, completed)) => (x, disposition, completed, gate.evidence),
                Err(stop) => return Err(gate.error(stop)),
            }
        };
        self.publish_mna_acceptance(
            permit,
            structure,
            time,
            x,
            disposition,
            completed,
            cancel,
            |acceptance, previous, older| evidence.assemble(acceptance, previous, older),
            |state, receipt| (state, receipt),
        )
        .map_err(|error| evidence.error(GeneralCause::Lower(error)))
    }
}

// Dedicated actual typed shell. No global SHELL_BYTES change and no legacy
// result inflation. The shared lower roles are disjoint from their returns.
const OUTER: usize = size_of::<&mut NativeMnaGeneralPermitV1>()
    + size_of::<&mut NativeMnaTransientPermitV1>()
    + size_of::<OpenAuthority>()
    + size_of::<LinearPolicy>();
const GATE: usize =
    size_of::<GeneralGate>() + size_of::<&mut GeneralGate>() + size_of::<GateAction<()>>();
const COMMON: usize =
    TRANSIENT_OUTER + TRANSIENT_VALIDATED + TRANSIENT_INITIAL_PARTS + NONLINEAR_COMMON
        - size_of::<GmresPolicyV1>()
        + max_role(size_of::<LinearPolicy>(), size_of::<GmresPolicyV1>())
        + OUTER
        + GATE;
const TERMINAL: usize = COMMON
    + size_of::<NativeMnaNonlinearReceiptV1>()
    + size_of::<&mut GeneralGate>()
    + size_of::<&JobBudgetV1>()
    + size_of::<NativeMnaEvaluationView>()
    + size_of::<&NativeMnaNonlinearReceiptV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>()
    + size_of::<&AtomicBool>();
const DIRECTION: usize = COMMON
    + size_of::<NativeMnaEvaluationView>()
    + size_of::<&JobBudgetV1>()
    + size_of::<LinearPolicy>()
    + size_of::<&NativeMnaCorrectionPolicyV1>()
    + size_of::<&AtomicBool>()
    + size_of::<DirectionFailure>()
    + max_role(
        size_of::<DirectionOrigin>(),
        size_of::<NativeMnaEvaluationDescriptorV1>(),
    );
const K: usize = size_of::<CanonicalCscViewV1>() + size_of::<NativeCscDescriptorV1>();
const H: usize = size_of::<PinnedF64V1>();
const F: usize = size_of::<NativeCscLuFactorV1>();
const RF: usize =
    size_of::<Result<(NativeCscLuFactorV1, NativeCscLuFactorReceiptV1), NativeCscLuErrorV1>>();
const RS: usize = size_of::<Result<(PinnedF64V1, NativeCscLuSolveReceiptV1), NativeCscLuErrorV1>>();
const APPLICATION: usize = TRANSIENT_OUTER
    + TRANSIENT_VALIDATED
    + TRANSIENT_INITIAL_PARTS
    + OUTER
    + GATE
    + size_of::<GeneralPrefix>().saturating_sub(size_of::<SolvedReceiptPrefix>());
const PUBLISH: usize =
    TRANSIENT_OUTER + TRANSIENT_VALIDATED + OUTER + size_of::<GeneralPublicationBundle>();
const ENVELOPE: usize = max_role(
    size_of::<GeneralReceipt>(),
    size_of::<Option<GeneralReceipt>>(),
);
pub const NATIVE_MNA_GENERAL_METADATA_ROLES_V1: [usize; 17] = [
    NATIVE_MNA_TRANSIENT_METADATA_ROLES_V1[0] + OUTER,
    max_role(
        NATIVE_MNA_TRANSIENT_METADATA_ROLES_V1[1] + OUTER + GATE,
        max_role(
            COMMON + NONLINEAR_VALIDATE + size_of::<NativeMnaGeneralPolicyErrorV1>(),
            COMMON + NONLINEAR_INITIAL,
        ),
    ),
    DIRECTION
        + max_role(
            MNA_CORRECTION_METADATA_ROLES_V1[0],
            size_of::<CscShapeV1>()
                + size_of::<u128>()
                + size_of::<&mut u128>()
                + max_role(
                    CSC_VALIDATION_METADATA_BYTES_V1,
                    size_of::<Result<CanonicalCscViewV1, CscErrorV1>>() + K,
                ),
        ),
    DIRECTION
        + K
        + max_role(
            MNA_CORRECTION_METADATA_ROLES_V1[1],
            size_of::<Result<(PinnedF64V1, F64AllocationReceiptV1), F64ErrorV1>>(),
        ),
    DIRECTION + K + H + max_role(max_roles(NATIVE_CSC_LU_FACTOR_METADATA_ROLES_V1), RF),
    DIRECTION + K + H + F + max_role(max_roles(NATIVE_CSC_LU_SOLVE_METADATA_ROLES_V1), RS),
    DIRECTION
        + K
        + H
        + max_role(
            MNA_CORRECTION_METADATA_ROLES_V1[3],
            max_role(
                size_of::<Result<NativeMnaCorrectionAuditReceiptV1, NativeMnaCorrectionAuditErrorV1>>(
                ),
                size_of::<ContextInner>() + NORMAL_PIN_CLEANUP + F + 2 * H,
            ),
        ),
    APPLICATION
        + max_role(
            NATIVE_MNA_NONLINEAR_METADATA_ROLES_V1[3],
            NATIVE_MNA_NONLINEAR_METADATA_ROLES_V1[4],
        ),
    APPLICATION
        + max_role(
            NATIVE_MNA_NONLINEAR_METADATA_ROLES_V1[5],
            max_role(
                NATIVE_MNA_NONLINEAR_METADATA_ROLES_V1[6],
                NATIVE_MNA_NONLINEAR_METADATA_ROLES_V1[7],
            ),
        ),
    TERMINAL
        + max_role(
            max_roles(NATIVE_MNA_VOLTAGE_GAUGE_METADATA_ROLES_V1),
            GAUGE_RESULT,
        ),
    TERMINAL + CSC_LOCAL + max_role(CSC_VALIDATION_METADATA_BYTES_V1, CSC_RETURN),
    TERMINAL
        + K
        + max_role(
            max_roles(NATIVE_CSC_LU_FACTOR_METADATA_ROLES_V1),
            max_role(RF, size_of::<ContextInner>() + NORMAL_PIN_CLEANUP + F),
        ),
    TERMINAL + max_role(max_roles(NATIVE_MNA_PHYSICAL_METADATA_ROLES_V1), PHY_RETURN),
    max_role(
        NATIVE_MNA_TRANSIENT_METADATA_ROLES_V1[4] + OUTER + GATE,
        max_role(
            NATIVE_MNA_TRANSIENT_METADATA_ROLES_V1[5] + OUTER + GATE + size_of::<GeneralError>(),
            TERMINAL
                + max_role(
                    STOP_RETURN,
                    size_of::<GeneralDiagnostic>() + size_of::<GeneralError>(),
                ),
        ),
    ),
    PUBLISH
        + size_of::<&mut GeneralPublicationBundle>()
        + H
        + size_of::<NativeMnaAcceptedStateDescriptorV1>()
        + size_of::<NativeMnaInitialAcceptanceDispositionV1>()
        + size_of::<[u64; 2]>()
        + max_role(
            TRANSIENT_METER + TRANSIENT_PUBLISH_MODE_CHECK,
            TRANSIENT_BIND + size_of::<WorkPrepayReceiptV1>() + ENVELOPE,
        ),
    PUBLISH
        + max_role(
            size_of::<NativeMnaAcceptedStateV1>()
                + size_of::<GeneralReceipt>()
                + size_of::<NativeMnaAcceptedStateDescriptorV1>()
                + size_of::<NativeMnaInitialAcceptanceDispositionV1>()
                + size_of::<WorkPrepayReceiptV1>(),
            size_of::<GeneralError>() + H + size_of::<ContextInner>() + NORMAL_PIN_CLEANUP,
        ),
    size_of::<ResourceContextV1>()
        + size_of::<NativeMnaGeneralPermitV1>()
        + size_of::<ResourceContextQuoteV1>(),
];
pub const NATIVE_MNA_GENERAL_METADATA_SHELL_BYTES_V1: u64 = {
    let max = max_role(
        NATIVE_MNA_TRANSIENT_METADATA_SHELL_BYTES_V1 as usize,
        max_role(
            SHELL_BYTES as usize,
            max_roles(NATIVE_MNA_GENERAL_METADATA_ROLES_V1),
        ),
    );
    assert!(max as u128 <= u64::MAX as u128);
    max as u64
};

/// Explicit driven general capability, retaining the genuine transient and
/// PWL permits, without exposing either one.
pub struct NativeMnaDrivenGeneralPermitV1 {
    driven: NativeMnaDrivenPermitV1,
}
impl NativeMnaDrivenGeneralPermitV1 {
    pub(super) fn driven_ref(&self) -> &NativeMnaDrivenPermitV1 {
        &self.driven
    }
    pub(super) fn driven_mut(&mut self) -> &mut NativeMnaDrivenPermitV1 {
        &mut self.driven
    }
}
impl std::fmt::Debug for NativeMnaDrivenGeneralPermitV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaDrivenGeneralPermitV1")
            .finish_non_exhaustive()
    }
}
const _: () = {
    assert!(size_of::<NativeMnaDrivenGeneralPermitV1>() == size_of::<NativeMnaDrivenPermitV1>());
    assert!(
        std::mem::align_of::<NativeMnaDrivenGeneralPermitV1>()
            == std::mem::align_of::<NativeMnaDrivenPermitV1>()
    );
};
pub fn quote_native_mna_driven_general_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_DRIVEN_GENERAL_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_driven_general_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaDrivenGeneralPermitV1), E> {
    create_driven_general_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVEN_GENERAL_METADATA_SHELL_BYTES_V1,
    )
}
pub(super) fn create_driven_general_with_shell(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
    shell: u64,
) -> Result<(ResourceContextV1, NativeMnaDrivenGeneralPermitV1), E> {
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
    Ok((context, NativeMnaDrivenGeneralPermitV1 { driven }))
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaDrivenGeneralAcceptanceReceiptV1 {
    pub acceptance: NativeMnaDrivenAcceptanceReceiptV1,
    pub previous_lineage_id: Option<u64>,
    pub older_lineage_id: Option<u64>,
    pub linear: NativeMnaGeneralLinearPolicyV1,
    pub directions: NativeMnaGeneralDirectionProgressV1,
    pub gauge: NativeMnaVoltageGaugeReceiptV1,
    pub canonical: NativeMnaOpenCanonicalReceiptV1,
    pub terminal_factor: NativeCscLuFactorReceiptV1,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenGeneralAcceptanceCauseV1 {
    Lower(NativeMnaDrivenAcceptanceErrorV1),
    Policy {
        completed: NativeMnaInitialAcceptanceCompletedV1,
        sample: NativeMnaDrivePwlReceiptV1,
        error: NativeMnaGeneralPolicyErrorV1,
    },
    Direction {
        completed: NativeMnaInitialAcceptanceCompletedV1,
        sample: NativeMnaDrivePwlReceiptV1,
        progress: NativeMnaGeneralDirectionFailureV1,
    },
    Diagnostic {
        completed: NativeMnaInitialAcceptanceCompletedV1,
        sample: NativeMnaDrivePwlReceiptV1,
        cause: NativeMnaGeneralDiagnosticCauseV1,
    },
}
#[derive(Debug, PartialEq)]
pub struct NativeMnaDrivenGeneralAcceptanceErrorV1 {
    pub linear: NativeMnaGeneralLinearPolicyV1,
    pub directions: NativeMnaGeneralDirectionProgressV1,
    pub gauge: Option<NativeMnaVoltageGaugeReceiptV1>,
    pub canonical: Option<NativeMnaOpenCanonicalReceiptV1>,
    pub terminal_factor: Option<NativeCscLuFactorReceiptV1>,
    pub cause: NativeMnaDrivenGeneralAcceptanceCauseV1,
}
use NativeMnaDrivenGeneralAcceptanceCauseV1 as DrivenGeneralCause;
use NativeMnaDrivenGeneralAcceptanceErrorV1 as DrivenGeneralError;
use NativeMnaDrivenGeneralAcceptanceReceiptV1 as DrivenGeneralReceipt;

impl DrivenAcceptanceEnvelope<GeneralGate> for DrivenGeneralReceipt {
    fn assembler<'a>(
        gate: &'a mut GeneralGate,
        program: &'a NativeMnaDriveProgramDescriptorV1,
        sample: &'a NativeMnaDrivePwlReceiptV1,
    ) -> impl FnOnce(NativeMnaTransientAcceptanceReceiptV1, Option<u64>, Option<u64>) -> Option<Self> + 'a
    where
        GeneralGate: 'a,
        Self: 'a,
    {
        let evidence = &mut gate.evidence;
        driven_assembler_capture::<_, 3>(
            move |acceptance: NativeMnaTransientAcceptanceReceiptV1,
                  previous: Option<u64>,
                  older: Option<u64>| {
                if !driven_sample_matches(&acceptance, previous, program, sample) {
                    return None;
                }
                evidence.checked_proof(&acceptance, previous, older)?;
                // Construct this real envelope directly: there is no intermediate
                // undriven GeneralReceipt or second sample to retain.
                Some(Self {
                    acceptance: NativeMnaDrivenAcceptanceReceiptV1 {
                        acceptance,
                        program: *program,
                        sample: *sample,
                    },
                    previous_lineage_id: previous,
                    older_lineage_id: older,
                    linear: evidence.linear,
                    directions: evidence.directions,
                    gauge: evidence.gauge?,
                    canonical: evidence.canonical?,
                    terminal_factor: evidence.terminal_factor?,
                })
            },
        )
    }
}
impl GeneralPublicationBundle {
    fn driven_error(self, cause: DrivenGeneralCause) -> DrivenGeneralError {
        DrivenGeneralError {
            linear: self.linear,
            directions: self.directions,
            gauge: self.gauge,
            canonical: self.canonical,
            terminal_factor: self.terminal_factor,
            cause,
        }
    }
}
impl GeneralGate {
    #[inline(never)]
    fn driven_failure(self, stop: DrivenStop<()>) -> DrivenGeneralError {
        let cause = match stop {
            DrivenStop::Lower(error) => DrivenGeneralCause::Lower(error),
            DrivenStop::Eligibility((), completed, sample) => match self.result {
                GateResult::Policy(error) => DrivenGeneralCause::Policy {
                    completed,
                    sample,
                    error,
                },
                GateResult::Direction(progress) => DrivenGeneralCause::Direction {
                    completed,
                    sample,
                    progress,
                },
                GateResult::Diagnostic(cause) => DrivenGeneralCause::Diagnostic {
                    completed,
                    sample,
                    cause,
                },
                _ => DrivenGeneralCause::Diagnostic {
                    completed,
                    sample,
                    cause: GeneralDiagnostic::Invariant,
                },
            },
        };
        self.evidence.driven_error(cause)
    }
}
type DrivenGeneralAccepted<'j> = (NativeMnaDrivenAcceptedStateV1<'j>, DrivenGeneralReceipt);
impl JobBudgetV1 {
    pub fn accept_native_mna_driven_general_initial_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenGeneralPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        initial_time: f64,
        linear: LinearPolicy,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<DrivenGeneralAccepted<'j>, DrivenGeneralError> {
        self.accept_driven_general_initial_inner(
            &mut permit.driven,
            structure,
            guess,
            program,
            initial_time,
            linear,
            policy,
            cancel,
        )
    }
    pub(super) fn accept_driven_general_initial_inner<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        initial_time: f64,
        linear: LinearPolicy,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<DrivenGeneralAccepted<'j>, DrivenGeneralError> {
        let (time, completed) = self
            .bind_driven_initial(
                permit,
                structure,
                guess,
                program,
                initial_time,
                OpenAuthority,
                cancel,
            )
            .map_err(|error| {
                GeneralPublicationBundle::new(linear).driven_error(DrivenGeneralCause::Lower(error))
            })?;
        self.finish_driven_general(
            permit, structure, guess, program, time, completed, linear, policy, cancel,
        )
    }
    pub fn accept_native_mna_driven_general_be_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenGeneralPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        target_time: f64,
        linear: LinearPolicy,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<DrivenGeneralAccepted<'j>, DrivenGeneralError> {
        self.accept_driven_general_be_inner(
            &mut permit.driven,
            structure,
            guess,
            program,
            previous,
            target_time,
            linear,
            policy,
            cancel,
        )
    }
    pub(super) fn accept_driven_general_be_inner<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        target_time: f64,
        linear: LinearPolicy,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<DrivenGeneralAccepted<'j>, DrivenGeneralError> {
        let (time, completed) = self
            .bind_driven_be(
                permit,
                structure,
                guess,
                program,
                previous,
                target_time,
                OpenAuthority,
                cancel,
            )
            .map_err(|error| {
                GeneralPublicationBundle::new(linear).driven_error(DrivenGeneralCause::Lower(error))
            })?;
        self.finish_driven_general(
            permit, structure, guess, program, time, completed, linear, policy, cancel,
        )
    }
    pub fn accept_native_mna_driven_general_bdf2_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenGeneralPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        older: &NativeMnaDrivenAcceptedStateV1<'j>,
        target_time: f64,
        linear: LinearPolicy,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<DrivenGeneralAccepted<'j>, DrivenGeneralError> {
        self.accept_driven_general_bdf2_inner(
            &mut permit.driven,
            structure,
            guess,
            program,
            previous,
            older,
            target_time,
            linear,
            policy,
            cancel,
        )
    }
    pub(super) fn accept_driven_general_bdf2_inner<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        older: &NativeMnaDrivenAcceptedStateV1<'j>,
        target_time: f64,
        linear: LinearPolicy,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<DrivenGeneralAccepted<'j>, DrivenGeneralError> {
        let (time, completed) = self
            .bind_driven_bdf2(
                permit,
                structure,
                guess,
                program,
                previous,
                older,
                target_time,
                OpenAuthority,
                cancel,
            )
            .map_err(|error| {
                GeneralPublicationBundle::new(linear).driven_error(DrivenGeneralCause::Lower(error))
            })?;
        self.finish_driven_general(
            permit, structure, guess, program, time, completed, linear, policy, cancel,
        )
    }
    #[inline(never)]
    fn finish_driven_general<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        time: AcceptanceTime<'_>,
        completed: NativeMnaInitialAcceptanceCompletedV1,
        linear: LinearPolicy,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<DrivenGeneralAccepted<'j>, DrivenGeneralError> {
        let mut gate = GeneralGate::new(linear);
        match self.finish_driven_acceptance_backend::<DrivenGeneralReceipt,GeneralGate,(),GeneralBackend,LinearPolicy>(
            permit,structure,guess,program,time,completed,linear,policy,cancel,&mut gate,
        ){
            Ok(result)=>Ok(result),
            Err(stop)=>Err(gate.driven_failure(stop)),
        }
    }
}

// Actual driven roles increase only the explicit driven-general shell. The
// original general lane remains zero-sized for the drive key; old quotes
// and all old numerical phase counts retain their original definitions.
const DG_OLD: [usize; 17] = NATIVE_MNA_GENERAL_METADATA_ROLES_V1;
const DD_OLD: [usize; 8] = NATIVE_MNA_DRIVEN_METADATA_ROLES_V1;
const DG_OUTER: usize = DRIVEN_OUTER - TRANSIENT_OUTER;
const DG_A: usize = max_role(DRIVEN_AUTH, max_role(DRIVEN_CURSOR, DRIVEN_ROSTER));
const DG_L: usize = DRIVEN_CURRENT_DELTA
    + DRIVEN_PARTS_DELTA
    + 2 * DRIVEN_VIEW_DELTA
    + 2 * DRIVEN_KEY_DELTA
    + size_of::<SizedDrivenSeal>();
const DG_PREFIX: usize =
    size_of::<GeneralPrefix<SizedDrivenSeal>>().saturating_sub(size_of::<GeneralPrefix>());
const DG_ORIGIN: usize =
    size_of::<DirectionOrigin<SizedDrivenSeal>>().saturating_sub(size_of::<DirectionOrigin>());
const DG_BASE: usize = DG_OUTER + DRIVEN_RETAINED_SAMPLE + DG_L + DG_A;
const DG_DIR: usize = DG_BASE + DG_ORIGIN + DRIVEN_VIEW_DELTA;
const DG_READY: usize = size_of::<
    Result<
        (
            PinnedF64V1,
            NativeMnaInitialAcceptanceDispositionV1,
            NativeMnaInitialAcceptanceCompletedV1,
        ),
        ReadyStop<()>,
    >,
>();
const DG_SAMPLE_RETURN: usize = size_of::<
    Result<(NativeMnaDrivePwlSampleV1, NativeMnaDrivePwlReceiptV1), NativeMnaDrivePwlErrorV1>,
>();
const DG_ASM: usize = size_of::<&mut GeneralPublicationBundle>()
    + size_of::<&NativeMnaDriveProgramDescriptorV1>()
    + size_of::<&NativeMnaDrivePwlReceiptV1>()
    + size_of::<&NativeMnaDriveProgramDescriptorV1>()
    + size_of::<u64>();
const DG_ENVELOPE: usize = max_role(
    size_of::<NativeMnaTransientAcceptanceReceiptV1>() + size_of::<Option<DrivenGeneralReceipt>>(),
    size_of::<NativeMnaDrivenAcceptedStateV1>() + size_of::<DrivenGeneralReceipt>(),
);
const DG_AFTER_SAMPLE: usize = DRIVEN_OUTER + TRANSIENT_VALIDATED + OUTER + GATE;
pub const NATIVE_MNA_DRIVEN_GENERAL_METADATA_ROLES_V1: [usize; 19] = [
    max_role(
        max_role(
            max_role(DD_OLD[0], NATIVE_MNA_DRIVEN_BE_METADATA_ROLES_V1[0]),
            max_role(
                NATIVE_MNA_DRIVEN_BDF2_METADATA_ROLES_V1[0],
                DG_OLD[0] + DG_OUTER,
            ),
        ) + OUTER,
        size_of::<DrivenGeneralError>() + DRIVEN_OUTER + size_of::<LinearPolicy>(),
    ),
    DG_AFTER_SAMPLE
        + max_role(
            NATIVE_MNA_DRIVE_PWL_METADATA_SHELL_BYTES_V1 as usize,
            DG_SAMPLE_RETURN,
        ),
    max_role(
        DG_OLD[1] + DG_BASE,
        DG_AFTER_SAMPLE + DRIVEN_RETAINED_SAMPLE + DRIVEN_EVAL,
    ),
    DG_OLD[2] + DG_DIR,
    DG_OLD[3] + DG_DIR,
    DG_OLD[4] + DG_DIR,
    DG_OLD[5] + DG_DIR,
    DG_OLD[6] + DG_DIR,
    DG_OLD[7] + DG_BASE + DG_PREFIX,
    DG_OLD[8] + DG_BASE + DG_PREFIX + DRIVEN_PARTS_DELTA + DRIVEN_VIEW_DELTA,
    DG_OLD[9] + DG_BASE + DRIVEN_VIEW_DELTA,
    DG_OLD[10] + DG_BASE + DRIVEN_VIEW_DELTA,
    DG_OLD[11] + DG_BASE + DRIVEN_VIEW_DELTA,
    max_role(
        DG_OLD[12] + DG_BASE + DRIVEN_VIEW_DELTA,
        TERMINAL + DG_OUTER + DRIVEN_RETAINED_SAMPLE + DG_L + DRIVEN_PHYSICAL,
    ),
    max_role(
        max_role(
            DG_OLD[13] + DG_BASE + DRIVEN_TERMINAL_DELTA,
            DD_OLD[5] + OUTER + GATE,
        ),
        max_role(
            DD_OLD[7]
                + OUTER
                + GATE
                + max_role(size_of::<DrivenStop<()>>(), size_of::<DrivenGeneralError>()),
            TERMINAL + DG_BASE + size_of::<DrivenGeneralError>(),
        ),
    ),
    DG_AFTER_SAMPLE
        + size_of::<NativeMnaDrivePwlSampleV1>()
        + size_of::<NativeMnaDrivePwlReceiptV1>()
        + DG_READY
        + size_of::<ContextInner>()
        + NORMAL_PIN_CLEANUP,
    DG_AFTER_SAMPLE
        + size_of::<NativeMnaDriveProgramDescriptorV1>()
        + size_of::<NativeMnaDrivePwlReceiptV1>()
        + size_of::<PinnedF64V1>()
        + size_of::<NativeMnaAcceptedStateDescriptorV1>()
        + size_of::<NativeMnaInitialAcceptanceDispositionV1>()
        + size_of::<[u64; 2]>()
        + max_role(
            TRANSIENT_METER + TRANSIENT_PUBLISH_MODE_CHECK + DG_ASM,
            TRANSIENT_BIND + size_of::<WorkPrepayReceiptV1>() + DG_ASM + DG_ENVELOPE,
        ),
    DG_AFTER_SAMPLE
        + max_role(
            DG_ENVELOPE,
            max_role(
                size_of::<DrivenGeneralError>()
                    + size_of::<PinnedF64V1>()
                    + size_of::<ContextInner>()
                    + NORMAL_PIN_CLEANUP,
                size_of::<DrivenStop<()>>() + size_of::<NativeMnaDrivenAcceptanceErrorV1>(),
            ),
        ),
    size_of::<ResourceContextV1>()
        + size_of::<NativeMnaDrivenGeneralPermitV1>()
        + size_of::<ResourceContextQuoteV1>(),
];
pub const NATIVE_MNA_DRIVEN_GENERAL_METADATA_SHELL_BYTES_V1: u64 = {
    let max = max_role(
        max_role(
            NATIVE_MNA_GENERAL_METADATA_SHELL_BYTES_V1 as usize,
            NATIVE_MNA_DRIVEN_OPEN_METADATA_SHELL_BYTES_V1 as usize,
        ),
        max_role(
            SHELL_BYTES as usize,
            max_roles(NATIVE_MNA_DRIVEN_GENERAL_METADATA_ROLES_V1),
        ),
    );
    assert!(max as u128 <= u64::MAX as u128);
    max as u64
};

/// Quote a driven-general context large enough for the explicit Event path.
/// The same opaque permit is used for Initial, Event, BE and BDF2; the
/// ordinary driven-general quote remains unchanged.
pub fn quote_native_mna_driven_general_event_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_DRIVEN_GENERAL_EVENT_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_driven_general_event_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaDrivenGeneralPermitV1), E> {
    create_driven_general_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVEN_GENERAL_EVENT_METADATA_SHELL_BYTES_V1,
    )
}

/// A genuine same-time right-program acceptance; the authentic left
/// generation is copied once, after successful atomic publication.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaDrivenGeneralEventAcceptanceReceiptV1 {
    pub previous_program: NativeMnaDriveProgramDescriptorV1,
    pub acceptance: NativeMnaDrivenGeneralAcceptanceReceiptV1,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenGeneralEventAcceptanceCauseV1 {
    Lower(NativeMnaDrivenEventAcceptanceErrorV1),
    Policy {
        completed: NativeMnaInitialAcceptanceCompletedV1,
        sample: NativeMnaDrivePwlReceiptV1,
        error: NativeMnaGeneralPolicyErrorV1,
    },
    Direction {
        completed: NativeMnaInitialAcceptanceCompletedV1,
        sample: NativeMnaDrivePwlReceiptV1,
        progress: NativeMnaGeneralDirectionFailureV1,
    },
    Diagnostic {
        completed: NativeMnaInitialAcceptanceCompletedV1,
        sample: NativeMnaDrivePwlReceiptV1,
        cause: NativeMnaGeneralDiagnosticCauseV1,
    },
}
#[derive(Debug, PartialEq)]
pub struct NativeMnaDrivenGeneralEventAcceptanceErrorV1 {
    pub linear: NativeMnaGeneralLinearPolicyV1,
    pub directions: NativeMnaGeneralDirectionProgressV1,
    pub gauge: Option<NativeMnaVoltageGaugeReceiptV1>,
    pub canonical: Option<NativeMnaOpenCanonicalReceiptV1>,
    pub terminal_factor: Option<NativeCscLuFactorReceiptV1>,
    pub cause: NativeMnaDrivenGeneralEventAcceptanceCauseV1,
}
use NativeMnaDrivenGeneralEventAcceptanceCauseV1 as GeneralEventCause;
use NativeMnaDrivenGeneralEventAcceptanceErrorV1 as GeneralEventError;
use NativeMnaDrivenGeneralEventAcceptanceReceiptV1 as GeneralEventReceipt;
impl GeneralEventError {
    fn bind(linear: LinearPolicy, error: NativeMnaDrivenEventAcceptanceErrorV1) -> Self {
        Self {
            linear,
            directions: NativeMnaGeneralDirectionProgressV1::default(),
            gauge: None,
            canonical: None,
            terminal_factor: None,
            cause: GeneralEventCause::Lower(error),
        }
    }
}
impl From<DrivenGeneralError> for GeneralEventError {
    #[inline(never)]
    fn from(error: DrivenGeneralError) -> Self {
        let DrivenGeneralError {
            linear,
            directions,
            gauge,
            canonical,
            terminal_factor,
            cause,
        } = error;
        let cause = match cause {
            DrivenGeneralCause::Lower(error) => {
                GeneralEventCause::Lower(NativeMnaDrivenEventAcceptanceErrorV1::Lower { error })
            }
            DrivenGeneralCause::Policy {
                completed,
                sample,
                error,
            } => GeneralEventCause::Policy {
                completed,
                sample,
                error,
            },
            DrivenGeneralCause::Direction {
                completed,
                sample,
                progress,
            } => GeneralEventCause::Direction {
                completed,
                sample,
                progress,
            },
            DrivenGeneralCause::Diagnostic {
                completed,
                sample,
                cause,
            } => GeneralEventCause::Diagnostic {
                completed,
                sample,
                cause,
            },
        };
        Self {
            linear,
            directions,
            gauge,
            canonical,
            terminal_factor,
            cause,
        }
    }
}
impl JobBudgetV1 {
    /// Explicit authored same-time transition. The existing Event bind
    /// authenticates the immutable left and right programs and previous
    /// state. Only the right program is sampled by the shared lower.
    pub fn accept_native_mna_driven_general_event_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenGeneralPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        old_program: &NativeMnaDriveProgramV1<'_, 'j>,
        right_program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        linear: LinearPolicy,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, GeneralEventReceipt), GeneralEventError> {
        self.accept_driven_general_event_inner(
            &mut permit.driven,
            structure,
            guess,
            old_program,
            right_program,
            previous,
            linear,
            policy,
            cancel,
        )
    }
    pub(super) fn accept_driven_general_event_inner<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        old_program: &NativeMnaDriveProgramV1<'_, 'j>,
        right_program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        linear: LinearPolicy,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<(NativeMnaDrivenAcceptedStateV1<'j>, GeneralEventReceipt), GeneralEventError> {
        let (time, completed) = self
            .bind_driven_event(
                permit,
                structure,
                guess,
                old_program,
                right_program,
                previous,
                OpenAuthority,
                cancel,
                |_, _| {
                    // The preceding genuine job/permit/state/left-program bind
                    // has already run under the shared ledger guard. The actual
                    // immutable quote, not caller-supplied words, funds this
                    // larger explicit Event scope.
                    let need = NATIVE_MNA_DRIVEN_GENERAL_EVENT_METADATA_SHELL_BYTES_V1;
                    let cap = self.ctx.quote.metadata.shell_bytes;
                    if cap < need {
                        return Err(NativeMnaInitialAcceptanceCompletedV1::default()
                            .fail(
                                AS::Bind,
                                AC::Ledger {
                                    error: limit(
                                        ResourceLedgerCodeV1::MetadataLimit,
                                        ResourceLedgerDimensionV1::MetadataBytes,
                                        Some(ResourceLedgerLayerV1::Metadata),
                                        u128::from(need),
                                        u128::from(cap),
                                    ),
                                },
                                None,
                            )
                            .into());
                    }
                    Ok(())
                },
            )
            .map_err(|error| GeneralEventError::bind(linear, error))?;
        let (state, acceptance) = self.finish_driven_general(
            permit,
            structure,
            guess,
            right_program,
            time,
            completed,
            linear,
            policy,
            cancel,
        )?;
        // No fallible action after actual acceptance. The left descriptor
        // is returned once and the right sample is already in acceptance.
        Ok((
            state,
            GeneralEventReceipt {
                previous_program: old_program.descriptor(),
                acceptance,
            },
        ))
    }
}

// Only the left-program reference lives through the genuine shared driven
// lower. The shell guard is a real compact bind phase, and the final
// moved envelopes are disjoint success/error branches.
const DGE_BASE: [usize; 19] = NATIVE_MNA_DRIVEN_GENERAL_METADATA_ROLES_V1;
const DGE_LEFT: usize = size_of::<&NativeMnaDriveProgramV1>();
const DGE_BIND: usize = 2 * size_of::<&NativeMnaDriveProgramDescriptorV1>();
const DGE_EXTRA: usize = size_of::<&JobBudgetV1>()
    + size_of::<[u64; 2]>()
    + size_of::<NativeMnaDrivenEventAcceptanceErrorV1>()
    + size_of::<ResourceLedgerErrorV1>();
const DGE_PROGRESS: usize =
    size_of::<DrivenGeneralError>().saturating_sub(size_of::<DrivenGeneralCause>());
const DGE_FAILURE: usize = max_role(
    size_of::<GeneralEventError>(),
    DGE_PROGRESS
        + max_role(
            size_of::<NativeMnaDrivenEventAcceptanceErrorV1>(),
            max_role(
                size_of::<DrivenGeneralCause>(),
                size_of::<GeneralEventCause>(),
            ),
        ),
);
const DGE_WRAP: usize = max_role(
    size_of::<NativeMnaDrivenAcceptedStateV1>()
        + size_of::<DrivenGeneralReceipt>()
        + size_of::<NativeMnaDriveProgramDescriptorV1>(),
    size_of::<NativeMnaDrivenAcceptedStateV1>() + size_of::<GeneralEventReceipt>(),
);
pub const NATIVE_MNA_DRIVEN_GENERAL_EVENT_METADATA_ROLES_V1: [usize; 19] = [
    max_role(
        max_role(
            NATIVE_MNA_DRIVEN_EVENT_METADATA_ROLES_V1[0]
                - size_of::<&mut NativeMnaDrivenEventPermitV1>()
                + OUTER
                + DGE_EXTRA,
            DGE_BASE[0] + DGE_LEFT + DGE_BIND + DGE_EXTRA,
        ),
        DRIVEN_OUTER + OUTER + DGE_LEFT + DGE_FAILURE,
    ),
    DGE_BASE[1] + DGE_LEFT,
    DGE_BASE[2] + DGE_LEFT,
    DGE_BASE[3] + DGE_LEFT,
    DGE_BASE[4] + DGE_LEFT,
    DGE_BASE[5] + DGE_LEFT,
    DGE_BASE[6] + DGE_LEFT,
    DGE_BASE[7] + DGE_LEFT,
    DGE_BASE[8] + DGE_LEFT,
    DGE_BASE[9] + DGE_LEFT,
    DGE_BASE[10] + DGE_LEFT,
    DGE_BASE[11] + DGE_LEFT,
    DGE_BASE[12] + DGE_LEFT,
    DGE_BASE[13] + DGE_LEFT,
    max_role(
        DGE_BASE[14] + DGE_LEFT,
        DRIVEN_OUTER + OUTER + DGE_LEFT + GATE + DGE_FAILURE,
    ),
    DGE_BASE[15] + DGE_LEFT,
    DGE_BASE[16] + DGE_LEFT,
    max_role(
        DGE_BASE[17] + DGE_LEFT,
        DRIVEN_OUTER + OUTER + DGE_LEFT + max_role(DGE_WRAP, DGE_FAILURE),
    ),
    DGE_BASE[18],
];
pub const NATIVE_MNA_DRIVEN_GENERAL_EVENT_METADATA_SHELL_BYTES_V1: u64 = {
    let max = max_role(
        max_role(
            NATIVE_MNA_DRIVEN_GENERAL_METADATA_SHELL_BYTES_V1 as usize,
            NATIVE_MNA_DRIVEN_OPEN_METADATA_SHELL_BYTES_V1 as usize,
        ),
        max_role(
            NATIVE_MNA_DRIVEN_EVENT_METADATA_SHELL_BYTES_V1 as usize,
            max_role(
                SHELL_BYTES as usize,
                max_roles(NATIVE_MNA_DRIVEN_GENERAL_EVENT_METADATA_ROLES_V1),
            ),
        ),
    );
    assert!(max as u128 <= u64::MAX as u128);
    max as u64
};
