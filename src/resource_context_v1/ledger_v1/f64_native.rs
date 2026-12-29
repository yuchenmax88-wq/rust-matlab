//! Finite native binary64 contiguous vector owner and scalar kernels.
//! All allocation, accounting, ownership and cancellation use the parent ledger.
// Frozen fixed typed diagnostic is 144B on x86_64; by-value, no allocation.
// The complete typed role is separately included in the static shell proof.
#![allow(clippy::result_large_err)]
use super::*;

#[derive(Clone)]
pub struct TrackedF64V1 {
    pub(super) inner: Arc<OwnerInner<f64>>,
}
pub struct PinnedF64V1<'j> {
    pub(super) job: &'j JobBudgetV1,
    pub(super) key: Key,
    pub(super) owner: TrackedF64V1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct F64VectorDescriptorV1 {
    pub owner: ResourceOwnerIdV1,
    pub shape: [u64; 2],
    pub logical_elements: u64,
    pub capacity_elements: u64,
    pub capacity_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct F64ElementRangeV1 {
    pub offset: u64,
    pub len: u64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScalarF64PatchV1 {
    pub offset: u64,
    pub len: u64,
    pub value: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct F64AllocationReceiptV1 {
    pub owner: ResourceOwnerIdV1,
    pub requested_elements: u64,
    pub requested_bytes: u64,
    pub actual_capacity_elements: u64,
    pub actual_capacity_bytes: u64,
    pub initialized_elements: u64,
    pub work_credits: u128,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct F64IngressReceiptV1 {
    pub allocation: F64AllocationReceiptV1,
    pub payload_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum F64InputOperandV1 {
    Source,
    Destination,
    Scalar,
    Result,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum F64InputCodeV1 {
    ForeignContext,
    WrongJob,
    Range,
    NonFinite,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct F64InputErrorV1 {
    pub operand: F64InputOperandV1,
    pub code: F64InputCodeV1,
    pub need: Option<u128>,
    pub cap: Option<u128>,
    pub index: Option<u64>,
    pub raw_word: Option<u64>,
    pub requested_bytes: u128,
    pub actual_capacity_bytes: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum F64ErrorV1 {
    Ledger(ResourceLedgerErrorV1),
    Input(F64InputErrorV1),
}
use F64InputCodeV1 as IC;
use F64InputOperandV1 as Op;

fn input(operand: Op, code: IC, requested_bytes: u128) -> F64InputErrorV1 {
    F64InputErrorV1 {
        operand,
        code,
        need: None,
        cap: None,
        index: None,
        raw_word: None,
        requested_bytes,
        actual_capacity_bytes: None,
    }
}
fn input_range(operand: Op, requested_bytes: u128, need: u128, cap: u128) -> F64ErrorV1 {
    F64ErrorV1::Input(F64InputErrorV1 {
        need: Some(need),
        cap: Some(cap),
        ..input(operand, IC::Range, requested_bytes)
    })
}
fn validate_scalar(value: f64, requested_bytes: u128) -> Result<(), F64ErrorV1> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(F64ErrorV1::Input(F64InputErrorV1 {
            raw_word: Some(value.to_bits()),
            ..input(Op::Scalar, IC::NonFinite, requested_bytes)
        }))
    }
}
fn ledger_error(mut e: E, requested_bytes: u128, actual: Option<u64>) -> F64ErrorV1 {
    e.requested_capacity = u64::try_from(requested_bytes).ok();
    e.actual_capacity = actual;
    F64ErrorV1::Ledger(e)
}
fn requested_bytes(n: u64) -> u128 {
    n as u128 * size_of::<f64>() as u128
}
fn represent_bytes(wide: u128) -> R<u64> {
    let cap = (u64::MAX as u128)
        .min(usize::MAX as u128)
        .min(isize::MAX as u128);
    if wide > cap {
        Err(limit(C::Representation, D::ResidentBytes, None, wide, cap))
    } else {
        Ok(wide as u64)
    }
}

impl TrackedF64V1 {
    pub fn owner_id(&self) -> ResourceOwnerIdV1 {
        self.inner.id
    }
    pub fn len(&self) -> u64 {
        self.inner.bytes.as_ref().map_or(0, |v| v.len() as u64)
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn capacity_elements(&self) -> u64 {
        self.inner.bytes.as_ref().map_or(0, |v| v.capacity() as u64)
    }
    pub fn capacity_bytes(&self) -> u64 {
        self.inner.capacity
    }
    pub fn same_owner(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }
    pub fn descriptor(&self) -> F64VectorDescriptorV1 {
        let n = self.len();
        F64VectorDescriptorV1 {
            owner: self.owner_id(),
            shape: [n, 1],
            logical_elements: n,
            capacity_elements: self.capacity_elements(),
            capacity_bytes: self.capacity_bytes(),
        }
    }
}
impl PinnedF64V1<'_> {
    pub(crate) fn presentation_word(&self, logical: u64, physical: u64) -> Option<u64> {
        let i = usize::try_from(physical).ok()?;
        let word = self.as_slice().get(i)?;
        #[cfg(test)]
        checkpoint(TestPoint::PresentActualRead { logical, physical });
        #[cfg(not(test))]
        let _ = logical;
        Some(word.to_bits())
    }

    pub fn owner_id(&self) -> ResourceOwnerIdV1 {
        self.owner.owner_id()
    }
    pub fn len(&self) -> u64 {
        self.owner.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn capacity_elements(&self) -> u64 {
        self.owner.capacity_elements()
    }
    pub fn capacity_bytes(&self) -> u64 {
        self.owner.capacity_bytes()
    }
    pub fn descriptor(&self) -> F64VectorDescriptorV1 {
        self.owner.descriptor()
    }
    pub fn as_slice(&self) -> &[f64] {
        self.owner
            .inner
            .bytes
            .as_deref()
            .expect("committed F64 owner")
    }
    pub fn share(&self) -> TrackedF64V1 {
        self.owner.clone()
    }
}
impl Drop for PinnedF64V1<'_> {
    fn drop(&mut self) {
        release_pin(self.job, self.key, self.owner_id(), self.capacity_bytes());
    }
}

use crate::value_foundation::Policy;
use crate::value_foundation::views::{
    NativeAssignmentPlan, NativeBinaryF64, NativeIndexAxis, NativeIndexPlan, StridedLayout,
    binary_broadcast_shape, index_assign_lane_work,
};
pub(super) const BINARY_POLICY: Policy = Policy {
    max_axis: u64::MAX,
    max_logical: u64::MAX,
    max_dense: u64::MAX,
    max_nnz: u64::MAX,
    max_payload: u64::MAX,
    max_validation: u64::MAX,
};
struct IndexAssign<'a> {
    old: &'a [f64],
    rhs: &'a [f64],
    a: StridedLayout,
    b: StridedLayout,
    plan: &'a NativeAssignmentPlan,
}
impl NativeInitializer for IndexAssign<'_> {
    type Element = f64;
    type Failure = F64ErrorV1;
    fn ledger(e: E) -> F64ErrorV1 {
        F64ErrorV1::Ledger(e)
    }
    fn initialize(
        self,
        job: &JobBudgetV1,
        dest: &mut Vec<f64>,
        n: u64,
        _actual: u64,
        cancel: &AtomicBool,
    ) -> Result<(), F64ErrorV1> {
        let lane_work = index_assign_lane_work(self.a.shape, self.b.shape);
        let old_index = binary_index(self.a, self.old.len() as u64);
        let rhs_index = binary_index(self.b, self.rhs.len() as u64);
        let mut offset = 0;
        while offset < n {
            let elements = (n - offset).min(256);
            let work = lane_work * elements as u128;
            #[cfg(test)]
            checkpoint(TestPoint::F64BeforeChunk {
                kind: F64ChunkKind::IndexAssign,
                output_offset: offset,
                elements,
                source_offset: None,
                work,
            });
            job.debit_work(work, cancel).map_err(Self::ledger)?;
            #[cfg(test)]
            checkpoint(TestPoint::F64BeforeData {
                kind: F64ChunkKind::IndexAssign,
                output_offset: offset,
                elements,
                source_offset: None,
                work,
            });
            for index in offset..offset + elements {
                let (source, operand, logical, physical) = if let Some(i) = self
                    .plan
                    .rhs_index(self.a.shape, index)
                    .map_err(|_| Self::ledger(invariant()))?
                {
                    (self.rhs, 1u8, i, rhs_index(i).map_err(Self::ledger)?)
                } else {
                    (
                        self.old,
                        0u8,
                        index,
                        old_index(index).map_err(Self::ledger)?,
                    )
                };
                let word = source
                    .get(physical as usize)
                    .ok_or_else(|| Self::ledger(invariant()))?;
                #[cfg(test)]
                checkpoint(TestPoint::IndexAssignActualRead {
                    operand,
                    logical: index,
                    source_logical: logical,
                    physical,
                });
                #[cfg(not(test))]
                let _ = (operand, logical);
                let value = *word;
                #[cfg(test)]
                checkpoint(TestPoint::ActualF64Push { index });
                dest.push(value);
            }
            #[cfg(test)]
            checkpoint(TestPoint::F64AfterChunk {
                kind: F64ChunkKind::IndexAssign,
                output_offset: offset,
                elements,
                source_offset: None,
                work,
            });
            offset += elements;
        }
        Ok(())
    }
}
#[derive(Clone, Copy)]
enum IndexGatherIntent {
    StaticLinear,
    DynamicLinear,
    DynamicMulti,
}
impl IndexGatherIntent {
    fn work(self, rank: usize) -> u128 {
        match self {
            Self::DynamicMulti => 2 * rank as u128 + 3,
            _ => rank as u128 + 3,
        }
    }
    #[cfg(test)]
    fn kind(self) -> F64ChunkKind {
        match self {
            Self::StaticLinear => F64ChunkKind::IndexGather,
            _ => F64ChunkKind::DynamicIndex,
        }
    }
}
struct IndexGather<'a> {
    source: &'a [f64],
    layout: StridedLayout,
    axis: NativeIndexAxis,
    intent: IndexGatherIntent,
}
impl NativeInitializer for IndexGather<'_> {
    type Element = f64;
    type Failure = F64ErrorV1;
    fn ledger(e: E) -> F64ErrorV1 {
        F64ErrorV1::Ledger(e)
    }
    fn initialize(
        self,
        job: &JobBudgetV1,
        dest: &mut Vec<f64>,
        n: u64,
        _actual: u64,
        cancel: &AtomicBool,
    ) -> Result<(), F64ErrorV1> {
        let lane_work = self.intent.work(self.layout.shape.axes().len());
        let mut offset = 0;
        while offset < n {
            let elements = (n - offset).min(256);
            let work = lane_work * elements as u128;
            #[cfg(test)]
            checkpoint(TestPoint::F64BeforeChunk {
                kind: self.intent.kind(),
                output_offset: offset,
                elements,
                source_offset: None,
                work,
            });
            job.debit_work(work, cancel).map_err(Self::ledger)?;
            #[cfg(test)]
            checkpoint(TestPoint::F64BeforeData {
                kind: self.intent.kind(),
                output_offset: offset,
                elements,
                source_offset: None,
                work,
            });
            for index in offset..offset + elements {
                let logical = self
                    .axis
                    .at(index)
                    .ok_or_else(|| Self::ledger(invariant()))?;
                let physical = self
                    .layout
                    .linear_physical(logical, self.source.len() as u64)
                    .map_err(|_| Self::ledger(invariant()))?;
                #[cfg(test)]
                checkpoint(TestPoint::IndexActualRead {
                    logical: index,
                    source_logical: logical,
                    physical,
                });
                let v = *self
                    .source
                    .get(physical as usize)
                    .ok_or_else(|| Self::ledger(invariant()))?;
                #[cfg(test)]
                checkpoint(TestPoint::ActualF64Push { index });
                dest.push(v);
            }
            #[cfg(test)]
            checkpoint(TestPoint::F64AfterChunk {
                kind: self.intent.kind(),
                output_offset: offset,
                elements,
                source_offset: None,
                work,
            });
            offset += elements;
        }
        Ok(())
    }
}
struct BinaryInit<'a> {
    left: &'a [f64],
    right: &'a [f64],
    a: StridedLayout,
    b: StridedLayout,
    kind: NativeBinaryF64,
}
// Metadata-only address specialization. Source words are still read only
// after the exact work debit and per-operand actual access checkpoint.
fn binary_index(layout: StridedLayout, len: u64) -> impl Fn(u64) -> R<u64> {
    let contiguous = layout.shape.logical() == len
        && StridedLayout::canonical(layout.shape, len).ok() == Some(layout);
    let scalar = layout.strides.iter().all(|&s| s == 0);
    move |index| {
        if contiguous {
            Ok(index)
        } else if scalar {
            Ok(layout.offset)
        } else {
            layout.linear_physical(index, len).map_err(|_| invariant())
        }
    }
}
impl NativeInitializer for BinaryInit<'_> {
    type Element = f64;
    type Failure = F64ErrorV1;
    fn ledger(e: E) -> F64ErrorV1 {
        F64ErrorV1::Ledger(e)
    }
    fn initialize(
        self,
        job: &JobBudgetV1,
        dest: &mut Vec<f64>,
        n: u64,
        actual: u64,
        cancel: &AtomicBool,
    ) -> Result<(), F64ErrorV1> {
        let rank = self.a.shape.axes().len() as u128;
        let left_index = binary_index(self.a, self.left.len() as u64);
        let right_index = binary_index(self.b, self.right.len() as u64);
        let mut offset = 0;
        while offset < n {
            let elements = (n - offset).min(256);
            let work = (2 * rank + 5) * elements as u128;
            #[cfg(test)]
            checkpoint(TestPoint::F64BeforeChunk {
                kind: F64ChunkKind::Binary,
                output_offset: offset,
                elements,
                source_offset: None,
                work,
            });
            job.debit_work(work, cancel).map_err(Self::ledger)?;
            #[cfg(test)]
            checkpoint(TestPoint::F64BeforeData {
                kind: F64ChunkKind::Binary,
                output_offset: offset,
                elements,
                source_offset: None,
                work,
            });
            for index in offset..offset + elements {
                let x = left_index(index).map_err(Self::ledger)?;
                #[cfg(test)]
                checkpoint(TestPoint::BinaryActualRead {
                    operand: 0,
                    logical: index,
                    physical: x,
                });
                let lhs = *self
                    .left
                    .get(x as usize)
                    .ok_or_else(|| Self::ledger(invariant()))?;
                let y = right_index(index).map_err(Self::ledger)?;
                #[cfg(test)]
                checkpoint(TestPoint::BinaryActualRead {
                    operand: 1,
                    logical: index,
                    physical: y,
                });
                let rhs = *self
                    .right
                    .get(y as usize)
                    .ok_or_else(|| Self::ledger(invariant()))?;
                let value = self.kind.apply(lhs, rhs);
                if !value.is_finite() {
                    let raw_word = value.to_bits();
                    #[cfg(test)]
                    checkpoint(TestPoint::F64NonFinite {
                        index,
                        raw_word,
                        initialized: dest.len() as u64,
                        paid_chunk_work: work,
                    });
                    return Err(F64ErrorV1::Input(F64InputErrorV1 {
                        index: Some(index),
                        raw_word: Some(raw_word),
                        actual_capacity_bytes: Some(actual),
                        ..input(Op::Result, IC::NonFinite, requested_bytes(n))
                    }));
                }
                #[cfg(test)]
                checkpoint(TestPoint::ActualF64Push { index });
                dest.push(value);
            }
            #[cfg(test)]
            checkpoint(TestPoint::F64AfterChunk {
                kind: F64ChunkKind::Binary,
                output_offset: offset,
                elements,
                source_offset: None,
                work,
            });
            offset += elements;
        }
        Ok(())
    }
}

