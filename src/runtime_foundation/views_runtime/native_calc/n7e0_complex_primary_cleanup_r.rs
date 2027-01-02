//! Actual primary context capture after success or output cancellation.
//! Child stream_output.rs; existing actual output hooks plus scoped context test probe.
use super::*;
use crate::resource_context_v1::ledger_v1::{
    ResourceLedgerHealthV1, TEST_NATIVE_COMPLEX_CALC_CONTEXT_PROBE,
};
use crate::runtime_experimental::calc_native_inputs_with_format_and_metadata_json;
use std::{
    cell::RefCell,
    sync::{Arc, atomic::Ordering},
};
thread_local! {static CAPTURE:RefCell<Option<ResourceContextV1>>=const{RefCell::new(None)};}
fn capture(c: &ResourceContextV1) {
    CAPTURE.with(|x| {
        assert!(x.borrow().is_none());
        *x.borrow_mut() = Some(c.clone());
    });
}
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        set_probe(None);
        TEST_NATIVE_COMPLEX_CALC_CONTEXT_PROBE.with(|p| *p.borrow_mut() = None);
        CAPTURE.with(|x| *x.borrow_mut() = None);
    }
}
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n7e0-primary-cleanup-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn p(&self, n: &str) -> PathBuf {
        self.0.join(n)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn file(p: &Path, neg: bool) {
    let mut b = b"NVDENSE1".to_vec();
    for w in [257u64, 1].into_iter().chain((0..257).map(|i| {
        if neg {
            (-(i as f64)).to_bits()
        } else {
            (i as f64).to_bits()
        }
    })) {
        b.extend(w.to_le_bytes());
    }
    fs::write(p, b).unwrap();
}
const CODE: &str = "C=complex(A,B); X=real(C); Y=imag(C);";
const LIM: ResourceLimitsV1 = ResourceLimitsV1 {
    resident_bytes: 4112,
    work_credits: 3088,
    payload_bytes: 8256,
    disk_bytes: 4144,
    workers: 1,
};
#[test]
fn n7e0_r_actual_primary_context_second_plane_and_publish_cleanup() {
    let d = Dir::new();
    let a = d.p("first.dense");
    let b = d.p("second.dense");
    file(&a, false);
    file(&b, true);
    for (i, cut, expected) in [
        (
            0,
            Some(OutputEvent::BeforeChunk {
                offset: 2088,
                words: 256,
            }),
            (2317, 6200),
        ),
        (
            1,
            Some(OutputEvent::AfterChunk {
                offset: 2088,
                words: 256,
            }),
            (3085, 8248),
        ),
        (2, Some(OutputEvent::BeforePublish), (3088, 8256)),
        (3, Some(OutputEvent::AfterPublish), (3088, 8256)),
        (4, None, (3088, 8256)),
    ] {
        let _guard = Guard;
        let out = d.p(&format!("cut-{i}.complex"));
        let cancel = Arc::new(AtomicBool::new(false));
        let c = cancel.clone();
        TEST_NATIVE_COMPLEX_CALC_CONTEXT_PROBE.with(|p| *p.borrow_mut() = Some(capture));
        set_probe(Some(Box::new(move |event, _| {
            if Some(event) == cut {
                c.store(true, Ordering::Release);
            }
        })));
        let r = calc_native_inputs_with_format_and_metadata_json(
            CODE,
            Some("C"),
            &[("A", a.as_path()), ("B", b.as_path())],
            Some(&out),
            NativeOutputFormatV1::NvCompl1,
            LIM,
            16 * 1024 * 1024,
            &cancel,
        );
        set_probe(None);
        if i < 3 {
            assert_eq!(r.unwrap_err().code, "R_CANCELLED");
            assert!(!out.exists());
        } else {
            assert!(r.is_ok());
            assert_eq!(fs::metadata(&out).unwrap().len(), 4144);
            fs::remove_file(&out).unwrap();
        }
        let ctx = CAPTURE
            .with(|x| x.borrow_mut().take())
            .expect("captured actual primary context");
        let s = ctx.snapshot().unwrap();
        assert_eq!((s.work_spent, s.payload_spent), expected);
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
        assert_eq!(fs::read_dir(&d.0).unwrap().count(), 2);
    }
    let _guard = Guard;
    let out = d.p("never-created.complex");
    TEST_NATIVE_COMPLEX_CALC_CONTEXT_PROBE.with(|p| *p.borrow_mut() = Some(capture));
    let e = calc_native_inputs_with_format_and_metadata_json(
        CODE,
        Some("X"),
        &[("A", a.as_path()), ("B", b.as_path())],
        Some(&out),
        NativeOutputFormatV1::NvCompl1,
        LIM,
        16 * 1024 * 1024,
        &AtomicBool::new(false),
    )
    .unwrap_err();
    assert_eq!((e.code, e.kernels_started), ("R_NATIVE_OUTPUT_FORMAT", 0));
    assert!(!out.exists());
    CAPTURE.with(|x| assert!(x.borrow().is_none()));
}
