//! Private F1 storage/view experiment, zero-based physical element offsets.
//! No public ABI or process-RSS/allocator-overhead claim.
use super::*;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ViewReject {
    Value(Reject),
    Layout,
    Overflow,
    Slice,
    #[cfg(any(
        test,
        feature = "runtime-mixed-array-experimental",
        feature = "runtime-scalable-value-experimental"
    ))]
    Permutation,
    #[cfg(any(test, feature = "runtime-scalable-value-experimental"))]
    Broadcast,
    Reshape,
    ResidentLimit,
}
impl From<Reject> for ViewReject {
    fn from(e: Reject) -> Self {
        Self::Value(e)
    }
}
pub(crate) type VResult<T> = Result<T, ViewReject>;
#[derive(Clone, Copy, Debug)]
pub(crate) struct ViewBudget {
    pub(crate) value: Policy,
    // Owned numeric Vec capacity bytes: source plus prospective destination.
    pub(crate) resident: u64,
}
impl Default for ViewBudget {
    fn default() -> Self {
        Self {
            value: Policy::default(),
            resident: 8 * 1024 * 1024,
        }
    }
}
fn cap_bytes(d: &Dense) -> VResult<u64> {
    Ok(d.storage.capacity_bytes()?)
}
fn raw_bytes(shape: Shape, dtype: DType) -> VResult<u64> {
    Ok(times(
        times(shape.logical(), dtype.planes())?,
        dtype.width(),
    )?)
}
fn admit_resident(bytes: u64, b: ViewBudget) -> VResult<()> {
    if bytes > b.resident {
        Err(ViewReject::ResidentLimit)
    } else {
        Ok(())
    }
}
fn canonical_strides(shape: Shape) -> VResult<[i64; 8]> {
    let mut s = [0; 8];
    if shape.logical() == 0 {
        return Ok(s);
    }
    let mut product = 1_u64;
    for (i, &d) in shape.axes().iter().enumerate() {
        s[i] = i64::try_from(product).map_err(|_| ViewReject::Overflow)?;
        product = product.checked_mul(d).ok_or(ViewReject::Overflow)?;
    }
    if product != shape.logical() {
        return Err(ViewReject::Layout);
    }
    Ok(s)
}
fn extent(offset: u64, shape: Shape, strides: [i64; 8], backing_len: u64) -> VResult<()> {
    if strides[shape.axes().len()..].iter().any(|&s| s != 0) {
        return Err(ViewReject::Layout);
    }
    if shape.logical() == 0 {
        return if offset == 0 && strides == [0; 8] {
            Ok(())
        } else {
            Err(ViewReject::Layout)
        };
    }
    let (mut lo, mut hi) = (i128::from(offset), i128::from(offset));
    for (&d, &s) in shape.axes().iter().zip(&strides) {
        let delta = i128::from(d - 1)
            .checked_mul(i128::from(s))
            .ok_or(ViewReject::Overflow)?;
        lo = lo.checked_add(delta.min(0)).ok_or(ViewReject::Overflow)?;
        hi = hi.checked_add(delta.max(0)).ok_or(ViewReject::Overflow)?;
    }
    if lo < 0 || hi < lo || hi >= i128::from(backing_len) {
        return Err(ViewReject::Layout);
    }
    Ok(())
}
/// Common allocation-free checked column-major layout for both legacy and
/// genuinely resource-backed views. No backing handle or numeric access.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StridedLayout {
    pub(crate) shape: Shape,
    pub(crate) offset: u64,
    pub(crate) strides: [i64; 8],
}
impl StridedLayout {
    pub(crate) fn canonical(shape: Shape, backing_len: u64) -> VResult<Self> {
        Self::checked(shape, 0, canonical_strides(shape)?, backing_len)
    }
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fn validate(&self, backing_len: u64) -> VResult<()> {
        extent(self.offset, self.shape, self.strides, backing_len)
    }
    fn checked(
        shape: Shape,
        mut offset: u64,
        mut strides: [i64; 8],
        backing_len: u64,
    ) -> VResult<Self> {
        if shape.logical() == 0 {
            offset = 0;
            strides = [0; 8];
        }
        extent(offset, shape, strides, backing_len)?;
        Ok(Self {
            shape,
            offset,
            strides,
        })
    }
    fn derive(
        &self,
        shape: Shape,
        offset: u64,
        strides: [i64; 8],
        backing_len: u64,
    ) -> VResult<Self> {
        Self::checked(shape, offset, strides, backing_len)
    }
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fn linear_physical(&self, mut index: u64, backing_len: u64) -> VResult<u64> {
        if index >= self.shape.logical() {
            return Err(Reject::Index.into());
        }
        let mut coords = [0; 8];
        for (axis, &d) in self.shape.axes().iter().enumerate() {
            coords[axis] = index % d;
            index /= d;
        }
        self.physical(&coords[..self.shape.axes().len()], backing_len)
    }
    #[cfg(any(
        test,
        feature = "runtime-mixed-array-experimental",
        feature = "runtime-scalable-value-experimental"
    ))]
    pub(crate) fn permute(&self, order: &[usize], p: Policy, backing_len: u64) -> VResult<Self> {
        let rank = self.shape.axes().len();
        if order.len() != rank {
            return Err(ViewReject::Permutation);
        }
        let (mut axes, mut ss, mut seen) = ([0; 8], [0; 8], [false; 8]);
        for (i, &j) in order.iter().enumerate() {
            if j >= rank || seen[j] {
                return Err(ViewReject::Permutation);
            }
            seen[j] = true;
            axes[i] = self.shape.axes()[j];
            ss[i] = self.strides[j];
        }
        self.derive(Shape::new(&axes[..rank], p)?, self.offset, ss, backing_len)
    }

    pub(crate) fn slice(
        &self,
        axis: usize,
        start: u64,
        len: u64,
        step: i64,
        p: Policy,
        backing_len: u64,
    ) -> VResult<Self> {
        let rank = self.shape.axes().len();
        if axis >= rank || step == 0 {
            return Err(ViewReject::Slice);
        }
        let dim = self.shape.axes()[axis];
        if len == 0 {
            if start > dim {
                return Err(ViewReject::Slice);
            }
        } else {
            let last = i128::from(start)
                .checked_add(
                    i128::from(len - 1)
                        .checked_mul(i128::from(step))
                        .ok_or(ViewReject::Overflow)?,
                )
                .ok_or(ViewReject::Overflow)?;
            if start >= dim || last < 0 || last >= i128::from(dim) {
                return Err(ViewReject::Slice);
            }
        }
        let mut axes = [0; 8];
        axes[..rank].copy_from_slice(self.shape.axes());
        axes[axis] = len;
        let shape = Shape::new(&axes[..rank], p)?;
        if shape.logical() == 0 {
            return self.derive(shape, 0, [0; 8], backing_len);
        }
        let delta = i128::from(start)
            .checked_mul(i128::from(self.strides[axis]))
            .ok_or(ViewReject::Overflow)?;
        let off = i128::from(self.offset)
            .checked_add(delta)
            .ok_or(ViewReject::Overflow)?;
        let mut ss = self.strides;
        ss[axis] = ss[axis].checked_mul(step).ok_or(ViewReject::Overflow)?;
        self.derive(
            shape,
            u64::try_from(off).map_err(|_| ViewReject::Layout)?,
            ss,
            backing_len,
        )
    }
    #[cfg(any(test, feature = "runtime-scalable-value-experimental"))]
    pub(crate) fn broadcast_to(&self, axes: &[u64], p: Policy, backing_len: u64) -> VResult<Self> {
        if axes.len() < self.shape.axes().len() || axes.len() > 8 {
            return Err(ViewReject::Broadcast);
        }
        extent(self.offset, self.shape, self.strides, backing_len)?;
        let mut ss = self.strides;
        for (i, &new) in axes.iter().enumerate() {
            let old = self.shape.axes().get(i).copied().unwrap_or(1);
            if i >= self.shape.axes().len() {
                ss[i] = 0;
            }
            if old != new {
                if old != 1 {
                    return Err(ViewReject::Broadcast);
                }
                ss[i] = 0;
            }
        }
        self.derive(Shape::new(axes, p)?, self.offset, ss, backing_len)
    }

    pub(crate) fn reshape(&self, axes: &[u64], p: Policy, backing_len: u64) -> VResult<Self> {
        let shape = Shape::new(axes, p)?;
        if shape.logical() != self.shape.logical() || self.strides != canonical_strides(self.shape)?
        {
            return Err(ViewReject::Reshape);
        }
        self.derive(shape, self.offset, canonical_strides(shape)?, backing_len)
    }

    pub(crate) fn physical(&self, coords: &[u64], backing_len: u64) -> VResult<u64> {
        if coords.len() != self.shape.axes().len()
            || self.shape.logical() == 0
            || coords.iter().zip(self.shape.axes()).any(|(&i, &d)| i >= d)
        {
            return Err(Reject::Index.into());
        }
        let mut off = i128::from(self.offset);
        for (&i, &s) in coords.iter().zip(&self.strides) {
            off = off
                .checked_add(
                    i128::from(i)
                        .checked_mul(i128::from(s))
                        .ok_or(ViewReject::Overflow)?,
                )
                .ok_or(ViewReject::Overflow)?;
        }
        let off = u64::try_from(off).map_err(|_| ViewReject::Layout)?;
        if off >= backing_len {
            return Err(ViewReject::Layout);
        }
        Ok(off)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct View {
    backing: Arc<Dense>,
    shape: Shape,
    offset: u64,
    strides: [i64; 8],
    quote: Quote,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg(test)]
struct CopyReceipt {
    source_capacity: u64,
    destination_capacity: u64,
    simultaneous_capacity: u64,
    copied_bytes: u64,
    written_bytes: u64,
    backing_objects_created: usize,
    numeric_buffers_created: usize,
    source_owners_before: usize,
    destination_owners: usize,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg(test)]
struct Ownership {
    distinct_backings: usize,
    capacity_bytes: u64,
}
#[cfg(test)]
fn ownership(views: &[&View]) -> VResult<Ownership> {
    let mut out = Ownership::default();
    for (i, v) in views.iter().enumerate() {
        if !views[..i]
            .iter()
            .any(|old| Arc::ptr_eq(&v.backing, &old.backing))
        {
            out.distinct_backings += 1;
            out.capacity_bytes = plus(out.capacity_bytes, cap_bytes(&v.backing)?)?;
        }
    }
    Ok(out)
}
impl View {
    #[cfg(test)]
    fn from_dense(d: Dense, b: ViewBudget) -> VResult<Self> {
        #[cfg(all(
            feature = "runtime-scalable-value-experimental",
            feature = "runtime-foundation-experimental"
        ))]
        if matches!(
            &d.storage,
            DenseStorage::TrackedF64(_) | DenseStorage::TrackedC64(_)
        ) {
            return Err(Reject::LegacyType.into());
        }
        let shape = d.shape;
        let q = dense_quote(shape, d.dtype, b.value)?;
        if d.storage.len_bytes()? != raw_bytes(shape, d.dtype)? || d.quote != q {
            return Err(ViewReject::Layout);
        }
        admit_resident(cap_bytes(&d)?, b)?;
        let strides = StridedLayout::canonical(shape, d.shape.logical())?.strides;
        Ok(Self {
            backing: Arc::new(d),
            shape,
            offset: 0,
            strides,
            quote: q,
        })
    }
    fn derive(&self, shape: Shape, offset: u64, strides: [i64; 8], b: ViewBudget) -> VResult<Self> {
        let quote = dense_quote(shape, self.backing.dtype, b.value)?;
        admit_resident(cap_bytes(&self.backing)?, b)?;
        let StridedLayout {
            offset, strides, ..
        } = StridedLayout::checked(shape, offset, strides, self.backing.shape.logical())?;
        Ok(Self {
            backing: Arc::clone(&self.backing),
            shape,
            offset,
            strides,
            quote,
        })
    }
    #[cfg(test)]
    fn owners(&self) -> usize {
        Arc::strong_count(&self.backing)
    }
    #[cfg(test)]
    fn shares(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.backing, &other.backing)
    }
    fn layout(&self) -> StridedLayout {
        StridedLayout {
            shape: self.shape,
            offset: self.offset,
            strides: self.strides,
        }
    }
    #[cfg(any(test, feature = "runtime-mixed-array-experimental"))]
    pub(super) fn permute(&self, order: &[usize], b: ViewBudget) -> VResult<Self> {
        let l = self
            .layout()
            .permute(order, b.value, self.backing.shape.logical())?;
        self.derive(l.shape, l.offset, l.strides, b)
    }
    #[cfg(test)]
    fn transpose(&self, b: ViewBudget) -> VResult<Self> {
        if self.shape.axes().len() != 2 {
            return Err(ViewReject::Permutation);
        }
        self.permute(&[1, 0], b)
    }
    pub(crate) fn slice(
        &self,
        axis: usize,
        start: u64,
        len: u64,
        step: i64,
        b: ViewBudget,
    ) -> VResult<Self> {
        let l = self.layout().slice(
            axis,
            start,
            len,
            step,
            b.value,
            self.backing.shape.logical(),
        )?;
        self.derive(l.shape, l.offset, l.strides, b)
    }
    #[cfg(test)]
    fn broadcast_to(&self, axes: &[u64], b: ViewBudget) -> VResult<Self> {
        let l = self
            .layout()
            .broadcast_to(axes, b.value, self.backing.shape.logical())?;
        self.derive(l.shape, l.offset, l.strides, b)
    }
    pub(crate) fn reshape(&self, axes: &[u64], b: ViewBudget) -> VResult<Self> {
        let l = self
            .layout()
            .reshape(axes, b.value, self.backing.shape.logical())?;
        self.derive(l.shape, l.offset, l.strides, b)
    }
    fn physical(&self, coords: &[u64]) -> VResult<u64> {
        self.layout().physical(coords, self.backing.shape.logical())
    }
    #[cfg(test)]
    fn word_offset(&self, coords: &[u64], plane: u64) -> VResult<u64> {
        if plane >= self.backing.dtype.planes() {
            return Err(Reject::Index.into());
        }
        let words = plus(
            times(plane, self.backing.shape.logical())?,
            self.physical(coords)?,
        )?;
        if times(plus(words, 1)?, self.backing.dtype.width())? > self.backing.storage.len_bytes()? {
            return Err(ViewReject::Layout);
        }
        Ok(words)
    }
    #[cfg(test)]
    pub(crate) fn word(&self, coords: &[u64], plane: u64) -> VResult<Word> {
        Ok(self
            .backing
            .storage
            .word(self.word_offset(coords, plane)?, self.backing.dtype.width())?)
    }
    pub(crate) fn f64_at(&self, coords: &[u64]) -> VResult<&f64> {
        let off = self.physical(coords)?;
        self.backing
            .storage
            .zero_copy_f64()?
            .get(count(off)?)
            .ok_or(ViewReject::Layout)
    }
    #[cfg(test)]
    fn linear_word(&self, mut i: u64, plane: u64) -> VResult<Word> {
        if i >= self.shape.logical() {
            return Err(Reject::Index.into());
        }
        let mut coords = [0; 8];
        for (k, &d) in self.shape.axes().iter().enumerate() {
            coords[k] = i % d;
            i /= d;
        }
        self.word(&coords[..self.shape.axes().len()], plane)
    }
    #[cfg(test)]
    #[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)]    fn materialize(&self, b: ViewBudget) -> VResult<(Self, CopyReceipt)> {
        let dtype = self.backing.dtype;
        let quote = dense_quote(self.shape, dtype, b.value)?;
        let needed = raw_bytes(self.shape, dtype)?;
        let old = cap_bytes(&self.backing)?;
        let owners = self.owners();
        admit_resident(plus(old, needed)?, b)?;
        let storage = match &self.backing.storage {
            DenseStorage::F64(_) => { #[cfg(feature = "runtime-mixed-array-experimental")] let values=self.gather_native_f64(b, |_| {})?; #[cfg(not(feature = "runtime-mixed-array-experimental"))]
                let mut values = reserve_dense(count(self.shape.logical())?)?; #[cfg(not(feature = "runtime-mixed-array-experimental"))]
                for i in 0..self.shape.logical() {
                    let w = self.linear_word(i, 0)?;
                    values.push(f64::from_le_bytes(
                        w.as_bytes().try_into().map_err(|_| ViewReject::Layout)?,
                    ));
                }
                DenseStorage::F64(values)
            }
            #[cfg(all(feature = "runtime-scalable-value-experimental", feature = "runtime-foundation-experimental"))]
            DenseStorage::TrackedF64(_) | DenseStorage::TrackedC64(_) => return Err(Reject::LegacyType.into()),
            DenseStorage::Wire(_) => {
                let mut raw = reserve_dense(count(needed)?)?;
                for plane in 0..dtype.planes() {
                    for i in 0..self.shape.logical() {
                        raw.extend_from_slice(self.linear_word(i, plane)?.as_bytes());
                    }
                }
                DenseStorage::Wire(raw)
            }
        };
        let new = storage.capacity_bytes()?;
        let peak = plus(old, new)?;
        admit_resident(peak, b)?;
        if storage.len_bytes()? != needed || new != needed {
            return Err(ViewReject::Layout);
        }
        let d = Dense {
            shape: self.shape,
            dtype,
            storage,
            float_policy: self.backing.float_policy,
            quote,
        };
        let next = Self::from_dense(d, b)?;
        let receipt = CopyReceipt {
            source_capacity: old,
            destination_capacity: new,
            simultaneous_capacity: peak,
            copied_bytes: needed,
            written_bytes: 0,
            backing_objects_created: 1,
            numeric_buffers_created: usize::from(new != 0),
            source_owners_before: owners,
            destination_owners: next.owners(),
        };
        Ok((next, receipt))
    }
    #[cfg(test)]
    fn write_word(
        &mut self,
        coords: &[u64],
        plane: u64,
        word: &[u8],
        b: ViewBudget,
    ) -> VResult<CopyReceipt> {
        let dtype = self.backing.dtype;
        let offset = self.word_offset(coords, plane)?;
        let width = dtype.width();
        if word.len() != count(width)? {
            return Err(Reject::Length.into());
        }
        validate_words(dtype, word, Endian::Little, self.backing.float_policy)?;
        dense_quote(self.shape, dtype, b.value)?;
        let old = cap_bytes(&self.backing)?;
        admit_resident(old, b)?;
        let owners = self.owners();
        let full_canonical = self.shape == self.backing.shape
            && self.offset == 0
            && self.strides == canonical_strides(self.shape)?;
        if full_canonical && let Some(backing) = Arc::get_mut(&mut self.backing) {
            backing.storage.set_word(offset, width, word)?;
            return Ok(CopyReceipt {
                source_capacity: old,
                destination_capacity: old,
                simultaneous_capacity: old,
                copied_bytes: 0,
                written_bytes: width,
                backing_objects_created: 0,
                numeric_buffers_created: 0,
                source_owners_before: owners,
                destination_owners: 1,
            });
        }
        let (mut next, mut receipt) = self.materialize(b)?;
        let dst = next.word_offset(coords, plane)?;
        Arc::get_mut(&mut next.backing)
            .ok_or(ViewReject::Layout)?
            .storage
            .set_word(dst, width, word)?;
        receipt.written_bytes = width;
        *self = next;
        Ok(receipt)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DenseBacking {
    pub capacity: u64,
    pub shape: Shape,
    pub backing_shape: Shape,
    pub offset: u64,
    pub strides: [i64; 8],
}
impl ViewReject {
    #[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)]    pub(super) fn into_value(self) -> Reject {
        match self {
            Self::Value(r) => r,
            Self::Overflow => Reject::PayloadOverflow,
            Self::ResidentLimit => Reject::PayloadLimit,
            Self::Layout | Self::Slice | Self::Reshape => Reject::LegacyShape,
            #[cfg(any(test, feature="runtime-scalable-value-experimental"))]
            Self::Broadcast => Reject::LegacyShape,
            #[cfg(any(test, feature="runtime-mixed-array-experimental", feature="runtime-scalable-value-experimental"))]
            Self::Permutation => Reject::LegacyShape,
        }
    }
}
impl View {
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fn tracked_parts(&self) -> Option<(&Arc<Dense>, StridedLayout)> {
        let owner = self.backing.tracked_f64_owner()?;
        let layout = self.layout();
        layout.validate(owner.len()).ok()?;
        Some((&self.backing, layout))
    }
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fn from_tracked_parts(backing: Arc<Dense>, layout: StridedLayout) -> VResult<Self> {
        let owner = backing.tracked_f64_owner().ok_or(Reject::LegacyType)?;
        layout.validate(owner.len())?;
        // Native views retain the original physical payload quote. Logical
        // materialization/export bytes are separately checked by the native job.
        let quote = backing.quote;
        Ok(Self {
            backing,
            shape: layout.shape,
            offset: layout.offset,
            strides: layout.strides,
            quote,
        })
    }
    pub(crate) fn from_shared(backing: Arc<Dense>, b: ViewBudget) -> VResult<Self> {
        #[cfg(all(
            feature = "runtime-scalable-value-experimental",
            feature = "runtime-foundation-experimental"
        ))]
        if matches!(
            &backing.storage,
            DenseStorage::TrackedF64(_) | DenseStorage::TrackedC64(_)
        ) {
            return Err(Reject::LegacyType.into());
        }
        let shape = backing.shape;
        let quote = dense_quote(shape, backing.dtype, b.value)?;
        if backing.storage.len_bytes()? != raw_bytes(shape, backing.dtype)?
            || backing.quote != quote
        {
            return Err(ViewReject::Layout);
        }
        admit_resident(cap_bytes(&backing)?, b)?;
        let strides = StridedLayout::canonical(shape, backing.shape.logical())?.strides;
        Ok(Self {
            backing,
            shape,
            offset: 0,
            strides,
            quote,
        })
    }
    pub(crate) fn shape(&self) -> Shape {
        self.shape
    }
    pub(crate) fn dtype(&self) -> DType {
        self.backing.dtype
    }
    pub(crate) fn finite_policy(&self) -> bool {
        self.backing.finite_policy()
    }
    pub(crate) fn quote(&self) -> Quote {
        self.quote
    }
    pub(crate) fn backing_info(&self, p: Policy) -> VResult<DenseBacking> {
        if dense_quote(self.shape, self.dtype(), p)? != self.quote {
            return Err(ViewReject::Layout);
        }
        extent(
            self.offset,
            self.shape,
            self.strides,
            self.backing.shape.logical(),
        )?;
        Ok(DenseBacking {
            capacity: cap_bytes(&self.backing)?,
            shape: self.shape,
            backing_shape: self.backing.shape,
            offset: self.offset,
            strides: self.strides,
        })
    }
    pub(crate) fn checked_clone(&self, b: ViewBudget) -> VResult<Self> {
        admit_resident(self.backing_info(b.value)?.capacity, b)?;
        Ok(self.clone())
    }
    pub(crate) fn backing_ptr(&self) -> *const Dense {
        Arc::as_ptr(&self.backing)
    }
    pub(crate) fn column2(&self, col: u64, b: ViewBudget) -> VResult<Self> {
        if self.shape.axes().len() != 2 {
            return Err(ViewReject::Layout);
        }
        self.slice(1, col, 1, 1, b)
    }
    fn canonical_element_span(&self, plane: u64, b: ViewBudget) -> VResult<std::ops::Range<usize>> {
        let info = self.backing_info(b.value)?;
        admit_resident(info.capacity, b)?;
        if plane >= self.dtype().planes() {
            return Err(Reject::Index.into());
        }
        if self.shape.logical() == 0 {
            return Ok(0..0);
        }
        let expected = canonical_strides(self.shape)?;
        if self
            .shape
            .axes()
            .iter()
            .enumerate()
            .any(|(i, &d)| d > 1 && self.strides[i] != expected[i])
        {
            return Err(ViewReject::Layout);
        }
        let end = plus(self.offset, self.shape.logical())?;
        if end > self.backing.shape.logical() {
            return Err(ViewReject::Layout);
        }
        let first = plus(times(plane, self.backing.shape.logical())?, self.offset)?;
        let last = plus(first, self.shape.logical())?;
        Ok(count(first)?..count(last)?)
    }
    pub(crate) fn canonical_f64_span(&self, b: ViewBudget) -> VResult<&[f64]> {
        let range = self.canonical_element_span(0, b)?;
        self.backing
            .storage
            .zero_copy_f64()?
            .get(range)
            .ok_or(ViewReject::Layout)
    }
    fn canonical_plane_span(&self, plane: u64, b: ViewBudget) -> VResult<&[u8]> {
        let range = self.canonical_element_span(plane, b)?;
        let width = count(self.dtype().width())?;
        let a = range.start.checked_mul(width).ok_or(ViewReject::Overflow)?;
        let z = range.end.checked_mul(width).ok_or(ViewReject::Overflow)?;
        self.backing
            .storage
            .wire_bytes()?
            .get(a..z)
            .ok_or(ViewReject::Layout)
    }
    #[cfg(test)]
    fn canonical_plane_bytes(&self, plane: u64, b: ViewBudget) -> VResult<Vec<u8>> {
        match &self.backing.storage {
            DenseStorage::F64(v) => {
                let range = self.canonical_element_span(plane, b)?;
                Ok(v.get(range)
                    .ok_or(ViewReject::Layout)?
                    .iter()
                    .flat_map(|x| x.to_bits().to_le_bytes())
                    .collect())
            }
            DenseStorage::Wire(_) => Ok(self.canonical_plane_span(plane, b)?.to_vec()),
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            DenseStorage::TrackedF64(_) | DenseStorage::TrackedC64(_) => {
                Err(Reject::LegacyType.into())
            }
        }
    }
    #[cfg(test)]
    pub(crate) fn canonical_bytes(&self, b: ViewBudget) -> VResult<Vec<u8>> {
        let plane = self.canonical_plane_bytes(0, b)?;
        if self.dtype().planes() == 1 || self.shape.logical() == 0 {
            return Ok(plane);
        }
        if self.offset != 0 || self.shape.logical() != self.backing.shape.logical() {
            return Err(ViewReject::Layout);
        }
        self.canonical_plane_span(1, b)?;
        Ok(self.backing.storage.wire_bytes()?.to_vec())
    }
    pub(crate) fn to_numeric_checked(
        &self,
        p: Policy,
        capacity_bound: u64,
    ) -> VResult<(Numeric, u64)> {
        if !matches!(self.dtype(), DType::F64 | DType::C64) {
            return Err(Reject::LegacyType.into());
        }
        let [r, c] = self.shape.axes() else {
            return Err(Reject::LegacyShape.into());
        };
        if self.shape.logical() == 0 || self.shape.logical() > crate::limits::MATRIX_ELEMENTS as u64
        {
            return Err(Reject::LegacyShape.into());
        }
        let b = ViewBudget {
            value: p,
            resident: capacity_bound,
        };
        match &self.backing.storage {
            DenseStorage::F64(_) => {
                self.canonical_f64_span(b)?;
            }
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            DenseStorage::TrackedF64(_) | DenseStorage::TrackedC64(_) => {
                return Err(Reject::LegacyType.into());
            }
            DenseStorage::Wire(_) => {
                for plane in 0..self.dtype().planes() {
                    validate_words(
                        self.dtype(),
                        self.canonical_plane_span(plane, b)?,
                        Endian::Little,
                        FloatPolicy::Finite,
                    )?;
                }
            }
        }
        let (r, c) = (count(*r)?, count(*c)?);
        let lane = |plane: u64| -> VResult<Matrix> {
            let mut row_major = reserve(count(self.shape.logical())?)?;
            if row_major.capacity() > count(self.shape.logical())? {
                return Err(ViewReject::ResidentLimit);
            }
            match &self.backing.storage {
                DenseStorage::F64(_) => {
                    let v = self.canonical_f64_span(b)?;
                    for i in 0..r {
                        for j in 0..c {
                            row_major.push(v[j * r + i]);
                        }
                    }
                }
                #[cfg(all(
                    feature = "runtime-scalable-value-experimental",
                    feature = "runtime-foundation-experimental"
                ))]
                DenseStorage::TrackedF64(_) | DenseStorage::TrackedC64(_) => {
                    return Err(Reject::LegacyType.into());
                }
                DenseStorage::Wire(_) => {
                    let raw = self.canonical_plane_span(plane, b)?;
                    for i in 0..r {
                        for j in 0..c {
                            let offset = j
                                .checked_mul(r)
                                .and_then(|v| v.checked_add(i))
                                .and_then(|v| v.checked_mul(8))
                                .ok_or(ViewReject::Overflow)?;
                            let end = offset.checked_add(8).ok_or(ViewReject::Overflow)?;
                            let word = raw.get(offset..end).ok_or(ViewReject::Layout)?;
                            row_major.push(f64::from_le_bytes(
                                word.try_into().map_err(|_| ViewReject::Layout)?,
                            ));
                        }
                    }
                }
            }
            Matrix::new(r, c, row_major).map_err(|_| Reject::LegacyKernel.into())
        };
        let re = lane(0)?;
        let v = if self.dtype() == DType::C64 {
            Numeric::complex(re, lane(1)?).map_err(|_| ViewReject::Value(Reject::LegacyKernel))?
        } else {
            re.into()
        };
        Ok((v, raw_bytes(self.shape, self.dtype())?))
    }
}

