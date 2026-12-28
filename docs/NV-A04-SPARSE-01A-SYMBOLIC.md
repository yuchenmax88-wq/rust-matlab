# NV-A04-SPARSE-01a — Reusable canonical CSC symbolic plan

[中文说明](#中文说明)

Experimental Rust host-only symbolic analysis for a **full canonical square finite nonzero F64 CSC pattern**. Enable `runtime-sparse-symbolic-experimental`; explicit `runtime_experimental::host::sparse_symbolic_v1::{analyze_quote, analyze}` accepts a native CSC handle and Natural or Provided(new-to-old) permutation. This is a structural prerequisite for a future sparse LLᵀ numeric factor, **not a numeric factorization or solve**. It does not certify positive definiteness or numerical symmetry; a symmetric nonzero pattern with differing paired coefficients can be structurally accepted, but the future numeric factor must independently check original values. No automatic ordering, regularization, or external provider is selected.

## One reusable structural authority

The existing CSC storage and safe exact-reservation helper are reused. A successful immutable plan retains exact copies of the original column pointers and rows, the explicit permutation and inverse, sorted lower factor structure, and row incidence linking earlier columns to exact factor slots. It does not retain the source owner or coefficients. Rebinding in a future numeric stage must require exact original pattern equality, not merely equal nnz, matching digests, or matching filled structure.

1. Metadata-only quote reports the source and supplied permutation capacities, known phase-one requirement and mathematical fill range separately from the admitted fill policy. It cannot promise that an arbitrary matrix's mathematical fill fits that policy.
2. Actual analysis validates pointer bounds and ordering, every stored row, finite nonzero binary64 coefficients, every structural mirror and the mandatory diagonal. Legacy explicit zero is not silently canonicalized.
3. The validated permutation and inverse define new coordinates; the elimination tree is built in ascending column order. A counted reach pass discovers exact symbolic fill F before allocation of any F-sized factor arrays, with checked work/fill admission.
4. A second reach emits sorted lower-column row indices into bounded slots. Row incidence is then generated and verified; hashes use versioned explicit little-endian identity encodings. No dense adjacency matrix, unbounded global sorting or numeric coefficient copy.
5. The completed plan is immutable, prepared privately before the final Commit callback. Cancellation, work/fill limits, malformed structures and allocation/capacity errors cannot publish a partial plan.

The default native resource policy for this experimental slice bounds axis to 100,000, source and admitted symbolic fill to 300,000 nonzeros/slots, live admitted logical buffer capacity to 8 MiB, payload to 16 MiB and work to 40 million logical credits. These are explicit current safety policies, not a future architectural limit or measured steady-state RSS. The symbolic fill's mathematical upper bound can exceed 300,000. The source CSC's logical shape may be 10¹⁰ elements without allocating that dense matrix.

## Independent structure evidence and scale

Actual frozen R2 Rust kernel, official optimized LTO and separate optimized non-LTO structural validation: **91 cases**, 32 successful plans and 59 correct refusals. All 396 canonical markers and 288 raw structure-file manifests matched, including forward/inverse permutations, original patterns, filled columns, row incidence, elimination tree witnesses, exact digests and ownership release. An independent explicit clique oracle separately verified 1,717 graph/order combinations against the etree/reach mathematical construction.

Two genuine native 100,000-order diagonal CSC matrices (Natural and non-involutory Provided rotation) successfully completed symbolic analysis, each with M=F=100,000, U=0, actual 21,805,082 logical work credits and 101,462 polls. Natural peak admitted buffer capacity = 6,000,016 bytes (~5.72 MiB); provided exact permutation owner adds 400,000 bytes. Full structural hashes and independently generated arrays matched. This is a real structural analysis result, not an O(n³) dense operation or a claim of general 100,000-order numerical solves. Fill-heavy star controls distinguish mathematical fill from fill admission, and exact earlier work exhaustion from a fill-cap rejection.

Independent official optimized resource tests passed 4/4, covering 35 small/fill controls and two real large fixtures, 240 actual tiny cancellation prefixes and successful retries, exact star fill/work limits, full retained owner capacities, exact reserves, maximum live logical capacity and pending Commit cancellation. The optional diagnostic representations are explicit: a dynamic fill increment reports requested delta 1 in structural entries; a missing diagonal is identified by its original column with no fabricated stored row. Preliminary and official numeric/structural outputs matched. Final public Linux candidate passed strict formatting/Clippy, 850 tests, zero failures, two ignored; optimized structural 2/2 (including genuine old-wire signed zeros) and resource 4/4 passed. All 16 prior optimized artifacts are byte-identical, as is the prior separate C2 public LU-condition artifact (17 in total); previous C1/C2 optimized tests (2/4/3) passed again. Default quality 733 tests, 49/49 acceptance and actual WASM/Node checks passed; incumbent runtime/CSC/array/LU/QR/Cholesky/dispatcher suites passed 810/827/838/842/844/846/851 tests respectively with zero failures and two ignored. Both independent public tables regenerate byte-for-byte, including simulated CRLF scripts. After a Python stdout LF portability correction (no Rust change), the published [checkpoint 8d09d8b](https://github.com/yuchenmax88-wq/rust-matlab/commit/8d09d8b10a95339740c82f265793bf6aeb5af588) passed all 28 Linux/Windows jobs; Linux 850 full +6 optimized, Windows 849 full +6 optimized, zero failures. The downloadable RC is unchanged.

See [external sparse architecture references](REFERENCE-SPARSE-DIRECT.md) for faer, SciRS2/OxiBLAS and SuiteSparse lessons. Next stages are numerical sparse LLᵀ and reusable multiple-RHS solve. Indefinite MNA networks require a later separately supported pivoted sparse LU/LDLᵀ path. No MATLAB or other provider speed comparison, general sparse factorization, full system simulation or formal release is claimed.

## 中文说明

NV-A04-SPARSE-01a 是**稀疏直接求解的统一符号分析基础**，以现有 Rust CSC 为入口，显式自然或给定置换，不增加第三方依赖，也不执行数值分解和求解。符号分析保留原始完整结构、置换及其反向映射、排序后的下三角填充结构和行关联索引；成功计划不保留原始系数或源所有者。后续数值重绑定必须比较确切结构而非只比较哈希或非零总数。

先严格校验指针、列内行序、有限非零数据、镜像结构和必需对角；再通过消元树和两次 reach 确定并写入精确填充。填充与资源额度不足可提前拒绝，不会先分配巨大矩阵。符号合法不等于数值正定，不能把正定路径当通用 MNA。当前实验资源上限为轴 10 万、源与准入填充各 30 万、逻辑缓冲容量 8 MiB/载荷 16 MiB/工作额度 4,000 万；稀疏逻辑形状允许百亿元素，不意味着分配百亿稠密元素。这些是当前明确可验证的资源策略，不是无限算力或真实内存完整保证。

R2 正式 LTO 及独立优化非 LTO 的结构验证实际 91 组，32 个成功、59 个正确拒绝；396 条规范记录、288 个原始结构文件清单一致，独立显式图裁判另核对 1,717 个结构和置换组合。**两组真实 10 万阶稀疏对角矩阵**均完成符号分析，M=F=10 万、U=0，实际工作额度 21,805,082、101,462 次检查点，自然排列逻辑峰值 6,000,016 字节（约 5.72 MiB），给定排列增加 400,000 字节。不是 10 万阶数值分解或任意稀疏系统求解能力。

独立正式优化资源 4/4 通过：35 个小型/填充控制及两组实际大规模输入、240 个实际小规模取消前缀及重试、星形填充/工作量边界、原所有者能力、精确分配及峰值、Commit 取消。动态填充拒绝明确报告增量 1（结构槽），缺对角报告原列而不伪造不存在的行。正式与预验收结构结果一致。最终 Linux 公开候选严格格式/Clippy 全过，850 通过、0 失败、2 忽略，公开优化结构 2/2（含真实旧格式正负零）、资源 4/4 通过。16 个旧优化构建及前阶段 C2 独立 LU 条件数优化构建共 17 个逐字节一致，C1/C2 旧优化测试 2/4/3 重新通过；默认质量 733 项、49/49 验收和实际 WASM/Node 通过，既有功能套件 810/827/838/842/844/846/851 通过，均零失败、2 忽略。两个独立公开表可逐字节再生成（模拟 CRLF 亦一致）。Python 生成器换行可移植修复（无 Rust 改动）后的 [8d09d8b](https://github.com/yuchenmax88-wq/rust-matlab/commit/8d09d8b10a95339740c82f265793bf6aeb5af588) 已通过全部28项 Linux/Windows CI（Linux850全量+6优化、Windows849全量+6优化、0失败），下载 RC 不变。

下一阶段统一数值 LLᵀ、可复用多 RHS，后续才是带主元不定 MNA 求解。参考 [外部架构](REFERENCE-SPARSE-DIRECT.md#中文说明)，保留单一自研 Rust 通用内核，不以新增特化算法凑数量。
