//! Public actual schema3 resource/writer regressions; no private hooks.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::{
    native_physics::*,
    resource_context_v1::{
        ResourceLimitsV1,
        ledger_v1::{LedgerSlotsV1, ResourceLedgerCodeV1},
    },
};
use std::{
    io::{self, Write},
    path::Path,
    sync::atomic::AtomicBool,
};
static NO: AtomicBool = AtomicBool::new(false);
const STRICT: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/validation/native-physics-viewer/storage-refusal.ndjson"
));
fn carrier() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/validation/native-physics-viewer/storage-refusal.nvmna.txt"
    ))
}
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
#[test]
fn refined_observation_public_exact_scope_and_real_strict_versus_refined() {
    let mut o = options();
    let binary = quote_native_physics_refined_observation_context_v3(o)
        .unwrap()
        .metadata;
    let text = quote_native_physics_text_refined_observation_context_v3(o)
        .unwrap()
        .metadata;
    assert_eq!(
        binary.shell_bytes,
        *NATIVE_PHYSICS_REFINED_OBSERVATION_METADATA_ROLES_V3
            .iter()
            .max()
            .unwrap() as u64
    );
    assert_eq!(
        text.shell_bytes,
        *NATIVE_PHYSICS_TEXT_REFINED_OBSERVATION_METADATA_ROLES_V3
            .iter()
            .max()
            .unwrap() as u64
    );
    assert_eq!(
        binary.shell_bytes,
        NATIVE_PHYSICS_REFINED_OBSERVATION_METADATA_SHELL_BYTES_V3
    );
    assert_eq!(
        text.shell_bytes,
        NATIVE_PHYSICS_TEXT_REFINED_OBSERVATION_METADATA_SHELL_BYTES_V3
    );
    for is_text in [false, true] {
        let m = if is_text { text } else { binary };
        o.slots.metadata_bytes = m.metadata_bytes - 1;
        let err = if is_text {
            quote_native_physics_text_refined_observation_context_v3(o)
        } else {
            quote_native_physics_refined_observation_context_v3(o)
        }
        .unwrap_err();
        assert_eq!(err.code, ResourceLedgerCodeV1::MetadataLimit);
        assert_eq!(
            (err.need, err.cap),
            (
                Some(m.metadata_bytes as u128),
                Some(o.slots.metadata_bytes as u128)
            )
        );
        let mut sink = Vec::new();
        let err = if is_text {
            run_native_physics_text_refined_observation_v3(carrier(), o, &mut sink, &NO)
        } else {
            run_native_physics_refined_observation_v3(carrier(), o, &mut sink, &NO)
        }
        .unwrap_err();
        assert_eq!(err.stage, NativePhysicsStageV1::Context);
        assert!(
            matches!(err.cause,NativePhysicsRefinedObservationCauseV3::Native(NativePhysicsCauseV1::Ledger{error}) if error.code==ResourceLedgerCodeV1::MetadataLimit)
        );
        assert_eq!(
            err.progress,
            NativePhysicsRefinedObservationProgressV3::default()
        );
        assert!(err.job.is_none() && err.frame.is_none() && sink.is_empty());
    }
    // Published original-profile strict refusal and its historical repair evidence.
    let mut old = Vec::new();
    let strict =
        run_native_physics_text_original_observation_v2(carrier(), options(), &mut old, &NO)
            .unwrap_err();
    assert_eq!(
        (
            strict.progress.accepted_prefix,
            strict.progress.emitted_prefix
        ),
        (8, 8)
    );
    assert_eq!(old, STRICT);
    o.slots.metadata_bytes = text.metadata_bytes;
    let mut out = Vec::new();
    let actual =
        run_native_physics_text_original_refined_observation_v3(carrier(), o, &mut out, &NO)
            .unwrap();
    assert_eq!(
        actual.progress,
        NativePhysicsRefinedObservationProgressV3 {
            accepted_prefix: 18,
            emitted_prefix: 18,
            response_bytes: out.len() as u64,
            ..Default::default()
        }
    );
    assert_eq!(
        actual.job.payload_spent,
        std::fs::metadata(carrier()).unwrap().len() + actual.progress.response_bytes
    );
    let stream = std::str::from_utf8(&out).unwrap();
    let lines: Vec<_> = stream.lines().collect();
    assert!(lines.iter().all(|l| l.starts_with("{\"schema\":3,")));
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.contains("\"kind\":\"state_end\""))
            .count(),
        18
    );
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.contains("\"kind\":\"physical_refinement\""))
            .count(),
        1
    );
    assert!(
        lines[25].contains("\"kind\":\"state_begin\",\"ordinal\":8")
            && lines[25].contains("\"repair_expected\":true")
    );
    let evidence = lines[26];
    assert!(evidence.contains("\"kind\":\"physical_refinement\",\"ordinal\":8"));
    assert!(evidence.contains("\"record\":1,\"branch_row\":1,\"signed_lower_bits\":\"3cb0000000000000\",\"signed_upper_bits\":\"3cb0000000000000\""));
    assert!(evidence.contains("\"eligibility_work\":{\"prepaid\":64,\"authorized\":64"));
    assert!(evidence.contains("\"decision_within\":true,\"decision_strict_descent\":true"));
    assert!(
        lines[27].contains("\"kind\":\"observations\",\"ordinal\":8")
            && lines[27].contains("\"bits\":\"3feffffffffffffe\"")
            && lines[27].contains("\"bits\":\"3cb0000000000000\"")
    );
    assert!(
        lines.last().unwrap().contains("\"kind\":\"end\"")
            && lines
                .last()
                .unwrap()
                .contains("\"accepted_prefix\":18,\"emitted_prefix\":18")
    );
}
struct PartialEvidenceSink {
    bytes: Vec<u8>,
    partial: bool,
}
impl Write for PartialEvidenceSink {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        if self.partial {
            return Err(io::Error::from(io::ErrorKind::BrokenPipe));
        }
        if b.starts_with(b"{\"schema\":3,\"kind\":\"physical_refinement\",\"ordinal\":8,") {
            self.partial = true;
            let n = b.len().min(7);
            self.bytes.extend(&b[..n]);
            return Ok(n);
        }
        self.bytes.extend(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
#[test]
fn refined_observation_public_actual_partial_evidence_writer_no_false_completion() {
    let mut sink = PartialEvidenceSink {
        bytes: Vec::new(),
        partial: false,
    };
    let err = run_native_physics_text_original_refined_observation_v3(
        carrier(),
        options(),
        &mut sink,
        &NO,
    )
    .unwrap_err();
    assert!(sink.partial);
    assert_eq!(err.stage, NativePhysicsStageV1::OutputState);
    assert_eq!(
        err.frame,
        Some(NativePhysicsRefinedObservationFrameV3::PhysicalRefinement { ordinal: 8 })
    );
    assert_eq!(
        err.cause,
        NativePhysicsRefinedObservationCauseV3::Native(NativePhysicsCauseV1::OutputIo)
    );
    let p = err.progress;
    assert_eq!(
        p,
        NativePhysicsRefinedObservationProgressV3 {
            accepted_prefix: 9,
            emitted_prefix: 8,
            response_bytes: p.response_bytes,
            active_ordinal: Some(8),
            state_begin_emitted: true,
            observations_emitted: 0,
            repair_expected: true,
            repair_emitted: false
        }
    );
    assert_eq!(sink.bytes.iter().filter(|&&b| b == b'\n').count(), 26);
    assert!(sink.bytes.ends_with(b"{\"schem"));
    assert!(p.response_bytes > sink.bytes.len() as u64);
    let j = err
        .job
        .expect("actual failure snapshot before retired drop");
    assert_eq!(
        j.payload_spent,
        std::fs::metadata(carrier()).unwrap().len() + p.response_bytes
    );
    assert_eq!((j.pending_bytes, j.live_reservations), (0, 0));
}
