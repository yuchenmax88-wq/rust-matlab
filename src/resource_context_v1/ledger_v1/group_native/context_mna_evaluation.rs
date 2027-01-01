//! Arbitrary-iterate authored static F(x), summation-error and numeric J.
//! Structural CSC remains authenticated and immutable; no rank/solve claim.
use super::super::context_mna_drive::{DriveCursorLane, DriveLane, UndrivenSeal};
use super::*;
use crate::physics::{
    JacobianEntries, LinearStampFaultKind, NATIVE_DIODE_ROLE_BYTES, NativeDiodeLawError,
    NativeMnaDevice, ResidualEvaluation, Stamp, check_jacobian_stamp, native_diode_law,
    native_diode_stamp, native_diode_voltage, native_measured_branch_column, native_mna_stamp,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaCoordinateStorageV1 {
    BorrowedStructure,
    Compacted,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaEvaluationRoleV1 {
    ResidualStamp,
    JacobianStamp,
    Residual,
    ResidualSumError,
    JacobianValue,
    CompactPointer,
    CompactRows,
}
impl NativeMnaEvaluationRoleV1 {
    const ALL: [Self; 7] = [
        Self::ResidualStamp,
        Self::JacobianStamp,
        Self::Residual,
        Self::ResidualSumError,
        Self::JacobianValue,
        Self::CompactPointer,
        Self::CompactRows,
    ];
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaEvaluationPhysicsCodeV1 {
    Stamp,
    CoefficientOverflow,
    CoefficientErasure,
    Derivative,
    JacobianAssemblyUncertainty,
    NonFiniteResidual,
    NonFiniteJacobian,
    DomainInvariant,
    DiodeVoltageDifferenceOverflow,
    DiodeBiasQuotientArithmetic,
    DiodeBiasQuotientErasure,
    DiodeExponentialScaleArithmetic,
    DiodeCurrentArithmetic,
    DiodeCurrentErasure,
    DiodeDerivativeArithmetic,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaEvaluationMethodV1 {
    Static,
    Initial,
    BackwardEuler,
    Bdf2,
    Event,
}
#[derive(Clone, Copy)]
pub enum NativeMnaEvaluationModeV1<'j> {
    Static,
    Initial,
    BackwardEuler {
        h: f64,
        previous: &'j PinnedF64V1<'j>,
    },
    Bdf2 {
        h: f64,
        previous_h: f64,
        previous: &'j PinnedF64V1<'j>,
        older: &'j PinnedF64V1<'j>,
    },
    Event {
        previous: &'j PinnedF64V1<'j>,
    },
}
impl<'j> NativeMnaEvaluationModeV1<'j> {
    pub(crate) fn method(self) -> NativeMnaEvaluationMethodV1 {
        match self {
            Self::Static => NativeMnaEvaluationMethodV1::Static,
            Self::Initial => NativeMnaEvaluationMethodV1::Initial,
            Self::BackwardEuler { .. } => NativeMnaEvaluationMethodV1::BackwardEuler,
            Self::Bdf2 { .. } => NativeMnaEvaluationMethodV1::Bdf2,
            Self::Event { .. } => NativeMnaEvaluationMethodV1::Event,
        }
    }
    pub(crate) fn history(self) -> [Option<&'j PinnedF64V1<'j>>; 2] {
        match self {
            Self::Static | Self::Initial => [None, None],
            Self::BackwardEuler { previous, .. } | Self::Event { previous } => {
                [Some(previous), None]
            }
            Self::Bdf2 {
                previous, older, ..
            } => [Some(previous), Some(older)],
        }
    }
    pub(crate) fn steps(self) -> Option<(f64, Option<f64>)> {
        match self {
            Self::BackwardEuler { h, .. } => Some((h, None)),
            Self::Bdf2 { h, previous_h, .. } => Some((h, Some(previous_h))),
            _ => None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDiscretizationV1 {
    pub h_bits: u64,
    pub previous_h_bits: Option<u64>,
    pub ratio_bits: Option<u64>,
    pub inv_h_bits: u64,
    pub a0_bits: u64,
    pub an_bits: u64,
    pub ap_bits: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaResidualUnitV1 {
    Ampere,
    Volt,
}
#[derive(Debug, PartialEq)]
pub struct NativeMnaModeEvaluationErrorV1 {
    pub error: NativeMnaErrorV1,
    pub coefficient_work: Option<WorkPrepayReceiptV1>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaEvaluationDescriptorV1 {
    pub source: NativeMnaSourceDescriptorV1,
    pub mode: NativeMnaEvaluationMethodV1,
    pub discretization: Option<NativeMnaDiscretizationV1>,
    pub history_owner_ids: [Option<ResourceOwnerIdV1>; 2],
    pub branch_kind_owner_id: Option<ResourceOwnerIdV1>,
    pub structure_owner_ids: [ResourceOwnerIdV1; 2],
    pub x_owner_id: ResourceOwnerIdV1,
    pub structural_nnz: u64,
    pub numeric_nnz: u64,
    pub coordinate_storage: NativeMnaCoordinateStorageV1,
    pub output_owner_ids: [ResourceOwnerIdV1; 3],
    pub numeric_coordinate_owner_ids: [ResourceOwnerIdV1; 2],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaEvaluationReceiptV1 {
    pub descriptor: NativeMnaEvaluationDescriptorV1,
    pub lengths: [u64; 7],
    pub requested_bytes: [u128; 7],
    pub actual_capacity_bytes: [Option<u64>; 7],
    pub distinct_input_bytes: u128,
    pub coefficient_work: Option<WorkPrepayReceiptV1>,
    pub work: WorkPrepayReceiptV1,
}
enum Coordinates<'j> {
    Borrowed,
    Compacted {
        ptr: PinnedU64V1<'j>,
        rows: PinnedU64V1<'j>,
    },
}
/// Actual native result owners, independent of the input-borrow duration.
/// Only the evaluator constructs these parts; a borrowed view is not authority.
pub(in super::super) struct NativeMnaEvaluationParts<'j, D: DriveLane = UndrivenSeal> {
    drive: D,
    f: PinnedF64V1<'j>,
    f_error: PinnedF64V1<'j>,
    j_values: PinnedF64V1<'j>,
    // Preserve the former facade's actual output-drop order.
    coordinates: Coordinates<'j>,
    receipt: NativeMnaEvaluationReceiptV1,
}
#[derive(Clone, Copy)]
pub(in super::super) struct NativeMnaEvaluationView<'a, 'j, D: DriveLane = UndrivenSeal> {
    structure: &'a NativeMnaStructureV1<'j>,
    x: &'a PinnedF64V1<'j>,
    parts: &'a NativeMnaEvaluationParts<'j, D>,
    mode: NativeMnaEvaluationModeV1<'a>,
}
impl<'j, D: DriveLane> NativeMnaEvaluationParts<'j, D> {
    pub(in super::super) fn view<'a>(
        &'a self,
        structure: &'a NativeMnaStructureV1<'j>,
        x: &'a PinnedF64V1<'j>,
        mode: NativeMnaEvaluationModeV1<'a>,
    ) -> NativeMnaEvaluationView<'a, 'j, D> {
        NativeMnaEvaluationView {
            structure,
            x,
            parts: self,
            mode,
        }
    }
}
impl<'a, 'j, D: DriveLane> NativeMnaEvaluationView<'a, 'j, D> {
    pub(in super::super) fn drive(self) -> D {
        self.parts.drive
    }
    pub(in super::super) fn row_units(self) -> RowUnits<'a> {
        let source = self.parts.receipt.descriptor.source;
        RowUnits {
            nodes: source.nodes,
            unknowns: source.unknowns,
            branch_kinds: self.structure.branch_kinds().map_or(&[], |p| p.as_slice()),
            method: self.mode.method(),
        }
    }
    pub(in super::super) fn mode(self) -> NativeMnaEvaluationModeV1<'a> {
        self.mode
    }
    pub(in super::super) fn receipt(self) -> NativeMnaEvaluationReceiptV1 {
        self.parts.receipt
    }
    pub(in super::super) fn descriptor(self) -> NativeMnaEvaluationDescriptorV1 {
        self.parts.receipt.descriptor
    }
    pub(in super::super) fn descriptor_ref(self) -> &'a NativeMnaEvaluationDescriptorV1 {
        &self.parts.receipt.descriptor
    }
    pub(in super::super) fn coefficient_work_ref(self) -> &'a Option<WorkPrepayReceiptV1> {
        &self.parts.receipt.coefficient_work
    }
    pub(in super::super) fn residual(self) -> &'a PinnedF64V1<'j> {
        &self.parts.f
    }
    pub(in super::super) fn residual_sum_error(self) -> &'a PinnedF64V1<'j> {
        &self.parts.f_error
    }
    pub(in super::super) fn jacobian_values(self) -> &'a PinnedF64V1<'j> {
        &self.parts.j_values
    }
    pub(in super::super) fn structure(self) -> &'a NativeMnaStructureV1<'j> {
        self.structure
    }
    pub(in super::super) fn iterate(self) -> &'a PinnedF64V1<'j> {
        self.x
    }
    pub(in super::super) fn col_ptr(self) -> &'a PinnedU64V1<'j> {
        match &self.parts.coordinates {
            Coordinates::Borrowed => &self.structure.ptr,
            Coordinates::Compacted { ptr, .. } => ptr,
        }
    }
    pub(in super::super) fn row_idx(self) -> &'a PinnedU64V1<'j> {
        match &self.parts.coordinates {
            Coordinates::Borrowed => &self.structure.rows,
            Coordinates::Compacted { rows, .. } => rows,
        }
    }
    pub(in super::super) fn canonical_csc(
        self,
        cancel: &AtomicBool,
    ) -> Result<CanonicalCscViewV1<'a>, CscErrorV1> {
        let n = self.parts.receipt.descriptor.source.unknowns;
        self.structure.job.validate_csc(
            CscShapeV1 { rows: n, cols: n },
            self.col_ptr(),
            self.row_idx(),
            self.jacobian_values(),
            cancel,
        )
    }
}
#[derive(Clone, Copy)]
pub(in super::super) struct RowUnits<'a> {
    nodes: u64,
    unknowns: u64,
    branch_kinds: &'a [u64],
    method: NativeMnaEvaluationMethodV1,
}
impl RowUnits<'_> {
    pub(in super::super) fn row_unit(self, row: u64) -> Option<NativeMnaResidualUnitV1> {
        if row >= self.unknowns {
            return None;
        }
        use NativeMnaResidualUnitV1 as U;
        if row < self.nodes {
            return Some(U::Ampere);
        }
        let kind = *self.branch_kinds.get((row - self.nodes) as usize)?;
        match (kind, self.method) {
            (1 | 7 | 9, _) => Some(U::Volt),
            (4, NativeMnaEvaluationMethodV1::Initial | NativeMnaEvaluationMethodV1::Event) => {
                Some(U::Volt)
            }
            (5, NativeMnaEvaluationMethodV1::Initial | NativeMnaEvaluationMethodV1::Event) => {
                Some(U::Ampere)
            }
            (4, NativeMnaEvaluationMethodV1::BackwardEuler | NativeMnaEvaluationMethodV1::Bdf2) => {
                Some(U::Ampere)
            }
            (5, NativeMnaEvaluationMethodV1::BackwardEuler | NativeMnaEvaluationMethodV1::Bdf2) => {
                Some(U::Volt)
            }
            _ => None,
        }
    }
}
pub struct NativeMnaEvaluationV1<'j> {
    structure: &'j NativeMnaStructureV1<'j>,
    x: &'j PinnedF64V1<'j>,
    parts: NativeMnaEvaluationParts<'j>,
    mode: NativeMnaEvaluationModeV1<'j>,
}
impl<'j> NativeMnaEvaluationV1<'j> {
    pub(in super::super) fn view(&self) -> NativeMnaEvaluationView<'_, 'j> {
        self.parts.view(self.structure, self.x, self.mode)
    }
    pub fn mode(&self) -> NativeMnaEvaluationModeV1<'_> {
        self.mode
    }
    pub fn row_unit(&self, row: u64) -> Option<NativeMnaResidualUnitV1> {
        self.view().row_units().row_unit(row)
    }
    pub fn receipt(&self) -> NativeMnaEvaluationReceiptV1 {
        self.view().receipt()
    }
    pub fn residual(&self) -> &PinnedF64V1<'_> {
        self.view().residual()
    }
    pub fn residual_sum_error(&self) -> &PinnedF64V1<'_> {
        self.view().residual_sum_error()
    }
    pub fn jacobian_values(&self) -> &PinnedF64V1<'_> {
        self.view().jacobian_values()
    }
    pub fn structure(&self) -> &NativeMnaStructureV1<'_> {
        self.view().structure()
    }
    pub fn iterate(&self) -> &PinnedF64V1<'_> {
        self.view().iterate()
    }
    pub fn col_ptr(&self) -> &PinnedU64V1<'_> {
        self.view().col_ptr()
    }
    pub fn row_idx(&self) -> &PinnedU64V1<'_> {
        self.view().row_idx()
    }
    /// Explicit separate paid numeric CSC validation, never part of commit.
    pub fn canonical_csc(&self, cancel: &AtomicBool) -> Result<CanonicalCscViewV1<'_>, CscErrorV1> {
        self.view().canonical_csc(cancel)
    }
}
use NativeMnaCoordinateStorageV1 as Storage;
use NativeMnaEvaluationPhysicsCodeV1 as Physics;
use NativeMnaEvaluationRoleV1 as EvalRole;
fn physics(
    m: &Meter<'_, '_>,
    code: Physics,
    record: Option<u64>,
    row: Option<u64>,
    column: Option<u64>,
    slot: Option<u64>,
) -> Error {
    Error::Physics {
        phase: m.phase,
        stage: m.stage,
        code,
        record,
        row,
        column,
        slot,
        work: m.receipt(),
    }
}
const EVAL_TABLE: [RoleSpec; 7] = [
    RoleSpec::new(NativePrimitive::MnaStamp, false),
    RoleSpec::new(NativePrimitive::MnaStamp, false),
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::U64, true),
    RoleSpec::new(NativePrimitive::U64, true),
];
const _: () = assert!(size_of::<Stamp>() == 32);
struct EvalDraft<'j> {
    res: PhaseReservation<'j, 7>,
    lengths: [u64; 7],
    requested: [u128; 7],
    actual: [Option<u64>; 7],
    f_stamp: Option<NativeBuffer<Stamp>>,
    j_stamp: Option<NativeBuffer<Stamp>>,
    f: Option<NativeBuffer<f64>>,
    f_error: Option<NativeBuffer<f64>>,
    j_values: Option<NativeBuffer<f64>>,
    ptr: Option<NativeBuffer<u64>>,
    rows: Option<NativeBuffer<u64>>,
    fp: Option<Arc<OwnerInner<f64>>>,
    ep: Option<Arc<OwnerInner<f64>>>,
    jp: Option<Arc<OwnerInner<f64>>>,
    pp: Option<Arc<OwnerInner<u64>>>,
    rp: Option<Arc<OwnerInner<u64>>>,
}
impl Drop for EvalDraft<'_> {
    fn drop(&mut self) {
        if self.res.active == 0 {
            return;
        }
        drop_shared(Self::op(0), &mut self.f_stamp, &mut None);
        drop_shared(Self::op(1), &mut self.j_stamp, &mut None);
        drop_shared(Self::op(2), &mut self.f, &mut self.fp);
        drop_shared(Self::op(3), &mut self.f_error, &mut self.ep);
        drop_shared(Self::op(4), &mut self.j_values, &mut self.jp);
        drop_shared(Self::op(5), &mut self.ptr, &mut self.pp);
        drop_shared(Self::op(6), &mut self.rows, &mut self.rp);
        if self.res.release_roles(self.res.active).is_ok() {
            #[cfg(test)]
            checkpoint(TestPoint::MnaEvaluationAfterRollback);
        }
    }
}
impl EvalDraft<'_> {
    fn op(role: usize) -> RoleOp {
        RoleOp::mna_evaluation(EvalRole::ALL[role], role)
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
        Error::EvaluationNative {
            phase: m.phase,
            stage: m.stage,
            role: role.map(|r| EvalRole::ALL[r]),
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
            self.requested[r] = EVAL_TABLE[r].bytes(n);
        }
        self.res
            .admit_stage::<N, F>(
                roles,
                lengths,
                m.work
                    .as_ref()
                    .expect("live evaluation meter")
                    .additional_needed(floor),
                cancel,
            )
            .map_err(|e| self.error(m, e.role, e.phase, e.error, None))
    }
}
fn init_stamp(m: &mut Meter<'_, '_>, out: &mut Vec<Stamp>, n: usize, stamp: Stamp) -> A<()> {
    let mut start = 0;
    while start < n {
        let count = (n - start).min(256);
        m.pay(Some(start as u64), count as u64)?;
        out.resize(start + count, stamp);
        start += count;
    }
    Ok(())
}
/// No structure mutation or fallback: the canonical sealed row span is the
/// only authority. A missing contact cannot manufacture a numeric slot.
struct CscSink<'a> {
    n: usize,
    ptr: &'a [u64],
    rows: &'a [u64],
    values: &'a mut [Stamp],
    fault: bool,
}
impl JacobianEntries for CscSink<'_> {
    fn dimension(&self) -> usize {
        self.n
    }
    fn entry(&mut self, row: usize, col: usize) -> crate::Result<&mut Stamp> {
        let slot = (|| {
            if row >= self.n || col >= self.n {
                return None;
            }
            let start = usize::try_from(*self.ptr.get(col)?).ok()?;
            let end = usize::try_from(*self.ptr.get(col + 1)?).ok()?;
            let found = self
                .rows
                .get(start..end)?
                .binary_search(&(row as u64))
                .ok()?;
            start.checked_add(found)
        })();
        if let Some(slot) = slot
            && let Some(value) = self.values.get_mut(slot)
        {
            return Ok(value);
        }
        self.fault = true;
        Err("P_MNA sealed structural address missing".into())
    }
}
#[derive(Clone, Copy)]
struct Geometry<'a> {
    desc: &'a NativeMnaStructureReceiptV1,
    records: &'a [u64],
    parameters: &'a [f64],
    ptr: &'a [u64],
    rows: &'a [u64],
    x: &'a [f64],
    branches: &'a [u64],
    evaluation: ResidualEvaluation<'a>,
    #[cfg(test)]
    method: NativeMnaEvaluationMethodV1,
    #[cfg(test)]
    history_owner_ids: [Option<ResourceOwnerIdV1>; 2],
}
#[cfg(test)]
pub(crate) struct MnaStorageStampObservationV1<'a> {
    pub record: u64,
    pub branch: u64,
    pub method: NativeMnaEvaluationMethodV1,
    pub iterate: &'a [f64],
    pub previous: Option<&'a [f64]>,
    pub older: Option<&'a [f64]>,
}
#[cfg(test)]
type StorageObserver = Option<Box<dyn for<'a> FnMut(MnaStorageStampObservationV1<'a>)>>;
#[cfg(test)]
thread_local! {pub(crate) static TEST_MNA_STORAGE_STAMP_PROBE:std::cell::RefCell<StorageObserver>=const{std::cell::RefCell::new(None)};}
fn stamp_devices<D: DriveLane>(
    m: &mut Meter<'_, '_>,
    src: Geometry<'_>,
    residual: &mut [Stamp],
    jacobian: &mut [Stamp],
    cancel: &AtomicBool,
    drive: D,
) -> A<()> {
    let desc = src.desc.source;
    let n = desc.unknowns as usize;
    let ground = desc.nodes as usize;
    let mut next = ground;
    let l = u64::BITS - src.desc.max_col_len.leading_zeros();
    let tariff = 256 + 16 * u64::from(l);
    let mut sink = CscSink {
        n,
        ptr: src.ptr,
        rows: src.rows,
        values: jacobian,
        fault: false,
    };
    let mut offset = 0usize;
    let mut cursor = drive.cursor();
    for index in 0..desc.devices {
        m.pay(Some(index), tariff)?;
        let i = index as usize * 5;
        let r = &src.records[i..i + 5];
        let kind = NativeMnaDeviceKind::from_tag(r[0])
            .ok_or_else(|| m.inv(Inv::AddressInvariant, Some(index)))?;
        let end = offset
            .checked_add(kind.parameter_arity())
            .filter(|&v| v <= src.parameters.len())
            .ok_or_else(|| m.inv(Inv::CountInvariant, Some(index)))?;
        let effective = if D::COST != 0 {
            #[cfg(test)]
            checkpoint(TestPoint::MnaDrivenBeforeCursorAction {
                phase: NativeMnaDrivenCursorPhaseV1::Evaluation,
                record: index,
                cost: D::COST,
                work: m.receipt(),
            });
            m.pay(Some(index), D::COST)?;
            #[cfg(test)]
            checkpoint(TestPoint::MnaDrivenAfterCursorAction {
                phase: NativeMnaDrivenCursorPhaseV1::Evaluation,
                record: index,
                cost: D::COST,
                work: m.receipt(),
            });
            check_cancel(cancel).map_err(|e| m.ledger(Some(index), e))?;
            #[cfg(test)]
            checkpoint(TestPoint::MnaDrivenBeforeCursorData {
                phase: NativeMnaDrivenCursorPhaseV1::Evaluation,
                record: index,
                cost: D::COST,
            });
            check_cancel(cancel).map_err(|e| m.ledger(Some(index), e))?;
            let (_selected, value) = cursor
                .select(
                    index,
                    r[0],
                    (kind != NativeMnaDeviceKind::Diode).then(|| src.parameters[offset]),
                )
                .map_err(|_| m.inv(Inv::CountInvariant, Some(index)))?;
            #[cfg(test)]
            checkpoint(TestPoint::MnaDrivenAfterCursorData {
                phase: NativeMnaDrivenCursorPhaseV1::Evaluation,
                record: index,
                tag: r[0],
                selected_index: _selected,
                effective_bits: value.map(f64::to_bits),
            });
            value
        } else {
            None
        };
        if kind == NativeMnaDeviceKind::Diode {
            m.pay(Some(index), 512)?;
            check_cancel(cancel).map_err(|e| m.ledger(Some(index), e))?;
            #[cfg(test)]
            checkpoint(TestPoint::MnaEvaluationDiodeBeforeLaw {
                record: index,
                parameter_offset: offset as u64,
            });
            let is = src.parameters[offset];
            let nvt = src.parameters[offset + 1];
            let from = r[1] as usize;
            let to = r[2] as usize;
            let vp = native_diode_voltage(src.x, from, ground);
            let vq = native_diode_voltage(src.x, to, ground);
            #[cfg(test)]
            checkpoint(TestPoint::MnaEvaluationDiodeLawInputs {
                record: index,
                parameter_offset: offset as u64,
                is_bits: is.to_bits(),
                nvt_bits: nvt.to_bits(),
                from_bits: vp.to_bits(),
                to_bits: vq.to_bits(),
            });
            let (current, conductance) = native_diode_law(vp, vq, is, nvt).map_err(|e| {
                let code = match e {
                    NativeDiodeLawError::VoltageDifferenceOverflow => {
                        Physics::DiodeVoltageDifferenceOverflow
                    }
                    NativeDiodeLawError::BiasQuotientArithmetic => {
                        Physics::DiodeBiasQuotientArithmetic
                    }
                    NativeDiodeLawError::BiasQuotientErasure => Physics::DiodeBiasQuotientErasure,
                    NativeDiodeLawError::ExponentialScaleArithmetic => {
                        Physics::DiodeExponentialScaleArithmetic
                    }
                    NativeDiodeLawError::CurrentArithmetic => Physics::DiodeCurrentArithmetic,
                    NativeDiodeLawError::CurrentErasure => Physics::DiodeCurrentErasure,
                    NativeDiodeLawError::DerivativeArithmetic => Physics::DiodeDerivativeArithmetic,
                };
                physics(m, code, Some(index), None, None, None)
            })?;
            #[cfg(test)]
            checkpoint(TestPoint::MnaEvaluationDiodeAfterLaw {
                record: index,
                current_bits: current.to_bits(),
                conductance_bits: conductance.to_bits(),
            });
            if native_diode_stamp(
                [from, to],
                ground,
                current,
                conductance,
                residual,
                &mut sink,
            )
            .is_err()
            {
                if sink.fault {
                    return Err(m.inv(Inv::AddressInvariant, Some(index)));
                }
                return Err(physics(m, Physics::Stamp, Some(index), None, None, None));
            }
            offset = end;
            continue;
        }
        if kind == NativeMnaDeviceKind::Vcvs || kind.has_branch_sense() {
            m.pay(Some(index), 64)?;
            check_cancel(cancel).map_err(|e| m.ledger(Some(index), e))?;
        }
        if kind.is_storage() {
            m.pay(Some(index), 192)?;
            #[cfg(test)]
            checkpoint(TestPoint::MnaEvaluationStorageBeforeStamp {
                record: index,
                branch: next as u64,
                method: src.method,
                previous_owner_id: src.history_owner_ids[0],
                older_owner_id: src.history_owner_ids[1],
            });
            check_cancel(cancel).map_err(|e| m.ledger(Some(index), e))?;
        }
        let column = if kind.has_branch() {
            if next >= n {
                return Err(m.inv(Inv::AddressInvariant, Some(index)));
            }
            let col = next;
            if src.branches.get(col - ground) != Some(&r[0]) {
                return Err(m.inv(Inv::AddressInvariant, Some(index)));
            }
            next += 1;
            Some(col)
        } else {
            None
        };
        let sense = if kind.has_sense() {
            [r[3] as usize, r[4] as usize]
        } else {
            [ground, ground]
        };
        if kind.is_storage() {
            #[cfg(test)]
            {
                checkpoint(TestPoint::MnaEvaluationStorageStampInputs {
                    record: index,
                    branch: column.unwrap() as u64,
                    method: src.method,
                    previous_owner_id: src.history_owner_ids[0],
                    older_owner_id: src.history_owner_ids[1],
                });
                if matches!(src.evaluation.method, crate::physics::ResidualMethod::Event) {
                    check_cancel(cancel).map_err(|e| m.ledger(Some(index), e))?;
                }
                TEST_MNA_STORAGE_STAMP_PROBE.with(|p| {
                    if let Some(probe) = p.borrow_mut().as_mut() {
                        probe(MnaStorageStampObservationV1 {
                            record: index,
                            branch: column.unwrap() as u64,
                            method: src.method,
                            iterate: src.x,
                            previous: src.evaluation.old,
                            older: src.evaluation.older,
                        });
                    }
                });
            }
            if matches!(src.evaluation.method, crate::physics::ResidualMethod::Event) {
                check_cancel(cancel).map_err(|e| m.ledger(Some(index), e))?;
            }
        }
        let measured = if kind.has_branch_sense() {
            Some(
                native_measured_branch_column(ground, n, r[3])
                    .ok_or_else(|| m.inv(Inv::AddressInvariant, Some(index)))?,
            )
        } else {
            None
        };
        let device = NativeMnaDevice {
            kind: r[0],
            from: r[1] as usize,
            to: r[2] as usize,
            sense,
            measured,
            parameter: effective.unwrap_or_else(|| src.parameters[offset]),
            initial: if kind.is_storage() {
                Some(src.parameters[offset + 1])
            } else {
                None
            },
            column,
        };
        if let Err(error) =
            native_mna_stamp(device, &src.evaluation, src.x, residual, &mut sink, ground)
        {
            if sink.fault {
                return Err(m.inv(Inv::AddressInvariant, Some(index)));
            }
            let code = match error.kind {
                LinearStampFaultKind::Stamp => Physics::Stamp,
                LinearStampFaultKind::CoefficientOverflow => Physics::CoefficientOverflow,
                LinearStampFaultKind::CoefficientErasure => Physics::CoefficientErasure,
                LinearStampFaultKind::Derivative => Physics::Derivative,
            };
            return Err(physics(m, code, Some(index), None, None, None));
        }
        #[cfg(test)]
        if device.kind == 10 && device.parameter == 0. {
            checkpoint(TestPoint::MnaEvaluationOpenConductanceNoOp {
                record: index,
                raw_bits: device.parameter.to_bits(),
            });
        }
        offset = end;
    }
    if next != n || offset != src.parameters.len() || !cursor.finished() {
        return Err(m.inv(Inv::CountInvariant, None));
    }
    Ok(())
}
fn valid_stamp(s: Stamp) -> bool {
    s.value.is_finite() && s.error.is_finite() && s.error >= 0.
}
/// A failure-only bounded lookup supplies an actual column without performing
/// an unmetered linear sweep over empty columns on the borrowed path.
fn jac_location(m: &Meter<'_, '_>, src: Geometry<'_>, slot: usize) -> A<(u64, u64)> {
    let bound = src.ptr.partition_point(|&p| p <= slot as u64);
    let col = bound
        .checked_sub(1)
        .filter(|&c| c + 1 < src.ptr.len())
        .ok_or_else(|| m.inv(Inv::AddressInvariant, Some(slot as u64)))?;
    Ok((src.rows[slot], col as u64))
}
fn check_stamps(m: &mut Meter<'_, '_>, src: Geometry<'_>, f: &[Stamp], j: &[Stamp]) -> A<u64> {
    m.stage = S::CheckResidual;
    for (row, entry) in f.iter().enumerate() {
        m.pay(Some(row as u64), 8)?;
        if !valid_stamp(*entry) {
            return Err(physics(
                m,
                Physics::NonFiniteResidual,
                None,
                Some(row as u64),
                None,
                None,
            ));
        }
    }
    m.stage = S::CheckJacobian;
    let mut k = 0u64;
    for (slot, entry) in j.iter().enumerate() {
        m.pay(Some(slot as u64), 8)?;
        let entry = *entry;
        let code = if !valid_stamp(entry) {
            Some(Physics::NonFiniteJacobian)
        } else if check_jacobian_stamp(&entry, 64. * f64::EPSILON).is_err()
            || (entry.value == 0. && entry.error != 0.)
        {
            Some(Physics::JacobianAssemblyUncertainty)
        } else {
            None
        };
        if let Some(code) = code {
            let (row, col) = jac_location(m, src, slot)?;
            return Err(physics(
                m,
                code,
                None,
                Some(row),
                Some(col),
                Some(slot as u64),
            ));
        }
        if entry.value != 0. {
            k += 1;
        }
    }
    Ok(k)
}
/// Final F and J publication. Each J slot is visited exactly once; the
/// compact branch additionally pays for the real pointer/row construction.
fn publish(
    m: &mut Meter<'_, '_>,
    d: &mut EvalDraft<'_>,
    src: Geometry<'_>,
    k: u64,
    compact: bool,
) -> A<()> {
    let f = d.f_stamp.as_mut().unwrap().get_mut();
    let j: &[Stamp] = d.j_stamp.as_mut().map_or(&[], |x| x.get_mut().as_slice());
    let out_f = d.f.as_mut().unwrap().get_mut();
    let out_error = d.f_error.as_mut().unwrap().get_mut();
    let out_j = d.j_values.as_mut().unwrap().get_mut();
    for (i, entry) in f.iter().enumerate() {
        m.pay(Some(i as u64), 2)?;
        out_f.push(entry.value);
        out_error.push(entry.error);
    }
    if compact {
        let ptr = d.ptr.as_mut().unwrap().get_mut();
        let rows = d.rows.as_mut().unwrap().get_mut();
        m.pay(Some(0), 1)?;
        ptr.push(0);
        let mut cursor = 0usize;
        for col in 0..src.desc.source.unknowns {
            m.pay(Some(col + 1), 1)?;
            let end = src.ptr[col as usize + 1] as usize;
            while cursor < end {
                m.pay(Some(cursor as u64), 3)?;
                let value = j[cursor].value;
                if value != 0. {
                    out_j.push(value);
                    rows.push(src.rows[cursor]);
                }
                cursor += 1;
            }
            ptr.push(out_j.len() as u64);
        }
        if cursor != j.len() || rows.len() as u64 != k {
            return Err(m.inv(Inv::PublicationInvariant, None));
        }
    } else {
        for (slot, entry) in j.iter().enumerate() {
            m.pay(Some(slot as u64), 3)?;
            let value = entry.value;
            if value == 0. {
                return Err(m.inv(Inv::PublicationInvariant, Some(slot as u64)));
            }
            out_j.push(value);
        }
    }
    if out_j.len() as u64 != k {
        return Err(m.inv(Inv::PublicationInvariant, None));
    }
    Ok(())
}
impl JobBudgetV1 {
    pub fn evaluate_native_mna_v1<'j>(
        &'j self,
        structure: &'j NativeMnaStructureV1<'j>,
        x: &'j PinnedF64V1<'j>,
        cancel: &AtomicBool,
    ) -> A<NativeMnaEvaluationV1<'j>> {
        self.evaluate_native_mna_mode_v1(structure, x, NativeMnaEvaluationModeV1::Static, cancel)
            .map_err(|e| e.error)
    }
    pub fn evaluate_native_mna_mode_v1<'j>(
        &'j self,
        structure: &'j NativeMnaStructureV1<'j>,
        x: &'j PinnedF64V1<'j>,
        mode: NativeMnaEvaluationModeV1<'j>,
        cancel: &AtomicBool,
    ) -> Result<NativeMnaEvaluationV1<'j>, NativeMnaModeEvaluationErrorV1> {
        let parts = self.evaluate_parts_mode(structure, x, mode, cancel)?;
        Ok(NativeMnaEvaluationV1 {
            structure,
            x,
            parts,
            mode,
        })
    }
    #[cfg(test)]
    pub(in super::super) fn evaluate_parts<'j>(
        &'j self,
        structure: &NativeMnaStructureV1<'j>,
        x: &PinnedF64V1<'j>,
        cancel: &AtomicBool,
    ) -> A<NativeMnaEvaluationParts<'j>> {
        self.evaluate_parts_mode(structure, x, NativeMnaEvaluationModeV1::Static, cancel)
            .map_err(|e| e.error)
    }
    pub(in super::super) fn evaluate_parts_mode<'j>(
        &'j self,
        structure: &NativeMnaStructureV1<'j>,
        x: &PinnedF64V1<'j>,
        mode: NativeMnaEvaluationModeV1<'_>,
        cancel: &AtomicBool,
    ) -> Result<NativeMnaEvaluationParts<'j>, NativeMnaModeEvaluationErrorV1> {
        self.evaluate_parts_lane(structure, x, mode, UndrivenSeal, cancel)
    }
    pub(in super::super) fn evaluate_parts_lane<'j, D: DriveLane>(
        &'j self,
        structure: &NativeMnaStructureV1<'j>,
        x: &PinnedF64V1<'j>,
        mode: NativeMnaEvaluationModeV1<'_>,
        drive: D,
        cancel: &AtomicBool,
    ) -> Result<NativeMnaEvaluationParts<'j, D>, NativeMnaModeEvaluationErrorV1> {
        let mut coefficient_work = None;
        let result = (|| -> A<NativeMnaEvaluationParts<'j, D>> {
            let mut m = Meter {
                phase: P::Evaluate,
                stage: S::Entry,
                work: None,
                sealed: None,
            };
            let mut state = self.ctx.admission(cancel).map_err(|e| m.ledger(None, e))?;
            state.job(self.key).map_err(|e| m.ledger(None, e))?;
            m.stage = S::Bind;
            let records = structure.records;
            let parameters = structure.parameters;
            let ptr = &structure.ptr;
            let rows = &structure.rows;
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
            let col_ptr = self
                .bind_source(&mut state, ptr.job, ptr.key, &ptr.owner.inner)
                .map_err(|e| m.bind(Operand::Structure, e))?;
            let row_idx = self
                .bind_source(&mut state, rows.job, rows.key, &rows.owner.inner)
                .map_err(|e| m.bind(Operand::Structure, e))?;
            let branches = if let Some(b) = &structure.branch_kinds {
                self.bind_source(&mut state, b.job, b.key, &b.owner.inner)
                    .map_err(|e| m.bind(Operand::BranchKinds, e))?
            } else {
                &[]
            };
            let iterate = self
                .bind_source(&mut state, x.job, x.key, &x.owner.inner)
                .map_err(|e| m.bind(Operand::Iterate, e))?;
            let history = mode.history();
            let previous = history[0]
                .map(|pin| {
                    self.bind_source(&mut state, pin.job, pin.key, &pin.owner.inner)
                        .map_err(|e| m.bind(Operand::Previous, e))
                })
                .transpose()?;
            let older = history[1]
                .map(|pin| {
                    self.bind_source(&mut state, pin.job, pin.key, &pin.owner.inner)
                        .map_err(|e| m.bind(Operand::Older, e))
                })
                .transpose()?;
            let history_owner_ids = history.map(|p| p.map(PinnedF64V1::owner_id));
            if !drive.bind(self, structure, &mut state) {
                return Err(m.input(
                    Operand::Structure,
                    Code::WrongSource,
                    None,
                    None,
                    None,
                    None,
                    None,
                ));
            }
            drop(state);
            #[cfg(test)]
            drive.observe(
                NativeMnaDrivenEndpointPhaseV1::EvaluationBound,
                rec,
                par,
                iterate,
                None,
            );
            m.stage = S::Validate;
            let sr = &structure.receipt;
            let desc = sr.source;
            let n = desc.unknowns;
            let s = sr.structural_nnz;
            let ptr_len = pointer_length(n).ok_or_else(|| representation(&m))?;
            if !std::ptr::eq(self, structure.job)
                || desc.source_owner_ids != [records.owner_id(), parameters.owner_id()]
                || sr.owner_ids != [ptr.owner_id(), rows.owner_id()]
                || desc.nodes.checked_add(desc.branch_unknowns) != Some(n)
                || desc.storage_devices > desc.devices
                || desc.branch_unknowns > desc.devices
                || desc.voltage_sources.checked_add(desc.storage_devices)
                    != Some(desc.branch_unknowns)
                || (desc.family == NativeMnaStructureFamilyV1::Static)
                    != (desc.storage_devices == 0)
                || sr.branch_kind_owner_id
                    != structure.branch_kinds.as_ref().map(PinnedU64V1::owner_id)
                || branches.len() as u64 != desc.branch_unknowns
                || u128::from(desc.devices) * 5 != rec.len() as u128
                || !(u128::from(desc.devices)..=2 * u128::from(desc.devices))
                    .contains(&(par.len() as u128))
                || ptr_len as u128 != col_ptr.len() as u128
                || s as u128 != row_idx.len() as u128
                || sr.max_col_len > s
                || sr.max_col_len > n
                || sr.terms < s
            {
                return Err(m.input(
                    Operand::Structure,
                    Code::WrongSource,
                    None,
                    None,
                    None,
                    None,
                    None,
                ));
            }
            if iterate.len() as u128 != n as u128 {
                return Err(m.input(
                    Operand::Iterate,
                    Code::Shape,
                    None,
                    None,
                    None,
                    Some(n as u128),
                    Some(iterate.len() as u128),
                ));
            }
            for (words, operand) in [(previous, Operand::Previous), (older, Operand::Older)] {
                if let Some(words) = words
                    && words.len() as u64 != n
                {
                    return Err(m.input(
                        operand,
                        Code::Shape,
                        None,
                        None,
                        None,
                        Some(n as u128),
                        Some(words.len() as u128),
                    ));
                }
            }
            if mode.method() == NativeMnaEvaluationMethodV1::Static
                && desc.family != NativeMnaStructureFamilyV1::Static
            {
                return Err(m.input(
                    Operand::Mode,
                    Code::UnsupportedMode,
                    None,
                    None,
                    None,
                    None,
                    None,
                ));
            }
            if let Some((h, prior)) = mode.steps() {
                m.stage = S::Coefficient;
                for (v, operand) in [
                    (Some(h), Operand::StepSize),
                    (prior, Operand::PreviousStepSize),
                ] {
                    if let Some(v) = v
                        && (!v.is_finite() || v <= 0.)
                    {
                        return Err(m.input(
                            operand,
                            Code::InvalidStepSize,
                            None,
                            None,
                            Some(v.to_bits()),
                            None,
                            None,
                        ));
                    }
                }
            }
            let mut distinct_input_bytes = u128::from(records.capacity_bytes())
                + u128::from(ptr.capacity_bytes())
                + u128::from(rows.capacity_bytes())
                + structure
                    .branch_kinds
                    .as_ref()
                    .map_or(0, |p| u128::from(p.capacity_bytes()));
            let f64pins = [Some(parameters), Some(x), history[0], history[1]];
            for (i, pin) in f64pins.iter().enumerate() {
                if let Some(pin) = pin
                    && !f64pins[..i]
                        .iter()
                        .flatten()
                        .any(|prior| prior.owner_id() == pin.owner_id())
                {
                    distinct_input_bytes += u128::from(pin.capacity_bytes());
                }
            }
            if D::COST != 0 {
                distinct_input_bytes += drive.extra_bytes(&[
                    Some(records.owner_id()),
                    Some(ptr.owner_id()),
                    Some(rows.owner_id()),
                    structure.branch_kinds.as_ref().map(PinnedU64V1::owner_id),
                    Some(parameters.owner_id()),
                    Some(x.owner_id()),
                    history_owner_ids[0],
                    history_owner_ids[1],
                ]);
            }
            let (evaluation, discretization) = if let Some((h, prior)) = mode.steps() {
                m.stage = S::Coefficient;
                let bits = prior.map(f64::to_bits);
                let tariff = if bits.is_none() {
                    8
                } else if bits == Some(h.to_bits()) {
                    16
                } else {
                    24
                };
                m.work = Some(WorkPrepayV1::with_ceiling(self, cancel, tariff));
                m.barrier(tariff)?;
                m.pay(None, tariff as u64)?;
                #[cfg(test)]
                checkpoint(TestPoint::MnaEvaluationBeforeCoefficient {
                    method: mode.method(),
                    h_bits: h.to_bits(),
                    previous_h_bits: bits,
                });
                check_cancel(cancel).map_err(|e| m.ledger(None, e))?;
                let c = crate::physics::native_implicit_coefficients(h, bits).map_err(|e| {
                    use crate::physics::NativeImplicitCoefficientFault as F;
                    let (code, word) = match e {
                        F::Ratio(w) => (Code::StepRatioOutOfRange, w),
                        F::Reciprocal(w) => (Code::Reciprocal, w),
                        F::Overflow(w) => (Code::CoefficientOverflow, w),
                        F::Erasure(w) => (Code::CoefficientErasure, w),
                    };
                    m.input(Operand::StepSize, code, None, None, Some(word), None, None)
                })?;
                let d = NativeMnaDiscretizationV1 {
                    h_bits: h.to_bits(),
                    previous_h_bits: bits,
                    ratio_bits: c.ratio.map(f64::to_bits),
                    inv_h_bits: c.inv_h.to_bits(),
                    a0_bits: c.a0.to_bits(),
                    an_bits: c.an.to_bits(),
                    ap_bits: c.ap.to_bits(),
                };
                #[cfg(test)]
                checkpoint(TestPoint::MnaEvaluationAfterCoefficient { discretization: d });
                let work = m.seal()?;
                coefficient_work = Some(work);
                #[cfg(test)]
                checkpoint(TestPoint::MnaEvaluationAfterCoefficientSeal { work });
                m.sealed = None;
                m.stage = S::Initialize;
                check_cancel(cancel).map_err(|e| m.ledger(None, e))?;
                (
                    ResidualEvaluation::native_implicit(
                        c,
                        previous.expect("actual bound history"),
                        older,
                    ),
                    Some(d),
                )
            } else {
                (
                    match mode.method() {
                        NativeMnaEvaluationMethodV1::Static => ResidualEvaluation::native_static(),
                        NativeMnaEvaluationMethodV1::Event => ResidualEvaluation::native_event(
                            previous.expect("actual bound event history"),
                        ),
                        _ => ResidualEvaluation::native_initial(),
                    },
                    None,
                )
            };
            let src = Geometry {
                desc: sr,
                records: rec,
                parameters: par,
                ptr: col_ptr,
                rows: row_idx,
                x: iterate,
                branches,
                evaluation,
                #[cfg(test)]
                method: mode.method(),
                #[cfg(test)]
                history_owner_ids,
            };
            m.stage = S::Initialize;
            m.work = Some(WorkPrepayV1::new(self, cancel));
            let init_floor =
                u128::from(n) + u128::from(s) + u128::from(D::COST) * u128::from(desc.devices);
            m.barrier(init_floor)?;
            let mut d = EvalDraft {
                res: PhaseReservation::new(self, &EVAL_TABLE),
                lengths: [0; 7],
                requested: [0; 7],
                actual: [None; 7],
                f_stamp: None,
                j_stamp: None,
                f: None,
                f_error: None,
                j_values: None,
                ptr: None,
                rows: None,
                fp: None,
                ep: None,
                jp: None,
                pp: None,
                rp: None,
            };
            macro_rules! alloc {
                ($r:literal,$f:ident) => {{
                    let (_, cap) = allocate_shared(&d.res, EvalDraft::op($r), &mut d.$f, cancel)
                        .map_err(|e| d.error(&m, Some($r), e.phase, e.error, e.actual))?;
                    d.actual[$r] = Some(cap);
                }};
            }
            if s > 0 {
                d.admit::<2, 0>(&m, [0, 1], [n, s], init_floor, cancel)?;
            } else {
                d.admit::<1, 0>(&m, [0], [n], init_floor, cancel)?;
            }
            alloc!(0, f_stamp);
            if s > 0 {
                alloc!(1, j_stamp);
            }
            let f = d.f_stamp.as_mut().unwrap().get_mut();
            init_stamp(&mut m, f, n as usize, Stamp::native_residual(false))?;
            let j: &mut [Stamp] = if let Some(j) = d.j_stamp.as_mut() {
                init_stamp(&mut m, j.get_mut(), s as usize, Stamp::default())?;
                j.get_mut().as_mut_slice()
            } else {
                &mut []
            };
            m.stage = S::Stamp;
            stamp_devices(&mut m, src, f, j, cancel, drive)?;
            let k = check_stamps(&mut m, src, f, j)?;
            let compact = k < s;
            m.stage = S::Publish;
            let publish_floor = 2 * u128::from(n)
                + 3 * u128::from(s)
                + if compact { u128::from(ptr_len) } else { 0 };
            if compact {
                d.admit::<5, 5>(
                    &m,
                    [2, 3, 4, 5, 6],
                    [n, n, k, ptr_len, k],
                    publish_floor,
                    cancel,
                )?;
            } else {
                d.admit::<3, 3>(&m, [2, 3, 4], [n, n, k], publish_floor, cancel)?;
            }
            alloc!(2, f);
            alloc!(3, f_error);
            alloc!(4, j_values);
            if compact {
                alloc!(5, ptr);
                alloc!(6, rows);
            }
            publish(&mut m, &mut d, src, k, compact)?;
            let work = m.seal()?;
            macro_rules! release {
                ($r:literal,$f:ident) => {
                    release_scratch_shared(
                        &mut d.res,
                        EvalDraft::op($r),
                        &mut d.$f,
                        d.actual[$r],
                        cancel,
                    )
                    .map_err(|e| d.error(&m, Some($r), e.phase, e.error, e.actual))?
                };
            }
            release!(0, f_stamp);
            if s > 0 {
                release!(1, j_stamp);
            }
            macro_rules! prepare {
                ($r:literal,$f:ident,$p:ident) => {
                    prepare_shared(
                        &d.res,
                        EvalDraft::op($r),
                        &mut d.$f,
                        &mut d.$p,
                        d.actual[$r],
                        cancel,
                    )
                    .map_err(|e| d.error(&m, Some($r), e.phase, e.error, e.actual))?
                };
            }
            prepare!(2, f, fp);
            prepare!(3, f_error, ep);
            prepare!(4, j_values, jp);
            if compact {
                prepare!(5, ptr, pp);
                prepare!(6, rows, rp);
            }
            let fp = Arc::get_mut(d.fp.as_mut().unwrap()).unwrap();
            let ep = Arc::get_mut(d.ep.as_mut().unwrap()).unwrap();
            let jp = Arc::get_mut(d.jp.as_mut().unwrap()).unwrap();
            let output_owner_ids = [fp.id, ep.id, jp.id];
            let (keys, coordinates, coordinate_storage, numeric_coordinate_owner_ids) = if compact {
                let pp = Arc::get_mut(d.pp.as_mut().unwrap()).unwrap();
                let rp = Arc::get_mut(d.rp.as_mut().unwrap()).unwrap();
                let ids = [pp.id, rp.id];
                #[cfg(test)]
                checkpoint(TestPoint::MnaEvaluationBeforeCommit);
                let keys = d
                    .res
                    .commit_set(
                        [
                            PendingCommitMember::from_unique(2, fp),
                            PendingCommitMember::from_unique(3, ep),
                            PendingCommitMember::from_unique(4, jp),
                            PendingCommitMember::from_unique(5, pp),
                            PendingCommitMember::from_unique(6, rp),
                        ],
                        cancel,
                    )
                    .map_err(|e| d.error(&m, None, Phase::Commit, e, None))?;
                #[cfg(test)]
                checkpoint(TestPoint::MnaEvaluationAfterCommit);
                let coordinates = Coordinates::Compacted {
                    ptr: PinnedU64V1 {
                        job: self,
                        key: keys[3],
                        owner: TrackedU64V1 {
                            inner: d.pp.take().unwrap(),
                        },
                    },
                    rows: PinnedU64V1 {
                        job: self,
                        key: keys[4],
                        owner: TrackedU64V1 {
                            inner: d.rp.take().unwrap(),
                        },
                    },
                };
                (
                    [keys[0], keys[1], keys[2]],
                    coordinates,
                    Storage::Compacted,
                    ids,
                )
            } else {
                #[cfg(test)]
                checkpoint(TestPoint::MnaEvaluationBeforeCommit);
                let keys = d
                    .res
                    .commit_set(
                        [
                            PendingCommitMember::from_unique(2, fp),
                            PendingCommitMember::from_unique(3, ep),
                            PendingCommitMember::from_unique(4, jp),
                        ],
                        cancel,
                    )
                    .map_err(|e| d.error(&m, None, Phase::Commit, e, None))?;
                #[cfg(test)]
                checkpoint(TestPoint::MnaEvaluationAfterCommit);
                (
                    keys,
                    Coordinates::Borrowed,
                    Storage::BorrowedStructure,
                    sr.owner_ids,
                )
            };
            let descriptor = NativeMnaEvaluationDescriptorV1 {
                source: desc,
                mode: mode.method(),
                discretization,
                history_owner_ids,
                branch_kind_owner_id: sr.branch_kind_owner_id,
                structure_owner_ids: sr.owner_ids,
                x_owner_id: x.owner_id(),
                structural_nnz: s,
                numeric_nnz: k,
                coordinate_storage,
                output_owner_ids,
                numeric_coordinate_owner_ids,
            };
            Ok(NativeMnaEvaluationParts {
                drive,
                coordinates,
                receipt: NativeMnaEvaluationReceiptV1 {
                    descriptor,
                    lengths: d.lengths,
                    requested_bytes: d.requested,
                    actual_capacity_bytes: d.actual,
                    distinct_input_bytes,
                    coefficient_work,
                    work,
                },
                f: PinnedF64V1 {
                    job: self,
                    key: keys[0],
                    owner: TrackedF64V1 {
                        inner: d.fp.take().unwrap(),
                    },
                },
                f_error: PinnedF64V1 {
                    job: self,
                    key: keys[1],
                    owner: TrackedF64V1 {
                        inner: d.ep.take().unwrap(),
                    },
                },
                j_values: PinnedF64V1 {
                    job: self,
                    key: keys[2],
                    owner: TrackedF64V1 {
                        inner: d.jp.take().unwrap(),
                    },
                },
            })
        })();
        result.map_err(|error| NativeMnaModeEvaluationErrorV1 {
            error,
            coefficient_work,
        })
    }
}
// Separate actual live role maxima. The ordinary ledger's same fixed shell
// prices operation-local metadata, not numerical storage or physical RSS.
const EVAL_COMMON: usize = size_of::<ContextInner>()
    + size_of::<EvalDraft>()
    + size_of::<Meter>()
    + size_of::<NativeMnaErrorV1>()
    + size_of::<Geometry>()
    + size_of::<NativeMnaEvaluationModeV1>()
    + size_of::<Option<NativeMnaDiscretizationV1>>()
    + size_of::<Option<WorkPrepayReceiptV1>>()
    + size_of::<NativeMnaStructureV1>()
    + size_of::<&PinnedF64V1>()
    + size_of::<JobBudgetV1>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<[usize; 24]>();
