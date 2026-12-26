use ruat_authorized_project_view::{Channel, View};
use ruat_recording_ingress::{AuthorizedCatalog, Case, Recording};
use std::{
    env,
    io::{self, Write},
    path::Path,
};
fn run() -> io::Result<()> {
    let invalid = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected --v1 CATALOG SNAPSHOT rc|rlc voltage|current inspect|frame",
        )
    };
    let mut args = env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--v1")) {
        return Err(invalid());
    }
    let catalog = args.next().ok_or_else(invalid)?;
    let root = args.next().ok_or_else(invalid)?;
    let case = match args.next().as_deref().and_then(|s| s.to_str()) {
        Some("rc") => Case::Rc,
        Some("rlc") => Case::Rlc,
        _ => return Err(invalid()),
    };
    let channel = match args.next().as_deref().and_then(|s| s.to_str()) {
        Some("voltage") => Channel::Voltage,
        Some("current") => Channel::Current,
        _ => return Err(invalid()),
    };
    let frame = match args.next().as_deref().and_then(|s| s.to_str()) {
        Some("inspect") => false,
        Some("frame") => true,
        _ => return Err(invalid()),
    };
    if args.next().is_some() {
        return Err(invalid());
    }
    let a = AuthorizedCatalog::load(Path::new(&catalog))?;
    let r = Recording::open(&a, Path::new(&root), case)?;
    let v = View::open(&r, channel)?;
    let mut out = io::stdout().lock();
    writeln!(out, "{}", v.receipt())?;
    if frame {
        out.write_all(v.csv())?
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("view refused: {e}");
        std::process::exit(2)
    }
}
