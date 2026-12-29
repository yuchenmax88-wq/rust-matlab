//! Native Workbench's bounded, standalone RUAT script source adapter.
//! It never accepts a project, data path or executable as a run argument.
// The bounded shared diagnostic remains inline even on resource refusal.
#![allow(clippy::result_large_err)]
use super::{request_body, save_new};
use ruat::Result;
use std::{ffi::OsString, path::Path};

const SOURCE: usize = 128 * 1024;
#[cfg(feature = "runtime-foundation-experimental")]
const COMPONENTS: usize = 4096;
#[cfg(feature = "runtime-foundation-experimental")]
const REPLY: usize = 256 * 1024;

fn script_source() -> Result<String> {
    let text = request_body(SOURCE)?;
    if text.contains('\0') {
        return Err("RUAT scripts may not contain NUL".into());
    }
    Ok(text)
}

pub(super) fn execute(action: &str, tail: &[OsString]) -> Result<u8> {
    match (action, tail) {
        ("session-script-run", tail) => {
            #[cfg(feature = "runtime-foundation-experimental")]
            {
                use ruat::runtime_experimental::{CalcDiagnostic, calc_json};
                use std::sync::atomic::AtomicBool;
                #[cfg(feature = "runtime-scalable-value-experimental")]
                {
                    use ruat::runtime_experimental::{
                        GemmExecutionProfileV2 as Profile, NativeOutputFormatV1,
                        NativePresentationLimitsV1, calc_native_inputs_profiled_json,
                    };
                    let (profile, remaining) =
                        match crate::runtime_experimental_cli::gemm_options(tail) {
                            Ok(v) => v,
                            Err(e) => {
                                return Ok(crate::runtime_experimental_cli::emit_calc(Err(e)));
                            }
                        };
                    if !remaining.is_empty() {
                        return Ok(crate::runtime_experimental_cli::emit_calc(Err(
                            CalcDiagnostic::new("R_CLI_USAGE", "cli").with_gemm_request(profile, 0),
                        )));
                    }
                    let result=script_source().map_err(|_|CalcDiagnostic::new("R_CLI_SOURCE","source")).and_then(|text|{
                        if profile==Profile::OrdinaryF64V1{
                            calc_json(&text,None,None,ruat::runtime_experimental::NATIVE_DEFAULT_RESIDENT_BYTES,REPLY-1,COMPONENTS,&AtomicBool::new(false))
                        }else{
                            calc_native_inputs_profiled_json(&text,None,&[],None,NativeOutputFormatV1::NvDense1,
                                ruat::resource_context_v1::ResourceLimitsV1{resident_bytes:ruat::runtime_experimental::NATIVE_DEFAULT_RESIDENT_BYTES,work_credits:ruat::runtime_experimental::NATIVE_DEFAULT_WORK_CREDITS,payload_bytes:0,disk_bytes:0,workers:1},
                                ruat::resource_context_v1::ledger_v1::NATIVE_PROGRAM_DEFAULT_METADATA_BYTES,
                                NativePresentationLimitsV1{response_bytes:REPLY-1,max_components:COMPONENTS},profile,&AtomicBool::new(false))
                        }
                    }).map_err(|e|e.with_gemm_request(profile,0));
                    Ok(crate::runtime_experimental_cli::emit_calc(result))
                }
                #[cfg(not(feature = "runtime-scalable-value-experimental"))]
                if !tail.is_empty() {
                    return Err("expected a standalone script run".into());
                }
                #[cfg(not(feature = "runtime-scalable-value-experimental"))]
                let result = script_source()
                    .map_err(|_| CalcDiagnostic::new("R_CLI_SOURCE", "source"))
                    .and_then(|text| {
                        calc_json(
                            &text,
                            None,
                            None,
                            ruat::runtime_experimental::NATIVE_DEFAULT_RESIDENT_BYTES,
                            REPLY - 1,
                            COMPONENTS,
                            &AtomicBool::new(false),
                        )
                    });
                #[cfg(not(feature = "runtime-scalable-value-experimental"))]
                Ok(crate::runtime_experimental_cli::emit_calc(result))
            }
            #[cfg(not(feature = "runtime-foundation-experimental"))]
            {
                let _ = tail;
                Ok(crate::native_disabled())
            }
        }
        ("session-script-save", [dest]) => {
            let dest = Path::new(dest);
            if !dest
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("m"))
            {
                return Err("RUAT script copy must use a new .m path".into());
            }
            let text = script_source()?;
            // Deliberately no syntax validation or evaluation on a draft save.
            save_new(dest, text.as_bytes())?;
            println!(
                r#"{{"schema":1,"status":"script_saved","bytes":{}}}"#,
                text.len()
            );
            Ok(0)
        }
        _ => Err("expected a standalone RUAT script run or one new .m path".into()),
    }
}
