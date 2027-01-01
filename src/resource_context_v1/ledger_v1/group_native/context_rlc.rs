//! Passive fixed-h native transient. All numeric owners use the shared ledger.
#![allow(clippy::result_large_err)]
#![allow(clippy::large_enum_variant)]
#![allow(clippy::needless_range_loop)]
use super::super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use super::context_mna_drive::{DriveCursorLane, DriveLane};
use super::*;

macro_rules! enumeration {
    ($n:ident { $($v:ident),* $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $n { $($v),* }
    };
}
enumeration!(NativeRlcPhaseV1 {
    Source,
    Initial,
    BePlan,
    BeStep,
    Bdf2Plan,
    Bdf2Step
});
enumeration!(NativeRlcStageV1 {
    Entry,
    Bind,
    Validate,
    StepSize,
    Count,
    Emit,
    Sort,
    Fold,
    Rank,
    Normalize,
    Rhs,
    EquationProbeCurrent,
    EquationProbeProposed,
    EquationProbeRetained,
    EquationRowProposal,
    EquationProbeRowProposal,
    Audit,
    TrialCheck,
    Publish
});
enumeration!(NativeRlcOperandV1 {
    Nodes,
    Topology,
    Parameters,
    Initials,
    Record,
    Workspace,
    Source,
    InitialState,
    Plan,
    PreviousState,
    OlderState,
    Pointer,
    Rows,
    Values,
    RowScale,
    NormalizedValues,
    OriginalRhs,
    NormalizedRhs,
    StepSize,
    StepIndex
});
enumeration!(NativeRlcInputCodeV1 {
    ForeignContext,
    WrongJob,
    Shape,
    Representation,
    Kind,
    Port,
    Sense,
    NonPositiveParameter,
    NonCanonicalInitial,
    WrongSource,
    WrongPlan,
    WrongHistory,
    StepOverflow,
    InvalidStepSize,
    Reciprocal,
    MissingHistory,
    UnexpectedHistory,
    IntervalMismatch,
    StepRatioOutOfRange,
    CoefficientOverflow,
    CoefficientErasure
});
enumeration!(NativeRlcRankCodeV1 {
    ConstraintLoop,
    NodalDominance,
    Unanchored,
    CompanionStructure,
    NonPositiveCoefficient
});
enumeration!(NativeRlcPhysicsCodeV1 {
    CoefficientOverflow,
    CoefficientErasure,
    Stamp,
    AssemblyUncertainty,
    Invariant,
    RhsDerivative,
    NormalizeOverflow,
    NormalizeErasure,
    OriginalResidual,
    StorageLaw,
    Kcl,
    Power,
    EnergyOverflow,
    EnergyErasure,
    EnergyIdentity,
    EnergyBalance
});
enumeration!(NativeRlcStatePhaseV1 {
    Initial,
    BackwardEuler,
    Bdf2
});
enumeration!(NativeRlcRoleV1 {
    CompileResidual,
    CompileZero,
    CompileTerms,
    Pointer,
    Rows,
    Values,
    CompileRhs,
    Parent,
    UnionRank,
    RowScale,
    Anchor,
    NormalizedValues,
    NormalizedRhs,
    RhsResidual,
    RhsZero,
    OriginalRhs,
    ProbeResidual,
    ProbeRowScale,
    ProbeKcl,
    ProbeKclScale,
    RowProposalWinner,
    RowProposalMerge,
    AuditResidual,
    AuditRowScale,
    AuditKcl,
    AuditKclScale
});
enumeration!(NativeRlcCommitGroupV1 {
    Compile,
    Normalize,
    Rhs
});

use NativeRlcErrorV1 as ErrV;
use NativeRlcInputCodeV1 as I;
use NativeRlcOperandV1 as O;
use NativeRlcPhaseV1 as P;
use NativeRlcPhysicsCodeV1 as F;
use NativeRlcStageV1 as S;
type A<T> = Result<T, ErrV>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRlcRoleCapsV1 {
    Compile {
        requested_bytes: [u128; 7],
        actual_capacity_bytes: [Option<u64>; 7],
    },
    RankNormalize {
        requested_bytes: [u128; 6],
        actual_capacity_bytes: [Option<u64>; 6],
    },
    Rhs {
        requested_bytes: [u128; 4],
        actual_capacity_bytes: [Option<u64>; 4],
    },
    Audit {
        requested_bytes: [u128; 4],
        actual_capacity_bytes: [Option<u64>; 4],
    },
    EquationProbe {
        requested_bytes: [u128; 4],
        actual_capacity_bytes: [Option<u64>; 4],
    },
    RowProposal {
        requested_bytes: [u128; 2],
        actual_capacity_bytes: [Option<u64>; 2],
    },
}
#[derive(Debug, PartialEq)]
pub enum NativeRlcErrorV1 {
    Input {
        phase: P,
        stage: S,
        operand: O,
        code: I,
        index: Option<u64>,
        field: Option<u8>,
        raw_word: Option<u64>,
        need: Option<u128>,
        cap: Option<u128>,
        work: WorkPrepayReceiptV1,
    },
    Ledger {
        phase: P,
        stage: S,
        index: Option<u64>,
        error: E,
        work: WorkPrepayReceiptV1,
    },
    Native {
        phase: P,
        stage: S,
        role: Option<NativeRlcRoleV1>,
        native_phase: GroupPhaseV1,
        error: E,
        caps: NativeRlcRoleCapsV1,
        work: WorkPrepayReceiptV1,
    },
    Rank {
        phase: P,
        code: NativeRlcRankCodeV1,
        index: Option<u64>,
        work: WorkPrepayReceiptV1,
    },
    Physics {
        phase: P,
        stage: S,
        code: F,
        index: Option<u64>,
        message: String,
        work: WorkPrepayReceiptV1,
    },
    Csc {
        phase: P,
        normalized: bool,
        error: CscErrorV1,
    },
    Gmres {
        phase: P,
        error: GmresErrorV1,
    },
}
macro_rules! receipt {
    ($n:ident, $($f:ident : $ty:ty),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $n { $(pub $f: $ty),* }
    };
}
receipt!(NativeRlcSourceReceiptV1, nodes:u64, unknowns:u64, devices:u64, voltage_sources:u64, capacitors:u64, inductors:u64, source_owner_ids:[Key;3], actual_capacity_bytes:[u64;3], distinct_source_bytes:u128, work:WorkPrepayReceiptV1);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRlcMethodV1 {
    BackwardEuler,
    Bdf2,
}
receipt!(NativeRlcDiscretizationV1, method:NativeRlcMethodV1, h_bits:u64, previous_h_bits:Option<u64>, inv_h_bits:u64, a0_bits:u64, ratio_bits:Option<u64>, an_bits:u64, ap_bits:u64);
receipt!(NativeRlcPlanDescriptorV1, nodes:u64, unknowns:u64, devices:u64, nnz:u64, source_owner_ids:[Key;3], plan_owner_ids:[Key;5], capacity_bytes:[u64;5], distinct_source_bytes:u128, h_bits:u64, a0_bits:u64, discretization:NativeRlcDiscretizationV1);
receipt!(NativeRlcStateDescriptorV1, phase:NativeRlcStatePhaseV1, unknowns:u64, source_owner_ids:[Key;3], plan_owner_ids:Option<[Key;5]>, step_index:u64, h_bits:Option<u64>, a0_bits:Option<u64>, owner_id:Key, capacity_bytes:u64, predecessor_owner_id:Option<Key>, discretization:Option<NativeRlcDiscretizationV1>);
receipt!(NativeRlcCompileReceiptV1, nodes:u64, unknowns:u64, devices:u64, voltage_sources:u64, capacitors:u64, inductors:u64, terms:u64, nnz:u64, source_owner_ids:[Key;3], owner_ids:[Key;4], lengths:[u64;7], requested_bytes:[u128;7], actual_capacity_bytes:[u64;7], work:WorkPrepayReceiptV1);
receipt!(NativeRlcRankNormalizeReceiptV1, lengths:[u64;6], requested_bytes:[u128;6], actual_capacity_bytes:[Option<u64>;6], work:WorkPrepayReceiptV1, normalized_owner_ids:[Key;2]);
receipt!(NativeRlcRhsReceiptV1, lengths:[u64;4], requested_bytes:[u128;4], actual_capacity_bytes:[u64;4], owner_ids:[Key;2], work:WorkPrepayReceiptV1, history_owner_ids:[Option<Key>;2], distinct_history_bytes:u128);
receipt!(NativeRlcAuditReceiptV1, lengths:[u64;4], requested_bytes:[u128;4], actual_capacity_bytes:[u64;4], work:WorkPrepayReceiptV1, history_owner_ids:[Option<Key>;2], distinct_history_bytes:u128);
receipt!(NativeRlcPlanReceiptV1, csc_validation_prepaid:u128, descriptor:NativeRlcPlanDescriptorV1, compile:NativeRlcCompileReceiptV1, rank_normalize:NativeRlcRankNormalizeReceiptV1, normalization_owner_ids:[Key;2], coefficient_work:WorkPrepayReceiptV1, history_owner_ids:[Option<Key>;2], distinct_history_bytes:u128);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRlcSolvePreparationV1 {
    Initial {
        compile: NativeRlcCompileReceiptV1,
        rank_normalize: NativeRlcRankNormalizeReceiptV1,
    },
    BackwardEuler {
        rhs: NativeRlcRhsReceiptV1,
    },
    Bdf2 {
        rhs: NativeRlcRhsReceiptV1,
    },
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeRlcEnergyV1 {
    pub source_work_j: f64,
    pub resistor_work_j: f64,
    pub capacitor_change_j: f64,
    pub inductor_change_j: f64,
    pub capacitor_be_damping_j: f64,
    pub inductor_be_damping_j: f64,
    pub energy_balance_j: f64,
    pub reciprocal_mismatch_bound: f64,
    pub max_storage_energy_defect_j: f64,
    pub energy_allowance_j: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeRlcBdf2EnergyV1 {
    pub source_work_j: f64,
    pub resistor_work_j: f64,
    pub capacitor_change_j: f64,
    pub inductor_change_j: f64,
    pub capacitor_discrete_defect_j: f64,
    pub inductor_discrete_defect_j: f64,
    pub capacitor_g_change_j: f64,
    pub inductor_g_change_j: f64,
    pub capacitor_g_dissipation_j: f64,
    pub inductor_g_dissipation_j: f64,
    pub energy_balance_j: f64,
    pub reciprocal_mismatch_bound: f64,
    pub max_storage_energy_defect_j: f64,
    pub max_g_identity_defect_j: f64,
    pub energy_allowance_j: f64,
}
/// Independent signed endpoint work audit on an unequal BDF2 grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeRlcVariableBdf2EnergyV1 {
    pub source_work_j: f64,
    pub resistor_work_j: f64,
    pub capacitor_change_j: f64,
    pub inductor_change_j: f64,
    pub capacitor_discrete_defect_j: f64,
    pub inductor_discrete_defect_j: f64,
    pub energy_balance_j: f64,
    pub reciprocal_mismatch_bound: f64,
    pub max_storage_energy_defect_j: f64,
    pub energy_allowance_j: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NativeRlcIntervalEnergyV1 {
    BackwardEuler(NativeRlcEnergyV1),
    Bdf2(NativeRlcBdf2EnergyV1),
    VariableBdf2(NativeRlcVariableBdf2EnergyV1),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeRlcPhysicalReceiptV1 {
    pub max_kcl_a: f64,
    pub max_row_relative: f64,
    pub max_storage_relative: f64,
    pub source_delivered_w: f64,
    pub resistor_absorbed_w: f64,
    pub capacitor_absorbed_w: f64,
    pub inductor_absorbed_w: f64,
    pub power_balance_w: f64,
    pub capacitor_stored_j: f64,
    pub inductor_stored_j: f64,
    pub energy: Option<NativeRlcIntervalEnergyV1>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRlcEquationProbeKindV1 {
    Current,
    Proposed,
    Retained,
    RowProposal(u8),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRlcCorrectionRhsStatusV1 {
    Available,
    AllZero,
    Erasure,
    Overflow,
}
receipt!(NativeRlcEquationProbeLayoutV1, lengths:[u64;4], requested_bytes:[u128;4], history_owner_ids:[Option<Key>;2], distinct_history_bytes:u128);
receipt!(NativeRlcEquationProbeReceiptV1, kind:NativeRlcEquationProbeKindV1, actual_capacity_bytes:[u64;4], work:WorkPrepayReceiptV1, original_lower_bits:u64, original_upper_bits:u64, local_lower_bits:u64, local_upper_bits:u64, merit_lower_bits:u64, merit_upper_bits:u64, original_violations:u64, local_violations:u64, chosen_violations:u64, clamped_centers:u64, rhs_status:NativeRlcCorrectionRhsStatusV1, unavailable_row:Option<u64>, unavailable_raw_word:Option<u64>);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRlcEquationRefinementAlgorithmV1 {
    AuthoredResidualCorrectionV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRlcEquationCorrectionStatusV1 {
    AlreadyEquationAdmissible,
    NoRemainingIterations,
    UnavailableCorrectionRhs,
    NoRepresentableChange,
    NotAdoptedNoProvenImprovement,
    NotAdoptedNormalizedResidual,
    Adopted,
}
receipt!(NativeRlcEquationCorrectionReceiptV1, algorithm:NativeRlcEquationRefinementAlgorithmV1, status:NativeRlcEquationCorrectionStatusV1, scale_owner_id:Key, base_workspace_elements:u64, working_workspace_elements:u64, workspace_elements:u64, probe_layout:NativeRlcEquationProbeLayoutV1, current:NativeRlcEquationProbeReceiptV1, proposed:Option<NativeRlcEquationProbeReceiptV1>, retained:Option<NativeRlcEquationProbeReceiptV1>, correction_rhs_norm_bits:Option<u64>, correction_tolerance_bits:Option<u64>, correction_residual_norm_bits:Option<u64>, correction_iterations:u64, correction_cycles:u64, correction_matvecs:u128, correction_explicit_residuals:u128, changed_columns:u64, adopted:bool, proposed_normalized_residual_bits:Option<u64>, final_normalized_residual_bits:u64, authorized_delta:u128, actions_delta:u128);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRlcRowProjectionAlgorithmV1 {
    DeterministicCertifiedRowProposalV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRlcRowProjectionStatusV1 {
    AlreadyEquationAdmissible,
    EquationAdmissible,
    NoRepresentableChange,
    NotAdoptedNoProvenImprovement,
    NotAdoptedNormalizedResidual,
    SweepLimit,
}
receipt!(NativeRlcRowProjectionReceiptV1, auxiliary_prepaid:u128, algorithm:NativeRlcRowProjectionAlgorithmV1,status:NativeRlcRowProjectionStatusV1,max_sweeps:u8,sweeps:u8,accepted_sweeps:u8,proposal_probes:u8,normalized_rechecks:u8,selected_rows:u64,conflict_columns:u64,changed_columns:u64,adopted_columns:u64,unrepresentable_slots:u64,unchanged_slots:u64,peak_selection_capacity_bytes:u128,peak_probe_capacity_bytes:u128,selection_authorized:u128,selection_actions:u128,probe_authorized:u128,probe_actions:u128,gmres_authorized_delta:u128,gmres_actions_delta:u128,final_normalized_residual_bits:u64);
receipt!(NativeRlcRowSelectionReceiptV1, sweep:u8,actual_capacity_bytes:[u64;2],work:WorkPrepayReceiptV1,selected_rows:u64,conflict_columns:u64,changed_columns:u64,unrepresentable_slots:u64,unchanged_slots:u64);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeRlcSolveReceiptV1 {
    pub csc_validation_prepaid: u128,
    pub state: NativeRlcStateDescriptorV1,
    pub preparation: NativeRlcSolvePreparationV1,
    pub solver: GmresReceiptV1,
    pub projection: NativeRlcProjectionReceiptV1,
    pub prior: Option<NativeRlcPriorReceiptV1>,
    pub refinement: Option<NativeRlcEquationCorrectionReceiptV1>,
    pub row_projection: Option<NativeRlcRowProjectionReceiptV1>,
    pub audit: NativeRlcAuditReceiptV1,
    pub physical: NativeRlcPhysicalReceiptV1,
}
#[derive(Clone, Copy)]
struct SourcePins<'j> {
    records: &'j PinnedU64V1<'j>,
    parameters: &'j PinnedF64V1<'j>,
    initials: &'j PinnedF64V1<'j>,
    receipt: NativeRlcSourceReceiptV1,
}
pub struct NativeRlcSourceV1<'j> {
    source: SourcePins<'j>,
}
pub struct NativeRlcStepPlanV1<'j> {
    source: SourcePins<'j>,
    ptr: PinnedU64V1<'j>,
    rows: PinnedU64V1<'j>,
    values: PinnedF64V1<'j>,
    scale: PinnedF64V1<'j>,
    normal: PinnedF64V1<'j>,
    receipt: NativeRlcPlanReceiptV1,
    coefficients: ImplicitDiscretization,
}
/// The BE convenience entrypoint uses the same canonical step plan.
pub type NativeRlcBePlanV1<'j> = NativeRlcStepPlanV1<'j>;
#[derive(Clone, Copy)]
pub struct NativeRlcHistoryV1<'a, 'j> {
    pub previous: &'a NativeRlcStateV1<'j>,
    pub older: Option<&'a NativeRlcStateV1<'j>>,
}
impl NativeRlcHistoryV1<'_, '_> {
    fn owner_info(self) -> ([Option<Key>; 2], u128) {
        let key = self.previous.values.owner_id();
        let mut bytes = u128::from(self.previous.values.capacity_bytes());
        let old_key = self.older.map(|s| {
            let id = s.values.owner_id();
            if id != key {
                bytes += u128::from(s.values.capacity_bytes());
            }
            id
        });
        ([Some(key), old_key], bytes)
    }
}
pub struct NativeRlcStateV1<'j> {
    source: SourcePins<'j>,
    values: PinnedF64V1<'j>,
    descriptor: NativeRlcStateDescriptorV1,
}
macro_rules! source_access {
    () => {
        pub fn source_records(&self) -> &PinnedU64V1<'_> {
            self.source.records
        }
        pub fn source_parameters(&self) -> &PinnedF64V1<'_> {
            self.source.parameters
        }
        pub fn source_initials(&self) -> &PinnedF64V1<'_> {
            self.source.initials
        }
    };
}
impl NativeRlcSourceV1<'_> {
    source_access!();
    pub fn receipt(&self) -> NativeRlcSourceReceiptV1 {
        self.source.receipt
    }
}
impl NativeRlcStepPlanV1<'_> {
    source_access!();
    pub fn descriptor(&self) -> NativeRlcPlanDescriptorV1 {
        self.receipt.descriptor
    }
    pub fn receipt(&self) -> NativeRlcPlanReceiptV1 {
        self.receipt
    }
    pub fn col_ptr(&self) -> &PinnedU64V1<'_> {
        &self.ptr
    }
    pub fn row_idx(&self) -> &PinnedU64V1<'_> {
        &self.rows
    }
    pub fn values(&self) -> &PinnedF64V1<'_> {
        &self.values
    }
    pub fn row_scale(&self) -> &PinnedF64V1<'_> {
        &self.scale
    }
    pub fn normalized_values(&self) -> &PinnedF64V1<'_> {
        &self.normal
    }
}
impl NativeRlcStateV1<'_> {
    pub fn descriptor(&self) -> NativeRlcStateDescriptorV1 {
        self.descriptor
    }
    pub fn values(&self) -> &PinnedF64V1<'_> {
        &self.values
    }
    pub fn as_slice(&self) -> &[f64] {
        self.values.as_slice()
    }
}
pub(super) struct Meter<'j, 'c> {
    work: Option<WorkPrepayV1<'j, 'c>>,
    sealed: Option<WorkPrepayReceiptV1>,
    phase: P,
    stage: S,
}
impl<'j, 'c> Meter<'j, 'c> {
    fn new(job: &'j JobBudgetV1, cancel: &'c AtomicBool, phase: P, stage: S) -> Self {
        Self {
            work: Some(WorkPrepayV1::new(job, cancel)),
            sealed: None,
            phase,
            stage,
        }
    }
    fn receipt(&self) -> WorkPrepayReceiptV1 {
        self.sealed
            .unwrap_or_else(|| self.work.as_ref().expect("live work").receipt())
    }
    fn ledger(&self, index: Option<u64>, error: E) -> ErrV {
        ErrV::Ledger {
            phase: self.phase,
            stage: self.stage,
            index,
            error,
            work: self.receipt(),
        }
    }
    #[allow(clippy::too_many_arguments)] // Exact typed diagnostic coordinates.
    fn input(
        &self,
        operand: O,
        code: I,
        index: Option<u64>,
        field: Option<u8>,
        raw_word: Option<u64>,
        need: Option<u128>,
        cap: Option<u128>,
    ) -> ErrV {
        ErrV::Input {
            phase: self.phase,
            stage: self.stage,
            operand,
            code,
            index,
            field,
            raw_word,
            need,
            cap,
            work: self.receipt(),
        }
    }
    fn simple(&self, operand: O, code: I) -> ErrV {
        self.input(operand, code, None, None, None, None, None)
    }
    fn bind_error(&self, operand: O, error: SourceBindingError) -> ErrV {
        match error {
            SourceBindingError::ForeignContext => self.simple(operand, I::ForeignContext),
            SourceBindingError::WrongJob => self.simple(operand, I::WrongJob),
            SourceBindingError::Ledger(e) => self.ledger(None, e),
        }
    }
    fn pay(&mut self, index: Option<u64>, cost: u64) -> A<()> {
        #[cfg(test)]
        checkpoint(TestPoint::RlcBeforeAction {
            phase: self.phase,
            stage: self.stage,
            index,
            cost,
        });
        self.work
            .as_mut()
            .unwrap()
            .charge(cost)
            .map_err(|e| self.ledger(index, e))?;
        #[cfg(test)]
        checkpoint(TestPoint::RlcAfterAction {
            phase: self.phase,
            stage: self.stage,
            index,
            cost,
            authorized: self.receipt().authorized,
            prepaid: self.receipt().prepaid,
        });
        Ok(())
    }
    fn seal(&mut self) -> A<WorkPrepayReceiptV1> {
        let before = self.receipt();
        let out = self
            .work
            .take()
            .unwrap()
            .seal()
            .map_err(|error| ErrV::Ledger {
                phase: self.phase,
                stage: self.stage,
                index: None,
                error,
                work: before,
            })?;
        self.sealed = Some(out);
        Ok(out)
    }
    fn phys(&self, code: F, index: Option<u64>, message: String) -> ErrV {
        ErrV::Physics {
            phase: self.phase,
            stage: self.stage,
            code,
            index,
            message,
            work: self.receipt(),
        }
    }
    fn rank_error(&self, code: NativeRlcRankCodeV1, index: Option<u64>) -> ErrV {
        ErrV::Rank {
            phase: self.phase,
            code,
            index,
            work: self.receipt(),
        }
    }
}
macro_rules! bind_pin {
    ($job:expr,$s:expr,$m:expr,$pin:expr,$op:expr) => {{
        let pin = $pin;
        $job.bind_source($s, pin.job, pin.key, &pin.owner.inner)
            .map_err(|e| $m.bind_error($op, e))?
    }};
}
impl SourcePins<'_> {
    fn same_source(&self, other: &SourcePins<'_>) -> bool {
        self.receipt.source_owner_ids == other.receipt.source_owner_ids
            && self.receipt.nodes == other.receipt.nodes
            && self.receipt.unknowns == other.receipt.unknowns
    }
}
impl JobBudgetV1 {
    pub fn bind_native_rlc_source<'j>(
        &'j self,
        nodes: u64,
        records: &'j PinnedU64V1<'j>,
        parameters: &'j PinnedF64V1<'j>,
        initials: &'j PinnedF64V1<'j>,
        cancel: &AtomicBool,
    ) -> A<NativeRlcSourceV1<'j>> {
        let mut m = Meter::new(self, cancel, P::Source, S::Entry);
        let mut lock = self.ctx.admission(cancel).map_err(|e| m.ledger(None, e))?;
        lock.job(self.key).map_err(|e| m.ledger(None, e))?;
        m.stage = S::Bind;
        let rec = bind_pin!(self, &mut lock, m, records, O::Topology);
        let par = bind_pin!(self, &mut lock, m, parameters, O::Parameters);
        let ini = bind_pin!(self, &mut lock, m, initials, O::Initials);
        drop(lock);
        m.stage = S::Validate;
        let devices = par.len() as u64;
        if nodes == 0 {
            return Err(m.input(O::Nodes, I::Shape, None, None, None, Some(1), Some(0)));
        }
        if devices == 0 {
            return Err(m.input(O::Parameters, I::Shape, None, None, None, Some(1), Some(0)));
        }
        if rec.len() as u128 != 5 * devices as u128 {
            return Err(m.input(
                O::Topology,
                I::Shape,
                None,
                None,
                None,
                Some(5 * devices as u128),
                Some(rec.len() as u128),
            ));
        }
        if ini.len() != par.len() {
            return Err(m.input(
                O::Initials,
                I::Shape,
                None,
                None,
                None,
                Some(devices as u128),
                Some(ini.len() as u128),
            ));
        }
        let n_cap = (u64::MAX as u128)
            .min(usize::MAX as u128)
            .min(isize::MAX as u128 / 32);
        if nodes as u128 > n_cap {
            return Err(m.input(
                O::Nodes,
                I::Representation,
                None,
                None,
                None,
                Some(nodes as u128),
                Some(n_cap),
            ));
        }
        let floor = 16 * devices as u128;
        m.work = Some(WorkPrepayV1::with_ceiling(self, cancel, floor));
        m.work
            .as_mut()
            .unwrap()
            .barrier(floor)
            .map_err(|e| m.ledger(None, e))?;
        let (mut vs, mut cs, mut ls) = (0_u64, 0_u64, 0_u64);
        for k in 0..par.len() {
            m.pay(Some(k as u64), 16)?;
            let r = &rec[5 * k..5 * k + 5];
            let index = Some(k as u64);
            if !matches!(r[0], 0 | 1 | 2 | 4 | 5) {
                return Err(m.input(O::Record, I::Kind, index, Some(0), Some(r[0]), None, None));
            }
            for field in [1_u8, 2] {
                let word = r[field as usize];
                if word > nodes {
                    return Err(m.input(
                        O::Record,
                        I::Port,
                        index,
                        Some(field),
                        Some(word),
                        Some(word as u128),
                        Some(nodes as u128),
                    ));
                }
            }
            if r[1] == r[2] {
                return Err(m.input(O::Record, I::Port, index, Some(2), Some(r[2]), None, None));
            }
            for field in [3_u8, 4] {
                let word = r[field as usize];
                if word != u64::MAX {
                    return Err(m.input(
                        O::Record,
                        I::Sense,
                        index,
                        Some(field),
                        Some(word),
                        None,
                        None,
                    ));
                }
            }
            if matches!(r[0], 0 | 4 | 5) && par[k] <= 0. {
                return Err(m.input(
                    O::Parameters,
                    I::NonPositiveParameter,
                    index,
                    None,
                    Some(par[k].to_bits()),
                    None,
                    None,
                ));
            }
            if matches!(r[0], 0..=2) && ini[k].to_bits() != 0 {
                return Err(m.input(
                    O::Initials,
                    I::NonCanonicalInitial,
                    index,
                    None,
                    Some(ini[k].to_bits()),
                    None,
                    None,
                ));
            }
            match r[0] {
                1 => vs += 1,
                4 => cs += 1,
                5 => ls += 1,
                _ => {}
            }
        }
        let n = nodes as u128 + vs as u128 + cs as u128 + ls as u128;
        if n > n_cap {
            return Err(m.input(
                O::Workspace,
                I::Representation,
                None,
                None,
                None,
                Some(n),
                Some(n_cap),
            ));
        }
        let work = m.seal()?;
        let ids = [
            records.owner_id(),
            parameters.owner_id(),
            initials.owner_id(),
        ];
        let caps = [
            records.capacity_bytes(),
            parameters.capacity_bytes(),
            initials.capacity_bytes(),
        ];
        let distinct =
            caps[0] as u128 + caps[1] as u128 + if ids[1] == ids[2] { 0 } else { caps[2] as u128 };
        Ok(NativeRlcSourceV1 {
            source: SourcePins {
                records,
                parameters,
                initials,
                receipt: NativeRlcSourceReceiptV1 {
                    nodes,
                    unknowns: n as u64,
                    devices,
                    voltage_sources: vs,
                    capacitors: cs,
                    inductors: ls,
                    source_owner_ids: ids,
                    actual_capacity_bytes: caps,
                    distinct_source_bytes: distinct,
                    work,
                },
            },
        })
    }
}

