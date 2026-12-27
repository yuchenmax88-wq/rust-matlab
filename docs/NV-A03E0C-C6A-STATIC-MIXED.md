# C6a · Static qualification of mixed typed control (test-only)

> **Historical static contract:** C6b actual execution discovered the old evaluator calls the cancellation probe before and after each successful instruction. The observer W/P figures in this historical C6a page omitted the second callback; they are superseded by the [source-corrected C6b contract](NV-A03E0C-C6B-MIXED-EXECUTION.md). No production VM change. 历史 C6a 观察预算已被 C6b 双探针源证据修正。

[中文说明](#中文说明) · [Control architecture](NV-A03E0C-CONTROL-GRAPH.md)

**Scope:** a static, private qualification, not a new executor, language grammar, CLI plan, host API or release. Branch, repeat and function execution remain on the production C5 shared driver. This gate constructs and verifies a bounded mixed graph before any numeric execution. Dynamic mixed scheduling (C6b), cancellation and transaction qualification (C6c), and any public opt-in surface (C7) remain separate gates.

## Why this gate exists

A common driver does not by itself prove arbitrary composition. A numerical region must have one actual issued plan, a typed scope, ordered continuation and resource obligations independent of which path executes. The new module reuses the ordinary lexer/parser, compiler-issued version-7 region plans, source ownership, numeric witnesses, typed guard validation and cap-transfer functions. Pure control is explicit typed metadata, not interpreted from comments or counterfeit empty numeric regions.

The first profile deliberately bounds source (4096 bytes), blocks (16), edges (24), ordered map pairs (512), slots per frame (16), instructions (128), bindings (32), one root loop (MAX ≤64), one conditional and one static first-order child call. Each carried assignment and return target preserves its declared descriptor, including when MAX=0. Every arm and the child are checked; no executable numeric literal allocation is admitted. These are test-profile limits, not a change to the product's supported scale.

## Public synthetic M1

The ASCII LF source is 162 bytes (SHA-256 `b14b188efa8c4379c1556e5ae6a94b4c4197a39a407a38421b828c087ba11aab`). It is embedded in the public tests. Input arrays are finite F64, column-major values A=[0.5,-0.5,0.5,0.5], B=[0,-1,0.5,0.5], H=[1,0], X=[2,+0], Z=+0, and integer N∈[0,6]. Root scope creates Saved=X, M=B, P=Z; each iteration assigns P=gemm(H,X), selects M=A if P<Z else M=B, calls step(M,X)→X; then the root returns Y=X. The child has only U,V and R=gemm(U,V). Control is independently supplied typed metadata.

| Actual static evidence | Result |
| --- | ---: |
| Blocks / ordered control edges / static map pairs | 12 / 13 / 105 |
| Actual issued region plans / instruction records / assignments | 6 / 46 / 8 |
| Compiler issues / ordinary lowers / numeric evaluations | 6 / 12 / 0 |
| Shared source owner / independent recompile / release | 1 / equal semantic seals / verified |
| Carry slots / cap ranks / maximum closure passes | 9 / {8,16,32} / 19 |
| Actual closed cap convergence passes | 1 |
| Prospective maximum dynamic dispatches / region entries / kernels | 52 / 20 / 12 |
| Prospective maximum transition rows / probe rows | 124 / 240 |

The last two rows are checked static upper bounds, **not observed mixed execution counts**. The edge table specifies Jump, True, False, LoopBody, LoopExit, Latch, Enter and Continue; child Return does not fabricate a second continuation edge. The original numeric compiler emits unchanged source spans, instructions, bindings, plan seals and witnesses. On a replay, no new compilation or source owner is required.

## Frozen resource contract

The static quote reserves all potential numeric branches and the child at MAX, even for N=0. It counts work as checked abstract units and payload as logical bounded accounting bytes, not CPU time, process RSS, measured memory allocation or numeric copies. For M1 at MAX 6:

| Component | W | P bytes |
| --- | ---: | ---: |
| Existing numeric/call/host quote (includes backing in P) | 3,668 | 8,928 |
| Count, head, predicate, latch, dispatch | 132 | 0 |
| Ordered edge mapping | 1,960 | 7,840 |
| Conservative edge/final binding validation | 6,180 | 0 |
| Allocation-identity census | 11,986 | 0 |
| Observer reservation (365 rows including abort) | 23,360 | 186,880 |
| Static verifier | 16,358 | 3,376 |
| Local alias snapshots | 52,000 | 132,080 |
| Reference operation reservation | 4,112 | 0 |
| **Total** | **119,756** | **339,104** |

Numeric backing reservation B=256 bytes; opaque response R=0. For declared M=MAX, with these inputs and topology, B=112+24M, W=24662+15849M, P=32672+51072M. The cap rank closure is still verified at M=0. These exact formulas are tested, independently derived rather than fitted to timing. The branch-cost correction uses a maximum of complete per-arm probe and transition costs rather than the sum of mutually exclusive per-metric maxima. A separate public nested-GEMM vs call example verifies 50 probe rows, 26 transition rows and 77 reserved observer rows, including the abort row.

Static admission order: entry cancellation; options and input specs; source, graph, types, cold guards; actual binding; count probes and validation; backing, work, payload, response and control limits; original numeric witnesses in source order; original control envelope. Independent trusted-request comparison is separate from structural legality and both original witnesses. A legal alternate predicate request must not be mistaken for the original request.

## Reproduction

```sh
cargo test --locked --offline --lib --features runtime-foundation-experimental runtime_a03e0c_c6a
cargo clippy --locked --offline --features runtime-foundation-experimental --all-targets -- -D warnings
cargo run --locked --offline --example quality -- --full --no-bench
```

Eight public Rust tests passed; four isolated independent overlay tests passed with 11 old actual numeric-region records (both the public example and a withheld synthetic topology), 22 compiler refusals, 91 actual admission refusals, exact lower/one-short reservations, cold MAX=0 controls, ownership release and zero numeric evaluation. Independent replay of unchanged legacy paths: 24 tests across 11 groups, 1,447 jobs, 20,061 scheduler events and 2,913 normalized prior records exact (7,254 marker rows identical to the prior run). The independent synthetic holdout's contents are not part of the public example.

The test-only implementation is in `src/runtime_foundation/views_runtime/host/mixed.rs` and a conditional module declaration. The portable source inventory includes the new file, as required by the normal roster gate. No evaluator or production scheduler is modified.

### Full Linux regression and identity
Two separately clean Linux builds using the same pinned Rust toolchain ran all 13 gates: 733 default tests and 790 opt-in runtime tests per build, zero failures and two explicitly ignored each; 49/49 ideal numerical checks; actual Node/WASM checks included 8,074 bitwise FFT components and seven FFT refusals, no network. All seven default/feature distribution artifacts (default CLI, HTML and WASM; feature CLI and three typed-host examples) were byte-identical to qualified C5. Seventeen actual legacy command stdout/stderr/exit triplets plus the protected host replay and public maximum-path command were identical in both builds. The initial normal gate caught an omitted new module in the portable source inventory; we added exactly that path and reran the full gate without disabling it. Windows CI for this new checkpoint is checked after publication; no new Windows GUI claim.


## 中文说明

**C6a 仅通过静态资格验证。** 不是混合程序执行功能、正式版本或新公开 API。核心路径继续沿用 C5；下一步 C6b 才在同一个调度器验证真实执行。原编译器签发的数值区域保持统一源码、类型、指令、绑定及凭据；即使循环 MAX=0，仍检查冷分支及子函数。逐次携带赋值及返回目标必须维持描述符，不能先改变形状再恢复。

公开合成 M1 的实际静态结构为 12 块 / 13 边 / 105 映射、6 个编译器签发区域 / 46 指令 / 8 绑定；6 次签发、12 次已有 lowering、0 次数值求值。MAX=6 的保守资源 B/W/P/R 为 256/119756/339104/0，其中 W 是抽象工作单位，P 是逻辑记账字节，而非耗时或进程内存。数值和资源报价仍按两条潜在分支保守计费；观察器的探针数及调度事件数上界按完整互斥路径计算，不将不同分支的指令和调用次数拼成不存在的路径。MAX=0 的静态检查仍然有效。

8 项公开专项测试与 4 项独立测试实际通过；11 条旧签发区域记录相同，22 次编译拒绝、91 次实际准入拒绝均符合独立判定，同时验证精确预算、一单位不足、可信请求、静态准入取消与共享源码释放；本阶段没有混合求值。另重跑 1,447 个既有任务，20,061 条调度事件及 2,913 条既有归一化记录一致。

静态预算不是性能优势证据，不能由此宣称支持任意 MATLAB 程序或扩大公开资源上限。后续须实现真实混合控制及一次暂存提交，验证算术值、生命周期、逐探针取消、失败回滚以及旧可执行文件身份。
