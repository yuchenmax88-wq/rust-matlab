//! Bounded native Dense export. No second evaluator, staging array, or
//! overwrite fallback. Commit is the successful same-directory hard link.
#![allow(clippy::result_large_err)]
use super::*;
use crate::content_digest::StreamSha;
use crate::resource_context_v1::ledger_v1::{
    DiskLeaseV1, ResourceContextSnapshotV1, ResourceContextV1,
};
use std::{
    fs::{self, OpenOptions},
    io::{ErrorKind, Write as IoWrite},
    path::{Path, PathBuf},
    sync::atomic::AtomicU64,
};

#[cfg(test)]
const MAGIC: &[u8; 8] = b"NVDENSE1";
pub(super) const RESPONSE_BOUND: usize = 2048;
const WORDS: usize = 256;
static SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OutputEvent {
    BeforeCreate,
    AfterCreate,
    BeforeHeader,
    AfterHeader,
    BeforeChunk { offset: u64, words: usize },
    AfterChunk { offset: u64, words: usize },
    BeforeSync,
    AfterSync,
    BeforePublish,
    AfterPublish,
    AfterCleanup,
}
#[cfg(test)]
type Probe = Box<dyn FnMut(OutputEvent, &JobBudgetV1)>;
#[cfg(test)]
thread_local! {static PROBE:std::cell::RefCell<Option<Probe>>=std::cell::RefCell::new(None);}
#[cfg(test)]
pub(super) fn set_probe(probe: Option<Probe>) {
    PROBE.with(|p| *p.borrow_mut() = probe);
}
fn observe(event: OutputEvent, job: &JobBudgetV1) {
    #[cfg(test)]
    PROBE.with(|p| {
        if let Some(f) = p.borrow_mut().as_mut() {
            f(event, job);
        }
    });
    #[cfg(not(test))]
    let _ = (event, job);
}

