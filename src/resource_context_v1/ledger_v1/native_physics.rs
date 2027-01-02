//! File/stream adapter for the single authenticated native scheduled engine.
#![allow(clippy::result_large_err)]
use super::*;
mod adaptive_file;
mod adaptive_observation;
mod general_wire;
mod observation;
mod refined_observation;
mod text;
#[cfg(test)]
pub(super) use adaptive_file::TEST_NATIVE_PHYSICS_ADAPTIVE_FILE_CONTEXT_PROBE;
pub use adaptive_file::*;
use adaptive_observation::AdaptiveInputFormat;
pub use adaptive_observation::*;
pub use observation::*;
#[cfg(test)]
pub(super) use refined_observation::TEST_NATIVE_PHYSICS_REFINED_CONTEXT_PROBE;
pub use refined_observation::*;
use std::{
    fmt::{self, Write as _},
    fs::File,
    io::{Read, Write},
    path::Path,
};
#[cfg(test)]
pub(super) use text::TEST_NATIVE_PHYSICS_EVENT_PLAN_CONTEXT_PROBE;
#[cfg(test)]
pub(super) use text::TEST_NATIVE_PHYSICS_TIMED_PLAN_CONTEXT_PROBE;
pub use text::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsOptionsV1 {
    pub limits: ResourceLimitsV1,
    pub slots: LedgerSlotsV1,
    pub input_bytes: u64,
    pub response_bytes: u64,
    pub observe: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsStageV1 {
    Options,
    Context,
    Open,
    Header,
    Extent,
    Topology,
    Parameters,
    Source,
    Structure,
    Ordinals,
    Knots,
    Table,
    Drive,
    Targets,
    Methods,
    Schedule,
    Guess,
    Observe,
    Initial,
    Advance,
    OutputHeader,
    OutputState,
    OutputEnd,
}
use NativePhysicsStageV1 as S;
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativePhysicsCauseV1 {
    InvalidOptions,
    Ledger {
        error: ResourceLedgerErrorV1,
    },
    FileIo {
        offset: u64,
    },
    FileFormat {
        offset: u64,
    },
    TextSyntax {
        offset: u64,
    },
    TextNumber {
        offset: u64,
    },
    TextUnit {
        offset: u64,
    },
    TextCount {
        offset: u64,
    },
    Nonfinite {
        index: u64,
        bits: u64,
        offset: u64,
    },
    InputLimit {
        need: u64,
        cap: u64,
    },
    Extent {
        expected: u64,
        actual: u64,
    },
    Observe {
        index: u64,
        unknowns: u64,
    },
    ResponseLimit {
        need: u64,
        cap: u64,
    },
    OutputIo,
    OutputFormat,
    Source {
        error: NativeMnaErrorV1,
    },
    Drive {
        error: NativeMnaDriveErrorV1,
    },
    Schedule {
        error: NativeMnaDrivenScheduleErrorV1,
    },
    Trajectory {
        error: NativeMnaDrivenScheduledTrajectoryErrorV1,
    },
    Invariant,
}
use NativePhysicsCauseV1 as Cause;
#[derive(Debug, PartialEq)]
pub struct NativePhysicsRunErrorV1 {
    pub stage: NativePhysicsStageV1,
    pub cause: NativePhysicsCauseV1,
    pub accepted_prefix: u64,
    pub emitted_prefix: u64,
    pub response_bytes: u64,
    pub job: Option<ResourceJobSnapshotV1>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsRunReceiptV1 {
    pub diode_devices: u64,
    pub accepted_prefix: u64,
    pub emitted_prefix: u64,
    pub response_bytes: u64,
    pub job: ResourceJobSnapshotV1,
}
type Run<T> = Result<T, NativePhysicsRunErrorV1>;

#[derive(Clone, Copy, Default)]
struct Progress {
    accepted_prefix: u64,
    emitted_prefix: u64,
    response_bytes: u64,
}
impl Progress {
    fn fail(self, stage: S, cause: Cause, job: Option<&JobBudgetV1>) -> NativePhysicsRunErrorV1 {
        NativePhysicsRunErrorV1 {
            stage,
            cause,
            accepted_prefix: self.accepted_prefix,
            emitted_prefix: self.emitted_prefix,
            response_bytes: self.response_bytes,
            job: job.and_then(|j| j.snapshot().ok()),
        }
    }
}
// The compact host path never propagates unrelated numerical diagnostic
// variants through successful ingress, output or control-flow operations.
enum SimpleCause {
    InvalidOptions,
    Ledger { error: E },
    FileIo { offset: u64 },
    FileFormat { offset: u64 },
    TextSyntax { offset: u64 },
    TextNumber { offset: u64 },
    TextUnit { offset: u64 },
    TextCount { offset: u64 },
    Nonfinite { index: u64, bits: u64, offset: u64 },
    InputLimit { need: u64, cap: u64 },
    Extent { expected: u64, actual: u64 },
    Observe { index: u64, unknowns: u64 },
    ResponseLimit { need: u64, cap: u64 },
    OutputIo,
    OutputFormat,
    Invariant,
}
impl From<SimpleCause> for Cause {
    fn from(cause: SimpleCause) -> Self {
        match cause {
            SimpleCause::InvalidOptions => Self::InvalidOptions,
            SimpleCause::Ledger { error } => Self::Ledger { error },
            SimpleCause::FileIo { offset } => Self::FileIo { offset },
            SimpleCause::FileFormat { offset } => Self::FileFormat { offset },
            SimpleCause::TextSyntax { offset } => Self::TextSyntax { offset },
            SimpleCause::TextNumber { offset } => Self::TextNumber { offset },
            SimpleCause::TextUnit { offset } => Self::TextUnit { offset },
            SimpleCause::TextCount { offset } => Self::TextCount { offset },
            SimpleCause::Nonfinite {
                index,
                bits,
                offset,
            } => Self::Nonfinite {
                index,
                bits,
                offset,
            },
            SimpleCause::InputLimit { need, cap } => Self::InputLimit { need, cap },
            SimpleCause::Extent { expected, actual } => Self::Extent { expected, actual },
            SimpleCause::Observe { index, unknowns } => Self::Observe { index, unknowns },
            SimpleCause::ResponseLimit { need, cap } => Self::ResponseLimit { need, cap },
            SimpleCause::OutputIo => Self::OutputIo,
            SimpleCause::OutputFormat => Self::OutputFormat,
            SimpleCause::Invariant => Self::Invariant,
        }
    }
}
struct IngressFailure {
    stage: S,
    cause: SimpleCause,
}
type IngressRun<T> = Result<T, IngressFailure>;
fn ingress_failure(stage: S, cause: SimpleCause) -> IngressFailure {
    IngressFailure { stage, cause }
}
struct Stop;
type SmallRun<T> = Result<T, Stop>;
struct FailureSlot(Option<NativePhysicsRunErrorV1>);
pub(super) const NATIVE_PHYSICS_HOST_FAILURE_SLOT_BYTES_V1: usize = size_of::<FailureSlot>();
impl FailureSlot {
    #[cold]
    #[inline(never)]
    fn record(&mut self, p: Progress, stage: S, cause: Cause, job: Option<&JobBudgetV1>) -> Stop {
        assert!(
            self.0.is_none(),
            "native physics first failure already recorded"
        );
        self.0 = Some(p.fail(stage, cause, job));
        #[cfg(test)]
        {
            let actual = self.0.as_ref().expect("recorded");
            checkpoint(TestPoint::NativePhysicsFailureRecorded {
                stage: actual.stage,
                accepted_prefix: actual.accepted_prefix,
                emitted_prefix: actual.emitted_prefix,
                response_bytes: actual.response_bytes,
                job: actual.job,
            });
        }
        Stop
    }
}
trait HostFailure<P> {
    fn simple(&mut self, p: P, stage: S, cause: SimpleCause, job: Option<&JobBudgetV1>) -> Stop;
    fn ingress(&mut self, cause: IngressFailure, job: &JobBudgetV1) -> Stop;
    fn source(&mut self, p: P, stage: S, error: NativeMnaErrorV1, job: &JobBudgetV1) -> Stop;
    fn drive(&mut self, p: P, error: NativeMnaDriveErrorV1, job: &JobBudgetV1) -> Stop;
    fn schedule(&mut self, p: P, error: NativeMnaDrivenScheduleErrorV1, job: &JobBudgetV1) -> Stop;
    fn trajectory(
        &mut self,
        p: P,
        stage: S,
        error: NativeMnaDrivenScheduledTrajectoryErrorV1,
        job: &JobBudgetV1,
    ) -> Stop;
}
impl HostFailure<Progress> for FailureSlot {
    #[cold]
    #[inline(never)]
    fn simple(
        &mut self,
        p: Progress,
        stage: S,
        cause: SimpleCause,
        job: Option<&JobBudgetV1>,
    ) -> Stop {
        self.record(p, stage, cause.into(), job)
    }
    #[cold]
    #[inline(never)]
    fn ingress(&mut self, cause: IngressFailure, job: &JobBudgetV1) -> Stop {
        self.simple(Progress::default(), cause.stage, cause.cause, Some(job))
    }
    #[cold]
    #[inline(never)]
    fn source(
        &mut self,
        p: Progress,
        stage: S,
        error: NativeMnaErrorV1,
        job: &JobBudgetV1,
    ) -> Stop {
        self.record(p, stage, Cause::Source { error }, Some(job))
    }
    #[cold]
    #[inline(never)]
    fn drive(&mut self, p: Progress, error: NativeMnaDriveErrorV1, job: &JobBudgetV1) -> Stop {
        self.record(p, S::Drive, Cause::Drive { error }, Some(job))
    }
    #[cold]
    #[inline(never)]
    fn schedule(
        &mut self,
        p: Progress,
        error: NativeMnaDrivenScheduleErrorV1,
        job: &JobBudgetV1,
    ) -> Stop {
        self.record(p, S::Schedule, Cause::Schedule { error }, Some(job))
    }
    #[cold]
    #[inline(never)]
    fn trajectory(
        &mut self,
        p: Progress,
        stage: S,
        error: NativeMnaDrivenScheduledTrajectoryErrorV1,
        job: &JobBudgetV1,
    ) -> Stop {
        self.record(p, stage, Cause::Trajectory { error }, Some(job))
    }
}
impl FailureSlot {
    fn ledger(&mut self, p: Progress, stage: S, job: &JobBudgetV1, error: E) -> Stop {
        self.simple(p, stage, SimpleCause::Ledger { error }, Some(job))
    }
}
fn valid_options(o: NativePhysicsOptionsV1) -> bool {
    o.slots.jobs == 1 && o.limits.workers == 1 && o.limits.disk_bytes == 0
}
pub fn quote_native_physics_context_v1(
    options: NativePhysicsOptionsV1,
) -> R<ResourceContextQuoteV1> {
    if !valid_options(options) {
        return Err(error(C::InvalidRequest));
    }
    quote_context_with_shell(
        ResourceRequestV1::ExplicitV1(options.limits),
        options.slots,
        NATIVE_PHYSICS_METADATA_SHELL_BYTES_V1,
    )
}

#[derive(Clone, Copy)]
struct Section {
    offset: u64,
    words: u64,
}
struct DeckHeader {
    nodes: u64,
    devices: u64,
    sections: [Section; 8],
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum DeckLayout {
    Scheduled,
    Adaptive,
}
fn parse_header(
    raw: &[u8; 64],
    actual: u64,
    layout: DeckLayout,
) -> Result<DeckHeader, SimpleCause> {
    let magic = match layout {
        DeckLayout::Scheduled => b"NVMNA001",
        DeckLayout::Adaptive => b"NVMNA002",
    };
    if &raw[..8] != magic {
        return Err(SimpleCause::FileFormat { offset: 0 });
    }
    let word = |at: usize| u64::from_le_bytes(raw[at..at + 8].try_into().expect("header word"));
    let nodes = word(8);
    if nodes as u128 > isize::MAX as u128 {
        return Err(SimpleCause::FileFormat { offset: 8 });
    }
    let devices = word(16);
    let params = word(24);
    let driven = word(32);
    let knots = word(40);
    let targets = word(48);
    if layout == DeckLayout::Adaptive && targets != 0 {
        return Err(SimpleCause::FileFormat { offset: 48 });
    }
    let guess = word(56);
    let records = devices
        .checked_mul(5)
        .ok_or(SimpleCause::FileFormat { offset: 16 })?;
    let table = driven
        .checked_mul(knots)
        .ok_or(SimpleCause::FileFormat { offset: 40 })?;
    let counts = [
        records, params, driven, knots, table, targets, targets, guess,
    ];
    let count_offsets = [16, 24, 32, 40, 40, 48, 48, 56];
    let mut sections = [Section {
        offset: 0,
        words: 0,
    }; 8];
    let mut start = 64u128;
    for (i, n) in counts.into_iter().enumerate() {
        let bytes = u128::from(n) * 8;
        let bad = || SimpleCause::FileFormat {
            offset: count_offsets[i],
        };
        if bytes > isize::MAX as u128 || bytes > usize::MAX as u128 {
            return Err(bad());
        }
        sections[i] = Section {
            offset: u64::try_from(start).map_err(|_| bad())?,
            words: n,
        };
        start = start
            .checked_add(bytes)
            .filter(|x| *x <= u128::from(u64::MAX))
            .ok_or_else(bad)?;
    }
    let expected = u64::try_from(start).map_err(|_| SimpleCause::FileFormat { offset: 56 })?;
    if expected != actual {
        return Err(SimpleCause::Extent { expected, actual });
    }
    Ok(DeckHeader {
        nodes,
        devices,
        sections,
    })
}
fn read_header(file: &mut File, job: &JobBudgetV1, cancel: &AtomicBool) -> IngressRun<[u8; 64]> {
    #[cfg(test)]
    checkpoint(TestPoint::NativePhysicsBeforeHeader {});
    job.debit_ingress(64, 64, cancel)
        .map_err(|e| ingress_failure(S::Header, SimpleCause::Ledger { error: e }))?;
    #[cfg(test)]
    checkpoint(TestPoint::NativePhysicsAfterHeaderAuthorization {});
    let mut raw = [0u8; 64];
    let mut at = 0;
    while at < raw.len() {
        check_cancel(cancel)
            .map_err(|e| ingress_failure(S::Header, SimpleCause::Ledger { error: e }))?;
        let read = file.read(&mut raw[at..]);
        check_cancel(cancel)
            .map_err(|e| ingress_failure(S::Header, SimpleCause::Ledger { error: e }))?;
        let n = read
            .map_err(|_| ingress_failure(S::Header, SimpleCause::FileIo { offset: at as u64 }))?;
        if n == 0 {
            return Err(ingress_failure(
                S::Header,
                SimpleCause::FileFormat { offset: at as u64 },
            ));
        }
        at += n;
    }
    Ok(raw)
}
fn section_cause(error: FileF64Error, section: Section) -> SimpleCause {
    match error {
        FileF64Error::Ledger(error) => SimpleCause::Ledger { error },
        FileF64Error::Format(offset) => SimpleCause::FileFormat { offset },
        FileF64Error::Io(offset) => SimpleCause::FileIo { offset },
        FileF64Error::Nonfinite { index, bits } => SimpleCause::Nonfinite {
            index,
            bits,
            offset: section.offset + 8 * index,
        },
    }
}
fn ingest_f64<'j>(
    job: &'j JobBudgetV1,
    file: &mut File,
    section: Section,
    stage: S,
    final_section: bool,
    cancel: &AtomicBool,
) -> IngressRun<PinnedF64V1<'j>> {
    job.import_f64_file_section(file, section.words, section.offset, final_section, cancel)
        .map_err(|e| ingress_failure(stage, section_cause(e, section)))
}
fn ingest_u64<'j>(
    job: &'j JobBudgetV1,
    file: &mut File,
    section: Section,
    stage: S,
    cancel: &AtomicBool,
) -> IngressRun<PinnedU64V1<'j>> {
    job.import_u64_file_section(file, section.words, section.offset, false, cancel)
        .map_err(|e| ingress_failure(stage, section_cause(e, section)))
}

