# NV-A03-01d · Native function call frames (experimental)

## Contract

The opt-in Rust host API exposes opaque `FunctionPlan::compile` and
`execute_functions`. Function declarations precede the top-level statements.
A direct call occupies the entire assignment RHS, `Y=call(step,A,X)`.
The callee is a static name in a distinct function namespace; its arguments
are ordered, previously bound names. A function has one explicit result
and a fixed ordered rank-2 finite F64 descriptor signature. This first
slice admits at most two reachable definitions, depth two, 64 expanded
call occurrences, and no recursion, closures, dynamic dispatch, nested
control constructs or ambient captures.

The compiler lowers each unique, nonempty ordinary region once using
the existing v7 typed compiler and numeric VM. It verifies a direct
acyclic call graph before computing per-occurrence resource metadata.
There is no executable source inlining, separate numerical interpreter,
or recompile per call. A child frame begins with only declared formal
bindings; local writes/rebindings obey immutable typed values and COW.
The single named result transfers by Arc identity to the caller. All
other locals are dropped on return. A column view retains its real
parent allocation and offset; different parent capacities at different
call sites sharing a descriptor are checked separately.

Whole-job admission includes unique ingress/pins/literals and conservative
generated backing, bounded expanded region work/payload, call-formal and
return binding costs, and caller boundary checks. The observed live set
uses actual simultaneous unique backing across all active frame maps and
live VM registers, not a cumulative allocation ledger or process RSS.
The whole top-level program commits atomically; cooperative cancellation
or a late numeric failure discards all staged bindings. Call start, region,
return and commit checkpoints carry source diagnostics and actual prefix
counts.

## Reproduce the public witness

```rust
function R=step(M,S)
Keep=S;
S=cow_set_f64(S,2,1,-0);
R=gemm_f64(M,S);
end
function R=twice(M,S)
T=call(step,M,S);
R=call(step,M,T);
end
Saved=X;
Y=call(twice,A,X);
```

The host example compiles once and executes twice. For
`A=[0.5,0.25;0,0.5]`, the two input columns `[8;4]` and `[4;8]`
produce `[2;+0]` and `[1;+0]` respectively while Saved and X retain
the original input handle. The example exposes raw binary64 words,
content SHA-256, actual alias/backing identity relations and receipts;
it does not expose numeric frame histories or process addresses.

| Quantity | Observed / admitted public value |
|---|---:|
| Unique compiled numerical regions / function definitions | 2 / 2 |
| Call occurrences / maximum depth | 3 / 2 |
| Numeric kernels | 4 |
| Conservative numeric backing B | 112 bytes |
| Logical work W / payload P / opaque response R | 500 / 1040 bytes / 0 |
| Entry / return live backing | 48, 48, 64 / 64, 80, 64 bytes |
| Actual accounted peak / final live backing | 96 / 64 bytes |
| Generated backing / COW copied / GEMM input copied | 64 / 32 / 0 bytes |
| Frame / return numeric-copy bytes | 0 / 0 |

```sh
cargo build --locked --offline --release --features runtime-foundation-experimental --example typed_functions
python -I -B validation/runtime-typed-functions.py target/release/examples/typed_functions
```

Use `.exe` on Windows. The independent public checker reconstructs the
two results and all resource/identity fields, repeats the actual executable
and compares raw bytes, and rejects deliberately altered records. Its
`--self-test` is synthetic and does not execute Rust. Real cap refusals,
rollback, signed-zero view returns, and weak-reference frame reclamation
are checked in native Rust tests. Both old API/dialects and default
feature behavior are unchanged.

## Boundaries

This is not general function semantics or MATLAB language compatibility.
No persisted or externally loadable IR is admitted, and no new CLI or
workspace/file schema is introduced. Source control metadata, target and
argument order, return slot and per-occurrence backing guards are checked
against parsed source and typed regions; the complete semantic equivalence
of arbitrary malicious but well-typed private re-sealed numeric IR to
source remains a separate requirement before persistence/untrusted IR.
The storage counters concern actual backing identity and a logical budget,
not an RSS, large-scale performance or MATLAB benchmark claim.
The existing RC tag and downloads are unchanged.

## 中文说明

本阶段是原生执行引擎的函数调用底座：显式函数声明、静态有向无环调用图、
两个可达函数、两层调用帧及最多 64 个展开调用发生点。函数数值区段共用
现有 v7 编译器和 VM，只编译一次；不同调用点按声明的实际背板容量分别
预检。局部作用域只含传入的形参及局部赋值，没有隐式捕获；返回单个不可变
句柄，不复制数值，其他局部及失去真实引用的中间缓冲释放。整个顶层事务
失败不提交部分结果。

公开算例两次执行的工作预算为 500、逻辑载荷 1040 B、保守 backing 112 B；
实际 backing 峰值 96 B，最终 64 B；四个数值内核、三次调用、函数帧与返回
数值载荷复制均为 0。上述量为有界实验计量，而非 RSS 或运行速度。
复跑命令与验收口径见上文；完整 MATLAB 语言、任意递归及持久化 IR 尚未实现。
默认程序、旧 CLI/文件协议及已发布 RC 不变。
