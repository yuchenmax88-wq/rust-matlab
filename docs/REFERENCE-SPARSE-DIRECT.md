# Sparse direct solver architecture references

[中文说明](#中文说明)

Status: research and proposed design, not implemented sparse factor support or a third-party dependency approval. The purpose is to avoid building separate physical-model-specific solvers and to develop reusable sparse matrix infrastructure.

## What to adopt as design principles

- [faer 0.24.4 sparse Cholesky API](https://docs.rs/faer/latest/faer/sparse/linalg/cholesky/fn.factorize_symbolic_cholesky.html) separates symbolic ordering and structure from numerical factor storage and scratch. Its [source documentation](https://docs.rs/faer/latest/src/faer/sparse/linalg/cholesky.rs.html) also explains the pattern invariants that callers must satisfy. Numveris should enforce exact canonical column pointers and row-index identity before rebinding a plan; the digest is provenance, not the only equality check.
- [SciRS2 v0.6.7 sparse design](https://github.com/cool-japan/scirs/blob/v0.6.7/scirs2-sparse/README.md) distinguishes storage formats, operators, iterative solvers and preconditioners. A direct factor is different from an incomplete preconditioner. [OxiBLAS v0.2.4 sparse Cholesky source](https://github.com/cool-japan/oxiblas/blob/v0.2.4/crates/oxiblas-sparse/src/linalg/cholesky.rs) provides useful algorithm context, but its permutation, triangle selection and dynamic factor construction need separate correctness/resource review. Do not assume the same implementation scales to a bounded reusable factor.
- [SuiteSparse v7.14.1 CHOLMOD analysis](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/v7.14.1/CHOLMOD/Cholesky/cholmod_analyze.c) separates symbolic work from [numeric factorization](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/v7.14.1/CHOLMOD/Cholesky/cholmod_factorize.c). The latter can return a true status while identifying a non-positive-definite factor by its detailed status and minor; an unsymmetric input mode can instead factor a normal product. Thus a wrapper must check actual completion, problem identity and original symmetry rather than treat a Boolean or a selected triangle as the only evidence.
- [SuiteSparse KLU](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/v7.14.1/KLU/Include/klu.h) provides a separate reference for sparse pivoted LU and BTF/ordering. Its [numeric refactor source](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/v7.14.1/KLU/Source/klu_refactor.c) illustrates why reusing a symbolic pattern does not guarantee that reused numeric pivots remain valid.

These are architectural references, not imported code. Licensing, transitive notices, portability, dependency security, exact resource evidence and independent correctness tests are separate requirements before selecting an optional external provider. The current native Rust core remains unchanged.

## Proposed NV-A04-SPARSE-01 gates

1. **Symbolic analysis:** immutable canonical CSC structure, explicit bijective permutation and inverse, checked dimensions, elimination tree/reach and exact fill counts. Price temporary work and actual allocation; reserve factor slots only after capacity approval. Avoid dense clique construction or repeated full-column scans.
2. **Numeric factorization:** exact structural rebinding, strict original symmetry for SPD, normalized finite arithmetic and clear near-pivot refusal. Fill into the preapproved packed slots with a bounded scratch; no silent regularization, fallback or partial success.
3. **Reusable solving:** immutable factor handle, multiple right-hand sides, explicit resource and cancellation receipts, external residual/energy oracles. Distinguish symbolic, numeric and solve costs.
4. **Ordering and indefinite systems:** compare fill-reducing ordering with independently scored work and memory. Later add a separately supported pivoted sparse LU or LDLᵀ path for general MNA/DAE, not a claim that SPD LLᵀ solves all electrical networks.
5. **Persistent topology:** retain versioned structural slots that permit numeric zero for Newton iterations or topology updates. Do not silently reuse the current canonical nonzero CSC value as a structural pattern contract.

Adversarial verification must include equal nnz/different patterns, exact structural fill cancellation, non-involutory permutations, mismatched triangles by one ULP, indefinite/singular refusal, near-pivot and normalization erasure, sparse diagonal and fill-heavy resource limits, repeated values on one symbolic plan and cancellation before/after each lifecycle boundary. Real large workloads and same-device benchmark evidence remain separate from logical resource estimates.

## 中文说明

本文件是稀疏直接求解架构研究与后续设计，不代表已实现通用稀疏分解，也不批准引入第三方依赖。

借鉴 faer 的符号分析、数值分解、预报价工作区和重复求解分层；借鉴 SciRS2/OxiBLAS 的格式、线性算子与算法分类，但不把预条件器误当精确直接分解，也不直接照搬跨列扫描、三角选择和动态分解存储；借鉴 SuiteSparse/CHOLMOD/KLU 的置换、填充、状态码和主元生命周期。CHOLMOD 的布尔成功不等于全部正定因子成功，非对称输入模式还可能改变所分解的问题，必须额外检查数值状态和原问题的严格对称性。

研发顺序为：**规范 CSC → 可复用符号计划 → 有界数值 LLᵀ → 多 RHS 求解 → 填充优化 → 通用 MNA 所需的带主元稀疏 LU/LDLᵀ**。每阶段独立验证结构、内存、工作量、取消、数值稳定性、真实残差和异常拒绝。以精确的结构数组和显式置换作为权威，哈希仅为证据；不因 nnz 相同就允许复用。复杂物理网络需另建支持数值零的持久结构槽，不能直接把只存非零值的 CSC 变量当拓扑。

不增加器件特化求解器；正定矩阵只是通用内核第一步。实际千万级计算、同机同精度性能以及工业用途仍需要独立实测。
