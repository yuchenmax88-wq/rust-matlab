//! Native v10 checked static layouts. Runtime uses the same actual StridedLayout.
use super::*;
use crate::value_foundation::views::{StridedLayout, ViewReject};
use array_static::ArrayTransform;
pub(super) const POLICY: Policy = Policy {
    max_axis: u64::MAX,
    max_logical: u64::MAX,
    max_dense: u64::MAX,
    max_nnz: u64::MAX,
    max_payload: u64::MAX,
    max_validation: u64::MAX,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct NativeLayout {
    pub layout: StridedLayout,
    pub backing_len: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct NativeInputSpec {
    pub desc: Desc,
    pub layout: Option<NativeLayout>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NativeBindingPolicy {
    FreshInputsFrozen,
    #[allow(dead_code)]
    SessionMutable,
}
#[derive(Clone, Debug)]
pub(super) struct NativeSignature {
    pub specs: Vec<NativeInputSpec>,
    pub binding: NativeBindingPolicy,
    pub gemm_profile: GemmProfile,
}
fn addressable(n: u64) -> bool {
    u128::from(n) * 8
        <= (isize::MAX as u128)
            .min(usize::MAX as u128)
            .min(u64::MAX as u128)
}
pub(super) fn from_shape(shape: Shape, s: Span) -> R<NativeLayout> {
    let n = shape.logical();
    if !addressable(n) {
        return Err(err("R_ND_SHAPE", s));
    }
    let layout = StridedLayout::canonical(shape, n).map_err(|e| map_layout(e, s))?;
    Ok(NativeLayout {
        layout,
        backing_len: n,
    })
}
fn descriptor(layout: NativeLayout) -> Desc {
    Desc {
        kind: Kind::DenseF64,
        shape: layout.layout.shape,
        nnz: 0,
    }
}
pub(super) fn canonical(layout: NativeLayout) -> bool {
    layout.backing_len == layout.layout.shape.logical()
        && StridedLayout::canonical(layout.layout.shape, layout.backing_len)
            .is_ok_and(|l| l == layout.layout)
}
pub(super) fn require_canonical(layout: NativeLayout, s: Span) -> R<()> {
    if !canonical(layout) {
        return Err(err("R_ND_MATERIALIZE_REQUIRED", s));
    }
    Ok(())
}
fn canonical_rank_shape(
    d: &crate::resource_context_v1::ledger_v1::NativeDenseQrRankedDescriptorV2,
) -> bool {
    use crate::resource_context_v1::ledger_v1::QrRankReasonV2::*;
    let (m, n) = (d.common.m, d.common.n);
    let rank = d.rank.numerical_rank;
    m > 0
        && n > 0
        && match d.rank.rank_reason {
            FullColumnRank => m >= n && rank == n,
            FullRowRank => m < n && rank == m,
            Threshold => rank < m.min(n),
            ZeroScale => rank == 0,
        }
}
pub(super) fn actual(value: &Value, s: Span) -> R<NativeInputSpec> {
    if let Some(owners) = value.native_complex_owners() {
        let shape = value.shape();
        let n = shape.logical();
        let bytes = n.checked_mul(16).ok_or(err("R_NATIVE_COMPLEX_SHAPE", s))?;
        if owners
            .iter()
            .any(|o| o.len() != n || o.capacity_bytes() < bytes / 2)
        {
            return Err(err("R_IR_TYPE", s));
        }
        return Ok(NativeInputSpec {
            desc: Desc {
                kind: Kind::DenseC64,
                shape,
                nnz: 0,
            },
            layout: None,
        });
    }

    if let Value::TrackedCsc(shape, owner) = value {
        let d = owner.descriptor();
        if shape.axes() != [d.shape.rows, d.shape.cols] {
            return Err(err("R_IR_TYPE", s));
        }
        return Ok(NativeInputSpec {
            desc: Desc {
                kind: Kind::CscF64,
                shape: *shape,
                nnz: d.nnz,
            },
            layout: None,
        });
    }
    if let Value::TrackedLu(shape, owner) = value {
        let d = owner.descriptor();
        if shape.axes() != [d.source.shape.rows, d.source.shape.cols] {
            return Err(err("R_IR_TYPE", s));
        }
        return Ok(NativeInputSpec {
            desc: Desc {
                kind: Kind::CscLuFactor,
                shape: *shape,
                nnz: d.source.nnz,
            },
            layout: None,
        });
    }
    if let Value::TrackedDenseLu(shape, owner) = value {
        let d = owner.descriptor();
        if shape.axes() != [d.n, d.n] {
            return Err(err("R_IR_TYPE", s));
        }
        return Ok(NativeInputSpec {
            desc: Desc {
                kind: Kind::DenseLuFactor,
                shape: *shape,
                nnz: 0,
            },
            layout: None,
        });
    }
    if let Value::TrackedDenseChol(shape, owner) = value {
        let d = owner.descriptor();
        if shape.axes() != [d.n, d.n] {
            return Err(err("R_IR_TYPE", s));
        }
        return Ok(NativeInputSpec {
            desc: Desc {
                kind: Kind::DenseCholFactor,
                shape: *shape,
                nnz: 0,
            },
            layout: None,
        });
    }
    if let Value::TrackedDenseQr(shape, owner) = value {
        let d = owner.descriptor();
        if shape.axes() != [d.m, d.n] {
            return Err(err("R_IR_TYPE", s));
        }
        return Ok(NativeInputSpec {
            desc: Desc {
                kind: Kind::DenseQrFactor,
                shape: *shape,
                nnz: 0,
            },
            layout: None,
        });
    }
    if let Value::TrackedDenseQrRanked(shape, owner) = value {
        let d = owner.descriptor();
        if shape.axes() != [d.common.m, d.common.n] || !canonical_rank_shape(&d) {
            return Err(err("R_IR_TYPE", s));
        }
        return Ok(NativeInputSpec {
            desc: Desc {
                kind: Kind::DenseQrFactor,
                shape: *shape,
                nnz: 0,
            },
            layout: None,
        });
    }
    if let Value::TrackedDenseQrCod(shape, owner) = value {
        let d = owner.descriptor();
        if shape.axes() != [d.primary.common.m, d.primary.common.n]
            || !canonical_rank_shape(&d.primary)
            || match d.secondary {
                Some(s) => {
                    d.primary.rank.numerical_rank == 0
                        || s.m != d.primary.common.n
                        || s.n != d.primary.rank.numerical_rank
                }
                None => d.primary.rank.numerical_rank != 0,
            }
        {
            return Err(err("R_IR_TYPE", s));
        }
        return Ok(NativeInputSpec {
            desc: Desc {
                kind: Kind::DenseQrCodFactor,
                shape: *shape,
                nnz: 0,
            },
            layout: None,
        });
    }
    if let Value::TrackedQrResult(shape, owner) = value {
        let d = owner.descriptor();
        if shape.axes() != d.output_shape {
            return Err(err("R_IR_TYPE", s));
        }
        return Ok(NativeInputSpec {
            desc: Desc {
                kind: Kind::DenseQrResult,
                shape: *shape,
                nnz: 0,
            },
            layout: None,
        });
    }
    let (d, layout) = value.native_parts().ok_or(err("R_ND_LAYOUT", s))?;
    let owner = d.tracked_f64_owner().ok_or(err("R_ND_LAYOUT", s))?;
    let layout = NativeLayout {
        layout,
        backing_len: owner.len(),
    };
    Ok(NativeInputSpec {
        desc: descriptor(layout),
        layout: Some(layout),
    })
}
fn map_layout(e: ViewReject, s: Span) -> Failure {
    use crate::value_foundation::Reject;
    err(
        match e {
            ViewReject::Value(Reject::Rank) => "R_ND_RANK",
            ViewReject::Value(Reject::ShapeOverflow | Reject::Length) => "R_ND_SHAPE",
            ViewReject::Value(Reject::Index) | ViewReject::Slice => "R_ND_INDEX",
            ViewReject::Permutation => "R_ND_PERMUTE",
            ViewReject::Broadcast => "R_ND_BROADCAST",
            ViewReject::Reshape => "R_ND_RESHAPE_SHAPE",
            ViewReject::Overflow => "R_ND_LAYOUT_OVERFLOW",
            _ => "R_ND_LAYOUT",
        },
        s,
    )
}
pub(super) fn transform(l: NativeLayout, t: ArrayTransform, s: Span) -> R<NativeLayout> {
    let backing = l.backing_len;
    let old = l.layout;
    if matches!(t, ArrayTransform::Materialize) {
        return from_shape(old.shape, s);
    }
    let next = match t {
        ArrayTransform::Slice {
            axis,
            start,
            len,
            step,
        } => old.slice(usize::from(axis), start, len, step, POLICY, backing),
        ArrayTransform::Permute { rank, order } => {
            let rank = usize::from(rank);
            if rank > 8 || order[rank..].iter().any(|&x| x != 0) {
                return Err(err("R_ND_PERMUTE", s));
            }
            let mut expanded = [0usize; 8];
            for (a, &b) in expanded.iter_mut().zip(&order) {
                *a = usize::from(b);
            }
            old.permute(&expanded[..rank], POLICY, backing)
        }
        ArrayTransform::Reshape { shape } => old.reshape(shape.axes(), POLICY, backing),
        ArrayTransform::Broadcast { shape } => old.broadcast_to(shape.axes(), POLICY, backing),
        ArrayTransform::Materialize => unreachable!(),
    }
    .map_err(|e| map_layout(e, s))?;
    Ok(NativeLayout {
        layout: next,
        backing_len: backing,
    })
}
fn opaque_scope(d: Desc) -> &'static str {
    if d.kind == Kind::DenseC64 {
        "R_NATIVE_COMPLEX_SCOPE"
    } else if d.kind == Kind::DenseQrCodFactor {
        "R_NATIVE_DENSE_QR_COD_SCOPE"
    } else if matches!(d.kind, Kind::DenseQrFactor | Kind::DenseQrResult) {
        "R_NATIVE_DENSE_QR_SCOPE"
    } else if d.kind == Kind::DenseCholFactor {
        "R_NATIVE_DENSE_CHOL_SCOPE"
    } else if d.kind == Kind::DenseLuFactor {
        "R_NATIVE_DENSE_LU_SCOPE"
    } else {
        "R_NATIVE_CSC_SCOPE"
    }
}
pub(super) fn infer(
    op: &Op,
    prior: &[Inst],
    sig: &NativeSignature,
    s: Span,
) -> R<(Desc, Option<NativeLayout>)> {
    let get = |i: usize| {
        let i = reg(prior, i, s)?;
        i.native_layout.ok_or(err(opaque_scope(i.desc), s))
    };
    let layout = match op {
        Op::Input(i) => {
            let sp = sig.specs.get(*i).ok_or(err("R_IR_INPUT", s))?;
            if sp.desc.kind == Kind::DenseC64 {
                if sig.binding != NativeBindingPolicy::FreshInputsFrozen
                    || sig.gemm_profile != GemmProfile::OrdinaryF64V1
                {
                    return Err(err("R_NATIVE_COMPLEX_SCOPE", s));
                }
                if sp.layout.is_some()
                    || sp.desc.nnz != 0
                    || Shape::new(sp.desc.shape.axes(), POLICY).ok() != Some(sp.desc.shape)
                    || !addressable(sp.desc.shape.logical())
                    || sp.desc.shape.logical().checked_mul(16).is_none()
                {
                    return Err(err("R_IR_TYPE", s));
                }
                return Ok((sp.desc, None));
            }
            if sp.desc.kind == Kind::CscF64 {
                if sp.layout.is_some()
                    || sp.desc.shape.axes().len() != 2
                    || Shape::new(sp.desc.shape.axes(), POLICY).ok() != Some(sp.desc.shape)
                {
                    return Err(err("R_IR_TYPE", s));
                }
                // Stored count exceeds logical extent is rejected by the actual
                // canonical validator on input, not by an invented scan here.
                return Ok((sp.desc, None));
            }
            let layout = sp.layout.ok_or(err("R_IR_TYPE", s))?;
            if descriptor(layout) != sp.desc || !addressable(layout.backing_len) {
                return Err(err("R_IR_TYPE", s));
            }
            layout
                .layout
                .validate(layout.backing_len)
                .map_err(|e| map_layout(e, s))?;
            layout
        }
        Op::NativeDenseLu(matrix) => {
            let code = "R_NATIVE_DENSE_LU_SCOPE";
            if sig.binding != NativeBindingPolicy::FreshInputsFrozen
                || sig.gemm_profile != GemmProfile::OrdinaryF64V1
                || sig.specs.iter().any(|sp| sp.desc.kind == Kind::CscF64)
            {
                return Err(err(code, s));
            }
            let d = reg(prior, *matrix, s)?;
            let layout = d.native_layout.ok_or(err(code, s))?;
            if !canonical(layout)
                || d.desc.shape.axes().len() != 2
                || d.desc.dims().0 == 0
                || d.desc.dims().0 != d.desc.dims().1
            {
                return Err(err("R_NATIVE_DENSE_LU_SHAPE", s));
            }
            let ctx =
                crate::matrix::factor_v1::Context::new(crate::matrix::factor_v1::LuStageV1::Factor);
            crate::matrix::factor_v1::factor_price(&ctx, d.desc.dims().0, layout.backing_len)
                .map_err(|_| err("R_NATIVE_DENSE_LU_SHAPE", s))?;
            return Ok((
                Desc {
                    kind: Kind::DenseLuFactor,
                    ..d.desc
                },
                None,
            ));
        }
        Op::NativeDenseSolve {
            matrix,
            factor,
            rhs,
        } => {
            let code = "R_NATIVE_DENSE_LU_SCOPE";
            if sig.binding != NativeBindingPolicy::FreshInputsFrozen
                || sig.gemm_profile != GemmProfile::OrdinaryF64V1
                || sig.specs.iter().any(|sp| sp.desc.kind == Kind::CscF64)
            {
                return Err(err(code, s));
            }
            let d = reg(prior, *matrix, s)?;
            let f = reg(prior, *factor, s)?;
            let b = reg(prior, *rhs, s)?;
            if f.desc.kind != Kind::DenseLuFactor || !matches!(f.op, Op::NativeDenseLu(..)) {
                return Err(err(code, s));
            }
            let a = d.native_layout.ok_or(err(code, s))?;
            let bl = b.native_layout.ok_or(err(code, s))?;
            if !canonical(a)
                || !canonical(bl)
                || d.desc.shape != f.desc.shape
                || d.desc.shape.axes().len() != 2
                || b.desc.shape.axes().len() != 2
                || b.desc.dims().0 != d.desc.dims().0
                || b.desc.dims().1 == 0
            {
                return Err(err("R_NATIVE_DENSE_LU_SHAPE", s));
            }
            let ctx =
                crate::matrix::factor_v1::Context::new(crate::matrix::factor_v1::LuStageV1::Solve);
            crate::matrix::factor_v1::solve_price(
                &ctx,
                d.desc.dims().0,
                b.desc.dims().1,
                a.backing_len,
                bl.backing_len,
                false,
            )
            .map_err(|_| err("R_NATIVE_DENSE_LU_SHAPE", s))?;
            from_shape(b.desc.shape, s)?
        }
        Op::NativeDenseChol(matrix) => {
            let code = "R_NATIVE_DENSE_CHOL_SCOPE";
            if sig.binding != NativeBindingPolicy::FreshInputsFrozen
                || sig.gemm_profile != GemmProfile::OrdinaryF64V1
                || sig.specs.iter().any(|sp| sp.desc.kind == Kind::CscF64)
            {
                return Err(err(code, s));
            }
            let d = reg(prior, *matrix, s)?;
            let layout = d.native_layout.ok_or(err(code, s))?;
            if !canonical(layout)
                || d.desc.shape.axes().len() != 2
                || d.desc.dims().0 == 0
                || d.desc.dims().0 != d.desc.dims().1
            {
                return Err(err("R_NATIVE_DENSE_CHOL_SHAPE", s));
            }
            let ctx = crate::matrix::chol_v1::Context::<u64>::new(
                crate::matrix::chol_v1::CholStageV1::Factor,
            );
            crate::matrix::chol_v1::factor_price(&ctx, d.desc.dims().0, layout.backing_len)
                .map_err(|_| err("R_NATIVE_DENSE_CHOL_SHAPE", s))?;
            return Ok((
                Desc {
                    kind: Kind::DenseCholFactor,
                    ..d.desc
                },
                None,
            ));
        }
        Op::NativeDenseCholSolve {
            matrix,
            factor,
            rhs,
        } => {
            let code = "R_NATIVE_DENSE_CHOL_SCOPE";
            if sig.binding != NativeBindingPolicy::FreshInputsFrozen
                || sig.gemm_profile != GemmProfile::OrdinaryF64V1
                || sig.specs.iter().any(|sp| sp.desc.kind == Kind::CscF64)
            {
                return Err(err(code, s));
            }
            let d = reg(prior, *matrix, s)?;
            let f = reg(prior, *factor, s)?;
            let b = reg(prior, *rhs, s)?;
            if f.desc.kind != Kind::DenseCholFactor || !matches!(f.op, Op::NativeDenseChol(..)) {
                return Err(err(code, s));
            }
            let a = d.native_layout.ok_or(err(code, s))?;
            let bl = b.native_layout.ok_or(err(code, s))?;
            if !canonical(a)
                || !canonical(bl)
                || d.desc.shape != f.desc.shape
                || d.desc.shape.axes().len() != 2
                || b.desc.shape.axes().len() != 2
                || b.desc.dims().0 != d.desc.dims().0
                || b.desc.dims().1 == 0
            {
                return Err(err("R_NATIVE_DENSE_CHOL_SHAPE", s));
            }
            let ctx = crate::matrix::chol_v1::Context::<u64>::new(
                crate::matrix::chol_v1::CholStageV1::Solve,
            );
            crate::matrix::chol_v1::solve_price(
                &ctx,
                d.desc.dims().0,
                b.desc.dims().1,
                a.backing_len,
                bl.backing_len,
                false,
            )
            .map_err(|_| err("R_NATIVE_DENSE_CHOL_SHAPE", s))?;
            from_shape(b.desc.shape, s)?
        }
        Op::NativeDenseQr(matrix) | Op::NativeDenseQrRanked(matrix) => {
            let code = "R_NATIVE_DENSE_QR_SCOPE";
            if sig.binding != NativeBindingPolicy::FreshInputsFrozen
                || sig.gemm_profile != GemmProfile::OrdinaryF64V1
                || sig.specs.iter().any(|sp| sp.desc.kind == Kind::CscF64)
            {
                return Err(err(code, s));
            }
            let d = reg(prior, *matrix, s)?;
            let l = d.native_layout.ok_or(err(code, s))?;
            let &[m, n] = d.desc.shape.axes() else {
                return Err(err("R_NATIVE_DENSE_QR_SHAPE", s));
            };
            if !canonical(l)
                || m == 0
                || n == 0
                || (m < n && !matches!(op, Op::NativeDenseQrRanked(..)))
            {
                return Err(err("R_NATIVE_DENSE_QR_SHAPE", s));
            }
            let c =
                crate::matrix::qr_v1::Context::<u64>::new(crate::matrix::qr_v1::QrStageV1::Factor);
            if matches!(op, Op::NativeDenseQrRanked(..)) {
                crate::matrix::qr_v1::factor_ranked_price(&c, m, n, l.backing_len)
            } else {
                crate::matrix::qr_v1::factor_price(&c, m, n, l.backing_len)
            }
            .map_err(|_| err("R_NATIVE_DENSE_QR_SHAPE", s))?;
            return Ok((
                Desc {
                    kind: Kind::DenseQrFactor,
                    ..d.desc
                },
                None,
            ));
        }
        Op::NativeDenseQrSolve {
            matrix,
            factor,
            rhs,
        } => {
            let code = "R_NATIVE_DENSE_QR_SCOPE";
            if sig.binding != NativeBindingPolicy::FreshInputsFrozen
                || sig.gemm_profile != GemmProfile::OrdinaryF64V1
                || sig.specs.iter().any(|sp| sp.desc.kind == Kind::CscF64)
            {
                return Err(err(code, s));
            }
            let d = reg(prior, *matrix, s)?;
            let f = reg(prior, *factor, s)?;
            let b = reg(prior, *rhs, s)?;
            if f.desc.kind != Kind::DenseQrFactor
                || !matches!(f.op, Op::NativeDenseQr(..) | Op::NativeDenseQrRanked(..))
            {
                return Err(err(code, s));
            }
            let a = d.native_layout.ok_or(err(code, s))?;
            let bl = b.native_layout.ok_or(err(code, s))?;
            let &[m, n] = d.desc.shape.axes() else {
                return Err(err("R_NATIVE_DENSE_QR_SHAPE", s));
            };
            let &[br, p] = b.desc.shape.axes() else {
                return Err(err("R_NATIVE_DENSE_QR_SHAPE", s));
            };
            if !canonical(a)
                || !canonical(bl)
                || d.desc.shape != f.desc.shape
                || d.desc.shape.axes().len() != 2
                || b.desc.shape.axes().len() != 2
                || m < n
                || br != m
                || p == 0
            {
                return Err(err("R_NATIVE_DENSE_QR_SHAPE", s));
            }
            let c =
                crate::matrix::qr_v1::Context::<u64>::new(crate::matrix::qr_v1::QrStageV1::Solve);
            let price = if matches!(f.op, Op::NativeDenseQrRanked(..)) {
                crate::matrix::qr_v1::solve_ranked_price
            } else {
                crate::matrix::qr_v1::solve_price
            };
            price(&c, [m, n, p], [a.backing_len, bl.backing_len], false)
                .map_err(|_| err("R_NATIVE_DENSE_QR_SHAPE", s))?;
            let shape =
                Shape::new(&[n, p], POLICY).map_err(|_| err("R_NATIVE_DENSE_QR_SHAPE", s))?;
            return Ok((
                Desc {
                    kind: Kind::DenseQrResult,
                    shape,
                    nnz: 0,
                },
                None,
            ));
        }
        Op::NativeComplex { real, imag } => {
            let code = "R_NATIVE_COMPLEX_SCOPE";
            if sig.binding != NativeBindingPolicy::FreshInputsFrozen
                || sig.gemm_profile != GemmProfile::OrdinaryF64V1
                || sig.specs.iter().any(|s| s.desc.kind == Kind::CscF64)
            {
                return Err(err(code, s));
            }
            let a = reg(prior, *real, s)?;
            let b = reg(prior, *imag, s)?;
            if a.desc.kind != Kind::DenseF64
                || b.desc.kind != Kind::DenseF64
                || !a.native_layout.is_some_and(canonical)
                || !b.native_layout.is_some_and(canonical)
            {
                return Err(err(code, s));
            }
            if a.desc.shape != b.desc.shape || a.desc.shape.logical().checked_mul(16).is_none() {
                return Err(err("R_NATIVE_COMPLEX_SHAPE", s));
            }
            return Ok((
                Desc {
                    kind: Kind::DenseC64,
                    shape: a.desc.shape,
                    nnz: 0,
                },
                None,
            ));
        }
        Op::NativeFft { source, inverse } => {
            if sig.binding != NativeBindingPolicy::FreshInputsFrozen
                || sig.gemm_profile != GemmProfile::OrdinaryF64V1
                || sig.specs.iter().any(|s| s.desc.kind == Kind::CscF64)
            {
                return Err(err("R_NATIVE_COMPLEX_SCOPE", s));
            }
            let a = reg(prior, *source, s)?;
            let complex = a.desc.kind == Kind::DenseC64;
            if !(complex || a.desc.kind == Kind::DenseF64 && a.native_layout.is_some_and(canonical))
            {
                return Err(err("R_NATIVE_COMPLEX_SCOPE", s));
            }
            let shape = a.desc.shape;
            if !matches!(shape.axes(), [_] | [1, _] | [_, 1]) {
                return Err(err("R_NATIVE_FFT_SHAPE", s));
            }
            let n = shape.logical();
            if n != 0 && !n.is_power_of_two() {
                return Err(err("R_NATIVE_FFT_LENGTH", s));
            }
            crate::resource_context_v1::ledger_v1::native_fft_quote_v1(n, complex, *inverse)
                .ok_or(err("R_NATIVE_FFT_SHAPE", s))?;
            return Ok((
                Desc {
                    kind: Kind::DenseC64,
                    shape,
                    nnz: 0,
                },
                None,
            ));
        }
        Op::NativeComplexProject { source, .. } => {
            let code = "R_NATIVE_COMPLEX_SCOPE";
            let a = reg(prior, *source, s)?;
            if sig.binding != NativeBindingPolicy::FreshInputsFrozen
                || sig.gemm_profile != GemmProfile::OrdinaryF64V1
                || a.desc.kind != Kind::DenseC64
                || !matches!(
                    a.op,
                    Op::NativeComplex { .. } | Op::Input(_) | Op::NativeFft { .. }
                )
            {
                return Err(err(code, s));
            }
            from_shape(a.desc.shape, s)?
        }
        Op::NativeQrCodFactor {
            matrix,
            factor,
            capacity,
        } => {
            let code = "R_NATIVE_DENSE_QR_COD_SCOPE";
            if sig.binding != NativeBindingPolicy::FreshInputsFrozen
                || sig.gemm_profile != GemmProfile::OrdinaryF64V1
                || sig.specs.iter().any(|sp| sp.desc.kind == Kind::CscF64)
            {
                return Err(err(code, s));
            }
            let a = reg(prior, *matrix, s)?;
            let f = reg(prior, *factor, s)?;
            if !matches!(f.op, Op::NativeDenseQrRanked(..)) || f.desc.kind != Kind::DenseQrFactor {
                return Err(err(code, s));
            }
            let l = a.native_layout.ok_or(err(code, s))?;
            let &[m, n] = a.desc.shape.axes() else {
                return Err(err("R_NATIVE_DENSE_QR_SHAPE", s));
            };
            if !canonical(l)
                || a.desc.shape != f.desc.shape
                || m == 0
                || n == 0
                || *capacity > m.min(n)
            {
                return Err(err("R_NATIVE_DENSE_QR_SHAPE", s));
            }
            if *capacity != 0 {
                let c = crate::matrix::qr_v1::Context::<u64>::new(
                    crate::matrix::qr_v1::QrStageV1::Factor,
                );
                crate::matrix::qr_v1::factor_cod_price(&c, n, *capacity, l.backing_len)
                    .map_err(|_| err("R_NATIVE_DENSE_QR_SHAPE", s))?;
            }
            return Ok((
                Desc {
                    kind: Kind::DenseQrCodFactor,
                    ..a.desc
                },
                None,
            ));
        }
        Op::NativeQrCodSolve {
            matrix,
            factor,
            cod,
            rhs,
        } => {
            let code = "R_NATIVE_DENSE_QR_COD_SCOPE";
            if sig.binding != NativeBindingPolicy::FreshInputsFrozen
                || sig.gemm_profile != GemmProfile::OrdinaryF64V1
                || sig.specs.iter().any(|sp| sp.desc.kind == Kind::CscF64)
            {
                return Err(err(code, s));
            }
            let a = reg(prior, *matrix, s)?;
            let f = reg(prior, *factor, s)?;
            let c = reg(prior, *cod, s)?;
            let b = reg(prior, *rhs, s)?;
            let Op::NativeQrCodFactor { capacity, .. } = c.op else {
                return Err(err(code, s));
            };
            if !matches!(f.op, Op::NativeDenseQrRanked(..))
                || f.desc.kind != Kind::DenseQrFactor
                || c.desc.kind != Kind::DenseQrCodFactor
            {
                return Err(err(code, s));
            }
            let al = a.native_layout.ok_or(err(code, s))?;
            let bl = b.native_layout.ok_or(err(code, s))?;
            let &[m, n] = a.desc.shape.axes() else {
                return Err(err("R_NATIVE_DENSE_QR_SHAPE", s));
            };
            let &[br, p] = b.desc.shape.axes() else {
                return Err(err("R_NATIVE_DENSE_QR_SHAPE", s));
            };
            if !canonical(al)
                || !canonical(bl)
                || a.desc.shape != f.desc.shape
                || a.desc.shape != c.desc.shape
                || a.desc.shape.axes().len() != 2
                || b.desc.shape.axes().len() != 2
                || br != m
                || p == 0
            {
                return Err(err("R_NATIVE_DENSE_QR_SHAPE", s));
            }
            let q =
                crate::matrix::qr_v1::Context::<u64>::new(crate::matrix::qr_v1::QrStageV1::Solve);
            crate::matrix::qr_v1::solve_cod_price(
                &q,
                [m, n, capacity, p],
                [al.backing_len, bl.backing_len],
                false,
            )
            .map_err(|_| err("R_NATIVE_DENSE_QR_SHAPE", s))?;
            let shape =
                Shape::new(&[n, p], POLICY).map_err(|_| err("R_NATIVE_DENSE_QR_SHAPE", s))?;
            return Ok((
                Desc {
                    kind: Kind::DenseQrResult,
                    shape,
                    nnz: 0,
                },
                None,
            ));
        }
        Op::NativeQrProject { pair, residual } => {
            let code = "R_NATIVE_DENSE_QR_SCOPE";
            let d = reg(prior, *pair, s)?;
            if sig.binding != NativeBindingPolicy::FreshInputsFrozen
                || d.desc.kind != Kind::DenseQrResult
                || !matches!(
                    d.op,
                    Op::NativeDenseQrSolve { .. } | Op::NativeQrCodSolve { .. }
                )
            {
                return Err(err(code, s));
            }
            let sh = if *residual {
                Shape::new(&[1, d.desc.dims().1], POLICY)
                    .map_err(|_| err("R_NATIVE_DENSE_QR_SHAPE", s))?
            } else {
                d.desc.shape
            };
            from_shape(sh, s)?
        }
        Op::NativeCscLu { matrix, policy } => {
            let d = reg(prior, *matrix, s)?.desc;
            if sig.binding != NativeBindingPolicy::FreshInputsFrozen
                || sig.gemm_profile != GemmProfile::OrdinaryF64V1
                || d.kind != Kind::CscF64
                || d.shape.axes().len() != 2
                || d.dims().0 == 0
                || d.dims().0 != d.dims().1
            {
                return Err(err("R_NATIVE_CSC_SCOPE", s));
            }
            crate::resource_context_v1::ledger_v1::native_csc_lu_factor_lengths_v1(
                d.dims().0,
                d.nnz,
                *policy,
            )
            .map_err(|_| err("R_NATIVE_CSC_LU_CAPACITY", s))?;
            return Ok((
                Desc {
                    kind: Kind::CscLuFactor,
                    ..d
                },
                None,
            ));
        }
        Op::NativeCscSolve {
            matrix,
            factor,
            rhs,
            policy,
        } => {
            let d = reg(prior, *matrix, s)?.desc;
            let f = reg(prior, *factor, s)?;
            if sig.binding != NativeBindingPolicy::FreshInputsFrozen
                || sig.gemm_profile != GemmProfile::OrdinaryF64V1
                || d.kind != Kind::CscF64
                || d.shape.axes().len() != 2
                || d.dims().0 == 0
                || d.dims().0 != d.dims().1
                || f.desc.kind != Kind::CscLuFactor
                || f.desc.shape != d.shape
                || !matches!(f.op, Op::NativeCscLu { .. })
            {
                return Err(err("R_NATIVE_CSC_SCOPE", s));
            }
            let tol = f64::from_bits(policy.relative_tolerance_bits);
            if !tol.is_finite() || !(0. ..=1.).contains(&tol) {
                return Err(err("R_NATIVE_CSC_LU_POLICY", s));
            }
            let rhs = get(*rhs)?;
            require_canonical(rhs, s)?;
            if rhs.layout.shape.axes() != [d.dims().0, 1] {
                return Err(err("R_NATIVE_CSC_SCOPE", s));
            }
            crate::resource_context_v1::ledger_v1::native_csc_lu_solve_lengths_v1(
                d.dims().0,
                d.nnz,
            )
            .ok_or(err("R_NATIVE_CSC_LU_CAPACITY", s))?;
            from_shape(rhs.layout.shape, s)?
        }
        Op::NativeSpmv(a, b) => {
            let md = reg(prior, *a, s)?.desc;
            if md.kind != Kind::CscF64 || md.shape.axes().len() != 2 {
                return Err(err("R_NATIVE_CSC_SCOPE", s));
            }
            let rhs = get(*b)?;
            require_canonical(rhs, s)?;
            let (rows, cols) = md.dims();
            if rhs.layout.shape.axes() != [cols, 1] {
                return Err(err("R_NATIVE_CSC_SCOPE", s));
            }
            from_shape(
                Shape::new(&[rows, 1], POLICY).map_err(|_| err("R_ND_SHAPE", s))?,
                s,
            )?
        }
        Op::ArrayTransform {
            source,
            transform: t,
        } => transform(get(*source)?, *t, s)?,
        Op::NativeLiteral { shape, words } => {
            if Shape::new(shape.axes(), POLICY).ok() != Some(*shape)
                || u64::try_from(words.len()).ok() != Some(shape.logical())
                || words.iter().any(|w| !f64::from_bits(*w).is_finite())
            {
                return Err(err("R_PLAN_PROFILE", s));
            }
            from_shape(*shape, s)?
        }
        Op::NativeFill { shape, bits } => {
            if Shape::new(shape.axes(), POLICY).ok() != Some(*shape)
                || !f64::from_bits(*bits).is_finite()
            {
                return Err(err("R_PLAN_PROFILE", s));
            }
            from_shape(*shape, s)?
        }
        Op::NativeIndexAssign { source, rhs, plan } => {
            let a = get(*source)?;
            let b = get(*rhs)?;
            assignment_layout(a, b, plan, s)?
        }
        Op::NativeDynamicIndex { source, plan } => {
            let a = get(*source)?;
            let shape = dynamic_index_shape(a.layout.shape, plan, s)?;
            for selector in &plan.slots[..usize::from(plan.rank)] {
                if let NativeDynamicIndexSelector::Register { reg, span } = *selector {
                    let l = get(reg)?;
                    if l.layout.shape.logical() != 1 {
                        return Err(err("R_NATIVE_INDEX_DYNAMIC_TYPE", span));
                    }
                }
            }
            from_shape(shape, s)?
        }
        Op::NativeIndex { source, plan, view } => {
            let a = get(*source)?;
            let (derived, is_view) = index_layout(a, plan, s)?;
            if is_view != *view {
                return Err(err("R_IR_TYPE", s));
            }
            derived
        }
        Op::NativeBinary { left, right, .. } => {
            let a = get(*left)?;
            let b = get(*right)?;
            let shape = crate::value_foundation::views::binary_broadcast_shape(
                a.layout.shape,
                b.layout.shape,
                POLICY,
            )
            .map_err(|e| map_layout(e, s))?;
            a.layout
                .broadcast_to(shape.axes(), POLICY, a.backing_len)
                .map_err(|e| map_layout(e, s))?;
            b.layout
                .broadcast_to(shape.axes(), POLICY, b.backing_len)
                .map_err(|e| map_layout(e, s))?;
            from_shape(shape, s)?
        }
        Op::ScaleF64(source, bits) => {
            if !f64::from_bits(*bits).is_finite() {
                return Err(err("R_PLAN_PROFILE", s));
            }
            let l = get(*source)?;
            require_canonical(l, s)?;
            from_shape(l.layout.shape, s)?
        }
        Op::GemmF64 {
            left,
            right,
            profile,
        } => {
            if *profile != sig.gemm_profile {
                return Err(err("R_PLAN_PROFILE", s));
            }
            let a = get(*left)?;
            let b = get(*right)?;
            require_canonical(a, s)?;
            require_canonical(b, s)?;
            if a.layout.shape.axes().len() != 2
                || b.layout.shape.axes().len() != 2
                || a.layout.shape.logical() == 0
                || b.layout.shape.logical() == 0
            {
                return Err(err("R4_GEMM_SHAPE", s));
            }
            let a = ordinary_dims(descriptor(a), s)?;
            let b = ordinary_dims(descriptor(b), s)?;
            if a.1 != b.0 {
                return Err(err("R4_GEMM_SHAPE", s));
            }
            let q = ordinary::core::GemmCorePlanV1::new(a.0, a.1, b.1)
                .ok_or(err("R4_GEMM_RESOURCE", s))?;
            from_shape(
                Shape::new(&[q.m as u64, q.n as u64], POLICY)
                    .map_err(|_| err("R4_GEMM_RESOURCE", s))?,
                s,
            )?
        }
        _ => return Err(err("R_PLAN_PROFILE", s)),
    };
    Ok((descriptor(layout), Some(layout)))
}
fn expr(a: Arg, code: &'static str) -> R<Expr> {
    match a {
        Arg::Expr(e) => Ok(e),
        Arg::All(s) | Arg::End(s) => Err(err(code, s)),
        Arg::Range(q) => Err(err(code, q.span)),
    }
}
fn exact<T: std::str::FromStr>(c: &Compiler, a: Arg, code: &'static str) -> R<T> {
    let e = expr(a, code)?;
    if !matches!(e.kind, ExprKind::Number(_)) {
        return Err(err(code, e.span));
    }
    c.plan
        .source
        .get(e.span.start..e.span.end)
        .and_then(|s| s.parse::<T>().ok())
        .ok_or(err(code, e.span))
}
// Source literal raw words are immutable compiler metadata, not a Value.
pub(super) fn literal(
    c: &mut Compiler,
    rows: usize,
    cols: usize,
    row_major: &[f64],
    s: Span,
) -> R<usize> {
    if rows.checked_mul(cols) != Some(row_major.len()) || rows == 0 || cols == 0 {
        return Err(err("R_ND_SHAPE", s));
    }
    let shape =
        Shape::new(&[rows as u64, cols as u64], POLICY).map_err(|_| err("R_ND_SHAPE", s))?;
    from_shape(shape, s)?;
    let mut words = Vec::new();
    words
        .try_reserve_exact(row_major.len())
        .map_err(|_| err("R_NATIVE_METADATA_LIMIT", s))?;
    for col in 0..cols {
        for row in 0..rows {
            words.push(row_major[row * cols + col].to_bits());
        }
    }
    c.emit(Op::NativeLiteral { shape, words }, s)
}
fn construct(c: &mut Compiler, name: &str, args: Vec<Arg>, s: Span) -> R<usize> {
    let mut args = args.into_iter();
    let bits = match name {
        "fill_f64" => {
            let e = expr(
                args.next().ok_or(err("R_NATIVE_CONSTRUCT_ARG", s))?,
                "R_NATIVE_CONSTRUCT_ARG",
            )?;
            let ExprKind::Number(v) = e.kind else {
                return Err(err("R_NATIVE_CONSTRUCT_ARG", e.span));
            };
            v.to_bits()
        }
        "zeros_f64" => 0f64.to_bits(),
        "ones_f64" => 1f64.to_bits(),
        _ => unreachable!("constructor dispatch"),
    };
    let rank = args.len();
    if rank > 8 {
        return Err(err("R_ND_RANK", s));
    }
    if rank == 0 && name != "fill_f64" {
        return Err(err("R_NATIVE_DIM_LITERAL", s));
    }
    let mut axes = [0u64; 8];
    for (i, a) in args.enumerate() {
        axes[i] = exact::<u64>(c, a, "R_NATIVE_DIM_LITERAL")?;
    }
    let shape = Shape::new(&axes[..rank], POLICY).map_err(|_| err("R_ND_SHAPE", s))?;
    c.emit(Op::NativeFill { shape, bits }, s)
}
pub(super) fn lower(c: &mut Compiler, name: &str, args: Vec<Arg>, s: Span) -> R<usize> {
    if matches!(name, "dense_lu" | "dense_solve") {
        let code = "R_NATIVE_DENSE_LU_SCOPE";
        if (name == "dense_lu" && args.len() != 1) || (name == "dense_solve" && args.len() != 3) {
            return Err(err(code, s));
        }
        let mut a = args.into_iter();
        let matrix = c.lower(expr(a.next().unwrap(), code)?)?;
        if name == "dense_lu" {
            return c.emit(Op::NativeDenseLu(matrix), s);
        }
        let factor = c.lower(expr(a.next().unwrap(), code)?)?;
        let rhs = c.lower(expr(a.next().unwrap(), code)?)?;
        return c.emit(
            Op::NativeDenseSolve {
                matrix,
                factor,
                rhs,
            },
            s,
        );
    }
    if matches!(name, "dense_chol" | "dense_chol_solve") {
        let code = "R_NATIVE_DENSE_CHOL_SCOPE";
        if (name == "dense_chol" && args.len() != 1)
            || (name == "dense_chol_solve" && args.len() != 3)
        {
            return Err(err(code, s));
        }
        let mut a = args.into_iter();
        let matrix = c.lower(expr(a.next().unwrap(), code)?)?;
        if name == "dense_chol" {
            return c.emit(Op::NativeDenseChol(matrix), s);
        }
        let factor = c.lower(expr(a.next().unwrap(), code)?)?;
        let rhs = c.lower(expr(a.next().unwrap(), code)?)?;
        return c.emit(
            Op::NativeDenseCholSolve {
                matrix,
                factor,
                rhs,
            },
            s,
        );
    }
    if matches!(name, "fft" | "ifft") {
        if args.len() != 1 {
            return Err(err("R_NATIVE_COMPLEX_SCOPE", s));
        }
        let source = c.lower(expr(
            args.into_iter().next().unwrap(),
            "R_NATIVE_COMPLEX_SCOPE",
        )?)?;
        return c.emit(
            Op::NativeFft {
                source,
                inverse: name == "ifft",
            },
            s,
        );
    }
    if matches!(name, "complex" | "real" | "imag") {
        let code = "R_NATIVE_COMPLEX_SCOPE";
        if args.len() != if name == "complex" { 2 } else { 1 } {
            return Err(err(code, s));
        }
        let mut a = args.into_iter();
        let first = c.lower(expr(a.next().unwrap(), code)?)?;
        return if name == "complex" {
            let imag = c.lower(expr(a.next().unwrap(), code)?)?;
            c.emit(Op::NativeComplex { real: first, imag }, s)
        } else {
            c.emit(
                Op::NativeComplexProject {
                    source: first,
                    imag: name == "imag",
                },
                s,
            )
        };
    }
    if matches!(name, "qr_cod_factor" | "qr_cod_solve") {
        let code = "R_NATIVE_DENSE_QR_COD_SCOPE";
        if (name == "qr_cod_factor" && !matches!(args.len(), 2 | 3))
            || (name == "qr_cod_solve" && args.len() != 4)
        {
            return Err(err(code, s));
        }
        let mut a = args.into_iter();
        let matrix = c.lower(expr(a.next().unwrap(), code)?)?;
        let factor = c.lower(expr(a.next().unwrap(), code)?)?;
        if name == "qr_cod_factor" {
            let capacity = if let Some(arg) = a.next() {
                let e = expr(arg, code)?;
                let raw = c
                    .plan
                    .source
                    .get(e.span.start..e.span.end)
                    .ok_or(err(code, e.span))?;
                if !matches!(e.kind, ExprKind::Number(_))
                    || raw.is_empty()
                    || !raw.bytes().all(|b| b.is_ascii_digit())
                {
                    return Err(err(code, e.span));
                }
                raw.parse::<u64>().map_err(|_| err(code, e.span))?
            } else {
                let &[m, n] = c.plan.inst[matrix].desc.shape.axes() else {
                    return Err(err("R_NATIVE_DENSE_QR_SHAPE", s));
                };
                m.min(n)
            };
            return c.emit(
                Op::NativeQrCodFactor {
                    matrix,
                    factor,
                    capacity,
                },
                s,
            );
        }
        let cod = c.lower(expr(a.next().unwrap(), code)?)?;
        let rhs = c.lower(expr(a.next().unwrap(), code)?)?;
        return c.emit(
            Op::NativeQrCodSolve {
                matrix,
                factor,
                cod,
                rhs,
            },
            s,
        );
    }
    if matches!(
        name,
        "dense_qr" | "dense_qr_ranked" | "dense_qr_solve" | "qr_solution" | "qr_residual"
    ) {
        let code = "R_NATIVE_DENSE_QR_SCOPE";
        if (name == "dense_qr_solve" && args.len() != 3)
            || (name != "dense_qr_solve" && args.len() != 1)
        {
            return Err(err(code, s));
        }
        let mut a = args.into_iter();
        let first = c.lower(expr(a.next().unwrap(), code)?)?;
        if name == "dense_qr" || name == "dense_qr_ranked" {
            // Keep the original profile/source precedence: the early shape
            // refusal only applies to an otherwise eligible ranked lane.
            if name == "dense_qr_ranked"
                && !c.allow_wide_cod
                && c.plan.native_signature.as_ref().is_some_and(|sig| {
                    sig.binding == NativeBindingPolicy::FreshInputsFrozen
                        && sig.gemm_profile == GemmProfile::OrdinaryF64V1
                        && !sig.specs.iter().any(|sp| sp.desc.kind == Kind::CscF64)
                })
                && matches!(c.plan.inst[first].desc.shape.axes(),[m,n] if m<n)
            {
                return Err(err("R_NATIVE_DENSE_QR_SHAPE", s));
            }
            return c.emit(
                if name == "dense_qr_ranked" {
                    Op::NativeDenseQrRanked(first)
                } else {
                    Op::NativeDenseQr(first)
                },
                s,
            );
        }
        if name == "qr_solution" || name == "qr_residual" {
            return c.emit(
                Op::NativeQrProject {
                    pair: first,
                    residual: name == "qr_residual",
                },
                s,
            );
        }
        let factor = c.lower(expr(a.next().unwrap(), code)?)?;
        let rhs = c.lower(expr(a.next().unwrap(), code)?)?;
        return c.emit(
            Op::NativeDenseQrSolve {
                matrix: first,
                factor,
                rhs,
            },
            s,
        );
    }
    if matches!(name, "csc_lu" | "csc_solve") {
        use crate::resource_context_v1::ledger_v1::{
            NativeCscLuAuditV1 as Audit, NativeCscLuBackendV1 as Backend,
            NativeCscLuPolicyV1 as Factor, NativeCscLuProfileV1 as Profile,
            NativeCscLuScalingV1 as Scaling, NativeCscLuSolvePolicyV1 as Solve,
        };
        let code = "R_NATIVE_CSC_LU_POLICY";
        let scope = "R_NATIVE_CSC_SCOPE";
        if (name == "csc_lu" && args.len() != 4) || (name == "csc_solve" && args.len() != 5) {
            return Err(err(code, s));
        }
        let mut a = args.into_iter();
        let matrix = c.lower(expr(a.next().unwrap(), scope)?)?;
        if name == "csc_lu" {
            let fill_slots = exact::<u64>(c, a.next().unwrap(), code)?;
            let profile = match exact::<u8>(c, a.next().unwrap(), code)? {
                0 => Profile::OrdinaryF64,
                1 => Profile::CertifiedPivots,
                _ => return Err(err(code, s)),
            };
            let scaling = match exact::<u8>(c, a.next().unwrap(), code)? {
                0 => Scaling::None,
                1 => Scaling::ExactPowerOfTwoRows,
                _ => return Err(err(code, s)),
            };
            return c.emit(
                Op::NativeCscLu {
                    matrix,
                    policy: Factor {
                        backend: Backend::NativeRowPivotV1,
                        profile,
                        scaling,
                        fill_slots,
                    },
                },
                s,
            );
        }
        let factor = c.lower(expr(a.next().unwrap(), scope)?)?;
        let rhs = c.lower(expr(a.next().unwrap(), scope)?)?;
        let audit = match exact::<u8>(c, a.next().unwrap(), code)? {
            0 => Audit::RoundedComponentwise,
            1 => Audit::ExactComponentwise,
            _ => return Err(err(code, s)),
        };
        let relative_tolerance_bits = exact::<f64>(c, a.next().unwrap(), code)?.to_bits();
        return c.emit(
            Op::NativeCscSolve {
                matrix,
                factor,
                rhs,
                policy: Solve {
                    audit,
                    relative_tolerance_bits,
                },
            },
            s,
        );
    }
    if name == "spmv" {
        if args.len() != 2 {
            return Err(err("R_NATIVE_CSC_SCOPE", s));
        }
        let mut a = args.into_iter();
        let matrix = c.lower(expr(a.next().unwrap(), "R_NATIVE_CSC_SCOPE")?)?;
        let rhs = c.lower(expr(a.next().unwrap(), "R_NATIVE_CSC_SCOPE")?)?;
        return c.emit(Op::NativeSpmv(matrix, rhs), s);
    }
    if matches!(name, "fill_f64" | "zeros_f64" | "ones_f64") {
        return construct(c, name, args, s);
    }
    if name == "conj" && args.len() == 1 {
        // Detect the actual typed argument, including a nested constructor,
        // without waking the old real-only unsupported call path.
        fn direct_complex(e: &Expr) -> bool {
            match &e.kind {
                ExprKind::Apply(n, _) => matches!(n.as_str(), "complex" | "fft" | "ifft"),
                ExprKind::Group(x) => direct_complex(x),
                _ => false,
            }
        }
        if c.plan.inst.iter().any(|i| i.desc.kind == Kind::DenseC64)
            || matches!(&args[0],Arg::Expr(e) if direct_complex(e))
        {
            let source = c.lower(expr(
                args.into_iter().next().unwrap(),
                "R_NATIVE_COMPLEX_SCOPE",
            )?)?;
            return Err(err(
                if c.plan.inst[source].desc.kind == Kind::DenseC64 {
                    "R_NATIVE_COMPLEX_SCOPE"
                } else {
                    "R_PLAN_PROFILE"
                },
                s,
            ));
        }
    }
    let (code, min, max) = match name {
        "nd_slice" => ("R_ND_INDEX", 5, 5),
        "nd_permute" => ("R_ND_PERMUTE", 1, 9),
        "nd_reshape" => ("R_ND_RESHAPE_SHAPE", 1, 9),
        "nd_broadcast" => ("R_ND_BROADCAST", 1, 9),
        "nd_materialize" => ("R_PLAN_PROFILE", 1, 1),
        _ => return Err(err("R_PLAN_PROFILE", s)),
    };
    let len = args.len();
    if len < min || len > max {
        return Err(err(code, s));
    }
    let mut args = args.into_iter();
    let source = c.lower(expr(args.next().unwrap(), code)?)?;
    let t = match name {
        "nd_slice" => {
            let axis = exact::<u8>(c, args.next().unwrap(), code)?
                .checked_sub(1)
                .filter(|x| *x < 8)
                .ok_or(err(code, s))?;
            let start = exact::<u64>(c, args.next().unwrap(), code)?
                .checked_sub(1)
                .ok_or(err(code, s))?;
            let len = exact::<u64>(c, args.next().unwrap(), code)?;
            let step = exact::<i64>(c, args.next().unwrap(), code)?;
            ArrayTransform::Slice {
                axis,
                start,
                len,
                step,
            }
        }
        "nd_permute" => {
            let mut order = [0; 8];
            for (i, a) in args.enumerate() {
                order[i] = exact::<u8>(c, a, code)?
                    .checked_sub(1)
                    .filter(|x| *x < 8)
                    .ok_or(err(code, s))?;
            }
            ArrayTransform::Permute {
                rank: (len - 1) as u8,
                order,
            }
        }
        "nd_reshape" | "nd_broadcast" => {
            let mut axes = [0u64; 8];
            for (i, a) in args.enumerate() {
                axes[i] = exact::<u64>(c, a, code)?;
            }
            let shape =
                Shape::new(&axes[..len - 1], POLICY).map_err(|e| map_layout(e.into(), s))?;
            if name == "nd_reshape" {
                ArrayTransform::Reshape { shape }
            } else {
                ArrayTransform::Broadcast { shape }
            }
        }
        "nd_materialize" => ArrayTransform::Materialize,
        _ => unreachable!(),
    };
    c.emit(
        Op::ArrayTransform {
            source,
            transform: t,
        },
        s,
    )
}
pub(super) fn seal(r: &mut SealRecord, l: NativeLayout) {
    r.shape(l.layout.shape);
    r.uint(l.backing_len);
    r.uint(l.layout.offset);
    for stride in l.layout.strides {
        r.push(&stride.to_le_bytes());
    }
}

pub(super) fn infix(c: &mut Compiler, left: usize, right: usize, op: InfixOp, s: Span) -> R<usize> {
    use crate::value_foundation::views::NativeBinaryF64 as B;
    let is_scalar = |d: Desc| d.shape.axes().is_empty() || d.shape.axes() == [1, 1];
    let kind = match op {
        InfixOp::Add => B::Add,
        InfixOp::Sub => B::Sub,
        InfixOp::Mul => B::Mul,
        InfixOp::Div => B::Div,
        InfixOp::Gemm
            if is_scalar(c.plan.inst[left].desc) || is_scalar(c.plan.inst[right].desc) =>
        {
            B::Mul
        }
        InfixOp::Gemm => {
            return c.emit(
                Op::GemmF64 {
                    left,
                    right,
                    profile: GemmProfile::OrdinaryF64V1,
                },
                s,
            );
        }
    };
    c.emit(Op::NativeBinary { left, right, kind }, s)
}

use crate::value_foundation::views::{NativeIndexAxis, NativeIndexPlan};
pub(super) fn index_layout(
    source: NativeLayout,
    plan: &NativeIndexPlan,
    s: Span,
) -> R<(NativeLayout, bool)> {
    if let Some(layout) = plan
        .view(source.layout, source.backing_len, POLICY)
        .map_err(|e| map_layout(e, s))?
    {
        return Ok((
            NativeLayout {
                layout,
                backing_len: source.backing_len,
            },
            true,
        ));
    }
    let shape = plan
        .shape(source.layout.shape, POLICY)
        .map_err(|e| map_layout(e, s))?;
    Ok((from_shape(shape, s)?, false))
}
fn endpoint(c: &Compiler, a: &Arg, n: u64) -> R<(u64, Span)> {
    let span = a.span();
    let x = match a {
        Arg::End(_) => n,
        Arg::Expr(Expr {
            kind: ExprKind::Number(_),
            ..
        }) => {
            let x = c
                .plan
                .source
                .get(span.start..span.end)
                .and_then(|s| s.parse::<u64>().ok())
                .ok_or(err("R_NATIVE_INDEX_LITERAL", span))?;
            if x == 0 {
                return Err(err("R_ND_INDEX", span));
            }
            x
        }
        _ => return Err(err("R_NATIVE_INDEX_LITERAL", span)),
    };
    Ok((x, span))
}
fn selector(c: &Compiler, a: &Arg, n: u64) -> R<NativeIndexAxis> {
    if let Arg::All(_) = a {
        return Ok(if n == 0 {
            NativeIndexAxis::EMPTY
        } else {
            NativeIndexAxis {
                start: 0,
                len: n,
                step: 1,
            }
        });
    }
    if let Arg::Range(q) = a {
        let (first, fs) = endpoint(c, &q.first, n)?;
        let step = if let Some(k) = &q.step {
            let span = k.span();
            let v = match k {
                Arg::Expr(Expr {
                    kind: ExprKind::Number(_),
                    ..
                }) => c
                    .plan
                    .source
                    .get(span.start..span.end)
                    .and_then(|s| s.parse::<i64>().ok()),
                _ => None,
            };
            v.filter(|x| *x != 0)
                .ok_or(err("R_NATIVE_INDEX_STEP", span))?
        } else {
            1
        };
        let (last, ls) = endpoint(c, &q.last, n)?;
        if (step > 0 && first > last) || (step < 0 && first < last) {
            return Ok(NativeIndexAxis::EMPTY);
        }
        if first == 0 || first > n {
            return Err(err("R_ND_INDEX", fs));
        }
        let delta = (i128::from(last) - i128::from(first)).unsigned_abs();
        let count = delta / u128::from(step.unsigned_abs()) + 1;
        let len = u64::try_from(count).map_err(|_| err("R_ND_SHAPE", q.span))?;
        let final_index = i128::from(first) + (i128::from(len) - 1) * i128::from(step);
        if final_index < 1 || final_index > i128::from(n) {
            return Err(err("R_ND_INDEX", ls));
        }
        return Ok(NativeIndexAxis {
            start: first - 1,
            len,
            step,
        });
    }
    let (x, sp) = endpoint(c, a, n)?;
    if x == 0 || x > n {
        return Err(err("R_ND_INDEX", sp));
    }
    Ok(NativeIndexAxis {
        start: x - 1,
        len: 1,
        step: 1,
    })
}
fn normalize_index(c: &Compiler, old: NativeLayout, args: Vec<Arg>, s: Span) -> R<NativeIndexPlan> {
    let rank = args.len();
    if rank == 0 || rank > 8 || (rank != 1 && rank != old.layout.shape.axes().len()) {
        return Err(err("R_NATIVE_INDEX_ARITY", s));
    }
    let mut axes = [NativeIndexAxis::EMPTY; 8];
    for (i, a) in args.iter().enumerate() {
        let n = if rank == 1 {
            old.layout.shape.logical()
        } else {
            old.layout.shape.axes()[i]
        };
        axes[i] = selector(c, a, n)?;
    }
    Ok(NativeIndexPlan {
        linear: rank == 1,
        rank: rank as u8,
        axes,
    })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NativeDynamicIndexSelector {
    Unused,
    Fixed { zero_based: u64, span: Span },
    Register { reg: usize, span: Span },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct NativeDynamicIndexPlan {
    pub(super) linear: bool,
    pub(super) rank: u8,
    pub(super) slots: [NativeDynamicIndexSelector; 8],
}
fn dynamic_expr(a: &Arg) -> bool {
    matches!(a,Arg::Expr(e) if !matches!(e.kind,ExprKind::Number(_)))
}
fn dynamic_extent(source: Shape, linear: bool, i: usize) -> u64 {
    if linear {
        source.logical()
    } else {
        source.axes()[i]
    }
}
pub(super) fn dynamic_index_shape(
    source: Shape,
    plan: &NativeDynamicIndexPlan,
    s: Span,
) -> R<Shape> {
    let rank = usize::from(plan.rank);
    if rank == 0
        || rank > 8
        || plan.linear != (rank == 1)
        || (!plan.linear && rank != source.axes().len())
        || plan.slots[rank..]
            .iter()
            .any(|x| *x != NativeDynamicIndexSelector::Unused)
    {
        return Err(err("R_NATIVE_INDEX_ARITY", s));
    }
    let mut has_register = false;
    for (i, selector) in plan.slots[..rank].iter().enumerate() {
        match *selector {
            NativeDynamicIndexSelector::Fixed { zero_based, span } => {
                if zero_based >= dynamic_extent(source, plan.linear, i) {
                    return Err(err("R_ND_INDEX", span));
                }
            }
            NativeDynamicIndexSelector::Register { .. } => has_register = true,
            NativeDynamicIndexSelector::Unused => return Err(err("R_IR_TYPE", s)),
        }
    }
    if !has_register {
        return Err(err("R_IR_TYPE", s));
    }
    Shape::new(&[1u64; 8][..if plan.linear { 2 } else { rank }], POLICY)
        .map_err(|e| map_layout(e.into(), s))
}
fn dynamic_index(
    c: &mut Compiler,
    source: usize,
    old: NativeLayout,
    args: Vec<Arg>,
    s: Span,
) -> R<usize> {
    let rank = args.len();
    if rank == 0 || rank > 8 || (rank != 1 && rank != old.layout.shape.axes().len()) {
        return Err(err("R_NATIVE_INDEX_ARITY", s));
    }
    if let Some(a) = args
        .iter()
        .find(|a| matches!(a, Arg::All(_) | Arg::Range(_)))
    {
        return Err(err("R_NATIVE_INDEX_DYNAMIC_SELECTOR", a.span()));
    }
    let mut slots = [NativeDynamicIndexSelector::Unused; 8];
    for (i, a) in args.into_iter().enumerate() {
        let span = a.span();
        slots[i] = if dynamic_expr(&a) {
            let Arg::Expr(e) = a else { unreachable!() };
            let reg = c.lower(e)?;
            if c.plan.inst[reg].desc.shape.logical() != 1 {
                return Err(err("R_NATIVE_INDEX_DYNAMIC_TYPE", span));
            }
            NativeDynamicIndexSelector::Register { reg, span }
        } else {
            let extent = dynamic_extent(old.layout.shape, rank == 1, i);
            let axis = selector(c, &a, extent)?;
            NativeDynamicIndexSelector::Fixed {
                zero_based: axis.start,
                span,
            }
        };
    }
    c.emit(
        Op::NativeDynamicIndex {
            source,
            plan: Box::new(NativeDynamicIndexPlan {
                linear: rank == 1,
                rank: rank as u8,
                slots,
            }),
        },
        s,
    )
}
pub(super) fn seal_dynamic_index(r: &mut SealRecord, p: &NativeDynamicIndexPlan) {
    r.tag(u8::from(p.linear));
    r.tag(p.rank);
    for sel in p.slots {
        match sel {
            NativeDynamicIndexSelector::Unused => r.tag(0),
            NativeDynamicIndexSelector::Fixed { zero_based, span } => {
                r.tag(1);
                r.uint(zero_based);
                r.uint(span.start as u64);
                r.uint(span.end as u64);
            }
            NativeDynamicIndexSelector::Register { reg, span } => {
                r.tag(2);
                r.uint(reg as u64);
                r.uint(span.start as u64);
                r.uint(span.end as u64);
            }
        }
    }
}
/// Exactly represented positive one-based integer; never saturate a cast.
pub(super) fn dynamic_index_word(raw: u64, extent: u64) -> Result<u64, &'static str> {
    let v = f64::from_bits(raw);
    if !v.is_finite() || !(1.0..18446744073709551616.0).contains(&v) || v.fract() != 0. {
        return Err("R_NATIVE_INDEX_DYNAMIC_VALUE");
    }
    let n = v as u64;
    if n as f64 != v {
        return Err("R_NATIVE_INDEX_DYNAMIC_VALUE");
    }
    if n > extent {
        return Err("R_ND_INDEX");
    }
    Ok(n - 1)
}
/// Pure checked column-major address; only metadata, never a payload read.
pub(super) fn dynamic_source_logical(
    source: Shape,
    plan: &NativeDynamicIndexPlan,
    coords: &[u64; 8],
    s: Span,
) -> R<u64> {
    if plan.linear {
        return (coords[0] < source.logical())
            .then_some(coords[0])
            .ok_or(err("R_ND_INDEX", s));
    }
    let (mut logical, mut stride) = (0u64, 1u64);
    for (i, &axis) in source.axes().iter().enumerate() {
        if coords[i] >= axis {
            return Err(err("R_ND_INDEX", s));
        }
        logical = logical
            .checked_add(coords[i].checked_mul(stride).ok_or(err("R_IR_TYPE", s))?)
            .ok_or(err("R_IR_TYPE", s))?;
        stride = stride.checked_mul(axis).ok_or(err("R_IR_TYPE", s))?;
    }
    Ok(logical)
}
pub(super) fn index(c: &mut Compiler, name: &str, args: Vec<Arg>, s: Span) -> R<usize> {
    let source = c.env[name];
    let old = c.plan.inst[source]
        .native_layout
        .ok_or(err(opaque_scope(c.plan.inst[source].desc), s))?;
    if args.iter().any(dynamic_expr) {
        return dynamic_index(c, source, old, args, s);
    }
    let plan = Box::new(normalize_index(c, old, args, s)?);
    let (_, view) = index_layout(old, &plan, s)?;
    c.emit(Op::NativeIndex { source, plan, view }, s)
}
use crate::value_foundation::views::NativeAssignmentPlan;
pub(super) fn assignment_layout(
    a: NativeLayout,
    b: NativeLayout,
    plan: &NativeAssignmentPlan,
    s: Span,
) -> R<NativeLayout> {
    a.layout
        .validate(a.backing_len)
        .map_err(|e| map_layout(e, s))?;
    b.layout
        .validate(b.backing_len)
        .map_err(|e| map_layout(e, s))?;
    let matching = plan
        .selector
        .assignment_mapping(a.layout.shape, b.layout.shape, POLICY)
        .map_err(|e| map_layout(e, s))?;
    if matching != Some((plan.mapping, plan.empty)) {
        return Err(err("R_IR_TYPE", s));
    }
    if plan.empty {
        Ok(a)
    } else {
        from_shape(a.layout.shape, s)
    }
}
pub(super) fn index_assign(
    c: &mut Compiler,
    name: &str,
    target_span: Span,
    lhs: Span,
    args: Vec<Arg>,
    rhs: Expr,
) -> R<usize> {
    let source = *c.env.get(name).ok_or(err("R_UNKNOWN_NAME", target_span))?;
    let a = c.plan.inst[source]
        .native_layout
        .ok_or(err(opaque_scope(c.plan.inst[source].desc), lhs))?;
    let selector = normalize_index(c, a, args, lhs)?;
    let rhs_span = rhs.span;
    let rhs = c.lower(rhs)?;
    let b = c.plan.inst[rhs]
        .native_layout
        .ok_or(err(opaque_scope(c.plan.inst[rhs].desc), rhs_span))?;
    let (mapping, empty) = selector
        .assignment_mapping(a.layout.shape, b.layout.shape, POLICY)
        .map_err(|e| map_layout(e, lhs))?
        .ok_or(err("R_NATIVE_ASSIGN_SHAPE", rhs_span))?;
    let plan = Box::new(NativeAssignmentPlan {
        selector,
        mapping,
        empty,
    });
    c.emit(Op::NativeIndexAssign { source, rhs, plan }, lhs)
}
pub(super) fn seal_index(r: &mut SealRecord, p: &NativeIndexPlan) {
    r.tag(u8::from(p.linear));
    r.tag(p.rank);
    for a in p.axes {
        r.uint(a.start);
        r.uint(a.len);
        r.push(&a.step.to_le_bytes());
    }
}
