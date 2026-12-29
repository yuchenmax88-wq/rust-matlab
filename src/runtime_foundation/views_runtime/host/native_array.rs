//! Resource-backed native F64 array views over the existing Dense/Shape
//! storage. All view metadata is fixed-size by value; no numerical copy or
//! heap allocation takes place on a view transformation.
#![allow(clippy::result_large_err)] // fixed native diagnostics, static role proof
use super::*;
use crate::resource_context_v1::ledger_v1::{
    JobBudgetV1, NATIVE_ARRAY_MATERIALIZE_METADATA_ROLE_BYTES_V1, NativeArrayMaterializeErrorV1,
    NativeArrayMaterializeReceiptV1, PinnedF64V1, ResourceLedgerErrorV1, ResourceOwnerIdV1,
    TrackedF64V1,
};
use crate::value_foundation::{
    Reject,
    views::{StridedLayout, ViewReject},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeArrayLayoutCodeV1 {
    Rank,
    ShapeOverflow,
    Layout,
    Overflow,
    Slice,
    Permutation,
    Broadcast,
    Reshape,
    Index,
    Length,
    Unpinned,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeArrayErrorV1 {
    Layout(NativeArrayLayoutCodeV1),
    Ledger(ResourceLedgerErrorV1),
    Materialize(NativeArrayMaterializeErrorV1),
}
impl fmt::Display for NativeArrayErrorV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "native array: {self:?}")
    }
}
impl std::error::Error for NativeArrayErrorV1 {}
type AResult<T> = Result<T, NativeArrayErrorV1>;
use NativeArrayLayoutCodeV1 as C;
fn layout_error(c: C) -> NativeArrayErrorV1 {
    NativeArrayErrorV1::Layout(c)
}
fn shape_error(e: Reject) -> NativeArrayErrorV1 {
    layout_error(match e {
        Reject::Rank => C::Rank,
        Reject::ShapeOverflow => C::ShapeOverflow,
        Reject::Index => C::Index,
        Reject::Length => C::Length,
        _ => C::Layout,
    })
}
fn view_error(e: ViewReject) -> NativeArrayErrorV1 {
    match e {
        ViewReject::Value(r) => shape_error(r),
        ViewReject::Layout | ViewReject::ResidentLimit => layout_error(C::Layout),
        ViewReject::Overflow => layout_error(C::Overflow),
        ViewReject::Slice => layout_error(C::Slice),
        ViewReject::Permutation => layout_error(C::Permutation),
        ViewReject::Broadcast => layout_error(C::Broadcast),
        ViewReject::Reshape => layout_error(C::Reshape),
    }
}
const UNBOUNDED: Policy = Policy {
    max_axis: u64::MAX,
    max_logical: u64::MAX,
    max_dense: u64::MAX,
    max_nnz: u64::MAX,
    max_payload: u64::MAX,
    max_validation: u64::MAX,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeArrayDescriptorV1 {
    pub rank: u8,
    pub axes: [u64; 8],
    pub strides: [i64; 8],
    pub offset: u64,
    pub logical_elements: u64,
    pub owner: ResourceOwnerIdV1,
    pub backing_bytes: u64,
}
fn descriptor(
    l: StridedLayout,
    owner: ResourceOwnerIdV1,
    backing_bytes: u64,
) -> NativeArrayDescriptorV1 {
    let mut axes = [0; 8];
    let rank = l.shape.axes().len();
    axes[..rank].copy_from_slice(l.shape.axes());
    NativeArrayDescriptorV1 {
        rank: rank as u8,
        axes,
        strides: l.strides,
        offset: l.offset,
        logical_elements: l.shape.logical(),
        owner,
        backing_bytes,
    }
}
#[derive(Clone)]
pub struct NativeArrayHandleV1 {
    backing: Dense,
    layout: StridedLayout,
}
pub struct PinnedNativeArrayV1<'j> {
    layout: StridedLayout,
    pin: PinnedF64V1<'j>,
}
impl fmt::Debug for NativeArrayHandleV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NativeArrayHandleV1")
            .field("descriptor", &self.descriptor())
            .finish()
    }
}
impl fmt::Debug for PinnedNativeArrayV1<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PinnedNativeArrayV1")
            .field("descriptor", &self.descriptor())
            .finish()
    }
}
impl NativeArrayHandleV1 {
    pub fn from_pinned(axes: &[u64], pin: &PinnedF64V1<'_>) -> AResult<Self> {
        let shape = Shape::new(axes, UNBOUNDED).map_err(shape_error)?;
        if shape.logical() != pin.len() {
            return Err(layout_error(C::Length));
        }
        let layout = StridedLayout::canonical(shape, pin.len()).map_err(view_error)?;
        Ok(Self {
            backing: Dense::from_proven_tracked_f64(shape, pin.share()),
            layout,
        })
    }
    pub(in crate::runtime_foundation) fn from_value(value: &Value) -> AResult<Self> {
        let (backing, layout) = value
            .native_parts()
            .ok_or_else(|| layout_error(C::Layout))?;
        Ok(Self {
            backing: (**backing).clone(),
            layout,
        })
    }
    pub(in crate::runtime_foundation) fn canonical_pin<'j>(
        &self,
        job: &'j JobBudgetV1,
        cancel: &AtomicBool,
    ) -> AResult<PinnedF64V1<'j>> {
        let shape = self.layout.shape;
        if shape.logical() != self.owner().len()
            || self.layout
                != StridedLayout::canonical(shape, self.owner().len()).map_err(view_error)?
        {
            return Err(layout_error(C::Layout));
        }
        job.pin_f64(self.owner(), cancel)
            .map_err(NativeArrayErrorV1::Ledger)
    }
    pub(in crate::runtime_foundation) fn into_canonical_value(self) -> AResult<Value> {
        let shape = self.layout.shape;
        if shape.logical() != self.owner().len()
            || self.layout
                != StridedLayout::canonical(shape, self.owner().len()).map_err(view_error)?
        {
            return Err(layout_error(C::Layout));
        }
        Ok(Value::dense(Dense::from_proven_tracked_f64(
            shape,
            self.owner().clone(),
        )))
    }
    pub(super) fn from_dense(backing: &Dense) -> Self {
        let owner = backing
            .tracked_f64_owner()
            .expect("native dense bridge owner");
        let layout = StridedLayout::canonical(backing.shape(), owner.len())
            .expect("existing canonical native proof");
        Self {
            backing: backing.clone(),
            layout,
        }
    }
    /// Borrow the same native owner in the existing rank-two typed host.
    /// A noncanonical or partial view must be explicitly materialized first.
    pub fn as_dense(&self) -> AResult<super::native_dense_v1::NativeDenseHandleV1> {
        let shape = self.layout.shape;
        if shape.axes().len() != 2
            || shape.logical() == 0
            || shape.logical() != self.owner().len()
            || self.layout
                != StridedLayout::canonical(shape, self.owner().len()).map_err(view_error)?
        {
            return Err(layout_error(C::Layout));
        }
        Ok(
            super::native_dense_v1::NativeDenseHandleV1::from_native_array_dense(
                Dense::from_proven_tracked_f64(shape, self.owner().clone()),
            ),
        )
    }
    fn owner(&self) -> &TrackedF64V1 {
        self.backing
            .tracked_f64_owner()
            .expect("native array genuine tracked owner")
    }
    pub fn descriptor(&self) -> NativeArrayDescriptorV1 {
        descriptor(
            self.layout,
            self.owner().owner_id(),
            self.owner().capacity_bytes(),
        )
    }
    pub fn same_backing(&self, other: &Self) -> bool {
        self.owner().same_owner(other.owner())
    }
    fn derive(&self, l: StridedLayout) -> Self {
        Self {
            backing: self.backing.clone(),
            layout: l,
        }
    }
    pub fn permute(&self, order: &[usize]) -> AResult<Self> {
        Ok(self.derive(
            self.layout
                .permute(order, UNBOUNDED, self.owner().len())
                .map_err(view_error)?,
        ))
    }
    pub fn slice(&self, axis: usize, start: u64, len: u64, step: i64) -> AResult<Self> {
        Ok(self.derive(
            self.layout
                .slice(axis, start, len, step, UNBOUNDED, self.owner().len())
                .map_err(view_error)?,
        ))
    }
    pub fn broadcast_to(&self, axes: &[u64]) -> AResult<Self> {
        Ok(self.derive(
            self.layout
                .broadcast_to(axes, UNBOUNDED, self.owner().len())
                .map_err(view_error)?,
        ))
    }
    pub fn reshape(&self, axes: &[u64]) -> AResult<Self> {
        Ok(self.derive(
            self.layout
                .reshape(axes, UNBOUNDED, self.owner().len())
                .map_err(view_error)?,
        ))
    }
    /// Explicit refusal: unpinned immutable handles cannot access numeric data.
    pub fn word_at(&self, _coords: &[u64]) -> AResult<u64> {
        Err(layout_error(C::Unpinned))
    }
    pub fn pin<'j>(
        &self,
        job: &'j JobBudgetV1,
        cancel: &AtomicBool,
    ) -> AResult<PinnedNativeArrayV1<'j>> {
        let pin = job
            .pin_f64(self.owner(), cancel)
            .map_err(NativeArrayErrorV1::Ledger)?;
        Ok(PinnedNativeArrayV1 {
            layout: self.layout,
            pin,
        })
    }
    pub(in crate::runtime_foundation) fn assign_index(
        &self,
        other: &Self,
        plan: &crate::value_foundation::views::NativeAssignmentPlan,
        expected: Shape,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
    ) -> Result<Value, super::native_dense_v1::NativeDenseErrorV1> {
        use super::native_dense_v1::NativeDenseErrorV1 as E;
        let matching = plan
            .selector
            .assignment_mapping(self.layout.shape, other.layout.shape, UNBOUNDED)
            .map_err(|_| E::Invariant)?;
        if expected != self.layout.shape || plan.empty || matching != Some((plan.mapping, false)) {
            return Err(E::Invariant);
        }
        let a = job.pin_f64(self.owner(), cancel).map_err(E::Ledger)?;
        let b = job.pin_f64(other.owner(), cancel).map_err(E::Ledger)?;
        let (out, _) = job
            .assign_indexed_f64(&a, self.layout, &b, other.layout, plan, cancel)
            .map_err(E::Arithmetic)?;
        Ok(Value::dense(Dense::from_proven_tracked_f64(
            expected,
            out.share(),
        )))
    }
    pub(in crate::runtime_foundation) fn read_dynamic_index_selector(
        &self,
        slot: u8,
        register: usize,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
    ) -> Result<u64, super::native_dense_v1::NativeDenseErrorV1> {
        use super::native_dense_v1::NativeDenseErrorV1 as E;
        if self.layout.shape.logical() != 1 {
            return Err(E::Invariant);
        }
        let pin = job.pin_f64(self.owner(), cancel).map_err(E::Ledger)?;
        job.read_dynamic_index_selector_f64(&pin, self.layout, slot, register, cancel)
            .map_err(E::Arithmetic)
    }
    pub(in crate::runtime_foundation) fn gather_dynamic_index(
        &self,
        source_logical: u64,
        linear: bool,
        expected: Shape,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
    ) -> Result<Value, super::native_dense_v1::NativeDenseErrorV1> {
        use super::native_dense_v1::NativeDenseErrorV1 as E;
        if expected.logical() != 1 || source_logical >= self.layout.shape.logical() {
            return Err(E::Invariant);
        }
        let pin = job.pin_f64(self.owner(), cancel).map_err(E::Ledger)?;
        let (out, _) = job
            .gather_dynamic_index_f64(&pin, self.layout, source_logical, linear, cancel)
            .map_err(E::Arithmetic)?;
        Ok(Value::dense(Dense::from_proven_tracked_f64(
            expected,
            out.share(),
        )))
    }
    pub(in crate::runtime_foundation) fn gather_index(
        &self,
        plan: &crate::value_foundation::views::NativeIndexPlan,
        expected: Shape,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
    ) -> Result<Value, super::native_dense_v1::NativeDenseErrorV1> {
        use super::native_dense_v1::NativeDenseErrorV1 as E;
        let shape = plan
            .shape(self.layout.shape, UNBOUNDED)
            .map_err(|_| E::Invariant)?;
        if shape != expected {
            return Err(E::Invariant);
        }
        let pin = job.pin_f64(self.owner(), cancel).map_err(E::Ledger)?;
        let (out, _) = job
            .gather_index_f64(&pin, self.layout, plan, cancel)
            .map_err(E::Arithmetic)?;
        Ok(Value::dense(Dense::from_proven_tracked_f64(
            shape,
            out.share(),
        )))
    }
    pub(in crate::runtime_foundation) fn binary(
        &self,
        other: &Self,
        kind: crate::value_foundation::views::NativeBinaryF64,
        expected: Shape,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
    ) -> Result<Value, super::native_dense_v1::NativeDenseErrorV1> {
        use super::native_dense_v1::NativeDenseErrorV1 as E;
        let shape = crate::value_foundation::views::binary_broadcast_shape(
            self.layout.shape,
            other.layout.shape,
            UNBOUNDED,
        )
        .map_err(|_| E::Invariant)?;
        if shape != expected {
            return Err(E::Invariant);
        }
        let a = job.pin_f64(self.owner(), cancel).map_err(E::Ledger)?;
        let b = job.pin_f64(other.owner(), cancel).map_err(E::Ledger)?;
        let (out, _) = job
            .binary_strided_f64(&a, self.layout, &b, other.layout, kind, cancel)
            .map_err(E::Arithmetic)?;
        Ok(Value::dense(Dense::from_proven_tracked_f64(
            shape,
            out.share(),
        )))
    }
    pub fn materialize(
        &self,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
    ) -> AResult<(Self, NativeArrayMaterializeReceiptV1)> {
        self.pin(job, cancel)?.materialize(job, cancel)
    }
}
impl PinnedNativeArrayV1<'_> {
    pub(in crate::runtime_foundation) fn presentation_word(
        &self,
        logical: u64,
        canonical: bool,
    ) -> AResult<u64> {
        // Canonical is computed once from the actual tracked layout/backing.
        let physical = if canonical {
            logical
        } else {
            self.layout
                .linear_physical(logical, self.pin.len())
                .map_err(view_error)?
        };
        self.pin
            .presentation_word(logical, physical)
            .ok_or_else(|| layout_error(C::Layout))
    }

    pub fn descriptor(&self) -> NativeArrayDescriptorV1 {
        descriptor(self.layout, self.pin.owner_id(), self.pin.capacity_bytes())
    }
    /// O(rank) single-word borrowed read through a genuine live pin. No bulk
    /// materialization, copying, or allocation; like PinnedF64::as_slice.
    pub fn word_at(&self, coords: &[u64]) -> AResult<u64> {
        let offset = self
            .layout
            .physical(coords, self.pin.len())
            .map_err(view_error)?;
        self.pin
            .as_slice()
            .get(offset as usize)
            .map(|x| x.to_bits())
            .ok_or_else(|| layout_error(C::Layout))
    }
    pub fn materialize(
        &self,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
    ) -> AResult<(NativeArrayHandleV1, NativeArrayMaterializeReceiptV1)> {
        let (output, receipt) = job
            .materialize_strided_f64(&self.pin, self.layout, cancel)
            .map_err(NativeArrayErrorV1::Materialize)?;
        let shape = self.layout.shape;
        // The successfully committed contiguous output's actual byte length is
        // addressable and equals the shape product. Thus canonical strides fit;
        // this is not a second fallible numeric validation after publication.
        let layout = StridedLayout::canonical(shape, output.len())
            .expect("committed canonical materialization proof");
        Ok((
            NativeArrayHandleV1 {
                backing: Dense::from_proven_tracked_f64(shape, output.share()),
                layout,
            },
            receipt,
        ))
    }
}
pub const NATIVE_ARRAY_HOST_METADATA_ROLE_BYTES_V1: usize =
    NATIVE_ARRAY_MATERIALIZE_METADATA_ROLE_BYTES_V1
        + 3 * size_of::<NativeArrayHandleV1>()
        + 2 * size_of::<PinnedNativeArrayV1<'static>>()
        + 2 * size_of::<NativeArrayErrorV1>()
        + size_of::<NativeArrayDescriptorV1>()
        + size_of::<NativeArrayMaterializeReceiptV1>()
        + size_of::<[usize; 16]>();
