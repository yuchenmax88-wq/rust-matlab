//! View of an *external* synthetic recording alongside its certified target
//! container. Only the ingress authority can produce the required Recording.
//! The project is not a waveform producer/consumer in this operation.
use ruat::{
    engineering_project::{Asset, EngineeringProject, ModelKind, SourceAssets},
    graph::Port,
    physics::Physics,
    report::quote,
};
use ruat_recorded_scalar_probe::Quantity;
use ruat_recording_ingress::{Case, DisplaySeries, Recording};
use sha2::{Digest, Sha256};
use std::io;

fn bad(s: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, s)
}
fn text(b: &[u8], cap: usize) -> io::Result<&str> {
    if b.is_empty() || b.len() > cap {
        return Err(bad("profile byte limit"));
    }
    std::str::from_utf8(b).map_err(|_| bad("invalid UTF-8"))
}
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}

struct Target {
    block_count: usize,
    sink_id: String,
    sink_unit: String,
}
fn inspect_target(b: &[u8]) -> io::Result<Target> {
    let a = SourceAssets::decode(text(b, 4096)?).map_err(|_| bad("invalid target framing"))?;
    if a.iter().count() != 1
        || !a
            .get(Asset::Model)
            .is_some_and(|m| ModelKind::detect(m) == Ok(ModelKind::Graph))
    {
        return Err(bad("target must contain only a graph model"));
    }
    let p = EngineeringProject::compile(a).map_err(|_| bad("target failed native inspection"))?;
    let g = p.graph().ok_or_else(|| bad("missing graph"))?;
    let mut sinks = g.waveform_descriptions();
    let s = sinks.next().ok_or_else(|| bad("no sink"))?;
    let count = g.blocks().count();
    if sinks.next().is_some()
        || count != 3
        || s.kind != "scope"
        || s.id != "y"
        || s.unit != "V"
        || s.inputs.as_slice() != [Port::real("V").map_err(|_| bad("invalid scope unit"))?]
        || !s.outputs.is_empty()
    {
        return Err(bad("unexpected graph port profile"));
    }
    Ok(Target {
        block_count: count,
        sink_id: s.id.clone(),
        sink_unit: s.unit.clone(),
    })
}
fn inspect_source(b: &[u8]) -> io::Result<()> {
    let s = text(b, 4096)?;
    if s.lines().next() != Some("ruat-physics 1") {
        return Err(bad("unsupported physics source"));
    }
    // Native syntax/topology parsing only. No simulate/solve or model outputs.
    Physics::parse(s).map_err(|_| bad("invalid native physics deck"))?;
    let mut caps = s
        .lines()
        .map(|l| l.split('#').next().unwrap_or("").split_whitespace())
        .filter(|w| w.clone().next() == Some("capacitor"));
    let c = caps
        .next()
        .ok_or_else(|| bad("missing capture capacitor"))?;
    if !c.take(4).eq(["capacitor", "C", "N2", "G"]) || caps.next().is_some() {
        return Err(bad("capture branch or orientation mismatch"));
    }
    Ok(())
}
#[derive(Clone, Copy)]
pub enum Channel {
    Voltage,
    Current,
}
pub struct View<'a> {
    receipt: String,
    rows: &'a [u8],
}
impl<'a> View<'a> {
    pub fn receipt(&self) -> &str {
        &self.receipt
    }
    pub fn csv(&self) -> &'a [u8] {
        self.rows
    }
    pub fn open(rec: &'a Recording, ch: Channel) -> io::Result<Self> {
        let target = inspect_target(rec.project_bytes())?;
        inspect_source(rec.source_bytes())?;
        match ch {
            Channel::Voltage => Self::build(rec, target, rec.voltage()?, "Vc_V"),
            Channel::Current => Self::build(rec, target, rec.current()?, "IC_A"),
        }
    }
    fn build<Q: Quantity>(
        rec: &Recording,
        t: Target,
        series: DisplaySeries<'a, Q>,
        column: &str,
    ) -> io::Result<Self> {
        let (branch, from, to, kind, unit) = series.endpoint();
        let (issuer, revision, catalog_sha) = series.admission();
        let case = match series.profile() {
            Case::Rc => "rc",
            Case::Rlc => "rlc",
        };
        let count = series.samples().samples().len();
        let rows = series.bytes();
        let receipt = format!(
            concat!(
                r#"{{"schema":"ruat-project-recording-view/1","case":{},"role":"synthetic-external-display-only","#,
                r#""admission":{{"issuer":{},"revision":{},"catalog_sha256":{}}},"#,
                r#""project":{{"file":"target.ruaw","sha256":{},"model":"ruat-graph 1","blocks":{},"sink":{{"id":{},"kind":"scope","direction":"input","index_zero_based":0,"width":1,"unit":{}}}}},"#,
                r#""source":{{"file":"source.physics","sha256":{},"format":"ruat-physics 1","branch":{},"from":{},"to":{},"raw_column":{},"kind":{},"unit":{}}},"#,
                r#""row_stream":{{"format":"csv-original","axis":"time_s","samples":{},"bytes":{},"sha256":{}}},"#,
                r#""graph_binding":null,"aligned":false,"compared":false,"review":{},"numerical_status":{}}}"#
            ),
            quote(case),
            quote(issuer),
            revision,
            quote(catalog_sha),
            quote(&hash(rec.project_bytes())),
            t.block_count,
            quote(&t.sink_id),
            quote(&t.sink_unit),
            quote(&hash(rec.source_bytes())),
            quote(branch),
            quote(from),
            quote(to),
            quote(column),
            quote(kind),
            quote(unit),
            count,
            rows.len(),
            quote(&hash(rows)),
            quote(series.review()),
            quote(series.status())
        );
        Ok(Self { receipt, rows })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const TARGET: &[u8] = include_bytes!("../../studied/g305multi/rc/target.ruaw");
    const SOURCE: &[u8] = include_bytes!("../../studied/g305multi/rc/source.physics");
    #[test]
    fn native_read_only_shape() {
        let s = inspect_target(TARGET).unwrap();
        assert_eq!(
            (s.block_count, s.sink_id.as_str(), s.sink_unit.as_str()),
            (3, "y", "V")
        );
        assert!(inspect_source(SOURCE).is_ok())
    }
    #[test]
    fn refusal_before_compilation() {
        for b in [
            &b""[..],
            b"ruat-workbench 9\n",
            b"ruat-workbench 1\nend\n",
            b"ruat-workbench 1\nmodel 11\nruat-graph 1\nend\n",
            &[b'x'; 4097],
            &[0x80],
        ] {
            assert!(inspect_target(b).is_err())
        }
    }
    #[test]
    fn no_evidence_or_reassignment() {
        let raw = text(TARGET, 4096).unwrap();
        for s in [
            raw.replace("end\n", "view 4\nfake\nend\n"),
            raw.replace(" y", " z"),
            raw.replace("scope V", "scope A"),
            raw.replace("wire u triple", "wire u broken"),
        ] {
            assert!(inspect_target(s.as_bytes()).is_err())
        }
    }
    #[test]
    fn source_is_not_only_a_label() {
        let raw = text(SOURCE, 4096).unwrap();
        for s in [
            raw.replace("C N2 G", "C G N2"),
            raw.replace("capacitor C", "capacitor X"),
            raw.replace("20 ohm", "20 V"),
            raw.replace("ruat-physics 1", "ruat-physics 8"),
        ] {
            assert!(inspect_source(s.as_bytes()).is_err())
        }
    }
}

pub mod port_link;
