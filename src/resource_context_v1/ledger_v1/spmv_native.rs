//! Generic finite native canonical CSC matrix-vector multiplication.
//! One native output; deterministic ascending columns and stored slots.
// Frozen allocation-free typed diagnostic is 176B on x86_64 and is
// explicitly counted in both static control-role proofs.
#![allow(clippy::result_large_err)]
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpmvOperandV1 {
    Matrix,
    Vector,
    Result,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpmvInputCodeV1 {
    ForeignContext,
    WrongJob,
    Length,
    NonFinite,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpmvArithmeticOpV1 {
    Product,
    Add,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpmvInputErrorV1 {
    pub operand: SpmvOperandV1,
    pub code: SpmvInputCodeV1,
    pub operation: Option<SpmvArithmeticOpV1>,
    pub row: Option<u64>,
    pub column: Option<u64>,
    pub slot: Option<u64>,
    pub raw_word: Option<u64>,
    pub need: Option<u128>,
    pub cap: Option<u128>,
    pub requested_bytes: u128,
    pub actual_capacity_bytes: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpmvErrorV1 {
    Ledger(ResourceLedgerErrorV1),
    Input(SpmvInputErrorV1),
}
use SpmvArithmeticOpV1 as Arithmetic;
use SpmvInputCodeV1 as IC;
use SpmvOperandV1 as Op;

fn input(operand: Op, code: IC, requested_bytes: u128) -> SpmvInputErrorV1 {
    SpmvInputErrorV1 {
        operand,
        code,
        operation: None,
        row: None,
        column: None,
        slot: None,
        raw_word: None,
        need: None,
        cap: None,
        requested_bytes,
        actual_capacity_bytes: None,
    }
}
fn ledger_error(mut e: E, requested_bytes: u128, actual: Option<u64>) -> SpmvErrorV1 {
    e.requested_capacity = u64::try_from(requested_bytes).ok();
    e.actual_capacity = actual;
    SpmvErrorV1::Ledger(e)
}
fn represent_bytes(wide: u128) -> R<u64> {
    let cap = (u64::MAX as u128)
        .min(usize::MAX as u128)
        .min(isize::MAX as u128);
    if wide > cap {
        Err(limit(C::Representation, D::ResidentBytes, None, wide, cap))
    } else {
        Ok(wide as u64)
    }
}
fn unavailable(job: &JobBudgetV1) -> SpmvErrorV1 {
    let mut s = job.ctx.cleanup();
    s.health = H::InvariantUnavailable;
    SpmvErrorV1::Ledger(invariant())
}
#[derive(Clone, Copy)]
struct EntrySite {
    row: u64,
    column: u64,
    slot: u64,
}
fn nonfinite(
    op: Arithmetic,
    site: EntrySite,
    raw_word: u64,
    requested_bytes: u64,
    actual: u64,
    _paid_chunk_work: u128,
) -> SpmvErrorV1 {
    #[cfg(test)]
    checkpoint(TestPoint::SpmvNonFinite {
        op,
        row: site.row,
        column: site.column,
        slot: site.slot,
        raw_word,
        paid_chunk_work: _paid_chunk_work,
    });
    SpmvErrorV1::Input(SpmvInputErrorV1 {
        operation: Some(op),
        row: Some(site.row),
        column: Some(site.column),
        slot: Some(site.slot),
        raw_word: Some(raw_word),
        actual_capacity_bytes: Some(actual),
        ..input(Op::Result, IC::NonFinite, requested_bytes as u128)
    })
}

pub(super) struct SpmvStrategy<'a> {
    pub(super) ptr: &'a [u64],
    pub(super) rows: &'a [u64],
    pub(super) values: &'a [f64],
    pub(super) x: &'a [f64],
}
impl NativeInitializer for SpmvStrategy<'_> {
    type Element = f64;
    type Failure = SpmvErrorV1;
    fn ledger(e: E) -> SpmvErrorV1 {
        SpmvErrorV1::Ledger(e)
    }
    fn initialize(
        self,
        job: &JobBudgetV1,
        values: &mut Vec<f64>,
        n: u64,
        actual: u64,
        cancel: &AtomicBool,
    ) -> Result<(), SpmvErrorV1> {
        initialize_output(job, values, n, cancel)?;
        multiply(job, values, self, n, actual, cancel)
    }
}
fn initialize_output(
    job: &JobBudgetV1,
    dest: &mut Vec<f64>,
    n: u64,
    cancel: &AtomicBool,
) -> Result<(), SpmvErrorV1> {
    let mut start = 0_u64;
    while start < n {
        let elems = (n - start).min(256);
        let work = elems as u128;
        #[cfg(test)]
        checkpoint(TestPoint::SpmvBeforeInit { start, elems, work });
        job.debit_work(work, cancel).map_err(SpmvErrorV1::Ledger)?;
        #[cfg(test)]
        checkpoint(TestPoint::SpmvBeforeInitData { start, elems, work });
        #[cfg(test)]
        checkpoint(TestPoint::ActualSpmvInit { start, elems });
        dest.resize((start + elems) as usize, 0.0);
        #[cfg(test)]
        checkpoint(TestPoint::SpmvAfterInit { start, elems, work });
        start += elems;
    }
    Ok(())
}
fn multiply(
    job: &JobBudgetV1,
    dest: &mut [f64],
    source: SpmvStrategy<'_>,
    n: u64,
    actual: u64,
    cancel: &AtomicBool,
) -> Result<(), SpmvErrorV1> {
    multiply_paid(job, dest, source, n, actual, |work| {
        job.debit_work(work, cancel)
    })
}
/// The single canonical CSC RN product/add traversal. The caller supplies
/// a real paid authorization for each bounded group; the destination must
/// already be initialized to +0.0. No allocation, no numerical copy.
pub(super) fn multiply_paid(
    job: &JobBudgetV1,
    dest: &mut [f64],
    source: SpmvStrategy<'_>,
    n: u64,
    actual: u64,
    mut pay: impl FnMut(u128) -> R<()>,
) -> Result<(), SpmvErrorV1> {
    // Output request was representable before native allocation.
    let requested_bytes = n * 8;
    let nnz = source.rows.len() as u64;
    let mut start = 0_u64; // canonical validation proved ptr[0]==0.
    for column in 0..source.x.len() as u64 {
        let work = 2_u128;
        #[cfg(test)]
        checkpoint(TestPoint::SpmvBeforeColumn { column, work });
        pay(work).map_err(SpmvErrorV1::Ledger)?;
        #[cfg(test)]
        checkpoint(TestPoint::SpmvBeforeColumnData { column, work });
        // Exact actual reads after charge; no ptr[0] reread, even empty columns.
        #[cfg(test)]
        checkpoint(TestPoint::ActualSpmvX { column });
        let x = source.x[column as usize];
        #[cfg(test)]
        checkpoint(TestPoint::ActualSpmvPtr { index: column + 1 });
        let end = *source
            .ptr
            .get((column + 1) as usize)
            .ok_or_else(|| unavailable(job))?;
        if end < start || end > nnz {
            return Err(unavailable(job));
        }
        #[cfg(test)]
        checkpoint(TestPoint::SpmvAfterColumnRead {
            column,
            start,
            end,
            x_word: x.to_bits(),
        });
        while start < end {
            let entries = (end - start).min(256);
            let work = 8 * entries as u128;
            #[cfg(test)]
            checkpoint(TestPoint::SpmvBeforeEntries {
                column,
                first_slot: start,
                entries,
                work,
            });
            pay(work).map_err(SpmvErrorV1::Ledger)?;
            #[cfg(test)]
            checkpoint(TestPoint::SpmvBeforeEntriesData {
                column,
                first_slot: start,
                entries,
                work,
            });
            let chunk_end = start + entries;
            for slot in start..chunk_end {
                // Separate ordinary RN multiply and add with independent
                // finite checks. Never read y[row] on a nonfinite product.
                #[cfg(test)]
                checkpoint(TestPoint::ActualSpmvRow { slot });
                let row = source.rows[slot as usize];
                #[cfg(test)]
                checkpoint(TestPoint::ActualSpmvValue { slot });
                let value = *source
                    .values
                    .get(slot as usize)
                    .ok_or_else(|| unavailable(job))?;
                if row >= n {
                    return Err(unavailable(job));
                }
                let site = EntrySite { row, column, slot };
                let product = value * x;
                if !product.is_finite() {
                    return Err(nonfinite(
                        Arithmetic::Product,
                        site,
                        product.to_bits(),
                        requested_bytes,
                        actual,
                        work,
                    ));
                }
                let target = dest.get_mut(row as usize).ok_or_else(|| unavailable(job))?;
                #[cfg(test)]
                checkpoint(TestPoint::ActualSpmvOutputRead { row, slot });
                let sum = *target + product;
                if !sum.is_finite() {
                    return Err(nonfinite(
                        Arithmetic::Add,
                        site,
                        sum.to_bits(),
                        requested_bytes,
                        actual,
                        work,
                    ));
                }
                #[cfg(test)]
                checkpoint(TestPoint::ActualSpmvOutputWrite { row, slot });
                *target = sum;
            }
            #[cfg(test)]
            checkpoint(TestPoint::SpmvAfterEntries {
                column,
                first_slot: start,
                entries,
                work,
            });
            start = chunk_end;
        }
    }
    if start != nnz {
        return Err(unavailable(job));
    }
    Ok(())
}

// Metadata-only consistency checks of the already validated opaque authority.
// No pointer, row, value, or x word is read during preflight.
pub(super) fn matrix_consistent(s: &LedgerState, matrix: &CanonicalCscViewV1<'_>) -> bool {
    let d = matrix.descriptor;
    let ptr_count = d.shape.cols as u128 + 1;
    if matrix.ptr.len() as u128 != ptr_count
        || matrix.rows.len() as u128 != d.nnz as u128
        || matrix.values.len() as u128 != d.nnz as u128
        || d.logical_elements != d.shape.rows as u128 * d.shape.cols as u128
        || d.nnz as u128 > d.logical_elements
        || d.logical_storage_bytes != 8 * (ptr_count + 2 * d.nnz as u128)
    {
        return false;
    }
    // The opaque view borrowed genuine source pins during validation;
    // those borrows remain live. Constant-time owner record checks below
    // are consistency checks only (not authority from descriptive IDs).
    // Do not rescan even the pin table, let alone matrix numerical storage.
    if d.value_owner == d.ptr_owner || d.value_owner == d.row_owner {
        return false;
    }
    for (id, cap) in [
        (d.ptr_owner, d.ptr_capacity_bytes),
        (d.row_owner, d.row_capacity_bytes),
        (d.value_owner, d.value_capacity_bytes),
    ] {
        if !item(&s.owners, id).is_some_and(|o| o.committed && o.capacity == cap) {
            return false;
        }
    }
    let distinct = d.ptr_capacity_bytes as u128
        + if d.ptr_owner == d.row_owner {
            0
        } else {
            d.row_capacity_bytes as u128
        }
        + d.value_capacity_bytes as u128;
    distinct == d.distinct_backing_bytes as u128
}
impl JobBudgetV1 {
    pub fn spmv_csc<'j>(
        &'j self,
        matrix: &CanonicalCscViewV1<'_>,
        x: &PinnedF64V1<'_>,
        cancel: &AtomicBool,
    ) -> Result<(PinnedF64V1<'j>, F64AllocationReceiptV1), SpmvErrorV1> {
        let shape = matrix.descriptor.shape;
        let wide = shape.rows as u128 * 8;
        let ledger = |e| ledger_error(e, wide, None);
        let mut s = self.ctx.admission(cancel).map_err(ledger)?;
        let job = s.job(self.key).map_err(ledger)?;
        if s.pressure_unknown {
            return Err(ledger(pressure()));
        }
        if !Arc::ptr_eq(&self.ctx, &matrix._job.ctx) {
            return Err(SpmvErrorV1::Input(input(
                Op::Matrix,
                IC::ForeignContext,
                wide,
            )));
        }
        if self.key != matrix._job.key {
            return Err(SpmvErrorV1::Input(input(Op::Matrix, IC::WrongJob, wide)));
        }
        if !matrix_consistent(&s, matrix)
            || matrix.descriptor.distinct_backing_bytes > job.stats.pinned_bytes
        {
            s.health = H::InvariantUnavailable;
            return Err(ledger(invariant()));
        }
        let vector = self
            .bind_source(&mut s, x.job, x.key, &x.owner.inner)
            .map_err(|e| match e {
                SourceBindingError::Ledger(e) => ledger(e),
                SourceBindingError::ForeignContext => {
                    SpmvErrorV1::Input(input(Op::Vector, IC::ForeignContext, wide))
                }
                SourceBindingError::WrongJob => {
                    SpmvErrorV1::Input(input(Op::Vector, IC::WrongJob, wide))
                }
            })?;
        if vector.len() as u128 != shape.cols as u128 {
            return Err(SpmvErrorV1::Input(SpmvInputErrorV1 {
                need: Some(shape.cols as u128),
                cap: Some(vector.len() as u128),
                ..input(Op::Vector, IC::Length, wide)
            }));
        }
        let bytes = represent_bytes(wide).map_err(ledger)?;
        let work = shape.rows as u128 + 2 * shape.cols as u128 + 8 * matrix.descriptor.nnz as u128;
        let strategy = SpmvStrategy {
            ptr: matrix.ptr,
            rows: matrix.rows,
            values: matrix.values,
            x: vector,
        };
        drop(s);
        let mut actual = None;
        let out = self
            .allocate_transaction(shape.rows, bytes, work, strategy, cancel, &mut actual)
            .map_err(|e| match e {
                SpmvErrorV1::Ledger(e) => ledger_error(e, wide, actual),
                other => other,
            })?;
        let r = out.receipt;
        let receipt = F64AllocationReceiptV1 {
            owner: r.owner,
            requested_elements: shape.rows,
            requested_bytes: r.requested_bytes,
            actual_capacity_elements: r.actual_capacity_bytes / 8,
            actual_capacity_bytes: r.actual_capacity_bytes,
            initialized_elements: shape.rows,
            work_credits: r.work_credits,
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
// Disjoint preflight role: no output reservation/native buffer/result exists.
// Borrowed view and input descriptors are read as metadata, no copies of data.
const _: () = assert!(
    size_of::<ContextInner>()
        + size_of::<ResolvedResourcePolicyV1>() * 2
        + size_of::<JobEntry>() * 2
        + size_of::<PinEntry>() * 2
        + size_of::<OwnerEntry>() * 2
        + size_of::<JobBudgetV1>()
        + size_of::<CanonicalCscViewV1<'static>>()
        + size_of::<NativeCscDescriptorV1>()
        + size_of::<PinnedF64V1<'static>>()
        + size_of::<SpmvStrategy<'static>>()
        + size_of::<SourceBindingError>() * 2
        + size_of::<E>() * 3
        + size_of::<SpmvErrorV1>() * 2
        + size_of::<[u128; 8]>()
        + size_of::<[usize; 24]>()
        <= SHELL_BYTES as usize
);
// Native output/compute/commit role. Inputs and validated view are borrowed,
// the only new numeric allocation is the common native F64 output buffer.
const _: () = assert!(
    size_of::<ContextInner>()
        + size_of::<ResolvedResourcePolicyV1>() * 2
        + size_of::<JobEntry>() * 2
        + size_of::<ReservationEntry>() * 2
        + size_of::<PinEntry>() * 2
        + size_of::<OwnerEntry>() * 2
        + size_of::<OwnerInner<f64>>()
        + size_of::<NativeBuffer<f64>>()
        + size_of::<Vec<f64>>() * 4
        + size_of::<Reservation<'static>>()
        + size_of::<JobBudgetV1>()
        + size_of::<SpmvStrategy<'static>>() * 2
        + size_of::<EntrySite>() * 2
        + size_of::<E>() * 3
        + size_of::<SpmvErrorV1>() * 2
        + size_of::<AllocationReceiptV1>()
        + size_of::<F64AllocationReceiptV1>()
        + size_of::<NativeAllocation<f64>>()
        + size_of::<PinnedF64V1<'static>>()
        + size_of::<[u128; 8]>()
        + size_of::<[usize; 28]>()
        <= SHELL_BYTES as usize
);

#[cfg(test)]
pub(super) fn actual_spmv_roles() -> (usize, usize) {
    (
        size_of::<ContextInner>()
            + size_of::<ResolvedResourcePolicyV1>() * 2
            + size_of::<JobEntry>() * 2
            + size_of::<PinEntry>() * 2
            + size_of::<OwnerEntry>() * 2
            + size_of::<JobBudgetV1>()
            + size_of::<CanonicalCscViewV1<'static>>()
            + size_of::<NativeCscDescriptorV1>()
            + size_of::<PinnedF64V1<'static>>()
            + size_of::<SpmvStrategy<'static>>()
            + size_of::<SourceBindingError>() * 2
            + size_of::<E>() * 3
            + size_of::<SpmvErrorV1>() * 2
            + size_of::<[u128; 8]>()
            + size_of::<[usize; 24]>(),
        size_of::<ContextInner>()
            + size_of::<ResolvedResourcePolicyV1>() * 2
            + size_of::<JobEntry>() * 2
            + size_of::<ReservationEntry>() * 2
            + size_of::<PinEntry>() * 2
            + size_of::<OwnerEntry>() * 2
            + size_of::<OwnerInner<f64>>()
            + size_of::<NativeBuffer<f64>>()
            + size_of::<Vec<f64>>() * 4
            + size_of::<Reservation<'static>>()
            + size_of::<JobBudgetV1>()
            + size_of::<SpmvStrategy<'static>>() * 2
            + size_of::<EntrySite>() * 2
            + size_of::<E>() * 3
            + size_of::<SpmvErrorV1>() * 2
            + size_of::<AllocationReceiptV1>()
            + size_of::<F64AllocationReceiptV1>()
            + size_of::<NativeAllocation<f64>>()
            + size_of::<PinnedF64V1<'static>>()
            + size_of::<[u128; 8]>()
            + size_of::<[usize; 28]>(),
    )
}
