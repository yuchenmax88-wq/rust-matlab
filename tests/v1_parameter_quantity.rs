use ruat::{Axis, Database, Matrix, Project};

const HEADER: &str = "id\trevision\tvalue\tunit\treview\tsource\tconditions\n";
const MODEL: &str = "ruat 1\nstep 1 2\nuse slope CalSlot\nuse dt Tick\nstate theta 30 deg\n\
                     let zero_rate = (theta-theta)/dt\nrate theta = zero_rate\n\
                     let voltage = slope*theta\ntrace voltage V";
fn row(value: &str, unit: &str, rev: u32) -> String {
    format!("Cal\t{rev}\t{value}\t{unit}\tpending\tsynthetic\tposition sensor\n")
}

#[test]
fn parameter_revisions_preserve_named_quantity_factors() {
    for (from, to, valid) in [
        ("mV/deg", "V/rad", true),
        ("mV/deg", "V*s/s/rad", true),
        ("V/Hz/s", "mV*s^-1/Hz", true),
        ("degC", "K", true),
        ("K", "degF", true),
        ("V", "mV", true),
        ("mV/deg", "V", false),
        ("V/rad", "V*rad", false),
        ("V/rad", "V/rad^2", false),
        ("V/rad", "V/Hz/s", false),
        ("Hz", "rad/s", false),
        ("V", "A", false),
        ("degC", "rad*K", false),
    ] {
        // Check both directions; IDs and field schema do not change with order.
        for (a, b) in [(from, to), (to, from)] {
            let db = format!("{HEADER}{}{}", row("2", a, 1), row("3", b, 2));
            let result = Database::parse(&db);
            assert_eq!(result.is_ok(), valid, "{a} -> {b}");
            if let Err(message) = result {
                assert!(message.contains("field or unit changed"), "{message}");
            }
        }
    }
}

#[test]
fn pending_device_import_checks_the_combined_schema() {
    let base = format!("{HEADER}{}", row("slope=2:mV/deg;bias=1:mV", "device", 1));
    for (target, valid) in [("V/rad", true), ("mV", false), ("mV/Hz/s", false)] {
        let batch = format!(
            "{HEADER}{}",
            row(&format!("bias=1:mV;slope=1:{target}"), "device", 2)
        );
        // Both separate files are valid; mismatched revision must fail on combination.
        assert!(Database::parse(&batch).is_ok());
        let result = Database::parse(&base).unwrap().import(&batch);
        assert_eq!(result.is_ok(), valid);
        if let Ok((merged, n)) = result {
            assert_eq!(n, 1);
            assert!(merged.contains("\tpending\t"));
            assert!(Database::parse(&merged).is_ok());
        }
    }
}

#[test]
fn grid_angles_are_physical_sensitivities_not_raw_voltages() {
    let database = format!(
        "{HEADER}{}Tick\t1\t1\ts\tdemo\tsynthetic\telapsed time\n",
        row("2", "mV/deg", 1)
    );
    let db = Database::parse(&database).unwrap();
    let project = Project::pack(&db, MODEL, ["CalSlot=Cal@1", "Tick=Tick@1"]).unwrap();
    let image = project.encode();
    let reopened = Project::parse(&image).unwrap();
    let values = Matrix::from_csv("2,3").unwrap();
    for unit in ["mV/deg", "V/rad", "mV", "mV/Hz/s", "mV*rad", "mV/rad^2"] {
        let cases = reopened.grid(&[Axis {
            slot: "CalSlot",
            unit,
            values: &values,
        }]);
        let scale = match unit {
            "mV/deg" => 30.0 / 1000.0,
            "V/rad" => std::f64::consts::PI / 6.0,
            _ => {
                assert!(cases.unwrap_err().contains("unit mismatch for CalSlot"));
                continue;
            }
        };
        let cases = cases.unwrap();
        assert_eq!(cases.len(), 2);
        for (case, s) in cases.iter().zip([2., 3.]) {
            let [(channel, out_unit, value)] = case.outputs.as_slice() else {
                panic!("expected one physical output");
            };
            assert_eq!((channel.as_str(), out_unit.as_str()), ("voltage", "V"));
            assert!((value - scale * s).abs() < 2e-15);
        }
    }
    assert_eq!(image, reopened.encode());
}
