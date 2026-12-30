# Direct native host stack architecture (N2d3a)

[English](#why-this-change) · [简体中文](#中文说明) · [Native text input](NV-NATIVE-PHYSICS-TEXT.md)

## Why this change

The native scheduled physical solver is available through its synchronous Rust
library API and CLI. N2d2b addressed the observed Windows debug CLI stack
overflow with a single explicit worker stack. That worker was a host
portability arrangement, not a fix for the inherited direct-library stack
pressure. An embedding application supplies its own writer and calling thread.
N2d3a improves the common library runtime itself without silently spawning a
worker or altering the numerical problem.

The same source, structure, drive program, schedule and genuine current-state
predictor enter the same native solver. Private execution carries small stop
results and saves one actual complete public diagnostic at the genuine failure
boundary, rather than repeatedly moving a large public lower-error result
through every host operation. Initial accept-and-emit and each subsequent
pull-and-emit use their genuine receipts only while needed, retire real old
states after output, and preserve the exact success/failure chronology. The
footer is emitted only after genuine completion. Public Rust signatures and
error variants, numeric and resource behavior, text/binary grammar, and the
CLI worker remain unchanged; the host metadata quote explicitly accounts for
the actual inline failure object and phase roles.

## Direct calls and compatibility

The library still accepts a caller-owned `Write` and cancellation flag, uses
the caller’s thread and returns a genuine typed receipt/error. There is no
new `Send` requirement on the writer, hidden worker, second solver, duplicated
state, extra numeric job or new dependency. Resource metadata scope was
recomputed for the actual compact host and its live failure record; older
fixed host-role byte values are not treated as stable requirements. Existing
models and their output content under adequate quotas are not rewritten.

## Stack and resource evidence

Stack requests are host operating-system/ABI properties, not numerical array
limits or a guaranteed exact usable stack size. The independent direct probe
runs each real case in an isolated subprocess with a non-Send caller-owned
writer. It bypasses the CLI worker. The parent debug probe at 2 MiB succeeded
on 34 out of 56 and aborted on 22; at an ample 8 MiB all 56 matched the
independent physical and typed-error reference. The parent optimized probe
at 1 MiB passed all 56. Individual debug x86-64 ELF prologues of the old
binary/text common host reserve 1,078,328/1,082,504 B respectively; these are
per-function observations, not measured peak running stack or total RSS.

**Observed improvement:** the new debug binary and text outer common-host
prologues both subtract 29,720 B from the stack; their compact inner bodies
subtract 26,840 B (binary) and 31,000 B (text). Initial and pull helpers have
individual 35,280 B and 44,136 B subtraction respectively. These are directly
measured x86-64 ELF prologues, not an assertion of total peak stack. The new
actual direct debug probe at requested 2 MiB passes all 56 independent
cases, versus 22 real parent failures at the same requested stack. Both
new optimized 2 MiB and 1 MiB tiers pass all 56, comparing actual output and
full typed return/job snapshots to the ample parent reference. Debug 1 MiB
remains a diagnostic tier (34 passed / 22 stack-aborted): lower debug
stack work is not claimed finished.

The new host preserves actual lower residuals, receipts, failure snapshots,
owned/current/retired state identities and user writer behavior. It replaces
the wide common host with compact phases and one explicit metadata-accounted
failure slot. Actual direct stack results and platform gate outcomes are
recorded separately from compiler frame attribution; there is no general
arbitrary-low-stack guarantee.

## Clean release gate

Linux default 1,201 and expanded 1,239 tests passed (zero failures, 37
ignored each). The two new test names are the direct-stack smoke and its
isolated child harness; no previous tests were removed. Actual strict
fmt/default/disabled/expanded Clippy, 49/49 numerical acceptance, offline
WASM/Node (17 FFT vectors, 8,074 exact-bit components, no network) and six
public CLI/direct tests passed. Five independent resource groups confirmed
the real first error and retired-state drop ordering, actual inline failure
slot and fresh quote/one-short capacity. Debug and optimized actual role
vectors agree: inline failure slot 7,312 B, dedicated maximum logical host
metadata shell 37,633 B for both carriers. This is typed logical scope,
not an OS stack peak or numeric memory cap. N2d3a [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52846261172) and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52846261098) both passed.

## 中文说明

N2d2b 用显式单工作线程解决 CLI 的默认系统栈问题；N2d3a 面向真正的
Rust 库调用，清理原有共享运行器宽错误值反复复制、临时步进回执驻留等
栈占用。数值内核、真假失败、接受/输出前缀、真实资源计费和所有者
生命周期均保持不变。仅在真实失败边界保存完整公开错误及真实快照；
用紧凑内部结果推进，初始与后续单步释放真实临时回执。原库接口依然
同步使用调用者自己的线程和输出对象，不强制 Send、不隐藏新线程。

实际父版本 Debug 2MiB 直接调用 56 项中 22 项因栈溢出失败；8MiB 全部
通过。优化版父版本 1MiB 已全部通过。这是基线而非宣传。新版本实测 Debug 2MiB 56项全部通过，优化版2MiB/1MiB同样56项全部通过，
实际数值、错误、输出及完整资源快照与父版本充足栈参考一致。Debug 1MiB
仍有22项失败，仅为诊断结果，不宣称全部底层栈问题消失。本阶段的远端[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52846261172)和[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52846261098)均已通过。系统栈占用不等于模型规模或
数值常驻内存；实际资源作用域使用新测量的内部类型，不能把旧作用域字节
盲目冻结。
