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
  <a href="https://github.com/yuchenmax88-wq/rust-matlab/releases/tag/v1.0.0-rc.1">Historical RC</a> ·
  <a href="docs/demo/README.md">Interactive demo</a> ·
  <a href="docs/ROADMAP.md">Roadmap</a> ·
  <a href="docs/NUMVERIS-ARCHITECTURE-AND-GATES.md">Architecture &amp; gates</a> ·
  <a href="LICENSE">MIT license</a>
</p>

<p align="center">
  <a href="https://github.com/yuchenmax88-wq/rust-matlab/actions/workflows/quality.yml"><img src="https://github.com/yuchenmax88-wq/rust-matlab/actions/workflows/quality.yml/badge.svg?branch=main" alt="Quality CI"></a>
  <a href="https://github.com/yuchenmax88-wq/rust-matlab/actions/workflows/opt-in-quality.yml"><img src="https://github.com/yuchenmax88-wq/rust-matlab/actions/workflows/opt-in-quality.yml/badge.svg?branch=main" alt="Opt-in quality CI"></a>
</p>

> **Development reset: current main is the only development target.** The old RC is historical and no longer maintained or targeted for compatibility. Numveris (数理求真) is a working name; the formal rename waits for full foundation acceptance. Repository and executable names remain unchanged. See the [current single-engine decision](docs/NUMVERIS-SINGLE-ENGINE-DECISION.md).

> **Development script entrypoint changed:** `ruat calc` now uses the primary ordinary-F64 typed runtime (schema 3, native sparse input optional), with no old Workspace fallback. Old calc positional export/CSV and legacy language syntax are intentionally unsupported here. See [typed calculation](docs/TYPED-CALC.md) for the current scope and remaining migration boundaries.

## Development snapshot · 2026-12-30