// Shared assembly and rank utility adapters.
use super::context_mna_compile::{
    CompileMeter, CompileSource, RLC_COMPILE_ROLES, assemble_linear_mna, resize_residual,
    rlc_compile_stage, stamp_fault, traverse,
};
use super::context_mna_solve::{PaidRankMeter, find, lookup, union};
use crate::physics::{
    ImplicitDiscretization, JacobianEntries, NATIVE_CONTROLLED_READING_ROLE_BYTES,
    NATIVE_DIODE_ROLE_BYTES, NATIVE_VCVS_READING_ROLE_BYTES, NativeDiodeLawError, NativeMnaDevice,
    NativeMnaDeviceKind, ResidualEvaluation, ResidualMethod, Stamp, native_controlled_reading,
    native_current_controlled_reading, native_diode_law, native_diode_voltage,
    native_measured_branch_column, native_mna_stamp, native_rlc_reading, native_vcvs_reading,
    normalized_value, stamp_sum, upper_stamp_sum,
};
impl PaidRankMeter for Meter<'_, '_> {
    type Error = ErrV;
    fn pay(&mut self, index: Option<u64>, cost: u64) -> A<()> {
        self.pay(index, cost)
    }
}
impl CompileMeter for Meter<'_, '_> {
    type Error = ErrV;
    fn stage(&self) -> NativeDcCompileStageV2 {
        use NativeDcCompileStageV2 as C;
        match self.stage {
            S::Count => C::Count,
            S::Emit => C::Emit,
            S::Sort => C::Sort,
            S::Fold => C::Fold,
            S::Publish => C::Publish,
            S::Validate => C::Validate,
            _ => C::Entry,
        }
    }
    fn set_stage(&mut self, stage: NativeDcCompileStageV2) {
        self.stage = rlc_compile_stage(stage);
    }
    fn phase(&self) -> Option<P> {
        Some(self.phase)
    }
    fn additional_needed(&self, floor: u128) -> u128 {
        self.work.as_ref().unwrap().additional_needed(floor)
    }
    fn seal(&mut self) -> A<WorkPrepayReceiptV1> {
        self.seal()
    }
    fn pay(&mut self, index: Option<u64>, cost: u64) -> A<()> {
        self.pay(index, cost)
    }
    fn phys(&self, code: F, index: Option<u64>, message: String) -> ErrV {
        self.phys(code, index, message)
    }
    fn native(
        &self,
        role: Option<usize>,
        native_phase: Phase,
        error: E,
        requested_bytes: [u128; 7],
        actual_capacity_bytes: [Option<u64>; 7],
    ) -> ErrV {
        ErrV::Native {
            phase: self.phase,
            stage: self.stage,
            role: role.map(|r| RLC_COMPILE_ROLES[r]),
            native_phase,
            error,
            caps: NativeRlcRoleCapsV1::Compile {
                requested_bytes,
                actual_capacity_bytes,
            },
            work: self.receipt(),
        }
    }
}
impl SourcePins<'_> {
    fn view<'a>(&'a self, evaluation: ResidualEvaluation<'a>) -> CompileSource<'a> {
        // Slice lifetimes may be shortened to the actual call.
        CompileSource {
            nodes: self.receipt.nodes,
            unknown: self.receipt.unknowns,
            records: self.records.as_slice(),
            parameters: self.parameters.as_slice(),
            initials: Some(self.initials.as_slice()),
            evaluation,
        }
    }
}
struct RlcCompiledOwners<'j> {
    ptr: PinnedU64V1<'j>,
    rows: PinnedU64V1<'j>,
    values: PinnedF64V1<'j>,
    rhs: PinnedF64V1<'j>,
}
fn compile<'j>(
    job: &'j JobBudgetV1,
    source: &SourcePins<'_>,
    phase: P,
    evaluation: ResidualEvaluation<'_>,
    cancel: &AtomicBool,
) -> A<(RlcCompiledOwners<'j>, NativeRlcCompileReceiptV1)> {
    let mut m = Meter::new(job, cancel, phase, S::Count);
    let parts = assemble_linear_mna(job, &mut m, &source.view(evaluation), cancel)?;
    let src = &source.receipt;
    let receipt = NativeRlcCompileReceiptV1 {
        nodes: src.nodes,
        unknowns: src.unknowns,
        devices: src.devices,
        voltage_sources: src.voltage_sources,
        capacitors: src.capacitors,
        inductors: src.inductors,
        terms: parts.terms,
        nnz: parts.nnz,
        source_owner_ids: src.source_owner_ids,
        owner_ids: parts.ids,
        lengths: parts.lengths,
        requested_bytes: parts.requested,
        actual_capacity_bytes: parts.actual,
        work: parts.work,
    };
    Ok((
        RlcCompiledOwners {
            ptr: parts.ptr,
            rows: parts.rows,
            values: parts.values,
            rhs: parts.rhs,
        },
        receipt,
    ))
}
#[derive(Clone, Copy)]
enum Group {
    Rank,
    Rhs,
    Audit,
    EquationProbe,
    RowProposal,
}
const RANK_INITIAL: [RoleSpec; 6] = [
    RoleSpec::new(NativePrimitive::U64, false),
    RoleSpec::new(NativePrimitive::U8, false),
    RoleSpec::new(NativePrimitive::F64, false),
    RoleSpec::new(NativePrimitive::U8, false),
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::F64, true),
];
const RANK_BE: [RoleSpec; 6] = [
    RoleSpec::new(NativePrimitive::U64, false),
    RoleSpec::new(NativePrimitive::U8, false),
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::U8, false),
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::F64, true),
];
const RHS: [RoleSpec; 4] = [
    RoleSpec::new(NativePrimitive::MnaStamp, false),
    RoleSpec::new(NativePrimitive::F64, false),
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::F64, true),
];
const AUDIT: [RoleSpec; 4] = [
    RoleSpec::new(NativePrimitive::MnaStamp, false),
    RoleSpec::new(NativePrimitive::F64, false),
    RoleSpec::new(NativePrimitive::MnaStamp, false),
    RoleSpec::new(NativePrimitive::F64, false),
];
const RANK_ROLES: [NativeRlcRoleV1; 6] = [
    NativeRlcRoleV1::Parent,
    NativeRlcRoleV1::UnionRank,
    NativeRlcRoleV1::RowScale,
    NativeRlcRoleV1::Anchor,
    NativeRlcRoleV1::NormalizedValues,
    NativeRlcRoleV1::NormalizedRhs,
];
const RHS_ROLES: [NativeRlcRoleV1; 4] = [
    NativeRlcRoleV1::RhsResidual,
    NativeRlcRoleV1::RhsZero,
    NativeRlcRoleV1::OriginalRhs,
    NativeRlcRoleV1::NormalizedRhs,
];
const ROW_PROPOSAL: [RoleSpec; 2] = [RoleSpec::new(NativePrimitive::U64, false); 2];
const ROW_PROPOSAL_ROLES: [NativeRlcRoleV1; 2] = [
    NativeRlcRoleV1::RowProposalWinner,
    NativeRlcRoleV1::RowProposalMerge,
];
const PROBE_ROLES: [NativeRlcRoleV1; 4] = [
    NativeRlcRoleV1::ProbeResidual,
    NativeRlcRoleV1::ProbeRowScale,
    NativeRlcRoleV1::ProbeKcl,
    NativeRlcRoleV1::ProbeKclScale,
];
const AUDIT_ROLES: [NativeRlcRoleV1; 4] = [
    NativeRlcRoleV1::AuditResidual,
    NativeRlcRoleV1::AuditRowScale,
    NativeRlcRoleV1::AuditKcl,
    NativeRlcRoleV1::AuditKclScale,
];
enum SlotBuffer {
    Empty,
    U64(Option<NativeBuffer<u64>>),
    U8(Option<NativeBuffer<u8>>),
    Stamp(Option<NativeBuffer<Stamp>>),
    F64(Option<NativeBuffer<f64>>, Option<Arc<OwnerInner<f64>>>),
}
impl SlotBuffer {
    fn u64(&mut self) -> &mut Vec<u64> {
        match self {
            Self::U64(Some(x)) => x.get_mut(),
            _ => unreachable!(),
        }
    }
    fn u8(&mut self) -> &mut Vec<u8> {
        match self {
            Self::U8(Some(x)) => x.get_mut(),
            _ => unreachable!(),
        }
    }
    fn f64(&mut self) -> &mut Vec<f64> {
        match self {
            Self::F64(Some(x), _) => x.get_mut(),
            _ => unreachable!(),
        }
    }
    fn stamp(&mut self) -> &mut Vec<Stamp> {
        match self {
            Self::Stamp(Some(x)) => x.get_mut(),
            _ => unreachable!(),
        }
    }
    fn alloc<const N: usize>(
        &mut self,
        res: &PhaseReservation<'_, N>,
        op: RoleOp,
        cancel: &AtomicBool,
    ) -> Result<(u64, u64), RoleFailure> {
        *self = match res.table[op.role].primitive {
            NativePrimitive::U64 => Self::U64(None),
            NativePrimitive::U8 => Self::U8(None),
            NativePrimitive::MnaStamp => Self::Stamp(None),
            NativePrimitive::F64 => Self::F64(None, None),
            _ => unreachable!(),
        };
        match self {
            Self::U64(x) => allocate_shared(res, op, x, cancel),
            Self::U8(x) => allocate_shared(res, op, x, cancel),
            Self::Stamp(x) => allocate_shared(res, op, x, cancel),
            Self::F64(x, _) => allocate_shared(res, op, x, cancel),
            Self::Empty => unreachable!(),
        }
    }
    fn release<const N: usize>(
        &mut self,
        res: &mut PhaseReservation<'_, N>,
        op: RoleOp,
        actual: Option<u64>,
        cancel: &AtomicBool,
    ) -> Result<(), RoleFailure> {
        match self {
            Self::U64(x) => release_scratch_shared(res, op, x, actual, cancel),
            Self::U8(x) => release_scratch_shared(res, op, x, actual, cancel),
            Self::Stamp(x) => release_scratch_shared(res, op, x, actual, cancel),
            Self::F64(x, _) => release_scratch_shared(res, op, x, actual, cancel),
            Self::Empty => unreachable!(),
        }
    }
    fn prepare<const N: usize>(
        &mut self,
        res: &PhaseReservation<'_, N>,
        op: RoleOp,
        actual: Option<u64>,
        cancel: &AtomicBool,
    ) -> Result<(), RoleFailure> {
        match self {
            Self::F64(raw, pending) => prepare_shared(res, op, raw, pending, actual, cancel),
            _ => unreachable!(),
        }
    }
    fn pending(&mut self) -> &mut OwnerInner<f64> {
        match self {
            Self::F64(_, Some(x)) => Arc::get_mut(x).unwrap(),
            _ => unreachable!(),
        }
    }
    fn take_owner(&mut self) -> Arc<OwnerInner<f64>> {
        match self {
            Self::F64(_, x) => x.take().unwrap(),
            _ => unreachable!(),
        }
    }
    fn drop_real(&mut self, op: RoleOp) {
        match self {
            Self::U64(x) => drop_shared(op, x, &mut None),
            Self::U8(x) => drop_shared(op, x, &mut None),
            Self::Stamp(x) => drop_shared(op, x, &mut None),
            Self::F64(x, p) => drop_shared(op, x, p),
            Self::Empty => {}
        }
    }
}
struct Draft<'j, const N: usize> {
    res: PhaseReservation<'j, N>,
    phase: P,
    stage: S,
    group: Group,
    roles: &'static [NativeRlcRoleV1; N],
    lengths: [u64; N],
    requested: [u128; N],
    actual: [Option<u64>; N],
    slots: [SlotBuffer; N],
}
impl<'j, const N: usize> Draft<'j, N> {
    fn new(
        job: &'j JobBudgetV1,
        table: &'static [RoleSpec; N],
        roles: &'static [NativeRlcRoleV1; N],
        group: Group,
        phase: P,
        stage: S,
    ) -> Self {
        Self {
            res: PhaseReservation::new(job, table),
            phase,
            stage,
            group,
            roles,
            lengths: [0; N],
            requested: [0; N],
            actual: [None; N],
            slots: std::array::from_fn(|_| SlotBuffer::Empty),
        }
    }
    fn op(&self, r: usize) -> RoleOp {
        RoleOp::rlc(self.phase, self.stage, self.roles[r], r)
    }
    fn err(
        &self,
        m: &Meter<'_, '_>,
        role: Option<usize>,
        native_phase: Phase,
        error: E,
        capacity: Option<u64>,
    ) -> ErrV {
        let mut actual = self.actual;
        if let Some(r) = role
            && capacity.is_some()
        {
            actual[r] = capacity;
        }
        let caps = match self.group {
            Group::Rank => NativeRlcRoleCapsV1::RankNormalize {
                requested_bytes: self.requested.as_slice().try_into().unwrap(),
                actual_capacity_bytes: actual.as_slice().try_into().unwrap(),
            },
            Group::Rhs => NativeRlcRoleCapsV1::Rhs {
                requested_bytes: self.requested.as_slice().try_into().unwrap(),
                actual_capacity_bytes: actual.as_slice().try_into().unwrap(),
            },
            Group::Audit => NativeRlcRoleCapsV1::Audit {
                requested_bytes: self.requested.as_slice().try_into().unwrap(),
                actual_capacity_bytes: actual.as_slice().try_into().unwrap(),
            },
            Group::EquationProbe => NativeRlcRoleCapsV1::EquationProbe {
                requested_bytes: self.requested.as_slice().try_into().unwrap(),
                actual_capacity_bytes: actual.as_slice().try_into().unwrap(),
            },
            Group::RowProposal => NativeRlcRoleCapsV1::RowProposal {
                requested_bytes: self.requested.as_slice().try_into().unwrap(),
                actual_capacity_bytes: actual.as_slice().try_into().unwrap(),
            },
        };
        ErrV::Native {
            phase: self.phase,
            stage: m.stage,
            role: role.map(|r| self.roles[r]),
            native_phase,
            error,
            caps,
            work: m.receipt(),
        }
    }
    fn admit<const COUNT: usize, const FINAL: usize>(
        &mut self,
        m: &Meter<'_, '_>,
        roles: [usize; COUNT],
        lengths: [u64; COUNT],
        floor: u128,
        cancel: &AtomicBool,
    ) -> A<()> {
        self.stage = m.stage;
        for (r, n) in roles.into_iter().zip(lengths) {
            self.lengths[r] = n;
            self.requested[r] = self.res.table[r].bytes(n);
        }
        self.res
            .admit_stage::<COUNT, FINAL>(
                roles,
                lengths,
                m.work.as_ref().unwrap().additional_needed(floor),
                cancel,
            )
            .map_err(|e| self.err(m, e.role, e.phase, e.error, None))
    }
    fn allocate(&mut self, m: &Meter<'_, '_>, r: usize, cancel: &AtomicBool) -> A<()> {
        self.stage = m.stage;
        let op = self.op(r);
        let (_, actual) = self.slots[r]
            .alloc(&self.res, op, cancel)
            .map_err(|e| self.err(m, Some(r), e.phase, e.error, e.actual))?;
        self.actual[r] = Some(actual);
        Ok(())
    }
    fn release(&mut self, m: &Meter<'_, '_>, r: usize, cancel: &AtomicBool) -> A<()> {
        self.stage = m.stage;
        let op = self.op(r);
        self.slots[r]
            .release(&mut self.res, op, self.actual[r], cancel)
            .map_err(|e| self.err(m, Some(r), e.phase, e.error, e.actual))
    }
    fn prepare(&mut self, m: &Meter<'_, '_>, r: usize, cancel: &AtomicBool) -> A<()> {
        self.stage = m.stage;
        let op = self.op(r);
        self.slots[r]
            .prepare(&self.res, op, self.actual[r], cancel)
            .map_err(|e| self.err(m, Some(r), e.phase, e.error, e.actual))
    }
    fn commit_pair(
        &mut self,
        m: &Meter<'_, '_>,
        roles: [usize; 2],
        group: NativeRlcCommitGroupV1,
        cancel: &AtomicBool,
    ) -> A<([PinnedF64V1<'j>; 2], [Key; 2])> {
        assert!(roles[0] < roles[1]);
        self.prepare(m, roles[0], cancel)?;
        self.prepare(m, roles[1], cancel)?;
        let (a, b) = self.slots.split_at_mut(roles[1]);
        let aa = a[roles[0]].pending();
        let bb = b[0].pending();
        let ids = [aa.id, bb.id];
        #[cfg(test)]
        checkpoint(TestPoint::RlcBeforeInternalCommit {
            phase: self.phase,
            group,
        });
        let keys = self
            .res
            .commit_set(
                [
                    PendingCommitMember::from_unique(roles[0], aa),
                    PendingCommitMember::from_unique(roles[1], bb),
                ],
                cancel,
            )
            .map_err(|e| self.err(m, None, Phase::Commit, e, None))?;
        #[cfg(test)]
        checkpoint(TestPoint::RlcAfterInternalCommit {
            phase: self.phase,
            group,
        });
        let _ = group;
        let job = self.res.job;
        let pins = std::array::from_fn(|i| PinnedF64V1 {
            job,
            key: keys[i],
            owner: TrackedF64V1 {
                inner: self.slots[roles[i]].take_owner(),
            },
        });
        Ok((pins, ids))
    }
}
impl<const N: usize> Drop for Draft<'_, N> {
    fn drop(&mut self) {
        if self.res.active == 0 {
            return;
        }
        for r in 0..N {
            let op = self.op(r);
            self.slots[r].drop_real(op);
        }
        if self.res.release_roles(self.res.active).is_ok() {
            #[cfg(test)]
            checkpoint(TestPoint::RlcAfterRollback {
                phase: self.phase,
                stage: self.stage,
            });
        }
    }
}
fn init<T: NativeElement>(
    m: &mut Meter<'_, '_>,
    v: &mut Vec<T>,
    n: usize,
    value: T,
    reset: bool,
) -> A<()> {
    let mut i = 0;
    while i < n {
        let k = (n - i).min(256);
        m.pay(Some(i as u64), k as u64)?;
        if reset {
            v[i..i + k].fill(value);
        } else {
            v.resize(i + k, value);
        }
        i += k;
    }
    Ok(())
}
struct NullSink {
    n: usize,
    one: Stamp,
}
impl JacobianEntries for NullSink {
    fn dimension(&self) -> usize {
        self.n
    }
    fn entry(&mut self, row: usize, col: usize) -> crate::Result<&mut Stamp> {
        if row >= self.n || col >= self.n {
            return Err("P_MNA invalid discard address".into());
        }
        self.one = Stamp::default();
        Ok(&mut self.one)
    }
}

// Actual represented passive rank proof. No dense Schur materialization.
use NativeRlcRankCodeV1 as RC;
#[allow(clippy::too_many_arguments)] // Existing paid rank scratch roles.
fn rank(
    m: &mut Meter<'_, '_>,
    a: &CanonicalCscViewV1<'_>,
    source: &SourcePins<'_>,
    a0: Option<f64>,
    parent: &mut [u64],
    ranks: &mut [u8],
    upper: &mut [f64],
    anchor: &mut [u8],
) -> A<()> {
    let p = source.receipt.nodes as usize;
    let records = source.records.as_slice();
    let vals = source.parameters.as_slice();
    let initial = a0.is_none();
    for k in 0..p + 1 {
        m.pay(Some(k as u64), 1)?;
        parent[k] = k as u64;
    }
    let mut next = p;
    let mut expected = 0_u64;
    let mut nodal = 0_u64;
    for (k, r) in records.as_chunks::<5>().0.iter().enumerate() {
        m.pay(Some(k as u64), 16)?;
        let (kind, f, t) = (r[0], r[1] as usize, r[2] as usize);
        if (kind == 1 || initial && kind == 4) && !union(m, parent, ranks, f, t)? {
            return Err(m.rank_error(RC::ConstraintLoop, Some(k as u64)));
        }
        if !matches!(kind, 1 | 4 | 5) {
            continue;
        }
        let c = next;
        next += 1;
        let diag = match (kind, a0) {
            (4, Some(_)) | (5, None) => Some(1.),
            (5, Some(a0)) => {
                let g = vals[k] * a0;
                if !g.is_finite() || g <= 0. {
                    return Err(m.rank_error(RC::NonPositiveCoefficient, Some(k as u64)));
                }
                Some(-g)
            }
            _ => None,
        };
        let row_gain = match (kind, a0) {
            (5, None) => None,
            (4, Some(a0)) => {
                let g = vals[k] * a0;
                if !g.is_finite() || g <= 0. {
                    return Err(m.rank_error(RC::NonPositiveCoefficient, Some(k as u64)));
                }
                Some(-g)
            }
            _ => Some(1.),
        };
        let bad = |m: &Meter<'_, '_>| m.rank_error(RC::CompanionStructure, Some(c as u64));
        m.pay(Some(c as u64), 1)?;
        let lo = a.col_ptr()[c] as usize;
        let hi = a.col_ptr()[c + 1] as usize;
        let mut seen = 0_u64;
        for slot in lo..hi {
            m.pay(Some(slot as u64), 1)?;
            let row = a.row_idx()[slot] as usize;
            let v = a.values()[slot];
            let want = if row == f && f != p {
                Some(1.)
            } else if row == t && t != p {
                Some(-1.)
            } else if row == c {
                diag
            } else {
                None
            };
            if want != Some(v) {
                return Err(bad(m));
            }
            seen += 1;
        }
        let terminals = u64::from(f != p) + u64::from(t != p);
        if seen != terminals + u64::from(diag.is_some()) {
            return Err(bad(m));
        }
        expected += seen;
        if let Some(g) = row_gain {
            for (node, want) in [(f, g), (t, -g)] {
                if node != p {
                    if lookup(m, a, c as u64, node)? != Some(want) {
                        return Err(bad(m));
                    }
                    expected += 1;
                }
            }
        }
    }
    for col in 0..p {
        m.pay(Some(col as u64), 1)?;
        for slot in a.col_ptr()[col] as usize..a.col_ptr()[col + 1] as usize {
            m.pay(Some(slot as u64), 1)?;
            let row = a.row_idx()[slot] as usize;
            if row >= p {
                continue;
            }
            nodal += 1;
            let v = a.values()[slot];
            if row == col {
                // Ascending actual diagonal check follows after anchoring.
                continue;
            }
            let rev = lookup(m, a, col as u64, row)?;
            if v >= 0. || rev != Some(v) {
                return Err(m.rank_error(RC::NodalDominance, Some(row.min(col) as u64)));
            }
            if row > col {
                continue;
            }
            m.pay(Some(slot as u64), 1)?;
            for k in [row, col] {
                upper[k] = upper_stamp_sum(upper[k], v.abs());
                if !upper[k].is_finite() {
                    return Err(m.rank_error(RC::NodalDominance, Some(k as u64)));
                }
            }
            union(m, parent, ranks, row, col)?;
        }
    }
    m.pay(None, 1)?;
    if expected.checked_add(nodal) != Some(a.descriptor().nnz)
        || next != source.receipt.unknowns as usize
    {
        return Err(m.rank_error(RC::CompanionStructure, None));
    }
    if !initial {
        for (k, r) in records.as_chunks::<5>().0.iter().enumerate() {
            m.pay(Some(k as u64), 16)?;
            if matches!(r[0], 4 | 5) {
                union(m, parent, ranks, r[1] as usize, r[2] as usize)?;
            }
        }
    }
    let ground = find(m, parent, p)?;
    m.pay(Some(p as u64), 1)?;
    anchor[ground] = 1;
    for i in 0..p {
        let diagonal = lookup(m, a, i as u64, i)?.unwrap_or(0.);
        m.pay(Some(i as u64), 1)?;
        if diagonal < upper[i] {
            return Err(m.rank_error(RC::NodalDominance, Some(i as u64)));
        }
        if diagonal > upper[i] {
            let root = find(m, parent, i)?;
            m.pay(Some(i as u64), 1)?;
            anchor[root] = 1;
        }
    }
    for i in 0..p {
        let root = find(m, parent, i)?;
        m.pay(Some(i as u64), 1)?;
        if anchor[root] == 0 {
            return Err(m.rank_error(RC::Unanchored, Some(i as u64)));
        }
    }
    Ok(())
}
fn normalize_word(m: &Meter<'_, '_>, v: f64, scale: f64, rhs: bool, row: u64) -> A<f64> {
    normalized_value(v, scale, rhs).map_err(|message| {
        m.phys(
            if (v / scale).is_finite() {
                F::NormalizeErasure
            } else {
                F::NormalizeOverflow
            },
            Some(row),
            message,
        )
    })
}
fn rank_normalize<'j>(
    job: &'j JobBudgetV1,
    phase: P,
    source: &SourcePins<'_>,
    a: &CanonicalCscViewV1<'_>,
    rhs: Option<&PinnedF64V1<'_>>,
    a0: Option<f64>,
    cancel: &AtomicBool,
) -> A<([PinnedF64V1<'j>; 2], NativeRlcRankNormalizeReceiptV1)> {
    let mut m = Meter::new(job, cancel, phase, S::Rank);
    let cr = &source.receipt;
    let n = cr.unknowns;
    let np1 = cr.nodes + 1;
    let nnz = a.descriptor().nnz;
    let be = a0.is_some();
    let mut d = Draft::new(
        job,
        if be { &RANK_BE } else { &RANK_INITIAL },
        &RANK_ROLES,
        Group::Rank,
        phase,
        S::Rank,
    );
    let floor = 4 * np1 as u128 + n as u128 + 16 * cr.devices as u128;
    if be {
        d.admit::<4, 1>(&m, [0, 1, 2, 3], [np1, np1, n, np1], floor, cancel)?;
    } else {
        d.admit::<4, 0>(&m, [0, 1, 2, 3], [np1, np1, n, np1], floor, cancel)?;
    }
    for r in 0..4 {
        d.allocate(&m, r, cancel)?;
    }
    let [parent, ranks, upper, anchor, ..] = &mut d.slots;
    let (parent, ranks, upper, anchor) = (parent.u64(), ranks.u8(), upper.f64(), anchor.u8());
    init(&mut m, parent, np1 as usize, 0, false)?;
    init(&mut m, ranks, np1 as usize, 0, false)?;
    init(&mut m, upper, n as usize, 0., false)?;
    init(&mut m, anchor, np1 as usize, 0, false)?;
    rank(&mut m, a, source, a0, parent, ranks, upper, anchor)?;
    for r in [0, 1, 3] {
        d.release(&m, r, cancel)?;
    }
    m.stage = S::Normalize;
    d.stage = S::Normalize;
    let scale = d.slots[2].f64();
    init(&mut m, scale, n as usize, 0., true)?;
    for col in 0..n as usize {
        m.pay(Some(col as u64), 1)?;
        for slot in a.col_ptr()[col] as usize..a.col_ptr()[col + 1] as usize {
            m.pay(Some(slot as u64), 1)?;
            let row = a.row_idx()[slot] as usize;
            scale[row] = scale[row].max(a.values()[slot].abs());
        }
    }
    for row in 0..n as usize {
        m.pay(Some(row as u64), 1)?;
        if scale[row] == 0. {
            return Err(m.phys(
                F::Invariant,
                Some(row as u64),
                "P_MNA certified unique row has no coefficient".into(),
            ));
        }
    }
    if be {
        d.admit::<1, 1>(&m, [4], [nnz], nnz as u128, cancel)?;
        d.allocate(&m, 4, cancel)?;
    } else {
        d.admit::<2, 2>(&m, [4, 5], [nnz, n], nnz as u128 + n as u128, cancel)?;
        d.allocate(&m, 4, cancel)?;
        d.allocate(&m, 5, cancel)?;
    }
    let [_, _, scale, _, values, normal_rhs] = &mut d.slots;
    let scale = scale.f64();
    let values = values.f64();
    for slot in 0..nnz as usize {
        m.pay(Some(slot as u64), 1)?;
        let row = a.row_idx()[slot];
        values.push(normalize_word(
            &m,
            a.values()[slot],
            scale[row as usize],
            false,
            row,
        )?);
    }
    if let Some(rhs) = rhs {
        let b = normal_rhs.f64();
        for row in 0..n as usize {
            m.pay(Some(row as u64), 1)?;
            b.push(normalize_word(
                &m,
                rhs.as_slice()[row],
                scale[row],
                true,
                row as u64,
            )?);
        }
    }
    let work = m.seal()?;
    if !be {
        d.release(&m, 2, cancel)?;
    }
    let roles = if be { [2, 4] } else { [4, 5] };
    let (pins, normalized_owner_ids) =
        d.commit_pair(&m, roles, NativeRlcCommitGroupV1::Normalize, cancel)?;
    let receipt = NativeRlcRankNormalizeReceiptV1 {
        lengths: d.lengths,
        requested_bytes: d.requested,
        actual_capacity_bytes: d.actual,
        work,
        normalized_owner_ids,
    };
    Ok((pins, receipt))
}
fn validate_csc<'a>(
    job: &'a JobBudgetV1,
    validation: (P, bool),
    n: u64,
    ptr: &'a PinnedU64V1<'_>,
    rows: &'a PinnedU64V1<'_>,
    values: &'a PinnedF64V1<'_>,
    cancel: &AtomicBool,
) -> A<(CanonicalCscViewV1<'a>, u128)> {
    let (phase, normal) = validation;
    job.validate_csc_accounted(CscShapeV1 { rows: n, cols: n }, ptr, rows, values, cancel)
        .map_err(|error| ErrV::Csc {
            phase,
            normalized: normal,
            error,
        })
}
fn make_rhs<'j>(
    job: &'j JobBudgetV1,
    plan: &NativeRlcStepPlanV1<'_>,
    phase: P,
    interval: NativeInterval<'_, '_>,
    cancel: &AtomicBool,
) -> A<([PinnedF64V1<'j>; 2], NativeRlcRhsReceiptV1)> {
    let mut m = Meter::new(job, cancel, phase, S::Rhs);
    observe_history(phase, S::Rhs, interval.history);
    let src = plan.source.view(interval.evaluation);
    let n = src.unknown;
    let mut d = Draft::new(job, &RHS, &RHS_ROLES, Group::Rhs, phase, S::Rhs);
    d.admit::<2, 0>(
        &m,
        [0, 1],
        [n, n],
        2 * n as u128 + u128::from(src.tariff()) * plan.source.receipt.devices as u128,
        cancel,
    )?;
    d.allocate(&m, 0, cancel)?;
    d.allocate(&m, 1, cancel)?;
    let [r, z, ..] = &mut d.slots;
    let (r, z) = (r.stamp(), z.f64());
    resize_residual(&mut m, r, &src, false)?;
    init(&mut m, z, n as usize, 0., false)?;
    traverse(
        &mut m,
        &src,
        z,
        r,
        &mut NullSink {
            n: n as usize,
            one: Stamp::default(),
        },
    )?;
    let tol = 64. * f64::EPSILON;
    for i in 0..n as usize {
        m.pay(Some(i as u64), 1)?;
        r[i].finalize_residual()
            .map_err(|message| m.phys(F::AssemblyUncertainty, Some(i as u64), message))?;
        if r[i].error > tol * r[i].value.abs() {
            return Err(m.phys(
                F::AssemblyUncertainty,
                Some(i as u64),
                "P_MNA unresolved RHS cancellation".into(),
            ));
        }
    }
    d.release(&m, 1, cancel)?;
    d.admit::<2, 2>(&m, [2, 3], [n, n], 2 * n as u128, cancel)?;
    d.allocate(&m, 2, cancel)?;
    d.allocate(&m, 3, cancel)?;
    let [r, _, b, normal] = &mut d.slots;
    let (r, b, normal) = (r.stamp(), b.f64(), normal.f64());
    for i in 0..n as usize {
        m.pay(Some(i as u64), 1)?;
        b.push(-r[i].value);
    }
    for i in 0..n as usize {
        m.pay(Some(i as u64), 1)?;
        normal.push(normalize_word(
            &m,
            b[i],
            plan.row_scale().as_slice()[i],
            true,
            i as u64,
        )?);
    }
    let work = m.seal()?;
    d.release(&m, 0, cancel)?;
    let (pins, owner_ids) = d.commit_pair(&m, [2, 3], NativeRlcCommitGroupV1::Rhs, cancel)?;
    let (history_owner_ids, distinct_history_bytes) = interval.history.owner_info();
    Ok((
        pins,
        NativeRlcRhsReceiptV1 {
            lengths: d.lengths,
            requested_bytes: d.requested,
            actual_capacity_bytes: d.actual.map(|x| x.unwrap()),
            owner_ids,
            work,
            history_owner_ids,
            distinct_history_bytes,
        },
    ))
}

// Fixed scalar outward arithmetic for physical guards only. It never solves
// equations or allocates a numeric owner.
const REL: f64 = 64. * f64::EPSILON;
type Math<T> = Result<T, (F, String)>;
fn math_err(code: F, label: &str) -> (F, String) {
    (code, format!("P_NUMERIC native RLC {label}"))
}
fn finite_guard(v: f64, code: F, label: &str) -> Math<f64> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(math_err(code, label))
    }
}
fn energy_mul(a: f64, b: f64, label: &str) -> Math<f64> {
    let q = finite_guard(a * b, F::EnergyOverflow, label)?;
    if q == 0. && a != 0. && b != 0. {
        return Err(math_err(F::EnergyErasure, label));
    }
    Ok(q)
}
fn upward(a: f64, b: f64, code: F, label: &str) -> Math<f64> {
    finite_guard(upper_stamp_sum(a, b), code, label)
}
fn upper_product(a: f64, b: f64, code: F, label: &str) -> Math<f64> {
    if a == 0. || b == 0. {
        return Ok(0.);
    }
    let q = finite_guard(a * b, code, label)?;
    // Outward bound, not a clamped physical result.
    finite_guard(q.next_up(), code, label)
}
#[derive(Clone, Copy)]
struct Interval {
    lo: f64,
    hi: f64,
}
impl Interval {
    fn point(x: f64) -> Self {
        Self { lo: x, hi: x }
    }
    fn zero(self) -> bool {
        self.lo == 0. && self.hi == 0.
    }
    fn exact(self) -> bool {
        self.lo == self.hi
    }
    fn outward(lo: f64, hi: f64, code: F) -> Math<Self> {
        Ok(Self {
            lo: finite_guard(
                finite_guard(lo, code, "interval lower")?.next_down(),
                code,
                "interval lower bound",
            )?,
            hi: finite_guard(
                finite_guard(hi, code, "interval upper")?.next_up(),
                code,
                "interval upper bound",
            )?,
        })
    }
    fn plus(self, r: Self, code: F) -> Math<Self> {
        if self.zero() {
            return Ok(r);
        }
        if r.zero() {
            return Ok(self);
        }
        // Exact represented point addition needs no synthetic interval
        // expansion. The existing FastTwoSum proof includes subnormals;
        // any unproved sum retains its original outward enclosure.
        if self.exact()
            && r.exact()
            && let Some(q) = super::context_gmres::exact_subtract(self.lo, -r.lo)
        {
            return Ok(Self::point(q));
        }
        Self::outward(self.lo + r.lo, self.hi + r.hi, code)
    }
    fn minus(self, r: Self, code: F) -> Math<Self> {
        self.plus(
            Self {
                lo: -r.hi,
                hi: -r.lo,
            },
            code,
        )
    }
    fn times(self, r: Self, code: F) -> Math<Self> {
        if self.zero() || r.zero() {
            return Ok(Self::point(0.));
        }
        // Exact represented point products have finite point enclosures,
        // including MAX*1. A nonzero product rounded to zero does not
        // satisfy this dyadic equality and receives the original bounds.
        if self.exact() && r.exact() {
            let q = finite_guard(self.lo * r.lo, code, "interval product")?;
            if super::context_gmres::exact_product_equal(self.lo, r.lo, q) {
                return Ok(Self::point(q));
            }
        }
        let x = [
            self.lo * r.lo,
            self.lo * r.hi,
            self.hi * r.lo,
            self.hi * r.hi,
        ];
        for q in x {
            finite_guard(q, code, "interval product")?;
        }
        let lo = x.into_iter().fold(f64::INFINITY, f64::min);
        let hi = x.into_iter().fold(f64::NEG_INFINITY, f64::max);
        Self::outward(lo, hi, code)
    }
    fn abs_upper(self) -> f64 {
        self.lo.abs().max(self.hi.abs())
    }
    fn error(self, central: f64, code: F) -> Math<f64> {
        self.minus(Self::point(central), code).map(Self::abs_upper)
    }
}
// Exact raw four-term voltage-history sum on the binary64 minsub grid.
// This is a bounded proof optimization, not an alternative numerical
// solver: failure to align the exact terms leaves the old safe enclosure.
fn exact_voltage_delta_enclosure(words: [f64; 4]) -> Option<Interval> {
    let mut base = usize::MAX;
    for word in words {
        if !word.is_finite() {
            return None;
        }
        let (_, m, e) = crate::dyadic::parts(word);
        if m != 0 {
            base = base.min(e + m.trailing_zeros() as usize);
        }
    }
    if base == usize::MAX {
        return Some(Interval::point(0.));
    }
    let mut total = 0_i128;
    for word in words {
        let (negative, m, e) = crate::dyadic::parts(word);
        if m == 0 {
            continue;
        }
        let tz = m.trailing_zeros() as usize;
        let shift = e + tz - base;
        // checked_shl only tests the shift count; the multiplier must be
        // a positive i128 and the product/addition independently checked.
        if shift > 126 {
            return None;
        }
        let term = i128::from(m >> tz).checked_mul(1_i128 << shift)?;
        let signed = if negative { term.checked_neg()? } else { term };
        total = total.checked_add(signed)?;
    }
    if total == 0 {
        return Some(Interval::point(0.));
    }
    let magnitude = total.unsigned_abs();
    let bits = 128 - magnitude.leading_zeros() as usize;
    let drop = bits.saturating_sub(53);
    let mantissa = (magnitude >> drop) as u64;
    let sticky = magnitude != (u128::from(mantissa) << drop);
    // Exact word construction. mantissa<=2^53 inclusive (carry at upper
    // endpoint); shift is in units of 2^-1074, not a floating scale factor.
    fn positive_grid_word(mut mantissa: u64, mut shift: usize) -> Option<f64> {
        if mantissa == 0 {
            return Some(0.);
        }
        if mantissa == (1_u64 << 53) {
            mantissa >>= 1;
            shift = shift.checked_add(1)?;
        }
        let high = (63 - mantissa.leading_zeros()) as usize;
        let top = high.checked_add(shift)?;
        if top < 52 {
            return Some(f64::from_bits(mantissa << shift));
        }
        let exponent = top - 51;
        if exponent > 2046 {
            return None;
        }
        let significand = mantissa << (52 - high);
        Some(f64::from_bits(
            ((exponent as u64) << 52) | (significand & ((1_u64 << 52) - 1)),
        ))
    }
    let shift = base.checked_add(drop)?;
    let lower = positive_grid_word(mantissa, shift)?;
    let upper = positive_grid_word(mantissa + u64::from(sticky), shift)?;
    Some(if total < 0 {
        Interval {
            lo: -upper,
            hi: -lower,
        }
    } else {
        Interval {
            lo: lower,
            hi: upper,
        }
    })
}
fn tighten_voltage_delta(old: Interval, words: [f64; 4]) -> Math<Interval> {
    if old.exact() {
        return Ok(old);
    }
    let Some(tight) = exact_voltage_delta_enclosure(words) else {
        return Ok(old);
    };
    let lo = old.lo.max(tight.lo);
    let hi = old.hi.min(tight.hi);
    if lo > hi {
        return Err(math_err(
            F::Invariant,
            "raw voltage delta enclosure conflict",
        ));
    }
    Ok(Interval { lo, hi })
}

