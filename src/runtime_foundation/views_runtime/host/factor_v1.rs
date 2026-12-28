//! Host-facing reusable native LU; immutable source and factor ownership.
#![allow(clippy::result_large_err)] // fixed diagnostic snapshot; no heap for errors
use super::array_value::DenseArrayDescriptorV1;
use super::*;
use crate::matrix::factor_v1 as backend;
use backend::{Affine, Context, Coords, L, Packed};
pub use backend::{
    LuCountsPrefixV1, LuErrorV1, LuFactorCountsV1, LuFactorQuoteV1, LuFactorReceiptV1, LuLimitsV1,
    LuPhaseV1, LuSolveCountsV1, LuSolveQuoteV1, LuSolveReceiptV1, LuStageV1,
};
use std::sync::atomic::{AtomicBool, Ordering};

struct FactorInner {
    source: Handle,
    source_desc: DenseArrayDescriptorV1,
    packed: Packed,
}
/// Opaque immutable LU factor with the exact retained original source Handle.
/// A clone shares one factor allocation and never refactors.
#[derive(Clone)]
pub struct DenseLuFactorV1(Arc<FactorInner>);
impl std::fmt::Debug for DenseLuFactorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DenseLuFactorV1")
            .field("algorithm", &self.algorithm())
            .field("shape", &self.shape())
            .field("scale", &self.scale())
            .field("factor_digest", &self.factor_digest())
            .finish()
    }
}
const _: () = assert!(std::mem::size_of::<FactorInner>() <= 512);
const _: () = assert!(std::mem::size_of::<DenseArrayDescriptorV1>() <= 256);

