//! First resource-context-backed finite F64 Dense value in the typed host.
//! Shape metadata reuses the existing Dense/Shape model. The native owner
//! remains in the shared resource ledger; there is no shadow legacy Vec,
//! public unpinned read, or second numerical interpreter.
#![allow(clippy::result_large_err)] // exact allocation-free native errors
use super::*;
use crate::resource_context_v1::ledger_v1::{
    ActualGemmBackendV1, F64AllocationReceiptV1, F64ErrorV1, GemmExecutionProfileV2, JobBudgetV1,
    NativeGemmErrorV1, NativeGemmErrorV2, NativeGemmReceiptV1, NativeGemmReceiptV2, PinnedF64V1,
    PreparedNativeGemm, ResourceLedgerErrorV1, ResourceOwnerIdV1, TrackedF64V1,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDenseErrorV1 {
    ZeroAxis { axis: u8 },
    Extent { need: u128, cap: u128 },
    Length { need: u128, cap: u128 },
    Index { axis: u8, index: u64, extent: u64 },
    Ledger(ResourceLedgerErrorV1),
    Arithmetic(F64ErrorV1),
    Invariant,
}
/// Separate fixed GEMM diagnostic keeps the existing scale role small.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeDenseGemmErrorV1 {
    Dense(NativeDenseErrorV1),
    Gemm(NativeGemmErrorV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeDenseGemmErrorV2 {
    Dense {
        error: NativeDenseErrorV1,
        requested: GemmExecutionProfileV2,
        actual: Option<ActualGemmBackendV1>,
    },
    Gemm(NativeGemmErrorV2),
}
impl fmt::Display for NativeDenseGemmErrorV2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "native dense profiled GEMM: {self:?}")
    }
}
impl std::error::Error for NativeDenseGemmErrorV2 {}
impl From<NativeDenseErrorV1> for NativeDenseGemmErrorV1 {
    fn from(e: NativeDenseErrorV1) -> Self {
        Self::Dense(e)
    }
}
impl fmt::Display for NativeDenseGemmErrorV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "native dense GEMM: {self:?}")
    }
}
impl std::error::Error for NativeDenseGemmErrorV1 {}
impl fmt::Display for NativeDenseErrorV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "native dense: {self:?}")
    }
}
impl std::error::Error for NativeDenseErrorV1 {}
type R<T> = std::result::Result<T, NativeDenseErrorV1>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseDescriptorV1 {
    pub shape: [u64; 2],
    pub logical_elements: u64,
    pub owner: ResourceOwnerIdV1,
    pub backing_bytes: u64,
}

/// Fixed by-value metadata wrapping the existing Dense. The only numeric
/// owner is already tracked in the resource ledger; cloning this handle does
/// not clone its numerical backing or allocate a composite owner.
#[derive(Clone)]
pub struct NativeDenseHandleV1(Dense);
impl fmt::Debug for NativeDenseHandleV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NativeDenseHandleV1")
            .field("descriptor", &self.descriptor())
            .finish()
    }
}

/// Genuine live job pin plus the same checked rank-two shape metadata.
/// The immutable numerical span cannot outlive this guard.
pub struct PinnedNativeDenseV1<'j> {
    shape: Shape,
    pin: PinnedF64V1<'j>,
}
impl fmt::Debug for PinnedNativeDenseV1<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PinnedNativeDenseV1")
            .field("descriptor", &self.descriptor())
            .finish()
    }
}

fn checked_shape(axes: [u64; 2], len: u64, capacity: u64) -> R<Shape> {
    for (i, axis) in axes.into_iter().enumerate() {
        if axis == 0 {
            return Err(NativeDenseErrorV1::ZeroAxis {
                axis: (i + 1) as u8,
            });
        }
    }
    // Product of two u64 extents fits u128. The actual owner is native and
    // addressable, so first prove matching count before converting bytes.
    let logical = u128::from(axes[0]) * u128::from(axes[1]);
    if logical > u128::from(u64::MAX) {
        return Err(NativeDenseErrorV1::Extent {
            need: logical,
            cap: u128::from(u64::MAX),
        });
    }
    if logical != u128::from(len) {
        return Err(NativeDenseErrorV1::Length {
            need: logical,
            cap: u128::from(len),
        });
    }
    let bytes = logical * 8;
    let cap = (isize::MAX as u128)
        .min(usize::MAX as u128)
        .min(u64::MAX as u128);
    if bytes > cap {
        return Err(NativeDenseErrorV1::Extent { need: bytes, cap });
    }
    if u128::from(capacity) < bytes || !capacity.is_multiple_of(8) {
        return Err(NativeDenseErrorV1::Invariant);
    }
    // The same Shape type checks the represented extents. Physical limits
    // come from the true native owner, not the historical bounded policy.
    Shape::new(
        &axes,
        Policy {
            max_axis: u64::MAX,
            max_logical: u64::MAX,
            max_dense: u64::MAX,
            max_nnz: u64::MAX,
            max_payload: u64::MAX,
            max_validation: u64::MAX,
        },
    )
    .map_err(|_| NativeDenseErrorV1::Invariant)
}

