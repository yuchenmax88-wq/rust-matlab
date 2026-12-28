//! Explicit materialization of a checked native strided view. A single
//! allocation, no numeric scratch, and genuine same-job source binding.
#![allow(clippy::result_large_err)]
use super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use super::*;
use crate::value_foundation::views::StridedLayout;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeArrayMaterializeKindV1 {
    Ledger(E),
    ForeignContext,
    WrongJob,
    Representation,
    Layout,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeArrayMaterializePhaseV1 {
    Entry,
    Admission,
    Native,
    Gather,
    BeforePublish,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeArraySpanV1 {
    pub offset: u64,
    pub elements: u64,
    pub work: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeArrayMaterializeErrorV1 {
    pub kind: NativeArrayMaterializeKindV1,
    pub phase: NativeArrayMaterializePhaseV1,
    pub requested_bytes: Option<u64>,
    pub actual_capacity_bytes: Option<u64>,
    pub completed: u64,
    pub span: Option<NativeArraySpanV1>,
    pub work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeArrayMaterializeReceiptV1 {
    pub owner: ResourceOwnerIdV1,
    pub requested_bytes: u64,
    pub actual_capacity_bytes: u64,
    pub logical_elements: u64,
    pub work: WorkPrepayReceiptV1,
    pub completed: u64,
}
use NativeArrayMaterializeKindV1 as K;
use NativeArrayMaterializePhaseV1 as P;
type AError = NativeArrayMaterializeErrorV1;
fn failure(kind: K, phase: P) -> AError {
    AError {
        kind,
        phase,
        requested_bytes: None,
        actual_capacity_bytes: None,
        completed: 0,
        span: None,
        work: WorkPrepayReceiptV1::default(),
    }
}
struct Paid<'j, 'c> {
    work: WorkPrepayV1<'j, 'c>,
    phase: P,
    completed: u64,
    span: Option<NativeArraySpanV1>,
}
impl Paid<'_, '_> {
    fn enrich(&self, mut e: AError) -> AError {
        e.phase = self.phase;
        e.completed = self.completed;
        e.span = self.span;
        e.work = self.work.receipt();
        e
    }
    fn fail(&self, k: K) -> AError {
        self.enrich(failure(k, self.phase))
    }
    fn barrier(&mut self, phase: P, floor: u128) -> Result<(), AError> {
        self.phase = phase;
        self.span = None;
        self.work
            .barrier(floor)
            .map_err(|e| self.fail(K::Ledger(e)))
    }
}
struct Gather<'s, 'p, 'j, 'c> {
    source: &'s [f64],
    layout: StridedLayout,
    paid: &'p mut Paid<'j, 'c>,
}
impl NativeInitializer for Gather<'_, '_, '_, '_> {
    type Element = f64;
    type Failure = AError;
    fn ledger(e: E) -> AError {
        failure(K::Ledger(e), P::Native)
    }
    fn initialize(
        self,
        _job: &JobBudgetV1,
        out: &mut Vec<f64>,
        n: u64,
        _actual: u64,
        _cancel: &AtomicBool,
    ) -> Result<(), AError> {
        if n != self.layout.shape.logical() {
            return Err(Self::ledger(invariant()));
        }
        let rank = self.layout.shape.axes().len() as u64;
        self.paid.phase = P::Gather;
        while self.paid.completed < n {
            let offset = self.paid.completed;
            let elements = (n - offset).min(256);
            let span = NativeArraySpanV1 {
                offset,
                elements,
                work: (rank + 2) * elements,
            };
            self.paid.span = Some(span);
            #[cfg(test)]
            checkpoint(TestPoint::ArrayBeforeSpan { span });
            self.paid
                .work
                .charge(span.work)
                .map_err(|e| self.paid.fail(K::Ledger(e)))?;
            #[cfg(test)]
            checkpoint(TestPoint::ArrayAfterAuthorization {
                span,
                authorized: self.paid.work.receipt().authorized,
                prepaid: self.paid.work.receipt().prepaid,
            });
            for i in offset..offset + elements {
                let physical = self
                    .layout
                    .linear_physical(i, self.source.len() as u64)
                    .map_err(|_| self.paid.fail(K::Layout))?;
                out.push(
                    *self
                        .source
                        .get(physical as usize)
                        .ok_or_else(|| self.paid.fail(K::Layout))?,
                );
            }
            self.paid.completed += elements;
            #[cfg(test)]
            checkpoint(TestPoint::ArrayAfterSpan { span });
        }
        if self.paid.work.receipt().authorized != u128::from(n) * u128::from(rank + 2) {
            return Err(self.paid.fail(K::Ledger(invariant())));
        }
        self.paid.barrier(P::BeforePublish, 0)
    }
}
impl JobBudgetV1 {
    pub(crate) fn materialize_strided_f64<'j>(
        &'j self,
        source: &PinnedF64V1<'_>,
        layout: StridedLayout,
        cancel: &AtomicBool,
    ) -> Result<(PinnedF64V1<'j>, NativeArrayMaterializeReceiptV1), AError> {
        let mut s = self
            .ctx
            .admission(cancel)
            .map_err(|e| failure(K::Ledger(e), P::Entry))?;
        s.job(self.key)
            .map_err(|e| failure(K::Ledger(e), P::Entry))?;
        let values = self
            .bind_source(&mut s, source.job, source.key, &source.owner.inner)
            .map_err(|e| {
                failure(
                    match e {
                        SourceBindingError::Ledger(e) => K::Ledger(e),
                        SourceBindingError::ForeignContext => K::ForeignContext,
                        SourceBindingError::WrongJob => K::WrongJob,
                    },
                    P::Entry,
                )
            })?;
        drop(s);
        layout
            .validate(values.len() as u64)
            .map_err(|_| failure(K::Layout, P::Admission))?;
        let n = layout.shape.logical();
        let wide = u128::from(n) * 8;
        if wide
            > (isize::MAX as u128)
                .min(usize::MAX as u128)
                .min(u64::MAX as u128)
        {
            return Err(failure(K::Representation, P::Admission));
        }
        let bytes = wide as u64;
        let floor = u128::from(n) * (layout.shape.axes().len() as u128 + 2);
        let mut paid = Paid {
            work: WorkPrepayV1::with_ceiling(self, cancel, floor),
            phase: P::Admission,
            completed: 0,
            span: None,
        };
        paid.barrier(P::Admission, floor).map_err(|mut e| {
            e.requested_bytes = Some(bytes);
            e
        })?;
        self.preflight_host(bytes, floor, cancel).map_err(|e| {
            let mut e = paid.fail(K::Ledger(e));
            e.requested_bytes = Some(bytes);
            e
        })?;
        paid.phase = P::Native;
        let mut actual = None;
        let allocation = self
            .allocate_transaction(
                n,
                bytes,
                floor,
                Gather {
                    source: values,
                    layout,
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
        let receipt = NativeArrayMaterializeReceiptV1 {
            owner: allocation.receipt.owner,
            requested_bytes: bytes,
            actual_capacity_bytes: allocation.receipt.actual_capacity_bytes,
            logical_elements: n,
            work: paid.work.receipt(),
            completed: paid.completed,
        };
        Ok((
            PinnedF64V1 {
                job: self,
                key: allocation.key,
                owner: TrackedF64V1 {
                    inner: allocation.owner,
                },
            },
            receipt,
        ))
    }
}
pub const NATIVE_ARRAY_MATERIALIZE_METADATA_ROLE_BYTES_V1: usize = size_of::<ContextInner>()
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
    + size_of::<Gather<'static, 'static, 'static, 'static>>()
    + 2 * size_of::<AError>()
    + 2 * size_of::<E>()
    + size_of::<NativeArrayMaterializeReceiptV1>()
    + 2 * size_of::<PinnedF64V1<'static>>()
    + 2 * size_of::<StridedLayout>()
    + size_of::<[u128; 8]>()
    + size_of::<[usize; 32]>();
const _: () = assert!(NATIVE_ARRAY_MATERIALIZE_METADATA_ROLE_BYTES_V1 <= SHELL_BYTES as usize);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value_foundation::{Policy, Shape};
    use std::sync::atomic::Ordering;
    fn context(resident: u64, cancel: &AtomicBool) -> (ResourceContextV1, ResourceLimitsV1) {
        let limits = ResourceLimitsV1 {
            resident_bytes: resident,
            work_credits: 100_000,
            payload_bytes: 100_000,
            disk_bytes: 0,
            workers: 1,
        };
        let ctx = create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(limits),
            LedgerSlotsV1 {
                jobs: 1,
                owners: 4,
                reservations: 2,
                pins: 4,
                metadata_bytes: 65536,
            },
            cancel,
        )
        .unwrap();
        (ctx, limits)
    }
    #[test]
    fn native_array_actual_paid_prefix_and_rollback() {
        let c = Arc::new(AtomicBool::new(false));
        let (ctx, lim) = context(100_000, &c);
        let job = ctx.open_job(lim, &c).unwrap();
        let (source, _) = job
            .import_f64(&(0..513).map(|i| i as f64 - 100.0).collect::<Vec<_>>(), &c)
            .unwrap();
        let policy = Policy::default();
        let layout = StridedLayout::canonical(Shape::new(&[3, 171], policy).unwrap(), 513)
            .unwrap()
            .slice(1, 170, 171, -1, policy, 513)
            .unwrap();
        let prior = ctx.snapshot().unwrap();
        let flag = Arc::clone(&c);
        TEST_PROBE.with(|probe| {
            *probe.borrow_mut() = Some(Box::new(move |p| {
                if matches!(p,TestPoint::ArrayAfterAuthorization{span,..} if span.offset==0) {
                    flag.store(true, Ordering::Relaxed);
                }
            }))
        });
        let e = match job.materialize_strided_f64(&source, layout, &c) {
            Err(e) => e,
            Ok(_) => panic!("cancel cannot publish"),
        };
        TEST_PROBE.with(|probe| *probe.borrow_mut() = None);
        c.store(false, Ordering::Relaxed);
        assert_eq!(e.phase, P::Gather);
        assert!(matches!(e.kind,K::Ledger(e) if e.code==C::Cancelled));
        assert_eq!(e.completed, 256);
        assert_eq!(
            e.span,
            Some(NativeArraySpanV1 {
                offset: 256,
                elements: 256,
                work: 1024
            })
        );
        assert_eq!(e.work.authorized, 1024);
        assert_eq!(e.work.prepaid, 2052);
        assert_eq!(e.actual_capacity_bytes, Some(4104));
        let after = ctx.snapshot().unwrap();
        assert_eq!(after.live_owners, prior.live_owners);
        assert_eq!(after.work_spent - prior.work_spent, 2052);
        assert_eq!(source.as_slice()[0], -100.0);
        let (out, r) = job.materialize_strided_f64(&source, layout, &c).unwrap();
        assert_eq!(r.completed, 513);
        assert_eq!(out.as_slice()[0], 410.0);
        assert_eq!(out.as_slice()[512], -98.0);
    }
    #[test]
    fn native_array_known_resident_one_short_zero_action() {
        let c = AtomicBool::new(false);
        let (ctx, lim) = context(63, &c);
        let job = ctx.open_job(lim, &c).unwrap();
        let (src, _) = job.import_f64(&[1.0, 2.0, 3.0, 4.0], &c).unwrap();
        let layout =
            StridedLayout::canonical(Shape::new(&[2, 2], Policy::default()).unwrap(), 4).unwrap();
        let prior = ctx.snapshot().unwrap();
        let e = match job.materialize_strided_f64(&src, layout, &c) {
            Err(e) => e,
            Ok(_) => panic!("resident one-short"),
        };
        assert_eq!(e.phase, P::Admission);
        assert_eq!(
            e.kind,
            K::Ledger(limit(
                C::ResidentLimit,
                D::ResidentBytes,
                Some(L::Context),
                64,
                63
            ))
        );
        assert_eq!(e.work.authorized, 0);
        assert_eq!(e.work.prepaid, 0);
        assert_eq!(e.completed, 0);
        assert_eq!(ctx.snapshot().unwrap(), prior);
    }
}
