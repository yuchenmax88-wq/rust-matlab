use ruat::Unit;
fn convert(x: f64, from: &str, to: &str) -> ruat::Result<f64> {
    Unit::parse(from)?.convert(x, Unit::parse(to)?)
}
#[test]
fn sensitivities_do_not_convert_to_bare_or_wrongly_signed_quantities() {
    for (a, b) in [
        ("mV/deg", "mV"),
        ("V/rad", "V*rad"),
        ("ohm/rad", "ohm"),
        ("V*Hz*s", "V"),
        ("rad/s^2", "Hz/s"),
        ("Hz*s", "1"),
        ("rad^2", "1"),
    ] {
        for x in [-2., 0., 2.] {
            assert!(convert(x, a, b).is_err(), "{x} {a} -> {b}");
            assert!(convert(x, b, a).is_err(), "{x} {b} -> {a}");
        }
    }
    let sensitivity = convert(2., "mV/deg", "V/rad").unwrap();
    let angle = convert(30., "deg", "rad").unwrap();
    assert!((sensitivity * angle - 0.060).abs() < 1e-15);
    assert_eq!(convert(4., "mV*rad/rad", "V").unwrap(), 0.004);
}
#[test]
fn named_source_rates_and_point_temperatures_keep_their_existing_explicit_contracts() {
    let tau = std::f64::consts::TAU;
    for (v, a, b, expected) in [
        (1., "kHz", "rad/ms", tau),
        (1., "1/ms", "rad/s", 1000.),
        (2., "Hz", "1/s", 2.),
        (0., "degC", "K", 273.15),
        (32., "degF", "K", 273.15),
        (2., "K*V/V", "mK*V/V", 2000.),
        (2., "K/rad", "mK/rad", 2000.),
    ] {
        assert!(
            (convert(v, a, b).unwrap() - expected).abs() < 1e-12,
            "{a} -> {b}"
        );
    }
    for (a, b) in [
        ("degC", "K*V/V"),
        ("K*V/V", "degF"),
        ("°F", "K/rad"),
        ("rad^2/s", "Hz"),
        ("rad", "rad*V/V"),
    ] {
        assert!(convert(1., a, b).is_err(), "{a} -> {b}");
    }
}
