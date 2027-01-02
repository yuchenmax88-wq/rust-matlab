//! Atomic planar binary64 ingress. Two final owners, one group commit.
use super::super::f64_file::FileWordsInitializer;
use super::*;
use std::fs::File;
const TABLE: [RoleSpec; 2] = [RoleSpec::new(NativePrimitive::F64, true); 2];
fn op(plane: usize) -> RoleOp {
    RoleOp {
        lane: Lane::ComplexFile,
        role: plane,
    }
}
struct Draft<'j> {
    res: PhaseReservation<'j, 2>,
    raws: [Option<NativeBuffer<f64>>; 2],
    pending: [Option<Arc<OwnerInner<f64>>>; 2],
}
impl Drop for Draft<'_> {
    fn drop(&mut self) {
        if self.res.active != 0 {
            for i in 0..2 {
                drop_shared(op(i), &mut self.raws[i], &mut self.pending[i]);
            }
            let _ = self.res.release_roles(self.res.active);
        }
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
        let mut d = Draft {
            res: PhaseReservation::new(self, &TABLE),
            raws: [None, None],
            pending: [None, None],
        };
        d.res
            .admit_stage_checked::<2, 2, true>([0, 1], [n, n], u128::from(n) * 6, cancel)
            .map_err(|e| Fault::Ledger(e.error))?;
        let mut caps = [0; 2];
        for (plane, cap) in caps.iter_mut().enumerate() {
            *cap = allocate_shared(&d.res, op(plane), &mut d.raws[plane], cancel)
                .map_err(|e| Fault::Ledger(e.error))?
                .1;
        }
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
        for (plane, cap) in caps.into_iter().enumerate() {
            prepare_shared(
                &d.res,
                op(plane),
                &mut d.raws[plane],
                &mut d.pending[plane],
                Some(cap),
                cancel,
            )
            .map_err(|e| Fault::Ledger(e.error))?;
        }
        let [a, b] = &mut d.pending;
        let a = a
            .as_mut()
            .and_then(Arc::get_mut)
            .ok_or_else(|| Fault::Ledger(invariant()))?;
        let b = b
            .as_mut()
            .and_then(Arc::get_mut)
            .ok_or_else(|| Fault::Ledger(invariant()))?;
        #[cfg(test)]
        checkpoint(TestPoint::NativeComplexFileBeforeCommit {});
        let [ka, kb] = d
            .res
            .commit_set(
                [
                    PendingCommitMember::from_unique(0, a),
                    PendingCommitMember::from_unique(1, b),
                ],
                cancel,
            )
            .map_err(Fault::Ledger)?;
        #[cfg(test)]
        checkpoint(TestPoint::NativeComplexFileAfterCommit {});
        let [a, b] = d
            .pending
            .each_mut()
            .map(|a| a.take().expect("committed plane"));
        Ok([
            PinnedF64V1 {
                job: self,
                key: ka,
                owner: TrackedF64V1 { inner: a },
            },
            PinnedF64V1 {
                job: self,
                key: kb,
                owner: TrackedF64V1 { inner: b },
            },
        ])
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

pub(crate) const COMPLEX_FILE_METADATA_ROLE: usize =
    BASE + F64_NATIVE_ROLE_BYTES_V1 + if DECODE > GROUP { DECODE } else { GROUP };
const _: () = assert!(COMPLEX_FILE_METADATA_ROLE <= SHELL_BYTES as usize);

#[cfg(test)]
#[path = "n7e1_complex_exact_lower_roles_r.rs"]
mod n7e1_complex_exact_lower_roles_r;
