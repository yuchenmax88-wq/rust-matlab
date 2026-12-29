# Native equation-centric implicit refinement (T2b)

[English](#scope) · [简体中文](#中文说明) · [T2a shared residual foundation](NV-NATIVE-RESIDUAL-FOUNDATION.md)

> Historical fixed-grid T2b evidence. The current shared implementation also supports prescribed nonuniform steps; see [T2c1](NV-NATIVE-NONUNIFORM-BDF2.md) for the additional interval seal and revised proof/work tariffs.

## Scope

T2b extends the experimental native Rust host (default feature
runtime-scalable-value-experimental) from Initial and fixed-step
backward Euler (BE) to authenticated **fixed-step BDF2**, and addresses
representable sparse equation refinement. It does not add a parser, a
desktop or CLI interface, an alternate solver or a general DAE engine.
The supported source remains positive finite R/C/L and constant
independent V/I, with actual immutable native topology, parameter,
initial-value and state owners. See the [T1 source model](NV-NATIVE-RLC-TRANSIENT.md)
for the canonical topology and unknown order.

## Actual host API

The types are in ruat::resource_context_v1::ledger_v1. The existing
JobBudgetV1::bind_native_rlc_source(nodes, records, parameters, initials,
cancel) and initialize_native_rlc(&source, policy, cancel) remain the
source and initialization operations. New common entrypoints are:

* prepare_native_rlc_step(&source, method, h, history, cancel) returns
  NativeRlcStepPlanV1.
* step_native_rlc(&plan, history, policy, cancel) returns
  (NativeRlcStateV1, NativeRlcSolveReceiptV1).

NativeRlcMethodV1 is BackwardEuler or Bdf2. NativeRlcHistoryV1 contains
previous: &NativeRlcStateV1 and older: Option<&NativeRlcStateV1>.
The convenience prepare_native_rlc_be / step_native_rlc_be call the same
core with one previous state (NativeRlcBePlanV1 is a type alias, not a
second plan implementation).

Example from a bound source, caller-supplied GmresPolicyV1 and positive h:

    let (x0, _) = job.initialize_native_rlc(&src, p, &cancel)?;
    let h0 = NativeRlcHistoryV1 { previous: &x0, older: None };
    let be = job.prepare_native_rlc_step(&src, NativeRlcMethodV1::BackwardEuler, h, h0, &cancel)?;
    let (x1, _) = job.step_native_rlc(&be, h0, p, &cancel)?;
    let h1 = NativeRlcHistoryV1 { previous: &x1, older: Some(&x0) };
    let bdf = job.prepare_native_rlc_step(&src, NativeRlcMethodV1::Bdf2, h, h1, &cancel)?;
    let (x2, receipt) = job.step_native_rlc(&bdf, h1, p, &cancel)?;
    let h2 = NativeRlcHistoryV1 { previous: &x2, older: Some(&x1) };
    let (x3, _) = job.step_native_rlc(&bdf, h2, p, &cancel)?;

The source and all history objects must be genuinely bound to the
context/job. BE rejects an extra older state. BDF2 requires two accepted
adjacent states from the same source and the actual predecessor owner
identity (not merely equal values or a matching step index). The previous
state must not be Initial; BDF2 also requires the represented h bits to
match the previous accepted interval exactly. No fabricated history,
automatic starter, variable-step ratio or hidden method fallback.
The reusable plan retains the original canonical CSC, row scale and
normalized CSC, and explicit discretization bits; its owner identities
are recorded with the accepted state, which records its predecessor.

The equal-step BDF2 derivative is (3*x_new - 4*x_previous + x_older)/(2*h)
as a mathematical identity; actual finite represented coefficients and
history arithmetic use the shared ImplicitDiscretization/ResidualEvaluation
and common physical stamps. The coefficient preparation is paid (BE
8 work credits, BDF2 16). Initialization has no invented interval energy.
For BE the actual energy audit includes BE damping; BDF2 has a distinct
NativeRlcBdf2EnergyV1 receipt, including signed discrete defect and its
G-energy change/dissipation identity. The signed defect need not be
positive. It is not permitted to apply the BE energy law to BDF2.

## One residual kernel; two bounded candidate improvements

The native RHS, authored residual probe, original-row audit, and device
constitutive/power/energy audit reuse the same borrowed interval and
physical residual/Jacobian kernel. The primary solver is the existing
resource-aware restarted CSC GMRES. T2b adds no new GMRES variant or
device-specific alternate solve.

**A — authored residual correction (AuthoredResidualCorrectionV1).**
After the actual normalized solution and the existing exact-prior
policy, but before the singleton projection, evaluate outward-bounded
residual witnesses for the
represented original equations and local physical equations on the same
candidate. Form a finite represented correction RHS using the existing
row-scale owner, with explicit all-zero, erasure and overflow statuses.
If needed, available and within the remaining iteration allowance, use
the same GMRES body once for the correction, with zero correction absolute
tolerance and the same relative policy. Retain the original candidate
until a representable proposal has a strictly smaller upper merit bound
than the preceding lower bound AND passes the unchanged original
normalized residual tolerance. A failed/non-improving proposal is not
published. NativeRlcEquationCorrectionReceiptV1 records the status,
current/proposed/retained probes, actual work, counts, capacity/scale
identity and normalized residuals.

**B — deterministic sparse row proposal
(DeterministicCertifiedRowProposalV1).** The generic CSC selection scans
represented coefficient slots and the authored residual witnesses. For
a violating row whose witness has a proved nonzero sign, each nonzero
coefficient may propose a finite represented coordinate update; interval
prediction must prove strict row improvement. Select the lowest certified
residual bound with deterministic traversal/ties. Merge identical targets
by exact bits; discard conflicting targets instead of arbitrarily taking
one. Do not snap near-zero values. At most four sweeps are attempted.
A changed proposal is independently reevaluated with the shared authored
residual probe and full actual normalized residual; the same strict
improvement and unchanged tolerance gate decides adoption. The existing exact-singleton projection then runs on the selected
candidate, which must still pass the mandatory original componentwise row,
KCL, storage constitutive, power and method-specific energy audits.
NativeRlcRowProjectionReceiptV1 reports sweeps, actual adopted columns,
conflicts/unrepresentable/unchanged slots, work and capacities. This is
a reusable sparse represented-coordinate policy inside the checked native
RLC step, not an unrestricted general iterative solver exposed to all
linear systems. Initialization and ordinary DC/GMRES do not silently
gain A/B policies.

## Resource and failure boundary

Original and normalized matrices and histories are borrowed real
owners; no hidden dense/new numeric duplicate solver. For n unknowns
and underlying GMRES workspace B elements, the retained step workspace
is max(B,6*n)+2*n F64 elements. Two actual n-word U64 selection roles and
four temporary probe roles are admitted separately and released in
their true lifetimes. Probe lengths are [n,n,p,p] for n unknowns and
p physical nodes, with actual Stamp/F64 capacity accounting. The checked
context and job resource limits, ownership, allocator capacity, work
prepayment and cancellation are retained across all stages; no fixed
small educational node/device cap is introduced. This does not mean
arbitrary hardware, well-conditioning or convergence. Logical admission
and actual allocator capacity are distinct from measured process RSS.

No correction/projection may publish a state merely because its linear
residual improved. Failure/cancellation is transactional: genuine
accepted history and plan remain immutable and no partial accepted state
or fabricated receipt is emitted. Solver breakdown, inconsistent/rank
unproved circuits, representation, original/local/energy audit and
resource refusals remain explicit. Only the existing sufficient passive
rank proof domain is admitted.

## Reproducible public checks

Run from repository root with the locked offline native toolchain:

    cargo test --release --locked --offline --test native_rlc_public_smoke
    cargo test --release --locked --offline --lib native_residual_evaluation_public

The public actual BDF2 regression
public_fixed_bdf2_rc_authenticated_history_signed_defect first constructs
a BE state, then reuses a BDF2 plan on two adjacent intervals. Its
synthetic RC second state is 4/5 V and branch current 1/5 A; the capacitor
signed discrete defect is -7/200 J (not BE damping). The third state
is 47/50 V. Predecessor and plan owner identities and released
pending bytes are checked. The public
`public_grounded_rc_twenty_step_shared_implicit_row_projection` test rolls
a grounded R=2 Ω, C=0.5 F, I=0.75 A circuit through BE startup, fixed BDF2,
a BE restart and the next BDF2 step. It compares all 20 states with an
independent scalar recurrence, verifies genuine plan/state reuse and
requires at least one accepted row sweep with unchanged strict storage
and original row guards. The other public tests retain RC/RL/LC and
the exact-prior equilibrium; no protected holdout inputs are published.

## Evidence and qualification status

**Verified Linux x86-64 optimized and full-quality evidence (2026-12-29):**

- Independent native physical replay: 94 accepted states (60 small, 9 band,
  21 rolling RC, 4 near-equilibrium). The 78 actual implicit-step decisions
  and 99 released A probes, including three private clamp controls, match
  independent binary64 and raw-history witnesses. Fifteen private generic
  selectors and six adopted public row-proposal sweeps pass the deterministic
  prediction, actual normalized gate and final physical checks.
- Actual resource tests: five A and five B groups passed, including 740
  historical BE/BDF2 cuts, 216 current-probe cuts, 566 reached correction
  cuts and 12 large-tail cuts; B adds 128 generic selector cuts, six large-tail
  cuts and 430 reached public-trajectory cuts with genuine retries. The
  129-capacitor, 258-unknown equilibrium exercises the real expanded
  workspace, not a statement of maximum scale or throughput.
- Independent previous BE physical replay (68 states), shared residual seam,
  generic projection/prior controls, DC compilation/solve receipts and
  parsed external-reference outputs are unchanged in their tested math.
- Final product gates: default 1,155 passed / 0 failed / 25 ignored;
  broader LU-condition, Linux-resource-observation and optional Pulp
  union 1,189 / 0 / 25. Strict Clippy, public 20-step RC regression and
  49 acceptance checks pass. Actual offline WASM/Node: nine axis and four
  reshape bitwise variables, 17 FFT vectors / 8,074 components, seven FFT
  refusals, zero network calls. These are not browser GUI or MATLAB tests.
- This source milestone is locally verified on Linux. Remote standard and
  opt-in CI, including the Windows build, must be checked against the new
  commit; the parent commit's green CI is not evidence for this candidate.
  No new distribution release or formal product rename is implied.

No MATLAB/Simulink or general DAE equivalence, unbiased transient
performance, arbitrary nonlinear/controlled/switching topology,
time-varying sources, event handling, adaptive integration or GUI
parity is claimed.

## 中文说明

T2b 在 T2a 共享方程底层上增加真实固定步长 BDF2 及可表示稀疏方程
改进。仍为默认 runtime-scalable-value-experimental 特性下实验性
Rust 宿主，不新增解释器、CLI、桌面功能、第二套求解器或通用 DAE。
支持正值有限 R/C/L 与恒定独立 V/I，拓扑、参数、初值及接受状态均
为真实不可变所有者；节点及未知量顺序沿用 T1。

公开接口统一为 bind_native_rlc_source、initialize_native_rlc、
prepare_native_rlc_step、step_native_rlc。NativeRlcMethodV1 可明确选择
BackwardEuler 或 Bdf2；NativeRlcHistoryV1 借用 previous 和可选 older。
BE 不允许第二个历史；BDF2 必须有同源真实相邻已接受状态，前驱所有者
身份匹配，前一状态非 Initial，且本步长与前一接受区间二进制位完全一致。
先明确执行 BE 启动再执行 BDF2，可滚动复用计划；不自动虚构历史、
变步长比率或回退方法。上方代码为宿主 API 使用次序。
保留原始规范 CSC、行尺度、归一化矩阵及离散系数和所有者身份。
BE/BDF2 的代表性系数准备分别预付 8/16 工作额度，采用同一物理
印章、RHS、残差和雅可比实现。初始化不伪造能量；BDF2 独立记录
有符号离散缺陷及 G 能量变化/耗散，不把可能为负的缺陷当作 BE 阻尼。

**A（方程源残差修正）：** 在真实归一化解及既有精确前态证明之后、
单未知量投影之前，对原始代表性方程与局部物理方程构造外向残差区间，借用同一
行尺度所有者生成修正 RHS。全零、擦除、溢出明确记录。若需要且
仍有迭代额度，只调用既有 GMRES 一次求修正，修正绝对容差为零，
相对策略不变。仅当可表示候选的误差上界严格低于当前误差下界，
且真实完整归一化残差符合原容差，才接受候选；否则保持原候选。
回执包含当前、建议、保留区间、实际工作/容量和收敛信息。

**B（确定性认证行建议）：** 扫描通用 CSC 非零系数槽及源残差区间；
对违反原方程且残差符号已证明的行，用可表示单坐标建议预测其区间
改进并确定性择优。同一列的完全相同目标合并，目标冲突弃用，
不把近零数值吸附为零。最多四轮，每轮完整重检源残差及真实归一化
残差，并按严格改进和原容差决定接受。随后执行既有精确单未知量投影，
最后候选仍必须通过原始分量
残差、KCL、储能构成方程、功率及对应方法能量审计才提交。A/B 是
当前原生 RLC 步进使用的共享稀疏代表性改进政策，并非任意线性系统
自动启用的通用求解器。初始化及普通 DC/GMRES 不悄悄套用新政策。

资源真实计量：历史、矩阵和行尺度借用真实所有者；n 未知量的原
GMRES 工作区 B 扩展为 max(B,6*n)+2*n 个 F64，行建议另有两个
n 字 U64 暂存角色，残差探针有 [n,n,p,p] 四个暂存角色（p 为节点数，
按真实 Stamp/F64 分配容量）。不同阶段独立准入并真实释放，使用既有
资源上下文、工作预付和取消机制，不设固定小型教学节点上限，也不承诺
无限硬件能力或必然收敛。逻辑资源与实际分配容量不等于进程 RSS。
发生拒绝或取消不修改已接受状态、计划或伪造部分成功。

公开复跑命令见上。真实合成 RC 用 BE 启动，复用 BDF2 计划，其第二个
接受状态为 4/5 V、支路电流 1/5 A、电容离散缺陷 -7/200 J，下一步
47/50 V，校验实际前驱与计划所有者及无待提交字节。新的公开回归
以 R=2 Ω、C=0.5 F、I=0.75 A 接地 RC 为例，BE 启动、固定 BDF2、
BE 重启后再 BDF2；20 步均与独立标量递推比较，校验真实计划/历史复用、
严格原始与储能残差，以及至少一次真实行建议采纳。

**2026-12-29 Linux x86-64 优化版与完整质量验收：**

- 独立原生物理对拍共 94 个已接受状态（小型 60、带状 9、长期 RC 21、
  近均衡 4），78 次实际隐式步进决策、99 次实际释放后的 A 探针（含三个
  独立截取控制）与原始历史及数值模型一致；15 个私有通用选择器控制和
  六次真实轨迹中的 B 行建议采纳均满足确定性预测、归一化及最终物理门槛。
- A、B 各五组实际资源验收通过。A 覆盖 740 个 BE/BDF2 历史切点、216 个
  当前探针切点、566 个实际修正切点和 12 个跨块尾部切点；B 覆盖 128 个
  通用选择器切点、6 个大规模尾部切点和 430 个实际轨迹到达的切点，验证
  真实取消/回滚/重试。129 个电容、258 个未知量的均衡例验证扩展工作区
  与实际计量，不代表最大规模或吞吐性能。
- 原有 BE 的 68 条独立物理状态、共享残差接缝、通用投影/前态证明、直流
  编译求解回执和解析路径外部参考在实测范围内保持数学正确。
- 完整质量：默认 1,155/0/25；扩展 LU 条件估计、Linux 资源观测与可选
  Pulp 联合集 1,189/0/25（通过/失败/忽略）。严格 Clippy、公开 20 步 RC
  回归及 49 项验收通过。实际离线 WASM/Node：9 个轴变量、4 个 reshape
  变量逐位匹配，17 个 FFT 向量、8,074 个分量逐位匹配、7 项 FFT 拒绝、
  零网络访问；不是浏览器 GUI 或 MATLAB 测试。
- 本源码里程碑已完成上述 Linux 本地验证；新提交的远端标准/扩展 CI
  （含 Windows）仍需复核，不以父提交的 CI 代替本版。不发布新的正式
  分发包、不提前更名。

不宣称 MATLAB/Simulink 全面等价、通用 DAE/非线性/开关/变源/事件/
自适应积分、性能或 GUI 等价。
