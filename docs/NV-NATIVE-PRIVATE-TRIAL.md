# Shared private audited trial transaction (T2c2a)

[English](#scope) · [简体中文](#中文说明) · [Nonuniform BDF2](NV-NATIVE-NONUNIFORM-BDF2.md)

## Scope

The linear native RLC implicit path now separates the real numerical
solution and physical audit from the actual state publication boundary.
The existing prescribed-step entrypoint delegates through this same
private acceptance transaction. The ordinary GMRES and native Initial
paths have no trial decision and retain their existing behavior. There is
one real solver, one real physical audit, and no replacement solver or
copy of a committed candidate used to simulate rejection.

No adaptive time controller, error estimator, timestamp system, new
physical device, network format or public trial callback is introduced by
this change. The independent test-only checker is not a way to bypass
physical validation from the public API.

### Ordered private transaction

The authenticated old history and step plan are verified before solver
work. The existing CSC GMRES, original residual and equation refinements
produce a private candidate. The same strict physical and method-specific
energy audit must succeed first. Only then is the private decision invoked,
with the actual immutable candidate slice, audited physical receipts,
method/step plan, and genuine prior history. Neither the view nor a
rejected receipt provides a committed numerical owner.

The ability to reserve an output slot is not publication: at the decision
boundary the actual reserved output owner may exist in the ledger with an
inactive pin and an uncommitted buffer. Two no-debit health/cancellation
barriers surround the actual decision. Each successful barrier increments
its real barrier count; no work, owner or extra numeric allocation is
charged for that check. Cancellation or health failure wins even over a
deliberate rejection returned by the checker. Ordinary accepted implicit
steps pass both new barriers and then the existing final seal, scratch
release, prepare and atomic commit. The numerical arithmetic, authorized
work, actions and refill counts are unchanged by the two new barriers.
No new fallible decision or allocation follows commit.

Reject or cancellation before commit releases the actual uncommitted
numeric roles, never calls the output commit, retains irrevocably charged
work and returns an internal typed failure with genuine completed audit
information and the actual *unsealed* GMRES work prefix. It never claims a
successful solver receipt or assigns an output owner identity. The
prescribed public path has only its unconditional accepted decision; the
private test-only rejection reason is not a public facility. Actual health
failures map to the typed `TrialCheck` stage. Previous state, genuine
interval seal and plan remain valid for explicit retry; there is no
fallback or automatic method change.

### Resource design

The production private checker is a bounded borrowed callable, not a
large captured test object retained inside the engine. Late rejection
records are assembled only after the expensive numerical/audit phases;
the static metadata-role bound and true numeric leases remain enforced.
The already paid work is not refunded. This is a transaction foundation
for future adaptive time stepping: the next stage still needs independent
error-estimator, time, tolerance and retry contracts before implementation.

## Independent verification (Linux x86_64)

Optimized (O3) actual verification exercised 44 chronological implicit
steps, including 21 deliberate post-audit rejections and genuine retries
from the same authenticated history, with exact accepted candidate and
physical evidence comparisons to published reference states. All nine
resource/metadata groups passed, covering real reserved slots, ownership,
capacity, cancellation precedence, actual rejection cleanup, distinct
inputs and larger equilibrium cases. The final compiled logical metadata
role bounds were `[5712,2528,6032,5472,8160]` bytes; these are declared
role accounting bounds, not measurement of physical RSS or thread-stack
usage. The ordinary native initial and direct non-RLC solve paths were
also checked unchanged. A genuine earlier physical audit overflow at
BE `h=MAX` fails before the checker, with an actual authorized audit prefix
326, not a fabricated trial rejection.

A focused repository-native regression runs actual BE and nonuniform BDF2
rejection/retry from a synthetic one-node RC source:

    cargo test --locked --offline --lib audited_be_and_nonuniform_bdf2_rejection_reclaims_draft_and_prescribed_retry

It checks immutable prior history, actual work still charged on rejection,
no published output, and bit-identical genuine prescribed retry against the
rejected real candidate. Existing independent nonuniform references were
rerun: all 117 states and 105 implicit plans gave the exact previous
external numerical score. No claim of adaptive accuracy or arbitrary
engineering model coverage follows from these transaction tests.

Full local Linux x86_64 gates passed: 1,158 default tests / 0 failed /
25 ignored; explicit feature union (default plus native GEMM Pulp, LU condition,
and Linux resource observation) 1,192 / 0 / 25. Strict Clippy on default,
no-default and feature union, 49/49 acceptance, actual offline WASM/Node
axis/reshape and FFT bitwise checks all passed with zero network calls.
New push CI has not yet been verified. UI/browser/MATLAB performance or
adaptive timing accuracy are not implied by the local gate.

## 中文说明

本阶段只收口原生隐式求解的真实试步事务，不实现自适应步长。BE/BDF2（含指定非等步长）仍使用同一套真实 CSC GMRES、原始残差/方程修正和严格物理/能量审计；普通指定步长 API 走同一接受事务，非 RLC 的 GMRES 以及 RLC 初始化不引入试步判断。

只有已有物理审计实际成功之后，才允许内部判断读取真正的未提交候选、审计收据和认证历史。判断前后分别执行真实零工作扣款的健康/取消门禁，两次成功的门禁真实计入 barrier 数量；取消优先于拒绝或接受。接受后仍走原有最终封账、释放工作区、准备输出和原子提交，提交后不再有可失败的判断。拒绝时实际释放未提交的输出与工作区，不创建公开输出、不修改已接受状态，不退还真实已扣工作量；返回的内部证据是未封账的真实前缀，绝不伪装成成功收据。输出保留槽不是可用的已提交数值对象。

生产回调仅保留有界借用，测试观察对象位于测试外层，私有测试拒绝不成为公开 API。下一阶段才引入经过独立数学与资源验收的误差指示器、时间控制和重试策略。没有更换求解器、降低精度门槛或默默降级积分方法。

优化 O3 实测覆盖44次真实隐式步进，其中21次实际审计后拒绝并用同一真实历史重试，接受候选/物理证据与已发布独立参考完全一致。9组资源/元数据验证通过，编译期实际角色数组为 `[5712,2528,6032,5472,8160]` 字节（逻辑元数据角色容量，不等同于进程 RSS 或线程栈实测）。原117状态/105隐式计划的独立外部数值评分与前版完全一致。公开源码可用上面的 `cargo test` 命令复测单节点 RC 的两种积分方法真实拒绝与重试。

完整 Linux 门禁：默认1158/0/25、扩展1192/0/25，49/49验收，严格默认、无默认、扩展 Clippy 及实际离线 WASM/Node 位级轴向、重塑和 FFT 全通过，网络请求为零。新提交远端 CI 尚待核查。
