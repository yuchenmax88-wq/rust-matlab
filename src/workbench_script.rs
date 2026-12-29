//! Native Workbench's bounded, standalone RUAT script source adapter.
//! It never accepts a project, data path or executable as a run argument.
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
        ("session-script-run", []) => {
            #[cfg(feature = "runtime-foundation-experimental")]
            {
                use ruat::runtime_experimental::{CalcDiagnostic, calc_json};
                use std::sync::atomic::AtomicBool;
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
                Ok(crate::runtime_experimental_cli::emit_calc(result))
            }
            #[cfg(not(feature = "runtime-foundation-experimental"))]
            {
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