| Track | Verified status |
| --- | --- |
| Historical prerelease (unsupported) | [v1.0.0-rc.1](https://github.com/yuchenmax88-wq/rust-matlab/releases/tag/v1.0.0-rc.1), a historical prerelease, not maintained or a current compatibility target. |
| Last fully qualified GitHub checkpoint | [`81ebb4e`](https://github.com/yuchenmax88-wq/rust-matlab/commit/81ebb4eccf63c4fd645124b71d9354636668b1e6): N1c2b coupled original defect refinement; [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52757537791) and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52757537887) both succeeded. |
| **Genuine native MNA Backward Euler continuation (N1d1b)** | Authenticated immutable predecessor and explicit target, same solver and strict physical energy audit, real branch lineage and parent-independent ownership. Independent V15 + authority/R8, old Initial31 raw exact, 100,000 connected RC nodes / 200,000 unknowns, no adaptivity or BDF2 acceptance. Default 1,186 and expanded 1,224 passed; remote CI pending. [API and evidence](docs/NV-NATIVE-MNA-BE-ACCEPTANCE.md) |
| **Authenticated native MNA Initial state (N1d1a)** | One retained nonlinear terminal plus strict physical audit, genuine repin/move, immutable lineage and zero-step initial time. Independent V22/R8 and old 55 raw records exact, 100,000 connected RC nodes / 200,000 unknowns, no elapsed-time advance. Default 1,184 and expanded 1,222 passed; [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52772475054) passed, opt-in CI pending. [API and evidence](docs/NV-NATIVE-MNA-ACCEPTED-STATE.md) |
| **Authenticated native MNA physical-law audit (N1d0)** | Shared authored R/V/I/C/L KCL, power, storage and discrete energy diagnostic. Initial/BE/BDF2, no accepted-time claim. Independent V34/R10, old 320 raw lines identical, 100,000 connected RC nodes / 200,000 unknowns. Default 1,183 and expanded 1,221 passed; [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52765684500) and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52765684470) passed. [API and evidence](docs/NV-NATIVE-MNA-PHYSICAL-AUDIT.md) |
| **Native MNA exact coupled defect refinement (N1c2b)** | One shared GMRES, explicit original-row merit, at most one correction within cumulative budget, strict original audit. Independent V11/R6, 131,072 connected nodes / 393,216 nonzeros; default 1,182 and expanded 1,220 passed, both remote CI passed. [API and evidence](docs/NV-NATIVE-MNA-EXACT-DEFECT.md) |
| **Exact original sparse row defect (N1c2a)** | Genuine rectangular CSC/RHS/candidate, one authenticated row plan and exact signed products, scaled magnitude bounds beyond binary64 range. Actual independent 100,000 sparse rows and debug/O3 numerical/resource audits; 1,219 expanded tests passed, both remote CI passed. [API and scope](docs/NV-EXACT-CSC-ROW-DEFECT.md) |
| **Native MNA explicit exact-original singleton proof (N1c1)** | Shared GMRES, optional retained original RHS, exact proven columns, normalized residual recheck when changed, original-equation audit. Public 100,000 nodes and tiny BE-inductor anchor; independent V4/R6 debug/O3, 1,217 expanded tests passed, Remote standard and opt-in passed. [API and scope](docs/NV-NATIVE-MNA-EXACT-SINGLETON.md) |
| **Native MNA shared mode correction (N1b)** | Same authenticated mode/history through one audited GMRES and bounded controller; actual A/V row units, disjoint coefficient/reevaluation work, typed original-audit refusal. Linux independent V5/R5, 262,144 unknowns one BE direction, full default 1,177 and four-feature 1,215 tests passed; strict mixed audit refusal retained. Standard CI passed; opt-in run cancelled (not a full qualification). No time integration. [API and scope](docs/NV-NATIVE-MNA-MODE-CORRECTION.md) |
| **Native MNA shared mode evaluation (N1a)** | One authenticated R/V/I/VCCS/C/L/diode catalog and structural union; Static/Initial/BE/BDF2 represented F/J, immutable history, mode-dependent residual units and separate coefficient work. Linux independent V18/70 rows, 23 domain controls and R10 groups, 100k electrical nodes/200k unknowns, full default 1,176 and four-feature 1,214 tests passed; standard and opt-in CI passed. Evaluation only, not a transient solver. [API and scope](docs/NV-NATIVE-MNA-MODE-EVALUATION.md) |
| **Native MNA bounded iterative controller (D3c)** | Explicit dedicated context/permit and policy; initial represented tolerance or audited shared-direction trials, strict bounded descent and damping backtracks, typed limits and actual resource receipts. Linux mathematical/resource and 100k-node optimized gates passed. [API and scope](docs/NV-NATIVE-MNA-CONTROLLER.md) |
| **Native MNA retained-direction foundation (D3b)** | One shared candidate scale/add operation; owned single-trial semantics unchanged, true borrowed audited direction across explicit applications, constant-size genuine origin authentication. D3b itself is the internal foundation reused by D3c. [Architecture and evidence](docs/NV-NATIVE-MNA-DIRECTION-LEASE.md) |
| **Native MNA owned evaluation foundation (D3a)** | Real owned F/error/J and optional compact CSC parts, authenticated short input reborrow and unchanged public evaluation/correction facade. No new numerical solver or iteration controller. [Architecture and evidence](docs/NV-NATIVE-MNA-OWNERSHIP.md) |
| **Native damped MNA trial (D2)** | One shared GMRES correction with explicit damping and either represented A/V residual tolerance or strict bounded dimensionless merit descent; real reevaluation, exact dyadic ratio comparisons, actual scale/acceptance receipts and typed rejection. Continuation is not convergence; no automatic retry. [API and evidence](docs/NV-NATIVE-MNA-DAMPED-TRIAL.md) |
| **Native ordinary diode evaluation (D1a)** | Static Shockley diode in the same authenticated native MNA structure, authored F/J and resource ledger; packed positive finite Is/nVt, scaled ordinary binary64 law and typed representability refusals. No general nonlinear convergence or verified exact law claim. [API and evidence](docs/NV-NATIVE-DIODE-EVALUATION.md) |
| **Native static MNA correction (N0c)** | Same authenticated source and authored residual/Jacobian, one shared GMRES correction, original represented-equation enclosure and final independently reevaluated A/V residual checks. Actual 100,000-node diagonal correction with 200,000 devices, one iteration, bitwise analytical solution and zero KCL bound in the tested case. No rank, uniqueness, nonlinear convergence, DAE or performance claim. [API and evidence](docs/NV-NATIVE-MNA-CORRECTION.md) |
| **Native static MNA evaluation (N0b)** | Authenticated R/V/I/VCCS source + arbitrary iterate → authored residual, stamp-summation error, and numeric Jacobian; shared structural CSC owners or exact-zero numeric compaction. Actual Linux O3 49 independent math cases, 5/5 resource groups and true 100,000-node diagonal and one-column evaluation passed; 1,199 expanded tests passed; remote evidence pending. No solve, DAE or MATLAB comparison. [API and evidence](docs/NV-NATIVE-MNA-EVALUATION.md) |
| **Authenticated static MNA structure (N0a)** | Native R/V/I/VCCS source and reusable structural CSC, separate from numerical nonzeros; zero/canceling contacts retained and terminal ground distinct from real voltage branches. Actual Linux O3 independent54 structures (1,888 touches/1,535 unique) and 7/7 resource groups and actual 100,000-node diagonal and one-column structure passed. No numeric solver/rank/DAE or performance claim; 1,197 expanded tests passed; remote CI pending. [API and scope](docs/NV-NATIVE-MNA-STRUCTURE.md) |
| **Native dynamic scalar reads (C3d1)** | One-based evaluated scalar indexing in the shared VM, including real array reduction and lexical functions; exact finite integral bounds, one actual selected-word owner, no wholesale view materialization. Independent Linux O3 34 successes/20 refusals and three sessions/23 records, huge stride-zero logical views with 24 B numeric peak. Independent 6/6 resource groups and 1,195 expanded tests passed; remote platform gates pending. Dynamic assignment and ranges are separate. [Scope and examples](docs/NV-C3D1-NATIVE-DYNAMIC-INDEXING.md) |
| **Native indexed assignment and copy-on-write (C3c2)** | Same typed VM for `A(2)=9`, `A(:,2)=[9;8]`, signed ranges and multi-axis static assignment. Nonempty assignment writes one new canonical logical target owner; prior aliases and views keep their original backing, and a compatible empty selection retains the target owner. Scalar expansion, exact linear element count and exact multi-index selection shape. Independent Linux O3: 81/81 fresh cases and 20 persistent records passed; actual resource 8/8, full feature union 1,182 passed. C3c2 assignment remains static; no dynamic assignment, resizing, deletion or direct strided file export. [Scope and reproducible smoke](docs/TYPED-CALC.md#native-indexed-assignment-and-copy-on-write-c3c2) |
| **Experimental native GEMM profile (P2)** | Explicit scalar-FMA or native x86-V3 FMA selection on the shared typed VM; default ordinary-F64 is unchanged. Linux independent V133/R12 and same-host performance gates passed (512/1024 complete CLI 1.62×/1.85×); Windows GNU has a separate actual-platform gate and unsupported targets refuse fast execution. [Scope and offline commands](docs/NV-P2-OPT-IN-GEMM.md) |
| **Native one-based indexing and logical views (C3c1)** | Column-major linear and multi-axis static selectors, `end`, colon and signed-step ranges, true affine owner-sharing views and one paid direct gather only when non-affine. Direct checked JSON/REPL logical presentation without full materialization. Independent Linux O3 90/90 fresh cases, three persistent sessions/17 records, actual resource 8/8 groups including 21 real gather/read cancellation cuts. Indexed assignment is C3c2 above; direct strided file output remains a separate next step. [Scope and reproducible smoke](docs/NV-C3C1-NATIVE-INDEXING.md) |
| **Native ordinary multi-dimensional arithmetic (C3b)** | Same typed native VM for `+`, `-`, `.*`, `./`, scalar multiplication and rank-two matrix multiplication; leading-axis singleton broadcasting, parentheses, checked finite ordinary F64. Independent Linux O3 97/97 fresh cases, two persistent sessions/12 records, actual resource 7/7 groups including 18 real cancellation cuts and true broadcasting/alias/owner checks. No arbitrary MATLAB compatibility or performance claim. [Scope and reproducible smoke](docs/NV-C3B-NATIVE-BINARY.md) |
| **Native calc and workbench (C3a)** | Default dense calc / Workbench source and REPL converge on one verified native VM and actual tracked owners: source literals, fill/zeros/ones, aliases, views/materialization, scale/GEMM, structured control and lexical calls. Named inputs and selected streamed results remain explicit. Independent Linux O3: 85/85 fresh cases, 5 persistent sessions/26 records, 24 resource/route controls and actual 2M-element stream passed. Optimized resource 6/6 groups, 18 real constructor chunk cancellation cuts. No old dense fallback; C3b now adds scoped infix arithmetic above. C3c1/C3c2 add the scoped indexed reads and assignment above; no MATLAB-equivalence or automatic hardware claim. [Scope](docs/TYPED-CALC.md) |
| **Default native REPL (C3a)** | Same persistent tracked context, last assignment descriptor, explicit :get / :vars / :budget, alias sharing and transactional state swap. Current independent native 5/5 persistent sessions and 26 records passed; previous bounded-default REPL evidence is historical. [Scope](docs/TYPED-CALC.md#stateful-primary-typed-repl) |
| **Shared physical device stamps** | Internal capacitor and inductor Initial/BE/BDF2/Event stamping, signed storage readings and residual finalization are now shared instead of repeated in the parsed path. Independent Linux O3 physical replay: four rational synthetic networks, 119 actual audit rows, observed V/A/W absolute differences no greater than 8.89e-16. Existing DC path retains static semantics. [Reproduce](validation/native-transient-t0/README.md) |
| **Native passive transient host (T1)** | Actual immutable source, Initial state and reusable fixed-step BE plan for passive R/C/L with independent constant V/I; shared physical stamps and the one native CSC GMRES, explicit exact-prior/singleton proof policies and mandatory original row/KCL/storage/power/BE energy audit before publication. Experimental typed host, not general DAE/Simulink or a MATLAB speed claim. [Scope and public regression](docs/NV-NATIVE-RLC-TRANSIENT.md) |
| **Shared residual/linearization foundation (T2a)** | One explicit method/time/history evaluation and typed device-stamp ingress into the common physical residual/Jacobian kernel; native RHS and audit share the same actual borrowed interval, with no duplicate C/BE/BDF2 stamp body or fabricated energy. Independent Linux O3: 28 seam cases, 68 native transient state records, 92,715 exact resource markers and 188 paid cuts passed; broader feature union 1,186/0/25. At T2a, public native transient was still Initial/fixed-step BE only. [Scope and reproduction](docs/NV-NATIVE-RESIDUAL-FOUNDATION.md) |
| **Native adaptive RLC controller (T2c2c2)** | One actual audited plan and trial per advance, first two accepted BE then BDF2, exact represented step/time policy, genuine three-state ring, authentic rejected prepaid sum. Explicit dedicated resource quote and permit; no hidden retry or fallback. Linux O3 V4/29 cases and R7 passed; local 1,195 expanded tests, zero failures. [Scope and reproduction](docs/NV-NATIVE-ADAPTIVE-RLC.md) |
| **Native disjoint prepaid accounting (T2c2c1)** | Actual successful CSC debit and Stage B auxiliary prepayment receipts, no double counting or fictitious partial total. Independent accepted, threshold-rejected and uncertain controls; identical prior numerical results. [Scope and reproduction](docs/NV-NATIVE-DISJOINT-PREPAID.md) |
| **Manual native storage indicator (T2c2b)** | Source-bound storage tolerances and genuine history; one audited BE/BDF2 trial, outward squared indicator bounds and typed accept/reject/uncertainty with rollback. Independent 279 manual profiles: 208 accept, 71 threshold reject; default 1,159/0/25, expanded 1,193/0/25, full offline WASM passed. Not an adaptive controller or certified global error bound. [Scope and reproduction](docs/NV-NATIVE-STORAGE-INDICATOR.md) |
| **Shared private audited trial transaction (T2c2a)** | One real implicit solve and rigorous physical audit, with a genuine precommit decision, cancellation priority and honest unsealed rejection work. Independent O3 44 steps / 21 actual rejection/retries; default 1,158/0/25, expanded 1,192/0/25, full offline WASM passed. No public callback, automatic retry or adaptive error controller. [Scope and reproduction](docs/NV-NATIVE-PRIVATE-TRIAL.md) |
| **Native prescribed nonuniform BDF2 (T2c1)** | Genuine previous-interval seal, shared solver and signed variable-grid energy audit; exact bounded capacitor voltage-history proof without weakening the physical tolerance. Independent Linux O3: 117 accepted states / 105 implicit plans; default 1,157/0/25, expanded 1,191/0/25, full offline WASM passed. No adaptive stepping or generic DAE claim. [Scope and reproduction](docs/NV-NATIVE-NONUNIFORM-BDF2.md) |
| **Native fixed BE/BDF2 and equation refinement (T2b)** | Authenticated adjacent history, reusable fixed-step plans, one physical residual/Jacobian and CSC GMRES path, bounded authored correction and deterministic certified sparse row proposals; actual precommit physical and method-specific energy audit. Independent Linux O3: 94 accepted physical states, 78 actual implicit decisions, 99 released A probes and 15 private selector controls; actual A/B resource gates 5/5 each. Full default 1,155/0/25 and feature union 1,189/0/25, both standard and opt-in GitHub CI passed on that commit. Linear RLC with constant independent V/I only; no general DAE or performance claim. [Scope and reproduction](docs/NV-NATIVE-EQUATION-REFINEMENT.md) |
| **Native lexical user functions** | One typed program/compiler/VM for `function R=f(X); …; end; Y=call(f,A);` with lexical local frames, explicit arguments and return, one compiled body per function and genuine shared array owners. Independent O3 62 fresh cases and six persistent sessions/29 records pass, including 10,001 actual calls and 100,003 streamed output words. Actual independent resource/cancellation 5/5 groups, including 12 selected call-lifecycle cancellation points; initial monomorphic 1–8 arguments, no recursion or persistent function registry. [Scope](docs/TYPED-CALC.md#native-lexical-user-functions) |
| **Native structured control flow** | `if lt(a,b); …; else; …; end` and `repeat(N,MAX); …; end` run on the same verified numeric region VM in native calc and persistent sessions. Branch signatures and loop-carried shapes are checked before execution; actual count is captured once, unused branches/zero iterations perform no numeric work, and failures do not publish partial bindings. Independent optimized 55 fresh cases and four persistent sessions/19 records passed; actual resource/cancellation 8/8, including a 10,001-iteration streamed calculation. [Current language scope](docs/TYPED-CALC.md#native-structured-control-flow) |
| **Unified native program boundary** | Fresh native calculation and persistent native session now compile one verified immutable numeric region and execute via the same staged binding/VM path. Direct input signature recheck, no alternate interpreter. Linux default 1,124 passed, 0 failed; optimized actual 150 case/session groups including 23 persistent sessions/109 records passed. Native structured control and lexical functions share the scoped path above. [Scope](docs/TYPED-CALC.md#unified-native-program-boundary) |
| **Tracked native persistent REPL** | `ruat repl --native-session` retains one actual resource context and immutable rank-N owners across requests; zero-copy aliases/views, explicit materialization, canonical `:load`/`:get`/`:save`, cumulative budgets and atomic line rollback. Independent optimized CLI 23 sessions/109 records and resource 8/8 pass, including dead-register lifetime versus actual peak, 12 state cancellation cuts, two paid reads and four file-publication controls. Existing 183 calc/REPL/N-D projections still pass. No hidden legacy runtime or whole-workspace file persistence claim. [Scope and reproduction](docs/TYPED-CALC.md#tracked-native-persistent-repl) |
| **Actual native N-D affine host** | Rank0–8 checked affine views, permutation/negative stride/singleton broadcast/equal-count canonical reshape share immutable tracked owners; explicit resource-backed materialization. Independent V 13 cases, 35 states and true400,012-word rank3 gather; R6/6 and26 exact actual cancel cuts on the frozen host. Current default native CLI uses the same layout and owner with explicit NVARRAY1 carrier and materialization; independent actual rank4 400,012 raw output words exact, no implicit gather. [Host evidence](docs/NV-RES-NATIVE-ARRAY-HOST.md) · [Native script and file scope](docs/TYPED-CALC.md#native-n-d-arrays-zero-copy-views-and-explicit-materialization) |
| **Actual default CLI 10M file roundtrip** | Native finite F64 carrier with atomic no-replace file publication, independent exact streamed word/hash roundtrip over 10M nonconstant values, two actual 80,000,024-byte result files; each numeric peak160,000,000 bytes; separate supervised 1.115/0.911 s wall observations. No power-loss durability or MATLAB ratio claim. [Evidence](docs/NV-RES-NATIVE-STREAM-GEMM.md) |
| **Ordinary GEMM performance baseline** | Actual Linux one-CPU, one-thread portable comparison with NumPy/OpenBLAS: all selected exact-grid output words agreed, but size-profile Rust took 14.7–16.5× OpenBLAS time; portable O3 improves 1.79–3.05× and still trails. No MATLAB or whole-engine benchmark. [Raw timing and reproduction](validation/native-gemm-performance-baseline/README.md) |
| **Shared ordinary resource-backed GEMM** | Ordinary typed VM and native resource owner use one blocked arithmetic core, exact ascending-inner separate binary64 operations, no FMA. Independent19 small cases, real 100,003×3 × 3×2 (200,006 output words), exact native capacity/work/cancel gates. Internal old arithmetic benchmark 1.92–2.46× only, not MATLAB. [Evidence](docs/NV-RES-NATIVE-STREAM-GEMM.md) |
| **Reusable native sparse LLᵀ solve** | NV-A04-SPARSE-01c official numerical 62/62 and resource 4/4; two actual 100,000-order diagonal single RHS solves, 7.25 MiB logical peak. Experimental native SPD only. [Scope, proof and API](docs/NV-A04-SPARSE-01C-SOLVE.md) |
| **Generic CSC sparse matrix–vector calculation** | NV-RES-01b.1: real 1M/10M-order canonical sparse A=2I with nonconstant x on generic path, all output bits exact/residual0. 10M logical peak400 MB, kernel461.538ms; arbitrary non-diagonal verified. Not a linear solve or MATLAB comparison. [Evidence](docs/NV-RES-01B1-NATIVE-CSC-SPMV.md) |
| **Real scalable native F64 calculation** | NV-RES-01b.0a: actual 1M and 10M nonconstant native F64 elements, independent streaming exact bits/residual zero; 10M logical peak160MB, actual scale35.141ms in supervised cloud run. Not MATLAB parity or sparse-system scale. [Evidence](docs/NV-RES-01B0A-NATIVE-F64.md) |
| **Native restarted sparse GMRES** | Generic resource-managed host API for nonsymmetric/indefinite CSC systems, true residual gate, independent small 11 success/3 refusal and resource 7/7. Supervised real 100,003-order nonsymmetric band and 10M diagonal; 10M residual0, peak640,000,064 bytes, solve2.419s. Not universal convergence or MATLAB comparison. [Evidence](docs/NV-RES-NATIVE-GMRES.md) |
| **Native linear DC equation compilation** | Dynamic resource-managed host interface with common stamps for R/V/I/VCCS, canonical CSC/RHS, no fixed node/device count. Independently compiled 100,003 nodes, 300,008 devices and 300,007 nonzeros, every output word exact; peak52,001,264 B, compile372 ms. Compile only. [Evidence](docs/NV-NATIVE-DC-CANDIDATE.md) |
| **Native dynamic linear DC solve** | Host interface uses the same tracked source/equation owners and one shared GMRES; sufficient uniqueness of represented matrix plus original physical residual/KCL/power before output commit. Actual 100,003-node nonsymmetric network,400,010 devices,26 iterations, relative residual8.49e-16, max solution error3.55e-15, peak62,401,472 B, compile611 ms/solve744 ms. Specific synthetic network, not arbitrary MNA/DAE convergence or MATLAB comparison. [Evidence](docs/NV-NATIVE-DC-CANDIDATE.md) |
| **Actual resource-managed sparse LLᵀ solve** | Reuses genuine factor, one native output owner, shared triangular arithmetic, multiple RHS and original-coordinate output. Independent 48 actual attempts (22 success/26 refusal); supervised true 1M/10M diagonal complete solves and non-diagonal band. 10M solve phase2.002 s, child18.6105 s, logical peak680,000,016 bytes, independent residual0. SPD scope only, no arbitrary indefinite/full-fill or MATLAB claim. [Evidence](docs/NV-RES-S4-NATIVE-SPARSE-LLT-SOLVE.md) |
| **Actual resource-managed sparse numerical LLᵀ** | Generic normalized simplicial SPD factor, compact/wide shared arithmetic, real factor ownership and source/pattern validation. Independent 69 factor attempts; supervised 1M/10M diagonal numerical factors, exact streamed structures and factor bits, 10M logical peak640,000,016 bytes and factor phase5.185 s (child16.796 s). No large solve or indefinite MNA claim. [Evidence](docs/NV-RES-S3-NATIVE-SPARSE-LLT.md) |
| **Actual resource-managed sparse symbolic plans** | Native compact/wide common traversal, staged typed owner publication and genuine repin. Supervised real 1M/10M-order canonical diagonal arrays: all structure words/digests exact; 10M logical peak 520,000,012 bytes, analyzer 10.862 s in the isolated Linux run. General graph oracle and atomic refusal gates passed. Structure only, not numerical factor or solve. [Proof](docs/NV-RES-S2B-NATIVE-SYMBOLIC.md) |
| **Native resource-backed Dense host bridge** | By-value rank-two canonical F64 host carrier, genuine pins, same-count zero-copy reshape and existing native scale. Independent actual 100,003-axis input; no arbitrary strided/rank-N. This host bridge is used by the native calc path described above. [Scope](docs/NV-RES-NATIVE-DENSE-BRIDGE.md) |
| **Atomic structural source/plan pin sets and bounded work prepayment** | S1c private ownership/pin gate and WorkPrepay independently validated. Actual 1M/10M bounded actions used 245/2,442 refill locks plus one barrier; actual 1M-order shared symbolic traversal used 7,569 refill locks + 9 barriers, with real canonical input, **test-local scratch only**. Not a resource-managed symbolic plan, numerical factor, solver or MATLAB benchmark. [Scope and proof](docs/NV-RES-S1C-WORK-PREPAY.md) |
| **Staged native transaction and shared symbolic traversal** | S1b/S2a combined Linux 975/0/8; 48 optimized targeted tests pass. Both index widths and true graph oracle; fixed group rehearsal and shared traversal are not yet an actual resource-context plan. [Evidence](docs/NV-RES-S1B-S2A-INTEGRATION.md) |
| **Atomic native grouped allocation / Linux hierarchy** | NV-RES-01c.1a: private scratch plus two native owners commit atomically; independent actual V/R gates pass. 01a3a1: strict visible Linux cgroup-v2 hierarchy, 87 cases and 203 operation cancellation checks; actual host incomplete, no automatic hardware admission. [Scope and proof](docs/NV-RES-01C1A-GROUP-AND-HIERARCHY.md) |
| **Actual Linux partial observation** | NV-RES-01a3a0: 43 synthetic parser cases and two real fixed-path tests; incomplete group/disk/worker facts remain explicitly Unknown. [Scope](docs/NV-RES-01A3A0-LINUX-PARTIAL-PROBE.md) |
| **Protected copy and observation refresh** | NV-RES-01a2a/b: real nonzero immutable byte copy, exact prepaid chunks, mock quiescent resource refresh without double-counting retained owners; new public 5+6 and resource 7+6 groups independently passed. [Evidence and scope](docs/NV-RES-01A2-COPY-AND-OBSERVATION.md) |
| **Shared resource lease ledger** | NV-RES-01a1: actual immutable byte allocation, deduplicated shared owners and bounded context/job leases; public 7+2 and independent optimized resource 8/8, 46+2 controls. Not yet numerical array migration or OS probing. [Evidence and scope](docs/NV-RES-01A1-RESOURCE-LEDGER.md) |
| **Pure resource policy resolver** | NV-RES-01a0: opt-in typed finite project ceilings and independently observed additional headroom; 3,416 actual synthetic resolver calls independently checked, canonical LF reference. No OS probe or allocator claim. [API and scope](docs/NV-RES-01A0-POLICY-RESOLVER.md) |
| **Hardware-adaptive scaling architecture** | Next development track: shared versioned resource budgets, checked wide indices, dynamic fill/work admission and streaming. Million- and ten-million-order generic CSC SpMV and actual complete sparse SPD diagonal solves are measured; general fill and nonsymmetric/indefinite systems at those orders remain test targets. [Detailed bilingual design](docs/NUMVERIS-ADAPTIVE-RESOURCE-ARCHITECTURE.md) |
| **Reusable numerical sparse LLᵀ factor** | NV-A04-SPARSE-01b official independent 69 cases (27 successful factors, 42 correct refusals), two actual 100,000-order diagonal numeric factors with ~6.87 MiB logical peak. SPD factorization only, not solve. [Details](docs/NV-A04-SPARSE-01B-LLT.md) |
| **Reusable CSC sparse symbolic plan** | NV-A04-SPARSE-01a independent optimized verification of 91 cases and two actual 100,000-order sparse diagonal structures: 21,805,082 logical work credits, ~5.72 MiB natural-order admitted capacity, 4/4 resource tests. Structure only, not numeric factorization. [Details](docs/NV-A04-SPARSE-01A-SYMBOLIC.md) |
| **General LU one-norm condition heuristic** | A04-04c2 shares the SPD estimator, with explicit inverse/transpose actions. Independent optimized verification: 28 estimates, 4 explicit refusals, 133 raw actions, 2,619 cancellation cuts and 4/4 resource tests. Heuristic, not certification; 26/26 CI on the published C2 checkpoint. [Details](docs/NV-A04-04C2-LU-CONDITION.md) |
| **Reusable normalized LU inverse and transpose** | A04-04c1 opt-in private foundation: one shared ordinary LU inverse body and correct reverse suffix-pivot history for Uᵀ inverse action. 102 independent actions, 510 admission controls, 859 cancellation cuts; old multi-RHS and raw factor behavior exact. [Evidence and scope](docs/NV-A04-04C1-LU-ACTIONS.md). No public general condition claim. |
| **Native heuristic SPD one-norm condition estimate** | A04-04b opt-in explicit Cholesky factor reuse with scaled magnitudes and separate finite views; no inverse matrix or fallback. Independent 25 successes, 3 arithmetic refusals, 142 hook probes, 3,693 cancellation cuts. [Evidence and scope](docs/NV-A04-04B-CONDITION.md). Heuristic, not a condition certificate. |
| **Shared normalized triangular application** | A04-04a private opt-in prerequisite for condition estimation: one shared Cholesky triangular body, in-place caller scratch, explicit finite/resource admission. Independent 97 probes, 956 cancellation cuts, 38 boundary controls; 55 old raw files and 286 records exact. [Evidence and reproduction](docs/NV-A04-04A-NORMALIZED-CHOLESKY.md). |
| **Explicit common decomposition dispatch** | A04-03b opt-in typed Rust host: LU, CPQR and Cholesky share explicit selection, resource admission, immutable factors and tagged output, without automatic fallback or duplicate numerical work. Linux 851/0/2; 45 factor and 79 solve attempts, 408 exact direct-backend records, 151 actual cancellation cuts; Windows 850/0/2 and all 22 CI jobs passed. [Evidence and reproduction](docs/NV-A04-03B-DISPATCH.md). |
| **Reusable native SPD Cholesky** | A04-03a: one packed lower triangle, one in-place multi-RHS output, strict original symmetry and positive-pivot guards. Linux 846/0/2, independent 113 numeric attempts, 461 real cancellation checks, 260×260 and 100,000 RHS synthetic cases; six SciPy reference cases max scaled difference 6.66e−16. [Evidence and reproduction](docs/NV-A04-03A-CHOLESKY.md). Windows 845/0/2; both platform CI passed. Not a timing or MATLAB comparison. |
| **Reusable native least-squares QR** | A04-02 opt-in column-pivoted Householder QR: full numerical rank, native F64 arrays, compact reusable factors, multiple RHS and atomic X/residual output. Linux 844/0/2, independent 101 numeric attempts, 100,000-row synthetic fit and NIST Longley aggregate; 648 cancellation checks and 12 prior artifacts exact. [Scope and reproduction](docs/NV-A04-02-QR.md). Windows 843/0/2; both platform CI passed, not a MATLAB speed claim. |
| **Measured LU factor reuse** | A04-01b: same ordinary F64 backend, one cloud CPU, 31 paired batches. 128×128 / 8 RHS **7.56×**, 256×256 / 16 RHS **14.89×** median paired speedup versus repeated factorization; raw results identical. This is not a MATLAB comparison. [Measured proof and reproduction](docs/NV-A04-01b-LU-PERFORMANCE.md). |
| **New reusable native LU factors** | A04-01a opt-in Rust API: factor once, solve multiple RHS using an immutable factor and the existing native array Handle. Checked affine input, explicit resource admission, transactional recovery. Linux 842 passed, 0 failed, 2 ignored; independent raw numerical and scale evidence. [Implementation, evidence and reproduction](docs/NV-A04-01-LU.md). [Measured factor reuse](docs/NV-A04-01b-LU-PERFORMANCE.md). Windows native 841/0/2; portable verifier correction verified in both Linux and Windows CI. |
| **New unified rank-aware array runtime** | A01-02 opt-in Rust host: native rank 1–8 finite F64 arrays, signed-stride borrowed slices/permutations, strict reshape and explicit materialization in the same typed compiler/VM and branch/loop/function scheduler. Linux 838 passed, 0 failed, 2 ignored. Independent raw-value, layout, owner and rollback verification; Linux and Windows CI passed. [Implementation, evidence and reproduction](docs/NV-A01-02-ARRAY-MIXED.md). |
| **New unified sparse runtime** | A02-02 opt-in Rust host: canonical CSC values directly enter the same typed branch/loop/function executor and native SpMV, including shared owners and contiguous RHS views. Linux 827 passed, 0 failed, 2 ignored; independent raw-word, ownership, refusal and rollback checks passed. New Linux/Windows CI added; not a change to the RC or general sparse solver. [Implementation, evidence and reproduction](docs/NV-A02-02-MIXED-CSC.md). |
| New experimental source capability | NV-A01-01 opt-in `--plan cow-v1`: finite rank-2 F64 copy-on-write, no payload copy for aliases, only the selected column copied on a column write; legacy `calc` and v4 preserved. Linux and Windows independent CLI checks and all eight CI jobs succeeded. [Experimental contract](docs/NV-A01-COW.md) |
| New native sparse experiment | NV-A02-01 opt-in `--plan sparse-replay-v1`: COO→CSC application and two bindings of one execution plan. Independent Linux synthetic evidence covers a logical 100,000×100,000 sparse diagonal (100,000 stored entries only) and every selected output word without increasing the existing work budget. Native release oracle also passed in both Linux and Windows CI. [Scope and reproduction](docs/NV-A02-SPARSE.md). |
| Native structured branch experiment | NV-A03-01a opt-in `--plan branch-v1`: shared compiler and VM, both arms checked, only selected arm executed and committed atomically. Independent Linux synthetic verification: 101 CLI cases plus 4 internal test-only witnesses; both platform runtime gates passed. [Scope and reproduction](docs/NV-A03-BRANCH.md). |
| Typed native host replay experiment | NV-A03-01b, opt-in Rust API: declared input types, two reused plans, a native sparse result passed to the branch without numeric payload copying, and a bounded atomic pair. Independent Linux 7 synthetic pairs/14 cases and 5 internal assertion groups passed. Both platform CI example records matched byte-for-byte. [Contract and reproduction](docs/NV-A03B-HOST.md). |
| Bounded repeat experiment | NV-A03-01c opt-in Rust host API: one verified structured loop with an external integer count and declared maximum, reusable plan, checked carry/backing capacities and actual generation release. [Contract and reproduction](docs/NV-A03C-REPEAT.md). |
| Native function call-frame experiment | NV-A03-01d opt-in Rust host: static named calls over the shared typed numeric VM, bounded lexical frames, isolated COW and zero numeric payload copy at frame entry/return. [Contract and reproduction](docs/NV-A03D-FUNCTIONS.md). |
| Common region execution | NV-A03e0a internal refactor: branch, repeat and function paths share one staged numeric region executor with explicit legacy retention versus sliding lifetime. Existing capabilities and wire contracts remain unchanged. [Architecture note](docs/NV-A03E0A-REGION-EXECUTION.md). |
| Shared source ownership | NV-A03e0b1 internal refactor: one immutable source-text payload per compilation, shared by all static regions; old byte spans, plan IDs, and wire contracts unchanged. [Architecture note](docs/NV-A03E0B1-SOURCE-OWNERSHIP.md). |
| Compiler-issued numeric witness | NV-A03e0b2a internal refactor: pre-execution comparison with the originally issued numeric-region digest, including skipped regions and both plans of a composed job. [Design and reproduction](docs/NV-A03E0B2A-COMPILER-WITNESS.md). |
| Original control-envelope witness | NV-A03e0b2b1 internal refactor: retain the original structural envelope digest for branch, view, host, repeat and function plans. Checks follow complete existing admission and numeric witnesses, before computation. [Design and reproduction](docs/NV-A03E0B2B1-CONTROL-WITNESS.md). |
| Test-only trusted-source comparison | NV-A03e0b2b2 directly compares normally compiled typed IR from an independently supplied source/request, including actual literal bits and control metadata; not part of production runtime. [Design and reproduction](docs/NV-A03E0B2B2-TRUSTED-SOURCE.md). |
| **Actual scale and plan-reuse performance** | C7c: 16,384-element vectors with six actual calls, 100,000-element vector with one call; exact independent raw evidence and unchanged cap refusals. Same-build 31-pair compile-reuse median ratios 2.0102× and 1.2039×, both predeclared gates passed. This is not a MATLAB comparison or a square-matrix solve. [Reproduce and review raw evidence](docs/NV-A03E0C-C7C-SCALE-AND-REUSE.md). |
| Opt-in public mixed Rust host | C7b2: bounded typed builder, immutable reusable plan, separate production logical price and actual direct sparse→mixed→repeat Handle interoperability. [Example and verified scope](docs/NV-A03E0C-C7B2-PUBLIC-MIXED-HOST.md). |
| Optional mixed execution recording (test-only) | C7b1: two observation modes share actual numeric, liveness and cancellation checks; 24 independent numeric cases, 210 cancellation/recovery pairs, zero optional recorder entries in quiet mode. [Evidence](docs/NV-A03E0C-C7B1-OPTIONAL-RECORDING.md). |
| Immutable sealed mixed plan (test-only) | C7a2: once-verified immutable plan, actual ingress-sensitive reservations and no static rebuild on replay; 73 independent old/new runs, 11 exact sealed IDs. [Evidence](docs/NV-A03E0C-C7A2-SEALED-REPLAY.md). No new public API. |
| Typed mixed request construction (test-only) | C7a1: consuming typed builder, exact source map and canonical identity; 44 independently compared cases / 439 ordered records. [Evidence](docs/NV-A03E0C-C7A1-TYPED-REQUEST.md). No new public runtime. |
| Exhaustive mixed cancellation qualification (test-only) | C6c: 6,317 independent actual synthetic jobs; all 3,130 enumerated cancellation positions and same-plan immediate recoveries matched, with 157 complete raw witnesses. [Evidence](docs/NV-A03E0C-C6C-EXHAUSTIVE-CANCEL.md). |
| Mixed typed execution (test-only) | C6b: actual bounded branch/loop/function composition on one shared driver. The original VM double-poll budget was corrected using direct old-source proof; 805 independent actual run attempts agree, including selected cancellation and recovery. [Evidence](docs/NV-A03E0C-C6B-MIXED-EXECUTION.md). |
| Mixed typed control qualification (test-only) | C6a: a real compiler-issued, bounded static graph across branch, loop and function call; whole-graph cold checking, exact abstract resource reservations and independent refusals. No mixed execution or new public capability. [Contract and reproduction](docs/NV-A03E0C-C6A-STATIC-MIXED.md). |
| Live-capacity accounting research (not merged) | C5L borrowed union eliminated 2,057 temporary outer reference clones in the primary workload and preserved 808 semantic comparison records; the primary and tail-latency timing gates failed, so production C5 is retained. [Measurement and decision](docs/NV-A03E0C-C5L-PERFORMANCE.md). |
| Scheduler performance research (not merged) | C5p borrowed frame cache passed scoped correctness, but the median time reduction of 1.74% in the 64-call workload missed the frozen 3% gate. The production C5 implementation is retained. [Measurement and decision](docs/NV-A03E0C-C5P-PERFORMANCE.md). |
| Bounded function-call scheduler migration (opt-in) | NV-A03e0c C5: existing typed-host calls share the branch/repeat production control driver; 244 independently replayed function jobs preserve occurrence-specific quotes, continuations, value lifetime and rollback. [Contract and reproduction](docs/NV-A03E0C-C5-FUNCTION-SWITCH.md). |
| Bounded repeat scheduler migration (opt-in) | NV-A03e0c C4: the existing typed-host repeat now shares native branch scheduling, preserving MAX accounting, count semantics, register lifetime, cancellation and rollback. [Contract and reproduction](docs/NV-A03E0C-C4-REPEAT-SWITCH.md). |
| Native branch scheduler migration (opt-in) | NV-A03e0c C3: existing CLI/API and typed-host branch use the shared production control driver, preserving old numeric behavior and transaction boundaries. [Contract and reproduction](docs/NV-A03E0C-C3-BRANCH-SWITCH.md). |
| Common structured step (test-only) | NV-A03e0c C2: one executing cursor over the admitted branch graph; exact legacy cancellation, retention and rollback in isolated tests. No production switch. [Contract and reproduction](docs/NV-A03E0C-C2-COMMON-STEP.md). |
| Typed control graph projection (test-only) | NV-A03e0c C1: a common internal structured view of branch, repeat and call plans, with exact per-region quote association and ordered edges, no production dispatch change. [Contract and reproduction](docs/NV-A03E0C-C1-STATIC-PROJECTION.md). |
| Latest architecture plan | [Full-workflow architecture and engineering gates](docs/NUMVERIS-ARCHITECTURE-AND-GATES.md): 18 capability domains, 12 priority engineering scenarios, five stages P0–P4. |
| Next (design only): first-class CSC in the shared mixed VM | Accept canonical CSC as an ordinary immutable input, carry and function formal, use the same native SpMV kernel inside the existing scheduler, retain sparse ownership/capacity, and qualify with independent rectangular/irregular/atomic cases. No new numerical capability claimed until validated. |
| Structured control scheduler roadmap (design only) | [E0c typed control graph and scheduler](docs/NV-A03E0C-CONTROL-GRAPH.md): seven successive verification gates after the baseline freeze, migrating branch, repeat, then functions onto one scheduler while preserving old behavior. Not implemented by this document. |
| Performance research | [Independent timing evidence](docs/NUMVERIS-NV00-EVIDENCE.md): 2.055463× geometric mean of paired median speed ratios for three fixed small square CLI workloads, old versus new on one host; not a MATLAB comparison. |

**New optional typed-host example (C7b2):** `cargo run --locked --offline --release --features runtime-mixed-host-experimental --example typed_mixed_host`. [Bounded public interface and evidence](docs/NV-A03E0C-C7B2-PUBLIC-MIXED-HOST.md). **New deterministic scale and timing harness (C7c):** `cargo run --locked --offline --release --features runtime-mixed-host-experimental --example typed_mixed_scale -- check --tier core`. [Independent reproduction and raw evidence](docs/NV-A03E0C-C7C-SCALE-AND-REUSE.md).

**Current engineering priority:** unify native values, reusable execution plans, copy-on-write, sparse data, structured control flow and bounded repetition, typed data interchange between executable stages and qualified numerical backends, then consolidate signal and physical solver contracts. Unmerged or unverified candidates are not counted as implemented features. The homepage follows verified source milestones; see [development progress](docs/PROGRESS.md), [main commits](https://github.com/yuchenmax88-wq/rust-matlab/commits/main/) and [live CI](https://github.com/yuchenmax88-wq/rust-matlab/actions).

![Measured LU factor reuse against repeated factorization, not MATLAB](docs/assets/numveris-lu-reuse-proof.svg)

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

The shared Rust compiler/VM path connects column-major dense values, checked views and the ordinary F64 matrix backend. Current C3a routes default dense `calc` and `repl` through one native tracked runtime; the explicit bounded sparse carrier remains a migration quarantine, and separately named experimental commands are never fallback calculators. The historical RC is unchanged.

```sh
cargo build --locked --offline --release --features runtime-foundation-experimental --bin ruat
./target/release/ruat runtime-experimental --profile ordinary-f64-v1 examples/runtime_ordinary.rscript --result P
```

The example returns a typed, column-major result with exact raw binary64 words and a scoped computation receipt. [Experimental runtime guide](docs/runtime-foundation-experimental.md) · [Independent CLI validation](validation/runtime-foundation-experimental.py). This is a limited native-language preview, not arbitrary MATLAB execution, a speed benchmark, or a stable runtime API.

[Native execution-plan design and observed performance](docs/RUNTIME-NATIVE-PLAN.md) (fixed synthetic R5/R7 comparisons, not a MATLAB benchmark).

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

Current source builds use portable optimization level 3 for the normal release CLI and desktop backend, without assuming a particular native CPU. The offline WASM library retains size optimization (`release-size`); its public HTML and module paths are unchanged. Actual Linux full native CLI GEMM wall time (file read, compiler, ledger, computation and file output included) improved 1.63–2.14× across three matched matrix workloads; all output bytes agreed. Native CLI 5,092,616 bytes, offline WASM 777,479 bytes. [Evidence](validation/native-gemm-performance-baseline/README.md#current-native-release-profile-actual-end-to-end-cli-comparison). Not a MATLAB or universal speed claim.

To build the standalone offline workbench, install the WASM target once (the target download may require a connection), then:

```sh
rustup target add wasm32-unknown-unknown
cargo run --locked --offline --example offline
```

Open `target/RUAT.html`. The built file can be used offline.

### 3. Try two reproducible examples

```sh
# Native source-only dense calculation, selected result Y
./target/release/ruat calc examples/typed-calc.rscript --result Y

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
| **Historical qualified post-RC code (2026-12-28)** | [`09d1811`](https://github.com/yuchenmax88-wq/rust-matlab/commit/09d18114ce29ba1245cab3fbb2b0859e53a62fee): native SPD heuristic condition estimate, all 24 Linux/Windows jobs green. Historical [C7c measurements](docs/NV-A03E0C-C7C-SCALE-AND-REUSE.md) remain measured on their original source. |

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

The long-term target is full MATLAB, Simulink and Simscape workflow coverage: native language, a separate compatibility frontend, numerical libraries, toolboxes, model graphs, physical networks, interchange, desktops and deployment. This is the delivery order, not a completion percentage.

| Stage | Engineering focus | Status |
| --- | --- | --- |
| P0 | Shared Value, N-D layout, sparse storage, verified IR and native execution plans | In progress; bounded dense and native sparse experimental routes exist |
| P1 | Copy-on-write, typed inputs, control flow/functions, cancellation, project persistence, backend interface | Pending staged acceptance; first bounded COW slice verified on Linux |
| P2 | General numerical algorithms, reusable factors, FFT, optional accelerated providers, resource and scale baselines | Planned |
| P3 | Shared MNA/DAE, hierarchical graphs, multirate hybrid events and physical networks | Planned; preserve bounded existing cases |
| P4 | Versioned language/file compatibility, toolboxes, cross-platform desktops, ecosystem and deployment | Planned; scenario-by-scenario qualification |

The [independent gates and coverage ledger](docs/NUMVERIS-ARCHITECTURE-AND-GATES.md) control promotion. Open required rows or dependencies prevent a full replacement claim.

- [Architecture foundation and measurable gates](docs/ARCHITECTURE-GATES.md)
- [SciRS2 v0.6.7 architectural reference and independent regression lessons](docs/REFERENCE-SCIRS2-v0.6.7.md)
- [Sparse direct solver architecture references and proposed gates](docs/REFERENCE-SPARSE-DIRECT.md)
- [Long-term roadmap](docs/ROADMAP.md)
- [Replacement goals and acceptance gates](docs/REPLACEMENT-ROADMAP.md)
- [Full workflow replacement architecture and engineering gates](docs/NUMVERIS-ARCHITECTURE-AND-GATES.md)
- [MATLAB coverage inventory](docs/MATLAB-COVERAGE.md)
- [Open an issue](https://github.com/yuchenmax88-wq/rust-matlab/issues) with a minimal reproducible example, expected result, platform and source/release version.

## License

[MIT](LICENSE). Applicable third-party notices are included with distributed packages. Numveris is an independent project and is not affiliated with MathWorks. MATLAB, Simulink and Simscape are mentioned solely as interoperability and capability references.
