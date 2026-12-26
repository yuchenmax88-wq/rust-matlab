use super::container::bind;
use ruat::exchange::mlx_headers::inspect_mlx;
use std::{
    io::{self, Cursor, Read, Seek, SeekFrom},
    ops::Range,
};

struct Traced {
    bytes: Cursor<Vec<u8>>,
    reads: Vec<Range<u64>>,
}
impl Read for Traced {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let from = self.bytes.position();
        let n = self.bytes.read(buf)?;
        self.reads.push(from..from + n as u64);
        Ok(n)
    }
}
impl Seek for Traced {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.bytes.seek(pos)
    }
}
fn load() -> Vec<u8> {
    // Test harness must first match the official donor SHA and pass the path.
    let origin = std::env::var_os("RUAT_TRANSPORT_WITNESS").expect("pin the verified fixture");
    let b = std::fs::read(origin).unwrap();
    assert_eq!(b.len(), 49_258);
    b
}
fn covered(reads: &[Range<u64>], span: &Range<u64>) -> usize {
    reads
        .iter()
        .map(|range| {
            range
                .end
                .min(span.end)
                .saturating_sub(range.start.max(span.start)) as usize
        })
        .sum()
}
#[test]
#[ignore = "requires an authenticated, separately supplied RUAT_TRANSPORT_WITNESS"]
fn genuine_carrier_body_bounds_and_opaque_exclusions() {
    let b = load();
    let len = b.len() as u64;
    let relation_pkg = ["[Content_Types].xml", "_rels/.rels"];
    let relation_parts = [
        "simulink/_rels/blockdiagram.xml.rels",
        "simulink/_rels/configSetInfo.xml.rels",
        "simulink/blockdiagram.xml",
        "simulink/configSetInfo.xml",
        "metadata/mwcorePropertiesReleaseInfo.xml",
    ];
    let model_parts = [
        "simulink/systems/system_root.xml",
        "simulink/configSet0.xml",
        "simulink/bddefaults.xml",
        "simulink/modelDictionary.xml",
        "simulink/ScheduleCore.xml",
        "simulink/graphicalInterface.json",
    ];
    let p = inspect_mlx(&mut Cursor::new(&b), len).unwrap();
    let mut reader = Traced {
        bytes: Cursor::new(b),
        reads: vec![],
    };
    let mut c = bind(&mut reader, len).unwrap();
    assert!(
        c.read_model()
            .unwrap_err()
            .to_string()
            .contains("stage-order")
    );
    assert!(
        c.read_links()
            .unwrap_err()
            .to_string()
            .contains("stage-order")
    );
    let pkg = c.read_package().unwrap();
    let links = c.read_links().unwrap();
    let model = c.read_model().unwrap();
    assert!(
        c.read_package()
            .unwrap_err()
            .to_string()
            .contains("stage-order")
    );
    assert_eq!(model[0].len(), 1147);
    assert_eq!(model[1].len(), 38_023);
    assert_eq!(
        pkg.iter()
            .chain(links.iter())
            .chain(model.iter())
            .map(Vec::len)
            .sum::<usize>(),
        48_088
    );
    for member in &p.entries {
        let span = member.member_start..member.member_end_exclusive;
        let selected = relation_pkg
            .into_iter()
            .chain(relation_parts)
            .chain(model_parts)
            .any(|x| x == member.name);
        let n = covered(&reader.reads, &span);
        assert_eq!(
            n,
            if selected {
                member.compressed_size as usize
            } else {
                0
            },
            "{}",
            member.name
        );
    }
}
#[test]
#[ignore = "requires an authenticated, separately supplied RUAT_TRANSPORT_WITNESS"]
fn reject_creator_attributes_before_body() {
    let mut b = load();
    let len = b.len() as u64;
    let p = inspect_mlx(&mut Cursor::new(&b), len).unwrap();
    let i = p
        .entries
        .iter()
        .find(|e| e.name == "simulink/systems/system_root.xml")
        .unwrap();
    let k = i.central_offset as usize + 4;
    b[k..k + 2].copy_from_slice(&[0x2d, 0x13]);
    let mut reader = Traced {
        bytes: Cursor::new(b),
        reads: vec![],
    };
    let Err(err) = bind(&mut reader, len) else {
        panic!("wrong creator accepted");
    };
    assert!(err.to_string().contains("r2024b-creator-attributes"));
    for h in p.entries {
        assert_eq!(
            covered(&reader.reads, &(h.member_start..h.member_end_exclusive)),
            0
        );
    }
}
#[test]
#[ignore = "requires an authenticated, separately supplied RUAT_TRANSPORT_WITNESS"]
fn reject_stored_config_crc_after_only_selected_bytes() {
    let mut b = load();
    let len = b.len() as u64;
    let p = inspect_mlx(&mut Cursor::new(&b), len).unwrap();
    let i = p
        .entries
        .iter()
        .find(|e| e.name == "simulink/configSet0.xml")
        .unwrap();
    assert_eq!(i.method, 0);
    b[i.member_start as usize + 30] ^= 1;
    let mut reader = Traced {
        bytes: Cursor::new(b),
        reads: vec![],
    };
    let mut c = bind(&mut reader, len).unwrap();
    c.read_package().unwrap();
    c.read_links().unwrap();
    assert!(
        c.read_model()
            .unwrap_err()
            .to_string()
            .contains("P_SLX_STORAGE simulink/configSet0.xml body-crc")
    );
    for n in [
        "metadata/coreProperties.xml",
        "metadata/mwcoreProperties.xml",
        "metadata/mwcorePropertiesExtension.xml",
        "simulink/ScheduleEditor.xml",
        "simulink/windowsInfo.xml",
    ] {
        let h = p.entries.iter().find(|e| e.name == n).unwrap();
        assert_eq!(
            covered(&reader.reads, &(h.member_start..h.member_end_exclusive)),
            0
        );
    }
}

