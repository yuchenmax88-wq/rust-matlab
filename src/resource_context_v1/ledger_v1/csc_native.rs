//! Borrowed native canonical CSC authority with metered validation.
//! No allocation, densification, sorting, implicit zero removal or owner adoption.
// Frozen allocation-free diagnostic is 128B on x86_64; its whole role is
// explicitly covered by the static proof below.
#![allow(clippy::result_large_err)]
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CscShapeV1 {
    pub rows: u64,
    pub cols: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeCscDescriptorV1 {
    pub shape: CscShapeV1,
    pub logical_elements: u128,
    pub nnz: u64,
    pub logical_storage_bytes: u128,
    pub ptr_owner: ResourceOwnerIdV1,
    pub row_owner: ResourceOwnerIdV1,
    pub value_owner: ResourceOwnerIdV1,
    pub ptr_capacity_bytes: u64,
    pub row_capacity_bytes: u64,
    pub value_capacity_bytes: u64,
    pub distinct_backing_bytes: u64,
}
/// Validated immutable view borrows the exact same-job source pins for its
/// lifetime. No independently forgeable validation marker or new owner.
pub struct CanonicalCscViewV1<'a> {
    pub(super) _job: &'a JobBudgetV1,
    pub(super) descriptor: NativeCscDescriptorV1,
    pub(super) ptr: &'a [u64],
    pub(super) rows: &'a [u64],
    pub(super) values: &'a [f64],
    pub(super) ptr_pin: &'a PinnedU64V1<'a>,
    pub(super) row_pin: &'a PinnedU64V1<'a>,
    pub(super) value_pin: &'a PinnedF64V1<'a>,
}
impl CanonicalCscViewV1<'_> {
    pub fn descriptor(&self) -> NativeCscDescriptorV1 {
        self.descriptor
    }
    pub fn col_ptr(&self) -> &[u64] {
        self.ptr
    }
    pub fn row_idx(&self) -> &[u64] {
        self.rows
    }
    pub fn values(&self) -> &[f64] {
        self.values
    }
}
/// An immutable canonical value sealed by actual validation. The three owners,
/// and the origin job key, are private: a public descriptor cannot confer authority.
#[derive(Clone)]
pub struct TrackedCanonicalCscV1 {
    job: Key,
    descriptor: NativeCscDescriptorV1,
    ptr: TrackedU64V1,
    rows: TrackedU64V1,
    values: TrackedF64V1,
}
impl std::fmt::Debug for TrackedCanonicalCscV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TrackedCanonicalCscV1")
            .field("descriptor", &self.descriptor)
            .finish()
    }
}
impl PartialEq for TrackedCanonicalCscV1 {
    fn eq(&self, other: &Self) -> bool {
        self.same_owner(other)
    }
}
impl Eq for TrackedCanonicalCscV1 {}
impl TrackedCanonicalCscV1 {
    pub fn descriptor(&self) -> NativeCscDescriptorV1 {
        self.descriptor
    }
    pub fn same_owner(&self, other: &Self) -> bool {
        self.job == other.job
            && self.descriptor == other.descriptor
            && self.ptr.same_owner(&other.ptr)
            && self.rows.same_owner(&other.rows)
            && self.values.same_owner(&other.values)
    }
}
impl CanonicalCscViewV1<'_> {
    /// Share precisely the actual validated pins. No new numerical owner or scan.
    pub fn share(&self) -> TrackedCanonicalCscV1 {
        TrackedCanonicalCscV1 {
            job: self._job.key,
            descriptor: self.descriptor,
            ptr: self.ptr_pin.share(),
            rows: self.row_pin.share(),
            values: self.value_pin.share(),
        }
    }
}
/// The three genuine same-job pins own the lifetime of a reborrowed view.
pub struct PinnedCanonicalCscV1<'j> {
    job: &'j JobBudgetV1,
    descriptor: NativeCscDescriptorV1,
    ptr: PinnedU64V1<'j>,
    rows: PinnedU64V1<'j>,
    values: PinnedF64V1<'j>,
}
impl PinnedCanonicalCscV1<'_> {
    pub fn view(&self) -> CanonicalCscViewV1<'_> {
        CanonicalCscViewV1 {
            _job: self.job,
            descriptor: self.descriptor,
            ptr: self.ptr.as_slice(),
            rows: self.rows.as_slice(),
            values: self.values.as_slice(),
            ptr_pin: &self.ptr,
            row_pin: &self.rows,
            value_pin: &self.values,
        }
    }
}
impl JobBudgetV1 {
    /// Reauthenticate a previously validated immutable source in its original
    /// live job. Same-context different jobs do not inherit this authority.
    pub fn pin_canonical_csc<'j>(
        &'j self,
        source: &TrackedCanonicalCscV1,
        cancel: &AtomicBool,
    ) -> Result<PinnedCanonicalCscV1<'j>, CscErrorV1> {
        {
            let s = self.ctx.admission(cancel).map_err(CscErrorV1::Ledger)?;
            s.job(self.key).map_err(CscErrorV1::Ledger)?;
            if !Arc::ptr_eq(&self.ctx, &source.ptr.inner.ctx)
                || !Arc::ptr_eq(&self.ctx, &source.rows.inner.ctx)
                || !Arc::ptr_eq(&self.ctx, &source.values.inner.ctx)
            {
                return Err(CscErrorV1::Input(input(Op::Shape, IC::ForeignContext)));
            }
            if self.key != source.job {
                return Err(CscErrorV1::Input(input(Op::Shape, IC::WrongJob)));
            }
        }
        // Genuine pin guards unwind any partial acquisition on refusal/cancel.
        let pins = PinnedCanonicalCscV1 {
            job: self,
            descriptor: source.descriptor,
            ptr: self
                .pin_u64(&source.ptr, cancel)
                .map_err(CscErrorV1::Ledger)?,
            rows: self
                .pin_u64(&source.rows, cancel)
                .map_err(CscErrorV1::Ledger)?,
            values: self
                .pin_f64(&source.values, cancel)
                .map_err(CscErrorV1::Ledger)?,
        };
        {
            let view = pins.view();
            let mut s = self.ctx.admission(cancel).map_err(CscErrorV1::Ledger)?;
            let job = s.job(self.key).map_err(CscErrorV1::Ledger)?;
            let d = view.descriptor;
            let ptr = self
                .bind_source(&mut s, pins.ptr.job, pins.ptr.key, &pins.ptr.owner.inner)
                .map_err(|e| binding_error(e, Op::Pointer))?;
            let rows = self
                .bind_source(&mut s, pins.rows.job, pins.rows.key, &pins.rows.owner.inner)
                .map_err(|e| binding_error(e, Op::RowIndex))?;
            let values = self
                .bind_source(
                    &mut s,
                    pins.values.job,
                    pins.values.key,
                    &pins.values.owner.inner,
                )
                .map_err(|e| binding_error(e, Op::Values))?;
            if !std::ptr::eq(ptr, view.ptr)
                || !std::ptr::eq(rows, view.rows)
                || !std::ptr::eq(values, view.values)
                || [
                    pins.ptr.owner_id(),
                    pins.rows.owner_id(),
                    pins.values.owner_id(),
                ] != [d.ptr_owner, d.row_owner, d.value_owner]
                || [
                    pins.ptr.capacity_bytes(),
                    pins.rows.capacity_bytes(),
                    pins.values.capacity_bytes(),
                ] != [
                    d.ptr_capacity_bytes,
                    d.row_capacity_bytes,
                    d.value_capacity_bytes,
                ]
                || d.distinct_backing_bytes > job.stats.pinned_bytes
                || !super::spmv_native::matrix_consistent(&s, &view)
            {
                s.health = H::InvariantUnavailable;
                return Err(CscErrorV1::Ledger(invariant()));
            }
        }
        check_cancel(cancel).map_err(CscErrorV1::Ledger)?;
        Ok(pins)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CscOperandV1 {
    Pointer,
    RowIndex,
    Values,
    Shape,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CscInputCodeV1 {
    ForeignContext,
    WrongJob,
    CountOverflow,
    Length,
    StoredExceedsLogical,
    PointerStart,
    PointerEnd,
    PointerOrder,
    PointerRange,
    RowRange,
    RowOrder,
    NonFinite,
    ExplicitZero,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CscInputErrorV1 {
    pub operand: CscOperandV1,
    pub code: CscInputCodeV1,
    pub index: Option<u64>,
    pub column: Option<u64>,
    pub raw_word: Option<u64>,
    pub need: Option<u128>,
    pub cap: Option<u128>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CscErrorV1 {
    Ledger(ResourceLedgerErrorV1),
    Input(CscInputErrorV1),
}
use CscInputCodeV1 as IC;
use CscOperandV1 as Op;
fn input(operand: Op, code: IC) -> CscInputErrorV1 {
    CscInputErrorV1 {
        operand,
        code,
        index: None,
        column: None,
        raw_word: None,
        need: None,
        cap: None,
    }
}
fn count_error(operand: Op, code: IC, need: u128, cap: u128) -> CscErrorV1 {
    CscErrorV1::Input(CscInputErrorV1 {
        need: Some(need),
        cap: Some(cap),
        ..input(operand, code)
    })
}
fn structure(operand: Op, code: IC, index: u64, column: Option<u64>, raw_word: u64) -> CscErrorV1 {
    CscErrorV1::Input(CscInputErrorV1 {
        index: Some(index),
        column,
        raw_word: Some(raw_word),
        ..input(operand, code)
    })
}
fn binding_error(e: SourceBindingError, operand: Op) -> CscErrorV1 {
    match e {
        SourceBindingError::Ledger(e) => CscErrorV1::Ledger(e),
        SourceBindingError::ForeignContext => CscErrorV1::Input(input(operand, IC::ForeignContext)),
        SourceBindingError::WrongJob => CscErrorV1::Input(input(operand, IC::WrongJob)),
    }
}

// Private common validation phase classification is available in production
// only to define which exact metered traversal is occurring; test hooks
// emit the independent physical-read evidence separately.
#[derive(Clone, Copy)]
enum Phase {
    PointerChunk,
    ColumnEnd,
    RowChunk,
    ValueChunk,
}
#[cfg(test)]
impl Phase {
    fn test(self) -> CscScanPhase {
        match self {
            Self::PointerChunk => CscScanPhase::PointerChunk,
            Self::ColumnEnd => CscScanPhase::ColumnEnd,
            Self::RowChunk => CscScanPhase::RowChunk,
            Self::ValueChunk => CscScanPhase::ValueChunk,
        }
    }
}
// Phase/coordinates are only consumed by private test hooks; the real
// production debit uses work, and the native traversal uses explicit indices.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy)]
struct ScanChunk {
    phase: Phase,
    index: u64,
    column: Option<u64>,
    elements: u64,
    work: u128,
}
impl ScanChunk {
    fn debit(
        self,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
        prepaid: &mut u128,
    ) -> Result<(), CscErrorV1> {
        #[cfg(test)]
        checkpoint(TestPoint::CscBeforeChunk {
            phase: self.phase.test(),
            index: self.index,
            column: self.column,
            elements: self.elements,
            work: self.work,
        });
        job.debit_work(self.work, cancel)
            .map_err(CscErrorV1::Ledger)?;
        // The actual complete scan costs less than 2^68 (u64 counts).
        // Retain each genuine debit before any subsequent read or hook.
        *prepaid += self.work;
        #[cfg(test)]
        checkpoint(TestPoint::CscBeforeData {
            phase: self.phase.test(),
            index: self.index,
            column: self.column,
            elements: self.elements,
            work: self.work,
        });
        Ok(())
    }
    fn after(self) {
        #[cfg(test)]
        checkpoint(TestPoint::CscAfterChunk {
            phase: self.phase.test(),
            index: self.index,
            column: self.column,
            elements: self.elements,
            work: self.work,
        });
    }
    fn actual_read(self, _index: u64) {
        #[cfg(test)]
        checkpoint(TestPoint::CscActualRead {
            phase: self.phase.test(),
            index: _index,
            column: self.column,
        });
    }
}

impl JobBudgetV1 {
    /// Validates three genuine same-job pins. Work is metered; existing
    /// immutable native owners are borrowed, not cloned or charged again.
    pub fn validate_csc<'a>(
        &'a self,
        shape: CscShapeV1,
        ptr: &'a PinnedU64V1<'_>,
        rows: &'a PinnedU64V1<'_>,
        values: &'a PinnedF64V1<'_>,
        cancel: &AtomicBool,
    ) -> Result<CanonicalCscViewV1<'a>, CscErrorV1> {
        self.validate_csc_accounted(shape, ptr, rows, values, cancel)
            .map(|(view, _)| view)
    }
    // One actual scan and only a successfully completed debit scalar.
    pub(crate) fn validate_csc_accounted<'a>(
        &'a self,
        shape: CscShapeV1,
        ptr: &'a PinnedU64V1<'_>,
        rows: &'a PinnedU64V1<'_>,
        values: &'a PinnedF64V1<'_>,
        cancel: &AtomicBool,
    ) -> Result<(CanonicalCscViewV1<'a>, u128), CscErrorV1> {
        let mut prepaid = 0_u128;
        let view =
            self.validate_csc_accounted_into(shape, ptr, rows, values, cancel, &mut prepaid)?;
        Ok((view, prepaid))
    }
    // The caller owns the zero-initialized actual debit prefix. All public
    // validation paths share this exact scan, including errors/cancellation.
    pub(super) fn validate_csc_accounted_into<'a>(
        &'a self,
        shape: CscShapeV1,
        ptr: &'a PinnedU64V1<'_>,
        rows: &'a PinnedU64V1<'_>,
        values: &'a PinnedF64V1<'_>,
        cancel: &AtomicBool,
        prepaid: &mut u128,
    ) -> Result<CanonicalCscViewV1<'a>, CscErrorV1> {
        let mut s = self.ctx.admission(cancel).map_err(CscErrorV1::Ledger)?;
        let job = s.job(self.key).map_err(CscErrorV1::Ledger)?;
        // Existing-source work is permitted even under observed pressure latch.
        let ptr_words = self
            .bind_source(&mut s, ptr.job, ptr.key, &ptr.owner.inner)
            .map_err(|e| binding_error(e, Op::Pointer))?;
        let row_words = self
            .bind_source(&mut s, rows.job, rows.key, &rows.owner.inner)
            .map_err(|e| binding_error(e, Op::RowIndex))?;
        let value_words = self
            .bind_source(&mut s, values.job, values.key, &values.owner.inner)
            .map_err(|e| binding_error(e, Op::Values))?;
        let ptr_count = shape.cols as u128 + 1;
        if ptr_count > u64::MAX as u128 {
            return Err(count_error(
                Op::Pointer,
                IC::CountOverflow,
                ptr_count,
                u64::MAX as u128,
            ));
        }
        // Matching an actual slice length also proves usize addressability.
        if ptr_words.len() as u128 != ptr_count {
            return Err(count_error(
                Op::Pointer,
                IC::Length,
                ptr_count,
                ptr_words.len() as u128,
            ));
        }
        let nnz = row_words.len() as u64;
        if value_words.len() as u128 != nnz as u128 {
            return Err(count_error(
                Op::Values,
                IC::Length,
                nnz as u128,
                value_words.len() as u128,
            ));
        }
        let logical_elements = shape.rows as u128 * shape.cols as u128;
        if nnz as u128 > logical_elements {
            return Err(count_error(
                Op::Shape,
                IC::StoredExceedsLogical,
                nnz as u128,
                logical_elements,
            ));
        }
        let ptr_cap = ptr.capacity_bytes();
        let row_cap = rows.capacity_bytes();
        let value_cap = values.capacity_bytes();
        let distinct = ptr_cap as u128
            + if ptr.owner.same_owner(&rows.owner) {
                0
            } else {
                row_cap as u128
            }
            + value_cap as u128;
        // Every distinct source already has a real local pin. This sum must
        // be bounded by current distinct pinned numeric bytes.
        if distinct > job.stats.pinned_bytes as u128 {
            s.health = H::InvariantUnavailable;
            return Err(CscErrorV1::Ledger(invariant()));
        }
        let descriptor = NativeCscDescriptorV1 {
            shape,
            logical_elements,
            nnz,
            logical_storage_bytes: 8 * (ptr_count + 2 * nnz as u128),
            ptr_owner: ptr.owner_id(),
            row_owner: rows.owner_id(),
            value_owner: values.owner_id(),
            ptr_capacity_bytes: ptr_cap,
            row_capacity_bytes: row_cap,
            value_capacity_bytes: value_cap,
            distinct_backing_bytes: distinct as u64,
        };
        // All terms are bounded u64 counts widened before arithmetic; the
        // exact maximum is far below u128.MAX.
        let work = 2 * ptr_count + shape.cols as u128 + 4 * nnz as u128;
        s.work(job, work, &s.active_policy)
            .map_err(CscErrorV1::Ledger)?;
        drop(s);
        validate_pointers(self, ptr_words, nnz, cancel, prepaid)?;
        validate_rows(self, shape, ptr_words, row_words, cancel, prepaid)?;
        validate_values(self, value_words, cancel, prepaid)?;
        #[cfg(test)]
        checkpoint(TestPoint::CscBeforeView);
        check_cancel(cancel).map_err(CscErrorV1::Ledger)?;
        Ok(CanonicalCscViewV1 {
            _job: self,
            descriptor,
            ptr: ptr_words,
            rows: row_words,
            values: value_words,
            ptr_pin: ptr,
            row_pin: rows,
            value_pin: values,
        })
    }
}
fn validate_pointers(
    job: &JobBudgetV1,
    ptr: &[u64],
    nnz: u64,
    cancel: &AtomicBool,
    prepaid: &mut u128,
) -> Result<(), CscErrorV1> {
    let len = ptr.len() as u64;
    let mut start = 0_u64;
    let mut previous = 0_u64;
    while start < len {
        let elements = (len - start).min(256);
        let end = start + elements;
        let chunk = ScanChunk {
            phase: Phase::PointerChunk,
            index: start,
            column: None,
            elements,
            work: 2 * elements as u128,
        };
        chunk.debit(job, cancel, prepaid)?;
        for index in start..end {
            chunk.actual_read(index);
            let value = ptr[index as usize];
            if index == 0 && value != 0 {
                return Err(structure(Op::Pointer, IC::PointerStart, index, None, value));
            }
            if value > nnz {
                return Err(structure(Op::Pointer, IC::PointerRange, index, None, value));
            }
            if index != 0 && value < previous {
                return Err(structure(Op::Pointer, IC::PointerOrder, index, None, value));
            }
            if index == len - 1 && value != nnz {
                return Err(structure(Op::Pointer, IC::PointerEnd, index, None, value));
            }
            previous = value;
        }
        chunk.after();
        start = end;
    }
    Ok(())
}
fn validate_rows(
    job: &JobBudgetV1,
    shape: CscShapeV1,
    ptr: &[u64],
    rows: &[u64],
    cancel: &AtomicBool,
    prepaid: &mut u128,
) -> Result<(), CscErrorV1> {
    let mut start = 0_u64;
    for column in 0..shape.cols {
        // Start is previous validated end, so exactly one pointer reread/column.
        let index = column + 1;
        let end_chunk = ScanChunk {
            phase: Phase::ColumnEnd,
            index,
            column: Some(column),
            elements: 1,
            work: 1,
        };
        end_chunk.debit(job, cancel, prepaid)?;
        end_chunk.actual_read(index);
        let end = ptr[index as usize];
        end_chunk.after();
        let mut previous = None;
        while start < end {
            let elements = (end - start).min(256);
            let chunk_end = start + elements;
            let chunk = ScanChunk {
                phase: Phase::RowChunk,
                index: start,
                column: Some(column),
                elements,
                work: 2 * elements as u128,
            };
            chunk.debit(job, cancel, prepaid)?;
            for index in start..chunk_end {
                chunk.actual_read(index);
                let value = rows[index as usize];
                if value >= shape.rows {
                    return Err(structure(
                        Op::RowIndex,
                        IC::RowRange,
                        index,
                        Some(column),
                        value,
                    ));
                }
                if previous.is_some_and(|p| value <= p) {
                    return Err(structure(
                        Op::RowIndex,
                        IC::RowOrder,
                        index,
                        Some(column),
                        value,
                    ));
                }
                previous = Some(value);
            }
            chunk.after();
            start = chunk_end;
        }
    }
    Ok(())
}
fn validate_values(
    job: &JobBudgetV1,
    values: &[f64],
    cancel: &AtomicBool,
    prepaid: &mut u128,
) -> Result<(), CscErrorV1> {
    let len = values.len() as u64;
    let mut start = 0_u64;
    while start < len {
        let elements = (len - start).min(256);
        let end = start + elements;
        let chunk = ScanChunk {
            phase: Phase::ValueChunk,
            index: start,
            column: None,
            elements,
            work: 2 * elements as u128,
        };
        chunk.debit(job, cancel, prepaid)?;
        for index in start..end {
            chunk.actual_read(index);
            let value = values[index as usize];
            if !value.is_finite() {
                return Err(structure(
                    Op::Values,
                    IC::NonFinite,
                    index,
                    None,
                    value.to_bits(),
                ));
            }
            if value == 0.0 {
                return Err(structure(
                    Op::Values,
                    IC::ExplicitZero,
                    index,
                    None,
                    value.to_bits(),
                ));
            }
        }
        chunk.after();
        start = end;
    }
    Ok(())
}
// CSC validation is a separate read-only role: no allocation, native buffer,
// pending owner, or publication receipt. Count context, active accounting
// and source binding records, borrowed source guards, descriptor/view/error
// copies, scan chunk and bounded scalar metadata.
pub(crate) const CSC_VALIDATION_METADATA_BYTES_V1: usize = size_of::<ContextInner>()
    + size_of::<ResolvedResourcePolicyV1>() * 2
    + size_of::<JobEntry>() * 2
    + size_of::<PinEntry>() * 2
    + size_of::<OwnerEntry>() * 2
    + size_of::<JobBudgetV1>()
    + size_of::<PinnedU64V1<'static>>() * 2
    + size_of::<PinnedF64V1<'static>>()
    + size_of::<NativeCscDescriptorV1>() * 2
    + size_of::<(CanonicalCscViewV1<'static>, u128)>()
    + size_of::<u128>()
    + size_of::<&mut u128>()
    + size_of::<CscShapeV1>()
    + size_of::<SourceBindingError>() * 2
    + size_of::<E>() * 3
    + size_of::<CscErrorV1>() * 2
    + size_of::<ScanChunk>() * 2
    + size_of::<[u128; 8]>()
    + size_of::<[usize; 24]>();
const _: () = assert!(CSC_VALIDATION_METADATA_BYTES_V1 <= SHELL_BYTES as usize);

/// Actual fixed repin/rebind shell: retained pin wrapper and borrowed view,
/// one pin acquisition or ledger consistency/diagnostic phase at a time.
pub(crate) const NATIVE_CSC_REPIN_ROLE: usize = size_of::<PinnedCanonicalCscV1>()
    + size_of::<CanonicalCscViewV1>()
    + size_of::<NativeCscDescriptorV1>()
    + size_of::<&TrackedCanonicalCscV1>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + size_of::<ContextInner>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<JobEntry>()
    + size_of::<PinEntry>()
    + size_of::<OwnerEntry>()
    + 2 * size_of::<E>()
    + 2 * size_of::<CscErrorV1>()
    + size_of::<SourceBindingError>()
    + size_of::<[ResourceOwnerIdV1; 3]>()
    + size_of::<[u64; 3]>()
    + size_of::<&[u64]>() * 2
    + size_of::<&[f64]>()
    + size_of::<R<PinnedU64V1>>()
    + size_of::<R<PinnedF64V1>>();

const _: () = assert!(NATIVE_CSC_REPIN_ROLE <= SHELL_BYTES as usize);

#[cfg(test)]
#[path = "n7a1_csc_repin_exact_role_r.rs"]
mod n7a1_csc_repin_exact_role_r;
