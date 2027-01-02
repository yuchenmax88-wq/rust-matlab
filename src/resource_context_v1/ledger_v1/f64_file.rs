//! Direct streaming finite binary64 file ingress through the shared ledger.
//! Fixed header is read by the caller before admission. Numeric words are
//! individually decoded into the actual allocated native owner; no staging Vec.
use super::*;
use std::{fs::File, io::Read};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FileF64Error {
    Ledger(ResourceLedgerErrorV1),
    Format(u64),
    Io(u64),
    Nonfinite { index: u64, bits: u64 },
}
trait FileWord: NativeElement {
    const WORK: u64;
    const IS_F64: bool;
    fn decode(bits: u64, index: u64) -> Result<Self, FileF64Error>;
}
impl FileWord for f64 {
    const WORK: u64 = 3;
    const IS_F64: bool = true;
    fn decode(bits: u64, index: u64) -> Result<Self, FileF64Error> {
        let value = f64::from_bits(bits);
        if !value.is_finite() {
            return Err(FileF64Error::Nonfinite { index, bits });
        }
        Ok(value)
    }
}
impl FileWord for u64 {
    const WORK: u64 = 2;
    const IS_F64: bool = false;
    fn decode(bits: u64, _index: u64) -> Result<Self, FileF64Error> {
        Ok(bits)
    }
}
pub(super) struct FileWordsInitializer<'a, T, const FINAL: bool, const OBSERVED: bool> {
    pub(super) file: &'a mut File,
    pub(super) offset: u64,
    pub(super) word: std::marker::PhantomData<T>,
}
impl<T: FileWord, const FINAL: bool, const OBSERVED: bool> NativeInitializer
    for FileWordsInitializer<'_, T, FINAL, OBSERVED>
{
    type Element = T;
    type Failure = FileF64Error;
    fn ledger(e: E) -> Self::Failure {
        FileF64Error::Ledger(e)
    }
    fn payload_floor(&self, bytes: u64) -> Option<u64> {
        Some(bytes)
    }
    fn initialize(
        self,
        job: &JobBudgetV1,
        dest: &mut Vec<T>,
        n: u64,
        _: u64,
        cancel: &AtomicBool,
    ) -> Result<(), Self::Failure> {
        let mut i = 0;
        while i < n {
            let count = (n - i).min(256);
            job.debit_ingress(u128::from(count) * u128::from(T::WORK), count * 8, cancel)
                .map_err(Self::ledger)?;
            #[cfg(test)]
            if OBSERVED {
                checkpoint(TestPoint::NativePhysicsBeforeFileRead {
                    offset: self.offset + i * 8,
                    words: count,
                    is_f64: T::IS_F64,
                });
            }
            let _ = (OBSERVED, T::IS_F64);
            let mut raw = [0u8; 2048];
            let limit = count as usize * 8;
            let mut at = 0usize;
            let mut decoded = 0usize;
            while at < limit {
                check_cancel(cancel).map_err(Self::ledger)?;
                let off = self.offset + i * 8 + at as u64;
                let read = self.file.read(&mut raw[at..limit]);
                check_cancel(cancel).map_err(Self::ledger)?;
                let got = read.map_err(|_| FileF64Error::Io(off))?;
                if got == 0 {
                    return Err(FileF64Error::Format(off));
                }
                at += got;
                // Consume only complete words from the paid chunk after each
                // read, so a preceding nonfinite word is diagnosed even if a
                // concurrent truncation stops a subsequent partial read.
                while decoded + 8 <= at {
                    let bits = u64::from_le_bytes(
                        raw[decoded..decoded + 8].try_into().expect("complete word"),
                    );
                    dest.push(T::decode(bits, i + (decoded / 8) as u64)?);
                    decoded += 8;
                }
            }
            i += count;
        }
        // One metadata EOF sentinel, not a numerical payload word. Reject any
        // observed trailing data before the common owner transaction commits.
        if !FINAL {
            return Ok(());
        }
        check_cancel(cancel).map_err(Self::ledger)?;
        let offset = self.offset + n * 8;
        #[cfg(test)]
        if OBSERVED {
            checkpoint(TestPoint::NativePhysicsBeforeFileEof { offset });
        }
        check_cancel(cancel).map_err(Self::ledger)?;
        let read = self.file.read(&mut [0u8; 1]);
        check_cancel(cancel).map_err(Self::ledger)?;
        let got = read.map_err(|_| FileF64Error::Io(offset))?;
        if got != 0 {
            return Err(FileF64Error::Format(offset));
        }
        Ok(())
    }
}
impl JobBudgetV1 {
    #[cfg(test)]
    pub(crate) fn import_f64_file<'j>(
        &'j self,
        file: &mut File,
        n: u64,
        cancel: &AtomicBool,
    ) -> Result<PinnedF64V1<'j>, FileF64Error> {
        self.import_f64_file_with_header(file, n, 24, cancel)
    }
    pub(crate) fn import_f64_file_with_header<'j>(
        &'j self,
        file: &mut File,
        n: u64,
        header_len: u64,
        cancel: &AtomicBool,
    ) -> Result<PinnedF64V1<'j>, FileF64Error> {
        if !(16..=80).contains(&header_len) || !header_len.is_multiple_of(8) {
            return Err(FileF64Error::Format(8));
        }
        let out = self.import_file_words::<f64, true, false>(file, n, header_len, cancel)?;
        Ok(PinnedF64V1 {
            job: self,
            key: out.key,
            owner: TrackedF64V1 { inner: out.owner },
        })
    }
    pub(crate) fn import_f64_file_section<'j>(
        &'j self,
        file: &mut File,
        n: u64,
        offset: u64,
        final_section: bool,
        cancel: &AtomicBool,
    ) -> Result<PinnedF64V1<'j>, FileF64Error> {
        let out = if final_section {
            self.import_file_words::<f64, true, true>(file, n, offset, cancel)?
        } else {
            self.import_file_words::<f64, false, true>(file, n, offset, cancel)?
        };
        Ok(PinnedF64V1 {
            job: self,
            key: out.key,
            owner: TrackedF64V1 { inner: out.owner },
        })
    }
    pub(crate) fn import_u64_file_section<'j>(
        &'j self,
        file: &mut File,
        n: u64,
        offset: u64,
        final_section: bool,
        cancel: &AtomicBool,
    ) -> Result<PinnedU64V1<'j>, FileF64Error> {
        let out = if final_section {
            self.import_file_words::<u64, true, true>(file, n, offset, cancel)?
        } else {
            self.import_file_words::<u64, false, true>(file, n, offset, cancel)?
        };
        Ok(PinnedU64V1 {
            job: self,
            key: out.key,
            owner: TrackedU64V1 { inner: out.owner },
        })
    }
    fn import_file_words<T: FileWord, const FINAL: bool, const OBSERVED: bool>(
        &self,
        file: &mut File,
        n: u64,
        offset: u64,
        cancel: &AtomicBool,
    ) -> Result<NativeAllocation<T>, FileF64Error> {
        let bytes = n
            .checked_mul(8)
            .filter(|b| *b <= isize::MAX as u64 && b.checked_add(offset).is_some())
            .ok_or(FileF64Error::Format(if OBSERVED { offset } else { 8 }))?;
        let mut actual = None;
        self.allocate_transaction(
            n,
            bytes,
            u128::from(n) * u128::from(T::WORK),
            FileWordsInitializer::<T, FINAL, OBSERVED> {
                file,
                offset,
                word: std::marker::PhantomData,
            },
            cancel,
            &mut actual,
        )
    }
}
// Conservative existing native operation shell plus file strategy, diagnostic,
// fixed decoder/metadata and call records; no numeric buffer in this role.
pub(crate) const FILE_SECTION_METADATA_ROLE: usize = F64_NATIVE_ROLE_BYTES_V1
    + size_of::<File>()
    + size_of::<FileWordsInitializer<'static, f64, true, false>>() * 2
    + size_of::<FileF64Error>() * 3
    + size_of::<[u64; 32]>()
    + size_of::<[u8; 2048]>();
