# Native GEMM profile experiment (P2)

[English](#scope) · [简体中文](#中文说明) · [Architecture](NUMVERIS-ARCHITECTURE-AND-GATES.md)

## Scope

An explicit experimental native rank-two finite F64 matrix-multiplication backend,
not a second runtime, default switch, release declaration, or speed guarantee.
Compile from source with the locked offline vendored dependency set:

    cargo build --locked --offline --release --features native-gemm-pulp-experimental --bin ruat
    cargo build --locked --offline --release --target-dir target/p2-default --bin ruat

Only GNU x86-64 Linux and Windows are in this first native target contract;
actual platform evidence is required separately. The Windows target is
x86_64-pc-windows-gnu, not MSVC. Other targets refuse the explicit fast backend.
Default offline WASM remains the existing size-optimized path without Pulp.

Write ASCII script text to example.rscript:

    A=[1,2;3,4];B=[2,0;0,3];Y=A*B;

Run ordinary or explicitly selected profiled execution:

    ruat calc example.rscript --result Y
    ruat calc example.rscript --result Y --gemm-profile ordinary-f64-v1
    ruat calc example.rscript --result Y --gemm-profile ordinary-fast-fma-v1 --gemm-backend scalar-fma
    ruat calc example.rscript --result Y --gemm-profile ordinary-fast-fma-v1 --gemm-backend x86-v3-fma
    ruat repl --gemm-profile ordinary-fast-fma-v1 --gemm-backend x86-v3-fma

The native Workbench session-script-run stdin route accepts the same explicit
pair. The session selection is immutable, not an automatic switch. Ordinary
keeps schema 3 and separately rounded multiplication/addition. Fast selects
ascending-inner fused multiply-add (one rounding per FMA); arbitrary non-dyadic
results may differ. No fallback. The selected V3 backend must be available on
the actual CPU. Missing build feature, unsupported target and unavailable CPU
are explicit reasons, not successful computation.

Fast success uses schema 4, requested and actual backend, and committed GEMM
count. A no-GEMM observation with no previous commit has actual_backend null.
For failed transactions the count is the previous committed count; actual
backend records the transaction attempt as defined by the failure phase, and
paid_gemm_work is only the failed GEMM's authorized prefix (zero for unrelated
failure). The ledger's aggregate work remains separate. No rolled-back result
or partial count is published. Invalid profile option combinations use schema
3, R_NATIVE_GEMM_PROFILE before source reading; the quarantined sparse route
cannot be mixed with fast. There is no claim of general MATLAB compatibility.

## Resource and dependency boundary

All routes share the typed compiler/VM, tracked source owners, one transactional
output allocation, paid rectangular spans at most 4096 work credits, and the
existing monitor/cancellation. Native Pulp dispatch uses safe backend APIs and
bounded lanes; there are no hidden whole-matrix copies or extra numeric heap
workspace. The profile's fixed roles and optional 512-byte stack-workspace
allowance are size-checked separately from retained program metadata. The same
source-derived metadata quote q and ledger L apply to both profiles; native
program fixed shell 16384 bytes and direct context shell 8192 bytes are not RSS
claims. In fresh calc L includes actual checked table capacities and per-owner
shells; persistent sessions retain their admitted L and admit q from the
remaining metadata ceiling. The schema 4 successful presentation adds a
256-byte response allowance, not a new numerical/metadata tariff.

The root optional adapter pins Pulp 0.22.3 and selected dependencies; offline
source replacement and Cargo.lock are committed. See ../THIRD_PARTY_NOTICES/
for full dependency notices. Root and adapter refuse unsafe code in their own
source; dependency internals contain unsafe code; the selected execution path was reviewed, not every upstream implementation. The paste crate
has an upstream unmaintained informational advisory. This opt-in experiment is
not a declaration of universal safety or default dependency approval. The
default native and WASM dependency paths do not activate Pulp. Do not distribute
a separate opt-in binary without corresponding notices.

## Public checks

    python -I -B validation/native-gemm-p2/public-smoke.py target/release/ruat target/p2-default/release/ruat

On Windows append .exe. This simple public synthetic check exercises actual
scalar and V3 calculation plus default/explicit ordinary equivalence,
pre-source refusal, persistent rollback and Workbench; it is not a replacement
for independent numerical, resource/cancellation and performance gates.
Ordinary default quality continues to build and execute the actual offline WASM
through Node. Native feature isolation is checked for WASM and no-default.
No measured speedup, MATLAB comparison or release promotion is asserted here.

## 中文说明

P2 是明确选择的二维有限 F64 原生矩阵乘法实验后端，不是第二套运行时，
不更改默认路径、不代表正式版或性能承诺。上文为离线锁定构建及命令。
第一阶段目标仅 Linux x86-64 GNU 和 Windows x86-64 GNU；Windows MSVC、
其他系统架构及 WASM 显式拒绝该快速后端，平台证据分别验收。
默认离线 WASM 仍采用原来的体积优化路径、不启用 Pulp。

