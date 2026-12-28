# NV-A04-SPARSE-01b — Reusable sparse LLᵀ numeric factor

[中文说明](#中文说明)

Experimental native Rust host-only ordinary finite real F64 sparse positive-definite factorization on a successfully admitted immutable [CSC symbolic plan](NV-A04-SPARSE-01A-SYMBOLIC.md). Enable `runtime-sparse-llt-experimental`, explicitly call `runtime_experimental::host::sparse_llt_v1::{factor_quote, factor}`. This capability is numerical **factorization**, not the later solve API, indefinite MNA or universal sparse solver. It never falls back to a dense factor, reanalyzes the pattern implicitly or regularizes input.

## Numerical and structural authority

The new source must exactly match the plan's original CSC column pointers and row indices, not merely shape or nonzero count. All original coefficients must be finite nonzero binary64. Paired original entries must be exactly symmetric and diagonal entries positive **before** scaling. A one-ULP original asymmetry is rejected even if normalization would collapse it. The factor stores the original source owner and plan authority, packed numerical values in the exact preallocated symbolic slots, scale and threshold bits, and separate source/factor digests. The same structural plan can be reused for different admitted numerical revisions; old factors retain their exact old source.

The left-looking LLᵀ recurrence consumes the plan's row-incidence and packed lower structure. In each permuted column all original lower source entries are normalized/scattered into that column first. Preceding columns k are visited in ascending order. Each actual suffix term accumulates a separately rounded product and sum into one O(n) dot scratch, with a second O(n) u32 slot mark; one final original−dot subtraction precedes the diagonal guard/square root or off-diagonal division. The completed updates must equal the plan's exact U. No dense matrix, explicit transpose, second factor or numerical zero pruning is created. Exact cancellation can produce a stored structural +0; ordinary underflow is distinct from a normalization erasure refusal.

The pivot guard uses the existing ordinary normalized threshold (32·EPS)·n, positive finite Schur diagonal and relative ratio. Source normalization errors in later columns are not pre-scanned at the expense of a prior column's valid earlier pivot failure. Late arithmetic, digest or cancellation failure never constructs a public partial factor.

## Resource and cancellation contract

B = S + P_plan + 8F + 12n counts full source and plan owners, packed F binary64 words, n binary64 dot and n u32 marks. On successful publication both scratch buffers are released; the immutable factor retains S + P_plan + 8F. Payload quote is B + 8192, response0. The 8192-byte **logical metadata** surcharge of this numerical stage is explicit: actual compiler layout diagnostics showed the initial conservative pending publication role 5064 bytes, and a separate prepare/publish lifecycle still required 4160. Existing symbolic/dense prices and arithmetic work groups remain unchanged; no small hidden budget or physical/RSS claim. Pending private authority is only prepared before the final Commit callback; any cancellation discards it.

The quote has a mandatory successful-path work floor and a conservative work upper bound; it does not promise all numerical values are admissible or charge upper work as if spent. A valid symbolic plan may require more numerical updates than the current work policy. The floor can refuse before source scans; if the floor fits but the upper exceeds the cap, actual metered execution may succeed or fail honestly. In both cases the original plan is unchanged. Each attempted intermediate operation is bounded and accounted for with typed progress/error coordinates.

## Actual independent numerical and scale evidence

Frozen R2 ordinary Rust production core passed independent official optimized LTO and a separate optimized non-LTO evaluation: 69 cases (27 successful numerical factors, 42 legitimate refusals), 533 canonical numerical markers and 579 raw manifests matched. All 69 genuine symbolic plan baselines and their 552 exact structure-file records reproduced between the published symbolic implementation and the numeric candidate. Ordinary RN, rational references and actual attempted-operation prefixes are distinguished; success does not certify every sparse positive-definite input.

Two genuine 100,000-order diagonal matrices and their Natural/Provided symbolic plans successfully produced 100,000 exact +1.0 normalized factor words. Each completed exactly 100,000 pivots with U=0, work 11,353,680, 50,556 polling checks, source bytes 2,400,008, plan bytes 2,800,012, peak admitted buffers 7,200,020 bytes (~6.87 MiB), payload 7,208,212, retained factor bytes 6,000,020. All raw factor words and digests matched independent references. This is actual numerical factorization of diagonal sparse systems, not dense n² computation, arbitrary filled systems, a right-hand-side solve or a global performance comparison.

Fill-heavy public controls show why symbolic validity and numerical admission are different. Center-first order of an SPD star with 512 rows has symbolic F=131,328 and U=22,369,536; its numeric work floor 275,088,364 refuses before numeric scans under the 40 million cap. Leaf-first order of the same SPD graph completes with F=1,023, U=511, work 147,488 and 636 polling checks. A 267-row center-first star has a floor below the cap and an upper bound above; actual arithmetic completes, then final hashing encounters the exact next work debit above 40 million, with scratch released and no pending result. No false fill refusal, numeric fallback or partial factor.

Independent official resource LTO also passed 4/4 covering 49 cases, 269 tiny actual cancellation prefixes/retries and 16 sampled large cancellation points, native reserve/release and exact original plan/source ownership, including pending Commit refusal.

Final Linux candidate passed strict formatting and all-target Clippy, 855 full feature tests, zero failures and two ignored. Optimized public numeric reference 1/1 and resource regression 4/4 passed. Resource and numeric public tables regenerate exactly, including an explicit LF renderer and a rustfmt-normalized resource table. All 16 incumbent optimized artifacts and the separately tracked C2 LU-condition optimized executable (17 total) remain byte-identical. Previous symbolic optimized tests 2/2 +4/4, C1/C2 optimized 2/2+4/4+3/3 and the old C2 public integration 1/1 also passed. Default quality 733 tests, 49/49 acceptance and actual WASM/Node checks passed; incumbent runtime/CSC/array/LU/QR/Cholesky/dispatcher suites passed 810/827/838/842/844/846/851 with zero failures and two ignored each. Published commit [d866264](https://github.com/yuchenmax88-wq/rust-matlab/commit/d8662644991ddc21c718618238b813773613c1f3) passed all 30 Linux/Windows CI jobs ([standard](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52288410879), [opt-in](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52288410831)); new feature Linux 855/0/2 and Windows 854/0/2, each with a further five optimized tests. No downloadable RC modification.

Next stage is reusing the same immutable factor for one or multiple right-hand sides and independently verifying residual and energy in original coordinates. No MATLAB equivalence, broad sparse numerical coverage, measured process memory or speed claim, or formal release is asserted.

## 中文说明

01b 是复用 [统一 CSC 符号计划](NV-A04-SPARSE-01A-SYMBOLIC.md#中文说明) 的普通有限实数正定稀疏 LLᵀ **数值分解**。严格比对原始结构、原始对称值及正对角后才归一化。按左看式算法遍历已知行关联与 CSC 数值槽，单一 F 数值缓冲加两段线性工作空间（n 个浮点点积和 n 个索引标记），不构造稠密矩阵、不重新分析或回退。因子保留原源数据及结构计划；同结构新系数可以产生新因子，旧因子仍绑定旧源。明确允许运算中的结构零，不把归一化消失和普通浮点下溢混为一谈。

报价 B=S+P_plan+8F+12n，成功保留 S+P_plan+8F，临时工作向量先于发布释放。01b 单独采用透明 8192 字节逻辑元数据预算；实际编译器布局诊断原发布角色5064字节、分离准备与发布后仍4160字节，所以旧4096不足，未隐藏或降低限制。仅 01b 载荷报价增加，不改变 B、数值算法、工作量和已有版本价格；不等于进程 RSS。

独立正式 LTO 和优化非 LTO 数值验收实际 69 组，27 成功、42 正确拒绝，533 条规范记录和 579 个原始文件清单完全一致。69 个真实旧符号计划和 552 个结构记录完整复用。两组真实 **10 万阶稀疏对角矩阵数值分解** 均成功，10 万个因子原始值均为 +1.0，实际 W=11,353,680、50,556 次检查点、峰值逻辑缓冲容量 7,200,020 字节（约 6.87 MiB）、载荷 7,208,212、保留 6,000,020，摘要与独立参考一致。不是任意十万阶稀疏系统或通用求解保证。

同一 512 阶正定星图不同排列：中心优先的合法符号计划 F=131,328、U=22,369,536，数值工作下界 275,088,364 超过 4,000 万，在任何数值扫描前明确拒绝；叶优先实际 F=1,023、U=511、W=147,488，成功。另一个 267 阶星图下界可准入、上界超限，实际完成数值运算后在摘要阶段精确触发工作限额，已释放临时空间且无部分结果公开。独立正式资源 4/4，49 场景、269 个小型实际取消前缀与重试、16 个大型取消点，验证源/计划所有权、分配和提交事务。

最终 Linux 候选严格格式、Clippy 全过，855 通过、0 失败、2 忽略；优化公开数值 1/1、资源4/4 通过，两个独立公开参考表可精确再生成（明确 LF 和 rustfmt 格式化）。16 个既有优化构建及 C2 LU 条件数独立优化构建共17个逐字节一致，前阶段符号优化2/2+4/4，C1/C2 优化2/2+4/4+3/3及旧 C2 公开1/1均重新通过。默认质量733项、49/49验收和实际 WASM/Node 通过，原有功能810/827/838/842/844/846/851通过、均零失败2忽略。已发布提交 d866264 的 Linux/Windows 共 30 项 CI 全绿：本功能 Linux 855/0/2、Windows 854/0/2，各另有 5 项优化测试通过。下载 RC 不变。

后续复用该因子完成多 RHS 求解并按原坐标独立核对残差和能量。此阶段不宣称 MATLAB 同等功能、性能优势、完整稀疏求解或正式发行。
