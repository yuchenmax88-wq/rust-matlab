//! Actual private resource observer. Integrate as ledger_v1 child under cfg(test).
use super::*;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
const X: u64 = u64::MAX;
fn live(c: &ResourceContextV1) -> (u64, u64, u32, u32, u32) {
    let s = c.snapshot().unwrap();
    (
        s.committed_bytes,
        s.pending_bytes,
        s.live_owners,
        s.live_pin_slots,
        s.live_reservations,
    )
}
#[test]
fn n5a1_r_source_paid_g_read_and_actual_cancellation() {
    for lane in 0..3 {
        let no = AtomicBool::new(false);
        let flag = Arc::new(AtomicBool::new(false));
        let l = ResourceLimitsV1 {
            resident_bytes: 2 << 20,
            work_credits: 1_000_000,
            payload_bytes: 1 << 20,
            disk_bytes: 0,
            workers: 1,
        };
        let c = create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(l),
            LedgerSlotsV1 {
                jobs: 1,
                owners: 64,
                pins: 64,
                reservations: 32,
                metadata_bytes: 1_000_000,
            },
            &no,
        )
        .unwrap();
        let j = c.open_job(l, &no).unwrap();
        let raw = j
            .import_u64(&[1, 0, 1, X, X, 10, 0, 1, X, X], &no)
            .unwrap()
            .0;
        let p = j.import_f64(&[2., 1.], &no).unwrap().0;
        let before = j.snapshot().unwrap().work_spent;
        let b = live(&c);
        let reads = Rc::new(Cell::new(0u64));
        let seen = reads.clone();
        let sig = flag.clone();
        TEST_PROBE.with(|q| {
            assert!(q.borrow().is_none());
            *q.borrow_mut() = Some(Box::new(move |point| match point {
                TestPoint::MnaStructureBeforeAction {
                    phase: NativeMnaPhaseV1::SourceBind,
                    stage: NativeMnaStageV1::Validate,
                    index: Some(1),
                    cost: 16,
                    authorized: 16,
                    ..
                } if lane == 0 => sig.store(true, Ordering::SeqCst),
                TestPoint::MnaSourceParameterRead {
                    record: 1,
                    ordinal: 0,
                    offset: 1,
                    raw_word,
                } => {
                    assert_eq!(raw_word, 1f64.to_bits());
                    seen.set(seen.get() + 1);
                    if lane == 1 {
                        sig.store(true, Ordering::SeqCst);
                    }
                }
                _ => {}
            }));
        });
        let result = j.bind_native_mna_source_v2(1, &raw, &p, &flag);
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        if lane == 2 {
            let a = result.unwrap();
            assert_eq!(reads.get(), 1);
            assert_eq!(a.receipt().work.authorized, 32);
            assert_eq!(
                a.receipt().descriptor.source_owner_ids,
                [raw.owner_id(), p.owner_id()]
            );
        } else {
            let e = match result {
                Ok(_) => panic!("cancelled source published"),
                Err(e) => e,
            };
            let NativeMnaErrorV1::Ledger {
                phase,
                stage,
                index,
                error,
                work,
            } = e
            else {
                panic!("wrong refusal")
            };
            assert_eq!(phase, NativeMnaPhaseV1::SourceBind);
            assert_eq!(error.code, ResourceLedgerCodeV1::Cancelled);
            assert_eq!(
                (stage, index, work.authorized, reads.get()),
                if lane == 0 {
                    (NativeMnaStageV1::Validate, Some(1), 16, 0)
                } else {
                    (NativeMnaStageV1::Seal, None, 32, 1)
                }
            );
            assert_eq!(work.prepaid, 32);
        }
        assert_eq!(j.snapshot().unwrap().work_spent - before, 32);
        assert_eq!(live(&c), b);
        drop(raw);
        drop(p);
        assert_eq!(live(&c), (0, 0, 0, 0, 0));
    }
}