fn interval_voltage(x: &[f64], p: usize, q: usize, ground: usize, code: F) -> Math<Interval> {
    let v = |k| if k == ground { 0. } else { x[k] };
    Interval::point(v(p)).minus(Interval::point(v(q)), code)
}
fn actual_voltage(x: &[f64], p: usize, q: usize, ground: usize, code: F) -> Math<f64> {
    let v = |k| if k == ground { 0. } else { x[k] };
    finite_guard(v(p) - v(q), code, "voltage difference")
}
fn add_stamp(a: &mut Stamp, b: f64, code: F, label: &str) -> Math<()> {
    stamp_sum(a, b, label).map_err(|msg| (code, msg))
}
fn stamp_bound(a: Stamp, code: F) -> Math<f64> {
    upward(a.value.abs(), a.error, code, "sum bound")
}
fn guard_relative(upper: f64, scale: f64, code: F, label: &str) -> Math<f64> {
    guard_relative_capture(upper, scale, code, label, |_| {})
}
fn guard_relative_capture(
    upper: f64,
    scale: f64,
    code: F,
    label: &str,
    capture: impl FnOnce(f64),
) -> Math<f64> {
    if scale == 0. {
        if upper == 0. {
            return Ok(0.);
        }
        return Err(math_err(code, label));
    }
    let threshold = REL * scale;
    if upper > threshold {
        if scale.is_finite() && scale > 0. {
            capture(threshold);
        }
        return Err(math_err(code, label));
    }
    finite_guard(upper / scale, code, label)
}
#[derive(Default)]
struct Powers {
    source: Stamp,
    resistor: Stamp,
    capacitor: Stamp,
    inductor: Stamp,
    capacitor_e: Stamp,
    inductor_e: Stamp,
    scale: f64,
}
#[derive(Default)]
struct Energies {
    source: Stamp,
    resistor: Stamp,
    capacitor_change: Stamp,
    inductor_change: Stamp,
    capacitor_damping: Stamp,
    inductor_damping: Stamp,
    allow: f64,
    maximum_defect: f64,
}
#[derive(Default)]
struct DiodePhysical {
    count: u64,
    power: Stamp,
    work: Stamp,
}
// At most seven members per group, borrowed in a single bounded stack
// array. No extra numeric owner, and no read of category centers occurs
// before all compensated totals have been finalized.
fn power_categories<'a>(
    powers: &'a mut Powers,
    diode: &'a mut DiodePhysical,
) -> [&'a mut Stamp; 7] {
    [
        &mut powers.source,
        &mut powers.resistor,
        &mut powers.capacitor,
        &mut powers.inductor,
        &mut powers.capacitor_e,
        &mut powers.inductor_e,
        &mut diode.power,
    ]
}
fn energy_categories<'a>(
    energies: &'a mut Energies,
    diode: &'a mut DiodePhysical,
) -> [&'a mut Stamp; 7] {
    [
        &mut energies.source,
        &mut energies.resistor,
        &mut energies.capacitor_change,
        &mut energies.inductor_change,
        &mut energies.capacitor_damping,
        &mut energies.inductor_damping,
        &mut diode.work,
    ]
}
fn g_categories(g: &mut GEnergy) -> [&mut Stamp; 4] {
    [
        &mut g.capacitor_change,
        &mut g.inductor_change,
        &mut g.capacitor_dissipation,
        &mut g.inductor_dissipation,
    ]
}
fn begin_compensated_categories(
    powers: &mut Powers,
    energies: &mut Energies,
    diode: &mut DiodePhysical,
    g: &mut Option<GEnergy>,
) {
    for stamp in power_categories(powers, diode) {
        *stamp = Stamp::physical_category_total();
    }
    for stamp in energy_categories(energies, diode) {
        *stamp = Stamp::physical_category_total();
    }
    if let Some(g) = g {
        for stamp in g_categories(g) {
            *stamp = Stamp::physical_category_total();
        }
    }
}
fn finish_compensated_categories(
    powers: &mut Powers,
    energies: &mut Energies,
    diode: &mut DiodePhysical,
    g: &mut Option<GEnergy>,
) -> Math<()> {
    for stamp in power_categories(powers, diode) {
        stamp
            .finalize_physical_category_total()
            .map_err(|msg| (F::Power, msg))?;
    }
    for stamp in energy_categories(energies, diode) {
        stamp
            .finalize_physical_category_total()
            .map_err(|msg| (F::EnergyOverflow, msg))?;
    }
    if let Some(g) = g {
        for stamp in g_categories(g) {
            stamp
                .finalize_physical_category_total()
                .map_err(|msg| (F::EnergyOverflow, msg))?;
        }
    }
    Ok(())
}
fn categories_balance(source: Stamp, absorbed: &[Stamp], code: F) -> Math<(f64, f64)> {
    let mut total = Stamp::default();
    add_stamp(&mut total, source.value, code, "balance source")?;
    let mut loss = source.error;
    for a in absorbed {
        add_stamp(&mut total, -a.value, code, "balance absorbed")?;
        loss = upward(loss, a.error, code, "category addition loss")?;
    }
    Ok((
        total.value,
        upward(stamp_bound(total, code)?, loss, code, "balance loss")?,
    ))
}
#[derive(Clone, Copy)]
struct StorageStep {
    change: f64,
    damping: f64,
    defect: f64,
    allowance: f64,
}
#[allow(clippy::too_many_arguments)]
fn storage_energy(
    y: f64,
    old: f64,
    yi: Interval,
    oldi: Interval,
    delta_i: Interval,
    z: f64,
    zi: Interval,
    mass: f64,
    h: f64,
    a0: f64,
    power: f64,
    delta_h: f64,
    local_scale: f64,
) -> Math<StorageStep> {
    let code = F::EnergyOverflow;
    let delta = finite_guard(y - old, code, "storage delta")?;
    let sum = finite_guard(y + old, code, "storage sum")?;
    let half = energy_mul(0.5, mass, "storage mass half")?;
    let change = energy_mul(
        half,
        energy_mul(delta, sum, "storage factored change")?,
        "storage change",
    )?;
    let damping = energy_mul(
        half,
        energy_mul(delta, delta, "storage squared delta")?,
        "storage damping",
    )?;
    let work = energy_mul(h, power, "storage branch work")?;
    let hi = Interval::point(0.5).times(Interval::point(mass), code)?;
    let change_i = hi.times(delta_i.times(yi.plus(oldi, code)?, code)?, code)?;
    let damping_i = hi.times(delta_i.times(delta_i, code)?, code)?;
    let work_i = Interval::point(h).times(yi.times(zi, code)?, code)?;
    let t = Interval::point(mass)
        .times(yi, code)?
        .times(delta_i, code)?
        .abs_upper();
    let alpha = upper_product(delta_h, t, code, "reciprocal mismatch allowance")?;
    let mut scale = upward(work.abs(), change.abs(), code, "local energy scale")?;
    scale = upward(scale, damping, code, "local energy scale")?;
    scale = upward(
        scale,
        upper_product(
            upper_product(h, yi.abs_upper(), code, "local energy scale")?,
            local_scale,
            code,
            "local energy scale",
        )?,
        code,
        "local energy scale",
    )?;
    let mut primitive = upward(
        work_i.error(work, code)?,
        change_i.error(change, code)?,
        code,
        "primitive energy bound",
    )?;
    primitive = upward(
        primitive,
        damping_i.error(damping, code)?,
        code,
        "primitive energy bound",
    )?;
    let mut defect = Stamp::default();
    add_stamp(&mut defect, work, code, "energy identity")?;
    add_stamp(&mut defect, -change, code, "energy identity")?;
    add_stamp(&mut defect, -damping, code, "energy identity")?;
    let allowance = upward(
        upward(
            upper_product(REL, scale, code, "local energy tolerance")?,
            alpha,
            code,
            "local energy allowance",
        )?,
        primitive,
        code,
        "local energy allowance",
    )?;
    let defect_upper = stamp_bound(defect, code)?;
    if (scale == 0. && defect_upper != 0.) || defect_upper > allowance {
        return Err(math_err(F::EnergyIdentity, "local storage energy identity"));
    }
    let _ = (z, a0);
    Ok(StorageStep {
        change,
        damping,
        defect: defect_upper,
        allowance,
    })
}
#[derive(Clone, Copy)]
struct NativeInterval<'a, 'j> {
    h: f64,
    evaluation: ResidualEvaluation<'a>,
    history: NativeRlcHistoryV1<'a, 'j>,
}
#[derive(Clone, Copy)]
enum NativeAuditView<'a, 'j> {
    Initial(ResidualEvaluation<'a>),
    Interval(NativeInterval<'a, 'j>),
}

#[derive(Default)]
struct GEnergy {
    capacitor_change: Stamp,
    inductor_change: Stamp,
    capacitor_dissipation: Stamp,
    inductor_dissipation: Stamp,
    maximum_defect: f64,
}
struct FixedGStep {
    g_change: f64,
    g_dissipation: f64,
    g_defect: f64,
}
struct Bdf2StorageStep {
    common: StorageStep,
    fixed_g: Option<FixedGStep>,
}
/// Independent interval/central audit; this never calls the shared stamp's
/// compensated storage-rate output and never defines defect from measured power.
#[allow(clippy::too_many_arguments)]
fn bdf2_storage_energy(
    y: f64,
    old: f64,
    older: f64,
    yi: Interval,
    oldi: Interval,
    olderi: Interval,
    dni: Interval,
    dpi: Interval,
    zi: Interval,
    mass: f64,
    h: f64,
    c: ImplicitDiscretization,
    power: f64,
    local_scale: f64,
    fixed_grid: bool,
) -> Math<Bdf2StorageStep> {
    let code = F::EnergyOverflow;
    let dn = finite_guard(y - old, code, "BDF2 storage delta")?;
    let dp = finite_guard(old - older, code, "BDF2 previous delta")?;
    let (change, predicted, predicted_i, signed, allowance, defect) = {
        let half = energy_mul(0.5, mass, "BDF2 storage mass half")?;
        let change = energy_mul(
            half,
            energy_mul(
                dn,
                finite_guard(y + old, code, "BDF2 storage sum")?,
                "BDF2 factored change",
            )?,
            "BDF2 physical change",
        )?;
        let hi = Interval::point(0.5).times(Interval::point(mass), code)?;
        let change_i = hi.times(dni.times(yi.plus(oldi, code)?, code)?, code)?;
        let rate = energy_mul(
            c.inv_h,
            finite_guard(
                energy_mul(c.an, dn, "BDF2 new difference")?
                    + energy_mul(c.ap, dp, "BDF2 previous difference")?,
                code,
                "BDF2 derivative sum",
            )?,
            "BDF2 rate",
        )?;
        let predicted = energy_mul(
            energy_mul(
                h,
                energy_mul(mass, y, "BDF2 mass state")?,
                "BDF2 interval mass state",
            )?,
            rate,
            "BDF2 predicted work",
        )?;
        let rate_i = Interval::point(c.inv_h).times(
            Interval::point(c.an)
                .times(dni, code)?
                .plus(Interval::point(c.ap).times(dpi, code)?, code)?,
            code,
        )?;
        let predicted_i = Interval::point(h)
            .times(Interval::point(mass).times(yi, code)?, code)?
            .times(rate_i, code)?;
        let actual = energy_mul(h, power, "BDF2 measured work")?;
        let actual_i = Interval::point(h).times(yi.times(zi, code)?, code)?;
        let signed = finite_guard(
            predicted - change,
            code,
            "BDF2 signed discretization defect",
        )?;
        let signed_i = predicted_i.minus(change_i, code)?;
        let mut scale = 0.;
        for v in [actual, predicted, change, signed] {
            scale = upward(scale, v.abs(), code, "BDF2 local energy scale")?;
        }
        scale = upward(
            scale,
            upper_product(
                upper_product(h, yi.abs_upper(), code, "BDF2 local energy scale")?,
                local_scale,
                code,
                "BDF2 local energy scale",
            )?,
            code,
            "BDF2 local energy scale",
        )?;
        let mut primitive = 0.;
        for (v, i) in [
            (actual, actual_i),
            (predicted, predicted_i),
            (change, change_i),
            (signed, signed_i),
        ] {
            primitive = upward(
                primitive,
                i.error(v, code)?,
                code,
                "BDF2 primitive energy bound",
            )?;
        }
        let allowance = upward(
            upper_product(REL, scale, code, "BDF2 energy tolerance")?,
            primitive,
            code,
            "BDF2 energy allowance",
        )?;
        let mut mismatch = Stamp::default();
        add_stamp(&mut mismatch, actual, code, "BDF2 measured work identity")?;
        add_stamp(
            &mut mismatch,
            -predicted,
            code,
            "BDF2 measured work identity",
        )?;
        let defect = stamp_bound(mismatch, code)?;
        if (scale == 0. && defect != 0.) || defect > allowance {
            return Err(math_err(F::EnergyIdentity, "BDF2 measured storage work"));
        }
        (change, predicted, predicted_i, signed, allowance, defect)
    };
    let common = StorageStep {
        change,
        damping: signed,
        defect,
        allowance,
    };
    // Unequal raw accepted intervals have the same independently predicted
    // signed physical-energy defect, but not the fixed-grid G certificate.
    if !fixed_grid {
        return Ok(Bdf2StorageStep {
            common,
            fixed_g: None,
        });
    }
    // Fixed-grid G identity from independent history primitives.
    let gm = energy_mul(0.25, mass, "BDF2 G mass")?;
    let state_g = |a: f64, b: f64| -> Math<f64> {
        let t = finite_guard(
            energy_mul(2., a, "BDF2 doubled G state")? - b,
            code,
            "BDF2 G history combination",
        )?;
        energy_mul(
            gm,
            finite_guard(
                energy_mul(a, a, "BDF2 squared G state")?
                    + energy_mul(t, t, "BDF2 squared G history")?,
                code,
                "BDF2 G sum",
            )?,
            "BDF2 G energy",
        )
    };
    let gmi = Interval::point(0.25).times(Interval::point(mass), code)?;
    let state_gi = |a: Interval, b: Interval| -> Math<Interval> {
        let t = Interval::point(2.).times(a, code)?.minus(b, code)?;
        gmi.times(a.times(a, code)?.plus(t.times(t, code)?, code)?, code)
    };
    let gc = finite_guard(
        state_g(y, old)? - state_g(old, older)?,
        code,
        "BDF2 G change",
    )?;
    let gci = state_gi(yi, oldi)?.minus(state_gi(oldi, olderi)?, code)?;
    let dd = finite_guard(dn - dp, code, "BDF2 second difference")?;
    let gd = energy_mul(
        gm,
        energy_mul(dd, dd, "BDF2 squared second difference")?,
        "BDF2 G dissipation",
    )?;
    let ddi = dni.minus(dpi, code)?;
    let gdi = gmi.times(ddi.times(ddi, code)?, code)?;
    let rho = energy_mul(h, c.inv_h, "BDF2 represented reciprocal")?;
    let gw = energy_mul(
        rho,
        finite_guard(gc + gd, code, "BDF2 G total")?,
        "BDF2 G work",
    )?;
    let gwi = Interval::point(h)
        .times(Interval::point(c.inv_h), code)?
        .times(gci.plus(gdi, code)?, code)?;
    let mut gs = 0.;
    for v in [predicted, gw, gc, gd] {
        gs = upward(gs, v.abs(), code, "BDF2 G scale")?;
    }
    let mut gp = 0.;
    for (v, i) in [(predicted, predicted_i), (gw, gwi), (gc, gci), (gd, gdi)] {
        gp = upward(gp, i.error(v, code)?, code, "BDF2 G primitive bound")?;
    }
    let ga = upward(
        upper_product(REL, gs, code, "BDF2 G tolerance")?,
        gp,
        code,
        "BDF2 G allowance",
    )?;
    let mut ge = Stamp::default();
    add_stamp(&mut ge, predicted, code, "BDF2 G identity")?;
    add_stamp(&mut ge, -gw, code, "BDF2 G identity")?;
    let g_defect = stamp_bound(ge, code)?;
    if gd < 0. || (gs == 0. && g_defect != 0.) || g_defect > ga {
        return Err(math_err(
            F::EnergyIdentity,
            "BDF2 fixed-grid G energy identity",
        ));
    }
    Ok(Bdf2StorageStep {
        common,
        fixed_g: Some(FixedGStep {
            g_change: gc,
            g_dissipation: gd,
            g_defect,
        }),
    })
}

struct StorageLawWitness {
    oldy: f64,
    oldi: Interval,
    delta_i: Interval,
    older_data: Option<(f64, Interval, Interval)>,
    signed: Interval,
    local_scale: f64,
}
#[allow(clippy::too_many_arguments)]
fn storage_law_witness<M: PhysicalFaultMapper>(
    m: &M,
    idx: Option<u64>,
    kind: u64,
    f: usize,
    t: usize,
    p: usize,
    branch: usize,
    x: &[f64],
    y: f64,
    yi: Interval,
    zi: Interval,
    parameter: f64,
    c: ImplicitDiscretization,
    old: &[f64],
    older: Option<&[f64]>,
) -> Result<StorageLawWitness, M::Error> {
    macro_rules! math {
        ($expr:expr,$index:expr) => {
            $expr.map_err(|(code, message)| m.phys(code, $index, message))?
        };
    }
    let oldy = if kind == 4 {
        math!(actual_voltage(old, f, t, p, F::StorageLaw), idx)
    } else {
        old[branch]
    };
    let oldi = if kind == 4 {
        math!(interval_voltage(old, f, t, p, F::StorageLaw), idx)
    } else {
        Interval::point(oldy)
    };
    let v = |x: &[f64], k: usize| if k == p { 0. } else { x[k] };
    let same = if kind == 4 {
        v(x, f) == v(old, f) && v(x, t) == v(old, t)
    } else {
        y == oldy
    };
    let delta_i = if same {
        Interval::point(0.)
    } else {
        let old_bound = math!(yi.minus(oldi, F::StorageLaw), idx);
        if kind == 4 {
            math!(
                tighten_voltage_delta(old_bound, [v(x, f), -v(x, t), -v(old, f), v(old, t)]),
                idx
            )
        } else {
            old_bound
        }
    };
    let (older_data, law) = if let Some(older) = older {
        let old2 = if kind == 4 {
            math!(actual_voltage(older, f, t, p, F::StorageLaw), idx)
        } else {
            older[branch]
        };
        let old2i = if kind == 4 {
            math!(interval_voltage(older, f, t, p, F::StorageLaw), idx)
        } else {
            Interval::point(old2)
        };
        let same = if kind == 4 {
            v(old, f) == v(older, f) && v(old, t) == v(older, t)
        } else {
            oldy == old2
        };
        let dpi = if same {
            Interval::point(0.)
        } else {
            let old_bound = math!(oldi.minus(old2i, F::StorageLaw), idx);
            if kind == 4 {
                math!(
                    tighten_voltage_delta(
                        old_bound,
                        [v(old, f), -v(old, t), -v(older, f), v(older, t)]
                    ),
                    idx
                )
            } else {
                old_bound
            }
        };
        let law = if delta_i.zero() && dpi.zero() {
            // As for BE, the actual shared stamp and rank
            // checked the leading coefficient before this audit.
            Interval::point(0.)
        } else {
            math!(
                Interval::point(parameter)
                    .times(Interval::point(c.inv_h), F::StorageLaw)
                    .and_then(|v| v.times(
                        Interval::point(c.an).times(delta_i, F::StorageLaw)?.plus(
                            Interval::point(c.ap).times(dpi, F::StorageLaw)?,
                            F::StorageLaw
                        )?,
                        F::StorageLaw
                    )),
                idx
            )
        };
        (Some((old2, old2i, dpi)), law)
    } else {
        // The actual shared stamp above and represented rank
        // gate already required the physical coefficient.
        // A proved identical storage history has zero law;
        // no irrelevant outward coefficient can turn it into
        // nonzero or overflow the interval representation.
        let law = if delta_i.zero() {
            Interval::point(0.)
        } else {
            math!(
                Interval::point(parameter)
                    .times(Interval::point(c.a0), F::StorageLaw)
                    .and_then(|v| v.times(delta_i, F::StorageLaw)),
                idx
            )
        };
        (None, law)
    };
    let signed = math!(zi.minus(law, F::StorageLaw), idx);
    let local_scale = math!(
        upward(
            zi.abs_upper(),
            law.abs_upper(),
            F::StorageLaw,
            "storage local scale"
        ),
        idx
    );

    Ok(StorageLawWitness {
        oldy,
        oldi,
        delta_i,
        older_data,
        signed,
        local_scale,
    })
}
#[allow(clippy::too_many_arguments)]
fn accumulate_measured_kcl<M: PhysicalFaultMapper>(
    m: &M,
    idx: Option<u64>,
    f: usize,
    t: usize,
    p: usize,
    current: f64,
    kcl: &mut [Stamp],
    kcl_scale: &mut [f64],
) -> Result<(), M::Error> {
    macro_rules! math {
        ($expr:expr,$index:expr) => {
            $expr.map_err(|(code, message)| m.phys(code, $index, message))?
        };
    }
    for (node, sign) in [(f, 1.), (t, -1.)] {
        if node != p {
            math!(
                add_stamp(&mut kcl[node], sign * current, F::Kcl, "measured KCL"),
                idx
            );
            kcl_scale[node] = math!(
                upward(kcl_scale[node], current.abs(), F::Kcl, "measured KCL scale"),
                idx
            );
        }
    }

    Ok(())
}
fn original_scale_scan(
    m: &mut Meter<'_, '_>,
    a: &CanonicalCscViewV1<'_>,
    x: &[f64],
    scale: &mut [f64],
) -> A<()> {
    let n = x.len();
    macro_rules! math {
        ($expr:expr,$index:expr) => {
            $expr.map_err(|(code, message)| m.phys(code, $index, message))?
        };
    }
    for col in 0..n {
        m.pay(Some(col as u64), 1)?;
        for slot in a.col_ptr()[col] as usize..a.col_ptr()[col + 1] as usize {
            m.pay(Some(slot as u64), 1)?;
            let row = a.row_idx()[slot] as usize;
            let idx = Some(row as u64);
            let term = math!(
                upper_product(
                    a.values()[slot].abs(),
                    x[col].abs(),
                    F::OriginalResidual,
                    "row scale product"
                ),
                idx
            );
            scale[row] = math!(
                upward(scale[row], term, F::OriginalResidual, "row scale"),
                idx
            );
        }
    }

    Ok(())
}
fn finalize_original_row(
    m: &Meter<'_, '_>,
    idx: Option<u64>,
    res: &mut Stamp,
    scale: &mut f64,
    b: f64,
) -> A<f64> {
    res.finalize_residual()
        .map_err(|message| m.phys(F::AssemblyUncertainty, idx, message))?;
    *scale = upward(*scale, b.abs(), F::OriginalResidual, "row RHS scale")
        .map_err(|(c, s)| m.phys(c, idx, s))?;
    stamp_bound(*res, F::OriginalResidual).map_err(|(c, s)| m.phys(c, idx, s))
}

trait PhysicalFaultMapper {
    type Error;
    const CAPTURE_STORAGE_VIOLATION: bool = false;
    fn phys(&self, code: F, index: Option<u64>, message: String) -> Self::Error;
    fn observe_storage_violation(&self, _witness: NativeMnaStorageLawViolationV1) {}
}
impl PhysicalFaultMapper for Meter<'_, '_> {
    type Error = ErrV;
    fn phys(&self, code: F, index: Option<u64>, message: String) -> Self::Error {
        Meter::phys(self, code, index, message)
    }
}
fn physical_reciprocal_bound(h: f64, c: ImplicitDiscretization) -> Math<f64> {
    Interval::point(h)
        .times(Interval::point(c.inv_h), F::EnergyOverflow)
        .and_then(|v| v.minus(Interval::point(1.), F::EnergyOverflow))
        .map(Interval::abs_upper)
}
type PhysicalHistory<'a> = (f64, ImplicitDiscretization, &'a [f64], Option<&'a [f64]>);
#[derive(Clone, Copy)]
enum PhysicalPhase<'a> {
    Initial,
    Event(&'a [f64]),
    Interval(PhysicalHistory<'a>),
}

// The ordinary/legacy route constructs no sense pair or controlled call.
trait PhysicalSense {
    const CONTROLLED: bool;
    fn pair(self) -> [usize; 2]
    where
        Self: Sized,
    {
        unreachable!("non-voltage-controlled physical lane has no sense pair")
    }
    fn branch(self) -> usize
    where
        Self: Sized,
    {
        unreachable!("non-current-controlled physical lane has no branch sense")
    }
}
#[derive(Clone, Copy)]
struct NoSense;
impl PhysicalSense for NoSense {
    const CONTROLLED: bool = false;
    fn pair(self) -> [usize; 2] {
        unreachable!("ordinary physical lane has no sense pair")
    }
}
#[derive(Clone, Copy)]
struct ControlledSense([usize; 2]);
impl PhysicalSense for ControlledSense {
    const CONTROLLED: bool = true;
    fn pair(self) -> [usize; 2] {
        self.0
    }
}
#[derive(Clone, Copy)]
struct BranchSense(usize);
impl PhysicalSense for BranchSense {
    const CONTROLLED: bool = true;
    fn branch(self) -> usize {
        self.0
    }
}
const _: () = assert!(size_of::<NoSense>() == 0);
const CONTROLLED_READING_COST: u64 = 16;
const VCVS_READING_COST: u64 = 64;
const CCCS_READING_COST: u64 = 32;
const CCVS_READING_COST: u64 = 64;
const DIODE_PHYSICAL_COST: u64 = 256;
const COMPENSATED_CATEGORY_DEVICE_COST: u64 = 64;
const COMPENSATED_CATEGORY_FINAL_COST: u64 = 256;

/// The independent physical voltage law uses exact-enclosing intervals,
/// not the computed residual or an analytically guessed source voltage.
fn vcvs_voltage_relative(
    x: &[f64],
    from: usize,
    to: usize,
    sense: [usize; 2],
    ground: usize,
    gain: f64,
) -> Math<f64> {
    let v = interval_voltage(x, from, to, ground, F::StorageLaw)?;
    let sensed = interval_voltage(x, sense[0], sense[1], ground, F::StorageLaw)?;
    let imposed = Interval::point(gain).times(sensed, F::StorageLaw)?;
    let defect = v.minus(imposed, F::StorageLaw)?.abs_upper();
    let scale = upward(
        v.abs_upper(),
        imposed.abs_upper(),
        F::StorageLaw,
        "VCVS voltage-law local scale",
    )?;
    guard_relative(defect, scale, F::StorageLaw, "controlled voltage source")
}

fn ccvs_voltage_relative(
    x: &[f64],
    from: usize,
    to: usize,
    measured: usize,
    ground: usize,
    gain: f64,
) -> Math<f64> {
    let v = interval_voltage(x, from, to, ground, F::StorageLaw)?;
    let imposed = Interval::point(gain).times(Interval::point(x[measured]), F::StorageLaw)?;
    let defect = v.minus(imposed, F::StorageLaw)?.abs_upper();
    let scale = upward(
        v.abs_upper(),
        imposed.abs_upper(),
        F::StorageLaw,
        "CCVS voltage-law local scale",
    )?;
    guard_relative(
        defect,
        scale,
        F::StorageLaw,
        "current-controlled voltage source",
    )
}

#[allow(clippy::too_many_arguments)]
fn physical_device<M: PhysicalFaultMapper, S: PhysicalSense>(
    m: &M,
    idx: Option<u64>,
    kind: u64,
    f: usize,
    t: usize,
    p: usize,
    parameter: f64,
    initial: f64,
    col: Option<usize>,
    x: &[f64],
    phase: PhysicalPhase<'_>,
    fixed_grid: bool,
    delta_h: f64,
    kcl: &mut [Stamp],
    kcl_scale: &mut [f64],
    powers: &mut Powers,
    energies: &mut Energies,
    g_energy: &mut Option<GEnergy>,
    max_storage: &mut f64,
    sense: S,
) -> Result<(), M::Error> {
    macro_rules! math {
        ($expr:expr,$index:expr) => {
            $expr.map_err(|(code, message)| m.phys(code, $index, message))?
        };
    }
    if kind == 10 && parameter == 0. {
        // Exact open branch has no KCL, power, storage, or interval work.
        // In particular no irrelevant terminal voltage need be represented.
        return Ok(());
    }
    let measured = if S::CONTROLLED {
        match kind {
            7 => native_vcvs_reading(f, t, sense.pair(), parameter, col, x, p),
            8 | 9 => native_current_controlled_reading(f, t, sense.branch(), parameter, col, x, p),
            _ => native_controlled_reading(f, t, sense.pair(), parameter, x, p),
        }
    } else {
        native_rlc_reading(kind, f, t, parameter, initial, col, x, p)
    }
    .map_err(|message| {
        m.phys(
            if message.contains("stored energy") || message.contains("half coefficient") {
                if message.ends_with("underflows") {
                    F::EnergyErasure
                } else {
                    F::EnergyOverflow
                }
            } else {
                F::Power
            },
            idx,
            message,
        )
    })?;
    let voltage = measured.voltage;
    let current = measured.current;
    let power = measured.power;
    accumulate_measured_kcl(m, idx, f, t, p, current, kcl, kcl_scale)?;
    powers.scale = math!(
        upward(powers.scale, power.abs(), F::Power, "power scale"),
        idx
    );
    if matches!(kind, 0 | 10) {
        if power < 0. {
            return Err(m.phys(
                F::Power,
                idx,
                "P_MNA resistor absorbed negative power".into(),
            ));
        }
        math!(
            add_stamp(&mut powers.resistor, power, F::Power, "resistor power"),
            idx
        );
    } else if matches!(kind, 1..=3 | 7..=9) {
        math!(
            add_stamp(&mut powers.source, -power, F::Power, "source power"),
            idx
        );
    } else if kind == 4 {
        math!(
            add_stamp(&mut powers.capacitor, power, F::Power, "capacitor power"),
            idx
        );
        math!(
            add_stamp(
                &mut powers.capacitor_e,
                measured.stored.unwrap(),
                F::EnergyOverflow,
                "capacitor energy"
            ),
            idx
        );
    } else {
        math!(
            add_stamp(&mut powers.inductor, power, F::Power, "inductor power"),
            idx
        );
        math!(
            add_stamp(
                &mut powers.inductor_e,
                measured.stored.unwrap(),
                F::EnergyOverflow,
                "inductor energy"
            ),
            idx
        );
    }
    if matches!(kind, 4 | 5) {
        let branch = col.unwrap();
        let (y, z) = if kind == 4 {
            (voltage, current)
        } else {
            (current, voltage)
        };
        let (yi, zi) = if kind == 4 {
            (
                math!(interval_voltage(x, f, t, p, F::StorageLaw), idx),
                Interval::point(current),
            )
        } else {
            (
                Interval::point(current),
                math!(interval_voltage(x, f, t, p, F::StorageLaw), idx),
            )
        };
        if let PhysicalPhase::Interval((h, c, old, older)) = phase {
            let StorageLawWitness {
                oldy,
                oldi,
                delta_i,
                older_data,
                signed,
                local_scale,
            } = storage_law_witness(
                m, idx, kind, f, t, p, branch, x, y, yi, zi, parameter, c, old, older,
            )?;
            let defect = signed.abs_upper();
            *max_storage = (*max_storage).max(math!(
                if M::CAPTURE_STORAGE_VIOLATION {
                    guard_relative_capture(
                        defect,
                        local_scale,
                        F::StorageLaw,
                        "storage law",
                        |threshold| {
                            if let Some(record) = idx {
                                m.observe_storage_violation(NativeMnaStorageLawViolationV1 {
                                    record,
                                    branch_row: branch as u64,
                                    signed_lower_bits: signed.lo.to_bits(),
                                    signed_upper_bits: signed.hi.to_bits(),
                                    defect_upper_bits: defect.to_bits(),
                                    local_scale_bits: local_scale.to_bits(),
                                    threshold_bits: threshold.to_bits(),
                                });
                            }
                        },
                    )
                } else {
                    guard_relative(defect, local_scale, F::StorageLaw, "storage law")
                },
                idx
            ));
            let e = if let Some((old2, old2i, dpi)) = older_data {
                let v = math!(
                    bdf2_storage_energy(
                        y,
                        oldy,
                        old2,
                        yi,
                        oldi,
                        old2i,
                        delta_i,
                        dpi,
                        zi,
                        parameter,
                        h,
                        c,
                        power,
                        local_scale,
                        fixed_grid,
                    ),
                    idx
                );
                if let Some(fixed) = v.fixed_g {
                    let g = g_energy.as_mut().expect("genuine fixed-grid G accumulator");
                    let (gc, gd) = if kind == 4 {
                        (&mut g.capacitor_change, &mut g.capacitor_dissipation)
                    } else {
                        (&mut g.inductor_change, &mut g.inductor_dissipation)
                    };
                    math!(
                        add_stamp(gc, fixed.g_change, F::EnergyOverflow, "BDF2 G change"),
                        idx
                    );
                    math!(
                        add_stamp(
                            gd,
                            fixed.g_dissipation,
                            F::EnergyOverflow,
                            "BDF2 G dissipation"
                        ),
                        idx
                    );
                    g.maximum_defect = g.maximum_defect.max(fixed.g_defect);
                }
                v.common
            } else {
                math!(
                    storage_energy(
                        y,
                        oldy,
                        yi,
                        oldi,
                        delta_i,
                        z,
                        zi,
                        parameter,
                        h,
                        c.a0,
                        power,
                        delta_h,
                        local_scale
                    ),
                    idx
                )
            };
            if kind == 4 {
                math!(
                    add_stamp(
                        &mut energies.capacitor_change,
                        e.change,
                        F::EnergyOverflow,
                        "capacitor step change"
                    ),
                    idx
                );
                math!(
                    add_stamp(
                        &mut energies.capacitor_damping,
                        e.damping,
                        F::EnergyOverflow,
                        "capacitor step damping"
                    ),
                    idx
                );
            } else {
                math!(
                    add_stamp(
                        &mut energies.inductor_change,
                        e.change,
                        F::EnergyOverflow,
                        "inductor step change"
                    ),
                    idx
                );
                math!(
                    add_stamp(
                        &mut energies.inductor_damping,
                        e.damping,
                        F::EnergyOverflow,
                        "inductor step damping"
                    ),
                    idx
                );
            }
            energies.maximum_defect = energies.maximum_defect.max(e.defect);
            energies.allow = math!(
                upward(
                    energies.allow,
                    e.allowance,
                    F::EnergyOverflow,
                    "aggregate allowance"
                ),
                idx
            );
        } else if let PhysicalPhase::Event(old) = phase {
            let oldi = if kind == 4 {
                math!(interval_voltage(old, f, t, p, F::StorageLaw), idx)
            } else {
                Interval::point(old[branch])
            };
            let defect = math!(yi.minus(oldi, F::StorageLaw), idx).abs_upper();
            let local_scale = math!(
                upward(
                    yi.abs_upper(),
                    oldi.abs_upper(),
                    F::StorageLaw,
                    "event storage scale"
                ),
                idx
            );
            *max_storage = (*max_storage).max(math!(
                guard_relative(defect, local_scale, F::StorageLaw, "event storage law"),
                idx
            ));
        } else {
            let defect = math!(yi.minus(Interval::point(initial), F::StorageLaw), idx).abs_upper();
            let local_scale = math!(
                upward(
                    yi.abs_upper(),
                    initial.abs(),
                    F::StorageLaw,
                    "initial storage scale"
                ),
                idx
            );
            *max_storage = (*max_storage).max(math!(
                guard_relative(defect, local_scale, F::StorageLaw, "initial storage law"),
                idx
            ));
        }
    } else if let PhysicalPhase::Interval((h, _, _, _)) = phase {
        let work = math!(energy_mul(h, power, "branch work"), idx);
        if matches!(kind, 0 | 10) {
            math!(
                add_stamp(
                    &mut energies.resistor,
                    work,
                    F::EnergyOverflow,
                    "resistor work"
                ),
                idx
            );
        } else {
            math!(
                add_stamp(
                    &mut energies.source,
                    -work,
                    F::EnergyOverflow,
                    "source work"
                ),
                idx
            );
        }
        let primitive = math!(
            Interval::point(h)
                .times(Interval::point(voltage), F::EnergyOverflow)
                .and_then(|v| v.times(Interval::point(current), F::EnergyOverflow))
                .and_then(|v| v.error(work, F::EnergyOverflow)),
            idx
        );
        let allow = math!(
            upward(
                primitive,
                upper_product(REL, work.abs(), F::EnergyOverflow, "branch work tolerance")
                    .map_err(|(code, message)| m.phys(code, idx, message))?,
                F::EnergyOverflow,
                "branch allowance"
            ),
            idx
        );
        energies.allow = math!(
            upward(
                energies.allow,
                allow,
                F::EnergyOverflow,
                "aggregate allowance"
            ),
            idx
        );
    }
    Ok(())
}
// Independent physical read of the actual accepted state, using the
// identical scaled nonlinear law but never a cached evaluator current.
#[allow(clippy::too_many_arguments)]
fn physical_diode_device<W: StorageViolationSink>(
    m: &PackedPhysicalMeter<'_, '_, W>,
    idx: Option<u64>,
    f: usize,
    t: usize,
    ground: usize,
    is: f64,
    nvt: f64,
    x: &[f64],
    history: Option<PhysicalHistory<'_>>,
    kcl: &mut [Stamp],
    kcl_scale: &mut [f64],
    powers: &mut Powers,
    energies: &mut Energies,
    diode: &mut DiodePhysical,
) -> PA<()> {
    macro_rules! math {
        ($expr:expr) => {
            $expr.map_err(|(code, message)| m.phys(code, idx, message))?
        };
    }
    let vp = native_diode_voltage(x, f, ground);
    let vq = native_diode_voltage(x, t, ground);
    let (current, _) = native_diode_law(vp, vq, is, nvt)
        .map_err(|err| m.fail(idx, PC::DiodeLaw { code: err.into() }))?;
    // Law uses the compensated terminal drop; its leading RN value is
    // the same terminal voltage used by the common physical ledger.
    let voltage = math!(finite_guard(vp - vq, F::Power, "diode terminal voltage"));
    let power = math!(finite_guard(
        voltage * current,
        F::Power,
        "diode absorbed power"
    ));
    if power < 0. || (power == 0. && voltage != 0. && current != 0.) {
        return Err(m.phys(F::Power, idx, "P_MNA diode power sign or erasure".into()));
    }
    accumulate_measured_kcl(m, idx, f, t, ground, current, kcl, kcl_scale)?;
    powers.scale = math!(upward(powers.scale, power.abs(), F::Power, "power scale"));
    math!(add_stamp(&mut diode.power, power, F::Power, "diode power"));
    if let Some((h, _, _, _)) = history {
        let work = math!(energy_mul(h, power, "diode work"));
        math!(add_stamp(
            &mut diode.work,
            work,
            F::EnergyOverflow,
            "diode work"
        ));
        // Same branch-work allowance as resistor/source; terminal drop
        // itself is enclosed, including two-node subtraction roundoff.
        let primitive = math!(
            interval_voltage(x, f, t, ground, F::EnergyOverflow)
                .and_then(|v| Interval::point(h).times(v, F::EnergyOverflow))
                .and_then(|v| v.times(Interval::point(current), F::EnergyOverflow))
                .and_then(|v| v.error(work, F::EnergyOverflow))
        );
        let tolerance = math!(upper_product(
            REL,
            work.abs(),
            F::EnergyOverflow,
            "branch work tolerance"
        ));
        let allow = math!(upward(
            primitive,
            tolerance,
            F::EnergyOverflow,
            "branch allowance"
        ));
        energies.allow = math!(upward(
            energies.allow,
            allow,
            F::EnergyOverflow,
            "aggregate allowance"
        ));
    }
    diode.count = diode
        .count
        .checked_add(1)
        .ok_or_else(|| m.fail(idx, PC::Invariant))?;
    Ok(())
}
fn physical_kcl<M: PhysicalFaultMapper>(
    m: &M,
    idx: Option<u64>,
    i: usize,
    kcl: &[Stamp],
    kcl_scale: &[f64],
) -> Result<(f64, f64), M::Error> {
    macro_rules! math {
        ($expr:expr,$index:expr) => {
            $expr.map_err(|(code, message)| m.phys(code, $index, message))?
        };
    }
    let bound = math!(stamp_bound(kcl[i], F::Kcl), idx);
    let relative = math!(
        guard_relative(bound, kcl_scale[i], F::Kcl, "measured KCL"),
        idx
    );
    Ok((kcl[i].value.abs(), relative))
}
#[allow(clippy::too_many_arguments)]
fn physical_balance<M: PhysicalFaultMapper>(
    m: &M,
    powers: &Powers,
    energies: &Energies,
    diode: Option<&DiodePhysical>,
    g_energy: Option<GEnergy>,
    has_history: bool,
    bdf2: bool,
    delta_h: f64,
) -> Result<(f64, Option<NativeRlcIntervalEnergyV1>), M::Error> {
    macro_rules! math {
        ($expr:expr,$index:expr) => {
            $expr.map_err(|(code, message)| m.phys(code, $index, message))?
        };
    }
    let (power_balance, power_bound) = math!(
        if let Some(diode) = diode {
            categories_balance(
                powers.source,
                &[
                    powers.resistor,
                    powers.capacitor,
                    powers.inductor,
                    diode.power,
                ],
                F::Power,
            )
        } else {
            categories_balance(
                powers.source,
                &[powers.resistor, powers.capacitor, powers.inductor],
                F::Power,
            )
        },
        None
    );
    math!(
        guard_relative(power_bound, powers.scale, F::Power, "power balance"),
        None
    );
    let energy = if has_history {
        let (energy_balance, bound) = math!(
            if let Some(diode) = diode {
                categories_balance(
                    energies.source,
                    &[
                        energies.resistor,
                        energies.capacitor_change,
                        energies.inductor_change,
                        energies.capacitor_damping,
                        energies.inductor_damping,
                        diode.work,
                    ],
                    F::EnergyOverflow,
                )
            } else {
                categories_balance(
                    energies.source,
                    &[
                        energies.resistor,
                        energies.capacitor_change,
                        energies.inductor_change,
                        energies.capacitor_damping,
                        energies.inductor_damping,
                    ],
                    F::EnergyOverflow,
                )
            },
            None
        );
        if bound > energies.allow {
            return Err(m.phys(
                F::EnergyBalance,
                None,
                "P_MNA aggregate energy balance".into(),
            ));
        }
        if let Some(g_energy) = g_energy {
            Some(NativeRlcIntervalEnergyV1::Bdf2(NativeRlcBdf2EnergyV1 {
                source_work_j: energies.source.value,
                resistor_work_j: energies.resistor.value,
                capacitor_change_j: energies.capacitor_change.value,
                inductor_change_j: energies.inductor_change.value,
                capacitor_discrete_defect_j: energies.capacitor_damping.value,
                inductor_discrete_defect_j: energies.inductor_damping.value,
                capacitor_g_change_j: g_energy.capacitor_change.value,
                inductor_g_change_j: g_energy.inductor_change.value,
                capacitor_g_dissipation_j: g_energy.capacitor_dissipation.value,
                inductor_g_dissipation_j: g_energy.inductor_dissipation.value,
                energy_balance_j: energy_balance,
                reciprocal_mismatch_bound: delta_h,
                max_storage_energy_defect_j: energies.maximum_defect,
                max_g_identity_defect_j: g_energy.maximum_defect,
                energy_allowance_j: energies.allow,
            }))
        } else if bdf2 {
            Some(NativeRlcIntervalEnergyV1::VariableBdf2(
                NativeRlcVariableBdf2EnergyV1 {
                    source_work_j: energies.source.value,
                    resistor_work_j: energies.resistor.value,
                    capacitor_change_j: energies.capacitor_change.value,
                    inductor_change_j: energies.inductor_change.value,
                    capacitor_discrete_defect_j: energies.capacitor_damping.value,
                    inductor_discrete_defect_j: energies.inductor_damping.value,
                    energy_balance_j: energy_balance,
                    reciprocal_mismatch_bound: delta_h,
                    max_storage_energy_defect_j: energies.maximum_defect,
                    energy_allowance_j: energies.allow,
                },
            ))
        } else {
            Some(NativeRlcIntervalEnergyV1::BackwardEuler(
                NativeRlcEnergyV1 {
                    source_work_j: energies.source.value,
                    resistor_work_j: energies.resistor.value,
                    capacitor_change_j: energies.capacitor_change.value,
                    inductor_change_j: energies.inductor_change.value,
                    capacitor_be_damping_j: energies.capacitor_damping.value,
                    inductor_be_damping_j: energies.inductor_damping.value,
                    energy_balance_j: energy_balance,
                    reciprocal_mismatch_bound: delta_h,
                    max_storage_energy_defect_j: energies.maximum_defect,
                    energy_allowance_j: energies.allow,
                },
            ))
        }
    } else {
        None
    };

    Ok((power_balance, energy))
}
#[allow(clippy::too_many_arguments)] // Borrowed original physical operands.
fn audit(
    job: &JobBudgetV1,
    phase: P,
    source: &SourcePins<'_>,
    a: &CanonicalCscViewV1<'_>,
    b: &PinnedF64V1<'_>,
    x: &[f64],
    evaluation: NativeAuditView<'_, '_>,
    cancel: &AtomicBool,
) -> A<(NativeRlcAuditReceiptV1, NativeRlcPhysicalReceiptV1)> {
    let mut m = Meter::new(job, cancel, phase, S::Audit);
    let (evaluation, interval) = match evaluation {
        NativeAuditView::Initial(ev) if matches!(ev.method, ResidualMethod::Initial) => (ev, None),
        NativeAuditView::Interval(interval) => {
            let ev = interval.evaluation;
            match (ev.method, ev.old, ev.older) {
                (ResidualMethod::Implicit(c), Some(_), older) if c.is_bdf2() == older.is_some() => {
                    observe_history(phase, S::Audit, interval.history);
                    (ev, Some(interval))
                }
                _ => {
                    return Err(m.phys(
                        F::Invariant,
                        None,
                        "P_MNA invalid native interval history".into(),
                    ));
                }
            }
        }
        _ => {
            return Err(m.phys(
                F::Invariant,
                None,
                "P_MNA invalid native initial evaluation".into(),
            ));
        }
    };
    let history = interval.map(|i| {
        let ResidualMethod::Implicit(c) = i.evaluation.method else {
            unreachable!()
        };
        (i.h, c, i.evaluation.old.unwrap(), i.evaluation.older)
    });
    let bdf2 = history.is_some_and(|(_, c, _, _)| c.is_bdf2());
    // Classify by the actual accepted raw interval, not merely the rounded ratio.
    let fixed_grid = bdf2
        && interval.is_some_and(|i| i.history.previous.descriptor.h_bits == Some(i.h.to_bits()));
    let tariff: u64 = if fixed_grid {
        640
    } else if bdf2 {
        512
    } else if history.is_some() {
        320
    } else {
        256
    };
    let cr = &source.receipt;
    let (n, p) = (cr.unknowns as usize, cr.nodes as usize);
    let mut d = Draft::new(job, &AUDIT, &AUDIT_ROLES, Group::Audit, phase, S::Audit);
    macro_rules! math {
        ($expr:expr,$index:expr) => {
            $expr.map_err(|(code, message)| m.phys(code, $index, message))?
        };
    }
    d.admit::<4, 0>(
        &m,
        [0, 1, 2, 3],
        [cr.unknowns, cr.unknowns, cr.nodes, cr.nodes],
        2 * n as u128 + 2 * p as u128 + u128::from(tariff) * cr.devices as u128,
        cancel,
    )?;
    for role in 0..4 {
        d.allocate(&m, role, cancel)?;
    }
    let [res, scale, kcl, kcl_scale] = &mut d.slots;
    let (res, scale, kcl, kcl_scale) = (res.stamp(), scale.f64(), kcl.stamp(), kcl_scale.f64());
    let view = source.view(evaluation);
    resize_residual(&mut m, res, &view, false)?;
    init(&mut m, scale, n, 0., false)?;
    init(&mut m, kcl, p, Stamp::default(), false)?;
    init(&mut m, kcl_scale, p, 0., false)?;
    let mut sink = NullSink {
        n,
        one: Stamp::default(),
    };
    let mut powers = Powers::default();
    let mut energies = Energies::default();
    let mut g_energy = fixed_grid.then(GEnergy::default);
    let mut next = p;
    let mut max_storage = 0_f64;
    // Bound the actual authored h * represented reciprocal. A point exact
    // product equal to one is not presumed, even if its rounded word is one.
    // Computed within first paid record action below, once.
    let mut delta_h = 0.;
    for k in 0..view.parameters.len() {
        m.pay(Some(k as u64), tariff)?;
        let idx = Some(k as u64);
        if k == 0
            && let Some((h, c, _, _)) = history
        {
            delta_h = math!(physical_reciprocal_bound(h, c), idx);
        }
        let r = &view.records[5 * k..5 * k + 5];
        let (kind, f, t) = (r[0], r[1] as usize, r[2] as usize);
        let parameter = view.parameters[k];
        let initial = view.initials.unwrap()[k];
        let col = if matches!(kind, 1 | 4 | 5) {
            let c = next;
            next += 1;
            Some(c)
        } else {
            None
        };
        native_mna_stamp(
            NativeMnaDevice {
                kind,
                from: f,
                to: t,
                sense: [p, p],
                measured: None,
                parameter,
                initial: if matches!(kind, 4 | 5) {
                    Some(initial)
                } else {
                    None
                },
                column: col,
            },
            &view.evaluation,
            x,
            res,
            &mut sink,
            p,
        )
        .map_err(|e| m.phys(stamp_fault(e.kind), idx, e.message))?;
        physical_device(
            &m,
            idx,
            kind,
            f,
            t,
            p,
            parameter,
            initial,
            col,
            x,
            history.map_or(PhysicalPhase::Initial, PhysicalPhase::Interval),
            fixed_grid,
            delta_h,
            kcl,
            kcl_scale,
            &mut powers,
            &mut energies,
            &mut g_energy,
            &mut max_storage,
            NoSense,
        )?;
    }
    original_scale_scan(&mut m, a, x, scale)?;
    let mut max_row = 0_f64;
    for i in 0..n {
        m.pay(Some(i as u64), 1)?;
        let idx = Some(i as u64);
        let bound = finalize_original_row(&m, idx, &mut res[i], &mut scale[i], b.as_slice()[i])?;
        max_row = max_row.max(math!(
            guard_relative(
                bound,
                scale[i],
                F::OriginalResidual,
                "original row residual"
            ),
            idx
        ));
    }
    let mut max_kcl = 0_f64;
    for i in 0..p {
        m.pay(Some(i as u64), 1)?;
        let idx = Some(i as u64);
        let (absolute, _) = physical_kcl(&m, idx, i, kcl, kcl_scale)?;
        max_kcl = max_kcl.max(absolute);
    }
    m.pay(None, 1)?;
    let (power_balance, energy) = physical_balance(
        &m,
        &powers,
        &energies,
        None,
        g_energy,
        history.is_some(),
        bdf2,
        delta_h,
    )?;
    let work = m.seal()?;
    for r in 0..4 {
        d.release(&m, r, cancel)?;
    }
    let (history_owner_ids, distinct_history_bytes) =
        interval.map_or(([None, None], 0), |i| i.history.owner_info());
    let ar = NativeRlcAuditReceiptV1 {
        history_owner_ids,
        distinct_history_bytes,
        lengths: d.lengths,
        requested_bytes: d.requested,
        actual_capacity_bytes: d.actual.map(|x| x.unwrap()),
        work,
    };
    let physical = NativeRlcPhysicalReceiptV1 {
        max_kcl_a: max_kcl,
        max_row_relative: max_row,
        max_storage_relative: max_storage,
        source_delivered_w: powers.source.value,
        resistor_absorbed_w: powers.resistor.value,
        capacitor_absorbed_w: powers.capacitor.value,
        inductor_absorbed_w: powers.inductor.value,
        power_balance_w: power_balance,
        capacitor_stored_j: powers.capacitor_e.value,
        inductor_stored_j: powers.inductor_e.value,
        energy,
    };
    Ok((ar, physical))
}

enumeration!(NativeMnaPhysicalAuditStageV1 {
    Entry,
    Bind,
    Validate,
    SourceCheck,
    AuditAdmit,
    Allocate,
    Initialize,
    Device,
    Kcl,
    Balance,
    Seal,
    Release
});
enumeration!(NativeMnaPhysicalAuditRoleV1 { Kcl, KclScale });
use NativeMnaPhysicalAuditRoleV1 as PR;
use NativeMnaPhysicalAuditStageV1 as PS;
impl PR {
    const ALL: [Self; 2] = [Self::Kcl, Self::KclScale];
    fn op(self) -> RoleOp {
        RoleOp {
            lane: Lane::MnaPhysical(self),
            role: self as usize,
        }
    }
}
enumeration!(NativeMnaDiodePhysicalLawCodeV1 {
    VoltageDifferenceOverflow,
    BiasQuotientArithmetic,
    BiasQuotientErasure,
    ExponentialScaleArithmetic,
    CurrentArithmetic,
    CurrentErasure,
    DerivativeArithmetic
});
impl From<NativeDiodeLawError> for NativeMnaDiodePhysicalLawCodeV1 {
    fn from(value: NativeDiodeLawError) -> Self {
        match value {
            NativeDiodeLawError::VoltageDifferenceOverflow => Self::VoltageDifferenceOverflow,
            NativeDiodeLawError::BiasQuotientArithmetic => Self::BiasQuotientArithmetic,
            NativeDiodeLawError::BiasQuotientErasure => Self::BiasQuotientErasure,
            NativeDiodeLawError::ExponentialScaleArithmetic => Self::ExponentialScaleArithmetic,
            NativeDiodeLawError::CurrentArithmetic => Self::CurrentArithmetic,
            NativeDiodeLawError::CurrentErasure => Self::CurrentErasure,
            NativeDiodeLawError::DerivativeArithmetic => Self::DerivativeArithmetic,
        }
    }
}
#[derive(Debug, PartialEq)]
pub enum NativeMnaPhysicalAuditCauseV1 {
    Input {
        operand: NativeMnaCorrectionOperandV1,
        code: NativeMnaCorrectionCodeV1,
        raw_word: Option<u64>,
        need: Option<u128>,
        cap: Option<u128>,
    },
    UnsupportedMode {
        method: NativeMnaEvaluationMethodV1,
    },
    UnsupportedKind {
        tag: u64,
    },
    DiodeLaw {
        code: NativeMnaDiodePhysicalLawCodeV1,
    },
    Invariant,
    Physics {
        code: NativeRlcPhysicsCodeV1,
        message: String,
    },
    VoltageSourceLaw {
        message: String,
    },
    Ledger {
        error: E,
    },
    Native {
        role: Option<PR>,
        native_phase: GroupPhaseV1,
        error: E,
    },
}
use NativeMnaPhysicalAuditCauseV1 as PC;
#[derive(Debug, PartialEq)]
pub struct NativeMnaPhysicalAuditErrorV1 {
    pub stage: PS,
    pub index: Option<u64>,
    pub cause: PC,
    pub lengths: [u64; 2],
    pub requested_bytes: [u128; 2],
    pub actual_capacity_bytes: [Option<u64>; 2],
    pub work: WorkPrepayReceiptV1,
}
type PA<T> = Result<T, NativeMnaPhysicalAuditErrorV1>;
/// Distinct endpoint absorption and (when a genuine history exists)
/// interval endpoint work; no diode loss is attributed to a resistor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaDiodeContributionV1 {
    pub device_count: u64,
    pub absorbed_w: f64,
    pub interval_work_j: Option<f64>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaPhysicalReceiptV1 {
    pub max_kcl_a: f64,
    pub max_kcl_relative: f64,
    pub max_voltage_source_relative: f64,
    pub max_storage_relative: f64,
    pub source_delivered_w: f64,
    pub resistor_absorbed_w: f64,
    pub capacitor_absorbed_w: f64,
    pub inductor_absorbed_w: f64,
    pub power_balance_w: f64,
    pub capacitor_stored_j: f64,
    pub inductor_stored_j: f64,
    pub energy: Option<NativeRlcIntervalEnergyV1>,
    pub diode: Option<NativeMnaDiodeContributionV1>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeMnaPhysicalAuditReceiptV1 {
    pub descriptor: NativeMnaEvaluationDescriptorV1,
    pub lengths: [u64; 2],
    pub requested_bytes: [u128; 2],
    pub actual_capacity_bytes: [u64; 2],
    pub history_owner_ids: [Option<ResourceOwnerIdV1>; 2],
    pub distinct_history_bytes: u128,
    pub work: WorkPrepayReceiptV1,
    pub physical: NativeMnaPhysicalReceiptV1,
}
const PHYSICAL_ROLES: [RoleSpec; 2] = [
    RoleSpec::new(NativePrimitive::MnaStamp, false),
    RoleSpec::new(NativePrimitive::F64, false),
];
#[derive(Clone, Copy, Default)]
struct PhysicalProgress {
    lengths: [u64; 2],
    requested: [u128; 2],
    actual: [Option<u64>; 2],
}
impl PhysicalProgress {
    fn fail(
        self,
        stage: PS,
        index: Option<u64>,
        cause: PC,
        work: WorkPrepayReceiptV1,
    ) -> NativeMnaPhysicalAuditErrorV1 {
        NativeMnaPhysicalAuditErrorV1 {
            stage,
            index,
            cause,
            lengths: self.lengths,
            requested_bytes: self.requested,
            actual_capacity_bytes: self.actual,
            work,
        }
    }
    fn native(
        mut self,
        stage: PS,
        role: Option<PR>,
        phase: GroupPhaseV1,
        error: E,
        actual: Option<u64>,
        work: WorkPrepayReceiptV1,
    ) -> NativeMnaPhysicalAuditErrorV1 {
        if let (Some(r), Some(a)) = (role, actual) {
            self.actual[r as usize] = Some(a);
        }
        self.fail(
            stage,
            None,
            PC::Native {
                role,
                native_phase: phase,
                error,
            },
            work,
        )
    }
}
struct PackedPhysicalDraft<'j> {
    res: PhaseReservation<'j, 2>,
    kcl: Option<NativeBuffer<Stamp>>,
    scale: Option<NativeBuffer<f64>>,
}
impl Drop for PackedPhysicalDraft<'_> {
    fn drop(&mut self) {
        if self.res.active != 0 {
            drop_shared(PR::Kcl.op(), &mut self.kcl, &mut None);
            drop_shared(PR::KclScale.op(), &mut self.scale, &mut None);
            let _ = self.res.release_roles(self.res.active);
        }
    }
}
trait StorageViolationSink {
    const ACTIVE: bool;
    fn record(&self, witness: NativeMnaStorageLawViolationV1, work: WorkPrepayReceiptV1);
}
struct NoWitness;
impl StorageViolationSink for NoWitness {
    const ACTIVE: bool = false;
    fn record(&self, _: NativeMnaStorageLawViolationV1, _: WorkPrepayReceiptV1) {}
}
struct CaptureWitness<'a>(&'a std::cell::Cell<Option<NativeMnaStorageLawViolationV1>>);
impl StorageViolationSink for CaptureWitness<'_> {
    const ACTIVE: bool = true;
    fn record(&self, witness: NativeMnaStorageLawViolationV1, _work: WorkPrepayReceiptV1) {
        self.0.set(Some(witness));
        #[cfg(test)]
        checkpoint(TestPoint::MnaPhysicalRefinementWitness {
            witness,
            work: _work,
        });
    }
}
struct PackedPhysicalMeter<'j, 'c, W = NoWitness> {
    witness: W,
    work: WorkPrepayV1<'j, 'c>,
    progress: PhysicalProgress,
    stage: PS,
    cancel: &'c AtomicBool,
}
impl<W: StorageViolationSink> PhysicalFaultMapper for PackedPhysicalMeter<'_, '_, W> {
    type Error = NativeMnaPhysicalAuditErrorV1;
    const CAPTURE_STORAGE_VIOLATION: bool = W::ACTIVE;
    fn phys(&self, code: F, index: Option<u64>, message: String) -> Self::Error {
        self.fail(index, PC::Physics { code, message })
    }
    fn observe_storage_violation(&self, witness: NativeMnaStorageLawViolationV1) {
        self.witness.record(witness, self.work.receipt());
    }
}
// Actual capture-only extra scope: one retained sink field in the packed
// meter, seven captured shared operand references (signed.lo and
// signed.hi may be captured separately) at the guard call, then
// the threshold/witness/callback and receipt copies. The old NoWitness
// path constructs no capturing closure. Base physical roles already
// price live native meter, interval operands, and the one ContextInner.
pub(super) const MNA_PHYSICAL_CAPTURE_EXTRA_BYTES_V1: usize = size_of::<PackedPhysicalMeter<CaptureWitness>>() - size_of::<PackedPhysicalMeter>()
        + size_of::<&&PackedPhysicalMeter<CaptureWitness>>()
        + size_of::<&Option<u64>>()
        + size_of::<&usize>()
        + 4 * size_of::<&f64>() // signed lo/hi, defect and local scale
        + max_capture_callback_bytes();
