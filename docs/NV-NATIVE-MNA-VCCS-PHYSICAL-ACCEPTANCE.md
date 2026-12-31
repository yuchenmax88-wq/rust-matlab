# Native VCCS physical acceptance (N2d6a)

**Current policy:** N2d6c makes the corrected projected solver the [unified native default](NV-NATIVE-MNA-UNIFIED-DEFAULT.md). The older genuine refusal below is retained as an explicit diagnostic comparator, not the new default.

The existing voltage-controlled current source (VCCS, canonical tag 3) now
participates in the same physical acceptance path as the existing
R/V/I/C/L catalog. The existing control/output terminals and shared
linear law are unchanged. The new physical audit reads the actual
immutable sensed node values, computes the same checked current and
signed output power, contributes output-only KCL, and treats it as part
of the signed net ideal supply (independent plus controlled sources).
It does not pretend that an absorbing controlled source is a resistor
or that ideal unloaded sensing draws current.

For a VCCS from output f to t, sensing plus s to minus r with gain g,
the current is g times (V_s − V_r), and absorbed power is
(V_f − V_t) times current, under the existing checked finite arithmetic.
The source-delivered convention is negative absorbed power; transient
source work likewise retains the actual sign. All KCL, storage and
energy thresholds remain unchanged.

The physical stage includes one separate actual paid controlled-sense
read action per tag 3 (16 logical work credits), counted during the
existing paid source validation. Cancellation after the actual BeforeData
hook is checked before reading those sense indices; the existing drive
cursor and same two scratch arrays/ownership model are retained. No new
solver, stamps, alternate physical audit, undocumented fallback or
second numerical pass. Existing no-VCCS behavior and tag-6 diode physical
refusal remain explicit.

## Independently verified bounded scope

Actual debug and optimized resource: eight groups passed each, including genuine direct
controlled audits across four modes, actual 257-node wide-sense
structure, exact work/one-short/real competing-resource refusals, real
controlled-read cancellation, actual driven accepted history, diode
and invalid-sense refusal. Legacy no-sense type sizes unchanged;
candidate actual physical role vector
[3552, 3664, 3138, 4192, 4160, 2714, 3128], shell8192, from x86_64
test, not process RSS.

Actual fixed driven RC and genuine undriven fixed-rail current predictor
passed. Both carriers of differential/negative/overlapping terminal and
zero-gain examples passed independently. Actual optimized direct wide-rail
scale completed all five genuine accepted equilibrium states at 100,001
nodes, 400,000 devices and 200,002 unknowns. All 1,000,010 actual values
were checked, with a true 100,001-contact control column and final cleanup.
Actual optimized CLI all-observation bounded acceptance also checked
1,000,010 scalar values / 86,249,986 bytes. The clean release repeated the
bounded range with 4 selected indices across five states (20 values).
These are equilibrium scale results, not a changing-rail convergence or
throughput claim. Mathematical reference and
actual generated observations are independent of the candidate's
implementation. The actual unequal and sign-changing rail examples
remain blocked in the pre-existing current-predictor correction step
(see below); the physical stage has been directly isolated and tested on
both.

## Open generic correction gap (not accepted as a full CLI success)

Both carriers of the valid unequal and signed-changing-rail BDF2 examples
reliably refuse the third state after two authentic accepted/emitted
states: nested exact-original GMRES defect error at Merit stage,
MeritNotStrictlyImproved. The physical audit for the proposed time step
has not been reached. In an actual public-host diagnostic, the worst
original row is the unloaded rail KCL row 1; both current and proposed
strict scaled relative defect ratios equal 1 (numerator and denominator
are identical), even though the absolute defect decreased from exponent
−106 to −158. The algorithm correctly refuses a non-strict merit descent;
this is a genuine numerical correction gap, not a VCCS energy-provenance
error.

A separate actual independent direct API diagnostic observes the true
refusal, retains the same genuine prior Initial/BE histories and then
supplies independently calculated adequate candidates: unequal rails
x=[1.125,1.875,0,0.75], and signed x=[0.25,−0.625,0,0.375].
Both actual physical/accepted-state audits pass when invoked with those
adequate candidates, with zero direction corrections. This does not
make the CLI current predictor pass, does not inject such future values
into the product CLI, and does not waive the original full mathematical
demand. The equivalent independently authored passive RC with
independent current drive completed all three states.

The original full-demand CLI verification remains in
`validation/native-vccs-physical/verify_vccs_full.py`. The explicitly
named bounded regression verifies all genuine successful cases,
the exact typed refusal and independently scored two-state prefixes, and
requires the actual two-case direct physical isolation evidence.
N2d6b closes this generic zero-row constraint defect gap under its explicit projected-defect policy, from the same actual current predictor. See [projected exact-original defect refinement](NV-NATIVE-MNA-PROJECTED-DEFECT.md). The old policy comparator genuinely refuses; this historical bounded gate remains evidence.

Actual clean local gates passed: 1,232 default and 1,270 expanded tests (zero failures, 41 explicitly ignored each), 49 acceptance checks, strict Clippy, optimized binary, offline WASM/Node and exact old strict streams. The full-demand changing-rail CLI cases remain genuinely refused; the bounded gate is not a full CLI claim. Remote CI is separate.

See [independent verification commands](../validation/native-vccs-physical/README.md)
for real scale, direct diagnostics and external CLI. This bounded scope
is not general changing-rail convergence, adaptive LTE, event, diode
physical, MATLAB parity or speed claim.

## 中文说明

现有 VCCS 受控电流源进入同一原生 MNA 物理审核、真实初始与暂态
接受路径。感测端理想无负载，仅输出端计入 KCL；受控源吸收或
提供的有符号功率/能量与独立源一起计入净供给，绝不冒充电阻或
储能。保持原精度、资源边界、同一求解器和二极管仍明确拒绝；
每只受控源真正额外计费16并在读取前检查取消。实际优化版100,001节点、400,000元件、200,002未知量，真实直连和CLI平衡工况各5个接受状态、1,000,010个数值全部独立验证，真实控制列100,001触点；全量CLI输出86,249,986字节。全量本地默认1232/扩展1270项零失败（各41项明确忽略）、49项验收、严格Clippy、离线WASM/Node及旧严格记录通过；这不是变动控制量或任意规模收敛声明。

**当前仍有一个真实求解缺口**：控制电压变化时，非等步长及有符号
BDF2 两种真实电路在当前预测求解第3状态被通用原坐标缺陷修正器
拒绝（已有2个真实接受状态），不是物理审核错误。实际诊断发现
无负载控制电压源的KCL行相对缺陷初始与修正后均为1，即使绝对
缺陷显著下降。独立解析得到的充分近似候选值，经相同真实前序
状态直接提交，真实物理审核两例均通过，但不能冒充当前预测
CLI成功。保留完整的原始验收要求和真实拒绝，不放宽容差；
后续N2d6b显式通用投影缺陷修正已真实完成两种原失败工况，旧默认诊断比较仍真实拒绝，详见[通用修正证据](NV-NATIVE-MNA-PROJECTED-DEFECT.md)。