fn change(bytes: &[u8], old: &str, replacement: &str) -> Vec<u8> {
    let text = std::str::from_utf8(bytes).unwrap();
    assert_eq!(text.matches(old).count(), 1);
    text.replacen(old, replacement, 1).into_bytes()
}

#[test]
#[ignore = "requires an authenticated, separately supplied RUAT_TRANSPORT_WITNESS"]
fn genuine_closed_metadata_tables_and_independent_refusals() {
    use super::wire::{check_link_tables, check_package};
    let b = load();
    let len = b.len() as u64;
    let mut f = Cursor::new(b);
    let mut c = bind(&mut f, len).unwrap();
    let [types, root] = c.read_package().unwrap();
    let [diagram, cfg, ..] = c.read_links().unwrap();
    check_link_tables(check_package(&types, &root).unwrap(), &diagram, &cfg).unwrap();
    // Relationship content negative tests deliberately leave carrier geometry out of scope.
    let x = change(
        &diagram,
        "http://schemas.mathworks.com/simulink/2010/relationships/system",
        "http://schemas.mathworks.com/simulink/2010/relationships/blockDiagram",
    );
    let Err(e) = check_link_tables(check_package(&types, &root).unwrap(), &x, &cfg) else {
        panic!("category substituted");
    };
    assert_eq!(
        (e.class, e.reason),
        ("RELATION", "unrecognized-relationship")
    );
    let x = change(
        &diagram,
        "Target=\"systems/system_root.xml\"",
        "Target=\"systems/system_root.xml\" TargetMode=\"External\"",
    );
    let Err(e) = check_link_tables(check_package(&types, &root).unwrap(), &x, &cfg) else {
        panic!("external target accepted");
    };
    assert_eq!(e.class, "RELATION");
    let x = change(&root, "Id=\"rId4\"", "Id=\"rId3\"");
    let Err(e) = check_package(&types, &x) else {
        panic!("duplicate id accepted");
    };
    assert_eq!(
        (e.class, e.reason),
        ("RELATION", "duplicate-relationship-id")
    );
    let x = change(
        &types,
        "application/vnd.mathworks.simulink.configSet+xml",
        "application/xml",
    );
    let Err(e) = check_package(&x, &root) else {
        panic!("wrong media type accepted");
    };
    assert_eq!(
        (e.class, e.reason),
        ("CONTENT_TYPE", "unrecognized-content-type")
    );
}

