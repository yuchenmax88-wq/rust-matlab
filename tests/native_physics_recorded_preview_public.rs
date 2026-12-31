#![cfg(feature = "runtime-scalable-value-experimental")]

use ruat::native_physics_preview::*;
use ruat::native_physics_series::{
    NativePhysicsRecordedRefinementSummaryV1, NativePhysicsRecordedSchemaV2,
    NativePhysicsSeriesPointV1,
};

const REFINED: &[u8] = include_bytes!("../validation/native-physics-viewer/refined-rc.ndjson");
const STRICT: &[u8] = include_bytes!("../validation/native-physics-viewer/storage-refusal.ndjson");
const POINT: u64 = size_of::<NativePhysicsSeriesPointV1>() as u64;

fn options(bytes: &[u8], budget: u32, cap: u64) -> NativePhysicsPreviewOptionsV1 {
    NativePhysicsPreviewOptionsV1 {
        index: 1,
        point_budget: budget,
        file_bytes: bytes.len() as u64,
        input_bytes: bytes.len() as u64,
        viewport_bytes: cap,
    }
}

#[test]
fn recorded_refinement_requires_completed_state_and_actual_point_admission() {
    use NativePhysicsPreviewStatusV1 as Status;
    for (end, frames, prefix, repairs) in [(17583, 27, 8, 0), (17828, 28, 8, 0), (17890, 29, 9, 1)]
    {
        let bytes = &REFINED[..end];
        let mut preview = NativePhysicsRecordedPreviewV2::new(options(bytes, 18, 18 * POINT));
        for chunk in bytes.chunks(7) {
            assert_eq!(preview.feed(chunk), Status::Reading);
        }
        assert_eq!(preview.finish(), Status::Incomplete);
        let progress = preview.progress();
        assert_eq!(
            (
                progress.committed_bytes,
                progress.frames,
                progress.complete_prefix
            ),
            (end as u64, frames, prefix)
        );
        assert_eq!(progress.capacity_bytes, 18 * POINT);
        assert_eq!(
            preview.schema(),
            Some(NativePhysicsRecordedSchemaV2::RefinedV3)
        );
        let summary = preview.refinement_summary();
        assert_eq!(summary.completed_repairs, repairs);
        assert_eq!(summary.last.is_some(), repairs == 1);
        if let Some(last) = summary.last {
            assert_eq!((last.ordinal, last.record, last.branch_row), (8, 1, 1));
            assert_eq!(last.defect_upper_bits, 0x3cb0000000000000);
            assert_eq!(last.eligibility_authorized, 64);
            assert_eq!(preview.point(8).unwrap().value_bits, 0x3cb0000000000000);
        }
    }

    let mut refused = NativePhysicsRecordedPreviewV2::new(options(REFINED, 18, 18 * POINT - 1));
    let header = &REFINED[..966];
    assert_eq!(refused.feed(header), Status::Invalid);
    assert_eq!(
        refused.error(),
        Some(NativePhysicsPreviewErrorV1 {
            code: NativePhysicsPreviewErrorCodeV1::ViewportLimit,
            offset: 0,
        })
    );
    assert_eq!(refused.schema(), None);
    assert_eq!(
        refused.refinement_summary(),
        NativePhysicsRecordedRefinementSummaryV1::default()
    );
    assert_eq!(refused.header(), None);
    assert_eq!(refused.progress().capacity_bytes, 0);
    assert_eq!(refused.progress().committed_bytes, 0);
}

#[test]
fn recorded_refinement_summary_survives_reduction_but_not_new_strict_playback() {
    use NativePhysicsPreviewStatusV1 as Status;
    let mut preview = NativePhysicsRecordedPreviewV2::new(options(REFINED, 4, 4 * POINT));
    for chunk in REFINED.chunks(65536) {
        assert_eq!(preview.feed(chunk), Status::Reading);
    }
    assert_eq!(preview.finish(), Status::CompleteRecorded);
    assert_eq!(preview.progress().complete_prefix, 18);
    assert_eq!(preview.progress().capacity_bytes, 4 * POINT);
    assert_eq!(preview.refinement_summary().completed_repairs, 1);
    assert_eq!(preview.refinement_summary().last.unwrap().ordinal, 8);
    let retained = (0..preview.progress().retained_points)
        .map(|i| preview.point(i).unwrap().ordinal)
        .collect::<Vec<_>>();
    assert_eq!(retained, [0, 10, 15, 17]);
    drop(preview);

    let mut strict = NativePhysicsRecordedPreviewV2::new(options(STRICT, 18, 18 * POINT));
    assert_eq!(strict.feed(STRICT), Status::Reading);
    assert_eq!(strict.finish(), Status::Incomplete);
    assert_eq!(
        strict.schema(),
        Some(NativePhysicsRecordedSchemaV2::StrictV2)
    );
    assert_eq!(strict.progress().complete_prefix, 8);
    assert_eq!(
        strict.refinement_summary(),
        NativePhysicsRecordedRefinementSummaryV1::default()
    );
}
