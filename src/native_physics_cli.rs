//! Thin explicit command adapter; no legacy physical dispatch.
use ruat::native_physics_series::*;
use ruat::{
    native_physics::*,
    resource_context_v1::{ResourceLimitsV1, ledger_v1::*},
};
use std::{ffi::OsString, fmt::Write as _, path::Path, sync::atomic::AtomicBool};

fn mna_reason(e: &NativeMnaErrorV1) -> String {
    match e {
        NativeMnaErrorV1::Input { code, .. } => format!("{code:?}"),
        NativeMnaErrorV1::Ledger { error, .. }
        | NativeMnaErrorV1::Native { error, .. }
        | NativeMnaErrorV1::EvaluationNative { error, .. } => format!("{:?}", error.code),
        NativeMnaErrorV1::Physics { code, .. } => format!("{code:?}"),
        NativeMnaErrorV1::Invariant { code, .. } => format!("{code:?}"),
    }
}
fn drive_reason(e: &NativeMnaDriveErrorV1) -> String {
    match &e.cause {
        NativeMnaDriveCauseV1::Input { code, .. } => format!("{code:?}"),
        NativeMnaDriveCauseV1::Ledger { error } => format!("{:?}", error.code),
        NativeMnaDriveCauseV1::Invariant => "Invariant".into(),
    }
}
fn schedule_reason(e: &NativeMnaDrivenScheduleErrorV1) -> String {
    match &e.cause {
        NativeMnaDrivenScheduleCauseV1::Input { code, .. } => format!("{code:?}"),
        NativeMnaDrivenScheduleCauseV1::Ledger { error } => format!("{:?}", error.code),
        NativeMnaDrivenScheduleCauseV1::WrongPermitContext => "WrongPermitContext".into(),
        NativeMnaDrivenScheduleCauseV1::Invariant => "Invariant".into(),
    }
}
fn gmres_reason(e: &GmresErrorV1) -> String {
    match e {
        GmresErrorV1::Input { code, .. } => format!("{code:?}"),
        GmresErrorV1::Policy { field, .. } => format!("{field:?}"),
        GmresErrorV1::Native { ledger, .. } => format!("{:?}", ledger.code),
        GmresErrorV1::Ledger { error, .. } => format!("{:?}", error.code),
        GmresErrorV1::Numerical { code, .. } => format!("{code:?}"),
        GmresErrorV1::Spmv { .. } => "Spmv".into(),
    }
}
fn correction_reason(e: &NativeMnaCorrectionErrorV1) -> String {
    use NativeMnaCorrectionCauseV1 as C;
    match &e.cause {
        C::Input { code, .. }
        | C::FinalResidual { code, .. }
        | C::MeritRejected { code, .. }
        | C::Normalize { code, .. } => format!("{code:?}"),
        C::Ledger { error, .. } | C::Native { error, .. } | C::TrialLedger { error, .. } => {
            format!("{:?}", error.code)
        }
        C::Evaluation(e) => mna_reason(&e.error),
        C::Gmres(e) => gmres_reason(e),
        C::Csc(_) => "Csc".into(),
        C::F64(_) => "F64".into(),
        C::Defect(_) => "Defect".into(),
        C::OriginalAudit { .. } => "OriginalAudit".into(),
        C::RowUnit { .. } => "RowUnit".into(),
        C::MeritArithmetic { .. } => "MeritArithmetic".into(),
    }
}
fn nonlinear_reason(e: &NativeMnaNonlinearErrorV1) -> String {
    use NativeMnaNonlinearCauseV1 as C;
    match &e.cause {
        C::Limit { code, .. } => format!("{code:?}"),
        C::Ledger { error, .. } => format!("{:?}", error.code),
        C::Evaluation(e) => mna_reason(&e.error),
        C::Correction(e) => correction_reason(e),
        C::GmresPolicy { error, .. } => gmres_reason(error),
        C::WrongPermitContext => "WrongPermitContext".into(),
        C::Input { operand, .. } => format!("{operand:?}"),
        C::WrongEquation => "WrongEquation".into(),
        C::RowUnit { .. } => "RowUnit".into(),
        C::RowArithmetic { .. } => "RowArithmetic".into(),
        C::Invariant => "Invariant".into(),
    }
}
fn physical_reason(e: &NativeMnaPhysicalAuditErrorV1) -> String {
    use NativeMnaPhysicalAuditCauseV1 as C;
    match &e.cause {
        C::Input { code, .. } => format!("{code:?}"),
        C::Physics { code, .. } => format!("{code:?}"),
        C::Ledger { error } | C::Native { error, .. } => format!("{:?}", error.code),
        C::UnsupportedMode { .. } => "UnsupportedMode".into(),
        C::UnsupportedKind { .. } => "UnsupportedKind".into(),
        C::DiodeLaw { code } => format!("{code:?}"),
        C::VoltageSourceLaw { .. } => "VoltageSourceLaw".into(),
        C::Invariant => "Invariant".into(),
    }
}
fn acceptance_reason(e: &NativeMnaDrivenAcceptanceErrorV1) -> String {
    match e {
        NativeMnaDrivenAcceptanceErrorV1::Acceptance { error, .. } => {
            use NativeMnaInitialAcceptanceCauseV1 as C;
            match &error.cause {
                C::Input { code, .. } => format!("{code:?}"),
                C::Ledger { error } => format!("{:?}", error.code),
                C::Evaluation(e) => mna_reason(&e.error),
                C::Nonlinear(e) => nonlinear_reason(e),
                C::Physical(e) => physical_reason(e),
                C::WrongPermitContext => "WrongPermitContext".into(),
                C::Invariant => "Invariant".into(),
            }
        }
        NativeMnaDrivenAcceptanceErrorV1::Program { error } => drive_reason(error),
        NativeMnaDrivenAcceptanceErrorV1::Sample { error, .. } => match error {
            NativeMnaDrivePwlErrorV1::Drive(e) => drive_reason(e),
            NativeMnaDrivePwlErrorV1::WrongPermitContext => "WrongPermitContext".into(),
            NativeMnaDrivePwlErrorV1::Interpolation(e) => match &e.cause {
                NativeMnaDrivePwlCauseV1::Ledger { error } => format!("{:?}", error.code),
                NativeMnaDrivePwlCauseV1::Erasure { .. } => "Erasure".into(),
                NativeMnaDrivePwlCauseV1::AboveRange { .. } => "AboveRange".into(),
                NativeMnaDrivePwlCauseV1::Invariant => "Invariant".into(),
            },
        },
    }
}
fn schedule_fields(s: &mut String, e: &NativeMnaDrivenScheduleErrorV1) {
    let _ = write!(s, " reason={}", schedule_reason(e));
    if let Some(ordinal) = e.ordinal {
        let _ = write!(s, " ordinal={ordinal}");
    }
    if let Some(bits) = e.target_time_bits {
        let _ = write!(s, " target_time_bits={bits:016x}");
    }
}
fn diagnostic(e: &NativePhysicsRunErrorV1) -> String {
    diagnostic_native(
        e.stage,
        &e.cause,
        e.accepted_prefix,
        e.emitted_prefix,
        e.response_bytes,
    )
}
fn diagnostic_native(
    stage: NativePhysicsStageV1,
    cause: &NativePhysicsCauseV1,
    accepted: u64,
    emitted: u64,
    response: u64,
) -> String {
    use NativePhysicsCauseV1 as C;
    let name = match cause {
        C::InvalidOptions => "InvalidOptions",
        C::Ledger { .. } => "Ledger",
        C::FileIo { .. } => "FileIo",
        C::FileFormat { .. } => "FileFormat",
        C::TextSyntax { .. } => "TextSyntax",
        C::TextNumber { .. } => "TextNumber",
        C::TextUnit { .. } => "TextUnit",
        C::TextCount { .. } => "TextCount",

        C::Nonfinite { .. } => "Nonfinite",
        C::InputLimit { .. } => "InputLimit",
        C::Extent { .. } => "Extent",
        C::Observe { .. } => "Observe",
        C::ResponseLimit { .. } => "ResponseLimit",
        C::OutputIo => "OutputIo",
        C::OutputFormat => "OutputFormat",
        C::Source { .. } => "Source",
        C::Drive { .. } => "Drive",
        C::Schedule { .. } => "Schedule",
        C::Trajectory { .. } => "Trajectory",
        C::Invariant => "Invariant",
    };
    let mut s = format!(
        "native-physics stage={:?} cause={} accepted_prefix={} emitted_prefix={} response_bytes={}",
        stage, name, accepted, emitted, response
    );
    match cause {
        C::FileIo { offset }
        | C::FileFormat { offset }
        | C::TextSyntax { offset }
        | C::TextNumber { offset }
        | C::TextUnit { offset }
        | C::TextCount { offset } => {
            let _ = write!(s, " offset={offset}");
        }
        C::Nonfinite {
            index,
            bits,
            offset,
        } => {
            let _ = write!(s, " offset={offset} index={index} raw_bits={bits:016x}");
        }
        C::InputLimit { need, cap } | C::ResponseLimit { need, cap } => {
            let _ = write!(s, " need={need} cap={cap}");
        }
        C::Extent { expected, actual } => {
            let _ = write!(s, " expected={expected} actual={actual}");
        }
        C::Observe { index, unknowns } => {
            let _ = write!(s, " index={index} unknowns={unknowns}");
        }
        C::Ledger { error } => {
            let _ = write!(s, " reason={:?}", error.code);
        }
        C::Source { error } => {
            let _ = write!(s, " reason={}", mna_reason(error));
        }
        C::Drive { error } => {
            let _ = write!(s, " reason={}", drive_reason(error));
        }
        C::Schedule { error } => schedule_fields(&mut s, error),
        C::Trajectory { error } => match error {
            NativeMnaDrivenScheduledTrajectoryErrorV1::Schedule { error } => {
                schedule_fields(&mut s, error)
            }
            NativeMnaDrivenScheduledTrajectoryErrorV1::Initial { selection, error } => {
                let _ = write!(
                    s,
                    " reason={} ordinal={} target_time_bits={:016x}",
                    acceptance_reason(error),
                    selection.ordinal,
                    selection.target_time_bits
                );
            }
            NativeMnaDrivenScheduledTrajectoryErrorV1::Advance { selection, error } => {
                let reason = match error {
                    NativeMnaDrivenTrajectoryErrorV1::MissingHistory => "MissingHistory".into(),
                    NativeMnaDrivenTrajectoryErrorV1::Lower { error, .. } => {
                        acceptance_reason(error)
                    }
                };
                let _ = write!(
                    s,
                    " reason={} ordinal={} target_time_bits={:016x}",
                    reason, selection.ordinal, selection.target_time_bits
                );
            }
        },
        _ => {}
    }
    s
}
fn observation_diagnostic(e: &NativePhysicsObservationRunErrorV2) -> String {
    let p = e.progress;
    let mut s = match &e.cause {
        NativePhysicsObservationCauseV2::Native(cause) => diagnostic_native(
            e.stage,
            cause,
            p.accepted_prefix,
            p.emitted_prefix,
            p.response_bytes,
        ),
        NativePhysicsObservationCauseV2::ObserveRange {
            start,
            count,
            unknowns,
        } => format!(
            "native-physics stage={:?} cause=ObserveRange accepted_prefix={} emitted_prefix={} response_bytes={} start={start} count={count} unknowns={unknowns}",
            e.stage, p.accepted_prefix, p.emitted_prefix, p.response_bytes
        ),
    };
    s.push_str(" active_ordinal=");
    if let Some(ordinal) = p.active_ordinal {
        let _ = write!(s, "{ordinal}");
    } else {
        s.push_str("none");
    }
    let _ = write!(
        s,
        " state_begin_emitted={} observations_emitted={}",
        p.state_begin_emitted, p.observations_emitted
    );
    use NativePhysicsObservationFrameV2 as F;
    match e.frame {
        None => s.push_str(" frame=none"),
        Some(F::Header) => s.push_str(" frame=header"),
        Some(F::End) => s.push_str(" frame=end"),
        Some(F::StateBegin { ordinal }) => {
            let _ = write!(s, " frame=state_begin frame_ordinal={ordinal}");
        }
        Some(F::StateEnd { ordinal }) => {
            let _ = write!(s, " frame=state_end frame_ordinal={ordinal}");
        }
        Some(F::Observations {
            ordinal,
            start,
            count,
        }) => {
            let _ = write!(
                s,
                " frame=observations frame_ordinal={ordinal} frame_start={start} frame_count={count}"
            );
        }
    }
    s
}

