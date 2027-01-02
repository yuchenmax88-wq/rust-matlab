//! Genuine primary context capture and cancellation after actual wide scratch copy.
//! Child ledger_v1.rs under feature.
#![cfg(feature = "runtime-scalable-value-experimental")]
use super::*;
use crate::{
    matrix::qr_v1::{QrPhaseV1, QrStageV1},
    runtime_experimental::calc_native_inputs_json,
};
use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static SEQ: AtomicU64 = AtomicU64::new(0);
thread_local! {static CAPTURE:RefCell<Option<ResourceContextV1>>=const{RefCell::new(None)};}
fn capture(c: &ResourceContextV1) {
    CAPTURE.with(|p| *p.borrow_mut() = Some(c.clone()));
}
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n7d4b-primary-r-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn p(&self, n: &str) -> PathBuf {
        self.0.join(n)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn file(p: &Path, m: u64, n: u64, v: &[f64]) {
    let mut b = b"NVDENSE1".to_vec();
    for w in [m, n].into_iter().chain(v.iter().map(|x| x.to_bits())) {
        b.extend(w.to_le_bytes());
    }
    std::fs::write(p, b).unwrap();
}
fn start() {
    CAPTURE.with(|p| assert!(p.borrow().is_none()));
    TEST_NATIVE_DENSE_QR_CALC_CONTEXT_PROBE.with(|p| *p.borrow_mut() = Some(capture));
}
fn finish() -> ResourceContextSnapshotV1 {
    TEST_NATIVE_DENSE_QR_CALC_CONTEXT_PROBE.with(|p| *p.borrow_mut() = None);
    let c = CAPTURE
        .with(|p| p.borrow_mut().take())
        .expect("actual primary ledger");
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
    assert_eq!(s.health, ResourceLedgerHealthV1::Ready);
    s
}
fn l() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 32768,
        work_credits: 200000,
        payload_bytes: 32768,
        disk_bytes: 32768,
        workers: 1,
    }
}
#[test]
fn n7d4b_r_actual_primary_wide_cap_failure_no_secondary_pay() {
    let d = Dir::new();
    let a = d.p("source.dense");
    let b = d.p("rhs.dense");
    let out = d.p("never-created.dense");
    file(&a, 2, 3, &[4., 0., 4., 0., 0., 2.]);
    file(&b, 2, 2, &[4., 2., 8., -2.]);
    start();
    let e = calc_native_inputs_json(
        "F=dense_qr_ranked(A); C=qr_cod_factor(A,F,1); P=qr_cod_solve(A,F,C,B); X=qr_solution(P);",
        Some("X"),
        &[("A", a.as_path()), ("B", b.as_path())],
        Some(&out),
        l(),
        &NO,
    )
    .unwrap_err();
    assert_eq!(e.code, "R_NATIVE_DENSE_QR_COD");
    let s = finish();
    assert_eq!((s.work_spent, s.allocator_attempts), (2906, 5));
    assert!(!out.exists());
}
#[test]
fn n7d4b_r_actual_primary_wide_copy_scatter_and_atomic_cancel_cleanup() {
    for cut in 0..3 {
        cut_run(cut);
    }
}
#[inline(never)]
fn cut_run(cut: u32) {
    let d = Dir::new();
    let a = d.p("source.dense");
    let b = d.p("rhs.dense");
    let out = d.p("never-created.dense");
    let mut words = vec![0.; 518];
    words[0] = 4.;
    words[2] = 4.;
    words[517] = 2.;
    file(&a, 2, 259, &words);
    file(&b, 2, 1, &[4., 2.]);
    start();
    let hit = Rc::new(Cell::new(false));
    let h = hit.clone();
    let cancel = Rc::new(AtomicBool::new(false));
    let cc = cancel.clone();
    let scratch = Rc::new(Cell::new(0));
    let t = scratch.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |p| {
            let selected = match p {
                TestPoint::NativeDenseQrAfterNative {
                    role: NativeDenseQrRoleV1::Scratch,
                    actual_capacity_bytes,
                    ..
                } => {
                    t.set(actual_capacity_bytes);
                    false
                }
                TestPoint::NativeDenseQrPoll {
                    stage: QrStageV1::Solve,
                    phase,
                    coords,
                    ..
                } if coords.row == Some(256)
                    && ((cut == 0 && phase == QrPhaseV1::CodCopyChunk)
                        || (cut == 1 && phase == QrPhaseV1::CodScatterChunk)) =>
                {
                    true
                }
                TestPoint::NativeDenseQrBeforeCommit {
                    stage: QrStageV1::Solve,
                    counts,
                    ..
                } if cut == 2 => {
                    assert_eq!((counts.output_adoptions, counts.residual_adoptions), (1, 1));
                    true
                }
                _ => false,
            };
            if selected {
                h.set(true);
                cc.store(true, Ordering::Release);
            }
        }))
    });
    let e = calc_native_inputs_json(
        "F=dense_qr_ranked(A); C=qr_cod_factor(A,F); P=qr_cod_solve(A,F,C,B); X=qr_solution(P);",
        Some("X"),
        &[("A", a.as_path()), ("B", b.as_path())],
        Some(&out),
        l(),
        &cancel,
    )
    .unwrap_err();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert!(hit.get());
    assert_eq!(scratch.get(), 2072);
    assert_eq!(e.code, "R_NATIVE_DENSE_QR_COD");
    let j = e.json();
    assert!(
        j.contains("\"cod_factor_calls\":1")
            && j.contains("\"cod_solve_calls\":0")
            && j.contains("\"reserved_work\":25284")
    );
    assert!(j.contains(if cut == 0 {
        "\"copy_words\":256"
    } else {
        "\"copy_words\":259"
    }));
    assert!(j.contains(match cut {
        0 => "\"cod_scatter_words\":0",
        1 => "\"cod_scatter_words\":256",
        _ => "\"cod_scatter_words\":259",
    }));
    let s = finish();
    assert_eq!((s.work_spent, s.allocator_attempts), (145693, 11));
    assert!(!out.exists());
}