fn shape_axes(shape: Shape) -> [u64; 2] {
    let [r, c] = shape.axes() else {
        unreachable!("native rank-two shape proof")
    };
    [*r, *c]
}
fn descriptor(
    shape: Shape,
    owner: ResourceOwnerIdV1,
    backing_bytes: u64,
) -> NativeDenseDescriptorV1 {
    NativeDenseDescriptorV1 {
        shape: shape_axes(shape),
        logical_elements: shape.logical(),
        owner,
        backing_bytes,
    }
}

impl NativeDenseHandleV1 {
    pub(super) fn from_native_array_dense(backing: Dense) -> Self {
        Self(backing)
    }
    /// Retain the same genuine native owner in the shared checked N-D layout.
    pub fn as_array(&self) -> super::native_array_v1::NativeArrayHandleV1 {
        super::native_array_v1::NativeArrayHandleV1::from_dense(&self.0)
    }
    pub(in crate::runtime_foundation) fn from_value(value: &Value) -> R<Self> {
        super::native_array_v1::NativeArrayHandleV1::from_value(value)
            .and_then(|v| v.as_dense())
            .map_err(|_| NativeDenseErrorV1::Invariant)
    }
    pub(in crate::runtime_foundation) fn into_value(self) -> Value {
        Value::dense(self.0)
    }

