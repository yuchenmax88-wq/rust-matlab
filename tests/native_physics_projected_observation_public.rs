//! Real public host, both existing carriers, complete independent VCCS trajectories.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::{
    native_physics::*,
    resource_context_v1::{
        ResourceLimitsV1,
        ledger_v1::{
            LedgerSlotsV1, NativeMnaCorrectionCauseV1, NativeMnaDrivenAcceptanceErrorV1,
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
fn score(output: &[u8], expected: &[[f64; 4]; 3]) {
    let stream = std::str::from_utf8(output).unwrap();
    let mut count = 0;
    for line in stream
        .lines()
        .filter(|l| l.contains("\"kind\":\"observations\""))
    {
        assert!(line.contains(&format!("\"ordinal\":{count},")));
        assert!(line.contains("\"first_index\":0,\"count\":4"));
        let mut entries = line.split("\"index\":").skip(1);
        for (index, want) in expected[count].iter().enumerate() {
            let entry = entries.next().unwrap();
            let unit = if index < 2 { "V" } else { "A" };
            let prefix = format!("{index},\"unit\":\"{unit}\",\"bits\":\"");
            let raw = entry.strip_prefix(&prefix).unwrap();
            let actual = f64::from_bits(u64::from_str_radix(&raw[..16], 16).unwrap());
            assert!(actual.is_finite());
            assert!((actual - want).abs() <= 256.0 * f64::EPSILON * want.abs());
        }
        assert!(entries.next().is_none());
        count += 1;
    }
    assert_eq!(count, 3);
    assert!(
        stream
            .lines()
            .next()
            .unwrap()
            .contains("\"direction_profile\":\"exact-original-projected-defect-refinement\"")
    );
    assert!(
        stream
            .lines()
            .last()
            .unwrap()
            .contains("\"accepted_prefix\":3,\"emitted_prefix\":3")
    );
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
            let error = if text {
                run_native_physics_text_observation_v2(&path, options(), &mut old, &NO)
            } else {
                run_native_physics_observation_v2(&path, options(), &mut old, &NO)
            }
            .unwrap_err();
            assert_eq!(
                (
                    error.progress.accepted_prefix,
                    error.progress.emitted_prefix
                ),
                (2, 2)
            );
            assert_eq!(error.stage, NativePhysicsStageV1::Advance);
            let NativePhysicsObservationCauseV2::Native(NativePhysicsCauseV1::Trajectory {
                error:
                    NativeMnaDrivenScheduledTrajectoryErrorV1::Advance {
                        error:
                            NativeMnaDrivenTrajectoryErrorV1::Lower {
                                error: NativeMnaDrivenAcceptanceErrorV1::Acceptance { error, .. },
                                ..
                            },
                        ..
                    },
            }) = error.cause
            else {
                panic!("wrong native trajectory refusal");
            };
            let NativeMnaInitialAcceptanceCauseV1::Nonlinear(nonlinear) = error.cause else {
                panic!("wrong acceptance refusal");
            };
            let NativeMnaNonlinearCauseV1::Correction(correction) = nonlinear.cause else {
                panic!("wrong nonlinear refusal");
            };
            assert!(matches!(
                correction.cause,
                NativeMnaCorrectionCauseV1::Defect(_)
            ));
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
            score(&output, &expected);
        }
    }
}
