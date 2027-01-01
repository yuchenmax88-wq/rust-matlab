//! Actual scoped typed row scratch. The rows borrow programs; they are not
//! native numeric elements or independent owners.
use super::*;
type Row<'a, 'j> = NativeMnaAdaptiveBeGuardTransitionRosterRowV1<'a, 'j>;
const ROW_SCRATCH: [RoleSpec; 1] = [RoleSpec::new(NativePrimitive::U8, false)];
pub(in crate::resource_context_v1::ledger_v1) type EventPlanRows<'a, 'j> =
    ScopedPlanRows<'j, Row<'a, 'j>>;
pub(in crate::resource_context_v1::ledger_v1) struct ScopedPlanRows<'j, T> {
    rows: Option<Vec<T>>,
    res: PhaseReservation<'j, 1>,
    requested: u64,
    actual: u64,
    count: u64,
}
#[cfg(test)]
std::thread_local! {
    pub(in crate::resource_context_v1::ledger_v1) static TEST_EVENT_PLAN_ROWS_RESERVE_EXTRA:
        std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
impl<'j, T> ScopedPlanRows<'j, T> {
    pub(in crate::resource_context_v1::ledger_v1) fn new(
        job: &'j JobBudgetV1,
        count: u64,
        cancel: &AtomicBool,
    ) -> R<Self> {
        if size_of::<T>() == 0 {
            return Err(invariant());
        }
        let requested = u64::try_from(u128::from(count) * size_of::<T>() as u128)
            .map_err(|_| situated(C::Representation, Some(D::ResidentBytes), None))?;
        let mut draft = Self {
            rows: Some(Vec::new()),
            res: PhaseReservation::new(job, &ROW_SCRATCH),
            requested,
            actual: 0,
            count,
        };
        if count == 0 {
            return Ok(draft);
        }
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsEventPlanRowsBeforeAdmit {
            requested_bytes: requested,
        });
        draft
            .res
            .admit_stage::<1, 0>([0], [requested], u128::from(count), cancel)
            .map_err(|failure| allocation(failure.error, requested, None))?;
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsEventPlanRowsBeforeNative {
            requested_bytes: requested,
        });
        draft
            .res
            .before_native(0, cancel)
            .map_err(|e| allocation(e, requested, None))?;
        let n = usize::try_from(count).map_err(|_| invariant())?;
        #[cfg(test)]
        let n = TEST_EVENT_PLAN_ROWS_RESERVE_EXTRA
            .with(|extra| n.checked_add(extra.get()))
            .ok_or_else(invariant)?;
        let rows = draft.rows.as_mut().expect("live row draft");
        rows.try_reserve_exact(n).map_err(|_| {
            allocation(
                situated(C::Alloc, Some(D::ResidentBytes), None),
                requested,
                None,
            )
        })?;
        let reported = rows.capacity() as u128 * size_of::<T>() as u128;
        let actual = u64::try_from(reported).ok();
        draft.actual = actual.unwrap_or(0);
        #[cfg(test)]
        if let Some(actual_capacity_bytes) = actual {
            checkpoint(TestPoint::NativePhysicsEventPlanRowsAfterNative {
                requested_bytes: requested,
                actual_capacity_bytes,
            });
        }
        // Inspect the returned capacity even when cancellation arose during
        // the native return checkpoint.
        draft
            .res
            .inspect_actual(0, reported)
            .map_err(|e| allocation(e, requested, actual))?;
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsEventPlanRowsAfterActual {
            actual_capacity_bytes: draft.actual,
        });
        check_cancel(cancel).map_err(|e| allocation(e, requested, actual))?;
        Ok(draft)
    }
    pub(in crate::resource_context_v1::ledger_v1) fn push(
        &mut self,
        row: T,
        cancel: &AtomicBool,
    ) -> R<()> {
        let rows = self.rows.as_mut().expect("live row draft");
        let index = rows.len() as u64;
        if index >= self.count || rows.len() >= rows.capacity() {
            return Err(invariant());
        }
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsEventPlanRowsBeforePush { index });
        self.res.job.debit_work(1, cancel)?;
        check_cancel(cancel)?;
        rows.push(row);
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsEventPlanRowsAfterPush { index });
        Ok(())
    }
    pub(in crate::resource_context_v1::ledger_v1) fn as_slice(&self) -> &[T] {
        self.rows.as_deref().expect("live row draft")
    }
    pub(in crate::resource_context_v1::ledger_v1) fn requested_bytes(&self) -> u64 {
        self.requested
    }
    pub(in crate::resource_context_v1::ledger_v1) fn actual_capacity_bytes(&self) -> u64 {
        self.actual
    }
}
impl<T> Drop for ScopedPlanRows<'_, T> {
    fn drop(&mut self) {
        // PhaseReservation itself has no Drop. Actual destruction first.
        drop(self.rows.take());
        if self.res.active != 0 {
            #[cfg(test)]
            checkpoint(TestPoint::NativePhysicsEventPlanRowsAfterVecDrop {
                actual_capacity_bytes: self.actual,
            });
            if self.res.release_roles(self.res.active).is_ok() {
                #[cfg(test)]
                checkpoint(TestPoint::NativePhysicsEventPlanRowsAfterRelease {
                    actual_capacity_bytes: self.actual,
                });
            }
        }
    }
}
pub(in crate::resource_context_v1::ledger_v1) const fn scoped_plan_rows_role<T>() -> usize {
    size_of::<ScopedPlanRows<T>>()
        + size_of::<RoleRecord>()
        + size_of::<StageFailure>()
        + size_of::<MutexGuard<'static, LedgerState>>()
        + size_of::<ReservationEntry>() * 2
        + size_of::<JobEntry>() * 2
        + size_of::<RoleSpec>()
        + size_of::<T>()
        + size_of::<Option<u64>>()
        + size_of::<u128>()
        + size_of::<Result<(), E>>()
        + size_of::<std::collections::TryReserveError>()
}
pub(in crate::resource_context_v1::ledger_v1) const EVENT_PLAN_ROWS_ROLE: usize =
    scoped_plan_rows_role::<Row>();
