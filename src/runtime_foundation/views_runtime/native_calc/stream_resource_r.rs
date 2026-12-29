use super::*;
use crate::resource_context_v1::ledger_v1::create_resource_context_v1;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
static RSEQ: AtomicU64 = AtomicU64::new(0);
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "nv-stream-r-{}-{}",
            std::process::id(),
            RSEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn out(&self) -> PathBuf {
        self.0.join("answer.bin")
    }
    fn entries(&self) -> Vec<PathBuf> {
        fs::read_dir(&self.0)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect()
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        set_probe(None);
    }
}
fn probe(f: impl FnMut(OutputEvent, &JobBudgetV1) + 'static) -> Guard {
    set_probe(Some(Box::new(f)));
    Guard
}
fn z() -> AtomicBool {
    AtomicBool::new(false)
}
fn limits(work: u128, payload: u64, disk: u64) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 100000,
        work_credits: work,
        payload_bytes: payload,
        disk_bytes: disk,
        workers: 1,
    }
}
fn context(work: u128, payload: u64, disk: u64) -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits(work, payload, disk)),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 8,
            reservations: 8,
            pins: 8,
            metadata_bytes: u64::MAX,
        },
        &z(),
    )
    .unwrap()
}
fn values(n: usize) -> Vec<f64> {
    const B: [u64; 6] = [
        0x3ff0000000000000,
        0x8000000000000000,
        1,
        0xbff4000000000000,
        0x7fefffffffffffff,
        0,
    ];
    (0..n).map(|i| f64::from_bits(B[i % 6])).collect()
}
fn value(job: &JobBudgetV1, rows: u64, cols: u64) -> Value {
    let words = values((rows * cols) as usize);
    let p = job.import_f64(&words, &z()).unwrap().0;
    NativeDenseHandleV1::from_pinned([rows, cols], &p)
        .unwrap()
        .into_value()
}
fn bytes(rows: u64, cols: u64) -> Vec<u8> {
    let mut x = b"NVDENSE1".to_vec();
    x.extend(rows.to_le_bytes());
    x.extend(cols.to_le_bytes());
    for v in values((rows * cols) as usize) {
        x.extend(v.to_bits().to_le_bytes());
    }
    x
}
fn execute(
    v: &Value,
    d: &Dir,
    c: &ResourceContextV1,
    j: &JobBudgetV1,
    rows: u64,
    cols: u64,
    flag: &AtomicBool,
) -> O<String> {
    complete(
        v,
        "Out",
        &d.out(),
        24 + 8 * rows * cols,
        NativeOutputFormatV1::NvDense1,
        "native-dense-v1",
        c,
        j,
        [0; 32],
        NativeOperationQuote::default(),
        None,
        0,
        1,
        0,
        flag,
        GemmExecutionProfileV2::OrdinaryF64V1,
        0,
    )
}
#[test]
fn stream_resource_public_actual_files_hash_lease_and_prefix() {
    for (rows, cols, sha) in [
        (
            1,
            1,
            "166c8677302fcc1b71fed1ec4cdbf81d11bab8af069a7676c137c85d2ee8212f",
        ),
        (
            3,
            2,
            "9d9b0d88ec4bcbc8b5e65835fe6e47b2309e6aec69844cff3a3d94dd63134c2e",
        ),
        (
            513,
            1,
            "a3638b130aa110141034ddc07c6e809f49396a58487ccf1c85082c1901716f39",
        ),
        (
            257,
            2,
            "026c10006ed6ed1dd08437c24dc56a82d6f2b0689391ddbb41aa92669a540ef7",
        ),
    ] {
        let n = rows * cols;
        let expected = bytes(rows, cols);
        let cap = expected.len() as u64;
        let c = context(100000, 100000, cap);
        let j = c.open_job(limits(100000, 100000, cap), &z()).unwrap();
        let v = value(&j, rows, cols);
        let d = Dir::new();
        assert_eq!(
            preflight(
                &d.out(),
                Shape::new(&[rows, cols], native_layout::POLICY).unwrap(),
                NativeOutputFormatV1::NvDense1,
                &z()
            )
            .unwrap(),
            cap
        );
        let old = c.snapshot().unwrap();
        let job_old = j.snapshot().unwrap();
        let events = Arc::new(Mutex::new(Vec::new()));
        let t = Arc::clone(&events);
        let c2 = c.clone();
        let out = d.out();
        let expected2 = expected.clone();
        let g = probe(move |e, j| {
            let s = c2.snapshot().unwrap();
            let x = j.snapshot().unwrap();
            assert_eq!(s.disk_reserved, cap);
            assert_eq!(x.disk_reserved, cap);
            assert_eq!(s.committed_bytes, old.committed_bytes);
            assert_eq!(s.allocator_attempts, old.allocator_attempts);
            if matches!(
                e,
                OutputEvent::BeforePublish | OutputEvent::AfterPublish | OutputEvent::AfterCleanup
            ) {
                assert_eq!(x.distinct_pins, job_old.distinct_pins);
            } else {
                assert_eq!(x.distinct_pins, job_old.distinct_pins + 1);
            }
            if matches!(e, OutputEvent::AfterPublish | OutputEvent::AfterCleanup) {
                assert_eq!(fs::read(&out).unwrap(), expected2);
            } else {
                assert!(!out.exists());
            }
            t.lock().unwrap().push((
                e,
                s.work_spent - old.work_spent,
                s.payload_spent - old.payload_spent,
            ));
        });
        let json = execute(&v, &d, &c, &j, rows, cols, &z()).unwrap();
        drop(g);
        let after = c.snapshot().unwrap();
        assert_eq!(after.disk_reserved, 0);
        assert_eq!(after.live_reservations, 0);
        assert_eq!(after.live_pin_slots, old.live_pin_slots);
        assert_eq!(after.committed_bytes, old.committed_bytes);
        assert_eq!(after.work_spent - old.work_spent, 3 + 3 * n as u128);
        assert_eq!(after.payload_spent - old.payload_spent, cap);
        assert_eq!(fs::read(d.out()).unwrap(), expected);
        assert_eq!(d.entries(), [d.out()]);
        assert!(json.len() <= 2048);
        assert!(json.contains(sha));
        assert!(json.contains(&format!(
            "\"shape\":[{rows},{cols}],\"encoding\":\"nvdense1-le-f64\",\"bytes\":{cap}"
        )));
        assert!(json.contains("\"temporary_cleanup_pending\":false"));
        assert!(json.contains(&format!("\"disk_reserved_bytes\":{cap}")));
        assert!(!json.contains("answer.bin"));
        assert!(!json.contains("raw_bits"));
        let mut w = 0;
        let mut p = 0;
        let mut chunk_index = 0;
        for (e, actual_w, actual_p) in events.lock().unwrap().iter().copied() {
            match e {
                OutputEvent::AfterHeader => {
                    w += 3;
                    p += 24;
                }
                OutputEvent::BeforeChunk { offset, words } => {
                    assert_eq!(offset, 24 + 8 * chunk_index);
                    assert_eq!(words, (n - chunk_index).min(256) as usize);
                }
                OutputEvent::AfterChunk { offset, words } => {
                    assert_eq!(offset, 24 + 8 * chunk_index);
                    chunk_index += words as u64;
                    w += 3 * words as u128;
                    p += 8 * words as u64;
                }
                _ => {}
            }
            assert_eq!((actual_w, actual_p), (w, p));
        }
        assert_eq!(chunk_index, n);
        println!("actual stream {rows}x{cols} bytes{cap} work{w} SHA{sha}");
    }
}
#[test]
fn stream_resource_public_exact_cancel_all_cuts() {
    let rows = 513;
    let cols = 1;
    let n = rows * cols;
    let cap = 24 + 8 * n;
    let (full_count, expected) = {
        let c = context(100000, 100000, cap);
        let j = c.open_job(limits(100000, 100000, cap), &z()).unwrap();
        let v = value(&j, rows, cols);
        let d = Dir::new();
        let old = c.snapshot().unwrap();
        let events = Arc::new(Mutex::new(Vec::new()));
        let t = Arc::clone(&events);
        let c2 = c.clone();
        let g = probe(move |e, _| {
            let now = c2.snapshot().unwrap();
            t.lock().unwrap().push((
                e,
                now.work_spent - old.work_spent,
                now.payload_spent - old.payload_spent,
            ));
        });
        execute(&v, &d, &c, &j, rows, cols, &z()).unwrap();
        drop(g);
        let copy = events.lock().unwrap().clone();
        (copy.len(), copy)
    };
    for (cut, (event, w, p)) in expected.iter().copied().enumerate() {
        let c = context(100000, 100000, cap);
        let j = c.open_job(limits(100000, 100000, cap), &z()).unwrap();
        let v = value(&j, rows, cols);
        let d = Dir::new();
        let old = c.snapshot().unwrap();
        let cancel = Arc::new(z());
        let f = Arc::clone(&cancel);
        let count = Arc::new(AtomicUsize::new(0));
        let n2 = Arc::clone(&count);
        let g = probe(move |_, _| {
            if n2.fetch_add(1, Ordering::AcqRel) == cut {
                f.store(true, Ordering::Release);
            }
        });
        let out = execute(&v, &d, &c, &j, rows, cols, &cancel);
        drop(g);
        if matches!(event, OutputEvent::AfterPublish | OutputEvent::AfterCleanup) {
            assert!(out.is_ok());
            assert_eq!(fs::read(d.out()).unwrap(), bytes(rows, cols));
            assert_eq!(d.entries(), [d.out()]);
        } else {
            let e = out.unwrap_err();
            assert_eq!(e.code, "R_CANCELLED");
            assert!(d.entries().is_empty());
        }
        let after = c.snapshot().unwrap();
        assert_eq!(after.disk_reserved, 0);
        assert_eq!(after.live_pin_slots, old.live_pin_slots);
        assert_eq!(after.committed_bytes, old.committed_bytes);
        assert_eq!(after.work_spent - old.work_spent, w);
        assert_eq!(after.payload_spent - old.payload_spent, p);
    }
    println!("actual all {full_count} stream event cancellation cuts");
}