    /// Retain a genuine already-validated native owner; no read/copy or new
    /// numerical allocation. The supplied job pin is not retained.
    pub fn from_pinned(axes: [u64; 2], pin: &PinnedF64V1<'_>) -> R<Self> {
        let shape = checked_shape(axes, pin.len(), pin.capacity_bytes())?;
        Ok(Self(Dense::from_proven_tracked_f64(shape, pin.share())))
    }
    fn owner(&self) -> &TrackedF64V1 {
        self.0
            .tracked_f64_owner()
            .expect("native Dense backed by a tracked F64 owner")
    }
    pub fn descriptor(&self) -> NativeDenseDescriptorV1 {
        descriptor(
            self.0.shape(),
            self.owner().owner_id(),
            self.owner().capacity_bytes(),
        )
    }
    /// Reshape the full canonical column-major span, at identical count.
    /// No permutation or numerical data move.
    pub fn reshape(&self, axes: [u64; 2]) -> R<Self> {
        let shape = checked_shape(axes, self.owner().len(), self.owner().capacity_bytes())?;
        Ok(Self(Dense::from_proven_tracked_f64(
            shape,
            self.owner().clone(),
        )))
    }
    pub fn same_backing(&self, other: &Self) -> bool {
        self.owner().same_owner(other.owner())
    }
    /// Pin through the real resource context. Another job in the same context
    /// is permitted; equal numeric owner IDs in another context are not.
    pub fn pin<'j>(&self, job: &'j JobBudgetV1, cancel: &AtomicBool) -> R<PinnedNativeDenseV1<'j>> {
        let pin = job
            .pin_f64(self.owner(), cancel)
            .map_err(NativeDenseErrorV1::Ledger)?;
        Ok(PinnedNativeDenseV1 {
            shape: self.0.shape(),
            pin,
        })
    }
    /// Ordinary finite F64 multiplication of every native element by one
    /// scalar. Delegates to the existing resource-context kernel (one output
    /// owner, no materialization). Only success produces a new Dense handle.
    pub fn scale(
        &self,
        job: &JobBudgetV1,
        alpha: f64,
        cancel: &AtomicBool,
    ) -> R<(Self, F64AllocationReceiptV1)> {
        let input = self.pin(job, cancel)?;
        let (output, receipt) = job
            .scale_f64(&input.pin, alpha, cancel)
            .map_err(NativeDenseErrorV1::Arithmetic)?;
        // Native scale's successful result has the exact same initialized
        // count, proved by its allocation transaction. No fallible new scan
        // or cancellation check after it commits the output owner.
        let result = Self(Dense::from_proven_tracked_f64(input.shape, output.share()));
        Ok((result, receipt))
    }
    /// Resource-scoped ordinary F64 matrix multiplication, using the same
    /// arithmetic core as the current typed VM. No untracked result backing.
    pub fn gemm(
        &self,
        rhs: &Self,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
    ) -> std::result::Result<(Self, NativeGemmReceiptV1), NativeDenseGemmErrorV1> {
        let left = self.pin(job, cancel)?;
        let right = rhs.pin(job, cancel)?;
        left.gemm(&right, job, cancel)
    }
    pub fn gemm_profiled(
        &self,
        rhs: &Self,
        job: &JobBudgetV1,
        requested: GemmExecutionProfileV2,
        cancel: &AtomicBool,
    ) -> std::result::Result<(Self, NativeGemmReceiptV2), NativeDenseGemmErrorV2> {
        let prepared = job
            .prepare_gemm_profiled(requested, cancel)
            .map_err(NativeDenseGemmErrorV2::Gemm)?;
        let dense = |error| NativeDenseGemmErrorV2::Dense {
            error,
            requested,
            actual: Some(prepared.actual()),
        };
        let left = self.pin(job, cancel).map_err(dense)?;
        let right = rhs.pin(job, cancel).map_err(dense)?;
        left.gemm_prepared(&right, job, prepared, cancel)
    }
}
impl PinnedNativeDenseV1<'_> {
    pub fn gemm(
        &self,
        rhs: &Self,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
    ) -> std::result::Result<(NativeDenseHandleV1, NativeGemmReceiptV1), NativeDenseGemmErrorV1>
    {
        let left_axes = shape_axes(self.shape);
        let right_axes = shape_axes(rhs.shape);
        let axes = [left_axes[0], right_axes[1]];
        let count = u128::from(axes[0]) * u128::from(axes[1]);
        let cap = (isize::MAX as u128 / 8).min(u64::MAX as u128 / 8);
        if count > cap {
            return Err(NativeDenseErrorV1::Extent { need: count, cap }.into());
        }
        let shape = checked_shape(axes, count as u64, (8 * count) as u64)?;
        let (output, receipt) = job
            .gemm_f64(&self.pin, left_axes, &rhs.pin, right_axes, cancel)
            .map_err(NativeDenseGemmErrorV1::Gemm)?;
        // Exact shape proven before transactional output publication. No
        // fallible scan, second allocation, or cancellation after commit.
        Ok((
            NativeDenseHandleV1(Dense::from_proven_tracked_f64(shape, output.share())),
            receipt,
        ))
    }
    pub fn gemm_profiled(
        &self,
        rhs: &Self,
        job: &JobBudgetV1,
        requested: GemmExecutionProfileV2,
        cancel: &AtomicBool,
    ) -> std::result::Result<(NativeDenseHandleV1, NativeGemmReceiptV2), NativeDenseGemmErrorV2>
    {
        let prepared = job
            .prepare_gemm_profiled(requested, cancel)
            .map_err(NativeDenseGemmErrorV2::Gemm)?;
        self.gemm_prepared(rhs, job, prepared, cancel)
    }
    fn gemm_prepared(
        &self,
        rhs: &Self,
        job: &JobBudgetV1,
        prepared: PreparedNativeGemm,
        cancel: &AtomicBool,
    ) -> std::result::Result<(NativeDenseHandleV1, NativeGemmReceiptV2), NativeDenseGemmErrorV2>
    {
        let dense = |error| NativeDenseGemmErrorV2::Dense {
            error,
            requested: prepared.requested(),
            actual: Some(prepared.actual()),
        };
        let left_axes = shape_axes(self.shape);
        let right_axes = shape_axes(rhs.shape);
        let axes = [left_axes[0], right_axes[1]];
        let count = u128::from(axes[0]) * u128::from(axes[1]);
        let cap = (isize::MAX as u128 / 8).min(u64::MAX as u128 / 8);
        if count > cap {
            return Err(dense(NativeDenseErrorV1::Extent { need: count, cap }));
        }
        let shape = checked_shape(axes, count as u64, (8 * count) as u64).map_err(dense)?;
        let (output, receipt) = job
            .gemm_f64_prepared(&self.pin, left_axes, &rhs.pin, right_axes, prepared, cancel)
            .map_err(NativeDenseGemmErrorV2::Gemm)?;
        Ok((
            NativeDenseHandleV1(Dense::from_proven_tracked_f64(shape, output.share())),
            receipt,
        ))
    }
    pub fn descriptor(&self) -> NativeDenseDescriptorV1 {
        descriptor(self.shape, self.pin.owner_id(), self.pin.capacity_bytes())
    }
    pub fn as_f64(&self) -> &[f64] {
        self.pin.as_slice()
    }
    /// One-based coordinate, reusing Shape's checked column-major indexing.
    pub fn at(&self, row: u64, col: u64) -> R<f64> {
        let axes = shape_axes(self.shape);
        for (i, index) in [row, col].into_iter().enumerate() {
            if index == 0 || index > axes[i] {
                return Err(NativeDenseErrorV1::Index {
                    axis: (i + 1) as u8,
                    index,
                    extent: axes[i],
                });
            }
        }
        let off = self
            .shape
            .column_offset(&[row - 1, col - 1])
            .map_err(|_| NativeDenseErrorV1::Invariant)?;
        self.pin
            .as_slice()
            .get(usize::try_from(off).map_err(|_| NativeDenseErrorV1::Invariant)?)
            .copied()
            .ok_or(NativeDenseErrorV1::Invariant)
    }
}

