# NV-A04-04b — Native heuristic SPD one-norm condition estimate

[中文说明](#中文说明)

The opt-in `runtime-condition-experimental` host now provides a **heuristic**, ordinary finite-binary64 estimate of the one-norm condition number and its reciprocal for an explicitly selected, already computed SPD Cholesky factor. This is not a rank certificate, a proof of SPD or a reliable upper bound, not the two-norm condition number, and not a general condition routine for LU, QR or indefinite systems. The distributed RC is unchanged.

## Explicit existing factor, no new arithmetic backend

```rust
use ruat::runtime_experimental::host::{
    Handle,
    decomposition_v1::{AlgorithmV1, ProfileV1, SelectionV1, AggregateLimitsV1, factor},
    condition_v1::{ConditionMethodV1, condition_quote, estimate},
};
use std::sync::atomic::AtomicBool;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a = Handle::dense_f64_nd(&[3,3], vec![
        16.0, 4.0, -4.0, 4.0, 5.0, 1.0, -4.0, 1.0, 6.0
    ])?;
    let cancel = AtomicBool::new(false);
    let selected = SelectionV1::new(AlgorithmV1::DenseCholLltV1, ProfileV1::OrdinaryF64V1)?;
    let (f, _) = factor(selected, &a, AggregateLimitsV1::default(), &cancel)?;
    let method = ConditionMethodV1::HagerSignBasis5AlternatingOneNorm;
    let _quote = condition_quote(&f, method)?;
    let (result, _receipt) = estimate(&f, method, AggregateLimitsV1::default(), &cancel)?;
    println!("{:?}", result.condition_estimate.finite_f64);
    Ok(())
}
```

This 3×3 synthetic SPD example has exact rational one-norm condition number 105/8 = 13.125, independently obtained from the inverse column sums. The estimate uses the existing ordinary Cholesky inverse action, not a formed inverse. Source data/factor remain immutable. The existing factor status stays NotEstimated; the estimate is a separate value.

An explicit Hager-style sign/basis search uses up to five main applications, four adjoint applications, and a final alternating safeguard (except scalar input). Every inverse call goes through the same validated normalized Cholesky hook; there is no automatic LU/QR route or alternate solver. A single reserved n-word scratch is reused. The source norm uses the original normalized, visible affine source only and actual generated denominators; the implicit uniform/basis probe takes no extra vector. Scaled positive magnitudes remain authoritative even when the scalar binary64 condition value overflows. Optional finite views are converted directly with correct ties-to-even rounding for subnormal values; None means no positive finite scalar view, never a fabricated zero condition.

The estimator reports the raw and effective (only near-unity clamp permitted, explicitly flagged) condition estimate, reciprocal, best witness, main stopping reason, application count, original source/factor digest and evidence tag HeuristicNotCertificate. True condition numbers may be much larger than this heuristic. The independent challenge has a ratio approximately 1/8, so a reassuring small result is not a proof of good conditioning. An arithmetic refusal (including an overflow in the final alternating safeguard) is returned explicitly rather than silently skipping the probe.

## Resource and transaction contract

The metadata-only quote explicitly admits the existing retained full owner, packed factor and single n-word vector. No source scan, new allocation or numerical output occurs during pricing. Check hard caps then the caller's resident/work/payload/response constraints before source access or workspace allocation. B = original full backing + packed triangular bytes + scratch bytes, P = B + 4096 logical metadata, R = 0 numeric response bytes. Exact worst work reserves ten actual full normalized hook quotations (including the finite boundary scan per call), plus the source read/normalization/norm, bounded vector passes, cancellation events and metadata. The exact quote is inspectable; actual receipts count completed applications and direct nested body counts, and a nested failing prefix is preserved separately. A canceled Commit discards the result. No physical RSS or speed claim follows from these logical charges.

## Actual independent verification

Frozen pre-E admission: 30 factors (28 computed, 2 refused), 90 cap controls, 28 raw packed factors and 182 markers, exact checked against independent source/factor and diagnostic references. The new estimator was checked against independent exact rational truth, independently replayed rounded Cholesky inverse probes and ordered estimation rules, with public and held-out data kept separate.

Actual R1 optimized tests: 28 genuinely admitted factors; 25 computed estimates and three explicit arithmetic refusals; 142 normalized hook probes; 84 one-short controls and 3,693 actual cancellation cuts. A separate resource test validates the full callback schedule for n=1 (17 events) and n=3 (103 events), exact limit precedence, unsupported algorithms, reverse-strided backing, source/factor ownership and retries. A scalar condition overflow with positive subnormal reciprocal is represented without fake infinity/zero; the underestimation challenge is intentionally not a universal accuracy bound. Magnitude conversion tests cover normal/subnormal, ties-to-even and range edges. Only public synthetic references and tests are in the repository.

Reproduce the independent public table and tests:

```sh
python -I -B validation/runtime-condition-v1-oracle.py validation --table > condition-reference.inc.rs
cmp condition-reference.inc.rs tests/fixtures/runtime_condition_v1_public_table.inc.rs
cargo test --locked --offline --release --features runtime-condition-experimental --test runtime_condition_v1_public
cargo test --locked --offline --release --features runtime-condition-experimental --lib condition_resource_
```

Final Linux gates: 859/0/2, strict all-target Clippy; optimized public numerical 1/1 (all 16 public cases) and resource 2/2. All 15 older artifacts retained exact SHA-256, including byte-identical legacy dispatcher harness. Default 733/0/2 plus 49/49 numerical acceptance and offline Node/WASM; prior opt-in 810,827,838,842,844,846,851 passed, each zero failures and two ignored. All previous raw17/host/max outputs/diagnostics/exits plus feature-on dispatcher 277 exact markers and seven examples/validators passed. Windows CI for this stage is separate.

## 中文说明

A04-04b 为**已分解的 SPD Cholesky 因子**新增显式普通 F64 一范数条件数启发式估计和倒数。不是秩的严格证明、SPD 认证、通用 LU/QR 条件数，也不是精确二范数条件数。估计可能明显低于真实值（独立挑战组约 1/8），因此不会用它认证求解精度。RC 保持原样。

同一套归一化 Cholesky 内核、最多 5 次主探针、4 次伴随探针和 1 次交替保障（标量仅一次），一个工作向量；不构造逆矩阵、不复制原数据、不自动回退。输出原始/有效估计、倒数、最佳探针、停止原因和原始来源摘要；大小以规格化尾数/指数为主，标量溢出时明确缺失标量视图，次正规按一次 ties-even 转换。最终保障若发生数值错误，明确拒绝，不隐式跳过。

明确资源预检，预算包含最多十次**完整**归一化内核实际报价，含每次有限扫描与轮询。原始数据全底层容量只计一次，额外只保留一个 n 元素工作向量及固定逻辑元数据；取消不提交结果，原始因子及数据不变。工作量不是运行时间或内存峰值。

实测前置 30 组真实分解准入（28 成功、2 拒绝）、90 项预算控制，28 个原始因子及 182 条记录；估计独立验证 25 成功、3 拒绝、142 次内核探针、84 项预算一短拒绝和 3693 次取消检查。另一独立资源测试覆盖 n1 的 17、n3 的 103 个真实轮询事件及错误、重试和反向仿射所有权；标量溢出、次正规倒数、保留真实低估风险均通过预先冻结的参考。只公开合成测试。下一步再进行 LU 及秩亏、稀疏分解，不能将此版本称为 MATLAB 完整替代。

Linux 最终门禁 859/0/2、严格 Clippy；公开优化版数值测试 1/1（16 组全部实例）、资源测试 2/2。15 项旧制品 SHA-256 完全一致，旧调度测试程序逐字节比较通过；默认 733/0/2、49/49 数值验收和离线 Node/WASM 通过，旧特性 810、827、838、842、844、846、851 项通过，均 0 失败、2 忽略。原 raw17、主机及最大值路径的结果、诊断、退出码、特性开启后 277 条调度记录与七个原例程校验完全一致。Windows 新阶段 CI 独立验收。
