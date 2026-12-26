use ruat::{Catalog, Model};
fn run(step: &str, n: usize, base: f64, power: &str) -> ruat::Result<ruat::Run> {
    let db = Catalog::parse(&format!(
        "id\tvalue\tunit\tsource\ndrive\t{power}\tW\tindependent synthetic meter\n"
    ))?;
    Model::parse(
        &db,
        &format!("ruat 1\nstep {step} {n}\nuse P drive\nstate E {base} J\nrate E = P\ntrace E J\n"),
    )?
    .run()
}
#[test]
fn sub_ulp_power_integrates_without_false_zero_or_rounded_up_drift() {
    for p in [1., -3., 4097.] {
        let b = 1073741824.;
        let power: f64 = p / 16384.;
        let r = run("0.0009765625", 1024, b, &power.to_string()).unwrap();
        for (i, &v) in r.traces[0].values.iter().enumerate() {
            // Binary-exact dyadic product; single round at physical observation.
            assert_eq!(v, b + (i as f64 / 1024.) * power);
        }
    }
}
#[test]
fn unrepresentable_tiny_update_refuses_instead_of_claiming_zero() {
    let r = run("1", 2, 0., "5e-324").unwrap();
    assert_eq!(r.traces[0].values[2], f64::from_bits(2));
    for h in ["0.5", "0.75"] {
        assert!(
            run(h, 2, 0., "5e-324")
                .unwrap_err()
                .contains("below binary64 grid")
        );
    }
}