// Caller-owned fixed metadata only, not a second persistent Arc or an opaque
// allocation outside the ledger. The existing native owner's shell is charged
// once by the resource context. The full resource kernel separately proves
// its own allocation/temporary role; here bound the additional wrapper role.
const _: () = assert!(
    std::mem::size_of::<NativeDenseHandleV1>()
        + std::mem::size_of::<PinnedNativeDenseV1<'static>>() * 2
        + std::mem::size_of::<NativeDenseDescriptorV1>() * 2
        + std::mem::size_of::<NativeDenseErrorV1>() * 2
        + std::mem::size_of::<F64AllocationReceiptV1>()
        <= 1024
);

// During scale the existing native role already includes actual pinned owner
// guards, source strategy, result receipt and native diagnostics. The host
// borrows its fixed Dense handle and adds only the Shape in its pinned guard,
// borrowed references and alpha. Output Dense metadata/error wrapping are
// created after the native allocation call returns, not during its role.
const _: () = assert!(
    crate::resource_context_v1::ledger_v1::F64_NATIVE_ROLE_BYTES_V1
        + std::mem::size_of::<NativeDenseHandleV1>()
        + std::mem::size_of::<Shape>()
        + std::mem::size_of::<[usize; 4]>()
        + std::mem::size_of::<f64>()
        <= 4096
);

/// Logical combined host/ledger role, includes live two input guards, checked
/// shape and result/error metadata, not actual stack/RSS measurement.
pub const NATIVE_DENSE_GEMM_METADATA_ROLE_BYTES_V1: usize =
    crate::resource_context_v1::ledger_v1::NATIVE_GEMM_METADATA_ROLE_BYTES_V1
        + 2 * std::mem::size_of::<NativeDenseHandleV1>()
        + 2 * std::mem::size_of::<PinnedNativeDenseV1<'static>>()
        + std::mem::size_of::<Shape>()
        + std::mem::size_of::<NativeDenseGemmErrorV1>()
        + std::mem::size_of::<NativeGemmReceiptV1>()
        + std::mem::size_of::<[usize; 16]>();
const _: () = assert!(
    NATIVE_DENSE_GEMM_METADATA_ROLE_BYTES_V1
        <= crate::resource_context_v1::ledger_v1::SCALABLE_CONTEXT_METADATA_SHELL_BYTES_V2 as usize
);

// The profiled host path constructs V2 wrappers directly rather than V1
// wrappers, while retaining both genuine source guards and the dispatch token.
pub const NATIVE_DENSE_GEMM_METADATA_ROLE_BYTES_V2: usize =
    crate::resource_context_v1::ledger_v1::NATIVE_GEMM_METADATA_ROLE_BYTES_V2
        + 2 * size_of::<NativeDenseHandleV1>()
        + 2 * size_of::<PinnedNativeDenseV1<'static>>()
        + size_of::<Shape>()
        + size_of::<PreparedNativeGemm>()
        + size_of::<NativeGemmReceiptV2>()
        + size_of::<NativeDenseGemmErrorV2>()
        + size_of::<[usize; 16]>();
const _: () = assert!(
    NATIVE_DENSE_GEMM_METADATA_ROLE_BYTES_V2
        <= crate::resource_context_v1::ledger_v1::SCALABLE_CONTEXT_METADATA_SHELL_BYTES_V2 as usize
);

