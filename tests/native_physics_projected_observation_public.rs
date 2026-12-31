//! Real public host, both existing carriers, complete independent VCCS trajectories.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::{
    native_physics::*,
    resource_context_v1::{
        ResourceLimitsV1,
        ledger_v1::{
            GmresExactDefectFailureCauseV1, GmresExactDefectLocalCauseV1,
            GmresExactDefectRefusalV1, GmresExactDefectStageV1, LedgerSlotsV1,
            NativeMnaCorrectionCauseV1, NativeMnaDrivenAcceptanceErrorV1,
            NativeMnaDrivenScheduledTrajectoryErrorV1, NativeMnaDrivenTrajectoryErrorV1,
            NativeMnaInitialAcceptanceCauseV1, NativeMnaNonlinearCauseV1,
        },
    },
};
use std::{path::Path, sync::atomic::AtomicBool};

static NO: AtomicBool = AtomicBool::new(false);
fn options() -> NativePhysicsObservationOptionsV2 {
    NativePhysicsObservationOptionsV2 {
        limits: ResourceLimitsV1 {
            resident_bytes: 128 << 20,
            work_credits: 2_000_000_000,
            payload_bytes: 128 << 20,
            disk_bytes: 0,
            workers: 1,
        },
        slots: LedgerSlotsV1 {
            jobs: 1,
            owners: 128,
            reservations: 64,
            pins: 160,
            metadata_bytes: 2_000_000,
        },
        input_bytes: 128 << 20,
        response_bytes: 128 << 20,
        selection: NativePhysicsObservationSelectionV2::All,
    }
}

// These are dyadic values from the pre-existing independent rational
// oracle (validation/native-vccs-physical/fixtures/reference.json).
// The comparator is the same relative 256 EPS; zero must be exact.
fn close(actual: f64, want: f64) {
    assert!(
        actual.is_finite() && (actual - want).abs() <= 256. * f64::EPSILON * want.abs(),
        "{actual:?} != {want:?}"
    );
}
fn field(line: &str, key: &str) -> f64 {
    let value = line.split_once(&format!("\"{key}\":")).unwrap().1;
    value.split([',', '}']).next().unwrap().parse().unwrap()
}
fn score(output: &[u8], expected: &[[f64; 4]; 3], signed: bool, prefix: usize, projected: bool) {
    let stream = std::str::from_utf8(output).unwrap();
    let mut count = 0;
    let mut states = 0;
    for line in stream.lines() {
        if line.contains("\"kind\":\"state_begin\"") {
            assert_eq!(count, states);
            assert!(states < prefix && line.contains(&format!("\"ordinal\":{states},")));
            // Score the actual physical certificate independently, using the
            // authored resistor/capacitor/gain and exact dyadic trajectory.
            let [v, rail, _, i] = expected[states];
            let source = v * rail * if signed { -1. } else { 1. };
            let resistor = v * v;
            let capacitor = v * i;
            for (key, want) in [
                ("source_delivered_w", source),
                ("resistor_absorbed_w", resistor),
                ("capacitor_absorbed_w", capacitor),
                ("capacitor_stored_j", v * v / 2.),
                ("inductor_absorbed_w", 0.),
                ("inductor_stored_j", 0.),
            ] {
                close(field(line, key), want);
            }
            for key in [
                "max_kcl_relative",
                "max_voltage_source_relative",
                "max_storage_relative",
            ] {
                let rel = field(line, key);
                assert!(rel.is_finite() && (0. ..=64. * f64::EPSILON).contains(&rel));
            }
            if states == 0 {
                assert!(line.contains("\"energy\":null"));
            } else {
                let prev = expected[states - 1][0];
                let h = if states == 2 && !signed { 0.5 } else { 1. };
                let change = (v * v - prev * prev) / 2.;
                close(field(line, "source_work_j"), h * source);
                close(field(line, "resistor_work_j"), h * resistor);
                close(field(line, "capacitor_change_j"), change);
                if states == 1 {
                    assert!(line.contains("\"kind\":\"be\""));
                    close(
                        field(line, "capacitor_be_damping_j"),
                        (v - prev) * (v - prev) / 2.,
                    );
                } else {
                    assert!(line.contains(if signed {
                        "\"kind\":\"bdf2-fixed\""
                    } else {
                        "\"kind\":\"bdf2-variable\""
                    }));
                    close(
                        field(line, "capacitor_discrete_defect_j"),
                        h * capacitor - change,
                    );
                    if signed {
                        let older = expected[0][0];
                        let g = |x: f64, y: f64| (x * x + (2. * x - y) * (2. * x - y)) / 4.;
                        close(
                            field(line, "capacitor_g_change_j"),
                            g(v, prev) - g(prev, older),
                        );
                        close(
                            field(line, "capacitor_g_dissipation_j"),
                            (v - 2. * prev + older) * (v - 2. * prev + older) / 4.,
                        );
                    }
                }
                let allowance = field(line, "energy_allowance_j");
                assert!(
                    allowance.is_finite() && field(line, "energy_balance_j").abs() <= allowance
                );
                assert!(field(line, "max_storage_energy_defect_j") <= allowance);
            }
            states += 1;
        }
        if !line.contains("\"kind\":\"observations\"") {
            continue;
        }
        assert!(count < prefix && line.contains(&format!("\"ordinal\":{count},")));
        assert!(line.contains("\"first_index\":0,\"count\":4"));
        let mut entries = line.split("\"index\":").skip(1);
        for (index, want) in expected[count].iter().enumerate() {
            let entry = entries.next().unwrap();
            let unit = if index < 2 { "V" } else { "A" };
            let prefix = format!("{index},\"unit\":\"{unit}\",\"bits\":\"");
            let raw = entry.strip_prefix(&prefix).unwrap();
            let actual = f64::from_bits(u64::from_str_radix(&raw[..16], 16).unwrap());
            close(actual, *want);
        }
        assert!(entries.next().is_none());
        count += 1;
    }
    assert_eq!((count, states), (prefix, prefix));
    assert!(stream.lines().next().unwrap().contains(if projected {
        "\"direction_profile\":\"exact-original-projected-defect-refinement\""
    } else {
        "\"direction_profile\":\"exact-original-defect-refinement\""
    }));
    assert_eq!(
        stream.lines().last().unwrap().contains("\"kind\":\"end\""),
        prefix == 3
    );
    if prefix == 3 {
        assert!(
            stream
                .lines()
                .last()
                .unwrap()
                .contains("\"accepted_prefix\":3,\"emitted_prefix\":3")
        );
    }
}

