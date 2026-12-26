use ruat::engineering_project::mixed_workspace::MixedWorkspace as W;
const DB: &str = include_str!("../validation/fixtures/native_oriented_workspace/m2.tsv");
const MAP: &str = include_str!("../validation/fixtures/native_oriented_workspace/m2.lock");
const DECK: &str = include_str!("../validation/fixtures/g2_mixed_m2/g2.physics");
const P: &str = include_str!("../validation/fixtures/g2_mixed_m2/perm.physics");
#[test]
fn device_identity_comes_from_parsed_terminals_and_clocks_not_names_or_order() {
    for model in [DECK, P] {
        let project = W::pack(DB, model, MAP).unwrap();
        let bytes = project.encode();
        assert_eq!(W::open(&bytes).unwrap().encode(), bytes);
    }
    // Same topology with entirely unrelated labels and sorted node declaration.
    let rename = |s: &str| {
        s.replace(" Y", " BusB")
            .replace(" X", " A1")
            .replace(" G", " Earth")
    };
    let alt = rename(DECK).replace("switch S ", "switch Relay ");
    let alt_map = rename(MAP)
        .replace(":Y:", ":BusB:")
        .replace(":X:", ":A1:")
        .replace(":G:", ":Earth:")
        .replace("S:BusB:", "Relay:BusB:");
    W::pack(DB, &alt, &alt_map).unwrap();
    assert!(W::pack(DB, &alt, MAP).is_err());
}
#[test]
fn unsupported_types_control_direction_and_each_scheduled_parameter_are_checked() {
    for bad in [
        DECK.replace("switch S Y G", "switch S G Y"),
        DECK.replace("0.00007337 s", "0.00007338 s"),
        DECK.replace(
            "schedule open 0.00007337 s closed 0.00024361 s open",
            "schedule closed 0.00007337 s open 0.00024361 s closed",
        ),
        DECK.replace("0.00024361 s open", "0.00024361 s open 0.000300 s closed"),
        DECK.replace("resistor Rbase X G 220 ohm", "current Rbase X G 0.001 A"),
        DECK.replace("capacitor C X G", "capacitor C G X"),
    ] {
        assert!(W::pack(DB, &bad, MAP).is_err());
    }
    for bad in [
        MAP.replace("ground G", "ground Y"),
        MAP.replace("nodes X Y", "nodes Y X"),
        MAP.replace("event:1:time", "event:2:time"),
        MAP.replace("eventOneState@1", "eventOneState@9"),
        MAP.replace("eventTwoState@1", "initialClosed@1"),
    ] {
        assert!(W::pack(DB, DECK, &bad).is_err());
    }
}
#[test]
fn adding_a_branch_needs_no_new_topology_code_or_legacy_widening() {
    let deck = include_str!("../validation/fixtures/g2_mixed_m1/case.physics");
    let db = include_str!("../validation/fixtures/native_m1_workspace/locked.tsv");
    let map = include_str!("../validation/fixtures/native_m1_workspace/parameters.lock");
    let newmap = map
        .replace("ruat-mixed-bindings 1", "ruat-mixed-bindings 2")
        .replace(
            "profile mixed-M1-six-branch",
            "profile native-oriented-scalars",
        )
        .replace(
            "solver native-unified-default\n",
            "solver native-unified-default\nground G\nnodes X Y\n",
        );
    let expanded = format!("{deck}resistor Extra X G 2000 ohm\n");
    let db2 = format!("{db}extraR\t7\t2\tkohm\tdemo\tSynthetic-extra-shunt\tTextual model only\n");
    let map2 = format!("{newmap}Extra:X:G:resistance extraR@7\n");
    let p = W::pack(&db2, &expanded, &map2).unwrap();
    assert!(W::open(&p.encode()).unwrap().run_native().is_ok());
    assert!(
        W::pack(
            &db2,
            &expanded,
            &format!("{map}Extra:X:G:resistance extraR@7\n")
        )
        .is_err()
    );
    assert!(W::pack(&db2, &expanded, &map2.replace("sense:Y:G", "sense:G:Y")).is_err());
}
