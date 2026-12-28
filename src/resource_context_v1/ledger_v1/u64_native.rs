//! Native U64 index vector, checked progression, and paid typed ingress.
use super::*;

#[derive(Clone)]
pub struct TrackedU64V1 {
    pub(super) inner: Arc<OwnerInner<u64>>,
}
pub struct PinnedU64V1<'j> {
    pub(super) job: &'j JobBudgetV1,
    pub(super) key: Key,
    pub(super) owner: TrackedU64V1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct U64VectorDescriptorV1 {
    pub owner: ResourceOwnerIdV1,
    pub shape: [u64; 2],
    pub logical_elements: u64,
    pub capacity_elements: u64,
    pub capacity_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct U64AllocationReceiptV1 {
    pub owner: ResourceOwnerIdV1,
    pub requested_elements: u64,
    pub requested_bytes: u64,
    pub actual_capacity_elements: u64,
    pub actual_capacity_bytes: u64,
    pub initialized_elements: u64,
    pub work_credits: u128,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct U64IngressReceiptV1 {
    pub allocation: U64AllocationReceiptV1,
    pub payload_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct U64ProgressionErrorV1 {
    pub index: u64,
    pub need: u128,
    pub cap: u128,
    pub requested_bytes: u128,
    pub actual_capacity_bytes: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum U64ErrorV1 {
    Ledger(ResourceLedgerErrorV1),
    Progression(U64ProgressionErrorV1),
}
fn wide_bytes(n: u64) -> u128 {
    n as u128 * size_of::<u64>() as u128
}
fn represented_bytes(wide: u128) -> R<u64> {
    let cap = (u64::MAX as u128)
        .min(usize::MAX as u128)
        .min(isize::MAX as u128);
    if wide > cap {
        Err(limit(C::Representation, D::ResidentBytes, None, wide, cap))
    } else {
        Ok(wide as u64)
    }
}
fn ledger_error(mut e: E, wide: u128, actual: Option<u64>) -> U64ErrorV1 {
    e.requested_capacity = u64::try_from(wide).ok();
    e.actual_capacity = actual;
    U64ErrorV1::Ledger(e)
}
impl TrackedU64V1 {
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
    pub fn descriptor(&self) -> U64VectorDescriptorV1 {
        let n = self.len();
        U64VectorDescriptorV1 {
            owner: self.owner_id(),
            shape: [n, 1],
            logical_elements: n,
            capacity_elements: self.capacity_elements(),
            capacity_bytes: self.capacity_bytes(),
        }
    }
}
impl PinnedU64V1<'_> {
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
    pub fn descriptor(&self) -> U64VectorDescriptorV1 {
        self.owner.descriptor()
    }
    pub fn as_slice(&self) -> &[u64] {
        self.owner
            .inner
            .bytes
            .as_deref()
            .expect("committed U64 owner")
    }
    pub fn share(&self) -> TrackedU64V1 {
        self.owner.clone()
    }
}
impl Drop for PinnedU64V1<'_> {
    fn drop(&mut self) {
        release_pin(self.job, self.key, self.owner_id(), self.capacity_bytes());
    }
}
enum U64Strategy<'a> {
    Progression { start: u64, step: u64 },
    Ingress(&'a [u64]),
}
impl NativeInitializer for U64Strategy<'_> {
    type Element = u64;
    type Failure = U64ErrorV1;
    fn ledger(e: E) -> U64ErrorV1 {
        U64ErrorV1::Ledger(e)
    }
    fn payload_floor(&self, requested_bytes: u64) -> Option<u64> {
        match self {
            Self::Progression { .. } => None,
            Self::Ingress(_) => Some(requested_bytes),
        }
    }
    fn initialize(
        self,
        job: &JobBudgetV1,
        values: &mut Vec<u64>,
        n: u64,
        _actual: u64,
        cancel: &AtomicBool,
    ) -> Result<(), U64ErrorV1> {
        match self {
            Self::Progression { start, step } => {
                initialize_progression(job, values, n, start, step, cancel)
            }
            Self::Ingress(input) => initialize_ingress(job, values, input, cancel),
        }
        .map_err(Self::ledger)
    }
}
fn initialize_progression(
    job: &JobBudgetV1,
    dest: &mut Vec<u64>,
    n: u64,
    start: u64,
    step: u64,
    cancel: &AtomicBool,
) -> R<()> {
    let mut output_offset = 0_u64;
    while output_offset < n {
        let elements = (n - output_offset).min(256);
        let work = 3 * elements as u128;
        #[cfg(test)]
        checkpoint(TestPoint::U64BeforeChunk {
            kind: U64ChunkKind::Progression,
            output_offset,
            elements,
            source_offset: None,
            work,
            payload: 0,
        });
        job.debit_work(work, cancel)?;
        #[cfg(test)]
        checkpoint(TestPoint::U64BeforeData {
            kind: U64ChunkKind::Progression,
            output_offset,
            elements,
            source_offset: None,
            work,
            payload: 0,
        });
        let end = output_offset + elements;
        for index in output_offset..end {
            // Monotone wide preflight proved every product and sum in range.
            let value = index
                .checked_mul(step)
                .and_then(|x| start.checked_add(x))
                .ok_or_else(invariant)?;
            #[cfg(test)]
            checkpoint(TestPoint::ActualU64ProgressionWrite { index });
            dest.push(value);
        }
        #[cfg(test)]
        checkpoint(TestPoint::U64AfterChunk {
            kind: U64ChunkKind::Progression,
            output_offset,
            elements,
            source_offset: None,
            work,
            payload: 0,
        });
        output_offset = end;
    }
    Ok(())
}
fn initialize_ingress(
    job: &JobBudgetV1,
    dest: &mut Vec<u64>,
    input: &[u64],
    cancel: &AtomicBool,
) -> R<()> {
    let n = input.len() as u64;
    let mut output_offset = 0_u64;
    while output_offset < n {
        let elements = (n - output_offset).min(256);
        let work = 2 * elements as u128;
        let payload = 8 * elements;
        #[cfg(test)]
        checkpoint(TestPoint::U64BeforeChunk {
            kind: U64ChunkKind::Ingress,
            output_offset,
            elements,
            source_offset: Some(output_offset),
            work,
            payload,
        });
        job.debit_ingress(work, payload, cancel)?;
        #[cfg(test)]
        checkpoint(TestPoint::U64BeforeData {
            kind: U64ChunkKind::Ingress,
            output_offset,
            elements,
            source_offset: Some(output_offset),
            work,
            payload,
        });
        let end = output_offset + elements;
        #[cfg(test)]
        checkpoint(TestPoint::ActualU64IngressCopy {
            offset: output_offset,
            elements,
        });
        dest.extend_from_slice(&input[output_offset as usize..end as usize]);
        #[cfg(test)]
        checkpoint(TestPoint::U64AfterChunk {
            kind: U64ChunkKind::Ingress,
            output_offset,
            elements,
            source_offset: Some(output_offset),
            work,
            payload,
        });
        output_offset = end;
    }
    Ok(())
}
impl JobBudgetV1 {
    pub fn pin_u64<'j>(&'j self, owner: &TrackedU64V1, cancel: &AtomicBool) -> R<PinnedU64V1<'j>> {
        let (key, owner) = self.pin_owner(&owner.inner, cancel)?;
        Ok(PinnedU64V1 {
            job: self,
            key,
            owner: TrackedU64V1 { inner: owner },
        })
    }
    fn u64_admission(
        &self,
        wide: u128,
        cancel: &AtomicBool,
    ) -> Result<MutexGuard<'_, LedgerState>, U64ErrorV1> {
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
    /// Checked unsigned affine progression. No wrapping, external array, or callback.
    pub fn allocate_u64_progression<'j>(
        &'j self,
        n: u64,
        start: u64,
        step: u64,
        cancel: &AtomicBool,
    ) -> Result<(PinnedU64V1<'j>, U64AllocationReceiptV1), U64ErrorV1> {
        let wide = wide_bytes(n);
        let s = self.u64_admission(wide, cancel)?;
        if n != 0 {
            let last = start as u128 + (n - 1) as u128 * step as u128;
            if last > u64::MAX as u128 {
                // Step is nonzero and first invalid index is within requested n.
                let index = (u64::MAX - start) / step + 1;
                let need = start as u128 + index as u128 * step as u128;
                return Err(U64ErrorV1::Progression(U64ProgressionErrorV1 {
                    index,
                    need,
                    cap: u64::MAX as u128,
                    requested_bytes: wide,
                    actual_capacity_bytes: None,
                }));
            }
        }
        let bytes = represented_bytes(wide).map_err(|e| ledger_error(e, wide, None))?;
        drop(s);
        self.allocate_u64_inner(
            n,
            bytes,
            3 * n as u128,
            U64Strategy::Progression { start, step },
            cancel,
        )
    }
    /// Imports a borrowed external slice by paid transfer to a distinct native
    /// owner. The source backing capacity/ownership is outside this ledger.
    pub fn import_u64<'j>(
        &'j self,
        input: &[u64],
        cancel: &AtomicBool,
    ) -> Result<(PinnedU64V1<'j>, U64IngressReceiptV1), U64ErrorV1> {
        let n = input.len() as u64;
        let wide = wide_bytes(n);
        let s = self.u64_admission(wide, cancel)?;
        let bytes = represented_bytes(wide).map_err(|e| ledger_error(e, wide, None))?;
        drop(s);
        let (pin, allocation) =
            self.allocate_u64_inner(n, bytes, 2 * n as u128, U64Strategy::Ingress(input), cancel)?;
        Ok((
            pin,
            U64IngressReceiptV1 {
                allocation,
                payload_bytes: bytes,
            },
        ))
    }
    fn allocate_u64_inner(
        &self,
        n: u64,
        bytes: u64,
        work: u128,
        strategy: U64Strategy<'_>,
        cancel: &AtomicBool,
    ) -> Result<(PinnedU64V1<'_>, U64AllocationReceiptV1), U64ErrorV1> {
        let mut actual = None;
        let out = self
            .allocate_transaction(n, bytes, work, strategy, cancel, &mut actual)
            .map_err(|e| match e {
                U64ErrorV1::Ledger(e) => ledger_error(e, bytes as u128, actual),
                other => other,
            })?;
        let r = out.receipt;
        Ok((
            PinnedU64V1 {
                job: self,
                key: out.key,
                owner: TrackedU64V1 { inner: out.owner },
            },
            U64AllocationReceiptV1 {
                owner: r.owner,
                requested_elements: n,
                requested_bytes: r.requested_bytes,
                actual_capacity_elements: r.actual_capacity_bytes / 8,
                actual_capacity_bytes: r.actual_capacity_bytes,
                initialized_elements: n,
                work_credits: r.work_credits,
            },
        ))
    }
}
const _: () = assert!(
    size_of::<OwnerInner<u64>>() + 2 * size_of::<usize>() + std::mem::align_of::<OwnerInner<u64>>()
        <= OWNER_SHELL_BYTES as usize
);
// U64 ingress/progression transaction: context, exact slot/accounting record
// copies, native owner/buffer and result, strategy/receipt/error, and combined
// work+payload debit scalar/control roles. No caller-owned input storage.
const _: () = assert!(
    size_of::<ContextInner>()
        + size_of::<ResolvedResourcePolicyV1>() * 2
        + size_of::<JobEntry>() * 2
        + size_of::<ReservationEntry>() * 2
        + size_of::<PinEntry>() * 2
        + size_of::<OwnerEntry>() * 2
        + size_of::<OwnerInner<u64>>()
        + size_of::<JobBudgetV1>()
        + size_of::<Reservation<'static>>()
        + size_of::<NativeBuffer<u64>>()
        + size_of::<Vec<u64>>() * 4
        + size_of::<U64Strategy<'static>>() * 2
        + size_of::<E>() * 3
        + size_of::<U64ErrorV1>() * 2
        + size_of::<U64ProgressionErrorV1>()
        + size_of::<AllocationReceiptV1>()
        + size_of::<U64AllocationReceiptV1>()
        + size_of::<U64IngressReceiptV1>()
        + size_of::<NativeAllocation<u64>>()
        + size_of::<PinnedU64V1<'static>>() * 2
        + size_of::<[u128; 12]>()
        + size_of::<[usize; 28]>()
        <= SHELL_BYTES as usize
);