const fn max_capture_callback_bytes() -> usize {
    size_of::<f64>()
        + size_of::<&CaptureWitness>()
        + size_of::<NativeMnaStorageLawViolationV1>()
        + size_of::<Option<NativeMnaStorageLawViolationV1>>()
        + size_of::<WorkPrepayReceiptV1>()
}
impl<W: StorageViolationSink> PackedPhysicalMeter<'_, '_, W> {
    fn fail(&self, index: Option<u64>, cause: PC) -> NativeMnaPhysicalAuditErrorV1 {
        self.progress
            .fail(self.stage, index, cause, self.work.receipt())
    }
    fn pay(&mut self, index: Option<u64>, role: Option<PR>, cost: u64) -> PA<()> {
        #[cfg(test)]
        checkpoint(TestPoint::MnaPhysicalBeforeAction {
            stage: self.stage,
            index,
            role,
            cost,
        });
        self.work
            .charge(cost)
            .map_err(|error| self.fail(index, PC::Ledger { error }))?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaPhysicalAfterAction {
            stage: self.stage,
            index,
            role,
            cost,
            work: self.work.receipt(),
        });
        check_cancel(self.cancel).map_err(|error| self.fail(index, PC::Ledger { error }))?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaPhysicalBeforeData {
            stage: self.stage,
            index,
            role,
            cost,
        });
        #[cfg(not(test))]
        let _ = role;
        Ok(())
    }
    fn init<T: NativeElement>(
        &mut self,
        role: PR,
        values: &mut Vec<T>,
        n: usize,
        value: T,
    ) -> PA<()> {
        self.stage = PS::Initialize;
        let mut i = 0;
        while i < n {
            let count = (n - i).min(256);
            self.pay(Some(i as u64), Some(role), count as u64)?;
            values.resize(i + count, value);
            i += count;
        }
        Ok(())
    }
}
#[cfg(test)]
pub(crate) struct MnaPhysicalBindObservationV1<'a> {
    pub descriptor: &'a NativeMnaEvaluationDescriptorV1,
    pub records: &'a [u64],
    pub parameters: &'a [f64],
    pub structural_ptr: &'a [u64],
    pub structural_rows: &'a [u64],
    pub branch_kinds: Option<&'a [u64]>,
    pub x: &'a [f64],
    pub previous: Option<&'a [f64]>,
    pub older: Option<&'a [f64]>,
    pub f: &'a [f64],
    pub ferr: &'a [f64],
    pub j: &'a [f64],
    pub numeric_ptr: &'a [u64],
    pub numeric_rows: &'a [u64],
}
#[cfg(test)]
type MnaPhysicalBindProbe = Box<dyn for<'a> FnMut(MnaPhysicalBindObservationV1<'a>)>;
#[cfg(test)]
std::thread_local! {
    pub(crate) static TEST_MNA_PHYSICAL_BIND_PROBE:std::cell::RefCell<Option<MnaPhysicalBindProbe>>=std::cell::RefCell::new(None);
}
fn physical_auth_error(e: NativeMnaCorrectionErrorV1) -> NativeMnaPhysicalAuditErrorV1 {
    use NativeMnaCorrectionCauseV1 as CC;
    use NativeMnaCorrectionStageV1 as CS;
    let stage = match e.stage {
        CS::Entry => PS::Entry,
        CS::Bind => PS::Bind,
        _ => PS::Validate,
    };
    let (index, cause) = match e.cause {
        CC::Input {
            operand,
            code,
            index,
            raw_word,
            need,
            cap,
        } => (
            index,
            PC::Input {
                operand,
                code,
                raw_word,
                need,
                cap,
            },
        ),
        CC::Ledger { error, index, .. } => (index, PC::Ledger { error }),
        _ => (None, PC::Invariant),
    };
    PhysicalProgress::default().fail(stage, index, cause, WorkPrepayReceiptV1::default())
}
impl JobBudgetV1 {
    /// Independent physical-law diagnostic of an authenticated supplied evaluation.
    /// Raw histories are not certified accepted states; this does not solve or
    /// advance time, or prove the represented F/J residual.
    pub fn audit_native_mna_physical_v1<'j>(
        &'j self,
        evaluation: &NativeMnaEvaluationV1<'j>,
        cancel: &AtomicBool,
    ) -> PA<NativeMnaPhysicalAuditReceiptV1> {
        self.audit_mna_physical_view(evaluation.view(), cancel)
    }
    pub(super) fn audit_mna_physical_view<D: DriveLane>(
        &self,
        evaluation: super::context_mna_structure::NativeMnaEvaluationView<'_, '_, D>,
        cancel: &AtomicBool,
    ) -> PA<NativeMnaPhysicalAuditReceiptV1> {
        self.audit_mna_physical_lane(evaluation, NoWitness, cancel)
    }
    pub(super) fn audit_mna_physical_capture<D: DriveLane>(
        &self,
        evaluation: super::context_mna_structure::NativeMnaEvaluationView<'_, '_, D>,
        witness: &std::cell::Cell<Option<NativeMnaStorageLawViolationV1>>,
        cancel: &AtomicBool,
    ) -> PA<NativeMnaPhysicalAuditReceiptV1> {
        self.audit_mna_physical_lane(evaluation, CaptureWitness(witness), cancel)
    }
    fn audit_mna_physical_lane<D: DriveLane, W: StorageViolationSink>(
        &self,
        evaluation: super::context_mna_structure::NativeMnaEvaluationView<'_, '_, D>,
        witness: W,
        cancel: &AtomicBool,
    ) -> PA<NativeMnaPhysicalAuditReceiptV1> {
        use NativeMnaEvaluationMethodV1 as Mode;
        let entry = |error| {
            PhysicalProgress::default().fail(
                PS::Entry,
                None,
                PC::Ledger { error },
                WorkPrepayReceiptV1::default(),
            )
        };
        let state = self.ctx.admission(cancel).map_err(entry)?;
        state.job(self.key).map_err(entry)?;
        let descriptor = self
            .authenticate_mna_evaluation(evaluation, state)
            .map_err(physical_auth_error)?;
        let structure = evaluation.structure();
        let records = structure.source_records().as_slice();
        let parameters = structure.source_parameters().as_slice();
        let kinds = structure.branch_kinds().map(|p| p.as_slice());
        let x = evaluation.iterate().as_slice();
        #[cfg(test)]
        evaluation.drive().observe(
            NativeMnaDrivenEndpointPhaseV1::PhysicalBound,
            records,
            parameters,
            x,
            Some((
                evaluation.descriptor_ref(),
                evaluation.residual().as_slice(),
                evaluation.residual_sum_error().as_slice(),
                evaluation.jacobian_values().as_slice(),
                evaluation.col_ptr().as_slice(),
                evaluation.row_idx().as_slice(),
            )),
        );
        let pins = evaluation.mode().history();
        let [previous, older] = pins.map(|p| p.map(|x| x.as_slice()));
        #[cfg(test)]
        TEST_MNA_PHYSICAL_BIND_PROBE.with(|probe| {
            if let Some(f) = probe.borrow_mut().as_mut() {
                f(MnaPhysicalBindObservationV1 {
                    descriptor: &descriptor,
                    records,
                    parameters,
                    structural_ptr: structure.col_ptr().as_slice(),
                    structural_rows: structure.row_idx().as_slice(),
                    branch_kinds: kinds,
                    x,
                    previous,
                    older,
                    f: evaluation.residual().as_slice(),
                    ferr: evaluation.residual_sum_error().as_slice(),
                    j: evaluation.jacobian_values().as_slice(),
                    numeric_ptr: evaluation.col_ptr().as_slice(),
                    numeric_rows: evaluation.row_idx().as_slice(),
                });
            }
        });
        let invalid = || {
            PhysicalProgress::default().fail(
                PS::Validate,
                None,
                PC::Invariant,
                WorkPrepayReceiptV1::default(),
            )
        };
        let (history, bdf2, fixed_grid) = match descriptor.mode {
            Mode::Static => {
                return Err(PhysicalProgress::default().fail(
                    PS::Validate,
                    None,
                    PC::UnsupportedMode {
                        method: descriptor.mode,
                    },
                    WorkPrepayReceiptV1::default(),
                ));
            }
            Mode::Initial => (None, false, false),
            Mode::Event => {
                if previous.is_none() || older.is_some() || descriptor.discretization.is_some() {
                    return Err(invalid());
                }
                (None, false, false)
            }
            Mode::BackwardEuler | Mode::Bdf2 => {
                let d = descriptor.discretization.ok_or_else(invalid)?;
                let c = ImplicitDiscretization {
                    inv_h: f64::from_bits(d.inv_h_bits),
                    a0: f64::from_bits(d.a0_bits),
                    ratio: d.ratio_bits.map(f64::from_bits),
                    an: f64::from_bits(d.an_bits),
                    ap: f64::from_bits(d.ap_bits),
                };
                (
                    Some((
                        f64::from_bits(d.h_bits),
                        c,
                        previous.ok_or_else(invalid)?,
                        older,
                    )),
                    c.is_bdf2(),
                    c.is_bdf2() && d.previous_h_bits == Some(d.h_bits),
                )
            }
        };
        let tariff = if fixed_grid {
            640
        } else if bdf2 {
            512
        } else if history.is_some() || descriptor.mode == Mode::Event {
            320
        } else {
            256
        };
        let p = descriptor.source.nodes as usize;
        let devices = descriptor.source.devices;
        if u128::from(devices) * 5 != records.len() as u128
            || descriptor.source.nodes as u128 > usize::MAX as u128
        {
            return Err(invalid());
        }
        let mut m = PackedPhysicalMeter {
            witness,
            work: WorkPrepayV1::new(self, cancel),
            progress: PhysicalProgress::default(),
            stage: PS::SourceCheck,
            cancel,
        };
        let mut offset = 0usize;
        let mut has_diode = false;
        let floor = {
            let mut controlled_work = 0_u128;
            let mut branch = 0usize;
            for k in 0..devices {
                m.pay(Some(k), None, 16)?;
                if descriptor.mode == Mode::Event {
                    check_cancel(cancel).map_err(|error| m.fail(Some(k), PC::Ledger { error }))?;
                }
                let r = &records[5 * k as usize..5 * k as usize + 5];
                let kind =
                    super::context_mna_compile::static_topology_profile::<true>(p as u64, r, false)
                        .map_err(|_| m.fail(Some(k), PC::Invariant))?;
                if !matches!(r[0], 0..=10) {
                    return Err(m.fail(Some(k), PC::UnsupportedKind { tag: r[0] }));
                }
                has_diode |= kind == NativeMnaDeviceKind::Diode;
                let reading = match kind {
                    NativeMnaDeviceKind::Vccs => CONTROLLED_READING_COST,
                    NativeMnaDeviceKind::Vcvs => VCVS_READING_COST,
                    NativeMnaDeviceKind::Cccs => CCCS_READING_COST,
                    NativeMnaDeviceKind::Ccvs => CCVS_READING_COST,
                    NativeMnaDeviceKind::Diode => DIODE_PHYSICAL_COST,
                    _ => 0,
                };
                controlled_work = controlled_work
                    .checked_add(u128::from(reading))
                    .ok_or_else(|| m.fail(Some(k), PC::Invariant))?;
                offset = offset
                    .checked_add(kind.parameter_arity())
                    .filter(|&v| v <= parameters.len())
                    .ok_or_else(|| m.fail(Some(k), PC::Invariant))?;
                if kind.has_branch() {
                    if kinds.and_then(|v| v.get(branch)).copied() != Some(r[0]) {
                        return Err(m.fail(Some(k), PC::Invariant));
                    }
                    branch += 1;
                }
            }
            if offset != parameters.len()
                || branch != kinds.map_or(0, |v| v.len())
                || p.checked_add(branch) != Some(x.len())
            {
                return Err(m.fail(None, PC::Invariant));
            }
            let aggregate_work = if has_diode {
                u128::from(COMPENSATED_CATEGORY_DEVICE_COST) * u128::from(devices)
                    + u128::from(COMPENSATED_CATEGORY_FINAL_COST)
            } else {
                0
            };
            3 * p as u128
                + u128::from(tariff + D::COST) * u128::from(devices)
                + controlled_work
                + aggregate_work
                + 1
        };
        m.progress.lengths = [p as u64; 2];
        m.progress.requested = PHYSICAL_ROLES.map(|s| s.bytes(p as u64));
        m.stage = PS::AuditAdmit;
        let mut draft = PackedPhysicalDraft {
            res: PhaseReservation::new(self, &PHYSICAL_ROLES),
            kcl: None,
            scale: None,
        };
        draft
            .res
            .admit_stage::<2, 0>(
                [0, 1],
                m.progress.lengths,
                m.work.additional_needed(floor),
                cancel,
            )
            .map_err(|e| {
                m.progress.native(
                    PS::AuditAdmit,
                    e.role.map(|v| PR::ALL[v]),
                    e.phase,
                    e.error,
                    None,
                    m.work.receipt(),
                )
            })?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaPhysicalAfterReservation);
        m.stage = PS::Allocate;
        macro_rules! allocate_role {
            ($role:expr,$field:ident) => {{
                let (_, actual) =
                    allocate_shared(&draft.res, $role.op(), &mut draft.$field, cancel).map_err(
                        |e| {
                            m.progress.native(
                                PS::Allocate,
                                Some($role),
                                e.phase,
                                e.error,
                                e.actual,
                                m.work.receipt(),
                            )
                        },
                    )?;
                m.progress.actual[$role as usize] = Some(actual);
                #[cfg(test)]
                checkpoint(TestPoint::MnaPhysicalAfterNative {
                    role: $role,
                    actual_capacity_bytes: actual,
                    ptr: draft.$field.as_mut().unwrap().get_mut().as_ptr() as usize,
                });
            }};
        }
        allocate_role!(PR::Kcl, kcl);
        allocate_role!(PR::KclScale, scale);
        let kcl = draft.kcl.as_mut().unwrap().get_mut();
        let scale = draft.scale.as_mut().unwrap().get_mut();
        m.init(PR::Kcl, kcl, p, Stamp::default())?;
        m.init(PR::KclScale, scale, p, 0.)?;
        let mut powers = Powers::default();
        let mut energies = Energies::default();
        let mut diode = DiodePhysical::default();
        let mut g = fixed_grid.then(GEnergy::default);
        if has_diode {
            begin_compensated_categories(&mut powers, &mut energies, &mut diode, &mut g);
        }
        let mut max_storage = 0_f64;
        let mut max_voltage = 0_f64;
        let mut delta_h = 0.;
        m.stage = PS::Device;
        offset = 0;
        let mut next = p;
        let mut cursor = evaluation.drive().cursor();
        for k in 0..devices {
            m.pay(Some(k), None, tariff)?;
            let idx = Some(k);
            if descriptor.mode == Mode::Event {
                check_cancel(cancel).map_err(|error| m.fail(idx, PC::Ledger { error }))?;
            }
            if has_diode {
                m.pay(idx, None, COMPENSATED_CATEGORY_DEVICE_COST)?;
                check_cancel(cancel).map_err(|error| m.fail(idx, PC::Ledger { error }))?;
            }
            if k == 0
                && let Some((h, c, _, _)) = history
            {
                delta_h = physical_reciprocal_bound(h, c)
                    .map_err(|(code, msg)| m.phys(code, idx, msg))?;
            }
            let r = &records[5 * k as usize..5 * k as usize + 5];
            let (kind, f, t) = (r[0], r[1] as usize, r[2] as usize);
            macro_rules! packed_device {
                ($sense:expr, $controlled:literal) => {{
                    let parameter = if D::COST != 0 {
                        #[cfg(test)]
                        checkpoint(TestPoint::MnaDrivenBeforeCursorAction {
                            phase: NativeMnaDrivenCursorPhaseV1::Physical,
                            record: k,
                            cost: D::COST,
                            work: m.work.receipt(),
                        });
                        m.pay(Some(k), None, D::COST)?;
                        #[cfg(test)]
                        checkpoint(TestPoint::MnaDrivenAfterCursorAction {
                            phase: NativeMnaDrivenCursorPhaseV1::Physical,
                            record: k,
                            cost: D::COST,
                            work: m.work.receipt(),
                        });
                        check_cancel(cancel).map_err(|error| m.fail(idx, PC::Ledger { error }))?;
                        #[cfg(test)]
                        checkpoint(TestPoint::MnaDrivenBeforeCursorData {
                            phase: NativeMnaDrivenCursorPhaseV1::Physical,
                            record: k,
                            cost: D::COST,
                        });
                        check_cancel(cancel).map_err(|error| m.fail(idx, PC::Ledger { error }))?;
                        let (_selected, value) = cursor
                            .select(k, kind, Some(parameters[offset]))
                            .map_err(|_| m.fail(idx, PC::Invariant))?;
                        #[cfg(test)]
                        checkpoint(TestPoint::MnaDrivenAfterCursorData {
                            phase: NativeMnaDrivenCursorPhaseV1::Physical,
                            record: k,
                            tag: kind,
                            selected_index: _selected,
                            effective_bits: value.map(f64::to_bits),
                        });
                        value.ok_or_else(|| m.fail(idx, PC::Invariant))?
                    } else {
                        parameters[offset]
                    };
                    let initial = if matches!(kind, 4..=6) {
                        parameters[offset + 1]
                    } else {
                        0.
                    };
                    offset += if matches!(kind, 4..=6) { 2 } else { 1 };
                    let col = if matches!(kind, 1 | 4 | 5 | 7 | 9) {
                        let c = next;
                        next += 1;
                        Some(c)
                    } else {
                        None
                    };
                    if kind == 1 {
                        let relative = (|| -> Math<f64> {
                            let v = interval_voltage(x, f, t, p, F::StorageLaw)?;
                            let defect = v
                                .minus(Interval::point(parameter), F::StorageLaw)?
                                .abs_upper();
                            let scale = upward(
                                v.abs_upper(),
                                parameter.abs(),
                                F::StorageLaw,
                                "voltage-source local scale",
                            )?;
                            guard_relative(
                                defect,
                                scale,
                                F::StorageLaw,
                                "prescribed voltage source",
                            )
                        })()
                        .map_err(|(_, message)| m.fail(idx, PC::VoltageSourceLaw { message }))?;
                        max_voltage = max_voltage.max(relative);
                    }
                    if $controlled {
                        check_cancel(cancel).map_err(|error| m.fail(idx, PC::Ledger { error }))?;
                        if kind == 7 {
                            let relative =
                                vcvs_voltage_relative(x, f, t, $sense.pair(), p, parameter)
                                    .map_err(|(_, message)| {
                                        m.fail(idx, PC::VoltageSourceLaw { message })
                                    })?;
                            max_voltage = max_voltage.max(relative);
                        } else if kind == 9 {
                            let relative =
                                ccvs_voltage_relative(x, f, t, $sense.branch(), p, parameter)
                                    .map_err(|(_, message)| {
                                        m.fail(idx, PC::VoltageSourceLaw { message })
                                    })?;
                            max_voltage = max_voltage.max(relative);
                        }
                    }
                    if descriptor.mode == Mode::Event {
                        check_cancel(cancel).map_err(|error| m.fail(idx, PC::Ledger { error }))?;
                    }
                    if kind == 6 {
                        physical_diode_device(
                            &m,
                            idx,
                            f,
                            t,
                            p,
                            parameter,
                            initial,
                            x,
                            history,
                            kcl,
                            scale,
                            &mut powers,
                            &mut energies,
                            &mut diode,
                        )?;
                    } else {
                        physical_device(
                            &m,
                            idx,
                            kind,
                            f,
                            t,
                            p,
                            parameter,
                            initial,
                            col,
                            x,
                            if descriptor.mode == Mode::Event {
                                PhysicalPhase::Event(previous.expect("actual bound event history"))
                            } else {
                                history.map_or(PhysicalPhase::Initial, PhysicalPhase::Interval)
                            },
                            fixed_grid,
                            delta_h,
                            kcl,
                            scale,
                            &mut powers,
                            &mut energies,
                            &mut g,
                            &mut max_storage,
                            $sense,
                        )?;
                        #[cfg(test)]
                        if kind == 10 && parameter == 0. {
                            checkpoint(TestPoint::MnaPhysicalOpenConductanceNoOp {
                                record: k,
                                raw_bits: parameter.to_bits(),
                            });
                        }
                    }
                }};
            }
            if kind == 6 {
                m.pay(idx, None, DIODE_PHYSICAL_COST)?;
                check_cancel(cancel).map_err(|error| m.fail(idx, PC::Ledger { error }))?;
                packed_device!(NoSense, false);
            } else if matches!(kind, 3 | 7) {
                m.pay(
                    idx,
                    None,
                    if kind == 7 {
                        VCVS_READING_COST
                    } else {
                        CONTROLLED_READING_COST
                    },
                )?;
                check_cancel(cancel).map_err(|error| m.fail(idx, PC::Ledger { error }))?;
                let sense = ControlledSense([r[3] as usize, r[4] as usize]);
                packed_device!(sense, true);
            } else if matches!(kind, 8 | 9) {
                m.pay(
                    idx,
                    None,
                    if kind == 8 {
                        CCCS_READING_COST
                    } else {
                        CCVS_READING_COST
                    },
                )?;
                check_cancel(cancel).map_err(|error| m.fail(idx, PC::Ledger { error }))?;
                let measured = native_measured_branch_column(p, x.len(), r[3])
                    .ok_or_else(|| m.fail(idx, PC::Invariant))?;
                let sense = BranchSense(measured);
                packed_device!(sense, true);
            } else {
                packed_device!(NoSense, false);
            }
        }
        if !cursor.finished() {
            return Err(m.fail(None, PC::Invariant));
        }
        m.stage = PS::Kcl;
        let mut max_kcl = 0_f64;
        let mut max_kcl_relative = 0_f64;
        for i in 0..p {
            m.pay(Some(i as u64), None, 1)?;
            if descriptor.mode == Mode::Event {
                check_cancel(cancel)
                    .map_err(|error| m.fail(Some(i as u64), PC::Ledger { error }))?;
            }
            let (a, r) = physical_kcl(&m, Some(i as u64), i, kcl, scale)?;
            max_kcl = max_kcl.max(a);
            max_kcl_relative = max_kcl_relative.max(r);
        }
        m.stage = PS::Balance;
        m.pay(None, None, 1)?;
        if descriptor.mode == Mode::Event {
            check_cancel(cancel).map_err(|error| m.fail(None, PC::Ledger { error }))?;
        }
        if has_diode {
            m.pay(None, None, COMPENSATED_CATEGORY_FINAL_COST)?;
            check_cancel(cancel).map_err(|error| m.fail(None, PC::Ledger { error }))?;
            finish_compensated_categories(&mut powers, &mut energies, &mut diode, &mut g)
                .map_err(|(code, msg)| m.phys(code, None, msg))?;
        }
        let diode_contribution = (diode.count != 0).then_some(&diode);
        let (power_balance, energy) = physical_balance(
            &m,
            &powers,
            &energies,
            diode_contribution,
            g,
            history.is_some(),
            bdf2,
            delta_h,
        )?;
        let physical = NativeMnaPhysicalReceiptV1 {
            max_kcl_a: max_kcl,
            max_kcl_relative,
            max_voltage_source_relative: max_voltage,
            max_storage_relative: max_storage,
            source_delivered_w: powers.source.value,
            resistor_absorbed_w: powers.resistor.value,
            capacitor_absorbed_w: powers.capacitor.value,
            inductor_absorbed_w: powers.inductor.value,
            power_balance_w: power_balance,
            capacitor_stored_j: powers.capacitor_e.value,
            inductor_stored_j: powers.inductor_e.value,
            energy,
            diode: diode_contribution.map(|d| NativeMnaDiodeContributionV1 {
                device_count: d.count,
                absorbed_w: d.power.value,
                interval_work_j: history.map(|_| d.work.value),
            }),
        };
        let progress = m.progress;
        let before = m.work.receipt();
        #[cfg(test)]
        checkpoint(TestPoint::MnaPhysicalBeforeSeal);
        let work = m
            .work
            .seal()
            .map_err(|error| progress.fail(PS::Seal, None, PC::Ledger { error }, before))?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaPhysicalAfterSeal { work });
        macro_rules! release_role {
            ($role:expr,$field:ident) => {{
                #[cfg(test)]
                checkpoint(TestPoint::MnaPhysicalBeforeRelease { role: $role });
                release_scratch_shared(
                    &mut draft.res,
                    $role.op(),
                    &mut draft.$field,
                    progress.actual[$role as usize],
                    cancel,
                )
                .map_err(|e| {
                    progress.native(PS::Release, Some($role), e.phase, e.error, e.actual, work)
                })?;
                #[cfg(test)]
                checkpoint(TestPoint::MnaPhysicalAfterRelease { role: $role });
            }};
        }
        release_role!(PR::Kcl, kcl);
        release_role!(PR::KclScale, scale);
        check_cancel(cancel)
            .map_err(|error| progress.fail(PS::Release, None, PC::Ledger { error }, work))?;
        let mut distinct_history_bytes = 0;
        if let Some(a) = pins[0] {
            distinct_history_bytes += u128::from(a.capacity_bytes());
        }
        if let Some(b) = pins[1]
            && pins[0].is_none_or(|a| a.owner_id() != b.owner_id())
        {
            distinct_history_bytes += u128::from(b.capacity_bytes());
        }
        Ok(NativeMnaPhysicalAuditReceiptV1 {
            descriptor,
            lengths: progress.lengths,
            requested_bytes: progress.requested,
            actual_capacity_bytes: progress.actual.map(|v| v.unwrap()),
            history_owner_ids: descriptor.history_owner_ids,
            distinct_history_bytes,
            work,
            physical,
        })
    }
}