默认普通模式分别舍入乘法和加法，保持 schema 3；明确选择 fast 后端
才使用按内积顺序执行的 FMA（乘加只舍入一次），非精确可表示的数据
可能得到不同末位，不进行隐式回退。calc、REPL 和 Workbench 共用同一
类型编译器/VM，REPL 会话的后端不可中途切换。schema 4 记录请求和
实际后端、累计已提交 GEMM 次数。未执行 GEMM 时实际后端可为 null；
失败时只保留先前已提交次数，失败 GEMM 的已授权工作前缀独立于整个
事务实际消耗，非 GEMM 错误该前缀为零。无效配置在读取源文件前以
schema 3 拒绝，不支持把隔离的稀疏入口和本模式混用。

资源层仍是真实跟踪输入所有者、事务性单输出所有者、最多 4096 工作
额度的授权矩形及既有取消检查。无隐式完整矩阵复制和额外数值堆缓存。
源推导的程序元数据 q 和资源账本 L 不因 profile 改变，固定角色、
实际类型大小及最多 512 字节快速工作区有明确边界；16 KiB 程序固定
壳及 8 KiB 直接上下文固定壳不是 RSS。schema 4 成功响应多预算
256 字节，不是新数值或元数据收费。

Pulp 0.22.3 和选定依赖已锁定并提供本地源码替换及许可证通知，
见 ../THIRD_PARTY_NOTICES/。本项目自身核心与适配源码禁止 unsafe，
依赖内部含 unsafe，已审查选定执行路径而非全部上游实现；paste 存在停止维护的信息提示，
本实验并非默认启用批准或无漏洞承诺。独立分发快速二进制需附相应通知。
公开合成 smoke 检查真实 scalar/V3、默认路径一致、拒绝、事务回滚和
工作台，但不能替代独立数值、资源及性能验收；不在此宣称跑赢 MATLAB、
测得加速或正式发布。

## Observed Linux product performance (2026-12-29)

The separately selected x86-V3 FMA path passed independent product V (133
records), optimized actual resource R (12 groups with both backends and
150 paid cancellation cuts; feature-disabled controls also 12/12), and
independent core and complete CLI performance gates on one pinned CPU.
Inputs are synthetic dyadic matrices; all output words were checked
against independently generated exact references. Portable release O3, two
warmups and five measured alternating-order pairs per shape; timing includes
process spawn and result export for CLI. Ratios are old/current duration divided by
new V3 duration; larger is faster. Ordinary CLI ratio compares the latest
pre-P2 ordinary binary with the new default route. The old baseline was
commit `95299b4b3e0fce908ef14571fb844aba2ac90486`.

| Shape M × K × N | Math ratio of medians | Math paired median | CLI V3 ratio of medians | CLI V3 paired median | CLI ordinary ratio |
| --- | ---: | ---: | ---: | ---: | ---: |
| 256 × 256 × 256 | 2.489× | 2.465× | 1.572× | 1.590× | 1.037× |
| 512 × 512 × 512 | 1.902× | 1.900× | 1.622× | 1.620× | 1.013× |
| 1024 × 1024 × 1024 | 1.887× | 1.906× | 1.847× | 1.821× | 0.991× |
| 513 × 257 × 385 | 2.389× | 2.391× | 1.626× | 1.637× | 0.967× |
| 100003 × 3 × 2 | 2.322× | 2.341× | 1.016× | 1.021× | 0.971× |

These are measured on one Linux host, not guarantees on other machines or
MATLAB comparisons. No default profile promotion. Rectangular and skinny
complete-process overhead remains significant. The exact performance gate
used at least 1.5× mathematical and 1.10× complete CLI ratio for square 512
and 1024, measured against the designated baseline; rectangular/skinny and
ordinary were not allowed more than 10% time regression. Both gates passed.
Actual Windows GNU and portable/WASM acceptance are separate.

**中文：** 独立产品数值验证133条、两个后端实际资源12组（150个付费取消点）
及实际内核和完整CLI性能门禁通过。上表是同一 Linux 主机单核、可移植O3、
同一精度合成数据的实测中位数比值；输出逐位核对，含两轮预热、五轮交替测量。
512/1024阶完整流程分别约1.62/1.85倍；十万行窄矩阵约1.02倍，
并非所有任务都同比提速。默认普通路径未改变。不是 MATLAB 对拍，
Windows GNU 和 WASM/离线平台仍单独验收。

Local Linux engineering gate: default 1,149 passed, fast broader union 1,183
passed, zero failed and 25 explicitly ignored in each; full default quality
including actual offline WASM/Node and 49 acceptance checks passed. Explicit
fast-feature WASM and no-default checks passed; dependency trees for default
and WASM contain no Pulp/adapter. Four strict Clippy configurations passed.
Remote Windows GNU profile/portable fingerprint execution remains a separate
platform gate; no Windows or stable-release claim follows from Linux evidence.