#[test]
#[ignore = "requires an authenticated, separately supplied RUAT_TRANSPORT_WITNESS"]
fn genuine_limited_system_and_auxiliary_records_plus_refusals() {
    use super::aux::{self, ScalarSystem};
    use super::wire::{check_link_tables, check_package};
    let b = load();
    let len = b.len() as u64;
    let mut f = Cursor::new(b);
    let mut cat = bind(&mut f, len).unwrap();
    let [types, root] = cat.read_package().unwrap();
    let pkg = check_package(&types, &root).unwrap();
    let [diagram_rels, config_rels, diagram, info, release] = cat.read_links().unwrap();
    check_link_tables(pkg, &diagram_rels, &config_rels).unwrap();
    aux::diagram(&diagram).unwrap();
    aux::config_info(&info).unwrap();
    aux::release(&release).unwrap();
    let [system, _config, defaults, dictionary, schedule, interface] = cat.read_model().unwrap();
    assert_eq!(
        aux::scalar_system(&system).unwrap(),
        ScalarSystem {
            constant: 2,
            gain: -3,
            rectangles: [[30, 36, 60, 64], [110, 36, 140, 64], [190, 40, 220, 60]]
        }
    );
    let variant = change(
        &system,
        ">2</P>\n    <P Name=\"OutDataTypeStr\">double</P>",
        ">7</P>\n    <P Name=\"OutDataTypeStr\">double</P>",
    );
    assert_eq!(aux::scalar_system(&variant).unwrap().constant, 7);
    aux::defaults(&defaults).unwrap();
    aux::dictionary(&dictionary).unwrap();
    aux::schedule(&schedule).unwrap();
    aux::interface(&interface).unwrap();
    assert_eq!(
        aux::scalar_system(&change(&system, "3#in:1", "1#in:1"))
            .unwrap_err()
            .reason,
        "unexpected-model-affecting-record"
    );
    assert_eq!(
        aux::scalar_system(&change(
            &system,
            "BlockType=\"Outport\"",
            "BlockType=\"Scope\""
        ))
        .unwrap_err()
        .reason,
        "unexpected-model-affecting-record"
    );
    assert_eq!(
        aux::scalar_system(&change(&system, ">-3</P>", ">-3+1</P>"))
            .unwrap_err()
            .reason,
        "invalid-typed-literal"
    );
    assert!(
        aux::defaults(&change(
            &defaults,
            "SelfModifiable=\"off\"",
            "SelfModifiable=\"on\""
        ))
        .is_err()
    );
    assert!(
        aux::dictionary(&change(
            &dictionary,
            "</System>",
            "<Entry>unlisted</Entry></System>"
        ))
        .is_err()
    );
    assert!(
        aux::schedule(&change(
            &schedule,
            "<explicit>false</explicit>",
            "<explicit>true</explicit>"
        ))
        .is_err()
    );
    assert!(
        aux::interface(&change(
            &interface,
            "\"DimensionsExpr\":\"[1]\"",
            "\"DimensionsExpr\":\"[2]\""
        ))
        .is_err()
    );
    assert!(aux::diagram(&change(&diagram, "Ref=\"system_root\"", "Ref=\"nested\"")).is_err());
    assert!(aux::config_info(&change(&info, "Active=\"true\"", "Active=\"false\"")).is_err());
    assert!(
        aux::release(&change(
            &release,
            "<release>R2024b</release>",
            "<release>R2025a</release>"
        ))
        .is_err()
    );
}

