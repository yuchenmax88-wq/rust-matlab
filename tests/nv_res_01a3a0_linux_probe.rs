#![cfg(feature = "runtime-linux-resource-observation-experimental")]
// Independent public actual Linux observation adapter; frozen before E source access.
use LinuxProbeErrorCodeV1 as E;
#[cfg(target_os = "linux")]
use LinuxProbeReasonV1 as R;
#[cfg(target_os = "linux")]
use ResourceFactV1::{Known, NotApplicable, Unknown};
use ruat::resource_context_v1::linux_observation_v1::*;
#[cfg(target_os = "linux")]
use ruat::resource_context_v1::*;
use std::sync::atomic::AtomicBool;

static NO: AtomicBool = AtomicBool::new(false);
static YES: AtomicBool = AtomicBool::new(true);

fn reject<T>(
    r: Result<T, LinuxProbeErrorV1>,
    code: E,
    required: Option<u64>,
    provided: Option<u64>,
) {
    match r {
        Ok(_) => panic!("unexpected probe success"),
        Err(e) => assert_eq!(
            e,
            LinuxProbeErrorV1 {
                code,
                required_workspace_bytes: required,
                provided_workspace_bytes: provided
            }
        ),
    }
}
#[test]
fn probe_entry_precedence_and_workspace_boundary() {
    assert_eq!(LINUX_PROBE_WORKSPACE_BYTES_V1, 1048576);
    let mut one = [0x9bu8; 1];
    reject(
        probe_linux_observation_v1(99, &mut one, &YES),
        E::Cancelled,
        None,
        None,
    );
    assert_eq!(one, [0x9b]);
    #[cfg(target_os = "linux")]
    {
        reject(
            probe_linux_observation_v1(99, &mut one, &NO),
            E::WorkspaceTooSmall,
            Some(1048576),
            Some(1),
        );
        let mut small = vec![0xa5u8; LINUX_PROBE_WORKSPACE_BYTES_V1 - 1];
        reject(
            probe_linux_observation_v1(123, &mut small, &NO),
            E::WorkspaceTooSmall,
            Some(1048576),
            Some(1048575),
        );
        assert!(small.iter().all(|&x| x == 0xa5));
    }
    #[cfg(not(target_os = "linux"))]
    reject(
        probe_linux_observation_v1(99, &mut one, &NO),
        E::UnsupportedPlatform,
        None,
        None,
    );
    assert_eq!(one, [0x9b]);
}

#[cfg(target_os = "linux")]
fn bounded_text(path: &str) -> Option<String> {
    use std::io::Read;
    let f = std::fs::File::open(path).ok()?;
    let mut buf = Vec::new();
    f.take(65537).read_to_end(&mut buf).ok()?;
    if buf.len() > 65536 {
        return None;
    }
    String::from_utf8(buf).ok()
}
#[cfg(target_os = "linux")]
fn independent_limits() -> Option<(&'static str, u64, u64)> {
    // Only used to recognize a stable real observation corroboration, not to
    // generate synthetic oracle rules or reproduce production parser.
    let s = bounded_text("/proc/self/limits")?;
    let mut result = None;
    for line in s.lines() {
        let t: Vec<_> = line.split_ascii_whitespace().collect();
        if t.len() >= 3 && t[0..3] == ["Max", "address", "space"] {
            if result.is_some() || t.len() != 6 || t[5] != "bytes" {
                return None;
            }
            let hard = if t[4] == "unlimited" {
                u64::MAX
            } else {
                t[4].parse().ok()?
            };
            let (kind, soft) = if t[3] == "unlimited" {
                ("unlimited", u64::MAX)
            } else {
                ("finite", t[3].parse().ok()?)
            };
            result = Some((kind, soft, hard));
        }
    }
    result
}
#[cfg(target_os = "linux")]
fn independent_mode() -> Option<u8> {
    match bounded_text("/proc/sys/vm/overcommit_memory")?.trim() {
        "0" => Some(0),
        "1" => Some(1),
        "2" => Some(2),
        _ => None,
    }
}
#[cfg(target_os = "linux")]
fn independent_kb(path: &str, key: &str) -> Option<u64> {
    let s = bounded_text(path)?;
    let mut result = None;
    for line in s.lines() {
        if let Some(rest) = line.strip_prefix(key) {
            let t: Vec<_> = rest.split_ascii_whitespace().collect();
            if result.is_some() || t.len() != 2 || t[1] != "kB" {
                return None;
            }
            result = Some(t[0].parse::<u64>().ok()?.checked_mul(1024)?);
        }
    }
    result
}
#[cfg(target_os = "linux")]
fn valid_report_fact(f: ResourceFactV1<u64>, r: R, na: Option<R>, changed_allowed: bool) {
    match f {
        Known(_) => assert_eq!(r, R::Measured),
        NotApplicable => assert_eq!(Some(r), na),
        Unknown => assert!(
            matches!(
                r,
                R::Missing
                    | R::PermissionDenied
                    | R::Io
                    | R::Malformed
                    | R::TooLarge
                    | R::Ambiguous
                    | R::Overflow
            ) || changed_allowed && r == R::Changed,
            "unexpected unknown reason: {r:?}"
        ),
    }
}