const _: () = assert!(FILE_SECTION_METADATA_ROLE <= SHELL_BYTES as usize);
const _: () = assert!(
    size_of::<OwnerInner<u64>>() == size_of::<OwnerInner<f64>>()
        && size_of::<FileWordsInitializer<'static, u64, true, true>>()
            == size_of::<FileWordsInitializer<'static, f64, true, false>>()
);

#[cfg(test)]
mod actual_file_tests {
    use super::*;
    use std::io::{Seek, SeekFrom, Write};
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    struct Temp(std::path::PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    #[test]
    fn actual_file_transaction_post_header_short_trailing_nonfinite() {
        let cancel = AtomicBool::new(false);
        let n = 300u64;
        let limits = ResourceLimitsV1 {
            resident_bytes: n * 8,
            work_credits: u128::from(n) * 3,
            payload_bytes: n * 8,
            disk_bytes: 0,
            workers: 1,
        };
        // Deliberately bypass only the caller's metadata/length gate. Each
        // actual file is already positioned after its fixed header; this
        // exercises the mid-transaction read and EOF rollback boundary.
        for (words, extra, bad_index, expected) in [
            (260, false, None, FileF64Error::Format(24 + 260 * 8)),
            (300, true, None, FileF64Error::Format(24 + 300 * 8)),
            (
                300,
                false,
                Some(299),
                FileF64Error::Nonfinite {
                    index: 299,
                    bits: f64::INFINITY.to_bits(),
                },
            ),
        ] {
            let temp = Temp(std::env::temp_dir().join(format!(
                "ruat-native-file-post-header-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            )));
            let mut file = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .create_new(true)
                .open(&temp.0)
                .unwrap();
            file.write_all(&[0; 24]).unwrap();
            for i in 0..words {
                let value = if Some(i) == bad_index {
                    f64::INFINITY
                } else {
                    i as f64
                };
                file.write_all(&value.to_le_bytes()).unwrap();
            }
            if extra {
                file.write_all(&[1]).unwrap();
            }
            file.seek(SeekFrom::Start(24)).unwrap();
            let ctx = create_resource_context_v1(
                ResourceRequestV1::ExplicitV1(limits),
                LedgerSlotsV1 {
                    jobs: 1,
                    owners: 1,
                    reservations: 1,
                    pins: 1,
                    metadata_bytes: 65536,
                },
                &cancel,
            )
            .unwrap();
            let job = ctx.open_job(limits, &cancel).unwrap();
            assert_eq!(
                job.import_f64_file(&mut file, n, &cancel).err(),
                Some(expected)
            );
            let snapshot = ctx.snapshot().unwrap();
            // Capacity was accepted before initialization; accepted allocations
            // counts that real allocator outcome, not committed owners.
            assert_eq!(
                (
                    snapshot.allocator_attempts,
                    snapshot.allocator_returns,
                    snapshot.accepted_allocations
                ),
                (1, 1, 1)
            );
            assert_eq!(
                (
                    snapshot.committed_bytes,
                    snapshot.pending_bytes,
                    snapshot.live_owners,
                    snapshot.live_reservations,
                    snapshot.live_pin_slots
                ),
                (0, 0, 0, 0, 0)
            );
            assert_eq!(
                (snapshot.work_spent, snapshot.payload_spent),
                (u128::from(n) * 3, n * 8)
            );
            assert_eq!(snapshot.health, ResourceLedgerHealthV1::Ready);
            let local = job.snapshot().unwrap();
            assert_eq!(
                (
                    local.pinned_bytes,
                    local.pending_bytes,
                    local.distinct_pins,
                    local.live_reservations
                ),
                (0, 0, 0, 0)
            );
            assert_eq!(
                (local.work_spent, local.payload_spent),
                (u128::from(n) * 3, n * 8)
            );
            drop(job);
            drop(file);
        }
        let role = F64_NATIVE_ROLE_BYTES_V1
            + size_of::<File>()
            + size_of::<FileWordsInitializer<'static, f64, true, false>>() * 2
            + size_of::<FileF64Error>() * 3
            + size_of::<[u64; 32]>()
            + size_of::<[u8; 2048]>();
        println!("native_file_logical_role_bytes={role} shell={SHELL_BYTES}");
        assert!(role <= SHELL_BYTES as usize);
    }
}
