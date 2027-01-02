//! Actual primary lower FFT failure/cancel and post-return context cleanup.
//! Child ledger_v1.rs, existing scoped native complex context probe.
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
static NEXT: AtomicU64 = AtomicU64::new(0);
thread_local! {static CAP:RefCell<Option<ResourceContextV1>>=const{RefCell::new(None)};}
fn capture(c: &ResourceContextV1) {
    CAP.with(|p| {
        assert!(p.borrow().is_none());
        *p.borrow_mut() = Some(c.clone());
    });
}
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "nv-n7e2-primary-r-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| *p.borrow_mut() = None);
        TEST_NATIVE_COMPLEX_CALC_CONTEXT_PROBE.with(|p| *p.borrow_mut() = None);
        CAP.with(|p| *p.borrow_mut() = None);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn input(d: &Dir, overflow: bool) -> PathBuf {
    let p = d.0.join("input.complex");
    let n = if overflow { 2u64 } else { 1024 };
    let mut b = b"NVCOMPL1".to_vec();
    b.extend([2, 0, 0, 0, 0, 0, 0, 0]);
    for x in [n, 1] {
        b.extend(x.to_le_bytes());
    }
    for plane in 0..2 {
        for _ in 0..n {
            let x = if overflow && plane == 0 {
                f64::MAX
            } else if plane == 0 {
                1.
            } else {
                0.
            };
            b.extend(x.to_bits().to_le_bytes());
        }
    }
    std::fs::write(&p, b).unwrap();
    p
}
#[test]
fn n7e2_r_actual_primary_fft_paid_adopt_precommit_postcommit_and_typed_failure() {
    for cut in 0..4 {
        let d = Dir::new();
        let a = input(&d, cut == 3);
        let out = d.0.join("never-output.complex");
        let cancel = Rc::new(AtomicBool::new(false));
        let cc = cancel.clone();
        let hit = Rc::new(Cell::new(false));
        let h = hit.clone();
        TEST_NATIVE_COMPLEX_CALC_CONTEXT_PROBE.with(|p| *p.borrow_mut() = Some(capture));
        TEST_PROBE.with(|p| {
            *p.borrow_mut() = Some(Box::new(move |p| {
                let take = match p {
                    TestPoint::NativeFftAfterPay {
                        phase: NativeFftPhaseV1::Adopt,
                        site,
                        ..
                    } if cut == 0 && site.plane == Some(1) && site.offset == Some(256) => true,
                    TestPoint::NativeFftBeforeCommit { .. } if cut == 1 => true,
                    TestPoint::NativeFftAfterCommit { .. } if cut == 2 => true,
                    _ => false,
                };
                if take {
                    h.set(true);
                    cc.store(true, Ordering::Release);
                }
            }))
        });
        let limits = ResourceLimitsV1 {
            resident_bytes: 32768,
            work_credits: 144384,
            payload_bytes: 32800,
            disk_bytes: 16416,
            workers: 1,
        };
        let e = calc_native_inputs_with_format_and_metadata_json(
            "F=ifft(A);",
            Some("F"),
            &[("A", a.as_path())],
            Some(&out),
            NativeOutputFormatV1::NvCompl1,
            limits,
            16 * 1024 * 1024,
            &cancel,
        )
        .unwrap_err();
        TEST_PROBE.with(|p| *p.borrow_mut() = None);
        assert_eq!(hit.get(), cut < 3);
        assert_eq!(
            e.code,
            if cut == 3 {
                "R_NATIVE_FFT_NONFINITE"
            } else {
                "R_CANCELLED"
            }
        );
        assert_eq!(e.kernels_started, 1);
        assert!(!out.exists());
        let ctx = CAP
            .with(|p| p.borrow_mut().take())
            .expect("actual native FFT primary context");
        let s = ctx.snapshot().unwrap();
        assert_eq!(
            (
                s.work_spent,
                s.payload_spent,
                s.allocator_attempts,
                s.accepted_allocations,
                s.peak_resident_bytes
            ),
            if cut == 3 {
                (48, 32, 4, 4, 64)
            } else {
                (if cut == 0 { 137724 } else { 138236 }, 16384, 4, 4, 32768)
            }
        );
        assert_eq!(
            (
                s.committed_bytes,
                s.pending_bytes,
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
}
