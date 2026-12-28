//! Context metering seam for the shared symbolic traversal, not an analyzer.
//! Tariff V1: one logical credit per bounded shared-core action. Native group
//! admission, hashing and publication are separate caller-metered boundaries.
//! No public plan can be produced by this adapter.
#![allow(dead_code)]
use super::shared_kernel::{CoreMeter, Counter, IndexWord};
use super::{Co, G, Ph};
use crate::resource_context_v1::ledger_v1::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use crate::resource_context_v1::ledger_v1::{JobBudgetV1, ResourceLedgerErrorV1};
use std::marker::PhantomData;
use std::mem::size_of;
use std::sync::atomic::AtomicBool;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextMeterCodeV1 {
    Ledger(ResourceLedgerErrorV1),
    Core(&'static str),
    FillLimit,
    IndexWidth,
    Addressability,
    UpdateLimit,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextMeterErrorV1 {
    pub phase: Ph,
    pub group: Option<G>,
    pub coords: Co,
    pub code: ContextMeterCodeV1,
    pub need: Option<u128>,
    pub cap: Option<u128>,
    pub prepaid: u128,
    pub authorized: u128,
    pub fill: u64,
    pub updates: u128,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ContextCountTicketV1 {
    fill: u64,
    updates: u128,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ContextMeterReceiptV1 {
    pub(crate) work: WorkPrepayReceiptV1,
    pub(crate) fill: u64,
    pub(crate) updates: u128,
    pub(crate) completed: [u64; 11],
}

pub(crate) struct ContextPrepayMeterV1<'j, 'c, W: IndexWord> {
    work: WorkPrepayV1<'j, 'c>,
    phase: Ph,
    group: Option<G>,
    coords: Co,
    n: u64,
    max_fill: u64,
    max_updates: Option<u128>,
    fill: u64,
    updates: u128,
    completed: [u64; 11],
    width: PhantomData<W>,
}

fn counter_index(field: Counter) -> usize {
    match field {
        Counter::Mirrors => 0,
        Counter::Diagonals => 1,
        Counter::PermutationWritten => 2,
        Counter::PermutationVerified => 3,
        Counter::ParentVerified => 4,
        Counter::CountUnique => 5,
        Counter::EmitUnique => 6,
        Counter::LRowsVerified => 7,
        Counter::IncCounts => 8,
        Counter::IncWrites => 9,
        Counter::IncPairsVerified => 10,
    }
}

#[allow(clippy::result_large_err)] // fixed, allocation-free diagnostics
impl<'j, 'c, W: IndexWord> ContextPrepayMeterV1<'j, 'c, W> {
    pub(crate) fn new(
        job: &'j JobBudgetV1,
        cancel: &'c AtomicBool,
        n: u64,
        max_fill: u64,
        max_updates: Option<u128>,
    ) -> Result<Self, ContextMeterErrorV1> {
        let mut c = Self {
            work: WorkPrepayV1::new(job, cancel),
            phase: Ph::Admission,
            group: None,
            coords: Co::default(),
            n,
            max_fill,
            max_updates,
            fill: 0,
            updates: 0,
            completed: [0; 11],
            width: PhantomData,
        };
        c.barrier(0)?;
        if n == 0 {
            return Err(c.err("R_CONTEXT_SYMBOLIC_EMPTY"));
        }
        c.admit_fill(u128::from(n))?;
        c.admit_bytes(u128::from(n) + 1)?;
        Ok(c)
    }

    fn failure(
        &self,
        code: ContextMeterCodeV1,
        need: Option<u128>,
        cap: Option<u128>,
    ) -> ContextMeterErrorV1 {
        ContextMeterErrorV1 {
            phase: self.phase,
            group: self.group,
            coords: self.coords,
            code,
            need,
            cap,
            prepaid: self.work.receipt().prepaid,
            authorized: self.work.receipt().authorized,
            fill: self.fill,
            updates: self.updates,
        }
    }
    fn bound(
        &self,
        code: ContextMeterCodeV1,
        need: u128,
        cap: u128,
    ) -> Result<(), ContextMeterErrorV1> {
        if need > cap {
            Err(self.failure(code, Some(need), Some(cap)))
        } else {
            Ok(())
        }
    }
    fn admit_bytes(&self, elements: u128) -> Result<(), ContextMeterErrorV1> {
        let bytes = elements
            .checked_mul(size_of::<W>() as u128)
            .ok_or_else(|| self.overflow())?;
        let cap = (isize::MAX as u128)
            .min(usize::MAX as u128)
            .min(u64::MAX as u128);
        self.bound(ContextMeterCodeV1::Addressability, bytes, cap)
    }
    fn admit_fill(&self, fill: u128) -> Result<(), ContextMeterErrorV1> {
        self.bound(
            ContextMeterCodeV1::FillLimit,
            fill,
            u128::from(self.max_fill),
        )?;
        self.bound(
            ContextMeterCodeV1::IndexWidth,
            fill,
            u128::from(W::SENT.to_u64() - 1),
        )?;
        self.admit_bytes(fill)?;
        self.admit_bytes(2 * (fill - u128::from(self.n)))
    }

    pub(crate) fn barrier(&mut self, future_cost: u128) -> Result<(), ContextMeterErrorV1> {
        self.work
            .barrier(future_cost)
            .map_err(|e| self.failure(ContextMeterCodeV1::Ledger(e), e.need, e.cap))
    }
    pub(crate) fn additional_needed(&self, future_cost: u128) -> u128 {
        self.work.additional_needed(future_cost)
    }
    /// Caller-owned bounded hash/metadata/native action tariff, not part of the
    /// core's one-credit-per-action tariff. Native resource checks still apply.
    pub(crate) fn charge_extra(&mut self, cost: u64) -> Result<(), ContextMeterErrorV1> {
        self.work
            .charge(cost)
            .map_err(|e| self.failure(ContextMeterCodeV1::Ledger(e), e.need, e.cap))
    }
    pub(crate) fn receipt(&self) -> ContextMeterReceiptV1 {
        ContextMeterReceiptV1 {
            work: self.work.receipt(),
            fill: self.fill,
            updates: self.updates,
            completed: self.completed,
        }
    }
    pub(crate) fn seal(self) -> Result<ContextMeterReceiptV1, ContextMeterErrorV1> {
        let mut r = self.receipt();
        let err = self.failure(
            ContextMeterCodeV1::Core("R_CONTEXT_SYMBOLIC_SEAL"),
            None,
            None,
        );
        r.work = self.work.seal().map_err(|e| ContextMeterErrorV1 {
            code: ContextMeterCodeV1::Ledger(e),
            need: e.need,
            cap: e.cap,
            ..err
        })?;
        Ok(r)
    }
}

#[allow(clippy::result_large_err)]
impl<W: IndexWord> CoreMeter for ContextPrepayMeterV1<'_, '_, W> {
    type Error = ContextMeterErrorV1;
    type Total = u128;
    type CountTicket = ContextCountTicketV1;

    fn begin(&mut self, phase: Ph) -> Result<(), Self::Error> {
        self.phase = phase;
        self.group = None;
        self.coords = Co::default();
        self.barrier(0)
    }
    fn charge(&mut self, group: G, coords: Co) -> Result<(), Self::Error> {
        self.group = Some(group);
        self.coords = coords;
        // The actual shared kernel places this call before every bounded
        // traversal action. Within credit, no ledger mutex is acquired.
        #[cfg(test)]
        crate::resource_context_v1::ledger_v1::context_symbolic_core_observe(
            self.phase, group, coords, None,
        );
        self.charge_extra(1)?;
        #[cfg(test)]
        crate::resource_context_v1::ledger_v1::context_symbolic_core_observe(
            self.phase,
            group,
            coords,
            Some(self.work.receipt()),
        );
        Ok(())
    }
    fn identity(&self) -> Self::Error {
        self.err("R_A04_SPS_IDENTITY")
    }
    fn overflow(&self) -> Self::Error {
        self.err("R_A04_SPS_RESOURCE_OVERFLOW")
    }
    fn err(&self, code: &'static str) -> Self::Error {
        self.failure(ContextMeterCodeV1::Core(code), None, None)
    }
    fn bad_permutation(&mut self, raw: u64) -> Self::Error {
        self.coords.row = Some(raw);
        self.err("R_A04_SPS_PERMUTATION")
    }
    fn complete(&mut self, field: Counter) {
        // Each semantic counter is bounded by actual n, M, or admitted F.
        // No saturation or wrapping; a violation is an internal bug.
        let p = &mut self.completed[counter_index(field)];
        *p = p.checked_add(1).expect("bounded symbolic completion count");
    }
    fn completed(&self, field: Counter) -> u64 {
        self.completed[counter_index(field)]
    }
    fn start_count(&mut self, n: u64) {
        // Caller admits n before any shared traversal.
        assert_eq!(n, self.n, "symbolic admission/count dimension mismatch");
        self.fill = n;
        self.updates = 0;
    }
    fn counted_fill(&self) -> u64 {
        self.fill
    }
    fn prepare_count_unique(&mut self) -> Result<Self::CountTicket, Self::Error> {
        let next = u128::from(self.fill) + 1;
        self.admit_fill(next)?;
        Ok(ContextCountTicketV1 {
            fill: u64::try_from(next).map_err(|_| self.overflow())?,
            updates: self.updates,
        })
    }
    fn prepare_count_math(
        &mut self,
        mut ticket: Self::CountTicket,
        old_count: u64,
    ) -> Result<Self::CountTicket, Self::Error> {
        ticket.updates = self
            .updates
            .checked_add(u128::from(old_count))
            .ok_or_else(|| self.overflow())?;
        if let Some(cap) = self.max_updates {
            self.bound(ContextMeterCodeV1::UpdateLimit, ticket.updates, cap)?;
        }
        // No per-unique global preflight lock: the actual authorization already
        // consumed one finite prepaid credit. A caller checks whole-stage
        // non-escrow floors at explicit boundaries instead.
        Ok(ticket)
    }
    fn commit_count_unique(&mut self, ticket: Self::CountTicket) {
        self.fill = ticket.fill;
        self.updates = ticket.updates;
        self.complete(Counter::CountUnique);
    }
}

// This is only the adapter's live fixed metadata, not the full S2b role:
// the integrated caller must add the native draft, source authority and hash.
const _: () = assert!(
    size_of::<ContextPrepayMeterV1<'static, 'static, u32>>()
        + size_of::<ContextMeterErrorV1>()
        + size_of::<ContextMeterReceiptV1>()
        + size_of::<ContextCountTicketV1>()
        <= 1024
        && size_of::<ContextPrepayMeterV1<'static, 'static, u64>>()
            + size_of::<ContextMeterErrorV1>()
            + size_of::<ContextMeterReceiptV1>()
            + size_of::<ContextCountTicketV1>()
            <= 1024
);

#[cfg(test)]
#[path = "context_prepay_meter_tests.rs"]
mod tests;
