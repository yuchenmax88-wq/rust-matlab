//! Active voltage-dependency diagnostic for actual authenticated native MNA.
//! A floating gauge witness is not a general rank proof.
#![allow(clippy::result_large_err)]
use super::super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use super::context_mna_drive::{
    DriveCursorLane, DriveLane, DrivenCursor, DrivenSeal, UndrivenSeal,
};
use super::context_mna_solve::{PaidRankMeter, find, union};
use super::context_mna_structure::NativeMnaEvaluationView;
use super::*;
use crate::physics::NativeMnaDeviceKind;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaVoltageGaugeStageV1 {
    Entry,
    Bind,
    Validate,
    Metadata,
    Admit,
    Allocate,
    Initialize,
    Device,
    Drive,
    Union,
    Ground,
    Verify,
    ScratchRelease,
    Seal,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaVoltageGaugeRoleV1 {
    Parent,
    Rank,
}
impl NativeMnaVoltageGaugeRoleV1 {
    const ALL: [Self; 2] = [Self::Parent, Self::Rank];
    fn index(self) -> usize {
        self as usize
    }
    fn op(self) -> RoleOp {
        RoleOp::mna_voltage_gauge(self, self.index())
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeMnaVoltageGaugeSiteV1 {
    pub record: Option<u64>,
    pub node: Option<u64>,
    pub index: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaVoltageGaugeOutcomeV1 {
    Referenced {
        ground_root: u64,
    },
    Floating {
        node: u64,
        component_root: u64,
        ground_root: u64,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaVoltageGaugeReceiptV1 {
    pub descriptor: NativeMnaEvaluationDescriptorV1,
    pub outcome: NativeMnaVoltageGaugeOutcomeV1,
    pub records_scanned: u64,
    pub open_devices: u64,
    pub constraint_edges: u64,
    pub merged_edges: u64,
    pub checked_nodes: u64,
    pub requested_bytes: [u128; 2],
    pub actual_capacity_bytes: [Option<u64>; 2],
    pub work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaVoltageGaugeCauseV1 {
    AuthenticationInput {
        operand: NativeMnaCorrectionOperandV1,
        code: NativeMnaCorrectionCodeV1,
        index: Option<u64>,
        raw_word: Option<u64>,
        need: Option<u128>,
        cap: Option<u128>,
    },
    Ledger {
        error: ResourceLedgerErrorV1,
    },
    Native {
        role: Option<NativeMnaVoltageGaugeRoleV1>,
        phase: GroupPhaseV1,
        error: ResourceLedgerErrorV1,
    },
    Representation,
    Invariant,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaVoltageGaugeErrorV1 {
    pub stage: NativeMnaVoltageGaugeStageV1,
    pub site: NativeMnaVoltageGaugeSiteV1,
    pub cause: NativeMnaVoltageGaugeCauseV1,
    pub records_scanned: u64,
    pub open_devices: u64,
    pub constraint_edges: u64,
    pub merged_edges: u64,
    pub checked_nodes: u64,
    pub requested_bytes: [u128; 2],
    pub actual_capacity_bytes: [Option<u64>; 2],
    pub work: WorkPrepayReceiptV1,
}
use NativeMnaVoltageGaugeCauseV1 as Cause;
use NativeMnaVoltageGaugeErrorV1 as Error;
use NativeMnaVoltageGaugeOutcomeV1 as Outcome;
use NativeMnaVoltageGaugeReceiptV1 as Receipt;
use NativeMnaVoltageGaugeRoleV1 as Role;
use NativeMnaVoltageGaugeSiteV1 as Site;
use NativeMnaVoltageGaugeStageV1 as St;
type A<T> = Result<T, Error>;
#[derive(Clone, Copy, Default)]
struct Progress {
    records_scanned: u64,
    open_devices: u64,
    constraint_edges: u64,
    merged_edges: u64,
    checked_nodes: u64,
    requested: [u128; 2],
    actual: [Option<u64>; 2],
}
impl Progress {
    fn fail(self, stage: St, site: Site, cause: Cause, work: WorkPrepayReceiptV1) -> Error {
        Error {
            stage,
            site,
            cause,
            records_scanned: self.records_scanned,
            open_devices: self.open_devices,
            constraint_edges: self.constraint_edges,
            merged_edges: self.merged_edges,
            checked_nodes: self.checked_nodes,
            requested_bytes: self.requested,
            actual_capacity_bytes: self.actual,
            work,
        }
    }
    fn initial(self, stage: St, cause: Cause) -> Error {
        self.fail(
            stage,
            Site::default(),
            cause,
            WorkPrepayReceiptV1::default(),
        )
    }
    fn native(
        mut self,
        stage: St,
        role: Option<Role>,
        phase: Phase,
        error: E,
        actual: Option<u64>,
        work: WorkPrepayReceiptV1,
    ) -> Error {
        if let (Some(r), Some(cap)) = (role, actual) {
            self.actual[r.index()] = Some(cap);
        }
        self.fail(
            stage,
            Site::default(),
            Cause::Native { role, phase, error },
            work,
        )
    }
}
struct Meter<'j, 'c> {
    work: WorkPrepayV1<'j, 'c>,
    cancel: &'c AtomicBool,
    progress: Progress,
    rank_stage: St,
    rank_record: Option<u64>,
}
impl Meter<'_, '_> {
    fn receipt(&self) -> WorkPrepayReceiptV1 {
        self.work.receipt()
    }
    fn fail(&self, stage: St, site: Site, cause: Cause) -> Error {
        self.progress.fail(stage, site, cause, self.receipt())
    }
    fn inv(&self, stage: St, site: Site) -> Error {
        self.fail(stage, site, Cause::Invariant)
    }
    fn check(&self, stage: St, site: Site) -> A<()> {
        check_cancel(self.cancel).map_err(|error| self.fail(stage, site, Cause::Ledger { error }))
    }
    fn pay(&mut self, stage: St, site: Site, cost: u64) -> A<()> {
        #[cfg(test)]
        checkpoint(TestPoint::NativeMnaVoltageGaugeBeforeAction { stage, site, cost });
        self.work
            .charge(cost)
            .map_err(|error| self.fail(stage, site, Cause::Ledger { error }))?;
        #[cfg(test)]
        checkpoint(TestPoint::NativeMnaVoltageGaugeAfterAction {
            stage,
            site,
            cost,
            work: self.receipt(),
        });
        self.check(stage, site)
    }
    fn native(
        &self,
        stage: St,
        role: Option<Role>,
        phase: Phase,
        error: E,
        actual: Option<u64>,
    ) -> Error {
        self.progress
            .native(stage, role, phase, error, actual, self.receipt())
    }
}
impl PaidRankMeter for Meter<'_, '_> {
    type Error = Error;
    fn pay(&mut self, index: Option<u64>, cost: u64) -> A<()> {
        self.pay(
            self.rank_stage,
            Site {
                record: self.rank_record,
                node: index,
                index: None,
            },
            cost,
        )
    }
}
fn authenticate<D: DriveLane>(
    job: &JobBudgetV1,
    view: NativeMnaEvaluationView<'_, '_, D>,
    cancel: &AtomicBool,
) -> A<NativeMnaEvaluationDescriptorV1> {
    let p = Progress::default();
    let guard = job
        .ctx
        .admission(cancel)
        .map_err(|error| p.initial(St::Entry, Cause::Ledger { error }))?;
    guard
        .job(job.key)
        .map_err(|error| p.initial(St::Entry, Cause::Ledger { error }))?;
    job.authenticate_mna_evaluation(view, guard).map_err(|e| {
        use NativeMnaCorrectionCauseV1 as C;
        use NativeMnaCorrectionStageV1 as S;
        let stage = match e.stage {
            S::Entry => St::Entry,
            S::Bind => St::Bind,
            _ => St::Validate,
        };
        let cause = match e.cause {
            C::Input {
                operand,
                code,
                index,
                raw_word,
                need,
                cap,
            } => Cause::AuthenticationInput {
                operand,
                code,
                index,
                raw_word,
                need,
                cap,
            },
            C::Ledger { error, .. } => Cause::Ledger { error },
            _ => Cause::Invariant,
        };
        p.initial(stage, cause)
    })
}
const TABLE: [RoleSpec; 2] = [
    RoleSpec::new(NativePrimitive::U64, false),
    RoleSpec::new(NativePrimitive::U8, false),
];
struct Draft<'j> {
    res: PhaseReservation<'j, 2>,
    parent: Option<NativeBuffer<u64>>,
    rank: Option<NativeBuffer<u8>>,
}
impl<'j> Draft<'j> {
    fn new(job: &'j JobBudgetV1) -> Self {
        Self {
            res: PhaseReservation::new(job, &TABLE),
            parent: None,
            rank: None,
        }
    }
    fn admit(&mut self, m: &mut Meter<'_, '_>, n: u64) -> A<()> {
        let floor = 2 * u128::from(n);
        m.work
            .barrier(floor)
            .map_err(|error| m.fail(St::Admit, Site::default(), Cause::Ledger { error }))?;
        self.res
            .admit_stage::<2, 0>([0, 1], [n, n], m.work.additional_needed(floor), m.cancel)
            .map_err(|e| {
                m.native(
                    St::Admit,
                    e.role.map(|r| Role::ALL[r]),
                    e.phase,
                    e.error,
                    None,
                )
            })
    }
}
fn rollback_buffer<T: NativeElement>(holder: &mut Option<NativeBuffer<T>>, role: Role) {
    if let Some(buffer) = holder.take() {
        #[cfg(test)]
        role.op().before_scratch_drop();
        drop(buffer);
        #[cfg(test)]
        role.op().after_scratch_drop();
    }
    #[cfg(not(test))]
    let _ = role;
}
impl Drop for Draft<'_> {
    fn drop(&mut self) {
        let active = self.res.active;
        if active == 0 {
            return;
        }
        rollback_buffer(&mut self.parent, Role::Parent);
        rollback_buffer(&mut self.rank, Role::Rank);
        if self.res.release_roles(active).is_ok() {
            #[cfg(test)]
            {
                for r in Role::ALL {
                    if active & bit(r.index()) != 0 {
                        r.op().after_scratch_release();
                    }
                }
                checkpoint(TestPoint::NativeMnaVoltageGaugeAfterRollback);
            }
        }
    }
}
macro_rules! alloc {
    ($d:ident,$m:ident,$r:ident,$f:ident) => {{
        let role = Role::$r;
        let (_, cap) = allocate_shared(&$d.res, role.op(), &mut $d.$f, $m.cancel)
            .map_err(|e| $m.native(St::Allocate, Some(role), e.phase, e.error, e.actual))?;
        $m.progress.actual[role.index()] = Some(cap);
    }};
}
macro_rules! release {
    ($d:ident,$m:ident,$r:ident,$f:ident) => {{
        let role = Role::$r;
        release_scratch_shared(
            &mut $d.res,
            role.op(),
            &mut $d.$f,
            $m.progress.actual[role.index()],
            $m.cancel,
        )
        .map_err(|e| $m.native(St::ScratchRelease, Some(role), e.phase, e.error, e.actual))?;
    }};
}
fn layout<D: DriveLane>(d: &NativeMnaEvaluationDescriptorV1) -> A<(usize, u128)> {
    let fail = || Progress::default().initial(St::Validate, Cause::Representation);
    let n = d.source.nodes.checked_add(1).ok_or_else(fail)?;
    let m = u128::from(n);
    let cap = (u64::MAX as u128)
        .min(usize::MAX as u128)
        .min(isize::MAX as u128);
    if m * 8 > cap || m * 9 > u128::from(u64::MAX) {
        return Err(fail());
    }
    let h = 1 + u128::from(n.ilog2());
    let k = u128::from(d.source.devices);
    // Products are bounded by u64 counts and a maximum height of 64.
    let ceiling = 64
        + 2 * m
        + (16 + u128::from(D::COST)) * k
        + 2 * k * (2 * h + 1)
        + m * h
        + u128::from(d.source.nodes);
    Ok((usize::try_from(n).map_err(|_| fail())?, ceiling))
}
fn traverse<D: DriveLane>(
    view: NativeMnaEvaluationView<'_, '_, D>,
    d: &mut Draft<'_>,
    m: &mut Meter<'_, '_>,
    n: usize,
    desc: &NativeMnaEvaluationDescriptorV1,
) -> A<Outcome> {
    let parent = d.parent.as_mut().expect("admitted parent").get_mut();
    let rank = d.rank.as_mut().expect("admitted rank").get_mut();
    for i in 0..n {
        m.pay(
            St::Initialize,
            Site {
                index: Some(i as u64),
                ..Site::default()
            },
            2,
        )?;
        parent.push(i as u64);
        rank.push(0);
    }
    let records = view.structure().source_records().as_slice();
    let params = view.structure().source_parameters().as_slice();
    let mode = desc.mode;
    let mut cursor = view.drive().cursor();
    let mut offset = 0usize;
    for record in 0..desc.source.devices {
        let site = Site {
            record: Some(record),
            ..Site::default()
        };
        m.pay(St::Device, site, 16)?;
        let at = (record as usize)
            .checked_mul(5)
            .ok_or_else(|| m.inv(St::Device, site))?;
        let r = records
            .get(at..at + 5)
            .ok_or_else(|| m.inv(St::Device, site))?;
        let kind = NativeMnaDeviceKind::from_tag(r[0]).ok_or_else(|| m.inv(St::Device, site))?;
        let end = offset
            .checked_add(kind.parameter_arity())
            .filter(|&v| v <= params.len())
            .ok_or_else(|| m.inv(St::Device, site))?;
        let base = params[offset];
        let value = if D::COST != 0 {
            m.pay(St::Drive, site, D::COST)?;
            let (_, selected) = cursor
                .select(record, r[0], (r[0] != 6).then_some(base))
                .map_err(|_| m.inv(St::Drive, site))?;
            if r[0] == 6 {
                base
            } else {
                selected.ok_or_else(|| m.inv(St::Drive, site))?
            }
        } else {
            base
        };
        if !value.is_finite() {
            return Err(m.inv(St::Device, site));
        }
        #[cfg(test)]
        checkpoint(TestPoint::NativeMnaVoltageGaugeDeviceRead {
            record,
            tag: r[0],
            parameter_offset: offset as u64,
            raw_base_bits: base.to_bits(),
            effective_bits: value.to_bits(),
            mode,
        });
        m.check(St::Device, site)?;
        let mut pairs = [None; 2];
        match r[0] {
            0 | 1 | 4 | 6 | 9 => pairs[0] = Some((r[1], r[2])),
            10 if value != 0. => pairs[0] = Some((r[1], r[2])),
            5 if matches!(
                mode,
                NativeMnaEvaluationMethodV1::BackwardEuler | NativeMnaEvaluationMethodV1::Bdf2
            ) =>
            {
                pairs[0] = Some((r[1], r[2]))
            }
            3 if value != 0. => pairs[0] = Some((r[3], r[4])),
            7 => {
                pairs[0] = Some((r[1], r[2]));
                if value != 0. {
                    pairs[1] = Some((r[3], r[4]));
                }
            }
            _ => {}
        }
        m.rank_stage = St::Union;
        m.rank_record = Some(record);
        for (from, to) in pairs.into_iter().flatten() {
            let a = usize::try_from(from)
                .ok()
                .filter(|&i| i < n)
                .ok_or_else(|| m.inv(St::Union, site))?;
            let b = usize::try_from(to)
                .ok()
                .filter(|&i| i < n)
                .ok_or_else(|| m.inv(St::Union, site))?;
            let merged = union(m, parent, rank, a, b)?;
            m.progress.constraint_edges += 1;
            m.progress.merged_edges += u64::from(merged);
            #[cfg(test)]
            checkpoint(TestPoint::NativeMnaVoltageGaugeEdge {
                record,
                from,
                to,
                merged,
            });
            m.check(St::Union, site)?;
        }
        m.progress.records_scanned += 1;
        if r[0] == 10 && value == 0. {
            m.progress.open_devices += 1;
        }
        offset = end;
    }
    if offset != params.len() || !cursor.finished() {
        return Err(m.inv(St::Device, Site::default()));
    }
    m.rank_stage = St::Ground;
    m.rank_record = None;
    let ground_root = find(m, parent, n - 1)? as u64;
    #[cfg(test)]
    checkpoint(TestPoint::NativeMnaVoltageGaugeGroundRoot { root: ground_root });
    m.check(
        St::Ground,
        Site {
            node: Some((n - 1) as u64),
            ..Site::default()
        },
    )?;
    m.rank_stage = St::Verify;
    for node in 0..n - 1 {
        let root = find(m, parent, node)? as u64;
        let site = Site {
            node: Some(node as u64),
            ..Site::default()
        };
        m.pay(St::Verify, site, 1)?;
        let floating = root != ground_root;
        m.progress.checked_nodes += 1;
        #[cfg(test)]
        checkpoint(TestPoint::NativeMnaVoltageGaugeNodeCheck {
            node: node as u64,
            root,
            ground_root,
        });
        m.check(St::Verify, site)?;
        if floating {
            return Ok(Outcome::Floating {
                node: node as u64,
                component_root: root,
                ground_root,
            });
        }
    }
    Ok(Outcome::Referenced { ground_root })
}
#[inline(never)]
fn diagnose<D: DriveLane>(
    job: &JobBudgetV1,
    view: NativeMnaEvaluationView<'_, '_, D>,
    descriptor: NativeMnaEvaluationDescriptorV1,
    n: usize,
    ceiling: u128,
    cancel: &AtomicBool,
) -> A<Receipt> {
    let progress = Progress {
        requested: TABLE.map(|role| role.bytes(n as u64)),
        ..Progress::default()
    };
    let mut m = Meter {
        work: WorkPrepayV1::with_ceiling(job, cancel, ceiling),
        cancel,
        progress,
        rank_stage: St::Union,
        rank_record: None,
    };
    let site = Site::default();
    m.pay(St::Metadata, site, 64)?;
    let mut d = Draft::new(job);
    d.admit(&mut m, n as u64)?;
    alloc!(d, m, Parent, parent);
    alloc!(d, m, Rank, rank);
    let outcome = traverse(view, &mut d, &mut m, n, &descriptor)?;
    release!(d, m, Parent, parent);
    release!(d, m, Rank, rank);
    drop(d);
    let p = m.progress;
    let previous = m.receipt();
    #[cfg(test)]
    checkpoint(TestPoint::NativeMnaVoltageGaugeBeforeSeal { work: previous });
    let work = m
        .work
        .seal()
        .map_err(|error| p.fail(St::Seal, site, Cause::Ledger { error }, previous))?;
    #[cfg(test)]
    checkpoint(TestPoint::NativeMnaVoltageGaugeAfterSeal { work });
    check_cancel(cancel).map_err(|error| p.fail(St::Seal, site, Cause::Ledger { error }, work))?;
    Ok(Receipt {
        descriptor,
        outcome,
        records_scanned: p.records_scanned,
        open_devices: p.open_devices,
        constraint_edges: p.constraint_edges,
        merged_edges: p.merged_edges,
        checked_nodes: p.checked_nodes,
        requested_bytes: p.requested,
        actual_capacity_bytes: p.actual,
        work,
    })
}
impl JobBudgetV1 {
    pub fn diagnose_native_mna_voltage_gauge_v1(
        &self,
        evaluation: &NativeMnaEvaluationV1<'_>,
        cancel: &AtomicBool,
    ) -> A<Receipt> {
        self.gauge_mna_view(evaluation.view(), cancel)
    }
    pub(super) fn gauge_mna_view<D: DriveLane>(
        &self,
        view: NativeMnaEvaluationView<'_, '_, D>,
        cancel: &AtomicBool,
    ) -> A<Receipt> {
        let descriptor = authenticate(self, view, cancel)?;
        let (n, ceiling) = layout::<D>(&descriptor)?;
        diagnose(self, view, descriptor, n, ceiling, cancel)
    }
}
const VIEW: usize = size_of::<
    NativeMnaEvaluationView<
        'static,
        'static,
        DrivenSeal<'static, 'static, 'static, 'static, 'static>,
    >,
>();
const ENTRY: usize = MNA_CORRECTION_METADATA_ROLES_V1[0]
    + 2 * VIEW
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + size_of::<Progress>()
    + size_of::<Error>()
    + size_of::<NativeMnaEvaluationDescriptorV1>();
const ACTIVE: usize = 2 * VIEW
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + size_of::<Draft>()
    + size_of::<Meter>()
    + size_of::<Progress>()
    + size_of::<Outcome>()
    + size_of::<NativeMnaEvaluationDescriptorV1>()
    + size_of::<Site>()
    + size_of::<usize>()
    + size_of::<u128>();
const PAY: usize = size_of::<ContextInner>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<JobEntry>()
    + size_of::<ResolvedResourcePolicyV1>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<ResourceLedgerErrorV1>();
const ADMIT: usize = ACTIVE
    + PAY
    + size_of::<StageFailure>()
    + size_of::<RoleFailure>()
    + size_of::<[RoleRecord; 2]>()
    + size_of::<[Key; 2]>()
    + size_of::<[u64; 2]>()
    + size_of::<[usize; 2]>()
    + size_of::<[ReservationEntry; 2]>()
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + size_of::<Error>()
    + size_of::<Option<NativeBuffer<u64>>>();
const TRAVERSE: usize = ACTIVE
    + PAY
    + size_of::<&mut Vec<u64>>()
    + size_of::<&mut Vec<u8>>()
    + size_of::<&mut Meter>()
    + size_of::<&[u64]>()
    + size_of::<&[f64]>()
    + size_of::<&[u64; 5]>()
    + size_of::<DrivenCursor>()
    + size_of::<[Option<(u64, u64)>; 2]>()
    + size_of::<std::array::IntoIter<Option<(u64, u64)>, 2>>()
    + size_of::<(Option<u64>, Option<f64>)>()
    + size_of::<[usize; 12]>()
    + size_of::<[u64; 6]>()
    + size_of::<[f64; 2]>()
    + 3 * size_of::<Site>()
    + size_of::<NativeMnaEvaluationMethodV1>()
    + size_of::<NativeMnaDeviceKind>()
    + size_of::<Error>();
const CLEANUP: usize = ACTIVE
    + PAY
    + size_of::<[Option<(Key, Key)>; 2]>()
    + size_of::<RoleRecord>()
    + size_of::<RoleFailure>()
    + size_of::<ReservationEntry>()
    + size_of::<Error>()
    + size_of::<Option<NativeBuffer<u64>>>();
const SEAL: usize =
    ACTIVE + PAY + size_of::<Receipt>() + size_of::<Error>() + 2 * size_of::<WorkPrepayReceiptV1>();
pub const NATIVE_MNA_VOLTAGE_GAUGE_METADATA_ROLES_V1: [usize; 5] =
    [ENTRY, ADMIT, TRAVERSE, CLEANUP, SEAL];
const _: () = {
    assert!(size_of::<UndrivenSeal>() <= size_of::<DrivenSeal>());
    assert!(size_of::<<UndrivenSeal as DriveLane>::Cursor>() <= size_of::<DrivenCursor>());
    let mut i = 0;
    while i < NATIVE_MNA_VOLTAGE_GAUGE_METADATA_ROLES_V1.len() {
        assert!(NATIVE_MNA_VOLTAGE_GAUGE_METADATA_ROLES_V1[i] <= SHELL_BYTES as usize);
        i += 1;
    }
};
