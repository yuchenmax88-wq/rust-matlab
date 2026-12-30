#![cfg(feature = "runtime-scalable-value-experimental")]

use ruat::native_physics_preview::*;
use ruat::native_physics_series::NativePhysicsSeriesUnitV1;

const RC: &[u8] = include_bytes!("../validation/native-physics-viewer/rc.ndjson");
const RESISTOR: &[u8] = include_bytes!("../validation/native-physics-viewer/resistor.ndjson");
const X: [f64; 18] = [
    0., 2., -1., 3., -2., 3., -2., 1., 1., -4., 4., -4., 4., 0., 5., -5., 2., 0.,
];
const RC_X: [f64; 6] = [0., 1., 2., 2.5, 4., 5.5];

fn options(file_len: usize, index: u64, budget: u32) -> NativePhysicsPreviewOptionsV1 {
    NativePhysicsPreviewOptionsV1 {
        index,
        point_budget: budget,
        file_bytes: file_len as u64,
        input_bytes: 1_048_576,
        viewport_bytes: 1_048_576,
    }
}

fn playback(bytes: &[u8], index: u64, budget: u32, chunk: usize) -> NativePhysicsPreviewV1 {
    let mut p = NativePhysicsPreviewV1::new(options(bytes.len(), index, budget));
    assert_eq!(p.status(), NativePhysicsPreviewStatusV1::Reading);
    for part in bytes.chunks(chunk) {
        assert_eq!(p.feed(part), NativePhysicsPreviewStatusV1::Reading);
    }
    p.finish();
    p
}

#[test]
fn recorded_native_rc_preview_has_exact_selected_units_and_points() {
    for index in 0..2 {
        let mut p = playback(RC, index, 1024, 7);
        assert_eq!(p.status(), NativePhysicsPreviewStatusV1::CompleteRecorded);
        assert_eq!(p.error(), None);
        let h = p.header().unwrap();
        let unit = if index == 0 {
            NativePhysicsSeriesUnitV1::Volt
        } else {
            NativePhysicsSeriesUnitV1::Ampere
        };
        assert_eq!((h.index, h.unit, h.targets), (index, unit, 6));
        let q = p.progress();
        assert_eq!(
            (
                q.received_bytes,
                q.processed_bytes,
                q.committed_bytes,
                q.frames,
                q.complete_prefix,
                q.retained_points,
                q.mode,
            ),
            (
                RC.len() as u64,
                RC.len() as u64,
                RC.len() as u64,
                20,
                6,
                6,
                NativePhysicsPreviewModeV1::Exact,
            )
        );
        for (i, x) in RC_X.iter().enumerate() {
            let a = p.point(i as u32).unwrap();
            assert_eq!(
                (a.ordinal, a.index, a.unit, a.time_bits),
                (i as u64, index, unit, x.to_bits())
            );
            let want = if index == 0 { *x } else { 1. };
            assert!((f64::from_bits(a.value_bits) - want).abs() <= 64. * f64::EPSILON);
        }
        assert!(p.point(6).is_none());
        let last = p.point(5);
        p.feed(b"junk");
        p.cancel();
        p.finish();
        assert_eq!(p.status(), NativePhysicsPreviewStatusV1::CompleteRecorded);
        assert_eq!(p.progress(), q);
        assert_eq!(p.point(5), last);
    }
}

#[test]
fn recorded_resistor_preview_retains_true_extrema_and_earliest_ties() {
    let cases: &[(u32, &[u64])] = &[
        (4, &[0, 14, 15, 17]),
        (8, &[0, 3, 4, 8, 9, 14, 15, 17]),
        (12, &[0, 3, 4, 5, 6, 9, 10, 11, 12, 14, 15, 17]),
        (17, &[0, 3, 4, 5, 6, 8, 9, 10, 13, 14, 15, 17]),
        (
            18,
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17],
        ),
    ];
    for &(budget, want) in cases {
        let p = playback(RESISTOR, 0, budget, 65536);
        assert_eq!(p.status(), NativePhysicsPreviewStatusV1::CompleteRecorded);
        let q = p.progress();
        assert_eq!(q.complete_prefix, 18);
        assert_eq!(q.retained_points as usize, want.len());
        assert_eq!(
            q.mode,
            if budget >= 18 {
                NativePhysicsPreviewModeV1::Exact
            } else {
                NativePhysicsPreviewModeV1::Extrema
            }
        );
        assert!(q.capacity_bytes <= 1_048_576);
        for (i, &ordinal) in want.iter().enumerate() {
            let a = p.point(i as u32).unwrap();
            assert_eq!(a.ordinal, ordinal);
            assert_eq!(a.time_bits, (ordinal as f64).to_bits());
            assert_eq!(a.value_bits, X[ordinal as usize].to_bits());
            assert_eq!(a.unit, NativePhysicsSeriesUnitV1::Volt);
        }
    }
}