// Packed diagnostic has no retained linear-solver frame, no frozen
// coefficient reconstruction or output owner. Authentication is sequential
// with the actual two-role working set. ContextInner is one allocation.
const PHYSICAL_VIEW_BYTES: usize =
    size_of::<super::context_mna_structure::NativeMnaEvaluationView>()
        + size_of::<&NativeMnaEvaluationV1>()
        + size_of::<&JobBudgetV1>()
        + size_of::<&AtomicBool>()
        + size_of::<NativeMnaEvaluationDescriptorV1>()
        + size_of::<&NativeMnaStructureV1>()
        + size_of::<[Option<&PinnedF64V1>; 2]>()
        + size_of::<Option<PhysicalHistory>>()
        + size_of::<[&[u64]; 2]>()
        + size_of::<[&[f64]; 2]>()
        + size_of::<[Option<&[f64]>; 2]>()
        + size_of::<Option<&[u64]>>()
        + size_of::<[usize; 16]>()
        + size_of::<bool>(); // paid diode presence census
const PHYSICAL_ACTIVE_BYTES: usize = size_of::<ContextInner>()
    + PHYSICAL_VIEW_BYTES
    + size_of::<PackedPhysicalMeter>()
    + size_of::<PackedPhysicalDraft>();
const PHYSICAL_COMMON_BYTES: usize =
    PHYSICAL_ACTIVE_BYTES + size_of::<NativeMnaPhysicalAuditErrorV1>();
// SourceCheck happens before the Draft exists. The controlled-work
// accumulator survives each actual scan action and is consumed in the floor.
const PHYSICAL_SOURCE_SCAN_OUTER_BYTES: usize = size_of::<ContextInner>()
    + PHYSICAL_VIEW_BYTES
    + size_of::<PackedPhysicalMeter>()
    + size_of::<NativeMnaPhysicalAuditErrorV1>()
    + size_of::<u128>() // paid controlled-work floor accumulator
    + 2 * size_of::<usize>() // offset, branch
    + size_of::<std::ops::Range<u64>>()
    + size_of::<u64>(); // current record
const PHYSICAL_SOURCE_SCAN_PAID_BYTES: usize = size_of::<&mut PackedPhysicalMeter>()
    + size_of::<Option<u64>>()
    + size_of::<Option<PR>>()
    + size_of::<u64>()
    + size_of::<&mut WorkPrepayV1>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<E>()
    + size_of::<[u128; 12]>();
const PHYSICAL_SOURCE_SCAN_KIND_BYTES: usize = size_of::<&[u64]>()
    + size_of::<NativeMnaDeviceKind>()
    + max_role(
        size_of::<u64>()
            + size_of::<&[u64]>()
            + size_of::<bool>()
            + size_of::<
                std::result::Result<
                    NativeMnaDeviceKind,
                    super::context_mna_compile::StaticSourceIssue,
                >,
            >(),
        max_role(
            size_of::<u64>() + size_of::<Option<u128>>(), // selected reading cost, checked sum
            max_role(size_of::<Option<u64>>(), size_of::<Option<usize>>()),
        ),
    );
// After the scan, the range/index and topology result are gone. The
// floor's u128 partial sum and two product operands are simultaneous;
// the paid controlled-work accumulator is consumed before the reservation.
const PHYSICAL_SOURCE_FLOOR_BYTES: usize = size_of::<ContextInner>()
    + PHYSICAL_VIEW_BYTES
    + size_of::<PackedPhysicalMeter>()
    + size_of::<u128>() // paid controlled-work floor accumulator
    + 2 * size_of::<usize>() // offset, branch
    + size_of::<u128>() // compensated aggregate work
    + 3 * size_of::<u128>(); // partial sum and two product operands
const PHYSICAL_SOURCE_SCAN_BYTES: usize = max_role(
    PHYSICAL_SOURCE_SCAN_OUTER_BYTES
        + max_role(
            PHYSICAL_SOURCE_SCAN_PAID_BYTES,
            PHYSICAL_SOURCE_SCAN_KIND_BYTES,
        ),
    PHYSICAL_SOURCE_FLOOR_BYTES,
);
const PHYSICAL_ADMIT_BYTES: usize = PHYSICAL_COMMON_BYTES
    + size_of::<MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<ReservationEntry>()
    + size_of::<StageFailure>()
    + size_of::<[usize; 24]>();
// Each allocation is sequential: the actual NativeBuffer lives in the
// Draft (never a second buffer); only the borrow and the immediate
// NativeBuffer::new move accompany native_reserve. Ledger before_native
// and inspect_actual do not coexist with allocator or mapped error.
const PHYSICAL_ALLOCATE_CALL_BYTES: usize = size_of::<RoleOp>()
    + size_of::<RoleSpec>()
    + size_of::<RoleFailure>()
    + size_of::<&mut Option<NativeBuffer<Stamp>>>()
    + size_of::<&mut Vec<Stamp>>()
    + size_of::<[u128; 4]>()
    + size_of::<[usize; 8]>();
const PHYSICAL_BEFORE_NATIVE_BYTES: usize = size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<RoleRecord>()
    + size_of::<ReservationEntry>()
    + size_of::<[usize; 8]>();
const PHYSICAL_ACTUAL_BYTES: usize = size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<Reservation<'static>>()
    + 2 * size_of::<ReservationEntry>()
    + size_of::<ResolvedResourcePolicyV1>()
    + size_of::<&JobEntry>()
    + size_of::<&mut JobEntry>()
    + size_of::<E>()
    + size_of::<[u128; 8]>()
    + size_of::<[usize; 12]>();
const PHYSICAL_NATIVE_RESERVE_BYTES: usize = max_role(
    size_of::<NativeBuffer<Stamp>>(),
    size_of::<NativeBuffer<f64>>(),
) + size_of::<&mut Vec<Stamp>>()
    + size_of::<[usize; 12]>();
const PHYSICAL_ALLOCATE_BYTES: usize = max_role(
    PHYSICAL_ACTIVE_BYTES
        + PHYSICAL_ALLOCATE_CALL_BYTES
        + max_role(
            PHYSICAL_BEFORE_NATIVE_BYTES,
            max_role(PHYSICAL_ACTUAL_BYTES, PHYSICAL_NATIVE_RESERVE_BYTES),
        ),
    PHYSICAL_COMMON_BYTES
        + size_of::<RoleFailure>()
        + size_of::<PhysicalProgress>()
        + size_of::<WorkPrepayReceiptV1>(),
);
const PHYSICAL_LOOP_BYTES: usize = PHYSICAL_COMMON_BYTES
    + size_of::<DiodePhysical>()
    + size_of::<Powers>()
    + size_of::<Energies>()
    + size_of::<Option<GEnergy>>()
    + size_of::<&mut [Stamp]>()
    + size_of::<&mut [f64]>()
    + size_of::<[usize; 32]>();
const PHYSICAL_PAID_BYTES: usize = PHYSICAL_LOOP_BYTES
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<E>()
    + size_of::<[u128; 12]>();
// Event continuity has two outward intervals plus the signed difference;
// unlike the existing implicit witness it carries no older state or energy data.
const EVENT_STORAGE_ARITHMETIC_BYTES: usize = size_of::<PhysicalPhase>()
    + RLC_RAW_VOLTAGE_DELTA_BYTES
    + 4 * size_of::<Interval>()
    + size_of::<[f64; 4]>();
const _: () = assert!(
    EVENT_STORAGE_ARITHMETIC_BYTES
        <= RLC_RAW_VOLTAGE_DELTA_BYTES
            + size_of::<StorageLawWitness>()
            + 16 * size_of::<Interval>()
);
const PHYSICAL_ARITHMETIC_BYTES: usize = PHYSICAL_LOOP_BYTES
    + max_role(
        RLC_RAW_VOLTAGE_DELTA_BYTES + size_of::<StorageLawWitness>() + 16 * size_of::<Interval>(),
        size_of::<Bdf2StorageStep>() + 32 * size_of::<Interval>() + size_of::<StorageLawWitness>(),
    )
    + size_of::<[u128; 12]>()
    + size_of::<[usize; 12]>();
// The additional controlled debit precedes the pair. Only the genuine
// controlled lane retains that pair across cursor authorization/data and
// the final cancellation check. The normal meter/ledger scope stays shared.
// Second FastTwoSum retains only its true signed residual uncertainty.
// All category stamps themselves live once in PHYSICAL_LOOP_BYTES.
const PHYSICAL_CERTIFIED_CATEGORY_ARITHMETIC_BYTES: usize = PHYSICAL_LOOP_BYTES
    + size_of::<[&mut Stamp; 7]>()
    + size_of::<&mut Powers>()
    + size_of::<&mut Energies>()
    + size_of::<&mut DiodePhysical>()
    + size_of::<&mut Option<GEnergy>>()
    + size_of::<&mut Stamp>()
    + size_of::<[f64; 10]>()
    + size_of::<&str>()
    + size_of::<Result<(f64, f64), String>>()
    + size_of::<Math<()>>()
    + size_of::<std::array::IntoIter<&mut Stamp, 7>>();
const PHYSICAL_DIODE_ARITHMETIC_BYTES: usize = PHYSICAL_LOOP_BYTES
    + size_of::<&PackedPhysicalMeter>()
    + size_of::<Option<u64>>()
    + size_of::<[usize; 3]>()
    + size_of::<[f64; 2]>()
    + size_of::<&[f64]>()
    + size_of::<Option<PhysicalHistory>>()
    + size_of::<&mut [Stamp]>()
    + size_of::<&mut [f64]>()
    + size_of::<&mut Powers>()
    + size_of::<&mut Energies>()
    + size_of::<&mut DiodePhysical>()
    + max_role(
        NATIVE_DIODE_ROLE_BYTES,
        size_of::<[Interval; 4]>() + size_of::<[f64; 8]>() + size_of::<Math<f64>>(),
    );
const PHYSICAL_CONTROLLED_PAID_BYTES: usize = max_role(
    PHYSICAL_PAID_BYTES + size_of::<&[u64]>() + size_of::<Option<u64>>(),
    PHYSICAL_PAID_BYTES + size_of::<ControlledSense>(),
);
const PHYSICAL_CONTROLLED_CANCEL_CALL_BYTES: usize = size_of::<&AtomicBool>()
    + max_role(
        size_of::<Result<(), E>>(),
        size_of::<E>()
            + size_of::<&PackedPhysicalMeter>()
            + size_of::<Option<u64>>()
            + size_of::<PC>(),
    );
// Before the pair exists the source record is still borrowed. At the
// later cancellation check, the pair and selected parameter/initial/col
// are live; the source record is no longer needed.
const PHYSICAL_CONTROLLED_CANCEL_BYTES: usize = PHYSICAL_LOOP_BYTES
    + PHYSICAL_CONTROLLED_CANCEL_CALL_BYTES
    + max_role(
        size_of::<&[u64]>() + size_of::<Option<u64>>(),
        size_of::<ControlledSense>() + 2 * size_of::<f64>() + size_of::<Option<usize>>(),
    );
// One common device body; the pair is moved into its actual typed lane
// and forwarded by value to the linear measurement helper. No new owner,
// no extra physical accumulation layer and no storage interval lane here.
const PHYSICAL_CONTROLLED_DEVICE_ARGS_BYTES: usize = size_of::<&PackedPhysicalMeter>()
    + size_of::<Option<u64>>()
    + size_of::<u64>()
    + 3 * size_of::<usize>()
    + 3 * size_of::<f64>()
    + size_of::<Option<usize>>()
    + size_of::<&[f64]>()
    + size_of::<Option<PhysicalHistory>>()
    + size_of::<bool>()
    + size_of::<&mut [Stamp]>()
    + size_of::<&mut [f64]>()
    + size_of::<&mut Powers>()
    + size_of::<&mut Energies>()
    + size_of::<&mut Option<GEnergy>>()
    + size_of::<&mut f64>()
    + size_of::<ControlledSense>();
// Actual post-reading common physical paths. The measured record and
// voltage/current/power are kept while accumulation is in progress;
// the reading helper's Slot no longer exists.
const CONTROLLED_MEASURED_BYTES: usize =
    size_of::<crate::physics::NativeRlcReading>() + 3 * size_of::<f64>();
const CONTROLLED_FINITE_CALL_BYTES: usize =
    size_of::<f64>() + size_of::<F>() + size_of::<&str>() + size_of::<Math<f64>>();
const CONTROLLED_ADD_STAMP_BYTES: usize = size_of::<&mut Stamp>()
    + size_of::<f64>()
    + size_of::<F>()
    + size_of::<&str>()
    + max_role(
        // stamp_sum's reborrow, input/label, hi/lo/sum/rem/loss and
        // its actual finite() call, with no second Stamp owner.
        size_of::<&mut Stamp>()
            + size_of::<f64>()
            + size_of::<&str>()
            + 8 * size_of::<f64>() // actual secondary category sum/tail residual when active
            + size_of::<f64>()
            + size_of::<&str>()
            + size_of::<std::result::Result<f64, String>>(),
        size_of::<std::result::Result<(), String>>() + size_of::<Math<()>>(),
    );
const CONTROLLED_UPWARD_BYTES: usize = 2 * size_of::<f64>()
    + size_of::<F>()
    + size_of::<&str>()
    + max_role(
        // upper_stamp_sum and Two::sum's a,b,z,v and returned (sum,rem).
        2 * size_of::<f64>() + 4 * size_of::<f64>() + size_of::<(f64, f64)>(),
        CONTROLLED_FINITE_CALL_BYTES,
    );
const CONTROLLED_MAP_ERROR_BYTES: usize = size_of::<(F, String)>()
    + size_of::<&PackedPhysicalMeter>()
    + size_of::<Option<u64>>()
    + size_of::<PC>();
const CONTROLLED_KCL_BYTES: usize = size_of::<&PackedPhysicalMeter>()
    + size_of::<Option<u64>>()
    + 3 * size_of::<usize>()
    + size_of::<f64>()
    + size_of::<&mut [Stamp]>()
    + size_of::<&mut [f64]>()
    + size_of::<std::array::IntoIter<(usize, f64), 2>>()
    + size_of::<(usize, f64)>()
    + max_role(
        max_role(CONTROLLED_ADD_STAMP_BYTES, CONTROLLED_UPWARD_BYTES),
        CONTROLLED_MAP_ERROR_BYTES,
    );
const CONTROLLED_POWER_BYTES: usize = max_role(
    max_role(CONTROLLED_ADD_STAMP_BYTES, CONTROLLED_UPWARD_BYTES),
    CONTROLLED_MAP_ERROR_BYTES,
);
// Interval::times actual alternatives: exact-product proof or
// four corner products with an owning array iterator, then outward
// bounds; Interval::error forwards to minus/plus instead. No interval
// scratch array exists outside this arithmetic call.
const CONTROLLED_EXACT_PRODUCT_BYTES: usize = 3 * size_of::<f64>()
    + 3 * size_of::<(bool, u64, usize)>()
    + size_of::<u128>()
    + 2 * size_of::<u32>();
const CONTROLLED_INTERVAL_OUTWARD_BYTES: usize =
    2 * size_of::<f64>() + size_of::<F>() + CONTROLLED_FINITE_CALL_BYTES + size_of::<Interval>();
const CONTROLLED_INTERVAL_TIMES_BYTES: usize = 2 * size_of::<Interval>()
    + size_of::<F>()
    + max_role(
        size_of::<f64>() + CONTROLLED_EXACT_PRODUCT_BYTES,
        max_role(
            size_of::<[f64; 4]>()
                + size_of::<std::array::IntoIter<f64, 4>>()
                + size_of::<f64>()
                + CONTROLLED_FINITE_CALL_BYTES,
            size_of::<[f64; 4]>() + 2 * size_of::<f64>() + CONTROLLED_INTERVAL_OUTWARD_BYTES,
        ),
    );
const CONTROLLED_INTERVAL_ERROR_BYTES: usize = size_of::<Interval>() + size_of::<f64>() + size_of::<F>()
    + 2 * (2 * size_of::<Interval>() + size_of::<F>()) // minus then plus
    + max_role(
        // exact_subtract -> finite_sum_with_roundoff: a,b; hi,lo,sum,rem.
        2 * size_of::<f64>() + 6 * size_of::<f64>()
            + size_of::<Option<(f64, f64)>>(),
        CONTROLLED_INTERVAL_OUTWARD_BYTES,
    );
const CONTROLLED_ENERGY_BYTES: usize = size_of::<f64>() // h
    + max_role(
        3 * size_of::<f64>() + size_of::<&str>() + CONTROLLED_FINITE_CALL_BYTES,
        size_of::<f64>() // work
            + max_role(
                CONTROLLED_POWER_BYTES,
                max_role(
                    // Real intermediate Result and captured current/work
                    // across successive primitive interval operations.
                    size_of::<Math<Interval>>() + size_of::<&f64>()
                        + max_role(CONTROLLED_INTERVAL_TIMES_BYTES, CONTROLLED_INTERVAL_ERROR_BYTES),
                    // Work and primitive precede allow; allow is then
                    // added to aggregate allowance through upward.
                    size_of::<f64>() + max_role(
                        3 * size_of::<f64>() + size_of::<F>() + size_of::<&str>()
                            + CONTROLLED_FINITE_CALL_BYTES,
                        size_of::<f64>() + CONTROLLED_POWER_BYTES,
                    ),
                ),
            ),
    );
const PHYSICAL_CONTROLLED_ARITHMETIC_BYTES: usize = PHYSICAL_LOOP_BYTES
    + PHYSICAL_CONTROLLED_DEVICE_ARGS_BYTES
    + max_role(
        max_role(
            NATIVE_CONTROLLED_READING_ROLE_BYTES,
            max_role(
                NATIVE_VCVS_READING_ROLE_BYTES,
                crate::physics::NATIVE_CURRENT_CONTROLLED_READING_ROLE_BYTES,
            ),
        ),
        max_role(
            CONTROLLED_MEASURED_BYTES
                + max_role(
                    CONTROLLED_KCL_BYTES,
                    max_role(CONTROLLED_POWER_BYTES, CONTROLLED_ENERGY_BYTES),
                ),
            size_of::<String>() + size_of::<F>() + size_of::<PC>(),
        ),
    );
// VCVS voltage-law audit runs before physical_device, so its interval
// arguments and intermediate enclosure are not simultaneously live with
// the physical reading Slot, KCL, or energy phase.
const VCVS_VOLTAGE_LAW_BYTES: usize = PHYSICAL_LOOP_BYTES
    + size_of::<&[f64]>()
    + 3 * size_of::<usize>()
    + size_of::<[usize; 2]>()
    + size_of::<f64>()
    + size_of::<ControlledSense>()
    + 2 * size_of::<Interval>() // actual output interval plus sensed/imposed
    + max_role(
        CONTROLLED_INTERVAL_TIMES_BYTES,
        max_role(
            CONTROLLED_INTERVAL_ERROR_BYTES,
            max_role(
                CONTROLLED_UPWARD_BYTES + size_of::<f64>(),
                // actual guard_relative: defect, scale, label/code,
                // threshold, and checked relative result.
                3 * size_of::<f64>() + size_of::<F>() + size_of::<&str>()
                    + CONTROLLED_FINITE_CALL_BYTES + size_of::<Math<f64>>(),
            ),
        ),
    )
    + CONTROLLED_MAP_ERROR_BYTES;

// CCVS uses one genuine measured current (point interval) rather than
// two sense-node reads. Its scalar voltage-law arguments are bounded by
// the same VCVS role with one fewer usize and no extra pair.
const CCVS_VOLTAGE_LAW_BYTES: usize = VCVS_VOLTAGE_LAW_BYTES;
// The actual release takes one raw NativeBuffer out of its Draft slot;
// the other slot remains live. Error unwinding may also have the
// generic optional pending Arc (always None here). The moved buffer
// is dropped before release_roles locks the ledger.
const PHYSICAL_DROP_BUFFER_BYTES: usize = size_of::<RoleOp>()
    + max_role(
        size_of::<Option<NativeBuffer<Stamp>>>(),
        size_of::<Option<NativeBuffer<f64>>>(),
    )
    + size_of::<&mut Option<NativeBuffer<Stamp>>>()
    + size_of::<Option<Arc<OwnerInner<f64>>>>()
    + size_of::<[usize; 8]>();
const PHYSICAL_RELEASE_ROLES_BYTES: usize = size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<[Option<(Key, Key)>; 2]>()
    + max_role(
        size_of::<RoleRecord>()
            + size_of::<RoleSpec>()
            + size_of::<ReservationEntry>()
            + size_of::<&OwnerEntry>()
            + size_of::<&PinEntry>()
            + size_of::<[usize; 12]>(),
        max_role(
            size_of::<JobEntry>()
                + size_of::<&mut JobEntry>()
                + size_of::<[u64; 6]>()
                + size_of::<[usize; 4]>(),
            size_of::<E>(),
        ),
    );
const PHYSICAL_RELEASE_CALL_BYTES: usize = size_of::<RoleOp>()
    + size_of::<RoleFailure>()
    + size_of::<Option<u64>>()
    + size_of::<[usize; 8]>()
    + max_role(PHYSICAL_DROP_BUFFER_BYTES, PHYSICAL_RELEASE_ROLES_BYTES);
const PHYSICAL_ERROR_DROP_BYTES: usize =
    PHYSICAL_COMMON_BYTES + max_role(PHYSICAL_DROP_BUFFER_BYTES, PHYSICAL_RELEASE_ROLES_BYTES);
const PHYSICAL_RELEASE_BYTES: usize = size_of::<ContextInner>()
    + PHYSICAL_VIEW_BYTES
    + size_of::<PackedPhysicalDraft>()
    + size_of::<PhysicalProgress>()
    + size_of::<NativeMnaPhysicalReceiptV1>()
    + 2 * size_of::<WorkPrepayReceiptV1>()
    + max_role(
        PHYSICAL_RELEASE_CALL_BYTES,
        size_of::<NativeMnaPhysicalAuditErrorV1>() + size_of::<RoleFailure>(),
    )
    + size_of::<[usize; 16]>();
const PHYSICAL_RETURN_BYTES: usize = max_role(
    PHYSICAL_RELEASE_BYTES,
    size_of::<ContextInner>()
        + PHYSICAL_VIEW_BYTES
        + size_of::<PackedPhysicalDraft>()
        + size_of::<PhysicalProgress>()
        + size_of::<NativeMnaPhysicalReceiptV1>()
        + size_of::<WorkPrepayReceiptV1>()
        + size_of::<PA<NativeMnaPhysicalAuditReceiptV1>>()
        + size_of::<[usize; 16]>(),
);
pub const NATIVE_MNA_PHYSICAL_METADATA_ROLES_V1: [usize; 7] = [
    max_role(
        super::context_mna_correction::MNA_CORRECTION_METADATA_ROLES_V1[0],
        size_of::<NativeMnaCorrectionErrorV1>()
            + size_of::<NativeMnaPhysicalAuditErrorV1>()
            + size_of::<&NativeMnaEvaluationV1>()
            + size_of::<[usize; 8]>(),
    ),
    max_role(PHYSICAL_SOURCE_SCAN_BYTES, PHYSICAL_ADMIT_BYTES),
    PHYSICAL_ALLOCATE_BYTES,
    max_role(
        PHYSICAL_CONTROLLED_PAID_BYTES,
        PHYSICAL_CONTROLLED_CANCEL_BYTES,
    ),
    max_role(
        max_role(
            PHYSICAL_CERTIFIED_CATEGORY_ARITHMETIC_BYTES,
            max_role(PHYSICAL_ARITHMETIC_BYTES, PHYSICAL_DIODE_ARITHMETIC_BYTES),
        ),
        max_role(
            PHYSICAL_CONTROLLED_ARITHMETIC_BYTES,
            max_role(VCVS_VOLTAGE_LAW_BYTES, CCVS_VOLTAGE_LAW_BYTES),
        ),
    ),
    PHYSICAL_ERROR_DROP_BYTES,
    PHYSICAL_RETURN_BYTES,
];
const _: () = {
    let mut i = 0;
    while i < NATIVE_MNA_PHYSICAL_METADATA_ROLES_V1.len() {
        assert!(NATIVE_MNA_PHYSICAL_METADATA_ROLES_V1[i] <= SHELL_BYTES as usize);
        i += 1;
    }
};