#[test]
#[ignore = "requires an authenticated, separately supplied RUAT_TRANSPORT_WITNESS"]
fn genuine_config_profile_and_exec_refusals() {
    use super::aux;
    let b = load();
    let len = b.len() as u64;
    let mut f = Cursor::new(b);
    let mut c = bind(&mut f, len).unwrap();
    c.read_package().unwrap();
    c.read_links().unwrap();
    let [_, config, ..] = c.read_model().unwrap();
    aux::config(&config).unwrap();
    let spaced = change(&config, "  <Object Version=", "\n    <Object Version=");
    aux::config(&spaced).unwrap();
    let changed = change(&config, "Name=\"MaxOrder\">5", "Name=\"MaxOrder\">6");
    assert_eq!(
        aux::config(&changed).unwrap_err().reason,
        "unexpected-config-record"
    );
    assert_eq!(
        aux::config(&change(
            &config,
            "Name=\"LoadExternalInput\">off",
            "Name=\"LoadExternalInput\">on"
        ))
        .unwrap_err()
        .reason,
        "unsupported-effective-settings"
    );
    assert_eq!(
        aux::config(&change(
            &config,
            "<P Name=\"SimCustomSourceCode\"/>",
            "<P Name=\"SimCustomSourceCode\">inert test literal</P>"
        ))
        .unwrap_err()
        .reason,
        "nonempty-or-missing-code-field"
    );
    assert_eq!(
        aux::config(&change(
            &config,
            "Name=\"StopTime\">3",
            "Name=\"StopTime\">4"
        ))
        .unwrap_err()
        .reason,
        "unsupported-effective-settings"
    );
}

fn load_windows20() -> Vec<u8> {
    let path = std::env::var_os("RUAT_WINDOWS20_WITNESS")
        .expect("supply the separately authenticated original");
    let b = std::fs::read(path).unwrap();
    assert_eq!(b.len(), 69_470);
    let expected = std::env::var("RUAT_WINDOWS20_WITNESS_SHA256")
        .expect("pin the separately authenticated original SHA");
    assert_eq!(super::windows20_source_sha256(&b), expected);
    b
}

#[test]
#[ignore = "requires authenticated original RUAT_WINDOWS20_WITNESS, not a regenerated archive"]
fn genuine_windows20_profile_original_read_and_native_identity() {
    use super::{Profile, aux, container::bind_profile, wire};
    let b = load_windows20();
    let len = b.len() as u64;
    assert!(
        super::inspect(&mut Cursor::new(&b), len)
            .unwrap_err()
            .contains("role-count")
    );
    assert!(
        super::import(&mut Cursor::new(&b), len)
            .unwrap_err()
            .contains("role-count")
    );
    let p = inspect_mlx(&mut Cursor::new(&b), len).unwrap();
    let mut reader = Traced {
        bytes: Cursor::new(b.clone()),
        reads: vec![],
    };
    let mut c = bind_profile(&mut reader, len, Profile::Windows20).unwrap();
    assert!(
        c.read_passive()
            .unwrap_err()
            .to_string()
            .contains("stage-order")
    );
    let [types, root] = c.read_package().unwrap();
    let pkg = wire::check_package_profile(&types, &root, Profile::Windows20).unwrap();
    let [drels, crels, diagram, info, release] = c.read_links().unwrap();
    wire::check_link_tables(pkg, &drels, &crels).unwrap();
    aux::diagram_profile(&diagram, Profile::Windows20).unwrap();
    aux::config_info(&info).unwrap();
    aux::release(&release).unwrap();
    let [system, config, defaults, dictionary, schedule, interface] = c.read_model().unwrap();
    assert_eq!(
        48604,
        [
            &types,
            &root,
            &drels,
            &crels,
            &diagram,
            &info,
            &release,
            &system,
            &config,
            &defaults,
            &dictionary,
            &schedule,
            &interface
        ]
        .iter()
        .map(|v| v.len())
        .sum::<usize>()
    );
    let [thumb, hdl] = c.read_passive().unwrap();
    assert_eq!(thumb.len() + hdl.len(), 15865);
    assert!(c.read_passive().is_err());
    for m in &p.entries {
        assert_eq!(
            covered(&reader.reads, &(m.member_start..m.member_end_exclusive)),
            if super::IGNORED.contains(&m.name.as_str()) {
                0
            } else {
                m.compressed_size as usize
            },
            "{}",
            m.name
        );
    }
    let report = super::inspect_windows20(&b).unwrap();
    assert_eq!(report.nodes.map(|n| n.name), ["Constant", "Gain", "Out1"]);
    let saved = super::import_windows20(&b).unwrap();
    let doc = ruat::engineering_project::EngineeringProject::open(&saved).unwrap();
    assert!(doc.source().contains("block Constant constant 1 2"));
    assert!(doc.source().contains("block Gain gain 1 -3"));
    assert!(doc.source().contains("wire Constant.0 Gain.0"));
    assert!(doc.source().contains(&format!(
        "# ruat-slx-source-profile {} sha256={}",
        super::WINDOWS20_PROFILE,
        super::windows20_source_sha256(&b)
    )));
    assert_eq!(
        doc.canvas_check(),
        ruat::engineering_project::CanvasCheck::Matched
    );
}

