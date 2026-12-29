# Native static MNA evaluation (N0b)

**Current extension D1a:** the same static source and evaluation now also support tag 6 Shockley diode with two packed SI parameters. The one-parameter, linear-only scope below describes the historical N0a/N0b gate; see [current API and limits](NV-NATIVE-DIODE-EVALUATION.md).

**当前 D1a 扩展：**同一静态源和评价已新增 tag 6 Shockley 二极管及两项紧密 SI 参数。以下每元件单参数/仅线性的范围是当时的 N0a/N0b 验收口径；见[当前接口与范围](NV-NATIVE-DIODE-EVALUATION.md#中文说明)。

## Scope

The new Rust host operation evaluates an actual arbitrary iterate against the authenticated static R/V/I/VCCS source from N0a. It uses the existing authored device stamps, rather than reconstructing the matrix from an unrelated formula or selecting a circuit-specific solver. It returns the residual (F(x)), its nonnegative **stamp-summation error** bound and the numeric Jacobian (J(x)). The bound is not a total rounding-error certificate for device formulas, solution accuracy, or convergence.

`JobBudgetV1::evaluate_native_mna_v1(&structure, &x, &cancel)` takes the same-job sealed `NativeMnaStructureV1` and a pinned binary64 vector with exactly one entry per unknown. Ground is a terminal, not a vector entry; the actual independent voltage branch unknowns remain part of the vector. Inputs are borrowed, including the original source records and parameters. The result is `NativeMnaEvaluationV1`: `residual()`, `residual_sum_error()`, `jacobian_values()`, `col_ptr()`, `row_idx()`, `iterate()`, `structure()` and `receipt()`. The separate paid `canonical_csc(&cancel)` operation validates the published numeric CSC; it is not silently bundled into evaluation.

- The authenticated structural pattern is immutable. Numeric stamps are accumulated at their actual sealed CSC coordinates. If all structural slots remain nonzero, the numeric result borrows the **same** pointer and row owners. Otherwise it compacts exact zero slots into distinct numeric coordinate owners; uncertain zero cancellation is refused, not silently removed. The source structure is never altered.
- Actual role lengths, requested bytes, allocation capacities, distinct input bytes, owner IDs and paid work are recorded. Two temporary stamp roles are released before atomic publication of three F/error/J value owners and, when needed, two compact coordinate owners. Failures use typed diagnostics, and do not commit a partial result.
- The operation is general across the supported static linear devices but is neither a rank test nor a numeric solve. Source-changing topology, arbitrary nonlinear devices, dynamic storage history, universal DAE/events, automatic Newton convergence, and MATLAB/Simulink equivalence are outside this slice.

## Public regression

Run the public test with the current native resource feature union:

```sh
cargo test --locked --offline --release --lib native_mna_evaluation_public_smoke -- --test-threads=1
cargo test --locked --offline --release --lib native_mna_evaluation_public_diagonal_100000 -- --test-threads=1 --nocapture
```

The small public smoke evaluates a single 2 Ω resistor to ground at x=2 V, obtaining F=1 A, J=0.5 S and zero stamp-summation error; the second example removes a canceled Jacobian slot while preserving its nonzero independently authored residual. The new public deterministic 100,000-node case uses true records, one 2 Ω resistor per node, nonconstant dyadic x, and a 64 MiB explicit logical resident budget. It checks every F, stamp-sum error, J, pointer and row, input/coordinate owner identity, actual allocation and release, and authorized work. It has no timing threshold. The actual optimized public scale test passed. The logical budget is not process RSS or a universal capacity prediction.

Actual Linux O3 independently verified mathematical evaluation passed all
3 groups, 49 source-free cases (40 successful, 9 expected refusals),
including actual diagonal and one-column evaluation at 100,000 nodes.
The five independent resource groups passed, including seven real role
shapes, exact resident/slot/capacity boundaries, all small paid cancellation
cuts, actual same-owner x/parameter alias, and direct separate canonical
validation. One original detached authority fixture failed before evaluation
because two real jobs exceeded its one-worker context; the separately
corrected dual-job fixture has two workers and preserved every expected
evaluation/receipt/refusal. The original failed log remains evidence.

Both public O3 tests passed. The genuine 100,000-node diagonal evaluation
has 100,000 numeric nonzeros, true borrowed coordinates, two 3,200,000-byte
stamp buffers and three 800,000-byte final owners; reported numeric resident
peak 16,000,008 bytes, paid 29,503,094 / authorized 29,500,000. A separate
true wide-one-column evaluation retained 100,000 numeric nonzeros and the
same actual role capacities; paid 55,103,157. All are logical resource
observations and mathematical verification, *not* process RSS or timing.
Previous native DC, symbolic structure and protected physical gates passed,
including separately rerun actual synthetic 100,003-node DC numerical solve
(max error 3.55e-15); prior 117 states/105 plan raw outputs remained exact.

The 8-credit CheckJacobian action's bounded failure diagnostic may locate
at most 64 pointer comparisons plus one genuine row read only on terminal
failure. This is a defined logical credit, not a CPU-time claim or extra
unaccounted numeric scan. Complete default product quality passed 1,165 tests, zero failures and
25 explicitly ignored; 49/49 acceptance, strict Clippy and actual offline
WASM/Node (FFT17, 8,074 bitwise components, zero network) passed.
This tests existing offline transport; N0b is a native Rust host API,
not a claim of a new WASM/desktop evaluation UI. Expanded product quality passed 1,199 tests, zero failures and
25 explicitly ignored; expanded and no-default strict Clippy passed.
Remote CI for this increment is pending at publication. No MATLAB speed or accuracy comparison is asserted.

## 中文说明

新增原生 Rust 宿主接口 `JobBudgetV1::evaluate_native_mna_v1(&structure, &x, &cancel)`：复用 N0a 已认证的静态 R/V/I/VCCS 源、真实元件方程及结构 CSC，对任意合法迭代向量计算残差 F(x)、非负戳累加误差上界及数值雅可比 J(x)，而非为每种电路新增特判求解器。误差上界只覆盖戳累加，不是单个器件公式的总舍入误差、解的精度或收敛证书。向量长度必须等于真实未知量数；接地是端子而不是向量项，独立电压源的支路未知量保留。

返回实际残差、误差、J 数值、列指针与行索引；保留非零的全部结构触点时，数值 J 直接借用原结构的行列所有者。若部分戳精确抵消为零，则构建独立紧凑数值 CSC，原结构不变；不确定零抵消拒绝。独立 `canonical_csc` 校验需另行付费。真实资源收据列出逻辑长度、请求/实际容量、输入所有者、输出所有者及工作量；临时戳释放后原子提交三个数值所有者，必要时附加两个紧凑坐标所有者，失败不发布部分结果。

公开小算例以 2 Ω 电阻、2 V 迭代为例，F=1 A、J=0.5 S、戳累加误差 0；另验证 J 精确抵消但 F 不为零。新增公开十万节点真实对角评价回归：每节点 2 Ω 接地，非恒定二进制分数 x，显式 64 MiB 逻辑驻留预算，逐项检查 F=x/2、误差 0、J=0.5、全部行列坐标和真实资源；不设时间门槛。实际 O3 新公开测试通过。逻辑驻留不等于实际进程 RSS；无任意硬件规模保证。

实际 Linux O3 独立数学3组/49项（40成功、9明确拒绝）、资源5组和公开2项通过。十万节点对角真实F/J计算逻辑驻留峰值16,000,008字节，预付29,503,094/授权29,500,000；宽单列真实评价预付55,103,157。两种均无稠密矩阵。原双任务权限测试因worker1在进入求值前拒绝，独立修正为上下文2且原期望不变后通过；完整默认1165/0/25、49/49验收、严格Clippy及真实离线WASM/Node通过；扩展1199/0/25及严格扩展/无默认Clippy通过，本次远端待核验。当前仅静态线性方程评价，不是秩判定、数值求解、任意非线性、通用 DAE/事件或 MATLAB 对等与性能声明。
