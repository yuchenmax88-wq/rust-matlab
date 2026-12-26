//! An explicit, read-only observation relationship. A declared relation is
//! never an instruction to connect signals, overwrite a wire or run a model.
use super::{bad, hash, inspect_source, text};
use ruat::{
    engineering_project::{Asset, EngineeringProject, ModelKind, SourceAssets},
    graph::Port,
    graph_document::{GraphDocument, PortId},
    report::quote,
};
use ruat_recorded_scalar_probe::{Quantity, Series};
use ruat_recording_ingress::{Case, DisplaySeries, Recording};
use sha2::{Digest, Sha256};
use std::io;

const FIELDS: [&str; 20] = [
    "revision",
    "purpose",
    "catalog",
    "case",
    "capture_project",
    "source",
    "component",
    "channel",
    "quantity",
    "unit",
    "shape",
    "csv",
    "sample_axis",
    "axis_rule",
    "samples",
    "graph_project",
    "driver",
    "sink",
    "nominal_step_s",
    "horizon_s",
];
// Separate from the original recording authority. Only these two synthetic
// author declarations, not their digest fields alone, authorize an association.
const VOLTAGE: &str = "cd7a2dc883dc4006e4c676f2a2fa35e87c0b2f2ab67380b95d3edc8c76b85ff8";
const CURRENT: &str = "de82a1fa7b8e576a45cbacb2219af3ea6855ded9c14040b1846b8de142748aef";
type Fields<'a> = [&'a str; 20];
fn fields(bytes: &[u8]) -> io::Result<Fields<'_>> {
    let s = text(bytes, 2048)?;
    let lines = s.strip_suffix('\n').ok_or(bad("link final LF"))?;
    let mut it = lines.split('\n');
    if it.next() != Some("RUAT-OBSERVATION-LINK\t1") {
        return Err(bad("link version"));
    }
    let mut f = [""; 20];
    for (i, k) in FIELDS.iter().enumerate() {
        let (key, v) = it
            .next()
            .and_then(|x| x.split_once('\t'))
            .ok_or(bad("missing link field"))?;
        if key != *k || v.is_empty() || !v.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(bad("link key/order/value"));
        }
        f[i] = v;
    }
    if it.next().is_some() {
        return Err(bad("extra link field"));
    }
    Ok(f)
}
struct Profile {
    quantity: &'static str,
    unit: &'static str,
    column: &'static str,
    driver: &'static str,
    sink: &'static str,
}
const V: Profile = Profile {
    quantity: "voltage",
    unit: "V",
    column: "Vc_V",
    driver: "vc_state",
    sink: "cap_voltage",
};
const I: Profile = Profile {
    quantity: "current",
    unit: "A",
    column: "IC_A",
    driver: "ic_state",
    sink: "cap_current",
};
fn graph(project: &[u8], p: &Profile, dt: &str, end: &str) -> io::Result<()> {
    let src =
        SourceAssets::decode(text(project, 4096)?).map_err(|_| bad("native project framing"))?;
    let m = src
        .get(Asset::Model)
        .ok_or(bad("missing native graph asset"))?;
    if src.iter().count() != 1 || ModelKind::detect(m) != Ok(ModelKind::Graph) {
        return Err(bad("graph-only project required"));
    }
    let doc = GraphDocument::import_graph(m).map_err(|_| bad("native graph document"))?;
    if doc.time() != Some((dt, end)) || doc.solver() != Some(&["rk4".to_string()]) {
        return Err(bad("graph clock/method"));
    }
    let sink = doc
        .nodes()
        .find(|n| n.name == p.sink && n.kind == "scope" && n.unit == p.unit)
        .ok_or(bad("missing observation input"))?;
    let driver = doc
        .nodes()
        .find(|n| n.name == p.driver && n.kind == "state_space" && n.unit == p.unit)
        .ok_or(bad("missing observation driver"))?;
    let at = PortId::input(sink.id, 0);
    let mut wires = doc.connections().filter(|c| c.to == at);
    if !wires
        .next()
        .is_some_and(|c| c.from == PortId::output(driver.id, 0))
        || wires.next().is_some()
    {
        return Err(bad("native graph wire mismatch"));
    }
    let built = EngineeringProject::compile(src).map_err(|_| bad("native graph compile"))?;
    let d = built
        .graph()
        .and_then(|g| g.waveform_descriptions().find(|s| s.id == p.sink))
        .ok_or(bad("native observable not found"))?;
    let want = Port::real(p.unit).map_err(|_| bad("quantity type"))?;
    if d.kind != "scope"
        || d.unit != p.unit
        || d.inputs.as_slice() != [want]
        || !d.outputs.is_empty()
    {
        return Err(bad("compiled input direction/shape/type"));
    }
    Ok(())
}
fn clock<Q: Quantity>(s: &Series<'_, Q>, step: &str, end: &str, n: usize) -> io::Result<String> {
    let (dt, stop) = (
        step.parse::<f64>().map_err(|_| bad("dt"))?,
        end.parse::<f64>().map_err(|_| bad("end"))?,
    );
    if n != 201
        || s.samples().len() != n
        || dt.to_bits() != 0.00002f64.to_bits()
        || stop.to_bits() != 0.004f64.to_bits()
    {
        return Err(bad("supported clock profile"));
    }
    let mut h = Sha256::new();
    for (i, sample) in s.samples().iter().enumerate() {
        let t = sample.time().text();
        let expected = (i as f64 * dt).min(stop);
        if t.parse::<f64>().map_err(|_| bad("time token"))?.to_bits() != expected.to_bits() {
            return Err(bad("original axis differs from nominal graph tick"));
        }
        h.update(t.as_bytes());
        h.update(b"\n");
    }
    Ok(format!("{:x}", h.finalize()))
}
pub struct Inspection<'a> {
    receipt: String,
    rows: &'a [u8],
}
impl<'a> Inspection<'a> {
    pub fn receipt(&self) -> &str {
        &self.receipt
    }
    pub fn csv(&self) -> &'a [u8] {
        self.rows
    }
    pub fn open(rec: &'a Recording, project: &[u8], link: &[u8]) -> io::Result<Self> {
        let f = fields(link)?;
        let pin = hash(link);
        match pin.as_str() {
            VOLTAGE => inspect(rec, project, &f, &V, rec.voltage()?, &pin),
            CURRENT => inspect(rec, project, &f, &I, rec.current()?, &pin),
            _ => Err(bad("link not in the synthetic observation deployment")),
        }
    }
}
fn inspect<'a, Q: Quantity>(
    r: &Recording,
    project: &[u8],
    f: &Fields<'_>,
    p: &Profile,
    s: DisplaySeries<'a, Q>,
    pin: &str,
) -> io::Result<Inspection<'a>> {
    if s.profile() != Case::Rc || s.review() != "pending" || s.status() != "unchecked" {
        return Err(bad("RC observation scope"));
    }
    let (issuer, revision, catalog) = s.admission();
    let (branch, from, to, kind, unit) = s.endpoint();
    if (branch, from, to, kind, unit) != ("C", "N2", "G", p.quantity, p.unit) {
        return Err(bad("physical endpoint mismatch"));
    }
    inspect_source(r.source_bytes())?;
    graph(project, p, f[18], f[19])?;
    let orig = hash(r.project_bytes());
    let source = hash(r.source_bytes());
    let dest = hash(project);
    let csv = hash(s.bytes());
    let axis = clock(s.samples(), f[18], f[19], 201)?;
    let drv = format!("{}:out:0", p.driver);
    let sink = format!("{}:in:0", p.sink);
    let expected = [
        "1",
        "read-only-observation",
        catalog,
        "rc",
        &orig,
        &source,
        "capacitor:C:N2:G",
        p.column,
        p.quantity,
        p.unit,
        "real-scalar",
        &csv,
        &axis,
        "binary64-index-times-step-clamped-end-seconds",
        "201",
        &dest,
        &drv,
        &sink,
        "0.00002",
        "0.004",
    ];
    if orig == dest || *f != expected {
        return Err(bad(
            "declared link differs from physical/graph/sample identity",
        ));
    }
    let receipt = format!(
        concat!(
            r#"{{"schema":"ruat-observation-link-inspection/1","relation":"read-only-observation","binding_revision":1,"binding_sha256":{},"capture_catalog":{{"issuer":{},"revision":{},"sha256":{}}},"#,
            r#""capture_case":"rc","capture_project_sha256":{},"source":{{"sha256":{},"kind":"capacitor","id":"C","from":"N2","to":"G","column":{},"quantity":{},"unit":{},"shape":"real-scalar"}},"#,
            r#""observer":{{"project_sha256":{},"driver":{},"driver_direction":"output","driver_port":0,"scope":{},"scope_direction":"input","scope_port":0,"width":1,"unit":{}}},"#,
            r#""row_stream":{{"format":"original-csv","sha256":{},"bytes":{},"samples":201,"axis_sha256":{},"axis_unit":"s","nominal_step_s":"0.00002","horizon_s":"0.004","recorded_axis_matches_declared_grid":true}},"#,
            r#""injects_signal":false,"executed":false,"aligned":false,"compared":false,"review":"pending","numerical_status":"unchecked"}}"#
        ),
        quote(pin),
        quote(issuer),
        revision,
        quote(catalog),
        quote(&orig),
        quote(&source),
        quote(p.column),
        quote(p.quantity),
        quote(p.unit),
        quote(&dest),
        quote(p.driver),
        quote(p.sink),
        quote(p.unit),
        quote(&csv),
        s.bytes().len(),
        quote(&axis)
    );
    Ok(Inspection {
        receipt,
        rows: s.bytes(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruat_recorded_scalar_probe::Voltage;
    use ruat_recording_ingress::AuthorizedCatalog;
    use std::path::Path;
    const PROJECT: &[u8] = include_bytes!("../tests/links/matched-rc.ruaw");
    const LINK: &[u8] = include_bytes!("../tests/links/voltage.link");
    const CSV: &str = include_str!("../../studied/g305multi/rc/voltage.csv");
    fn rec() -> Recording {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let auth = AuthorizedCatalog::load(&base.join("authority/catalog-v2.tsv")).unwrap();
        Recording::open(&auth, &base.join("studied/g305multi/rc"), Case::Rc).unwrap()
    }
    #[test]
    fn all_descriptor_fields_have_independent_semantic_checks() {
        let r = rec();
        let f = fields(LINK).unwrap();
        assert!(inspect(&r, PROJECT, &f, &V, r.voltage().unwrap(), VOLTAGE).is_ok());
        let other = [
            "2",
            "inject-and-run",
            "different",
            "rlc",
            "previous",
            "different-source",
            "capacitor:C:G:N2",
            "VN2_V",
            "potential-alias",
            "mV",
            "vector:1",
            "csv2",
            "axis2",
            "linear-interpolation",
            "200",
            "different-project",
            "drive:out:0",
            "supply_voltage:in:0",
            "0.0002",
            "0.04",
        ];
        for (i, v) in other.iter().enumerate() {
            let mut g = f;
            g[i] = v;
            assert!(
                inspect(&r, PROJECT, &g, &V, r.voltage().unwrap(), VOLTAGE).is_err(),
                "{}",
                FIELDS[i]
            )
        }
        assert!(inspect(&r, PROJECT, &f, &V, r.current().unwrap(), VOLTAGE).is_err());
    }
    #[test]
    fn wire_and_port_not_inferred_from_same_unit() {
        let a = SourceAssets::decode(std::str::from_utf8(PROJECT).unwrap()).unwrap();
        let base = a.get(Asset::Model).unwrap();
        for (from, to) in [
            ("wire vc_state cap_voltage", "wire drive cap_voltage"),
            ("block cap_voltage scope V", "block cap_voltage display V"),
            ("block cap_voltage scope V", "block cap_voltage scope A"),
            ("wire vc_state cap_voltage", "wire vc_state cap_voltage.1"),
            (
                "wire vc_state cap_voltage",
                "wire vc_state cap_voltage\nwire drive cap_voltage",
            ),
            ("time 0.00002 0.004", "time 0.0002 0.004"),
        ] {
            let bytes = SourceAssets::new(base.replace(from, to)).unwrap().encode();
            assert!(
                graph(bytes.as_bytes(), &V, "0.00002", "0.004").is_err(),
                "{to}"
            );
        }
    }
    #[test]
    fn nominal_ticks_and_exact_axis_lexemes_are_separate() {
        let a = Series::<Voltage>::parse(CSV.as_bytes()).unwrap();
        let axis = clock(&a, "0.00002", "0.004", 201).unwrap();
        assert_eq!(
            axis,
            "ca62ac1ef13390dc3b2677b496389b5306f69f0e31d5cf6cd5415dd735a55539"
        );
        let wrong = CSV.replacen("\n0.00002,", "\n0.000021,", 1);
        assert!(
            clock(
                &Series::<Voltage>::parse(wrong.as_bytes()).unwrap(),
                "0.00002",
                "0.004",
                201
            )
            .is_err()
        );
        let same_numeric = CSV.replacen("\n0.00002,", "\n0.0000200,", 1);
        assert_ne!(
            clock(
                &Series::<Voltage>::parse(same_numeric.as_bytes()).unwrap(),
                "0.00002",
                "0.004",
                201
            )
            .unwrap(),
            axis
        );
    }
    #[test]
    fn trusted_observer_fixture_against_closed_form_without_recording() {
        // Only this deliberately authored, compiled-in fixture runs in this test.
        // No imported graph, recording, or user source is executed by the inspector.
        let p = EngineeringProject::compile(
            SourceAssets::decode(std::str::from_utf8(PROJECT).unwrap()).unwrap(),
        )
        .unwrap();
        let run = p.graph().unwrap().run().unwrap();
        assert_eq!(run.waves.time().len(), 201);
        let find = |name: &str| {
            run.waves
                .channels()
                .iter()
                .find(|c| c.name == name)
                .unwrap()
        };
        let mut v = 0.0_f64;
        let mut a = 0.0_f64;
        for (i, &t) in run.waves.time().iter().enumerate() {
            let exp = (-1000.0 * t).exp();
            v = v.max((find("cap_voltage").values[i] - (3.0 - 2.5 * exp)).abs());
            a = a.max((find("cap_current").values[i] - 0.125 * exp).abs());
            assert_eq!(find("supply_voltage").values[i], 3.0);
        }
        println!("fixture only: 201 samples, max V={v:e} V, max I={a:e} A");
        assert!(v < 2e-9 && a < 1e-10);
    }
}