#[cfg(feature = "runtime-mixed-array-experimental")]
fn array_native_owner(d: &Dense, p: Policy) -> VResult<(&[f64], u64)> {
    d.shape.checked_array(p)?;
    if d.dtype != DType::F64 || !d.finite_policy() {
        return Err(Reject::LegacyType.into());
    }
    let q = dense_quote(d.shape, d.dtype, p)?;
    let lanes = d.storage.zero_copy_f64()?;
    let cap = cap_bytes(d)?;
    let logical = d.shape.logical();
    let need = times(logical, 8)?;
    if d.quote != q
        || lanes.len() as u64 != logical
        || cap != need
        || d.storage.len_bytes()? != need
    {
        return Err(ViewReject::Layout);
    }
    Ok((lanes, cap))
}
#[cfg(feature = "runtime-mixed-array-experimental")]
pub(super) fn array_owned_info(d: &Dense, p: Policy) -> VResult<(&[f64], DenseBacking)> {
    let (lanes, capacity) = array_native_owner(d, p)?;
    Ok((
        lanes,
        DenseBacking {
            capacity,
            shape: d.shape,
            backing_shape: d.shape,
            offset: 0,
            strides: canonical_strides(d.shape)?,
        },
    ))
}
#[cfg(feature = "runtime-mixed-array-experimental")]
fn array_injective(shape: Shape, strides: [i64; 8]) -> VResult<()> {
    // Bounded conservative mixed-radix non-overlap proof. Each active axis
    // stride is larger than the previous accumulated absolute span.
    let mut a = [(0u64, 0u64); 8];
    let mut n = 0;
    for (&d, &s) in shape.axes().iter().zip(&strides) {
        if d > 1 {
            let s = s.checked_abs().ok_or(ViewReject::Overflow)? as u64;
            if s == 0 {
                return Err(ViewReject::Layout);
            }
            a[n] = (s, d);
            let mut j = n;
            while j > 0 && a[j].0 < a[j - 1].0 {
                a.swap(j, j - 1);
                j -= 1;
            }
            n += 1;
        }
    }
    let mut span = 0u64;
    for (s, d) in a[..n].iter().copied() {
        if s <= span {
            return Err(ViewReject::Layout);
        }
        span = plus(span, times(d - 1, s)?)?;
    }
    Ok(())
}
#[cfg(feature = "runtime-mixed-array-experimental")]
impl View {
    pub(super) fn array_info(&self, p: Policy) -> VResult<(&[f64], DenseBacking)> {
        // Both logical and physical raw Shape validation precede axes() calls.
        self.shape.checked_array(p)?;
        let (lanes, capacity) = array_native_owner(&self.backing, p)?;
        let info = self.backing_info(p)?;
        if info.capacity != capacity {
            return Err(ViewReject::Layout);
        }
        array_injective(self.shape, self.strides)?;
        Ok((lanes, info))
    }
}

