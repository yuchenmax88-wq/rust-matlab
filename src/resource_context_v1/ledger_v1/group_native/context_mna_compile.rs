//! Dynamic native linear DC equation compiler. No parser cap, topology copy,
//! dense expansion, rank assertion or solver. Actual source pins are borrowed.
#![allow(clippy::result_large_err)]
#![allow(clippy::needless_range_loop)]
use super::super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use super::*;
use crate::physics::{
    JacobianEntries, LinearStampFaultKind, NativeMnaDevice, NativeMnaDeviceKind,
    ResidualEvaluation, Stamp, check_jacobian_stamp, native_mna_stamp, stamp_sum,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDcCompileStageV2 {
    Entry,
    Validate,
    Count,
    Emit,
    Sort,
    Fold,
    Publish,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDcCompileRoleV2 {
    Residual,
    ZeroState,
    Terms,
    Pointer,
    Rows,
    Values,
    Rhs,
}
impl NativeDcCompileRoleV2 {
    const ALL: [Self; 7] = [
        Self::Residual,
        Self::ZeroState,
        Self::Terms,
        Self::Pointer,
        Self::Rows,
        Self::Values,
        Self::Rhs,
    ];
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDcCompileOperandV2 {
    Topology,
    Parameters,
    Nodes,
    Record,
    Workspace,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDcCompileCodeV2 {
    ForeignContext,
    WrongJob,
    Shape,
    Representation,
    Kind,
    Port,
    Sense,
    NonPositiveResistance,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeDcCompileErrorV2 {
    Input {
        operand: NativeDcCompileOperandV2,
        code: NativeDcCompileCodeV2,
        index: Option<u64>,
        raw_word: Option<u64>,
        need: Option<u128>,
        cap: Option<u128>,
        work: WorkPrepayReceiptV1,
    },
    Ledger {
        stage: NativeDcCompileStageV2,
        index: Option<u64>,
        error: E,
        work: WorkPrepayReceiptV1,
    },
    Native {
        stage: NativeDcCompileStageV2,
        role: Option<NativeDcCompileRoleV2>,
        phase: Phase,
        error: E,
        requested_bytes: [u128; 7],
        actual_capacity_bytes: [Option<u64>; 7],
        work: WorkPrepayReceiptV1,
    },
    Physics {
        stage: NativeDcCompileStageV2,
        index: Option<u64>,
        message: String,
        work: WorkPrepayReceiptV1,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDcCompileReceiptV2 {
    pub nodes: u64,
    pub unknowns: u64,
    pub devices: u64,
    pub voltage_sources: u64,
    pub terms: u64,
    pub nnz: u64,
    pub source_owner_ids: [Key; 2],
    pub owner_ids: [Key; 4],
    pub lengths: [u64; 7],
    pub requested_bytes: [u128; 7],
    pub actual_capacity_bytes: [u64; 7],
    pub work: WorkPrepayReceiptV1,
}
pub struct NativeDcCompiledV2<'j> {
    pub(super) job: &'j JobBudgetV1,
    pub(super) records: &'j PinnedU64V1<'j>,
    pub(super) parameters: &'j PinnedF64V1<'j>,
    pub(super) ptr: PinnedU64V1<'j>,
    pub(super) rows: PinnedU64V1<'j>,
    pub(super) values: PinnedF64V1<'j>,
    pub(super) rhs: PinnedF64V1<'j>,
    pub(super) receipt: NativeDcCompileReceiptV2,
}
impl NativeDcCompiledV2<'_> {
    pub fn receipt(&self) -> NativeDcCompileReceiptV2 {
        self.receipt
    }
    pub fn canonical_csc(&self, cancel: &AtomicBool) -> Result<CanonicalCscViewV1<'_>, CscErrorV1> {
        self.job.validate_csc(
            CscShapeV1 {
                rows: self.receipt.unknowns,
                cols: self.receipt.unknowns,
            },
            &self.ptr,
            &self.rows,
            &self.values,
            cancel,
        )
    }
    pub fn rhs(&self) -> &PinnedF64V1<'_> {
        &self.rhs
    }
    pub fn source_records(&self) -> &PinnedU64V1<'_> {
        self.records
    }
    pub fn source_parameters(&self) -> &PinnedF64V1<'_> {
        self.parameters
    }
}
use NativeDcCompileCodeV2 as Code;
use NativeDcCompileErrorV2 as ErrV;
use NativeDcCompileOperandV2 as Op;
use NativeDcCompileStageV2 as St;
type A<T> = Result<T, ErrV>;
struct Meter<'j, 'c> {
    work: Option<WorkPrepayV1<'j, 'c>>,
    sealed: Option<WorkPrepayReceiptV1>,
    stage: St,
}
impl Meter<'_, '_> {
    fn receipt(&self) -> WorkPrepayReceiptV1 {
        self.sealed
            .unwrap_or_else(|| self.work.as_ref().expect("live prepay").receipt())
    }
    fn seal(&mut self) -> A<WorkPrepayReceiptV1> {
        let previous = self.receipt();
        let stage = self.stage;
        let out = self
            .work
            .take()
            .expect("live prepay")
            .seal()
            .map_err(|error| ErrV::Ledger {
                stage,
                index: None,
                error,
                work: previous,
            })?;
        self.sealed = Some(out);
        Ok(out)
    }
    fn ledger(&self, index: Option<u64>, error: E) -> ErrV {
        ErrV::Ledger {
            stage: self.stage,
            index,
            error,
            work: self.receipt(),
        }
    }
    fn pay(&mut self, index: Option<u64>, cost: u64) -> A<()> {
        #[cfg(test)]
        checkpoint(TestPoint::MnaBeforeAction {
            stage: self.stage,
            index,
            cost,
        });
        self.work
            .as_mut()
            .expect("live prepay")
            .charge(cost)
            .map_err(|e| self.ledger(index, e))?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaAfterAction {
            stage: self.stage,
            index,
            cost,
            authorized: self.receipt().authorized,
            prepaid: self.receipt().prepaid,
        });
        Ok(())
    }
    fn phys(&self, index: Option<u64>, message: String) -> ErrV {
        ErrV::Physics {
            stage: self.stage,
            index,
            message,
            work: self.receipt(),
        }
    }
    fn input(
        &self,
        operand: Op,
        code: Code,
        index: Option<u64>,
        raw_word: Option<u64>,
        need: Option<u128>,
        cap: Option<u128>,
    ) -> ErrV {
        ErrV::Input {
            operand,
            code,
            index,
            raw_word,
            need,
            cap,
            work: self.receipt(),
        }
    }
    fn bind(&self, operand: Op, e: SourceBindingError) -> ErrV {
        match e {
            SourceBindingError::ForeignContext => {
                self.input(operand, Code::ForeignContext, None, None, None, None)
            }
            SourceBindingError::WrongJob => {
                self.input(operand, Code::WrongJob, None, None, None, None)
            }
            SourceBindingError::Ledger(e) => self.ledger(None, e),
        }
    }
}
pub(super) trait CompileMeter {
    type Error;
    fn stage(&self) -> St;
    fn set_stage(&mut self, stage: St);
    fn phase(&self) -> Option<NativeRlcPhaseV1>;
    fn additional_needed(&self, floor: u128) -> u128;
    fn seal(&mut self) -> Result<WorkPrepayReceiptV1, Self::Error>;
    fn pay(&mut self, index: Option<u64>, cost: u64) -> Result<(), Self::Error>;
    fn phys(
        &self,
        code: NativeRlcPhysicsCodeV1,
        index: Option<u64>,
        message: String,
    ) -> Self::Error;
    fn native(
        &self,
        role: Option<usize>,
        phase: Phase,
        error: E,
        requested: [u128; 7],
        actual: [Option<u64>; 7],
    ) -> Self::Error;
}
impl CompileMeter for Meter<'_, '_> {
    type Error = ErrV;
    fn stage(&self) -> St {
        self.stage
    }
    fn set_stage(&mut self, stage: St) {
        self.stage = stage
    }
    fn phase(&self) -> Option<NativeRlcPhaseV1> {
        None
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
    fn phys(&self, _: NativeRlcPhysicsCodeV1, index: Option<u64>, message: String) -> ErrV {
        self.phys(index, message)
    }
    fn native(
        &self,
        role: Option<usize>,
        phase: Phase,
        error: E,
        requested: [u128; 7],
        actual: [Option<u64>; 7],
    ) -> ErrV {
        ErrV::Native {
            stage: self.stage,
            role: role.map(|r| NativeDcCompileRoleV2::ALL[r]),
            phase,
            error,
            requested_bytes: requested,
            actual_capacity_bytes: actual,
            work: self.receipt(),
        }
    }
}
pub(super) const RLC_COMPILE_ROLES: [NativeRlcRoleV1; 7] = [
    NativeRlcRoleV1::CompileResidual,
    NativeRlcRoleV1::CompileZero,
    NativeRlcRoleV1::CompileTerms,
    NativeRlcRoleV1::Pointer,
    NativeRlcRoleV1::Rows,
    NativeRlcRoleV1::Values,
    NativeRlcRoleV1::CompileRhs,
];
pub(super) fn rlc_compile_stage(stage: St) -> NativeRlcStageV1 {
    match stage {
        St::Entry => NativeRlcStageV1::Entry,
        St::Validate => NativeRlcStageV1::Validate,
        St::Count => NativeRlcStageV1::Count,
        St::Emit => NativeRlcStageV1::Emit,
        St::Sort => NativeRlcStageV1::Sort,
        St::Fold => NativeRlcStageV1::Fold,
        St::Publish => NativeRlcStageV1::Publish,
    }
}
pub(super) struct CompileSource<'a> {
    pub nodes: u64,
    pub unknown: u64,
    pub records: &'a [u64],
    pub parameters: &'a [f64],
    pub initials: Option<&'a [f64]>,
    pub evaluation: ResidualEvaluation<'a>,
}
impl CompileSource<'_> {
    pub(super) fn tariff(&self) -> u64 {
        if self.initials.is_none() {
            64
        } else if matches!(self.evaluation.method, crate::physics::ResidualMethod::Implicit(c) if c.is_bdf2())
        {
            192
        } else {
            128
        }
    }
}
pub(super) struct CompiledParts<'j> {
    pub ptr: PinnedU64V1<'j>,
    pub rows: PinnedU64V1<'j>,
    pub values: PinnedF64V1<'j>,
    pub rhs: PinnedF64V1<'j>,
    pub terms: u64,
    pub nnz: u64,
    pub lengths: [u64; 7],
    pub requested: [u128; 7],
    pub actual: [u64; 7],
    pub ids: [Key; 4],
    pub work: WorkPrepayReceiptV1,
}
const TABLE: [RoleSpec; 7] = [
    RoleSpec::new(NativePrimitive::MnaStamp, false),
    RoleSpec::new(NativePrimitive::F64, false),
    RoleSpec::new(NativePrimitive::MnaTerm, false),
    RoleSpec::new(NativePrimitive::U64, true),
    RoleSpec::new(NativePrimitive::U64, true),
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::F64, true),
];
struct Draft<'j> {
    phase: Option<NativeRlcPhaseV1>,
    stage: St,
    res: PhaseReservation<'j, 7>,
    lengths: [u64; 7],
    requested: [u128; 7],
    actual: [Option<u64>; 7],
    residual: Option<NativeBuffer<Stamp>>,
    zero: Option<NativeBuffer<f64>>,
    terms: Option<NativeBuffer<MnaTerm>>,
    ptr: Option<NativeBuffer<u64>>,
    rows: Option<NativeBuffer<u64>>,
    values: Option<NativeBuffer<f64>>,
    rhs: Option<NativeBuffer<f64>>,
    pp: Option<Arc<OwnerInner<u64>>>,
    rr: Option<Arc<OwnerInner<u64>>>,
    vv: Option<Arc<OwnerInner<f64>>>,
    bb: Option<Arc<OwnerInner<f64>>>,
}
impl Drop for Draft<'_> {
    fn drop(&mut self) {
        if self.res.active == 0 {
            return;
        }
        drop_shared(self.op(0), &mut self.residual, &mut None);
        drop_shared(self.op(1), &mut self.zero, &mut None);
        drop_shared(self.op(2), &mut self.terms, &mut None);
        drop_shared(self.op(3), &mut self.ptr, &mut self.pp);
        drop_shared(self.op(4), &mut self.rows, &mut self.rr);
        drop_shared(self.op(5), &mut self.values, &mut self.vv);
        drop_shared(self.op(6), &mut self.rhs, &mut self.bb);
        if self.res.release_roles(self.res.active).is_ok() {
            #[cfg(test)]
            if let Some(phase) = self.phase {
                checkpoint(TestPoint::RlcAfterRollback {
                    phase,
                    stage: rlc_compile_stage(self.stage),
                });
            } else {
                checkpoint(TestPoint::MnaAfterRollback);
            }
        }
    }
}
impl Draft<'_> {
    fn op(&self, role: usize) -> RoleOp {
        self.phase.map_or_else(
            || RoleOp::mna(role),
            |phase| {
                RoleOp::rlc(
                    phase,
                    rlc_compile_stage(self.stage),
                    RLC_COMPILE_ROLES[role],
                    role,
                )
            },
        )
    }
    fn err<M: CompileMeter>(
        &self,
        m: &M,
        role: Option<usize>,
        phase: Phase,
        error: E,
        capacity: Option<u64>,
    ) -> M::Error {
        let mut actual = self.actual;
        if let Some(r) = role
            && capacity.is_some()
        {
            actual[r] = capacity;
        }
        m.native(role, phase, error, self.requested, actual)
    }
    fn admit<const COUNT: usize, const F: usize, M: CompileMeter>(
        &mut self,
        m: &mut M,
        roles: [usize; COUNT],
        lengths: [u64; COUNT],
        floor: u128,
        cancel: &AtomicBool,
    ) -> Result<(), M::Error> {
        for (r, n) in roles.into_iter().zip(lengths) {
            self.lengths[r] = n;
            self.requested[r] = TABLE[r].bytes(n);
        }
        self.res
            .admit_stage::<COUNT, F>(roles, lengths, m.additional_needed(floor), cancel)
            .map_err(|e| self.err(m, e.role, e.phase, e.error, None))?;
        Ok(())
    }
}
fn resize_paid<T: NativeElement, M: CompileMeter>(
    m: &mut M,
    v: &mut Vec<T>,
    n: usize,
    init: T,
    reset: bool,
) -> Result<(), M::Error> {
    let mut i = 0;
    while i < n {
        let k = (n - i).min(256);
        m.pay(Some(i as u64), k as u64)?;
        if reset {
            v[i..i + k].fill(init);
        } else {
            v.resize(i + k, init);
        }
        i += k;
    }
    Ok(())
}
struct CountSink {
    n: usize,
    count: u64,
    one: Stamp,
}
impl JacobianEntries for CountSink {
    fn dimension(&self) -> usize {
        self.n
    }
    fn entry(&mut self, row: usize, col: usize) -> crate::Result<&mut Stamp> {
        if row >= self.n || col >= self.n {
            return Err("P_MNA invalid Count address".into());
        }
        self.count = self
            .count
            .checked_add(1)
            .ok_or("P_MNA term count overflow")?;
        self.one = Stamp::default();
        Ok(&mut self.one)
    }
}
struct EmitSink<'a> {
    n: usize,
    limit: u64,
    out: &'a mut Vec<MnaTerm>,
}
impl JacobianEntries for EmitSink<'_> {
    fn dimension(&self) -> usize {
        self.n
    }
    fn entry(&mut self, row: usize, col: usize) -> crate::Result<&mut Stamp> {
        let ord = self.out.len() as u64;
        if row >= self.n || col >= self.n || ord >= self.limit {
            return Err("P_MNA invalid Emit address or count".into());
        }
        self.out.push(MnaTerm {
            row: row as u64,
            col: col as u64,
            ordinal: ord,
            stamp: Stamp::default(),
        });
        Ok(&mut self.out.last_mut().expect("emitted term").stamp)
    }
}
pub(super) fn stamp_fault(kind: LinearStampFaultKind) -> NativeRlcPhysicsCodeV1 {
    match kind {
        LinearStampFaultKind::Stamp => NativeRlcPhysicsCodeV1::Stamp,
        LinearStampFaultKind::CoefficientOverflow => NativeRlcPhysicsCodeV1::CoefficientOverflow,
        LinearStampFaultKind::CoefficientErasure => NativeRlcPhysicsCodeV1::CoefficientErasure,
        LinearStampFaultKind::Derivative => NativeRlcPhysicsCodeV1::Stamp,
    }
}
pub(super) fn traverse<M: CompileMeter>(
    m: &mut M,
    src: &CompileSource<'_>,
    z: &[f64],
    residual: &mut [Stamp],
    sink: &mut impl JacobianEntries,
) -> Result<(), M::Error> {
    let nodes = src.nodes as usize;
    let mut next = nodes;
    for k in 0..src.parameters.len() {
        m.pay(Some(k as u64), src.tariff())?;
        let r = &src.records[5 * k..5 * k + 5];
        let kind = r[0];
        let column = if NativeMnaDeviceKind::from_tag(kind)
            .is_some_and(NativeMnaDeviceKind::has_branch)
            || matches!(kind, 4 | 5)
        {
            let col = next;
            next += 1;
            Some(col)
        } else {
            None
        };
        let sense =
            if NativeMnaDeviceKind::from_tag(kind).is_some_and(NativeMnaDeviceKind::has_sense) {
                [r[3] as usize, r[4] as usize]
            } else {
                [nodes, nodes]
            };
        let initial = if matches!(kind, 4 | 5) {
            src.initials.map(|v| v[k])
        } else {
            None
        };
        native_mna_stamp(
            NativeMnaDevice {
                kind,
                from: r[1] as usize,
                to: r[2] as usize,
                sense,
                measured: None,
                parameter: src.parameters[k],
                initial,
                column,
            },
            &src.evaluation,
            z,
            residual,
            sink,
            nodes,
        )
        .map_err(|e| {
            let code = if src.initials.is_none() {
                NativeRlcPhysicsCodeV1::Stamp
            } else if e.kind == LinearStampFaultKind::Derivative && m.stage() == St::Entry {
                NativeRlcPhysicsCodeV1::RhsDerivative
            } else {
                stamp_fault(e.kind)
            };
            m.phys(code, Some(k as u64), e.message)
        })?;
    }
    if next != src.unknown as usize {
        return Err(m.phys(
            NativeRlcPhysicsCodeV1::Invariant,
            None,
            "P_MNA branch count mismatch".into(),
        ));
    }
    Ok(())
}
pub(super) fn resize_residual<M: CompileMeter>(
    m: &mut M,
    r: &mut Vec<Stamp>,
    src: &CompileSource<'_>,
    reset: bool,
) -> Result<(), M::Error> {
    let n = src.unknown as usize;
    let p = src.nodes as usize;
    let mut i = 0;
    while i < n {
        let k = (n - i).min(256);
        m.pay(Some(i as u64), k as u64)?;
        for row in i..i + k {
            let stamp = Stamp::native_residual(src.evaluation.is_implicit() && row < p);
            if reset {
                r[row] = stamp;
            } else {
                r.push(stamp);
            }
        }
        i += k;
    }
    Ok(())
}
fn key(t: &MnaTerm) -> (u64, u64, u64) {
    (t.col, t.row, t.ordinal)
}
fn sift_paid<T, K: Ord, E>(
    a: &mut [T],
    mut root: usize,
    key: impl Fn(&T) -> K + Copy,
    pay: &mut impl FnMut(u64) -> Result<(), E>,
) -> Result<(), E> {
    loop {
        pay(root as u64)?;
        let Some(left) = root
            .checked_mul(2)
            .and_then(|x| x.checked_add(1))
            .filter(|&x| x < a.len())
        else {
            return Ok(());
        };
        let mut larger = left;
        if left + 1 < a.len() && key(&a[left]) < key(&a[left + 1]) {
            larger = left + 1;
        }
        if key(&a[root]) >= key(&a[larger]) {
            return Ok(());
        }
        a.swap(root, larger);
        root = larger;
    }
}
pub(super) fn sort_paid<T, K: Ord, E>(
    a: &mut [T],
    key: impl Fn(&T) -> K + Copy,
    mut pay: impl FnMut(u64) -> Result<(), E>,
) -> Result<(), E> {
    for root in (0..a.len() / 2).rev() {
        sift_paid(a, root, key, &mut pay)?;
    }
    for end in (1..a.len()).rev() {
        pay(end as u64)?;
        a.swap(0, end);
        sift_paid(&mut a[..end], 0, key, &mut pay)?;
    }
    Ok(())
}
fn sort<M: CompileMeter>(m: &mut M, a: &mut [MnaTerm]) -> Result<(), M::Error> {
    sort_paid(a, key, |index| m.pay(Some(index), 1))
}
fn fold<M: CompileMeter>(m: &mut M, a: &mut Vec<MnaTerm>, tol: f64) -> Result<usize, M::Error> {
    let mut write = 0;
    let mut current: Option<MnaTerm> = None;
    let flush =
        |m: &M, term: MnaTerm, a: &mut Vec<MnaTerm>, write: &mut usize| -> Result<(), M::Error> {
            check_jacobian_stamp(&term.stamp, tol).map_err(|e| {
                m.phys(
                    NativeRlcPhysicsCodeV1::AssemblyUncertainty,
                    Some(term.ordinal),
                    e,
                )
            })?;
            if term.stamp.value != 0. {
                a[*write] = term;
                *write += 1;
            }
            Ok(())
        };
    for read in 0..a.len() {
        m.pay(Some(read as u64), 1)?;
        let t = a[read];
        if let Some(ref mut c) = current
            && c.row == t.row
            && c.col == t.col
        {
            stamp_sum(&mut c.stamp, t.stamp.value, "unified native Jacobian fold").map_err(
                |e| {
                    m.phys(
                        NativeRlcPhysicsCodeV1::AssemblyUncertainty,
                        Some(t.ordinal),
                        e,
                    )
                },
            )?;
        } else {
            if let Some(c) = current.take() {
                flush(m, c, a, &mut write)?;
            }
            current = Some(t);
        }
    }
    if let Some(c) = current {
        m.pay(None, 1)?;
        flush(m, c, a, &mut write)?;
    }
    a.truncate(write);
    Ok(write)
}
#[derive(Clone, Copy)]
pub(super) struct StaticSourceIssue {
    pub operand: Op,
    pub code: Code,
    pub field: Option<u8>,
    pub raw_word: Option<u64>,
    pub need: Option<u128>,
    pub cap: Option<u128>,
}
impl StaticSourceIssue {
    fn dc(self, m: &Meter<'_, '_>, idx: Option<u64>) -> ErrV {
        m.input(
            self.operand,
            self.code,
            idx,
            self.raw_word,
            self.need,
            self.cap,
        )
    }
}
pub(super) fn static_shape(
    nodes: u64,
    records: usize,
    parameters: usize,
) -> Result<(), StaticSourceIssue> {
    let shape = |operand, need, cap| StaticSourceIssue {
        operand,
        code: Code::Shape,
        field: None,
        raw_word: None,
        need: Some(need),
        cap: Some(cap),
    };
    if nodes == 0 {
        return Err(shape(Op::Nodes, 1, 0));
    }
    if parameters == 0 {
        return Err(shape(Op::Parameters, 1, 0));
    }
    let expected = 5 * parameters as u128;
    if records as u128 != expected {
        return Err(shape(Op::Topology, expected, records as u128));
    }
    Ok(())
}
pub(super) fn static_topology(
    nodes: u64,
    r: &[u64],
    linear_only: bool,
) -> Result<NativeMnaDeviceKind, StaticSourceIssue> {
    static_topology_profile::<false>(nodes, r, linear_only)
}

