//! Actual header/state work debit and cancellation on both sides.
use super::*;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};
fn opt() -> NativePhysicsObservationOptionsV2 {
    NativePhysicsObservationOptionsV2 {
        limits: ResourceLimitsV1 {
            resident_bytes: 128 << 20,
            work_credits: 1_000_000_000,
            payload_bytes: 32 << 20,
            disk_bytes: 0,
            workers: 1,
        },
        slots: LedgerSlotsV1 {
            jobs: 1,
            owners: 96,
            reservations: 48,
            pins: 128,
            metadata_bytes: 1_000_000,
        },
        input_bytes: 65536,
        response_bytes: 1048576,
        selection: NativePhysicsObservationSelectionV2::All,
    }
}
fn path(diode: bool) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(if diode {
        "validation/native-diode-wire-r/fixtures/resource.txt"
    } else {
        "validation/native-vccs-physical/fixtures/positive.txt"
    })
}
macro_rules! assert_paid {
    ($name:ident,$run:path,$frame:ident,$before:ident,$after:ident,$write:ident) => {
        #[test]
        fn $name() {
            for diode in [false, true] {
                for frame in [$frame::Header, $frame::StateBegin { ordinal: 0 }] {
                    let expected = if diode {
                        if frame == $frame::Header { 144 } else { 192 }
                    } else {
                        128
                    };
                    let mut spent = [0; 2];
                    let mut payload = [0; 2];
                    let mut bytes0 = Vec::new();
                    for (i, after) in [false, true].into_iter().enumerate() {
                        let flag = Arc::new(AtomicBool::new(false));
                        let f = flag.clone();
                        let mut out = Vec::new();
                        TEST_PROBE.with(|p| {
                            assert!(p.borrow().is_none());
                            *p.borrow_mut() = Some(Box::new(move |point| match point {
                                TestPoint::$before {
                                    frame: got, work, ..
                                } if got == frame => {
                                    assert_eq!(work, expected);
                                    if !after {
                                        f.store(true, Ordering::SeqCst);
                                    }
                                }
                                TestPoint::$after {
                                    frame: got, work, ..
                                } if got == frame => {
                                    assert!(after);
                                    assert_eq!(work, expected);
                                    f.store(true, Ordering::SeqCst);
                                }
                                TestPoint::$write { frame: got, .. } if got == frame => {
                                    panic!("cancelled frame written")
                                }
                                _ => {}
                            }));
                        });
                        let r = $run(&path(diode), opt(), &mut out, &flag).unwrap_err();
                        TEST_PROBE.with(|p| *p.borrow_mut() = None);
                        assert!(flag.load(Ordering::SeqCst));
                        assert_eq!(r.frame, Some(frame));
                        assert_eq!(
                            r.progress.accepted_prefix,
                            if frame == $frame::Header { 0 } else { 1 }
                        );
                        assert_eq!(r.progress.emitted_prefix, 0);
                        let j = r.job.unwrap();
                        assert_eq!((j.pending_bytes, j.live_reservations), (0, 0));
                        spent[i] = j.work_spent;
                        payload[i] = j.payload_spent;
                        if i == 0 {
                            bytes0 = out;
                        } else {
                            assert_eq!(out, bytes0);
                        }
                    }
                    assert_eq!(spent[1] - spent[0], expected);
                    assert_eq!(payload[1], payload[0]);
                }
            }
        }
    };
}
assert_paid!(
    n2d10_strict_diode_wire_paid_cancellation,
    run_native_physics_text_observation_v2,
    NativePhysicsObservationFrameV2,
    NativePhysicsObservationBeforeOutputWork,
    NativePhysicsObservationAfterOutputWork,
    NativePhysicsObservationBeforeOutputWrite
);
assert_paid!(
    n2d10_refined_diode_wire_paid_cancellation,
    run_native_physics_text_refined_observation_v3,
    NativePhysicsRefinedObservationFrameV3,
    NativePhysicsRefinedObservationBeforeOutputWork,
    NativePhysicsRefinedObservationAfterOutputWork,
    NativePhysicsRefinedObservationBeforeOutputWrite
);
