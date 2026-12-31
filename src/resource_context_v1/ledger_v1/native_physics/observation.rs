//! Bounded, direct observation stream over the common native solver host.
//! The multi-observation lane owns only range/progress metadata and one frame.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsObservationSelectionV2 {
    Range { start: u64, count: u64 },
    All,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsObservationOptionsV2 {
    pub limits: ResourceLimitsV1,
    pub slots: LedgerSlotsV1,
    pub input_bytes: u64,
    pub response_bytes: u64,
    pub selection: NativePhysicsObservationSelectionV2,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsObservationFrameV2 {
    Header,
    StateBegin {
        ordinal: u64,
    },
    Observations {
        ordinal: u64,
        start: u64,
        count: u64,
    },
    StateEnd {
        ordinal: u64,
    },
    End,
}
use NativePhysicsObservationFrameV2 as Frame;
impl Frame {
    fn stage(self) -> S {
        match self {
            Self::Header => S::OutputHeader,
            Self::End => S::OutputEnd,
            _ => S::OutputState,
        }
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct NativePhysicsObservationProgressV2 {
    pub accepted_prefix: u64,
    pub emitted_prefix: u64,
    pub response_bytes: u64,
    pub active_ordinal: Option<u64>,
    pub state_begin_emitted: bool,
    pub observations_emitted: u64,
}
use NativePhysicsObservationProgressV2 as P;
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativePhysicsObservationCauseV2 {
    Native(NativePhysicsCauseV1),
    ObserveRange {
        start: u64,
        count: u64,
        unknowns: u64,
    },
}
use NativePhysicsObservationCauseV2 as OC;
#[derive(Debug, PartialEq)]
pub struct NativePhysicsObservationRunErrorV2 {
    pub stage: NativePhysicsStageV1,
    pub cause: NativePhysicsObservationCauseV2,
    pub progress: NativePhysicsObservationProgressV2,
    pub frame: Option<NativePhysicsObservationFrameV2>,
    pub job: Option<ResourceJobSnapshotV1>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsObservationRunReceiptV2 {
    pub diode_devices: u64,
    pub progress: NativePhysicsObservationProgressV2,
    pub job: ResourceJobSnapshotV1,
}
type ObsOptions = NativePhysicsObservationOptionsV2;
type ObsRun = Result<NativePhysicsObservationRunReceiptV2, NativePhysicsObservationRunErrorV2>;
pub(super) struct ObservationFailureSlot(Option<NativePhysicsObservationRunErrorV2>);
impl ObservationFailureSlot {
    #[cold]
    #[inline(never)]
    fn record(
        &mut self,
        p: P,
        stage: S,
        cause: OC,
        frame: Option<Frame>,
        job: Option<&JobBudgetV1>,
    ) -> Stop {
        assert!(
            self.0.is_none(),
            "native observation first failure already recorded"
        );
        self.0 = Some(NativePhysicsObservationRunErrorV2 {
            stage,
            cause,
            progress: p,
            frame,
            job: job.and_then(|j| j.snapshot().ok()),
        });
        #[cfg(test)]
        {
            let actual = self.0.as_ref().expect("recorded");
            checkpoint(TestPoint::NativePhysicsObservationFailureRecorded {
                stage: actual.stage,
                frame: actual.frame,
                progress: actual.progress,
                job: actual.job,
            });
        }
        Stop
    }
    #[cold]
    #[inline(never)]
    fn frame(&mut self, p: P, frame: Frame, cause: SimpleCause, job: &JobBudgetV1) -> Stop {
        self.record(
            p,
            frame.stage(),
            OC::Native(cause.into()),
            Some(frame),
            Some(job),
        )
    }
    fn frame_ledger(&mut self, p: P, frame: Frame, error: E, job: &JobBudgetV1) -> Stop {
        self.frame(p, frame, SimpleCause::Ledger { error }, job)
    }
}
impl HostFailure<P> for ObservationFailureSlot {
    #[cold]
    #[inline(never)]
    fn simple(&mut self, p: P, stage: S, cause: SimpleCause, job: Option<&JobBudgetV1>) -> Stop {
        self.record(p, stage, OC::Native(cause.into()), None, job)
    }
    #[cold]
    #[inline(never)]
    fn ingress(&mut self, cause: IngressFailure, job: &JobBudgetV1) -> Stop {
        self.simple(P::default(), cause.stage, cause.cause, Some(job))
    }
    #[cold]
    #[inline(never)]
    fn source(&mut self, p: P, stage: S, error: NativeMnaErrorV1, job: &JobBudgetV1) -> Stop {
        self.record(
            p,
            stage,
            OC::Native(Cause::Source { error }),
            None,
            Some(job),
        )
    }
    #[cold]
    #[inline(never)]
    fn drive(&mut self, p: P, error: NativeMnaDriveErrorV1, job: &JobBudgetV1) -> Stop {
        self.record(
            p,
            S::Drive,
            OC::Native(Cause::Drive { error }),
            None,
            Some(job),
        )
    }
    #[cold]
    #[inline(never)]
    fn schedule(&mut self, p: P, error: NativeMnaDrivenScheduleErrorV1, job: &JobBudgetV1) -> Stop {
        self.record(
            p,
            S::Schedule,
            OC::Native(Cause::Schedule { error }),
            None,
            Some(job),
        )
    }
    #[cold]
    #[inline(never)]
    fn trajectory(
        &mut self,
        p: P,
        stage: S,
        error: NativeMnaDrivenScheduledTrajectoryErrorV1,
        job: &JobBudgetV1,
    ) -> Stop {
        self.record(
            p,
            stage,
            OC::Native(Cause::Trajectory { error }),
            None,
            Some(job),
        )
    }
}
#[derive(Clone, Copy)]
pub(super) struct Resolved {
    pub(super) start: u64,
    pub(super) count: u64,
    pub(super) nodes: u64,
    pub(super) diode_devices: u64,
}
struct ObservationLane;
pub(super) fn valid(o: ObsOptions) -> bool {
    o.slots.jobs == 1
        && o.limits.workers == 1
        && o.limits.disk_bytes == 0
        && !matches!(
            o.selection,
            NativePhysicsObservationSelectionV2::Range { count: 0, .. }
        )
}
pub fn quote_native_physics_observation_context_v2(
    options: ObsOptions,
) -> R<ResourceContextQuoteV1> {
    if !valid(options) {
        return Err(error(C::InvalidRequest));
    }
    quote_context_with_shell(
        ResourceRequestV1::ExplicitV1(options.limits),
        options.slots,
        NATIVE_PHYSICS_OBSERVATION_METADATA_SHELL_BYTES_V2,
    )
}
pub fn quote_native_physics_text_observation_context_v2(
    options: ObsOptions,
) -> R<ResourceContextQuoteV1> {
    if !valid(options) {
        return Err(error(C::InvalidRequest));
    }
    quote_context_with_shell(
        ResourceRequestV1::ExplicitV1(options.limits),
        options.slots,
        NATIVE_PHYSICS_TEXT_OBSERVATION_METADATA_SHELL_BYTES_V2,
    )
}
pub fn run_native_physics_observation_v2(
    path: &Path,
    options: ObsOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> ObsRun {
    run_observation::<BinaryCarrier, true>(path, options, writer, cancel)
}
/// Explicit original diagnostic comparator; never an automatic fallback.
pub fn run_native_physics_original_observation_v2(
    path: &Path,
    options: ObsOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> ObsRun {
    run_observation::<BinaryCarrier, false>(path, options, writer, cancel)
}
pub fn run_native_physics_text_observation_v2(
    path: &Path,
    options: ObsOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> ObsRun {
    run_observation::<text::TextCursor, true>(path, options, writer, cancel)
}
/// Text-carrier equivalent of the original diagnostic comparator.
pub fn run_native_physics_text_original_observation_v2(
    path: &Path,
    options: ObsOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> ObsRun {
    run_observation::<text::TextCursor, false>(path, options, writer, cancel)
}
pub fn run_native_physics_projected_observation_v2(
    path: &Path,
    options: ObsOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> ObsRun {
    run_native_physics_observation_v2(path, options, writer, cancel)
}
pub fn run_native_physics_text_projected_observation_v2(
    path: &Path,
    options: ObsOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> ObsRun {
    run_native_physics_text_observation_v2(path, options, writer, cancel)
}
fn run_observation<T: Carrier, const PROJECTED: bool>(
    path: &Path,
    options: ObsOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> ObsRun {
    let mut failure = ObservationFailureSlot(None);
    match run_inner::<T, ObservationLane, PROJECTED>(path, options, writer, cancel, &mut failure) {
        Ok(receipt) => {
            assert!(
                failure.0.is_none(),
                "native observation success recorded failure"
            );
            Ok(receipt)
        }
        Err(Stop) => Err(failure
            .0
            .take()
            .expect("native observation missing first failure")),
    }
}
// Shared exact observation stream, monomorphized by compile-time wire
// literals and actual lane-specific progress/failure types. No additional
// schema argument or repair flag exists in the strict functions.
macro_rules! observation_stream_functions {
    ($schema:literal, $scope:literal, $header_extra:literal, $end_extra:literal;
     $before_work:ident, $after_work:ident, $read:ident, $before_write:ident;
     [$($expected:ident, $emitted:ident)?]) => {
fn begin(
    job: &JobBudgetV1,
    p: P,
    frame: Frame,
    work: u128,
    cancel: &AtomicBool,
    fail: &mut ObservationFailureSlot,
) -> SmallRun<()> {
    #[cfg(test)]
    checkpoint(TestPoint::$before_work {
        frame,
        work,
        progress: p,
    });
    check_cancel(cancel).map_err(|e| fail.frame_ledger(p, frame, e, job))?;
    job.debit_work(work, cancel)
        .map_err(|e| fail.frame_ledger(p, frame, e, job))?;
    #[cfg(test)]
    checkpoint(TestPoint::$after_work {
        frame,
        work,
        progress: p,
    });
    check_cancel(cancel).map_err(|e| fail.frame_ledger(p, frame, e, job))
}
fn authorize(
    job: &JobBudgetV1,
    p: &mut P,
    frame: Frame,
    line: &Line,
    opts: ObsOptions,
    cancel: &AtomicBool,
    fail: &mut ObservationFailureSlot,
) -> SmallRun<()> {
    let bytes = line.len as u64;
    let next = p
        .response_bytes
        .checked_add(bytes)
        .ok_or_else(|| fail.frame(*p, frame, SimpleCause::Invariant, job))?;
    if next > opts.response_bytes {
        return Err(fail.frame(
            *p,
            frame,
            SimpleCause::ResponseLimit {
                need: next,
                cap: opts.response_bytes,
            },
            job,
        ));
    }
    job.debit_payload(bytes, cancel)
        .map_err(|e| fail.frame_ledger(*p, frame, e, job))?;
    p.response_bytes = next;
    Ok(())
}
fn write(
    job: &JobBudgetV1,
    p: &mut P,
    frame: Frame,
    line: &Line,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
    fail: &mut ObservationFailureSlot,
) -> SmallRun<()> {
    #[cfg(test)]
    checkpoint(TestPoint::$before_write {
        frame,
        bytes: line.len as u64,
        progress: *p,
    });
    check_cancel(cancel).map_err(|e| fail.frame_ledger(*p, frame, e, job))?;
    writer
        .write_all(line.bytes())
        .and_then(|()| writer.flush())
        .map_err(|_| fail.frame(*p, frame, SimpleCause::OutputIo, job))?;
    match frame {
        Frame::StateBegin { .. } => p.state_begin_emitted = true,
        $(Frame::PhysicalRefinement { .. } => p.$emitted = true,)?
        Frame::Observations { count, .. } => p.observations_emitted += count,
        Frame::StateEnd { .. } => {
            p.emitted_prefix = p.accepted_prefix;
            p.active_ordinal = None;
            p.state_begin_emitted = false;
            p.observations_emitted = 0;
            $(p.$expected = false; p.$emitted = false;)?
        }
        Frame::Header | Frame::End => {}
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)] // Genuine metered frame/sink and first failure slot.
fn emit(
    job: &JobBudgetV1,
    p: &mut P,
    frame: Frame,
    line: &Line,
    opts: ObsOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
    fail: &mut ObservationFailureSlot,
) -> SmallRun<()> {
    authorize(job, p, frame, line, opts, cancel, fail)?;
    write(job, p, frame, line, writer, cancel, fail)
}
#[allow(clippy::too_many_arguments)]
fn observe_chunk(
    job: &JobBudgetV1,
    p: &mut P,
    cursor: &NativeMnaDrivenScheduledTrajectoryV1<'_, '_, '_>,
    ordinal: u64,
    start: u64,
    count: u64,
    resolved: Resolved,
    opts: ObsOptions,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
    fail: &mut ObservationFailureSlot,
) -> SmallRun<()> {
    let frame = Frame::Observations {
        ordinal,
        start,
        count,
    };
    begin(job, *p, frame, 128 + 8 * u128::from(count), cancel, fail)?;
    let mut line = Line::new();
    let invariant =
        |fail: &mut ObservationFailureSlot| fail.frame(*p, frame, SimpleCause::Invariant, job);
    let end = start.checked_add(count).ok_or_else(|| invariant(fail))?;
    let a = usize::try_from(start).map_err(|_| invariant(fail))?;
    let b = usize::try_from(end).map_err(|_| invariant(fail))?;
    let values = cursor
        .current_as_slice()
        .get(a..b)
        .ok_or_else(|| invariant(fail))?;
    write!(&mut line,concat!("{{\"schema\":",$schema,",\"kind\":\"observations\",\"ordinal\":{},\"first_index\":{},\"count\":{},\"values\":["),ordinal,start,count)
        .map_err(|_|fail.frame(*p,frame,SimpleCause::OutputFormat,job))?;
    // 32*(20-digit index + unit + 16-hex bits + finite 25-char decimal
    // and punctuation <108 bytes) + fixed prefix fits the checked 4096 Line.
    for i in 0..count {
        check_cancel(cancel).map_err(|e| fail.frame_ledger(*p, frame, e, job))?;
        let index = start + i;
        let value = values[i as usize];
        #[cfg(test)]
        checkpoint(TestPoint::$read {
            ordinal,
            index,
            bits: value.to_bits(),
        });
        check_cancel(cancel).map_err(|e| fail.frame_ledger(*p, frame, e, job))?;
        if !value.is_finite() {
            return Err(fail.frame(*p, frame, SimpleCause::OutputFormat, job));
        }
        if i != 0 {
            line.write_str(",")
                .map_err(|_| fail.frame(*p, frame, SimpleCause::OutputFormat, job))?;
        }
        let unit = if index < resolved.nodes { "V" } else { "A" };
        write!(
            &mut line,
            "{{\"index\":{index},\"unit\":\"{unit}\",\"bits\":\"{:016x}\",\"value\":{:.17e}}}",
            value.to_bits(),
            value
        )
        .map_err(|_| fail.frame(*p, frame, SimpleCause::OutputFormat, job))?;
    }
    line.write_str("]}\n")
        .map_err(|_| fail.frame(*p, frame, SimpleCause::OutputFormat, job))?;
    emit(job, p, frame, &line, opts, writer, cancel, fail)
}

#[allow(clippy::too_many_arguments)]
fn observation_header<T: Carrier>(
    line: &mut Line,
    src: NativeMnaSourceDescriptorV1,
    structure: &NativeMnaStructureReceiptV1,
    plan: NativeMnaDrivenScheduleDescriptorV1,
    opts: ObsOptions,
    resolved: Resolved,
    gm: GmresPolicyV1,
    policy: NativeMnaNonlinearPolicyV1,
) -> fmt::Result {
    write!(
        line,
        concat!("{{\"schema\":",$schema,",\"kind\":\"header\",\"scope\":\"",$scope,"\",\"format\":\"{}\",\"nodes\":{},\"devices\":{},\"unknowns\":{},\"targets\":{},\"observe_start\":{},\"observe_count\":{},\"selection\":\"{}\"", $header_extra),
        T::FORMAT,
        src.nodes,
        src.devices,
        src.unknowns,
        plan.count,
        resolved.start,
        resolved.count,
        match opts.selection {
            NativePhysicsObservationSelectionV2::Range { .. } => "range",
            NativePhysicsObservationSelectionV2::All => "all",
        }
    )?;
    header_diode(line, src.devices, resolved.diode_devices)?;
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

fn state_begin_line(
    line: &mut Line,
    selection: &NativeMnaDrivenScheduleSelectionReceiptV1,
    receipt: &NativeMnaDrivenAcceptanceReceiptV1,
    older: Option<u64>,
    resolved: Resolved,
    $($expected: bool,)?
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
        concat!("{{\"schema\":",$schema,",\"kind\":\"state_begin\",\"ordinal\":{},\"time_bits\":\"{:016x}\",\"time\":{:.17e},\"method_tag\":{},\"method\":\"{}\",\"lineage\":{},\"predecessor\":"),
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
        ",\"observe_start\":{},\"observe_count\":{},\"sample\":\"{}\",\"disposition\":\"{}\"",
        resolved.start, resolved.count, sample, disposition
    )?;
    $(write!(line, ",\"repair_expected\":{}", $expected)?;)?
    write!(line,
        ",\"nonlinear\":{{\"directions_issued\":{},\"directions_completed\":{},\"trials_issued\":{},\"trials_completed\":{},\"accepted_iterations\":{},\"rejected_trials\":{}}},\"selection\":{{\"prepaid\":{},\"authorized\":{},\"unused\":{},\"actions\":{},\"refills\":{},\"barriers\":{}}},\"physical\":{{\"max_kcl_a\":{:.17e},\"max_kcl_relative\":{:.17e},\"max_voltage_source_relative\":{:.17e},\"max_storage_relative\":{:.17e},\"source_delivered_w\":{:.17e},\"resistor_absorbed_w\":{:.17e},\"capacitor_absorbed_w\":{:.17e},\"inductor_absorbed_w\":{:.17e},\"power_balance_w\":{:.17e},\"capacitor_stored_j\":{:.17e},\"inductor_stored_j\":{:.17e},\"energy\":",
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
    physical_diode(line, physical, resolved.diode_devices, method == "initial")?;
    line.write_str("}}\n")
}

fn observation_end_line(
    line: &mut Line,
    p: P,
    job: ResourceJobSnapshotV1,
    opts: ObsOptions,
) -> fmt::Result {
    writeln!(
        line,
        concat!("{{\"schema\":",$schema,",\"kind\":\"end\",\"scope\":\"",$scope,"\",\"accepted_prefix\":{},\"emitted_prefix\":{},\"response_before_end\":{},\"work_spent\":{},\"payload_before_end\":{},\"peak_resident_bytes\":{},\"limits\":{{\"resident_bytes\":{},\"work_credits\":{},\"payload_bytes\":{},\"metadata_bytes\":{},\"response_bytes\":{}}},\"verified_external\":false,\"lte\":false,\"active_ordinal\":null,\"state_begin_emitted\":false,\"observations_emitted\":0",$end_extra,"}}"),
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

    };
}
pub(super) use observation_stream_functions;
observation_stream_functions!("2", "native-scheduled-discrete-observations-v2", "", "";
    NativePhysicsObservationBeforeOutputWork, NativePhysicsObservationAfterOutputWork,
    NativePhysicsObservationRead, NativePhysicsObservationBeforeOutputWrite; []);

impl HostLane for ObservationLane {
    type Options = ObsOptions;
    type Capability = ();
    const REFINED: bool = false;
    type Progress = P;
    type Slot = ObservationFailureSlot;
    type Resolved = Resolved;
    type Receipt = NativePhysicsObservationRunReceiptV2;
    fn valid(options: ObsOptions) -> bool {
        valid(options)
    }
    fn limits(options: ObsOptions) -> ResourceLimitsV1 {
        options.limits
    }
    fn input_cap(options: ObsOptions) -> u64 {
        options.input_bytes
    }
    fn context<T: Carrier>(
        options: ObsOptions,
        cancel: &AtomicBool,
    ) -> R<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1, ())> {
        let req = ResourceRequestV1::ExplicitV1(options.limits);
        let (context, permit) = if T::FORMAT == "NVMNATEXT1" {
            group_native::create_native_physics_text_observation_scheduled_context_v2(
                req,
                options.slots,
                cancel,
            )
        } else {
            group_native::create_native_physics_observation_scheduled_context_v2(
                req,
                options.slots,
                cancel,
            )
        }?;
        Ok((context, permit, ()))
    }
    fn resolve(
        options: ObsOptions,
        src: NativeMnaSourceDescriptorV1,
        diode_devices: u64,
        job: &JobBudgetV1,
        p: P,
        fail: &mut ObservationFailureSlot,
    ) -> SmallRun<Resolved> {
        let (start, count) = match options.selection {
            NativePhysicsObservationSelectionV2::Range { start, count } => (start, count),
            NativePhysicsObservationSelectionV2::All => (0, src.unknowns),
        };
        if count == 0
            || start
                .checked_add(count)
                .is_none_or(|end| end > src.unknowns || usize::try_from(end).is_err())
        {
            return Err(fail.record(
                p,
                S::Observe,
                OC::ObserveRange {
                    start,
                    count,
                    unknowns: src.unknowns,
                },
                None,
                Some(job),
            ));
        }
        Ok(Resolved {
            start,
            count,
            nodes: src.nodes,
            diode_devices,
        })
    }
    #[allow(clippy::too_many_arguments)]
    fn emit_header<T: Carrier>(
        job: &JobBudgetV1,
        p: &mut P,
        src: NativeMnaSourceDescriptorV1,
        structure: &NativeMnaStructureReceiptV1,
        plan: NativeMnaDrivenScheduleDescriptorV1,
        opts: ObsOptions,
        resolved: Resolved,
        gm: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        writer: &mut dyn Write,
        cancel: &AtomicBool,
        fail: &mut ObservationFailureSlot,
    ) -> SmallRun<()> {
        let frame = Frame::Header;
        begin(
            job,
            *p,
            frame,
            header_work(resolved.diode_devices),
            cancel,
            fail,
        )?;
        let mut line = Line::new();
        observation_header::<T>(&mut line, src, structure, plan, opts, resolved, gm, policy)
            .map_err(|_| fail.frame(*p, frame, SimpleCause::OutputFormat, job))?;
        emit(job, p, frame, &line, opts, writer, cancel, fail)
    }
    fn accept(p: &mut P, ordinal: u64) {
        p.accepted_prefix = ordinal + 1;
        p.active_ordinal = Some(ordinal);
        p.state_begin_emitted = false;
        p.observations_emitted = 0;
    }
    #[cfg(test)]
    fn retired(owner: ResourceOwnerIdV1, p: P) {
        checkpoint(TestPoint::NativePhysicsObservationBeforeRetiredDrop { owner, progress: p });
    }
    #[allow(clippy::too_many_arguments)]
    fn emit_state(
        job: &JobBudgetV1,
        p: &mut P,
        cursor: &NativeMnaDrivenScheduledTrajectoryV1<'_, '_, '_>,
        selection: &NativeMnaDrivenScheduleSelectionReceiptV1,
        receipt: &NativeMnaDrivenAcceptanceReceiptV1,
        older: Option<u64>,
        opts: ObsOptions,
        resolved: Resolved,
        writer: &mut dyn Write,
        cancel: &AtomicBool,
        fail: &mut ObservationFailureSlot,
    ) -> SmallRun<()> {
        let ordinal = selection.ordinal;
        {
            let frame = Frame::StateBegin { ordinal };
            begin(
                job,
                *p,
                frame,
                state_work(resolved.diode_devices),
                cancel,
                fail,
            )?;
            let mut line = Line::new();
            state_begin_line(&mut line, selection, receipt, older, resolved)
                .map_err(|_| fail.frame(*p, frame, SimpleCause::OutputFormat, job))?;
            emit(job, p, frame, &line, opts, writer, cancel, fail)?;
        }
        while p.observations_emitted < resolved.count {
            let start = resolved.start + p.observations_emitted;
            let count = (resolved.count - p.observations_emitted).min(32);
            observe_chunk(
                job, p, cursor, ordinal, start, count, resolved, opts, writer, cancel, fail,
            )?;
        }
        let frame = Frame::StateEnd { ordinal };
        if p.active_ordinal != Some(ordinal)
            || !p.state_begin_emitted
            || p.observations_emitted != resolved.count
        {
            return Err(fail.frame(*p, frame, SimpleCause::Invariant, job));
        }
        begin(job, *p, frame, 128, cancel, fail)?;
        let mut line = Line::new();
        writeln!(
            &mut line,
            "{{\"schema\":2,\"kind\":\"state_end\",\"ordinal\":{ordinal},\"observe_count\":{}}}",
            resolved.count
        )
        .map_err(|_| fail.frame(*p, frame, SimpleCause::OutputFormat, job))?;
        emit(job, p, frame, &line, opts, writer, cancel, fail)
    }
    #[inline(never)]
    fn footer(
        job: &JobBudgetV1,
        p: &mut P,
        options: ObsOptions,
        diode_devices: u64,
        writer: &mut dyn Write,
        cancel: &AtomicBool,
        fail: &mut ObservationFailureSlot,
    ) -> SmallRun<NativePhysicsObservationRunReceiptV2> {
        let frame = Frame::End;
        if p.active_ordinal.is_some()
            || p.accepted_prefix != p.emitted_prefix
            || p.state_begin_emitted
            || p.observations_emitted != 0
        {
            return Err(fail.frame(*p, frame, SimpleCause::Invariant, job));
        }
        begin(job, *p, frame, 128, cancel, fail)?;
        let mut line = Line::new();
        let before = job
            .snapshot()
            .map_err(|e| fail.frame_ledger(*p, frame, e, job))?;
        observation_end_line(&mut line, *p, before, options)
            .map_err(|_| fail.frame(*p, frame, SimpleCause::OutputFormat, job))?;
        authorize(job, p, frame, &line, options, cancel, fail)?;
        let final_job = job
            .snapshot()
            .map_err(|e| fail.frame_ledger(*p, frame, e, job))?;
        write(job, p, frame, &line, writer, cancel, fail)?;
        Ok(NativePhysicsObservationRunReceiptV2 {
            diode_devices,
            progress: *p,
            job: final_job,
        })
    }
}

// Separate, actual V2 host/phase roles. The common owner/solver shell is
// reused; the single V1 failure slot and progress are replaced, not retained.
const V2_HOST_ARGS: usize = HOST_ARGS - size_of::<NativePhysicsOptionsV1>() - size_of::<Progress>()
    + size_of::<ObsOptions>()
    + size_of::<P>();
const V2_LOWER: usize = HOST_LOWER - HOST_ARGS + V2_HOST_ARGS + size_of::<Resolved>();
const V2_NONLOWER: usize = HOST_NONLOWER - HOST_ARGS + V2_HOST_ARGS + size_of::<Resolved>();
const V2_SLOT: usize =
    NATIVE_PHYSICS_OBSERVATION_FAILURE_SLOT_BYTES_V2 + size_of::<&mut ObservationFailureSlot>();
const V2_PHASE_REFS: usize = PHASE_COMMON_REFS
    - size_of::<&mut Progress>()
    - size_of::<NativePhysicsOptionsV1>()
    - size_of::<&mut FailureSlot>()
    + size_of::<&mut P>()
    + size_of::<ObsOptions>()
    + size_of::<&mut ObservationFailureSlot>()
    + size_of::<Resolved>();
const V2_INITIAL_REFS: usize =
    V2_PHASE_REFS + size_of::<&NativeMnaDrivenScheduleV1>() + size_of::<&PinnedF64V1>();
const V2_PULL_REFS: usize = V2_PHASE_REFS + size_of::<&mut NativeMnaDrivenScheduledTrajectoryV1>();
const V2_RECORD_ARGS: usize = size_of::<&mut ObservationFailureSlot>()
    + size_of::<P>()
    + size_of::<S>()
    + size_of::<Option<Frame>>()
    + size_of::<Option<&JobBudgetV1>>();
const V2_MAPPER_ARGS: usize = size_of::<&mut ObservationFailureSlot>()
    + size_of::<P>()
    + size_of::<S>()
    + size_of::<&JobBudgetV1>()
    + size_of::<Frame>();
const V2_FORWARDER_ARGS: usize = host_max([
    size_of::<&mut ObservationFailureSlot>() + size_of::<S>() + size_of::<&JobBudgetV1>(),
    size_of::<&mut ObservationFailureSlot>()
        + size_of::<P>()
        + size_of::<Frame>()
        + size_of::<&JobBudgetV1>(),
]);
const V2_COLD: usize = V2_RECORD_ARGS
    + V2_MAPPER_ARGS
    + V2_FORWARDER_ARGS
    + host_max([size_of::<OC>(), COLD_FORWARDED_PAYLOAD])
    + size_of::<NativePhysicsObservationRunErrorV2>()
    + size_of::<Option<ResourceJobSnapshotV1>>()
    + size_of::<Stop>();
const V2_BEGIN_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<P>()
    + size_of::<Frame>()
    + size_of::<u128>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut ObservationFailureSlot>();
const V2_BEGIN: usize =
    V2_BEGIN_ARGS + size_of::<SmallRun<()>>() + host_max([size_of::<Result<(), E>>(), V2_COLD]);
const V2_AUTH_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut P>()
    + size_of::<Frame>()
    + size_of::<&Line>()
    + size_of::<ObsOptions>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut ObservationFailureSlot>();
const V2_AUTH: usize = V2_AUTH_ARGS
    + 2 * size_of::<u64>()
    + size_of::<SmallRun<()>>()
    + host_max([size_of::<Result<(), E>>(), V2_COLD]);
const V2_WRITE_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut P>()
    + size_of::<Frame>()
    + size_of::<&Line>()
    + size_of::<&mut dyn Write>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut ObservationFailureSlot>();
const V2_WRITE: usize = V2_WRITE_ARGS
    + size_of::<&[u8]>()
    + size_of::<SmallRun<()>>()
    + host_max([size_of::<std::io::Result<()>>(), V2_COLD]);
const V2_EMIT_ARGS: usize = V2_AUTH_ARGS + size_of::<&mut dyn Write>();
const V2_EMIT: usize = V2_EMIT_ARGS + size_of::<SmallRun<()>>() + host_max([V2_AUTH, V2_WRITE]);
const V2_STATE_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut P>()
    + size_of::<&NativeMnaDrivenScheduledTrajectoryV1>()
    + size_of::<&NativeMnaDrivenScheduleSelectionReceiptV1>()
    + size_of::<&NativeMnaDrivenAcceptanceReceiptV1>()
    + size_of::<Option<u64>>()
    + size_of::<ObsOptions>()
    + size_of::<Resolved>()
    + size_of::<&mut dyn Write>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut ObservationFailureSlot>();
const V2_STATE_LINE: usize = STATE_LINE_ARGS - size_of::<f64>() - size_of::<u64>()
    + size_of::<Resolved>()
    + host_max([
        STATE_LINE_LOCALS + host_max([FORMAT_CALL + size_of::<f64>(), OPTIONAL_ROLE, FORMAT_CALL]),
        size_of::<&NativeMnaPhysicalReceiptV1>() + host_max([ENERGY_ROLE, DIODE_FORMAT_ROLE]),
    ]);
const V2_CHUNK_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&mut P>()
    + size_of::<&NativeMnaDrivenScheduledTrajectoryV1>()
    + 3 * size_of::<u64>()
    + size_of::<Resolved>()
    + size_of::<ObsOptions>()
    + size_of::<&mut dyn Write>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut ObservationFailureSlot>();
// Before the actual subrange is obtained, the invariant closure holds
// shared captures of progress/frame/job and forwards the actual slot on
// failure. The checked range result is not a second retained values slice.
const V2_RANGE_CLOSURE: usize = size_of::<&P>() + size_of::<&Frame>() + size_of::<&&JobBudgetV1>();
const V2_PRE_RANGE: usize = V2_RANGE_CLOSURE
    + size_of::<u64>()
    + 2 * size_of::<usize>()
    + host_max([
        size_of::<Option<u64>>(),
        size_of::<Result<usize, std::num::TryFromIntError>>(),
        size_of::<Option<&[f64]>>(),
    ])
    + host_max([0, size_of::<&mut ObservationFailureSlot>() + V2_COLD]);
const V2_CHUNK_FORMAT: usize = size_of::<&[f64]>()
    + 2 * size_of::<usize>()
    + 3 * size_of::<u64>()
    + size_of::<f64>()
    + size_of::<&str>()
    + FORMAT_CALL;
const V2_CHUNK_ROLE: usize = V2_CHUNK_ARGS
    + size_of::<Frame>()
    + size_of::<SmallRun<()>>()
    + host_max([
        V2_BEGIN,
        size_of::<Line>() + host_max([V2_PRE_RANGE, V2_CHUNK_FORMAT + V2_COLD, V2_EMIT]),
    ]);
const V2_STATE_ROLE: usize = size_of::<ContextInner>()
    + V2_STATE_ARGS
    + size_of::<u64>()
    + size_of::<SmallRun<()>>()
    + host_max([
        size_of::<Frame>()
            + host_max([
                V2_BEGIN,
                size_of::<Line>() + host_max([V2_STATE_LINE, V2_COLD, V2_EMIT]),
            ]),
        2 * size_of::<u64>() + V2_CHUNK_ROLE,
        size_of::<Frame>()
            + host_max([
                V2_BEGIN,
                size_of::<Line>() + host_max([FORMAT_CALL, V2_COLD, V2_EMIT]),
            ]),
    ]);
const V2_HEADER_ARGS: usize = V1_HEADER_ADAPTER_ARGS
    - size_of::<NativePhysicsOptionsV1>()
    - size_of::<&mut Progress>()
    - size_of::<&mut FailureSlot>()
    + size_of::<ObsOptions>()
    + size_of::<Resolved>()
    + size_of::<&mut P>()
    + size_of::<&mut ObservationFailureSlot>();
// Selection label and actual direction-policy label are formatted in
// separate calls: the same one &str role bounds either return.
const V2_HEADER_FORMAT: usize =
    HEADER_LINE_ARGS - size_of::<NativePhysicsOptionsV1>() - size_of::<&str>() - size_of::<u64>()
        + size_of::<ObsOptions>()
        + size_of::<Resolved>()
        + host_max([size_of::<&str>() + FORMAT_CALL, PAIR_ROLE]);
const V2_RESOLVE_ARGS: usize = size_of::<u64>()
    + size_of::<ObsOptions>()
    + size_of::<NativeMnaSourceDescriptorV1>()
    + size_of::<&JobBudgetV1>()
    + size_of::<P>()
    + size_of::<&mut ObservationFailureSlot>();
const V2_HEADER: usize = V2_LOWER
    + V2_SLOT
    + RETAINED_PLAN
    + host_max([
        V2_HEADER_ARGS
            + size_of::<ContextInner>()
            + size_of::<Frame>()
            + host_max([
                V2_BEGIN,
                size_of::<Line>() + host_max([V2_HEADER_FORMAT, V2_COLD, V2_EMIT]),
            ]),
        V2_RESOLVE_ARGS + 2 * size_of::<u64>() + size_of::<SmallRun<Resolved>>() + V2_COLD,
    ]);
const V2_FOOTER_ARGS: usize = size_of::<u64>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&mut P>()
    + size_of::<ObsOptions>()
    + size_of::<&mut dyn Write>()
    + size_of::<&AtomicBool>()
    + size_of::<&mut ObservationFailureSlot>();
const V2_END_FORMAT: usize = size_of::<&mut Line>()
    + size_of::<P>()
    + size_of::<ResourceJobSnapshotV1>()
    + size_of::<ObsOptions>()
    + FORMAT_CALL;
const V2_FOOTER: usize = V2_NONLOWER
    + V2_SLOT
    + host_max([
        V2_FOOTER_ARGS
            + size_of::<Frame>()
            + size_of::<ContextInner>()
            + size_of::<SmallRun<NativePhysicsObservationRunReceiptV2>>()
            + host_max([
                V2_BEGIN,
                size_of::<Line>()
                    + host_max([
                        size_of::<Result<ResourceJobSnapshotV1, E>>() + V2_COLD,
                        size_of::<ResourceJobSnapshotV1>() + V2_END_FORMAT,
                        V2_AUTH,
                        size_of::<ResourceJobSnapshotV1>() + V2_WRITE,
                        size_of::<NativePhysicsObservationRunReceiptV2>(),
                    ]),
            ]),
        size_of::<ObsRun>(),
    ]);
const V2_ENTRY: usize = V2_HOST_ARGS
    + V2_SLOT
    + size_of::<ContextInner>()
    + size_of::<ResourceContextQuoteV1>()
    + size_of::<NativeMnaDrivenScheduledPermitV1>()
    + size_of::<std::fs::Metadata>();
const V2_INGRESS: usize = V2_LOWER - size_of::<Resolved>() + V2_SLOT + RETAINED_PLAN;
const V2_STRUCTURE: usize = V2_LOWER - size_of::<Resolved>()
    + V2_SLOT
    + size_of::<NativeMnaDrivenScheduledPermitV1>()
    + host_max([
        host_max(MNA_STRUCTURE_METADATA_ROLES_V1),
        SOURCE_RETURN + V2_COLD,
    ]);
const V2_DRIVE: usize = V2_LOWER - size_of::<Resolved>()
    + V2_SLOT
    + host_max([
        host_max(NATIVE_MNA_DRIVE_METADATA_ROLES_V1)
            + size_of::<NativeMnaDrivenScheduledPermitV1>(),
        NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[1],
        size_of::<NativeMnaDrivenScheduledPermitV1>() + DRIVE_RETURN + V2_COLD,
    ]);
const V2_INITIAL: usize = V2_LOWER
    + V2_SLOT
    + V2_INITIAL_REFS
    + size_of::<SmallRun<NativeMnaDrivenScheduledTrajectoryV1>>()
    + host_max([
        NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[4],
        RETAINED_PLAN + INITIAL_RETURN + V2_COLD,
        RETAINED_PLAN
            + size_of::<NativeMnaDrivenScheduledTrajectoryV1>()
            + size_of::<NativeMnaDrivenScheduledInitialReceiptV1>()
            + V2_STATE_ROLE,
    ]);
const V2_PULL: usize = V2_LOWER
    + V2_SLOT
    + V2_PULL_REFS
    + size_of::<SmallRun<PullProgress>>()
    + host_max([
        host_max([
            NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[2],
            NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[3],
            NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[5],
            NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1[6],
        ]),
        RETAINED_PLAN + size_of::<NativeMnaDrivenScheduledTrajectoryV1>() + PULL_RETURN + V2_COLD,
        RETAINED_PLAN
            + size_of::<NativeMnaDrivenScheduledTrajectoryV1>()
            + size_of::<NativeMnaDrivenScheduledPullV1>()
            + V2_STATE_ROLE,
    ]);
pub const NATIVE_PHYSICS_OBSERVATION_METADATA_ROLES_V2: [usize; 8] = [
    V2_ENTRY
        + CARRIER_BINARY
        + host_max([
            size_of::<[u8; 64]>() + size_of::<[u64; 8]>() + size_of::<IngressRun<DeckHeader>>(),
            V2_COLD,
        ]),
    V2_INGRESS
        + CARRIER_BINARY
        + host_max([
            super::super::f64_file::FILE_SECTION_METADATA_ROLE - size_of::<File>(),
            INGRESS_RETURN + V2_COLD,
        ]),
    V2_STRUCTURE + CARRIER_BINARY,
    V2_DRIVE + CARRIER_BINARY,
    V2_INITIAL,
    V2_PULL,
    V2_HEADER,
    V2_FOOTER,
];
pub const NATIVE_PHYSICS_TEXT_OBSERVATION_METADATA_ROLES_V2: [usize; 8] = [
    V2_ENTRY + CARRIER_TEXT + host_max([text::TEXT_HEADER_ROLE - CARRIER_TEXT, V2_COLD]),
    V2_INGRESS
        + CARRIER_TEXT
        + host_max([
            text::TEXT_INGRESS_ROLE - CARRIER_TEXT,
            INGRESS_RETURN + V2_COLD,
        ]),
    V2_STRUCTURE + CARRIER_TEXT,
    V2_DRIVE + CARRIER_TEXT,
    V2_INITIAL,
    V2_PULL,
    V2_HEADER,
    V2_FOOTER,
];
pub const NATIVE_PHYSICS_OBSERVATION_METADATA_SHELL_BYTES_V2: u64 = {
    let m = host_max(NATIVE_PHYSICS_OBSERVATION_METADATA_ROLES_V2);
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
pub const NATIVE_PHYSICS_TEXT_OBSERVATION_METADATA_SHELL_BYTES_V2: u64 = {
    let m = host_max(NATIVE_PHYSICS_TEXT_OBSERVATION_METADATA_ROLES_V2);
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
