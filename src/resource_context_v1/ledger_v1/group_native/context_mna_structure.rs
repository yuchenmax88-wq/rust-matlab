//! Authenticated static MNA source and reusable structural CSC contacts.
//! No numeric residual/iterate, factorization, rank or numerical matrix.
#![allow(clippy::result_large_err)]
use super::super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use super::context_mna_compile::{StaticSourceIssue, sort_paid, static_topology_profile};
use super::*;
use crate::physics::{NativeMnaDeviceKind, native_measured_branch_column};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaStructureFamilyV1 {
    Static,
    Storage,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaPhaseV1 {
    SourceBind,
    StructureCompile,
    Evaluate,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaStageV1 {
    Entry,
    Bind,
    Validate,
    Coefficient,
    Count,
    Emit,
    Sort,
    Dedup,
    Initialize,
    Stamp,
    CheckResidual,
    CheckJacobian,
    Publish,
    Seal,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaOperandV1 {
    Nodes,
    Topology,
    Parameters,
    Record,
    Workspace,
    Source,
    Structure,
    Iterate,
    BranchKinds,
    Previous,
    Older,
    StepSize,
    PreviousStepSize,
    Mode,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaInputCodeV1 {
    ForeignContext,
    WrongJob,
    Shape,
    Representation,
    Kind,
    WireUnsupportedKind,
    Port,
    Sense,
    NonPositiveResistance,
    NonFiniteParameter,
    DiodeNonPositiveSaturation,
    DiodeNonPositiveThermalScale,
    WrongSource,
    NonPositiveStorage,
    UnsupportedMode,
    InvalidStepSize,
    StepRatioOutOfRange,
    Reciprocal,
    CoefficientOverflow,
    CoefficientErasure,
    NonPositiveConductance,
    NegativeConductance,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaInvariantCodeV1 {
    AddressInvariant,
    CountInvariant,
    LengthOverflow,
    PublicationInvariant,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaStructureRoleV1 {
    Coordinates,
    Pointer,
    Rows,
    BranchKinds,
}
impl NativeMnaStructureRoleV1 {
    const ALL: [Self; 4] = [
        Self::Coordinates,
        Self::Pointer,
        Self::Rows,
        Self::BranchKinds,
    ];
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct NativeMnaSourceDescriptorV1 {
    pub nodes: u64,
    pub devices: u64,
    pub unknowns: u64,
    /// Independent voltage sources and dependent voltage-imposing branches.
    pub voltage_sources: u64,
    pub branch_unknowns: u64,
    pub storage_devices: u64,
    pub source_owner_ids: [ResourceOwnerIdV1; 2],
    pub family: NativeMnaStructureFamilyV1,
    /// Actual paid source scan found an exactly zero conductance.
    pub has_open_conductance: bool,
}
#[allow(dead_code)]
struct PreviousSourceDescriptorLayout {
    pub nodes: u64,
    pub devices: u64,
    pub unknowns: u64,
    /// Independent voltage sources and dependent voltage-imposing branches.
    pub voltage_sources: u64,
    pub branch_unknowns: u64,
    pub storage_devices: u64,
    pub source_owner_ids: [ResourceOwnerIdV1; 2],
    pub family: NativeMnaStructureFamilyV1,
}

const _: () = {
    assert!(
        size_of::<PreviousSourceDescriptorLayout>() == size_of::<NativeMnaSourceDescriptorV1>()
    );
    assert!(
        std::mem::align_of::<PreviousSourceDescriptorLayout>()
            == std::mem::align_of::<NativeMnaSourceDescriptorV1>()
    );
};
impl std::fmt::Debug for NativeMnaSourceDescriptorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut d = f.debug_struct("NativeMnaSourceDescriptorV1");
        d.field("nodes", &self.nodes)
            .field("devices", &self.devices)
            .field("unknowns", &self.unknowns)
            .field("voltage_sources", &self.voltage_sources)
            .field("branch_unknowns", &self.branch_unknowns)
            .field("storage_devices", &self.storage_devices)
            .field("source_owner_ids", &self.source_owner_ids)
            .field("family", &self.family);
        if self.has_open_conductance {
            d.field("has_open_conductance", &true);
        }
        d.finish()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaSourceReceiptV1 {
    pub descriptor: NativeMnaSourceDescriptorV1,
    pub actual_capacity_bytes: [u64; 2],
    pub distinct_input_bytes: u128,
    pub work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaStructureReceiptV1 {
    pub source: NativeMnaSourceDescriptorV1,
    pub terms: u64,
    pub structural_nnz: u64,
    pub max_col_len: u64,
    pub owner_ids: [ResourceOwnerIdV1; 2],
    pub branch_kind_owner_id: Option<ResourceOwnerIdV1>,
    pub lengths: [u64; 4],
    pub requested_bytes: [u128; 4],
    pub actual_capacity_bytes: [Option<u64>; 4],
    pub work: WorkPrepayReceiptV1,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaErrorV1 {
    Input {
        phase: NativeMnaPhaseV1,
        stage: NativeMnaStageV1,
        operand: NativeMnaOperandV1,
        code: NativeMnaInputCodeV1,
        index: Option<u64>,
        field: Option<u8>,
        raw_word: Option<u64>,
        need: Option<u128>,
        cap: Option<u128>,
        work: WorkPrepayReceiptV1,
    },
    Ledger {
        phase: NativeMnaPhaseV1,
        stage: NativeMnaStageV1,
        index: Option<u64>,
        error: E,
        work: WorkPrepayReceiptV1,
    },
    Native {
        phase: NativeMnaPhaseV1,
        stage: NativeMnaStageV1,
        role: Option<NativeMnaStructureRoleV1>,
        native_phase: Phase,
        error: E,
        lengths: [u64; 4],
        requested_bytes: [u128; 4],
        actual_capacity_bytes: [Option<u64>; 4],
        work: WorkPrepayReceiptV1,
    },
    EvaluationNative {
        phase: NativeMnaPhaseV1,
        stage: NativeMnaStageV1,
        role: Option<NativeMnaEvaluationRoleV1>,
        native_phase: Phase,
        error: E,
        lengths: [u64; 7],
        requested_bytes: [u128; 7],
        actual_capacity_bytes: [Option<u64>; 7],
        work: WorkPrepayReceiptV1,
    },
    Physics {
        phase: NativeMnaPhaseV1,
        stage: NativeMnaStageV1,
        code: NativeMnaEvaluationPhysicsCodeV1,
        record: Option<u64>,
        row: Option<u64>,
        column: Option<u64>,
        slot: Option<u64>,
        work: WorkPrepayReceiptV1,
    },
    Invariant {
        phase: NativeMnaPhaseV1,
        stage: NativeMnaStageV1,
        index: Option<u64>,
        code: NativeMnaInvariantCodeV1,
        work: WorkPrepayReceiptV1,
    },
}
pub struct NativeMnaSourceV1<'j> {
    job: &'j JobBudgetV1,
    records: &'j PinnedU64V1<'j>,
    parameters: &'j PinnedF64V1<'j>,
    receipt: NativeMnaSourceReceiptV1,
    diode_devices: u64,
}
impl NativeMnaSourceV1<'_> {
    /// Count authenticated by the existing paid packed source scan.
    pub fn diode_devices(&self) -> u64 {
        self.diode_devices
    }
    pub fn receipt(&self) -> NativeMnaSourceReceiptV1 {
        self.receipt
    }
    pub fn records(&self) -> &PinnedU64V1<'_> {
        self.records
    }
    pub fn parameters(&self) -> &PinnedF64V1<'_> {
        self.parameters
    }
}
pub struct NativeMnaStructureV1<'j> {
    job: &'j JobBudgetV1,
    records: &'j PinnedU64V1<'j>,
    parameters: &'j PinnedF64V1<'j>,
    ptr: PinnedU64V1<'j>,
    rows: PinnedU64V1<'j>,
    branch_kinds: Option<PinnedU64V1<'j>>,
    receipt: NativeMnaStructureReceiptV1,
}
impl NativeMnaStructureV1<'_> {
    pub fn receipt(&self) -> NativeMnaStructureReceiptV1 {
        self.receipt
    }
    pub(super) fn receipt_ref(&self) -> &NativeMnaStructureReceiptV1 {
        &self.receipt
    }
    pub fn col_ptr(&self) -> &PinnedU64V1<'_> {
        &self.ptr
    }
    pub fn row_idx(&self) -> &PinnedU64V1<'_> {
        &self.rows
    }
    pub fn branch_kinds(&self) -> Option<&PinnedU64V1<'_>> {
        self.branch_kinds.as_ref()
    }
    pub fn source_records(&self) -> &PinnedU64V1<'_> {
        self.records
    }
    pub fn source_parameters(&self) -> &PinnedF64V1<'_> {
        self.parameters
    }
}
use NativeMnaErrorV1 as Error;
use NativeMnaInputCodeV1 as Code;
use NativeMnaInvariantCodeV1 as Inv;
use NativeMnaOperandV1 as Operand;
use NativeMnaPhaseV1 as P;
use NativeMnaStageV1 as S;
use NativeMnaStructureRoleV1 as RoleMna;
type A<T> = Result<T, Error>;
struct Meter<'j, 'c> {
    phase: P,
    stage: S,
    work: Option<WorkPrepayV1<'j, 'c>>,
    sealed: Option<WorkPrepayReceiptV1>,
}
impl Meter<'_, '_> {
    fn receipt(&self) -> WorkPrepayReceiptV1 {
        self.sealed.unwrap_or_else(|| {
            self.work
                .as_ref()
                .map_or(WorkPrepayReceiptV1::default(), WorkPrepayV1::receipt)
        })
    }
    fn ledger(&self, index: Option<u64>, error: E) -> Error {
        Error::Ledger {
            phase: self.phase,
            stage: self.stage,
            index,
            error,
            work: self.receipt(),
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn input(
        &self,
        operand: Operand,
        code: Code,
        index: Option<u64>,
        field: Option<u8>,
        raw_word: Option<u64>,
        need: Option<u128>,
        cap: Option<u128>,
    ) -> Error {
        Error::Input {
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
    fn issue(&self, issue: StaticSourceIssue, index: Option<u64>) -> Error {
        use NativeDcCompileCodeV2 as DC;
        use NativeDcCompileOperandV2 as DOp;
        let operand = match issue.operand {
            DOp::Nodes => Operand::Nodes,
            DOp::Topology => Operand::Topology,
            DOp::Parameters => Operand::Parameters,
            DOp::Record => Operand::Record,
            DOp::Workspace => Operand::Workspace,
        };
        let code = match issue.code {
            DC::ForeignContext => Code::ForeignContext,
            DC::WrongJob => Code::WrongJob,
            DC::Shape => Code::Shape,
            DC::Representation => Code::Representation,
            DC::Kind => Code::Kind,
            DC::Port => Code::Port,
            DC::Sense => Code::Sense,
            DC::NonPositiveResistance => Code::NonPositiveResistance,
        };
        self.input(
            operand,
            code,
            index,
            issue.field,
            issue.raw_word,
            issue.need,
            issue.cap,
        )
    }
    fn bind(&self, operand: Operand, error: SourceBindingError) -> Error {
        match error {
            SourceBindingError::ForeignContext => {
                self.input(operand, Code::ForeignContext, None, None, None, None, None)
            }
            SourceBindingError::WrongJob => {
                self.input(operand, Code::WrongJob, None, None, None, None, None)
            }
            SourceBindingError::Ledger(e) => self.ledger(None, e),
        }
    }
    fn inv(&self, code: Inv, index: Option<u64>) -> Error {
        Error::Invariant {
            phase: self.phase,
            stage: self.stage,
            index,
            code,
            work: self.receipt(),
        }
    }
    fn barrier(&mut self, floor: u128) -> A<()> {
        self.work
            .as_mut()
            .expect("live structural meter")
            .barrier(floor)
            .map_err(|e| self.ledger(None, e))
    }
    fn pay(&mut self, index: Option<u64>, cost: u64) -> A<()> {
        #[cfg(test)]
        if self.phase == P::Evaluate {
            checkpoint(TestPoint::MnaEvaluationBeforeAction {
                phase: self.phase,
                stage: self.stage,
                index,
                cost,
                authorized: self.receipt().authorized,
                prepaid: self.receipt().prepaid,
            });
        } else {
            checkpoint(TestPoint::MnaStructureBeforeAction {
                phase: self.phase,
                stage: self.stage,
                index,
                cost,
                authorized: self.receipt().authorized,
                prepaid: self.receipt().prepaid,
            });
        }
        self.work
            .as_mut()
            .expect("live structural meter")
            .charge(cost)
            .map_err(|e| self.ledger(index, e))?;
        #[cfg(test)]
        if self.phase == P::Evaluate {
            checkpoint(TestPoint::MnaEvaluationAfterAction {
                phase: self.phase,
                stage: self.stage,
                index,
                cost,
                authorized: self.receipt().authorized,
                prepaid: self.receipt().prepaid,
            });
        } else {
            checkpoint(TestPoint::MnaStructureAfterAction {
                phase: self.phase,
                stage: self.stage,
                index,
                cost,
                authorized: self.receipt().authorized,
                prepaid: self.receipt().prepaid,
            });
        }
        Ok(())
    }
    fn seal(&mut self) -> A<WorkPrepayReceiptV1> {
        self.stage = S::Seal;
        let before = self.receipt();
        let work = self
            .work
            .take()
            .expect("live structural meter")
            .seal()
            .map_err(|error| Error::Ledger {
                phase: self.phase,
                stage: self.stage,
                index: None,
                error,
                work: before,
            })?;
        self.sealed = Some(work);
        Ok(work)
    }
}
fn representation(m: &Meter<'_, '_>) -> Error {
    m.input(
        Operand::Workspace,
        Code::Representation,
        None,
        None,
        None,
        None,
        None,
    )
}
fn pointer_length(unknowns: u64) -> Option<u64> {
    let p = unknowns.checked_add(1)?;
    let bytes = u128::from(p) * 8;
    (bytes
        <= (usize::MAX as u128)
            .min(isize::MAX as u128)
            .min(u64::MAX as u128))
    .then_some(p)
}
impl JobBudgetV1 {
    pub fn bind_native_mna_source_v1<'j>(
        &'j self,
        nodes: u64,
        records: &'j PinnedU64V1<'j>,
        parameters: &'j PinnedF64V1<'j>,
        cancel: &AtomicBool,
    ) -> A<NativeMnaSourceV1<'j>> {
        self.bind_native_mna_source_profile::<false, false>(nodes, records, parameters, cancel)
    }

    /// Opt in to the native shared catalog including positive finite
    /// two-terminal conductance (tag 10, one parameter in siemens).
    /// Zero and negative conductance are not supported by this profile.
    pub fn bind_native_mna_source_v2<'j>(
        &'j self,
        nodes: u64,
        records: &'j PinnedU64V1<'j>,
        parameters: &'j PinnedF64V1<'j>,
        cancel: &AtomicBool,
    ) -> A<NativeMnaSourceV1<'j>> {
        self.bind_native_mna_source_profile::<true, false>(nodes, records, parameters, cancel)
    }

