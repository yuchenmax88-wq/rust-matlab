//! Unified verified native program boundary. C0 is a single numeric region;
//! structured nodes will extend this program, not the numeric VM.
use super::*;

struct VerifiedNativeRegion {
    plan: Plan,
    estimate: Estimate,
}

pub(super) struct NativeProgram {
    region: VerifiedNativeRegion,
}

impl NativeProgram {
    pub(super) fn compile(
        source: &str,
        inputs: Vec<(String, NativeInputSpec)>,
        l: Limits,
        binding: NativeBindingPolicy,
    ) -> O<Self> {
        let plan = compile_native_plan(source, inputs, l, binding)
            .map_err(|f| from_failure(f, "compile"))?;
        verify_compiler_witness(&plan).map_err(|f| from_failure(f, "compile"))?;
        let estimate = verify_signature_version(&plan, &plan.inputs, l, 10)
            .map_err(|f| from_failure(f, "compile"))?;
        Ok(Self {
            region: VerifiedNativeRegion { plan, estimate },
        })
    }

    pub(super) fn plan(&self) -> &Plan {
        &self.region.plan
    }

    pub(super) fn execute(
        &self,
        base: &Session,
        l: Limits,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
    ) -> O<(Session, Receipt)> {
        let mut stage = Session {
            bindings: base.bindings.clone(),
        };
        let (regs, receipt) = execute_native_registers(&self.region, &stage, l, job, cancel)?;
        region_execution::bind_numeric_registers(&self.region.plan, &mut stage, &regs);
        drop(regs);
        Ok((stage, receipt))
    }
}
fn execute_native_registers(
    region: &VerifiedNativeRegion,
    base: &Session,
    l: Limits,
    job: &JobBudgetV1,
    cancel: &AtomicBool,
) -> O<(Vec<Arc<Value>>, Receipt)> {
    let plan = &region.plan;
    verify_native_input_specs(plan, base).map_err(|f| from_failure(f, "compile"))?;
    let estimate = region.estimate;
    let mut native = NativeExecution {
        job,
        cancel,
        failure: None,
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
