//! Explicit adaptive carrier adapter. All actual parsing, ownership,
//! physical solves and schema-4 output come from the shared implementation.
#![allow(clippy::result_large_err)]
use super::adaptive_observation::{
    AdaptiveInputFormat, create_adaptive_observation_context_with_shell,
    run_adaptive_observation_with_format,
};
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePhysicsAdaptiveFilePolicyV1 {
    pub end_time: f64,
    pub minimum_h: f64,
    pub initial_h: f64,
    pub maximum_h: f64,
    pub tolerance: NativeMnaAdaptiveBeToleranceV1,
    pub max_total_attempts: u64,
    pub max_consecutive_rejections: u64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativePhysicsAdaptiveFileOptionsV1 {
    pub limits: ResourceLimitsV1,
    pub slots: LedgerSlotsV1,
    pub input_bytes: u64,
    pub response_bytes: u64,
    pub selection: NativePhysicsObservationSelectionV2,
    pub initial_time: f64,
    pub policy: NativePhysicsAdaptiveFilePolicyV1,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativePhysicsAdaptiveFileRunErrorV1 {
    Ingress {
        stage: NativePhysicsStageV1,
        cause: NativePhysicsCauseV1,
        job: Option<ResourceJobSnapshotV1>,
    },
    Host {
        error: NativePhysicsAdaptiveObservationRunErrorV1,
    },
}
type FileOptions = NativePhysicsAdaptiveFileOptionsV1;
type FileError = NativePhysicsAdaptiveFileRunErrorV1;
type FileRun = Result<NativePhysicsAdaptiveObservationRunReceiptV1, FileError>;

#[cfg(test)]
std::thread_local! {
    pub(in crate::resource_context_v1::ledger_v1) static TEST_NATIVE_PHYSICS_ADAPTIVE_FILE_CONTEXT_PROBE:
        std::cell::RefCell<Option<fn(&ResourceContextV1)>>=const{std::cell::RefCell::new(None)};
}
struct FileFailureSlot(Option<FileError>);
impl FileFailureSlot {
    #[cold]
    #[inline(never)]
    fn record(&mut self, stage: S, cause: Cause, job: Option<&JobBudgetV1>) -> Stop {
        assert!(
            self.0.is_none(),
            "adaptive file first failure already recorded"
        );
        self.0 = Some(FileError::Ingress {
            stage,
            cause,
            job: job.and_then(|j| j.snapshot().ok()),
        });
        Stop
    }
    #[cold]
    #[inline(never)]
    fn simple(&mut self, stage: S, cause: SimpleCause, job: Option<&JobBudgetV1>) -> Stop {
        self.record(stage, cause.into(), job)
    }
    #[cold]
    #[inline(never)]
    fn ingress(&mut self, e: IngressFailure, job: &JobBudgetV1) -> Stop {
        self.simple(e.stage, e.cause, Some(job))
    }
    #[cold]
    #[inline(never)]
    fn source(&mut self, stage: S, error: NativeMnaErrorV1, job: &JobBudgetV1) -> Stop {
        self.record(stage, Cause::Source { error }, Some(job))
    }
    #[cold]
    #[inline(never)]
    fn drive(&mut self, error: NativeMnaDriveErrorV1, job: &JobBudgetV1) -> Stop {
        self.record(S::Drive, Cause::Drive { error }, Some(job))
    }
    #[cold]
    #[inline(never)]
    fn host(&mut self, error: NativePhysicsAdaptiveObservationRunErrorV1) -> Stop {
        assert!(
            self.0.is_none(),
            "adaptive file first failure already recorded"
        );
        self.0 = Some(FileError::Host { error });
        Stop
    }
}
fn valid(options: FileOptions) -> bool {
    options.slots.jobs == 1
        && options.limits.workers == 1
        && options.limits.disk_bytes == 0
        && !matches!(
            options.selection,
            NativePhysicsObservationSelectionV2::Range { count: 0, .. }
        )
}
pub fn quote_native_physics_adaptive_file_context_v1(
    options: FileOptions,
) -> R<ResourceContextQuoteV1> {
    if !valid(options) {
        return Err(error(C::InvalidRequest));
    }
    quote_context_with_shell(
        ResourceRequestV1::ExplicitV1(options.limits),
        options.slots,
        NATIVE_PHYSICS_ADAPTIVE_FILE_METADATA_SHELL_BYTES_V1,
    )
}
pub fn quote_native_physics_text_adaptive_file_context_v1(
    options: FileOptions,
) -> R<ResourceContextQuoteV1> {
    if !valid(options) {
        return Err(error(C::InvalidRequest));
    }
    quote_context_with_shell(
        ResourceRequestV1::ExplicitV1(options.limits),
        options.slots,
        NATIVE_PHYSICS_TEXT_ADAPTIVE_FILE_METADATA_SHELL_BYTES_V1,
    )
}
pub fn run_native_physics_adaptive_file_v1(
    path: &Path,
    options: FileOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> FileRun {
    run_file::<BinaryCarrier>(path, options, writer, cancel)
}
pub fn run_native_physics_text_adaptive_file_v1(
    path: &Path,
    options: FileOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> FileRun {
    run_file::<text::TextCursor>(path, options, writer, cancel)
}
fn run_file<T: Carrier>(
    path: &Path,
    options: FileOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> FileRun {
    let mut failure = FileFailureSlot(None);
    match run_file_inner::<T>(path, options, writer, cancel, &mut failure) {
        Ok(receipt) => Ok(receipt),
        Err(Stop) => Err(failure
            .0
            .take()
            .expect("adaptive file missing first failure")),
    }
}
#[inline(never)]
fn run_file_inner<T: Carrier>(
    path: &Path,
    options: FileOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
    fail: &mut FileFailureSlot,
) -> SmallRun<NativePhysicsAdaptiveObservationRunReceiptV1> {
    if !valid(options) {
        return Err(fail.simple(S::Options, SimpleCause::InvalidOptions, None));
    }
    let shell = match T::ADAPTIVE_FORMAT {
        AdaptiveInputFormat::Binary => NATIVE_PHYSICS_ADAPTIVE_FILE_METADATA_SHELL_BYTES_V1,
        AdaptiveInputFormat::Text => NATIVE_PHYSICS_TEXT_ADAPTIVE_FILE_METADATA_SHELL_BYTES_V1,
        AdaptiveInputFormat::AuthenticatedNative => {
            return Err(fail.simple(S::Options, SimpleCause::Invariant, None));
        }
    };
    let (ctx, mut permit) = create_adaptive_observation_context_with_shell(
        ResourceRequestV1::ExplicitV1(options.limits),
        options.slots,
        cancel,
        shell,
    )
    .map_err(|error| fail.simple(S::Context, SimpleCause::Ledger { error }, None))?;
    #[cfg(test)]
    TEST_NATIVE_PHYSICS_ADAPTIVE_FILE_CONTEXT_PROBE.with(|probe| {
        if let Some(probe) = *probe.borrow() {
            probe(&ctx);
        }
    });
    let job = ctx
        .open_job(options.limits, cancel)
        .map_err(|error| fail.simple(S::Context, SimpleCause::Ledger { error }, None))?;
    let mut carrier =
        open_carrier::<T>(path, options.input_bytes).map_err(|e| fail.ingress(e, &job))?;
    let deck = carrier
        .header(&job, cancel, DeckLayout::Adaptive)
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
    let source = job
        .bind_native_mna_source_v1(deck.nodes, &records, &parameters, cancel)
        .map_err(|error| fail.source(S::Source, error, &job))?;
    let structure = job
        .compile_native_mna_structure_v1(&source, cancel)
        .map_err(|error| fail.source(S::Structure, error, &job))?;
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
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&structure, &ordinals, &knots, &table, cancel)
        .map_err(|e| fail.drive(e, &job))?;
    // Slots 5/6 are absent internal geometry only. No schedule is created,
    // read, bound, or charged by the adaptive path.
    let guess = carrier
        .f64s(&job, sec[7], S::Guess, deck.nodes, None, None, cancel)
        .map_err(|e| fail.ingress(e, &job))?;
    drop(carrier);
    let src = structure.receipt().source;
    if src.devices != deck.devices {
        return Err(fail.simple(S::Structure, SimpleCause::Invariant, Some(&job)));
    }
    let (gmres, mut nonlinear) = policies(src.unknowns);
    nonlinear.direction_profile =
        NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement;
    let policy = NativeMnaAdaptiveBeControllerPolicyV1 {
        minimum_h: options.policy.minimum_h,
        initial_h: options.policy.initial_h,
        maximum_h: options.policy.maximum_h,
        end_time: options.policy.end_time,
        max_total_attempts: options.policy.max_total_attempts,
        max_consecutive_rejections: options.policy.max_consecutive_rejections,
        gmres,
        nonlinear,
        tolerance: options.policy.tolerance,
    };
    // The actual parsed carrier mode is the only file label authority.
    // Keep every genuine input owner through the same direct host call.
    run_adaptive_observation_with_format(
        &job,
        &mut permit,
        &structure,
        &program,
        &guess,
        options.initial_time,
        policy,
        NativePhysicsAdaptiveObservationOptionsV1 {
            selection: options.selection,
            response_bytes: options.response_bytes,
        },
        writer,
        cancel,
        T::ADAPTIVE_FORMAT,
    )
    .map_err(|e| fail.host(e))
}
// Actual inline file roles, separate from admitted numeric buffers and
// the already-priced nested direct writer. No synthetic schedule handles.
const FILE_OUTER: usize = size_of::<FileOptions>()
    + size_of::<&Path>()
    + size_of::<&mut dyn Write>()
    + size_of::<&AtomicBool>()
    + size_of::<ResourceContextV1>()
    + size_of::<JobBudgetV1>()
    + size_of::<NativePhysicsAdaptiveObservationPermitV1>()
    + size_of::<FileFailureSlot>()
    + size_of::<&mut FileFailureSlot>()
    + size_of::<DeckHeader>()
    + size_of::<[Section; 8]>()
    + size_of::<DeckLayout>();
const FILE_PINS: usize = 2 * size_of::<PinnedU64V1>()
    + 4 * size_of::<PinnedF64V1>()
    + size_of::<NativeMnaSourceV1>()
    + size_of::<NativeMnaStructureV1>()
    + size_of::<NativeMnaDriveProgramV1>();
const FILE_COLD: usize = size_of::<S>()
    + size_of::<SimpleCause>()
    + size_of::<Cause>()
    + size_of::<FileError>()
    + size_of::<Option<ResourceJobSnapshotV1>>()
    + size_of::<&mut FileFailureSlot>()
    + size_of::<Option<&JobBudgetV1>>()
    + size_of::<IngressFailure>();
// An ingress failure records the actual job snapshot before owners unwind.
// Charge the diagnostic guard, copied entry and result explicitly rather than
// relying on the larger, unrelated host-return error envelope.
const FILE_SNAPSHOT_AUX: usize = size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<R<JobEntry>>()
    + size_of::<R<ResourceJobSnapshotV1>>()
    + size_of::<&ContextInner>()
    + size_of::<&JobBudgetV1>()
    + size_of::<Key>();
const FILE_INGRESS_COLD: usize = FILE_COLD + size_of::<ContextInner>() + FILE_SNAPSHOT_AUX;
const FILE_FIXED: usize = FILE_OUTER
    + FILE_PINS
    + size_of::<NativeMnaSourceDescriptorV1>()
    + size_of::<NativeMnaAdaptiveBeControllerPolicyV1>()
    + size_of::<NativePhysicsAdaptiveObservationOptionsV1>();
const FILE_HEADER: usize = FILE_OUTER
    + size_of::<ContextInner>()
    + size_of::<ResourceContextQuoteV1>()
    + size_of::<std::fs::Metadata>()
    + size_of::<Result<File, E>>()
    + host_max([
        size_of::<IngressRun<DeckHeader>>(),
        FILE_COLD + FILE_SNAPSHOT_AUX,
    ]);
const FILE_STRUCT: usize = FILE_FIXED
    + host_max([
        host_max(MNA_STRUCTURE_METADATA_ROLES_V1),
        size_of::<NativeMnaErrorV1>() + FILE_INGRESS_COLD,
    ]);
const FILE_DRIVE: usize = FILE_FIXED
    + host_max([
        host_max(NATIVE_MNA_DRIVE_METADATA_ROLES_V1),
        size_of::<NativeMnaDriveErrorV1>() + FILE_INGRESS_COLD,
    ]);
const FILE_HOST: usize =
    FILE_FIXED + host_max(NATIVE_PHYSICS_ADAPTIVE_OBSERVATION_METADATA_ROLES_V1);
const FILE_CLEANUP: usize = FILE_FIXED
    + size_of::<ContextInner>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<PinEntry>()
    + size_of::<OwnerEntry>()
    + size_of::<JobEntry>()
    + 2 * size_of::<Key>()
    + size_of::<&JobBudgetV1>()
    + size_of::<u64>();
const FILE_RETURN: usize = FILE_FIXED
    + size_of::<ContextInner>()
    + size_of::<
        Result<
            NativePhysicsAdaptiveObservationRunReceiptV1,
            NativePhysicsAdaptiveObservationRunErrorV1,
        >,
    >()
    + FILE_COLD
    + size_of::<NativePhysicsAdaptiveObservationRunErrorV1>();
pub const NATIVE_PHYSICS_ADAPTIVE_FILE_METADATA_ROLES_V1: [usize; 6] = [
    FILE_HEADER + CARRIER_BINARY + size_of::<[u8; 64]>() + size_of::<[u64; 8]>(),
    FILE_FIXED
        + CARRIER_BINARY
        + host_max([
            super::super::f64_file::FILE_SECTION_METADATA_ROLE - size_of::<File>(),
            FILE_INGRESS_COLD + INGRESS_RETURN,
        ]),
    FILE_STRUCT + CARRIER_BINARY,
    FILE_DRIVE + CARRIER_BINARY,
    FILE_HOST,
    host_max([FILE_RETURN, FILE_CLEANUP]),
];
pub const NATIVE_PHYSICS_TEXT_ADAPTIVE_FILE_METADATA_ROLES_V1: [usize; 6] = [
    FILE_HEADER
        + CARRIER_TEXT
        + host_max([
            text::TEXT_HEADER_ROLE - CARRIER_TEXT,
            FILE_COLD + FILE_SNAPSHOT_AUX,
        ]),
    FILE_FIXED
        + CARRIER_TEXT
        + host_max([
            text::TEXT_INGRESS_ROLE - CARRIER_TEXT,
            FILE_INGRESS_COLD + INGRESS_RETURN,
        ]),
    FILE_STRUCT + CARRIER_TEXT,
    FILE_DRIVE + CARRIER_TEXT,
    FILE_HOST,
    host_max([FILE_RETURN, FILE_CLEANUP]),
];
pub const NATIVE_PHYSICS_ADAPTIVE_FILE_METADATA_SHELL_BYTES_V1: u64 = {
    let m = host_max([
        NATIVE_PHYSICS_ADAPTIVE_OBSERVATION_METADATA_SHELL_BYTES_V1 as usize,
        host_max(NATIVE_PHYSICS_ADAPTIVE_FILE_METADATA_ROLES_V1),
    ]);
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
pub const NATIVE_PHYSICS_TEXT_ADAPTIVE_FILE_METADATA_SHELL_BYTES_V1: u64 = {
    let m = host_max([
        NATIVE_PHYSICS_ADAPTIVE_OBSERVATION_METADATA_SHELL_BYTES_V1 as usize,
        host_max(NATIVE_PHYSICS_TEXT_ADAPTIVE_FILE_METADATA_ROLES_V1),
    ]);
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
