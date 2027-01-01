//! Explicit open-aware direct acceptance, using one actual native controller.
//! Gauge reference and sufficient rank proof gate every real converged state.
#![allow(clippy::result_large_err)]
use super::super::super::csc_native::CSC_VALIDATION_METADATA_BYTES_V1;
use super::*;

pub struct NativeMnaOpenPermitV1 {
    transient: NativeMnaTransientPermitV1,
}
impl std::fmt::Debug for NativeMnaOpenPermitV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaOpenPermitV1")
            .finish_non_exhaustive()
    }
}
pub(super) struct OpenAuthority;
impl RepairBindAuthority for OpenAuthority {
    const ACTIVE: bool = false;
    const OPEN: bool = true;
    fn local(&self, _: &Arc<ContextInner>) -> bool {
        true
    }
}
const _: () = {
    assert!(size_of::<OpenAuthority>() == 0);
    assert!(size_of::<NativeMnaOpenPermitV1>() == size_of::<NativeMnaTransientPermitV1>());
    assert!(
        std::mem::align_of::<NativeMnaOpenPermitV1>()
            == std::mem::align_of::<NativeMnaTransientPermitV1>()
    );
};
pub fn quote_native_mna_open_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(request, slots, NATIVE_MNA_OPEN_METADATA_SHELL_BYTES_V1)
}
pub fn create_native_mna_open_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaOpenPermitV1), E> {
    let context = create_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_OPEN_METADATA_SHELL_BYTES_V1,
    )?;
    let permit = NativeMnaOpenPermitV1 {
        transient: NativeMnaTransientPermitV1 {
            nonlinear: NativeMnaNonlinearPermitV1 {
                context: Arc::clone(&context.inner),
            },
            next_lineage: 1,
        },
    };
    Ok((context, permit))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaOpenCanonicalReceiptV1 {
    pub matrix: NativeCscDescriptorV1,
    pub prepaid: u128,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeMnaOpenDiagnosticProgressV1 {
    pub gauge: Option<NativeMnaVoltageGaugeReceiptV1>,
    pub canonical: Option<NativeMnaOpenCanonicalReceiptV1>,
    pub rank: Option<NativeCscRankReceiptV1>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaOpenAcceptanceReceiptV1 {
    pub acceptance: NativeMnaTransientAcceptanceReceiptV1,
    pub previous_lineage_id: Option<u64>,
    pub older_lineage_id: Option<u64>,
    pub gauge: NativeMnaVoltageGaugeReceiptV1,
    pub canonical: NativeMnaOpenCanonicalReceiptV1,
    pub rank: NativeCscRankReceiptV1,
}
#[derive(Debug, PartialEq)]
pub enum NativeMnaOpenDiagnosticCauseV1 {
    Gauge(NativeMnaVoltageGaugeErrorV1),
    Floating,
    Canonical { error: CscErrorV1, prepaid: u128 },
    Rank(NativeCscRankErrorV1),
    SingularWitness,
    Unproven,
    Invariant,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)] // actual typed lower failure, no hidden heap
pub enum NativeMnaOpenAcceptanceCauseV1 {
    Lower(NativeMnaInitialAcceptanceErrorV1),
    Diagnostic {
        completed: NativeMnaInitialAcceptanceCompletedV1,
        cause: NativeMnaOpenDiagnosticCauseV1,
    },
}
#[derive(Debug, PartialEq)]
pub struct NativeMnaOpenAcceptanceErrorV1 {
    pub diagnostics: NativeMnaOpenDiagnosticProgressV1,
    pub cause: NativeMnaOpenAcceptanceCauseV1,
}
use NativeMnaOpenAcceptanceCauseV1 as Cause;
use NativeMnaOpenAcceptanceErrorV1 as Error;
use NativeMnaOpenAcceptanceReceiptV1 as Receipt;
use NativeMnaOpenCanonicalReceiptV1 as Canonical;
use NativeMnaOpenDiagnosticCauseV1 as Diagnostic;
use NativeMnaOpenDiagnosticProgressV1 as Progress;
type OpenResult<T> = Result<T, Error>;
impl From<NativeMnaInitialAcceptanceErrorV1> for Error {
    fn from(error: NativeMnaInitialAcceptanceErrorV1) -> Self {
        Self {
            diagnostics: Progress::default(),
            cause: Cause::Lower(error),
        }
    }
}
pub(super) fn actual_matrix(
    d: &NativeMnaEvaluationDescriptorV1,
    m: &NativeCscDescriptorV1,
) -> bool {
    m.shape.rows == d.source.unknowns
        && m.shape.cols == d.source.unknowns
        && m.nnz == d.numeric_nnz
        && [m.ptr_owner, m.row_owner] == d.numeric_coordinate_owner_ids
        && m.value_owner == d.output_owner_ids[2]
}
/// Shared authentic terminal gauge and original CSC admission. No rank backend here.
pub(super) fn prove_open_prefix<'a, 'j, D: DriveLane>(
    job: &'a JobBudgetV1,
    view: NativeMnaEvaluationView<'a, 'j, D>,
    receipt: &NativeMnaNonlinearReceiptV1,
    cancel: &AtomicBool,
    gauge_progress: &mut Option<NativeMnaVoltageGaugeReceiptV1>,
    canonical_progress: &mut Option<Canonical>,
) -> Result<CanonicalCscViewV1<'a>, Diagnostic> {
    let descriptor = view.descriptor_ref();
    if *descriptor != receipt.final_eval_descriptor {
        return Err(Diagnostic::Invariant);
    }
    #[cfg(test)]
    checkpoint(TestPoint::NativeMnaOpenBeforeGauge {
        descriptor: *descriptor,
    });
    let gauge = job
        .gauge_mna_view(view, cancel)
        .map_err(Diagnostic::Gauge)?;
    let outcome = gauge.outcome;
    *gauge_progress = Some(gauge);
    #[cfg(test)]
    checkpoint(TestPoint::NativeMnaOpenAfterGauge { outcome });
    if !matches!(outcome, NativeMnaVoltageGaugeOutcomeV1::Referenced { .. }) {
        return Err(Diagnostic::Floating);
    }
    if gauge.descriptor != *descriptor {
        return Err(Diagnostic::Invariant);
    }
    #[cfg(test)]
    checkpoint(TestPoint::NativeMnaOpenBeforeCanonical {
        descriptor: *descriptor,
    });
    let n = descriptor.source.unknowns;
    let mut prepaid = 0;
    let canonical = job
        .validate_csc_accounted_into(
            CscShapeV1 { rows: n, cols: n },
            view.col_ptr(),
            view.row_idx(),
            view.jacobian_values(),
            cancel,
            &mut prepaid,
        )
        .map_err(|error| Diagnostic::Canonical { error, prepaid })?;
    let matrix = canonical.descriptor();
    *canonical_progress = Some(Canonical { matrix, prepaid });
    #[cfg(test)]
    checkpoint(TestPoint::NativeMnaOpenAfterCanonical { matrix, prepaid });
    if !actual_matrix(descriptor, &matrix) {
        return Err(Diagnostic::Invariant);
    }
    Ok(canonical)
}
impl Progress {
    fn complete(&self, d: &NativeMnaEvaluationDescriptorV1) -> bool {
        match (&self.gauge, &self.canonical, &self.rank) {
            (Some(g), Some(c), Some(r)) => {
                g.descriptor == *d
                    && matches!(g.outcome, NativeMnaVoltageGaugeOutcomeV1::Referenced { .. })
                    && actual_matrix(d, &c.matrix)
                    && r.matrix == c.matrix
                    && matches!(r.outcome, NativeCscRankOutcomeV1::Proven { .. })
            }
            _ => false,
        }
    }
    fn assemble(
        &mut self,
        acceptance: NativeMnaTransientAcceptanceReceiptV1,
        previous_lineage_id: Option<u64>,
        older_lineage_id: Option<u64>,
    ) -> Option<Receipt> {
        if !self.complete(&acceptance.nonlinear.final_eval_descriptor)
            || match acceptance.state.method {
                NativeMnaEvaluationMethodV1::Initial => {
                    previous_lineage_id.is_some() || older_lineage_id.is_some()
                }
                NativeMnaEvaluationMethodV1::BackwardEuler | NativeMnaEvaluationMethodV1::Event => {
                    previous_lineage_id.is_none() || older_lineage_id.is_some()
                }
                NativeMnaEvaluationMethodV1::Bdf2 => {
                    previous_lineage_id.is_none() || older_lineage_id.is_none()
                }
                _ => true,
            }
        {
            return None;
        }
        // The existing publication assembly runs before the true lineage
        // mutation. Nothing fallible follows this evidence move.
        Some(Receipt {
            acceptance,
            previous_lineage_id,
            older_lineage_id,
            gauge: self.gauge.take().expect("complete gauge"),
            canonical: self.canonical.take().expect("complete canonical"),
            rank: self.rank.take().expect("complete rank"),
        })
    }
}
#[allow(clippy::large_enum_variant)] // actual disjoint terminal results
enum TerminalResult {
    Empty,
    Diagnostic(Diagnostic),
    Physical(Result<NativeMnaPhysicalAuditReceiptV1, NativeMnaPhysicalAuditErrorV1>),
}
struct OpenGate {
    diagnostics: Progress,
    result: TerminalResult,
    failed_terminal: Option<NativeMnaNonlinearReceiptV1>,
    #[cfg(test)]
    lineages: [Option<u64>; 2],
}
impl OpenGate {
    fn new() -> Self {
        Self {
            diagnostics: Progress::default(),
            result: TerminalResult::Empty,
            failed_terminal: None,
            #[cfg(test)]
            lineages: [None; 2],
        }
    }
    // Each real numeric lower is a sequential scoped borrow; the rank
    // checker never sees a solver-normalized or reconstructed matrix.
    #[inline(never)]
    fn prove<D: DriveLane>(
        &mut self,
        job: &JobBudgetV1,
        view: NativeMnaEvaluationView<'_, '_, D>,
        receipt: &NativeMnaNonlinearReceiptV1,
        cancel: &AtomicBool,
    ) -> Result<(), Diagnostic> {
        {
            let canonical = prove_open_prefix(
                job,
                view,
                receipt,
                cancel,
                &mut self.diagnostics.gauge,
                &mut self.diagnostics.canonical,
            )?;
            let matrix = canonical.descriptor();
            #[cfg(test)]
            checkpoint(TestPoint::NativeMnaOpenBeforeRank { matrix });
            let rank = job
                .certify_native_csc_rank_v1(&canonical, cancel)
                .map_err(Diagnostic::Rank)?;
            let outcome = rank.outcome;
            self.diagnostics.rank = Some(rank);
            #[cfg(test)]
            checkpoint(TestPoint::NativeMnaOpenAfterRank { outcome });
            if rank.matrix != matrix {
                return Err(Diagnostic::Invariant);
            }
            match outcome {
                NativeCscRankOutcomeV1::Proven { .. } => {}
                NativeCscRankOutcomeV1::SingularWitness { .. } => {
                    return Err(Diagnostic::SingularWitness);
                }
                NativeCscRankOutcomeV1::Unproven { .. } => return Err(Diagnostic::Unproven),
            }
        }
        Ok(())
    }
    fn finish_failure(self, stop: ReadyStop<()>) -> Error {
        let diagnostics = self.diagnostics;
        let cause = match stop {
            ReadyStop::Lower(error) => Cause::Lower(error),
            ReadyStop::Eligibility((), completed) => {
                let cause = match self.result {
                    TerminalResult::Diagnostic(cause) => cause,
                    _ => Diagnostic::Invariant,
                };
                Cause::Diagnostic { completed, cause }
            }
        };
        Error { diagnostics, cause }
    }
}
impl<D: DriveLane> TerminalGate<D> for OpenGate {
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
        _nonzero: Self::Center,
        _policy: NativeMnaNonlinearPolicyV1,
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
            self.result = TerminalResult::Diagnostic(cause);
            return GateAction::Stop(());
        }
        #[cfg(test)]
        checkpoint(TestPoint::NativeMnaOpenBeforePhysical {
            descriptor: *view.descriptor_ref(),
        });
        let result = job.audit_mna_physical_view(view, cancel);
        let passed = result.is_ok();
        #[cfg(test)]
        checkpoint(TestPoint::NativeMnaOpenAfterPhysical {
            passed,
            owner_id: view.iterate().owner_id(),
        });
        self.result = TerminalResult::Physical(result);
        if passed {
            GateAction::Accept
        } else {
            self.failed_terminal = Some(*receipt);
            GateAction::Stop(())
        }
    }
    fn take_physical(&mut self) -> Option<NativeMnaPhysicalAuditReceiptV1> {
        if let TerminalResult::Physical(Ok(p)) =
            std::mem::replace(&mut self.result, TerminalResult::Empty)
        {
            Some(p)
        } else {
            None
        }
    }
    fn take_failure(&mut self) -> Option<NativeMnaPhysicalAuditErrorV1> {
        if matches!(&self.result, TerminalResult::Physical(Err(_)))
            && let TerminalResult::Physical(Err(e)) =
                std::mem::replace(&mut self.result, TerminalResult::Empty)
        {
            return Some(e);
        }
        None
    }
    fn failed_terminal(&self) -> Option<NativeMnaNonlinearReceiptV1> {
        self.failed_terminal
    }
}
type OpenAccepted<'j> = (NativeMnaAcceptedStateV1<'j>, Receipt);
impl JobBudgetV1 {
    #[allow(clippy::too_many_arguments)]
    pub fn accept_native_mna_open_initial_v1<'j>(
        &'j self,
        permit: &mut NativeMnaOpenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        initial_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> OpenResult<OpenAccepted<'j>> {
        self.accept_mna_open_state(
            permit,
            structure,
            guess,
            AcceptanceRequest::Initial { time: initial_time },
            gmres,
            policy,
            cancel,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub fn accept_native_mna_open_be_v1<'j>(
        &'j self,
        permit: &mut NativeMnaOpenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        previous: &NativeMnaAcceptedStateV1<'j>,
        target_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> OpenResult<OpenAccepted<'j>> {
        self.accept_mna_open_state(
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
    #[allow(clippy::too_many_arguments)]
    pub fn accept_native_mna_open_bdf2_v1<'j>(
        &'j self,
        permit: &mut NativeMnaOpenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        previous: &NativeMnaAcceptedStateV1<'j>,
        older: &NativeMnaAcceptedStateV1<'j>,
        target_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> OpenResult<OpenAccepted<'j>> {
        self.accept_mna_open_state(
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
    #[allow(clippy::too_many_arguments)]
    fn accept_mna_open_state<'j>(
        &'j self,
        permit: &mut NativeMnaOpenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        request: AcceptanceRequest<'_, 'j>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> OpenResult<OpenAccepted<'j>> {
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
            )?;
        // The entire actual gate is scoped to ready; it is not retained
        // beside the larger publication result. Only completed evidence moves.
        let (x, disposition, completed, mut diagnostics) = {
            let mut gate = OpenGate::new();
            match self.solve_acceptance_ready_gated(
                permit,
                structure,
                guess,
                &time,
                completed,
                UndrivenSeal,
                gmres,
                policy,
                cancel,
                &mut gate,
            ) {
                Ok((x, disposition, completed)) => (x, disposition, completed, gate.diagnostics),
                Err(stop) => return Err(gate.finish_failure(stop)),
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
            |acceptance, previous, older| diagnostics.assemble(acceptance, previous, older),
            |state, receipt| (state, receipt),
        )
        .map_err(|error| Error {
            diagnostics,
            cause: Cause::Lower(error),
        })
    }
}

// Dedicated metadata covers the actual extra gate and its disjoint phases;
// old transient permit, controller and receipt layouts remain unchanged.
const OUTER_DELTA: usize = size_of::<&mut NativeMnaOpenPermitV1>()
    + size_of::<&mut NativeMnaTransientPermitV1>()
    + size_of::<OpenAuthority>();
const GATE: usize =
    size_of::<OpenGate>() + size_of::<&mut OpenGate>() + size_of::<GateAction<()>>();
const TERMINAL_ARGS: usize = size_of::<&mut OpenGate>()
    + size_of::<&JobBudgetV1>()
    + size_of::<NativeMnaEvaluationView>()
    + size_of::<&NativeMnaNonlinearReceiptV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>()
    + size_of::<&AtomicBool>();
const TERMINAL_OUTER: usize = TRANSIENT_OUTER
    + TRANSIENT_VALIDATED
    + TRANSIENT_INITIAL_PARTS
    + NONLINEAR_COMMON
    + size_of::<NativeMnaNonlinearReceiptV1>()
    + GATE
    + TERMINAL_ARGS
    + OUTER_DELTA;
pub(super) const GAUGE_RESULT: usize = size_of::<
    Result<NativeMnaVoltageGaugeReceiptV1, NativeMnaVoltageGaugeErrorV1>,
>() + size_of::<NativeMnaVoltageGaugeOutcomeV1>()
    + size_of::<&NativeMnaEvaluationDescriptorV1>();
pub(super) const CSC_LOCAL: usize = size_of::<CscShapeV1>()
    + size_of::<u64>()
    + size_of::<u128>()
    + size_of::<&mut u128>()
    + size_of::<&NativeMnaEvaluationDescriptorV1>();
pub(super) const CSC_RETURN: usize = size_of::<Result<CanonicalCscViewV1, CscErrorV1>>()
    + size_of::<NativeCscDescriptorV1>()
    + size_of::<NativeMnaOpenCanonicalReceiptV1>();
const RANK_LOCAL: usize = size_of::<CanonicalCscViewV1>()
    + size_of::<&CanonicalCscViewV1>()
    + size_of::<NativeCscDescriptorV1>()
    + size_of::<u128>();
const RANK_RETURN: usize = size_of::<Result<NativeCscRankReceiptV1, NativeCscRankErrorV1>>()
    + size_of::<NativeCscRankOutcomeV1>();
pub(super) const PHY_RETURN: usize = size_of::<
    Result<NativeMnaPhysicalAuditReceiptV1, NativeMnaPhysicalAuditErrorV1>,
>() + size_of::<bool>();
pub(super) const STOP_RETURN: usize =
    max_role(size_of::<ControllerStop<()>>(), size_of::<ReadyStop<()>>());
const OPEN_ENVELOPE: usize = max_role(size_of::<Receipt>(), size_of::<Option<Receipt>>());
const OPEN_PUBLISH: usize = size_of::<PinnedF64V1>()
    + size_of::<NativeMnaAcceptedStateDescriptorV1>()
    + size_of::<NativeMnaInitialAcceptanceDispositionV1>()
    + size_of::<[u64; 2]>()
    + max_role(
        TRANSIENT_METER + TRANSIENT_PUBLISH_MODE_CHECK,
        TRANSIENT_BIND + size_of::<WorkPrepayReceiptV1>() + OPEN_ENVELOPE,
    );
const OPEN_RETURN: usize = size_of::<NativeMnaAcceptedStateV1>()
    + OPEN_ENVELOPE
    + size_of::<NativeMnaAcceptedStateDescriptorV1>()
    + size_of::<NativeMnaInitialAcceptanceDispositionV1>()
    + size_of::<WorkPrepayReceiptV1>();
pub const NATIVE_MNA_OPEN_METADATA_ROLES_V1: [usize; 13] = [
    NATIVE_MNA_TRANSIENT_METADATA_ROLES_V1[0] + OUTER_DELTA,
    NATIVE_MNA_TRANSIENT_METADATA_ROLES_V1[1] + OUTER_DELTA + GATE,
    NATIVE_MNA_TRANSIENT_METADATA_ROLES_V1[2] + OUTER_DELTA + GATE,
    TERMINAL_OUTER
        + max_role(
            max_roles(NATIVE_MNA_VOLTAGE_GAUGE_METADATA_ROLES_V1),
            GAUGE_RESULT,
        ),
    TERMINAL_OUTER + CSC_LOCAL + max_role(CSC_VALIDATION_METADATA_BYTES_V1, CSC_RETURN),
    TERMINAL_OUTER
        + RANK_LOCAL
        + max_role(max_roles(NATIVE_CSC_RANK_METADATA_ROLES_V1), RANK_RETURN),
    TERMINAL_OUTER + max_role(max_roles(NATIVE_MNA_PHYSICAL_METADATA_ROLES_V1), PHY_RETURN),
    TERMINAL_OUTER + max_role(STOP_RETURN, size_of::<Diagnostic>() + size_of::<Error>()),
    NATIVE_MNA_TRANSIENT_METADATA_ROLES_V1[4] + OUTER_DELTA + GATE,
    NATIVE_MNA_TRANSIENT_METADATA_ROLES_V1[5] + OUTER_DELTA + GATE + size_of::<Error>(),
    TRANSIENT_OUTER
        + TRANSIENT_VALIDATED
        + OUTER_DELTA
        + size_of::<Progress>()
        + size_of::<&mut Progress>()
        + OPEN_PUBLISH,
    TRANSIENT_OUTER
        + TRANSIENT_VALIDATED
        + OUTER_DELTA
        + size_of::<Progress>()
        + max_role(
            OPEN_RETURN,
            size_of::<Error>()
                + size_of::<PinnedF64V1>()
                + size_of::<ContextInner>()
                + NORMAL_PIN_CLEANUP,
        ),
    size_of::<ResourceContextV1>()
        + size_of::<NativeMnaOpenPermitV1>()
        + size_of::<ResourceContextQuoteV1>(),
];
pub const NATIVE_MNA_OPEN_METADATA_SHELL_BYTES_V1: u64 = {
    let max = max_role(
        NATIVE_MNA_TRANSIENT_METADATA_SHELL_BYTES_V1 as usize,
        max_role(
            SHELL_BYTES as usize,
            max_roles(NATIVE_MNA_OPEN_METADATA_ROLES_V1),
        ),
    );
    assert!(max as u128 <= u64::MAX as u128);
    max as u64
};

// The explicit driven-open authority retains one genuine existing driven
// permit. Neither its mutable transient nor PWL authority is exposed.
pub struct NativeMnaDrivenOpenPermitV1 {
    driven: NativeMnaDrivenPermitV1,
}
impl std::fmt::Debug for NativeMnaDrivenOpenPermitV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaDrivenOpenPermitV1")
            .finish_non_exhaustive()
    }
}
const _: () = {
    assert!(size_of::<NativeMnaDrivenOpenPermitV1>() == size_of::<NativeMnaDrivenPermitV1>());
    assert!(
        std::mem::align_of::<NativeMnaDrivenOpenPermitV1>()
            == std::mem::align_of::<NativeMnaDrivenPermitV1>()
    );
};
pub fn quote_native_mna_driven_open_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_DRIVEN_OPEN_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_driven_open_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaDrivenOpenPermitV1), E> {
    let context = create_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVEN_OPEN_METADATA_SHELL_BYTES_V1,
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
    Ok((context, NativeMnaDrivenOpenPermitV1 { driven }))
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaDrivenOpenAcceptanceReceiptV1 {
    pub acceptance: NativeMnaDrivenAcceptanceReceiptV1,
    pub previous_lineage_id: Option<u64>,
    pub older_lineage_id: Option<u64>,
    pub gauge: NativeMnaVoltageGaugeReceiptV1,
    pub canonical: NativeMnaOpenCanonicalReceiptV1,
    pub rank: NativeCscRankReceiptV1,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)] // real inline lower or diagnostic refusal, no heap
