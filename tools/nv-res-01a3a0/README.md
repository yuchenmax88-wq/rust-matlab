# Independent Linux partial-observation fixtures

This directory contains synthetic proc-format inputs and a literal expected-report oracle. It contains no captured proc files or machine-specific mount paths. The actual observation test is a separate integration test and emits only typed numerical facts/reasons.

## Regenerate

From the repository root:

```sh
python3 tools/nv-res-01a3a0/generate_fixtures.py /tmp/nv-probe-fixtures.json
cmp /tmp/nv-probe-fixtures.json tools/nv-res-01a3a0/fixtures.json
python3 tools/nv-res-01a3a0/render_child.py tools/nv-res-01a3a0/fixtures.json /tmp/nv-probe-child.rs
rustfmt --edition 2024 /tmp/nv-probe-child.rs
cmp /tmp/nv-probe-child.rs src/resource_context_v1/linux_observation_v1/linux/independent_prereg.rs
```

The child is registered inside the existing Linux implementation module with `#[cfg(test)] mod independent_prereg;`. Its 43 literal cases call the bounded reader with synthetic inputs and compare the complete typed report. The independent Rust test fixture observes read order and exact read refusal behavior. No positive cgroup coverage is claimed.

## Run

```sh
cargo test --locked --offline --features runtime-linux-resource-observation-experimental independent_43_literal_proc_cases
cargo test --locked --offline --features runtime-linux-resource-observation-experimental --test nv_res_01a3a0_linux_probe
```

On Linux, the actual fixed-path test checks the partial report and strict-adaptive refusal. The effective group, disk and worker dimensions intentionally remain Unknown/UnsupportedProvider, independent of the standard-library worker hint. External observed values are time-dependent and must not be compared to a frozen hardware number. On non-Linux targets, the public test checks typed UnsupportedPlatform with entry cancellation precedence. No actual cgroup parser, context refresh, automatic resource enlargement or numerical scale claim is covered.
