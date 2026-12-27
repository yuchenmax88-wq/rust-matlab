# NV-A03-01c · Bounded structured repeat

## Contract

The opt-in `runtime-foundation-experimental` Rust host interface exposes
an opaque reusable repeat plan and uses the existing typed compiler,
region verifier and numeric VM. It compiles once from declared input
types and shape/backing capabilities; there is no source unrolling or
second numeric interpreter.

One structured `repeat(N,MAX)` region with pre and post regions is
admitted. N is a separately declared read-only finite binary64 scalar
whose exact integer value lies in [0,MAX]; +/-0 both execute zero
iterations. MAX is an explicit canonical decimal source token, at most
64 for this experiment. The body must be nonempty, use only preexisting
loop-carried names with identical type/shape on assignment and at the
backedge, and may not rebind N. The body is verified even for zero
iterations. A distinct alias of N obeys immutable value and copy-on-write
semantics; editing that alias cannot change the actual count.

The declared carry backing caps are closed monotonically over the
verified region metadata. A column view can change the full parent
backing without changing the logical shape. Whole-parent capacity is
charged. Before executing any kernel, the job admits conservative
resources at MAX, even for N=0. The actual region live set counts
simultaneously retained backing, inputs, pins and literals; the old
generated buffers are released when no live alias needs them. A failure
or cooperative cancellation discards staged results rather than
publishing a partial iteration.

An opaque plan is not a persistent or externally loadable IR. Its
semantic checks reject the tested forged count/control, shape, type,
profile, span and carry-capability violations; a complete source-to-IR
authenticity contract for arbitrary externally supplied/resealed IR
remains a separate gate before persistence or untrusted IR import.

## Reproduce

```sh
cargo build --locked --offline --release --features runtime-foundation-experimental --example typed_repeat
python -I -B validation/runtime-typed-repeat.py target/release/examples/typed_repeat
cargo test --locked --offline --features runtime-foundation-experimental --lib runtime_a03c
```

On Windows the example executable ends in `.exe`. The independent
public example compiles one plan and runs three distinct transactions:

```text
Initial=X;
repeat(N,4)
X=gemm_f64(A,X);
end
Y=X;
```

A=[[0.5,0.25],[0,0.5]]. From X=[4,8], three iterations give [2,1],
four give [1.25,0.5]. The zero-trip case retains its original [8,4] and
the same backing. Initial input identity and values remain unchanged.

| Actual synthetic witness | N=0 | N=3 | N=4 |
| --- | ---: | ---: | ---: |
| MAX numeric-backing admission (B) | 120 B | 120 B | 120 B |
| MAX abstract work (W) | 443 | 443 | 443 |
| MAX opaque payload (P) | 1,224 B | 1,224 B | 1,224 B |
| Kernels started | 0 | 3 | 4 |
| Tagged numeric backing peak | 56 B | 88 B | 88 B |
| Final live numeric backing | 56 B | 72 B | 72 B |

The tagged peak stops growing after two generated buffers coexist.
The actual evidence checks plan reuse, exact bits and little-endian
SHA-256, actual backing checkpoints and register alias identity; the
public Python oracle also rejects deliberately corrupted receipt records.
Weak-reference verification witnesses check that overwritten generations
really lose their backing when no live alias retains them. Resource
bounds are conservative numerical backing and abstract work/payload,
not measured RSS, CPU time or a performance comparison. The example's
fixed response allowance is separate from the opaque host receipt.

This is not a general loop language, a stable public API, nested control
or arbitrary functions, a source-code compatibility claim, a new CLI
dialect, persisted plan, actual host OS signal interruption or a
performance claim. All old v4–v7 CLI/host routes remain independent.

## 中文说明

显式开启 `runtime-foundation-experimental` 的 Rust 宿主实验入口支持一条
有界 `repeat(N,MAX)` 控制结构。使用原有类型化编译器、区域检查与数值 VM，
从声明的名称、类型、形状和 backing 约束编译一次，同一份计划重绑不同输入。
N 是只读有限二维标量，必须是 0 到 MAX 的精确整数；MAX 属于明确的源码
控制元数据，当前实验上限 64。零次循环仍检查完整循环体。独立别名上的
写时复制不会修改原 N 的值。循环传值名称、类型、形状保持一致，列视图
可以保留完整父 backing，静态闭包和实际资源校验覆盖这种增长。

在实际运算前按 MAX 保守核算数值 backing、抽象工作量和负载。循环期间仅
保留存活引用，旧代结果不被引用时释放；有合法别名仍活着则继续保留。
取消或数值溢出时整体回滚，保留原来调用者的值和先前独立成功结果。

公开算例为二状态离散系统，0 次时原值 [8,4] 保持同一 backing，3 次得
[2,1]、4 次得 [1.25,0.5]，实际峰值分别 56/88/88 B，末端存活
56/72/72 B，而最大次数的保守数值 backing 准入均为 120 B、工作量 443、
不序列化负载 1,224 B。它不代表实测 RSS 或速度。

未来持久化和外部加载 IR 必须增加完整的源码到 IR 真实性证明。当前只
承诺经实测的内部伪造控制/类型/形状/边界等拒绝，不代表任意重封印的
合法形状却篡改语义的私有 IR 已被证明等价。没有新 CLI 或文件方言、通用
循环/函数、MATLAB 兼容全面完成或性能声明。复跑命令见上文。
