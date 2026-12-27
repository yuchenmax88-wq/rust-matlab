# C7b1 · Optional recording separated from mandatory execution accounting (test-only)

[中文说明](#中文说明) · [C7a2 immutable plan](NV-A03E0C-C7A2-SEALED-REPLAY.md) · [C7 public design](NV-A03E0C-C7-PUBLIC-MIXED-DESIGN.md)

**Status:** internal test-only execution refactor. No new public feature, production price, arithmetic backend or measured acceleration. The existing evidence-recording route and seven old release artifacts are protected.

## One execution core, two observation modes

The common admitted mixed driver, numeric region executor, staged frames and original cancellation rules are unchanged. A recording sink retains the original trace, alias relationships, optional reference observer and their ordering. A zero-sized non-observing sink skips only optional record construction, reserved record buffers, alias pair classification and borrowed observation callbacks. Both modes share actual binding, count and resource checks, immutable sealed admission, cursor transitions, error origin, numeric instruction progress, liveness accounting and transactional result publication. Common scalar origin updates remain at their original transition seams even if no record is made.

The original actual live backing union is still evaluated exactly once at each successful cut. Every live reference is checked using the same dense full-parent backing, rank, shape and checked offset semantics, including repeated references to a shared backing. A common ordered ephemeral reference iterator supplies validated entries. Recording consumes entries in their original fixed/frame/register order and constructs its optional alias/header data; non-observing execution drains these validation entries without building a reference array or alias rows. Checked scalar census counts track actual cuts and active binding/register candidates independently of the trace. A rejected admission executes no numeric region; a failed or cancelled computation publishes no partial result.

The historical C6 evidence quote, limits, actual ingress union and C7a2 static plan/identity remain unchanged. Logical backing bounds are not process RSS, and temporary mandatory numeric/ledger/metadata allocations remain. This gate removes specific optional recording allocations, not all allocations or all work; it does not publish a speed measurement.

## Independent qualification

Three checked-in tests cover ten frozen public numerical examples, an exhaustive public cancellation sweep at N0/N2 (194 callback positions), additional late cancellation at N6, resource guards and nonfinite arithmetic. Both modes use the real sealed execution and compare raw numeric results, handle/backing identity, scalar progress/errors, storage receipt and live census.

Two independent four-test runs (new observations and legacy recorder reference) were executed on the exact final source with separately frozen public and held-out synthetic expected data. All 24 numerical records matched (22 successful, two correct arithmetic refusals), 210 cancellation/recovery pairs, 11 preflight controls and five deliberate oracle negative controls. All 45 old public recording digests matched. Independent direct entry probes cross-check the common driver, actual numeric evaluation and mandatory backing census, and physically instrument optional initialization, record writer, allocation/reserve entries, reference-array construction, alias comparisons/writes, cut headers and the observation callback. The quiet route has **zero entries at the optional recording sites** while preserving mandatory common accounting and successful/error/cancelled results. The first and final independently checked recording/numeric marker streams were identical after the mechanical removal of an unnecessary callback borrow; no numerical or expected results were changed.

```sh
cargo test --locked --offline --lib --features runtime-foundation-experimental runtime_a03e0c_c7b1
cargo clippy --locked --offline --all-targets --features runtime-foundation-experimental -- -D warnings
cargo test --locked --offline --features runtime-foundation-experimental
cargo run --locked --offline --example quality -- --full --no-bench
```

Two independent Linux full qualification runs each passed 733 default and 810 experimental tests, zero failures and two ignored per configuration; 49/49 numerical acceptance and actual offline WASM/Node FFT comparison (8,074 bit components). All seven existing release binaries/artifacts are byte-identical to the frozen baseline. Seventeen legacy raw CLI responses, the independently rebuilt protected typed host, and the 131,072-byte public input boundary matched original stdout/stderr/exit exactly. Additional isolated regressions reproduced all C7a2 73 run pairs and 32 refusal/recovery pairs, C7a1 44 cases/439 records, C6b 805 actual runs, C6c 6,317 actual jobs, and 24 older tests over 1,447 actual jobs/7,254 marker rows.

The repository commands reproduce the public tests and existing gates; independent held-out cases and raw evidence use separate verification harnesses.

C7b2 remains the separate opt-in public interface and production pricing gate. It must price actual compile/admission/execution work and mandatory metadata explicitly rather than silently modifying the prior evidence policy. C7c remains real caller-level cross-stage interoperability and paired same-build performance/scale validation.

## 中文说明

C7b1 在真实共享数值运行器中隔离可选测试记录，不开放新接口、不修改数值算法、不改历史资源报价，也不作速度结论。

两个模式复用同一准入、调度器、数值核、取消点、错误定位及事务提交。记录模式保留旧轨迹、引用关系和观察回调；静默模式省略可选记录初始化、预分配、记录写入、引用数组、别名分类及回调。两者在每个实际容量采样点仍执行恰好一次真实底层存储统计，并按原顺序核对每个引用（包括共享拥有者、秩、形状和偏移），使用独立的标量计数保留实际资源检查。准入拒绝不进入数值执行，执行失败或取消不提交部分结果。不是整个程序零分配，也不是已经比 MATLAB 更快。

仓库 3 项公开测试覆盖 10 组冻结数值例、N0/N2 的 194 个逐回调取消点及 N6 后续取消、资源边界与非有限算术。独立实际核验新旧两组各 4/4：24 组数值记录（22 成功、2 正确拒绝）、210 组取消与恢复、11 项预检、5 项故意改错对照记录的反向控制（验证独立比对能够识别错误证据）。45 个旧记录摘要完全相同。实际直接入口探针证实，静默路线在记录初始化、写入、缓冲预分配、引用数组、别名、切点记录及回调处调用为零，而强制数值与容量核算保持一致。取消回调不必要的显式可变借用经 Clippy 建议修正后，前后全部独立标记完全相同，未改变预期数值。

两次独立 Linux 完整构建均通过：默认 733、实验 810 项测试，分别零失败、2 忽略；49/49 数值验收及实际离线 WASM/Node FFT 8,074 位分量核验。既有 7 个发行产物逐字节不变，17 组旧 CLI 原始响应、独立重新构建的宿主和 131,072 字节公共输入边界原始输出/错误流/退出码完全一致。另复跑 C7a2 73 组实际运行与 32 组拒绝恢复、C7a1 44 例/439 条、C6b 805 次、C6c 6,317 次，以及 24 个早期测试的 1,447 次任务/7,254 条标记记录，全部相符。

下一步 C7b2 单独开放可选宿主接口以及实际编译、准入、执行的生产报价；C7c 再进行真实跨阶段复用、规模和同构建配对性能对比。上述命令可复跑仓库公开门禁；独立保留算例与原始轨迹通过单独验证程序运行。
