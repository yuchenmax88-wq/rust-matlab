# NV-A03-01b · Bounded typed host binding and two-case replay

## Contract

With the opt-in `runtime-foundation-experimental` feature, the Rust host
facade exposes immutable opaque handles, declared input type/shape/backing
constraints, and reusable host plans. It reuses the existing typed v6
sparse and v7 branch compiler/VM; the plan is compiled from declarations,
not captured seed values. A native sparse matrix-vector result is passed
to a separately compiled branch plan through the same immutable handle
and backing. The generic opaque path uses one named edge and exactly two
cases; each phase stages its own output, and the complete pair returns
only after successful preflight, execution, and commit. Cancellation is
cooperative, and a failed second case returns no first-case result.
Inputs and previous results remain unchanged.

Two or more stages can share backing without copying the numerical payload
at the handoff. This does **not** mean that COW or GEMM allocate nothing.
The public example uses an explicit COW edit and real GEMM on the selected
branch, with immutable inputs. A separate evidence request is stricter
than the opaque execution path: it verifies that named result roles
actually come from the claimed operations and fails closed if identity
proofs or roles do not match. No internal pointer addresses are emitted.

## Reproduce the synthetic witness

```sh
cargo build --locked --offline --release --features runtime-foundation-experimental --example typed_replay
python -I -B validation/runtime-typed-replay.py target/release/examples/typed_replay
cargo test --locked --offline --features runtime-foundation-experimental --lib runtime_a03b
```

On Windows the example executable ends in `.exe`. The example is not a
new `ruat` CLI dialect or stable persistence format.

The two nonidentity sparse transforms give Y=[1,28,+0] and
Y=[14,-4,-4]. The finite predicates -2 and 3 choose different arms.
COW and multiplication give D=[+0,-56,+0] and D=[42,21,-12].
Both stages are compiled once and each is executed twice.

| Conservative resource contract (public example) | Value |
| --- | ---: |
| Combined numeric backing admission | 816 B |
| Combined abstract work | 1,005,546 |
| Payload bound, example / opaque handles | 28,649 B / 19,849 B |
| Response bound | 8,800 B |
| Observed tagged numeric backing peak | 680 B |
| Numeric payload copy at typed stage handoff | 0 B |
| Kernels started (two cases) | 10 |

The public numerical backing checkpoints are 312, 448, 496, 632, 680 bytes.
Resource limits count retained numeric backing and a conservative abstract
work/payload estimate, not RSS, actual CPU time or throughput. Exact
admission and one-unit-short refusals are exercised in the Rust host tests.
The public Python standard-library oracle checks two actual complete
example records, 32 exact dense raw words, six CSC digests, identity and
ownership receipts, 24 corrupted records and three malformed-JSON controls.
Corrupted-record tests are not actual resource-limit invocations.
On Linux, independent execution independently reproduced all 7 synthetic
pairs (14 cases, including six withheld pairs) and 5 private test-only
assertion groups, with exact resource cap, one-short rejection, reuse,
identity, rollback, and adversarial role checks. Six prior CLI records
were byte-identical on the rebuilt release. No withheld fixture data is
published. Platform-wide qualification is tracked in CI.

This is a bounded research slice (finite rank-two F64 and native sparse
COO/CSC, one typed edge, two cases), not a general graph engine, full
language, arbitrary file import, stable host ABI, OS signal interruption
or MATLAB compatibility/performance claim. The default build and prior
CLI versions remain independent.

## 中文说明

NV-A03-01b 是显式开启的 Rust 宿主实验接口。计划按声明的输入名称、类型、
形状和 backing 约束编译，不捕获第一次输入的数据；原生稀疏计算产生的
Y 通过相同不可变句柄、相同 backing 直接交给共享分支虚拟机，不转换为文件、
旧矩阵或字符串。两份计划各编译一次、各执行两次，两个案例整体预检、事务
提交，第二个案例失败或协作取消时不会发布第一个案例的部分结果。

真实合成算例使用不同的非单位稀疏矩阵，计算得到 Y=[1,28,+0] 与
[14,-4,-4]；两个有限标量使不同分支执行，并真实进行 COW 和 GEMM，
得到 D=[+0,-56,+0] 与 [42,21,-12]。阶段间数值零复制不等于算法无内存
分配。公开证据接口先检查角色绑定对应真正的运算，并检查真实句柄和
backing 身份；失败不输出成功记录，不公开指针地址。

本例保守数值 backing 准入 816 B，抽象工作量 1,005,546，示例/不序列化
句柄负载上界分别为 28,649/19,849 B；响应上限 8,800 B，已跟踪的数值
backing 峰值 680 B 边界不代表实际 RSS 或速度。阶段传递数值复制 0 B。
Rust 测试覆盖真实资源边界、取消/回滚；公开 Python 复跑真实示例、
逐位数值、CSC 摘要、所有权证据和损坏记录拒绝。独立 Linux 实际核验 7 组/14 案例（含六组留出合成案例），
5 项内部验证组全部通过；六份旧 CLI 原始输出逐字节相同。命令见上文。

仅有限二维 F64、原生稀疏、一个具名边、两个原子案例的实验切片。无新
CLI 方言、文件格式、通用图执行器、任意 MATLAB 语法、正式版或性能宣称。
