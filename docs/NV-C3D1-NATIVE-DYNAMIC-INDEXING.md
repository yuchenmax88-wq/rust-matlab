# Native dynamic scalar indexed reads (C3d1)

[English](#scope) · [简体中文](#中文说明) · [Typed calculation](TYPED-CALC.md)

## Scope

The default native typed calc, persistent REPL and Workbench now share
evaluated scalar reads: A(i), A(i+1), A(i,j), A(end,i). The existing parser,
typed compiler, register VM and resource ledger are reused inside bounded
repeat, if and lexical functions. No interpretation of new source at each
iteration or alternative numerical runtime is needed.

Selectors are one-based and column-major. One selector reads a logical
linear element and produces shape [1,1]; exact source rank (at least two)
scalar selectors produce [1;rank], retaining all axes. Each evaluated
selector must be exactly one logical finite F64 value; rank zero and
singleton shapes of rank 1–8 are accepted, including a noncanonical
single-element view with nonzero backing offset. The value must be an
exactly represented positive integer below 2^64 and within the true u64
extent. There is no artificial 2^53 cutoff, but decimal values that a
binary64 number cannot represent are not distinct selectable values.

When a dynamic selector is used, other selectors must also be scalar
(raw decimal integer, standalone end, or an evaluated scalar). Combining
it with a colon or range is explicitly unsupported. Dynamic indexed
assignment, variable-size ranges, resizing, deletion and arbitrary
MATLAB-language compatibility are not added. Entirely static affine
selections are still zero-copy views.

A dynamic read produces a separate canonical one-word tracked F64 owner,
not a data-dependent view or a copy of the whole source. Negative zero
and subnormal selected words retain their bits. A source can be a
checked reversed, permuted, strided or zero-stride broadcast view. A
huge logical view need not allocate its logical size: only its actual
backing is retained. This is not a promise of unlimited dense allocation.

## Try the actual native language

Save this source as reduction.rscript and run
ruat calc reduction.rscript --result Y:

    A=[1,2;3,4];
    I=1; N=4; S=0;
    repeat(N,4);
      S=S+A(I);
      I=I+1;
    end;
    Y=S;

The four column-major values produce 10. A lexical example uses the
same compiler and runtime:

    function R=f(X,I);
      R=X(I);
    end;
    A=[1,2;3,4];
    I=2; Y=call(f,A,I);

The result is 3. The same expressions can run as native REPL script
frames or through the native Workbench source route. Output JSON schema
3 records dynamic_index_calls and dynamic_selector_reads, which count
completed executed operations and selector reads of the successful
transaction; static-only operations and observation commands record zero.
The counters use checked u128 arithmetic under the actual paid-work bound:
up to eight scalar selector reads can belong to one read kernel, so a u64
kernel limit does not by itself prove a u64 selector-count limit. This
changes neither the public JSON integer semantics nor the numerical cap.

## Resource and error boundary

Selectors are read one at a time from genuine same-job pins using their
actual physical offset. Each selector of rank r pays r+4 logical work
credits before its numerical read. After successful validation the one
selected output word uses the shared paid gather allocator, with
source-rank+3 credits for linear addressing or 2*source-rank+3 for
multi-axis addressing; ordinary expression and presentation work is
separately charged. Actual allocator capacity, source and result owner
lifetimes, cancellation, context limits and rollback remain authoritative.
This is a logical work policy, not a CPU-time measurement.

Invalid selector type, mixed colon/range or arity is diagnosed during
compilation; invalid evaluated numeric domains use
R_NATIVE_INDEX_DYNAMIC_VALUE, and a positive represented integer outside
the extent uses R_ND_INDEX at the selector span. The numeric refusal
records the actual raw bits and zero-based selector ordinal. Earlier
expression failures retain their own diagnostic and span. A failed
selector does not read the source data or allocate its one-word result;
prior actual work is not fabricated or refunded. A later error in a
persistent frame rolls back all staged bindings. Cold branches and
zero-trip loops are type-checked but execute no dynamic read.

## Independent actual optimized acceptance

Exact independent frozen source-free integer-coordinate and NumPy
unsigned-word oracle, Linux O3 candidate and independent debug run (all
actual case and session records byte-identical excluding executable SHA):

* 34 successful fresh cases and 20 explicit refusals; three persistent
  sessions (23 records), exact outputs, diagnostic codes/spans and actual
  successful counters. Aggregate 39 executed dynamic reads and 42
  selector reads across the recorded successful transactions, including
  four real loop reads and two lexical calls.
* Both synthetic huge logical broadcast reads (2^53+1 and u64::MAX
  extents; one actual source word) selected 7 with 24 bytes reported
  peak numeric resident and three accepted allocations (source, index,
  result). Static affine control retained its one original owner;
  source-aliased offset selector used its actual backing coordinate.
* Exact negative-zero/subnormal words, true one-word NVARRAY1 output
  (40 bytes, including 32-byte header), and atomic late persistent
  rollback checked. No process RSS or speed comparison is implied.

Independent actual optimized resource gate 6/6 passed: sequential genuine
same-owner pin generations, all 19 cancellation boundaries, real exact and
one-short resident/work/owner/admission and returned allocation capacity,
invalid selector before source read/output allocation, late persistent rollback,
rank-specific charges, huge logical broadcast, 10,001 repeat executions,
and unchanged exact 777,836-byte program metadata lease (one byte short
refuses). Strict compiled ordinary 8,192 and program shell 16,384 caps stay
unchanged. The two counter fields now use checked u128 across quote, actual
accumulation, seals and JSON, bounded by real paid work instead of a platform
pointer-width assumption.

The same exact optimized CLI also passed the two public index smokes and the
existing mathematical calc (38), stream (23), multi-GEMM (19), array (36),
session (24/109 records), dead SSA (1/7 records), control (55 and 4/19 records)
and lexical-function (62 and 6/29 records) validators. Additional actual O3
native control/function resource and old physics regression tests passed.
Complete default product quality passed 1,161 tests, zero failures and 25
explicitly ignored; 49/49 acceptance; strict default Clippy; actual offline
WASM/Node axis/reshape and 17 FFT cases (8,074 bitwise components, zero
network). This checks existing offline transport, not a dynamic-indexing
WASM GUI claim. The official O3 CLI ELF exactly matched the independently
verified candidate. Expanded product quality passed 1,195 tests, zero failures and 25
explicitly ignored; expanded and no-default strict Clippy also passed.
Remote CI is pending at publication.
No MATLAB performance or full language parity claim.

## 中文说明

C3d1 让默认原生 calc、持久 REPL 和工作台共用真正的动态标量读取：
A(i)、A(i+1)、A(i,j)、A(end,i)。有限循环、条件、词法函数复用原来的
编译器、类型化 VM 与资源账本，不逐次重新解释文本。上面的循环按
列主序读取四个元素求和得到 10，自定义函数例子读取第二个元素得 3。

一基索引，单选择器线性读返回 [1,1]，与数组秩一致的多轴标量选择器
返回各轴均为 1 的形状，不降秩。每个动态索引须为恰有一个逻辑元素
的有限 F64 值，接受秩零和秩1–8的单例形状、非规范布局的偏移标量
视图；必须是精确可表示的正整数、小于 2^64 且在真实 u64 维度内。
不设人为 2^53 截止，但 F64 不能表示的整数不能区分。

动态路径中其他选择器也必须为标量（整数、单独 end 或标量表达式），
暂不支持混合冒号/范围、动态赋值、变形、扩容/删除或任意 MATLAB
语法；纯静态仿射读取继续零复制。反转、排列、跨步或广播源视图只读取
选定的一个真实字，生成一个独立规范 F64 所有者，原始负零、次正规
数逐位保留，不隐式整数组物化。超大逻辑广播视图依然只有真实小 backing，
并非承诺无限稠密内存。

资源层逐个真实 pin 读取选择器，秩 r 每个预付 r+4 工作额度，随后共用
单字聚集分配器，线性地址为源秩+3，多轴地址为2×源秩+3，表达式和
输出费用独立。规范输出、实际分配容量、取消、回滚与原资源限额仍真实
检查。schema 3 增加成功事务的 dynamic_index_calls 和
dynamic_selector_reads；静态路径和查询观察为零。计数采用已付工作边界下
的受检 u128：一次索引核可能读取8个选择器，u64 核调用上限本身不能
证明选择器总数可放入 u64；JSON 整数语义不变，不新增数值规模限制。
编译错误保留原
选择器位置；动态数值非法为 R_NATIVE_INDEX_DYNAMIC_VALUE，正整数
越界为 R_ND_INDEX，记录实际原始位及从零开始的选择器序号；先前表达式
错误不改变诊断。非法选择器不读取源或分配结果，随后事务错误不提交
暂存绑定，已执行的工作不虚假退款，冷分支/零次循环不执行读取。

**独立 Linux O3 与 debug 验收：** 34 个成功单次、20 个拒绝、3 个持久
会话23记录，精确预期、位置/错误和计数通过；成功记录合计39次真实
动态读取、42次选择器读取，包含循环4次、函数2次。两组巨大逻辑
广播（2^53+1、u64 最大维度）仅有一个实际源字，选中7，记录峰值数值
驻留24字节、3个接受分配。静态仿射对照仍共享原所有者，偏移索引
读正确，负零/次正规值逐位保留，一字 NVARRAY1 文件40字节，晚期
事务回滚通过。O3与debug实际记录逐项一致（仅二进制SHA不同）；O3资源6/6、全部19个取消边界、真实容量与元数据精确/少一字节、10001次循环均通过；旧真实CLI12项验证入口通过；完整默认1161/0/25、49/49、严格Clippy及真实离线WASM/Node通过；扩展1195/0/25、严格扩展/无默认Clippy通过；本次远端CI待核验；非 RSS
测量或 MATLAB 性能、全面语言兼容结论。
