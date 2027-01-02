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

fn adaptive_pwl_reason(error: &NativeMnaDrivePwlErrorV1) -> String {
    match error {
        NativeMnaDrivePwlErrorV1::Drive(e) => drive_reason(e),
        NativeMnaDrivePwlErrorV1::WrongPermitContext => "WrongPermitContext".into(),
        NativeMnaDrivePwlErrorV1::Interpolation(e) => match &e.cause {
            NativeMnaDrivePwlCauseV1::Ledger { error } => format!("{:?}", error.code),
            NativeMnaDrivePwlCauseV1::Erasure { .. } => "Erasure".into(),
            NativeMnaDrivePwlCauseV1::AboveRange { .. } => "AboveRange".into(),
            NativeMnaDrivePwlCauseV1::Invariant => "Invariant".into(),
        },
    }
}
fn adaptive_controller_fields(s: &mut String, e: &NativeMnaAdaptiveBeControllerErrorV1) {
    use NativeMnaAdaptiveBeCauseV1 as T;
    use NativeMnaAdaptiveBeControllerCauseV1 as C;
    match &e.cause {
        C::Input { code, raw_bits } => {
            let _ = write!(s, " reason={code:?} controller_stage={:?}", e.stage);
            if let Some(bits) = raw_bits {
                let _ = write!(s, " raw_bits={bits:016x}");
            }
        }
        C::Ledger { error } => {
            let _ = write!(s, " reason={:?} controller_stage={:?}", error.code, e.stage);
        }
        C::Drive { error } => {
            let _ = write!(
                s,
                " reason={} controller_stage={:?}",
                adaptive_pwl_reason(error),
                e.stage
            );
            if let NativeMnaDrivePwlErrorV1::Drive(error) = error {
                let _ = write!(s, " drive_stage={:?}", error.stage);
                if let NativeMnaDriveCauseV1::Input {
                    index, raw_word, ..
                } = &error.cause
                {
                    if let Some(i) = index {
                        let _ = write!(s, " index={i}");
                    }
                    if let Some(bits) = raw_word {
                        let _ = write!(s, " raw_bits={bits:016x}");
                    }
                }
            }
        }
        C::Trial { error } => {
            let reason = match &error.cause {
                T::Input { code, .. } => format!("{code:?}"),
                T::Ledger { error } => format!("{:?}", error.code),
                T::Lower { error } => acceptance_reason(error),
            };
            let _ = write!(
                s,
                " reason={reason} controller_stage={:?} trial_stage={:?}",
                e.stage, error.stage
            );
            if let T::Input {
                index, raw_bits, ..
            } = &error.cause
            {
                if let Some(i) = index {
                    let _ = write!(s, " index={i}");
                }
                if let Some(bits) = raw_bits {
                    let _ = write!(s, " raw_bits={bits:016x}");
                }
            }
        }
    }
}
fn adaptive_host_diagnostic(e: &NativePhysicsAdaptiveObservationRunErrorV1) -> String {
    use NativePhysicsAdaptiveObservationCauseV1 as C;
    let p = e.progress;
    let name = match &e.cause {
        C::ObserveRange { .. } => "ObserveRange",
        C::Ledger { .. } => "Ledger",
        C::Initial { .. } => "Initial",
        C::Controller { .. } => "Controller",
        C::ResponseLimit { .. } => "ResponseLimit",
        C::OutputIo => "OutputIo",
        C::OutputFormat => "OutputFormat",
        C::Invariant => "Invariant",
    };
    let c = p.controller_counters;
    let mut s = format!(
        "native-physics-adaptive stage={:?} cause={name} accepted_prefix={} emitted_prefix={} response_bytes={} flushed_bytes={} completed_rounds={} emitted_rounds={} issued={} completed={} accepted={} rejected={} consecutive_rejections={} status={:?}",
        e.stage,
        p.accepted_prefix,
        p.emitted_prefix,
        p.response_bytes,
        p.flushed_bytes,
        p.completed_rounds,
        p.emitted_rounds,
        c.issued,
        c.completed,
        c.accepted,
        c.rejected,
        c.consecutive_rejections,
        p.status
    );
    match &e.cause {
        C::ObserveRange {
            start,
            count,
            unknowns,
        } => {
            let _ = write!(s, " start={start} count={count} unknowns={unknowns}");
        }
        C::Ledger { error } => {
            let _ = write!(s, " reason={:?}", error.code);
        }
        C::Initial { error } => {
            let _ = write!(s, " reason={}", acceptance_reason(error));
        }
        C::Controller { error } => adaptive_controller_fields(&mut s, error),
        C::ResponseLimit { need, cap } => {
            let _ = write!(s, " need={need} cap={cap}");
        }
        _ => {}
    }
    s.push_str(" active_round=");
    optional_stderr(&mut s, p.active_round);
    let _ = write!(
        s,
        " round_begin_emitted={} trial_steps_emitted={} active_ordinal=",
        p.round_begin_emitted, p.trial_steps_emitted
    );
    optional_stderr(&mut s, p.active_ordinal);
    let _ = write!(
        s,
        " state_begin_emitted={} observations_emitted={}",
        p.state_begin_emitted, p.observations_emitted
    );
    adaptive_frame_fields(&mut s, e.frame);
    s
}
fn adaptive_frame_fields(s: &mut String, frame: Option<NativePhysicsAdaptiveObservationFrameV1>) {
    use NativePhysicsAdaptiveObservationFrameV1 as F;
    match frame {
        None => s.push_str(" frame=none"),
        Some(F::Header) => s.push_str(" frame=header"),
        Some(F::RoundBegin { round }) => {
            let _ = write!(s, " frame=round_begin frame_round={round}");
        }
        Some(F::TrialStep { round, step }) => {
            let _ = write!(s, " frame=trial_step frame_round={round} frame_step={step}");
        }
        Some(F::RoundEnd { round }) => {
            let _ = write!(s, " frame=round_end frame_round={round}");
        }
        Some(F::StateBegin { ordinal }) => {
            let _ = write!(s, " frame=state_begin frame_ordinal={ordinal}");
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
        Some(F::StateEnd { ordinal }) => {
            let _ = write!(s, " frame=state_end frame_ordinal={ordinal}");
        }
        Some(F::End) => s.push_str(" frame=end"),
    }
}
fn adaptive_file_diagnostic(error: &NativePhysicsAdaptiveFileRunErrorV1) -> String {
    match error {
        NativePhysicsAdaptiveFileRunErrorV1::Ingress { stage, cause, .. } => diagnostic_native(
            *stage, cause, 0, 0, 0,
        )
        .replacen("native-physics", "native-physics-adaptive", 1),
        NativePhysicsAdaptiveFileRunErrorV1::Host { error } => adaptive_host_diagnostic(error),
    }
}
fn finite_decimal(raw: &str) -> Option<f64> {
    let b = raw.as_bytes();
    let mut i = usize::from(b.first().is_some_and(|x| matches!(x, b'+' | b'-')));
    let mut any = false;
    let mut dot = false;
    let mut nonzero = false;
    while let Some(&c) = b.get(i) {
        if c.is_ascii_digit() {
            any = true;
            nonzero |= c != b'0';
        } else if c == b'.' && !dot {
            dot = true;
        } else {
            break;
        }
        i += 1;
    }
    if !any {
        return None;
    }
    if b.get(i).is_some_and(|c| matches!(c, b'e' | b'E')) {
        i += 1;
        if b.get(i).is_some_and(|c| matches!(c, b'+' | b'-')) {
            i += 1;
        }
        let first = i;
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        if i == first {
            return None;
        }
    }
    if i != b.len() {
        return None;
    }
    let value = raw.parse::<f64>().ok()?;
    (value.is_finite() && (!nonzero || value != 0.)).then_some(value)
}

#[derive(Clone, Copy)]
enum Mode {
    Native,
    Adaptive,
    GeneralAdaptive,
    EventPlan,
    TimedPlan,
    OpenTimedPlan,
    GeneralTimedPlan,
    StrictSeries,
    RefinedSeries,
}
impl Mode {
    fn is_series(self) -> bool {
        matches!(self, Self::StrictSeries | Self::RefinedSeries)
    }
    fn prefix(self) -> &'static str {
        match self {
            Self::Native => "native-physics",
            Self::Adaptive => "native-physics-adaptive",
            Self::GeneralAdaptive => "native-physics-general-adaptive",
            Self::EventPlan => "native-physics-event-plan",
            Self::TimedPlan => "native-physics-timed-plan",
            Self::OpenTimedPlan => "native-physics-open-timed-plan",
            Self::GeneralTimedPlan => "native-physics-general-timed-plan",
            Self::StrictSeries => "native-physics-series",
            Self::RefinedSeries => "native-physics-refined-series",
        }
    }
}
#[derive(Clone, Copy)]
enum ParsedOptions {
    Adaptive(NativePhysicsAdaptiveFileOptionsV1),
    GeneralAdaptive(NativePhysicsTextGeneralAdaptiveFileOptionsV1),
    EventPlan(NativePhysicsTextEventPlanObservationOptionsV1),
    TimedPlan(NativePhysicsTextTimedPlanObservationOptionsV1),
    OpenTimedPlan(NativePhysicsTextTimedPlanObservationOptionsV1),
    GeneralTimedPlan(NativePhysicsTextGeneralTimedPlanObservationOptionsV1),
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
    let adaptive_mode = matches!(mode, Mode::Adaptive | Mode::GeneralAdaptive);
    let general_mode = matches!(mode, Mode::GeneralTimedPlan | Mode::GeneralAdaptive);
    let event_mode = matches!(
        mode,
        Mode::EventPlan | Mode::TimedPlan | Mode::OpenTimedPlan | Mode::GeneralTimedPlan
    );
    if args.is_empty() {
        return None;
    }
    let (start, text) = if args.get(1).is_some_and(|s| s == "--format") {
        if event_mode || matches!(mode, Mode::GeneralAdaptive) {
            return None;
        }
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
    let mut adaptive_floats = [None; 8];
    let mut adaptive_counts = [None; 2];
    let mut correction_profile = None;
    let mut correction_scaling = None;
    let mut correction_fill = None;
    let mut solve_audit = None;
    let mut solve_tolerance = None;
    let mut terminal_scaling = None;
    let mut terminal_fill = None;
    let scale = |s| match s {
        "none" => Some(NativeCscLuScalingV1::None),
        "exact-power-of-two-rows" => Some(NativeCscLuScalingV1::ExactPowerOfTwoRows),
        _ => None,
    };
    let mut selection = None;
    let mut single = None;
    let mut physical_refinement = false;
    let mut projected_defect = false;
    let mut original_defect = false;
    let mut i = start;
    while i < args.len() {
        let flag = args[i].to_str()?;
        i += 1;
        match flag {
            "--correction-profile" => {
                if !general_mode || correction_profile.is_some() {
                    return None;
                }
                correction_profile = Some(match args.get(i)?.to_str()? {
                    "ordinary-f64" => NativeCscLuProfileV1::OrdinaryF64,
                    "certified-pivots" => NativeCscLuProfileV1::CertifiedPivots,
                    _ => return None,
                });
            }
            "--correction-scaling" => {
                if !general_mode || correction_scaling.is_some() {
                    return None;
                }
                correction_scaling = Some(scale(args.get(i)?.to_str()?)?);
            }
            "--correction-fill-slots" => {
                if !general_mode || correction_fill.is_some() {
                    return None;
                }
                correction_fill = Some(u64::try_from(numeric(args.get(i)?.to_str()?)?).ok()?);
            }
            "--solve-audit" => {
                if !general_mode || solve_audit.is_some() {
                    return None;
                }
                solve_audit = Some(match args.get(i)?.to_str()? {
                    "rounded-componentwise" => NativeCscLuAuditV1::RoundedComponentwise,
                    "exact-componentwise" => NativeCscLuAuditV1::ExactComponentwise,
                    _ => return None,
                });
            }
            "--solve-relative-tolerance" => {
                if !general_mode || solve_tolerance.is_some() {
                    return None;
                }
                let t = finite_decimal(args.get(i)?.to_str()?)?;
                if !(0.0..=1.0).contains(&t) {
                    return None;
                }
                solve_tolerance = Some(t.to_bits());
            }
            "--terminal-scaling" => {
                if !general_mode || terminal_scaling.is_some() {
                    return None;
                }
                terminal_scaling = Some(scale(args.get(i)?.to_str()?)?);
            }
            "--terminal-fill-slots" => {
                if !general_mode || terminal_fill.is_some() {
                    return None;
                }
                terminal_fill = Some(u64::try_from(numeric(args.get(i)?.to_str()?)?).ok()?);
            }
            _ => {}
        }
        if matches!(
            flag,
            "--correction-profile"
                | "--correction-scaling"
                | "--correction-fill-slots"
                | "--solve-audit"
                | "--solve-relative-tolerance"
                | "--terminal-scaling"
                | "--terminal-fill-slots"
        ) {
            i += 1;
            continue;
        }
        let adaptive_float = match flag {
            "--initial-time" => Some(0),
            "--end-time" => Some(1),
            "--minimum-h" => Some(2),
            "--initial-h" => Some(3),
            "--maximum-h" => Some(4),
            "--absolute-v" => Some(5),
            "--absolute-a" => Some(6),
            "--relative" => Some(7),
            _ => None,
        };
        if let Some(k) = adaptive_float {
            if !adaptive_mode || adaptive_floats[k].is_some() {
                return None;
            }
            adaptive_floats[k] = Some(finite_decimal(args.get(i)?.to_str()?)?);
            i += 1;
            continue;
        }
        let adaptive_count = match flag {
            "--max-total-attempts" => Some(0),
            "--max-consecutive-rejections" => Some(1),
            _ => None,
        };
        if let Some(k) = adaptive_count {
            if !adaptive_mode || adaptive_counts[k].is_some() {
                return None;
            }
            adaptive_counts[k] = Some(u64::try_from(numeric(args.get(i)?.to_str()?)?).ok()?);
            i += 1;
            continue;
        }
        if flag == "--projected-defect" {
            if series_mode || adaptive_mode || event_mode || projected_defect || original_defect {
                return None;
            }
            projected_defect = true;
            continue;
        }
        if flag == "--original-defect" {
            if series_mode || adaptive_mode || event_mode || original_defect || projected_defect {
                return None;
            }
            original_defect = true;
            continue;
        }
        if flag == "--physical-refinement" {
            if series_mode || adaptive_mode || event_mode || physical_refinement {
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
                    if series_mode || adaptive_mode || event_mode {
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
    let linear_policy = || {
        Some(NativeMnaGeneralLinearPolicyV1 {
            correction: NativeCscLuPolicyV1 {
                backend: NativeCscLuBackendV1::NativeRowPivotV1,
                profile: correction_profile?,
                scaling: correction_scaling?,
                fill_slots: correction_fill?,
            },
            solve: NativeCscLuSolvePolicyV1 {
                audit: solve_audit?,
                relative_tolerance_bits: solve_tolerance?,
            },
            terminal: NativeCscLuPolicyV1 {
                backend: NativeCscLuBackendV1::NativeRowPivotV1,
                profile: NativeCscLuProfileV1::CertifiedPivots,
                scaling: terminal_scaling?,
                fill_slots: terminal_fill?,
            },
        })
    };
    if matches!(
        mode,
        Mode::TimedPlan | Mode::OpenTimedPlan | Mode::GeneralTimedPlan
    ) {
        let timed = NativePhysicsTextTimedPlanObservationOptionsV1 {
            limits,
            slots,
            input_bytes,
            response_bytes,
            selection: selection?,
        };
        return Some((
            if general_mode {
                ParsedOptions::GeneralTimedPlan(
                    NativePhysicsTextGeneralTimedPlanObservationOptionsV1 {
                        observation: timed,
                        linear: linear_policy()?,
                    },
                )
            } else if matches!(mode, Mode::OpenTimedPlan) {
                ParsedOptions::OpenTimedPlan(timed)
            } else {
                ParsedOptions::TimedPlan(timed)
            },
            false,
        ));
    }
    if event_mode {
        return Some((
            ParsedOptions::EventPlan(NativePhysicsTextEventPlanObservationOptionsV1 {
                limits,
                slots,
                input_bytes,
                response_bytes,
                selection: selection?,
            }),
            false,
        ));
    }
    if adaptive_mode {
        let file = NativePhysicsAdaptiveFileOptionsV1 {
            limits,
            slots,
            input_bytes,
            response_bytes,
            selection: selection?,
            initial_time: adaptive_floats[0]?,
            policy: NativePhysicsAdaptiveFilePolicyV1 {
                end_time: adaptive_floats[1]?,
                minimum_h: adaptive_floats[2]?,
                initial_h: adaptive_floats[3]?,
                maximum_h: adaptive_floats[4]?,
                tolerance: NativeMnaAdaptiveBeToleranceV1 {
                    absolute_v: adaptive_floats[5]?,
                    absolute_a: adaptive_floats[6]?,
                    relative: adaptive_floats[7]?,
                },
                max_total_attempts: adaptive_counts[0]?,
                max_consecutive_rejections: adaptive_counts[1]?,
            },
        };
        return Some((
            if matches!(mode, Mode::GeneralAdaptive) {
                ParsedOptions::GeneralAdaptive(NativePhysicsTextGeneralAdaptiveFileOptionsV1 {
                    file,
                    linear: linear_policy()?,
                })
            } else {
                ParsedOptions::Adaptive(file)
            },
            text,
        ));
    }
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
pub(crate) fn execute_event_plan(args: &[OsString]) -> u8 {
    execute_mode(args, Mode::EventPlan)
}
pub(crate) fn execute_general_timed_plan(args: &[OsString]) -> u8 {
    execute_mode(args, Mode::GeneralTimedPlan)
}
pub(crate) fn execute_open_timed_plan(args: &[OsString]) -> u8 {
    execute_mode(args, Mode::OpenTimedPlan)
}
pub(crate) fn execute_timed_plan(args: &[OsString]) -> u8 {
    execute_mode(args, Mode::TimedPlan)
}
pub(crate) fn execute_general_adaptive(args: &[OsString]) -> u8 {
    execute_mode(args, Mode::GeneralAdaptive)
}
pub(crate) fn execute_adaptive(args: &[OsString]) -> u8 {
    execute_mode(args, Mode::Adaptive)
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
        if matches!(mode, Mode::GeneralTimedPlan) {
            eprintln!(
                "{prefix} stage=Options cause=InvalidOptions code=none row=none column=none slot=none index=none frame=none attempted_ordinal=none program_index=none transition_index=none accepted_prefix=0 emitted_prefix=0 committed_events=0 emitted_events=0 response_bytes=0 flushed_bytes=0 linear_proofs_flushed=0 failure_prefix_flushed=false failure_active_flushed=false"
            );
            return 2;
        }
        if series_mode {
            eprintln!(
                "{prefix} cause=InvalidOptions offset=0 received_bytes=0 committed_bytes=0 complete_prefix=0 projected_bytes=0 producer=none"
            );
            return 2;
        }
        eprintln!(
            "{prefix} stage=Options cause=InvalidOptions accepted_prefix=0 emitted_prefix=0 response_bytes=0"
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
                    "{prefix} stage=HostWorker cause=WorkerSpawn accepted_prefix=0 emitted_prefix=0 response_bytes=0"
                );
                2
            }
            Ok(worker) => match worker.join() {
                Ok(code) => code,
                Err(_) => {
                    eprintln!("{prefix} stage=HostWorker cause=WorkerPanic");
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
        ParsedOptions::EventPlan(options) => {
            execute_event_plan_file(path, options, &mut writer, &cancel)
        }
        ParsedOptions::TimedPlan(options) => {
            execute_timed_plan_file(path, options, &mut writer, &cancel)
        }
        ParsedOptions::GeneralTimedPlan(options) => {
            execute_general_timed_plan_file(path, options, &mut writer, &cancel)
        }
        ParsedOptions::OpenTimedPlan(options) => {
            execute_open_timed_plan_file(path, options, &mut writer, &cancel)
        }
        ParsedOptions::GeneralAdaptive(options) => {
            execute_general_adaptive_file(path, options, &mut writer, &cancel)
        }
        ParsedOptions::Adaptive(options) => {
            let result = if text {
                run_native_physics_text_adaptive_file_v1(path, options, &mut writer, &cancel)
            } else {
                run_native_physics_adaptive_file_v1(path, options, &mut writer, &cancel)
            };
            match result {
                Ok(receipt) => {
                    let p = receipt.progress;
                    if !p.footer_emitted
                        || p.accepted_prefix != p.emitted_prefix
                        || p.completed_rounds != p.emitted_rounds
                    {
                        eprintln!(
                            "native-physics-adaptive stage=Output cause=Invariant accepted_prefix={} emitted_prefix={} response_bytes={}",
                            p.accepted_prefix, p.emitted_prefix, p.response_bytes
                        );
                        return 2;
                    }
                    match p.status {
                        NativeMnaAdaptiveBeControllerStatusV1::Finished => 0,
                        NativeMnaAdaptiveBeControllerStatusV1::Stopped(code) => {
                            eprintln!(
                                "native-physics-adaptive status=Stopped reason={code:?} accepted_prefix={} emitted_prefix={} response_bytes={}",
                                p.accepted_prefix, p.emitted_prefix, p.response_bytes
                            );
                            3
                        }
                        NativeMnaAdaptiveBeControllerStatusV1::Ready => {
                            eprintln!(
                                "native-physics-adaptive stage=Output cause=Invariant accepted_prefix={} emitted_prefix={} response_bytes={}",
                                p.accepted_prefix, p.emitted_prefix, p.response_bytes
                            );
                            2
                        }
                    }
                }
                Err(error) => {
                    eprintln!("{}", adaptive_file_diagnostic(&error));
                    2
                }
            }
        }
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

#[inline(never)]
fn execute_event_plan_file(
    path: &Path,
    options: NativePhysicsTextEventPlanObservationOptionsV1,
    writer: &mut dyn std::io::Write,
    cancel: &AtomicBool,
) -> u8 {
    use NativeMnaAdaptiveBeGuardTransitionRosterStatusV1 as S;
    match run_native_physics_text_event_plan_observation_v1(path, options, writer, cancel) {
        Ok(r) if r.progress.footer_emitted => match r.progress.status {
            Some(S::Complete) => 0,
            Some(S::Stopped(code)) => {
                eprintln!("native-physics-event-plan status=Stopped reason={code:?}");
                3
            }
            _ => 2,
        },
        Ok(_) => 2,
        Err(e) => {
            let p = e.progress;
            if let Some(out) = e.output {
                eprintln!(
                    "native-physics-event-plan stage={:?} cause={:?} status={:?} accepted_prefix={} retained_prefix={} emitted_prefix={} response_bytes={} flushed_bytes={}",
                    out.stage,
                    out.cause,
                    p.status,
                    p.accepted_prefix,
                    p.retained_prefix,
                    p.emitted_prefix,
                    p.response_bytes,
                    p.flushed_bytes
                );
            }
            if let Some(file) = e.file {
                let cause = match &file.cause {
                    NativePhysicsTextEventPlanCauseV1::Ingress { .. } => "Ingress",
                    NativePhysicsTextEventPlanCauseV1::RosterBind { .. } => "RosterBind",
                    NativePhysicsTextEventPlanCauseV1::Initial { .. } => "Initial",
                    NativePhysicsTextEventPlanCauseV1::Begin { .. } => "Begin",
                    NativePhysicsTextEventPlanCauseV1::RosterBegin { .. } => "RosterBegin",
                    NativePhysicsTextEventPlanCauseV1::Consumer { .. } => "Consumer",
                };
                eprintln!(
                    "native-physics-event-plan stage={:?} cause={cause} status={:?} accepted_prefix={} retained_prefix={} emitted_prefix={} response_bytes={} flushed_bytes={}",
                    file.stage,
                    p.status,
                    p.accepted_prefix,
                    p.retained_prefix,
                    p.emitted_prefix,
                    p.response_bytes,
                    p.flushed_bytes
                );
            }
            2
        }
    }
}

fn execute_timed_plan_file(
    path: &Path,
    options: NativePhysicsTextTimedPlanObservationOptionsV1,
    writer: &mut dyn std::io::Write,
    cancel: &AtomicBool,
) -> u8 {
    match run_native_physics_text_timed_plan_observation_v1(path, options, writer, cancel) {
        Ok(r)
            if r.progress.footer_emitted
                && r.progress.terminal_confirmed
                && r.progress.exhausted
                && !r.progress.failure_emitted
                && r.progress.accepted_prefix == r.progress.emitted_prefix =>
        {
            0
        }
        Ok(_) => 2,
        Err(e) => {
            let p = e.progress;
            if let Some(out) = e.output {
                eprintln!(
                    "native-physics-timed-plan stage={:?} cause={:?} frame={:?} accepted_prefix={} emitted_prefix={} committed_events={} emitted_events={} response_bytes={} flushed_bytes={}",
                    out.stage,
                    out.cause,
                    out.frame,
                    p.accepted_prefix,
                    p.emitted_prefix,
                    p.committed_event_prefix,
                    p.emitted_event_prefix,
                    p.response_bytes,
                    p.flushed_bytes
                );
            }
            if let Some(file) = e.file {
                eprintln!(
                    "native-physics-timed-plan stage={:?} cause={:?} program_index={:?} transition_index={:?} accepted_prefix={} emitted_prefix={} response_bytes={} flushed_bytes={}",
                    file.stage,
                    file.cause,
                    file.program_index,
                    file.transition_index,
                    p.accepted_prefix,
                    p.emitted_prefix,
                    p.response_bytes,
                    p.flushed_bytes
                );
            }
            2
        }
    }
}

fn execute_open_timed_plan_file(
    path: &Path,
    options: NativePhysicsTextTimedPlanObservationOptionsV1,
    writer: &mut dyn std::io::Write,
    cancel: &AtomicBool,
) -> u8 {
    match run_native_physics_text_open_timed_plan_observation_v1(path, options, writer, cancel) {
        Ok(r)
            if r.progress.footer_emitted
                && r.progress.terminal_confirmed
                && r.progress.exhausted
                && !r.progress.failure_emitted
                && r.progress.accepted_prefix == r.progress.emitted_prefix
                && r.progress.committed_event_prefix == r.progress.emitted_event_prefix =>
        {
            0
        }
        Ok(_) => 2,
        Err(e) => {
            let p = e.progress;
            if let Some(out) = e.output {
                eprintln!(
                    "native-physics-open-timed-plan stage={:?} cause={:?} frame={:?} accepted_prefix={} emitted_prefix={} committed_events={} emitted_events={} response_bytes={} flushed_bytes={}",
                    out.stage,
                    out.cause,
                    out.frame,
                    p.accepted_prefix,
                    p.emitted_prefix,
                    p.committed_event_prefix,
                    p.emitted_event_prefix,
                    p.response_bytes,
                    p.flushed_bytes
                );
            }
            if let Some(file) = e.file {
                eprintln!(
                    "native-physics-open-timed-plan stage={:?} cause={:?} program_index={:?} transition_index={:?} accepted_prefix={} emitted_prefix={} response_bytes={} flushed_bytes={}",
                    file.stage,
                    file.cause,
                    file.program_index,
                    file.transition_index,
                    p.accepted_prefix,
                    p.emitted_prefix,
                    p.response_bytes,
                    p.flushed_bytes
                );
            }
            2
        }
    }
}

#[derive(Default)]
struct GeneralDiagnostic {
    class: &'static str,
    code: Option<String>,
    row: Option<u64>,
    column: Option<u64>,
    slot: Option<u64>,
    index: Option<u64>,
    need: Option<u128>,
    cap: Option<u128>,
}
impl GeneralDiagnostic {
    fn new(class: &'static str) -> Self {
        Self {
            class,
            ..Self::default()
        }
    }
    fn code(class: &'static str, code: impl std::fmt::Debug) -> Self {
        Self {
            class,
            code: Some(format!("{code:?}")),
            ..Self::default()
        }
    }
    fn reason(class: &'static str, code: String) -> Self {
        Self {
            class,
            code: Some(code),
            ..Self::default()
        }
    }
    fn ledger(class: &'static str, e: &ResourceLedgerErrorV1) -> Self {
        Self {
            need: e.need,
            cap: e.cap,
            ..Self::code(class, e.code)
        }
    }
    fn lu(class: &'static str, e: &NativeCscLuErrorV1) -> Self {
        let mut d = match &e.cause {
            NativeCscLuCauseV1::Input {
                code, need, cap, ..
            } => Self {
                need: *need,
                cap: *cap,
                ..Self::code(class, *code)
            },
            NativeCscLuCauseV1::Numeric { code, .. } => Self::code(class, *code),
            NativeCscLuCauseV1::Ledger { error, .. } => Self::ledger(class, error),
            NativeCscLuCauseV1::Defect { cause, .. } => match cause {
                NativeCscDefectCauseV1::Input {
                    code, need, cap, ..
                } => Self {
                    need: *need,
                    cap: *cap,
                    ..Self::code(class, *code)
                },
                NativeCscDefectCauseV1::Ledger { error, .. } => Self::ledger(class, error),
                NativeCscDefectCauseV1::Numeric { code, .. } => Self::code(class, *code),
            },
            NativeCscLuCauseV1::Residual { .. } => {
                Self::code(class, NativeCscLuFailureCodeV1::ResidualRejected)
            }
        };
        d.row = e.site.row;
        d.column = e.site.column;
        d.slot = e.site.slot;
        d.index = e.site.index;
        d
    }
    fn csc(class: &'static str, e: &CscErrorV1) -> Self {
        match e {
            CscErrorV1::Ledger(e) => Self::ledger(class, e),
            CscErrorV1::Input(e) => Self {
                index: e.index,
                column: e.column,
                need: e.need,
                cap: e.cap,
                ..Self::code(class, e.code)
            },
        }
    }
    fn direction(e: &NativeMnaGeneralDirectionCauseV1) -> Self {
        use NativeMnaGeneralDirectionCauseV1 as C;
        match e {
            C::Canonical { error, .. } => Self::csc("general_direction", error),
            C::NegativeRhs(e) => match e {
                F64ErrorV1::Ledger(e) => Self::ledger("general_direction", e),
                F64ErrorV1::Input(e) => Self {
                    index: e.index,
                    need: e.need,
                    cap: e.cap,
                    ..Self::code("general_direction", e.code)
                },
            },
            C::Factor(e) | C::Solve(e) => Self::lu("general_direction", e),
            C::OriginalAudit(e) => {
                use NativeMnaCorrectionAuditErrorV1 as A;
                match e {
                    A::Ledger { index, error, .. } => Self {
                        index: *index,
                        ..Self::ledger("general_direction", error)
                    },
                    A::Native { error, .. } => Self::ledger("general_direction", error),
                    A::Arithmetic {
                        row, column, slot, ..
                    } => Self {
                        row: *row,
                        column: *column,
                        slot: *slot,
                        ..Self::reason("general_direction", "Arithmetic".into())
                    },
                    A::RowUnit { row, .. } => Self {
                        row: Some(*row),
                        ..Self::reason("general_direction", "RowUnit".into())
                    },
                    A::Residual { row, .. } => Self {
                        row: Some(*row),
                        ..Self::reason("general_direction", "Residual".into())
                    },
                }
            }
            C::Ledger(e) => Self::ledger("general_direction", e),
            C::Invariant => Self::reason("general_direction", "Invariant".into()),
        }
    }
    fn diagnostic(e: &NativeMnaGeneralDiagnosticCauseV1) -> Self {
        use NativeMnaGeneralDiagnosticCauseV1 as C;
        match e {
            C::Gauge(e) => {
                let mut d = match e.cause {
                    NativeMnaVoltageGaugeCauseV1::AuthenticationInput {
                        code,
                        index,
                        need,
                        cap,
                        ..
                    } => Self {
                        index,
                        need,
                        cap,
                        ..Self::code("general_diagnostic", code)
                    },
                    NativeMnaVoltageGaugeCauseV1::Ledger { error }
                    | NativeMnaVoltageGaugeCauseV1::Native { error, .. } => {
                        Self::ledger("general_diagnostic", &error)
                    }
                    NativeMnaVoltageGaugeCauseV1::Representation => {
                        Self::reason("general_diagnostic", "Representation".into())
                    }
                    NativeMnaVoltageGaugeCauseV1::Invariant => {
                        Self::reason("general_diagnostic", "Invariant".into())
                    }
                };
                d.index = e.site.index.or(d.index);
                d
            }
            C::Floating => Self::reason("general_diagnostic", "Floating".into()),
            C::Canonical { error, .. } => Self::csc("general_diagnostic", error),
            C::Factor(e) => Self::lu("general_diagnostic", e),
            C::Invariant => Self::reason("general_diagnostic", "Invariant".into()),
        }
    }
    fn acceptance(e: &NativeMnaDrivenGeneralAcceptanceErrorV1) -> Self {
        use NativeMnaDrivenGeneralAcceptanceCauseV1 as C;
        match &e.cause {
            C::Lower(e) => Self::reason("lower", acceptance_reason(e)),
            C::Policy { error, .. } => Self::code("general_policy", error.code),
            C::Direction { progress, .. } => Self::direction(&progress.cause),
            C::Diagnostic { cause, .. } => Self::diagnostic(cause),
        }
    }
    fn event(e: &NativeMnaDrivenGeneralEventAcceptanceErrorV1) -> Self {
        use NativeMnaDrivenGeneralEventAcceptanceCauseV1 as C;
        match &e.cause {
            C::Lower(e) => match e {
                NativeMnaDrivenEventAcceptanceErrorV1::Lower { error } => {
                    Self::reason("lower", acceptance_reason(error))
                }
                NativeMnaDrivenEventAcceptanceErrorV1::OldProgram { error } => {
                    Self::reason("old_program", drive_reason(error))
                }
                NativeMnaDrivenEventAcceptanceErrorV1::RightProgram { error } => {
                    Self::reason("right_program", drive_reason(error))
                }
            },
            C::Policy { error, .. } => Self::code("general_policy", error.code),
            C::Direction { progress, .. } => Self::direction(&progress.cause),
            C::Diagnostic { cause, .. } => Self::diagnostic(cause),
        }
    }
    fn roster_cause(e: &NativeMnaDrivenTimedEventRosterCauseV1) -> Self {
        use NativeMnaDrivenTimedEventRosterCauseV1 as C;
        match e {
            C::Ledger { error } => Self::ledger("ledger", error),
            C::Schedule { error } => Self::reason("schedule", schedule_reason(error)),
            C::Drive { error } => Self::reason("drive", drive_reason(error)),
            C::Input { code } => Self::code("input", *code),
        }
    }
    fn roster(e: &NativeMnaDrivenGeneralTimedEventRosterErrorV1) -> (Self, Option<u64>) {
        use NativeMnaDrivenGeneralTimedEventErrorV1 as T;
        use NativeMnaDrivenGeneralTimedEventRosterErrorV1 as R;
        match e {
            R::Auth { cause } => (Self::roster_cause(cause), None),
            R::Select {
                schedule_selection,
                cause,
                ..
            } => (Self::roster_cause(cause), Some(schedule_selection.ordinal)),
            R::Timed { error, .. } => match error {
                T::Schedule { error } => (
                    Self::reason("schedule", schedule_reason(error)),
                    error.ordinal,
                ),
                T::Program { error } => (Self::reason("program", drive_reason(error)), None),
                T::Initial { selection, error } | T::Advance { selection, error } => {
                    (Self::acceptance(error), Some(selection.ordinal))
                }
                T::Input { selection, code } => (
                    Self::code("input", *code),
                    selection.as_ref().map(|s| s.ordinal),
                ),
                T::Event { selection, error } => (Self::event(error), Some(selection.ordinal)),
            },
        }
    }
    fn ingress(e: &NativePhysicsCauseV1) -> Self {
        use NativePhysicsCauseV1 as C;
        match e {
            C::InvalidOptions => Self::new("InvalidOptions"),
            C::Ledger { error } => Self::ledger("Ledger", error),
            C::FileIo { offset } => Self {
                index: Some(*offset),
                ..Self::new("FileIo")
            },
            C::FileFormat { offset } => Self {
                index: Some(*offset),
                ..Self::new("FileFormat")
            },
            C::TextSyntax { offset } => Self {
                index: Some(*offset),
                ..Self::new("TextSyntax")
            },
            C::TextNumber { offset } => Self {
                index: Some(*offset),
                ..Self::new("TextNumber")
            },
            C::TextUnit { offset } => Self {
                index: Some(*offset),
                ..Self::new("TextUnit")
            },
            C::TextCount { offset } => Self {
                index: Some(*offset),
                ..Self::new("TextCount")
            },
            C::Nonfinite { index, .. } => Self {
                index: Some(*index),
                ..Self::new("Nonfinite")
            },
            C::InputLimit { need, cap } => Self {
                need: Some(u128::from(*need)),
                cap: Some(u128::from(*cap)),
                ..Self::new("InputLimit")
            },
            C::ResponseLimit { need, cap } => Self {
                need: Some(u128::from(*need)),
                cap: Some(u128::from(*cap)),
                ..Self::new("ResponseLimit")
            },
            C::Extent { .. } => Self::new("Extent"),
            C::Observe { index, .. } => Self {
                index: Some(*index),
                ..Self::new("Observe")
            },
            C::OutputIo => Self::new("OutputIo"),
            C::OutputFormat => Self::new("OutputFormat"),
            C::Source { error } => Self::reason("Source", mna_reason(error)),
            C::Drive { error } => Self::reason("Drive", drive_reason(error)),
            C::Schedule { error } => Self::reason("Schedule", schedule_reason(error)),
            C::Trajectory { error } => match error {
                NativeMnaDrivenScheduledTrajectoryErrorV1::Schedule { error } => {
                    Self::reason("Trajectory", schedule_reason(error))
                }
                NativeMnaDrivenScheduledTrajectoryErrorV1::Initial { error, .. } => {
                    Self::reason("Trajectory", acceptance_reason(error))
                }
                NativeMnaDrivenScheduledTrajectoryErrorV1::Advance { error, .. } => match error {
                    NativeMnaDrivenTrajectoryErrorV1::MissingHistory => {
                        Self::reason("Trajectory", "MissingHistory".into())
                    }
                    NativeMnaDrivenTrajectoryErrorV1::Lower { error, .. } => {
                        Self::reason("Trajectory", acceptance_reason(error))
                    }
                },
            },
            C::Invariant => Self::new("Invariant"),
        }
    }
    fn output(e: &NativePhysicsTextTimedPlanObservationOutputErrorV1) -> Self {
        use NativePhysicsTextTimedPlanObservationCauseV1 as C;
        match e.cause {
            C::InvalidOptions => Self::new("InvalidOptions"),
            C::ObserveRange { start, .. } => Self {
                index: Some(start),
                ..Self::new("ObserveRange")
            },
            C::Ledger { error } => Self::ledger("Ledger", &error),
            C::ResponseLimit { need, cap } => Self {
                need: Some(u128::from(need)),
                cap: Some(u128::from(cap)),
                ..Self::new("ResponseLimit")
            },
            C::OutputIo => Self::new("OutputIo"),
            C::OutputFormat => Self::new("OutputFormat"),
            C::Invariant => Self::new("Invariant"),
        }
    }
}
fn general_frame(
    f: Option<NativePhysicsTextTimedPlanObservationFrameV1>,
) -> (&'static str, Option<u64>) {
    use NativePhysicsTextTimedPlanObservationFrameV1 as F;
    match f {
        None => ("none", None),
        Some(F::Header) => ("header", None),
        Some(F::StateBegin { ordinal }) => ("state_begin", Some(ordinal)),
        Some(F::LinearProof { ordinal }) => ("linear_proof", Some(ordinal)),
        Some(F::Observations { ordinal, .. }) => ("observations", Some(ordinal)),
        Some(F::StateEnd { ordinal }) => ("state_end", Some(ordinal)),
        Some(F::LinearFailurePrefix { attempted_ordinal }) => {
            ("linear_failure_prefix", attempted_ordinal)
        }
        Some(F::LinearFailureActive { attempted_ordinal }) => {
            ("linear_failure_active", attempted_ordinal)
        }
        Some(F::Failure { attempted_ordinal }) => ("failure", attempted_ordinal),
        Some(F::End) => ("end", None),
    }
}
fn n_or_none<T: std::fmt::Display>(x: Option<T>) -> String {
    x.map_or_else(|| "none".into(), |v| v.to_string())
}
#[allow(clippy::too_many_arguments)]
fn print_general_diagnostic(
    stage: impl std::fmt::Debug,
    d: &GeneralDiagnostic,
    frame: &str,
    attempted: Option<u64>,
    program: Option<u64>,
    transition: Option<u64>,
    p: NativePhysicsTextGeneralTimedPlanObservationProgressV1,
) {
    let c = p.common;
    eprintln!(
        "native-physics-general-timed-plan stage={stage:?} cause={} code={} row={} column={} slot={} index={} frame={frame} attempted_ordinal={} program_index={} transition_index={} accepted_prefix={} emitted_prefix={} committed_events={} emitted_events={} response_bytes={} flushed_bytes={} linear_proofs_flushed={} failure_prefix_flushed={} failure_active_flushed={} need={} cap={}",
        d.class,
        d.code.as_deref().unwrap_or("none"),
        n_or_none(d.row),
        n_or_none(d.column),
        n_or_none(d.slot),
        n_or_none(d.index),
        n_or_none(attempted),
        n_or_none(program),
        n_or_none(transition),
        c.accepted_prefix,
        c.emitted_prefix,
        c.committed_event_prefix,
        c.emitted_event_prefix,
        c.response_bytes,
        c.flushed_bytes,
        p.linear_proofs_flushed,
        p.failure_prefix_flushed,
        p.failure_active_flushed,
        n_or_none(d.need),
        n_or_none(d.cap)
    );
}
#[inline(never)]
fn execute_general_timed_plan_file(
    path: &Path,
    options: NativePhysicsTextGeneralTimedPlanObservationOptionsV1,
    writer: &mut dyn std::io::Write,
    cancel: &AtomicBool,
) -> u8 {
    match run_native_physics_text_general_timed_plan_observation_v1(path, options, writer, cancel) {
        Ok(r)
            if r.progress.common.footer_emitted
                && r.progress.common.terminal_confirmed
                && r.progress.common.exhausted
                && !r.progress.common.failure_emitted
                && r.progress.common.accepted_prefix == r.progress.common.emitted_prefix
                && r.progress.common.committed_event_prefix
                    == r.progress.common.emitted_event_prefix
                && r.progress.linear_proofs_flushed == r.progress.common.emitted_prefix
                && !r.progress.failure_prefix_flushed
                && !r.progress.failure_active_flushed =>
        {
            0
        }
        Ok(_) => 2,
        Err(e) => {
            let p = e.progress;
            if let Some(out) = e.output {
                let (frame, attempted) = general_frame(out.frame);
                print_general_diagnostic(
                    out.stage,
                    &GeneralDiagnostic::output(&out),
                    frame,
                    attempted,
                    None,
                    None,
                    p,
                );
            }
            if let Some(file) = e.file {
                use NativePhysicsTextGeneralTimedPlanCauseV1 as C;
                let (d, attempted) = match &file.cause {
                    C::Ingress { cause } => (GeneralDiagnostic::ingress(cause), None),
                    C::RosterBind { error } => (
                        GeneralDiagnostic::roster_cause(&error.cause),
                        error.schedule_ordinal,
                    ),
                    C::Start { error } => GeneralDiagnostic::roster(error),
                    C::Consumer {
                        last_step_error: Some(error),
                        ..
                    } => {
                        let (d, a) = GeneralDiagnostic::roster(error);
                        (
                            d,
                            if p.common.exhausted {
                                None
                            } else {
                                a.or(p.common.current_step_index.and_then(|i| i.checked_add(1)))
                            },
                        )
                    }
                    C::Consumer {
                        last_step_error: None,
                        ..
                    } => (GeneralDiagnostic::new("consumer_stop"), None),
                };
                print_general_diagnostic(
                    file.stage,
                    &d,
                    "none",
                    attempted,
                    file.program_index,
                    file.transition_index,
                    p,
                );
            }
            2
        }
    }
}

fn append_general_detail(s: &mut String, d: &GeneralDiagnostic) {
    let _ = write!(
        s,
        " reason={} detail_class={} code={} row={} column={} slot={} index={} need={} cap={}",
        d.code.as_deref().unwrap_or("none"),
        d.class,
        d.code.as_deref().unwrap_or("none"),
        n_or_none(d.row),
        n_or_none(d.column),
        n_or_none(d.slot),
        n_or_none(d.index),
        n_or_none(d.need),
        n_or_none(d.cap)
    );
}
fn append_active_work(s: &mut String, label: &str, w: Option<&WorkPrepayReceiptV1>) {
    if let Some(w) = w {
        let _ = write!(
            s,
            " {label}_prepaid={} {label}_authorized={}",
            w.prepaid, w.authorized
        );
    }
}
fn append_driven_detail(s: &mut String, e: &NativeMnaDrivenAcceptanceErrorV1) {
    let _ = write!(s, " lower_stage={:?}", e.stage());
    match e {
        NativeMnaDrivenAcceptanceErrorV1::Acceptance { error, .. } => {
            append_active_work(s, "lower_active", error.active_work.as_ref());
            if let NativeMnaInitialAcceptanceCauseV1::Input {
                raw_bits: Some(b), ..
            } = &error.cause
            {
                let _ = write!(s, " raw_bits={b:016x}");
            }
        }
        NativeMnaDrivenAcceptanceErrorV1::Program { error } => {
            let _ = write!(s, " drive_stage={:?}", error.stage);
            append_active_work(s, "drive_active", error.active_work.as_ref());
            if let NativeMnaDriveCauseV1::Input {
                index, raw_word, ..
            } = &error.cause
            {
                if let Some(i) = index {
                    let _ = write!(s, " raw_index={i}");
                }
                if let Some(b) = raw_word {
                    let _ = write!(s, " raw_bits={b:016x}");
                }
            }
        }
        NativeMnaDrivenAcceptanceErrorV1::Sample {
            time_validation, ..
        } => append_active_work(s, "sample_time", Some(time_validation)),
    }
}
fn append_lu_detail(s: &mut String, e: &NativeCscLuErrorV1) {
    let _ = write!(s, " linear_stage={:?}", e.stage);
    append_active_work(s, "linear_active", Some(&e.work));
    match &e.cause {
        NativeCscLuCauseV1::Input {
            raw_word: Some(b), ..
        }
        | NativeCscLuCauseV1::Numeric {
            raw_word: Some(b), ..
        } => {
            let _ = write!(s, " raw_bits={b:016x}");
        }
        NativeCscLuCauseV1::Residual { tolerance_bits, .. } => {
            let _ = write!(s, " tolerance_bits={tolerance_bits:016x}");
        }
        _ => {}
    }
}
fn append_general_acceptance_detail(s: &mut String, e: &NativeMnaDrivenGeneralAcceptanceErrorV1) {
    use NativeMnaDrivenGeneralAcceptanceCauseV1 as C;
    use NativeMnaGeneralDiagnosticCauseV1 as G;
    use NativeMnaGeneralDirectionCauseV1 as D;
    append_general_detail(s, &GeneralDiagnostic::acceptance(e));
    let _ = write!(
        s,
        " factor_prepaid={} solve_prepaid={} gauge_complete={} canonical_complete={} terminal_factor_complete={}",
        e.directions.factor_prepaid,
        e.directions.solve_prepaid,
        e.gauge.is_some(),
        e.canonical.is_some(),
        e.terminal_factor.is_some()
    );
    match &e.cause {
        C::Lower(error) => append_driven_detail(s, error),
        C::Policy { error, .. } => {
            append_active_work(s, "policy", Some(&error.work));
            if let Some(b) = error.raw_word {
                let _ = write!(s, " raw_bits={b:016x}");
            }
        }
        C::Direction { progress, .. } => match &progress.cause {
            D::Factor(error) | D::Solve(error) => append_lu_detail(s, error),
            _ => {}
        },
        C::Diagnostic { cause, .. } => {
            if let G::Factor(error) = cause {
                append_lu_detail(s, error);
            }
        }
    }
}
fn general_adaptive_controller_fields(
    s: &mut String,
    e: &NativeMnaGeneralAdaptiveBeControllerErrorV1,
) {
    use NativeMnaGeneralAdaptiveBeCauseV1 as T;
    use NativeMnaGeneralAdaptiveBeControllerCauseV1 as C;
    let _ = write!(s, " controller_stage={:?}", e.stage);
    append_active_work(s, "controller_active", e.active_work.as_ref());
    match &e.cause {
        C::Input { code, raw_bits } => {
            append_general_detail(s, &GeneralDiagnostic::code("controller_input", *code));
            if let Some(b) = raw_bits {
                let _ = write!(s, " raw_bits={b:016x}");
            }
        }
        C::Ledger { error } => {
            append_general_detail(s, &GeneralDiagnostic::ledger("controller_ledger", error))
        }
        C::Drive { error } => {
            append_general_detail(
                s,
                &GeneralDiagnostic::reason("drive", adaptive_pwl_reason(error)),
            );
            if let NativeMnaDrivePwlErrorV1::Drive(error) = error {
                let _ = write!(s, " drive_stage={:?}", error.stage);
                append_active_work(s, "drive_active", error.active_work.as_ref());
                if let NativeMnaDriveCauseV1::Input {
                    index, raw_word, ..
                } = &error.cause
                {
                    if let Some(i) = index {
                        let _ = write!(s, " raw_index={i}");
                    }
                    if let Some(b) = raw_word {
                        let _ = write!(s, " raw_bits={b:016x}");
                    }
                }
            }
        }
        C::Trial { error } => {
            let pairs = error.completed.proofs.iter().flatten().count();
            let _ = write!(
                s,
                " trial_stage={:?} completed_pairs={pairs} checked_coordinates={}",
                error.stage, error.completed.common.checked_coordinates
            );
            append_active_work(s, "trial_active", error.active_work.as_ref());
            match &error.cause {
                T::Input {
                    code,
                    index,
                    raw_bits,
                } => {
                    let d = GeneralDiagnostic {
                        index: *index,
                        ..GeneralDiagnostic::code("trial_input", *code)
                    };
                    append_general_detail(s, &d);
                    if let Some(b) = raw_bits {
                        let _ = write!(s, " raw_bits={b:016x}");
                    }
                }
                T::Ledger { error } => {
                    append_general_detail(s, &GeneralDiagnostic::ledger("trial_ledger", error))
                }
                T::Bind { error } => {
                    append_general_detail(
                        s,
                        &GeneralDiagnostic::reason("trial_bind", acceptance_reason(error)),
                    );
                    append_driven_detail(s, error);
                }
                T::Lower { error } => append_general_acceptance_detail(s, error),
            }
        }
    }
}
fn general_adaptive_host_diagnostic(
    e: &NativePhysicsGeneralAdaptiveObservationRunErrorV1,
) -> String {
    use NativePhysicsGeneralAdaptiveObservationCauseV1 as C;
    use NativePhysicsGeneralAdaptiveObservationFrameV1 as F;
    let p = e.progress.common;
    let c = p.controller_counters;
    let x = e.progress;
    let name = match &e.cause {
        C::ObserveRange { .. } => "ObserveRange",
        C::Ledger { .. } => "Ledger",
        C::Initial { .. } => "Initial",
        C::Controller { .. } => "Controller",
        C::ResponseLimit { .. } => "ResponseLimit",
        C::OutputIo => "OutputIo",
        C::OutputFormat => "OutputFormat",
        C::Invariant => "Invariant",
    };
    let mut s = format!(
        "native-physics-general-adaptive stage={:?} cause={name} accepted_prefix={} emitted_prefix={} response_bytes={} flushed_bytes={} completed_rounds={} emitted_rounds={} issued={} completed={} accepted={} rejected={} consecutive_rejections={} status={:?} initial_proof_emitted={} trial_proofs_flushed={} active_trial_proofs={}",
        e.stage,
        p.accepted_prefix,
        p.emitted_prefix,
        p.response_bytes,
        p.flushed_bytes,
        p.completed_rounds,
        p.emitted_rounds,
        c.issued,
        c.completed,
        c.accepted,
        c.rejected,
        c.consecutive_rejections,
        p.status,
        x.initial_proof_emitted,
        x.trial_proofs_flushed,
        x.active_trial_proofs
    );
    match &e.cause {
        C::ObserveRange {
            start,
            count,
            unknowns,
        } => {
            let _ = write!(s, " start={start} count={count} unknowns={unknowns}");
        }
        C::Ledger { error } => {
            append_general_detail(&mut s, &GeneralDiagnostic::ledger("host_ledger", error))
        }
        C::Initial { error } => append_general_acceptance_detail(&mut s, error),
        C::Controller { error } => general_adaptive_controller_fields(&mut s, error),
        C::ResponseLimit { need, cap } => {
            let _ = write!(s, " need={need} cap={cap}");
        }
        _ => {}
    }
    s.push_str(" active_round=");
    optional_stderr(&mut s, p.active_round);
    let _ = write!(
        s,
        " round_begin_emitted={} trial_steps_emitted={} active_ordinal=",
        p.round_begin_emitted, p.trial_steps_emitted
    );
    optional_stderr(&mut s, p.active_ordinal);
    let _ = write!(
        s,
        " state_begin_emitted={} observations_emitted={} footer_emitted={}",
        p.state_begin_emitted, p.observations_emitted, p.footer_emitted
    );
    match e.frame {
        None => adaptive_frame_fields(&mut s, None),
        Some(F::Base { frame }) => adaptive_frame_fields(&mut s, Some(frame)),
        Some(F::InitialProof) => s.push_str(" frame=initial_proof frame_ordinal=0"),
        Some(F::TrialProof { round, step }) => {
            let _ = write!(
                s,
                " frame=trial_proof frame_round={round} frame_step={step}"
            );
        }
    }
    s
}
fn execute_general_adaptive_file(
    path: &Path,
    options: NativePhysicsTextGeneralAdaptiveFileOptionsV1,
    writer: &mut dyn std::io::Write,
    cancel: &AtomicBool,
) -> u8 {
    match run_native_physics_text_general_adaptive_file_v1(path, options, writer, cancel) {
        Ok(r) => {
            let x = r.progress;
            let p = x.common;
            if !p.footer_emitted
                || !x.initial_proof_emitted
                || x.active_trial_proofs != 0
                || p.accepted_prefix != p.emitted_prefix
                || p.completed_rounds != p.emitted_rounds
            {
                eprintln!(
                    "native-physics-general-adaptive stage=Output cause=Invariant accepted_prefix={} emitted_prefix={} response_bytes={}",
                    p.accepted_prefix, p.emitted_prefix, p.response_bytes
                );
                return 2;
            }
            match p.status {
                NativeMnaAdaptiveBeControllerStatusV1::Finished => 0,
                NativeMnaAdaptiveBeControllerStatusV1::Stopped(code) => {
                    eprintln!(
                        "native-physics-general-adaptive status=Stopped reason={code:?} accepted_prefix={} emitted_prefix={} response_bytes={} flushed_bytes={}",
                        p.accepted_prefix, p.emitted_prefix, p.response_bytes, p.flushed_bytes
                    );
                    3
                }
                NativeMnaAdaptiveBeControllerStatusV1::Ready => {
                    eprintln!(
                        "native-physics-general-adaptive stage=Output cause=Invariant accepted_prefix={} emitted_prefix={} response_bytes={}",
                        p.accepted_prefix, p.emitted_prefix, p.response_bytes
                    );
                    2
                }
            }
        }
        Err(NativePhysicsTextGeneralAdaptiveFileRunErrorV1::Ingress { stage, cause, .. }) => {
            eprintln!(
                "{}",
                diagnostic_native(stage, &cause, 0, 0, 0).replacen(
                    "native-physics",
                    "native-physics-general-adaptive",
                    1
                )
            );
            2
        }
        Err(NativePhysicsTextGeneralAdaptiveFileRunErrorV1::Host { error }) => {
            eprintln!("{}", general_adaptive_host_diagnostic(&error));
            2
        }
    }
}