// Legacy raw and V1 source bindings retain the historical catalog. The
// V2 binding and genuine authenticated native physical path share this
// exact validation, adding only the direct passive conductance kind.
pub(super) fn static_topology_profile<const ALLOW_G: bool>(
    nodes: u64,
    r: &[u64],
    linear_only: bool,
) -> Result<NativeMnaDeviceKind, StaticSourceIssue> {
    let issue = |operand, code, field, word, need, cap| StaticSourceIssue {
        operand,
        code,
        field,
        raw_word: Some(word),
        need,
        cap,
    };
    let rec = |code, field, word, need, cap| issue(Op::Record, code, Some(field), word, need, cap);
    let kind = NativeMnaDeviceKind::from_tag(r[0])
        .filter(|&k| ALLOW_G || k != NativeMnaDeviceKind::Conductance)
        .filter(|k| {
            !linear_only
                || (!k.is_storage()
                    && !matches!(
                        k,
                        NativeMnaDeviceKind::Diode
                            | NativeMnaDeviceKind::Vcvs
                            | NativeMnaDeviceKind::Cccs
                            | NativeMnaDeviceKind::Ccvs
                    ))
        })
        .ok_or_else(|| rec(Code::Kind, 0, r[0], None, None))?;
    for field in [1u8, 2] {
        let port = r[field as usize];
        if port > nodes {
            return Err(rec(
                Code::Port,
                field,
                port,
                Some(port as u128),
                Some(nodes as u128),
            ));
        }
    }
    if r[1] == r[2] {
        return Err(rec(Code::Port, 2, r[1], None, None));
    }
    if kind.has_sense() {
        for field in [3u8, 4] {
            let port = r[field as usize];
            if port > nodes {
                return Err(rec(
                    Code::Sense,
                    field,
                    port,
                    Some(port as u128),
                    Some(nodes as u128),
                ));
            }
        }
        if r[3] == r[4] {
            return Err(rec(Code::Sense, 4, r[3], None, None));
        }
    } else if kind.has_branch_sense() {
        // The whole authenticated source determines whether r[3] is a real
        // branch ordinal; the sentinel is validatable on this record alone.
        if r[4] != u64::MAX {
            return Err(rec(Code::Sense, 4, r[4], None, None));
        }
    } else {
        for field in [3u8, 4] {
            let port = r[field as usize];
            if port != u64::MAX {
                return Err(rec(Code::Sense, field, port, None, None));
            }
        }
    }
    Ok(kind)
}
pub(super) fn static_record(
    nodes: u64,
    r: &[u64],
    parameter: f64,
) -> Result<NativeMnaDeviceKind, StaticSourceIssue> {
    let kind = static_topology(nodes, r, true)?;
    if kind == NativeMnaDeviceKind::Resistor && parameter <= 0. {
        return Err(StaticSourceIssue {
            operand: Op::Parameters,
            code: Code::NonPositiveResistance,
            field: None,
            raw_word: Some(parameter.to_bits()),
            need: None,
            cap: None,
        });
    }
    Ok(kind)
}
impl JobBudgetV1 {
    pub fn compile_linear_dc_v2<'j>(
        &'j self,
        nodes: u64,
        records: &'j PinnedU64V1<'j>,
        parameters: &'j PinnedF64V1<'j>,
        cancel: &AtomicBool,
    ) -> A<NativeDcCompiledV2<'j>> {
        let mut m = Meter {
            work: Some(WorkPrepayV1::new(self, cancel)),
            sealed: None,
            stage: St::Entry,
        };
        let mut s = self.ctx.admission(cancel).map_err(|e| m.ledger(None, e))?;
        s.job(self.key).map_err(|e| m.ledger(None, e))?;
        let rec = self
            .bind_source(&mut s, records.job, records.key, &records.owner.inner)
            .map_err(|e| m.bind(Op::Topology, e))?;
        let par = self
            .bind_source(
                &mut s,
                parameters.job,
                parameters.key,
                &parameters.owner.inner,
            )
            .map_err(|e| m.bind(Op::Parameters, e))?;
        drop(s);
        m.stage = St::Validate;
        static_shape(nodes, rec.len(), par.len()).map_err(|issue| issue.dc(&m, None))?;
        let devices = par.len() as u64;
        let mut vs = 0u64;
        for k in 0..par.len() {
            m.pay(Some(k as u64), 16)?;
            let kind = static_record(nodes, &rec[5 * k..5 * k + 5], par[k])
                .map_err(|issue| issue.dc(&m, Some(k as u64)))?;
            if kind.has_branch() {
                vs += 1;
            }
        }
        let repr = || m.input(Op::Workspace, Code::Representation, None, None, None, None);
        let unknown = nodes.checked_add(vs).ok_or_else(repr)?;
        let ptr_len = unknown.checked_add(1).ok_or_else(repr)?;
        let n = usize::try_from(unknown).map_err(|_| repr())?;
        let _ = (ptr_len, n);
        let parts = assemble_linear_mna(
            self,
            &mut m,
            &CompileSource {
                nodes,
                unknown,
                records: rec,
                parameters: par,
                initials: None,
                evaluation: ResidualEvaluation::native_static(),
            },
            cancel,
        )?;
        let receipt = NativeDcCompileReceiptV2 {
            nodes,
            unknowns: unknown,
            devices,
            voltage_sources: vs,
            terms: parts.terms,
            nnz: parts.nnz,
            source_owner_ids: [records.owner_id(), parameters.owner_id()],
            owner_ids: parts.ids,
            lengths: parts.lengths,
            requested_bytes: parts.requested,
            actual_capacity_bytes: parts.actual,
            work: parts.work,
        };
        Ok(NativeDcCompiledV2 {
            job: self,
            records,
            parameters,
            ptr: parts.ptr,
            rows: parts.rows,
            values: parts.values,
            rhs: parts.rhs,
            receipt,
        })
    }
}
pub(super) fn assemble_linear_mna<'j, M: CompileMeter>(
    job: &'j JobBudgetV1,
    m: &mut M,
    src: &CompileSource<'_>,
    cancel: &AtomicBool,
) -> Result<CompiledParts<'j>, M::Error> {
    let unknown = src.unknown;
    let n = unknown as usize;
    let ptr_len = unknown + 1;
    let devices = src.parameters.len() as u64;
    let tariff = src.tariff() as u128;
    // Every role is checked again on its actual admission before allocation.
    let mut d = Draft {
        phase: m.phase(),
        stage: m.stage(),
        res: PhaseReservation::new(job, &TABLE),
        lengths: [0; 7],
        requested: [0; 7],
        actual: [None; 7],
        residual: None,
        zero: None,
        terms: None,
        ptr: None,
        rows: None,
        values: None,
        rhs: None,
        pp: None,
        rr: None,
        vv: None,
        bb: None,
    };
    macro_rules! alloc {
        ($r:literal,$f:ident) => {{
            let (_, cap) = allocate_shared(&d.res, d.op($r), &mut d.$f, cancel)
                .map_err(|e| d.err(m, Some($r), e.phase, e.error, e.actual))?;
            d.actual[$r] = Some(cap);
        }};
    }
    m.set_stage(St::Count);
    d.stage = St::Count;
    d.admit::<2, 0, M>(
        m,
        [0, 1],
        [unknown, unknown],
        2 * unknown as u128 + tariff * devices as u128,
        cancel,
    )?;
    alloc!(0, residual);
    alloc!(1, zero);
    let residual = d.residual.as_mut().unwrap().get_mut();
    let zero = d.zero.as_mut().unwrap().get_mut();
    resize_residual(m, residual, src, false)?;
    resize_paid(m, zero, n, 0., false)?;
    let mut count = CountSink {
        n,
        count: 0,
        one: Stamp::default(),
    };
    traverse(m, src, zero, residual, &mut count)?;
    let terms = count.count;
    m.set_stage(St::Emit);
    d.stage = St::Emit;
    d.admit::<1, 0, M>(
        m,
        [2],
        [terms],
        unknown as u128 + tariff * devices as u128,
        cancel,
    )?;
    alloc!(2, terms);
    let residual = d.residual.as_mut().unwrap().get_mut();
    let zero = d.zero.as_mut().unwrap().get_mut();
    let a = d.terms.as_mut().unwrap().get_mut();
    resize_residual(m, residual, src, true)?;
    traverse(
        m,
        src,
        zero,
        residual,
        &mut EmitSink {
            n,
            limit: terms,
            out: a,
        },
    )?;
    if a.len() as u64 != terms {
        return Err(m.phys(
            NativeRlcPhysicsCodeV1::Invariant,
            None,
            "P_MNA Count/Emit mismatch".into(),
        ));
    }
    m.set_stage(St::Sort);
    d.stage = St::Sort;
    sort(m, a)?;
    m.set_stage(St::Fold);
    d.stage = St::Fold;
    // Fixed relative bound on accumulated rounding of already-rounded
    // stamps. Never relax uncertainty merely because topology is large.
    let tol = 64. * f64::EPSILON;
    let nnz = fold(m, a, tol)? as u64;
    for i in 0..n {
        m.pay(Some(i as u64), 1)?;
        residual[i].finalize_residual().map_err(|e| {
            m.phys(
                NativeRlcPhysicsCodeV1::AssemblyUncertainty,
                Some(i as u64),
                e,
            )
        })?;
        if residual[i].error > tol * residual[i].value.abs() {
            return Err(m.phys(
                NativeRlcPhysicsCodeV1::AssemblyUncertainty,
                Some(i as u64),
                "P_NUMERIC unresolved cancellation assembling unified equation".into(),
            ));
        }
    }
    // Zero state is no longer live before final group admission.
    {
        let op = d.op(1);
        release_scratch_shared(&mut d.res, op, &mut d.zero, d.actual[1], cancel)
            .map_err(|e| d.err(m, Some(1), e.phase, e.error, e.actual))?;
    }
    m.set_stage(St::Publish);
    d.stage = St::Publish;
    d.admit::<4, 4, M>(
        m,
        [3, 4, 5, 6],
        [ptr_len, nnz, nnz, unknown],
        ptr_len as u128 + nnz as u128 + unknown as u128,
        cancel,
    )?;
    alloc!(3, ptr);
    alloc!(4, rows);
    alloc!(5, values);
    alloc!(6, rhs);
    let ptr = d.ptr.as_mut().unwrap().get_mut();
    let rows = d.rows.as_mut().unwrap().get_mut();
    let values = d.values.as_mut().unwrap().get_mut();
    let rhs = d.rhs.as_mut().unwrap().get_mut();
    let a = d.terms.as_mut().unwrap().get_mut();
    let residual = d.residual.as_mut().unwrap().get_mut();
    m.pay(Some(0), 1)?;
    ptr.push(0);
    let mut cursor = 0;
    for col in 0..unknown {
        m.pay(Some(col + 1), 1)?;
        while cursor < a.len() && a[cursor].col == col {
            m.pay(Some(cursor as u64), 1)?;
            rows.push(a[cursor].row);
            values.push(a[cursor].stamp.value);
            cursor += 1;
        }
        ptr.push(cursor as u64);
    }
    for i in 0..n {
        m.pay(Some(i as u64), 1)?;
        rhs.push(-residual[i].value);
    }
    if cursor as u64 != nnz {
        return Err(m.phys(
            NativeRlcPhysicsCodeV1::Invariant,
            None,
            "P_MNA publication term cursor mismatch".into(),
        ));
    }
    let work = m.seal()?;
    macro_rules! release {
        ($r:literal,$f:ident) => {{
            let op = d.op($r);
            release_scratch_shared(&mut d.res, op, &mut d.$f, d.actual[$r], cancel)
                .map_err(|e| d.err(m, Some($r), e.phase, e.error, e.actual))?;
        }};
    }
    release!(0, residual);
    release!(2, terms);
    macro_rules! prepare {
        ($r:literal,$f:ident,$p:ident) => {
            prepare_shared(&d.res, d.op($r), &mut d.$f, &mut d.$p, d.actual[$r], cancel)
                .map_err(|e| d.err(m, Some($r), e.phase, e.error, e.actual))?;
        };
    }
    prepare!(3, ptr, pp);
    prepare!(4, rows, rr);
    prepare!(5, values, vv);
    prepare!(6, rhs, bb);
    let pp = Arc::get_mut(d.pp.as_mut().unwrap()).unwrap();
    let rr = Arc::get_mut(d.rr.as_mut().unwrap()).unwrap();
    let vv = Arc::get_mut(d.vv.as_mut().unwrap()).unwrap();
    let bb = Arc::get_mut(d.bb.as_mut().unwrap()).unwrap();
    let ids = [pp.id, rr.id, vv.id, bb.id];
    #[cfg(test)]
    if let Some(phase) = m.phase() {
        checkpoint(TestPoint::RlcBeforeInternalCommit {
            phase,
            group: NativeRlcCommitGroupV1::Compile,
        });
    } else {
        checkpoint(TestPoint::MnaBeforeCommit);
    }
    let members = [
        PendingCommitMember::from_unique(3, pp),
        PendingCommitMember::from_unique(4, rr),
        PendingCommitMember::from_unique(5, vv),
        PendingCommitMember::from_unique(6, bb),
    ];
    let keys = d
        .res
        .commit_set(members, cancel)
        .map_err(|e| d.err(m, None, Phase::Commit, e, None))?;
    #[cfg(test)]
    if let Some(phase) = m.phase() {
        checkpoint(TestPoint::RlcAfterInternalCommit {
            phase,
            group: NativeRlcCommitGroupV1::Compile,
        });
    } else {
        checkpoint(TestPoint::MnaAfterCommit);
    }
    Ok(CompiledParts {
        terms,
        nnz,
        lengths: d.lengths,
        requested: d.requested,
        actual: d.actual.map(|x| x.unwrap()),
        ids,
        work,
        ptr: PinnedU64V1 {
            job,
            key: keys[0],
            owner: TrackedU64V1 {
                inner: d.pp.take().unwrap(),
            },
        },
        rows: PinnedU64V1 {
            job,
            key: keys[1],
            owner: TrackedU64V1 {
                inner: d.rr.take().unwrap(),
            },
        },
        values: PinnedF64V1 {
            job,
            key: keys[2],
            owner: TrackedF64V1 {
                inner: d.vv.take().unwrap(),
            },
        },
        rhs: PinnedF64V1 {
            job,
            key: keys[3],
            owner: TrackedF64V1 {
                inner: d.bb.take().unwrap(),
            },
        },
    })
}
// Like D1, separate actual allocation/assembly and final internal commit
// metadata. The public RLC receipt mapping is constructed only after Draft
// returns, so must not be added to the simultaneous commit/admission roles.
const RLC_COMPILE_COMMON: usize = size_of::<ContextInner>()
    + size_of::<Draft>()
    + size_of::<super::context_rlc::Meter>()
    + size_of::<NativeRlcErrorV1>()
    + size_of::<CompileSource>()
    + size_of::<ResidualEvaluation>()
    + size_of::<NativeRlcSourceReceiptV1>();
