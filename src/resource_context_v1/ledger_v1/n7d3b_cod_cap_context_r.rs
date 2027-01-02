//! Direct rank cap authority and real primary cancellation with captured ledger.
//! Child ledger_v1.rs.
use super::*;
use crate::matrix::qr_v1::{QrPhaseV1, QrStageV1};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
const A: [f64; 12] = [0., 4., 0., 0., 0., 0., 2., 0., 0., 4., 0., 0.];
const B: [f64; 8] = [3., 4., 2., 0., -4., 8., -2., 0.];
fn clean(a: ResourceContextSnapshotV1, b: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            a.work_spent,
            a.allocator_attempts,
            a.committed_bytes,
            a.pending_bytes,
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations,
            a.health
        ),
        (
            b.work_spent,
            b.allocator_attempts,
            b.committed_bytes,
            b.pending_bytes,
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.health
        )
    );
}
#[test]
fn n7d3b_r_actual_cap_binding_priority_and_no_numeric_pay() {
    use NativeDenseQrSourceCodeV1 as C;
    let l = ResourceLimitsV1 {
        resident_bytes: 32768,
        work_credits: 100000,
        payload_bytes: 32768,
        disk_bytes: 0,
        workers: 1,
    };
    let ctx = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 12,
            pins: 11,
            reservations: 3,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let z = j.import_f64(&A, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    assert_eq!(f.descriptor().rank.numerical_rank, 2);
    for (a, cap, code, need, allowed) in [
        (&a, 0, C::RankCapacity, Some(2), Some(0)),
        (&a, 1, C::RankCapacity, Some(2), Some(1)),
        (&a, 4, C::RankCapacity, Some(4), Some(3)),
        (&z, 0, C::WrongSource, None, None),
    ] {
        let before = ctx.snapshot().unwrap();
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(|p| {
                assert!(!matches!(
                    p,
                    TestPoint::NativeDenseQrBeforeNative { .. }
                        | TestPoint::NativeDenseQrPoll {
                            phase: QrPhaseV1::ScanChunk,
                            ..
                        }
                        | TestPoint::NativeDenseQrPoll {
                            phase: QrPhaseV1::SourceHeader,
                            ..
                        }
                ))
            }))
        });
        let e = j
            .factor_native_dense_qr_cod_with_rank_cap_v1(a, &f, cap, &NO)
            .err()
            .unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert_eq!(e.stage, NativeDenseQrCodStageV1::Factor);
        assert_eq!(e.common.reserved_work, 0);
        assert_eq!(e.common.actual_capacity_bytes, [None; 3]);
        assert_eq!(e.common.requested_bytes, [0; 3]);
        assert!(e.cod_counts.is_none());
        assert_eq!(e.view_counts.unwrap_or_default(), Default::default());
        assert!(
            matches!(e.common.cause,NativeDenseQrCauseV1::Source{code:c,need:n,cap:k}if (c,n,k)==(code,need,allowed))
        );
        clean(before, ctx.snapshot().unwrap());
    }
    let before = ctx.snapshot().unwrap();
    let (c, r) = j
        .factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 2, &NO)
        .unwrap();
    let after = ctx.snapshot().unwrap();
    assert_eq!(
        (
            after.work_spent - before.work_spent,
            after.allocator_attempts - before.allocator_attempts,
            after.committed_bytes - before.committed_bytes
        ),
        (2800, 3, 80)
    );
    assert_eq!(r.reserved_work, 2800);
    assert_eq!(r.descriptor, c.descriptor());
}
#[cfg(feature = "runtime-scalable-value-experimental")]
mod primary {
    use super::*;
    use crate::runtime_experimental::calc_native_inputs_json;
    use std::{
        path::{Path, PathBuf},
        sync::atomic::AtomicU64,
    };
    thread_local! {static CAPTURE:RefCell<Option<ResourceContextV1>>=const{RefCell::new(None)};}
    fn capture(c: &ResourceContextV1) {
        CAPTURE.with(|p| *p.borrow_mut() = Some(c.clone()));
    }
    static SEQ: AtomicU64 = AtomicU64::new(0);
    struct Dir(PathBuf);
    impl Dir {
        fn new() -> Self {
            let p = std::env::temp_dir().join(format!(
                "ruat-n7d3b-primary-r-{}-{}",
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
    fn limits() -> ResourceLimitsV1 {
        ResourceLimitsV1 {
            resident_bytes: 32768,
            work_credits: 200000,
            payload_bytes: 32768,
            disk_bytes: 32768,
            workers: 1,
        }
    }
    #[test]
    fn n7d3b_r_actual_primary_rank_cap_cleanup_prefix() {
        let d = Dir::new();
        let a = d.p("source.dense");
        let b = d.p("rhs.dense");
        let out = d.p("never-created.dense");
        file(&a, 4, 3, &A);
        file(&b, 4, 2, &B);
        start();
        let hit = Rc::new(Cell::new(0));
        let h = hit.clone();
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |p| {
                if let TestPoint::NativeDenseQrBeforeNative { .. } = p {
                    h.set(h.get() + 1)
                }
            }))
        });
        let e=calc_native_inputs_json("F=dense_qr_ranked(A); C=qr_cod_factor(A,F,1); P=qr_cod_solve(A,F,C,B); X=qr_solution(P);",Some("X"),&[("A",a.as_path()),("B",b.as_path())],Some(&out),limits(),&NO).unwrap_err();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert_eq!(e.code, "R_NATIVE_DENSE_QR_COD");
        assert!(e.json().contains("\"code\":\"rank_capacity\""));
        assert_eq!(hit.get(), 3);
        let s = finish();
        assert_eq!(s.work_spent, 3536);
        assert_eq!(s.allocator_attempts, 5);
        assert!(!out.exists());
    }
    #[test]
    fn n7d3b_r_actual_primary_cod_cancel_no_output_no_leaks() {
        for cut in [
            QrPhaseV1::CodGatherChunk,
            QrPhaseV1::CodReverseDotChunk,
            QrPhaseV1::BeforeAdoptResidual,
            QrPhaseV1::Commit,
        ] {
            cancel_cut(cut);
        }
    }
    #[inline(never)]
    fn cancel_cut(cut: QrPhaseV1) {
        let d = Dir::new();
        let a = d.p("source.dense");
        let b = d.p("rhs.dense");
        let out = d.p("never-created.dense");
        file(&a, 4, 3, &A);
        file(&b, 4, 2, &B);
        start();
        let hit = Rc::new(Cell::new(false));
        let h = hit.clone();
        let c = Rc::new(AtomicBool::new(false));
        let cc = c.clone();
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |p| {
                if let TestPoint::NativeDenseQrPoll {
                    stage: QrStageV1::Solve,
                    phase,
                    ..
                } = p
                    && phase == cut
                {
                    h.set(true);
                    cc.store(true, Ordering::Release);
                }
            }))
        });
        let e=calc_native_inputs_json("F=dense_qr_ranked(A); C=qr_cod_factor(A,F,2); P=qr_cod_solve(A,F,C,B); X=qr_solution(P);",Some("X"),&[("A",a.as_path()),("B",b.as_path())],Some(&out),limits(),&c).unwrap_err();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert!(hit.get());
        assert_eq!(e.code, "R_NATIVE_DENSE_QR_COD");
        let j = e.json();
        assert!(
            j.contains("\"operation\":\"cod_solve\"")
                && j.contains("\"cod_stage\":\"solve\"")
                && j.contains("\"qr_factor_calls\":1")
                && j.contains("\"cod_factor_calls\":1")
                && j.contains("\"cod_solve_calls\":0")
                && j.contains("\"reserved_work\":2325")
        );
        let s = finish();
        assert_eq!(s.work_spent, 8661);
        assert_eq!(s.allocator_attempts, 11);
        assert!(!out.exists());
    }
}
