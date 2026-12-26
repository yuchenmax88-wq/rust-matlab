use ruat::engineering_project::{mixed_workspace::MixedWorkspace, sampled_feedback::ClosedProject};
const DB: &str = include_str!("../validation/fixtures/g3_sampled_rlc/plant.tsv");
const NET: &str = include_str!("../validation/fixtures/g3_sampled_rlc/plant.physics");
const MAP: &str = include_str!("../validation/fixtures/g3_sampled_rlc/plant.lock");
const GRAPH: &str = include_str!("../validation/fixtures/g3_sampled_rlc/controller.graph");
const LOCK: &str = include_str!("../validation/fixtures/g3_sampled_rlc/feedback.lock");
#[test]
fn sampled_voltage_and_current_are_preserved_by_one_source_event() {
    let n = MixedWorkspace::pack(DB, NET, MAP).unwrap().encode();
    let store = ClosedProject::pack(&n, GRAPH, LOCK).unwrap().encode();
    let raw = ClosedProject::open(&store).unwrap().run().unwrap();
    let rows: Vec<Vec<f64>> = raw
        .lines()
        .skip(1)
        .map(|s| s.split(',').map(|v| v.parse().unwrap()).collect())
        .collect();
    let close = |a: f64, b: f64| assert!((a - b).abs() < 2e-11);
    assert_eq!(rows.len(), 257);
    assert_eq!(rows[0].len(), 19);
    close(rows[0][2], -0.21875);
    close(rows[0][3], 0.11875);
    close(rows[0][4], 1.02578125);
    close(rows[0][8], -0.3125);
    assert!((rows[0][14] - rows[0][18]).abs() > 0.1);
    for row in &rows {
        close(row[2], row[6]);
        close(row[3], row[7]);
        close(row[9], 0.15625 * row[2] * row[2] / 2.0);
        close(row[10], 0.375 * row[3] * row[3] / 2.0);
        close(row[11], row[12] + row[13] + row[14]);
        close(row[15], row[16] + row[17] + row[18]);
    }
    for w in rows.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let h = b[0] - a[0];
        close((b[2] - a[2]) * 0.15625, h * b[3]);
        close((b[3] - a[3]) * 0.375, h * (a[4] - 1.75 * b[3] - b[2]));
    }
}
#[test]
fn dual_storage_profile_cannot_silently_use_a_one_storage_law_or_wrong_channel() {
    let n = MixedWorkspace::pack(DB, NET, MAP).unwrap().encode();
    for key in [
        LOCK.replace("Ct X G", "Lc B X"),
        LOCK.replace("Ct X G", "Ct G X"),
        LOCK.replace("bindings 3", "bindings 1"),
        LOCK.replace("1.625\t1", "1.625\tV/A"),
    ] {
        assert!(ClosedProject::pack(&n, GRAPH, &key).is_err());
    }
}
