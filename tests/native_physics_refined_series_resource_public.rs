#![cfg(feature = "runtime-scalable-value-experimental")]

use ruat::{
    native_physics::*,
    native_physics_series::*,
    resource_context_v1::{ResourceLimitsV1, ledger_v1::LedgerSlotsV1},
};
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

fn deck() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("validation/native-physics-refined/fixtures/nonmonotonic_rc.txt")
}
fn native() -> NativePhysicsObservationOptionsV2 {
    NativePhysicsObservationOptionsV2 {
        limits: ResourceLimitsV1 {
            resident_bytes: 134217728,
            work_credits: 1000000000,
            payload_bytes: 33554432,
            disk_bytes: 0,
            workers: 1,
        },
        slots: LedgerSlotsV1 {
            jobs: 1,
            owners: 96,
            pins: 128,
            reservations: 48,
            metadata_bytes: 1000000,
        },
        input_bytes: 65536,
        response_bytes: 1048576,
        selection: NativePhysicsObservationSelectionV2::All,
    }
}
fn series(input: u64, output: u64) -> NativePhysicsSeriesOptionsV1 {
    NativePhysicsSeriesOptionsV1 {
        index: 0,
        input_bytes: input,
        output_bytes: output,
    }
}
fn run(input: u64, output: u64, writer: &mut dyn Write) -> NativePhysicsRefinedSeriesRunV2 {
    run_native_physics_text_refined_series_v2(
        &deck(),
        native(),
        series(input, output),
        writer,
        &AtomicBool::new(false),
    )
}

#[test]
fn live_refinement_projection_real_native_receipt_and_one_short_caps() {
    let mut raw = Vec::new();
    let actual_native = run_native_physics_text_refined_observation_v3(
        &deck(),
        native(),
        &mut raw,
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(raw.len(), 34577);
    let mut projected = Vec::new();
    let actual = run(34577, 4617, &mut projected);
    assert_eq!(actual.native, Some(Ok(actual_native)));
    assert_eq!(actual.error, None);
    assert_eq!(actual.receipt.series.projected_complete_prefix, 18);
    assert_eq!(actual.receipt.series.projected_bytes, 4617);
    assert!(actual.receipt.series.end_emitted);
    assert_eq!(actual.receipt.refinement.completed_repairs, 1);
    assert_eq!(actual.receipt.refinement.last.unwrap().ordinal, 8);
    let repaired = std::str::from_utf8(&projected[1908..2408]).unwrap();
    assert!(repaired.contains("\"ordinal\":8"));
    assert!(repaired.contains("\"physical_refinement\":{\"record\":1,\"branch_row\":1,"));
    assert!(repaired.contains("\"defect_upper_bits\":\"3cb0000000000000\""));
    assert!(repaired.contains(
        "\"first_x_owner\":[15,9],\"final_x_owner\":[18,10],\"eligibility_authorized\":64"
    ));
    assert_eq!(
        std::str::from_utf8(&projected)
            .unwrap()
            .matches("\"physical_refinement\":null")
            .count(),
        17
    );
    for (input, output, code, committed, received) in [
        (
            17582,
            65536,
            NativePhysicsSeriesErrorCodeV1::InputLimit,
            16320,
            16320,
        ),
        (
            65536,
            2407,
            NativePhysicsSeriesErrorCodeV1::OutputLimit,
            17828,
            17890,
        ),
    ] {
        let mut bytes = Vec::new();
        let refused = run(input, output, &mut bytes);
        assert!(matches!(refused.native, Some(Err(_))));
        assert_eq!(
            refused.error,
            Some(NativePhysicsSeriesErrorV1 {
                code,
                offset: committed
            })
        );
        let p = refused.receipt.series;
        assert_eq!(
            (
                p.received_bytes,
                p.decoded.frame_bytes,
                p.projected_complete_prefix,
                p.projected_bytes
            ),
            (received, committed, 8, 1908)
        );
        assert!(!p.end_emitted);
        assert_eq!(
            refused.receipt.refinement,
            NativePhysicsRecordedRefinementSummaryV1::default()
        );
        assert_eq!(bytes, &projected[..1908]);
    }
    let mut bytes = Vec::new();
    let end_refused = run(34577, 4616, &mut bytes);
    assert_eq!(end_refused.native, Some(Ok(actual_native)));
    assert_eq!(
        end_refused.error,
        Some(NativePhysicsSeriesErrorV1 {
            code: NativePhysicsSeriesErrorCodeV1::OutputLimit,
            offset: 34577
        })
    );
    assert_eq!(end_refused.receipt.refinement.completed_repairs, 1);
    assert_eq!(end_refused.receipt.series.projected_complete_prefix, 18);
    assert!(!end_refused.receipt.series.end_emitted);
    assert_eq!(bytes, &projected[..4312]);
}

#[derive(Default)]
struct PartialWriter {
    bytes: Vec<u8>,
    wrote_part: bool,
}
impl Write for PartialWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.bytes.len() >= 1908 {
            if self.wrote_part {
                return Err(io::Error::from(io::ErrorKind::BrokenPipe));
            }
            self.wrote_part = true;
            self.bytes.extend_from_slice(&bytes[..7]);
            return Ok(7);
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
#[test]
fn live_refinement_partial_real_writer_charges_line_but_not_complete_repair() {
    let mut writer = PartialWriter::default();
    let result = run(65536, 65536, &mut writer);
    let native = result.native.as_ref().unwrap().as_ref().unwrap_err();
    assert_eq!(
        native.frame,
        Some(NativePhysicsRefinedObservationFrameV3::StateEnd { ordinal: 8 })
    );
    assert_eq!(
        (
            native.progress.accepted_prefix,
            native.progress.emitted_prefix
        ),
        (9, 8)
    );
    assert_eq!(
        result.error,
        Some(NativePhysicsSeriesErrorV1 {
            code: NativePhysicsSeriesErrorCodeV1::OutputIo,
            offset: 17828
        })
    );
    let p = result.receipt.series;
    assert_eq!(
        (
            p.received_bytes,
            p.decoded.frame_bytes,
            p.projected_bytes,
            p.projected_complete_prefix
        ),
        (17890, 17828, 2408, 8)
    );
    assert_eq!(
        result.receipt.refinement,
        NativePhysicsRecordedRefinementSummaryV1::default()
    );
    assert!(!p.end_emitted);
    assert_eq!(writer.bytes.len(), 1915);
}
