//! File/stream adapter for the single authenticated native scheduled engine.
#![allow(clippy::result_large_err)]
use super::*;
mod text;
use std::{
    fmt::{self, Write as _},
    fs::File,
    io::{Read, Write},
    path::Path,
};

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
    fn ledger(self, stage: S, job: &JobBudgetV1, error: E) -> NativePhysicsRunErrorV1 {
        self.fail(stage, Cause::Ledger { error }, Some(job))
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
fn parse_header(raw: &[u8; 64], actual: u64) -> Result<DeckHeader, Cause> {
    if &raw[..8] != b"NVMNA001" {
        return Err(Cause::FileFormat { offset: 0 });
    }
    let word = |at: usize| u64::from_le_bytes(raw[at..at + 8].try_into().expect("header word"));
    let nodes = word(8);
    if nodes as u128 > isize::MAX as u128 {
        return Err(Cause::FileFormat { offset: 8 });
    }
    let devices = word(16);
    let params = word(24);
    let driven = word(32);
    let knots = word(40);
    let targets = word(48);
    let guess = word(56);
    let records = devices
        .checked_mul(5)
        .ok_or(Cause::FileFormat { offset: 16 })?;
    let table = driven
        .checked_mul(knots)
        .ok_or(Cause::FileFormat { offset: 40 })?;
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
        let bad = || Cause::FileFormat {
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
    let expected = u64::try_from(start).map_err(|_| Cause::FileFormat { offset: 56 })?;
    if expected != actual {
        return Err(Cause::Extent { expected, actual });
    }
    Ok(DeckHeader {
        nodes,
        devices,
        sections,
    })
}
fn read_header(file: &mut File, job: &JobBudgetV1, cancel: &AtomicBool) -> Run<[u8; 64]> {
    let p = Progress::default();
    #[cfg(test)]
    checkpoint(TestPoint::NativePhysicsBeforeHeader {});
    job.debit_ingress(64, 64, cancel)
        .map_err(|e| p.ledger(S::Header, job, e))?;
    #[cfg(test)]
    checkpoint(TestPoint::NativePhysicsAfterHeaderAuthorization {});
    let mut raw = [0u8; 64];
    let mut at = 0;
    while at < raw.len() {
        check_cancel(cancel).map_err(|e| p.ledger(S::Header, job, e))?;
        let n = file
            .read(&mut raw[at..])
            .map_err(|_| p.fail(S::Header, Cause::FileIo { offset: at as u64 }, Some(job)))?;
        if n == 0 {
            return Err(p.fail(
                S::Header,
                Cause::FileFormat { offset: at as u64 },
                Some(job),
            ));
        }
        at += n;
        check_cancel(cancel).map_err(|e| p.ledger(S::Header, job, e))?;
    }
    Ok(raw)
}
fn section_cause(error: FileF64Error, section: Section) -> Cause {
    match error {
        FileF64Error::Ledger(error) => Cause::Ledger { error },
        FileF64Error::Format(offset) => Cause::FileFormat { offset },
        FileF64Error::Io(offset) => Cause::FileIo { offset },
        FileF64Error::Nonfinite { index, bits } => Cause::Nonfinite {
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
) -> Run<PinnedF64V1<'j>> {
    job.import_f64_file_section(file, section.words, section.offset, final_section, cancel)
        .map_err(|e| Progress::default().fail(stage, section_cause(e, section), Some(job)))
}
fn ingest_u64<'j>(
    job: &'j JobBudgetV1,
    file: &mut File,
    section: Section,
    stage: S,
    cancel: &AtomicBool,
) -> Run<PinnedU64V1<'j>> {
    job.import_u64_file_section(file, section.words, section.offset, false, cancel)
        .map_err(|e| Progress::default().fail(stage, section_cause(e, section), Some(job)))
}

trait Carrier: Sized {
    const FORMAT: &'static str;
    fn context(
        options: NativePhysicsOptionsV1,
        cancel: &AtomicBool,
    ) -> R<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1)>;
    fn new(file: File, actual: u64) -> Self;
    fn header(&mut self, job: &JobBudgetV1, cancel: &AtomicBool) -> Run<DeckHeader>;
    fn u64s<'j>(
        &mut self,
        job: &'j JobBudgetV1,
        sec: Section,
        stage: S,
        nodes: u64,
        cancel: &AtomicBool,
    ) -> Run<PinnedU64V1<'j>>;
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
    ) -> Run<PinnedF64V1<'j>>;
}
struct BinaryCarrier {
    file: File,
    actual: u64,
}
impl Carrier for BinaryCarrier {
    const FORMAT: &'static str = "NVMNA001";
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
    fn header(&mut self, job: &JobBudgetV1, cancel: &AtomicBool) -> Run<DeckHeader> {
        let raw = read_header(&mut self.file, job, cancel)?;
        parse_header(&raw, self.actual).map_err(|cause| {
            let stage = match cause {
                Cause::Extent { .. } | Cause::FileFormat { offset: 8..=56 } => S::Extent,
                _ => S::Header,
            };
            Progress::default().fail(stage, cause, Some(job))
        })
    }
    fn u64s<'j>(
        &mut self,
        job: &'j JobBudgetV1,
        sec: Section,
        stage: S,
        _nodes: u64,
        cancel: &AtomicBool,
    ) -> Run<PinnedU64V1<'j>> {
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
    ) -> Run<PinnedF64V1<'j>> {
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
    run_carrier::<text::TextCursor>(path, options, writer, cancel)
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
#[allow(clippy::too_many_arguments)] // Explicit actual descriptors and chosen policies.
fn header_line<T: Carrier>(
    line: &mut Line,
    src: NativeMnaSourceDescriptorV1,
    structure: &NativeMnaStructureReceiptV1,
    plan: NativeMnaDrivenScheduleDescriptorV1,
    opts: NativePhysicsOptionsV1,
    unit: &str,
    gm: GmresPolicyV1,
    policy: NativeMnaNonlinearPolicyV1,
) -> fmt::Result {
    write!(
        line,
        "{{\"schema\":1,\"kind\":\"header\",\"scope\":\"native-scheduled-discrete-v1\",\"format\":\"{}\",\"nodes\":{},\"devices\":{},\"unknowns\":{},\"targets\":{},\"observe\":{},\"unit\":\"{}\",\"source_owner_ids\":",
        T::FORMAT,
        src.nodes,
        src.devices,
        src.unknowns,
        plan.count,
        opts.observe,
        unit
    )?;
    pair(line, src.source_owner_ids)?;
    line.write_str(",\"structure_owner_ids\":")?;
    pair(line, structure.owner_ids)?;
    line.write_str(",\"plan_owner_ids\":")?;
    pair(line, plan.owner_ids)?;
    writeln!(
        line,
        ",\"policy\":{{\"direction_profile\":\"exact-original-defect-refinement\",\"restart\":{},\"max_iterations\":{},\"relative_tolerance\":{:.17e},\"absolute_tolerance\":{:.17e},\"orthogonality_tolerance\":{:.17e},\"breakdown_tolerance\":{:.17e},\"pivot_tolerance\":{:.17e},\"absolute_a\":{:.17e},\"absolute_v\":{:.17e},\"scale_a\":{:.17e},\"scale_v\":{:.17e},\"initial_damping\":{:.17e},\"minimum_damping\":{:.17e},\"max_accepted_iterations\":{},\"max_backtracks_per_direction\":{}}}}}",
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
        ",\"value_bits\":\"{:016x}\",\"value\":{:.17e},\"sample\":\"{}\",\"disposition\":\"{}\",\"nonlinear\":{{\"directions_issued\":{},\"directions_completed\":{},\"trials_issued\":{},\"trials_completed\":{},\"accepted_iterations\":{},\"rejected_trials\":{}}},\"selection\":{{\"prepaid\":{},\"authorized\":{},\"unused\":{},\"actions\":{},\"refills\":{},\"barriers\":{}}},\"physical\":{{\"max_kcl_a\":{:.17e},\"max_kcl_relative\":{:.17e},\"max_voltage_source_relative\":{:.17e},\"max_storage_relative\":{:.17e},\"source_delivered_w\":{:.17e},\"resistor_absorbed_w\":{:.17e},\"capacitor_absorbed_w\":{:.17e},\"inductor_absorbed_w\":{:.17e},\"power_balance_w\":{:.17e},\"capacitor_stored_j\":{:.17e},\"inductor_stored_j\":{:.17e},\"energy\":",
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
    line.write_str("}}\n")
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
fn begin_frame(job: &JobBudgetV1, p: Progress, stage: S, cancel: &AtomicBool) -> Run<Line> {
    #[cfg(test)]
    checkpoint(TestPoint::NativePhysicsBeforeOutputWork {
        stage,
        accepted_prefix: p.accepted_prefix,
        emitted_prefix: p.emitted_prefix,
    });
    job.debit_work(128, cancel)
        .map_err(|e| p.ledger(stage, job, e))?;
    #[cfg(test)]
    checkpoint(TestPoint::NativePhysicsAfterOutputWork {
        stage,
        accepted_prefix: p.accepted_prefix,
        emitted_prefix: p.emitted_prefix,
    });
    Ok(Line::new())
}
fn authorize_frame(
    job: &JobBudgetV1,
    p: &mut Progress,
    stage: S,
    line: &Line,
    opts: NativePhysicsOptionsV1,
    cancel: &AtomicBool,
) -> Run<()> {
    let bytes = line.len as u64;
    let next = p
        .response_bytes
        .checked_add(bytes)
        .ok_or_else(|| p.fail(stage, Cause::Invariant, Some(job)))?;
    if next > opts.response_bytes {
        return Err(p.fail(
            stage,
            Cause::ResponseLimit {
                need: next,
                cap: opts.response_bytes,
            },
            Some(job),
        ));
    }
    job.debit_payload(bytes, cancel)
        .map_err(|e| p.ledger(stage, job, e))?;
    p.response_bytes = next;
    Ok(())
}
fn write_frame(
    job: &JobBudgetV1,
    p: &mut Progress,
    stage: S,
    line: &Line,
    writer: &mut dyn Write,
) -> Run<()> {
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
        .map_err(|_| p.fail(stage, Cause::OutputIo, Some(job)))?;
    if stage == S::OutputState {
        p.emitted_prefix = p.accepted_prefix;
    }
    Ok(())
}
fn emit_frame(
    job: &JobBudgetV1,
    p: &mut Progress,
    stage: S,
    line: &Line,
    opts: NativePhysicsOptionsV1,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> Run<()> {
    authorize_frame(job, p, stage, line, opts, cancel)?;
    write_frame(job, p, stage, line, writer)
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
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> Run<()> {
    let mut line = begin_frame(job, *p, S::OutputState, cancel)?;
    let value = *cursor
        .current_as_slice()
        .get(opts.observe as usize)
        .ok_or_else(|| p.fail(S::OutputState, Cause::Invariant, Some(job)))?;
    state_line(&mut line, selection, receipt, older, value)
        .map_err(|_| p.fail(S::OutputState, Cause::OutputFormat, Some(job)))?;
    emit_frame(job, p, S::OutputState, &line, opts, writer, cancel)?;
    Ok(())
}

pub fn run_native_physics_v1(
    path: &Path,
    options: NativePhysicsOptionsV1,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> Run<NativePhysicsRunReceiptV1> {
    run_carrier::<BinaryCarrier>(path, options, writer, cancel)
}
fn run_carrier<T: Carrier>(
    path: &Path,
    options: NativePhysicsOptionsV1,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> Run<NativePhysicsRunReceiptV1> {
    let mut p = Progress::default();
    if !valid_options(options) {
        return Err(p.fail(S::Options, Cause::InvalidOptions, None));
    }
    let (ctx, mut permit) = T::context(options, cancel)
        .map_err(|error| p.fail(S::Context, Cause::Ledger { error }, None))?;
    let job = ctx
        .open_job(options.limits, cancel)
        .map_err(|error| p.fail(S::Context, Cause::Ledger { error }, None))?;
    // Refuse stable nonregular inputs before opening (a FIFO may block).
    // Recheck the actual opened handle; no claim of a race-free pathname.
    let preflight = std::fs::metadata(path)
        .map_err(|_| p.fail(S::Open, Cause::FileIo { offset: 0 }, Some(&job)))?;
    if !preflight.is_file() {
        return Err(p.fail(S::Open, Cause::FileFormat { offset: 0 }, Some(&job)));
    }
    // One regular file handle, exact extent from that handle, no initial magic probe.
    let file =
        File::open(path).map_err(|_| p.fail(S::Open, Cause::FileIo { offset: 0 }, Some(&job)))?;
    let info = file
        .metadata()
        .map_err(|_| p.fail(S::Open, Cause::FileIo { offset: 0 }, Some(&job)))?;
    if !info.is_file() {
        return Err(p.fail(S::Open, Cause::FileFormat { offset: 0 }, Some(&job)));
    }
    let actual = info.len();
    if actual > options.input_bytes {
        return Err(p.fail(
            S::Open,
            Cause::InputLimit {
                need: actual,
                cap: options.input_bytes,
            },
            Some(&job),
        ));
    }
    let mut carrier = T::new(file, actual);
    let deck = carrier.header(&job, cancel)?;
    let sec = deck.sections;
    let records = carrier.u64s(&job, sec[0], S::Topology, deck.nodes, cancel)?;
    let parameters = carrier.f64s(
        &job,
        sec[1],
        S::Parameters,
        deck.nodes,
        Some(&records),
        None,
        cancel,
    )?;
    let source = job
        .bind_native_mna_source_v1(deck.nodes, &records, &parameters, cancel)
        .map_err(|error| p.fail(S::Source, Cause::Source { error }, Some(&job)))?;
    let structure = job
        .compile_native_mna_structure_v1(&source, cancel)
        .map_err(|error| p.fail(S::Structure, Cause::Source { error }, Some(&job)))?;
    let ordinals = carrier.u64s(&job, sec[2], S::Ordinals, deck.nodes, cancel)?;
    let knots = carrier.f64s(&job, sec[3], S::Knots, deck.nodes, None, None, cancel)?;
    let table = carrier.f64s(
        &job,
        sec[4],
        S::Table,
        deck.nodes,
        Some(&records),
        Some(&ordinals),
        cancel,
    )?;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&structure, &ordinals, &knots, &table, cancel)
        .map_err(|error| p.fail(S::Drive, Cause::Drive { error }, Some(&job)))?;
    let targets = carrier.f64s(&job, sec[5], S::Targets, deck.nodes, None, None, cancel)?;
    let methods = carrier.u64s(&job, sec[6], S::Methods, deck.nodes, cancel)?;
    let (plan, _) = job
        .bind_native_mna_driven_schedule_v1(&permit, &targets, &methods, cancel)
        .map_err(|error| p.fail(S::Schedule, Cause::Schedule { error }, Some(&job)))?;
    let guess = carrier.f64s(&job, sec[7], S::Guess, deck.nodes, None, None, cancel)?;
    drop(carrier);
    let structure_receipt = structure.receipt();
    let src = structure_receipt.source;
    if src.devices != deck.devices {
        return Err(p.fail(S::Structure, Cause::Invariant, Some(&job)));
    }
    if options.observe >= src.unknowns {
        return Err(p.fail(
            S::Observe,
            Cause::Observe {
                index: options.observe,
                unknowns: src.unknowns,
            },
            Some(&job),
        ));
    }
    let unit = if options.observe < src.nodes {
        "V"
    } else {
        "A"
    };
    let (gm, policy) = policies(src.unknowns);
    // Header is actual bound model/plan metadata; not a successful state.
    {
        let mut line = begin_frame(&job, p, S::OutputHeader, cancel)?;
        header_line::<T>(
            &mut line,
            src,
            &structure_receipt,
            plan.descriptor(),
            options,
            unit,
            gm,
            policy,
        )
        .map_err(|_| p.fail(S::OutputHeader, Cause::OutputFormat, Some(&job)))?;
        emit_frame(
            &job,
            &mut p,
            S::OutputHeader,
            &line,
            options,
            writer,
            cancel,
        )?;
    }
    let (mut cursor, initial) = job
        .start_native_mna_driven_scheduled_trajectory_v1(
            &mut permit,
            &plan,
            &structure,
            &guess,
            &program,
            gm,
            policy,
            cancel,
        )
        .map_err(|error| p.fail(S::Initial, Cause::Trajectory { error }, Some(&job)))?;
    p.accepted_prefix = 1;
    emit_state(
        &job,
        &mut p,
        &cursor,
        &initial.selection,
        &initial.acceptance,
        None,
        options,
        writer,
        cancel,
    )?;
    drop(guess);
    loop {
        let pull = job
            .pull_native_mna_driven_scheduled_trajectory_v1(
                &mut permit,
                &mut cursor,
                &structure,
                &program,
                None,
                gm,
                policy,
                cancel,
            )
            .map_err(|error| p.fail(S::Advance, Cause::Trajectory { error }, Some(&job)))?;
        match pull {
            NativeMnaDrivenScheduledPullV1::Finished { last_step_index: _ } => break,
            NativeMnaDrivenScheduledPullV1::Advanced { selection, advance } => {
                // Accepted state is genuine before attempting output. Count from
                // its actual selected ordinal; plan length bounds this addition.
                p.accepted_prefix = selection.ordinal + 1;
                let result = match &advance.receipt {
                    NativeMnaDrivenTrajectoryStepReceiptV1::BackwardEuler(receipt) => emit_state(
                        &job, &mut p, &cursor, &selection, receipt, None, options, writer, cancel,
                    ),
                    NativeMnaDrivenTrajectoryStepReceiptV1::Bdf2(receipt) => emit_state(
                        &job,
                        &mut p,
                        &cursor,
                        &selection,
                        &receipt.acceptance,
                        Some(receipt.older_lineage_id),
                        options,
                        writer,
                        cancel,
                    ),
                };
                // Any retired owner is released outside the lower transaction,
                // after the observation and actual sink attempt.
                drop(advance);
                result?;
            }
        }
    }
    // Genuine Done. Only now emit a success marker. Snapshot before footer bytes
    // excludes own payload by schema; returned snapshot is after payload debit.
    let mut line = begin_frame(&job, p, S::OutputEnd, cancel)?;
    let before = job
        .snapshot()
        .map_err(|e| p.ledger(S::OutputEnd, &job, e))?;
    end_line(&mut line, p, before, options)
        .map_err(|_| p.fail(S::OutputEnd, Cause::OutputFormat, Some(&job)))?;
    authorize_frame(&job, &mut p, S::OutputEnd, &line, options, cancel)?;
    let final_job = job
        .snapshot()
        .map_err(|e| p.ledger(S::OutputEnd, &job, e))?;
    write_frame(&job, &mut p, S::OutputEnd, &line, writer)?;
    // No fallible ledger check or cancellation follows the final writer.
    Ok(NativePhysicsRunReceiptV1 {
        accepted_prefix: p.accepted_prefix,
        emitted_prefix: p.emitted_prefix,
        response_bytes: p.response_bytes,
        job: final_job,
    })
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
pub const NATIVE_PHYSICS_METADATA_ROLES_V1: [usize; 8] = [
    HOST_ARGS
        + size_of::<ContextInner>()
        + size_of::<ResourceContextQuoteV1>()
        + size_of::<NativeMnaDrivenScheduledPermitV1>()
        + size_of::<File>()
        + size_of::<std::fs::Metadata>()
        + size_of::<[u8; 64]>()
        + size_of::<[u64; 8]>()
        + size_of::<DeckHeader>()
        + size_of::<ResourceJobSnapshotV1>()
        + size_of::<NativePhysicsRunErrorV1>(),
    HOST_LOWER
        + size_of::<NativeMnaDrivenScheduledPermitV1>()
        + size_of::<NativeMnaDrivenScheduleV1>()
        + size_of::<File>()
        + super::f64_file::FILE_SECTION_METADATA_ROLE
        + size_of::<NativePhysicsRunErrorV1>(),
    HOST_LOWER
        + size_of::<File>()
        + size_of::<NativeMnaDrivenScheduledPermitV1>()
        + host_max(MNA_STRUCTURE_METADATA_ROLES_V1)
        + size_of::<NativePhysicsRunErrorV1>(),
    HOST_LOWER
        + size_of::<File>()
        + host_max([
            host_max(NATIVE_MNA_DRIVE_METADATA_ROLES_V1)
                + size_of::<NativeMnaDrivenScheduledPermitV1>(),
            NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[1],
        ])
        + size_of::<NativePhysicsRunErrorV1>(),
    HOST_LOWER + NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[4],
    HOST_LOWER
        + host_max([
            NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[2],
            NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[3],
            NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[5],
            NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[6],
        ]),
    HOST_NONLOWER
        + size_of::<ContextInner>()
        + size_of::<Line>()
        + host_max([
            size_of::<NativeMnaDrivenScheduledInitialReceiptV1>(),
            size_of::<NativeMnaDrivenScheduledPullV1>(),
        ])
        + size_of::<ResourceJobSnapshotV1>()
        + size_of::<NativePhysicsRunErrorV1>()
        + size_of::<fmt::Arguments>()
        + size_of::<std::io::Error>()
        + size_of::<[u64; 8]>(),
    HOST_NONLOWER
        + size_of::<ContextInner>()
        + size_of::<NativePhysicsRunErrorV1>()
        + size_of::<ResourceJobSnapshotV1>()
        + size_of::<NativePhysicsRunReceiptV1>(),
];
pub const NATIVE_PHYSICS_METADATA_SHELL_BYTES_V1: u64 = {
    let m = host_max(NATIVE_PHYSICS_METADATA_ROLES_V1);
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};

// The text cursor lives only through typed ingress and binding, not the
// solver/output. The binary role vector remains the original contract.
pub const NATIVE_PHYSICS_TEXT_METADATA_ROLES_V1: [usize; 8] = [
    HOST_ARGS
        + size_of::<ContextInner>()
        + size_of::<ResourceContextQuoteV1>()
        + size_of::<NativeMnaDrivenScheduledPermitV1>()
        + size_of::<std::fs::Metadata>()
        + text::TEXT_HEADER_ROLE
        + size_of::<ResourceJobSnapshotV1>()
        + size_of::<NativePhysicsRunErrorV1>(),
    HOST_LOWER
        + size_of::<NativeMnaDrivenScheduledPermitV1>()
        + size_of::<NativeMnaDrivenScheduleV1>()
        + text::TEXT_INGRESS_ROLE
        + size_of::<NativePhysicsRunErrorV1>(),
    HOST_LOWER
        + size_of::<text::TextCursor>()
        + size_of::<NativeMnaDrivenScheduledPermitV1>()
        + host_max(MNA_STRUCTURE_METADATA_ROLES_V1)
        + size_of::<NativePhysicsRunErrorV1>(),
    HOST_LOWER
        + size_of::<text::TextCursor>()
        + host_max([
            host_max(NATIVE_MNA_DRIVE_METADATA_ROLES_V1)
                + size_of::<NativeMnaDrivenScheduledPermitV1>(),
            NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[1],
        ])
        + size_of::<NativePhysicsRunErrorV1>(),
    NATIVE_PHYSICS_METADATA_ROLES_V1[4],
    NATIVE_PHYSICS_METADATA_ROLES_V1[5],
    NATIVE_PHYSICS_METADATA_ROLES_V1[6],
    NATIVE_PHYSICS_METADATA_ROLES_V1[7],
];
pub const NATIVE_PHYSICS_TEXT_METADATA_SHELL_BYTES_V1: u64 = {
    let m = host_max(NATIVE_PHYSICS_TEXT_METADATA_ROLES_V1);
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