#[cfg(feature = "runtime-mixed-array-experimental")]
pub(super) fn array_span_from_info(lanes: &[f64], info: DenseBacking) -> VResult<&[f64]> {
    // Same canonical singleton-tolerant predicate as canonical_element_span,
    // applied to an already checked native owner and one-plane descriptor.
    let expected = canonical_strides(info.shape)?;
    if info
        .shape
        .axes()
        .iter()
        .enumerate()
        .any(|(i, &d)| d > 1 && info.strides[i] != expected[i])
    {
        return Err(ViewReject::Layout);
    }
    let end = plus(info.offset, info.shape.logical())?;
    if end > info.backing_shape.logical() {
        return Err(ViewReject::Layout);
    }
    lanes
        .get(count(info.offset)?..count(end)?)
        .ok_or(ViewReject::Layout)
}
#[cfg(feature = "runtime-mixed-array-experimental")]
impl View {
    pub(super) fn gather_native_f64(
        &self,
        b: ViewBudget,
        #[cfg(test)] mut note: impl FnMut(bool),
    ) -> VResult<Vec<f64>> {
        dense_quote(self.shape, self.backing.dtype, b.value)?;
        let needed = raw_bytes(self.shape, self.backing.dtype)?;
        let old = cap_bytes(&self.backing)?;
        admit_resident(plus(old, needed)?, b)?;
        let native = self.backing.storage.zero_copy_f64()?;
        let rank = self.shape.axes().len();
        let n = count(self.shape.logical())?;
        let mut values = reserve_dense(n)?;
        if values.capacity() != n || needed != times(self.shape.logical(), 8)? {
            return Err(ViewReject::Layout);
        }
        #[cfg(test)]
        note(true);
        for i in 0..self.shape.logical() {
            let mut j = i;
            let mut coords = [0; 8];
            for (k, &d) in self.shape.axes().iter().enumerate() {
                coords[k] = j % d;
                j /= d;
            }
            let at = count(self.physical(&coords[..rank])?)?;
            values.push(*native.get(at).ok_or(ViewReject::Layout)?);
            #[cfg(test)]
            note(false);
        }
        Ok(values)
    }
}