#[test]
#[ignore = "requires authenticated original RUAT_WINDOWS20_WITNESS, semantic test mutations only"]
fn windows20_real_members_closed_negative_tests() {
    use super::{Profile, aux, container::bind_profile, wire};
    let b = load_windows20();
    let len = b.len() as u64;
    let mut reader = Cursor::new(&b);
    let new = Profile::Windows20;
    let mut c = bind_profile(&mut reader, len, new).unwrap();
    let [types, root] = c.read_package().unwrap();
    let [drels, crels, diagram, info, release] = c.read_links().unwrap();
    let [system, config, defaults, dictionary, schedule, interface] = c.read_model().unwrap();
    let [_, hdl] = c.read_passive().unwrap();
    // Valid separately decoded original records; variants below are direct
    // semantic-unit negatives, never regenerated genuine carriers.
    assert!(wire::check_package(&types, &root).is_err());
    for (old, replace) in [
        ("ContentType=\"image/png\"", "ContentType=\"image/jpeg\""),
        ("Extension=\"png\"", "Extension=\"xml\""),
        (
            "PartName=\"/simulink/hdlParams.xml\"",
            "PartName=\"/simulink/other.xml\"",
        ),
    ] {
        assert!(wire::check_package_profile(&change(&types, old, replace), &root, new).is_err());
    }
    for (old, replace) in [
        ("Id=\"Thumbnail\"", "Id=\"rId4\""),
        (
            "Target=\"metadata/thumbnail.png\"",
            "Target=\"metadata/other.png\"",
        ),
        (
            "Target=\"metadata/thumbnail.png\"",
            "Target=\"metadata/thumbnail.png\" TargetMode=\"External\"",
        ),
    ] {
        assert!(wire::check_package_profile(&types, &change(&root, old, replace), new).is_err());
    }
    for (old, replace) in [
        ("Id=\"hdlParams\"", "Id=\"ScheduleCore\""),
        ("Target=\"hdlParams.xml\"", "Target=\"other.xml\""),
        (
            "Target=\"hdlParams.xml\"",
            "Target=\"hdlParams.xml\" TargetMode=\"External\"",
        ),
    ] {
        assert!(
            wire::check_link_tables(
                wire::check_package_profile(&types, &root, new).unwrap(),
                &change(&drels, old, replace),
                &crels
            )
            .is_err()
        );
    }
    for (old, replace) in [
        (
            "<Cell Class=\"char\">$bdroot</Cell>",
            "<Cell Class=\"char\">other</Cell>",
        ),
        ("HDLSubsystem", "HDLCallback"),
        ("Dimension=\"1*2\"", "Dimension=\"1*3\""),
        ("</Array>", "<Cell Class=\"char\">extra</Cell></Array>"),
        ("$bdroot", "&foo;"),
    ] {
        assert!(aux::hdl(&change(&hdl, old, replace)).is_err());
    }
    for (old, replace) in [
        ("Name=\"Value\">2", "Name=\"Value\">3"),
        ("Name=\"Gain\">-3", "Name=\"Gain\">-3+0"),
        ("Name=\"SampleTime\">1", "Name=\"SampleTime\">2"),
        ("2#in:1", "2#in:2"),
        ("3#in:1", "1#in:1"),
        ("BlockType=\"Gain\"", "BlockType=\"Integrator\""),
        (
            "</System>",
            "<P Name=\"InitFcn\">inert literal</P></System>",
        ),
        (
            "<P Name=\"Gain\">-3</P>",
            "<P Name=\"Gain\">-3</P><P Name=\"OutDataTypeStr\">single</P>",
        ),
        (
            "<P Name=\"SIDHighWatermark\">3",
            "<P Name=\"SIDHighWatermark\">4",
        ),
        ("[36, -1, 1004, 744]", "[36, -1, 35, 744]"),
    ] {
        assert!(aux::scalar_system_profile(&change(&system, old, replace), new).is_err());
    }
    for (old, replace) in [
        ("Name=\"StartTime\">0", "Name=\"StartTime\">1"),
        ("Name=\"StopTime\">3", "Name=\"StopTime\">4"),
        ("Name=\"FixedStep\">1", "Name=\"FixedStep\">2"),
        (
            "Name=\"SolverName\">FixedStepDiscrete",
            "Name=\"SolverName\">ode4",
        ),
        ("Name=\"SignalLogging\">on", "Name=\"SignalLogging\">off"),
        ("Name=\"DSMLogging\">on", "Name=\"DSMLogging\">off"),
        ("Name=\"Decimation\">1", "Name=\"Decimation\">2"),
        (
            "Name=\"LoadExternalInput\">off",
            "Name=\"LoadExternalInput\">on",
        ),
        (
            "Name=\"LoadInitialState\">off",
            "Name=\"LoadInitialState\">on",
        ),
        ("Name=\"LoggingToFile\">off", "Name=\"LoggingToFile\">on"),
        (
            "<P Name=\"SimCustomSourceCode\"/>",
            "<P Name=\"SimCustomSourceCode\">inert code field</P>",
        ),
        ("Name=\"MaxOrder\">5", "Name=\"MaxOrder\">6"),
        ("Name=\"CovEnable\">off", "Name=\"CovEnable\">on"),
    ] {
        assert!(aux::config_profile(&change(&config, old, replace), new).is_err());
    }
    assert!(aux::config(&config).is_err());
    assert!(aux::diagram_profile(&change(&diagram, "win64", "glnxa64"), new).is_err());
    assert!(
        aux::diagram_profile(
            &change(&diagram, "Ref=\"system_root\"", "Ref=\"different\""),
            new
        )
        .is_err()
    );
    assert!(aux::config_info(&change(&info, "Active=\"true\"", "Active=\"false\"")).is_err());
    assert!(
        aux::release(&change(
            &release,
            "<release>R2024b</release>",
            "<release>R2025a</release>"
        ))
        .is_err()
    );
    assert!(
        aux::defaults(&change(
            &defaults,
            "SelfModifiable=\"off\"",
            "SelfModifiable=\"on\""
        ))
        .is_err()
    );
    assert!(
        aux::dictionary(&change(
            &dictionary,
            "</System>",
            "<Entry>extra</Entry></System>"
        ))
        .is_err()
    );
    assert!(
        aux::schedule(&change(
            &schedule,
            "<explicit>false</explicit>",
            "<explicit>true</explicit>"
        ))
        .is_err()
    );
    assert!(
        aux::interface_profile(
            &change(&interface, "\"Name\":\"Out1\"", "\"Name\":\"Out2\""),
            new
        )
        .is_err()
    );
    assert!(
        aux::interface_profile(
            &change(
                &interface,
                "\"Name\":\"Out1\"",
                "\"Name\":\"Out1\",\"DataTypeExpr\":\"single\""
            ),
            new
        )
        .is_err()
    );
    // Full carrier negative: mutate original in-memory body bytes without ever
    // writing/repackaging the witness. ZIP CRC detects both selected extra roles.
    let p = inspect_mlx(&mut Cursor::new(&b), len).unwrap();
    for name in ["metadata/thumbnail.png", "simulink/hdlParams.xml"] {
        let m = p.entries.iter().find(|m| m.name == name).unwrap();
        let mut bad = b.clone();
        bad[m.member_start as usize] ^= 1;
        assert!(
            super::import_windows20(&bad)
                .unwrap_err()
                .contains("body-crc")
        );
        let mut bad = b.clone();
        bad[m.central_offset as usize + 4] ^= 1;
        assert!(
            super::import_windows20(&bad)
                .unwrap_err()
                .contains("r2024b-creator-attributes")
        );
    }
}

