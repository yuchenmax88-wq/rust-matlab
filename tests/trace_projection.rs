use ruat::{
    Database, Project, Workspace,
    engineering_project::{SourceAssets, trace_projection::Projection},
};
fn archive(unit: &str, rev: u32, check: &str) -> String {
    let db=Database::parse(&format!("id\trevision\tvalue\tunit\treview\tsource\tconditions\nOrigin\t{rev}\t1.25\t{unit}\tpending\torigin {rev}\tvirtual only\n")).unwrap();
    let model = format!(
        "ruat 1\nstep .125 8\nuse reading drive\nstate elapsed 0 s\nrate elapsed = 1\nlet twin = reading\ntrace reading {unit}\ntrace twin {unit}\n{check}"
    );
    let source = Project::pack(&db, &model, [format!("drive=Origin@{rev}").as_str()]).unwrap();
    SourceAssets::new(source.encode()).unwrap().encode()
}
#[test]
fn equal_numeric_exports_do_not_prove_equal_quantities_or_revision() {
    let produce = |u, r| Projection::from_archive(&archive(u, r, ""), "reading", u).unwrap();
    let a = produce("Hz", 7);
    let b = produce("rad/s", 7);
    let c = produce("Hz", 8);
    assert_eq!(a.values_only(), b.values_only());
    assert_eq!(a.values_only(), c.values_only());
    assert_ne!(a.result_id(), b.result_id());
    assert_ne!(a.result_id(), c.result_id());
    assert!(
        b.check(a.result_id(), b.receipt(), b.values_only())
            .is_err()
    );
    assert_eq!(a.exit(), 3);
    assert_eq!(
        Workspace::parse(a.values_only())
            .unwrap()
            .get("value")
            .unwrap()
            .values(),
        &[1.25; 9]
    );
}
#[test]
fn selected_field_and_disk_contents_must_match_external_pin() {
    let src = archive("Hz", 7, "check reading 8 1.25 0\n");
    let a = Projection::from_archive(&src, "reading", "Hz").unwrap();
    let b = Projection::from_archive(&src, "twin", "Hz").unwrap();
    assert_eq!(a.exit(), 0);
    assert_eq!(a.values_only(), b.values_only());
    assert_ne!(a.result_id(), b.result_id());
    assert!(
        a.check(a.result_id(), b.receipt(), a.values_only())
            .is_err()
    );
    assert!(
        a.check(
            a.result_id(),
            a.receipt(),
            &(a.values_only().to_owned() + "\n")
        )
        .is_err()
    );
    assert!(Projection::from_archive(&src, "reading", "rad/s").is_err());
}
#[test]
fn numerical_failure_can_be_verified_without_becoming_a_pass() {
    let src = archive("Hz", 7, "check reading 8 0 0\n");
    let p = Projection::from_archive(&src, "reading", "Hz").unwrap();
    assert_eq!(p.exit(), 1);
    p.check(p.result_id(), p.receipt(), p.values_only())
        .unwrap();
    assert!(p.receipt().contains("\"point_checks\":\"fail\""));
    assert!(p.receipt().contains("\"review\":\"pending\""));
}