#[cfg(feature = "runtime-scalable-value-experimental")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NativeIndexAxis {
    pub(crate) start: u64,
    pub(crate) len: u64,
    pub(crate) step: i64,
}
#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativeIndexAxis {
    pub(crate) const EMPTY: Self = Self {
        start: 0,
        len: 0,
        step: 1,
    };
    fn valid(self, n: u64) -> bool {
        if self.len == 0 {
            return self == Self::EMPTY;
        }
        self.step != 0 && self.start < n && self.at(self.len - 1).is_some_and(|i| i < n)
    }
    pub(crate) fn at(self, i: u64) -> Option<u64> {
        if i >= self.len {
            return None;
        }
        let x = i128::from(self.start)
            .checked_add(i128::from(i).checked_mul(i128::from(self.step))?)?;
        u64::try_from(x).ok()
    }
}
#[cfg(feature = "runtime-scalable-value-experimental")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeIndexPlan {
    pub(crate) linear: bool,
    pub(crate) rank: u8,
    pub(crate) axes: [NativeIndexAxis; 8],
}
#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativeIndexPlan {
    pub(crate) fn shape(&self, source: Shape, p: Policy) -> VResult<Shape> {
        let count = usize::from(self.rank);
        if count == 0
            || count > 8
            || self.axes[count..]
                .iter()
                .any(|s| *s != NativeIndexAxis::EMPTY)
        {
            return Err(ViewReject::Slice);
        }
        if self.linear {
            if count != 1 || !self.axes[0].valid(source.logical()) {
                return Err(ViewReject::Slice);
            }
            return Ok(Shape::new(&[self.axes[0].len, 1], p)?);
        }
        if count < 2 || count != source.axes().len() {
            return Err(ViewReject::Slice);
        }
        let mut axes = [0; 8];
        for (i, &n) in source.axes().iter().enumerate() {
            if !self.axes[i].valid(n) {
                return Err(ViewReject::Slice);
            }
            axes[i] = self.axes[i].len;
        }
        Ok(Shape::new(&axes[..count], p)?)
    }
    // None is a valid nonaffine linear selection: actual paid gather.
    pub(crate) fn view(
        &self,
        source: StridedLayout,
        backing: u64,
        p: Policy,
    ) -> VResult<Option<StridedLayout>> {
        source.validate(backing)?;
        let shape = self.shape(source.shape, p)?;
        if shape.logical() == 0 {
            return Ok(Some(source.derive(shape, 0, [0; 8], backing)?));
        }
        if !self.linear {
            let mut out = source;
            for (axis, sel) in self
                .axes
                .iter()
                .copied()
                .enumerate()
                .take(self.rank as usize)
            {
                out = out.slice(axis, sel.start, sel.len, sel.step, p, backing)?;
            }
            return Ok(Some(out));
        }
        let sel = self.axes[0];
        let offset = source.linear_physical(sel.start, backing)?;
        let step = if sel.len == 1 {
            0
        } else {
            let mut progression = None;
            let mut prior = 1i128;
            for (axis, &dim) in source.shape.axes().iter().enumerate() {
                if dim > 1 {
                    let stride = i128::from(source.strides[axis]);
                    if let Some(base) = progression {
                        if i128::from(base).checked_mul(prior) != Some(stride) {
                            return Ok(None);
                        }
                    } else {
                        progression = Some(source.strides[axis]);
                    }
                }
                // Singleton prefix has product1; source.logical() is bounded u64.
                prior = prior
                    .checked_mul(i128::from(dim))
                    .ok_or(ViewReject::Overflow)?;
            }
            let Some(step) = progression.unwrap_or(0).checked_mul(sel.step) else {
                return Ok(None);
            };
            step
        };
        if offset == 0 && sel.len == backing && (step == 1 || sel.len == 1) {
            return Ok(Some(StridedLayout::canonical(shape, backing)?));
        }
        let mut strides = [0; 8];
        strides[0] = step;
        Ok(Some(source.derive(shape, offset, strides, backing)?))
    }
}

