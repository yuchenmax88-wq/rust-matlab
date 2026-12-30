# Native MNA: exact original-coordinate defect refinement (N1c2b)

[English](#contract) · [简体中文](#中文说明) · [Shared row diagnostic](NV-EXACT-CSC-ROW-DEFECT.md)

## Contract

The correction and bounded nonlinear-controller policies accept the explicit
`NativeMnaDirectionProfileV1::ExactOriginalDefectRefinement`. This is one
profile of the same audited GMRES solver, not a second backend. Unprojected
and ExactOriginalSingleton keep their existing numerical paths. No automatic
fallback, loosened audit or new caller-supplied raw equation exists.

For an initial direction x, in actual authenticated original CSC coordinates,
form exact row quantities d=b−Ax and D=|b|+Σ|A_ij x_j|. A shared stable row-index
plan and exact dyadic row visitor produce normalized 53-bit mantissa/exponent
bounds on |d| and D; no ordinary binary64 quotient is used to compare the
ratios. Zero uses the exact zero witness. Max lower and upper ratio witnesses
retain the genuine row identities. If U≤2^-46, the selected profile skips
correction, but the existing original audit remains mandatory.

Otherwise, at most one defect direction is solved with the same GMRES, within
the original cumulative iteration limit. Recompute genuine original row
scales and normalize the nearest-even d without erasing nonzero defects.
The correction run has zero absolute tolerance. The finite represented
proposal x+eta must actually change a coordinate (not just signed zero),
strictly reduce the interval merit (U_new<L_old), and pass the original
normalized residual recheck at the saved tolerance. The plan is released
before the unchanged strict original equation audit and owner commit.
Failure is typed and no incorrect candidate is committed.

## Resources and receipts

The selected profile adds 2n F64 scratch slots and a genuine staged U64 plan
of L=2n+1+2z words, admitted only after the initial run succeeds. Other
profiles retain the original two-role reservation. The solver borrows
original CSC and RHS, sharing the exact row visitor without producing a
second 9n packed diagnostic owner. Plan work L+10n+9z and each full probe
2624n+256z; optional scale, correction, proposal, recheck and adoption use
actual shared meter actions. Work is an accounting measure, not CPU time.
The generic 8192-byte metadata shell is unchanged. The shared authenticated
context is charged once, with actual distinct guards and ledger records
accounted. Real capacity, cancellation and rollback remain mandatory.

Receipts distinguish AlreadyAdequate and Refined, retain actual plan
capacity, cumulative progress, bounds, changed coordinates, recheck and
final normalized residual bits. Nonlinear damping reuses the same genuine
completed direction. Failure preserves actual phase, partial progress
and typed causes rather than inventing successful evidence.

## Verified evidence

Independent preregistered numeric 11 cases and six independent resource
groups passed in debug and O3; actual raw numeric records identical.
Independent Python Fraction rescoring checked raw original coordinates,
exact row witnesses, defect normalization, strict merit and final audit.
The coupled q=2^-48, 2^-50, 2^-52 cases refined to [1,0] in two cumulative
iterations. Ordinary/singleton paths refused the near-zero row and the
valid one-iteration cap refused without a second iteration. BE and equal/
unequal-step BDF2 use the same authenticated equation path. Resource
groups cover true IDs/pointers, differing capacities, staged admission,
cancel/competing work, cumulative meters and nonlinear receipt reuse.

Public commands:
```sh
cargo test --locked --offline --test native_mna_exact_defect_scale_v -- --exact public_defect_refines_nearzero_coupled_dc --nocapture
cargo test --locked --offline --test native_mna_exact_defect_scale_v -- --ignored --exact public_defect_131072_connected_cycle --nocapture
```

Both tests passed in debug and O3. The connected synthetic ring contains
131,072 nodes and 393,216 true CSC nonzero entries, J=4I−neighbor adjacency.
Every actual column, residual and solution coordinate is checked against
the analytic periodic [1,0,−1,0] direction. It is already adequate with
zero exact merit and one shared GMRES iteration (not a claim of large
refinement or arbitrary convergence). Row plan 1,048,577 words, 8,388,616
actual bytes; proof 450,494,465 authorized credits, 2,101,249 actions; peak
ledger native bytes 49,283,080, identical debug/O3 records. These are
synthetic scalability and correctness evidence, not general timing or
MATLAB equivalence.

Linux full quality components verified on this source: default 1,182 and
expanded 1,220 passed, zero failed, 26 ignored. Strict fmt/Clippy default,
no-default and four-feature union, 49/49 acceptance, actual release CLI,
offline WASM/Node (FFT 17, 8,074 bitwise components, zero network), and
explicit public large-case gates passed. Remote [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52757537791) and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52757537887) passed.

## 中文说明

显式原坐标残差精化策略，共用原有 GMRES 而非第二套求解器。使用真实认证的
原始 CSC 与负残差；共享稳定行计划及 dyadic 精确行内核，逐行计算
d=b−Ax、D=|b|+Σ|A_ij x_j|，用尾数和独立指数界精确比较，不直接将比值
转为 f64。U≤2^-46 时可跳过修正，但原严格审计仍须通过。超过阈值可在原
累计迭代上限内执行一次同一 GMRES 的真实修正，重新计算原坐标缩放、
归一化缺陷右端，修正绝对容差为零。有限候选 x+eta 须确实改变数值、
严格满足 U_new<L_old，且真实归一化残差复核通过；释放行计划后仍进行
原坐标审计与提交。失败有真实类型和部分进度；无隐式回退或容差放宽。

选定路径增加2n F64 暂存，初始运行成功后才申请实际 U64 行计划
L=2n+1+2z；原路径两角色预留不变。不产生额外 9n 诊断所有者。
真实容量、所有者身份、取消、回滚与工作计费保留，8192字节元数据壳不变，
同一认证上下文只计一次，真实账本记录及锁仍计入。收据区分已足够与确实修正；
非线性阻尼复用实际已完成方向。

独立数值11例、资源6组，debug及O3全部通过，原始数值记录逐位一致。
独立 Fraction 对拍验证实际原坐标、缩放界、缺陷、候选与审计。
三组近零耦合行实际在两次累计迭代得到[1,0]，普通及单例路径严格拒绝，
一次迭代上限明确拒绝。BE/等步及不等步BDF2共享方程路径。
公开131,072节点真实连通环网有393,216非零项，逐列及逐节点验证解析解，
一次GMRES迭代、精确缺陷为零。行计划1,048,577字、实际8,388,616字节，
授权450,494,465、动作2,101,249、账本峰值49,283,080字节，两构建记录一致。

该能力只完成表示方程的方向精化，不是物理状态接受、时间推进、
能量认证或任意问题收敛保证，也不代表 MATLAB 全覆盖或速度优势。

Linux 全量分段门禁已通过：默认1182、扩展1220项，0失败、26忽略；严格
格式与默认/无默认/四特性 Clippy、49/49工程数值验收、真实发布版 CLI、
离线 WASM/Node（FFT17、8074位比对、零网络）及显式规模验收。远端标准/扩展 CI 均通过。
