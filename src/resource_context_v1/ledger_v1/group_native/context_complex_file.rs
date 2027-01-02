//! Atomic planar binary64 ingress. Two final owners, one group commit.
use super::super::f64_file::FileWordsInitializer;
use super::*;
use std::fs::File;
const TABLE: [RoleSpec; 2] = [RoleSpec::new(NativePrimitive::F64, true); 2];
fn op<const FFT: bool>(plane: usize) -> RoleOp {
    RoleOp {
        lane: if FFT { Lane::Fft } else { Lane::ComplexFile },
        role: plane,
    }
}
pub(super) struct Draft<'j, const FFT: bool = false> {
    res: PhaseReservation<'j, 2>,
    pub(super) raws: [Option<NativeBuffer<f64>>; 2],
    pending: [Option<Arc<OwnerInner<f64>>>; 2],
}
impl<const FFT: bool> Drop for Draft<'_, FFT> {
    fn drop(&mut self) {
        if self.res.active != 0 {
            for i in 0..2 {
                drop_shared(op::<FFT>(i), &mut self.raws[i], &mut self.pending[i]);
            }
            let _ = self.res.release_roles(self.res.active);
        }
    }
}
impl<'j, const FFT: bool> Draft<'j, FFT> {
    #[inline(always)]
    pub(super) fn new(job: &'j JobBudgetV1) -> Self {
        Self {
            res: PhaseReservation::new(job, &TABLE),
            raws: [None, None],
            pending: [None, None],
        }
    }
    #[inline(always)]
    pub(super) fn admit<const PAYLOAD: bool>(
        &mut self,
        n: u64,
        work: u128,
        cancel: &AtomicBool,
    ) -> Result<(), StageFailure> {
        self.res
            .admit_stage_checked::<2, 2, PAYLOAD>([0, 1], [n, n], work, cancel)
    }
    #[inline(always)]
    pub(super) fn allocate(
        &mut self,
        cancel: &AtomicBool,
    ) -> Result<[u64; 2], (usize, RoleFailure)> {
        let mut caps = [0; 2];
        for (plane, cap) in caps.iter_mut().enumerate() {
            *cap = allocate_shared(&self.res, op::<FFT>(plane), &mut self.raws[plane], cancel)
                .map_err(|e| (plane, e))?
                .1;
        }
        Ok(caps)
    }
    #[inline(always)]
    pub(super) fn prepare(
        &mut self,
        caps: [u64; 2],
        cancel: &AtomicBool,
    ) -> Result<(), (usize, RoleFailure)> {
        for (plane, cap) in caps.into_iter().enumerate() {
            prepare_shared(
                &self.res,
                op::<FFT>(plane),
                &mut self.raws[plane],
                &mut self.pending[plane],
                Some(cap),
                cancel,
            )
            .map_err(|e| (plane, e))?;
        }
        Ok(())
    }
    #[inline(always)]
    pub(super) fn commit(
        &mut self,
        cancel: &AtomicBool,
        mut observe: impl FnMut(bool),
    ) -> R<[PinnedF64V1<'j>; 2]> {
        let [a, b] = &mut self.pending;
        let a = a.as_mut().and_then(Arc::get_mut).ok_or_else(invariant)?;
        let b = b.as_mut().and_then(Arc::get_mut).ok_or_else(invariant)?;
        observe(false);
        let [ka, kb] = self.res.commit_set(
            [
                PendingCommitMember::from_unique(0, a),
                PendingCommitMember::from_unique(1, b),
            ],
            cancel,
        )?;
        observe(true);
        let [a, b] = self
            .pending
            .each_mut()
            .map(|a| a.take().expect("committed plane"));
        Ok([
            PinnedF64V1 {
                job: self.res.job,
                key: ka,
                owner: TrackedF64V1 { inner: a },
            },
            PinnedF64V1 {
                job: self.res.job,
                key: kb,
                owner: TrackedF64V1 { inner: b },
            },
        ])
    }
}
impl JobBudgetV1 {
    pub(crate) fn import_c64_file_with_header<'j>(
        &'j self,
        file: &mut File,
        n: u64,
        header_len: u64,
        cancel: &AtomicBool,
    ) -> Result<[PinnedF64V1<'j>; 2], FileF64Error> {
        use FileF64Error as Fault;
        if !(16..=80).contains(&header_len) || !header_len.is_multiple_of(8) {
            return Err(Fault::Format(8));
        }
        let bytes = n
            .checked_mul(8)
            .filter(|b| *b <= isize::MAX as u64)
            .ok_or(Fault::Format(16))?;
        let _payload = bytes
            .checked_mul(2)
            .filter(|b| b.checked_add(header_len).is_some())
            .ok_or(Fault::Format(16))?;
        let mut d = Draft::<false>::new(self);
        d.admit::<true>(n, u128::from(n) * 6, cancel)
            .map_err(|e| Fault::Ledger(e.error))?;
        let caps = d
            .allocate(cancel)
            .map_err(|(_, e)| Fault::Ledger(e.error))?;
        FileWordsInitializer::<f64, false, true> {
            file,
            offset: header_len,
            word: std::marker::PhantomData,
        }
        .initialize(
            self,
            d.raws[0].as_mut().expect("allocated real").get_mut(),
            n,
            caps[0],
            cancel,
        )?;
        FileWordsInitializer::<f64, true, true> {
            file,
            offset: header_len + bytes,
            word: std::marker::PhantomData,
        }
        .initialize(
            self,
            d.raws[1].as_mut().expect("allocated imag").get_mut(),
            n,
            caps[1],
            cancel,
        )
        .map_err(|e| match e {
            Fault::Nonfinite { index, bits } => Fault::Nonfinite {
                index: n + index,
                bits,
            },
            other => other,
        })?;
        d.prepare(caps, cancel)
            .map_err(|(_, e)| Fault::Ledger(e.error))?;
        d.commit(cancel, |committed| {
            #[cfg(test)]
            if committed {
                checkpoint(TestPoint::NativeComplexFileAfterCommit {});
            } else {
                checkpoint(TestPoint::NativeComplexFileBeforeCommit {});
            }
            #[cfg(not(test))]
            let _ = committed;
        })
        .map_err(Fault::Ledger)
    }
}
// Actual disjoint ingress/commit/rollback local images, one shared decoder buffer.
const BASE: usize = size_of::<Draft<'static>>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&mut File>()
    + size_of::<&AtomicBool>()
    + 4 * size_of::<u64>()
    + size_of::<[u64; 2]>()
    + size_of::<Result<[PinnedF64V1<'static>; 2], FileF64Error>>();
const DECODE: usize = size_of::<FileWordsInitializer<'static, f64, true, true>>()
    + size_of::<[u8; 2048]>()
    + size_of::<&mut Vec<f64>>()
    + size_of::<[u64; 8]>()
    + 4 * size_of::<usize>()
    + 2 * size_of::<FileF64Error>()
    + size_of::<Result<usize, std::io::Error>>();
const GROUP: usize = size_of::<RoleOp>()
    + 2 * size_of::<RoleRecord>()
    + 2 * size_of::<ReservationEntry>()
    + 2 * size_of::<OwnerEntry>()
    + 2 * size_of::<PinEntry>()
    + size_of::<StageFailure>()
    + size_of::<RoleFailure>()
    + 2 * size_of::<[Key; 2]>()
    + size_of::<[PendingCommitMember<'static>; 2]>()
    + size_of::<[CommitKeyRecord; 2]>()
    + 2 * size_of::<&mut OwnerInner<f64>>()
    + size_of::<[Option<(Key, Key)>; 2]>()
    + size_of::<[usize; 2]>()
    + 2 * size_of::<[u64; 2]>()
    + size_of::<Result<[Key; 2], E>>()
    + size_of::<Result<(u64, u64), RoleFailure>>()
    + 2 * size_of::<Option<&mut OwnerInner<f64>>>()
    + size_of::<u128>()
    + size_of::<&LedgerState>();

// The shared pair helper's actual return alternatives replace old inline
// stage/role return locals. The former group role already priced both
// disjoint stage and role error records and a native allocation Result.
const PAIR_HELPER_ROLE: usize = size_of::<Result<[u64; 2], (usize, RoleFailure)>>()
    + size_of::<&mut Draft<'static>>()
    + size_of::<&AtomicBool>();
const PAIR_HELPER_PREPAID_ROLE: usize = size_of::<StageFailure>()
    + size_of::<RoleFailure>()
    + size_of::<Result<(u64, u64), RoleFailure>>();
const _: () = assert!(PAIR_HELPER_ROLE <= PAIR_HELPER_PREPAID_ROLE);
const _: () = assert!(
    size_of::<Result<(), (usize, RoleFailure)>>()
        <= size_of::<Result<[u64; 2], (usize, RoleFailure)>>()
);
const _: () = assert!(
    size_of::<R<[PinnedF64V1; 2]>>() <= size_of::<Result<[PinnedF64V1; 2], FileF64Error>>()
);
pub(crate) const COMPLEX_FILE_METADATA_ROLE: usize =
    BASE + F64_NATIVE_ROLE_BYTES_V1 + if DECODE > GROUP { DECODE } else { GROUP };
const _: () = assert!(COMPLEX_FILE_METADATA_ROLE <= SHELL_BYTES as usize);

#[cfg(test)]
#[path = "n7e1_complex_exact_lower_roles_r.rs"]
mod n7e1_complex_exact_lower_roles_r;
