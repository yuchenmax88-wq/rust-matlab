# C7a2 · Immutable mixed plan and compile-once admission (test-only)

[中文说明](#中文说明) · [C7a1 typed request](NV-A03E0C-C7A1-TYPED-REQUEST.md) · [C7 public design](NV-A03E0C-C7-PUBLIC-MIXED-DESIGN.md)

**Status:** private test-only qualification of an immutable sealed request and the existing common mixed runner. Not a public host API, new language feature, production pricing policy, stable release or performance claim.

## Architecture

The sealed plan consumes the C7a1 compiler-issued request, retaining the same immutable source and numeric plans, source map and typed request identity. At seal time it independently reencodes the actual typed request, rechecks the complete existing graph, all cold branches and capacity closure, and checks every original compiler witness. It computes the former C6 evidence quote with zero ingress and calculates the bounded execution directory once. The directory stores typed indices, predicate indices, exact static path counts and continuation IDs rather than self-referential borrowed structures or a second graph.

The canonical outer envelope uses explicit little-endian version/profile/evidence-policy fields and eleven ordered tagged sections. It binds the actual source digest and length, request identity and fragments/specifications, typed Request, guards and graph (including ordered edge maps), resolved tree and closure, current numeric seals and original witnesses, region quotes, full C6 evidence template and static directory. It is a versioned integrity contract inside an opaque private object, not an authenticated external import format. The immutable plan has no public mutation or raw import path.

Repeated admission validates options, the actual input bindings, the actual finite integer repeat count and unique ingress backing, then checks resource/control limits. Let F be the deduplicated full physical backing capacity of just the bound job; G and the other evidence components are static. The four dynamic quote fields are ingress=F, backing=F+G, legacy payload=F+static legacy payload, and total payload=F+static payload. All additions are checked and the old C6 evidence policy remains exactly the same. Separate equal-valued buffers are not deduplicated; views charge their full backing owner. This is not allocator RSS or a new production price.

After those checks, one current common source hash and owner checks precede **all** current numerical fingerprints in ascending source order, then **all** original numeric witnesses, followed by the current canonical outer digest and original outer witness. A rejected admission cannot enter the numeric VM. Failed or cancelled execution cannot publish a partial result. Actual replay does not parse, lower, reissue, recheck the graph, recompute closure/static quotes/paths/directory or reencode the request. Both legacy raw and sealed entries use the same actual runner, numeric regions and cursor driver; new admission borrows the stored static directory. Original cancellation ordering, staged result publication and reference lifetimes remain in force.

## Frozen independent evidence

Six scoped implementation tests cover nine frozen public identities, F-sensitive resource pricing, actual shared-runner equality and bounded synthetic metadata mutation refusals.

The independent verifier obtained eleven canonical sealed IDs (nine public and two separate held-out cases) and their exact preimage lengths from the actual old compiler's neutral typed metadata before implementation. It compared 27 actual admissions, 73 old/new actual run pairs, 28 complete raw witnesses and 8 individual independent numerical output checks. Across the public and held-out synthetic fixtures, the old traces, actual physical backing/alias relationships, cancellation and scalar receipts matched byte-for-byte (8,154 chronological trace rows, 841 liveness cuts, 14,234 alias rows, and 6,127 probes). Actual entry hooks witnessed 15 baseline seal creations and 108 ordered replay admission/run records; successful replay had no static build/quote/closure/parser/lowering/issue calls. The original C7a1 44-case/439-record and C6b/C6c 805/6,317-job regressions were also repeated and matched their frozen evidence.

The final independent nine-test run also verified 27 synthetic replay refusals, five seal refusals and all 32 actual same-plan recoveries against the frozen old trace: zero numerical executions on the rejected admissions. An initial full qualification was held because malformed seal-time source-map metadata returned an ordinary source span rather than the frozen seal-boundary ROOT span. The generic seal-boundary correction preserves the diagnostic code with ROOT and zero kernels, while C7a1 original source mapping and genuine numeric-region error spans remain unchanged. The entire independent suite was rerun; no expectation was changed.

One public example with MAX6 has F112, B256, W129,164, P414,368 (R=0). Sharing actual equal-shaped matrix backing reduces F to80, B224 and P414,336; additional shared scalar ingress at count zero reduces F to72, B216 and P414,328. The static W remains unchanged. The independent tests also use an owned input vs distinct/shared offset views and two different typed partitions of the same tape. The results distinguish actual unique backing from numeric equality or declared cap. These figures are historical C6 test evidence units, not timings or production budgets.

```sh
cargo test --locked --offline --lib --features runtime-foundation-experimental runtime_a03e0c_c7a2
cargo clippy --locked --offline --all-targets --features runtime-foundation-experimental -- -D warnings
cargo test --locked --offline --features runtime-foundation-experimental
cargo run --locked --offline --example quality -- --full --no-bench
```

The corrected exact Linux source passed two full qualification runs: 733 default and 807 experimental tests, zero failures and two ignored per configuration; 49/49 numerical acceptance and actual offline WASM/Node FFT comparison of 8,074 bit components. All seven existing release artifacts remained byte-identical to the C5/C6bc/C7a1 baseline. Seventeen old raw CLI responses plus the independently rebuilt protected typed host and 131,072-byte public source boundary were exact, as were 24 isolated legacy tests across 1,447 jobs and 7,254 complete marker rows.

These public commands reproduce the checked-in tests and quality gates; the independent held-out comparison and raw witness collection use a separate verification harness.

C7b must remove test-observer allocations from the proposed opt-in release runtime and independently establish an explicit compile/admission/execution resource policy, including current fingerprint and bounded metadata costs. Real caller interoperation and paired same-build scale/timing gates remain separate; no performance advantage over MATLAB is claimed.

## 中文说明

C7a2 完成测试级不可变封存计划及重复准入，不新增公共接口、语法或生产报价，也不是正式版。

一次封存消耗 C7a1 编译器实际签发的请求，保留唯一原始源码、精确映射和数值计划；从真实类型结构重新编码请求身份，执行一次完整静态复核（包括冷分支、容量闭合及原始编译器证明），预计算旧证据报价模板和类型化执行目录。目录保存稳定索引、路径等，不复制第二张图或保存自引用引用。规范封存摘要显式版本化并绑定原始结构和证据；不把它当成外部授权或原始 IR 导入协议。

每次重放只做真实输入绑定、循环计数、唯一底层缓冲区容量 F、资源上限和当前证据校验；B=F+G，P=F+静态部分，既有测试证据 W 不变。按源顺序先检查全部当前数值指纹，再检查全部原始编译器证明，随后核验当前外层摘要与原始外层证明。复用不可变计划和同一运行器、数值核、调度器；不重新解析、降级、签发、构图、计算闭合或路径。准入拒绝不会执行数值 VM；执行失败或取消不会提交部分结果。

实现 6 组专项测试覆盖 9 个公开封存身份。独立验证从旧版真实类型字段预先计算 11 个封存 ID（9 公开、2 独立保留）与长度；27 次实际准入、73 组旧新实际任务对照、28 份完整原始轨迹及 8 个逐项数值输出比对，合计 8,154 条轨迹、841 次容量采样、14,234 条引用记录、6,127 次探针均与旧证据一致。15 次基准封存、108 份实际调用顺序见证确认成功复用不重复执行静态构图。C7a1 44 例/439 条旧合同、C6b 805 次及 C6c 6,317 次旧真实执行再次相符。

最终独立 9 项测试还覆盖 27 个重放拒绝、5 个封存拒绝，32 次原计划立即恢复均与冻结的旧版原始轨迹完全吻合；拒绝准入时数值执行数为零。初次完整核验发现封存阶段源映射元数据错误返还普通源码位置，而非已冻结的封存边界 ROOT，故暂缓发布。通用修正保留错误码、返回 ROOT 与零内核执行数，不改变 C7a1 原始源码诊断和旧数值指令真实位置；独立 9 项全部重跑，未修改任何预期。

示例 MAX6，独立输入 F112，则 B/W/P/R=256/129164/414368/0；共享矩阵底层时 F80、B224、P414336；计数为零且再共享标量底层时 F72、B216、P414328，静态 W 不变。实际视图拥有者、偏移、同值不同所有者及同一文本不同分区均独立对照。上述为旧测试证据单位，不是运行耗时或真实进程内存。

修正后的精确源码两次 Linux 完整构建：默认 733、实验 807 项测试，均零失败、各 2 忽略；49/49 数值验收，实际离线 WASM/Node FFT 8,074 位分量比对。7 个旧发行产物与 C5/C6bc/C7a1 基线完全逐字节一致，17 组旧 CLI 原始响应、独立编译的受保护宿主、131,072 字节公共源码边界，以及旧 24 项隔离测试实际 1,447 个任务与 7,254 条完整记录全部一致。

上述命令复跑仓库公开测试；独立保留样例和原始轨迹则使用单独的验证程序。

后续 C7b 将单独验收无测试观察器分配的可选生产入口，分别计费一次编译、实际准入和数值执行，并验证跨阶段复用、规模和可重复同机对比。尚无 MATLAB 性能优势结论。
