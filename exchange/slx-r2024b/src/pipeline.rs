#[path = "pipeline/auxiliary.rs"]
mod aux;
mod container;
mod native;
mod opc_token;
mod wire;
mod wire_expected;

#[cfg(test)]
mod tests;

use std::io::{Cursor, Read, Seek};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Profile {
    Legacy18,
    Windows20,
    Windows20Graph,
}
impl Profile {
    fn windows20(self) -> bool {
        matches!(self, Self::Windows20 | Self::Windows20Graph)
    }
}
pub const WINDOWS20_PROFILE: &str = "r2024b-windows20-passive-v1";
pub const WINDOWS20_GRAPH_PROFILE: &str = "r2024b-windows20-scalar-graph-v2";

// This is minted only after one carrier completes all structural and semantic checks.
struct CheckedChain {
    scalar: aux::ScalarSystem,
    // Only the separately selected profile binds the full original archive.
    source_sha256: Option<String>,
}
pub const IGNORED: [&str; 5] = [
    "metadata/coreProperties.xml",
    "metadata/mwcoreProperties.xml",
    "metadata/mwcorePropertiesExtension.xml",
    "simulink/ScheduleEditor.xml",
    "simulink/windowsInfo.xml",
];
fn wire(e: wire::Error) -> String {
    format!("P_SLX_{} {} {} at byte {}", e.class, e.part, e.reason, e.at)
}
fn auxiliary(e: aux::Reject<'_>) -> String {
    format!("P_SLX_PROFILE {} {}", e.part, e.reason)
}
fn checked_system(
    reader: &mut (impl Read + Seek),
    len: u64,
    profile: Profile,
) -> Result<Vec<u8>, String> {
    let mut c = container::bind_profile(reader, len, profile).map_err(|e| e.to_string())?;
    let [types, root] = c.read_package().map_err(|e| e.to_string())?;
    let pkg = wire::check_package_profile(&types, &root, profile).map_err(wire)?;
    let [drels, crels, diagram, info, release] = c.read_links().map_err(|e| e.to_string())?;
    let _links = wire::check_link_tables(pkg, &drels, &crels).map_err(wire)?;
    // Match unique source-owner System Ref and active config bindings before reading target bodies.
    aux::diagram_profile(&diagram, profile).map_err(auxiliary)?;
    aux::config_info(&info).map_err(auxiliary)?;
    aux::release(&release).map_err(auxiliary)?;
    let [system, config, defaults, dictionary, schedule, interface] =
        c.read_model().map_err(|e| e.to_string())?;
    aux::config_profile(&config, profile).map_err(auxiliary)?;
    aux::defaults(&defaults).map_err(auxiliary)?;
    aux::dictionary(&dictionary).map_err(auxiliary)?;
    aux::schedule(&schedule).map_err(auxiliary)?;
    aux::interface_profile(&interface, profile).map_err(auxiliary)?;
    if profile.windows20() {
        let [thumbnail, hdl] = c.read_passive().map_err(|e| e.to_string())?;
        aux::hdl(&hdl).map_err(auxiliary)?;
        ruat_slx_members::validate_fixed_thumbnail(&thumbnail)
            .map_err(|fault| format!("P_SLX_PROFILE metadata/thumbnail.png {fault:?}"))?;
    }
    Ok(system)
}
pub fn import(reader: &mut (impl Read + Seek), len: u64) -> Result<String, String> {
    let system = checked_system(reader, len, Profile::Legacy18)?;
    let scalar = aux::scalar_system(&system).map_err(|reject| {
        // Explain only a refusal already made by the strict importer. A read-only
        // classification cannot authorize import or override any other failure.
        if reject.reason == "unexpected-model-affecting-record"
            && let Ok(report) = aux::inspect_system(&system)
            && report.wires.map(|wire| (wire.src.sid, wire.dst.sid)) == [(1, 2), (2, 3)]
            && let Some(block) = report.nodes.iter().find(|node| node.sid == 2 && !node.kind_supported)
        {
            return format!(
                "{}; unsupported-block SID={} name={} type={} in this profile; run ruat-slx-r2024b inspect INPUT.slx to view original connections",
                auxiliary(reject), block.sid, block.name, block.kind
            );
        }
        auxiliary(reject)
    })?;
    // The exact release, empty default-bearing/dictionary/scheduler profile, and static
    // port/interface profile above authorize the documented omitted Port=1 and
    // multiplication defaults for this scalar chain only. No runtime objects are restored.
    native::encode(&CheckedChain {
        scalar,
        source_sha256: None,
    })
}