#[cfg(feature = "runtime-scalable-value-experimental")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NativeBinaryF64 {
    Add,
    Sub,
    Mul,
    Div,
}
#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativeBinaryF64 {
    pub(crate) fn apply(self, a: f64, b: f64) -> f64 {
        match self {
            Self::Add => a + b,
            Self::Sub => a - b,
            Self::Mul => a * b,
            Self::Div => a / b,
        }
    }
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) fn binary_broadcast_shape(a: Shape, b: Shape, p: Policy) -> VResult<Shape> {
    let rank = a.axes().len().max(b.axes().len());
    let mut axes = [0; 8];
    for (i, out) in axes.iter_mut().enumerate().take(rank) {
        let x = a.axes().get(i).copied().unwrap_or(1);
        let y = b.axes().get(i).copied().unwrap_or(1);
        *out = if x == y || y == 1 {
            x
        } else if x == 1 {
            y
        } else {
            return Err(ViewReject::Broadcast);
        };
    }
    Ok(Shape::new(&axes[..rank], p)?)
}

#[cfg(feature = "runtime-scalable-value-experimental")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NativeAssignMapping {
    Scalar,
    Linear,
    Multi,
}
#[cfg(feature = "runtime-scalable-value-experimental")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeAssignmentPlan {
    pub(crate) selector: NativeIndexPlan,
    pub(crate) mapping: NativeAssignMapping,
    pub(crate) empty: bool,
}
#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativeIndexAxis {
    // Inverse of checked static range. No repeated visits, no source read.
    fn position(self, at: u64) -> Option<u64> {
        if self.len == 0 || self.step == 0 {
            return None;
        }
        let delta = i128::from(at) - i128::from(self.start);
        let step = i128::from(self.step);
        if delta % step != 0 {
            return None;
        }
        let i = u64::try_from(delta / step).ok()?;
        (i < self.len).then_some(i)
    }
}
#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativeIndexPlan {
    pub(crate) fn assignment_mapping(
        &self,
        target: Shape,
        rhs: Shape,
        p: Policy,
    ) -> VResult<Option<(NativeAssignMapping, bool)>> {
        let selected = self.shape(target, p)?;
        let mapping = if rhs.axes().is_empty() || rhs.axes() == [1, 1] {
            NativeAssignMapping::Scalar
        } else if self.linear && rhs.logical() == selected.logical() {
            NativeAssignMapping::Linear
        } else if !self.linear && rhs == selected {
            NativeAssignMapping::Multi
        } else {
            return Ok(None);
        };
        Ok(Some((mapping, selected.logical() == 0)))
    }
}
#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativeAssignmentPlan {
    // Return the selected RHS logical lane, or None for the old target's lane.
    // The static normalized plan and actual shapes were checked before entry.
    pub(crate) fn rhs_index(&self, target: Shape, logical: u64) -> VResult<Option<u64>> {
        if logical >= target.logical() {
            return Err(ViewReject::Slice);
        }
        if self.empty {
            return Ok(None);
        }
        let selected = if self.selector.linear {
            let Some(i) = self.selector.axes[0].position(logical) else {
                return Ok(None);
            };
            i
        } else {
            let mut index = logical;
            let mut selected = 0u64;
            let mut stride = 1u64;
            for (axis, &dim) in target.axes().iter().enumerate() {
                if dim == 0 {
                    return Err(ViewReject::Slice);
                }
                let coord = index % dim;
                index /= dim;
                let sel = self.selector.axes[axis];
                let Some(i) = sel.position(coord) else {
                    return Ok(None);
                };
                selected = selected
                    .checked_add(i.checked_mul(stride).ok_or(ViewReject::Overflow)?)
                    .ok_or(ViewReject::Overflow)?;
                stride = stride.checked_mul(sel.len).ok_or(ViewReject::Overflow)?;
            }
            selected
        };
        Ok(Some(if self.mapping == NativeAssignMapping::Scalar {
            0
        } else {
            selected
        }))
    }
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) fn index_assign_lane_work(target: Shape, rhs: Shape) -> u128 {
    3 * target.axes().len().max(rhs.axes().len()).max(2) as u128 + 4
}

