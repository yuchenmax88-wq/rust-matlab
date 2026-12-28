//! Opaque native reusable SPD Cholesky host API.
#![allow(clippy::result_large_err)] // fixed typed diagnostic snapshots
use super::array_value::DenseArrayDescriptorV1;
use super::factor_native::{BorrowReason, ShapeRule, borrow_native_matrix};
use super::*;
use crate::matrix::chol_v1 as backend;
use crate::matrix::factor_native::NativeAffine;
pub use backend::{
    CholArithmeticCountsV1, CholCountsV1, CholErrorV1, CholFactorQuoteV1, CholFactorReceiptV1,
    CholLimitsV1, CholPhaseV1, CholSolveQuoteV1, CholSolveReceiptV1, CholStageV1,
};
use backend::{Context, Coords, Packed, R};
use std::sync::atomic::{AtomicBool, Ordering};

struct FactorInner {
    source: Handle,
    source_desc: DenseArrayDescriptorV1,
    packed: Packed,
}
/// Immutable lower-packed factor and exact original source owner. Clones share
/// the factor. SPD acceptance is this ordinary finite arithmetic profile,
/// not a certified pivot or condition-number bound.
#[derive(Clone)]
pub struct DenseCholeskyFactorV1(Arc<FactorInner>);
impl std::fmt::Debug for DenseCholeskyFactorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DenseCholeskyFactorV1")
            .field("algorithm", &self.algorithm())
            .field("shape", &self.shape())
            .field("scale", &self.scale())
            .field("factor_digest", &self.factor_digest())
            .finish()
    }
}
const _: () = assert!(std::mem::size_of::<FactorInner>() <= 640);
const _: () = assert!(std::mem::size_of::<DenseArrayDescriptorV1>() <= 256);
fn input<'a>(
    h: &'a Handle,
    rule: ShapeRule,
    c: &Context,
) -> R<(NativeAffine<'a>, DenseArrayDescriptorV1)> {
    borrow_native_matrix(h, rule).map_err(|e| {
        c.admission(match e {
            BorrowReason::Type => "R_A04_CHOL_TYPE",
            BorrowReason::Shape => "R_A04_CHOL_SHAPE",
            BorrowReason::Layout => "R_A04_CHOL_LAYOUT",
            BorrowReason::ResourceOverflow => "R_A04_CHOL_RESOURCE_OVERFLOW",
        })
    })
}
fn admit_f(c: &Context, l: CholLimitsV1, q: &CholFactorQuoteV1) -> R<()> {
    backend::admit(
        c,
        l,
        q.resident_bytes,
        q.work,
        q.payload_bytes,
        q.response_bytes,
    )
}
fn admit_s(c: &Context, l: CholLimitsV1, q: &CholSolveQuoteV1) -> R<()> {
    backend::admit(
        c,
        l,
        q.resident_bytes,
        q.work,
        q.payload_bytes,
        q.response_bytes,
    )
}
/// Shape/owner/resource admission only. No scan, allocation or factor.
pub fn factor_quote(a: &Handle) -> R<CholFactorQuoteV1> {
    let c = Context::new(CholStageV1::Factor);
    let (affine, _) = input(a, ShapeRule::Square, &c)?;
    let q = backend::factor_price(&c, affine.rows as u64, affine.owner.len() as u64)?;
    admit_f(&c, CholLimitsV1::default(), &q)?;
    Ok(q)
}
pub fn factor(
    a: &Handle,
    l: CholLimitsV1,
    cancel: &AtomicBool,
) -> R<(DenseCholeskyFactorV1, CholFactorReceiptV1)> {
    factor_with_probe(a, l, &mut |_, _| cancel.load(Ordering::Acquire))
}
fn factor_with_probe(
    a: &Handle,
    l: CholLimitsV1,
    poll: &mut impl FnMut(CholPhaseV1, Coords) -> bool,
) -> R<(DenseCholeskyFactorV1, CholFactorReceiptV1)> {
    let mut c = Context::new(CholStageV1::Factor);
    c.poll(CholPhaseV1::Entry, Coords::default(), poll)?;
    backend::validate_limits(l, &c)?;
    let (affine, source_desc) = input(a, ShapeRule::Square, &c)?;
    let q = backend::factor_price(&c, affine.rows as u64, affine.owner.len() as u64)?;
    admit_f(&c, l, &q)?;
    c.poll(CholPhaseV1::Admitted, Coords::default(), poll)?;
    let packed = backend::factor_kernel(&affine, &q, &mut c, poll)?;
    if !packed.identity_ok() || packed.capacity() != q.packed_bytes {
        return Err(c.error(
            "R_A04_CHOL_FACTOR_IDENTITY",
            CholPhaseV1::Commit,
            Coords::default(),
            None,
            None,
        ));
    }
    let pending = FactorInner {
        source: a.clone(),
        source_desc,
        packed,
    };
    c.poll(CholPhaseV1::Commit, Coords::default(), poll)?;
    let counts = c.counts;
    if u64::from(counts.polls) != q.poll
        || u64::from(counts.pivots_completed) != q.n
        || u64::from(counts.packed_capacity_bytes) != q.packed_bytes
        || u64::from(counts.factor_cells_completed) != q.packed_bytes / 8
    {
        return Err(c.error(
            "R_A04_CHOL_FACTOR_IDENTITY",
            CholPhaseV1::Commit,
            Coords::default(),
            None,
            None,
        ));
    }
    let receipt = CholFactorReceiptV1 {
        counts,
        reserved_work: q.work,
        source_retained_full_bytes: q.source_retained_full_bytes,
        packed_bytes: u64::from(counts.packed_capacity_bytes),
        factor_numeric_resident_bytes: q.resident_bytes,
    };
    Ok((DenseCholeskyFactorV1(Arc::new(pending)), receipt))
}
impl DenseCholeskyFactorV1 {
    pub fn algorithm(&self) -> &'static str {
        backend::ALGORITHM
    }
    pub fn profile(&self) -> &'static str {
        backend::PROFILE
    }
    pub fn n(&self) -> u64 {
        self.0.packed.n() as u64
    }
    pub fn shape(&self) -> [u64; 2] {
        [self.n(), self.n()]
    }
    pub fn scale(&self) -> f64 {
        self.0.packed.scale()
    }
    pub fn threshold(&self) -> f64 {
        self.0.packed.threshold()
    }
    pub fn condition_status(&self) -> &'static str {
        "not_estimated"
    }
    pub fn source_digest(&self) -> [u8; 32] {
        self.0.packed.source_digest()
    }
    pub fn factor_digest(&self) -> [u8; 32] {
        self.0.packed.factor_digest()
    }
    pub fn source_descriptor(&self) -> DenseArrayDescriptorV1 {
        self.0.source_desc
    }
    pub fn source_same_handle(&self, h: &Handle) -> bool {
        self.0.source.same_handle(h)
    }
    pub fn source_shares_backing(&self, h: &Handle) -> bool {
        self.0.source.shares_backing(h)
    }
    pub fn source_handle(&self) -> Handle {
        self.0.source.clone()
    }
    fn price(&self, b: &Handle, affine: &NativeAffine<'_>, c: &Context) -> R<CholSolveQuoteV1> {
        // Retained source metadata and actual owner identity; never rescan or hash A.
        if !self.0.packed.identity_ok() || !self.0.source_desc.backing_bytes.is_multiple_of(8) {
            return Err(c.admission("R_A04_CHOL_FACTOR_IDENTITY"));
        }
        let shared = self.0.source.shares_backing(b);
        let q = backend::solve_price(
            c,
            self.n(),
            affine.cols as u64,
            self.0.source_desc.backing_bytes / 8,
            affine.owner.len() as u64,
            shared,
        )?;
        if self.0.packed.capacity() != q.packed_bytes
            || shared && q.rhs_full_bytes != q.source_retained_full_bytes
        {
            return Err(c.admission("R_A04_CHOL_FACTOR_IDENTITY"));
        }
        Ok(q)
    }
    pub fn solve_quote(&self, b: &Handle) -> R<CholSolveQuoteV1> {
        let c = Context::new(CholStageV1::Solve);
        let (affine, _) = input(b, ShapeRule::RhsRows(self.n()), &c)?;
        let q = self.price(b, &affine, &c)?;
        admit_s(&c, CholLimitsV1::default(), &q)?;
        Ok(q)
    }
    /// One fresh canonical column-major native output, only at Commit.
    pub fn solve(
        &self,
        b: &Handle,
        l: CholLimitsV1,
        cancel: &AtomicBool,
    ) -> R<(Handle, CholSolveReceiptV1)> {
        self.solve_with_probe(b, l, &mut |_, _| cancel.load(Ordering::Acquire))
    }
    fn solve_with_probe(
        &self,
        b: &Handle,
        l: CholLimitsV1,
        poll: &mut impl FnMut(CholPhaseV1, Coords) -> bool,
    ) -> R<(Handle, CholSolveReceiptV1)> {
        let mut c = Context::new(CholStageV1::Solve);
        c.poll(CholPhaseV1::Entry, Coords::default(), poll)?;
        backend::validate_limits(l, &c)?;
        let (affine, _) = input(b, ShapeRule::RhsRows(self.n()), &c)?;
        let q = self.price(b, &affine, &c)?;
        admit_s(&c, l, &q)?;
        c.poll(CholPhaseV1::Admitted, Coords::default(), poll)?;
        let x = backend::solve_kernel(&self.0.packed, &affine, &q, &mut c, poll)?;
        c.poll(CholPhaseV1::BeforeAdoptX, Coords::default(), poll)?;
        let words = x.len() as u32;
        let ptr = x.as_ptr();
        let bad = || {
            c.error(
                "R_A04_CHOL_RESULT_ADOPT",
                CholPhaseV1::BeforeAdoptX,
                Coords::default(),
                Some("adopt"),
                None,
            )
        };
        let out = Handle::dense_f64_nd(&[q.n, q.p], x).map_err(|_| bad())?;
        if out.array_f64_span().map_err(|_| bad())?.as_ptr() != ptr {
            return Err(bad());
        }
        c.counts.output_adopt_scan_words = words;
        c.counts.output_adoptions += 1;
        c.poll(CholPhaseV1::AfterAdoptX, Coords::default(), poll)?;
        c.poll(CholPhaseV1::Commit, Coords::default(), poll)?;
        let counts = c.counts;
        if u64::from(counts.polls) != q.poll
            || u64::from(counts.staged_columns) != q.p
            || u64::from(counts.output_adopt_scan_words) != q.adoption
            || u64::from(counts.x_capacity_bytes) != q.output_bytes
        {
            return Err(c.error(
                "R_A04_CHOL_RESULT_ADOPT",
                CholPhaseV1::Commit,
                Coords::default(),
                Some("adopt"),
                None,
            ));
        }
        let receipt = CholSolveReceiptV1 {
            counts,
            reserved_work: q.work,
            rhs_owner_shared_with_retained_a: q.rhs_owner_shared_with_retained_a,
            rhs_full_bytes: q.rhs_full_bytes,
            rhs_additional_resident_bytes: q.rhs_additional_resident_bytes,
            output_bytes: u64::from(counts.x_capacity_bytes),
            solve_numeric_resident_bytes: q.resident_bytes,
        };
        Ok((out, receipt))
    }
}

