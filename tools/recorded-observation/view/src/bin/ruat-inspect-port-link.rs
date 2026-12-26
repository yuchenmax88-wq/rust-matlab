use ruat_authorized_project_view::port_link::Inspection;
use ruat_recording_ingress::{AuthorizedCatalog, Case, Recording};
use std::{
    env, fs,
    io::{self, Read, Write},
    path::Path,
};
fn small(p: &Path, cap: usize) -> io::Result<Vec<u8>> {
    let meta = fs::symlink_metadata(p)?;
    if !meta.file_type().is_file() || meta.len() == 0 || meta.len() > cap as u64 {
        return Err(io::Error::other("expected bounded regular file"));
    }
    let mut buf = Vec::new();
    fs::File::open(p)?
        .take((cap + 1) as u64)
        .read_to_end(&mut buf)?;
    if buf.len() != meta.len() as usize || buf.len() > cap {
        return Err(io::Error::other("file length changed"));
    }
    Ok(buf)
}
fn run() -> io::Result<()> {
    let args = env::args_os().skip(1).take(7).collect::<Vec<_>>();
    let [version, catalog, snapshot, project, link, mode] = args.as_slice() else {
        return Err(io::Error::other(
            "expected --v1 CATALOG RC_SNAPSHOT OBSERVER_RUAW LINK inspect|frame",
        ));
    };
    if version != "--v1" || (mode != "inspect" && mode != "frame") {
        return Err(io::Error::other(
            "unsupported version or read-only operation",
        ));
    }
    let project = small(Path::new(project), 4096)?;
    let link = small(Path::new(link), 2048)?;
    let cat = AuthorizedCatalog::load(Path::new(catalog))?;
    let recording = Recording::open(&cat, Path::new(snapshot), Case::Rc)?;
    let inspection = Inspection::open(&recording, &project, &link)?;
    let mut out = io::stdout().lock();
    writeln!(out, "{}", inspection.receipt())?;
    if mode == "frame" {
        out.write_all(inspection.csv())?
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("port link refused: {e}");
        std::process::exit(2)
    }
}
