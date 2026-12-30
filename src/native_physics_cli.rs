//! Thin explicit command adapter; no legacy physical dispatch.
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
    use NativePhysicsCauseV1 as C;
    let name = match e.cause {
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
        e.stage, name, e.accepted_prefix, e.emitted_prefix, e.response_bytes
    );
    match &e.cause {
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
fn parse(args: &[OsString]) -> Option<(NativePhysicsOptionsV1, bool)> {
    let (start, text) = match args.len() {
        21 => (1, false),
        23 if args[1] == "--format" => (
            3,
            match args[2].to_str()? {
                "binary" => false,
                "text" => true,
                _ => return None,
            },
        ),
        _ => return None,
    };
    let mut values = [None; 10];
    for pair in args[start..].as_chunks::<2>().0 {
        let i = match pair[0].to_str()? {
            "--observe" => 0,
            "--resident-bytes" => 1,
            "--work-credits" => 2,
            "--payload-bytes" => 3,
            "--metadata-bytes" => 4,
            "--owner-slots" => 5,
            "--pin-slots" => 6,
            "--reservation-slots" => 7,
            "--input-bytes" => 8,
            "--response-bytes" => 9,
            _ => return None,
        };
        if values[i].is_some() {
            return None;
        }
        let v = pair[1].to_str()?;
        if v.is_empty() || !v.bytes().all(|x| x.is_ascii_digit()) {
            return None;
        }
        values[i] = Some(v.parse::<u128>().ok()?);
    }
    let u64v = |i: usize| u64::try_from(values[i]?).ok();
    let u32v = |i: usize| u32::try_from(values[i]?).ok();
    Some((
        NativePhysicsOptionsV1 {
            limits: ResourceLimitsV1 {
                resident_bytes: u64v(1)?,
                work_credits: values[2]?,
                payload_bytes: u64v(3)?,
                disk_bytes: 0,
                workers: 1,
            },
            slots: LedgerSlotsV1 {
                jobs: 1,
                owners: u32v(5)?,
                reservations: u32v(7)?,
                pins: u32v(6)?,
                metadata_bytes: u64v(4)?,
            },
            observe: u64v(0)?,
            input_bytes: u64v(8)?,
            response_bytes: u64v(9)?,
        },
        text,
    ))
}
pub(crate) fn execute(args: &[OsString]) -> u8 {
    let Some((options, text)) = parse(args) else {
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
                eprintln!(
                    "native-physics stage=HostWorker cause=WorkerSpawn accepted_prefix=0 emitted_prefix=0 response_bytes=0"
                );
                2
            }
            Ok(worker) => match worker.join() {
                Ok(code) => code,
                Err(_) => {
                    eprintln!("native-physics stage=HostWorker cause=WorkerPanic");
                    2
                }
            },
        }
    })
}
fn execute_native(path: &Path, options: NativePhysicsOptionsV1, text: bool) -> u8 {
    let cancel = AtomicBool::new(false);
    let stdout = std::io::stdout();
    let mut writer = stdout.lock();
    let result = if text {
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
