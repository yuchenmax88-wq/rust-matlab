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
struct OpenAuthority;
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
fn actual_matrix(d: &NativeMnaEvaluationDescriptorV1, m: &NativeCscDescriptorV1) -> bool {
    m.shape.rows == d.source.unknowns
        && m.shape.cols == d.source.unknowns
        && m.nnz == d.numeric_nnz
        && [m.ptr_owner, m.row_owner] == d.numeric_coordinate_owner_ids
        && m.value_owner == d.output_owner_ids[2]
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
                NativeMnaEvaluationMethodV1::BackwardEuler => {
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
    fn prove(
        &mut self,
        job: &JobBudgetV1,
        view: NativeMnaEvaluationView<'_, '_>,
        receipt: &NativeMnaNonlinearReceiptV1,
        cancel: &AtomicBool,
    ) -> Result<(), Diagnostic> {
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
        self.diagnostics.gauge = Some(gauge);
        #[cfg(test)]
        checkpoint(TestPoint::NativeMnaOpenAfterGauge { outcome });
        if !matches!(outcome, NativeMnaVoltageGaugeOutcomeV1::Referenced { .. }) {
            return Err(Diagnostic::Floating);
        }
        if gauge.descriptor != *descriptor {
            return Err(Diagnostic::Invariant);
        }
        {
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
            self.diagnostics.canonical = Some(Canonical { matrix, prepaid });
            #[cfg(test)]
            checkpoint(TestPoint::NativeMnaOpenAfterCanonical { matrix, prepaid });
            if !actual_matrix(descriptor, &matrix) {
                return Err(Diagnostic::Invariant);
            }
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
impl TerminalGate<UndrivenSeal> for OpenGate {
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
        view: NativeMnaEvaluationView<'_, '_>,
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
const GAUGE_RESULT: usize = size_of::<
    Result<NativeMnaVoltageGaugeReceiptV1, NativeMnaVoltageGaugeErrorV1>,
>() + size_of::<NativeMnaVoltageGaugeOutcomeV1>()
    + size_of::<&NativeMnaEvaluationDescriptorV1>();
const CSC_LOCAL: usize = size_of::<CscShapeV1>()
    + size_of::<u64>()
    + size_of::<u128>()
    + size_of::<&mut u128>()
    + size_of::<&NativeMnaEvaluationDescriptorV1>();
const CSC_RETURN: usize = size_of::<Result<CanonicalCscViewV1, CscErrorV1>>()
    + size_of::<NativeCscDescriptorV1>()
    + size_of::<NativeMnaOpenCanonicalReceiptV1>();
const RANK_LOCAL: usize = size_of::<CanonicalCscViewV1>()
    + size_of::<&CanonicalCscViewV1>()
    + size_of::<NativeCscDescriptorV1>()
    + size_of::<u128>();
const RANK_RETURN: usize = size_of::<Result<NativeCscRankReceiptV1, NativeCscRankErrorV1>>()
    + size_of::<NativeCscRankOutcomeV1>();
const PHY_RETURN: usize = size_of::<
    Result<NativeMnaPhysicalAuditReceiptV1, NativeMnaPhysicalAuditErrorV1>,
>() + size_of::<bool>();
const STOP_RETURN: usize = max_role(size_of::<ControllerStop<()>>(), size_of::<ReadyStop<()>>());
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
