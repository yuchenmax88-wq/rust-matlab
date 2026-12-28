//! Actual context-owned sparse LLT multi-RHS solve. One output allocation;
//! arithmetic is the same shared triangular kernel as the bounded adapter.
#![allow(clippy::result_large_err)]
use super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use super::*;
use crate::matrix::factor_native::NormError;
use crate::runtime_foundation::host::sparse_llt_v1::solve::{
    LltSolveCoordsV1 as Co, LltSolvePhaseV1 as Ph, LltSolveWorkGroupV1 as G,
    shared_solve::{self as kernel, Direction, SolveMeter, SolvePairs, SolvePlan, Step},
};
use crate::runtime_foundation::host::sparse_symbolic_v1::shared_kernel::IndexWord;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextSolveOperandV1 {
    Factor,
    Rhs,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextSolveIngressV1 {
    ForeignContext,
    WrongJob,
    Shape,
    Length,
    Representation,
    Invariant,
    Ledger(E),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContextSolveProgressV1 {
    pub normalization_attempts: u64,
    pub normalized: u64,
    pub forward_setups: u128,
    pub forward_terms: u128,
    pub forward_rows: u128,
    pub backward_setups: u128,
    pub backward_terms: u128,
    pub backward_rows: u128,
    pub columns: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextSolveCoreCodeV1 {
    Ledger(E),
    Numerical(&'static str),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextSolveCoreErrorV1 {
    pub code: ContextSolveCoreCodeV1,
    pub phase: Ph,
    pub group: Option<G>,
    pub coords: Co,
    pub operation: Option<&'static str>,
    pub raw_word: Option<u64>,
    pub original_raw_word: Option<u64>,
    pub output_actual_capacity_bytes: u64,
    pub progress: ContextSolveProgressV1,
    pub work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)] // exact fixed diagnostic, no heap allocation
pub enum ContextSparseLltSolveErrorV1 {
    Ingress {
        operand: ContextSolveOperandV1,
        code: ContextSolveIngressV1,
        need: Option<u128>,
        cap: Option<u128>,
    },
    Native {
        ledger: E,
        requested_bytes: u128,
        actual_capacity_bytes: Option<u64>,
        work: Option<WorkPrepayReceiptV1>,
    },
    Core(ContextSolveCoreErrorV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextSparseLltSolveReceiptV1 {
    pub owner: ResourceOwnerIdV1,
    pub shape: [u64; 2],
    pub requested_elements: u64,
    pub requested_bytes: u64,
    pub actual_capacity_elements: u64,
    pub actual_capacity_bytes: u64,
    pub initialized_elements: u64,
    pub distinct_input_bytes: u128,
    pub factor_backing_bytes: u128,
    pub rhs_backing_bytes: u64,
    pub progress: ContextSolveProgressV1,
    pub work: WorkPrepayReceiptV1,
}
use ContextSolveIngressV1 as IC;
use ContextSolveOperandV1 as Op;
use ContextSparseLltSolveErrorV1 as Error;
type S<T> = Result<T, Error>;
fn ingress(operand: Op, code: IC, need: Option<u128>, cap: Option<u128>) -> Error {
    Error::Ingress {
        operand,
        code,
        need,
        cap,
    }
}
fn bad(operand: Op, code: IC) -> Error {
    ingress(operand, code, None, None)
}
fn factor_error(e: ContextLltIngressCodeV1) -> Error {
    bad(
        Op::Factor,
        match e {
            ContextLltIngressCodeV1::ForeignContext => IC::ForeignContext,
            ContextLltIngressCodeV1::WrongJob => IC::WrongJob,
            ContextLltIngressCodeV1::Ledger(e) => IC::Ledger(e),
            _ => IC::Invariant,
        },
    )
}
fn source_error(e: SourceBindingError) -> Error {
    bad(
        Op::Rhs,
        match e {
            SourceBindingError::ForeignContext => IC::ForeignContext,
            SourceBindingError::WrongJob => IC::WrongJob,
            SourceBindingError::Ledger(e) => IC::Ledger(e),
        },
    )
}

struct Meter<'j, 'c> {
    work: WorkPrepayV1<'j, 'c>,
    phase: Ph,
    group: Option<G>,
    coords: Co,
    actual_capacity: u64,
    progress: ContextSolveProgressV1,
}
impl Meter<'_, '_> {
    fn failure(
        &self,
        code: ContextSolveCoreCodeV1,
        operation: Option<&'static str>,
        raw_word: Option<u64>,
        original_raw_word: Option<u64>,
    ) -> Error {
        Error::Core(ContextSolveCoreErrorV1 {
            code,
            phase: self.phase,
            group: self.group,
            coords: self.coords,
            operation,
            raw_word,
            original_raw_word,
            output_actual_capacity_bytes: self.actual_capacity,
            progress: self.progress,
            work: self.work.receipt(),
        })
    }
    fn ledger(&self, e: E) -> Error {
        self.failure(ContextSolveCoreCodeV1::Ledger(e), None, None, None)
    }
    fn phase(&mut self, phase: Ph, r: usize) {
        self.phase = phase;
        self.group = None;
        self.coords = Co {
            rhs: Some(r as u64),
            ..Co::default()
        };
    }
}
impl SolveMeter for Meter<'_, '_> {
    type Error = Error;
    fn charge(&mut self, g: G, coords: Co) -> S<()> {
        self.group = Some(g);
        self.coords = coords;
        #[cfg(test)]
        checkpoint(TestPoint::ContextSolveBeforeCoreCharge {
            phase: self.phase,
            group: g,
            coords,
        });
        self.work.charge(1).map_err(|e| self.ledger(e))?;
        #[cfg(test)]
        checkpoint(TestPoint::ContextSolveAfterCoreCharge {
            phase: self.phase,
            group: g,
            coords,
            authorized: self.work.receipt().authorized,
            prepaid: self.work.receipt().prepaid,
        });
        Ok(())
    }
    fn coords_mut(&mut self) -> &mut Co {
        &mut self.coords
    }
    fn bump(&mut self, dir: Direction, step: Step) {
        #[cfg(test)]
        if step == Step::Store {
            checkpoint(TestPoint::ContextSolveAfterCoreWrite {
                phase: self.phase,
                coords: self.coords,
            });
        }
        let x = match (dir, step) {
            (Direction::Forward, Step::RowSetup) => &mut self.progress.forward_setups,
            (Direction::Forward, Step::TermComplete) => &mut self.progress.forward_terms,
            (Direction::Forward, Step::RowComplete) => &mut self.progress.forward_rows,
            (Direction::Backward, Step::RowSetup) => &mut self.progress.backward_setups,
            (Direction::Backward, Step::TermComplete) => &mut self.progress.backward_terms,
            (Direction::Backward, Step::RowComplete) => &mut self.progress.backward_rows,
            _ => return,
        };
        *x = x.checked_add(1).expect("bounded solve count");
    }
    fn normalization_attempt(&mut self) {
        self.progress.normalization_attempts += 1;
    }
    fn normalization_complete(&mut self) {
        self.progress.normalized += 1;
        #[cfg(test)]
        checkpoint(TestPoint::ContextSolveAfterCoreWrite {
            phase: self.phase,
            coords: self.coords,
        });
    }
    fn identity(&self) -> Error {
        self.failure(
            ContextSolveCoreCodeV1::Numerical("R_A04_SPLLTS_IDENTITY"),
            Some("factor_identity"),
            None,
            None,
        )
    }
    fn layout(&self) -> Error {
        self.failure(
            ContextSolveCoreCodeV1::Numerical("R_A04_SPLLTS_LAYOUT"),
            None,
            None,
            None,
        )
    }
    fn arithmetic(&self, op: &'static str, raw: u64) -> Error {
        self.failure(
            ContextSolveCoreCodeV1::Numerical("R_A04_SPLLTS_ARITHMETIC_NONFINITE"),
            Some(op),
            Some(raw),
            None,
        )
    }
    fn normalization_error(&self, e: NormError, original: u64) -> Error {
        let (code, op, raw) = match e {
            NormError::Erasure(r) => (
                "R_A04_SPLLTS_B_NORMALIZATION_ERASURE",
                "rhs_normalization_erasure",
                r,
            ),
            NormError::NonFinite(r) => (
                "R_A04_SPLLTS_B_NORMALIZATION_NONFINITE",
                "rhs_normalization_nonfinite",
                r,
            ),
        };
        self.failure(
            ContextSolveCoreCodeV1::Numerical(code),
            Some(op),
            Some(raw),
            Some(original),
        )
    }
}
#[derive(Clone, Copy)]
struct Completed {
    progress: ContextSolveProgressV1,
    work: WorkPrepayReceiptV1,
}
struct SolveInit<'a, W> {
    plan: SolvePlan<'a, W>,
    rhs: &'a [f64],
    shape: [usize; 2],
    scale: f64,
    f: usize,
    expected_work: u128,
    completed: &'a mut Option<Completed>,
}
impl<W: IndexWord> NativeInitializer for SolveInit<'_, W> {
    type Element = f64;
    type Failure = Error;
    fn ledger(e: E) -> Error {
        Error::Native {
            ledger: e,
            requested_bytes: 0,
            actual_capacity_bytes: None,
            work: None,
        }
    }
    fn initialize(
        self,
        job: &JobBudgetV1,
        out: &mut Vec<f64>,
        elements: u64,
        actual: u64,
        cancel: &AtomicBool,
    ) -> S<()> {
        let [n, p] = self.shape;
        let mut c = Meter {
            work: WorkPrepayV1::new(job, cancel),
            phase: Ph::Allocate,
            group: None,
            coords: Co::default(),
            actual_capacity: actual,
            progress: ContextSolveProgressV1::default(),
        };
        c.work
            .barrier(self.expected_work)
            .map_err(|e| c.ledger(e))?;
        for r in 0..p {
            let from = out.len();
            c.phase(Ph::NormalizeColumn, r);
            let column = &self.rhs[r * n..(r + 1) * n];
            kernel::normalize_column(n, r, self.scale, out, |i| column.get(i).copied(), &mut c)?;
            let x = out.get_mut(from..from + n).ok_or_else(|| c.identity())?;
            c.phase(Ph::Forward, r);
            for j in 0..n {
                kernel::triangular_row(&self.plan, x, r, j, Direction::Forward, &mut c)?;
            }
            c.phase(Ph::Backward, r);
            for j in (0..n).rev() {
                kernel::triangular_row(&self.plan, x, r, j, Direction::Backward, &mut c)?;
            }
            c.progress.columns += 1;
        }
        let q = u128::from(elements);
        let terms = (self.f - n) as u128 * p as u128;
        let z = c.progress;
        if out.len() as u64 != elements
            || z.normalized != elements
            || z.normalization_attempts != elements
            || z.forward_setups != q
            || z.forward_rows != q
            || z.backward_setups != q
            || z.backward_rows != q
            || z.forward_terms != terms
            || z.backward_terms != terms
            || z.columns != p as u64
            || c.work.receipt().authorized != self.expected_work
        {
            return Err(c.identity());
        }
        c.phase = Ph::Publish;
        c.group = None;
        c.coords = Co::default();
        let err = c.failure(
            ContextSolveCoreCodeV1::Numerical("R_A04_SPLLTS_IDENTITY"),
            None,
            None,
            None,
        );
        let work = c.work.seal().map_err(|e| match err {
            Error::Core(x) => Error::Core(ContextSolveCoreErrorV1 {
                code: ContextSolveCoreCodeV1::Ledger(e),
                ..x
            }),
            _ => unreachable!(),
        })?;
        *self.completed = Some(Completed { progress: z, work });
        Ok(())
    }
}

impl JobBudgetV1 {
    /// Reusable genuine same-job sparse LLT factor and finite native canonical
    /// column-major RHS. One final tracked owner, no numerical scratch.
    pub fn solve_sparse_llt<'j>(
        &'j self,
        factor: &PinnedContextSparseLltFactorV1<'_>,
        rhs: &PinnedF64V1<'_>,
        rhs_shape: [u64; 2],
        cancel: &AtomicBool,
    ) -> S<(PinnedF64V1<'j>, ContextSparseLltSolveReceiptV1)> {
        factor.bind_job(self, cancel).map_err(factor_error)?;
        let mut s = self
            .ctx
            .admission(cancel)
            .map_err(|e| bad(Op::Rhs, IC::Ledger(e)))?;
        s.job(self.key).map_err(|e| bad(Op::Rhs, IC::Ledger(e)))?;
        let b = self
            .bind_source(&mut s, rhs.job, rhs.key, &rhs.owner.inner)
            .map_err(source_error)?;
        drop(s);
        let (n, f, scale, threshold, width, factor_backing, distinct_input) = {
            let d = factor.descriptor();
            let scale = f64::from_bits(d.scale_bits);
            let threshold = f64::from_bits(d.threshold_bits);
            if d.n == 0
                || d.f < d.n
                || !scale.is_finite()
                || scale <= 0.0
                || !threshold.is_finite()
                || threshold != (32.0 * f64::EPSILON) * d.n as f64
            {
                return Err(bad(Op::Factor, IC::Invariant));
            }
            let mut aliases = false;
            for (id, cap) in d.owner_ids.into_iter().zip(d.capacity_bytes) {
                if id == rhs.owner_id() {
                    if cap != rhs.capacity_bytes() {
                        return Err(bad(Op::Rhs, IC::Invariant));
                    }
                    aliases = true;
                }
            }
            let distinct_input = d
                .distinct_backing_bytes
                .checked_add(if aliases {
                    0
                } else {
                    u128::from(rhs.capacity_bytes())
                })
                .ok_or_else(|| bad(Op::Rhs, IC::Representation))?;
            (
                d.n,
                d.f,
                scale,
                threshold,
                d.width,
                d.distinct_backing_bytes,
                distinct_input,
            )
        };
        let _ = threshold;
        let [rows, p] = rhs_shape;
        if rows != n {
            return Err(ingress(
                Op::Rhs,
                IC::Shape,
                Some(u128::from(n)),
                Some(u128::from(rows)),
            ));
        }
        if p == 0 {
            return Err(ingress(Op::Rhs, IC::Shape, Some(1), Some(0)));
        }
        let q = u128::from(n) * u128::from(p);
        if q > u128::from(u64::MAX) {
            return Err(ingress(
                Op::Rhs,
                IC::Representation,
                Some(q),
                Some(u128::from(u64::MAX)),
            ));
        }
        if q != b.len() as u128 {
            return Err(ingress(Op::Rhs, IC::Length, Some(q), Some(b.len() as u128)));
        }
        let bytes = q * 8;
        let cap = (isize::MAX as u128)
            .min(usize::MAX as u128)
            .min(u64::MAX as u128);
        if bytes > cap {
            return Err(ingress(Op::Rhs, IC::Representation, Some(bytes), Some(cap)));
        }
        let work = (5 * u128::from(n) + 2 * u128::from(f - n))
            .checked_mul(u128::from(p))
            .ok_or_else(|| bad(Op::Rhs, IC::Representation))?;
        let nz = usize::try_from(n).map_err(|_| bad(Op::Factor, IC::Representation))?;
        let fz = usize::try_from(f).map_err(|_| bad(Op::Factor, IC::Representation))?;
        let pz = usize::try_from(p).map_err(|_| bad(Op::Rhs, IC::Representation))?;
        let values = factor.factor_values();
        if values.len() != fz {
            return Err(bad(Op::Factor, IC::Invariant));
        }
        let mut completed = None;
        let mut actual = None;
        // Match exactly the pinned plan's sealed width. The common traversal
        // takes original-order output, no widened index array or gather.
        macro_rules! execute {
            ($pp:expr,$qq:expr,$lp:expr,$lr:expr,$ip:expr,$pairs:expr,$width:expr) => {{
                if width != $width
                    || $pp.len() != nz
                    || $qq.len() != nz
                    || $lp.len()
                        != nz
                            .checked_add(1)
                            .ok_or_else(|| bad(Op::Factor, IC::Representation))?
                    || $lr.len() != fz
                    || $ip.len() != nz + 1
                    || $pairs.len()
                        != 2usize
                            .checked_mul(fz - nz)
                            .ok_or_else(|| bad(Op::Factor, IC::Representation))?
                {
                    return Err(bad(Op::Factor, IC::Invariant));
                }
                self.allocate_transaction(
                    q as u64,
                    bytes as u64,
                    work,
                    SolveInit {
                        plan: SolvePlan {
                            p: $pp,
                            lptr: $lp,
                            lrows: $lr,
                            incptr: $ip,
                            pairs: SolvePairs::Flat($pairs),
                            values,
                        },
                        rhs: b,
                        shape: [nz, pz],
                        scale,
                        f: fz,
                        expected_work: work,
                        completed: &mut completed,
                    },
                    cancel,
                    &mut actual,
                )
            }};
        }
        let out = match factor.plan_arrays() {
            ContextSparseArraysV1::Compact {
                p,
                q,
                lptr,
                lrows,
                incptr,
                pairs,
            } => execute!(
                p,
                q,
                lptr,
                lrows,
                incptr,
                pairs,
                ContextSparseIndexWidthV1::CompactU32
            ),
            ContextSparseArraysV1::Wide {
                p,
                q,
                lptr,
                lrows,
                incptr,
                pairs,
            } => execute!(
                p,
                q,
                lptr,
                lrows,
                incptr,
                pairs,
                ContextSparseIndexWidthV1::WideU64
            ),
        }
        .map_err(|e| match e {
            Error::Native { mut ledger, .. } => {
                ledger.requested_capacity = Some(bytes as u64);
                ledger.actual_capacity = actual;
                Error::Native {
                    ledger,
                    requested_bytes: bytes,
                    actual_capacity_bytes: actual,
                    work: completed.map(|v| v.work),
                }
            }
            other => other,
        })?;
        let done = completed.expect("successful native solve initialization receipt");
        let actual = out.receipt.actual_capacity_bytes;
        let receipt = ContextSparseLltSolveReceiptV1 {
            owner: out.receipt.owner,
            shape: rhs_shape,
            requested_elements: q as u64,
            requested_bytes: bytes as u64,
            actual_capacity_elements: actual / 8,
            actual_capacity_bytes: actual,
            initialized_elements: q as u64,
            distinct_input_bytes: distinct_input,
            factor_backing_bytes: factor_backing,
            rhs_backing_bytes: rhs.capacity_bytes(),
            progress: done.progress,
            work: done.work,
        };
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

// Logical fixed metadata roles; all numerical owners are separately charged
// through the actual ledger. The immutable borrowed factor/RHS proof does not
// require a newly allocated composite or numerical buffer.
const fn roles<W: IndexWord + 'static>() -> [usize; 3] {
    let outer = size_of::<ContextInner>()
        + size_of::<JobBudgetV1>()
        + size_of::<PinnedContextSparseLltFactorV1<'static>>()
        + size_of::<PinnedF64V1<'static>>()
        + size_of::<[u128; 12]>()
        + size_of::<[usize; 32]>()
        + size_of::<ContextSparseLltSolveErrorV1>();
    let ingress = outer
        + size_of::<ContextSparseLltDescriptorV1>()
        + size_of::<ContextSparseArraysV1<'static>>()
        + size_of::<JobEntry>() * 2
        + size_of::<OwnerEntry>()
        + size_of::<PinEntry>()
        + size_of::<SourceBindingError>()
        + size_of::<E>() * 2;
    let initialize = outer
        + size_of::<SolveInit<'static, W>>()
        + size_of::<Meter<'static, 'static>>()
        + size_of::<Option<Completed>>()
        + size_of::<ContextSolveCoreErrorV1>()
        + size_of::<ResolvedResourcePolicyV1>() * 2
        + size_of::<JobEntry>() * 2
        + size_of::<ReservationEntry>() * 2
        + size_of::<OwnerEntry>() * 2
        + size_of::<PinEntry>() * 2
        + size_of::<OwnerInner<f64>>()
        + size_of::<Reservation<'static>>()
        + size_of::<NativeBuffer<f64>>()
        + size_of::<Vec<f64>>() * 2
        + size_of::<NativeAllocation<f64>>()
        + size_of::<AllocationReceiptV1>()
        + size_of::<E>() * 3
        + size_of::<Co>() * 2
        + size_of::<[usize; 24]>()
        + size_of::<[u128; 8]>();
    let commit = outer
        + size_of::<Option<Completed>>()
        + size_of::<SolveInit<'static, W>>()
        + size_of::<Reservation<'static>>()
        + size_of::<OwnerInner<f64>>()
        + size_of::<NativeBuffer<f64>>()
        + size_of::<NativeAllocation<f64>>()
        + size_of::<AllocationReceiptV1>()
        + size_of::<ContextSparseLltSolveReceiptV1>()
        + size_of::<ResolvedResourcePolicyV1>()
        + size_of::<JobEntry>() * 2
        + size_of::<ReservationEntry>() * 2
        + size_of::<OwnerEntry>() * 2
        + size_of::<PinEntry>() * 2
        + size_of::<E>() * 2
        + size_of::<[usize; 24]>();
    [ingress, initialize, commit]
}
pub const CONTEXT_SOLVE_METADATA_ROLES_V2: [usize; 3] = roles::<u64>();
const _: () = {
    let a = roles::<u32>();
    let b = roles::<u64>();
    let mut i = 0;
    while i < 3 {
        assert!(a[i] <= SHELL_BYTES as usize && b[i] <= SHELL_BYTES as usize);
        i += 1;
    }
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_native_output_cancel_after_materialization_and_spare_cap_refusal() {
        let cancel = Arc::new(AtomicBool::new(false));
        let limits = ResourceLimitsV1 {
            resident_bytes: 1_000_000,
            work_credits: 1_000_000,
            payload_bytes: 1_000_000,
            disk_bytes: 0,
            workers: 4,
        };
        let ctx = create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(limits),
            LedgerSlotsV1 {
                jobs: 4,
                owners: 32,
                reservations: 16,
                pins: 32,
                metadata_bytes: 1_000_000,
            },
            &cancel,
        )
        .unwrap();
        let job = ctx
            .open_job(
                ResourceLimitsV1 {
                    workers: 1,
                    ..limits
                },
                &cancel,
            )
            .unwrap();
        let (p, _) = job.import_u64(&[0, 1, 2], &cancel).unwrap();
        let (r, _) = job.import_u64(&[0, 1], &cancel).unwrap();
        let (v, _) = job.import_f64(&[2., 3.], &cancel).unwrap();
        let view = job
            .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &r, &v, &cancel)
            .unwrap();
        let (plan, _) = job
            .analyze_sparse_symbolic(
                &view,
                ContextSparseOrderV1::Natural,
                ContextSparseIndexWidthV1::CompactU32,
                None,
                None,
                &cancel,
            )
            .unwrap();
        let pp = job.pin_sparse_symbolic(&plan, &cancel).unwrap();
        let (f, _) = job.factor_sparse_llt(&view, &pp, &cancel).unwrap();
        let factor = job.pin_sparse_llt(&f, &cancel).unwrap();
        let (rhs, _) = job.import_f64(&[2., 3.], &cancel).unwrap();
        let before = ctx.snapshot().unwrap();
        let c = Arc::clone(&cancel);
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |event| {
                if matches!(event, TestPoint::AfterMaterialization) {
                    c.store(true, Ordering::Release);
                }
            }))
        });
        let e = job
            .solve_sparse_llt(&factor, &rhs, [2, 1], &cancel)
            .err()
            .expect("actual cancel");
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        cancel.store(false, Ordering::Release);
        assert!(
            matches!(e,Error::Native{ledger,actual_capacity_bytes:Some(16),work:None,..} if ledger.code==C::Cancelled)
        );
        let after = ctx.snapshot().unwrap();
        assert_eq!(after.committed_bytes, before.committed_bytes);
        assert_eq!(after.pending_bytes, 0);
        assert_eq!(after.live_owners, before.live_owners);
        assert_eq!(after.accepted_allocations, before.accepted_allocations + 1);
        assert_eq!(after.work_spent, before.work_spent);
        // Cancellation at the actual paid core authorization: first normalize
        // push is legal, next charge refuses, private allocation rolls back.
        let before = ctx.snapshot().unwrap();
        let c = Arc::clone(&cancel);
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |event| {
                if matches!(
                    event,
                    TestPoint::ContextSolveAfterCoreCharge { authorized: 1, .. }
                ) {
                    c.store(true, Ordering::Release);
                }
            }))
        });
        let e = job
            .solve_sparse_llt(&factor, &rhs, [2, 1], &cancel)
            .err()
            .expect("paid core cancel");
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        cancel.store(false, Ordering::Release);
        assert!(
            matches!(e,Error::Core(x) if matches!(x.code,ContextSolveCoreCodeV1::Ledger(e) if e.code==C::Cancelled)&&x.work.authorized==1&&x.progress.normalized==1)
        );
        let after = ctx.snapshot().unwrap();
        assert_eq!(after.committed_bytes, before.committed_bytes);
        assert_eq!(after.pending_bytes, 0);
        assert_eq!(after.work_spent, before.work_spent + 4096);
        // Cancellation after actual native commit does not retract output.
        let c = Arc::clone(&cancel);
        let output_ptr = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let ptr_probe = Arc::clone(&output_ptr);
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |event| match event {
                TestPoint::F64AfterNative { ptr, .. } => ptr_probe.store(ptr, Ordering::Release),
                TestPoint::AfterCommit => c.store(true, Ordering::Release),
                _ => {}
            }))
        });
        let (output, receipt) = job
            .solve_sparse_llt(&factor, &rhs, [2, 1], &cancel)
            .unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert!(cancel.load(Ordering::Acquire));
        cancel.store(false, Ordering::Release);
        assert_eq!(
            output.as_slice().as_ptr() as usize,
            output_ptr.load(Ordering::Acquire)
        );
        assert_eq!(receipt.work.authorized, 10);
        drop(output);
        let factor_bytes = factor.descriptor().distinct_backing_bytes as u64;
        let tight = ctx
            .open_job(
                ResourceLimitsV1 {
                    resident_bytes: factor_bytes + 32,
                    workers: 1,
                    ..limits
                },
                &cancel,
            )
            .unwrap();
        let tf = tight.pin_sparse_llt(&f, &cancel).unwrap();
        let tr = tight.pin_f64(&rhs.share(), &cancel).unwrap();
        let before = ctx.snapshot().unwrap();
        TEST_RESERVE_EXTRA.with(|x| x.set(1));
        let e = tight
            .solve_sparse_llt(&tf, &tr, [2, 1], &cancel)
            .err()
            .expect("actual capacity overflow");
        TEST_RESERVE_EXTRA.with(|x| x.set(0));
        assert!(
            matches!(e,Error::Native{ledger,actual_capacity_bytes:Some(24),work:None,..} if ledger.code==C::ResidentLimit&&ledger.layer==Some(L::Job)&&ledger.need==Some(u128::from(factor_bytes+40))&&ledger.cap==Some(u128::from(factor_bytes+32)))
        );
        let after = ctx.snapshot().unwrap();
        assert_eq!(after.committed_bytes, before.committed_bytes);
        assert_eq!(after.pending_bytes, 0);
        assert_eq!(after.live_owners, before.live_owners);
        assert_eq!(after.allocator_attempts, before.allocator_attempts + 1);
        assert_eq!(after.allocator_returns, before.allocator_returns + 1);
        assert_eq!(after.accepted_allocations, before.accepted_allocations);
        assert_eq!(after.work_spent, before.work_spent);
    }
}

#[cfg(test)]
#[path = "context_solve_resource_r.rs"]
mod resource_r;
