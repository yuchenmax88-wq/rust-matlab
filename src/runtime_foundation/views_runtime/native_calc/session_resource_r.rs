use super::*;
use crate::resource_context_v1::ledger_v1::{ResourceContextSnapshotV1, ResourceLedgerHealthV1};
use crate::runtime_foundation::views_runtime::host::native_array_v1::{
    NativeArrayDescriptorV1, NativeArrayHandleV1,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};
static N: AtomicU64 = AtomicU64::new(0);
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let d = std::env::temp_dir().join(format!(
            "ruat-session-r-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&d).unwrap();
        Self(d)
    }
    fn p(&self, n: &str) -> PathBuf {
        self.0.join(n)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn z() -> AtomicBool {
    AtomicBool::new(false)
}
fn limits(b: u64, w: u128, p: u64, d: u64) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: b,
        work_credits: w,
        payload_bytes: p,
        disk_bytes: d,
        workers: 1,
    }
}
fn new(l: ResourceLimitsV1, s: u32, r: usize, i: &[(&str, &Path)]) -> NativeReplSession {
    NativeReplSession::new(l, s, 1_000_000, r, i, &z()).unwrap()
}
fn dense(path: &Path, rows: u64, cols: u64, a: &[f64]) {
    let mut v = b"NVDENSE1".to_vec();
    v.extend(rows.to_le_bytes());
    v.extend(cols.to_le_bytes());
    for x in a {
        v.extend(x.to_bits().to_le_bytes())
    }
    fs::write(path, v).unwrap()
}
fn empty(path: &Path) {
    let mut v = b"NVARRAY1".to_vec();
    v.extend(2u64.to_le_bytes());
    v.extend(0u64.to_le_bytes());
    v.extend(7u64.to_le_bytes());
    fs::write(path, v).unwrap()
}
fn data(d: &Dir) -> PathBuf {
    let a = d.p("source.nvdense");
    dense(&a, 2, 2, &[1., -0., 2., -3.]);
    a
}
fn snap(s: &NativeReplSession) -> ResourceContextSnapshotV1 {
    s.context.snapshot().unwrap()
}
fn desc(s: &NativeReplSession, n: &str) -> NativeArrayDescriptorV1 {
    NativeArrayHandleV1::from_value(&s.session.bindings[n])
        .unwrap()
        .descriptor()
}
fn run(s: &mut NativeReplSession, q: &str) -> String {
    match s.submit(q, &z()).unwrap() {
        TypedReplReply::Record(t) => t,
        x => panic!("expected record {x:?}"),
    }
}
fn fail(s: &mut NativeReplSession, q: &str, code: &str) {
    let e = s.submit(q, &z()).unwrap_err();
    assert_eq!(e.code, code, "{q}: {e:?}")
}
fn val(t: &str, name: &str) -> u128 {
    let key = format!("\"{name}\":");
    let a = t
        .split_once(&key)
        .unwrap_or_else(|| panic!("missing {name} in {t}"))
        .1;
    let k = a.bytes().take_while(u8::is_ascii_digit).count();
    a[..k].parse().unwrap()
}
fn words(t: &str, a: &[f64]) {
    let x = format!(
        "\"bits\":[{}]",
        a.iter()
            .map(|x| format!("\"{:016x}\"", x.to_bits()))
            .collect::<Vec<_>>()
            .join(",")
    );
    assert!(t.contains(&x), "{x} in {t}")
}
fn clean(s: &NativeReplSession) {
    let q = snap(s);
    assert_eq!(
        (
            q.pending_bytes,
            q.disk_reserved,
            q.active_jobs,
            q.live_reservations,
            q.live_pin_slots,
            q.workers_held
        ),
        (0, 0, 0, 0, 0, 0)
    );
    assert_eq!(q.health, ResourceLedgerHealthV1::Ready)
}
fn cmd(verb: &str, path: &Path) -> String {
    format!("{verb} {}", path.display())
}
fn same_live(a: ResourceContextSnapshotV1, b: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            a.committed_bytes,
            a.live_owners,
            a.work_spent,
            a.payload_spent,
            a.accepted_allocations
        ),
        (
            b.committed_bytes,
            b.live_owners,
            b.work_spent,
            b.payload_spent,
            b.accepted_allocations
        )
    )
}
struct ProbeGuard;
impl Drop for ProbeGuard {
    fn drop(&mut self) {
        set_probe(None);
        super::super::stream_output::set_probe(None);
    }
}
#[test]
fn session_resource_public_lifetime_dead_ssa() {
    let d = Dir::new();
    let a = data(&d);
    let mut s = new(
        limits(4096, 10000, 4096, 4096),
        16,
        8192,
        &[("A", &a), ("B", &a)],
    );
    let before = snap(&s);
    let first = desc(&s, "A");
    assert_eq!(first.owner, desc(&s, "B").owner);
    assert_eq!(
        (
            before.work_spent,
            before.payload_spent,
            before.live_owners,
            before.accepted_allocations
        ),
        (12, 32, 1, 1)
    );
    assert_eq!(before.committed_bytes, first.backing_bytes);
    let events = Arc::new(Mutex::new(Vec::new()));
    let e = events.clone();
    set_probe(Some(Box::new(move |ev, ctx, _| {
        e.lock()
            .unwrap()
            .push((ev, ctx as *const _ as usize, ctx.snapshot().unwrap()))
    })));
    let g = ProbeGuard;
    let t = run(
        &mut s,
        "A=scale_f64(A,2);A=scale_f64(A,3);A=scale_f64(A,5);",
    );
    drop(g);
    let after = snap(&s);
    let last = desc(&s, "A");
    assert_ne!(first.owner, last.owner);
    assert_eq!(desc(&s, "B"), first);
    assert_eq!(
        (
            after.work_spent - before.work_spent,
            after.payload_spent - before.payload_spent,
            after.accepted_allocations - before.accepted_allocations
        ),
        (48, 0, 3)
    );
    assert_eq!(
        (after.committed_bytes, after.live_owners),
        (first.backing_bytes + last.backing_bytes, 2)
    );
    assert_eq!(
        val(&t, "committed_bytes_precommit"),
        u128::from(after.committed_bytes)
    );
    assert_eq!(val(&t, "live_owners_precommit"), 2);
    assert_eq!(val(&t, "operation_work_spent"), 48);
    assert_eq!(val(&t, "operation_accepted_allocations"), 3);
    assert!(after.peak_resident_bytes >= first.backing_bytes + last.backing_bytes + 64);
    let es = events.lock().unwrap();
    assert!(
        es.iter()
            .any(|(x, _, q)| *x == SessionEvent::AfterNumericStage
                && q.live_owners == 2
                && q.committed_bytes == after.committed_bytes)
    );
    let ids: Vec<_> = es.iter().map(|(_, x, _)| *x).collect();
    assert!(ids.iter().all(|x| *x == ids[0]));
    assert_eq!(
        es.iter()
            .filter(|(e, _, _)| *e == SessionEvent::BeforeRequestJob)
            .count(),
        1
    );
    assert_eq!(
        es.iter()
            .filter(|(e, _, _)| *e == SessionEvent::AfterRequestJob)
            .count(),
        1
    );
    drop(es);
    clean(&s);
    words(&run(&mut s, ":get A"), &[30., -0., 60., -90.]);
    words(&run(&mut s, ":get B"), &[1., -0., 2., -3.]);
    let old = desc(&s, "A");
    run(&mut s, &cmd(":load A", &a));
    assert_ne!(old.owner, desc(&s, "A").owner);
    assert_ne!(first.owner, desc(&s, "A").owner);
    assert_eq!(desc(&s, "B"), first);
    let b = snap(&s);
    let t = run(&mut s, ":clear");
    assert_eq!(
        val(&t, "committed_bytes_precommit"),
        u128::from(b.committed_bytes)
    );
    let q = snap(&s);
    assert_eq!(
        (
            q.committed_bytes,
            q.live_owners,
            q.work_spent,
            q.payload_spent
        ),
        (0, 0, b.work_spent, b.payload_spent)
    );
    clean(&s);
}
#[test]
fn session_resource_public_exact_caps() {
    let d = Dir::new();
    let a = data(&d);
    let baseline = new(limits(4096, 1000, 4096, 0), 8, 8192, &[("A", &a)]);
    let cap = desc(&baseline, "A").backing_bytes;
    drop(baseline);
    for (l, slots, code) in [
        (
            limits(cap + 31, 1000, 4096, 0),
            8,
            "R_NATIVE_RESIDENT_LIMIT",
        ),
        (limits(4096, 27, 4096, 0), 8, "R_NATIVE_WORK_LIMIT"),
        (limits(4096, 1000, 4096, 0), 1, "R_NATIVE_OWNER_LIMIT"),
    ] {
        let mut s = new(l, slots, 8192, &[("A", &a)]);
        let b = snap(&s);
        let h = desc(&s, "A");
        fail(&mut s, "A=scale_f64(A,2);", code);
        same_live(snap(&s), b);
        assert_eq!(desc(&s, "A"), h);
        clean(&s);
        if slots == 1 {
            fail(&mut s, &cmd(":load A", &a), code);
            same_live(snap(&s), b);
            run(&mut s, "B=nd_reshape(A,2,2);");
            assert_eq!(desc(&s, "B").owner, h.owner);
            same_live(snap(&s), b);
        }
    }
    let mut s = new(limits(4096, 28, 32, 0), 8, 8192, &[("A", &a)]);
    run(&mut s, "A=scale_f64(A,2);");
    assert_eq!(snap(&s).work_spent, 28);
    let b = snap(&s);
    run(&mut s, ":describe A");
    run(&mut s, "B=nd_reshape(A,2,2);");
    fail(&mut s, ":get A", "R_NATIVE_WORK_LIMIT");
    same_live(snap(&s), b);
    clean(&s);
    let mut p = new(limits(4096, 1000, 32, 0), 8, 8192, &[("A", &a)]);
    let b = snap(&p);
    fail(&mut p, &cmd(":load A", &a), "R_NATIVE_PAYLOAD_LIMIT");
    same_live(snap(&p), b);
    let e = NativeReplSession::new(
        limits(4096, 1000, 31, 0),
        8,
        1_000_000,
        8192,
        &[("A", &a)],
        &z(),
    )
    .err()
    .unwrap();
    assert_eq!(e.code, "R_NATIVE_PAYLOAD_LIMIT");
    clean(&p);
}
#[test]
fn session_resource_public_empty_views_and_response() {
    let d = Dir::new();
    let p = d.p("empty.nvarray");
    empty(&p);
    let mut s = new(limits(0, 0, 0, 0), 1, 8192, &[("A", &p)]);
    let a = desc(&s, "A");
    assert_eq!(
        (a.backing_bytes, a.logical_elements, snap(&s).live_owners),
        (0, 0, 1)
    );
    run(&mut s, "B=nd_reshape(A,0,7);");
    assert_eq!(desc(&s, "B").owner, a.owner);
    let b = snap(&s);
    fail(&mut s, "A=nd_materialize(A);", "R_NATIVE_OWNER_LIMIT");
    same_live(snap(&s), b);
    run(&mut s, ":clear");
    assert_eq!(snap(&s).live_owners, 0);
    run(&mut s, &cmd(":load A", &p));
    assert_ne!(desc(&s, "A").owner, a.owner);
    assert_eq!((snap(&s).work_spent, snap(&s).payload_spent), (0, 0));
    clean(&s);
    let a = data(&d);
    let mut s = new(limits(4096, 1000, 4096, 4096), 8, 8192, &[("A", &a)]);
    let x = desc(&s, "A");
    let b = snap(&s);
    run(&mut s, "R=nd_slice(A,1,2,2,-1);");
    assert_eq!(desc(&s, "R").owner, x.owner);
    assert_eq!(desc(&s, "R").strides[0], -1);
    same_live(snap(&s), b);
    let read = run(&mut s, ":get R");
    words(&read, &[-0., 1., -3., 2.]);
    let after_read = snap(&s);
    assert_eq!(after_read.work_spent - b.work_spent, 12);
    assert_eq!(
        (
            after_read.committed_bytes,
            after_read.live_owners,
            after_read.accepted_allocations
        ),
        (b.committed_bytes, b.live_owners, b.accepted_allocations)
    );
    let dst = d.p("bad.nvarray");
    fail(
        &mut s,
        &cmd(":save R nvarray1", &dst),
        "R_ND_MATERIALIZE_REQUIRED",
    );
    assert!(!dst.exists());
    same_live(snap(&s), after_read);
    run(&mut s, "Y=nd_materialize(R);");
    assert_ne!(desc(&s, "Y").owner, x.owner);
    assert_eq!(snap(&s).work_spent - after_read.work_spent, 16);
    words(&run(&mut s, ":get Y"), &[-0., 1., -3., 2.]);
    clean(&s);
    let big = d.p("forty.nvdense");
    dense(&big, 40, 1, &[1.; 40]);
    let mut t = new(limits(4096, 1000, 4096, 0), 8, 3073, &[("A", &big)]);
    run(&mut t, ":describe A");
    let v = snap(&t);
    fail(&mut t, ":get A", "R5_RESPONSE_RESOURCE");
    same_live(snap(&t), v);
    let mut t = new(limits(4096, 1000, 4096, 0), 8, 3072, &[]);
    let v = snap(&t);
    fail(&mut t, &cmd(":load A", &a), "R5_RESPONSE_RESOURCE");
    same_live(snap(&t), v);
    clean(&t);
}
#[test]
fn session_resource_public_file_lease_and_cumulative() {
    let d = Dir::new();
    let a = data(&d);
    let mut s = new(limits(4096, 31, 88, 56), 8, 8192, &[("A", &a)]);
    words(&run(&mut s, ":get A"), &[1., -0., 2., -3.]);
    let dst = d.p("saved.nvdense");
    let q = run(&mut s, &cmd(":save A nvdense1", &dst));
    assert_eq!(fs::read(&dst).unwrap(), fs::read(&a).unwrap());
    assert_eq!(
        (
            val(&q, "operation_work_spent"),
            val(&q, "operation_payload_spent"),
            val(&q, "disk_reserved_bytes")
        ),
        (15, 56, 56)
    );
    let b = snap(&s);
    assert_eq!(
        (
            b.work_spent,
            b.payload_spent,
            b.accepted_allocations,
            b.live_owners
        ),
        (31, 88, 1, 1)
    );
    let dst2 = d.p("refuse.nvdense");
    fail(
        &mut s,
        &cmd(":save A nvdense1", &dst2),
        "R_NATIVE_WORK_LIMIT",
    );
    assert!(!dst2.exists());
    same_live(snap(&s), b);
    clean(&s);
    let mut s = new(limits(4096, 1000, 4096, 55), 8, 8192, &[("A", &a)]);
    let b = snap(&s);
    fail(
        &mut s,
        &cmd(":save A nvdense1", &dst2),
        "R_NATIVE_DISK_LIMIT",
    );
    assert!(!dst2.exists());
    same_live(snap(&s), b);
    clean(&s);
    let mut s = new(limits(4096, 1000, 4096, 64), 8, 8192, &[("A", &a)]);
    for i in 0..2 {
        let path = d.p(&format!("saved-{i}.nvarray"));
        let t = run(&mut s, &cmd(":save A nvarray1", &path));
        assert_eq!(
            (
                val(&t, "operation_work_spent"),
                val(&t, "operation_payload_spent"),
                val(&t, "disk_reserved_bytes")
            ),
            (16, 64, 64)
        );
        let bytes = fs::read(&path).unwrap();
        assert_eq!(&bytes[..8], b"NVARRAY1");
        assert_eq!(&bytes[32..], &fs::read(&a).unwrap()[24..]);
        clean(&s);
    }
    assert_eq!((snap(&s).work_spent, snap(&s).payload_spent), (44, 160));
}
#[test]
fn session_resource_public_state_swap_cancel() {
    let d = Dir::new();
    let a = data(&d);
    for operation in ["A=scale_f64(A,2);", ":clear", &cmd(":load A", &a)] {
        for cut in [
            SessionEvent::BeforeRecord,
            SessionEvent::AfterRecord,
            SessionEvent::BeforeStateSwap,
            SessionEvent::AfterStateSwap,
        ] {
            let mut s = new(limits(4096, 1000, 4096, 0), 8, 8192, &[("A", &a)]);
            let b = snap(&s);
            let h = desc(&s, "A");
            let seen = Arc::new(Mutex::new(false));
            let hit = seen.clone();
            set_probe(Some(Box::new(move |e, _, flag| {
                if e == cut {
                    *hit.lock().unwrap() = true;
                    flag.store(true, Ordering::Release)
                }
            })));
            let guard = ProbeGuard;
            let flag = z();
            let r = s.submit(operation, &flag);
            drop(guard);
            assert!(*seen.lock().unwrap(), "{operation} {cut:?}");
            if cut == SessionEvent::AfterStateSwap {
                assert!(r.is_ok());
                if operation == ":clear" {
                    assert_eq!(snap(&s).live_owners, 0)
                } else {
                    assert_ne!(desc(&s, "A").owner, h.owner)
                }
            } else {
                assert_eq!(r.unwrap_err().code, "R_CANCELLED");
                assert_eq!(desc(&s, "A"), h);
                assert_eq!(
                    (snap(&s).committed_bytes, snap(&s).live_owners),
                    (b.committed_bytes, b.live_owners)
                );
                if operation == ":clear" {
                    same_live(snap(&s), b)
                } else {
                    assert!(snap(&s).work_spent > b.work_spent)
                }
            }
            clean(&s);
        }
    }
}
#[test]
fn session_resource_public_read_and_stream_cancel() {
    use super::super::stream_output::{self, OutputEvent};
    let d = Dir::new();
    let a = data(&d);
    for cut in [
        SessionEvent::BeforeReadChunk { word: 0, words: 4 },
        SessionEvent::AfterReadChunk { word: 0, words: 4 },
    ] {
        let mut s = new(limits(4096, 1000, 4096, 0), 8, 8192, &[("A", &a)]);
        let h = desc(&s, "A");
        let b = snap(&s);
        set_probe(Some(Box::new(move |e, _, flag| {
            if e == cut {
                flag.store(true, Ordering::Release)
            }
        })));
        let g = ProbeGuard;
        let flag = z();
        let r = s.submit(":get A", &flag);
        drop(g);
        assert!(flag.load(Ordering::Acquire));
        assert_eq!(r.unwrap_err().code, "R_CANCELLED");
        assert_eq!(desc(&s, "A"), h);
        assert_eq!(
            snap(&s).work_spent - b.work_spent,
            if matches!(cut, SessionEvent::BeforeReadChunk { .. }) {
                0
            } else {
                4
            }
        );
        clean(&s);
    }
    for (i, cut) in [
        OutputEvent::BeforeCreate,
        OutputEvent::AfterHeader,
        OutputEvent::BeforePublish,
        OutputEvent::AfterPublish,
    ]
    .into_iter()
    .enumerate()
    {
        let mut s = new(limits(4096, 1000, 4096, 56), 8, 8192, &[("A", &a)]);
        let path = d.p(&format!("cancel-{i}.nvdense"));
        let flag = Arc::new(z());
        let f = flag.clone();
        let seen = Arc::new(Mutex::new(false));
        let t = seen.clone();
        let target = path.clone();
        stream_output::set_probe(Some(Box::new(move |e, job| {
            if e == cut {
                assert_eq!(job.snapshot().unwrap().disk_reserved, 56);
                assert_eq!(target.exists(), e == OutputEvent::AfterPublish);
                *t.lock().unwrap() = true;
                f.store(true, Ordering::Release)
            }
        })));
        let g = ProbeGuard;
        let r = s.submit(&cmd(":save A nvdense1", &path), &flag);
        drop(g);
        assert!(*seen.lock().unwrap());
        if cut == OutputEvent::AfterPublish {
            assert!(r.is_ok());
            assert_eq!(fs::read(&path).unwrap(), fs::read(&a).unwrap())
        } else {
            assert_eq!(r.unwrap_err().code, "R_CANCELLED");
            assert!(!path.exists())
        }
        clean(&s);
    }
}
#[test]
fn session_resource_public_real_extra_capacity() {
    use crate::resource_context_v1::ledger_v1::session_test_reserve_extra;
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            session_test_reserve_extra(0)
        }
    }
    let d = Dir::new();
    let a = data(&d);
    let base = new(limits(4096, 1000, 4096, 0), 8, 8192, &[("A", &a)]);
    let c = desc(&base, "A").backing_bytes;
    drop(base);
    let mut s = new(limits(c + 32, 1000, 4096, 0), 8, 8192, &[("A", &a)]);
    let h = desc(&s, "A");
    assert_eq!(h.backing_bytes, c);
    let b = snap(&s);
    let guard = Reset;
    session_test_reserve_extra(1);
    fail(&mut s, "A=scale_f64(A,2);", "R_NATIVE_RESIDENT_LIMIT");
    drop(guard);
    let q = snap(&s);
    assert_eq!(desc(&s, "A"), h);
    assert_eq!(
        (
            q.allocator_attempts - b.allocator_attempts,
            q.allocator_returns - b.allocator_returns,
            q.accepted_allocations - b.accepted_allocations
        ),
        (1, 1, 0)
    );
    assert_eq!(
        (q.committed_bytes, q.live_owners, q.payload_spent),
        (b.committed_bytes, b.live_owners, b.payload_spent)
    );
    clean(&s);
}
#[test]
fn session_resource_public_no_alias_postcommit_and_metadata() {
    let d = Dir::new();
    let a = data(&d);
    let mut s = new(limits(4096, 1000, 4096, 0), 8, 8192, &[("A", &a)]);
    let old = desc(&s, "A");
    let t = run(
        &mut s,
        "A=scale_f64(A,2);A=scale_f64(A,3);A=scale_f64(A,5);",
    );
    let a = desc(&s, "A");
    let b = snap(&s);
    assert_ne!(old.owner, a.owner);
    assert_eq!(
        val(&t, "committed_bytes_precommit"),
        u128::from(old.backing_bytes + a.backing_bytes)
    );
    assert_eq!(val(&t, "live_owners_precommit"), 2);
    assert_eq!(
        (
            b.committed_bytes,
            b.live_owners,
            b.work_spent,
            b.payload_spent,
            b.accepted_allocations
        ),
        (a.backing_bytes, 1, 60, 32, 4)
    );
    assert!(b.peak_resident_bytes >= old.backing_bytes + a.backing_bytes + 64);
    let trace = Arc::new(Mutex::new(Vec::new()));
    let r = trace.clone();
    set_probe(Some(Box::new(move |e, _, _| r.lock().unwrap().push(e))));
    let g = ProbeGuard;
    run(&mut s, ":describe A");
    run(&mut s, ":vars");
    run(&mut s, ":budget");
    drop(g);
    assert!(!trace.lock().unwrap().iter().any(|e| matches!(
        e,
        SessionEvent::BeforeRequestJob
            | SessionEvent::AfterRequestJob
            | SessionEvent::BeforeReadChunk { .. }
            | SessionEvent::AfterReadChunk { .. }
    )));
    same_live(snap(&s), b);
    clean(&s);
}
