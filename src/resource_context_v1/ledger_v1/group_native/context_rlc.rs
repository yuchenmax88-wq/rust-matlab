//! Passive fixed-h native transient. All numeric owners use the shared ledger.
#![allow(clippy::result_large_err)]
#![allow(clippy::large_enum_variant)]
#![allow(clippy::needless_range_loop)]
use super::super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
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
    BeStep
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
    Audit,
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
    Reciprocal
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
    BackwardEuler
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
receipt!(NativeRlcPlanDescriptorV1, nodes:u64, unknowns:u64, devices:u64, nnz:u64, source_owner_ids:[Key;3], plan_owner_ids:[Key;5], capacity_bytes:[u64;5], distinct_source_bytes:u128, h_bits:u64, a0_bits:u64);
receipt!(NativeRlcStateDescriptorV1, phase:NativeRlcStatePhaseV1, unknowns:u64, source_owner_ids:[Key;3], plan_owner_ids:Option<[Key;5]>, step_index:u64, h_bits:Option<u64>, a0_bits:Option<u64>, owner_id:Key, capacity_bytes:u64);
receipt!(NativeRlcCompileReceiptV1, nodes:u64, unknowns:u64, devices:u64, voltage_sources:u64, capacitors:u64, inductors:u64, terms:u64, nnz:u64, source_owner_ids:[Key;3], owner_ids:[Key;4], lengths:[u64;7], requested_bytes:[u128;7], actual_capacity_bytes:[u64;7], work:WorkPrepayReceiptV1);
receipt!(NativeRlcRankNormalizeReceiptV1, lengths:[u64;6], requested_bytes:[u128;6], actual_capacity_bytes:[Option<u64>;6], work:WorkPrepayReceiptV1, normalized_owner_ids:[Key;2]);
receipt!(NativeRlcRhsReceiptV1, lengths:[u64;4], requested_bytes:[u128;4], actual_capacity_bytes:[u64;4], owner_ids:[Key;2], work:WorkPrepayReceiptV1);
receipt!(NativeRlcAuditReceiptV1, lengths:[u64;4], requested_bytes:[u128;4], actual_capacity_bytes:[u64;4], work:WorkPrepayReceiptV1);
receipt!(NativeRlcPlanReceiptV1, descriptor:NativeRlcPlanDescriptorV1, compile:NativeRlcCompileReceiptV1, rank_normalize:NativeRlcRankNormalizeReceiptV1, normalization_owner_ids:[Key;2]);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRlcSolvePreparationV1 {
    Initial {
        compile: NativeRlcCompileReceiptV1,
        rank_normalize: NativeRlcRankNormalizeReceiptV1,
    },
    BackwardEuler {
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
    pub energy: Option<NativeRlcEnergyV1>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeRlcSolveReceiptV1 {
    pub state: NativeRlcStateDescriptorV1,
    pub preparation: NativeRlcSolvePreparationV1,
    pub solver: GmresReceiptV1,
    pub projection: NativeRlcProjectionReceiptV1,
    pub prior: Option<NativeRlcPriorReceiptV1>,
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
pub struct NativeRlcBePlanV1<'j> {
    source: SourcePins<'j>,
    ptr: PinnedU64V1<'j>,
    rows: PinnedU64V1<'j>,
    values: PinnedF64V1<'j>,
    scale: PinnedF64V1<'j>,
    normal: PinnedF64V1<'j>,
    receipt: NativeRlcPlanReceiptV1,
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
impl NativeRlcBePlanV1<'_> {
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
    JacobianEntries, NativeMnaDevice, ResidualEvaluation, ResidualMethod, Stamp, native_mna_stamp,
    native_rlc_reading, normalized_value, stamp_sum, upper_stamp_sum,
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
) -> A<CanonicalCscViewV1<'a>> {
    let (phase, normal) = validation;
    job.validate_csc(CscShapeV1 { rows: n, cols: n }, ptr, rows, values, cancel)
        .map_err(|error| ErrV::Csc {
            phase,
            normalized: normal,
            error,
        })
}
fn make_rhs<'j>(
    job: &'j JobBudgetV1,
    plan: &NativeRlcBePlanV1<'_>,
    evaluation: ResidualEvaluation<'_>,
    cancel: &AtomicBool,
) -> A<([PinnedF64V1<'j>; 2], NativeRlcRhsReceiptV1)> {
    let mut m = Meter::new(job, cancel, P::BeStep, S::Rhs);
    let src = plan.source.view(evaluation);
    let n = src.unknown;
    let mut d = Draft::new(job, &RHS, &RHS_ROLES, Group::Rhs, P::BeStep, S::Rhs);
    d.admit::<2, 0>(
        &m,
        [0, 1],
        [n, n],
        2 * n as u128 + 128 * plan.source.receipt.devices as u128,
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
    Ok((
        pins,
        NativeRlcRhsReceiptV1 {
            lengths: d.lengths,
            requested_bytes: d.requested,
            actual_capacity_bytes: d.actual.map(|x| x.unwrap()),
            owner_ids,
            work,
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
        if self.exact() && r.exact() && self.lo == -r.lo {
            return Ok(Self::point(0.));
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
    if scale == 0. {
        if upper == 0. {
            return Ok(0.);
        }
        return Err(math_err(code, label));
    }
    if upper > REL * scale {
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
struct NativeInterval<'a> {
    h: f64,
    evaluation: ResidualEvaluation<'a>,
}
#[derive(Clone, Copy)]
enum NativeAuditView<'a> {
    Initial(ResidualEvaluation<'a>),
    Interval(NativeInterval<'a>),
}

#[allow(clippy::too_many_arguments)] // Borrowed original physical operands.
fn audit(
    job: &JobBudgetV1,
    phase: P,
    source: &SourcePins<'_>,
    a: &CanonicalCscViewV1<'_>,
    b: &PinnedF64V1<'_>,
    x: &[f64],
    evaluation: NativeAuditView<'_>,
    cancel: &AtomicBool,
) -> A<(NativeRlcAuditReceiptV1, NativeRlcPhysicalReceiptV1)> {
    let mut m = Meter::new(job, cancel, phase, S::Audit);
    // Only the existing BE interval energy has a public audit today.
    // A future method must supply its own energy identity, not inherit BE.
    let (evaluation, history) = match evaluation {
        NativeAuditView::Initial(ev) if matches!(ev.method, ResidualMethod::Initial) => (ev, None),
        NativeAuditView::Interval(interval) => {
            let ev = interval.evaluation;
            match (ev.method, ev.old, ev.older) {
                (ResidualMethod::BackwardEuler { inv_h }, Some(old), None) => {
                    (ev, Some((interval.h, inv_h, old)))
                }
                _ => {
                    return Err(m.phys(
                        F::Invariant,
                        None,
                        "P_MNA unsupported native interval energy method".into(),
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
        2 * n as u128 + 2 * p as u128 + 256 * cr.devices as u128,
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
    let mut next = p;
    let mut max_storage = 0_f64;
    // Bound the actual authored h * represented reciprocal. A point exact
    // product equal to one is not presumed, even if its rounded word is one.
    // Computed within first paid record action below, once.
    let mut delta_h = 0.;
    for k in 0..view.parameters.len() {
        m.pay(Some(k as u64), 256)?;
        let idx = Some(k as u64);
        if k == 0
            && let Some((h, a0, _)) = history
        {
            delta_h = math!(
                Interval::point(h)
                    .times(Interval::point(a0), F::EnergyOverflow)
                    .and_then(|v| v.minus(Interval::point(1.), F::EnergyOverflow))
                    .map(Interval::abs_upper),
                idx
            );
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
        let voltage = measured.voltage;
        let current = measured.current;
        let power = measured.power;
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
        powers.scale = math!(
            upward(powers.scale, power.abs(), F::Power, "power scale"),
            idx
        );
        if kind == 0 {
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
        } else if matches!(kind, 1 | 2) {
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
            if let Some((h, a0, old)) = history {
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
                    math!(yi.minus(oldi, F::StorageLaw), idx)
                };
                let law = math!(
                    Interval::point(parameter)
                        .times(Interval::point(a0), F::StorageLaw)
                        .and_then(|v| v.times(delta_i, F::StorageLaw)),
                    idx
                );
                let defect = math!(zi.minus(law, F::StorageLaw), idx).abs_upper();
                let local_scale = math!(
                    upward(
                        zi.abs_upper(),
                        law.abs_upper(),
                        F::StorageLaw,
                        "storage local scale"
                    ),
                    idx
                );
                max_storage = max_storage.max(math!(
                    guard_relative(defect, local_scale, F::StorageLaw, "storage law"),
                    idx
                ));
                let e = math!(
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
                        a0,
                        power,
                        delta_h,
                        local_scale
                    ),
                    idx
                );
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
            } else {
                let defect =
                    math!(yi.minus(Interval::point(initial), F::StorageLaw), idx).abs_upper();
                let local_scale = math!(
                    upward(
                        yi.abs_upper(),
                        initial.abs(),
                        F::StorageLaw,
                        "initial storage scale"
                    ),
                    idx
                );
                max_storage = max_storage.max(math!(
                    guard_relative(defect, local_scale, F::StorageLaw, "initial storage law"),
                    idx
                ));
            }
        } else if let Some((h, _, _)) = history {
            let work = math!(energy_mul(h, power, "branch work"), idx);
            if kind == 0 {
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
    let mut max_row = 0_f64;
    for i in 0..n {
        m.pay(Some(i as u64), 1)?;
        let idx = Some(i as u64);
        res[i]
            .finalize_residual()
            .map_err(|message| m.phys(F::AssemblyUncertainty, idx, message))?;
        scale[i] = math!(
            upward(
                scale[i],
                b.as_slice()[i].abs(),
                F::OriginalResidual,
                "row RHS scale"
            ),
            idx
        );
        let bound = math!(stamp_bound(res[i], F::OriginalResidual), idx);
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
        let bound = math!(stamp_bound(kcl[i], F::Kcl), idx);
        math!(
            guard_relative(bound, kcl_scale[i], F::Kcl, "measured KCL"),
            idx
        );
        max_kcl = max_kcl.max(kcl[i].value.abs());
    }
    m.pay(None, 1)?;
    let (power_balance, power_bound) = math!(
        categories_balance(
            powers.source,
            &[powers.resistor, powers.capacitor, powers.inductor],
            F::Power
        ),
        None
    );
    math!(
        guard_relative(power_bound, powers.scale, F::Power, "power balance"),
        None
    );
    let energy = if history.is_some() {
        let (energy_balance, bound) = math!(
            categories_balance(
                energies.source,
                &[
                    energies.resistor,
                    energies.capacitor_change,
                    energies.inductor_change,
                    energies.capacitor_damping,
                    energies.inductor_damping
                ],
                F::EnergyOverflow
            ),
            None
        );
        if bound > energies.allow {
            return Err(m.phys(
                F::EnergyBalance,
                None,
                "P_MNA aggregate energy balance".into(),
            ));
        }
        Some(NativeRlcEnergyV1 {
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
        })
    } else {
        None
    };
    let work = m.seal()?;
    for r in 0..4 {
        d.release(&m, r, cancel)?;
    }
    let ar = NativeRlcAuditReceiptV1 {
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

// Authenticated state/plan public operations.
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
    solver: GmresReceiptV1,
    projection: NativeRlcProjectionReceiptV1,
    prior: Option<NativeRlcPriorReceiptV1>,
    audit: NativeRlcAuditReceiptV1,
    physical: NativeRlcPhysicalReceiptV1,
    plan: Option<&NativeRlcPlanDescriptorV1>,
    step_index: u64,
) -> (NativeRlcStateV1<'j>, NativeRlcSolveReceiptV1) {
    let descriptor = NativeRlcStateDescriptorV1 {
        phase: if plan.is_some() {
            NativeRlcStatePhaseV1::BackwardEuler
        } else {
            NativeRlcStatePhaseV1::Initial
        },
        unknowns: source.receipt.unknowns,
        source_owner_ids: source.receipt.source_owner_ids,
        plan_owner_ids: plan.map(|p| p.plan_owner_ids),
        step_index,
        h_bits: plan.map(|p| p.h_bits),
        a0_bits: plan.map(|p| p.a0_bits),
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
            state: descriptor,
            preparation,
            solver,
            projection,
            prior,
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
        let (output, solver, projection, prior, audit, physical, preparation) = {
            let evaluation = ResidualEvaluation::native_initial();
            let (parts, compile) = compile(self, &source.source, phase, evaluation, cancel)?;
            let n = source.source.receipt.unknowns;
            let original = validate_csc(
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
            let normal = validate_csc(
                self,
                (phase, true),
                n,
                &parts.ptr,
                &parts.rows,
                &normal_values,
                cancel,
            )?;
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
            )
        };
        Ok(after_gmres(
            source.source,
            output,
            preparation,
            solver,
            projection,
            prior,
            audit,
            physical,
            None,
            0,
        ))
    }
    pub fn prepare_native_rlc_be<'j>(
        &'j self,
        source: &NativeRlcSourceV1<'j>,
        initial: &NativeRlcStateV1<'_>,
        h: f64,
        cancel: &AtomicBool,
    ) -> A<NativeRlcBePlanV1<'j>> {
        let phase = P::BePlan;
        let a0 = {
            let mut m = Meter::new(self, cancel, phase, S::Entry);
            let mut lock = self.ctx.admission(cancel).map_err(|e| m.ledger(None, e))?;
            lock.job(self.key).map_err(|e| m.ledger(None, e))?;
            m.stage = S::Bind;
            bind_source_three!(self, &mut lock, m, source.source);
            let _ = bind_pin!(self, &mut lock, m, &initial.values, O::InitialState);
            drop(lock);
            m.stage = S::Validate;
            if !source.source.same_source(&initial.source) {
                return Err(m.simple(O::InitialState, I::WrongSource));
            }
            let state = initial.descriptor();
            if state.phase != NativeRlcStatePhaseV1::Initial
                || state.step_index != 0
                || state.plan_owner_ids.is_some()
                || state.h_bits.is_some()
                || state.a0_bits.is_some()
            {
                return Err(m.simple(O::InitialState, I::WrongHistory));
            }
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
            let a0 = h.recip();
            if !a0.is_finite() || a0 <= 0. {
                return Err(m.input(
                    O::StepSize,
                    I::Reciprocal,
                    None,
                    None,
                    Some(h.to_bits()),
                    None,
                    None,
                ));
            }
            a0
        };
        let (parts, compile) = compile(
            self,
            &source.source,
            phase,
            ResidualEvaluation::native_backward_euler(a0, initial.as_slice()),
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
        let a = validate_csc(self, (phase, false), n, &ptr, &rows, &values, cancel)?;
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
        };
        let normalization_owner_ids = rank_normalize.normalized_owner_ids;
        let receipt = NativeRlcPlanReceiptV1 {
            descriptor,
            compile,
            rank_normalize,
            normalization_owner_ids,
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
        Ok(NativeRlcBePlanV1 {
            source: source.source,
            ptr,
            rows,
            values,
            scale,
            normal,
            receipt,
        })
    }
    pub fn step_native_rlc_be<'j>(
        &'j self,
        plan: &NativeRlcBePlanV1<'j>,
        previous: &NativeRlcStateV1<'_>,
        p: GmresPolicyV1,
        cancel: &AtomicBool,
    ) -> A<(NativeRlcStateV1<'j>, NativeRlcSolveReceiptV1)> {
        let phase = P::BeStep;
        let pd = &plan.receipt.descriptor;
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
            drop(lock);
            m.stage = S::Validate;
            if !plan.source.same_source(&previous.source) {
                return Err(m.simple(O::PreviousState, I::WrongSource));
            }
            let prior = previous.descriptor();
            match prior.phase {
                NativeRlcStatePhaseV1::Initial => {
                    if prior.step_index != 0
                        || prior.plan_owner_ids.is_some()
                        || prior.h_bits.is_some()
                        || prior.a0_bits.is_some()
                    {
                        return Err(m.simple(O::PreviousState, I::WrongHistory));
                    }
                }
                NativeRlcStatePhaseV1::BackwardEuler => {
                    if prior.plan_owner_ids != Some(pd.plan_owner_ids)
                        || prior.h_bits != Some(pd.h_bits)
                        || prior.a0_bits != Some(pd.a0_bits)
                    {
                        return Err(m.simple(O::PreviousState, I::WrongPlan));
                    }
                    if prior.step_index == 0 {
                        return Err(m.simple(O::PreviousState, I::WrongHistory));
                    }
                }
            }
            prior.step_index.checked_add(1).ok_or_else(|| {
                m.input(
                    O::StepIndex,
                    I::StepOverflow,
                    None,
                    None,
                    Some(prior.step_index),
                    None,
                    None,
                )
            })?
        };
        let (output, solver, projection, prior, audit, physical, preparation) = {
            let original = validate_csc(
                self,
                (phase, false),
                pd.unknowns,
                &plan.ptr,
                &plan.rows,
                &plan.values,
                cancel,
            )?;
            let normal = validate_csc(
                self,
                (phase, true),
                pd.unknowns,
                &plan.ptr,
                &plan.rows,
                &plan.normal,
                cancel,
            )?;
            let interval = NativeInterval {
                h: f64::from_bits(pd.h_bits),
                evaluation: ResidualEvaluation::native_backward_euler(
                    f64::from_bits(pd.a0_bits),
                    previous.as_slice(),
                ),
            };
            let ([rhs, normal_rhs], rr) = make_rhs(self, plan, interval.evaluation, cancel)?;
            observe_rhs(phase, &rhs, &normal_rhs);
            let (output, solver, projection, prior, (audit, physical)) = self
                .gmres_csc_checked_exact_original(
                    &normal,
                    &normal_rhs,
                    &original,
                    &rhs,
                    Some(&previous.values),
                    p,
                    cancel,
                    |x| {
                        audit(
                            self,
                            phase,
                            &plan.source,
                            &original,
                            &rhs,
                            x,
                            NativeAuditView::Interval(interval),
                            cancel,
                        )
                    },
                )
                .map_err(|e| solve_error(phase, e))?;
            let preparation = NativeRlcSolvePreparationV1::BackwardEuler { rhs: rr };
            (
                output,
                solver,
                projection,
                prior,
                audit,
                physical,
                preparation,
            )
        };
        Ok(after_gmres(
            plan.source,
            output,
            preparation,
            solver,
            projection,
            prior,
            audit,
            physical,
            Some(pd),
            step_index,
        ))
    }
}
// Actual live logical metadata, never the total of sequential drafts.
// Owner buffers and their table records are separately charged by the ledger.
const fn max_role(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}
const RLC_AUDIT_OUTER: usize = size_of::<SourcePins>()
    + size_of::<NativeAuditView>()
    + size_of::<RlcCompiledOwners>()
    + 2 * size_of::<PinnedF64V1>()
    + 2 * size_of::<CanonicalCscViewV1>()
    + max_role(
        size_of::<NativeRlcCompileReceiptV1>() + size_of::<NativeRlcRankNormalizeReceiptV1>(),
        size_of::<NativeRlcRhsReceiptV1>() + size_of::<&NativeRlcPlanDescriptorV1>(),
    )
    + super::context_gmres::GMRES_CALLBACK_RETAINED_ROLE_BYTES_V2;
const RLC_PROJECTION_ACTIVE: usize = size_of::<ContextInner>()
    + RLC_AUDIT_OUTER
    + size_of::<NativeRlcErrorV1>()
    + super::context_gmres::GMRES_EXACT_PROJECTION_EXTRA_BYTES_V1;
const RLC_PRIOR_ACTIVE: usize = size_of::<ContextInner>()
    + RLC_AUDIT_OUTER
    + size_of::<NativeRlcErrorV1>()
    + size_of::<&PinnedF64V1>()
    + super::context_gmres::GMRES_EXACT_PRIOR_EXTRA_BYTES_V1;
const RLC_AUDIT_COMMON: usize = size_of::<ContextInner>()
    + size_of::<Draft<4>>()
    + size_of::<Meter>()
    + size_of::<NativeRlcErrorV1>()
    + RLC_AUDIT_OUTER;
const RLC_AUDIT_ADMISSION: usize = RLC_AUDIT_COMMON
    + size_of::<RoleFailure>()
    + size_of::<StageFailure>()
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 4 * size_of::<ReservationEntry>()
    + size_of::<[usize; 48]>();
const RLC_AUDIT_ARITHMETIC: usize = RLC_AUDIT_COMMON
    + size_of::<Powers>()
    + size_of::<Energies>()
    + size_of::<StorageStep>()
    + 16 * size_of::<Interval>()
    + size_of::<CompileSource>()
    + size_of::<NativeAuditView>()
    + size_of::<ResidualEvaluation>()
    + size_of::<NativeMnaDevice>()
    + size_of::<NullSink>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<E>()
    + size_of::<[u128; 12]>()
    + size_of::<[usize; 32]>();
const RLC_AUDIT_RETURN: usize = RLC_AUDIT_COMMON
    + size_of::<Powers>()
    + size_of::<Energies>()
    + size_of::<NativeRlcAuditReceiptV1>()
    + size_of::<NativeRlcPhysicalReceiptV1>()
    + size_of::<RoleFailure>()
    + size_of::<ReservationEntry>()
    + size_of::<ResolvedResourcePolicyV1>()
    + size_of::<[usize; 32]>();
// The private equation/normalization owners and GMRES draft are gone before
// the final public receipt is assembled. This is an independent bound.
const RLC_STATE_PUBLISH: usize = size_of::<ContextInner>()
    + size_of::<SourcePins>()
    + size_of::<PinnedF64V1>()
    + size_of::<NativeRlcStateDescriptorV1>()
    + size_of::<NativeRlcSolvePreparationV1>()
    + size_of::<GmresReceiptV1>()
    + size_of::<NativeRlcProjectionReceiptV1>()
    + size_of::<Option<NativeRlcPriorReceiptV1>>()
    + size_of::<NativeRlcAuditReceiptV1>()
    + size_of::<NativeRlcPhysicalReceiptV1>()
    + size_of::<NativeRlcSolveReceiptV1>()
    + size_of::<NativeRlcStateV1>()
    + size_of::<[usize; 32]>();
pub const NATIVE_RLC_METADATA_ROLES_V1: [usize; 5] = [
    super::context_mna_compile::RLC_COMPILE_METADATA_BYTES_V1,
    size_of::<ContextInner>()
        + size_of::<Meter>()
        + size_of::<NativeRlcSourceV1>()
        + size_of::<NativeRlcErrorV1>()
        + size_of::<JobBudgetV1>()
        + size_of::<JobEntry>()
        + 3 * size_of::<PinEntry>()
        + 3 * size_of::<OwnerEntry>()
        + size_of::<[usize; 40]>(),
    size_of::<ContextInner>()
        + size_of::<Draft<6>>()
        + size_of::<Meter>()
        + size_of::<NativeRlcErrorV1>()
        + size_of::<NativeRlcRankNormalizeReceiptV1>()
        + size_of::<NativeRlcCompileReceiptV1>()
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
    size_of::<ContextInner>()
        + size_of::<Draft<4>>()
        + size_of::<Meter>()
        + size_of::<NativeRlcErrorV1>()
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
    max_role(
        RLC_PRIOR_ACTIVE,
        max_role(
            RLC_PROJECTION_ACTIVE,
            max_role(
                max_role(RLC_AUDIT_ADMISSION, RLC_AUDIT_ARITHMETIC),
                max_role(RLC_AUDIT_RETURN, RLC_STATE_PUBLISH),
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
