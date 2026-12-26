use super::CheckedChain;
use ruat::{
    engineering_project::{Asset, CanvasCheck, EngineeringProject, SourceAssets},
    graph_document::{Edit, Editor, GraphDocument, NodeId, PortId, Position},
};

fn issue(e: impl std::fmt::Display) -> String {
    format!("P_SLX_NATIVE {e}")
}

pub(super) fn encode(p: &CheckedChain) -> Result<String, String> {
    let (c, g) = if p.source_sha256.is_some() {
        ("Constant", "Gain")
    } else {
        ("C", "G")
    };
    let model = format!(
        "ruat-graph 1\ntime 1 3\nsolver discrete\nblock {c} constant 1 {}\nblock {g} gain 1 {}\nblock Out1 log 1\nwire {c} {g}\nwire {g} Out1\n",
        p.scalar.constant, p.scalar.gain
    );
    let doc = GraphDocument::import_graph(&model).map_err(issue)?;
    let names = doc
        .nodes()
        .map(|n| (n.id, n.name.as_str(), n.kind.as_str()))
        .collect::<Vec<_>>();
    if names
        != [
            (NodeId(1), c, "constant"),
            (NodeId(2), g, "gain"),
            (NodeId(3), "Out1", "log"),
        ]
    {
        return Err(issue("native roles changed"));
    }
    let edges = doc
        .connections()
        .map(|c| (c.from, c.to))
        .collect::<Vec<_>>();
    if edges
        != [
            (PortId::output(NodeId(1), 0), PortId::input(NodeId(2), 0)),
            (PortId::output(NodeId(2), 0), PortId::input(NodeId(3), 0)),
        ]
    {
        return Err(issue("native wiring changed"));
    }
    let mut editor = Editor::new(doc);
    for (i, [x, y, _, _]) in p.scalar.rectangles.into_iter().enumerate() {
        editor
            .apply(Edit::MoveNode {
                id: NodeId(i as u32 + 1),
                position: Position { x, y },
            })
            .map_err(issue)?;
    }
    let doc = editor.into_document();
    let mut source = doc.export_graph().map_err(issue)?;
    if !source.ends_with('\n') {
        source.push('\n');
    }
    source.push_str("# ruat-slx-source-port Out1 sid=3 kind=Outport port=1 native=log\n");
    if let Some(digest) = &p.source_sha256 {
        source.push_str(&format!(
            "# ruat-slx-source-profile {} sha256={}\n",
            super::WINDOWS20_PROFILE,
            digest
        ));
    }
    let mut assets = SourceAssets::new(source).map_err(issue)?;
    assets.insert(Asset::Canvas, doc.encode()).map_err(issue)?;
    let project = EngineeringProject::compile(assets).map_err(issue)?;
    if project.canvas_check() != CanvasCheck::Matched {
        return Err(issue("Model and Canvas differ"));
    }
    Ok(project.encode())
}

/// Project only a graph that passed the new closed mathematical and semantic
/// proof. Uses the same existing GraphDocument, editor and engineering format;
/// no special executor or precomputed output.
pub(super) fn encode_graph(p: &super::aux::GraphProof, digest: &str) -> Result<String, String> {
    use super::aux::NodeKind;
    use std::fmt::Write;
    let mut model = "ruat-graph 1\ntime 1 3\nsolver discrete\n".to_owned();
    for n in &p.nodes {
        let arg = match n.kind {
            NodeKind::Constant(v) | NodeKind::Gain(v) => format!(" {}", v.value()),
            NodeKind::Sum => " ++".into(),
            NodeKind::Outport => String::new(),
        };
        writeln!(model, "block {} {} 1{}", n.name, n.kind.native_kind(), arg).map_err(issue)?;
    }
    let id = |sid| {
        p.nodes
            .iter()
            .position(|n| n.sid == sid)
            .map(|i| NodeId(i as u32 + 1))
            .ok_or_else(|| issue("unmapped source SID"))
    };
    for w in &p.wires {
        let from = &p.nodes[id(w.src.sid)?.0 as usize - 1].name;
        let to = &p.nodes[id(w.dst.sid)?.0 as usize - 1].name;
        writeln!(
            model,
            "wire {}.{} {}.{}",
            from,
            w.src.port - 1,
            to,
            w.dst.port - 1
        )
        .map_err(issue)?;
    }
    let doc = GraphDocument::import_graph(&model).map_err(issue)?;
    let roles = doc
        .nodes()
        .map(|n| (n.id, n.name.as_str(), n.kind.as_str(), n.unit.as_str()))
        .collect::<Vec<_>>();
    let expected = p
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            (
                NodeId(i as u32 + 1),
                n.name.as_str(),
                n.kind.native_kind(),
                "1",
            )
        })
        .collect::<Vec<_>>();
    if roles != expected {
        return Err(issue("native roles changed"));
    }
    let actual_ports = doc.declared_port_counts().collect::<Vec<_>>();
    let expected_ports = p
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            (
                NodeId(i as u32 + 1),
                Some((n.kind.inputs(), n.kind.outputs())),
            )
        })
        .collect::<Vec<_>>();
    if actual_ports != expected_ports {
        return Err(issue("native port signature changed"));
    }
    let actual_edges = doc
        .connections()
        .map(|w| (w.from, w.to))
        .collect::<Vec<_>>();
    let expected_edges = p
        .wires
        .iter()
        .map(|w| {
            Ok((
                PortId::output(id(w.src.sid)?, (w.src.port - 1) as u16),
                PortId::input(id(w.dst.sid)?, (w.dst.port - 1) as u16),
            ))
        })
        .collect::<Result<Vec<_>, String>>()?;
    if actual_edges != expected_edges {
        return Err(issue("native wiring changed"));
    }
    let mut editor = Editor::new(doc);
    for n in &p.nodes {
        let [x, y, _, _] = n.rectangle;
        editor
            .apply(Edit::MoveNode {
                id: id(n.sid)?,
                position: Position { x, y },
            })
            .map_err(issue)?;
    }
    let doc = editor.into_document();
    let mut source = doc.export_graph().map_err(issue)?;
    if !source.ends_with('\n') {
        source.push('\n');
    }
    writeln!(
        source,
        "# ruat-slx-source-profile {} sha256={digest}",
        super::WINDOWS20_GRAPH_PROFILE
    )
    .map_err(issue)?;
    for n in &p.nodes {
        writeln!(
            source,
            "# ruat-slx-source-node {} sid={} kind={} native_id={}",
            n.name,
            n.sid,
            n.kind.source_kind(),
            id(n.sid)?.0
        )
        .map_err(issue)?;
    }
    for w in &p.wires {
        writeln!(
            source,
            "# ruat-slx-source-wire sid={} out={} -> sid={} in={} native_out={} native_in={}",
            w.src.sid,
            w.src.port,
            w.dst.sid,
            w.dst.port,
            w.src.port - 1,
            w.dst.port - 1
        )
        .map_err(issue)?;
    }
    writeln!(
        source,
        "# ruat-slx-static-exact-math-out1-bits {:016x}",
        p.exact_output.value().to_bits()
    )
    .map_err(issue)?;
    let mut assets = SourceAssets::new(source).map_err(issue)?;
    assets.insert(Asset::Canvas, doc.encode()).map_err(issue)?;
    let project = EngineeringProject::compile(assets).map_err(issue)?;
    if project.canvas_check() != CanvasCheck::Matched {
        return Err(issue("Model and Canvas differ"));
    }
    Ok(project.encode())
}
