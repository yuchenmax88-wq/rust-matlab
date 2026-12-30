# Authenticated native MNA piecewise-linear drive sampling (N2b)

[English](#contract) · [简体中文](#中文说明) · [Authored drive program](NV-NATIVE-MNA-DRIVE-PROGRAM.md)

## Contract

The same genuine immutable authored V/I drive table gains an explicitly
selected, standalone piecewise-linear (PWL) sampling API.
`create_native_mna_drive_pwl_context_v1` returns a context and private
context-bound permit; `quote_native_mna_drive_pwl_context_v1` quotes
the actual typed scope. `JobBudgetV1::sample_native_mna_drive_pwl_v1`
takes that genuine permit, an actual bound program, and a finite
target time. It shares the exact-knot provider's authenticated
binary lookup. Exact knot hits retain the existing raw words,
actual row pointer and original receipt, with no allocation.
Outside the authored interval is a typed refusal; no extrapolation,
hold, or fabricated nearest knot.

An interior miss uses the actual adjacent endpoints observed
by the same lookup. It charges the checked bracket before
borrowing the two actual rows. Each selected source is evaluated
directly by the existing exact dyadic interpolation primitive:
the signed products and denominator are formed exactly, then
rounded once to binary64, nearest/ties-to-even. No rounded
floating time span or alpha is used, so finite extreme times and
near-endpoint values can remain representable. Exact zero is
negative zero only if both source amplitudes are negative zero;
a nonzero result rounded to zero is a typed Erasure. No numerical
fallback or silent precision-loss substitution is allowed.

Interior output has exactly one real tracked F64 row/pin,
owned by the sampled result, with immutable original program
and bracket identity. Its capacity is charged and actually inspected.
Every scalar pays 512 credits before reading the two actual endpoint
values; a real native buffer receives one push per successful
scalar. Neither a temporary full table nor a separate rounded
weight vector is allocated. A failure reports its actual stage,
work prefix, capacity and initialized count; uncommitted row/draft
owners are released. There is no callback or fallible operation
after genuine row commitment. The dedicated scope's measured
roles are explicitly enumerated; its maximum observed x64 role
is 6,200 bytes, so the existing 8,192-byte shell remains sufficient.
The generic context shell remains unchanged; there is no arbitrary
engineering source count cap.

## Verification

Independent debug and optimized (O3) V 62 exact-rational cases, including 27 actual
interpolations, 21 original-row exact hits, 10 typed drive refusals
and 4 typed nonzero-to-zero erasures. Independent actual debug/O3 R 9
groups cover resource, cancellation, authority and genuine 100,000
source allocation, and the old comparator. Actual previous exact
provider raw V9/R11 and accepted-state Initial/BE/BDF2 R57 are
byte-identical; 176 V raw result lines also match across debug/O3. Actual public 100,000-source interpolation returns
one tracked 800,000-byte requested row, and dropping it releases
ownership. Exact endpoint retains original pointer. Logical credit
tariffs are not elapsed-time guarantees.

Public reproduction:

```sh
cargo test --locked --offline --test native_mna_drive_pwl_public_v -- --nocapture
cargo test --locked --offline --test native_mna_drive_pwl_public_v -- --ignored --exact public_drive_pwl_100k_sources --nocapture
```

This stage does not connect drives to the solver or publish
accepted-time trajectories. Next, one actual sampled row per target
must be used by the same MNA residual, nonlinear controller and
physical audit; continuous energy integration, adaptive stepping
and events are separate milestones.

Linux full default 1,190 and expanded 1,228 tests passed (zero failures,
32 explicitly ignored; this new 100,000-source diagnostic ran separately).
Expanded exact test-name inventory retains every previous 1,258 test name
and adds the two public sampling tests. Strict formatting, three strict
Clippy configurations, 49/49 independent acceptance, optimized CLI, and
offline WASM/Node passed (17 FFT vectors, 8,074 bitwise components, zero
network). The HTML and WASM are byte-identical to the preceding build.
Exact N2b [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52794466554) and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52794466475) passed.

## 中文说明

N2b 在同一真实不可变电压/电流源表上提供显式分段线性采样。
实际专用上下文许可、来源和实际数据身份都必须认证；共享原有
二分查找。精确节点返回原始数据行，零拷贝、零新数值所有者；
区间之外明确拒绝，不做外推、保持或最近点替代。

内部点使用同一次查找实际访问到的相邻时间与真实幅值行，
直接调用已有精确二进制有理数插值核，最终一次按最近偶数舍入。
不计算可能溢出或下溢的浮点时间跨度或 alpha。精确零仅在两端
均为负零时保留负零；非零结果舍入为零时明确 Erasure。
每个源实际预付512工作额度、读取一对幅值、真实输出缓冲区
push一次，成功仅有一个独立数值所有者/pin。出错或取消时
实际保留计费收据，及时释放未提交行。实际专用角色最大6200字节，
原8192字节通用壳不变，不加固定工程数量上限。

实际独立调试与O3验证62例（27插值、21精确、10拒绝、4擦除），资源9组；
真实10万路源插值创建1个800000字节请求行，释放后所有者恢复，
精确端点仍原表借用；旧精确V9/R11和接受状态R57原始记录一致；调试/O3 176行原始数据完全一致。
此次只完成采样提供器，不称已接入时变物理求解、连续能量积分、
自适应步长或事件处理。

Linux全量默认1190项、扩展1228项通过，0失败、32明确忽略（新增10万路单独实跑）；扩展测试保留此前1258个测试名称且新增2个公开采样测试。严格格式、三配置Clippy、49/49独立验收、优化CLI、离线WASM/Node（FFT17、8074位级分量、零网络）全部通过。HTML/WASM与前版一致，N2b [标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52794466554)、[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52794466475)通过。
