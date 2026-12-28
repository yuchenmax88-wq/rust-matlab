#![cfg(all(
    feature = "runtime-linux-resource-observation-experimental",
    target_os = "linux"
))]
use ruat::resource_context_v1::linux_observation_v1::*;
use ruat::resource_context_v1::*;
use std::sync::atomic::AtomicBool;
#[test]
fn hierarchy_actual_cloud() {
    use std::io::Read;
    let mut buf = Vec::new();
    std::fs::File::open("/proc/self/mountinfo")
        .unwrap()
        .take(393217)
        .read_to_end(&mut buf)
        .unwrap();
    assert!(buf.len() <= 393216);
    let mounts = buf
        .split(|b| *b == b'\n')
        .filter(|line| {
            line.split(|b| *b == b' ').skip_while(|t| *t != b"-").nth(1) == Some(b"cgroup2")
        })
        .count();
    let mut scratch = vec![0xa5; 1048576 + 17];
    let c = AtomicBool::new(false);
    let old = probe_linux_observation_v1(10, &mut scratch, &c).unwrap();
    assert_eq!(
        old.evidence.process_group,
        LinuxProbeReasonV1::UnsupportedProvider
    );
    assert_eq!(
        old.evidence.workers,
        LinuxProbeReasonV1::UnsupportedProvider
    );
    let r = probe_linux_observation_hierarchy_v1(11, &mut scratch, &c).unwrap();
    assert_eq!(r.facts.observation_id, 11);
    assert!(scratch[1048576..].iter().all(|&x| x == 0xa5));
    assert_eq!(
        (r.facts.disk_available, r.evidence.disk),
        (
            ResourceFactV1::Unknown,
            LinuxProbeReasonV1::UnsupportedProvider
        )
    );
    if mounts == 0 {
        assert_eq!(
            (r.facts.process_group_remaining, r.evidence.process_group),
            (
                ResourceFactV1::Unknown,
                LinuxProbeReasonV1::IncompleteHierarchy
            )
        );
        assert_eq!(
            (r.facts.workers_available, r.evidence.workers),
            (
                ResourceFactV1::Unknown,
                LinuxProbeReasonV1::IncompleteHierarchy
            )
        );
        assert!(!r.evidence.full_hierarchy);
        assert_eq!(r.evidence.cgroup_ancestors, 0);
        let l = ResourceLimitsV1 {
            resident_bytes: 1048576,
            work_credits: 10000000,
            payload_bytes: 1048576,
            disk_bytes: 0,
            workers: 1,
        };
        let expected = if r.facts.address_remaining == ResourceFactV1::Unknown {
            ResourceFactKindV1::AddressRemaining
        } else {
            ResourceFactKindV1::ProcessGroupRemaining
        };
        assert_eq!(
            resolve_resource_policy_v1(ResourceRequestV1::AdaptiveLocalV1 {
                ceilings: l,
                host_headroom: 0,
                disk_headroom: 0,
                facts: r.facts
            }),
            Err(ResourcePolicyErrorV1 {
                code: ResourcePolicyErrorCodeV1::UnknownFact,
                fact: Some(expected)
            })
        );
    }
    println!("ACTUAL_CGROUP2_MOUNT_COUNT {mounts}; HIERARCHY_FACTS {r:?}");
}
#[test]
fn hierarchy_entry_precedence() {
    let mut scratch = [0xa5; 1];
    let c = AtomicBool::new(true);
    assert_eq!(
        probe_linux_observation_hierarchy_v1(1, &mut scratch, &c)
            .unwrap_err()
            .code,
        LinuxProbeErrorCodeV1::Cancelled
    );
    c.store(false, std::sync::atomic::Ordering::Release);
    assert_eq!(
        probe_linux_observation_hierarchy_v1(1, &mut scratch, &c)
            .unwrap_err()
            .code,
        LinuxProbeErrorCodeV1::WorkspaceTooSmall
    );
    assert_eq!(scratch, [0xa5]);
}