enum F64Strategy<'a> {
    Fill(f64),
    CopyPatch(PreparedCopyPatch<'a, f64>),
    Scale { source: &'a [f64], alpha: f64 },
    Ingress(&'a [f64]),
    SourceLiteral(&'a [u64]),
}
impl NativeInitializer for F64Strategy<'_> {
    type Element = f64;
    type Failure = F64ErrorV1;
    fn ledger(e: E) -> F64ErrorV1 {
        F64ErrorV1::Ledger(e)
    }
    fn payload_floor(&self, requested_bytes: u64) -> Option<u64> {
        match self {
            Self::Ingress(_) => Some(requested_bytes),
            _ => None,
        }
    }
    fn initialize(
        self,
        job: &JobBudgetV1,
        values: &mut Vec<f64>,
        n: u64,
        actual: u64,
        cancel: &AtomicBool,
    ) -> Result<(), F64ErrorV1> {
        match self {
            Self::Fill(value) => job
                .initialize_fill(values, n, value, cancel)
                .map_err(Self::ledger),
            Self::CopyPatch(prepared) => job
                .initialize_copy_patch(values, n, prepared, cancel)
                .map_err(Self::ledger),
            Self::Scale { source, alpha } => {
                initialize_scale(job, values, source, alpha, actual, cancel)
            }
            Self::Ingress(input) => initialize_f64_ingress(job, values, input, actual, cancel),
            Self::SourceLiteral(words) => {
                initialize_source_literal(job, values, words, actual, cancel)
            }
        }
    }
}

// New numerical operation: prepaid contiguous native F64 chunks; no source
// copying or initial zero-fill. Only this ordinary finite profile allows
// natural binary64 underflow (including signed zero).
fn initialize_scale(
    job: &JobBudgetV1,
    dest: &mut Vec<f64>,
    source: &[f64],
    alpha: f64,
    actual: u64,
    cancel: &AtomicBool,
) -> Result<(), F64ErrorV1> {
    let n = source.len() as u64;
    let mut initialized = 0_u64;
    while initialized < n {
        let elements = (n - initialized).min(256);
        let work = 4 * elements as u128;
        #[cfg(test)]
        checkpoint(TestPoint::F64BeforeChunk {
            kind: F64ChunkKind::Scale,
            output_offset: initialized,
            elements,
            source_offset: Some(initialized),
            work,
        });
        job.debit_work(work, cancel).map_err(F64ErrorV1::Ledger)?;
        #[cfg(test)]
        checkpoint(TestPoint::F64BeforeData {
            kind: F64ChunkKind::Scale,
            output_offset: initialized,
            elements,
            source_offset: Some(initialized),
            work,
        });
        let end = initialized + elements;
        // Iterate the exact prepaid slice, in ascending logical index order.
        for (offset, value_ref) in source[initialized as usize..end as usize]
            .iter()
            .enumerate()
        {
            let index = initialized + offset as u64;
            #[cfg(test)]
            checkpoint(TestPoint::ActualF64Read { index });
            let value = *value_ref;
            let result = value * alpha;
            if !result.is_finite() {
                let raw_word = result.to_bits();
                #[cfg(test)]
                checkpoint(TestPoint::F64NonFinite {
                    index,
                    raw_word,
                    initialized: dest.len() as u64,
                    paid_chunk_work: work,
                });
                return Err(F64ErrorV1::Input(F64InputErrorV1 {
                    index: Some(index),
                    raw_word: Some(raw_word),
                    actual_capacity_bytes: Some(actual),
                    ..input(Op::Result, IC::NonFinite, requested_bytes(n))
                }));
            }
            #[cfg(test)]
            checkpoint(TestPoint::ActualF64Push { index });
            dest.push(result);
        }
        #[cfg(test)]
        checkpoint(TestPoint::F64AfterChunk {
            kind: F64ChunkKind::Scale,
            output_offset: initialized,
            elements,
            source_offset: Some(initialized),
            work,
        });
        initialized = end;
    }
    Ok(())
}

// Sealed source words are compiler metadata, not external numeric ingress.
// Exactly one tracked output, with actual capacity inspection before the
// first runtime word read, and work paid for each chunk before any read.
fn initialize_source_literal(
    job: &JobBudgetV1,
    dest: &mut Vec<f64>,
    words: &[u64],
    actual: u64,
    cancel: &AtomicBool,
) -> Result<(), F64ErrorV1> {
    let n = words.len() as u64;
    let mut offset = 0u64;
    while offset < n {
        let elements = (n - offset).min(256);
        let work = 3 * elements as u128;
        #[cfg(test)]
        checkpoint(TestPoint::F64BeforeChunk {
            kind: F64ChunkKind::SourceLiteral,
            output_offset: offset,
            elements,
            source_offset: Some(offset),
            work,
        });
        job.debit_work(work, cancel).map_err(F64ErrorV1::Ledger)?;
        #[cfg(test)]
        checkpoint(TestPoint::F64BeforeData {
            kind: F64ChunkKind::SourceLiteral,
            output_offset: offset,
            elements,
            source_offset: Some(offset),
            work,
        });
        for index in offset..offset + elements {
            #[cfg(test)]
            checkpoint(TestPoint::ActualF64Read { index });
            let raw_word = words[index as usize];
            let value = f64::from_bits(raw_word);
            if !value.is_finite() {
                #[cfg(test)]
                checkpoint(TestPoint::F64NonFinite {
                    index,
                    raw_word,
                    initialized: dest.len() as u64,
                    paid_chunk_work: work,
                });
                return Err(F64ErrorV1::Input(F64InputErrorV1 {
                    index: Some(index),
                    raw_word: Some(raw_word),
                    actual_capacity_bytes: Some(actual),
                    ..input(Op::Result, IC::NonFinite, requested_bytes(n))
                }));
            }
            #[cfg(test)]
            checkpoint(TestPoint::ActualF64Push { index });
            dest.push(value);
        }
        #[cfg(test)]
        checkpoint(TestPoint::F64AfterChunk {
            kind: F64ChunkKind::SourceLiteral,
            output_offset: offset,
            elements,
            source_offset: Some(offset),
            work,
        });
        offset += elements;
    }
    Ok(())
}

// No pre-scan. Each chunk pays work and payload as one atomic debit before
// the actual first source word. Failure preserves the paid full chunk.
fn initialize_f64_ingress(
    job: &JobBudgetV1,
    dest: &mut Vec<f64>,
    input: &[f64],
    actual: u64,
    cancel: &AtomicBool,
) -> Result<(), F64ErrorV1> {
    let n = input.len() as u64;
    let mut output_offset = 0_u64;
    while output_offset < n {
        let elements = (n - output_offset).min(256);
        let work = 3 * elements as u128;
        let payload = 8 * elements;
        #[cfg(test)]
        checkpoint(TestPoint::F64IngressBeforeChunk {
            output_offset,
            elements,
            source_offset: output_offset,
            work,
            payload,
        });
        job.debit_ingress(work, payload, cancel)
            .map_err(F64ErrorV1::Ledger)?;
        #[cfg(test)]
        checkpoint(TestPoint::F64IngressBeforeData {
            output_offset,
            elements,
            source_offset: output_offset,
            work,
            payload,
        });
        let end = output_offset + elements;
        for index in output_offset..end {
            #[cfg(test)]
            checkpoint(TestPoint::ActualF64IngressRead { index });
            let value = input[index as usize];
            if !value.is_finite() {
                let raw_word = value.to_bits();
                #[cfg(test)]
                checkpoint(TestPoint::F64IngressNonFinite {
                    index,
                    raw_word,
                    initialized: dest.len() as u64,
                    paid_chunk_work: work,
                    paid_chunk_payload: payload,
                });
                return Err(F64ErrorV1::Input(F64InputErrorV1 {
                    index: Some(index),
                    raw_word: Some(raw_word),
                    actual_capacity_bytes: Some(actual),
                    ..super::f64_native::input(Op::Source, IC::NonFinite, requested_bytes(n))
                }));
            }
            #[cfg(test)]
            checkpoint(TestPoint::ActualF64IngressPush { index });
            dest.push(value);
        }
        #[cfg(test)]
        checkpoint(TestPoint::F64IngressAfterChunk {
            output_offset,
            elements,
            source_offset: output_offset,
            work,
            payload,
        });
        output_offset = end;
    }
    Ok(())
}
impl JobBudgetV1 {
    pub fn pin_f64<'j>(&'j self, owner: &TrackedF64V1, cancel: &AtomicBool) -> R<PinnedF64V1<'j>> {
        let (key, owner) = self.pin_owner(&owner.inner, cancel)?;
        Ok(PinnedF64V1 {
            job: self,
            key,
            owner: TrackedF64V1 { inner: owner },
        })
    }
    fn f64_admission(
        &self,
        wide: u128,
        cancel: &AtomicBool,
    ) -> Result<MutexGuard<'_, LedgerState>, F64ErrorV1> {
        let s = self
            .ctx
            .admission(cancel)
            .map_err(|e| ledger_error(e, wide, None))?;
        s.job(self.key).map_err(|e| ledger_error(e, wide, None))?;
        if s.pressure_unknown {
            return Err(ledger_error(pressure(), wide, None));
        }
        Ok(s)
    }
    fn f64_source<'s>(
        &self,
        s: &mut LedgerState,
        source: &'s PinnedF64V1<'_>,
        wide: u128,
    ) -> Result<&'s [f64], F64ErrorV1> {
        self.bind_source(s, source.job, source.key, &source.owner.inner)
            .map_err(|e| match e {
                SourceBindingError::Ledger(e) => ledger_error(e, wide, None),
                SourceBindingError::ForeignContext => {
                    F64ErrorV1::Input(input(Op::Source, IC::ForeignContext, wide))
                }
                SourceBindingError::WrongJob => {
                    F64ErrorV1::Input(input(Op::Source, IC::WrongJob, wide))
                }
            })
    }
    pub fn allocate_f64_fill<'j>(
        &'j self,
        n: u64,
        value: f64,
        cancel: &AtomicBool,
    ) -> Result<(PinnedF64V1<'j>, F64AllocationReceiptV1), F64ErrorV1> {
        let wide = requested_bytes(n);
        let s = self.f64_admission(wide, cancel)?;
        validate_scalar(value, wide)?;
        let bytes = represent_bytes(wide).map_err(|e| ledger_error(e, wide, None))?;
        drop(s);
        self.allocate_f64_inner(n, bytes, n as u128, F64Strategy::Fill(value), cancel)
    }
    pub fn copy_f64_with_patch<'j>(
        &'j self,
        source: &PinnedF64V1<'_>,
        source_range: F64ElementRangeV1,
        patch: ScalarF64PatchV1,
        cancel: &AtomicBool,
    ) -> Result<(PinnedF64V1<'j>, F64AllocationReceiptV1), F64ErrorV1> {
        let n = source_range.len;
        let wide = requested_bytes(n);
        let mut s = self.f64_admission(wide, cancel)?;
        let values = self.f64_source(&mut s, source, wide)?;
        let source_need = source_range.offset as u128 + n as u128;
        let source_cap = values.len() as u128;
        if source_need > source_cap {
            return Err(input_range(Op::Source, wide, source_need, source_cap));
        }
        let dest_need = patch.offset as u128 + patch.len as u128;
        if dest_need > n as u128 {
            return Err(input_range(Op::Destination, wide, dest_need, n as u128));
        }
        validate_scalar(patch.value, wide)?;
        let bytes = represent_bytes(wide).map_err(|e| ledger_error(e, wide, None))?;
        // The checked range lies in an existing Vec, so its offset is addressable.
        let prepared = PreparedCopyPatch {
            source: values,
            source_offset: source_range.offset as usize,
            patch_offset: patch.offset,
            patch_len: patch.len,
            value: patch.value,
        };
        drop(s);
        self.allocate_f64_inner(
            n,
            bytes,
            2 * n as u128 - patch.len as u128,
            F64Strategy::CopyPatch(prepared),
            cancel,
        )
    }
    pub fn scale_f64<'j>(
        &'j self,
        source: &PinnedF64V1<'_>,
        alpha: f64,
        cancel: &AtomicBool,
    ) -> Result<(PinnedF64V1<'j>, F64AllocationReceiptV1), F64ErrorV1> {
        // Length metadata is not a read of source numerical data.
        let n = source.len();
        let wide = requested_bytes(n);
        let mut s = self.f64_admission(wide, cancel)?;
        let source = self.f64_source(&mut s, source, wide)?;
        validate_scalar(alpha, wide)?;
        let bytes = represent_bytes(wide).map_err(|e| ledger_error(e, wide, None))?;
        drop(s);
        self.allocate_f64_inner(
            n,
            bytes,
            4 * n as u128,
            F64Strategy::Scale { source, alpha },
            cancel,
        )
    }
    /// Imports a caller-owned borrowed native slice by paid transfer into
    /// a distinct tracked F64 owner. Source backing is outside this ledger.
    pub fn import_f64<'j>(
        &'j self,
        input: &[f64],
        cancel: &AtomicBool,
    ) -> Result<(PinnedF64V1<'j>, F64IngressReceiptV1), F64ErrorV1> {
        let n = input.len() as u64;
        let wide = requested_bytes(n);
        let s = self.f64_admission(wide, cancel)?;
        let bytes = represent_bytes(wide).map_err(|e| ledger_error(e, wide, None))?;
        drop(s);
        let (pin, allocation) =
            self.allocate_f64_inner(n, bytes, 3 * n as u128, F64Strategy::Ingress(input), cancel)?;
        Ok((
            pin,
            F64IngressReceiptV1 {
                allocation,
                payload_bytes: bytes,
            },
        ))
    }
    /// Allocate a native owner from sealed source-code metadata, with no
    /// external payload debit. Caller must already have verified the source.
    pub(crate) fn allocate_f64_source_literal<'j>(
        &'j self,
        words: &[u64],
        cancel: &AtomicBool,
    ) -> Result<(PinnedF64V1<'j>, F64AllocationReceiptV1), F64ErrorV1> {
        let n = words.len() as u64;
        let wide = requested_bytes(n);
        let s = self.f64_admission(wide, cancel)?;
        let bytes = represent_bytes(wide).map_err(|e| ledger_error(e, wide, None))?;
        drop(s);
        self.allocate_f64_inner(
            n,
            bytes,
            3 * n as u128,
            F64Strategy::SourceLiteral(words),
            cancel,
        )
    }
    /// The empty assignment is verified in the shared host and never opens
    /// numerical pins or this allocator. Here both nonempty operands must
    /// bind to this actual job and have valid checked backing layouts.
    pub(crate) fn assign_indexed_f64<'j>(
        &'j self,
        old: &PinnedF64V1<'_>,
        a: StridedLayout,
        rhs: &PinnedF64V1<'_>,
        b: StridedLayout,
        plan: &NativeAssignmentPlan,
        cancel: &AtomicBool,
    ) -> Result<(PinnedF64V1<'j>, F64AllocationReceiptV1), F64ErrorV1> {
        let resource = || F64ErrorV1::Ledger(invariant());
        let matching = plan
            .selector
            .assignment_mapping(a.shape, b.shape, BINARY_POLICY)
            .map_err(|_| resource())?;
        if plan.empty || matching != Some((plan.mapping, false)) {
            return Err(resource());
        }
        let n = a.shape.logical();
        let wide = requested_bytes(n);
        let mut s = self.f64_admission(wide, cancel)?;
        let old = self.f64_source(&mut s, old, wide)?;
        let rhs = self.f64_source(&mut s, rhs, wide)?;
        a.validate(old.len() as u64).map_err(|_| resource())?;
        b.validate(rhs.len() as u64).map_err(|_| resource())?;
        let bytes = represent_bytes(wide).map_err(|e| ledger_error(e, wide, None))?;
        drop(s);
        self.allocate_f64_inner(
            n,
            bytes,
            index_assign_lane_work(a.shape, b.shape) * n as u128,
            IndexAssign {
                old,
                rhs,
                a,
                b,
                plan,
            },
            cancel,
        )
    }
    /// One genuine scalar-selector read, independent of numerical allocation.
    pub(crate) fn read_dynamic_index_selector_f64(
        &self,
        source: &PinnedF64V1<'_>,
        layout: StridedLayout,
        slot: u8,
        register: usize,
        cancel: &AtomicBool,
    ) -> Result<u64, F64ErrorV1> {
        let wide = requested_bytes(1);
        let le = |e| ledger_error(e, wide, None);
        let mut state = self.ctx.admission(cancel).map_err(le)?;
        state.job(self.key).map_err(le)?;
        let words = self.f64_source(&mut state, source, wide)?;
        if layout.shape.logical() != 1 {
            return Err(le(invariant()));
        }
        layout
            .validate(words.len() as u64)
            .map_err(|_| le(invariant()))?;
        drop(state);
        let work = layout.shape.axes().len() as u128 + 4;
        #[cfg(test)]
        checkpoint(TestPoint::DynamicIndexSelectorBeforeDebit {
            slot,
            register,
            owner: source.owner_id(),
            pin_key: source.key,
            work,
        });
        self.debit_work(work, cancel).map_err(le)?;
        #[cfg(test)]
        checkpoint(TestPoint::DynamicIndexSelectorAfterDebit {
            slot,
            register,
            owner: source.owner_id(),
            pin_key: source.key,
            work,
        });
        check_cancel(cancel).map_err(le)?;
        let physical = layout
            .physical(&[0u64; 8][..layout.shape.axes().len()], words.len() as u64)
            .map_err(|_| le(invariant()))?;
        let raw_bits = words
            .get(physical as usize)
            .ok_or_else(|| le(invariant()))?
            .to_bits();
        #[cfg(test)]
        checkpoint(TestPoint::DynamicIndexSelectorActualRead {
            slot,
            register,
            owner: source.owner_id(),
            pin_key: source.key,
            physical,
            raw_bits,
        });
        #[cfg(not(test))]
        let _ = (slot, register);
        check_cancel(cancel).map_err(le)?;
        Ok(raw_bits)
    }
    /// Same direct gather initializer, explicitly one selected scalar even if affine.
    pub(crate) fn gather_dynamic_index_f64<'j>(
        &'j self,
        source: &PinnedF64V1<'_>,
        layout: StridedLayout,
        source_logical: u64,
        linear: bool,
        cancel: &AtomicBool,
    ) -> Result<(PinnedF64V1<'j>, F64AllocationReceiptV1), F64ErrorV1> {
        let wide = requested_bytes(1);
        let resource = || F64ErrorV1::Ledger(invariant());
        let mut state = self.f64_admission(wide, cancel)?;
        let words = self.f64_source(&mut state, source, wide)?;
        layout
            .validate(words.len() as u64)
            .map_err(|_| resource())?;
        if source_logical >= layout.shape.logical() {
            return Err(resource());
        }
        let bytes = represent_bytes(wide).map_err(|e| ledger_error(e, wide, None))?;
        drop(state);
        #[cfg(test)]
        checkpoint(TestPoint::DynamicIndexSourcePinBound {
            owner: source.owner_id(),
            pin_key: source.key,
            source_logical,
        });
        let intent = if linear {
            IndexGatherIntent::DynamicLinear
        } else {
            IndexGatherIntent::DynamicMulti
        };
        self.allocate_f64_inner(
            1,
            bytes,
            intent.work(layout.shape.axes().len()),
            IndexGather {
                source: words,
                layout,
                axis: NativeIndexAxis {
                    start: source_logical,
                    len: 1,
                    step: 1,
                },
                intent,
            },
            cancel,
        )
    }
    pub(crate) fn gather_index_f64<'j>(
        &'j self,
        source: &PinnedF64V1<'_>,
        layout: StridedLayout,
        plan: &NativeIndexPlan,
        cancel: &AtomicBool,
    ) -> Result<(PinnedF64V1<'j>, F64AllocationReceiptV1), F64ErrorV1> {
        let resource = || F64ErrorV1::Ledger(invariant());
        let shape = plan
            .shape(layout.shape, BINARY_POLICY)
            .map_err(|_| resource())?;
        if !plan.linear
            || plan
                .view(layout, source.len(), BINARY_POLICY)
                .map_err(|_| resource())?
                .is_some()
        {
            return Err(resource());
        }
        let n = shape.logical();
        let wide = requested_bytes(n);
        let mut s = self.f64_admission(wide, cancel)?;
        let source = self.f64_source(&mut s, source, wide)?;
        let bytes = represent_bytes(wide).map_err(|e| ledger_error(e, wide, None))?;
        drop(s);
        self.allocate_f64_inner(
            n,
            bytes,
            (layout.shape.axes().len() as u128 + 3) * n as u128,
            IndexGather {
                source,
                layout,
                axis: plan.axes[0],
                intent: IndexGatherIntent::StaticLinear,
            },
            cancel,
        )
    }
    pub(crate) fn binary_strided_f64<'j>(
        &'j self,
        left: &PinnedF64V1<'_>,
        a: StridedLayout,
        right: &PinnedF64V1<'_>,
        b: StridedLayout,
        kind: NativeBinaryF64,
        cancel: &AtomicBool,
    ) -> Result<(PinnedF64V1<'j>, F64AllocationReceiptV1), F64ErrorV1> {
        let resource = || F64ErrorV1::Ledger(invariant());
        let shape =
            binary_broadcast_shape(a.shape, b.shape, BINARY_POLICY).map_err(|_| resource())?;
        let n = shape.logical();
        let wide = requested_bytes(n);
        let mut s = self.f64_admission(wide, cancel)?;
        let left = self.f64_source(&mut s, left, wide)?;
        let right = self.f64_source(&mut s, right, wide)?;
        let a = a
            .broadcast_to(shape.axes(), BINARY_POLICY, left.len() as u64)
            .map_err(|_| resource())?;
        let b = b
            .broadcast_to(shape.axes(), BINARY_POLICY, right.len() as u64)
            .map_err(|_| resource())?;
        let bytes = represent_bytes(wide).map_err(|e| ledger_error(e, wide, None))?;
        drop(s);
        self.allocate_f64_inner(
            n,
            bytes,
            (2 * shape.axes().len() as u128 + 5) * n as u128,
            BinaryInit {
                left,
                right,
                a,
                b,
                kind,
            },
            cancel,
        )
    }
    fn allocate_f64_inner<I: NativeInitializer<Element = f64, Failure = F64ErrorV1>>(
        &self,
        n: u64,
        bytes: u64,
        work: u128,
        strategy: I,
        cancel: &AtomicBool,
    ) -> Result<(PinnedF64V1<'_>, F64AllocationReceiptV1), F64ErrorV1> {
        let mut actual = None;
        let out = self
            .allocate_transaction(n, bytes, work, strategy, cancel, &mut actual)
            .map_err(|e| match e {
                F64ErrorV1::Ledger(e) => ledger_error(e, bytes as u128, actual),
                F64ErrorV1::Input(e) => F64ErrorV1::Input(e),
            })?;
        let r = out.receipt;
        let receipt = F64AllocationReceiptV1 {
            owner: r.owner,
            requested_elements: n,
            requested_bytes: r.requested_bytes,
            actual_capacity_elements: r.actual_capacity_bytes / (size_of::<f64>() as u64),
            actual_capacity_bytes: r.actual_capacity_bytes,
            initialized_elements: n,
            work_credits: r.work_credits,
        };
        Ok((
            PinnedF64V1 {
                job: self,
                key: out.key,
                owner: TrackedF64V1 { inner: out.owner },
            },
            receipt,
        ))
    }
}

