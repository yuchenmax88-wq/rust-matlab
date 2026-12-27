# A04-01a · Reusable native LU factors

[中文说明](#中文说明) · [Native array runtime](NV-A01-02-ARRAY-MIXED.md) · [Architecture gates](NUMVERIS-ARCHITECTURE-AND-GATES.md)

## Why a reusable factor matters

A large linear system often needs the same coefficient matrix solved for multiple right-hand sides. Recomputing the coefficient decomposition each time wastes work. Numveris now has a scoped reusable native ordinary F64 partial-pivot LU resource. Factorization is separate from the RHS solve; the opaque immutable factor can be cloned as a shared owner, reused without reading A again, and consumed by later numerical domains. It is an explicit opt-in API, not a second language, not a per-circuit special solver, and not yet a replacement for the guarded legacy solver or QR. Migration of legacy paths and optional providers remains independently gated.

`runtime-factor-experimental` extends the existing typed array host. A and B are finite nonempty rank-2 native F64 values; square A, compatible RHS rows. Checked native affine views including signed strides enter directly through the same native backing metadata. A pack and X output are intrinsically required; no additional view materialization or dense projection. The factor holds exactly one immutable source Handle (including full physical parent), normalized row-major packed coefficient storage and per-step pivot history; X adopts one canonical column-major native allocation. Existing typed producer/consumer paths can use output Handles directly without text conversion.

```text
typed A / affine native view ──→ factor(A) ──→ opaque immutable factor
                                      │
typed B1, B2, … / validated views ────┴──→ solve(factor, B) ──→ typed X
                                                                     │
                                                        existing mixed runtime
```

## Numerical contract

The ordinary backend uses normalized partial pivoting with deterministic first-row tie resolution. Only the active coefficient-row suffix is swapped; historical multipliers remain at their original elimination-step positions. It is not a conventional exposed packed PLU and has no mutable raw importer. RHS replay applies the recorded pivot swaps then multipliers, followed by descending back substitution with ascending product sum. All RHS columns are normalized before forward replay; all forward passes precede backsolve. Separate binary64 multiply/subtract/add/divide steps, finite checks, normalization erasure, pivot threshold and bounded growth guards are explicit. Ordinary gradual underflow after normalization is kept. Refusals, one-short budgets and cooperative cancellation produce no new published factor or result, and the earlier factor can be reused. This ordinary profile is not a universal backward-error certificate.

Logical source and factor SHA-256 digests preserve raw bits (including signed zero). Actual physical ownership is separate from content identity. A is fully checked before first factorization; repeated solves do not recopy, rescan or rehash A or refactor coefficients. B's complete initialized physical owner is scanned once per call, including when B shares A's owner; the resident capacity ledger deduplicates physical owners, not equal-valued arrays. An output is newly owned and finite-validated once at adoption.

## Actual public demonstration

With A = [[0,2,1],[1,1,0],[2,0,4]], the same retained factor solves B1 = [-1,-1,14] to [1,-2,3], B2 = [10,3,6] to [-1,4,2], and the paired RHS to both columns. Actual source/factor digests, pivot order and output raw words match an independent Fraction/IEEE-RN reference.

| Operation | Peak numeric backing reservation (bytes) | Logical work | Actual cooperative polls |
|---|---:|---:|---:|
| Factor A | 168 | 1,929 | 19 |
| Solve one distinct RHS | 216 | 1,644 | 12 |
| Solve paired distinct RHS | 264 | 1,747 | 19 |

The reservation counts retained physical A/B owner capacities and required packed factor, pivot and X storage, not process RSS. Logical work is a bounded accounting policy, not measured machine instructions or duration. Scope uses the existing dense/payload and linear-work limits; the current dense 256×256 characterized example fits, and larger inputs may refuse under this profile. There is no claim of unlimited scaling.

## Reproduction and qualification

Linux actual new opt-in feature tests: 842 passed, 0 failures, 2 ignored, format and strict all-target Clippy passed. Public native tests cover 20 factor attempts (14 computed, 6 refused), 31 solve attempts (23 computed, 8 refused), three deterministic scale cases n=32/128/256 with independently frozen all-lane raw hashes, exact one-short limits, and a real previous typed producer→factor→solve→consumer path with COW detach preserving the original. The public release example is scored by the independent oracle rather than relying on stdout success text. Existing array and CSC example outputs are identical with the new feature enabled.

For the public independent well-conditioned dyadic scale cases, exact rational
residual recomputation from actual output words gave these scope-specific results:

| Matrix/RHS count | max absolute residual | max absolute solution error |
|---|---:|---:|
| 32 / 2 | 7.84095e−16 | 1.11022e−16 |
| 128 / 8 | 1.79717e−15 | 4.44089e−16 |
| 256 / 16 | 2.36729e−15 | 4.44089e−16 |

The largest case had max normwise backward error 1.43881e−16 under the
independently justified condition-infinity bound 2.463. This is evidence
for these specific synthetic inputs, not an arbitrary solver error guarantee.

Independent optimized external and actual-site internal validation both
passed 4/4: 33 factor attempts (24 computed, 9 refused), 46 solve attempts
(35 computed, 11 refused) over public and held-out cases; 79 physical/visible
input records, 5,308 actual output F64 words independently checked, 83,076
packed factor words, 466 pivot words and 1,335,152 actual streamed source/
factor hash bytes. The actual raw output files match between the isolated
unmodified release build and the direct observation build; exact rational
residuals, quote charges, refusal prefixes, 50 real cancellation boundaries,
a second physical scan chunk and malformed private metadata controls pass.
No hidden fixture values are included in the repository.

The prior default, typed runtime, CSC and native array test gates respectively
passed 733, 810, 827 and 838 tests, each with zero failures and two ignored.
All 11 protected native/WASM/HTML and prior example artifacts rebuilt byte
for byte; original raw CLI, host and maximum-scale fixtures remained exact.
Default numerical acceptance 49/49 and actual offline Node/WASM passed.
The new example and CI do not change the distributed RC.

```sh
cargo test --locked --offline --features runtime-factor-experimental
cargo clippy --locked --offline --features runtime-factor-experimental --all-targets -- -D warnings
cargo build --locked --offline --release --features runtime-factor-experimental --example typed_lu_factor
python -I -B validation/runtime-factor-v1.py target/release/examples/typed_lu_factor
```

On Windows append `.exe` to the executable argument. New Linux/Windows opt-in CI configured; do not treat Linux evidence as an unverified Windows pass.

The independent public Fraction oracle is reproducible offline:

```sh
mkdir -p factor-reference
python -I -B validation/runtime-factor-v1-oracle.py --suite public > factor-reference/public-numerical.json
python -I -B validation/runtime-factor-v1-oracle.py --suite scale > factor-reference/public-scale.json
python -I -B validation/runtime-factor-v1-prepare-table.py factor-reference factor-reference/generated
cmp factor-reference/generated/public-table.inc.rs src/runtime_foundation/views_runtime/host/factor_v1/public-table.inc.rs
```

The oracle has SHA-256 `650158329ffe81621de62c17edf237ca9deb66b3e109086e14d58095e8b0cf8a`. Frozen synthetic public numerical/scale JSON hashes are `2213d12af9e481d67c4403d6f3ad9872cbc0bbeb17c72145d14f794ea141a2cf` and `d61505797c12547a8c361e68a1a26ab5177d2c89b18a28f70a4cb05529becb2d`. Generated test table is part of the Rust suite. Private held-out values are not distributed.

Performance was measured separately in [A04-01b](NV-A04-01b-LU-PERFORMANCE.md): same host, precision, algorithm, cold factor-each versus one-factor repeated solves and one-factor multi-RHS. The benchmark reports measured times and capacity separately. No speed or MATLAB compatibility claim based on this correctness slice.

## 中文说明

在同一个系数矩阵下反复计算多个右端向量，没必要每次重新分解。A04-01a 新增可复用普通有限 F64 部分主元 LU，分解、求解分别准入；不透明不可变因子可共享，保留实际 A 数据拥有者及全底层容量。受检带符号步幅仿射视图直接写入必需的分解/输出底层，不再制造额外的稠密转换。输出 X 是已有类型化原生 Handle，可直接进入之前的编译器、混合运行时及数值核。

算法按固定顺序归一化和主元交换，仅交换有效后缀，历史消元乘子保留；回放主元与乘子，逐列回代，所有中间乘、加、减、除保持普通 binary64 舍入及有限性校验。归一化消失、近奇异主元、增长阈值、溢出、预算不足、取消等按明确阶段拒绝，旧因子和输入保持有效。普通算法不是全域认证求解器，不能把数值正确性测试当成所有病态矩阵的证明。

公开三阶案例一次分解，右端 [-1,-1,14]、[10,3,6] 分别得到 [1,-2,3]、[-1,4,2]，合并右端结果相同。分解/单右端/双右端实际核算数值底层容量 168/216/264 字节，逻辑工作 1929/1644/1747，实际取消探针 19/12/19；不是运算时间或 RSS。当前规模按既有资源策略派生，而不是永久固定矩阵尺寸，新架构允许以后增加经过验收的后端与策略。

新功能 Linux 全门禁 842 项通过、0 失败、2 忽略，独立公开数值对照 20 个分解尝试、31 次求解及 32/128/256 阶规模，真实旧类型化生产器→LU→消费器、写时分离、容量及错误边界已通过。新开关开启时旧数组与 CSC 示例输出精确一致。

公开良态二进有理规模案例精确分数复核（用实际输出原始数值）：
32/128/256 阶最大绝对残差分别约 7.84e−16、1.80e−15、2.37e−15；
最大绝对解误差不超过约 4.44e−16。256 阶案例的无穷范数条件数独立上界
2.463、最大范数后向误差约 1.44e−16。仅代表上述合成案例，非通用误差保证。

独立优化外部及实际内部观测各 4/4 通过：33 个分解尝试（24 成功、9 拒绝）、
46 次求解（35 成功、11 拒绝），79 个实际输入记录、5308 个输出原始 F64 字，
83076 个紧凑因子字、466 个主元字、1335152 字节实际哈希流均核验。
独立精确残差、资源报价、拒绝前缀、50 个真实取消探针、第二个底层扫描分块及
伪造元数据均通过。直接观测与未插桩优化版本结果逐字节一致；保留夹具未公开。

关闭新功能时默认、旧运行时、CSC、N 维数组分别 733/810/827/838 项通过，
均为 0 失败、2 忽略；11 项旧制品逐字节一致，旧 CLI、宿主与最大规模原始
夹具精确复现，49 项默认数值及实际离线 Node/WASM 通过。已发布 RC 保持不变。

复跑见上方命令。该阶段不改变已发布 RC，也不将旧脚本求解器自动替换；同算法同精度的性能对拍已另行[验证](NV-A04-01b-LU-PERFORMANCE.md#中文说明)；后续推进通用后端接口、QR、稀疏分解与物理求解复用。未实测不宣称性能领先 MATLAB。
