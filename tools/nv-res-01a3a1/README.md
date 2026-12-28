# NV-RES-01a3a1 independent hierarchy tests
The literal 87-case synthetic oracle is generated from an independently frozen spec. No real system paths or process IDs are in fixture data. The two Rust source files are intended for private child test registration in the hierarchy implementation module, not public API injection.

Copy source/test paths as provided; append exactly the following to the hierarchy implementation file:
```rust
#[cfg(test)]
mod independent_hierarchy;
```
The generated cases.rs is included from the child. Do not register it as an independent module. The external test is feature-gated and Linux-only. No test requires privilege, writes host configuration, or changes cgroup membership. Public actual test independently observes only cgroup2 mount count and bounded numerical facts/reasons.

Regenerate:
```sh
python tools/nv-res-01a3a1/generate_fixtures.py tools/nv-res-01a3a1/fixtures.json
python tools/nv-res-01a3a1/render_cases.py tools/nv-res-01a3a1/fixtures.json src/resource_context_v1/linux_observation_v1/linux/hierarchy_v1/cases.rs
```
The first command reproduces frozen bytes (SHA a72ea5bdfe4894b5844ef60c0c2a3e1873a9d9e94eaa8749a1381c4b69ba81b9); second maps literal synthetic data to Rust structures. Actual production R2 SHA e14b9ca25e6b24926c0a98a0d542fc2addf33c9660871a5fa20084e7c9c5218f before test registration.

Run the runtime-linux-resource-observation-experimental feature on Linux with the existing project harness. Mock synthetic success does not establish real full-root capability. Real no-visible-mount branch is deliberately fail-closed. No hardware admission or solver scaling claim.
