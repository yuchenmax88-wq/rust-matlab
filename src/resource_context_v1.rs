//! Experimental, platform-neutral resource policy resolution.
//!
//! Facts are caller-supplied observations, not OS probes or admission guarantees.
//! Project ceilings and observed additional headroom remain separate dimensions.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceLimitsV1 {
    pub resident_bytes: u64,
    pub work_credits: u128,
    pub payload_bytes: u64,
    pub disk_bytes: u64,
    pub workers: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceProfileV1 {
    LegacyV1,
    ExplicitV1,
    AdaptiveLocalV1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceFactV1<T> {
    Known(T),
    NotApplicable,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvironmentFactsV1 {
    pub observation_id: u64,
    pub address_remaining: ResourceFactV1<u64>,
    pub process_group_remaining: ResourceFactV1<u64>,
    pub commit_remaining: ResourceFactV1<u64>,
    pub physical_available: ResourceFactV1<u64>,
    pub disk_available: ResourceFactV1<u64>,
    pub workers_available: ResourceFactV1<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceRequestV1 {
    LegacyV1,
    ExplicitV1(ResourceLimitsV1),
    AdaptiveLocalV1 {
        ceilings: ResourceLimitsV1,
        host_headroom: u64,
        disk_headroom: u64,
        facts: EnvironmentFactsV1,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObservedHeadroomV1 {
    pub minimum_remaining: u64,
    pub requested_headroom: u64,
    pub applied_headroom: u64,
    pub additional_bytes: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdaptiveResolutionV1 {
    pub facts: EnvironmentFactsV1,
    pub host: ObservedHeadroomV1,
    /// Limiting ties: address (bit 0), process/group (1), commit (2), physical (3).
    pub host_limiting_mask: u8,
    /// None means the caller disabled disk, not unlimited disk.
    pub disk: Option<ObservedHeadroomV1>,
    pub requested_disk_headroom: u64,
    /// None means the caller disabled workers, not unlimited workers.
    pub workers_available: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolvedResourcePolicyV1 {
    pub profile: ResourceProfileV1,
    /// Exact caller ceilings (or the legacy common-factor tuple).
    pub project_limits: ResourceLimitsV1,
    pub effective_workers: u32,
    pub adaptive: Option<AdaptiveResolutionV1>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceFactKindV1 {
    AddressRemaining,
    ProcessGroupRemaining,
    CommitRemaining,
    PhysicalAvailable,
    DiskAvailable,
    WorkersAvailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourcePolicyErrorCodeV1 {
    UnknownFact,
    RequiredFactNotApplicable,
    NoApplicableHostFact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourcePolicyErrorV1 {
    pub code: ResourcePolicyErrorCodeV1,
    pub fact: Option<ResourceFactKindV1>,
}

pub const LEGACY_COMMON_FACTOR_LIMITS_V1: ResourceLimitsV1 = ResourceLimitsV1 {
    resident_bytes: 8_388_608,
    work_credits: 40_000_000,
    payload_bytes: 16_777_216,
    disk_bytes: 0,
    workers: 1,
};

fn required_fact<T>(
    fact: ResourceFactV1<T>,
    kind: ResourceFactKindV1,
) -> Result<T, ResourcePolicyErrorV1> {
    match fact {
        ResourceFactV1::Known(value) => Ok(value),
        ResourceFactV1::Unknown => Err(ResourcePolicyErrorV1 {
            code: ResourcePolicyErrorCodeV1::UnknownFact,
            fact: Some(kind),
        }),
        ResourceFactV1::NotApplicable => Err(ResourcePolicyErrorV1 {
            code: ResourcePolicyErrorCodeV1::RequiredFactNotApplicable,
            fact: Some(kind),
        }),
    }
}

fn observed_headroom(minimum_remaining: u64, requested_headroom: u64) -> ObservedHeadroomV1 {
    let applied_headroom = requested_headroom.min(minimum_remaining);
    // By construction the applied amount cannot exceed remaining capacity.
    let additional_bytes = minimum_remaining - applied_headroom;
    ObservedHeadroomV1 {
        minimum_remaining,
        requested_headroom,
        applied_headroom,
        additional_bytes,
    }
}

fn host_minimum(facts: EnvironmentFactsV1) -> Result<(u64, u8), ResourcePolicyErrorV1> {
    // The order determines first failure, and the mask records every minimum tie.
    let host_facts = [
        (
            facts.address_remaining,
            ResourceFactKindV1::AddressRemaining,
            1_u8,
        ),
        (
            facts.process_group_remaining,
            ResourceFactKindV1::ProcessGroupRemaining,
            2,
        ),
        (
            facts.commit_remaining,
            ResourceFactKindV1::CommitRemaining,
            4,
        ),
        (
            facts.physical_available,
            ResourceFactKindV1::PhysicalAvailable,
            8,
        ),
    ];
    let mut minimum = u64::MAX;
    let mut mask = 0_u8;
    for (fact, kind, bit) in host_facts {
        match fact {
            ResourceFactV1::NotApplicable => {}
            ResourceFactV1::Unknown => {
                return Err(ResourcePolicyErrorV1 {
                    code: ResourcePolicyErrorCodeV1::UnknownFact,
                    fact: Some(kind),
                });
            }
            ResourceFactV1::Known(value) => {
                if value < minimum {
                    minimum = value;
                    mask = bit;
                } else if value == minimum {
                    mask |= bit;
                }
            }
        }
    }
    // The mask, not the value of minimum, distinguishes no applicable facts.
    if mask == 0 {
        return Err(ResourcePolicyErrorV1 {
            code: ResourcePolicyErrorCodeV1::NoApplicableHostFact,
            fact: None,
        });
    }
    Ok((minimum, mask))
}

/// Resolves finite policy values without allocation, probing, or resource admission.
pub fn resolve_resource_policy_v1(
    request: ResourceRequestV1,
) -> Result<ResolvedResourcePolicyV1, ResourcePolicyErrorV1> {
    match request {
        ResourceRequestV1::LegacyV1 => Ok(ResolvedResourcePolicyV1 {
            profile: ResourceProfileV1::LegacyV1,
            project_limits: LEGACY_COMMON_FACTOR_LIMITS_V1,
            effective_workers: LEGACY_COMMON_FACTOR_LIMITS_V1.workers,
            adaptive: None,
        }),
        ResourceRequestV1::ExplicitV1(limits) => Ok(ResolvedResourcePolicyV1 {
            profile: ResourceProfileV1::ExplicitV1,
            project_limits: limits,
            effective_workers: limits.workers,
            adaptive: None,
        }),
        ResourceRequestV1::AdaptiveLocalV1 {
            ceilings,
            host_headroom,
            disk_headroom,
            facts,
        } => {
            let (minimum, host_limiting_mask) = host_minimum(facts)?;
            let disk_available = if ceilings.disk_bytes == 0 {
                None
            } else {
                Some(required_fact(
                    facts.disk_available,
                    ResourceFactKindV1::DiskAvailable,
                )?)
            };
            let workers_available = if ceilings.workers == 0 {
                None
            } else {
                Some(required_fact(
                    facts.workers_available,
                    ResourceFactKindV1::WorkersAvailable,
                )?)
            };
            let effective_workers =
                workers_available.map_or(0, |known| ceilings.workers.min(known));
            Ok(ResolvedResourcePolicyV1 {
                profile: ResourceProfileV1::AdaptiveLocalV1,
                project_limits: ceilings,
                effective_workers,
                adaptive: Some(AdaptiveResolutionV1 {
                    facts,
                    host: observed_headroom(minimum, host_headroom),
                    host_limiting_mask,
                    disk: disk_available.map(|known| observed_headroom(known, disk_headroom)),
                    requested_disk_headroom: disk_headroom,
                    workers_available,
                }),
            })
        }
    }
}

#[cfg(test)]
#[path = "policy-reference-tests.rs"]
mod policy_reference_tests;

pub mod ledger_v1;

#[cfg(feature = "runtime-linux-resource-observation-experimental")]
pub mod linux_observation_v1;
