//! Shared host borrow of exact native affine dense matrix metadata.
use super::array_value::DenseArrayDescriptorV1;
use super::*;
use crate::matrix::factor_native::NativeAffine;
#[derive(Clone, Copy)]
pub(super) enum ShapeRule {
    Square,
    Tall,
    RhsRows(u64),
}
#[derive(Clone, Copy)]
pub(super) enum BorrowReason {
    Type,
    Shape,
    Layout,
    ResourceOverflow,
}
pub(super) fn borrow_native_matrix(
    h: &Handle,
    rule: ShapeRule,
) -> Result<(NativeAffine<'_>, DenseArrayDescriptorV1), BorrowReason> {
    let value = h.0.as_ref();
    if !matches!(value, Value::Dense(_) | Value::DenseView(_)) {
        return Err(BorrowReason::Type);
    }
    let policy = Policy::default();
    let shape = value.shape();
    shape
        .checked_array(policy)
        .map_err(|_| BorrowReason::Shape)?;
    let [m, n] = shape.axes() else {
        return Err(BorrowReason::Shape);
    };
    if *m == 0
        || *n == 0
        || match rule {
            ShapeRule::Square => m != n,
            ShapeRule::Tall => m < n,
            ShapeRule::RhsRows(k) => *m != k,
        }
    {
        return Err(BorrowReason::Shape);
    }
    let native_type = match value {
        Value::Dense(d) => d.dtype() == DType::F64 && d.finite_policy(),
        Value::DenseView(v) => v.dtype() == DType::F64 && v.finite_policy(),
        _ => false,
    };
    if !native_type {
        return Err(BorrowReason::Type);
    }
    let (lanes, b) = value
        .array_backing(policy)
        .map_err(|_| BorrowReason::Layout)?;
    let owner_words = u64::try_from(lanes.len()).map_err(|_| BorrowReason::ResourceOverflow)?;
    if b.shape != shape
        || b.capacity
            != owner_words
                .checked_mul(8)
                .ok_or(BorrowReason::ResourceOverflow)?
        || b.backing_shape.logical() != owner_words
    {
        return Err(BorrowReason::Layout);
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
        NativeAffine {
            owner: lanes,
            rows: usize::try_from(*m).map_err(|_| BorrowReason::ResourceOverflow)?,
            cols: usize::try_from(*n).map_err(|_| BorrowReason::ResourceOverflow)?,
            offset: b.offset,
            strides: [b.strides[0], b.strides[1]],
        },
        descriptor,
    ))
}
