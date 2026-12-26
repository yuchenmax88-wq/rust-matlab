use ruat::engineering_project::mixed_workspace::MixedWorkspace as W;
const DB: &str = include_str!("../validation/fixtures/g3_bjt_sources/bias.tsv");
const DECK: &str = include_str!("../validation/fixtures/g3_bjt_sources/bias.physics");
const MAP: &str = include_str!("../validation/fixtures/g3_bjt_sources/bias.lock");

#[test]
fn npn_pins_all_declared_roles_without_implying_temperature_or_beta() {
    W::pack(DB, DECK, MAP).unwrap();
    let equivalent = DB.replace("1e-12\tA", "1\tpA");
    W::pack(&equivalent, DECK, MAP).unwrap();
    // Strict SI revisions: f64(26) * milli differs by one ULP from f64(.026).
    let scaled = DB.replace(".026\tV", "26\tmV");
    W::pack(&scaled, &DECK.replace(".026 V", "26 mV"), MAP).unwrap();
    for wrong in [
        scaled,
        DB.replace(".026\tV", ".026\tK"),
        DB.replace(".985\t1", ".985\trad"),
        DB.replace(".60\t1", "1.5\t1"),
        DB.replace("64\t1", "64\tmol"),
    ] {
        assert!(W::pack(&wrong, DECK, MAP).is_err());
    }
    assert!(W::pack(DB, DECK, &MAP.replace("alpha-forward", "beta-forward")).is_err());
}
#[test]
fn transistor_terminal_permutations_are_not_interchangeable() {
    for labels in ["E B C", "B C E", "C E B", "E C B", "B E C"] {
        let different = DECK.replace("Q C B E", &format!("Q {labels}"));
        assert!(W::pack(DB, &different, MAP).is_err());
        let oriented = MAP.replace("Q:C:B:E", &format!("Q:{}", labels.replace(' ', ":")));
        W::pack(DB, &different, &oriented).unwrap();
    }
}
#[test]
fn pins_saturations_alphas_iteration_default_and_override() {
    let explicit = DECK.replace(".60 1\n", ".60 1 max-iterations 64\n");
    W::pack(DB, &explicit, MAP).unwrap();
    let change = explicit.replace("max-iterations 64", "max-iterations 28");
    assert!(W::pack(DB, &change, MAP).is_err());
    let revision = DB.replace("Qbudget\t1\t64", "Qbudget\t2\t28");
    assert!(W::pack(&revision, &change, MAP).is_err());
    W::pack(&revision, &change, &MAP.replace("Qbudget@1", "Qbudget@2")).unwrap();
}
