# General native MNA acceptance with reusable sparse LU (N6a2)

[English](#english) | [简体中文](#简体中文)

## English

This explicit host lane integrates the reusable general nonsymmetric CSC LU backend from [N6a1](NV-NATIVE-CSC-LU.md) into the same native mode-aware MNA controller. It does not introduce a new per-device nonlinear solver. It admits undriven Initial, backward Euler and BDF2 through the existing canonical model, residual/Jacobian evaluator, shared correction/damping/controller, conductor reference checks, strict original-row audit, and physical acceptance/history publication. The old strict and open-aware routes remain separate explicit policies; their existing schema7 proof labels and recorded format are unchanged.

### Public host API

In the `runtime-scalable-value-experimental` feature, `quote_native_mna_general_context_v1` and `create_native_mna_general_context_v1` explicitly authorize this lane and its actual 17 metadata roles. The authenticated permit is bound to its context. The job exposes:

- `accept_native_mna_general_initial_v1`
- `accept_native_mna_general_be_v1`
- `accept_native_mna_general_bdf2_v1`

The `NativeMnaGeneralLinearPolicyV1` supplies correction LU, actual original-system solve audit and independently certified terminal LU policies. Terminal must use `CertifiedPivots`; the two fill capacities are actual allocation policies, not silent dense conversion or thresholds. Corrections must satisfy the existing rigorous original row/unit acceptance rules in addition to the selected LU audit. The original current evaluation's canonical Jacobian and negative residual are the actual factor/solve inputs. The terminal certification is against the actual final evaluation's original CSC; it is not inferred from an earlier direction or from a GMRES receipt. An accepted state still has the same original lineage semantics.

The typed receipt records the actual completed factor/solve and original-row audit, terminal gauge, canonical original CSC and certified terminal factor. Lower refusal carries the real completed prefix, factor/canonical/gauge/physical cause and actual paid work. Floating gauge, exact singular pivot, unverifiable interval pivot, fill shortage, strict physical failure and cancellation remain distinct. No hidden fallback algorithm or relaxed physical/audit tolerance. A refused operation cannot advance accepted history.

### Independent validation scope

The independent [Fraction numerical reference](../validation/native-mna-general-acceptance-v/README.md) and [resource preregistration](../validation/native-mna-general-acceptance-r/R-prereg.md) include genuine non-WCDD systems (the old route correctly refuses), actual corrected and adequate states, RC Initial/BE/BDF2 including unequal time steps, exact singular vs conservative interval ambiguity, old history on refusal, and true 100,000-unknown connected nonsymmetric VCCS circuit. The large synthetic network contains 350,000 devices, 249,999 canonical nonzeros and 49,999 actual fill entries; physical reference powers independently score 100,000 W net source and 100,000 W conductance absorption. This is a specific connected engineering workload, not a blanket guarantee of arbitrary large systems or performance superiority.

Drive-program, Event and timed-roster use of the general backend are later integration steps. This host scope is not a complete formal release or a MATLAB compatibility/performance claim.

### Local executed gates

Default 1,758 and expanded 1,796 tests, zero failures; 76 explicitly ignored. Thirteen new public/private focused tests passed Debug, optimized O3 and direct optimized 1 MiB (private test-harness O3 without LTO; public and canonical product retain original release LTO). Two independent genuine connected 100,000-unknown validations, including separately executed ignored V scale, and the prior standalone N6a1 LU scale passed. All 49 acceptance, strict three Clippy settings, actual schema7 400,000 observations, 29 exact prior raw files, recorded WASM/Node and 173 historical raw groups plus actual long schema5/6 passed. Native canonical artifact 8,252,648 bytes under the 9 MiB packaging guard (SHA `878d5c91656eff0de5641f19c8274ac3997c68859c8253c2a7f8c335b4347c83`). The exact N6a2 source subsequently passed [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53172944907) and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53172944794), including the full-LTO private gate.

## 简体中文

本轮在同一原生 MNA 方程、残差/雅可比、非线性控制器、修正与阻尼、原始单位方程审计以及严格物理审计路径中，加入了通用非对称 CSC 稀疏 LU 后端。没有为某类电路新增专用求解器。显式主机接口支持无驱动 Initial、后向 Euler 和 BDF2；终态必须使用真实认证主元的 LU，且认证的是当前终态的实际原始 CSC，不是沿用之前修正或 GMRES 的证明。

`NativeMnaGeneralLinearPolicyV1` 明确修正分解、原系统求解审计和终态认证策略及实际填充容量。真实分解、求解、原始单位审计、参考约束、终态矩阵及因子证据随回执返回。浮置、真实奇异、区间不可证明、填充不足、严格物理拒绝、取消与历史错误必须区别；不降低容差、不隐式改用稠密或其他后端，失败不发布状态、不改变原有已接受历史。

独立 Fraction 计算验证旧 WCDD 路径确实无法接受的真实非对称系统、新路径已足够与实际修正两种情况、RC 初值及多步 BE/BDF2、真实秩拒绝、资源一短和取消、真实十万未知量连接电路。该算例含35万器件、249999非零元和49999实际填充，独立功率参考为100000 W净源功率与100000 W电导吸收。不是任意稠密/稀疏规模性能承诺。后续才接入同一通用后端的驱动、事件和计划/文件链，不更改当前 schema7 的旧证明语义。

### 实测

默认1,758、扩展1,796项测试零失败，76项明确忽略。13项新增公开/私有专项通过Debug/O3/直接优化版1MiB（私有测试编译O3但不启用LTO；正式产品与公开验收保持原发布LTO配置），独立V/R两套真实十万未知量连接电路（V忽略大型单独实测），及此前独立稀疏LU十万规模通过。49验收、三套严格Clippy、schema7实际40万观测与29份旧原始文件逐字节、WASM/Node、173组历史原始输出及长schema5/6通过。原生构建产物8,252,648字节，符合9MiB包装限制；对应N6a2源码远端标准和扩展CI均已通过，含完整LTO私有门禁。