trait Carrier: Sized {
    const FORMAT: &'static str;
    const ADAPTIVE_FORMAT: AdaptiveInputFormat;
    fn context(
        options: NativePhysicsOptionsV1,
        cancel: &AtomicBool,
    ) -> R<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1)>;
    fn new(file: File, actual: u64) -> Self;
    fn header(
        &mut self,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
        layout: DeckLayout,
    ) -> IngressRun<DeckHeader>;
    fn u64s<'j>(
        &mut self,
        job: &'j JobBudgetV1,
        sec: Section,
        stage: S,
        nodes: u64,
        cancel: &AtomicBool,
    ) -> IngressRun<PinnedU64V1<'j>>;
    #[allow(clippy::too_many_arguments)]
    fn f64s<'j>(
        &mut self,
        job: &'j JobBudgetV1,
        sec: Section,
        stage: S,
        nodes: u64,
        records: Option<&PinnedU64V1<'j>>,
        ordinals: Option<&PinnedU64V1<'j>>,
        cancel: &AtomicBool,
    ) -> IngressRun<PinnedF64V1<'j>>;
}
// Shared stable nonregular input refusal and actual handle/extent check.
fn open_carrier<T: Carrier>(path: &Path, input_cap: u64) -> IngressRun<T> {
    let fail = |cause| ingress_failure(S::Open, cause);
    let preflight = std::fs::metadata(path).map_err(|_| fail(SimpleCause::FileIo { offset: 0 }))?;
    if !preflight.is_file() {
        return Err(fail(SimpleCause::FileFormat { offset: 0 }));
    }
    let file = File::open(path).map_err(|_| fail(SimpleCause::FileIo { offset: 0 }))?;
    let info = file
        .metadata()
        .map_err(|_| fail(SimpleCause::FileIo { offset: 0 }))?;
    if !info.is_file() {
        return Err(fail(SimpleCause::FileFormat { offset: 0 }));
    }
    let actual = info.len();
    if actual > input_cap {
        return Err(fail(SimpleCause::InputLimit {
            need: actual,
            cap: input_cap,
        }));
    }
    Ok(T::new(file, actual))
}
struct BinaryCarrier {
    file: File,
    actual: u64,
}
impl Carrier for BinaryCarrier {
    const FORMAT: &'static str = "NVMNA001";
    const ADAPTIVE_FORMAT: AdaptiveInputFormat = AdaptiveInputFormat::Binary;
    fn context(
        options: NativePhysicsOptionsV1,
        cancel: &AtomicBool,
    ) -> R<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1)> {
        group_native::create_native_physics_scheduled_context_v1(
            ResourceRequestV1::ExplicitV1(options.limits),
            options.slots,
            cancel,
        )
    }
    fn new(file: File, actual: u64) -> Self {
        Self { file, actual }
    }
    fn header(
        &mut self,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
        layout: DeckLayout,
    ) -> IngressRun<DeckHeader> {
        let raw = read_header(&mut self.file, job, cancel)?;
        parse_header(&raw, self.actual, layout).map_err(|cause| {
            let stage = match cause {
                SimpleCause::Extent { .. } | SimpleCause::FileFormat { offset: 8..=56 } => {
                    S::Extent
                }
                _ => S::Header,
            };
            ingress_failure(stage, cause)
        })
    }
    fn u64s<'j>(
        &mut self,
        job: &'j JobBudgetV1,
        sec: Section,
        stage: S,
        _nodes: u64,
        cancel: &AtomicBool,
    ) -> IngressRun<PinnedU64V1<'j>> {
        ingest_u64(job, &mut self.file, sec, stage, cancel)
    }
    #[allow(clippy::too_many_arguments)] // Same typed carrier boundary as text.
    fn f64s<'j>(
        &mut self,
        job: &'j JobBudgetV1,
        sec: Section,
        stage: S,
        _nodes: u64,
        _records: Option<&PinnedU64V1<'j>>,
        _ordinals: Option<&PinnedU64V1<'j>>,
        cancel: &AtomicBool,
    ) -> IngressRun<PinnedF64V1<'j>> {
        ingest_f64(job, &mut self.file, sec, stage, stage == S::Guess, cancel)
    }
}
pub fn quote_native_physics_text_context_v1(
    options: NativePhysicsOptionsV1,
) -> R<ResourceContextQuoteV1> {
    if !valid_options(options) {
        return Err(error(C::InvalidRequest));
    }
    quote_context_with_shell(
        ResourceRequestV1::ExplicitV1(options.limits),
        options.slots,
        NATIVE_PHYSICS_TEXT_METADATA_SHELL_BYTES_V1,
    )
}
pub fn run_native_physics_text_v1(
    path: &Path,
    options: NativePhysicsOptionsV1,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> Run<NativePhysicsRunReceiptV1> {
    run_carrier::<text::TextCursor, true>(path, options, writer, cancel)
}

fn direction_profile_label(
    profile: NativeMnaDirectionProfileV1,
) -> std::result::Result<&'static str, fmt::Error> {
    match profile {
        NativeMnaDirectionProfileV1::ExactOriginalDefectRefinement => {
            Ok("exact-original-defect-refinement")
        }
        NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement => {
            Ok("exact-original-projected-defect-refinement")
        }
        _ => Err(fmt::Error),
    }
}

