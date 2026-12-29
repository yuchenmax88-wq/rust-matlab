# Native prescribed nonuniform BDF2 (T2c1)

[English](#scope) · [简体中文](#中文说明) · [Previous shared equation foundation](NV-NATIVE-EQUATION-REFINEMENT.md)

## Scope

This increment extends the same native linear RLC residual/Jacobian, CSC
GMRES and precommit equation-refinement path to caller-prescribed unequal
positive time steps. There is no new solver or separate circuit dialect.
The accepted native source is still positive finite R/C/L and constant
independent V/I. It does not implement adaptive stepping, event discovery,
nonlinear devices, a general DAE engine, or MATLAB-language compatibility.

### Authentic interval history and coefficients

Use the existing `prepare_native_rlc_step` and `step_native_rlc` APIs with
`NativeRlcMethodV1::Bdf2`, a positive proposed `h`, and authentic adjacent
previous and older states of the same bound source. Each accepted BDF2
plan contains `NativeRlcDiscretizationV1::previous_h_bits`, the represented
interval of the genuine previous state. Step validation checks this raw
word before CSC/RHS work; equal rounded ratios alone are insufficient to
substitute different histories. Backward Euler has no previous-interval
seal and can start/restart a history. A BDF2 plan may be reused only when
its interval seal matches the supplied authentic previous interval.

For `r = h / h_previous`, the represented coefficients are

    an = (1 + 2*r)/(1+r)
    ap = -r*r/(1+r)
    inv_h = 1/h
    a0 = inv_h*an
    y' = (an*(y_n-y_{n-1}) + ap*(y_{n-1}-y_{n-2}))/h

Exact raw equal intervals use `r=1` without division and retain the
fixed-grid audit. Unequal raw intervals admit only finite represented
`0.5 <= r <= 1.5`; this is an explicit conservative method policy, not
a hardware size limit or proof of universal BDF2 stability. Ratio rejection
precedes reciprocal calculation. Distinct coefficient diagnostics reject
overflow and erasure; no fallback or silent method downgrade occurs.

### Signed energy audit and tight storage-law proof

For unequal raw intervals, `NativeRlcIntervalEnergyV1::VariableBdf2`
reports independent source/resistor work, capacitor/inductor physical
energy change, signed discrete storage defects, balance, reciprocal
mismatch bound, maximum storage-energy defect and energy allowance. The
signed defects need not be nonnegative. It deliberately does not report
the fixed-grid G-energy or fixed-grid dissipation as a variable-grid
stability certificate. Physical residual and storage acceptance remain
strict; the method-specific discrete work is independently checked.

An exact bounded four-term raw binary64 voltage-history enclosure removes
unnecessary interval widening for capacitors, including common-mode
cancellation at both of the BDF2 history differences. It uses checked
signed integer alignment on the min-subnormal grid and finite directed
adjacent endpoints; it intersects an already successful conservative
interval only when a proof exists. Excess exponent spread, checked integer
overflow or unavailable finite endpoints preserve the original safe bound.
No tolerance is enlarged, no candidate is silently accepted, and the
shared equation probe and final audit both use this one proof.

### Resource contract

The four-term proof performs two fixed-size passes, has no heap allocation,
and uses a bounded arithmetic metadata role. Per-device logical work
charges are explicitly increased: implicit equation probes BE 384/BDF2
512; interval audit BE 320/fixed BDF2 640/variable BDF2 512. Initialization
remains 256 per device. These are logical admission/authorization units,
not predicted seconds or physical RAM. The represented coefficient
preflight is 8/16/24 for BE/fixed/unequal BDF2 respectively. Native buffer
leases, exact-capacity admission and cancellation/atomic publication remain
part of the same engine transaction. No arbitrary new problem-size ceiling
is introduced by this proof.

## Independent verification (Linux x86_64)

The native host test `tests/native_rlc_public_smoke.rs` contains a
caller-prescribed unequal RC step and an independently derived two-capacitor
network. For `C=[[2,-1],[-1,1]]`, `G=I`, `b=[1,0]`, an authentic BE step
of length 1 from zero produces node voltages `[2/5,1/5]`; a BDF2 step of
length 1/2 then produces `[78/145,33/145]`. These are analytic references,
not values copied from the solver. Reproduce the public test with:

    cargo test --locked --offline --test native_rlc_public_smoke

Detached independent synthetic cases exercise 12 schedules (117 accepted
states, 105 implicit plans, including 77 unequal BDF2 intervals), genuine
prior-bit forks, coefficient/domain refusal and the same unmodified
physical tolerance. The ordinary optimized (O3) and debug external
numerical scores agree exactly. The exact four-term proof has 49 independent
raw-bit cases (35 proofs, 14 safe refusals), including adjacent finite
endpoints, common mode, subnormal and checked-intermediate overflow.
The optimized variable-stage hook verification independently checks 109
released equation-provider observations and all 105 A/B decisions each.
Eight actual resource groups include 22 coefficient controls and genuine
cap/rollback/cancellation checks on the compound two-capacitor/inductor
network. The actual previously failing multi-storage interval now adopts
a proven coupled correction under unchanged normalized, original and
physical checks. Historical fixed-grid and BE math was also rerun (69 fixed
and 68 BE states); these are synthetic, verified subsets, not claims about
arbitrary real engineering circuits or MATLAB performance.

Full local source gates passed: default 1,157 tests / 0 failed / 25
ignored; explicit default-plus `native-gemm-pulp-experimental`,
`runtime-lu-condition-experimental` and
`runtime-linux-resource-observation-experimental` 1,191 / 0 / 25. Strict
Clippy passed for default, expanded and no-default feature scopes, and the
full offline quality command (`cargo run --locked --offline --example quality
-- --full --no-bench`) passed 49/49 acceptance checks and actual
WASM/Node axis/reshape and FFT bitwise checks with zero network calls. This
is Linux x86_64 evidence. Standard and opt-in GitHub push CI subsequently completed successfully on the T2c1 commit for Windows and Linux.

## 中文说明

T2c1 在共享原生线性 RLC 残差、雅可比、CSC GMRES 和方程修正内核上增加由调用者指定的非等步长 BDF2，不新建解释器或按电路特判。输入仍限正有限 R/C/L 和恒定独立 V/I 源；尚不支持自动步长、事件定位、非线性器件及通用 DAE。

每个 BDF2 计划保存真实前一时间步的原始 binary64 字（`previous_h_bits`），运行前必须匹配实际认证的相邻历史。同一舍入步长比不能替代不同的原始历史。相等时间步走等步长审计；不相等时仅接受有限代表比率 [0.5,1.5]，这属于本阶段保守积分器策略，不是硬件规模限制或普适稳定性证明。BE 可显式启动/重启；不发生静默降级。

不等步长能量审计独立检测源/电阻功、储能变化、带符号的离散缺陷及平衡，不冒用等步长 G 能量或非负耗散结论。共享储能定律增加四项原始电压历史的精确有界区间证明，用受检查的整数运算及相邻有限浮点端点减少共模消去的区间过估；无法证明时保留原始安全区间，绝不放宽误差阈值。

新证明没有堆分配，实际授权的每器件逻辑工作量显式调整为：方程探测 BE384/BDF2 512，区间审计 BE320/等步长 BDF2 640/非等步长 BDF2 512；初始化仍256。逻辑工量不是物理内存或计时预测。取消、资源准入及原子提交沿用同一底层事务。旧版本的工量数字是历史证据，不作为未来优化的约束。

独立 Linux x86_64 验证使用 12 组预先定义的合成电路时程，117 个接受状态、105 个隐式计划，其中 77 个非等步长 BDF2 区间；真实前一步长位级分叉、系数和域拒绝均实际检查。优化 O3 与调试构建的外部数值评分完全一致。四项精确区间证明另验收 49 个原始浮点位级控制（35 项证明、14 项安全拒绝）；优化变步长时程的 109 次方程探测及 A/B 各 105 次决策均独立核对。8 组实际资源测试包含 22 项系数控制、真实复合储能电路的容量与取消回滚。原固定步长 69 个状态及 BE 68 个状态的独立数学对照重新通过。

公开测试的双电容网络参考来自解析计算：`C=[[2,-1],[-1,1]]`、`G=I`、`b=[1,0]`；零初值 BE 步长 1 得 `[2/5,1/5]`，下一 BDF2 步长 1/2 得 `[78/145,33/145]`。运行 `cargo test --locked --offline --test native_rlc_public_smoke` 可复查。合成验证不等于任意真实电路适用性或 MATLAB 性能证据。

完整 Linux 门禁：默认 1157/0/25，显式扩展 1191/0/25，验收49/49，默认/扩展/无默认严格 Clippy 通过；真实离线 WASM/Node 位级轴向、重塑、FFT 验收通过，网络请求为零。T2c1 提交的 GitHub Windows/Linux 标准及扩展 CI 已成功。
