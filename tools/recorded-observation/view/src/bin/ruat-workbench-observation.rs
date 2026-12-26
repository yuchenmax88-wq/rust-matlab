//! Companion of the first-party 'ruat workbench' file adapter. Only writes stdout.
use ruat_authorized_project_view::port_link::Inspection;
use ruat_recording_ingress::{AuthorizedCatalog, Case, Recording};
use std::{
    env, fs,
    io::{self, Read, Write},
    path::Path,
};
const V1: &[u8] = b"RUAT-OBSERVATION-LINK\t1\n";
const V2: &[u8] = b"RUAT-OBSERVATION-WORKSPACE\t2\n";
fn error(msg: &str) -> io::Error {
    io::Error::other(msg)
}
fn read(path: &Path, cap: usize) -> io::Result<Vec<u8>> {
    let m = fs::symlink_metadata(path)?;
    if !m.is_file() || m.len() == 0 || m.len() > cap as u64 {
        return Err(error("expected bounded regular file"));
    }
    let mut b = Vec::new();
    fs::File::open(path)?
        .take(cap as u64 + 1)
        .read_to_end(&mut b)?;
    if b.len() != m.len() as usize || b.len() > cap {
        return Err(error("file changed"));
    }
    Ok(b)
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
fn run() -> io::Result<()> {
    let a = env::args_os().skip(1).take(6).collect::<Vec<_>>();
    let [op, cat, snap, project, entry] = a.as_slice() else {
        return Err(error("invalid command"));
    };
    if op != "show" && op != "text" && op != "migrate" {
        return Err(error("read-only operation not recognized"));
    }
    let data = read(Path::new(entry), 4096)?;
    let v2 = data.starts_with(V2);
    let link = if data.starts_with(V1) {
        data.as_slice()
    } else if v2 && op != "migrate" {
        let sep = b"\n--link--\n";
        let off = data
            .windows(sep.len())
            .position(|p| p == sep)
            .ok_or(error("missing v2 link"))?
            + sep.len();
        &data[off..]
    } else {
        return Err(error("unknown version or not a v1 link to migrate"));
    };
    let project = read(Path::new(project), 4096)?;
    let authority = AuthorizedCatalog::load(Path::new(cat))?;
    let rec = Recording::open(&authority, Path::new(snap), Case::Rc)?;
    let view = Inspection::open(&rec, &project, link)?;
    let mut descriptor = String::from_utf8(V2.to_vec()).map_err(|_| error("header"))?;
    for key in [
        "record.json",
        "raw/result.json",
        "raw/audit.csv",
        "raw/waveforms.csv",
    ] {
        let digest = rec.checked_digest(key).ok_or(error("unverified input"))?;
        descriptor.push_str(&format!("{key}\t{digest}\n"));
    }
    let pins = descriptor.clone();
    descriptor.push_str("--link--\n");
    descriptor.push_str(std::str::from_utf8(link).map_err(|_| error("invalid descriptor"))?);
    if v2 && descriptor.as_bytes() != data {
        return Err(error("workspace receipt is noncanonical or stale"));
    }
    if op == "migrate" {
        return io::stdout().lock().write_all(descriptor.as_bytes());
    }
    // Render only to a detached static document, no JS, URLs, external assets, or model actions.
    let rows = std::str::from_utf8(view.csv()).map_err(|_| error("expected CSV text"))?;
    if op == "text" {
        let mut out = io::stdout().lock();
        writeln!(
            out,
            "Synthetic RC capacitor C (N2 to G) | original recorded samples | read only"
        )?;
        writeln!(
            out,
            "Review: pending. Numerical status: unchecked. No injection, alignment, comparison or model execution."
        )?;
        writeln!(out, "{}\n{}--original-rows--", view.receipt(), pins)?;
        return out.write_all(rows.as_bytes());
    }
    let mut html = String::from(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; base-uri 'none'; form-action 'none'\"><title>RUAT | Recorded observation</title><h1>Recorded capacitor observation</h1><p>Synthetic RC case, C: N2 to G. External recording, read only. Review pending; numerical status unchecked. Not a live simulation.</p><details><summary>Source, graph, port and original record provenance</summary><pre>",
    );
    html.push_str(&esc(view.receipt()));
    html.push('\n');
    html.push_str(&esc(&pins));
    html.push_str("</pre></details>");
    let mut lines = rows.lines();
    let (label, unit) = match lines.next() {
        Some("time_s,Vc_V") => ("Capacitor voltage", "V"),
        Some("time_s,IC_A") => ("Capacitor current", "A"),
        _ => return Err(error("unexpected original columns")),
    };
    html.push_str(&format!("<table><caption>{label} (201 original samples)</caption><thead><tr><th>Time (s)</th><th>{label} ({unit})</th></tr></thead><tbody>"));
    for row in lines {
        let (t, v) = row.split_once(',').ok_or(error("invalid original pair"))?;
        html.push_str(&format!("<tr><td>{}</td><td>{}</td></tr>", esc(t), esc(v)));
    }
    html.push_str("</tbody></table></html>\n");
    io::stdout().lock().write_all(html.as_bytes())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("observation: {e}");
        std::process::exit(2);
    }
}
