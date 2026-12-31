//! Versioned, bounded, private work prepayment for one operation.
//!
//! Credits are irrevocably paid against the real context/job ledger. An action
//! authorization consumes local credit; it is not a claim that the action
//! completed successfully. Only unpublished operation-local mutation is allowed
//! between barriers. Before native admission or publication, check the ledger
//! again. No refund is issued on failure, cancellation, finish, or drop.
// Until the scalable symbolic adapter is integrated, this internal capability
// is exercised by focused tests rather than a public solver entry point.
#![allow(dead_code)]
use super::*;

pub(crate) const WORK_PREPAY_QUANTUM_V1: u64 = 4096;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkPrepayReceiptV1 {
    pub prepaid: u128,
    pub authorized: u128,
    pub unused: u64,
    pub actions: u128,
    /// Successful grant transactions, each under one actual ledger lock.
    pub refills: u128,
    /// Successful no-debit barrier transactions, each under one actual lock.
    pub barriers: u128,
}

/// A non-cloneable, job-borrowed local credit pool. Do not share a lease
/// between concurrent operations: each operation obtains its own pool.
pub(crate) struct WorkPrepayV1<'j, 'c> {
    job: &'j JobBudgetV1,
    cancel: &'c AtomicBool,
    receipt: WorkPrepayReceiptV1,
    ceiling: Option<u128>,
}

impl<'j, 'c> WorkPrepayV1<'j, 'c> {
    pub(crate) fn new(job: &'j JobBudgetV1, cancel: &'c AtomicBool) -> Self {
        Self {
            job,
            cancel,
            receipt: WorkPrepayReceiptV1::default(),
            ceiling: None,
        }
    }

    /// V2 precise known-operation ceiling: no speculative paid tail beyond
    /// this operation's complete exact tariff. Existing unbounded pools unchanged.
    pub(crate) fn with_ceiling(
        job: &'j JobBudgetV1,
        cancel: &'c AtomicBool,
        ceiling: u128,
    ) -> Self {
        Self {
            job,
            cancel,
            receipt: WorkPrepayReceiptV1::default(),
            ceiling: Some(ceiling),
        }
    }
    /// Extend an exact operation ceiling only when a paid input read
    /// discovers additional bounded work. This grants no credits; the
    /// subsequent actual charge still checks the real budget.
    pub(crate) fn extend_ceiling(&mut self, additional: u64) -> R<()> {
        check_cancel(self.cancel)?;
        let ceiling = self.ceiling.ok_or_else(invariant)?;
        let next = ceiling
            .checked_add(u128::from(additional))
            .ok_or_else(invariant)?;
        self.ceiling = Some(next);
        Ok(())
    }
    pub(crate) fn receipt(&self) -> WorkPrepayReceiptV1 {
        self.receipt
    }

    /// The part of a prospective work floor that is not already prepaid.
    /// Floors are not escrow. The later true native admission rechecks its
    /// adjusted floor against actual current context/job budgets.
    pub(crate) fn additional_needed(&self, future_cost: u128) -> u128 {
        future_cost.saturating_sub(u128::from(self.receipt.unused))
    }

    /// Check current health, job and the unpaid portion of a future floor.
    /// No work, owner, slot, or other resource debit occurs here.
    pub(crate) fn barrier(&mut self, future_cost: u128) -> R<()> {
        let next = self.receipt.barriers.checked_add(1).ok_or_else(invariant)?;
        let s = self.job.ctx.admission(self.cancel)?;
        let job = s.job(self.job.key)?;
        if self
            .ceiling
            .is_some_and(|cap| future_cost > cap.saturating_sub(self.receipt.authorized))
        {
            return Err(invariant());
        }
        s.work(job, self.additional_needed(future_cost), &s.active_policy)?;
        self.receipt.barriers = next;
        Ok(())
    }

