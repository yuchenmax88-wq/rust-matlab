# A02-02 · Canonical sparse values in the shared typed mixed runtime

[中文说明](#中文说明) · [Previous sparse stage](NV-A02-SPARSE.md) · [Shared mixed host](NV-A03E0C-C7B2-PUBLIC-MIXED-HOST.md) · [Scale evidence](NV-A03E0C-C7C-SCALE-AND-REUSE.md)

## Architectural intent

Numveris previously admitted native sparse COO→CSC construction and
application in a bounded v6 stage, and the mixed v7 host could directly
reuse its **dense** result. That did not make CSC a first-class mixed
runtime value. A02-02 addresses that gap using the same Rust typed
compiler, immutable numeric plan, control graph, region execution,
native SpMV arithmetic, staged frame and transactional ownership
machinery. No dense square allocation or sparse-to-dense adapter is
needed for a CSC operand.

The new explicitly selected opt-in profile
`runtime-mixed-csc-experimental` (numeric version 8, identity profile 2)
preserves the old public Dense/COO InputKind enum and the old
`runtime-mixed-host-experimental` mixed-v1 API. It uses its own opaque
declared spec and immutable identity/price/receipt. New CSC values in this
profile are immutable external roots: checked canonical owned CSC or the
same Handle emitted by the earlier native producer. They can be aliased,
carried across a loop and passed to a child function; this scope does not
include creating, mutating, indexing or factorizing CSC within mixed code.

A declared CSC shape and maximum stored-entry count are independent from
actual nnz and actual full allocated backing. CSC uses zero-based column
pointers and row indices, exactly finite nonzero little-endian f64 values,
strictly ordered rows per column; empty CSC remains valid. External
constructor adopts exact-capacity owned buffers; valid legacy producer
slack is charged at its full actual allocated capacity. Equal numerical
content does not imply common ownership. All owner identity checks use
immutable Arc identity, not a numeric hash or a process address in
persistent identity. Each declared ingress CSC name is fully checked once,
even if two names alias one owner; thereafter bound metadata and actual
owner membership are checked at existing execution/boundary/census sites
without repeated full scans. Existing dense input/view rules remain
separate.

## Static admission and numerical guarantees

The new profile's canonical request and outer seal include an explicit
profile tag 2 and the original ordered CSC declarations (rows, columns,
maximum nnz, full maximum backing bytes, view=false). The 55-field
logical production price is the old ordered 49 fields plus six
profile-specific charges/maxima: canonical admission work, CSC metadata
and owner checks, native apply extra work, maximum calls, maximum terms,
and maximum output bytes. The price witness is 498 bytes. These are
conservative abstract logical costs, not CPU cycles or exact allocator
bytes. The potential MAX path, including both alternatives, reserves
work/output even when an actual N=0 job does not execute a kernel.

For the fixed public rectangular 3×2 A/B and 2×1 X, MAX6 controller,
actual build-only evidence independently matched all 55 fields,
canonical 540-byte request encoding and 18,326-byte structural encoding,
actual structure/price digests, and six independently frozen static
public/protected plan identities. The public declared CSC max nnz is four
per A/B, native call maximum six and output maximum 144 bytes. With
canonical distinct actual backing F240 the job quote is B432 bytes,
Wa240,142, We306,825, W546,967, P33,768 bytes and R0. A quote is not an
actual admitted job. No numerical driver entered during static tests.

Static-only root/independent optimized tests passed constructor ownership
and empty/bad canonical controls, compile refusal and cold MAX0 controls,
ten forged numeric/outer metadata/witness checks, and explicit denial of
new profile 2 in the old admission path even with dense-only valid
inputs. Existing seven publication artifacts were rebuilt and matched
byte-for-byte, all original default/runtime tests and acceptance preserved.
The earlier line-location-only artifact discrepancy and subsequent helper
code-generation discrepancy were both kept as HOLDs; source was repaired
to retain the same original compiled code and panic locations. No binary
normalization or expected artifact relaxation was used. Narrow format
preservation on affected functions protects the preexisting binary
locations; new statements retain explicit feature/profile checks.

## Actual runtime qualification

The qualified Linux x86-64 optimized build ran the five public jobs on
one sealed plan (the two CSC operands are 3×2). Each output has exact
binary64 words from the independently computed scalar Fraction oracle:

| Repeats | Returned vector | Native SpMV calls / terms | Borrowed CSC / RHS bytes | Native output bytes | Membership checks / comparisons |
|---:|---|---:|---:|---:|---:|
| 0 | [-1, 0, 0] | 0 / 0 | 0 / 0 | 0 | 52 / 84 |
| 1 | [1, 2, 2] | 1 / 3 | 72 / 16 | 24 | 140 / 203 |
| 2 | [-2, -1.5, 2] | 2 / 7 | 160 / 32 | 48 | 228 / 348 |
| 5 | [1, 2, 2] | 5 / 17 | 392 / 80 | 120 | 492 / 731 |
| 6 | [-2, -1.5, 2] | 6 / 21 | 480 / 96 | 144 | 580 / 876 |

Actual full canonical scans are two, one per declared CSC name in each
job, even for two aliases of one owner. Native numeric input and output
copies, native scratch heap and dense-square bytes, and numeric frame
and return copies are zero in these runs. The N=6 job's tagged live
backing peak is 296 bytes and final backing 272; this is not whole-process
allocation or RSS. Native outputs are new adopted buffers, not zero
allocation. Logical quote and actual observed counters are deliberately
separate.

The independent optimized verification comprised five external tests and
five narrowly instrumented internal tests. The external verifier examined
21 primary actual cases, 8,598 exact pointer/row/f64 words, 442 value
records, 40 common receipts and 37 CSC/native receipts; six unchanged
parent view records, three exact late failures, 40 preflight refusals,
two original native producer controls and two downstream consumer runs.
Internal observations confirm the actual common control driver, numeric
region VM and shared native SpMV loop, and confirm that full canonical
scans are confined to ingress; no optional recording allocation in quiet
mode. Shape/cap checks allow a validated contiguous column view without
a numeric adapter copy. Equal-content but foreign owners and altered
snapshots are refused, including before native traversal. Late product
and accumulation overflow, cancellation at four actual probe locations,
and same-plan recovery preserve prior results and original owners.
The new public diagnostic includes the actual active child call identity
on a failure in a child numeric region; existing internal cursor and old
public diagnostic occurrence rules are unchanged.

This is opt-in host functionality on the development main branch. The
Linux full new-feature gate is **827 passed, 0 failed, 2 ignored**, with
strict formatting and all-target Clippy. Existing old mixed-host and
scale examples under the new feature passed 302 complete raw word-file
comparisons; original sparse v6 replay passed all 16 negative prefixes.
The original default and runtime-only gates were rebuilt on the exact
implementation source: 733 and 810 tests, respectively, zero failures
and two ignored each; 49/49 ideal reference checks and real offline
WASM/Node validation passed (8,074 FFT bit components). All seven legacy
compiled artifacts matched their protected baseline byte for byte.
All 13 legacy execution steps, 17 additional raw command records and
the original host/max controls passed unchanged.
The independent retained cases are not included in the public fixtures.
The same-language public tests and the independently generated synthetic
oracle below are reproducible without that private suite.

### Reproduce

```sh
cargo test --locked --offline --features runtime-mixed-csc-experimental
cargo run --locked --offline --release --features runtime-mixed-csc-experimental --example typed_mixed_csc_static
cargo run --locked --offline --release --features runtime-mixed-csc-experimental --example typed_mixed_csc
python -I -B validation/runtime-mixed-csc-oracle.py > /tmp/numveris-csc-expected.json
cmp /tmp/numveris-csc-expected.json validation/runtime-mixed-csc-oracle.json
```

Observed public optimized stdout:
[static](../validation/runtime-mixed-csc-static-linux.txt) and
[executed](../validation/runtime-mixed-csc-executed-linux.txt).
Builder and execution checks used rustc 1.100.1
(20ddd01716a87c0fcf06ae4752d85a4abc15bcdf), x86_64-unknown-linux-gnu.
Executable SHA-256: static
`a94578ee79788027ec1dd54b3bcddd82b02e25b3b1aeb35766d1773ca912b749`,
executed
`eefa1d5a8b99557ef94b9020a0291a1bad29efa1a2ebecc39415b5ecb4bd8480`.

The first example builds and seals only; the second executes five actual
jobs and asserts expected bits, owner identity and receipts. The Python
script contains a separate rounded-to-binary64 scalar reference, not an
engine wrapper. Its ten public expected cases are frozen in
[the JSON reference](../validation/runtime-mixed-csc-oracle.json) and
checked in the Rust tests, including distinct equal-content owners, empty
CSC and legacy allocated slack. The new opt-in Linux/Windows CI runs both
executables and all feature tests; cross-platform results require actual
CI completion. No benchmark or new release artifact is claimed here.

Next gate: make N-dimensional typed views and ownership usable through
the existing compiler/VM, then add reusable factorizations behind a
common numerical backend. No additional specialized interpreter or
unreviewed numerical dependency is proposed by this step.

## 中文说明

A02-02 解决旧版只在单独稀疏阶段持有 CSC、跨到混合控制只能传递稠密结果的架构缺口。
新独立可选 profile2 使用已有统一 Rust 编译器、版本8数值计划、共同调度器、原生 SpMV
及事务生命周期。受信外部 CSC 可直接参与循环携带、条件和函数形参，不复制整张矩阵、
不稠密化、不自造第二套执行器。新旧接口、资源价格、封存及收据各自明确，旧公开 InputKind
不增加枚举分支。

每个声明 CSC 入口名称完整校验一次，真实底层拥有者按 Arc 身份保持；运行中只校验不可变
元数据、实际全底层容量及拥有者成员关系，不反复扫描 CSC 数据。规范 CSC 的指针和行号从0
开始，按列严格有序，数值为有限非零 binary64，允许空稀疏矩阵。旧生产者可能保留额外容量，
必须按实际容量计价，不按逻辑非零数掩盖。数据相同不等于同一个拥有者。该范围尚不允许在
混合代码里构造、修改、索引或分解 CSC。

静态门已独立完成：真实签发 540 字节请求、18,326 字节封存，全部 55 项报价及六个独立
公开/保留算例身份完全相符，含冷路径和错误控制，未进入数值驱动。原 733/810 项测试、
49/49 理想验收及七个既有发行制品逐字节一致；源码行号修正和一次辅助函数导致的只读数据
布局变化均如实保留历史 HOLD，最终通过实际重编译恢复，不改二进制或冻结预期。

Linux x86-64 优化构建实跑同一封存计划的五组公开任务，结果逐位对应独立 Fraction
参考；N=0、1、2、5、6 的输出分别为 [-1,0,0]、[1,2,2]、[-2,-1.5,2]、
[1,2,2]、[-2,-1.5,2]。N=6 实际六次原生 SpMV、21 项、借用 CSC 480 B
与右端 96 B、创建并接管输出 144 B。原生数值输入/输出复制、原生 scratch 堆、
稠密方阵字节、函数帧和返回的数值复制均为 0。标记底层活跃峰值 296 B、最终 272 B；
不是整个进程内存或 RSS，也不是零分配。每次任务两次入口完整校验，后续仅核真实拥有者。

独立优化构建外部 5 项和内部观察 5 项全通过：21 个主要实际案例、8,598 个原始指针/
行索引/数值位、442 条值记录、40 份通用收据、37 份 CSC/原生收据、6 条不变父视图、
3 次精确迟发失败、40 次准入拒绝、2 个旧生产器及 2 次旧消费器。验证了共用调度器、
数值执行区域、同一真实原生 SpMV 循环，不另起解释器；连续列视图直接借用；静默方式
不为可选记录分配；相同内容但不同的未登记拥有者和篡改元数据拒绝，原有结果不会被
溢出或取消污染，同计划修正输入即可再运行。新公开诊断在子数值区域失败时记录实际
活跃调用帧，保留原调度器和旧诊断定义。

新特性 Linux 全量 **827 通过、0 失败、2 忽略**；fmt 与全目标严格 Clippy 通过。
旧混合宿主及 C7c 规模案例在新特性开启时仍实际通过 302 个完整原始文件验收；
旧稀疏 v6 16 项负例保持。
原默认 733 项与原运行时 810 项零失败、各 2 忽略，49/49 理想参考与实际离线
WASM/Node（FFT 8,074 原始位分量）通过；七项旧编译制品逐字节一致，13 道原门禁、
17 组追加原始命令以及旧宿主/边界控制保持。
独立保留算例不在公开参考中。公开复跑命令见英文段，上方 JSON 是十个合成算例
独立计算的冻结参考；两个 Rust 示例分别执行静态封存和实际五任务。新 Linux/Windows
CI 已加入，具体平台结果以实际运行完成后为准。不改变已发 RC、无 MATLAB 性能对照，
不声称是通用稀疏求解器。下一优先级：统一 N 维类型化数组及视图真正贯穿现有 VM，
再建立可复用数值分解后端。