#[test]
fn stream_resource_public_cap_atomic_debit_and_path_race() {
    let rows = 513;
    let cols = 1;
    let cap = 24 + 8 * rows;
    let base = {
        let c = context(100000, 100000, cap);
        let j = c.open_job(limits(100000, 100000, cap), &z()).unwrap();
        let v = value(&j, rows, cols);
        assert_eq!(v.shape().axes(), &[rows, cols]);
        let b = c.snapshot().unwrap();
        (b.work_spent, b.payload_spent)
    };
    for (w, p, disk, code, paid_w, paid_p) in [
        (1542, cap, cap - 1, "R_NATIVE_DISK_LIMIT", 0, 0),
        (2, cap, cap, "R_NATIVE_WORK_LIMIT", 0, 0),
        (1542, 23, cap, "R_NATIVE_PAYLOAD_LIMIT", 0, 0),
        (770, cap, cap, "R_NATIVE_WORK_LIMIT", 3, 24),
        (1542, 2071, cap, "R_NATIVE_PAYLOAD_LIMIT", 3, 24),
        (1538, cap, cap, "R_NATIVE_WORK_LIMIT", 771, 2072),
        (1542, 4119, cap, "R_NATIVE_PAYLOAD_LIMIT", 771, 2072),
        (1541, cap, cap, "R_NATIVE_WORK_LIMIT", 1539, 4120),
        (1542, 4127, cap, "R_NATIVE_PAYLOAD_LIMIT", 1539, 4120),
    ] {
        let c = context(base.0 + w, base.1 + p, disk);
        let j = c
            .open_job(limits(base.0 + w, base.1 + p, disk), &z())
            .unwrap();
        let v = value(&j, rows, cols);
        let d = Dir::new();
        let old = c.snapshot().unwrap();
        assert_eq!((old.work_spent, old.payload_spent), base);
        let e = execute(&v, &d, &c, &j, rows, cols, &z()).unwrap_err();
        assert_eq!((e.code, e.stage), (code, "output"));
        let a = c.snapshot().unwrap();
        assert_eq!(a.disk_reserved, 0);
        assert_eq!(a.work_spent - old.work_spent, paid_w);
        assert_eq!(a.payload_spent - old.payload_spent, paid_p);
        assert_eq!(a.live_pin_slots, old.live_pin_slots);
        assert_eq!(a.committed_bytes, old.committed_bytes);
        assert!(d.entries().is_empty());
    }
    let c = context(100000, 100000, cap);
    let j = c.open_job(limits(100000, 100000, cap), &z()).unwrap();
    let v = value(&j, rows, cols);
    let d = Dir::new();
    fs::write(d.out(), b"original").unwrap();
    assert_eq!(
        preflight(
            &d.out(),
            Shape::new(&[rows, 1], native_layout::POLICY).unwrap(),
            NativeOutputFormatV1::NvDense1,
            &z()
        )
        .unwrap_err()
        .code,
        "R_NATIVE_OUTPUT_EXISTS"
    );
    assert_eq!(fs::read(d.out()).unwrap(), b"original");
    fs::remove_file(d.out()).unwrap();
    assert_eq!(
        preflight(
            &d.0.join("missing").join("x.bin"),
            Shape::new(&[rows, 1], native_layout::POLICY).unwrap(),
            NativeOutputFormatV1::NvDense1,
            &z()
        )
        .unwrap_err()
        .code,
        "R_NATIVE_OUTPUT_IO"
    );
    assert_eq!(
        preflight(
            &d.out(),
            Shape::new(&[u64::MAX, 1], native_layout::POLICY).unwrap(),
            NativeOutputFormatV1::NvDense1,
            &z()
        )
        .unwrap_err()
        .code,
        "R_NATIVE_OUTPUT_FORMAT"
    );
    let out = d.out();
    let old = c.snapshot().unwrap();
    let g = probe(move |e, _| {
        if e == OutputEvent::BeforePublish {
            fs::write(&out, b"sentinel-race").unwrap();
        }
    });
    let e = execute(&v, &d, &c, &j, rows, cols, &z()).unwrap_err();
    drop(g);
    assert_eq!(e.code, "R_NATIVE_OUTPUT_EXISTS");
    assert_eq!(d.entries(), [d.out()]);
    assert_eq!(fs::read(d.out()).unwrap(), b"sentinel-race");
    let a = c.snapshot().unwrap();
    assert_eq!(
        (
            a.work_spent - old.work_spent,
            a.payload_spent - old.payload_spent
        ),
        (1542, cap)
    );
    assert_eq!(a.disk_reserved, 0);
    assert_eq!(a.live_pin_slots, old.live_pin_slots);
}
#[test]
fn stream_resource_public_actual_cleanup_failure_before_after_publication() {
    let rows = 513;
    let cap = 24 + 8 * rows;
    for published in [false, true] {
        let c = context(100000, 100000, cap);
        let j = c.open_job(limits(100000, 100000, cap), &z()).unwrap();
        let v = value(&j, rows, 1);
        let d = Dir::new();
        let path = d.0.clone();
        let out = d.out();
        let moved = path.join("held-own-temp");
        let cancel = Arc::new(z());
        let flag = Arc::clone(&cancel);
        let g = probe(move |e, _| {
            if (published && e == OutputEvent::AfterPublish)
                || (!published && e == OutputEvent::BeforePublish)
            {
                let tmp = fs::read_dir(&path)
                    .unwrap()
                    .map(|x| x.unwrap().path())
                    .find(|p| p != &out && p != &moved)
                    .unwrap();
                fs::rename(&tmp, &moved).unwrap();
                fs::create_dir(&tmp).unwrap();
                if !published {
                    flag.store(true, Ordering::Release);
                }
            }
        });
        let old = c.snapshot().unwrap();
        let res = execute(&v, &d, &c, &j, rows, 1, &cancel);
        drop(g);
        if published {
            let record = res.unwrap();
            assert!(record.contains("\"temporary_cleanup_pending\":true"));
            assert_eq!(fs::read(d.out()).unwrap(), bytes(rows, 1));
        } else {
            let e = res.unwrap_err();
            assert_eq!((e.code, e.stage), ("R_NATIVE_OUTPUT_CLEANUP", "output"));
            assert!(e.temporary_cleanup_pending());
            assert!(!d.out().exists());
        }
        let a = c.snapshot().unwrap();
        assert_eq!(a.disk_reserved, 0);
        assert_eq!(a.live_pin_slots, old.live_pin_slots);
        assert_eq!(
            (
                a.work_spent - old.work_spent,
                a.payload_spent - old.payload_spent
            ),
            (1542, cap)
        );
        // Own test artifacts only; directory guard removes them regardless.
        assert!(d.entries().iter().any(|p| p.is_dir()));
    }
}
