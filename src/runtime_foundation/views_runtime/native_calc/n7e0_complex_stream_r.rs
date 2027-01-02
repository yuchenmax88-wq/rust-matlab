//! Actual shared stream events and true paid second-plane prefix. Child stream_output.rs.
use super::*;
use crate::runtime_experimental::calc_native_inputs_with_format_and_metadata_json;
use std::{
    cell::RefCell,
    rc::Rc,
    sync::{Arc, atomic::Ordering},
};
const SRC: &str = "C=complex(A,B); D=C; X=real(D); Y=imag(C);";
const LIM: ResourceLimitsV1 = ResourceLimitsV1 {
    resident_bytes: 4112,
    work_credits: 3088,
    payload_bytes: 8256,
    disk_bytes: 4144,
    workers: 1,
};
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n7e0-stream-r-{}-{}",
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
        set_probe(None);
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn file(p: &Path, negative: bool) {
    let mut b = b"NVDENSE1".to_vec();
    for w in [257u64, 1].into_iter().chain((0..257).map(|i| {
        if negative {
            (-(i as f64)).to_bits()
        } else {
            (i as f64).to_bits()
        }
    })) {
        b.extend(w.to_le_bytes());
    }
    fs::write(p, b).unwrap();
}
fn run(a: &Path, b: &Path, out: &Path, cancel: &AtomicBool) -> O<String> {
    calc_native_inputs_with_format_and_metadata_json(
        SRC,
        Some("C"),
        &[("A", a), ("B", b)],
        Some(out),
        NativeOutputFormatV1::NvCompl1,
        LIM,
        16 * 1024 * 1024,
        cancel,
    )
}
fn exact(out: &Path) {
    let x = fs::read(out).unwrap();
    let mut b = b"NVCOMPL1".to_vec();
    b.extend([2, 0, 0, 0, 0, 0, 0, 0]);
    for w in [257u64, 1]
        .into_iter()
        .chain((0..257).map(|i| (i as f64).to_bits()))
        .chain((0..257).map(|i| (-(i as f64)).to_bits()))
    {
        b.extend(w.to_le_bytes());
    }
    assert_eq!(x, b);
}
#[test]
fn n7e0_r_actual_two_plane_stream_paid_prefix_and_publish() {
    let d = Dir::new();
    let a = d.p("first.dense");
    let b = d.p("second.dense");
    let out = d.p("out.complex");
    file(&a, false);
    file(&b, true);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let s = seen.clone();
    let dest = out.clone();
    set_probe(Some(Box::new(move |e, j| {
        let x = j.snapshot().unwrap();
        s.borrow_mut().push((
            e,
            x.work_spent,
            x.payload_spent,
            x.disk_reserved,
            dest.exists(),
        ));
    })));
    run(&a, &b, &out, &AtomicBool::new(false)).unwrap();
    set_probe(None);
    exact(&out);
    assert_eq!(fs::read_dir(&d.0).unwrap().count(), 3);
    let mut w = 1542;
    let mut p = 4112;
    let mut chunks = Vec::new();
    for &(event, work, payload, disk, exists) in seen.borrow().iter() {
        match event {
            OutputEvent::AfterHeader => {
                w += 4;
                p += 32;
            }
            OutputEvent::AfterChunk { offset, words } => {
                chunks.push((offset, words));
                w += 3 * words as u128;
                p += 8 * words as u64;
            }
            _ => {}
        }
        assert_eq!((work, payload, disk), (w, p, 4144), "{event:?}");
        assert_eq!(
            exists,
            matches!(event, OutputEvent::AfterPublish | OutputEvent::AfterCleanup)
        );
    }
    assert_eq!(chunks, [(32, 256), (2080, 1), (2088, 256), (4136, 1)]);
    assert_eq!((w, p), (3088, 8256));
}
#[test]
fn n7e0_r_actual_second_plane_cancel_and_publish_no_retraction() {
    let d = Dir::new();
    let a = d.p("first.dense");
    let b = d.p("second.dense");
    file(&a, false);
    file(&b, true);
    for (i, cut, expected) in [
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
        (
            2,
            OutputEvent::BeforeChunk {
                offset: 4136,
                words: 1,
            },
            (3085, 8248),
        ),
        (
            3,
            OutputEvent::AfterChunk {
                offset: 4136,
                words: 1,
            },
            (3088, 8256),
        ),
        (4, OutputEvent::BeforeSync, (3088, 8256)),
        (5, OutputEvent::AfterSync, (3088, 8256)),
        (6, OutputEvent::BeforePublish, (3088, 8256)),
        (7, OutputEvent::AfterPublish, (3088, 8256)),
        (8, OutputEvent::AfterCleanup, (3088, 8256)),
    ] {
        let out = d.p(&format!("cut-{i}.complex"));
        let hit = Rc::new(RefCell::new(None));
        let h = hit.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let c = cancel.clone();
        set_probe(Some(Box::new(move |event, j| {
            if event == cut {
                let t = j.snapshot().unwrap();
                *h.borrow_mut() = Some((t.work_spent, t.payload_spent));
                c.store(true, Ordering::Release);
            }
        })));
        let r = run(&a, &b, &out, &cancel);
        set_probe(None);
        assert_eq!(*hit.borrow(), Some(expected), "{cut:?}");
        if i < 7 {
            assert_eq!(r.unwrap_err().code, "R_CANCELLED");
            assert!(!out.exists());
        } else {
            assert!(r.is_ok());
            exact(&out);
            fs::remove_file(&out).unwrap();
        }
        assert_eq!(
            fs::read_dir(&d.0).unwrap().count(),
            2,
            "actual temp leaked {cut:?}"
        );
    }
    let out = d.p("race.complex");
    let dest = out.clone();
    set_probe(Some(Box::new(move |e, _| {
        if e == OutputEvent::BeforePublish {
            fs::write(&dest, b"sentinel").unwrap();
        }
    })));
    let e = run(&a, &b, &out, &AtomicBool::new(false)).unwrap_err();
    set_probe(None);
    assert_eq!(e.code, "R_NATIVE_OUTPUT_EXISTS");
    assert_eq!(fs::read(&out).unwrap(), b"sentinel");
    assert_eq!(fs::read_dir(&d.0).unwrap().count(), 3);
}