#[cfg(target_os = "linux")]
#[test]
fn actual_fixed_path_partial_report_and_explicit_fallback() {
    // Caller-owned scratch allocated before the independent reads. Tail must
    // not be used by the production probe.
    let mut scratch = vec![0xbdu8; LINUX_PROBE_WORKSPACE_BYTES_V1 + 31];
    let limits_a = independent_limits();
    let vm_a = independent_kb("/proc/self/status", "VmSize:");
    let mode_a = independent_mode();
    let avail_a = independent_kb("/proc/meminfo", "MemAvailable:");
    let commit_a = (
        independent_kb("/proc/meminfo", "CommitLimit:"),
        independent_kb("/proc/meminfo", "Committed_AS:"),
    );
    let id = u64::MAX;
    let report = probe_linux_observation_v1(id, &mut scratch, &NO)
        .expect("Linux probe returns partial observation");
    let limits_b = independent_limits();
    let vm_b = independent_kb("/proc/self/status", "VmSize:");
    let mode_b = independent_mode();
    let avail_b = independent_kb("/proc/meminfo", "MemAvailable:");
    let commit_b = (
        independent_kb("/proc/meminfo", "CommitLimit:"),
        independent_kb("/proc/meminfo", "Committed_AS:"),
    );

    assert!(
        scratch[LINUX_PROBE_WORKSPACE_BYTES_V1..]
            .iter()
            .all(|&x| x == 0xbd)
    );
    let f = report.facts;
    let e = report.evidence;
    assert_eq!(f.observation_id, id);
    for (fact, reason) in [
        (f.process_group_remaining, e.process_group),
        (f.disk_available, e.disk),
    ] {
        assert_eq!(fact, Unknown);
        assert_eq!(reason, R::UnsupportedProvider);
    }
    assert_eq!(f.workers_available, Unknown);
    assert_eq!(e.workers, R::UnsupportedProvider);
    assert_eq!(e.cgroup_ancestors, 0);
    assert!(!e.full_hierarchy);
    match e.std_worker_hint {
        Known(n) => assert!(n > 0),
        Unknown => {}
        NotApplicable => panic!("worker hint NA"),
    }
    valid_report_fact(
        f.address_remaining,
        e.address,
        Some(R::ExplicitUnlimited),
        true,
    );
    valid_report_fact(f.commit_remaining, e.commit, Some(R::ModeNotStrict), true);
    valid_report_fact(f.physical_available, e.physical, None, false);

    // These independently bracketed real inputs are corroboration only. No
    // equality with changing dynamic memory values; if readable/stable local
    // facts produce an unexplained Unknown report, fail rather than fabricate GO.
    if let (Some(a), Some(b)) = (limits_a, limits_b)
        && a == b
    {
        if a.0 == "unlimited" {
            assert_eq!(f.address_remaining, NotApplicable);
            assert_eq!(e.address, R::ExplicitUnlimited);
        } else if vm_a.is_some() && vm_b.is_some() {
            match f.address_remaining {
                Known(v) => assert!(v <= a.1),
                _ => panic!("stable finite address facts did not report Known: {report:?}"),
            }
        }
    }
    if let (Some(a), Some(b)) = (mode_a, mode_b)
        && a == b
    {
        if a < 2 {
            assert_eq!(f.commit_remaining, NotApplicable);
            assert_eq!(e.commit, R::ModeNotStrict);
        } else if commit_a.0.is_some()
            && commit_a.1.is_some()
            && commit_b.0.is_some()
            && commit_b.1.is_some()
        {
            assert!(
                matches!(f.commit_remaining, Known(_)),
                "strict commit fields readable but report Unknown: {report:?}"
            );
        }
    }
    if avail_a.is_some() && avail_b.is_some() {
        assert!(
            matches!(f.physical_available, Known(_)),
            "MemAvailable readable but report Unknown: {report:?}"
        );
    }
    let limits = ResourceLimitsV1 {
        resident_bytes: 1048576,
        work_credits: 10000000,
        payload_bytes: 1048576,
        disk_bytes: 0,
        workers: 1,
    };
    let expected_fact = if f.address_remaining == Unknown {
        ResourceFactKindV1::AddressRemaining
    } else {
        ResourceFactKindV1::ProcessGroupRemaining
    };
    assert_eq!(
        resolve_resource_policy_v1(ResourceRequestV1::AdaptiveLocalV1 {
            ceilings: limits,
            host_headroom: 0,
            disk_headroom: 0,
            facts: f,
        }),
        Err(ResourcePolicyErrorV1 {
            code: ResourcePolicyErrorCodeV1::UnknownFact,
            fact: Some(expected_fact)
        })
    );
    let explicit = resolve_resource_policy_v1(ResourceRequestV1::ExplicitV1(limits))
        .expect("explicit policy separate choice");
    assert_eq!(
        explicit,
        ResolvedResourcePolicyV1 {
            profile: ResourceProfileV1::ExplicitV1,
            project_limits: limits,
            effective_workers: 1,
            adaptive: None
        }
    );
    // Only bounded numerical facts/reasons in this log, no raw paths, hostnames or PIDs.
    println!("ACTUAL_PARTIAL_REPORT {report:?}");
}
