//! Feature-only CLI shell; no parser, conversion, or execution fallback here.
// The bounded diagnostic remains inline on resource and option refusals.
#![allow(clippy::result_large_err)]
use ruat::runtime_experimental::{Diagnostic, run_branch_json, run_cow_json, run_ordinary_json};
use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    sync::atomic::AtomicBool,
};

#[cfg(feature = "runtime-scalable-value-experimental")]
use std::io::BufRead;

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
    // Source acquisition is a separately bounded input-framing role, before
    // the native compiler's logical metadata lease. Reserve the known file
    // length plus one bounded sentinel rather than 128 KiB for every script.
    // Inspect actual capacity both after reserve and after the bounded read;
    // this is an accepted capacity envelope, not a physical RSS guarantee.
    let requested = usize::try_from(metadata.len())
        .ok()
        .and_then(|n| n.checked_add(1))
        .ok_or_else(|| diagnostic("R_CLI_SOURCE_LIMIT"))?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(requested)
        .map_err(|_| diagnostic("R_CLI_ALLOCATION"))?;
    if bytes.capacity() > MAX_SOURCE + 1 {
        return Err(diagnostic("R_CLI_ALLOCATION"));
    }
    file.take((MAX_SOURCE + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| diagnostic("R_CLI_IO"))?;
    if bytes.len() > MAX_SOURCE {
        return Err(diagnostic("R_CLI_SOURCE_LIMIT"));
    }
    if bytes.capacity() > MAX_SOURCE + 1 {
        return Err(diagnostic("R_CLI_ALLOCATION"));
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
        [p, dialect] if p == "--plan" && (dialect == "cow-v1" || dialect == "branch-v1") => {
            Some(MAX_RESIDENT)
        }
        [p, dialect, f, n]
            if p == "--plan"
                && (dialect == "cow-v1" || dialect == "branch-v1")
                && f == "--resident-bytes" =>
        {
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
        Some(cap) if suffix.get(1).is_some_and(|x| x == "branch-v1") => {
            run_branch_json(&input, result, cap, &cancel)
        }
        Some(cap) => run_cow_json(&input, result, cap, &cancel),
        None => run_ordinary_json(&input, result, &cancel),
    }
}

fn run_sparse(args: &[OsString]) -> Result<String, ruat::runtime_experimental::SparseDiagnostic> {
    use ruat::runtime_experimental::{SparseDiagnostic, run_sparse_json};
    let bad = |code, stage| SparseDiagnostic {
        code,
        stage,
        case: 0,
        input_offset: None,
        start: 0,
        end: 0,
        kernels_started: 0,
        case_kernels_started: 0,
    };
    let usage = || bad("R_CLI_USAGE", "cli");
    let [
        pf,
        profile,
        path,
        rf,
        result,
        p,
        plan,
        if1,
        f1,
        if2,
        f2,
        ef,
        emit,
        tail @ ..,
    ] = args
    else {
        return Err(usage());
    };
    if pf != "--profile"
        || profile != "ordinary-f64-v1"
        || rf != "--result"
        || p != "--plan"
        || plan != "sparse-replay-v1"
        || if1 != "--input"
        || if2 != "--input"
        || ef != "--emit-case"
    {
        return Err(usage());
    }
    let emit = match emit.to_str() {
        Some("1") => 1,
        Some("2") => 2,
        _ => return Err(usage()),
    };
    let cap = match tail {
        [] => 8388608,
        [flag, n] if flag == "--sparse-bytes" => {
            let n = n.to_str().ok_or_else(usage)?;
            if n.is_empty()
                || !n.bytes().all(|b| b.is_ascii_digit())
                || n.len() > 1 && n.starts_with('0')
            {
                return Err(usage());
            }
            n.parse::<u64>()
                .ok()
                .filter(|x| *x <= 8388608)
                .ok_or_else(usage)?
        }
        _ => return Err(usage()),
    };
    let result = result.to_str().ok_or_else(usage)?;
    let input = source(Path::new(path)).map_err(|e| bad(e.code, "source"))?;
    run_sparse_json(
        &input,
        result,
        [Path::new(f1), Path::new(f2)],
        emit,
        cap,
        &AtomicBool::new(false),
    )
}
pub(super) fn execute(args: &[OsString]) -> u8 {
    let sparse = args
        .windows(2)
        .any(|a| a[0] == "--plan" && a[1] == "sparse-replay-v1");
    let result = if sparse {
        run_sparse(args).map_err(|e| e.json())
    } else {
        run(args).map_err(|e| e.json())
    };
    let (record, status) = match result {
        Ok(json) => (json, 0),
        Err(error) => (error, 2),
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

#[cfg(feature = "runtime-scalable-value-experimental")]
pub(super) fn gemm_options(
    args: &[OsString],
) -> Result<
    (
        ruat::runtime_experimental::GemmExecutionProfileV2,
        Vec<OsString>,
    ),
    ruat::runtime_experimental::CalcDiagnostic,
> {
    let (profile, remaining) = parse_gemm_options(args)?;
    ruat::runtime_experimental::validate_gemm_profile(profile)?;
    Ok((profile, remaining))
}

#[cfg(feature = "runtime-scalable-value-experimental")]
fn parse_gemm_options(
    args: &[OsString],
) -> Result<
    (
        ruat::runtime_experimental::GemmExecutionProfileV2,
        Vec<OsString>,
    ),
    ruat::runtime_experimental::CalcDiagnostic,
> {
    use ruat::runtime_experimental::{
        CalcDiagnostic, FastGemmBackendV1 as Backend, GemmExecutionProfileV2 as Profile,
    };
    let invalid = || CalcDiagnostic::new("R_NATIVE_GEMM_PROFILE", "options");
    let mut profile = None;
    let mut backend = None;
    let mut remaining = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--gemm-profile" || args[i] == "--gemm-backend" {
            let value = args
                .get(i + 1)
                .and_then(|v| v.to_str())
                .ok_or_else(invalid)?;
            if args[i] == "--gemm-profile" {
                if profile.replace(value).is_some() {
                    return Err(invalid());
                }
            } else if backend.replace(value).is_some() {
                return Err(invalid());
            }
            i += 2;
        } else {
            remaining.push(args[i].clone());
            if let Some(value) = args.get(i + 1) {
                // A missing preceding ordinary flag value followed by a
                // profile flag must not swallow the profile option.
                if value == "--gemm-profile" || value == "--gemm-backend" {
                    return Err(invalid());
                }
                remaining.push(value.clone());
                i += 2;
            } else {
                i += 1;
            }
        }
    }
    let selected = match (profile, backend) {
        (None, None) | (Some("ordinary-f64-v1"), None) => Profile::OrdinaryF64V1,
        (Some("ordinary-fast-fma-v1"), Some("scalar-fma")) => Profile::OrdinaryFastFmaV1 {
            backend: Backend::ScalarFma,
        },
        (Some("ordinary-fast-fma-v1"), Some("x86-v3-fma")) => Profile::OrdinaryFastFmaV1 {
            backend: Backend::X86V3Fma,
        },
        _ => return Err(invalid()),
    };
    if selected != Profile::OrdinaryF64V1
        && remaining
            .chunks(2)
            .any(|p| p.first().is_some_and(|x| x == "--input"))
    {
        return Err(invalid());
    }
    Ok((selected, remaining))
}

/// Primary product route. Options name the new typed contract; old positional
/// export/CSV syntax is intentionally rejected rather than sent to Workspace.
pub(super) fn calc_execute(args: &[OsString]) -> u8 {
    use ruat::runtime_experimental::{CalcDiagnostic, calc_json};
    let usage = || CalcDiagnostic::new("R_CLI_USAGE", "cli");
    let number = |value: &OsString| -> Result<u128, CalcDiagnostic> {
        let s = value.to_str().ok_or_else(usage)?;
        if s.is_empty()
            || !s.bytes().all(|b| b.is_ascii_digit())
            || s.len() > 1 && s.starts_with('0')
        {
            return Err(usage());
        }
        s.parse().map_err(|_| usage())
    };
    #[cfg(feature = "runtime-scalable-value-experimental")]
    let (profile, filtered) = match args.split_first() {
        Some((path, tail)) => match parse_gemm_options(tail) {
            Ok((p, rest)) => {
                // A named carrier is classified once by the native engine.
                // Its CSC scope refusal takes priority over backend availability.
                if !rest
                    .chunks(2)
                    .any(|pair| pair.first().is_some_and(|x| x == "--native-input"))
                    && let Err(e) = ruat::runtime_experimental::validate_gemm_profile(p)
                {
                    return emit_calc(Err(e));
                }
                let mut filtered = vec![path.clone()];
                filtered.extend(rest);
                (p, filtered)
            }
            Err(e) => return emit_calc(Err(e)),
        },
        None => return emit_calc(Err(usage())),
    };
    #[cfg(feature = "runtime-scalable-value-experimental")]
    let args = filtered.as_slice();
    let run = || {
        let (path, tail) = args.split_first().ok_or_else(usage)?;
        let mut result = None;
        let mut resident = None;
        let mut input = None;
        let mut native: Vec<(String, std::path::PathBuf)> = Vec::new();
        let mut work = None;
        let mut payload = None;
        let mut output = None;
        let mut disk = None;
        let mut native_format = None;
        let mut metadata = None;
        for pair in tail.chunks(2) {
            let [flag, value] = pair else {
                return Err(usage());
            };
            if flag == "--result" && result.is_none() {
                result = Some(value.to_str().ok_or_else(usage)?);
            } else if flag == "--resident-bytes" && resident.is_none() {
                resident = Some(u64::try_from(number(value)?).map_err(|_| usage())?);
            } else if flag == "--input" && input.is_none() {
                input = Some(Path::new(value));
            } else if flag == "--native-input" {
                if let Some((name, path)) = value.to_str().and_then(|s| s.split_once('=')) {
                    if path.is_empty() {
                        return Err(usage());
                    }
                    native.push((name.to_owned(), std::path::PathBuf::from(path)));
                } else {
                    native.push(("A".into(), std::path::PathBuf::from(value)));
                }
            } else if flag == "--output" && output.is_none() {
                output = Some(Path::new(value));
            } else if flag == "--native-output-format" && native_format.is_none() {
                let fmt = value.to_str().ok_or_else(usage)?;
                if !matches!(fmt, "nvdense1" | "nvarray1" | "nvcompl1") {
                    return Err(usage());
                }
                native_format = Some(fmt);
            } else if flag == "--metadata-bytes" && metadata.is_none() {
                metadata = Some(u64::try_from(number(value)?).map_err(|_| usage())?);
            } else if flag == "--disk-bytes" && disk.is_none() {
                disk = Some(u64::try_from(number(value)?).map_err(|_| usage())?);
            } else if flag == "--work-credits" && work.is_none() {
                work = Some(number(value)?);
            } else if flag == "--payload-bytes" && payload.is_none() {
                payload = Some(u64::try_from(number(value)?).map_err(|_| usage())?);
            } else {
                return Err(usage());
            }
        }
        if input.is_none() {
            if !native.is_empty() && (resident.is_none() || work.is_none() || payload.is_none())
                || output.is_some() != disk.is_some()
                || output.is_some() && (result.is_none() || payload.is_none())
                || native_format.is_some() && output.is_none()
            {
                return Err(usage());
            }
            #[cfg(feature = "runtime-scalable-value-experimental")]
            {
                let text =
                    source(Path::new(path)).map_err(|e| CalcDiagnostic::new(e.code, "source"))?;
                let limits = ruat::resource_context_v1::ResourceLimitsV1 {
                    resident_bytes: resident
                        .unwrap_or(ruat::runtime_experimental::NATIVE_DEFAULT_RESIDENT_BYTES),
                    work_credits: work
                        .unwrap_or(ruat::runtime_experimental::NATIVE_DEFAULT_WORK_CREDITS),
                    payload_bytes: payload.unwrap_or(0),
                    disk_bytes: disk.unwrap_or(0),
                    workers: 1,
                };
                let cancel = AtomicBool::new(false);
                let named = native
                    .iter()
                    .map(|(name, path)| (name.as_str(), path.as_path()))
                    .collect::<Vec<_>>();
                return ruat::runtime_experimental::calc_native_inputs_profiled_json(
                    &text,
                    result,
                    &named,
                    output,
                    match native_format {
                        Some("nvcompl1") => {
                            ruat::runtime_experimental::NativeOutputFormatV1::NvCompl1
                        }
                        Some("nvarray1") => {
                            ruat::runtime_experimental::NativeOutputFormatV1::NvArray1
                        }
                        _ => ruat::runtime_experimental::NativeOutputFormatV1::NvDense1,
                    },
                    limits,
                    metadata.unwrap_or(
                        ruat::resource_context_v1::ledger_v1::NATIVE_PROGRAM_DEFAULT_METADATA_BYTES,
                    ),
                    ruat::runtime_experimental::NativePresentationLimitsV1::CLI,
                    profile,
                    &cancel,
                );
            }
            #[cfg(not(feature = "runtime-scalable-value-experimental"))]
            {
                let _ = native;
                return Err(CalcDiagnostic::new("R_NATIVE_DISABLED", "disabled"));
            }
        }
        if !native.is_empty()
            || work.is_some()
            || metadata.is_some()
            || payload.is_some()
            || disk.is_some()
            || native_format.is_some()
            || output.is_some()
            || resident.is_some_and(|v| v > 8388608)
        {
            return Err(usage());
        }
        let text = source(Path::new(path)).map_err(|e| CalcDiagnostic::new(e.code, "source"))?;
        calc_json(
            &text,
            result,
            input,
            resident.unwrap_or(8388608),
            2 * 1024 * 1024,
            usize::MAX,
            &AtomicBool::new(false),
        )
    };
    #[cfg(feature = "runtime-scalable-value-experimental")]
    return emit_calc(run().map_err(|e| {
        // Preserve the original feature/backend refusal for dense-only and
        // malformed requests. Only actual native CSC classification may
        // override that error, before ledger admission or payload reads.
        if matches!(
            e.code,
            "R_NATIVE_CSC_SCOPE"
                | "R_NATIVE_DENSE_LU_SCOPE"
                | "R_NATIVE_DENSE_CHOL_SCOPE"
                | "R_NATIVE_DENSE_QR_SCOPE"
                | "R_NATIVE_DENSE_QR_COD_SCOPE"
                | "R_NATIVE_COMPLEX_SCOPE"
        ) {
            return e;
        }
        if let Err(unavailable) = ruat::runtime_experimental::validate_gemm_profile(profile) {
            return unavailable;
        }
        e.with_gemm_request(profile, 0)
    }));
    #[cfg(not(feature = "runtime-scalable-value-experimental"))]
    emit_calc(run())
}
pub(super) fn emit_calc(result: Result<String, ruat::runtime_experimental::CalcDiagnostic>) -> u8 {
    let (record, status) = match result {
        Ok(json) => (json, 0),
        Err(e) => (e.json(), 2),
    };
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

#[cfg(feature = "runtime-scalable-value-experimental")]
enum ReplFrame {
    Line,
    Oversized,
    Eof,
}

/// One bounded line. Oversized input is discarded through the next physical
/// LF so the following independent request can recover; memory never grows
/// with the discarded suffix.
#[cfg(feature = "runtime-scalable-value-experimental")]
fn read_repl_frame(reader: &mut impl BufRead, line: &mut Vec<u8>) -> io::Result<ReplFrame> {
    line.clear();
    let mut oversized = false;
    let mut any = false;
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            if !any {
                return Ok(ReplFrame::Eof);
            }
            return Ok(if oversized || line.len() > MAX_SOURCE {
                ReplFrame::Oversized
            } else {
                ReplFrame::Line
            });
        }
        let newline = available.iter().position(|b| *b == b'\n');
        let n = newline.unwrap_or(available.len());
        any = true;
        if !oversized {
            if line
                .len()
                .checked_add(n)
                .is_some_and(|len| len <= MAX_SOURCE + 1)
            {
                line.extend_from_slice(&available[..n]);
            } else {
                oversized = true;
                line.clear();
            }
        }
        reader.consume(n + usize::from(newline.is_some()));
        if newline.is_some() {
            if line.last() == Some(&b'\r') {
                line.pop();
            }
            return Ok(if oversized || line.len() > MAX_SOURCE {
                ReplFrame::Oversized
            } else {
                ReplFrame::Line
            });
        }
    }
}
#[cfg(feature = "runtime-scalable-value-experimental")]
fn write_repl_record(out: &mut impl Write, record: &str) -> io::Result<()> {
    out.write_all(record.as_bytes())?;
    out.write_all(b"\n")?;
    out.flush()
}
pub(super) fn repl_execute(args: &[OsString]) -> u8 {
    let cancel = AtomicBool::new(false);
    #[cfg(feature = "runtime-scalable-value-experimental")]
    {
        let explicit = args.first().is_some_and(|f| f == "--native-session");
        let args = if explicit { &args[1..] } else { args };
        let (profile, args) = match gemm_options(args) {
            Ok(v) => v,
            Err(e) => return emit_calc(Err(e)),
        };
        let mut session = match native_repl_session(&args, explicit, profile, &cancel)
            .map_err(|e| e.with_gemm_request(profile, 0))
        {
            Ok(s) => s,
            Err(e) => return emit_calc(Err(e)),
        };
        repl_loop(&mut session, &cancel)
    }
    #[cfg(not(feature = "runtime-scalable-value-experimental"))]
    {
        let _ = (args, cancel);
        emit_calc(Err(ruat::runtime_experimental::CalcDiagnostic::new(
            "R_NATIVE_DISABLED",
            "disabled",
        )))
    }
}
#[cfg(feature = "runtime-scalable-value-experimental")]
fn repl_loop(
    session: &mut ruat::runtime_experimental::NativeReplSession,
    cancel: &AtomicBool,
) -> u8 {
    use ruat::runtime_experimental::{CalcDiagnostic, TypedReplReply};
    let mut line = Vec::new();
    if line.try_reserve_exact(MAX_SOURCE + 1).is_err() {
        return emit_calc(Err(
            session.decorate_frame_error(CalcDiagnostic::new("R_REPL_IO", "repl"))
        ));
    }
    let mut input = io::stdin().lock();
    let mut out = io::stdout().lock();
    loop {
        let result = match read_repl_frame(&mut input, &mut line) {
            Ok(ReplFrame::Eof) => return 0,
            Ok(ReplFrame::Oversized) => Err(CalcDiagnostic::new("R_SOURCE", "compile")),
            Ok(ReplFrame::Line) => match std::str::from_utf8(&line) {
                Ok(source) => session.submit(source, cancel),
                Err(_) => Err(CalcDiagnostic::new("R_SOURCE", "compile")),
            },
            Err(_) => {
                let _ = write_repl_record(
                    &mut out,
                    &session
                        .decorate_frame_error(CalcDiagnostic::new("R_REPL_IO", "repl"))
                        .json(),
                );
                return 2;
            }
        };
        let record = match result {
            Ok(TypedReplReply::Ignore) => continue,
            Ok(TypedReplReply::Quit) => return 0,
            Ok(TypedReplReply::Record(s)) => s,
            Err(e) => session.decorate_frame_error(e).json(),
        };
        if write_repl_record(&mut out, &record).is_err() {
            return 2;
        }
    }
}

