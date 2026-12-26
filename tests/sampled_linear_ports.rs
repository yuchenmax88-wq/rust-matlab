use ruat::engineering_project::{mixed_workspace::MixedWorkspace, sampled_feedback::ClosedProject};
const DB: &str = include_str!("../validation/fixtures/g3_linear_port/plant.tsv");
const DECK: &str = include_str!("../validation/fixtures/g3_linear_port/plant.physics");
const MAP: &str = include_str!("../validation/fixtures/g3_linear_port/plant.lock");
const GRAPH: &str = include_str!("../validation/fixtures/g3_linear_port/controller.graph");
const LOCK: &str = include_str!("../validation/fixtures/g3_linear_port/feedback.lock");
fn base() -> String {
    MixedWorkspace::pack(DB, DECK, MAP).unwrap().encode()
}
#[test]
fn both_capacitors_satisfy_separate_native_kcl_and_remain_continuous() {
    let p = base();
    let encoded = ClosedProject::pack(&p, GRAPH, LOCK).unwrap().encode();
    let csv = ClosedProject::open(&encoded).unwrap().run().unwrap();
    let rows: Vec<Vec<f64>> = csv
        .lines()
        .skip(1)
        .map(|row| row.split(',').map(|v| v.parse().unwrap()).collect())
        .collect();
    let close = |x: f64, y: f64| assert!((x - y).abs() < 1e-11);
    assert_eq!(rows.len(), 257);
    assert_eq!(rows[0].len(), 21);
    close(rows[0][3], 0.22828125);
    close(rows[0][17], -0.21875);
    close(rows[0][19], -0.10625);
    for x in &rows {
        close(x[17], x[18]);
        close(x[19], x[20]);
        close(x[2], x[19]);
        close(
            x[7],
            0.5 * (0.1875 * x[17].powi(2) + 0.09375 * x[19].powi(2)),
        );
    }
    for ab in rows.windows(2) {
        let (old, x) = (&ab[0], &ab[1]);
        let dt = x[0] - old[0];
        let a = x[17];
        let b = -x[19];
        close(
            0.1875 * (a - old[17]),
            dt * ((x[6] - a) / 3.75 - (a - b) / 2.25),
        );
        close(0.09375 * (b + old[19]), dt * ((a - b) / 2.25 - b / 5.125));
    }
}
#[test]
fn old_ports_cannot_enroll_a_two_capacitor_plant_and_v7_requires_correct_sensor() {
    let p = base();
    for s in [
        LOCK.replace(
            "plant linear capacitor-voltage",
            "plant RC capacitor-voltage",
        ),
        LOCK.replace("capacitor-voltage", "inductor-current"),
        LOCK.replace("sense C2 G B", "sense C2 B G"),
        LOCK.replace("C2 G B", "R1 A B"),
        LOCK.replace("bindings 7", "bindings 6"),
    ] {
        assert!(ClosedProject::pack(&p, GRAPH, &s).is_err());
    }
}
