# Shared nonlinear Shockley diode physical acceptance (N2d9 direct native)

**Current extension:** N2d10 adds [truthful diode raw and live selected output](NV-NATIVE-MNA-DIODE-WIRE.md). This document preserves the historical direct-only transport boundary and actual R1/R2 numerical proof.

The canonical tag6 packed diode and existing scaled compensated Shockley
current/Jacobian now participate in the same native accepted-state physical
audit, rather than being rejected after nonlinear evaluation. Parameters are
positive finite saturation current Is (A) and thermal scale nVt (V).
The physical audit recomputes actual current at the published candidate's
represented terminal voltages through the existing scaled diode law, not
a cached residual. It checks actual terminal KCL, nonnegative dissipation
V*I and checked product erasure, overflow and sign. The existing typed
scaled-law domain errors remain explicit. No additional solver, device
variant, automatic fallback or relaxation of strict original residual,
64 EPS physical, storage or energy checks.

The native physical receipt has an optional diode contribution containing
device_count, absorbed_w and interval_work_j (None at Initial). Diode loss
is a separate category, never reported as resistor or source power. Real
BE/BDF2 work h*V*I enters the same endpoint energy balance. All existing
physical and fixed-grid energy terms are maintained. Existing public native
evaluation Static/Initial/BE/BDF2 and physical Initial/BE/BDF2 scope remains,
no new public Event or Static physical mode. Diode gain/parameter drive
remains unsupported.

**Transport boundary:** this stage deliberately keeps diode-bearing NVMNA001
and text CLI/live-series raw output unsupported. Before output, the existing
paid SourceBind returns typed WireUnsupportedKind with zero accepted/emitted
prefix. It never silently omits the new loss category. A subsequent wire
stage is needed to add a truthful diode-bearing schema and viewer/series
validation. No-diode raw and legacy routes remain unchanged.

## Rigorous compensated totals, actual rejected test and fix

The original R1 actual wide acceptance genuinely refused at physical
Balance/Power, although all local KCL and 11 direct public tests passed.
Independent Fraction reconstruction of the 100,000 repeated represented
power terms found exact residual 5.20417e-13 W, but naive reported balance
about 1.14909e-8 W and conservative bound 3.00647e-8 W versus the unchanged
strict 1.90249e-10 threshold. This is not a reason to lower the threshold.

R2 activates a distinct two-level certified category sum only after a paid
source scan actually finds a diode. First FastTwoSum recovers the signed
primary addition residual; second FastTwoSum adds it to a signed tail and
bounds only its true second-level residual outward. Actual finalization
recovers final rounding loss and reports the corrected category center.
All power, work, stored and fixed-BDF2 G-energy stamps are finalized before
read/aggregation; actual rigorous uncertainty feeds the original strict
balance gate. KCL's original stamping and the no-diode category path are
unchanged. Separate actual payments: original diode law +256, new certified
totals +64 per device only when diode present, +256 once before bounded
finalization. No extra numeric owner; role sizes are charged and cancellation
checked before actual data/aggregate work.

## Actual independent evidence

The **same unchanged** real 100k connected diode case now accepts all
200,000 unknowns, 399,999 records, actual 100,000 diode contributions and
all values independently scored. Reported source power 6693.789713574597 W,
resistor 6250 W, diode 443.7897135745961 W, balance 9.663381206337363e-13 W,
max KCL relative 3.8873124572293344e-17, with original audit limits.
Logical work 397,571,003, peak resident 57,599,864 bytes on both actual Debug
and optimized Release gates, with identical printed physical receipt; not a timing claim. The 4096 connected signed-source regression also
passes independent exact category centers for both authored record orders,
Initial/BE/equal BDF2 and real interval work. Four true current-predictor
mixed nonlinear RC and RLC equal/unequal BDF2 trajectories, six forward/
reverse/zero/reversed terminal/absorption/two-diode isolations, actual
wrong-KCL and extreme typed law/erasure/overflow tests pass. Separate public
resource tests and actual paid cancellation boundaries pass. All original
numerical fixtures and the genuine R1 wide refusal are preserved.

Reproduction: [independent Decimal120, Fraction and raw boundary fixtures](../validation/native-diode-physical/).
No gigascale/throughput/entire MATLAB parity claim.

## Final local quality gate

Default 1,265 and expanded 1,303 tests passed, zero failed (43 ignored
in each configuration; the genuine wide diode test separately executed).
Twelve public direct numerical/resource tests, two real paid cancellation
tests and the private exact represented-term proof all ran in both suites.
Strict fmt/Clippy default/no-default/expanded, Release, 49 independent
acceptance cases, WASM/Node/CLI smoke passed. All previous 168 unified-default,
25 VCVS, 51 current-controlled and 25 projected CLI scopes passed (the diode
wire-boundary refusal now occurs before output); the separate actual 30
no-diode raw/work/peak comparisons stayed byte-identical, six V and twenty R
wire refusals produced zero output. Old strict RC6/RC18 streams also remained
byte-identical. Final release SHA
d961ce661025811a2822074689eb7326acc15db2c0487f8c2946beee86558824.
The previous N2d8 Ubuntu CI also exposed an over-specified ideal-zero
fixed-G energy comparison. Its raw failing history was not retained, so
the actual term could not be reconstructed there. The narrow independent
oracle correction checks the exact measured G dissipation for genuine
single-storage zero-ideal cases from all three represented accepted states,
without relaxing raw coordinate/physical/energy guards; the complete 51
current-control local actual scopes re-passed byte-identically, and CI now
preserves the actual raw evidence. GitHub CI is a separate gate.

## 中文说明

统一原生非线性二极管纳入真实物理审核，实际状态重新计算 Shockley 电流，
KCL、功率、区间能量严格守恒；二极管耗散独立记录，不伪装为电阻。原10万节点
真实拒绝来自累计浮点舍入误差。R2使用有符号双层补偿与严谨外向误差界，原容差
不变，原算例真实通过：20万未知量、399999器件、10万二极管；源功率
6693.789713574597 W、电阻6250 W、二极管443.7897135745961 W、平衡误差
9.66338e-13 W。4096节点双向器件排列、4个真实RC/RLC非线性历史和资源取消
验证通过。目前仅完成原生 API 的真实审核；含二极管的 CLI/实时文件输出仍在
Source 阶段明确拒绝，后续需完整真实的二极管输出协议。
