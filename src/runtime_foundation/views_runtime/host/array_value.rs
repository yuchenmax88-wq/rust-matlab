//! Generalized bounded native F64 metadata; no runtime executor or gather here.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MixedValueSpecV1 {
    pub(super) name: String,
    pub(super) shape: Shape,
    pub(super) cap: u64,
    pub(super) affine: bool,
}
impl MixedValueSpecV1 {
    fn new(name: &str, axes: &[u64], cap: u64, affine: bool) -> H<Self> {
        if !crate::identifier(name) {
            return Err(bad("R_A03B_NAME"));
        }
        let shape = array_shape(axes)?;
        let min = mul(shape.logical(), 8)?;
        if cap < min || cap > CAP || !cap.is_multiple_of(8) || (!affine && cap != min) {
            return Err(bad("R_A03B_LAYOUT"));
        }
        Ok(Self {
            name: name.to_owned(),
            shape,
            cap,
            affine,
        })
    }
    pub fn dense_owned(name: &str, axes: &[u64], cap: u64) -> H<Self> {
        Self::new(name, axes, cap, false)
    }
    pub fn dense_affine(name: &str, axes: &[u64], cap: u64) -> H<Self> {
        Self::new(name, axes, cap, true)
    }
    pub(super) fn checked(&self) -> H<Guard> {
        // Shallow raw rank/padding/product check before any axes access.
        self.shape
            .checked_array(Policy::default())
            .map_err(|_| bad("R_A03B_SHAPE"))?;
        if !crate::identifier(&self.name) {
            return Err(bad("R_A03B_NAME"));
        }
        let min = mul(self.shape.logical(), 8)?;
        if self.cap < min
            || self.cap > CAP
            || !self.cap.is_multiple_of(8)
            || (!self.affine && self.cap != min)
        {
            return Err(bad("R_A03B_LAYOUT"));
        }
        Ok(Guard {
            d: Desc {
                kind: Kind::DenseF64,
                shape: self.shape,
                nnz: 0,
            },
            cap: self.cap,
            view: self.affine,
        })
    }
}
pub(super) fn array_guards(specs: &[MixedValueSpecV1]) -> H<BTreeMap<String, Guard>> {
    if specs.is_empty() || specs.len() > 16 {
        return Err(bad("C6_CONTROL_LIMIT"));
    }
    let mut out = BTreeMap::new();
    for s in specs {
        if out.insert(s.name.clone(), s.checked()?).is_some() {
            return Err(bad("R_A03B_NAME"));
        }
    }
    Ok(out)
}
fn array_shape(axes: &[u64]) -> H<Shape> {
    let shape = Shape::new(axes, Policy::default()).map_err(|_| bad("R_A03B_SHAPE"))?;
    shape
        .checked_array(Policy::default())
        .map_err(|_| bad("R_A03B_SHAPE"))?;
    Ok(shape)
}
/// Native finite binary64 array metadata. Inactive axes/strides are zero.
/// The full owner capacity is reported even for a small borrowed view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DenseArrayDescriptorV1 {
    pub rank: u8,
    pub axes: [u64; 8],
    pub logical: u64,
    pub parent_rank: u8,
    pub parent_axes: [u64; 8],
    pub strides: [i64; 8],
    pub offset_elements: u64,
    pub backing_bytes: u64,
    pub read_only_view: bool,
}
impl Handle {
    /// Adopt exact owned native finite F64, in column-major order, rank 1..8.
    pub fn dense_f64_nd(axes: &[u64], values: Vec<f64>) -> H<Self> {
        let shape = array_shape(axes)?;
        if values.len() as u64 != shape.logical() {
            return Err(bad("R_A03B_SHAPE"));
        }
        if values.capacity() != values.len() {
            return Err(bad("R_A03B_LAYOUT"));
        }
        let before = values.as_ptr();
        let value =
            Dense::from_owned_f64(shape, values, Policy::default(), true).map_err(|e| match e {
                crate::value_foundation::Reject::NonFinite => bad("R_A03B_NONFINITE"),
                crate::value_foundation::Reject::Length => bad("R_A03B_SHAPE"),
                _ => bad("R_A03B_LAYOUT"),
            })?;
        let h = Self(Arc::new(Value::dense(value)));
        if h.array_f64_span()?.as_ptr() != before {
            return Err(bad("R_A03B_LAYOUT"));
        }
        Ok(h)
    }
    pub fn array_descriptor(&self) -> H<DenseArrayDescriptorV1> {
        let (lanes, b) = self
            .0
            .array_backing(Policy::default())
            .map_err(|_| bad("R_A03B_LAYOUT"))?;
        if b.capacity > CAP || lanes.len() as u64 != b.backing_shape.logical() {
            return Err(bad("R_A03B_LAYOUT"));
        }
        let mut axes = [0; 8];
        let mut parent_axes = [0; 8];
        let rank = b.shape.axes().len();
        let parent_rank = b.backing_shape.axes().len();
        axes[..rank].copy_from_slice(b.shape.axes());
        parent_axes[..parent_rank].copy_from_slice(b.backing_shape.axes());
        Ok(DenseArrayDescriptorV1 {
            rank: rank as u8,
            axes,
            logical: b.shape.logical(),
            parent_rank: parent_rank as u8,
            parent_axes,
            strides: b.strides,
            offset_elements: b.offset,
            backing_bytes: b.capacity,
            read_only_view: matches!(&*self.0, Value::DenseView(_)),
        })
    }
    /// Borrow a contiguous visible native span. Strided views refuse rather
    /// than copy. Unlike the historic as_f64(), allows rank 1..8.
    pub fn array_f64_span(&self) -> H<&[f64]> {
        self.0
            .array_f64_span(Policy::default(), CAP)
            .map_err(|_| bad("R_A03B_LAYOUT"))
    }
    /// Read one coordinate, using checked one-based indices, without copying
    /// or materializing the visible array.
    pub fn array_f64_at(&self, coords: &[u64]) -> H<f64> {
        let (_, info) = self
            .0
            .array_backing(Policy::default())
            .map_err(|_| bad("R_A03B_LAYOUT"))?;
        if coords.len() != info.shape.axes().len() {
            return Err(bad("R_ND_INDEX"));
        }
        let mut z = [0; 8];
        for (i, (&c, &d)) in coords.iter().zip(info.shape.axes()).enumerate() {
            if c == 0 || c > d {
                return Err(bad("R_ND_INDEX"));
            }
            z[i] = c - 1;
        }
        self.0
            .dense_f64_at(&z[..coords.len()])
            .copied()
            .map_err(|_| bad("R_ND_INDEX"))
    }
}
impl Handle {
    /// Read-only affine slice. Axis and start are one-based; step is signed,
    /// nonzero; no implicit materialization or numeric copy.
    pub fn slice_nd(&self, axis: u64, start: u64, len: u64, step: i64) -> H<Self> {
        let p = Policy::default();
        let (_, b) = self.0.array_backing(p).map_err(|_| bad("R_A03B_LAYOUT"))?;
        if axis == 0
            || axis > b.shape.axes().len() as u64
            || start == 0
            || len == 0
            || len > p.max_axis
            || step == 0
            || step.unsigned_abs() > p.max_axis
        {
            return Err(bad("R_ND_INDEX"));
        }
        let v = self
            .0
            .view_slice_nd((axis - 1) as usize, start - 1, len, step, p, CAP)
            .map_err(|_| bad("R_ND_INDEX"))?;
        Ok(Self(Arc::new(v)))
    }
    /// Read-only permutation of every axis, one-based bijection.
    pub fn permute_nd(&self, order: &[u64]) -> H<Self> {
        let p = Policy::default();
        let (_, b) = self.0.array_backing(p).map_err(|_| bad("R_A03B_LAYOUT"))?;
        let rank = b.shape.axes().len();
        if order.len() != rank || order.iter().any(|&a| a == 0 || a > rank as u64) {
            return Err(bad("R_ND_PERMUTE"));
        }
        let mut o = [0usize; 8];
        for (i, &a) in order.iter().enumerate() {
            o[i] = (a - 1) as usize;
        }
        let v = self
            .0
            .view_permute_nd(&o[..rank], p, CAP)
            .map_err(|_| bad("R_ND_PERMUTE"))?;
        Ok(Self(Arc::new(v)))
    }
    /// Read-only reshape, requiring the original strict canonical stride
    /// predicate; noncontiguous and singleton-noncanonical layouts refuse.
    pub fn reshape_nd(&self, axes: &[u64]) -> H<Self> {
        let p = Policy::default();
        let target = array_shape(axes).map_err(|_| bad("R_ND_RESHAPE_SHAPE"))?;
        let (_, b) = self.0.array_backing(p).map_err(|_| bad("R_A03B_LAYOUT"))?;
        if target.logical() != b.shape.logical() {
            return Err(bad("R_ND_RESHAPE_SHAPE"));
        }
        let v = self
            .0
            .view_reshape_nd(axes, p, CAP)
            .map_err(|_| bad("R_ND_RESHAPE_LAYOUT"))?;
        Ok(Self(Arc::new(v)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a01_02_array_adopt_rank1_3_8_and_raw_layout() {
        for axes in [&[3][..], &[2, 3, 2][..], &[2, 1, 1, 1, 3, 1, 1, 2][..]] {
            let n = axes.iter().product::<u64>() as usize;
            let mut v = vec![0.; n];
            v[1] = -0.;
            v[2] = f64::from_bits(1);
            let ptr = v.as_ptr();
            let h = Handle::dense_f64_nd(axes, v).unwrap();
            let d = h.array_descriptor().unwrap();
            assert_eq!(
                (
                    d.rank,
                    d.parent_rank,
                    d.logical,
                    d.backing_bytes,
                    d.offset_elements,
                    d.read_only_view
                ),
                (
                    axes.len() as u8,
                    axes.len() as u8,
                    n as u64,
                    n as u64 * 8,
                    0,
                    false
                )
            );
            assert_eq!(&d.axes[..axes.len()], axes);
            assert_eq!(d.axes, d.parent_axes);
            let mut product = 1;
            for (i, &a) in axes.iter().enumerate() {
                assert_eq!(d.strides[i], product);
                product *= a as i64;
            }
            assert_eq!(h.array_f64_span().unwrap().as_ptr(), ptr);
            assert_eq!(h.array_f64_span().unwrap()[1].to_bits(), 1u64 << 63);
            assert_eq!(h.array_f64_span().unwrap()[2].to_bits(), 1);
            assert!(h.descriptor().is_err() && h.as_f64().is_err());
            let mut c = vec![1; axes.len()];
            c[0] = 2;
            assert_eq!(h.array_f64_at(&c).unwrap().to_bits(), 1u64 << 63);
        }
    }
    #[test]
    fn a01_02_array_constructor_and_spec_refusals() {
        for axes in [
            &[][..],
            &[1; 9][..],
            &[0, 2][..],
            &[100001][..],
            &[100000, 100000][..],
        ] {
            assert_eq!(
                Handle::dense_f64_nd(axes, vec![]).unwrap_err().code,
                "R_A03B_SHAPE"
            );
            assert_eq!(
                MixedValueSpecV1::dense_owned("X", axes, 8)
                    .unwrap_err()
                    .code,
                "R_A03B_SHAPE"
            );
        }
        assert_eq!(
            Handle::dense_f64_nd(&[2], vec![1.]).unwrap_err().code,
            "R_A03B_SHAPE"
        );
        let mut slack = Vec::with_capacity(3);
        slack.extend([1., 2.]);
        assert_eq!(
            Handle::dense_f64_nd(&[2], slack).unwrap_err().code,
            "R_A03B_LAYOUT"
        );
        for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                Handle::dense_f64_nd(&[1], vec![v]).unwrap_err().code,
                "R_A03B_NONFINITE"
            );
        }
        assert!(MixedValueSpecV1::dense_affine("A", &[2, 3, 2], 128).is_ok());
        for cap in [0, 88, 97, CAP + 8] {
            assert_eq!(
                MixedValueSpecV1::dense_affine("A", &[2, 3, 2], cap)
                    .unwrap_err()
                    .code,
                "R_A03B_LAYOUT"
            );
        }
        assert_eq!(
            MixedValueSpecV1::dense_owned("A", &[2, 3, 2], 128)
                .unwrap_err()
                .code,
            "R_A03B_LAYOUT"
        );
    }
}
