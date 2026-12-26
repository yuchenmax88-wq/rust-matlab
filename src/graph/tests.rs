use super::*;
use crate::{Catalog, Database, Matrix, Model, Workspace};
fn simulate(text: &str) -> GraphRun {
    Graph::parse(text).unwrap().run().unwrap()
}
fn series(text: &str) -> Vec<f64> {
    simulate(text).waves.signal("y").unwrap().values().to_vec()
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 2e-11, "{a} vs {b}")
}

#[test]
fn compile_before_execution() {
    let file = include_str!("../../projects/minimal.graph");
    let g = Graph::parse(file).unwrap();
    let r = g.run().unwrap();
    assert_eq!(r.waves.signal("y").unwrap().values(), [6.; 4]);
    assert_eq!(r.accepted, 0);
    for (bad, code) in [
        ("", "G_MISSING"),
        ("wire u triple.1", "G_PORT"),
        ("wire u triple\nwire u triple", "G_DRIVER"),
        ("wire triple triple", "G_LOOP"),
    ] {
        assert!(
            Graph::parse(&file.replace("wire u triple", bad))
                .unwrap_err()
                .contains(code)
        );
    }
    assert!(
        Graph::parse(&file.replace("mV", "mA"))
            .unwrap_err()
            .contains("G_TYPE")
    );
    assert!(Graph::parse(&file.replace("graph 1", "graph 2")).is_err());
    assert_eq!(
        g.blocks().map(|b| b.id.as_str()).collect::<Vec<_>>(),
        ["u", "triple", "y"]
    );
    let file = "ruat-graph 1\ntime 1 1\nblock a scope V\nblock b gain V 2\nblock c gain V 1\nwire b a\nwire b c\nwire c b";
    let msg = Graph::parse(file).unwrap_err();
    assert!(msg.contains("c.0 -> b.0") && msg.contains("b.0 -> c.0") && !msg.contains("a.0"));
}