#[cfg(test)]
mod tests {
    use super::*;
    fn budget(n: u64) -> ViewBudget {
        ViewBudget {
            resident: n,
            ..ViewBudget::default()
        }
    }
    fn bytes(words: &[u64]) -> Vec<u8> {
        words.iter().flat_map(|v| v.to_le_bytes()).collect()
    }
    fn fb(x: f64) -> u64 {
        x.to_bits()
    }
    fn dense(axes: &[u64], dtype: DType, words: &[u64], policy: FloatPolicy) -> Dense {
        let p = Policy::default();
        Dense::from_wire(
            Shape::new(axes, p).unwrap(),
            dtype,
            &bytes(words),
            Endian::Little,
            policy,
            p,
        )
        .unwrap()
    }
    fn bits(v: &View, plane: u64) -> Vec<u64> {
        (0..v.shape.logical())
            .map(|i| {
                u64::from_le_bytes(
                    v.linear_word(i, plane)
                        .unwrap()
                        .as_bytes()
                        .try_into()
                        .unwrap(),
                )
            })
            .collect()
    }
    const W: [u64; 12] = [
        0,
        0x8000000000000000,
        1,
        0x7fefffffffffffff,
        0x3ff0000000000000,
        0x4000000000000000,
        0x4008000000000000,
        0x4010000000000000,
        0x4014000000000000,
        0x4018000000000000,
        0x401c000000000000,
        0x4020000000000000,
    ];
    #[test]
    fn value_f1_strided_permute_slice_broadcast_empty() {
        let b = ViewBudget::default();
        let d = dense(&[2, 3, 2], DType::F64, &W, FloatPolicy::Finite);
        let original_ptr = d.storage.zero_copy_f64().unwrap().as_ptr();
        let cap = cap_bytes(&d).unwrap();
        let v = View::from_dense(d, b).unwrap();
        assert_eq!(
            v.backing.storage.zero_copy_f64().unwrap().as_ptr(),
            original_ptr
        );
        assert_eq!(bits(&v, 0), W);
        let p = v.permute(&[1, 0, 2], b).unwrap();
        assert_eq!(p.shape.axes(), &[3, 2, 2]);
        assert_eq!(&p.strides[..3], &[2, 1, 6]);
        assert_eq!(
            bits(&p, 0),
            [0, 2, 4, 1, 3, 5, 6, 8, 10, 7, 9, 11].map(|i| W[i])
        );
        let rev = v.slice(1, 2, 3, -1, b).unwrap();
        assert_eq!((rev.offset, &rev.strides[..3]), (4, &[1, -2, 6][..]));
        assert_eq!(
            bits(&rev, 0),
            [4, 5, 2, 3, 0, 1, 10, 11, 8, 9, 6, 7].map(|i| W[i])
        );
        let narrow = v.slice(0, 1, 1, 1, b).unwrap();
        let broadcast = narrow.broadcast_to(&[4, 3, 2], b).unwrap();
        assert_eq!(
            (broadcast.offset, &broadcast.strides[..3]),
            (1, &[0, 2, 6][..])
        );
        let expected = [
            W[1], W[1], W[1], W[1], W[3], W[3], W[3], W[3], W[5], W[5], W[5], W[5], W[7], W[7],
            W[7], W[7], W[9], W[9], W[9], W[9], W[11], W[11], W[11], W[11],
        ];
        assert_eq!(bits(&broadcast, 0), expected);
        assert!([&p, &rev, &narrow, &broadcast].iter().all(|x| v.shares(x)));
        assert_eq!(v.owners(), 5);
        assert_eq!(
            ownership(&[&v, &p, &rev, &narrow, &broadcast]).unwrap(),
            Ownership {
                distinct_backings: 1,
                capacity_bytes: cap
            }
        );
        println!(
            "VALUE_F1 views owners={} backing_capacity={} distinct_buffers=1; native typed pointer and bit-preserving views",
            v.owners(),
            cap
        );
        let rs = v.reshape(&[3, 4], b).unwrap();
        assert!(rs.shares(&v));
        assert_eq!(bits(&rs, 0), W);
        assert_eq!(p.reshape(&[6, 2], b).unwrap_err(), ViewReject::Reshape);
        assert_eq!(v.reshape(&[11, 1], b).unwrap_err(), ViewReject::Reshape);
        assert_eq!(
            v.permute(&[1, 1, 0], b).unwrap_err(),
            ViewReject::Permutation
        );
        assert_eq!(
            v.permute(&[0, 1, 3], b).unwrap_err(),
            ViewReject::Permutation
        );
        assert_eq!(v.transpose(b).unwrap_err(), ViewReject::Permutation);
        assert_eq!(v.slice(1, 0, 2, -1, b).unwrap_err(), ViewReject::Slice);
        assert_eq!(v.slice(0, 0, 0, 0, b).unwrap_err(), ViewReject::Slice);
        assert_eq!(
            v.slice(1, 0, 1, i64::MAX, b).unwrap_err(),
            ViewReject::Overflow
        );
        assert_eq!(
            v.broadcast_to(&[3, 3, 2], b).unwrap_err(),
            ViewReject::Broadcast
        );
        assert_eq!(v.word(&[0, 0], 0), Err(ViewReject::Value(Reject::Index)));
        assert_eq!(v.word(&[2, 0, 0], 0), Err(ViewReject::Value(Reject::Index)));
        assert_eq!(v.word(&[0, 0, 0], 1), Err(ViewReject::Value(Reject::Index)));
        assert_eq!(
            extent(u64::MAX, v.shape, v.strides, 12),
            Err(ViewReject::Layout)
        );
        let mut bad = v.strides;
        bad[0] = -1;
        assert_eq!(extent(0, v.shape, bad, 12), Err(ViewReject::Layout));
        let empty = v.slice(1, 3, 0, -1, b).unwrap();
        assert_eq!(
            (empty.shape.logical(), empty.offset, empty.strides),
            (0, 0, [0; 8])
        );
        assert_eq!(
            empty.word(&[0, 0, 0], 0),
            Err(ViewReject::Value(Reject::Index))
        );
        assert_eq!(empty.reshape(&[0, 1], b).unwrap().shape.axes(), &[0, 1]);
        assert_eq!(
            empty.broadcast_to(&[2, 1, 2], b).unwrap_err(),
            ViewReject::Broadcast
        );
        let e = View::from_dense(dense(&[0, 3], DType::F64, &[], FloatPolicy::Finite), b).unwrap();
        assert_eq!(e.transpose(b).unwrap().shape.axes(), &[3, 0]);
        let n = View::from_dense(
            dense(
                &[1, 3],
                DType::F64,
                &[W[1], W[2], W[3]],
                FloatPolicy::Finite,
            ),
            b,
        )
        .unwrap();
        assert_eq!(n.broadcast_to(&[0, 3], b).unwrap().shape.logical(), 0);
        let scalar =
            View::from_dense(dense(&[], DType::U64, &[u64::MAX], FloatPolicy::Finite), b).unwrap();
        assert_eq!(
            scalar.word(&[], 0).unwrap().as_bytes(),
            &u64::MAX.to_le_bytes()
        );
        assert_eq!(
            scalar
                .reshape(&[1, 1], b)
                .unwrap()
                .word(&[0, 0], 0)
                .unwrap()
                .as_bytes(),
            &u64::MAX.to_le_bytes()
        );
    }
    #[test]
    fn value_f1_complex_typed_plane_materialization() {
        let b = ViewBudget::default();
        let words = [
            fb(1.),
            fb(4.),
            fb(-0.),
            fb(5.),
            fb(3.),
            fb(6.),
            fb(-0.),
            fb(6.),
            fb(2.),
            fb(-0.),
            fb(3.),
            fb(1.),
        ];
        let v =
            View::from_dense(dense(&[2, 3], DType::C64, &words, FloatPolicy::Finite), b).unwrap();
        let tr = v.transpose(b).unwrap();
        assert_eq!(
            bits(&tr, 1),
            [words[6], words[8], words[10], words[7], words[9], words[11]]
        );
        let c = v.slice(1, 1, 1, 1, b).unwrap();
        assert_eq!(bits(&c, 0), [fb(-0.), fb(5.)]);
        assert_eq!(bits(&c, 1), [fb(2.), fb(-0.)]);
        let old = cap_bytes(&v.backing).unwrap();
        assert_eq!(
            c.materialize(budget(old + 31)).unwrap_err(),
            ViewReject::ResidentLimit
        );
        let (d, r) = c.materialize(budget(old + 32)).unwrap();
        assert_eq!(d.backing.raw(), bytes(&[fb(-0.), fb(5.), fb(2.), fb(-0.)]));
        assert!(!d.shares(&v));
        assert_eq!(
            (
                r.source_capacity,
                r.destination_capacity,
                r.simultaneous_capacity,
                r.copied_bytes,
                r.written_bytes,
                r.backing_objects_created,
                r.numeric_buffers_created
            ),
            (old, 32, old + 32, 32, 0, 1, 1)
        );
        assert_eq!(
            ownership(&[&v, &tr, &c, &d]).unwrap().capacity_bytes,
            old + 32
        );
        let u = View::from_dense(
            dense(
                &[1, 2],
                DType::U64,
                &[(1u64 << 53) + 1, u64::MAX],
                FloatPolicy::Finite,
            ),
            b,
        )
        .unwrap();
        let (u2, _) = u.transpose(b).unwrap().materialize(b).unwrap();
        assert_eq!(bits(&u2, 0), [(1u64 << 53) + 1, u64::MAX]);
        let nan = 0x7ff8000000000042_u64;
        let i = View::from_dense(
            dense(&[2], DType::F64, &[nan, fb(-0.)], FloatPolicy::InertBits),
            b,
        )
        .unwrap();
        let (j, _) = i.slice(0, 1, 2, -1, b).unwrap().materialize(b).unwrap();
        assert_eq!(bits(&j, 0), [fb(-0.), nan]);
        assert_eq!(j.backing.float_policy, FloatPolicy::InertBits);
        println!("VALUE_F1 complex materialize={r:?}; U64 and inert NaN raw bits exact");
    }
    #[test]
    fn value_f1_cow_shared_small_and_zero_stride_transaction() {
        let b = ViewBudget::default();
        let words = [fb(1.), fb(4.), fb(-0.), fb(5.), fb(3.), fb(6.)];
        let base =
            View::from_dense(dense(&[2, 3], DType::F64, &words, FloatPolicy::Finite), b).unwrap();
        let old = cap_bytes(&base.backing).unwrap();
        let mut alias = base.clone();
        assert_eq!(base.owners(), 2);
        assert_eq!(
            alias.write_word(&[0, 1], 0, &fb(7.).to_le_bytes(), budget(old + 47)),
            Err(ViewReject::ResidentLimit)
        );
        assert!(alias.shares(&base));
        assert_eq!(bits(&alias, 0), words);
        assert_eq!(base.owners(), 2);
        assert_eq!(
            alias.write_word(&[0, 1], 0, &f64::NAN.to_le_bytes(), b),
            Err(ViewReject::Value(Reject::NonFinite))
        );
        assert_eq!(
            alias.write_word(&[0, 1], 0, &[1], b),
            Err(ViewReject::Value(Reject::Length))
        );
        let r = alias
            .write_word(&[0, 1], 0, &fb(7.).to_le_bytes(), budget(old + 48))
            .unwrap();
        assert_eq!(bits(&base, 0), words);
        assert_eq!(
            bits(&alias, 0),
            [words[0], words[1], fb(7.), words[3], words[4], words[5]]
        );
        assert!(!alias.shares(&base));
        assert_eq!((alias.owners(), base.owners()), (1, 1));
        assert_eq!(
            (
                r.copied_bytes,
                r.written_bytes,
                r.backing_objects_created,
                r.numeric_buffers_created,
                r.destination_capacity,
                r.simultaneous_capacity,
                r.source_owners_before
            ),
            (48, 8, 1, 1, 48, old + 48, 2)
        );
        assert_eq!(
            ownership(&[&base, &alias]).unwrap().capacity_bytes,
            old + 48
        );
        let ptr = alias.backing.storage.zero_copy_f64().unwrap().as_ptr();
        let r2 = alias
            .write_word(&[0, 0], 0, &fb(-0.).to_le_bytes(), budget(48))
            .unwrap();
        assert_eq!(ptr, alias.backing.storage.zero_copy_f64().unwrap().as_ptr());
        assert_eq!(
            (
                r2.copied_bytes,
                r2.written_bytes,
                r2.backing_objects_created,
                r2.numeric_buffers_created,
                r2.simultaneous_capacity
            ),
            (0, 8, 0, 0, 48)
        );
        assert_eq!(bits(&alias, 0)[0], fb(-0.));
        let mut small = base.slice(1, 1, 1, 1, b).unwrap();
        assert_eq!(
            small.write_word(&[0, 0], 0, &fb(11.).to_le_bytes(), budget(old + 15)),
            Err(ViewReject::ResidentLimit)
        );
        assert!(small.shares(&base));
        let r3 = small
            .write_word(&[0, 0], 0, &fb(11.).to_le_bytes(), budget(old + 16))
            .unwrap();
        assert_eq!(bits(&small, 0), [fb(11.), fb(5.)]);
        assert_eq!(bits(&base, 0), words);
        assert_eq!(
            (
                r3.copied_bytes,
                r3.destination_capacity,
                r3.simultaneous_capacity
            ),
            (16, 16, old + 16)
        );
        let v =
            View::from_dense(dense(&[2, 3, 2], DType::F64, &W, FloatPolicy::Finite), b).unwrap();
        let thin = v.slice(0, 1, 1, 1, b).unwrap();
        let mut expanded = thin.broadcast_to(&[4, 3, 2], b).unwrap();
        let before = bits(&expanded, 0);
        let old3 = cap_bytes(&v.backing).unwrap();
        assert_eq!(
            expanded.write_word(&[2, 1, 1], 0, &fb(13.).to_le_bytes(), budget(old3 + 191)),
            Err(ViewReject::ResidentLimit)
        );
        assert!(expanded.shares(&thin));
        assert_eq!(bits(&expanded, 0), before);
        let r4 = expanded
            .write_word(&[2, 1, 1], 0, &fb(13.).to_le_bytes(), budget(old3 + 192))
            .unwrap();
        let mut expected = before;
        expected[18] = fb(13.);
        assert_eq!(bits(&expanded, 0), expected);
        assert_eq!(bits(&v, 0), W);
        assert_eq!(
            (
                r4.copied_bytes,
                r4.destination_capacity,
                r4.simultaneous_capacity
            ),
            (192, 192, old3 + 192)
        );
        let p = Policy::default();
        let mut boolean = View::from_dense(
            Dense::from_wire(
                Shape::new(&[2], p).unwrap(),
                DType::Logical,
                &[0, 1],
                Endian::Little,
                FloatPolicy::Finite,
                p,
            )
            .unwrap(),
            b,
        )
        .unwrap();
        assert_eq!(
            boolean.write_word(&[0], 0, &[2], b),
            Err(ViewReject::Value(Reject::LogicalEncoding))
        );
        assert_eq!(boolean.word(&[0], 0).unwrap().as_bytes(), &[0]);
        println!(
            "VALUE_F1 cow shared={r:?}; unique={r2:?}; small={r3:?}; broadcast={r4:?}; refusal leaves owners unchanged"
        );
    }