const _: () = assert!(NATIVE_ARRAY_HOST_METADATA_ROLE_BYTES_V1 <= 8192);

pub(in crate::runtime_foundation) const NATIVE_BINARY_HOST_ROLE: usize =
    crate::resource_context_v1::ledger_v1::F64_BINARY_ROLE_BYTES_V1
        + 2 * size_of::<NativeArrayHandleV1>()
        + 2 * size_of::<StridedLayout>()
        + size_of::<Shape>();

pub(in crate::runtime_foundation) const NATIVE_INDEX_HOST_ROLE: usize =
    crate::resource_context_v1::ledger_v1::F64_INDEX_ROLE_BYTES_V1
        + 2 * size_of::<NativeArrayHandleV1>()
        + size_of::<StridedLayout>()
        + size_of::<Shape>();

// Actual selected-read pin/layout role, conservatively using the existing
// export pin ledger shell (which also prices a disk lease we do not use).
pub(in crate::runtime_foundation) const NATIVE_LOGICAL_PRESENT_HOST_ROLE: usize =
    crate::resource_context_v1::ledger_v1::F64_EXPORT_PIN_LEDGER_ROLE_BYTES_V1
        + size_of::<NativeArrayHandleV1>()
        + size_of::<PinnedNativeArrayV1<'static>>()
        + size_of::<StridedLayout>()
        + size_of::<[u64; 8]>();

