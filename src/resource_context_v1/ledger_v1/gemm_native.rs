//! One native resource-scoped output for the shared ordinary F64 GEMM.
#![allow(clippy::result_large_err)]
use super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use super::*;
use crate::matrix::f3_ordinary::core::{self, Error as CoreError, GemmCorePlanV1, Monitor};
pub use crate::matrix::f3_ordinary::core::{GemmCorePhaseV1, GemmCoreRejectV1, GemmCoreSpanV1};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeGemmOperandV1 {
    Left,
    Right,
    Output,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeGemmPhaseV1 {
    Entry,
    Admission,
    Native,
    Core(GemmCorePhaseV1),
    BeforePublish,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeGemmErrorKindV1 {
    Ledger(E),
    ForeignContext,
    WrongJob,
    Shape,
    Representation,
    Length,
    Kernel(GemmCoreRejectV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeGemmErrorV1 {
    pub kind: NativeGemmErrorKindV1,
    pub phase: NativeGemmPhaseV1,
    pub operand: Option<NativeGemmOperandV1>,
    pub span: Option<GemmCoreSpanV1>,
    pub need: Option<u128>,
    pub cap: Option<u128>,
    pub requested_bytes: Option<u64>,
    pub actual_capacity_bytes: Option<u64>,
    pub work: WorkPrepayReceiptV1,
    pub completed: [u128; 5],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeGemmReceiptV1 {
    pub shape: [u64; 2],
    pub inner: u64,
    pub owner: ResourceOwnerIdV1,
    pub requested_bytes: u64,
    pub actual_capacity_bytes: u64,
    pub work: WorkPrepayReceiptV1,
    pub completed: [u128; 5],
}
fn failure(kind: NativeGemmErrorKindV1, phase: NativeGemmPhaseV1) -> NativeGemmErrorV1 {
    NativeGemmErrorV1 {
        kind,
        phase,
        operand: None,
        span: None,
        need: None,
        cap: None,
        requested_bytes: None,
        actual_capacity_bytes: None,
        work: WorkPrepayReceiptV1::default(),
        completed: [0; 5],
    }
}
fn bounds(
    kind: NativeGemmErrorKindV1,
    operand: NativeGemmOperandV1,
    need: u128,
    cap: u128,
) -> NativeGemmErrorV1 {
    NativeGemmErrorV1 {
        operand: Some(operand),
        need: Some(need),
        cap: Some(cap),
        ..failure(kind, NativeGemmPhaseV1::Admission)
    }
}
struct Paid<'j, 'c> {
    work: WorkPrepayV1<'j, 'c>,
    phase: NativeGemmPhaseV1,
    span: Option<GemmCoreSpanV1>,
    completed: [u128; 5],
}
impl Paid<'_, '_> {
    fn enrich(&self, mut e: NativeGemmErrorV1) -> NativeGemmErrorV1 {
        e.phase = self.phase;
        e.span = self.span;
        e.work = self.work.receipt();
        e.completed = self.completed;
        e
    }
    fn ledger(&self, e: E) -> NativeGemmErrorV1 {
        self.enrich(failure(NativeGemmErrorKindV1::Ledger(e), self.phase))
    }
    fn map(&self, e: CoreError<E>) -> NativeGemmErrorV1 {
        match e {
            CoreError::Meter(e) => self.ledger(e),
            CoreError::Kernel(e) => {
                self.enrich(failure(NativeGemmErrorKindV1::Kernel(e), self.phase))
            }
        }
    }
    fn barrier(&mut self, phase: NativeGemmPhaseV1, floor: u128) -> Result<(), NativeGemmErrorV1> {
        self.phase = phase;
        self.span = None;
        self.work.barrier(floor).map_err(|e| self.ledger(e))
    }
}
impl Monitor for Paid<'_, '_> {
    type Error = E;
    fn before(&mut self, span: GemmCoreSpanV1) -> R<()> {
        self.phase = NativeGemmPhaseV1::Core(span.phase);
        self.span = Some(span);
        #[cfg(test)]
        checkpoint(TestPoint::GemmBeforeSpan { span });
        self.work.charge(span.work())?;
        #[cfg(test)]
        checkpoint(TestPoint::GemmAfterAuthorization {
            span,
            authorized: self.work.receipt().authorized,
            prepaid: self.work.receipt().prepaid,
        });
        Ok(())
    }
    fn after(&mut self, span: GemmCoreSpanV1) {
        let i = match span.phase {
            GemmCorePhaseV1::LeftInput => 0,
            GemmCorePhaseV1::RightInput => 1,
            GemmCorePhaseV1::Initialize => 2,
            GemmCorePhaseV1::Multiply => 3,
            GemmCorePhaseV1::Finalize => 4,
        };
        self.completed[i] += span.elements as u128;
        #[cfg(test)]
        checkpoint(TestPoint::GemmAfterSpan { span });
    }
}
struct Strategy<'s, 'p, 'j, 'c> {
    p: GemmCorePlanV1,
    a: &'s [f64],
    b: &'s [f64],
    paid: &'p mut Paid<'j, 'c>,
}
impl NativeInitializer for Strategy<'_, '_, '_, '_> {
    type Element = f64;
    type Failure = NativeGemmErrorV1;
    fn ledger(e: E) -> Self::Failure {
        failure(NativeGemmErrorKindV1::Ledger(e), NativeGemmPhaseV1::Native)
    }
    fn initialize(
        self,
        _job: &JobBudgetV1,
        out: &mut Vec<f64>,
        n: u64,
        _actual: u64,
        _cancel: &AtomicBool,
    ) -> Result<(), Self::Failure> {
        if n as u128 != self.p.c as u128 {
            return Err(Self::ledger(invariant()));
        }
        core::initialize(self.p, out, self.paid).map_err(|e| self.paid.map(e))?;
        core::multiply_into(self.p, self.a, self.b, out, self.paid)
            .map_err(|e| self.paid.map(e))?;
        core::finalize(self.p, out, self.paid).map_err(|e| self.paid.map(e))?;
        let p = self.p;
        if self.paid.completed
            != [
                p.a as u128,
                p.b as u128,
                p.c as u128,
                p.c as u128 * p.k as u128,
                p.c as u128,
            ]
            || Some(self.paid.work.receipt().authorized) != p.work()
        {
            return Err(self.paid.ledger(invariant()));
        }
        self.paid.barrier(NativeGemmPhaseV1::BeforePublish, 0)
    }
}
fn source_binding(e: SourceBindingError, operand: NativeGemmOperandV1) -> NativeGemmErrorV1 {
    NativeGemmErrorV1 {
        operand: Some(operand),
        ..failure(
            match e {
                SourceBindingError::Ledger(e) => NativeGemmErrorKindV1::Ledger(e),
                SourceBindingError::ForeignContext => NativeGemmErrorKindV1::ForeignContext,
                SourceBindingError::WrongJob => NativeGemmErrorKindV1::WrongJob,
            },
            NativeGemmPhaseV1::Entry,
        )
    }
}
impl JobBudgetV1 {
    /// Ordinary binary64, canonical column-major, ascending k per output lane.
    /// Genuine same-job finite pinned owners, one paid output and zero numeric scratch.
    pub fn gemm_f64<'j>(
        &'j self,
        left: &PinnedF64V1<'_>,
        left_shape: [u64; 2],
        right: &PinnedF64V1<'_>,
        right_shape: [u64; 2],
        cancel: &AtomicBool,
    ) -> Result<(PinnedF64V1<'j>, NativeGemmReceiptV1), NativeGemmErrorV1> {
        let mut s = self
            .ctx
            .admission(cancel)
            .map_err(|e| failure(NativeGemmErrorKindV1::Ledger(e), NativeGemmPhaseV1::Entry))?;
        s.job(self.key)
            .map_err(|e| failure(NativeGemmErrorKindV1::Ledger(e), NativeGemmPhaseV1::Entry))?;
        let a = self
            .bind_source(&mut s, left.job, left.key, &left.owner.inner)
            .map_err(|e| source_binding(e, NativeGemmOperandV1::Left))?;
        let b = self
            .bind_source(&mut s, right.job, right.key, &right.owner.inner)
            .map_err(|e| source_binding(e, NativeGemmOperandV1::Right))?;
        drop(s);
        let [m, k] = left_shape;
        let [p, n] = right_shape;
        if m == 0 || k == 0 || p == 0 || n == 0 || k != p {
            return Err(failure(
                NativeGemmErrorKindV1::Shape,
                NativeGemmPhaseV1::Admission,
            ));
        }
        let cap = (isize::MAX as u128 / 8)
            .min(usize::MAX as u128 / 8)
            .min(u64::MAX as u128 / 8);
        let ac = u128::from(m) * u128::from(k);
        let bc = u128::from(k) * u128::from(n);
        let cc = u128::from(m) * u128::from(n);
        for (operand, count, actual) in [
            (NativeGemmOperandV1::Left, ac, Some(a.len() as u128)),
            (NativeGemmOperandV1::Right, bc, Some(b.len() as u128)),
            (NativeGemmOperandV1::Output, cc, None),
        ] {
            if count > cap {
                return Err(bounds(
                    NativeGemmErrorKindV1::Representation,
                    operand,
                    count,
                    cap,
                ));
            }
            if let Some(actual) = actual
                && count != actual
            {
                return Err(bounds(
                    NativeGemmErrorKindV1::Length,
                    operand,
                    count,
                    actual,
                ));
            }
        }
        let plan = GemmCorePlanV1::new(m as usize, k as usize, n as usize).ok_or_else(|| {
            failure(
                NativeGemmErrorKindV1::Representation,
                NativeGemmPhaseV1::Admission,
            )
        })?;
        let floor = plan.work().ok_or_else(|| {
            failure(
                NativeGemmErrorKindV1::Representation,
                NativeGemmPhaseV1::Admission,
            )
        })?;
        let bytes = (cc * 8) as u64;
        let mut paid = Paid {
            work: WorkPrepayV1::with_ceiling(self, cancel, floor),
            phase: NativeGemmPhaseV1::Admission,
            span: None,
            completed: [0; 5],
        };
        paid.barrier(NativeGemmPhaseV1::Admission, floor)
            .map_err(|mut e| {
                e.requested_bytes = Some(bytes);
                e
            })?;
        // Known output resident/metadata/headroom refusal must precede an
        // expensive input scan; actual reserve after scan rechecks same policy.
        self.preflight_host(bytes, floor, cancel).map_err(|e| {
            let mut e = paid.ledger(e);
            e.requested_bytes = Some(bytes);
            e
        })?;
        core::scan_inputs(plan, a, b, &mut paid).map_err(|e| {
            let mut e = paid.map(e);
            e.requested_bytes = Some(bytes);
            e
        })?;
        let remaining = floor - ac - bc;
        paid.barrier(NativeGemmPhaseV1::Native, remaining)
            .map_err(|mut e| {
                e.requested_bytes = Some(bytes);
                e
            })?;
        let needed = paid.work.additional_needed(remaining);
        let mut actual = None;
        let out = self
            .allocate_transaction(
                plan.c as u64,
                bytes,
                needed,
                Strategy {
                    p: plan,
                    a,
                    b,
                    paid: &mut paid,
                },
                cancel,
                &mut actual,
            )
            .map_err(|e| {
                let mut e = paid.enrich(e);
                e.requested_bytes = Some(bytes);
                e.actual_capacity_bytes = actual;
                e
            })?;
        let r = out.receipt;
        let work = paid.work.receipt();
        let receipt = NativeGemmReceiptV1 {
            shape: [m, n],
            inner: k,
            owner: r.owner,
            requested_bytes: bytes,
            actual_capacity_bytes: r.actual_capacity_bytes,
            work,
            completed: paid.completed,
        };
        // All kernel spans and final barrier completed before owner publication.
        Ok((
            PinnedF64V1 {
                job: self,
                key: out.key,
                owner: TrackedF64V1 { inner: out.owner },
            },
            receipt,
        ))
    }
}
pub const NATIVE_GEMM_METADATA_ROLE_BYTES_V1: usize = size_of::<ContextInner>()
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<ReservationEntry>()
    + 2 * size_of::<PinEntry>()
    + 2 * size_of::<OwnerEntry>()
    + size_of::<Reservation<'static>>()
    + size_of::<NativeBuffer<f64>>()
    + size_of::<NativeAllocation<f64>>()
    + size_of::<OwnerInner<f64>>()
    + size_of::<Paid<'static, 'static>>()
    + size_of::<Strategy<'static, 'static, 'static, 'static>>()
    + 2 * size_of::<NativeGemmErrorV1>()
    + 2 * size_of::<E>()
    + size_of::<NativeGemmReceiptV1>()
    + size_of::<PinnedF64V1<'static>>() * 3
    + size_of::<[u128; 8]>()
    + size_of::<[usize; 32]>();
const _: () = assert!(NATIVE_GEMM_METADATA_ROLE_BYTES_V1 <= SHELL_BYTES as usize);

#[cfg(test)]
#[path = "gemm_resource_r.rs"]
mod resource_r;