    #[test]
    fn value_f1_shared_value_spans_and_legacy_adapter() {
        let b = ViewBudget::default();
        let p = b.value;
        let words = [fb(1.), fb(4.), fb(-0.), fb(5.), fb(3.), fb(6.)];
        let shared = Arc::new(dense(&[2, 3], DType::F64, &words, FloatPolicy::Finite));
        let cap = cap_bytes(&shared).unwrap();
        assert_eq!(cap, 48);
        let v = View::from_shared(Arc::clone(&shared), budget(cap)).unwrap();
        assert!(Arc::ptr_eq(&shared, &v.backing));
        assert_eq!(Arc::strong_count(&shared), 2);
        assert_eq!(
            View::from_shared(Arc::clone(&shared), budget(cap - 1)).unwrap_err(),
            ViewReject::ResidentLimit
        );
        assert_eq!(Arc::strong_count(&shared), 2);
        assert_eq!(v.canonical_bytes(b).unwrap(), bytes(&words));
        let c = v.column2(1, b).unwrap();
        assert_eq!(
            c.canonical_plane_bytes(0, b).unwrap(),
            bytes(&[fb(-0.), fb(5.)])
        );
        assert_eq!(c.canonical_bytes(b).unwrap(), bytes(&[fb(-0.), fb(5.)]));
        let tr = v.transpose(b).unwrap();
        assert_eq!(tr.canonical_bytes(b), Err(ViewReject::Layout));
        let rev = v.slice(0, 1, 2, -1, b).unwrap();
        assert_eq!(rev.canonical_plane_bytes(0, b), Err(ViewReject::Layout));
        let broadcast = v
            .slice(0, 0, 1, 1, b)
            .unwrap()
            .broadcast_to(&[2, 3], b)
            .unwrap();
        assert_eq!(broadcast.canonical_bytes(b), Err(ViewReject::Layout));
        assert_eq!(
            v.canonical_plane_bytes(1, b),
            Err(ViewReject::Value(Reject::Index))
        );
        let source = Value::Dense(Arc::clone(&shared));
        let view = source.view_column(1, p, cap).unwrap();
        let flat = view.view_flatten(p, cap).unwrap();
        assert!(source.shares_dense_backing(&view) && view.shares_dense_backing(&flat));
        let info = flat.dense_backing_info(p).unwrap();
        assert_eq!(
            (
                info.capacity,
                info.shape.axes(),
                info.backing_shape.axes(),
                info.offset,
                &info.strides[..2]
            ),
            (48, &[2, 1][..], &[2, 3][..], 2, &[1, 2][..])
        );
        assert_eq!(
            flat.dense_word(&[0, 0], 0).unwrap().as_bytes(),
            &fb(-0.).to_le_bytes()
        );
        assert_eq!(
            flat.view_to_numeric_checked(p, cap - 1).unwrap_err(),
            ViewReject::ResidentLimit
        );
        let (n, copied) = flat.view_to_numeric_checked(p, cap).unwrap();
        assert_eq!(n.dims(), (2, 1));
        assert_eq!(
            n.real()
                .values()
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            [fb(-0.), fb(5.)]
        );
        assert_eq!(copied, 16);
        assert_eq!(
            flat.to_numeric(p).unwrap().real().values()[0].to_bits(),
            fb(-0.)
        );
        let (n0, copy0) = source.view_to_numeric_checked(p, cap).unwrap();
        assert_eq!(
            n0.real()
                .values()
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            [fb(1.), fb(-0.), fb(3.), fb(4.), fb(5.), fb(6.)]
        );
        assert_eq!(copy0, 48);
        let cp = [
            fb(1.),
            fb(4.),
            fb(-0.),
            fb(5.),
            fb(3.),
            fb(6.),
            fb(-0.),
            fb(6.),
            fb(2.),
            fb(-0.),
            fb(3.),
            fb(1.),
        ];
        let complex =
            View::from_dense(dense(&[2, 3], DType::C64, &cp, FloatPolicy::Finite), b).unwrap();
        assert_eq!(complex.canonical_bytes(b).unwrap(), bytes(&cp));
        let small = complex.column2(1, b).unwrap();
        assert_eq!(
            small.canonical_plane_bytes(0, b).unwrap(),
            bytes(&[fb(-0.), fb(5.)])
        );
        assert_eq!(
            small.canonical_plane_bytes(1, b).unwrap(),
            bytes(&[fb(2.), fb(-0.)])
        );
        assert_eq!(small.canonical_bytes(b), Err(ViewReject::Layout));
        let (nc, cc) = small.to_numeric_checked(p, 96).unwrap();
        assert_eq!(cc, 32);
        assert_eq!(nc.real().values()[0].to_bits(), fb(-0.));
        assert_eq!(nc.imaginary().unwrap().values()[1].to_bits(), fb(-0.));
        println!(
            "VALUE_F1 shared API full backing={} small logical copied={} full adapter copied={} complex partial copied={}; no false composite byte span",
            info.capacity, copied, copy0, cc
        );
    }