    /// Opt in to diagnostic nonnegative conductance, including either signed
    /// zero. Open sources require a separate accepted-state admission profile.
    pub fn bind_native_mna_source_v3<'j>(
        &'j self,
        nodes: u64,
        records: &'j PinnedU64V1<'j>,
        parameters: &'j PinnedF64V1<'j>,
        cancel: &AtomicBool,
    ) -> A<NativeMnaSourceV1<'j>> {
        self.bind_native_mna_source_profile::<true, true>(nodes, records, parameters, cancel)
    }

    fn bind_native_mna_source_profile<'j, const ALLOW_G: bool, const ALLOW_OPEN: bool>(
        &'j self,
        nodes: u64,
        records: &'j PinnedU64V1<'j>,
        parameters: &'j PinnedF64V1<'j>,
        cancel: &AtomicBool,
    ) -> A<NativeMnaSourceV1<'j>> {
        let mut m = Meter {
            phase: P::SourceBind,
            stage: S::Entry,
            work: None,
            sealed: None,
        };
        let mut state = self.ctx.admission(cancel).map_err(|e| m.ledger(None, e))?;
        state.job(self.key).map_err(|e| m.ledger(None, e))?;
        m.stage = S::Bind;
        let rec = self
            .bind_source(&mut state, records.job, records.key, &records.owner.inner)
            .map_err(|e| m.bind(Operand::Topology, e))?;
        let par = self
            .bind_source(
                &mut state,
                parameters.job,
                parameters.key,
                &parameters.owner.inner,
            )
            .map_err(|e| m.bind(Operand::Parameters, e))?;
        drop(state);
        m.stage = S::Validate;
        if nodes == 0 {
            return Err(m.input(
                Operand::Nodes,
                Code::Shape,
                None,
                None,
                None,
                Some(1),
                Some(0),
            ));
        }
        if rec.is_empty() || !rec.len().is_multiple_of(5) {
            let need = if rec.is_empty() {
                5
            } else {
                (rec.len() as u128).div_ceil(5) * 5
            };
            return Err(m.input(
                Operand::Topology,
                Code::Shape,
                None,
                None,
                None,
                Some(need),
                Some(rec.len() as u128),
            ));
        }
        let devices = (rec.len() / 5) as u64;
        let floor = 16 * u128::from(devices);
        m.work = Some(WorkPrepayV1::with_ceiling(self, cancel, floor));
        m.barrier(floor)?;
        let mut voltage_sources = 0u64;
        let mut branch_unknowns = 0u64;
        let mut storage_devices = 0u64;
        let mut diode_devices = 0u64;
        let mut has_open_conductance = false;
        let mut offset = 0usize;
        let mut max_branch_reference: Option<(u64, u64)> = None;
        for index in 0..devices {
            m.pay(Some(index), 16)?;
            let i = index as usize * 5;
            if matches!(rec[i], 8 | 9) {
                m.work
                    .as_mut()
                    .expect("live source meter")
                    .extend_ceiling(16)
                    .map_err(|e| m.ledger(Some(index), e))?;
                m.pay(Some(index), 16)?;
                check_cancel(cancel).map_err(|e| m.ledger(Some(index), e))?;
            }
            let kind = static_topology_profile::<ALLOW_G>(nodes, &rec[i..i + 5], false)
                .map_err(|e| m.issue(e, Some(index)))?;
            if kind == NativeMnaDeviceKind::Diode {
                diode_devices = diode_devices
                    .checked_add(1)
                    .ok_or_else(|| representation(&m))?;
            }
            if kind.has_branch_sense() {
                let ordinal = rec[i + 3];
                if max_branch_reference.is_none_or(|(old, _)| ordinal > old) {
                    max_branch_reference = Some((ordinal, index));
                }
            }
            let arity = kind.parameter_arity();
            let end = offset
                .checked_add(arity)
                .ok_or_else(|| representation(&m))?;
            if end > par.len() {
                return Err(m.input(
                    Operand::Parameters,
                    Code::Shape,
                    Some(index),
                    None,
                    None,
                    Some(end as u128),
                    Some(par.len() as u128),
                ));
            }
            for (ordinal, &word) in par[offset..end].iter().enumerate() {
                #[cfg(test)]
                checkpoint(TestPoint::MnaSourceParameterRead {
                    record: index,
                    ordinal: ordinal as u8,
                    offset: (offset + ordinal) as u64,
                    raw_word: word.to_bits(),
                });
                let code = if !word.is_finite() {
                    Some(Code::NonFiniteParameter)
                } else if kind == NativeMnaDeviceKind::Resistor && word <= 0. {
                    Some(Code::NonPositiveResistance)
                } else if kind == NativeMnaDeviceKind::Conductance && word <= 0. {
                    if ALLOW_OPEN {
                        if word < 0. {
                            Some(Code::NegativeConductance)
                        } else {
                            has_open_conductance = true;
                            None
                        }
                    } else {
                        Some(Code::NonPositiveConductance)
                    }
                } else if kind.is_storage() && ordinal == 0 && word <= 0. {
                    Some(Code::NonPositiveStorage)
                } else if kind == NativeMnaDeviceKind::Diode && word <= 0. {
                    Some(if ordinal == 0 {
                        Code::DiodeNonPositiveSaturation
                    } else {
                        Code::DiodeNonPositiveThermalScale
                    })
                } else {
                    None
                };
                if let Some(code) = code {
                    let field = (kind == NativeMnaDeviceKind::Diode || kind.is_storage())
                        .then_some(ordinal as u8);
                    return Err(m.input(
                        Operand::Parameters,
                        code,
                        Some(index),
                        field,
                        Some(word.to_bits()),
                        None,
                        None,
                    ));
                }
            }
            offset = end;
            if kind.has_branch() {
                branch_unknowns += 1;
            }
            if kind.has_voltage_branch() {
                voltage_sources += 1;
            }
            if kind.is_storage() {
                storage_devices += 1;
            }
        }
        if offset != par.len() {
            return Err(m.input(
                Operand::Parameters,
                Code::Shape,
                None,
                None,
                None,
                Some(offset as u128),
                Some(par.len() as u128),
            ));
        }
        if let Some((ordinal, index)) = max_branch_reference
            && ordinal >= branch_unknowns
        {
            return Err(m.input(
                Operand::Record,
                Code::Sense,
                Some(index),
                Some(3),
                Some(ordinal),
                Some(u128::from(ordinal) + 1),
                Some(u128::from(branch_unknowns)),
            ));
        }
        let unknowns = nodes
            .checked_add(branch_unknowns)
            .ok_or_else(|| representation(&m))?;
        pointer_length(unknowns).ok_or_else(|| representation(&m))?;
        let descriptor = NativeMnaSourceDescriptorV1 {
            nodes,
            devices,
            unknowns,
            voltage_sources,
            branch_unknowns,
            storage_devices,
            source_owner_ids: [records.owner_id(), parameters.owner_id()],
            has_open_conductance,
            family: if storage_devices == 0 {
                NativeMnaStructureFamilyV1::Static
            } else {
                NativeMnaStructureFamilyV1::Storage
            },
        };
        let caps = [records.capacity_bytes(), parameters.capacity_bytes()];
        let work = m.seal()?;
        Ok(NativeMnaSourceV1 {
            job: self,
            records,
            parameters,
            diode_devices,
            receipt: NativeMnaSourceReceiptV1 {
                descriptor,
                actual_capacity_bytes: caps,
                distinct_input_bytes: u128::from(caps[0]) + u128::from(caps[1]),
                work,
            },
        })
    }
}

