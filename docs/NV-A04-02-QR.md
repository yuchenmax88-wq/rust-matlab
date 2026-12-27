# NV-A04-02 — reusable column-pivoted Householder QR

[中文说明](#中文说明)

**Status: Linux source gates passed; this opt-in development change is separate from the distributed RC.** This is an opt-in native Rust least-squares factorization contract, not a claim of arbitrary matrix support, MATLAB compatibility or MATLAB performance.

## Architecture

The same typed native F64 array Handle supplies both LU and QR. Under `runtime-qr-experimental` (which includes the LU feature), both share checked affine metadata, full-owner validation, exact-capacity reserve, finite normalization and ordered physical scans. QR consumes a rank-2 tall, nonempty matrix directly from its logical affine coordinates. No dense projection of a view, no explicit Q, no normal equation, no unannounced fallback. The prior LU feature-off source locations are preserved and its binary remains a separately checked compatibility witness.

An immutable, shareable `DenseQrFactorV1` retains the actual source Handle, its descriptor, scale, numerical rank threshold, compact column-major R / Householder tails, tau and a zero-based original-column permutation. Equal data in distinct owners is not treated as shared. Source and factor SHA-256 are streamed over specified raw little-endian binary64 values; these hashes identify the computation, not numerical correctness. Repeated solve never rescans, hashes or repacks A. It accepts one or more right-hand sides, uses one reusable m-word scratch, and returns native X and residual norm Handles atomically. Either all columns and both outputs are committed, or neither output is published.

## Algorithm and limits

For m >= n >= 1, normalize by the visible maximum absolute entry; reject erased nonzero input and nonfinite values. Recompute a stable two-pass norm for each candidate column, select the first maximum in current column order, swap the complete active columns including previous R rows. Threshold = 16 * binary64 EPS * max(m,n) * initial maximum normalized column norm, evaluated in the frozen separate-operation order. Reject a pivot norm at or below that threshold; this is a numerical rank gate, not a condition-number estimate. The zero-tail reflector is an identity; otherwise store the Householder tail implicitly below R with tau. Apply Q-transpose to each RHS in reflector order, back-solve R and undo the permutation. The returned residual is the rescaled transformed tail norm, not a certified original residual. All arithmetic stages check finite intermediates; ordinary subsequent underflow is not universally certified.

The current policy admits at most 100,000 logical elements per required native array, including m*n, m*p and n*p, with 40,000,000 work credits, 8 MiB logical numeric resident capacity and 16 MiB logical payload. Quotes are evaluated before numeric allocation or full scans. A 100,000-row single-column least-squares case and other tall cases fit; an arbitrary 256-square QR does not fit this specific work budget. These are current checked profile limits, not unlimited scale, physical RSS or wall-time guarantees. Cancellation is checked on real ordered stages and chunks up to 256 lanes; native output adoption has a bounded existing <=100,000-word finite scan between pre/post polls, explicitly priced. No guarantee of instantaneous cancellation. Rank deficiency, complex QR, regularized least squares, SVD, pseudoinverse, condition estimation, MATLAB language binding and accelerated providers are future gates.

## Evidence

Independent public synthetic and frozen held-out reference cases exercise exact per-operation binary64 rounding, rank/refusal, column swaps, signed zeros, affine ownership, repeated RHS, mathematical exact rational KKT and transformed residual comparison. External reference: [NIST Longley statistical reference dataset](https://www.itl.nist.gov/div898/strd/lls/data/Longley.shtml), privately compared from its decimal source and separately converted binary64 input. Only aggregate evidence and the official source link are public; no external dataset is redistributed. Longley does not confer general certification or make this MATLAB compatible.

Linux optimized actual external verification: 39 factor attempts (32 computed, 7 rejected); 62 solve attempts (52 computed, 10 rejected). All 101 input carriers and 104 raw-result files, 347 X words and 75 residual norms were independently checked. Exact KKT scoring used the actual raw outputs against the original binary64 inputs, not a second execution of the QR code. Separate resource instrumentation passed 25 attempts (15 computed, 10 refused), 648 real cancellation boundaries, 72 resource-cap attempts, and 17 shape/type/capability/identity checks. Three actual numeric reserve sites per successful factor/solve; both output storage pointers preserved. Prior LU feature-on public and four prior unit gates passed.

| Actual independent reference | Longley (16×7 with intercept) | Synthetic 100,000×1 |
| --- | ---: | ---: |
| Max absolute coefficient error | 1.0923753e−6 | 9.75664e−13 |
| Max scaled coefficient error | 1.0471611e−11 | 4.87832e−13 |
| Normalized stationarity | 1.9714388e−16 | 2.43916e−13 |
| Relative RSS objective excess | 4.02243e−23 | 3.80768e−24 |
| Transformed norm-square agreement metric | 7.40605e−18 | 2.75123e−14 |

Scaled coefficient error is max |Δβ|/max(1,|β*|). Objective excess compares the actual raw X against the exact rational KKT optimum. The norm-square metric is |reported norm²−RSS(actual)|/(‖B‖²+RSS(actual)). Longley independent matrix sensitivity estimate approximately 5.99e9 is not an engine condition estimate; the API still reports `not_estimated`. These observed values scope to the listed cases only. No MATLAB or performance comparison was run for this correctness slice.

The learning example and ordinary public synthetic raw transport check:

```sh
cargo build --locked --offline --release --features runtime-qr-experimental --example typed_qr_factor
python -I -B validation/runtime-qr-v1.py target/release/examples/typed_qr_factor
```

On Windows append `.exe` to the binary. The complete algorithm, work/capacity accounting, raw digest and probe policy is [versioned separately](../validation/runtime-qr-v1-contract.md).

Independent actual-site verification also passed, comparing 118,472 packed factor words, 124 tau and 124 permutation words, 1,901,344 raw hash-stream bytes and 407 raw artifacts; direct and uninstrumented optimized results matched. The separate numeric verifier exercised 131 exact public-sized cancellation prefixes and thirteen second-chunk cancellation sites at 100,000 scale. These are separate overlapping suites, not additive unique-case counts. The old LU feature-on public output and four old internal tests passed, and the full old feature-off gate rebuilt all 12 protected artifacts byte for byte. Default/legacy typed runtime/CSC/N-D array/LU test counts: 733/810/827/838/842, each zero failures and two ignored; default 49/49 numerical acceptance and offline WASM/Node. The new QR feature passed 844 tests, zero failures, two ignored, strict Clippy, and the compact public reference checks (25 factor and 39 solve cases, including four deterministic scale recipes). The private observations are not included in the distributed code.

Recreate the synthetic reference table without product output or third-party packages:

```sh
mkdir -p qr-reference
cp validation/runtime-qr-v1-prereg.md qr-reference/PRE_REG.md
python -I -B validation/runtime-qr-v1-oracle.py validation/runtime-factor-v1-oracle.py > qr-reference/public-synthetic.json
python -I -B validation/runtime-qr-v1-oracle.py validation/runtime-factor-v1-oracle.py --scale > qr-reference/public-scale.json
python -I -B validation/runtime-qr-v1-prepare-table.py qr-reference validation/runtime-qr-v1-quote-polls.py qr-reference/public_reference_table.inc.rs
cmp qr-reference/public_reference_table.inc.rs src/runtime_foundation/views_runtime/host/qr_v1/public_reference_table.inc.rs
cargo test --locked --offline --features runtime-qr-experimental
cargo clippy --locked --offline --features runtime-qr-experimental --all-targets -- -D warnings
```

Frozen reference table SHA-256: `bfc564dede0e5ae7f7fc5db9b86869fe7f26bb8c0b109eb2177c02b1c5ac354f` (147,257 bytes). The generator regenerates both public reference JSON files and the compact table deterministically; scale inputs are constructed from small exact dyadic recipes, not large binary data assets. The generated table reproduces the pre-registered synthetic cases and probes, with the independently clarified ReflectorDecision row coordinate. New Windows/Linux opt-in CI is configured; Linux evidence alone is not a declaration that Windows passed.

## 中文说明

A04-02 将通用最小二乘分解推进到可复用的普通有限 F64 列主元 Householder QR，开启实验特性后 QR 和 LU 共用一套原生数组、仿射元数据、资源准入、精确底层容量和有限性扫描。不显式构造 Q，不使用正规方程，不因失败偷偷改用另一套算法；关闭新特性时旧 LU 制品单独做逐字节回归。

一个不可变因子保留实际 A 数据拥有者、完整容量、尺度、数值秩门槛、紧凑 R/Householder 尾部、tau 与列置换。多个 RHS 顺序复用一份 m 字 scratch，输出 X 和变换残差范数仍是原生 Handle，任何后续列或取消失败均撤销两项输出。重复求解不重新扫描、哈希或分解 A。相同内容的不同拥有者不会错误地合并内存。

当前仅支持 m>=n>=1 且数值满列秩的普通实数问题。按最大可见绝对值归一化，逐列稳定重算范数，选择当前顺序第一个最大主元，完整交换有效列；不满足秩阈值或发生归一化消失/非有限运算时明确拒绝。返回的残差范数来自 QᵀB 变换尾部，不是原始方程全域认证。条件数尚未估计。额外保留严格参考路径，不声称通用病态矩阵或 MATLAB 等价。

当前原生数组逻辑元素上限 10 万，工作量 4000 万、数值底层 8 MiB、逻辑载荷 16 MiB。10 万行单列案例在该策略内，但 256 阶一般方阵 QR 的保守工作量报价超限。明确区分逻辑容量和实际 RSS，不将规模案例宣传成速度证据。后续 Cholesky、SVD/eigen、秩亏最小二乘、稀疏分解与可选高性能后端需分别通过相同架构门槛。

独立数值参考结合逐操作 binary64 舍入与原始输入精确有理 KKT，另对真实 NIST Longley 标准参考数据做私有对照；只公开合成夹具及真实数据对照的汇总、官方来源，不发布原始数据。Linux 优化版 39 次分解（32 成功、7 拒绝）、62 次求解（52 成功、10 拒绝）独立验收通过；原始输出 347 个 X 字、75 个残差范数字及 104 文件精确核验。独立资源观测 25 个场景（15 成功、10 拒绝）、648 处真实取消、72 次限额、17 项类型/形状/身份边界全部通过，分解和求解各三个实际数值缓冲区，X 和残差接管指针保持一致。

Longley 实测系数最大缩放误差 1.0471611e−11、归一化平稳性 1.9714388e−16；10 万行单列拟合最大绝对系数误差 9.75664e−13。上表为实际原始输出经独立精确复算的汇总指标，仅对应指定数据，非通用精度承诺。Longley 条件乘积约 5.99e9 是独立输入敏感性分析，不代表程序已能估计条件数。此次没有 MATLAB 同机性能对比。复跑命令见上方，完整数值与资源契约见 [冻结的独立契约](../validation/runtime-qr-v1-contract.md)。最终新特性 Linux 全量 844 项通过、零失败、两个跳过，严格 Clippy 通过；12 个旧制品逐字节一致，旧默认 49 项独立参考以及离线 WASM/Node 验证通过。另直接观测 118472 个紧凑因子字、各 124 个 tau 和置换字、1901344 字节原始哈希流及 407 个原始文件，和未插桩优化版一致。公开表仅含 25 个合成分解、39 个合成求解与四种紧凑规模配方（可由脚本复现），不含保留夹具或真实数据。新增 Windows/Linux CI；不提前声称 Windows 已通过。
