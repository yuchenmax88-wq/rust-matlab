use ruat::{
    Workspace,
    engineering_project::{Asset, EngineeringProject, SourceAssets},
};
use std::{fs, process::Command};
const FILTER: &str = include_str!("../projects/filter.ruat");
#[test]
fn model_inspection_and_numeric_workspace_are_views_of_one_archive() {
    let p = EngineeringProject::compile(SourceAssets::new(FILTER.into()).unwrap()).unwrap();
    assert_eq!(
        p.locked_equation().unwrap().workspace().unwrap().encode(),
        p.workspace().unwrap().encode()
    );
    let frozen = p.encode();
    let stored = p.into_workspace().unwrap().encode();
    assert_eq!(
        EngineeringProject::open(&frozen)
            .unwrap()
            .into_workspace()
            .unwrap()
            .encode(),
        stored
    );
}
#[test]
fn script_data_can_be_resumed_from_an_envelope_but_graph_is_not_database_grid() {
    let mut ws = Workspace::default();
    ws.eval("x=[1 2 3];").unwrap();
    let mut a = SourceAssets::new(include_str!("../projects/minimal.graph").into()).unwrap();
    a.insert(Asset::Workspace, ws.encode()).unwrap();
    let p = EngineeringProject::compile(a).unwrap();
    assert!(p.locked_equation().is_none());
    let d = std::env::temp_dir().join(format!("ruat-c22-views-{}", std::process::id()));
    fs::create_dir(&d).unwrap();
    let path = d.join("any.suffix");
    fs::write(&path, p.encode()).unwrap();
    let call = |name: &str, tail: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ruat"))
            .arg(name)
            .arg(&path)
            .args(tail)
            .output()
            .unwrap()
    };
    let r = call("resume", &[]);
    assert_eq!(r.status.code(), Some(0));
    assert_eq!(String::from_utf8(r.stdout).unwrap().trim(), ws.json());
    let r = call("grid", &["R:ohm=@x"]);
    assert_eq!(r.status.code(), Some(2));
    assert!(
        String::from_utf8(r.stdout)
            .unwrap()
            .contains("version-locked")
    );
    fs::remove_file(&path).unwrap();
    fs::remove_dir(&d).unwrap();
}
