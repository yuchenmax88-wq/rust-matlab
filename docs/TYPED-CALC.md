# Primary native typed calculation

English | [中文](#中文说明)

C3a makes default dense `ruat calc`, `ruat repl` and
the standalone Workbench script-run use the **same verified native typed
program**, actual tracked F64 owners and actual resource ledger. No input file
is required to construct numerical values. The historical bounded dense
default path is retired, not an alternate fallback when a source is refused.
The downloadable historical RC is unchanged. The C3a scoped Linux O3
implementation passed 85 independent fresh cases, five persistent sessions
(26 records), 24 resource/route controls, six actual optimized resource groups
with 18 real constructor chunk cancellation cuts, and an actual 2M-element
stream. This is a source checkpoint, not a new stable release.

```sh
cargo build --locked --offline --release --bin ruat
./target/release/ruat calc examples/typed-calc.rscript
./target/release/ruat calc examples/typed-calc.rscript --result Y
./target/release/ruat calc examples/typed-calc.rscript --result Y --resident-bytes 1048576
```

The default build enables the native scalable typed runtime; a build without
it explicitly refuses the dense product route, rather than redirecting it to
the historical bounded parser. The primary profile is ordinary finite F64,
not certified arithmetic or complete MATLAB syntax.

## Ordinary native FFT/IFFT

The fresh native typed `calc` accepts `fft(A)` and `ifft(A)` for canonical
finite F64 or complex128 vectors. The vector shape is preserved, and
zero and singleton lengths are supported. Other supported lengths are
powers of two, admitted using actual resource budgets rather than the
old fixed 1024-point certified path. For large vectors use native binary
input and output; the current typed FFT lane does not provide general
axis/batch transforms or arbitrary lengths. No old evaluator fallback.
[Quickstart, actual 131,072-point and independent SciPy evidence](NV-NATIVE-CALC-FFT.md).

## Source-only native dense calculation

The same source compiler accepts finite scalar and rectangular matrix
literals (column-major numerical storage), aliases, native constructors,
`scale_f64`, `gemm_f64`, N-D views and explicit materialization. The existing
verified `if lt(...)`, `repeat(N,MAX)` and lexical function declarations/
explicit `call(...)` use the same executor.

```text
A=[1,2;3,4];
B=scale_f64(A,2);
Y=gemm_f64(B,[2;3]);
Z=zeros_f64(2,1);
R=fill_f64(-0);
```

A bare numeric literal is shape [1,1]; source matrix literals preserve
row/column dimensions and exact signed finite binary64 words. A literal
allocates one genuinely tracked numerical owner at execution (work 3N,
no external payload). `fill_f64(value[,dim...])`,
`zeros_f64(dim,...)` and `ones_f64(dim,...)` produce canonical native arrays
(work N, no external payload), including genuine empty owners when any axis
is zero. Fill without an axis is rank zero, one axis is rank one, not MATLAB
square shorthand. Constructor values are numeric literals, axes exact
unsigned decimal integer tokens, rank 0–8 under the current metadata
representation. Checked shape, addressability and explicit resource
admission determine numerical capacities; no old 100k-word backing ceiling.

C3b adds native ordinary F64 arithmetic `+`, `-`, `.*`, `./`, scalar and matrix
`*`, parentheses and leading-axis singleton broadcasting. See [the tested scope](NV-C3B-NATIVE-BINARY.md). C3c1 adds [static one-based indexed reads and direct logical view presentation](NV-C3C1-NATIVE-INDEXING.md). C3c2 adds static indexed assignment with genuine COW: the RHS is evaluated once from the old environment, nonempty assignment writes one new canonical logical target owner, and empty compatible assignment preserves the original owner. Two shared backing sources are independently pinned; no numerical patch scratch. The target shape never grows or deletes elements. Scalar rank-zero/[1,1] expands, linear RHS matches selected element count, multi-index RHS matches exact selection shape. Actual C3c2 Linux O3 acceptance: 81/81 independent fresh cases, two persistent sessions/20 records and 8/8 optimized resource groups; default 1,148 and broader union 1,182 passed, 0 failed, 25 ignored. C3d1 adds [evaluated scalar indexed reads in loops and lexical functions](NV-C3D1-NATIVE-DYNAMIC-INDEXING.md); dynamic assignment/ranges, strings, arbitrary MATLAB scripts and toolboxes remain separate stages. Unsupported
source explicitly refuses; it never calls an old evaluator.

### Native indexed assignment and copy-on-write (C3c2)

The native compiler uses the same one-based static selectors for reading and
writing existing bindings. This source example updates one element without
changing the original alias:

```text
A=[1,2;3,4];
B=A;
A(2)=9;
```

Logical matrices after execution are `A=[1,2;9,4]` and
`B=[1,2;3,4]`. The equivalent two-axis assignment `A(:,2)=[9;8]`
replaces the second column. A signed range such as `A(4:-2:2)=[7;6]`
writes positions 4 and 2 in that order. RHS evaluation sees the pre-assignment
environment; an overlapping assignment such as `A(2:3)=A(1:2)` is therefore
value-semantic, not an in-place scatter.

Nonempty assignment allocates one canonical logical target (not a copy of
an entire larger view backing). The selected and unchanged output lanes each
read exactly one chosen source lane and are written once, with two actual
source pins and checked accounting. An empty compatible selection retains
the target's exact old owner and layout, while the RHS is still evaluated.
Scalar rank zero or [1,1] expands; a single linear selector accepts an RHS
with equal selected element count, and multi-axis selection requires equal
shape. The target shape cannot change. Fresh imported frozen bindings still
require an explicit mutable local alias; a failed request does not replace
persistent session bindings. Index expressions remain static; deletion,
resizing, arbitrary dynamic selectors and direct strided file export are
not implemented in this slice.

Public regression command (from the checkout, after a release build):

```sh
python -I -B validation/native-index-assignment/public-smoke.py target/release/ruat
```

**中文：** 原生索引赋值复用读取的静态一基选择器。例如上面的三行执行后，
A 为 `[1,2;9,4]`，B 仍为 `[1,2;3,4]`；列赋值
`A(:,2)=[9;8]` 替换第二列，`A(4:-2:2)=[7;6]` 按逆序写第 4、2 个
列主序元素。右值只在赋值前环境求值一次，即使右值与目标共享底层数组，
`A(2:3)=A(1:2)` 也不做原地覆盖。非空赋值仅分配一份新的规范逻辑目标，
每个目标元素仅从实际选择的源读取一次并写入一次；合规空赋值保留原所有者与布局，
但仍执行右值。标量扩展，线性索引要求元素数相同，多轴索引要求选择形状完全相同；
静态选择器必须合法且不修改目标形状。文件导入的冻结变量需先建立可变局部别名；
失败请求不改变持久工作区绑定。本阶段不支持动态选择器、扩容、删除元素和直接输出
非连续文件。Linux O3 独立81个单次用例、2个持久会话20条记录、8组实际资源测试全部通过；上方命令可独立运行公开回归。

## Explicit sparse quarantine

An explicit `--input FILE.nvcoo` still selects the finite bounded native
COO→CSC→SpMV carrier path while first-class native sparse convergence is
under development. It is never selected by inspecting dense source text or
retrying a failed native program.

```text
S=sparse_coo_f64(T);
Alias=S;
Y=spmv(Alias,X);
```

```sh
python -I -B validation/runtime-sparse-fixtures/generate.py sparse-fixtures
./target/release/ruat calc sparse-fixtures/sparse-plan.rscript --input sparse-fixtures/B-1.nvcoo --result Y
```

Omit `--result` to emit all bindings including T, X and CSC aliases.
See [the documented bounded NVCOO carrier](NV-A02-SPARSE.md). The quarantined
path remains separately validated; it is not the dense product runtime.

## Output and project safety policy

One complete schema 3 JSON record is written to stdout with
`scope:"typed-calc-v1"`, `profile:"ordinary-f64-v1"`,
`layout:"column-major"` and plan `native-dense-v1`, `native-array-v1` or
`native-control-v1` for fresh native calculation. The selected or all
variables contain shape, kind, dtype and exact hexadecimal binary64 words.
The native persistent session instead returns the last assigned descriptor;
`:get NAME` explicitly presents the numeric words. Receipts record genuine
kernel starts, allocations, resident peak, work/payload and metadata quote.
A computed record is not by itself independent numerical verification.

Errors have a structured code/stage/source-byte span, actual started-kernel
count, and input position where appropriate. Exit 0 means computed, 2
means failure, no partial variable record on compiler/runtime/admission
failure. A broken output stream cannot guarantee complete OS delivery.

The source-only defaults are **overridable project safety budgets**, not
measured hardware capacity: 256 MiB resident bytes, 2,000,000,000 logical
work credits, 256 MiB program/context metadata allowance, zero external
payload and disk, one worker. `--resident-bytes`, `--work-credits`,
`--payload-bytes` and `--metadata-bytes` may override them without the old
8 MiB dense cap. Fresh JSON is bounded at 2 MiB; Workbench's transport
preview is bounded at 4096 components and 262143 bytes. This is independent
of numerical array capacity. For large output use a selected, separately
admitted new native file destination with explicit payload and disk budgets.
Named input carriers require explicit resident, work and payload budgets.

Source framing remains 128 KiB, ASCII and bounded structural compiler
metadata. Rank 8 is the current metadata representation, not an
element-count cap. Work and metadata are logical budgets, not measured CPU
time, process RSS or automatic hardware admission. Explicit native
allocation capacity top-up and transactional state/file publication remain
authoritative.

## Intentional incompatibilities

The old positional `calc SCRIPT NEW_OUTPUT_DIR [INPUT.csv]` command and
legacy dense default syntax are not product compatibility targets. The
explicit sparse carrier remains a separate named migration path; project,
exchange, resume and historical workspace storage still have separately
documented migration work. The specialized `runtime-experimental` commands
are named engineering/verification harnesses, never a fallback calculator.

## 中文说明

C3a 中，默认稠密 `calc`、`repl` 和工作台脚本共用同一套
原生受检程序、真实 F64 所有者及资源账本。不再需要先创建二进制输入文件，
可直接写标量或矩阵字面量、别名、`fill_f64`、`zeros_f64`、`ones_f64`、
`scale_f64`、`gemm_f64` 以及已有的多维视图、条件、有限循环和词法函数。
矩阵列主序保存逐位数值；构造仅按实际资源分配，不收取外部载荷费用。

普通源代码默认资源策略为 256 MiB 驻留、20 亿逻辑工作额度、256 MiB
逻辑元数据、外部载荷和磁盘为零，均可由相应参数明确覆盖，不是硬件探测
或固定数值规模上限。JSON 展示与计算容量分开，大结果可明确选择文件流式输出。
显式 `--input FILE.nvcoo` 保留有限稀疏迁移路径，不作为稠密源码回退。
C3b 已增加限定普通 F64 中缀算术、逐元素乘除及首轴广播，[实际范围](NV-C3B-NATIVE-BINARY.md)。C3c1 已增加[静态一基索引读取与直接逻辑视图呈现](NV-C3C1-NATIVE-INDEXING.md)；C3c2 开发源码新增静态索引赋值与真实写时复制：右值在原环境只求值一次，非空赋值一次写入新逻辑目标所有者，合规空赋值保留原所有者；不扩大或删除目标维度，不隐式复制源或创建补丁数组。C3c2 的独立 Linux O3 81 个单次、20 条持久记录及8/8组资源检查已通过；C3d1 新增[动态标量读取、循环归约及词法函数](NV-C3D1-NATIVE-DYNAMIC-INDEXING.md#中文说明)，动态赋值/范围及完整 MATLAB 语法仍是后续阶段。C3a 的独立 Linux O3 验收85个单次用例、5个持久会话26记录、24项资源及入口测试、6组实际资源测试（含18个分块取消切点）以及真实200万元素流式输出均通过；该源码检查点不是正式稳定发行版。

## Historical pre-convergence acceptance evidence

The earlier bounded typed product route passed 53 actual CLI/Workbench cases
and three old backing-cap controls on its own source and artifact. Its
independent math source remains in [historical / explicit sparse reference](../validation/new-calc/README.md).
The 40 old dense default assertions no longer define the native product
contract; the 13 explicit sparse cases remain current separately named
checks. Native source constructor and route acceptance is a new gate rather
than a reinterpretation of those prior results.

## Native dense calculation (explicit resource context)

The same default native path also admits genuinely resource-backed finite binary64 dense
carriers through the same syntax parser, checked register IR and VM. No
legacy backing conversion occurs. `scale_f64` and `gemm_f64` delegate the
shared native ordinary F64 kernels; the GEMM arithmetic body is also used by
the existing ordinary typed VM. Source aliases share the same native owner.

    ruat calc script.rscript --native-input input.nvdense --resident-bytes 1600032 --work-credits 800016 --payload-bytes 800016 --result Y
    ruat calc script.rscript --native-input A=left.nvdense --native-input B=right.nvdense --resident-bytes N --work-credits W --payload-bytes P --result C

The versioned carrier is exactly 8 ASCII bytes NVDENSE1, two little-endian
u64 positive extents (rows, columns), then exactly rows×columns finite
little-endian binary64 words in column-major order. An unnamed path binds A;
repeat `--native-input NAME=PATH` for additional names. Names are existing
ASCII identifiers (up to 48 characters), sorted lexically; duplicate names
are refused. Exact identical supplied path spellings share a single imported
owner, not merely equal contents or a guessed physical file identity.
All unique headers precede shared compilation and signature verification;
no native numeric bodies are read before the verified resource quote.

Example source: `C=gemm_f64(A,B); Y=scale_f64(C,-2);`. The native profile
supports names, aliases, scale calls with literal finite F64 scalar arguments
and ordinary two-input GEMM calls, including nested calls. The same verified native profile now supports N-D metadata views and explicit materialization described below. Input names cannot
be rebound; other names can. GEMM requires matching inner extents, uses
ascending-inner separate binary64 multiplication/addition, no FMA or
reassociation, and canonical positive zero output. No automatic fallback or
claim of hardware adaptive admission. Numeric extent limits come from checked
addressability and actual resource budgets, not the historical 100k cap.

With named input carriers all three numeric budget flags are required; source-only
invocations use the independently overridable defaults above. The selected
result is optional (all bindings including input aliases are returned if omitted).
Nominal resident preflight counts unique live owners and actual allocating
literal/fill/scale/GEMM/materialize register outputs; metadata-only views add no numeric resident bytes; registers remain live in the current VM. For a
GEMM of m×k and k×n, exact work is `mk+kn+2mn+2mkn` (two finite input scans,
output initialization and final scan, and separate multiply/add). Input work
is 3N per unique import, literal 3N per dynamically constructed source word,
fill N per output, scale 4N per output, JSON N per emitted binding. Source
literal code words are admitted compiler metadata, not file ingress payload.
Known exact GEMM work prepayment is capped at its complete tariff: there is
no paid unused tail on success, while failure retains actual paid credits.
Payload is 8N per unique numeric ingress. Header and EOF sentinel are fixed
format metadata. The actual reserve rechecks resource policy, and actual
allocation capacity, not just requested length, is charged. The explicitly
quoted context metadata is separate from numeric resident bytes and bounded
JSON response allocation. The retained compiler metadata limits are source
128 KiB, inputs/names128, registers4096, binds512; this is not total process
RSS or an OS resource guarantee. File reading is chunk-prepaid and
direct into one native allocation; incomplete/extra/nonfinite input and
nonfinite arithmetic reject without delivering partial results. The file is
checked for regular type and exact length; concurrent hostile replacement is
not a supported snapshot/authentication guarantee.

JSON uses the existing schema 3 and plan native-dense-v1 (or native-array-v1 when using N-D operations/carriers), with actual
scale_calls, gemm_calls, view_calls, materialize_calls, input_owners, accepted_allocations, resident_peak_bytes, work_spent,
payload_spent, response_bound_bytes, and metadata_bytes receipt. A finite
2 MiB presentation cap is checked before numerical input; it is not an array
engine size cap. For larger numerical results, the streamed selected result file route below
is explicit, not an implicit truncation. The JSON presentation limit is not
the old 100,000-element native backing limit.

### 中文：原生稠密计算

默认构建使用同一套词法、语法、验证 IR 与 VM，允许 --native-input
载入严格的 NVDENSE1 文件：8 字节标记、两个小端 u64 行列数、按列
主序存放有限 binary64。支持重复 --native-input NAME=PATH、别名、原生标量乘法
scale_f64(A,-2) 与矩阵乘法 gemm_f64(A,B)。同一完全相同的路径拼写
只载入一个真实所有者；输入名不可重绑定。计算保持列主序与逐项普通
F64 运算，不使用融合乘加或隐式回退。三项资源预算必须显式指定，
不伪造硬件自动探测，不回退旧解释器。2 MiB JSON 展示上限独立于计算
内核容量；更大型结果可使用下文明确的文件输出方式。

## Native selected result file output (streamed)

For larger results, the same default native calculation accepts a selected
result and a new output path. Existing nonempty rank-two output defaults to the canonical NVDENSE1
carrier; explicit NVARRAY1 below supports other shapes, enabling an actual file round trip without a JSON array or an extra
full numeric buffer. All four finite budget flags are required with a named input. For source-only
output, explicit payload and disk budgets and a selected result are required;
resident and work may use or override the project defaults:

    ruat calc script.rscript --native-input in.nvdense --result Y --output out.nvdense --resident-bytes 16000000 --work-credits 10000003 --payload-bytes 16000024 --disk-bytes 8000024

With multiple inputs and GEMM, resident and numeric work follow the exact
verified-plan formulas above. For N selected output words, add 3N+3 export
work (logical word read/encode/write-digest and 3 fixed header credits).
For explicit NVARRAY1 with header h=16+8r, substitute h/8 for the three header credits.
Payload adds exact complete output h+8N bytes to unique numeric ingress (h=24 for NVDENSE1).
Disk lease is h+8N logical output bytes; it is actually reserved
through creation, writing, final publication and temporary cleanup. The lease
is released at completion, while the committed external result remains on
disk. This is not a long-lived filesystem quota, total process RSS, free-space
guarantee, or wall-clock estimate. Metadata capacity is separately quoted.

The writer reads the actual immutable native owner with a live job pin,
prepaying work and payload for bounded chunks of at most 256 words / 2048
bytes. SHA-256 is incremental over the written canonical header and words.
A small schema 3 descriptor with explicit encoding nvdense1-le-f64 or nvarray1-le-f64, exact byte length,
whole-file SHA and actual receipts is prepared before publication. No output
path, full JSON bits or numeric staging Vec is returned. The former 2 MiB
JSON-array cap still applies when --output is not supplied.

The destination must be absent (including a dangling symlink or directory).
A create_new temporary in the same directory is written, synchronized and
checked for exact length, then the complete file becomes visible via an
atomic no-replace hard-link operation. The filesystem must support this
operation; there is no rename-overwrite or copy fallback. Cancellation before
the successful link leaves no final result, and no cancellation failure is
reported after that irrevocable commit. Ordinary precommit failure removes
the temporary; an OS refusal to remove it is explicitly reported. If cleanup
fails after final publication, the result remains complete and the receipt
reports temporary_cleanup_pending instead of denying a committed result.
No adversarial concurrent path replacement, power-loss/crash durability, or
broken-stdout delivery guarantee is claimed.

### 中文：原生大型结果文件输出

同一个默认 calc 入口增加 --output 和 --disk-bytes，要求明确指定
--result 与四项有限预算。结果按真实原生数值所有者分块写为独立
NVDENSE1 文件，计算不经过 JSON 大数组，不复制完整结果。文件字节
及 SHA-256 可独立检查并供下一次 calc 直接读入。以文件系统支持的
不覆盖原子硬链接公布完整文件；路径存在即拒绝，失败不公布部分
结果，提交后不再因取消否认已完成文件。不声称任意磁盘容量、断电
持久化或全部 MATLAB 功能。


## Stateful primary typed REPL

`ruat repl` now opens the same actual tracked native session documented in
[Tracked native persistent REPL](#tracked-native-persistent-repl). The default
source-only budget policy is the same as fresh calculation, with an explicit
owner-slot policy (4224 by default) and 2 MiB response cap. Its controls are
`:get NAME`, `:describe NAME`, `:vars`, `:budget`, `:clear`, `:load`, `:save`,
and `:quit`. Source lines are framed LF/CRLF or final EOF; each request has
transactional publication. A program returns the last assigned descriptor
(plan native-repl-v1 or native-control-v1), not implicit numeric printing.

```text
ruat repl
A=[1,2;3,4];
B=A;
A=scale_f64(A,2);
Y=gemm_f64(A,B);
:get Y
:vars
:budget
:clear
:quit
```

The default payload/disk limits are zero. To use `:load`/`:save`, explicitly
provide real resource budgets. The explicit `--native-session` spelling
selects the exact same implementation and requires its full six resource
flags; it is not a second engine. No bounded Dense session fallback.

### 中文：有状态的原生交互

默认 repl 与 calc 共用真实资源账本和原生 F64 所有者，每条源代码请求
原子执行，返回最后赋值的描述符，`:get NAME` 显示完整数值，`:vars`
列出所有绑定，`:budget` 检查预算，`:clear` 清空会话绑定。`:load`、
`:save` 需要明确提供实际载荷及磁盘额度，`:quit` 退出。失败或取消不会
提交新绑定，已支付的工作按照真实账本保留，不回退历史执行引擎。

## Native N-D arrays: zero-copy views and explicit materialization

The same default verified native compiler and VM accept canonical finite F64
arrays of rank 0 through 8. This is the current fixed metadata representation
bound, not an element-count cap. Physical allocations use checked contiguous
addressability and explicit ledger budgets. Rank zero is one scalar; any zero
extent makes an empty array. Native data remain immutable.

NVARRAY1 canonical file layout (all multibyte words little endian):

| Bytes | Meaning |
|---|---|
| 0–7 | ASCII `NVARRAY1` |
| 8 | rank r, 0..8 |
| 9–15 | seven zero reserved bytes |
| 16..16+8r-1 | r unsigned 64-bit extents |
| remaining | exactly product(extents) finite binary64 words, column-major |

For rank zero the body has one word. For any zero extent it has no words.
There is no stride, offset, trailing padding or metadata sidecar in the
carrier. Named inputs auto-detect NVDENSE1 or NVARRAY1 by magic, and can mix
both. For file output choose `--native-output-format nvarray1` explicitly
with `--output` and `--result`; without that flag the existing NVDENSE1
rank-two nonempty contract is unchanged. Output format is not inferred from
filename extension. Native JSON lists the actual shape axes, including `[]`.

Example source (script parameters are one-based for axis, start, and
permutation; the host API remains zero-based):

    R=nd_slice(A,1,41,41,-1);
    P=nd_permute(R,3,1,4,2);
    B=nd_broadcast(P,79,41,2,37);
    Y=nd_materialize(B);

`nd_slice(A,axis,start,len,step)` accepts a nonzero signed stride and a
nonnegative length. `nd_permute(A,a1,...,ar)` requires a complete permutation.
`nd_broadcast(A,d1,...,dr)` permits same-rank singleton expansion and
zero strides. `nd_reshape(A,d1,...,dr)` aliases an equal-count canonical
layout; noncanonical reshape refuses. A rank-zero scalar can be shaped with
`nd_reshape(A)` (no extents). All metadata dimensions and strides are exact
decimal integer literals in checked wide integer representation, not
floating-point-rounded axis values.

View transformations share the same actual immutable Dense owner and do not
allocate or copy numeric data. The shared verified layout tracks extents,
offset, signed strides and physical backing length. `nd_materialize(A)`
explicitly creates one actual canonical F64 owner and preserves original
finite word bits including negative zero; even empty materialization has an
actual owner slot. No implicit materialization is performed. Scale, GEMM,
selected file output and raw JSON output require a full canonical owner;
GEMM additionally requires matching nonempty rank-two operands. Noncanonical
or partial selected bindings return R_ND_MATERIALIZE_REQUIRED before numeric
input. Select a canonical result or materialize explicitly.

Materialization work is (r+2)N for N output elements and rank r; the view
metadata itself adds zero numeric allocation/work. Native scale remains 4N,
input 3N per unique physical source and GEMM uses the formula above.
For NVARRAY1 file output, h=16+8r, export work 3N+h/8, disk and transfer
h+8N. JSON bound is 512 + sum(384 + name bytes + 19N), capped 2 MiB.
Actual native capacity and cancellation are checked by the same ledger;
no whole-array staging buffer is introduced. Header lengths and raw body
offsets are exact in file diagnostics. Compiler metadata retains explicit
bounded tables (including one fixed layout proof per register), not an
unlimited-memory or total-RSS guarantee.

### 中文：原生多维数组

同一个默认 calc/IR/VM 及资源账本支持 0–8 维有限 F64 数组。8 维是当前
内联元数据的表示上限，不是数值元素数量限制。NVARRAY1 文件按上述明确
格式存储列主序原始字，允许空轴和零维标量，自动识别混合 NVDENSE1
输入。使用 `--native-output-format nvarray1` 显式选择新文件格式，
不按扩展名猜测。切片、置换、广播及合法 reshape 共享同一真实所有者；
`nd_materialize` 才创建一个真实的独立数值所有者，保留原始有限位模式。
非规范或部分视图必须显式物化才能进行当前 scale/GEMM 或输出，不隐式
复制、不回退旧解释器。计算资源按实际容量与逐段工作成本审计，不宣称
超越 MATLAB 的实测性能或全部工具箱等价。

### Actual current independent N-D CLI evidence

The integrated official Linux default release executable (fat LTO, SHA256
8190ebdfd8388b03a7b97f68763140d30fd713cd62743e12955a19fa82de641b)
passed the independently frozen 35 N-D CLI controls plus 148 preceding
native/stream/GEMM/typed/REPL projections (183 total). The independent
rank-four output [2,100003,2,1] has all 400,012 actual binary64 words
checked against its independent affine reference. The emitted NVARRAY1 file
is 3,200,144 bytes; actual logical numeric resident peak 8,000,240 bytes,
work 5,800,180 and transfer 4,800,192 bytes. Three view operations, one
explicit materialization and one scale used no implicit gather. A separate
metadata-only broadcast of logical u64::MAX elements retained its original
eight-byte owner without a numeric copy; selected canonical scalar output
worked under the exact budget. Empty rank-three output uses a real
zero-byte owner and a 40-byte canonical header.

The E implementation smoke separately checked every raw word of 239,686
nonconstant rank-four output, exact one-short resident/work/transfer/disk
refusals, scalar/empty carriers, mixed NVDENSE1/NVARRAY1 reshape and GEMM,
and invalid layout refusal before poisoned numeric bodies. Current Linux
evidence is not a MATLAB speed comparison or Windows CI confirmation.

### 中文：本次实际验证

当前 Linux 官方默认优化程序独立多维 CLI35/35及先前原生/矩阵乘法/
流式输出/类型脚本/REPL148/148，共183项外部验证通过。独立真实秩4输出
[2,100003,2,1] 共400,012个原始字逐项准确，文件3,200,144字节，数值
逻辑峰8,000,240字节。三个零复制视图、一次显式物化以及一次缩放共享
现有运行时，另有逻辑u64最大值的广播元数据保留原8字节所有者而无数值
复制的实际测试。空秩3输出使用真实零字节所有者和40字节文件头。
未据此声称 MATLAB 性能优势或 Windows CI 已通过。

Current static role check on the Linux target: actual export-only ledger pin,
disk-lease and work-transfer role is 3,008 logical bytes; the complete
export frame including its 2 KiB bounded packet/header, SHA and genuine
native handle is 6,356, with 1,400 simultaneous caller bytes = 7,756 ≤ 8,192.
The separate materialization-host role plus caller is 6,472 + 1,400 = 7,872.
A whole F64 native-allocation role counted simultaneously with export was
first measured at 8,588 and rejected by the assertion. The corrected export
proof excludes only frames that cannot be live: host numeric reservation,
native Vec allocation/initialization, copy-patch preparation and owner-shell
commit receipts. An export borrows a committed owner, holds an actual disk
lease, and atomically debits transfer work/payload; it never invokes those
allocation frames. The common context/table/owner/pin/error/snapshot roles
remain counted. No resource price changed. The actual native proof-bearing
instruction record is 408 bytes (≤4096 records, 1,671,168 logical record
bytes), and input signature record 256 bytes (≤128, 32,768 logical record
bytes). These fixed representation bounds do not claim physical RSS or
allocator capacity guarantees.

Current integrated Linux full tests passed 1,075/0/22 (default) and
1,084/0/22 (the preceding combined scope: default plus
runtime-linux-resource-observation-experimental), each of 144 test groups.
Strict Clippy all-targets passed for those two scopes and no-default; fmt
passed. The broader optional all-features strict attempt stopped separately
on two pre-existing MAT5 typed style lints (chunks_exact_to_as_chunks in
src/exchange/mat5/typed.rs); that unrelated optional source was not altered,
and no all-features green claim is made.

## Tracked native persistent REPL

Both default repl and the explicit native session spelling reuse the primary native rank-N parser,
verified IR/VM, actual tracked immutable owners and ordinary F64 kernels. It
keeps one context and one binding map across requests; it does not replay a
cumulative script or fall back to the historical Workspace evaluator.

```text
ruat repl --native-session --resident-bytes 8388608 --work-credits 1000000 --payload-bytes 1048576 --disk-bytes 1048576 --owner-slots 128 --metadata-bytes 1048576
:load A data.nvarray
Alias=A;
V=nd_permute(A,2,1);
:describe V
Y=nd_materialize(V);
:save Y nvarray1 result.nvarray
:budget
:quit
```

With the explicit --native-session spelling the six resource flags are required.
Default source-only repl uses the configurable project defaults described above.
Startup can additionally take repeated `--native-input NAME=FILE` options; exact repeated file path spelling
shares one imported immutable owner. `--response-bytes` defaults to 2 MiB
(2048..2097152 inclusive). Owner slots 1..4224 bound current control metadata,
not the logical array size. Native numeric resident, work, payload and disk
limits may be zero. The engine does not claim these bounds cover total process
RSS or automatically observe hardware capacity. It uses one actual context
for the whole session; each numeric request opens a genuine short-lived job.
Work and payload expenditures accumulate even after failure or `:clear`.

Each successful program returns the last assignment descriptor (no numerical
read); all current bindings are returned by `:vars`, one by `:describe NAME`.
`kind` distinguishes dense values and views (including canonical reshapes);
`logical_elements`, `backing_elements`, actual `backing_bytes`, offset,
signed strides, canonical-owner proof and session-local owner slot/generation
are exposed. An alias or view retains its existing backing, rather than
allocating a second numerical array. `:get NAME` requests bounded full data
only for a canonical full owner. `:load NAME PATH` imports a new actual owner
and can replace a binding; older aliases retain their prior owner. `:save NAME
nvdense1|nvarray1 PATH` streams a canonical value to a new destination with
an atomic no-replace hard link; existing files are not overwritten. File paths
are literal UTF-8 remainders, allowing spaces and Unicode without shell
expansion. Noncanonical/partial views require explicit materialization before
selected numeric read or file export.

Each request stages only immutable binding handles. A compiler, resource,
arithmetic, cancellation or bounded response failure leaves the old binding
map unchanged. After numerical execution, dead registers are released, and
`committed_bytes_precommit` / `live_owners_precommit` are the actual counters
while both old and staged maps exist. `resident_peak_bytes` is the measured
cumulative ledger peak including temporary generations. Actual cumulative and
operation-delta work/payload/accepted-allocation counters are separate. The
`:budget` control shows measured actual context counters and configured limits
between requests. `:clear` frees the session's bindings but does not reset
spent credits. On save, successful external file publication is irrevocable;
late cancellation is not reported as a false rollback of a committed file.

The line framing and schema 3 structured diagnostics are the same primary REPL
interface. A recoverable request error emits one record and permits later
requests. Invalid invocation or startup input fails before any session is
published. This scope includes only the current native v10 array operations;
no general workspace-file persistence/resume, unrestricted MATLAB language,
automatic resource observation or Windows local GUI validation is claimed.

### Independent native session evidence

The optimized current executable (Linux) passed 22 primary independent sessions,
102 records, plus one supplemental session/seven records for the dead-register
rule. The prior 183 primary calc, bounded REPL, native stream/GEMM and N-D
CLI projections also pass on that exact executable. Separately, the optimized
resource adapter passed eight frozen groups: two real owner trajectories,
exact resource boundaries, empty/view/response handling, cumulative file and
lease accounting, real allocator extra capacity, 12 state cancellation cuts,
two paid read cuts and four stream publication controls. Three post-state-swap
controls and one post-file-publication control preserve the already committed
success; no false rollback is claimed. The program
fixed simultaneous metadata role is 8,112 bytes within the existing 8,192-byte
shell bound; initial 8,344-byte scope failed and was repaired by actual lexical
lifetimes, not by increasing the tariff. This is a logical role bound, not RSS. The integrated current Linux full
default suite passed 1,124 tests (0 failed, 25 explicitly ignored); the
LU-condition/Linux-observation broader feature union passed 1,158
(0 failed, 25 ignored). The integrated optimized broader-union library
passed 521 tests (0 failed, 6 ignored), including all eight native session
resource groups. Strict Clippy passed for default, no-default and
the broader union.

Reproduce independent current CLI and resource groups with:

```sh
cargo build --locked --offline --release --bin ruat
python -B validation/native-session/run.py target/release/ruat
python -B validation/native-session/dead-ssa/run.py target/release/ruat
cargo test --locked --offline --release --lib session_resource_public -- --test-threads=1
```

The reference generators and expected records are checked in for independent
reconstruction; use the `.exe` binary on Windows. This Linux acceptance does
not by itself qualify the current Windows executable.

### 中文说明：原生持久会话

`ruat repl --native-session` 使用现有原生 N-D 类型化编译器、IR、VM 和真实资源账本。
整个会话只建立一个资源上下文，后续行保留同一实际数组所有者，不重复执行历史脚本。
声明全部六项有限预算；数值计算、导入、导出、读取使用实际短生命周期任务，工作量和
载荷支出累计，失败或 `:clear` 不会重置。默认成功结果为零数值读取的数组描述符，
支持 `:vars`、`:describe`、`:get`、`:load`、`:save`、`:budget`、`:clear` 和 `:quit`。
非标准布局显式 `nd_materialize` 后才可读取完整数值或写文件，禁止隐式拷贝和旧解释器回退。
`:save` 仍为已验证的同目录原子不覆盖发布。错误不会提交暂存变量，已经实际支出的预算
不回退；峰值包含执行期间临时所有者，提交前计数则为已清理失效寄存器后的真实账本。
这不是完整 MATLAB 语言、完整工程持久化或全硬件自动资源管理的完成声明。

## Unified native program boundary

Fresh native `calc` and tracked `repl --native-session` now construct the same private verified native program. A compiler witness and typed signature estimate are verified during compilation; execution rechecks the actual input signature and evaluates the existing numeric register VM. Binding publication uses the shared staging operation; the wrapper is not another interpreter. The additional staged binding map is covered by the existing metadata policy. This change prepares a structured program without claiming support for native structured `if`, loops, functions or MATLAB source compatibility.

单次原生计算和真实持久会话统一进入受检原生程序，编译时校验编译器见证及类型签名估计、运行时复核真实输入签名，复用原数值寄存器 VM 和暂存绑定。新增暂存映射纳入同一元数据预算；不是另一解释器，也不宣称已经支持结构化分支、循环、函数或 MATLAB 语言兼容。

Linux actual C0 acceptance: all-target check and strict default/no-default Clippy, format check, default 1,124 passed / 0 failed / 25 ignored; optimized default CLI 150 case/session groups passed (38 calculation, 23 stream, 19 multi-GEMM, 12 earlier REPL sessions/49 records, 35 N-D array, 23 persistent sessions/109 records). Full default initially identified the new source missing from the Windows portable source manifest; the manifest was corrected, and the full suite rerun. No numerical contract or assertion weakened. Remote cross-platform C0 qualification pending.

## Native structured control flow

Native named-input `calc` and `repl --native-session` share the same typed program tree and existing numeric register VM. `if lt(a,b); …; else; …; end` chooses one branch after paid finite scalar reads; both branches must type-check and join consistently. `repeat(N,MAX); …; end` captures the represented finite nonnegative integer count once, checks `count <= MAX` (a decimal u64 literal), then executes the same verified body at most that many times. Even zero-trip bodies are parsed and checked, but their impossible dynamic work is zero. Loop-carried layouts must agree; there is no source unrolling, secondary interpreter, silent fallback, arbitrary MATLAB source support or unrestricted `while`/functions claim. A request commits only after successful typed execution and result presentation. The persistent session describes the last syntactic assignment, with checked binding joins.

The native program context uses a fixed logical V3 shell of 16,384 bytes for bounded active program/VM control roles; generic nonprogram resource contexts retain their prior shell. `calc` accepts `--metadata-bytes M` (default 256 MiB logical allowance, configurable, not measured RAM). The persistent session uses its existing explicit `--metadata-bytes M`. Before parsing a program, conservative source/token-derived metadata admission bounds compiler/tree and signature storage; retained metadata capacities are checked after compilation. Receipt `program_metadata_bytes` is this logical allowance, `metadata_bytes` is the actual context quote, and `effective_metadata_bytes` is their checked sum. Nonprogram session commands have program charge zero. Admission failure precedes numeric body ingress or a session request job. Source file acquisition is a distinct bounded framing role. These are logical policies, not a process RSS cap or automatic hardware-based admission. Structured success adds a `receipt.control` object with actual conditional/repeat/paid-read counts and checked resource/work bounds, with a bounded extra 1,024 bytes for response metadata. Straight-line numerical work remains on the same VM.

原生单次计算与持久会话共用一棵受检程序树和同一个数值寄存器 VM。条件仅执行实际选中的分支，循环次数读取一次并校验非负整数及显式最大值；零次循环仍检查语法和类型，但不执行数值工作。循环布局与分支绑定必须匹配，失败不提交部分状态。原生程序上下文固定逻辑控制开销 16,384 字节，另有在解析前按源码和 token 预算的编译树逻辑元数据。`--metadata-bytes` 可显式配置；单次计算默认 256 MiB 逻辑额度，持久会话使用已配置额度。元数据预算、数值所有者实际容量和物理 RSS 是不同概念。`program_metadata_bytes`、`metadata_bytes` 和 `effective_metadata_bytes` 分别记录编译程序逻辑预算、资源上下文计价及其和。完整 MATLAB 语言、任意 while 和函数尚未实现。

Independent synthetic references and commands: [validation/native-control](../validation/native-control/README.md). Optimized initial and source-framing-corrected Linux CLI both passed 55 fresh cases (20 successful, 35 correctly refused) and four persistent sessions with 19 records, including 10,001 actual iterations, precise metadata admission, captured count, rollback, exact output and typed invalid cases. Current persistent-session projections explicitly adapt only the new metadata receipt, with original numerical/owner/work checks retained and additional exact/one-byte-short metadata controls.

Independent actual native control resources: 8/8 debug groups (23 fresh resource oracle cases plus actual 10,001-iteration streamed output, 10,003 allocations, four simultaneous live owners, 80-byte peak, exact values [-2, 4, -8], work 130,039, payload 80). Ten selected actual cancellation points and successful retries preserve original owners and paid-work prefixes; late overflow/invalid count and one-byte-short metadata/resource refusals do not publish partial state. These are selected actual resource and cancellation cases, not proof of every possible hook or unbounded language behavior.

Current Linux local acceptance: strict all-target Clippy default, no-default and broader union passed; default full 1,134 passed / 0 failed / 25 ignored, broader union 1,168 passed / 0 failed / 25 ignored. C0 predecessor `852cfa2` has completed both remote quality workflows; this C1 checkpoint has separate evidence pending its own remote CI.

Final exact optimized Linux CLI rerun passed every current public suite: native calc38, stream23, multi-GEMM19, earlier REPL12/49 records, N-D array35, persistent session24/109 plus dead-SSA1/7, structured fresh55 and structured persistent4/19 records. Optimized independent control resource 8/8 passed; debug and optimized gates both clean.

## Native lexical user functions

Native named-input calculation and the tracked persistent session now accept definitions at the start of the submitted program, with explicit named arguments and one named return. For example:

```text
function R=twice(X); R=scale_f64(X,2); end;
Y=call(twice,A);
```

Definitions form an acyclic, reachable call graph. A function has one complete typed signature (including native array layout) per submitted program, compiled once and executed using the current numeric register VM, not a separate interpreter. Call arguments and returned aliases reference genuine tracked owners. Local variables cannot leak into the caller, and calling a function never implicitly materializes a view. Conditional and repeat bodies may invoke the same reusable function. The full graph and combined static depth are checked before semantic inference; even cold function bodies are type-checked. Actual dynamic count and cancellation follow the same resource context and publication transaction. A call charges dispatch and return; callee numerical work is paid only when executed. Fresh and persistent program metadata are source-derived logical bounds, with no per-iteration compilation.

The first scope is one or more (at most eight) explicit named arguments, monomorphic layout, one named result, no recursion, closures/captures, function handles, or persistent registry of definitions across requests. This is current parser/language scope, not a numerical dimension or hardware limit.

中文：支持一个提交程序开头的原生词法自定义函数，显式形参及单返回值，调用图先检查、同一函数体只编译一次并使用现有数值VM。实参、返回别名和视图复用真实数组所有者，局部变量不泄漏；错误、取消和输出失败仍回滚整个请求。首阶段为1–8个形参、同一函数固定类型与布局，不支持递归、隐式捕获或跨请求函数注册。

Independent [synthetic validation](../validation/native-functions/README.md) on the actual Linux portable O3 binary: 62 fresh cases (19 success/43 refusal) and six persistent sessions with 29 records all passed. True 10,001 completed calls/kernels, exact work 70,016 and numeric peak 32 bytes were observed for the selected repeat fixture; the nested 100,003-word streamed case produced an exact 800,048-byte file with work 1,400,053 and numeric peak 2,400,072 bytes. The independent negative compound-invalid structural depth case rejected before numeric ingress with exact source span. No general MATLAB language equivalence or performance claim.

The independent actual resource gate initially passed five debug groups: nine fresh cases and their caps/compile counters, twelve selected actual nested call-lifecycle cancellation points, exact persistent alias ownership and metadata refusal, compound-invalid structural depth before ingress, and equal-width MAX metadata independent of dynamic bound. Actual Linux fixed program/run/cursor sizes 400/496/1,592 bytes; run-caller role 3,584 bytes, session program role 3,744, combined export 7,836; compile-time simultaneous-role checks passed under the existing logical native V3 shell. Those are selected logical role sizes, not process RSS. Optimized and full gates tracked independently.

Current Linux local full validation: strict all-target default, no-default and broader union checks passed; full default 1,139 passed / 0 failed / 25 ignored, broader union 1,173 passed / 0 failed / 25 ignored. All nine pre-existing current public CLI suites were replayed successfully on the exact C2 O3 executable. Remote qualification is separate.

The same independent five-group resource adapter passed in the optimized O3 build (0 failures), as well as the debug build. Current Linux C2 validation can therefore separate the actual numeric CLI oracle from resource/cancellation and full source regression.
