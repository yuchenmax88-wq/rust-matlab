//! Feature-only CLI shell; no parser, conversion, or execution fallback here.
use ruat::runtime_experimental::{Diagnostic, run_cow_json, run_ordinary_json};
use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    sync::atomic::AtomicBool,
};

const MAX_SOURCE: usize = 128 * 1024;
fn diagnostic(code: &'static str) -> Diagnostic {
    Diagnostic {
        code,
        start: 0,
        end: 0,
        kernels_started: 0,
    }
}

fn source(path: &Path) -> Result<String, Diagnostic> {
    // Refuse nonregular/visible symbolic links before opening; recheck the
    // acquired handle. This is not an adversarial filesystem race guarantee.
    let metadata = fs::symlink_metadata(path).map_err(|_| diagnostic("R_CLI_IO"))?;
    if !metadata.is_file() {
        return Err(diagnostic("R_CLI_IO"));
    }
    let file = File::open(path).map_err(|_| diagnostic("R_CLI_IO"))?;
    let metadata = file.metadata().map_err(|_| diagnostic("R_CLI_IO"))?;
    if !metadata.is_file() {
        return Err(diagnostic("R_CLI_IO"));
    }
    if metadata.len() > MAX_SOURCE as u64 {
        return Err(diagnostic("R_CLI_SOURCE_LIMIT"));
    }
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(MAX_SOURCE + 1)
        .map_err(|_| diagnostic("R_CLI_ALLOCATION"))?;
    file.take((MAX_SOURCE + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| diagnostic("R_CLI_IO"))?;
    if bytes.len() > MAX_SOURCE {
        return Err(diagnostic("R_CLI_SOURCE_LIMIT"));
    }
    String::from_utf8(bytes).map_err(|_| diagnostic("R_CLI_SOURCE_UTF8"))
}

fn run(args: &[OsString]) -> Result<String, Diagnostic> {
    let [
        profile_flag,
        profile,
        path,
        result_flag,
        result,
        suffix @ ..,
    ] = args
    else {
        return Err(diagnostic("R_CLI_USAGE"));
    };
    if profile_flag != "--profile" || profile != "ordinary-f64-v1" || result_flag != "--result" {
        return Err(diagnostic("R_CLI_USAGE"));
    }
    let result = result.to_str().ok_or_else(|| diagnostic("R_CLI_USAGE"))?;
    const MAX_RESIDENT: u64 = 8 * 1024 * 1024;
    let resident = match suffix {
        [] => None,
        [p, dialect] if p == "--plan" && dialect == "cow-v1" => Some(MAX_RESIDENT),
        [p, dialect, f, n] if p == "--plan" && dialect == "cow-v1" && f == "--resident-bytes" => {
            let n = n.to_str().ok_or_else(|| diagnostic("R_CLI_USAGE"))?;
            if n.is_empty()
                || !n.bytes().all(|b| b.is_ascii_digit())
                || n.len() > 1 && n.starts_with('0')
            {
                return Err(diagnostic("R_CLI_USAGE"));
            }
            Some(
                n.parse::<u64>()
                    .ok()
                    .filter(|x| *x <= MAX_RESIDENT)
                    .ok_or_else(|| diagnostic("R_CLI_USAGE"))?,
            )
        }
        _ => return Err(diagnostic("R_CLI_USAGE")),
    };
    let input = source(Path::new(path))?;
    let cancel = AtomicBool::new(false);
    match resident {
        Some(cap) => run_cow_json(&input, result, cap, &cancel),
        None => run_ordinary_json(&input, result, &cancel),
    }
}

pub(super) fn execute(args: &[OsString]) -> u8 {
    let (record, status) = match run(args) {
        Ok(json) => (json, 0),
        Err(error) => (error.json(), 2),
    };
    // A failed OS write cannot be atomic. Never append a second diagnostic
    // to a partially delivered record or invoke the generic CLI error path.
    let mut out = io::stdout().lock();
    if out
        .write_all(record.as_bytes())
        .and_then(|_| out.write_all(b"\n"))
        .and_then(|_| out.flush())
        .is_err()
    {
        return 2;
    }
    status
}