pub enum NativeMnaDrivenOpenAcceptanceCauseV1 {
    Lower(NativeMnaDrivenAcceptanceErrorV1),
    Diagnostic {
        completed: NativeMnaInitialAcceptanceCompletedV1,
        sample: NativeMnaDrivePwlReceiptV1,
        cause: NativeMnaOpenDiagnosticCauseV1,
    },
}
#[derive(Debug, PartialEq)]
pub struct NativeMnaDrivenOpenAcceptanceErrorV1 {
    pub diagnostics: NativeMnaOpenDiagnosticProgressV1,
    pub cause: NativeMnaDrivenOpenAcceptanceCauseV1,
}
/// Same-time Event evidence. The nested actual open acceptance contains the
/// authenticated right program and actual right sample once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaDrivenOpenEventAcceptanceReceiptV1 {
    pub previous_program: NativeMnaDriveProgramDescriptorV1,
    pub acceptance: NativeMnaDrivenOpenAcceptanceReceiptV1,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)] // actual disjoint inline Event refusal
pub enum NativeMnaDrivenOpenEventAcceptanceCauseV1 {
    Lower(NativeMnaDrivenEventAcceptanceErrorV1),
    Diagnostic {
        completed: NativeMnaInitialAcceptanceCompletedV1,
        sample: NativeMnaDrivePwlReceiptV1,
        cause: NativeMnaOpenDiagnosticCauseV1,
    },
}
#[derive(Debug, PartialEq)]
pub struct NativeMnaDrivenOpenEventAcceptanceErrorV1 {
    pub diagnostics: NativeMnaOpenDiagnosticProgressV1,
    pub cause: NativeMnaDrivenOpenEventAcceptanceCauseV1,
}
use NativeMnaDrivenOpenEventAcceptanceCauseV1 as DrivenOpenEventCause;
use NativeMnaDrivenOpenEventAcceptanceErrorV1 as DrivenOpenEventError;
use NativeMnaDrivenOpenEventAcceptanceReceiptV1 as DrivenOpenEventReceipt;
impl From<NativeMnaDrivenEventAcceptanceErrorV1> for DrivenOpenEventError {
    fn from(error: NativeMnaDrivenEventAcceptanceErrorV1) -> Self {
        Self {
            diagnostics: Progress::default(),
            cause: DrivenOpenEventCause::Lower(error),
        }
    }
}
impl From<NativeMnaDrivenOpenAcceptanceErrorV1> for DrivenOpenEventError {
    fn from(error: NativeMnaDrivenOpenAcceptanceErrorV1) -> Self {
        let cause = match error.cause {
            NativeMnaDrivenOpenAcceptanceCauseV1::Lower(error) => {
                DrivenOpenEventCause::Lower(NativeMnaDrivenEventAcceptanceErrorV1::Lower { error })
            }
            NativeMnaDrivenOpenAcceptanceCauseV1::Diagnostic {
                completed,
                sample,
                cause,
            } => DrivenOpenEventCause::Diagnostic {
                completed,
                sample,
                cause,
            },
        };
        Self {
            diagnostics: error.diagnostics,
            cause,
        }
    }
}
use NativeMnaDrivenOpenAcceptanceCauseV1 as DrivenOpenCause;
use NativeMnaDrivenOpenAcceptanceErrorV1 as DrivenOpenError;
use NativeMnaDrivenOpenAcceptanceReceiptV1 as DrivenOpenReceipt;
type DrivenOpenAccepted<'j> = (NativeMnaDrivenAcceptedStateV1<'j>, DrivenOpenReceipt);
type DrivenOpenResult<T> = Result<T, DrivenOpenError>;
impl From<NativeMnaDrivenAcceptanceErrorV1> for DrivenOpenError {
    fn from(error: NativeMnaDrivenAcceptanceErrorV1) -> Self {
        Self {
            diagnostics: Progress::default(),
            cause: DrivenOpenCause::Lower(error),
        }
    }
}
impl DrivenAcceptanceEnvelope<OpenGate> for DrivenOpenReceipt {
    fn assembler<'a>(
        gate: &'a mut OpenGate,
        program: &'a NativeMnaDriveProgramDescriptorV1,
        sample: &'a NativeMnaDrivePwlReceiptV1,
    ) -> impl FnOnce(NativeMnaTransientAcceptanceReceiptV1, Option<u64>, Option<u64>) -> Option<Self> + 'a
    where
        OpenGate: 'a,
        Self: 'a,
    {
        let diagnostics = &mut gate.diagnostics;
        driven_assembler_capture::<_, 3>(
            move |acceptance: NativeMnaTransientAcceptanceReceiptV1,
                  previous: Option<u64>,
                  older: Option<u64>| {
                let (sample_program, target) = match sample {
                    NativeMnaDrivePwlReceiptV1::Exact(r) => {
                        (&r.descriptor.program, r.descriptor.target_time_bits)
                    }
                    NativeMnaDrivePwlReceiptV1::Interpolated(r) => {
                        (&r.descriptor.program, r.descriptor.target_time_bits)
                    }
                };
                // Check only the actual compact published identities, never
                // rebuild or sample again. The shared controller already compared
                // the real converged DrivenSeal to the original sample.
                if sample_program != program
                    || target != acceptance.state.time_bits
                    || program.source != acceptance.state.source
                    || program.structure_owner_ids != acceptance.state.structure_owner_ids
                    || program.branch_kind_owner_id != acceptance.state.branch_kind_owner_id
                    || acceptance.state.predecessor_lineage_id != previous
                {
                    return None;
                }
                // The existing direct proof assembly validates the actual final
                // descriptor and lineage form before taking any proof receipt.
                let Receipt {
                    acceptance,
                    previous_lineage_id,
                    older_lineage_id,
                    gauge,
                    canonical,
                    rank,
                } = diagnostics.assemble(acceptance, previous, older)?;
                Some(Self {
                    acceptance: NativeMnaDrivenAcceptanceReceiptV1 {
                        acceptance,
                        program: *program,
                        sample: *sample,
                    },
                    previous_lineage_id,
                    older_lineage_id,
                    gauge,
                    canonical,
                    rank,
                })
            },
        )
    }
}
impl OpenGate {
    fn finish_driven_failure(self, stop: DrivenStop<()>) -> DrivenOpenError {
        let diagnostics = self.diagnostics;
        let cause = match stop {
            DrivenStop::Lower(error) => DrivenOpenCause::Lower(error),
            DrivenStop::Eligibility((), completed, sample) => {
                let cause = match self.result {
                    TerminalResult::Diagnostic(cause) => cause,
                    _ => Diagnostic::Invariant,
                };
                DrivenOpenCause::Diagnostic {
                    completed,
                    sample,
                    cause,
                }
            }
        };
        DrivenOpenError { diagnostics, cause }
    }
}
impl JobBudgetV1 {
    #[allow(clippy::too_many_arguments)]
    pub fn accept_native_mna_driven_open_initial_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenOpenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        initial_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> DrivenOpenResult<DrivenOpenAccepted<'j>> {
        self.accept_driven_open_initial_inner(
            &mut permit.driven,
            structure,
            guess,
            program,
            initial_time,
            gmres,
            policy,
            cancel,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn accept_driven_open_initial_inner<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        initial_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> DrivenOpenResult<DrivenOpenAccepted<'j>> {
        let (time, completed) = self.bind_driven_initial(
            permit,
            structure,
            guess,
            program,
            initial_time,
            OpenAuthority,
            cancel,
        )?;
        self.finish_driven_open(
            permit, structure, guess, program, time, completed, gmres, policy, cancel,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub fn accept_native_mna_driven_open_be_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenOpenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        target_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> DrivenOpenResult<DrivenOpenAccepted<'j>> {
        self.accept_driven_open_be_inner(
            &mut permit.driven,
            structure,
            guess,
            program,
            previous,
            target_time,
            gmres,
            policy,
            cancel,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn accept_driven_open_be_inner<'j>(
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
    ) -> DrivenOpenResult<DrivenOpenAccepted<'j>> {
        let (time, completed) = self.bind_driven_be(
            permit,
            structure,
            guess,
            program,
            previous,
            target_time,
            OpenAuthority,
            cancel,
        )?;
        self.finish_driven_open(
            permit, structure, guess, program, time, completed, gmres, policy, cancel,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub fn accept_native_mna_driven_open_bdf2_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenOpenPermitV1,
        structure: &NativeMnaStructureV1<'j>,
        guess: &PinnedF64V1<'j>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        previous: &NativeMnaDrivenAcceptedStateV1<'j>,
        older: &NativeMnaDrivenAcceptedStateV1<'j>,
        target_time: f64,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> DrivenOpenResult<DrivenOpenAccepted<'j>> {
        self.accept_driven_open_bdf2_inner(
            &mut permit.driven,
            structure,
            guess,
            program,
            previous,
            older,
            target_time,
            gmres,
            policy,
            cancel,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn accept_driven_open_bdf2_inner<'j>(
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
    ) -> DrivenOpenResult<DrivenOpenAccepted<'j>> {
        let (time, completed) = self.bind_driven_bdf2(
            permit,
            structure,
            guess,
            program,
            previous,
            older,
            target_time,
            OpenAuthority,
            cancel,
        )?;
        self.finish_driven_open(
            permit, structure, guess, program, time, completed, gmres, policy, cancel,
        )
    }
    /// Explicit same-time right-program change using genuine C/L continuity
    /// and the same terminal original-CSC proof as other driven-open methods.
    /// Neither topology changes nor reset/impulse semantics are implied.
    #[allow(clippy::too_many_arguments)]
    pub fn accept_native_mna_driven_open_event_v1<'j>(
        &'j self,
        permit: &mut NativeMnaDrivenOpenPermitV1,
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
            NativeMnaDrivenOpenEventAcceptanceReceiptV1,
        ),
        NativeMnaDrivenOpenEventAcceptanceErrorV1,
    > {
        self.accept_driven_open_event_inner(
            &mut permit.driven,
            structure,
            guess,
            old_program,
            right_program,
            previous,
            gmres,
            policy,
            cancel,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn accept_driven_open_event_inner<'j>(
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
    ) -> Result<
        (
            NativeMnaDrivenAcceptedStateV1<'j>,
            NativeMnaDrivenOpenEventAcceptanceReceiptV1,
        ),
        NativeMnaDrivenOpenEventAcceptanceErrorV1,
    > {
        let (time, completed) = self.bind_driven_event(
            permit,
            structure,
            guess,
            old_program,
            right_program,
            previous,
            OpenAuthority,
            cancel,
            |_, _| Ok(()),
        )?;
        let (state, acceptance) = self.finish_driven_open(
            permit,
            structure,
            guess,
            right_program,
            time,
            completed,
            gmres,
            policy,
            cancel,
        )?;
        // The authentic immutable left descriptor is copied only after the
        // lower transaction succeeded. No fallible step follows publication.
        Ok((
            state,
            DrivenOpenEventReceipt {
                previous_program: old_program.descriptor(),
                acceptance,
            },
        ))
    }
    #[allow(clippy::too_many_arguments)]
    fn finish_driven_open<'j>(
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
    ) -> DrivenOpenResult<DrivenOpenAccepted<'j>> {
        let mut gate = OpenGate::new();
        match self.finish_driven_acceptance_gated::<DrivenOpenReceipt, _, _>(
            permit, structure, guess, program, time, completed, gmres, policy, cancel, &mut gate,
        ) {
            Ok(result) => Ok(result),
            Err(stop) => Err(gate.finish_driven_failure(stop)),
        }
    }
}
// Actual additional open-driven roles; old ordinary/refined and direct
// open role arrays retain their previous fixed shape and values.
const OPEN_DRIVEN_OUTER_DELTA: usize = size_of::<&mut NativeMnaDrivenOpenPermitV1>()
    + size_of::<&mut NativeMnaDrivenPermitV1>()
    + size_of::<OpenAuthority>();
