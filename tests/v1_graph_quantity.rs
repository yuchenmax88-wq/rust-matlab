use ruat::{
    Matrix, Numeric,
    graph::{Graph, Kind, Port},
};

#[test]
fn compound_ports_retain_signed_angle_and_cycle_powers() {
    let s = Port::real("mV/deg").unwrap();
    assert_eq!(s, Port::real("V/rad").unwrap());
    assert_eq!(s.kind, Kind::CompoundFactors([-1, 0]));
    assert_eq!(s.kind.legacy_graph_kind(), Kind::Ordinary);
    for other in ["V", "V*rad", "V/rad^2", "V/Hz/s"] {
        assert_ne!(s, Port::real(other).unwrap(), "{other}");
    }
    let n = Numeric::from(Matrix::from_csv("2").unwrap());
    assert!((s.scalar_si(&n, "mV/deg").unwrap() - 0.36 / std::f64::consts::PI).abs() < 2e-16);
    assert!(s.scalar_si(&n, "mV").is_err());
    assert_eq!(Port::real("degC").unwrap(), Port::real("degF").unwrap());
    assert_ne!(Port::real("degC").unwrap(), Port::real("K").unwrap());
}

#[test]
fn inferred_gain_checks_a_position_sensors_physical_slope() {
    for (src, ok) in [
        ("mV/deg", true),
        ("V/rad", true),
        ("mV", false),
        ("mV/Hz/s", false),
        ("mV*rad", false),
    ] {
        let doc = format!(
            "ruat-graph 1\ntime 1 0\nblock u constant {src} 2\nblock g gain V 30 deg\n\
             block y scope V\nwire u g\nwire g y"
        );
        let graph = Graph::parse(&doc);
        if ok {
            let run = graph.unwrap().run().unwrap();
            let v = run.waves.signal("y").unwrap().values()[0];
            let expected = if src == "mV/deg" {
                0.060
            } else {
                std::f64::consts::PI / 3.0
            };
            assert!((v - expected).abs() < 2e-15);
        } else {
            assert!(graph.unwrap_err().contains("G_TYPE"));
        }
    }
}

#[test]
fn derived_temporal_and_sqrt_ports_preserve_factors() {
    for (kind, src, bad) in [
        ("integrator V/rad 0", "V/rad/s", "V/s"),
        ("discrete_integrator V/rad 1 0", "V/rad/s", "V/s"),
        ("sampled_integrator V/rad 1 none 0", "V/rad/s", "V/s"),
        ("derivative V/rad 1", "V*s/rad", "V*s"),
        ("sqrt V/rad", "V^2/rad^2", "V^2"),
    ] {
        for unit in [src, bad] {
            let text = format!(
                "ruat-graph 1\ntime 1 1\nblock u constant {unit} 1\nblock g {kind}\n\
                 block y scope V/rad\nwire u g\nwire g y"
            );
            let graph = Graph::parse(&text);
            if unit == src {
                graph.unwrap().run().unwrap();
            } else {
                assert!(graph.unwrap_err().contains("G_TYPE"));
            }
        }
    }
    // Bare real inputs are permitted for native numeric radians, not for
    // a dimensionless cycle-count or a compound angle product.
    for kind in ["sin", "cos", "exp"] {
        let doc = format!("ruat-graph 1\ntime 1 0\nblock g {kind} Hz*s");
        assert!(Graph::parse(&doc).unwrap_err().contains("G_TYPE"));
    }
}

#[test]
fn named_port_keeps_large_and_cancelling_exponents_exactly() {
    // 13 atoms occupy 90 bytes. The ±64 bound applies per atom,
    // not to the cumulative dimensionless angle/cycle exponents.
    let large = ["rad^64"; 13].join("*");
    assert_eq!(large.len(), 90);
    assert_eq!(
        Port::real(&large).unwrap().kind,
        Kind::CompoundFactors([832, 0])
    );
    let paired = ["Hz^64*s^64"; 6].join("*");
    assert_eq!(
        Port::real(&paired).unwrap().kind,
        Kind::CompoundFactors([0, 384])
    );
    let negative = format!("1/{}", ["Hz^64*s^64"; 6].join("/"));
    // Use rad for a large negative exponent independently of SI time limits.
    let inverse = format!("1/{}", ["rad^64"; 13].join("/"));
    assert_eq!(
        Port::real(&inverse).unwrap().kind,
        Kind::CompoundFactors([-832, 0])
    );
    assert_eq!(Port::real("V*deg/deg").unwrap(), Port::real("V").unwrap());
    assert!(Port::real(&negative).is_err()); // SI exponent range remains enforced.
}
