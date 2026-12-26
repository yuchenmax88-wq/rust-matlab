use ruat::engineering_project::{EngineeringProject, SourceAssets};
const OLD: &str = include_str!("../projects/filter.ruat");
fn original() -> EngineeringProject {
    EngineeringProject::compile(SourceAssets::new(OLD.to_owned()).unwrap()).unwrap()
}
#[test]
fn confirmed_identity_covers_unused_device_fields_and_authored_source() {
    let old = original();
    for new in [
        OLD.replace("R=1000:ohm", "R=1001:ohm"),
        OLD.replace("R=1000:ohm", "unused=9:V;R=1000:ohm"),
        OLD.replace("series RC, linear", "new conditions"),
        OLD.replace("ideal-demo-v1", "new laboratory"),
    ] {
        assert!(
            old.check_draft(&new)
                .unwrap_err()
                .detail
                .contains("C23_LOCKED_REVISION")
        );
        assert!(old.with_source(new, true).is_err());
    }
}
#[test]
fn source_may_not_discard_an_embedded_workspace_or_create_an_audit() {
    let old = original();
    let (a, b) = OLD.split_once("[workspace]\n").unwrap();
    let (_, model) = b.split_once("[model]\n").unwrap();
    let no_ws = format!("{a}[model]\n{model}");
    assert!(
        old.with_source(no_ws, true)
            .err()
            .unwrap()
            .contains("C23_LOCKED_WORKSPACE")
    );
    let proposed = OLD
        .replace("Filter@1", "Filter@2")
        .replace("Filter\t1", "Filter\t2");
    assert!(
        old.with_source(proposed.clone(), true)
            .err()
            .unwrap()
            .contains("C23_NEW_RECORD")
    );
    let safe = proposed.replace("device\tdemo", "device\tpending");
    assert!(old.with_source(safe, true).is_ok());
}
