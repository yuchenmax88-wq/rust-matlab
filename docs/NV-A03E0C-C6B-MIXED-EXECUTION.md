# C6b · Actual mixed control through one shared driver (test-only)

[中文说明](#中文说明) · [Control architecture](NV-A03E0C-CONTROL-GRAPH.md)

This private test qualification composes a bounded typed branch, loop and first-order function call through the same production `c2::drive` dispatch loop and `execute_numeric_region` executor already used by the existing branch, repeat and call paths. The mixed route and trace adapter are compiled only for tests with the experimental-runtime feature. It does not add a CLI grammar, exported runtime API, dependency, persistent format or release feature. The C5 production behavior remains the baseline.

## What the first execution caught

C6a was a static qualification. Its initial observer estimate counted one probe per instruction, but the unchanged existing VM calls its cancellation callback **both before each instruction and after each successful instruction** (after register insertion). The first actual mixed test run was correctly stopped: one positive test passed and three failed, including n=0 with 39 observed probes against an estimate of 24. The estimate would have refused a valid larger job. This is a defect in the original private static estimate, not a production VM or numerical defect. We did not remove a callback, skip input instructions, or relax a test after observing a result.

An isolated direct test of the old, published compiler and numeric executor independently confirmed the two callbacks: pre-region six instructions produced 12 callbacks; sense region ten produced 20; deliberate overflow in the child produced five (two input pairs and the failed instruction's pre-callback), with the original diagnostic span and sixth globally started kernel. That test passed. The new bound and before/after instruction ordinal were frozen before the corrected mixed rerun.

## Corrected abstract reservation (public M1)

For declared maximum M, and the exact public M1 graph of [C6a](NV-A03E0C-C6A-STATIC-MIXED.md), the original numeric/call/edge/ledger/alias/source-verifier accounting is unchanged. Only the observer counts and their existing 64-work-unit / 512-logical-byte reservation per row change.

| Metric | MAX=0 | MAX=6 |
| --- | ---: | ---: |
| Actual successful probe bound | 39 | 387 |
| Transition bound | 10 | 124 |
| Observer row reserve (one abort row) | 50 | 512 |
| Numeric backing B | 112 | 256 |
| Abstract work W | 25,622 | 129,164 |
| Logical payload P | 40,352 | 414,368 |
| Opaque response R | 0 | 0 |

B=112+24M, W=25622+17257M, P=40352+62336M, R=0. As before, numeric/call potentials conservatively account both mutually exclusive arms; observer maxima are independently path-correlated. All cold types, witnesses and limits are checked at MAX even when the requested count is zero. These quantities are abstract admission units, not wall time, process RSS, hardware memory or a scale/performance claim.

## Actual execution and ownership

The immutable verified graph supplies ordered edges and scopes. The one cursor owns the selected path and exact per-trip obligations, calls and returns. Pure predicates, heads, identity nodes and latches do not fabricate numeric regions or register banks. An entered numeric block executes its original compiler-issued Plan exactly once with the existing Drop register lifetime; a child is a single real lexical frame. The selected edge is validated before changing the cursor; post-pop return census precedes the completed-call increment, Before/AfterReturn cancellation remains observable, and a latch advances only on a successful validated backedge. Only the final successful root finish moves the staged handles into the result. On failure there are no public result handles or partial publication.

Public M1 uses the frozen tiny switched-feedback arithmetic recurrence. All counts n=0..6 return exact binary64 words and choose the expected path (empty, B, BB, BBA, BBAA, BBAAA, BBAAAB). The maximum actual job n6 has 52 dispatches, 20 actual numeric regions, 12 kernels, 387 real probes, 124 scheduler transitions, 53 live alias censuses and 983 alias rows. The peak live numeric backing for n≥2 is 152 bytes, final 136; the conservative B reservation remains256. Argument and return numeric payload-copy counters stay zero. Weak object/backing witnesses demonstrate release of intermediate observed generations; prior returned results remain immutable across a later job.

Late overflow starts the sixth numerical kernel but records only five successful GEMM/adoptions, two completed calls and latches, no final result; retry on the original immutable inputs succeeds. A separate public pure-identity bypass demonstrates that a cold function can be verified and reserved without entering or evaluating it. Signed zero and genuine MAX0 are checked separately.

## Reproduction and scope

```sh
cargo test --locked --offline --lib --features runtime-foundation-experimental runtime_a03e0c_c6
cargo clippy --locked --offline --features runtime-foundation-experimental --all-targets -- -D warnings
cargo run --locked --offline --example quality -- --full --no-bench
```

Twelve public static/runtime tests actually passed. A separate independent synthetic overlay exercised **805 actual run attempts**, including 374 chosen cancellation ordinals with immediate clean recovery, baseline/overflow/cold/invalid controls. Independent chronological digests (including exact before/after instruction ordinal, source span, path, actual prefix, reference identities, raw words, cuts, failure and counters) matched for every attempt; 81 complete raw witness streams also matched. Across these attempts the real recorder captured 128,527 probes, 173,009 total trace rows, 17,736 alias cuts and 296,452 alias rows. This is actual scripted evidence, not a numerical performance benchmark. Tests retained observed weak reference proof, original input identity and previously returned values. Protected earlier route regressions again match 1,447 jobs, 20,061 scheduler events and 2,913 normalized old records; 24 tests across 11 groups, 7,254 marker rows equal.

### Source layout and binary identity gate
The first full build of the normally expanded test seams passed ordinary gates but failed one of seven byte comparisons: the typed-functions example contained an altered old panic source location, and hence a different build ID. No computational change was inferred from it. A narrowly test-conditional formatting directive preserves the old production source positions at the existing C2 seams, is stripped from non-test compilation, and leaves new mixed helper/runtime code normally formatted. The previous inert formatting attribute was also rejected during a targeted pilot because it perturbed constant ordering. The byte gate remains strict: all seven artifacts must match the C5 baseline. Both fixed-layout source and final independent execution evidence were rerun.

Two separately clean Linux full gate builds on the exact final source: all 13 gate commands, default 733 tests and experimental runtime 794 tests, zero failures and two explicitly ignored in each; 49/49 independent ideal numerical acceptance checks. Actual Node/WASM offline FFT: 8,074 bitwise components, seven refusals, no network. All seven default/current opt-in release artifacts (CLI, HTML, WASM, typed replay/repeat/functions examples) byte-identical to the previous qualified C5/C6a artifacts. Seventeen frozen old command stdout/stderr/exit triplets, the protected actual host replay and public maximum-path command byte-identical in both builds. Windows CI for this new commit follows publication; no GUI claim.

[C6c exhaustive cancellation-ordinal qualification](NV-A03E0C-C6C-EXHAUSTIVE-CANCEL.md) follows these selected C6b controls. C7 (public mixed entry) remains closed.

## 中文说明

C6b 已完成受限混合控制的真实执行验证：分支、循环、函数调用复用同一个既有调度器和数值区域执行器。纯控制不虚构数值区域，子函数使用真实私有调用帧，只有最终成功才提交结果。该实现仍为测试专用，不改变生产语法或 API。

首次实跑实际发现 C6a 的抽象观察预算漏计了原 VM 每条成功指令前、后各一次的取消检查，造成合法任务被过早拒绝。因此先用原始发布源码直接实测证明双探针行为，再冻结修正预算，原 VM 和其检查均不修改。公开 M1 最大 6 次循环的 B/W/P/R 从历史估计修正为 256/129164/414368/0，探针上限387、调度事件上限124、观察记录保留512 行。预算为抽象工作单位与逻辑记账字节，不是耗时或实际进程内存。MAX=0 同样冷路径检查。

公开 12 项测试通过；独立 805 次实际执行尝试的完整顺序摘要及 81 份原始事件流相符，包括运行、取消、溢出、回滚和重试。n6 的 20 数值区域、12 内核和 52 次真实调度通过，引用生命周期及零载荷复制按实际身份验证。旧路径 1,447 个任务及 20,061 个调度事件保持一致。[C6c 全取消序位验证](NV-A03E0C-C6C-EXHAUSTIVE-CANCEL.md#中文说明) 单独记录，C7 仍关闭。