const TABLE: [RoleSpec; 4] = [
    RoleSpec::new(NativePrimitive::MnaCoordinate, false),
    RoleSpec::new(NativePrimitive::U64, true),
    RoleSpec::new(NativePrimitive::U64, true),
    RoleSpec::new(NativePrimitive::U64, true),
];
struct Draft<'j> {
    res: PhaseReservation<'j, 4>,
    stage: S,
    lengths: [u64; 4],
    requested: [u128; 4],
    actual: [Option<u64>; 4],
    coords: Option<NativeBuffer<MnaCoordinate>>,
    ptr: Option<NativeBuffer<u64>>,
    rows: Option<NativeBuffer<u64>>,
    pp: Option<Arc<OwnerInner<u64>>>,
    rr: Option<Arc<OwnerInner<u64>>>,
    kinds: Option<NativeBuffer<u64>>,
    kk: Option<Arc<OwnerInner<u64>>>,
}
impl Drop for Draft<'_> {
    fn drop(&mut self) {
        if self.res.active == 0 {
            return;
        }
        drop_shared(self.op(0), &mut self.coords, &mut None);
        drop_shared(self.op(1), &mut self.ptr, &mut self.pp);
        drop_shared(self.op(2), &mut self.rows, &mut self.rr);
        drop_shared(self.op(3), &mut self.kinds, &mut self.kk);
        if self.res.release_roles(self.res.active).is_ok() {
            #[cfg(test)]
            checkpoint(TestPoint::MnaStructureAfterRollback);
        }
    }
}
impl Draft<'_> {
    fn op(&self, role: usize) -> RoleOp {
        RoleOp::mna_structure(self.stage, RoleMna::ALL[role], role)
    }
    fn error(
        &self,
        m: &Meter<'_, '_>,
        role: Option<usize>,
        native_phase: Phase,
        error: E,
        cap: Option<u64>,
    ) -> Error {
        let mut actual = self.actual;
        if let Some(r) = role
            && cap.is_some()
        {
            actual[r] = cap;
        }
        Error::Native {
            phase: m.phase,
            stage: m.stage,
            role: role.map(|r| RoleMna::ALL[r]),
            native_phase,
            error,
            lengths: self.lengths,
            requested_bytes: self.requested,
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
    ) -> A<()> {
        for (r, n) in roles.into_iter().zip(lengths) {
            self.lengths[r] = n;
            self.requested[r] = TABLE[r].bytes(n);
        }
        self.res
            .admit_stage::<N, F>(
                roles,
                lengths,
                m.work
                    .as_ref()
                    .expect("live structural meter")
                    .additional_needed(floor),
                cancel,
            )
            .map_err(|e| self.error(m, e.role, e.phase, e.error, None))
    }
}
/// One paid traversal uses the actual static catalog geometry for both passes.
/// The sink either counts or appends to the already admitted coordinate role.
fn traverse(
    m: &mut Meter<'_, '_>,
    desc: NativeMnaSourceDescriptorV1,
    records: &[u64],
    limit: Option<u64>,
    mut output: Option<&mut Vec<MnaCoordinate>>,
    mut kinds: Option<&mut Vec<u64>>,
    cancel: &AtomicBool,
) -> A<(u64, u64)> {
    let mut next = desc.nodes as usize;
    let ground = desc.nodes as usize;
    let n = desc.unknowns as usize;
    let cost = if m.stage == S::Count { 16 } else { 40 };
    let mut terms = 0u64;
    let mut extended_count = 0u64;
    for index in 0..desc.devices {
        m.pay(Some(index), cost)?;
        let i = index as usize * 5;
        let r = &records[i..i + 5];
        let kind = NativeMnaDeviceKind::from_tag(r[0])
            .ok_or_else(|| m.inv(Inv::AddressInvariant, Some(index)))?;
        if kind == NativeMnaDeviceKind::Vcvs || kind.has_branch_sense() {
            m.pay(Some(index), if m.stage == S::Count { 8 } else { 16 })?;
            check_cancel(cancel).map_err(|e| m.ledger(Some(index), e))?;
            extended_count = extended_count
                .checked_add(1)
                .ok_or_else(|| m.inv(Inv::LengthOverflow, Some(index)))?;
        }
        let branch = next;
        if kind.has_branch() {
            if let Some(out) = kinds.as_deref_mut() {
                if out.len() as u64 >= desc.branch_unknowns {
                    return Err(m.inv(Inv::CountInvariant, Some(index)));
                }
                let branch_index = out.len() as u64;
                out.push(r[0]);
                #[cfg(test)]
                checkpoint(TestPoint::MnaStructureBranchKindPush {
                    record: index,
                    branch_index,
                    tag: r[0],
                });
                #[cfg(not(test))]
                let _ = branch_index;
            }
            next = next
                .checked_add(1)
                .ok_or_else(|| m.inv(Inv::LengthOverflow, Some(index)))?;
        }
        let sense = if kind.has_sense() {
            [r[3] as usize, r[4] as usize]
        } else {
            [ground, ground]
        };
        let measured = if kind.has_branch_sense() {
            native_measured_branch_column(ground, n, r[3])
                .ok_or_else(|| m.inv(Inv::AddressInvariant, Some(index)))?
        } else {
            // Not used by device kinds without current control.
            ground
        };
        kind.contacts(
            [r[1] as usize, r[2] as usize],
            sense,
            measured,
            branch,
            ground,
            |row, col| {
                if row >= n || col >= n {
                    return Err(m.inv(Inv::AddressInvariant, Some(index)));
                }
                let ordinal = terms;
                terms = terms
                    .checked_add(1)
                    .ok_or_else(|| m.inv(Inv::LengthOverflow, Some(index)))?;
                if let Some(cap) = limit
                    && terms > cap
                {
                    return Err(m.inv(Inv::CountInvariant, Some(index)));
                }
                if let Some(out) = output.as_deref_mut() {
                    out.push(MnaCoordinate {
                        col: col as u64,
                        row: row as u64,
                    });
                }
                #[cfg(test)]
                checkpoint(TestPoint::MnaStructureTouch {
                    stage: m.stage,
                    record: index,
                    ordinal,
                    col: col as u64,
                    row: row as u64,
                });
                #[cfg(not(test))]
                let _ = ordinal;
                Ok(())
            },
        )?;
    }
    if next != n
        || limit.is_some_and(|x| x != terms)
        || kinds.is_some_and(|v| v.len() as u64 != desc.branch_unknowns)
    {
        return Err(m.inv(Inv::CountInvariant, None));
    }
    Ok((terms, extended_count))
}
fn dedup(m: &mut Meter<'_, '_>, a: &mut Vec<MnaCoordinate>) -> A<(u64, u64)> {
    let mut write = 0usize;
    let mut max = 0u64;
    let mut col_len = 0u64;
    for read in 0..a.len() {
        m.pay(Some(read as u64), 1)?;
        let now = a[read];
        if write > 0 && a[write - 1] == now {
            continue;
        }
        if write == 0 || a[write - 1].col != now.col {
            col_len = 0;
        }
        col_len += 1;
        max = max.max(col_len);
        a[write] = now;
        #[cfg(test)]
        checkpoint(TestPoint::MnaStructureUnique {
            read: read as u64,
            write: write as u64,
            col: now.col,
            row: now.row,
        });
        write += 1;
    }
    a.truncate(write);
    Ok((write as u64, max))
}
impl JobBudgetV1 {
    pub fn compile_native_mna_structure_v1<'j>(
        &'j self,
        source: &NativeMnaSourceV1<'j>,
        cancel: &AtomicBool,
    ) -> A<NativeMnaStructureV1<'j>> {
        let mut m = Meter {
            phase: P::StructureCompile,
            stage: S::Entry,
            work: None,
            sealed: None,
        };
        let mut state = self.ctx.admission(cancel).map_err(|e| m.ledger(None, e))?;
        state.job(self.key).map_err(|e| m.ledger(None, e))?;
        m.stage = S::Bind;
        let records = source.records;
        let parameters = source.parameters;
        let rec = self
            .bind_source(&mut state, records.job, records.key, &records.owner.inner)
            .map_err(|e| m.bind(Operand::Topology, e))?;
        let par = self
            .bind_source(
                &mut state,
                parameters.job,
                parameters.key,
                &parameters.owner.inner,
            )
            .map_err(|e| m.bind(Operand::Parameters, e))?;
        drop(state);
        m.stage = S::Validate;
        let desc = source.receipt.descriptor;
        if !std::ptr::eq(self, source.job)
            || desc.source_owner_ids != [records.owner_id(), parameters.owner_id()]
            || u128::from(desc.devices) * 5 != rec.len() as u128
            || !(u128::from(desc.devices)..=2 * u128::from(desc.devices))
                .contains(&(par.len() as u128))
            || desc.nodes.checked_add(desc.branch_unknowns) != Some(desc.unknowns)
            || desc.storage_devices > desc.devices
            || desc.branch_unknowns > desc.devices
            || desc.voltage_sources.checked_add(desc.storage_devices) != Some(desc.branch_unknowns)
            || (desc.family == NativeMnaStructureFamilyV1::Static) != (desc.storage_devices == 0)
        {
            return Err(m.input(
                Operand::Source,
                Code::WrongSource,
                None,
                None,
                None,
                None,
                None,
            ));
        }
        let ptr_len = pointer_length(desc.unknowns).ok_or_else(|| representation(&m))?;
        m.stage = S::Count;
        m.work = Some(WorkPrepayV1::new(self, cancel));
        m.barrier(16 * u128::from(desc.devices))?;
        let (terms, extended_count) = traverse(&mut m, desc, rec, None, None, None, cancel)?;
        let mut d = Draft {
            res: PhaseReservation::new(self, &TABLE),
            stage: S::Emit,
            lengths: [0; 4],
            requested: [0; 4],
            actual: [None; 4],
            coords: None,
            ptr: None,
            rows: None,
            pp: None,
            rr: None,
            kinds: None,
            kk: None,
        };
        macro_rules! alloc {
            ($r:literal,$f:ident) => {{
                let (_, cap) = allocate_shared(&d.res, d.op($r), &mut d.$f, cancel)
                    .map_err(|e| d.error(&m, Some($r), e.phase, e.error, e.actual))?;
                d.actual[$r] = Some(cap);
            }};
        }
        m.stage = S::Emit;
        let emit_floor = 40 * u128::from(desc.devices) + 16 * u128::from(extended_count);
        let b = desc.branch_unknowns;
        match (terms > 0, b > 0) {
            (true, true) => {
                d.admit::<2, 1>(&m, [0, 3], [terms, b], emit_floor, cancel)?;
                alloc!(0, coords);
                alloc!(3, kinds);
            }
            (true, false) => {
                d.admit::<1, 0>(&m, [0], [terms], emit_floor, cancel)?;
                alloc!(0, coords);
            }
            (false, true) => {
                d.admit::<1, 1>(&m, [3], [b], emit_floor, cancel)?;
                alloc!(3, kinds);
            }
            (false, false) => {}
        }
        let emitted = traverse(
            &mut m,
            desc,
            rec,
            Some(terms),
            d.coords.as_mut().map(NativeBuffer::get_mut),
            d.kinds.as_mut().map(NativeBuffer::get_mut),
            cancel,
        )?;
        if emitted != (terms, extended_count) {
            return Err(m.inv(Inv::CountInvariant, None));
        }
        m.stage = S::Sort;
        d.stage = S::Sort;
        if let Some(a) = d.coords.as_mut() {
            sort_paid(
                a.get_mut(),
                |t| (t.col, t.row),
                |index| m.pay(Some(index), 1),
            )?;
        }
        m.stage = S::Dedup;
        d.stage = S::Dedup;
        let (nnz, max_col_len) = if let Some(a) = d.coords.as_mut() {
            dedup(&mut m, a.get_mut())?
        } else {
            (0, 0)
        };
        #[cfg(test)]
        checkpoint(TestPoint::MnaStructureAfterDedup {
            terms,
            structural_nnz: nnz,
            max_col_len,
        });
        m.stage = S::Publish;
        d.stage = S::Publish;
        d.admit::<2, 2>(
            &m,
            [1, 2],
            [ptr_len, nnz],
            u128::from(ptr_len) + u128::from(nnz),
            cancel,
        )?;
        alloc!(1, ptr);
        alloc!(2, rows);
        let ptr = d.ptr.as_mut().unwrap().get_mut();
        let rows = d.rows.as_mut().unwrap().get_mut();
        let a: &[MnaCoordinate] = d.coords.as_mut().map_or(&[], |v| v.get_mut().as_slice());
        m.pay(Some(0), 1)?;
        ptr.push(0);
        #[cfg(test)]
        checkpoint(TestPoint::MnaStructurePointerPush { index: 0, value: 0 });
        let mut cursor = 0usize;
        for col in 0..desc.unknowns {
            m.pay(Some(col + 1), 1)?;
            while cursor < a.len() && a[cursor].col == col {
                m.pay(Some(cursor as u64), 1)?;
                let row = a[cursor].row;
                rows.push(row);
                #[cfg(test)]
                checkpoint(TestPoint::MnaStructureRowPush {
                    index: cursor as u64,
                    value: row,
                });
                cursor += 1;
            }
            ptr.push(cursor as u64);
            #[cfg(test)]
            checkpoint(TestPoint::MnaStructurePointerPush {
                index: col + 1,
                value: cursor as u64,
            });
        }
        if cursor as u64 != nnz {
            return Err(m.inv(Inv::PublicationInvariant, None));
        }
        let work = m.seal()?;
        d.stage = S::Seal;
        if terms > 0 {
            let op = d.op(0);
            release_scratch_shared(&mut d.res, op, &mut d.coords, d.actual[0], cancel)
                .map_err(|e| d.error(&m, Some(0), e.phase, e.error, e.actual))?;
        }
        macro_rules! prepare {
            ($r:literal,$f:ident,$p:ident) => {
                prepare_shared(&d.res, d.op($r), &mut d.$f, &mut d.$p, d.actual[$r], cancel)
                    .map_err(|e| d.error(&m, Some($r), e.phase, e.error, e.actual))?
            };
        }
        prepare!(1, ptr, pp);
        prepare!(2, rows, rr);
        if b > 0 {
            prepare!(3, kinds, kk);
        }
        let pp = Arc::get_mut(d.pp.as_mut().unwrap()).unwrap();
        let rr = Arc::get_mut(d.rr.as_mut().unwrap()).unwrap();
        let ids = [pp.id, rr.id];
        let (keys, branch_kinds, branch_kind_owner_id) = if b > 0 {
            let kk = Arc::get_mut(d.kk.as_mut().unwrap()).unwrap();
            let id = kk.id;
            #[cfg(test)]
            checkpoint(TestPoint::MnaStructureBeforeCommit);
            let keys = d
                .res
                .commit_set(
                    [
                        PendingCommitMember::from_unique(1, pp),
                        PendingCommitMember::from_unique(2, rr),
                        PendingCommitMember::from_unique(3, kk),
                    ],
                    cancel,
                )
                .map_err(|e| d.error(&m, None, Phase::Commit, e, None))?;
            #[cfg(test)]
            checkpoint(TestPoint::MnaStructureAfterCommit);
            (
                [keys[0], keys[1]],
                Some(PinnedU64V1 {
                    job: self,
                    key: keys[2],
                    owner: TrackedU64V1 {
                        inner: d.kk.take().unwrap(),
                    },
                }),
                Some(id),
            )
        } else {
            #[cfg(test)]
            checkpoint(TestPoint::MnaStructureBeforeCommit);
            let keys = d
                .res
                .commit_set(
                    [
                        PendingCommitMember::from_unique(1, pp),
                        PendingCommitMember::from_unique(2, rr),
                    ],
                    cancel,
                )
                .map_err(|e| d.error(&m, None, Phase::Commit, e, None))?;
            #[cfg(test)]
            checkpoint(TestPoint::MnaStructureAfterCommit);
            (keys, None, None)
        };
        Ok(NativeMnaStructureV1 {
            job: self,
            records,
            parameters,
            receipt: NativeMnaStructureReceiptV1 {
                source: desc,
                terms,
                structural_nnz: nnz,
                max_col_len,
                owner_ids: ids,
                branch_kind_owner_id,
                lengths: d.lengths,
                requested_bytes: d.requested,
                actual_capacity_bytes: d.actual,
                work,
            },
            ptr: PinnedU64V1 {
                job: self,
                key: keys[0],
                owner: TrackedU64V1 {
                    inner: d.pp.take().unwrap(),
                },
            },
            rows: PinnedU64V1 {
                job: self,
                key: keys[1],
                owner: TrackedU64V1 {
                    inner: d.rr.take().unwrap(),
                },
            },
            branch_kinds,
        })
    }
}
// Actual typed admission and commit roles are separately bounded; no numeric
// scratch vector is hidden in metadata and no enlarged context shell.
const COMMON: usize = size_of::<ContextInner>()
    + size_of::<Draft>()
    + size_of::<Meter>()
    + size_of::<NativeMnaErrorV1>()
    + size_of::<NativeMnaSourceV1>()
    + size_of::<NativeMnaSourceDescriptorV1>()
    + size_of::<JobBudgetV1>()
    + size_of::<&[u64]>()
    + size_of::<&[f64]>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<SourceBindingError>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<[usize; 24]>();
