# NV-A04-04c2 — A shared ordinary LU one-norm condition estimator

[中文说明](#中文说明)

An experimental host-only condition heuristic for an **existing successfully admitted ordinary finite real F64 dense suffix-pivot LU factor**. Enable `runtime-lu-condition-experimental` and explicitly call `runtime_experimental::host::condition_v1::lu::{condition_quote, estimate}` with `ConditionMethodV1::HagerSignBasis5AlternatingOneNorm`. The old SPD/Cholesky interface and its type-rejection behavior remain unchanged. The new entry is not an automatic algorithm selector, a fresh factorization, or a second numerical engine.

## Shared algorithm and evidence

The LU and SPD paths share one source of the source norm, probe fill, sign rewrite, witness norm, adjoint scoring and Hager/alternating decision sequence. Main and alternating probes use the normalized inverse; adjoint probes use the actual normalized transpose inverse, with the reversed historical suffix pivots described in [C1](NV-A04-04C1-LU-ACTIONS.md). The selected direction is recorded in typed events, errors, successful receipt counts and the bounded resource quote. No matrix transpose, explicit inverse, second scratch or source clone is created.

The numerical meaning is a heuristic estimate of the one-norm condition of the **rounded normalized matrix** M = RN(A/s), with positive finite factor scale s. It records the winning witness, stop reason, scaled estimate and reciprocal. The physical owner is retained as evidence; only visible source coefficients contribute to the norm. Scaled magnitudes can represent values outside the finite binary64 display range. The estimate can understate the mathematical condition substantially; it is not a certified upper bound or rank detector. Singular/near-pivot, normalization erasure, nonfinite arithmetic and range failures remain explicit refusals, not a finite condition number or pseudoinverse.

## Resource contract

For n rows and full retained physical source bytes F_A, numeric resident quote B = F_A + 8n² + 16n (packed LU, pivot words, single scratch column), P = B + 4096, R = 0. The additional 4096 bytes describe checked logical metadata roles, not physical stack or process RSS. The total logical work quote uses each actual C1 direction price separately:

W = 17n² + 188n + 4096 + 35 + (n+30)ceil(n/256) + 6H_inverse + 4H_transpose.

At most five main, four adjoint and one alternating action can occur. Admission validates caller hard caps before selecting the factor, with entry cancellation first. Failed admission does no numeric scan or allocation. Every nested hook reports actual boundary/body progress; complete direction counts are added atomically before AfterApply. Cancellation has no published result and no unfinished receipt is promoted to completed work.

## Verification

On exact R3 production source, the independent pre-adapter factor admission gate checked 39 attempts (32 admitted, 7 legitimate refusals), 117 one-short controls and 64 complete packed/pivot raw records. The exact rank-two singular matrix [[1,2,3],[4,5,6],[7,8,9]] refused before an estimator could be invoked. Independent numerical scoring checked 133 raw normalized actions, 96 estimate cap controls, 28 completed estimates, four legitimate role-specific range refusals, 2,619 actual cancellation cuts and all typed decision/error/receipt prefixes. Official optimized LTO and a separate optimized non-LTO run produced all 2,653 canonical records identically. Independent resource tests passed 4/4 including all 117 small cancellation points, legal large n260/261 second chunks, metadata-only price, source ownership, one scratch and malformed private authority refusals. The old SPD optimized executable is byte-identical with the old feature set, and its test also passed under the new union feature.

Final Linux candidate: strict format and all-target Clippy passed, 869 full feature tests passed, 0 failed, 2 ignored; public optimized integration 1/1 and resource 3/3 passed. All 16 incumbent optimized artifacts remained byte-identical (14 frozen hashes and two direct comparisons); default quality gate 733 tests, 49/49 acceptance and actual WASM/Node checks passed. Incumbent runtime/CSC/array/LU/QR/Cholesky/dispatcher suites passed 810/827/838/842/844/846/851 tests, zero failed and two ignored each. Previous normalized LU tests 2/2 and resource 4/4 also passed again under their original optimized feature. Old raw replay, maximum input, retained host and 277 dispatcher records matched. The published C2 checkpoint [ae4fa79](https://github.com/yuchenmax88-wq/rust-matlab/commit/ae4fa79e5313cf02ae5986587310a70dcfde8982) passed all 26 Linux/Windows CI jobs: Linux 869 full plus 5 optimized, Windows 868 full plus 5 optimized, zero failed. The downloadable RC is unchanged.

No general sparse conditioning, automatic equilibration, arbitrary MATLAB language compatibility, performance superiority or new formal release is claimed. The next sparse direct solver architecture is documented separately in [upstream references](REFERENCE-SPARSE-DIRECT.md).

## 中文说明

A04-04c2 是对已经合法取得的普通有限实数稠密 LU 因子提供的一范数条件数**启发式估计**。开关 `runtime-lu-condition-experimental`，显式调用 `condition_v1::lu::{condition_quote, estimate}`。原先 SPD/Cholesky 条件估计入口不变，拒绝 LU/QR；新入口也不会自动选择其他算法或重新分解。

LU 与 SPD 共用同一套范数、探针、符号、见证评分和停止决策。主探针及交替探针使用归一化逆作用，伴随探针使用真正的转置逆作用。方向、实际调用、完成计数、诊断和资源报价均有类型区分。只保留一个 n 元工作向量，不构造矩阵逆或转置矩阵，不复制原物理数据所有者。

估计针对普通 binary64 归一化舍入矩阵 M=RN(A/s)，不是原矩阵精确条件数证书。结果可能显著低估真实条件数，且缩放表示可能超出有限浮点数的显示范围。奇异或近主元、归一化丢失、非有限和运算范围异常应明确拒绝，不伪造有限条件数。资源报价 B=F_A+8n²+16n、P=B+4096、R=0；逻辑工作量按上述公式分别使用两种实际方向报价，最多 6 次逆、4 次转置逆，失败或取消不发布结果。

最终 R3 生产源码独立因子准入 39 次（32 成功、7 正确拒绝），117 项预算控制、64 个分解和主元原始记录逐字节一致。上述秩二奇异矩阵明确拒绝。数值对照覆盖 133 次归一化逆作用、96 项预算控制、28 次成功估计、4 次应拒绝的角色范围异常和 2,619 次实际取消，正式 LTO 与独立非 LTO 优化配置的 2,653 条规范证据完全一致。资源独立验收 4/4，涵盖 117 个小规模全部取消点、n260/261 实际第二分块、元数据报价、所有权、单工作向量及异常私有因子。旧 SPD 优化程序在旧功能配置下逐字节不变，新增功能打开后旧测试仍通过。

最终 Linux 候选格式与严格 Clippy 全过，功能全量 869 通过、0 失败、2 忽略；公开优化数值 1/1、资源 3/3 通过。16 个旧优化构建逐字节一致（14 个冻结哈希、2 个直接字节比较），默认质量门禁 733 项、49/49 验收及实际 WASM/Node 通过；既有功能套件依次 810/827/838/842/844/846/851 通过，均零失败、2 忽略。前一阶段 LU 归一化数值 2/2、资源 4/4 在原功能优化配置重新通过。旧原始回放、最大输入、保留 host 与 277 条 dispatcher 记录一致。C2 提交 [ae4fa79](https://github.com/yuchenmax88-wq/rust-matlab/commit/ae4fa79e5313cf02ae5986587310a70dcfde8982) 后续通过全部 26 项 Linux/Windows CI（Linux 869 项全量另 5 项优化，Windows 868 项全量另 5 项优化，0 失败），下载 RC 不变。

本阶段不声称通用稀疏条件估计、完整 MATLAB 语言兼容、性能优势或正式版发布。[后续稀疏架构外部借鉴](REFERENCE-SPARSE-DIRECT.md#中文说明)。