fn load_graph_v2(var: &str) -> Vec<u8> {
    let path = std::env::var_os(var).expect("supply separately authenticated original");
    let expected = std::env::var(format!("{var}_SHA256")).expect("pin original actual source SHA");
    let bytes = std::fs::read(path).unwrap();
    assert_eq!(super::windows20_source_sha256(&bytes), expected);
    bytes
}
#[test]
#[ignore = "requires four authenticated original graph-v2 carriers and external SHA pins"]
fn graph_v2_actual_three_graphs_and_negative_zero() {
    use super::{WINDOWS20_GRAPH_PROFILE, import_windows20_graph, inspect_windows20_graph};
    use ruat::engineering_project::{CanvasCheck, EngineeringProject};
    for (var, bits, n, edges) in [
        ("RUAT_SLX_GRAPHV2_INT", 0xc03c000000000000u64, 3, 2),
        ("RUAT_SLX_GRAPHV2_DYADIC", 0xbfe4000000000000, 3, 2),
        ("RUAT_SLX_GRAPHV2_SUM", 0xc008000000000000, 5, 4),
    ] {
        let b = load_graph_v2(var);
        assert!(super::import_windows20(&b).is_err());
        assert!(super::import(&mut Cursor::new(&b), b.len() as u64).is_err());
        let report = inspect_windows20_graph(&b).unwrap();
        assert_eq!(report.exact_math_out1_bits, bits);
        assert_eq!(report.nodes.len(), n);
        assert_eq!(report.wires.len(), edges);
        let result = import_windows20_graph(&b).unwrap();
        assert_eq!(result.inspection, report);
        let p = EngineeringProject::open(&result.model).unwrap();
        assert_eq!(p.canvas_check(), CanvasCheck::Matched);
        assert!(p.source().contains(&format!(
            "# ruat-slx-source-profile {} sha256={}",
            WINDOWS20_GRAPH_PROFILE, report.source_sha256
        )));
        for x in &report.nodes {
            assert!(p.source().contains(&format!(
                "# ruat-slx-source-node {} sid={} kind={}",
                x.name, x.sid, x.kind
            )));
        }
        for w in &report.wires {
            assert!(p.source().contains(&format!(
                "# ruat-slx-source-wire sid={} out={} -> sid={} in={}",
                w.src.sid, w.src.port, w.dst.sid, w.dst.port
            )));
        }
        let run = p.run().unwrap();
        assert_eq!(run.exit(), 3);
        assert_eq!(run.waves.time(), &[0., 1., 2., 3.]);
        let [out] = run.waves.channels() else {
            panic!("unexpected logs")
        };
        assert_eq!(out.name, "Out1");
        assert!(out.values.iter().all(|v| v.to_bits() == bits));
    }
    let zero = load_graph_v2("RUAT_SLX_GRAPHV2_NEGZERO");
    assert!(
        inspect_windows20_graph(&zero)
            .unwrap_err()
            .ends_with("negative-zero-unproven")
    );
    assert!(
        import_windows20_graph(&zero)
            .unwrap_err()
            .ends_with("negative-zero-unproven")
    );
}