pub const MNA_STRUCTURE_METADATA_ROLES_V1: [usize; 3] = [
    size_of::<ContextInner>()
        + size_of::<Meter>()
        + size_of::<NativeMnaErrorV1>()
        + size_of::<NativeMnaSourceV1>()
        + size_of::<NativeMnaSourceReceiptV1>()
        + size_of::<SourceBindingError>()
        + size_of::<MutexGuard<'static, LedgerState>>()
        + size_of::<JobBudgetV1>()
        + size_of::<ResolvedResourcePolicyV1>()
        + size_of::<&[u64]>()
        + size_of::<&[f64]>()
        + size_of::<JobEntry>()
        + 2 * size_of::<PinEntry>()
        + 2 * size_of::<OwnerEntry>()
        + size_of::<u64>() // paid diode count
        + size_of::<bool>() // actual paid zero-conductance flag
        + size_of::<Option<(u64,u64)>>() // deferred actual maximum branch reference
        + size_of::<[usize; 32]>(),
    COMMON
        + size_of::<RoleFailure>()
        + size_of::<StageFailure>()
        + 2 * size_of::<ResolvedResourcePolicyV1>()
        + 2 * size_of::<JobEntry>()
        + 4 * size_of::<ReservationEntry>()
        + 3 * size_of::<OwnerEntry>()
        + 3 * size_of::<PinEntry>()
        + size_of::<OwnerInner<u64>>()
        + size_of::<NativeBuffer<MnaCoordinate>>()
        + size_of::<[MnaCoordinate; 4]>()
        + size_of::<u64>() // extended control count carried from paid count to Emit
        + size_of::<(u64,u64)>() // actual counted/emitted terms and extended control count
        + size_of::<&AtomicBool>()
        + size_of::<usize>() // actual current-controlled column
        + size_of::<[usize; 32]>(),
    {
        let commit = COMMON
            + 3 * size_of::<PendingCommitMember>()
            + 3 * size_of::<CommitKeyRecord>()
            + 3 * size_of::<RoleRecord>()
            + size_of::<ResolvedResourcePolicyV1>()
            + 2 * size_of::<JobEntry>()
            + 3 * size_of::<ReservationEntry>()
            + 3 * size_of::<OwnerEntry>()
            + 3 * size_of::<PinEntry>()
            + size_of::<[usize; 32]>()
            + size_of::<[&mut OwnerInner<u64>; 3]>()
            + size_of::<[ResourceOwnerIdV1; 3]>();
        let returned = COMMON
            + size_of::<NativeMnaStructureV1>()
            + size_of::<[Key; 3]>()
            + size_of::<[ResourceOwnerIdV1; 3]>();
        let raw_drop = size_of::<RoleOp>()
            + size_of::<Option<NativeBuffer<MnaCoordinate>>>()
            + size_of::<Option<Arc<OwnerInner<u64>>>>()
            + size_of::<[usize; 8]>();
        let release = size_of::<MutexGuard<'static, LedgerState>>()
            + size_of::<[Option<(Key, Key)>; 4]>()
            + size_of::<RoleRecord>()
            + size_of::<ReservationEntry>()
            + size_of::<RoleSpec>()
            + size_of::<&OwnerEntry>()
            + size_of::<&PinEntry>()
            + size_of::<JobEntry>()
            + size_of::<[usize; 16]>();
        let rollback = COMMON
            + if raw_drop > release {
                raw_drop
            } else {
                release
            };
        let m = if commit > returned { commit } else { returned };
        if m > rollback { m } else { rollback }
    },
];
const _: () = {
    let r = MNA_STRUCTURE_METADATA_ROLES_V1;
    assert!(
        r[0] <= SHELL_BYTES as usize
            && r[1] <= SHELL_BYTES as usize
            && r[2] <= SHELL_BYTES as usize
    );
};