const RLC_COMPILE_ADMIT: usize = RLC_COMPILE_COMMON
    + size_of::<NativeMnaDevice>()
    + size_of::<[MnaTerm; 4]>()
    + size_of::<RoleFailure>()
    + size_of::<StageFailure>()
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 4 * size_of::<ReservationEntry>()
    + 4 * size_of::<OwnerEntry>()
    + 4 * size_of::<PinEntry>()
    + size_of::<OwnerInner<u64>>()
    + size_of::<OwnerInner<f64>>()
    + size_of::<NativeBuffer<MnaTerm>>()
    + size_of::<NativeBuffer<Stamp>>()
    + size_of::<[Key; 7]>()
    + size_of::<[usize; 64]>();
const RLC_COMPILE_COMMIT: usize = RLC_COMPILE_COMMON
    + 4 * size_of::<PendingCommitMember>()
    + 4 * size_of::<CommitKeyRecord>()
    + 4 * size_of::<RoleRecord>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 4 * size_of::<ReservationEntry>()
    + 4 * size_of::<OwnerEntry>()
    + 4 * size_of::<PinEntry>()
    + size_of::<CompiledParts>()
    + size_of::<[Key; 7]>()
    + size_of::<[usize; 32]>();
const RLC_COMPILE_MAP: usize = size_of::<ContextInner>()
    + size_of::<super::context_rlc::Meter>()
    + size_of::<NativeRlcErrorV1>()
    + size_of::<NativeRlcSourceReceiptV1>()
    + size_of::<CompiledParts>()
    + size_of::<NativeRlcCompileReceiptV1>()
    + 2 * size_of::<PinnedU64V1>()
    + 2 * size_of::<PinnedF64V1>()
    + size_of::<[usize; 32]>();
