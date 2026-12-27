# NV-A03e0b2b2 · Exact trusted-source correspondence (tests only)

## Purpose and known boundary

Existing in-process numeric and enclosing-control witnesses detect
modification of a compiled plan when the retained original witness
has not been replaced. They are not proof against arbitrary private
in-process replacement of both the plan and initial witnesses.
A test-only structural correspondence checker adds an independent
trusted *request* as the comparison baseline, using the same
ordinary compiler rather than another parser or numerical runtime.

Example: column-major A=[2,1,4,3], B=[3,2,1,5], original
`Y=gemm_f64(A,B);` gives [14,9,22,16]. A deliberate test-fixture
swap of the operand registers with reissued numeric AND enclosing
witnesses passes the existing in-process checks and computes
[7,9,15,23]. The new checker detects the exact operand mismatch when
compared with the original independently provided source. A real
separately authored `Y=gemm_f64(B,A);` remains valid under its own
trusted request. **The normal runtime is intentionally unchanged**:
the test-only checker is not a new execution-time security gate.

## Direct comparison

An independently supplied bounded source and compile request is
compiled normally once. Compare actual raw source, requested profile,
ordered input names and descriptors, each instruction descriptor,
operation tag, ordered operands/indexes/inline bits and source span,
and ordered binding names/register slots. Literals are examined via
their actual finite canonical lane bits, not f64 equality or a digest
substitute: negative zero and subnormal bits remain distinct.
A descriptor mismatch precedes an operation difference, which
precedes a position-only difference. All identity metadata comparison
is deferred until direct structural comparison has matched across
the entire hierarchy.

Thin adapters compare already existing representations: branches
include predicate and exact ordered roles, views include guards and
layout/backing metadata, host plans include specs and both engine
types, repeat includes control metadata, static regions and caps,
functions include sorted named frames, ordered steps, headers,
exact call sites and derived occurrence/region guards. Test input
requests use independent declared types and actual trusted session
handles where necessary, or the compiler's fixed default policy.
No new IR, production parser, runtime behavior, executable
external format, resource-limit claim or public API.

## Reproduce

```sh
cargo test --locked --offline --lib runtime_a03e0b2b2
cargo test --locked --offline --features runtime-foundation-experimental --lib runtime_a03e0b2b2
```

The tests cover exact authentic matches, independently compiled
alternate source, coherent witness reissue, signed zero/subnormal,
span, descriptor, operation/operand, binding and nested control
mismatches. Existing compiler and VM-entry counters distinguish
a newly compiled trusted reference from reusing a compiled plan.
The test comparator evaluates neither candidate nor reference.
Existing old admission, diagnostics and public outputs remain the
same. This tests deterministic correspondence to the same compiler,
not complete semantic correctness of that compiler, malicious memory
isolation, cryptographic author authentication or an untrusted IR
importer. Ordinary execution does not call the comparison; there is no
normal runtime recompile overhead. The RC remains unchanged.

## 中文说明

此前数值与外层凭据能识别保留原凭据而修改计划的情况，但无法证明任意私有
内存中连同原始凭据一起改写后的来源。测试专用对照器从独立提供的真实源码
和编译规格调用已有正常编译器，得到参照 IR，再比较逐个字段，而非仅比较
摘要。

例如 A=[2,1,4,3]、B=[3,2,1,5]（列主序），原源码 AB 得到
[14,9,22,16]，测试中交换操作数并人工生成全部一致凭据，旧运行路径仍可
得到 [7,9,15,23]；可信源码比较器在原请求下明确识别操作数不一致。
真实另写 BA 源码则在其自身可信请求下正常通过。**生产执行没有改变。**

直接比较实际位模式、类型、操作数、位置、绑定、控制角色、函数调用、
布局约束及静态资源元数据。描述符优先于操作差异，操作差异优先于仅位置
差异，所有结构都一致后才比较身份摘要。正常执行不调用该工具，也不接受
外部可执行 IR。这是有限的同编译器确定性对照，不是独立证明编译器完全
正确、外部身份认证或 MATLAB 兼容性和性能声明。RC 不变。
