//! Genuine empty complex two final owners and EOF sentinel. Child ledger_v1.rs.
use super::*;
use std::{
    fs::File,
    io::{Seek, SeekFrom},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
#[test]
fn n7e1_r_actual_empty_pair_slots_and_eof() {
    let no = AtomicBool::new(false);
    for trailing in [false, true] {
        let p = std::env::temp_dir().join(format!(
            "nv-n7e1-empty-r-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut bytes = b"NVCOMPL1".to_vec();
        bytes.extend([2, 0, 0, 0, 0, 0, 0, 0]);
        bytes.extend(0u64.to_le_bytes());
        bytes.extend(17u64.to_le_bytes());
        if trailing {
            bytes.push(1)
        }
        std::fs::write(&p, bytes).unwrap();
        let lim = ResourceLimitsV1 {
            resident_bytes: 8,
            work_credits: 100,
            payload_bytes: 8,
            disk_bytes: 0,
            workers: 1,
        };
        let c = create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(lim),
            LedgerSlotsV1 {
                jobs: 1,
                owners: 2,
                pins: 2,
                reservations: 2,
                metadata_bytes: u64::MAX,
            },
            &no,
        )
        .unwrap();
        let j = c.open_job(lim, &no).unwrap();
        let mut file = File::open(&p).unwrap();
        file.seek(SeekFrom::Start(32)).unwrap();
        let r = j.import_c64_file_with_header(&mut file, 0, 32, &no);
        if trailing {
            assert_eq!(r.err().unwrap(), FileF64Error::Format(32));
        } else {
            let pair = r.unwrap();
            assert_ne!(pair[0].owner_id(), pair[1].owner_id());
            assert!(pair[0].is_empty() && pair[1].is_empty());
            assert_eq!((pair[0].capacity_bytes(), pair[1].capacity_bytes()), (0, 0));
            let s = c.snapshot().unwrap();
            assert_eq!(
                (
                    s.committed_bytes,
                    s.pending_bytes,
                    s.live_owners,
                    s.live_pin_slots,
                    s.live_reservations
                ),
                (0, 0, 2, 2, 0)
            );
            drop(pair);
        }
        let s = c.snapshot().unwrap();
        assert_eq!(
            (
                s.work_spent,
                s.payload_spent,
                s.committed_bytes,
                s.pending_bytes,
                s.live_owners,
                s.live_pin_slots,
                s.live_reservations
            ),
            (0, 0, 0, 0, 0, 0, 0)
        );
        assert_eq!(s.health, ResourceLedgerHealthV1::Ready);
        drop(file);
        drop(j);
        std::fs::remove_file(&p).unwrap();
    }
}