#[test]
fn ports_kinds_and_review_evidence_are_not_implicit() {
    let p = Port::real("V").unwrap();
    let m: Numeric = Matrix::from_csv("2000").unwrap().into();
    assert_eq!(p.scalar_si(&m, "mV").unwrap(), 2.);
    for u in ["", "1", "A"] {
        assert!(p.scalar_si(&m, u).is_err())
    }
    let row: Numeric = Matrix::from_csv("2,3").unwrap().into();
    assert!(p.scalar_si(&row, "V").is_err());
    let z = Numeric::complex(m.real().clone(), m.real().clone()).unwrap();
    assert!(p.scalar_si(&z, "V").is_err());
    assert_ne!(Port::real("Hz").unwrap(), Port::real("rad/s").unwrap());
    let db = "id\trevision\tvalue\tunit\treview\tsource\tconditions\nSpeed\t1\t-2\trad/s\treviewed\tlegacy\tdemo\n";
    let data = Database::parse(db).unwrap().inspect(None).unwrap();
    assert!(
        data.contains(r#""review_evidence":"missing""#)
            && data.contains(r#""identity_verified":false"#)
    );
    assert!(Database::parse(&db.replace("rad/s", "Hz")).is_err());
    let g = "ruat-graph 1\ntime 1 0\nblock t constant degC 20\nblock s constant degF 50\nblock d difference K degC\nblock y scope K\nwire t d\nwire s d.1\nwire d y";
    close(series(g)[0], 10.);
    assert!(Graph::parse(&g.replace("difference K degC", "sum K +-")).is_err());
}

#[test]
fn legacy_data_and_diagnostics() {
    let g = "ruat-graph 1\ntime 1 1\nblock u constant V 1e999";
    let db = Catalog::parse(include_str!("../../data/catalog.tsv")).unwrap();
    let mut ws =
        Workspace::parse("ruat-workspace 2\ncomplex\tz\t1\t1\t1\t2\nhistory\tz=0").unwrap();
    let before = ws.encode();
    let a = ws.execute_checked("z=2;\nx=1e999").unwrap_err();
    let b = Model::checked(&db, "ruat 1\nstep 1e999 1").unwrap_err();
    let c = Graph::checked(g).unwrap_err();
    assert_eq!([a.code, b.code, c.code], ["E_FINITE"; 3]);
    assert_eq!([a.line, b.line, c.line], [Some(2), Some(2), Some(3)]);
    assert_eq!(ws.encode(), before);
    assert_eq!(ws.numeric("z").unwrap().imaginary().unwrap().values(), [2.]);
    for file in [
        "ruat-workspace 3",
        "ruat-workspace 1\ncomplex\tz\t1\t1\t1\t2",
    ] {
        assert!(Workspace::parse(file).is_err())
    }
    let legacy = include_str!("../../projects/filter.ruat");
    assert!(crate::Project::parse(&legacy.replacen("ruat 2", "ruat 3", 1)).is_err());
    let proj = crate::Project::parse(legacy).unwrap();
    let expected = proj.run().unwrap();
    let saved = proj.encode();
    let restored = crate::Project::parse(&saved).unwrap().run().unwrap();
    assert_eq!(
        crate::report::json(&expected),
        crate::report::json(&restored)
    );
    assert_eq!(crate::report::csv(&expected), crate::report::csv(&restored));
}

#[test]
fn two_rates_expose_old_buffers_before_any_write() {
    let g = "ruat-graph 1
time .012 .012
block one constant 1 1
block ten constant 1 10
block a delay 1 .002 0
block b delay 1 .003 0
block add sum 1 ++
block combine sum 1 +++
block y scope 1
block z scope 1
wire a add
wire one add.1
wire a combine
wire b combine.1
wire ten combine.2
wire add a
wire combine b
wire a y
wire b z";
    let r = simulate(g);
    assert_eq!((r.ticks["a"].len(), r.ticks["b"].len()), (7, 5));
    assert_eq!(
        r.waves.signal("y").unwrap().values(),
        [0., 1., 1., 2., 3., 4., 4., 5., 6.]
    );
    assert_eq!(
        r.waves.signal("z").unwrap().values(),
        [0., 0., 10., 10., 21., 21., 34., 34., 48.]
    );
    assert_eq!(
        Waveforms::parse_csv(&r.waves.csv()).unwrap().time(),
        r.waves.time()
    );
}

#[test]
fn source_discontinuities_use_left_derivatives_and_right_samples() {
    let g = "ruat-graph 1
time 0.1 1
block u step V/s .5 0 1
block x integrator V 0
block y scope V
block source scope V/s
wire u x
wire x y
wire u source";
    let r = simulate(g);
    close(*r.waves.signal("y").unwrap().values().last().unwrap(), 0.5);
    assert_eq!(r.waves.signal("source").unwrap().values()[5], 1.);
    close(
        *series(&g.replace("step V/s .5 0 1", "pulse V/s .03 .2 1 0"))
            .last()
            .unwrap(),
        0.15,
    );
    let sine = g.replace("step V/s .5 0 1", "sine V/s 2 1 0 1");
    close(*series(&sine).last().unwrap(), 1.);
}

#[test]
fn adaptive_rejections_do_not_clock_held_values() {
    let g = "ruat-graph 1
time .3 1
solver rk45 1e-11 1e-11 1e-8 .5
block x integrator V 1
block f gain V/s -20 1/s
block noisy random V .3 42 -1 2
block store delay V .3 0
block first scope V
block second scope V
block y scope V
wire x f
wire f x
wire noisy store
wire noisy first
wire store second
wire x y";
    let r = simulate(g);
    let other = simulate(&g.replace("rk45 1e-11 1e-11 1e-8 .5", "rk4"));
    assert!(r.rejected > 0);
    assert_eq!(r.ticks, other.ticks);
    assert_eq!(r.ticks["noisy"].len(), 4);
    assert_eq!(r.waves.time().last(), Some(&1.));
    let raw = r.waves.signal("first").unwrap().values();
    assert_eq!(raw, other.waves.signal("first").unwrap().values());
    assert_eq!(
        r.waves.signal("second").unwrap().values(),
        [0., raw[0], raw[1], raw[2], raw[2]]
    );
    for (&t, &x) in r
        .waves
        .time()
        .iter()
        .zip(r.waves.signal("y").unwrap().values())
    {
        close(x, (-20. * t).exp())
    }
    assert!(
        Graph::parse(&g.replace("1e-8 .5", ".2 .5"))
            .unwrap()
            .run()
            .unwrap_err()
            .contains("minimum step")
    );
}

#[test]
fn zero_crossings_reset_before_sampling_and_rearm() {
    let g = "ruat-graph 1
time .4 1.25
block u constant V/s 1
block f gain V/s -1
block x integrator V 0
block z integrator V 0
block y scope V
block out scope V
block d hold V .5
wire u x
wire u f
wire f z
wire x y
wire x d
wire d out
event high x rising .5 0
event low z falling -.5 0";
    let r = simulate(g);
    assert_eq!(r.events.len(), 4);
    for (e, (id, t)) in
        r.events
            .iter()
            .zip([("high", 0.5), ("low", 0.5), ("high", 1.), ("low", 1.)])
    {
        assert_eq!(e.id, id);
        close(e.time, t);
        close(e.before.abs(), 0.5);
        assert_eq!(e.after, 0.);
    }
    close(*r.waves.signal("y").unwrap().values().last().unwrap(), 0.25);
    for &v in r.waves.signal("out").unwrap().values() {
        close(v, 0.)
    }
    let mid = simulate(&g.replace("hold V .5", "hold V 2"));
    assert!(mid.waves.time().iter().any(|t| (t - 0.5).abs() < 1e-11));
    let conflict = format!("{g}\nevent clash x rising .5 -1");
    assert!(
        Graph::parse(&conflict)
            .unwrap()
            .run()
            .unwrap_err()
            .contains("conflicting")
    );
}

#[test]
fn vector_routing_and_boolean_ports_are_checked() {
    let g = "ruat-graph 1
time 1 1
block a constant V 3
block b constant V 4
block bus mux V 2
block fan demux V 2
block pick selector V 2 1
block less compare 1 V lt
block inv not 1
block both and 1
block any or 1
block route switch V
block y display V
wire a bus
wire b bus.1
wire bus fan
wire bus pick
wire fan less
wire pick less.1
wire less inv
wire inv both
wire less both.1
wire both any
wire less any.1
wire any route
wire fan.1 route.1
wire a route.2
wire route y";
    assert_eq!(series(g), [4., 4.]);
    for (a, b) in [
        ("mux V 2", "mux V 3"),
        ("wire less inv", "wire a inv"),
        ("wire fan.1", "wire fan.2"),
        ("wire bus fan", "wire a fan"),
        ("2 1\nblock less", "2 2\nblock less"),
        ("V lt", "V xyz"),
    ] {
        assert!(Graph::parse(&g.replace(a, b)).is_err());
    }
}
#[test]
fn nonlinear_memory_and_sampled_integration() {
    let g = "ruat-graph 1
time 1 4
block a ramp V 1 -2
block z dead_zone V -1 1
block r relay V -1 1 -3 3
block l rate_limit V 1 2 1 -3
block c constant V/s 1
block x discrete_integrator V 2 2
block y log V
block rate scope V
block acc scope V
wire a z
wire a r
wire r l
wire c x
wire z y
wire l rate
wire x acc";
    let r = simulate(g);
    assert_eq!(r.waves.signal("y").unwrap().values(), [-1., 0., 0., 0., 1.]);
    assert_eq!(
        r.waves.signal("rate").unwrap().values(),
        [-3., -3., -3., -2., -1.]
    );
    assert_eq!(
        r.waves.signal("acc").unwrap().values(),
        [2., 2., 4., 4., 6.]
    );
    let down = g
        .replace("ramp V 1 -2", "ramp V -1 2")
        .replace("1 -3\nblock c", "1 3\nblock c");
    assert_eq!(
        simulate(&down).waves.signal("rate").unwrap().values(),
        [3., 3., 3., 1., -1.]
    );
}

#[test]
fn rounding_retains_scalar_units_and_uses_native_boundaries() {
    let g = "ruat-graph 1
time .001 .003
solver discrete
block a constant V^2 2.25
block r round V^2
block y scope V^2
wire a r
wire r y";
    let graph = Graph::parse(g).unwrap();
    let r = graph.blocks().find(|b| b.id == "r").unwrap();
    assert_eq!(r.inputs, vec![Port::real("V^2").unwrap()]);
    assert_eq!(r.outputs, vec![Port::real("V^2").unwrap()]);
    let run = simulate(g);
    assert_eq!(run.waves.signal("y").unwrap().values(), [2.; 4]);
    assert!(run.ticks.is_empty() && run.events.is_empty());
    let display_scaled = g
        .replace("round V^2", "round mV^2")
        .replace("scope V^2", "scope mV^2");
    assert_eq!(series(&display_scaled), [2_000_000.; 4]);
    let pv = g
        .replace("constant V^2 2.25", "constant V -2.5")
        .replace("round V^2", "round V")
        .replace("scope V^2", "scope mV");
    assert_eq!(series(&pv), [-3000.; 4]);
    // Ordinary Kelvin differences work, whereas affine display temperatures
    // are rejected. Both values are SI; declared units only scale IO.
    let kelvin = "ruat-graph 1\ntime 1 0\nblock a constant K 2.5\nblock r floor K\nblock y scope K\nwire a r\nwire r y";
    assert_eq!(series(kelvin), [2.]);
    for (bad, code) in [
        ("degC", "absolute temperature is not a linear quantity"),
        ("degF", "absolute temperature is not a linear quantity"),
    ] {
        let text = g
            .replace("round V^2", &format!("round {bad}"))
            .replace("scope V^2", &format!("scope {bad}"));
        assert!(Graph::parse(&text).unwrap_err().contains(code), "{bad}");
    }
    // Only scalars are accepted: this is not elementwise MIMO rounding.
    let vector = "ruat-graph 1\ntime 1 0\nblock a constant 1 1\nblock b constant 1 2\nblock bus mux 1 2\nblock r floor 1\nblock y scope 1\nwire a bus.0\nwire b bus.1\nwire bus r\nwire r y";
    assert!(Graph::parse(vector).unwrap_err().contains("G_TYPE"));
    for op in ["floor", "ceil", "round", "fix"] {
        let text = format!(
            "ruat-graph 1\ntime .001 .002\nsolver discrete\nblock a constant 1 {}\nblock r {op} 1\nblock y scope 1\nwire a r\nwire r y",
            match op {
                "floor" => "-2.5",
                "ceil" => "-1.25",
                "round" => "-2.5",
                "fix" => "-1.25",
                _ => unreachable!(),
            }
        );
        let run = simulate(&text);
        let values = run.waves.signal("y").unwrap().values().to_vec();
        let want = match op {
            "floor" => vec![-3., -3., -3.],
            "ceil" => vec![-1., -1., -1.],
            "round" => vec![-3., -3., -3.],
            "fix" => vec![-1., -1., -1.],
            _ => unreachable!(),
        };
        assert_eq!(values, want, "{op}");
        assert!(run.ticks.is_empty() && run.events.is_empty());
    }
}

#[test]
fn minimum_maximum_preserve_typed_scalars_boundaries_and_return_real_results() {
    let g = "ruat-graph 1
time .001 .003
solver discrete
block a constant V 2.5
block b constant V -1.25
block l minimum V
block h maximum V
block yl scope V
block yh scope mV
wire a l.0
wire b l.1
wire a h.0
wire b h.1
wire l yl
wire h yh";
    let graph = Graph::parse(g).unwrap();
    let l = graph.blocks().find(|b| b.id == "l").unwrap();
    assert_eq!(
        l.inputs,
        vec![Port::real("V").unwrap(), Port::real("V").unwrap()]
    );
    assert_eq!(l.outputs, vec![Port::real("V").unwrap()]);
    let run = simulate(g);
    assert_eq!(run.waves.signal("yl").unwrap().values(), [-1.25; 4]);
    assert_eq!(run.waves.signal("yh").unwrap().values(), [2500.; 4]);
    assert!(run.ticks.is_empty() && run.events.is_empty());
    // A scalar Kelvin difference may take an excess; affine absolute units
    // must be represented as a difference first, not coerced implicitly.
    let kelvin = "ruat-graph 1\ntime 1 0\nblock a constant K -2.5\nblock b constant K 2\nblock m minimum K\nblock y scope K\nwire a m.0\nwire b m.1\nwire m y";
    assert_eq!(series(kelvin), [-2.5]);
    let hz = kelvin
        .replace("minimum K", "maximum Hz")
        .replace("scope K", "scope Hz")
        .replace("constant K -2.5", "constant Hz 2.5");
    assert!(Graph::parse(&hz).unwrap_err().contains("G_TYPE"));
    let difference = "ruat-graph 1\ntime 1 0\nblock a constant degC 20\nblock z constant degC 0\nblock d difference K degC\nblock m minimum K\nblock y scope K\nwire a d\nwire z d.1\nwire d m.0\nwire d m.1\nwire m y";
    // difference(20 degC, 0 degC) is ordinary 20 K, not absolute K. Feeding
    // it to both scalar inputs preserves the type; comparing against an
    // AbsoluteTemperature K constant must reject rather than compare scales.
    assert_eq!(series(difference), [20.]);
    let wrong_kind = "ruat-graph 1\ntime 1 0\nblock a constant degC 20\nblock z constant degC 0\nblock d difference K degC\nblock m maximum K\nblock y scope K\nwire a d\nwire z d.1\nwire d m.0\nwire a m.1\nwire m y";
    assert!(Graph::parse(wrong_kind).unwrap_err().contains("G_TYPE"));
    let affine = "ruat-graph 1\ntime 1 0\nblock a constant degC 2.5\nblock b constant degC -1.25\nblock m maximum degC\nblock y scope degC\nwire a m.0\nwire b m.1\nwire m y";
    assert!(
        Graph::parse(affine)
            .unwrap_err()
            .contains("absolute temperature is not a linear quantity")
    );
    for bad in [
        "minimum V",
        "minimum V 2",
        "maximum 1 2",
        "minimum",
        "maximum 1 1 1",
    ] {
        let doc = format!(
            "ruat-graph 1\ntime 1 0\nblock a constant V 1\nblock m {bad}\nblock y scope V\nwire a m\nwire m y"
        );
        assert!(Graph::parse(&doc).is_err(), "{bad}");
    }
    for bad in ["minimum 1", "maximum 1"] {
        let doc = format!(
            "ruat-graph 1\ntime 1 0\nblock a constant V 1\nblock m {bad}\nblock y scope V\nwire a m\nwire m y"
        );
        assert!(Graph::parse(&doc).unwrap_err().contains("G_TYPE"), "{bad}");
    }
}

#[test]
fn minimum_maximum_tie_break_combine_with_switching_and_delayed_feedback() {
    // Opposite-signed finite operands exercise both selectors and ties,
    // without claiming a NaN or signed-zero result.
    let both = "ruat-graph 1\ntime 1 0\nblock hi constant V 2.5\nblock neg constant V -2.5\nblock l maximum V\nblock h minimum V\nblock yl scope V\nblock yh scope V\nwire hi l.0\nwire neg l.1\nwire hi h.0\nwire neg h.1\nwire l yl\nwire h yh";
    let r = simulate(both);
    assert_eq!(r.waves.signal("yl").unwrap().values(), [2.5]);
    assert_eq!(r.waves.signal("yh").unwrap().values(), [-2.5]);
    // Direct combinational feedback is rejected, even with a constant guard.
    // Breaking the cycle with an explicit unit delay permits the recurrence.
    let direct = "ruat-graph 1\ntime 1 1\nblock a constant 1 2.5\nblock r maximum 1\nblock s sum 1 ++\nwire a r.0\nwire r s.0\nwire s r.1\nwire r s.1";
    assert!(Graph::parse(direct).is_err());
    let feedback = "ruat-graph 1\ntime .001 .003\nsolver discrete\nblock c constant 1 1\nblock s sum 1 ++\nblock d delay 1 .001 0\nblock m maximum 1\nblock y scope 1\nwire c s.0\nwire d s.1\nwire s d\nwire d m.0\nwire c m.1\nwire m y";
    // d is updated from the full sum (including the delayed copy): d[n+1] = s[n] = 1+d[n].
    let r = simulate(feedback);
    assert_eq!(r.waves.signal("y").unwrap().values(), [1., 1., 2., 3.]);
    assert_eq!(
        r.ticks.get("d").map(Vec::as_slice),
        Some(&[0., 0.001, 0.002, 0.003][..])
    );
    assert!(r.events.is_empty());
}

#[test]
fn rounding_rejects_unknown_modes_boolean_vectors_affine_units_and_nonfinite_values() {
    for (label, text, code) in [
        (
            "rounding unknown",
            "ruat-graph 1\ntime 1 0\nblock a constant 1 1\nblock r trunc 1\nblock y scope 1\nwire a r\nwire r y",
            "invalid trunc configuration",
        ),
        (
            "rounding wrong arity",
            "ruat-graph 1\ntime 1 0\nblock a constant 1 1\nblock r round 1 2\nblock y scope 1\nwire a r\nwire r y",
            "invalid round configuration",
        ),
        (
            "rounding boolean",
            "ruat-graph 1\ntime 1 0\nblock a constant 1 1\nblock b constant 1 2\nblock c compare 1 1 gt\nblock r round 1\nblock y scope 1\nwire a c\nwire b c.1\nwire c r\nwire r y",
            "G_TYPE",
        ),
        (
            "rounding celsius",
            "ruat-graph 1\ntime 1 0\nblock a constant degC 2.5\nblock r round degC\nblock y scope degC\nwire a r\nwire r y",
            "absolute temperature is not a linear quantity",
        ),
    ] {
        let error = Graph::parse(text).unwrap_err();
        assert!(error.contains(code), "{label}: {error}");
    }
    // These ordinary real values round without overflow or NaN in the core.
    // The public scope conversion checks finite representability at IO.
    for (value, expected) in [
        ("1e15", 1e15),
        ("-1e15", -1e15),
        // The adjacent binary64 number below 0.5 is not a tie.
        ("0.49999999999999994", 0.),
        ("0.5000000000000001", 1.),
        ("-0.5", -1.),
        ("0.5", 1.),
        ("-0.49999999999999994", -0.),
        ("-0.5000000000000001", -1.),
    ] {
        let g = format!(
            "ruat-graph 1\ntime 1 0\nblock a constant 1 {value}\nblock r round 1\nblock y scope 1\nwire a r\nwire r y"
        );
        assert_eq!(series(&g), [expected], "{value}");
    }
    // Delayed feedback: f[n+1] = floor(2.5 + f[n]), f[0] = 0.
    // Values 2,4,...,10 are exact integers, so Floor is identity after t=0.
    let g = "ruat-graph 1\ntime .001 .004\nsolver discrete\nblock a constant 1 2.5\nblock r floor 1\nblock s sum 1 ++\nblock d delay 1 .001 0\nblock y scope 1\nwire a s.0\nwire d s.1\nwire s r\nwire r d\nwire r y";
    let run = simulate(g);
    assert_eq!(
        run.waves.signal("y").unwrap().values(),
        [2., 4., 6., 8., 10.]
    );
    assert_eq!(
        run.ticks.get("d").map(Vec::as_slice),
        Some(&[0., 0.001, 0.002, 0.003, 0.004][..])
    );
    assert!(run.events.is_empty());
}

#[test]
fn sqrt_preserves_real_unit_contracts_and_rejects_negative_values() {
    let g = "ruat-graph 1
time .001 .004
solver discrete
block a constant V^2 4
block r sqrt V
block y scope V
wire a r
wire r y";
    let graph = Graph::parse(g).unwrap();
    let r = graph.blocks().find(|b| b.id == "r").unwrap();
    assert_eq!(r.inputs, vec![Port::real("V^2").unwrap()]);
    assert_eq!(r.outputs, vec![Port::real("V").unwrap()]);
    let run = simulate(g);
    assert_eq!(run.waves.signal("y").unwrap().values(), [2.; 5]);
    assert!(run.ticks.is_empty() && run.events.is_empty());
    // The declared output unit is display scaling for the SI root, not an
    // input-side scaling factor and not an inferred fractional SI base unit.
    let scaled = g
        .replace("sqrt V", "sqrt mV")
        .replace("scope V\n", "scope mV\n");
    let run = simulate(&scaled);
    assert_eq!(run.waves.signal("y").unwrap().values(), [2000.; 5]);
    let zero = g.replace(" 4\nblock r", " 0\nblock r");
    assert_eq!(series(&zero), [0.; 5]);
    let zero_signed = g.replace(" 4\nblock r", " -0\nblock r");
    assert!(
        series(&zero_signed)
            .iter()
            .all(|v| *v == 0. && v.is_finite())
    );
    let scale = g.replace("scope V", "scope mV");
    assert_eq!(series(&scale), [2000.; 5]);
    let root = g.replace(" 4\nblock r", " 2.25\nblock r");
    assert_eq!(series(&root), [1.5; 5]);
    let tiny = g.replace(" 4\nblock r", " 1e-12\nblock r");
    for v in series(&tiny) {
        close(v, 1e-6);
    }
    for (label, text, code) in [
        (
            "unsquared-input",
            g.replace("constant V^2 4", "constant V 4"),
            "G_TYPE",
        ),
        (
            "fourth-power-input",
            g.replace("constant V^2 4", "constant V^4 4"),
            "G_TYPE",
        ),
        (
            "different-quantity",
            g.replace("constant V^2 4", "constant A^2 4"),
            "G_TYPE",
        ),
        (
            "affine-output-unit",
            g.replace("sqrt V", "sqrt degC"),
            "absolute temperature is not a linear quantity",
        ),
        (
            "angular-output-unit",
            g.replace("sqrt V", "sqrt rad"),
            "G_TYPE sqrt requires an ordinary real output unit",
        ),
        (
            "exponent-overflow-after-squaring",
            "ruat-graph 1\ntime 1 0\nblock a constant m^64 1\nblock r sqrt m^33\nblock y scope m^33\nwire a r\nwire r y".to_string(),
            "unit exponent exceeds limit",
        ),
    ] {
        let error = Graph::parse(&text).unwrap_err();
        assert!(error.contains(code), "{label}: {error}");
    }
    let negative = g.replace(" 4\nblock r", " -1\nblock r");
    let neg_zero = g.replace(" 4\nblock r", " -0\nblock r");
    assert!(series(&neg_zero).iter().all(|v| *v == 0.));
    let err = Graph::parse(&negative)
        .unwrap()
        .run()
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("G_EVAL r.0 t=0: square root of negative input"),
        "{err}"
    );
    assert_eq!(series(g), [2.; 5]);
}

#[test]
fn native_relay_hysteresis_uses_first_decision_and_preserves_legacy_relay() {
    // Synthetic sampled recurrence with a .002 s grid. Inputs at each tick:
    // [.25,.75,.5,.375,-.25,-.5,-.75,0,.5]. Native Relay is sampled on the
    // same grid and holds its state inside the band (-.5,.5). This hand-checked
    // sequence is separate from the independently measured native fixtures.
    let g = "ruat-graph 1
time .002 .016
solver discrete
block a constant 1 .25
block s1 step 1 .002 0 .5
block s2 step 1 .004 0 -.25
block s3 step 1 .006 0 -.125
block s4 step 1 .008 0 -.625
block s5 step 1 .010 0 -.25
block s6 step 1 .012 0 -.25
block s7 step 1 .014 0 .75
block s8 step 1 .016 0 .5
block sum sum 1 +++++++++
block r native_relay 1 -.5 .5 -3 5
block y scope 1
wire a sum
wire s1 sum.1
wire s2 sum.2
wire s3 sum.3
wire s4 sum.4
wire s5 sum.5
wire s6 sum.6
wire s7 sum.7
wire s8 sum.8
wire sum r
wire r y";
    let r = simulate(g);
    assert_graph_samples(
        r.waves.signal("y").unwrap().values(),
        &[-3., 5., 5., 5., 5., -3., -3., -3., 5.],
    );
    assert_eq!(r.waves.signal("y").unwrap().values().len(), 9);

    // A high first sample initializes On, while an in-band first sample with
    // unknown history falls back to Off. Equal thresholds prefer On. Ordered
    // negative thresholds are values in U, not Boolean gates.
    for (id, decl, input, expected) in [
        ("high-first", "native_relay 1 -.5 .5 -3 5", "1", 5.),
        ("inside-first", "native_relay 1 -.5 .5 -3 5", "0", -3.),
        ("low-first", "native_relay 1 -.5 .5 -3 5", "-1", -3.),
        ("equal-on", "native_relay 1 .5 .5 -3 5", ".5", 5.),
        ("equal-off", "native_relay 1 .5 .5 -3 5", ".49", -3.),
        ("negative-on", "native_relay 1 -1 -.25 -7 4", "-.25", 4.),
        ("negative-off", "native_relay 1 -1 -.25 -7 4", "-1.1", -7.),
        ("negative-band", "native_relay 1 -1 -.25 -7 4", "-.5", -7.),
        ("zero-on", "native_relay 1 0 0 -7 4", "0", 4.),
    ] {
        let doc = format!(
            "ruat-graph 1\ntime 1 0\nblock u constant 1 {input}\nblock r {decl}\nblock y scope 1\nwire u r\nwire r y"
        );
        assert_eq!(series(&doc), [expected], "{id}");
    }
    // The legacy primitive stays available and still requires strictly
    // ordered thresholds. New native rules are opt-in.
    let legacy = "ruat-graph 1
time 1 0
block u constant 1 1
block r relay 1 -.5 .5 -3 5
block y scope 1
wire u r
wire r y";
    assert_eq!(series(legacy), [5.]);
    let legacy_inside = legacy.replace("constant 1 1", "constant 1 0");
    assert_eq!(series(&legacy_inside), [-3.]);

    // At equality with paired thresholds, On takes precedence regardless of
    // the previous state. At Equal tests, the first sample at .5 goes On.
    let equal_feedback = "ruat-graph 1
time 1 2
solver discrete
block r native_relay 1 .5 .5 -3 5
block d delay 1 1 2
block base constant 1 .5
block y scope 1
wire d r
wire r d
wire base y
block y2 scope 1
wire r y2";
    // r[0]=On(5), d[0]=2 => r[1]=On(5); endpoints t=0,1,2 all output 5. The
    // channel y is the constant .5 baseline, and y2 holds the relay's On value.
    let eq = simulate(equal_feedback);
    assert_eq!(eq.waves.signal("y2").unwrap().values(), [5., 5., 5.]);
    assert_eq!(eq.waves.signal("y").unwrap().values(), [0.5, 0.5, 0.5]);
    // In the band with a feedback update, the old held output stays. A
    // UnitDelay of the relay output as its own input starts at zero: first
    // decision is Off, and every subsequent in-band sample preserves Off.
    let first_off = "ruat-graph 1
time 1 2
solver discrete
block r native_relay 1 -.5 .5 -3 5
block d delay 1 1 0
block y scope 1
wire r d
wire d r
wire r y";
    assert_eq!(series(first_off), [-3., -3., -3.]);

    // Unit-aware U arguments are honored, and typed inputs are still checked.
    let unitful = "ruat-graph 1
time 1 0
block u constant mV 100
block r native_relay mV -500 500 -2000 3000
block y scope V
wire u r
wire r y";
    assert_graph_samples(&series(unitful), &[-2.]);
    assert!(
        Graph::parse(&unitful.replace("constant mV 100", "constant A 100"))
            .unwrap_err()
            .contains("G_TYPE")
    );

    for (decl, code) in [
        ("native_relay 1 .5 -.5 -3 5", "G_BLOCK"),
        ("native_relay 1 -.5 .5 -3", "G_BLOCK"),
        ("native_relay 1 NaN .5 -3 5", "G_BLOCK"),
        ("native_relay 1 -.5 inf -3 5", "G_BLOCK"),
        ("native_relay 1 -.5 .5 -inf 5", "G_BLOCK"),
        ("native_relay 1 -.5 .5 -3 5 extra", "G_BLOCK"),
    ] {
        let doc = format!("ruat-graph 1\ntime 1 0\nblock r {decl}");
        assert!(
            Graph::parse(&doc).unwrap_err().contains(code),
            "{decl} should reject with {code}"
        );
    }
    let direct = "ruat-graph 1\ntime 1 0\nblock r native_relay 1 -.5 .5 -3 5\nwire r r";
    assert!(Graph::parse(direct).unwrap_err().contains("G_LOOP"));
    // A sampled unit-delay feedback path is still allowed; the combinational
    // path through a relay's input cannot close directly on its own output.
    let delayed = "ruat-graph 1\ntime 1 2\nsolver discrete
block r native_relay 1 -.5 .5 -3 5
block d delay 1 1 1
block y scope 1
wire d r
wire r d
wire r y";
    // x[n+1]=Relay(x[n]): d outputs previous held r; r initial on from high
    // input before any prior sample. x=[1,5,5], so samples are [5,5,5].
    assert_eq!(series(delayed), [5., 5., 5.]);
}

#[test]
fn native_switch_matches_saved_threshold_rules_and_preserves_legacy_switch() {
    // A nominal one-step table covers strict and inclusive thresholds, small
    // real controls and signed thresholds; all node ports share unit 1.
    // (Measured native reference cases live in tests/slx_export.rs.)
    for (id, criterion, threshold, control, expected) in [
        ("greater-below", "gt", ".25", ".249", -7.),
        ("greater-at", "gt", ".25", ".25", -7.),
        ("greater-above", "gt", ".25", ".251", 3.25),
        ("ge-below", "ge", ".25", ".249", -7.),
        ("ge-at", "ge", ".25", ".25", 3.25),
        ("ge-above", "ge", ".25", ".251", 3.25),
        ("gt-zero-at", "gt", "0", "0", -7.),
        ("ge-zero-at", "ge", "0", "0", 3.25),
        ("ne-zero-at", "ne", "0", "0", -7.),
        ("ne-positive-tiny", "ne", "0", "1e-300", 3.25),
        ("ne-negative-tiny", "ne", "0", "-1e-300", 3.25),
        ("ge-negative-at", "ge", "-.5", "-.5", 3.25),
        ("gt-negative-at", "gt", "-.5", "-.5", -7.),
        ("ge-negative-below", "ge", "-.5", "-.501", -7.),
        (
            "ne-ignores-zero-threshold-value",
            "ne",
            ".25",
            "1e-300",
            3.25,
        ),
    ] {
        let doc = format!(
            "ruat-graph 1\ntime 1 0\nblock t constant 1 3.25\nblock f constant 1 -7\nblock c constant 1 {control}\nblock s native_switch 1 {criterion} {threshold}\nblock y scope 1\nwire t s.0\nwire c s.1\nwire f s.2\nwire s y"
        );
        assert_eq!(series(&doc), [expected], "{id}");
    }
    // A sampling delay breaks the algebraic loop. With d0=1 and negated
    // feedback, the sampled control alternates -1,+1,-1,+1 and the switch
    // chooses the false/true branch on each grid point.
    let feedback = "ruat-graph 1
time 1 3
solver discrete
block t constant 1 9
block f constant 1 -4
block s native_switch 1 ge 0
block d delay 1 1 1
block inv gain 1 -1
block y scope 1
wire t s.0
wire inv s.1
wire f s.2
wire s d
wire d inv
wire s y";
    assert_eq!(series(feedback), [-4., 9., -4., 9.]);
    // Ports carry physical dimensions while numeric values converge in SI.
    // Compatible V/mV channels on any port convert to the same selectable
    // signal; an incompatible dimension on any of the three inputs or the
    // output is rejected even if that arm would not be selected at run time.
    let typed = "ruat-graph 1\ntime 1 0\nblock t constant mV 100\nblock f constant mV -200\nblock c constant mV 250\nblock s native_switch mV gt 250\nblock y scope mV\nwire t s.0\nwire c s.1\nwire f s.2\nwire s y";
    assert_eq!(series(typed), [-200.]);
    assert_eq!(
        series(&typed.replace("block t constant mV 100", "block t constant V 1")),
        [-200.]
    );
    assert_eq!(
        series(&typed.replace("block f constant mV -200", "block f constant V -0.2")),
        [-200.]
    );
    assert_eq!(
        series(&typed.replace("block y scope mV", "block y scope V")),
        [-0.2]
    );
    for (old, new) in [
        ("block t constant mV 100", "block t constant A 0.1"),
        ("block f constant mV -200", "block f constant A -0.2"),
        ("block c constant mV 250", "block c constant A 0.25"),
        ("block y scope mV", "block y scope A"),
    ] {
        let bad = typed.replace(old, new);
        assert!(
            Graph::parse(&bad).is_err(),
            "mismatched unit {old} -> {new} must fail"
        );
    }
    // Legacy boolean-controlled switch selects true at gate != 0 and keeps
    // its original real bases and V-compatible scale.
    let legacy = "ruat-graph 1\ntime 1 0\nblock a constant V 4\nblock b constant V 2\nblock less compare 1 V lt\nblock t constant V 9\nblock f constant V -4\nblock s switch V\nblock y scope V\nwire a less\nwire b less.1\nwire less s\nwire t s.1\nwire f s.2\nwire s y";
    // 4 < 2 is false, so the legacy selects its third input (-4).
    assert_eq!(series(legacy), [-4.]);
    let swapped = legacy.replace("wire a less\nwire b less.1", "wire b less\nwire a less.1");
    assert_eq!(series(&swapped), [9.]);
    for (decl, code) in [
        ("native_switch 1 gt .25 extra", "G_BLOCK"),
        ("native_switch 1 lt .25", "G_BLOCK"),
        ("native_switch 1 ge NaN", "G_BLOCK"),
        ("native_switch 1 gt inf", "G_BLOCK"),
        ("native_switch boolean 0 0", "G_BLOCK"),
    ] {
        let doc = format!("ruat-graph 1\ntime 1 0\nblock s {decl}");
        assert!(
            Graph::parse(&doc).unwrap_err().contains(code),
            "{decl} should reject with {code}"
        );
    }
    let direct = "ruat-graph 1\ntime 1 0\nblock s native_switch 1 ge 0\nwire s s.1";
    assert!(Graph::parse(direct).is_err());
    let direct = "ruat-graph 1\ntime 1 0\nblock t constant 1 1\nblock f constant 1 0\nblock s native_switch 1 ge 0\nblock y display 1\nwire f s.2\nwire s s.1\nwire s y\nwire t s.0";
    assert!(Graph::parse(direct).unwrap_err().contains("G_LOOP"));
}

#[test]
fn nonlinear_math_and_invalid_configurations() {
    let g = "ruat-graph 1
time 1 0
block a constant V -2
block b constant V 2
block x abs V
block p power V^2 V 2
block d divide V V^2 V
block y scope V
wire a x
wire x p
wire p d
wire b d.1
wire d y";
    assert_eq!(series(g), [2.]);
    let msg = Graph::parse(&g.replace("constant V 2", "constant V 0"))
        .unwrap()
        .run()
        .unwrap_err();
    assert!(msg.contains("d.0 t=0") && msg.contains("division by zero"));
    for bad in [
        "random V 0 1 0 1",
        "pulse V 1 1 0 1",
        "sine V 1 0 0 0",
        "step V NaN 1 2",
        "gain V 1 degC",
        "power V V 2",
        "divide V V V",
        "dead_zone V 1 1",
        "saturation V 1 -1",
        "relay V 1 0 1 2",
        "rate_limit V 1 0 2 1",
        "delay V -1 0",
        "hold V 0",
        "integrator V inf",
        "derivative V 0",
        "sampled_pid V 0 V 1 1 0 0 0 1",
        "pid V V 1 1 1 0 0 1",
        "transfer V V 1,2 1",
        "state_space V V 0,1 1 1 0 0",
    ] {
        assert!(
            Graph::parse(&format!("ruat-graph 1\ntime 1 0\nblock u {bad}"))
                .unwrap_err()
                .contains("G_BLOCK"),
            "{bad}"
        );
    }
}

#[test]
fn signum_preserves_typed_sign_and_delayed_feedback_without_state() {
    for (unit, value, expected) in [
        ("1", "2.5", 1.),
        ("1", "-2.5", -1.),
        ("1", "0", 0.),
        ("1", "-0", 0.),
        ("V", "-2.5", -1.),
        ("mV", "-2500", -1.),
        ("K", "20", 1.),
        ("A", "0.001", 1.),
        ("A", "0.0001", 1.),
        ("V", "5e-324", 1.),
        ("V", "-1e-300", -1.),
    ] {
        let g = format!(
            "ruat-graph 1\ntime 1 0\nblock a constant {unit} {value}\nblock s signum {unit}\nblock y scope {unit}\nwire a s\nwire s y"
        );
        let actual = series(&g);
        assert_eq!(actual.len(), 1, "{unit} {value}");
        // The native graph stores numbers in SI and records a scope in its
        // declared display unit. Signum returns unit direction (±1 in SI),
        // not the magnitude of its input.
        let want = crate::units::Unit::parse(unit)
            .unwrap()
            .from_si(expected)
            .unwrap();
        close(actual[0], want);
    }
    // Signum is a direct combinational operation. Summing its output with a
    // delayed copy exercises only delayed feedback, never a phantom memory.
    let feedback = "ruat-graph 1\ntime 1 3\nblock a step 1 0 1 2\nblock s signum 1\nblock d delay 1 1 0\nblock sum sum 1 ++\nblock y scope 1\nwire a sum.0\nwire d sum.1\nwire sum s\nwire s d\nwire d y";
    let run = simulate(feedback);
    // Step at zero outputs 2 on the grid. d[0]=0, sign(sum)=+1 and that
    // sign is latched into the UnitDelay for t=1. Thereafter the sampled
    // recurrence holds d=1 and sum=2+d=3, while its sign stays +1.
    // Only the delay ticks.
    let expected = [0., 1., 1., 1.];
    let actual = run.waves.signal("y").unwrap().values();
    assert_eq!(actual.len(), expected.len());
    for (have, want) in actual.iter().zip(expected) {
        close(*have, want);
    }
    assert_eq!(
        run.ticks.get("d").map(Vec::as_slice),
        Some(&[0., 1., 2., 3.][..])
    );
    let sum_view = feedback.replace("wire d y", "wire sum y");
    let sum_run = simulate(&sum_view);
    assert_eq!(
        sum_run.waves.signal("y").unwrap().values(),
        [2., 3., 3., 3.]
    );
    let direct = feedback
        .replace("wire d sum.1", "wire s sum.1")
        .replace("wire s d\n", "");
    assert!(
        Graph::parse(&direct).is_err(),
        "feedback bypassing delay must fail"
    );
    // UnitDelay is a memory barrier: its stored value, not the freshly
    // computed sum node, is what enters the sign at that point. A direct
    // wire s -> sum.1 is the cycle case above, whereas the registered d->sum
    // link is intentionally not algebraic at that sample.
    for bad in ["signum V 1", "signum V V", "signum mV A"] {
        let doc = format!(
            "ruat-graph 1\ntime 1 0\nblock a constant V 1\nblock s {bad}\nblock y scope V\nwire a s\nwire s y"
        );
        let result = Graph::parse(&doc).and_then(|g| g.run());
        assert!(
            result.is_err(),
            "{bad}: signum must not accept a gain or value argument"
        );
    }
    for bad in ["signum K", "signum degC", "signum degF"] {
        let doc = format!(
            "ruat-graph 1\ntime 1 0\nblock a constant V 1\nblock s {bad}\nblock y scope V\nwire a s\nwire s y"
        );
        assert!(
            Graph::parse(&doc).is_err(),
            "{bad}: invalid signum dimension"
        );
    }
    let pure_direct =
        "ruat-graph 1\ntime 1 1\nblock s signum 1\nblock a sum 1 ++\nwire a s\nwire s a";
    assert!(Graph::parse(pure_direct).is_err());
}
#[test]
fn transfer_state_space_and_filtered_derivative() {
    let g = "ruat-graph 1
time .01 1
block a constant V 1
block plant transfer V V 1 1,1
block ss state_space V V -1 1 1 0 0
block diff derivative V/s 1
block y scope V
block z scope V
block d scope V/s
wire a plant
wire plant y
wire a ss
wire ss z
wire a diff
wire diff d";
    let r = simulate(g);
    for (i, &t) in r.waves.time().iter().enumerate() {
        let e = (-t).exp();
        for name in ["y", "z", "d"] {
            let want = if name == "d" { e } else { 1. - e };
            assert!((r.waves.signal(name).unwrap().values()[i] - want).abs() < 1e-9);
        }
    }
    for plant in ["transfer V V 1,2 1,1", "state_space V V -1 1 1 1 0"] {
        let direct = g
            .replace("transfer V V 1 1,1", plant)
            .replace("wire a plant", "wire plant plant");
        assert!(Graph::parse(&direct).unwrap_err().contains("G_LOOP"));
    }
    assert_eq!(
        *series(&g.replace("wire a plant", "wire plant plant"))
            .last()
            .unwrap(),
        0.
    );
}

#[test]
fn sampled_pid_changes_only_at_ticks() {
    let g = "ruat-graph 1
time 0.25 1
block u constant K 1
block c pid W K 1 1 0 0 0 3
block d sampled_pid W .5 K 1 1 0 0 0 3
block y scope W
block z scope W
wire u c
wire u d
wire c y
wire d z";
    let r = simulate(g);
    assert_eq!(
        r.waves.signal("y").unwrap().values(),
        [1., 1.25, 1.5, 1.75, 2.]
    );
    assert_eq!(
        r.waves.signal("z").unwrap().values(),
        [1., 1., 1.5, 1.5, 2.]
    );
}

fn assert_graph_samples(got: &[f64], expected: &[f64]) {
    assert_eq!(got.len(), expected.len(), "sample count");
    for (i, (actual, want)) in got.iter().zip(expected).enumerate() {
        assert!(
            (actual - want).abs() < 1e-12 * want.abs().max(1.),
            "sample {i}: actual {actual}, expected {want}"
        );
    }
}

#[test]
fn sampled_integrator_reset_observes_previous_gate_with_units_and_feedback() {
    // Rate is 1 V/s and p=.001 s; z[n+1]=z[n]+.001*rate unless reset first.
    // Gate and inverse-gate both start at 0 at t=0, then change at .002.
    // The falling gate starts at one and drops to zero at .002, so its
    // accumulator resets at .002. Rising gate starts at zero, becomes one
    // at .002 and resets its output at .003 to initial 2 V.
    let g = "ruat-graph 1
time .001 .006
solver discrete
block rate constant V/s 1
block gate step 1 .002 0 1
block inv step 1 .002 1 0
block rise sampled_integrator V .001 rising 2
block fall sampled_integrator V .001 falling 3
block a scope V
block b scope V
wire rate rise.0
wire gate rise.1
wire rate fall.0
wire inv fall.1
wire rise a
wire fall b";
    let r = Graph::parse(g).unwrap().run().unwrap();
    assert_eq!(r.ticks.len(), 2);
    assert!(r.ticks.values().all(|t| t.len() == 7));
    assert_eq!(
        r.waves.time(),
        [0., 0.001, 0.002, 0.003, 0.004, 0.005, 0.006]
    );
    assert_graph_samples(
        r.waves.signal("a").unwrap().values(),
        &[2., 2.001, 2., 2.001, 2.002, 2.003, 2.004],
    );
    assert_graph_samples(
        r.waves.signal("b").unwrap().values(),
        &[3., 3.001, 3., 3.001, 3.002, 3.003, 3.004],
    );
    // Raw numeric gates are compared against zero: 1 -> -1 is a falling
    // edge, not a rising edge, and the negative held level stays inactive.
    let signed = "ruat-graph 1
time .5 1
solver discrete
block rate constant V/s 1
block neg gate
    block gate step 1 .5 1 -1
block rise sampled_integrator V .5 rising 4000
block fall sampled_integrator V .5 falling 4
block a scope V
block b scope V
wire rate rise.0
wire gate rise.1
wire rate fall.0
wire gate fall.1
wire rise a
wire fall b";
    let r = Graph::parse(&signed.replace("block neg gate\n", ""))
        .unwrap()
        .run()
        .unwrap();
    assert!(r.ticks["rise"].len() == 3 && r.ticks["fall"].len() == 3);
    assert_graph_samples(
        r.waves.signal("a").unwrap().values(),
        &[4000., 4000.5, 4001.],
    );
    assert_graph_samples(r.waves.signal("b").unwrap().values(), &[4., 4., 4.5]);
    // SI state/rate conversion and display units: dimensionless real gate
    // 500 falls to -500 at .5 with one V/s rate and IC 2000 mV. State is
    // [2 V,2.5 V,2 V] in SI; the mV output converts it to [2000,2500,2000].
    let units = "ruat-graph 1
time .5 1
solver discrete
block rate constant V/s 1
block gate step 1 .5 500 -500
block acc sampled_integrator mV .5 falling 2000
block y scope mV
wire rate acc.0
wire gate acc.1
wire acc y";
    let r = Graph::parse(units).unwrap().run().unwrap();
    assert_graph_samples(
        r.waves.signal("y").unwrap().values(),
        &[2000., 2000., 2500.],
    );
    // The gate can be any same-unit signal, including a delayed Step. The
    // initial high gate only establishes the previous sampled level; no
    // synthetic falling edge occurs at t=0.
    let feedback = "ruat-graph 1
time .5 1
solver discrete
block rate constant V/s 1
block acc sampled_integrator V .5 falling 0.25
block gate step 1 .5 1 0
block y scope V
block delayed scope 1
block d delay 1 .5 1
wire rate acc.0
wire gate d
wire d acc.1
wire d delayed
wire acc y";
    let r = Graph::parse(feedback).unwrap().run().unwrap();
    assert_graph_samples(r.waves.signal("delayed").unwrap().values(), &[1., 1., 0.]);
    assert_graph_samples(r.waves.signal("y").unwrap().values(), &[0.25, 0.75, 0.25]);
    // Malformed reset programs and typed ports reject at parse time.
    for (bad, code) in [
        ("block acc sampled_integrator V 0 rising 2", "G_BLOCK"),
        ("block acc sampled_integrator V inf rising 2", "G_BLOCK"),
        ("block acc sampled_integrator V .5 sideways 2", "G_BLOCK"),
        ("block acc sampled_integrator V .5 rising inf", "G_BLOCK"),
        (
            "block acc sampled_integrator V .5 none 2\nwire x acc.1",
            "G_PORT",
        ),
        (
            "block a sampled_integrator V .5 rising 2\nwire a missing.1",
            "G_PORT",
        ),
    ] {
        let doc = format!(
            "ruat-graph 1\ntime .5 1\nsolver discrete\n{}{}",
            if bad.contains("wire x") {
                "block x constant 1 1\n"
            } else {
                ""
            },
            bad
        );
        let got = Graph::parse(&doc)
            .err()
            .unwrap_or_else(|| panic!("{bad} accepted"));
        assert!(got.contains(code), "for {bad}: {got}");
    }
}

#[test]
fn unary_real_math_is_exact_on_finite_scalar_domains_and_fails_closed() {
    for (op, x, expected) in [
        ("exp", 0., 1.),
        ("exp", 1., std::f64::consts::E),
        ("exp", -1.6094379124341003, 0.2),
        ("ln", 1., 0.),
        ("ln", std::f64::consts::E, 1.),
        ("ln", 0.2, -1.6094379124341003),
        ("log10", 1000., 3.),
        ("log10", 0.001, -3.),
        ("pow2", 8., 256.),
        ("pow2", -3., 0.125),
        ("pow10", 3., 1000.),
        ("pow10", -3., 0.001),
        ("square", -3., 9.),
        ("square", 0.5, 0.25),
        ("square", 0., 0.),
        ("reciprocal", -4., -0.25),
        ("reciprocal", 1., 1.),
        ("reciprocal", 3., 1. / 3.),
    ] {
        let doc = format!(
            "ruat-graph 1\ntime 1 0\nsolver discrete\nblock x constant 1 {x}\nblock f {op} 1\nblock y scope 1\nwire x f\nwire f y"
        );
        let r = simulate(&doc);
        assert_eq!(r.waves.signal("y").unwrap().values().len(), 1);
        close(r.waves.signal("y").unwrap().values()[0], expected);
        assert!(r.ticks.is_empty() && r.events.is_empty(), "{op}: stateless");
    }
    // Rejected domains must not leak NaN/Inf into a graph trace.
    for (op, x, code) in [
        ("ln", 0., "logarithm of zero"),
        ("ln", -1., "logarithm of negative input"),
        ("log10", 0., "logarithm of zero"),
        ("log10", -100., "logarithm of negative input"),
        ("reciprocal", 0., "division by zero in reciprocal"),
        ("exp", 1000., "non-finite unary math output"),
        ("pow10", 1000., "non-finite unary math output"),
        ("square", 1.0e200_f64, "non-finite unary math output"),
    ] {
        let doc = format!(
            "ruat-graph 1\ntime 1 0\nsolver discrete\nblock x constant 1 {x}\nblock f {op} 1\nblock y scope 1\nwire x f\nwire f y"
        );
        let error = Graph::parse(&doc).unwrap().run().unwrap_err();
        assert!(error.contains("G_EVAL"), "{op}({x}): {error}");
        assert!(
            error.contains(code),
            "{op}({x}): expected {code}, got {error}"
        );
    }
    // The existing generic graph treats documented math names strictly as
    // dimensionless ordinary real scalar ports. Degree-C conversion is not
    // applied to logarithmic/transcendental inputs; vectors/typed ports fail
    // during graph construction. No implicit complex or scaled powers.
    for (doc, code) in [
        ("block x constant V 1\nblock f exp V\nwire x f", "G_TYPE"),
        ("block x constant K 1\nblock f ln K\nwire x f", "G_TYPE"),
        (
            "block x constant degC 1\nblock f square degC\nwire x f",
            "G_BLOCK",
        ),
        (
            "block x constant 1 1,2\nblock f pow2 1\nwire x f",
            "G_BLOCK",
        ),
        ("block f ln 1\nblock y scope 1\nwire f y", "G_MISSING"),
        ("block f log 1\nblock y scope 1\nwire f y", "G_PORT"),
        // `log` with a feed is the legacy logging sink, distinct from `ln`.
        (
            "block x constant 1 1\nblock f log 1\nwire x f\nblock y scope 1\nwire f y",
            "G_PORT",
        ),
        ("block x constant 1 1\nblock f exp 1 3\nwire x f", "G_BLOCK"),
        ("block x constant 1 1\nblock f ln 1 20\nwire x f", "G_BLOCK"),
    ] {
        let got =
            Graph::parse(&format!("ruat-graph 1\ntime 1 0\nsolver discrete\n{doc}")).unwrap_err();
        assert!(got.contains(code), "{doc}: expected {code}, got {got}");
    }
    // Reject malformed/unknown ops before any partial evaluation. A feedback
    // loop still fails without a state block; unary math is not a delay.
    for op in [
        "exp",
        "ln",
        "log10",
        "pow2",
        "pow10",
        "square",
        "reciprocal",
    ] {
        assert!(
            Graph::parse(&format!("ruat-graph 1\ntime 1 0\nblock f {op} 1\nwire f f"))
                .unwrap_err()
                .contains("G_LOOP")
        );
    }
}

#[test]
fn unary_real_math_evaluates_delayed_feedback_in_dependency_order() {
    // d[n+1] = sum[n] = a + exp(d[n])/4, with a=0.25, d0=0. The algebraic
    // path d->exp->gain->sum is followed by the state d, whose output is y.
    // x1 = .25 + exp(0)/4, x2 = .25 + exp(x1)/4, x3 = .25 + exp(x2)/4.
    let doc = "ruat-graph 1\ntime 1 3\nsolver discrete\nblock a constant 1 .25\nblock e exp 1\nblock g gain 1 .25\nblock s sum 1 ++\nblock d delay 1 1 0\nblock y scope 1\nwire a s.0\nwire e g\nwire g s.1\nwire s d\nwire d e.0\nwire d y";
    let r = simulate(doc);
    let values = r.waves.signal("y").unwrap().values();
    let x1: f64 = 0.25 + 1.0 / 4.;
    let x2 = 0.25 + x1.exp() / 4.;
    let x3 = 0.25 + x2.exp() / 4.;
    assert_graph_samples(values, &[0., x1, x2, x3]); // t = 0,1,2,3 in the native graph time convention
    assert_eq!(r.ticks.get("d").unwrap(), &[0., 1., 2., 3.]);
    assert!(r.events.is_empty());
    // Inline arithmetic chain tests operations composing without implicit
    // rounding, unit conversion, additional states or samples.
    let chain = "ruat-graph 1\ntime 1 2\nsolver discrete\nblock x constant 1 2\nblock e exp 1\nblock l ln 1\nblock r reciprocal 1\nblock q square 1\nblock y scope 1\nwire x e\nwire e l\nwire l r\nwire r q\nwire q y";
    let r = simulate(chain);
    assert_graph_samples(r.waves.signal("y").unwrap().values(), &[0.25; 3]);
}