#[cfg(feature = "runtime-scalable-value-experimental")]
fn native_repl_session(
    args: &[OsString],
    explicit: bool,
    profile: ruat::runtime_experimental::GemmExecutionProfileV2,
    cancel: &AtomicBool,
) -> Result<ruat::runtime_experimental::NativeReplSession, ruat::runtime_experimental::CalcDiagnostic>
{
    use ruat::resource_context_v1::ResourceLimitsV1;
    use ruat::runtime_experimental::{CalcDiagnostic, NativeReplSession};
    let usage = || CalcDiagnostic::new("R_CLI_USAGE", "cli");
    let mut b = None;
    let mut w = None;
    let mut p = None;
    let mut d = None;
    let mut slots = None;
    let mut m = None;
    let mut response = None;
    let mut inputs = Vec::new();
    for pair in args.chunks(2) {
        let [flag, value] = pair else {
            return Err(usage());
        };
        if flag == "--native-input" {
            let (name, path) = value
                .to_str()
                .and_then(|v| v.split_once('='))
                .ok_or_else(usage)?;
            if path.is_empty() {
                return Err(usage());
            }
            inputs.push((name, Path::new(path)));
            continue;
        }
        let s = value.to_str().ok_or_else(usage)?;
        if s.is_empty()
            || !s.bytes().all(|b| b.is_ascii_digit())
            || s.len() > 1 && s.starts_with('0')
        {
            return Err(usage());
        }
        let n = s.parse::<u128>().map_err(|_| usage())?;
        if flag == "--resident-bytes" && b.is_none() {
            b = Some(u64::try_from(n).map_err(|_| usage())?);
        } else if flag == "--work-credits" && w.is_none() {
            w = Some(n);
        } else if flag == "--payload-bytes" && p.is_none() {
            p = Some(u64::try_from(n).map_err(|_| usage())?);
        } else if flag == "--disk-bytes" && d.is_none() {
            d = Some(u64::try_from(n).map_err(|_| usage())?);
        } else if flag == "--owner-slots" && slots.is_none() {
            slots = Some(u32::try_from(n).map_err(|_| usage())?);
        } else if flag == "--metadata-bytes" && m.is_none() {
            m = Some(u64::try_from(n).map_err(|_| usage())?);
        } else if flag == "--response-bytes" && response.is_none() {
            response = Some(usize::try_from(n).map_err(|_| usage())?);
        } else {
            return Err(usage());
        }
    }
    if (explicit || !inputs.is_empty()) && (b.is_none() || w.is_none() || p.is_none())
        || explicit && (d.is_none() || slots.is_none() || m.is_none())
    {
        return Err(usage());
    }
    NativeReplSession::new_profiled(
        ResourceLimitsV1 {
            resident_bytes: b.unwrap_or(ruat::runtime_experimental::NATIVE_DEFAULT_RESIDENT_BYTES),
            work_credits: w.unwrap_or(ruat::runtime_experimental::NATIVE_DEFAULT_WORK_CREDITS),
            payload_bytes: p.unwrap_or(0),
            disk_bytes: d.unwrap_or(0),
            workers: 1,
        },
        slots.unwrap_or(ruat::runtime_experimental::NATIVE_DEFAULT_OWNER_SLOTS),
        m.unwrap_or(ruat::resource_context_v1::ledger_v1::NATIVE_PROGRAM_DEFAULT_METADATA_BYTES),
        response.unwrap_or(2097152),
        &inputs,
        profile,
        cancel,
    )
}