#[path = "context_mna_evaluation.rs"]
mod evaluation;
pub use evaluation::*;
pub(super) use evaluation::{NativeMnaEvaluationParts, NativeMnaEvaluationView, RowUnits};
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_mna_structure_public_smoke() {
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
                owners: 16,
                reservations: 12,
                pins: 16,
                metadata_bytes: 1_000_000,
            },
            &cancel,
        )
        .unwrap();
        let j = ctx.open_job(limits, &cancel).unwrap();
        let na = u64::MAX;
        // The V branch coordinate numerically equals the terminal ground ID;
        // it is still a real unknown. A signed-zero VCCS contributes structure.
        let (r, _) = j
            .import_u64(&[1, 0, 2, na, na, 3, 1, 2, 0, 2, 2, 1, 2, na, na], &cancel)
            .unwrap();
        let (p, _) = j.import_f64(&[1., -0., 2.], &cancel).unwrap();
        let before = ctx.snapshot().unwrap();
        let source = j.bind_native_mna_source_v1(2, &r, &p, &cancel).unwrap();
        assert_eq!(source.receipt().descriptor.unknowns, 3);
        assert_eq!(source.receipt().work.authorized, 48);
        assert_eq!(
            ctx.snapshot().unwrap().accepted_allocations,
            before.accepted_allocations
        );
        let a = j.compile_native_mna_structure_v1(&source, &cancel).unwrap();
        assert_eq!(a.col_ptr().as_slice(), &[0, 2, 2, 3]);
        assert_eq!(a.row_idx().as_slice(), &[1, 2, 0]);
        assert_eq!(a.receipt().terms, 3);
        assert_eq!(a.receipt().structural_nnz, 3);
        assert_eq!(a.source_records().owner_id(), r.owner_id());
        drop(a);
        assert_eq!(
            ctx.snapshot().unwrap().committed_bytes,
            before.committed_bytes
        );
        let (i, _) = j.import_u64(&[2, 0, 2, na, na], &cancel).unwrap();
        let (current, _) = j.import_f64(&[1.], &cancel).unwrap();
        let source = j
            .bind_native_mna_source_v1(2, &i, &current, &cancel)
            .unwrap();
        let a = j.compile_native_mna_structure_v1(&source, &cancel).unwrap();
        assert_eq!(a.col_ptr().as_slice(), &[0, 0, 0]);
        assert!(a.row_idx().as_slice().is_empty());
        assert_eq!(a.receipt().actual_capacity_bytes[0], None);
        assert_eq!(a.receipt().actual_capacity_bytes[2], Some(0));
        assert_ne!(a.col_ptr().owner_id(), a.row_idx().owner_id());
    }

    /// Public deterministic scale regression; 64 MiB logical context budget.
    /// No timing threshold and no numeric factor/solve claim.
    #[test]
    fn native_mna_structure_public_diagonal_100000() {
        const N: u64 = 100_000;
        const B: u64 = 64 * 1024 * 1024;
        const W: u128 = 64_000_000;
        let cancel = AtomicBool::new(false);
        let limits = ResourceLimitsV1 {
            resident_bytes: B,
            work_credits: W,
            payload_bytes: 8 * 1024 * 1024,
            disk_bytes: 0,
            workers: 1,
        };
        let ctx = create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(limits),
            LedgerSlotsV1 {
                jobs: 2,
                owners: 16,
                reservations: 12,
                pins: 16,
                metadata_bytes: 1_000_000,
            },
            &cancel,
        )
        .unwrap();
        let job = ctx.open_job(limits, &cancel).unwrap();
        // Reverse device order so the actual coordinate sort is exercised.
        // Test-only ingress carriers are released before structural compile.
        let (records, _) = {
            let mut words = Vec::with_capacity(5 * N as usize);
            for node in (0..N).rev() {
                words.extend([0, node, N, u64::MAX, u64::MAX]);
            }
            job.import_u64(&words, &cancel).unwrap()
        };
        let (parameters, _) = {
            let words = vec![2.0; N as usize];
            job.import_f64(&words, &cancel).unwrap()
        };
        let before = ctx.snapshot().unwrap();
        let source_caps = [records.capacity_bytes(), parameters.capacity_bytes()];
        assert_eq!(before.committed_bytes, source_caps.into_iter().sum::<u64>());
        assert_eq!(before.live_owners, 2);
        {
            let source = job
                .bind_native_mna_source_v1(N, &records, &parameters, &cancel)
                .unwrap();
            let bound = source.receipt();
            let desc = bound.descriptor;
            assert_eq!(
                (
                    desc.nodes,
                    desc.devices,
                    desc.unknowns,
                    desc.voltage_sources
                ),
                (N, N, N, 0)
            );
            assert_eq!(desc.family, NativeMnaStructureFamilyV1::Static);
            assert_eq!(
                desc.source_owner_ids,
                [records.owner_id(), parameters.owner_id()]
            );
            assert_eq!(bound.actual_capacity_bytes, source_caps);
            assert_eq!(
                bound.distinct_input_bytes,
                u128::from(before.committed_bytes)
            );
            assert_eq!(bound.work.authorized, 16 * u128::from(N));
            assert_eq!(bound.work.prepaid, bound.work.authorized);
            let after_bind = ctx.snapshot().unwrap();
            assert_eq!(after_bind.accepted_allocations, before.accepted_allocations);
            assert_eq!(after_bind.committed_bytes, before.committed_bytes);
            assert_eq!(
                after_bind.work_spent - before.work_spent,
                bound.work.prepaid
            );

            let a = job
                .compile_native_mna_structure_v1(&source, &cancel)
                .unwrap();
            let rec = a.receipt();
            assert_eq!(rec.source, desc);
            assert_eq!((rec.terms, rec.structural_nnz, rec.max_col_len), (N, N, 1));
            assert_eq!(rec.lengths, [N, N + 1, N, 0]);
            assert_eq!(rec.branch_kind_owner_id, None);
            assert_eq!(rec.actual_capacity_bytes[3], None);
            assert_eq!(
                rec.requested_bytes,
                [
                    16 * u128::from(N),
                    8 * u128::from(N + 1),
                    8 * u128::from(N),
                    0
                ]
            );
            let caps = [
                rec.actual_capacity_bytes[0],
                rec.actual_capacity_bytes[1],
                rec.actual_capacity_bytes[2],
            ]
            .map(|x| x.expect("actual allocation capacity"));
            for (actual, requested) in caps.into_iter().zip(rec.requested_bytes) {
                assert!(u128::from(actual) >= requested);
            }
            assert_eq!(
                rec.owner_ids,
                [a.col_ptr().owner_id(), a.row_idx().owner_id()]
            );
            assert_ne!(rec.owner_ids[0], rec.owner_ids[1]);
            assert!(!desc.source_owner_ids.contains(&rec.owner_ids[0]));
            assert!(!desc.source_owner_ids.contains(&rec.owner_ids[1]));
            assert_eq!(
                a.source_records().as_slice().as_ptr(),
                records.as_slice().as_ptr()
            );
            assert_eq!(
                a.source_parameters().as_slice().as_ptr(),
                parameters.as_slice().as_ptr()
            );
            assert_eq!(a.col_ptr().capacity_bytes(), caps[1]);
            assert_eq!(a.row_idx().capacity_bytes(), caps[2]);
            // Check every emitted pointer and row, without a second expected array.
            assert_eq!(a.col_ptr().as_slice().len(), N as usize + 1);
            assert_eq!(a.row_idx().as_slice().len(), N as usize);
            assert!(a.col_ptr().as_slice().iter().copied().eq(0..=N));
            assert!(a.row_idx().as_slice().iter().copied().eq(0..N));
            // Structural work has a checked minimum plus actual paid sorting.
            assert!(rec.work.authorized > 59 * u128::from(N));
            assert_eq!(
                rec.work.prepaid,
                rec.work.authorized + u128::from(rec.work.unused)
            );
            let after = ctx.snapshot().unwrap();
            assert_eq!(after.work_spent - after_bind.work_spent, rec.work.prepaid);
            assert_eq!(
                after.accepted_allocations - after_bind.accepted_allocations,
                3
            );
            assert_eq!(
                after.committed_bytes,
                before.committed_bytes + caps[1] + caps[2]
            );
            assert_eq!(after.live_owners, before.live_owners + 2);
            assert_eq!(after.pending_bytes, 0);
            assert_eq!(after.live_reservations, 0);
            assert!(
                after.peak_resident_bytes >= before.committed_bytes + caps.into_iter().sum::<u64>()
            );
            assert!(after.peak_resident_bytes <= B && after.work_spent <= W);
            println!(
                "native_mna_structure_diagonal nodes={N} terms={} structural_nnz={} max_col_len={} actual_capacity_bytes={caps:?} peak_numeric_resident_bytes={} compile_paid_work={} compile_authorized_work={}",
                rec.terms,
                rec.structural_nnz,
                rec.max_col_len,
                after.peak_resident_bytes,
                rec.work.prepaid,
                rec.work.authorized,
            );
            drop(a);
            let released = ctx.snapshot().unwrap();
            assert_eq!(released.committed_bytes, before.committed_bytes);
            assert_eq!(released.live_owners, before.live_owners);
            assert_eq!(released.pending_bytes, 0);
        }
        drop(parameters);
        drop(records);
        drop(job);
        let released = ctx.snapshot().unwrap();
        assert_eq!(released.committed_bytes, 0);
        assert_eq!(released.live_owners, 0);
        assert_eq!(released.pending_bytes, 0);
        assert_eq!(released.live_reservations, 0);
    }
}
