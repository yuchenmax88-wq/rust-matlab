# Numveris / RUAT · Architecture and engineering gates for full workflow replacement

**Current controlling decision · 2026-12-28 23:04 China time.** The historical release is abandoned as a support and compatibility target. The [single-engine replacement decision](NUMVERIS-SINGLE-ENGINE-DECISION.md) supersedes the older baseline instructions below about preserving legacy APIs, exact artifacts, tariffs, polling counts, or old behavior merely for compatibility. The current typed runtime, exposed through the real user entry points, efficient ordinary arithmetic as default, optional certified profiles, actual resource admission and one model/GUI protocol are targets, not claims of complete implementation. Historical evidence remains relevant only for mathematical, semantic and safety invariants that apply to the new architecture.

**2026-12-28 scale architecture update.** [Hardware-adaptive resource and scale architecture](NUMVERIS-ADAPTIVE-RESOURCE-ARCHITECTURE.md) is the follow-on design for removing arbitrary historical size ceilings without weakening prior numerical and resource contracts.

English | [简体中文](NUMVERIS-ARCHITECTURE-AND-GATES.zh-CN.md)

**Independently reviewed planning baseline 1 · 2026-12-27 UTC · documentation only · not a product release or capability qualification**

Baseline [main at fa0c0aa0379f1237b763de01a59b91e15df46ea6](https://github.com/yuchenmax88-wq/rust-matlab/commit/fa0c0aa0379f1237b763de01a59b91e15df46ea6). Numveris is the project identity, `ruat` the crate and executable. The [published prerelease](https://github.com/yuchenmax88-wq/rust-matlab/releases/tag/v1.0.0-rc.1) remains separate. All new interfaces, budgets and gates are proposals. Existing runnable checks appear in section 10.

**Decision requested.** Preserve working engineering paths. Prioritize a user-visible transaction across storage, compiler and project boundaries. Share a native array, update a slice while preserving a saved alias, apply a sparse operator and reopen the result on another machine. Leave `calc`, arithmetic defaults, file versions and distributions unchanged pending separate decisions.

**Reading guide.** Check the baseline in 1, choose a scenario in 2, inspect its contracts in 3–6 and its gates in 7–8. Section 9 assesses upstream choices. Section 10 reproduces existing evidence. Sections 11–12 define agent duties, recovery and the first work orders. Both editions use identical IDs.

[1 Audit](#1-audit-of-the-pinned-revision) · [2 Ledger](#2-rolling-replacement-ledger) · [3 Execution](#3-one-value-and-execution-contract) · [4 Numerics](#4-numerical-engines-and-accuracy-profiles--f3) · [5 Simulation](#5-shared-model-execution-and-physical-networks--f4) · [6 Migration](#6-files-offline-workspace-and-extensions--f5)

[7 Acceptance](#7-independent-acceptance-designs) · [8 Resources](#8-hardware-resources-and-comparable-performance--f6) · [9 Upstreams](#9-upstream-review-and-dependency-policy) · [10 Replay](#10-replaying-the-r7-evidence) · [11 Oversight](#11-engineering-oversight-and-agent-protocol) · [12 Roadmap](#12-rolling-delivery-and-decisions-for-review)

## 1. Audit of the pinned revision

A result is local to its source tree, binary, entry point, input, oracle, accuracy profile and platform. This review examined the linked sources, CI logs and public records and recalculated timing summaries. It did not rebuild the product, rerun CI, operate a desktop or use a licensed commercial solver. Source inspection alone earns at most I. This subsystem review cannot certify every path.

| Evidence | Finding and action |
|---|---|
| [README.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/README.md) · [README.zh-CN.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/README.zh-CN.md) · [RELEASE-1.0.0-rc.1.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/RELEASE-1.0.0-rc.1.md) | The English verification table cites `833ce37` and 662 Linux passes. RC Linux reported 623/0/2 and 49 checks. Preserve RC hashes and historical v0.8 browser images with their dates. Add a dated main checkpoint separately after review. |
| [PROGRESS.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/PROGRESS.md) · [RUNTIME-NATIVE-PLAN.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/RUNTIME-NATIVE-PLAN.md) | Two push workflows give eight successful Windows/Linux jobs. Linux default 699/0/2, 49/49 ideal checks. R7 recorded 2.055463× over R5 for the three-square same-host synthetic CLI metric. No MATLAB, kernel-only or memory conclusion. See 10 for the binary identity gap. |
| [AGENTS.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/AGENTS.md) · [REPLACEMENT-ROADMAP.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/REPLACEMENT-ROADMAP.md) · [ARCHITECTURE-GATES.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/ARCHITECTURE-GATES.md) | Today’s file-exchange boundary and std-only core stand. Review an explicit amendment before admitting a future MATLAB frontend or optional backend. Preserve native language primacy, Rust reference execution and local operation. Experimental inclusion cannot change defaults. |
| [ROADMAP.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/ROADMAP.md) · [MATLAB-COVERAGE.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/MATLAB-COVERAGE.md) · [PARITY.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/PARITY.md) | Retain the first two project loops and V0.9–V2 themes as backlog. Version and function counts cannot close gates. The early parity table predates the Windows canvas. Its three-script external comparison remains open pending fresh artifacts. |

### 1.1 The numerical and language paths

| Inspected path | Implemented scope | First gap |
|---|---|---|
| [Cargo.toml](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/Cargo.toml) · [lib.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/lib.rs) · [main.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/main.rs#L308-L317) | Edition 2024, no external Cargo deps in core, unsafe forbidden. Release uses size optimization and LTO, release-speed uses opt-level 3. Runtime and two MAT5 features are distinct. | Give each artifact a feature manifest. Keep files, adapters, accelerators and GUI outside pure computation. Cargo optimization and arithmetic are independent. |
| [workspace.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/workspace.rs#L55-L94) · [numeric.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/numeric.rs) · [matrix.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/matrix.rs#L1-L48) · [WORKSPACE.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/WORKSPACE.md) | `Workspace::eval` clones state and evaluates statements directly, 128 KiB and 512 statements. Finite nonempty row-major real or paired real/imaginary matrices expose one-based column order. | Convert by meaning. Differentially test legacy JSON row order and native column order. Replace whole-session copying with staged writes only after rollback proof. |
| [value_foundation.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/value_foundation.rs#L82-L126) · [DenseStorage](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/value_foundation.rs#L334-L338) · [value_views.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/value_views.rs#L170-L269) · [write_word](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/value_views.rs#L397-L440) | Private rank 0–8, zero-length axes, dtype tags, native F64 or wire buffers, signed strides and shared storage. Permutation, transpose, broadcast and the tested COW write helper have test-only boundaries. | Expose reviewed typed writes, negative and zero strides, sharing and copy receipts. The internal C64 tag uses two 8-byte lanes. Name component widths explicitly in public schemas. |
| [sparse.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/sparse.rs#L34-L77) · [Csc](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/value_foundation.rs#L715-L785) · [Op](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_foundation.rs#L521-L549) | CSR sorts triplets, sums duplicates and drops exact zeros. Private F64 CSC requires strictly increasing row indices per column and tracks raw words. MakeCsc and Spmv opcodes exist. | Specify structural zeros and duplicate semantics across conversions. Do not route to dense workspace or advertise these opcodes as CLI coverage. |
| [compiler](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_foundation.rs#L1059-L1153) · [control](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_foundation.rs#L1533-L1548) · [views_runtime.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_foundation/views_runtime.rs#L621-L679) · [runtime_experimental_cli.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_experimental_cli.rs) | Span AST, typed register plan, private consistency seal and verifier. Fresh session, nonempty finite rank-2 real F64 results, literals, names, limited indexing and explicit GEMM. Branch prototype is test-only. CLI creates a false cancellation flag. | No general public HIR, call frames, sparse CLI, session rebind or host cancel delivery on this path. Preserve plan v4 and schema 1 within this scope. The digest cannot authorize foreign IR. |
| [contraction.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/matrix/contraction.rs) · [f3_backend.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/matrix/f3_backend.rs) · [f3_ordinary.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/matrix/f3_ordinary.rs#L255-L315) · [fft.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/fft.rs) | Legacy matrix contractions round once. A blocked exact prototype is test-only. R7 typed GEMM uses ordinary separate products and sums. Certified FFT accepts powers of two through 1024 on supported vectors. | Split accuracy contracts and dispatch. No general arbitrary-length FFT, factor cache or portable performance result follows. Preserve diagnostic paths for extreme input. |

### 1.2 Engineering, exchange and interfaces

| Inspected path | Keep | Missing proof or integration |
|---|---|---|
| [units.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/units.rs#L1-L32) · [expression.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/expression.rs) · [mod.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/graph/mod.rs#L31-L75) · [GRAPH.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/GRAPH.md) | Seven SI integer exponents, scale and offset, typed ports, extra angle and cycle semantics. | Share quantity kind and affine rules across files, language, ports and solvers. Equal SI exponents cannot by themselves distinguish energy and torque. |
| [schedule](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/graph/mod.rs#L155-L197) · [GraphSession](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/graph/runtime.rs#L737-L885) · [subsystem.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/graph_document/subsystem.rs) · [ode.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/ode.rs#L1-L22) | Deterministic direct dependency schedule, calendar, guards, stepping and one-layer subsystem probe. ODE choices include RK45, backward and BDF2 alongside explicit methods. | Version hierarchy, instance state, direct-loop solution, event iteration, statecharts and continuous/discrete rollback. A solver enum cannot prove DAE coverage. |
| [physics.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/physics.rs#L902-L939) · [Device](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/physics/unified.rs#L33-L73) · [NewtonBackend](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/physics/unified.rs#L167-L205) · [JacobianStamps](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/physics/unified.rs#L1165-L1173) · [PHYSICS-SPARSE-FULL-MNA-P0.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/PHYSICS-SPARSE-FULL-MNA-P0.md) | Mode-specific dispatch coexists with shared RLC, controlled source, diode, NPN and scheduled-switch machinery. Dense default and experimental sparse corrections can share a nonlinear loop. The sparse static CCVS extension admits a bounded sensor topology. | Convert validated device by device to common residual, initialization and event contracts. Distinguish static CCVS from transient full-network sparse coverage. No arbitrary device combinations inferred. |
| [sampled_feedback.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/engineering_project/sampled_feedback.rs) · [feedback.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/physics/unified/feedback.rs) · [v12](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/G3_SAMPLED_HYBRID_MULTIRATE.md) · [v13](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/G3_SAMPLED_BRANCH_READINGS.md) | Phase-zero holds, prescheduled switches and Shockley branches. v13 adds directed resistor current read on the accepted left state. Discrete BE references report 18 package variants and 2,712 unique rows per cited study. | Preserve left sample vs instantaneous right value. Repeat with a historical rejection baseline, continuous convergence, event localization and physically measured data separately. |
| [exchange.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/exchange.rs) · [typed.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/exchange/mat5/typed.rs) · [mdl.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/exchange/mdl.rs) · [prj_definition.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/exchange/prj_definition.rs) · [mlx_headers.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/exchange/mlx_headers.rs) · [exchange](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/exchange/README.md) | Restricted MAT4/MAT5, optional typed extraction, inert MDL projection, limited PRJ and MLX header inspection. Standalone compressed, SLX, FIG and MLX paths. | Keep import, extraction and native computation separate. Six SLX, two FIG and one MLX authentic witness tests are ignored by the documented legacy adapter gate. Replace no missing evidence with synthetic passes. |
| [mod.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/engineering_project/mod.rs) · [storage.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/engineering_project/storage.rs) · [database.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/database.rs) · [data.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/data.rs) · [NATIVE-CANVAS.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/NATIVE-CANVAS.md) · [V07-ACCEPTANCE.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/V07-ACCEPTANCE.md) · [bridge.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/ui/bridge.rs) | Revisioned project data, evidence detachment, new destinations, streamed inspection, Windows editing, historical one-layer qualification, offline WASM. | Keep unsupported attachments intact and drafts distinct from execution. Prove fresh installs, native GUI and CLI replay on every claimed OS. Browser and Node need separate evidence. |

## 2. Rolling replacement ledger

**Unit of evidence.** Record one row per product and release/update × task × feature or block × operation and direction × format revision × input class and limits × platform/ABI × backend/profile × frontend. Attach source URL and retrieval date, prerequisites, owner, business impact, native path and switches, initial state, input hash and rights, observable outputs/effects, reference version, tolerance, rejection behavior, budget, command, build hashes, logs, independent verdict, expiry and next blocker. Preserve previous revisions and link every changed row to the decision that changed it.

| Code | Admission rule |
|---|---|
| ? | Uninventoried or evidence missing. Keep open even when the vendor implementation is inaccessible. |
| U | Unsupported for the stated entry. Record explicit diagnostic or limitation. A verified refusal can pass its negative test only. |
| P | Planned, linked to prerequisites and an exit case. No availability implied. |
| I | Implemented in the named scope, including a private prototype if so marked. Evidence incomplete for the exact row. |
| V | Measured pass with inspectable input, command, reference, observed result and environment. Retain scope qualifiers such as synthetic, historical, native or hardware. |

A parent with mixed child states is *partial*. Do not average them. Track **blocked / failed / stale** alongside the state. Reopen affected V rows on changed dependencies, oracle, compiler/ABI, options, device, license or format. Retain the historical V, put the new combination at I or ?. A failing formerly supported task blocks promotion of the affected capability.

### 2.1 Version and coverage control

Use [product families](https://www.mathworks.com/products/alphabetical.html), [MATLAB reference](https://www.mathworks.com/help/matlab/referencelist.html), [Simulink](https://www.mathworks.com/help/simulink/) and [Simscape](https://www.mathworks.com/help/simscape/) as discovery sources. Snapshot only permissible metadata and links. Generate a second inventory from consented project dependency graphs, including tools called indirectly, masks, callbacks, models, hardware and undocumented extensions. Reconcile both inventories in both directions. A product with no mapped scenario stays ?. An unknown user dependency gets a row even when absent from the catalog.

Use R2024b as the first **proposed** external comparison family for the existing witness lineage, with exact [release/update](https://www.mathworks.com/help/matlab/ref/matlabrelease.html) and installed toolbox versions recorded on the authorized host. Use [archives](https://www.mathworks.com/help/doc-archives.html) and [release changes](https://www.mathworks.com/help/matlab/release-notes.html) to open a distinct row for each legacy or newer behavior. Do not assign current web text to an older release. Diff the inventory at each vendor release and each candidate freeze. Record additions, changes, deprecations, removals and unmapped entries.

### 2.2 Scenario matrix and owner queue

Each row is a **family to expand**. State refers only to the named observation on the left. The last column is a future exit test. A gate number is an architecture dependency, never evidence of completion.

| ID · gates | Present scope | Next user task and decisive check |
|---|---|---|
| A01 · F1/2 | V R7 dense example, I private views, U public N-D mutation | Slice a 3-D complex sensor cube, alias, update and roll back. Check shape, dtype, bits, ownership and bytes copied against case A. |
| A02 · F1/2/3 | V Linux synthetic opt-in sparse construction/apply and mixed CSC host (A02-01/02); U mixed CSC construction, indexed mutation and factorization | Build a sensor incidence matrix with duplicates, apply it and persist. Check independent coordinates, fill, duplicate policy and absence of dense allocation in case B. |
| A03 · F2/5 | V bounded shared branch, repeat, function and opt-in host; I `calc` subset; P separate .m frontend | Run an unchanged multi-file project with functions, closures, classes, path conflicts, exceptions and debugger. Compare every observation in case C. |
| A04 · F3/6 | V opt-in ordinary native [LU](NV-A04-01-LU.md), [CPQR](NV-A04-02-QR.md) and [SPD Cholesky](NV-A04-03A-CHOLESKY.md), [explicit common tagged factor dispatch](NV-A04-03B-DISPATCH.md), Linux private [normalized triangular application](NV-A04-04A-NORMALIZED-CHOLESKY.md); I prior guarded solves/CG; V Linux [heuristic SPD one-norm condition estimate](NV-A04-04B-CONDITION.md), V Linux private [LU inverse and transpose actions](NV-A04-04C1-LU-ACTIONS.md), U LU/QR/general condition estimation, rank-deficient QR/SVD and general sparse factorization | Reuse explicit factors in calibration and diffusion, discriminate deficient or indefinite inputs, export/reopen and refit. Independently check residual, rank, conditioning, accuracy and scale in D; incomplete workloads remain open. |
| A05 · F3/6 | V fixed WASM/native FFT comparison, U general lengths on this path | Inspect vibration signals from raw samples to spectrum and report. Check prime lengths, inverse, leakage and timestamp gaps against E. |
| A06 · F4 | V ideal graph suite, I one-layer prototype | Reuse a masked, variant controller in nested instances with independent delays and multi-rate buses. Check expansion, state isolation and event order in F. |
| A07 · F3/4 | I shared stamps and bounded sparse modes | Simulate one RLC, controlled-source, diode and switching network. Independently recompute residuals, energy, events and convergence in G. |
| A08 · F4/6 | I v12/v13 sampled binding, P general hybrid | Couple controller, motor, load, thermal loss and fault. Compare discrete clocks, left/right signals, state restart and physical balance in F–H. |
| A09 · F1/5 | I bounded codecs, V synthetic MAT7 CI subset, ? genuine round trip | Import external typed sparse data, edit a supported model and write a new file. Open in both products, compare dependencies, values and loss manifest in J. |
| A10 · F2/5/6 | I workspace, engineering review, streaming and plots | Read a large temperature survey, clean gaps, revise a parameter, inspect 2-D/3-D plots, export a report, relocate and rerun under case K. |
| A11 · F5/6 | V historical Windows slice, ? current three-desktop replay | Edit, debug, undo, crash-recover, package and reopen offline with native UI and same-package CLI. Check accessible input and reproducible values in K. |
| A12 · F5/6 | P extension and deployment lifecycle, ? device evidence | Install an offline toolbox, call from two languages, exchange an FMU, generate target code and replay on hardware. Apply separate gates in L. |

### 2.3 Domain expansion register

Start proposed tasks at P, unmapped products at ?. Split each product, block library, solver option, authoring API, UI action, file type, hardware support package and deployment output into child rows. Include defaults, overloads, invalid inputs, state and help. For each workflow, add an unmodified project and a withheld variant to the synthetic fixture. No completeness percentage is available.

| Queue | Capability families | Required observation |
|---|---|---|
| D01 · A01–04 | Language, arrays, heterogeneous data, calendars, containers, classes, handles, scripts, projects, interactive and batch tools | Migrate a package with name collisions and saved state. Check scope, dispatch, aliasing and diagnostics. |
| D02 · A04 | Dense/sparse algebra, special functions, interpolation, integration, ODE, DAE, delay, boundary value and PDE, meshes, symbolic and automatic differentiation | Refine a heat mesh until flux and error converge. Verify analytic derivatives, symbolic assumptions and singular boundaries. |
| D03 · A04/10 | Linear, quadratic, nonlinear, integer and global optimization, fitting, uncertainty, statistics, random streams and experiment design | Check feasibility, KKT residual or certified bound and gap, held-out prediction, interval coverage and seed behavior. |
| D04 · A04/12 | Machine learning, deep learning, reinforcement, fuzzy rules, text, predictive maintenance and model deployment | Train and reload a fault classifier with frozen splits. Check calibration, inference tensors, reproducibility bands and resource use. |
| D05 · A05 | DSP, audio, wavelets, time-frequency, filters, streaming, sampling and fixed point | Process multichannel data in uneven chunks. Check gain, phase, latency, continuity and saturation. |
| D06 · A05/12 | Wired/wireless, cellular, WLAN, Bluetooth, satellite, antennas, RF, phased arrays, radar, mixed signal, signal integrity and SerDes | Replay an authorized baseband capture or synthetic link. Check synchronization, EVM, error-rate intervals and calibrated spectra. |
| D07 · A10/12 | Image/video acquisition and processing, medical imaging, machine vision, visual inspection, point clouds and 3-D reconstruction | Reopen a calibrated inspection dataset. Check geometry, metadata, region masks, transforms and latency. |
| D08 · A06/08 | Identification, linearization, PID, robust control, MPC, tuning and model-based calibration | Identify a plant, tune under constraints, inject a disturbance. Check margins, response, saturation and sample times. |
| D09 · A06/12 | Block libraries, programmatic authoring, routing, buses, variable sizes, model references, masks, variants, dictionaries, statecharts and discrete-event entities | Reorder definitions and compare parallel state priority, temporal logic, queue ties, resource waits, callbacks and transitions. |
| D10 · A07/08 | Electrical, three-phase power, magnetic, electronics, conversion, drives, batteries, thermal networks and faults | Match converter ripple, torque and cell charge/heat balance including switching and parameter validity. |
| D11 · A07/08 | Translation, rotation, position, driveline, multibody, contact, isothermal and thermal liquids, gas, moist air, two-phase flows, legacy hydraulic/pneumatic migration and custom domains | Check constraint drift, impact events, mass, momentum, enthalpy, property ranges and out-of-domain refusal. |
| D12 · A06/08/12 | Robotics, ROS, navigation, mapping, fusion, tracking, aerospace, UAV, vehicle dynamics, powertrain, road scenes and driving simulation | Replay a timestamped route with sensor loss. Compare frames, localization error, scenario events and network timing. |
| D13 · A04/10 | Finance, instruments, risk, econometrics and feeds, life-science data formats and quantitative models | Use public or synthetic tables. Check conventions, units, joins, missing data and fitted outputs. Register restricted feeds separately. |
| D14 · A09–12 | Scientific data, HDF5, NetCDF, spreadsheets, databases, streaming, instruments, industrial communication, acquisition, vehicle networks, IoT and hardware | Record, disconnect, reconnect, replay. Check timestamps, packet loss, fidelity, ownership and recovery. |
| D15 · A10/11 | Graphics objects, animation, 2-D/3-D interaction, live documents, apps, reports, localization, accessibility, teaching, tests, profiling, Git and help | Build an app from a notebook, debug, package and run by keyboard on another host. Verify plot data, export and accessibility tree. |
| D16 · A06/12 | Architecture, requirements, traceability, coverage, model checks, fault injection, static analysis, regulated process evidence | Trace one changed requirement through model and generated code to failed tests. Preserve review trails. Qualification and certification require separate authority. |
| D17 · A12 | Embedded C/C++, AUTOSAR, DDS, real-time, PLC, HDL, FPGA, SoC, GPU code and verification | Compare host, target and hardware traces for overflow, timing, reset, memory and deadlines. Separate board and toolchain rows. |
| D18 · A11/12 | Parallel workers, GPU, clusters, compiled apps, SDKs, production and web deployment, collaboration, online teaching, optional assistants and automation | Replay a local job after worker or network failure. Verify resume, permission and isolation. Mark inherently connected capabilities. |

## 3. One value and execution contract

### 3.1 Value, layout and writes · F1

**Descriptor.** Separate logical class, element type, complex component width, shape, unit, quantity kind, missingness and device from physical storage. A dense view holds a stable allocation identity and generation, element offset, signed element strides, logical extents, planes and access rights. Track length separately from capacity. Never expose Rust object layout, addresses or compiler-private opcodes as file ABI. Use versioned endian-tagged, length-checked records. Rank 8 can remain an inline optimization. Larger ranks need a checked dynamic path and a metadata budget. Distinguish internal rank-0 scalar, language 1×1, 1×0, 0×1 and 0×N×M. Compatibility adapters specify trailing singleton elision.

**Address proof.** Convert language indices once to checked zero-based coordinates. For nonempty arrays calculate `dᵢ=(nᵢ−1)sᵢ` in checked wide arithmetic. Require `0 ≤ offset + Σmin(0,dᵢ)` and `offset + Σmax(0,dᵢ) < length` for each plane. Check byte scaling and host addressability separately. Empty views require no dereference. Logical iteration increments the first axis fastest. Transpose changes strides, conjugate transpose also conjugates values. A reshape must prove the new linear traversal or charge an explicit pack. Broadcast singleton axes by zero stride only for reads. Prove injectivity before in-place writes. An interval in bounds alone cannot prove that.

**Write transaction.** Freeze all RHS reads and indices before assigning. Pin old generations for snapshots, views, debugger and foreign borrows. Write in place only for exclusive, nonoverlapping, writable storage with a proven no-failure tail or undo log. Otherwise detach the logical destination once, including expansion of repeated view addresses. Stage duplicate-index assignments in the defined order. Preserve unrelated buffers. Commit aliases, metadata, results and receipts together. Allocation, quota, type or cancellation failure discards staged state. Instrument actual detach sizes, allocation identities, high-water capacities, packs and retained parents. Snapshot a tiny view of a huge parent only after comparing retention and copy cost.

**Promotion and loss.** Define a machine-readable operator table per semantic version over logical, signed/unsigned 8–64 bit, binary32/64, complex pairs, char, text, missing/NaN/Inf and fixed-point types. Specify result type, overflow, saturation, rounding, reduction accumulator, comparison, signed zero, empty identity and warnings per operand pair. Test integers around 2⁵³ and extrema. For records, cells, categorical values, tables and timetables include field order, row keys, labels, time zones and validity masks. Handle identity and value copies are separate semantics. A bit-preserving file reader may retain a NaN payload that an arithmetic profile must refuse. Never coerce unknown data to zero.

**Sparse contract.** Accept COO assembly under a declared duplicate reducer, then validate canonical CSR or CSC, monotone pointers with exact final nnz, sorted unique indices, index widths, explicit zeros and separate pattern/value generations. Store orientation, dtype, transpose and conjugation explicitly. Reserve index conversions and output nnz bounds. Preserve graph pattern through numeric zeros where required. A mathematically dense result such as adding a nonzero scalar to a sparse array needs explicit cost admission or refusal. Register sparse–dense, sparse–sparse, transpose and multiple-RHS kernels separately.

### 3.2 A common semantic layer · F1/F2/F4

Use one type and quantity service at script binding, graph port propagation, physical equation checks, parameter import, kernel dispatch and serialization. Extend bounded SI powers to checked normalized rational exponents and named dimensions where needed. Separate dimensions, quantity kind and display units. Affine absolute quantities convert at boundaries. Absolute minus absolute gives a difference, absolute plus difference gives absolute. Reject absolute plus absolute and multiplying an offset temperature without a defined conversion. Distinguish cycles, radians and ordinary inverse time, energy vs torque, currencies with dated rates and information units. A plain MATLAB array carries no implicit engineering unit. Require explicit binding metadata at model boundaries. Unknowns generate constraints and runtime guards.

### 3.3 Compiler, persistence and cancellation · F2

1. **Frontends.** Keep native syntax independent. A separate compatibility parser retains comments, byte spans, original encoding, continuations and concrete syntax for diagnostics and safe edits. Resolve indexing vs function calls, operator precedence, `end`, colon, quote vs transpose, command syntax and name lookup with explicit path snapshots. Freeze [indexing](https://www.mathworks.com/help/matlab/math/array-indexing.html) and [expansion](https://www.mathworks.com/help/matlab/matlab_prog/compatible-array-sizes-for-basic-operations.html) by target release. Apply operand-axis rules deliberately when comparing NumPy.
2. **Lowering.** A source-spanned AST resolves into HIR with symbol identity, overload, capture mode, shape constraints, quantity, effects and expected output arity. Preserve dynamic alternatives with checked dispatch and a deoptimization path that cannot repeat effects. Lower to blocks, typed registers and explicit control, exceptional and cancellation edges. Verify dominance, initialization, dimensions, target legality, ownership, call signatures and resource estimates on all branches. Bound loops, recursion and dynamic allocations at runtime.
3. **Execution.** Interpreter first. Frames track locals, returns, closures, stack, `global`, `persistent`, exception cleanup and breakpoints. Stage effects in a write set. External writes require explicit capabilities, new destinations and a final commit marker. An irreversible device action needs a separate mode and audit. State which MATLAB-visible partial effects differ from atomic native transactions. Test timeout before kernel, mid-block, between solve iterations and before serialization. Host interrupt must reach the token.
4. **Reuse.** Cache by normalized source with source map, dependency graph and path order, semantic version, input class/shape/layout/units, constant dependencies, optimizer, backend, target ISA, thread and precision policy. Recheck all guards including the current budget on entry. Same signature with new data reuses the plan, changed captured constants invalidate specializations. Persist portable source, state schema and receipts. Recompile after incompatible changes. Profile before fusion, JIT or AOT and require identical declared observables.

## 4. Numerical engines and accuracy profiles · F3

**Backend contract.** Query capabilities by operation, dtype, shape and strides, alignment, sparsity, alias constraints, device, deterministic mode and supported error model. Estimate work, scratch, pack and transfer bytes before selecting a provider. Record the selected plan, thread pool, algorithm, flags, copies and reason. Submit immutable inputs, exclusive output leases, scratch and cancellation token. Return values, diagnostics and measured counters or a typed rejection. No implicit retry on a cheaper accuracy policy. Require one owner for parallelism to prevent nested oversubscription.

| Contract | Observable rule and gate |
|---|---|
| Existing legacy | Preserve supported exact contractions, directional reductions, certified FFT and their distinct refusal rules. No blanket exactness claim for solves or elementwise functions. |
| Existing `ordinary-f64-v1` | Keep the serial binary64 witness and conditional absolute bound in 10. Separate multiply/add, nearest-even, gradual underflow and canonical GEMM zero. Reject nonfinite results. A reassociation or FMA change needs another profile. |
| Proposed standard / mixed | State input, accumulation, residual and output precision separately. Permit blocking, SIMD and documented FMA with algorithm-specific error gates. Require refinement and high-precision residuals for admitted mixed solves. Refuse stagnation. |
| Proposed reproducible | Fix reduction tree, seed, BLAS, thread count, ISA and floating-point environment. Repeat exact words in the declared domain. Cross-ISA bit identity is a separate row. |
| Proposed certified / independent reference | State whether the result is correctly rounded, enclosed by an interval or only checked against a higher-precision reference. Record proof domain, width, precision and unresolved cases. Refuse an inconclusive certificate request. |

**Priority.** First GEMV/GEMM, sparse application and LU/QR/Cholesky with reusable immutable factors. Then pivoted QR, rank-revealing least squares, SVD, eigen/Schur and generalized problems. Separate SPD, symmetric indefinite and nonsymmetric sparse families. Require an SPD contract for CG. Compare preconditioned Krylov methods and pivoted direct solves on matrices with different fill. Add general FFT/convolution and transforms by axis before expanding optimization and signal libraries. Use a normalized backend cost model calibrated on measured shapes. Keep a small Rust fallback only as an explicitly selected, qualified route.

**Factor lifetime.** Key symbolic factors by sparsity, ordering, constraints, index type and backend version. A coefficient, scale, timestep or linearization change generally invalidates numeric factors. New RHS alone may reuse both. Topology or pivot breakdown forces reanalysis or a declared refusal. Guard read-only borrows, eviction under memory pressure, singular warnings and retained workspace. Check solve counts and actual allocations over 1, 8 and 64 RHS.

**Accuracy record.** Store the entire distribution and worst index. Use componentwise `abs(y−r) ≤ atol + rtol·abs(r)` with unit-specific scales fixed before seeing results. For linear solves also report `η∞ = norm∞(b−Ax)/(norm∞(A) norm∞(x)+norm∞(b))` per RHS and rowwise scaled residuals in original units. A zero denominator passes only with a zero numerator. Include condition estimate, pivot growth, forward error where known, rank and convergence reason. Compare invariant subspaces for repeated roots, KKT conditions for constrained optima and distributional tests with predeclared significance and multiplicity control for stochastic outputs. A small residual alone cannot establish forward accuracy.

## 5. Shared model execution and physical networks · F4

Use one set of contracts for state, time, ports, snapshots, residuals, tolerances and diagnostics. Keep specialized graph scheduling, acausal equation compilation and numerical methods. A model can call a compiled pure function or a bounded stateful service. A script cannot bypass the domain scheduler to advance state. Compare against public descriptions of [simulation phases](https://www.mathworks.com/help/simulink/ug/simulating-dynamic-systems.html), [zero crossings](https://www.mathworks.com/help/simulink/ug/zero-crossing-detection.html), [network solution](https://www.mathworks.com/help/simscape/ug/how-simscape-simulation-works.html) and [physical domains](https://www.mathworks.com/help/simscape/lang/foundation-domain-types-and-directory-structure.html). Record divergences per release.

### 5.1 Model compilation

1. Resolve versioned definitions, model references, variant conditions, masks, buses, sample times, data dictionaries and units before scheduling. Assign persistent instance paths and distinct state slots. Share read-only definitions and compiled code. Expand iteratively up to admitted bytes and work. Reject recursive references with the cycle and source location. Preserve the path from each expanded row back to its port, equation and source.
2. Build a direct-feedthrough graph per active region. Topologically order the condensation of strongly connected components with a stable tie rule. A state or delay breaks a loop only when the port semantics allow it. A direct algebraic component requires a residual and a qualified solver, else list the offending connections. Version conditional enable, trigger, reset, held output and statechart entry/exit order. Model discrete-event entities, resource queues and parallel charts with explicit priorities.
3. Compile acausal connectors into equal across variables and an oriented sum of through variables equal to zero. Transported properties need directional mixing and a defined zero-flow limit. Construct an equation-variable incidence graph. Match equations, isolate under/overdetermined regions, detect missing references and ideal constraint loops. Order blocks, eliminate safe aliases, select states and reduce index only with proof and reconstruction maps. Start with structurally regular index-1 DAEs. Reject unsupported higher index explicitly.

### 5.2 Residuals, stamps and integrator

**Proposed component contract.** Each component declares terminals, orientation, parameters and limits, internal states, unknowns, sparse pattern, row units, initialization objectives, residual, Jacobian contributions, guards, reset law and observables. Use `F(t,y,ydot,p,mode)=0`. For an implicit formula with derivative coefficient `α`, assemble `J = ∂F/∂y + α ∂F/∂ydot`. Test analytic or automatic derivatives with scaled independent directional differences away from discontinuities. Preserve the original unscaled equations for the audit. Modified nodal analysis (MNA) specializes electrical assembly. Fluid and mechanical constraints may require different coordinates.

| Device, direction a → b | Required local contribution with v = va − vb |
|---|---|
| Two-terminal branch | Add +i to node a, −i to b under outward-current convention. A resistor has i=v/R. A capacitor has i=C·dv/dt. Use equal opposite Jacobian rows and account for the reference node in the ledger. |
| Inductor, voltage source, ideal series current probe (ammeter) | Add a branch-current unknown and row v−L·di/dt, v−Vs or v respectively. Preserve initial flux or current constraints and measured orientation. An ideal voltage probe observes va−vb, has zero current and adds no conducting branch. |
| Controlled source and junction | A voltage-controlled current source contributes g·(vp−vq) with cross derivatives. A current-controlled voltage source adds v−r·isense. A Shockley branch uses stable expm1, consistent derivative and range diagnostics. Keep sense links electrically nonconducting where specified. |
| Switch and coupled ports | Open means i=0, closed means v=0 in the ideal contract. Reanalyze any changed structure. Impulsive or inconsistent closures require an explicit model or refusal. Post electrical losses as an internal transfer from the electrical to the thermal domain, with equal and opposite entries in those ledgers. Cancel only that internal transfer in the combined balance; preserve measured source work and exterior heat flows. |

**Solver lifecycle.** Partition fixed initial conditions from targets and free derivatives. Solve a scaled consistent initialization problem, then verify the original constraints. Choose RK for admissible nonstiff ODEs, implicit BE/BDF for supported stiff or residual systems, discrete stepping for clock-only models. Keep existing methods behind adapters. Solve each nonlinear trial with scaled Newton and damping, explicit iteration/rejection limits and a linear backend selected by matrix class. Report weighted error, residual, update norm, conditioning, rejected steps, factor reuse and failure cause. A converged Newton solve alone does not establish local truncation accuracy. No hidden leakage, artificial delay or relaxed tolerance.

### 5.3 Hybrid time and atomic events

Proposed default sequence for new models follows. Freeze older schedules separately. Use exact tick origins, integer counts and rational periods where representable. Locate the earliest guard bracket and limit the step to the next clock, input discontinuity or stop. Preserve root direction, tolerances and the interpolation method.

1. Snapshot accepted state, derivatives, solver history, clock queues, random streams and outputs. Trial evaluation must be side-effect free. Reject and restore on numerical failure or a newly detected earlier root.
2. At a joint boundary finish the left solve. Capture all due inputs from that same state, including v13 directed current. Compute next discrete states together, order declared resets and mode changes, then solve right consistency once for the merged v12/v13 boundary. Preserve continuous storage unless an explicit reset governs it.
3. For new event profiles iterate newly enabled guards at the same physical time with increasing microsteps. Detect repeated modes, chattering or budget exhaustion. Refuse with a trace instead of silently advancing time. Invalidate obsolete factors and restart multistep history when required. Publish only after residual, conservation and event checks. Log pre/post state and tie decisions.

## 6. Files, offline workspace and extensions · F5

### 6.1 Migration contract

Record separate outcomes for detection → safe inventory → typed read → semantic import → edit → native execution → export to a new destination → original tool reopen and rerun → fidelity check. Read and write directions are independent. Allow **lossless bytes**, **lossless semantics with re-encoding**, **declared loss requiring consent**, **opaque preservation** and **refusal** as distinct results. A placeholder never authorizes execution of its dependent graph. Preserve unknown payloads inertly only when rights and structural context permit. Require a compatibility report listing every mapped, dropped, changed and unresolved item with object ID and source location.

| Carrier | Required partition and guard |
|---|---|
| [MAT revisions](https://www.mathworks.com/help/matlab/import_export/mat-file-versions.html) · [mat4.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/exchange/mat4.rs) · [mat5.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/exchange/mat5.rs) · [MAT7](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/exchange/mat7-exact/README.md) | Separate v4, Level-5 uncompressed v6, compressed v7, mixed records and v7.3 HDF5. Freeze endian, class, logical, char, complex planes, rank, sparsity, nested cells, references, chunks, partial reads, offsets and names. MAT7 exact synthetic coverage cannot qualify v7.3 or broad typed arithmetic. |
| [.m / .mlx](https://www.mathworks.com/help/matlab/matlab_prog/file-format-for-live-scripts.html) · [.mlapp](https://www.mathworks.com/help/matlab/creating_guis/app-designer-file-formats.html) · .fig · .prj | Distinguish executable source, text live documents, packaged content, app XML companions, plots and project metadata. Keep text, outputs, drawings, layout, callbacks and dependency resolution separate. Preserve encodings, path case and Unicode. Never run a callback to inspect a file. |
| [.mdl / .slx](https://www.mathworks.com/help/simulink/ug/save-models.html) · [.sldd](https://www.mathworks.com/help/simulink/ug/what-is-a-data-dictionary.html) · .ssc | Version schema by producer. Map hierarchy, libraries, links, masks, parameter provenance, variants, dictionary encoding, port IDs, buses, sample times, initial conditions, solver choices and diagrams. Compare normalized graphs and traces after external reopen. Record conversion losses on downgrade. |
| CSV, text, spreadsheets, images, archives, native projects | Fix delimiter, decimal, units, time zone, missingness, formulas, dates, precision, paths and attachments. Retain raw inputs and a machine-readable recipe. Reopen from a different root without ambient files. Distinguish data from a decimated display. |

Treat every foreign file as data by default. Cap total decoded bytes, object count, depth, dimensions, references and parser time before allocating. Isolate native codecs. Deny traversal, aliases outside the root, external entity expansion, unrequested network resources and implicit initialization. Quarantine corrupt or unknown active content. For protected scripts, models, components and deployments such as .p, .slxp, .sscp and .ctf, register the dependency, preserve where lawful and request an authorized open equivalent. No bypass or hidden runtime.

### 6.2 One project across hosts

- **Core and shell.** Separate pure Rust domain APIs from a local engine protocol with version negotiation, request ID, document revision, capability manifest, typed binary buffers, cancellation, progress and stable errors. Retain CLI JSON where specified. Stream tiles or summaries for large values. Reject stale UI replies. Preserve Windows behavior while trialing a cross-platform desktop shell against the same scripted workflow. Compare startup, text input, accessibility, plotting and footprint before selecting a toolkit. Keep WASM optional with its own limits.
- **Engineering data.** Give algorithms, formulas, component definitions, device revisions, models, materials, constants, cases and independent references distinct IDs. Bind units, uncertainty, conditions, calibration dates, source rights, author/reviewer and status. AI-derived entries start pending. Unspecified stays unknown. Keep computed, numerically checked, source-reviewed and suitable-for-use as independent fields. Changing a dependency detaches prior qualification and invalidates only affected results. Preserve the original read-only.
- **Project lifecycle.** Use a versioned manifest with content hashes, relative paths, lockfiles, source, models, parameter revisions, tolerances, provenance and results. Separate draft, committed project and immutable run. Bind crash journals to the exact base revision. Validate a staged copy, atomically publish the final manifest where supported and recover interrupted writes without overwriting source. Test older readers refusing incompatible major revisions.
- **Packages and interoperability.** Install local signed bundles with lock resolution, offline docs, explicit permissions, test fixtures, rollback and revocation metadata. Begin with a versioned C data boundary and isolated subprocess protocol. Add Python, C++, Java, .NET/COM and service bridges by direction. Define ownership, lifetime, callbacks, exceptions, threading, array order and endian. [MEX](https://www.mathworks.com/help/matlab/matlab_external/choosing-mex-applications.html) source adaptation, binary ABI and S-function lifecycle are separate workstreams. A native module can execute arbitrary code. Default to disabled, opt in by publisher, package and capability. Require no account, network, telemetry or proprietary runtime for the local path.

## 7. Independent acceptance designs

**Future cases A–L below are specifications, not available commands.** Freeze fixtures, seeds, failure classes, budgets, oracle construction and numerical thresholds before opening a candidate. Proposed tolerances below are initial requirements for these inputs only. Validate their feasibility on the independent reference first. If infeasible, version the case and repeat baseline and candidate. Never fit a tolerance to a failed candidate.

Collect four independent evidence classes. **Synthetic** exercises boundaries, permutations, conditioning and known solutions. **External synthetic** uses self-authored inputs generated and saved by a genuine authorized target installation. **Measured** requires sensor calibration, clock synchronization, units and uncertainty. **Migration** requires an authorized real project with locked dependencies and no manual rewrite in the unchanged lane. Preserve a blind test split. Label translated, assisted and lossy routes separately. Retain lawful public reproductions and private digests with access restrictions. A private result alone cannot justify a publicly reproducible claim.

### 7.1 Values and programs

**A · ownership.** Generate column order 1…24 in shape [2,3,4]. Copy A to B, write B(2,3,4)=−1 and require A’s final value 24. Copy overlapping columns using the old RHS. Reverse two axes, permute, select an empty axis, reshape and assign via a replicated view. Expand [2,1,4]+[1,3,1] to [2,3,4]. Check all words against an independent coordinate loop, including ±0, complex conjugation, typed integers and invalid casts. Reads allocate zero payload copies. Shared full F64 mutation needs one 192-byte logical detachment in this case. Separately count allocator slack. One byte below the required transactional budget must refuse without altering any alias.

**B · sparse native plan.** In one-based COO use (1,1,2), (1,1,−1), (2,3,4), (3,2,−2), (3,2,2), shape 3×3. Under sum/drop-zero, nnz=2 and x=[3,5,7]ᵀ gives [3,28,0]ᵀ. Rebind x=[1,2,3]ᵀ to the same plan for [1,12,0]ᵀ. Check CSC→CSR→CSC, explicit-zero preservation in a separate profile and repeated snapshot loads. Reject out-of-order wire indices, stale signatures and value overflow. For a 100,000² logical diagonal of ones and 100,000 stored entries require a vector of ones unchanged, no dense square and separate budget receipts. Never require a giant textual literal. Use a future typed input channel.

**C · program behavior.** Test `end` on collapsed dimensions, repeated and logical indexing, implicit expansion, nonconjugating and conjugating transpose, name shadowing, package/private functions, anonymous capture, nested mutable state, multiple returns, optional arguments, variable arity, inheritance, overloads, handle aliasing, try/catch and stack unwinding. For each case freeze stdout, warning/error category, source span, workspace diff, file effects, breakpoint and call stack from the declared frontend. Cancel after the second loop iteration and compare the complete prior state. Rebind and replay with two data sets, then change search order and verify invalidation. For native and MATLAB profiles list intentional differences instead of normalizing them away.

### 7.2 Numerical and measured data

**D · two observed datasets.** With [NIST Longley](https://www.itl.nist.gov/div898/strd/lls/data/LINKS/DATA/Longley.dat), 16 observations, six predictors and intercept, require residual degrees of freedom 9, relative coefficient errors ≤1e−7 and relative error in residual sum of squares 836424.055505915 ≤1e−9. Compare scaled pivoted QR and an independent SVD, restore column permutations, then duplicate one column to force rank diagnosis. With [NIST Thurber](https://www.itl.nist.gov/div898/strd/nls/data/LINKS/DATA/Thurber.dat), 37 semiconductor mobility observations, fit the specified seven-parameter cubic ratio from both published starts. Require 30 residual degrees of freedom, finite nonzero denominators on data, relative RSS error ≤1e−7 against 5642.7082397 and parameter errors ≤1e−5 relative. Save fitted units and residual plots, move, reopen and recompute. As a transcription check only, evaluating published rounded coefficients against the two source tables yielded RSS ≈836424.05550625 and ≈5642.708239667. No Numveris fit was run here.

**E · spectral task.** Use impulse, zero, single-bin complex tone, off-bin tone and seeded noise, lengths 1, 7, 32, 257, 1024 and 4096. Test both orientations, page batches and reversed strides. For proposed ordinary binary64 compare against an independent ≥100-bit direct DFT with max component error ≤`100·2⁻⁵³·max(1,ceil(log₂ N))·max(1,Σabs(x))` for normalized unit-scale inputs, inverse reference scaled by 1/N. Check round trip, phase only above the frozen noise floor and energy with the same normalization. Keep legacy bit/refusal gates unchanged. For recordings with missing times require explicit resampling or refusal.

### 7.3 Engineering scenarios

**F · hierarchy and hybrid execution.** Build identical controller definitions at depths 1, 8, 64 and one budget boundary, fan out two instances, excite only one. Reverse declaration order, enable/disable one subsystem and reconnect a bus. For a synthetic [0,1] s calendar including both endpoints use 1 ms sensor and 10 ms controller ticks with phase zero. Require 1001 and 101 ticks, 101 coincidences and no accumulated drift beyond 1e−12 s. Inject a fault and reset at 0.5 s. Freeze the ordered transition trace, compare left samples, held values, right solves, inactive states and a resume at 0.47 s. Require failed loop and incompatible-unit cases to identify both involved ports. Historical graph reset-before-sample and v13 left-read are separate contracts. Test double crossings and tangencies under a declared detection envelope.

**G · one combined electrical deck.** Begin with the existing 5 V filter and 3,001-point RLC references in [ACCEPTANCE.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/ACCEPTANCE.md). Then define ground 0, source S=1 V, R=100 Ω from S to A, L=10 mH from A to B, C=10 µF from B to 0, zero storage initially. In parallel from B to 0 put a diode (Is=1e−12 A, nVt=0.026 V), a VCCS sensing B−0 with g=1 mS and a 1 kΩ load through a series ideal switch closing at 2 ms and opening at 4 ms. Run to 8 ms with BE steps 20, 10, 5 and 2.5 µs, exactly align both events. The switch connects the load, never directly shorts C.

- Independent reduction with `i=iL`, `v=vB`, switch flag `s∈{0,1}` gives `L·di/dt=1−100i−v` and `C·dv/dt=i−Is·expm1(v/0.026)−(0.001+s/1000)v`. For a discrete reference substitute the BE current into the second row, bracket the monotone voltage equation and bisect in high precision. Apply the old mode through the left endpoint and new algebraic constraints at the right. Compare each state using 1e−10 V or 1e−12 A absolute plus 1e−8 relative tolerance, including both event sides.
- Cross-check continuous dynamics with an independently converged [Radau integration](https://docs.scipy.org/doc/scipy/reference/generated/scipy.integrate.solve_ivp.html) of the reduced equations, split at switches, and a separately matched [ngspice](https://ngspice.sourceforge.io/docs.html) deck where element laws agree. Require last two smooth-segment error ratios on halving h in [1.5,2.7] above the reference noise floor or hold for refinement. Check KCL on every node including ground, source work, resistor and junction heat, controlled-source power, storage changes and BE numerical dissipation `(L·Δi²+C·Δv²)/2` per step. Proposed normalized balance error ≤1e−8 relative to total absolute terms with a 1e−12 J floor. Refuse floating grounds, contradictory ideal drives and late ideal clamps without publishing partial success.

**H · coupled and measured.** Extend the existing motor load-step test with winding heat `Cth·dT/dt=i²R−(T−Tamb)/Rth`. Fix R=1 Ω, Cth=10 J/K, Rth=2 K/W and ambient/initial 300 K. With a separate 2 A constant-current witness expect `T=300+8(1−exp(−t/20))` K, max deviation 1e−4 K on 0–100 s at 0.1 s observations using a qualified adaptive solver. Reconnect the motor, check integrated electrical input against mechanical work, magnetic, kinetic and thermal storage, friction and rejected heat. Independent reference models must use matching conventions. For real equipment preregister calibration uncertainty, bandwidth, alignment and withheld load traces. Do not count a fitted trace twice as validation. Missing instrumentation leaves the measured row ?.

### 7.4 Migration and delivery

**J · exchange.** Cross synthetic byte fixtures with genuine self-authored external exports, both endian orders where meaningful, compressed and uncompressed, unknown records, damaged input, truncation, invalid sizes and missing referenced files. Reparse exported files using an independent reader and the target tool. Require exact shape/type/names and designated raw bits, zero silent losses, unchanged original digest and no callbacks or stray writes. A genuine SLX job must traverse authored model → export → imported graph → native edit and run → new export → external reopen and time-aligned trace comparison. A generated ZIP alone earns only a producer row.

**K · complete user journey.** Import a temperature survey with units, two gaps and one spike. Map axes, revise one sensor, fit, plot, export and force a crash during save. Reopen the last committed project with empty caches on a different path, then a second machine. Check every original sample, gap mask, extrema, plot coordinates, units, parameter revision, references and CLI output. Trace network attempts under offline policy, require zero implicit calls and no data loss. Verify keyboard-only workflows, screen reader labels, international input, high DPI, image and vector export and a headless report. Repeat in each claimed desktop and in a real browser for the separate offline HTML claim.

**L · deployment.** Build a local package with an optional dependency. Test clean installation, offline resolve, dependency absence, incompatible ABI and rollback. Exchange an owned FMU with state save/restore where advertised. Run the same controller in model, software, processor and hardware loops. Require fixed-point words and tick order identical, floating error within frozen envelopes and zero missed deadlines for the stated duration on the named board. Measure worst latency, jitter and memory. No board or approved reference means no platform pass.

## 8. Hardware, resources and comparable performance · F6

### 8.1 Replace caps with measured admission

The existing [limits.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/limits.rs) fixes 100,000 matrix elements, 200,000 workspace scalar slots, 300,000 sparse entries, 40 million linear work units, 100,001 samples and 12 channels. The private [Policy](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/value_foundation.rs#L31-L50) permits a logical count up to 10¹⁰ but only 100,000 dense entries and 8 MiB payload. [Limits](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_foundation.rs#L39-L53), [ViewLimits](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_foundation/views_runtime.rs#L7-L19) and the [serializer](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_foundation/views_runtime.rs#L501-L579) separately limit work to 200 million units, aggregate payload to 16 MiB, dense residence to 8 MiB and response to 2 MiB. [Physics](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/physics.rs#L25-L44) and graph limits are independent. Retain these profiles until each replacement has boundary, cancellation and failure evidence.

**Policy.** Compute an explicit job envelope from the minimum of user quota, process/container allowance, architecture/address limits, measured available RAM/VRAM and free storage after reserved headroom. Track live backing once per allocation, metadata, code/cache, staging, output, pinned transfers, factor fill, scratch per thread, temporary disk, steps, deadlines and cancellation latency. Include lifetime overlap. Use checked arithmetic, fallible reservations and per-phase rechecks, then instrument OS peak working set or RSS independently. For unpredictable fill use incremental reservation with transactional abort. Offer a user-selected tiled, streamed, external-memory or narrower-output plan, never silently change dtype, order, result cardinality or precision.

**Proposed qualification hosts.** At each run pin the real OS image, chip, ISA, RAM, power settings and storage. Start with a 2 GiB constrained worker, an 8 GiB desktop and a ≥32 GiB workstation. Trial a 512 MiB process budget on the constrained worker, including startup, and a separate 1 GiB temporary-file quota. These are test envelopes. Test below, at and above each limit. Require preflight rejection before any kernel for statically known excess, no OOM termination, no partial project and zero leaked handles. For cancellable CPU blocks propose p99 ≤250 ms from host request to acknowledged stop in 100 seeded trials. Register uninterruptible providers separately.

| Scale ladder, proposed unless already verified | Output required before increasing a rung |
|---|---|
| Stream 10⁴, 10⁵, 10⁶, 10⁷ rows then data larger than RAM | File and generated sources separately, checksum, rows, gaps, extrema, integrals, time to first plot, throughput, peak RAM and disk. Keep bounded windows and compare chunk sizes. |
| Dense arrays 10⁴…10⁷ elements, GEMM n=32, 128, 256, 512, 1024, 2048, 4096 plus tall/skinny, complex and views | Separate allocation from work. Three distinct real n×n F64 buffers require at least 24n² bytes before packing. At 4096 that is 384 MiB. Work is about 2n³. Ten million F64 elements alone are 80 MB. Check a full reference when feasible and independent residual probes at scale. |
| Sparse n=10³…10⁶, diagonal, grid, saddle-point, nonsymmetric circuit, low and high fill | Report n, original nnz, index bytes, ordering, symbolic/numeric time, factor nnz, peak fill and iterations. CSR raw F64 with u32 indices costs 12·nnz+4·(rows+1) bytes before vectors. Separate construction, SpMV, solve and repeated RHS. |
| Hybrid 10²…10⁵ equations, depth/fan-out, event bursts and long runs | Measure structural analysis, Jacobians, linear solves, rejected steps, events/s, accepted simulation time/s, logging cost, conservation and checkpoint recovery. Include a long-run memory trend and deliberate disk-full interruption. |

### 8.2 Measurement and publication rules

- Separate cold install/start, process launch, parse/bind/verify, warm plan replay, kernels, factor reuse, transfers and synchronization, I/O, chart update and full user task. Record p50/p95/p99 where sample size permits, throughput, CPU, peak RSS/working set, VRAM, allocated and copied bytes, energy if metered, output hashes and error. Synchronize devices before stopping timers. Never compare a warm kernel with a fresh process.
- Keep the old R7 decision intact. For new performance claims freeze at least three independent sessions, five warmup pairs and ≥30 measured pairs per case per session, predetermined balanced AB/BA order, fixed affinity and threads, with a separately recorded first launch. Archive raw data and interruptions. Use paired median ratios and a preregistered 95% interval from session-then-pair resampling with a fixed seed and 10,000 draws. Report session spread. If noisy or underpowered, hold and design a new cohort. No retrospective sample pruning.
- Suggested optimization gate for declared workloads after correctness and budget pass. Require the lower confidence bound of baseline/candidate time ratio >1.05 on the primary task, no protected case median >110% of baseline, no peak memory >110% or absolute quota breach, no increased refusals and no weakened precision. Predeclare absolute deltas for sub-ms cases. A neutral architectural change may ship under a preregistered non-regression gate, without a speed claim.
- A MATLAB comparison needs separately authorized same-host runs of the same task, dataset, release, thread settings, accuracy, outputs and inclusion boundaries. Record compilation/JIT warmup, toolbox, BLAS, GPU transfers and failures. Publish per case with confidence interval, break-even size and limits. An alternative implementation or a different machine cannot fill this cell. Review the historical 150 MB base package, 2 s cold start and 200 MB idle memory aspirations on a fixed desktop class. Define package bytes, p95 first-interactive time and steady resident set after 60 s idle before using them.

### 8.3 Platform qualification matrix

| Lane | Evidence at review | Additional release evidence required |
|---|---|---|
| Linux x86-64 GNU | V for named CI rows and historic RC CLI. Timing in 10 is a separate host. | Pin minimum supported distribution and C library. Test fresh unpack, offline install, CLI, native desktop under claimed display systems, file permissions, case-sensitive paths, relocation, upgrade and rollback. |
| Windows x64 GNU | V for named CI rows. Historical RC Workbench records are separate. | Actual clean GUI and CLI, non-ASCII paths, file locks, display scaling, keyboard and crash recovery. Test MSVC as a separate target before claiming it. |
| macOS arm64 and x86-64 | ? for each architecture in this audit. | Native builds on hardware, distribution signing and notarization as applicable, offline first launch, permissions, Retina scaling, package movement and rollback. Do not substitute translation or cross-compilation. |
| Linux/Windows ARM, accelerators and cluster | ? per device, driver and deployment. | Pin native packages, driver/SDK and memory topology. Verify transport, reconnect, buffer lifetime and deterministic settings. A device absent from the lab remains unverified. |
| Offline HTML and WASM | V for selected Node checks. Real browser evidence for this candidate remains ?. | Open the self-contained file from disk in each claimed browser/version. Test real file chooser, save, reload, accessibility, heap limit, numeric parity and zero network attempts on a clean profile. |

Qualify each compiler and package independently. Record package digest, OS build, ABI, hardware class, feature matrix, toolchain and offline trace. Compare CLI and UI by a shared calculation identity and full data values. Check displayed rounding separately.

## 9. Upstream review and dependency policy

**Decision for the next review.** Keep the language, type and unit rules, ownership model, diagnostics, scheduling, component equations and observable solver contract in Rust under project control. Evaluate faer and RustFFT first for CPU kernels. Trial SUNDIALS behind an optional C interface for stiff systems. Separate sparse ordering, factorization and simulation integration decisions. Each row below proposes a use and a release gate. No row certifies the repository’s locked dependencies, imports code, authorizes redistribution or demonstrates equivalent behavior.

### 9.1 What to adopt, implement and compare

| Project and primary evidence | Proposed role and engineering boundary | License finding and decision |
|---|---|---|
| RunMat [compiler](https://runmat.com/docs/runtime/compiler) · [HIR source](https://github.com/runmat-org/runmat/blob/main/crates/runmat-hir/src/lib.rs) | Study binding identities and source locations through lowering to control flow and VM dispatch. Independently specify ambiguous calls, indexing and capture. Keep design notes traceable and write original fixtures. | The [BUSL-1.1 terms](https://github.com/runmat-org/runmat/blob/main/LICENSE.md) cover 0.7.0 onward and preceding development versions, with a change to Apache-2.0 three years after each version’s first publication. The [additional grant](https://github.com/runmat-org/runmat/blob/main/FREE-USE.md) excludes defined competing offerings and treats relied-on research results as production use. Keep to public design analysis. Block code, bundled runtimes and benchmark reliance pending an exact rights review. |
| GNU Octave [indexing](https://docs.octave.org/latest/Index-Expressions.html) · [array source](https://github.com/gnu-octave/octave/blob/default/liboctave/array/Array-base.cc) | Use separately installed Octave in validation for vector orientation, repeated indices, collapsed dimensions and logical masks. Track Octave extensions and disagreements per release. | [GPL-3.0-or-later](https://github.com/gnu-octave/octave/blob/default/COPYRIGHT.md) for the project. Review packages separately. Keep the interpreter, scripts and upstream tests out of the distributable by default. |
| Julia [performance guide](https://docs.julialang.org/en/v1/manual/performance-tips/) · [broadcast source](https://github.com/JuliaLang/julia/blob/master/base/broadcast.jl) | Study separation of dynamic dispatch from specialized loops, fused broadcasts and deliberate materialization of reused terms. Check selected arithmetic externally. Define rounding, effects and evaluation order in our IR. | Core [MIT](https://github.com/JuliaLang/julia/blob/master/LICENSE.md). [Third-party terms](https://github.com/JuliaLang/julia/blob/master/THIRDPARTY.md) include mixed SuiteSparse licenses. Avoid a Julia runtime requirement. |
| NumPy [views](https://numpy.org/doc/stable/user/basics.copies.html) · [indexing source](https://github.com/numpy/numpy/blob/main/numpy/_core/src/multiarray/mapping.c) | Use shape, stride and dtype fixtures. Translate axis order, indexing base, broadcasting and promotion explicitly. A basic NumPy slice can expose shared writes. RUAT must preserve value semantics through copy-on-write. | [BSD-3-Clause](https://github.com/numpy/numpy/blob/main/LICENSE.txt) for NumPy. [Wheels and bundled libraries](https://github.com/numpy/numpy/blob/main/doc/source/license.rst) require their own inventory. Use in validation only. |
| faer [API](https://docs.rs/faer/latest/faer/index.html) · [source](https://docs.rs/faer/latest/src/faer/lib.rs.html) | Evaluate borrowed matrix views, pivoted LU, column-pivoted QR and SVD. Keep rank thresholds, warning behavior, page iteration and packing in the adapter. Benchmark tiny cases separately. | The [manifest](https://docs.rs/crate/faer/latest/source/Cargo.toml.orig) and [mirror license](https://github.com/sarah-quinones/faer-rs/blob/main/LICENSE) say MIT. The package includes additional port notices. Require the file-level review below before shipping. |
| RustFFT [API](https://docs.rs/rustfft/latest/rustfft/) · [planner](https://docs.rs/rustfft/latest/src/rustfft/plan.rs.html) | Reuse the planner and SIMD selection. Implement axis selection, padding, truncation, strided batches and inverse scaling locally. Bound plan and scratch memory. | The [manifest](https://docs.rs/crate/rustfft/latest/source/Cargo.toml.orig) offers [MIT](https://github.com/ejmahler/RustFFT/blob/master/LICENSE-MIT) or [Apache-2.0](https://github.com/ejmahler/RustFFT/blob/master/LICENSE-APACHE). Record the selected grant and preserve applicable notices. |
| SuiteSparse [overview](https://github.com/DrTimothyAldenDavis/SuiteSparse) · [KLU refactorization](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/dev/KLU/Source/klu_refactor.c) | Evaluate ordering separately. Compare KLU for sparse circuit matrices. Reuse symbolic analysis only for unchanged structure and ordering. Recheck pivots and residuals on value updates. | [AMD](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/dev/AMD/Doc/License.txt) and [COLAMD](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/dev/COLAMD/Doc/License.txt) are BSD-3-Clause. [BTF](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/dev/BTF/Doc/License.txt) and [KLU](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/dev/KLU/Doc/License.txt) are LGPL-2.1-or-later. [UMFPACK](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/dev/UMFPACK/Doc/License.txt) is GPL-2.0-or-later under its public grant. [CHOLMOD](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/dev/CHOLMOD/Doc/License.txt) separates Cholesky (LGPL-2.1-or-later) and Supernodal (GPL-2.0-or-later), among other modules. Review the full [KLU dependency chain](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/dev/KLU/README.txt). Hold mixed bundles. |
| SUNDIALS [packages](https://github.com/llnl/sundials) · [IDA mathematics](https://sundials.readthedocs.io/en/latest/ida/Mathematics_link.html) · [source](https://github.com/LLNL/sundials/blob/main/src/ida/ida.c) | Trial CVODE for ODEs, IDA for residual DAEs and KINSOL for nonlinear systems. IDA uses variable-order BDF of orders 1–5. Its consistent-initialization support covers specified problem classes. Keep structural analysis, index reduction, unit scaling and event order local. | Core [BSD-3-Clause](https://github.com/llnl/sundials/blob/main/LICENSE). Start with a minimal serial build. Reopen review for [optional libraries](https://sundials.readthedocs.io/en/latest/sundials/Install_link.html), especially KLU, and for bindings. |
| Modelica [connections](https://specification.modelica.org/maint/3.6/connectors-and-connections.html) · [streams](https://specification.modelica.org/maint/3.6/stream-connectors.html) · [specification source](https://github.com/modelica/ModelicaSpecification) | Derive potential equality, signed flow balance and directional stream mixing tests. Specify hierarchy, initialization and events separately. | Retain the [published 3.6 notice](https://specification.modelica.org/maint/3.6/) for content from that edition. The [repository license](https://github.com/modelica/ModelicaSpecification/blob/master/LICENSE.md) is CC BY-SA 4.0. Track the exact edition and write original explanations. |
| Modelica Standard Library (MSL) [catalog](https://doc.modelica.org/om/Modelica.html) · [resistor source](https://github.com/modelica/ModelicaStandardLibrary/blob/master/Modelica/Electrical/Analog/Basic/Resistor.mo) | Compare thermal coupling and electrical loss in independently parameterized models. Admit selected components only after checking units, initial conditions and external resources. | [BSD-3-Clause](https://github.com/modelica/ModelicaStandardLibrary/blob/master/LICENSE) at the reviewed root. Audit external functions, data, images and each selected version separately. |
| OpenModelica [guide](https://openmodelica.org/doc/OpenModelicaUsersGuide/latest/) · [compiler source](https://github.com/OpenModelica/OpenModelica/blob/master/OMCompiler/Compiler/SimCode/SimCodeMain.mo) | External validation of self-authored models. Preserve compiler, library, solver and event settings. Trace whether both tools use the same integrator. | [Compiler terms](https://github.com/OpenModelica/OpenModelica/blob/master/OSMC-License.txt) include AGPL v3 and OSMC membership-dependent alternatives. [Runtime terms](https://github.com/OpenModelica/OpenModelica/blob/master/OSMC-Runtime-License.txt) additionally offer BSD New for covered code. Keep generated code, compiler and runtime permissions separate. |
| FMI 3.0.2 [specification](https://fmi-standard.org/docs/3.0.2/) · [C header](https://github.com/modelica/fmi-standard/blob/v3.0.2/headers/fmi3Functions.h) | Test Model Exchange with the host integrator, Co-Simulation with a participating solver and Scheduled Execution with host-activated partitions. Qualify import and export independently. | [CC BY-SA 4.0 for documentation and BSD-2-Clause for accompanying code](https://github.com/modelica/fmi-standard/blob/v3.0.2/LICENSE.txt). Each FMU requires separate rights and binary review. Treat native payloads as untrusted. |

**An audit that changes the choice.** At review, the faer package pages identified 0.24.4. Its [Eigen notice](https://docs.rs/crate/faer/latest/source/COPYING.EIGEN.MPL2) names divide-and-conquer SVD under MPL-2.0. Also inspect [LAPACK](https://docs.rs/crate/faer/latest/source/COPYING.LAPACK.BSD), [AMD](https://docs.rs/crate/faer/latest/source/COPYING.SUITE_SPARSE.AMD.BSD) and [COLAMD](https://docs.rs/crate/faer/latest/source/COPYING.SUITE_SPARSE.COLAMD.BSD) notices. Map the shipped files and enabled paths, satisfy applicable [MPL source availability](https://www.mozilla.org/en-US/MPL/2.0/FAQ/) and attribution obligations, or exclude the affected code with build evidence. A crate-level SPDX scan alone cannot close this review. The reviewed package is an example. Resolve the repository’s actual lockfile independently. Branch heads and `latest` links can change.

### 9.2 Admission tests for an adapter

These are proposed qualification fixtures. Freeze the profile, thresholds, seeds and independent expected results before implementation. Run the public script or model entry point with each backend explicitly selected. Record the backend actually used. A missing adapter stays unsupported. A silent fallback fails the test.

1. **Aliasing and lowering.** Construct `A = reshape(1:24,[2 3 4])`, assign `B = A`, then assign `B(:,2,:) = B(:,1,:)`. Expect `A(1,2,4) = 21` and `B(1,2,4) = 19`. Check the complete arrays, shapes, class, diagnostics and retained aliases across interpreted and optimized paths. Repeat with overlapping source and destination, an empty axis and a repeated subscript. Count bytes copied and reject direct mutation of shared backing before detachment.
2. **Dense and spectral.** Compare LU solves against independently generated known solutions and normwise backward error. For rank-deficient QR and repeated singular values, test rank, reconstruction, orthogonality and invariant subspaces. For FFT lengths 1, 7, 64 and 257 on both contiguous and strided axes, compare each direction to a direct high-precision DFT. RustFFT leaves both directions unscaled. Apply exactly one inverse factor per transformed axis. Test impulses, complex tones, zeros and round trips. Separate planning, packing, execution and write-back times.
3. **Circuit and hybrid simulation.** Solve a 1 V step through 1 kΩ into 1 µF from zero. Check `vC(t) = 1 − exp(−t/1 ms)` in volts and the half-voltage crossing at `1 ms × ln(2)`. Compare the assembled residual, branch currents, node balance and event sequence with the analytic solution. Repeat with a topology change, simultaneous clock tick and inconsistent initialization. Require invalidation of stale symbolic state and documented recovery or a typed failure. Preserve rejected steps and root iterations.
4. **Independence.** Log algorithm, libraries, versions, precision and thread settings for both sides. Two front ends calling the same solver can check translation. Numerical sign-off also needs an analytic, higher-precision or independently implemented reference. For MATLAB-family claims, require an authorized target-release run or an approved trace with provenance. Record disagreements and missing reference access explicitly.

### 9.3 Redistribution and offline release gate

- **Before approval**, attach immutable upstream revision IDs and archive hashes, resolved features per target, build and runtime dependency graphs, provenance for copied or generated material, license texts, chosen alternatives, obligations, owner, reviewer and removal plan. Inventory native objects, optional accelerators, examples, test data and installer contents. Separate internal validation from each shipped package.
- **At build time**, compare the actual linked files and packaged resources to the software bill of materials. Verify notices, corresponding source and relinking materials where applicable. Check foreign integer widths, scalar representation, callback ownership, cancellation, errors and thread limits. Unknown rights or mismatched artifacts block the affected package. Dynamic loading and process separation alone grant no permissions.
- **At release time**, install from the signed local bundle on each clean target with network access disabled and empty caches. Exercise launch, model loading, execution, saving and reopening without a reference installation. Verify explicit diagnostics when an optional provider is absent. Archive traces, peak memory, hashes and the last accepted bundle. Any provider upgrade reopens license, accuracy, resource and performance checks. On failure disable the provider and rerun the prior approved configuration before promotion.

### 9.4 What is already in the tree

The repository [license](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/LICENSE) is MIT. Compare the core [core lock](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/Cargo.lock) with the [MAT7 adapter lock](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/exchange/mat7-exact/Cargo.lock). The latter resolves the local bounded zlib adapter, [miniz_oxide 0.9.1](https://docs.rs/crate/miniz_oxide/0.9.1) and [adler2 2.0.1](https://docs.rs/crate/adler2/2.0.1). The [zlib manifest](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/exchange/zlib-bounded/Cargo.toml) disables default features and selects `block-boundary`. The reviewed [upstream 0.9.1 manifest](https://github.com/Frommi/miniz_oxide/blob/master/miniz_oxide/Cargo.toml) lists MIT OR Zlib OR Apache-2.0. The adler2 description reports 0BSD. Verify the actual cached archives, checksums, compiled features and included notices per package before bundling. No blanket “zero third-party code” claim. The primary faer Codeberg host could not be read by the retrieval service. Published package files and the GitHub mirror supplied the evidence above. License findings are triage, pending review of the selected distribution.

**Decision order for every provider.** Define the missing user operation first. Compare the qualified Rust path, an adapter and an external reference on numerical agreement, target coverage, total time including conversion, memory, maintenance, offline install, security update path and distribution rights. Record rejected candidates and switch-off criteria. Keep unsafe FFI outside the forbidden-unsafe core under separate review, narrow ownership and exception boundaries and process isolation where necessary. Reject undeclared downloads and audit build scripts, native transitive libraries and generated tables as well as crates. Do not assign data or test rights from a code license.

## 10. Replaying the R7 evidence

### 10.1 What passed on the pinned source

This audit sums the GitHub job logs for [commit fa0c0aa](https://github.com/yuchenmax88-wq/rust-matlab/commit/fa0c0aa0379f1237b763de01a59b91e15df46ea6) and recalculates the published sample statistics. No new product run, timing measurement or package rebuild was performed for this review. Keep the [v1.0.0-rc.1 release](https://github.com/yuchenmax88-wq/rust-matlab/releases/tag/v1.0.0-rc.1) separate. Its [tag](https://api.github.com/repos/yuchenmax88-wq/rust-matlab/git/ref/tags/v1.0.0-rc.1) resolves to `b6efc17ba17028b100c3b0a9f71df38923f39cba`. The release reports Linux default 623/0/2 and 49/49. We checked tag and release metadata only. Neither release archive contents nor historical immutability were independently verified.

All eight jobs in the [default run](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368849) and [opt-in run](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792) succeeded. Each cell reports passed / failed / ignored Rust tests on x86-64 GNU with rustc 1.101.0. The suites overlap. Adding rows would count the same tests repeatedly.

| Configuration | Linux | Windows | Other checks in the job |
|---|---|---|---|
| Default | [699/0/2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368849/job/160589307466) | [698/0/2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368849/job/160589307096) | 49/49, CLI, embedded WASM under Node |
| `native-feature` | [703/0/2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307445) | [702/0/2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307548) | Experimental MAT5 mxdouble, 49/49 |
| `mat7-adapter` | [15/0/0](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307525) | [15/0/0](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307193) | Standalone build plus export, mixed and typed synthetic scripts |
| `runtime-foundation` | [700/0/2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307602) | [699/0/2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307408) | Feature-enabled release CLI against the Python oracle |

The default totals come from 120 Rust summaries per OS. [One symlink refusal test](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/tests/v09_prj_definition_cli.rs) is Unix-only. The ignored tests are a separately selectable streaming stress case and a [codec worker](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/tests/v07_subsystem_codec.rs#L276-L295) invoked by its parent round-trip test. The [default workflow](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/.github/workflows/quality.yml) uses `--no-bench`. Node ran actual embedded WASM with a simulated DOM, including 17 FFT vectors, 8,074 bitwise components and seven refusals. Real browsers, native desktop UI, Windows MSVC, macOS, ARM and performance need separate qualification. Both runs listed zero retained Actions artifacts at review time.

### 10.2 Replaying the default user routes

Start at the root of a fresh isolated checkout already at this revision. Use a POSIX shell on Linux x86-64 GNU with Git, Rust 1.101.0, rustfmt, Clippy, the `wasm32-unknown-unknown` target, Node, Python 3 as `python` and locked dependencies already available. The workflows select floating stable. Record actual versions for each replay. Use standard Cargo paths with no build overrides. A fresh checkout of this revision may mark run-demo.cmd modified due to line-ending attributes; the checks below allow only exact byte identity with its pinned Git blob and reject any other change. The checks below stop on unexpected command failure. Also inspect the stated output fields.

```sh
set -eu
test "$(git rev-parse HEAD)" = "fa0c0aa0379f1237b763de01a59b91e15df46ea6"
git diff --cached --quiet
git diff --quiet -- . ':(exclude)run-demo.cmd'
test -f run-demo.cmd && test ! -L run-demo.cmd && test ! -x run-demo.cmd
git show HEAD:run-demo.cmd | cmp - run-demo.cmd
test -z "$(git ls-files --others --exclude-standard)"
rustc -Vv
cargo -V
node --version
python --version
cargo run --locked --offline --example quality -- --full --no-bench
cargo run --locked --offline --example acceptance
./target/release/ruat calc examples/frequency.m
./target/release/ruat project projects/filter.ruat
```

The [quality entry point](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/examples/quality.rs) checks formatting, Clippy, Rust tests, acceptance, the release CLI, a thermal waveform against `validation/heating.csv` with absolute tolerance `1e-10` and zero relative tolerance, then offline checks. Expect its final `offline page tested: true` message. Inspect the repeated [acceptance JSON](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/examples/acceptance.rs) for `suite=ruat-0.4-ideal-v1`, `status=pass`, zero failures and 49 checks. These cover [seven ideal cases](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/v04.rs) including equation and graph comparisons for RC/RLC, motor, spring, temperature, tank and digital timing. The references use analytical expressions and fixed schedules. They cannot establish physical-device fidelity or cross-product equivalence. The [README routes](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/README.md#L102-L115) exercise a complex frequency workspace and an RC project. Expect successful computation for the former and passing numerical checks over 501 samples for the latter.

Only when the host budget permits, run the [ten-million-row synthetic ramp](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/tests/v06_data.rs#L193-L222) separately. Require one test executed and passed, 10,000,000 valid samples and zero missing. This measures the streaming analysis path with generated input. File throughput and general solve size remain unqualified.

```sh
cargo test --release --locked --offline --test v06_data \
  ten_million_synthetic_points_with_analytic_reference -- --ignored --exact
```

### 10.3 Experimental runtime and refusal controls

Use a separate Cargo target directory to preserve the default executable. The [opt-in workflow](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/.github/workflows/opt-in-quality.yml) runs each feature in its own job. For the standalone MAT7 adapter it primes dependencies with `cargo fetch --locked --manifest-path exchange/mat7-exact/Cargo.toml` before the offline steps. That preparation may need network access. Synthetic passes qualify only the named profiles.

```sh
set -eu
feature=runtime-foundation-experimental
out=target/r7-runtime
cargo clippy --locked --offline --features "$feature" --target-dir "$out" --all-targets -- -D warnings
cargo test --locked --offline --features "$feature" --target-dir "$out"
cargo build --locked --offline --release --features "$feature" --target-dir "$out" --bin ruat
bin="$out/release/ruat"
demo=examples/runtime_ordinary.rscript
"$bin" runtime-experimental --profile ordinary-f64-v1 "$demo" --result P
rc=0
"$bin" runtime-experimental --profile ordinary-f64-v1 "$demo" --result Missing || rc=$?
test "$rc" -eq 2
python -I -B validation/runtime-foundation-experimental.py "$bin"
```

For [the supplied script](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/examples/runtime_ordinary.rscript), require one JSON record, exit 0, `computed`, plan version 4, F64 shape `[4,1]`, column-major words decoding to `[58,139,64,154]` and two GEMM calls. The negative control must emit `R5_RESULT_NAME`, zero started kernels, no result, empty stderr and exit 2. [CLI tests](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/tests/runtime_experimental_cli.rs) additionally check wrong profiles, oversized or invalid input, overflow without partial disclosure, and legacy `calc` returning `[7,10,15,22]` row-major for the supplied 2×2 square test. This feature admits a bounded finite real rank-2 subset. Its [CLI](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_experimental_cli.rs) supplies a fixed false cancellation flag.

The [independent Python gate](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/runtime-foundation-experimental.py) retains an R5 label. Require all 36 literal routes and 18 GEMM cases, comprising 14 accepted cases with 611 serial binary64 output words and exact rational error checks, plus four expected nonfinite refusals. For each dot, the allowed absolute error is `4k·2⁻⁵³·Σ|aᵢbᵢ| + 4k·2⁻¹⁰⁷⁵`. The additional 250×1×400 outer product checks all 100,000 ones through JSON. Receipt counters describe scoped allocations and work. Measure peak process memory separately.

### 10.4 Recomputing the timing decision

The [frozen runner](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/f3-ordinary/r6-cli-bench-r2.py) times process launch through full JSON capture on one Linux x86-64 host, including startup, parsing, verification, execution and serialization. Each of [R6 HOLD](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/f3-ordinary/r6-native-storage-hold.jsonl) and [R7 PASS](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/f3-ordinary/r7-native-plan-pass.jsonl) has 380 records, including 14 preflights, 70 warmups and 280 timed launches. Across the two reports, only the candidate hash changes in the preregistration. Inputs match. The recorded exits are zero, stderr digests match empty output and stdout digests agree within each case. The files retain hashes in place of raw output streams.

| Synthetic m×k×n | R5 median ms | R7 median ms | Median paired ratio |
|---|---:|---:|---:|
| 2×2×2 | 1.247 | 1.263 | 0.996221× |
| 17×33×35 | 3.828 | 2.118 | 1.824075× |
| 32×32×32 | 4.366 | 2.325 | 1.884227× |
| 48×48×48 | 8.451 | 3.970 | 2.141750× |
| 60×60×60 | 12.616 | 5.746 | 2.151925× |
| 8×256×8 | 7.595 | 3.513 | 2.138602× |
| 250×1×400 | 11.768 | 11.580 | 1.037785× |

For each case, discard five warmup pairs. Use 20 timed pairs alternating AB and BA. Take the median of `old_ns/new_ns` within pairs. Only the 32, 48 and 60 squares enter the geometric mean. The required value is ≥1.05. For every case the candidate time median must be ≤1.10 times the old median, with a separate allowance of 0.1 ms added to the old median when it is below 1 ms. Recalculation confirms **R5→R6 0.995524× HOLD** and **R5→R7 2.055463× PASS**. R7 was slower in 18 of 140 timed pairs. The statistic supports a narrow same-host CLI comparison. It provides no MATLAB comparison, isolated GEMM speed, memory gain or other-platform timing.

| Executable | Recorded SHA-256 |
|---|---|
| Timed R5 | `62c8fa7dfb0ad1417bc09507837db35132229700baed3c8876913872534cf01d` |
| Timed R7 | `6b59d884e7207ead3dbca5a7db753a128b4903335f52c1090db011679069491a` |
| Linux CI runtime oracle | `3076e4841294435ed1698a5c44a2455fc83ab72a0292d989f3ba989a1f94c20e` |

The Linux CI digest differs from the timed R7 digest. Subsequent NV-00 independent inspection recovered both historical timed ELF files, matched the R5 and R7 digests above, and matched the respective pre-timing independent oracle logs (exit 0) to those exact bytes and the same synthetic fixture and validator. Both passed 18 GEMM cases (14 accepted, four refusals, 611 words), 36 literal routes and 100,000 output words. See the [NV-00 evidence binding](NUMVERIS-NV00-EVIDENCE.md). This binds historical timed bytes to correctness evidence. The public timing records still lack CPU model, precise compiler and build flags, and a reproducible full source-to-binary build mapping. The separate CI correctness result attaches only to its tested binary. The runner records affinity without setting it; it neither builds binaries nor enforces prior independent acceptance.

For a fresh comparison, set `R5_BIN` and `R7_BIN` to distinct trusted release executables and `NEW_JSONL` to a nonexistent path in a writable evidence directory. Verify hashes and provenance, use the same host, affinity, build profile and thread settings, and run both correctness gates first. The runner uses exclusive creation. Require exit 0 with a final `PASS` record. Preserve any `HOLD` with its raw samples. If the historic files are unavailable, identify new builds separately. The existing [published evidence](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/RUNTIME-NATIVE-PLAN.md) permits statistical replay without reproducing the exact binaries.

```sh
set -eu
test -x "$R5_BIN" && test -x "$R7_BIN" || exit 1
test ! -e "$NEW_JSONL"
python -I -B validation/runtime-foundation-experimental.py "$R5_BIN"
python -I -B validation/runtime-foundation-experimental.py "$R7_BIN"
python -I -B validation/f3-ordinary/r6-cli-bench-r2.py "$R5_BIN" "$R7_BIN" "$NEW_JSONL"
```

### 10.5 Keeping external evidence separate

Optional exchange replay uses a separate clean checkout with the standalone lockfile dependencies already cached. The three output directory names must be unused. Require all commands to exit zero, 49/49 for the native acceptance suite and each adapter script to finish its synthetic checks. These commands select the test and execution steps. See the opt-in workflow above for the additional formatting and lint checks.

```sh
set -eu
cargo test --locked --offline --features mat5-mxdouble-experimental
cargo run --locked --offline --features mat5-mxdouble-experimental --example acceptance
manifest=exchange/mat7-exact/Cargo.toml
adapter=exchange/mat7-exact/target
cargo test --manifest-path "$manifest" --target-dir "$adapter" --locked --offline
cargo build --manifest-path "$manifest" --target-dir "$adapter" --locked --offline --release
python -I -B exchange/mat7-exact/validation/synthetic_export.py \
  "$adapter/release/ruat-mat7-exact" mat7-ci-evidence
python -I -B exchange/mat7-exact/validation/synthetic_mixed.py \
  "$adapter/release/ruat-mat7-exact" mat7-mixed-ci-evidence
python -I -B exchange/mat7-exact/validation/synthetic_typed.py \
  "$adapter/release/ruat-mat7-exact" mat5-typed-ci-evidence
```

A [historical Simulink job](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/50002409306/job/154131645323) on [7ba23a3](https://github.com/yuchenmax88-wq/rust-matlab/commit/7ba23a33261941431716cff13acee31cbaf87523) used MATLAB 24.2.0.2712019 R2024b to generate an owned Constant → Gain → Outport model and verify its waveform. Its log explicitly excludes RUAT execution. The run now lists no downloadable artifact. The [bounded SLX adapter](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/exchange/slx-r2024b/README.md) requires a separately verified witness for authentic transport tests. Record external generation, carrier validation, import, execution and numerical comparison as separate results. Leave the end-to-end claim unverified until the same witnessed input passes every step.

### 10.6 Inspect both frozen timing records without a build

This read-only check runs from the pinned checkout with Python 3. It rejects incomplete pairs, reordered routes and inconsistent digests before recomputing the score. It validates the published records, without asserting that a particular binary produced them. Both historical decisions must match, including HOLD.

```sh
python -I -B - <<'PY'
import hashlib, json, math, statistics
from pathlib import Path

def verify(rows):
    assert len(rows) == 380 and rows[0]["type"] == "prereg"
    head = rows[0]
    assert (head["warmup_pairs"], head["timed_pairs"]) == (5, 20)
    assert head["compute_cohort"] == ["square32", "square48", "square60"]
    assert len(head["cases"]) == 7
    ratios, slower, ok = {}, 0, True
    for case, *dims in head["cases"]:
        data = [x for x in rows if x.get("name") == case]
        assert len(data) == 54 and data[0]["shape"] == dims
        pre = [x for x in data if x["type"] == "preflight"]
        assert [x["route"] for x in pre] == ["old", "new"]
        events = [x for x in data if x["type"] == "sample"]
        assert len(events) == 50
        assert len({x["stdout_sha256"] for x in pre + events}) == 1
        assert all(x["exit"] == 0 and x["ns"] > 0 and
                   x["stderr_sha256"] == hashlib.sha256(b"").hexdigest()
                   for x in pre + events)
        old, new = [], []
        for j in range(25):
            phase, i = ("warmup", j) if j < 5 else ("timed", j-5)
            pair = events[2*j:2*j+2]
            assert all((x["phase"], x["pair"]) == (phase, i) for x in pair)
            order = ["old", "new"] if i % 2 == 0 else ["new", "old"]
            assert [x["route"] for x in pair] == order
            if phase == "timed":
                t = {x["route"]: x["ns"] for x in pair}
                old.append(t["old"])
                new.append(t["new"])
                slower += t["new"] > t["old"]
        a, b = map(statistics.median, (old, new))
        ratio = statistics.median(x/y for x,y in zip(old,new))
        ratios[case] = ratio
        good = b <= (1.10*a if a >= 1_000_000 else a+100_000)
        ok = ok and good
        s = data[-1]
        assert (s["old_median_ns"], s["new_median_ns"]) == (a, b)
        assert s["nonregression"] == good and s["paired_median_ratio"] == ratio
    score = math.exp(sum(math.log(ratios[k]) for k in head["compute_cohort"])/3)
    verdict = "PASS" if ok and score >= 1.05 else "HOLD"
    assert verdict == rows[-1]["status"]
    assert math.isclose(score, rows[-1]["compute_geomean_paired_median_ratio"],
                        rel_tol=1e-13)
    return verdict, round(score, 6), slower

root = Path("validation/f3-ordinary")
for name in ("r6-native-storage-hold", "r7-native-plan-pass"):
    records = (root / (name + ".jsonl")).read_text(encoding="utf-8").splitlines()
    print(name, verify([json.loads(line) for line in records]))
PY
```

Expect `HOLD, 0.995524` and `PASS, 2.055463`, with 18 slower pairs for R7. A missing input is a blocker. Do not recreate it from the summary.

### 10.7 Project, graph and physics checks through the CLI

Use the default build from 10.2 in a fresh checkout. The following commands create a new working directory and leave all evidence there. [graph](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/main.rs#L429-L448) and [physics](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/physics_cli.rs) complete unchecked with 3. A code of 0 on [a workbench run](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/engineering_project/mod.rs#L578-L591) can reflect point checks alone. Inspect the independent status too. The [digital.graph](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/projects/digital.graph) sample at 6 ms must be 3 V. This runbook uses the public [RLC deck](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/V08-ACCEPTANCE.md), the existing [RLC graph](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/projects/rlc.graph) and a direct analytical check against all samples.

```sh
set -eu
bin=./target/release/ruat
e=$(mktemp -d ./target/acceptance.XXXXXXXX)
printf '%s\n' "$e"
rc=0
"$bin" graph projects/digital.graph "$e/digital" || rc=$?
test "$rc" -eq 3
"$bin" sample "$e/digital/waveforms.csv" output hold 0.006
cat > "$e/rlc.physics" <<'DECK'
ruat-physics 1
time 0.00001 s 0.030000000000000002 s
ground G
node Supply
node N1
node N2
voltage Drive Supply G 5 V
resistor R Supply N1 4 ohm
inductor L N1 N2 10 mH 0 A
capacitor C N2 G 100 uF 0 V
DECK
rc=0
"$bin" graph projects/rlc.graph "$e/graph" || rc=$?
test "$rc" -eq 3
rc=0
"$bin" physics "$e/rlc.physics" "$e/physics" || rc=$?
test "$rc" -eq 3
python -I -B - "$e" <<'PY'
import csv, json, math, sys
from pathlib import Path
for kind, current in (("graph", "I_A"), ("physics", "IL_A")):
    d = Path(sys.argv[1]) / kind
    assert json.loads((d / "result.json").read_text())["status"] == "unchecked"
    with (d / "waveforms.csv").open(newline="") as source:
        rows = list(csv.DictReader(source))
    assert len(rows) == 3001
    w = math.sqrt(960000.0)
    for i, row in enumerate(rows):
        t = i * 1e-5
        assert abs(float(row["time_s"])-t) <= 2e-14
        decay = math.exp(-200*t)
        v = 5*(1-decay*(math.cos(w*t)+200*math.sin(w*t)/w))
        a = 500*decay*math.sin(w*t)/w
        assert abs(float(row["Vc_V"])-v) <= 1e-8
        assert abs(float(row[current])-a) <= 1e-9
    print(kind, "PASS", len(rows))
PY
```

Require both PASS lines. The added comparison checks current and voltage only. Independently audit KCL, source work and heat in `audit.csv` before accepting G. To run the historical discrete hybrid studies, provide trusted earlier binaries that reject the corresponding new binding and unused output paths. Read [check_hybrid_multirate.py](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/check_hybrid_multirate.py) and [check_branch_readings.py](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/check_branch_readings.py) before choosing baselines. Supplying the current executable twice invalidates the refusal control.

```sh
set -eu
python -I -B validation/check_hybrid_multirate.py "$NEW_CLI" "$PRE_V12_CLI" "$NEW_OUT12"
python -I -B validation/check_branch_readings.py "$NEW_CLI" "$PRE_V13_CLI" "$NEW_OUT13"
```

**Authorized reference lab only.** In a separate fresh checkout, export each of the three [legacy scripts](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/PARITY.md) to its specified relative directory. Then use the existing [matlab_reference.m](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/matlab_reference.m) on a licensed external host. The nine variables must match shapes and satisfy `abs(error) ≤ 1e−11 + 1e−10·abs(reference)`. Archive version, output and exceptions. These cases do not establish syntax, warning, workspace or performance parity. The consumer distribution never needs this lab.

```sh
set -eu
mkdir out
for case_name in fit solve signal
do
  ./target/release/ruat calc "examples/$case_name.m" "out/$case_name"
done
matlab -batch "addpath('validation'); matlab_reference"
```

**Review verification.** The read-only statistic in 10.6 was checked against both published JSONL files. Each retained its historical decision and an incomplete copy was rejected. The voltage and current comparison in 10.7 was tested on two in-memory analytical CSV fixtures with the expected column names. Both 3,001-row fixtures passed. A 1 mV change at sample 2017 failed. This tests the comparator only. The CLI and external lab commands remain instructions for a later authorized run.

## 11. Engineering oversight and agent protocol

### 11.1 Authority and isolation

| Role | Responsibilities | Boundary |
|---|---|---|
| Coordinator / reviewer (小昱) | Own priorities, reconcile work against current main, approve exact scope, rights, costs and acceptance plan. Assign disjoint worktrees and reserve integration order. Decide accept, narrow, hold or return. | Planning does not authorize feature work, external uploads, use of private local machines, spending, merge or release. Each needs its own applicable authorization. |
| Implementer E | Reproduce the fixed baseline, isolate changes, implement one reversible slice with tests, update docs and measurement receipts, report all attempts. | Cannot approve own change, alter frozen oracle or threshold, inspect withheld labels, widen permissions or publish. |
| Independent verifier V | Before implementation, author or review the independent reference, withheld variants, refusal controls and error model. After submission, rebuild a clean tree, exercise user routes, challenge assumptions and sign a scoped verdict. | Separate worktree, target directory, caches where material and evidence destination. No product fixes, candidate-generated goldens or shared mutable expected outputs. |
| Integration / release owner | Verify exact tree, independent decision, notices, package manifests, upgrade/recovery and target matrix, then obtain publishing authority. | A passing job does not authorize release. Do not retag or replace the RC. |

A role may be automated. Record the actual authorized provider, requested model/effort and returned receipt when available. A specified model or budget is a constraint. Stop that assignment and identify the missing capability if unavailable. Never infer a runtime identity from prose. Use public or explicitly consented inputs only. Do not send private source, models, license identifiers, hostnames, tokens or user paths to public logs.

### 11.2 Work order and receipt forms

Copy one card per independently reversible change. Fields marked pending must be resolved before the dependent run. Hash the approved plan, fixture manifest, runner and independent reference separately. A new input or threshold creates a new attempt. Use the same ID in code review, console outputs, evidence and the capability ledger.

| Field | Example task card, proposed and unassigned |
|---|---|
| task / owner / revision | NV-A01-01 · E and V pending · review 小昱 · base fa0c0aa0379f1237b763de01a59b91e15df46ea6 subject to recheck · no target branch authorized |
| scope / non-goals | A01, F1, case A. Exercise COW behind an explicit experimental boundary. Preserve default features, legacy data and plan v4 receipts. No new runtime dependency, default switch or release change. |
| inputs and allowed paths | Proposed `src/value_foundation.rs`, `src/value_views.rs`, isolated integration tests and progress docs. Approve any runtime interface change separately. Use only generated public arrays. |
| prerequisites | Freeze ownership ADR, proposed feature route, memory scope and exact expected error codes before implementation. Record compiler/target, host policy, rights, CPU/thread, time and storage quota. |
| procedure / exit | Run 10.2–10.3 before and after. Add A and a withheld overlap case through the agreed route. Require bit equality, preserved aliases, copy counts and byte-short refusal. No pass from a test-only helper alone. |
| rollback | Disable the experimental route and restore the prior isolated build. Reopen saved inputs, replay 10.2 and confirm unchanged data and legacy behavior. Store both failed and restored receipts. |

**E handoff.** Include task and attempt IDs, base/candidate tree and commit if issued, patch inventory and rationale, feature/lock deltas, exact build and commands, platform versions, hashes of inputs, executable and outputs, raw logs with exits, resource traces, known limitations, skipped checks and rollback rehearsal. List both failed and successful attempts. Leave a new empty evidence destination for V. Never attribute a future commit hash.

**V verdict.** Return the following fields even on failure. The independent reference must not import product kernels. Record shared algorithmic ancestry and use a second method for critical results. Distinguish a rebuilt verifier binary from the candidate submitted for timing. Run the oracle on the actual measured bytes before timing and recheck the digest after timing. If exact reproduction differs, retain both digests and explain what was compared.

| Required field | Fill with evidence |
|---|---|
| Identity | Task, attempt, actor, environment, clean-tree proof, source/runner/oracle/fixture/binary digests, command, timestamps, rights and storage location. |
| Correctness | Cases × platform × profile × direction. Expected and actual values, worst index/units, residuals, negative controls, rollback, independent source and unexplained differences. |
| Performance and risk | Raw trial IDs, statistic, uncertainty, memory high-water mark, failure and cancellation cost, license/security changes, undisclosed fallbacks and excluded cells. |
| Disposition | GO for named rows only, HOLD for missing evidence, NO-GO for failed acceptance. Include reason, owner, next smallest experiment and conditions for invalidation. |

### 11.3 Failure, rollback and versions

1. Freeze the failed tree, raw outputs and prior accepted state. Mark the affected rows and downstream dependencies blocked. A timeout, unavailable runner, expired artifact or missing rights means HOLD. A numeric mismatch, silent loss, bypass, unexpected network access, corruption or release-budget violation means NO-GO for the affected contract. Quarantine sensitive evidence and disclose only a sanitized reproduction.
2. Reproduce on the last known good and candidate with the same manifest. Localize by layer. A faulty oracle needs independent correction, a new version and both reruns. A flaky pass after retry stays unsettled until explained. A changed scope cannot inherit an earlier verdict. If the host disconnects, inspect existing receipts and destination hashes before retrying.
3. Before merge, withhold the candidate or disable the feature in the isolated build. After an authorized integration, use a reviewed revert commit or restore the previous signed bundle. Never reset shared history or force push. Restore the pre-migration copy if schemas are incompatible. Verify launch, original file hash, reopen, accepted checks and no orphan processes. Reopen every dependency the failure could have invalidated.
4. Follow [AGENTS.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/AGENTS.md) and [CONTINUE.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/CONTINUE.md) for authorized development. Record status, branches, recent history and actual remote head, preserve unrelated edits, and use a fresh branch/worktree. Keep changes small and independently reversible. Include tests, rationale, relevant README, contracts and progress with each change. Run both Git whitespace checks, inspect staged paths and exclude local outputs and credentials. No commit, push, merge, tag or distribution is implied here.
5. Version public APIs, language dialects, numerical profiles, project schemas, plugin ABI, reference packs and distribution independently. Patch fixes must honor declared semantics. Add compatible opt-ins under a minor release. Breaking changes need an explicit migration and major boundary for stable contracts. Tag a new prerelease for changed artifacts. Pin manifests, checksums, toolchains and notices. Revalidate the actual merge tree, installer and rollback on each target. Preserve immutable prior versions and separately verify remote receipt after any authorized push.

## 12. Rolling delivery and decisions for review

### 12.1 Dependency gates and deliverables

Use P0–P4 as dependency stages under the existing architecture gates. F5 inventory, F6 measurement, platform prototyping, source rights and external fixture acquisition begin at P0. Promote each family independently when its prerequisites pass. Later stages retain prior acceptance. The RC version number cannot advance a gate.

| Stage · priority | Entry and deliverables | Mandatory exit and stop condition |
|---|---|---|
| P0 · immediate · F1/F2 slice | Pin main and immutable RC separately. Deliver gap ledger, original public baseline, value/IR decisions, test-only vs reachable inventory, independent A/B vectors, replay and failure traces. R7 supplies a dense starting point. | Demonstrate column-major typed values, sparse creation and application, span/IR verification, plan reuse and atomic refusal in one bounded native path. The first rank-2 F64 A01 slice is not full N-D case A; A02 must replay one plan with two inputs through an explicit user entry point. Mark private proof separately. No default change. Hold if only a helper is reachable. |
| P1 · next · F1/F2/F3 | P0 contracts accepted. Deliver public experimental N-D/COW and typed input bridge, control flow, functions, call frames, cancellation and CPU backend seam. Ship a movable demonstration project with workspace, dense and sparse solve and report. | A/B target rows, bounded native function/loop, rebind and cancellation subrows of C, plus a known-solution linear regression before D. Full C closure, class, debugger and unchanged .m compatibility rows qualify separately and do not inherit a P1 pass. Rebind in two sessions, cancel and reopen, check actual copied bytes and peak memory. Keep old snapshots and `calc` working. Stop on state leakage or implicit conversion. |
| P2 · F3/F6 | P1 numerical contract. Deliver reusable factors, sparse direct/iterative selection, general FFT, optional qualified providers, profile specification, versioned host budgets and scale ledger. | D/E, adversarial scales, rank/conditioning, repeated RHS and memory ladders. Authorize a faster provider only for passing workloads. Preserve reference routes on unsupported targets. |
| P3 · F4 plus F3 | Start residual interface review during P1, require P2 solver evidence to promote. Deliver component registry, structure checks, consistent initialization, sparse MNA/DAE, hybrid time, hierarchical controller, control-to-physical project and recovery. | F–H, old v12/v13 and RLC regression, independent external reference, full event and conservation traces, rejected inputs and edit/export/reopen. Hold the relevant domain if the reference model differs. |
| P4 · F5/F6 by product | Require the relevant P1–P3 slices. Deliver versioned .m compatibility, model and file import/export, debug and app tooling, three native desktops, independent offline bundles, SDK, toolbox and deployment lanes. | C target-release rows and J–L in each claimed environment. Require genuine inputs, an unseen real project and upgrade/rollback. Missing OS, license, board or service cannot pass by proxy. |
| Continuing closure · F1–F6 | Expand D01–D18 per reference release. Deliver gap reports, migration cookbook, longitudinal performance and compatibility evidence, support policy and reproducible archives. | A scoped replacement claim needs every required row V and a repeatable project journey on that exact scope. Any unresolved required dependency prevents a full claim. Reopen on upstream or user-workload drift. |

### 12.2 First work orders after review

| Order | Dependency and candidate deliverable | Independent challenge |
|---|---|---|
| NV-00 | No feature change. Resolve the source/CI/timed-binary identity gap where records exist. Freeze legacy, R7, MAT and hybrid acceptance manifests. Record any irrecoverable gaps. | Recalculate raw summaries in 10.6, check job SHA and build recipe, verify that deliberate omission fails. Recovered historical R5/R7 bytes are bound to their independent correctness logs; missing build provenance and CPU details still bar a reproducible historical timing build. |
| NV-A01-01 | After NV-00 scope freeze, adopt the 11.2 card and specify the smallest opt-in observable value operation. | Verify COW, signed strides, copied bytes and untouched older results. Do not widen old budgets to obtain a pass. |
| NV-A01-02 | Rank 1–8 native F64 values and checked strided views through the shared typed compiler, VM and mixed driver (V for the scoped Linux implementation, see [qualification](NV-A01-02-ARRAY-MIXED.md)). | Require actual zero-copy affine views, explicit materialization, owner/slot accounting and raw numerical evidence; preserve old profiles. Additional dtypes, general indexing and mixed native CSC admission remain open. |
| NV-A02-01 | After descriptor and duplicate rules, connect bounded sparse construction and application to the same verified native plan with separate opt-in admission. | Use B, one-plan/two-input replay through the user entry point, withheld zero patterns, bad pointers and interrupted replay. Verify no dense allocation and exact rollback. |
| NV-A02-02 | Introduce canonical immutable CSC as a first-class value in the qualified typed numerical path (V for the Linux scope, see [qualification](NV-A02-02-MIXED-CSC.md)). | Same mixed scheduler, physical ownership, native SpMV, independent numerical and resource evidence; mixed construction and persistence remain open. |
| NV-A03-01 | After A01/A02, add HIR binding, one bounded function, loop and indexed update, host cancellation and project persistence under a separately approved contract. | Reuse one plan on distinct inputs, alter captured data, fail inside a nested call, compare scope and clean reopen. |
| NV-A04-01a | Introduce a reusable opaque ordinary finite F64 LU factor resource for typed native arrays (scoped Linux V, see [qualification](NV-A04-01-LU.md)). | Exact pivot-step history, factor-once repeated or multi-RHS solve, affine direct acquisition, capacity/alias evidence, deterministic refusals and independent numerical comparison. Separate performance, QR and sparse factorization gates. |
| NV-REF / NV-DEP | Parallel with NV-00. Acquire lawful fixture descriptors, inventory target releases and exact optional dependencies. Preregister D, E, G and J. Design API adapters without enabling them. | Check data rights, derivative notices, genuine producer chain and independence. No dependency adoption without an explicit decision record. |

**Review rhythm.** At every handoff compare actual scope, unresolved harms, stale results, budget variance and blocked dependencies. Keep a near-term queue limited to changes with frozen entry conditions, a next queue for dependent work and an exploratory queue for alternate providers and new products. Reorder for correctness, silent loss, unsupported critical paths and dependency leverage before speed. Reserve an independent verifier before starting implementation. Archive decisions with alternatives, dissent, reason, owner and recheck condition. If acceptance arrives late, defer promotion while unrelated evidence work continues.

**Release statement template.** “For [target product and update], [named input class] on [OS/architecture], [artifact digest] completed [operations] under [accuracy and resource contract]. Independent [reference] met [frozen thresholds]. [Known losses, rejected modes and unverified dependencies] remain.” Leave out a speed comparison unless that exact lane passed section 8. No version number, test count, catalog size or isolated benchmark can substitute for that statement.

External reference: [SciRS2 v0.6.7 architecture and proposed independent regression lessons](REFERENCE-SCIRS2-v0.6.7.md). No dependency or parity claim.


A04-04c2: [shared ordinary LU one-norm condition heuristic](NV-A04-04C2-LU-CONDITION.md), reusing the SPD flow and true transpose inverse, with one scratch and explicit bounded non-certified semantics.
Next [canonical CSC / symbolic / numeric / multi-RHS / pivoted MNA research](REFERENCE-SPARSE-DIRECT.md) draws architecture lessons from faer, SciRS2/OxiBLAS and SuiteSparse without adopting dependencies.

NV-A04-SPARSE-01a: [reusable canonical CSC symbolic plan](NV-A04-SPARSE-01A-SYMBOLIC.md) has independent optimized 100,000-order diagonal structural evidence. Numeric LLT remains a separate stage.

NV-A04-SPARSE-01b: [one reusable numeric sparse LLᵀ factor](NV-A04-SPARSE-01B-LLT.md) has independently verified real 100,000-order diagonal factors, strict original pattern rebinding and explicit work admission. Multi-RHS solve remains separate.
