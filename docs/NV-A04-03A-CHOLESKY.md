# NV-A04-03a — reusable native Cholesky factorization

[中文说明](#中文说明)

**Scope:** opt-in ordinary finite real binary64 SPD-only source capability. The distributed release candidate remains unchanged. This is not a general matrix factorization, a certified condition estimate, a MATLAB compatibility claim or a benchmark.

## Common numerical substrate

The Cholesky algorithm uses the same checked native array Handle, affine metadata, full physical owner scanner, exact reserve, finite normalization, provenance stream and native output adoption now shared by LU and column-pivoted QR. There is no new data representation or module-specific interpreter. A `DenseCholeskyFactorV1` retains the original immutable source and one tightly packed lower triangle (column-major). Its `solve` accepts native RHS handles and returns one new native canonical X, which can feed the existing typed VM without a projection copy. Repeated solves do not read, rehash, normalize or refactor A. A source and RHS sharing an actual owner are counted once in the logical resident union; equal content in separate owners is not deduplicated.

Inputs must be finite, square, n>=1. Inspect the full physical owner first; in the original visible column-major scan require positive diagonal and exactly symmetric numerical mirror values before any normalization. Opposite signed zeros compare equal, but both original bits remain in the hash. No averaged, adjusted, or silently symmetrized matrix is accepted. In particular, an asymmetric pair that rounds to equal after scaling is still rejected. The lower triangle is then scaled by a common maximum absolute original entry. Initial nonzero erasure and overflow refuse explicitly.

The left-looking LLᵀ algorithm uses checked incremental packed cursors and separate binary64 multiply/add/subtract/divide/sqrt, no explicit inverse or offset table. Require the rounded diagonal Schur complement d>0 and local ratio d/max(|normalized diagonal|,sum of squares) > RN(32·EPS·n); equality refuses. It is an explicit numerical admission guard, not a proof of mathematical positive definiteness or a condition-number estimate. A factor that is rejected for this guard never silently switches to LU or receives diagonal jitter. Later finite underflow follows ordinary binary64 semantics. For each RHS the existing single X buffer is normalized, forward solved and backward solved in place before proceeding to the next column. A failure or real cancellation before commit drops the entire X; previous inputs and factors remain available.

The complete operation order, digest domains, checked index/cancellation semantics, capacities and work formulas are frozen in the [resource preregistration](../validation/runtime-chol-v1-resource-prereg.md). Packed storage is n(n+1)/2 words, not n² extra storage. Fixed metadata is logical, not physical RSS. Current policy includes n² and np <=100,000 logical elements, 40M work, 8 MiB resident numeric capacity and 16 MiB logical payload. Admitted sizes derive from this policy, not from a hardcoded matrix axis. The independently exercised 260×260, 2-RHS SPD case uses 33,005,077 factor work credits and 812,240 resident numeric bytes. The n=1, 100,000-RHS case uses 6,201,997 solve work credits and 1,600,016 resident numeric bytes. A 316-square factor is explicitly refused by the work cap; n275/n278 are quote-only admitted/refused examples, not performance claims. Cancel probes follow actual loops; native final adoption is an explicitly priced bounded finite scan, not an instant cancellation guarantee.

## Actual independently verified Linux evidence

- 48 factor attempts (30 computed/18 intended refusals) and 65 solve attempts (53 computed/12 intended refusals). Independent optimized external and direct verifiers passed; 103,622 raw X words, 80,373 packed factor words, 1,926,730 actual hash stream/prefix bytes, 214 raw files exact. Exact rational LDLᵀ original SPD truth, actual packed LLᵀ reconstruction and exact residual/forward or known-solution proof independently checked. Numerically SPD but guard-limited cases were intentionally refused. 
- Separate direct resource observer: 23 attempts (12 computed/11 intended refusals), 461 real cancellation boundaries, 54 resource limit cases plus type/shape/identity controls; 6,397,860 actual logical packed read/index/advance channel events matched independent hashes. One actual required numeric reserve per successful factor/solve; output adoption pointer unchanged. Prior LU and QR public and internal compatibility gates independently passed under the new feature.
- Six entirely synthetic cases were independently recomputed using installed SciPy 1.17.0 and NumPy 2.3.5 (single BLAS thread); the actual product X and different algorithm's X have max |Δx|/max(1,|x_product|) = 6.661338147750938e−16 across those cases. The base 3×3 and n1/100,000 RHS cases match exactly, with signed-zero policy checked separately by the raw oracle. This is a correctness comparison, not a speed benchmark or a claim of bit identity across algorithms.

Algorithm reference: [LAPACK DPOTRF](https://www.netlib.org/lapack/explore-html/d2/d09/group__potrf_ga84e90859b02139934b166e579dd211d4.html) and [DPOTRS](https://www.netlib.org/lapack/explore-html/d3/dc8/group__potrs_ga70a04d13ff2123745a26b1e236212cf7.html); the native implementation uses no copied external numerical implementation or new dependency. SciPy is an independent optional validation tool, not a product runtime dependency.

The new opt-in Linux full suite passed 846 tests, zero failure, two ignored; strict all-target Clippy and the public synthetic corpus passed. The full old-feature-off compatibility gate retains all thirteen protected native/WASM/HTML and prior example artifacts byte for byte; old runtime, CSC, native arrays, LU and QR scopes remain separately tested. Default 49/49 numerical acceptance and offline Node/WASM are retained. New native Linux/Windows CI is configured; no Windows result is inferred from Linux. The published RC is unchanged.

Reproduce the public table without protected data or a product execution:

```sh
mkdir -p chol-reference
cp validation/runtime-chol-v1-resource-prereg.md chol-reference/RESOURCE-PRE_REG.md
cp validation/runtime-chol-v1-oracle.py chol-reference/chol-rne.py
cp validation/runtime-qr-v1-oracle.py chol-reference/public-cpqr-rne.py
cp validation/runtime-factor-v1-oracle.py chol-reference/ieee-helper.py
python -I -B chol-reference/chol-rne.py chol-reference/public-cpqr-rne.py chol-reference/ieee-helper.py > chol-reference/public-synthetic.json
python -I -B chol-reference/chol-rne.py chol-reference/public-cpqr-rne.py chol-reference/ieee-helper.py --scale > chol-reference/public-scale.json
python -I -B validation/runtime-chol-v1-prepare-table.py chol-reference validation/runtime-chol-v1-quote-polls.py chol-reference/public_reference_table.inc.rs
cmp chol-reference/public_reference_table.inc.rs src/runtime_foundation/views_runtime/host/chol_v1/public_reference_table.inc.rs
cargo test --locked --offline --features runtime-cholesky-experimental
cargo clippy --locked --offline --features runtime-cholesky-experimental --all-targets -- -D warnings
cargo build --locked --offline --release --features runtime-cholesky-experimental --example typed_chol_factor
python -I -B validation/runtime-chol-v1.py target/release/examples/typed_chol_factor
```

Public table SHA-256 `5c1efa199001cef1a1bc6113ca062b3cab7cff4aa993b65700fbca0398eef942` (142,093 bytes), 34 factors/46 solves including five recipe-based scales. The optional external reference uses the already installed exact SciPy/NumPy versions:

```sh
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1 python -I -B validation/runtime-chol-v1-scipy.py chol-reference/chol-rne.py chol-reference/public-cpqr-rne.py chol-reference/ieee-helper.py > chol-reference/scipy-reference.json
cmp chol-reference/scipy-reference.json validation/runtime-chol-v1-scipy-reference.json
```

On Windows append `.exe` to the compiled executable. The CI feature gate and existing examples do not require SciPy. The independent oracle and resource contracts are fixed, with protected cases omitted. Next architectural step: explicit typed factor dispatcher for LU, QR, Cholesky, separate result kinds and pricing, then condition estimates and general dense/sparse factorization. No automatic selection or fallback.

## 中文说明

A04-03a 引入可复用的普通有限实数 F64 正定 Cholesky 分解，与 LU、列主元 QR 共用原生数组 Handle、仿射元数据校验、真实底层有限性扫描、精确底层分配、归一化、哈希与原生输出接管，不新增孤立数据模型。不可变因子保留真实来源和一份列主序下三角打包数组；多个右端逐列在单一 X 底层内完成前代、回代及原子提交，失败或取消不返回部分输出，也不重新扫描或分解 A。

原矩阵完整检查有限、方阵、严格正对角及数值对称（正负零在数值上相同，原始比特均参与来源哈希）。必须在归一化之前拒绝真实非对称，即使归一化后两端舍入为相同值也不能接受。数值对角 Schur 补须为正，局部比例需严格大于冻结门槛，等于门槛拒绝。没有隐式平均、正则化、抖动或自动 LU 回退；这不是全域正定或条件数认证。当前逻辑数据与运算预算由明确资源策略约束，不能宣传为不限规模或实际 RSS。

Linux 独立优化版实测 48 次分解（30 成功、18 按预期拒绝）、65 次求解（53 成功、12 按预期拒绝）；103622 个原始求解值、80373 个打包因子字、1926730 字节实际哈希流及 214 个文件精确核验。独立资源实测 23 个场景、461 处真实取消、54 次限额检查及约 639.8 万条逻辑索引/游标事件均符合独立参考，分解与求解各只需一个数值缓冲区，接管输出指针不变。原有 LU/QR 公开和内部兼容验证均通过。

独立 exact LDLᵀ、LLᵀ 重构及原始方程精确残差/已知解检查之外，使用已安装 SciPy 1.17.0、NumPy 2.3.5 对六组纯合成场景交叉核对，实测最大缩放差异约 6.66×10⁻¹⁶。260 阶正定系统（2 个 RHS）和单变量 10 万 RHS 规模案例实际通过；316 阶按当前工作预算拒绝，不声称超大任意矩阵、性能或 MATLAB 领先。独立 SciPy 对照不作为程序运行依赖。

新特性 Linux 全量 846 项通过、零失败、两项忽略；严格 Clippy 和公开测试通过。旧特性关闭时 13 个旧制品逐字节一致，旧运行时、CSC、原生数组、LU、QR 各有完整回归，默认 49 项独立验收及实际离线 WASM/Node 保留。新增 Linux/Windows CI，不提前声称 Windows 已验证。

公开合成测试表含 34 次分解、46 次求解，五组规模采用紧凑确定性配方。生成、校验及运行复跑命令见上方。[资源、哈希、取消和诊断契约](../validation/runtime-chol-v1-resource-prereg.md) 已冻结；不发布私有保留夹具。下一阶段统一 LU/QR/Cholesky 显式分解调度，随后进行条件估计及更一般的稠密/稀疏分解，绝不使用隐式回退填补缺口。