fn policies(unknowns: u64) -> (GmresPolicyV1, NativeMnaNonlinearPolicyV1) {
    (
        GmresPolicyV1 {
            restart: unknowns.min(32),
            max_iterations: 128,
            relative_tolerance: 2e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-10,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        },
        NativeMnaNonlinearPolicyV1 {
            direction_profile: NativeMnaDirectionProfileV1::ExactOriginalDefectRefinement,
            tolerance: NativeMnaCorrectionToleranceV1 {
                absolute_a: 1e-14,
                absolute_v: 1e-14,
            },
            scales: NativeMnaMeritScaleV1 {
                scale_a: 1.,
                scale_v: 1.,
            },
            initial_damping: 1.,
            minimum_damping: 0.5,
            max_accepted_iterations: 8,
            max_backtracks_per_direction: 4,
        },
    )
}

// Fixed newline-inclusive output buffer. The largest state has at most
// 47 numeric/nullable fields (names <=30, syntax <=5, values <=39
// characters), six short text fields (<=60 each), nested labels/framing
// <=150: at most 3988 bytes. Header/End have fewer fields.
// Every actual append is checked independently of this bound.
const LINE_BYTES: usize = 4096;
struct Line {
    raw: [u8; LINE_BYTES],
    len: usize,
}
impl Line {
    fn new() -> Self {
        Self {
            raw: [0; LINE_BYTES],
            len: 0,
        }
    }
    fn bytes(&self) -> &[u8] {
        &self.raw[..self.len]
    }
}
impl fmt::Write for Line {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let end = self
            .len
            .checked_add(text.len())
            .filter(|e| *e <= LINE_BYTES)
            .ok_or(fmt::Error)?;
        self.raw[self.len..end].copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}
fn optional(line: &mut Line, value: Option<u64>) -> fmt::Result {
    match value {
        Some(x) => write!(line, "{x}"),
        None => line.write_str("null"),
    }
}
fn pair(line: &mut Line, x: [ResourceOwnerIdV1; 2]) -> fmt::Result {
    write!(
        line,
        "[[{},{}],[{},{}]]",
        x[0].slot, x[0].generation, x[1].slot, x[1].generation
    )
}
const fn header_work(diode_devices: u64) -> u128 {
    if diode_devices == 0 { 128 } else { 144 }
}
const fn state_work(diode_devices: u64) -> u128 {
    if diode_devices == 0 { 128 } else { 192 }
}
fn header_diode(line: &mut Line, devices: u64, diode_devices: u64) -> fmt::Result {
    if diode_devices > devices {
        return Err(fmt::Error);
    }
    if diode_devices != 0 {
        write!(line, ",\"diode_devices\":{}", diode_devices)?;
    }
    Ok(())
}
fn physical_diode(
    line: &mut Line,
    physical: &NativeMnaPhysicalReceiptV1,
    diode_devices: u64,
    initial: bool,
) -> fmt::Result {
    let Some(d) = physical.diode.as_ref() else {
        return if diode_devices == 0 {
            Ok(())
        } else {
            Err(fmt::Error)
        };
    };
    if diode_devices == 0
        || d.device_count != diode_devices
        || !d.absorbed_w.is_finite()
        || d.absorbed_w < 0.
        || d.interval_work_j.is_none() != initial
        || d.interval_work_j
            .is_some_and(|work| !work.is_finite() || work < 0.)
    {
        return Err(fmt::Error);
    }
    write!(
        line,
        ",\"diode\":{{\"device_count\":{},\"absorbed_w\":{:.17e},\"interval_work_j\":",
        d.device_count, d.absorbed_w
    )?;
    if let Some(work) = d.interval_work_j {
        write!(line, "{work:.17e}")?;
    } else {
        line.write_str("null")?;
    }
    line.write_str("}")
}

fn physical_object(
    line: &mut Line,
    physical: &NativeMnaPhysicalReceiptV1,
    diode_devices: u64,
    initial: bool,
) -> fmt::Result {
    write!(
        line,
        "{{\"max_kcl_a\":{:.17e},\"max_kcl_relative\":{:.17e},\"max_voltage_source_relative\":{:.17e},\"max_storage_relative\":{:.17e},\"source_delivered_w\":{:.17e},\"resistor_absorbed_w\":{:.17e},\"capacitor_absorbed_w\":{:.17e},\"inductor_absorbed_w\":{:.17e},\"power_balance_w\":{:.17e},\"capacitor_stored_j\":{:.17e},\"inductor_stored_j\":{:.17e},\"energy\":",
        physical.max_kcl_a,
        physical.max_kcl_relative,
        physical.max_voltage_source_relative,
        physical.max_storage_relative,
        physical.source_delivered_w,
        physical.resistor_absorbed_w,
        physical.capacitor_absorbed_w,
        physical.inductor_absorbed_w,
        physical.power_balance_w,
        physical.capacitor_stored_j,
        physical.inductor_stored_j
    )?;
    energy_line(line, physical.energy)?;
    physical_diode(line, physical, diode_devices, initial)?;
    line.write_str("}")
}
fn observation_prefix(
    line: &mut Line,
    schema: u8,
    ordinal: u64,
    start: u64,
    count: u64,
) -> fmt::Result {
    write!(
        line,
        "{{\"schema\":{schema},\"kind\":\"observations\",\"ordinal\":{ordinal},\"first_index\":{start},\"count\":{count},\"values\":["
    )
}
fn observation_value(
    line: &mut Line,
    index: u64,
    nodes: u64,
    value: f64,
    first: bool,
) -> fmt::Result {
    if !value.is_finite() {
        return Err(fmt::Error);
    }
    if !first {
        line.write_str(",")?;
    }
    let unit = if index < nodes { "V" } else { "A" };
    write!(
        line,
        "{{\"index\":{index},\"unit\":\"{unit}\",\"bits\":\"{:016x}\",\"value\":{:.17e}}}",
        value.to_bits(),
        value
    )
}

