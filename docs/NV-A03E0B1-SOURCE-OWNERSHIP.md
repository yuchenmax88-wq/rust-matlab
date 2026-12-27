# NV-A03e0b1 · Shared immutable source ownership (internal refactor)

The previous compiled control envelopes retained a full copy of the same
source text at every static numeric region. Each independent compilation
now owns exactly one immutable raw source payload (`Arc<str>`); the
numeric plan and all static regions share that owner. Linear plans,
branch pre/yes/no/post regions, repeat pre/body/post regions and reachable
function regions use the same ownership path. Callers may drop or modify
their original input strings after compilation without changing the plan.
Independent compilations of identical source retain independent owners.

The existing byte content, source digest, absolute byte spans, plan
identities, numeric VM, validation, resource limits and receipts remain
unchanged. No global source cache or pointer-based admission is used:
identically encoded independently allocated source remains valid wherever
the previous byte equality admitted it. LF and CRLF are not normalized.
No additional lowering or full-text ownership creation occurs when an
opaque compiled plan is executed with another compatible input.

## Exact payload ownership witness

Use synthetic ASCII sources of exactly 131,072 bytes, including comments
and line endings. Compare actual source payload pointer identities and
lengths in live plans; the metric is distinct retained source text bytes,
not allocator overhead, total program memory, peak RSS or timing.

| Representative near-limit compiled job | Previous retained source payload | Shared payload |
| --- | ---: | ---: |
| Branch parent + four static regions | 655,360 B | 131,072 B |
| Repeat parent + three static regions | 524,288 B | 131,072 B |
| Function parent + five static regions | 786,432 B | 131,072 B |

These specific jobs retain five, four and six owners respectively in the
old implementation. Each new job has one text allocation, with shared
references. The underlying matrix allocations, typed registers and
resource budgets are not counted as source text.

Reproduce the focused verifier:

```sh
cargo test --locked --offline --features runtime-foundation-experimental --lib runtime_a03e0b1
cargo test --locked --offline --lib runtime_a03e0b1
```

Tests cover raw digest and region spans, shared and independent allocation
identity, caller-string lifetime, Weak reclamation, over-limit/invalid
source rejection, repeated execution and existing byte-content checks.
Existing public validation scripts remain the wire-level compatibility
gates. This is not a new API, external IR format, source-authentication
mechanism, larger public limit or claim about MATLAB performance.
The next step is a compile-issued semantic correspondence witness and a
trusted source-recompile comparator before any untrusted IR import.

## 中文说明

本次只解决重复源码分配，不增加语言功能。每次独立编译保存一份不可变
原始源码，线性计划及分支、循环、函数中的静态区段共用；原始字节、SHA、
绝对源码位置、计划 ID、旧输出及数值预算不变。LF/CRLF 不归一化，
独立编译仍各自拥有源码，不使用全局缓存或指针身份作为准入条件。

合成 128 KiB 源码案例中，分支 5 份、循环 4 份、函数 6 份旧源码载荷
均收口为 1 份。此处测的是实际存活源码文本，不是整个进程的 RSS 或
速度。下一阶段建立源码到 IR 的语义对应，仍不引入可加载执行 IR。
RC 不变。
