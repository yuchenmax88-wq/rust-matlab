use ruat_recorded_scalar_probe::Quantity;
use ruat_recording_ingress::{AuthorizedCatalog, Case, DisplaySeries, Recording};
use std::{
    io::{self, Write},
    path::Path,
};
fn emit<Q: Quantity>(v: DisplaySeries<'_, Q>, mode: &str) -> io::Result<()> {
    let mut o = io::stdout().lock();
    if mode == "tokens" {
        o.write_all(v.bytes())
    } else {
        let (branch, from, to, kind, unit) = v.endpoint();
        let (issuer, revision, catalog_digest) = v.admission();
        writeln!(
            o,
            "case={:?} role=external-display-only review={} status={} branch={branch} from={from} to={to} kind={kind} unit={unit} samples={} issuer={issuer} catalog_revision={revision} catalog_sha256={catalog_digest}",
            v.profile(),
            v.review(),
            v.status(),
            v.samples().samples().len()
        )
    }
}
fn main() {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--catalog")) {
        std::process::exit(2)
    }
    let Some(catalog) = args.next() else {
        std::process::exit(2)
    };
    let Some(path) = args.next() else {
        std::process::exit(2)
    };
    let (case, quantity, mode) = (args.next(), args.next(), args.next());
    let c = match case.as_deref().and_then(|x| x.to_str()) {
        Some("rc") => Case::Rc,
        Some("rlc") => Case::Rlc,
        _ => std::process::exit(2),
    };
    let q = quantity.as_deref().and_then(|x| x.to_str()).unwrap_or("");
    let mode = mode.as_deref().and_then(|x| x.to_str()).unwrap_or("");
    if args.next().is_some()
        || !matches!(q, "voltage" | "current")
        || !matches!(mode, "inspect" | "tokens")
    {
        std::process::exit(2)
    }
    if let Err(e) = AuthorizedCatalog::load(Path::new(&catalog))
        .and_then(|authority| Recording::open(&authority, Path::new(&path), c))
        .and_then(|r| match q {
            "current" => emit(r.current()?, mode),
            _ => emit(r.voltage()?, mode),
        })
    {
        eprintln!("record refused: {e}");
        std::process::exit(2)
    }
}
