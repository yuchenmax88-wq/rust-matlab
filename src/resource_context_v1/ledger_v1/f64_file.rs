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
struct FileF64Initializer<'a>(&'a mut File, u64);
impl NativeInitializer for FileF64Initializer<'_> {
    type Element = f64;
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
        dest: &mut Vec<f64>,
        n: u64,
        _: u64,
        cancel: &AtomicBool,
    ) -> Result<(), Self::Failure> {
        let mut i = 0;
        while i < n {
            let count = (n - i).min(256);
            job.debit_ingress(u128::from(count) * 3, count * 8, cancel)
                .map_err(Self::ledger)?;
            let mut raw = [0u8; 2048];
            let limit = count as usize * 8;
            let mut at = 0usize;
            let mut decoded = 0usize;
            while at < limit {
                check_cancel(cancel).map_err(Self::ledger)?;
                let off = self.1 + i * 8 + at as u64;
                let got = self
                    .0
                    .read(&mut raw[at..limit])
                    .map_err(|_| FileF64Error::Io(off))?;
                if got == 0 {
                    return Err(FileF64Error::Format(off));
                }
                at += got;
                check_cancel(cancel).map_err(Self::ledger)?;
                // Consume only complete words from the paid chunk after each
                // read, so a preceding nonfinite word is diagnosed even if a
                // concurrent truncation stops a subsequent partial read.
                while decoded + 8 <= at {
                    let bits = u64::from_le_bytes(
                        raw[decoded..decoded + 8].try_into().expect("complete word"),
                    );
                    let x = f64::from_bits(bits);
                    if !x.is_finite() {
                        return Err(FileF64Error::Nonfinite {
                            index: i + (decoded / 8) as u64,
                            bits,
                        });
                    }
                    dest.push(x);
                    decoded += 8;
                }
            }
            i += count;
        }
        // One metadata EOF sentinel, not a numerical payload word. Reject any
        // observed trailing data before the common owner transaction commits.
        check_cancel(cancel).map_err(Self::ledger)?;
        let offset = self.1 + n * 8;
        let got = self
            .0
            .read(&mut [0u8; 1])
            .map_err(|_| FileF64Error::Io(offset))?;
        check_cancel(cancel).map_err(Self::ledger)?;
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
        let bytes = n
            .checked_mul(8)
            .filter(|b| *b <= isize::MAX as u64 && b.checked_add(header_len).is_some())
            .ok_or(FileF64Error::Format(8))?;
        let mut actual = None;
        let out = self.allocate_transaction(
            n,
            bytes,
            u128::from(n) * 3,
            FileF64Initializer(file, header_len),
            cancel,
            &mut actual,
        )?;
        Ok(PinnedF64V1 {
            job: self,
            key: out.key,
            owner: TrackedF64V1 { inner: out.owner },
        })
    }
}
// Conservative existing native operation shell plus file strategy, diagnostic,
// fixed decoder/metadata and call records; no numeric buffer in this role.
const _: () = assert!(
    F64_NATIVE_ROLE_BYTES_V1
        + size_of::<File>()
        + size_of::<FileF64Initializer<'static>>() * 2
        + size_of::<FileF64Error>() * 3
        + size_of::<[u64; 32]>()
        + size_of::<[u8; 2048]>()
        <= SHELL_BYTES as usize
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
            + size_of::<FileF64Initializer<'static>>() * 2
            + size_of::<FileF64Error>() * 3
            + size_of::<[u64; 32]>()
            + size_of::<[u8; 2048]>();
        println!("native_file_logical_role_bytes={role} shell={SHELL_BYTES}");
        assert!(role <= SHELL_BYTES as usize);
    }
}