pub(super) const RLC_COMPILE_METADATA_BYTES_V1: usize = {
    let a = if RLC_COMPILE_ADMIT > RLC_COMPILE_COMMIT {
        RLC_COMPILE_ADMIT
    } else {
        RLC_COMPILE_COMMIT
    };
    if a > RLC_COMPILE_MAP {
        a
    } else {
        RLC_COMPILE_MAP
    }
};
pub const MNA_COMPILE_METADATA_ROLES_V2: [usize; 3] = [
    size_of::<ContextInner>()
        + size_of::<Meter>()
        + size_of::<NativeDcCompileErrorV2>()
        + size_of::<JobBudgetV1>()
        + size_of::<PinnedU64V1>()
        + size_of::<PinnedF64V1>()
        + size_of::<JobEntry>()
        + 2 * size_of::<PinEntry>()
        + 2 * size_of::<OwnerEntry>()
        + size_of::<[usize; 32]>(),
    size_of::<ContextInner>()
        + size_of::<Draft>()
        + size_of::<Meter>()
        + size_of::<NativeDcCompileErrorV2>()
        + size_of::<CompileSource>()
        + size_of::<NativeMnaDevice>()
        + size_of::<[MnaTerm; 4]>()
        + size_of::<RoleFailure>()
        + size_of::<StageFailure>()
        + 2 * size_of::<ResolvedResourcePolicyV1>()
        + 2 * size_of::<JobEntry>()
        + 4 * size_of::<ReservationEntry>()
        + 4 * size_of::<OwnerEntry>()
        + 4 * size_of::<PinEntry>()
        + size_of::<OwnerInner<u64>>()
        + size_of::<OwnerInner<f64>>()
        + size_of::<NativeBuffer<MnaTerm>>()
        + size_of::<NativeBuffer<Stamp>>()
        + size_of::<[Key; 7]>()
        + size_of::<[usize; 64]>(),
    size_of::<ContextInner>()
        + size_of::<Draft>()
        + size_of::<NativeDcCompiledV2>()
        + size_of::<NativeDcCompileErrorV2>()
        + size_of::<CompileSource>()
        + 4 * size_of::<PendingCommitMember>()
        + 4 * size_of::<CommitKeyRecord>()
        + 4 * size_of::<RoleRecord>()
        + size_of::<ResolvedResourcePolicyV1>()
        + 2 * size_of::<JobEntry>()
        + 4 * size_of::<ReservationEntry>()
        + 4 * size_of::<OwnerEntry>()
        + 4 * size_of::<PinEntry>()
        + size_of::<NativeDcCompileReceiptV2>()
        + size_of::<Meter>()
        + size_of::<[usize; 32]>(),
];
const _: () = {
    let r = MNA_COMPILE_METADATA_ROLES_V2;
    assert!(
        r[0] <= SHELL_BYTES as usize
            && r[1] <= SHELL_BYTES as usize
            && r[2] <= SHELL_BYTES as usize
    );
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mna_actual_sort_cancel_and_atomic_four_owner_pointer_commit() {
        let cancel = Arc::new(AtomicBool::new(false));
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
        let x = u64::MAX;
        let (r, _) = j
            .import_u64(
                &[
                    0, 0, 2, x, x, 0, 1, 2, x, x, 0, 0, 1, x, x, 1, 0, 2, x, x, 3, 1, 2, 0, 2,
                ],
                &cancel,
            )
            .unwrap();
        let (p, _) = j.import_f64(&[1., 2., 3., 1., 0.25], &cancel).unwrap();
        let before = ctx.snapshot().unwrap();
        let c = Arc::clone(&cancel);
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |e| {
                if matches!(
                    e,
                    TestPoint::MnaAfterAction {
                        stage: St::Sort,
                        ..
                    }
                ) {
                    c.store(true, Ordering::Release);
                }
            }))
        });
        let e = j.compile_linear_dc_v2(2, &r, &p, &cancel).err().unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        cancel.store(false, Ordering::Release);
        assert!(matches!(e,ErrV::Ledger{stage:St::Sort,error,..} if error.code==C::Cancelled));
        let after = ctx.snapshot().unwrap();
        assert_eq!(after.committed_bytes, before.committed_bytes);
        assert_eq!(after.pending_bytes, 0);
        assert_eq!(after.accepted_allocations, before.accepted_allocations + 3);
        let ptrs = Arc::new(std::sync::Mutex::new([0_usize; 4]));
        let pp = Arc::clone(&ptrs);
        let c = Arc::clone(&cancel);
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |e| match e {
                TestPoint::MnaAfterNative { role, ptr, .. } if role >= 3 => {
                    pp.lock().unwrap()[role - 3] = ptr
                }
                TestPoint::MnaAfterCommit => c.store(true, Ordering::Release),
                _ => {}
            }))
        });
        let a = j.compile_linear_dc_v2(2, &r, &p, &cancel).unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert!(cancel.load(Ordering::Acquire));
        cancel.store(false, Ordering::Release);
        let view = a.canonical_csc(&cancel).unwrap();
        assert_eq!(
            *ptrs.lock().unwrap(),
            [
                view.col_ptr().as_ptr() as usize,
                view.row_idx().as_ptr() as usize,
                view.values().as_ptr() as usize,
                a.rhs().as_slice().as_ptr() as usize
            ]
        );
        drop(a);
        assert_eq!(
            ctx.snapshot().unwrap().committed_bytes,
            before.committed_bytes
        );
        assert_eq!(ctx.snapshot().unwrap().pending_bytes, 0);
    }
}

#[cfg(test)]
#[path = "d1_resource_r.rs"]
mod resource_r;
