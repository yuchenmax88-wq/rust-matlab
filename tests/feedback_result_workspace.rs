use ruat::engineering_project::sampled_feedback::result::{ResultProject, capture};
const SOURCE: &str = include_str!("../validation/fixtures/g3_result_workspace/switched.ruaf");
const VIEW: &str = include_str!("../validation/fixtures/g3_result_workspace/switched.view");
#[test]
fn native_result_reopens_workspace_and_explicit_irregular_knots() {
    let b = capture(SOURCE, VIEW).unwrap();
    let result = ResultProject::open(&b).unwrap();
    let (report, saved) = result.recheck().unwrap();
    assert_eq!(report.exit(), 3);
    assert_eq!(report.waves.time().len(), 260);
    assert!(report.waves.time().contains(&0.02349853515625));
    assert!(saved.starts_with("ruat-workspace 1\n"));
    assert_eq!(report.waves.signal("coilEnergy").unwrap().unit(), "J");
}
#[test]
fn capture_rejects_wrong_polarity_units_and_graph_role() {
    for (a, b, err) in [
        ("C1 A G V", "C1 G A V", "C18_DIRECTION"),
        ("C1 A G V", "C1 A G A", "C18_UNIT"),
        ("sampled-input L1 B W A", "command L1 B W V", "C18_PORT"),
        ("after command", "before command", "C18_ROLE"),
    ] {
        assert!(
            capture(SOURCE, &VIEW.replace(a, b))
                .unwrap_err()
                .contains(err)
        );
    }
}
#[test]
fn result_open_never_accepts_truncated_container_or_damaged_frames() {
    let b = capture(SOURCE, VIEW).unwrap();
    assert!(ResultProject::open(&b[..b.len() - 2]).is_err());
    assert!(ResultProject::open(&b.replace("swAmp", "skAmp")).is_err());
    assert!(ResultProject::open(SOURCE).is_err());
}
