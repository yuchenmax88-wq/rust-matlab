//! Unified verified native program boundary. C0 is a single numeric region;
//! structured nodes will extend this program, not the numeric VM.
use super::*;

struct VerifiedNativeRegion {
    plan: Plan,
    estimate: Estimate,
}

mod structured;
#[cfg(test)]
#[allow(unused_imports)]
pub(super) use structured::{
    ControlEvent, ControlPhase, set_control_probe, set_function_compile_probe,
};
pub(super) use structured::{
    ControlReceipt, NATIVE_PROGRAM_CALL_EXTRA_ROLE, NATIVE_PROGRAM_PRESENT_CALLER_ROLE,
    NATIVE_PROGRAM_RUN_CALLER_ROLE, OwnerSeed, StructuredProgram as NativeProgram, write_control,
};

fn execute_native_registers(
    region: &VerifiedNativeRegion,
    base: &Session,
    l: Limits,
    job: &JobBudgetV1,
    cancel: &AtomicBool,
    audit: &mut GemmAudit,
) -> O<(Vec<Arc<Value>>, Receipt)> {
    let plan = &region.plan;
    verify_native_input_specs(plan, base).map_err(|f| from_failure(f, "compile"))?;
    let estimate = region.estimate;
    let mut native = NativeExecution {
        job,
        cancel,
        failure: None,
        audit,
    };
    let (regs, receipt) = eval_verified_mode(
        plan,
        base,
        l,
        estimate,
        &mut |s, k| {
            if cancel.load(Ordering::Acquire) {
                Err(Failure {
                    kind: "R_CANCELLED",
                    span: s,
                    kernels_started: k,
                })
            } else {
                Ok(())
            }
        },
        None,
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        None,
        #[cfg(feature = "runtime-mixed-array-experimental")]
        None,
        Some(&mut native),
    )
    .map_err(|f| {
        native.failure.take().unwrap_or_else(|| {
            let stage = if f.kind == "R_CANCELLED" {
                "cancel"
            } else {
                "execute"
            };
            from_failure(f, stage)
        })
    })?;
    Ok((regs, receipt))
}