const OPEN_DRIVEN_GATE: usize = GATE;
const OPEN_DRIVEN_TERMINAL_ARGS: usize = size_of::<&mut OpenGate>()
    + size_of::<&JobBudgetV1>()
    + size_of::<NativeMnaEvaluationView<SizedDrivenSeal>>()
    + size_of::<&NativeMnaNonlinearReceiptV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>()
    + size_of::<&AtomicBool>();
const OPEN_DRIVEN_TERMINAL_OUTER: usize = DRIVEN_OUTER
    + TRANSIENT_VALIDATED
    + DRIVEN_RETAINED_SAMPLE
    + TRANSIENT_INITIAL_PARTS
    + DRIVEN_PARTS_DELTA
    + DRIVEN_VIEW_DELTA
    + NONLINEAR_COMMON
    + DRIVEN_CURRENT_DELTA
    + size_of::<NativeMnaNonlinearReceiptV1>()
    + OPEN_DRIVEN_GATE
    + OPEN_DRIVEN_TERMINAL_ARGS
    + OPEN_DRIVEN_OUTER_DELTA;
const OPEN_DRIVEN_READY_RETURN: usize = size_of::<
    Result<
        (
            PinnedF64V1,
            NativeMnaInitialAcceptanceDispositionV1,
            NativeMnaInitialAcceptanceCompletedV1,
        ),
        ReadyStop<()>,
    >,