pub(in crate::runtime_foundation) const NATIVE_INDEX_ASSIGN_HOST_ROLE: usize =
    crate::resource_context_v1::ledger_v1::F64_INDEX_ASSIGN_ROLE_BYTES_V1
        + 2 * size_of::<NativeArrayHandleV1>()
        + 2 * size_of::<StridedLayout>()
        + size_of::<Shape>();

// Selector and gather host frames do not overlap. The actual shared
// VM-local descriptors and selector-loop state are accounted at their caller.
pub(in crate::runtime_foundation) const NATIVE_DYNAMIC_INDEX_SELECTOR_HOST_ROLE: usize =
    crate::resource_context_v1::ledger_v1::F64_DYNAMIC_SELECTOR_ROLE_BYTES_V1
        + size_of::<NativeArrayHandleV1>()
        + size_of::<PinnedF64V1<'static>>()
        + size_of::<&NativeArrayHandleV1>()
        + size_of::<&JobBudgetV1>()
        + size_of::<&AtomicBool>()
        + size_of::<(u8, usize)>();
pub(in crate::runtime_foundation) const NATIVE_DYNAMIC_INDEX_GATHER_HOST_ROLE: usize =
    NATIVE_INDEX_HOST_ROLE
        + size_of::<PinnedF64V1<'static>>()
        + size_of::<&NativeArrayHandleV1>()
        + size_of::<&JobBudgetV1>()
        + size_of::<&AtomicBool>()
        + size_of::<(u64, bool, Shape)>();
