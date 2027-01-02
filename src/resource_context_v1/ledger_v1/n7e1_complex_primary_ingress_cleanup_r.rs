//! Actual primary C64 ingress context cleanup and prepay typed refusal. Child ledger_v1.rs.
use super::*;
use crate::runtime_experimental::{
    NativeOutputFormatV1, calc_native_inputs_with_format_and_metadata_json,
};
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static NEXT: AtomicU64 = AtomicU64::new(0);
thread_local! {static CAP:RefCell<Option<ResourceContextV1>>=const{RefCell::new(None)};}
fn capture(c: &ResourceContextV1) {
    CAP.with(|p| {
        assert!(p.borrow().is_none());
        *p.borrow_mut() = Some(c.clone());
    })
}
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| *p.borrow_mut() = None);
        TEST_NATIVE_COMPLEX_CALC_CONTEXT_PROBE.with(|p| *p.borrow_mut() = None);
        CAP.with(|p| *p.borrow_mut() = None);
    }
}
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "nv-n7e1-primary-r-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn input(d: &Dir, bad: bool) -> PathBuf {
    let p = d.0.join("input.complex");
    let mut b = b"NVCOMPL1".to_vec();
    b.extend([2, 0, 0, 0, 0, 0, 0, 0]);
    for w in [257u64, 1].into_iter().chain((0..514).map(|i| {
        if bad && i == 513 {
            0x7ff8_0000_0000_0042
        } else {
            i
        }
    })) {
        b.extend(w.to_le_bytes())
    }
    std::fs::write(&p, b).unwrap();
    p
}
const LIM: ResourceLimitsV1 = ResourceLimitsV1 {
    resident_bytes: 4112,
    work_credits: 3088,
    payload_bytes: 8256,
    disk_bytes: 4144,
    workers: 1,
};
#[test]
fn n7e1_r_actual_primary_c64_ingress_failure_and_ready_cleanup() {
    let d = Dir::new();
    for cut in 0..5 {
        let _guard = Guard;
        let p = input(&d, cut == 0);
        let out = d.0.join("output.complex");
        let cancel = Rc::new(AtomicBool::new(false));
        let c = cancel.clone();
        let hit = Rc::new(Cell::new(false));
        let h = hit.clone();
        TEST_NATIVE_COMPLEX_CALC_CONTEXT_PROBE.with(|p| *p.borrow_mut() = Some(capture));
        TEST_PROBE.with(|p| {
            *p.borrow_mut() = Some(Box::new(move |p| {
                let take = match p {
                    TestPoint::NativePhysicsBeforeFileRead { offset: 2088, .. } if cut == 1 => true,
                    TestPoint::NativeComplexFileBeforeCommit {} if cut == 2 => true,
                    TestPoint::NativeComplexFileAfterCommit {} if cut == 3 => true,
                    _ => false,
                };
                if take {
                    h.set(true);
                    c.store(true, Ordering::Release);
                }
            }))
        });
        let r = calc_native_inputs_with_format_and_metadata_json(
            "Z=C;",
            Some("Z"),
            &[("C", p.as_path())],
            Some(&out),
            NativeOutputFormatV1::NvCompl1,
            LIM,
            16 * 1024 * 1024,
            &cancel,
        );
        TEST_PROBE.with(|p| *p.borrow_mut() = None);
        if cut < 4 {
            let e = r.unwrap_err();
            assert_eq!(
                (e.code, e.kernels_started),
                (
                    if cut == 0 {
                        "R_NATIVE_NONFINITE"
                    } else {
                        "R_CANCELLED"
                    },
                    0
                )
            );
            assert!(!out.exists());
        } else {
            assert!(r.is_ok());
            assert_eq!(std::fs::read(&p).unwrap(), std::fs::read(&out).unwrap());
            std::fs::remove_file(&out).unwrap();
        }
        assert_eq!(hit.get(), (1..4).contains(&cut));
        let c = CAP
            .with(|p| p.borrow_mut().take())
            .expect("actual primary complex context");
        let s = c.snapshot().unwrap();
        assert_eq!(
            (s.work_spent, s.payload_spent),
            match cut {
                1 => (1539, 4104),
                4 => (3088, 8256),
                _ => (1542, 4112),
            }
        );
        assert_eq!(
            (
                s.allocator_attempts,
                s.accepted_allocations,
                s.peak_resident_bytes
            ),
            (2, 2, 4112)
        );
        assert_eq!(
            (
                s.pending_bytes,
                s.committed_bytes,
                s.live_owners,
                s.live_pin_slots,
                s.live_reservations,
                s.active_jobs,
                s.disk_reserved,
                s.workers_held
            ),
            (0, 0, 0, 0, 0, 0, 0, 0)
        );
        assert_eq!(s.health, ResourceLedgerHealthV1::Ready);
        assert_eq!(std::fs::read_dir(&d.0).unwrap().count(), 1);
    }
    let _guard = Guard;
    let p = input(&d, true);
    let out = d.0.join("never-created");
    TEST_NATIVE_COMPLEX_CALC_CONTEXT_PROBE.with(|p| *p.borrow_mut() = Some(capture));
    let e = calc_native_inputs_with_format_and_metadata_json(
        "Z=C;",
        Some("Z"),
        &[("C", p.as_path())],
        Some(&out),
        NativeOutputFormatV1::NvDense1,
        LIM,
        16 * 1024 * 1024,
        &NO,
    )
    .unwrap_err();
    assert_eq!((e.code, e.kernels_started), ("R_NATIVE_OUTPUT_FORMAT", 0));
    CAP.with(|p| assert!(p.borrow().is_none()));
    assert!(!out.exists());
}
