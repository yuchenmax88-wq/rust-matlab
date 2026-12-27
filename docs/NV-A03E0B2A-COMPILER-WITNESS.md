# NV-A03e0b2a · Original compiler-issued numeric-region witness

## Why the boundary matters

The existing numeric plan checksum binds typed descriptors, ordered
instructions and operands, literal digests, source byte spans, and
binding slots. Its structural verifier authenticates neither an author
nor the original compiler output. A private in-memory change that
keeps valid types and recomputes the old checksum could previously
pass that verifier and execute different arithmetic.

A simple public synthetic example uses two noncommuting square matrices
with logical column-major values (A=[1,0,2,1]), (B=[1,3,0,1]).
The authored `gemm_f64(A,B)` yields [7,3,2,1]; swapping the typed operand
registers while preserving their descriptors would instead yield
[1,3,2,7]. It was possible to re-seal that edited numeric plan using
the existing algorithm without changing the original source text.
A separately authored `gemm_f64(B,A)` is valid and must still execute.

## Implementation and scope

* A single consuming compiler finishing step sets the legacy seal and
  retains that original digest in private fixed-size metadata.
* Keep the existing checksum algorithm, raw source digest and byte
  equality, actual finite literal LE-byte hash verification, type and
  descriptor checks, shape and resource admission, and plan identities.
* Once the complete existing job preflight has succeeded, compare the
  original digest with the verified current seal. A mismatch is rejected
  as `R_IR_COMPILER_WITNESS` at the root span before any VM entry.
  Do not issue a replacement digest during verification or execution.
* Every static numeric region is checked, including an unselected
  branch arm, zero-iteration repeat body, and static function frames.
  Composed sparse/branch jobs validate both roots before starting even
  the producer. Existing resource, binding, count, role, edge, and
  cancellation diagnostic precedence remains in place.
* Ordinary execution and rebind do not re-lower source or duplicate
  its shared owner. The fixed-size witness is additional internal
  metadata, not included in numeric backing receipts or a new wire
  schema. No new dependency, public capability, or resource limit.

## Reproduction

```sh
cargo test --locked --offline --lib runtime_a03e0b2a
cargo test --locked --offline --features runtime-foundation-experimental --lib runtime_a03e0b2a
```

The tests check the noncommuting example, valid-but-altered alias,
column, COW edit, actual signed-zero literal with recomputed byte hash,
and in-source span, along with inactive legacy/native branch arms,
sparse alias/prior-held bounds, zero-trip repeats, function frames,
and two-stage jobs. They use actual VM-entry and compiler-issued
counters as well as the existing transactional checks. Ordinary
positive programs and the separately authored swapped example
remain valid. A malformed legacy seal or literal still reports its
existing diagnostic rather than the new witness error.

## Trust boundary

This is a narrow internal consistency witness, not proof that the
compiler implements arbitrary source-language semantics correctly.
A different entire valid region bearing its own issued digest,
modified control-flow targets/call metadata, or a changed original
witness itself lies outside this check. Cross-region/control
correspondence and a comparator against independently trusted source
are subsequent architecture gates. There is no external executable
IR importer, author authentication, persistence guarantee, or
MATLAB compatibility/performance claim. The RC is unchanged.

## 中文说明

旧数值计划摘要能检查类型、形状、操作数、字面量摘要、位置及绑定等结构，
但在私有内存中修改合法类型的 IR 并重新生成旧摘要后，旧验证可能仍让错误
运算通过。例如两个不可交换的 2×2 整数矩阵，源码原顺序得到列主序
[7,3,2,1]，修改操作数顺序却得到 [1,3,2,7]；通过重新编译真实交换顺序的
源码得到后者则完全合法。

本阶段在编译完成时保存原始数值摘要。运行时先完成旧结构、类型、资源和
任务预检，再检查首次签发的凭据；不同即在进入计算核前给出
`R_IR_COMPILER_WITNESS`，不生成部分结果。覆盖未执行分支、零次循环的
循环体、函数静态数值区段以及组合任务两个计划，后者必须在首个生产者
计算前检查。原始字节、计划 ID、旧数值与资源回执、正常重放及公开协议
保持；无需重新降低源码，也不额外复制共享源码。

该凭据只核验数值区域的首次签发完整性，不构成作者认证、完整源码语义
等价证明或外部持久化 IR 的安全执行许可。整个合法已签发区域的替换、
跨区控制流及调用绑定等仍需后续单独验证。本阶段不宣称 MATLAB 速度
或兼容性优势，不改变 RC。
