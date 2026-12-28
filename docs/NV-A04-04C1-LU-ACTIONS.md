# NV-A04-04c1 — Reusable normalized LU inverse and transpose actions

[中文说明](#中文说明)

A private opt-in prerequisite for a future general ordinary one-norm condition estimator. It reuses the existing native LU factor, packed suffix-pivot history and an exclusively borrowed scratch column. It is **not** a new exposed solver or a public LU condition estimate. The existing public Cholesky-based estimator remains unchanged; no new dependency, automatic fallback, scale limit expansion or downloadable RC change.

## Actual suffix-pivot history matters

Our existing row-major LU stores historical elimination multipliers, since each pivot swaps the active suffix rather than retroactively permuting previously stored lower multipliers. If M is the normalized source and U = T M, then T is the ordered product of each row swap S and elimination E. The direct normalized inverse uses the same old forward history and upper back substitution. The transpose inverse uses Uᵀ ascending triangular substitution followed by the **reverse history**, with each Eᵀ operation in ascending historical row order before the corresponding S swap. Treating the old packed storage as a conventional single permuted L produces incorrect transpose results.

The old physical multi-RHS solve still normalizes every RHS, completes every forward RHS and only then starts any back substitution. Both old traversal bodies have a single shared arithmetic implementation. The new inverse and old physical solve provide their own validated scratch/index operands to the shared body; the exact old source locations and original operation ordering remain stable. The new transpose direction has explicit typed events, its own error prefix, and no unwarranted conventional-PLU interpretation. Forward and transpose action select direction explicitly; no additional normalization by the physical source scale, allocation, source scan or result adoption. Incomplete scratch on failure is discarded by the caller.

Metadata-only pricing validates the immutable packed factor and exact n² shape. Execute checks entry cancellation, metadata, column length and checked work cap, then admits and visits every finite scratch word in chunks of 256 before mutation. A valid direction has q=n(n−1)/2 ordered historical terms, q triangular dot terms and n triangular rows/pivots. The explicit conservative logical work quote is H=32q+102n+ceil(n/256)+1027, equal in value for the two explicitly tagged directions. Each real hook reports actual prefix, finite scan, outer boundary polls and directional body counts; it does not claim wall-clock or RSS performance.

## Actual independent evidence

Frozen old input baseline work: 40 factor attempts and 120 exact one-short controls, including the real n260/n261 admitted factor boundary and adjacent n262 refusal. 67 raw files and 239 original markers matched before/after the extraction, including old physical whole-owner hidden nonfinite, multi-RHS ordering and 31 cancellation prefixes. The exact singular public matrix [[1,2,3],[4,5,6],[7,8,9]] has independent null vector [1,−2,1] and a nonzero rank-two minor; the existing LU near-pivot refusal remains, not a fabricated finite condition estimate. This is a direct validation lesson from the pinned [SciRS2 architecture reference](REFERENCE-SCIRS2-v0.6.7.md), not an external upstream test claim.

On the final core source, 102 actual normalized actions were independently checked (74 success, 28 legitimate refusals), 510 admission/precedence controls and 859 actual cancellation cut points. Every scratch result and partial scratch digest, direction-specific numerical prefixes and recovery were independently verified. The public and retained references are separated; 963 sorted post-action markers and the entire old record set match the independently frozen evidence. Four separate resource tests confirmed no implicit physical source scan, numerical allocation or old lifecycle receipt, original shared owner and retry behavior, and real second-chunk inputs. The pivot-rich independent rational fixture has A⁻¹b=[11,−12,−14,121]/83 and A⁻ᵀb=[58,32,63,−69]/83; the ordinary implementation is scored against separately rounded normalized arithmetic, not falsely exact physical results.

Reproduce the public synthetic table and tests:

```sh
python -I -B validation/runtime-normalized-lu-v1-prepare-table.py validation > normalized-lu-reference.inc.rs
cmp normalized-lu-reference.inc.rs src/runtime_foundation/views_runtime/host/factor_v1/normalized_lu_public_table.inc.rs
cargo test --locked --offline --release --features runtime-condition-experimental --lib normalized_lu_
cargo test --locked --offline --release --features runtime-condition-experimental --lib public_lu_normalized
```

Final Linux candidate: strict all-target Clippy passed; full condition-feature suite 865 passed, 0 failed, 2 ignored; optimized normalized actions 2/2 and resource 4/4 passed. The default quality gate passed (733 tests, 49/49 acceptance, actual WASM/Node checks, zero network); all 16 incumbent optimized artifacts are byte-identical (14 frozen hashes and 2 direct byte comparisons), including the old condition estimator. Prior runtime, CSC, array, LU, QR, Cholesky and dispatcher feature suites passed 810/827/838/842/844/846/851 tests respectively, each with zero failures and two ignored. The old runtime raw replay, maximum input and retained host controls matched; the condition-feature-on dispatcher reproduced all 277 frozen records, and all seven old example outputs plus independent public oracles passed. The published C1 commit [fdbd84e](https://github.com/yuchenmax88-wq/rust-matlab/commit/fdbd84e1f3b739b3ce3189e8b0a43ea1a0fc4805) subsequently passed all 24 Linux/Windows GitHub CI jobs (Linux 865, Windows 864 full ordinary condition-feature tests, plus 11 optimized tests on each, zero failures). No formal release or MATLAB performance claim.

## 中文说明

A04-04c1 是后续通用 LU 条件数估计的私有基础层，不新增公开求解器或 LU 条件数接口，不改变已有 SPD 估计或 RC。复用既有 LU 因子、后缀主元历史及调用者的一列工作向量。旧 LU 每次主元只交换活动后缀，所以历史下三角参数不能当成普通的单一置换 L。逆作用复用旧的前向消元和回代；转置逆按 Uᵀ 正向三角求解，再倒序重放 Eᵀ 的历史项（内部按原行升序）并在相应消元之后交换。方向显式选择，不自动切换、不重新算转置矩阵分解。

旧多右端严格保留全部归一化、全部前向、全部回代的顺序，共用唯一旧算术与检查，实现复用与精确旧行为并存。新私有作用先检查预算及全部有限性，256 字分块取消，原地一列，不重新读物理数据、不重新归一化、不分配数值临时、无虚假物理结果收据。工作量 H=32q+102n+ceil(n/256)+1027（q=n(n−1)/2），两方向单独标签，报价与实际执行前缀不混淆。

实测前置 40 组旧分解、120 项预算拒绝控制、67 个原始文件和 239 条记录完全一致，包含 n260/n261 真实准入和邻界 n262 拒绝。最终核心独立验证 102 次操作（74 成功、28 正确拒绝）、510 项准入与优先级控制、859 次真实取消，按位核对部分工作向量、结果、诊断和恢复。四组资源测试另通过；旧多 RHS 和奇异矩阵明确拒绝保持不变。SciRS2 v0.6.7 公开的奇异条件数问题也是未来通用估计重要的回归线索。本阶段不是条件数认证或性能对比。

最终 Linux 候选严格 Clippy 全通过；条件功能全量 865 通过、0 失败、2 忽略，优化版数值 2/2、资源 4/4 通过。默认门禁 733 项、49/49 验收、实际 WASM/Node（零网络）均通过；16 个既有优化产物逐字节一致（14 个冻结哈希、2 个直接字节对比），包括旧条件数程序。既有各功能套件分别 810/827/838/842/844/846/851 通过，均 0 失败、2 忽略。旧原始回放、最大输入及保留 host 控制一致；新功能打开后的旧 dispatcher 277 条记录一致，七个旧样例与独立公开裁判均通过。C1 提交 [fdbd84e](https://github.com/yuchenmax88-wq/rust-matlab/commit/fdbd84e1f3b739b3ce3189e8b0a43ea1a0fc4805) 后续已通过 Linux/Windows 全部 24 项 GitHub CI（Linux 865 项、Windows 864 项全量测试，各另通过 11 项优化测试，0 失败）。不发布正式版本、不声明超越 MATLAB。
