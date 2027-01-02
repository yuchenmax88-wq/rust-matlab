# Reusable native complete orthogonal decomposition (N7d3a)

The native resource-owned host API now adds a minimum-Euclidean-norm
least-squares route for the **explicitly accepted CPQR numerical rank
model**, without changing the strict full-column-rank or ranked-basic
solutions. This checkpoint is the direct foundation; it is not yet a
new `calc`/script operator.

For finite real canonical F64 `A` with `m >= n > 0`, use the same active
job to import `A`, call `factor_native_dense_qr_ranked_v2(&A,m,n,...)`,
then call `factor_native_dense_qr_cod_v1(&A,&F,...)`. The resulting COD
factor can be reused with separate genuine `m × p` RHS buffers using
`solve_native_dense_qr_cod_v1(&A,&F,&C,&B,p,...)`. The solve returns two
actual immutable result owners (solution and per-RHS model residual).
Tracked COD factors are repinned through the authentic same-job source
and rank factor. Source identity is not a byte-equality substitution.

## Numerical model and storage

- The original CPQR normalizes and factors `A` once. Let `r` be its
  accepted rank, `Rtop` the first `r` upper-trapezoid rows in the packed
  factor. The new factor is a second ordinary Householder CPQR of the
  virtual `n × r` source `T = Rtopᵀ`, including explicit logical zeroes.
- The virtual source borrows the primary packed storage without
  allocating a dense copy of `T` or reading below-diagonal Householder
  tails as matrix entries. The actual secondary packed words, tau and
  permutation are three independently owned buffers. A genuine rank-zero
  marker has no numeric secondary owners.
- Each solve reuses the shared RHS normalization, primary reflectors,
  forward triangular solve of the secondary transposed factor, reverse
  reflectors and original-coordinate scatter. A single real scratch
  allocation is released before atomic adoption of the two outputs.
- For exact column dependence the result is a minimum-norm least-squares
  solution of the represented original model (up to ordinary floating
  error). When nonzero directions are truncated by the explicit CPQR
  threshold, the guarantee is for the *rank-truncated model*, not
  arbitrary original residual or stationarity. No normal equations, SVD,
  exact-rank proof, underdetermined `m<n`, MATLAB language execution, or
  claim of MATLAB performance superiority is involved.

## Independent evidence

[Pre-implementation numerical contract, exact Fraction oracle and reference](../validation/native-dense-qr-cod-v/README.md)
· [Independent ownership, paid-prefix and resource contract](../validation/native-dense-qr-cod-r/R-prereg.md).

The duplicate-column example `A=[[1,1],[0,0]]`, `B=[1,0]` distinguishes
ranked-basic `[1,0]` from COD `[0.5,0.5]`. The independent model includes
nonidentity secondary pivoting, exact threshold equality and adjacent
binary64 values, signed zero, genuine full-column-rank and all-zero cases.
The actual full-storage tall fixture has 100,000 rows, three columns
`u,2v,4u`, rank two, and two independently imported 100,000×2 RHS matrices.

The final exact-source targeted gate passed **8 numerical / 14 resource
checks in standard Debug, optimized O3, and a direct optimized 1 MiB
process stack**. The genuine large fixture's secondary factor added
80 committed numeric bytes (48 packed, 16 tau, 16 permutation), with
three actual allocation attempts and a single 303,959-work debit; the
actual secondary factor completed 1,205 polls. Each of two independent
RHS solves paid 8,008,246 work, completed 6,296 polls, and committed only
64 output bytes (48 solution + 16 residual) after releasing its actual
800,000-byte scratch. All raw output words, exact model objective and
independent original-equation/nullspace checks passed. These are direct
kernel checks, not whole-CLI or MATLAB timings.

[Actual numerical O3 log](../validation/native-dense-qr-cod-v/actual/release.log)
· [Actual resource O3 log](../validation/native-dense-qr-cod-r/actual/release.log)
· [Actual direct 1 MiB numeric](../validation/native-dense-qr-cod-v/actual/1m.log)
· [Actual direct 1 MiB resource](../validation/native-dense-qr-cod-r/actual/1m.log).

## 简体中文

直接宿主接口新增可复用完全正交分解（COD），对显式秩感知 CPQR
数值模型求最小欧氏范数解，而非仅给已选列的基本解。第二次 QR
使用一次借用的虚拟上梯形转置，真实三缓冲，无完整转置副本；
同一真实数据源、主因子和次因子认证后可多次求解。一个真实工作缓冲，
解与残差两所有者原子提交。秩零使用真实认证标记而非虚构数值因子。
精确相关列时可得到原模型的最小范数解；非零方向被明确阈值截断时，
只对截断模型作承诺。不使用正规方程，不称为 SVD，不声称任意欠定矩阵
或与 MATLAB 的性能优势。下一阶段接入主计算引擎。


## Final exact-source acceptance · 2027-01-02

Cloud Linux: **2,015 default / 2,051 all-feature tests passed**, zero
failures, 88 explicitly ignored. All 22 focused checks passed in all
three execution modes (Debug, optimized O3, direct O3 with 1 MiB stack).
All 49 independent acceptance checks and three strict Clippy
configurations passed. All 312 previous primary CLI cases and their
archived input/output/receipt bytes reproduced exactly (elapsed timings
excluded), including all 54 ranked QR cases. The 84/92/29 older raw
records, 173 historical cases, twelve actual previous scale checks,
three actual 400,000-observation decoded streams and schema8 WASM
45/45 were verified. Four offline artifacts reproduce bit-for-bit.
Canonical native optimized binary: 9,407,752 B, below 9 MiB; SHA-256
`ca35fb828d1dcd242d4a26cb2b9aba93474afb1364d8be5cca1928a92b565e36`.
The previous exact N7d2 GitHub [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53279188408)
8/8 and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53279188445)
30/30 succeeded across Windows/Linux; the new revision has its own CI.
No version-release or same-machine MATLAB performance claim is made.


Remote verification of exact N7d3a `55c72f0`: [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53285822542) 8/8 and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53285822561) 30/30 succeeded on Windows/Linux (2027-01-02). Primary calculation binding is implemented in [N7d3b](NV-NATIVE-CALC-DENSE-QR-COD.md).
