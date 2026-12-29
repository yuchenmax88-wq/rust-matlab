# Native ordinary F64 binary arithmetic — C3b

C3b extends the same verified native calculation, REPL and Workbench VM that
C3a introduced. The previous RC package is unchanged. This scoped Linux O3
source checkpoint passed 97 independent fresh cases, 2 persistent sessions
(12 records), 7 actual optimized resource groups including 18 real chunk
cancellation cuts, and full offline quality. It is not a stable release or a
claim of complete MATLAB compatibility.

```text
A=[1,2;3,4];
B=[10;20];
Y=(A+B).*2;
Z=A*[2;3];
```

The finite-F64 operations `+`, `-`, `.*`, `./` share one checked binary
operation and column-major leading-axis singleton expansion. Rank-zero
scalars and [1,1] scalars multiply with `*` through that operation, while
two nonscalars use the existing rank-two GEMM; `gemm_f64` remains explicit.
Missing trailing axes act as singleton dimensions, zero and one yield zero,
and shape mismatch is rejected. A resulting empty array has a real tracked
owner but accesses no numeric lanes. Parentheses group and product operators
bind before sum operators. Each tier evaluates left-to-right. Matrix literal
cells remain numeric literals separated by whitespace/comma/row semicolon.
Division by zero or another nonfinite outcome refuses at its actual logical
lane; no partial output or persistent state publication.

The binary result is a single fresh tracked numerical owner, with no implicit
source materialization. Actual allocation capacity and two source pins plus
the output pin are accounted through the shared job ledger. Logical binary
work is (2r+5)N for output rank r and logical count N, paid directly before
each chunk of at most 256 lanes. Numeric data created by this operation
does not spend external payload. This is a resource tariff, not a physical
time or process-RSS claim. Native large arrays remain limited by actual
admitted resources and addressability, not a new tiny numerical limit.

This is not full MATLAB syntax. General unary variable expressions, /,
powers, indexing/COW assignment, arbitrary MATLAB scripts, complex/F32
and sparse arithmetic are outside this first slice. The explicit bounded
NVCOO quarantine remains separate; no retry of a refused native expression
in an old evaluator.

Public reproducible smoke:

```sh
python -I -B validation/native-binary/public-smoke.py target/release/ruat
```

## 中文

C3b 在 C3a 同一套原生编译器、值模型、VM 和真实资源账本上增加
有限 F64 中缀算术，不创建第二套解释器。支持加减、逐元素乘除、括号及
从首轴对齐的单例广播；标量与非标量的 `*` 分派至同一逐元素内核，两
个非标量沿用受检二维矩阵乘法。维度不兼容、除零和非有限结果明确拒绝。
空数组仍有真实所有者，不读取数值；切片或广播视图无需先复制为稠密数组。
新结果的实际容量、两个输入 pin 和一个输出 pin 都由账本计量。工作量
(2r+5)N 是逻辑计量，不代表物理运行时间。尚不包括完整 MATLAB 语言、
变量一元运算、矩阵除法、幂、索引写入及稀疏/复数算术；不回退旧引擎。
实际 Linux O3 独立验收97/97单次用例及2会话12记录；真实资源7/7组（18个分块取消切点）及完整离线门禁通过。该源码检查点不是正式稳定版本，不宣称 MATLAB 等价或性能优势。
