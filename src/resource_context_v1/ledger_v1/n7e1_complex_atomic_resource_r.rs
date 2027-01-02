//! Genuine atomic two-plane prepare/commit and destruction. Child ledger_v1.rs.
use super::*;
use std::{
    cell::{Cell, RefCell},
    fs::File,
    io::{Seek, SeekFrom},
    path::PathBuf,
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static NEXT: AtomicU64 = AtomicU64::new(0);
const N: u64 = 257;
const B: u64 = 4112;
struct Input(PathBuf);
impl Input {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "nv-n7e1-atomic-r-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut b = b"NVCOMPL1".to_vec();
        b.extend([2, 0, 0, 0, 0, 0, 0, 0]);
        for w in [N, 1].into_iter().chain(0..2 * N) {
            b.extend(w.to_le_bytes())
        }
        std::fs::write(&p, b).unwrap();
        Self(p)
    }
    fn open(&self) -> File {
        let mut f = File::open(&self.0).unwrap();
        f.seek(SeekFrom::Start(32)).unwrap();
        f
    }
}
impl Drop for Input {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| *p.borrow_mut() = None);
        TEST_RESERVE_EXTRA.with(|p| p.set(0));
        let _ = std::fs::remove_file(&self.0);
    }
}
fn ctx() -> (ResourceContextV1, ResourceLimitsV1) {
    let l = ResourceLimitsV1 {
        resident_bytes: B,
        work_credits: 1542,
        payload_bytes: B,
        disk_bytes: 0,
        workers: 1,
    };
    (
        create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(l),
            LedgerSlotsV1 {
                jobs: 1,
                owners: 2,
                pins: 2,
                reservations: 2,
                metadata_bytes: u64::MAX,
            },
            &NO,
        )
        .unwrap(),
        l,
    )
}
fn flags(c: &ResourceContextV1) -> (usize, usize) {
    let s = c.inner.diagnostic().unwrap();
    (
        s.owners
            .iter()
            .filter(|x| x.entry.is_some_and(|v| v.committed))
            .count(),
        s.pins
            .iter()
            .filter(|x| x.entry.is_some_and(|v| v.live))
            .count(),
    )
}
fn provisional(c: &ResourceContextV1) {
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.pending_bytes,
            s.committed_bytes,
            s.live_reservations,
            s.live_owners,
            s.live_pin_slots
        ),
        (B, 0, 2, 2, 2)
    );
    assert_eq!(flags(c), (0, 0));
}
fn clean(c: &ResourceContextV1) {
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.pending_bytes,
            s.committed_bytes,
            s.live_reservations,
            s.live_owners,
            s.live_pin_slots
        ),
        (0, 0, 0, 0, 0)
    );
    assert_eq!(flags(c), (0, 0));
    assert_eq!(s.health, ResourceLedgerHealthV1::Ready);
}
#[test]
fn n7e1_r_actual_every_pair_allocate_prepare_cancellation_and_destructor_order() {
    for plane in 0..2 {
        for phase in 0..5 {
            cut_run(plane, phase)
        }
    }
}
#[inline(never)]
fn cut_run(plane: usize, phase: usize) {
    let input = Input::new();
    let (c, l) = ctx();
    let j = c.open_job(l, &NO).unwrap();
    let cancel = Rc::new(AtomicBool::new(false));
    let t = cancel.clone();
    let hit = Rc::new(Cell::new(false));
    let h = hit.clone();
    let drops = Rc::new(RefCell::new(Vec::new()));
    let dd = drops.clone();
    let cl = c.clone();
    TEST_PROBE.with(|p| {
        *p.borrow_mut() = Some(Box::new(move |p| {
            let selected = match p {
                TestPoint::NativeComplexFileBeforeNative { plane: r, .. } => {
                    r == plane && phase == 0
                }
                TestPoint::NativeComplexFileAfterNative {
                    plane: r,
                    requested_elements,
                    requested_bytes,
                    actual_capacity_elements,
                    actual_capacity_bytes,
                    ..
                } => {
                    assert_eq!(
                        (
                            requested_elements,
                            requested_bytes,
                            actual_capacity_elements,
                            actual_capacity_bytes
                        ),
                        (257, 2056, 257, 2056)
                    );
                    r == plane && phase == 1
                }
                TestPoint::NativeComplexFileAfterMaterialized { plane: r } => {
                    r == plane && phase == 2
                }
                TestPoint::NativeComplexFileBeforePrepare { plane: r } => r == plane && phase == 3,
                TestPoint::NativeComplexFileAfterPrepare { plane: r } => r == plane && phase == 4,
                TestPoint::NativeComplexFileAfterVecDrop { plane: r, prepared } => {
                    provisional(&cl);
                    dd.borrow_mut().push((r, prepared));
                    false
                }
                TestPoint::NativeComplexFileBeforeCommit {} => {
                    provisional(&cl);
                    false
                }
                TestPoint::NativeComplexFileAfterCommit {} => {
                    panic!("cancelled pair must not commit")
                }
                _ => false,
            };
            if selected {
                provisional(&cl);
                let s = cl.snapshot().unwrap();
                assert_eq!(
                    (s.work_spent, s.payload_spent),
                    if phase < 3 { (0, 0) } else { (1542, 4112) }
                );
                h.set(true);
                t.store(true, Ordering::Release);
            }
        }))
    });
    let mut f = input.open();
    let e = j
        .import_c64_file_with_header(&mut f, N, 32, &cancel)
        .err()
        .unwrap();
    TEST_PROBE.with(|p| *p.borrow_mut() = None);
    assert!(hit.get(), "{plane}/{phase}");
    assert!(matches!(e,FileF64Error::Ledger(e)if e.code==C::Cancelled));
    let s = c.snapshot().unwrap();
    assert_eq!(
        (s.work_spent, s.payload_spent),
        if phase < 3 { (0, 0) } else { (1542, 4112) }
    );
    assert!(drops.borrow().iter().any(|(r, _)| *r == plane));
    if plane == 1 {
        assert!(drops.borrow().iter().any(|(r, _)| *r == 0));
    }
    if phase == 4 {
        assert!(drops.borrow().contains(&(plane, true)));
    }
    if plane == 1 && phase >= 3 {
        assert!(drops.borrow().contains(&(0, true)));
    }
    clean(&c);
    drop(j);
}
#[test]
fn n7e1_r_actual_before_after_atomic_commit_irrevocable_pair() {
    for before in [true, false] {
        let input = Input::new();
        let (c, l) = ctx();
        let j = c.open_job(l, &NO).unwrap();
        let cancel = Rc::new(AtomicBool::new(false));
        let t = cancel.clone();
        let hit = Rc::new(Cell::new(false));
        let h = hit.clone();
        let cl = c.clone();
        TEST_PROBE.with(|p| {
            *p.borrow_mut() = Some(Box::new(move |p| match p {
                TestPoint::NativeComplexFileBeforeCommit {} => {
                    provisional(&cl);
                    if before {
                        h.set(true);
                        t.store(true, Ordering::Release);
                    }
                }
                TestPoint::NativeComplexFileAfterCommit {} => {
                    assert!(!before);
                    let s = cl.snapshot().unwrap();
                    assert_eq!(
                        (
                            s.pending_bytes,
                            s.committed_bytes,
                            s.live_reservations,
                            s.live_owners,
                            s.live_pin_slots
                        ),
                        (0, B, 0, 2, 2)
                    );
                    assert_eq!(flags(&cl), (2, 2));
                    h.set(true);
                    t.store(true, Ordering::Release);
                }
                TestPoint::NativeComplexFileAfterVecDrop { prepared, .. } => {
                    assert!(before && prepared);
                    provisional(&cl);
                }
                _ => {}
            }))
        });
        let mut f = input.open();
        let r = j.import_c64_file_with_header(&mut f, N, 32, &cancel);
        TEST_PROBE.with(|p| *p.borrow_mut() = None);
        assert!(hit.get());
        if before {
            assert!(matches!(r.err().unwrap(),FileF64Error::Ledger(e)if e.code==C::Cancelled));
        } else {
            let p = r.unwrap();
            assert_ne!(p[0].owner_id(), p[1].owner_id());
            assert_eq!(
                (
                    p[0].as_slice()[256].to_bits(),
                    p[1].as_slice()[256].to_bits()
                ),
                (256, 513)
            );
            drop(p);
        }
        let s = c.snapshot().unwrap();
        assert_eq!((s.work_spent, s.payload_spent), (1542, 4112));
        clean(&c);
        drop(j);
    }
}
#[test]
fn n7e1_r_actual_second_allocation_failure_and_capacity_overrun_cleanup() {
    for overflow in [false, true] {
        let input = Input::new();
        let (c, l) = ctx();
        let j = c.open_job(l, &NO).unwrap();
        let h = Rc::new(Cell::new(false));
        let hit = h.clone();
        let drops = Rc::new(RefCell::new(Vec::new()));
        let dd = drops.clone();
        let cl = c.clone();
        TEST_PROBE.with(|p| {
            *p.borrow_mut() = Some(Box::new(move |p| match p {
                TestPoint::NativeComplexFileBeforeNative { plane: 1, .. } => {
                    hit.set(true);
                    TEST_RESERVE_EXTRA.with(|x| x.set(if overflow { usize::MAX / 8 } else { 1 }));
                }
                TestPoint::NativeComplexFileAfterNative {
                    plane: 1,
                    actual_capacity_bytes,
                    ..
                } => {
                    assert!(!overflow);
                    assert_eq!(actual_capacity_bytes, 2064);
                }
                TestPoint::NativeComplexFileAfterVecDrop { plane, prepared } => {
                    provisional(&cl);
                    assert!(!prepared);
                    dd.borrow_mut().push(plane);
                }
                _ => {}
            }))
        });
        let mut f = input.open();
        let e = j
            .import_c64_file_with_header(&mut f, N, 32, &NO)
            .err()
            .unwrap();
        TEST_PROBE.with(|p| *p.borrow_mut() = None);
        TEST_RESERVE_EXTRA.with(|p| p.set(0));
        assert!(h.get());
        assert!(
            matches!(e,FileF64Error::Ledger(e)if e.code==if overflow{C::Alloc}else{C::ResidentLimit})
        );
        let s = c.snapshot().unwrap();
        assert_eq!(
            (
                s.work_spent,
                s.payload_spent,
                s.allocator_attempts,
                s.allocator_returns,
                s.accepted_allocations
            ),
            (0, 0, 2, if overflow { 1 } else { 2 }, 1)
        );
        assert_eq!(*drops.borrow(), vec![0, 1]);
        clean(&c);
        drop(j);
    }
}
