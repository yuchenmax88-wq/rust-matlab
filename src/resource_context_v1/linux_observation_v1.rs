//! Experimental, advisory Linux resource observations, not OS reservations.
//!
//! This initial provider reads fixed Linux proc facts only. Group, effective
//! workers (distinct from the standard library hint), and disk are intentionally
//! unknown. An incomplete observation cannot authorize adaptive admission.
use super::{EnvironmentFactsV1, ResourceFactV1};
use std::sync::atomic::{AtomicBool, Ordering};

pub const LINUX_PROBE_WORKSPACE_BYTES_V1: usize = 1_048_576;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinuxProbeReasonV1 {
    Measured,
    ExplicitUnlimited,
    ModeNotStrict,
    ControllerInactive,
    UnsupportedPlatform,
    UnsupportedProvider,
    UnsupportedHierarchy,
    IncompleteHierarchy,
    Missing,
    PermissionDenied,
    Io,
    Malformed,
    TooLarge,
    Ambiguous,
    Changed,
    Overflow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinuxProbeEvidenceV1 {
    pub address: LinuxProbeReasonV1,
    pub process_group: LinuxProbeReasonV1,
    pub commit: LinuxProbeReasonV1,
    pub physical: LinuxProbeReasonV1,
    pub disk: LinuxProbeReasonV1,
    pub workers: LinuxProbeReasonV1,
    pub std_worker_hint: ResourceFactV1<u32>,
    pub cgroup_ancestors: u32,
    pub full_hierarchy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinuxObservationV1 {
    pub facts: EnvironmentFactsV1,
    pub evidence: LinuxProbeEvidenceV1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinuxProbeErrorCodeV1 {
    UnsupportedPlatform,
    Cancelled,
    WorkspaceTooSmall,
    Invariant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinuxProbeErrorV1 {
    pub code: LinuxProbeErrorCodeV1,
    pub required_workspace_bytes: Option<u64>,
    pub provided_workspace_bytes: Option<u64>,
}

fn probe_error(code: LinuxProbeErrorCodeV1) -> LinuxProbeErrorV1 {
    LinuxProbeErrorV1 {
        code,
        required_workspace_bytes: None,
        provided_workspace_bytes: None,
    }
}

fn check_cancel(cancel: &AtomicBool) -> Result<(), LinuxProbeErrorV1> {
    if cancel.load(Ordering::Acquire) {
        Err(probe_error(LinuxProbeErrorCodeV1::Cancelled))
    } else {
        Ok(())
    }
}

/// Sample advisory Linux resource facts using only caller-owned scratch.
/// The caller supplies an identifier, not a proof of freshness. The required
/// 1 MiB scratch is touched before sampling, and no bytes outside that prefix
/// are accessed. Cancellation yields no report. Unknown dimensions must not
/// be interpreted as unlimited or as evidence of adaptive admission.
pub fn probe_linux_observation_v1(
    observation_id: u64,
    workspace: &mut [u8],
    cancel: &AtomicBool,
) -> Result<LinuxObservationV1, LinuxProbeErrorV1> {
    check_cancel(cancel)?;
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (observation_id, workspace);
        Err(probe_error(LinuxProbeErrorCodeV1::UnsupportedPlatform))
    }
    #[cfg(target_os = "linux")]
    {
        if workspace.len() < LINUX_PROBE_WORKSPACE_BYTES_V1 {
            return Err(LinuxProbeErrorV1 {
                code: LinuxProbeErrorCodeV1::WorkspaceTooSmall,
                required_workspace_bytes: Some(LINUX_PROBE_WORKSPACE_BYTES_V1 as u64),
                provided_workspace_bytes: Some(workspace.len() as u64),
            });
        }
        linux::sample(
            observation_id,
            &mut workspace[..LINUX_PROBE_WORKSPACE_BYTES_V1],
            cancel,
        )
    }
}

#[cfg(target_os = "linux")]
mod linux {
    #[cfg(test)]
    mod independent_prereg;
    use super::*;
    use LinuxProbeReasonV1 as Reason;
    use ResourceFactV1 as Fact;
    use std::fs::File;
    use std::io::{self, Read};

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum ProcFile {
        Limits,
        Status,
        Mode,
        Meminfo,
    }
    impl ProcFile {
        fn path(self) -> &'static str {
            match self {
                Self::Limits => "/proc/self/limits",
                Self::Status => "/proc/self/status",
                Self::Mode => "/proc/sys/vm/overcommit_memory",
                Self::Meminfo => "/proc/meminfo",
            }
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum ReadFailure {
        Unavailable(Reason),
        Cancelled,
        Invariant,
    }
    impl From<io::Error> for ReadFailure {
        fn from(error: io::Error) -> Self {
            Self::Unavailable(match error.kind() {
                io::ErrorKind::NotFound => Reason::Missing,
                io::ErrorKind::PermissionDenied => Reason::PermissionDenied,
                _ => Reason::Io,
            })
        }
    }
    fn read_cancel(cancel: &AtomicBool) -> Result<(), ReadFailure> {
        if cancel.load(Ordering::Acquire) {
            Err(ReadFailure::Cancelled)
        } else {
            Ok(())
        }
    }

    /// Private seam for deterministic in-module tests. Production supplies only
    /// the fixed-path std reader and never receives a caller-selected provider.
    trait Source {
        fn read<'a>(
            &mut self,
            file: ProcFile,
            buf: &'a mut [u8],
            cancel: &AtomicBool,
        ) -> Result<&'a [u8], ReadFailure>;
        fn worker_hint(&mut self) -> Fact<u32>;
    }
    struct ProcSource;
    impl Source for ProcSource {
        fn read<'a>(
            &mut self,
            file: ProcFile,
            buf: &'a mut [u8],
            cancel: &AtomicBool,
        ) -> Result<&'a [u8], ReadFailure> {
            read_cancel(cancel)?;
            let result = File::open(file.path());
            read_cancel(cancel)?;
            let mut input = result?;
            read_bounded(&mut input, buf, file.cap(), cancel)
        }
        fn worker_hint(&mut self) -> Fact<u32> {
            std::thread::available_parallelism()
                .ok()
                .and_then(|n| u32::try_from(n.get()).ok())
                .map_or(Fact::Unknown, Fact::Known)
        }
    }

    // Count bytes actually read, including a one-byte overlong witness.
    // No growing buffer, retry on EINTR, unchecked partial parse or read beyond
    // the cap+1 sentinel. A read iteration either advances or reaches EOF.
    fn read_bounded<'a>(
        input: &mut impl Read,
        buf: &'a mut [u8],
        cap: usize,
        cancel: &AtomicBool,
    ) -> Result<&'a [u8], ReadFailure> {
        let bound = cap.checked_add(1).ok_or(ReadFailure::Invariant)?;
        let buf = buf.get_mut(..bound).ok_or(ReadFailure::Invariant)?;
        let mut used = 0usize;
        loop {
            read_cancel(cancel)?;
            let end = (used + READ_CHUNK).min(bound);
            let result = input.read(&mut buf[used..end]);
            read_cancel(cancel)?;
            let count = result?;
            if count > end - used {
                return Err(ReadFailure::Invariant);
            }
            if count == 0 {
                return Ok(&buf[..used]);
            }
            used += count;
            if used > cap {
                return Err(ReadFailure::Unavailable(Reason::TooLarge));
            }
        }
    }

    const FILE_CAP: usize = 65_536;
    const READ_CHUNK: usize = 4096;
    impl ProcFile {
        fn cap(self) -> usize {
            FILE_CAP
        }
    }

    type Parsed<T> = Result<T, Reason>;
    type Report<T> = Result<T, LinuxProbeErrorV1>;

    #[derive(Clone, Copy)]
    struct Meminfo {
        limit: Parsed<u64>,
        used: Parsed<u64>,
        available: Parsed<u64>,
    }
    impl Meminfo {
        fn unavailable(reason: Reason) -> Self {
            Self {
                limit: Err(reason),
                used: Err(reason),
                available: Err(reason),
            }
        }
        fn remaining(self) -> Parsed<u64> {
            Ok(self.limit?.saturating_sub(self.used?))
        }
    }

    fn read_sample<T>(
        source: &mut impl Source,
        file: ProcFile,
        scratch: &mut [u8],
        cancel: &AtomicBool,
        parse: impl FnOnce(&[u8]) -> T,
        unavailable: impl FnOnce(Reason) -> T,
    ) -> Report<T> {
        check_cancel(cancel)?;
        let read = source.read(file, scratch, cancel);
        check_cancel(cancel)?;
        let result = match read {
            Ok(bytes) if bytes.len() <= FILE_CAP => parse(bytes),
            Ok(_) => return Err(probe_error(LinuxProbeErrorCodeV1::Invariant)),
            Err(ReadFailure::Unavailable(reason)) => unavailable(reason),
            Err(ReadFailure::Cancelled) => {
                return Err(probe_error(LinuxProbeErrorCodeV1::Cancelled));
            }
            Err(ReadFailure::Invariant) => {
                return Err(probe_error(LinuxProbeErrorCodeV1::Invariant));
            }
        };
        check_cancel(cancel)?;
        Ok(result)
    }

    fn limits_sample(
        source: &mut impl Source,
        scratch: &mut [u8],
        cancel: &AtomicBool,
    ) -> Report<Parsed<LimitRow>> {
        read_sample(source, ProcFile::Limits, scratch, cancel, parse_limits, Err)
    }
    fn status_sample(
        source: &mut impl Source,
        scratch: &mut [u8],
        cancel: &AtomicBool,
    ) -> Report<Parsed<u64>> {
        read_sample(
            source,
            ProcFile::Status,
            scratch,
            cancel,
            |bytes| parse_kb_field(bytes, b"VmSize"),
            Err,
        )
    }
    fn mode_sample(
        source: &mut impl Source,
        scratch: &mut [u8],
        cancel: &AtomicBool,
    ) -> Report<Parsed<u8>> {
        read_sample(source, ProcFile::Mode, scratch, cancel, parse_mode, Err)
    }
    fn meminfo_sample(
        source: &mut impl Source,
        scratch: &mut [u8],
        cancel: &AtomicBool,
    ) -> Report<Meminfo> {
        read_sample(
            source,
            ProcFile::Meminfo,
            scratch,
            cancel,
            |bytes| Meminfo {
                limit: parse_kb_field(bytes, b"CommitLimit"),
                used: parse_kb_field(bytes, b"Committed_AS"),
                available: parse_kb_field(bytes, b"MemAvailable"),
            },
            Meminfo::unavailable,
        )
    }

    type FactEvidence = (Fact<u64>, Reason);
    fn measured(value: Parsed<u64>) -> FactEvidence {
        match value {
            Ok(bytes) => (Fact::Known(bytes), Reason::Measured),
            Err(reason) => (Fact::Unknown, reason),
        }
    }
    fn address_evidence(
        limit_a: Parsed<LimitRow>,
        limit_b: Parsed<LimitRow>,
        status_a: Parsed<u64>,
        status_b: Parsed<u64>,
    ) -> FactEvidence {
        let remaining = || -> Parsed<u64> {
            let a = limit_a?;
            let b = limit_b?;
            if a != b {
                return Err(Reason::Changed);
            }
            let Some(limit) = a.soft else {
                // Use the same explicit NA path outside the closure.
                return Err(Reason::ExplicitUnlimited);
            };
            Ok(limit.saturating_sub(status_a?.max(status_b?)))
        };
        match remaining() {
            Err(Reason::ExplicitUnlimited) => (Fact::NotApplicable, Reason::ExplicitUnlimited),
            other => measured(other),
        }
    }
    fn commit_evidence(
        mode_a: Parsed<u8>,
        mode_b: Parsed<u8>,
        mem_a: Meminfo,
        mem_b: Meminfo,
    ) -> FactEvidence {
        let cap = || -> Parsed<u64> {
            let a = mode_a?;
            let b = mode_b?;
            if a != b {
                return Err(Reason::Changed);
            }
            if a != 2 {
                return Err(Reason::ModeNotStrict);
            }
            Ok(mem_a.remaining()?.min(mem_b.remaining()?))
        };
        match cap() {
            Err(Reason::ModeNotStrict) => (Fact::NotApplicable, Reason::ModeNotStrict),
            other => measured(other),
        }
    }

    pub(super) fn sample(
        observation_id: u64,
        workspace: &mut [u8],
        cancel: &AtomicBool,
    ) -> Report<LinuxObservationV1> {
        sample_with(&mut ProcSource, observation_id, workspace, cancel)
    }
    fn sample_with(
        source: &mut impl Source,
        observation_id: u64,
        workspace: &mut [u8],
        cancel: &AtomicBool,
    ) -> Report<LinuxObservationV1> {
        check_cancel(cancel)?;
        if workspace.len() != LINUX_PROBE_WORKSPACE_BYTES_V1 {
            return Err(probe_error(LinuxProbeErrorCodeV1::Invariant));
        }
        for chunk in workspace.chunks_mut(READ_CHUNK) {
            check_cancel(cancel)?;
            chunk.fill(0);
            check_cancel(cancel)?;
        }
        // The same scratch is reused; parsed evidence is fixed-size, by value.
        let limit_a = limits_sample(source, workspace, cancel)?;
        let status_a = status_sample(source, workspace, cancel)?;
        let mode_a = mode_sample(source, workspace, cancel)?;
        let mem_a = meminfo_sample(source, workspace, cancel)?;
        check_cancel(cancel)?;
        let hint = source.worker_hint();
        check_cancel(cancel)?;
        let mem_b = meminfo_sample(source, workspace, cancel)?;
        let mode_b = mode_sample(source, workspace, cancel)?;
        let status_b = status_sample(source, workspace, cancel)?;
        let limit_b = limits_sample(source, workspace, cancel)?;

        let (address_remaining, address) = address_evidence(limit_a, limit_b, status_a, status_b);
        let (commit_remaining, commit) = commit_evidence(mode_a, mode_b, mem_a, mem_b);
        let (physical_available, physical) =
            measured(mem_a.available.and_then(|a| Ok(a.min(mem_b.available?))));
        let result = LinuxObservationV1 {
            facts: EnvironmentFactsV1 {
                observation_id,
                address_remaining,
                process_group_remaining: Fact::Unknown,
                commit_remaining,
                physical_available,
                disk_available: Fact::Unknown,
                workers_available: Fact::Unknown,
            },
            evidence: LinuxProbeEvidenceV1 {
                address,
                process_group: Reason::UnsupportedProvider,
                commit,
                physical,
                disk: Reason::UnsupportedProvider,
                workers: Reason::UnsupportedProvider,
                std_worker_hint: hint,
                cgroup_ancestors: 0,
                full_hierarchy: false,
            },
        };
        check_cancel(cancel)?;
        Ok(result)
    }

    // LF records, including a final complete EOF record. HWS is only space/tab.
    fn hws(byte: u8) -> bool {
        matches!(byte, b' ' | b'\t')
    }
    fn trim_start_hws(bytes: &[u8]) -> &[u8] {
        let offset = bytes.iter().position(|b| !hws(*b)).unwrap_or(bytes.len());
        &bytes[offset..]
    }
    fn tokens(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
        bytes.split(|b| hws(*b)).filter(|word| !word.is_empty())
    }
    fn lines(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
        bytes.split(|b| *b == b'\n')
    }
    fn is_decimal(word: &[u8]) -> bool {
        !word.is_empty() && word.iter().all(u8::is_ascii_digit)
    }
    fn decimal(word: &[u8]) -> Parsed<u64> {
        if !is_decimal(word) {
            return Err(Reason::Malformed);
        }
        word.iter().try_fold(0u64, |value, digit| {
            value
                .checked_mul(10)
                .and_then(|v| v.checked_add(u64::from(*digit - b'0')))
                .ok_or(Reason::Overflow)
        })
    }
    fn is_limit_word(word: &[u8]) -> bool {
        word == b"unlimited" || is_decimal(word)
    }
    fn limit_word(word: &[u8]) -> Parsed<Option<u64>> {
        if word == b"unlimited" {
            Ok(None)
        } else {
            decimal(word).map(Some)
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct LimitRow {
        soft: Option<u64>,
        hard: Option<u64>,
    }

    // Uniqueness is checked before any grammar/conversion of a matching row.
    fn unique_line(bytes: &[u8], relevant: impl Fn(&[u8]) -> bool) -> Parsed<&[u8]> {
        let mut found = None;
        for line in lines(bytes) {
            if relevant(line) {
                if found.is_some() {
                    return Err(Reason::Ambiguous);
                }
                found = Some(line);
            }
        }
        found.ok_or(Reason::Missing)
    }

    fn is_address_line(line: &[u8]) -> bool {
        let mut parts = tokens(line);
        parts.next() == Some(b"Max".as_slice())
            && parts.next() == Some(b"address".as_slice())
            && parts.next() == Some(b"space".as_slice())
    }
    fn parse_limits(bytes: &[u8]) -> Parsed<LimitRow> {
        let line = unique_line(bytes, is_address_line)?;
        let mut parts = tokens(line).skip(3);
        let soft = parts.next().ok_or(Reason::Malformed)?;
        let hard = parts.next().ok_or(Reason::Malformed)?;
        if parts.next() != Some(b"bytes".as_slice())
            || parts.next().is_some()
            || !is_limit_word(soft)
            || !is_limit_word(hard)
        {
            return Err(Reason::Malformed);
        }
        let soft = limit_word(soft)?;
        let hard = limit_word(hard)?;
        match (soft, hard) {
            (None, Some(_)) => Err(Reason::Malformed),
            (Some(soft), Some(hard)) if soft > hard => Err(Reason::Malformed),
            _ => Ok(LimitRow { soft, hard }),
        }
    }

    fn is_field_line(line: &[u8], key: &[u8]) -> bool {
        trim_start_hws(line)
            .strip_prefix(key)
            .is_some_and(|rest| rest.first().is_none_or(|b| *b == b':' || hws(*b)))
    }
    fn parse_kb_field(bytes: &[u8], key: &[u8]) -> Parsed<u64> {
        let line = unique_line(bytes, |line| is_field_line(line, key))?;
        let raw = trim_start_hws(line)
            .strip_prefix(key)
            .and_then(|rest| rest.strip_prefix(b":"))
            .ok_or(Reason::Malformed)?;
        let mut parts = tokens(raw);
        let number = parts.next().ok_or(Reason::Malformed)?;
        if parts.next() != Some(b"kB".as_slice()) || parts.next().is_some() || !is_decimal(number) {
            return Err(Reason::Malformed);
        }
        decimal(number)?.checked_mul(1024).ok_or(Reason::Overflow)
    }
    fn parse_mode(bytes: &[u8]) -> Parsed<u8> {
        // Only outer space/tab/LF may be stripped; CR and embedded tokens fail.
        let outer = |b: u8| hws(b) || b == b'\n';
        let start = bytes.iter().position(|b| !outer(*b)).unwrap_or(bytes.len());
        let end = bytes
            .iter()
            .rposition(|b| !outer(*b))
            .map_or(start, |index| index + 1);
        match &bytes[start..end] {
            b"0" => Ok(0),
            b"1" => Ok(1),
            b"2" => Ok(2),
            _ => Err(Reason::Malformed),
        }
    }
    pub(super) mod hierarchy_v1;
}
/// Observe fixed Linux proc facts plus a verified visible full-root cgroup v2
/// domain hierarchy. All results remain independent advisory snapshots. Hidden
/// or unsupported hierarchy yields Unknown; no fallback, reservation, or
/// guaranteed allocation/thread capacity. The old partial probe is unchanged.
pub fn probe_linux_observation_hierarchy_v1(
    observation_id: u64,
    workspace: &mut [u8],
    cancel: &AtomicBool,
) -> Result<LinuxObservationV1, LinuxProbeErrorV1> {
    let report = probe_linux_observation_v1(observation_id, workspace, cancel)?;
    #[cfg(target_os = "linux")]
    {
        linux::hierarchy_v1::sample(
            report,
            &mut workspace[..LINUX_PROBE_WORKSPACE_BYTES_V1],
            cancel,
        )
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = report;
        Err(probe_error(LinuxProbeErrorCodeV1::UnsupportedPlatform))
    }
}
