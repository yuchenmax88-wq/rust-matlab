# Numveris · 1.0.0-rc.1

**An offline scientific-computing and engineering workbench, built around a Rust numerical core.**

[English](README.md) · [简体中文](README.zh-CN.md) · [Releases](https://github.com/yuchenmax88-wq/rust-matlab/releases) · [Roadmap](docs/ROADMAP.md)

> Release candidate, not a stable release. Numveris is the preview name of RUAT/rust-matlab. Existing repository and CLI names remain unchanged. The RC label applies to the distribution; packaged executables retain compiled version 1.0.0.
> Development source after rc.1 may contain independently validated new capabilities; the downloadable rc.1 binaries remain unchanged. See [post-RC development](docs/POST_RC_DEVELOPMENT.md) for scope and verification.


## What you can do

- Run bounded native numerical scripts, real/complex matrix calculations and supported control models offline.
- Inspect supported circuit and signal-flow models, plots and revision-aware engineering data.
- Use the Windows native Compact Workbench or Linux native CLI. Both Linux distributions include the shared Compact Rust/WASM offline page.

## Verified scope

| Target | Verified candidate |
|---|---|
| Linux x86-64 GNU | Compact and Speed native CLI. Default: 623 passed, 0 failed, 2 ignored; 49/49 independent numerical acceptance checks. The separate optional MAT5 build: 627/0/2. Original identical native payloads passed 24 same-host relocation calls. Actual 22 fixed Node/WASM checks passed; real-browser validation remains outstanding. |
| Windows x64 | Compact CLI and Workbench. Original 12 native portable test suites passed. Two independent cold builds and official ZIP assemblies were byte-identical on the same host. The real 5 V RC workflow displayed 501 points and approximately 4.96631 V at 5 ms; the Workbench reported point checks passed, pinned reference unchecked. |

Download the matching archive from Releases, verify SHA-256, extract, and follow the bundled README. Windows users open RUAT.Workbench.exe. Speed is an alternative build profile, not a measured speed advantage.

## Limits
Native scripts are a bounded subset, not a general MATLAB interpreter. Default MAT4 covers finite dense two-dimensional real/complex binary64 arrays; default MAT5 is limited to uncompressed finite real double data. Separate extended MAT5 and limited compressed MAT7/SLX/FIG/MLX adapters are not bundled. Matrix, workspace, solver and viewer limits are distinct; current 10M-row stress test remains ignored. MATLAB same-device performance remains unmeasured. No full MATLAB/Simulink/Simscape equivalence or speed advantage is claimed.

See [Workspace](docs/WORKSPACE.md), [Roadmap](docs/ROADMAP.md) and [LICENSE](LICENSE). MIT and applicable third-party notices bundled. This RC retains the verified original A78 runtime payloads; the separately compiled new app-icon variant is not part of these packages.