/// Validate raw shape before affine layout, then borrow the full owner once.
/// The existing array_backing gate proves exact initialized native F64 capacity,
/// finite storage policy, affine origin/bounds, and injectivity without scanning.
#[rustfmt::skip] #[cfg(not(feature = "runtime-qr-experimental"))] fn input<'a>(
    h: &'a Handle,
    expected: Option<u64>,
    square: bool,
    c: &Context,
) -> L<(Affine<'a>, DenseArrayDescriptorV1)> {
    let value = h.0.as_ref();
    if !matches!(value, Value::Dense(_) | Value::DenseView(_)) {
        return Err(c.admission("R_A04_TYPE"));
    }
    let policy = Policy::default();
    let shape = value.shape();
    shape
        .checked_array(policy)
        .map_err(|_| c.admission("R_A04_SHAPE"))?;
    let [m, n] = shape.axes() else {
        return Err(c.admission("R_A04_SHAPE"));
    };
    if *m == 0 || *n == 0 || (square && m != n) || expected.is_some_and(|k| k != *m) {
        return Err(c.admission("R_A04_SHAPE"));
    }
    let native_type = match value {
        Value::Dense(d) => d.dtype() == DType::F64 && d.finite_policy(),
        Value::DenseView(v) => v.dtype() == DType::F64 && v.finite_policy(),
        _ => false,
    };
    if !native_type {
        return Err(c.admission("R_A04_TYPE"));
    }
    let (lanes, b) = value
        .array_backing(policy)
        .map_err(|_| c.admission("R_A04_LAYOUT"))?;
    let owner_words =
        u64::try_from(lanes.len()).map_err(|_| c.admission("R_A04_RESOURCE_OVERFLOW"))?;
    if b.shape != shape
        || b.capacity
            != owner_words
                .checked_mul(8)
                .ok_or_else(|| c.admission("R_A04_RESOURCE_OVERFLOW"))?
        || b.backing_shape.logical() != owner_words
    {
        return Err(c.admission("R_A04_LAYOUT"));
    }
    let mut axes = [0; 8];
    axes[..2].copy_from_slice(shape.axes());
    let parent = b.backing_shape.axes();
    let mut parent_axes = [0; 8];
    parent_axes[..parent.len()].copy_from_slice(parent);
    let descriptor = DenseArrayDescriptorV1 {
        rank: 2,
        axes,
        logical: shape.logical(),
        parent_rank: parent.len() as u8,
        parent_axes,
        strides: b.strides,
        offset_elements: b.offset,
        backing_bytes: b.capacity,
        read_only_view: matches!(value, Value::DenseView(_)),
    };
    Ok((
        Affine {
            owner: lanes,
            rows: usize::try_from(*m).map_err(|_| c.admission("R_A04_RESOURCE_OVERFLOW"))?,
            cols: usize::try_from(*n).map_err(|_| c.admission("R_A04_RESOURCE_OVERFLOW"))?,
            offset: b.offset,
            strides: [b.strides[0], b.strides[1]],
        },
        descriptor,
    ))
}
fn admit_f(c: &Context, l: LuLimitsV1, q: &LuFactorQuoteV1) -> L<()> {
    backend::admit(
        c,
        l,
        q.resident_bytes,
        q.work,
        q.payload_bytes,
        q.response_bytes,
    )
}
fn admit_s(c: &Context, l: LuLimitsV1, q: &LuSolveQuoteV1) -> L<()> {
    backend::admit(
        c,
        l,
        q.resident_bytes,
        q.work,
        q.payload_bytes,
        q.response_bytes,
    )
}
/// Metadata-only admission and exact logical resource quote; no finite scan.
pub fn factor_quote(a: &Handle) -> L<LuFactorQuoteV1> {
    let c = Context::new(LuStageV1::Factor);
    let l = LuLimitsV1::default();
    let (affine, _) = input(a, None, true, &c)?;
    let q = backend::factor_price(&c, affine.rows as u64, affine.owner.len() as u64)?;
    admit_f(&c, l, &q)?;
    Ok(q)
}
/// Compute one ordinary LU factor with transactional publish only at Commit.
pub fn factor(
    a: &Handle,
    l: LuLimitsV1,
    cancel: &AtomicBool,
) -> L<(DenseLuFactorV1, LuFactorReceiptV1)> {
    factor_with_probe(a, l, &mut |_, _| cancel.load(Ordering::Acquire))
}
fn factor_with_probe(
    a: &Handle,
    l: LuLimitsV1,
    poll: &mut impl FnMut(LuPhaseV1, Coords) -> bool,
) -> L<(DenseLuFactorV1, LuFactorReceiptV1)> {
    let mut c = Context::new(LuStageV1::Factor);
    c.poll(LuPhaseV1::Entry, Coords::default(), poll)?;
    backend::validate_limits(l, &c)?;
    let (affine, source_desc) = input(a, None, true, &c)?;
    let q = backend::factor_price(&c, affine.rows as u64, affine.owner.len() as u64)?;
    admit_f(&c, l, &q)?;
    c.poll(LuPhaseV1::Admitted, Coords::default(), poll)?;
    let packed = backend::factor_kernel(&affine, &q, &mut c, poll)?;
    if !packed.identity_ok() || packed.capacities() != (q.packed_bytes, q.pivot_bytes) {
        return Err(c.error(
            "R_A04_FACTOR_IDENTITY",
            LuPhaseV1::Commit,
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
    c.poll(LuPhaseV1::Commit, Coords::default(), poll)?;
    let counts = *c.f();
    if counts.polls != q.poll {
        return Err(c.error(
            "R_A04_FACTOR_IDENTITY",
            LuPhaseV1::Commit,
            Coords::default(),
            None,
            None,
        ));
    }
    let receipt = LuFactorReceiptV1 {
        counts,
        reserved_work: q.work,
        source_retained_full_bytes: q.source_retained_full_bytes,
        packed_bytes: counts.packed_capacity_bytes,
        pivot_bytes: counts.pivot_capacity_bytes,
        factor_numeric_resident_bytes: q.resident_bytes,
    };
    Ok((DenseLuFactorV1(Arc::new(pending)), receipt))
}
impl DenseLuFactorV1 {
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
    pub fn eps(&self) -> f64 {
        self.0.packed.eps()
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
    pub fn source_same_handle(&self, source: &Handle) -> bool {
        self.0.source.same_handle(source)
    }
    pub fn source_shares_backing(&self, source: &Handle) -> bool {
        self.0.source.shares_backing(source)
    }
    pub fn source_handle(&self) -> Handle {
        self.0.source.clone()
    }
    fn price(&self, b: &Handle, affine: &Affine<'_>, c: &Context) -> L<LuSolveQuoteV1> {
        // Constant-sized private authority check only. Never borrow/scan/hash A.
        let packed = &self.0.packed;
        if !packed.identity_ok() || !self.0.source_desc.backing_bytes.is_multiple_of(8) {
            return Err(c.admission("R_A04_FACTOR_IDENTITY"));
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
        if packed.capacities() != (q.packed_bytes, q.pivot_bytes)
            || shared && q.rhs_full_bytes != q.source_retained_full_bytes
        {
            return Err(c.admission("R_A04_FACTOR_IDENTITY"));
        }
        Ok(q)
    }
    /// Metadata-only quote for a new right-hand side, with actual owner dedup.
    pub fn solve_quote(&self, b: &Handle) -> L<LuSolveQuoteV1> {
        let c = Context::new(LuStageV1::Solve);
        let (affine, _) = input(b, Some(self.n()), false, &c)?;
        let q = self.price(b, &affine, &c)?;
        admit_s(&c, LuLimitsV1::default(), &q)?;
        Ok(q)
    }
    /// Replay the existing immutable factor. No A argument or refactor.
    pub fn solve(
        &self,
        b: &Handle,
        l: LuLimitsV1,
        cancel: &AtomicBool,
    ) -> L<(Handle, LuSolveReceiptV1)> {
        self.solve_with_probe(b, l, &mut |_, _| cancel.load(Ordering::Acquire))
    }
    fn solve_with_probe(
        &self,
        b: &Handle,
        l: LuLimitsV1,
        poll: &mut impl FnMut(LuPhaseV1, Coords) -> bool,
    ) -> L<(Handle, LuSolveReceiptV1)> {
        let mut c = Context::new(LuStageV1::Solve);
        c.poll(LuPhaseV1::Entry, Coords::default(), poll)?;
        backend::validate_limits(l, &c)?;
        let (affine, _) = input(b, Some(self.n()), false, &c)?;
        let q = self.price(b, &affine, &c)?;
        admit_s(&c, l, &q)?;
        c.poll(LuPhaseV1::Admitted, Coords::default(), poll)?;
        let x = backend::solve_kernel(&self.0.packed, &affine, &q, &mut c, poll)?;
        c.poll(LuPhaseV1::BeforeAdopt, Coords::default(), poll)?;
        // Existing native constructor scans the output once and explicitly
        // checks that it adopts the same exact-capacity Vec storage.
        let ptr = x.as_ptr();
        let words = x.len() as u64;
        let out = Handle::dense_f64_nd(&[q.n, q.p], x).map_err(|_| {
            c.error(
                "R_A04_RESULT_ADOPT",
                LuPhaseV1::BeforeAdopt,
                Coords::default(),
                Some("adopt"),
                None,
            )
        })?;
        c.s().output_adopt_finite_scan = words;
        c.s().output_adoptions += 1;
        if out
            .array_f64_span()
            .map_err(|_| {
                c.error(
                    "R_A04_RESULT_ADOPT",
                    LuPhaseV1::BeforeAdopt,
                    Coords::default(),
                    Some("adopt"),
                    None,
                )
            })?
            .as_ptr()
            != ptr
        {
            return Err(c.error(
                "R_A04_RESULT_ADOPT",
                LuPhaseV1::BeforeAdopt,
                Coords::default(),
                Some("adopt"),
                None,
            ));
        }
        c.poll(LuPhaseV1::Commit, Coords::default(), poll)?;
        let counts = *c.s();
        if counts.polls != q.poll
            || counts.output_capacity_bytes != q.output_bytes
            || counts.output_adopt_finite_scan != q.output_adopt_finite_scan
        {
            return Err(c.error(
                "R_A04_RESULT_ADOPT",
                LuPhaseV1::Commit,
                Coords::default(),
                Some("adopt"),
                None,
            ));
        }
        let receipt = LuSolveReceiptV1 {
            counts,
            reserved_work: q.work,
            rhs_owner_shared_with_retained_a: q.rhs_owner_shared_with_retained_a,
            rhs_full_bytes: q.rhs_full_bytes,
            rhs_additional_resident_bytes: q.rhs_additional_resident_bytes,
            output_bytes: counts.output_capacity_bytes,
            solve_numeric_resident_bytes: q.resident_bytes,
        };
        Ok((out, receipt))
    }
}

#[cfg(test)]
mod tests;

#[cfg(feature = "runtime-qr-experimental")]
fn input<'a>(
    h: &'a Handle,
    expected: Option<u64>,
    square: bool,
    c: &Context,
) -> L<(Affine<'a>, DenseArrayDescriptorV1)> {
    use super::factor_native::{BorrowReason, ShapeRule, borrow_native_matrix};
    let rule = if square {
        ShapeRule::Square
    } else if let Some(k) = expected {
        ShapeRule::RhsRows(k)
    } else {
        return Err(c.admission("R_A04_SHAPE"));
    };
    borrow_native_matrix(h, rule).map_err(|r| {
        c.admission(match r {
            BorrowReason::Type => "R_A04_TYPE",
            BorrowReason::Shape => "R_A04_SHAPE",
            BorrowReason::Layout => "R_A04_LAYOUT",
            BorrowReason::ResourceOverflow => "R_A04_RESOURCE_OVERFLOW",
        })
    })
}

#[cfg(feature = "runtime-condition-experimental")]
#[allow(dead_code)]
impl DenseLuFactorV1 {
    pub(crate) fn normalized_lu_column_price(
        &self,
        direction: backend::NormalizedLuDirectionV1,
    ) -> Result<backend::NormalizedLuColumnQuoteV1, backend::NormalizedLuBoundaryErrorV1> {
        backend::normalized_lu_column_price(&self.0.packed, direction)
    }

    pub(crate) fn apply_normalized_lu_column(
        &self,
        direction: backend::NormalizedLuDirectionV1,
        col: &mut [f64],
        work_cap: u64,
        poll: &mut impl FnMut(backend::NormalizedLuColumnEventV1) -> bool,
    ) -> Result<backend::NormalizedLuColumnReceiptV1, backend::NormalizedLuColumnErrorV1> {
        backend::apply_normalized_lu_column(&self.0.packed, direction, col, work_cap, poll)
    }
}

#[cfg(feature = "runtime-lu-condition-experimental")]
impl DenseLuFactorV1 {
    pub(super) fn condition_source(
        &self,
    ) -> Result<(Affine<'_>, DenseArrayDescriptorV1, (u64, u64)), super::factor_native::BorrowReason>
    {
        use super::factor_native::{ShapeRule, borrow_native_matrix};
        let (a, d) = borrow_native_matrix(&self.0.source, ShapeRule::Square)?;
        Ok((a, d, self.0.packed.capacities()))
    }
}