#[test]
#[ignore = "requires externally authenticated graph-v2 Sum original; direct semantic/memory variants only"]
fn graph_v2_actual_sum_member_semantics_and_transport_negative_tests() {
    use super::{Profile, aux, container::bind_profile, wire};
    let b = load_graph_v2("RUAT_SLX_GRAPHV2_SUM");
    let len = b.len() as u64;
    let mut reader = Traced {
        bytes: Cursor::new(b.clone()),
        reads: vec![],
    };
    let mut c = bind_profile(&mut reader, len, Profile::Windows20Graph).unwrap();
    assert!(c.read_passive().is_err());
    let [types, root] = c.read_package().unwrap();
    let pkg = wire::check_package_profile(&types, &root, Profile::Windows20Graph).unwrap();
    let [drels, crels, diagram, info, release] = c.read_links().unwrap();
    wire::check_link_tables(pkg, &drels, &crels).unwrap();
    aux::diagram_profile(&diagram, Profile::Windows20Graph).unwrap();
    aux::config_info(&info).unwrap();
    aux::release(&release).unwrap();
    let [system, config, defaults, dictionary, schedule, interface] = c.read_model().unwrap();
    assert_eq!(
        [
            &types,
            &root,
            &drels,
            &crels,
            &diagram,
            &info,
            &release,
            &system,
            &config,
            &defaults,
            &dictionary,
            &schedule,
            &interface
        ]
        .iter()
        .map(|v| v.len())
        .sum::<usize>(),
        49186
    );
    let [thumbnail, hdl] = c.read_passive().unwrap();
    assert_eq!(thumbnail.len() + hdl.len(), 14597);
    let raw_catalog = inspect_mlx(&mut Cursor::new(&b), len).unwrap();
    for m in &raw_catalog.entries {
        assert_eq!(
            covered(&reader.reads, &(m.member_start..m.member_end_exclusive)),
            if super::IGNORED.contains(&m.name.as_str()) {
                0
            } else {
                m.compressed_size as usize
            }
        );
    }
    assert_eq!(
        aux::parse_graph_v2(&system)
            .unwrap()
            .exact_output
            .value()
            .to_bits(),
        0xc008000000000000
    );
    for (old, new) in [
        ("PortCounts in=\"2\"", "PortCounts in=\"1\""),
        (
            "PortCounts in=\"2\" out=\"1\"/>",
            "PortCounts in=\"2\" out=\"1\"/><P Name=\"Inputs\">+-</P>",
        ),
        ("BlockType=\"Sum\"", "BlockType=\"Product\""),
        ("Name=\"Gain\" SID=\"3\"", "Name=\"ConstantA\" SID=\"3\""),
        ("Name=\"Gain\" SID=\"3\"", "Name=\"Gain\" SID=\"2\""),
        ("Name=\"Gain\" SID=\"3\"", "Name=\"Gain\" SID=\"7\""),
        ("Name=\"SIDHighWatermark\">5", "Name=\"SIDHighWatermark\">6"),
        ("4#in:2", "4#in:1"),
        ("4#in:2", "4#in:3"),
        ("4#in:2", "8#in:1"),
        ("2#out:1", "1#out:1"),
        ("3#out:1", "3#out:2"),
        ("Name=\"Value\">2.5", "Name=\"Value\">2.6"),
        ("Name=\"Gain\">-1.5", "Name=\"Gain\">2-3"),
        (
            "Name=\"Gain\">-1.5</P>",
            "Name=\"Gain\">-1.5</P><P Name=\"SampleTime\">2</P>",
        ),
        ("</System>", "<P Name=\"InitFcn\">inert</P></System>"),
        ("BlockType=\"Outport\"", "BlockType=\"Scope\""),
        ("Name=\"Out1\" SID=\"5\"", "Name=\"Out2\" SID=\"5\""),
    ] {
        assert!(aux::parse_graph_v2(&change(&system, old, new)).is_err());
    }
    for (old, new) in [
        ("Name=\"StartTime\">0", "Name=\"StartTime\">1"),
        ("Name=\"StopTime\">3", "Name=\"StopTime\">4"),
        ("Name=\"FixedStep\">1", "Name=\"FixedStep\">0.5"),
        (
            "Name=\"LoadInitialState\">off",
            "Name=\"LoadInitialState\">on",
        ),
        (
            "<P Name=\"SimCustomSourceCode\"/>",
            "<P Name=\"SimCustomSourceCode\">inert</P>",
        ),
    ] {
        assert!(aux::config_profile(&change(&config, old, new), Profile::Windows20Graph).is_err());
    }
    assert!(
        aux::interface_profile(
            &change(&interface, "\"Name\":\"Out1\"", "\"Name\":\"Out2\""),
            Profile::Windows20Graph
        )
        .is_err()
    );
    for role in [
        "metadata/thumbnail.png",
        "simulink/hdlParams.xml",
        "simulink/configSet0.xml",
    ] {
        let m = raw_catalog.entries.iter().find(|m| m.name == role).unwrap();
        let mut corrupted = b.clone();
        corrupted[m.member_start as usize] ^= 1;
        assert!(
            super::import_windows20_graph(&corrupted)
                .unwrap_err()
                .contains("body-crc")
        );
        // Corrupt only the verified ZIP creator metadata in memory.
        let mut header = b.clone();
        header[m.central_offset as usize + 4] ^= 1;
        assert!(
            super::import_windows20_graph(&header)
                .unwrap_err()
                .contains("r2024b-creator-attributes")
        );
    }
}
