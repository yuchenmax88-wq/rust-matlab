//! Host-facing reusable native CPQR, full numerical rank only.
#![allow(clippy::result_large_err)] // bounded diagnostic snapshot
use super::array_value::DenseArrayDescriptorV1;
use super::factor_native::{BorrowReason, ShapeRule, borrow_native_matrix};
use super::*;
use crate::matrix::factor_native::NativeAffine;
use crate::matrix::qr_v1 as backend;
use backend::{Context, Coords, Packed, R};
pub use backend::{
    QrArithmeticCountsV1, QrCountsV1, QrErrorV1, QrFactorQuoteV1, QrFactorReceiptV1, QrLimitsV1,
    QrPhaseV1, QrSolveQuoteV1, QrSolveReceiptV1, QrStageV1,
};
use std::sync::atomic::{AtomicBool, Ordering};

struct FactorInner {
    source: Handle,
    source_desc: DenseArrayDescriptorV1,
    packed: Packed,
}
/// Immutable retained source and CPQR factor. Clones share the same factor.
/// This is neither a rank-deficient pseudoinverse nor a condition certificate.
#[derive(Clone)]
pub struct DenseQrFactorV1(Arc<FactorInner>);
impl std::fmt::Debug for DenseQrFactorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DenseQrFactorV1")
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
            BorrowReason::Type => "R_A04_QR_TYPE",
            BorrowReason::Shape => "R_A04_QR_SHAPE",
            BorrowReason::Layout => "R_A04_QR_LAYOUT",
            BorrowReason::ResourceOverflow => "R_A04_QR_RESOURCE_OVERFLOW",
        })
    })
}
fn admit_f(c: &Context, l: QrLimitsV1, q: &QrFactorQuoteV1) -> R<()> {
    backend::admit(
        c,
        l,
        q.resident_bytes,
        q.work,
        q.payload_bytes,
        q.response_bytes,
    )
}
fn admit_s(c: &Context, l: QrLimitsV1, q: &QrSolveQuoteV1) -> R<()> {
    backend::admit(
        c,
        l,
        q.resident_bytes,
        q.work,
        q.payload_bytes,
        q.response_bytes,
    )
}
/// Metadata-only quote: no physical scan, allocation or decomposition.
pub fn factor_quote(a: &Handle) -> R<QrFactorQuoteV1> {
    let c = Context::new(QrStageV1::Factor);
    let (affine, _) = input(a, ShapeRule::Tall, &c)?;
    let q = backend::factor_price(
        &c,
        affine.rows as u64,
        affine.cols as u64,
        affine.owner.len() as u64,
    )?;
    admit_f(&c, QrLimitsV1::default(), &q)?;
    Ok(q)
}
pub fn factor(
    a: &Handle,
    l: QrLimitsV1,
    cancel: &AtomicBool,
) -> R<(DenseQrFactorV1, QrFactorReceiptV1)> {
    factor_with_probe(a, l, &mut |_, _| cancel.load(Ordering::Acquire))
}
fn factor_with_probe(
    a: &Handle,
    l: QrLimitsV1,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
) -> R<(DenseQrFactorV1, QrFactorReceiptV1)> {
    let mut c = Context::new(QrStageV1::Factor);
    c.poll(QrPhaseV1::Entry, Coords::default(), poll)?;
    backend::validate_limits(l, &c)?;
    let (affine, source_desc) = input(a, ShapeRule::Tall, &c)?;
    let q = backend::factor_price(
        &c,
        affine.rows as u64,
        affine.cols as u64,
        affine.owner.len() as u64,
    )?;
    admit_f(&c, l, &q)?;
    c.poll(QrPhaseV1::Admitted, Coords::default(), poll)?;
    let packed = backend::factor_kernel(&affine, &q, &mut c, poll)?;
    if !packed.identity_ok()
        || packed.capacities() != (q.packed_bytes, q.tau_bytes, q.permutation_bytes)
    {
        return Err(c.error(
            "R_A04_QR_FACTOR_IDENTITY",
            QrPhaseV1::Commit,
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
    c.poll(QrPhaseV1::Commit, Coords::default(), poll)?;
    let counts = c.counts;
    if u64::from(counts.polls) > q.poll
        || u64::from(counts.pivots_completed) != q.n
        || u64::from(counts.packed_capacity_bytes) != q.packed_bytes
        || u64::from(counts.tau_capacity_bytes) != q.tau_bytes
        || u64::from(counts.perm_capacity_bytes) != q.permutation_bytes
    {
        return Err(c.error(
            "R_A04_QR_FACTOR_IDENTITY",
            QrPhaseV1::Commit,
            Coords::default(),
            None,
            None,
        ));
    }
    let receipt = QrFactorReceiptV1 {
        counts,
        reserved_work: q.work,
        source_retained_full_bytes: q.source_retained_full_bytes,
        packed_bytes: u64::from(counts.packed_capacity_bytes),
        tau_bytes: u64::from(counts.tau_capacity_bytes),
        permutation_bytes: u64::from(counts.perm_capacity_bytes),
        factor_numeric_resident_bytes: q.resident_bytes,
    };
    Ok((DenseQrFactorV1(Arc::new(pending)), receipt))
}
impl DenseQrFactorV1 {
    pub fn algorithm(&self) -> &'static str {
        backend::ALGORITHM
    }
    pub fn profile(&self) -> &'static str {
        backend::PROFILE
    }
    pub fn m(&self) -> u64 {
        self.0.packed.m() as u64
    }
    pub fn n(&self) -> u64 {
        self.0.packed.n() as u64
    }
    pub fn shape(&self) -> [u64; 2] {
        [self.m(), self.n()]
    }
    pub fn scale(&self) -> f64 {
        self.0.packed.scale()
    }
    pub fn initial_max_norm(&self) -> f64 {
        self.0.packed.initial_max_norm()
    }
    pub fn rank_threshold(&self) -> f64 {
        self.0.packed.rank_threshold()
    }
    pub fn numerical_rank(&self) -> u64 {
        self.n()
    }
    /// Full numerical rank admission does not estimate a condition number.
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
    fn price(&self, b: &Handle, affine: &NativeAffine<'_>, c: &Context) -> R<QrSolveQuoteV1> {
        // Private factor authority and cached source metadata only; no A scan,
        // gather, digest or repack on a repeat solve.
        let packed = &self.0.packed;
        if !packed.identity_ok() || !self.0.source_desc.backing_bytes.is_multiple_of(8) {
            return Err(c.admission("R_A04_QR_FACTOR_IDENTITY"));
        }
        let shared = self.0.source.shares_backing(b);
        let q = backend::solve_price(
            c,
            [self.m(), self.n(), affine.cols as u64],
            [
                self.0.source_desc.backing_bytes / 8,
                affine.owner.len() as u64,
            ],
            shared,
        )?;
        if packed.capacities() != (q.packed_bytes, q.tau_bytes, q.permutation_bytes)
            || shared && q.rhs_full_bytes != q.source_retained_full_bytes
        {
            return Err(c.admission("R_A04_QR_FACTOR_IDENTITY"));
        }
        Ok(q)
    }
    pub fn solve_quote(&self, b: &Handle) -> R<QrSolveQuoteV1> {
        let c = Context::new(QrStageV1::Solve);
        let (affine, _) = input(b, ShapeRule::RhsRows(self.m()), &c)?;
        let q = self.price(b, &affine, &c)?;
        admit_s(&c, QrLimitsV1::default(), &q)?;
        Ok(q)
    }
    /// Returns (X, transformed residual norm), both immutable native F64.
    /// Norms are Q-transformed tail norms, not an exact residual certificate.
    pub fn solve(
        &self,
        b: &Handle,
        l: QrLimitsV1,
        cancel: &AtomicBool,
    ) -> R<((Handle, Handle), QrSolveReceiptV1)> {
        self.solve_with_probe(b, l, &mut |_, _| cancel.load(Ordering::Acquire))
    }
    fn solve_with_probe(
        &self,
        b: &Handle,
        l: QrLimitsV1,
        poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
    ) -> R<((Handle, Handle), QrSolveReceiptV1)> {
        let mut c = Context::new(QrStageV1::Solve);
        c.poll(QrPhaseV1::Entry, Coords::default(), poll)?;
        backend::validate_limits(l, &c)?;
        let (affine, _) = input(b, ShapeRule::RhsRows(self.m()), &c)?;
        let q = self.price(b, &affine, &c)?;
        admit_s(&c, l, &q)?;
        c.poll(QrPhaseV1::Admitted, Coords::default(), poll)?;
        let (x, residuals) = backend::solve_kernel(&self.0.packed, &affine, &q, &mut c, poll)?;
        c.poll(QrPhaseV1::BeforeAdoptX, Coords::default(), poll)?;
        let x_words = x.len() as u32;
        let x = adopt(&[q.n, q.p], x, &c, QrPhaseV1::BeforeAdoptX)?;
        c.counts.output_adopt_scan_words = x_words;
        c.counts.output_adoptions += 1;
        c.poll(QrPhaseV1::AfterAdoptX, Coords::default(), poll)?;
        c.poll(QrPhaseV1::BeforeAdoptResidual, Coords::default(), poll)?;
        let residual_words = residuals.len() as u32;
        let residuals = adopt(&[1, q.p], residuals, &c, QrPhaseV1::BeforeAdoptResidual)?;
        c.counts.residual_adopt_scan_words = residual_words;
        c.counts.residual_adoptions += 1;
        c.poll(QrPhaseV1::AfterAdoptResidual, Coords::default(), poll)?;
        c.poll(QrPhaseV1::Commit, Coords::default(), poll)?;
        let counts = c.counts;
        if u64::from(counts.polls) > q.poll
            || u64::from(counts.staged_columns) != q.p
            || u64::from(counts.scratch_capacity_bytes) != q.scratch_bytes
            || u64::from(counts.x_capacity_bytes) != q.output_bytes
            || u64::from(counts.residual_capacity_bytes) != q.residual_bytes
            || u64::from(counts.output_adopt_scan_words)
                + u64::from(counts.residual_adopt_scan_words)
                != q.adoption
        {
            return Err(c.error(
                "R_A04_QR_RESULT_ADOPT",
                QrPhaseV1::Commit,
                Coords::default(),
                Some("adopt"),
                None,
            ));
        }
        let receipt = QrSolveReceiptV1 {
            counts,
            reserved_work: q.work,
            rhs_owner_shared_with_retained_a: q.rhs_owner_shared_with_retained_a,
            rhs_full_bytes: q.rhs_full_bytes,
            rhs_additional_resident_bytes: q.rhs_additional_resident_bytes,
            scratch_bytes: u64::from(counts.scratch_capacity_bytes),
            output_bytes: u64::from(counts.x_capacity_bytes),
            residual_bytes: u64::from(counts.residual_capacity_bytes),
            solve_numeric_resident_bytes: q.resident_bytes,
        };
        Ok(((x, residuals), receipt))
    }
}
fn adopt(shape: &[u64], values: Vec<f64>, c: &Context, phase: QrPhaseV1) -> R<Handle> {
    let bad = || {
        c.error(
            "R_A04_QR_RESULT_ADOPT",
            phase,
            Coords::default(),
            Some("adopt"),
            None,
        )
    };
    let ptr = values.as_ptr();
    let h = Handle::dense_f64_nd(shape, values).map_err(|_| bad())?;
    if h.array_f64_span().map_err(|_| bad())?.as_ptr() != ptr {
        return Err(bad());
    }
    Ok(h)
}

#[cfg(test)]
mod public_reference_tests;
