use super::*;
#[derive(Clone, Copy)]
struct Node {
    path: &'static [u8],
    meta: PathMeta,
    bytes: Option<&'static [u8]>,
    meta_err: Option<Reason>,
    read_err: Option<Reason>,
}
#[derive(Clone, Copy)]
struct Snapshot {
    nodes: &'static [Node],
    membership: &'static [u8],
    thread_membership: &'static [u8],
    mountinfo: &'static [u8],
    status: &'static [u8],
    hint: Fact<u32>,
}
struct Case {
    name: &'static str,
    a: Snapshot,
    b: Snapshot,
    group: (Fact<u64>, Reason),
    workers: (Fact<u32>, Reason),
    full: bool,
    anc: u32,
    hint: Option<Fact<u32>>,
}
include!("cases.rs");
struct Mock<'a> {
    case: &'a Case,
    hints: u8,
    ops: Vec<String>,
    cancel_at: Option<usize>,
    flag: &'a AtomicBool,
}
impl<'a> Mock<'a> {
    fn new(case: &'a Case, flag: &'a AtomicBool) -> Self {
        Self {
            case,
            hints: 0,
            ops: vec![],
            cancel_at: None,
            flag,
        }
    }
    fn current(&self) -> Snapshot {
        if self.hints < 2 {
            self.case.a
        } else {
            self.case.b
        }
    }
    fn op(&mut self, s: String) {
        self.ops.push(s);
        if self.cancel_at == Some(self.ops.len()) {
            self.flag.store(true, Ordering::Release);
        }
    }
    fn get(&self, path: &[u8]) -> Option<Node> {
        self.current()
            .nodes
            .iter()
            .find(|n| n.path == path)
            .copied()
    }
}
impl Source for Mock<'_> {
    fn read_proc<'a>(&mut self, f: ProcFile, buf: &'a mut [u8], c: &AtomicBool) -> H<&'a [u8]> {
        let s = self.current();
        self.op(format!("proc:{f:?}"));
        let mut data = match f {
            ProcFile::SelfMembership => s.membership,
            ProcFile::ThreadMembership => s.thread_membership,
            ProcFile::MountInfo => s.mountinfo,
            ProcFile::ThreadStatus => s.status,
        };
        read_bounded(&mut data, buf, f.cap(), c)
    }
    fn metadata(&mut self, p: &[u8], _: &AtomicBool) -> H<Option<PathMeta>> {
        self.op(format!("meta:{p:?}"));
        match self.get(p) {
            None => Ok(None),
            Some(n) => match n.meta_err {
                Some(r) => Err(ReadFailure::Unavailable(r)),
                None => Ok(Some(n.meta)),
            },
        }
    }
    fn read_control<'a>(
        &mut self,
        p: &[u8],
        e: PathMeta,
        buf: &'a mut [u8],
        c: &AtomicBool,
    ) -> H<&'a [u8]> {
        self.op(format!("read:{p:?}"));
        let n = self.get(p).expect("read outside known synthetic fixture");
        assert_eq!(e, n.meta);
        assert_eq!(n.meta.kind, PathKind::File);
        if let Some(r) = n.read_err {
            return Err(ReadFailure::Unavailable(r));
        }
        let mut data = n.bytes.expect("metadata-only file contents accessed");
        read_bounded(&mut data, buf, CONTROL_CAP, c)
    }
    fn worker_hint(&mut self) -> Fact<u32> {
        let answer = if self.hints == 0 {
            self.case.a.hint
        } else {
            self.case.b.hint
        };
        self.op("hint".into());
        self.hints += 1;
        answer
    }
}
fn seed() -> LinuxObservationV1 {
    LinuxObservationV1 {
        facts: EnvironmentFactsV1 {
            observation_id: 811,
            address_remaining: Fact::Known(111),
            process_group_remaining: Fact::Unknown,
            commit_remaining: Fact::Known(222),
            physical_available: Fact::Known(333),
            disk_available: Fact::Unknown,
            workers_available: Fact::Unknown,
        },
        evidence: LinuxProbeEvidenceV1 {
            address: Reason::Measured,
            process_group: Reason::UnsupportedProvider,
            commit: Reason::Measured,
            physical: Reason::Measured,
            disk: Reason::UnsupportedProvider,
            workers: Reason::UnsupportedProvider,
            std_worker_hint: Fact::Known(29),
            cgroup_ancestors: 0,
            full_hierarchy: false,
        },
    }
}
fn run(c: &Case) -> Vec<String> {
    let cancel = AtomicBool::new(false);
    let mut mock = Mock::new(c, &cancel);
    let r = sample_with(&mut mock, seed(), &mut vec![0; 1048576], &cancel).unwrap();
    assert_eq!(
        (r.facts.process_group_remaining, r.evidence.process_group),
        c.group,
        "{} group",
        c.name
    );
    assert_eq!(
        (r.facts.workers_available, r.evidence.workers),
        c.workers,
        "{} workers",
        c.name
    );
    assert_eq!(
        (r.evidence.full_hierarchy, r.evidence.cgroup_ancestors),
        (c.full, c.anc),
        "{} topology",
        c.name
    );
    if let Some(expected) = c.hint {
        assert_eq!(r.evidence.std_worker_hint, expected, "{} hint", c.name);
    } else if mock.hints == 0 {
        assert_eq!(
            r.evidence.std_worker_hint,
            Fact::Known(29),
            "{} old hint",
            c.name
        );
    }
    assert_eq!(r.facts.observation_id, 811);
    assert_eq!(r.facts.address_remaining, Fact::Known(111));
    assert_eq!(r.facts.commit_remaining, Fact::Known(222));
    assert_eq!(r.facts.physical_available, Fact::Known(333));
    assert_eq!(r.facts.disk_available, Fact::Unknown);
    mock.ops
}
#[test]
fn frozen_87() {
    let mut failed = vec![];
    for c in CASES {
        match std::panic::catch_unwind(|| run(c)) {
            Ok(_) => println!("PASS {}", c.name),
            Err(_) => failed.push(c.name),
        }
    }
    assert!(
        failed.is_empty(),
        "{} fixture failures: {failed:?}",
        failed.len()
    );
}
#[test]
fn cancellation_all_source_events() {
    let c = &CASES[0];
    let ops = run(c);
    for i in 1..=ops.len() {
        let cancel = AtomicBool::new(false);
        let mut mock = Mock::new(c, &cancel);
        mock.cancel_at = Some(i);
        let r = sample_with(&mut mock, seed(), &mut vec![0; 1048576], &cancel);
        assert_eq!(
            r.unwrap_err().code,
            LinuxProbeErrorCodeV1::Cancelled,
            "event {i}"
        );
        assert_eq!(mock.ops.len(), i, "event {i}: operation after cancellation");
    }
    println!("cancelled {} actual source events", ops.len());
}
#[test]
fn frozen_parser_bounds() {
    let cancel = AtomicBool::new(false);
    for cap in [4096, 65536, 393216] {
        for n in [cap, cap + 1] {
            let data = vec![b'x'; n];
            let mut s = vec![0; cap + 2];
            s[cap + 1] = 0xa5;
            let r = read_bounded(&mut &data[..], &mut s, cap, &cancel);
            if n == cap {
                assert_eq!(r.unwrap().len(), cap)
            } else {
                assert!(matches!(r, Err(ReadFailure::Unavailable(Reason::TooLarge))))
            }
            assert_eq!(s[cap + 1], 0xa5);
        }
    }
    for n in [64, 65] {
        let list = (0..n)
            .map(|i| format!("a{i}"))
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(
            controller_flags(list.as_bytes()),
            if n == 64 {
                Ok(0)
            } else {
                Err(Reason::TooLarge)
            }
        );
    }
    assert_eq!(controller_flags(&[b'a'; 64]), Ok(0));
    assert_eq!(controller_flags(&[b'a'; 65]), Err(Reason::TooLarge));
    for n in [8192, 8193] {
        let mut line = b"Cpus_allowed_list: ".to_vec();
        line.extend(vec![b'0'; n]);
        assert_eq!(
            affinity_list(&line).map(|(_, n)| n),
            if n == 8192 {
                Ok(1)
            } else {
                Err(Reason::TooLarge)
            }
        );
    }
    for n in [255, 256] {
        let path = format!("/{}", "a".repeat(n));
        assert_eq!(canonical(path.as_bytes(), true).is_ok(), n == 255);
    }
    for n in [256, 257] {
        let path = "/a".repeat(n);
        assert_eq!(canonical(path.as_bytes(), true).is_ok(), n == 256);
    }
    for n in [4095, 4096] {
        let prefix = format!("/{}", "a".repeat(255)).repeat(15);
        let path = format!("{prefix}/{}", "a".repeat(n - 3841));
        assert_eq!(path.len(), n);
        assert_eq!(canonical(path.as_bytes(), true).is_ok(), n == 4095);
    }
    let mut mount =
        String::from("1 9 8:1 / / rw - ext4 fake rw\n2 1 0:42 / /mock/cg rw - cgroup2 cgroup rw\n");
    let mut out = vec![0; 4096];
    let mut decode = vec![0; 4096];
    let mut ids = vec![0; 4096 * 8];
    for i in 3..=4096 {
        mount.push_str(&format!("{i} 1 8:1 / /unrelated/{i} rw - ext4 fake rw\n"));
    }
    assert!(mount.len() < 393216);
    assert!(mountinfo(mount.as_bytes(), &mut out, &mut decode, &mut ids, &cancel).is_ok());
    mount.push_str("4097 1 8:1 / /unrelated/4097 rw - ext4 fake rw\n");
    assert!(matches!(
        mountinfo(mount.as_bytes(), &mut out, &mut decode, &mut ids, &cancel),
        Err(ReadFailure::Unavailable(Reason::TooLarge))
    ));
}
#[test]
fn frozen_operation_order() {
    let ops = run(&CASES[0]);
    let important: Vec<_> = ops
        .iter()
        .filter(|x| x.starts_with("proc:") || *x == "hint")
        .map(String::as_str)
        .collect();
    assert_eq!(
        important,
        [
            "proc:SelfMembership",
            "proc:ThreadMembership",
            "proc:MountInfo",
            "proc:ThreadStatus",
            "hint",
            "hint",
            "proc:ThreadStatus",
            "proc:MountInfo",
            "proc:ThreadMembership",
            "proc:SelfMembership"
        ]
    );
    let reads: Vec<_> = ops.iter().filter(|x| x.starts_with("read:")).collect();
    let expected = [
        "/mock/cg/cgroup.controllers",
        "/mock/cg/cgroup.subtree_control",
        "/mock/cg/outer/cgroup.type",
        "/mock/cg/outer/cgroup.controllers",
        "/mock/cg/outer/cgroup.subtree_control",
        "/mock/cg/outer/memory.max",
        "/mock/cg/outer/memory.current",
        "/mock/cg/outer/cpu.max",
        "/mock/cg/outer/leaf/cgroup.type",
        "/mock/cg/outer/leaf/cgroup.controllers",
        "/mock/cg/outer/leaf/cgroup.subtree_control",
        "/mock/cg/outer/leaf/memory.max",
        "/mock/cg/outer/leaf/memory.current",
        "/mock/cg/outer/leaf/cpu.max",
    ];
    let exp: Vec<_> = expected
        .iter()
        .chain(expected.iter())
        .map(|x| format!("read:{:?}", x.as_bytes()))
        .collect();
    assert_eq!(reads, exp.iter().collect::<Vec<_>>());
    for (index, op) in ops.iter().enumerate() {
        if op.starts_with("read:") {
            let meta = op.replacen("read:", "meta:", 1);
            assert!(ops[..index].contains(&meta));
            assert!(ops[index + 1..].contains(&meta));
        }
    }
    println!(
        "source ops {} relevant control reads {}",
        ops.len(),
        reads.len()
    );
}