const _: () = assert!(
    size_of::<OwnerInner<f64>>() + 2 * size_of::<usize>() + std::mem::align_of::<OwnerInner<f64>>()
        <= OWNER_SHELL_BYTES as usize
);
// Typed allocation/data-init role. Context creation and refresh/snapshot
// construction are disjoint from a live job's allocation transaction.
// Count context/control, actual policy/job/slot record copies, common
// reservation and pending owner, native Vec headers, strategy and validated
// source descriptor copies, input/error/receipt/result and bounded scalar
// operations; no numeric payload is present in this role.
pub(crate) const F64_NATIVE_ROLE_BYTES_V1: usize = size_of::<ContextInner>()
    + size_of::<ResolvedResourcePolicyV1>() * 2
    + size_of::<JobEntry>() * 2
    + size_of::<ReservationEntry>() * 2
    + size_of::<PinEntry>() * 2
    + size_of::<OwnerEntry>() * 2
    + size_of::<OwnerInner<f64>>()
    + size_of::<JobBudgetV1>()
    + size_of::<Reservation<'static>>()
    + size_of::<NativeBuffer<f64>>()
    + size_of::<Vec<f64>>() * 4
    + size_of::<F64Strategy<'static>>() * 2
    + size_of::<PreparedCopyPatch<'static, f64>>() * 2
    + size_of::<F64ElementRangeV1>()
    + size_of::<ScalarF64PatchV1>()
    + size_of::<F64VectorDescriptorV1>()
    + size_of::<E>() * 3
    + size_of::<F64ErrorV1>() * 2
    + size_of::<SourceBindingError>()
    + size_of::<AllocationReceiptV1>()
    + size_of::<F64AllocationReceiptV1>()
    + size_of::<NativeAllocation<f64>>()
    + size_of::<PinnedF64V1<'static>>() * 2
    + size_of::<[u128; 8]>()
    + size_of::<[usize; 24]>();