#[test]
fn recorded_prefix_and_explicit_cap_refusal_never_claim_complete() {
    let prefix = RC
        .split_inclusive(|b| *b == b'\n')
        .take(4)
        .map(<[u8]>::len)
        .sum();
    let p = playback(&RC[..prefix], 0, 4, 7);
    assert_eq!(p.status(), NativePhysicsPreviewStatusV1::Incomplete);
    assert_eq!(
        p.error(),
        Some(NativePhysicsPreviewErrorV1 {
            code: NativePhysicsPreviewErrorCodeV1::Incomplete,
            offset: prefix as u64,
        })
    );
    assert_eq!(
        (p.progress().complete_prefix, p.progress().retained_points),
        (1, 1)
    );
    let mut o = options(RC.len(), 0, 1024);
    o.input_bytes = RC.len() as u64 - 1;
    let p = NativePhysicsPreviewV1::new(o);
    assert_eq!(p.status(), NativePhysicsPreviewStatusV1::Invalid);
    assert_eq!(
        p.error().unwrap().code,
        NativePhysicsPreviewErrorCodeV1::InputLimit
    );
    assert_eq!(
        (p.progress().received_bytes, p.progress().capacity_bytes),
        (0, 0)
    );
    let mut p = NativePhysicsPreviewV1::new(options(RC.len(), 0, 1024));
    assert_eq!(
        p.refuse_oversized_chunk(65537),
        NativePhysicsPreviewStatusV1::Invalid
    );
    assert_eq!(
        p.error().unwrap().code,
        NativePhysicsPreviewErrorCodeV1::FrameExtent
    );
    assert_eq!(
        (p.progress().received_bytes, p.progress().processed_bytes),
        (0, 0)
    );
}

#[test]
fn genuine_storage_refusal_record_preserves_eight_independent_samples() {
    // Actual parent native producer refused StorageLaw at ordinal 8. This
    // playback tests the recorded prefix, not a change to numerical acceptance.
    const REFUSAL: &[u8] =
        include_bytes!("../validation/native-physics-viewer/storage-refusal.ndjson");
    const BRANCH: [f64; 8] = [0., 2., -3., 4., -5., 5., -5., 3.];
    for index in 0..2 {
        let p = playback(REFUSAL, index, 1024, 7);
        assert_eq!(p.status(), NativePhysicsPreviewStatusV1::Incomplete);
        assert_eq!(
            p.error(),
            Some(NativePhysicsPreviewErrorV1 {
                code: NativePhysicsPreviewErrorCodeV1::Incomplete,
                offset: REFUSAL.len() as u64,
            })
        );
        let q = p.progress();
        assert_eq!(
            (q.complete_prefix, q.retained_points, q.committed_bytes),
            (8, 8, REFUSAL.len() as u64)
        );
        assert_eq!(p.header().unwrap().targets, 18);
        let unit = if index == 0 {
            NativePhysicsSeriesUnitV1::Volt
        } else {
            NativePhysicsSeriesUnitV1::Ampere
        };
        for (i, branch) in BRANCH.into_iter().enumerate() {
            let a = p.point(i as u32).unwrap();
            let expected = if index == 0 { X[i] } else { branch };
            assert_eq!(
                (a.ordinal, a.index, a.unit, a.time_bits),
                (i as u64, index, unit, (i as f64).to_bits())
            );
            assert!(
                (f64::from_bits(a.value_bits) - expected).abs()
                    <= 64. * f64::EPSILON * expected.abs().max(1.)
            );
        }
        assert!(p.point(8).is_none());
    }
}