pub const MNA_EVALUATION_METADATA_ROLES_V1: [usize; 4] = [
    {
        // Binding sees actual input pin refs/slices, one ledger record
        // per bind call, not eight copied owner records. Eight actual
        // sources remain independently authenticated.
        let bound = size_of::<ContextInner>()
            + size_of::<Meter>()
            + size_of::<NativeMnaErrorV1>()
            + size_of::<&NativeMnaStructureV1>()
            + size_of::<NativeMnaStructureReceiptV1>()
            + size_of::<NativeMnaSourceDescriptorV1>()
            + size_of::<NativeMnaEvaluationModeV1>()
            + size_of::<MutexGuard<'static, LedgerState>>()
            + size_of::<ResolvedResourcePolicyV1>()
            + size_of::<JobEntry>()
            + size_of::<SourceBindingError>()
            + size_of::<&OwnerEntry>()
            + size_of::<&PinEntry>()
            + size_of::<[&[u64]; 4]>()
            + size_of::<[Option<&[f64]>; 4]>()
            + size_of::<[usize; 32]>();
        // Actual coefficient prepay uses the same nested WorkPrepay
        // charge/refill/seal role, retaining bound immutable input refs
        // and exact coefficient result/receipt (no EvalDraft yet).
        let coefficient = size_of::<ContextInner>()
            + size_of::<Meter>()
            + size_of::<MutexGuard<'static, LedgerState>>()
            + 2 * size_of::<JobEntry>()
            + 2 * size_of::<WorkPrepayReceiptV1>()
            + 2 * size_of::<E>()
            + size_of::<ResolvedResourcePolicyV1>()
            + size_of::<[u128; 12]>()
            + size_of::<[usize; 16]>()
            + size_of::<NativeMnaStructureReceiptV1>()
            + size_of::<NativeMnaEvaluationModeV1>()
            + size_of::<crate::physics::ImplicitDiscretization>()
            + size_of::<NativeMnaDiscretizationV1>()
            + size_of::<[Option<&[f64]>; 4]>()
            + size_of::<[&[u64]; 4]>()
            + size_of::<[usize; 24]>();
        if bound > coefficient {
            bound
        } else {
            coefficient
        }
    },
    EVAL_COMMON
        + size_of::<RoleFailure>()
        + size_of::<StageFailure>()
        + 2 * size_of::<ResolvedResourcePolicyV1>()
        + 2 * size_of::<JobEntry>()
        + 5 * size_of::<ReservationEntry>()
        + 5 * size_of::<OwnerEntry>()
        + 5 * size_of::<PinEntry>()
        + size_of::<OwnerInner<u64>>()
        + size_of::<OwnerInner<f64>>()
        + size_of::<MutexGuard<'static, LedgerState>>()
        + size_of::<[usize; 40]>(),
    EVAL_COMMON
        + size_of::<CscSink>()
        + {
            let linear =
                size_of::<NativeMnaDevice>() + size_of::<ResidualEvaluation>() + size_of::<Stamp>();
            if linear > NATIVE_DIODE_ROLE_BYTES {
                linear
            } else {
                NATIVE_DIODE_ROLE_BYTES
            }
        }
        + size_of::<[&mut [Stamp]; 2]>()
        + size_of::<[usize; 32]>(),
    {
        // Actual group commit and returned result are disjoint phases.
        let commit = EVAL_COMMON
            + 5 * size_of::<PendingCommitMember>()
            + 5 * size_of::<CommitKeyRecord>()
            + 5 * size_of::<RoleRecord>()
            + size_of::<ResolvedResourcePolicyV1>()
            + 2 * size_of::<JobEntry>()
            + 5 * size_of::<ReservationEntry>()
            + 5 * size_of::<OwnerEntry>()
            + 5 * size_of::<PinEntry>()
            + size_of::<MutexGuard<'static, LedgerState>>()
            + size_of::<[ResourceOwnerIdV1; 5]>()
            + size_of::<[&mut OwnerInner<f64>; 3]>()
            + size_of::<[&mut OwnerInner<u64>; 2]>()
            + size_of::<[usize; 32]>();
        let returned = EVAL_COMMON
            + size_of::<NativeMnaEvaluationParts>()
            + size_of::<NativeMnaEvaluationDescriptorV1>()
            + size_of::<Coordinates>()
            + size_of::<[Key; 5]>()
            + size_of::<[ResourceOwnerIdV1; 5]>()
            + size_of::<[usize; 24]>();
        // Drop takes one typed raw buffer/pending Arc outside the lock,
        // then release_roles validates the actual seven-key array. Its
        // record and job/scalar passes are sequential; no seven copied
        // ReservationEntry records are ever alive in that traversal.
        let raw_holder = {
            let s = size_of::<Option<NativeBuffer<Stamp>>>();
            let f = size_of::<Option<NativeBuffer<f64>>>();
            let u = size_of::<Option<NativeBuffer<u64>>>();
            let m = if s > f { s } else { f };
            if m > u { m } else { u }
        };
        let pending_holder = {
            let f = size_of::<Option<Arc<OwnerInner<f64>>>>();
            let u = size_of::<Option<Arc<OwnerInner<u64>>>>();
            let s = size_of::<Option<Arc<OwnerInner<Stamp>>>>();
            let m = if f > u { f } else { u };
            if m > s { m } else { s }
        };
        let raw_drop = size_of::<RoleOp>() + raw_holder + pending_holder + size_of::<[usize; 8]>();
        let record_pass = size_of::<RoleRecord>()
            + size_of::<ReservationEntry>()
            + size_of::<RoleSpec>()
            + size_of::<&OwnerEntry>()
            + size_of::<&PinEntry>()
            + size_of::<[usize; 12]>();
        let job_pass = size_of::<JobEntry>()
            + size_of::<&mut JobEntry>()
            + size_of::<[u64; 6]>()
            + size_of::<[usize; 4]>();
        let release_pass = {
            let pass = if record_pass > job_pass {
                record_pass
            } else {
                job_pass
            };
            if pass > size_of::<E>() {
                pass
            } else {
                size_of::<E>()
            }
        };
        let release_roles = size_of::<MutexGuard<'static, LedgerState>>()
            + size_of::<[Option<(Key, Key)>; 7]>()
            + release_pass;
        let rollback = EVAL_COMMON
            + if raw_drop > release_roles {
                raw_drop
            } else {
                release_roles
            };
        // Public wrapper forms only after the actual evaluator returned
        // its parts and released every local draft/lock/meter.
        let facade = size_of::<NativeMnaEvaluationV1>()
            + size_of::<&NativeMnaStructureV1>()
            + size_of::<&PinnedF64V1>()
            + size_of::<&JobBudgetV1>()
            + size_of::<&AtomicBool>();
        // The outer mode error is constructed after the inner evaluator
        // closure has cleaned up its draft and meter. Account the moved
        // error and sealed coefficient receipt as the actual wrapper,
        // alongside the remaining borrowed arguments and context.
        let mode_error = size_of::<ContextInner>()
            + size_of::<NativeMnaModeEvaluationErrorV1>()
            + size_of::<Option<WorkPrepayReceiptV1>>()
            + size_of::<NativeMnaEvaluationModeV1>()
            + size_of::<&NativeMnaStructureV1>()
            + size_of::<&PinnedF64V1>()
            + size_of::<&JobBudgetV1>()
            + size_of::<&AtomicBool>()
            + size_of::<[usize; 8]>();
        let m = if commit > returned { commit } else { returned };
        let m = if m > rollback { m } else { rollback };
        let m = if m > facade { m } else { facade };
        if m > mode_error { m } else { mode_error }
    },
];
const _: () = {
    let r = MNA_EVALUATION_METADATA_ROLES_V1;
    assert!(
        r[0] <= SHELL_BYTES as usize
            && r[1] <= SHELL_BYTES as usize
            && r[2] <= SHELL_BYTES as usize
            && r[3] <= SHELL_BYTES as usize
    );
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn public_mna_storage_modes_smoke() {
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
        let na = u64::MAX;
        let (records, _) = job.import_u64(&[4, 0, 1, na, na], &cancel).unwrap();
        let (parameters, _) = job.import_f64(&[2., 1.], &cancel).unwrap();
        let source = job
            .bind_native_mna_source_v1(1, &records, &parameters, &cancel)
            .unwrap();
        let structure = job
            .compile_native_mna_structure_v1(&source, &cancel)
            .unwrap();
        assert_eq!(structure.receipt().source.branch_unknowns, 1);
        assert_eq!(structure.branch_kinds().unwrap().as_slice(), &[4]);
        let (x, _) = job.import_f64(&[3., 8.], &cancel).unwrap();
        let (previous, _) = job.import_f64(&[1., 0.], &cancel).unwrap();
        let initial = job
            .evaluate_native_mna_mode_v1(
                &structure,
                &x,
                NativeMnaEvaluationModeV1::Initial,
                &cancel,
            )
            .unwrap();
        assert_eq!(initial.residual().as_slice(), &[8., 2.]);
        assert_eq!(initial.row_unit(1), Some(NativeMnaResidualUnitV1::Volt));
        assert_eq!(initial.receipt().coefficient_work, None);
        drop(initial);
        TEST_MNA_STORAGE_STAMP_PROBE.with(|p| {
            *p.borrow_mut() = Some(Box::new(|o| {
                assert_eq!(o.record, 0);
                assert_eq!(o.branch, 1);
                assert_eq!(o.method, NativeMnaEvaluationMethodV1::BackwardEuler);
                assert_eq!(o.iterate, &[3., 8.]);
                assert_eq!(o.previous, Some(&[1., 0.][..]));
                assert!(o.older.is_none());
            }))
        });
        let evaluated = job
            .evaluate_native_mna_mode_v1(
                &structure,
                &x,
                NativeMnaEvaluationModeV1::BackwardEuler {
                    h: 0.5,
                    previous: &previous,
                },
                &cancel,
            )
            .unwrap();
        TEST_MNA_STORAGE_STAMP_PROBE.with(|p| *p.borrow_mut() = None);
        assert_eq!(evaluated.residual().as_slice(), &[8., 0.]);
        assert_eq!(evaluated.row_unit(1), Some(NativeMnaResidualUnitV1::Ampere));
        assert_eq!(evaluated.receipt().coefficient_work.unwrap().prepaid, 8);
        assert_eq!(
            evaluated.receipt().descriptor.history_owner_ids,
            [Some(previous.owner_id()), None]
        );
    }

    #[test]
    fn native_mna_evaluation_public_smoke() {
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
                owners: 24,
                reservations: 12,
                pins: 24,
                metadata_bytes: 1_000_000,
            },
            &cancel,
        )
        .unwrap();
        let job = ctx.open_job(limits, &cancel).unwrap();
        let na = u64::MAX;
        let (records, _) = job.import_u64(&[0, 0, 1, na, na], &cancel).unwrap();
        let (params, _) = job.import_f64(&[2.], &cancel).unwrap();
        let source = job
            .bind_native_mna_source_v1(1, &records, &params, &cancel)
            .unwrap();
        let structure = job
            .compile_native_mna_structure_v1(&source, &cancel)
            .unwrap();
        let before = ctx.snapshot().unwrap();
        // Reuse actual parameter pin as iterate. No duplicate input-owner charge.
        let a = job
            .evaluate_native_mna_v1(&structure, &params, &cancel)
            .unwrap();
        assert_eq!(a.residual().as_slice(), &[1.]);
        assert_eq!(a.residual_sum_error().as_slice(), &[0.]);
        assert_eq!(a.jacobian_values().as_slice(), &[0.5]);
        assert_eq!(a.col_ptr().owner_id(), structure.col_ptr().owner_id());
        assert_eq!(a.row_idx().owner_id(), structure.row_idx().owner_id());
        assert_eq!(
            a.receipt().descriptor.coordinate_storage,
            Storage::BorrowedStructure
        );
        assert_eq!(a.receipt().actual_capacity_bytes[5], None);
        assert_eq!(a.receipt().actual_capacity_bytes[6], None);
        assert_eq!(a.receipt().work.authorized, 295);
        drop(a);
        assert_eq!(
            ctx.snapshot().unwrap().committed_bytes,
            before.committed_bytes
        );
        let (short_x, _) = job.import_f64(&[6.], &cancel).unwrap();
        let parts = job.evaluate_parts(&structure, &short_x, &cancel).unwrap();
        // The input pin moves while the actual independently owned parts live.
        let moved_x = short_x;
        let view = parts.view(&structure, &moved_x, NativeMnaEvaluationModeV1::Static);
        assert_eq!(view.receipt().descriptor.x_owner_id, moved_x.owner_id());
        assert_eq!(view.residual().as_slice(), &[3.]);
        assert_eq!(view.jacobian_values().as_slice(), &[0.5]);
        assert_eq!(view.col_ptr().owner_id(), structure.col_ptr().owner_id());
        drop(parts);
        assert_eq!(moved_x.as_slice(), &[6.]);
        drop(moved_x);
        // Cancellation of two exact J coefficients leaves nonzero independent F.
        let (r, _) = job
            .import_u64(&[0, 0, 1, na, na, 3, 0, 1, 0, 1, 2, 0, 1, na, na], &cancel)
            .unwrap();
        let (p, _) = job.import_f64(&[2., -0.5, 3.], &cancel).unwrap();
        let (x, _) = job.import_f64(&[4.], &cancel).unwrap();
        let source = job.bind_native_mna_source_v1(1, &r, &p, &cancel).unwrap();
        let structure = job
            .compile_native_mna_structure_v1(&source, &cancel)
            .unwrap();
        let a = job.evaluate_native_mna_v1(&structure, &x, &cancel).unwrap();
        assert_eq!(a.residual().as_slice(), &[3.]);
        assert_eq!(a.residual_sum_error().as_slice(), &[0.]);
        assert!(a.jacobian_values().is_empty());
        assert_eq!(a.col_ptr().as_slice(), &[0, 0]);
        assert!(a.row_idx().is_empty());
        assert_eq!(
            a.receipt().descriptor.coordinate_storage,
            Storage::Compacted
        );
        assert_ne!(a.col_ptr().owner_id(), structure.col_ptr().owner_id());
        assert_ne!(a.row_idx().owner_id(), structure.row_idx().owner_id());
        assert_eq!(a.receipt().actual_capacity_bytes[6], Some(0));
        assert_eq!(a.canonical_csc(&cancel).unwrap().values(), &[]);
    }

    #[test]
    fn native_mna_evaluation_public_mixed_diode() {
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
                owners: 24,
                reservations: 12,
                pins: 24,
                metadata_bytes: 1_000_000,
            },
            &cancel,
        )
        .unwrap();
        let job = ctx.open_job(limits, &cancel).unwrap();
        let na = u64::MAX;
        let (r, _) = job
            .import_u64(
                &[0, 0, 1, na, na, 6, 0, 1, na, na, 2, 0, 1, na, na],
                &cancel,
            )
            .unwrap();
        let (p, _) = job.import_f64(&[2., 1., 1., -0.5], &cancel).unwrap();
        let (x, _) = job.import_f64(&[0.], &cancel).unwrap();
        let source = job.bind_native_mna_source_v1(1, &r, &p, &cancel).unwrap();
        assert_eq!(source.receipt().descriptor.devices, 3);
        let structure = job
            .compile_native_mna_structure_v1(&source, &cancel)
            .unwrap();
        let e = job.evaluate_native_mna_v1(&structure, &x, &cancel).unwrap();
        assert_eq!(e.residual().as_slice(), &[-0.5]);
        assert_eq!(e.jacobian_values().as_slice(), &[1.5]);
        assert_eq!(e.receipt().work.authorized, 23 + 3 * 272 + 512);
        assert_eq!(e.col_ptr().owner_id(), structure.col_ptr().owner_id());
    }

    /// Actual static residual/Jacobian scale regression, not a solver benchmark.
    #[test]
    fn native_mna_evaluation_public_diagonal_100000() {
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
                owners: 24,
                reservations: 12,
                pins: 24,
                metadata_bytes: 1_000_000,
            },
            &cancel,
        )
        .unwrap();
        let job = ctx.open_job(limits, &cancel).unwrap();
        let (records, _) = {
            let mut words = Vec::with_capacity(5 * N as usize);
            for node in (0..N).rev() {
                words.extend([0, node, N, u64::MAX, u64::MAX]);
            }
            job.import_u64(&words, &cancel).unwrap()
        };
        let (parameters, _) = {
            let values = vec![2.0; N as usize];
            job.import_f64(&values, &cancel).unwrap()
        };
        let value = |row: u64| ((row % 129) as f64 - 64.0) / 8.0;
        let (x, _) = {
            let values: Vec<f64> = (0..N).map(value).collect();
            job.import_f64(&values, &cancel).unwrap()
        };
        let source = job
            .bind_native_mna_source_v1(N, &records, &parameters, &cancel)
            .unwrap();
        let structure = job
            .compile_native_mna_structure_v1(&source, &cancel)
            .unwrap();
        let sr = structure.receipt();
        assert_eq!((sr.terms, sr.structural_nnz, sr.max_col_len), (N, N, 1));
        assert_eq!(sr.source.unknowns, N);
        let inputs = [
            records.capacity_bytes(),
            parameters.capacity_bytes(),
            x.capacity_bytes(),
            structure.col_ptr().capacity_bytes(),
            structure.row_idx().capacity_bytes(),
        ];
        let input_bytes = inputs.into_iter().sum::<u64>();
        let before = ctx.snapshot().unwrap();
        assert_eq!(before.committed_bytes, input_bytes);
        assert_eq!(before.live_owners, 5);

        let a = job.evaluate_native_mna_v1(&structure, &x, &cancel).unwrap();
        let r = a.receipt();
        let d = r.descriptor;
        assert_eq!(d.source, sr.source);
        assert_eq!(d.structure_owner_ids, sr.owner_ids);
        assert_eq!(d.x_owner_id, x.owner_id());
        assert_eq!((d.structural_nnz, d.numeric_nnz), (N, N));
        assert_eq!(d.coordinate_storage, Storage::BorrowedStructure);
        assert_eq!(d.numeric_coordinate_owner_ids, sr.owner_ids);
        assert_eq!(
            a.col_ptr().as_slice().as_ptr(),
            structure.col_ptr().as_slice().as_ptr()
        );
        assert_eq!(
            a.row_idx().as_slice().as_ptr(),
            structure.row_idx().as_slice().as_ptr()
        );
        assert_eq!(a.iterate().as_slice().as_ptr(), x.as_slice().as_ptr());
        assert!(a.col_ptr().as_slice().iter().copied().eq(0..=N));
        assert!(a.row_idx().as_slice().iter().copied().eq(0..N));
        assert_eq!(r.lengths, [N, N, N, N, N, 0, 0]);
        let n = u128::from(N);
        assert_eq!(
            r.requested_bytes,
            [32 * n, 32 * n, 8 * n, 8 * n, 8 * n, 0, 0]
        );
        let caps = r.actual_capacity_bytes;
        assert_eq!(&caps[5..], &[None, None]);
        let mut all_caps = 0u64;
        for (actual, requested) in caps[..5].iter().zip(r.requested_bytes) {
            let actual = actual.expect("real allocation");
            assert!(u128::from(actual) >= requested);
            all_caps += actual;
        }
        let outputs = [a.residual(), a.residual_sum_error(), a.jacobian_values()];
        assert_eq!(d.output_owner_ids, outputs.map(|o| o.owner_id()));
        for (index, o) in outputs.iter().enumerate() {
            assert_eq!(o.as_slice().len(), N as usize);
            assert_eq!(Some(o.capacity_bytes()), caps[index + 2]);
        }
        assert_ne!(d.output_owner_ids[0], d.output_owner_ids[1]);
        assert_ne!(d.output_owner_ids[0], d.output_owner_ids[2]);
        assert_ne!(d.output_owner_ids[1], d.output_owner_ids[2]);
        for owner in d.output_owner_ids {
            assert!(!sr.owner_ids.contains(&owner));
            assert!(!sr.source.source_owner_ids.contains(&owner));
            assert_ne!(owner, d.x_owner_id);
        }
        for row in 0..N {
            let i = row as usize;
            assert_eq!(a.residual().as_slice()[i], value(row) / 2.0);
            assert_eq!(a.residual_sum_error().as_slice()[i], 0.0);
            assert_eq!(
                a.jacobian_values().as_slice()[i].to_bits(),
                0.5f64.to_bits()
            );
        }
        assert_eq!(r.distinct_input_bytes, u128::from(input_bytes));
        // Initialize N+S; 272/device; check 8(N+S); publish 2N+3S.
        assert_eq!(r.work.authorized, 295 * n);
        assert_eq!(
            r.work.prepaid,
            r.work.authorized + u128::from(r.work.unused)
        );
        let after = ctx.snapshot().unwrap();
        assert_eq!(after.work_spent - before.work_spent, r.work.prepaid);
        assert_eq!(after.accepted_allocations - before.accepted_allocations, 5);
        let output_bytes = outputs.iter().map(|o| o.capacity_bytes()).sum::<u64>();
        assert_eq!(after.committed_bytes, input_bytes + output_bytes);
        assert_eq!(after.live_owners, before.live_owners + 3);
        assert_eq!(after.pending_bytes, 0);
        assert_eq!(after.live_reservations, 0);
        assert!(after.peak_resident_bytes >= input_bytes + all_caps);
        assert!(after.peak_resident_bytes <= B && after.work_spent <= W);
        println!(
            "native_mna_evaluation_diagonal nodes={N} structural_nnz={} numeric_nnz={} actual_capacity_bytes={caps:?} output_bytes={output_bytes} peak_numeric_resident_bytes={} evaluation_paid_work={} evaluation_authorized_work={}",
            d.structural_nnz,
            d.numeric_nnz,
            after.peak_resident_bytes,
            r.work.prepaid,
            r.work.authorized
        );
        drop(a);
        let released = ctx.snapshot().unwrap();
        assert_eq!(released.committed_bytes, before.committed_bytes);
        assert_eq!(released.live_owners, before.live_owners);
        drop(structure);
        // `source` only borrows these pins; the last use ended above.
        drop(x);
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
