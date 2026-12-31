//! Independent actual binary/text ingress, paid-read cancellation, EOF and ownership probes.
use super::*;
use std::{
    cell::{Cell, RefCell},
    io::Write,
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static ID: AtomicU64 = AtomicU64::new(0);
const NA: u64 = u64::MAX;
const RECORDS: [u64; 15] = [1, 0, 1, NA, NA, 0, 0, 1, NA, NA, 5, 0, 1, NA, NA];
const PARAMETERS: [f64; 4] = [99., 1., 1., 1.];
const TIME: [f64; 3] = [0., 1., 2.];
const TABLE: [f64; 3] = [1., 5., 9.];
const GUESS: [f64; 3] = [1., -2., 1.];
const TEXT: &str = "NVMNATEXT2 1 3 4 1 3 3\n[topology]\nV 0 gnd\nR 0 gnd\nL 0 gnd\n[parameters]\n0 99 V\n1 1 ohm\n2 1 H 1 A\n[driven]\n0\n[knots]\n0 s\n1 s\n2 s\n[amplitudes]\n1 V\n5 V\n9 V\n[guess]\n1 V\n-2 A\n1 A\n[end]\n";
const BINARY_BYTES: u64 = 296;
const TEXT_WORK: u128 = 7694;
fn binary() -> Vec<u8> {
    let mut x = b"NVMNA002".to_vec();
    for v in [1u64, 3, 4, 1, 3, 0, 3]
        .into_iter()
        .chain(RECORDS)
        .chain(PARAMETERS.map(f64::to_bits))
        .chain([0])
        .chain(TIME.map(f64::to_bits))
        .chain(TABLE.map(f64::to_bits))
        .chain(GUESS.map(f64::to_bits))
    {
        x.extend(v.to_le_bytes());
    }
    assert_eq!(x.len() as u64, BINARY_BYTES);
    x
}
struct Temp(PathBuf);
impl Temp {
    fn new(bytes: &[u8]) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n3e-r-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&p, bytes).unwrap();
        Self(p)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
fn options() -> NativePhysicsAdaptiveFileOptionsV1 {
    NativePhysicsAdaptiveFileOptionsV1 {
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
        input_bytes: 65_536,
        response_bytes: 1 << 20,
        selection: NativePhysicsObservationSelectionV2::All,
        initial_time: 0.,
        policy: NativePhysicsAdaptiveFilePolicyV1 {
            end_time: 1.,
            minimum_h: 0.125,
            initial_h: 1.,
            maximum_h: 1.,
            tolerance: NativeMnaAdaptiveBeToleranceV1 {
                absolute_v: 0.125,
                absolute_a: 0.5,
                relative: 0.,
            },
            max_total_attempts: 8,
            max_consecutive_rejections: 4,
        },
    }
}
thread_local! {static CAPTURE:RefCell<Option<ResourceContextV1>>=const{RefCell::new(None)};}
fn capture(c: &ResourceContextV1) {
    CAPTURE.with(|x| {
        assert!(x.borrow().is_none());
        *x.borrow_mut() = Some(c.clone());
    });
}
fn before() {
    native_physics::TEST_NATIVE_PHYSICS_ADAPTIVE_FILE_CONTEXT_PROBE.with(|p| {
        assert!(p.borrow().is_none());
        *p.borrow_mut() = Some(capture);
    });
}
fn after() -> ResourceContextSnapshotV1 {
    native_physics::TEST_NATIVE_PHYSICS_ADAPTIVE_FILE_CONTEXT_PROBE
        .with(|p| *p.borrow_mut() = None);
    let c = CAPTURE.with(|x| x.borrow_mut().take().expect("authentic local file context"));
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations,
            s.active_jobs
        ),
        (0, 0, 0, 0, 0, 0)
    );
    s
}
#[allow(clippy::result_large_err)] // Test helper retains the genuine typed host error.
fn call(
    path: &Path,
    text: bool,
    w: &mut dyn Write,
    flag: &AtomicBool,
) -> Result<NativePhysicsAdaptiveObservationRunReceiptV1, NativePhysicsAdaptiveFileRunErrorV1> {
    if text {
        run_native_physics_text_adaptive_file_v1(path, options(), w, flag)
    } else {
        run_native_physics_adaptive_file_v1(path, options(), w, flag)
    }
}
#[test]
fn n3e_r_actual_binary_and_text_six_ingress_no_schedule_or_leaked_owner() {
    use NativePhysicsStageV1 as S;
    let mut snapshots = Vec::new();
    for text in [false, true] {
        let b = binary();
        let p = Temp::new(if text { TEXT.as_bytes() } else { &b });
        let reads = Rc::new(RefCell::new(Vec::new()));
        let rh = reads.clone();
        let sec = Rc::new(RefCell::new(Vec::new()));
        let sh = sec.clone();
        let eof = Rc::new(Cell::new(0));
        let eh = eof.clone();
        before();
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |point| match point {
                TestPoint::NativePhysicsBeforeFileRead {
                    offset,
                    words,
                    is_f64,
                } => rh.borrow_mut().push((offset, words, is_f64)),
                TestPoint::NativePhysicsTextSectionCommitted {
                    stage,
                    owner,
                    capacity_bytes,
                } => sh.borrow_mut().push((stage, owner, capacity_bytes)),
                TestPoint::NativePhysicsBeforeFileEof { offset } => {
                    assert_eq!(offset, BINARY_BYTES);
                    eh.set(eh.get() + 1);
                }
                TestPoint::NativePhysicsTextAfterEofAuthorization { offset } => {
                    assert_eq!(offset, TEXT.len() as u64);
                    eh.set(eh.get() + 1);
                }
                TestPoint::MnaScheduleBeforePair { .. }
                | TestPoint::MnaScheduleAfterAuthorization { .. } => {
                    panic!("adaptive file must never allocate/bind fake schedule")
                }
                _ => {}
            }))
        });
        let mut out = Vec::new();
        let r = call(p.path(), text, &mut out, &NO).unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        let snap = after();
        assert_eq!(eof.get(), 1);
        assert_eq!(snap.work_spent, r.job.work_spent);
        assert_eq!(snap.payload_spent, r.job.payload_spent);
        assert_eq!(snap.peak_resident_bytes, r.job.peak_resident_bytes);
        if text {
            assert!(reads.borrow().is_empty());
            let v = sec.borrow();
            assert_eq!(
                v.iter().map(|r| r.0).collect::<Vec<_>>(),
                [
                    S::Topology,
                    S::Parameters,
                    S::Ordinals,
                    S::Knots,
                    S::Table,
                    S::Guess
                ]
            );
            assert_eq!(
                v.iter().map(|r| r.2).collect::<Vec<_>>(),
                [120, 32, 8, 24, 24, 24]
            );
            for i in 0..v.len() {
                for j in 0..i {
                    assert_ne!(v[i].1, v[j].1);
                }
            }
        } else {
            assert!(sec.borrow().is_empty());
            assert_eq!(
                *reads.borrow(),
                [
                    (64, 15, false),
                    (184, 4, true),
                    (216, 1, false),
                    (224, 3, true),
                    (248, 3, true),
                    (272, 3, true)
                ]
            );
        }
        assert_eq!(r.progress.accepted_prefix, 5);
        snapshots.push(snap);
    }
    assert_eq!(
        snapshots[1].work_spent - snapshots[0].work_spent,
        2 * TEXT.len() as u128 + TEXT_WORK - 135
    );
    assert_eq!(
        snapshots[0].allocator_attempts,
        snapshots[1].allocator_attempts
    );
    assert_eq!(
        snapshots[0].accepted_allocations,
        snapshots[1].accepted_allocations
    );
    assert_eq!(
        snapshots[0].peak_resident_bytes,
        snapshots[1].peak_resident_bytes
    );
}
#[test]
fn n3e_r_actual_shared_read_and_eof_failure_cleanup_no_output() {
    use NativePhysicsCauseV1 as C;
    use NativePhysicsStageV1 as S;
    for lane in 0..8 {
        // Both static EOF append and cancel are actual, after initial file extent.
        // The split text lane pads with an authored comment, so refill is real.
        let text = lane >= 4;
        let b = binary();
        let long = if lane == 7 {
            format!("#{}\n{TEXT}", "x".repeat(2050))
        } else {
            TEXT.to_owned()
        };
        let path = Temp::new(if text { long.as_bytes() } else { &b });
        let flag = Arc::new(AtomicBool::new(false));
        let fh = flag.clone();
        let seen = Rc::new(Cell::new(false));
        let sh = seen.clone();
        let p = path.0.clone();
        let mut out = Vec::new();
        before();
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |point| {
                let trigger = match point {
                    TestPoint::NativePhysicsAfterHeaderAuthorization {} if lane == 0 => true,
                    TestPoint::NativePhysicsBeforeFileRead { offset: 184, .. } if lane == 1 => {
                        std::fs::OpenOptions::new()
                            .write(true)
                            .open(&p)
                            .unwrap()
                            .set_len(184)
                            .unwrap();
                        true
                    }
                    TestPoint::NativePhysicsBeforeFileEof { offset } if lane == 2 || lane == 3 => {
                        assert_eq!(offset, BINARY_BYTES);
                        if lane == 3 {
                            std::fs::OpenOptions::new()
                                .append(true)
                                .open(&p)
                                .unwrap()
                                .write_all(&[1])
                                .unwrap();
                        }
                        true
                    }
                    TestPoint::NativePhysicsTextAfterRefillAuthorization { offset: 0, .. }
                        if lane == 4 =>
                    {
                        true
                    }
                    TestPoint::NativePhysicsTextAfterEofAuthorization { offset }
                        if lane == 5 || lane == 6 =>
                    {
                        assert_eq!(offset, TEXT.len() as u64);
                        if lane == 6 {
                            std::fs::OpenOptions::new()
                                .append(true)
                                .open(&p)
                                .unwrap()
                                .write_all(b"x")
                                .unwrap();
                        }
                        true
                    }
                    TestPoint::NativePhysicsTextAfterRefillAuthorization {
                        offset: 2048, ..
                    } if lane == 7 => true,
                    TestPoint::MnaScheduleBeforePair { .. } => panic!("fake schedule"),
                    _ => false,
                };
                if trigger {
                    assert!(!sh.get());
                    sh.set(true);
                    if matches!(lane, 0 | 2 | 4 | 5 | 7) {
                        fh.store(true, Ordering::SeqCst);
                    }
                }
            }))
        });
        let e = call(path.path(), text, &mut out, &flag).unwrap_err();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        let snap = after();
        assert!(seen.get());
        assert!(out.is_empty());
        let NativePhysicsAdaptiveFileRunErrorV1::Ingress { stage, cause, job } = e else {
            panic!("actual ingress error")
        };
        assert_eq!(
            stage,
            if matches!(lane, 0 | 4 | 7) {
                S::Header
            } else if lane == 1 {
                S::Parameters
            } else {
                S::Guess
            }
        );
        let job = job.unwrap();
        assert_eq!(
            (snap.work_spent, snap.payload_spent),
            (job.work_spent, job.payload_spent)
        );
        if matches!(lane, 0 | 2 | 4 | 5 | 7) {
            assert!(matches!(cause,C::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled));
        } else {
            let off = if lane == 1 {
                184
            } else if lane == 3 {
                BINARY_BYTES
            } else {
                TEXT.len() as u64
            };
            assert_eq!(cause, C::FileFormat { offset: off });
        }
        match lane {
            0 => assert_eq!((job.work_spent, job.payload_spent), (64, 64)),
            1 => assert_eq!((job.work_spent, job.payload_spent), (106, 216)),
            2 | 3 => assert_eq!(job.payload_spent, BINARY_BYTES),
            4 => assert_eq!(
                (job.work_spent, job.payload_spent),
                (2 * TEXT.len() as u128, TEXT.len() as u64)
            ),
            5 | 6 => assert_eq!(job.payload_spent, TEXT.len() as u64),
            7 => assert_eq!(
                (job.work_spent, job.payload_spent),
                (2 * long.len() as u128, long.len() as u64)
            ),
            _ => unreachable!(),
        }
    }
}