    #[test]
    fn value_r4_borrow_refuses_strided_and_nonfinite_policy() {
        let b = ViewBudget::default();
        let p = b.value;
        let v = View::from_dense(
            dense(
                &[2, 3],
                DType::F64,
                &[fb(1.), fb(4.), fb(-0.), fb(5.), fb(3.), fb(6.)],
                FloatPolicy::Finite,
            ),
            b,
        )
        .unwrap();
        let t = Value::DenseView(v.transpose(b).unwrap());
        assert_eq!(t.dense_canonical_f64(p, 48), Err(ViewReject::Layout));
        let reverse = Value::DenseView(v.slice(0, 1, 2, -1, b).unwrap());
        assert_eq!(reverse.dense_canonical_f64(p, 48), Err(ViewReject::Layout));
        let broadcast = Value::DenseView(
            v.slice(0, 0, 1, 1, b)
                .unwrap()
                .broadcast_to(&[2, 3], b)
                .unwrap(),
        );
        assert_eq!(
            broadcast.dense_canonical_f64(p, 48),
            Err(ViewReject::Layout)
        );
        let inert = Value::DenseView(
            View::from_dense(
                dense(
                    &[2, 1],
                    DType::F64,
                    &[fb(1.), fb(2.)],
                    FloatPolicy::InertBits,
                ),
                b,
            )
            .unwrap(),
        );
        assert_eq!(
            inert.dense_canonical_f64(p, 16),
            Err(ViewReject::Value(Reject::LegacyType))
        );
    }
}