fn output_error(code: &'static str, k: usize) -> CalcDiagnostic {
    diag(code, "output", k)
}
fn write_error(k: usize, offset: u64) -> CalcDiagnostic {
    output_error("R_NATIVE_OUTPUT_IO", k).with_output_offset(offset)
}
fn cleanup_error(k: usize) -> CalcDiagnostic {
    output_error("R_NATIVE_OUTPUT_CLEANUP", k).with_cleanup_pending()
}
fn parent(path: &Path) -> O<&Path> {
    if path.file_name().is_none() {
        return Err(output_error("R_NATIVE_OUTPUT_IO", 0));
    }
    Ok(path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new(".")))
}
pub(super) fn preflight(
    path: &Path,
    shape: Shape,
    format: NativeOutputFormatV1,
    cancel: &AtomicBool,
) -> O<u64> {
    cancel_check(cancel, 0)?;
    let header = format
        .header(shape)
        .ok_or_else(|| diag("R_NATIVE_OUTPUT_FORMAT", "admission", 0))?;
    match fs::symlink_metadata(path) {
        Ok(_) => return Err(output_error("R_NATIVE_OUTPUT_EXISTS", 0)),
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(_) => return Err(output_error("R_NATIVE_OUTPUT_IO", 0)),
    }
    let directory = parent(path)?;
    if !fs::metadata(directory).is_ok_and(|m| m.is_dir()) {
        return Err(output_error("R_NATIVE_OUTPUT_IO", 0));
    }
    cancel_check(cancel, 0)?;
    shape
        .logical()
        .checked_mul(if format == NativeOutputFormatV1::NvCompl1 {
            16
        } else {
            8
        })
        .and_then(|n| n.checked_add(header.as_bytes().len() as u64))
        .filter(|b| b.checked_mul(8).is_some())
        .ok_or_else(|| diag("R_NATIVE_OUTPUT_FORMAT", "admission", 0))
}
struct Temp {
    path: PathBuf,
    armed: bool,
}
impl Temp {
    fn cleanup(&mut self) -> bool {
        if !self.armed {
            return true;
        }
        self.armed = false;
        match fs::remove_file(&self.path) {
            Ok(()) => {
                self.armed = false;
                true
            }
            Err(e) if e.kind() == ErrorKind::NotFound => {
                self.armed = false;
                true
            }
            Err(_) => false,
        }
    }
    fn abort(mut self, error: CalcDiagnostic, k: usize) -> CalcDiagnostic {
        if self.cleanup() {
            error
        } else {
            cleanup_error(k)
        }
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}
fn create(path: &Path, k: usize, cancel: &AtomicBool) -> O<(Temp, File)> {
    let dir = parent(path).map_err(|_| output_error("R_NATIVE_OUTPUT_IO", k))?;
    // Bound retries; never reuse an existing path or remove someone else's
    // failed create_new candidate. Short same-directory basename.
    for _ in 0..16 {
        cancel_check(cancel, k)?;
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let p = dir.join(format!(".ruat-nvdense-{}-{seq}.tmp", std::process::id()));
        if p.file_name().is_some_and(|n| {
            path.file_name().is_some_and(|out| {
                n.to_string_lossy()
                    .eq_ignore_ascii_case(&out.to_string_lossy())
            })
        }) {
            continue;
        }
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        match opts.open(&p) {
            Ok(f) => {
                return Ok((
                    Temp {
                        path: p,
                        armed: true,
                    },
                    f,
                ));
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(_) => return Err(output_error("R_NATIVE_OUTPUT_IO", k)),
        }
    }
    Err(output_error("R_NATIVE_OUTPUT_IO", k))
}
fn write_paid(
    file: &mut File,
    bytes: &[u8],
    offset: &mut u64,
    hasher: &mut StreamSha,
    k: usize,
    cancel: &AtomicBool,
) -> O<()> {
    let mut at = 0;
    while at < bytes.len() {
        cancel_check(cancel, k)?;
        let got = file
            .write(&bytes[at..])
            .map_err(|_| write_error(k, *offset))?;
        if got == 0 {
            return Err(write_error(k, *offset));
        }
        at += got;
        *offset += got as u64;
        cancel_check(cancel, k)?;
    }
    hasher
        .update(bytes)
        .ok_or_else(|| diag("R_NATIVE_OUTPUT_FORMAT", "output", k))
}

struct Prepared<'j> {
    temp: Temp,
    lease: DiskLeaseV1<'j>,
    digest: [u8; 32],
    bytes: u64,
}
impl Prepared<'_> {
    fn abort(self, error: CalcDiagnostic, k: usize) -> CalcDiagnostic {
        self.temp.abort(error, k)
    }
    fn publish(mut self, path: &Path, job: &JobBudgetV1, k: usize, cancel: &AtomicBool) -> O<bool> {
        observe(OutputEvent::BeforePublish, job);
        if let Err(e) = cancel_check(cancel, k) {
            return Err(self.abort(e, k));
        }
        if let Err(e) = fs::hard_link(&self.temp.path, path) {
            let code = if e.kind() == ErrorKind::AlreadyExists || fs::symlink_metadata(path).is_ok()
            {
                "R_NATIVE_OUTPUT_EXISTS"
            } else {
                "R_NATIVE_OUTPUT_PUBLISH"
            };
            return Err(self.abort(output_error(code, k), k));
        }
        // Irrevocable visibility: the complete synced file now exists.
        // No cancellation or fallible record formatting follows publication.
        observe(OutputEvent::AfterPublish, job);
        let pending = !self.temp.cleanup();
        observe(OutputEvent::AfterCleanup, job);
        Ok(pending)
    }
}
fn prepare<'j>(
    value: &Value,
    path: &Path,
    bytes: u64,
    format: NativeOutputFormatV1,
    job: &'j JobBudgetV1,
    k: usize,
    cancel: &AtomicBool,
) -> O<Prepared<'j>> {
    cancel_check(cancel, k)?;
    let lease = job
        .reserve_disk(bytes, cancel)
        .map_err(|e| ledger(e, "output", k))?;
    let header = format
        .header(value.shape())
        .ok_or_else(|| diag("R_NATIVE_OUTPUT_FORMAT", "output", k))?;
    if let Some(owners) = value.native_complex_owners() {
        if format != NativeOutputFormatV1::NvCompl1 {
            return Err(diag("R_NATIVE_OUTPUT_FORMAT", "output", k));
        }
        let pins = [
            job.pin_f64(&owners[0], cancel)
                .map_err(|e| ledger(e, "output", k))?,
            job.pin_f64(&owners[1], cancel)
                .map_err(|e| ledger(e, "output", k))?,
        ];
        if pins.iter().any(|p| p.len() != value.shape().logical()) {
            return Err(diag("R_NATIVE_RESOURCE", "output", k));
        }
        return prepare_planes(path, bytes, header, lease, pins, job, k, cancel);
    }
    if format == NativeOutputFormatV1::NvCompl1 {
        return Err(diag("R_NATIVE_OUTPUT_FORMAT", "output", k));
    }
    let handle = NativeArrayHandleV1::from_value(value)
        .map_err(|_| diag("R_NATIVE_RESOURCE", "output", k))?;
    let pin = handle.canonical_pin(job, cancel).map_err(|e| match e {
        NativeArrayErrorV1::Ledger(e) => ledger(e, "output", k),
        _ => diag("R_NATIVE_RESOURCE", "output", k),
    })?;
    drop(handle);
    prepare_planes(path, bytes, header, lease, [pin], job, k, cancel)
}
#[allow(clippy::too_many_arguments)]
#[inline(always)] // Preserve one shared real/complex streaming frame.
fn prepare_planes<'j, const PLANES: usize>(
    path: &Path,
    bytes: u64,
    header: carrier::NativeHeader,
    lease: DiskLeaseV1<'j>,
    pins: [PinnedF64V1<'j>; PLANES],
    job: &'j JobBudgetV1,
    k: usize,
    cancel: &AtomicBool,
) -> O<Prepared<'j>> {
    observe(OutputEvent::BeforeCreate, job);
    let (temp, mut file) = create(path, k, cancel)?;
    let result = (|| {
        observe(OutputEvent::AfterCreate, job);
        cancel_check(cancel, k)?;
        let mut hasher = StreamSha::new();
        let mut offset = 0u64;
        observe(OutputEvent::BeforeHeader, job);
        job.debit_export(
            u128::from(header.words()),
            header.as_bytes().len() as u64,
            cancel,
        )
        .map_err(|e| ledger(e, "output", k))?;
        write_paid(
            &mut file,
            header.as_bytes(),
            &mut offset,
            &mut hasher,
            k,
            cancel,
        )?;
        observe(OutputEvent::AfterHeader, job);
        cancel_check(cancel, k)?;
        let mut packed = [0u8; WORDS * 8];
        for pin in &pins {
            for chunk in pin.as_slice().chunks(WORDS) {
                let at = offset;
                observe(
                    OutputEvent::BeforeChunk {
                        offset: at,
                        words: chunk.len(),
                    },
                    job,
                );
                job.debit_export(chunk.len() as u128 * 3, chunk.len() as u64 * 8, cancel)
                    .map_err(|e| ledger(e, "output", k))?;
                for (word, x) in packed.as_chunks_mut::<8>().0.iter_mut().zip(chunk) {
                    *word = x.to_bits().to_le_bytes();
                }
                write_paid(
                    &mut file,
                    &packed[..chunk.len() * 8],
                    &mut offset,
                    &mut hasher,
                    k,
                    cancel,
                )?;
                observe(
                    OutputEvent::AfterChunk {
                        offset: at,
                        words: chunk.len(),
                    },
                    job,
                );
                cancel_check(cancel, k)?;
            }
        }
        if offset != bytes {
            return Err(output_error("R_NATIVE_OUTPUT_IO", k));
        }
        observe(OutputEvent::BeforeSync, job);
        cancel_check(cancel, k)?;
        file.flush()
            .and_then(|()| file.sync_all())
            .map_err(|_| output_error("R_NATIVE_OUTPUT_IO", k))?;
        if file
            .metadata()
            .map_err(|_| output_error("R_NATIVE_OUTPUT_IO", k))?
            .len()
            != bytes
        {
            return Err(output_error("R_NATIVE_OUTPUT_IO", k));
        }
        observe(OutputEvent::AfterSync, job);
        cancel_check(cancel, k)?;
        Ok(hasher.finish())
    })();
    // Close before cleanup/publication, including Windows file sharing.
    drop(file);
    drop(pins);
    match result {
        Ok(digest) => Ok(Prepared {
            temp,
            lease,
            digest,
            bytes,
        }),
        Err(error) => Err(temp.abort(error, k)),
    }
}