#[derive(Debug, Eq, PartialEq)]
pub struct Inspection {
    pub nodes: [InspectNode; 3],
    pub wires: [DirectWire; 2],
}
#[derive(Debug, Eq, PartialEq)]
pub struct InspectNode {
    pub sid: u32,
    pub name: String,
    pub kind: String,
    pub kind_supported: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DirectPort {
    pub sid: u32,
    pub port: u32,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DirectWire {
    pub src: DirectPort,
    pub dst: DirectPort,
}

/// Strict read-only inspection of the approved scalar profile. No target is generated.
pub fn inspect(reader: &mut (impl Read + Seek), len: u64) -> Result<Inspection, String> {
    let system = checked_system(reader, len, Profile::Legacy18)?;
    aux::inspect_system(&system).map_err(|e| {
        if e.reason.starts_with("wire-") {
            format!("P_SLX_CONNECTIVITY {} {}", e.part, e.reason)
        } else {
            auxiliary(e)
        }
    })
}

/// Opt-in fixed R2024b Windows passive witness profile. Cannot silently fall back
/// to the legacy profile or treat an unknown block as a runnable model.
/// The complete unchanged archive bytes bind the new engineering source.
pub fn import_windows20(bytes: &[u8]) -> Result<String, String> {
    let system = checked_system(
        &mut Cursor::new(bytes),
        bytes.len() as u64,
        Profile::Windows20,
    )?;
    let scalar = aux::scalar_system_profile(&system, Profile::Windows20).map_err(auxiliary)?;
    native::encode(&CheckedChain {
        scalar,
        source_sha256: Some(windows20_source_sha256(bytes)),
    })
}

/// Read-only validation of this exact passive source chain; no unknown-block
/// semantic inference and no model construction.
pub fn inspect_windows20(bytes: &[u8]) -> Result<Inspection, String> {
    let system = checked_system(
        &mut Cursor::new(bytes),
        bytes.len() as u64,
        Profile::Windows20,
    )?;
    aux::scalar_system_profile(&system, Profile::Windows20).map_err(auxiliary)?;
    Ok(Inspection {
        nodes: [
            ("Constant", "Constant"),
            ("Gain", "Gain"),
            ("Out1", "Outport"),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (name, kind))| InspectNode {
            sid: i as u32 + 1,
            name: name.into(),
            kind: kind.into(),
            kind_supported: true,
        })
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "P_SLX_PROFILE inspection-role-count")?,
        wires: [
            DirectWire {
                src: DirectPort { sid: 1, port: 1 },
                dst: DirectPort { sid: 2, port: 1 },
            },
            DirectWire {
                src: DirectPort { sid: 2, port: 1 },
                dst: DirectPort { sid: 3, port: 1 },
            },
        ],
    })
}

pub fn windows20_source_sha256(bytes: &[u8]) -> String {
    ruat::content_digest::sha256(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Verified, separately selected closed stateless source graph. Output bits
/// are a mathematical proof, not a recorded run or independent reference.
#[derive(Debug, Eq, PartialEq)]
pub struct GraphInspection {
    pub source_sha256: String,
    pub nodes: Vec<InspectNode>,
    pub wires: Vec<DirectWire>,
    pub exact_math_out1_bits: u64,
}
#[derive(Debug, Eq, PartialEq)]
pub struct GraphImportResult {
    pub model: String,
    pub inspection: GraphInspection,
}
fn graph_report(proof: &aux::GraphProof, source_sha256: String) -> GraphInspection {
    GraphInspection {
        source_sha256,
        nodes: proof
            .nodes
            .iter()
            .map(|n| InspectNode {
                sid: n.sid,
                name: n.name.clone(),
                kind: n.kind.source_kind().into(),
                kind_supported: true,
            })
            .collect(),
        wires: proof.wires.clone(),
        exact_math_out1_bits: proof.exact_output.value().to_bits(),
    }
}
pub fn inspect_windows20_graph(bytes: &[u8]) -> Result<GraphInspection, String> {
    let system = checked_system(
        &mut Cursor::new(bytes),
        bytes.len() as u64,
        Profile::Windows20Graph,
    )?;
    let proof = aux::parse_graph_v2(&system).map_err(auxiliary)?;
    Ok(graph_report(&proof, windows20_source_sha256(bytes)))
}
pub fn import_windows20_graph(bytes: &[u8]) -> Result<GraphImportResult, String> {
    let system = checked_system(
        &mut Cursor::new(bytes),
        bytes.len() as u64,
        Profile::Windows20Graph,
    )?;
    let proof = aux::parse_graph_v2(&system).map_err(auxiliary)?;
    let inspection = graph_report(&proof, windows20_source_sha256(bytes));
    let model = native::encode_graph(&proof, &inspection.source_sha256)?;
    Ok(GraphImportResult { model, inspection })
}
