<p align="center">
  <img src="docs/assets/numveris-banner.svg" alt="Numveris: offline scientific computing and engineering simulation, Rust core" width="100%">
</p>

<h1 align="center">Numveris <sub>· formerly RUAT</sub></h1>

<p align="center">
  <strong>Open-source, offline scientific computing and engineering simulation.</strong><br>
  A Rust numerical core, a reproducible engineering workspace, and a path toward an independent MATLAB-like environment.
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> ·
  <a href="https://github.com/yuchenmax88-wq/rust-matlab/releases/tag/v1.0.0-rc.1">Download RC</a> ·
  <a href="docs/demo/README.md">Interactive demo</a> ·
  <a href="docs/ROADMAP.md">Roadmap</a> ·
  <a href="LICENSE">MIT license</a>
</p>

> **Release candidate: v1.0.0-rc.1.** Numveris (数理求真) is the new project identity; the repository and executable name `ruat` remain unchanged. The distributed RC is not a stable release and is not the same as the continually updated `main` branch. New development features do not retroactively change the RC binaries.

## Why Numveris?

Engineering calculations should be editable, inspectable, reproducible and usable without a hosted service. Numveris is an independent scientific-computing project that brings numerical scripts, control and physical models, engineering data, plotting and validation into one workflow.

The long-term ambition is a next-generation Rust scientific-computing platform: a credible open alternative for MATLAB, Simulink and Simscape workflows, pursuing stronger architecture and better measured efficiency wherever equivalent-workload evidence supports it. We build that capability incrementally, with independent numerical checks rather than relying on a proprietary runtime. See the [architecture gates](docs/ARCHITECTURE-GATES.md). The goal is not achieved merely by recognizing a file format, implementing a function name, or publishing a version number.

- **Offline by design:** local computation, project data and results; no account or cloud runtime required for the supported workflows.
- **Rust numerical core:** native computation and a shared WebAssembly core; the core currently has no external Cargo dependencies and forbids unsafe Rust.
- **Evidence-first:** explicitly bounded models, numerical diagnostics, raw outputs, reference checks and reproducible build records.
- **Engineering data matters:** versioned parameters, units, provenance, reviews and result export support repeatable calculations.

## See it in action

These are **genuine historical screenshots of the public v0.8.0 offline browser workspace**, preserved to demonstrate the existing workflow. They are not mockups, native Windows screenshots, or new RC interface captures.

| RC charging circuit · time-domain simulation | RC low-pass filter · frequency response |
| :---: | :---: |
| [![Public v0.8.0 browser workspace displaying a 501-point RC simulation](docs/demo/assets/workbench.jpg)](docs/demo/assets/workbench.jpg) | [![Public v0.8.0 browser workspace displaying a 101-point frequency response](docs/demo/assets/rc-frequency.jpg)](docs/demo/assets/rc-frequency.jpg) |
| 501 samples, 5 ms, final capacitor voltage ≈ 4.96631 V. | 101 frequency samples with a complex transfer function and gain plot. |

**[Launch the historical demo offline](docs/demo/README.md)** or [download its single-file HTML](docs/demo/RUAT.html?raw=1) and open it locally. [Screenshot provenance](docs/demo/PROVENANCE.md) identifies the exact public source and demonstration artifact. Get the RC distribution from Releases for the newer build.

## What the project covers

