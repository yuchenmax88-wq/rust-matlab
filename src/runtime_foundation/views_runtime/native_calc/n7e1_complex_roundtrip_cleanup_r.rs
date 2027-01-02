//! Actual complex source roundtrip cancellation after paid second output plane. Child stream_output.rs.
use super::*;
use crate::resource_context_v1::ledger_v1::{
    ResourceLedgerHealthV1, TEST_NATIVE_COMPLEX_CALC_CONTEXT_PROBE,
};
use crate::runtime_experimental::calc_native_inputs_with_format_and_metadata_json;
use std::{
    cell::RefCell,
    sync::{Arc, atomic::Ordering},
};
thread_local! {static CAP:RefCell<Option<ResourceContextV1>>=const{RefCell::new(None)};}
fn capture(c: &ResourceContextV1) {
    CAP.with(|p| {
        assert!(p.borrow().is_none());
        *p.borrow_mut() = Some(c.clone());
    })
}
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "nv-n7e1-roundtrip-r-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        set_probe(None);
        TEST_NATIVE_COMPLEX_CALC_CONTEXT_PROBE.with(|p| *p.borrow_mut() = None);
        CAP.with(|p| *p.borrow_mut() = None);
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn n7e1_r_actual_c64_roundtrip_output_second_plane_cleanup() {
    let d = Dir::new();
    let p = d.0.join("input.complex");
    let mut bytes = b"NVCOMPL1".to_vec();
    bytes.extend([2, 0, 0, 0, 0, 0, 0, 0]);
    for w in [257u64, 1].into_iter().chain(0..514) {
        bytes.extend(w.to_le_bytes())
    }
    fs::write(&p, &bytes).unwrap();
    let l = ResourceLimitsV1 {
        resident_bytes: 4112,
        work_credits: 3088,
        payload_bytes: 8256,
        disk_bytes: 4144,
        workers: 1,
    };
    for (i, cut, wp) in [
        (
            0,
            OutputEvent::BeforeChunk {
                offset: 2088,
                words: 256,
            },
            (2317, 6200),
        ),
        (
            1,
            OutputEvent::AfterChunk {
                offset: 2088,
                words: 256,
            },
            (3085, 8248),
        ),
        (2, OutputEvent::BeforePublish, (3088, 8256)),
        (3, OutputEvent::AfterPublish, (3088, 8256)),
    ] {
        let out = d.0.join(format!("cut-{i}"));
        let cancel = Arc::new(AtomicBool::new(false));
        let c = cancel.clone();
        TEST_NATIVE_COMPLEX_CALC_CONTEXT_PROBE.with(|p| *p.borrow_mut() = Some(capture));
        set_probe(Some(Box::new(move |e, _| {
            if e == cut {
                c.store(true, Ordering::Release);
            }
        })));
        let r = calc_native_inputs_with_format_and_metadata_json(
            "Z=C;",
            Some("Z"),
            &[("C", p.as_path())],
            Some(&out),
            NativeOutputFormatV1::NvCompl1,
            l,
            16 * 1024 * 1024,
            &cancel,
        );
        set_probe(None);
        if i < 3 {
            assert_eq!(r.unwrap_err().code, "R_CANCELLED");
            assert!(!out.exists());
        } else {
            assert!(r.is_ok());
            assert_eq!(fs::read(&out).unwrap(), bytes);
            fs::remove_file(&out).unwrap();
        }
        let c = CAP
            .with(|p| p.borrow_mut().take())
            .expect("actual primary context");
        let s = c.snapshot().unwrap();
        assert_eq!((s.work_spent, s.payload_spent), wp);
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
        assert_eq!(fs::read_dir(&d.0).unwrap().count(), 1);
    }
}