fn optional_stderr<T: std::fmt::Display>(s: &mut String, value: Option<T>) {
    if let Some(value) = value {
        let _ = write!(s, "{value}");
    } else {
        s.push_str("none");
    }
}
fn refined_observation_diagnostic(e: &NativePhysicsRefinedObservationRunErrorV3) -> String {
    use NativeMnaDrivenScheduledPhysicalRefinementErrorV1 as SE;
    use NativeMnaDrivenTrajectoryPhysicalRefinementErrorV1 as TE;
    use NativeMnaPhysicalRefinementCauseV1 as RC;
    use NativePhysicsRefinedObservationCauseV3 as C;
    let p = e.progress;
    let mut s = match &e.cause {
        C::Native(cause) => diagnostic_native(
            e.stage,
            cause,
            p.accepted_prefix,
            p.emitted_prefix,
            p.response_bytes,
        ),
        C::ObserveRange {
            start,
            count,
            unknowns,
        } => format!(
            "native-physics stage={:?} cause=ObserveRange accepted_prefix={} emitted_prefix={} response_bytes={} start={start} count={count} unknowns={unknowns}",
            e.stage, p.accepted_prefix, p.emitted_prefix, p.response_bytes
        ),
        C::RefinedTrajectory { error } => {
            let mut s = format!(
                "native-physics stage={:?} cause=RefinedTrajectory accepted_prefix={} emitted_prefix={} response_bytes={}",
                e.stage, p.accepted_prefix, p.emitted_prefix, p.response_bytes
            );
            match error {
                SE::Schedule { error } => schedule_fields(&mut s, error),
                SE::Advance { selection, error } => {
                    let reason = match error {
                        TE::MissingHistory => "MissingHistory".into(),
                        TE::Prework { error, .. } => acceptance_reason(error),
                        TE::Lower { error, .. } => match &error.cause {
                            RC::Lower { error } => acceptance_reason(error),
                            RC::Eligibility { error, .. } => format!("{:?}", error.code),
                        },
                    };
                    let _ = write!(
                        s,
                        " reason={} ordinal={} target_time_bits={:016x}",
                        reason, selection.ordinal, selection.target_time_bits
                    );
                    if let TE::Lower { error, .. } = error {
                        let cause = match &error.cause {
                            RC::Lower { .. } => "Lower",
                            RC::Eligibility { .. } => "Eligibility",
                        };
                        let _ = write!(
                            s,
                            " refinement_refusal={:?} refinement_cause={cause}",
                            error.refusal
                        );
                        if let Some(ev) = &error.refinement {
                            let w = &ev.witness;
                            let _ = write!(
                                s,
                                " witness_record={} witness_branch_row={} witness_signed_lower_bits={:016x} witness_signed_upper_bits={:016x} witness_defect_upper_bits={:016x} witness_local_scale_bits={:016x} witness_threshold_bits={:016x} first_audit_stage={:?} first_audit_authorized={} eligibility_authorized=",
                                w.record,
                                w.branch_row,
                                w.signed_lower_bits,
                                w.signed_upper_bits,
                                w.defect_upper_bits,
                                w.local_scale_bits,
                                w.threshold_bits,
                                ev.first_audit.stage,
                                ev.first_audit.work.authorized
                            );
                            optional_stderr(&mut s, ev.eligibility_work.map(|w| w.authorized));
                            let _ = write!(
                                s,
                                " repair_direction_issued={} decision_within=",
                                ev.repair_direction_issued
                            );
                            optional_stderr(&mut s, ev.decision_within);
                            s.push_str(" decision_strict_descent=");
                            optional_stderr(&mut s, ev.decision_strict_descent);
                        }
                        if let RC::Eligibility { work, .. } = &error.cause {
                            let _ = write!(
                                s,
                                " eligibility_failure_authorized={} eligibility_failure_prepaid={}",
                                work.authorized, work.prepaid
                            );
                        }
                    }
                }
            }
            s
        }
    };
    s.push_str(" active_ordinal=");
    optional_stderr(&mut s, p.active_ordinal);
    let _ = write!(
        s,
        " state_begin_emitted={} observations_emitted={} repair_expected={} repair_emitted={}",
        p.state_begin_emitted, p.observations_emitted, p.repair_expected, p.repair_emitted
    );
    use NativePhysicsRefinedObservationFrameV3 as F;
    match e.frame {
        None => s.push_str(" frame=none"),
        Some(F::Header) => s.push_str(" frame=header"),
        Some(F::End) => s.push_str(" frame=end"),
        Some(F::StateBegin { ordinal }) => {
            let _ = write!(s, " frame=state_begin frame_ordinal={ordinal}");
        }
        Some(F::PhysicalRefinement { ordinal }) => {
            let _ = write!(s, " frame=physical_refinement frame_ordinal={ordinal}");
        }
        Some(F::StateEnd { ordinal }) => {
            let _ = write!(s, " frame=state_end frame_ordinal={ordinal}");
        }
        Some(F::Observations {
            ordinal,
            start,
            count,
        }) => {
            let _ = write!(
                s,
                " frame=observations frame_ordinal={ordinal} frame_start={start} frame_count={count}"
            );
        }
    }
    s
}
#[derive(Clone, Copy)]
enum Mode {
    Native,
    StrictSeries,
    RefinedSeries,
}
impl Mode {
    fn is_series(self) -> bool {
        !matches!(self, Self::Native)
    }
    fn prefix(self) -> &'static str {
        match self {
            Self::Native => "native-physics",
            Self::StrictSeries => "native-physics-series",
            Self::RefinedSeries => "native-physics-refined-series",
        }
    }
}
#[derive(Clone, Copy)]
enum ParsedOptions {
    Single(NativePhysicsOptionsV1, bool),
    Observation(NativePhysicsObservationOptionsV2, bool),
    RefinedObservation(NativePhysicsObservationOptionsV2, bool),
    Series(
        NativePhysicsObservationOptionsV2,
        NativePhysicsSeriesOptionsV1,
    ),
    RefinedSeries(
        NativePhysicsObservationOptionsV2,
        NativePhysicsSeriesOptionsV1,
    ),
}
fn parse(args: &[OsString], mode: Mode) -> Option<(ParsedOptions, bool)> {
    let series_mode = mode.is_series();
    if args.is_empty() {
        return None;
    }
    let (start, text) = if args.get(1).is_some_and(|s| s == "--format") {
        (
            3,
            match args.get(2)?.to_str()? {
                "binary" => false,
                "text" => true,
                _ => return None,
            },
        )
    } else {
        (1, false)
    };
    let numeric = |v: &str| -> Option<u128> {
        if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        v.parse().ok()
    };
    let mut values = [None; 9];
    let mut series_values = [None; 3];
    let mut selection = None;
    let mut single = None;
    let mut physical_refinement = false;
    let mut projected_defect = false;
    let mut original_defect = false;
    let mut i = start;
    while i < args.len() {
        let flag = args[i].to_str()?;
        i += 1;
        if flag == "--projected-defect" {
            if series_mode || projected_defect || original_defect {
                return None;
            }
            projected_defect = true;
            continue;
        }
        if flag == "--original-defect" {
            if series_mode || original_defect || projected_defect {
                return None;
            }
            original_defect = true;
            continue;
        }
        if flag == "--physical-refinement" {
            if series_mode || physical_refinement {
                return None;
            }
            physical_refinement = true;
            continue;
        }
        if matches!(
            flag,
            "--series-index" | "--series-input-bytes" | "--series-output-bytes"
        ) {
            if !series_mode {
                return None;
            }
            let k = match flag {
                "--series-index" => 0,
                "--series-input-bytes" => 1,
                _ => 2,
            };
            if series_values[k].is_some() {
                return None;
            }
            series_values[k] = Some(u64::try_from(numeric(args.get(i)?.to_str()?)?).ok()?);
            i += 1;
            continue;
        }
        if matches!(flag, "--observe" | "--observe-range" | "--observe-all") {
            if single.is_some() || selection.is_some() {
                return None;
            }
            match flag {
                "--observe" => {
                    if series_mode {
                        return None;
                    }
                    single = Some(u64::try_from(numeric(args.get(i)?.to_str()?)?).ok()?);
                    i += 1;
                }
                "--observe-range" => {
                    let (a, b) = args.get(i)?.to_str()?.split_once(':')?;
                    let start = u64::try_from(numeric(a)?).ok()?;
                    let count = u64::try_from(numeric(b)?).ok()?;
                    if count == 0 {
                        return None;
                    }
                    selection = Some(NativePhysicsObservationSelectionV2::Range { start, count });
                    i += 1;
                }
                _ => selection = Some(NativePhysicsObservationSelectionV2::All),
            }
            continue;
        }
        let k = match flag {
            "--resident-bytes" => 0,
            "--work-credits" => 1,
            "--payload-bytes" => 2,
            "--metadata-bytes" => 3,
            "--owner-slots" => 4,
            "--pin-slots" => 5,
            "--reservation-slots" => 6,
            "--input-bytes" => 7,
            "--response-bytes" => 8,
            _ => return None,
        };
        if values[k].is_some() {
            return None;
        }
        values[k] = Some(numeric(args.get(i)?.to_str()?)?);
        i += 1;
    }
    let u64v = |i: usize| u64::try_from(values[i]?).ok();
    let u32v = |i: usize| u32::try_from(values[i]?).ok();
    let limits = ResourceLimitsV1 {
        resident_bytes: u64v(0)?,
        work_credits: values[1]?,
        payload_bytes: u64v(2)?,
        disk_bytes: 0,
        workers: 1,
    };
    let slots = LedgerSlotsV1 {
        jobs: 1,
        owners: u32v(4)?,
        reservations: u32v(6)?,
        pins: u32v(5)?,
        metadata_bytes: u64v(3)?,
    };
    let input_bytes = u64v(7)?;
    let response_bytes = u64v(8)?;
    let options = if let Some(observe) = single {
        if physical_refinement || projected_defect {
            return None;
        }
        ParsedOptions::Single(
            NativePhysicsOptionsV1 {
                limits,
                slots,
                input_bytes,
                response_bytes,
                observe,
            },
            original_defect,
        )
    } else {
        let native = NativePhysicsObservationOptionsV2 {
            limits,
            slots,
            input_bytes,
            response_bytes,
            selection: selection?,
        };
        if series_mode {
            let series = NativePhysicsSeriesOptionsV1 {
                index: series_values[0]?,
                input_bytes: series_values[1]?,
                output_bytes: series_values[2]?,
            };
            if series.input_bytes == 0 || series.output_bytes == 0 {
                return None;
            }
            if matches!(mode, Mode::RefinedSeries) {
                ParsedOptions::RefinedSeries(native, series)
            } else {
                ParsedOptions::Series(native, series)
            }
        } else if physical_refinement {
            ParsedOptions::RefinedObservation(native, original_defect)
        } else {
            ParsedOptions::Observation(native, original_defect)
        }
    };
    Some((options, text))
}
pub(crate) fn execute(args: &[OsString]) -> u8 {
    execute_mode(args, Mode::Native)
}
pub(crate) fn execute_series(args: &[OsString]) -> u8 {
    execute_mode(args, Mode::StrictSeries)
}
pub(crate) fn execute_refined_series(args: &[OsString]) -> u8 {
    execute_mode(args, Mode::RefinedSeries)
}
fn execute_mode(args: &[OsString], mode: Mode) -> u8 {
    let series_mode = mode.is_series();
    let prefix = mode.prefix();
    let Some((options, text)) = parse(args, mode) else {
        if series_mode {
            eprintln!(
                "{prefix} cause=InvalidOptions offset=0 received_bytes=0 committed_bytes=0 complete_prefix=0 projected_bytes=0 producer=none"
            );
            return 2;
        }
        eprintln!(
            "native-physics stage=Options cause=InvalidOptions accepted_prefix=0 emitted_prefix=0 response_bytes=0"
        );
        return 2;
    };
    // The shared native acceptance chain has substantial by-value debug
    // diagnostics. Request a bounded OS host stack for this one synchronous
    // CLI compute worker, independently of the numerical resource ledger.
    // Direct library calls still execute on the embedding caller's stack.
    const CLI_STACK_BYTES: usize = 8 * 1024 * 1024;
    std::thread::scope(|scope| {
        let worker = std::thread::Builder::new()
            .stack_size(CLI_STACK_BYTES)
            .spawn_scoped(scope, || execute_native(Path::new(&args[0]), options, text));
        match worker {
            Err(_) => {
                if series_mode {
                    eprintln!(
                        "{prefix} stage=HostWorker cause=WorkerSpawn accepted_prefix=0 emitted_prefix=0 response_bytes=0"
                    );
                } else {
                    eprintln!(
                        "native-physics stage=HostWorker cause=WorkerSpawn accepted_prefix=0 emitted_prefix=0 response_bytes=0"
                    );
                }
                2
            }
            Ok(worker) => match worker.join() {
                Ok(code) => code,
                Err(_) => {
                    if series_mode {
                        eprintln!("{prefix} stage=HostWorker cause=WorkerPanic");
                    } else {
                        eprintln!("native-physics stage=HostWorker cause=WorkerPanic");
                    }
                    2
                }
            },
        }
    })
}
// Actual native and consumer failures remain separate; the shared
// status projection never substitutes a synthetic producer receipt.
macro_rules! series_exit {
    ($result:ident, $receipt:expr, $prefix:literal, $diagnostic:ident) => {{
        if let Some(Err(error)) = &$result.native {
            eprintln!("{}", $diagnostic(error));
        }
        let r = $receipt;
        if let Some(error) = $result.error {
            let producer = match $result.native.as_ref() {
                None => "none",
                Some(Ok(_)) => "ok",
                Some(Err(_)) => "error",
            };
            eprintln!(concat!($prefix," cause={:?} offset={} received_bytes={} committed_bytes={} complete_prefix={} projected_bytes={} producer={}"),
                error.code,error.offset,r.received_bytes,r.decoded.frame_bytes,r.projected_complete_prefix,r.projected_bytes,producer);
        }
        if matches!($result.native,Some(Ok(_))) && $result.error.is_none() && r.end_emitted { 0 } else { 2 }
    }};
}

