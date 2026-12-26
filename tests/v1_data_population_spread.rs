//! Population spread is invariant under a translation of all observations.
use ruat::data::{ColumnMapping, ErrorKind, MappedFormat, Window, analyze, analyze_mapped};

fn read(values: &[Option<f64>]) -> Result<ruat::data::Analysis, ruat::data::Error> {
    let mut csv = String::from("time_s,reading[fs]\n");
    for (i, x) in values.iter().enumerate() {
        csv.push_str(&format!(
            "{i},{}\n",
            x.map(|x| x.to_string()).unwrap_or_default()
        ));
    }
    analyze(csv.as_bytes(), Window::new(0., 10., 2).unwrap())
}
#[test]
fn translated_clock_jitter_is_neither_flat_nor_order_dependent() {
    for origin in [0., 1e16, -1e16] {
        let pair = [Some(origin + 2.), Some(origin + 4.)];
        for data in [
            vec![pair[0], pair[1]],
            vec![pair[1], pair[0]],
            vec![None, pair[0], None, pair[1], None],
        ] {
            assert_eq!(
                read(&data).unwrap().series[0].statistics.population_stddev,
                Some(1.)
            );
        }
    }
}
#[test]
fn tiny_representable_spread_survives_while_unrepresentable_nonzero_spread_refuses() {
    let tiny = f64::from_bits(1);
    for (data, expected) in [
        (vec![Some(-1e-300), Some(1e-300)], 1e-300),
        (vec![Some(tiny), Some(3. * tiny)], tiny),
        (vec![Some(0.), Some(tiny), Some(2. * tiny)], tiny),
        (vec![Some(tiny), None, Some(tiny)], 0.),
    ] {
        assert_eq!(
            read(&data).unwrap().series[0].statistics.population_stddev,
            Some(expected)
        );
    }
    let err = read(&[Some(0.), None, Some(tiny), None]).unwrap_err();
    assert_eq!(
        (err.kind, err.line, err.field),
        (ErrorKind::MetricRange, Some(4), Some(2))
    );
    assert!(read(&[Some(0.), Some(1e200)]).is_err());
}
#[test]
fn mapped_metric_error_uses_original_time_row_and_measurement_column() {
    for (header, skip) in [("header", 1_u64), ("no-header", 0)] {
        let mapping = ColumnMapping::new(
            MappedFormat::parse("comma", header).unwrap(),
            1,
            4,
            "V",
            "seconds",
            "none",
            None,
        )
        .unwrap();
        let text = format!(
            "{}0,a,b,0\n1,c,d,5e-324\n2,c,d,\n",
            if skip == 1 {
                "when,unused,unused2,voltage\n"
            } else {
                ""
            }
        );
        let err =
            analyze_mapped(text.as_bytes(), Window::new(0., 2., 1).unwrap(), &mapping).unwrap_err();
        assert_eq!(
            (err.kind, err.line, err.field),
            (ErrorKind::MetricRange, Some(2 + skip), Some(4))
        );
    }
}
