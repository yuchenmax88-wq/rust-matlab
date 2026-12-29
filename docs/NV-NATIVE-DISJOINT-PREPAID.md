# Native disjoint prepaid accounting (T2c2c1)

[English](#scope) · [简体中文](#中文说明) · [Storage indicator](NV-NATIVE-STORAGE-INDICATOR.md)

## Scope

This prerequisite closes actual work accounting before the adaptive
controller. It adds no controller, time stamps, numeric algorithm, solver,
new numeric allocation, tolerance or numerical size ceiling. The manual
native path remains the same CSC GMRES, physical audit and optional
storage-indicator trial. Existing generic CSC validation still exposes the
same validated view and failures.

### Successful CSC validation evidence

The shared validator internally accumulates each actual successful
`ScanChunk::debit` immediately after the true job debit, before the already
existing data traversal. Admission preflight is not itself a debit. The
actual same pointer, column-end, row and value chunks are traversed once,
with the original cancellation/invalid-input checks and final successful
view boundary. Only success returns the actual accumulated prepaid scalar;
an early invalid or canceled operation does not pretend that a complete
validation occurred or refund work already paid. The ordinary generic
validator still discards the internal scalar, preserving its validated
view contract.

The native RLC plan now carries `csc_validation_prepaid` for its one real
completed CSC validation. The native solve receipt and the audited trial
prefix carry the actual disjoint sum of the original and normalized
successful validations, including Initial where both are performed. Same
shape arithmetic can predict the successful traversal cost
`2*(cols+1)+cols+4*nnz`, but the returned evidence comes from actual debits,
not a fabricated total after failure. No additional field is stored in
every CSC view or array owner.

### Actual row-selection and proposal work

A completed `NativeRlcRowProjectionReceiptV1` now includes
`auxiliary_prepaid`: actual completed separate Stage B selection and
RowProposal probe prepayment (including genuine no-proposal selection).
The addition occurs next to the actual existing authorized/action totals;
unused prepaid tails remain real paid work. Stage A Current, Proposed and
Retained probes and GMRES own row work are deliberately excluded from
this field. Existing numerical residuals, candidates and accepted outcome
thresholds are unchanged.

An eventual controller's disjoint total for a **completed threshold or
uncertain rejection** can therefore sum the actual completed plan
coefficient/compile/rank receipts and its CSC prepaid; the trial CSC,
RHS and GMRES prepaid; actual Stage A probe prepaid; Stage B
`auxiliary_prepaid`; actual physical audit and completed indicator
prepaid. Do not add authorized counts or GMRES sub-deltas again. No global
snapshot difference is used in production; unrelated jobs can spend work
at the same time. A partial terminal failure only carries actual existing
components; this slice does not create a fictional whole-operation sum or
adaptive controller.

Resource metadata counts the actual scalar and expanded receipts in their
real phases. Admission, individual allocation, error conversion, success
scratch release and failure rollback are separate actual lifetime maxima;
sequential table records are not simultaneous local copies. The ordinary
8192-byte logical role limit remains enforced; it is not a physical RSS or
thread stack measurement.

## Independent verification (Linux x86_64)

Actual optimized (O3) verification exercises a genuine rectangular CSC
with 257 rows and one column: six actual paid chunks total 1,033 credits,
including the 256-row boundary, before/after cancellation, a competing
real job debit, invalid row/final value and floor controls. Generic CSC
validation retains its original public success/error behavior. In a real
rolling RC history, four active Stage B target steps are independently
replayed with loose accepted and tight threshold-rejected indicator
profiles. A separate published raw uncertainty control also completes.
Actual hook values give the successful CSC and B auxiliary credits,
including unused paid tails, and the isolated job debits match the sum of
disjoint completed receipt components. A separate unrelated job charge does
not enter the sum. No numeric result or decision is copied from a changed
implementation to define an expected value.

The repository-native RC BE/BDF2 indicator regression also verifies
actual successful CSC validation, disjoint completed rejected paid work,
real rollback and safe retry. Run:

    cargo test --locked --offline --lib manual_storage_indicator_accepts_be_and_rejects_then_retries_bdf2

Final optimized independent accounting verification passed two V groups
and three R groups (including actual metadata-role observation). The compiled
logical metadata roles were `[5712,2576,6048,5544,8056]` bytes, below the
unchanged 8192 bound. Physical/RLC nonuniform reference results remain
exactly identical at all 117 states / 105 implicit plans; older indicator,
trial rollback and equation-refinement controls also passed. These are
verified local synthetic and resource cases, not a new solver performance
claim.

Complete local quality passed: 1,159 default and 1,193 expanded-feature
(Rust native GEMM, LU condition and Linux observation) tests, zero failures
and 25 explicitly ignored in each configuration; 49/49 acceptance checks;
strict default, expanded and no-default Clippy; actual offline WASM/Node
axis/reshape and FFT gates (17 cases, 8,074 bitwise components, zero network).
The first expanded rerun hit existing synthetic temporary-directory names
(PID reuse); the same unchanged tests passed in a fresh TMPDIR. Remote CI
for this new increment is pending at publication.

## 中文说明

该阶段是自适应控制前置的真实分项预付工作量计费。公共 CSC 校验仍走同一验证器；每个真实 `ScanChunk::debit` 实际扣费成功后累积标量，预检查不当扣费，取消或非法输入不能返回虚构的完整验证总量。没有新增扫描、数值缓冲区或求解器。

原生 RLC 计划的 `csc_validation_prepaid` 记录一次真实成功验证；求解收据与审计试步前缀记录原始和归一化两个真实成功验证的总量。Stage B 行投影收据的 `auxiliary_prepaid` 仅累计实际选择和 RowProposal 探测的真实预付额度（包括实际未提出建议的选择），不重复计 Stage A、GMRES 内部工作或归一化动作数量。没有形状推导伪造的部分失败账单或退款。

之后自动控制器可在真实完成的阈值拒绝或不确定试步上使用这些分项收据做不重复的精确累计；不使用全局快照差值，避免其他并发 job 的工作混入。数值算法及严格物理/指标判断不变，普通逻辑元数据8192字节容量按实际阶段生命周期证明，而非任意提高上限或忽略实际清理栈。本阶段还没有自动步长控制逻辑。

独立 O3 实测覆盖真实 257 行单列 CSC 的 6 段扣费（合计1033）、真实分段取消/限额/竞争工作，以及旧 RC 真实滚动历史的4个 B 活跃步（宽容差接受/严容差拒绝）和真实不确定指标；隔离 job 的实际扣费与分项收据一致，其他 job 的实际竞争扣费不计入。普通 CSC API 不变。V2组、R3组（含实际角色测量）通过，逻辑元数据角色 `[5712,2576,6048,5544,8056]` 字节；旧117状态/105计划数值对照与前版完全一致。

完整本地门禁：默认1159/0/25、扩展1193/0/25、49/49验收，默认/扩展/无默认特性的严格 Clippy 以及真实离线 WASM/Node 通过（FFT 17组、8074分量逐位核验，网络0）。首次扩展重跑因测试临时目录 PID 重用碰撞失败；独立新 TMPDIR 中不修改测试完整重跑通过。本次增量远端 CI 发布后待验证。
