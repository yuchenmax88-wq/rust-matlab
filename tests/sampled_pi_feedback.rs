use ruat::engineering_project::{mixed_workspace::MixedWorkspace, sampled_feedback::ClosedProject};
const DB: &str = include_str!("../validation/fixtures/g3_sampled_pi/plant.tsv");
const NET: &str = include_str!("../validation/fixtures/g3_sampled_pi/plant.physics");
const MAP: &str = include_str!("../validation/fixtures/g3_sampled_pi/plant.lock");
const GRAPH: &str = include_str!("../validation/fixtures/g3_sampled_pi/controller.graph");
const LOCK: &str = include_str!("../validation/fixtures/g3_sampled_pi/feedback.lock");
#[test]
fn native_graph_integral_becomes_visible_on_next_tick_never_at_arrival() {
    let n = MixedWorkspace::pack(DB, NET, MAP).unwrap().encode();
    let packed = ClosedProject::pack(&n, GRAPH, LOCK).unwrap().encode();
    let proj = ClosedProject::open(&packed).unwrap();
    let csv = proj.run().unwrap();
    assert_eq!(csv, proj.run().unwrap());
    let rows: Vec<Vec<f64>> = csv
        .lines()
        .skip(1)
        .map(|s| s.split(',').map(|v| v.parse().unwrap()).collect())
        .collect();
    let close = |a: f64, b: f64| assert!((a - b).abs() < 2e-12);
    assert_eq!(rows.len(), 257);
    close(rows[0][10], -0.10625);
    close(rows[0][3], 0.76171875);
    for (k, r) in rows.iter().enumerate() {
        close(r[3], r[9] + r[10]);
        close(r[2], r[6]);
        close(r[3], r[4]);
        if k % 32 == 0 {
            close(r[8], 0.4125 - r[2]);
            close(r[9], 1.375 * r[8]);
            if k > 0 {
                let a = &rows[k - 32];
                close(r[10], a[10] + 0.03125 * 2.625 * a[8]);
            }
        } else {
            assert_eq!(r[8..11], rows[k - 1][8..11]);
            assert_eq!(r[3], rows[k - 1][3]);
        }
    }
    assert_ne!(rows[256][10], rows[224][10]);
}
#[test]
fn reject_pi_wrong_clock_bias_ki_and_missing_integral_channel() {
    let n = MixedWorkspace::pack(DB, NET, MAP).unwrap().encode();
    for (a, b) in [
        ("0.03125 -0.10625", "0.0625 -0.10625"),
        ("0.03125 -0.10625", "0.03125 0.0"),
        ("V/s 2.625", "V/s 0.0"),
        ("wire integral drive.1", "wire p drive.1"),
    ] {
        assert!(ClosedProject::pack(&n, &GRAPH.replace(a, b), LOCK).is_err());
    }
}