#[allow(clippy::too_many_arguments)]
#[cfg(test)]
pub(super) fn complete(
    value: &Value,
    name: &str,
    path: &Path,
    bytes: u64,
    format: NativeOutputFormatV1,
    plan_name: &str,
    context: &ResourceContextV1,
    job: &JobBudgetV1,
    source_digest: [u8; 32],
    ops: NativeOperationQuote,
    control: Option<native_program::ControlReceipt>,
    program_metadata: u64,
    input_owners: usize,
    k: usize,
    cancel: &AtomicBool,
    profile: GemmExecutionProfileV2,
    committed: u128,
) -> O<String> {
    complete_with_csc(
        value,
        name,
        path,
        bytes,
        format,
        plan_name,
        context,
        job,
        source_digest,
        ops,
        control,
        program_metadata,
        input_owners,
        k,
        cancel,
        profile,
        committed,
        None,
        None,
        None,
        None,
    )
}
#[allow(clippy::too_many_arguments)]
pub(super) fn complete_with_csc(
    value: &Value,
    name: &str,
    path: &Path,
    bytes: u64,
    format: NativeOutputFormatV1,
    plan_name: &str,
    context: &ResourceContextV1,
    job: &JobBudgetV1,
    source_digest: [u8; 32],
    ops: NativeOperationQuote,
    control: Option<native_program::ControlReceipt>,
    program_metadata: u64,
    input_owners: usize,
    k: usize,
    cancel: &AtomicBool,
    profile: GemmExecutionProfileV2,
    committed: u128,
    csc: Option<CscPresentation<'_>>,
    dense: Option<DenseLuPresentation<'_>>,
    chol: Option<DenseCholPresentation<'_>>,
    qr: Option<DenseQrPresentation<'_>>,
) -> O<String> {
    complete_with_records(
        value,
        path,
        bytes,
        format,
        context,
        job,
        k,
        cancel,
        |bytes, digest, actual| {
            let shape = value.shape();
            let refusal = || diag("R5_RESPONSE_RESOURCE", "serialize", k);
            let writer = |_: std::fmt::Error| refusal();
            let response_bound = RESPONSE_BOUND
                + (if control.is_some() { 1024 } else { 0 })
                + fast_extra(profile)
                + csc.map_or(0, |x| x.extra_bound)
                + dense.map_or(0, |x| x.extra_bound)
                + chol.map_or(0, |x| x.extra_bound)
                + qr.map_or(0, |x| x.extra_bound);
            let mut out = public_api::BoundedJson::new(response_bound, k).map_err(|_| refusal())?;
            write_header(&mut out, profile, committed, plan_name).map_err(writer)?;
            for b in source_digest {
                write!(&mut out, "{b:02x}").map_err(writer)?;
            }
            let dtype = if format == NativeOutputFormatV1::NvCompl1 {
                "complex128"
            } else {
                "f64"
            };
            write!(
                &mut out,
                r#"","variables":{{"{name}":{{"kind":"dense","dtype":"{dtype}","shape":"#
            )
            .map_err(writer)?;
            write_shape(&mut out, shape).map_err(writer)?;
            write!(
                &mut out,
                r#","encoding":"{}","bytes":{},"sha256":""#,
                format.encoding(),
                bytes
            )
            .map_err(writer)?;
            for b in digest {
                write!(&mut out, "{b:02x}").map_err(writer)?;
            }
            write!(&mut out,r#""}}}},"receipt":{{"kernels_started":{k},"scale_calls":{},"gemm_calls":{},"view_calls":{},"materialize_calls":{},"input_owners":{input_owners},"accepted_allocations":{},"resident_peak_bytes":{},"work_spent":{},"payload_spent":{},"response_bound_bytes":{response_bound},"metadata_bytes":{},"output_bytes":{},"disk_reserved_bytes":{}"#,ops.scale_calls,ops.gemm_calls,ops.view_calls,ops.materialize_calls,actual.accepted_allocations,actual.peak_resident_bytes,actual.work_spent,actual.payload_spent,actual.metadata_bytes,bytes,actual.disk_reserved).map_err(writer)?;
            write!(
                out,
                r#","program_metadata_bytes":{},"effective_metadata_bytes":{}"#,
                program_metadata,
                actual
                    .metadata_bytes
                    .checked_add(program_metadata)
                    .ok_or_else(refusal)?
            )
            .map_err(writer)?;
            write!(
                &mut out,
                r#","dynamic_index_calls":{},"dynamic_selector_reads":{}"#,
                ops.dynamic_index_calls, ops.dynamic_selector_reads
            )
            .map_err(writer)?;
            native_program::write_control(&mut out, control).map_err(writer)?;
            write_csc_receipt(&mut out, csc).map_err(writer)?;
            write_dense_lu_receipt(&mut out, dense).map_err(writer)?;
            write_dense_chol_receipt(&mut out, chol).map_err(writer)?;
            write_dense_qr_receipt(&mut out, qr).map_err(writer)?;
            out.write_str(r#","temporary_cleanup_pending":"#)
                .map_err(writer)?;
            // Both bounded records allocated/formatted before commit; only choose
            // which one to return after cleanup status is actually known.
            let mut pending =
                public_api::BoundedJson::new(response_bound, k).map_err(|_| refusal())?;
            pending.write_str(&out.text).map_err(writer)?;
            pending.write_str("true}}").map_err(writer)?;
            out.write_str("false}}").map_err(writer)?;
            Ok((out.text, pending.text))
        },
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn complete_with_records(
    value: &Value,
    path: &Path,
    bytes: u64,
    format: NativeOutputFormatV1,
    context: &ResourceContextV1,
    job: &JobBudgetV1,
    k: usize,
    cancel: &AtomicBool,
    records: impl FnOnce(u64, [u8; 32], &ResourceContextSnapshotV1) -> O<(String, String)>,
) -> O<String> {
    let prepared = prepare(value, path, bytes, format, job, k, cancel)?;
    let records = (|| {
        let actual = context.snapshot().map_err(|e| ledger(e, "output", k))?;
        if actual.disk_reserved != prepared.lease.bytes() || actual.disk_reserved != prepared.bytes
        {
            return Err(diag("R_NATIVE_RESOURCE", "output", k));
        }
        records(prepared.bytes, prepared.digest, &actual)
    })();
    let (clean, pending) = match records {
        Ok(r) => r,
        Err(e) => return Err(prepared.abort(e, k)),
    };
    let pending_cleanup = prepared.publish(path, job, k, cancel)?;
    Ok(if pending_cleanup { pending } else { clean })
}

pub(super) const EXPORT_ROLE_BYTES: usize =
    crate::resource_context_v1::ledger_v1::F64_EXPORT_PIN_LEDGER_ROLE_BYTES_V1
        + std::mem::size_of::<[u8; WORDS * 8]>()
        + std::mem::size_of::<StreamSha>()
        + std::mem::size_of::<[u32; 64]>()
        + std::mem::size_of::<File>()
        + std::mem::size_of::<Prepared<'static>>()
        + std::mem::size_of::<NativeArrayHandleV1>()
        + std::mem::size_of::<carrier::NativeHeader>()
        + std::mem::size_of::<NativeOperationQuote>()
        + std::mem::size_of::<CalcDiagnostic>() * 2
        + std::mem::size_of::<[u64; 16]>()
        + std::mem::size_of::<ResourceContextSnapshotV1>();
pub(super) const COMPLEX_EXPORT_ROLE_BYTES: usize = EXPORT_ROLE_BYTES
    + std::mem::size_of::<[PinnedF64V1; 2]>()
    + std::mem::size_of::<Result<PinnedF64V1, ResourceLedgerErrorV1>>()
    + std::mem::size_of::<&[TrackedF64V1; 2]>()
    + std::mem::size_of::<carrier::NativeHeader>()
    + std::mem::size_of::<DiskLeaseV1>();
const _: () = assert!(
    EXPORT_ROLE_BYTES + super::native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};
    struct Scratch(PathBuf);
    impl Scratch {
        fn new() -> Self {
            let p = std::env::temp_dir().join(format!(
                "ruat-stream-test-{}-{}",
                std::process::id(),
                SEQ.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&p).unwrap();
            Self(p)
        }
        fn path(&self, n: &str) -> PathBuf {
            self.0.join(n)
        }
        fn temps(&self) -> usize {
            fs::read_dir(&self.0)
                .unwrap()
                .filter(|e| {
                    e.as_ref()
                        .unwrap()
                        .file_name()
                        .to_string_lossy()
                        .starts_with(".ruat-nvdense-")
                })
                .count()
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    struct ProbeGuard;
    impl Drop for ProbeGuard {
        fn drop(&mut self) {
            set_probe(None);
        }
    }
    const N: u64 = 514;
    const BYTES: u64 = 24 + 8 * N;
    const SRC: &str = "Alias=A;Y=scale_f64(Alias,-2);";
    const LIMITS: ResourceLimitsV1 = ResourceLimitsV1 {
        resident_bytes: 16 * N,
        work_credits: 10 * N as u128 + 3,
        payload_bytes: 16 * N + 24,
        disk_bytes: BYTES,
        workers: 1,
    };
    fn x(i: u64) -> f64 {
        if i.is_multiple_of(5) {
            -0.0
        } else {
            i as f64 - 255.0
        }
    }
    fn input(s: &Scratch) -> PathBuf {
        let p = s.path("input.nvdense");
        let mut f = File::create(&p).unwrap();
        f.write_all(MAGIC).unwrap();
        f.write_all(&257u64.to_le_bytes()).unwrap();
        f.write_all(&2u64.to_le_bytes()).unwrap();
        for i in 0..N {
            f.write_all(&x(i).to_le_bytes()).unwrap();
        }
        p
    }
    fn exact(p: &Path) {
        let b = fs::read(p).unwrap();
        assert_eq!(b.len() as u64, BYTES);
        assert_eq!(&b[..8], MAGIC);
        assert_eq!(u64::from_le_bytes(b[8..16].try_into().unwrap()), 257);
        assert_eq!(u64::from_le_bytes(b[16..24].try_into().unwrap()), 2);
        for (i, word) in b[24..].as_chunks::<8>().0.iter().enumerate() {
            assert_eq!(u64::from_le_bytes(*word), (x(i as u64) * -2.0).to_bits());
        }
    }
    #[test]
    fn live_stream_prepayment_and_commit_visibility() {
        let dir = Scratch::new();
        let input = input(&dir);
        let output = dir.path("output.nvdense");
        let seen = Rc::new(RefCell::new(Vec::new()));
        let s = seen.clone();
        let dest = output.clone();
        set_probe(Some(Box::new(move |event, job| {
            let v = job.snapshot().unwrap();
            s.borrow_mut().push((event, v, dest.exists()));
        })));
        let _guard = ProbeGuard;
        let text = run_file(SRC, "Y", &input, &output, LIMITS, &AtomicBool::new(false)).unwrap();
        exact(&output);
        assert_eq!(dir.temps(), 0);
        assert!(text.contains("\"temporary_cleanup_pending\":false"));
        assert!(text.contains("\"disk_reserved_bytes\":4136"));
        let mut work = 7 * N as u128;
        let mut payload = 8 * N;
        for (event, snapshot, exists) in seen.borrow().iter() {
            match event {
                OutputEvent::AfterHeader => {
                    work += 3;
                    payload += 24;
                }
                OutputEvent::AfterChunk { words, .. } => {
                    work += 3 * (*words as u128);
                    payload += 8 * (*words as u64);
                }
                _ => {}
            }
            assert_eq!(
                (snapshot.work_spent, snapshot.payload_spent),
                (work, payload),
                "{event:?}"
            );
            assert_eq!(snapshot.disk_reserved, BYTES);
            assert_eq!(snapshot.live_reservations, 1);
            assert_eq!(
                *exists,
                matches!(event, OutputEvent::AfterPublish | OutputEvent::AfterCleanup)
            );
        }
        assert_eq!(seen.borrow().len(), 15);
        assert_eq!((work, payload), (LIMITS.work_credits, LIMITS.payload_bytes));
        println!(
            "stream_output_static_logical_role={EXPORT_ROLE_BYTES} caller={} simultaneous={} pin_disk={} inst={} signature={}",
            super::super::native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE,
            EXPORT_ROLE_BYTES + super::super::native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE,
            crate::resource_context_v1::ledger_v1::F64_EXPORT_PIN_LEDGER_ROLE_BYTES_V1,
            std::mem::size_of::<Inst>(),
            std::mem::size_of::<NativeInputSpec>()
        );
    }
    #[test]
    fn actual_cancel_cuts_and_atomic_no_replace_race() {
        let dir = Scratch::new();
        let input = input(&dir);
        let cut_points = [
            OutputEvent::BeforeCreate,
            OutputEvent::AfterCreate,
            OutputEvent::BeforeHeader,
            OutputEvent::AfterHeader,
            OutputEvent::BeforeChunk {
                offset: 24,
                words: 256,
            },
            OutputEvent::AfterChunk {
                offset: 24,
                words: 256,
            },
            OutputEvent::BeforeSync,
            OutputEvent::AfterSync,
            OutputEvent::BeforePublish,
            OutputEvent::AfterPublish,
            OutputEvent::AfterCleanup,
        ];
        for (i, cut) in cut_points.into_iter().enumerate() {
            let cancel = Arc::new(AtomicBool::new(false));
            let c = cancel.clone();
            let out = dir.path(&format!("cut-{i}.nvdense"));
            set_probe(Some(Box::new(move |event, _| {
                if event == cut {
                    c.store(true, Ordering::Release);
                }
            })));
            let _guard = ProbeGuard;
            let result = run_file(SRC, "Y", &input, &out, LIMITS, &cancel);
            if matches!(cut, OutputEvent::AfterPublish | OutputEvent::AfterCleanup) {
                assert!(result.is_ok(), "{cut:?}");
                exact(&out);
            } else {
                assert_eq!(result.unwrap_err().code, "R_CANCELLED", "{cut:?}");
                assert!(!out.exists(), "{cut:?}");
            }
            assert_eq!(dir.temps(), 0, "{cut:?}");
        }
        let out = dir.path("race.nvdense");
        let target = out.clone();
        set_probe(Some(Box::new(move |event, _| {
            if event == OutputEvent::BeforePublish {
                fs::write(&target, b"sentinel").unwrap();
            }
        })));
        let _guard = ProbeGuard;
        let error = run_file(SRC, "Y", &input, &out, LIMITS, &AtomicBool::new(false)).unwrap_err();
        assert_eq!(
            (error.code, error.stage, error.kernels_started),
            ("R_NATIVE_OUTPUT_EXISTS", "output", 1)
        );
        assert_eq!(fs::read(out).unwrap(), b"sentinel");
        assert_eq!(dir.temps(), 0);
    }
}

#[cfg(test)]
#[path = "stream_resource_r.rs"]
mod independent_r;

#[cfg(test)]
#[path = "n7e0_complex_stream_r.rs"]
mod n7e0_complex_stream_r;

#[cfg(test)]
#[path = "n7e0_complex_primary_cleanup_r.rs"]
mod n7e0_complex_primary_cleanup_r;

#[cfg(test)]
#[path = "n7e1_complex_roundtrip_cleanup_r.rs"]
mod n7e1_complex_roundtrip_cleanup_r;
