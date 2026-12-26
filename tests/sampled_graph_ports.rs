use ruat::engineering_project::{mixed_workspace::MixedWorkspace, sampled_feedback::ClosedProject};
const DB: &str = include_str!("../validation/fixtures/g3_graph_ports/plant.tsv");
const NET: &str = include_str!("../validation/fixtures/g3_graph_ports/plant.physics");
const MAP: &str = include_str!("../validation/fixtures/g3_graph_ports/plant.lock");
const GRAPH: &str = include_str!("../validation/fixtures/g3_graph_ports/controller.graph");
const LOCK: &str = include_str!("../validation/fixtures/g3_graph_ports/feedback.lock");
fn plant() -> String {
    MixedWorkspace::pack(DB, NET, MAP).unwrap().encode()
}
#[test]
fn composed_two_tap_fir_reads_the_previous_error_not_the_current_one() {
    let n = plant();
    let model = ClosedProject::pack(&n, GRAPH, LOCK).unwrap();
    let csv = model.run().unwrap();
    let rows: Vec<Vec<f64>> = csv
        .lines()
        .skip(1)
        .map(|v| v.split(',').map(|x| x.parse().unwrap()).collect())
        .collect();
    assert_eq!(rows.len(), 257);
    let mut previous_error = 0.15;
    let mut drive = 0.;
    for (k, row) in rows.iter().enumerate() {
        let e = 0.4125 - row[2];
        if k % 32 == 0 {
            assert!((row[8] - previous_error).abs() < 1e-12);
            drive = 1.375 * e - 0.40625 * previous_error;
            previous_error = e;
        }
        assert!((row[3] - drive).abs() < 1e-12);
        assert!((row[6] - row[2]).abs() < 1e-12);
    }
}
#[test]
fn arbitrary_identifiers_and_declaration_order_are_not_a_controller_template() {
    let p = plant();
    let old = ClosedProject::pack(&p, GRAPH, LOCK).unwrap().run().unwrap();
    let mut graph = GRAPH
        .replace("pickup", "probeNew")
        .replace("mixer", "commandNew");
    let lock = LOCK
        .replace("pickup", "probeNew")
        .replace("mixer", "commandNew");
    let mut lines: Vec<_> = graph.lines().collect();
    lines[3..].reverse();
    graph = lines.join("\n") + "\n";
    let out = ClosedProject::pack(&p, &graph, &lock)
        .unwrap()
        .run()
        .unwrap();
    assert_eq!(old, out);
}
#[test]
fn reject_disconnected_control_cycle_unowned_parameter_and_wrong_role() {
    let p = plant();
    for b in [
        LOCK.replace("role=target.value", "role=lag.initial"),
        LOCK.replace("target.value param0@1", "target.value param0@2"),
        LOCK.replace("drive mixer", "drive scopeOut"),
    ] {
        assert!(ClosedProject::pack(&p, GRAPH, &b).is_err());
    }
    for g in [
        GRAPH.replace("wire lag tap", "wire mixer tap"),
        GRAPH.replace("wire pickup err.1", "wire target err.1"),
        GRAPH.replace("delay V 0.03125", "delay V 0.0625"),
    ] {
        assert!(ClosedProject::pack(&p, &g, LOCK).is_err());
    }
}