#[allow(clippy::too_many_arguments)] // Explicit actual descriptors and chosen policies.
fn header_line<T: Carrier>(
    line: &mut Line,
    src: NativeMnaSourceDescriptorV1,
    diode_devices: u64,
    structure: &NativeMnaStructureReceiptV1,
    plan: NativeMnaDrivenScheduleDescriptorV1,
    opts: NativePhysicsOptionsV1,
    unit: &str,
    gm: GmresPolicyV1,
    policy: NativeMnaNonlinearPolicyV1,
) -> fmt::Result {
    write!(
        line,
        "{{\"schema\":1,\"kind\":\"header\",\"scope\":\"native-scheduled-discrete-v1\",\"format\":\"{}\",\"nodes\":{},\"devices\":{},\"unknowns\":{},\"targets\":{},\"observe\":{},\"unit\":\"{}\"",
        T::FORMAT,
        src.nodes,
        src.devices,
        src.unknowns,
        plan.count,
        opts.observe,
        unit
    )?;
    header_diode(line, src.devices, diode_devices)?;
    line.write_str(",\"source_owner_ids\":")?;
    pair(line, src.source_owner_ids)?;
    line.write_str(",\"structure_owner_ids\":")?;
    pair(line, structure.owner_ids)?;
    line.write_str(",\"plan_owner_ids\":")?;
    pair(line, plan.owner_ids)?;
    writeln!(
        line,
        ",\"policy\":{{\"direction_profile\":\"{}\",\"restart\":{},\"max_iterations\":{},\"relative_tolerance\":{:.17e},\"absolute_tolerance\":{:.17e},\"orthogonality_tolerance\":{:.17e},\"breakdown_tolerance\":{:.17e},\"pivot_tolerance\":{:.17e},\"absolute_a\":{:.17e},\"absolute_v\":{:.17e},\"scale_a\":{:.17e},\"scale_v\":{:.17e},\"initial_damping\":{:.17e},\"minimum_damping\":{:.17e},\"max_accepted_iterations\":{},\"max_backtracks_per_direction\":{}}}}}",
        direction_profile_label(policy.direction_profile)?,
        gm.restart,
        gm.max_iterations,
        gm.relative_tolerance,
        gm.absolute_tolerance,
        gm.orthogonality_tolerance,
        gm.breakdown_tolerance,
        gm.pivot_tolerance,
        policy.tolerance.absolute_a,
        policy.tolerance.absolute_v,
        policy.scales.scale_a,
        policy.scales.scale_v,
        policy.initial_damping,
        policy.minimum_damping,
        policy.max_accepted_iterations,
        policy.max_backtracks_per_direction
    )
}
macro_rules! energy_fields {
    ($line:ident,$e:ident,$kind:literal,$($field:ident),+ $(,)?) => {{
        write!($line,concat!("{{\"kind\":\"", $kind,"\""))?;
        $(write!($line,concat!(",\"",stringify!($field),"\":{:.17e}"),$e.$field)?;)+
        $line.write_str("}")
    }};
}
fn energy_line(line: &mut Line, energy: Option<NativeRlcIntervalEnergyV1>) -> fmt::Result {
    match energy {
        None => line.write_str("null"),
        Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) => energy_fields!(
            line,
            e,
            "be",
            source_work_j,
            resistor_work_j,
            capacitor_change_j,
            inductor_change_j,
            capacitor_be_damping_j,
            inductor_be_damping_j,
            energy_balance_j,
            reciprocal_mismatch_bound,
            max_storage_energy_defect_j,
            energy_allowance_j
        ),
        Some(NativeRlcIntervalEnergyV1::Bdf2(e)) => energy_fields!(
            line,
            e,
            "bdf2-fixed",
            source_work_j,
            resistor_work_j,
            capacitor_change_j,
            inductor_change_j,
            capacitor_discrete_defect_j,
            inductor_discrete_defect_j,
            capacitor_g_change_j,
            inductor_g_change_j,
            capacitor_g_dissipation_j,
            inductor_g_dissipation_j,
            energy_balance_j,
            reciprocal_mismatch_bound,
            max_storage_energy_defect_j,
            max_g_identity_defect_j,
            energy_allowance_j
        ),
        Some(NativeRlcIntervalEnergyV1::VariableBdf2(e)) => energy_fields!(
            line,
            e,
            "bdf2-variable",
            source_work_j,
            resistor_work_j,
            capacitor_change_j,
            inductor_change_j,
            capacitor_discrete_defect_j,
            inductor_discrete_defect_j,
            energy_balance_j,
            reciprocal_mismatch_bound,
            max_storage_energy_defect_j,
            energy_allowance_j
        ),
    }
}
fn state_line(
    line: &mut Line,
    selection: &NativeMnaDrivenScheduleSelectionReceiptV1,
    receipt: &NativeMnaDrivenAcceptanceReceiptV1,
    older: Option<u64>,
    value: f64,
    diode_devices: u64,
) -> fmt::Result {
    let r = &receipt.acceptance;
    let d = &r.state;
    let physical = &r.physical.physical;
    let method = match (d.method, physical.energy) {
        (NativeMnaEvaluationMethodV1::Initial, None) => "initial",
        (
            NativeMnaEvaluationMethodV1::BackwardEuler,
            Some(NativeRlcIntervalEnergyV1::BackwardEuler(_)),
        ) => "be",
        (NativeMnaEvaluationMethodV1::Bdf2, Some(NativeRlcIntervalEnergyV1::Bdf2(_))) => {
            "bdf2-fixed"
        }
        (NativeMnaEvaluationMethodV1::Bdf2, Some(NativeRlcIntervalEnergyV1::VariableBdf2(_))) => {
            "bdf2-variable"
        }
        _ => return Err(fmt::Error),
    };
    if !value.is_finite() {
        return Err(fmt::Error);
    }
    let sample = match receipt.sample {
        NativeMnaDrivePwlReceiptV1::Exact(_) => "exact",
        NativeMnaDrivePwlReceiptV1::Interpolated(_) => "interpolated",
    };
    let disposition = match r.disposition {
        NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate => "repinned-adequate",
        NativeMnaInitialAcceptanceDispositionV1::MovedCorrected => "moved-corrected",
    };
    let n = &r.nonlinear.counts;
    let w = &selection.work;
    write!(
        line,
        "{{\"schema\":1,\"kind\":\"accepted\",\"ordinal\":{},\"time_bits\":\"{:016x}\",\"time\":{:.17e},\"method_tag\":{},\"method\":\"{}\",\"lineage\":{},\"predecessor\":",
        selection.ordinal,
        d.time_bits,
        f64::from_bits(d.time_bits),
        selection.method_tag,
        method,
        d.lineage_id
    )?;
    optional(line, d.predecessor_lineage_id)?;
    line.write_str(",\"older\":")?;
    optional(line, older)?;
    write!(
        line,
        ",\"value_bits\":\"{:016x}\",\"value\":{:.17e},\"sample\":\"{}\",\"disposition\":\"{}\",\"nonlinear\":{{\"directions_issued\":{},\"directions_completed\":{},\"trials_issued\":{},\"trials_completed\":{},\"accepted_iterations\":{},\"rejected_trials\":{}}},\"selection\":{{\"prepaid\":{},\"authorized\":{},\"unused\":{},\"actions\":{},\"refills\":{},\"barriers\":{}}},\"physical\":",
        value.to_bits(),
        value,
        sample,
        disposition,
        n.directions_issued,
        n.directions_completed,
        n.trials_issued,
        n.trials_completed,
        n.accepted_iterations,
        n.rejected_trials,
        w.prepaid,
        w.authorized,
        w.unused,
        w.actions,
        w.refills,
        w.barriers,
    )?;
    physical_object(line, physical, diode_devices, method == "initial")?;
    line.write_str("}\n")
}
fn end_line(
    line: &mut Line,
    p: Progress,
    job: ResourceJobSnapshotV1,
    opts: NativePhysicsOptionsV1,
) -> fmt::Result {
    writeln!(
        line,
        "{{\"schema\":1,\"kind\":\"end\",\"scope\":\"native-scheduled-discrete-v1\",\"accepted_prefix\":{},\"emitted_prefix\":{},\"response_before_end\":{},\"work_spent\":{},\"payload_before_end\":{},\"peak_resident_bytes\":{},\"limits\":{{\"resident_bytes\":{},\"work_credits\":{},\"payload_bytes\":{},\"metadata_bytes\":{},\"response_bytes\":{}}},\"verified_external\":false,\"lte\":false}}",
        p.accepted_prefix,
        p.emitted_prefix,
        p.response_bytes,
        job.work_spent,
        job.payload_spent,
        job.peak_resident_bytes,
        opts.limits.resident_bytes,
        opts.limits.work_credits,
        opts.limits.payload_bytes,
        opts.slots.metadata_bytes,
        opts.response_bytes
    )
}
fn begin_frame(
    job: &JobBudgetV1,
    p: Progress,
    stage: S,
    cost: u128,
    cancel: &AtomicBool,
    fail: &mut FailureSlot,
) -> SmallRun<()> {
    #[cfg(test)]
    checkpoint(TestPoint::NativePhysicsBeforeOutputWork {
        stage,
        accepted_prefix: p.accepted_prefix,
        emitted_prefix: p.emitted_prefix,
    });
    job.debit_work(cost, cancel)
        .map_err(|e| fail.ledger(p, stage, job, e))?;
    #[cfg(test)]
    checkpoint(TestPoint::NativePhysicsAfterOutputWork {
        stage,
        accepted_prefix: p.accepted_prefix,
        emitted_prefix: p.emitted_prefix,
    });
    if cost != 128 {
        check_cancel(cancel).map_err(|e| fail.ledger(p, stage, job, e))?;
    }
    Ok(())
}
fn authorize_frame(
    job: &JobBudgetV1,
    p: &mut Progress,
    stage: S,
    line: &Line,
    opts: NativePhysicsOptionsV1,
    cancel: &AtomicBool,
    fail: &mut FailureSlot,
) -> SmallRun<()> {
    let bytes = line.len as u64;
    let next = p
        .response_bytes
        .checked_add(bytes)
        .ok_or_else(|| fail.simple(*p, stage, SimpleCause::Invariant, Some(job)))?;
    if next > opts.response_bytes {
        return Err(fail.simple(
            *p,
            stage,
            SimpleCause::ResponseLimit {
                need: next,
                cap: opts.response_bytes,
            },
            Some(job),
        ));
    }
    job.debit_payload(bytes, cancel)
        .map_err(|e| fail.ledger(*p, stage, job, e))?;
    p.response_bytes = next;
    Ok(())
}
fn write_frame(
    job: &JobBudgetV1,
    p: &mut Progress,
    stage: S,
    line: &Line,
    writer: &mut dyn Write,
    fail: &mut FailureSlot,
) -> SmallRun<()> {
    #[cfg(test)]
    checkpoint(TestPoint::NativePhysicsBeforeOutputWrite {
        stage,
        bytes: line.len as u64,
        accepted_prefix: p.accepted_prefix,
        emitted_prefix: p.emitted_prefix,
    });
    writer
        .write_all(line.bytes())
        .and_then(|()| writer.flush())
        .map_err(|_| fail.simple(*p, stage, SimpleCause::OutputIo, Some(job)))?;
    if stage == S::OutputState {
        p.emitted_prefix = p.accepted_prefix;
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)] // Explicit metered output and causal failure slot.
fn emit_frame(
    job: &JobBudgetV1,
    p: &mut Progress,
    stage: S,
    line: &Line,
    opts: NativePhysicsOptionsV1,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
    fail: &mut FailureSlot,
) -> SmallRun<()> {
    authorize_frame(job, p, stage, line, opts, cancel, fail)?;
    write_frame(job, p, stage, line, writer, fail)
}
trait HostLane {
    type Options: Copy;
    type Capability;
    const REFINED: bool;
    type Progress: Copy + Default;
    type Slot: HostFailure<Self::Progress>;
    type Resolved: Copy;
    type Receipt;
    fn valid(options: Self::Options) -> bool;
    fn limits(options: Self::Options) -> ResourceLimitsV1;
    fn input_cap(options: Self::Options) -> u64;
    fn context<T: Carrier>(
        options: Self::Options,
        cancel: &AtomicBool,
    ) -> R<(
        ResourceContextV1,
        NativeMnaDrivenScheduledPermitV1,
        Self::Capability,
    )>;
    fn resolve(
        options: Self::Options,
        src: NativeMnaSourceDescriptorV1,
        diode_devices: u64,
        job: &JobBudgetV1,
        p: Self::Progress,
        fail: &mut Self::Slot,
    ) -> SmallRun<Self::Resolved>;
    #[allow(clippy::too_many_arguments)]
    fn emit_header<T: Carrier>(
        job: &JobBudgetV1,
        p: &mut Self::Progress,
        src: NativeMnaSourceDescriptorV1,
        structure: &NativeMnaStructureReceiptV1,
        plan: NativeMnaDrivenScheduleDescriptorV1,
        opts: Self::Options,
        resolved: Self::Resolved,
        gm: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        writer: &mut dyn Write,
        cancel: &AtomicBool,
        fail: &mut Self::Slot,
    ) -> SmallRun<()>;
    fn accept(p: &mut Self::Progress, ordinal: u64);
    #[cfg(test)]
    fn retired(owner: ResourceOwnerIdV1, p: Self::Progress);
    #[allow(clippy::too_many_arguments)]
    fn emit_state(
        job: &JobBudgetV1,
        p: &mut Self::Progress,
        cursor: &NativeMnaDrivenScheduledTrajectoryV1<'_, '_, '_>,
        selection: &NativeMnaDrivenScheduleSelectionReceiptV1,
        receipt: &NativeMnaDrivenAcceptanceReceiptV1,
        older: Option<u64>,
        opts: Self::Options,
        resolved: Self::Resolved,
        writer: &mut dyn Write,
        cancel: &AtomicBool,
        fail: &mut Self::Slot,
    ) -> SmallRun<()>;
    // Only the refined static lane enters this method. The ordinary
    // call site remains direct and never constructs a capability borrow.
    #[allow(clippy::too_many_arguments)]
    fn pull_refined<'j>(
        _job: &'j JobBudgetV1,
        _permit: &mut NativeMnaDrivenScheduledPermitV1,
        _capability: &Self::Capability,
        _cursor: &mut NativeMnaDrivenScheduledTrajectoryV1<'_, '_, 'j>,
        _structure: &NativeMnaStructureV1<'j>,
        _program: &NativeMnaDriveProgramV1<'_, 'j>,
        _gm: GmresPolicyV1,
        _policy: NativeMnaNonlinearPolicyV1,
        _p: &mut Self::Progress,
        _opts: Self::Options,
        _resolved: Self::Resolved,
        _writer: &mut dyn Write,
        _cancel: &AtomicBool,
        _fail: &mut Self::Slot,
    ) -> SmallRun<PullProgress> {
        unreachable!("strict lane cannot perform a refined pull")
    }
    fn footer(
        job: &JobBudgetV1,
        p: &mut Self::Progress,
        options: Self::Options,
        diode_devices: u64,
        writer: &mut dyn Write,
        cancel: &AtomicBool,
        fail: &mut Self::Slot,
    ) -> SmallRun<Self::Receipt>;
}
const _: () = {
    assert!(size_of::<()>() == 0);
    assert!(
        size_of::<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1, ())>()
            == size_of::<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1)>()
    );
    assert!(
        size_of::<R<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1, ())>>()
            == size_of::<R<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1)>>()
    );
};
struct SingleLane;
impl HostLane for SingleLane {
    type Options = NativePhysicsOptionsV1;
    type Capability = ();
    const REFINED: bool = false;
    type Progress = Progress;
    type Slot = FailureSlot;
    type Resolved = u64;
    type Receipt = NativePhysicsRunReceiptV1;
    #[inline(always)]
    fn valid(options: Self::Options) -> bool {
        valid_options(options)
    }
    #[inline(always)]
    fn limits(options: Self::Options) -> ResourceLimitsV1 {
        options.limits
    }
    #[inline(always)]
    fn input_cap(options: Self::Options) -> u64 {
        options.input_bytes
    }
    #[inline(always)]
    fn context<T: Carrier>(
        options: Self::Options,
        cancel: &AtomicBool,
    ) -> R<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1, ())> {
        let (context, permit) = T::context(options, cancel)?;
        Ok((context, permit, ()))
    }
    fn resolve(
        options: Self::Options,
        src: NativeMnaSourceDescriptorV1,
        diode_devices: u64,
        job: &JobBudgetV1,
        p: Progress,
        fail: &mut FailureSlot,
    ) -> SmallRun<u64> {
        if options.observe >= src.unknowns {
            return Err(fail.simple(
                p,
                S::Observe,
                SimpleCause::Observe {
                    index: options.observe,
                    unknowns: src.unknowns,
                },
                Some(job),
            ));
        }
        Ok(diode_devices)
    }
    #[allow(clippy::too_many_arguments)]
    fn emit_header<T: Carrier>(
        job: &JobBudgetV1,
        p: &mut Progress,
        src: NativeMnaSourceDescriptorV1,
        structure: &NativeMnaStructureReceiptV1,
        plan: NativeMnaDrivenScheduleDescriptorV1,
        options: NativePhysicsOptionsV1,
        resolved: u64,
        gm: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        writer: &mut dyn Write,
        cancel: &AtomicBool,
        fail: &mut FailureSlot,
    ) -> SmallRun<()> {
        let unit = if options.observe < src.nodes {
            "V"
        } else {
            "A"
        };
        begin_frame(
            job,
            *p,
            S::OutputHeader,
            header_work(resolved),
            cancel,
            fail,
        )?;
        let mut line = Line::new();
        header_line::<T>(
            &mut line, src, resolved, structure, plan, options, unit, gm, policy,
        )
        .map_err(|_| fail.simple(*p, S::OutputHeader, SimpleCause::OutputFormat, Some(job)))?;
        emit_frame(
            job,
            p,
            S::OutputHeader,
            &line,
            options,
            writer,
            cancel,
            fail,
        )
    }
    #[inline(always)]
    fn accept(p: &mut Progress, ordinal: u64) {
        p.accepted_prefix = ordinal + 1;
    }
    #[cfg(test)]
    fn retired(owner: ResourceOwnerIdV1, p: Progress) {
        checkpoint(TestPoint::NativePhysicsBeforeRetiredDrop {
            owner,
            accepted_prefix: p.accepted_prefix,
            emitted_prefix: p.emitted_prefix,
        });
    }
    #[allow(clippy::too_many_arguments)] // Explicit genuine cursor/receipt, metered job and sink.
    fn emit_state(
        job: &JobBudgetV1,
        p: &mut Progress,
        cursor: &NativeMnaDrivenScheduledTrajectoryV1<'_, '_, '_>,
        selection: &NativeMnaDrivenScheduleSelectionReceiptV1,
        receipt: &NativeMnaDrivenAcceptanceReceiptV1,
        older: Option<u64>,
        opts: NativePhysicsOptionsV1,
        resolved: u64,
        writer: &mut dyn Write,
        cancel: &AtomicBool,
        fail: &mut FailureSlot,
    ) -> SmallRun<()> {
        begin_frame(job, *p, S::OutputState, state_work(resolved), cancel, fail)?;
        let mut line = Line::new();
        let value = *cursor
            .current_as_slice()
            .get(opts.observe as usize)
            .ok_or_else(|| fail.simple(*p, S::OutputState, SimpleCause::Invariant, Some(job)))?;
        state_line(&mut line, selection, receipt, older, value, resolved)
            .map_err(|_| fail.simple(*p, S::OutputState, SimpleCause::OutputFormat, Some(job)))?;
        emit_frame(job, p, S::OutputState, &line, opts, writer, cancel, fail)?;
        Ok(())
    }

    #[inline(never)]
    fn footer(
        job: &JobBudgetV1,
        p: &mut Progress,
        options: NativePhysicsOptionsV1,
        diode_devices: u64,
        writer: &mut dyn Write,
        cancel: &AtomicBool,
        fail: &mut FailureSlot,
    ) -> SmallRun<NativePhysicsRunReceiptV1> {
        begin_frame(job, *p, S::OutputEnd, 128, cancel, fail)?;
        let mut line = Line::new();
        let before = job
            .snapshot()
            .map_err(|e| fail.ledger(*p, S::OutputEnd, job, e))?;
        end_line(&mut line, *p, before, options)
            .map_err(|_| fail.simple(*p, S::OutputEnd, SimpleCause::OutputFormat, Some(job)))?;
        authorize_frame(job, p, S::OutputEnd, &line, options, cancel, fail)?;
        let final_job = job
            .snapshot()
            .map_err(|e| fail.ledger(*p, S::OutputEnd, job, e))?;
        write_frame(job, p, S::OutputEnd, &line, writer, fail)?;
        Ok(NativePhysicsRunReceiptV1 {
            diode_devices,
            accepted_prefix: p.accepted_prefix,
            emitted_prefix: p.emitted_prefix,
            response_bytes: p.response_bytes,
            job: final_job,
        })
    }
}
pub fn run_native_physics_v1(
    path: &Path,
    options: NativePhysicsOptionsV1,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> Run<NativePhysicsRunReceiptV1> {
    run_carrier::<BinaryCarrier, true>(path, options, writer, cancel)
}
/// Explicit diagnostic comparator for the original defect profile; no fallback.
pub fn run_native_physics_original_v1(
    path: &Path,
    options: NativePhysicsOptionsV1,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> Run<NativePhysicsRunReceiptV1> {
    run_carrier::<BinaryCarrier, false>(path, options, writer, cancel)
}
/// Text-carrier equivalent of the explicit original diagnostic comparator.
pub fn run_native_physics_text_original_v1(
    path: &Path,
    options: NativePhysicsOptionsV1,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> Run<NativePhysicsRunReceiptV1> {
    run_carrier::<text::TextCursor, false>(path, options, writer, cancel)
}
fn run_carrier<T: Carrier, const PROJECTED: bool>(
    path: &Path,
    options: NativePhysicsOptionsV1,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> Run<NativePhysicsRunReceiptV1> {
    let mut failure = FailureSlot(None);
    match run_inner::<T, SingleLane, PROJECTED>(path, options, writer, cancel, &mut failure) {
        Ok(receipt) => {
            assert!(
                failure.0.is_none(),
                "native physics success recorded failure"
            );
            Ok(receipt)
        }
        Err(Stop) => Err(failure
            .0
            .take()
            .expect("native physics missing first failure")),
    }
}
#[inline(never)]
fn run_inner<T: Carrier, L: HostLane, const PROJECTED: bool>(
    path: &Path,
    options: L::Options,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
    fail: &mut L::Slot,
) -> SmallRun<L::Receipt> {
    let mut p = L::Progress::default();
    if !L::valid(options) {
        return Err(fail.simple(p, S::Options, SimpleCause::InvalidOptions, None));
    }
    let (ctx, mut permit, capability) = L::context::<T>(options, cancel)
        .map_err(|error| fail.simple(p, S::Context, SimpleCause::Ledger { error }, None))?;
    let job = ctx
        .open_job(L::limits(options), cancel)
        .map_err(|error| fail.simple(p, S::Context, SimpleCause::Ledger { error }, None))?;
    let mut carrier =
        open_carrier::<T>(path, L::input_cap(options)).map_err(|e| fail.ingress(e, &job))?;
    let deck = carrier
        .header(&job, cancel, DeckLayout::Scheduled)
        .map_err(|e| fail.ingress(e, &job))?;
    let sec = deck.sections;
    let records = carrier
        .u64s(&job, sec[0], S::Topology, deck.nodes, cancel)
        .map_err(|e| fail.ingress(e, &job))?;
    let parameters = carrier
        .f64s(
            &job,
            sec[1],
            S::Parameters,
            deck.nodes,
            Some(&records),
            None,
            cancel,
        )
        .map_err(|e| fail.ingress(e, &job))?;
    let source = match job.bind_native_mna_source_v1(deck.nodes, &records, &parameters, cancel) {
        Ok(value) => value,
        Err(error) => return Err(fail.source(p, S::Source, error, &job)),
    };
    let structure = match job.compile_native_mna_structure_v1(&source, cancel) {
        Ok(value) => value,
        Err(error) => return Err(fail.source(p, S::Structure, error, &job)),
    };
    let ordinals = carrier
        .u64s(&job, sec[2], S::Ordinals, deck.nodes, cancel)
        .map_err(|e| fail.ingress(e, &job))?;
    let knots = carrier
        .f64s(&job, sec[3], S::Knots, deck.nodes, None, None, cancel)
        .map_err(|e| fail.ingress(e, &job))?;
    let table = carrier
        .f64s(
            &job,
            sec[4],
            S::Table,
            deck.nodes,
            Some(&records),
            Some(&ordinals),
            cancel,
        )
        .map_err(|e| fail.ingress(e, &job))?;
    let (program, _) =
        match job.bind_native_mna_drive_program_v1(&structure, &ordinals, &knots, &table, cancel) {
            Ok(value) => value,
            Err(error) => return Err(fail.drive(p, error, &job)),
        };
    let targets = carrier
        .f64s(&job, sec[5], S::Targets, deck.nodes, None, None, cancel)
        .map_err(|e| fail.ingress(e, &job))?;
    let methods = carrier
        .u64s(&job, sec[6], S::Methods, deck.nodes, cancel)
        .map_err(|e| fail.ingress(e, &job))?;
    let (plan, _) =
        match job.bind_native_mna_driven_schedule_v1(&permit, &targets, &methods, cancel) {
            Ok(value) => value,
            Err(error) => return Err(fail.schedule(p, error, &job)),
        };
    let guess = carrier
        .f64s(&job, sec[7], S::Guess, deck.nodes, None, None, cancel)
        .map_err(|e| fail.ingress(e, &job))?;
    drop(carrier);
    let structure_receipt = structure.receipt();
    let src = structure_receipt.source;
    if src.devices != deck.devices {
        return Err(fail.simple(p, S::Structure, SimpleCause::Invariant, Some(&job)));
    }
    let diode_devices = source.diode_devices();
    let resolved = L::resolve(options, src, diode_devices, &job, p, fail)?;
    let (gm, mut policy) = policies(src.unknowns);
    if PROJECTED {
        policy.direction_profile =
            NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement;
    }
    L::emit_header::<T>(
        &job,
        &mut p,
        src,
        &structure_receipt,
        plan.descriptor(),
        options,
        resolved,
        gm,
        policy,
        writer,
        cancel,
        fail,
    )?;
    let mut cursor = initial_and_emit::<L>(
        &job,
        &mut permit,
        &plan,
        &structure,
        &guess,
        &program,
        gm,
        policy,
        &mut p,
        options,
        resolved,
        writer,
        cancel,
        fail,
    )?;
    drop(guess);
    if L::REFINED {
        while let PullProgress::More = L::pull_refined(
            &job,
            &mut permit,
            &capability,
            &mut cursor,
            &structure,
            &program,
            gm,
            policy,
            &mut p,
            options,
            resolved,
            writer,
            cancel,
            fail,
        )? {}
    } else {
        while let PullProgress::More = pull_and_emit::<L>(
            &job,
            &mut permit,
            &mut cursor,
            &structure,
            &program,
            gm,
            policy,
            &mut p,
            options,
            resolved,
            writer,
            cancel,
            fail,
        )? {}
    }
    // Keep all genuine retained input owners and cursor live through the footer.
    L::footer(&job, &mut p, options, diode_devices, writer, cancel, fail)
}
// Distinct, small success envelopes release the actual step receipt at the end
// of each phase. No retained full pull or initial receipt in run_inner.
#[inline(never)]
#[allow(clippy::too_many_arguments)] // All are genuine lower transaction inputs.
fn initial_and_emit<'p, 'a, 'j, L: HostLane>(
    job: &'j JobBudgetV1,
    permit: &mut NativeMnaDrivenScheduledPermitV1,
    plan: &'p NativeMnaDrivenScheduleV1<'a, 'j>,
    structure: &NativeMnaStructureV1<'j>,
    guess: &PinnedF64V1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    gm: GmresPolicyV1,
    policy: NativeMnaNonlinearPolicyV1,
    p: &mut L::Progress,
    opts: L::Options,
    resolved: L::Resolved,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
    fail: &mut L::Slot,
) -> SmallRun<NativeMnaDrivenScheduledTrajectoryV1<'p, 'a, 'j>> {
    let (cursor, initial) = match job.start_native_mna_driven_scheduled_trajectory_v1(
        permit, plan, structure, guess, program, gm, policy, cancel,
    ) {
        Ok(value) => value,
        Err(error) => return Err(fail.trajectory(*p, S::Initial, error, job)),
    };
    L::accept(p, initial.selection.ordinal);
    L::emit_state(
        job,
        p,
        &cursor,
        &initial.selection,
        &initial.acceptance,
        None,
        opts,
        resolved,
        writer,
        cancel,
        fail,
    )?;
    Ok(cursor)
}
enum PullProgress {
    More,
    Done,
}
#[inline(never)]
#[allow(clippy::too_many_arguments)] // Actual cursor, permit, policies and metered sink.
fn pull_and_emit<'j, L: HostLane>(
    job: &'j JobBudgetV1,
    permit: &mut NativeMnaDrivenScheduledPermitV1,
    cursor: &mut NativeMnaDrivenScheduledTrajectoryV1<'_, '_, 'j>,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    gm: GmresPolicyV1,
    policy: NativeMnaNonlinearPolicyV1,
    p: &mut L::Progress,
    opts: L::Options,
    resolved: L::Resolved,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
    fail: &mut L::Slot,
) -> SmallRun<PullProgress> {
    let pull = match job.pull_native_mna_driven_scheduled_trajectory_v1(
        permit, cursor, structure, program, None, gm, policy, cancel,
    ) {
        Ok(value) => value,
        Err(error) => return Err(fail.trajectory(*p, S::Advance, error, job)),
    };
    match pull {
        NativeMnaDrivenScheduledPullV1::Finished { last_step_index: _ } => Ok(PullProgress::Done),
        NativeMnaDrivenScheduledPullV1::Advanced { selection, advance } => {
            L::accept(p, selection.ordinal);
            let result = match &advance.receipt {
                NativeMnaDrivenTrajectoryStepReceiptV1::BackwardEuler(receipt) => L::emit_state(
                    job, p, cursor, &selection, receipt, None, opts, resolved, writer, cancel, fail,
                ),
                NativeMnaDrivenTrajectoryStepReceiptV1::Bdf2(receipt) => L::emit_state(
                    job,
                    p,
                    cursor,
                    &selection,
                    &receipt.acceptance,
                    Some(receipt.older_lineage_id),
                    opts,
                    resolved,
                    writer,
                    cancel,
                    fail,
                ),
            };
            // Record error snapshot before retiring the genuine obsolete owner.
            #[cfg(test)]
            if let Some(retired) = &advance.retired {
                L::retired(retired.values().owner_id(), *p);
            }
            drop(advance);
            result?;
            Ok(PullProgress::More)
        }
    }
}
// Genuine outer retained roles. Numeric owner buffers have separate ledger
// capacity admission; these are only inline host handles/metadata.
const HOST_ARGS: usize = size_of::<NativePhysicsOptionsV1>()
    + size_of::<&Path>()
    + size_of::<&mut dyn Write>()
    + size_of::<&AtomicBool>()
    + size_of::<ResourceContextV1>()
    + size_of::<JobBudgetV1>()
    + size_of::<Progress>();
const HOST_CARRIERS: usize = 3 * size_of::<PinnedU64V1>()
    + 5 * size_of::<PinnedF64V1>()
    + size_of::<NativeMnaSourceV1>()
    + size_of::<NativeMnaStructureV1>()
    + size_of::<NativeMnaDriveProgramV1>();
const HOST_FIXED: usize = HOST_ARGS
    + size_of::<u64>() // source diode census retained by host
    + size_of::<DeckHeader>()
    + size_of::<[Section; 8]>()
    + size_of::<NativeMnaStructureReceiptV1>()
    + size_of::<NativeMnaSourceDescriptorV1>()
    + size_of::<GmresPolicyV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>();
const HOST_LOWER: usize = HOST_FIXED + HOST_CARRIERS;
const HOST_NONLOWER: usize = HOST_LOWER
    + size_of::<NativeMnaDrivenScheduledPermitV1>()
    + size_of::<NativeMnaDrivenScheduleV1>()
    + size_of::<NativeMnaDrivenScheduledTrajectoryV1>();
const fn host_max<const N: usize>(a: [usize; N]) -> usize {
    let mut i = 0;
    let mut m = 0;
    while i < N {
        if a[i] > m {
            m = a[i];
        }
        i += 1;
    }
    m
}
// The single caller-owned failure slot is live throughout the compact body.
// A public Cause and its constructing error exist only on the cold failure
// path; the stored slot is a separate actual object, not a numeric allocation.
const HOST_SLOT: usize = NATIVE_PHYSICS_HOST_FAILURE_SLOT_BYTES_V1 + size_of::<&mut FailureSlot>();
// A failure mapper forwards precisely one typed error into Cause. The
// lower Result envelope at its call site is accounted by the phase role;
// this is the actual forwarded payload, moved (not another stored owner).
// Copy/borrow argument sets remain live across mapper -> record -> fail.
const COLD_MAPPER_ARGS: usize = size_of::<&mut FailureSlot>()
    + size_of::<Progress>()
    + size_of::<S>()
    + host_max([size_of::<Option<&JobBudgetV1>>(), size_of::<&JobBudgetV1>()]);
const COLD_RECORD_ARGS: usize = size_of::<&mut FailureSlot>()
    + size_of::<Progress>()
    + size_of::<S>()
    + size_of::<Option<&JobBudgetV1>>();
const PROGRESS_FAIL_ARGS: usize =
    size_of::<Progress>() + size_of::<S>() + size_of::<Option<&JobBudgetV1>>();
const COLD_FORWARDED_PAYLOAD: usize = host_max([
    size_of::<SimpleCause>(),
    size_of::<NativeMnaErrorV1>(),
    size_of::<NativeMnaDriveErrorV1>(),
    size_of::<NativeMnaDrivenScheduleErrorV1>(),
    size_of::<NativeMnaDrivenScheduledTrajectoryErrorV1>(),
    size_of::<Cause>(),
]);
// The moved payload occupies one role; the actual constructing public error
// and recorded outer slot are separate. No repeated public error per token.
// These two actual compact forwarders only precede the simple mapper.
// IngressFailure.cause and ledger's E are moved into that mapper, so their
// payload is already represented by COLD_FORWARDED_PAYLOAD. The distinct
// original copied stage/progress and reborrowed slot/job arguments remain.
const INGRESS_FORWARD_ARGS: usize =
    size_of::<&mut FailureSlot>() + size_of::<S>() + size_of::<&JobBudgetV1>();
const LEDGER_FORWARD_ARGS: usize = size_of::<&mut FailureSlot>()
    + size_of::<Progress>()
    + size_of::<S>()
    + size_of::<&JobBudgetV1>();
const COLD_BOUNDARY: usize = COLD_MAPPER_ARGS
    + COLD_RECORD_ARGS
    + PROGRESS_FAIL_ARGS
    + COLD_FORWARDED_PAYLOAD
    + size_of::<NativePhysicsRunErrorV1>()
    + size_of::<Option<ResourceJobSnapshotV1>>()
    + size_of::<Stop>()
    + host_max([0, INGRESS_FORWARD_ARGS, LEDGER_FORWARD_ARGS]);
const INGRESS_RETURN: usize = host_max([
    size_of::<IngressRun<PinnedU64V1>>(),
    size_of::<IngressRun<PinnedF64V1>>(),
]);
const SOURCE_RETURN: usize = host_max([
    size_of::<Result<NativeMnaSourceV1, NativeMnaErrorV1>>(),
    size_of::<Result<NativeMnaStructureV1, NativeMnaErrorV1>>(),
]);
const DRIVE_RETURN: usize = host_max([
    size_of::<Result<(NativeMnaDriveProgramV1, NativeMnaDriveBindReceiptV1), NativeMnaDriveErrorV1>>(
    ),
    size_of::<
        Result<
            (
                NativeMnaDrivenScheduleV1,
                NativeMnaDrivenScheduleBindReceiptV1,
            ),
            NativeMnaDrivenScheduleErrorV1,
        >,
    >(),
]);
const INITIAL_RETURN: usize = size_of::<
    Result<
        (
            NativeMnaDrivenScheduledTrajectoryV1,
            NativeMnaDrivenScheduledInitialReceiptV1,
        ),
        NativeMnaDrivenScheduledTrajectoryErrorV1,
    >,
>();
const PULL_RETURN: usize =
    size_of::<Result<NativeMnaDrivenScheduledPullV1, NativeMnaDrivenScheduledTrajectoryErrorV1>>();
const PHASE_COMMON_REFS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut NativeMnaDrivenScheduledPermitV1>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&NativeMnaDriveProgramV1>()
    + size_of::<GmresPolicyV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>()
    + size_of::<&mut Progress>()
    + size_of::<NativePhysicsOptionsV1>()
    + size_of::<&mut dyn Write>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut FailureSlot>();
const INITIAL_REFS: usize =
    PHASE_COMMON_REFS + size_of::<&NativeMnaDrivenScheduleV1>() + size_of::<&PinnedF64V1>();
const PULL_REFS: usize = PHASE_COMMON_REFS + size_of::<&mut NativeMnaDrivenScheduledTrajectoryV1>();
const RETAINED_PLAN: usize =
    size_of::<NativeMnaDrivenScheduledPermitV1>() + size_of::<NativeMnaDrivenScheduleV1>();
// Output has real nested borrow/copy roles, separate from the outer
// initial/pull helper. The Line is owned once by its caller; nested helpers
// retain only borrowed Line references. Begin is disjoint from Line creation;
// authorization and write are sequential alternatives, not simultaneous.
const BEGIN_FRAME_ARGS: usize = size_of::<u128>()
    + size_of::<&JobBudgetV1>()
    + size_of::<Progress>()
    + size_of::<S>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut FailureSlot>();
const BEGIN_FRAME_ROLE: usize = BEGIN_FRAME_ARGS
    + size_of::<SmallRun<()>>()
    + host_max([size_of::<Result<(), E>>(), COLD_BOUNDARY]);
const AUTHORIZE_FRAME_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut Progress>()
    + size_of::<S>()
    + size_of::<&Line>()
    + size_of::<NativePhysicsOptionsV1>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut FailureSlot>();
const AUTHORIZE_FRAME_ROLE: usize = AUTHORIZE_FRAME_ARGS
    + size_of::<[u64; 2]>()
    + size_of::<SmallRun<()>>()
    + host_max([size_of::<Result<(), E>>(), COLD_BOUNDARY]);
const WRITE_FRAME_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut Progress>()
    + size_of::<S>()
    + size_of::<&Line>()
    + size_of::<&mut dyn Write>()
    + size_of::<&mut FailureSlot>();
const WRITE_FRAME_ROLE: usize = WRITE_FRAME_ARGS
    + size_of::<&[u8]>()
    + size_of::<SmallRun<()>>()
    + host_max([size_of::<std::io::Result<()>>(), COLD_BOUNDARY]);
const EMIT_FRAME_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut Progress>()
    + size_of::<S>()
    + size_of::<&Line>()
    + size_of::<NativePhysicsOptionsV1>()
    + size_of::<&mut dyn Write>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut FailureSlot>();
const EMIT_FRAME_ROLE: usize = EMIT_FRAME_ARGS
    + size_of::<SmallRun<()>>()
    + host_max([AUTHORIZE_FRAME_ROLE, WRITE_FRAME_ROLE]);
const EMIT_STATE_ARGS: usize = size_of::<u64>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&mut Progress>()
    + size_of::<&NativeMnaDrivenScheduledTrajectoryV1>()
    + size_of::<&NativeMnaDrivenScheduleSelectionReceiptV1>()
    + size_of::<&NativeMnaDrivenAcceptanceReceiptV1>()
    + size_of::<Option<u64>>()
    + size_of::<NativePhysicsOptionsV1>()
    + size_of::<&mut dyn Write>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut FailureSlot>();
const FORMAT_CALL: usize = size_of::<fmt::Arguments>() + size_of::<fmt::Result>();
// Optional diode formatter retains only a receipt borrow and scalar values.
const DIODE_FORMAT_ROLE: usize = size_of::<&mut Line>()
    + size_of::<&NativeMnaPhysicalReceiptV1>()
    + size_of::<Option<&NativeMnaDiodeContributionV1>>()
    + size_of::<u64>()
    + size_of::<bool>()
    + size_of::<Option<f64>>()
    + size_of::<f64>()
    + FORMAT_CALL;
const STATE_LINE_ARGS: usize = size_of::<&mut Line>()
    + size_of::<&NativeMnaDrivenScheduleSelectionReceiptV1>()
    + size_of::<&NativeMnaDrivenAcceptanceReceiptV1>()
    + size_of::<Option<u64>>()
    + size_of::<f64>()
    + size_of::<u64>();
// These are state_line's actual retained ref/label locals before formatting.
// None owns or copies the acceptance, state, physical, count, or work data.
const STATE_LINE_LOCALS: usize = size_of::<&NativeMnaInitialAcceptanceReceiptV1>()
    + size_of::<&NativeMnaAcceptedStateDescriptorV1>()
    + size_of::<&NativeMnaPhysicalReceiptV1>()
    + size_of::<&NativeMnaNonlinearCountsV1>()
    + size_of::<&WorkPrepayReceiptV1>()
    + 3 * size_of::<&str>();
const OPTIONAL_ROLE: usize =
    size_of::<&mut Line>() + size_of::<Option<u64>>() + size_of::<u64>() + FORMAT_CALL;
const ENERGY_ROLE: usize = size_of::<&mut Line>()
    + host_max([
        size_of::<Option<NativeRlcIntervalEnergyV1>>(),
        size_of::<NativeRlcEnergyV1>(),
        size_of::<NativeRlcBdf2EnergyV1>(),
        size_of::<NativeRlcVariableBdf2EnergyV1>(),
    ])
    + FORMAT_CALL;
// The initial/second formatting calls have disjoint scalar temporaries.
// At the final energy call, only the actual physical ref remains needed.
const STATE_LINE_ROLE: usize = STATE_LINE_ARGS
    + host_max([
        STATE_LINE_LOCALS
            + host_max([
                FORMAT_CALL + size_of::<f64>(),
                OPTIONAL_ROLE,
                FORMAT_CALL + size_of::<u64>(),
            ]),
        size_of::<&NativeMnaPhysicalReceiptV1>() + host_max([ENERGY_ROLE, DIODE_FORMAT_ROLE]),
    ]);
const STATE_OUTPUT_ROLE: usize = size_of::<ContextInner>()
    + EMIT_STATE_ARGS
    + size_of::<SmallRun<()>>()
    + host_max([
        BEGIN_FRAME_ROLE,
        size_of::<Line>()
            + size_of::<f64>()
            + host_max([STATE_LINE_ROLE, COLD_BOUNDARY, EMIT_FRAME_ROLE]),
    ]);
const HEADER_LINE_ARGS: usize = size_of::<&mut Line>()
    + size_of::<NativeMnaSourceDescriptorV1>()
    + size_of::<u64>()
    + size_of::<&NativeMnaStructureReceiptV1>()
    + size_of::<NativeMnaDrivenScheduleDescriptorV1>()
    + size_of::<NativePhysicsOptionsV1>()
    + size_of::<&str>()
    + size_of::<GmresPolicyV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>();
const PAIR_ROLE: usize = size_of::<&mut Line>() + size_of::<[ResourceOwnerIdV1; 2]>() + FORMAT_CALL;
const HEADER_FRAME_ROLE: usize = size_of::<ContextInner>()
    + host_max([
        BEGIN_FRAME_ROLE,
        size_of::<Line>()
            + host_max([
                HEADER_LINE_ARGS + host_max([FORMAT_CALL, PAIR_ROLE]),
                COLD_BOUNDARY,
                EMIT_FRAME_ROLE,
            ]),
    ]);
const FOOTER_ARGS: usize = size_of::<u64>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&mut Progress>()
    + size_of::<NativePhysicsOptionsV1>()
    + size_of::<&mut dyn Write>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut FailureSlot>();
const END_LINE_ARGS: usize = size_of::<&mut Line>()
    + size_of::<Progress>()
    + size_of::<ResourceJobSnapshotV1>()
    + size_of::<NativePhysicsOptionsV1>();
// Before and final snapshots are sequential; the first is copied into
// end_line then no longer used. The final snapshot remains live through
// the actual writer attempt and is moved into the completion receipt.
const FOOTER_FRAME_ROLE: usize = FOOTER_ARGS
    + size_of::<ContextInner>()
    + size_of::<SmallRun<NativePhysicsRunReceiptV1>>()
    + host_max([
        BEGIN_FRAME_ROLE,
        size_of::<Line>()
            + host_max([
                size_of::<Result<ResourceJobSnapshotV1, E>>() + COLD_BOUNDARY,
                size_of::<ResourceJobSnapshotV1>() + END_LINE_ARGS + FORMAT_CALL,
                AUTHORIZE_FRAME_ROLE,
                size_of::<ResourceJobSnapshotV1>() + WRITE_FRAME_ROLE,
                size_of::<NativePhysicsRunReceiptV1>(),
            ]),
    ]);
const HEADER_ROLE: usize = HOST_ARGS
    + HOST_SLOT
    + size_of::<ContextInner>()
    + size_of::<ResourceContextQuoteV1>()
    + size_of::<NativeMnaDrivenScheduledPermitV1>()
    + size_of::<std::fs::Metadata>();
const CARRIER_BINARY: usize = size_of::<BinaryCarrier>();
const CARRIER_TEXT: usize = size_of::<text::TextCursor>();
const INGRESS_ROLE: usize = HOST_LOWER
    + HOST_SLOT
    + size_of::<NativeMnaDrivenScheduledPermitV1>()
    + size_of::<NativeMnaDrivenScheduleV1>();
const STRUCTURE_ROLE: usize = HOST_LOWER
    + HOST_SLOT
    + size_of::<NativeMnaDrivenScheduledPermitV1>()
    + host_max([
        host_max(MNA_STRUCTURE_METADATA_ROLES_V1),
        SOURCE_RETURN + COLD_BOUNDARY,
    ]);
const DRIVE_ROLE: usize = HOST_LOWER
    + HOST_SLOT
    + host_max([
        host_max(NATIVE_MNA_DRIVE_METADATA_ROLES_V1)
            + size_of::<NativeMnaDrivenScheduledPermitV1>(),
        NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[1],
        size_of::<NativeMnaDrivenScheduledPermitV1>() + DRIVE_RETURN + COLD_BOUNDARY,
    ]);
const INITIAL_ROLE: usize = HOST_LOWER
    + HOST_SLOT
    + INITIAL_REFS
    + size_of::<SmallRun<NativeMnaDrivenScheduledTrajectoryV1>>()
    + host_max([
        NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[4],
        RETAINED_PLAN + INITIAL_RETURN + COLD_BOUNDARY,
        RETAINED_PLAN
            + size_of::<NativeMnaDrivenScheduledTrajectoryV1>()
            + size_of::<NativeMnaDrivenScheduledInitialReceiptV1>()
            + STATE_OUTPUT_ROLE,
    ]);
const PULL_ROLE: usize = HOST_LOWER
    + HOST_SLOT
    + PULL_REFS
    + size_of::<SmallRun<PullProgress>>()
    + host_max([
        host_max([
            NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[2],
            NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[3],
            NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[5],
            NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[6],
        ]),
        RETAINED_PLAN
            + size_of::<NativeMnaDrivenScheduledTrajectoryV1>()
            + PULL_RETURN
            + COLD_BOUNDARY,
        RETAINED_PLAN
            + size_of::<NativeMnaDrivenScheduledTrajectoryV1>()
            + size_of::<NativeMnaDrivenScheduledPullV1>()
            + STATE_OUTPUT_ROLE,
    ]);
const V1_HEADER_ADAPTER_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut Progress>()
    + size_of::<NativeMnaSourceDescriptorV1>()
    + size_of::<&NativeMnaStructureReceiptV1>()
    + size_of::<NativeMnaDrivenScheduleDescriptorV1>()
    + size_of::<NativePhysicsOptionsV1>()
    + size_of::<u64>()
    + size_of::<GmresPolicyV1>()
    + size_of::<NativeMnaNonlinearPolicyV1>()
    + size_of::<&mut dyn Write>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut FailureSlot>();
const V1_RESOLVE_ARGS: usize = size_of::<u64>()
    + size_of::<NativePhysicsOptionsV1>()
    + size_of::<NativeMnaSourceDescriptorV1>()
    + size_of::<&JobBudgetV1>()
    + size_of::<Progress>()
    + size_of::<&mut FailureSlot>();
const HEADER_OUTPUT_ROLE: usize = HOST_LOWER
    + HOST_SLOT
    + RETAINED_PLAN
    + host_max([
        V1_HEADER_ADAPTER_ARGS + HEADER_FRAME_ROLE,
        V1_RESOLVE_ARGS + COLD_BOUNDARY,
    ]);
const FOOTER_ROLE: usize = HOST_NONLOWER
    + HOST_SLOT
    + host_max([
        FOOTER_FRAME_ROLE,
        size_of::<Run<NativePhysicsRunReceiptV1>>(),
    ]);
pub const NATIVE_PHYSICS_METADATA_ROLES_V1: [usize; 8] = [
    HEADER_ROLE
        + CARRIER_BINARY
        + host_max([
            size_of::<[u8; 64]>() + size_of::<[u64; 8]>() + size_of::<IngressRun<DeckHeader>>(),
            COLD_BOUNDARY,
        ]),
    INGRESS_ROLE
        + CARRIER_BINARY
        + host_max([
            super::f64_file::FILE_SECTION_METADATA_ROLE - size_of::<File>(),
            INGRESS_RETURN + COLD_BOUNDARY,
        ]),
    STRUCTURE_ROLE + CARRIER_BINARY,
    DRIVE_ROLE + CARRIER_BINARY,
    INITIAL_ROLE,
    PULL_ROLE,
    HEADER_OUTPUT_ROLE,
    FOOTER_ROLE,
];
pub const NATIVE_PHYSICS_METADATA_SHELL_BYTES_V1: u64 = {
    let m = host_max(NATIVE_PHYSICS_METADATA_ROLES_V1);
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
pub const NATIVE_PHYSICS_TEXT_METADATA_ROLES_V1: [usize; 8] = [
    HEADER_ROLE + CARRIER_TEXT + host_max([text::TEXT_HEADER_ROLE - CARRIER_TEXT, COLD_BOUNDARY]),
    INGRESS_ROLE
        + CARRIER_TEXT
        + host_max([
            text::TEXT_INGRESS_ROLE - CARRIER_TEXT,
            INGRESS_RETURN + COLD_BOUNDARY,
        ]),
    STRUCTURE_ROLE + CARRIER_TEXT,
    DRIVE_ROLE + CARRIER_TEXT,
    INITIAL_ROLE,
    PULL_ROLE,
    HEADER_OUTPUT_ROLE,
    FOOTER_ROLE,
];
pub const NATIVE_PHYSICS_TEXT_METADATA_SHELL_BYTES_V1: u64 = {
    let m = host_max(NATIVE_PHYSICS_TEXT_METADATA_ROLES_V1);
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};

pub(super) const NATIVE_PHYSICS_OBSERVATION_FAILURE_SLOT_BYTES_V2: usize =
    size_of::<observation::ObservationFailureSlot>();

pub(super) const NATIVE_PHYSICS_REFINED_OBSERVATION_FAILURE_SLOT_BYTES_V3: usize =
    size_of::<refined_observation::ObservationFailureSlot>();
