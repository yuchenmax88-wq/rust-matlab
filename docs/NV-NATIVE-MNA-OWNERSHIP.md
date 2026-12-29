# Native MNA ownership and short-borrow foundation (D3a)

**Current extension D3b:** the private retained-direction application and genuine origin binding are now implemented, without a second solver. The public multi-trial controller remains a separate future stage; the evidence below describes D3a. [D3b API scope and evidence](NV-NATIVE-MNA-DIRECTION-LEASE.md).

**当前 D3b 扩展：**私有真实保留方向应用与来源身份已经实现，不新增求解器。公开多试步控制器仍为后续阶段；下文是 D3a 历史验收。[D3b 说明](NV-NATIVE-MNA-DIRECTION-LEASE.md#中文说明)。

[English](#scope) · [简体中文](#中文说明) · [Current damped correction](NV-NATIVE-MNA-DAMPED-TRIAL.md)

## Scope

D3a is a behavior-neutral internal ownership refactor of the existing N0b/D1a evaluator and D2 one-trial correction. It does not add another solver, iteration, damping policy, automatic retry or new public API.

Previously the public evaluation facade held both its real output owners and a long borrow of the source structure and input iterate. D3a separates these concerns inside the native ledger:

- `NativeMnaEvaluationParts<'j>` is the genuine independently owned result: three pinned F/error/J value owners, optional owned compact numeric CSC coordinates (otherwise the structural coordinates remain borrowed when viewed), and the original evaluation receipt. Only the existing evaluator constructs these private fields.
- `NativeMnaEvaluationView<'a,'j>` is a short borrow of the parts, the actual structure and the actual pinned iterate. It does not own additional numeric buffers and is not proof of identity. The actual correction authentication still checks the context/job, source and all relevant pins, IDs and shape/descriptor consistency before numerical work. A genuine but mismatched iterate or source view is not accepted by the solver merely because its shape matches.
- `evaluate_parts` returns the real owners independently of the duration of the input borrow. The public `evaluate_native_mna_v1` wraps those same parts and retains its original long-borrow facade and accessors. The correction entry still accepts that public facade, and internally uses the short view for existing solve/audit/verification and actual candidate reevaluation. No copied values, cloned input authority, hidden reconstruction or extra evaluator.

Numeric algorithms, device laws, work charges, commit/rollback semantics and public receipt/diagnostic fields are unchanged. The structural-versus-compacted coordinate choice and the actual output drop order are preserved; ownership can move while the original live source and iterate remain available for a correct short reborrow. The private view can be copied as references, not as duplicated native owners. The static simultaneous metadata-role checks now reflect the real Parts/View lifetimes. No memory-speed or throughput improvement is claimed from this refactor.

This is the prerequisite for a later real repeated-trial controller: the controller will need to move an accepted candidate owner and its evaluated parts together and take only a temporary authenticated view when making the next correction. The next shared direction lease must retain the real undamped, already-audited GMRES direction for explicit repeated damping trials, release it at the correct terminal boundary, and preserve actual paid-prefix and cancellation accounting. That lease and multi-trial control are **not implemented by D3a**.

## Reproduce

```sh
cargo test --locked --offline --release --lib native_mna_evaluation_public_smoke -- --test-threads=1
cargo test --locked --offline --release --lib native_mna_correction_public_smoke -- --test-threads=1
```

The public evaluation smoke now additionally moves a genuine pinned iterate [6] while its evaluated parts live, takes a short view with the moved pin, verifies F=[3], J=[0.5], the real iterate and structural owner IDs, and then drops the parts while the input remains [6]. Existing public facade and numerical tests are retained.

Provisional actual Linux debug evidence: independent V16 moved/reborrow cases; R3 groups with 88 paid and 10 commit cuts, including genuine wrong view refusal before work and actual cleanup. D2/D1a/N0c raw independent debug JSON 14/46/16 records byte-identical to their prior evidence; three independent math scores unchanged; existing N0b and resource tests passed. Full Linux quality passed unchanged: 1,170 default and 1,208 four-feature expanded tests, each 0 failures and 25 ignored; 49/49 acceptance, strict default/expanded/no-default Clippy, actual offline WASM/Node. All three real 100,000-node public N0c correction, D1a diode evaluation, and D2 damped continuation tests passed again in optimized builds, with the same numerical outputs and recorded work/capacity totals. Final detached optimized passed all 28 old/new scoped filters and the three independent mathematical scores; 14/46/16 actual optimized raw JSON records are also byte-identical to the prior D2 evidence. The earlier numerical integration oracle retained 117 state and 105 plan raw records byte-identically; supervised actual 100,003-node prior nonsymmetric DC solve max absolute error 3.55e−15. Previous D2 remote standard CI passed; its opt-in CI remains in progress. Current D3a remote gates await this commit. No performance, MATLAB or formal release claim.

## 中文说明

D3a 是原生 MNA 真实所有权和短借用的内部重构，既有 N0b/D1a 评价与 D2 单次试步的对外接口、元件模型、算法、付费、提交/回滚、收据及诊断均不变。不增加求解器、迭代、阻尼策略或自动重试。

- 私有 `NativeMnaEvaluationParts<'j>` 拥有真实 F/误差/J 三个数值 pin、必要时的紧凑数值 CSC 坐标及原有评价收据。结构坐标复用时不复制坐标；只有原生评价器构造真正的 Parts。
- 私有 `NativeMnaEvaluationView<'a,'j>` 短借用 Parts、真实结构与实际迭代 pin。本身不分配数值缓冲，也不是身份认证。修正前仍须检验任务/上下文、输入来源、实际所有者 ID、描述符和形状；同形状但身份错误的真实 pin 不可冒充正确评价。
- `evaluate_parts` 返回与输入借用时长独立的真实所有者；公开 `evaluate_native_mna_v1` 封装同一 Parts，保留原长借用 facade 与访问器。单次修正在内部使用短借用进行原有求解、审计、验证及真实候选重评价，不复制数值、不克隆输入权限、不重建第二个评价引擎。

保持结构/紧凑坐标选择与真实输出释放顺序，移动所有者后只要目标源/迭代仍真实存活，即可在下一步重新短借用。静态同时元数据角色预算反映实际 Parts/View 生命周期。这是所有权正确性改进，尚无性能提升声明。

后续真正多试步控制器需要将已接受候选及其实际评价 Parts 一同移动，并在下一次修正中短借用。下一步共享方向 lease 应保留真正未阻尼且完成原始方程审计的 GMRES 方向供显式多次阻尼试步，真实终止边界释放方向，并完整记录付费/取消前缀。D3a **尚未实现方向 lease 或多试步控制器**。

公开评价小算例及修正测试命令见英文段落：新增真实迭代 [6] 在 Parts 存活时移动 pin，重新短借用核对 F=[3]、J=[0.5]、结构与迭代所有者身份，释放 Parts 后原输入仍为 [6]。

当前 Linux debug 暂定实际证据：独立 V16 移动/再借用案例，R3 组含88付费与10提交切点、错误真实视图在付费前拒绝与实际清理；既有 D2/D1a/N0c 14/46/16原始独立 debug JSON 与前一证据逐字节一致，三项独立数学评分不变，N0b 及既有资源测试通过。完整 Linux 默认1170/扩展1208各零失败、25忽略，49/49验收、严格默认/扩展/无默认Clippy与实际离线WASM/Node通过。三项真实十万节点公开 N0c 修正、D1a 二极管评价及 D2 阻尼接受在 O3 均复验通过，数值及资源合计保持一致。最终独立 O3 28类新旧验证及三套独立数学评分通过，既有 D2/D1a/N0c 14/46/16 原始 O3 JSON 逐字节一致。旧117状态/105计划原始记录逐字节一致，监督实跑原100003节点非对称DC最大误差3.55e−15。上一 D2 标准CI通过、扩展进行中，本次远端待验。不宣称性能、MATLAB 对等或正式发行。
