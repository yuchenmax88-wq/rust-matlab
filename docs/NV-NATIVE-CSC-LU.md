# General native CSC LU (N6a1)

[English](#english) | [简体中文](#简体中文)

## English

The native resource-context backend now has an explicit general finite-real nonsymmetric CSC row-pivoted LU implementation. This is a reusable reference backend, not a new device-specific simulation solver. A factor is authenticated against the original canonical CSC owner identities and is retained across multiple right-hand-side solves. The factor's numeric storage and index storage have actual separate resource owners; scratch is released before commit. A different CSC with identical bytes is not the same authority.

Host API (feature `runtime-scalable-value-experimental`):

- `factor_native_csc_lu_v1(matrix, policy, cancel)` returns the factor and actual factor receipt.
- `solve_native_csc_lu_v1(matrix, factor, rhs, policy, cancel)` returns a new pinned finite F64 solution and actual solve receipt. It audits against the original, unscaled CSC and actual right-hand side.
- `NativeCscLuPolicyV1` chooses explicit backend `NativeRowPivotV1`, ordinary or certified pivot profile, no scaling or exact power-of-two row scaling, and actual factor slot capacity. It is the maximum allocated factor storage including the original nonzeros, not a guessed fill count.
- `NativeCscLuSolvePolicyV1` chooses rounded or exact componentwise original-system audit and explicit tolerance bits. Ordinary pivot evidence is numerical only. A certified interval that excludes zero at every pivot produces represented-matrix nonsingularity evidence; a point zero can witness a singular column, while a nontrivial ambiguous interval is conservative refusal, not a false singularity claim.
- Typed failures expose the real phase, location, cause, completed counters, allocation lengths/actual capacities and work receipt. A rejected solve does not invalidate its factor; cancellation after a paid action does not fabricate the corresponding completed action or expose an unpublished result.

No fixed matrix dimension cap is introduced: actual checked representability, factor slots, metadata, resident, owner, pin and work admission constrain execution. No dense fallback or hidden backend switch. The current reference algorithm is not claimed to be optimal or faster than MATLAB. The native MNA acceptance route is a separate integration step; the existing schema7 and WCDD/singleton proof labels remain unchanged.

### Independent evidence

See the independently frozen [numerical oracle](../validation/native-csc-lu-v/README.md) and [resource preregistration](../validation/native-csc-lu-r/R-prereg.md). Numerical tests exercise general nonsymmetric row pivoting, factor identity and repeated RHS, actual rounded versus exact residual threshold, ambiguous versus singular pivots, underflow-certified fill, scaling and a connected real 100,000-unknown sparse chain (249,999 original nonzeros, 49,999 fill entries, explicit capacity 299,998). Resource tests exercise actual stored owners, exact work/resident and one-short limits, true cancellation after paid operations and before committing. The 100,000-unknown case is a specific sparse structure, not evidence that arbitrary dense or arbitrary sparse topology at that scale fits all hardware.

Backend selection: the audited reference uses safe Rust; mature sparse LU libraries are explicit future adapter candidates, not copied or silently substituted. The public faer 0.24.4 sparse factorization interface exposes scratch but does not account for all live factor-owned arrays/cancellation under this contract; SuiteSparse KLU requires a separate licensing, FFI and resource audit. Independent reference results, not product-derived goldens, remain the correctness criterion.

### Local executed gates

Default 1,745 and expanded 1,783 tests, zero failures; 75 explicitly ignored. Seventeen new public/private focused tests passed Debug/O3/optimized 1 MiB (private test-crate O3 without LTO; production/public canonical release LTO unchanged), including the genuine 100,000-unknown resource case and separate ignored 100,000-unknown two-RHS verification. Three private tests cover actual paid cancellation and impossible descriptor latch versus normal WrongSource. All 49 acceptance checks, three strict Clippy configurations, actual schema7 400,000-value replay, recorded WASM/Node gates, 173 prior raw-output groups and actual long schema5/6 replay passed. Actual canonical stripped native artifact 8,437,944 bytes under the 9 MiB cap (SHA `ad7ba9564fab8c811699b921374477051da9e370620a7931d51f2cc64bba940a`). The exact N6a1 source subsequently passed [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53168788112) and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53168788124), including the full-LTO private gate.

## 简体中文

本轮新增统一的有限实数非对称CSC稀疏行主元LU参考后端，不为某类器件另写求解器。因子与真实原始CSC所有者身份绑定，重复右端可复用同一因子；求解后对原始、未缩放的方程和实际右端做审计。普通模式只提供数值主元证据，认证模式要求每一步区间主元排除零；明确区分真实奇异和保守不可证明。不借助隐式稠密化或备用求解器。

实际因子槽、可表示范围、内存、所有者、固定与工作预算约束规模，不新增固定维数上限。失败返回真实阶段、原因和工作前缀，不能产生虚假已完成状态；失败后的因子仍可正常复用。独立预注册验证包括非对称主元交换、重复右端、原始方程舍入/精确残差区别、真实奇异/不确定主元、缩放与下溢填充、实际资源一短拒绝及真实付费后取消边界。单独执行真实十万未知量连接稀疏系统，原249999非零元、49999实际填充，双右端复用。这个结果不等于任意拓扑或稠密十万阶性能结论。

这是底层主机接口，不代表已接入MNA的通用接受流程，也不代表已超过MATLAB。后续在同一MNA求解与物理验收路径复用此后端；成熟外部数值库需通过许可、实际内存所有权、取消以及独立对照审核后才接入。

### 本地实测

默认1,745、扩展1,783项测试零失败，75项明确忽略。17项新增公开/私有专项通过Debug/O3/直接优化版1MiB（私有测试编译O3但不启用LTO；正式产品及公开验收保持原发布LTO配置）；真实十万未知量资源测试及独立忽略十万双右端实跑通过。三个私有测试含真实付费后取消及内部不变量锁定/正常WrongSource区别。49项验收、三套严格Clippy、schema7真实40万观测重放、WASM/Node、173组历史原始输出及实际长schema5/6通过。原生构建产物8,437,944字节，符合9MiB包装上限，非运行维度限制。 对应N6a1源码远端标准和扩展CI均已通过，含完整LTO私有门禁。
