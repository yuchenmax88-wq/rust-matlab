// Independent synthetic reference; no platform probes, allocations by resolver, or ledger claims.
use super::*;

#[derive(Clone, Copy)]
enum Fact {
    K(u64),
    N,
    U,
}
impl Fact {
    fn u64(self) -> ResourceFactV1<u64> {
        match self {
            Self::K(v) => ResourceFactV1::Known(v),
            Self::N => ResourceFactV1::NotApplicable,
            Self::U => ResourceFactV1::Unknown,
        }
    }
    fn u32(self) -> ResourceFactV1<u32> {
        match self {
            Self::K(v) => ResourceFactV1::Known(u32::try_from(v).unwrap()),
            Self::N => ResourceFactV1::NotApplicable,
            Self::U => ResourceFactV1::Unknown,
        }
    }
}
#[derive(Clone, Copy)]
struct Head(u64, u64, u64, u64);
impl Head {
    fn observed(self) -> ObservedHeadroomV1 {
        ObservedHeadroomV1 {
            minimum_remaining: self.0,
            requested_headroom: self.1,
            applied_headroom: self.2,
            additional_bytes: self.3,
        }
    }
}
#[derive(Clone, Copy)]
enum Expected {
    Ok(Head, u8, Option<Head>, Option<u32>, u32),
    Err(u8, Option<usize>),
}
struct Case {
    id: u64,
    limits: (u64, u128, u64, u64, u32),
    hh: u64,
    dh: u64,
    facts: [Fact; 6],
    expected: Expected,
}

fn limits(v: (u64, u128, u64, u64, u32)) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: v.0,
        work_credits: v.1,
        payload_bytes: v.2,
        disk_bytes: v.3,
        workers: v.4,
    }
}
const KINDS: [ResourceFactKindV1; 6] = [
    ResourceFactKindV1::AddressRemaining,
    ResourceFactKindV1::ProcessGroupRemaining,
    ResourceFactKindV1::CommitRemaining,
    ResourceFactKindV1::PhysicalAvailable,
    ResourceFactKindV1::DiskAvailable,
    ResourceFactKindV1::WorkersAvailable,
];
const CODES: [ResourcePolicyErrorCodeV1; 3] = [
    ResourcePolicyErrorCodeV1::UnknownFact,
    ResourcePolicyErrorCodeV1::RequiredFactNotApplicable,
    ResourcePolicyErrorCodeV1::NoApplicableHostFact,
];
#[test]
fn public_policy_independent_adaptive_reference() {
    // Generated Python reference records: computed independently of Rust policy resolver.
    let cases: &[Case] = include!("policy-reference-table.rs");
    assert_eq!(cases.len(), 1705);
    let mut counts = [0usize; 4];
    for (i, case) in cases.iter().enumerate() {
        let f = case.facts;
        let facts = EnvironmentFactsV1 {
            observation_id: case.id,
            address_remaining: f[0].u64(),
            process_group_remaining: f[1].u64(),
            commit_remaining: f[2].u64(),
            physical_available: f[3].u64(),
            disk_available: f[4].u64(),
            workers_available: f[5].u32(),
        };
        let project_limits = limits(case.limits);
        let request = ResourceRequestV1::AdaptiveLocalV1 {
            ceilings: project_limits,
            host_headroom: case.hh,
            disk_headroom: case.dh,
            facts,
        };
        let expected = match case.expected {
            Expected::Ok(h, mask, disk, workers_available, effective_workers) => {
                counts[3] += 1;
                Ok(ResolvedResourcePolicyV1 {
                    profile: ResourceProfileV1::AdaptiveLocalV1,
                    project_limits,
                    effective_workers,
                    adaptive: Some(AdaptiveResolutionV1 {
                        facts,
                        host: h.observed(),
                        host_limiting_mask: mask,
                        disk: disk.map(Head::observed),
                        requested_disk_headroom: case.dh,
                        workers_available,
                    }),
                })
            }
            Expected::Err(code, fact) => {
                counts[usize::from(code)] += 1;
                Err(ResourcePolicyErrorV1 {
                    code: CODES[usize::from(code)],
                    fact: fact.map(|j| KINDS[j]),
                })
            }
        };
        let first = resolve_resource_policy_v1(request);
        assert_eq!(first, expected, "adaptive synthetic case {i}");
        assert_eq!(resolve_resource_policy_v1(request), first, "repeat {i}");
    }
    assert_eq!(counts, [1045, 52, 2, 606]);
}

#[test]
fn public_policy_independent_legacy_and_explicit_reference() {
    let legacy = limits((8_388_608, 40_000_000, 16_777_216, 0, 1));
    assert_eq!(LEGACY_COMMON_FACTOR_LIMITS_V1, legacy);
    assert_eq!(
        resolve_resource_policy_v1(ResourceRequestV1::LegacyV1),
        Ok(ResolvedResourcePolicyV1 {
            profile: ResourceProfileV1::LegacyV1,
            project_limits: legacy,
            effective_workers: 1,
            adaptive: None,
        })
    );
    for v in [
        (0, 0, 0, 0, 0),
        (u64::MAX, u128::MAX, u64::MAX, u64::MAX, u32::MAX),
        (1, 1u128 << 127, 9, 7, 0),
        (u64::MAX, (1u128 << 64) + 1, 0, 1, 3),
        (0, 1, u64::MAX, 0, u32::MAX),
    ] {
        let project_limits = limits(v);
        assert_eq!(
            resolve_resource_policy_v1(ResourceRequestV1::ExplicitV1(project_limits)),
            Ok(ResolvedResourcePolicyV1 {
                profile: ResourceProfileV1::ExplicitV1,
                project_limits,
                effective_workers: v.4,
                adaptive: None,
            }),
        );
    }
}