    /// Check before every bounded actual action. Within already-paid credit,
    /// only the cancellation flag and local counters are touched. Refill is
    /// one atomic grant-and-authorization; cancellation after a successful
    /// authorization may allow that one action, but not the next one.
    pub(crate) fn charge(&mut self, cost: u64) -> R<()> {
        check_cancel(self.cancel)?;
        if cost == 0 {
            return Err(limit(C::InvalidRequest, D::WorkCredits, None, 1, 0));
        }
        if cost > WORK_PREPAY_QUANTUM_V1 {
            return Err(limit(
                C::InvalidRequest,
                D::WorkCredits,
                None,
                u128::from(cost),
                u128::from(WORK_PREPAY_QUANTUM_V1),
            ));
        }
        if let Some(cap) = self.ceiling
            && u128::from(cost)
                > cap
                    .checked_sub(self.receipt.authorized)
                    .ok_or_else(invariant)?
        {
            return Err(invariant());
        }
        if self.receipt.unused >= cost {
            let authorized = self
                .receipt
                .authorized
                .checked_add(u128::from(cost))
                .ok_or_else(invariant)?;
            let actions = self.receipt.actions.checked_add(1).ok_or_else(invariant)?;
            self.receipt.unused -= cost;
            self.receipt.authorized = authorized;
            self.receipt.actions = actions;
            return Ok(());
        }
        // No action or new credit is authorized if even its missing part
        // cannot be admitted. Existing unused credit is not consumed on a
        // failed refill, so a smaller subsequent action can still use it.
        let missing = u128::from(cost - self.receipt.unused);
        let mut s = self.job.ctx.admission(self.cancel)?;
        let job = s.job(self.job.key)?;
        let policy = s.active_policy;
        s.work(job, missing, &policy)?;
        // Positive minimum admission above proves both subtractions valid.
        let global_remaining = policy.project_limits.work_credits - s.work;
        let job_remaining = job.limits.work_credits - job.stats.work_spent;
        let operation_remaining = match self.ceiling {
            Some(cap) => cap
                .checked_sub(self.receipt.prepaid)
                .ok_or_else(invariant)?,
            None => u128::MAX,
        };
        let grant = u128::from(WORK_PREPAY_QUANTUM_V1 - self.receipt.unused)
            .min(global_remaining)
            .min(job_remaining)
            .min(operation_remaining);
        let (global, local) = s.work(job, grant, &policy)?;
        // Exact global/job overflow and cap precedence is now established.
        // Every fallible local computation precedes the true ledger mutation.
        let authorized = self
            .receipt
            .authorized
            .checked_add(u128::from(cost))
            .ok_or_else(invariant)?;
        let actions = self.receipt.actions.checked_add(1).ok_or_else(invariant)?;
        let prepaid = self
            .receipt
            .prepaid
            .checked_add(grant)
            .ok_or_else(invariant)?;
        let refills = self.receipt.refills.checked_add(1).ok_or_else(invariant)?;
        let unused = u64::try_from(grant)
            .map_err(|_| invariant())?
            .checked_add(self.receipt.unused)
            .and_then(|v| v.checked_sub(cost))
            .ok_or_else(invariant)?;
        if unused >= WORK_PREPAY_QUANTUM_V1
            || grant < missing
            || prepaid.checked_sub(authorized) != Some(u128::from(unused))
        {
            s.health = H::InvariantUnavailable;
            return Err(invariant());
        }
        item_mut(&mut s.jobs, self.job.key)
            .ok_or_else(invariant)?
            .stats
            .work_spent = local;
        s.work = global;
        self.receipt = WorkPrepayReceiptV1 {
            prepaid,
            authorized,
            unused,
            actions,
            refills,
            barriers: self.receipt.barriers,
        };
        Ok(())
    }

    /// Final no-debit live/cancel check before committing a private result.
    /// The caller must still use the actual native/owner commit transaction;
    /// no fallible prepayment action is permitted after that commit.
    pub(crate) fn seal(mut self) -> R<WorkPrepayReceiptV1> {
        self.barrier(0)?;
        Ok(self.receipt)
    }
}

// Operation-local logical control role, not a stack/RSS measurement. The
// eventual caller must include the whole lease in its own aggregate proof.
const _: () = assert!(
    size_of::<ContextInner>()
        + size_of::<JobBudgetV1>()
        + size_of::<WorkPrepayV1<'static, 'static>>()
        + size_of::<WorkPrepayReceiptV1>() * 2
        + size_of::<ResolvedResourcePolicyV1>()
        + size_of::<JobEntry>() * 2
        + size_of::<E>() * 2
        + size_of::<[u128; 12]>()
        + size_of::<[usize; 16]>()
        <= SHELL_BYTES as usize
);

#[cfg(test)]
#[path = "work_prepay_tests.rs"]
mod tests;