>();
const OPEN_DRIVEN_DROP_SAMPLE: usize = DRIVEN_OUTER
    + TRANSIENT_VALIDATED
    + OPEN_DRIVEN_OUTER_DELTA
    + OPEN_DRIVEN_GATE
    + size_of::<NativeMnaDrivePwlSampleV1>()
    + size_of::<NativeMnaDrivePwlReceiptV1>()
    + OPEN_DRIVEN_READY_RETURN
    + size_of::<ContextInner>()
    + NORMAL_PIN_CLEANUP;
const OPEN_DRIVEN_ASSEMBLER: usize = size_of::<&mut Progress>()
    + size_of::<&NativeMnaDriveProgramDescriptorV1>()
    + size_of::<&NativeMnaDrivePwlReceiptV1>();
const OPEN_DRIVEN_ENVELOPE: usize = max_role(
    size_of::<Option<DrivenOpenReceipt>>(),
    size_of::<NativeMnaDrivenAcceptedStateV1>() + size_of::<DrivenOpenReceipt>(),
);
const OPEN_DRIVEN_ASSEMBLY: usize = OPEN_DRIVEN_ASSEMBLER
    +size_of::<&NativeMnaDriveProgramDescriptorV1>()+size_of::<u64>()
    // The direct proof envelope is consumed before the final driven result;
    // price both genuinely live phases, not two simultaneous results.
    +max_role(size_of::<NativeMnaTransientAcceptanceReceiptV1>()+size_of::<Option<Receipt>>(),OPEN_DRIVEN_ENVELOPE);