| Area | Current implemented scope (see linked contracts) |
| --- | --- |
| Numerical workspace | Finite real and complex matrices, indexing, arithmetic, linear solves, QR least squares, selected elementary functions, script evaluation and transactional workspace data. [Workspace](docs/WORKSPACE.md) |
| Signal and data analysis | Selected statistics, time-series/CSV inspection, interpolation, waveform exports, frequency response; post-RC source adds a bounded certified FFT/IFFT and explicit directional reductions. [Post-RC development](docs/POST_RC_DEVELOPMENT.md) |
| Control and signal graphs | Supported state-space/control calculations and typed, validated signal-flow graph models; bounded graph scheduling and native canvas. [Graph](docs/GRAPH.md) · [Native canvas](docs/NATIVE-CANVAS.md) |
| Physical circuits | Supported RLC, sources, selected controlled and nonlinear components and physical-model workflows using explicit equations and guarded MNA/DAE paths. Sparse paths are experimental and their covered cases remain explicitly bounded. [Physical model specification](docs/FORMAT.md) · [Sparse MNA research](docs/PHYSICS-SPARSE-FULL-MNA-P0.md) |
| Projects and engineering data | Parameter catalogs and revisions, units, source/review records, packaged projects, checks and machine-readable output. [Projects](docs/PROJECT.md) · [Foundation](docs/FOUNDATION.md) |
| File interoperability | Native MAT4 and limited MAT5/MDL/PRJ operations with separate opt-in adapters for specified MATLAB-related formats. Exchange is range- and format-limited, not general project execution. [Exchange](exchange/README.md) |
| Interfaces | Native CLI, Windows Compact Workbench, offline HTML with embedded Rust/WASM; plotting and result inspection on supported paths. [Windows packaging](docs/PORTABLE-WINDOWS.md) |

## New experimental native runtime (development source)

An explicitly enabled Rust compiler/VM path now connects shared column-major dense values, checked views and the ordinary F64 matrix backend. The experimental command does not replace `calc` or the published RC.

```sh
cargo build --locked --offline --release --features runtime-foundation-experimental --bin ruat
./target/release/ruat runtime-experimental --profile ordinary-f64-v1 examples/runtime_ordinary.rscript --result P
```

The example returns a typed, column-major result with exact raw binary64 words and a scoped computation receipt. [Experimental runtime guide](docs/runtime-foundation-experimental.md) · [Independent CLI validation](validation/runtime-foundation-experimental.py). This is a limited native-language preview, not arbitrary MATLAB execution, a speed benchmark, or a stable runtime API.

[Native execution-plan design and observed performance](docs/RUNTIME-NATIVE-PLAN.md) (fixed synthetic R5/R7 comparisons, not a MATLAB benchmark).

**2026-12-27 main-branch checkpoint (pinned `fa0c0aa`):** Linux default gate 699 passed, 0 failed, 2 ignored; 49/49 ideal numerical checks; all eight Windows/Linux CI jobs succeeded. [Independent acceptance and historical timed-binary binding](docs/NUMVERIS-NV00-EVIDENCE.md). This is not an RC rebuild, full language compatibility, or a comparative MATLAB performance claim.

## Architecture

![Conceptual overview: CLI, Windows workbench and offline WASM over the Rust numerical core, engineering records, outputs and separate bounded exchange](docs/assets/numveris-architecture.svg)

The numerical core is separated from the interfaces. Model and workspace formats have explicit contracts, limits and diagnostics; optional file-exchange adapters are isolated. The diagram is a conceptual overview, not a promise that every subsystem or front-end feature has complete parity.

## Getting started

### 1. Download a portable build

