# NV-A04-SPARSE-01c — Reusable sparse LLᵀ multi-RHS solve

[中文说明](#中文说明)

Host-only experimental ordinary finite real F64 solver layered on the admitted [native symbolic plan](NV-A04-SPARSE-01A-SYMBOLIC.md) and the immutable [sparse numerical LLᵀ factor](NV-A04-SPARSE-01B-LLT.md). Enable `runtime-sparse-llt-solve-experimental`. The explicit Rust entry points are `runtime_experimental::host::sparse_llt_v1::solve::{solve_quote, solve, SparseLltSolveLimitsV1}`. This reuses the actual original numerical source, factor and symbolic plan, not a new factorization or a different sparse representation. It is not a general indefinite LU/LDLᵀ, arbitrary sparse input, graph integration, or a MATLAB compatibility claim.

## Numerical contract and actual storage

The admitted factor is finite real SPD, with original source, pattern, ordering, scale and normalized numerical factor descriptors. RHS is a native rank-two finite F64 dense handle of shape n×p, including admissible affine views. It retains the full physical RHS owner; a view with nonfinite hidden backing is not silently accepted. A sparse RHS, an incompatible shape/type/layout, or an invalid factor is rejected explicitly. The legacy n, n×p, nonzero/fill, resident and work caps still apply.

For permutation p_j let L Lᵀ = P(A/s)Pᵀ, with positive factor scale s. Each physical RHS owner word is inspected with a debit before read; the output is allocated once and initialized in original coordinate order with b/s. Forward substitution visits plan row-incidence entries in ascending preceding-column order; backward substitution visits the packed CSC column suffix. Both update x[p_j] directly in the same original-coordinate output vector. Products and sums are separately rounded, with the same explicit -0 seed and checked local arithmetic/authority guards; normalization erasure, overflow, malformed authority and cancellation are typed failures. The factor is immutable and preserved across repeated solves. The solver does not compute an inverse, reanalyze or refactor, densify the sparse matrix, allocate a permutation vector or transpose, materialize an affine RHS, or use iterative refinement as a silent fallback. It does not promise accuracy on arbitrary ill-conditioned systems.

With F structural factor slots, D=F−n, H physical RHS words and Q=n×p logical output words, the quote accounts full retained factor, full physical RHS and the one new output allocation:

- B = B_factor_retained + 8H + 8Q bytes, payload B+8192, response zero.
- Both triangular passes visit D×p stored off-diagonal terms; structural zeros are not pruned. The public quote exposes work floor, upper bound, and exact per-phase credits/counters.
- The existing logical budget and cancellation policy are enforced before actual operations, including finite inspection, normalization, adoption and publication. Output ownership is transferred from the same native Vec after a single metered adoption scan, without a second opaque constructor or numeric copy. Only an independently admitted and fully constructed private pending owner may cross Commit. Failure/cancellation before Commit drops pending output, preserving source, RHS, plan and previous factors and solutions. No additional work is charged/executed after successful Commit.
- The accounting is logical numeric capacity, not measured OS RSS/allocator overhead. Metadata allowance of 8192 bytes is retained from the new-stage contract; it does not enlarge previous profile budgets.

## Actual independent evidence

The candidate R2 core has already passed the independent resource gate in the production optimized LTO configuration: 4/4 test groups, 71 scenarios, 198 small cancellation cuts and 73 sampled large cuts/retries. Native observers verify debit-before-read, one output vector and actual pointer adoption, no old opaque constructor, immutable input authority, and reclamation of pending owners on failure and retry. The separate independent numerical non-LTO run passed 62/62 cases (24 success, 38 legitimate refusal), including public synthetic and segregated retained checks, exact raw factor and plan legacy comparisons, residual/energy measurements in original coordinates. The production optimized LTO rerun also passed all 62/62, with public and separately retained 497/175 canonical markers, 340/118 raw manifests, and independent scorer results byte-identical to the preliminary run. Actual factor reuse and all 434 old factor/plan raw records matched the published 01b baseline.

Actual large synthetic cases (logical buffer accounting, not elapsed-time/RSS claims):

| Shape | Work credits | Polls | Logical peak bytes |
|---|---:|---:|---:|
| 100,000 diagonal order, single RHS (natural and provided ordering) | 5,423,341 | 21,101 | 7,600,020 |
| 1 order, 100,000 RHS | 5,704,591 | 302,351 | 1,600,080 |
| 100 order, 1,000 RHS | 5,425,591 | 23,351 | 1,606,020 |

The first case retains the 6,000,020-byte factor and uses only the 800,000-byte physical input plus 800,000-byte output; payload is 7,608,212. This is real work on a compact diagonal sparse matrix, not 10^10 dense values or arbitrary filled sparse systems. Exact independent output bits and original residual/energy checks passed in both independent numerical runs. The earlier ~6.87 MiB factorization and new ~7.25 MiB solve are distinct stages. Resource credits are not elapsed time or FLOPs. No MATLAB speed claim is made.

The final Linux integration passes strict formatting/Clippy and 860 full feature tests, zero failures and two ignored. The shipped public synthetic numerical table exercises 46 public cases (42 actual solve calls and four genuine strict ingress refusals); resource regressions exercise 70 public cases, 195 small cuts and 73 large cuts/retries without intrusive private observers. The independent full proof above is a separate gate. Reproduce the public reference tables and optimized tests:

```bash
cargo fmt --all --check
cargo clippy --locked --offline --features runtime-sparse-llt-solve-experimental --all-targets -- -D warnings
cargo test --locked --offline --features runtime-sparse-llt-solve-experimental
{ printf '&[\n'; python -I -B validation/sparse-llt-solve-reference/solve-reference.py | python -I -B validation/sparse-llt-solve-reference/render-public-test.py; printf ']\n'; } > sparse-solve-reference.rs
cmp sparse-solve-reference.rs src/runtime_foundation/views_runtime/host/sparse_llt_v1/sparse_llt_solve_v1_public_table.rs
python -I -B validation/runtime-sparse-llt-solve-v1-prepare-resource-table.py > sparse-solve-resource-reference.rs
cmp sparse-solve-resource-reference.rs src/runtime_foundation/views_runtime/host/sparse_llt_v1/solve/resource_regression_data.rs
cargo test --locked --offline --release --features runtime-sparse-llt-solve-experimental --lib public_tests::public_solve_numerical_reference_cases
cargo test --locked --offline --release --features runtime-sparse-llt-solve-experimental --lib solve_resource_public
```

All 16 incumbent optimized artifacts and the independently tracked LU-condition executable (17 total) were regenerated byte-identical, with raw17/host/max and 277 prior dispatcher markers exact. Default quality (733 tests, 49/49 acceptance, real WASM/Node) and original runtime/CSC/array/LU/QR/Cholesky/dispatcher suites passed. Prior optimized symbolic 2+4, LLT 1+4, LU-action/condition 2+4+3 and separate LU-condition integration 1/1 all passed. These compatibility runs used the exact same production R2 source, with the new public test registrations isolated; the final public integration passed separately. Published [8752e7b](https://github.com/yuchenmax88-wq/rust-matlab/commit/8752e7b26dc6697df26f04c2f2addde1a039324c) passed 32/32 Linux/Windows CI jobs ([standard](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52293133866), [opt-in](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52293133797)). Full feature Linux 860/0/2 and Windows 859/0/2, each with five further optimized public tests. The downloadable RC remains unchanged.

The subsequent [hardware-adaptive resource architecture](NUMVERIS-ADAPTIVE-RESOURCE-ARCHITECTURE.md) will remove arbitrary dimension limits under versioned new profiles, while preserving legacy behavior and actual hardware/algorithm/representation-based admission. Million- and ten-million-order diagonal cases remain planning targets, not tested results.

## 中文说明

01c 是在同一原生 CSC 符号计划与数值 LLᵀ 因子上复用执行多右端求解。显式开启 `runtime-sparse-llt-solve-experimental`；通过 `solve_quote`、`solve` 使用同一个不可变因子，不另造内核，不重复分解、不展开稠密矩阵、不构造转置。有限实数 F64 的二维 n×p RHS 可使用受检仿射视图；完整物理所有者参与资源报价与非有限值检查。

对归一化后的因子按行关联正向、CSC 列后缀反向代入，直接在原坐标下读写唯一输出向量；按实际操作先计费再读取，包含最终单次带计量所有权接管及 Commit。失败/取消释放临时结果，源、计划与因子保持不变；无第二段求解 scratch 或隐藏数值拷贝。逻辑峰值 B=因子保留容量+完整 RHS 物理容量+8np，载荷 B+8192。该容量并非机器实测 RSS，也不保证病态数值问题收敛或准确。

独立正式 LTO 资源 **4/4**，实际 71 场景、198 个小型取消点与 73 个大型取消/重试；原始读写、单向量分配、指针接管、旧构造器零调用及事务释放均核对。独立非 LTO 和正式优化 LTO 数值均 62/62（24 成功、38 正确拒绝）；公开与单独留存的 497/175 条规范记录、340/118 项原始清单、评分均逐字节一致；434 项历史因子和计划原始记录及复用行为与已发布 01b 一致。真实两组 10 万阶稀疏对角单 RHS，W=5,423,341、21,101 次检查、逻辑峰值 7,600,020 字节（约 7.25 MiB），总载荷 7,608,212；另外 1 阶 10 万 RHS、100 阶 1000 RHS 都已完成。此结果不是十万阶任意填充系统，不是稠密矩阵规模，不是通用 MNA，也不是同机 MATLAB 性能对比。

最终 Linux 集成格式、Clippy、860 项完整功能测试均通过（0 失败、2 忽略）；公开数值 1/1、资源 4/4 优化回归通过，公开参考可逐字节再生成。16 个旧优化构建与独立 LU 条件数构建共 17 项逐字节一致；旧原始输出、宿主、277 条调度记录、默认 49/49 验收及真实 WASM/Node 通过，旧优化符号、LLT、LU 逆作用及条件数也通过。已发布 8752e7b 的 Linux/Windows 共 32/32 CI 全绿，本功能 Linux 860/0/2、Windows 859/0/2，各另有 5 项优化公开测试。下载 RC 不变。独立全面验收与仓库公开回归测试范围有明确区分。

下一阶段启动[统一硬件自适应资源底座](NUMVERIS-ADAPTIVE-RESOURCE-ARCHITECTURE.md#中文架构设计)，通过实际资源、算法填充和可表示性准入逐步突破旧限制。百万/千万规模仅是下一阶段验收目标。
