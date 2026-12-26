use ruat::engineering_project::{mixed_workspace::MixedWorkspace, sampled_feedback::ClosedProject};
const F_DB: &str = include_str!("../validation/fixtures/g3_sampled_rl/plant.tsv");
const F_D: &str = include_str!("../validation/fixtures/g3_sampled_rl/plant.physics");
const F_MAP: &str = include_str!("../validation/fixtures/g3_sampled_rl/plant.lock");
const F_G: &str = include_str!("../validation/fixtures/g3_sampled_rl/controller.graph");
const F_L: &str = include_str!("../validation/fixtures/g3_sampled_rl/feedback.lock");
#[test]
fn signed_inductor_state_drives_the_stamped_source_and_retains_magnetic_energy() {
    let nested = MixedWorkspace::pack(F_DB, F_D, F_MAP).unwrap().encode();
    let packed = ClosedProject::pack(&nested, F_G, F_L).unwrap().encode();
    let p = ClosedProject::open(&packed).unwrap();
    assert_eq!(p.encode(), packed);
    let raw = p.run().unwrap();
    assert_eq!(raw, p.run().unwrap());
    let rows: Vec<Vec<f64>> = raw
        .lines()
        .skip(1)
        .map(|s| s.split(',').map(|v| v.parse().unwrap()).collect())
        .collect();
    assert_eq!(rows.len(), 257);
    assert_eq!(rows[0][2], -0.0875);
    let close = |a: f64, b: f64| assert!((a - b).abs() <= 1e-12, "{a} differs from {b}");
    close(rows[0][8], 0.015625);
    close(rows[0][5], 1.115625);
    close(rows[0][7], -0.3125);
    close(rows[0][3], 0.7875);
    for w in rows.windows(2) {
        let (old, row) = (&w[0], &w[1]);
        let h = row[0] - old[0];
        close(row[6], row[2]);
        close(row[7], old[4]);
        close(row[3], row[4]);
        close(row[5], row[4] - 3.75 * row[2]);
        close(row[8], old[4] - 3.75 * row[2]);
        close(row[9], 0.5 * 0.4375 * row[2].powi(2));
        close(
            h * row[8] * row[2] - (row[9] - old[9]),
            0.5 * 0.4375 * (row[2] - old[2]).powi(2),
        );
        if row[1] == 1. {
            close(row[3], 2.625 * (0.2125 - row[2]));
        } else {
            assert_eq!(row[3], old[3]);
        }
    }
}
#[test]
fn controller_gain_uses_declared_signed_transfer_not_passive_resistance_or_raw_scalar() {
    let n = MixedWorkspace::pack(F_DB, F_D, F_MAP).unwrap().encode();
    for unit in ["1", "A/V", "ohm", "V", "rad"] {
        assert!(
            ClosedProject::pack(&n, F_G, &F_L.replace("\tV/A\t", &format!("\t{unit}\t"))).is_err()
        );
        assert!(ClosedProject::pack(&n, &F_G.replace("V/A", unit), F_L).is_err());
    }
    assert!(ClosedProject::pack(&n, F_G, &F_L.replace("Lc X G", "Lc G X")).is_err());
    let negative_graph = F_G.replace(" V 2.625 ", " V -2.625 ");
    let negative_lock = F_L.replace("\t2.625\tV/A", "\t-2.625\tV/A");
    assert!(
        ClosedProject::pack(&n, &negative_graph, &negative_lock)
            .unwrap()
            .run()
            .is_ok()
    );
}