#[test]
fn projected_observation_public_host_both_carriers() {
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("validation/native-vccs-physical/fixtures");
    for (case, expected) in [
        (
            "unequal",
            [
                [0.0, 1.5, 0.0, 1.5],
                [0.75, 1.5, 0.0, 0.75],
                [1.125, 1.875, 0.0, 0.75],
            ],
        ),
        (
            "absorption",
            [
                [2.0, 1.0, 0.0, -3.0],
                [0.5, 1.0, 0.0, -1.5],
                [0.25, -0.625, 0.0, 0.375],
            ],
        ),
    ] {
        for text in [false, true] {
            let path = fixtures.join(format!("{case}.{}", if text { "txt" } else { "nvmna" }));
            let mut old = Vec::new();
            let old_result = if text {
                run_native_physics_text_original_observation_v2(&path, options(), &mut old, &NO)
            } else {
                run_native_physics_original_observation_v2(&path, options(), &mut old, &NO)
            };
            let signed = case == "absorption";
            match old_result {
                Ok(r) => {
                    // A platform's actual accepted old GMRES direction
                    // is legal when all original and physical gates pass.
                    assert_eq!(
                        (r.progress.accepted_prefix, r.progress.emitted_prefix),
                        (3, 3)
                    );
                    assert_eq!(r.progress.response_bytes, old.len() as u64);
                    score(&old, &expected, signed, 3, false);
                }
                Err(error) => {
                    assert_eq!(
                        (
                            error.progress.accepted_prefix,
                            error.progress.emitted_prefix
                        ),
                        (2, 2)
                    );
                    assert_eq!(error.progress.response_bytes, old.len() as u64);
                    assert_eq!(error.stage, NativePhysicsStageV1::Advance);
                    let NativePhysicsObservationCauseV2::Native(NativePhysicsCauseV1::Trajectory {
                        error:
                            NativeMnaDrivenScheduledTrajectoryErrorV1::Advance {
                                error:
                                    NativeMnaDrivenTrajectoryErrorV1::Lower {
                                        error:
                                            NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                                                error, ..
                                            },
                                        ..
                                    },
                                ..
                            },
                    }) = error.cause
                    else {
                        panic!("wrong native trajectory refusal");
                    };
                    let NativeMnaInitialAcceptanceCauseV1::Nonlinear(nonlinear) = error.cause
                    else {
                        panic!("wrong acceptance refusal");
                    };
                    let NativeMnaNonlinearCauseV1::Correction(correction) = nonlinear.cause else {
                        panic!("wrong nonlinear refusal");
                    };
                    let NativeMnaCorrectionCauseV1::Defect(d) = correction.cause else {
                        panic!("wrong defect refusal");
                    };
                    assert_eq!(d.stage, GmresExactDefectStageV1::Merit);
                    assert!(matches!(
                        d.cause,
                        GmresExactDefectFailureCauseV1::Local {
                            cause: GmresExactDefectLocalCauseV1::Refusal {
                                code: GmresExactDefectRefusalV1::MeritNotStrictlyImproved,
                                ..
                            },
                            ..
                        }
                    ));
                    score(&old, &expected, signed, 2, false);
                }
            }
            let mut output = Vec::new();
            let receipt = if text {
                run_native_physics_text_projected_observation_v2(&path, options(), &mut output, &NO)
            } else {
                run_native_physics_projected_observation_v2(&path, options(), &mut output, &NO)
            }
            .unwrap();
            assert_eq!(receipt.progress.accepted_prefix, 3);
            assert_eq!(receipt.progress.emitted_prefix, 3);
            assert_eq!(receipt.progress.response_bytes, output.len() as u64);
            score(&output, &expected, signed, 3, true);
        }
    }
}
