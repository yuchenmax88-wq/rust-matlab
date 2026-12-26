//! File adapter only: never loads observation records into the simulation engine.
use ruat::Result;
use std::{
    ffi::OsString,
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
};

pub(super) fn execute(action: &str, args: &[OsString]) -> Result<u8> {
    let (mode, inputs, dest) = match (action, args) {
        ("observation-show", inputs) if inputs.len() == 4 => ("show", inputs, None),
        ("observation-text", inputs) if inputs.len() == 4 => ("text", inputs, None),
        ("observation-migrate", [inputs @ .., dst]) if inputs.len() == 4 =>
            ("migrate", inputs, Some(Path::new(dst))),
        _ => return Err("expected catalog, snapshot, project, link/session and (migration only) a new destination".into()),
    };
    // Only the fixed companion in our trusted installation. No PATH/shell,
    // plugin name, command, or path obtained from a project or session.
    let exe = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name(format!(
            "ruat-workbench-observation{}",
            std::env::consts::EXE_SUFFIX
        ));
    let md = std::fs::symlink_metadata(&exe)
        .map_err(|_| "the recording companion is not installed next to ruat")?;
    if !md.is_file() {
        return Err("expected a regular installed recording companion".into());
    }
    let mut child = Command::new(exe)
        .arg(mode)
        .args(inputs)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    let cap = if dest.is_some() { 4096 } else { 65536 };
    let stream = child.stdout.take().ok_or("missing observer output")?;
    let read = stream.take(cap + 1).read_to_end(&mut bytes);
    if read.is_err() || bytes.len() > cap as usize {
        let _ = child.kill();
        let _ = child.wait();
        return Err("invalid or oversized observation response".into());
    }
    if !child.wait().map_err(|e| e.to_string())?.success() || bytes.is_empty() {
        return Err("observation refused; no destination published".into());
    }
    if let Some(file) = dest {
        // Reject routine collisions without creating even a staging entry;
        // save_new still atomically refuses a target created after this check.
        match std::fs::symlink_metadata(file) {
            Ok(_) => return Err("migration requires a new destination".into()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.to_string()),
        }
        super::save_new(file, &bytes)?;
    } else {
        std::io::stdout()
            .lock()
            .write_all(&bytes)
            .map_err(|e| e.to_string())?;
    }
    Ok(0)
}