fn equation_probe_layout(
    source: &SourcePins<'_>,
    history: NativeRlcHistoryV1<'_, '_>,
) -> NativeRlcEquationProbeLayoutV1 {
    let n = source.receipt.unknowns;
    let p = source.receipt.nodes;
    let (history_owner_ids, distinct_history_bytes) = history.owner_info();
    NativeRlcEquationProbeLayoutV1 {
        lengths: [n, n, p, p],
        requested_bytes: [
            u128::from(n) * size_of::<Stamp>() as u128,
            u128::from(n) * 8,
            u128::from(p) * size_of::<Stamp>() as u128,
            u128::from(p) * 8,
        ],
        history_owner_ids,
        distinct_history_bytes,
    }
}
#[derive(Default)]
struct EquationMerit {
    lower: f64,
    upper: f64,
    violations: u64,
}
fn audited_stamp_interval(s: Stamp, code: F) -> Math<Interval> {
    if s.error == 0. {
        return Ok(Interval::point(s.value));
    }
    Ok(Interval {
        lo: -finite_guard(upper_stamp_sum(-s.value, s.error), code, "equation lower")?,
        hi: finite_guard(upper_stamp_sum(s.value, s.error), code, "equation upper")?,
    })
}
fn relative_endpoint(v: f64, scale: f64, upper: bool, code: F) -> Math<f64> {
    if v == 0. {
        return Ok(0.);
    }
    let q = finite_guard(v / scale, code, "equation relative bound")?;
    if super::context_gmres::exact_product_equal(q, scale, v) {
        return Ok(q);
    }
    if upper {
        finite_guard(q.next_up(), code, "equation upper bound")
    } else {
        Ok(q.next_down().max(0.))
    }
}
fn record_equation(merit: &mut EquationMerit, signed: Interval, scale: f64, code: F) -> Math<bool> {
    let upper = signed.abs_upper();
    if !scale.is_finite() || scale < 0. {
        return Err(math_err(code, "equation scale"));
    }
    if scale == 0. {
        if upper == 0. {
            return Ok(false);
        }
        return Err(math_err(code, "zero-scale equation residual"));
    }
    let lower = if signed.lo <= 0. && signed.hi >= 0. {
        0.
    } else {
        signed.lo.abs().min(signed.hi.abs())
    };
    merit.lower = merit
        .lower
        .max(relative_endpoint(lower, scale, false, code)?);
    merit.upper = merit
        .upper
        .max(relative_endpoint(upper, scale, true, code)?);
    let violates = upper > REL * scale;
    merit.violations += u64::from(violates);
    Ok(violates)
}
#[cfg(test)]
pub(crate) struct RlcEquationProbeObservationV1<'a> {
    pub phase: P,
    pub stage: S,
    pub kind: NativeRlcEquationProbeKindV1,
    pub candidate: &'a [f64],
    pub centers: &'a [f64],
    pub lower: &'a [f64],
    pub upper: &'a [f64],
    pub scale: &'a [f64],
    pub normalized_rhs: Option<&'a [f64]>,
    pub layout: &'a NativeRlcEquationProbeLayoutV1,
    pub receipt: &'a NativeRlcEquationProbeReceiptV1,
}
#[cfg(test)]
type EquationProbeObserver = Option<Box<dyn for<'a> FnMut(RlcEquationProbeObservationV1<'a>)>>;
#[cfg(test)]
thread_local! {pub(crate) static TEST_RLC_EQUATION_PROBE:std::cell::RefCell<EquationProbeObserver>=const{std::cell::RefCell::new(None)};}
#[allow(clippy::too_many_arguments)]
fn equation_probe(
    job: &JobBudgetV1,
    phase: P,
    kind: NativeRlcEquationProbeKindV1,
    source: &SourcePins<'_>,
    a: &CanonicalCscViewV1<'_>,
    b: &PinnedF64V1<'_>,
    row_scale: &PinnedF64V1<'_>,
    interval: NativeInterval<'_, '_>,
    layout: &NativeRlcEquationProbeLayoutV1,
    x: &[f64],
    w: super::context_gmres::EquationWitnessMut<'_>,
    rhs: &mut [f64],
    cancel: &AtomicBool,
) -> A<NativeRlcEquationProbeReceiptV1> {
    let stage = match kind {
        NativeRlcEquationProbeKindV1::Current => S::EquationProbeCurrent,
        NativeRlcEquationProbeKindV1::Proposed => S::EquationProbeProposed,
        NativeRlcEquationProbeKindV1::Retained => S::EquationProbeRetained,
        NativeRlcEquationProbeKindV1::RowProposal(_) => S::EquationProbeRowProposal,
    };
    let mut m = Meter::new(job, cancel, phase, stage);
    let cr = &source.receipt;
    let (n, p) = (cr.unknowns as usize, cr.nodes as usize);
    let super::context_gmres::EquationWitnessMut {
        centers,
        lower,
        upper,
        scale: chosen,
    } = w;
    if *layout != equation_probe_layout(source, interval.history)
        || [
            x.len(),
            centers.len(),
            lower.len(),
            upper.len(),
            chosen.len(),
            rhs.len(),
            row_scale.as_slice().len(),
        ]
        .into_iter()
        .any(|v| v != n)
    {
        return Err(m.phys(F::Invariant, None, "P_MNA equation probe layout".into()));
    }
    let (ResidualMethod::Implicit(c), Some(old)) =
        (interval.evaluation.method, interval.evaluation.old)
    else {
        return Err(m.phys(F::Invariant, None, "P_MNA equation probe history".into()));
    };
    let older = interval.evaluation.older;
    #[cfg(test)]
    checkpoint(TestPoint::RlcBeforeEquationProbe {
        phase,
        stage,
        kind,
        candidate_ptr: x.as_ptr() as usize,
        len: n as u64,
        witness_ptrs: [
            centers.as_ptr() as usize,
            lower.as_ptr() as usize,
            upper.as_ptr() as usize,
            chosen.as_ptr() as usize,
        ],
        rhs_ptr: rhs.as_ptr() as usize,
    });
    observe_history(phase, stage, interval.history);
    let tariff: u64 = if c.is_bdf2() { 512 } else { 384 };
    let mut d = Draft::new(
        job,
        &AUDIT,
        &PROBE_ROLES,
        Group::EquationProbe,
        phase,
        stage,
    );
    d.admit::<4, 0>(
        &m,
        [0, 1, 2, 3],
        layout.lengths,
        3 * n as u128 + 2 * p as u128 + u128::from(tariff) * cr.devices as u128,
        cancel,
    )?;
    for r in 0..4 {
        d.allocate(&m, r, cancel)?;
    }
    if d.lengths != layout.lengths || d.requested != layout.requested_bytes {
        return Err(m.phys(
            F::Invariant,
            None,
            "P_MNA actual equation probe layout".into(),
        ));
    }
    let actual_capacity_bytes = d.actual.map(|q| q.unwrap());
    let [res, scale, kcl, kcl_scale] = &mut d.slots;
    let (res, scale, kcl, kcl_scale) = (res.stamp(), scale.f64(), kcl.stamp(), kcl_scale.f64());
    #[cfg(test)]
    checkpoint(TestPoint::RlcEquationProbeScratchReady {
        phase,
        stage,
        kind,
        role_ptrs: [
            res.as_ptr() as usize,
            scale.as_ptr() as usize,
            kcl.as_ptr() as usize,
            kcl_scale.as_ptr() as usize,
        ],
        actual_capacity_bytes,
    });
    let view = source.view(interval.evaluation);
    resize_residual(&mut m, res, &view, false)?;
    init(&mut m, scale, n, 0., false)?;
    init(&mut m, kcl, p, Stamp::default(), false)?;
    init(&mut m, kcl_scale, p, 0., false)?;
    for (i, ch) in chosen.chunks_mut(256).enumerate() {
        m.pay(Some((i * 256) as u64), ch.len() as u64)?;
        ch.fill(-1.);
    }
    let mut sink = NullSink {
        n,
        one: Stamp::default(),
    };
    let mut local = EquationMerit::default();
    let mut original = EquationMerit::default();
    let mut next = p;
    macro_rules! math {
        ($expr:expr,$index:expr) => {
            $expr.map_err(|(code, message)| m.phys(code, $index, message))?
        };
    }
    for k in 0..view.parameters.len() {
        m.pay(Some(k as u64), tariff)?;
        let idx = Some(k as u64);
        let r = &view.records[5 * k..5 * k + 5];
        let (kind, f, t) = (r[0], r[1] as usize, r[2] as usize);
        let parameter = view.parameters[k];
        let initial = view.initials.unwrap()[k];
        let col = if matches!(kind, 1 | 4 | 5) {
            let col = next;
            next += 1;
            Some(col)
        } else {
            None
        };
        native_mna_stamp(
            NativeMnaDevice {
                kind,
                from: f,
                to: t,
                sense: [p, p],
                measured: None,
                parameter,
                initial: if matches!(kind, 4 | 5) {
                    Some(initial)
                } else {
                    None
                },
                column: col,
            },
            &view.evaluation,
            x,
            res,
            &mut sink,
            p,
        )
        .map_err(|e| m.phys(stamp_fault(e.kind), idx, e.message))?;
        let measured =
            native_rlc_reading(kind, f, t, parameter, initial, col, x, p).map_err(|message| {
                m.phys(
                    if message.contains("stored energy") || message.contains("half coefficient") {
                        if message.ends_with("underflows") {
                            F::EnergyErasure
                        } else {
                            F::EnergyOverflow
                        }
                    } else {
                        F::Power
                    },
                    idx,
                    message,
                )
            })?;
        accumulate_measured_kcl(&m, idx, f, t, p, measured.current, kcl, kcl_scale)?;
        if matches!(kind, 4 | 5) {
            let branch = col.unwrap();
            let (y, yi, zi) = if kind == 4 {
                (
                    measured.voltage,
                    math!(interval_voltage(x, f, t, p, F::StorageLaw), idx),
                    Interval::point(measured.current),
                )
            } else {
                (
                    measured.current,
                    Interval::point(measured.current),
                    math!(interval_voltage(x, f, t, p, F::StorageLaw), idx),
                )
            };
            let sw = storage_law_witness(
                &m, idx, kind, f, t, p, branch, x, y, yi, zi, parameter, c, old, older,
            )?;
            if math!(
                record_equation(&mut local, sw.signed, sw.local_scale, F::StorageLaw),
                idx
            ) {
                lower[branch] = sw.signed.lo;
                upper[branch] = sw.signed.hi;
                chosen[branch] = sw.local_scale;
            }
        }
    }
    if next != n {
        return Err(m.phys(
            F::Invariant,
            None,
            "P_MNA equation probe branch count".into(),
        ));
    }
    original_scale_scan(&mut m, a, x, scale)?;
    let mut rhs_status = NativeRlcCorrectionRhsStatusV1::AllZero;
    let mut unavailable_row = None;
    let mut unavailable_raw_word = None;
    for i in 0..n {
        m.pay(Some(i as u64), 1)?;
        let idx = Some(i as u64);
        let _bound = finalize_original_row(&m, idx, &mut res[i], &mut scale[i], b.as_slice()[i])?;
        let signed = math!(audited_stamp_interval(res[i], F::OriginalResidual), idx);
        math!(
            record_equation(&mut original, signed, scale[i], F::OriginalResidual),
            idx
        );
        centers[i] = res[i].value;
        if chosen[i] < 0. {
            lower[i] = signed.lo;
            upper[i] = signed.hi;
            chosen[i] = scale[i];
        }
        let row = row_scale.as_slice()[i];
        if !row.is_finite() || row <= 0. {
            return Err(m.phys(F::Invariant, idx, "P_MNA equation probe row scale".into()));
        }
        let value = -res[i].value;
        let q = value / row;
        if !q.is_finite() || (value != 0. && q == 0.) {
            if unavailable_row.is_none() {
                rhs_status = if q.is_finite() {
                    NativeRlcCorrectionRhsStatusV1::Erasure
                } else {
                    NativeRlcCorrectionRhsStatusV1::Overflow
                };
                unavailable_row = idx;
                unavailable_raw_word = Some(q.to_bits());
            }
        } else {
            rhs[i] = q;
            if unavailable_row.is_none() && q != 0. {
                rhs_status = NativeRlcCorrectionRhsStatusV1::Available;
            }
        }
    }
    for i in 0..p {
        m.pay(Some(i as u64), 1)?;
        let idx = Some(i as u64);
        let signed = math!(audited_stamp_interval(kcl[i], F::Kcl), idx);
        if math!(
            record_equation(&mut local, signed, kcl_scale[i], F::Kcl),
            idx
        ) {
            lower[i] = signed.lo;
            upper[i] = signed.hi;
            chosen[i] = kcl_scale[i];
        }
    }
    let mut chosen_violations = 0;
    let mut clamped_centers = 0;
    for i in 0..n {
        m.pay(Some(i as u64), 1)?;
        if !centers[i].is_finite()
            || !lower[i].is_finite()
            || !upper[i].is_finite()
            || lower[i] > upper[i]
            || !chosen[i].is_finite()
            || chosen[i] < 0.
        {
            return Err(m.phys(
                F::Invariant,
                Some(i as u64),
                "P_MNA equation probe chosen witness".into(),
            ));
        }
        let bound = lower[i].abs().max(upper[i].abs());
        if chosen[i] == 0. && bound != 0. {
            return Err(m.phys(
                F::Invariant,
                Some(i as u64),
                "P_MNA equation probe zero witness scale".into(),
            ));
        }
        chosen_violations += u64::from(bound > REL * chosen[i]);
        if centers[i] < lower[i] {
            centers[i] = lower[i];
            clamped_centers += 1;
        } else if centers[i] > upper[i] {
            centers[i] = upper[i];
            clamped_centers += 1;
        }
    }
    let work = m.seal()?;
    for r in 0..4 {
        d.release(&m, r, cancel)?;
    }
    let receipt = NativeRlcEquationProbeReceiptV1 {
        kind,
        actual_capacity_bytes,
        work,
        original_lower_bits: original.lower.to_bits(),
        original_upper_bits: original.upper.to_bits(),
        local_lower_bits: local.lower.to_bits(),
        local_upper_bits: local.upper.to_bits(),
        merit_lower_bits: original.lower.max(local.lower).to_bits(),
        merit_upper_bits: original.upper.max(local.upper).to_bits(),
        original_violations: original.violations,
        local_violations: local.violations,
        chosen_violations,
        clamped_centers,
        rhs_status,
        unavailable_row,
        unavailable_raw_word,
    };
    #[cfg(test)]
    {
        checkpoint(TestPoint::RlcAfterEquationProbe {
            phase,
            stage,
            kind,
            layout: *layout,
            receipt,
        });
        TEST_RLC_EQUATION_PROBE.with(|p| {
            if let Some(f) = p.borrow_mut().as_mut() {
                f(RlcEquationProbeObservationV1 {
                    phase,
                    stage,
                    kind,
                    candidate: x,
                    centers,
                    lower,
                    upper,
                    scale: chosen,
                    normalized_rhs: if matches!(
                        rhs_status,
                        NativeRlcCorrectionRhsStatusV1::Available
                            | NativeRlcCorrectionRhsStatusV1::AllZero
                    ) {
                        Some(rhs)
                    } else {
                        None
                    },
                    layout,
                    receipt: &receipt,
                });
            }
        });
    }
    Ok(receipt)
}

#[cfg(test)]
pub(crate) struct RlcRowProposalObservationV1<'a> {
    pub phase: P,
    pub stage: S,
    pub sweep: u8,
    pub candidate: &'a [f64],
    pub centers: &'a [f64],
    pub lower: &'a [f64],
    pub upper: &'a [f64],
    pub scale: &'a [f64],
    pub winner: &'a [u64],
    pub score: &'a [f64],
    pub target: &'a [f64],
    pub merge: &'a [u64],
    pub proposal: &'a [f64],
    pub receipt: &'a NativeRlcRowSelectionReceiptV1,
}
#[cfg(test)]
type RowProposalObserver = Option<Box<dyn for<'a> FnMut(RlcRowProposalObservationV1<'a>)>>;
#[cfg(test)]
thread_local! {pub(crate) static TEST_RLC_ROW_PROPOSAL_PROBE:std::cell::RefCell<RowProposalObserver>=const{std::cell::RefCell::new(None)};}
#[allow(clippy::too_many_arguments)]
fn row_select(
    job: &JobBudgetV1,
    phase: P,
    sweep: u8,
    a: &CanonicalCscViewV1<'_>,
    x: &[f64],
    w: super::context_gmres::RowSelectionMut<'_>,
    cancel: &AtomicBool,
) -> A<NativeRlcRowSelectionReceiptV1> {
    let stage = S::EquationRowProposal;
    let mut m = Meter::new(job, cancel, phase, stage);
    let n = x.len();
    let super::context_gmres::RowSelectionMut {
        centers,
        lower,
        upper,
        scale,
        score,
        target,
        proposal,
    } = w;
    let desc = a.descriptor();
    if !(1..=4).contains(&sweep)
        || n == 0
        || desc.shape.rows != n as u64
        || desc.shape.cols != n as u64
        || [
            centers.len(),
            lower.len(),
            upper.len(),
            scale.len(),
            score.len(),
            target.len(),
            proposal.len(),
        ]
        .into_iter()
        .any(|v| v != n)
    {
        return Err(m.phys(F::Invariant, None, "P_MNA row proposal layout".into()));
    }
    #[cfg(test)]
    checkpoint(TestPoint::RlcBeforeRowProposal {
        phase,
        stage,
        sweep,
        candidate_ptr: x.as_ptr() as usize,
        proposal_ptr: proposal.as_ptr() as usize,
        witness_ptrs: [
            centers.as_ptr() as usize,
            lower.as_ptr() as usize,
            upper.as_ptr() as usize,
            scale.as_ptr() as usize,
        ],
        score_ptr: score.as_ptr() as usize,
        target_ptr: target.as_ptr() as usize,
        len: n as u64,
    });
    let mut d = Draft::new(
        job,
        &ROW_PROPOSAL,
        &ROW_PROPOSAL_ROLES,
        Group::RowProposal,
        phase,
        stage,
    );
    let floor = 9 * n as u128 + 32 * u128::from(desc.nnz);
    d.admit::<2, 0>(&m, [0, 1], [n as u64; 2], floor, cancel)?;
    d.allocate(&m, 0, cancel)?;
    d.allocate(&m, 1, cancel)?;
    let actual_capacity_bytes = d.actual.map(|q| q.expect("actual row proposal capacity"));
    let [winner, merge] = &mut d.slots;
    let (winner, merge) = (winner.u64(), merge.u64());
    #[cfg(test)]
    checkpoint(TestPoint::RlcRowProposalScratchReady {
        phase,
        stage,
        sweep,
        role_ptrs: [winner.as_ptr() as usize, merge.as_ptr() as usize],
        actual_capacity_bytes,
    });
    init(&mut m, winner, n, u64::MAX, false)?;
    init(&mut m, merge, n, 0, false)?;
    let mut unrepresentable_slots = 0_u64;
    let mut unchanged_slots = 0_u64;
    for j in 0..n {
        m.pay(Some(j as u64), 1)?;
        for k in a.col_ptr()[j] as usize..a.col_ptr()[j + 1] as usize {
            m.pay(Some(k as u64), 32)?;
            let i = a.row_idx()[k] as usize;
            let av = a.values()[k];
            let lo = lower[i];
            let hi = upper[i];
            let bound = lo.abs().max(hi.abs());
            if bound <= REL * scale[i] || av == 0. || (lo <= 0. && hi >= 0.) {
                continue;
            }
            let before = lo.abs().min(hi.abs());
            let q = -centers[i] / av;
            let t = x[j] + q;
            if !q.is_finite() || !t.is_finite() {
                unrepresentable_slots += 1;
                continue;
            }
            if t.to_bits() == x[j].to_bits() {
                unchanged_slots += 1;
                continue;
            }
            let prediction = Interval::point(t)
                .minus(Interval::point(x[j]), F::Invariant)
                .and_then(|dd| Interval::point(av).times(dd, F::Invariant))
                .and_then(|p| Interval { lo, hi }.plus(p, F::Invariant));
            let Ok(prediction) = prediction else {
                unrepresentable_slots += 1;
                continue;
            };
            let b = prediction.abs_upper();
            if b < before && (winner[i] == u64::MAX || b < score[i]) {
                winner[i] = j as u64;
                score[i] = b;
                target[i] = t;
            }
        }
    }
    let mut selected_rows = 0_u64;
    let mut conflict_columns = 0_u64;
    for i in 0..n {
        m.pay(Some(i as u64), 4)?;
        if winner[i] == u64::MAX {
            continue;
        }
        selected_rows += 1;
        let j = winner[i] as usize;
        match merge[j] {
            0 => {
                merge[j] = 1;
                proposal[j] = target[i];
            }
            1 if proposal[j].to_bits() != target[i].to_bits() => {
                merge[j] = 2;
                conflict_columns += 1;
            }
            1 | 2 => {}
            _ => unreachable!("row proposal merge state"),
        }
    }
    let mut changed_columns = 0_u64;
    for j in 0..n {
        m.pay(Some(j as u64), 2)?;
        if merge[j] != 1 {
            proposal[j] = x[j];
        }
        changed_columns += u64::from(proposal[j].to_bits() != x[j].to_bits());
    }
    let work = m.seal()?;
    let receipt = NativeRlcRowSelectionReceiptV1 {
        sweep,
        actual_capacity_bytes,
        work,
        selected_rows,
        conflict_columns,
        changed_columns,
        unrepresentable_slots,
        unchanged_slots,
    };
    #[cfg(test)]
    TEST_RLC_ROW_PROPOSAL_PROBE.with(|p| {
        if let Some(f) = p.borrow_mut().as_mut() {
            f(RlcRowProposalObservationV1 {
                phase,
                stage,
                sweep,
                candidate: x,
                centers,
                lower,
                upper,
                scale,
                winner,
                score,
                target,
                merge,
                proposal,
                receipt: &receipt,
            });
        }
    });
    d.release(&m, 0, cancel)?;
    d.release(&m, 1, cancel)?;
    #[cfg(test)]
    checkpoint(TestPoint::RlcAfterRowProposal {
        phase,
        stage,
        sweep,
        receipt,
    });
    Ok(receipt)
}

