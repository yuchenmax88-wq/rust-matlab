//! Genuine direct group admission/paid file prefix. Child ledger_v1.rs.
use super::*;
use std::{
    cell::Cell,
    fs::File,
    io::{Seek, SeekFrom},
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static SEQ: AtomicU64 = AtomicU64::new(0);
const H: u64 = 32;
const N: u64 = 257;
const BYTES: u64 = 4112;
const WORK: u128 = 1542;
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "nv-n7e1-direct-r-{}-{}",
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
fn create(p: &Path, bad: Option<u64>, trunc: Option<usize>, extra: bool) -> File {
    let mut b = b"NVCOMPL1".to_vec();
    b.extend([2, 0, 0, 0, 0, 0, 0, 0]);
    for x in [N, 1].into_iter().chain((0..2 * N).map(|i| {
        if Some(i) == bad {
            0x7ff0_0000_0000_0000
        } else {
            i
        }
    })) {
        b.extend(x.to_le_bytes());
    }
    if let Some(t) = trunc {
        b.truncate(t)
    }
    if extra {
        b.push(0x42)
    }
    std::fs::write(p, b).unwrap();
    let mut f = File::open(p).unwrap();
    f.seek(SeekFrom::Start(H)).unwrap();
    f
}
fn context(
    res: u64,
    work: u128,
    payload: u64,
    owners: u32,
    pins: u32,
    reservations: u32,
) -> (ResourceContextV1, ResourceLimitsV1) {
    let l = ResourceLimitsV1 {
        resident_bytes: res,
        work_credits: work,
        payload_bytes: payload,
        disk_bytes: 0,
        workers: 1,
    };
    (
        create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(l),
            LedgerSlotsV1 {
                jobs: 1,
                owners,
                pins,
                reservations,
                metadata_bytes: u64::MAX,
            },
            &NO,
        )
        .unwrap(),
        l,
    )
}
fn clean(c: &ResourceContextV1) {
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations
        ),
        (0, 0, 0, 0, 0)
    );
    assert_eq!(s.health, ResourceLedgerHealthV1::Ready);
}
#[test]
fn n7e1_r_actual_direct_complex_admission_whole_group_one_short() {
    let d = Dir::new();
    let p = d.p("input.complex");
    for (r, w, pay, o, pi, re, code, dim) in [
        (
            BYTES - 1,
            WORK,
            BYTES,
            2,
            2,
            2,
            C::ResidentLimit,
            D::ResidentBytes,
        ),
        (
            BYTES,
            WORK - 1,
            BYTES,
            2,
            2,
            2,
            C::WorkLimit,
            D::WorkCredits,
        ),
        (
            BYTES,
            WORK,
            BYTES - 1,
            2,
            2,
            2,
            C::PayloadLimit,
            D::PayloadBytes,
        ),
        (BYTES, WORK, BYTES, 1, 2, 2, C::MetadataLimit, D::OwnerSlots),
        (BYTES, WORK, BYTES, 2, 1, 2, C::MetadataLimit, D::PinSlots),
        (
            BYTES,
            WORK,
            BYTES,
            2,
            2,
            1,
            C::MetadataLimit,
            D::ReservationSlots,
        ),
    ] {
        let (c, l) = context(r, w, pay, o, pi, re);
        let j = c.open_job(l, &NO).unwrap();
        let mut f = create(&p, None, None, false);
        let e = j
            .import_c64_file_with_header(&mut f, N, H, &NO)
            .err()
            .unwrap();
        assert!(
            matches!(e,FileF64Error::Ledger(e)if(e.code,e.dimension)==(code,Some(dim))),
            "{e:?}"
        );
        assert_eq!(f.stream_position().unwrap(), H);
        let s = c.snapshot().unwrap();
        assert_eq!(
            (
                s.work_spent,
                s.payload_spent,
                s.allocator_attempts,
                s.accepted_allocations
            ),
            (0, 0, 0, 0)
        );
        clean(&c);
        drop(j);
    }
}
#[test]
fn n7e1_r_actual_direct_complex_finite_pair_and_late_failure_prefix() {
    let d = Dir::new();
    let p = d.p("input.complex");
    for (bad, trunc, extra, expected, wp) in [
        (
            Some(257),
            None,
            false,
            FileF64Error::Nonfinite {
                index: 257,
                bits: 0x7ff0_0000_0000_0000,
            },
            (1539, 4104),
        ),
        (
            Some(513),
            None,
            false,
            FileF64Error::Nonfinite {
                index: 513,
                bits: 0x7ff0_0000_0000_0000,
            },
            (1542, 4112),
        ),
        (
            None,
            Some(4139),
            false,
            FileF64Error::Format(4139),
            (1542, 4112),
        ),
        (None, None, true, FileF64Error::Format(4144), (1542, 4112)),
    ] {
        let (c, l) = context(BYTES, WORK, BYTES, 2, 2, 2);
        let j = c.open_job(l, &NO).unwrap();
        let mut f = create(&p, bad, trunc, extra);
        let e = j
            .import_c64_file_with_header(&mut f, N, H, &NO)
            .err()
            .unwrap();
        assert_eq!(e, expected);
        let s = c.snapshot().unwrap();
        assert_eq!((s.work_spent, s.payload_spent), wp);
        assert_eq!((s.allocator_attempts, s.accepted_allocations), (2, 2));
        clean(&c);
        drop(j);
    }
    let (c, l) = context(BYTES, WORK, BYTES, 2, 2, 2);
    let j = c.open_job(l, &NO).unwrap();
    let mut f = create(&p, None, None, false);
    let pair = j.import_c64_file_with_header(&mut f, N, H, &NO).unwrap();
    assert_ne!(pair[0].owner_id(), pair[1].owner_id());
    assert_eq!((pair[0].len(), pair[1].len()), (N, N));
    for (plane, actual) in pair.iter().enumerate() {
        assert_eq!(
            actual
                .as_slice()
                .iter()
                .map(|x| x.to_bits())
                .collect::<Vec<_>>(),
            (plane as u64 * N..(plane as u64 + 1) * N).collect::<Vec<_>>()
        );
    }
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations,
            s.work_spent,
            s.payload_spent,
            s.allocator_attempts,
            s.accepted_allocations
        ),
        (4112, 0, 2, 2, 0, 1542, 4112, 2, 2)
    );
    drop(pair);
    clean(&c);
    drop(j);
}
#[test]
fn n7e1_r_actual_direct_paid_shared_decoder_cancel_prefix() {
    let d = Dir::new();
    let p = d.p("input.complex");
    for (offset, wp) in [
        (32, (768, 2048)),
        (2080, (771, 2056)),
        (2088, (1539, 4104)),
        (4136, (1542, 4112)),
        (4144, (1542, 4112)),
    ] {
        let (c, l) = context(BYTES, WORK, BYTES, 2, 2, 2);
        let j = c.open_job(l, &NO).unwrap();
        let mut f = create(&p, None, None, false);
        let cancel = Rc::new(AtomicBool::new(false));
        let t = cancel.clone();
        let hit = Rc::new(Cell::new(false));
        let h = hit.clone();
        let cl = c.clone();
        TEST_PROBE.with(|p| {
            *p.borrow_mut() = Some(Box::new(move |p| {
                let actual = match p {
                    TestPoint::NativePhysicsBeforeFileRead { offset: at, .. }
                    | TestPoint::NativePhysicsBeforeFileEof { offset: at } => at == offset,
                    _ => false,
                };
                if actual {
                    let s = cl.snapshot().unwrap();
                    assert_eq!((s.work_spent, s.payload_spent), wp);
                    assert_eq!(
                        (
                            s.pending_bytes,
                            s.committed_bytes,
                            s.live_owners,
                            s.live_pin_slots
                        ),
                        (4112, 0, 2, 2)
                    );
                    let state = cl.inner.diagnostic().unwrap();
                    assert_eq!(
                        state
                            .owners
                            .iter()
                            .filter(|x| x.entry.is_some_and(|v| v.committed))
                            .count(),
                        0
                    );
                    assert_eq!(
                        state
                            .pins
                            .iter()
                            .filter(|x| x.entry.is_some_and(|v| v.live))
                            .count(),
                        0
                    );
                    drop(state);
                    h.set(true);
                    t.store(true, Ordering::Release);
                }
            }))
        });
        let e = j
            .import_c64_file_with_header(&mut f, N, H, &cancel)
            .err()
            .unwrap();
        TEST_PROBE.with(|p| *p.borrow_mut() = None);
        assert!(hit.get());
        assert!(matches!(e,FileF64Error::Ledger(e)if e.code==C::Cancelled));
        let s = c.snapshot().unwrap();
        assert_eq!((s.work_spent, s.payload_spent), wp);
        clean(&c);
        drop(j);
    }
}