#[cfg(test)]
mod public_reference_tests;

#[cfg(feature = "runtime-condition-experimental")]
#[allow(dead_code)] // private prerequisite; no estimator or public caller yet
impl DenseCholeskyFactorV1 {
    pub(crate) fn normalized_column_price(
        &self,
    ) -> Result<backend::NormalizedColumnQuoteV1, backend::NormalizedColumnBoundaryErrorV1> {
        backend::normalized_column_price(&self.0.packed)
    }

    pub(crate) fn apply_normalized_column(
        &self,
        scratch: &mut [f64],
        work_cap: u64,
        poll: &mut impl FnMut(backend::NormalizedColumnEventV1) -> bool,
    ) -> Result<backend::NormalizedColumnReceiptV1, backend::NormalizedColumnErrorV1> {
        backend::apply_normalized_column(&self.0.packed, scratch, work_cap, poll)
    }
}
#[cfg(feature = "runtime-condition-experimental")]
impl DenseCholeskyFactorV1 {
    pub(super) fn condition_source(
        &self,
    ) -> Result<(NativeAffine<'_>, DenseArrayDescriptorV1, u64), BorrowReason> {
        let (a, d) = borrow_native_matrix(&self.0.source, ShapeRule::Square)?;
        Ok((a, d, self.0.packed.capacity()))
    }
}
