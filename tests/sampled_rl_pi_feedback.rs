use ruat::engineering_project::{mixed_workspace::MixedWorkspace, sampled_feedback::ClosedProject};
const DB: &str = include_str!("../validation/fixtures/g3_sampled_rl_pi/plant.tsv");
const NET: &str = include_str!("../validation/fixtures/g3_sampled_rl_pi/plant.physics");
const MAP: &str = include_str!("../validation/fixtures/g3_sampled_rl_pi/plant.lock");
const GRAPH: &str = include_str!("../validation/fixtures/g3_sampled_rl_pi/controller.graph");
const LOCK: &str = include_str!("../validation/fixtures/g3_sampled_rl_pi/feedback.lock");
#[test]
fn signed_coil_current_drives_native_integral_rate_without_direct_feedthrough() {
    let nested = MixedWorkspace::pack(DB, NET, MAP).unwrap().encode();
    let model = ClosedProject::pack(&nested, GRAPH, LOCK).unwrap();
    let csv = model.run().unwrap();
    assert_eq!(csv, model.run().unwrap());
    let rows: Vec<Vec<f64>> = csv
        .lines()
        .skip(1)
        .map(|s| s.split(',').map(|v| v.parse().unwrap()).collect())
        .collect();
    assert_eq!(rows.len(), 257);
    let close = |a: f64, b: f64| assert!((a - b).abs() < 2e-12);
    close(rows[0][2], -0.0875);
    close(rows[0][10], 0.3);
    close(rows[0][11], 0.7875);
    close(rows[0][12], -0.145);
    close(rows[0][3], 0.6425);
    for (k, s) in rows.iter().enumerate() {
        close(s[3], s[11] + s[12]);
        close(s[2], s[6]);
        close(s[9], 0.5 * 0.4375 * s[2] * s[2]);
        if k % 32 == 0 {
            close(s[10], 0.2125 - s[2]);
            close(s[11], 2.625 * s[10]);
            if k > 0 {
                let x = &rows[k - 32];
                close(s[12], x[12] + 0.03125 * 4.75 * x[10]);
            }
        } else {
            assert_eq!(s[10..13], rows[k - 1][10..13]);
        }
    }
}
#[test]
fn reject_frequency_passive_gain_and_mismatched_signed_current_bindings() {
    let nested = MixedWorkspace::pack(DB, NET, MAP).unwrap().encode();
    for (a, b) in [
        ("4.75 V/A/s A", "4.75 ohm/s A"),
        ("4.75 V/A/s A", "4.75 1/s A"),
        ("2.625 V/A A", "2.625 ohm A"),
        ("V 0.03125 -0.145", "V 0.03125 -0.125"),
    ] {
        assert!(ClosedProject::pack(&nested, &GRAPH.replace(a, b), LOCK).is_err());
    }
    assert!(ClosedProject::pack(&nested, GRAPH, &LOCK.replace("Lc X G", "Lc G X")).is_err());
}
