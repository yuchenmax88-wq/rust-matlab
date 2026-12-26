use ruat::engineering_project::{mixed_workspace::MixedWorkspace, sampled_feedback::ClosedProject};
const DECK: &str = include_str!("../validation/fixtures/g3_sampled_feedback/plant.physics");
const PDB: &str = include_str!("../validation/fixtures/g3_sampled_feedback/plant.tsv");
const MAP: &str = include_str!("../validation/fixtures/g3_sampled_feedback/plant.lock");
const GRAPH: &str = include_str!("../validation/fixtures/g3_sampled_feedback/controller.graph");
const LOCK: &str = include_str!("../validation/fixtures/g3_sampled_feedback/feedback.lock");
#[test]
fn old_plant_is_immutable_and_controller_commands_the_real_source() {
    let p = MixedWorkspace::pack(PDB, DECK, MAP).unwrap();
    let old = p.run_native().unwrap();
    let plant = p.encode();
    let f = ClosedProject::pack(&plant, GRAPH, LOCK).unwrap().encode();
    let reopened = ClosedProject::open(&f).unwrap();
    assert_eq!(reopened.encode(), f);
    let result = reopened.run().unwrap();
    assert_eq!(result, reopened.run().unwrap());
    let samples: Vec<_> = result
        .lines()
        .skip(1)
        .map(|l| {
            l.split(',')
                .map(|v| v.parse::<f64>().unwrap())
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(samples.len(), 257);
    assert_eq!(
        samples[0],
        [0., 1., -0.25, 2.25, 2.25, 0.009765625, -0.25, -0.5]
    );
    assert!(samples[32][3] != samples[31][3] && samples[32][1] == 1.);
    for w in samples.windows(2) {
        let [old, new] = w else { unreachable!() };
        let dt = new[0] - old[0];
        let be = (old[2] + 4. * dt * old[3]) / (1. + 4. * dt);
        assert!((new[2] - be).abs() < 1e-12 && new[3] == new[4]);
        if new[1] == 0. {
            assert_eq!(new[3], old[3]);
        }
    }
    assert_eq!(p.run_native().unwrap().audit_csv(), old.audit_csv());
}
#[test]
fn feedback_rejects_crossed_missing_or_external_ports_and_locks() {
    let plant = MixedWorkspace::pack(PDB, DECK, MAP).unwrap().encode();
    for (a, b) in [
        ("Ct X G", "Ct G X"),
        ("Vsrc U G", "Ct X G"),
        ("gain@1", "gain@2"),
        ("gain@1", "setpoint@1"),
        ("dense-be-zoh-1", "sparse-free-experimental"),
        ("read-only", "record-drive"),
        ("\t1.5\t1\t", "\t1.5\trad\t"),
        ("\t1.25\tV\t", "\t1.25\tA\t"),
        ("\t0.0625\ts", "\t0.0626\ts"),
    ] {
        let changed = LOCK.replace(a, b);
        assert_ne!(changed, LOCK);
        assert!(ClosedProject::pack(&plant, GRAPH, &changed).is_err());
    }
    for (a, b) in [
        ("error.0", "error.1"),
        ("+-", "++"),
        ("solver discrete", "solver rk4"),
        ("sense constant V 0", "sense constant V 1"),
        ("command scope V", "command scope mV"),
        ("gain V 1.5", "gain V 2"),
        ("p command", "reference command"),
        ("reference constant V 1.25", "reference constant V 1"),
    ] {
        assert!(ClosedProject::pack(&plant, &GRAPH.replace(a, b), LOCK).is_err());
    }
    let a = ClosedProject::pack(&plant, GRAPH, LOCK).unwrap().encode();
    for damaged in [
        a.replace("read-only", "readonly"),
        a.replace("native-controller", "observation"),
        format!("{a}external-drive\n"),
    ] {
        assert!(ClosedProject::open(&damaged).is_err());
    }
}
