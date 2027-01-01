# Native sparse CSC nonsingularity certificates (N5b1a)

[English](#english) | [简体中文](#简体中文)

## English

N5b1a adds a standalone sufficient certificate on an actual authenticated, canonical binary64 CSC. It uses the same native owner/pin and resource ledger as the numerical engine. No dense conversion, new matrix owner, artificial diagonal, alternate solver, or threshold relaxation. It does not change solver acceptance, declare a general numerical rank estimator, or prove nonlinear uniqueness or full DAE solvability.

Call `JobBudgetV1::certify_native_csc_rank_v1(&canonical_view, &cancel)` after the actual `validate_csc` ingress. The view must belong to the same live context/job and retain the exact three source pins. Every source descriptor owner ID and capacity is compared with its actual pin, and shared binding verifies backing slices. On refusal there is no fabricated rank result.

Three scientific outcomes:
- `Proven { Singleton }`: repeatedly remove a degree-one row and its actual nonzero pivot column. Determinant expansion along each such row is exact; full removal proves nonsingularity of the represented matrix.
- `Proven { WeaklyChainedDominant }`: after any singleton reductions, the residual row and column labels match. Each diagonal magnitude is at least a rigorously upward-rounded sum of off-diagonal magnitudes and every remaining row can reach a genuinely strict row along actual directed nonzero edges. This is a sufficient exact argument, not an approximate threshold.
- `SingularWitness` identifies an actual empty original column/row or reduced empty row. `Unproven` identifies an insufficient conservative criterion (including label mismatch, missing diagonal, outward overflow, inadequate dominance, or no path to a strict row). Unproven is not the same as singular.

The implementation reuses actual CSC columns as reverse adjacency, no hidden graph or dense fill. Degree, XOR, queue and active masks are allocated through the shared ledger, actual degree/XOR released before the dominance buffers are allocated. Requested peak scratch is 26N bytes; actual allocator capacities are returned, not a claim about total RSS. The ceiling 64+50N+24K is conservative; the authenticated receipt records actual completed work/actions, prepaid consumption and real barriers. A successful diagnostic is issued only after true scratch cleanup and work seal; cancellation/refusal records actual prefix without refund, no source mutation. No fixed matrix element cap is introduced.

### Independent evidence

Python Fraction Gaussian elimination over actual represented binary64 small matrices independently calculates exact rank, with separate dense-set proof classification and outward sum. 118 frozen cases: 34 proven (23 singleton, 11 WCDD), 13 actual singular witnesses, 71 explicit Unproven. These include signed extreme finite magnitudes and subnormals, active-set mismatch, a full-rank nondominant case, directed rather than undirected reachability, overflow and conservative rounding. The three explicit real 100,000-row sparse cases are an anchored symmetric chain, a directed chain with a strict terminal row and a lower bidiagonal triangular matrix. All three actual optimized 1 MiB data runs succeeded. Independent R also constructed actual 100,000-row diagonal and directed ring matrices, exercised exact work/resident limits, foreign job/context, six wrong descriptor/pin identity cases and phase/cancel/release boundaries. Inputs and source owners remain unchanged. See `validation/native-csc-rank-v/` and `validation/native-csc-rank-r/`.

Actual local full gates: 1,600 default and 1,638 expanded tests, zero failures, 64 explicitly ignored (the three new 100,000-row V tests were executed separately). Eight new focused public/private tests passed Debug/O3 and direct 1 MiB optimized stack, including five public and three private. Separate three actual 100,000-row sparse V gates passed direct optimized 1 MiB. All three strict Clippy configurations, 49 acceptance checks, existing Node/WASM incl 36 schema6 V cases and R, four byte-identical offline artifacts, 80+82+11 exact old raw receipt/fee/status groups, 24-transition schema5 and actual 49-state/24-Event schema6 long recordings, and the four actual schema6 CLI results passed. Native release ELF SHA-256 `e0c0ff9d7b8c5b0af77d8532567676e4b827e101eb5a32482ecae243b8858270`. Prior viewer [full Linux/Windows standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53081096327) succeeded; this new source has its own remote gate.

### Scope and next integration

This is a foundation for the open-conductance path. The next stage introduces a real zero-conductance diagnostic and exact mode-aware voltage-reference gauge, explicitly refusing old acceptance for any such source until the later explicit shared acceptance gate can prove the actual converged sparse Jacobian and pass the existing physical audit. No ideal open switching or accepted zero-G state is claimed here.

## 简体中文

N5b1a新增对**真实已认证的 binary64 规范CSC稀疏矩阵**的充分非奇异证书。复用原生所有权、pin和资源账本，不转稠密、不新增矩阵所有者、不补虚假对角元、不增加备用求解器，也不修改现有求解接受路径。它不是任意矩阵的完整秩估计算法，更不等于非线性全局唯一或DAE必然可解。

宿主可在真实`validate_csc`之后调用`JobBudgetV1::certify_native_csc_rank_v1(&canonical_view,&cancel)`。实际三份pin与描述符身份/容量逐一核对，再进行共用源绑定；跨上下文、跨任务和不匹配数据明确拒绝。

三种科学结论：`Proven`为充分证明成立（精确单例行行列消元，或剩余矩阵有向弱链式对角占优）；`SingularWitness`仅在真实空行/空列/消元后空行见证时给出；`Unproven`表示该充分判据不能证明，不能将它等同奇异。实际绝对值之和上界采用严格向上舍入，不隐藏容差或假电导。现有CSC直接作为反向有向边，不新增邻接矩阵。真实两阶段请求峰值26N字节，实际容量回执独立记录，不冒称进程RSS。实付工作量与各动作、屏障可核查，取消/资源失败只返回真实前缀、无伪造结论。

独立Python Fraction精确有理数验证118小规模样例：34个证明（23单例、11有向占优）、13实际奇异、71明确不可证明。十万阶真实锚定对称链、有向链和三角链三个规模用例O3/1MiB实跑通过；独立R真实十万阶对角与有向环、精确预算一少、外来上下文/任务及六项描述符身份错配、分阶段释放和取消边界均验证。不限制固定矩阵阶数，规模仍由实际资源准入控制。

本轮实际默认1,600项、扩展1,638项零失败，64项明确忽略（新增3项十万阶V用例已单独实跑）。实际8项独立公开/私有测试通过Debug/O3及直接优化版1MiB栈，三项真实十万阶V用例通过直接优化版1MiB栈。三套严格Clippy、49项独立验收、既有Node/WASM（含schema6实际36组V及R）、四个离线产物逐字节一致、80+82+11组历史真实原始输出/费用/状态、schema5真实24事件长记录与schema6真实49状态24事件长记录、四份实际schema6 CLI结果均通过。原生release ELF SHA-256 `e0c0ff9d7b8c5b0af77d8532567676e4b827e101eb5a32482ecae243b8858270`。上轮[Linux/Windows标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53081096327)全绿，本轮远端独立验证。

本轮是未来真实开路模型的底座，后续先做零电导诊断与按方程模式判断浮动参考，再对真实收敛雅可比应用本证书并经原有物理审计；当前不宣称已支持接受零电导状态或完整理想开关。