const OPEN_DRIVEN_PUBLISH: usize = DRIVEN_OUTER
    + TRANSIENT_VALIDATED
    + OPEN_DRIVEN_OUTER_DELTA
    + OPEN_DRIVEN_GATE
    + size_of::<NativeMnaDriveProgramDescriptorV1>()
    + size_of::<NativeMnaDrivePwlReceiptV1>()
    + size_of::<PinnedF64V1>()
    + size_of::<NativeMnaAcceptedStateDescriptorV1>()
    + size_of::<NativeMnaInitialAcceptanceDispositionV1>()
    + size_of::<[u64; 2]>()
    + max_role(
        TRANSIENT_METER + TRANSIENT_PUBLISH_MODE_CHECK + OPEN_DRIVEN_ASSEMBLER,
        TRANSIENT_BIND + size_of::<WorkPrepayReceiptV1>() + OPEN_DRIVEN_ASSEMBLY,
    );
pub const NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1: [usize; 15] = [
    max_role(
        NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[0],
        max_role(
            NATIVE_MNA_DRIVEN_BE_METADATA_ROLES_V1[0],
            NATIVE_MNA_DRIVEN_BDF2_METADATA_ROLES_V1[0],
        ),
    ) + OPEN_DRIVEN_OUTER_DELTA,
    NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[1] + OPEN_DRIVEN_OUTER_DELTA + OPEN_DRIVEN_GATE,
    NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[2] + OPEN_DRIVEN_OUTER_DELTA + OPEN_DRIVEN_GATE,
    NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[3] + OPEN_DRIVEN_OUTER_DELTA + OPEN_DRIVEN_GATE,
    OPEN_DRIVEN_TERMINAL_OUTER
        + max_role(
            NATIVE_MNA_VOLTAGE_GAUGE_METADATA_ROLES_V1[0] + DRIVEN_AUTH,
            max_role(
                max_roles(NATIVE_MNA_VOLTAGE_GAUGE_METADATA_ROLES_V1),
                GAUGE_RESULT,
            ),
        ),
    OPEN_DRIVEN_TERMINAL_OUTER + CSC_LOCAL + max_role(CSC_VALIDATION_METADATA_BYTES_V1, CSC_RETURN),
    OPEN_DRIVEN_TERMINAL_OUTER
        + RANK_LOCAL
        + max_role(max_roles(NATIVE_CSC_RANK_METADATA_ROLES_V1), RANK_RETURN),
    OPEN_DRIVEN_TERMINAL_OUTER + max_role(DRIVEN_PHYSICAL, PHY_RETURN),
    OPEN_DRIVEN_TERMINAL_OUTER
        + max_role(
            STOP_RETURN,
            size_of::<Diagnostic>() + size_of::<DrivenOpenError>(),
        ),
    NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[5] + OPEN_DRIVEN_OUTER_DELTA + OPEN_DRIVEN_GATE,
    NATIVE_MNA_DRIVEN_METADATA_ROLES_V1[7]
        + OPEN_DRIVEN_OUTER_DELTA
        + OPEN_DRIVEN_GATE
        + max_role(size_of::<DrivenStop<()>>(), size_of::<DrivenOpenError>()),
    OPEN_DRIVEN_DROP_SAMPLE,
    OPEN_DRIVEN_PUBLISH,
    DRIVEN_OUTER
        + TRANSIENT_VALIDATED
        + OPEN_DRIVEN_OUTER_DELTA
        + OPEN_DRIVEN_GATE
        + max_role(
            OPEN_DRIVEN_ENVELOPE,
            size_of::<DrivenOpenError>()
                + size_of::<PinnedF64V1>()
                + size_of::<ContextInner>()
                + NORMAL_PIN_CLEANUP,
        ),
    size_of::<ResourceContextV1>()
        + size_of::<NativeMnaDrivenOpenPermitV1>()
        + size_of::<ResourceContextQuoteV1>(),
];
// The old left program is authenticated before the right program and never
// sampled. Its descriptor is not copied until the lower transaction returns.
const OPEN_EVENT_LEFT: usize = size_of::<&NativeMnaDriveProgramV1>();
const OPEN_EVENT_BIND: usize = 2 * size_of::<&NativeMnaDriveProgramDescriptorV1>();
// Bind failure brings the actual old Event error into the new progress
// envelope; finish failure moves an existing open cause to the new Event
// cause. The full old and new errors do not remain jointly live.
const OPEN_EVENT_FAILURE_RETURN: usize = max_role(
    size_of::<Progress>()
        + max_role(
            size_of::<NativeMnaDrivenEventAcceptanceErrorV1>(),
            max_role(
                size_of::<DrivenOpenCause>(),
                size_of::<DrivenOpenEventCause>(),
            ),
        ),
    size_of::<DrivenOpenEventError>(),
);
const OPEN_EVENT_WRAP: usize = max_role(
    size_of::<NativeMnaDrivenAcceptedStateV1>()
        + size_of::<DrivenOpenReceipt>()
        + size_of::<NativeMnaDriveProgramDescriptorV1>(),
    size_of::<NativeMnaDrivenAcceptedStateV1>() + size_of::<DrivenOpenEventReceipt>(),
);
pub const NATIVE_MNA_DRIVEN_OPEN_EVENT_METADATA_ROLES_V1: [usize; 15] = [
    max_role(
        max_role(
            NATIVE_MNA_DRIVEN_EVENT_METADATA_ROLES_V1[0]
                - size_of::<&mut NativeMnaDrivenEventPermitV1>()
                + OPEN_DRIVEN_OUTER_DELTA,
            NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1[0] + OPEN_EVENT_BIND + OPEN_EVENT_LEFT,
        ),
        DRIVEN_OUTER + OPEN_DRIVEN_OUTER_DELTA + OPEN_EVENT_LEFT + OPEN_EVENT_FAILURE_RETURN,
    ),
    NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1[1] + OPEN_EVENT_LEFT,
    NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1[2] + OPEN_EVENT_LEFT,
    NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1[3] + OPEN_EVENT_LEFT,
    NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1[4] + OPEN_EVENT_LEFT,
    NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1[5] + OPEN_EVENT_LEFT,
    NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1[6] + OPEN_EVENT_LEFT,
    NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1[7] + OPEN_EVENT_LEFT,
    NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1[8] + OPEN_EVENT_LEFT,
    NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1[9] + OPEN_EVENT_LEFT,
    NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1[10] + OPEN_EVENT_LEFT,
    NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1[11] + OPEN_EVENT_LEFT,
    NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1[12] + OPEN_EVENT_LEFT,
    max_role(
        NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1[13] + OPEN_EVENT_LEFT,
        DRIVEN_OUTER
            + OPEN_DRIVEN_OUTER_DELTA
            + OPEN_EVENT_LEFT
            + max_role(OPEN_EVENT_WRAP, OPEN_EVENT_FAILURE_RETURN),
    ),
    NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1[14],
];
pub const NATIVE_MNA_DRIVEN_OPEN_METADATA_SHELL_BYTES_V1: u64 = {
    let max = max_role(
        NATIVE_MNA_DRIVEN_METADATA_SHELL_BYTES_V1 as usize,
        max_role(
            SHELL_BYTES as usize,
            max_role(
                max_roles(NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1),
                max_roles(NATIVE_MNA_DRIVEN_OPEN_EVENT_METADATA_ROLES_V1),
            ),
        ),
    );
    assert!(max as u128 <= u64::MAX as u128);
    max as u64
};
