# Authenticated native MNA physical-law diagnostic (N1d0)

[English](#contract) · [简体中文](#中文说明) · [Unified MNA evaluation](NV-NATIVE-MNA-MODE-EVALUATION.md)

## Contract

JobBudgetV1::audit_native_mna_physical_v1 accepts an actual authenticated
NativeMnaEvaluationV1, not a free-standing receipt, matrix or raw history
override. Initial, Backward Euler and BDF2 evaluations use the original
authored R/V/I/C/L records, actual iterate/history pins and sealed
discretization words. Static and unsupported VCCS/diode devices are explicitly
refused before scratch allocation. This is a diagnostic: raw authenticated
history is not accepted-state lineage, the result is not a physical time step,
and it does not imply nonlinear convergence or general DAE consistency.

The same physical device visitor, measured KCL, power and storage/energy
arithmetic now serve the legacy original-coordinate RLC audit and the
packed MNA evaluator. The old path still stamps its independent actual
original CSC equation and RHS, performs its original row audit, and keeps
its existing resource and failure ordering. The packed path does not
fabricate an original Ax−b from a residual/Jacobian; it measures real
terminal differences, prescribed source and storage laws, and measured
node KCL, with a separate typed physical receipt. An ideal source's
voltage law uses an outward interval and the strict local 64EPS rule,
with no absolute floor. Source power is signed (delivered −v*i), including
a source that absorbs power.

Initial checks prescribed capacitor voltage and inductor current, reports
endpoint powers and stored energy, not interval work. BE measures endpoint
work, stored-energy change and damping. BDF2 uses the actual represented
discretization and raw history step words, including signed discrete
defect and equal-grid G-energy identity; unequal-grid does not claim the
equal-grid G identity. Strict interval and reciprocal mismatch guards
are retained. The existing step ratio domain [0.5,1.5] is unchanged.

## Resources

Authentic source scan precedes real scratch admission; two temporary roles
(MnaStamp[p] and F64[p], p=nodes) are allocated and released, no output
owner or additional numerical evaluation. The scan and audit share one
WorkPrepay meter. On success the charged work is (16+T)d+3p+1, actions
2d+2ceil(p/256)+p+1, with d=authored device count and T=256/320/640/512
for Initial/BE/equal-grid BDF2/unequal-grid BDF2. Actual whole-action
refill rules apply. These are ledger work credits, not CPU time.
Resource failures preserve actual partial phase/work, discard scratch
and never issue a successful receipt. The generic 8192-byte metadata
cap is unchanged.

## Independent and public verification

Independent preregistered V covers 34 actual cases: 18 physical passes,
13 physical refusals, three authentic evaluator precondition refusals.
The independent Fraction/interval references check signed power,
capacitor/inductor storage laws, equal/unequal BDF2, arbitrary terminal
orientation and authored order, strict scale-sensitive refusal,
nonrepresentability and overflow. Debug/O3 raw numeric records match.
The legacy independent baseline six histories retained 320 identical
raw lines, including actual historical refusal, besides unchanged
legacy smoke and library controls. Eight independent resource groups
exercise ordered paid actions, true pointers, capacity, work and
cancellation; two additional real owner/pin/reservation saturation
controls check no extra owner/pin requirement and the precise one-short
reservation failure. Both debug and O3 passed.

Public verification:
```sh
cargo test --locked --offline --test native_mna_physical_public_v -- --exact public_native_mna_physical_signed_source_and_three_modes --nocapture
cargo test --locked --offline --test native_mna_physical_public_v -- --ignored --exact public_native_mna_physical_connected_100k_rc --nocapture
```

The connected synthetic RC network has 100,000 nodes, 200,000 actual
unknowns and 299,999 authored records with genuine off-diagonal Jacobian
entries. It is an analytically constructed equilibrium with raw
authenticated BDF2 history, exact source/resistor power 99,999 W,
capacitor stored energy 125,000 J, real ledger peak 59,199,864 bytes
and total paid credits 359,757,121. Debug and O3 public gates passed with identical raw scale records. This
certifies the scoped diagnostic example, not an arbitrary transient
solver, hardware-scale limit or speed relative to MATLAB.

Full Linux gates passed: default 1,183 and expanded 1,221 tests, zero failed,
27 ignored; strict fmt/Clippy (default, no-default and four-feature union),
49/49 independent numerical acceptance, actual release CLI and offline
WASM/Node (17 FFT vectors, 8,074 bitwise components, zero network).
[Standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52765684500) and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52765684470) passed.

## 中文说明

N1d0 是统一原生 MNA 物理审计诊断，不是时间步推进或已接受物理状态。
通过实际认证评价的真实源、结构、当前值及不可变历史、封存系数读取
Initial/BE/BDF2，暂支持 R/V/I/C/L；Static、VCCS、二极管明确拒绝。
原有 RLC 与新 packed MNA 共享物理端口、KCL、功率、储能及离散能量
算术，旧原始 CSC 与右端的独立行审计、资源和错误顺序不变。新路径不将
F/J 伪造成 Ax−b；理想 V 源使用真实端电压向外区间、严格局部64EPS、
不设绝对容差下限。源输出功率保留符号，吸收功率为负。

Initial 验证真实初始储能变量，只记录端点功率和储能；BE 验证端点功、
储能变化及阻尼；BDF2 记录有符号离散缺陷，原始步长词相等才使用等步 G
能量关系，不等步不冒称等步稳定性。既有步长比[0.5,1.5]、区间和严格
互反误差校验不变。历史身份认证不等于已接受的时间谱系。

先按真实记录扫描，再实际申请两个临时 KCL 角色；不产生新结果所有者，
不重新评价或求解。一次真实 WorkPrepay 连续计费，成功授权
(16+T)d+3p+1，动作2d+2ceil(p/256)+p+1，T 按初始/BE/等步和不等步
BDF2 取256/320/640/512。8192字节元数据壳不变，实际失败阶段、费用、
取消及清理保留，账本费用非 CPU 时间。

独立验证34例（18物理成功、13物理拒绝、3评价前置拒绝）、8组资源
验证调试版与O3均通过，原始数值一致。六组旧历史的320行原始收据
与原版逐字节相同。真实 owner/pin 饱和、reservation 刚好与少一槽
验证通过。公共十万节点、二十万未知量、299999真实设备连通RC环节，
源与电阻功率均为99999 W，储能125000 J，实际资源账本峰值59199864
字节，debug与O3均通过且规模原始记录一致。此为真实构造的诊断证据，不代表已完成任意电路时间
推进、MATLAB全覆盖或速度优势。

Linux 全量门禁：默认1183、扩展1221项通过，0失败、27忽略；严格格式/默认/
无默认/四特性Clippy、49/49工程验收、实际发布版CLI及离线WASM/Node
（FFT17、8074位级对照、零网络）通过。远端[标准 CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52765684500)和[扩展 CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52765684470)均通过。