// Authenticated state/plan public operations.
#[cfg(test)]
pub(crate) struct RlcHistoryObservationV1<'a> {
    pub phase: P,
    pub stage: S,
    pub owner_ids: [Option<Key>; 2],
    pub previous: &'a [f64],
    pub older: Option<&'a [f64]>,
}
#[cfg(test)]
type RlcHistoryProbe = Option<Box<dyn for<'a> FnMut(RlcHistoryObservationV1<'a>)>>;
#[cfg(test)]
thread_local! {
    pub(crate) static TEST_RLC_HISTORY_PROBE: std::cell::RefCell<RlcHistoryProbe> = const { std::cell::RefCell::new(None) };
}
fn observe_history(phase: P, stage: S, h: NativeRlcHistoryV1<'_, '_>) {
    #[cfg(test)]
    TEST_RLC_HISTORY_PROBE.with(|p| {
        if let Some(f) = p.borrow_mut().as_mut() {
            f(RlcHistoryObservationV1 {
                phase,
                stage,
                owner_ids: h.owner_info().0,
                previous: h.previous.as_slice(),
                older: h.older.map(|s| s.as_slice()),
            });
        }
    });
    #[cfg(not(test))]
    let _ = (phase, stage, h);
}
fn plan_phase(method: NativeRlcMethodV1) -> P {
    match method {
        NativeRlcMethodV1::BackwardEuler => P::BePlan,
        NativeRlcMethodV1::Bdf2 => P::Bdf2Plan,
    }
}
fn step_phase(method: NativeRlcMethodV1) -> P {
    match method {
        NativeRlcMethodV1::BackwardEuler => P::BeStep,
        NativeRlcMethodV1::Bdf2 => P::Bdf2Step,
    }
}
fn state_invariant(s: &NativeRlcStateV1<'_>) -> bool {
    let d = &s.descriptor;
    if d.owner_id != s.values.owner_id()
        || d.unknowns != s.values.len()
        || d.capacity_bytes != s.values.capacity_bytes()
        || d.source_owner_ids != s.source.receipt.source_owner_ids
    {
        return false;
    }
    match d.phase {
        NativeRlcStatePhaseV1::Initial => {
            d.step_index == 0
                && d.plan_owner_ids.is_none()
                && d.h_bits.is_none()
                && d.a0_bits.is_none()
                && d.discretization.is_none()
                && d.predecessor_owner_id.is_none()
        }
        NativeRlcStatePhaseV1::BackwardEuler | NativeRlcStatePhaseV1::Bdf2 => {
            d.step_index != 0
                && d.plan_owner_ids.is_some()
                && d.predecessor_owner_id.is_some()
                && d.discretization.is_some_and(|c| {
                    let h = f64::from_bits(c.h_bits);
                    let valid_prior = match c.method {
                        NativeRlcMethodV1::BackwardEuler => {
                            c.previous_h_bits.is_none() && c.ratio_bits.is_none()
                        }
                        NativeRlcMethodV1::Bdf2 => {
                            c.previous_h_bits.is_some_and(|bits| {
                                let v = f64::from_bits(bits);
                                v.is_finite() && v > 0.
                            }) && c
                                .ratio_bits
                                .is_some_and(|bits| (0.5..=1.5).contains(&f64::from_bits(bits)))
                        }
                    };
                    h.is_finite()
                        && h > 0.
                        && valid_prior
                        && d.h_bits == Some(c.h_bits)
                        && d.a0_bits == Some(c.a0_bits)
                        && (d.phase == NativeRlcStatePhaseV1::Bdf2)
                            == (c.method == NativeRlcMethodV1::Bdf2)
                })
        }
    }
}
fn validate_history(
    m: &Meter<'_, '_>,
    source: &SourcePins<'_>,
    method: NativeRlcMethodV1,
    h: NativeRlcHistoryV1<'_, '_>,
) -> A<u64> {
    if !source.same_source(&h.previous.source) {
        return Err(m.simple(O::PreviousState, I::WrongSource));
    }
    if let Some(o) = h.older
        && !source.same_source(&o.source)
    {
        return Err(m.simple(O::OlderState, I::WrongSource));
    }
    if !state_invariant(h.previous) {
        return Err(m.simple(O::PreviousState, I::WrongHistory));
    }
    if let Some(o) = h.older
        && !state_invariant(o)
    {
        return Err(m.simple(O::OlderState, I::WrongHistory));
    }
    match (method, h.older) {
        (NativeRlcMethodV1::BackwardEuler, Some(_)) => {
            return Err(m.simple(O::OlderState, I::UnexpectedHistory));
        }
        (NativeRlcMethodV1::Bdf2, None) => return Err(m.simple(O::OlderState, I::MissingHistory)),
        (NativeRlcMethodV1::Bdf2, Some(o)) => {
            if h.previous.descriptor.phase == NativeRlcStatePhaseV1::Initial {
                return Err(m.simple(O::PreviousState, I::WrongHistory));
            }
            if o.descriptor.step_index.checked_add(1) != Some(h.previous.descriptor.step_index)
                || h.previous.descriptor.predecessor_owner_id != Some(o.values.owner_id())
            {
                return Err(m.simple(O::OlderState, I::WrongHistory));
            }
        }
        _ => {}
    }
    h.previous
        .descriptor
        .step_index
        .checked_add(1)
        .ok_or_else(|| {
            m.input(
                O::StepIndex,
                I::StepOverflow,
                None,
                None,
                Some(h.previous.descriptor.step_index),
                None,
                None,
            )
        })
}
fn validate_interval(
    m: &Meter<'_, '_>,
    method: NativeRlcMethodV1,
    previous_h_bits: Option<u64>,
    history: NativeRlcHistoryV1<'_, '_>,
) -> A<()> {
    if method == NativeRlcMethodV1::Bdf2 && history.previous.descriptor.h_bits != previous_h_bits {
        return Err(m.simple(O::PreviousState, I::IntervalMismatch));
    }
    Ok(())
}
fn prepare_coefficients<'j, 'c>(
    m: &mut Meter<'j, 'c>,
    job: &'j JobBudgetV1,
    cancel: &'c AtomicBool,
    method: NativeRlcMethodV1,
    h: f64,
    previous_h_bits: Option<u64>,
) -> A<(
    ImplicitDiscretization,
    NativeRlcDiscretizationV1,
    WorkPrepayReceiptV1,
)> {
    let unequal = method == NativeRlcMethodV1::Bdf2 && previous_h_bits != Some(h.to_bits());
    let tariff = match method {
        NativeRlcMethodV1::BackwardEuler => 8,
        NativeRlcMethodV1::Bdf2 if unequal => 24,
        NativeRlcMethodV1::Bdf2 => 16,
    };
    // Exact finite preflight budget, paid before represented arithmetic.
    m.work = Some(WorkPrepayV1::with_ceiling(job, cancel, tariff));
    m.work
        .as_mut()
        .unwrap()
        .barrier(tariff)
        .map_err(|e| m.ledger(None, e))?;
    m.pay(None, tariff as u64)?;
    #[cfg(test)]
    checkpoint(TestPoint::RlcBeforeCoefficient {
        phase: m.phase,
        method,
        h_bits: h.to_bits(),
        previous_h_bits,
    });
    let coefficients =
        crate::physics::native_implicit_coefficients(h, previous_h_bits).map_err(|e| {
            use crate::physics::NativeImplicitCoefficientFault as F;
            let (code, word) = match e {
                F::Ratio(w) => (I::StepRatioOutOfRange, w),
                F::Reciprocal(w) => (I::Reciprocal, w),
                F::Overflow(w) => (I::CoefficientOverflow, w),
                F::Erasure(w) => (I::CoefficientErasure, w),
            };
            m.input(O::StepSize, code, None, None, Some(word), None, None)
        })?;
    let d = NativeRlcDiscretizationV1 {
        method,
        h_bits: h.to_bits(),
        previous_h_bits,
        inv_h_bits: coefficients.inv_h.to_bits(),
        a0_bits: coefficients.a0.to_bits(),
        ratio_bits: coefficients.ratio.map(f64::to_bits),
        an_bits: coefficients.an.to_bits(),
        ap_bits: coefficients.ap.to_bits(),
    };
    #[cfg(test)]
    checkpoint(TestPoint::RlcAfterCoefficient {
        phase: m.phase,
        discretization: d,
    });
    let work = m.seal()?;
    Ok((coefficients, d, work))
}
#[cfg(test)]
pub(crate) struct RlcRhsObservationV1<'a> {
    pub phase: P,
    pub original: &'a [f64],
    pub normalized: &'a [f64],
    pub owner_ids: [Key; 2],
}
#[cfg(test)]
type RlcRhsProbe = Option<Box<dyn for<'a> FnMut(RlcRhsObservationV1<'a>)>>;
#[cfg(test)]
thread_local! {
    pub(crate) static TEST_RLC_RHS_PROBE:std::cell::RefCell<RlcRhsProbe>=const{std::cell::RefCell::new(None)};
}
fn observe_rhs(phase: P, original: &PinnedF64V1<'_>, normalized: &PinnedF64V1<'_>) {
    #[cfg(test)]
    {
        let ids = [original.owner_id(), normalized.owner_id()];
        checkpoint(TestPoint::RlcBeforeGmres {
            phase,
            rhs_owner_ids: ids,
            rhs_ptrs: [
                original.as_slice().as_ptr() as usize,
                normalized.as_slice().as_ptr() as usize,
            ],
            len: original.len(),
        });
        TEST_RLC_RHS_PROBE.with(|p| {
            if let Some(f) = p.borrow_mut().as_mut() {
                f(RlcRhsObservationV1 {
                    phase,
                    original: original.as_slice(),
                    normalized: normalized.as_slice(),
                    owner_ids: ids,
                })
            }
        });
    }
    #[cfg(not(test))]
    let _ = (phase, original, normalized);
}
#[allow(clippy::too_many_arguments)] // Fixed, already validated publication fields.
fn after_gmres<'j>(
    source: SourcePins<'j>,
    output: PinnedF64V1<'j>,
    preparation: NativeRlcSolvePreparationV1,
    csc_validation_prepaid: u128,
    solver: GmresReceiptV1,
    projection: NativeRlcProjectionReceiptV1,
    prior: Option<NativeRlcPriorReceiptV1>,
    refinement: Option<NativeRlcEquationCorrectionReceiptV1>,
    row_projection: Option<NativeRlcRowProjectionReceiptV1>,
    audit: NativeRlcAuditReceiptV1,
    physical: NativeRlcPhysicalReceiptV1,
    plan: Option<&NativeRlcPlanDescriptorV1>,
    predecessor_owner_id: Option<Key>,
    step_index: u64,
) -> (NativeRlcStateV1<'j>, NativeRlcSolveReceiptV1) {
    let descriptor = NativeRlcStateDescriptorV1 {
        phase: match plan.map(|p| p.discretization.method) {
            None => NativeRlcStatePhaseV1::Initial,
            Some(NativeRlcMethodV1::BackwardEuler) => NativeRlcStatePhaseV1::BackwardEuler,
            Some(NativeRlcMethodV1::Bdf2) => NativeRlcStatePhaseV1::Bdf2,
        },
        unknowns: source.receipt.unknowns,
        source_owner_ids: source.receipt.source_owner_ids,
        plan_owner_ids: plan.map(|p| p.plan_owner_ids),
        step_index,
        h_bits: plan.map(|p| p.h_bits),
        a0_bits: plan.map(|p| p.a0_bits),
        predecessor_owner_id,
        discretization: plan.map(|p| p.discretization),
        owner_id: output.owner_id(),
        capacity_bytes: output.capacity_bytes(),
    };
    (
        NativeRlcStateV1 {
            source,
            values: output,
            descriptor,
        },
        NativeRlcSolveReceiptV1 {
            csc_validation_prepaid,
            state: descriptor,
            preparation,
            solver,
            projection,
            prior,
            refinement,
            row_projection,
            audit,
            physical,
        },
    )
}
macro_rules! bind_source_three {
    ($job:expr,$lock:expr,$meter:expr,$source:expr) => {{
        let src = &$source;
        let _ = bind_pin!($job, $lock, $meter, src.records, O::Topology);
        let _ = bind_pin!($job, $lock, $meter, src.parameters, O::Parameters);
        let _ = bind_pin!($job, $lock, $meter, src.initials, O::Initials);
    }};
}
#[path = "context_rlc_adaptive.rs"]
mod adaptive;
pub use adaptive::*;
#[path = "context_rlc_indicator.rs"]
mod storage_indicator;
use storage_indicator::{
    IndicatorTrialInputs, RLC_INDICATOR_LAYOUT_BYTES_V1, RLC_INDICATOR_MATH_BYTES_V1,
    RLC_INDICATOR_PAID_BYTES_V1, RLC_INDICATOR_SEAL_BYTES_V1, RLC_TOLERANCE_METADATA_BYTES_V1,
    bind_indicator, indicator_check, validate_indicator,
};
pub use storage_indicator::{
    NativeRlcIndicatorArithmeticOperationV1, NativeRlcIndicatorErrorV1,
    NativeRlcIndicatorInputCodeV1, NativeRlcIndicatorOperandV1, NativeRlcIndicatorPhaseV1,
    NativeRlcIndicatorStageV1, NativeRlcIndicatorTrialFailureV1,
    NativeRlcStorageIndicatorDecisionV1, NativeRlcStorageIndicatorEvidenceV1,
    NativeRlcStorageIndicatorInputsV1, NativeRlcStorageIndicatorPartialV1,
    NativeRlcStorageIndicatorReceiptV1, NativeRlcStorageToleranceDescriptorV1,
    NativeRlcStorageToleranceV1,
};
#[cfg(test)]
#[allow(unused_imports)]
use storage_indicator::{
    NativeRlcIndicatorRawLaneV1, NativeRlcStorageIndicatorLaneObservationV1,
    TEST_RLC_STORAGE_INDICATOR_PROBE, storage_indicator_decision, storage_indicator_header,
    storage_indicator_lane,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NativeRlcTrialAcceptanceV1 {
    Prescribed { witness: u64 },
    Indicator(NativeRlcStorageIndicatorReceiptV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NativeRlcTrialRejectReasonV1 {
    #[cfg(test)]
    Deliberate(u64),
    IndicatorCompleted(NativeRlcStorageIndicatorReceiptV1),
    IndicatorFailed(NativeRlcStorageIndicatorPartialV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NativeRlcTrialDecisionV1 {
    Accepted(NativeRlcTrialAcceptanceV1),
    Rejected(NativeRlcTrialRejectReasonV1),
}
pub(crate) struct NativeRlcTrialViewV1<'a> {
    pub phase: P,
    pub step_index: u64,
    pub candidate: &'a [f64],
    pub audit: &'a NativeRlcAuditReceiptV1,
    pub physical: &'a NativeRlcPhysicalReceiptV1,
    pub plan: &'a NativeRlcPlanDescriptorV1,
    pub previous: &'a NativeRlcStateDescriptorV1,
    pub older: Option<&'a NativeRlcStateDescriptorV1>,
    pub previous_values: &'a [f64],
    pub older_values: Option<&'a [f64]>,
}
#[derive(Debug, PartialEq)]
pub struct NativeRlcAuditedTrialPrefixV1 {
    pub csc_validation_prepaid: u128,
    pub phase: P,
    pub step_index: u64,
    pub plan: NativeRlcPlanDescriptorV1,
    pub previous: NativeRlcStateDescriptorV1,
    pub older: Option<NativeRlcStateDescriptorV1>,
    pub rhs: NativeRlcRhsReceiptV1,
    pub audit: NativeRlcAuditReceiptV1,
    pub physical: NativeRlcPhysicalReceiptV1,
    pub gmres: GmresPrivatePrefixV1,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)] // Actual accrued prefix owned inline only after trial rejection.
pub(crate) enum NativeRlcTrialFailureV1 {
    Error(NativeRlcErrorV1),
    IndicatorInput(NativeRlcIndicatorErrorV1),
    CheckRejected {
        reason: NativeRlcTrialRejectReasonV1,
        trial: NativeRlcAuditedTrialPrefixV1,
    },
    TrialCheckLedger {
        when: GmresTrialCheckBoundaryV1,
        error: E,
        trial: NativeRlcAuditedTrialPrefixV1,
        indicator: Option<NativeRlcStorageIndicatorEvidenceV1>,
    },
}
impl From<NativeRlcErrorV1> for NativeRlcTrialFailureV1 {
    fn from(e: NativeRlcErrorV1) -> Self {
        Self::Error(e)
    }
}
impl NativeRlcTrialFailureV1 {
    fn indicator(self) -> NativeRlcIndicatorTrialFailureV1 {
        use NativeRlcIndicatorTrialFailureV1 as F;
        match self {
            Self::Error(e) => F::Core(e),
            Self::IndicatorInput(e) => F::Input(e),
            Self::TrialCheckLedger {
                when,
                error,
                trial,
                indicator,
            } => F::TrialCheckLedger {
                when,
                error,
                trial,
                indicator,
            },
            Self::CheckRejected { reason, trial } => match reason {
                NativeRlcTrialRejectReasonV1::IndicatorCompleted(indicator) => {
                    match indicator.decision {
                        NativeRlcStorageIndicatorDecisionV1::RejectThreshold => {
                            F::RejectThreshold { trial, indicator }
                        }
                        NativeRlcStorageIndicatorDecisionV1::Uncertain => {
                            F::Uncertain { trial, indicator }
                        }
                        NativeRlcStorageIndicatorDecisionV1::Accept => {
                            unreachable!("accepted indicator")
                        }
                    }
                }
                NativeRlcTrialRejectReasonV1::IndicatorFailed(indicator) => {
                    F::IndicatorFailed { trial, indicator }
                }
                #[cfg(test)]
                NativeRlcTrialRejectReasonV1::Deliberate(_) => {
                    unreachable!("manual indicator does not deliberately reject")
                }
            },
        }
    }
    fn prescribed(self) -> NativeRlcErrorV1 {
        match self {
            Self::Error(e) => e,
            Self::IndicatorInput(_) => unreachable!("prescribed trial has no indicator input"),
            Self::TrialCheckLedger { error, trial, .. } => ErrV::Ledger {
                phase: trial.phase,
                stage: S::TrialCheck,
                index: None,
                error,
                work: trial.gmres.work,
            },
            Self::CheckRejected { reason, .. } => match reason {
                NativeRlcTrialRejectReasonV1::IndicatorCompleted(_)
                | NativeRlcTrialRejectReasonV1::IndicatorFailed(_) => {
                    unreachable!("prescribed trial has no indicator")
                }
                #[cfg(test)]
                NativeRlcTrialRejectReasonV1::Deliberate(_) => {
                    unreachable!("unconditionally accepted prescribed trial")
                }
            },
        }
    }
}

fn solve_error(phase: P, e: GmresCheckedFailure<ErrV>) -> ErrV {
    match e {
        GmresCheckedFailure::Solve(error) => ErrV::Gmres { phase, error },
        GmresCheckedFailure::Check(error) => error,
    }
}
impl JobBudgetV1 {
    pub fn initialize_native_rlc<'j>(
        &'j self,
        source: &NativeRlcSourceV1<'j>,
        p: GmresPolicyV1,
        cancel: &AtomicBool,
    ) -> A<(NativeRlcStateV1<'j>, NativeRlcSolveReceiptV1)> {
        let phase = P::Initial;
        {
            let mut m = Meter::new(self, cancel, phase, S::Entry);
            let mut lock = self.ctx.admission(cancel).map_err(|e| m.ledger(None, e))?;
            lock.job(self.key).map_err(|e| m.ledger(None, e))?;
            m.stage = S::Bind;
            bind_source_three!(self, &mut lock, m, source.source);
        }
        let (
            output,
            solver,
            projection,
            prior,
            audit,
            physical,
            preparation,
            csc_validation_prepaid,
        ) = {
            let evaluation = ResidualEvaluation::native_initial();
            let (parts, compile) = compile(self, &source.source, phase, evaluation, cancel)?;
            let n = source.source.receipt.unknowns;
            let (original, original_prepaid) = validate_csc(
                self,
                (phase, false),
                n,
                &parts.ptr,
                &parts.rows,
                &parts.values,
                cancel,
            )?;
            let ([normal_values, normal_rhs], rank_normalize) = rank_normalize(
                self,
                phase,
                &source.source,
                &original,
                Some(&parts.rhs),
                None,
                cancel,
            )?;
            let (normal, normal_prepaid) = validate_csc(
                self,
                (phase, true),
                n,
                &parts.ptr,
                &parts.rows,
                &normal_values,
                cancel,
            )?;
            let csc_validation_prepaid = original_prepaid + normal_prepaid; // two completed bounded scans
            observe_rhs(phase, &parts.rhs, &normal_rhs);
            let (output, solver, projection, prior, (audit, physical)) = self
                .gmres_csc_checked_exact_original(
                    &normal,
                    &normal_rhs,
                    &original,
                    &parts.rhs,
                    None,
                    p,
                    cancel,
                    |x| {
                        audit(
                            self,
                            phase,
                            &source.source,
                            &original,
                            &parts.rhs,
                            x,
                            NativeAuditView::Initial(evaluation),
                            cancel,
                        )
                    },
                )
                .map_err(|e| solve_error(phase, e))?;
            let preparation = NativeRlcSolvePreparationV1::Initial {
                compile,
                rank_normalize,
            };
            (
                output,
                solver,
                projection,
                prior,
                audit,
                physical,
                preparation,
                csc_validation_prepaid,
            )
        };
        Ok(after_gmres(
            source.source,
            output,
            preparation,
            csc_validation_prepaid,
            solver,
            projection,
            prior,
            None,
            None,
            audit,
            physical,
            None,
            None,
            0,
        ))
    }
    pub fn prepare_native_rlc_be<'j>(
        &'j self,
        source: &NativeRlcSourceV1<'j>,
        previous: &NativeRlcStateV1<'_>,
        h: f64,
        cancel: &AtomicBool,
    ) -> A<NativeRlcBePlanV1<'j>> {
        self.prepare_native_rlc_step(
            source,
            NativeRlcMethodV1::BackwardEuler,
            h,
            NativeRlcHistoryV1 {
                previous,
                older: None,
            },
            cancel,
        )
    }
    pub fn prepare_native_rlc_step<'j>(
        &'j self,
        source: &NativeRlcSourceV1<'j>,
        method: NativeRlcMethodV1,
        h: f64,
        history: NativeRlcHistoryV1<'_, '_>,
        cancel: &AtomicBool,
    ) -> A<NativeRlcStepPlanV1<'j>> {
        let phase = plan_phase(method);
        let (coefficients, discretization, coefficient_work) = {
            let mut m = Meter::new(self, cancel, phase, S::Entry);
            let mut lock = self.ctx.admission(cancel).map_err(|e| m.ledger(None, e))?;
            lock.job(self.key).map_err(|e| m.ledger(None, e))?;
            m.stage = S::Bind;
            bind_source_three!(self, &mut lock, m, source.source);
            let _ = bind_pin!(
                self,
                &mut lock,
                m,
                &history.previous.values,
                O::PreviousState
            );
            if let Some(o) = history.older {
                let _ = bind_pin!(self, &mut lock, m, &o.values, O::OlderState);
            }
            drop(lock);
            m.stage = S::Validate;
            validate_history(&m, &source.source, method, history)?;
            m.stage = S::StepSize;
            if !h.is_finite() || h <= 0. {
                return Err(m.input(
                    O::StepSize,
                    I::InvalidStepSize,
                    None,
                    None,
                    Some(h.to_bits()),
                    None,
                    None,
                ));
            }
            let previous_h_bits = match method {
                NativeRlcMethodV1::BackwardEuler => None,
                NativeRlcMethodV1::Bdf2 => history.previous.descriptor.h_bits,
            };
            prepare_coefficients(&mut m, self, cancel, method, h, previous_h_bits)?
        };
        observe_history(phase, S::Count, history);
        let a0 = coefficients.a0;
        let (parts, compile) = compile(
            self,
            &source.source,
            phase,
            ResidualEvaluation::native_implicit(
                coefficients,
                history.previous.as_slice(),
                history.older.map(|s| s.as_slice()),
            ),
            cancel,
        )?;
        let RlcCompiledOwners {
            ptr,
            rows,
            values,
            rhs,
        } = parts;
        drop(rhs);
        let n = source.source.receipt.unknowns;
        let (a, csc_validation_prepaid) =
            validate_csc(self, (phase, false), n, &ptr, &rows, &values, cancel)?;
        let ([scale, normal], rank_normalize) =
            rank_normalize(self, phase, &source.source, &a, None, Some(a0), cancel)?;
        let descriptor = NativeRlcPlanDescriptorV1 {
            nodes: source.source.receipt.nodes,
            unknowns: n,
            devices: source.source.receipt.devices,
            nnz: compile.nnz,
            source_owner_ids: source.source.receipt.source_owner_ids,
            plan_owner_ids: [
                ptr.owner_id(),
                rows.owner_id(),
                values.owner_id(),
                scale.owner_id(),
                normal.owner_id(),
            ],
            capacity_bytes: [
                ptr.capacity_bytes(),
                rows.capacity_bytes(),
                values.capacity_bytes(),
                scale.capacity_bytes(),
                normal.capacity_bytes(),
            ],
            distinct_source_bytes: source.source.receipt.distinct_source_bytes,
            h_bits: h.to_bits(),
            a0_bits: a0.to_bits(),
            discretization,
        };
        let normalization_owner_ids = rank_normalize.normalized_owner_ids;
        let (history_owner_ids, distinct_history_bytes) = history.owner_info();
        let receipt = NativeRlcPlanReceiptV1 {
            csc_validation_prepaid,
            descriptor,
            compile,
            rank_normalize,
            normalization_owner_ids,
            coefficient_work,
            history_owner_ids,
            distinct_history_bytes,
        };
        #[cfg(test)]
        checkpoint(TestPoint::RlcBeforePlanPublish);
        {
            let error = |error| ErrV::Ledger {
                phase,
                stage: S::Publish,
                index: None,
                error,
                work: rank_normalize.work,
            };
            let s = self.ctx.admission(cancel).map_err(error)?;
            s.job(self.key).map_err(error)?;
        }
        #[cfg(test)]
        checkpoint(TestPoint::RlcAfterPlanPublish);
        Ok(NativeRlcStepPlanV1 {
            source: source.source,
            ptr,
            rows,
            values,
            scale,
            normal,
            receipt,
            coefficients,
        })
    }
    pub fn step_native_rlc_be<'j>(
        &'j self,
        plan: &NativeRlcBePlanV1<'j>,
        previous: &NativeRlcStateV1<'_>,
        p: GmresPolicyV1,
        cancel: &AtomicBool,
    ) -> A<(NativeRlcStateV1<'j>, NativeRlcSolveReceiptV1)> {
        self.step_native_rlc(
            plan,
            NativeRlcHistoryV1 {
                previous,
                older: None,
            },
            p,
            cancel,
        )
    }
    pub fn step_native_rlc<'j>(
        &'j self,
        plan: &NativeRlcStepPlanV1<'j>,
        history: NativeRlcHistoryV1<'_, '_>,
        p: GmresPolicyV1,
        cancel: &AtomicBool,
    ) -> A<(NativeRlcStateV1<'j>, NativeRlcSolveReceiptV1)> {
        // The only production checker is this zero-capture value.
        let mut prescribed = |_: NativeRlcTrialViewV1<'_>| {
            NativeRlcTrialDecisionV1::Accepted(NativeRlcTrialAcceptanceV1::Prescribed {
                witness: 0,
            })
        };
        let (state, receipt, _) = self
            .step_native_rlc_trial_borrowed(plan, history, p, cancel, None, &mut prescribed)
            .map_err(NativeRlcTrialFailureV1::prescribed)?;
        Ok((state, receipt))
    }
    // Test instrumentation is outside the bounded audited engine. The
    // caller-owned capture remains in this adapter, and is consumed once
    // only on actual trial entry. The engine retains a bounded borrowed
    // checker, not an inline copy of arbitrary test fixture metadata.
    #[cfg(test)]
    #[allow(clippy::type_complexity)]
    pub(crate) fn step_native_rlc_trial<'j, Check>(
        &'j self,
        plan: &NativeRlcStepPlanV1<'j>,
        history: NativeRlcHistoryV1<'_, '_>,
        p: GmresPolicyV1,
        cancel: &AtomicBool,
        check: Check,
    ) -> Result<
        (
            NativeRlcStateV1<'j>,
            NativeRlcSolveReceiptV1,
            NativeRlcTrialAcceptanceV1,
        ),
        NativeRlcTrialFailureV1,
    >
    where
        Check: for<'a> FnOnce(NativeRlcTrialViewV1<'a>) -> NativeRlcTrialDecisionV1,
    {
        let mut once = Some(check);
        let mut borrowed = |view: NativeRlcTrialViewV1<'_>| {
            once.take().expect("one actual audited trial check")(view)
        };
        self.step_native_rlc_trial_borrowed(plan, history, p, cancel, None, &mut borrowed)
    }
    /// One explicitly selected, calibrated storage-indicator trial. No
    /// automatic retry, time controller or additional numerical solve.
    #[allow(clippy::too_many_arguments)]
    pub fn step_native_rlc_with_storage_indicator<'j>(
        &'j self,
        plan: &NativeRlcStepPlanV1<'j>,
        history: NativeRlcHistoryV1<'_, '_>,
        oldest: Option<&NativeRlcStateV1<'_>>,
        tolerance: &NativeRlcStorageToleranceV1<'_>,
        p: GmresPolicyV1,
        cancel: &AtomicBool,
    ) -> Result<
        (
            NativeRlcStateV1<'j>,
            NativeRlcSolveReceiptV1,
            NativeRlcStorageIndicatorReceiptV1,
        ),
        NativeRlcIndicatorTrialFailureV1,
    > {
        let mut prescribed = |_: NativeRlcTrialViewV1<'_>| {
            NativeRlcTrialDecisionV1::Accepted(NativeRlcTrialAcceptanceV1::Prescribed {
                witness: 0,
            })
        };
        let (state, receipt, accepted) = self
            .step_native_rlc_trial_borrowed(
                plan,
                history,
                p,
                cancel,
                Some(IndicatorTrialInputs { oldest, tolerance }),
                &mut prescribed,
            )
            .map_err(NativeRlcTrialFailureV1::indicator)?;
        let NativeRlcTrialAcceptanceV1::Indicator(indicator) = accepted else {
            unreachable!("actual indicator acceptance")
        };
        Ok((state, receipt, indicator))
    }
    #[allow(clippy::type_complexity, clippy::too_many_arguments)]
    fn step_native_rlc_trial_borrowed<'j>(
        &'j self,
        plan: &NativeRlcStepPlanV1<'j>,
        history: NativeRlcHistoryV1<'_, '_>,
        p: GmresPolicyV1,
        cancel: &AtomicBool,
        indicator: Option<IndicatorTrialInputs<'_, '_>>,
        check: &mut dyn for<'a> FnMut(NativeRlcTrialViewV1<'a>) -> NativeRlcTrialDecisionV1,
    ) -> Result<
        (
            NativeRlcStateV1<'j>,
            NativeRlcSolveReceiptV1,
            NativeRlcTrialAcceptanceV1,
        ),
        NativeRlcTrialFailureV1,
    > {
        let pd = &plan.receipt.descriptor;
        let method = pd.discretization.method;
        let phase = step_phase(method);
        let previous = history.previous;
        let step_index = {
            let mut m = Meter::new(self, cancel, phase, S::Entry);
            let mut lock = self.ctx.admission(cancel).map_err(|e| m.ledger(None, e))?;
            lock.job(self.key).map_err(|e| m.ledger(None, e))?;
            m.stage = S::Bind;
            bind_source_three!(self, &mut lock, m, plan.source);
            let _ = bind_pin!(self, &mut lock, m, &plan.ptr, O::Pointer);
            let _ = bind_pin!(self, &mut lock, m, &plan.rows, O::Rows);
            let _ = bind_pin!(self, &mut lock, m, &plan.values, O::Values);
            let _ = bind_pin!(self, &mut lock, m, &plan.scale, O::RowScale);
            let _ = bind_pin!(self, &mut lock, m, &plan.normal, O::NormalizedValues);
            let _ = bind_pin!(self, &mut lock, m, &previous.values, O::PreviousState);
            if let Some(o) = history.older {
                let _ = bind_pin!(self, &mut lock, m, &o.values, O::OlderState);
            }
            if let Some(inputs) = indicator {
                bind_indicator(self, &mut lock, inputs)
                    .map_err(NativeRlcTrialFailureV1::IndicatorInput)?;
            }
            drop(lock);
            m.stage = S::Validate;
            let index = validate_history(&m, &plan.source, method, history)?;
            validate_interval(&m, method, pd.discretization.previous_h_bits, history)?;
            if let Some(inputs) = indicator {
                validate_indicator(plan, history, inputs)
                    .map_err(NativeRlcTrialFailureV1::IndicatorInput)?;
            }
            index
        };
        let (
            output,
            solver,
            projection,
            prior,
            refinement,
            row_projection,
            audit,
            physical,
            preparation,
            acceptance,
            csc_validation_prepaid,
        ) = {
            let (original, original_prepaid) = validate_csc(
                self,
                (phase, false),
                pd.unknowns,
                &plan.ptr,
                &plan.rows,
                &plan.values,
                cancel,
            )?;
            let (normal, normal_prepaid) = validate_csc(
                self,
                (phase, true),
                pd.unknowns,
                &plan.ptr,
                &plan.rows,
                &plan.normal,
                cancel,
            )?;
            let csc_validation_prepaid = original_prepaid + normal_prepaid; // two completed bounded scans
            let interval = NativeInterval {
                h: f64::from_bits(pd.h_bits),
                evaluation: ResidualEvaluation::native_implicit(
                    plan.coefficients,
                    previous.as_slice(),
                    history.older.map(|s| s.as_slice()),
                ),
                history,
            };
            let ([rhs, normal_rhs], rr) = make_rhs(self, plan, phase, interval, cancel)?;
            observe_rhs(phase, &rhs, &normal_rhs);
            let probe_layout = equation_probe_layout(&plan.source, history);
            let mut probe = |kind: NativeRlcEquationProbeKindV1,
                             x: &[f64],
                             w: super::context_gmres::EquationWitnessMut<'_>,
                             rhs_out: &mut [f64]| {
                equation_probe(
                    self,
                    phase,
                    kind,
                    &plan.source,
                    &original,
                    &rhs,
                    &plan.scale,
                    interval,
                    &probe_layout,
                    x,
                    w,
                    rhs_out,
                    cancel,
                )
            };
            let mut select =
                |sweep: u8, x: &[f64], w: super::context_gmres::RowSelectionMut<'_>| {
                    row_select(self, phase, sweep, &original, x, w, cancel)
                };
            let result = self.gmres_csc_checked_equation(
                &normal,
                &normal_rhs,
                &original,
                &rhs,
                Some(&previous.values),
                &plan.scale,
                &probe_layout,
                &mut probe,
                &mut select,
                p,
                cancel,
                |x| {
                    let result = audit(
                        self,
                        phase,
                        &plan.source,
                        &original,
                        &rhs,
                        x,
                        NativeAuditView::Interval(interval),
                        cancel,
                    )?;
                    #[cfg(test)]
                    {
                        checkpoint(TestPoint::RlcAfterTrialAudit {
                            phase,
                            candidate_ptr: x.as_ptr() as usize,
                            len: x.len() as u64,
                        });
                        checkpoint(TestPoint::RlcBeforeTrialCheck {
                            phase,
                            candidate_ptr: x.as_ptr() as usize,
                            len: x.len() as u64,
                        });
                    }
                    Ok(result)
                },
                |x, audited| {
                    #[cfg(test)]
                    checkpoint(TestPoint::RlcTrialCheckEntered {
                        phase,
                        candidate_ptr: x.as_ptr() as usize,
                        len: x.len() as u64,
                    });
                    let decision = if let Some(inputs) = indicator {
                        indicator_check(self, plan, history, inputs, x, cancel)
                    } else {
                        check(NativeRlcTrialViewV1 {
                            phase,
                            step_index,
                            candidate: x,
                            audit: &audited.0,
                            physical: &audited.1,
                            plan: pd,
                            previous: &history.previous.descriptor,
                            older: history.older.map(|o| &o.descriptor),
                            previous_values: history.previous.as_slice(),
                            older_values: history.older.map(|o| o.as_slice()),
                        })
                    };
                    #[cfg(test)]
                    checkpoint(TestPoint::RlcAfterTrialCheck {
                        phase,
                        candidate_ptr: x.as_ptr() as usize,
                        len: x.len() as u64,
                        accepted: matches!(decision, NativeRlcTrialDecisionV1::Accepted(_)),
                    });
                    match decision {
                        NativeRlcTrialDecisionV1::Accepted(a) => Ok(a),
                        NativeRlcTrialDecisionV1::Rejected(reason) => Err(reason),
                    }
                },
            );
            let (
                output,
                solver,
                projection,
                prior,
                refinement,
                row_projection,
                (audit, physical),
                acceptance,
            ) = match result {
                Ok(v) => v,
                Err(super::context_gmres::GmresTrialFailure::Failed(e)) => {
                    return Err(solve_error(phase, e).into());
                }
                Err(super::context_gmres::GmresTrialFailure::DefectFailed(never)) => match never {},
                Err(e) => {
                    // The GMRES private Draft has already rolled back here.
                    // Assemble a single owned accrued domain prefix now.
                    macro_rules! trial {
                        ($gmres:expr,$audited:expr) => {{
                            let (audit, physical) = $audited;
                            NativeRlcAuditedTrialPrefixV1 {
                                csc_validation_prepaid,
                                phase,
                                step_index,
                                plan: *pd,
                                previous: history.previous.descriptor,
                                older: history.older.map(|o| o.descriptor),
                                rhs: rr,
                                audit,
                                physical,
                                gmres: $gmres.into_public(),
                            }
                        }};
                    }
                    return Err(match e {
                        super::context_gmres::GmresTrialFailure::CheckRejected {
                            reason,
                            audited,
                            prefix,
                        } => NativeRlcTrialFailureV1::CheckRejected {
                            reason,
                            trial: trial!(prefix, audited),
                        },
                        super::context_gmres::GmresTrialFailure::TrialCheckLedger {
                            when,
                            error,
                            audited,
                            prefix,
                            decision,
                        } => {
                            let indicator = match decision {
                                Some(Ok(NativeRlcTrialAcceptanceV1::Indicator(r)))
                                | Some(Err(NativeRlcTrialRejectReasonV1::IndicatorCompleted(r))) => {
                                    Some(NativeRlcStorageIndicatorEvidenceV1::Completed(r))
                                }
                                Some(Err(NativeRlcTrialRejectReasonV1::IndicatorFailed(p))) => {
                                    Some(NativeRlcStorageIndicatorEvidenceV1::Partial(p))
                                }
                                _ => None,
                            };
                            NativeRlcTrialFailureV1::TrialCheckLedger {
                                when,
                                error,
                                trial: trial!(prefix, audited),
                                indicator,
                            }
                        }
                        super::context_gmres::GmresTrialFailure::Failed(_) => {
                            unreachable!("handled solver failure")
                        }
                        super::context_gmres::GmresTrialFailure::DefectFailed(never) => {
                            match never {}
                        }
                    });
                }
            };
            let preparation = match method {
                NativeRlcMethodV1::BackwardEuler => {
                    NativeRlcSolvePreparationV1::BackwardEuler { rhs: rr }
                }
                NativeRlcMethodV1::Bdf2 => NativeRlcSolvePreparationV1::Bdf2 { rhs: rr },
            };
            (
                output,
                solver,
                projection,
                prior,
                refinement,
                row_projection,
                audit,
                physical,
                preparation,
                acceptance,
                csc_validation_prepaid,
            )
        };
        let (state, receipt) = after_gmres(
            plan.source,
            output,
            preparation,
            csc_validation_prepaid,
            solver,
            projection,
            prior,
            Some(refinement),
            Some(row_projection),
            audit,
            physical,
            Some(pd),
            Some(previous.values.owner_id()),
            step_index,
        );
        Ok((state, receipt, acceptance))
    }
}
// Actual live logical metadata, never the total of sequential drafts.
// Owner buffers and their table records are separately charged by the ledger.
const fn max_role(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}
const RLC_PROBE_OUTER: usize = size_of::<&SourcePins>()
    + size_of::<u128>()
    + 2 * size_of::<CanonicalCscViewV1>()
    + 2 * size_of::<PinnedF64V1>()
    + size_of::<NativeInterval>()
    + size_of::<NativeRlcRhsReceiptV1>()
    + size_of::<&NativeRlcPlanDescriptorV1>()
    + super::context_gmres::GMRES_CALLBACK_RETAINED_ROLE_BYTES_V2
    + super::context_gmres::GMRES_TRIAL_DECIDER_BYTES_V1
    + size_of::<Option<IndicatorTrialInputs>>();
const RLC_PROBE_RETAINED: usize = RLC_PROBE_OUTER
    + max_role(
        super::context_gmres::GMRES_EQUATION_RETAINED_BYTES_V1,
        super::context_gmres::GMRES_ROW_PROBE_RETAINED_BYTES_V1,
    );
// Active ledger admission/allocation has no already-created RLC error:
// the lower failure is converted only after the called frame returns.
const RLC_PROBE_ACTIVE_COMMON: usize =
    size_of::<ContextInner>() + size_of::<Draft<4>>() + size_of::<Meter>() + RLC_PROBE_RETAINED;
const RLC_PROBE_COMMON: usize = RLC_PROBE_ACTIVE_COMMON + size_of::<NativeRlcErrorV1>();
// The two U64 roles are dropped before a new four-role probe. The
// role shell counts their true Draft and distinct paid arithmetic frame.
const RLC_ROW_SELECT_BASE: usize = size_of::<ContextInner>()
    + RLC_PROBE_OUTER
    + super::context_gmres::GMRES_ROW_SELECT_RETAINED_BYTES_V1
    + size_of::<Draft<2>>()
    + size_of::<Meter>()
    + size_of::<NativeRlcErrorV1>();
const RLC_ROW_SELECT_ADMISSION: usize = RLC_ROW_SELECT_BASE
    + max_role(size_of::<RoleFailure>(), size_of::<StageFailure>())
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<ReservationEntry>()
    + size_of::<[usize; 48]>();
const RLC_ROW_SELECT_ARITHMETIC: usize = RLC_ROW_SELECT_BASE
    + size_of::<NativeCscDescriptorV1>()
    + 12 * size_of::<Interval>()
    + size_of::<[usize; 40]>();
const RLC_ROW_SELECT_RELEASE: usize = RLC_ROW_SELECT_BASE
    + size_of::<NativeRlcRowSelectionReceiptV1>()
    + size_of::<RoleFailure>()
    + size_of::<ReservationEntry>()
    + size_of::<ResolvedResourcePolicyV1>();
const RLC_ROW_SELECT_MAX: usize = max_role(
    RLC_ROW_SELECT_ADMISSION,
    max_role(RLC_ROW_SELECT_ARITHMETIC, RLC_ROW_SELECT_RELEASE),
);
// Stage admission and each later allocation/actual-capacity inspection
// are sequential. The four reservation entries are ledger-owned; stage
// admit<4,0> installs one Scratch entry per iteration and never creates
// a simultaneous four-entry local copy (there are zero final keys).
// Explicitly bound its role/length/byte/key arrays, active lock/policy/job
// and scalar arithmetic. Keep two key arrays conservatively across the
// choose_many return; the install loop moves just one entry at a time.
const RLC_PROBE_STAGE_ADMIT: usize = RLC_PROBE_ACTIVE_COMMON
    + size_of::<StageFailure>()
    + size_of::<std::sync::MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + size_of::<ReservationEntry>()
    + 2 * size_of::<[usize; 4]>()
    + 3 * size_of::<[u64; 4]>()
    + 2 * size_of::<[Key; 4]>()
    + size_of::<[u128; 6]>()
    + size_of::<[usize; 20]>();
// allocate_shared is one actual role. before_native reads one record;
// inspect_actual_role sees one copied entry and one scratch update. The
// native reserve itself is outside either lock, held in the Draft slot.
const RLC_PROBE_ALLOCATE: usize = RLC_PROBE_ACTIVE_COMMON
    + size_of::<RoleFailure>()
    + size_of::<std::sync::MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + size_of::<RoleRecord>()
    + 2 * size_of::<ReservationEntry>()
    + size_of::<RoleSpec>()
    + size_of::<RoleOp>()
    + size_of::<[u128; 6]>()
    + size_of::<[usize; 32]>();
// The called stage/native lock has dropped before Draft::err constructs
// the actual diagnostic. Its capacity arrays and moved failure record
// coexist, but not the stage/inspection ledger accounting locals.
const RLC_PROBE_ADMIT_ERROR: usize = RLC_PROBE_COMMON
    + max_role(size_of::<RoleFailure>(), size_of::<StageFailure>())
    + size_of::<NativeRlcRoleCapsV1>()
    + size_of::<[Option<u64>; 4]>()
    + size_of::<[u128; 4]>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<[usize; 24]>();
const RLC_PROBE_ADMISSION: usize = max_role(
    RLC_PROBE_STAGE_ADMIT,
    max_role(RLC_PROBE_ALLOCATE, RLC_PROBE_ADMIT_ERROR),
);
const RLC_RAW_VOLTAGE_DELTA_BYTES: usize = size_of::<[f64; 4]>()
    + size_of::<(bool, u64, usize)>()
    + 4 * size_of::<i128>()
    + size_of::<[usize; 6]>()
    + 2 * size_of::<Interval>();
const RLC_PROBE_ARITHMETIC: usize = RLC_PROBE_COMMON
    + RLC_RAW_VOLTAGE_DELTA_BYTES
    + size_of::<StorageLawWitness>()
    + size_of::<CompileSource>()
    + 2 * size_of::<EquationMerit>()
    + size_of::<NativeMnaDevice>()
    + size_of::<NullSink>()
    + 16 * size_of::<Interval>()
    + size_of::<[usize; 40]>();
// Actual Draft<4>::drop first takes/drops one raw buffer outside the
// ledger mutex. Equation-probe roles are all scratch (no prepared owners);
// count the generic optional pending-owner slot and actual raw holder.
// Then release_roles holds the four-slot final-key array even though
// all keys are None. Its record-copy and job-update passes are sequential.
const RLC_PROBE_RAW_DROP: usize = size_of::<RoleOp>()
    + max_role(
        size_of::<Option<NativeBuffer<Stamp>>>(),
        size_of::<Option<NativeBuffer<f64>>>(),
    )
    + size_of::<Option<Arc<OwnerInner<f64>>>>()
    + size_of::<[usize; 8]>();
const RLC_PROBE_RELEASE_ROLES: usize = size_of::<std::sync::MutexGuard<'static, LedgerState>>()
    + size_of::<[Option<(Key, Key)>; 4]>()
    + max_role(
        size_of::<RoleRecord>()
            + size_of::<ReservationEntry>()
            + size_of::<RoleSpec>()
            + size_of::<&OwnerEntry>()
            + size_of::<&PinEntry>()
            + size_of::<[usize; 12]>(),
        max_role(
            size_of::<JobEntry>()
                + size_of::<&mut JobEntry>()
                + size_of::<[u64; 6]>()
                + size_of::<[usize; 4]>(),
            size_of::<E>(),
        ),
    );
const RLC_PROBE_CLEANUP: usize = max_role(RLC_PROBE_RAW_DROP, RLC_PROBE_RELEASE_ROLES);
// On failed admitted operation, the mapped NativeRlcError is already
// formed and Meter was declared before Draft, hence both remain live
// during actual rollback. Success-only merit/receipt data need not survive.
const RLC_PROBE_ERROR_DROP: usize = RLC_PROBE_COMMON + RLC_PROBE_CLEANUP;
// Actual successful path seals work, then releases scratch, then forms
// the final receipt. Retain actual scalar merit/caps/status/counters but
// no still-unformed full receipt through the release ledger lock.
const RLC_PROBE_SUCCESS_RELEASE: usize = RLC_PROBE_ACTIVE_COMMON
    + size_of::<WorkPrepayReceiptV1>()
    + 2 * size_of::<EquationMerit>()
    + size_of::<[u64; 4]>()
    + size_of::<NativeRlcCorrectionRhsStatusV1>()
    + 2 * size_of::<Option<u64>>()
    + size_of::<[u64; 2]>()
    + size_of::<RoleFailure>()
    + size_of::<[usize; 8]>()
    + RLC_PROBE_CLEANUP;
const RLC_PROBE_RECEIPT_RETURN: usize = RLC_PROBE_ACTIVE_COMMON
    + size_of::<NativeRlcEquationProbeReceiptV1>()
    + size_of::<[usize; 16]>();
const RLC_PROBE_RETURN: usize = max_role(
    RLC_PROBE_ERROR_DROP,
    max_role(RLC_PROBE_SUCCESS_RELEASE, RLC_PROBE_RECEIPT_RETURN),
);
// Initial owns four compile pins and the rank/compile receipts. Step
// only borrows the already existing plan, owning its two RHS pins; the
// new correction receipt exists only on Step. These are distinct callers.
const RLC_AUDIT_DOMAIN_OUTER: usize = size_of::<NativeAuditView>()
    + 2 * size_of::<PinnedF64V1>()
    + 2 * size_of::<CanonicalCscViewV1>();
const RLC_AUDIT_SHARED_OUTER: usize =
    RLC_AUDIT_DOMAIN_OUTER + super::context_gmres::GMRES_CALLBACK_RETAINED_ROLE_BYTES_V2;
const RLC_INITIAL_OUTER: usize = size_of::<SourcePins>()
    + size_of::<u128>()
    + size_of::<RlcCompiledOwners>()
    + size_of::<NativeRlcCompileReceiptV1>()
    + size_of::<NativeRlcRankNormalizeReceiptV1>();
// The phase/step index, previous pointer and copied history references
// occupy the explicit per-phase scalar frame; no separately owned history.
const RLC_STEP_DOMAIN_OUTER: usize = size_of::<&SourcePins>()
    + size_of::<u128>()
    + size_of::<&NativeRlcStepPlanV1>()
    + size_of::<NativeRlcRhsReceiptV1>()
    + size_of::<&NativeRlcPlanDescriptorV1>()
    + size_of::<Option<IndicatorTrialInputs>>();
const RLC_STEP_OUTER: usize =
    RLC_STEP_DOMAIN_OUTER + super::context_gmres::GMRES_TRIAL_DECIDER_BYTES_V1;
const RLC_PRE_CORRECTION_OUTER: usize =
    RLC_AUDIT_SHARED_OUTER + max_role(RLC_INITIAL_OUTER, RLC_STEP_OUTER);
const RLC_AUDIT_OUTER: usize = RLC_AUDIT_SHARED_OUTER
    + max_role(
        RLC_INITIAL_OUTER,
        RLC_STEP_OUTER
            + size_of::<NativeRlcEquationCorrectionReceiptV1>()
            + size_of::<NativeRlcRowProjectionReceiptV1>(),
    );
const RLC_PROJECTION_ACTIVE: usize = size_of::<ContextInner>()
    + RLC_AUDIT_OUTER
    + size_of::<NativeRlcErrorV1>()
    + super::context_gmres::GMRES_EXACT_PROJECTION_EXTRA_BYTES_V1;
const RLC_PRIOR_ACTIVE: usize = size_of::<ContextInner>()
    + RLC_PRE_CORRECTION_OUTER
    + size_of::<NativeRlcErrorV1>()
    + size_of::<&PinnedF64V1>()
    + super::context_gmres::GMRES_EXACT_PRIOR_EXTRA_BYTES_V1;
const RLC_AUDIT_COMMON: usize = size_of::<ContextInner>()
    + size_of::<Draft<4>>()
    + size_of::<Meter>()
    + size_of::<NativeRlcErrorV1>()
    + RLC_AUDIT_OUTER;
const RLC_AUDIT_ADMISSION: usize = RLC_AUDIT_COMMON
    + max_role(size_of::<RoleFailure>(), size_of::<StageFailure>())
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 4 * size_of::<ReservationEntry>()
    + size_of::<[usize; 48]>();
const RLC_AUDIT_LOOP: usize = RLC_AUDIT_COMMON
    + size_of::<Powers>()
    + size_of::<Energies>()
    + size_of::<Option<GEnergy>>()
    + size_of::<CompileSource>()
    + size_of::<NativeAuditView>()
    + size_of::<ResidualEvaluation>()
    + size_of::<NullSink>()
    + size_of::<[usize; 32]>();
// Actual paid boundaries complete before local stamp / interval / G
// arithmetic begins. No live admission policy lock/JobEntry/ledger
// failure frame inside storage_law_witness or bdf2_storage_energy.
const RLC_AUDIT_PAID: usize = RLC_AUDIT_LOOP
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<E>()
    + size_of::<[u128; 12]>();
const RLC_AUDIT_ARITHMETIC: usize = RLC_AUDIT_LOOP
    + max_role(
        RLC_RAW_VOLTAGE_DELTA_BYTES + size_of::<StorageLawWitness>() + 16 * size_of::<Interval>(),
        size_of::<Bdf2StorageStep>() + 32 * size_of::<Interval>() + size_of::<StorageLawWitness>(),
    )
    + size_of::<NativeMnaDevice>()
    + size_of::<[u128; 12]>();
const RLC_AUDIT_RETURN: usize = RLC_AUDIT_COMMON
    + size_of::<Powers>()
    + size_of::<Energies>()
    + size_of::<Option<GEnergy>>()
    + size_of::<NativeRlcAuditReceiptV1>()
    + size_of::<NativeRlcPhysicalReceiptV1>()
    + size_of::<RoleFailure>()
    + size_of::<ReservationEntry>()
    + size_of::<ResolvedResourcePolicyV1>()
    + size_of::<[usize; 32]>();