const _: () = assert!(F64_NATIVE_ROLE_BYTES_V1 <= SHELL_BYTES as usize);
// Real binary initializer replaces the other F64 strategies, with simultaneous
// source descriptors/pins and two checked views; additional bounded role metadata.
pub(crate) const F64_BINARY_ROLE_BYTES_V1: usize = F64_NATIVE_ROLE_BYTES_V1
    - 2 * size_of::<F64Strategy<'static>>()
    + 2 * size_of::<BinaryInit<'static>>()
    + 2 * size_of::<StridedLayout>()
    + size_of::<[u64; 4]>()
    + size_of::<PinnedF64V1<'static>>()
    + size_of::<[u64; 8]>();
const _: () = assert!(F64_BINARY_ROLE_BYTES_V1 <= SHELL_BYTES as usize);
pub(crate) const F64_INDEX_ROLE_BYTES_V1: usize = F64_NATIVE_ROLE_BYTES_V1
    - 2 * size_of::<F64Strategy<'static>>()
    + 2 * size_of::<IndexGather<'static>>()
    + size_of::<StridedLayout>()
    + size_of::<&NativeIndexPlan>();
const _: () = assert!(F64_INDEX_ROLE_BYTES_V1 <= SHELL_BYTES as usize);
pub(crate) const F64_DYNAMIC_SELECTOR_ROLE_BYTES_V1: usize = F64_EXPORT_PIN_LEDGER_ROLE_BYTES_V1
    + size_of::<StridedLayout>()
    + size_of::<[u64; 8]>()
    + size_of::<F64ErrorV1>()
    + size_of::<Result<&[f64], SourceBindingError>>()
    + size_of::<&[f64]>()
    + size_of::<[u64; 6]>();
