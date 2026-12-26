//! Pinned, read-only ingress for exactly two existing synthetic recording snapshots.
//! Structural integrity, not authentication or numerical review.
use ruat_recorded_scalar_probe::{Current, Quantity, Series, Voltage};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read},
    path::Path,
};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Case {
    Rc,
    Rlc,
}
struct Pin {
    path: &'static str,
    bytes: usize,
    digest: String,
}
mod catalog;
pub use catalog::AuthorizedCatalog;
/// Only pinned project ingress can construct a verified capture.
pub struct Recording {
    deployment: catalog::Deployment,
    profile: Case,
    checked_pins: Vec<(&'static str, String)>,
    project_bytes: Vec<u8>,
    source_bytes: Vec<u8>,
    voltage: Vec<u8>,
    current: Vec<u8>,
}
pub struct DisplaySeries<'a, Q: Quantity> {
    deployment: catalog::Deployment,
    profile: Case,
    series: Series<'a, Q>,
    csv: &'a [u8],
}
impl<'a, Q: Quantity> DisplaySeries<'a, Q> {
    pub fn profile(&self) -> Case {
        self.profile
    }
    pub fn samples(&self) -> &Series<'a, Q> {
        &self.series
    }
    pub fn bytes(&self) -> &'a [u8] {
        self.csv
    }
    pub fn endpoint(
        &self,
    ) -> (
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        &'static str,
    ) {
        ("C", "N2", "G", Q::KIND, Q::UNIT)
    }
    pub fn review(&self) -> &'static str {
        "pending"
    }
    /// Only reached through admission against the independently pinned release.
    pub fn admission(&self) -> (&'static str, u32, &'static str) {
        (
            self.deployment.issuer,
            self.deployment.revision,
            self.deployment.digest,
        )
    }
    pub fn status(&self) -> &'static str {
        "unchecked"
    }
}
fn refuse(s: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, s)
}
fn exact_names(p: &Path, names: &[&str]) -> io::Result<()> {
    if !fs::symlink_metadata(p)?.file_type().is_dir() {
        return Err(refuse("directory"));
    }
    let mut count = 0;
    for e in fs::read_dir(p)? {
        let e = e?;
        count += 1;
        if count > names.len() || !names.iter().any(|n| e.file_name() == *n) {
            return Err(refuse("entry"));
        }
    }
    if count != names.len() {
        return Err(refuse("missing entry"));
    }
    Ok(())
}
fn read_pin(root: &Path, p: &Pin, keep: bool) -> io::Result<Vec<u8>> {
    let path = root.join(p.path);
    let md = fs::symlink_metadata(&path)?;
    if !md.file_type().is_file() || md.len() != p.bytes as u64 {
        return Err(refuse("expected regular file length"));
    }
    let file = fs::File::open(&path)?;
    let mut reader = file.take(p.bytes as u64 + 1);
    let mut h = Sha256::new();
    let mut buf = [0u8; 16384];
    let mut seen = 0;
    let mut out = if keep {
        Vec::with_capacity(p.bytes)
    } else {
        Vec::new()
    };
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        seen += n;
        if seen > p.bytes {
            return Err(refuse("length changed"));
        }
        h.update(&buf[..n]);
        if keep {
            out.extend_from_slice(&buf[..n]);
        }
    }
    if seen != p.bytes || format!("{:x}", h.finalize()) != p.digest {
        return Err(refuse("pin mismatch"));
    }
    Ok(out)
}
impl Recording {
    pub fn open(authority: &AuthorizedCatalog, root: &Path, profile: Case) -> io::Result<Self> {
        exact_names(
            root,
            &[
                "record.json",
                "source.physics",
                "target.ruaw",
                "raw",
                "voltage.csv",
                "current.csv",
            ],
        )?;
        exact_names(
            &root.join("raw"),
            &["audit.csv", "result.json", "waveforms.csv"],
        )?;
        let pins = authority.pins(profile)?;
        let (mut v, mut a, mut target, mut source) = (None, None, None, None);
        for p in pins {
            let b = read_pin(
                root,
                p,
                matches!(
                    p.path,
                    "voltage.csv" | "current.csv" | "source.physics" | "target.ruaw"
                ),
            )?;
            match p.path {
                "voltage.csv" => v = Some(b),
                "current.csv" => a = Some(b),
                "source.physics" => source = Some(b),
                "target.ruaw" => target = Some(b),
                _ => (),
            }
        }
        Ok(Self {
            profile,
            deployment: authority.deployment,
            checked_pins: pins.iter().map(|p| (p.path, p.digest.clone())).collect(),
            project_bytes: target.ok_or(refuse("project missing"))?,
            source_bytes: source.ok_or(refuse("source missing"))?,
            voltage: v.ok_or(refuse("voltage missing"))?,
            current: a.ok_or(refuse("current missing"))?,
        })
    }
    /// Catalog pin, exposed only after every archived file has been read and checked.
    /// No filesystem lookups or path-derived authority at display time.
    pub fn checked_digest(&self, key: &str) -> Option<&str> {
        self.checked_pins
            .iter()
            .find(|(p, _)| *p == key)
            .map(|(_, d)| d.as_str())
    }
    /// Captured verified bytes, not paths to reopen.
    pub fn project_bytes(&self) -> &[u8] {
        &self.project_bytes
    }
    pub fn source_bytes(&self) -> &[u8] {
        &self.source_bytes
    }
    fn view<'a, Q: Quantity>(&self, b: &'a [u8]) -> io::Result<DisplaySeries<'a, Q>> {
        let series = Series::<Q>::parse(b).map_err(|_| refuse("typed projection rejected"))?;
        let count = match self.profile {
            Case::Rc => 201,
            Case::Rlc => 3001,
        };
        if series.samples().len() != count {
            return Err(refuse("unexpected sample count"));
        }
        Ok(DisplaySeries {
            profile: self.profile,
            deployment: self.deployment,
            series,
            csv: b,
        })
    }
    pub fn voltage(&self) -> io::Result<DisplaySeries<'_, Voltage>> {
        self.view(&self.voltage)
    }
    pub fn current(&self) -> io::Result<DisplaySeries<'_, Current>> {
        self.view(&self.current)
    }
}