Open **[v1.0.0-rc.1 on GitHub Releases](https://github.com/yuchenmax88-wq/rust-matlab/releases/tag/v1.0.0-rc.1)**. Choose the appropriate archive, verify its SHA-256 against the supplied checksums, extract it and read the bundled instructions.

| Distribution | How to start |
| --- | --- |
| Windows x64 Compact | Open `RUAT.Workbench.exe`, or use the included native CLI. |
| Linux x86-64 GNU Compact | Use the native `ruat` CLI, or open the bundled offline page. |
| Linux x86-64 GNU Speed | Alternative native optimization profile, with the same Compact offline page. “Speed” is a configuration name, not a measured comparison against MATLAB. |

### 2. Build from source

With a Rust toolchain supporting edition 2024, run from the repository root:

```sh
cargo build --locked --offline --release --bin ruat
cargo test --locked --offline
```

To build the standalone offline workbench, install the WASM target once (the target download may require a connection), then:

```sh
rustup target add wasm32-unknown-unknown
cargo run --locked --offline --example offline
```

Open `target/RUAT.html`. The built file can be used offline.

### 3. Try two reproducible examples

```sh
# Complex RC frequency response and its workspace variables
./target/release/ruat calc examples/frequency.m

# Run a packaged RC project with its engineering checks
./target/release/ruat project projects/filter.ruat
```

On Windows, the native executable is `target\release\ruat.exe`. For a circuit text example, see the [public RLC demonstration](docs/demo/README.md#2-复算串联-rlc).

The repository also includes [examples](examples/), [sample projects](projects/), [format documentation](docs/FORMAT.md) and [validation fixtures](validation/).

## Verification, not marketing claims

| Evidence | Result |
| --- | --- |
| **Published RC: Linux x86-64** | Default 623 passed, 0 failed, 2 ignored; 49/49 independent numerical acceptance checks. Separate opt-in MAT5 build 627/0/2. Original same-host relocation calls passed; 22 fixed Node/WASM checks passed. |
| **Published RC: Windows x64** | Original 12 native portable suites passed; two independent cold builds and ZIP assemblies on the same host were byte-identical. Actual 5 V RC workflow displayed 501 points and ≈ 4.96631 V after 5 ms; workbench point checks passed, pinned reference unchecked. |
| **Post-RC main (2026-12-26)** | Verified source checkpoint [`833ce37`](https://github.com/yuchenmax88-wq/rust-matlab/commit/833ce376e4fa6edceb5907c3e425c7581f369a9a): Linux full quality gate 662 passed, 0 failed, 2 ignored; 49/49 independent acceptance checks; six Windows/Linux CI jobs passed. The actual embedded WASM/Node comparison included 17 FFT cases, 8,074 bitwise components and 7 refusals. |

[Release evidence](docs/RELEASE-1.0.0-rc.1.md) · [Acceptance criteria](docs/ACCEPTANCE.md) · [Development progress](docs/PROGRESS.md) · [Post-RC changes](docs/POST_RC_DEVELOPMENT.md)

The complete quality gate can be run with the required build tools and WASM target installed:

```sh
cargo run --locked --offline --example quality -- --full --no-bench
```

### Where we are not yet

- Native scripts and exchange formats cover declared subsets, not arbitrary MATLAB programs or universal Simulink/Simscape projects.
- The default native MAT4 path supports finite dense two-dimensional real/complex binary64 arrays; default native MAT5 supports uncompressed finite real double data. Separate extended MAT5 and bounded MAT7/SLX/FIG/MLX adapters are not included in the RC packages.
- Resource limits differ by matrix, workspace, solver and viewer. The 10-million-row stress case remains ignored; do not infer unlimited system size from selected scale experiments.
- Current RC real-browser qualification, a distributable current Windows screenshot, broad cross-platform desktop parity and same-device MATLAB performance comparisons remain outstanding.
- No full MATLAB/Simulink/Simscape replacement or speed advantage is claimed.

## Roadmap and contributing

The project is evolving from a verified numerical and engineering foundation toward more general solvers, richer native language/types, reusable block and physical models, broader interoperability, cross-platform interfaces and measured performance at scale. Release gates follow independent engineering scenarios and verifiable numerical outputs, not the number of functions or diagrams.

- [Architecture foundation and measurable gates](docs/ARCHITECTURE-GATES.md)
- [Long-term roadmap](docs/ROADMAP.md)
- [Replacement goals and acceptance gates](docs/REPLACEMENT-ROADMAP.md)
- [Full workflow replacement architecture and engineering gates](docs/NUMVERIS-ARCHITECTURE-AND-GATES.md)
- [MATLAB coverage inventory](docs/MATLAB-COVERAGE.md)
- [Open an issue](https://github.com/yuchenmax88-wq/rust-matlab/issues) with a minimal reproducible example, expected result, platform and source/release version.

## License

[MIT](LICENSE). Applicable third-party notices are included with distributed packages. Numveris is an independent project and is not affiliated with MathWorks. MATLAB, Simulink and Simscape are mentioned solely as interoperability and capability references.