const _: () = assert!(F64_DYNAMIC_SELECTOR_ROLE_BYTES_V1 <= SHELL_BYTES as usize);
pub(crate) const F64_INDEX_ASSIGN_ROLE_BYTES_V1: usize = F64_NATIVE_ROLE_BYTES_V1
    - 2 * size_of::<F64Strategy<'static>>()
    + 2 * size_of::<IndexAssign<'static>>()
    + 4 * size_of::<StridedLayout>()
    + size_of::<PinnedF64V1<'static>>()
    + size_of::<[u64; 4]>();
const _: () = assert!(F64_INDEX_ASSIGN_ROLE_BYTES_V1 <= SHELL_BYTES as usize);

// The exporter only acquires an existing immutable pin, a disk-reservation
// lease, and cumulative transfer debits. Those methods never reserve/return a
// host native allocation, initialize a Vec, or prepare/commit a new owner.
// Include the actual shared context/table/owner roles, transfer guard/error
// and snapshot, with two pin/lease records and fixed scalar slack. This is
// a separate conservative simultaneous logical role, not allocator/RSS.
pub(crate) const F64_EXPORT_PIN_LEDGER_ROLE_BYTES_V1: usize = size_of::<ContextInner>()
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<ReservationEntry>()
    + 2 * size_of::<PinEntry>()
    + 2 * size_of::<OwnerEntry>()
    + size_of::<OwnerInner<f64>>()
    + size_of::<ResourceContextV1>()
    + size_of::<JobBudgetV1>()
    + 2 * size_of::<DiskLeaseV1<'static>>()
    + 2 * size_of::<PinnedF64V1<'static>>()
    + 2 * size_of::<MutexGuard<'static, LedgerState>>()
    + 3 * size_of::<E>()
    + size_of::<ResourceContextSnapshotV1>()
    + size_of::<[u128; 8]>()
    + size_of::<[usize; 24]>();