#[cfg(feature = "runtime-sparse-llt-solve-experimental")]
impl PinnedNativeDenseV1<'_> {
    /// Solve using a genuine same-job retained context LLT factor; this pinned
    /// Dense is the native column-major RHS. Result is a tracked Dense value.
    pub fn solve_sparse_llt(
        &self,
        job: &JobBudgetV1,
        factor: &crate::resource_context_v1::ledger_v1::PinnedContextSparseLltFactorV1<'_>,
        cancel: &AtomicBool,
    ) -> std::result::Result<
        (
            NativeDenseHandleV1,
            crate::resource_context_v1::ledger_v1::ContextSparseLltSolveReceiptV1,
        ),
        crate::resource_context_v1::ledger_v1::ContextSparseLltSolveErrorV1,
    > {
        let (out, receipt) =
            job.solve_sparse_llt(factor, &self.pin, shape_axes(self.shape), cancel)?;
        Ok((
            NativeDenseHandleV1(Dense::from_proven_tracked_f64(self.shape, out.share())),
            receipt,
        ))
    }
}

#[cfg(feature = "runtime-sparse-llt-solve-experimental")]
const _: () = {
    let roles = crate::resource_context_v1::ledger_v1::CONTEXT_SOLVE_METADATA_ROLES_V2;
    let mut i = 0;
    while i < roles.len() {
        assert!(
            roles[i]
                + std::mem::size_of::<PinnedNativeDenseV1<'static>>()
                + std::mem::size_of::<NativeDenseHandleV1>()
                + std::mem::size_of::<[usize; 4]>()
                <= crate::resource_context_v1::ledger_v1::SCALABLE_CONTEXT_METADATA_SHELL_BYTES_V2
                    as usize
        );
        i += 1;
    }
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource_context_v1::ledger_v1::{LedgerSlotsV1, create_resource_context_v1};
    use crate::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
    #[test]
    fn tracked_dense_stops_legacy_paths_before_numeric_copy() {
        let cancel = AtomicBool::new(false);
        let limits = ResourceLimitsV1 {
            resident_bytes: 1024,
            work_credits: 1000,
            payload_bytes: 1024,
            disk_bytes: 0,
            workers: 1,
        };
        let context = create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(limits),
            LedgerSlotsV1 {
                jobs: 1,
                owners: 2,
                reservations: 2,
                pins: 2,
                metadata_bytes: 65536,
            },
            &cancel,
        )
        .unwrap();
        let job = context.open_job(limits, &cancel).unwrap();
        let (pin, _) = job.import_f64(&[1.0, 2.0, 3.0, 4.0], &cancel).unwrap();
        let h = NativeDenseHandleV1::from_pinned([2, 2], &pin).unwrap();
        let before = context.snapshot().unwrap();
        let p = Policy::default();
        assert_eq!(
            h.0.to_legacy_numeric(p).unwrap_err(),
            crate::value_foundation::Reject::LegacyType
        );
        assert_eq!(
            h.0.copy_with_shape(h.0.shape(), p).unwrap_err(),
            crate::value_foundation::Reject::LegacyType
        );
        assert_eq!(
            h.0.column(0, p).unwrap_err(),
            crate::value_foundation::Reject::LegacyType
        );
        // Even if internal code wraps this Dense in the old Value shell, the
        // unpinned legacy paths refuse instead of silently reading/adopting it.
        let old = Value::dense(h.0.clone());
        assert!(old.dense_canonical_f64(p, 32).is_err());
        assert!(old.view_column(0, p, 32).is_err());
        assert!(old.dense_f64_at(&[0, 0]).is_err());
        assert_eq!(context.snapshot().unwrap(), before);
        println!(
            "native_dense_metadata handle={} shape={} pin_guard={} diagnostic={} scale_live_role={}",
            std::mem::size_of::<NativeDenseHandleV1>(),
            std::mem::size_of::<Shape>(),
            std::mem::size_of::<PinnedNativeDenseV1<'static>>(),
            std::mem::size_of::<NativeDenseErrorV1>(),
            crate::resource_context_v1::ledger_v1::F64_NATIVE_ROLE_BYTES_V1
                + std::mem::size_of::<NativeDenseHandleV1>()
                + std::mem::size_of::<Shape>()
                + std::mem::size_of::<[usize; 4]>()
                + std::mem::size_of::<f64>()
        );
    }
}