// The private equation/normalization owners and GMRES draft are gone before
// the final public receipt is assembled. This is an independent bound.
// The implicit trial still carries the authenticated optional Q/tolerance
// borrow at state assembly; it is not another numeric owner.
const RLC_PUBLISH_STATE: usize = size_of::<ContextInner>()
    + size_of::<Option<IndicatorTrialInputs>>()
    + max_role(
        size_of::<SourcePins>()
            + size_of::<PinnedF64V1>()
            + size_of::<NativeRlcStateDescriptorV1>(),
        size_of::<NativeRlcStateV1>(),
    )
    + size_of::<[usize; 32]>();
const RLC_PUBLISH_INPUT: usize = RLC_PUBLISH_STATE
    + size_of::<u128>()
    + size_of::<NativeRlcSolvePreparationV1>()
    + size_of::<GmresReceiptV1>()
    + size_of::<NativeRlcProjectionReceiptV1>()
    + size_of::<Option<NativeRlcPriorReceiptV1>>()
    + size_of::<Option<NativeRlcEquationCorrectionReceiptV1>>()
    + size_of::<Option<NativeRlcRowProjectionReceiptV1>>()
    + size_of::<NativeRlcAuditReceiptV1>()
    + size_of::<NativeRlcPhysicalReceiptV1>()
    + size_of::<NativeRlcTrialAcceptanceV1>();
const RLC_PUBLISH_OUTPUT: usize = size_of::<ContextInner>()
    + size_of::<Option<IndicatorTrialInputs>>()
    + size_of::<NativeRlcSolveReceiptV1>()
    + size_of::<NativeRlcStateV1>()
    + size_of::<NativeRlcTrialAcceptanceV1>()
    + size_of::<[usize; 32]>();
const RLC_STATE_PUBLISH: usize = max_role(RLC_PUBLISH_INPUT, RLC_PUBLISH_OUTPUT);
const RLC_INDICATOR_ACTIVE: usize = size_of::<ContextInner>()
    + RLC_AUDIT_OUTER
    + size_of::<NativeRlcAuditReceiptV1>()
    + size_of::<NativeRlcPhysicalReceiptV1>()
    + max_role(
        max_role(RLC_INDICATOR_LAYOUT_BYTES_V1, RLC_INDICATOR_PAID_BYTES_V1),
        max_role(RLC_INDICATOR_MATH_BYTES_V1, RLC_INDICATOR_SEAL_BYTES_V1),
    );
const RLC_TRIAL_ACTIVE: usize = size_of::<ContextInner>()
    + RLC_AUDIT_OUTER
    + size_of::<NativeRlcAuditReceiptV1>()
    + size_of::<NativeRlcPhysicalReceiptV1>()
    + size_of::<NativeRlcTrialViewV1>()
    + size_of::<NativeRlcTrialDecisionV1>()
    + size_of::<std::sync::MutexGuard<'static, LedgerState>>()
    + size_of::<E>()
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<[usize; 32]>();
type RlcGmresTrialFailureV1 = super::context_gmres::GmresTrialFailure<
    NativeRlcErrorV1,
    NativeRlcTrialRejectReasonV1,
    (NativeRlcAuditReceiptV1, NativeRlcPhysicalReceiptV1),
    NativeRlcTrialAcceptanceV1,
    (),
    std::convert::Infallible,
>;
// Before return from GMRES: actual Draft/Meter, caller pins/plan and
// bounded checker are live with the accrued prefix and audited T moved
// into one terminal enum. No simultaneous health-lock or second prefix.
const RLC_TRIAL_GMRES_TERMINAL: usize = size_of::<ContextInner>()
    + RLC_AUDIT_DOMAIN_OUTER
    + RLC_STEP_OUTER
    + super::context_gmres::GMRES_TRIAL_TERMINAL_RETAINED_BYTES_V1
    + size_of::<RlcGmresTrialFailureV1>()
    + size_of::<[usize; 16]>();
// After actual GMRES rollback: move the returned prefix/audited T into
// the domain error. Input and output envelope share moved fields; count
// the greater actual enum layout, not two retained copies.
const RLC_TRIAL_DOMAIN_TERMINAL: usize = size_of::<ContextInner>()
    + size_of::<Option<IndicatorTrialInputs>>()
    + max_role(
        size_of::<RlcGmresTrialFailureV1>()
            + size_of::<u128>()
            + size_of::<NativeRlcRhsReceiptV1>()
            + size_of::<&NativeRlcPlanDescriptorV1>()
            + size_of::<NativeRlcHistoryV1>(),
        size_of::<NativeRlcTrialFailureV1>(),
    )
    + size_of::<[usize; 32]>();
// The terminal envelope remains live DURING actual reservation rollback.
// Count the real sequential cleanup passes separately from its construction.
const RLC_TRIAL_GMRES_DROP: usize = size_of::<ContextInner>()
    + RLC_AUDIT_DOMAIN_OUTER
    + RLC_STEP_OUTER
    + super::context_gmres::GMRES_TRIAL_TERMINAL_DROP_BYTES_V1
    + size_of::<RlcGmresTrialFailureV1>()
    + size_of::<[usize; 16]>();
// RLC local RHS pins release their pin counters first; only after the
// pin lock returns may the actual last-owner destructor run. The owner
// shell itself is already charged by its tracked allocation; here count
// the moved Vec and the destructor's borrowed shell/ledger control frame.
const RLC_RHS_PIN_CLEANUP_BYTES_V1: usize = max_role(
    size_of::<Option<Vec<f64>>>() + size_of::<&mut OwnerInner<f64>>(),
    size_of::<std::sync::MutexGuard<'static, LedgerState>>()
        + max_role(
            size_of::<PinEntry>()
                + size_of::<&mut JobEntry>()
                + 2 * size_of::<Key>()
                + size_of::<[u64; 3]>(),
            size_of::<&OwnerEntry>() + size_of::<&mut OwnerInner<f64>>() + size_of::<[u64; 2]>(),
        )
        + size_of::<[usize; 8]>(),
);
// At domain return the error enum has been formed; two actual RHS pins
// still drop one at a time before returning to the caller.
const RLC_TRIAL_DOMAIN_DROP: usize = size_of::<ContextInner>()
    + size_of::<Option<IndicatorTrialInputs>>()
    + size_of::<NativeRlcTrialFailureV1>()
    + 2 * size_of::<PinnedF64V1>()
    + size_of::<&NativeRlcStepPlanV1>()
    + size_of::<NativeRlcHistoryV1>()
    + RLC_RHS_PIN_CLEANUP_BYTES_V1
    + size_of::<[usize; 16]>();
const RLC_TRIAL_TERMINAL: usize = max_role(
    max_role(RLC_TRIAL_GMRES_TERMINAL, RLC_TRIAL_GMRES_DROP),
    max_role(
        RLC_TRIAL_DOMAIN_TERMINAL + 2 * size_of::<PinnedF64V1>(),
        RLC_TRIAL_DOMAIN_DROP,
    ),
);
// Once the actual decision is accepted the checker is consumed. Retain
// each complete solver/domain receipt once, and the small accepted payload
// through actual seal, scratch release, owner prepare and commit_set.
const RLC_TRIAL_ACCEPT_OUTER: usize = size_of::<ContextInner>()
    + RLC_AUDIT_DOMAIN_OUTER
    + RLC_STEP_DOMAIN_OUTER
    + size_of::<Option<NativeRlcProjectionReceiptV1>>()
    + size_of::<Option<NativeRlcPriorReceiptV1>>()
    + size_of::<Option<NativeRlcEquationCorrectionReceiptV1>>()
    + size_of::<Option<NativeRlcRowProjectionReceiptV1>>()
    + size_of::<NativeRlcAuditReceiptV1>()
    + size_of::<NativeRlcPhysicalReceiptV1>()
    + size_of::<NativeRlcTrialAcceptanceV1>();
const RLC_TRIAL_ACCEPT_FINAL: usize = RLC_TRIAL_ACCEPT_OUTER
    + max_role(
        super::context_gmres::GMRES_TRIAL_ACCEPT_SEAL_BYTES_V1,
        super::context_gmres::GMRES_TRIAL_ACCEPT_FINAL_BYTES_V1,
    );
type RlcAcceptedInnerV1<'j> = (
    PinnedF64V1<'j>,
    GmresReceiptV1,
    NativeRlcProjectionReceiptV1,
    Option<NativeRlcPriorReceiptV1>,
    NativeRlcEquationCorrectionReceiptV1,
    NativeRlcRowProjectionReceiptV1,
    NativeRlcAuditReceiptV1,
    NativeRlcPhysicalReceiptV1,
    NativeRlcSolvePreparationV1,
    NativeRlcTrialAcceptanceV1,
    u128,
);
// The genuine accepted output tuple returns from the inner scope while
// the two local RHS pins release. Physical state assembly happens later.
const RLC_TRIAL_DOMAIN_ACCEPT_DROP: usize = size_of::<ContextInner>()
    + size_of::<Option<IndicatorTrialInputs>>()
    + size_of::<RlcAcceptedInnerV1>()
    + 2 * size_of::<PinnedF64V1>()
    + size_of::<&NativeRlcStepPlanV1>()
    + size_of::<NativeRlcHistoryV1>()
    + RLC_RHS_PIN_CLEANUP_BYTES_V1
    + size_of::<[usize; 16]>();
// Pre-RHS bind/validation holds the optional indicator inputs and borrowed
// checker, but not a GMRES draft. Bind and descriptor validation are
// separate phases; the admission lock is dropped before validate_history.
const RLC_STEP_PREFLIGHT: usize = size_of::<ContextInner>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&NativeRlcStepPlanV1>()
    + size_of::<&NativeRlcPlanDescriptorV1>()
    + size_of::<NativeRlcHistoryV1>()
    + size_of::<GmresPolicyV1>()
    + size_of::<&AtomicBool>()
    + size_of::<Option<IndicatorTrialInputs>>()
    + size_of::<&mut dyn for<'a> FnMut(NativeRlcTrialViewV1<'a>) -> NativeRlcTrialDecisionV1>()
    + size_of::<Meter>()
    + size_of::<NativeRlcErrorV1>()
    + size_of::<NativeRlcIndicatorErrorV1>()
    + max_role(
        size_of::<std::sync::MutexGuard<'static, LedgerState>>()
            + size_of::<SourceBindingError>()
            + size_of::<PinEntry>()
            + size_of::<OwnerEntry>()
            + size_of::<JobEntry>(),
        size_of::<NativeRlcStorageToleranceDescriptorV1>()
            + size_of::<NativeRlcSourceReceiptV1>()
            + size_of::<&NativeRlcStateDescriptorV1>(),
    )
    + size_of::<[usize; 24]>();
// The outer public wrapper maps the moved private result only after RHS
// pin cleanup and the solve frame are gone; never hold two full prefixes.
const RLC_INDICATOR_PUBLIC_RETURN: usize = size_of::<ContextInner>()
    + size_of::<Option<IndicatorTrialInputs>>()
    + max_role(
        max_role(
            size_of::<NativeRlcTrialFailureV1>(),
            size_of::<NativeRlcIndicatorTrialFailureV1>(),
        ),
        size_of::<NativeRlcStateV1>()
            + size_of::<NativeRlcSolveReceiptV1>()
            + max_role(
                size_of::<NativeRlcTrialAcceptanceV1>(),
                size_of::<NativeRlcStorageIndicatorReceiptV1>(),
            ),
    )
    + size_of::<[usize; 16]>();
// The one genuine validator's local bound includes context/job and the
// three source pins it borrows. Account additional actual caller locals
// in separate phases, not the disjoint normalize/solve draft.
const RLC_CSC_BASE: usize = super::super::csc_native::CSC_VALIDATION_METADATA_BYTES_V1
    + size_of::<NativeRlcErrorV1>()
    + size_of::<&SourcePins>()
    + size_of::<u128>()
    + size_of::<[usize; 8]>();
const RLC_CSC_INITIAL: usize = RLC_CSC_BASE
    + size_of::<NativeRlcCompileReceiptV1>()
    + size_of::<NativeRlcRankNormalizeReceiptV1>()
    + size_of::<CanonicalCscViewV1>()
    + 3*size_of::<PinnedF64V1>() // original values and two RHS/normal pins not in validator's 3 inputs
    + size_of::<ResidualEvaluation>()
    + size_of::<GmresPolicyV1>();
const RLC_CSC_PLAN: usize = RLC_CSC_BASE
    + size_of::<NativeRlcCompileReceiptV1>()
    + size_of::<ImplicitDiscretization>()
    + size_of::<NativeRlcDiscretizationV1>()
    + size_of::<NativeRlcHistoryV1>()
    + size_of::<WorkPrepayReceiptV1>();
// Actual plan receipt is constructed after rank normalization and all
// draft internals are gone; the final genuine plan publication lock
// sees its five pin handles and scalar-bearing receipt.
const RLC_PLAN_PUBLISH: usize = size_of::<ContextInner>()
    + size_of::<NativeRlcPlanReceiptV1>()
    + size_of::<SourcePins>()
    + 2 * size_of::<PinnedU64V1>()
    + 3 * size_of::<PinnedF64V1>()
    + size_of::<ImplicitDiscretization>()
    + size_of::<NativeRlcHistoryV1>()
    + max_role(
        size_of::<std::sync::MutexGuard<'static, LedgerState>>()
            + size_of::<JobEntry>()
            + size_of::<NativeRlcErrorV1>()
            + size_of::<E>(),
        size_of::<[usize; 16]>(),
    )
    + size_of::<[usize; 16]>();
const RLC_CSC_STEP: usize = RLC_CSC_BASE
    + size_of::<CanonicalCscViewV1>() // completed original view on normalized validation
    + size_of::<&NativeRlcStepPlanV1>() + size_of::<&NativeRlcPlanDescriptorV1>()
    + size_of::<NativeRlcHistoryV1>() + size_of::<Option<IndicatorTrialInputs>>()
    + size_of::<&mut dyn for<'a> FnMut(NativeRlcTrialViewV1<'a>)->NativeRlcTrialDecisionV1>()
    + size_of::<GmresPolicyV1>();
pub const NATIVE_RLC_METADATA_ROLES_V1: [usize; 5] = [
    super::context_mna_compile::RLC_COMPILE_METADATA_BYTES_V1,
    max_role(
        RLC_TOLERANCE_METADATA_BYTES_V1,
        max_role(
            RLC_STEP_PREFLIGHT,
            size_of::<ContextInner>()
                + size_of::<Meter>()
                + size_of::<NativeRlcSourceV1>()
                + size_of::<NativeRlcErrorV1>()
                + size_of::<JobBudgetV1>()
                + size_of::<JobEntry>()
                + 3 * size_of::<PinEntry>()
                + 3 * size_of::<OwnerEntry>()
                + size_of::<[usize; 40]>(),
        ),
    ),
    max_role(
        max_role(max_role(RLC_CSC_INITIAL, RLC_CSC_PLAN), RLC_PLAN_PUBLISH),
        size_of::<ContextInner>()
            + size_of::<u128>()
            + size_of::<Draft<6>>()
            + size_of::<Meter>()
            + size_of::<NativeRlcErrorV1>()
            + size_of::<NativeRlcRankNormalizeReceiptV1>()
            + size_of::<NativeRlcCompileReceiptV1>()
            + size_of::<ImplicitDiscretization>()
            + size_of::<NativeRlcDiscretizationV1>()
            + size_of::<NativeRlcHistoryV1>()
            + size_of::<WorkPrepayReceiptV1>()
            + size_of::<RlcCompiledOwners>()
            + size_of::<CanonicalCscViewV1>()
            + size_of::<RoleFailure>()
            + size_of::<StageFailure>()
            + 2 * size_of::<ResolvedResourcePolicyV1>()
            + 2 * size_of::<JobEntry>()
            + 4 * size_of::<ReservationEntry>()
            + 4 * size_of::<OwnerEntry>()
            + 4 * size_of::<PinEntry>()
            + 2 * size_of::<PendingCommitMember>()
            + 2 * size_of::<CommitKeyRecord>()
            + size_of::<[usize; 48]>(),
    ),
    max_role(
        RLC_CSC_STEP,
        size_of::<ContextInner>()
            + size_of::<u128>()
            + size_of::<Draft<4>>()
            + size_of::<Meter>()
            + size_of::<NativeRlcErrorV1>()
            + size_of::<Option<IndicatorTrialInputs>>()
            + size_of::<&mut dyn for<'a> FnMut(NativeRlcTrialViewV1<'a>) -> NativeRlcTrialDecisionV1>(
            )
            + size_of::<NativeRlcHistoryV1>()
            + size_of::<&NativeRlcStepPlanV1>()
            + size_of::<NativeRlcRhsReceiptV1>()
            + size_of::<NativeInterval>()
            + size_of::<CompileSource>()
            + size_of::<ResidualEvaluation>()
            + size_of::<NativeMnaDevice>()
            + size_of::<&NativeRlcPlanDescriptorV1>()
            + 2 * size_of::<CanonicalCscViewV1>()
            + size_of::<RoleFailure>()
            + size_of::<StageFailure>()
            + 2 * size_of::<ResolvedResourcePolicyV1>()
            + 2 * size_of::<JobEntry>()
            + 4 * size_of::<ReservationEntry>()
            + 2 * size_of::<OwnerEntry>()
            + 2 * size_of::<PinEntry>()
            + 2 * size_of::<PendingCommitMember>()
            + 2 * size_of::<CommitKeyRecord>()
            + size_of::<[usize; 48]>(),
    ),
    max_role(
        max_role(
            max_role(
                max_role(RLC_PROBE_ADMISSION, RLC_ROW_SELECT_MAX),
                max_role(
                    max_role(
                        RLC_INDICATOR_ACTIVE,
                        max_role(RLC_TRIAL_ACTIVE, RLC_TRIAL_TERMINAL),
                    ),
                    max_role(RLC_TRIAL_ACCEPT_FINAL, RLC_TRIAL_DOMAIN_ACCEPT_DROP),
                ),
            ),
            max_role(RLC_PROBE_ARITHMETIC, RLC_PROBE_RETURN),
        ),
        max_role(
            max_role(
                RLC_PRIOR_ACTIVE,
                size_of::<ContextInner>()
                    + RLC_PROBE_OUTER
                    + super::context_gmres::GMRES_EQUATION_DECISION_BYTES_V1,
            ),
            max_role(
                RLC_PROJECTION_ACTIVE,
                max_role(
                    max_role(
                        RLC_AUDIT_ADMISSION,
                        max_role(RLC_AUDIT_ARITHMETIC, RLC_AUDIT_PAID),
                    ),
                    max_role(
                        RLC_AUDIT_RETURN,
                        max_role(RLC_STATE_PUBLISH, RLC_INDICATOR_PUBLIC_RETURN),
                    ),
                ),
            ),
        ),
    ),
];
// Zero-sized array equality preserves the exact hard bound and emits the
// actual excess byte count in compiler diagnostics, rather than hiding it
// behind a single combined panic. No increase of the shell/cap.
const _: [(); 0] = [(); NATIVE_RLC_METADATA_ROLES_V1[0].saturating_sub(SHELL_BYTES as usize)];
const _: [(); 0] = [(); NATIVE_RLC_METADATA_ROLES_V1[1].saturating_sub(SHELL_BYTES as usize)];
const _: [(); 0] = [(); NATIVE_RLC_METADATA_ROLES_V1[2].saturating_sub(SHELL_BYTES as usize)];
const _: [(); 0] = [(); NATIVE_RLC_METADATA_ROLES_V1[3].saturating_sub(SHELL_BYTES as usize)];
const _: [(); 0] = [(); NATIVE_RLC_METADATA_ROLES_V1[4].saturating_sub(SHELL_BYTES as usize)];

#[cfg(test)]
mod exact_point_interval_public {
    use super::*;
    #[test]
    fn exact_boundaries_and_nonzero_erasure_enclosures() {
        let p = |a| Interval::point(a);
        let max = p(f64::MAX).times(p(1.), F::StorageLaw).unwrap();
        assert_eq!(
            (max.lo.to_bits(), max.hi.to_bits()),
            (f64::MAX.to_bits(), f64::MAX.to_bits())
        );
        let half = p(f64::MAX).times(p(0.5), F::StorageLaw).unwrap();
        assert_eq!(half.lo.to_bits(), (0.5 * f64::MAX).to_bits());
        assert_eq!(half.lo, half.hi);
        let diff = p(1.).minus(p(0.75), F::StorageLaw).unwrap();
        assert_eq!((diff.lo, diff.hi), (0.25, 0.25));
        let rounded = p(1.).plus(p(2_f64.powi(-54)), F::StorageLaw).unwrap();
        assert!(rounded.lo < 1. && rounded.hi > 1.);
        let min = f64::from_bits(1);
        let erased = p(min).times(p(0.5), F::StorageLaw).unwrap();
        assert!(erased.lo < 0. && erased.hi > 0.);
        assert!(p(f64::MAX).times(p(2.), F::StorageLaw).is_err());
    }
}

#[cfg(test)]
mod private_trial_regression {
    use super::*;

    fn reject_then_retry<'j>(
        ctx: &ResourceContextV1,
        job: &'j JobBudgetV1,
        plan: &NativeRlcStepPlanV1<'j>,
        history: NativeRlcHistoryV1<'_, '_>,
        policy: GmresPolicyV1,
        cancel: &AtomicBool,
        expected: [f64; 2],
    ) -> NativeRlcStateV1<'j> {
        let before = ctx.snapshot().unwrap();
        let previous = history.previous.descriptor();
        let old: [f64; 2] = history.previous.as_slice().try_into().unwrap();
        let older = history.older.map(|s| s.descriptor());
        let older_raw: Option<[f64; 2]> = history.older.map(|s| s.as_slice().try_into().unwrap());
        let plan_before = plan.descriptor();
        let mut calls = 0;
        let mut candidate = [0_u64; 2];
        let rejected = job.step_native_rlc_trial(plan, history, policy, cancel, |v| {
            calls += 1;
            assert_eq!(v.previous, &previous);
            assert_eq!(v.older, older.as_ref());
            assert_eq!(v.plan, &plan_before);
            assert_eq!(v.previous_values, &old);
            assert_eq!(v.older_values, older_raw.as_ref().map(|x| x.as_slice()));
            assert_eq!(v.candidate.len(), 2);
            for (w, x) in candidate.iter_mut().zip(v.candidate) {
                *w = x.to_bits();
            }
            assert!(v.physical.max_storage_relative <= 64. * f64::EPSILON);
            NativeRlcTrialDecisionV1::Rejected(NativeRlcTrialRejectReasonV1::Deliberate(17))
        });
        assert_eq!(calls, 1);
        let Err(NativeRlcTrialFailureV1::CheckRejected {
            reason: NativeRlcTrialRejectReasonV1::Deliberate(17),
            trial,
        }) = rejected
        else {
            panic!("audited trial must reject before publication")
        };
        assert_eq!(trial.previous, previous);
        assert_eq!(trial.older, older);
        assert_eq!(trial.plan, plan_before);
        assert_eq!(trial.gmres.work.barriers, 3);
        assert_eq!(
            trial.gmres.work.prepaid,
            trial.gmres.work.authorized + u128::from(trial.gmres.work.unused)
        );
        let after = ctx.snapshot().unwrap();
        assert_eq!(
            (
                after.committed_bytes,
                after.pending_bytes,
                after.live_owners,
                after.live_reservations,
                after.live_pin_slots
            ),
            (
                before.committed_bytes,
                before.pending_bytes,
                before.live_owners,
                before.live_reservations,
                before.live_pin_slots
            )
        );
        assert!(
            after.work_spent - before.work_spent
                >= trial.gmres.work.prepaid + trial.rhs.work.prepaid + trial.audit.work.prepaid
        );
        assert_eq!(history.previous.descriptor(), previous);
        assert_eq!(history.previous.as_slice(), &old);
        assert_eq!(history.older.map(|s| s.descriptor()), older);
        assert_eq!(
            history.older.map(|s| s.as_slice()),
            older_raw.as_ref().map(|x| x.as_slice())
        );
        assert_eq!(plan.descriptor(), plan_before);
        // The ordinary prescribed entrypoint accepts the identical genuine
        // history; the rejected private candidate was never a state owner.
        let (accepted, receipt) = job
            .step_native_rlc(plan, history, policy, cancel)
            .expect("retry succeeds");
        for ((a, w), e) in accepted.as_slice().iter().zip(candidate).zip(expected) {
            assert_eq!(a.to_bits(), w);
            assert!((a - e).abs() <= 128. * f64::EPSILON * e.abs().max(1.));
        }
        assert_eq!(receipt.solver.progress, trial.gmres.progress);
        assert_eq!(receipt.solver.work.authorized, trial.gmres.work.authorized);
        assert_eq!(receipt.solver.work.barriers, trial.gmres.work.barriers + 1);
        assert_eq!(receipt.audit, trial.audit);
        assert_eq!(receipt.physical, trial.physical);
        assert_eq!(
            accepted.descriptor().predecessor_owner_id,
            Some(previous.owner_id)
        );
        let finished = ctx.snapshot().unwrap();
        assert_eq!(finished.live_owners, before.live_owners + 1);
        assert_eq!(
            finished.committed_bytes,
            before.committed_bytes + accepted.values().capacity_bytes()
        );
        assert_eq!((finished.pending_bytes, finished.live_reservations), (0, 0));
        accepted
    }

    #[test]
    fn audited_be_and_nonuniform_bdf2_rejection_reclaims_draft_and_prescribed_retry() {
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
                owners: 48,
                reservations: 24,
                pins: 48,
                metadata_bytes: 1_000_000,
            },
            &cancel,
        )
        .unwrap();
        let job = ctx.open_job(limits, &cancel).unwrap();
        let x = u64::MAX;
        let (records, _) = job
            .import_u64(&[0, 0, 1, x, x, 4, 0, 1, x, x, 2, 1, 0, x, x], &cancel)
            .unwrap();
        let (parameters, _) = job.import_f64(&[1., 1., 1.], &cancel).unwrap();
        let (initials, _) = job.import_f64(&[0., 0., 0.], &cancel).unwrap();
        let src = job
            .bind_native_rlc_source(1, &records, &parameters, &initials, &cancel)
            .unwrap();
        let policy = GmresPolicyV1 {
            restart: 2,
            max_iterations: 16,
            relative_tolerance: 1e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-8,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        };
        let (initial, _) = job.initialize_native_rlc(&src, policy, &cancel).unwrap();
        let history = NativeRlcHistoryV1 {
            previous: &initial,
            older: None,
        };
        let be = job
            .prepare_native_rlc_step(&src, NativeRlcMethodV1::BackwardEuler, 1., history, &cancel)
            .unwrap();
        let old = reject_then_retry(&ctx, &job, &be, history, policy, &cancel, [0.5, 0.5]);
        drop(be);
        let history = NativeRlcHistoryV1 {
            previous: &old,
            older: Some(&initial),
        };
        let bdf = job
            .prepare_native_rlc_step(&src, NativeRlcMethodV1::Bdf2, 0.5, history, &cancel)
            .unwrap();
        let next = reject_then_retry(
            &ctx,
            &job,
            &bdf,
            history,
            policy,
            &cancel,
            [15. / 22., 7. / 22.],
        );
        assert_eq!(next.descriptor().step_index, 2);
    }

    // The physical source is a unit grounded R/C with unit injection.
    // Analytic BE voltages are 0,1/2,3/4; next fixed BDF2 voltage is 9/10.
    // Predictor indicator: first BE error magnitude 1/4, third (BDF2)
    // error magnitude 3/110; 0.5 accepts and 0.001 rejects.
    #[test]
    fn manual_storage_indicator_accepts_be_and_rejects_then_retries_bdf2() {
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
                reservations: 32,
                pins: 64,
                metadata_bytes: 1_000_000,
            },
            &cancel,
        )
        .unwrap();
        let job = ctx.open_job(limits, &cancel).unwrap();
        let x = u64::MAX;
        let (records, _) = job
            .import_u64(&[0, 0, 1, x, x, 4, 0, 1, x, x, 2, 1, 0, x, x], &cancel)
            .unwrap();
        let (parameters, _) = job.import_f64(&[1., 1., 1.], &cancel).unwrap();
        let (initials, _) = job.import_f64(&[0., 0., 0.], &cancel).unwrap();
        let (loose, _) = job.import_f64(&[0.5, 0.], &cancel).unwrap();
        let (tight, _) = job.import_f64(&[0.001, 0.], &cancel).unwrap();
        let src = job
            .bind_native_rlc_source(1, &records, &parameters, &initials, &cancel)
            .unwrap();
        let tol_loose = job
            .bind_native_rlc_storage_tolerances(&src, &loose, &cancel)
            .unwrap();
        let tol_tight = job
            .bind_native_rlc_storage_tolerances(&src, &tight, &cancel)
            .unwrap();
        assert_eq!(tol_loose.descriptor().storage_count, 1);
        assert_eq!(tol_loose.descriptor().work.authorized, 8);
        assert_eq!(tol_tight.descriptor().work.authorized, 8);
        let policy = GmresPolicyV1 {
            restart: 2,
            max_iterations: 16,
            relative_tolerance: 1e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-8,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        };
        let (initial, initial_receipt) = job.initialize_native_rlc(&src, policy, &cancel).unwrap();
        let NativeRlcSolvePreparationV1::Initial { compile, .. } = initial_receipt.preparation
        else {
            panic!("genuine initial receipt")
        };
        let csc_work = |n: u64, m: u64| 3 * u128::from(n) + 4 * u128::from(m) + 2;
        assert_eq!(
            initial_receipt.csc_validation_prepaid,
            2 * csc_work(compile.unknowns, compile.nnz)
        );
        let h0 = NativeRlcHistoryV1 {
            previous: &initial,
            older: None,
        };
        let be = job
            .prepare_native_rlc_step(&src, NativeRlcMethodV1::BackwardEuler, 1., h0, &cancel)
            .unwrap();
        assert_eq!(
            be.receipt().csc_validation_prepaid,
            csc_work(be.descriptor().unknowns, be.descriptor().nnz)
        );
        let (one, one_receipt, first) = job
            .step_native_rlc_with_storage_indicator(&be, h0, None, &tol_loose, policy, &cancel)
            .unwrap();
        assert_eq!(first.decision, NativeRlcStorageIndicatorDecisionV1::Accept);
        assert_eq!(first.work.authorized, 2160);
        assert_eq!(
            one_receipt.csc_validation_prepaid,
            2 * be.receipt().csc_validation_prepaid
        );
        assert!((f64::from_bits(first.squared_lower_bits) - 0.25).abs() <= 128. * f64::EPSILON);
        assert!((f64::from_bits(first.squared_upper_bits) - 0.25).abs() <= 128. * f64::EPSILON);
        assert!((one.as_slice()[0] - 0.5).abs() <= 128. * f64::EPSILON);
        drop(be);
        let h1 = NativeRlcHistoryV1 {
            previous: &one,
            older: None,
        };
        let be = job
            .prepare_native_rlc_step(&src, NativeRlcMethodV1::BackwardEuler, 1., h1, &cancel)
            .unwrap();
        let (two, _) = job.step_native_rlc(&be, h1, policy, &cancel).unwrap();
        assert!((two.as_slice()[0] - 0.75).abs() <= 128. * f64::EPSILON);
        drop(be);
        let history = NativeRlcHistoryV1 {
            previous: &two,
            older: Some(&one),
        };
        let before_plan = ctx.snapshot().unwrap();
        let bdf = job
            .prepare_native_rlc_step(&src, NativeRlcMethodV1::Bdf2, 1., history, &cancel)
            .unwrap();
        let before = ctx.snapshot().unwrap();
        let plan_receipt = bdf.receipt();
        assert_eq!(
            plan_receipt.csc_validation_prepaid,
            csc_work(
                plan_receipt.descriptor.unknowns,
                plan_receipt.descriptor.nnz
            )
        );
        assert_eq!(
            before.work_spent - before_plan.work_spent,
            plan_receipt.coefficient_work.prepaid
                + plan_receipt.compile.work.prepaid
                + plan_receipt.rank_normalize.work.prepaid
                + plan_receipt.csc_validation_prepaid
        );
        let saved = [two.descriptor(), one.descriptor(), initial.descriptor()];
        let saved_raw = [
            two.as_slice().to_vec(),
            one.as_slice().to_vec(),
            initial.as_slice().to_vec(),
        ];
        let plan_before = bdf.descriptor();
        use super::super::context_gmres::{
            GmresRowProjectionObservationPhaseV1 as BPhase, TEST_GMRES_ROW_PROJECTION_PROBE,
        };
        let b_paid = std::rc::Rc::new(std::cell::Cell::new(0_u128));
        let observed = std::rc::Rc::clone(&b_paid);
        TEST_GMRES_ROW_PROJECTION_PROBE.with(|p| {
            *p.borrow_mut() = Some(Box::new(move |o| {
                let extra = match o.phase {
                    BPhase::Proposal => o.selection.map_or(0, |s| s.work.prepaid),
                    BPhase::Decision => o.proposed.map_or(0, |s| s.work.prepaid),
                    _ => 0,
                };
                observed.set(observed.get() + extra);
            }))
        });
        let failure = job.step_native_rlc_with_storage_indicator(
            &bdf,
            history,
            Some(&initial),
            &tol_tight,
            policy,
            &cancel,
        );
        TEST_GMRES_ROW_PROJECTION_PROBE.with(|p| *p.borrow_mut() = None);
        let (trial, rejected) = match failure {
            Err(NativeRlcIndicatorTrialFailureV1::RejectThreshold { trial, indicator }) => {
                (trial, indicator)
            }
            _ => panic!("expected genuine threshold rejection"),
        };
        assert_eq!(
            rejected.decision,
            NativeRlcStorageIndicatorDecisionV1::RejectThreshold
        );
        assert_eq!(rejected.work.authorized, 6224);
        assert!(f64::from_bits(rejected.squared_lower_bits) > 1.);
        let after = ctx.snapshot().unwrap();
        assert_eq!(
            (
                after.committed_bytes,
                after.pending_bytes,
                after.live_owners,
                after.live_reservations,
                after.live_pin_slots
            ),
            (
                before.committed_bytes,
                before.pending_bytes,
                before.live_owners,
                before.live_reservations,
                before.live_pin_slots
            )
        );
        let a = trial.gmres.refinement.as_ref().expect("actual Stage A");
        let b = trial.gmres.row_projection.as_ref().expect("actual Stage B");
        assert_eq!(
            trial.csc_validation_prepaid,
            2 * plan_receipt.csc_validation_prepaid
        );
        assert_eq!(b.auxiliary_prepaid, b_paid.get());
        let a_paid = a.current.work.prepaid
            + a.proposed.as_ref().map_or(0, |r| r.work.prepaid)
            + a.retained.as_ref().map_or(0, |r| r.work.prepaid);
        assert_eq!(
            after.work_spent - before.work_spent,
            rejected.work.prepaid
                + trial.gmres.work.prepaid
                + trial.rhs.work.prepaid
                + trial.audit.work.prepaid
                + trial.csc_validation_prepaid
                + a_paid
                + b.auxiliary_prepaid
        );
        for (s, (d, raw)) in [&two, &one, &initial]
            .into_iter()
            .zip(saved.into_iter().zip(saved_raw))
        {
            assert_eq!(s.descriptor(), d);
            assert_eq!(s.as_slice(), raw.as_slice());
        }
        assert_eq!(bdf.descriptor(), plan_before);
        let (next, receipt, accepted) = job
            .step_native_rlc_with_storage_indicator(
                &bdf,
                history,
                Some(&initial),
                &tol_loose,
                policy,
                &cancel,
            )
            .unwrap();
        assert_eq!(
            accepted.decision,
            NativeRlcStorageIndicatorDecisionV1::Accept
        );
        assert_eq!(accepted.work, rejected.work);
        assert_eq!(receipt.csc_validation_prepaid, trial.csc_validation_prepaid);
        assert_eq!(receipt.audit, trial.audit);
        assert_eq!(receipt.physical, trial.physical);
        assert_eq!(receipt.solver.progress, trial.gmres.progress);
        assert_eq!(
            next.descriptor().predecessor_owner_id,
            Some(two.descriptor().owner_id)
        );
        assert!((next.as_slice()[0] - 0.9).abs() <= 128. * f64::EPSILON);
        let done = ctx.snapshot().unwrap();
        assert_eq!(done.live_owners, before.live_owners + 1);
        assert_eq!(
            done.committed_bytes,
            before.committed_bytes + next.values().capacity_bytes()
        );
        assert_eq!((done.pending_bytes, done.live_reservations), (0, 0));
    }
}