const _: () = assert!(F64_EXPORT_PIN_LEDGER_ROLE_BYTES_V1 <= SHELL_BYTES as usize);

#[cfg(test)]
pub(super) fn resource_actual_typed_roles() -> (usize, usize) {
    (
        size_of::<OwnerInner<f64>>()
            + 2 * size_of::<usize>()
            + std::mem::align_of::<OwnerInner<f64>>(),
        size_of::<ContextInner>()
            + size_of::<ResolvedResourcePolicyV1>() * 2
            + size_of::<JobEntry>() * 2
            + size_of::<ReservationEntry>() * 2
            + size_of::<PinEntry>() * 2
            + size_of::<OwnerEntry>() * 2
            + size_of::<OwnerInner<f64>>()
            + size_of::<JobBudgetV1>()
            + size_of::<Reservation<'static>>()
            + size_of::<NativeBuffer<f64>>()
            + size_of::<Vec<f64>>() * 4
            + size_of::<F64Strategy<'static>>() * 2
            + size_of::<PreparedCopyPatch<'static, f64>>() * 2
            + size_of::<F64ElementRangeV1>()
            + size_of::<ScalarF64PatchV1>()
            + size_of::<F64VectorDescriptorV1>()
            + size_of::<E>() * 3
            + size_of::<F64ErrorV1>() * 2
            + size_of::<SourceBindingError>()
            + size_of::<AllocationReceiptV1>()
            + size_of::<F64AllocationReceiptV1>()
            + size_of::<NativeAllocation<f64>>()
            + size_of::<PinnedF64V1<'static>>() * 2
            + size_of::<[u128; 8]>()
            + size_of::<[usize; 24]>(),
    )
}

const _: () = assert!(
    size_of::<ContextInner>()
        + size_of::<ResolvedResourcePolicyV1>() * 2
        + size_of::<JobEntry>() * 2
        + size_of::<ReservationEntry>() * 2
        + size_of::<PinEntry>() * 2
        + size_of::<OwnerEntry>() * 2
        + size_of::<OwnerInner<f64>>()
        + size_of::<JobBudgetV1>()
        + size_of::<Reservation<'static>>()
        + size_of::<NativeBuffer<f64>>()
        + size_of::<Vec<f64>>() * 4
        + size_of::<F64Strategy<'static>>() * 2
        + size_of::<E>() * 3
        + size_of::<F64ErrorV1>() * 2
        + size_of::<AllocationReceiptV1>()
        + size_of::<F64AllocationReceiptV1>()
        + size_of::<F64IngressReceiptV1>()
        + size_of::<NativeAllocation<f64>>()
        + size_of::<PinnedF64V1<'static>>()
        + size_of::<[u128; 12]>()
        + size_of::<[usize; 28]>()
        <= SHELL_BYTES as usize
);
