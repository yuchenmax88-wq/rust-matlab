//! Read-only result form of a locked native feedback project. It is self-contained.
//! Numeric workspace snapshots have no units by themselves. This envelope binds
//! their units, roles and orientation to the exact source before any export.
use super::{ClosedProject, LIMIT, SMALL, encode_assets, field};
use crate::{
    Matrix, Result, Trace, Waveforms, Workspace,
    engineering_project::{CheckReport, Computation},
    report::quote,
};
pub mod comparison;
mod identity;
pub use identity::seal;
const FORMAT: &str = "ruat-sampled-feedback 2";
const META_LIMIT: usize = 1024 * 1024;
const V2_LIMIT: usize = LIMIT + SMALL + META_LIMIT + Workspace::FILE_LIMIT + 1024;
pub const RESULT_LIMIT: usize = V2_LIMIT + 8192;
pub struct ResultProject<'a> {
    identity: Option<String>,
    source: &'a str,
    selection: &'a str,
    metadata: &'a str,
    workspace: &'a str,
}
fn compute(source: &str, sel: &str) -> Result<(String, String, Waveforms)> {
    if sel.len() > SMALL {
        return Err("C18_LIMIT view too large".into());
    }
    let p = ClosedProject::open(source)?;
    let (plant, controller) = p.compile()?;
    let (wave, cols) = plant.capture(controller, sel)?;
    let mut ws = Workspace::default();
    let n = wave.time().len();
    ws.insert("time_s", Matrix::new(n, 1, wave.time().to_vec())?)?;
    for tr in wave.channels() {
        ws.insert(&tr.name, Matrix::new(n, 1, tr.values.clone())?)?;
    }
    // Binding versions + graph + lock stay as original bytes. Inspect includes
    // exact revisions/review/conditions and the oriented physical-field map.
    let source_crc = super::native_physics::crc(source.as_bytes());
    let sel_crc = super::native_physics::crc(sel.as_bytes());
    let meta = format!(
        r#"{{"schema":"ruat-native-result/1","numerical_status":"unchecked","source_container":"ruat-sampled-feedback 1","source_crc32":"{source_crc:08x}","selection_crc32":"{sel_crc:08x}","workspace_format":"ruat-workspace 1","solver":"native-unified-dense-be-zoh-1","time_unit":"s","knots":{n},"sampling":"explicit native knots; before/after ordered events; sampled-input and command retain actual graph holds","channels":{cols},"physics_lock":{},"graph":{},"bindings":{}}}"#,
        p.plant.inspect()?,
        quote(p.graph),
        quote(p.bindings)
    );
    let snap = ws.encode();
    if meta.len() > META_LIMIT || snap.len() > Workspace::FILE_LIMIT {
        return Err("C18_LIMIT result asset too large".into());
    }
    Ok((meta, snap, wave))
}
pub fn capture(source: &str, sel: &str) -> Result<String> {
    let (meta, snap, _) = compute(source, sel)?;
    Ok(encode_assets(
        FORMAT,
        [
            ("source-project", source),
            ("selection", sel),
            ("native-run", &meta),
            ("result-workspace", &snap),
        ],
    ))
}
impl<'a> ResultProject<'a> {
    /// Framing only: never execute on open. Consumers must call recheck before
    /// accessing the payload. A branch override, file path or script is never read.
    pub fn open(raw: &'a str) -> Result<Self> {
        if raw.starts_with(identity::MAGIC) {
            return identity::open(raw);
        }
        Self::old(raw)
    }
    fn old(raw: &'a str) -> Result<Self> {
        if raw.len() > V2_LIMIT {
            return Err("C18_LIMIT result too large".into());
        }
        let mut r = raw
            .strip_prefix(FORMAT)
            .and_then(|s| s.strip_prefix('\n'))
            .ok_or("C18_FORMAT expected feedback result version 2")?;
        let source = field(&mut r, "source-project", LIMIT)?;
        let selection = field(&mut r, "selection", SMALL)?;
        let metadata = field(&mut r, "native-run", META_LIMIT)?;
        let workspace = field(&mut r, "result-workspace", Workspace::FILE_LIMIT)?;
        if r != "end\n" {
            return Err("C18_FORMAT extra result content".into());
        }
        Ok(Self {
            identity: None,
            source,
            selection,
            metadata,
            workspace,
        })
    }
    // Called only after successful identity and numerical replay checks.
    fn recovered_source(&self, role: &str) -> Result<&'a str> {
        match role {
            "source-project" => Ok(self.source),
            "selection" => Ok(self.selection),
            "workspace" => Ok(self.workspace),
            "native-run-metadata" => Ok(self.metadata),
            _ => {
                let p = ClosedProject::open(self.source)?;
                let (deck, lock) = p.plant.original_deck_and_lock();
                match role {
                    "locked-plant" => Ok(p.nested),
                    "physical-database" => Ok(p.plant.database_bytes()),
                    "native-physics" => Ok(deck),
                    "physical-bindings" => Ok(lock),
                    "native-controller" => Ok(p.graph),
                    "closed-loop-bindings" => Ok(p.bindings),
                    _ => Err("C21_ROLE unknown or unavailable source role".into()),
                }
            }
        }
    }
    /// Return a single original asset, without executing a stored script.
    /// The simulation is intentionally replayed; its unchecked status survives.
    pub fn recover_source(raw: &'a str, pin: &str, role: &str) -> Result<(&'a str, u8)> {
        let p = Self::open(raw)?;
        p.require_pin(pin)?;
        let (run, _) = p.recheck()?;
        let bytes = p.recovered_source(role)?;
        Ok((bytes, run.exit()))
    }
    pub fn recheck(&self) -> Result<(Computation, &'a str)> {
        let (meta, expected, witness) = compute(self.source, self.selection)?;
        if self.metadata != meta {
            return Err("C18_METADATA metadata differs from locked source replay".into());
        }
        if self.workspace != expected {
            return Err("C18_WORKSPACE saved samples differ from replay".into());
        }
        // Deliberately rebuild Waveforms from the saved native workspace, not the
        // in-memory trajectory used above as its replay witness.
        let ws = Workspace::parse(self.workspace)?;
        let get = |key: &str| -> Result<Vec<f64>> {
            let m = ws
                .variables()
                .get(key)
                .ok_or("C18_WORKSPACE missing channel")?;
            if m.imaginary().is_some() || m.dims() != (witness.time().len(), 1) {
                return Err("C18_WORKSPACE expected real column on common knots".into());
            }
            Ok(m.real().values().to_vec())
        };
        let channels = witness
            .channels()
            .iter()
            .map(|tr| {
                Ok(Trace {
                    name: tr.name.clone(),
                    unit: tr.unit.clone(),
                    values: get(&tr.name)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok((
            Computation {
                waves: Waveforms::new(get("time_s")?, channels)?,
                engine_result: meta,
                point_checks: "unchecked",
                independent: CheckReport::unchecked(),
            },
            self.workspace,
        ))
    }
}