fn execute_native(path: &Path, options: ParsedOptions, text: bool) -> u8 {
    let cancel = AtomicBool::new(false);
    let stdout = std::io::stdout();
    let mut writer = stdout.lock();
    match options {
        ParsedOptions::Single(options, original) => {
            let result = if original {
                if text {
                    run_native_physics_text_original_v1(path, options, &mut writer, &cancel)
                } else {
                    run_native_physics_original_v1(path, options, &mut writer, &cancel)
                }
            } else if text {
                run_native_physics_text_v1(path, options, &mut writer, &cancel)
            } else {
                run_native_physics_v1(path, options, &mut writer, &cancel)
            };
            match result {
                Ok(_) => 0,
                Err(error) => {
                    eprintln!("{}", diagnostic(&error));
                    2
                }
            }
        }
        ParsedOptions::Observation(options, original) => {
            let result = if original {
                if text {
                    run_native_physics_text_original_observation_v2(
                        path,
                        options,
                        &mut writer,
                        &cancel,
                    )
                } else {
                    run_native_physics_original_observation_v2(path, options, &mut writer, &cancel)
                }
            } else if text {
                run_native_physics_text_observation_v2(path, options, &mut writer, &cancel)
            } else {
                run_native_physics_observation_v2(path, options, &mut writer, &cancel)
            };
            match result {
                Ok(_) => 0,
                Err(error) => {
                    eprintln!("{}", observation_diagnostic(&error));
                    2
                }
            }
        }
        ParsedOptions::RefinedObservation(options, original) => {
            let result = if original {
                if text {
                    run_native_physics_text_original_refined_observation_v3(
                        path,
                        options,
                        &mut writer,
                        &cancel,
                    )
                } else {
                    run_native_physics_original_refined_observation_v3(
                        path,
                        options,
                        &mut writer,
                        &cancel,
                    )
                }
            } else if text {
                run_native_physics_text_refined_observation_v3(path, options, &mut writer, &cancel)
            } else {
                run_native_physics_refined_observation_v3(path, options, &mut writer, &cancel)
            };
            match result {
                Ok(_) => 0,
                Err(error) => {
                    eprintln!("{}", refined_observation_diagnostic(&error));
                    2
                }
            }
        }
        ParsedOptions::Series(native, series) => {
            let result = if text {
                run_native_physics_text_series_v1(path, native, series, &mut writer, &cancel)
            } else {
                run_native_physics_series_v1(path, native, series, &mut writer, &cancel)
            };
            series_exit!(
                result,
                result.receipt,
                "native-physics-series",
                observation_diagnostic
            )
        }
        ParsedOptions::RefinedSeries(native, series) => {
            let result = if text {
                run_native_physics_text_refined_series_v2(
                    path,
                    native,
                    series,
                    &mut writer,
                    &cancel,
                )
            } else {
                run_native_physics_refined_series_v2(path, native, series, &mut writer, &cancel)
            };
            series_exit!(
                result,
                result.receipt.series,
                "native-physics-refined-series",
                refined_observation_diagnostic
            )
        }
    }
}
